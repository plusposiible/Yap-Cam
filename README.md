# Yap Cam

Turns an Android phone into a Windows webcam over a **wired USB connection
only** — no WiFi/LAN path exists anywhere in this design.

- `android-app/` — Kotlin/CameraX app (the phone side). Material UI with
  flash on/off and a Low/Medium/High quality picker.
- `rust-client/` — Rust desktop client (the Windows side). Pulls the stream
  through an `adb` USB tunnel and feeds a virtual webcam.

## How it works

```
Phone camera --JPEG frames--> TCP server on 127.0.0.1:8080 (phone)
                                        |
                                 USB cable, via `adb forward`
                                        |
                              127.0.0.1:8080 (PC) --Rust client--> softcam virtual webcam --> Zoom/Teams
```

**Why "wired only" means `adb forward`, not a custom USB driver.** There are
two ways to make a phone-PC link use only the USB cable:

1. **ADB port forwarding** (what's built here): the phone's TCP server binds
   to `127.0.0.1` — unreachable over WiFi by construction. `adb forward`
   tunnels a PC-side TCP port to that phone-side port *through the USB
   cable*. No WiFi/network socket is ever opened on either side for the
   video stream itself.
2. **Android Open Accessory (AOA)**: a true driverless USB protocol with no
   ADB involved. This is a much larger build (custom USB framing on both
   ends, Android `UsbManager`/`UsbAccessory` APIs, no existing libraries to
   lean on) and I can't verify USB-hardware-level code without a phone and PC
   in front of me. I went with option 1 so you have something that actually
   works today; say the word if you want to upgrade to AOA later.

Trade-off of option 1: you need USB debugging enabled on the phone and `adb`
installed on the PC. The data still never touches WiFi — it's just that the
tunnel is adb's, not a driver we wrote.

## Why Rust needed a dependency decision

Writing video into something Zoom/Teams can see as a webcam requires a
**virtual camera driver** at the OS level — there's no way around installing
*something* (a driver is a driver, in any language). Two options:

- Lean on **OBS Studio's** virtual camera (what the first prototype did) —
  solid, but it means the user installs all of OBS for just this.
- Lean on **softcam** ([jrunyen/softcam](https://github.com/jrunyen/softcam))
  — a small standalone virtual-webcam DLL with a plain C "Sender API" built
  for exactly this use case. This is what `rust-client` binds to via FFI.

**Flagging this clearly:** I could only confirm softcam's function signatures
from its README's usage sketch, not its actual header file (see the comment
block at the top of `rust-client/src/softcam_ffi.rs`). The Rust code compiles
cleanly (verified — `cargo check` and `cargo clippy` both pass with zero
warnings in this sandbox), but the exact FFI contract is unverified until you
build softcam yourself and check its real header. If signatures are
slightly off, you'll get a link error or a crash, not silent corruption of
your system — but budget time for that verification step.

## Setup

### 1. Phone: install the app

Android doesn't have a separate installer program — an APK *is* the
installer. Two ways to get one onto the phone, in order of how much setup
they need:

**Option A — Android Studio (easiest, handles everything itself):**
1. Open `android-app/` in Android Studio. On first sync it notices the
   project has no `gradle-wrapper.jar` yet and regenerates one itself —
   no manual step needed.
2. Connect the phone via USB, enable Developer Options → USB debugging,
   accept the "Allow USB debugging" prompt when it appears.
3. Press Run (▶). Grant the camera permission when asked.

**Option B — command line, no Android Studio:**
1. One-time: run `gradle wrapper --gradle-version 8.7` inside `android-app/`
   using any Gradle you already have installed (this needs normal internet
   access to fetch the Gradle distribution — it's blocked specifically in
   the sandbox I built this in, which is why I couldn't do this step for
   you, but it's a completely standard command on your own machine).
2. Then either:
   - `./install-to-phone.sh` (or `install-to-phone.bat` on Windows) —
     builds the debug APK and installs it straight onto the connected
     phone in one command. This is the closest thing to a one-click
     installer Android has.
   - or `./gradlew assembleDebug` to just produce
     `app/build/outputs/apk/debug/app-debug.apk`, which you can copy to the
     phone and tap to install (enable "install from unknown sources" when
     prompted), or install with `adb install app-debug.apk`.

Either way, you end up with the Yap Cam UI: a flash toggle, a Low/Medium/High
quality picker, and a status dot that turns green once the desktop client
connects. Leave the app open and the phone plugged in.

**What I couldn't do from here:** build you a ready-made `.apk` directly.
Compiling it requires the Android SDK, which downloads from
`dl.google.com` — a host this sandbox's network policy blocks me from
reaching (I checked; it's not a guess). `gradlew`, `install-to-phone.sh`,
and `install-to-phone.bat` above are written and ready to go; I just
can't run the one step that needs that specific host. On your own
machine, with normal internet access, this is routine.

### 2. PC: build softcam (one-time)

1. Install Visual Studio 2022 with "Desktop development with C++".
2. Clone and build [jrunyen/softcam](https://github.com/jrunyen/softcam):
   open `softcam.sln`, build `Release`/`x64`. You'll get:
   - `dist/bin/x64/softcam.dll`
   - `dist/lib/x64/softcam.lib` (or similarly named import library)
   - a header in `dist/include/`
3. Register it (as admin): run `RegisterSoftcam.bat` from the examples.
4. **Verify the FFI contract**: open the generated header and compare it to
   `rust-client/src/softcam_ffi.rs`. Fix any mismatches (return types,
   calling convention, a possible destroy function) before trusting it.

### 3. PC: build the Rust client

1. Install [Rust](https://rustup.rs/) and Android
   [platform-tools](https://developer.android.com/tools/releases/platform-tools)
   (for `adb`) — make sure `adb` is on PATH (`adb version` should work).
2. Copy `softcam.lib` into `rust-client/vendor/lib/`.
3. Copy `softcam.dll` next to where the built `.exe` will end up (or
   anywhere on PATH).
4. Build and run:
   ```
   cd rust-client
   cargo build --release
   .\target\release\yapcam-client.exe --width 1280 --height 720
   ```
   (match `--width`/`--height` to whatever quality preset you picked on the
   phone: Low=640x480, Medium=1280x720, High=1920x1080 — mismatches still
   work, they just cost an extra resize step per frame.)
5. Open Zoom/Teams/a browser camera test page and pick the softcam virtual
   device as your webcam.

## What's verified vs. what isn't

I built and ran everything I could in this sandbox, and I'm flagging what I
couldn't:

- ✅ Rust client: `cargo check` and `cargo clippy --no-deps` both pass clean.
  `cargo build` fails only at the final link step for `-lsoftcam`, which is
  expected and correct — that library is Windows-only and doesn't exist in
  this Linux sandbox (or anywhere) until you build softcam yourself.
- ⚠️ softcam FFI signatures — inferred from a README usage sketch, not the
  real header. See above.
- ⚠️ Android app — I have no device/emulator here, so the Kotlin hasn't been
  compiled. CameraX torch control (`cameraControl.enableTorch`) and the
  loopback-only `ServerSocket` binding are standard, well-documented APIs,
  but I haven't built the APK to confirm.
- ⚠️ `adb forward` + loopback-only server combination — this is the standard
  way adb exposes a device-local port to the host, but I haven't tested the
  full phone-to-PC round trip (no physical devices here).

## Known limitations

- One client at a time (matches one virtual camera anyway).
- No audio (video-only, same as before).
- Flash and quality are controlled from the phone's UI, not the desktop
  client — the camera hardware lives on the phone.
- `softcam.lib`/`.dll` aren't committed to this repo (binary, Windows-only,
  and you need to build them with your own Visual Studio anyway).

## Natural next steps

- If the softcam FFI needs correcting, regenerate it properly with
  `bindgen` against the real header instead of hand-editing further guesses.
- If you want to drop the `adb`/USB-debugging requirement entirely, move to
  Android Open Accessory (true driverless USB) — bigger build, flagged above.
- A tiny Rust GUI (e.g. `egui`) instead of the current CLI, once the CLI path
  is confirmed working end-to-end.
