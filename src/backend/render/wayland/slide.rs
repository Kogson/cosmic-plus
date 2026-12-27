//! The popups of a bar, the app library and the launcher slide in from their edge and fade, and leave the same way.

use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

use smithay::{
    backend::renderer::{ImportAll, Renderer},
    desktop::{LayerSurface, PopupKind, layer_map_for_output},
    output::Output,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point, Rectangle},
    wayland::compositor::with_states,
};

use super::{
    SurfaceRenderElement,
    blur_effect::BlurElement,
    glint::{is_bar, push_glint},
    kept::Piece,
    push_render_elements_from_surface_tree,
};
use crate::{
    backend::render::{ANIMATIONS, element::AsGlowRenderer},
    wayland::handlers::compositor::FRAME_TIME_FILTER,
};

const OPEN: Duration = Duration::from_millis(200);
const CLOSE: Duration = Duration::from_millis(150);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Edge {
    Top,
    Bottom,
}

/// A popup or layer surface as it is on the screen, with all that is needed to draw it after it was closed.
#[derive(Debug, Clone)]
pub struct Card {
    pub location: Point<i32, Logical>,
    pub geometry: Rectangle<i32, Logical>,
    /// The part of it that can be seen, without see-through space around it.
    pub visible: Rectangle<i32, Logical>,
    pub outline: Option<Rectangle<i32, Logical>>,
    pub bar_line: Option<[f32; 3]>,
    pub radii: [u8; 4],
    pub namespace: usize,
    /// Where it comes from, nothing if it does not slide.
    pub edge: Option<Edge>,
}

struct Leaving {
    surface: WlSurface,
    shown: Shown,
    since: Instant,
}

/// How a card was last drawn.
#[derive(Debug, Clone)]
struct Shown {
    output: String,
    card: Card,
    openness: f32,
    picture: Vec<Piece>,
}

struct OpenedAt(Instant);
type OnScreen = Mutex<Option<Shown>>;

static LEAVING: Mutex<Vec<Leaving>> = Mutex::new(Vec::new());
static BUSY_UNTIL: Mutex<Option<Instant>> = Mutex::new(None);

/// Keep drawing until shortly after this moment, so the last picture is the finished one.
fn busy_until(end: Instant) {
    let mut busy = BUSY_UNTIL.lock().unwrap();
    *busy = (*busy).max(Some(end + Duration::from_millis(50)));
}

pub fn going() -> bool {
    BUSY_UNTIL
        .lock()
        .unwrap()
        .is_some_and(|end| Instant::now() < end)
}

/// Fast at first, then slowing down, from 0 to 1.
fn eased(since: Instant, duration: Duration) -> f32 {
    let left = 1.0 - since.elapsed().as_secs_f32() / duration.as_secs_f32();
    1.0 - left.max(0.0).powi(3)
}

/// The side a popup of this layer comes from. Only those that belong to a bar itself, not menus inside of them.
pub fn popup_edge(
    output: &Output,
    layer: &LayerSurface,
    popup: &PopupKind,
    geometry: Rectangle<i32, Logical>,
) -> Option<Edge> {
    if !ANIMATIONS.read().popups {
        return None;
    }
    let PopupKind::Xdg(xdg) = popup else {
        return None;
    };
    if !is_bar(layer) || xdg.get_parent_surface().as_ref() != Some(layer.wl_surface()) {
        return None;
    }
    let bar = layer_map_for_output(output).layer_geometry(layer)?;
    let middle = |rect: Rectangle<i32, Logical>| rect.loc.y + rect.size.h / 2;
    // shortcut: popups of a bar on the left or right just appear, give them edges once somebody has such a bar
    (bar.size.w > bar.size.h).then_some(if middle(geometry) < middle(bar) {
        Edge::Bottom
    } else {
        Edge::Top
    })
}

pub fn layer_edge(layer: &LayerSurface) -> Option<Edge> {
    match layer.namespace() {
        _ if !ANIMATIONS.read().popups => None,
        "app-library" => Some(Edge::Bottom), // right above the bar
        "launcher" => Some(Edge::Top),
        _ => None,
    }
}

/// How far the card has come in, from 0 to 1.
pub fn openness(output: &Output, surface: &WlSurface, card: &Card) -> f32 {
    // Launchers start as a single pixel, that is not worth sliding.
    if card.edge.is_none() || card.visible.size.h < 8 {
        return 1.0;
    }
    with_states(surface, |states| {
        let since = states
            .data_map
            .get_or_insert_threadsafe(|| OpenedAt(Instant::now()))
            .0;
        let duration = ANIMATIONS.read().takes(OPEN);
        let openness = eased(since, duration);
        if openness < 1.0 {
            busy_until(since + duration);
        }
        let on_screen = states.data_map.get_or_insert_threadsafe(OnScreen::default);
        let mut on_screen = on_screen.lock().unwrap();
        let picture = on_screen
            .take()
            .map_or_else(Vec::new, |shown| shown.picture);
        *on_screen = Some(Shown {
            output: output.name(),
            card: card.clone(),
            openness,
            picture,
        });
        openness
    })
}

