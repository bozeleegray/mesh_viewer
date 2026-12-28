//! The looks of the program (View → Theme): panels, trim, accents, and a page for catalog entries, with a
//! carved capital font for headings. "Basic" is egui's own style.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use three_d::egui;
use three_d::egui::style::WidgetVisuals;
use three_d::egui::{Button, Color32, FontData, FontDefinitions, FontFamily, FontId, RichText, Rounding, Stroke, TextStyle};

pub struct Look {
    /// Stored in the settings.
    pub key: &'static str,
    pub name: &'static str,
    pub hint: &'static str,
    rounding: f32,
    /// egui's own widgets, spacing and fonts.
    plain: bool,
    /// Text fields and other wells; the ground of the start-up animation.
    pub ink: Color32,
    panel: Color32,
    /// Behind thumbnails.
    pub tile: Color32,
    trim: Color32,
    /// Weak text fades halfway to this.
    fade: Color32,
    button: Color32,
    hover: Color32,
    open: Color32,
    text: Color32,
    /// Strong text, and text on `accent` or a tag.
    pub bright: Color32,
    /// Headings and highlights.
    pub gold: Color32,
    /// Selection and main buttons.
    pub accent: Color32,
    /// Border of windows.
    frame: Color32,
    /// The sheet of a catalog entry.
    pub page: Color32,
    /// A button on the page.
    pub page_edge: Color32,
    /// Text on the page.
    pub quill: Color32,
    pub quill_weak: Color32,
    /// Headings on the page.
    pub heading: Color32,
    /// Above and below a stat block.
    bar: Color32,
    /// The d20, in shadow and in light.
    pub die: [Color32; 2],
}

