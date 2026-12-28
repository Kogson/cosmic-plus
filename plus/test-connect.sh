#!/bin/bash
# Runs connect.sh in a small pretend Kosmic with pretend apps. An app is broken if its file "state" says so.
set -eu
here=$(dirname "$(realpath "$0")")
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
export GIT_CONFIG_GLOBAL=$work/gitconfig GIT_CONFIG_NOSYSTEM=1
git config --global user.name Test; git config --global user.email test@example.com
git config --global init.defaultBranch main; git config --global protocol.file.allow always
is() { [ "$2" = "$3" ] || { echo "$1: got \"$2\", wanted \"$3\""; exit 1; }; }
save() { git -C "$1" add -A; git -C "$1" commit -qm "$2"; } # save REPO MESSAGE
change() { echo "$3" >"$work/apps/$1/$2"; save "$work/apps/$1" "$2 is $3"; } # change APP FILE TEXT

new() { # the apps, and a Kosmic that has the first version of each
	rm -rf "$work/apps" "$work/kosmic"; mkdir -p "$work/apps"
	for app in holyglint kosmicplayer; do
		git init -q "$work/apps/$app"; mkdir -p "$work/apps/$app"/{holyglint,.github}
		echo good >"$work/apps/$app/state"; echo 1 >"$work/apps/$app/holyglint/menu"; echo "$app" >"$work/apps/$app/.github/README.md"; save "$work/apps/$app" first
	done
	git clone -q "$work/apps/holyglint" "$work/kosmic"; mkdir "$work/kosmic/plus"
	git -C "$work/kosmic" submodule --quiet add "$work/apps/kosmicplayer" plus/kosmicplayer
	echo Kosmic >"$work/kosmic/.github/README.md"; echo lock >"$work/kosmic/Cargo.lock"
	cp "$here/connect.sh" "$work/kosmic/plus"
	printf '#!/bin/sh\necho "$1" >>"%s/checked"\necho changed >>Cargo.lock\ncase "$1" in holyglint) file=state;; *) file=plus/$1/state;; esac\ngrep -q good "$file"\n' "$work" >"$work/kosmic/plus/check.sh"
	chmod +x "$work/kosmic/plus/"*.sh; save "$work/kosmic" "Kosmic"; : >"$work/checked"
}
connect() { "$work/kosmic/plus/connect.sh" "$work/apps" >"$work/out" 2>&1 && code=0 || code=$?; }
has() { cat "$work/kosmic/$1"; }
clean() { git -C "$work/kosmic" status --porcelain; }
commits() { git -C "$work/kosmic" log --first-parent --format=%s | head -n "$1" | sort | cut -d' ' -f1 | tr '\n' ' '; }

new; before=$(git -C "$work/kosmic" rev-parse HEAD); connect
is "nothing new changes nothing" "$code$(git -C "$work/kosmic" rev-parse HEAD)$(cat "$work/checked")" "0$before"

change holyglint holyglint/menu 2; change kosmicplayer song new; connect
is "all new versions are taken over" "$code$(has holyglint/menu)$(has plus/kosmicplayer/song)" "02new"
is "with a commit for each" "$(commits 3)" "HolyGlint Kosmic KosmicPlayer "
is "nothing is left lying around" "$(clean)" ""
is "each one was tested" "$(sort "$work/checked" | tr '\n' ' ')" "holyglint kosmicplayer "
is "the submodule points to the new version" "$(git -C "$work/kosmic" submodule status | grep -c '^ ')" "1"
is "no folder of this PC in the history" "$(git -C "$work/kosmic" log --format=%B | grep -c "$work" || true)" "0"

change kosmicplayer state broken; change holyglint holyglint/menu 3; connect
is "a broken app is left out" "$(git -C "$work/kosmic/plus/kosmicplayer" show HEAD:state)$(has plus/kosmicplayer/state)" "goodgood"
is "the other goes on" "$(has holyglint/menu)" "3"
is "and it says so" "$code$(grep -c 'KosmicPlayer.*keeps' "$work/out")$(clean)" "11"
change kosmicplayer state "good again"; connect
is "repaired, it comes in" "$code$(has plus/kosmicplayer/state)" "0good again"
change holyglint state broken; change holyglint holyglint/menu 4; change kosmicplayer song newer; connect
is "the same for HolyGlint" "$code$(has state)$(has holyglint/menu)$(has plus/kosmicplayer/song)$(clean)" "1good3newer"
change holyglint state good; connect
is "and it comes back too" "$code$(has holyglint/menu)" "04"

change holyglint .github/README.md "HolyGlint's new page"; connect
is "Kosmic keeps its own front page" "$code$(has .github/README.md)" "0Kosmic"
git -C "$work/apps/kosmicplayer" reset -q --hard HEAD~1; connect
is "never back to an older version" "$code$(has plus/kosmicplayer/song)" "0newer"
change kosmicplayer song other; connect
is "nor to one that went another way" "$code$(has plus/kosmicplayer/song)$(clean)" "1newer"

new; echo mine >"$work/kosmic/holyglint/extra"; save "$work/kosmic" "Changed in the wrong place"; change holyglint holyglint/menu 2; connect
is "a menu that was changed in Kosmic is found" "$code$(has holyglint/menu)$(grep -c 'holyglint/extra' "$work/out")$(clean)" "111"
new; echo 5 >"$work/kosmic/holyglint/menu"; save "$work/kosmic" "Changed in the wrong place"; change holyglint holyglint/menu 2; change kosmicplayer song new; connect
is "also when both changed the same" "$code$(has holyglint/menu)$(has plus/kosmicplayer/song)$(clean)" "15new"
new; change kosmicplayer song new; echo mine >"$work/kosmic/mine"; connect
is "unfinished work is not touched" "$code$(has mine)$(git -C "$work/kosmic" log --oneline | wc -l)" "1mine2"
new; echo unfinished >"$work/apps/kosmicplayer/song"; connect
is "only what is committed counts, and it says so" "$code$(grep -c 'KosmicPlayer.*not committed' "$work/out")$(ls "$work/kosmic/plus/kosmicplayer" | grep -c song || true)" "010"
rm -r "$work/apps/holyglint"; change kosmicplayer song new; connect
is "an app that is not there does not stop the other" "$code$(has plus/kosmicplayer/song)" "1new"

# With a build folder that another copy uses too, cargo would test the files of that one.
mkdir -p "$work/bin" "$work/own/plus"; cp "${CHECK:-$here/check.sh}" "$work/own/plus/check.sh"
printf '#!/bin/sh\necho "${CARGO_TARGET_DIR:-}"\n' >"$work/bin/cargo"; printf '#!/bin/sh\n' >"$work/own/plus/test-install.sh"
chmod +x "$work/bin/cargo" "$work/own/plus/"*.sh
is "every copy of Kosmic builds in its own folder" "$(CARGO_TARGET_DIR=/shared PATH="$work/bin:$PATH" "$work/own/plus/check.sh" kosmicplayer | sort -u)" "$work/own/target"
echo ok