/// The surface was closed.
pub fn closed(surface: &WlSurface) {
    let on_screen = with_states(surface, |states| {
        states
            .data_map
            .get::<OnScreen>()
            .and_then(|on_screen| on_screen.lock().unwrap().take())
    });
    if let Some(shown) = on_screen {
        let since = Instant::now();
        LEAVING.lock().unwrap().push(Leaving {
            surface: surface.clone(),
            shown,
            since,
        });
        busy_until(since + ANIMATIONS.read().takes(CLOSE));
    }
}

/// Draws what is on its way out of this output.
pub fn draw_leaving<R>(
    renderer: &mut R,
    output: &Output,
    blur_strength: usize,
    push: &mut dyn FnMut(SurfaceRenderElement<R>, usize, Option<i32>),
) where
    R: Renderer + ImportAll + AsGlowRenderer,
    R::TextureId: Clone + 'static,
{
    let scale = output.current_scale().fractional_scale();
    let mut leaving = LEAVING.lock().unwrap();
    let duration = ANIMATIONS.read().takes(CLOSE);
    leaving.retain(|leaving| leaving.since.elapsed() < duration);
    for Leaving {
        surface,
        shown,
        since,
    } in leaving
        .iter()
        .filter(|leaving| leaving.shown.output == output.name())
    {
        let left = shown.openness * (1.0 - eased(*since, duration));
        let mut push = |elem, cut| push(elem, shown.card.namespace, cut);
        let picture = Some(shown.picture.as_slice());
        let card = &shown.card;
        card.draw(
            renderer,
            surface,
            picture,
            left,
            scale,
            blur_strength,
            &mut push,
        );
    }
}

impl Card {
    /// Draws the card, from its last picture if that is given. `push` also gets the height at which everything
    /// below has to be cut off.
    pub fn draw<R>(
        &self,
        renderer: &mut R,
        surface: &WlSurface,
        last_picture: Option<&[Piece]>,
        openness: f32,
        scale: f64,
        blur_strength: usize,
        push: &mut dyn FnMut(SurfaceRenderElement<R>, Option<i32>),
    ) where
        R: Renderer + ImportAll + AsGlowRenderer,
        R::TextureId: Clone + 'static,
    {
        let end = self.visible.loc.y + self.visible.size.h;
        let away = 1.0 - openness;
        let (shift, cut) = match self.edge {
            Some(Edge::Bottom) if away > 0.0 => (away * self.visible.size.h as f32, Some(end)),
            Some(Edge::Top) => (-away * end as f32, None),
            _ => (0.0, None),
        };
        let shift = Point::from((0, shift.round() as i32));
        let moved = |mut rect: Rectangle<i32, Logical>| {
            rect.loc += shift;
            rect
        };

        if let Some(outline) = self.outline {
            push_glint(
                renderer,
                surface,
                moved(outline),
                self.radii,
                openness,
                scale,
                self.bar_line,
                &mut |elem| push(elem, cut),
            );
        }
        let origin = (self.location + shift).to_physical_precise_round(scale);
        let visible = moved(self.visible).to_f64();
        if let Some(pieces) = last_picture {
            for piece in pieces.iter().filter(|piece| piece.fits(renderer)) {
                push(piece.element(origin, openness).into(), cut);
            }
            let blur = with_states(surface, |states| {
                BlurElement::from_surface(
                    renderer,
                    states,
                    visible,
                    scale,
                    self.radii,
                    blur_strength,
                )
            });
            if let Ok(Some(blur)) = blur {
                push(blur.into(), cut);
            }
            return;
        }

        let mut elements = Vec::new();
        push_render_elements_from_surface_tree(
            renderer,
            surface,
            origin,
            moved(self.geometry).to_f64(),
            scale,
            openness,
            false,
            self.radii,
            visible,
            blur_strength,
            FRAME_TIME_FILTER,
            &mut |elem| elements.push(elem),
            None,
        );
        if self.edge.is_some() {
            let context = renderer.glow_renderer().context_id();
            let pieces = elements
                .iter()
                .filter_map(|elem| Piece::new(&context, elem, origin, scale));
            keep(surface, pieces.collect());
        }
        for elem in elements {
            push(elem, cut);
        }
    }
}

/// Remember the picture for later. One renderer cannot draw the pieces of another, so each has its own.
fn keep(surface: &WlSurface, pieces: Vec<Piece>) {
    let Some(context) = pieces.first().map(|piece| piece.context().clone()) else {
        return;
    };
    with_states(surface, |states| {
        if let Some(on_screen) = states.data_map.get::<OnScreen>()
            && let Some(shown) = on_screen.lock().unwrap().as_mut()
        {
            shown.picture.retain(|piece| piece.context() != &context);
            shown.picture.extend(pieces);
        }
    });
}
