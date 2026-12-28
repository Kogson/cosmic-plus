// SPDX-License-Identifier: GPL-3.0-only

//! Picks a color from anywhere on the screen. An invisible layer above everything takes the click, and a
//! magnifier next to the mouse shows the pixels live, so videos keep playing.

use std::{
    fs::File,
    os::{fd::AsFd, unix::fs::FileExt},
    time::{Duration, Instant},
};

use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    fs::{MemfdFlags, memfd_create},
    io::Errno,
};
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, WEnum, delegate_noop,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{
        wl_buffer::WlBuffer,
        wl_compositor::WlCompositor,
        wl_keyboard::{self, WlKeyboard},
        wl_output::{Transform, WlOutput},
        wl_pointer::{self, WlPointer},
        wl_region::WlRegion,
        wl_registry::{self, WlRegistry},
        wl_seat::{self, WlSeat},
        wl_shm::{Format, WlShm},
        wl_shm_pool::WlShmPool,
        wl_subcompositor::WlSubcompositor,
        wl_subsurface::WlSubsurface,
        wl_surface::WlSurface,
    },
};
use wayland_protocols::{
    ext::{
        image_capture_source::v1::client::{
            ext_image_capture_source_v1::ExtImageCaptureSourceV1,
            ext_output_image_capture_source_manager_v1::ExtOutputImageCaptureSourceManagerV1,
        },
        image_copy_capture::v1::client::{
            ext_image_copy_capture_frame_v1::{self, ExtImageCopyCaptureFrameV1},
            ext_image_copy_capture_manager_v1::{ExtImageCopyCaptureManagerV1, Options},
            ext_image_copy_capture_session_v1::{self, ExtImageCopyCaptureSessionV1},
        },
    },
    wp::{
        cursor_shape::v1::client::{
            wp_cursor_shape_device_v1::{Shape, WpCursorShapeDeviceV1},
            wp_cursor_shape_manager_v1::WpCursorShapeManagerV1,
        },
        viewporter::client::{wp_viewport::WpViewport, wp_viewporter::WpViewporter},
    },
};
use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1::{Layer, ZwlrLayerShellV1},
    zwlr_layer_surface_v1::{self, Anchor, KeyboardInteractivity, ZwlrLayerSurfaceV1},
};

/// Pixels in a row of the magnifier, an odd number so that one is in the middle
const PIXELS: i32 = 11;
/// How large each of them is shown
const ZOOM: i32 = 12;
/// The ring around them, which has the color under the mouse
const RING: i32 = 10;
const SIZE: i32 = PIXELS * ZOOM + 2 * RING;
/// From the mouse to the magnifier. It has to stay off the pixels it shows.
const GAP: i32 = 14;

/// The desktop copies the whole screen each time, so not at 180 Hz. Videos have 60 pictures per second at most.
const EVERY: Duration = Duration::from_millis(16);

const LEFT_BUTTON: u32 = 0x110;
const RIGHT_BUTTON: u32 = 0x111;
const ESCAPE: u32 = 1;

type Rgb = [u8; 3];

