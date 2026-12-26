#!/bin/bash
unset COSMIC_BACKEND DISPLAY; cd ~
cosmic-bg 2>/dev/null & cosmic-panel >/dev/null 2>&1 & sleep 1; eval "$APPS"; sleep 4
/usr/bin/python3 "$(dirname "$(realpath "$0")")/mouse.py" "$STEPS" 2>&1 | tail -4; kill $(jobs -p) 2>/dev/null
