#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
compiler=../rattle-arm64/rattle/tools/macos-arm64/compile.py
if [ ! -f "$compiler" ] || ! /usr/bin/python3 "$compiler" --help | grep -q -e '--leaf'; then
    echo 'Requires a sibling rattle-arm64 checkout with --leaf support.' >&2
    exit 1
fi

work=$(mktemp -d rattle/.check.XXXXXXXX)
trap 'rm -rf "$work"' EXIT
/usr/bin/python3 "$compiler" --leaf corner_slack rattle/corner_slack.rt -o "$work/slack.o"
rustc --edition=2021 --crate-type=rlib --crate-name fastbound src/lib.rs --out-dir "$work"
rustc --edition=2021 rattle/check.rs --extern fastbound="$work/libfastbound.rlib" \
    -C link-arg="$work/slack.o" -o "$work/check"
"$work/check"