/// Waits until a color is picked, or returns `None` when the user changed their mind.
pub fn pick() -> Result<Option<[f32; 3]>, String> {
    let failed = |err: &dyn std::fmt::Display| format!("Picking from the screen failed: {err}");
    let connection = Connection::connect_to_env().map_err(|err| failed(&err))?;
    let (globals, mut queue) =
        registry_queue_init::<Picker>(&connection).map_err(|err| failed(&err))?;
    let qh = queue.handle();
    macro_rules! bind {
        ($versions:expr) => {
            globals
                .bind(&qh, $versions, ())
                .map_err(|err| failed(&err))?
        };
    }
    let compositor: WlCompositor = bind!(4..=6);
    let subcompositor: WlSubcompositor = bind!(1..=1);
    let layer_shell: ZwlrLayerShellV1 = bind!(1..=4);
    let viewporter: WpViewporter = bind!(1..=1);
    let _seat: WlSeat = bind!(1..=7);
    let mut picker = Picker {
        shm: bind!(1..=1),
        sources: bind!(1..=1),
        captures: bind!(1..=1),
        cursors: globals.bind(&qh, 1..=1, ()).ok(),
        layers: Vec::new(),
        mouse: None,
        capture: None,
        pressed: None,
        done: None,
    };

    let empty = memory(4).map_err(|err| failed(&err))?;
    let invisible = picker.buffer(&empty, 1, 1, Format::Argb8888, &qh);
    let nothing = compositor.create_region(&qh, ());
    for global in globals.contents().clone_list() {
        if global.interface != WlOutput::interface().name {
            continue;
        }
        let version = global.version.min(4);
        let output: WlOutput = globals.registry().bind(global.name, version, &qh, ());
        let index = picker.layers.len();
        let surface = compositor.create_surface(&qh, ());
        let name = "holyglint-pick".to_owned();
        let layer = layer_shell.get_layer_surface(
            &surface,
            Some(&output),
            Layer::Overlay,
            name,
            &qh,
            index,
        );
        layer.set_anchor(Anchor::all());
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
        let viewport = viewporter.get_viewport(&surface, &qh, ());

        let glass = compositor.create_surface(&qh, ());
        glass.set_input_region(Some(&nothing));
        let position = subcompositor.get_subsurface(&glass, &surface, &qh, ());
        position.set_desync();
        let memory = memory(SIZE * SIZE * 4).map_err(|err| failed(&err))?;
        let buffer = picker.buffer(&memory, SIZE, SIZE, Format::Argb8888, &qh);
        surface.commit();
        picker.layers.push(Sheet {
            output,
            surface,
            _layer: layer,
            viewport,
            size: (1, 1),
            invisible: invisible.clone(),
            glass: Glass {
                surface: glass,
                position,
                memory,
                buffer,
                shown: None,
            },
        });
    }

    let mut next = Instant::now();
    loop {
        queue
            .dispatch_pending(&mut picker)
            .map_err(|err| failed(&err))?;
        if let Some(picked) = picker.done {
            // Everything on the screen goes away together with the connection.
            return Ok(picked.map(|color| color.map(|c| f32::from(c) / 255.0)));
        }
        let mut wait = None;
        let idle = |c: &&mut Capture| c.memory.is_some() && !c.waiting;
        if let Some(capture) = picker.capture.as_mut().filter(idle) {
            let left = next.saturating_duration_since(Instant::now());
            if left.is_zero() {
                capture.request(&qh);
                next = Instant::now() + EVERY;
            } else {
                wait = Timespec::try_from(left).ok();
            }
        }
        queue.flush().map_err(|err| failed(&err))?;
        if let Some(reader) = queue.prepare_read() {
            let mut ready = [PollFd::new(&connection, PollFlags::IN)];
            match poll(&mut ready, wait.as_ref()) {
                Ok(0) | Err(Errno::INTR) => {}
                Ok(_) => {
                    reader.read().map_err(|err| failed(&err))?;
                }
                Err(err) => return Err(failed(&err)),
            }
        }
    }
}

/// Memory that the desktop can read and write too
fn memory(bytes: i32) -> std::io::Result<File> {
    let file = File::from(memfd_create("holyglint", MemfdFlags::CLOEXEC)?);
    file.set_len(bytes as u64)?;
    Ok(file)
}

struct Picker {
    shm: WlShm,
    sources: ExtOutputImageCaptureSourceManagerV1,
    captures: ExtImageCopyCaptureManagerV1,
    cursors: Option<WpCursorShapeManagerV1>,
    /// One for each monitor
    layers: Vec<Sheet>,
    /// Which layer it is on, and where
    mouse: Option<(usize, f64, f64)>,
    capture: Option<Capture>,
    /// The color when the button went down. It counts once the button is up, so that nothing below gets the click.
    pressed: Option<Rgb>,
    done: Option<Option<Rgb>>,
}

/// The invisible layer over a monitor
struct Sheet {
    output: WlOutput,
    surface: WlSurface,
    _layer: ZwlrLayerSurfaceV1,
    viewport: WpViewport,
    size: (u32, u32),
    invisible: WlBuffer,
    glass: Glass,
}

