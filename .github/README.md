# HolyGlint

A light that glints on the outlines of your COSMIC desktop. Windows, the bar and popups all face the same light, so the glint slides along their edges while you move them.

![HolyGlint](../holyglint/docs/screenshot.png)

The HolyGlint app changes it live, without logging out:

- presets, or your own color
- brightness, length, and the reflection on the opposite side
- where the light is: drag the dot on a small copy of your desktop
- windows, bar and popups separately on or off

**Early version.** It has been tested on one PC so far (Pop!_OS 24.04, Nvidia).

## How it works

COSMIC has no plugins for this, so HolyGlint is a copy of [cosmic-comp](https://github.com/pop-os/cosmic-comp), COSMIC's display program, with the glint added, plus a settings app. It installs next to normal COSMIC as its own choice on the login screen. It starts normal COSMIC instead when it crashed moments ago or when COSMIC was updated and this build no longer matches.

## Install

For Pop!_OS 24.04. You need [Rust](https://rustup.rs) and these packages:

```sh
sudo apt install git build-essential pkg-config libudev-dev libgbm-dev libxkbcommon-dev libegl1-mesa-dev libwayland-dev libinput-dev libdbus-1-dev libsystemd-dev libseat-dev libdisplay-info-dev libpixman-1-dev
./holyglint/install.sh
```

The script builds everything, installs it in your home folder and prints the one command that adds the login entry.

## Remove

```sh
sudo rm /usr/share/wayland-sessions/holyglint.desktop
rm -r ~/.local/share/holyglint ~/.local/share/applications/local.holyglint.HolyGlint.desktop ~/.local/share/icons/hicolor/scalable/apps/local.holyglint.HolyGlint.svg
rm -f ~/.config/cosmic/com.system76.CosmicComp/v1/glint
```

## What is where

- `holyglint/`: the app, the login entry, the installer and the tests
- `cosmic-comp-config/src/glint.rs`: the settings and the math both programs share
- `src/backend/render/wayland/glint.rs`, `src/backend/render/shaders/rounded_outline.frag`: drawing the glint
- everything else is cosmic-comp, at the commit named in `holyglint/based-on`

## License

GPL-3.0-only, like cosmic-comp, which is made by System76 and its contributors. HolyGlint is not affiliated with System76.
