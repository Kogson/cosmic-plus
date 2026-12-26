//! A window that is swallowed by a whirlpool or a black hole, or comes back out of it.

use std::sync::{Arc, Mutex};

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
}

impl Picture {
    /// The window as it looks right now. A maximized one gets smaller as soon as it is hidden.
    pub fn of(window: &CosmicMapped) -> Self {
        let surface = window.active_window();
        // Title bars that we draw get smaller at once, they would not fit.
        let whole = window.is_window() && surface.is_decorated(false);
        Picture {
            drawn: Default::default(),
            look: whole.then(|| Arc::new(surface.last_look().frozen())),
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
    if back {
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
    let size: Size<i32, Physical> = window.geometry().size.to_physical_precise_round(scale);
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

    let buffer_size = size.to_logical(1).to_buffer(1, Transform::Normal);
    let mut texture =
        Offscreen::<GlesTexture>::create_buffer(renderer, Fourcc::Abgr8888, buffer_size)
            .map_err(RenderError::Rendering)?;
    let mut target = renderer
        .bind(&mut texture)
        .map_err(RenderError::Rendering)?;
    let sync = OutputDamageTracker::new(size, scale, Transform::Normal)
        .render_output(renderer, &mut target, 0, &elements, Color32F::TRANSPARENT)?
        .sync;
    drop(target);
    renderer.wait(&sync).map_err(RenderError::Rendering)?;
    Ok(texture)
}
