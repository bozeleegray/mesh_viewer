//! The look of the battle maps, as in `dnd-maps/src/maplib/style.py`: wobbly ink lines, soft shadows and washes, tufted edges,
//! crowns and rock faces. Points are on the grid, in squares.
//!
//! Random numbers are drawn in the same order as in Python. An outline that came out of a union or an offset may start at another
//! corner than in Shapely, though, and then its wobble and its tufts lie elsewhere.
use super::flat::{Inside, Join, Line, Region};
use super::grid::{Point, Sheet, COLS, PITCH, ROWS};
use super::organic;
use super::palette::{Color, BANK, CANOPY, CANOPY_DARK, CANOPY_LIGHT, DIRT_DARK, GRASS_DARK, INK, LOWINK_LINE, PAPER, ROCK_LIGHT, SUN, TRUNK};
use super::pdf::{Canvas, Paint};
use super::random::Random;
use manifold_csg::CrossSection;
use std::f64::consts::{FRAC_1_SQRT_2, PI, TAU};

pub const SHADOW: Color = [0.10, 0.12, 0.10];
pub const WARM: Color = [1.0, 0.93, 0.62];
/// The light comes from the north-west.
pub const LIGHT_DIR: Point = [-FRAC_1_SQRT_2, -FRAC_1_SQRT_2];

/// Opacity of one of `steps` layers that together have the opacity `alpha`.
fn layer(alpha: f64, steps: u32) -> f64 {
    1.0 - (1.0 - alpha).powf(1.0 / f64::from(steps))
}

/// Line through the points, `width` in points of the page.
pub fn ink_line(cv: &mut Canvas, sheet: &Sheet, points: &[Point], width: f64, color: Color, alpha: f64) {
    if points.len() < 2 {
        return;
    }
    cv.scope(|cv| {
        cv.stroke_color(color);
        cv.line_width(width);
        cv.round_caps(true);
        cv.round_joins(true);
        if alpha < 1.0 {
            cv.stroke_alpha(alpha);
        }
        sheet.path(cv, points, false);
        cv.draw(Paint::Stroke);
    });
}

/// Soft pool of light or color about a point, `radius` squares wide; `squash`: its height against its width.
pub fn glow(cv: &mut Canvas, sheet: &Sheet, center: Point, radius: f64, color: Color, alpha: f64, steps: u32, squash: f64) {
    let [x, y] = sheet.p(center);
    cv.scope(|cv| {
        cv.fill_color(color);
        cv.fill_alpha(layer(alpha, steps));
        for i in 1..=steps {
            let r = radius * PITCH * f64::from(i) / f64::from(steps);
            cv.ellipse(x, y, r, r * squash);
            cv.draw(Paint::Fill);
        }
    });
}

/// `n` slanting bands of sunlight over the whole map, at `angle` degrees.
pub fn light_shafts(cv: &mut Canvas, sheet: &Sheet, rng: &mut Random, n: u32, alpha: f64, angle: f64) {
    const LONG: f64 = 60.0;
    const STEPS: u32 = 5;
    let (sin, cos) = angle.to_radians().sin_cos();
    let u = [cos, -sin];
    for _ in 0..n {
        let c = [rng.uniform(4.0, f64::from(COLS) - 4.0), rng.uniform(3.0, f64::from(ROWS) - 3.0)];
        let w = rng.uniform(1.5, 3.5);
        cv.scope(|cv| {
            cv.fill_color(SUN);
            cv.fill_alpha(layer(alpha, STEPS));
            for i in 1..=STEPS {
                let w = w * f64::from(i) / f64::from(STEPS);
                let corner = |a: f64, b: f64| [c[0] + u[0] * LONG * a - u[1] * w * b, c[1] + u[1] * LONG * a + u[0] * w * b];
                sheet.path(cv, &[corner(-1.0, 1.0), corner(1.0, 1.0), corner(1.0, -1.0), corner(-1.0, -1.0)], true);
                cv.draw(Paint::Fill);
            }
        });
    }
}

