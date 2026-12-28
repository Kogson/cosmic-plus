// SPDX-License-Identifier: GPL-3.0-only

//! The pretend windows in the preview, to try the light on. All sizes are in pixels of the pretend screen.

use cosmic::iced::{Point, Rectangle, Size, Vector, mouse::Interaction};

/// Where windows can be: above the bar, so none of them gets lost
const DESKTOP: Size = Size::new(1600.0, 800.0);
const SMALLEST: Size = Size::new(260.0, 160.0);
const NEW: Size = Size::new(560.0, 380.0);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Window {
    pub id: u32,
    pub area: Rectangle,
    /// Shows the light on popups and menus instead of windows
    pub popup: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum Change {
    Add,
    Close(u32),
    /// Also brings it to the front
    Place(u32, Rectangle),
}

pub struct Windows {
    /// The last one is in front.
    list: Vec<Window>,
    next_id: u32,
}

impl Default for Windows {
    fn default() -> Self {
        let window = |id, popup, x, y, width, height| Window {
            id,
            area: Rectangle::new(Point::new(x, y), Size::new(width, height)),
            popup,
        };
        Self {
            list: vec![
                window(0, false, 180.0, 130.0, 760.0, 500.0),
                window(1, true, 1190.0, 380.0, 360.0, 400.0),
            ],
            next_id: 2,
        }
    }
}

impl Windows {
    pub fn list(&self) -> &[Window] {
        &self.list
    }

    pub fn update(&mut self, change: Change) {
        match change {
            Change::Add => {
                let area = Rectangle::new(self.free_place(), NEW);
                self.list.push(Window {
                    id: self.next_id,
                    area,
                    popup: false,
                });
                self.next_id += 1;
            }
            Change::Close(id) => self.list.retain(|window| window.id != id),
            Change::Place(id, area) => {
                if let Some(index) = self.list.iter().position(|window| window.id == id) {
                    let window = self.list.remove(index);
                    self.list.push(Window { area, ..window });
                }
            }
        }
    }

    /// A step further down and right than the last, and never exactly on top of another window
    fn free_place(&self) -> Point {
        let place =
            |n: u32| Point::new(80.0 + (n % 17) as f32 * 60.0, 60.0 + (n % 7) as f32 * 60.0);
        let free = |at: &Point| !self.list.iter().any(|w| w.area.position() == *at);
        (0..17 * 7).map(place).find(free).unwrap_or(place(0))
    }
}

/// The edges that follow the mouse. If there are none, the whole window does.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Edges {
    left: bool,
    right: bool,
    top: bool,
    bottom: bool,
}

impl Edges {
    /// The edges that are at most `reach` away
    pub fn near(at: Point, area: Rectangle, reach: f32) -> Self {
        let near = |edge: f32, at: f32| (edge - at).abs() <= reach;
        Self {
            left: near(area.x, at.x),
            right: near(area.x + area.width, at.x),
            top: near(area.y, at.y),
            bottom: near(area.y + area.height, at.y),
        }
    }

    pub fn drag(self, from: Rectangle, by: Vector) -> Rectangle {
        // unlike clamp, this can't crash when rounding makes a window a tiny bit larger than the desktop
        let limit = |value: f32, min: f32, max: f32| value.min(max).max(min);
        if self == Self::default() {
            return Rectangle {
                x: limit(from.x + by.x, 0.0, DESKTOP.width - from.width),
                y: limit(from.y + by.y, 0.0, DESKTOP.height - from.height),
                ..from
            };
        }
        let side = |start: f32, length: f32, by: f32, first, last, smallest: f32, end: f32| {
            let (mut low, mut high) = (start, start + length);
            if first {
                low = limit(low + by, 0.0, high - smallest);
            } else if last {
                high = limit(high + by, low + smallest, end);
            }
            (low, high - low)
        };
        let (x, width) = side(
            from.x,
            from.width,
            by.x,
            self.left,
            self.right,
            SMALLEST.width,
            DESKTOP.width,
        );
        let (y, height) = side(
            from.y,
            from.height,
            by.y,
            self.top,
            self.bottom,
            SMALLEST.height,
            DESKTOP.height,
        );
        Rectangle {
            x,
            y,
            width,
            height,
        }
    }

