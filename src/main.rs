#![cfg_attr(windows, windows_subsystem = "windows")]
#[macro_use]
mod i18n;
use i18n::{Language, Message};
mod adb;
mod browser;
mod library;
mod process;
#[cfg(test)]
mod tests;
mod tools;
mod ui;
use anyhow::{Context, Result, ensure};
use library::*;
use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use tools::Tool;

#[derive(Default)]
struct Progress {
    file: String,
    index: usize,
    count: usize,
    base: u64,
    total: u64,
    size: u64,
    sent: u64,
    rate: f64,
    sample: Option<Instant>,
}
impl Progress {
    fn remaining(&self) -> u64 {
        self.total.saturating_sub(self.base + self.sent)
    }
    fn rate(&self) -> Option<f64> {
        self.sample
            .filter(|t| t.elapsed() < Duration::from_secs(3) && self.rate > 0.)
            .map(|_| self.rate)
    }
}
#[derive(Default)]
struct View {
    tools: Vec<tools::Status>,
    status: Message,
    listing: Option<browser::Listing>,
    log: VecDeque<Message>,
    devices: Vec<adb::Device>,
    progress: Progress,
    history: History,
    found: usize,
    used: usize,
    source: String,
    config: Option<Settings>,
    failed: bool,
}
#[derive(Clone, Default)]
struct Job {
    view: Arc<Mutex<View>>,
    stop: Arc<AtomicBool>,
}
impl Job {
    fn check(&self) -> Result<()> {
        ensure!(!self.stop.load(Ordering::Relaxed), "cancelled");
        Ok(())
    }
    fn status(&self, s: impl Into<Message>) {
        self.view.lock().unwrap().status = s.into()
    }
    fn log(&self, s: impl Into<Message>) {
        let mut v = self.view.lock().unwrap();
        if v.log.len() >= 500 {
            v.log.pop_front();
        }
        v.log.push_back(s.into());
    }
    fn start_file(&self, name: &str, index: usize, count: usize, base: u64, total: u64, size: u64) {
        let mut v = self.view.lock().unwrap();
        v.status = "sending".into();
        v.progress = Progress {
            file: name.into(),
            index,
            count,
            base,
            total,
            size,
            ..Default::default()
        };
    }
    fn bytes(&self, sent: u64, last: &mut (Instant, u64)) {
        let mut v = self.view.lock().unwrap();
        let p = &mut v.progress;
        p.sent = sent;
        let secs = last.0.elapsed().as_secs_f64();
        if secs >= 0.25 {
            p.rate = (sent - last.1) as f64 / secs;
            p.sample = Some(Instant::now());
            *last = (Instant::now(), sent);
        }
        if sent == p.size {
            v.status = "waiting".into();
        }
    }
    fn verified(&self, index: usize, done: u64) {
        let mut v = self.view.lock().unwrap();
        let p = &mut v.progress;
        p.index = index;
        p.base = done;
        p.sent = 0;
        p.size = 0;
        p.sample = None;
    }
}
enum Action {
    Scan,
    Probe,
    Refresh,
    Pair(u16, String),
    Connect,
    Send(String, bool),
    Recover(String),
    Save,
    Import(PathBuf),
    Tools,
    SetTool(Tool, Option<PathBuf>),
    #[cfg(windows)]
    Install(Tool),
    Browse(String, String, Option<String>),
    Language(Language),
}
struct Paths {
    state: PathBuf,
    config: PathBuf,
}
impl Paths {
    fn new() -> Result<Self> {
        let dirs =
            directories::ProjectDirs::from("", "BRT", "RandomCartoons").context("data_dir")?;
        let exe = std::env::current_exe()?;
        let portable = exe.with_file_name("portable.flag").is_file();
        let config = if portable {
            exe.with_file_name("data")
        } else {
            dirs.config_dir().to_owned()
        };
        let data = if portable {
            config.clone()
        } else {
            dirs.state_dir().unwrap_or(dirs.data_local_dir()).into()
        };
        Ok(Self {
            config: config.join("settings.json"),
            state: data.join("state.json"),
        })
    }
}
fn work(job: &Job, action: Action, mut cfg: Settings, paths: &Paths) -> Result<()> {
    match action {
        Action::Browse(serial, path, new) => {
            job.status(if new.is_some() { "creating" } else { "loading" });
            let adb = adb::Adb {
                job,
                serial: &serial,
                tool: &Tool::Adb.resolve(&cfg, paths)?,
            };
            let listing = adb.list(&path, new.as_deref())?;
            if let Some(name) = new {
                job.log(msg!("created", name));
            }
            job.view.lock().unwrap().listing = Some(listing);
            return Ok(());
        }
        Action::Language(language) => {
            let mut saved: Settings = read(&paths.config)?;
            saved.language = language;
            atomic(&paths.config, &saved)?;
            return Ok(());
        }
        Action::Refresh | Action::Connect | Action::Pair(..) => {
            let tool = Tool::Adb.resolve(&cfg, paths)?;
            job.status("checking_device");
            job.view.lock().unwrap().devices.clear();
            if let Action::Pair(port, code) = action {
                adb::connect(job, &tool, &cfg, Some((port, code)))?;
                job.log("paired");
            } else if matches!(action, Action::Connect) {
                adb::connect(job, &tool, &cfg, None)?;
            }
            let devices = adb::devices(job, &tool)?;
            job.log(msg!("devices", devices.len()));
            job.view.lock().unwrap().devices = devices;
            return Ok(());
        }
        Action::Tools => return tools::inspect(job, &cfg, paths),
        #[cfg(windows)]
        Action::Install(tool) => {
            tool.install(job, paths)?;
            return work(job, Action::SetTool(tool, None), cfg, paths);
        }
        Action::SetTool(tool, path) => {
            if let Some(p) = &path {
                tool.version(job, p)?;
            }
            let mut saved: Settings = read(&paths.config)?;
            *tool.setting(&mut saved) = path.clone();
            atomic(&paths.config, &saved)?;
            *tool.setting(&mut cfg) = path;
            let mut view = job.view.lock().unwrap();
            view.config = Some(cfg.clone());
            view.tools.clear();
            if tool == Tool::Adb {
                view.devices.clear();
                view.listing = None;
            }
            drop(view);
            return tools::inspect(job, &cfg, paths);
        }
        Action::Save => {
            atomic(&paths.config, &cfg)?;
            job.log("saved");
            return Ok(());
        }
        Action::Import(dir) => {
            let (mut new, h) = import(&dir)?;
            new.language = cfg.language;
            new.adb_path = cfg.adb_path;
            new.ffprobe_path = cfg.ffprobe_path;
            if adb::destination(&new.destination).is_err() {
                new.destination = Settings::default().destination;
                job.log("legacy_path")
            }
            if let Some(h) = h {
                let mut st = State::load(&paths.state)?;
                let key = root(&new.source)?;
                ensure!(
                    st.pending.is_none() && !st.libraries.contains_key(&key),
                    "history_exists"
                );
                st.libraries.insert(key, h);
                st.save(&paths.state)?;
            }
            job.view.lock().unwrap().config = Some(new);
            job.log("imported");
            return Ok(());
        }
        Action::Recover(serial) => {
            let a = adb::Adb {
                job,
                serial: &serial,
                tool: &Tool::Adb.resolve(&cfg, paths)?,
            };
            job.status("pending_check");
            a.transfer(&cfg, &[], String::new(), &paths.state, false, true)?;
            job.view.lock().unwrap().found = 0;
            return Ok(());
        }
        _ => {}
    }
    job.status("scanning");
    job.view.lock().unwrap().found = 0;
    let base = root(&cfg.source)?;
    let all = scan(&base, job)?;
    let summary = || -> Result<()> {
        let state = State::load(&paths.state)?;
        let history = state.libraries.get(&base).cloned().unwrap_or_default();
        let used = all.iter().filter(|v| history.used.contains(&v.id)).count();
        let mut v = job.view.lock().unwrap();
        v.source = cfg.source.clone();
        v.found = all.len();
        v.used = used;
        v.history = history;
        Ok(())
    };
    summary()?;
    job.log(msg!("video_count", all.len()));
    match action {
        Action::Send(serial, clean) => {
            let tool = Tool::Adb.resolve(&cfg, paths)?;
            job.status("storage_check");
            ensure!(
                adb::devices(job, &tool)?
                    .iter()
                    .any(|d| d.serial == serial && d.status == "device" && d.wifi == cfg.wifi),
                "device_missing"
            );
            let a = adb::Adb {
                job,
                serial: &serial,
                tool: &tool,
            };
            a.transfer(&cfg, &all, base.clone(), &paths.state, clean, false)?;
            summary()?;
        }
        Action::Probe => {
            let probe = Tool::Probe.resolve(&cfg, paths)?;
            Tool::Probe.version(job, probe.as_ref())?;
            let mut issues = 0;
            for (i, v) in all.iter().enumerate() {
                job.check()?;
                job.status(msg!("checking", (i + 1), all.len(), v.id));
                match process::probe(job, &probe, v) {
                    Ok(()) => job.log(msg!("metadata_ok", v.id)),
                    Err(e) => {
                        job.check()?;
                        issues += 1;
                        job.log(msg!("review", v.id).caused(&e));
                    }
                }
            }
            job.log(msg!("checked", all.len(), issues));
        }
        _ => {}
    }
    Ok(())
}
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        centered: cfg!(windows),
        viewport: eframe::egui::ViewportBuilder::default()
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../packaging/icon.png"))
                    .expect("Valid embedded icon"),
            )
            .with_inner_size([780., 650.])
            .with_min_inner_size([560., 500.]),
        ..Default::default()
    };
    eframe::run_native(
        "BRT™ RandomCartoons",
        options,
        Box::new(|_| Ok(Box::new(ui::App::new()?))),
    )
}
