mod softcam_ffi;

use anyhow::{Context, Result};
use clap::Parser;
use softcam_ffi::VirtualCamera;
use std::io::Read;
use std::net::TcpStream;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// Yap Cam desktop client — USB only. Pulls the phone's camera feed through
/// an `adb forward` tunnel (so it only ever travels over the USB cable, never
/// WiFi/LAN) and feeds it into a virtual webcam via softcam.
#[derive(Parser, Debug)]
#[command(name = "yapcam-client")]
struct Args {
    /// TCP port the phone's Yap Cam app listens on (must match the app).
    #[arg(long, default_value_t = 8080)]
    port: u16,

    /// Specific adb device serial, if you have more than one device attached
    /// (`adb devices` to list). Omit if you only have one phone plugged in.
    #[arg(long)]
    device: Option<String>,

    /// Output virtual camera width. Should match the phone's selected
    /// quality preset (Low=640x480, Medium=1280x720, High=1920x1080) for best
    /// results; otherwise frames are resized to fit, which costs CPU.
    #[arg(long, default_value_t = 1280)]
    width: u32,

    #[arg(long, default_value_t = 720)]
    height: u32,

    #[arg(long, default_value_t = 30.0)]
    fps: f32,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let running = Arc::new(AtomicBool::new(true));
    {
        let running = running.clone();
        ctrlc::set_handler(move || {
            println!("\nShutting down...");
            running.store(false, Ordering::SeqCst);
        })?;
    }

    setup_adb_forward(args.port, args.device.as_deref())?;

    println!(
        "Starting virtual camera ({}x{} @ {}fps)...",
        args.width, args.height, args.fps
    );
    let cam = VirtualCamera::new(args.width as usize, args.height as usize, args.fps)
        .context("failed to create virtual camera — see the softcam setup steps in the README")?;
    println!("Virtual camera ready. Select \"Softcam\" (or similar) as your webcam in Zoom/Teams.");

    while running.load(Ordering::SeqCst) {
        match stream_once(&args, &cam, &running) {
            Ok(()) => {} // clean shutdown
            Err(e) => {
                eprintln!("Stream dropped: {e:#}. Retrying in 2s...");
                std::thread::sleep(Duration::from_secs(2));
            }
        }
    }

    Ok(())
}

/// Runs `adb forward tcp:<port> tcp:<port>` so the phone's loopback-bound
/// server becomes reachable at 127.0.0.1:<port> on this machine, tunneled
/// entirely over the USB cable. This is what makes the connection
/// "wired-only": there is no WiFi/network path involved at any point.
fn setup_adb_forward(port: u16, device: Option<&str>) -> Result<()> {
    let mut cmd = Command::new("adb");
    if let Some(serial) = device {
        cmd.arg("-s").arg(serial);
    }
    cmd.arg("forward")
        .arg(format!("tcp:{port}"))
        .arg(format!("tcp:{port}"));

    let status = cmd
        .status()
        .context("failed to run `adb` — install Android platform-tools and ensure it's on PATH")?;

    if !status.success() {
        anyhow::bail!(
            "`adb forward` failed (exit code {:?}). Checklist:\n\
             - Phone connected via USB cable\n\
             - USB debugging enabled on the phone (Settings > Developer options)\n\
             - You accepted the \"Allow USB debugging\" prompt on the phone\n\
             - `adb devices` shows your phone as \"device\" (not \"unauthorized\")",
            status.code()
        );
    }
    println!("adb forward tcp:{port} tcp:{port} — OK (USB tunnel established)");
    Ok(())
}

fn stream_once(args: &Args, cam: &VirtualCamera, running: &AtomicBool) -> Result<()> {
    println!("Connecting to 127.0.0.1:{} (via USB tunnel)...", args.port);
    let mut stream = TcpStream::connect(("127.0.0.1", args.port))
        .context("could not connect — is the Yap Cam app open on the phone?")?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    println!("Connected. Streaming...");

    while running.load(Ordering::SeqCst) {
        let jpeg = match read_frame(&mut stream) {
            Ok(bytes) => bytes,
            Err(e) => return Err(e).context("reading frame from phone"),
        };

        let img = image::load_from_memory(&jpeg).context("decoding JPEG frame")?;
        let rgb = img.to_rgb8();

        let resized = if rgb.width() != args.width || rgb.height() != args.height {
            image::imageops::resize(
                &rgb,
                args.width,
                args.height,
                image::imageops::FilterType::Triangle,
            )
        } else {
            rgb
        };

        // softcam/DirectShow expects BGR24, not RGB24 — swap the R and B
        // bytes of each pixel before handing the buffer over.
        let mut bgr = resized.into_raw();
        for px in bgr.chunks_exact_mut(3) {
            px.swap(0, 2);
        }

        cam.send_frame(&bgr)?;
    }
    Ok(())
}

/// Reads one [4-byte big-endian length][JPEG bytes] frame from the stream.
fn read_frame(stream: &mut TcpStream) -> Result<Vec<u8>> {
    let mut header = [0u8; 4];
    stream.read_exact(&mut header).context("reading frame length header")?;
    let len = u32::from_be_bytes(header) as usize;

    // Sanity cap: a single JPEG frame should never realistically exceed 32MB.
    anyhow::ensure!(len > 0 && len < 32 * 1024 * 1024, "implausible frame length {len}");

    let mut buf = vec![0u8; len];
    stream.read_exact(&mut buf).context("reading frame body")?;
    Ok(buf)
}
