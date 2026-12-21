//! Tartománykezelő: gépnév, tartományba lépés/kilépés, hálózati adatok.

use egui::{Align2, Ui};

use crate::app::{App, Page, Tag};
use crate::exec::{self, Action, psq};
use crate::kit::{self, Fam, hex, p, r};

pub struct State {
    new_name: String,
    domain: String,
    user: String,
    pass: String,
    join: bool,
    dom: String,
    lan: String,
    mask: String,
    gw: String,
    public: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            new_name: String::new(),
            domain: String::new(),
            user: String::new(),
            pass: String::new(),
            join: true,
            dom: "...".into(),
            lan: "...".into(),
            mask: "...".into(),
            gw: "...".into(),
            public: "...".into(),
        }
    }
}

const INFO: &str = "$cs=Get-CimInstance Win32_ComputerSystem; \
$c=Get-NetIPConfiguration | Where-Object { $_.IPv4DefaultGateway } | Select-Object -First 1; \
$ip=$c.IPv4Address | Select-Object -First 1; \
[pscustomobject]@{dom=$cs.Domain; ip=$ip.IPAddress; prefix=$ip.PrefixLength; gw=$c.IPv4DefaultGateway.NextHop} | ConvertTo-Json -Compress";

pub fn load(app: &mut App) {
    if exec::NATIVE {
        app.runner.job(Tag::Page(Page::Domain, "info"), || exec::ps_query(INFO));
    } else {
        let (ip, prefix) = app.sys.primary_ipv4().unwrap_or(("0.0.0.0".into(), 0));
        let st = &mut app.st.domain;
        st.dom = "WORKGROUP".into();
        st.lan = ip;
        st.mask = crate::sys::mask(prefix);
        app.runner.job(Tag::Page(Page::Domain, "gw"), || {
            let out = std::process::Command::new("ip").args(["route", "show", "default"]).output().map_err(|e| e.to_string())?;
            let s = String::from_utf8_lossy(&out.stdout).into_owned();
            Ok(s.split_whitespace().skip_while(|w| *w != "via").nth(1).unwrap_or("").to_owned())
        });
    }
    app.runner.job(Tag::Page(Page::Domain, "wan"), || {
        let out = exec::hidden(&mut std::process::Command::new("curl")).args(["-s", "--max-time", "6", "https://api.ipify.org"]).output().map_err(|e| e.to_string())?;
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    });
}

pub fn on_result(app: &mut App, what: &str, result: Result<String, String>) {
    match what {
        "info" => {
            let Ok(out) = result else {
                let (ip, prefix) = app.sys.primary_ipv4().unwrap_or(("0.0.0.0".into(), 0));
                let st = &mut app.st.domain;
                st.dom = std::env::var("USERDOMAIN").unwrap_or_else(|_| "WORKGROUP".into());
                st.lan = ip;
                st.mask = crate::sys::mask(prefix);
                st.gw = "-".into();
                return;
            };
            let v = super::json_list(&out).into_iter().next().unwrap_or_default();
            let st = &mut app.st.domain;
            st.dom = super::jstr(&v, "dom");
            st.lan = super::jstr(&v, "ip");
            st.mask = v.get("prefix").and_then(|x| x.as_u64()).map(|p| crate::sys::mask(p as u8)).unwrap_or_default();
            st.gw = super::jstr(&v, "gw");
        }
        "gw" => app.st.domain.gw = result.unwrap_or_default(),
        "wan" => app.st.domain.public = result.unwrap_or_else(|_| "nem elérhető".into()),
        "join" => match result {
            Ok(_) => app.set_status("Tartomány művelet kész – a változás újraindítás után lép életbe.", true),
            Err(e) => app.set_status(format!("Hiba: Tartomány: {e}"), false),
        },
        _ => {}
    }
}

