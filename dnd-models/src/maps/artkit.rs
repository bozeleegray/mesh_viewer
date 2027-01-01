//! Drawing parts of the three village maps Royal Capital (#33), Japan-Inspired Village (#34) and Jungle Temple City (#1634), from
//! `dnd-maps/src/artkit.py`: laid stone courses, coping, planted trees, flights of steps, inlays, and small parts for props.
//!
//! Random numbers are drawn in the same order as in Python, with the exceptions named in `style` and in `draw::cells`.
use super::draw::{cells, clipped, fire, flat, points_in, resized, solid, stone, stroke, WHITE};
use super::flat::{Cap, Inside, Join, Line, Region};
use super::grid::{Point, Sheet, PITCH};
use super::organic::curve_spine;
use super::palette::{hex, Color, INK, PAPER};
use super::pdf::{Canvas, Paint};
use super::random::Random;
use super::style::{crown, fill, ink_line, ink_outline, lobed, soft_shadow, Leaves, Shadow, SHADOW};
use manifold_csg::CrossSection;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

pub const BRONZE: Color = hex(0x7b8f78);
pub const IRON: Color = hex(0x4a4a50);
pub const WOODS: [Color; 4] = [hex(0xa67c4e), hex(0x8f6a42), hex(0xb98f60), hex(0x7a5636)];
/// Tones of a material: plain, darker, lighter, darkest.
pub type Tones = [Color; 4];
pub const ASHLAR: Tones = [hex(0xcdc6b7), hex(0xc3bbab), hex(0xd7d0c2), hex(0xb8b0a0)];
pub const GRANITE: Tones = [hex(0xb7b5ae), hex(0xa9a7a0), hex(0xc5c3bc), hex(0x9c9a93)];
pub const LIMESTONE: Tones = [hex(0xded6c1), hex(0xd2c9b2), hex(0xe8e1cf), hex(0xc6bda5)];
pub const MARKET: Tones = [hex(0xcbb99b), hex(0xc0ad8e), hex(0xd6c6aa), hex(0xb39f80)];
pub const SETTS: Tones = [hex(0xa7a297), hex(0x9a958a), hex(0xb4afa4), hex(0x8d887d)];
pub const WARM_SETTS: Tones = [hex(0xb3a288), hex(0xa6957b), hex(0xc0b096), hex(0x98876d)];
pub const WOOD: Tones = [hex(0xa67c4e), hex(0x98703f), hex(0xb48a5c), hex(0x8a6438)];

/// Tones by the name that the files of the maps use.
pub fn tones(name: &str) -> Option<Tones> {
    Some(match name {
        "ashlar" => ASHLAR,
        "granite" => GRANITE,
        "limestone" => LIMESTONE,
        "market" => MARKET,
        "setts" => SETTS,
        "warm_setts" => WARM_SETTS,
        "wood" => WOOD,
        _ => return None,
    })
}

const EDGE: Color = hex(0x7d766b);
const ORIGIN: Point = [0.0, 0.0];

fn disc(c: Point, r: f64) -> CrossSection {
    CrossSection::disc(c, r, 16)
}

/// The point `r` from c in direction a.
fn polar(c: Point, r: f64, a: f64) -> Point {
    [c[0] + r * a.cos(), c[1] + r * a.sin()]
}

/// A direction `k` of `n` round a circle, with Python's 6.283 for a full turn.
fn round(k: u32, n: u32) -> f64 {
    6.283 * f64::from(k) / f64::from(n)
}

fn shadow(by: Point, spread: f64, alpha: f64, steps: u32) -> Shadow {
    Shadow { by, spread, alpha, steps, color: SHADOW }
}

// ---------------------------------------------------------------- many shapes in one path

/// Many lines as one path. `round`: round ends.
#[allow(clippy::too_many_arguments)]
pub fn segs(cv: &mut Canvas, sheet: &Sheet, lines: &[Vec<Point>], color: Color, width: f64, alpha: f64, round: bool) {
    if lines.is_empty() {
        return;
    }
    cv.scope(|cv| {
        cv.stroke_color(color);
        cv.line_width(width);
        cv.round_caps(round);
        cv.round_joins(true);
        if alpha < 1.0 {
            cv.stroke_alpha(alpha);
        }
        lines.iter().for_each(|l| sheet.path(cv, l, false));
        cv.draw(Paint::Stroke);
    });
}

fn filled(cv: &mut Canvas, color: Color, alpha: f64, draw: impl FnOnce(&mut Canvas)) {
    cv.scope(|cv| {
        cv.fill_color(color);
        if alpha < 1.0 {
            cv.fill_alpha(alpha);
        }
        draw(cv);
        cv.draw(Paint::Fill);
    });
}

/// Many simple outlines as one filled path.
pub fn polys(cv: &mut Canvas, sheet: &Sheet, shapes: &[Vec<Point>], color: Color, alpha: f64) {
    if !shapes.is_empty() {
        filled(cv, color, alpha, |cv| shapes.iter().for_each(|s| sheet.path(cv, s, true)));
    }
}