/// The magnifier
struct Glass {
    surface: WlSurface,
    position: WlSubsurface,
    memory: File,
    buffer: WlBuffer,
    shown: Option<Vec<Option<Rgb>>>,
}

/// The live picture of the monitor the mouse is on
struct Capture {
    layer: usize,
    session: ExtImageCopyCaptureSessionV1,
    size: (i32, i32),
    format: Option<Format>,
    transform: Transform,
    memory: Option<(File, WlBuffer)>,
    waiting: bool,
    ready: bool,
}

impl Capture {
    fn request(&mut self, qh: &QueueHandle<Picker>) {
        let Some((_, buffer)) = &self.memory else {
            return;
        };
        let frame = self.session.create_frame(qh, ());
        frame.attach_buffer(buffer);
        // Later ones only come when something changed on the screen.
        if !self.ready {
            frame.damage_buffer(0, 0, self.size.0, self.size.1);
        }
        frame.capture();
        self.waiting = true;
    }

    /// The pixels around a place on the monitor, given as fractions of its size. Those past its edge are `None`.
    fn around(&self, x: f64, y: f64) -> Option<Vec<Option<Rgb>>> {
        let (memory, _) = self.memory.as_ref().filter(|_| self.ready)?;
        let (width, height) = upright(self.transform, self.size);
        let middle = |at: f64, length: i32| ((at * f64::from(length)) as i32).clamp(0, length - 1);
        let (x, y) = (middle(x, width), middle(y, height));
        let pixel = |index: i32| {
            let x = x + index % PIXELS - PIXELS / 2;
            let y = y + index / PIXELS - PIXELS / 2;
            if !(0..width).contains(&x) || !(0..height).contains(&y) {
                return None;
            }
            let (x, y) = in_buffer(self.transform, (width, height), (x, y));
            let mut bytes = [0; 4];
            let offset = (i64::from(y) * i64::from(self.size.0) + i64::from(x)) * 4;
            memory.read_exact_at(&mut bytes, offset as u64).ok()?;
            let [a, b, c, _] = bytes;
            Some(match self.format? {
                Format::Argb8888 | Format::Xrgb8888 => [c, b, a],
                _ => [a, b, c],
            })
        };
        Some((0..PIXELS * PIXELS).map(pixel).collect())
    }
}

/// The size of a monitor the way it is looked at
fn upright(transform: Transform, (width, height): (i32, i32)) -> (i32, i32) {
    match transform {
        Transform::_90 | Transform::_270 | Transform::Flipped90 | Transform::Flipped270 => {
            (height, width)
        }
        _ => (width, height),
    }
}

/// Where a pixel is in the picture of a turned monitor
fn in_buffer(transform: Transform, size: (i32, i32), (x, y): (i32, i32)) -> (i32, i32) {
    let (right, bottom) = (size.0 - 1 - x, size.1 - 1 - y);
    match transform {
        Transform::_90 => (bottom, x),
        Transform::_180 => (right, bottom),
        Transform::_270 => (y, right),
        Transform::Flipped => (right, y),
        Transform::Flipped90 => (y, x),
        Transform::Flipped180 => (x, bottom),
        Transform::Flipped270 => (bottom, right),
        _ => (x, y),
    }
}

/// Top left of the mouse, or on the other side where that would not fit
fn glass_position(x: f64, y: f64) -> (i32, i32) {
    let place = |at: i32| {
        if at >= SIZE + GAP {
            at - SIZE - GAP
        } else {
            at + GAP
        }
    };
    (place(x as i32), place(y as i32))
}

