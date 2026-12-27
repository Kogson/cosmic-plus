# Cosmic Plus

Extras for the [COSMIC](https://system76.com/cosmic) desktop. You pick the parts you want, and nothing else gets installed.

| Part | What you get |
|---|---|
| **HolyGlint** | A light that glints on the outlines of windows, the bar and popups. |
| **Animations** | Hidden windows fall into their icon like into a black hole, closed ones vanish in a whirl, new ones pop up, and the bar's popups slide. |
| **KosmicPlayer** | A media popup for the bar, with live YouTube video. |
| **Bar buttons** | A folder for hidden icons with an arrow, and evenly spaced buttons. |

The settings of the first three are in one app, **Cosmic Plus**. It only has pages for the parts you picked.

> [!NOTE]
> This is an early version. So far it has been tested on one PC (Pop!_OS 24.04, Nvidia).

## Install

1. Install [Rust](https://rustup.rs) and the packages needed for building:

   ```sh
   sudo apt install git build-essential pkg-config libudev-dev libgbm-dev libxkbcommon-dev libegl1-mesa-dev libwayland-dev libinput-dev libdbus-1-dev libsystemd-dev libseat-dev libdisplay-info-dev libpixman-1-dev
   ```

2. Download Cosmic Plus and pick your parts:

   ```sh
   git clone --recurse-submodules https://github.com/Kogson/cosmic-plus
   cd cosmic-plus
   ./install.sh
   ```

   Or name them right away: `./install.sh animations kosmicplayer`. The names are `holyglint`, `animations`, `kosmicplayer` and `bar`.

Run it again to add a part or to update. What you already have stays.

- **HolyGlint and Animations** need their own build of COSMIC's display program, [cosmic-comp](https://github.com/pop-os/cosmic-comp). It becomes a second choice on the login screen, called COSMIC HolyGlint, and your normal COSMIC stays as it is. The first build takes a while. At the end the installer prints the one command that needs `sudo`. If you pick only one of the two, the other one is switched off.
- **Only HolyGlint?** It has [its own app and page](https://github.com/Kogson/holyglint), and the installer takes you there.
- **Only KosmicPlayer?** You get [its own settings window](https://github.com/Kogson/KosmicPlayer) instead of the Cosmic Plus app.
- **Bar buttons** do not change your bar by themselves. [How to use them](../plus/README.md)

## After a COSMIC update

When cosmic-comp is updated, the COSMIC HolyGlint login starts normal COSMIC, so you can always log in, just without the light and the animations. Run `git pull --recurse-submodules` and `./install.sh` again. If the installer says the versions differ, Cosmic Plus has not been updated for the new COSMIC yet.

## Remove

There is no uninstaller yet. For the display program, log in to normal COSMIC first.

| Part | Remove |
|---|---|
| Display program | `/usr/share/wayland-sessions/holyglint.desktop` (needs `sudo`), `~/.local/share/holyglint` |
| The app | `~/.local/share/cosmic-plus`, `~/.local/share/applications/io.github.kogson.CosmicPlus.desktop` |
| Bar buttons | `~/.local/share/status-hub`, after taking them out of the bar |
| KosmicPlayer | `systemctl --user disable --now kosmicplayer-clock`, then `~/.local/share/kosmicplayer`, `~/.local/bin/kosmicplayer`, `~/.config/systemd/user/kosmicplayer-clock.service` and `~/.local/share/applications/io.github.kogson.KosmicPlayer*` |

## For developers

| Where | What |
|---|---|
| `install.sh`, `plus/test-install.sh` | the installer, and its test with pretend build tools |
| `plus/app` | the app and the Animations page |
| `holyglint`, `plus/kosmicplayer/settings` | the other two pages, each also an app of its own |
| `cosmic-comp-config/src/animations.rs` | the settings of the animations |
| `plus/docs` | what was decided, and why |

Everything else is cosmic-comp at the commit named in `holyglint/based-on`, and [its own README](../README.md) covers it.

## License

[GPL-3.0-only](../LICENSE), like cosmic-comp, which is made by System76 and its contributors. Cosmic Plus is not affiliated with System76.
