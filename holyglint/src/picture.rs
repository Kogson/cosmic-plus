// SPDX-License-Identifier: GPL-3.0-only

use std::cell::RefCell;

use cosmic::{
    Renderer,
    iced::{
        Size,
        widget::canvas::{Cache, Frame, Geometry},
    },
};

/// A finished drawing that is only painted again when what it `shows` is different.
/// With a new one for every frame, iced would repaint its whole area each time the mouse moves over a button.
///
/// It also has to be one finished drawing: for loose shapes, iced repaints what is below once for almost each
/// of them, and it takes straight lines for 0 pixels wide and leaves old ones behind.
pub struct Picture<T> {
    shows: RefCell<Option<T>>,
    drawing: Cache,
}

impl<T> Default for Picture<T> {
    fn default() -> Self {
        Self {
            shows: RefCell::new(None),
            drawing: Cache::new(),
        }
    }
}

impl<T: PartialEq> Picture<T> {
    pub fn draw(
        &self,
        renderer: &Renderer,
        size: Size,
        shows: T,
        paint: impl FnOnce(&mut Frame),
    ) -> Vec<Geometry> {
        if self.shows.borrow().as_ref() != Some(&shows) {
            self.drawing.clear();
            self.shows.replace(Some(shows));
        }
        vec![self.drawing.draw(renderer, size, paint)]
    }
}
