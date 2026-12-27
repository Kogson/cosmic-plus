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
export PATH="$work/tools:$PATH" SESSIONS="$work/sessions"
mkdir "$SESSIONS"

new_home() { export HOME; HOME=$(mktemp -d -p "$work"); export CARGO_TARGET_DIR=$HOME/target; share=$HOME/.local/share; desktop=$HOME/.config/cosmic/com.system76.CosmicComp/v1; }
install() { "$repo/install.sh" "$@" >"$HOME/out" 2>&1 || { cat "$HOME/out"; echo "FAILED: $*"; exit 1; }; }
remove() { "$share/cosmic-plus/remove.sh" "$@" >"$HOME/out" 2>&1 || { cat "$HOME/out"; echo "FAILED: remove $*"; exit 1; }; }
login() { sed -n 's/^Name=//p' "$share/cosmic-plus/session/cosmic-plus.desktop"; }
left() { (cd "$HOME" && find .local -type f -o -type l | grep -v '^\.local/share/icons/hicolor/index' | sort | tr '\n' ' '); }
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

new_home; mkdir "$work/few"; ln -s /usr/bin/* "$work/few"; rm "$work/few/pactl"
if PATH="$work/tools:$work/few" "$repo/install.sh" animations kosmicplayer >"$work/out" 2>&1; then echo "missing packages accepted"; exit 1; fi
is "missing packages change nothing" "$(ls -A "$HOME")$(grep -c "sudo apt install python3-gi" "$work/out")" "1"

new_home; tool dpkg-query "echo '1~abcdefg'"
if "$repo/install.sh" animations kosmicplayer >"$work/out" 2>&1; then echo "other COSMIC version accepted"; exit 1; fi
is "another COSMIC version changes nothing" "$(ls -A "$HOME")$(grep -c "made for cosmic-comp" "$work/out")" "1"
tool dpkg-query "echo '1~$(cat "$repo/holyglint/based-on")'"

new_home; echo "2 3" | install
is "picked by numbers" "$(tr '\n' ' ' <"$share/cosmic-plus/parts")" "animations kosmicplayer "

new_home; install animations bar
is "bar buttons without the player" "$(entries)" "CosmicPlus Launcher cosmic-ext-applet-status-hub "

new_home; mkdir -p "$share/holyglint" "$desktop"; touch "$share/holyglint/holyglint"; chmod +x "$share/holyglint/holyglint"
printf '(\n    enabled: true,\n    length: 2.0,\n)' >"$desktop/glint"
install animations
is "HolyGlint was here before" "$(tr '\n' ' ' <"$share/cosmic-plus/parts")" "holyglint animations "
is "and keeps shining" "$(tr -d '\n ' <"$desktop/glint")" "(enabled:true,length:2.0,)"
is "login name with Cosmic Plus" "$(login)" "COSMIC Plus"
is "HolyGlint's own folder is gone" "$(ls -d "$share/holyglint" 2>/dev/null)" ""

new_home; mkdir -p "$share/holyglint"; touch "$share/holyglint/holyglint" "$share/holyglint/start"; chmod +x "$share/holyglint/holyglint"; touch "$SESSIONS/holyglint.desktop"
install animations
is "HolyGlint's login entry still works" "$(ls "$share/holyglint")" "start"
grep -q "sudo rm $SESSIONS/holyglint.desktop" "$HOME/out" || { echo "does not say how to take it off"; exit 1; }
rm "$SESSIONS/holyglint.desktop"

new_home; mkdir -p "$share/holyglint"; touch "$share/holyglint/holyglint"; chmod +x "$share/holyglint/holyglint"
install animations; remove holyglint
is "HolyGlint without settings of its own" "$(cat "$desktop/glint")$(cat "$desktop/animations")" "(enabled: false)(enabled: true)"

new_home; (cd "$repo" && DEST='' holyglint/install.sh) >"$HOME/out" 2>&1
is "login name of HolyGlint alone" "$(sed -n 's/^Name=//p' "$share/holyglint/holyglint.desktop")" "COSMIC HolyGlint"

new_home; install holyglint animations kosmicplayer bar
is "everything" "$(entries)" "Button CosmicPlus Launcher Player Popup cosmic-ext-applet-status-hub "
echo "animations" | remove
is "animations are off" "$(cat "$desktop/animations")$(cat "$desktop/glint")" "(enabled: false)(enabled: true)"
is "and gone from the list" "$(tr '\n' ' ' <"$share/cosmic-plus/parts")" "holyglint kosmicplayer bar "
install animations
is "back again" "$(cat "$desktop/animations")" "(enabled: true)"
remove animations bar
is "without the bar's buttons" "$(entries)$(ls "$share/status-hub" 2>/dev/null)" "Button CosmicPlus Popup "
touch "$SESSIONS/cosmic-plus.desktop"; remove holyglint
is "the login entry starts normal COSMIC" "$(ls "$share/cosmic-plus/session")$(tail -1 "$share/cosmic-plus/session/start")" "startexec /usr/bin/start-cosmic"
is "the player keeps its page" "$(entries)" "Button CosmicPlus Popup "
if "$share/cosmic-plus/remove.sh" animations >/dev/null 2>&1; then echo "removed what is not there"; exit 1; fi
rm "$SESSIONS/cosmic-plus.desktop"; remove all
is "nothing left once the login entry is gone" "$(left)" ""

for part in "animations" "kosmicplayer" "bar" "holyglint bar" "holyglint animations kosmicplayer bar"; do
	new_home; install $part; remove all
	is "nothing left of $part" "$(left)" ""
done

# The ready-made download needs no build tools.
new_home; mkdir "$HOME/out.d"; "$repo/plus/pack.sh" "$HOME/out.d" >"$HOME/out" 2>&1 || { cat "$HOME/out"; exit 1; }
tar x -C "$work" -f "$HOME/out.d/cosmic-plus.tar.xz"
(cd "$HOME/out.d" && sha256sum --quiet -c cosmic-plus.tar.xz.sha256)
download=$work/cosmic-plus
tool cargo 'echo "cargo was used" >>"$HOME/log"; exit 1'; tool git 'exit 1'
for part in "kosmicplayer" "holyglint animations kosmicplayer bar"; do
	new_home; (cd / && "$download/install.sh" $part) >"$HOME/out" 2>&1 || { cat "$HOME/out"; exit 1; }
	is "download: $part" "$(tr '\n' ' ' <"$share/cosmic-plus/parts")$(grep -c "cargo was" "$HOME/log")" "$part 0"
done
echo ok
