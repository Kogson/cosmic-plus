#!/bin/sh
# Builds the bar's buttons and puts the two programs into a folder: build-bar.sh FOLDER
set -eu
to=$(realpath "$1")
patch=$(dirname "$(realpath "$0")")/status-hub.patch
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git -c advice.detachedHead=false clone --quiet --depth 1 --branch v1.6.0 https://github.com/marcelogomes90/cosmic-ext-applet-status-hub.git "$work/hub"
[ "$(git -C "$work/hub" rev-parse HEAD)" = 2a0cb426179a7729b407b0f47e7f012ccb14274e ] || {
	echo "Status Hub v1.6.0 is not what it was when the patch was made. Look at it before building it." >&2
	exit 1
}
git -C "$work/hub" apply "$patch"
cd "$(dirname "$patch")" # here cargo takes the Rust version of this repo
CARGO_TARGET_DIR="$work/target" cargo build --release --locked --manifest-path "$work/hub/Cargo.toml" --bin cosmic-ext-applet-status-hub --bin bar-button
install -m755 -t "$to" "$work/target/release/cosmic-ext-applet-status-hub" "$work/target/release/bar-button"
