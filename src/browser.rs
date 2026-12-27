//! Android shared-storage navigation. No file mutation commands are exposed.
use crate::adb::{Adb, component, folder_ok, quote};
use anyhow::{Context, Result, ensure};

pub const INTERNAL: &str = "/sdcard";
pub const DEFAULT: &str = "/sdcard/Movies/RandomCartoons";
const EXTERNAL: &str = "/storage/";

#[derive(Default)]
pub struct Listing {
    pub path: String,
    pub volumes: Vec<String>,
    pub folders: Vec<String>,
    pub free: Option<u64>,
}

fn volume(id: &str) -> bool {
    let sizes: Vec<_> = id.split('-').map(str::len).collect();
    (sizes == [4, 4] || sizes == [8, 4, 4, 4, 12])
        && id.bytes().all(|c| c == b'-' || c.is_ascii_hexdigit())
}

pub fn root(path: &str) -> Result<&str> {
    if path == INTERNAL || path.starts_with("/sdcard/") {
        return Ok(INTERNAL);
    }
    let id = path
        .strip_prefix(EXTERNAL)
        .and_then(|p| p.split('/').next())
        .filter(|v| volume(v))
        .context("invalid_path")?;
    Ok(&path[..EXTERNAL.len() + id.len()])
}
fn allowed(name: &str) -> bool {
    component(name)
        && !name.eq_ignore_ascii_case("Android")
        && !folder_ok(&name.to_ascii_uppercase())
}
pub fn destination(input: &str) -> Result<String> {
    let raw = input.trim_end_matches('/');
    let path = if raw == "/storage/emulated/0" {
        INTERNAL.into()
    } else if let Some(tail) = raw.strip_prefix("/storage/emulated/0/") {
        format!("{INTERNAL}/{tail}")
    } else {
        raw.to_owned()
    };
    let base = root(&path)?;
    ensure!(
        path.len() <= 3000 && (base == path || path[base.len() + 1..].split('/').all(allowed)),
        "invalid_path"
    );
    Ok(path)
}
pub fn parent(path: &str) -> Option<&str> {
    if path == root(path).ok()? {
        None
    } else {
        path.rsplit_once('/').map(|x| x.0)
    }
}
pub fn crumbs(path: &str) -> Vec<&str> {
    let mut paths = vec![path];
    while let Some(p) = parent(paths.last().unwrap()) {
        paths.push(p);
    }
    paths.reverse();
    paths
}

// Check every ancestor on every operation. /sdcard itself is an Android alias.
pub fn guard(path: &str) -> Result<String> {
    let path = destination(path)?;
    let mut script = String::new();
    for dir in crumbs(&path) {
        if dir != INTERNAL {
            script += &format!("test ! -L {} && ", quote(dir));
        }
    }
    Ok(script)
}

pub fn capacity(text: &str) -> Option<u64> {
    let mut lines = text.lines();
    let header: Vec<_> = lines.next()?.split_whitespace().collect();
    if !matches!(header.get(1)?, &"1K-blocks" | &"1024-blocks")
        || !matches!(header.get(3)?, &"Available" | &"Avail" | &"Free")
    {
        return None;
    }
    let mut row = lines.next()?.split_whitespace();
    let blocks = row.nth(1)?.parse::<u64>().ok()?;
    let used = row.next()?.parse::<u64>().ok()?;
    let free = row.next()?.parse::<u64>().ok()?;
    if lines.next().is_some() || used > blocks || free > blocks {
        return None;
    }
    free.checked_mul(1024)
}

impl Adb<'_> {
    pub fn list(&self, path: &str, new: Option<&str>) -> Result<Listing> {
        let path = destination(path)?;
        let prefix = format!("{}cd {} && ", guard(&path)?, quote(&path));
        if let Some(name) = new {
            ensure!(allowed(name), "invalid_name");
            destination(&format!("{path}/{name}"))?;
            let created = self.sh(&format!(
                "{prefix}mkdir {} && echo created",
                quote(&format!("./{name}"))
            ))?;
            ensure!(created.trim() == "created", "create_failed");
        }
        // NUL records keep spaces, quotes and line breaks unambiguous. A missing
        // trailer indicates truncation or a command that did not finish.
        let data = self.sh(&format!(
            r#"{prefix}test -r . && test -x . && {{
 for d in ./*; do
   if test -d "$d" && test ! -L "$d"; then printf 'D%s\000' "${{d#./}}"; fi
 done
 for d in /storage/*; do
   if test -d "$d" && test ! -L "$d" && test -r "$d" && test -x "$d"; then printf 'V%s\000' "${{d##*/}}"; fi
 done
 printf '\000END\000'
 df -k . 2>/dev/null || :
}}"#
        ))?;
        let (records, df) = data.split_once("\0END\0").context("listing_failed")?;
        let mut folders = vec![];
        let mut volumes = vec![];
        for record in records.split_terminator('\0') {
            if let Some(name) = record.strip_prefix('D').filter(|s| allowed(s)) {
                folders.push(name.to_owned())
            }
            if let Some(id) = record.strip_prefix('V').filter(|s| volume(s)) {
                volumes.push(format!("{EXTERNAL}{id}"))
            }
        }
        folders.sort();
        volumes.sort();
        let free = capacity(df);
        self.job.check()?;
        Ok(Listing {
            path,
            folders,
            volumes,
            free,
        })
    }
}
