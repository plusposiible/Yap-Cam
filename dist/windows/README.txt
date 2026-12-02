Yap Cam - Windows desktop client
================================

One-time setup
---------------
1. Install "Android platform-tools" (gives you the `adb` command) if you
   don't already have it: https://developer.android.com/tools/releases/platform-tools
   Unzip it anywhere and add that folder to your PATH, or just drop
   adb.exe (and its two .dll files) into this same folder.
2. Double-click install.bat. Click "Yes" on the Windows security (UAC)
   prompt - this registers the virtual webcam driver with Windows.
   You only need to do this once.

Every time you want to use it
------------------------------
1. Plug your phone into this PC with a USB cable.
2. On the phone, allow the "Allow USB debugging" prompt if it appears.
3. Open the Yap Cam app on the phone.
4. Double-click run.bat on this PC.
5. In Zoom/Teams/OBS/etc, pick "DirectShow Softcam" as your camera.

Troubleshooting
----------------
- "scCreateCamera returned null": run.bat is already running elsewhere,
  or install.bat wasn't completed. Close other copies of run.bat and
  re-run install.bat.
- "could not connect - is the Yap Cam app open": open the app on the
  phone before running run.bat.
- "'adb' is not recognized": adb.exe isn't on PATH - see step 1 above.
- "adb forward failed": enable USB debugging in the phone's Developer
  options, and accept the authorization prompt on the phone.
