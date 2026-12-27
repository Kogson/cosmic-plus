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