/// The first is the default.
pub static LOOKS: [Look; 6] = [
    Look {
        key: "tavern",
        name: "Tavern",
        hint: "Leather, gold and crimson",
        rounding: 3.0,
        plain: false,
        ink: Color32::from_rgb(20, 14, 11),
        panel: Color32::from_rgb(36, 26, 20),
        tile: Color32::from_rgb(66, 51, 39),
        trim: Color32::from_rgb(98, 74, 48),
        fade: Color32::from_rgb(92, 74, 58),
        button: Color32::from_rgb(60, 43, 32),
        hover: Color32::from_rgb(84, 57, 40),
        open: Color32::from_rgb(72, 50, 36),
        text: Color32::from_rgb(228, 214, 186),
        bright: Color32::from_rgb(255, 241, 212),
        gold: Color32::from_rgb(232, 190, 96),
        accent: Color32::from_rgb(134, 36, 30),
        frame: Color32::from_rgb(168, 130, 68),
        page: Color32::from_rgb(240, 228, 200),
        page_edge: Color32::from_rgb(214, 196, 158),
        quill: Color32::from_rgb(44, 29, 20),
        quill_weak: Color32::from_rgb(104, 80, 58),
        heading: Color32::from_rgb(112, 28, 18),
        bar: Color32::from_rgb(214, 152, 58),
        die: [Color32::from_rgb(38, 12, 18), Color32::from_rgb(196, 44, 52)],
    },
    Look {
        key: "underdark",
        name: "Underdark",
        hint: "Violet stone and glowing fungus",
        rounding: 4.0,
        plain: false,
        ink: Color32::from_rgb(11, 9, 20),
        panel: Color32::from_rgb(24, 20, 38),
        tile: Color32::from_rgb(46, 40, 68),
        trim: Color32::from_rgb(78, 66, 112),
        fade: Color32::from_rgb(84, 76, 112),
        button: Color32::from_rgb(42, 35, 64),
        hover: Color32::from_rgb(60, 49, 92),
        open: Color32::from_rgb(52, 43, 79),
        text: Color32::from_rgb(214, 208, 232),
        bright: Color32::from_rgb(243, 238, 255),
        gold: Color32::from_rgb(98, 218, 204),
        accent: Color32::from_rgb(98, 44, 142),
        frame: Color32::from_rgb(74, 150, 150),
        page: Color32::from_rgb(226, 220, 238),
        page_edge: Color32::from_rgb(196, 186, 216),
        quill: Color32::from_rgb(32, 24, 50),
        quill_weak: Color32::from_rgb(86, 74, 112),
        heading: Color32::from_rgb(86, 28, 122),
        bar: Color32::from_rgb(70, 160, 154),
        die: [Color32::from_rgb(20, 12, 38), Color32::from_rgb(128, 64, 190)],
    },
    Look {
        key: "feywild",
        name: "Feywild",
        hint: "Moss, bark and spring blossom",
        rounding: 4.0,
        plain: false,
        ink: Color32::from_rgb(10, 18, 12),
        panel: Color32::from_rgb(21, 34, 24),
        tile: Color32::from_rgb(42, 62, 45),
        trim: Color32::from_rgb(72, 100, 66),
        fade: Color32::from_rgb(74, 98, 76),
        button: Color32::from_rgb(35, 56, 39),
        hover: Color32::from_rgb(49, 80, 54),
        open: Color32::from_rgb(43, 68, 47),
        text: Color32::from_rgb(214, 228, 204),
        bright: Color32::from_rgb(242, 252, 230),
        gold: Color32::from_rgb(214, 206, 104),
        accent: Color32::from_rgb(132, 42, 92),
        frame: Color32::from_rgb(132, 152, 74),
        page: Color32::from_rgb(234, 238, 212),
        page_edge: Color32::from_rgb(204, 212, 172),
        quill: Color32::from_rgb(26, 40, 24),
        quill_weak: Color32::from_rgb(76, 90, 62),
        heading: Color32::from_rgb(120, 30, 78),
        bar: Color32::from_rgb(150, 170, 70),
        die: [Color32::from_rgb(40, 12, 30), Color32::from_rgb(196, 66, 138)],
    },
    Look {
        key: "frostfell",
        name: "Frostfell",
        hint: "Ice, steel and a pale winter sun",
        rounding: 2.0,
        plain: false,
        ink: Color32::from_rgb(9, 15, 22),
        panel: Color32::from_rgb(20, 31, 43),
        tile: Color32::from_rgb(40, 56, 74),
        trim: Color32::from_rgb(68, 94, 120),
        fade: Color32::from_rgb(76, 98, 120),
        button: Color32::from_rgb(33, 50, 68),
        hover: Color32::from_rgb(46, 71, 96),
        open: Color32::from_rgb(40, 60, 82),
        text: Color32::from_rgb(210, 224, 236),
        bright: Color32::from_rgb(240, 249, 255),
        gold: Color32::from_rgb(150, 212, 244),
        accent: Color32::from_rgb(26, 86, 134),
        frame: Color32::from_rgb(108, 152, 184),
        page: Color32::from_rgb(228, 236, 242),
        page_edge: Color32::from_rgb(194, 210, 222),
        quill: Color32::from_rgb(20, 34, 48),
        quill_weak: Color32::from_rgb(72, 92, 110),
        heading: Color32::from_rgb(18, 72, 116),
        bar: Color32::from_rgb(120, 170, 204),
        die: [Color32::from_rgb(10, 24, 40), Color32::from_rgb(66, 138, 196)],
    },
    Look {
        key: "avernus",
        name: "Avernus",
        hint: "Black iron, embers and hellfire",
        rounding: 0.0,
        plain: false,
        ink: Color32::from_rgb(13, 9, 9),
        panel: Color32::from_rgb(27, 20, 20),
        tile: Color32::from_rgb(56, 42, 40),
        trim: Color32::from_rgb(104, 50, 36),
        fade: Color32::from_rgb(90, 70, 66),
        button: Color32::from_rgb(50, 34, 32),
        hover: Color32::from_rgb(80, 42, 34),
        open: Color32::from_rgb(64, 38, 33),
        text: Color32::from_rgb(232, 212, 200),
        bright: Color32::from_rgb(255, 238, 222),
        gold: Color32::from_rgb(255, 150, 66),
        accent: Color32::from_rgb(152, 32, 16),
        frame: Color32::from_rgb(176, 74, 36),
        page: Color32::from_rgb(232, 214, 196),
        page_edge: Color32::from_rgb(206, 178, 154),
        quill: Color32::from_rgb(40, 20, 16),
        quill_weak: Color32::from_rgb(104, 68, 56),
        heading: Color32::from_rgb(132, 24, 10),
        bar: Color32::from_rgb(210, 90, 34),
        die: [Color32::from_rgb(30, 8, 4), Color32::from_rgb(220, 70, 24)],
    },
    Look {
        key: "basic",
        name: "Basic (egui)",
        hint: "The plain look of egui, the Rust interface library",
        rounding: 2.0,
        plain: true,
        ink: Color32::from_rgb(10, 10, 10),
        panel: Color32::from_rgb(27, 27, 27),
        tile: Color32::from_rgb(60, 60, 60),
        trim: Color32::from_rgb(60, 60, 60),
        fade: Color32::from_rgb(110, 110, 110),
        button: Color32::from_rgb(60, 60, 60),
        hover: Color32::from_rgb(70, 70, 70),
        open: Color32::from_rgb(45, 45, 45),
        text: Color32::from_rgb(200, 200, 200),
        bright: Color32::from_rgb(255, 255, 255),
        gold: Color32::from_rgb(144, 190, 255),
        accent: Color32::from_rgb(0, 92, 128),
        frame: Color32::from_rgb(60, 60, 60),
        page: Color32::from_rgb(240, 240, 240),
        page_edge: Color32::from_rgb(208, 208, 208),
        quill: Color32::from_rgb(30, 30, 30),
        quill_weak: Color32::from_rgb(90, 90, 90),
        heading: Color32::from_rgb(20, 70, 110),
        bar: Color32::from_rgb(120, 150, 180),
        die: [Color32::from_rgb(20, 24, 30), Color32::from_rgb(70, 120, 170)],
    },
];

