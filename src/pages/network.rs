//! Hálózat és VPN: forgalom, IP-címek, hálózati profil, WireGuard / OpenVPN.

use egui::{Align2, Ui};

use crate::app::{self, App, Page, Tag};
use crate::exec::{self, Action, psq};
use crate::kit::{self, Fam, hex, p, r};
use crate::sys;

const CATEGORIES: [(&str, &str); 2] = [("Privát hálózat", "Private"), ("Nyilvános hálózat", "Public")];
const OVPN: [&str; 1] = ["OpenVPN 2.6 (winget)"];

pub struct State {
    adapter_sel: usize,
    wan: String,
    log: String,
    if_index: String,
    cat_sel: usize,
    io_on: bool,
    wg_installed: bool,
    ovpn_installed: bool,
    ovpn_sel: usize,
    pub wg_open: bool,
    wg: WgForm,
}

#[derive(Default)]
struct WgForm {
    name: String,
    address: String,
    dns: String,
    peer_key: String,
    endpoint: String,
    allowed: String,
    private_key: String,
    public_key: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            adapter_sel: 0,
            wan: "...".into(),
            log: String::new(),
            if_index: String::new(),
            cat_sel: 0,
            io_on: true,
            wg_installed: false,
            ovpn_installed: false,
            ovpn_sel: 0,
            wg_open: false,
            wg: WgForm { name: "wg0".into(), address: "10.0.0.2/32".into(), dns: "1.1.1.1".into(), allowed: "0.0.0.0/0".into(), ..Default::default() },
        }
    }
}

/// Nyilvános IP lekérdezése (curl Windows 10+ alatt is elérhető).
fn fetch_wan() -> Result<String, String> {
    let out = exec::hidden(&mut std::process::Command::new("curl"))
        .args(["-s", "--max-time", "6", "https://api.ipify.org"])
        .output()
        .map_err(|e| e.to_string())?;
    let ip = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if out.status.success() && !ip.is_empty() && ip.len() < 64 { Ok(ip) } else { Err("nem elérhető".into()) }
}

pub fn refresh_log(app: &mut App) {
    if exec::NATIVE {
        app.runner.job(Tag::Page(Page::Network, "log"), || {
            exec::ps_query("Get-NetConnectionProfile | Format-List Name,InterfaceAlias,InterfaceIndex,NetworkCategory,IPv4Connectivity | Out-String -Width 60")
        });
    } else {
        app.runner.job(Tag::Page(Page::Network, "log"), || {
            std::process::Command::new("ip").args(["-br", "addr"]).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).map_err(|e| e.to_string())
        });
    }
}

pub fn load(app: &mut App) {
    app.runner.job(Tag::Page(Page::Network, "wan"), fetch_wan);
    refresh_log(app);
    if exec::NATIVE {
        app.runner.job(Tag::Page(Page::Network, "vpn"), || {
            exec::ps_query("\"$(Test-Path \"$env:ProgramFiles\\WireGuard\\wireguard.exe\")|$(Test-Path \"$env:ProgramFiles\\OpenVPN\\bin\\openvpn-gui.exe\")\"")
        });
    }
}

pub fn on_result(app: &mut App, what: &str, result: Result<String, String>) {
    let st = &mut app.st.network;
    match what {
        "wan" => st.wan = result.unwrap_or_else(|_| "nem elérhető".into()),
        "log" => st.log = result.unwrap_or_else(|e| e).trim().to_owned(),
        "vpn" => {
            if let Ok(out) = result {
                let (a, b) = out.trim().split_once('|').unwrap_or(("False", "False"));
                st.wg_installed = a == "True";
                st.ovpn_installed = b == "True";
            }
        }
        "keys" => match result {
            Ok(out) => {
                let (k, p) = out.trim().split_once('|').unwrap_or(("", ""));
                st.wg.private_key = k.to_owned();
                st.wg.public_key = p.to_owned();
            }
            Err(e) => app.set_status(format!("Hiba: Kulcsgenerálás: {e}"), false),
        },
        "go" | "io" => {
            match result {
                Ok(_) => app.set_status("Hálózati beállítás alkalmazva", true),
                Err(e) => app.set_status(format!("Hiba: {e}"), false),
            }
            refresh_log(app);
        }
        _ => {}
    }
}

