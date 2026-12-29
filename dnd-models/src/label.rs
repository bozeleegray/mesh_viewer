//! The text cut into the underside of a base (`detailkit/engrave.py`): the figure's name, its hit points and other
//! numbers, mirrored so that it reads correctly when the figure is turned over.
//!
//! Buildings carry their key instead (`village/vkit_terrain.py`). A change here belongs into those files too, as long as
//! `build_detail.py` and `build_village.py` use them.
use crate::bases::base_dims;
use crate::geom::linspace;
use crate::kits::village::{bounds, section_bounds};
use crate::{Cfg, Manifold, Result};
use manifold_csg::{CrossSection, FillRule, JoinType};
use std::sync::OnceLock;
use ttf_parser::{Face, OutlineBuilder};

/// Depth of the letters in the underside (mm).
pub const DEPTH: f64 = 0.4;
/// Smallest text, relative to `em`.
const MIN_SCALE: f64 = 0.6;
/// Optional numbers must not push the text below this.
const MIN_STAT_SCALE: f64 = 0.7;
/// Largest and smallest letters (font em, mm) of a building's key.
const KEY_EM: f64 = 4.4;
const MIN_KEY_EM: f64 = 1.8;

/// DejaVu Sans Bold: the Python programs of this repository use the same file.
static FONT: &[u8] = include_bytes!("../../dnd-minis/stl-export/fonts/DejaVuSans-Bold.ttf");

/// The second line of a figure (`HP` in `engrave.py`): "HP 4 (Commoner)", "Folklore", or None for the name alone.
pub fn second_line(key: &str) -> Option<&'static str> {
    static TABLE: OnceLock<Vec<(&'static str, &'static str)>> = OnceLock::new();
    let table = TABLE.get_or_init(|| second_lines(include_str!("../../dnd-minis/src/detailkit/engrave.py")));
    table.iter().rev().find(|(k, _)| *k == key).map(|(_, line)| *line)
}

/// The entries `"key": "text"` of the table. Those with None are left out.
fn second_lines(source: &'static str) -> Vec<(&'static str, &'static str)> {
    let table = source.split_once("\nHP = {").and_then(|(_, t)| t.split_once("\n}")).map_or("", |(t, _)| t);
    let mut out = Vec::new();
    for line in table.lines() {
        let quoted: Vec<&str> = line.split('"').collect(); // the odd ones are the strings
        let mut i = 1;
        while i + 2 < quoted.len() && !quoted[i - 1].contains('#') {
            if quoted[i + 1].trim() == ":" {
                out.push((quoted[i], quoted[i + 2]));
                i += 4;
            } else {
                i += 2; // `"key": None, `
            }
        }
    }
    out
}

/// Contours of a line of text in font units.
struct Outline {
    x: f64,
    contours: Vec<Vec<[f64; 2]>>,
}

impl Outline {
    fn last(&self) -> [f64; 2] {
        *self.contours.last().and_then(|c| c.last()).unwrap_or(&[0.0; 2])
    }
    fn push(&mut self, p: [f64; 2]) {
        if let Some(c) = self.contours.last_mut() {
            c.push(p);
        }
    }
}

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.contours.push(vec![[self.x + f64::from(x), f64::from(y)]]);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.push([self.x + f64::from(x), f64::from(y)]);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (a, b, c) = (self.last(), [self.x + f64::from(x1), f64::from(y1)], [self.x + f64::from(x), f64::from(y)]);
        for i in 1..=8 {
            let t = f64::from(i) / 8.0;
            self.push([0, 1].map(|k| (1.0 - t).powi(2) * a[k] + 2.0 * t * (1.0 - t) * b[k] + t * t * c[k]));
        }
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, d) = (self.last(), [self.x + f64::from(x), f64::from(y)]);
        let (b, c) = ([self.x + f64::from(x1), f64::from(y1)], [self.x + f64::from(x2), f64::from(y2)]);
        for i in 1..=12 {
            let t = f64::from(i) / 12.0;
            let u = 1.0 - t;
            self.push([0, 1].map(|k| u.powi(3) * a[k] + 3.0 * u * u * t * b[k] + 3.0 * u * t * t * c[k] + t.powi(3) * d[k]));
        }
    }
    fn close(&mut self) {}
}

