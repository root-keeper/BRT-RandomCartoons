# Windows 11 validation — 0.2.0 Preview

Tested on 2026-12-27 in an existing Windows 11 Pro x64 QEMU/KVM guest, build 26300.10253, with Microsoft Basic Display Adapter. GUI observations came from the signed-in desktop at 1280 × 800. The test used a filtered medium-integrity account and a separate temporary local user outside Administrators.

## Reproduction

The original standalone, portable and installed executables exited before showing a window. Captured stderr reported that egui_glow required OpenGL 2.0 or later. Switching only the Windows renderer to wgpu Direct3D 12 allowed the existing UI to open. Neither tool was on PATH. Settings → Check tools then reported two startup failures while displaying Done. No manual tool installation preceded this check.

## Results

| Check | Observation |
|---|---|
| First run | A clean profile opened Tools with both components missing. The ADB download stayed disabled until SDK acceptance. |
| Downloads | Direct downloads, digest verification, extraction and version checks succeeded in both user profiles. The manager displayed ADB 1.0.41 / 37.0.4-17106620 and ffprobe 9.1 Essentials. |
| Failure paths | Canceling the portable download left no staged directory. A process-local unreachable proxy produced a localized download error. The checksum unit test rejected changed bytes. |
| Discovery | A portable process found both executables through a temporary PATH containing Cyrillic and spaces. Both file pickers accepted explicit paths. Clearing overrides restored managed versions. |
| Persistence | Restart retained English after switching from Russian, the chosen ADB, library, destination and batch size. Real ffprobe accepted two generated MP4 clips with Cyrillic names. |
| Browser and transfer | The Windows mock listed internal and removable storage. A two-file batch reached a Cyrillic subdirectory on the simulated volume. Both received 55,466-byte files matched the source SHA-256. The mock recorded no console in 13 calls. No extra tool windows were observed during metadata checks. |
| Packaging | Upgrading the original per-user NSIS preview in place preserved settings and installed a byte-identical copy of the new EXE. Uninstall removed the program and uninstall key while preserving settings and history. Reinstall and uninstall also ran under the separate standard account. Portable extraction over an earlier copy launched from a Unicode path. |
| Automated checks | Native Windows tests passed 14/14 and Linux tests passed 24/24. Formatting and release Clippy checks passed for both targets. Cargo audit reported an unmaintained ttf-parser 0.25.1 warning (RUSTSEC-2026-0192). |

The NSIS runs used silent mode. The tests covered a same-version preview upgrade. No physical Android device, real USB driver, wireless pairing, production library, corrupt upstream archive or full disk was used. Linux GUI checks used X11 with software OpenGL. Full distribution installation and Wayland remain separate checks.
