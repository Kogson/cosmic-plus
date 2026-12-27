// SPDX-License-Identifier: GPL-3.0-only

//! A little copy of the desktop with windows, a popup and the bar. Dragging the dot moves the light,
//! and the windows can be moved, resized, closed and added too.

use std::cell::RefCell;

use cosmic::{
    Element, Renderer, Theme,
    iced::core::{
        alignment::Vertical,
        image::Id,
        text::{self, Paragraph},
    },
    iced::{
        Color, Event, Length, Point, Rectangle, Size, Vector, mouse,
        widget::canvas::{self, Action, Cache, Canvas, Frame, Geometry, LineCap, Path, Stroke},
        window,
    },
    widget::image::Handle,
};
use cosmic_comp_config::glint::GlintConfig;

use crate::{
    Message, wallpaper,
    windows::{Change, Edges, Window},
};

/// Size of the pretend screen
const SCREEN: Size = Size::new(1600.0, 900.0);
const BAR: Rectangle = Rectangle {
    x: 20.0,
    y: 810.0,
    width: 1560.0,
    height: 70.0,
};
/// Space around it, so the dot stays visible at the edges
const MARGIN: f32 = 12.0;
/// How close to a center line the dot jumps onto it, in pixels
const SNAP: f32 = 8.0;
const ADD: &str = "click me!";
/// How far from the middle of the dot or a button a click still counts, in pixels
const TOUCH: f32 = 10.0;
/// The same for the edges of a window
const EDGE: f32 = 5.0;

pub fn view<'a>(
    glint: GlintConfig,
    center_lines: bool,
    windows: &'a [Window],
    can_drag: bool,
    wallpaper: Option<Handle>,
) -> Element<'a, Message> {
    // Canvases draw pictures on top of everything else, so the wallpaper needs its own one below.
    cosmic::iced::widget::stack![
        Canvas::new(Backdrop(wallpaper))
            .width(Length::Fill)
            .height(Length::Fill),
        Canvas::new(Preview {
            glint,
            center_lines,
            windows,
            can_drag,
        })
        .width(Length::Fill)
        .height(Length::Fill),
    ]
    .into()
}

struct Backdrop(Option<Handle>);

/// The wallpaper with exactly the pixels it has on the screen. Otherwise iced scales it again for every frame,
/// which makes everything lag in a big window.
#[derive(Default)]
struct Fitted {
    screen_scale: Option<f32>,
    copy: RefCell<Option<(Id, [u32; 2], Handle)>>,
}

impl canvas::Program<Message, Theme, Renderer> for Backdrop {
    type State = Fitted;

    fn update(
        &self,
        fitted: &mut Fitted,
        event: &Event,
        _: Rectangle,
        _: mouse::Cursor,
    ) -> Option<Action<Message>> {
        let Event::Window(window::Event::Rescaled(scale)) = event else {
            return None;
        };
        fitted.screen_scale = Some(*scale);
        Some(Action::request_redraw())
    }

    fn draw(
        &self,
        fitted: &Fitted,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let area = screen(bounds);
        let Some(picture) = &self.0 else {
            let dark = Color::from(theme.cosmic().palette.neutral_0);
            frame.fill_rectangle(area.position(), area.size(), dark);
            return vec![frame.into_geometry()];
        };
        let scale = fitted.screen_scale.unwrap_or(1.0);
        let pixels = [area.width, area.height].map(|side| (side * scale).round().max(1.0) as u32);
        let mut copy = fitted.copy.borrow_mut();
        if !matches!(&*copy, Some((id, size, _)) if *id == picture.id() && *size == pixels) {
            *copy = wallpaper::resized(picture, pixels).map(|new| (picture.id(), pixels, new));
        }
        if let Some((_, _, copy)) = &*copy {
            let [width, height] = pixels.map(|side| side as f32 / scale);
            frame.draw_image(
                Rectangle::new(area.position(), Size::new(width, height)),
                copy,
            );
        }
        vec![frame.into_geometry()]
    }
}

struct Preview<'a> {
    glint: GlintConfig,
    center_lines: bool,
    windows: &'a [Window],
    can_drag: bool,
}

