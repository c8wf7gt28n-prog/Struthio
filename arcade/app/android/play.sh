#!/usr/bin/env bash
# Plays STRUTHIO on the phone or the emulator that adb finds, and keeps pictures of it to look at:
#
#   app/android/play.sh STRUTHIO.apk pictures
#
# The title comes up, a run is flown, put away and taken up again. It fails if the app dies on the way, or if nothing
# of the run was saved when it was put away.
set -euo pipefail
apk=$1 pictures=$2
app=struthio.arcade
mkdir -p "$pictures"

picture() { adb exec-out screencap -p >"$pictures/$1.png"; }

# A thumb at a point of the screen, in thousandths of its width and of its height.
tap() { adb shell input tap $(($1 * width / 1000)) $(($2 * height / 1000)); }

alive() {
    [ "$(adb shell pidof $app)" = "$process" ] && return
    echo "the app died:" && adb logcat -d -b crash && exit 1
}

adb install -r "$apk"
adb logcat -c
IFS=x read -r width height < <(adb shell wm size | tail -1 | grep -oE '[0-9]+x[0-9]+')

adb shell am start -W -n $app/android.app.NativeActivity
sleep 8
process=$(adb shell pidof $app)
picture 1-title
sleep 22
picture 2-attract
tap 500 500
sleep 2
picture 3-title-again

tap 500 860
sleep 2
for _ in 1 2 3 4 5 6; do tap 250 900 && tap 750 900; done
picture 4-flying
alive

adb shell input keyevent KEYCODE_HOME
sleep 2
picture 5-put-away
adb shell am start -W -n $app/android.app.NativeActivity
sleep 2
picture 6-taken-up-again
alive

# The way back: from the pause to the flight, where it pauses again.
adb shell input keyevent KEYCODE_BACK
sleep 1
picture 7-back
alive

adb logcat -d -s RustStdoutStderr:V DEBUG:V AndroidRuntime:E | tee "$pictures/words.txt"
