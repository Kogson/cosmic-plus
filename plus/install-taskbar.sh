#!/bin/sh
# Replaces COSMIC's bars with the one from the folder taskbar: install-taskbar.sh FOLDER saves the old ones in there first.
set -eu
old=$1
cd "$(dirname "$(realpath "$0")")/taskbar"
cosmic=${XDG_CONFIG_HOME:-$HOME/.config}/cosmic
hardware=${HARDWARE:-/sys/class}

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp -r . "$work/new"
bar=$work/new/com.system76.CosmicPanel.Panel/v1
ls "$hardware"/power_supply/BAT* >/dev/null 2>&1 || sed -i /CosmicAppletBattery/d "$bar/plugins_wings"
[ -n "$(ls "$hardware/bluetooth" 2>/dev/null)" ] || sed -i /CosmicAppletBluetooth/d "$bar/plugins_wings"
# With a single keyboard language its button shows nothing, but leaves a gap.
grep -q 'layout: *"[^"]*,' "$cosmic/com.system76.CosmicComp/v1/xkb_config" 2>/dev/null || sed -i /CosmicAppletInputSources/d "$bar/plugins_wings"
# It is made for screens at least 1900 wide. If one is narrower, or nobody knows, it gets smaller.
width=$(cosmic-randr list --kdl 2>/dev/null | awk '
	/enabled=/ { on = /enabled=#true/ }
	/scale/ { scale = $2 }
	/transform/ { turned = /90|270/ }
	/current=#true/ && on { width = (turned ? $3 : $2) / scale; if (!least || width < least) least = width }
	END { print int(least) }')
if [ "${width:-0}" -lt 1900 ]; then
	echo S >"$bar/size"
	echo "Some((None, Some(Custom(48))))" >"$bar/size_wings"
fi

if [ ! -d "$old" ]; then
	for name in *; do
		mkdir -p "$work/old/$name"
		[ ! -d "$cosmic/$name/v1" ] || cp -r "$cosmic/$name/v1" "$work/old/$name"
	done
	mkdir -p "$(dirname "$old")"
	cp -r "$work/old" "$old"
fi
# Which bars there are comes last, when the new one is complete.
for name in com.system76.CosmicPanelButton com.system76.CosmicPanel.Panel com.system76.CosmicPanel; do
	mkdir -p "$cosmic/$name/v1"
	for file in "$work/new/$name/v1"/*; do
		cp "$file" "$cosmic/$name/v1/.new"
		mv "$cosmic/$name/v1/.new" "$cosmic/$name/v1/${file##*/}"
	done
done