/// One line of text with an em of 1, its baseline at y = 0.
fn line_section(text: &str) -> Result<CrossSection> {
    let face = Face::parse(FONT, 0)?;
    let kern: Vec<_> = face.tables().kern.iter().flat_map(|t| t.subtables).filter(|s| s.horizontal && !s.variable).collect();
    let mut out = Outline { x: 0.0, contours: Vec::new() };
    let mut before = None;
    for c in text.chars() {
        let glyph = face.glyph_index(c).ok_or_else(|| format!("the font has no letter {c:?}"))?;
        if let Some(b) = before {
            out.x += kern.iter().find_map(|s| s.glyphs_kerning(b, glyph)).map_or(0.0, f64::from);
        }
        face.outline_glyph(glyph, &mut out);
        out.x += f64::from(face.glyph_hor_advance(glyph).unwrap_or(0));
        before = Some(glyph);
    }
    let em = 1.0 / f64::from(face.units_per_em());
    // TrueType outlines run clockwise and can overlap: every point with a winding number is inside.
    Ok(CrossSection::from_polygons_with_fill_rule(&out.contours, FillRule::NonZero).scale(em, em))
}

/// Centered block of lines in mm, reading normally from above.
fn layout<S: AsRef<str>>(lines: &[S], em: f64) -> Result<CrossSection> {
    let (n, pitch, cap) = (lines.len() as f64, 1.22 * em, 0.73 * em);
    let mut out = Vec::new();
    for (i, text) in lines.iter().enumerate() {
        let cs = line_section(text.as_ref())?.scale(em, em);
        let b = section_bounds(&cs);
        out.push(cs.translate(-(b[0] + b[2]) / 2.0, (n - 1.0) / 2.0 * pitch - i as f64 * pitch - cap / 2.0));
    }
    Ok(CrossSection::batch_union(&out))
}

/// Largest text scale (1 down to MIN_SCALE) at which the lines stay within `rmax` of the center.
fn fitting_scale(lines: &[String], em: f64, rmax: f64) -> Result<Option<f64>> {
    let r = layout(lines, em)?.to_polygons().iter().flatten().map(|p| p[0].hypot(p[1])).fold(0.0, f64::max);
    Ok(linspace(1.0, MIN_SCALE, 17).find(|k| r * k + 0.1 <= rmax))
}

/// The words in n lines, the longest line as short as possible (by characters).
fn wrap(words: &[&str], n: usize) -> Vec<String> {
    if n <= 1 || words.len() < n {
        return vec![words.join(" ")];
    }
    let mut best: Option<(usize, Vec<String>)> = None;
    for first in 1..=words.len() + 1 - n {
        let mut lines = vec![words[..first].join(" ")];
        lines.extend(wrap(&words[first..], n - 1));
        let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
        if best.as_ref().is_none_or(|b| width < b.0) {
            best = Some((width, lines));
        }
    }
    best.map_or_else(Vec::new, |b| b.1)
}

