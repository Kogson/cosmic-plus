# HolyGlint design

**Why:** a light that glints on every outline, as an app with settings that other people can use too. What makes it special is one light shared by windows, the bar and popups.

**Approaches:** (1) COSMIC first, own build of its display program plus a settings app: **picked**, because it already worked. (2) A KDE or Hyprland plugin: real plugin systems, but from scratch. (3) Propose it to System76: they decide if and when. Could still follow later.

**Goals:** a small COSMIC app that changes the glint live, without logging out:
glint on/off, preset, color (white or custom), brightness, length, reflection, light position (drag a dot on a little screen), show on windows / bar / popups.

**Rules**
- Broken or hand-edited settings never crash the desktop or produce garbage: values are limited to their range.
- Stays a separate login entry with the fallback to normal COSMIC. The app says so when the running session has no glint.
- COSMIC's code is GPL-3.0, so HolyGlint is too.
- The preview shows the current wallpaper.
- Center lines in the preview are an option, off by default, to help place the light. While they are on, the light jumps onto a line that is closer than 8 pixels. The app keeps this in its own settings, because the display program has no use for it.
- Bar outline: COSMIC can only outline a floating bar all around or not at all. HolyGlint can draw one that is open at the bottom, in the color of the active window's outline. Off by default, and meant for bars whose own outline is off.

**Not now:** packages, other desktops, animated light, per-window rules, moving the light without a mouse.

**Details:** settings are one key (`glint`) next to COSMIC's own display settings, because those already reach the display program live. The app is a workspace member of the cosmic-comp source, so both use one settings type.