/// A round magnifier: the pixels, a mark around the one in the middle, and a ring in its color
fn draw(pixels: &[Option<Rgb>]) -> Vec<u8> {
    let middle = pixels[pixels.len() / 2].unwrap_or_default();
    let radius = SIZE as f32 / 2.0;
    let mut picture = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (dx, dy) = (x as f32 + 0.5 - radius, y as f32 + 0.5 - radius);
            let edge = radius - dx.hypot(dy);
            let from_mark = (dx.abs().max(dy.abs()) - ZOOM as f32 / 2.0).floor();
            let ring = RING as f32;
            let [r, g, b] = if edge < 1.5 || (ring - 1.0..ring).contains(&edge) {
                [0; 3]
            } else if edge < 3.0 {
                [255; 3]
            } else if edge < ring {
                middle
            } else if from_mark == 0.0 {
                [255; 3]
            } else if from_mark == 1.0 {
                [0; 3]
            } else {
                let cell = |at: i32| ((at - RING) / ZOOM).clamp(0, PIXELS - 1);
                pixels[(cell(y) * PIXELS + cell(x)) as usize].unwrap_or_default()
            };
            // colors are premultiplied
            let alpha = edge.clamp(0.0, 1.0);
            let fade = |c: u8| (f32::from(c) * alpha).round() as u8;
            picture.extend([fade(b), fade(g), fade(r), fade(255)]);
        }
    }
    picture
}

impl Picker {
    fn buffer(
        &self,
        memory: &File,
        width: i32,
        height: i32,
        format: Format,
        qh: &QueueHandle<Self>,
    ) -> WlBuffer {
        let stride = width * 4;
        let pool = self
            .shm
            .create_pool(memory.as_fd(), stride * height, qh, ());
        let buffer = pool.create_buffer(0, width, height, stride, format, qh, ());
        pool.destroy();
        buffer
    }

    /// Watches the monitor the mouse is on.
    fn watch(&mut self, layer: usize, qh: &QueueHandle<Self>) {
        if self.capture.as_ref().is_some_and(|c| c.layer == layer) {
            return;
        }
        if let Some(old) = self.capture.take() {
            old.session.destroy();
        }
        let source = self
            .sources
            .create_source(&self.layers[layer].output, qh, ());
        let session = self
            .captures
            .create_session(&source, Options::empty(), qh, ());
        source.destroy();
        self.capture = Some(Capture {
            layer,
            session,
            size: (0, 0),
            format: None,
            transform: Transform::Normal,
            memory: None,
            waiting: false,
            ready: false,
        });
    }

    fn pixels(&self) -> Option<Vec<Option<Rgb>>> {
        let (layer, x, y) = self.mouse?;
        let (width, height) = self.layers[layer].size;
        let capture = self.capture.as_ref().filter(|c| c.layer == layer)?;
        capture.around(x / f64::from(width), y / f64::from(height))
    }

    fn show(&mut self) {
        let (Some((layer, x, y)), Some(pixels)) = (self.mouse, self.pixels()) else {
            return;
        };
        let sheet = &mut self.layers[layer];
        let (x, y) = glass_position(x, y);
        sheet.glass.position.set_position(x, y);
        // Only when it looks different, because the desktop reports that as a change on the screen again.
        if sheet.glass.shown.as_ref() != Some(&pixels) {
            // shortcut: written while the desktop may still read it, use two buffers if the magnifier ever flickers
            let _ = sheet.glass.memory.write_all_at(&draw(&pixels), 0);
            sheet.glass.surface.attach(Some(&sheet.glass.buffer), 0, 0);
            sheet.glass.surface.damage_buffer(0, 0, SIZE, SIZE);
            sheet.glass.surface.commit();
            sheet.glass.shown = Some(pixels);
        }
        sheet.surface.commit();
    }

    fn hide(&mut self, layer: usize) {
        let glass = &mut self.layers[layer].glass;
        glass.surface.attach(None, 0, 0);
        glass.surface.commit();
        glass.shown = None;
    }
}

