use super::*;
use eframe::egui::{self, Color32, RichText};
fn picker(title: &str, file: bool) -> Result<Option<PathBuf>> {
    #[cfg(windows)]
    {
        let dialog = rfd::FileDialog::new().set_title(title);
        Ok(if file {
            dialog.add_filter("EXE", &["exe"]).pick_file()
        } else {
            dialog.pick_folder()
        })
    }
    #[cfg(not(windows))]
    {
        let out = process::command("kdialog")
            .args([
                "--title",
                title,
                if file {
                    "--getopenfilename"
                } else {
                    "--getexistingdirectory"
                },
            ])
            .output()
            .or_else(|_| {
                process::command("zenity")
                    .args(["--title", title, "--file-selection"])
                    .args((!file).then_some("--directory"))
                    .output()
            })
            .context("folder_dialog")?;
        Ok(out
            .status
            .success()
            .then(|| PathBuf::from(String::from_utf8_lossy(&out.stdout).trim_end_matches('\n'))))
    }
}
pub struct App {
    paths: Arc<Paths>,
    cfg: Settings,
    job: Job,
    worker: Option<std::thread::JoinHandle<()>>,
    browser_open: bool,
    new_folder: String,
    tab: usize,
    initial_check: bool,
    #[cfg(windows)]
    accepted: bool,
    serial: String,
    clean: bool,
    code: String,
    pair_port: u16,
    _lock: std::fs::File,
}
impl App {
    fn choose_local(&self, v: &mut View, key: &str) -> Option<PathBuf> {
        match picker(self.cfg.language.t(key), key == "select_tool") {
            Ok(selected) => selected,
            Err(e) => {
                v.status = Message::error(&e);
                v.failed = true;
                None
            }
        }
    }
    pub fn new() -> Result<Self> {
        let paths = Arc::new(Paths::new()?);
        std::fs::create_dir_all(paths.state.parent().unwrap())?;
        let lock = std::fs::File::create(paths.state.with_extension("lock"))?;
        lock.try_lock().context(Language::default().t("lock"))?;
        let job = Job::default();
        job.status("ready");
        let cfg = read(&paths.config).unwrap_or_else(|e| {
            job.log(msg!("settings_error").caused(&e));
            Settings::default()
        });
        let first_run = !paths.config.exists();
        let mut app = Self {
            paths,
            cfg,
            job,
            worker: None,
            browser_open: false,
            new_folder: String::new(),
            tab: 0,
            initial_check: first_run,
            #[cfg(windows)]
            accepted: false,
            serial: String::new(),
            clean: false,
            code: String::new(),
            pair_port: 0,
            _lock: lock,
        };
        app.launch(Action::Tools);
        Ok(app)
    }
    fn launch(&mut self, action: Action) {
        let job = self.job.clone();
        let paths = self.paths.clone();
        let cfg = self.cfg.clone();
        if matches!(
            action,
            Action::Connect | Action::Pair(..) | Action::SetTool(Tool::Adb, _)
        ) {
            self.serial.clear();
        }
        #[cfg(windows)]
        if matches!(action, Action::Install(Tool::Adb)) {
            self.serial.clear();
        }
        job.stop.store(false, Ordering::Relaxed);
        {
            let mut v = job.view.lock().unwrap();
            v.progress = Progress::default();
            v.failed = false;
            v.status = "starting".into();
        }
        if matches!(action, Action::Send(..) | Action::Import(..)) {
            self.clean = false;
        }
        self.worker = Some(std::thread::spawn(move || {
            match work(&job, action, cfg, &paths) {
                Ok(()) => {
                    let mut view = job.view.lock().unwrap();
                    view.status = if view.status.key == "checking_tools" {
                        if view.tools.iter().any(|s| s.result.is_err()) {
                            "tools_pending"
                        } else {
                            "tools_ready"
                        }
                    } else {
                        "done"
                    }
                    .into();
                }
                Err(e) => {
                    let file = job.view.lock().unwrap().progress.file.clone();
                    if !file.is_empty() {
                        job.log(file);
                    }
                    job.log(msg!("stopped").caused(&e));
                    let mut v = job.view.lock().unwrap();
                    v.failed = true;
                    v.status = Message::error(&e);
                }
            }
        }));
    }
    fn manager(&mut self, ui: &mut egui::Ui, v: &mut View, action: &mut Option<Action>) {
        let l = self.cfg.language;
        ui.horizontal_wrapped(|ui| {
            if ui.button(l.t("tools")).clicked() {
                *action = Some(Action::Tools);
            }
            ui.label(l.t("tool_hint"));
        });
        #[cfg(not(windows))]
        ui.label(l.t("linux_tools"));
        for tool in tools::ALL {
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.strong(if tool == Tool::Adb { "ADB" } else { "ffprobe" });
                ui.label(l.t(if tool == Tool::Adb {
                    "for_transfer"
                } else {
                    "for_metadata"
                }));
                if let Some(status) = v.tools.iter().find(|s| s.tool == tool) {
                    match &status.result {
                        Ok(version) => {
                            ui.strong(version);
                        }
                        Err(e) => {
                            ui.colored_label(ui.visuals().error_fg_color, e.render(l));
                        }
                    }
                }
            });
            if let Some(p) = v
                .tools
                .iter()
                .find(|s| s.tool == tool)
                .and_then(|s| s.path.as_ref())
            {
                ui.label(p.display().to_string());
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button(l.t("select_tool")).clicked()
                    && let Some(p) = self.choose_local(v, "select_tool")
                {
                    *action = Some(Action::SetTool(tool, Some(p)));
                }
                if tool.setting(&mut self.cfg).is_some() && ui.button(l.t("auto_tool")).clicked() {
                    *action = Some(Action::SetTool(tool, None));
                }
            });
            #[cfg(windows)]
            if !v.tools.iter().any(|s| s.tool == tool && s.result.is_ok()) {
                let pkg = tool.package();
                ui.horizontal_wrapped(|ui| {
                    ui.hyperlink_to(pkg.label, pkg.terms);
                    if tool == Tool::Adb {
                        ui.checkbox(&mut self.accepted, l.t("sdk_accept"));
                    }
                    if ui
                        .add_enabled(
                            tool != Tool::Adb || self.accepted,
                            egui::Button::new(l.t("install_tool")),
                        )
                        .clicked()
                    {
                        *action = Some(Action::Install(tool));
                    }
                });
            }
        }
    }
    fn transfer(&mut self, ui: &mut egui::Ui, v: &mut View, action: &mut Option<Action>) {
        let l = self.cfg.language;
        ui.horizontal(|ui| {
            ui.strong(l.t("library"));
            ui.add(
                egui::TextEdit::singleline(&mut self.cfg.source)
                    .desired_width((ui.available_width() - 175.).max(100.)),
            );
            if ui.button(l.t("browse")).clicked()
                && let Some(p) = self.choose_local(v, "open_folder")
            {
                self.cfg.source = p.to_string_lossy().into();
            }
            if ui.button(l.t("scan")).clicked() {
                *action = Some(Action::Scan);
            }
        });
        ui.horizontal_wrapped(|ui| {
            if self.cfg.source == v.source && v.found > 0 {
                for (label, val) in [
                    (l.t("found"), v.found),
                    (l.t("used"), v.used),
                    (l.t("available"), v.found - v.used),
                    (l.t("cycle"), v.history.cycle as usize),
                ] {
                    ui.label(format!("{label}  {val}"));
                    ui.separator();
                }
            } else {
                ui.weak(l.t("scan_hint"));
            }
            if ui
                .button(l.t("check"))
                .on_hover_text(l.t("check_hint"))
                .clicked()
            {
                *action = Some(Action::Probe);
            }
        });
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.strong("Android");
            if ui
                .selectable_value(&mut self.cfg.wifi, false, "USB")
                .changed()
                || ui
                    .selectable_value(&mut self.cfg.wifi, true, "Wi-Fi")
                    .changed()
            {
                self.serial.clear();
            }
            if ui.button(l.t("refresh")).clicked() {
                *action = Some(Action::Refresh);
            }
            egui::ComboBox::from_id_salt("devices")
                .width(250.)
                .selected_text(if self.serial.is_empty() {
                    l.t("select_device")
                } else {
                    &self.serial
                })
                .show_ui(ui, |ui| {
                    for d in v.devices.iter().filter(|d| d.wifi == self.cfg.wifi) {
                        ui.add_enabled_ui(d.status == "device", |ui| {
                            ui.selectable_value(
                                &mut self.serial,
                                d.serial.clone(),
                                format!(
                                    "{} · {}",
                                    d.serial,
                                    l.t(match d.status.as_str() {
                                        "offline" => "offline",
                                        "unauthorized" => "unauthorized",
                                        "device" => "device",
                                        _ => "unavailable",
                                    })
                                ),
                            );
                        });
                    }
                });
        });
        if self.cfg.wifi {
            ui.horizontal_wrapped(|ui| {
                ui.label("IP");
                ui.add(egui::TextEdit::singleline(&mut self.cfg.host).desired_width(170.));
                ui.label(l.t("port"));
                ui.add(egui::DragValue::new(&mut self.cfg.port));
                if ui.button(l.t("connect")).clicked() {
                    *action = Some(Action::Connect);
                }
            });
            ui.collapsing(l.t("wireless"), |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(l.t("pair_port"));
                    ui.add(egui::DragValue::new(&mut self.pair_port));
                    ui.label(l.t("code"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.code)
                            .password(true)
                            .desired_width(95.),
                    );
                    if ui.button(l.t("pair")).clicked() {
                        *action =
                            Some(Action::Pair(self.pair_port, std::mem::take(&mut self.code)));
                    }
                });
            });
        }
        let ready = v
            .devices
            .iter()
            .any(|d| d.serial == self.serial && d.status == "device" && d.wifi == self.cfg.wifi);
        ui.horizontal(|ui| {
            ui.label(l.t("destination"));
            ui.add(
                egui::TextEdit::singleline(&mut self.cfg.destination)
                    .desired_width((ui.available_width() - 132.).max(95.)),
            );
            let browse = ui
                .add_enabled(ready, egui::Button::new(format!("      {}", l.t("browse"))))
                .on_hover_text(l.t("open_hint"));
            folder_icon(ui, browse.rect);
            if browse.clicked() {
                self.browser_open = true;
                v.listing = None;
                self.new_folder.clear();
                *action = Some(Action::Browse(
                    self.serial.clone(),
                    browser::INTERNAL.into(),
                    None,
                ));
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(l.t("videos"));
            ui.add(egui::DragValue::new(&mut self.cfg.count).range(1..=usize::MAX));
            ui.checkbox(&mut self.cfg.verify, l.t("verify"));
            ui.checkbox(&mut self.clean, l.t("clean"))
                .on_hover_text(l.t("clean_hint"));
        });
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    ready,
                    egui::Button::new(
                        RichText::new(format!("  {}  ", l.t("send")))
                            .strong()
                            .color(Color32::WHITE),
                    )
                    .fill(Color32::from_rgb(27, 103, 145)),
                )
                .clicked()
            {
                *action = Some(Action::Send(self.serial.clone(), self.clean));
            }
            if ui
                .add_enabled(ready, egui::Button::new(l.t("recover")))
                .clicked()
            {
                *action = Some(Action::Recover(self.serial.clone()));
            }
            if ui.button(l.t("save")).clicked() {
                *action = Some(Action::Save);
            }
        });
    }
}
fn progress(ui: &mut egui::Ui, p: &Progress, l: Language) {
    if p.count == 0 {
        return;
    }
    ui.strong(&p.file);
    let bar = |ui: &mut egui::Ui, done: u64, total: u64, label: &str| {
        ui.add(
            egui::ProgressBar::new(done as f32 / total.max(1) as f32)
                .text(format!("{label}    {done} / {total} {}", l.t("bytes"))),
        );
    };
    if p.size > 0 {
        bar(ui, p.sent, p.size, l.t("sent"));
    }
    bar(ui, p.base, p.total, l.t("verified"));
    let speed = if let Some(rate) = p.rate().filter(|_| p.remaining() > 0 && p.sent < p.size) {
        msg!(
            "speed",
            format!("{:.2}", rate / 1048576.),
            format!("{:.0}", p.remaining() as f64 / rate)
        )
        .render(l)
    } else {
        l.t("unknown_speed").to_owned()
    };
    ui.label(format!(
        "{}   ·   {speed}",
        msg!("progress", p.index, p.count, p.remaining()).render(l)
    ));
}
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.worker.as_ref().is_some_and(|w| w.is_finished())
            && self.worker.take().unwrap().join().is_err()
        {
            self.job.status("worker");
        }
        let busy = self.worker.is_some();
        if busy {
            ctx.request_repaint_after(Duration::from_millis(80));
            if ctx.input(|i| i.viewport().close_requested()) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.job.stop.store(true, Ordering::Relaxed);
            }
        }
        let shared = self.job.view.clone();
        let mut v = shared.lock().unwrap();
        if self.initial_check && !busy {
            self.initial_check = false;
            if v.tools.iter().any(|s| s.result.is_err()) {
                self.tab = 3;
            }
        }
        if let Some(cfg) = v.config.take() {
            self.cfg = cfg;
        }
        let l = self.cfg.language;
        let mut action = None;
        let panel = egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(18));
        panel.show(ctx, |ui| {
            if self.browser_open {
                ui.disable();
            }
            ui.spacing_mut().item_spacing = egui::vec2(10., 9.);
            ui.spacing_mut().interact_size.y = 26.;
            ui.horizontal_wrapped(|ui| {
                ui.heading(RichText::new("BRT™ RandomCartoons").strong());
                ui.weak(env!("CARGO_PKG_VERSION"));
                for (n, title) in [
                    l.t("transfer"),
                    l.t("history"),
                    l.t("settings"),
                    l.t("manager"),
                ]
                .iter()
                .enumerate()
                {
                    ui.selectable_value(&mut self.tab, n, *title);
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().id_salt("body").show(ui, |ui| {
                ui.add_enabled_ui(!busy, |ui| match self.tab {
                    3 => self.manager(ui, &mut v, &mut action),
                    0 => self.transfer(ui, &mut v, &mut action),
                    1 => {
                        ui.heading(format!("{} {}", l.t("cycle"), v.history.cycle));
                        ui.label(&v.source);
                        ui.label(l.t("history_hint"));
                        let history = egui::ScrollArea::vertical()
                            .max_height(240.)
                            .id_salt("history");
                        history.show(ui, |ui| {
                            for id in &v.history.used {
                                ui.label(id);
                            }
                        });
                    }
                    _ => {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(l.t("language"));
                            for lang in [Language::En, Language::Ru] {
                                if ui
                                    .selectable_value(&mut self.cfg.language, lang, lang.t("name"))
                                    .changed()
                                {
                                    action = Some(Action::Language(lang));
                                    ctx.request_repaint();
                                }
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label(l.t("theme"));
                            use egui::ThemePreference::*;
                            for (pref, key) in
                                [(System, "system"), (Light, "light"), (Dark, "dark")]
                            {
                                if ui
                                    .selectable_label(
                                        ctx.options(|o| o.theme_preference) == pref,
                                        l.t(key),
                                    )
                                    .clicked()
                                {
                                    ctx.set_theme(pref);
                                }
                            }

                            let mut zoom = ctx.zoom_factor();
                            if ui
                                .add(egui::Slider::new(&mut zoom, 0.8..=1.6).text(l.t("scale")))
                                .changed()
                            {
                                ctx.set_zoom_factor(zoom);
                            }
                        });
                        ui.label(format!(
                            "{}   {}",
                            l.t("settings"),
                            self.paths.config.display()
                        ));
                        ui.label(format!(
                            "{}   {}",
                            l.t("history"),
                            self.paths.state.display()
                        ));
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(l.t("tools")).clicked() {
                                self.tab = 3;
                                action = Some(Action::Tools);
                            }
                            if ui.button(l.t("import")).clicked()
                                && let Some(dir) = self.choose_local(&mut v, "import_folder")
                            {
                                action = Some(Action::Import(dir));
                            }
                            if ui.button(l.t("save")).clicked() {
                                action = Some(Action::Save);
                            }
                        });
                        ui.weak(l.t("appearance"));
                        ui.weak(l.t("privacy"));
                    }
                });
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    if busy {
                        ui.spinner();
                        if ui.button(l.t("cancel")).clicked() {
                            self.job.stop.store(true, Ordering::Relaxed);
                        }
                    }
                    if v.failed {
                        ui.colored_label(ui.visuals().error_fg_color, v.status.render(l));
                    } else {
                        ui.strong(v.status.render(l));
                    }
                });
                progress(ui, &v.progress, l);
                ui.separator();
                ui.horizontal(|ui| {
                    ui.strong(l.t("activity"));
                    ui.weak(l.t("recent"));
                    if ui.small_button(l.t("clear")).clicked() {
                        v.log.clear();
                    }
                });
                let activity = egui::ScrollArea::vertical().id_salt("activity");
                let height = ui.available_height().max(145.);
                activity
                    .max_height(height)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for line in &v.log {
                            ui.label(line.render(l));
                        }
                    });
            });
        });
        if self.browser_open {
            self.browser(ctx, &v, busy, &mut action);
        }
        drop(v);
        if let Some(a) = action {
            self.launch(a);
        }
    }
}

