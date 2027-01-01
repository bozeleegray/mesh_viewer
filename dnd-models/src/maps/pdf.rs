//! PDF files with layers that can be switched on and off in the viewer (optional content groups).
//!
//! `Canvas` has the drawing commands that the Python maps use of ReportLab; `layered` puts one canvas per layer on a single
//! page, as `dnd-maps/src/compose.py` does. Lengths are points (1/72 in), y points up.
use crate::Result;
use flate2::{write::ZlibEncoder, Compression};
use pdf_writer::types::{BlendMode, CidFontType, FontFlags, LineCapStyle, LineJoinStyle, PageMode};
use pdf_writer::types::{SystemInfo, TextRenderingMode, UnicodeCmap};
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, Str, TextStr};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

const SYSTEM: SystemInfo = SystemInfo { registry: Str(b"Adobe"), ordering: Str(b"Identity"), supplement: 0 };

/// A TrueType font. The whole file is embedded once in every PDF that uses it.
pub struct Font {
    name: &'static str,
    data: &'static [u8],
    face: ttf_parser::Face<'static>,
}

impl Font {
    /// `name`: PostScript name, without spaces; different for each font of a file.
    pub fn new(name: &'static str, data: &'static [u8]) -> Result<Font> {
        let face = ttf_parser::Face::parse(data, 0)?;
        if face.tables().glyf.is_none() {
            return Err(format!("{name}: only fonts with TrueType outlines can be embedded").into());
        }
        Ok(Font { name, data, face })
    }

    /// Glyph of a character; 0, an empty box, if the font lacks it.
    fn glyph(&self, c: char) -> u16 {
        self.face.glyph_index(c).map_or(0, |g| g.0)
    }

    /// Font units to the thousandths of the letter size that PDF counts in.
    fn milli(&self, x: f64) -> f32 {
        (x * 1000.0 / self.face.units_per_em() as f64) as f32
    }

    fn advance(&self, glyph: u16) -> f32 {
        self.milli(self.face.glyph_hor_advance(ttf_parser::GlyphId(glyph)).unwrap_or(0) as f64)
    }

    /// Width of a line of text (`stringWidth`).
    pub fn width(&self, text: &str, size: f64) -> f64 {
        text.chars().map(|c| self.advance(self.glyph(c)) as f64).sum::<f64>() * size / 1000.0
    }
}

/// What to do with a path or with letters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    Fill,
    /// Filled by the even-odd rule: a loop inside another one is a hole, whichever way it runs.
    FillEvenOdd,
    Stroke,
    FillStroke,
    FillEvenOddStroke,
}

/// The drawing of one layer.
pub struct Canvas<'a> {
    content: Content,
    states: BTreeSet<State>,
    /// Fonts by name with the letters used of each.
    fonts: BTreeMap<&'static str, (Option<&'a Font>, BTreeMap<u16, char>)>,
}

/// Graphics states that PDF keeps outside the drawing. Opacity in thousandths.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum State {
    FillAlpha(u16),
    StrokeAlpha(u16),
    Multiply(bool),
}

impl State {
    fn name(self) -> String {
        match self {
            State::FillAlpha(a) => format!("f{a}"),
            State::StrokeAlpha(a) => format!("s{a}"),
            State::Multiply(on) => if on { "multiply" } else { "normal" }.to_string(),
        }
    }
}

/// Thousandths of a point are finer than any plotter, and short numbers keep the file small.
fn pt(x: f64) -> f32 {
    ((x * 1000.0).round() / 1000.0) as f32
}

fn thousandths(x: f64) -> u16 {
    (x.clamp(0.0, 1.0) * 1000.0).round() as u16
}

impl Default for Canvas<'_> {
    fn default() -> Self {
        Canvas { content: Content::new(), states: BTreeSet::new(), fonts: BTreeMap::new() }
    }
}

