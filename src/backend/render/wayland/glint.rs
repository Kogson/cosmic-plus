use cosmic_comp_config::glint::Light;
use smithay::{
    backend::renderer::{
        ImportAll, Renderer,
        element::{Element, Id, Kind, RenderElement},
        glow::GlowRenderer,
        utils::CommitCounter,
    },
    desktop::LayerSurface,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Buffer, Logical, Physical, Rectangle, Scale, user_data::UserDataMap},
    wayland::{compositor::with_states, shell::wlr_layer::Layer},
};

use super::SurfaceRenderElement;
use crate::{
    backend::render::{
        GLINT, IndicatorShader, element::AsGlowRenderer, hollow::HollowShaderElement,
    },
    utils::prelude::*,
    wayland::handlers::background_effect::ComputedBlurRegionCachedState,
};

/// Glint over the border that a popup, panel or launcher draws itself, or a bar's outline.
pub struct GlintElement(HollowShaderElement);

/// `bar_line` is the normal color for its outline if this is a bar.
/// Only surfaces that announced rounded corners get one, others have no border we know of.
pub fn push_glint<R>(
    renderer: &R,
    surface: &WlSurface,
    geometry: Rectangle<i32, Logical>,
    radii: [u8; 4],
    alpha: f32,
    scale: f64,
    bar_line: Option<[f32; 3]>,
    push: &mut dyn FnMut(SurfaceRenderElement<R>),
) where
    R: Renderer + ImportAll + AsGlowRenderer,
    R::TextureId: Clone + 'static,
{
    let shines: fn(&Light) -> bool = if bar_line.is_some() {
        |light| light.bar
    } else {
        |light| light.popups
    };
    let config = GLINT.read();
    let shiny = config.enabled && config.lights.iter().any(shines);
    let line = bar_line.filter(|_| config.bar_outline).map(|color| {
        let color = config.bar_outline_color.unwrap_or(color);
        (color, config.bar_outline_fade)
    });
    drop(config);
    if !(shiny || line.is_some()) || radii == [0; 4] || geometry.is_empty() {
        return;
    }
    // Lives as long as the surface, so the shader cache can drop its entry afterwards.
    struct GlintId(Id);
    let key = with_states(surface, |states| {
        states
            .data_map
            .get_or_insert_threadsafe(|| GlintId(Id::new()))
            .0
            .clone()
    });
    let outline = IndicatorShader::glint(
        renderer,
        key,
        geometry.as_local(),
        radii,
        alpha,
        scale,
        line,
        shines,
    );
    push(GlintElement(HollowShaderElement::outline(outline, 1, radii)).into());
}

pub fn is_bar(layer: &LayerSurface) -> bool {
    matches!(layer.namespace(), "Panel" | "Dock")
}

/// The bar hides by sliding its picture inside its surface, and only its blur region moves along.
/// Returns where its outline really is, or nothing while it is hidden and for the desktop itself.
pub fn slid_outline(
    layer: &LayerSurface,
    geometry: Rectangle<i32, Logical>,
    mut outline: Rectangle<i32, Logical>,
) -> Option<Rectangle<i32, Logical>> {
    if is_bar(layer) {
        outline.loc += with_states(layer.wl_surface(), |states| {
            let mut blur = states.cached_state.get::<ComputedBlurRegionCachedState>();
            let region = blur.current().blur_region.as_ref()?;
            region.first().map(|rect| rect.loc)
        })
        .unwrap_or_default();
    } else if matches!(layer.layer(), Layer::Background | Layer::Bottom) {
        // the desktop icons announce rounded corners, but have no border
        return None;
    }
    outline
        .intersection(geometry)
        .is_some_and(|visible| visible.size.w.min(visible.size.h) >= 8)
        .then_some(outline)
}

impl Element for GlintElement {
    fn id(&self) -> &Id {
        self.0.id()
    }

    fn current_commit(&self) -> CommitCounter {
        self.0.current_commit()
    }

    fn src(&self) -> Rectangle<f64, Buffer> {
        self.0.src()
    }

    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.0.geometry(scale)
    }

    fn alpha(&self) -> f32 {
        self.0.alpha()
    }

    fn kind(&self) -> Kind {
        self.0.kind()
    }
}

impl<R: Renderer + AsGlowRenderer> RenderElement<R> for GlintElement
where
    R::TextureId: 'static,
{
    fn draw(
        &self,
        frame: &mut R::Frame<'_, '_>,
        src: Rectangle<f64, Buffer>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        cache: Option<&UserDataMap>,
    ) -> Result<(), R::Error> {
        RenderElement::<GlowRenderer>::draw(
            &self.0,
            R::glow_frame_mut(frame),
            src,
            dst,
            damage,
            opaque_regions,
            cache,
        )
        .map_err(R::from_gles_error)
    }
}
