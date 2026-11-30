#!/usr/bin/env bash
# Kas bombardment: mass readings from real hardware, into one folder (~/kas-bombard) and one zip to send back.
# Runs as your normal user. It changes nothing on the system; the test suites run on a COPY of Kas, in a temporary
# home, with no screen (offscreen). Run it from a terminal inside the Kas session (Ctrl+Alt+T), on mains power:
#     bash kas_bombard.sh              everything that can run (the model parts are skipped if there is no model)
#     bash kas_bombard.sh --get-model  first download the fast model (about 2.7 GB) into ~/Models, then everything
# Stop it at any time with Ctrl+C; whatever finished is already in the folder.
set -u
OUT="$HOME/kas-bombard"; mkdir -p "$OUT"; cd "$OUT" || exit 1
MODEL="$HOME/Models/Qwen3.5-4B-Q4_K_M.gguf"
URL="https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/main/Qwen3.5-4B-Q4_K_M.gguf"
LIB=/usr/lib/graphite
say(){ printf '\n[%s] %s\n' "$(date +%H:%M:%S)" "$*" | tee -a progress.txt; }

# 0. the model, if asked
if [[ "${1:-}" == --get-model ]]; then
  say "0. downloading the fast model (resumes if interrupted)"
  mkdir -p "$HOME/Models" && wget -c -O "$MODEL" "$URL" 2>&1 | tail -3 | tee -a progress.txt
fi

# 1. readings every 5 seconds, in the background, for the whole run
say "1. hardware readings start (readings.csv)"
( echo "time,cpu_busy_jiffies,cpu_total_jiffies,mem_avail_kb,gpu_busy_pct,temp_mC,battery_pct,ac_online"
  while :; do
    read -r _ u n s i w q sq st _ < /proc/stat
    busy=$((u+n+s+q+sq+st)); tot=$((busy+i+w))
    mem=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
    gpu=$(cat /sys/class/drm/card*/device/gpu_busy_percent 2>/dev/null | head -1)
    tmp=$(cat /sys/class/thermal/thermal_zone*/temp 2>/dev/null | sort -n | tail -1)
    bat=$(cat /sys/class/power_supply/BAT*/capacity 2>/dev/null | head -1)
    ac=$(cat /sys/class/power_supply/A*/online 2>/dev/null | head -1)
    echo "$(date +%s),$busy,$tot,$mem,$gpu,$tmp,$bat,$ac"; sleep 5
  done ) > readings.csv 2>/dev/null &
READER=$!
trap 'kill $READER 2>/dev/null' EXIT

# 2. the machine, once
say "2. the machine (machine.txt)"
{ uname -a; . /etc/os-release; echo "$PRETTY_NAME"; lscpu | head -20; free -h; lspci -nnk | grep -A3 -iE 'vga|display|network|audio'
  xrandr --current 2>&1 | head -5; cat /etc/X11/xorg.conf.d/*.conf 2>&1
  vulkaninfo --summary 2>&1 | head -30; dpkg -l kas-computer kas-session kas-llama-runtime 2>&1 | tail -n +6
} > machine.txt 2>&1

# 3. the keys: what X really receives
if [[ -n "${DISPLAY:-}" ]] && command -v xev >/dev/null; then
  say "3. KEYS: a small window opens. Press, one at a time: Windows key, Alt+Tab, Ctrl+Alt+T, F1, brightness up, volume up. Then close the window."
  xev -event keyboard 2>&1 | grep -E 'KeyPress|keysym' > keys.txt
else
  say "3. keys skipped (run inside the Kas session; xev comes with: apt-get install x11-utils)"
fi
{ xmodmap -pm; xmodmap -pke | grep -iE 'super|meta|hyper'; cat ~/.fluxbox/keys; } > keymap.txt 2>&1

# 4. her test suites, on a copy, offscreen, two at a time at most, each with its own empty home
say "4. her test suites (tests/): about 100 files, 30-60 minutes"
mkdir -p tests; COPY=$(mktemp -d); cp -r "$LIB/." "$COPY/"
run_one(){ t=$1; name=$(basename "$t" .py); h=$(mktemp -d)
  ( cd "$COPY" && HOME="$h" QT_QPA_PLATFORM=offscreen timeout 600 nice -n 10 python3 -B -m unittest "tests_integrated.$name" ) > "tests/$name.txt" 2>&1
  echo "$name $?" >> tests/results.txt; rm -rf "$h"; }
export -f run_one; export COPY
ls "$COPY"/tests_integrated/test_*.py | xargs -P 2 -I{} bash -c 'run_one {}'
rm -rf "$COPY"
pass=$(awk '$2==0' tests/results.txt | wc -l); fail=$(awk '$2!=0' tests/results.txt | wc -l)
say "   tests: $pass passed, $fail failed (tests/results.txt)"

# 5. the line and the command tool, outside the window
say "5. the line (line.txt)"
for w in dir 'what is 15% of 80' 'find big files' 'ipconfig'; do
  echo "== $w"; QT_QPA_PLATFORM=offscreen timeout 30 kas-do "$w" 2>&1 | tail -12
done > line.txt 2>&1

# 6. her model, if there is one
if [[ -f "$MODEL" ]]; then
  say "6. the model check with the fast model (model_check/): 20-40 minutes"
  ( cd "$LIB" && timeout 3600 python3 -B -m workbench.model_check --model "$MODEL" --out "$OUT/model_check" ) > model_check.txt 2>&1
  tail -5 model_check.txt | tee -a progress.txt
else
  say "6. model skipped: no $MODEL (run again with --get-model)"
fi

# 7. the logs
say "7. logs (logs/)"
mkdir -p logs
grep -E '\(EE\)|\(WW\)|Backtrace|Segmentation' ~/.local/share/xorg/Xorg.*.log > logs/xorg.txt 2>&1
journalctl --user -b --no-pager -p warning > logs/journal.txt 2>&1
find ~/.local/state ~/.config -maxdepth 3 -name '*.log' -mmin -1440 -exec sh -c 'echo "== $1"; tail -60 "$1"' _ {} \; > logs/kas.txt 2>&1

kill $READER 2>/dev/null
cd "$HOME" && python3 -m zipfile -c kas-bombard.zip kas-bombard
say "DONE. Send ~/kas-bombard.zip (it holds only test output, readings and logs; read it first if you like)."
