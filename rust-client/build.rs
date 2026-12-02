// Links against the softcam import library.
//
// softcam (https://github.com/jrunyen/softcam) is a standalone virtual-webcam
// DLL with a plain C "Sender API". After building it yourself (see the main
// README), copy:
//   - its import library (softcam.lib, from dist/lib/x64) into vendor/lib/
//   - softcam.dll (from dist/bin/x64) next to this crate's built .exe, or
//     anywhere on PATH, at runtime
//
// This build script only wires up the link search path; it does not fetch or
// build softcam itself (that needs Visual Studio and is done on your machine,
// not in here).

fn main() {
    let vendor_lib_dir = std::env::var("SOFTCAM_LIB_DIR").unwrap_or_else(|_| "vendor/lib".into());
    println!("cargo:rustc-link-search=native={vendor_lib_dir}");
    // Assumes the import library is named softcam.lib (i.e. link name
    // "softcam"), matching the softcam.dll name. If your build produces a
    // differently-named .lib, rename it or override via SOFTCAM_LIB_DIR and
    // a symlink/copy named softcam.lib.
    println!("cargo:rustc-link-lib=dylib=softcam");
    println!("cargo:rerun-if-env-changed=SOFTCAM_LIB_DIR");
}
