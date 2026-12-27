# Cosmic Plus

Extras for the [COSMIC](https://system76.com/cosmic) desktop. You pick the parts you want, and nothing else gets installed.

![A window is hidden and falls into its icon in the bar like into a black hole, then a click brings it back](../plus/docs/black-hole.gif)

*Slowed down, so you can see it.*

| Part | What you get |
|---|---|
| **HolyGlint** | A light that glints on the outlines of windows, the bar and popups. |
| **Animations** | Hidden windows fall into their icon like into a black hole, closed ones vanish in a whirl, new ones pop up, and the bar's popups slide. |
| **KosmicPlayer** | A media popup for the bar, with live YouTube video. |
| **Bar buttons** | A folder for hidden icons with an arrow, and evenly spaced buttons. |
| **Taskbar** | One floating bar at the bottom instead of COSMIC's two, with the bar buttons in it. It hides behind windows. |

The settings of the first three are in one app, **Cosmic Plus**. It only has pages for the parts you picked.

![The Cosmic Plus app with its page for the animations](../plus/docs/app.png)

![The taskbar, with KosmicPlayer open above its button](../plus/docs/taskbar.png)

> [!NOTE]
> This is an early version for Pop!_OS 24.04. So far it runs on one PC (with Nvidia graphics), and the installer has been tried on a fresh system too.

## Install

```sh
curl -LO https://github.com/Kogson/cosmic-plus/releases/latest/download/cosmic-plus.tar.xz
tar xf cosmic-plus.tar.xz
cosmic-plus/install.sh
```

It asks which parts you want. Everything goes into your home folder, and you can delete the download afterwards. Run a newer download the same way to update or to add parts. What you already have stays.

You can also name the parts right away: `cosmic-plus/install.sh animations kosmicplayer`. The names are `holyglint`, `animations`, `kosmicplayer`, `bar` and `taskbar`.

- **HolyGlint and Animations** need their own version of COSMIC's display program, [cosmic-comp](https://github.com/pop-os/cosmic-comp). It becomes a second choice on the login screen, **COSMIC Plus**, and your normal COSMIC stays as it is. The installer prints the one command that needs `sudo` for that. If you pick only one of the two, the other one is switched off.
- **KosmicPlayer** needs a few packages, and the installer tells you which. For YouTube's picture, your browser also needs [its extension](https://github.com/Kogson/KosmicPlayer#youtubes-picture).
- **Taskbar** replaces your bars right away, in the colors of your theme and in a size that fits your screen. The installer saves your old ones first, and removing the part brings them back. An update leaves the taskbar the way you changed it.
- **Only HolyGlint?** It has [its own app and page](https://github.com/Kogson/holyglint), and the installer takes you there.

### Buttons for the bar

The taskbar has them already. For your own bar, open COSMIC's settings, go to Desktop > Panel > Applets and click "Add applet":

| Button | From | What it is |
|---|---|---|
| KosmicPlayer Button | KosmicPlayer | Opens the player. |
| Status Hub | Bar buttons | The folder for the icons of background apps. Take "Notifications Tray" out of the bar when you use it. |
| Launcher (even spacing), KosmicPlayer (even spacing) | Bar buttons | Narrower buttons, for a bar where all gaps are the same. |

## After a COSMIC update

When COSMIC's display program gets an update, COSMIC Plus on the login screen starts normal COSMIC, so you can always log in, just without the light and the animations. Get the newest download and run it again. If the installer says that it is made for another version, there is no Cosmic Plus for the new COSMIC yet.

## Remove

```sh
~/.local/share/cosmic-plus/remove.sh
```

It asks which parts should go, or takes `all`. Your settings stay in `~/.config/cosmic`. Without the taskbar, your bars are the way they were before you installed it.

## Build it yourself

1. Install [Rust](https://rustup.rs) and these packages:

   ```sh
   sudo apt install git build-essential pkg-config libudev-dev libgbm-dev libxkbcommon-dev libegl1-mesa-dev libwayland-dev libinput-dev libdbus-1-dev libsystemd-dev libseat-dev libdisplay-info-dev libpixman-1-dev
   ```

2. Get the source and pick your parts. The first build takes a while.

   ```sh
   git clone --recurse-submodules https://github.com/Kogson/cosmic-plus
   cosmic-plus/install.sh
   ```

## For developers

| Where | What |
|---|---|
| `install.sh`, `plus/remove.sh`, `plus/test-install.sh` | the installer, the way back, and the test for both with pretend build tools |
| `plus/pack.sh` | makes the ready-made download |
| `plus/app` | the app and the Animations page |
| `holyglint`, `plus/kosmicplayer/settings` | the other two pages, each also an app of its own |
| `cosmic-comp-config/src/animations.rs` | the settings of the animations |
| `plus/docs` | what was decided, and why |

Everything else is cosmic-comp at the commit named in `holyglint/based-on`, and [its own README](../README.md) covers it.

## License

[GPL-3.0-only](../LICENSE), like cosmic-comp, which is made by System76 and its contributors. Cosmic Plus is not affiliated with System76.
