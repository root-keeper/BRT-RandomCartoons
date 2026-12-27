# Migration from Python and historical review

Baseline e701876 contains all twelve legacy files. The Rust preview replaces the original tree. The historical specification and USB instructions are available in that commit. For isolated rollback use `git worktree add --detach ../cartoons-python e701876`. Keep original state separately. The old program still clears the target on every run.

| Requirement in tz.md | Finding |
|---|---|
| One-shot local operation, no player service | Implemented by main.py. The new GUI should stay idle between explicit actions. |
| Recursive inventory | scanner.py supports all six extensions and relative path plus byte count. Renames change identity. Equal basenames overwrite at the destination. |
| Random draw | sample is unique per request. main.py drops the remainder and commits a reset before connection. Missing files inflate used counts. |
| Durable per-file success | history.py saves after a zero exit but truncates in place, silently resets malformed JSON and has no recovery. No remote size check. |
| USB and network | android_adb.py accepts any ready transport for USB then uses -d. TCP uses connect and -s. No pairing, state-specific feedback, timeout or recovery. |
| Capacity and cleanup | Unknown df output passes, fallback may inspect another volume. Wildcard recursive deletion precedes transfer, weak path checks, ignored mkdir status and no cleanup switch. |
| Live progress | main.py adds one persistent Rich row per item. The live region can crop later rows at terminal height. Each total stays unknown until completion. Captured subprocess.run waits for exit, so no intermediate bytes reach the display. This explains the symptom without assuming an ADB hang. |
| Configuration | config_parser.py requires YAML. Actual keys differ from tz.md. Empty environment host cannot clear YAML as readme.txt suggests. Diagnostic mode prints settings. |
| Video checks | check_videos.py uses a shell string, accepts any nonempty duration except N/A, conflates tool failure with bad media and overstates integrity. |
| Packaging | Both PyInstaller specs build console programs without data. RandomCartoons requests elevation. setup.iss requires admin, copies private settings and unidentified external binaries, risks overwriting state. .gitignore excludes those inputs. No locked Python dependencies or Linux package. |

## Migration checks

1. Retain the baseline. Build a stable Rust core with recursive inventory, compatible IDs, remainder-first draws and durable state. Import explicitly without executing paths supplied by YAML.
2. Use one cancellable worker, bounded diagnostics and two persistent progress indicators. eframe with glow provides native accelerated rendering, DPI and theme handling without a browser or another UI language. Neither Iced's message model nor Slint's markup solves a missing requirement here.
3. Exercise serial-specific USB, TCP and pairing via fake processes. Stage on the destination volume, verify each file, publish a complete batch, then optionally retire only known unchanged files. Preserve uncertain state on disconnect.
4. Integrate metadata checks. Test generated fixtures, isolated GUI launch and native packaging. Audit locked dependencies and exclude unidentified tool binaries.
5. Before stable release, compare real Windows and Linux runs with authorized disposable Android targets including Android 8, modern pairing, low storage, cancellation and reconnection. The project uses MIT. Publication requires separate owner approval.
