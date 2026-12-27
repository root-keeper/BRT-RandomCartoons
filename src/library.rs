use crate::Job;
use anyhow::{Context, Result, ensure};
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub adb_path: Option<PathBuf>,
    pub ffprobe_path: Option<PathBuf>,
    pub language: crate::Language,
    #[serde(alias = "source_dir")]
    pub source: String,
    pub destination: String,
    pub count: usize,
    pub verify: bool,
    pub wifi: bool,
    pub host: String,
    pub port: u16,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Default::default(),
            adb_path: None,
            ffprobe_path: None,
            source: String::new(),
            destination: "/sdcard/Movies/RandomCartoons".into(),
            count: 20,
            verify: false,
            wifi: false,
            host: String::new(),
            port: 5555,
        }
    }
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct History {
    pub cycle: u64,
    pub used: BTreeSet<String>,
}
impl Default for History {
    fn default() -> Self {
        Self {
            cycle: 1,
            used: Default::default(),
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Batch {
    pub folder: String,
    pub files: BTreeMap<String, String>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Pending {
    pub key: String,
    pub root: String,
    pub history: History,
    pub batch: Batch,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct State {
    pub libraries: BTreeMap<String, History>,
    pub previous: BTreeMap<String, Batch>,
    pub pending: Option<Pending>,
}
pub fn atomic(path: &Path, value: &impl Serialize) -> Result<()> {
    let parent = path.parent().context("data_dir")?;
    fs::create_dir_all(parent)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    tmp.write_all(&serde_json::to_vec_pretty(value)?)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    #[cfg(unix)]
    fs::File::open(parent)?.sync_all()?;
    Ok(())
}
pub fn read<T: serde::de::DeserializeOwned + Default>(path: &Path) -> Result<T> {
    if !path.try_exists()? {
        return Ok(T::default());
    }
    serde_json::from_slice(&fs::read(path)?).context("json")
}
impl State {
    pub fn load(path: &Path) -> Result<Self> {
        let backup = path.with_extension("bak");
        ensure!(path.try_exists()? || !backup.try_exists()?, "state_missing");
        let s: Self = read(path).context("state_check")?;
        ensure!(s.libraries.values().all(|h| h.cycle > 0), "invalid_cycle");
        Ok(s)
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        if path.try_exists()? {
            atomic(&path.with_extension("bak"), &Self::load(path)?)?;
        }
        atomic(path, self)
    }
}
pub struct Video {
    pub path: PathBuf,
    pub id: String,
    pub size: u64,
}
pub fn root(src: &str) -> Result<String> {
    ensure!(
        !src.trim().is_empty() && Path::new(src).is_dir(),
        "library_missing"
    );
    fs::canonicalize(src)?
        .into_os_string()
        .into_string()
        .map_err(|_| anyhow::anyhow!("folder_encoding"))
}
pub fn scan(base: &str, job: &Job) -> Result<Vec<Video>> {
    let mut files = vec![];
    for item in walkdir::WalkDir::new(base).follow_links(false) {
        job.check()?;
        let entry = item.context("scan_failed")?;
        let p = entry.path();
        if !entry.file_type().is_file()
            || !["mp4", "mkv", "avi", "mov", "webm", "m4v"]
                .iter()
                .any(|e| p.extension().is_some_and(|x| x.eq_ignore_ascii_case(e)))
        {
            continue;
        }
        let rel = p
            .strip_prefix(base)?
            .to_str()
            .context("file_encoding")?
            .replace(std::path::MAIN_SEPARATOR, "/");
        let size = entry.metadata()?.len();
        files.push(Video {
            path: p.into(),
            id: format!("{rel}|{size}"),
            size,
        });
    }
    ensure!(!files.is_empty(), "no_videos");
    Ok(files)
}
pub fn select<'a>(all: &'a [Video], h: &History, n: usize) -> Result<(Vec<&'a Video>, History)> {
    ensure!(n > 0 && n <= all.len(), msg!("range", all.len()));
    let (mut fresh, mut old): (Vec<_>, Vec<_>) = all.iter().partition(|v| !h.used.contains(&v.id));
    fresh.shuffle(&mut rand::rng());
    let mut next = h.clone();
    if fresh.len() < n {
        old.shuffle(&mut rand::rng());
        next.cycle = next.cycle.checked_add(1).context("cycle_overflow")?;
        next.used = old
            .iter()
            .take(n - fresh.len())
            .map(|v| v.id.clone())
            .collect();
        fresh.extend(old);
    } else {
        next.used.extend(fresh.iter().take(n).map(|v| v.id.clone()));
    }
    fresh.truncate(n);
    Ok((fresh, next))
}
pub fn import(dir: &Path) -> Result<(Settings, Option<History>)> {
    #[derive(Deserialize, Default)]
    struct Legacy {
        #[serde(alias = "source")]
        source_dir: String,
        android: Option<Android>,
        selection: Option<Selection>,
        history_file: Option<String>,
    }
    #[derive(Deserialize)]
    struct Android {
        host: Option<String>,
        port: Option<u16>,
        #[serde(alias = "destination")]
        destination_dir: Option<String>,
    }
    #[derive(Deserialize)]
    struct Selection {
        #[serde(alias = "default_count")]
        count: Option<usize>,
    }
    let y = fs::read_to_string(dir.join("config.yaml"))?;
    ensure!(y.len() < 1024 * 1024, "large_config");
    let legacy: Legacy = serde_saphyr::from_str(&y).map_err(|_| anyhow::anyhow!("yaml"))?;
    let mut cfg = Settings {
        source: dir
            .join(legacy.source_dir)
            .to_str()
            .context("source_invalid")?
            .into(),
        ..Default::default()
    };
    if let Some(a) = legacy.android {
        cfg.host = a.host.unwrap_or_default();
        cfg.wifi = !cfg.host.is_empty();
        cfg.port = a.port.unwrap_or(5555);
        if let Some(d) = a.destination_dir {
            cfg.destination = d.trim_end_matches('/').into()
        }
    }
    cfg.count = legacy.selection.and_then(|s| s.count).unwrap_or(20);
    let file = legacy.history_file.unwrap_or("history.json".into());
    ensure!(
        Path::new(&file).file_name() == Some(file.as_ref()),
        "history_copy"
    );
    let file = dir.join(file);
    let history = if file.try_exists()? {
        let h: History = read(&file)?;
        ensure!(h.cycle > 0, "history_cycle");
        Some(h)
    } else {
        None
    };
    Ok((cfg, history))
}