/// Many small discs as one filled path.
pub fn dots(cv: &mut Canvas, sheet: &Sheet, pts: &[Point], r: f64, color: Color, alpha: f64) {
    if !pts.is_empty() {
        filled(cv, color, alpha, |cv| {
            for &p in pts {
                let [x, y] = sheet.p(p);
                cv.circle(x, y, r * PITCH);
            }
        });
    }
}

/// Shapes by the number of their tone, in the order in which the tones were first drawn.
#[derive(Default)]
struct ByTone(Vec<(usize, Vec<Vec<Point>>)>);

impl ByTone {
    fn add(&mut self, tone: usize, shape: Vec<Point>) {
        match self.0.iter_mut().find(|t| t.0 == tone) {
            Some(t) => t.1.push(shape),
            None => self.0.push((tone, vec![shape])),
        }
    }
}

// ---------------------------------------------------------------- laid stone

/// Rows of dressed stones.
#[derive(Clone, Copy, Debug)]
pub struct Courses {
    /// Depth of a row, and about how long a stone is.
    pub h: f64,
    pub w: f64,
    /// The rows run along y instead of x.
    pub along_y: bool,
    /// Width and opacity of the joints.
    pub width: f64,
    pub alpha: f64,
    /// By how much of a stone every second row is set off; how much the lengths vary.
    pub bond: f64,
    pub jitter: f64,
}

impl Courses {
    pub const fn new(h: f64, w: f64) -> Courses {
        Courses { h, w, along_y: false, width: 0.6, alpha: 0.9, bond: 0.5, jitter: 0.3 }
    }
}

pub fn courses(cv: &mut Canvas, sheet: &Sheet, area: &CrossSection, rng: &mut Random, laid: Courses, tones: &Tones, joint: Color) {
    if area.is_empty() {
        return;
    }
    let Courses { h, w, along_y, width, alpha, bond, jitter } = laid;
    let (a, b) = (area.bounds().min(), area.bounds().max());
    let (a, b) = ([a[0].max(-0.6), a[1].max(-0.6)], [b[0].min(46.6), b[1].min(34.6)]);
    let swap = |p: Point| if along_y { [p[1], p[0]] } else { p };
    let ([x0, y0], [x1, y1]) = (swap(a), swap(b));
    let (mut by, mut joints) = (ByTone::default(), Vec::new());
    let rows = ((y1 - y0) / h).round_ties_even().max(1.0);
    let h = (y1 - y0) / rows;
    for r in 0..rows as u32 {
        let v = y0 + f64::from(r) * h;
        let mut u = x0 - w * if r % 2 == 1 { bond } else { 0.0 } - rng.uniform(0.0, 0.12) * w;
        if r > 0 {
            joints.push(vec![swap([x0, v]), swap([x1, v])]);
        }
        while u < x1 {
            let l = w * rng.uniform(1.0 - jitter, 1.0 + jitter);
            // a stone that only touches the area counts, as in Shapely
            let (p, q) = (swap([u - 1e-6, v - 1e-6]), swap([u + l + 1e-6, v + h + 1e-6]));
            if CrossSection::rect(p[0], p[1], q[0], q[1]).meets(area) {
                by.add(rng.below(tones.len()), [[u, v], [u + l, v], [u + l, v + h], [u, v + h]].map(swap).to_vec());
                joints.push(vec![swap([u, v]), swap([u, v + h])]);
            }
            u += l;
        }
    }
    clipped(cv, sheet, area, |cv| {
        fill(cv, sheet, area, tones[0], 1.0);
        for (tone, stones) in by.0.iter().filter(|t| t.0 > 0) {
            polys(cv, sheet, stones, tones[*tone], 1.0);
        }
        let lit: Vec<Vec<Point>> = joints.iter().map(|l| l.iter().map(|p| [p[0] + 0.018, p[1] + 0.018]).collect()).collect();
        segs(cv, sheet, &lit, WHITE, width, 0.35, false);
        segs(cv, sheet, &joints, joint, width, alpha, false);
    });
}

/// Irregular fitted slabs. Returns them.
pub fn slabs(cv: &mut Canvas, sheet: &Sheet, area: &CrossSection, rng: &mut Random, step: f64, tones: &Tones, joint: Color, gap: f64) -> Vec<CrossSection> {
    fill(cv, sheet, area, joint, 1.0);
    let all = cells(area, step, rng, gap);
    let (mut by, mut lit) = (ByTone::default(), Vec::new());
    for c in &all {
        for part in c.parts() {
            let ring = &part.outer.0;
            lit.push(ring[..ring.len().min(3)].to_vec());
            by.add(rng.below(tones.len()), ring[..ring.len() - 1].to_vec());
        }
    }
    by.0.iter().for_each(|(tone, shapes)| polys(cv, sheet, shapes, tones[*tone], 1.0));
    segs(cv, sheet, &lit, WHITE, 0.7, 0.35, true);
    all
}

