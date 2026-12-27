# Changelog

## v0.2.1-preview — Pre-release

* Add a bilingual Tools page with detected versions, saved executable overrides and verified per-user downloads for Windows.
* Use Direct3D 12 on Windows to support guests with limited OpenGL. Center the initial window on Windows.
* Report missing tools separately and keep the previous selection if validation fails.

## v0.2.0-preview — Pre-release

* Browse Android folders and removable storage over ADB, create a folder and select a destination.
* Add English and Russian catalogs with system detection, live switching and saved language preference.
* Introduce the native desktop interface, cancellable scanning and integrated ffprobe metadata checks.
* Preserve legacy library IDs and consume cycle remainders without duplicate selections.
* Add explicit device selection, USB and network transports, pairing and manual reconnect.
* Stage batches inside the selected shared storage folder, check storage and sizes, offer SHA-256 verification and restrict cleanup to unchanged recorded files.
* Separate input progress from verified totals and cap diagnostic memory.
* Add local state recovery, explicit import, DEB, Windows portable and per-user installer builds.
* Archive the Python implementation in Git at e701876. The preview version is independent of the legacy installer version.
