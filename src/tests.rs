use super::*;
use std::fs;
use tempfile::tempdir;
fn videos(n: usize) -> Vec<Video> {
    (0..n)
        .map(|i| Video {
            id: format!("{i}.mp4|1"),
            path: format!("{i}.mp4").into(),
            size: 1,
        })
        .collect()
}
#[test]
fn recursive_scan_and_supported_extensions() {
    let dir = tempdir().unwrap();
    let p = dir.path().join("nested");
    fs::create_dir(&p).unwrap();
    for ext in ["MP4", "mkv", "avi", "WebM", "mov", "m4v", "txt"] {
        fs::write(p.join(format!("episode.{ext}")), b"ab").unwrap();
    }
    let all = scan(dir.path().to_str().unwrap(), &Job::default()).unwrap();
    assert_eq!(all.len(), 6);
    assert!(
        all.iter()
            .all(|v| v.id.starts_with("nested/") && v.id.ends_with("|2"))
    );
}
#[test]
fn remainder_first_no_duplicates() {
    let all = videos(438);
    let h = History {
        cycle: 7,
        used: all[..430].iter().map(|v| v.id.clone()).collect(),
    };
    let (batch, next) = select(&all, &h, 20).unwrap();
    assert_eq!(
        batch
            .iter()
            .map(|v| &v.id)
            .collect::<std::collections::HashSet<_>>()
            .len(),
        20
    );
    assert!(batch[..8].iter().all(|v| !h.used.contains(&v.id)));
    assert!(batch[8..].iter().all(|v| next.used.contains(&v.id)));
    assert_eq!((next.cycle, next.used.len()), (8, 12));
    assert_eq!(h.used.len(), 430);
}
#[test]
fn exact_boundary_and_library_changes() {
    let all = videos(4);
    let (_, h) = select(&all[..3], &History::default(), 3).unwrap();
    assert_eq!(h.cycle, 1);
    let (batch, h) = select(&all[1..], &h, 1).unwrap();
    assert_eq!(batch[0].id, all[3].id);
    assert_eq!(select(&all, &h, 1).unwrap().1.cycle, 2);
    assert!(select(&all, &h, 5).is_err());
    assert!(select(&all, &h, 0).is_err());
}
#[test]
fn durable_history_and_corruption() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("state.json");
    let mut s = State::default();
    s.save(&path).unwrap();
    s.libraries.insert("x".into(), History::default());
    s.save(&path).unwrap();
    assert_eq!(State::load(&path).unwrap().libraries.len(), 1);
    fs::write(&path, "{").unwrap();
    assert!(State::load(&path).is_err());
    assert!(
        State::load(&path.with_extension("bak"))
            .unwrap()
            .libraries
            .is_empty()
    );
}
#[test]
fn legacy_import_is_read_only() {
    let d = tempdir().unwrap();
    let p = d.path();
    fs::write(p.join("config.yaml"),"source_dir: .\nselection:\n  count: 8\nandroid:\n  port: 5555\n  destination_dir: /sdcard/Movies/Random/\n").unwrap();
    let old = r#"{"cycle":2,"used":["clip.mp4|42"]}"#;
    fs::write(p.join("history.json"), old).unwrap();
    let (cfg, h) = import(p).unwrap();
    assert_eq!(cfg.count, 8);
    assert_eq!(h.unwrap().cycle, 2);
    assert_eq!(fs::read_to_string(p.join("history.json")).unwrap(), old);
}
#[test]
fn strict_paths() {
    for s in [
        "",
        "/",
        "/sdcard/Android/data",
        "/storage/self/primary",
        "/sdcard/Movies/RandomCartoons/..",
        "/sdcard/Movies//x/y",
        "/sdcard/BRT-12345678901234567890123456789012",
        "/storage/AAAA-BBBB/../escape",
        "/sdcard/Movies/RandomCartoons/\n",
        "/sdcard/Movies/RandomCartoons/*",
    ] {
        assert!(adb::destination(s).is_err())
    }
    assert!(adb::destination("/storage/emulated/0/Movies/RandomCartoons/Été d'or").is_ok());
}
#[test]
fn multiple_transports() {
    let d = adb::parse_devices(
        "List of devices attached\nUSB1 device usb:1\nUSB2 unauthorized\nunit:5555 offline\nunit._adb-tls-connect._tcp device",
    );
    assert_eq!(d.len(), 4);
    assert!(!d[0].wifi);
    assert_eq!(d[1].status, "unauthorized");
    assert!(d[2].wifi && d[3].wifi);
    assert_eq!(d[2].status, "offline");
}
#[test]
fn measured_progress_and_bounded_log() {
    let j = Job::default();
    j.start_file("clip", 1, 3, 200, 600, 300);
    let mut last = (Instant::now() - Duration::from_secs(1), 0);
    j.bytes(120, &mut last);
    for n in 0..2000 {
        j.log(n.to_string())
    }
    let v = j.view.lock().unwrap();
    assert_eq!(v.progress.remaining(), 280);
    assert!(v.progress.rate().unwrap() > 0.);
    assert_eq!(v.log.len(), 500);
}
#[cfg(unix)]
mod mock {
    use super::*;

