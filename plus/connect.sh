#!/bin/sh
# Takes the newest version of every app into Kosmic: from GitHub, or with connect.sh FOLDER from the projects in it, as
# far as they are committed. Each app gets its own commit, but only if check.sh is fine with it. Otherwise Kosmic keeps
# the version it has, and the other apps go on.
set -eu
from=${1:+$(realpath "$1")}
cd "$(dirname "$(dirname "$(realpath "$0")")")"
[ -z "$(git status --porcelain)" ] || {
	echo "There are changes in Kosmic that are not committed. Commit them first." >&2
	exit 1
}
failed=0

keeps() { # keeps WHY
	echo "$title: $1. Kosmic keeps the version it has." >&2
	failed=1
}
fetch() { # fetch REPO: the newest version of the app is in $new then
	if [ -z "$from" ]; then
		git -C "$1" fetch -q "$url" main || return 1
	else
		git -C "$1" fetch -q "$from/$app" HEAD || return 1
		[ -z "$(git -C "$from/$app" status --porcelain)" ] || echo "$title: what is not committed there stays out."
	fi
	new=$(git -C "$1" rev-parse FETCH_HEAD)
	short=$(echo "$new" | cut -c1-7)
}
included() { git -C "$1" merge-base --is-ancestor "$2" "$3"; } # included REPO OLDER NEWER

take_submodule() {
	url=$(git config -f .gitmodules "submodule.plus/$app.url")
	[ -e "plus/$app/.git" ] || git submodule --quiet update --init "plus/$app"
	fetch "plus/$app" || { keeps "can't be fetched"; return; }
	old=$(git rev-parse "HEAD:plus/$app")
	if included "plus/$app" "$new" "$old"; then echo "$title: nothing new"; return; fi
	included "plus/$app" "$old" "$new" || { keeps "$short does not contain the version that Kosmic has"; return; }
	git -C "plus/$app" checkout -q "$new"
	if plus/check.sh "$app"; then
		git add Cargo.lock "plus/$app"
		git commit -qm "$title at $short"
		echo "$title: now at $short"
	else
		git -C "plus/$app" checkout -q "$old"
		git checkout -q -- Cargo.lock
		keeps "the tests fail with $short"
	fi
}

# HolyGlint is the display program with the light, and Kosmic is built on top of that.
take_holyglint() {
	url=https://github.com/Kogson/holyglint.git
	fetch . || { keeps "can't be fetched"; return; }
	if included . "$new" HEAD; then echo "$title: nothing new"; return; fi
	git merge -q --no-ff --no-commit "$new" >/dev/null 2>&1 || true
	git checkout -q HEAD -- .github/README.md # Kosmic has its own front page
	stuck=$(git diff --name-only --diff-filter=U)
	own=$(git diff --cached --name-only "$new" -- holyglint)
	if [ -n "$stuck" ]; then
		why="$short does not fit together with Kosmic's changes in" files=$stuck
	elif [ -n "$own" ]; then
		why="these were changed in Kosmic and belong into HolyGlint:" files=$own
	elif plus/check.sh "$app"; then
		git add Cargo.lock
		git commit -qm "$title at $short" # with a message of its own, because git's would name the folder
		echo "$title: now at $short"
		return
	else
		git checkout -q -- Cargo.lock
		why="the tests fail with $short" files=
	fi
	git merge --abort
	keeps "$why$(printf ' %s' $files)"
}

app=holyglint title=HolyGlint
take_holyglint
app=kosmicplayer title=KosmicPlayer
take_submodule
exit $failed
