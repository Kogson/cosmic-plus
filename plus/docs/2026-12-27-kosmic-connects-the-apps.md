# Kosmic connects the apps

Approved on 2026-12-27. Kosmic is the connector: the apps are in the list on the left, and on the right is exactly the
menu of the app that is picked. Work on one app never touches the others.

- Every app (HolyGlint, KosmicPlayer) is a project of its own, with its own window, installer and download.
  Its menu exists only there. Only Animations have no app, they are in Kosmic and nowhere else.
- A change in an app comes into Kosmic with the next update of Kosmic. Nobody copies anything by hand.
- The only thing Kosmic adds is the switch "Separate app" above the menu.

## Approaches

1. **Kosmic is built with the newest version of every app (picked).** One command takes them over and tests them. If one
   breaks something, Kosmic keeps the version of it that worked, and the other apps go on.
2. Kosmic loads the menus from the installed apps while it runs. A new menu would be there right away, but it breaks as
   soon as the versions don't fit together, and one broken app takes Kosmic with it.

## How it is built (my calls)

- HolyGlint's repo is COSMIC's display program with the light, and Kosmic's repo is that plus the animations and the
  folder `plus`. So Kosmic takes HolyGlint over by merging it, menu, light and installer together. The menu, the bar outline
  and the better installer were made in Kosmic and move to HolyGlint first. After that nothing in the folder `holyglint` is
  changed in Kosmic, and `connect.sh` stops if it was.
- KosmicPlayer stays a submodule.
- `plus/connect.sh` takes the newest versions from GitHub, or with a folder from the projects in it, as far as they are
  committed. One commit for each app, only after `plus/check.sh` was fine with it, and never back to an older version.
- Limit: the light and the animations are drawn by the same program, and only one version of it can run. A big change of
  how the light is drawn has to be tried together with the animations.
- HolyGlint's installer says how to add HolyGlint to Kosmic if Kosmic is there, instead of installing a second desktop.