/// Ways to break what follows the name into lines: hit points, the other numbers, then the stand-in or note.
fn tails(second: &str, stats: &[String], hp: bool) -> Vec<Vec<String>> {
    let mut items = stats.to_vec();
    let mut note = None;
    if second.starts_with("HP") {
        // "HP 4 (Commoner)" -> "HP 4" and "(Commoner)"
        let (points, block) = second.split_once(" (").map_or((second, None), |(a, b)| (a, Some(b)));
        if hp {
            items.insert(0, points.into());
        }
        note = block.filter(|_| !items.is_empty()).map(|b| format!("({b}"));
    } else if !second.is_empty() {
        note = Some(second.to_string()); // "Folklore", "Player character"
    }
    let mut out: Vec<Vec<String>> = Vec::new();
    for n in 1..=items.len() {
        let rows: Vec<String> = items.chunks(items.len().div_ceil(n)).map(|c| c.join("  ")).collect();
        let below: Vec<String> = rows.iter().cloned().chain(note.clone()).collect();
        if out.contains(&below) {
            continue;
        }
        if let (Some(note), Some((last, above))) = (note.as_ref().filter(|n| n.starts_with('(')), rows.split_last()) {
            out.push(above.iter().cloned().chain([format!("{last} {note}")]).collect());
        }
        out.push(below);
    }
    if items.is_empty() {
        if let Some((a, b)) = note.as_ref().and_then(|n| n.split_once(' ')) {
            out.push(vec![a.into(), b.into()]);
        }
        out.insert(0, note.into_iter().collect());
    }
    out
}

/// The text under a base.
#[derive(Debug, PartialEq)]
pub struct Label {
    pub lines: Vec<String>,
    pub scale: f64,
    /// Numbers that found no room.
    pub left_out: Vec<String>,
}

/// The name is always there. `stats` ("AC 13", "CR 1/4") are added in order of importance as long as the text stays at
/// MIN_STAT_SCALE or larger; the last ones are left out first.
pub fn label(name: &str, second: &str, diam: f64, stats: &[String], hp: bool) -> Result<Label> {
    let rmax = base_dims(diam).0 - 1.1;
    let words: Vec<&str> = name.split_whitespace().collect();
    for n_stats in (0..=stats.len()).rev() {
        let mut best: Option<(Vec<String>, f64)> = None;
        for n in 1..=words.len().min(4) {
            for tail in tails(second, &stats[..n_stats], hp) {
                let lines: Vec<String> = wrap(&words, n).into_iter().chain(tail).collect();
                if let Some(k) = fitting_scale(&lines, em(diam), rmax)?.filter(|k| best.as_ref().is_none_or(|b| *k > b.1)) {
                    best = Some((lines, k));
                }
            }
        }
        if let Some((lines, scale)) = best.filter(|b| n_stats == 0 || b.1 >= MIN_STAT_SCALE) {
            return Ok(Label { lines, scale, left_out: stats[n_stats..].to_vec() });
        }
    }
    Err(format!("the text \"{name}\" does not fit a {diam} mm base").into())
}

fn em(diam: f64) -> f64 {
    if diam <= 30.0 { 2.6 } else { 4.4 }
}

/// The strokes widened toward the smallest feature size, and mirrored: seen from below, the reader's right is -X.
fn to_cut(cfg: &Cfg, text: &CrossSection) -> CrossSection {
    text.offset(cfg.pick(0.08, 0.15), JoinType::Round, 2.0, 0).simplify(0.005).mirror(1.0, 0.0)
}

fn cut(m: &Manifold, text: &CrossSection, at: [f64; 2]) -> Manifold {
    m - &Manifold::extrude(text, DEPTH + 0.1).translate(at[0], at[1], -0.1)
}

/// The figure with the text in the underside of its base (z = 0).
pub fn engrave(cfg: &Cfg, m: &Manifold, label: &Label, diam: f64) -> Result<Manifold> {
    Ok(cut(m, &to_cut(cfg, &layout(&label.lines, em(diam) * label.scale)?), [0.0; 2]))
}

/// Ways to set a building's key: on one line, or split in two at an underscore.
fn key_layouts(key: &str) -> Result<Vec<CrossSection>> {
    let splits = key.match_indices('_').map(|(i, _)| vec![&key[..=i], &key[i + 1..]]);
    std::iter::once(vec![key]).chain(splits).map(|lines| layout(&lines, KEY_EM)).collect()
}