/// Tartományba lépés / kilépés; a jelszó környezeti változóban megy át, nem a parancssorban.
fn domain_job(app: &mut App) {
    let st = &app.st.domain;
    let (domain, user, pass, join) = (st.domain.trim().to_owned(), st.user.trim().to_owned(), st.pass.clone(), st.join);
    if join && (domain.is_empty() || user.is_empty()) {
        app.set_status("Hiba: Add meg a tartománynevet és a felhasználónevet.", false);
        return;
    }
    let cred = format!("$cred=New-Object System.Management.Automation.PSCredential({}, (ConvertTo-SecureString $env:FF_PASS -AsPlainText -Force));", psq(&user));
    let script = if join {
        format!("{cred} Add-Computer -DomainName {} -Credential $cred -Force", psq(&domain))
    } else if user.is_empty() {
        "Remove-Computer -WorkgroupName WORKGROUP -Force".to_owned()
    } else {
        format!("{cred} Remove-Computer -UnjoinDomainCredential $cred -WorkgroupName WORKGROUP -Force")
    };
    app.st.domain.pass.clear();
    app.set_status(if join { "Belépés a tartományba..." } else { "Kilépés a tartományból..." }, true);
    app.runner.job(Tag::Page(Page::Domain, "join"), move || {
        if !exec::NATIVE {
            std::thread::sleep(std::time::Duration::from_millis(300));
            return Ok("[szimuláció]".into());
        }
        let out = exec::hidden(&mut std::process::Command::new("powershell"))
            .args(["-NoProfile", "-NonInteractive", "-EncodedCommand", &exec::ps_encode(&script)])
            .env("FF_PASS", pass)
            .output()
            .map_err(|e| e.to_string())?;
        if out.status.success() { Ok(String::from_utf8_lossy(&out.stdout).into_owned()) } else { Err(String::from_utf8_lossy(&out.stderr).lines().next().unwrap_or("hiba").to_owned()) }
    });
}

