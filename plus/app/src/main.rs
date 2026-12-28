// SPDX-License-Identifier: GPL-3.0-only

//! Kosmic: one window with the settings of every part that was picked when it was installed.

mod animations;
mod separate;

use std::path::PathBuf;

use cosmic::{
    Application, ApplicationExt, Core, Element,
    app::{Settings, Task},
    iced::{Limits, Size, Subscription},
    widget::{self, nav_bar, settings},
};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Part {
    HolyGlint,
    KosmicPlayer,
    Animations,
}

struct Page {
    part: Part,
    /// In the list of the installer
    name: &'static str,
    /// In the sidebar
    title: &'static str,
    icon: &'static str,
    /// Only for a page that can be an app of its own too.
    own: Option<Own>,
}

struct Own {
    /// remove.sh takes away what has this id, which ends with the name in the list of the installer.
    id: &'static str,
    about: &'static str,
    logo: &'static [u8],
}

/// In the order of the sidebar, which is also the one of `Part`.
static PAGES: [Page; 3] = [
    Page {
        part: Part::HolyGlint,
        name: "holyglint",
        title: "HolyGlint",
        icon: "display-brightness-symbolic",
        own: Some(Own {
            id: "io.github.kogson.Kosmic.holyglint",
            about: "Change the light on the edges of your windows",
            logo: include_bytes!("../../../holyglint/data/io.github.kogson.HolyGlint.svg"),
        }),
    },
    Page {
        part: Part::KosmicPlayer,
        name: "kosmicplayer",
        title: "KosmicPlayer",
        icon: "audio-x-generic-symbolic",
        own: Some(Own {
            id: "io.github.kogson.Kosmic.kosmicplayer",
            about: "Change the media popup of the bar",
            logo: include_bytes!("../../kosmicplayer/io.github.kogson.KosmicPlayer.svg"),
        }),
    },
    Page {
        part: Part::Animations,
        name: "animations",
        title: "Animations",
        icon: "preferences-window-management-symbolic",
        own: None,
    },
];

/// The pages of the parts on this list, which has one name in each line.
fn picked(list: &str) -> impl Iterator<Item = &'static Page> + '_ {
    (PAGES.iter()).filter(|page| list.lines().any(|line| line == page.name))
}

/// The installer puts its list next to this program.
fn installed() -> std::io::Result<String> {
    std::fs::read_to_string(std::env::current_exe()?.with_file_name("parts"))
}

fn main() -> cosmic::iced::Result {
    let settings = Settings::default()
        // wide enough for HolyGlint's two columns next to the sidebar
        .size(Size::new(920.0, 800.0))
        .size_limits(Limits::NONE.min_width(400.0).min_height(300.0));
    // The launcher and the dock know a window by its id, which is fixed for each type of app.
    match std::env::args().nth(1).as_deref() {
        Some("holyglint") => cosmic::app::run::<App<0>>(settings, ()),
        Some("kosmicplayer") => cosmic::app::run::<App<1>>(settings, ()),
        _ => cosmic::app::run::<App<ALL>>(settings, ()),
    }
}

#[derive(Debug, Clone)]
enum Message {
    HolyGlint(holyglint::Message),
    KosmicPlayer(kosmicplayer_settings::Message),
    Animations(animations::Message),
    Separate(Part, bool),
}

/// For `App`: the window with the sidebar.
const ALL: usize = PAGES.len();

/// The window with all pages, or the one with only this page of `PAGES`.
struct App<const PAGE: usize> {
    core: Core,
    parts: nav_bar::Model,
    holyglint: holyglint::Page,
    kosmicplayer: kosmicplayer_settings::Page,
    animations: animations::Page,
    data: PathBuf,
    problem: Option<String>,
}

