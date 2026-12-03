# Yap Cam

**Use your Android phone as a Windows webcam, over a USB cable.**

[![Android build](https://github.com/plusposiible/Yap-Cam/actions/workflows/build-apk.yml/badge.svg)](https://github.com/plusposiible/Yap-Cam/actions/workflows/build-apk.yml)
[![Windows build](https://github.com/plusposiible/Yap-Cam/actions/workflows/build-windows-client.yml/badge.svg)](https://github.com/plusposiible/Yap-Cam/actions/workflows/build-windows-client.yml)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./docs/pipeline-dark.svg">
  <img src="./docs/pipeline-light.svg" alt="Video goes from the Android phone, through USB, to the Rust app on Windows, then to a virtual webcam." width="100%">
</picture>

## Get started

You need a Windows PC, a phone with Android 8 or newer, a USB cable, and [Android platform-tools](https://developer.android.com/tools/releases/platform-tools). Platform-tools gives you `adb`, which carries the video over USB.

### Set up once

1. **Phone:** download and install [yapcam-debug.apk](https://github.com/plusposiible/Yap-Cam/raw/main/dist/yapcam-debug.apk). This is a test build.
2. **Phone:** turn on USB debugging in Developer options.
3. **PC:** choose **Code → Download ZIP** on this page, unzip it, and open `dist/windows`.
4. **PC:** add `adb` to your PATH, or copy `adb.exe` and its two `.dll` files into `dist/windows`.
5. **PC:** run `install.bat` and allow the Windows prompt. This adds the virtual webcam.

### Each time you use it

1. Plug in the phone and allow USB debugging if asked.
2. Open Yap Cam on the phone.
3. Run `run.bat` on the PC.
4. In Zoom, Teams or OBS, choose **DirectShow Softcam** as your camera.

## How it works

1. The phone turns each camera frame into a JPEG image.
2. `adb forward` carries the images to the PC.
3. The Rust app decodes each image and resizes it if needed.
4. [softcam](https://github.com/tshino/softcam) shows the result to other apps as a webcam.

The phone app listens only on `127.0.0.1`, so other devices on your WiFi can't connect to it. Use a cable: if you set up wireless debugging, `adb` can use WiFi instead.

## Options

The phone has a flash switch and a quality picker. Low, Medium and High change how much each image is compressed.

Set the PC's output size or pick a phone from `dist/windows`:

```
run.bat --width 1920 --height 1080
run.bat --device YOUR_PHONE_SERIAL
```

The default is 1280×720 at 30 frames per second.

## Current limits

- Video only, with no sound.
- Back camera only.
- One PC connection at a time.
- The quality picker doesn't change the camera's resolution yet.
- Both apps build automatically. There are no automatic tests of the full phone-to-PC setup yet.

## Fix a problem

| What you see | What to try |
| :-- | :-- |
| `adb` is not recognized | Do PC step 4 in the setup above. |
| `adb forward` failed | Turn on USB debugging and accept the phone's prompt. |
| Could not connect | Open Yap Cam on the phone before `run.bat`. |
| `scCreateCamera returned null` | Close other copies of `run.bat`, then run `install.bat` again. |

## Build it yourself

- **Android:** open `android-app` in Android Studio and press Run.
- **Windows:** follow the steps in [build-windows-client.yml](.github/workflows/build-windows-client.yml), which builds softcam and then the Rust app.
