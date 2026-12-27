use crate::{Job, library::*, process::*};
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
    time::Instant,
};

#[derive(Clone, Debug)]
pub struct Device {
    pub serial: String,
    pub status: String,
    pub wifi: bool,
}
pub fn parse_devices(text: &str) -> Vec<Device> {
    text.lines()
        .filter_map(|line| {
            let mut p = line.split_whitespace();
            let serial = p.next()?;
            let status = p.next()?;
            if serial.starts_with(['-', '*']) || serial == "List" {
                return None;
            }
            Some(Device {
                serial: serial.into(),
                status: status.into(),
                wifi: serial.contains(':') || serial.contains("_adb-tls-connect"),
            })
        })
        .collect()
}
pub fn devices(job: &Job, tool: &str) -> Result<Vec<Device>> {
    let mut c = command(tool);
    c.args(["devices", "-l"]);
    Ok(parse_devices(&run(job, c, None, 20)?.0))
}
pub fn connect(job: &Job, tool: &str, cfg: &Settings, pair: Option<(u16, String)>) -> Result<()> {
    let host = cfg.host.parse::<std::net::IpAddr>().context("ip")?;
    let port = pair.as_ref().map_or(cfg.port, |p| p.0);
    ensure!(port > 0, "invalid_port");
    let mut c = command(tool);
    c.arg(if pair.is_some() { "pair" } else { "connect" })
        .arg(std::net::SocketAddr::new(host, port).to_string());
    let expected = if let Some((_, code)) = pair {
        ensure!(
            code.len() == 6 && code.bytes().all(|b| b.is_ascii_digit()),
            "pair_code"
        );
        run(job, c, Some(pair_input(code)), 45)?
            .0
            .to_lowercase()
            .contains("successfully paired")
    } else {
        run(job, c, None, 30)?
            .0
            .lines()
            .any(|s| s.starts_with("connected to ") || s.starts_with("already connected to "))
    };
    ensure!(expected, "not_connected");
    Ok(())
}
pub use crate::browser::destination;
pub(crate) fn component(s: &str) -> bool {
    !s.is_empty()
        && s.trim() == s
        && !s.starts_with('.')
        && !s.ends_with('.')
        && s.len() <= 240
        && !s
            .chars()
            .any(|c| c.is_control() || "/\\:*?\"<>|".contains(c))
}
pub(crate) fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\"'\"'"))
}
pub(crate) fn folder_ok(s: &str) -> bool {
    s.len() == 36 && s.starts_with("BRT-") && s[4..].bytes().all(|b| b.is_ascii_hexdigit())
}
fn filename(i: usize, path: &Path) -> Result<String> {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .context("invalid_file")?;
    let result = format!("{i:05}-{name}");
    ensure!(component(&result), msg!("unsupported_name", name));
    Ok(result)
}
fn space(text: &str, needed: u64) -> Result<()> {
    let available = crate::browser::capacity(text).context("df")?;
    ensure!(
        available >= needed,
        msg!("low", needed, available, (needed - available))
    );
    Ok(())
}
pub struct Adb<'a> {
    pub job: &'a Job,
    pub serial: &'a str,
    pub tool: &'a str,
}
impl Adb<'_> {
    fn shell(&self, script: &str, feed: Option<Feed>) -> Result<(String, String)> {
        let mut c = command(self.tool);
        c.args(["-s", self.serial, "shell", "-T", script]);
        run(
            self.job,
            c,
            feed,
            if script.contains("cat >") {
                7200
            } else if script.contains("sha256sum") {
                1800
            } else {
                30
            },
        )
    }
    pub(crate) fn sh(&self, s: &str) -> Result<String> {
        Ok(self.shell(s, None)?.0)
    }
    fn enter(&self, dest: &str) -> Result<String> {
        let guard = crate::browser::guard(dest)?;
        let prepare = if dest == crate::browser::DEFAULT {
            "mkdir -p"
        } else {
            "test -d"
        };
        self.sh(&format!("{guard}{prepare} {} && echo ready", quote(dest)))
            .and_then(|s| {
                ensure!(s.trim() == "ready", "invalid_dest");
                Ok(())
            })?;
        Ok(format!("{guard}cd {} && ", quote(dest)))
    }
    fn cleanup(&self, prefix: &str, batch: &Batch) -> Result<()> {
        ensure!(folder_ok(&batch.folder), "invalid_batch");
        self.job.status("checking_cleanup");
        let dir = quote(&batch.folder);
        for (name, hash) in &batch.files {
            ensure!(
                component(name) && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()),
                "cleanup_invalid"
            );
            let file = quote(&format!("{}/{name}", batch.folder));
            let output = self.sh(&format!("{prefix}test ! -L {dir} && test ! -L {file} && test -f {file} && \
                 digest=$(sha256sum < {file}) && test \"${{digest%% *}}\" = {hash} && rm {file} && echo removed"))?;
            ensure!(output.trim() == "removed", "cleanup_failed");
            self.job.log(msg!("removed", name));
        }
        self.sh(&format!("{prefix}rmdir {dir}"))?;
        Ok(())
    }
    fn publish(&self, prefix: &str, st: &mut State, path: &Path, clean: bool) -> Result<()> {
        let p = st.pending.clone().context("no_pending")?;
        ensure!(folder_ok(&p.batch.folder), "invalid_record");
        let dir = quote(&p.batch.folder);
        let stage = quote(&format!(".{}.part", p.batch.folder));
        let answer = self.sh(&format!(
            "{prefix}test ! -L {dir} && test ! -L {stage} && \
             if test -d {stage} && test ! -e {dir}; then \
             mv {stage} {dir} && echo published; \
             elif test -d {dir} && test ! -e {stage}; then echo published; else exit 1; fi"
        ))?;
        ensure!(answer.trim() == "published", "rename_failed");
        st.libraries.insert(p.root, p.history);
        let previous = st.previous.insert(p.key, p.batch);
        st.pending = None;
        st.save(path)?;
        self.job.log("published");
        if clean
            && let Some(old) = previous
            && let Err(e) = self.cleanup(prefix, &old)
        {
            self.job.log(msg!("cleanup_partial").caused(&e));
        }
        Ok(())
    }
    pub fn transfer(
        &self,
        cfg: &Settings,
        all: &[Video],
        root: String,
        path: &Path,
        clean: bool,
        recover: bool,
    ) -> Result<()> {
        let dest = destination(&cfg.destination)?;
        let key = format!("{}|{dest}", self.serial);
        let mut st = State::load(path)?;

        if let Some(p) = &st.pending {
            ensure!(recover && p.key == key, "pending");
            ensure!(folder_ok(&p.batch.folder), "invalid_pending");
            let prefix = self.enter(&dest)?;
            let dir = &p.batch.folder;
            for (name, digest) in &p.batch.files {
                ensure!(component(name), "pending_file");
                let file = quote(name);
                let out = self.sh(&format!("{prefix}test ! -L {dir} && test ! -L .{dir}.part && \
                     {{ cd {dir} 2>/dev/null || cd .{dir}.part; }} && test ! -L {file} && sha256sum < {file}"))?;
                ensure!(
                    out.split_whitespace().next() == Some(digest),
                    "pending_changed"
                );
            }
            return self.publish(&prefix, &mut st, path, false);
        }
        ensure!(!recover, "no_pending");
        let h = st.libraries.get(&root).cloned().unwrap_or_default();
        let (selected, history) = select(all, &h, cfg.count)?;
        let total = selected
            .iter()
            .try_fold(0u64, |sum, v| sum.checked_add(v.size))
            .context("large_batch")?;
        let needed = total
            .checked_add(4096 * selected.len() as u64 + 1048576)
            .context("overflow")?;
        for (i, v) in selected.iter().enumerate() {
            filename(i + 1, &v.path)?;
            ensure!(v.size > 0, msg!("empty_video", v.id));
        }
        let prefix = self.enter(&dest)?;
        space(&self.sh(&format!("{prefix}df -k ."))?, needed)?;
        let folder = format!("BRT-{:032x}", rand::random::<u128>());
        let stage = format!(".{folder}.part");
        let ready = self.sh(&format!(
            "{prefix}mkdir {stage}.test && mv {stage}.test {stage} && test -d {stage} && echo ready"
        ))?;
        ensure!(ready.trim() == "ready", "rename_unsupported");
        self.job.log(msg!("staging", stage));
        let mut batch = Batch {
            folder,
            files: Default::default(),
        };
        let mut done = 0;
        for (i, v) in selected.iter().enumerate() {
            self.job.check()?;
            let name = filename(i + 1, &v.path)?;
            self.job
                .start_file(&name, i, selected.len(), done, total, v.size);
            let mut source = File::open(&v.path)?;
            ensure!(source.metadata()?.len() == v.size, "source_changed");
            let file = quote(&format!("{stage}/{name}"));
            let job = self.job.clone();
            let size = v.size;
            let feed: Feed = Box::new(move |mut pipe| {
                let mut hash = Sha256::new();
                let mut buf = vec![0u8; 128 * 1024];
                let mut sent = 0;
                let mut last = (Instant::now(), 0);
                loop {
                    job.check()?;
                    let n = source.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    ensure!(sent + n as u64 <= size, "grew");
                    pipe.write_all(&buf[..n])?;
                    hash.update(&buf[..n]);
                    sent += n as u64;
                    job.bytes(sent, &mut last);
                }
                ensure!(sent == size, "short_read");
                Ok(format!("{:x}", hash.finalize()))
            });
            let guard = format!("{prefix}test ! -L {stage} && test ! -L {file} && ");
            let (out, hash) = self.shell(
                &format!("{guard}set -C && cat > {file} && wc -c < {file}"),
                Some(feed),
            )?;
            ensure!(out.trim().parse::<u64>()? == v.size, "mismatch");
            if cfg.verify {
                self.job.status("verifying");
                let out = self.sh(&format!("{guard}sha256sum < {file}"))?;
                ensure!(
                    out.split_whitespace().next() == Some(&hash),
                    "hash_mismatch"
                );
            }
            batch.files.insert(name.clone(), hash);
            done += size;
            self.job.verified(i + 1, done);
            self.job.log(msg!("verified_file", name));
        }
        self.job.check()?;
        st.pending = Some(Pending {
            key,
            root,
            history,
            batch,
        });
        st.save(path)?;
        self.job.status("publishing");
        self.publish(&prefix, &mut st, path, clean)
    }
}
