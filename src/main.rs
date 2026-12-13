#![windows_subsystem = "windows"]

mod backup;
mod edge;
mod services;
mod startup;
mod sys;
mod theme;
mod tweaks;

use backup::Backup;
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, Frame, Layout, Margin, Rect, RichText, ScrollArea, Sense,
    Stroke, StrokeKind, Ui, pos2, vec2,
};
use services::{CATALOG, GROUPS, Risk, Start};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::os::windows::process::CommandExt;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;
use theme::*;
use tweaks::TWEAKS;

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Overview,
    Services,
    Tweaks,
    Edge,
    Startup,
    Undo,
}

const TABS: &[(Tab, &str)] = &[
    (Tab::Overview, "Genel bakış"),
    (Tab::Services, "Servisler"),
    (Tab::Tweaks, "İnce ayarlar"),
    (Tab::Edge, "Edge"),
    (Tab::Startup, "Başlangıç"),
    (Tab::Undo, "Geri al"),
];

#[derive(Clone)]
enum Change {
    Service(String, Start),
    Tweak(usize, bool),
    Startup(String, bool),
}

enum Msg {
    Tweaks(Vec<bool>),
    Startup(Vec<startup::Item>),
    Status(String),
    Edge(edge::Info),
    Done { ok: String, errors: Vec<String> },
}

struct App {
    snap: Arc<Mutex<sys::Snapshot>>,
    wake: mpsc::Sender<()>,
    tx: mpsc::Sender<Msg>,
    rx: mpsc::Receiver<Msg>,
    tab: Tab,
    pending: BTreeMap<String, Change>,
    tweaks: Option<Vec<bool>>,
    startup: Option<Vec<startup::Item>>,
    backup: Backup,
    busy: Option<String>,
    note: Option<(String, bool)>,
    restore_point: bool,
    titlebar: bool,
    edge: Option<edge::Info>,
    block_edge: bool,
    confirm_edge: bool,
    advanced: bool,
    block_webview: bool,
    confirm_webview: bool,
}

const NO_WINDOW: u32 = 0x0800_0000;

impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        theme::install(&cc.egui_ctx);
        let snap = Arc::new(Mutex::new(sys::Snapshot::default()));
        let (wake, wake_rx) = mpsc::channel::<()>();
        {
            let snap = snap.clone();
            let ctx = cc.egui_ctx.clone();
            std::thread::spawn(move || {
                loop {
                    let s = sys::sample();
                    *snap.lock().unwrap() = s;
                    ctx.request_repaint();
                    if let Err(mpsc::RecvTimeoutError::Disconnected) = wake_rx.recv_timeout(Duration::from_secs(2)) {
                        break;
                    }
                }
            });
        }
        let (tx, rx) = mpsc::channel();
        let app = App {
            snap,
            wake,
            tx,
            rx,
            tab: Tab::Overview,
            pending: BTreeMap::new(),
            tweaks: None,
            startup: None,
            backup: Backup::load(),
            busy: None,
            note: None,
            restore_point: true,
            titlebar: false,
            edge: None,
            block_edge: true,
            confirm_edge: false,
            advanced: false,
            block_webview: true,
            confirm_webview: false,
        };
        app.reload(&cc.egui_ctx);
        app
    }

    fn reload(&self, ctx: &egui::Context) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Edge(edge::info()));
            let _ = tx.send(Msg::Startup(startup::list()));
            ctx.request_repaint();
            let _ = tx.send(Msg::Tweaks(tweaks::states()));
            ctx.request_repaint();
        });
    }

    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Tweaks(t) => self.tweaks = Some(t),
                Msg::Startup(s) => self.startup = Some(s),
                Msg::Status(s) => self.busy = Some(s),
                Msg::Edge(e) => self.edge = Some(e),
                Msg::Done { ok, errors } => {
                    self.busy = None;
                    self.backup = Backup::load();
                    self.note = Some(if errors.is_empty() {
                        (ok, false)
                    } else {
                        (format!("{} işlem başarısız: {}", errors.len(), errors.join("; ")), true)
                    });
                    let _ = self.wake.send(());
                    self.reload(ctx);
                }
            }
        }
    }

    fn stage(&mut self, key: String, change: Change, same_as_current: bool) {
        self.note = None;
        if same_as_current {
            self.pending.remove(&key);
        } else {
            self.pending.insert(key, change);
        }
    }

    fn savings(&self, snap: &sys::Snapshot) -> u64 {
        let mut pids = HashSet::new();
        let mut total = 0;
        for c in self.pending.values() {
            match c {
                Change::Service(name, to) if matches!(to, Start::Manual | Start::Disabled) => {
                    let pid = match snap.services.get(name.as_str()) {
                        Some(st) if st.running => st.pid,
                        Some(_) => 0,
                        None => snap.others.iter().find(|o| &o.name == name).map_or(0, |o| o.pid),
                    };
                    if pid != 0 && pids.insert(pid) {
                        total += snap.pid_ws.get(&pid).copied().unwrap_or(0);
                    }
                }
                Change::Startup(id, false) => {
                    if let Some(item) = self.startup.as_ref().and_then(|v| v.iter().find(|i| &i.id == id)) {
                        total += running_ws(snap, &item.exe);
                    }
                }
                _ => {}
            }
        }
        total
    }

    fn apply(&mut self, ctx: &egui::Context) {
        let changes: Vec<Change> = std::mem::take(&mut self.pending).into_values().collect();
        let items = self.startup.clone().unwrap_or_default();
        let restore = self.restore_point;
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        self.busy = Some("Hazırlanıyor".into());
        self.note = None;
        std::thread::spawn(move || {
            let mut errors = Vec::new();
            if restore {
                let _ = tx.send(Msg::Status("Geri yükleme noktası oluşturuluyor".into()));
                ctx.request_repaint();
                if let Err(e) = restore_point() {
                    errors.push(e);
                }
            }
            let _ = tx.send(Msg::Status("Uygulanıyor".into()));
            ctx.request_repaint();
            let (now, others) = services::query_all(&HashMap::new());
            let mut b = Backup::load();
            let mut applied = 0;
            for c in &changes {
                let res = match c {
                    Change::Service(name, to) => {
                        let was = now.get(name.as_str()).map(|s| s.start).or_else(|| others.iter().find(|o| &o.name == name).map(|o| o.start));
                        if let Some(start) = was {
                            b.services.entry(name.clone()).or_insert(start);
                        }
                        services::set(name, *to).map_err(|e| format!("{name}: {e}"))
                    }
                    Change::Tweak(i, on) => tweaks::set(&TWEAKS[*i], *on, &mut b).map_err(|e| format!("{}: {e}", TWEAKS[*i].title)),
                    Change::Startup(id, on) => match items.iter().find(|i| &i.id == id) {
                        Some(item) => {
                            b.startup.entry(id.clone()).or_insert(item.enabled);
                            startup::set(item, *on).map_err(|e| format!("{}: {e}", item.name))
                        }
                        None => Ok(()),
                    },
                };
                b.save();
                match res {
                    Ok(()) => applied += 1,
                    Err(e) => errors.push(e),
                }
            }
            let _ = tx.send(Msg::Done { ok: format!("{applied} değişiklik uygulandı."), errors });
            ctx.request_repaint();
        });
    }

    fn undo_all(&mut self, ctx: &egui::Context) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        self.pending.clear();
        self.busy = Some("Geri alınıyor".into());
        self.note = None;
        std::thread::spawn(move || {
            let b = Backup::load();
            let mut errors = Vec::new();
            for (name, start) in &b.services {
                if let Err(e) = services::set(name, *start) {
                    errors.push(format!("{name}: {e}"));
                }
            }
            for (id, old) in &b.regs {
                if let Err(e) = tweaks::restore_reg(id, *old) {
                    errors.push(e);
                }
            }
            for (id, old) in &b.strs {
                if let Err(e) = tweaks::restore_text(id, old.clone()) {
                    errors.push(e);
                }
            }
            for (path, was) in &b.tasks {
                if let Err(e) = tweaks::restore_task(path, *was) {
                    errors.push(e);
                }
            }
            let items = startup::list();
            for (id, was) in &b.startup {
                if let Some(item) = items.iter().find(|i| &i.id == id)
                    && let Err(e) = startup::set(item, *was)
                {
                    errors.push(format!("{}: {e}", item.name));
                }
            }
            if errors.is_empty() {
                Backup::default().save();
            }
            let _ = tx.send(Msg::Done { ok: "Her şey Zefir'den önceki haline döndü.".into(), errors });
            ctx.request_repaint();
        });
    }
}

