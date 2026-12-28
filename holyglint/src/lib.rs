// SPDX-License-Identifier: GPL-3.0-only

//! HolyGlint: the settings page for the light that shines on COSMIC's outlines. Its own app and Kosmic show it.
//! The display program watches the same settings and follows every change right away.

mod color;
mod pick;
mod preview;
mod wallpaper;
mod windows;

use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use cosmic::{
    Element,
    app::Task,
    cosmic_config::{self, ConfigGet, ConfigSet},
    iced::{Alignment, Border, Color, Length, Subscription},
    widget::{self, image::Handle},
};
use cosmic_comp_config::{
    CosmicCompConfig,
    glint::{GlintConfig, Light},
};

pub const APP_ID: &str = "io.github.kogson.HolyGlint";
/// The display program's settings
const COMP: &str = "com.system76.CosmicComp";
/// Two options fit next to each other from this width on
const WIDE: f32 = 560.0;

#[derive(Debug, Clone)]
pub enum Message {
    Set(GlintConfig),
    /// The selected light looks like this now.
    Light(Light),
    Move(usize, [f32; 2]),
    Select(usize),
    AddLight,
    RemoveLight,
    Reset,
    CenterLines(bool),
    Windows(windows::Change),
    ShowPicker(bool),
    Color(color::Change),
    PickFromScreen,
    /// `None` if it was canceled
    Picked(Result<Option<[f32; 3]>, String>),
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
    /// The light that the options belong to
    selected: usize,
    /// What Reset replaced, until something else is changed
    before_reset: Option<GlintConfig>,
    /// Lines through the middle of the preview
    center_lines: bool,
    /// The ones in the preview
    windows: windows::Windows,
    picker: color::Picker,
    show_picker: bool,
    picking: bool,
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
    fn light(&self) -> Light {
        self.glint.lights[self.selected]
    }

    /// Selects this light, or the last one if there are fewer.
    fn select(&mut self, light: usize) {
        self.selected = light.min(self.glint.lights.len() - 1);
        self.picker.follow(self.light().color);
    }

