#!/bin/bash
# Runs install.sh with pretend build tools in an empty home folder, for every kind of choice.
set -eu
repo=$(dirname "$(dirname "$(realpath "$0")")")
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
mkdir "$work/tools"
tool() { printf '#!/bin/bash\n%s\n' "$2" >"$work/tools/$1"; chmod +x "$work/tools/$1"; }
tool cargo 'echo "cargo $*" >>"$HOME/log"; mkdir -p "$CARGO_TARGET_DIR/release"; cd "$CARGO_TARGET_DIR/release"; touch cosmic-comp holyglint cosmic-plus kosmicplayer-settings cosmic-ext-applet-status-hub bar-button; chmod +x *'
tool systemctl 'echo "systemctl $*" >>"$HOME/log"'
tool xdg-open 'echo "open $*" >>"$HOME/log"'
tool dpkg-query "echo '1~$(cat "$repo/holyglint/based-on")'"
tool git 'case "$*" in *clone*) mkdir -p "${@: -1}";; *rev-parse*) echo 2a0cb426179a7729b407b0f47e7f012ccb14274e;; esac'
unset XDG_DATA_HOME XDG_CONFIG_HOME COSMIC_PLUS DEST
export PATH="$work/tools:$PATH" SESSIONS="$work/none"

new_home() { export HOME; HOME=$(mktemp -d -p "$work"); export CARGO_TARGET_DIR=$HOME/target; share=$HOME/.local/share; desktop=$HOME/.config/cosmic/com.system76.CosmicComp/v1; }
install() { "$repo/install.sh" "$@" >"$HOME/out" 2>&1 || { cat "$HOME/out"; echo "FAILED: $*"; exit 1; }; }
entries() { (cd "$share/applications" 2>/dev/null && ls | sed 's/\.desktop$//; s/.*\.//' | LC_ALL=C sort | tr '\n' ' ') || true; }
is() { [ "$2" = "$3" ] || { echo "$1: got \"$2\", wanted \"$3\""; exit 1; }; }

new_home; install holyglint
is "only HolyGlint opens its page" "$(cat "$HOME/log")" "open https://github.com/Kogson/holyglint"
is "and installs nothing" "$(ls -A "$HOME" | tr '\n' ' ')" "log out "

new_home; echo "" | install
is "nothing picked" "$(ls -A "$HOME")" "out"
new_home; if "$repo/install.sh" 2 frogs >/dev/null 2>&1; then echo "unknown part accepted"; exit 1; fi
is "unknown part" "$(ls -A "$HOME")" ""

new_home; install kosmicplayer
is "only the player has its own window" "$(entries)" "Button KosmicPlayer Popup "
is "no display program" "$(ls "$share" | tr '\n' ' ')" "applications cosmic-plus icons kosmicplayer "
is "settings of the desktop untouched" "$(ls "$desktop" 2>/dev/null)" ""

install animations
is "added animations" "$(tr '\n' ' ' <"$share/cosmic-plus/parts")" "animations kosmicplayer "
is "one window for both" "$(entries)" "Button CosmicPlus Popup "
is "light is off" "$(cat "$desktop/glint")" "(enabled: false)"
is "animations are on" "$(cat "$desktop/animations")" "(enabled: true)"
printf '(\n    enabled: true,\n    speed: 2.0,\n)' >"$desktop/animations"
echo 1 | install
is "light is on" "$(cat "$desktop/glint")" "(enabled: true)"
is "own settings stay" "$(tr -d '\n ' <"$desktop/animations")" "(enabled:true,speed:2.0,)"
"$repo/plus/kosmicplayer/install.sh" >/dev/null 2>&1
is "updating the player alone" "$(entries)" "Button CosmicPlus Popup "

new_home; echo "2 3" | install
is "picked by numbers" "$(tr '\n' ' ' <"$share/cosmic-plus/parts")" "animations kosmicplayer "

new_home; install animations bar
is "bar buttons without the player" "$(entries)" "BarLauncher CosmicPlus cosmic-ext-applet-status-hub "

new_home; mkdir -p "$share/holyglint" "$desktop"; touch "$share/holyglint/holyglint"; chmod +x "$share/holyglint/holyglint"
printf '(\n    enabled: true,\n    length: 2.0,\n)' >"$desktop/glint"
install animations
is "HolyGlint was here before" "$(tr '\n' ' ' <"$share/cosmic-plus/parts")" "holyglint animations "
is "and keeps shining" "$(tr -d '\n ' <"$desktop/glint")" "(enabled:true,length:2.0,)"
echo ok
