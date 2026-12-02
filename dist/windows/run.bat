@echo off
REM Run this with your phone plugged in via USB and the Yap Cam app open.
pushd %~dp0
yapcam-client.exe %*
popd
pause