impl Dispatch<WlPointer, ()> for Picker {
    fn event(
        state: &mut Self,
        pointer: &WlPointer,
        event: wl_pointer::Event,
        (): &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        match event {
            wl_pointer::Event::Enter {
                serial,
                surface,
                surface_x,
                surface_y,
            } => {
                let Some(layer) = state.layers.iter().position(|s| s.surface == surface) else {
                    return;
                };
                if let Some(cursors) = &state.cursors {
                    let device = cursors.get_pointer(pointer, qh, ());
                    device.set_shape(serial, Shape::Default);
                    device.destroy();
                }
                state.mouse = Some((layer, surface_x, surface_y));
                state.watch(layer, qh);
                state.show();
            }
            wl_pointer::Event::Motion {
                surface_x,
                surface_y,
                ..
            } => {
                if let Some((_, x, y)) = &mut state.mouse {
                    (*x, *y) = (surface_x, surface_y);
                }
                state.show();
            }
            wl_pointer::Event::Leave { .. } => {
                if let Some((layer, ..)) = state.mouse.take() {
                    state.hide(layer);
                }
            }
            wl_pointer::Event::Button {
                button,
                state: WEnum::Value(now),
                ..
            } => match (button, now) {
                (LEFT_BUTTON, wl_pointer::ButtonState::Pressed) => {
                    state.pressed = state.pixels().and_then(|all| all[all.len() / 2]);
                }
                (LEFT_BUTTON, wl_pointer::ButtonState::Released) => {
                    // Without a picture this gives up, so the screen never seems frozen.
                    state.done = Some(state.pressed);
                }
                (RIGHT_BUTTON, wl_pointer::ButtonState::Released) => state.done = Some(None),
                _ => {}
            },
            _ => {}
        }
    }
}

impl Dispatch<WlKeyboard, ()> for Picker {
    fn event(
        state: &mut Self,
        _: &WlKeyboard,
        event: wl_keyboard::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_keyboard::Event::Key { key: ESCAPE, .. } = event {
            state.done = Some(None);
        }
    }
}

impl Dispatch<WlSeat, ()> for Picker {
    fn event(
        _: &mut Self,
        seat: &WlSeat,
        event: wl_seat::Event,
        (): &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_seat::Event::Capabilities {
            capabilities: WEnum::Value(has),
        } = event
        {
            if has.contains(wl_seat::Capability::Pointer) {
                seat.get_pointer(qh, ());
            }
            if has.contains(wl_seat::Capability::Keyboard) {
                seat.get_keyboard(qh, ());
            }
        }
    }
}

impl Dispatch<ZwlrLayerSurfaceV1, usize> for Picker {
    fn event(
        state: &mut Self,
        layer: &ZwlrLayerSurfaceV1,
        event: zwlr_layer_surface_v1::Event,
        index: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            zwlr_layer_surface_v1::Event::Configure {
                serial,
                width,
                height,
            } => {
                layer.ack_configure(serial);
                let sheet = &mut state.layers[*index];
                sheet.size = (width.max(1), height.max(1));
                sheet
                    .viewport
                    .set_destination(sheet.size.0 as i32, sheet.size.1 as i32);
                sheet.surface.attach(Some(&sheet.invisible), 0, 0);
                sheet.surface.damage_buffer(0, 0, 1, 1);
                sheet.surface.commit();
            }
            // the monitor is gone, or the desktop doesn't want this
            zwlr_layer_surface_v1::Event::Closed => state.done = Some(None),
            _ => {}
        }
    }
}

impl Dispatch<ExtImageCopyCaptureSessionV1, ()> for Picker {
    fn event(
        state: &mut Self,
        session: &ExtImageCopyCaptureSessionV1,
        event: ext_image_copy_capture_session_v1::Event,
        (): &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        use ext_image_copy_capture_session_v1::Event;
        // the last one may still have something to say
        let Some(mut capture) = state.capture.take_if(|c| c.session == *session) else {
            return;
        };
        match event {
            Event::BufferSize { width, height } => {
                capture.size = (width as i32, height as i32);
                capture.format = None;
            }
            Event::ShmFormat {
                format: WEnum::Value(format),
            } if matches!(
                format,
                Format::Argb8888 | Format::Xrgb8888 | Format::Abgr8888 | Format::Xbgr8888
            ) =>
            {
                capture.format.get_or_insert(format);
            }
            Event::Done => {
                let (width, height) = capture.size;
                capture.ready = false;
                capture.memory = capture.format.and_then(|format| {
                    let memory = memory(width * height * 4).ok()?;
                    let buffer = state.buffer(&memory, width, height, format, qh);
                    Some((memory, buffer))
                });
            }
            Event::Stopped => capture.memory = None,
            _ => {}
        }
        state.capture = Some(capture);
    }
}

