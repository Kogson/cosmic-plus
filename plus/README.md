# The parts besides the desktop

`../install.sh` installs them, if you pick them. `install-bar.sh` installs only the bar's buttons.

| Part | What it is |
|---|---|
| `app` | The Kosmic app, with a page for each installed part. |
| `kosmicplayer` | [KosmicPlayer](https://github.com/Kogson/KosmicPlayer), the media player and its settings window, from its own repo. Change it there. |
| `status-hub.patch` | [Status Hub](https://github.com/marcelogomes90/cosmic-ext-applet-status-hub) 1.6.0, the folder for hidden icons, with an arrow that turns instead of the three dots. |
| `bar-button` (in the same patch) | A bar button like COSMIC's own, but as wide as asked for. COSMIC's have a fixed width, so the icons cannot be spaced evenly with them. The two numbers at the end of `Exec` in `*.desktop` are the space on its left and how much narrower it is, in percent of the width of COSMIC's button. |
| `taskbar`, `install-taskbar.sh` | The taskbar, in the same format as COSMIC's own layouts in `/usr/share/cosmic-layouts`, and the script that saves the old bars and puts it in their place. It leaves out what a PC does not have (battery, Bluetooth, a second keyboard language) and is smaller on screens under 1900 pixels. |
| `remove.sh` | Removes parts. The installer puts a copy next to the app. |
| `connect.sh`, `check.sh` | Take over new versions of the apps, see below. |
| `pack.sh` | Builds everything and makes the download for people without Rust. |

## The apps

Kosmic only connects them. HolyGlint and KosmicPlayer are projects of their own, and Kosmic shows exactly their
menus. So change a menu in the app's own repo, never here. That includes the folder `../holyglint`, which comes from
[HolyGlint](https://github.com/Kogson/holyglint). Only Animations are at home in Kosmic.

`./connect.sh` takes over the newest version of every app from GitHub, and `./connect.sh FOLDER` takes them from the folder
your copies of the projects are in, as far as they are committed. Each one is tested together with Kosmic (`check.sh`) and
gets its own commit. If the tests fail, Kosmic keeps the version it has. `./test-connect.sh` tests that.

To get KosmicPlayer along with a fresh copy of this repo: `git clone --recurse-submodules`.

## A new version

Do this for every update of cosmic-comp too, because the display program only runs with the version it was made for.

1. Merge the commit that Pop!_OS ships into HolyGlint, write it to `holyglint/based-on` there, and run `./connect.sh`.
2. Run `./test-install.sh`, then `./pack.sh FOLDER` on Pop!_OS 24.04.
3. Upload both files from the folder as a new release on GitHub.