/// Band of edge stones, `wide` across and about `step` long, just inside the outline of an area.
#[allow(clippy::too_many_arguments)]
pub fn coping(cv: &mut Canvas, sheet: &Sheet, area: &CrossSection, rng: &mut Random, tones: &Tones, wide: f64, width: f64, step: f64) {
    let (inner, inside) = (area.grow(-wide, Join::Miter), Inside::new(area));
    fill(cv, sheet, &area.difference(&inner), tones[2], 1.0);
    let mut ticks = Vec::new();
    for ring in area.parts().iter().flat_map(|p| std::iter::once(&p.outer).chain(&p.holes)) {
        let long = ring.length();
        let mut k = 0.0;
        while k < long {
            let (a, b) = (ring.at(k), ring.at(k + 0.02));
            let d = (b[0] - a[0]).hypot(b[1] - a[1]);
            let d = if d > 0.0 { d } else { 1.0 };
            let at = |s: f64| [a[0] - s * (b[1] - a[1]) / d, a[1] + s * (b[0] - a[0]) / d];
            let side = if inside.has(at(0.5 * wide)) { wide } else { -wide };
            ticks.push(vec![a, at(side)]);
            k += step * rng.uniform(0.8, 1.2);
        }
    }
    segs(cv, sheet, &ticks, EDGE, 0.6, 0.8, false);
    stroke(cv, sheet, &inner, EDGE, 0.7, 0.9);
    stroke(cv, sheet, area, INK, width, 1.0);
}

/// Tufts of grass in the joints, `per_sq` of them to a square, with blades of a length between `long`.
pub fn weeds(cv: &mut Canvas, sheet: &Sheet, area: &CrossSection, rng: &mut Random, per_sq: f64, color: Color, long: [f64; 2]) {
    let mut out = Vec::new();
    for p in points_in(area, area.area() * per_sq, rng) {
        for _ in 0..4 {
            let a = rng.uniform(-2.4, -0.7);
            out.push(vec![p, polar(p, rng.uniform(long[0], long[1]), a)]);
        }
    }
    segs(cv, sheet, &out, color, 0.9, 0.9, true);
}

/// Pointed leaf from p in direction a, `long` and 2 `half` wide.
pub fn leaf([x, y]: Point, a: f64, long: f64, half: f64) -> Vec<Point> {
    let (sa, ca) = a.sin_cos();
    let side = [0.25, 0.5, 0.75].map(|t: f64| [t, half * (PI * t.powf(0.8).min(1.0)).sin()]);
    let back = side.iter().rev().map(|&[t, v]| [t, -v]);
    let pts = [[0.0, 0.0]].into_iter().chain(side).chain([[1.0, 0.0]]).chain(back);
    pts.map(|[u, v]| [x + long * u * ca - v * sa, y + long * u * sa + v * ca]).collect()
}

/// `n` leaves round c, about r long; `a0`: direction of the first.
pub fn rosette_leaves(c: Point, r: f64, n: u32, half: f64, rng: &mut Random, a0: Option<f64>, vary: f64) -> Vec<Vec<Point>> {
    let a0 = a0.unwrap_or_else(|| rng.uniform(0.0, 6.28));
    (0..n)
        .map(|k| {
            let a = a0 + round(k, n) + rng.uniform(-0.15, 0.15);
            leaf(c, a, r * rng.uniform(1.0 - vary, 1.0 + vary), half)
        })
        .collect()
}

// ---------------------------------------------------------------- planted trees

/// Kind of a street or garden tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tree {
    Lime,
    Plane,
    Cherry,
    Maple,
    Cacao,
    Orchard,
    Pine,
}

impl Tree {
    /// By the name that the files of the maps use.
    pub fn named(name: &str) -> Option<Tree> {
        Some(match name {
            "lime" => Tree::Lime,
            "plane" => Tree::Plane,
            "cherry" => Tree::Cherry,
            "maple" => Tree::Maple,
            "cacao" => Tree::Cacao,
            "orchard" => Tree::Orchard,
            "pine" => Tree::Pine,
            _ => return None,
        })
    }

    fn leaves(self) -> Leaves {
        let [base, dark, light] = match self {
            Tree::Lime => [0x86ad4b, 0x557c30, 0xbcd37c],
            Tree::Plane => [0x96ab58, 0x66793a, 0xc9d592],
            Tree::Cherry => [0xefb9c9, 0xcf87a0, 0xfbe6ed],
            Tree::Maple => [0xc9603c, 0x94402a, 0xe8a067],
            Tree::Cacao => [0x4f8644, 0x33602f, 0x86b266],
            Tree::Orchard => [0x79a546, 0x4d7430, 0xaecb70],
            Tree::Pine => [0x5d8a4e, 0x355c36, 0x9dbb77],
        }
        .map(hex);
        Leaves { base, dark, light }
    }
}

