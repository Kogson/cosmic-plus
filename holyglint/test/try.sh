#!/bin/bash
# Runs HolyGlint's COSMIC in a window. Own settings copy, runtime folder and message bus, so the real session is untouched.
# Usage: try.sh [command to run inside]
B=$(dirname "$(dirname "$(realpath "$0")")"); T=$(mktemp -d /tmp/cosmic-shine-XXXXXX); chmod 700 "$T"; 
cleanup() {  # everything started in here carries TEST_DIR in its environment
    for p in /proc/[0-9]*; do
        [ "${p#/proc/}" != $$ ] && tr '\0' '\n' < "$p/environ" 2>/dev/null | grep -qx "TEST_DIR=$T" && kill -9 "${p#/proc/}"
    done 2>/dev/null
    rm -rf "$T"
}
trap cleanup EXIT; trap 'exit 1' TERM INT
mkdir -p "$T"/{run,state,cache}; chmod 700 "$T/run"; cp -r ~/.config/cosmic "$T/config-cosmic"; mkdir "$T/config"; mv "$T/config-cosmic" "$T/config/cosmic"
sed -i "/CosmicAppletPower/d" "$T/config/cosmic/com.system76.CosmicPanel.Panel/v1/plugins_wings"  # it would shut down the real PC
for d in gtk-3.0 gtk-4.0 fontconfig; do [ -d ~/.config/$d ] && cp -rL ~/.config/$d "$T/config/"; done
[ -S "$XDG_RUNTIME_DIR/pulse/native" ] && export PULSE_SERVER="unix:$XDG_RUNTIME_DIR/pulse/native"
export WAYLAND_DISPLAY="$XDG_RUNTIME_DIR/${WAYLAND_DISPLAY:-wayland-1}" PATH="$B/test/stub:$PATH"
export XDG_RUNTIME_DIR="$T/run" XDG_CONFIG_HOME="$T/config" XDG_STATE_HOME="$T/state" XDG_CACHE_HOME="$T/cache"
export COSMIC_BACKEND=${BACKEND:-x11} COSMIC_DISABLE_XWAYLAND=1 NO_AT_BRIDGE=1 GIO_USE_VFS=local TEST_DIR="$T"
[ "$COSMIC_BACKEND" = winit ] && unset DISPLAY
unset COSMIC_SESSION_SOCK WAYLAND_SOCKET NOTIFY_SOCKET
dbus-run-session -- "${COMP:-$HOME/.local/share/holyglint/cosmic-comp}" "${@:-$B/test/inside.sh}" &
wait $!
