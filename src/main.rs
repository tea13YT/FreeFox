//! 2HB FoxComm 5.1 Lunava Next – Windows konfigurációs központ Rustban.
//!
//! Fix méretű (1019×769) ablak, saját címsorral. Minden oldal abszolút
//! koordinátákkal épül fel, így az elrendezés pontosan követi a mintát.

#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod app;
mod assets;
mod art;
mod embedded;
mod exec;
mod kit;
mod pages;
mod shot;
mod sys;
mod tweaks;

use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily};

pub const APP_NAME: &str = "2HB FoxComm 5.1";
pub const APP_VERSION: &str = "5.1";
pub const BUILD: &str = "26.1.0.A.2603";
pub const HEADER: &str = "2HB FoxComm 5.1 Lunava Next";
/// A címsor statikus felirata – az eredetiben is beégetett szöveg.
pub const TITLE_LINE: &str = "2HB FoxComm 5.1 - Windows 11 Pro | Build: 26.1.0.A.2603 |";

pub const WIN_W: f32 = 1019.0;
pub const WIN_H: f32 = 769.0;

/// Ablakikon (tálca, Alt+Tab). Az exe ikonját a `build.rs` ágyazza be.
const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(ICON_PNG).expect("hibás beágyazott ikon");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_icon(icon)
            .with_inner_size([WIN_W, WIN_H])
            .with_min_inner_size([WIN_W, WIN_H])
            .with_max_inner_size([WIN_W, WIN_H])
            .with_resizable(false)
            .with_decorations(false),
        ..Default::default()
    };
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|cc| {
            install_fonts(&cc.egui_ctx);
            Ok(Box::new(app::App::new(cc)))
        }),
    )
}

/// Az első létező fájl a jelöltek közül.
fn first_font(cands: &[&str]) -> Option<Vec<u8>> {
    cands.iter().find_map(|p| std::fs::read(p).ok())
}

/// Rendszerbetűk betöltése futásidőben: Windows alatt Verdana/Tahoma (mint a
/// minta), Linuxon a hasonló sans betűk. Ha semmi sincs, az egui beépített
/// betűi maradnak.
fn install_fonts(ctx: &egui::Context) {
    let mut defs = FontDefinitions::default();
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let w = |f: &str| format!("{windir}\\Fonts\\{f}");

    let regular = first_font(&[
        &w("verdana.ttf"),
        "Z:\\usr\\share\\wine\\fonts\\verdana.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
    ]);
    let bold = first_font(&[
        &w("verdanab.ttf"),
        "Z:\\usr\\share\\wine\\fonts\\verdanab.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    ]);
    let tahoma = first_font(&[
        &w("tahoma.ttf"),
        "Z:\\usr\\share\\wine\\fonts\\tahoma.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
    ]);
    let tahoma_bold = first_font(&[
        &w("tahomabd.ttf"),
        "Z:\\usr\\share\\wine\\fonts\\tahomabd.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
    ]);
    let serif = first_font(&[
        &w("georgia.ttf"),
        &w("cambria.ttc"),
        "/usr/share/fonts/noto/NotoSerif-Regular.ttf",
        "/usr/share/fonts/liberation/LiberationSerif-Regular.ttf",
    ]);
    let display = first_font(&[
        &w("ariblk.ttf"),
        &w("impact.ttf"),
        "/usr/share/fonts/noto/NotoSans-Black.ttf",
        "/usr/share/fonts/noto/NotoSans-ExtraBold.ttf",
        "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    ]);
    let italic = first_font(&[
        &w("georgiaz.ttf"),
        &w("timesbi.ttf"),
        "/usr/share/fonts/noto/NotoSerif-BoldItalic.ttf",
        "/usr/share/fonts/liberation/LiberationSerif-BoldItalic.ttf",
    ]);

    let base: Vec<String> = defs.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let mut add = |name: &str, data: Option<Vec<u8>>, family: FontFamily, primary_for_prop: bool| {
        let mut chain = Vec::new();
        if let Some(bytes) = data {
            defs.font_data.insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
            chain.push(name.to_owned());
        }
        chain.extend(base.iter().cloned());
        if primary_for_prop {
            defs.families.insert(FontFamily::Proportional, chain);
        } else {
            defs.families.insert(family, chain);
        }
    };
    add("ff-regular", regular, FontFamily::Proportional, true);
    add("ff-bold", bold, FontFamily::Name("bold".into()), false);
    add("ff-tahoma", tahoma, FontFamily::Name("tahoma".into()), false);
    add("ff-tahoma-bold", tahoma_bold, FontFamily::Name("tahoma-bold".into()), false);
    add("ff-serif", serif, FontFamily::Name("serif".into()), false);
    add("ff-display", display, FontFamily::Name("display".into()), false);
    add("ff-italic", italic, FontFamily::Name("italic".into()), false);
    ctx.set_fonts(defs);
}
