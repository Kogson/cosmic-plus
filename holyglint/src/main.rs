// SPDX-License-Identifier: GPL-3.0-only

//! HolyGlint's own app, for those who do not have Cosmic Plus.

use cosmic::{
    Application, ApplicationExt, Core, Element,
    app::{Settings, Task},
    iced::{Limits, Size, Subscription},
};
use holyglint::{APP_ID, Message, Page};

fn main() -> cosmic::iced::Result {
    let settings = Settings::default()
        .size(Size::new(560.0, 900.0))
        .size_limits(Limits::NONE.min_width(400.0).min_height(300.0));
    cosmic::app::run::<App>(settings, ())
}

struct App {
    core: Core,
    page: Page,
}

impl Application for App {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, (): ()) -> (Self, Task<Message>) {
        let (page, wallpaper) = Page::new("COSMIC HolyGlint");
        let mut app = Self { core, page };
        app.set_header_title("HolyGlint".into());
        let title = match app.core.main_window_id() {
            Some(id) => app.set_window_title("HolyGlint".into(), id),
            None => Task::none(),
        };
        (app, Task::batch([title, wallpaper]))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        self.page.update(message)
    }

    fn on_app_exit(&mut self) -> Option<Message> {
        self.page.close();
        None
    }

    fn subscription(&self) -> Subscription<Message> {
        self.page.subscription()
    }

    fn view(&self) -> Element<'_, Message> {
        self.page.view()
    }
}
