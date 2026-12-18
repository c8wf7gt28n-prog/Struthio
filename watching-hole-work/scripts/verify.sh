#!/bin/bash
# Full verification of a Watching Hole tree: native tests, HTML build, parity,
# and every browser test (run N at a time). Writes logs and summary.txt to LOGDIR.
# Usage: verify.sh <project-dir> <log-dir> [parallel=3]
P="$1"; L="$2"; N="${3:-3}"; mkdir -p "$L"; rm -f "$L"/*.log "$L/summary.txt"
cd "$P" || exit 2
export ZIG=/tmp/claude-0/s/708282960787/scratchpad/tools/zig-linux-x86_64-0.13.0/zig
step(){ local name=$1; shift; local s=$(date +%s); "$@" > "$L/$name.log" 2>&1; local rc=$?; echo "$name exit=$rc secs=$(( $(date +%s)-s ))" >> "$L/summary.txt"; return $rc; }
step native make -j4 test || { echo "STOP native failed" >> "$L/summary.txt"; exit 1; }
step html make html || { echo "STOP html failed" >> "$L/summary.txt"; exit 1; }
echo "html sha256 $(sha256sum The-Watching-Hole.html | cut -c1-64) bytes $(stat -c %s The-Watching-Hole.html)" >> "$L/summary.txt"
step parity make parity
# world_frames.js runs the native build/watch, which neither `make test` nor `make html` builds.
step watch make build/watch || { echo "STOP native watch failed" >> "$L/summary.txt"; exit 1; }
make -n browser-test 2>/dev/null | grep -o 'tests/[a-z_]*\.js' > "$L/browser-list.txt"
export L
xargs -P "$N" -I{} bash -c 't={}; n=$(basename $t .js); s=$(date +%s); timeout 1500 node "$t" > "$L/$n.log" 2>&1; rc=$?; echo "$n exit=$rc secs=$(( $(date +%s)-s ))" >> "$L/summary.txt"' < "$L/browser-list.txt"
pass=$(grep -c "exit=0" "$L/summary.txt"); total=$(grep -c "exit=" "$L/summary.txt")
echo "DONE $pass/$total passed" >> "$L/summary.txt"