// ---------------------------------------------------------------- areas and their outlines

pub(super) fn path(cv: &mut Canvas, sheet: &Sheet, area: &CrossSection) {
    area.to_polygons().iter().for_each(|ring| sheet.path(cv, ring, true));
}

pub fn fill(cv: &mut Canvas, sheet: &Sheet, area: &CrossSection, color: Color, alpha: f64) {
    if area.is_empty() {
        return;
    }
    cv.scope(|cv| {
        cv.fill_color(color);
        if alpha < 1.0 {
            cv.fill_alpha(alpha);
        }
        path(cv, sheet, area);
        cv.draw(Paint::FillEvenOdd);
    });
}

/// A line as if drawn by hand.
pub fn wobble(pts: &[Point], rng: &mut Random, amp: f64, closed: bool) -> Vec<Point> {
    organic::displace(&organic::densify(pts, 0.35, closed), rng, amp, 1.2, closed)
}

/// Ink round an area and its holes, which wobbles by `amp`.
#[allow(clippy::too_many_arguments)]
pub fn ink_outline(cv: &mut Canvas, sheet: &Sheet, area: &CrossSection, rng: &mut Random, width: f64, color: Color, alpha: f64, amp: f64) {
    for part in area.parts() {
        for ring in std::iter::once(&part.outer).chain(&part.holes) {
            let mut w = wobble(&ring.0[..ring.0.len() - 1], rng, amp, true);
            w.extend(w.first().copied());
            ink_line(cv, sheet, &w, width, color, alpha);
        }
    }
}

// ---------------------------------------------------------------- light and shade

/// Soft shadow of an area.
#[derive(Clone, Copy, Debug)]
pub struct Shadow {
    /// Where it falls.
    pub by: Point,
    /// Width of its soft edge.
    pub spread: f64,
    pub alpha: f64,
    pub steps: u32,
    pub color: Color,
}

impl Default for Shadow {
    fn default() -> Self {
        Shadow { by: [0.22, 0.28], spread: 0.35, alpha: 0.38, steps: 6, color: SHADOW }
    }
}

pub fn soft_shadow(cv: &mut Canvas, sheet: &Sheet, area: &CrossSection, shadow: Shadow) {
    if area.is_empty() {
        return;
    }
    let Shadow { by, spread, alpha, steps, color } = shadow;
    let area = area.translate(by[0], by[1]);
    cv.scope(|cv| {
        cv.fill_color(color);
        cv.fill_alpha(layer(alpha, steps));
        for i in 0..steps {
            let r = spread * ((f64::from(i) + 0.5) / f64::from(steps) - 0.35);
            let g = area.grow(r, Join::Round(6));
            if !g.is_empty() {
                path(cv, sheet, &g);
                cv.draw(Paint::FillEvenOdd);
            }
        }
    });
}

/// Color that has gathered along the inside of the edge, as watercolor does.
pub fn edge_wash(cv: &mut Canvas, sheet: &Sheet, area: &CrossSection, color: Color, width: f64, alpha: f64, steps: u32) {
    if area.is_empty() {
        return;
    }
    cv.scope(|cv| {
        path(cv, sheet, area);
        cv.clip(true);
        cv.stroke_color(color);
        cv.stroke_alpha(layer(alpha, steps));
        cv.round_joins(true);
        for i in 1..=steps {
            cv.line_width(2.0 * width * PITCH * f64::from(i) / f64::from(steps));
            path(cv, sheet, area);
            cv.draw(Paint::Stroke);
        }
    });
}

/// Darkens the map toward its edges, from `depth` squares inside them.
pub fn vignette(cv: &mut Canvas, sheet: &Sheet, depth: f64, alpha: f64, steps: u32, color: Color) {
    let (w, h) = (f64::from(COLS), f64::from(ROWS));
    let frame = |d: f64| CrossSection::rect(d, d, w - d, h - d);
    cv.scope(|cv| {
        cv.fill_color(color);
        cv.fill_alpha(layer(alpha, steps));
        for i in 1..=steps {
            let d = depth * f64::from(i) / f64::from(steps);
            let light = frame(d).grow(d * 0.8, Join::Round(8)).intersection(&frame(0.15 * d));
            path(cv, sheet, &frame(-1.0).difference(&light));
            cv.draw(Paint::FillEvenOdd);
        }
    });
}

