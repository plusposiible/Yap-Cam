#!/usr/bin/env sh
# Builds the debug APK and installs it straight onto whatever phone is
# plugged in over USB — the closest thing Android has to a one-click
# installer. Requires: phone connected, USB debugging enabled and
# authorized, and `adb` + a JDK on PATH.
#
# First run needs the gradle-wrapper.jar to exist (see README — run
# `gradle wrapper --gradle-version 8.7` once, or just open this project in
# Android Studio, which sets it up for you automatically).

set -e
cd "$(dirname "$0")"

if [ ! -f gradle/wrapper/gradle-wrapper.jar ]; then
    echo "gradle/wrapper/gradle-wrapper.jar is missing."
    echo "Run 'gradle wrapper --gradle-version 8.7' once (needs your own Gradle"
    echo "install + internet), or just open this project in Android Studio —"
    echo "it generates the wrapper automatically on first sync."
    exit 1
fi

./gradlew installDebug
echo "Installed. Open 'Yap Cam' on the phone."
