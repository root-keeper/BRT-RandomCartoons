# Architecture and data model

One Rust executable runs an eframe/egui window with glow/OpenGL on Linux and wgpu/Direct3D 12 on Windows. The Windows path supports software rendering in the tested VM. The system theme is the default. Appearance controls are session-only. The main thread draws the UI and opens the modal source chooser. One worker serializes active jobs. A short-lived input writer and two output readers prevent process pipe deadlocks. Each captured stream is capped at 64 KiB and drained beyond the cap. A cancellation flag stops traversal and terminates the current client process. Closing during work requests cancellation first.

* `library.rs` owns traversal, draws, migration and JSON persistence.
* `adb.rs` owns connection commands, path policy, staging, publication and cleanup.
* `browser.rs` lists shared storage, checks path components and capacity, and creates individual folders on explicit request. Both navigation and transfer use this path policy.
* `i18n.rs` resolves messages from embedded English and Russian resources and applies count-dependent forms at display time.
* `tools.rs` resolves external commands, checks versions and reports per-tool status. `tools/windows.rs` manages downloads.
* `process.rs` supervises child processes, timeouts and ffprobe.
* `main.rs` dispatches jobs, maintains one progress snapshot and keeps the last 500 activity messages (512 characters each). There is no disk log.
* `ui.rs` renders the current snapshot and initiates actions. A profile lock excludes a second writer.

## Settings and migration

Linux uses `$XDG_CONFIG_HOME/randomcartoons/settings.json` and `$XDG_STATE_HOME/randomcartoons/state.json` with the usual ~/.config and ~/.local/state defaults. On Windows the installed profile uses Roaming/BRT/RandomCartoons/config and Local/BRT/RandomCartoons/data under AppData. Portable mode redirects both to data beside the executable. Settings are written on request.

| JSON field | Meaning |
|---|---|
| adb_path, ffprobe_path | Optional trusted absolute executable paths. Set independently after a successful version check. |
| source | Library directory |
| count | Files per batch, default 20 |
| destination | Shared storage path under /sdcard or /storage/<volume-id>. The /storage/emulated/0 alias is normalized. |
| language | en or ru. Initially detected with sys-locale. A switch updates only this preference in the saved settings. |
| verify | Extra remote SHA-256 verification, default false |
| wifi, host, port | Transport preference, numeric IP and connection port. Default USB and port 5555. |

Import reads source_dir (or source), android.host, android.port, android.destination_dir (or destination), selection.count (or default_count) and a sibling history_file (default history.json). Paths must be accessible on the current system. If moving across operating systems, edit a copy of the YAML first. History import writes a new library entry immediately and refuses to replace existing history. Review imported settings before saving. Unsupported destinations revert to the dedicated app directory. Original files stay untouched.

## External tools

A manual override takes precedence. An invalid override stays visible until corrected or cleared. Windows checks the versioned profile directory next. For ADB it also tries platform-tools below ANDROID_HOME, ANDROID_SDK_ROOT and the per-user Android SDK. Finally both platforms search absolute PATH entries. All actions pass resolved paths directly to the process supervisor. Windows clients use CREATE_NO_WINDOW. Legacy import retains current tool choices.

On explicit installation, system curl downloads a fixed HTTPS archive into a temporary directory on the destination volume. The worker checks SHA-256 before invoking system tar. It keeps Platform-Tools intact and extracts only ffprobe and LICENSE from Gyan. It checks the staged tool's version before renaming the directory. Existing tool directories are never overwritten. Cancel or failure drops staging files. An abrupt process exit can leave temporary files. Managed binaries are trusted profile data after installation.

## Android storage and localization

The chooser uses the same worker and serial-specific shell as transfers. NUL-delimited records separate directories from accessible removable volumes. Volume IDs must match a hexadecimal 4-4 or 8-4-4-4-12 layout. Reject unsupported path components, traversal, links, Android and managed batch names, including paths typed by hand. A missing listing trailer fails closed at the process output limit. Free space requires a recognizable 1 KiB block header and numeric values. On disconnect, reconnect and reselect the device. Refresh after changing cards.

