// SPDX-License-Identifier: GPL-3.0-only

//! HolyGlint: the settings page for the light that shines on COSMIC's outlines. Its own app and Kosmic show it.
//! The display program watches the same settings and follows every change right away.

mod preview;
mod wallpaper;

use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use cosmic::{
    Element,
    app::Task,
    cosmic_config::{self, ConfigGet, ConfigSet},
    cosmic_theme::palette::{FromColor, Srgb},
    iced::{Alignment, Color, Length, Subscription},
    widget::{
        self,
        color_picker::{ColorPickerModel, ColorPickerUpdate, color_button},
        image::Handle,
    },
};
use cosmic_comp_config::{CosmicCompConfig, glint::GlintConfig};

pub const APP_ID: &str = "io.github.kogson.HolyGlint";
/// The display program's settings
const COMP: &str = "com.system76.CosmicComp";
const WHITE: [f32; 3] = [1.0; 3];
/// Two options fit next to each other from this width on
const WIDE: f32 = 560.0;

#[derive(Debug, Clone)]
pub enum Message {
    Set(GlintConfig),
    Reset,
    CenterLines(bool),
    White,
    ShowPicker(bool),
    Picker(ColorPickerUpdate),
    Save,
    /// The settings on the disk are different now, maybe from another window.
    Changed,
    CheckWallpaper,
    Wallpaper(Option<Handle>),
}

pub struct Page {
    /// `None` when the settings folder can't be used
    config: Option<cosmic_config::Config>,
    glint: GlintConfig,
    /// What Reset replaced, until something else is changed
    before_reset: Option<GlintConfig>,
    /// Lines through the middle of the preview
    center_lines: bool,
    picker: ColorPickerModel,
    show_picker: bool,
    save_pending: bool,
    problem: Option<String>,
    wallpaper_path: Option<PathBuf>,
    wallpaper: Option<Handle>,
}

const CENTER_LINES: &str = "center_lines";

/// Settings only the app needs, away from the ones the display program reads
fn own_config() -> Result<cosmic_config::Config, cosmic_config::Error> {
    cosmic_config::Config::new(APP_ID, 1)
}

fn picker(color: [f32; 3]) -> ColorPickerModel {
    ColorPickerModel::new("Hex", "RGB", None, Some(Color::from(color)))
}

fn draws_glint(exe: &Path) -> bool {
    // Linux adds the note when the program was updated while it runs
    exe.file_name()
        .is_some_and(|name| name == "cosmic-comp" || name == "cosmic-comp (deleted)")
        && !exe.starts_with("/usr/bin")
}

/// HolyGlint's display program, if the desktop runs with it instead of the normal one.
pub fn session() -> Option<PathBuf> {
    std::fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|process| std::fs::read_link(process.path().join("exe")).ok())
        .find(|exe| draws_glint(exe))
}

impl Page {
    /// Saves at most every 50 ms, so dragging a slider stays smooth.
    fn change(&mut self, glint: GlintConfig) -> Task<Message> {
        self.before_reset = None;
        self.glint = glint;
        if std::mem::replace(&mut self.save_pending, true) {
            return Task::none();
        }
        cosmic::task::future(async {
            tokio::time::sleep(Duration::from_millis(50)).await;
            Message::Save
        })
    }

    /// Loads the wallpaper when it's a different one than before.
    fn check_wallpaper(&mut self) -> Task<Message> {
        let current = wallpaper::current();
        if current == self.wallpaper_path {
            return Task::none();
        }
        self.wallpaper_path.clone_from(&current);
        cosmic::task::future(async {
            let load = move || current.and_then(|path| wallpaper::load(&path));
            Message::Wallpaper(tokio::task::spawn_blocking(load).await.ok().flatten())
        })
    }

    fn save(&mut self) {
        self.save_pending = false;
        if let Some(config) = &self.config {
            self.problem = config
                .set("glint", self.glint)
                .err()
                .map(|err| format!("Your changes could not be saved: {err}"));
        }
    }