    struct Fake {
        _dir: tempfile::TempDir,
        tool: String,
        path: PathBuf,
        media: PathBuf,
        remote: PathBuf,
        job: Job,
    }
    impl Fake {
        fn new() -> Self {
            let dir = tempdir().unwrap();
            let p = dir.path();
            let tool = p.join("fake");
            std::os::unix::fs::symlink(
                concat!(env!("CARGO_MANIFEST_DIR"), "/tests/mock_adb.py"),
                &tool,
            )
            .unwrap();
            let media = p.join("media");
            for d in ["one", "two"] {
                let folder = media.join(d);
                fs::create_dir_all(&folder).unwrap();
                fs::write(folder.join("Été '$HOME;$(false).mp4"), [0, 255, 1, 2]).unwrap();
            }
            Self {
                tool: tool.to_str().unwrap().into(),
                path: p.join("state.json"),
                remote: p.join("remote/Movies/RandomCartoons"),
                media,
                _dir: dir,
                job: Job::default(),
            }
        }
        fn send(&self, recover: bool) -> Result<()> {
            let a = adb::Adb {
                job: &self.job,
                serial: "fixture",
                tool: &self.tool,
            };
            let all = scan(self.media.to_str().unwrap(), &self.job)?;
            a.transfer(
                &Settings {
                    count: 2,
                    verify: true,
                    ..Default::default()
                },
                &all,
                "fixture".into(),
                &self.path,
                true,
                recover,
            )
        }
        fn adb(&self) -> adb::Adb<'_> {
            adb::Adb {
                job: &self.job,
                serial: "fixture",
                tool: &self.tool,
            }
        }
        fn flag(&self, name: &str) -> PathBuf {
            let p = self.path.with_file_name(name);
            fs::write(&p, "").unwrap();
            p
        }
        fn batch(&self) -> PathBuf {
            let s = State::load(&self.path).unwrap();
            self.remote
                .join(&s.previous.values().next().unwrap().folder)
        }
    }
    #[test]
    fn duplicate_basenames_and_guarded_cleanup() {
        let f = Fake::new();
        f.send(false).unwrap();
        let old = f.batch();
        assert_eq!(fs::read_dir(&old).unwrap().count(), 2);
        fs::write(old.join("personal.txt"), "keep").unwrap();
        f.send(false).unwrap();
        assert_eq!(fs::read_dir(&old).unwrap().count(), 1);
        assert!(old.join("personal.txt").exists());
        let recent = f.batch();
        let changed = fs::read_dir(&recent)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        fs::write(&changed, "edit").unwrap();
        f.send(false).unwrap();
        assert_eq!(fs::read_to_string(changed).unwrap(), "edit");
    }
    #[test]
    fn preflight_and_integrity_fail_closed() {
        for flag in [
            "low",
            "unknown",
            "unsupported",
            "size",
            "hash",
            "disconnect",
        ] {
            let f = Fake::new();
            f.flag(flag);
            assert!(f.send(false).is_err(), "{flag}");
            assert!(!f.path.exists());
        }
    }
    #[test]
    fn disconnect_retains_old_batch_and_history() {
        let f = Fake::new();
        f.send(false).unwrap();
        let old = f.batch();
        let saved = fs::read(&f.path).unwrap();
        f.flag("disconnect");
        assert!(f.send(false).is_err());
        assert_eq!(fs::read(&f.path).unwrap(), saved);
        assert!(old.exists());
    }
    #[test]
    fn pending_rename_recovery_before_and_after() {
        for moved in [false, true] {
            let f = Fake::new();
            let error = f.flag("rename");
            assert!(f.send(false).is_err());
            let s = State::load(&f.path).unwrap();
            assert!(s.libraries.is_empty());
            let name = s.pending.unwrap().batch.folder;
            if moved {
                fs::rename(f.remote.join(format!(".{name}.part")), f.remote.join(&name)).unwrap();
            }
            fs::remove_file(error).unwrap();
            f.send(true).unwrap();
            assert!(f.batch().is_dir());
            assert!(State::load(&f.path).unwrap().pending.is_none());
        }
    }
    #[test]
    fn cancel_running_process() {
        let j = Job::default();
        let clone = j.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            clone.stop.store(true, Ordering::Relaxed);
        });
        let mut c = process::command("sleep");
        c.arg("8");
        let t = Instant::now();
        assert!(process::run(&j, c, None, 10).is_err());
        assert!(t.elapsed().as_secs() < 3);
    }

    #[test]
    fn long_queue_with_optional_hash_disabled() {
        let f = Fake::new();
        for i in 0..98 {
            fs::write(f.media.join(format!("episode-{i}.mp4")), b"sample").unwrap();
        }
        f.flag("hash");
        let all = scan(f.media.to_str().unwrap(), &f.job).unwrap();
        let a = adb::Adb {
            job: &f.job,
            serial: "fixture",
            tool: &f.tool,
        };
        a.transfer(
            &Settings {
                count: 100,
                ..Default::default()
            },
            &all,
            "fixture".into(),
            &f.path,
            false,
            false,
        )
        .unwrap();
        let v = f.job.view.lock().unwrap();
        assert_eq!(v.progress.index, 100);
        assert_eq!(v.progress.remaining(), 0);
        assert_eq!(v.progress.base, 596);
        assert_eq!(fs::read_dir(f.batch()).unwrap().count(), 100);
    }
    #[test]
    fn linked_destination_is_rejected() {
        let f = Fake::new();
        fs::create_dir_all(f.remote.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&f.media, &f.remote).unwrap();
        assert!(f.send(false).is_err());
        assert_eq!(fs::read_dir(&f.media).unwrap().count(), 2);
    }

    #[test]
    fn browse_external_and_send() {
        let f = Fake::new();
        let base = f.path.parent().unwrap();
        let card = base.join("storage/1ABC-45DE");
        fs::create_dir_all(&card).unwrap();
        fs::create_dir_all(base.join("storage/emulated")).unwrap();
        fs::create_dir_all(base.join("remote/Movies")).unwrap();
        fs::create_dir_all(base.join("remote/Download")).unwrap();
        fs::create_dir_all(base.join("remote/Android")).unwrap();
        fs::write(base.join("remote/movie.mkv"), b"keep").unwrap();
        let a = f.adb();
        let list = a.list("/storage/emulated/0", None).unwrap();
        assert_eq!(list.volumes, ["/storage/1ABC-45DE"]);
        assert_eq!(list.folders, ["Download", "Movies"]);
        assert!(list.free.is_some());
        let name = "\u{041c}\u{043e}\u{0438} clips ' $(touch injected)";
        let card_path = &list.volumes[0];
        let created = a.list(card_path, Some(name)).unwrap();
        assert_eq!(created.folders, [name]);
        assert!(!card.join("injected").exists());
        let dest = format!("{card_path}/{name}");
        assert_eq!(a.list(&dest, None).unwrap().path, dest);
        assert!(a.list(&dest, Some("../bad")).is_err());
        assert!(a.list(card_path, Some(name)).is_err());
        let all = scan(f.media.to_str().unwrap(), &f.job).unwrap();
        fs::write(card.join(name).join("personal.txt"), b"keep").unwrap();
        for _ in 0..2 {
            a.transfer(
                &Settings {
                    destination: dest.clone(),
                    count: 2,
                    ..Default::default()
                },
                &all,
                "fixture".into(),
                &f.path,
                true,
                false,
            )
            .unwrap();
        }
        assert_eq!(fs::read_dir(card.join(name)).unwrap().count(), 2);
        assert_eq!(
            fs::read(card.join(name).join("personal.txt")).unwrap(),
            b"keep"
        );
    }
    #[test]
    fn navigation_failures() {
        let f = Fake::new();
        fs::create_dir_all(&f.remote).unwrap();
        std::os::unix::fs::symlink(&f.media, f.remote.join("link")).unwrap();
        let a = f.adb();
        assert!(a.list(browser::DEFAULT, None).unwrap().folders.is_empty());
        assert!(
            a.list("/sdcard/Movies/RandomCartoons/link", Some("blocked"))
                .is_err()
        );
        assert!(!f.media.join("blocked").exists());
        f.flag("unknown");
        assert!(a.list(browser::DEFAULT, None).unwrap().free.is_none());
        for (flag, key) in [("denied", "permission"), ("offline", "disconnected")] {
            let p = f.flag(flag);
            let err = a.list(browser::DEFAULT, None).err().unwrap();
            assert_eq!(Message::error(&err).key, key);
            fs::remove_file(p).unwrap();
        }
    }
}

#[test]
fn language_persistence_preserves_other_settings() {
    let dir = tempdir().unwrap();
    let paths = Paths {
        config: dir.path().join("settings.json"),
        state: dir.path().join("state.json"),
    };
    fs::write(&paths.config, r#"{"count":17}"#).unwrap();
    for lang in [Language::Ru, Language::En] {
        work(
            &Job::default(),
            Action::Language(lang),
            Settings::default(),
            &paths,
        )
        .unwrap();
        let saved: Settings = read(&paths.config).unwrap();
        assert_eq!((saved.language, saved.count), (lang, 17));
    }
}
#[test]
fn breadcrumbs_and_capacity() {
    assert_eq!(
        browser::crumbs("/storage/12AB-CD34/Movies/Family films"),
        [
            "/storage/12AB-CD34",
            "/storage/12AB-CD34/Movies",
            "/storage/12AB-CD34/Movies/Family films"
        ]
    );
    assert_eq!(browser::parent("/sdcard"), None);
    assert!(browser::capacity("disk 1 2 3").is_none());
    assert_eq!(
        browser::capacity(
            "Filesystem 1K-blocks Used Available Use% Mounted on\ndisk 500 100 400 20% /sdcard"
        ),
        Some(409600)
    );
}
