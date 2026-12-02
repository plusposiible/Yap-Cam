// Links against the softcam import library.
//
// softcam (https://github.com/tshino/softcam) is a DirectShow-based virtual
// webcam with a plain C "Sender API". Building its softcam.sln (Release,
// x64) in Visual Studio produces, via its own post-build step:
//   - dist/lib/x64/softcam.lib  (import library — copy into vendor/lib/)
//   - dist/bin/x64/softcam.dll  (must sit next to this crate's built .exe,
//     or anywhere on PATH, at runtime)
//   - dist/include/softcam/softcam.h (the real header softcam_ffi.rs was
//     hand-verified against)
//
// The project's CI (.github/workflows/build-windows-client.yml) does exactly
// this on a windows-latest runner and copies softcam.lib here automatically.
// This build script only wires up the link search path; it does not fetch or
// build softcam itself.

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
