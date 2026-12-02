@echo off
cd /d "%~dp0"

if not exist gradle\wrapper\gradle-wrapper.jar (
    echo gradle\wrapper\gradle-wrapper.jar is missing.
    echo Run "gradle wrapper --gradle-version 8.7" once ^(needs your own Gradle
    echo install + internet^), or just open this project in Android Studio --
    echo it generates the wrapper automatically on first sync.
    exit /b 1
)

call gradlew.bat installDebug
echo Installed. Open "Yap Cam" on the phone.