static CURRENT: AtomicUsize = AtomicUsize::new(0);

/// The look in use.
pub fn look() -> &'static Look {
    &LOOKS[CURRENT.load(Ordering::Relaxed)]
}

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

/// Sets fonts, colors and spacing of the look with this key (the default one if there is none). Call before the first
/// frame, and to change the look.
pub fn install(ctx: &egui::Context, key: &str) {
    CURRENT.store(LOOKS.iter().position(|l| l.key == key).unwrap_or(0), Ordering::Relaxed);
    let look = look();
    let mut fonts = FontDefinitions::default();
    // egui's own fonts stay behind these for symbols.
    let body = fonts.families.entry(FontFamily::Proportional).or_default();
    let mut heads = body.clone();
    if look.plain {
        body.push("body".into()); // for the arrows, which egui's fonts lack
        heads.push("body".into());
    } else {
        body.insert(0, "body".into());
        heads.splice(0..0, ["display".to_string(), "body".to_string()]);
    }
    fonts.font_data.insert("body".into(), FontData::from_static(include_bytes!("../assets/fonts/AlegreyaSans-Medium.ttf")));
    if !look.plain {
        fonts.font_data.insert("display".into(), FontData::from_static(include_bytes!("../assets/fonts/Cinzel-Bold.ttf")));
    }
    fonts.families.insert(display(), heads);
    ctx.set_fonts(fonts);

    let mut style = egui::Style::default();
    if !look.plain {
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
    }
    style.visuals = visuals(look);
    ctx.set_style(Arc::new(style));
}

