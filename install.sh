#!/bin/sh
# Installs the parts of Kosmic that you pick, and nothing else. Run it again to add parts or to update.
set -eu
cd "$(dirname "$(realpath "$0")")"
data=${XDG_DATA_HOME:-$HOME/.local/share}
app=$data/kosmic
desktop=${XDG_CONFIG_HOME:-$HOME/.config}/cosmic/com.system76.CosmicComp/v1
sessions=${SESSIONS:-/usr/share/wayland-sessions}
id=io.github.kogson
all="holyglint animations kosmicplayer bar taskbar"
# The download for people without Rust has all programs in here.
[ ! -d ready ] || export BUILT="$PWD/ready"

has() { # has LIST PART
	case " $1 " in *" $2 "*) ;; *) return 1 ;; esac
}

was=$data/cosmic-plus # its name up to 0.1.0
old=$(cat "$app/parts" 2>/dev/null || cat "$was/parts" 2>/dev/null || true)
old=$(echo $old)
# HolyGlint may be here already, from its own repo.
[ -n "$old" ] || [ ! -x "$data/holyglint/holyglint" ] || old=holyglint

if [ $# -gt 0 ]; then
	picked=$*
else
	mark() { has "$old" "$1" && printf ' (installed, stays)' || true; }
	cat <<-END
		Kosmic: pick what you want. Nothing else gets installed.

		  1  HolyGlint     a light that glints on the outlines of windows, bar and popups$(mark holyglint)
		  2  Animations    hidden windows fall into a black hole, bar popups slide$(mark animations)
		  3  KosmicPlayer  a media popup for the bar, with live YouTube video$(mark kosmicplayer)
		  4  Bar buttons   a folder for hidden icons with an arrow, narrower buttons for even spacing$(mark bar)
		  5  Taskbar       one floating bar at the bottom instead of COSMIC's two, with 4 in it$(mark taskbar)

		1 and 2 need their own version of COSMIC's display program. It becomes a second choice on the login
		screen, called Kosmic. Your normal COSMIC stays as it is.
		5 saves your bars first, and removing it brings them back.

	END
	printf 'Numbers of the parts, for example 2 3: '
	read -r numbers || true
	picked=
	for number in $numbers; do
		case $number in
		1) picked="$picked holyglint" ;;
		2) picked="$picked animations" ;;
		3) picked="$picked kosmicplayer" ;;
		4) picked="$picked bar" ;;
		5) picked="$picked taskbar" ;;
		*) picked="$picked $number" ;;
		esac
	done
fi
for part in $picked; do
	has "$all" "$part" || {
		echo "There is no part called \"$part\". The parts are: $all" >&2
		exit 1
	}
done
[ -n "$picked" ] || {
	echo "Nothing picked, nothing installed."
	exit 0
}
if has "$picked" taskbar; then picked="$picked bar"; fi # its buttons
parts=
for part in $all; do
	if has "$old $picked" "$part"; then parts="$parts $part"; fi
done

# KosmicPlayer alone has its own settings window, everything else needs the one from here. Once that is there, it stays.
own_window=true
[ ! -e "$app/kosmic" ] || own_window=false
for part in $parts; do
	case $part in holyglint | animations) own_window=false ;; esac
done

if [ "$parts" = " holyglint" ] && [ ! -e "$app/parts" ] && [ ! -e "$was/parts" ]; then
	echo "HolyGlint on its own has its own app and installer: https://github.com/Kogson/holyglint"
	xdg-open https://github.com/Kogson/holyglint >/dev/null 2>&1 || true
	exit 0
fi
[ -n "${BUILT:-}" ] || command -v cargo >/dev/null || {
	echo "This is the source code, which has to be built with Rust from https://rustup.rs" >&2
	echo "There is also a ready-made download, see https://github.com/Kogson/Kosmic" >&2
	exit 1
}
[ -e plus/kosmicplayer/install.sh ] || git submodule update --init plus/kosmicplayer
# If something is missing, say so before anything is changed.
if has "$parts" holyglint || has "$parts" animations; then KOSMIC=1 holyglint/install.sh --check; fi
if has "$parts" kosmicplayer; then plus/kosmicplayer/install.sh --check; fi

# Before anything changes, so that a failed build changes nothing.
$own_window || [ -n "${BUILT:-}" ] || cargo build --release --locked -p kosmic

# In the display program, what was not picked is switched off. What was just picked is switched on.
switch() { # switch SETTING PART
	if has "$old" "$2"; then return; fi
	if has "$parts" "$2"; then on=true; else on=false; fi
	if grep -q 'enabled:' "$desktop/$1" 2>/dev/null; then
		sed "s/enabled: *[a-z]*/enabled: $on/" "$desktop/$1" >"$desktop/$1.new"
	else
		mkdir -p "$desktop"
		echo "(enabled: $on)" >"$desktop/$1.new"
	fi
	mv "$desktop/$1.new" "$desktop/$1"
}
if has "$parts" holyglint || has "$parts" animations; then
	KOSMIC=1 DEST="$app/session" holyglint/install.sh
	sed "s|@DIR@|$app/session|" plus/app/data/kosmic.desktop >"$app/session/kosmic.desktop"
	switch glint holyglint
	switch animations animations