impl<'a> Canvas<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Runs `draw`; colors, clipping and placement set in it end with it (`saveState`, `restoreState`).
    pub fn scope(&mut self, draw: impl FnOnce(&mut Self)) {
        self.content.save_state();
        draw(self);
        self.content.restore_state();
    }

    fn state(&mut self, s: State) {
        self.states.insert(s);
        self.content.set_parameters(Name(s.name().as_bytes()));
    }

    /// Colors: red, green, blue from 0 to 1.
    pub fn fill_color(&mut self, [r, g, b]: [f64; 3]) {
        self.content.set_fill_rgb(pt(r), pt(g), pt(b));
    }
    pub fn stroke_color(&mut self, [r, g, b]: [f64; 3]) {
        self.content.set_stroke_rgb(pt(r), pt(g), pt(b));
    }
    /// Opacity from 0 to 1.
    pub fn fill_alpha(&mut self, a: f64) {
        self.state(State::FillAlpha(thousandths(a)));
    }
    pub fn stroke_alpha(&mut self, a: f64) {
        self.state(State::StrokeAlpha(thousandths(a)));
    }
    /// Darken what lies below, as ink on ink, or cover it.
    pub fn multiply(&mut self, on: bool) {
        self.state(State::Multiply(on));
    }

    pub fn line_width(&mut self, w: f64) {
        self.content.set_line_width(pt(w));
    }
    pub fn round_caps(&mut self, round: bool) {
        self.content.set_line_cap(if round { LineCapStyle::RoundCap } else { LineCapStyle::ButtCap });
    }
    pub fn round_joins(&mut self, round: bool) {
        self.content.set_line_join(if round { LineJoinStyle::RoundJoin } else { LineJoinStyle::MiterJoin });
    }
    /// Lengths of dashes and gaps in turn; none for a whole line.
    pub fn dash(&mut self, lengths: &[f64]) {
        self.content.set_dash_pattern(lengths.iter().map(|x| pt(*x)), 0.0);
    }

    pub fn translate(&mut self, x: f64, y: f64) {
        self.content.transform([1.0, 0.0, 0.0, 1.0, pt(x), pt(y)]);
    }
    /// Counterclockwise, in degrees.
    pub fn rotate(&mut self, degrees: f64) {
        let (s, c) = degrees.to_radians().sin_cos();
        self.content.transform([c as f32, s as f32, -s as f32, c as f32, 0.0, 0.0]);
    }

    // The path: these commands collect it, `draw` or `clip` uses it up.
    pub fn move_to(&mut self, x: f64, y: f64) {
        self.content.move_to(pt(x), pt(y));
    }
    pub fn line_to(&mut self, x: f64, y: f64) {
        self.content.line_to(pt(x), pt(y));
    }
    pub fn curve_to(&mut self, a: [f64; 2], b: [f64; 2], end: [f64; 2]) {
        self.content.cubic_to(pt(a[0]), pt(a[1]), pt(b[0]), pt(b[1]), pt(end[0]), pt(end[1]));
    }
    pub fn close(&mut self) {
        self.content.close_path();
    }
    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.content.rect(pt(x), pt(y), pt(w), pt(h));
    }
    pub fn circle(&mut self, x: f64, y: f64, r: f64) {
        self.ellipse(x, y, r, r);
    }
    /// About the center `x`, `y`.
    pub fn ellipse(&mut self, x: f64, y: f64, rx: f64, ry: f64) {
        const K: f64 = 0.552_284_75; // four curves that make a circle
        let p = |a: f64, b: f64| [x + a * rx, y + b * ry];
        self.move_to(x + rx, y);
        self.curve_to(p(1.0, K), p(K, 1.0), p(0.0, 1.0));
        self.curve_to(p(-K, 1.0), p(-1.0, K), p(-1.0, 0.0));
        self.curve_to(p(-1.0, -K), p(-K, -1.0), p(0.0, -1.0));
        self.curve_to(p(K, -1.0), p(1.0, -K), p(1.0, 0.0));
        self.close();
    }
    /// A run of straight lines through the points, closed for an area.
    pub fn points(&mut self, points: &[[f64; 2]], closed: bool) {
        for (i, [x, y]) in points.iter().enumerate() {
            if i == 0 { self.move_to(*x, *y) } else { self.line_to(*x, *y) }
        }
        if closed && !points.is_empty() {
            self.close();
        }
    }

    pub fn draw(&mut self, paint: Paint) {
        match paint {
            Paint::Fill => self.content.fill_nonzero(),
            Paint::FillEvenOdd => self.content.fill_even_odd(),
            Paint::Stroke => self.content.stroke(),
            Paint::FillStroke => self.content.fill_nonzero_and_stroke(),
            Paint::FillEvenOddStroke => self.content.fill_even_odd_and_stroke(),
        };
    }
    /// Draws only inside the path from here to the end of the scope.
    pub fn clip(&mut self, even_odd: bool) {
        if even_odd { self.content.clip_even_odd() } else { self.content.clip_nonzero() };
        self.content.end_path();
    }

    /// One line of text starting at `x`, `y`. Letters have no holes to choose a rule for: both kinds of filling are the same.
    pub fn text(&mut self, font: &'a Font, size: f64, x: f64, y: f64, text: &str, paint: Paint) {
        let used = self.fonts.entry(font.name).or_default();
        used.0 = Some(font);
        let mut codes = Vec::with_capacity(2 * text.len());
        for c in text.chars() {
            let g = font.glyph(c);
            used.1.entry(g).or_insert(c);
            codes.extend(g.to_be_bytes());
        }
        let mode = match paint {
            Paint::Fill | Paint::FillEvenOdd => TextRenderingMode::Fill,
            Paint::Stroke => TextRenderingMode::Stroke,
            Paint::FillStroke | Paint::FillEvenOddStroke => TextRenderingMode::FillStroke,
        };
        self.content.begin_text();
        self.content.set_font(Name(font.name.as_bytes()), pt(size)).set_text_rendering_mode(mode);
        self.content.next_line(pt(x), pt(y)).show(Str(&codes)).end_text();
    }

    /// The commands of the drawing, each with its numbers.
    #[cfg(test)]
    pub fn commands(self) -> Vec<(String, Vec<f64>)> {
        let (mut out, mut numbers) = (Vec::new(), Vec::new());
        // letters are in <...> or (...), names begin with /: neither is a number, and only commands are made of letters
        for word in String::from_utf8_lossy(&self.content.finish()).split_ascii_whitespace() {
            if let Ok(x) = word.parse() {
                numbers.push(x);
            } else if word.bytes().all(|b| b.is_ascii_alphabetic() || b == b'*') {
                out.push((word.to_string(), std::mem::take(&mut numbers)));
            }
        }
        out
    }
}