fn folder_icon(ui: &egui::Ui, rect: egui::Rect) {
    let origin = rect.left_center() + egui::vec2(4., -5.);
    let color = ui.visuals().text_color();
    let paint = ui.painter();
    for (dy, w, h) in [(0., 7., 4.), (2., 15., 9.)] {
        paint.rect_filled(
            egui::Rect::from_min_size(origin + egui::vec2(0., dy), egui::vec2(w, h)),
            1.5,
            color,
        );
    }
}
impl App {
    fn browser(&mut self, ctx: &egui::Context, v: &View, busy: bool, action: &mut Option<Action>) {
        let l = self.cfg.language;
        let mut open = true;
        let mut close = false;
        let mut request = None;
        let current = v.listing.as_ref();
        let path = current.map_or(browser::INTERNAL, |a| &a.path);
        egui::Window::new(l.t("browser"))
            .id(egui::Id::new("remote_browser"))
            .open(&mut open)
            .collapsible(false)
            .default_width(510.)
            .default_pos(egui::pos2(52., 45.))
            .vscroll(true)
            .show(ctx, |ui| {
                ui.spacing_mut().interact_size.y = 26.;
                ui.add_enabled_ui(!busy, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for (key, place) in [
                            ("internal", "/sdcard"),
                            ("movies", "/sdcard/Movies"),
                            ("downloads", "/sdcard/Download"),
                        ] {
                            if ui.button(l.t(key)).clicked() {
                                request = Some((place.to_owned(), None));
                            }
                        }
                        if let Some(list) = current {
                            for vol in &list.volumes {
                                if ui.button(vol.trim_start_matches("/storage/")).clicked() {
                                    request = Some((vol.clone(), None));
                                }
                            }
                        }
                    });
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        let parent = browser::parent(path);
                        if ui
                            .add_enabled(parent.is_some(), egui::Button::new(l.t("up")))
                            .clicked()
                            && let Some(p) = parent
                        {
                            request = Some((p.into(), None));
                        }
                        if ui.button(l.t("refresh")).clicked() {
                            request = Some((path.into(), None));
                        }
                        for (i, p) in browser::crumbs(path).iter().enumerate() {
                            let text = if i == 0 {
                                *p
                            } else {
                                ui.label("/");
                                p.rsplit('/').next().unwrap()
                            };
                            if ui.push_id(p, |ui| ui.link(text)).inner.clicked() {
                                request = Some((p.to_string(), None));
                            }
                        }
                    });
                    if let Some(list) = current {
                        ui.weak(match list.free {
                            Some(n) => {
                                msg!("free", format!("{:.2}", n as f64 / 1073741824.)).render(l)
                            }
                            None => l.t("no_space_info").to_owned(),
                        });
                        let rows = egui::ScrollArea::vertical()
                            .id_salt(path)
                            .max_height(210.)
                            .auto_shrink([false, false]);
                        rows.show(ui, |ui| {
                            if list.folders.is_empty() {
                                ui.weak(l.t("empty"));
                            }
                            for name in &list.folders {
                                let (rect, button) = ui.allocate_exact_size(
                                    egui::vec2(ui.available_width(), 26.),
                                    egui::Sense::click(),
                                );
                                if button.hovered() {
                                    ui.painter().rect_filled(
                                        rect,
                                        3.,
                                        ui.visuals().widgets.hovered.weak_bg_fill,
                                    );
                                }
                                folder_icon(ui, rect);
                                let label = rect.left_center() + egui::vec2(25., 0.);
                                ui.painter()
                                    .with_clip_rect(rect.intersect(ui.clip_rect()))
                                    .text(
                                        label,
                                        egui::Align2::LEFT_CENTER,
                                        name,
                                        egui::TextStyle::Button.resolve(ui.style()),
                                        ui.visuals().text_color(),
                                    );
                                let button = button.on_hover_text(name);
                                if button.clicked() {
                                    request = Some((format!("{path}/{name}"), None));
                                }
                            }
                        });
                        ui.separator();
                        ui.horizontal_wrapped(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.new_folder)
                                    .hint_text(l.t("new_folder"))
                                    .desired_width(220.),
                            );
                            if ui
                                .add_enabled(
                                    !self.new_folder.is_empty(),
                                    egui::Button::new(l.t("create")),
                                )
                                .clicked()
                            {
                                request = Some((path.into(), Some(self.new_folder.clone())));
                            }
                        });
                    }
                });
                if busy {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(v.status.render(l));
                    });
                }
                if v.failed {
                    ui.colored_label(ui.visuals().error_fg_color, v.status.render(l));
                }
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(
                            !busy && !v.failed && current.is_some(),
                            egui::Button::new(l.t("choose")),
                        )
                        .clicked()
                    {
                        self.cfg.destination = path.into();
                        self.clean = false;
                        close = true;
                    }
                    if ui.button(l.t("cancel")).clicked() {
                        close = true;
                    }
                });
            });
        if close || !open {
            self.browser_open = false;
            if busy {
                self.job.stop.store(true, Ordering::Relaxed);
            }
        } else if let Some((path, new)) = request {
            self.new_folder.clear();
            *action = Some(Action::Browse(self.serial.clone(), path, new));
        }
    }
}