/// The pretend screen inside the widget: as large as fits, in the middle, on whole pixels
fn screen(widget: Rectangle) -> Rectangle {
    let scale = ((widget.width - 2.0 * MARGIN) / SCREEN.width)
        .min((widget.height - 2.0 * MARGIN) / SCREEN.height)
        .max(0.01);
    let size = SCREEN * scale;
    let middle = |start: f32, space: f32| (start + space / 2.0).round() - start;
    Rectangle::new(
        Point::new(
            middle(widget.x, widget.width - size.width),
            middle(widget.y, widget.height - size.height),
        ),
        size,
    )
}

/// Something from the pretend screen inside the widget. On whole pixels, or the overlapping pieces of the
/// straight lines would show as dots.
fn shown(screen: Rectangle, shape: Rectangle) -> Rectangle {
    let scale = screen.width / SCREEN.width;
    Rectangle {
        x: screen.x + (shape.x * scale).round(),
        y: screen.y + (shape.y * scale).round(),
        width: (shape.width * scale).round(),
        height: (shape.height * scale).round(),
    }
}

fn close_button(window: Rectangle) -> Point {
    Point::new(window.x + window.width - 12.0, window.y + 12.0)
}

/// The + and the words next to it, together in the middle of the bar
struct AddButton {
    plus: Point,
    radius: f32,
    words: Point,
    text_size: f32,
    area: Rectangle,
}

fn add_button(screen: Rectangle) -> AddButton {
    let bar = shown(screen, BAR);
    let radius = bar.height * 0.36;
    let gap = radius * 0.8;
    let text_size = (bar.height * 0.6).max(8.0);
    let words = <Renderer as text::Renderer>::Paragraph::with_text(text::Text {
        content: ADD,
        bounds: Size::INFINITE,
        size: text_size.into(),
        line_height: text::LineHeight::default(),
        font: cosmic::font::default(),
        align_x: text::Alignment::Left,
        align_y: Vertical::Center,
        shaping: text::Shaping::default(),
        wrapping: text::Wrapping::None,
        ellipsize: text::Ellipsize::None,
    });
    let width = 2.0 * radius + gap + words.min_width();
    let left = bar.center_x() - width / 2.0;
    AddButton {
        plus: Point::new(left + radius, bar.center_y()),
        radius,
        words: Point::new(left + 2.0 * radius + gap, bar.center_y()),
        text_size,
        area: Rectangle::new(Point::new(left, bar.y), Size::new(width, bar.height)),
    }
}

fn dot(screen: Rectangle, light: [f32; 2]) -> Point {
    Point::new(
        screen.x + light[0] * screen.width,
        screen.y + light[1] * screen.height,
    )
}

fn light_at(screen: Rectangle, cursor: Point) -> [f32; 2] {
    [
        ((cursor.x - screen.x) / screen.width).clamp(0.0, 1.0),
        ((cursor.y - screen.y) / screen.height).clamp(0.0, 1.0),
    ]
}

/// Each direction on its own, so the light can also stay in the middle of just one
fn snap(screen: Rectangle, light: [f32; 2]) -> [f32; 2] {
    let near = |light: f32, length: f32| {
        if ((light - 0.5) * length).abs() <= SNAP {
            0.5
        } else {
            light
        }
    };
    [near(light[0], screen.width), near(light[1], screen.height)]
}

