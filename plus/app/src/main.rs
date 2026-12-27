// SPDX-License-Identifier: GPL-3.0-only

//! Cosmic Plus: one window with the settings of every part that was picked when it was installed.

mod animations;

use cosmic::{
    Application, ApplicationExt, Core, Element,
    app::{Settings, Task},
    iced::{Limits, Size, Subscription},
    widget::{self, nav_bar},
};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Part {
    HolyGlint,
    KosmicPlayer,
    Animations,
}

/// In the order of the sidebar: the name in the list of the installer, the title and the icon.
const PARTS: [(&str, &str, &str, Part); 3] = [
    (
        "holyglint",
        "HolyGlint",
        "display-brightness-symbolic",
        Part::HolyGlint,
    ),
    (
        "kosmicplayer",
        "KosmicPlayer",
        "audio-x-generic-symbolic",
        Part::KosmicPlayer,
    ),
    (
        "animations",
        "Animations",
        "preferences-window-management-symbolic",
        Part::Animations,
    ),
];

/// The parts on this list, which has one name in each line.
fn picked(list: &str) -> impl Iterator<Item = (&'static str, &'static str, Part)> + '_ {
    PARTS
        .into_iter()
        .filter(|(name, ..)| list.lines().any(|line| line == *name))
        .map(|(_, title, icon, part)| (title, icon, part))
}

/// The installer puts its list next to this program.
fn installed() -> std::io::Result<String> {
    std::fs::read_to_string(std::env::current_exe()?.with_file_name("parts"))
}

fn main() -> cosmic::iced::Result {
    let settings = Settings::default()
        .size(Size::new(860.0, 800.0))
        .size_limits(Limits::NONE.min_width(400.0).min_height(300.0));
    cosmic::app::run::<App>(settings, ())
}

#[derive(Debug, Clone)]
enum Message {
    HolyGlint(holyglint::Message),
    KosmicPlayer(kosmicplayer_settings::Message),
    Animations(animations::Message),
}

struct App {
    core: Core,
    parts: nav_bar::Model,
    holyglint: holyglint::Page,
    kosmicplayer: kosmicplayer_settings::Page,
    animations: animations::Page,
}

impl App {
    /// The part whose page is open.
    fn open(&self) -> Option<Part> {
        self.parts.active_data().copied()
    }
}

impl Application for App {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = "io.github.kogson.CosmicPlus";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, (): ()) -> (Self, Task<Message>) {
        let mut parts = nav_bar::Model::default();
        for (title, icon, part) in picked(&installed().unwrap_or_default()) {
            parts
                .insert()
                .text(title)
                .icon(widget::icon::from_name(icon))
                .data(part);
        }
        parts.activate_position(0);
        let (holyglint, wallpaper) = holyglint::Page::new("COSMIC Plus");
        let mut app = Self {
            core,
            parts,
            holyglint,
            kosmicplayer: kosmicplayer_settings::Page::new(),
            animations: animations::Page::new(),
        };
        app.set_header_title("Cosmic Plus".into());
        let title = match app.core.main_window_id() {
            Some(id) => app.set_window_title("Cosmic Plus".into(), id),
            None => Task::none(),
        };
        let wallpaper = wallpaper.map(|action| action.map(Message::HolyGlint));
        (app, Task::batch([title, wallpaper]))
    }

    /// A single page needs no sidebar.
    fn nav_model(&self) -> Option<&nav_bar::Model> {
        (self.parts.iter().count() > 1).then_some(&self.parts)
    }

    fn on_nav_select(&mut self, id: nav_bar::Id) -> Task<Message> {
        self.parts.activate(id);
        Task::none()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::HolyGlint(message) => {
                let task = self.holyglint.update(message);
                task.map(|action| action.map(Message::HolyGlint))
            }
            Message::KosmicPlayer(message) => {
                let task = self.kosmicplayer.update(message);
                task.map(|action| action.map(Message::KosmicPlayer))
            }
            Message::Animations(message) => {
                let task = self.animations.update(message);
                task.map(|action| action.map(Message::Animations))
            }
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.open() == Some(Part::HolyGlint) {
            self.holyglint.subscription().map(Message::HolyGlint)
        } else {
            Subscription::none()
        }
    }

    fn on_app_exit(&mut self) -> Option<Message> {
        self.holyglint.close();
        self.kosmicplayer.close();
        self.animations.close();
        None
    }

    fn header_end(&self) -> Vec<Element<'_, Message>> {
        if self.open() == Some(Part::KosmicPlayer) {
            vec![self.kosmicplayer.header().map(Message::KosmicPlayer)]
        } else {
            Vec::new()
        }
    }

    fn view(&self) -> Element<'_, Message> {
        match self.open() {
            Some(Part::HolyGlint) => self.holyglint.view().map(Message::HolyGlint),
            Some(Part::KosmicPlayer) => self.kosmicplayer.view().map(Message::KosmicPlayer),
            Some(Part::Animations) => self.animations.view().map(Message::Animations),
            None => widget::warning(
                "No part of Cosmic Plus is installed. Run install.sh and pick what you want.",
            )
            .into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_was_picked_has_a_page() {
        let titles = |list| picked(list).map(|(title, ..)| title).collect::<Vec<_>>();
        assert_eq!(
            titles("animations\nbar\nkosmicplayer\n"),
            ["KosmicPlayer", "Animations"]
        );
        assert_eq!(titles("holyglint\n"), ["HolyGlint"]);
        assert!(titles("").is_empty());
    }
}
