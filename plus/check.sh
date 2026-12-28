#!/bin/sh
# Tests Kosmic together with the version of an app that is in it right now: check.sh holyglint or kosmicplayer
set -eu
cd "$(dirname "$(dirname "$(realpath "$0")")")"
# Never a build folder that is shared with another copy of this repo or with HolyGlint: cargo can't tell their files apart
# and would test the wrong ones.
export CARGO_TARGET_DIR="$PWD/target"
case $1 in
holyglint)
	cargo test -p holyglint -p cosmic-comp-config
	cargo test -p cosmic-comp # not together, because they would switch on features in each other
	;;
kosmicplayer) cargo test --manifest-path plus/kosmicplayer/settings/Cargo.toml ;;
esac
cargo test -p kosmic
plus/test-install.sh