/// The key in the underside of `m`, as large as fits w x d mm round the origin less a margin of 2 mm.
pub fn engrave_key(cfg: &Cfg, m: &Manifold, key: &str, w: f64, d: f64) -> Result<Manifold> {
    let mut best: Option<(f64, CrossSection)> = None;
    for cs in key_layouts(key)? {
        let b = section_bounds(&cs);
        let k = ((w - 4.0) / (b[2] - b[0])).min((d - 4.0) / (b[3] - b[1])).min(1.0);
        if best.as_ref().is_none_or(|b| k > b.0 + 1e-6) {
            best = Some((k, cs));
        }
    }
    match best {
        Some((k, cs)) if k * KEY_EM >= MIN_KEY_EM => Ok(cut(m, &to_cut(cfg, &cs.scale(k, k)), [0.0; 2])),
        _ => Err(format!("the key {key} does not fit a {w:.1} x {d:.1} mm underside").into()),
    }
}

/// Raster of an underside that can take an engraving: solid from the bottom up to one minimum feature above the
/// letters, and 1 mm clear of every edge.
struct Underside {
    x0: f64,
    y0: f64,
    nx: usize,
    ny: usize,
    /// Number of solid nodes below and to the left: (ny + 1) rows of nx + 1.
    sums: Vec<u32>,
}

impl Underside {
    const STEP: f64 = 0.25;

    fn new(cfg: &Cfg, m: &Manifold) -> Option<Underside> {
        let at = |z: f64| m.slice_to_cross_section(z);
        let cs = &(&at(0.02) ^ &at(DEPTH)) ^ &at(DEPTH + cfg.min_feature());
        let cs = cs.offset(-1.0, JoinType::Round, 2.0, 0);
        if cs.is_empty() {
            return None;
        }
        let [x0, y0, x1, y1] = section_bounds(&cs);
        let nodes = |a: f64, b: f64| ((b - a) / Self::STEP) as usize + 3;
        let (nx, ny) = (nodes(x0, x1), nodes(y0, y1));
        let rings = cs.to_polygons();
        let mut sums = vec![0u32; (nx + 1) * (ny + 1)];
        for iy in 0..ny {
            let y = y0 + iy as f64 * Self::STEP;
            let mut hits: Vec<f64> = Vec::new();
            for ring in &rings {
                for (i, a) in ring.iter().enumerate() {
                    let b = ring[(i + 1) % ring.len()];
                    if (a[1] <= y) != (b[1] <= y) {
                        hits.push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                    }
                }
            }
            hits.sort_by(f64::total_cmp);
            let mut row = 0;
            for ix in 0..nx {
                let x = x0 + ix as f64 * Self::STEP;
                row += (hits.partition_point(|h| *h <= x) % 2) as u32;
                sums[(iy + 1) * (nx + 1) + ix + 1] = sums[iy * (nx + 1) + ix + 1] + row;
            }
        }
        Some(Underside { x0, y0, nx, ny, sums })
    }

    /// The node nearest to `middle` round which w x h mm are solid.
    fn place(&self, w: f64, h: f64, middle: [f64; 2]) -> Option<[f64; 2]> {
        let half = |a: f64| (a / 2.0 / Self::STEP).ceil() as usize;
        let (hx, hy) = (half(w), half(h));
        let (kx, ky) = (2 * hx + 1, 2 * hy + 1);
        if kx > self.nx || ky > self.ny {
            return None;
        }
        let sum = |iy: usize, ix: usize| self.sums[iy * (self.nx + 1) + ix];
        let mut best: Option<(f64, [f64; 2])> = None;
        for iy in 0..=self.ny - ky {
            for ix in 0..=self.nx - kx {
                if sum(iy + ky, ix + kx) + sum(iy, ix) - sum(iy + ky, ix) - sum(iy, ix + kx) != (kx * ky) as u32 {
                    continue;
                }
                let p = [self.x0 + (ix + hx) as f64 * Self::STEP, self.y0 + (iy + hy) as f64 * Self::STEP];
                let d = (p[0] - middle[0]).hypot(p[1] - middle[1]);
                if best.is_none_or(|b| d < b.0) {
                    best = Some((d, p));
                }
            }
        }
        best.map(|b| b.1)
    }
}