    pub fn cursor(self) -> Interaction {
        match (self.left || self.right, self.top || self.bottom) {
            (false, false) => Interaction::Grab,
            (true, false) => Interaction::ResizingHorizontally,
            (false, true) => Interaction::ResizingVertically,
            (true, true) if self.left == self.top => Interaction::ResizingDiagonallyDown,
            (true, true) => Interaction::ResizingDiagonallyUp,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
        Rectangle::new(Point::new(x, y), Size::new(width, height))
    }

    #[test]
    fn new_windows_never_hide_each_other() {
        let mut windows = Windows::default();
        for _ in 0..3 {
            windows.update(Change::Add);
        }
        windows.update(Change::Close(3)); // the second new one leaves a gap
        windows.update(Change::Add);
        windows.update(Change::Add);
        let list = windows.list();
        assert_eq!(list.len(), 6);
        for (index, window) in list.iter().enumerate() {
            let Rectangle { x, y, .. } = window.area;
            assert_eq!(
                window.area,
                Edges::default().drag(window.area, Vector::ZERO)
            );
            for other in &list[index + 1..] {
                assert_ne!(window.id, other.id);
                assert_ne!((x, y), (other.area.x, other.area.y));
            }
        }
        (0..200).for_each(|_| windows.update(Change::Add)); // no free place left at some point
    }

    #[test]
    fn touched_window_comes_to_the_front() {
        let mut windows = Windows::default();
        windows.update(Change::Place(0, area(1.0, 2.0, 300.0, 200.0)));
        let front = *windows.list().last().unwrap();
        assert_eq!((front.id, front.area), (0, area(1.0, 2.0, 300.0, 200.0)));
        // a drag can still arrive after closing
        windows.update(Change::Close(0));
        windows.update(Change::Place(0, front.area));
        assert_eq!(windows.list().len(), 1);
    }

    #[test]
    fn windows_stay_on_the_desktop() {
        let from = area(100.0, 100.0, 400.0, 300.0);
        let moved = |x, y| Edges::default().drag(from, Vector::new(x, y));
        assert_eq!(moved(50.0, -20.0), area(150.0, 80.0, 400.0, 300.0));
        assert_eq!(moved(-9e9, 9e9), area(0.0, 500.0, 400.0, 300.0));
        // larger than the desktop because of rounding
        let huge = area(0.0, 0.0, 1600.0001, 800.0001);
        assert_eq!(Edges::default().drag(huge, Vector::new(5.0, 5.0)).x, 0.0);
    }

    #[test]
    fn only_the_dragged_edges_move() {
        let from = area(100.0, 100.0, 400.0, 300.0);
        let drag = |at: Point, x, y| Edges::near(at, from, 5.0).drag(from, Vector::new(x, y));
        let (top_left, right) = (Point::new(97.0, 104.0), Point::new(502.0, 250.0));
        assert_eq!(drag(top_left, 30.0, -40.0), area(130.0, 60.0, 370.0, 340.0));
        assert_eq!(drag(right, 30.0, -40.0), area(100.0, 100.0, 430.0, 300.0));
        // not smaller than the smallest size, and not off the desktop
        assert_eq!(drag(top_left, 9e9, 9e9), area(240.0, 240.0, 260.0, 160.0));
        assert_eq!(drag(top_left, -9e9, -9e9), area(0.0, 0.0, 500.0, 400.0));
        assert_eq!(drag(right, 9e9, 0.0), area(100.0, 100.0, 1500.0, 300.0));
        assert_eq!(drag(right, -9e9, 0.0), area(100.0, 100.0, 260.0, 300.0));
    }
}