pub fn show(app: &mut App, ui: &mut Ui) {
    // felső sáv
    let top = r(24.0, 38.0, 994.0, 82.0);
    ui.painter().rect_filled(top, 8.0, egui::Color32::from_rgba_unmultiplied(4, 2, 8, 170));
    kit::grad_border(ui, top, 8.0, 2.0, hex(0xd8701a), hex(0xa85a1a), kit::Dir::Right);
    let dg = kit::DARK_GREEN;
    if kit::button(ui, r(163.0, 47.0, 360.0, 73.0), "Szerver és tartomány", &dg).clicked() {
        app.run("Számítógépnév / tartomány", vec![Action::spawn("SystemPropertiesComputerName.exe", &[])]);
    }
    if kit::button(ui, r(400.0, 47.0, 633.0, 73.0), "Route tábla szerkesztése", &dg).clicked() {
        app.run("Útválasztási tábla", vec![Action::console("title Route tábla & route print & echo. & echo Szerkesztés: route add / route delete (rendszergazdaként)")]);
    }
    if kit::button(ui, r(672.0, 47.0, 877.0, 73.0), "Portok konfigurálása", &dg).clicked() {
        app.run("Tűzfal szabályok", vec![Action::open("wf.msc")]);
    }

    crate::app::header(app, ui, 137.0);

    // ---------------------------------------------------------------- gépnév + tartomány
    kit::plain_panel(ui, r(22.0, 177.0, 998.0, 369.0));
    for x in [324.0, 697.0] {
        kit::divider(ui, r(x, 188.0, x + 10.0, 354.0), hex(0x8a2ae8), hex(0x5a1aa8));
    }
    kit::text(ui, p(172.0, 205.0), Align2::CENTER_CENTER, "A számítógép neve:", 15.0, Fam::Regular, hex(0x9a7ae8));
    kit::text(ui, p(170.0, 231.0), Align2::CENTER_CENTER, &app.sys.host.to_uppercase(), 13.5, Fam::Regular, hex(0xe8d81a));
    kit::text(ui, p(178.0, 259.0), Align2::CENTER_CENTER, "Adja meg az új gépnevet", 18.0, Fam::Regular, hex(0x2a9af0));
    kit::field(ui, r(50.0, 277.0, 295.0, 302.0), &mut app.st.domain.new_name, false, "", hex(0xf0f0f0), 15.0);
    if kit::button(ui, r(85.0, 321.0, 272.0, 350.0), "Számítógép átnevezése", &kit::GREEN_FILL).clicked() {
        let name = app.st.domain.new_name.trim().to_owned();
        let valid = !name.is_empty() && name.len() <= 15 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') && !name.chars().all(|c| c.is_ascii_digit());
        if valid {
            app.run_confirmed(
                "Számítógép átnevezése",
                &format!("A gép új neve „{name}” lesz; a változás újraindítás után lép életbe. Folytatod?"),
                format!("Átnevezés: {name}"),
                vec![Action::ps(format!("Rename-Computer -NewName {} -Force", psq(&name)))],
            );
        } else {
            app.set_status("Hiba: Érvénytelen gépnév (max. 15 karakter: betű, szám, kötőjel).", false);
        }
    }

    kit::text(ui, p(512.0, 203.0), Align2::CENTER_CENTER, "Tartománynév", 18.0, Fam::Regular, hex(0x2a9af0));
    kit::field(ui, r(401.0, 218.0, 626.0, 243.0), &mut app.st.domain.domain, false, "tartomanyomneve.hu", hex(0xe8862a), 15.0);
    kit::text(ui, p(512.0, 262.0), Align2::CENTER_CENTER, "Felhasználónév", 18.0, Fam::Regular, hex(0x2a9af0));
    kit::field(ui, r(399.0, 277.0, 624.0, 302.0), &mut app.st.domain.user, false, "", hex(0xf0f0f0), 15.0);
    kit::text(ui, p(512.0, 320.0), Align2::CENTER_CENTER, "Jelszó", 18.0, Fam::Regular, hex(0x2a9af0));
    kit::field(ui, r(399.0, 333.0, 624.0, 358.0), &mut app.st.domain.pass, true, "", hex(0xf0f0f0), 15.0);

    let join = app.st.domain.join;
    if kit::radio(ui, p(767.0, 219.0), join, "Belépés a tartományba", if join { hex(0x1a9a1a) } else { hex(0x9a9aa4) }).clicked() {
        app.st.domain.join = true;
    }
    if kit::radio(ui, p(767.0, 260.0), !join, "Kilépés a tartományból", if !join { hex(0x1a9a1a) } else { hex(0x9a9aa4) }).clicked() {
        app.st.domain.join = false;
    }
    if kit::button(ui, r(769.0, 293.0, 948.0, 327.0), if join { "BELÉPÉS" } else { "KILÉPÉS" }, &kit::RED_GREEN).clicked() {
        domain_job(app);
    }

    // ---------------------------------------------------------------- kapcsolók + adatok
    kit::plain_panel(ui, r(22.0, 394.0, 998.0, 626.0));
    for x in [324.0, 697.0] {
        kit::divider(ui, r(x, 410.0, x + 10.0, 610.0), hex(0x8a2ae8), hex(0x5a1aa8));
    }
    let toggles = [("dom_srvlink", 421.0, "Szervermodulok\nparancsikonja az asztalon"), ("dom_router", 492.0, "IP-Enable-Router\nfunkció"), ("dom_srvmgr", 558.0, "Kiszolgálókezelő\ntiltása indításkor")];
    for (id, y, label) in toggles {
        kit::text(ui, p(143.0, y + 19.0), Align2::CENTER_CENTER, label, 13.0, Fam::Regular, hex(0xd8d8e0));
        app.toggle(ui, r(219.0, y, 303.0, y + 36.0), id);
    }

    let st = &app.st.domain;
    let host = app.sys.host.to_uppercase();
    let rows = [
        ("Tartomány:", st.dom.as_str()),
        ("PC név:", host.as_str()),
        ("LAN IP:", st.lan.as_str()),
        ("Hál. maszk:", st.mask.as_str()),
        ("Átjáró:", st.gw.as_str()),
        ("Publikus IP:", st.public.as_str()),
    ];
    for (i, (label, value)) in rows.iter().enumerate() {
        let y = [433.0, 464.0, 493.0, 521.0, 549.0, 577.0][i];
        kit::text(ui, p(466.0, y), Align2::RIGHT_CENTER, label, 13.5, Fam::Regular, hex(0x2a8ae8));
        kit::text(ui, p(488.0, y), Align2::LEFT_CENTER, value, 13.5, Fam::Regular, hex(0xe8862a));
    }
    let gw = st.gw.clone();

    let gf = kit::GREEN_FILL;
    if kit::button(ui, r(766.0, 438.0, 946.0, 466.0), "Ethernet kapcsolatok", &gf).clicked() {
        app.run("Hálózati kapcsolatok", vec![Action::exe("control", &["ncpa.cpl"])]);
    }
    if kit::button(ui, r(766.0, 492.0, 946.0, 520.0), "Router megnyitása", &gf).clicked() {
        if gw.parse::<std::net::Ipv4Addr>().is_ok() {
            app.run(format!("Router: {gw}"), vec![Action::open(format!("http://{gw}"))]);
        } else {
            app.set_status("Hiba: Az átjáró címe nem ismert.", false);
        }
    }
    if kit::button(ui, r(766.0, 547.0, 946.0, 575.0), "Hál. forgalom monitor", &gf).clicked() {
        app.run("Erőforrás-figyelő", vec![Action::spawn("resmon.exe", &[])]);
    }
}