fn ps_job(app: &mut App, what: &'static str, script: String) {
    app.runner.job(Tag::Page(Page::Network, what), move || exec::run_action(&Action::ps(script)));
}

pub fn show(app: &mut App, ui: &mut Ui) {
    app::header(app, ui, 73.0);
    let (a, b) = (hex(0xe86a2a), hex(0x3a3ae8));

    // ---------------------------------------------------------------- forgalom
    kit::panel(ui, r(28.0, 126.0, 988.0, 268.0), a, b, kit::Dir::Down);
    let traffic = r(50.0, 148.0, 361.0, 252.0);
    ui.painter().rect(traffic, 0.0, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 200), egui::Stroke::new(1.0, hex(0x8a8a90)), egui::StrokeKind::Inside);
    kit::text(ui, p(154.0, 164.0), Align2::CENTER_CENTER, "Sebesség", 15.0, Fam::Regular, hex(0xe8862a));
    kit::text(ui, p(281.0, 164.0), Align2::CENTER_CENTER, "Össz. adat", 15.0, Fam::Regular, hex(0xe8862a));
    app.assets.image(ui, "u2025__PictureBox3.Image", r(67.0, 174.0, 93.0, 200.0));
    app.assets.image(ui, "u2025__PictureBox11.Image", r(67.0, 214.0, 93.0, 240.0));

    let names: Vec<String> = app.sys.ifs.iter().map(|i| i.name.clone()).collect();
    let sel = app.st.network.adapter_sel.min(names.len().saturating_sub(1));
    let iface = app.sys.ifs.get(sel);
    let (up, down, up_t, down_t) = iface.map(|i| (sys::rate(i.tx_rate), sys::rate(i.rx_rate), sys::amount(i.tx_total), sys::amount(i.rx_total))).unwrap_or_default();
    kit::value_box(ui, r(104.0, 177.0, 213.0, 203.0), &up, hex(0xe8e8e8));
    kit::value_box(ui, r(231.0, 177.0, 340.0, 203.0), &up_t, hex(0xe8e8e8));
    kit::value_box(ui, r(104.0, 213.0, 213.0, 239.0), &down, hex(0xe8e8e8));
    kit::value_box(ui, r(231.0, 213.0, 340.0, 239.0), &down_t, hex(0xe8e8e8));

    app.assets.image(ui, "u2025__PictureBox10.Image", r(400.0, 143.0, 645.0, 257.0));

    let ipbox = r(652.0, 148.0, 963.0, 252.0);
    ui.painter().rect(ipbox, 0.0, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 200), egui::Stroke::new(1.0, hex(0x8a8a90)), egui::StrokeKind::Inside);
    let mut s = sel;
    if kit::combo(ui, r(680.0, 158.0, 938.0, 184.0), "adapter", &mut s, &names, &kit::COMBO_WHITE) {
        app.st.network.adapter_sel = s;
    }
    let lan = iface.and_then(|i| i.ipv4.clone()).map(|ip| ip.0).unwrap_or_else(|| "0.0.0.0".into());
    kit::text(ui, p(684.0, 207.0), Align2::LEFT_CENTER, "LAN IP :", 15.0, Fam::Regular, hex(0xe8862a));
    kit::text(ui, p(780.0, 207.0), Align2::LEFT_CENTER, &lan, 15.0, Fam::Regular, hex(0x2a8ae8));
    kit::text(ui, p(686.0, 231.0), Align2::LEFT_CENTER, "WAN IP :", 15.0, Fam::Regular, hex(0xe8862a));
    kit::text(ui, p(781.0, 231.0), Align2::LEFT_CENTER, &app.st.network.wan, 15.0, Fam::Regular, hex(0x2a8ae8));

    // ---------------------------------------------------------------- profil
    kit::panel(ui, r(28.0, 308.0, 988.0, 466.0), a, b, kit::Dir::Down);
    let log = app.st.network.log.clone();
    kit::scroll_text(ui, r(49.0, 327.0, 361.0, 452.0), "netlog", &log, hex(0xd8d8d8), 11.5, false);
    kit::text(ui, p(513.0, 347.0), Align2::CENTER_CENTER, "InterfaceIndex:", 13.0, Fam::Bold, kit::WHITE);
    kit::field(ui, r(473.0, 364.0, 546.0, 389.0), &mut app.st.network.if_index, false, "", hex(0xf0f0f0), 14.0);
    let cats: Vec<String> = CATEGORIES.iter().map(|c| c.0.to_string()).collect();
    kit::combo(ui, r(421.0, 414.0, 604.0, 440.0), "cat", &mut app.st.network.cat_sel, &cats, &kit::COMBO_WHITE);

    let go = r(652.0, 334.0, 740.0, 422.0);
    let go_resp = kit::hotspot(ui, go);
    app.assets.image(ui, "u2025__GoButtonNetSelection.Image", go);
    if go_resp.on_hover_text("Hálózati profil beállítása az InterfaceIndex alapján").clicked() {
        let idx = app.st.network.if_index.trim().to_owned();
        if idx.parse::<u32>().is_err() {
            app.set_status("Hiba: Adj meg egy InterfaceIndex számot (lásd a bal oldali listát).", false);
        } else {
            let (label, cat) = CATEGORIES[app.st.network.cat_sel];
            app.set_status(format!("Profil: {idx} → {label}..."), true);
            ps_job(app, "go", format!("Set-NetConnectionProfile -InterfaceIndex {idx} -NetworkCategory {cat}"));
        }
    }

    kit::text(ui, p(839.0, 337.0), Align2::CENTER_CENTER, "Hálózat", 13.0, Fam::Bold, kit::WHITE);
    kit::text(ui, p(839.0, 369.0), Align2::CENTER_CENTER, "I/O", 13.0, Fam::Bold, kit::WHITE);
    let io = app.st.network.io_on;
    if kit::toggle(ui, &app.assets, r(881.0, 331.0, 957.0, 370.0), Some(io), false).on_hover_text("A kiválasztott (vagy InterfaceIndex szerinti) adapter be/ki").clicked() {
        let target = match app.st.network.if_index.trim().parse::<u32>() {
            Ok(i) => format!("-InterfaceIndex {i}"),
            Err(_) => format!("-Name {}", psq(names.get(sel).map(String::as_str).unwrap_or("*"))),
        };
        app.st.network.io_on = !io;
        let script = if io {
            format!("Get-NetAdapter {target} | Disable-NetAdapter -Confirm:$false")
        } else {
            format!("Get-NetAdapter {target} | Enable-NetAdapter -Confirm:$false")
        };
        ps_job(app, "io", script);
    }
    kit::text(ui, p(839.0, 422.0), Align2::CENTER_CENTER, "IPV6\ntiltás", 13.0, Fam::Bold, kit::WHITE);
    app.toggle(ui, r(883.0, 399.0, 957.0, 438.0), "net_ipv6");

    // ---------------------------------------------------------------- VPN
    kit::panel(ui, r(28.0, 504.0, 988.0, 686.0), a, b, kit::Dir::Down);
    kit::divider(ui, r(329.0, 512.0, 339.0, 680.0), hex(0xc8a020), hex(0x6a2ad8));
    kit::divider(ui, r(710.0, 512.0, 720.0, 680.0), hex(0xc8a020), hex(0x6a2ad8));

    app.assets.image(ui, "u2025__PictureBox12.Image", r(48.0, 522.0, 112.0, 586.0));
    kit::text(ui, p(215.0, 541.0), Align2::CENTER_CENTER, "Wireguard telepítve:", 15.0, Fam::Regular, kit::WHITE);
    app.assets.image(ui, if app.st.network.wg_installed { "u2025__PictureBox7.Image" } else { "u2025__PictureBox5.Image" }, r(285.0, 534.0, 309.0, 552.0));
    let mut rb = kit::RED_BTN;
    rb.size = 13.0;
    if kit::button(ui, r(159.0, 577.0, 311.0, 610.0), "WireGuard telepítése", &rb).clicked() {
        app.run("WireGuard telepítése", vec![super::install::winget_action("WireGuard.WireGuard", "WireGuard", app.st.install.silent)]);
    }
    if kit::button(ui, r(39.0, 626.0, 213.0, 667.0), "Wireguard config\ngenerálás", &rb).clicked() {
        app.st.network.wg_open = true;
    }
    if kit::button(ui, r(235.0, 626.0, 310.0, 667.0), "GUI indít", &rb).clicked() {
        app.run("WireGuard", vec![Action::open("%ProgramFiles%\\WireGuard\\wireguard.exe")]);
    }

    app.assets.image(ui, "u2025__PictureBox1.Image", r(377.0, 522.0, 437.0, 588.0));
    kit::text(ui, p(539.0, 541.0), Align2::CENTER_CENTER, "OpenVPN telepítve:", 15.0, Fam::Regular, kit::WHITE);
    app.assets.image(ui, if app.st.network.ovpn_installed { "u2025__PictureBox8.Image" } else { "u2025__PictureBox6.Image" }, r(633.0, 534.0, 657.0, 552.0));
    let ov: Vec<String> = OVPN.iter().map(|s| s.to_string()).collect();
    let mut cs = kit::COMBO_WHITE;
    cs.size = 12.5;
    kit::combo(ui, r(453.0, 575.0, 580.0, 597.0), "ovpn", &mut app.st.network.ovpn_sel, &ov, &cs);
    let mut bo = kit::BLUE_ORANGE;
    bo.size = 13.0;
    if kit::button(ui, r(604.0, 577.0, 679.0, 598.0), "Telepít", &bo).clicked() {
        let (id, name) = ("OpenVPNTechnologies.OpenVPN", "OpenVPN");
        app.run(format!("{name} telepítése"), vec![super::install::winget_action(id, name, app.st.install.silent)]);
    }
    if kit::button(ui, r(380.0, 622.0, 580.0, 664.0), "Konf mappa", &bo).clicked() {
        app.run("OpenVPN konfigurációs mappa", vec![Action::ps("$d=Join-Path $env:USERPROFILE 'OpenVPN\\config'; if(!(Test-Path $d)){New-Item $d -ItemType Directory -Force|Out-Null}; Start-Process explorer $d")]);
    }
    if kit::button(ui, r(604.0, 624.0, 679.0, 646.0), "GUI indít", &bo).clicked() {
        app.run("OpenVPN GUI", vec![Action::open("%ProgramFiles%\\OpenVPN\\bin\\openvpn-gui.exe")]);
    }

    let mut gn = kit::GREEN_NAVY;
    gn.size = 13.5;
    if kit::button(ui, r(733.0, 528.0, 976.0, 556.0), "Hálózati kapcsolatok", &gn).clicked() {
        app.run("Hálózati kapcsolatok", vec![Action::exe("control", &["ncpa.cpl"])]);
    }
    if kit::button(ui, r(733.0, 577.0, 976.0, 620.0), "Hálózati késleltetés ellenőrzés\n(x64)", &gn).clicked() {
        app.run("Késleltetés mérése", vec![Action::console("title Hálózati késleltetés & ping -n 20 1.1.1.1 & ping -n 20 8.8.8.8")]);
    }
    if kit::button(ui, r(733.0, 639.0, 976.0, 667.0), "Hálózati forgalom ellenőrzés (x64)", &gn).clicked() {
        app.run("Erőforrás-figyelő", vec![Action::spawn("resmon.exe", &[])]);
    }
}

