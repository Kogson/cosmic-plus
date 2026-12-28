#!/bin/sh
# Builds everything and makes the download for people without Rust: pack.sh FOLDER puts kosmic.tar.xz there.
set -eu
to=$(realpath "$1")
cd "$(dirname "$(dirname "$(realpath "$0")")")"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
pack=$work/kosmic
mkdir -p "$pack/ready"

# Programs remember the folders they were built in. Nobody has to know the ones of this PC.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=/build"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}/download"
cargo build --release --locked -p cosmic-comp
cargo build --release --locked -p kosmic
cargo build --release --locked --manifest-path plus/kosmicplayer/settings/Cargo.toml
for program in cosmic-comp kosmic kosmicplayer-settings; do
	install -m755 "$CARGO_TARGET_DIR/release/$program" "$pack/ready"
done
TMPDIR=$work RUSTFLAGS="$RUSTFLAGS --remap-path-prefix=$work=/build" plus/build-bar.sh "$pack/ready"
if grep -laF "$HOME" "$pack"/ready/*; then
	echo "These programs still contain the path of your home folder." >&2
	exit 1
fi

tar c LICENSE install.sh holyglint/install.sh holyglint/based-on holyglint/session \
	plus/install-bar.sh plus/install-taskbar.sh plus/taskbar plus/remove.sh plus/*.desktop plus/*.svg plus/app/data \
	plus/kosmicplayer/LICENSE plus/kosmicplayer/README.md plus/kosmicplayer/extension plus/kosmicplayer/*.sh plus/kosmicplayer/*.py plus/kosmicplayer/*.js plus/kosmicplayer/*.desktop \
	plus/kosmicplayer/*.svg plus/kosmicplayer/*.service plus/kosmicplayer/kosmicplayer plus/kosmicplayer/kosmicplayer-clock |
	tar x -C "$pack"
cat >"$pack/SOURCE" <<-END
	Kosmic: https://github.com/Kogson/Kosmic at commit $(git rev-parse HEAD)
	KosmicPlayer: https://github.com/Kogson/KosmicPlayer at commit $(git -C plus/kosmicplayer rev-parse HEAD)
	Status Hub: https://github.com/marcelogomes90/cosmic-ext-applet-status-hub v1.6.0 with plus/status-hub.patch
END
tar cJf "$to/kosmic.tar.xz" -C "$work" kosmic
(cd "$to" && sha256sum kosmic.tar.xz >kosmic.tar.xz.sha256 && ls -l kosmic.tar.xz)