// ---------------------------------------------------------------- grass and dirt

/// The area with a tufted edge: small discs along its outline.
pub fn scallop(area: &CrossSection, rng: &mut Random, size: f64) -> CrossSection {
    let mut all = vec![area.clone()];
    for part in area.parts() {
        let (long, mut k) = (part.outer.length(), 0.0);
        while k < long {
            all.push(CrossSection::disc(part.outer.at(k), size * rng.uniform(0.7, 1.15), 4));
            k += size * rng.uniform(1.2, 1.8);
        }
    }
    CrossSection::batch_union(&all)
}

/// Lines in ink that are all alike.
#[derive(Clone, Copy, Debug)]
pub struct Strokes {
    pub color: Color,
    /// Points of the page.
    pub width: f64,
    pub alpha: f64,
}

impl Strokes {
    pub const GRASS: Strokes = Strokes { color: GRASS_DARK, width: 0.8, alpha: 0.85 };
    pub const DIRT: Strokes = Strokes { color: DIRT_DARK, width: 0.8, alpha: 0.55 };

    fn draw(self, cv: &mut Canvas, draw: impl FnOnce(&mut Canvas)) {
        cv.scope(|cv| {
            cv.stroke_color(self.color);
            cv.line_width(self.width);
            cv.round_caps(true);
            if self.alpha < 1.0 {
                cv.stroke_alpha(self.alpha);
            }
            draw(cv);
        });
    }
}

fn stroke(cv: &mut Canvas, sheet: &Sheet, a: Point, d: Point) {
    sheet.path(cv, &[a, [a[0] + d[0], a[1] + d[1]]], false);
    cv.draw(Paint::Stroke);
}

/// Blades of grass in fans of two or three across the outline, about `every` squares; they point away from the area or into it.
pub fn grass_blades(cv: &mut Canvas, sheet: &Sheet, area: &CrossSection, rng: &mut Random, outward: bool, every: f64, look: Strokes) {
    let inside = Inside::new(area);
    look.draw(cv, |cv| {
        for ring in area.parts().iter().map(|p| &p.outer) {
            let (long, mut k) = (ring.length(), rng.uniform(0.0, every));
            while k < long {
                let (p, q) = (ring.at(k), ring.at(long.min(k + 0.05)));
                let t = unit([q[0] - p[0], q[1] - p[1]]);
                let mut n = [t[1], -t[0]];
                if inside.has([p[0] + n[0] * 0.05, p[1] + n[1] * 0.05]) == outward {
                    n = [-n[0], -n[1]];
                }
                for _ in 0..rng.randint(2, 3) {
                    let (sin, cos) = rng.uniform(-0.6, 0.6).sin_cos();
                    let l = rng.uniform(0.07, 0.16);
                    let foot = [p[0] + t[0] * rng.uniform(-0.05, 0.05), p[1] + t[1] * rng.uniform(-0.05, 0.05)];
                    stroke(cv, sheet, foot, [(n[0] * cos - n[1] * sin) * l, (n[0] * sin + n[1] * cos) * l]);
                }
                k += every * rng.uniform(0.6, 1.4);
            }
        }
    });
}

/// Short dashes, nearly level, that make the area look like dirt: at most `density` to a square.
pub fn dashes(cv: &mut Canvas, sheet: &Sheet, area: &CrossSection, rng: &mut Random, density: f64, length: f64, look: Strokes) {
    if area.is_empty() {
        return;
    }
    let (b, inside) = (area.bounds(), Inside::new(area));
    look.draw(cv, |cv| {
        for _ in 0..(area.area() * density) as usize {
            let p = [0, 1].map(|j| rng.uniform(b.min()[j], b.max()[j]));
            if inside.has(p) {
                let l = length * rng.uniform(0.6, 1.4);
                let (sin, cos) = rng.uniform(-0.25, 0.25).sin_cos();
                stroke(cv, sheet, p, [l * cos, l * sin]);
            }
        }
    });
}