impl<const PAGE: usize> App<PAGE> {
    const NAME: &'static str = if PAGE == ALL {
        "Kosmic"
    } else {
        PAGES[PAGE].title
    };

    /// The switch above a page in Kosmic, if the page can be an app of its own.
    fn separate(&self, part: Part) -> Option<Element<'_, Message>> {
        let page = &PAGES[part as usize];
        let on = separate::is_on(&self.data, page.own.as_ref()?);
        let about = match &self.problem {
            Some(problem) => problem.clone(),
            None => format!("Puts {} in your app launcher too", page.title),
        };
        let switch = settings::section().add(
            settings::item::builder("Separate app")
                .description(about)
                .toggler(on, move |on| Message::Separate(part, on)),
        );
        let switch = widget::container(settings::view_column(vec![switch.into()]))
            .padding([0, cosmic::theme::spacing().space_m]);
        Some(switch.into())
    }

    /// The part whose page is open.
    fn open(&self) -> Option<Part> {
        self.parts.active_data().copied()
    }
}

impl<const PAGE: usize> Application for App<PAGE> {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = if PAGE != ALL
        && let Some(own) = &PAGES[PAGE].own
    {
        own.id
    } else {
        "io.github.kogson.Kosmic"
    };

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, (): ()) -> (Self, Task<Message>) {
        let mut parts = nav_bar::Model::default();
        for page in picked(&installed().unwrap_or_default()) {
            if PAGE != ALL && page.name != PAGES[PAGE].name {
                continue;
            }
            parts
                .insert()
                .text(page.title)
                .icon(widget::icon::from_name(page.icon))
                .data(page.part);
        }
        parts.activate_position(0);
        let (holyglint, wallpaper) = holyglint::Page::new("Kosmic");
        let mut app = Self {
            core,
            parts,
            holyglint,
            kosmicplayer: kosmicplayer_settings::Page::new(),
            animations: animations::Page::new(),
            data: separate::data(),
            problem: None,
        };
        app.set_header_title(Self::NAME.into());
        let title = match app.core.main_window_id() {
            Some(id) => app.set_window_title(Self::NAME.into(), id),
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
        self.problem = None;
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
            Message::Separate(part, on) => {
                let done = separate::set(&self.data, &PAGES[part as usize], on);
                self.problem = done.err().map(|err| format!("That did not work: {err}"));
                Task::none()
            }
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        match self.open() {
            Some(Part::HolyGlint) => self.holyglint.subscription().map(Message::HolyGlint),
            Some(Part::KosmicPlayer) => self.kosmicplayer.subscription().map(Message::KosmicPlayer),
            Some(Part::Animations) => self.animations.subscription().map(Message::Animations),
            None => Subscription::none(),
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
        let page = match self.open() {
            Some(Part::HolyGlint) => self.holyglint.view().map(Message::HolyGlint),
            Some(Part::KosmicPlayer) => self.kosmicplayer.view().map(Message::KosmicPlayer),
            Some(Part::Animations) => self.animations.view().map(Message::Animations),
            None => {
                return widget::warning(
                    "This is not installed. Run install.sh and pick what you want.",
                )
                .into();
            }
        };
        let part = self.open().filter(|_| PAGE == ALL);
        match part.and_then(|part| self.separate(part)) {
            Some(switch) => widget::column::with_capacity(2)
                .push(switch)
                .push(page)
                .spacing(cosmic::theme::spacing().space_m)
                .into(),
            None => page,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_was_picked_has_a_page() {
        let titles = |list| picked(list).map(|page| page.title).collect::<Vec<_>>();
        assert_eq!(
            titles("animations\nbar\nkosmicplayer\n"),
            ["KosmicPlayer", "Animations"]
        );
        assert_eq!(titles("holyglint\n"), ["HolyGlint"]);
        assert!(titles("").is_empty());
    }

    #[test]
    fn a_page_is_found_by_its_part_and_removed_by_its_name() {
        for page in &PAGES {
            assert_eq!(PAGES[page.part as usize].name, page.name);
            if let Some(own) = &page.own {
                assert_eq!(own.id, format!("io.github.kogson.Kosmic.{}", page.name));
            }
        }
    }
}
