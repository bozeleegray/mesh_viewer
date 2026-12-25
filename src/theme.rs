//! The look of the program: leather panels, gold trim, crimson accents and parchment
//! for catalog entries, with a carved capital font for headings.

use std::sync::Arc;
use three_d::egui;
use three_d::egui::style::WidgetVisuals;
use three_d::egui::{Button, Color32, FontData, FontDefinitions, FontFamily, FontId, RichText, Rounding, Stroke, TextStyle};

pub const INK: Color32 = Color32::from_rgb(20, 14, 11);
pub const LEATHER: Color32 = Color32::from_rgb(36, 26, 20);
/// Behind thumbnails.
pub const TILE: Color32 = Color32::from_rgb(66, 51, 39);
pub const TRIM: Color32 = Color32::from_rgb(98, 74, 48);
pub const TEXT: Color32 = Color32::from_rgb(228, 214, 186);
pub const BRIGHT: Color32 = Color32::from_rgb(255, 241, 212);
pub const GOLD: Color32 = Color32::from_rgb(232, 190, 96);
pub const CRIMSON: Color32 = Color32::from_rgb(134, 36, 30);
pub const PARCHMENT: Color32 = Color32::from_rgb(240, 228, 200);
/// Text on parchment.
pub const QUILL: Color32 = Color32::from_rgb(44, 29, 20);
pub const QUILL_WEAK: Color32 = Color32::from_rgb(104, 80, 58);
/// Headings on parchment.
pub const BLOOD: Color32 = Color32::from_rgb(112, 28, 18);

pub const GOOD: Color32 = Color32::from_rgb(140, 196, 118);
pub const WARN: Color32 = Color32::from_rgb(244, 176, 84);
pub const BAD: Color32 = Color32::from_rgb(255, 132, 108);

/// Tag colors, dark enough for light text.
const TINCTURES: [Color32; 12] = [
    Color32::from_rgb(128, 44, 40),
    Color32::from_rgb(140, 74, 34),
    Color32::from_rgb(125, 98, 32),
    Color32::from_rgb(92, 100, 40),
    Color32::from_rgb(58, 98, 56),
    Color32::from_rgb(44, 102, 94),
    Color32::from_rgb(60, 94, 120),
    Color32::from_rgb(66, 80, 138),
    Color32::from_rgb(102, 64, 124),
    Color32::from_rgb(126, 54, 90),
    Color32::from_rgb(112, 80, 56),
    Color32::from_rgb(90, 92, 98),
];

/// Always the same color for the same tag.
pub fn tag_color(tag: &str) -> Color32 {
    let mut h: u32 = 2166136261;
    for b in tag.to_lowercase().bytes() {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    TINCTURES[(h % TINCTURES.len() as u32) as usize]
}

fn display() -> FontFamily {
    FontFamily::Name("display".into())
}

pub fn display_font(size: f32) -> FontId {
    FontId::new(size, display())
}

/// Sets fonts, colors and spacing. Call once, before the first frame.
pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert("body".into(), FontData::from_static(include_bytes!("../assets/fonts/AlegreyaSans-Medium.ttf")));
    fonts.font_data.insert("display".into(), FontData::from_static(include_bytes!("../assets/fonts/Cinzel-Bold.ttf")));
    // egui's own fonts stay behind these for symbols.
    let body = fonts.families.entry(FontFamily::Proportional).or_default();
    body.insert(0, "body".into());
    let mut heads = body.clone();
    heads.insert(0, "display".into());
    fonts.families.insert(display(), heads);
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (TextStyle::Heading, display_font(19.0)),
        (TextStyle::Body, FontId::proportional(15.0)),
        (TextStyle::Button, FontId::proportional(15.0)),
        (TextStyle::Small, FontId::proportional(13.0)),
        (TextStyle::Monospace, FontId::monospace(12.5)),
    ]
    .into();
    style.spacing.button_padding = egui::vec2(7.0, 2.0);
    style.spacing.interact_size.y = 21.0;
    style.spacing.item_spacing = egui::vec2(7.0, 5.0);
    style.visuals = visuals();
    ctx.set_style(Arc::new(style));
}

fn widget(fill: Color32, border: Color32, text: Color32) -> WidgetVisuals {
    WidgetVisuals {
        bg_fill: fill,
        weak_bg_fill: fill,
        bg_stroke: Stroke::new(1.0_f32, border),
        rounding: Rounding::same(3.0),
        fg_stroke: Stroke::new(1.2_f32, text),
        expansion: 0.0,
    }
}

