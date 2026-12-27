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
        settings,
    },
};
use cosmic_comp_config::{CosmicCompConfig, glint::GlintConfig};

pub const APP_ID: &str = "io.github.kogson.HolyGlint";
/// The display program's settings
const COMP: &str = "com.system76.CosmicComp";
const WHITE: [f32; 3] = [1.0; 3];
/// Name, color, brightness, length, reflection
const PRESETS: [(&str, [f32; 3], f32, f32, f32); 4] = [
    ("Holy White", WHITE, 1.0, 1.0, 0.5),
    ("Soft", WHITE, 0.55, 1.8, 0.35),
    ("Gold", [1.0, 0.8, 0.35], 1.0, 1.2, 0.5),
    ("Neon", [1.0, 0.25, 0.85], 1.0, 1.5, 1.0),
];

#[derive(Debug, Clone)]
pub enum Message {
    Set(GlintConfig),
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

fn with_preset(glint: GlintConfig, index: usize) -> GlintConfig {
    // the entry after the last preset is "Custom", which changes nothing
    let Some(&(_, color, brightness, length, reflection)) = PRESETS.get(index) else {
        return glint;
    };
    GlintConfig {
        color,
        brightness,
        length,
        reflection,
        ..glint
    }
}

fn preset_of(glint: &GlintConfig) -> usize {
    (0..PRESETS.len())
        .find(|&index| with_preset(*glint, index) == *glint)
        .unwrap_or(PRESETS.len())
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
        let glint = self.glint;
        let space = cosmic::theme::spacing();
        let toggle = move |set: fn(&mut GlintConfig, bool)| {
            move |on| {
                let mut glint = glint;
                set(&mut glint, on);
                Message::Set(glint)
            }
        };
        let slider = move |label, range, value: f32, set: fn(&mut GlintConfig, f32)| {
            settings::item(
                label,
                widget::row::with_capacity(2)
                    .push(
                        widget::slider(range, value, move |value| {
                            let mut glint = glint;
                            set(&mut glint, value);
                            Message::Set(glint)
                        })
                        .step(0.01)
                        .width(Length::Fixed(220.0)),
                    )
                    .push(
                        widget::text::body(format!("{:.0} %", value * 100.0))
                            .width(Length::Fixed(52.0)),
                    )
                    .align_y(Alignment::Center)
                    .spacing(space.space_xs),
            )
        };

        let custom = self.show_picker || glint.color != WHITE;
        let color = widget::row::with_capacity(3)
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

        let names: Vec<&'static str> = PRESETS.iter().map(|p| p.0).chain(["Custom"]).collect();
        let look = settings::section()
            .add(
                settings::item::builder("Glint")
                    .toggler(glint.enabled, toggle(|g, on| g.enabled = on)),
            )
            .add(settings::item(
                "Preset",
                widget::dropdown(names, Some(preset_of(&glint)), move |index| {
                    Message::Set(with_preset(glint, index))
                }),
            ))
            .add(settings::item("Color", color))
            .add_maybe(self.show_picker.then(|| {
                widget::container(self.picker.builder(Message::Picker).build(
                    "Recent colors",
                    "Copy",
                    "Copied",
                ))
                .center_x(Length::Fill)
            }))
            .add(slider("Brightness", 0.0..=1.0, glint.brightness, |g, v| {
                g.brightness = v
            }))
            .add(slider(
                "Length",
                GlintConfig::LENGTH,
                glint.length,
                |g, v| g.length = v,
            ))
            .add(slider("Reflection", 0.0..=1.0, glint.reflection, |g, v| {
                g.reflection = v
            }));

        let light = settings::section()
            .title("Light")
            .add(preview::view(
                glint,
                self.center_lines,
                self.wallpaper.clone(),
            ))
            .add(
                settings::item::builder("Center lines")
                    .toggler(self.center_lines, Message::CenterLines),
            );

        let places = settings::section()
            .title("Show on")
            .add(
                settings::item::builder("Windows")
                    .toggler(glint.windows, toggle(|g, on| g.windows = on)),
            )
            .add(settings::item::builder("Bar").toggler(glint.bar, toggle(|g, on| g.bar = on)))
            .add(
                settings::item::builder("Bar outline")
                    .description("Open at the bottom, for bars without their own outline")
                    .toggler(glint.bar_outline, toggle(|g, on| g.bar_outline = on)),
            )
            .add(
                settings::item::builder("Popups and menus")
                    .toggler(glint.popups, toggle(|g, on| g.popups = on)),
            );

        let mut page = Vec::with_capacity(4);
        if let Some(problem) = &self.problem {
            page.push(widget::warning(problem.as_str()).into());
        }
        page.extend([look.into(), light.into(), places.into()]);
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
    fn presets_are_recognized() {
        assert_eq!(
            preset_of(&GlintConfig::default()),
            0,
            "defaults are Holy White"
        );
        let moved = GlintConfig {
            light: [0.1, 0.9],
            bar: false,
            ..Default::default()
        };
        for index in 0..PRESETS.len() {
            let glint = with_preset(moved, index);
            assert_eq!(preset_of(&glint), index);
            assert_eq!((glint.light, glint.bar), (moved.light, false));
            assert_eq!(glint.clamped(), glint, "presets stay in range");
        }
        let custom = GlintConfig {
            brightness: 0.123,
            ..moved
        };
        assert_eq!(preset_of(&custom), PRESETS.len());
        assert_eq!(with_preset(custom, PRESETS.len()), custom);
    }
}