fn restore_point() -> Result<(), String> {
    let out = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Checkpoint-Computer -Description 'Zefir' -RestorePointType MODIFY_SETTINGS -ErrorAction Stop",
        ])
        .creation_flags(NO_WINDOW)
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err("Geri yükleme noktası oluşturulamadı; C: sürücüsünde Sistem Koruması kapalı olabilir. Zefir'in kendi yedeği yine de alındı".into())
    }
}

fn running_ws(snap: &sys::Snapshot, exe: &str) -> u64 {
    if exe.is_empty() {
        return 0;
    }
    snap.groups.iter().find(|g| g.name.eq_ignore_ascii_case(exe)).map_or(0, |g| g.ws)
}

fn fmt(bytes: u64) -> String {
    let mb = bytes as f64 / sys::MB as f64;
    if mb >= 1000.0 {
        format!("{:.1} GB", mb / 1024.0).replace('.', ",")
    } else {
        format!("{} MB", mb.round() as u64)
    }
}

fn friendly(name: &str) -> &'static str {
    match name.to_lowercase().as_str() {
        "msmpeng" => "Microsoft Defender virüs koruması",
        "memory compression" => "Windows'un sıkıştırdığı bellek",
        "explorer" => "Dosya Gezgini, masaüstü ve görev çubuğu",
        "svchost" => "Windows servisleri",
        "dwm" => "Pencereleri ekrana çizen bileşen",
        "msedgewebview2" => "Uygulamaların içine gömülü Edge",
        "searchhost" => "Başlat araması",
        "startmenuexperiencehost" => "Başlat menüsü",
        "amdrsserv" => "AMD Adrenalin",
        "steamwebhelper" => "Steam arayüzü",
        "taskmgr" => "Görev Yöneticisi",
        "sihost" | "shellhost" => "Windows kabuğu",
        "registry" => "Kayıt defteri önbelleği",
        "system" => "Windows çekirdeği",
        "widgets" | "widgetservice" => "Widget panosu",
        "phoneexperiencehost" => "Telefon Bağlantısı",
        "zefir" => "Bu uygulama",
        _ => "",
    }
}

fn webview_user(exe: &str) -> String {
    match exe.to_lowercase().as_str() {
        "searchhost" => "Başlat araması".into(),
        "widgets" | "widgetboard" => "Widget'lar".into(),
        "epicgameslauncher" => "Epic Games Launcher".into(),
        "olk" => "Outlook".into(),
        "ms-teams" => "Teams".into(),
        "phoneexperiencehost" => "Telefon Bağlantısı".into(),
        "copilot" => "Copilot".into(),
        _ => exe.to_string(),
    }
}

