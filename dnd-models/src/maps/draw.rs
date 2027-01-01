//! Small drawing parts that the modules of the battle maps share: from `infernal.py`, `natural.py` and `wild.py` in `dnd-maps/src`.
//! Points and sizes are in squares, widths of lines in points of the page; the light comes from the north-west.
use super::flat::{voronoi, Inside, Join, Region};
use super::grid::{Point, Sheet};
use super::palette::{hex, Color, INK};
use super::pdf::{Canvas, Paint};
use super::random::Random;
use super::style::{self, fill, glow, soft_shadow, Shadow, SHADOW};
use manifold_csg::CrossSection;
use std::f64::consts::TAU;

pub const WHITE: Color = [1.0; 3];
const FIRE_BOWL: Color = hex(0x6a6a72);
const FIRE: [Color; 3] = [hex(0xe4622a), hex(0xf9b23c), hex(0xffe58a)];

/// Lines along the outline of an area and of its holes.
pub fn stroke(cv: &mut Canvas, sheet: &Sheet, area: &CrossSection, color: Color, width: f64, alpha: f64) {
    if area.is_empty() {
        return;
    }
    cv.scope(|cv| {
        cv.stroke_color(color);
        cv.line_width(width);
        cv.round_joins(true);
        if alpha < 1.0 {
            cv.stroke_alpha(alpha);
        }
        style::path(cv, sheet, area);
        cv.draw(Paint::Stroke);
    });
}

/// What `draw` draws, inside the area only.
pub fn clipped(cv: &mut Canvas, sheet: &Sheet, area: &CrossSection, draw: impl FnOnce(&mut Canvas)) {
    cv.scope(|cv| {
        style::path(cv, sheet, area);
        cv.clip(true);
        draw(cv);
    });
}

/// Flat shape with an ink line round it.
pub fn flat(cv: &mut Canvas, sheet: &Sheet, area: &CrossSection, color: Color, width: f64) {
    fill(cv, sheet, area, color, 1.0);
    stroke(cv, sheet, area, INK, width, 1.0);
}

/// Raised block: it casts a shadow `high` long to the south-east, and its edges are lit and shaded `bevel` wide.
pub fn solid(cv: &mut Canvas, sheet: &Sheet, area: &CrossSection, color: Color, width: f64, high: f64, bevel: f64) {
    soft_shadow(cv, sheet, area, Shadow { by: [high, 1.2 * high], spread: 0.12, alpha: 0.45, steps: 4, color: SHADOW });
    fill(cv, sheet, area, color, 1.0);
    for (by, color, alpha) in [(bevel, WHITE, 0.3), (-bevel, SHADOW, 0.35)] {
        fill(cv, sheet, &area.difference(&area.translate(by, by)), color, alpha);
    }
    stroke(cv, sheet, area, INK, width, 1.0);
}

/// Fire of radius r, in a bowl or open.
pub fn fire(cv: &mut Canvas, sheet: &Sheet, c: Point, r: f64, bowl: bool) {
    let disc = |k: f64| CrossSection::disc(c, k * r, 16);
    glow(cv, sheet, c, 3.2 * r, FIRE[1], 0.3, 5, 1.0);
    if bowl {
        solid(cv, sheet, &disc(1.0), FIRE_BOWL, 0.8, 0.05, 0.02);
    }
    for (k, color) in [0.75, 0.5, 0.24].into_iter().zip(FIRE) {
        fill(cv, sheet, &disc(k), color, 1.0);
    }
}

/// Irregular cells about `step` across that fill an area, `gap` apart. They do not come in the order of Shapely.
pub fn cells(area: &CrossSection, step: f64, rng: &mut Random, gap: f64) -> Vec<CrossSection> {
    if area.is_empty() {
        return Vec::new();
    }
    let ([x0, y0], [x1, y1]) = (area.bounds().min(), area.bounds().max());
    let mut seeds = Vec::new();
    let (mut y, mut odd) = (y0 - step, false);
    while y < y1 + step {
        let mut x = x0 - step + if odd { step / 2.0 } else { 0.0 };
        while x < x1 + step {
            seeds.push([x + rng.uniform(-0.28, 0.28) * step, y + rng.uniform(-0.28, 0.28) * step]);
            x += step;
        }
        y += 0.87 * step;
        odd = !odd;
    }
    let all = voronoi(&seeds, [x0 - 2.0 * step, y0 - 2.0 * step, x1 + 2.0 * step, y1 + 2.0 * step]);
    let parts = all.iter().flat_map(|c| c.intersection(area).grow(-gap / 2.0, Join::Miter).decompose());
    parts.filter(|p| p.area() > 0.004).collect()
}

/// Random points inside an area: those of `n` tries in its frame that hit it.
pub fn points_in(area: &CrossSection, n: f64, rng: &mut Random) -> Vec<Point> {
    if area.is_empty() {
        return Vec::new();
    }
    let (min, max, inside) = (area.bounds().min(), area.bounds().max(), Inside::new(area));
    let tries = (0..n as usize).map(|_| [rng.uniform(min[0], max[0]), rng.uniform(min[1], max[1])]);
    tries.filter(|&p| inside.has(p)).collect()
}

/// Stone with seven uneven corners, its radii rx and ry, turned by `ang` radians.
pub fn stone([cx, cy]: Point, [rx, ry]: [f64; 2], rng: &mut Random, ang: f64) -> CrossSection {
    let (sa, ca) = ang.sin_cos();
    let pts: Vec<Point> = (0..7)
        .map(|i| {
            let a = TAU * f64::from(i) / 7.0 + rng.uniform(-0.25, 0.25);
            let r = 1.0 + rng.uniform(-0.18, 0.18);
            let (u, v) = (rx * r * a.cos(), ry * r * a.sin());
            [cx + u * ca - v * sa, cy + u * sa + v * ca]
        })
        .collect();
    CrossSection::polygon(&pts)
}

/// Stretched about the middle of its frame.
pub fn resized(area: &CrossSection, by: [f64; 2]) -> CrossSection {
    if area.is_empty() {
        return CrossSection::empty();
    }
    let (a, b) = (area.bounds().min(), area.bounds().max());
    area.stretch(by, [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])])
}