    /// `login` is what the desktop with the light is called on the login screen.
    pub fn new(login: &str) -> (Self, Task<Message>) {
        let (config, mut problem) = match cosmic_config::Config::new(COMP, 1) {
            Ok(config) => (Some(config), None),
            Err(err) => (None, Some(format!("Your settings can't be opened: {err}"))),
        };
        if problem.is_none() && session().is_none() {
            problem = Some(format!(
                "This is normal COSMIC, which has no glint. To see your changes, log out and pick {login} on the login screen."
            ));
        }
        let glint = config
            .as_ref()
            .and_then(|config| config.get::<GlintConfig>("glint").ok())
            .unwrap_or_default()
            .clamped();
        let mut page = Self {
            config,
            glint,
            before_reset: None,
            center_lines: own_config()
                .and_then(|config| config.get(CENTER_LINES))
                .unwrap_or(false),
            picker: picker(glint.color),
            show_picker: false,
            save_pending: false,
            problem,
            wallpaper_path: None,
            wallpaper: None,
        };
        let wallpaper = page.check_wallpaper();
        (page, wallpaper)
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Set(glint) => {
                if glint.color != self.glint.color {
                    self.picker = picker(glint.color);
                    self.show_picker = false;
                }
                self.change(glint)
            }
            Message::Reset => {
                let before = self.glint;
                let task = self.update(Message::Set(GlintConfig {
                    enabled: before.enabled,
                    ..Default::default()
                }));
                self.before_reset = Some(before);
                task
            }
            Message::CenterLines(on) => {
                self.center_lines = on;
                if let Err(err) = own_config().and_then(|config| config.set(CENTER_LINES, on)) {
                    self.problem = Some(format!("Your changes could not be saved: {err}"));
                }
                Task::none()
            }
            Message::White => {
                self.picker = picker(WHITE);
                self.show_picker = false;
                self.change(GlintConfig {
                    color: WHITE,
                    ..self.glint
                })
            }
            Message::ShowPicker(show) => {
                self.show_picker = show;
                Task::none()
            }
            Message::Picker(update) => {
                let live = match &update {
                    ColorPickerUpdate::ActiveColor(hsv) => {
                        Some(Color::from(Srgb::from_color(*hsv)))
                    }
                    _ => None,
                };
                let task = self.picker.update(update);
                // typed colors only count once they are confirmed
                let color = live
                    .or(self.picker.get_applied_color())
                    .map_or(self.glint.color, |c| [c.r, c.g, c.b]);
                if color == self.glint.color {
                    return task;
                }
                Task::batch([
                    task,
                    self.change(GlintConfig {
                        color,
                        ..self.glint
                    }),
                ])
            }
            Message::Save => {
                self.save();
                Task::none()
            }
            Message::Changed => {
                if !self.save_pending
                    && let Some(config) = &self.config
                    && let Ok(glint) = config.get::<GlintConfig>("glint")
                {
                    let glint = glint.clamped();
                    if glint.color != self.glint.color {
                        self.picker = picker(glint.color);
                    }
                    if glint != self.glint {
                        self.before_reset = None;
                    }
                    self.glint = glint;
                }
                Task::none()
            }
            Message::CheckWallpaper => self.check_wallpaper(),
            Message::Wallpaper(picture) => {
                self.wallpaper = picture;
                Task::none()
            }
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            cosmic::iced::time::every(Duration::from_secs(2)).map(|_| Message::CheckWallpaper),
            // Another window may change them too.
            cosmic_config::config_subscription::<_, CosmicCompConfig>("glint", COMP.into(), 1)
                .map(|_| Message::Changed),
        ])
    }

    /// Call this before the window closes.
    pub fn close(&mut self) {
        if self.save_pending {
            self.save();
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let space = cosmic::theme::spacing();
        // The options get the height they need, and the preview the rest, but always enough to be useful.
        widget::responsive(move |size| {
            let preview = (size.height * 0.4).min(260.0);
            let options = widget::column::with_capacity(2)
                .push_maybe(
                    self.problem
                        .as_ref()
                        .map(|text| widget::warning(text.as_str())),
                )
                .push(self.options(size.width >= WIDE))
                .spacing(space.space_xs);
            widget::column::with_capacity(2)
                .push(
                    widget::container(widget::scrollable(options))
                        .max_height(size.height - preview),
                )
                .push(preview::view(
                    self.glint,
                    self.center_lines,
                    self.wallpaper.clone(),
                ))
                .padding([0, space.space_m])
                .into()
        })
        .into()
    }

    fn options(&self, wide: bool) -> Element<'_, Message> {
        let glint = self.glint;
        let space = cosmic::theme::spacing();
        let option = move |label, control: Element<'static, Message>| {
            widget::row::with_capacity(2)
                .push(widget::text::body(label).width(Length::Fill))
                .push(control)
                .align_y(Alignment::Center)
                .width(Length::Fill)
        };
        let toggler = move |on, set: fn(&mut GlintConfig, bool)| {
            widget::toggler(on).on_toggle(move |on| {
                let mut glint = glint;
                set(&mut glint, on);
                Message::Set(glint)
            })
        };
        let toggle = move |label, on, set| option(label, toggler(on, set).into());
        let slider = move |label, range, value: f32, set: fn(&mut GlintConfig, f32)| {
            widget::row::with_capacity(3)
                .push(widget::text::body(label).width(Length::Fixed(80.0)))
                .push(
                    widget::slider(range, value, move |value| {
                        let mut glint = glint;
                        set(&mut glint, value);
                        Message::Set(glint)
                    })
                    .step(0.01),
                )
                .push(
                    widget::text::body(format!("{:.0} %", value * 100.0))
                        .align_x(Alignment::End)
                        .width(Length::Fixed(48.0)),
                )
                .align_y(Alignment::Center)
                .spacing(space.space_xxs)
                .width(Length::Fill)
        };

        let reset = match self.before_reset {
            Some(before) => widget::button::text("Undo reset").on_press(Message::Set(before)),
            None => widget::button::text("Reset").on_press(Message::Reset),
        };
        let custom = self.show_picker || glint.color != WHITE;
        let color = widget::row::with_capacity(4)
            .push(widget::text::body("Color").width(Length::Fill))
            .push(widget::radio("White", false, Some(custom), |_| {
                Message::White
            }))
            .push(widget::radio("Custom", true, Some(custom), |_| {
                Message::ShowPicker(true)
            }))
            .push(
                color_button(
                    Some(Message::ShowPicker(!self.show_picker)),
                    Some(Color::from(glint.color)),
                    Length::FillPortion(12),
                )
                .width(Length::Fixed(48.0)),
            )
            .align_y(Alignment::Center)
            .spacing(space.space_s);
        let bar_outline = widget::tooltip(
            toggle("Bar outline", glint.bar_outline, |g, on| g.bar_outline = on),
            widget::text::body("Open at the bottom, for bars without their own outline"),
            widget::tooltip::Position::Top,
        );

        let pairs: [[Element<'_, Message>; 2]; 5] = [
            [
                slider("Brightness", 0.0..=1.0, glint.brightness, |g, v| {
                    g.brightness = v
                })
                .into(),
                slider("Length", GlintConfig::LENGTH, glint.length, |g, v| {
                    g.length = v
                })
                .into(),
            ],
            [
                slider("Reflection", 0.0..=1.0, glint.reflection, |g, v| {
                    g.reflection = v
                })
                .into(),
                option(
                    "Center lines",
                    widget::toggler(self.center_lines)
                        .on_toggle(Message::CenterLines)
                        .into(),
                )
                .into(),
            ],
            [
                slider("Light X", 0.0..=1.0, glint.light[0], |g, v| g.light[0] = v).into(),
                slider("Light Y", 0.0..=1.0, glint.light[1], |g, v| g.light[1] = v).into(),
            ],
            [
                toggle("Windows", glint.windows, |g, on| g.windows = on).into(),
                toggle("Popups and menus", glint.popups, |g, on| g.popups = on).into(),
            ],
            [
                toggle("Bar", glint.bar, |g, on| g.bar = on).into(),
                bar_outline.into(),
            ],
        ];

        let mut list = widget::list_column()
            .list_item_padding([space.space_xxs / 2, space.space_s])
            .add(
                widget::row::with_capacity(3)
                    .push(widget::text::body("Glint").width(Length::Fill))
                    .push(reset)
                    .push(toggler(glint.enabled, |g, on| g.enabled = on))
                    .align_y(Alignment::Center)
                    .spacing(space.space_m),
            )
            .add(color);
        if self.show_picker {
            list = list.add(
                widget::container(self.picker.builder(Message::Picker).build(
                    "Recent colors",
                    "Copy",
                    "Copied",
                ))
                .center_x(Length::Fill),
            );
        }
        for [left, right] in pairs {
            list = if wide {
                list.add(
                    widget::row::with_capacity(2)
                        .push(left)
                        .push(right)
                        .align_y(Alignment::Center)
                        .spacing(space.space_m),
                )
            } else {
                list.add(left).add(right)
            };
        }
        list.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_is_recognized_after_an_update() {
        for (exe, glint) in [
            ("/home/me/.local/share/holyglint/cosmic-comp", true),
            (
                "/home/me/.local/share/holyglint/cosmic-comp (deleted)",
                true,
            ),
            ("/usr/bin/cosmic-comp", false),
            ("/usr/bin/cosmic-comp (deleted)", false),
            ("/home/me/.local/share/holyglint/holyglint", false),
        ] {
            assert_eq!(draws_glint(Path::new(exe)), glint, "{exe}");
        }
    }

    #[test]
    fn two_windows_keep_each_others_changes() {
        let folder = std::env::temp_dir().join(format!("holyglint-two-{}", std::process::id()));
        let window = || Page {
            config: cosmic_config::Config::with_custom_path("test", 1, folder.clone()).ok(),
            glint: GlintConfig::default(),
            ..Page::new("").0
        };
        let (mut one, mut two) = (window(), window());
        let _ = one.update(Message::Set(GlintConfig {
            brightness: 0.25,
            ..one.glint
        }));
        let _ = one.update(Message::Save);
        let _ = two.update(Message::Changed);
        let _ = two.update(Message::Set(GlintConfig {
            color: [1.0, 0.0, 0.0],
            ..two.glint
        }));
        let _ = two.update(Message::Changed);
        assert_eq!(
            two.glint.color,
            [1.0, 0.0, 0.0],
            "what is not saved yet stays"
        );
        let _ = two.update(Message::Save);
        let _ = one.update(Message::Changed);
        assert_eq!(
            (one.glint.brightness, one.glint.color),
            (0.25, [1.0, 0.0, 0.0])
        );
        assert_eq!(one.glint, two.glint);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn reset_can_be_undone_until_the_next_change() {
        let mine = GlintConfig {
            enabled: false,
            brightness: 0.25,
            light: [0.1, 0.9],
            bar_outline: true,
            ..Default::default()
        };
        let folder = std::env::temp_dir().join(format!("holyglint-reset-{}", std::process::id()));
        let mut page = Page {
            config: cosmic_config::Config::with_custom_path("test", 1, folder.clone()).ok(),
            glint: mine,
            ..Page::new("").0
        };
        let _ = page.update(Message::Reset);
        let normal = GlintConfig {
            enabled: false,
            ..Default::default()
        };
        assert_eq!(page.glint, normal, "it stays switched off");

        let _ = page.update(Message::Save);
        let _ = page.update(Message::Changed);
        assert_eq!(page.before_reset, Some(mine), "saving it is no new change");
        let _ = page.update(Message::Set(mine));
        assert_eq!((page.glint, page.before_reset), (mine, None));

        let _ = page.update(Message::Reset);
        let _ = page.update(Message::Set(GlintConfig {
            length: 2.0,
            ..page.glint
        }));
        assert_eq!(page.before_reset, None);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
