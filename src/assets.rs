//! Beágyazott képek kezelése. A képek az `assets/` mappából a fordítás során
//! bekerülnek a binárisba (`embedded.rs`), és lustán, első használatkor
//! alakulnak egui-textúrává.
//!
//! A nevek az eredeti `2HB FoxComm` erőforrás-neveket követik, például:
//! - `bg_home`, `bg_page` – háttérképek
//! - `u2012__Seclogo.Image` – a főoldali SECTIGO jelvény

use std::cell::RefCell;
use std::collections::HashMap;

use egui::{Color32, Rect, TextureHandle, TextureOptions, Ui, pos2};

use crate::embedded::EMBEDDED;

#[derive(Default)]
pub struct Assets {
    tex: RefCell<HashMap<String, TextureHandle>>,
    missing: RefCell<Vec<String>>,
}

fn decode(name: &str, bytes: &[u8]) -> Option<egui::ColorImage> {
    match image::load_from_memory(bytes) {
        Ok(img) => {
            let img = img.to_rgba8();
            let (w, h) = img.dimensions();
            Some(egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw()))
        }
        Err(e) => {
            eprintln!("2HB FoxComm: kép dekódolási hiba ({name}): {e}");
            None
        }
    }
}

impl Assets {
    pub fn load(_ctx: &egui::Context) -> Self {
        Self::default()
    }

    /// Textúra lekérése név alapján (lusta betöltés).
    pub fn tex(&self, ctx: &egui::Context, name: &str) -> Option<TextureHandle> {
        if let Some(t) = self.tex.borrow().get(name) {
            return Some(t.clone());
        }
        let bytes = EMBEDDED.iter().find(|(n, _)| *n == name).map(|(_, b)| *b);
        let Some(bytes) = bytes else {
            let mut m = self.missing.borrow_mut();
            if !m.iter().any(|x| x == name) {
                m.push(name.to_string());
                eprintln!("2HB FoxComm: hiányzó beágyazott kép: {name}");
            }
            return None;
        };
        let img = decode(name, bytes)?;
        let tex = ctx.load_texture(name, img, TextureOptions::LINEAR);
        self.tex.borrow_mut().insert(name.to_string(), tex.clone());
        Some(tex)
    }

    /// Kép kirajzolása a téglalapba illesztve, arányt tartva, középre.
    pub fn image(&self, ui: &Ui, name: &str, rect: Rect) -> bool {
        self.image_tint(ui, name, rect, Color32::WHITE)
    }

    /// Kép kirajzolása színezéssel (pl. áttetsző állapothoz).
    pub fn image_tint(&self, ui: &Ui, name: &str, rect: Rect, tint: Color32) -> bool {
        let Some(tex) = self.tex(ui.ctx(), name) else { return false };
        fit_tint(ui, &tex, rect, tint);
        true
    }

    /// Kép kirajzolása a téglalap teljes kitöltésével (a kilógó rész levágva).
    pub fn cover(&self, ui: &Ui, name: &str, rect: Rect) -> bool {
        let Some(tex) = self.tex(ui.ctx(), name) else { return false };
        cover_tex(ui, &tex, rect);
        true
    }

    /// Kép kirajzolása a téglalap teljes kitöltésével, aránytartás nélkül
    /// (WinForms `StretchImage` mód).
    pub fn image_stretch(&self, ui: &Ui, name: &str, rect: Rect) -> bool {
        let Some(tex) = self.tex(ui.ctx(), name) else { return false };
        ui.painter().image(tex.id(), rect, UV, Color32::WHITE);
        true
    }

    /// Kép kirajzolása természetes méretben, bal-felső sarokkal a `pos`-nál.
    #[allow(dead_code)]
    pub fn at(&self, ui: &Ui, name: &str, pos: egui::Pos2) -> bool {
        let Some(tex) = self.tex(ui.ctx(), name) else { return false };
        let [w, h] = tex.resolution();
        let r = Rect::from_min_size(pos, egui::vec2(w as f32, h as f32));
        fit(ui, &tex, r);
        true
    }
}

const UV: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));

/// Kép a téglalapba illesztve, arányt tartva, középre.
#[allow(dead_code)]
pub fn fit(ui: &Ui, tex: &TextureHandle, rect: Rect) {
    fit_tint(ui, tex, rect, Color32::WHITE);
}

/// Kép a téglalapba illesztve, arányt tartva, középre, színezéssel.
pub fn fit_tint(ui: &Ui, tex: &TextureHandle, rect: Rect, tint: Color32) {
    let [w, h] = tex.resolution();
    let scale = (rect.width() / w as f32).min(rect.height() / h as f32);
    let r = Rect::from_center_size(rect.center(), egui::vec2(w as f32 * scale, h as f32 * scale));
    ui.painter().image(tex.id(), r, UV, tint);
}

/// Kép a téglalap teljes kitöltésével (a kilógó rész levágva).
pub fn cover_tex(ui: &Ui, tex: &TextureHandle, rect: Rect) {
    let [w, h] = tex.resolution();
    let (iw, ih) = (w as f32, h as f32);
    let (ra, ia) = (rect.width() / rect.height(), iw / ih);
    let uv = if ia > ra {
        let u = ra / ia;
        Rect::from_min_max(pos2((1.0 - u) / 2.0, 0.0), pos2((1.0 + u) / 2.0, 1.0))
    } else {
        let v = ia / ra;
        Rect::from_min_max(pos2(0.0, (1.0 - v) / 2.0), pos2(1.0, (1.0 + v) / 2.0))
    };
    ui.painter().image(tex.id(), rect, uv, Color32::WHITE);
}