/// The direction of d; a d without length stays as it is.
fn unit(d: Point) -> Point {
    let l = d[0].hypot(d[1]);
    if l > 0.0 { [d[0] / l, d[1] / l] } else { d }
}

// ---------------------------------------------------------------- trees

/// Outline like a cauliflower, about 1.05 r wide: the area, the direction of its first lobe, and how many there are:
/// `lobes`, or six to nine.
pub fn lobed([x, y]: Point, r: f64, rng: &mut Random, lobes: Option<u32>) -> (CrossSection, f64, u32) {
    let n = lobes.unwrap_or_else(|| rng.randint(6, 9) as u32);
    let mut all = vec![CrossSection::disc([x, y], r * 0.62, 8)];
    let a0 = rng.uniform(0.0, TAU);
    for k in 0..n {
        let (sin, cos) = (a0 + TAU * f64::from(k) / f64::from(n) + rng.uniform(-0.2, 0.2)).sin_cos();
        let d = r * rng.uniform(0.5, 0.62);
        all.push(CrossSection::disc([x + d * cos, y + d * sin], r * rng.uniform(0.36, 0.46), 6));
    }
    (CrossSection::batch_union(&all), a0, n)
}

/// Colors of a crown.
#[derive(Clone, Copy, Debug)]
pub struct Leaves {
    pub base: Color,
    pub dark: Color,
    pub light: Color,
}

impl Default for Leaves {
    fn default() -> Self {
        Leaves { base: CANOPY, dark: CANOPY_DARK, light: CANOPY_LIGHT }
    }
}

fn trunk_dot(cv: &mut Canvas, sheet: &Sheet, c: Point, r: f64, lowink: bool) {
    let [x, y] = sheet.p(c);
    cv.fill_color(if lowink { LOWINK_LINE } else { TRUNK });
    cv.circle(x, y, r * PITCH);
    cv.draw(Paint::Fill);
}

/// The side of an area that is turned away from the light.
fn shaded(area: &CrossSection, by: f64) -> CrossSection {
    area.difference(&area.translate(-by, -by))
}

/// Broad-leaved tree or bush from above. Returns its outline.
#[allow(clippy::too_many_arguments)]
pub fn crown(cv: &mut Canvas, sheet: &Sheet, c: Point, r: f64, rng: &mut Random, leaves: Leaves, lowink: bool, trunk: bool) -> CrossSection {
    let (g, a0, n) = lobed(c, r, rng, None);
    if lowink {
        fill(cv, sheet, &g, PAPER, 1.0);
        ink_outline(cv, sheet, &g, rng, 0.9, LOWINK_LINE, 1.0, 0.02);
    } else {
        fill(cv, sheet, &g, leaves.base, 1.0);
        fill(cv, sheet, &shaded(&g, 0.28 * r), leaves.dark, 0.75);
        let lit = g.grow(-0.3 * r, Join::Round(16)).translate(-0.16 * r, -0.16 * r);
        fill(cv, sheet, &g.intersection(&lit), leaves.light, 0.55);
        // curls that follow the lobes
        for k in 0..n {
            let a = a0 + TAU * f64::from(k) / f64::from(n);
            let m = [c[0] + 0.42 * r * a.cos(), c[1] + 0.42 * r * a.sin()];
            let curl = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0].map(|i| {
                let (sin, cos) = (a + PI * 0.4 + i * 0.35).sin_cos();
                [m[0] + 0.22 * r * cos, m[1] + 0.22 * r * sin]
            });
            ink_line(cv, sheet, &curl, 0.6, leaves.dark, 0.8);
        }
        ink_outline(cv, sheet, &g, rng, 1.25, INK, 0.9, 0.012);
    }
    if trunk {
        trunk_dot(cv, sheet, c, 0.055, lowink);
    }
    g
}

