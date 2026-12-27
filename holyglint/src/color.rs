// SPDX-License-Identifier: GPL-3.0-only

//! Picks a color: by eye in a field with a hue strip below it, or as exact numbers for R, G and B.

use cosmic::{
    Element, Renderer, Theme,
    cosmic_theme::palette::{FromColor, Hsv, Srgb},
    iced::{
        Alignment, Color, Event, Length, Point, Rectangle, Size, mouse,
        widget::canvas::{self, Action, Cache, Canvas, Frame, Geometry, Path, gradient::Linear},
    },
    widget::{self, color_picker::color_button},
};

use crate::Message;

const SWATCH: Size = Size::new(48.0, 32.0);
const SIZE: Size = Size::new(280.0, 192.0);
const FIELD: Rectangle = Rectangle {
    x: 12.0,
    y: 12.0,
    width: 256.0,
    height: 140.0,
};
const HUE: Rectangle = Rectangle {
    x: 12.0,
    y: 164.0,
    width: 256.0,
    height: 16.0,
};

#[derive(Debug, Clone)]
pub enum Change {
    Picked(Hsv),
    /// Which of R, G and B, and what its box says now
    Typed(usize, String),
}

pub struct Picker {
    /// White, gray and black have no hue of their own, so the last one is kept here.
    hsv: Hsv,
    /// What the boxes say. An empty one leaves the color as it is.
    typed: [String; 3],
}

fn numbers(color: [f32; 3]) -> [u8; 3] {
    color.map(|c| (c * 255.0).round() as u8)
}

/// Only whole numbers, so the color is exactly what the boxes say
fn rgb(hsv: Hsv) -> [f32; 3] {
    let color = Srgb::from_color(hsv);
    numbers([color.red, color.green, color.blue]).map(|c| f32::from(c) / 255.0)
}

impl Picker {
    pub fn new(color: [f32; 3]) -> Self {
        Self {
            hsv: Hsv::from_color(Srgb::from(color)),
            typed: numbers(color).map(|c| c.to_string()),
        }
    }

    /// The color was changed somewhere else.
    pub fn follow(&mut self, color: [f32; 3]) {
        self.typed = numbers(color).map(|c| c.to_string());
        self.aim(color);
    }

    fn aim(&mut self, color: [f32; 3]) {
        let mut hsv = Hsv::from_color(Srgb::from(color));
        if hsv.value == 0.0 {
            hsv.saturation = self.hsv.saturation;
        }
        if hsv.value == 0.0 || hsv.saturation == 0.0 {
            hsv.hue = self.hsv.hue;
        }
        self.hsv = hsv;
    }

    /// Returns the new color.
    pub fn update(&mut self, change: Change, mut color: [f32; 3]) -> [f32; 3] {
        match change {
            Change::Picked(hsv) => {
                self.hsv = hsv;
                color = rgb(hsv);
                self.typed = numbers(color).map(|c| c.to_string());
            }
            Change::Typed(index, text) => {
                let text = text.trim();
                if text.is_empty() {
                    self.typed[index].clear();
                } else if let Ok(number) = text.parse::<u32>() {
                    let number = number.min(255);
                    self.typed[index] = number.to_string();
                    color[index] = number as f32 / 255.0;
                    self.aim(color);
                }
            }
        }
        color
    }

    pub fn view(&self, color: [f32; 3], open: bool) -> Element<'_, Message> {
        let space = cosmic::theme::spacing();
        let swatch = color_button(
            Some(Message::ShowPicker(!open)),
            Some(Color::from(color)),
            Length::Fill,
        )
        .width(Length::Fixed(SWATCH.width))
        .height(Length::Fixed(SWATCH.height));
        // below the swatch, and their right edges in line
        let below = Point::new(SWATCH.width - SIZE.width, SWATCH.height + 8.0);
        let mut popover = widget::popover(swatch).position(widget::popover::Position::Point(below));
        if open {
            popover = popover
                .popup(
                    widget::container(
                        Canvas::new(Field(self.hsv))
                            .width(Length::Fixed(SIZE.width))
                            .height(Length::Fixed(SIZE.height)),
                    )
                    .class(cosmic::theme::Container::Dropdown),
                )
                .on_close(Message::ShowPicker(false));
        }

        let mut row = widget::row::with_capacity(5)
            .push(widget::text::body("Color").width(Length::Fill))
            .align_y(Alignment::Center)
            .spacing(space.space_xs);
        for (index, name) in ["R", "G", "B"].into_iter().enumerate() {
            let number = widget::text_input(
                numbers(color)[index].to_string(),
                self.typed[index].as_str(),
            )
            .select_on_focus(true)
            .on_input(move |text| Message::Color(Change::Typed(index, text)))
            .width(Length::Fixed(52.0));
            row = row.push(
                widget::row::with_capacity(2)
                    .push(widget::text::body(name))
                    .push(number)
                    .align_y(Alignment::Center)
                    .spacing(space.space_xxs / 2),
            );
        }
        row.push(popover).into()
    }
}

struct Field(Hsv);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Part {
    Field,
    Hue,
}

fn part_at(at: Point) -> Part {
    if at.y < (FIELD.y + FIELD.height + HUE.y) / 2.0 {
        Part::Field
    } else {
        Part::Hue
    }
}

fn pick(old: Hsv, part: Part, at: Point) -> Hsv {
    let along = |at: f32, start: f32, length: f32| ((at - start) / length).clamp(0.0, 1.0);
    match part {
        Part::Field => Hsv::new(
            old.hue,
            along(at.x, FIELD.x, FIELD.width),
            1.0 - along(at.y, FIELD.y, FIELD.height),
        ),
        // 360 would be 0 again and jump to the other end
        Part::Hue => Hsv::new(
            along(at.x, HUE.x, HUE.width) * 359.9,
            old.saturation,
            old.value,
        ),
    }
}

