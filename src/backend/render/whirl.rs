//! A window that is swallowed by a whirlpool or a black hole, or comes back out of it.

use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use glam::{Affine2, Mat3, Vec2};
use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            Color32F, ContextId, Offscreen, Renderer, Texture,
            damage::{Error as RenderError, OutputDamageTracker},
            element::{Element, Id, Kind, RenderElement, texture::TextureRenderElement},
            gles::{
                GlesTexProgram, GlesTexture, Uniform, UniformValue, element::TextureShaderElement,
            },
        },
    },
    desktop::space::SpaceElement,
    output::Output,
    utils::{Physical, Point, Rectangle, Size, Transform},
};
use tracing::warn;

use super::{
    element::AsGlowRenderer,
    wayland::{
        SurfaceRenderElement,
        blur_effect::{BlurElement, BlurState},
        kept::LastLook,
    },
};
use crate::{
    shell::{CosmicMapped, CosmicMappedRenderElement, element::window::CosmicWindowRenderElement},
    utils::prelude::*,
};

pub static WHIRL_SHADER: &str = include_str!("./shaders/whirl.frag");
pub struct WhirlShader(pub GlesTexProgram);

/// The whole window as one picture. Each renderer has its own.
#[derive(Debug, Clone, Default)]
pub struct Picture {
    drawn: Arc<Mutex<Vec<(ContextId<GlesTexture>, GlesTexture)>>>,
    look: Option<Arc<LastLook>>,
    /// It is from before the window was hidden.
    kept: bool,
    /// When the window was last found to be blank on its way back, or `None` once it was not.
    blank: Arc<Mutex<Option<Option<Instant>>>>,
}

impl Picture {
    /// The window as it looks right now. A maximized one gets smaller as soon as it is hidden.
    pub fn of(window: &CosmicMapped) -> Self {
        let surface = window.active_window();
        // Title bars that we draw get smaller at once, they would not fit.
        let whole = window.is_window() && surface.is_decorated(false);
        Picture {
            look: whole.then(|| Arc::new(surface.last_look().frozen())),
            ..Default::default()
        }
    }

    /// For a window that comes back. Some apps, like Steam, wipe themselves when they are hidden and need a moment
    /// to paint themselves again, so it is the picture from before that, if there is one.
    pub fn from_before(window: &CosmicMapped) -> Self {
        let kept = window.active_window().kept_picture().lock().unwrap().take();
        kept.map(Picture::again).unwrap_or_default()
    }

    /// The same picture for the way back.
    pub fn again(self) -> Self {
        Picture {
            kept: true,
            blank: Default::default(),
            ..self
        }
    }

    /// Whether the window has arrived, but is still blank.
    pub fn is_needed(&self) -> bool {
        matches!(*self.blank.lock().unwrap(), Some(Some(_)))
    }

    /// Looks whether the window is blank while `shown` is not, until it no longer is. That takes a while on the
    /// graphics card, so not all the time.
    fn look_at<R>(&self, renderer: &mut R, window: &CosmicMapped, scale: f64, shown: &GlesTexture)
    where
        R: AsGlowRenderer,
        R::TextureId: Send + Clone + 'static,
        CosmicMappedRenderElement<R>: RenderElement<R>,
    {
        let mut blank = self.blank.lock().unwrap();
        let due = match *blank {
            None => true,
            Some(None) => false,
            Some(Some(last)) => last.elapsed() > Duration::from_millis(16),
        };
        if due {
            // Something white was hidden, so it is not waiting for anything.
            let waits = !is_blank(renderer, shown).unwrap_or(false)
                && flatten(renderer, window, scale)
                    .is_ok_and(|texture| is_blank(renderer, &texture).unwrap_or(false));
            *blank = Some(waits.then(Instant::now));
        }
    }
}

