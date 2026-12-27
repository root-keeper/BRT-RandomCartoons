use crate::{Job, Message, Paths, Settings, process};
use anyhow::{Context, Result, ensure};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Adb,
    Probe,
}
pub const ALL: [Tool; 2] = [Tool::Adb, Tool::Probe];

pub struct Status {
    pub tool: Tool,
    pub path: Option<PathBuf>,
    pub result: Result<String, Message>,
}

impl Tool {
    pub fn name(self) -> &'static str {
        match self {
            Self::Adb => "adb",
            Self::Probe => "ffprobe",
        }
    }
    pub fn setting(self, cfg: &mut Settings) -> &mut Option<PathBuf> {
        match self {
            Self::Adb => &mut cfg.adb_path,
            Self::Probe => &mut cfg.ffprobe_path,
        }
    }
    fn find(self, dirs: impl Iterator<Item = PathBuf>) -> Option<PathBuf> {
        let file = format!("{}{}", self.name(), std::env::consts::EXE_SUFFIX);
        dirs.filter(|d| d.is_absolute())
            .map(|d| d.join(&file))
            .find(|p| {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    p.metadata()
                        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
                }
                #[cfg(not(unix))]
                p.is_file()
            })
    }
    fn locate(self, cfg: &Settings, _paths: &Paths) -> Option<PathBuf> {
        let manual = match self {
            Self::Adb => &cfg.adb_path,
            Self::Probe => &cfg.ffprobe_path,
        };
        if manual.is_some() {
            return manual.clone();
        }
        #[cfg(windows)]
        {
            let managed = self
                .managed(_paths)
                .join(self.package().binary.replace('/', "\\"));
            if managed.is_file() {
                return Some(managed);
            }
            if self == Self::Adb {
                let roots = ["ANDROID_HOME", "ANDROID_SDK_ROOT"]
                    .into_iter()
                    .filter_map(std::env::var_os)
                    .map(PathBuf::from)
                    .chain(
                        std::env::var_os("LOCALAPPDATA")
                            .map(|p| PathBuf::from(p).join("Android/SDK")),
                    );
                if let Some(p) = self.find(roots.map(|p| p.join("platform-tools"))) {
                    return Some(p);
                }
            }
        }
        self.find(std::env::split_paths(&std::env::var_os("PATH")?))
    }
    fn validate(self, path: &Path) -> Result<()> {
        ensure!(
            path.is_absolute() && path.is_file(),
            msg!("tool_missing", self.name())
        );
        #[cfg(windows)]
        ensure!(
            path.extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("exe")),
            "exe_only"
        );
        Ok(())
    }
    pub fn resolve(self, cfg: &Settings, paths: &Paths) -> Result<String> {
        let p = self
            .locate(cfg, paths)
            .with_context(|| msg!("tool_missing", self.name()))?;
        self.validate(&p)?;
        Ok(p.to_str().context("folder_encoding")?.into())
    }
    pub fn version(self, job: &Job, path: &Path) -> Result<String> {
        self.validate(path)?;
        let mut cmd = process::command(path.to_str().context("folder_encoding")?);
        cmd.arg(if self == Self::Adb {
            "version"
        } else {
            "-version"
        });
        let out = process::run(job, cmd, None, 10)?.0;
        let mut lines = out.lines();
        let first = lines.next().context("unknown_version")?;
        let prefix = match self {
            Self::Adb => "Android Debug Bridge version ",
            Self::Probe => "ffprobe version ",
        };
        let version = first
            .strip_prefix(prefix)
            .and_then(|v| v.split_whitespace().next())
            .context("unknown_version")?;
        if self == Self::Adb
            && let Some(build) = lines.next().and_then(|s| s.strip_prefix("Version "))
        {
            return Ok(format!("{version} · {build}"));
        }
        Ok(version.into())
    }
}

pub fn inspect(job: &Job, cfg: &Settings, paths: &Paths) -> Result<()> {
    job.status("checking_tools");
    let mut list = Vec::new();
    for tool in ALL {
        let path = tool.locate(cfg, paths);
        let result = path
            .as_deref()
            .context("not_found")
            .and_then(|p| tool.version(job, p))
            .map_err(|e| Message::error(&e));
        job.check()?;
        list.push(Status { tool, path, result });
    }
    job.view.lock().unwrap().tools = list;
    Ok(())
}

#[cfg(windows)]
mod windows;

#[cfg(any(windows, test))]
fn verify_archive(path: &Path, expected: &str) -> Result<()> {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    std::io::copy(&mut std::fs::File::open(path)?, &mut hash)?;
    ensure!(format!("{:x}", hash.finalize()) == expected, "bad_hash");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn checksum_requires_exact_content() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("archive.zip");
        let digest = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        fs::write(&file, b"abc").unwrap();
        verify_archive(&file, digest).unwrap();
        fs::write(&file, b"abd").unwrap();
        assert_eq!(
            verify_archive(&file, digest).unwrap_err().to_string(),
            "bad_hash"
        );
    }
    #[test]
    fn missing_override_does_not_fall_back() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths {
            state: dir.path().join("state.json"),
            config: dir.path().join("settings.json"),
        };
        let cfg = Settings {
            adb_path: Some(dir.path().join("missing.exe")),
            ..Default::default()
        };
        assert!(Tool::Adb.resolve(&cfg, &paths).is_err());
        assert!(Tool::Adb.find([PathBuf::from(".")].into_iter()).is_none());
    }
    #[cfg(unix)]
    #[test]
    fn manual_selection_checks_identity_and_preserves_saved_fields() {
        use crate::{Action, library::read, work};
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths {
            state: dir.path().join("state.json"),
            config: dir.path().join("settings.json"),
        };
        fs::write(&paths.config, r#"{"count":7}"#).unwrap();
        let tool = dir.path().join("Тест adb");
        fs::write(
            &tool,
            "#!/bin/sh\necho 'Android Debug Bridge version 1.0.41'\n",
        )
        .unwrap();
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o700)).unwrap();
        let job = Job::default();
        let cfg = Settings {
            ffprobe_path: Some(tool.clone()),
            ..Default::default()
        };
        assert!(
            work(
                &job,
                Action::SetTool(Tool::Probe, Some(tool.clone())),
                cfg.clone(),
                &paths
            )
            .is_err()
        );
        work(
            &job,
            Action::SetTool(Tool::Adb, Some(tool.clone())),
            cfg,
            &paths,
        )
        .unwrap();
        let saved: Settings = read(&paths.config).unwrap();
        assert_eq!(saved.count, 7);
        assert_eq!(saved.adb_path, Some(tool));
        assert_eq!(saved.ffprobe_path, None);
    }
}