/// Cloud-pruned pine: five pads of needles on a bent trunk.
fn pads(cv: &mut Canvas, sheet: &Sheet, [x, y]: Point, r: f64, rng: &mut Random) {
    const SQUASH: f64 = 0.72;
    let Leaves { base, dark, light } = Tree::Pine.leaves();
    let bend = rng.uniform(-0.5, 0.5).cos();
    let at = |u: f64, v: f64| [x + u * r, y + v * r];
    let trunk = [at(-0.75 * bend, 0.62), at(-0.2, 0.3), at(0.12, -0.05), at(0.45 * bend, -0.45)];
    let spots = [(at(-0.55, 0.36), 0.42), (at(0.5, 0.32), 0.44), (at(-0.42, -0.28), 0.44), (at(0.42, -0.36), 0.42), (at(0.02, 0.02), 0.5)];
    for (c, k) in spots {
        let fall = shadow([0.16 * r + 0.05, 0.22 * r + 0.06], 0.14, 0.35, 3);
        soft_shadow(cv, sheet, &resized(&disc(c, k * r), [1.15, SQUASH]), fall);
    }
    ink_line(cv, sheet, &trunk, 5.2 * r + 1.2, INK, 1.0);
    ink_line(cv, sheet, &trunk, 5.2 * r, hex(0x8a6242), 1.0);
    for (c, k) in spots {
        let k = k * rng.uniform(0.9, 1.1);
        let pad = lobed(ORIGIN, k * r, rng, Some(9)).0.stretch([1.15, SQUASH], ORIGIN).translate(c[0], c[1]);
        fill(cv, sheet, &pad, dark, 1.0);
        let top = resized(&pad, [0.86, 0.84]).translate(-0.03 * r, -0.05 * r);
        fill(cv, sheet, &top, base, 1.0);
        fill(cv, sheet, &resized(&pad, [0.5, 0.45]).translate(-0.08 * r, -0.09 * r), light, 0.6);
        let needles: Vec<Vec<Point>> =
            points_in(&top, 60.0 * k * r * r + 6.0, rng).into_iter().map(|p| vec![p, polar(p, 0.05, rng.uniform(-2.5, -0.6))]).collect();
        segs(cv, sheet, &needles, dark, 0.6, 0.8, true);
        ink_outline(cv, sheet, &pad, rng, 0.9, INK, 0.9, 0.008);
    }
}

pub fn tree(cv: &mut Canvas, sheet: &Sheet, c: Point, r: f64, rng: &mut Random, kind: Tree, shade: bool) {
    if kind == Tree::Pine {
        return pads(cv, sheet, c, r, rng);
    }
    let leaves = kind.leaves();
    if shade {
        soft_shadow(cv, sheet, &disc(c, 0.92 * r), shadow([0.12 + 0.2 * r, 0.16 + 0.24 * r], 0.3, 0.4, 5));
    }
    // fallen petals and leaves
    let fallen = |rng: &mut Random, n: f64, sd: f64| -> Vec<Point> {
        (0..(n * r) as u32).map(|_| [c[0] + rng.gauss(0.0, sd) * r, c[1] + rng.gauss(0.0, sd) * r]).collect()
    };
    match kind {
        Tree::Cherry => dots(cv, sheet, &fallen(rng, 70.0, 0.75), 0.022, hex(0xf3c6d4), 1.0),
        Tree::Maple => dots(cv, sheet, &fallen(rng, 40.0, 0.7), 0.024, hex(0xd07a45), 1.0),
        _ => {}
    }
    let g = crown(cv, sheet, c, r, rng, leaves, false, true);
    let inner = |d: f64| g.grow(-d, Join::Round(16));
    match kind {
        Tree::Cherry | Tree::Maple => {
            dots(cv, sheet, &points_in(&inner(0.05), 60.0 * r * r, rng), 0.024, leaves.light, 1.0);
            dots(cv, sheet, &points_in(&inner(0.05), 34.0 * r * r, rng), 0.02, leaves.dark, 0.8);
        }
        Tree::Lime => dots(cv, sheet, &points_in(&inner(0.05), 40.0 * r * r, rng), 0.02, leaves.light, 0.8),
        Tree::Cacao => {
            let small: Vec<_> = points_in(&g, 26.0 * r * r, rng).into_iter().map(|p| leaf(p, rng.uniform(0.0, 6.28), 0.16, 0.035)).collect();
            polys(cv, sheet, &small, leaves.light, 0.75);
            for p in points_in(&inner(0.12 * r), 7.0 * r, rng) {
                let pod = CrossSection::polygon(&leaf(p, rng.uniform(0.0, 3.0), 0.13, 0.04));
                flat(cv, sheet, &pod, *rng.choice(&[hex(0xd9803a), hex(0xb8442f), hex(0xe0b23f)]), 0.4);
            }
        }
        Tree::Orchard => dots(cv, sheet, &points_in(&inner(0.08), 16.0 * r, rng), 0.035, hex(0xd9663a), 1.0),
        Tree::Plane | Tree::Pine => {}
    }
}

/// Opening in the paving round a trunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pit {
    Square,
    Round,
}

