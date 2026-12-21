//! Driverkezelés: eszközlista, hibás eszközök, hardverazonosítók, driver csomagok.

use egui::{Rect, Sense, Ui, vec2};

use crate::app::{App, Page, Tag};
use crate::exec::{self, Action, psq};
use crate::kit::{self, Fam, hex, r};

#[derive(Clone)]
struct Dev {
    name: String,
    status: String,
    class: String,
    id: String,
}

pub struct State {
    devices: Vec<Dev>,
    sel: Option<(bool, usize)>,
    hwids: String,
    loading: bool,
    error: Option<String>,
    pub export_open: bool,
    dir: String,
}

impl Default for State {
    fn default() -> Self {
        Self { devices: Vec::new(), sel: None, hwids: String::new(), loading: false, error: None, export_open: false, dir: "C:\\2HB FoxComm\\DriverBackup".into() }
    }
}

pub fn load(app: &mut App) {
    app.st.drivers.loading = true;
    if exec::NATIVE {
        app.runner.job(Tag::Page(Page::Drivers, "list"), || {
            exec::ps_query("Get-PnpDevice -PresentOnly | Sort-Object Class,FriendlyName | Select-Object FriendlyName,Status,Class,InstanceId | ConvertTo-Json -Compress")
        });
    } else {
        app.runner.job(Tag::Page(Page::Drivers, "lspci"), || {
            let out = std::process::Command::new("lspci").output().map_err(|e| e.to_string())?;
            Ok(String::from_utf8_lossy(&out.stdout).into_owned())
        });
    }
}

pub fn on_result(app: &mut App, what: &str, result: Result<String, String>) {
    let st = &mut app.st.drivers;
    match what {
        "list" => {
            st.loading = false;
            st.sel = None;
            st.error = result.as_ref().err().cloned();
            if let Ok(out) = result {
                st.devices = super::json_list(&out)
                    .iter()
                    .map(|v| Dev { name: super::jstr(v, "FriendlyName"), status: super::jstr(v, "Status"), class: super::jstr(v, "Class"), id: super::jstr(v, "InstanceId") })
                    .filter(|d| !d.name.is_empty())
                    .collect();
            }
        }
        "lspci" => {
            st.loading = false;
            st.devices = result
                .unwrap_or_default()
                .lines()
                .map(|l| {
                    let (id, rest) = l.split_once(' ').unwrap_or((l, ""));
                    let (class, name) = rest.split_once(": ").unwrap_or(("", rest));
                    Dev { name: name.to_owned(), status: "OK".into(), class: class.to_owned(), id: format!("PCI\\{id}") }
                })
                .collect();
        }
        "hwid" => st.hwids = result.unwrap_or_else(|e| e),
        _ => {}
    }
}

fn select(app: &mut App, problem: bool, idx: usize, dev: &Dev) {
    app.st.drivers.sel = Some((problem, idx));
    if exec::NATIVE {
        let id = dev.id.clone();
        app.st.drivers.hwids = "...".into();
        app.runner.job(Tag::Page(Page::Drivers, "hwid"), move || {
            exec::ps_query(&format!("(Get-PnpDeviceProperty -InstanceId {} -KeyName DEVPKEY_Device_HardwareIds).Data -join \"`n\"", psq(&id)))
        });
    } else {
        app.st.drivers.hwids = format!("{}\n\n{}\n{}", dev.id, dev.class, dev.name);
    }
}

