#!/bin/bash
# Runs install.sh with pretend build tools in an empty home folder, for every kind of choice.
set -eu
repo=$(dirname "$(dirname "$(realpath "$0")")")
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
mkdir "$work/tools"
tool() { printf '#!/bin/bash\n%s\n' "$2" >"$work/tools/$1"; chmod +x "$work/tools/$1"; }
tool cargo 'echo "cargo $*" >>"$HOME/log"; mkdir -p "$CARGO_TARGET_DIR/release"; cd "$CARGO_TARGET_DIR/release"; touch cosmic-comp holyglint kosmic kosmicplayer-settings cosmic-ext-applet-status-hub bar-button; chmod +x *'
tool systemctl 'echo "systemctl $*" >>"$HOME/log"'
tool xdg-open 'echo "open $*" >>"$HOME/log"'
packages() { tool dpkg-query "case \"\$*\" in *${2:-nothing}*) exit 1;; *Status*) printf installedinstalled;; *) echo '1~$1';; esac"; } # packages COSMIC [MISSING]
packages "$(cat "$repo/holyglint/based-on")"
tool git 'case "$*" in *clone*) mkdir -p "${@: -1}";; *rev-parse*) echo 2a0cb426179a7729b407b0f47e7f012ccb14274e;; esac'
unset XDG_DATA_HOME XDG_CONFIG_HOME KOSMIC DEST
export PATH="$work/tools:$PATH" SESSIONS="$work/sessions"
mkdir "$SESSIONS"

new_home() { export HOME; HOME=$(mktemp -d -p "$work"); export CARGO_TARGET_DIR=$HOME/target; share=$HOME/.local/share; desktop=$HOME/.config/cosmic/com.system76.CosmicComp/v1; }
install() { "$repo/install.sh" "$@" >"$HOME/out" 2>&1 || { cat "$HOME/out"; echo "FAILED: $*"; exit 1; }; }
remove() { "$share/kosmic/remove.sh" "$@" >"$HOME/out" 2>&1 || { cat "$HOME/out"; echo "FAILED: remove $*"; exit 1; }; }
login() { sed -n 's/^Name=//p' "$share/kosmic/session/kosmic.desktop"; }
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
is "no display program" "$(ls "$share" | tr '\n' ' ')" "applications icons kosmic kosmicplayer "
is "settings of the desktop untouched" "$(ls "$desktop" 2>/dev/null)" ""

install animations
is "added animations" "$(tr '\n' ' ' <"$share/kosmic/parts")" "animations kosmicplayer "
is "one window for both" "$(entries)" "Button Kosmic Popup "
is "light is off" "$(cat "$desktop/glint")" "(enabled: false)"
is "animations are on" "$(cat "$desktop/animations")" "(enabled: true)"
printf '(\n    enabled: true,\n    speed: 2.0,\n)' >"$desktop/animations"
echo 1 | install
is "light is on" "$(cat "$desktop/glint")" "(enabled: true)"
is "own settings stay" "$(tr -d '\n ' <"$desktop/animations")" "(enabled:true,speed:2.0,)"
"$repo/plus/kosmicplayer/install.sh" >/dev/null 2>&1
is "updating the player alone" "$(entries)" "Button Kosmic Popup "