fn visuals(look: &Look) -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.warn_fg_color = WARN;
    v.error_fg_color = BAD;
    if look.plain {
        // egui's text is darker than the other looks allow.
        v.widgets.noninteractive.fg_stroke.color = look.text;
        v.widgets.noninteractive.weak_bg_fill = look.fade;
        return v;
    }
    let widget = |fill: Color32, border: Color32, text: Color32| WidgetVisuals {
        bg_fill: fill,
        weak_bg_fill: fill,
        bg_stroke: Stroke::new(1.0_f32, border),
        rounding: Rounding::same(look.rounding),
        fg_stroke: Stroke::new(1.2_f32, text),
        expansion: 0.0,
    };
    v.widgets.noninteractive = widget(look.panel, look.trim, look.text);
    v.widgets.noninteractive.weak_bg_fill = look.fade;
    v.widgets.inactive = widget(look.button, look.trim, look.text);
    v.widgets.hovered = widget(look.hover, look.gold, look.bright);
    v.widgets.active = widget(look.accent, look.gold, look.bright);
    v.widgets.open = widget(look.open, look.gold, look.bright);
    v.selection.bg_fill = look.accent;
    v.selection.stroke = Stroke::new(1.0_f32, look.bright);
    v.hyperlink_color = look.gold;
    v.extreme_bg_color = look.ink;
    let between = |a: u8, b: u8| ((2 * a as u16 + b as u16) / 3) as u8;
    let (p, b) = (look.panel, look.button);
    v.faint_bg_color = Color32::from_rgb(between(p.r(), b.r()), between(p.g(), b.g()), between(p.b(), b.b()));
    v.code_bg_color = look.ink;
    v.panel_fill = look.panel;
    v.window_fill = look.panel;
    v.window_stroke = Stroke::new(1.5_f32, look.frame);
    v.window_rounding = Rounding::same(look.rounding + 1.0);
    v.menu_rounding = Rounding::same(look.rounding + 1.0);
    v.slider_trailing_fill = true;
    v
}

/// Title of a panel section.
pub fn section(text: impl Into<String>) -> RichText {
    RichText::new(text).font(display_font(14.0)).color(look().gold)
}

/// The main button of a panel or window.
pub fn primary(text: impl Into<String>) -> Button<'static> {
    Button::new(RichText::new(text).color(look().bright)).fill(look().accent).stroke(Stroke::new(1.0_f32, look().gold))
}

/// A tag as a rounded button; filled when `on`.
pub fn chip(ui: &mut egui::Ui, text: &str, tag: &str, on: bool) -> egui::Response {
    let base = tag_color(tag);
    let (fill, text_color, border) =
        if on { (base, look().bright, look().gold) } else { (base.gamma_multiply(0.45), look().text, Color32::TRANSPARENT) };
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

/// The page of a catalog entry, with a bar above and below, as around a stat block.
pub fn parchment(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let frame = egui::Frame::none().fill(look().page).inner_margin(egui::Margin::symmetric(10.0, 10.0));
    let r = frame
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let v = ui.visuals_mut();
            v.widgets.noninteractive.fg_stroke.color = look().quill;
            v.widgets.noninteractive.weak_bg_fill = look().quill_weak;
            v.widgets.active.fg_stroke.color = look().quill; // strong text
            add(ui);
        })
        .response
        .rect;
    for top in [r.top(), r.bottom() - 4.0] {
        let bar = egui::Rect::from_min_size(egui::pos2(r.left(), top), egui::vec2(r.width(), 4.0));
        ui.painter().rect(bar, 0.0, look().bar, Stroke::new(1.0_f32, look().heading));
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
        for l in &LOOKS {
            let pairs = [
                (l.text, l.panel),
                (l.gold, l.panel),
                (l.gold, l.ink),
                (BAD, l.panel),
                (l.text, l.button),
                (l.bright, l.hover),
                (l.bright, l.accent),
                (l.quill, l.page),
                (l.quill, l.page_edge),
                (l.quill_weak, l.page),
                (l.heading, l.page),
                (Color32::BLACK, l.gold),
                (visuals(l).weak_text_color(), l.panel),
            ];
            for (i, (text, ground)) in pairs.into_iter().enumerate() {
                assert!(contrast(text, ground) >= 4.5, "{}, pair {i}: {text:?} on {ground:?}: {}", l.name, contrast(text, ground));
            }
            for c in TINCTURES {
                assert!(contrast(l.bright, c) >= 4.5, "{}, tag {c:?}: {}", l.name, contrast(l.bright, c));
            }
        }
    }

    #[test]
    fn keys_are_unique() {
        for (i, l) in LOOKS.iter().enumerate() {
            assert!(LOOKS[..i].iter().all(|o| o.key != l.key), "{}", l.key);
        }
    }
}
