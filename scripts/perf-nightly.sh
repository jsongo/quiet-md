#!/bin/bash
# The nightly performance gate (docs/performance/gate.md): the macOS executable of the latest nightly CI
# run on main, measured on the UI machine with tools/perf/suite.py, compared with
# tools/perf/baseline.json, and the result posted on that commit as the `perf/nightly` status (red
# when something got worse beyond its tolerance).
#   scripts/perf-nightly.sh [--force] [--run <CI run id>] [--no-status]
# PERF_HOLD_LOCK: see below. Runs from a checkout of main (it updates it to the commit measured, for the suite and baseline of
# that commit); results go to PERF_NIGHTLY_DIR (default ~/Library/Caches/quiet-perf-nightly/<date>-<sha>).
# A commit already measured is skipped unless --force. Needs gh (signed in) and scripts/remote-ui.sh's
# UI machine. Exit status: 0 passed or skipped, 1 the gate failed, 2 something else went wrong.
set -u
# One block: bash reads it whole before running it, so the checkout below can't change it midway.
{
repo="$(cd "$(dirname "$0")/.." && pwd)"; cd "$repo" || exit 2
say() { printf 'perf-nightly: %s\n' "$*" >&2; }
force=0; run=""; status=1
while [ $# -gt 0 ]; do case "$1" in
  --force) force=1; shift ;; --run) run="$2"; shift 2 ;; --no-status) status=0; shift ;;
  *) say "unknown option $1"; exit 2 ;; esac; done
slug="$(gh repo view --json nameWithOwner -q .nameWithOwner)" || { say "gh cannot see the repository"; exit 2; }
if [ -z "$run" ]; then
  # The newest nightly whose macOS job uploaded a build (the run as a whole may be red elsewhere).
  for id in $(gh run list --workflow ci.yml --event schedule --branch main -L 6 --json databaseId,status -q '.[] | select(.status=="completed") | .databaseId'); do
    gh api "repos/$slug/actions/runs/$id/artifacts" -q '.artifacts[].name' 2>/dev/null | grep -Eqx 'macos-(perf-binary|validation-packages)' && { run=$id; break; }
  done
fi
[ -n "$run" ] || { say "no nightly run with a macOS build"; exit 2; }
sha="$(gh run view "$run" --json headSha -q .headSha)"; short="${sha:0:8}"
state="$HOME/Library/Caches/quiet-perf-nightly"; mkdir -p "$state"
if [ $force = 0 ] && grep -qx "$sha" "$state/measured" 2>/dev/null; then say "$short already measured"; exit 0; fi
out="${PERF_NIGHTLY_DIR:-$state/$(date +%Y%m%d)-$short}"; rm -rf "$out"; mkdir -p "$out"
post() { [ $status = 1 ] && gh api "repos/$slug/statuses/$sha" -f state="$1" -f context=perf/nightly -f description="$2" >/dev/null; }
git fetch -q origin "$sha" && git checkout -q --detach "$sha" || { say "cannot check out $short"; exit 2; }
say "measuring $short (CI run $run) into $out"
# Nightlies supply a plain dist binary. Explicit release runs and older nightlies
# still supply signed app bundles inside the validation archive.
artifacts=$(gh api "repos/$slug/actions/runs/$run/artifacts" -q '.artifacts[].name') || exit 2
if grep -qx macos-perf-binary <<< "$artifacts"; then
  gh run download "$run" -n macos-perf-binary -D "$out/pkg" || exit 2
  app="$out/x/Quiet.app"
  mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" || exit 2
  install -m 755 "$out/pkg/quiet_md" "$app/Contents/MacOS/quiet_md" || exit 2
  ln -s quiet_md "$app/Contents/MacOS/quiet" || exit 2
  python3 - "$app/Contents/Info.plist" <<'PYTHON' || exit 2
import plistlib, sys
with open(sys.argv[1], "wb") as f:
    plistlib.dump(dict(CFBundleIdentifier="com.s1dashu.quietmd.perf-nightly", CFBundleName="Quiet perf nightly",
                      CFBundleExecutable="quiet_md", CFBundlePackageType="APPL", NSHighResolutionCapable=True), f)
PYTHON
else
  gh run download "$run" -n macos-validation-packages -D "$out/pkg" || { say "download failed"; exit 2; }
  zip="$(ls "$out"/pkg/*/quiet-md-*-macos-arm64-unsigned.zip "$out"/pkg/quiet-md-*-macos-arm64-unsigned.zip 2>/dev/null | head -1)"
  [ -n "$zip" ] || { say "no arm64 package in the artifact"; exit 2; }
  mkdir -p "$out/x" && ditto -x -k "$zip" "$out/x" || exit 2
  app="$(ls -d "$out"/x/*.app | head -1)"
fi
apps="$repo/target/perf/apps"; rm -rf "$apps"; mkdir -p "$apps"
tools/perf/launch/mkbundle.sh "$app" "$apps/nightly.app" nightly >/dev/null || exit 2
post pending "measuring on the UI machine"
# PERF_HOLD_LOCK=<file>: held (lockf) while measuring, for whatever else uses the UI machine to stay off it.
hold=(); [ -n "${PERF_HOLD_LOCK:-}" ] && hold=(lockf -k "$PERF_HOLD_LOCK")
${hold[@]+"${hold[@]}"} env REMOTE_UI_LIMIT=5400 REMOTE_UI_OUT="$out/remote" FDL_BIN="$apps/nightly.app/Contents/MacOS/quiet_md" scripts/remote-ui.sh exec \
  --put tools/perf --put shared-mock/library --put shared-mock/guides/assets/sample-photo.jpg --put target/perf/apps -- \
  sh -c 'cd $REPO && python3 tools/perf/suite.py run --set nightly --fixtures $HOME/qbuild/perf-fixtures --out out --app nightly=$REPO/target/perf/apps/nightly.app' \
  > "$out/run.log" 2>&1
rc=$?
if [ ! -s "$out/remote/runs.jsonl" ]; then say "the run measured nothing (exit $rc), see $out/run.log"; post error "the run measured nothing"; exit 2; fi
python3 tools/perf/suite.py gate "$out/remote" --build nightly > "$out/gate.txt" 2>&1; gate=$?
cat "$out/gate.txt"
echo "$sha" >> "$state/measured"
worse="$(python3 -c 'import json,sys; g=json.load(open(sys.argv[1])); print(len(g["worse"]) + len(g["missing"]))' "$out/remote/gate.json" 2>/dev/null || echo '?')"
if [ $gate = 0 ]; then post success "within the baseline"; else post failure "$worse metrics worse than the baseline: see docs/performance/gate.md"; fi
# PERF_NIGHTLY_ON_RED=<command>: run with the commit and the gate's report when it fails (the maintainer's
# task list takes it as a first-priority task: a slip below the baseline is fixed, or accepted by the maintainer).
[ $gate = 0 ] || [ -z "${PERF_NIGHTLY_ON_RED:-}" ] || "$PERF_NIGHTLY_ON_RED" "$sha" "$out/gate.txt" || say "PERF_NIGHTLY_ON_RED failed"
[ $gate = 0 ] && exit 0 || exit 1
}