fn start_idx(s: Start) -> usize {
    match s {
        Start::Auto | Start::Delayed => 0,
        Start::Manual => 1,
        Start::Disabled => 2,
    }
}

const START_OPTS: [Start; 3] = [Start::Auto, Start::Manual, Start::Disabled];

fn segmented(ui: &mut Ui, salt: &str, labels: &[&str], sel: usize, cur: usize) -> Option<usize> {
    let font = b(13.0);
    let widths: Vec<f32> =
        labels.iter().map(|l| ui.painter().layout_no_wrap(l.to_string(), font.clone(), BONE).size().x + 22.0).collect();
    let h = 26.0;
    let (rect, _) = ui.allocate_exact_size(vec2(widths.iter().sum(), h), Sense::hover());
    let mut x = rect.left();
    let mut clicked = None;
    for (i, l) in labels.iter().enumerate() {
        let r = Rect::from_min_size(pos2(x, rect.top()), vec2(widths[i], h));
        let resp = ui.interact(r, ui.make_persistent_id((salt, i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let p = ui.painter();
        let (fill, text) = if i == sel {
            (if sel != cur { AMBER } else { BONE }, INK)
        } else if resp.hovered() {
            (LINE, BONE)
        } else {
            (Color32::TRANSPARENT, MUTED)
        };
        p.rect_filled(r.shrink(2.0), CornerRadius::same(2), fill);
        p.text(r.center(), Align2::CENTER_CENTER, *l, font.clone(), text);
        if i == cur && i != sel {
            p.hline(r.shrink2(vec2(9.0, 0.0)).x_range(), r.bottom() - 4.0, Stroke::new(1.0, MUTED));
        }
        if resp.clicked() {
            clicked = Some(i);
        }
        x += widths[i];
    }
    ui.painter().rect_stroke(rect, CornerRadius::same(3), Stroke::new(1.0, LINE), StrokeKind::Inside);
    clicked
}

fn switch(ui: &mut Ui, on: bool, pending: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(40.0, 22.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let t = ui.ctx().animate_bool_with_time(resp.id, on, 0.12);
    let tone = if pending { AMBER } else { BONE };
    let p = ui.painter();
    let fill = if on { tone } else { Color32::TRANSPARENT };
    let edge = if on || pending { tone } else { MUTED };
    p.rect(rect, CornerRadius::same(11), fill, Stroke::new(1.5, edge), StrokeKind::Inside);
    let x = egui::lerp(rect.left() + 11.0..=rect.right() - 11.0, t);
    p.circle_filled(pos2(x, rect.center().y), 6.5, if on { INK } else { edge });
    resp.clicked()
}

fn primary(ui: &mut Ui, text: &str, enabled: bool) -> bool {
    let g = ui.painter().layout_no_wrap(text.to_string(), b(14.0), INK);
    let (rect, resp) = ui.allocate_exact_size(g.size() + vec2(28.0, 14.0), Sense::click());
    let resp = if enabled { resp.on_hover_cursor(CursorIcon::PointingHand) } else { resp };
    let fill = if !enabled {
        LINE
    } else if resp.hovered() {
        Color32::from_rgb(0xF6, 0xC2, 0x5C)
    } else {
        AMBER
    };
    ui.painter().rect_filled(rect, CornerRadius::same(3), fill);
    ui.painter().galley(rect.center() - g.size() / 2.0, g, if enabled { INK } else { MUTED });
    enabled && resp.clicked()
}

fn quiet(ui: &mut Ui, text: &str, enabled: bool) -> bool {
    ui.add_enabled(enabled, egui::Button::new(RichText::new(text).color(BONE)).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0, LINE)))
        .on_hover_cursor(CursorIcon::PointingHand)
        .clicked()
}

fn risk_tag(ui: &mut Ui, r: Risk) {
    let (t, c) = match r {
        Risk::Safe => ("güvenli", SAGE),
        Risk::Careful => ("dikkat", RISK),
    };
    ui.label(RichText::new(t).font(b(12.5)).color(c));
}

fn row(ui: &mut Ui, right_w: f32, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
    ui.add_space(10.0);
    ui.horizontal_top(|ui| {
        let left_w = (ui.available_width() - right_w - 24.0).max(220.0);
        ui.allocate_ui_with_layout(vec2(left_w, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(left_w);
            ui.spacing_mut().item_spacing.y = 3.0;
            left(ui);
        });
        ui.add_space(24.0);
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 26.0), Layout::right_to_left(Align::Center), right);
    });
    ui.add_space(10.0);
    let y = ui.cursor().top();
    ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0, LINE));
}

fn wrap(ui: &mut Ui, text: &str, color: Color32) {
    ui.add(egui::Label::new(RichText::new(text).color(color)).wrap());
}

fn section(ui: &mut Ui, title: &str, sub: &str) {
    ui.label(RichText::new(title).font(d(24.0)).color(BONE));
    if !sub.is_empty() {
        ui.add_space(2.0);
        wrap(ui, sub, MUTED);
    }
    ui.add_space(8.0);
}