/// The key in the underside (z = 0) of `m` where it fits with the largest letters, as near to the middle of the piece as
/// possible; on a long narrow piece it may run along Y. None if it does not fit anywhere.
pub fn engrave_where_fits(cfg: &Cfg, m: &Manifold, key: &str) -> Result<Option<Manifold>> {
    let Some(under) = Underside::new(cfg, m) else { return Ok(None) };
    let b = bounds(m);
    let middle = [(b[0] + b[3]) / 2.0, (b[1] + b[4]) / 2.0];
    let layouts = key_layouts(key)?;
    for k in linspace(1.0, MIN_KEY_EM / KEY_EM, 14) {
        for turn in [0.0, 90.0] {
            for cs in &layouts {
                let b = section_bounds(cs);
                // centered across but not exactly up and down: allow for the larger half
                let (w, h) = ((b[2] - b[0]) * k, 2.0 * b[3].max(-b[1]) * k);
                let (w, h) = if turn == 0.0 { (w, h) } else { (h, w) };
                if let Some(at) = under.place(w, h, middle) {
                    return Ok(Some(cut(m, &to_cut(cfg, &cs.scale(k, k)).rotate(turn), at)));
                }
            }
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bases::bevel_base;
    use crate::kits::village::bx;

    #[test]
    fn the_table_is_read_as_python_reads_it() {
        assert_eq!(second_line("wolf"), Some("HP 11"));
        assert_eq!(second_line("giant_rat"), Some("HP 7")); // several entries on one line
        assert_eq!(second_line("cooper"), Some("HP 4 (Commoner)"));
        assert_eq!(second_line("dorotabo"), Some("Folklore"));
        for name_only in ["ooze", "piercer", "grell", "flumph", "no_such_figure"] {
            assert_eq!(second_line(name_only), None, "{name_only}");
        }
        let odd = "\nHP = {\n    \"a\": None, \"b\": \"HP 1\",  # \"c\": \"HP 2\"\n    # \"d\": \"HP 3\"\n}\n";
        assert_eq!(second_lines(odd), [("b", "HP 1")]);
        let table = second_lines(include_str!("../../dnd-minis/src/detailkit/engrave.py"));
        assert!(table.len() > 500, "{}", table.len());
        assert!(table.iter().all(|(k, _)| k.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')));
    }

    /// Reference values: `label_layout` and `engraving_section` of `engrave.py`, which draw the text as a picture and
    /// trace that: areas differ by up to 2 %, edges by 0.05 mm.
    #[test]
    fn labels_match_python() {
        let check = |key: &str, name: &str, diam: f64, stats: &[&str], hp: bool, lines: &[&str], area: f64, bounds: [f64; 4]| {
            let stats: Vec<String> = stats.iter().map(|s| s.to_string()).collect();
            let l = label(name, second_line(key).unwrap_or(""), diam, &stats, hp).unwrap();
            assert_eq!((&l.lines[..], l.scale, l.left_out.len()), (&lines.iter().map(|s| s.to_string()).collect::<Vec<_>>()[..], 1.0, 0));
            let cs = to_cut(&Cfg::default(), &layout(&l.lines, em(diam)).unwrap());
            assert!((cs.area() / area - 1.0).abs() < 0.02, "{name}: {} is not {area}", cs.area());
            for (a, b) in section_bounds(&cs).into_iter().zip(bounds) {
                assert!((a - b).abs() < 0.05, "{name}: {:?} is not {bounds:?}", section_bounds(&cs));
            }
        };
        let stats = ["AC 13", "CR 1/4"];
        check("wolf", "Wolf", 25.0, &[], true, &["Wolf", "HP 11"], 18.4029, [-4.171, -2.607, 4.171, 2.708]);
        check("wolf", "Wolf", 25.0, &stats, true, &["Wolf", "HP 11  AC 13", "CR 1/4"], 37.7618, [-9.285, -4.42, 9.285, 4.294]);
        check(
            "barmaid", "Barmaid", 25.0, &["AC 10", "CR 0"], true,
            &["Barmaid", "HP 4  AC 10", "CR 0", "(Commoner)"], 61.3109, [-8.94, -6.12, 8.937, 5.88],
        );
        check(
            "human_fighter", "Human Fighter", 25.0, &[], true,
            &["Human", "Fighter", "Player", "character"], 54.0593, [-7.022, -5.81, 7.02, 5.798],
        );
        check(
            "blob_of_annihilation", "Blob of Annihilation", 50.0, &[], false,
            &["Blob of", "Annihilation"], 88.148, [-14.921, -4.408, 14.918, 4.527],
        );
        check("dorotabo", "Dorotabo", 25.0, &[], true, &["Dorotabo", "Folklore"], 31.5494, [-6.734, -2.638, 6.736, 2.708]);
        // pairs of letters that the font sets closer
        check("x", "Avatar To Wave Type", 25.0, &[], true, &["Avatar To", "Wave Type"], 34.5315, [-7.814, -3.176, 7.814, 2.626]);
    }

    #[test]
    fn numbers_without_room_are_left_out() {
        let stats = ["AC 13".to_string(), "a very long line of text that no base has room for".to_string()];
        let l = label("Wolf", "HP 11", 25.0, &stats, false).unwrap();
        assert_eq!((&l.lines[..], &l.left_out[..]), (&["Wolf".to_string(), "AC 13".into()][..], &stats[1..]));
        assert!(label("Unpronounceablenamewithoutanyspaceinit", "", 25.0, &[], true).is_err());
    }

    #[test]
    fn the_text_is_cut_into_the_underside() {
        let cfg = Cfg::default();
        let base = bevel_base(25.0, &cfg);
        let l = label("Wolf", "HP 11", 25.0, &[], true).unwrap();
        let m = engrave(&cfg, &base, &l, 25.0).unwrap();
        assert!((base.volume() - m.volume() - 7.361).abs() < 0.15, "{}", base.volume() - m.volume());
        assert_eq!(bounds(&m)[2], 0.0);
        assert_eq!(m.decompose().len(), 1);
    }

    #[test]
    fn keys_go_where_the_underside_is_solid() {
        let cfg = Cfg::default();
        // a plate with a hole in the middle: the key has to move off it
        let plate = &bx(-25.0, 25.0, -25.0, 25.0, 0.0, 2.0) - &bx(-6.0, 6.0, -6.0, 6.0, -1.0, 3.0);
        let cut = engrave_where_fits(&cfg, &plate, "old_mill").unwrap().unwrap();
        let gone = &plate - &cut;
        assert!(gone.volume() > 3.0 && bounds(&gone)[5] <= DEPTH + 1e-6);
        assert!((&gone ^ &bx(-7.0, 7.0, -7.0, 7.0, 0.0, 2.0)).volume() < 1e-9);
        // upright on a narrow piece; not at all on a small one
        let strip = bx(-4.0, 4.0, -30.0, 30.0, 0.0, 2.0);
        let b = bounds(&(&strip - &engrave_where_fits(&cfg, &strip, "old_mill").unwrap().unwrap()));
        assert!(b[4] - b[1] > 2.0 * (b[3] - b[0]), "{b:?}");
        assert!(engrave_where_fits(&cfg, &bx(-3.0, 3.0, -3.0, 3.0, 0.0, 2.0), "old_mill").unwrap().is_none());
        let keyed = engrave_key(&cfg, &plate, "old_mill", 50.8, 50.8).unwrap();
        assert!(keyed.volume() < plate.volume());
        assert!(engrave_key(&cfg, &plate, "old_mill", 6.0, 6.0).is_err());
    }
}