/// Conifer from above: three stars on top of each other. Returns the outline of the widest.
pub fn pine(cv: &mut Canvas, sheet: &Sheet, c: Point, r: f64, rng: &mut Random, lowink: bool) -> CrossSection {
    const POINTS: u32 = 14;
    let star = |rng: &mut Random, size: f64| {
        let turn = rng.uniform(0.0, 1.0);
        let corner = |i: u32| {
            let (sin, cos) = (TAU * (f64::from(i) / 2.0 + turn) / f64::from(POINTS)).sin_cos();
            let d = size * if i % 2 == 0 { 1.0 } else { 0.68 } * rng.uniform(0.94, 1.05);
            [c[0] + d * cos, c[1] + d * sin]
        };
        CrossSection::polygon(&(0..2 * POINTS).map(corner).collect::<Vec<_>>())
    };
    let foot = star(rng, r);
    if lowink {
        fill(cv, sheet, &foot, PAPER, 1.0);
        ink_outline(cv, sheet, &foot, rng, 0.8, LOWINK_LINE, 1.0, 0.0);
        // not drawn, but the numbers that follow depend on them
        star(rng, r);
        star(rng, r);
    } else {
        fill(cv, sheet, &foot, CANOPY_DARK, 1.0);
        fill(cv, sheet, &shaded(&foot, 0.25 * r), SHADOW, 0.25);
        ink_outline(cv, sheet, &foot, rng, 1.1, INK, 0.9, 0.0);
        fill(cv, sheet, &star(rng, 0.72 * r), CANOPY, 1.0);
        fill(cv, sheet, &star(rng, 0.42 * r), CANOPY_LIGHT, 1.0);
        for i in 0..10 {
            let (sin, cos) = (TAU * f64::from(i) / 10.0 + rng.uniform(-0.1, 0.1)).sin_cos();
            ink_line(cv, sheet, &[c, [c[0] + 0.8 * r * cos, c[1] + 0.8 * r * sin]], 0.5, CANOPY_DARK, 0.7);
        }
    }
    trunk_dot(cv, sheet, c, 0.05, lowink);
    foot
}

// ---------------------------------------------------------------- rock