Language catalogs are compiled from locales/en.json and locales/ru.json. To add a locale, add a matching catalog, register it in Language and the settings selector, and supply locale detection and plural rules. Keep numeric placeholders consistent with English. Message arguments remain data, so braces in a filename cannot introduce formatting directives. Existing activity is translated again when the language changes.

## Selection and persistence

A canonical source folder identifies a library. Each regular file uses the legacy relative/path|bytes format. Symlink entries below the root are skipped. Unreadable subtrees abort a draw to avoid an accidental early reset. Missing entries remain remembered while only present entries count towards availability. Renaming or resizing creates a new identity. Replacing a file with the same path and size does not. Copies under different paths count separately.

Shuffle unused entries first. When a request exceeds the remainder, consume all of it and sample the difference from the previously used partition. These sets are disjoint. Only the second group starts the next cycle. An exact boundary advances on the next successful draw. Oversized requests are rejected. The proposed history stays separate until the entire batch is visible.

State holds per-library histories, the last published manifest per device identifier and destination, and at most one pending publication. A synced temporary file in the same directory replaces the JSON file. The previous readable version is retained as state.bak. Corruption blocks transfer instead of silently starting a new cycle. The backup can itself represent an unresolved rename. Copy both files before manual repair.

## Transfer protocol

1. Recheck the selected serial in adb devices -l. Address shell operations with -s. Pairing uses stdin. Only explicit connect and pair actions contact the entered endpoint. Device discovery lists transports known to ADB and does not scan the network.
2. Reject invalid paths, control characters, unsupported Android names and linked destination components. Quote each remote shell argument. Never invoke a local command shell for media paths. Use df -k on the destination and require the selected bytes plus 1 MiB and 4 KiB per file. Unknown capacity stops the operation.
3. Create a random hidden directory and test a same-parent rename. Stream file bytes via adb shell -T with exclusive redirection. Measure successful pipe writes in 128 KiB chunks. Speed uses samples at least 250 ms apart and expires after three seconds. A full input bar may still mean ADB is buffering. Only a successful exit and matching remote byte count advance verified totals. Compute a local digest during streaming for later ownership checks. Remote SHA-256 on new uploads is optional.
4. Save the pending manifest after every file passes. Publish by renaming the whole staged directory. Commit history and the new manifest together. A lost reply can be recovered by rechecking hashes in the staged or final folder. Recovery never performs cleanup.
5. On explicit cleanup, check the last manifest and the remote digest immediately before removing each recorded file. Remove the old folder only with rmdir. Unexpected contents, unsupported tools or changed files can leave old files behind. Stored manifests are private trusted data. Do not edit the remote folder concurrently. Shell checks cannot prevent every race with another writer.

## Limitations

* Before the pending record exists, cancellation or disconnect can leave hidden partial files. There is no automatic scavenger or resume from a byte offset. Retrying creates a new draw. A pending publication blocks other sends until reconciled.
* Changing connection serial, IP, wireless port or profile can orphan the previous manifest. Reuse the same transport for recovery. Devices need shell exit status support, binary stdin, test, mkdir, mv, cat, wc and df -k. Recovery, optional verification and cleanup need sha256sum. The app does not force unsupported device features.
* Free space can change after preflight. Filesystem size limits and device-specific rename behavior still apply. The software does not promise atomicity across host and Android storage.
* Tool processes have finite timeouts (two hours for a file, 30 minutes per hash, one minute per metadata check). A stalled local filesystem call may delay cancellation. The metadata check requires a video stream, dimensions, codec and positive duration. An unusual but playable file can be flagged.
* Unsupported glyphs may render as placeholders. Paths must be representable as Unicode. Activity is bounded, so earlier entries eventually roll off. No background transfer service runs after exit.