fn strip(ui: &mut Ui, snap: &sys::Snapshot, saving: u64) {
    let total = snap.mem.total;
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, 34.0), Sense::hover());
    let (labels, _) = ui.allocate_exact_size(vec2(w, 40.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(2), SURFACE);
    if total == 0 {
        return;
    }
    let used = snap.mem.used();
    let px = |bytes: u64| bytes as f32 / total as f32 * w;

    let mut segs: Vec<(String, u64)> = Vec::new();
    let mut named = 0;
    for g in snap.groups.iter().take(6) {
        if named + g.ws > used {
            break;
        }
        named += g.ws;
        segs.push((g.name.clone(), g.ws));
    }
    segs.push(("diğer".into(), used - named));

    let hover = ui.ctx().pointer_hover_pos();
    let mut x = rect.left();
    let mut label_right = f32::MIN;
    for (i, (name, bytes)) in segs.iter().enumerate() {
        let sw = px(*bytes);
        let r = Rect::from_min_max(pos2(x, rect.top()), pos2((x + sw - 2.0).max(x), rect.bottom()));
        let last = i == segs.len() - 1;
        let color = if last { BONE.gamma_multiply(0.22) } else { BONE.gamma_multiply(0.92 - i as f32 * 0.11) };
        p.rect_filled(r, CornerRadius::ZERO, color);
        if hover.is_some_and(|h| r.contains(h)) {
            p.rect_stroke(r, CornerRadius::ZERO, Stroke::new(1.0, BONE), StrokeKind::Outside);
            egui::Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), ui.scope_id().with("striptip"), egui::PopupAnchor::Pointer)
                .show(|ui| {
                    ui.label(format!("{name}: {}", fmt(*bytes)));
                });
        }
        if sw > 74.0 && x > label_right {
            let a = p.text(pos2(x, labels.top() + 4.0), Align2::LEFT_TOP, name, b(12.5), BONE);
            let m = p.text(pos2(x, labels.top() + 21.0), Align2::LEFT_TOP, fmt(*bytes), d(13.0), MUTED);
            label_right = a.right().max(m.right()) + 8.0;
        }
        x += sw;
    }
    p.text(pos2(rect.right(), labels.top() + 4.0), Align2::RIGHT_TOP, "boş", b(12.5), BONE);
    p.text(pos2(rect.right(), labels.top() + 21.0), Align2::RIGHT_TOP, fmt(snap.mem.avail), d(13.0), MUTED);

    if saving > 0 {
        let end = rect.left() + px(used);
        let g = Rect::from_min_max(pos2((end - px(saving)).max(rect.left()), rect.top()), pos2(end, rect.bottom()));
        let clip = p.with_clip_rect(g);
        clip.rect_filled(g, CornerRadius::ZERO, INK.gamma_multiply(0.6));
        let mut hx = g.left() - g.height();
        while hx < g.right() {
            clip.line_segment([pos2(hx, g.bottom()), pos2(hx + g.height(), g.top())], Stroke::new(1.5, AMBER));
            hx += 6.0;
        }
        p.rect_stroke(g, CornerRadius::ZERO, Stroke::new(1.0, AMBER), StrokeKind::Inside);
        p.text(pos2(g.right(), rect.top() - 4.0), Align2::RIGHT_BOTTOM, format!("−{}", fmt(saving)), d(14.0), AMBER);
    }
}