/// Draws the window on its way from `whole`, where it belongs, into the middle of `hole`, which pulls it in,
/// or into its own middle. `gone` tells how far it got, from 0 to 1.
pub fn push_whirl<R>(
    renderer: &mut R,
    output: &Output,
    window: &CosmicMapped,
    picture: &Picture,
    whole: Rectangle<i32, Local>,
    hole: Option<Rectangle<i32, Local>>,
    gone: f32,
    back: bool,
    alpha: f32,
    push: &mut dyn FnMut(CosmicMappedRenderElement<R>),
) where
    R: AsGlowRenderer,
    R::TextureId: Send + Clone + 'static,
    CosmicMappedRenderElement<R>: RenderElement<R>,
{
    let scale = output.current_scale().fractional_scale();
    let whole = whole.as_logical().to_f64().to_physical(scale);
    if whole.is_empty() {
        return;
    }

    let context = renderer.glow_renderer().context_id();
    let mut pictures = picture.drawn.lock().unwrap();
    // A maximized window only gets its size back while it is on its way. Vanishing windows may change too, but
    // nobody has to see that.
    if back && !picture.kept {
        let size: Size<i32, Physical> = window.geometry().size.to_physical_precise_round(scale);
        let buffer_size = size.to_logical(1).to_buffer(1, Transform::Normal);
        pictures
            .retain(|(drawn_by, texture)| *drawn_by != context || texture.size() == buffer_size);
    }
    if !pictures.iter().any(|(drawn_by, _)| *drawn_by == context) {
        let surface = window.active_window();
        let look = picture.look.as_ref().filter(|look| {
            look.picture(&context)
                .is_some_and(|pieces| !pieces.is_empty())
        });
        if let Some(look) = look {
            surface.last_look().swap(look);
        }
        let drawn = flatten(renderer, window, scale);
        if let Some(look) = look {
            surface.last_look().swap(look);
        }
        // Nothing is left of what it looked like: black is not as glaring as white.
        let drawn = drawn.and_then(|texture| {
            if back && is_blank(renderer, &texture).map_err(RenderError::Rendering)? {
                paint(renderer, window, scale, &[], Color32F::BLACK)
            } else {
                Ok(texture)
            }
        });
        match drawn {
            Ok(texture) => pictures.push((context.clone(), texture)),
            Err(err) => {
                warn!(?err, "Failed to draw a window for its whirlpool");
                return;
            }
        }
    }
    let (_, texture) = pictures
        .iter()
        .find(|(drawn_by, _)| *drawn_by == context)
        .unwrap();

    // It is almost there.
    if back && gone < 0.15 {
        picture.look_at(renderer, window, scale, texture);
    }

    let middle = |rect: Rectangle<f64, Physical>| rect.loc + rect.size.downscale(2.0).to_point();
    let around = |center: Point<f64, Physical>, radius: f64| {
        Rectangle::new(
            center - Point::from((radius, radius)),
            Size::<f64, Physical>::from((radius * 2.0, radius * 2.0)),
        )
    };
    let screen = Rectangle::from_size(output.geometry().size.as_logical().to_f64());
    let hole = hole.map(|hole| middle(hole.as_logical().to_f64().to_physical(scale)));
    let center = hole.unwrap_or(middle(whole));
    let pull = middle(whole) - center;
    // `unit` is what the shader measures the window in, `radius` what it measures the spots around the center in.
    let (place, unit, radius, fading) = if hole.is_some() {
        let far = (pull.x.abs() + whole.size.w / 2.0).hypot(pull.y.abs() + whole.size.h / 2.0);
        // The farthest corner has fallen this close by now, see the shader.
        let left = (1.0 - gone.powf(1.8)).max(0.0).powf(1.0 / 2.2) as f64;
        let Some(place) = around(center, (far * left).max(1.0))
            .to_logical(scale)
            .intersection(screen)
        else {
            return;
        };
        let place = place.to_i32_round::<i32>().to_f64().to_physical(scale);
        (place, far, far, 1.0)
    } else {
        let diagonal = whole.size.w.hypot(whole.size.h);
        let radius = (diagonal * (1.0 - gone.powf(1.5)) as f64).max(1.0) / 2.0;
        let fading = 1.0 - ((gone - 0.75) * 4.0).max(0.0);
        (around(center, radius), diagonal, radius, fading)
    };
    if place.is_empty() {
        return;
    }

    let shader = renderer
        .glow_renderer()
        .egl_context()
        .user_data()
        .get::<WhirlShader>()
        .expect("WhirlShader should be available through `init_shaders`")
        .0
        .clone();
    let corners = window.corner_radius(whole.size.to_logical(scale).to_i32_round(), 0);
    let uniforms = |view: Mat3, glass: f32| {
        let part = |length: f64| (length / unit) as f32;
        vec![
            Uniform::new("window", [part(whole.size.w), part(whole.size.h)]),
            Uniform::new("radius", part(corners[0] as f64 * scale)),
            Uniform::new(
                "view",
                UniformValue::Matrix3x3 {
                    matrices: vec![view.to_cols_array()],
                    transpose: false,
                },
            ),
            Uniform::new("pixel", (1.0 / radius) as f32),
            Uniform::new("gone", gone),
            Uniform::new("pull", [part(pull.x), part(pull.y)]),
            Uniform::new("glass", glass),
        ]
    };
    // From coordinates between 0 and 1 in there to a spot in the whirlpool.
    let view = |part: Rectangle<f64, Physical>| {
        let from = (part.loc - center).upscale(1.0 / radius);
        let size = part.size.upscale(1.0 / radius);
        Mat3::from(Affine2::from_scale_angle_translation(
            Vec2::new(size.w as f32, size.h as f32),
            0.0,
            Vec2::new(from.x as f32, from.y as f32),
        ))
    };

    let element = TextureRenderElement::from_static_texture(
        Id::new(),
        context,
        place.loc,
        texture.clone(),
        1,
        Transform::Normal,
        Some(alpha * fading),
        Some(Rectangle::from_size(
            texture.size().to_logical(1, Transform::Normal).to_f64(),
        )),
        Some(place.size.to_logical(scale).to_i32_round()),
        None,
        Kind::Unspecified,
    );
    push(CosmicMappedRenderElement::Whirl(TextureShaderElement::new(
        element,
        shader.clone(),
        uniforms(view(place), 0.0),
    )));

    if let Some(strength) = window.active_window().last_look().blur()
        && let Some(seen) = place.intersection(screen.to_physical(scale))
    {
        let blur = BlurElement::from_state(
            renderer,
            &mut BlurState::default(),
            seen.to_logical(scale),
            scale,
            [0; 4],
            strength,
        );
        if let Ok(Some(blur)) = blur {
            let blur = blur.with_shader(shader, |input_to_geo| {
                uniforms(view(seen) * input_to_geo, alpha * fading)
            });
            let blur = CosmicWindowRenderElement::from(SurfaceRenderElement::from(blur));
            push(CosmicMappedRenderElement::Window(blur));
        }
    }
}

