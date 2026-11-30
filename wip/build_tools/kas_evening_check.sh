#!/usr/bin/env bash
# Kas evening check: gather what the first real-hardware evening needs, into ONE file to send back.
# It only reads (nothing installed, nothing changed). Run it as your normal user from a terminal INSIDE the Kas session
# (Ctrl+Alt+T, or xterm) so the X parts can look at the screen:
#     bash kas_evening_check.sh
# It writes ~/kas-report.txt. Read it before you send it.
out="$HOME/kas-report.txt"
: > "$out"
sec(){ printf '\n===== %s =====\n' "$1" >> "$out"; }
run(){ printf '$ %s\n' "$*" >> "$out"; timeout 20 bash -c "$*" >> "$out" 2>&1; printf '(exit %s)\n' "$?" >> "$out"; }

sec "when and what"
run 'date -u; uname -r; . /etc/os-release; echo "$PRETTY_NAME"'
run 'dpkg -l kas-computer kas-session kas-llama-runtime 2>/dev/null | tail -n +6'
run 'kas-computer --version'

sec "the doctor"
run 'bash /usr/lib/graphite/START_OFFICE.sh --doctor'

sec "the screen (X)"
run 'echo "DISPLAY=$DISPLAY"'
run 'xrandr --current | head -5'
run 'cat /etc/X11/xorg.conf.d/*.conf'
run 'grep -E "\(EE\)|\(WW\)|Backtrace|Segmentation|modeset|amdgpu|glamor|Using input driver" ~/.local/share/xorg/Xorg.0.log | tail -40'
run 'lspci -nnk | grep -A3 -iE "vga|display"'

sec "the Windows key"
run 'xmodmap -pm'
run 'xmodmap -pke | grep -iE "super|hyper|meta"'
run 'ls -la ~/.fluxbox; grep -iE "mod4|super|Menu|Start" ~/.fluxbox/keys 2>/dev/null | head -20'
run 'pgrep -a fluxbox; pgrep -af "kas|graphite|workbench" | cut -c1-200'

sec "the meters (the equalizer reads these)"
run 'head -1 /proc/stat; sleep 1; head -1 /proc/stat'
run 'cat /sys/class/drm/card*/device/gpu_busy_percent 2>/dev/null; ls /sys/class/drm/'

sec "her model"
run 'ls -lh ~/Models 2>/dev/null'
run 'dpkg -L kas-llama-runtime | grep -E "llama|server" | head -10'
run 'vulkaninfo --summary 2>/dev/null | head -25 || echo "vulkaninfo not installed (apt-get install vulkan-tools)"'
run 'free -h'

sec "session and error logs (last lines)"
for f in $(find ~/.local/state ~/.config ~/.cache -maxdepth 3 \( -name 'session.log' -o -name 'last-session.json' -o -name '*.log' \) -mmin -2880 2>/dev/null | head -8); do
  run "tail -30 '$f'"
done
run 'tail -40 ~/.xsession-errors'
run 'journalctl --user -b --no-pager -p warning | tail -30'

sec "the line and the command tool, outside the window"
run 'PYTHONFAULTHANDLER=1 QT_QPA_PLATFORM=offscreen timeout 15 kas-do dir 2>&1 | tail -15'

echo "Done: $out ($(wc -l < "$out") lines). Read it, then send it (or photograph the parts that matter)."