impl App {
    fn overview(&mut self, ui: &mut Ui, snap: &sys::Snapshot) {
        let safe_services: Vec<&services::Entry> = CATALOG
            .iter()
            .filter(|e| e.risk == Risk::Safe)
            .filter(|e| snap.services.get(e.name).is_some_and(|s| start_idx(e.suggest) > start_idx(s.start)))
            .collect();
        let safe_tweaks: Vec<usize> = match &self.tweaks {
            Some(t) => (0..TWEAKS.len()).filter(|&i| TWEAKS[i].risk == Risk::Safe && !t[i]).collect(),
            None => Vec::new(),
        };
        let n = safe_services.len() + safe_tweaks.len();

        section(ui, "Bellek", "");
        Frame::NONE.fill(SURFACE).inner_margin(Margin::same(16)).corner_radius(3).show(ui, |ui| {
            ui.set_width(ui.available_width());
            if n == 0 {
                ui.label(RichText::new("Güvenli önerilerin hepsi uygulanmış.").font(d(17.0)));
                wrap(ui, "Daha fazlası için Servisler ve Başlangıç sekmelerinde \"dikkat\" işaretli satırlara bak; her birinde neyin kapanacağı yazıyor.", MUTED);
                return;
            }
            ui.label(RichText::new(format!("{n} güvenli öneri hazır")).font(d(17.0)));
            let names: Vec<&str> = safe_services.iter().map(|e| e.title).chain(safe_tweaks.iter().map(|&i| TWEAKS[i].title)).collect();
            wrap(ui, &names.join(", "), MUTED);
            ui.add_space(8.0);
            if primary(ui, "Güvenli önerileri seç", self.busy.is_none()) {
                for e in safe_services {
                    self.stage(format!("s:{}", e.name), Change::Service(e.name.to_string(), e.suggest), false);
                }
                for i in safe_tweaks {
                    self.stage(format!("t:{i}"), Change::Tweak(i, true), false);
                }
            }
        });

        ui.add_space(22.0);
        section(ui, "Belleği en çok kullananlar", "Aynı programın bütün süreçleri tek satırda toplanır.");
        let top = snap.groups.first().map_or(1, |g| g.ws.max(1));
        for g in snap.groups.iter().take(16) {
            row(
                ui,
                220.0,
                |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&g.name).color(BONE));
                        if g.count > 1 {
                            ui.label(RichText::new(format!("{} süreç", g.count)).font(b(12.5)).color(MUTED));
                        }
                    });
                    let f = friendly(&g.name);
                    if !f.is_empty() {
                        ui.label(RichText::new(f).font(b(12.5)).color(MUTED));
                    }
                },
                |ui| {
                    ui.label(RichText::new(fmt(g.ws)).font(d(16.0)));
                    let (r, _) = ui.allocate_exact_size(vec2(120.0, 4.0), Sense::hover());
                    ui.painter().rect_filled(r, CornerRadius::ZERO, LINE);
                    let fill = Rect::from_min_size(r.min, vec2(r.width() * g.ws as f32 / top as f32, r.height()));
                    ui.painter().rect_filled(fill, CornerRadius::ZERO, BONE.gamma_multiply(0.8));
                },
            );
        }
    }

    fn services_tab(&mut self, ui: &mut Ui, snap: &sys::Snapshot) {
        section(
            ui,
            "Servisler",
            "Burada yalnızca kapanınca neyin eksileceği bilinen servisler var. Güvenlik, güncelleme ve masaüstünün kendisine ait servisler listede yok.",
        );
        if snap.services.is_empty() {
            ui.label(RichText::new("Servisler okunuyor").color(MUTED));
            return;
        }
        for group in GROUPS {
            let entries: Vec<&services::Entry> =
                CATALOG.iter().filter(|e| e.group == *group && snap.services.contains_key(e.name)).collect();
            if entries.is_empty() {
                continue;
            }
            ui.add_space(18.0);
            ui.label(RichText::new(*group).font(d(17.0)).color(BONE));
            for e in entries {
                self.service_row(ui, e, snap);
            }
        }
        self.others(ui, snap);
    }

    fn service_row(&mut self, ui: &mut Ui, e: &services::Entry, snap: &sys::Snapshot) {
        let Some(st) = snap.services.get(e.name).copied() else { return };
        let key = format!("s:{}", e.name);
        let cur = start_idx(st.start);
        let sel = match self.pending.get(&key) {
            Some(Change::Service(_, to)) => start_idx(*to),
            _ => cur,
        };
        let mut clicked = None;
        row(
            ui,
            330.0,
            |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(e.title).color(BONE));
                    risk_tag(ui, e.risk);
                    if start_idx(e.suggest) != cur {
                        ui.label(RichText::new(format!("öneri: {}", e.suggest.label())).font(b(12.5)).color(MUTED));
                    }
                });
                wrap(ui, e.what, MUTED);
                if !e.loses.is_empty() {
                    wrap(ui, &format!("Kapanınca: {}", e.loses), MUTED);
                }
            },
            |ui| {
                clicked = segmented(ui, e.name, &["Otomatik", "Gerektiğinde", "Kapalı"], sel, cur);
                let mem = if st.running && st.pid != 0 {
                    fmt(snap.pid_ws.get(&st.pid).copied().unwrap_or(0))
                } else {
                    "durmuş".into()
                };
                ui.add_sized(vec2(70.0, 26.0), egui::Label::new(RichText::new(mem).font(d(14.0)).color(MUTED)));
            },
        );
        if let Some(i) = clicked {
            self.stage(key, Change::Service(e.name.to_string(), START_OPTS[i]), i == cur);
        }
    }

    fn others(&mut self, ui: &mut Ui, snap: &sys::Snapshot) {
        if snap.others.is_empty() {
            return;
        }
        ui.add_space(30.0);
        section(
            ui,
            "Diğer çalışan svchost servisleri",
            "Yukarıdaki listede olmayan, şu an çalışan bütün servisler. Kilitli olanlar Windows'un ya da bir donanımın çalışması için gerekli; Zefir onları değiştirmez. Açıklaması olmayanlar için ne bozulacağını bilmiyorsan dokunma.",
        );
        ui.checkbox(&mut self.advanced, "Açıklaması olmayanları da düzenlemek istiyorum");
        ui.add_space(4.0);
        for o in snap.others.clone() {
            let key = format!("s:{}", o.name);
            let cur = start_idx(o.start);
            let sel = match self.pending.get(&key) {
                Some(Change::Service(_, to)) => start_idx(*to),
                _ => cur,
            };
            let editable = self.advanced && !o.critical;
            let mut clicked = None;
            row(
                ui,
                330.0,
                |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&o.display).color(if o.critical { MUTED } else { BONE }));
                        let (t, c) = if o.critical { ("kilitli", MUTED) } else { ("açıklama yok", RISK) };
                        ui.label(RichText::new(t).font(b(12.5)).color(c));
                    });
                    ui.label(RichText::new(&o.name).font(b(12.5)).color(MUTED));
                },
                |ui| {
                    if editable {
                        clicked = segmented(ui, &o.name, &["Otomatik", "Gerektiğinde", "Kapalı"], sel, cur);
                    } else {
                        ui.add_sized(vec2(110.0, 26.0), egui::Label::new(RichText::new(o.start.label()).color(MUTED)));
                    }
                    let mem = fmt(snap.pid_ws.get(&o.pid).copied().unwrap_or(0));
                    ui.add_sized(vec2(70.0, 26.0), egui::Label::new(RichText::new(mem).font(d(14.0)).color(MUTED)));
                },
            );
            if let Some(i) = clicked {
                self.stage(key, Change::Service(o.name.clone(), START_OPTS[i]), i == cur);
            }
        }
    }

    fn edge_tab(&mut self, ui: &mut Ui, snap: &sys::Snapshot) {
        section(
            ui,
            "Microsoft Edge",
            "Edge tarayıcısı ve uygulamaların içine gömülü Edge (WebView2) ayrı ayrı kaldırılabilir. Biri kaldırılınca diğeri yerinde kalır.",
        );
        let Some(info) = self.edge.clone() else {
            ui.label(RichText::new("Edge okunuyor").color(MUTED));
            return;
        };
        let running = running_ws(snap, "msedge");
        let procs = snap.groups.iter().find(|g| g.name.eq_ignore_ascii_case("msedge")).map_or(0, |g| g.count);
        match &info.version {
            Some(v) => {
                ui.label(RichText::new(format!("Kurulu sürüm {v}")).font(d(17.0)));
                if procs > 0 {
                    ui.label(RichText::new(format!("Şu an {procs} süreçle çalışıyor, {} kullanıyor.", fmt(running))).color(MUTED));
                } else {
                    ui.label(RichText::new("Şu an çalışmıyor.").color(MUTED));
                }
            }
            None => {
                ui.label(RichText::new("Edge bu bilgisayarda kurulu değil.").font(d(17.0)));
                if info.blocked {
                    ui.label(RichText::new("Windows'un Edge'i yeniden kurması engellendi. Geri al sekmesinden kaldırabilirsin.").color(MUTED));
                }
            }
        }

        let entries: Vec<&services::Entry> =
            CATALOG.iter().filter(|e| e.group == services::EDGE_GROUP && snap.services.contains_key(e.name)).collect();
        if !entries.is_empty() {
            ui.add_space(18.0);
            ui.label(RichText::new("Edge servisleri").font(d(17.0)).color(BONE));
            for e in entries {
                self.service_row(ui, e, snap);
            }
        }

        if info.version.is_some() {
            ui.add_space(22.0);
            self.edge_remove_box(ui);
        }
        ui.add_space(22.0);
        self.webview_box(ui, &info, snap);
    }

    fn edge_remove_box(&mut self, ui: &mut Ui) {
        Frame::NONE.fill(SURFACE).inner_margin(Margin::same(16)).corner_radius(3).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Edge'i kaldır").font(d(17.0)));
            wrap(
                ui,
                "Edge tarayıcısı, kısayolları ve Başlat menüsü kaydı silinir; yer imlerin ve profilin diskte kalır. Bu işlem Geri al ile dönmez, istersen microsoft.com/edge adresinden yeniden kurabilirsin.",
                MUTED,
            );
            ui.add_space(6.0);
            let idle = self.busy.is_none();
            ui.add_enabled(idle, egui::Checkbox::new(&mut self.block_edge, "Windows Update'in Edge'i yeniden kurmasını engelle"));
            ui.add_space(8.0);
            if !self.confirm_edge {
                if primary(ui, "Edge'i kaldır", idle) {
                    self.confirm_edge = true;
                }
            } else {
                ui.label(RichText::new("Edge şimdi kaldırılacak. Emin misin?").color(RISK));
                ui.horizontal(|ui| {
                    if primary(ui, "Evet, Edge'i kaldır", idle) {
                        self.confirm_edge = false;
                        let ctx = ui.ctx().clone();
                        self.remove_edge(&ctx);
                    }
                    if quiet(ui, "Vazgeç", idle) {
                        self.confirm_edge = false;
                    }
                });
            }
        });
    }

    fn webview_box(&mut self, ui: &mut Ui, info: &edge::Info, snap: &sys::Snapshot) {
        let idle = self.busy.is_none();
        Frame::NONE.fill(SURFACE).inner_margin(Margin::same(16)).corner_radius(3).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let Some(v) = &info.webview else {
                ui.label(RichText::new("WebView2 kurulu değil").font(d(17.0)));
                let text = if info.webview_blocked {
                    "Windows'un onu yeniden kurması engelli. Bir uygulama açılmıyorsa ya da boş pencere gösteriyorsa yeniden kurabilirsin; engel de kaldırılır."
                } else {
                    "Bir uygulama açılmıyorsa ya da boş pencere gösteriyorsa yeniden kurabilirsin."
                };
                wrap(ui, text, MUTED);
                ui.add_space(8.0);
                if primary(ui, "WebView2'yi yeniden kur", idle) {
                    let ctx = ui.ctx().clone();
                    self.webview_job(&ctx, false);
                }
                return;
            };
            ui.label(RichText::new(format!("WebView2 {v}")).font(d(17.0)));
            let g = snap.groups.iter().find(|g| g.name.eq_ignore_ascii_case("msedgewebview2"));
            match g {
                Some(g) => wrap(ui, &format!("Şu an {} süreçle {} kullanıyor.", g.count, fmt(g.ws)), BONE),
                None => wrap(ui, "Şu an hiçbir uygulama kullanmıyor.", MUTED),
            }
            if !snap.webview_users.is_empty() {
                let names: Vec<String> = snap.webview_users.iter().map(|n| webview_user(n)).collect();
                wrap(ui, &format!("Şu an kullananlar: {}. Kaldırınca bunlar açılmaz ya da boş pencere gösterir.", names.join(", ")), RISK);
            }
            wrap(
                ui,
                "Widget'lar, Başlat araması, yeni Outlook, Teams ve bazı oyun başlatıcıları da WebView2 ile çalışır. Bir şey bozulursa buradan tek tıkla yeniden kurabilirsin.",
                MUTED,
            );
            ui.add_space(6.0);
            ui.add_enabled(idle, egui::Checkbox::new(&mut self.block_webview, "Windows'un WebView2'yi yeniden kurmasını engelle"));
            ui.add_space(8.0);
            if !self.confirm_webview {
                if primary(ui, "WebView2'yi kaldır", idle) {
                    self.confirm_webview = true;
                }
            } else {
                ui.label(RichText::new("WebView2 şimdi kaldırılacak; onu kullanan pencereler kapanır. Emin misin?").color(RISK));
                ui.horizontal(|ui| {
                    if primary(ui, "Evet, WebView2'yi kaldır", idle) {
                        self.confirm_webview = false;
                        let ctx = ui.ctx().clone();
                        self.webview_job(&ctx, true);
                    }
                    if quiet(ui, "Vazgeç", idle) {
                        self.confirm_webview = false;
                    }
                });
            }
        });
    }

    fn webview_job(&mut self, ctx: &egui::Context, remove: bool) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let block = self.block_webview;
        self.busy = Some(if remove { "WebView2 kaldırılıyor" } else { "WebView2 indirilip kuruluyor" }.into());
        self.note = None;
        std::thread::spawn(move || {
            let mut b = Backup::load();
            let res = if remove { edge::uninstall_webview(block, &mut b) } else { edge::reinstall_webview(&mut b) };
            b.save();
            let ok = if remove { "WebView2 kaldırıldı." } else { "WebView2 yeniden kuruldu." };
            let _ = tx.send(Msg::Done { ok: ok.into(), errors: res.err().into_iter().collect() });
            ctx.request_repaint();
        });
    }

    fn remove_edge(&mut self, ctx: &egui::Context) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let block = self.block_edge;
        self.busy = Some("Edge kaldırılıyor".into());
        self.note = None;
        std::thread::spawn(move || {
            let mut b = Backup::load();
            let res = edge::uninstall(block, &mut b);
            b.save();
            let errors = res.err().into_iter().collect();
            let _ = tx.send(Msg::Done { ok: "Edge kaldırıldı.".into(), errors });
            ctx.request_repaint();
        });
    }

    fn tweaks_tab(&mut self, ui: &mut Ui) {
        section(
            ui,
            "İnce ayarlar",
            "Grup ilkesi değerleri ve zamanlanmış görevler. Kapatınca önceki değerler geri yazılır. Bazıları oturumu kapatıp açınca etkinleşir.",
        );
        let Some(states) = self.tweaks.clone() else {
            ui.label(RichText::new("Ayarlar okunuyor").color(MUTED));
            return;
        };
        for (i, t) in TWEAKS.iter().enumerate() {
            let key = format!("t:{i}");
            let cur = states[i];
            let on = match self.pending.get(&key) {
                Some(Change::Tweak(_, on)) => *on,
                _ => cur,
            };
            let mut clicked = false;
            row(
                ui,
                60.0,
                |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(t.title).color(BONE));
                        risk_tag(ui, t.risk);
                    });
                    wrap(ui, t.what, MUTED);
                    if !t.loses.is_empty() {
                        wrap(ui, &format!("Açılınca kaybolan: {}", t.loses), MUTED);
                    }
                },
                |ui| clicked = switch(ui, on, on != cur),
            );
            if clicked {
                self.stage(key, Change::Tweak(i, !on), !on == cur);
            }
        }
    }

    fn startup_tab(&mut self, ui: &mut Ui, snap: &sys::Snapshot) {
        section(
            ui,
            "Başlangıç",
            "Windows açılınca kendiliğinden başlayan programlar. Kapatılan program bir sonraki açılışta başlamaz; şu an çalışan kopyası açık kalır.",
        );
        let Some(items) = self.startup.clone() else {
            ui.label(RichText::new("Liste okunuyor").color(MUTED));
            return;
        };
        if items.is_empty() {
            ui.label(RichText::new("Açılışta başlayan program yok.").color(MUTED));
            return;
        }
        for item in items {
            let key = format!("u:{}", item.id);
            let on = match self.pending.get(&key) {
                Some(Change::Startup(_, on)) => *on,
                _ => item.enabled,
            };
            let ws = running_ws(snap, &item.exe);
            let mut clicked = false;
            row(
                ui,
                150.0,
                |ui| {
                    ui.label(RichText::new(&item.name).color(if on { BONE } else { MUTED }));
                    ui.add(egui::Label::new(RichText::new(&item.command).font(b(12.5)).color(MUTED)).truncate());
                },
                |ui| {
                    clicked = switch(ui, on, on != item.enabled);
                    if ws > 0 {
                        ui.add_sized(vec2(80.0, 22.0), egui::Label::new(RichText::new(fmt(ws)).font(d(14.0)).color(MUTED)));
                    }
                },
            );
            if clicked {
                self.stage(key, Change::Startup(item.id.clone(), !on), !on == item.enabled);
            }
        }
    }

    fn undo_tab(&mut self, ui: &mut Ui) {
        section(
            ui,
            "Geri al",
            "Zefir bir ayara ilk dokunduğunda onun eski değerini kaydeder. Buradan hepsini tek seferde ilk hallerine döndürebilirsin.",
        );
        if self.backup.is_empty() {
            ui.label(RichText::new("Zefir henüz hiçbir ayarı değiştirmedi.").color(MUTED));
            return;
        }
        ui.label(RichText::new(format!("{} kayıtlı eski değer", self.backup.len())).font(d(17.0)));
        ui.add_space(6.0);
        for (name, start) in &self.backup.services {
            let title = CATALOG.iter().find(|e| e.name == name).map_or(name.as_str(), |e| e.title);
            ui.label(RichText::new(format!("{title}: {} olarak geri döner", start.label())).color(MUTED));
        }
        for path in self.backup.tasks.keys() {
            let short = path.rsplit('\\').next().unwrap_or(path);
            ui.label(RichText::new(format!("Görev {short}: eski haline döner")).color(MUTED));
        }
        let regs = self.backup.regs.len() + self.backup.strs.len();
        if regs > 0 {
            ui.label(RichText::new(format!("{regs} kayıt defteri değeri eski haline döner")).color(MUTED));
        }
        if !self.backup.startup.is_empty() {
            ui.label(RichText::new(format!("{} başlangıç programı eski haline döner", self.backup.startup.len())).color(MUTED));
        }
        ui.add_space(14.0);
        if primary(ui, "Hepsini eski haline getir", self.busy.is_none()) {
            let ctx = ui.ctx().clone();
            self.undo_all(&ctx);
        }
        ui.add_space(10.0);
        ui.label(
            RichText::new(format!("Yedek dosyası: {}", backup::dir().join("yedek.json").display())).font(b(12.5)).color(MUTED),
        );
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if !self.titlebar {
            self.titlebar = true;
            dark_titlebar();
        }
        self.poll(&ctx);
        ctx.request_repaint_after(Duration::from_secs(2));
        let snap = self.snap.lock().unwrap().clone();
        let saving = self.savings(&snap);

        egui::Panel::top("head")
            .frame(Frame::NONE.fill(INK).inner_margin(Margin { left: 28, right: 28, top: 20, bottom: 8 }))
            .show_separator_line(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Zefir").font(d(30.0)).color(BONE));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(format!("/ {}", fmt(snap.mem.total))).font(d(18.0)).color(MUTED));
                        ui.label(RichText::new(fmt(snap.mem.used())).font(d(26.0)).color(BONE));
                    });
                });
                ui.add_space(22.0);
                strip(ui, &snap, saving);
            });

        let show_bar = !self.pending.is_empty() || self.busy.is_some() || self.note.is_some();
        if show_bar {
            egui::Panel::bottom("bar")
                .frame(Frame::NONE.fill(SURFACE).inner_margin(Margin::symmetric(28, 12)))
                .show_separator_line(false)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if let Some(b) = &self.busy {
                            ui.add(egui::Spinner::new().color(AMBER));
                            ui.label(RichText::new(b).color(BONE));
                        } else if !self.pending.is_empty() {
                            let n = self.pending.len();
                            ui.label(RichText::new(format!("{n} değişiklik bekliyor")).font(d(17.0)));
                            if saving > 0 {
                                ui.label(RichText::new(format!("yaklaşık {} boşalır", fmt(saving))).color(AMBER));
                            }
                        } else if let Some((text, err)) = &self.note {
                            ui.add(egui::Label::new(RichText::new(text).color(if *err { RISK } else { SAGE })).truncate());
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let idle = self.busy.is_none();
                            if !self.pending.is_empty() {
                                if primary(ui, "Uygula", idle) {
                                    self.apply(&ctx);
                                }
                                if quiet(ui, "Vazgeç", idle) {
                                    self.pending.clear();
                                }
                                ui.add_enabled(
                                    idle,
                                    egui::Checkbox::new(&mut self.restore_point, "Önce geri yükleme noktası oluştur"),
                                );
                            } else if self.note.is_some() && idle && quiet(ui, "Tamam", true) {
                                self.note = None;
                            }
                        });
                    });
                });
        }

        egui::Panel::left("nav")
            .exact_size(200.0)
            .resizable(false)
            .frame(Frame::NONE.fill(INK).inner_margin(Margin { left: 28, right: 0, top: 18, bottom: 0 }))
            .show_separator_line(false)
            .show(ui, |ui| {
                for (tab, label) in TABS {
                    let active = self.tab == *tab;
                    let g = ui.painter().layout_no_wrap(label.to_string(), d(17.0), BONE);
                    let (r, resp) = ui.allocate_exact_size(vec2(160.0, 36.0), Sense::click());
                    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                    let color = if active || resp.hovered() { BONE } else { MUTED };
                    if active {
                        ui.painter().vline(r.left(), r.y_range().shrink(9.0), Stroke::new(2.0, AMBER));
                    }
                    let count = self
                        .pending
                        .keys()
                        .filter(|k| match tab {
                            Tab::Services => k.starts_with("s:"),
                            Tab::Tweaks => k.starts_with("t:"),
                            Tab::Startup => k.starts_with("u:"),
                            _ => false,
                        })
                        .count();
                    ui.painter().galley(pos2(r.left() + 14.0, r.center().y - g.size().y / 2.0), g, color);
                    if count > 0 {
                        ui.painter().text(pos2(r.right() - 8.0, r.center().y), Align2::RIGHT_CENTER, count.to_string(), d(14.0), AMBER);
                    }
                    if resp.clicked() {
                        self.tab = *tab;
                    }
                }
            });

        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(INK).inner_margin(Margin { left: 8, right: 28, top: 18, bottom: 0 }))
            .show(ui, |ui| {
                ScrollArea::vertical().id_salt(self.tab as u8).auto_shrink(false).show(ui, |ui| {
                    ui.set_max_width(980.0);
                    match self.tab {
                        Tab::Overview => self.overview(ui, &snap),
                        Tab::Services => self.services_tab(ui, &snap),
                        Tab::Tweaks => self.tweaks_tab(ui),
                        Tab::Edge => self.edge_tab(ui, &snap),
                        Tab::Startup => self.startup_tab(ui, &snap),
                        Tab::Undo => self.undo_tab(ui),
                    }
                    ui.add_space(28.0);
                });
            });
    }
}

fn dark_titlebar() {
    use windows::Win32::Foundation::{COLORREF, HWND, LPARAM};
    use windows::Win32::Graphics::Dwm::{DWMWA_CAPTION_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, IsWindowVisible};
    use windows::core::BOOL;

    unsafe extern "system" fn each(hwnd: HWND, _: LPARAM) -> BOOL {
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid == GetCurrentProcessId() && IsWindowVisible(hwnd).as_bool() {
                let on: i32 = 1;
                let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &on as *const _ as _, 4);
                let color = COLORREF(0x0030_221C);
                let _ = DwmSetWindowAttribute(hwnd, DWMWA_CAPTION_COLOR, &color as *const _ as _, 4);
            }
            BOOL(1)
        }
    }
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(0));
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Zefir")
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([900.0, 580.0])
            .with_icon(egui::IconData { rgba: include_bytes!("../assets/icon64.rgba").to_vec(), width: 64, height: 64 }),
        ..Default::default()
    };
    eframe::run_native("Zefir", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