/// One entry in the viewer's list of layers.
pub struct Layer<'a> {
    pub number: u32,
    pub name: String,
    /// Visible when the file is opened.
    pub on: bool,
    /// Left out when printing, even if it is visible.
    pub never_print: bool,
    /// Layers are painted in the order of this number, whatever their place in the list.
    pub paint: f64,
    pub art: Canvas<'a>,
}

fn packed(data: &[u8]) -> Result<Vec<u8>> {
    let mut z = ZlibEncoder::new(Vec::new(), Compression::best());
    z.write_all(data)?;
    Ok(z.finish()?)
}

/// A PDF of one page, `size` points wide and high, with these layers. `either`: places in the list of layers of which at most
/// one is visible at a time.
pub fn layered(size: [f64; 2], title: &str, subject: &str, layers: Vec<Layer>, either: &[usize]) -> Result<Vec<u8>> {
    let mut next = 0;
    let mut id = || {
        next += 1;
        Ref::new(next)
    };
    let (catalog, pages, page, sheet, info) = (id(), id(), id(), id(), id());
    let ids: Vec<[Ref; 2]> = layers.iter().map(|_| [id(), id()]).collect(); // group and drawing of each layer
    let area = Rect::new(0.0, 0.0, size[0] as f32, size[1] as f32);
    let mut pdf = Pdf::new();

    // What the drawings share
    let mut states = BTreeMap::new();
    let mut fonts: BTreeMap<&str, (&Font, BTreeMap<u16, char>)> = BTreeMap::new();
    for l in &layers {
        states.extend(l.art.states.iter().map(|s| (*s, Ref::new(1))));
        for (name, (font, used)) in &l.art.fonts {
            let Some(font) = font else { continue };
            let known = fonts.entry(name).or_insert((font, BTreeMap::new()));
            if !std::ptr::eq(known.0.data, font.data) {
                return Err(format!("two different fonts are called {name}").into());
            }
            known.1.extend(used);
        }
    }
    for (s, r) in &mut states {
        *r = id();
        let mut g = pdf.ext_graphics(*r);
        match s {
            State::FillAlpha(a) => g.non_stroking_alpha(*a as f32 / 1000.0),
            State::StrokeAlpha(a) => g.stroking_alpha(*a as f32 / 1000.0),
            State::Multiply(on) => g.blend_mode(if *on { BlendMode::Multiply } else { BlendMode::Normal }),
        };
    }
    let mut font_ids = BTreeMap::new();
    for (name, (font, used)) in &fonts {
        let r = [id(), id(), id(), id(), id()];
        font_ids.insert(*name, r[0]);
        embed(&mut pdf, r, font, used)?;
    }

    // The page: each layer's drawing inside a block that belongs to its group
    let mut order: Vec<usize> = (0..layers.len()).collect();
    order.sort_by(|a, b| layers[*a].paint.total_cmp(&layers[*b].paint));
    let (group, form) = (|i: usize| format!("OC{}", layers[i].number), |i: usize| format!("Fx{}", layers[i].number));
    let mut c = Content::new();
    for i in order {
        c.begin_marked_content_with_properties(Name(b"OC")).properties_named(Name(group(i).as_bytes()));
        c.save_state().x_object(Name(form(i).as_bytes())).restore_state().end_marked_content();
    }
    pdf.stream(sheet, &packed(&c.finish())?).filter(Filter::FlateDecode);
    pdf.pages(pages).kids([page]).count(1);
    let mut p = pdf.page(page);
    p.parent(pages).media_box(area).contents(sheet);
    let mut res = p.resources();
    let mut forms = res.x_objects();
    for (i, [_, drawing]) in ids.iter().enumerate() {
        forms.pair(Name(form(i).as_bytes()), *drawing);
    }
    forms.finish();
    let mut groups = res.insert(Name(b"Properties")).dict();
    for (i, [ocg, _]) in ids.iter().enumerate() {
        groups.pair(Name(group(i).as_bytes()), *ocg);
    }
    groups.finish();
    res.finish();
    p.finish();

    let visible: Vec<bool> = layers.iter().map(|l| l.on).collect();
    let mut off_paper = Vec::new();
    for (l, [ocg, drawing]) in layers.into_iter().zip(&ids) {
        let mut g = pdf.indirect(*ocg).dict();
        g.pair(Name(b"Type"), Name(b"OCG")).pair(Name(b"Name"), TextStr(&l.name));
        if l.never_print {
            off_paper.push(*ocg);
            g.insert(Name(b"Usage")).dict().insert(Name(b"Print")).dict().pair(Name(b"PrintState"), Name(b"OFF"));
        }
        g.finish();
        let data = packed(&l.art.content.finish())?;
        let mut x = pdf.form_xobject(*drawing, &data);
        x.filter(Filter::FlateDecode);
        x.bbox(area);
        let mut res = x.resources();
        let mut dict = res.ext_g_states();
        for s in &l.art.states {
            dict.pair(Name(s.name().as_bytes()), states[s]);
        }
        dict.finish();
        res.fonts().pairs(l.art.fonts.keys().map(|n| (Name(n.as_bytes()), font_ids[n])));
    }

    let on: Vec<Ref> = visible.iter().zip(&ids).filter(|(v, _)| **v).map(|(_, i)| i[0]).collect();
    let off: Vec<Ref> = visible.iter().zip(&ids).filter(|(v, _)| !**v).map(|(_, i)| i[0]).collect();
    let all = || ids.iter().map(|i| i[0]);
    let mut cat = pdf.catalog(catalog);
    cat.pages(pages).page_mode(PageMode::UseOC);
    let mut oc = cat.insert(Name(b"OCProperties")).dict();
    oc.insert(Name(b"OCGs")).array().items(all());
    let mut d = oc.insert(Name(b"D")).dict();
    d.pair(Name(b"Name"), TextStr("Default")).pair(Name(b"BaseState"), Name(b"ON"));
    d.insert(Name(b"Order")).array().items(all());
    d.insert(Name(b"ON")).array().items(on);
    d.insert(Name(b"OFF")).array().items(off);
    d.insert(Name(b"RBGroups")).array().push().array().items(either.iter().map(|i| ids[*i][0]));
    let mut events = d.insert(Name(b"AS")).array();
    let mut print = events.push().dict();
    print.pair(Name(b"Event"), Name(b"Print"));
    print.insert(Name(b"Category")).array().item(Name(b"Print"));
    print.insert(Name(b"OCGs")).array().items(off_paper);
    print.finish();
    events.finish();
    d.finish();
    oc.finish();
    cat.finish();
    pdf.document_info(info).title(TextStr(title)).subject(TextStr(subject));
    Ok(pdf.finish())
}