fn device_list(app: &mut App, ui: &mut Ui, rect: Rect, problem: bool) {
    kit::black_box(ui, rect, hex(0xe8e8e8));
    let items: Vec<(usize, Dev)> = app.st.drivers.devices.iter().cloned().enumerate().filter(|(_, d)| !problem || (d.status != "OK" && !d.status.is_empty())).collect();
    let mut clicked = None;
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect.shrink(3.0)), |ui| {
        egui::ScrollArea::both().id_salt(("devs", problem)).auto_shrink([false, false]).show(ui, |ui| {
            if app.st.drivers.loading {
                ui.label(egui::RichText::new("Lekérdezés...").color(hex(0x9a9aa4)).size(12.0));
            } else if let Some(e) = &app.st.drivers.error {
                ui.label(egui::RichText::new(format!("Lekérdezés sikertelen: {e}")).color(hex(0xe86a4a)).size(12.0));
            } else if problem && items.is_empty() {
                ui.label(egui::RichText::new("Nincs hibás eszköz").color(hex(0x3ac43a)).size(12.0));
            }
            for (i, d) in &items {
                let selected = app.st.drivers.sel == Some((problem, *i));
                let color = if problem { hex(0xf0a030) } else { hex(0xe0e0e8) };
                let text = if problem { format!("{} [{}]", d.name, d.status) } else { d.name.clone() };
                let galley = ui.painter().layout_no_wrap(text, kit::font(12.0, Fam::Regular), color);
                let (row, resp) = ui.allocate_exact_size(vec2(galley.size().x.max(rect.width() - 20.0), 16.0), Sense::click());
                if selected {
                    ui.painter().rect_filled(row, 0.0, hex(0x1a3a8a));
                } else if resp.hovered() {
                    ui.painter().rect_filled(row, 0.0, hex(0x1a1a2a));
                }
                ui.painter().galley(row.min + vec2(2.0, 1.0), galley, color);
                let resp = resp.on_hover_text(format!("{}\n{}", d.class, d.id));
                if resp.clicked() {
                    clicked = Some((*i, d.clone()));
                }
            }
        });
    });
    if let Some((i, d)) = clicked {
        select(app, problem, i, &d);
    }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    crate::app::header(app, ui, 72.0);
    app.assets.image_stretch(ui, "u2010__PictureBox2.Image", r(24.0, 102.0, 284.0, 134.0));
    app.assets.image_stretch(ui, "u2010__PictureBox3.Image", r(310.0, 102.0, 628.0, 135.0));
    app.assets.image_stretch(ui, "u2010__PictureBox4.Image", r(660.0, 103.0, 975.0, 135.0));

    device_list(app, ui, r(24.0, 145.0, 283.0, 502.0), false);
    device_list(app, ui, r(310.0, 145.0, 629.0, 483.0), true);
    let hw = app.st.drivers.hwids.clone();
    kit::scroll_text(ui, r(660.0, 145.0, 979.0, 483.0), "hwid", &hw, hex(0xe0e0e8), 12.0, false);

    let rf = r(590.0, 463.0, 630.0, 500.0);
    app.assets.image(ui, "u2010__rf.Image", rf);
    if kit::hotspot(ui, rf).on_hover_text("Eszközlista frissítése").clicked() {
        load(app);
    }

    kit::panel(ui, r(28.0, 522.0, 995.0, 693.0), hex(0x6a2ae0), hex(0x5ac81a), kit::Dir::Down);
    type Item = (&'static str, &'static str, Action);
    let items: [[Item; 3]; 3] = [
        [
            ("MSI Afterburner", "u2010__CButton28.SideImage", super::install::winget_action("Guru3D.Afterburner", "MSI Afterburner", false)),
            ("Dolby Digital Codec", "u2010__CButton6.SideImage", Action::open("ms-windows-store://search/?query=Dolby%20Digital%20Plus")),
            ("Dolby AC4 Codec", "u2010__CButton2.SideImage", Action::open("ms-windows-store://search/?query=Dolby%20AC-4")),
        ],
        [
            ("Logitech G-hub", "u2010__CButton25.SideImage", super::install::winget_action("Logitech.GHUB", "Logitech G HUB", false)),
            ("Realtek HD Audio", "u2010__CButton9.SideImage", Action::open("ms-windows-store://pdp/?ProductId=9P2B8MCSVPLN")),
            ("AMD Chipset Driver pack", "u2010__CButton5.SideImage", Action::open("https://www.amd.com/en/support/download/drivers.html")),
        ],
        [
            ("Intel Chip-Driver pack", "u2010__CButton3.SideImage", super::install::winget_action("Intel.IntelDriverAndSupportAssistant", "Intel Driver & Support Assistant", false)),
            ("Intel VGA Driver pack", "u2010__CButton4.SideImage", Action::open("https://www.intel.com/content/www/us/en/support/detect.html")),
            ("Special Driver pack", "u2010__CButton7.SideImage", super::install::winget_action("GlennDelahoy.SnappyDriverInstallerOrigin", "Snappy Driver Installer Origin", false)),
        ],
    ];
    let xs = [(43.0, 265.0), (293.0, 515.0), (543.0, 765.0)];
    let ys = [546.0, 595.0, 644.0];
    for (ci, col) in items.iter().enumerate() {
        for (ri, (label, icon, action)) in col.iter().enumerate() {
            let (x0, x1) = xs[ci];
            let y = ys[ri];
            let rect = r(x0, y, x1, y + 32.0);
            let mut st = kit::ORANGE_BTN;
            st.size = if label.len() > 18 { 13.5 } else { 15.0 };
            if kit::button(ui, rect, &format!("     {label}"), &st).clicked() {
                app.run(label.to_string(), vec![action.clone()]);
            }
            app.assets.image(ui, icon, r(x0 + 4.0, y + 4.0, x0 + 28.0, y + 28.0));
        }
    }
    if kit::button(ui, r(797.0, 568.0, 974.0, 652.0), "Driver\nExport/Import", &kit::DARK_GREEN.radius(3.0)).clicked() {
        app.st.drivers.export_open = true;
    }
}

/// Telepített driverek mentése mappába, illetve visszatelepítése onnan.
pub fn export_window(app: &mut App, ctx: &egui::Context) {
    if !app.st.drivers.export_open {
        return;
    }
    let mut open = true;
    let mut action: Option<bool> = None;
    egui::Window::new("Driver Export/Import").open(&mut open).collapsible(false).resizable(false).fixed_size([440.0, 140.0]).show(ctx, |ui| {
        ui.label("Mappa:");
        ui.add(egui::TextEdit::singleline(&mut app.st.drivers.dir).desired_width(420.0));
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button("Export (DISM)").on_hover_text("Az összes harmadik féltől származó driver mentése").clicked() {
                action = Some(true);
            }
            if ui.button("Import (pnputil)").on_hover_text("Minden .inf driver telepítése a mappából").clicked() {
                action = Some(false);
            }
        });
    });
    app.st.drivers.export_open = open;
    if let Some(export) = action {
        let d = psq(app.st.drivers.dir.trim());
        let script = if export {
            format!("$d={d}; New-Item -ItemType Directory -Force -Path $d | Out-Null; dism.exe /online /export-driver \"/destination:$d\"; Write-Host ''; Write-Host 'Kész.'")
        } else {
            format!("$d={d}; pnputil.exe /add-driver (Join-Path $d '*.inf') /subdirs /install; Write-Host ''; Write-Host 'Kész.'")
        };
        let label = if export { "Driver export" } else { "Driver import" };
        app.run(label, vec![Action::ps_console(&script)]);
    }
}
