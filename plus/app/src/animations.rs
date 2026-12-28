// SPDX-License-Identifier: GPL-3.0-only

//! The page for the animations. The display program follows every change right away.

use std::time::Duration;

use cosmic::{
    Element,
    app::Task,
    cosmic_config::{self, ConfigGet, ConfigSet},
    iced::{Alignment, Length, Subscription},
    widget::{self, settings},
};
use cosmic_comp_config::{CosmicCompConfig, animations::AnimationsConfig};

/// The display program's settings
const COMP: &str = "com.system76.CosmicComp";

#[derive(Debug, Clone)]
pub enum Message {
    Set(AnimationsConfig),
    Save,
    /// The settings on the disk are different now, maybe from another window.
    Changed,
}

pub struct Page {
    /// `None` when the settings folder can't be used
    config: Option<cosmic_config::Config>,
    animations: AnimationsConfig,
    save_pending: bool,
    problem: Option<String>,
}

impl Page {
    pub fn new() -> Self {
        let (config, mut problem) = match cosmic_config::Config::new(COMP, 1) {
            Ok(config) => (Some(config), None),
            Err(err) => (None, Some(format!("Your settings can't be opened: {err}"))),
        };
        if problem.is_none() {
            problem = match holyglint::session() {
                None => Some("This is normal COSMIC, which does not have these animations. To see them, log out and pick Kosmic on the login screen."),
                // Linux adds that when the program was replaced while it runs.
                Some(exe) if exe.to_string_lossy().ends_with(" (deleted)") => {
                    Some("The desktop was updated. Log out and in again, then these settings work.")
                }
                Some(_) => None,
            }
            .map(Into::into);
        }
        Self {
            animations: config
                .as_ref()
                .and_then(|config| config.get("animations").ok())
                .unwrap_or_default(),
            config,
            save_pending: false,
            problem,
        }
    }

    fn save(&mut self) {
        self.save_pending = false;
        if let Some(config) = &self.config
            && let Err(err) = config.set("animations", self.animations)
        {
            self.problem = Some(format!("Your changes could not be saved: {err}"));
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Set(animations) => {
                self.animations = animations;
                // Saves at most every 50 ms, so dragging the slider stays smooth.
                if std::mem::replace(&mut self.save_pending, true) {
                    return Task::none();
                }
                cosmic::task::future(async {
                    tokio::time::sleep(Duration::from_millis(50)).await;
                    Message::Save
                })
            }
            Message::Save => {
                self.save();
                Task::none()
            }
            Message::Changed => {
                if !self.save_pending
                    && let Some(config) = &self.config
                    && let Ok(animations) = config.get("animations")
                {
                    self.animations = animations;
                }
                Task::none()
            }
        }
    }

    /// Follows what another window changes.
    pub fn subscription(&self) -> Subscription<Message> {
        cosmic_config::config_subscription::<_, CosmicCompConfig>("animations", COMP.into(), 1)
            .map(|_| Message::Changed)
    }

    /// Call this before the window closes.
    pub fn close(&mut self) {
        if self.save_pending {
            self.save();
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let animations = self.animations;
        let space = cosmic::theme::spacing();
        let toggle = move |set: fn(&mut AnimationsConfig, bool)| {
            move |on| {
                let mut animations = animations;
                set(&mut animations, on);
                Message::Set(animations)
            }
        };

        let windows = settings::section()
            .title("Windows")
            .add(
                settings::item::builder("Black hole when hiding")
                    .toggler(animations.hide, toggle(|a, on| a.hide = on)),
            )
            .add(
                settings::item::builder("Whirl when closing")
                    .toggler(animations.close, toggle(|a, on| a.close = on)),
            )
            .add(
                settings::item::builder("Pop when opening")
                    .toggler(animations.open, toggle(|a, on| a.open = on)),
            );
        let popups = settings::section().title("Bar popups").add(
            settings::item::builder("Slide in and out")
                .description("Also the app library and the launcher")
                .toggler(animations.popups, toggle(|a, on| a.popups = on)),
        );
        let speed = settings::section().title("Speed").add(settings::item(
            "Speed of all of them",
            widget::row::with_capacity(2)
                .push(
                    widget::slider(AnimationsConfig::SPEED, animations.speed, move |speed| {
                        Message::Set(AnimationsConfig {
                            speed,
                            ..animations
                        })
                    })
                    .step(0.05)
                    .width(Length::Fixed(180.0)),
                )
                .push(
                    widget::text::body(format!("{:.0} %", animations.speed * 100.0))
                        .width(Length::Fixed(60.0)),
                )
                .align_y(Alignment::Center)
                .spacing(space.space_xs),
        ));

        let mut page = Vec::with_capacity(4);
        if let Some(problem) = &self.problem {
            page.push(widget::warning(problem.as_str()).into());
        }
        page.extend([windows.into(), popups.into(), speed.into()]);
        widget::scrollable(
            widget::container(settings::view_column(page)).padding([0, space.space_m]),
        )
        .height(Length::Fill)
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_windows_keep_each_others_changes() {
        let folder = std::env::temp_dir().join(format!("kosmic-two-{}", std::process::id()));
        let window = || Page {
            config: cosmic_config::Config::with_custom_path("test", 1, folder.clone()).ok(),
            animations: AnimationsConfig::default(),
            ..Page::new()
        };
        let set = |page: &mut Page, set: fn(&mut AnimationsConfig)| {
            let mut animations = page.animations;
            set(&mut animations);
            let _ = page.update(Message::Set(animations));
        };
        let default = AnimationsConfig::default();
        let (mut one, mut two) = (window(), window());
        set(&mut one, |a| a.hide = !a.hide);
        let _ = one.update(Message::Save);
        let _ = two.update(Message::Changed);
        set(&mut two, |a| a.close = !a.close);
        let _ = two.update(Message::Changed);
        assert_ne!(
            two.animations.close, default.close,
            "what is not saved yet stays"
        );
        let _ = two.update(Message::Save);
        let _ = one.update(Message::Changed);
        assert_eq!(one.animations.hide, !default.hide);
        assert_eq!(one.animations, two.animations);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