/// Draws the window into a texture of its own.
fn flatten<R>(
    renderer: &mut R,
    window: &CosmicMapped,
    scale: f64,
) -> Result<GlesTexture, RenderError<R::Error>>
where
    R: AsGlowRenderer,
    R::TextureId: Send + Clone + 'static,
    CosmicMappedRenderElement<R>: RenderElement<R>,
{
    let (mut elements, mut below) = (Vec::new(), Vec::new());
    window.push_render_elements(
        renderer,
        Point::default() - window.geometry().loc.to_physical_precise_round(scale),
        None,
        scale.into(),
        1.0,
        None,
        None,
        &mut |elem| elements.push(elem),
        &mut |elem| below.push(elem),
    );
    elements.append(&mut below);
    // There is nothing behind the window to blur in here. That is done below the whirlpool.
    elements.retain(|elem| !elem.is_framebuffer_effect());
    paint(renderer, window, scale, &elements, Color32F::TRANSPARENT)
}

/// Draws these into a texture as large as the window.
fn paint<R>(
    renderer: &mut R,
    window: &CosmicMapped,
    scale: f64,
    elements: &[CosmicMappedRenderElement<R>],
    background: Color32F,
) -> Result<GlesTexture, RenderError<R::Error>>
where
    R: AsGlowRenderer,
    R::TextureId: Send + Clone + 'static,
    CosmicMappedRenderElement<R>: RenderElement<R>,
{
    let size: Size<i32, Physical> = window.geometry().size.to_physical_precise_round(scale);
    let buffer_size = size.to_logical(1).to_buffer(1, Transform::Normal);
    let mut texture =
        Offscreen::<GlesTexture>::create_buffer(renderer, Fourcc::Abgr8888, buffer_size)
            .map_err(RenderError::Rendering)?;
    let mut target = renderer
        .bind(&mut texture)
        .map_err(RenderError::Rendering)?;
    let sync = OutputDamageTracker::new(size, scale, Transform::Normal)
        .render_output(renderer, &mut target, 0, elements, background)?
        .sync;
    drop(target);
    renderer.wait(&sync).map_err(RenderError::Rendering)?;
    Ok(texture)
}

/// Whether the picture is plain white, going by the two lines through its middle.
fn is_blank<R: AsGlowRenderer>(renderer: &mut R, texture: &GlesTexture) -> Result<bool, R::Error> {
    let (w, h) = (texture.size().w, texture.size().h);
    let mut texture = texture.clone();
    let target = renderer.bind(&mut texture)?;
    let mut pixels = Vec::new();
    for line in [
        Rectangle::new((w / 2, 0).into(), (1, h).into()),
        Rectangle::new((0, h / 2).into(), (w, 1).into()),
    ] {
        let mapping = renderer.copy_framebuffer(&target, line, Fourcc::Abgr8888)?;
        pixels.extend_from_slice(renderer.map_texture(&mapping)?);
    }
    Ok(is_white(&pixels))
}

/// Not all of it has to be: the title bar and the outline may still be there.
fn is_white(pixels: &[u8]) -> bool {
    let white = |pixel: &&[u8]| pixel.iter().all(|color| *color > 245);
    pixels.chunks_exact(4).filter(white).count() * 10 > pixels.len() / 4 * 9
}

#[cfg(test)]
mod tests {
    use super::is_white;

    #[test]
    fn only_a_plain_white_window_is_blank() {
        let line = |white| {
            [
                [255; 4].repeat(white),
                [23, 29, 37, 255].repeat(100 - white),
            ]
            .concat()
        };
        assert!(is_white(&line(100)));
        assert!(is_white(&line(95)));
        assert!(!is_white(&line(80)));
        assert!(!is_white(&[255, 255, 255, 0].repeat(100)), "see-through");
        assert!(!is_white(&[]));
    }
}
