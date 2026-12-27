use super::*;
use std::fs;

pub(crate) struct Package {
    pub label: &'static str,
    pub terms: &'static str,
    url: &'static str,
    bytes: u64,
    digest: &'static str,
    directory: &'static str,
    pub(super) binary: &'static str,
}

impl Tool {
    pub fn package(self) -> Package {
        match self {
            Self::Adb => Package {
                label: "Google Platform-Tools 37.0.4 · 8 MB",
                terms: "https://developer.android.com/studio/terms",
                url: "https://dl.google.com/android/repository/platform-tools_r37.0.4-win.zip",
                bytes: 8186951,
                digest: "03970b47fa3fa4115287c1ed1a47226bbee4d7af467abf42b31ddcdbac02722a",
                directory: "google-37.0.4",
                binary: "platform-tools/adb.exe",
            },
            Self::Probe => Package {
                label: "Gyan FFmpeg Essentials 9.1 · GPLv3 · 119 MB",
                terms: "https://www.gyan.dev/ffmpeg/builds/#about-these-builds",
                url: "https://www.gyan.dev/ffmpeg/builds/packages/ffmpeg-9.1-essentials_build.zip",
                bytes: 119467219,
                digest: "b9bbbb3acece000cbeec994f856649354e52c773807841e78908374b24d658fd",
                directory: "gyan-9.1",
                binary: "ffmpeg-9.1-essentials_build/bin/ffprobe.exe",
            },
        }
    }
    pub(super) fn managed(self, paths: &Paths) -> PathBuf {
        paths
            .state
            .with_file_name("tools")
            .join(self.package().directory)
    }
    pub fn install(self, job: &Job, paths: &Paths) -> Result<()> {
        let pkg = self.package();
        let dest = self.managed(paths);
        if dest.exists() {
            return self
                .version(job, &dest.join(pkg.binary))
                .map(|_| ())
                .context(msg!("repair", dest.display()));
        }
        let root = dest.parent().unwrap();
        fs::create_dir_all(root)?;
        let tmp = tempfile::tempdir_in(root)?;
        let archive = tmp.path().join("package.zip");
        let stage = tmp.path().join("stage");
        fs::create_dir(&stage)?;
        let system =
            PathBuf::from(std::env::var_os("SystemRoot").context("data_dir")?).join("System32");
        ensure!(system.is_absolute(), "data_dir");
        job.status(msg!("downloading", pkg.label));
        let mut curl = process::command(
            system
                .join("curl.exe")
                .to_str()
                .context("folder_encoding")?,
        );
        curl.args([
            "-q",
            "--fail",
            "--silent",
            "--show-error",
            "--proto",
            "=https",
            "--connect-timeout",
            "20",
            "--max-filesize",
            "150000000",
            "--output",
        ])
        .arg(&archive)
        .arg(pkg.url);
        let progress = || {
            if let Ok(meta) = fs::File::open(&archive).and_then(|f| f.metadata()) {
                job.status(msg!(
                    "download_progress",
                    pkg.label,
                    meta.len().saturating_mul(100) / pkg.bytes
                ));
            }
        };
        if process::monitor(job, curl, None, 600, progress).is_err() {
            job.check()?;
            anyhow::bail!("download_failed")
        }
        job.status("checking_hash");
        verify_archive(&archive, pkg.digest)?;
        job.status("unpacking");
        let mut tar = process::command(system.join("tar.exe").to_str().context("folder_encoding")?);
        tar.arg("-xf").arg(&archive).arg("-C").arg(&stage);
        if self == Self::Probe {
            tar.args([pkg.binary, "ffmpeg-9.1-essentials_build/LICENSE"]);
        }
        if process::run(job, tar, None, 180).is_err() {
            job.check()?;
            anyhow::bail!("unpack_failed")
        }
        self.version(job, &stage.join(pkg.binary))
            .context("invalid_tool")?;
        job.check()?;
        fs::rename(stage, dest)?;
        Ok(())
    }
}
