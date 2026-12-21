//! Az alkalmazás állapota, a címsor, a navigáció és a háttérfeladatok kezelése.

use std::collections::{HashMap, HashSet};
use std::time::Instant;

use egui::{Align2, Color32, Rect, Sense, Ui, pos2, vec2};

use crate::art;
use crate::exec::{self, Action, Runner};
use crate::kit::{self, Fam, hex, p, r};
use crate::pages;
use crate::sys::SysInfo;
use crate::tweaks;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Page {
    Home,
    Ads,
    Install,
    Theme,
    Special,
    Admin,
    Tools,
    Security,
    Apps,
    Network,
    Domain,
    Drivers,
    About,
}

/// Háttérfeladat címkéje: a befejezéskor ez dönti el, mi történjen az eredménnyel.
pub enum Tag {
    /// Általános művelet; a felirat megjelenik az állapotsorban.
    Status(String),
    /// Kapcsoló átállítása.
    Tweak(&'static str, bool),
    /// Rendszerleíró alapú kapcsolók tömeges lekérdezése („id=1/0/?” sorok).
    RegStates,
    /// Egy kapcsoló lekérdezése („1/0/?”).
    TweakState(&'static str),
    /// Oldal-specifikus adat; az oldal modulja dolgozza fel.
    Page(Page, &'static str),
    /// Rendszer buildszám és kiadás (Windows).
    OsInfo,
    Admin,
}

/// Megerősítést igénylő művelet.
pub struct Confirm {
    pub title: String,
    pub text: String,
    pub then: Pending,
}

pub enum Pending {
    Tweak(&'static str, bool),
    Run(String, Vec<Action>),
    /// Oldal-specifikus folytatás (az oldal modulja tárolja az adatot).
    Page(Page, &'static str),
}

pub struct Status {
    pub text: String,
    pub ok: bool,
    pub at: Instant,
}

pub struct App {
    pub page: Page,
    pub runner: Runner<Tag>,
    pub sys: SysInfo,
    pub states: HashMap<&'static str, Option<bool>>,
    pub busy: HashSet<&'static str>,
    pub status: Option<Status>,
    pub admin: bool,
    pub confirm: Option<Confirm>,
    pub st: pages::State,
    entered: HashSet<Page>,
    pub shooter: Option<crate::shot::Shooter>,
    pub assets: crate::assets::Assets,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        kit_style(&cc.egui_ctx);
        let runner = Runner::new(cc.egui_ctx.clone());
        let mut me = Self {
            page: Page::Home,
            runner,
            sys: SysInfo::new(),
            states: HashMap::new(),
            busy: HashSet::new(),
            status: None,
            admin: true,
            confirm: None,
            st: pages::State::default(),
            entered: HashSet::new(),
            shooter: crate::shot::Shooter::from_env(),
            assets: crate::assets::Assets::load(&cc.egui_ctx),
        };
        me.refresh_tweaks();
        me.runner.job(Tag::Admin, || Ok(if exec::is_admin() { "1" } else { "0" }.into()));
        if exec::NATIVE {
            me.runner.run(Tag::OsInfo, vec![Action::exe("reg", &["query", "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"])]);
        }
        if !exec::NATIVE {
            me.set_status("Szimulációs mód: a műveletek csak Windows alatt hajtódnak végre.", true);
        }
        me
    }

    /// Minden kapcsoló állapotának újraolvasása.
    pub fn refresh_tweaks(&mut self) {
        if !exec::NATIVE {
            // Szimulációban mindegyik kikapcsolt állapotból indul.
            for tw in tweaks::TWEAKS {
                self.states.entry(tw.id).or_insert(Some(false));
            }
            return;
        }
        self.runner.job(Tag::RegStates, || {
            Ok(tweaks::query_registry()
                .into_iter()
                .map(|(id, s)| format!("{id}={}", tri(s)))
                .collect::<Vec<_>>()
                .join("\n"))
        });
        for tw in tweaks::TWEAKS {
            if matches!(tw.kind, tweaks::Kind::Ps { .. } | tweaks::Kind::Hosts | tweaks::Kind::Amp) {
                let id = tw.id;
                self.runner.job(Tag::TweakState(id), move || Ok(tri(tweaks::query_one(tweaks::get(id))).into()));
            }
        }
    }

    pub fn set_status(&mut self, text: impl Into<String>, ok: bool) {
        self.status = Some(Status { text: text.into(), ok, at: Instant::now() });
    }

    /// Általános művelet háttérben, eredmény az állapotsorba.
    pub fn run(&mut self, label: impl Into<String>, actions: Vec<Action>) {
        let label = label.into();
        self.set_status(format!("{label}..."), true);
        self.runner.run(Tag::Status(label), actions);
    }

    /// Megerősítés után futó művelet.
    pub fn run_confirmed(&mut self, title: &str, text: &str, label: impl Into<String>, actions: Vec<Action>) {
        self.confirm = Some(Confirm { title: title.into(), text: text.into(), then: Pending::Run(label.into(), actions) });
    }

    pub fn state(&self, id: &str) -> Option<bool> {
        self.states.get(id).copied().flatten()
    }

    pub fn set_tweak(&mut self, id: &'static str, on: bool) {
        if self.busy.contains(id) {
            return;
        }
        self.busy.insert(id);
        self.runner.job(Tag::Tweak(id, on), move || tweaks::apply(tweaks::get(id), on));
    }

    /// Kapcsoló kirajzolása és kezelése egy rendszerbeállításhoz.
    pub fn toggle(&mut self, ui: &mut Ui, rect: Rect, id: &'static str) {
        let state = self.states.get(id).copied().flatten();
        let busy = self.busy.contains(id);
        let resp = kit::toggle(ui, &self.assets, rect, state, busy).on_hover_text(tweaks::get(id).label.replace('\n', " "));
        if resp.clicked() && !busy {
            let want = !state.unwrap_or(false);
            if let Some(warn) = risky(id, want) {
                self.confirm = Some(Confirm { title: "Megerősítés".into(), text: warn.into(), then: Pending::Tweak(id, want) });
            } else {
                self.set_tweak(id, want);
            }
        }
    }

    fn handle_results(&mut self) {
        for done in self.runner.poll() {
            match done.tag {
                Tag::Status(label) => match done.result {
                    Ok(out) => {
                        let extra = out.lines().rev().find(|l| !l.trim().is_empty()).map(|l| format!(" – {}", l.trim())).unwrap_or_default();
                        self.set_status(format!("{label}{extra}"), true);
                    }
                    Err(e) => self.set_status(format!("Hiba: {label}: {e}"), false),
                },
                Tag::Tweak(id, on) => {
                    self.busy.remove(id);
                    let label = tweaks::get(id).label.replace('\n', " ");
                    match done.result {
                        Ok(_) => {
                            self.states.insert(id, Some(on));
                            self.set_status(format!("{label}: {}", if on { "BE" } else { "KI" }), true);
                        }
                        Err(e) => self.set_status(format!("Hiba: {label}: {e}"), false),
                    }
                }
                Tag::RegStates => {
                    for line in done.result.unwrap_or_default().lines() {
                        if let Some((id, v)) = line.split_once('=')
                            && let Some(tw) = tweaks::TWEAKS.iter().find(|t| t.id == id)
                        {
                            self.states.insert(tw.id, untri(v));
                        }
                    }
                }
                Tag::TweakState(id) => {
                    self.states.insert(id, done.result.ok().and_then(|v| untri(&v)));
                }
                Tag::OsInfo => {
                    if let Ok(out) = done.result
                        && let Some((build, edition)) = parse_os_info(&out)
                    {
                        self.sys.os_build = build;
                        self.sys.edition = edition;
                    }
                }
                Tag::Admin => {
                    self.admin = done.result.map(|s| s.trim() == "1").unwrap_or(true);
                }
                Tag::Page(page, what) => pages::on_result(self, page, what, done.result),
            }
        }
    }

    pub fn go(&mut self, page: Page) {
        self.page = page;
        if self.entered.insert(page) {
            pages::on_first_enter(self, page);
        }
    }

    // ---------------------------------------------------------------- keret

    fn title_bar(&mut self, ui: &mut Ui) {
        let bar = Rect::from_min_size(pos2(0.0, 0.0), vec2(crate::WIN_W, 22.0));
        ui.painter().rect_filled(bar, 0.0, hex(0x4b0082));
        ui.painter().line_segment([bar.left_bottom(), bar.right_bottom()], egui::Stroke::new(1.0, hex(0x26063c)));
        let drag = ui.interact(Rect::from_min_max(bar.min, pos2(940.0, bar.bottom())), egui::Id::unique("titlebar"), Sense::click_and_drag());
        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        let title = crate::TITLE_LINE.to_string();
        let tr = ui.painter().text(pos2(7.0, 11.0), Align2::LEFT_CENTER, title, kit::font(13.0, Fam::Bold), hex(0xf6f6f6));

        if !self.admin {
            let warn = "(!) Nincs rendszergazdai jog – újraindítás rendszergazdaként";
            let wr = Rect::from_min_size(pos2(tr.right() + 14.0, 3.0), vec2(390.0, 16.0));
            let resp = ui.interact(wr, egui::Id::unique("admin"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            let col = if resp.hovered() { hex(0xffe060) } else { hex(0xf0c020) };
            ui.painter().text(wr.left_center(), Align2::LEFT_CENTER, warn, kit::font(12.0, Fam::Bold), col);
            if resp.clicked() {
                match exec::relaunch_as_admin() {
                    Ok(()) => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
                    Err(e) => self.set_status(format!("Hiba: Emelt indítás: {e}"), false),
                }
            }
        }

        let min_r = Rect::from_center_size(pos2(976.0, 11.0), vec2(22.0, 20.0));
        let min = ui.interact(min_r, egui::Id::unique("min"), Sense::click());
        ui.painter().text(min_r.center() + vec2(0.0, 1.0), Align2::CENTER_CENTER, "_", kit::font(16.0, Fam::Bold), if min.hovered() { Color32::WHITE } else { hex(0xd8d8e8) });
        if min.clicked() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        let close_r = Rect::from_center_size(pos2(1004.0, 11.0), vec2(24.0, 20.0));
        let close = ui.interact(close_r, egui::Id::unique("close"), Sense::click());
        if close.hovered() {
            ui.painter().rect_filled(close_r, 2.0, hex(0x6a1a2a));
        }
        ui.painter().text(close_r.center(), Align2::CENTER_CENTER, "X", kit::font(17.0, Fam::Bold), hex(0xd8282a));
        if close.clicked() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// Vissza a főoldalra (alsó „^” kép).
    fn back_chevron(&mut self, ui: &mut Ui) {
        let rect = r(470.0, 716.0, 556.0, 751.0);
        let resp = kit::hotspot(ui, rect);
        self.assets.image(ui, "back", rect);
        if resp.clicked() {
            self.page = Page::Home;
        }
    }

    fn status_line(&mut self, ui: &mut Ui) {
        let Some(st) = &self.status else { return };
        let age = st.at.elapsed().as_secs_f32();
        if age > 12.0 {
            return;
        }
        let a = if age > 9.0 { ((12.0 - age) / 3.0 * 255.0) as u8 } else { 255 };
        let col = if st.ok { hex(0x8ae88a) } else { hex(0xff6a6a) };
        let pos = if self.page == Page::Home { p(10.0, 716.0) } else { p(12.0, 757.0) };
        let max_w = if self.page == Page::Home { 190.0 } else { 440.0 };
        let galley = ui.painter().layout(st.text.clone(), kit::font(12.0, Fam::Regular), kit::alpha(col, a), max_w);
        let pos = pos2(pos.x, pos.y - galley.size().y / 2.0);
        ui.painter().galley(pos, galley, col);
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
    }

    fn confirm_window(&mut self, ctx: &egui::Context) {
        let Some(c) = &self.confirm else { return };
        let (title, text) = (c.title.clone(), c.text.clone());
        let mut answer = None;
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .fixed_size([380.0, 120.0])
            .show(ctx, |ui| {
                ui.label(egui::RichText::new(text).size(14.0).color(hex(0xf0f0f0)));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.button(egui::RichText::new("  Igen  ").size(14.0)).clicked() {
                        answer = Some(true);
                    }
                    if ui.button(egui::RichText::new("  Mégse  ").size(14.0)).clicked() {
                        answer = Some(false);
                    }
                });
            });
        if let Some(yes) = answer
            && let Some(c) = self.confirm.take()
            && yes
        {
            match c.then {
                Pending::Tweak(id, on) => self.set_tweak(id, on),
                Pending::Run(label, actions) => self.run(label, actions),
                Pending::Page(page, what) => pages::confirmed(self, page, what),
            }
        }
    }
}

/// `reg query ...\CurrentVersion` kimenetéből „10.0.19045.5796” és a kiadás (pl. „22H2”).
pub fn parse_os_info(out: &str) -> Option<(String, String)> {
    let val = |name: &str| {
        out.lines().find_map(|l| {
            let mut it = l.split_whitespace();
            (it.next()? == name).then(|| {
                let ty = it.next().unwrap_or("");
                let v = it.collect::<Vec<_>>().join(" ");
                if ty == "REG_DWORD" { u64::from_str_radix(v.trim_start_matches("0x"), 16).map(|n| n.to_string()).unwrap_or(v) } else { v }
            })
        })
    };
    let build = val("CurrentBuild").or_else(|| val("CurrentBuildNumber"))?;
    let major = val("CurrentMajorVersionNumber").unwrap_or_else(|| "10".into());
    let minor = val("CurrentMinorVersionNumber").unwrap_or_else(|| "0".into());
    let mut full = format!("{major}.{minor}.{build}");
    if let Some(ubr) = val("UBR") {
        full.push('.');
        full.push_str(&ubr);
    }
    Some((full, val("DisplayVersion").unwrap_or_default()))
}

fn tri(s: Option<bool>) -> &'static str {
    match s {
        Some(true) => "1",
        Some(false) => "0",
        None => "?",
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn os_info_from_reg_query() {
        let out = "HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\n    CurrentBuild    REG_SZ    19045\n    CurrentMajorVersionNumber    REG_DWORD    0xa\n    CurrentMinorVersionNumber    REG_DWORD    0x0\n    UBR    REG_DWORD    0x16a4\n    DisplayVersion    REG_SZ    22H2\n";
        assert_eq!(super::parse_os_info(out), Some(("10.0.19045.5796".into(), "22H2".into())));
    }
}

fn untri(s: &str) -> Option<bool> {
    match s.trim() {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

/// Biztonsági szempontból kockázatos kapcsolásokhoz figyelmeztetés.
fn risky(id: &str, want: bool) -> Option<&'static str> {
    match (id, want) {
        ("sec_uac", true) => Some("Az UAC és a SmartScreen kikapcsolása csökkenti a rendszer védelmét, és újraindítást igényel. Folytatod?"),
        ("sp_msa", true) => Some("Ha a gépen Microsoft-fiókkal lépsz be, előbb hozz létre helyi fiókot, különben kizárhatod magad. Folytatod?"),
        ("sp_smb1", true) => Some("Az SMB 1.0 elavult, sebezhető protokoll. Csak régi eszközök miatt kapcsold be. Folytatod?"),
        ("sec_drivers", true) => Some("A rendszergazdai driver-telepítési korlátozások törlődnek. Folytatod?"),
        _ => None,
    }
}

fn kit_style(ctx: &egui::Context) {
    ctx.all_styles_mut(|s| {
        s.visuals.dark_mode = true;
        s.visuals.window_fill = hex(0x160c24);
        s.visuals.panel_fill = Color32::TRANSPARENT;
        s.visuals.window_stroke = egui::Stroke::new(1.5, hex(0x7a3ae0));
        s.visuals.selection.bg_fill = hex(0x3a1a7a);
        s.visuals.extreme_bg_color = Color32::BLACK;
        s.visuals.override_text_color = None;
        s.spacing.scroll.bar_width = 10.0;
    });
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_results();
        self.sys.tick();
        crate::shot::tick(self, ctx);
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let full = Rect::from_min_size(pos2(0.0, 0.0), vec2(crate::WIN_W, crate::WIN_H));
        let bg = if self.page == Page::Home { "bg_home" } else { "bg_page" };
        self.assets.cover(ui, bg, full);

        match self.page {
            Page::Home => pages::home::show(self, ui),
            Page::Ads => pages::ads::show(self, ui),
            Page::Install => pages::install::show(self, ui),
            Page::Theme => pages::theme::show(self, ui),
            Page::Special => pages::special::show(self, ui),
            Page::Admin => pages::admin::show(self, ui),
            Page::Tools => pages::tools::show(self, ui),
            Page::Security => pages::security::show(self, ui),
            Page::Apps => pages::apps::show(self, ui),
            Page::Network => pages::network::show(self, ui),
            Page::Domain => pages::domain::show(self, ui),
            Page::Drivers => pages::drivers::show(self, ui),
            Page::About => pages::about::show(self, ui),
        }
        if self.page != Page::Home {
            self.back_chevron(ui);
        }
        self.status_line(ui);
        art::window_border(ui, full);
        self.title_bar(ui);
        let ctx = ui.ctx().clone();
        self.confirm_window(&ctx);
        pages::windows(self, &ctx);
    }

    fn on_exit(&mut self) {
        tweaks::shutdown();
    }
}

impl App {
    /// Rókakép: a beágyazott eredeti `Waitoljal2` kép.
    #[allow(dead_code)]
    pub fn fox(&self, ui: &Ui, rect: Rect) {
        self.assets.image(ui, "u2012__Waitoljal2.Image", rect);
    }
}

/// Közös oldalfejléc: a „2HB FoxComm 5.1 Lunava Next” kép az eredeti helyén.
pub fn header(app: &App, ui: &Ui, cy: f32) {
    let rect = Rect::from_center_size(pos2(509.0, cy - 2.0), vec2(856.0, 37.0));
    app.assets.image(ui, "header", rect);
}