impl Field {
    fn paint(&self, frame: &mut Frame) {
        let full = |hue: f32| Color::from(Srgb::from_color(Hsv::new(hue, 1.0, 1.0)));
        let hue = self.0.hue.into_positive_degrees();

        // White to the hue, and black over it from the bottom: the same as working out every pixel, but fast.
        let right = Point::new(FIELD.x + FIELD.width, FIELD.y);
        let bottom = Point::new(FIELD.x, FIELD.y + FIELD.height);
        for gradient in [
            Linear::new(FIELD.position(), right)
                .add_stop(0.0, Color::WHITE)
                .add_stop(1.0, full(hue)),
            Linear::new(FIELD.position(), bottom)
                .add_stop(0.0, Color::TRANSPARENT)
                .add_stop(1.0, Color::BLACK),
        ] {
            frame.fill_rectangle(FIELD.position(), FIELD.size(), gradient);
        }
        let strip = (0..=6).fold(
            Linear::new(HUE.position(), Point::new(HUE.x + HUE.width, HUE.y)),
            |strip, step| strip.add_stop(step as f32 / 6.0, full(step as f32 * 60.0)),
        );
        frame.fill_rectangle(HUE.position(), HUE.size(), strip);

        let [r, g, b] = rgb(self.0);
        for (at, color) in [
            (
                Point::new(
                    FIELD.x + self.0.saturation * FIELD.width,
                    FIELD.y + (1.0 - self.0.value) * FIELD.height,
                ),
                Color::from_rgb(r, g, b),
            ),
            (
                Point::new(HUE.x + hue / 360.0 * HUE.width, HUE.y + HUE.height / 2.0),
                full(hue),
            ),
        ] {
            // dark around light, to be seen on any color
            for (radius, color) in [(9.0, Color::BLACK), (8.0, Color::WHITE), (6.0, color)] {
                frame.fill(&Path::circle(at, radius), color);
            }
        }
    }
}

impl canvas::Program<Message, Theme, Renderer> for Field {
    /// What is being dragged
    type State = Option<Part>;

    fn update(
        &self,
        dragged: &mut Option<Part>,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                *dragged = cursor.position_in(bounds).map(part_at);
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                *dragged = None;
                return None;
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {}
            _ => return None,
        }
        let part = (*dragged)?;
        let at = cursor.position()?;
        let hsv = pick(self.0, part, Point::new(at.x - bounds.x, at.y - bounds.y));
        Some(Action::publish(Message::Color(Change::Picked(hsv))).and_capture())
    }

    fn draw(
        &self,
        _: &Option<Part>,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        vec![Cache::new().draw(renderer, bounds.size(), |frame| self.paint(frame))]
    }

    fn mouse_interaction(
        &self,
        dragged: &Option<Part>,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if dragged.is_some() || cursor.is_over(bounds) {
            mouse::Interaction::Crosshair
        } else {
            mouse::Interaction::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLUE: [f32; 3] = [0.0, 0.0, 1.0];

    #[test]
    fn typed_numbers_are_the_color() {
        let mut picker = Picker::new(BLUE);
        let mut typed = |index, text: &str, color| {
            let color = picker.update(Change::Typed(index, text.into()), color);
            (numbers(color), picker.typed[index].clone())
        };
        assert_eq!(typed(0, "174", BLUE), ([174, 0, 255], "174".into()));
        assert_eq!(typed(0, "999", BLUE), ([255, 0, 255], "255".into()));
        assert_eq!(typed(1, " 05", BLUE), ([0, 5, 255], "5".into()));
        // nothing yet, or nothing useful: the color stays
        assert_eq!(typed(2, "", BLUE), ([0, 0, 255], String::new()));
        for nonsense in ["-1", "ff", "99999999999", "1.5"] {
            assert_eq!(typed(2, nonsense, BLUE), ([0, 0, 255], String::new()));
        }
    }

    #[test]
    fn hue_survives_white_and_black() {
        let mut picker = Picker::new(BLUE);
        for (corner, color) in [
            (FIELD.position(), [1.0; 3]),
            (Point::new(-50.0, 151.9), [0.0; 3]),
        ] {
            let mut picked = pick(picker.hsv, Part::Field, corner);
            picked.value = picked.value.round();
            assert_eq!(picker.update(Change::Picked(picked), BLUE), color);
            picker.follow(color);
            assert_eq!(picker.hsv.hue.into_positive_degrees(), 240.0);
        }
        let back = pick(picker.hsv, Part::Field, Point::new(900.0, -900.0));
        assert_eq!(picker.update(Change::Picked(back), BLUE), BLUE);
    }

    #[test]
    fn dragging_reaches_every_edge_and_no_further() {
        let old = Hsv::new(120.0, 0.5, 0.5);
        let end = pick(old, Part::Hue, Point::new(9000.0, 0.0));
        assert!((359.0..360.0).contains(&end.hue.into_positive_degrees()));
        assert_eq!((end.saturation, end.value), (0.5, 0.5));
        let corner = pick(old, Part::Field, Point::new(-9.0, 9000.0));
        assert_eq!((corner.saturation, corner.value), (0.0, 0.0));
        assert_eq!(part_at(Point::new(20.0, 150.0)), Part::Field);
        assert_eq!(part_at(Point::new(20.0, 165.0)), Part::Hue);
    }

    #[test]
    fn numbers_come_back_from_the_field() {
        for color in [[174, 194, 195], [1, 2, 3], [255, 254, 0], [90, 90, 91]] {
            let color = color.map(|c: u8| f32::from(c) / 255.0);
            assert_eq!(rgb(Picker::new(color).hsv), color);
        }
    }
}
