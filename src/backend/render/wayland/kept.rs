//! The last picture of a surface. An app throws its picture away when it closes, but it still has to slide out.

use std::{
    mem,
    sync::Mutex,
    time::{Duration, Instant},
};

use smithay::{
    backend::renderer::{
        ContextId, ImportAll, Renderer, Texture,
        element::{
            Element, Id, Kind, RenderElement, surface::WaylandSurfaceTexture,
            texture::TextureRenderElement,
        },
        gles::GlesTexture,
        glow::GlowRenderer,
        utils::{CommitCounter, DamageSet, OpaqueRegions},
    },
    utils::{
        Buffer, Logical, Physical, Point, Rectangle, Scale, Size, Transform, user_data::UserDataMap,
    },
};

use super::SurfaceRenderElement;
use crate::backend::render::element::AsGlowRenderer;

/// One surface of the picture: the main one, or one inside of it.
#[derive(Debug, Clone)]
pub struct Piece {
    id: Id,
    context: ContextId<GlesTexture>,
    texture: GlesTexture,
    /// From the top left corner of the main surface.
    location: Point<f64, Physical>,
    scale: i32,
    transform: Transform,
    src: Rectangle<f64, Logical>,
    size: Size<i32, Logical>,
}

impl Piece {
    pub fn new<R>(
        context: &ContextId<GlesTexture>,
        element: &SurfaceRenderElement<R>,
        origin: Point<i32, Physical>,
        scale: f64,
    ) -> Option<Self>
    where
        R: Renderer + ImportAll + AsGlowRenderer,
        R::TextureId: Clone + 'static,
    {
        let element = match element {
            SurfaceRenderElement::Wayland(element) => element,
            SurfaceRenderElement::Clipped(element) => element.whole(),
            _ => return None,
        };
        let WaylandSurfaceTexture::Texture(texture) = element.texture() else {
            return None; // a plain color
        };
        let texture = R::tex_to_gl(context, texture)?;
        let (pixels, logical) = (texture.size(), element.buffer_size());
        Some(Piece {
            id: Id::new(),
            context: context.clone(),
            location: (element.location(Scale::from(scale)) - origin).to_f64(),
            scale: (pixels.w.max(pixels.h) / logical.w.max(logical.h).max(1)).max(1),
            texture,
            transform: element.transform(),
            src: element.view().src,
            size: element.view().dst,
        })
    }

    /// Whether this renderer can draw it. Others, like the one for screenshots, have their own copies.
    pub fn fits<R: AsGlowRenderer>(&self, renderer: &R) -> bool {
        self.context == renderer.glow_renderer().context_id()
    }

    pub fn context(&self) -> &ContextId<GlesTexture> {
        &self.context
    }

    pub fn element(&self, origin: Point<i32, Physical>, alpha: f32) -> KeptElement {
        KeptElement(TextureRenderElement::from_static_texture(
            self.id.clone(),
            self.context.clone(),
            origin.to_f64() + self.location,
            self.texture.clone(),
            self.scale,
            self.transform,
            Some(alpha),
            Some(self.src),
            Some(self.size),
            None,
            Kind::Unspecified,
        ))
    }
}

/// How a window last looked. That is what is left to draw once it closes.
#[derive(Debug, Default)]
pub struct LastLook(Mutex<Look>);

#[derive(Debug, Default, Clone)]
struct Look {
    closed: bool,
    geometry: Rectangle<i32, Logical>,
    /// How strongly it blurs what is behind it.
    blur: Option<usize>,
    pictures: Vec<LastPicture>,
}

/// Each renderer has its own.
#[derive(Debug, Clone)]
struct LastPicture {
    context: ContextId<GlesTexture>,
    pieces: Vec<Piece>,
    /// What it was before it lost a piece, and when that was.
    before: Option<(Vec<Piece>, Instant)>,
}

impl LastLook {
    /// Some apps take their picture apart just before they close. What is lost that late still counts.
    const FALLING_APART: Duration = Duration::from_millis(150);

    pub fn keep(
        &self,
        context: ContextId<GlesTexture>,
        pieces: Vec<Piece>,
        geometry: Rectangle<i32, Logical>,
        blur: Option<usize>,
    ) {
        let mut look = self.0.lock().unwrap();
        look.geometry = geometry;
        look.blur = blur;
        let last = look
            .pictures
            .iter_mut()
            .find(|last| last.context == context);
        let Some(last) = last else {
            look.pictures.push(LastPicture {
                context,
                pieces,
                before: None,
            });
            return;
        };
        let lost_some = pieces.len() < last.pieces.len();
        let old = mem::replace(&mut last.pieces, pieces);
        if lost_some {
            last.before = Some((old, Instant::now()));
        } else {
            last.before
                .take_if(|(_, lost)| lost.elapsed() > Self::FALLING_APART);
        }
    }

    /// The window opens. X11 windows can do that again after they were closed.
    pub fn open(&self) {
        *self.0.lock().unwrap() = Look::default();
    }

    /// The window closes: from now on it only has its last look.
    pub fn close(&self) {
        let mut look = self.0.lock().unwrap();
        look.closed = true;
        for last in &mut look.pictures {
            if let Some((pieces, lost)) = last.before.take()
                && lost.elapsed() < Self::FALLING_APART
            {
                last.pieces = pieces;
            }
        }
    }

    /// A copy to `swap` in later, when the window may already look different.
    pub fn frozen(&self) -> LastLook {
        let mut look = self.0.lock().unwrap().clone();
        look.closed = true;
        LastLook(Mutex::new(look))
    }

    pub fn swap(&self, other: &LastLook) {
        mem::swap(&mut *self.0.lock().unwrap(), &mut *other.0.lock().unwrap());
    }

    pub fn is_closed(&self) -> bool {
        self.0.lock().unwrap().closed
    }

    pub fn blur(&self) -> Option<usize> {
        self.0.lock().unwrap().blur
    }

    /// The last geometry of a closed window.
    pub fn geometry(&self) -> Option<Rectangle<i32, Logical>> {
        let look = self.0.lock().unwrap();
        look.closed.then_some(look.geometry)
    }

    /// The last picture of a closed window.
    pub fn picture(&self, context: &ContextId<GlesTexture>) -> Option<Vec<Piece>> {
        let look = self.0.lock().unwrap();
        look.closed.then(|| {
            let last = look.pictures.iter().find(|last| last.context == *context);
            last.map(|last| last.pieces.clone()).unwrap_or_default()
        })
    }
}

pub struct KeptElement(TextureRenderElement<GlesTexture>);

impl Element for KeptElement {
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

    fn transform(&self) -> Transform {
        self.0.transform()
    }

    fn damage_since(
        &self,
        scale: Scale<f64>,
        commit: Option<CommitCounter>,
    ) -> DamageSet<i32, Physical> {
        self.0.damage_since(scale, commit)
    }

    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        self.0.opaque_regions(scale)
    }

    fn alpha(&self) -> f32 {
        self.0.alpha()
    }

    fn kind(&self) -> Kind {
        self.0.kind()
    }
}

impl<R: Renderer + AsGlowRenderer> RenderElement<R> for KeptElement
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