/// WireGuard kliens konfiguráció generálása.
pub fn wg_window(app: &mut App, ctx: &egui::Context) {
    if !app.st.network.wg_open {
        return;
    }
    let mut open = true;
    let mut gen_keys = false;
    let mut save = false;
    egui::Window::new("WireGuard config generálás").open(&mut open).collapsible(false).resizable(false).fixed_size([480.0, 330.0]).show(ctx, |ui| {
        let f = &mut app.st.network.wg;
        egui::Grid::new("wg").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            for (label, v) in [
                ("Név", &mut f.name),
                ("Cím (Address)", &mut f.address),
                ("DNS", &mut f.dns),
                ("Szerver publikus kulcsa", &mut f.peer_key),
                ("Végpont (host:port)", &mut f.endpoint),
                ("AllowedIPs", &mut f.allowed),
            ] {
                ui.label(label);
                ui.add(egui::TextEdit::singleline(v).desired_width(300.0));
                ui.end_row();
            }
            ui.label("Privát kulcs");
            ui.add(egui::TextEdit::singleline(&mut f.private_key).desired_width(300.0).password(true));
            ui.end_row();
            ui.label("Publikus kulcs");
            ui.label(egui::RichText::new(if f.public_key.is_empty() { "—" } else { &f.public_key }).monospace());
            ui.end_row();
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Kulcspár generálása (wg.exe)").clicked() {
                gen_keys = true;
            }
            if ui.button("Mentés .conf fájlba").clicked() {
                save = true;
            }
        });
    });
    app.st.network.wg_open = open;
    if gen_keys {
        if exec::NATIVE {
            app.runner.job(Tag::Page(Page::Network, "keys"), || {
                exec::ps_query("$wg=\"$env:ProgramFiles\\WireGuard\\wg.exe\"; if(!(Test-Path $wg)){ throw 'A WireGuard nincs telepítve' }; $k=& $wg genkey; $p=$k | & $wg pubkey; \"$k|$p\"")
            });
        } else {
            app.runner.job(Tag::Page(Page::Network, "keys"), || {
                let k = std::process::Command::new("wg").arg("genkey").output().map_err(|_| "a wg parancs nem található".to_string())?;
                let key = String::from_utf8_lossy(&k.stdout).trim().to_owned();
                let mut child = std::process::Command::new("wg").arg("pubkey").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().map_err(|e| e.to_string())?;
                use std::io::Write;
                child.stdin.take().ok_or("stdin")?.write_all(key.as_bytes()).map_err(|e| e.to_string())?;
                let out = child.wait_with_output().map_err(|e| e.to_string())?;
                Ok(format!("{key}|{}", String::from_utf8_lossy(&out.stdout).trim()))
            });
        }
    }
    if save {
        let f = &app.st.network.wg;
        let conf = wg_conf(f);
        let dir = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).map(std::path::PathBuf::from).unwrap_or_default().join("Documents");
        let path = dir.join(format!("{}.conf", if f.name.trim().is_empty() { "wg0" } else { f.name.trim() }));
        match std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, conf)) {
            Ok(()) => app.set_status(format!("Mentve: {} – importáld a WireGuard GUI-ban", path.display()), true),
            Err(e) => app.set_status(format!("Hiba: Mentés: {e}"), false),
        }
    }
}

fn wg_conf(f: &WgForm) -> String {
    format!(
        "[Interface]\r\nPrivateKey = {}\r\nAddress = {}\r\nDNS = {}\r\n\r\n[Peer]\r\nPublicKey = {}\r\nAllowedIPs = {}\r\nEndpoint = {}\r\nPersistentKeepalive = 25\r\n",
        f.private_key.trim(),
        f.address.trim(),
        f.dns.trim(),
        f.peer_key.trim(),
        f.allowed.trim(),
        f.endpoint.trim()
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn wg_conf_has_sections() {
        let f = super::WgForm { private_key: "K".into(), address: "10.0.0.2/32".into(), endpoint: "vpn.example:51820".into(), ..Default::default() };
        let c = super::wg_conf(&f);
        assert!(c.starts_with("[Interface]"));
        assert!(c.contains("Endpoint = vpn.example:51820"));
    }
}