/// Street and garden trees of about the radius r at the given points (feature `planted`).
pub fn planted(cv: &mut Canvas, sheet: &Sheet, at: &[Point], r: f64, kind: Tree, pit: Option<Pit>, rng: &mut Random) {
    for &[x, y] in at {
        let g = match pit {
            Some(Pit::Square) => CrossSection::rect(x - 0.3, y - 0.3, x + 0.3, y + 0.3),
            Some(Pit::Round) => disc([x, y], 0.36),
            None => continue,
        };
        flat(cv, sheet, &g, hex(0x8d7350), 0.8);
        stroke(cv, sheet, &g.grow(-0.06, Join::Round(16)), PAPER, 0.6, 0.5);
    }
    // those in front cover those behind
    let mut at = at.to_vec();
    at.sort_by(|a, b| a[1].total_cmp(&b[1]));
    for c in at {
        tree(cv, sheet, c, r * rng.uniform(0.9, 1.08), rng, kind, true);
    }
}

// ---------------------------------------------------------------- steps and inlays

/// Side of the map toward which a flight of steps goes down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Down {
    North,
    South,
    East,
    West,
}

/// Flight of steps in the frame [x0, y0, x1, y1] (feature `steps`). `treads`: how many, if not as many as fit; `cheeks`: walls at
/// its sides.
pub fn steps(cv: &mut Canvas, sheet: &Sheet, [x0, y0, x1, y1]: [f64; 4], down: Down, treads: Option<u32>, tones: &Tones, cheeks: bool) {
    let upright = matches!(down, Down::North | Down::South);
    let long = if upright { y1 - y0 } else { x1 - x0 };
    let n = treads.unwrap_or_else(|| (4.5 * long).round_ties_even().max(3.0) as u32);
    // the line across the flight at the part t of its length, from the top
    let across = |t: f64| match down {
        Down::South => [[x0, y0 + t * long], [x1, y0 + t * long]],
        Down::North => [[x0, y1 - t * long], [x1, y1 - t * long]],
        Down::East => [[x0 + t * long, y0], [x0 + t * long, y1]],
        Down::West => [[x1 - t * long, y0], [x1 - t * long, y1]],
    };
    let whole = CrossSection::rect(x0, y0, x1, y1);
    soft_shadow(cv, sheet, &whole, shadow([0.1, 0.13], 0.15, 0.35, 4));
    let mut risers = Vec::new();
    for k in 0..n {
        let (a, b) = (across(f64::from(k) / f64::from(n)), across(f64::from(k + 1) / f64::from(n)));
        let tread = CrossSection::polygon(&[a[0], a[1], b[1], b[0]]);
        fill(cv, sheet, &tread, if k % 2 == 1 { tones[2] } else { tones[0] }, 1.0);
        fill(cv, sheet, &tread, SHADOW, 0.22 * f64::from(k) / f64::from(n));
        risers.push(b.to_vec());
    }
    let [sx, sy] = match down {
        Down::South => [0.0, 0.045],
        Down::North => [0.0, -0.045],
        Down::East => [0.045, 0.0],
        Down::West => [-0.045, 0.0],
    };
    let moved = |lines: &[Vec<Point>], s: f64| -> Vec<Vec<Point>> { lines.iter().map(|l| l.iter().map(|p| [p[0] + s * sx, p[1] + s * sy]).collect()).collect() };
    segs(cv, sheet, &moved(&risers[..risers.len() - 1], 1.0), SHADOW, 3.2, 0.35, false);
    segs(cv, sheet, &moved(&risers, -1.0), WHITE, 1.4, 0.6, false);
    segs(cv, sheet, &risers, INK, 0.9, 0.9, false);
    if cheeks {
        let w = 0.15;
        let walls = if upright { [[x0, y0, x0 + w, y1], [x1 - w, y0, x1, y1]] } else { [[x0, y0, x1, y0 + w], [x0, y1 - w, x1, y1]] };
        for [a, b, c, d] in walls {
            solid(cv, sheet, &CrossSection::rect(a, b, c, d), tones[2], 0.9, 0.05, 0.03);
        }
    }
    stroke(cv, sheet, &whole, INK, 1.1, 1.0);
}

