# The Cosmic Plus app and its installer

Approved on 2026-12-27.

**Why:** one place for all settings, and nobody gets anything they did not ask for.

## The app

One window with a page for each installed part, in a sidebar. With a single page there is no sidebar.

| Page | What is on it |
|---|---|
| HolyGlint | what HolyGlint's own app has, light preview included |
| KosmicPlayer | what KosmicPlayer's own app has, "Open player" included |
| Animations | black hole when hiding, whirl when closing, pop when opening, bar popups slide, speed 25 to 300 % |

- The animation settings are the key `animations` of the desktop (`com.system76.CosmicComp`), followed live like `glint`.
  Whatever is switched off behaves like normal COSMIC.
- With Cosmic Plus only its own entry is in the launcher.
- Size, position and icons of the bar stay in COSMIC's settings.

## The installer

`./install.sh` asks which parts to install: HolyGlint, Animations, KosmicPlayer, the bar's buttons. The same as words:
`./install.sh animations kosmicplayer`.

- Nothing is picked beforehand. What is already here stays.
- HolyGlint and the animations are in the same display program. The one that was not picked is switched off in it and has
  no page.
- Only HolyGlint: opens HolyGlint's page on GitHub, because it has its own app. Only KosmicPlayer: installs its own app.
- The bar's settings are left alone.

## For other people

Asked for on the same day, before the first release.

- The login screen says COSMIC Plus. COSMIC HolyGlint is only for people who have HolyGlint on its own. So Cosmic Plus has
  its own folder for the display program, `~/.local/share/cosmic-plus/session`, and an older HolyGlint login entry keeps
  working until it is taken off the login screen.
- `remove.sh` takes away single parts or everything, but not the settings.
- `pack.sh` makes a download with the finished programs, so nobody needs Rust. `install.sh` uses the programs in the folder
  `ready`, if there is one.
- The installer checks the COSMIC version and the packages before it changes anything.
- The bar's buttons are added in COSMIC's settings. The bar settings of one particular PC are not in here anymore.

## The taskbar

Approved on 2026-12-27 as a fifth optional part.

- One floating bar at the bottom instead of COSMIC's two: launcher, workspaces and apps, then the open apps, then the
  player, the hub, status icons, clock and power. It hides when a window covers it.
- It takes the colors of people's own theme. Pinned apps, wallpaper and fonts are not part of it.
- The bar buttons come with it. Taking those away takes the taskbar away too.
- The old bars are saved in `~/.local/share/cosmic-plus/old-bar` and come back when it is removed.
- Not a page in the app: size, position and icons can be changed in COSMIC's settings.

## Approaches

1. **Both apps become a library with a page, used by their own small app and by Cosmic Plus (chosen).** One copy of
   everything.
2. A window that only starts the other apps. Less work, but not one app.
3. Copies of both pages in Cosmic Plus. Everything would have to be changed twice.

## Work

- [x] Desktop: `AnimationsConfig`, used where the four animations start, and for how long they take.
- [x] HolyGlint and KosmicPlayer as libraries, their own apps unchanged for the user.
- [x] The app in `plus/app`.
- [x] The installer, with a test that runs it with pretend build tools for every kind of choice.
- [x] Sealed desktop: every switch on and off, speed, the app's pages.
