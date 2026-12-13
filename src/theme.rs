use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, Stroke};
use std::sync::Arc;

pub const INK: Color32 = Color32::from_rgb(0x1C, 0x22, 0x30);
pub const SURFACE: Color32 = Color32::from_rgb(0x25, 0x2C, 0x3B);
pub const LINE: Color32 = Color32::from_rgb(0x34, 0x3C, 0x4E);
pub const BONE: Color32 = Color32::from_rgb(0xE4, 0xDF, 0xD2);
pub const MUTED: Color32 = Color32::from_rgb(0x93, 0x96, 0x9E);
pub const AMBER: Color32 = Color32::from_rgb(0xF0, 0xB2, 0x3A);
pub const SAGE: Color32 = Color32::from_rgb(0x8D, 0xB5, 0x92);
pub const RISK: Color32 = Color32::from_rgb(0xD3, 0x62, 0x5A);

pub fn display() -> FontFamily {
    FontFamily::Name("display".into())
}

pub fn d(size: f32) -> FontId {
    FontId::new(size, display())
}

pub fn b(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

fn load(path: &str) -> Option<Vec<u8>> {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    std::fs::read(format!(r"{windir}\Fonts\{path}")).ok()
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    if let Some(bytes) = load("bahnschrift.ttf") {
        fonts.font_data.insert("bahn".into(), Arc::new(FontData::from_owned(bytes)));
        fonts.families.insert(display(), vec!["bahn".into()]);
    } else {
        fonts.families.insert(display(), fonts.families[&FontFamily::Proportional].clone());
    }
    if let Some(bytes) = load("segoeui.ttf") {
        fonts.font_data.insert("segoe".into(), Arc::new(FontData::from_owned(bytes)));
        fonts.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "segoe".into());
    }
    ctx.set_fonts(fonts);

    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut_of(egui::Theme::Dark, |s| {
        let v = &mut s.visuals;
        *v = egui::Visuals::dark();
        v.panel_fill = INK;
        v.window_fill = SURFACE;
        v.extreme_bg_color = INK;
        v.override_text_color = Some(BONE);
        v.selection.bg_fill = AMBER.gamma_multiply(0.35);
        v.selection.stroke = Stroke::new(1.0, AMBER);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
            w.corner_radius = 3.into();
        }
        v.widgets.inactive.weak_bg_fill = SURFACE;
        v.widgets.inactive.bg_fill = SURFACE;
        v.widgets.hovered.weak_bg_fill = LINE;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, MUTED);
        v.widgets.active.weak_bg_fill = LINE;
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(12.0, 6.0);
        s.text_styles.insert(egui::TextStyle::Body, b(14.5));
        s.text_styles.insert(egui::TextStyle::Button, b(14.0));
        s.text_styles.insert(egui::TextStyle::Small, b(12.5));
        s.text_styles.insert(egui::TextStyle::Heading, d(22.0));
    });
}
