//! FFI bindings to softcam's Sender API (https://github.com/jrunyen/softcam).
//!
//! HONESTY NOTE: I could only confirm these signatures from the project's
//! README usage sketch, not its actual header file:
//!
//! ```c
//! scCamera cam = scCreateCamera(320, 240, 60);
//! uint8_t image[320 * 240 * 3];
//! scSendFrame(cam, image);
//! ```
//!
//! That tells us the function names, that the pixel buffer is 3
//! bytes/pixel (consistent with RGB24), and roughly the argument order. It
//! does NOT confirm: exact return types, the calling convention (assumed
//! __cdecl/"C" here, the MSVC default for a plain exported function), error
//! handling, or whether a destroy/close function exists.
//!
//! Before relying on this: build softcam yourself, open the generated
//! `dist/include/softcam.h`, and either (a) hand-correct the declarations
//! below to match exactly, or (b) delete this file's declarations and
//! generate real ones with `bindgen dist/include/softcam.h` instead. Do not
//! ship this unverified.

use std::os::raw::c_void;

/// Opaque handle to a created virtual camera instance.
pub type ScCamera = *mut c_void;

#[allow(non_snake_case)]
extern "C" {
    /// Creates a virtual webcam instance at the given resolution and frame
    /// rate. Returns a handle to pass to `scSendFrame`.
    pub fn scCreateCamera(width: i32, height: i32, fps: i32) -> ScCamera;

    /// Sends one RGB24 frame (width * height * 3 bytes, row-major, no
    /// padding) to the camera created by `scCreateCamera`.
    pub fn scSendFrame(camera: ScCamera, image: *const u8) -> i32;
}

/// Safe-ish wrapper. Holds the frame buffer size it was created with so
/// `send` can assert the caller isn't handing it a mismatched buffer.
pub struct VirtualCamera {
    handle: ScCamera,
    width: usize,
    height: usize,
}

impl VirtualCamera {
    /// # Safety contract (as far as can be verified from the README alone)
    /// `width`/`height` must match what the DirectShow consumer (Zoom,
    /// Teams, etc.) will request. softcam is not confirmed to support
    /// dynamic resolution changes after creation — recreate the camera
    /// (and restart the sending app) if you need a different size.
    pub fn new(width: usize, height: usize, fps: i32) -> anyhow::Result<Self> {
        let handle = unsafe { scCreateCamera(width as i32, height as i32, fps) };
        if handle.is_null() {
            anyhow::bail!(
                "scCreateCamera returned null — is softcam registered? Run RegisterSoftcam.bat"
            );
        }
        Ok(Self { handle, width, height })
    }

    /// `rgb` must be exactly width * height * 3 bytes (RGB24, row-major).
    pub fn send_frame(&self, rgb: &[u8]) -> anyhow::Result<()> {
        let expected = self.width * self.height * 3;
        if rgb.len() != expected {
            anyhow::bail!(
                "frame buffer size {} does not match expected {} (width*height*3)",
                rgb.len(),
                expected
            );
        }
        let result = unsafe { scSendFrame(self.handle, rgb.as_ptr()) };
        if result < 0 {
            anyhow::bail!("scSendFrame returned error code {result}");
        }
        Ok(())
    }
}

// No destroy/close call is made on drop: the README's own example (sender.exe)
// runs until the process is killed, with no visible cleanup step. If the real
// header exposes an scDestroyCamera (or similar), add it here and call it
// from a Drop impl — right now that's unverified, so it's left out rather
// than guessed at.
unsafe impl Send for VirtualCamera {}
