# Build and verification

Use stable Rust with Cargo, rustfmt and Clippy. The preview was built with Rust 1.101.0. Keep Cargo.lock. The Rust executable does not need Python, adb or FFmpeg at compile time.

## Native builds

On Linux install a C linker, pkg-config, OpenGL, X11/Wayland and xkbcommon development files as needed by your distribution. On Windows use the stable MSVC toolchain with Visual Studio C++ Build Tools and Windows SDK or the GNU target with MinGW-w64.

```sh
cargo build --locked --release
cargo run --locked --release
```

Find the program in target/release. Linux needs graphics libraries at runtime even when dynamically loaded. On Windows launch brt-randomcartoons.exe from a trusted directory. No elevation is required by the executable.

## Tests

```sh
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --locked --release
cargo audit
```

Install cargo-audit separately if needed. Unix integration tests require python3, /bin/sh and standard coreutils. They run a temporary fake executable that checks the serial and maps the remote directory to disposable storage. The fake ADB executable in tests/mock_adb.py must retain its executable bit. Tests include shared storage, a removable volume, quoted Unicode names, denied access, disconnections, locale fallback, plural forms and language persistence. No connected device is used. Windows builds run the portable subset. Do not run legacy scripts as tests.

## Build both packages on Debian x86-64

Use a rustup toolchain with the x86_64-pc-windows-gnu standard library, x86_64-w64-mingw32-gcc, Python 3, NSIS, mingw-w64-common, zip, dpkg-deb, binutils and desktop-file-utils. The license collector expects Debian common license files, Debian package copyright files and the Rust toolchain copyright directory. DOC_ROOT can point to an extracted Debian usr/share/doc. For an extracted NSIS installation also set NSISDIR to its usr/share/nsis.

```sh
rustup target add x86_64-pc-windows-gnu
mkdir -p target/jammy
# Extract matching Ubuntu 22.04 amd64 libc6 and libc6-dev packages.
dpkg-deb -x libc6_2.35-0ubuntu3.20_amd64.deb target/jammy
dpkg-deb -x libc6-dev_2.35-0ubuntu3.20_amd64.deb target/jammy
ln -sfn ../lib/x86_64-linux-gnu/ld-linux-x86-64.so.2 target/jammy/lib64/ld-linux-x86-64.so.2
bash packaging/build.sh
(cd dist/v0.2.1-preview && sha256sum -c SHA256SUMS)
```

Use a clean checkout for distribution. Review the regenerated dependency inventory and target/legal before shipping. Keep legal materials with any standalone binary. The script creates an amd64 DEB, a portable ZIP and an NSIS per-user installer in dist/v0.2.1-preview alongside standalone binaries and a licenses archive. The Linux link step uses the extracted sysroot without replacing host libraries. Debian encodes the prerelease as 0.2.1~preview to sort before 0.2.1. The desktop entry and icon are installed under /usr/share. The DEB derives its libc floor from the built binary. Build on the oldest supported system and test there before expanding compatibility claims. AppImage and Flatpak are deferred because external tool access and USB permissions would need separate validation.

## Acceptance checklist

1. Test both installed and portable upgrades on Windows with a non-admin account. Verify uninstall preserves profiles. Test DEB installation, upgrade and removal in disposable Debian environments.
2. Exercise X11, Wayland and Windows graphics, system theme changes, scale factors, native dialogs, slow and disconnected storage, Unicode paths and long queues.
3. With explicit permission use disposable Android test directories only. Exercise a USB device, Android 8 TCP/IP and modern pairing with separate ports. Check offline, unauthorized and multiple devices.
4. Interrupt a write and each side of publication. Check preserved history, hash failures, storage exhaustion, unsupported shell commands, rename behavior and unchanged unrelated files. Confirm media visibility in the intended player.
5. Repeat the dependency and license review, inspect package contents for private data and verify checksums. Sign release artifacts if appropriate. Publish only after owner approval.

## Windows 11 regression checks

Run in an interactive desktop session. Start with a new writable portable folder and no adb or ffprobe on PATH. Check the Tools page before installing anything. Test cancellation, an unavailable network and a successful retry. Confirm the SDK terms control gates the Google download. Compare the selected versions and executable paths after restarting. Change PATH for a single child process to test discovery without changing the user environment.

Build the Windows mock from the repository root with the following command on a configured cross-build host.

```sh
rustc --edition 2024 --target x86_64-pc-windows-gnu tests/fixtures/windows_adb.rs -o target/adb.exe
```

Copy it to a disposable writable directory. Select it as ADB in Tools and select a real ffprobe. Use two generated clips and disable optional remote SHA-256 verification and cleanup. Refresh USB, select fixture and browse the simulated removable volume. Send both files. Compare the received files under mock-output with the originals and inspect calls.txt for console presence. Use a fresh fixture directory for each run. The mock records commands and bytes, simulates publication and never executes shell text. It cannot validate Android permissions or USB drivers. Restore automatic detection afterward.

For a new download pin, check the exact versioned URL against the upstream source and compare the entire ZIP digest with the linked provider metadata in THIRD_PARTY_NOTICES.md. Verify the archive layout, binary versions and license files. Update the package definition, size, digest and documentation together. A changed archive must fail closed until reviewed.