/// Cliff or steep bank from above: slabs about `step` squares wide between its upper edge (the outline of `inner`) and its foot
/// (the outline of `outer`), dark where they face away from the light. `base`: `BANK` unless the map has its own.
#[allow(clippy::too_many_arguments)]
pub fn rock_face(cv: &mut Canvas, sheet: &Sheet, outer: &CrossSection, inner: &CrossSection, rng: &mut Random, base: Option<Color>, lowink: bool, step: f64) {
    let base = base.unwrap_or(BANK);
    let feet: Vec<Line> = outer.parts().into_iter().map(|p| p.outer).collect();
    if feet.is_empty() {
        return;
    }
    let mix = |a: Point, b: Point, t: f64| [0, 1].map(|j| a[j] + (b[j] - a[j]) * t);
    let plus = |a: Point, b: Point, t: f64| [0, 1].map(|j| a[j] + b[j] * t);
    for ring in inner.parts().iter().map(|p| &p.outer) {
        let (long, mut places) = (ring.length(), vec![0.0]);
        while places[places.len() - 1] < long {
            places.push(long.min(places[places.len() - 1] + step * rng.uniform(0.55, 1.6)));
        }
        let mut edge = |t: f64| {
            let p = ring.at(t);
            let near = feet.iter().map(|f| f.nearest(p)).min_by(|a, b| gap(*a, p).total_cmp(&gap(*b, p))).expect("there is a foot");
            // the foot of a slab lies a little to the side, so that the slabs look broken
            let j = rng.uniform(-0.18, 0.18);
            (p, [near[0] - (near[1] - p[1]) * j, near[1] + (near[0] - p[0]) * j])
        };
        let edges: Vec<(Point, Point)> = places.iter().map(|&t| edge(t)).collect();
        for w in edges.windows(2) {
            let [(p0, q0), (p1, q1)] = [w[0], w[1]];
            let (f0, f1) = (rng.uniform(0.3, 0.65), rng.uniform(0.3, 0.65));
            let (m0, m1) = (mix(p0, q0, f0), mix(p1, q1, f1));
            let down = [0, 1].map(|j| (q0[j] + q1[j] - p0[j] - p1[j]) / 2.0);
            let d = unit(down);
            // 1: faces away from the light
            let face = -(d[0] * LIGHT_DIR[0] + d[1] * LIGHT_DIR[1]);
            if lowink {
                ink_line(cv, sheet, &[p0, m0, q0], 0.6, LOWINK_LINE, 1.0);
                continue;
            }
            let (top, low) = (CrossSection::polygon(&[p0, p1, m1, m0]), CrossSection::polygon(&[m0, m1, q1, q0]));
            let tone = rng.uniform(-0.06, 0.06);
            fill(cv, sheet, &top, ROCK_LIGHT, 0.5);
            fill(cv, sheet, &top, SHADOW, (0.18 * face + tone).max(0.0));
            if !low.is_empty() {
                fill(cv, sheet, &low, base, 1.0);
                fill(cv, sheet, &low, SHADOW, (0.18 + 0.35 * face + tone).max(0.0));
                for _ in 0..rng.randint(1, 3) {
                    let a = mix(m0, m1, rng.uniform(0.2, 0.8));
                    ink_line(cv, sheet, &[a, plus(a, down, rng.uniform(0.3, 0.75))], 0.45, INK, 0.45);
                }
            }
            ink_line(cv, sheet, &wobble(&[p0, m0, q0], rng, 0.025, false), 0.85, INK, 0.8);
            ink_line(cv, sheet, &wobble(&[m0, m1], rng, 0.02, false), 0.6, INK, 0.55);
            if rng.unit() < 0.3 {
                // a crack across the upper facet
                let c = [0, 1].map(|j| ((p0[j] + p1[j]) / 2.0 + m0[j] + m1[j]) / 3.0);
                let across = [d[1], -d[0]];
                ink_line(cv, sheet, &wobble(&[plus(c, across, -0.12), plus(c, across, 0.1)], rng, 0.03, false), 0.5, INK, 0.6);
            }
        }
    }
    let (color, widths) = if lowink { (LOWINK_LINE, [0.9, 0.7]) } else { (INK, [1.6, 1.0]) };
    ink_outline(cv, sheet, inner, rng, widths[0], color, 1.0, 0.02);
    ink_outline(cv, sheet, outer, rng, widths[1], color, 0.8, 0.02);
}

