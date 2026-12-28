#!/bin/sh
# Removes parts of Kosmic, for example: remove.sh animations bar. Or everything: remove.sh all. Settings stay.
set -eu
data=${XDG_DATA_HOME:-$HOME/.local/share}
app=$data/kosmic
desktop=${XDG_CONFIG_HOME:-$HOME/.config}/cosmic/com.system76.CosmicComp/v1
sessions=${SESSIONS:-/usr/share/wayland-sessions}
id=io.github.kogson.Kosmic

has() { # has LIST PART
	case " $1 " in *" $2 "*) ;; *) return 1 ;; esac
}

old=$(cat "$app/parts" 2>/dev/null | tr "\n" " ")
[ -n "$old" ] || {
	echo "Kosmic is not installed." >&2
	exit 1
}
picked=$*
if [ $# = 0 ]; then
	echo "Installed: $old"
	printf 'Which of them should go? Their names, or "all": '
	read -r picked || true
fi
[ "$picked" != all ] || picked=$old
if has "$old" taskbar && has "$picked" bar && ! has "$picked" taskbar; then picked="$picked taskbar"; fi # it needs them
for part in $picked; do
	has "$old" "$part" || {
		echo "\"$part\" is not installed. Installed: $old" >&2
		exit 1
	}
done
[ -n "$picked" ] || {
	echo "Nothing picked, nothing removed."
	exit 0
}
parts=
for part in $old; do
	has "$picked" "$part" || parts="$parts $part"
done

for part in $picked; do # as an app of its own
	rm -f "$data/applications/$id.$part.desktop" "$data/icons/hicolor/scalable/apps/$id.$part.svg"
done
if has "$picked" kosmicplayer; then
	"$HOME/.local/share/kosmicplayer/remove.sh"
	rm -f "$data/applications/$id.Player.desktop"
fi
if has "$picked" taskbar; then
	# The bars from before. What was not set back then goes, so that COSMIC's own setting counts again.
	cosmic=${XDG_CONFIG_HOME:-$HOME/.config}/cosmic
	for name in com.system76.CosmicPanelButton com.system76.CosmicPanel.Panel com.system76.CosmicPanel; do
		mkdir -p "$cosmic/$name/v1"
		for file in "$cosmic/$name/v1"/*; do
			[ -e "$app/old-bar/$name/v1/${file##*/}" ] || rm -f "$file"
		done
		for file in "$app/old-bar/$name/v1"/*; do
			[ -e "$file" ] || continue
			cp "$file" "$cosmic/$name/v1/.new"
			mv "$cosmic/$name/v1/.new" "$cosmic/$name/v1/${file##*/}"
		done
	done
	rm -rf "$app/old-bar"
fi
if has "$picked" bar; then
	hub=$HOME/.local/share/status-hub
	rm -f "$hub/bar-button" "$hub/cosmic-ext-applet-status-hub" "$data/applications/$id.Launcher.desktop" \
		"$data/applications/$id.Player.desktop" \
		"$data/applications/io.github.marcelogomes90.cosmic-ext-applet-status-hub.desktop" \
		"$HOME/.local/share/icons/hicolor/scalable/apps/io.github.marcelogomes90.cosmic-ext-applet-status-hub.svg"
	rmdir "$hub" 2>/dev/null || true
fi
if has "$parts" holyglint || has "$parts" animations; then
	# Both are in the same program, so what goes is switched off in it.
	for part in glint:holyglint animations:animations; do
		file=$desktop/${part%:*}
		if has "$picked" "${part#*:}"; then
			if grep -q 'enabled:' "$file" 2>/dev/null; then
				sed "s/enabled: *[a-z]*/enabled: false/" "$file" >"$file.new"
			else
				mkdir -p "$desktop"
				echo "(enabled: false)" >"$file.new"
			fi
			mv "$file.new" "$file"
		fi
	done
elif [ -d "$app/session" ]; then
	rm -rf "$app/session"
	logins=
	for login in "$sessions/kosmic.desktop" "$sessions/cosmic-plus.desktop"; do # its name up to 0.1.0
		[ ! -e "$login" ] || logins="$logins $login"
	done
	if [ -n "$logins" ]; then
		# The login entry still points here.
		mkdir "$app/session"
		printf '#!/bin/sh\nexec /usr/bin/start-cosmic\n' >"$app/session/start"
		chmod +x "$app/session/start"
		echo "Kosmic on the login screen starts normal COSMIC from now on. To take it off there:"
		echo "  sudo rm$logins"
	fi
fi

if ! has "$parts" holyglint && ! has "$parts" animations && ! has "$parts" kosmicplayer; then # nothing left that has a page
	rm -f "$app/kosmic" "$data/applications/$id.desktop" "$data/icons/hicolor/scalable/apps/$id.svg"
fi
if [ -n "$parts" ]; then
	printf '%s\n' $parts >"$app/parts"
	echo "Removed: $picked. Still here:$parts"
else
	rm -f "$app/parts" "$app/remove.sh"
	rmdir "$app" 2>/dev/null || true
	echo "Kosmic is removed."
fi
