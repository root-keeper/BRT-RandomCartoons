# Third-party notices

BRT™ RandomCartoons uses the MIT license for its own code and original SVG. Third-party terms continue to apply. See [the full inventory](docs/DEPENDENCIES.md). Binary packages place DEPENDENCIES.md beside this notice. The generated legal directory includes crate license texts, Rust standard library notices, toolchain and installer notices, and the unmodified source of option-ext 0.2.0 under MPL-2.0. That source is also available [from crates.io](https://crates.io/crates/option-ext/0.2.0). Changes to that component would need a separate MPL review.

For crates offering a choice we use Apache-2.0 where offered, otherwise MIT where offered. Conjunctive terms and notices remain applicable. eframe/egui 0.33.3 and profiling use the Apache option. The GL generator and Khronos API crate declare Apache-2.0. clipboard-win uses Boost 1.0. The inventory includes build tools and targets beyond the shipped binaries. Inclusion of alternative texts does not select all alternatives.

## Embedded fonts and installer

epaint_default_fonts includes Ubuntu Light (Copyright 2011 Canonical Ltd., Ubuntu Font Licence 1.0), Noto Emoji (Copyright 2013 Google Inc. All Rights Reserved., SIL OFL 1.1), Hack (Source Foundry and upstream notices) and emoji-icon-font (MIT). Their distributed texts are in crates.txt. NSIS 3.13 uses the stock Unicode stub and zlib compression. See nsis.txt for its zlib and component notices and mingw-w64-common.txt for MinGW-w64. Rust runtime notices include GCC runtime exception materials. No separately downloaded icon pack or third-party installer plugin is required.

## Tools invoked separately

No Android SDK, adb, ffprobe, FFmpeg, Python runtime, KDialog or Zenity is included in these packages.

* The legacy setup.iss references a Platform-Tools directory and ffprobe.exe absent from baseline e701876. Their provenance, exact flags, source availability and redistribution grants cannot be established. Do not publish that installer. AOSP source licensing alone does not clear a Google SDK archive. See [Android SDK terms, sections 3.4 and 3.5](https://developer.android.com/studio/terms).
* The Linux review environment had Debian adb 1:34.0.5-13. Its package copyright lists Apache-2.0 and additional BSD, Expat and other notices. This does not establish licensing for an unrelated Windows build.
* Debian ffmpeg 7:9.1-3+b1 reports --enable-gpl and GPL version 2 or later in ffprobe -L. Other builds vary. See [FFmpeg licensing](https://ffmpeg.org/legal.html). Review exact binaries, configuration, libraries and corresponding source obligations before considering any future redistribution.
* The archived Python code imports Rich, PyYAML and python-dotenv. Versions and original PyInstaller and Inno Setup toolchains are unpinned. None is distributed with the Rust packages.

## Optional Windows downloads

The user initiates each download directly from its provider. No archive or extracted tool is redistributed in the application. Review the upstream terms before use. Do not include downloaded tools in a redistributed portable profile.

* [Google Platform-Tools 37.0.4](https://developer.android.com/tools/releases/platform-tools) requires agreement to the [Android SDK terms](https://developer.android.com/studio/terms). The app retains the archive contents including notices. The SHA-256 pin is from the [WinGet manifest](https://github.com/microsoft/winget-pkgs/blob/master/manifests/g/Google/PlatformTools/37.0.4/Google.PlatformTools.installer.yaml). The reviewed ZIP also matched the SHA-1 value in [Google SDK metadata](https://dl.google.com/android/repository/repository2-3.xml).
* [Gyan FFmpeg 9.1 Essentials](https://www.gyan.dev/ffmpeg/builds/) is a Windows build listed by [FFmpeg](https://ffmpeg.org/download.html). The app uses the [provider's SHA-256](https://www.gyan.dev/ffmpeg/builds/packages/ffmpeg-9.1-essentials_build.zip.sha256) and keeps the GPLv3 license file alongside the extracted bin directory. See the provider for build details and source links.