/// 1 up to `start`, 0 from `end` on. The ranges below are the same as in cosmic-comp's rounded_outline.frag.
fn fade(value: f32, start: f32, end: f32) -> f32 {
    let t = ((value - start) / (end - start)).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

fn glow(at: Point, middle: Point, reach: f32) -> f32 {
    fade(at.distance(middle) / reach, 0.1, 1.0)
}

/// Points around a rounded rectangle, close enough together to color each piece on its own
fn outline(area: Rectangle, radius: f32) -> Vec<Point> {
    let mut points = Vec::new();
    let (right, bottom) = (area.x + area.width, area.y + area.height);
    let corners = [
        (right - radius, area.y + radius, -90.0_f32),
        (right - radius, bottom - radius, 0.0),
        (area.x + radius, bottom - radius, 90.0),
        (area.x + radius, area.y + radius, 180.0),
    ];
    for (x, y, start) in corners {
        for step in 0..=6 {
            let angle = (start + step as f32 * 15.0).to_radians();
            let next = Point::new(x + radius * angle.cos(), y + radius * angle.sin());
            extend_to(&mut points, next);
        }
    }
    let first = points[0];
    extend_to(&mut points, first);
    points
}

fn extend_to(points: &mut Vec<Point>, next: Point) {
    if let Some(&last) = points.last() {
        let pieces = (last.distance(next) / 6.0).ceil().max(1.0);
        for piece in 1..pieces as usize {
            points.push(last + (next - last) * (piece as f32 / pieces));
        }
    }
    points.push(next);
}

/// Two lines through `at`, one of them ends at `arm` from there
fn cross(frame: &mut Frame, at: Point, arm: Vector, color: Color) {
    for arm in [arm, Vector::new(-arm.y, arm.x)] {
        let stroke = Stroke::default().with_color(color).with_width(1.5);
        frame.stroke(&Path::line(at - arm, at + arm), stroke);
    }
}

/// What the mouse can do something with
#[derive(Debug, Clone, Copy, PartialEq)]
enum Target {
    Light,
    Add,
    Close(u32),
    Window(Window, Edges),
}

/// What is being dragged, and what it was like when that started. The preview itself can be a few messages behind.
enum Drag {
    /// From the mouse to the middle of the dot
    Light(Vector),
    Window(Window, Edges, Point),
}

impl Preview<'_> {
    fn target(&self, screen: Rectangle, at: Point) -> Option<Target> {
        if at.distance(dot(screen, self.glint.light)) <= TOUCH {
            return Some(Target::Light);
        }
        if add_button(screen).area.expand(4.0).contains(at) {
            return Some(Target::Add);
        }
        self.windows.iter().rev().find_map(|&window| {
            let area = shown(screen, window.area);
            if !area.expand(EDGE).contains(at) {
                None
            } else if at.distance(close_button(area)) <= TOUCH - 2.0 {
                Some(Target::Close(window.id))
            } else {
                Some(Target::Window(window, Edges::near(at, area, EDGE)))
            }
        })
    }

    fn paint(&self, frame: &mut Frame, theme: &Theme, bounds: Rectangle) {
        let glint = self.glint;
        let cosmic = theme.cosmic();
        // the active window's outline, chosen like cosmic-comp does
        let line = Color::from(cosmic.window_hint.map_or(cosmic.accent_color(), Into::into));
        let area = screen(bounds);
        let scale = area.width / SCREEN.width;

        let round = |area: Rectangle, radius: f32| {
            Path::rounded_rectangle(area.position(), area.size(), radius.into())
        };
        let windows = self.windows.iter().map(|window| {
            let shiny = if window.popup {
                glint.popups
            } else {
                glint.windows
            };
            (shiny, false, true, window.area, 24.0)
        });
        let bar = (glint.bar, glint.bar_outline, false, BAR, 35.0);
        let text = Color::from(cosmic.on_bg_color());
        for (shiny, open_below, closeable, shape, radius) in windows.chain([bar]) {
            let on_screen = shown(area, shape);
            frame.fill(
                &round(on_screen, radius * scale),
                Color::from(cosmic.background(false).base),
            );

            let light = [
                glint.light[0] * SCREEN.width - shape.x,
                glint.light[1] * SCREEN.height - shape.y,
            ];
            let ([x, y], reach) = glint.spot([shape.width, shape.height], light);
            let spot = Point::new(shape.x + x, shape.y + y);
            let opposite = Point::new(shape.x + shape.width - x, shape.y + shape.height - y);
            for piece in outline(on_screen, radius * scale).windows(2) {
                let at = Point::new((piece[0].x - area.x) / scale, (piece[0].y - area.y) / scale);
                let shine = if shiny && glint.enabled {
                    glint.brightness
                        * glow(at, spot, reach).max(glint.reflection * glow(at, opposite, reach))
                } else {
                    0.0
                };
                let mix = |from: f32, to: f32| from + (to - from) * shine;
                let alpha = if open_below {
                    fade((at.y - shape.y) / shape.height, 0.5, 0.9)
                } else {
                    1.0
                };
                let color = Color::from_rgba(
                    mix(line.r, glint.color[0]),
                    mix(line.g, glint.color[1]),
                    mix(line.b, glint.color[2]),
                    alpha,
                );
                frame.stroke(
                    &Path::line(piece[0], piece[1]),
                    Stroke::default()
                        .with_color(color)
                        .with_width(2.0)
                        .with_line_cap(LineCap::Square),
                );
            }
            if closeable {
                let at = close_button(on_screen);
                cross(frame, at, Vector::new(3.0, 3.0), text);
            }
        }

        let add = add_button(area);
        let button = Color::from(cosmic.background(false).component.hover);
        frame.fill(&Path::circle(add.plus, add.radius), button);
        let arm = Vector::new((add.radius * 0.6).max(3.0), 0.0);
        cross(frame, add.plus, arm, text);
        frame.fill_text(canvas::Text {
            content: ADD.into(),
            position: add.words,
            color: text,
            size: add.text_size.into(),
            font: cosmic::font::default(),
            align_y: Vertical::Center,
            ..Default::default()
        });

        if self.center_lines {
            // in the middle of a pixel, so the thin line is sharp
            let middle = Point::new(
                area.x + (area.width / 2.0).floor() + 0.5,
                area.y + (area.height / 2.0).floor() + 0.5,
            );
            let (right, bottom) = (area.x + area.width, area.y + area.height);
            // dark below light, to be seen on any wallpaper
            for (width, color) in [(3.0, Color::BLACK), (1.0, Color::WHITE)] {
                let stroke = Stroke::default()
                    .with_color(Color { a: 0.6, ..color })
                    .with_width(width);
                for (from, to) in [
                    (Point::new(middle.x, area.y), Point::new(middle.x, bottom)),
                    (Point::new(area.x, middle.y), Point::new(right, middle.y)),
                ] {
                    frame.stroke(&Path::line(from, to), stroke);
                }
            }
        }

        let dot = dot(area, glint.light);
        let light = Color::from(glint.color);
        for (radius, alpha) in [(11.0, 0.15), (8.0, 0.3), (5.0, 1.0)] {
            frame.fill(&Path::circle(dot, radius), Color { a: alpha, ..light });
        }
        frame.stroke(
            &Path::circle(dot, 5.0),
            Stroke::default().with_color(line).with_width(1.0),
        );
    }
}

