#!/usr/bin/env bash
# The bench on the phone `adb` sees (roadmap, phase 6: "400 units on a mid-range Android phone, 30
# fps"): sets `debug.sovereignty.bench`, starts the installed app, waits for its report in logcat,
# prints it, and clears the property so the next start is the game. Install first:
# `tools/android-apk.sh` and `adb install -r target/release/apk/sovereignty.apk`.
#
# The phone's screen must be on and unlocked for the minute it runs: a phone in someone's hand is
# theirs — ask before running it on a phone that is not on your desk.
#
#   tools/android-bench.sh [units]     # 400 by default
set -euo pipefail
units="${1:-400}"
package=com.bdrtr.sovereignty
adb shell setprop debug.sovereignty.bench "$units"
trap 'adb shell setprop debug.sovereignty.bench 0' EXIT
adb logcat -c
adb shell am start -W -n "$package/android.app.NativeActivity" >/dev/null
# 10 s of warm-up and 50 s measured, after the match is built.
for _ in $(seq 1 120); do
    if adb logcat -d -s sovereignty | grep -q "frames in"; then
        break
    fi
    sleep 1
done
adb logcat -d -s sovereignty | grep -E "frames in|could not|ERROR|panicked" || echo "no report in two minutes"
adb shell am force-stop "$package"