fi

if has "$parts" kosmicplayer; then
	if $own_window; then
		plus/kosmicplayer/install.sh
	else
		KOSMIC=1 plus/kosmicplayer/install.sh
	fi
fi
if has "$parts" bar; then
	plus/install-bar.sh
	# Its button for the player is no use without the player.
	has "$parts" kosmicplayer || rm -f "$data/applications/$id.Kosmic.Player.desktop"
fi
# Only when it is new, so that an update keeps what you changed on it.
if has "$parts" taskbar && ! has "$old" taskbar; then plus/install-taskbar.sh "$app/old-bar"; fi

mkdir -p "$app" "$data/applications"
if ! $own_window; then
	install -m755 "${BUILT:-${CARGO_TARGET_DIR:-target}/release}/kosmic" "$app"
	sed "s|@DIR@|$app|" "plus/app/data/$id.Kosmic.desktop" >"$data/applications/$id.Kosmic.desktop"
	install -Dm644 -t "$data/icons/hicolor/scalable/apps" "plus/app/data/$id.Kosmic.svg"
	# Kosmic takes the place of their own apps. HolyGlint's folder stays while its login entry needs it.
	rm -f "$data/applications/$id.HolyGlint.desktop" "$data/holyglint/holyglint"
	[ -e "$sessions/holyglint.desktop" ] || rm -rf "$data/holyglint"
	if has "$parts" kosmicplayer; then
		rm -f "$data/applications/$id.KosmicPlayer.desktop" "$HOME/.local/share/kosmicplayer/kosmicplayer-settings"
	fi
fi
if [ -e "$was/parts" ]; then
	# The new programs are here, so what is left moves: the buttons in the bars and the dock, the saved bars, and the old
	# login entry, which starts the new version until it is gone.
	[ ! -d "$was/old-bar" ] || mv "$was/old-bar" "$app/"
	cosmic=${XDG_CONFIG_HOME:-$HOME/.config}/cosmic
	for file in "$cosmic"/com.system76.CosmicPanel.*/v1/plugins_* "$cosmic/com.system76.CosmicAppList/v1/favorites" "$app"/old-bar/*/v1/plugins_*; do
		grep -q "$id.CosmicPlus" "$file" 2>/dev/null || continue
		sed "s/$id\.CosmicPlus/$id.Kosmic/g" "$file" >"${file%/*}/.new"
		mv "${file%/*}/.new" "$file"
	done
	rm -f "$data/applications/$id.CosmicPlus.desktop" "$data/applications/$id.CosmicPlus."*.desktop "$data/icons/hicolor/scalable/apps/$id.CosmicPlus.svg"
	if [ -e "$sessions/cosmic-plus.desktop" ] && [ -d "$app/session" ]; then
		rm -rf "$was/session"
		ln -s "$app/session" "$was/session"
	elif [ ! -e "$sessions/cosmic-plus.desktop" ]; then
		rm -rf "$was/session"
	fi
	rm -f "$was/cosmic-plus" "$was/remove.sh" "$was/parts"
	rmdir "$was" 2>/dev/null || true
fi
install -m755 plus/remove.sh "$app"
printf '%s\n' $parts >"$app/parts"

echo
echo "Installed:$parts"
if ! $own_window; then echo "Open Kosmic from the launcher to change the settings."; fi
if has "$parts" holyglint || has "$parts" animations; then
	if [ -e "$sessions/kosmic.desktop" ]; then
		echo "Log out and in again to use the new desktop."
	else
		echo "Add the desktop to the login screen with:"
		echo "  sudo cp $app/session/kosmic.desktop $sessions/"
		echo "Then log out and pick Kosmic."
	fi
	if [ -e "$sessions/cosmic-plus.desktop" ]; then
		echo "Cosmic Plus is called Kosmic now. After you logged in to Kosmic, take the old name off the login screen:"
		echo "  sudo rm $sessions/cosmic-plus.desktop && rm -r $was"
	fi
	if [ -e "$sessions/holyglint.desktop" ]; then
		echo "COSMIC HolyGlint is not needed on the login screen anymore. After you logged in to Kosmic:"
		echo "  sudo rm $sessions/holyglint.desktop && rm -r $data/holyglint"
	fi
fi
if has "$parts" kosmicplayer; then buttons="KosmicPlayer Button"; else buttons=; fi
if has "$parts" bar; then buttons="${buttons:+$buttons, }Status Hub and the ones with \"even spacing\""; fi
[ -z "$buttons" ] || has "$parts" taskbar || echo "Add the bar's buttons in COSMIC's settings, Desktop > Panel > Applets: $buttons"
echo "To remove something: $app/remove.sh"
