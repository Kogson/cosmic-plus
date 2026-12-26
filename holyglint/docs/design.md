# HolyGlint design (2026-12-26)

**Why:** the user loves the light that glints on every outline and wants it as an app with settings, later for other people too. What makes it special is one light shared by windows, the bar and popups.

**Approaches:** (1) COSMIC first, own build of its display program plus a settings app: **picked**, it already works and the user runs COSMIC. (2) KDE or Hyprland plugin: real plugin systems, but from scratch on a desktop the user doesn't use. (3) Propose it to System76: they decide if and when. Could still follow later.

**Goals:** a small COSMIC app that changes the glint live, without logging out:
glint on/off, preset, color (white or custom), brightness, length, reflection, light position (drag a dot on a little screen), show on windows / bar / popups.

**Rules**
- Default settings look exactly like the glint the user already approved.
- Broken or hand-edited settings never crash the desktop or produce garbage: values are limited to their range.
- Stays a separate login entry with the fallback to normal COSMIC. The app says so when the running session has no glint.
- COSMIC's code is GPL-3.0, so HolyGlint is too. Nothing gets published without asking the user.

- The preview shows the current wallpaper (asked for by the user after seeing the app).
- Center lines in the preview are an option, off by default, to help place the light. While they are on, the light jumps onto a line that is closer than 8 pixels. The app keeps this in its own settings, because the display program has no use for it.

**Not now:** installer and GitHub page (after the first real login and the user's OK), other desktops, animated light, per-window rules.

**Builder's calls:** settings are one key (`glint`) next to COSMIC's own display settings, because those already reach the display program live; the app is a workspace member of the patched source so both use one settings type; neutral temporary app id `local.holyglint.HolyGlint`; presets Holy White, Soft, Gold, Neon.