new_home; mkdir "$work/few"; ln -s /usr/bin/* "$work/few"; rm "$work/few/pactl"
if PATH="$work/tools:$work/few" "$repo/install.sh" animations kosmicplayer >"$work/out" 2>&1; then echo "missing packages accepted"; exit 1; fi
is "missing packages change nothing" "$(ls -A "$HOME")$(grep -c "sudo apt install python3-gi" "$work/out")" "1"

new_home; packages abcdefg
if "$repo/install.sh" animations kosmicplayer >"$work/out" 2>&1; then echo "other COSMIC version accepted"; exit 1; fi
is "another COSMIC version changes nothing" "$(ls -A "$HOME")$(grep -c "made for cosmic-comp" "$work/out")" "1"
packages "$(cat "$repo/holyglint/based-on")"

new_home; echo "2 3" | install
is "picked by numbers" "$(tr '\n' ' ' <"$share/kosmic/parts")" "animations kosmicplayer "

new_home; install animations bar
is "bar buttons without the player" "$(entries)" "Kosmic Launcher cosmic-ext-applet-status-hub "

new_home; mkdir -p "$share/holyglint" "$desktop"; touch "$share/holyglint/holyglint"; chmod +x "$share/holyglint/holyglint"
printf '(\n    enabled: true,\n    length: 2.0,\n)' >"$desktop/glint"
install animations
is "HolyGlint was here before" "$(tr '\n' ' ' <"$share/kosmic/parts")" "holyglint animations "
is "and keeps shining" "$(tr -d '\n ' <"$desktop/glint")" "(enabled:true,length:2.0,)"
is "login name with Kosmic" "$(login)" "Kosmic"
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
is "everything" "$(entries)" "Button Kosmic Launcher Player Popup cosmic-ext-applet-status-hub "
echo "animations" | remove
is "animations are off" "$(cat "$desktop/animations")$(cat "$desktop/glint")" "(enabled: false)(enabled: true)"
is "and gone from the list" "$(tr '\n' ' ' <"$share/kosmic/parts")" "holyglint kosmicplayer bar "
install animations
is "back again" "$(cat "$desktop/animations")" "(enabled: true)"
remove animations bar
is "without the bar's buttons" "$(entries)$(ls "$share/status-hub" 2>/dev/null)" "Button Kosmic Popup "
touch "$SESSIONS/kosmic.desktop"; remove holyglint
is "the login entry starts normal COSMIC" "$(ls "$share/kosmic/session")$(tail -1 "$share/kosmic/session/start")" "startexec /usr/bin/start-cosmic"
is "the player keeps its page" "$(entries)" "Button Kosmic Popup "
if "$share/kosmic/remove.sh" animations >/dev/null 2>&1; then echo "removed what is not there"; exit 1; fi
rm "$SESSIONS/kosmic.desktop"; remove all
is "nothing left once the login entry is gone" "$(left)" ""

# A page that is also an app of its own, which Kosmic's window makes: it stays with updates and goes with its part.
separate() { for part in "$@"; do mkdir -p "$share/icons/hicolor/scalable/apps"; touch "$share/applications/io.github.kogson.Kosmic.$part.desktop" "$share/icons/hicolor/scalable/apps/io.github.kogson.Kosmic.$part.svg"; done; }
new_home; install holyglint animations kosmicplayer; separate holyglint kosmicplayer
install bar; "$repo/plus/kosmicplayer/install.sh" >/dev/null 2>&1
is "separate apps stay with updates" "$(entries)" "Button Kosmic Launcher Player Popup cosmic-ext-applet-status-hub holyglint kosmicplayer "
remove animations kosmicplayer
is "and go with their part" "$(entries)$(ls "$share/icons/hicolor/scalable/apps" | grep -c 'Kosmic.kosmicplayer')" "Kosmic Launcher cosmic-ext-applet-status-hub holyglint 0"
remove all; is "nothing left of them" "$(left)" ""

# HolyGlint's own installer, when Kosmic is there: no second desktop, but how to get it into Kosmic.
hint() { if "$repo/holyglint/install.sh" >"$HOME/out" 2>&1; then echo "installed next to Kosmic"; exit 1; fi; }
new_home; install animations; before=$(left); hint
is "HolyGlint belongs into Kosmic" "$(grep -c 'kosmic/install.sh holyglint' "$HOME/out")$(left)" "1$before"
install holyglint; hint
is "or is there already" "$(grep -c 'has HolyGlint already' "$HOME/out")" "1"

# A failed build changes nothing.
new_home; cp "$work/tools/cargo" "$work"; sed -i '2i case "$*" in *"-p kosmic") exit 1;; esac' "$work/tools/cargo"
if "$repo/install.sh" animations >/dev/null 2>&1; then echo "installed without the window"; exit 1; fi
is "a failed build changes nothing" "$(ls -A "$HOME")" ""
cp "$work/cargo" "$work/tools"

# Up to 0.1.0 it was called Cosmic Plus. Everything moves, and the old login entry works as long as it is there.
was() { # was PARTS: an installation of 0.1.0
	old=$share/cosmic-plus; wings=$HOME/.config/cosmic/com.system76.CosmicPanel.Panel/v1/plugins_wings
	mkdir -p "$old/session" "$old/old-bar/com.system76.CosmicPanel.Panel/v1" "$share/applications" "$share/icons/hicolor/scalable/apps" "$(dirname "$wings")" "$desktop"
	printf '%s\n' $1 >"$old/parts"; touch "$old/cosmic-plus" "$old/remove.sh" "$old/session/start" "$old/session/cosmic-comp" "$share/icons/hicolor/scalable/apps/io.github.kogson.CosmicPlus.svg"
	for name in CosmicPlus CosmicPlus.Launcher CosmicPlus.Player; do touch "$share/applications/io.github.kogson.$name.desktop"; done
	echo 'Some((["io.github.kogson.CosmicPlus.Launcher", "com.system76.CosmicAppletTime"], ["io.github.kogson.CosmicPlus.Player"]))' | tee "$wings" >"$old/old-bar/com.system76.CosmicPanel.Panel/v1/plugins_wings"
	echo '(enabled: false)' >"$desktop/glint"; echo '(enabled: true)' >"$desktop/animations"
}
new_home; was "holyglint animations kosmicplayer bar taskbar"; touch "$SESSIONS/cosmic-plus.desktop"; install animations
is "all parts moved" "$(tr '\n' ' ' <"$share/kosmic/parts")$(entries)" "holyglint animations kosmicplayer bar taskbar Button Kosmic Launcher Player Popup cosmic-ext-applet-status-hub "
is "the buttons stay in the bar" "$(cat "$wings")" 'Some((["io.github.kogson.Kosmic.Launcher", "com.system76.CosmicAppletTime"], ["io.github.kogson.Kosmic.Player"]))'
is "and in the saved one" "$(cat "$share/kosmic/old-bar/com.system76.CosmicPanel.Panel/v1/plugins_wings")" "$(cat "$wings")"
is "switches stay" "$(cat "$desktop/glint" "$desktop/animations" | tr '\n' ' ')" "(enabled: false) (enabled: true) "
is "the old login entry starts the new one" "$(realpath "$share/cosmic-plus/session/start")$(ls "$share/cosmic-plus")" "$share/kosmic/session/startsession"
is "and it says how to change it" "$(grep -c "sudo cp $share/kosmic/session/kosmic.desktop $SESSIONS/\|sudo rm $SESSIONS/cosmic-plus.desktop" "$HOME/out")" "2"
is "nothing else has the old name" "$(cd "$HOME" && find .local .config | grep -i 'cosmic-\?plus' | tr '\n' ' ')$(grep -rl CosmicPlus "$HOME/.config" "$HOME/.local" || true)" ".local/share/cosmic-plus .local/share/cosmic-plus/session "
install animations
is "again changes nothing" "$(realpath "$share/cosmic-plus/session/start")" "$share/kosmic/session/start"
remove all
is "the old login entry starts normal COSMIC" "$(tail -1 "$share/cosmic-plus/session/start")" "exec /usr/bin/start-cosmic"
is "and it says how to take it off" "$(grep -c "sudo rm $SESSIONS/cosmic-plus.desktop" "$HOME/out")" "1"
rm "$SESSIONS/cosmic-plus.desktop"
new_home; was "kosmicplayer bar"; rm -r "$share/cosmic-plus/session" "$share/cosmic-plus/old-bar"; install bar
is "moved without a login entry" "$(tr '\n' ' ' <"$share/kosmic/parts")$(ls -d "$share/cosmic-plus" 2>/dev/null)" "kosmicplayer bar "
new_home; was "animations"; packages abcdefg
if "$repo/install.sh" animations >/dev/null 2>&1; then echo "other COSMIC version accepted"; exit 1; fi
is "nothing moves if it can't be installed" "$(ls "$share")" "$(printf 'applications\ncosmic-plus\nicons')"
packages "$(cat "$repo/holyglint/based-on")"

# The taskbar: with its buttons, fitting the screen and the hardware, and the old bars come back.
panel=com.system76.CosmicPanel.Panel/v1
export HARDWARE=$work/hardware; mkdir -p "$HARDWARE/bluetooth/hci0"
screens() { tool cosmic-randr "printf 'output \"DP-1\" enabled=#true {\n  scale $2\n  transform \"$3\"\n    mode 800 600 60000\n    mode $1 60000 current=#true\n}\noutput \"DP-2\" enabled=#false {\n  scale 1.00\n  mode 640 480 60000 current=#true\n}\n'"; }
screens "2560 1440" 1.00 normal
new_home; mkdir -p "$HOME/.config/cosmic/$panel"; echo Left >"$HOME/.config/cosmic/$panel/anchor"; echo mine >"$HOME/.config/cosmic/$panel/name"
before=$(cd "$HOME/.config" && grep -r . . | sort)
echo 5 | install
is "taskbar brings its buttons" "$(tr '\n' ' ' <"$share/kosmic/parts")" "bar taskbar "
bar=$HOME/.config/cosmic/$panel
is "one bar at the bottom" "$(cat "$bar/anchor" "$bar/size" "$bar/../../com.system76.CosmicPanel/v1/entries")" "BottomL[\"Panel\"]"
is "other settings stay" "$(cat "$bar/name")" "mine"
is "Bluetooth but no battery" "$(grep -c Bluetooth "$bar/plugins_wings") $(grep -c Battery "$bar/plugins_wings")" "1 0"
echo Top >"$bar/anchor"; install taskbar
is "an update keeps changes" "$(cat "$bar/anchor")" "Top"
remove bar
is "the old bar is back" "$(cd "$HOME/.config" && grep -r . . | sort)" "$before"
is "nothing left of the taskbar" "$(left)" ""
mkdir -p "$HARDWARE/power_supply/BAT0"; rm -r "$HARDWARE/bluetooth"
for screen in "1366 768:1.00:normal:S" "3840 2160:2.00:normal:L" "3840 2160:2.50:normal:S" "2560 1440:1.00:90:S"; do
	IFS=: read -r mode scale turn size <<<"$screen"
	new_home; screens "$mode" "$scale" "$turn"; mkdir -p "$desktop"; echo '(layout: "us,de")' >"$desktop/xkb_config"; install taskbar; bar=$HOME/.config/cosmic/$panel
	is "size for $screen" "$(cat "$bar/size")" "$size"
done
is "a button for two keyboard languages" "$(grep -c InputSources "$bar/plugins_wings")" "1"
is "battery but no Bluetooth" "$(grep -c Bluetooth "$bar/plugins_wings") $(grep -c Battery "$bar/plugins_wings")" "0 1"
tool cosmic-randr 'exit 1'; new_home; install taskbar
is "no button for one keyboard language" "$(grep -c InputSources "$HOME/.config/cosmic/$panel/plugins_wings")" "0"
is "size for an unknown screen" "$(cat "$HOME/.config/cosmic/$panel/size")" "S"

for part in "animations" "kosmicplayer" "bar" "taskbar" "holyglint bar" "holyglint animations kosmicplayer bar taskbar"; do
	new_home; install $part; remove all
	is "nothing left of $part" "$(left)" ""
done

# The ready-made download needs no build tools.
new_home; mkdir "$HOME/out.d"; "$repo/plus/pack.sh" "$HOME/out.d" >"$HOME/out" 2>&1 || { cat "$HOME/out"; exit 1; }
tar x -C "$work" -f "$HOME/out.d/kosmic.tar.xz"
(cd "$HOME/out.d" && sha256sum --quiet -c kosmic.tar.xz.sha256)
download=$work/kosmic
tool cargo 'echo "cargo was used" >>"$HOME/log"; exit 1'; tool git 'exit 1'
for part in "kosmicplayer" "holyglint animations kosmicplayer bar taskbar"; do
	new_home; (cd / && "$download/install.sh" $part) >"$HOME/out" 2>&1 || { cat "$HOME/out"; exit 1; }
	is "download: $part" "$(tr '\n' ' ' <"$share/kosmic/parts")$(grep -c "cargo was" "$HOME/log")" "$part 0"
done
echo ok