/// Writes a font so that text can be drawn by glyph number, and searched and copied.
fn embed(pdf: &mut Pdf, [font, cid, descriptor, unicode, file]: [Ref; 5], f: &Font, used: &BTreeMap<u16, char>) -> Result<()> {
    let name = Name(f.name.as_bytes());
    pdf.type0_font(font).base_font(name).encoding_predefined(Name(b"Identity-H")).descendant_font(cid).to_unicode(unicode);
    let mut c = pdf.cid_font(cid);
    c.subtype(CidFontType::Type2).base_font(name).system_info(SYSTEM).font_descriptor(descriptor);
    c.default_width(0.0).cid_to_gid_map_predefined(Name(b"Identity"));
    let mut widths = c.widths();
    for g in used.keys() {
        widths.same(*g, *g, f.advance(*g));
    }
    widths.finish();
    c.finish();
    let (face, b) = (&f.face, f.face.global_bounding_box());
    let [x0, y0, x1, y1] = [b.x_min, b.y_min, b.x_max, b.y_max].map(|x| f.milli(x as f64));
    pdf.font_descriptor(descriptor)
        .name(name)
        .flags(FontFlags::NON_SYMBOLIC)
        .bbox(Rect::new(x0, y0, x1, y1))
        .italic_angle(face.italic_angle())
        .ascent(f.milli(face.ascender() as f64))
        .descent(f.milli(face.descender() as f64))
        .cap_height(f.milli(face.capital_height().unwrap_or(face.ascender()) as f64))
        .stem_v(if face.is_bold() { 140.0 } else { 80.0 })
        .font_file2(file);
    let mut map = UnicodeCmap::new(Name(b"Unicode"), SYSTEM);
    for (g, ch) in used {
        map.pair(*g, *ch);
    }
    pdf.stream(unicode, &packed(&map.finish())?).filter(Filter::FlateDecode);
    let data = packed(f.data)?;
    let mut s = pdf.stream(file, &data);
    s.filter(Filter::FlateDecode);
    s.pair(Name(b"Length1"), f.data.len() as i32);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maps::layers::LAYERS;
    use flate2::read::ZlibDecoder;
    use std::io::Read;

    static SANS: &[u8] = include_bytes!("../../../dnd-minis/stl-export/fonts/DejaVuSans.ttf");

    /// A sheet of ARCH E with the layers of a map; every drawing command is used on one of them.
    fn sample(font: &Font) -> Result<Vec<u8>> {
        let layers = LAYERS.iter().map(|row| {
            let mut c = Canvas::new();
            match row.0 {
                1 => {
                    c.fill_color([0.7, 0.8, 0.6]);
                    c.rect(72.0, 72.0, 3312.0, 2448.0);
                    c.draw(Paint::Fill);
                }
                3 => c.scope(|c| {
                    // a ring that lets the ground through, cut off on the right
                    c.rect(500.0, 1000.0, 900.0, 1000.0);
                    c.clip(false);
                    c.fill_color([0.2, 0.3, 0.8]);
                    c.fill_alpha(0.5);
                    c.circle(1200.0, 1500.0, 400.0);
                    c.ellipse(1150.0, 1500.0, 200.0, 100.0);
                    c.draw(Paint::FillEvenOdd);
                }),
                4 => {
                    c.fill_color([0.8, 0.2, 0.1]);
                    c.points(&[[2000.0, 1000.0], [2600.0, 1000.0], [2300.0, 1600.0]], true);
                    c.draw(Paint::FillStroke);
                }
                8 => {
                    c.multiply(true);
                    c.stroke_alpha(0.35);
                    c.line_width(6.0);
                    c.dash(&[40.0, 25.0]);
                    c.round_caps(true);
                    c.move_to(100.0, 100.0);
                    c.curve_to([1000.0, 2400.0], [2000.0, -400.0], [3300.0, 2400.0]);
                    c.draw(Paint::Stroke);
                }
                13 => {
                    c.translate(1800.0, 1900.0);
                    c.rotate(12.0);
                    c.scope(|c| {
                        c.stroke_color([1.0, 1.0, 1.0]);
                        c.line_width(12.0);
                        c.round_joins(true);
                        c.text(font, 120.0, 0.0, 0.0, "Höhle (Süd)", Paint::Stroke);
                    });
                    c.text(font, 120.0, 0.0, 0.0, "Höhle (Süd)", Paint::Fill);
                }
                15 => {
                    c.rect(300.0, 300.0, 100.0 * 72.0 / 25.4, 12.0);
                    c.draw(Paint::Fill);
                    c.rect(300.0, 330.0, 288.0, 12.0);
                    c.draw(Paint::Fill);
                }
                22 => {
                    c.fill_color([1.0, 1.0, 0.4]);
                    c.rect(2200.0, 1100.0, 200.0, 200.0);
                    c.draw(Paint::Fill);
                }
                _ => {}
            }
            row.layer(c)
        });
        layered([3456.0, 2592.0], "Prüfkarte", "dnd-maps layered battle map (test)", layers.collect(), &[0, 1])
    }

    /// Content of the stream that starts after `head` in the file.
    fn unpacked(pdf: &[u8], head: &str) -> String {
        let find = |from: usize, s: &[u8]| from + pdf[from..].windows(s.len()).position(|w| w == s).expect(head);
        let start = find(find(0, head.as_bytes()), b"stream\n") + 7;
        let mut out = Vec::new();
        ZlibDecoder::new(&pdf[start..]).read_to_end(&mut out).unwrap();
        String::from_utf8_lossy(&out).into_owned()
    }

    #[test]
    fn layers_are_in_the_file() -> Result<()> {
        let font = Font::new("DejaVuSans", SANS)?;
        let pdf = sample(&font)?;
        assert_eq!(pdf, sample(&font)?, "the same map gives the same file");
        let text = String::from_utf8_lossy(&pdf).split_whitespace().collect::<Vec<_>>().join(" ");
        for (what, n) in [("/Type /OCG", 20), ("/PrintState /OFF", 2), ("/PageMode /UseOC", 1), ("/Type /Font ", 2), ("/FontFile2", 1)] {
            assert_eq!(text.matches(what).count(), n, "{what}");
        }
        // two objects for each layer, after the five of the document
        let refs = |rows: Vec<usize>| rows.iter().map(|i| format!("{} 0 R", 6 + 2 * i)).collect::<Vec<_>>().join(" ");
        let rows = |want: fn(&crate::maps::layers::Row) -> bool| refs((0..20).filter(|i| want(&LAYERS[*i])).collect());
        for list in [
            format!("/Order [{}]", rows(|_| true)),
            format!("/ON [{}]", rows(|r| r.2)),
            format!("/OFF [{}]", rows(|r| !r.2)),
            format!("/RBGroups [[{}]]", refs(vec![0, 1])),
            format!("/Category [/Print] /OCGs [{}]", rows(|r| r.3)),
        ] {
            assert!(text.contains(&list), "{list}");
        }
        // the page paints the interiors after the footprints
        let page = unpacked(&pdf, "\n4 0 obj");
        let at = |n: u32| page.find(&format!("/OC /OC{n} BDC\nq\n/Fx{n} Do\nQ\nEMC")).ok_or(format!("layer {n}: {page}"));
        assert!(at(4)? < at(22)? && at(22)? < at(5)? && at(21)? > at(20)?);
        Ok(())
    }

    #[test]
    fn mistakes_are_reported() -> Result<()> {
        let (a, b) = (Font::new("Same", SANS)?, Font::new("Same", include_bytes!("../../../dnd-minis/stl-export/fonts/DejaVuSans-Bold.ttf"))?);
        let mut layers = Vec::new();
        for (row, font) in LAYERS.iter().zip([&a, &b]) {
            let mut c = Canvas::new();
            c.text(font, 10.0, 0.0, 0.0, "A", Paint::Fill);
            layers.push(row.layer(c));
        }
        assert!(layered([100.0, 100.0], "", "", layers, &[]).is_err());
        assert!(Font::new("None", b"no font").is_err());
        Ok(())
    }
}
