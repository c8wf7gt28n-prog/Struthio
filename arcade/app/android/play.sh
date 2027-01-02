#!/usr/bin/env bash
# Plays STRUTHIO on the phone or the emulator that adb finds, and keeps pictures of it to look at:
#
#   app/android/play.sh STRUTHIO.apk pictures
#
# The title comes up, a run is flown, put away and taken up again, and the app is left and opened anew. It fails if the
# app dies on the way, falls silent, or is heard while it is put away.
set -euo pipefail
apk=$1 pictures=$2
app=struthio.arcade
activity=$app/android.app.NativeActivity
mkdir -p "$pictures"

# Waits so many seconds, takes a picture, and sees to it that the app is still the one that was started.
look() {
    sleep "$2"
    adb exec-out screencap -p >"$pictures/$1.png"
    [ "$(adb shell pidof $app)" = "$process" ] && return
    echo "the app died:" && adb logcat -d -b crash && exit 1
}

# A thumb at a point of the screen, in thousandths of its width and of its height.
tap() { adb shell input tap $(($1 * width / 1000)) $(($2 * height / 1000)); }

# Whether a picture is all of one colour: that packs into next to nothing.
is_blank() { [ "$(stat -c %s "$pictures/$1.png")" -lt 100000 ]; }

seen() { if is_blank "$1"; then echo "$1 shows nothing" && blank=yes; fi; }
blank=

# Changes how the phone looks, as a new wallpaper or theme does. It is the camera that an emulator can be given that
# comes and goes.
change_looks() {
    adb shell cmd overlay "$looks" com.android.internal.display.cutout.emulation.tall || true
    if [ "$looks" = disable ]; then looks=enable; else looks=disable; fi
}
looks=disable

# How many streams of sound the app has running. An emulator without a loudspeaker may have none at all.
streams() { adb shell dumpsys audio | grep "u/pid:[0-9]*/$process " | grep -c state:started || true; }

is_in_front() { adb shell dumpsys activity activities | grep -i 'resumedactivity' | grep -q $app; }

# Android tells everybody once how to get out of a full screen, and that lies over the game.
adb shell settings put secure immersive_mode_confirmations confirmed
adb exec-out screencap -p >"$pictures/00-before.png"
adb install -r "$apk"
# A player takes longer to find the icon than Android does to tell its parts of a new app.
sleep 5
adb logcat -c
IFS=x read -r width height < <(adb shell wm size | tail -1 | grep -oE '[0-9]+x[0-9]+')

adb shell am start -W -n $activity
process=$(adb shell pidof $app)
look 01-title 8
seen 01-title
look 02-it-plays-to-itself 22
tap 500 500
look 03-title-again 2

tap 500 830
look 04-a-run-begins 1
for _ in 1 2 3 4 5 6; do tap 250 900 && tap 750 900; done
look 05-flying 0
# Opened once more while it is open, as from the row of a tablet, it plays on, and aloud.
aloud=$(streams)
adb shell am start -W -n $activity
look 05-flying-on 1
[ "$(streams)" = "$aloud" ] || { echo "the app fell silent" && exit 1; }

adb shell input keyevent KEYCODE_HOME
look 06-put-away 2
[ "$(streams)" = 0 ] || { echo "the app is put away and still heard" && exit 1; }
adb shell am start -W -n $activity
look 07-the-run-waits 2
adb shell input keyevent KEYCODE_BACK
look 08-and-goes-on 1

# Android may throw the activity away and make another, while the app lives on.
adb shell am start -W -f 0x10008000 -n $activity
look 09-made-anew 8

adb shell input keyevent KEYCODE_BACK
look 10-left 2
if is_in_front; then echo "the way back does not lead out of the title" && exit 1; fi
adb shell am start -W -n $activity
look 11-opened-again 2
is_in_front

change_looks
look 12-other-looks 4
seen 12-other-looks
change_looks
look 13-the-old-looks 4
seen 13-the-old-looks
# An activity that does not say it can bear such a change is closed and made anew, and a flight is over.
if adb logcat -d -b events | grep "wm_relaunch.*$app"; then echo "other looks close the game" && exit 1; fi

# The looks may change while the app is only just opening, too.
for moment in 0.5 1 2 3; do
    adb shell am force-stop $app
    adb shell am start -n $activity
    sleep $moment
    change_looks
    sleep 1
    process=$(adb shell pidof $app)
    look "14-other-looks-after-$moment" 4
    if is_blank "14-other-looks-after-$moment"; then
        seen "14-other-looks-after-$moment"
        look "14-other-looks-after-$moment-and-later" 10
        seen "14-other-looks-after-$moment-and-later"
    fi
done

# Before anybody can have an app from Google, its machines touch it at random for some minutes. So does this.
adb shell monkey -p $app -s 1 --throttle 20 --pct-syskeys 0 --pct-appswitch 5 6000
look 15-touched-at-random 2

# Where the app was packed with extras, the player gets each of them whole, and the licences. The keys are those of
# tests/screens.rs.
press() { for key in "$@"; do adb shell input keyevent "$key" && sleep 0.5; done; }
if [ -d extras ]; then
    adb shell pm clear $app
    adb shell am start -W -n $activity
    sleep 8
    process=$(adb shell pidof $app)
    press DPAD_DOWN DPAD_RIGHT ENTER DPAD_UP DPAD_UP ENTER
    look 20-the-licences-are-saved 4
    press BACK && sleep 2
    press DPAD_UP ENTER
    look 21-the-extras 1
    press ENTER
    look 22-the-book-is-saved 4
    press BACK && sleep 2
    press DPAD_DOWN ENTER
    look 23-the-stencil-is-saved 4
    press BACK
    # The files belong to the app, so only root may read them back.
    for _ in {1..20}; do
        [ "$(timeout 10 adb shell id -u 2>/dev/null)" = 0 ] && break
        timeout 20 adb root || true
        sleep 3
    done
    there=/data/media/0/Download/STRUTHIO
    adb shell ls -l $there
    for extra in licences.txt extras/*; do
        sum=$(sha256sum "$extra" | cut -d ' ' -f 1)
        adb shell "sha256sum $there/*" | grep "$sum" || { echo "the player did not get $extra whole" && exit 1; }
    done
fi

adb logcat -d -s RustStdoutStderr:V DEBUG:V AndroidRuntime:E | tee "$pictures/words.txt"
[ -z "$blank" ]