impl Dispatch<ExtImageCopyCaptureFrameV1, ()> for Picker {
    fn event(
        state: &mut Self,
        frame: &ExtImageCopyCaptureFrameV1,
        event: ext_image_copy_capture_frame_v1::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use ext_image_copy_capture_frame_v1::Event;
        let Some(capture) = &mut state.capture else {
            return;
        };
        match event {
            Event::Transform {
                transform: WEnum::Value(transform),
            } => capture.transform = transform,
            Event::Ready => {
                frame.destroy();
                capture.waiting = false;
                capture.ready = true;
                state.show();
            }
            Event::Failed { .. } => {
                frame.destroy();
                capture.waiting = false;
                capture.ready = false;
            }
            _ => {}
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Picker {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(Picker: WlCompositor);
delegate_noop!(Picker: WlSubcompositor);
delegate_noop!(Picker: WlSubsurface);
delegate_noop!(Picker: WlRegion);
delegate_noop!(Picker: WlShmPool);
delegate_noop!(Picker: WpViewporter);
delegate_noop!(Picker: WpViewport);
delegate_noop!(Picker: WpCursorShapeManagerV1);
delegate_noop!(Picker: WpCursorShapeDeviceV1);
delegate_noop!(Picker: ZwlrLayerShellV1);
delegate_noop!(Picker: ExtImageCaptureSourceV1);
delegate_noop!(Picker: ExtOutputImageCaptureSourceManagerV1);
delegate_noop!(Picker: ExtImageCopyCaptureManagerV1);
delegate_noop!(Picker: ignore WlShm);
delegate_noop!(Picker: ignore WlBuffer);
delegate_noop!(Picker: ignore WlOutput);
delegate_noop!(Picker: ignore WlSurface);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magnifier_never_covers_the_pixels_it_shows() {
        let reach = PIXELS / 2 + 1;
        for x in [0.0, 5.0, 165.0, 166.0, 167.0, 2559.0] {
            for y in [0.0, 166.0, 1439.0] {
                let (left, top) = glass_position(x, y);
                assert!(left >= 0 && top >= 0);
                let apart = |at: f64, start: i32| {
                    at as i32 + reach < start || start + SIZE < at as i32 - reach
                };
                assert!(apart(x, left) && apart(y, top), "{x} {y}");
            }
        }
        assert_eq!(
            glass_position(500.0, 400.0),
            (500 - SIZE - GAP, 400 - SIZE - GAP)
        );
    }

    #[test]
    fn turned_monitors_are_read_inside_their_picture() {
        use Transform::*;
        let native = (30, 20);
        for transform in [
            Normal, _90, _180, _270, Flipped, Flipped90, Flipped180, Flipped270,
        ] {
            let size = upright(transform, native);
            let mut seen = std::collections::HashSet::new();
            for x in 0..size.0 {
                for y in 0..size.1 {
                    let (x, y) = in_buffer(transform, size, (x, y));
                    assert!((0..native.0).contains(&x) && (0..native.1).contains(&y));
                    seen.insert((x, y));
                }
            }
            assert_eq!(seen.len(), 600, "every pixel once");
        }
    }

    #[test]
    fn magnifier_shows_the_color_in_ring_and_middle() {
        let mut pixels = vec![Some([0, 0, 255]); (PIXELS * PIXELS) as usize];
        pixels[(PIXELS * PIXELS / 2) as usize] = Some([200, 50, 40]);
        pixels[(PIXELS * 5) as usize] = None; // past the edge of the monitor
        let picture = draw(&pixels);
        let at = |x: i32, y: i32| {
            let start = ((y * SIZE + x) * 4) as usize;
            picture[start..start + 4].to_vec()
        };
        assert_eq!(at(SIZE / 2, SIZE / 2), [40, 50, 200, 255]);
        assert_eq!(at(SIZE / 2, 5), [40, 50, 200, 255], "the ring");
        assert_eq!(at(SIZE / 2, 30), [255, 0, 0, 255]);
        assert_eq!(at(0, 0), [0; 4], "it is round");
    }
}