fn visuals() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.widgets.noninteractive = widget(LEATHER, TRIM, TEXT);
    v.widgets.noninteractive.weak_bg_fill = Color32::from_rgb(92, 74, 58); // weak text fades halfway to this
    v.widgets.inactive = widget(Color32::from_rgb(60, 43, 32), TRIM, TEXT);
    v.widgets.hovered = widget(Color32::from_rgb(84, 57, 40), GOLD, BRIGHT);
    v.widgets.active = widget(CRIMSON, GOLD, BRIGHT);
    v.widgets.open = widget(Color32::from_rgb(72, 50, 36), GOLD, BRIGHT);
    v.selection.bg_fill = CRIMSON;
    v.selection.stroke = Stroke::new(1.0_f32, BRIGHT);
    v.hyperlink_color = GOLD;
    v.extreme_bg_color = INK;
    v.faint_bg_color = Color32::from_rgb(44, 32, 25);
    v.code_bg_color = INK;
    v.warn_fg_color = WARN;
    v.error_fg_color = BAD;
    v.panel_fill = LEATHER;
    v.window_fill = LEATHER;
    v.window_stroke = Stroke::new(1.5_f32, Color32::from_rgb(168, 130, 68));
    v.window_rounding = Rounding::same(4.0);
    v.menu_rounding = Rounding::same(4.0);
    v.slider_trailing_fill = true;
    v
}

/// Title of a panel section.
pub fn section(text: impl Into<String>) -> RichText {
    RichText::new(text).font(display_font(14.0)).color(GOLD)
}

/// The main button of a panel or window.
pub fn primary(text: impl Into<String>) -> Button<'static> {
    Button::new(RichText::new(text).color(BRIGHT)).fill(CRIMSON).stroke(Stroke::new(1.0_f32, GOLD))
}

/// A tag as a rounded button; filled when `on`.
pub fn chip(ui: &mut egui::Ui, text: &str, tag: &str, on: bool) -> egui::Response {
    let base = tag_color(tag);
    let (fill, text_color, border) =
        if on { (base, BRIGHT, GOLD) } else { (base.gamma_multiply(0.45), TEXT, Color32::TRANSPARENT) };
    let label = RichText::new(text).color(text_color).small();
    ui.add(Button::new(label).fill(fill).rounding(8.0).stroke(Stroke::new(1.0_f32, border)))
}

/// The tapering line of a stat block.
pub fn rule(ui: &mut egui::Ui, color: Color32) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 5.0), egui::Sense::hover());
    let y = r.center().y;
    let points = vec![
        egui::pos2(r.left(), y - 1.75),
        egui::pos2(r.right(), y - 0.25),
        egui::pos2(r.right(), y + 0.25),
        egui::pos2(r.left(), y + 1.75),
    ];
    ui.painter().add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
}

/// A sheet of parchment with a gold bar above and below, as around a stat block.
pub fn parchment(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let frame = egui::Frame::none().fill(PARCHMENT).inner_margin(egui::Margin::symmetric(10.0, 10.0));
    let r = frame
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let v = ui.visuals_mut();
            v.widgets.noninteractive.fg_stroke.color = QUILL;
            v.widgets.noninteractive.weak_bg_fill = QUILL_WEAK;
            v.widgets.active.fg_stroke.color = QUILL; // strong text
            add(ui);
        })
        .response
        .rect;
    for top in [r.top(), r.bottom() - 4.0] {
        let bar = egui::Rect::from_min_size(egui::pos2(r.left(), top), egui::vec2(r.width(), 4.0));
        ui.painter().rect(bar, 0.0, Color32::from_rgb(214, 152, 58), Stroke::new(1.0_f32, BLOOD));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG contrast ratio.
    fn contrast(a: Color32, b: Color32) -> f32 {
        let lum = |c: Color32| {
            let [r, g, b, _] = egui::Rgba::from(c).to_array();
            0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
        };
        let (a, b) = (lum(a), lum(b));
        a.max(b) / a.min(b)
    }

    #[test]
    fn text_is_readable() {
        for (text, ground) in [(TEXT, LEATHER), (GOLD, LEATHER), (BAD, LEATHER), (BRIGHT, CRIMSON), (QUILL, PARCHMENT), (QUILL_WEAK, PARCHMENT), (BLOOD, PARCHMENT)] {
            assert!(contrast(text, ground) >= 4.5, "{text:?} on {ground:?}: {}", contrast(text, ground));
        }
        assert!(contrast(visuals().weak_text_color(), LEATHER) >= 4.5, "weak text");
        for c in TINCTURES {
            assert!(contrast(BRIGHT, c) >= 4.5, "tag {c:?}: {}", contrast(BRIGHT, c));
        }
    }
}
