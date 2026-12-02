@echo off
REM Yap Cam desktop client - one-time setup.
REM Registers the softcam virtual webcam driver with Windows.
REM softcam_installer.exe requests its own Administrator elevation
REM (UAC prompt) - that is expected, click Yes.
pushd %~dp0
echo Registering the Yap Cam virtual webcam driver...
softcam_installer.exe register "%~dp0softcam.dll"
if %ERRORLEVEL% == 0 (
  echo.
  echo Done. The virtual webcam is now registered as "DirectShow Softcam".
  echo You can now run run.bat whenever you plug in your phone.
) else (
  echo.
  echo Registration was canceled or failed. Re-run install.bat as Administrator.
)
popd
pause
