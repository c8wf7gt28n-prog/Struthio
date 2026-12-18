#!/bin/bash
# Usage: run_browser_suite.sh <project-dir> <log-dir>
# Runs make parity, then every browser-test target from the Makefile, one by one, timing each.
P="$1"; L="$2"; mkdir -p "$L"; cd "$P" || exit 2
export ZIG=/tmp/claude-0/s/708282960787/scratchpad/tools/zig-linux-x86_64-0.13.0/zig
s=$(date +%s); make parity > "$L/parity.log" 2>&1; echo "parity exit=$? secs=$(( $(date +%s)-s ))" >> "$L/summary.txt"
for t in $(make -n browser-test 2>/dev/null | grep -o 'tests/[a-z_]*\.js'); do
  s=$(date +%s); n=$(basename $t .js)
  timeout 1500 node "$t" > "$L/$n.log" 2>&1; rc=$?
  echo "$n exit=$rc secs=$(( $(date +%s)-s ))" >> "$L/summary.txt"
done
echo DONE >> "$L/summary.txt"