fn gap(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maps::grid::Paper;

    #[test]
    fn layers_add_up() {
        let a = layer(0.3, 7);
        assert!((1.0 - (1.0 - a).powi(7) - 0.3).abs() < 1e-12);
    }

    /// A line of two points, seven pools, two bands of five layers; one point gives no line.
    #[test]
    fn drawn_shapes() {
        let (sheet, mut cv) = (Sheet::new(Paper::ArchE), Canvas::new());
        ink_line(&mut cv, &sheet, &[[0.0, 0.0]], 1.0, SHADOW, 1.0);
        ink_line(&mut cv, &sheet, &[[0.0, 0.0], [46.0, 34.0]], 1.0, SHADOW, 0.5);
        glow(&mut cv, &sheet, [23.0, 17.0], 2.0, WARM, 0.3, 7, 0.5);
        light_shafts(&mut cv, &sheet, &mut Random::new(1), 2, 0.16, -35.0);
        let c = cv.commands();
        let count = |name: &str| c.iter().filter(|c| c.0 == name).count();
        assert_eq!((count("S"), count("f"), count("h"), count("q"), count("Q")), (1, 17, 17, 4, 4));
        let lines: Vec<_> = c.iter().filter(|c| c.0 == "m" || c.0 == "l").map(|c| c.1.clone()).collect();
        assert_eq!(lines[..2], [vec![72.0, 2520.0], vec![3384.0, 72.0]]);
        // the widest pool reaches two squares to the right of the middle
        assert_eq!(lines[8], [1728.0 + 144.0, 1296.0]);
    }

    /// The areas that `style.py` gives with the same random numbers.
    #[test]
    fn same_outlines_as_python() {
        let (crown, a0, n) = lobed([0.0, 0.0], 2.0, &mut Random::new(5), None);
        assert!((crown.area() - 10.882822578516523).abs() < 0.02 && (a0 - 4.660785111979997).abs() < 1e-12 && n == 8, "{} {a0} {n}", crown.area());
        let square = CrossSection::rect(0.0, 0.0, 4.0, 4.0);
        let tufted = scallop(&square, &mut Random::new(7), 0.16);
        assert!(tufted.area() > 16.5 && tufted.area() < 16.0 + 16.0 * 0.184, "{}", tufted.area());
    }

    /// Blades point away from the area or into it; dashes start inside it.
    #[test]
    fn strokes_keep_to_their_side() {
        let (sheet, square) = (Sheet::new(Paper::ArchE), CrossSection::rect(10.0, 10.0, 14.0, 14.0));
        let ends = |draw: &dyn Fn(&mut Canvas)| {
            let mut cv = Canvas::new();
            draw(&mut cv);
            let c = cv.commands();
            let at = |name: &str| c.iter().filter(|c| c.0 == name).map(|c| [(c.1[0] - 72.0) / PITCH, (2520.0 - c.1[1]) / PITCH]).collect::<Vec<Point>>();
            (at("m"), at("l"))
        };
        let inside = Inside::new(&square);
        for outward in [true, false] {
            let (_, tips) = ends(&|cv| grass_blades(cv, &sheet, &square, &mut Random::new(5), outward, 0.22, Strokes::GRASS));
            // round a corner, a blade may cross the other side
            let right = tips.iter().filter(|p| inside.has(**p) != outward).count();
            assert!(tips.len() > 100 && right * 50 > tips.len() * 49, "{right} of {}", tips.len());
        }
        let (starts, _) = ends(&|cv| dashes(cv, &sheet, &square, &mut Random::new(4), 1.2, 0.14, Strokes::DIRT));
        assert!(starts.len() == 19 && starts.iter().all(|p| inside.has(*p)), "{starts:?}");
    }

    /// Nothing is drawn for an empty area; every other drawing leaves the state of the page as it was.
    #[test]
    fn empty_areas_and_scopes() {
        let (sheet, none) = (Sheet::new(Paper::ArchE), CrossSection::empty());
        let mut cv = Canvas::new();
        let rng = &mut Random::new(1);
        fill(&mut cv, &sheet, &none, SHADOW, 1.0);
        soft_shadow(&mut cv, &sheet, &none, Shadow::default());
        edge_wash(&mut cv, &sheet, &none, SHADOW, 0.45, 0.35, 5);
        rock_face(&mut cv, &sheet, &none, &none, rng, None, false, 0.42);
        assert!(cv.commands().is_empty());
        let mut cv = Canvas::new();
        let square = CrossSection::rect(10.0, 10.0, 14.0, 14.0);
        for lowink in [false, true] {
            crown(&mut cv, &sheet, [5.0, 5.0], 1.5, rng, Leaves::default(), lowink, true);
            pine(&mut cv, &sheet, [5.0, 9.0], 1.5, rng, lowink);
            rock_face(&mut cv, &sheet, &square, &square.grow(-1.0, Join::Miter), rng, None, lowink, 0.42);
        }
        vignette(&mut cv, &sheet, 4.0, 0.45, 10, SHADOW);
        let c = cv.commands();
        let count = |name: &str| c.iter().filter(|c| c.0 == name).count();
        assert!(count("q") > 100 && count("q") == count("Q"));
    }
}