    /// Saves at most every 50 ms, so dragging a slider stays smooth.
    fn change(&mut self) -> Task<Message> {
        self.before_reset = None;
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
                .set("glint", &self.glint)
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
            picker: color::Picker::new(glint.lights[0].color),
            glint,
            selected: 0,
            before_reset: None,
            center_lines: own_config()
                .and_then(|config| config.get(CENTER_LINES))
                .unwrap_or(false),
            windows: Default::default(),
            show_picker: false,
            picking: false,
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
                self.glint = glint;
                self.select(self.selected);
                self.change()
            }
            Message::Light(light) => {
                if light.color != self.light().color {
                    self.picker.follow(light.color);
                }
                self.glint.lights[self.selected] = light;
                self.change()
            }
            Message::Move(light, place) => {
                self.glint.lights[light].place = place;
                self.change()
            }
            Message::Select(light) => {
                if light != self.selected {
                    self.select(light);
                }
                Task::none()
            }
            Message::AddLight => {
                // like the selected one, next to it
                let mut light = self.light();
                light.place[0] += if light.place[0] > 0.8 { -0.15 } else { 0.15 };
                self.glint.lights.push(light);
                self.select(usize::MAX);
                self.change()
            }
            Message::RemoveLight => {
                self.glint.lights.remove(self.selected);
                self.select(self.selected);
                self.change()
            }
            Message::Reset => {
                let before = self.glint.clone();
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
            Message::Windows(change) => {
                self.windows.update(change);
                Task::none()
            }
            Message::ShowPicker(show) => {
                self.show_picker = show;
                Task::none()
            }
            Message::Color(change) => {
                let color = self.picker.update(change, self.light().color);
                if color == self.light().color {
                    return Task::none();
                }
                self.glint.lights[self.selected].color = color;
                self.change()
            }
            Message::PickFromScreen => {
                self.picking = true;
                self.show_picker = false;
                cosmic::task::future(async {
                    let picked = tokio::task::spawn_blocking(pick::pick).await;
                    Message::Picked(picked.unwrap_or_else(|err| Err(err.to_string())))
                })
            }
            Message::Picked(picked) => {
                self.picking = false;
                match picked {
                    Ok(Some(color)) => {
                        let light = self.light();
                        return self.update(Message::Light(Light { color, ..light }));
                    }
                    Ok(None) => {}
                    Err(problem) => self.problem = Some(problem),
                }
                Task::none()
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
                    if glint != self.glint {
                        self.before_reset = None;
                        self.glint = glint;
                        self.select(self.selected);
                    }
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
                    &self.glint,
                    self.selected,
                    self.center_lines,
                    self.windows.list(),
                    // a click next to the color field only closes it
                    !self.show_picker,
                    self.wallpaper.clone(),
                ))
                .padding([0, space.space_m])
                .into()
        })
        .into()
    }

    fn options(&self, wide: bool) -> Element<'_, Message> {
        let light = self.light();
        let space = cosmic::theme::spacing();
        let option = move |label, control: Element<'static, Message>| {
            widget::row::with_capacity(2)
                .push(widget::text::body(label).width(Length::Fill))
                .push(control)
                .align_y(Alignment::Center)
                .width(Length::Fill)
        };
        let toggler = |on, set: fn(&mut GlintConfig, bool)| {
            let glint = self.glint.clone();
            widget::toggler(on).on_toggle(move |on| {
                let mut glint = glint.clone();
                set(&mut glint, on);
                Message::Set(glint)
            })
        };
        let toggle = move |label, on, set: fn(&mut Light, bool)| {
            let toggler = widget::toggler(on).on_toggle(move |on| {
                let mut light = light;
                set(&mut light, on);
                Message::Light(light)
            });
            option(label, toggler.into())
        };
        let slider = move |label, range, value: f32, set: fn(&mut Light, f32)| {
            widget::row::with_capacity(3)
                .push(widget::text::body(label).width(Length::Fixed(80.0)))
                .push(
                    widget::slider(range, value, move |value| {
                        let mut light = light;
                        set(&mut light, value);
                        Message::Light(light)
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

        let reset = match &self.before_reset {
            Some(before) => {
                widget::button::text("Undo reset").on_press(Message::Set(before.clone()))
            }
            None => widget::button::text("Reset").on_press(Message::Reset),
        };
        let bar_outline = widget::tooltip(
            option(
                "Bar outline",
                toggler(self.glint.bar_outline, |g, on| g.bar_outline = on).into(),
            ),
            widget::text::body("Open at the bottom, for bars without their own outline"),
            widget::tooltip::Position::Top,
        );

        let range = widget::tooltip(
            slider("Range", Light::RANGE, light.range, |l, v| l.range = v),
            widget::text::body("How far the light reaches, 100 % is the height of the screen"),
            widget::tooltip::Position::Top,
        );
        let falloff = widget::tooltip(
            slider("Falloff", Light::FALLOFF, light.falloff, |l, v| {
                l.falloff = v
            }),
            widget::text::body("How much darker it gets with distance, 100 % is like real light"),
            widget::tooltip::Position::Top,
        );

        let pairs: [[Element<'_, Message>; 2]; 6] = [
            [
                slider("Brightness", 0.0..=1.0, light.brightness, |l, v| {
                    l.brightness = v
                })
                .into(),
                slider("Length", Light::LENGTH, light.length, |l, v| l.length = v).into(),
            ],
            [range.into(), falloff.into()],
            [
                slider("Reflection", 0.0..=1.0, light.reflection, |l, v| {
                    l.reflection = v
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
                slider("Light X", 0.0..=1.0, light.place[0], |l, v| l.place[0] = v).into(),
                slider("Light Y", 0.0..=1.0, light.place[1], |l, v| l.place[1] = v).into(),
            ],
            [
                toggle("Windows", light.windows, |l, on| l.windows = on).into(),
                toggle("Popups and menus", light.popups, |l, on| l.popups = on).into(),
            ],
            [
                toggle("Bar", light.bar, |l, on| l.bar = on).into(),
                bar_outline.into(),
            ],
        ];

        let pick = widget::button::text("Pick from screen")
            .on_press_maybe((!self.picking).then_some(Message::PickFromScreen));
        let name = option("Color", pick.into());
        let color = self.picker.view(light.color, self.show_picker);
        let mut lights = widget::row::with_capacity(self.glint.lights.len() + 3)
            .push(widget::text::body("Lights").width(Length::Fill))
            .align_y(Alignment::Center)
            .spacing(space.space_xxs);
        if self.glint.lights.len() > 1 {
            lights = lights.push(widget::button::text("Remove").on_press(Message::RemoveLight));
        }
        for (index, light) in self.glint.lights.iter().enumerate() {
            lights = lights.push(light_button(index, light.color, index == self.selected));
        }
        if self.glint.lights.len() < GlintConfig::MAX_LIGHTS {
            let add = widget::button::icon(widget::icon::from_name("list-add-symbolic"))
                .on_press(Message::AddLight);
            let hint = widget::text::body("Add a light");
            lights = lights.push(widget::tooltip(add, hint, widget::tooltip::Position::Top));
        }

        let mut list = widget::list_column()
            .list_item_padding([space.space_xxs / 2, space.space_s])
            .add(
                widget::row::with_capacity(3)
                    .push(widget::text::body("Glint").width(Length::Fill))
                    .push(reset)
                    .push(toggler(self.glint.enabled, |g, on| g.enabled = on))
                    .align_y(Alignment::Center)
                    .spacing(space.space_m),
            )
            .add(lights);
        list = if wide {
            list.add(name.push(color).spacing(space.space_xs))
        } else {
            list.add(name)
                .add(widget::container(color).align_right(Length::Fill))
        };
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

/// A dot in the light's color, and its number
fn light_button<'a>(index: usize, color: [f32; 3], selected: bool) -> Element<'a, Message> {
    let dot = widget::container(widget::Space::new())
        .width(Length::Fixed(12.0))
        .height(Length::Fixed(12.0))
        .style(move |theme: &cosmic::Theme| widget::container::Style {
            background: Some(Color::from(color).into()),
            border: Border {
                color: theme.cosmic().palette.neutral_8.into(),
                width: 1.0,
                radius: 6.0.into(),
            },
            ..Default::default()
        });
    let content = widget::row::with_capacity(2)
        .push(dot)
        .push(widget::text::body((index + 1).to_string()))
        .align_y(Alignment::Center)
        .spacing(6);
    widget::button::custom(content)
        .name(format!("Light {}", index + 1))
        .class(if selected {
            cosmic::theme::Button::Suggested
        } else {
            cosmic::theme::Button::Text
        })
        .padding([4, 10])
        .on_press(Message::Select(index))
        .into()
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
        let _ = one.update(Message::Light(Light {
            brightness: 0.25,
            ..one.light()
        }));
        let _ = one.update(Message::Save);
        let _ = two.update(Message::Changed);
        let _ = two.update(Message::Light(Light {
            color: [1.0, 0.0, 0.0],
            ..two.light()
        }));
        let _ = two.update(Message::Changed);
        assert_eq!(
            two.light().color,
            [1.0, 0.0, 0.0],
            "what is not saved yet stays"
        );
        let _ = two.update(Message::Save);
        let _ = one.update(Message::Changed);
        assert_eq!(
            (one.light().brightness, one.light().color),
            (0.25, [1.0, 0.0, 0.0])
        );
        assert_eq!(one.glint, two.glint);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn reset_can_be_undone_until_the_next_change() {
        let mine = GlintConfig {
            enabled: false,
            bar_outline: true,
            lights: vec![
                Light::default(),
                Light {
                    brightness: 0.25,
                    place: [0.1, 0.9],
                    ..Default::default()
                },
            ],
        };
        let folder = std::env::temp_dir().join(format!("holyglint-reset-{}", std::process::id()));
        let mut page = Page {
            config: cosmic_config::Config::with_custom_path("test", 1, folder.clone()).ok(),
            glint: mine.clone(),
            selected: 1,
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
        assert_eq!(
            page.before_reset.as_ref(),
            Some(&mine),
            "saving it is no new change"
        );
        let _ = page.update(Message::Set(mine.clone()));
        assert_eq!((&page.glint, &page.before_reset), (&mine, &None));

        let _ = page.update(Message::Reset);
        let _ = page.update(Message::Light(Light {
            length: 2.0,
            ..page.light()
        }));
        assert_eq!(page.before_reset, None);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn options_belong_to_the_selected_light() {
        let mut page = Page {
            config: None,
            glint: GlintConfig::default(),
            ..Page::new("").0
        };
        let red = [1.0, 0.0, 0.0];
        let _ = page.update(Message::AddLight);
        let _ = page.update(Message::Light(Light {
            color: red,
            ..page.light()
        }));
        let colors =
            |page: &Page| -> Vec<_> { page.glint.lights.iter().map(|l| l.color).collect() };
        assert_eq!((page.selected, colors(&page)), (1, vec![[1.0; 3], red]));

        let _ = page.update(Message::Select(0));
        let _ = page.update(Message::Color(color::Change::Typed(1, "0".into())));
        assert_eq!(
            colors(&page),
            [[1.0, 0.0, 1.0], red],
            "the picker follows the selection"
        );
        let _ = page.update(Message::Move(1, [0.25, 0.5]));
        assert_eq!(
            (page.selected, page.glint.lights[1].place),
            (0, [0.25, 0.5])
        );

        let _ = page.update(Message::Select(1));
        let _ = page.update(Message::RemoveLight);
        assert_eq!((page.selected, colors(&page)), (0, vec![[1.0, 0.0, 1.0]]));
    }
}