impl canvas::Program<Message, Theme, Renderer> for Preview<'_> {
    type State = Option<Drag>;

    fn update(
        &self,
        drag: &mut Option<Drag>,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        if let Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) = event {
            *drag = None;
            return None;
        }
        let screen = screen(bounds);
        let at = cursor.position()?;
        let at = Point::new(at.x - bounds.x, at.y - bounds.y);
        let message = match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if self.can_drag && cursor.is_over(bounds) =>
            {
                match self.target(screen, at)? {
                    Target::Light => {
                        *drag = Some(Drag::Light(dot(screen, self.glint.light) - at));
                        return Some(Action::capture());
                    }
                    Target::Add => Message::Windows(Change::Add),
                    Target::Close(id) => Message::Windows(Change::Close(id)),
                    Target::Window(window, edges) => {
                        *drag = Some(Drag::Window(window, edges, at));
                        Message::Windows(Change::Place(window.id, window.area))
                    }
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => match drag.as_ref()? {
                Drag::Light(to_dot) => {
                    let mut light = light_at(screen, at + *to_dot);
                    if self.center_lines {
                        light = snap(screen, light);
                    }
                    Message::Set(GlintConfig {
                        light,
                        ..self.glint
                    })
                }
                Drag::Window(window, edges, from) => {
                    let by = (at - *from) * (SCREEN.width / screen.width);
                    Message::Windows(Change::Place(window.id, edges.drag(window.area, by)))
                }
            },
            _ => return None,
        };
        Some(Action::publish(message).and_capture())
    }

    fn draw(
        &self,
        _: &Option<Drag>,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        // One finished picture. For loose shapes, iced repaints what is below once for almost each of them,
        // and it takes straight lines for 0 pixels wide and leaves old ones behind.
        let paint = |frame: &mut Frame| self.paint(frame, theme, bounds);
        vec![Cache::new().draw(renderer, bounds.size(), paint)]
    }

    fn mouse_interaction(
        &self,
        drag: &Option<Drag>,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        let target = || {
            let at = cursor.position_in(bounds).filter(|_| self.can_drag)?;
            self.target(screen(bounds), at)
        };
        match (drag, target()) {
            (Some(Drag::Window(_, edges, _)), _) if *edges != Edges::default() => edges.cursor(),
            (Some(_), _) => mouse::Interaction::Grabbing,
            (None, Some(Target::Light)) => mouse::Interaction::Grab,
            (None, Some(Target::Add | Target::Close(_))) => mouse::Interaction::Pointer,
            (None, Some(Target::Window(_, edges))) => edges.cursor(),
            (None, None) => mouse::Interaction::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dot_and_light_match() {
        for size in [Size::new(500.0, 260.0), Size::new(200.0, 260.0)] {
            let screen = screen(Rectangle::new(Point::new(24.3, 500.7), size));
            for light in [[0.5, 0.0], [0.0, 1.0], [0.25, 0.75]] {
                let [x, y] = light_at(screen, dot(screen, light));
                assert!((x - light[0]).abs() < 1e-4 && (y - light[1]).abs() < 1e-4);
            }
            // dragged far outside
            assert_eq!(light_at(screen, Point::new(-900.0, 9000.0)), [0.0, 1.0]);
        }
    }

    #[test]
    fn mouse_finds_what_is_on_top() {
        let window = |id, popup, x| Window {
            id,
            area: Rectangle::new(Point::new(x, 200.0), Size::new(600.0, 400.0)),
            popup,
        };
        // the right one covers a part of the left one
        let windows = [window(7, false, 200.0), window(8, true, 600.0)];
        let preview = Preview {
            glint: GlintConfig::default(),
            center_lines: false,
            windows: &windows,
            can_drag: true,
        };
        // half the size of the pretend screen
        let screen = Rectangle::new(Point::new(10.0, 10.0), Size::new(800.0, 450.0));
        let at = |x: f32, y: f32| preview.target(screen, Point::new(10.0 + x, 10.0 + y));
        let holds = |target, id| match target {
            Some(Target::Window(window, edges)) if window.id == id => edges.cursor(),
            other => panic!("{other:?}"),
        };
        use mouse::Interaction::{Grab, ResizingDiagonallyUp, ResizingHorizontally};
        assert_eq!(at(405.0, 5.0), Some(Target::Light));
        assert_eq!(at(700.0, 30.0), None, "the light stays where it is");
        // the + and the words are one button, in the middle of the bar
        assert_eq!(at(400.0, 422.0), Some(Target::Add));
        let button = add_button(screen).area;
        assert!((button.center_x() - 410.0).abs() < 0.01 && button.width > 40.0);
        assert_eq!(at(39.0, 422.0), None);
        assert_eq!(holds(at(200.0, 200.0), 7), Grab);
        assert_eq!(holds(at(98.0, 200.0), 7), ResizingHorizontally);
        assert_eq!(holds(at(101.0, 299.0), 7), ResizingDiagonallyUp);
        assert_eq!(
            holds(at(388.0, 112.0), 8),
            Grab,
            "covers the other's button"
        );
        assert_eq!(at(588.0, 112.0), Some(Target::Close(8)));
        let front = [windows[1], windows[0]];
        let preview = Preview {
            windows: &front,
            ..preview
        };
        let at = preview.target(screen, Point::new(398.0, 122.0));
        assert_eq!(at, Some(Target::Close(7)));
    }

    #[test]
    fn dot_jumps_onto_close_center_lines() {
        let screen = Rectangle::new(Point::new(30.0, 12.0), Size::new(400.0, 200.0));
        let dragged =
            |x: f32, y: f32| snap(screen, light_at(screen, Point::new(230.0 + x, 112.0 + y)));
        assert_eq!(dragged(7.0, -7.0), [0.5, 0.5]);
        assert_eq!(dragged(-7.0, 50.0), [0.5, 0.75]);
        assert_eq!(dragged(100.0, 7.0), [0.75, 0.5]);
        assert_eq!(dragged(-10.0, 10.0), [0.475, 0.55]);
    }

    #[test]
    fn fade_goes_from_one_to_zero() {
        let values = [0.0, 0.5, 0.7, 0.9, 2.0].map(|value| fade(value, 0.5, 0.9));
        assert_eq!((values[0], values[1]), (1.0, 1.0));
        assert!((values[2] - 0.5).abs() < 1e-4);
        assert_eq!((values[3], values[4]), (0.0, 0.0));
    }

    #[test]
    fn outline_is_closed_and_fine_enough() {
        let points = outline(
            Rectangle::new(Point::new(10.0, 20.0), Size::new(700.0, 60.0)),
            30.0,
        );
        assert!(points[0].distance(points[points.len() - 1]) < 0.01);
        assert!(points.windows(2).all(|p| p[0].distance(p[1]) <= 6.1));
    }
}
