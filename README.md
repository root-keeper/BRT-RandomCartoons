# BRT™ RandomCartoons

Choose a folder, draw a fresh batch of videos and send it to an Android device. The native desktop app keeps a local cycle history and can inspect video metadata. No account, player integration or background service is required. ADB manages its own local server.

**0.2.0 Preview.** Linux x86-64 was exercised under X11 with software OpenGL. The cross-compiled Windows x64 portable app opened and the installer ran in Wine. Windows execution and physical Android transfers still need validation. Start with disposable media and leave cleanup off.

## A transfer in progress

![The current file and verified batch progress](docs/screenshots/release-transfer.png)

![Browsing folders on removable storage](docs/screenshots/release-browser.png)

These screenshots show the Linux application with generated media and a simulated ADB device. For example, if eight unused videos remain and you request twenty, the app takes those eight first and draws twelve different videos for the next cycle.

## Install

Keep the accompanying licenses ZIP with either standalone executable. The installer, portable ZIP and DEB already include the notices. The Linux binary targets the glibc baseline of Ubuntu 22.04 and Debian 12. Neither full distribution has been tested.


* **Linux** — Install the local package with `sudo apt install ./BRT-RandomCartoons-v0.2.0-preview-linux-x86_64.deb` or make the standalone file executable with `chmod +x BRT-RandomCartoons-v0.2.0-preview-linux-x86_64` and run `./BRT-RandomCartoons-v0.2.0-preview-linux-x86_64` from a trusted directory. This build requires glibc 2.35 or newer, a graphical session and OpenGL. Build from source on older distributions. Use your distribution packages for `adb`, `ffmpeg` and either `kdialog` or `zenity`. The library path can also be typed directly.
* **Windows** — Run the per-user setup or extract the entire portable ZIP into a writable folder. Keep portable.flag and data together with the executable. Close the app before upgrading. Replace program files only and keep data. The standalone EXE uses the installed profile unless portable.flag is present. The preview is unsigned.
* Install a recent [Android SDK Platform-Tools](https://developer.android.com/tools/releases/platform-tools) for transfers. For optional checks obtain ffprobe through [FFmpeg's download page](https://ffmpeg.org/download.html). Put trusted executable directories on PATH, restart the app and use **Settings → Check tools**. Neither tool is bundled.

## First batch

1. Choose **Browse** or type a folder, then **Scan**. The app searches nested folders for MP4, MKV, AVI, MOV, WebM and M4V. **Check videos** runs a new scan and inspects metadata with ffprobe. A successful result cannot guarantee full decoding or playback. Files are never repaired or deleted locally.
2. Connect Android using one of the methods below. Choose the transport, click **Refresh** and select a ready device. Check the identifier locally before sending.
3. Set the number of videos from 1 to the library size. Use the folder button beside **Destination** to browse the selected Android device, or type the path. The default is `/sdcard/Movies/RandomCartoons`. Choose **Save settings** to remember your choices.
4. Click **Send batch**. Watch the current file, bytes sent to the local ADB process and separately verified bytes. Speed and ETA describe the input stream. They exclude verification and publication. **Cancel** stops work at the next safe opportunity.
5. Look for a new BRT- folder after **Published and saved history**. Refresh your player's library if needed. File names include an index to distinguish equal basenames.

Cleanup is off by default. **Remove previous batch after success** applies once, to the last recorded batch for that device identifier and destination. The app checks recorded file hashes before deleting individual files. It never clears the parent folder. Keep other files outside app-managed batches.

## Destination browser

After selecting a ready device, open **Browse** beside **Destination**. Use **Internal storage**, **Movies**, **Download** or a volume ID to switch locations. Click a folder to enter it. Click **Up** or a path segment to return to an ancestor. **Refresh** reloads folders and free space. Unknown capacity is shown explicitly and prevents sending until ADB reports a reliable value.

**Create folder** creates one directory immediately, even if you later cancel the chooser. **Select this folder** updates the destination field. Use **Save settings** to remember it. The browser has no delete, rename or move commands.

Choose an existing folder below `/sdcard` or a mounted volume such as `/storage/1234-ABCD`. The app creates its own uniquely named batch directories there. Only the default destination is created automatically. The browser excludes symlinks, hidden folders, Android system directories and managed batches. A card may be unavailable to ADB even if the device file manager can open it. Check the connection and permissions, then refresh.

## Interface language

**Settings → Language** switches between English and Russian immediately and saves the language separately from other unsaved edits. The initial choice follows the system locale, with English for unsupported locales. File names and tool version strings are preserved. Native file chooser controls use the operating system language.

## Connect Android

* **USB** — Enable Developer options on your device (usually tap Build number seven times), enable USB debugging, connect a data cable and authorize only a trusted computer. Windows may need the manufacturer's USB driver. On Linux check your distribution's Android udev rules. Avoid running the GUI as root.
* **Classic TCP/IP, including Android 8** — Use a trusted, isolated network. Classic ADB traffic may be unencrypted. If you choose to enable network debugging and the device supports it, authorize USB first, identify the intended serial with `adb devices -l` and run `adb -s SERIAL tcpip 5555` yourself. Choose **Wi-Fi**, enter the device IP and port, then **Connect / reconnect**. To return to USB use `adb -s HOST:PORT usb` while connected. The app never changes the device debugging mode.
* **Wireless debugging** — On supported Android 11+ phones and tablets enable Wireless debugging yourself. Choose pairing by code. In **Wi-Fi** enter the IP, expand **Wireless debugging**, enter the pairing port and six-digit code, then **Pair**. Enter the separate connection port from the main debugging screen and click **Connect / reconnect**. Select the ready device. Ports may change. See the [official ADB guide](https://developer.android.com/tools/adb).

## Troubleshooting

| Symptom | Action |
|---|---|
| Offline or unauthorized | Unlock Android, verify authorization, reconnect the cable or refresh the wireless address and port. Refresh and reselect the device. |
| No space or unreadable capacity | Keep the old selection. Free space manually or send fewer videos. Both batches plus a small reserve must fit. |
| Send interrupted before publication | The previous batch and cycle remain intact. Inspect the hidden .BRT-…part folder named in Activity. After checking its contents, remove incomplete data manually if needed and retry. There is no byte-level resume. |
| Publication pending | Reconnect using the original device identifier and destination. Choose **Recover publication**. Recovery checks all hashes and handles either side of the final rename. Then scan again. |
| Cleanup incomplete | A changed file, missing hash command or unexpected directory contents can prevent removal. Inspect the old batch manually. |
| History error | Close the app. Copy state.json and state.bak to a safe place. Inspect the last good state, including any pending batch, before restoring it as state.json. Never discard an unresolved publication blindly. |
| Folder dialog missing | Install KDialog or Zenity on Linux. Enter the source path directly if necessary. |

## Build from source

With stable Rust and a native linker installed, run `cargo build --release --locked` from the repository root. Start the executable in `target/release`. See [the build guide](docs/BUILD.md) for graphics dependencies and packaging.

## Data and development

**Settings** shows the exact profile paths. Treat settings and state as private. They may include paths, network addresses and device identifiers. Pairing codes are never saved. For migration select **Import legacy folder** containing config.yaml and optional history.json, then review and save settings. Keep the original files. No old executable path, .env or cleanup preference is applied.

See [architecture and configuration](docs/ARCHITECTURE.md), [building and testing](docs/BUILD.md), [migration review](docs/MIGRATION.md), [changes](CHANGELOG.md) and [third-party notices](THIRD_PARTY_NOTICES.md).

The project code is available under the [MIT license](LICENSE).