/// Star with n points of length r, the first to the north; `inner`: how far out the corners between them lie.
fn star(c: Point, r: f64, n: u32, inner: f64) -> CrossSection {
    let pts: Vec<Point> = (0..2 * n).map(|k| polar(c, if k % 2 == 0 { r } else { r * inner }, PI * f64::from(k) / f64::from(n) - FRAC_PI_2)).collect();
    CrossSection::polygon(&pts)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inlay {
    Compass,
    Sun,
    Arcane,
    /// The compass in the colors of a garden.
    Garden,
}

/// Inlay of colored stone in the paving (feature `inlay`).
pub fn inlay(cv: &mut Canvas, sheet: &Sheet, c: Point, r: f64, style: Inlay) {
    let [base, dark, mid, gold] = match style {
        Inlay::Compass => [0xd9d1bf, 0x8a6f58, 0x41566e, 0xc8a24e],
        Inlay::Sun => [0xd8cba6, 0xa9573c, 0xc98a45, 0xe4c06a],
        Inlay::Arcane => [0xc9c6cf, 0x5d5a93, 0x7c78ad, 0xb9a45a],
        Inlay::Garden => [0xd9d1bf, 0xa19680, 0x8d9c78, 0xc8a24e],
    }
    .map(hex);
    let d = |k: f64| CrossSection::disc(c, k * r, 24);
    flat(cv, sheet, &d(1.0), base, 1.1);
    let ring = d(0.96).difference(&d(0.84));
    fill(cv, sheet, &ring, mid, 0.75);
    let n = ((14.0 * r) as u32).max(12);
    let joints: Vec<Vec<Point>> = (0..n).map(|i| [0.84, 0.96].map(|k| polar(c, k * r, round(i, n))).to_vec()).collect();
    segs(cv, sheet, &joints, base, 1.4, 1.0, false);
    stroke(cv, sheet, &ring, INK, 0.7, 1.0);
    match style {
        Inlay::Arcane => {
            for m in [0.0_f64, 60.0] {
                let p = [0.0, 120.0, 240.0, 0.0].map(|a| polar(c, 0.82 * r, (m + a - 90.0).to_radians()));
                ink_line(cv, sheet, &p, 2.6, dark, 0.9);
                ink_line(cv, sheet, &p, 1.0, gold, 0.9);
            }
            for i in 0..6 {
                flat(cv, sheet, &disc(polar(c, 0.62 * r, (60.0 * f64::from(i) - 60.0).to_radians()), 0.085 * r), mid, 0.7);
            }
            flat(cv, sheet, &d(0.24), dark, 0.8);
            flat(cv, sheet, &star(c, 0.2 * r, 4, 0.35), gold, 0.5);
        }
        Inlay::Sun => {
            flat(cv, sheet, &star(c, 0.8 * r, 16, 0.66), mid, 0.7);
            flat(cv, sheet, &d(0.48), base, 0.8);
            for i in 0..20 {
                flat(cv, sheet, &CrossSection::disc(polar(c, 0.4 * r, round(i, 20)), 0.045 * r, 4), dark, 0.4);
            }
            flat(cv, sheet, &d(0.29), dark, 0.8);
            flat(cv, sheet, &star(c, 0.24 * r, 8, 0.5), gold, 0.5);
        }
        Inlay::Compass | Inlay::Garden => {
            for (turn, k, color) in [(FRAC_PI_4, 0.74, mid), (0.0, 0.82, dark)] {
                for i in 0..4 {
                    let a = turn - FRAC_PI_2 + FRAC_PI_2 * f64::from(i);
                    for (s, color) in [(1.0, color), (-1.0, WHITE)] {
                        let half = CrossSection::polygon(&[c, polar(c, k * r, a), polar(c, 0.24 * k * r, a + s * FRAC_PI_4)]);
                        fill(cv, sheet, &half, color, 0.85);
                        stroke(cv, sheet, &half, INK, 0.6, 1.0);
                    }
                }
            }
            flat(cv, sheet, &d(0.11), gold, 0.8);
        }
    }
}

/// Stepping stones of about the radius `size`, `step` apart along a curve through the points (feature `stepping`).
pub fn stepping(cv: &mut Canvas, sheet: &Sheet, track: &[Point], step: f64, size: f64, tones: &Tones, rng: &mut Random) {
    let line = Line(curve_spine(track));
    let long = line.length();
    let (mut k, mut side) = (0.0, 0.07);
    while k <= long {
        let (p, q) = (line.at(k), line.at(k + 0.02));
        let d = (q[0] - p[0]).hypot(q[1] - p[1]);
        let d = if d > 0.0 { d } else { 1.0 };
        let c = [p[0] - (q[1] - p[1]) / d * side, p[1] + (q[0] - p[0]) / d * side];
        let radii = [size * rng.uniform(0.85, 1.15), size * rng.uniform(0.7, 0.95)];
        let ang = rng.uniform(0.0, 3.0);
        let g = stone(c, radii, rng, ang);
        solid(cv, sheet, &g, *rng.choice(tones), 0.8, 0.04, 0.02);
        side = -side;
        k += step;
    }
}

// ---------------------------------------------------------------- small parts for props

/// Turned by degrees about the origin of a prop.
pub fn turn(area: &CrossSection, deg: f64) -> CrossSection {
    area.turn(deg, ORIGIN)
}

/// The same for lines.
pub fn lines_turn(deg: f64, lines: &[Vec<Point>]) -> Vec<Vec<Point>> {
    let (s, c) = deg.to_radians().sin_cos();
    lines.iter().map(|l| l.iter().map(|&[x, y]| [x * c - y * s, x * s + y * c]).collect()).collect()
}

pub fn flame(cv: &mut Canvas, sheet: &Sheet, c: Point, r: f64) {
    fire(cv, sheet, c, r, false);
}

/// Standing stone figure from above: shoulders, a raised arm, and the head.
pub fn figure(cv: &mut Canvas, sheet: &Sheet, c: Point, r: f64, stone: Color, deg: f64) {
    let put = |g: &CrossSection| turn(g, deg).translate(c[0], c[1]);
    solid(cv, sheet, &put(&disc(ORIGIN, r).stretch([1.25, 0.72], ORIGIN)), stone, 0.7, 0.08, 0.02);
    let arm = Line(vec![[0.9 * r, 0.0], [1.5 * r, -r]]).band(0.2 * r, Cap::Round, Join::Round(16));
    solid(cv, sheet, &put(&arm), stone, 0.6, 0.04, 0.01);
    solid(cv, sheet, &disc(c, 0.52 * r), stone, 0.7, 0.03, 0.02);
}

/// Pot of radius r, and the blossoms of what grows in it.
pub fn pot(cv: &mut Canvas, sheet: &Sheet, c: Point, r: f64, color: Color, plant: Option<(Color, &mut Random)>) {
    solid(cv, sheet, &disc(c, r), color, 0.8, 0.06, 0.02);
    flat(cv, sheet, &disc(c, 0.7 * r), hex(0x5e4a34), 0.5);
    if let Some((blossom, rng)) = plant {
        polys(cv, sheet, &rosette_leaves(c, 1.25 * r, 9, 0.2 * r, rng, None, 0.15), hex(0x6f9a45), 1.0);
        let pts: Vec<Point> = (0..9).map(|_| [c[0] + rng.gauss(0.0, 0.5) * r, c[1] + rng.gauss(0.0, 0.5) * r]).collect();
        dots(cv, sheet, &pts, 0.17 * r, blossom, 1.0);
    }
}

/// Striped cloth roof of w x h about the origin, turned by `deg`. Its front, which looks south before the turn, can be scalloped.
/// `stripes`: how many, if not as many as fit.
#[allow(clippy::too_many_arguments)]
pub fn awning(cv: &mut Canvas, sheet: &Sheet, [w, h]: [f64; 2], deg: f64, color: Color, second: Option<Color>, stripes: Option<u32>, scallop: bool) {
    let n = stripes.unwrap_or_else(|| ((w / 0.22) as u32).max(3));
    let wide = w / f64::from(n);
    let edge = |k: u32| -w / 2.0 + f64::from(k) * wide;
    let stripe = |k: u32, to: u32| {
        let cloth = CrossSection::rect(edge(k), -h / 2.0, edge(to), h / 2.0);
        let lobes = (k..if scallop { to } else { k }).map(|i| CrossSection::disc([edge(i) + wide / 2.0, h / 2.0], wide / 2.0, 6));
        turn(&CrossSection::batch_union(&std::iter::once(cloth).chain(lobes).collect::<Vec<_>>()), deg)
    };
    let full = stripe(0, n);
    soft_shadow(cv, sheet, &full, shadow([0.16, 0.22], 0.12, 0.42, 4));
    fill(cv, sheet, &full, second.unwrap_or(hex(0xf0e6cf)), 1.0);
    for k in (0..n).step_by(2) {
        fill(cv, sheet, &stripe(k, k + 1), color, 1.0);
    }
    fill(cv, sheet, &turn(&CrossSection::rect(-w / 2.0, 0.0, w / 2.0, h / 2.0), deg), SHADOW, 0.12);
    ink_line(cv, sheet, &lines_turn(deg, &[vec![[-w / 2.0, 0.0], [w / 2.0, 0.0]]])[0], 0.7, INK, 0.6);
    stroke(cv, sheet, &full, INK, 1.0, 1.0);
}

/// Rows of wares of radius r on a counter [x0, y0, x1, y1], turned by `deg` about the origin of the prop.
pub fn goods(cv: &mut Canvas, sheet: &Sheet, [x0, y0, x1, y1]: [f64; 4], rng: &mut Random, deg: f64, colors: &[Color], r: f64) {
    let [n, m] = [x1 - x0, y1 - y0].map(|l| ((l / (2.3 * r)) as usize).max(1));
    for i in 0..n {
        for j in 0..m {
            let c = [x0 + (i as f64 + 0.5) * (x1 - x0) / n as f64, y0 + (j as f64 + 0.5) * (y1 - y0) / m as f64];
            let g = CrossSection::disc(c, r * rng.uniform(0.8, 1.05), 4);
            let color = if colors.len() < n { colors[i * colors.len() / n] } else { *rng.choice(colors) };
            flat(cv, sheet, &turn(&g, deg), color, 0.4);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maps::grid::Paper;

    type Draw<'a> = &'a dyn Fn(&mut Canvas, &Sheet, &mut Random);

    /// Every part that the comparison with Python draws, with the seed of its random numbers.
    fn drawn() -> Vec<(&'static str, Vec<(String, Vec<f64>)>)> {
        let yard = CrossSection::rect(10.0, 10.0, 14.0, 13.0).difference(&CrossSection::rect(11.0, 11.0, 12.0, 12.0));
        let rows = Courses::new(0.3, 0.5);
        let sheet = Sheet::new(Paper::ArchE);
        let run = |name: &'static str, draw: Draw| {
            let mut cv = Canvas::new();
            draw(&mut cv, &sheet, &mut Random::new(7));
            (name, cv.commands())
        };
        vec![
            run("courses", &|c, s, r| courses(c, s, &yard, r, rows, &ASHLAR, INK)),
            run("courses_y", &|c, s, r| courses(c, s, &yard, r, Courses { along_y: true, ..rows }, &SETTS, INK)),
            run("coping", &|c, s, r| coping(c, s, &yard, r, &LIMESTONE, 0.16, 1.0, 0.5)),
            run("weeds", &|c, s, r| weeds(c, s, &yard, r, 9.0, BRONZE, [0.05, 0.12])),
            run("lime", &|c, s, r| tree(c, s, [5.0, 6.0], 0.9, r, Tree::Lime, true)),
            run("cherry", &|c, s, r| tree(c, s, [5.0, 6.0], 0.9, r, Tree::Cherry, true)),
            run("maple", &|c, s, r| tree(c, s, [5.0, 6.0], 0.9, r, Tree::Maple, true)),
            run("cacao", &|c, s, r| tree(c, s, [5.0, 6.0], 0.9, r, Tree::Cacao, true)),
            run("orchard", &|c, s, r| tree(c, s, [5.0, 6.0], 0.9, r, Tree::Orchard, false)),
            run("pine", &|c, s, r| tree(c, s, [5.0, 6.0], 0.9, r, Tree::Pine, true)),
            run("planted", &|c, s, r| planted(c, s, &[[5.0, 7.0], [8.0, 6.0]], 0.7, Tree::Plane, Some(Pit::Square), r)),
            run("steps_s", &|c, s, _| steps(c, s, [3.0, 4.0, 5.0, 6.0], Down::South, None, &ASHLAR, true)),
            run("steps_n", &|c, s, _| steps(c, s, [3.0, 4.0, 5.0, 6.0], Down::North, Some(5), &GRANITE, false)),
            run("steps_e", &|c, s, _| steps(c, s, [3.0, 4.0, 5.0, 6.0], Down::East, None, &WOOD, true)),
            run("steps_w", &|c, s, _| steps(c, s, [3.0, 4.0, 5.0, 6.0], Down::West, None, &MARKET, true)),
            run("compass", &|c, s, _| inlay(c, s, [9.0, 9.0], 1.5, Inlay::Compass)),
            run("sun", &|c, s, _| inlay(c, s, [9.0, 9.0], 1.5, Inlay::Sun)),
            run("arcane", &|c, s, _| inlay(c, s, [9.0, 9.0], 1.5, Inlay::Arcane)),
            run("garden", &|c, s, _| inlay(c, s, [9.0, 9.0], 1.5, Inlay::Garden)),
            run("stepping", &|c, s, r| stepping(c, s, &[[2.0, 2.0], [4.0, 3.0], [6.0, 2.0]], 0.42, 0.17, &GRANITE, r)),
            run("flame", &|c, s, _| flame(c, s, [4.0, 4.0], 0.3)),
            run("figure", &|c, s, _| figure(c, s, [4.0, 4.0], 0.3, GRANITE[0], 30.0)),
            run("pot", &|c, s, r| pot(c, s, [4.0, 4.0], 0.2, BRONZE, Some((IRON, r)))),
            run("awning", &|c, s, _| awning(c, s, [1.6, 0.8], 90.0, BRONZE, None, None, true)),
            run("goods", &|c, s, r| goods(c, s, [-0.5, -0.1, 0.5, 0.2], r, 90.0, &WOODS, 0.05)),
        ]
    }

    /// How often each part paints, and the colors it sets in their order (as one number). `artkit.py` with the same random numbers
    /// gave the same colors and widths of line for every part, and the same frames of the shapes, but for the exceptions above.
    #[test]
    fn same_colors_as_python() {
        let expected = [
            ("courses", 6, 163143), ("courses_y", 6, 391577), ("coping", 4, 638218), ("weeds", 1, 122756), ("lime", 19, 615565),
            ("cherry", 20, 978347), ("maple", 22, 713522), ("cacao", 29, 170368), ("orchard", 14, 202003), ("pine", 42, 916709),
            ("planted", 40, 66979), ("steps_s", 42, 61831), ("steps_n", 18, 6268), ("steps_e", 42, 609082), ("steps_w", 42, 526413),
            ("compass", 39, 195233), ("sun", 53, 548393), ("arcane", 25, 507669), ("garden", 39, 809652), ("stepping", 88, 696796),
            ("flame", 8, 775455), ("figure", 24, 638322), ("pot", 12, 203317), ("awning", 12, 157452), ("goods", 32, 994498),
        ];
        let sum = |c: &[(String, Vec<f64>)]| {
            let colors = c.iter().filter(|c| c.0 == "rg" || c.0 == "RG").flat_map(|c| &c.1);
            colors.fold(0, |h: u64, v| (31 * h + (v * 255.0).round() as u64) % 1_000_003)
        };
        let got: Vec<_> = drawn().iter().map(|(name, c)| (*name, c.iter().filter(|c| matches!(c.0.as_str(), "f" | "f*" | "S")).count(), sum(c))).collect();
        assert_eq!(got, expected);
    }
}
