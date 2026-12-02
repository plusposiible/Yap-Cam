Put softcam's import library here after you build it yourself:

- `softcam.lib` (from softcam's `dist/lib/x64/` after building `softcam.sln`
  in Release/x64 with Visual Studio)

At runtime, `softcam.dll` (from `dist/bin/x64/`) needs to be next to
`yapcam-client.exe`, or anywhere else on PATH.

See the top-level README for the full softcam build + registration steps.
