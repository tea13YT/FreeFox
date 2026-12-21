//! Fejlesztői képernyőkép-mód: `FREEFOX_SHOTS=<mappa>` esetén a program
//! végiglép minden oldalon, mindegyikről PPM képet ment, majd kilép.
//! A mintaképekkel való pixelszintű összevetéshez készült.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::app::{App, Page};

pub const PAGES: [Page; 13] = [
    Page::Home,
    Page::Ads,
    Page::Install,
    Page::Theme,
    Page::Special,
    Page::Admin,
    Page::Security,
    Page::Apps,
    Page::Network,
    Page::Domain,
    Page::Drivers,
    Page::About,
    Page::Tools,
];

pub struct Shooter {
    dir: PathBuf,
    idx: usize,
    frames: u32,
    pending: Option<Arc<AtomicBool>>,
}

impl Shooter {
    pub fn from_env() -> Option<Self> {
        let dir = PathBuf::from(std::env::var_os("FREEFOX_SHOTS")?);
        std::fs::create_dir_all(&dir).ok()?;
        Some(Self { dir, idx: 0, frames: 0, pending: None })
    }
}

/// Minden képkockában hívandó; igaz, ha a mód aktív.
pub fn tick(app: &mut App, ctx: &egui::Context) {
    let Some(mut sh) = app.shooter.take() else { return };
    ctx.request_repaint();
    if let Some(done) = &sh.pending {
        if done.load(Ordering::SeqCst) {
            sh.pending = None;
            sh.idx += 1;
            sh.frames = 0;
        } else {
            app.shooter = Some(sh);
            return;
        }
    }
    let Some(&page) = PAGES.get(sh.idx) else {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        return;
    };
    if sh.frames == 0 {
        app.go(page);
    }
    sh.frames += 1;
    if sh.frames > 40 {
        let path = sh.dir.join(format!("{:02}_{page:?}.ppm", sh.idx));
        let done = Arc::new(AtomicBool::new(false));
        let flag = done.clone();
        ctx.request_screenshot(move |img| {
            let [w, h] = img.resolution();
            let mut data = format!("P6\n{w} {h}\n255\n").into_bytes();
            for px in img.pixels() {
                data.extend_from_slice(&[px.r(), px.g(), px.b()]);
            }
            let _ = std::fs::write(path, data);
            flag.store(true, Ordering::SeqCst);
        });
        sh.pending = Some(done);
    }
    app.shooter = Some(sh);
}
