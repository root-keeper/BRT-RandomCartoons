BRT™ RandomCartoons 0.2.1 Preview fixes two Windows startup problems. The app can now open on systems with limited OpenGL support, and you can set up ADB and ffprobe without editing PATH.

## Fixes and improvements

- Windows now uses Direct3D 12 and centers the window at startup. Linux keeps its OpenGL renderer.
- A fresh profile opens **Tools** when a dependency is missing. Each tool shows its own status, version and executable path in English or Russian.
- Choose an existing executable or download a verified copy on Windows. The app checks SHA-256 before extraction and tests the executable before activating it. Downloads show progress and can be canceled.
- Windows installs tools in the user profile or portable data folder without elevation. Automatic detection also checks Android SDK locations and PATH. Linux continues to support system packages.

## Upgrading from 0.2.0 Preview

Close the app before upgrading. Run the new Windows installer or extract the portable ZIP while keeping your existing data folder. On Linux, replace the standalone binary or install the new DEB. Verify downloads against SHA256SUMS and keep the licenses archive with standalone builds.

ADB is required for Android transfers. Review the Google Android SDK terms before downloading Platform-Tools. The optional ffprobe download uses Gyan FFmpeg Essentials for metadata checks. Neither tool is bundled.

## Validation and limitations

During development, the Windows 11 Pro VM tests covered all three Windows formats, standard-user installation, both languages, Unicode paths and simulated Android transfers. The automated suites passed 14 Windows tests and 24 Linux tests. Physical Android transfers and wireless pairing still need validation. Windows binaries are unsigned.
