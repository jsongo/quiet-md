#!/bin/zsh
# Runs Quiet under `dx serve --hot-patch` (macOS): save a change in src/ and it is patched into the running app in about
# 5 s, the window and what it shows kept (Dioxus's subsecond, src/hotpatch.rs; profile `hot` in Cargo.toml). Shows up
# where the window or the editor renders; changing a struct's fields, a static's value, crates/core or vendor/ needs a
# restart (`r` in dx). The first build takes about two minutes. Needs dx 0.7.10: cargo install dioxus-cli@0.7.10 --locked
# Library: QUIET_MD_HOME if set, else the default one as an installed build finds it, with the cloud state a preview's
# own (QUIET_CLOUD_HOME, a file: never the installed app's keychain items), as scripts/preview.sh does.
# HOT_FEATURES adds features (e.g. devtools for FDL_SCRIPT); other arguments go to `dx serve` (e.g. --interactive false).
set -e
cd "$(dirname "$0")/.."
dx="${DX:-$(command -v dx || print "$HOME/.cargo/bin/dx")}"
[[ -x $dx ]] || { print -u2 "hot.sh: dx not found; cargo install dioxus-cli@0.7.10 --locked"; exit 1; }
[[ "$("$dx" --version)" == *0.7.10* ]] || print -u2 "hot.sh: dx is $("$dx" --version), the app is built against subsecond 0.7.10"
[[ -n ${QUIET_MD_HOME:-} ]] || export QUIET_CLOUD_HOME="${QUIET_CLOUD_HOME:-$HOME/Library/Application Support/quiet-md-preview/cloud}"
exec "$dx" serve --hot-patch --platform macos --bin quiet_md --features "hotpatch${HOT_FEATURES:+ $HOT_FEATURES}" --profile hot --open true "$@"
