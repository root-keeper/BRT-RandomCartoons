BRT™ RandomCartoons selects a random batch of videos from your library and sends it to Android. This first preview replaces the Python console tools with a native Rust desktop app for Windows and Linux.

## What's included

- Scan nested folders, inspect metadata with ffprobe and import the previous configuration and history.
- Switch between English and Russian without restarting.
- Select an authorized device over USB, classic ADB over TCP/IP or Wireless Debugging with separate pairing and connection ports.
- Browse Android storage, including accessible removable volumes, and create a destination folder.
- Track bytes sent to ADB separately from confirmed file sizes. Cancel active work and scroll through recent activity.

## Fixes and data protection

The previous console could hide the active transfer in long queues. The new interface keeps progress separate from the log. Random selection consumes the remaining pool before advancing the cycle and prevents duplicate selections across that boundary.

Each batch is staged in its own folder. The app checks space, verifies sizes and optionally compares SHA-256 digests before publication. History is committed after publication. Optional cleanup checks recorded hashes and removes only unchanged files from the previous batch. Both batches must fit at once. Keep cleanup off during initial testing.

## Downloads and requirements

- **Linux x86-64** — standalone executable or amd64 DEB. Requires glibc 2.35 or later, a desktop session and OpenGL. Make the standalone executable runnable with chmod +x.
- **Windows x86-64** — standalone EXE, portable ZIP or per-user NSIS installer. Extract the entire portable ZIP into a writable directory. The binaries are unsigned.
- **All platforms** — verify downloads against SHA256SUMS. Keep the licenses ZIP with standalone binaries. The packaged editions already include notices.

Install [ADB](https://developer.android.com/tools/releases/platform-tools) separately for transfers. Add [ffprobe](https://ffmpeg.org/download.html) to PATH for optional metadata checks. Neither tool is bundled.

## Validation and limitations

The Linux GUI ran under X11 with software OpenGL. All 21 Linux tests passed, including simulated Android transfers, disconnects, cleanup and rename recovery. Windows binaries were cross-compiled. Earlier preview builds were exercised in Wine. The final installer was checked by extracting and comparing its payload.

Native Windows, complete Ubuntu 22.04 and Debian 12 environments, Wayland and physical Android devices remain unverified. Device permissions and shell utilities vary. Interrupted uploads may leave hidden partial files. Recovery handles a pending final rename and requires sha256sum. Transfers cannot resume from a byte offset. Metadata checks do not guarantee full playback.

Project code is licensed under MIT.
