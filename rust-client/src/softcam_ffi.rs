//! FFI bindings to softcam's Sender API (https://github.com/tshino/softcam,
//! built as part of this project's own Windows CI job — see
//! `.github/workflows/build-windows-client.yml`).
//!
//! Verified directly against the project's real header,
//! `src/softcam/softcam.h`, as of the commit this was written against:
//!
//! ```c
//! extern "C" {
//!     using scCamera = void*;
//!     scCamera SOFTCAM_API scCreateCamera(int width, int height, float framerate = 60.0f);
//!     void     SOFTCAM_API scDeleteCamera(scCamera camera);
//!     void     SOFTCAM_API scSendFrame(scCamera camera, const void* image_bits);
//!     bool     SOFTCAM_API scWaitForConnection(scCamera camera, float timeout = 0.0f);
//!     bool     SOFTCAM_API scIsConnected(scCamera camera);
//! }
//! ```
//! where `SOFTCAM_API` is `__cdecl` — Rust's default `extern "C"` on
//! Windows x86_64 matches this.
//!
//! Confirmed from the project's own `examples/sender/sender.cpp`: the pixel
//! buffer is **BGR24** (not RGB24) — "Note that the color component order
//! is BGR, not RGB. This is due to the convention of DirectShow." — packed
//! tightly as `width * height * 3` bytes with no row padding. `scSendFrame`
//! and `scCreateCamera` return/take no error code beyond a null camera
//! handle; there is no integer status return.

use std::os::raw::c_void;

/// Opaque handle to a created virtual camera instance.
pub type ScCamera = *mut c_void;

#[allow(non_snake_case)]
extern "C" {
    /// Creates a virtual webcam instance at the given resolution and frame
    /// rate (frames/sec; 0 means "send immediately, no pacing"). Returns a
    /// null handle on failure (e.g. another instance already exists, or
    /// softcam isn't registered on this machine).
    pub fn scCreateCamera(width: i32, height: i32, framerate: f32) -> ScCamera;

    /// Deletes a virtual camera instance created by `scCreateCamera`.
    pub fn scDeleteCamera(camera: ScCamera);

    /// Sends one BGR24 frame (width * height * 3 bytes, row-major, no
    /// padding) to the camera created by `scCreateCamera`.
    pub fn scSendFrame(camera: ScCamera, image_bits: *const c_void);

    /// Blocks until a DirectShow consumer (Zoom, Teams, OBS, ...) connects
    /// to the camera, or `timeout` seconds elapse (0 = wait forever).
    /// Returns true if something is connected.
    #[allow(dead_code)]
    pub fn scWaitForConnection(camera: ScCamera, timeout: f32) -> bool;

    /// Reports whether a DirectShow consumer is currently connected.
    #[allow(dead_code)]
    pub fn scIsConnected(camera: ScCamera) -> bool;
}

/// Safe-ish wrapper. Holds the frame buffer size it was created with so
/// `send_frame` can assert the caller isn't handing it a mismatched buffer,
/// and deletes the camera instance on drop.
pub struct VirtualCamera {
    handle: ScCamera,
    width: usize,
    height: usize,
}

impl VirtualCamera {
    /// `width`/`height` must each be a positive multiple of 4 (softcam's own
    /// requirement). This dimension is fixed for the life of the camera —
    /// softcam does not support resizing an existing instance, so frames of
    /// a different size must be rescaled by the caller before `send_frame`.
    pub fn new(width: usize, height: usize, fps: f32) -> anyhow::Result<Self> {
        if width == 0 || height == 0 || width % 4 != 0 || height % 4 != 0 {
            anyhow::bail!(
                "width and height must be positive multiples of 4 (got {width}x{height})"
            );
        }
        let handle = unsafe { scCreateCamera(width as i32, height as i32, fps) };
        if handle.is_null() {
            anyhow::bail!(
                "scCreateCamera returned null — is softcam registered? Run RegisterSoftcam.bat \
                 (as administrator) once, or another instance of this camera may already be running."
            );
        }
        Ok(Self { handle, width, height })
    }

    /// `bgr` must be exactly width * height * 3 bytes, BGR24, row-major, no
    /// padding (see module docs — DirectShow's convention, not a typo).
    pub fn send_frame(&self, bgr: &[u8]) -> anyhow::Result<()> {
        let expected = self.width * self.height * 3;
        if bgr.len() != expected {
            anyhow::bail!(
                "frame buffer size {} does not match expected {} (width*height*3)",
                bgr.len(),
                expected
            );
        }
        unsafe { scSendFrame(self.handle, bgr.as_ptr() as *const c_void) };
        Ok(())
    }

    #[allow(dead_code)]
    pub fn width(&self) -> usize {
        self.width
    }

    #[allow(dead_code)]
    pub fn height(&self) -> usize {
        self.height
    }
}

impl Drop for VirtualCamera {
    fn drop(&mut self) {
        unsafe { scDeleteCamera(self.handle) };
    }
}

unsafe impl Send for VirtualCamera {}
