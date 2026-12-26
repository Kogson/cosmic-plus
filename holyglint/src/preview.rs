// SPDX-License-Identifier: GPL-3.0-only

//! A little copy of the desktop with a window, a popup and the bar. Dragging the dot moves the light.

use cosmic::{
    Element, Renderer, Theme,
    iced::{
        Color, Event, Length, Point, Rectangle, Size, mouse,
        widget::canvas::{self, Action, Canvas, Frame, Geometry, LineCap, Path, Stroke},
    },
};
use cosmic_comp_config::glint::GlintConfig;

use cosmic::widget::image::Handle;

use crate::Message;

/// Size of the pretend screen
const SCREEN: Size = Size::new(1600.0, 900.0);
/// Space around it, so the dot stays visible at the edges
const MARGIN: f32 = 12.0;
/// How close to a center line the dot jumps onto it, in pixels
const SNAP: f32 = 8.0;

// shortcut: only the mouse can move the light, add two sliders before publishing the app for everyone
pub fn view(
    glint: GlintConfig,
    center_lines: bool,
    wallpaper: Option<Handle>,
) -> Element<'static, Message> {
    let height = Length::Fixed(260.0);
    // Canvases draw pictures on top of everything else, so the wallpaper needs its own one below.
    cosmic::iced::widget::stack![
        Canvas::new(Backdrop(wallpaper))
            .width(Length::Fill)
            .height(height),
        Canvas::new(Preview {
            glint,
            center_lines
        })
        .width(Length::Fill)
        .height(height),
    ]
    .into()
}

struct Backdrop(Option<Handle>);

impl canvas::Program<Message, Theme, Renderer> for Backdrop {
    type State = ();

    fn draw(
        &self,
        (): &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let area = screen(bounds);
        match &self.0 {
            Some(picture) => frame.draw_image(area, picture),
            None => frame.fill_rectangle(
                area.position(),
                area.size(),
                Color::from(theme.cosmic().palette.neutral_0),
            ),
        }
        vec![frame.into_geometry()]
    }
}

struct Preview {
    glint: GlintConfig,
    center_lines: bool,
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

impl canvas::Program<Message, Theme, Renderer> for Preview {
    /// Whether the dot is being dragged
    type State = bool;

    fn update(
        &self,
        dragging: &mut bool,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                *dragging = cursor.is_over(bounds);
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                *dragging = false;
                return None;
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {}
            _ => return None,
        }
        let position = cursor.position().filter(|_| *dragging)?;
        let inside = Point::new(position.x - bounds.x, position.y - bounds.y);
        let screen = screen(bounds);
        let mut light = light_at(screen, inside);
        if self.center_lines {
            light = snap(screen, light);
        }
        Some(
            Action::publish(Message::Set(GlintConfig {
                light,
                ..self.glint
            }))
            .and_capture(),
        )
    }

    fn draw(
        &self,
        _: &bool,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let glint = self.glint;
        let cosmic = theme.cosmic();
        // the active window's outline, chosen like cosmic-comp does
        let line = Color::from(cosmic.window_hint.map_or(cosmic.accent_color(), Into::into));
        let mut frame = Frame::new(renderer, bounds.size());
        // Repaints all of the preview: iced takes straight lines for 0 pixels wide and leaves old ones behind.
        frame.fill_rectangle(Point::ORIGIN, bounds.size(), Color::TRANSPARENT);
        let area = screen(bounds);
        let scale = area.width / SCREEN.width;

        let round = |area: Rectangle, radius: f32| {
            Path::rounded_rectangle(area.position(), area.size(), radius.into())
        };
        let shapes = [
            (
                glint.windows,
                false,
                Rectangle::new(Point::new(180.0, 130.0), Size::new(760.0, 500.0)),
                24.0,
            ),
            (
                glint.popups,
                false,
                Rectangle::new(Point::new(1190.0, 380.0), Size::new(360.0, 400.0)),
                24.0,
            ),
            (
                glint.bar,
                glint.bar_outline,
                Rectangle::new(Point::new(20.0, 810.0), Size::new(1560.0, 70.0)),
                35.0,
            ),
        ];
        for (shiny, open_below, shape, radius) in shapes {
            // whole pixels, or the overlapping pieces of the straight lines would show as dots
            let on_screen = Rectangle {
                x: area.x + (shape.x * scale).round(),
                y: area.y + (shape.y * scale).round(),
                width: (shape.width * scale).round(),
                height: (shape.height * scale).round(),
            };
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
        }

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
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        dragging: &bool,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if *dragging {
            mouse::Interaction::Grabbing
        } else if cursor.is_over(bounds) {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::default()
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
