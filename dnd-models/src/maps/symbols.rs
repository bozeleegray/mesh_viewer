//! Plants, rocks and things on the battle maps, as in `dnd-maps/src/maplib/symbols.py`. Left out is what no map uses: conifer,
//! stalagmite, crystals, secret door, ladder, portcullis, plank deck, tent, crate, barrel, and the low-ink version of most symbols.
//!
//! Points are on the page; `s` is the length of a square there. Numbers are drawn from `rng` in the same order as in Python, so a
//! ported map keeps its picture.
use super::grid::Point;
use super::palette::*;
use super::pdf::{Canvas, Paint};
use super::random::Random;
use std::f64::consts::TAU;

/// Usual radius of a boulder, a stone, a bush and a mushroom, in squares.
pub const BOULDER_SIZE: f64 = 0.38;
pub const STONE_SIZE: f64 = 0.13;
pub const BUSH_SIZE: f64 = 0.28;
pub const MUSHROOM_SIZE: f64 = 0.18;

fn style(cv: &mut Canvas, fill: Color, line: Color, width: f64) {
    cv.fill_color(fill);
    cv.stroke_color(line);
    cv.line_width(width);
}

fn line(cv: &mut Canvas, a: Point, b: Point) {
    cv.points(&[a, b], false);
    cv.draw(Paint::Stroke);
}

fn rect(cv: &mut Canvas, x: f64, y: f64, w: f64, h: f64) {
    cv.rect(x, y, w, h);
    cv.draw(Paint::FillStroke);
}

fn circle(cv: &mut Canvas, [x, y]: Point, r: f64, paint: Paint) {
    cv.circle(x, y, r);
    cv.draw(paint);
}

/// Path of a wobbly circle through the middles between `n` points whose distance varies by the share `jitter`.
pub fn blob(cv: &mut Canvas, [x, y]: Point, r: f64, rng: &mut Random, n: usize, jitter: f64) {
    let p: Vec<Point> = (0..n)
        .map(|i| {
            let (sin, cos) = (TAU * i as f64 / n as f64).sin_cos();
            let r = r * (1.0 + rng.uniform(-jitter, jitter));
            [x + r * cos, y + r * sin]
        })
        .collect();
    let middle = |i: usize| [0, 1].map(|k| 0.5 * (p[i % n][k] + p[(i + 1) % n][k]));
    let [x, y] = middle(n - 1);
    cv.move_to(x, y);
    for i in 0..n {
        let (a, b) = (middle(i + n - 1), middle(i));
        // a curve with one control point, written with two
        let c = |end: Point| [0, 1].map(|k| end[k] + 2.0 / 3.0 * (p[i][k] - end[k]));
        cv.curve_to(c(a), c(b), b);
    }
    cv.close();
}

// ---------------------------------------------------------------- plants

pub fn tree_canopy(cv: &mut Canvas, [x, y]: Point, s: f64, rng: &mut Random) {
    let r = 0.62 * s;
    style(cv, CANOPY, CANOPY_DARK, 1.2);
    blob(cv, [x, y], r, rng, 13, 0.10);
    cv.draw(Paint::FillStroke);
    cv.fill_color(CANOPY_LIGHT);
    for _ in 0..5 {
        let (sin, cos) = rng.uniform(0.0, TAU).sin_cos();
        let d = rng.uniform(0.15, 0.55) * r;
        let size = rng.uniform(0.18, 0.28) * r;
        blob(cv, [x + d * cos - 0.08 * r, y + d * sin + 0.08 * r], size, rng, 7, 0.15);
        cv.draw(Paint::Fill);
    }
    cv.fill_color(TRUNK);
    circle(cv, [x, y], 0.07 * s, Paint::Fill);
}

/// `r` in squares, as for all below.
pub fn bush(cv: &mut Canvas, [x, y]: Point, s: f64, rng: &mut Random, r: f64) {
    let r = r * s;
    style(cv, UNDERGROWTH, CANOPY_DARK, 0.8);
    for _ in 0..3 {
        let p = [x + rng.uniform(-0.4, 0.4) * r, y + rng.uniform(-0.4, 0.4) * r];
        let size = r * rng.uniform(0.6, 0.9);
        blob(cv, p, size, rng, 8, 0.18);
        cv.draw(Paint::FillStroke);
    }
}

pub fn tuft(cv: &mut Canvas, [x, y]: Point, s: f64) {
    cv.stroke_color(GRASS_DARK);
    cv.line_width(0.7);
    for k in [-1.0, 0.0, 1.0] {
        line(cv, [x + k * 0.03 * s, y], [x + k * 0.07 * s, y + 0.09 * s]);
    }
}

pub fn reeds(cv: &mut Canvas, [x, y]: Point, s: f64, rng: &mut Random) {
    cv.stroke_color(CANOPY_DARK);
    cv.line_width(0.8);
    for _ in 0..5 {
        let dx = rng.uniform(-0.12, 0.12) * s;
        line(cv, [x + dx, y - 0.08 * s], [x + 1.4 * dx, y + 0.14 * s]);
    }
}

pub fn mushroom(cv: &mut Canvas, [x, y]: Point, s: f64, rng: &mut Random, r: f64) {
    let r = r * s;
    style(cv, FUNGUS_GLOW, INK_SOFT, 0.8);
    circle(cv, [x, y], r, Paint::FillStroke);
    cv.fill_color(PAPER);
    for _ in 0..3 {
        let p = [x + rng.uniform(-0.5, 0.5) * r, y + rng.uniform(-0.5, 0.5) * r];
        circle(cv, p, 0.12 * r, Paint::Fill);
    }
}

// ---------------------------------------------------------------- rock

/// Seven corners and a crack; `lowink`: outlines only.
pub fn boulder(cv: &mut Canvas, [x, y]: Point, s: f64, rng: &mut Random, lowink: bool, r: f64) {
    let r = r * s;
    let (fill, edge, crack) = if lowink { (PAPER, LOWINK_LINE, LOWINK_HATCH) } else { (STONE, STONE_DARK, STONE_DARK) };
    style(cv, fill, edge, 1.0);
    let p: Vec<Point> = (0..7)
        .map(|i| {
            let (sin, cos) = (TAU * f64::from(i) / 7.0 + rng.uniform(-0.2, 0.2)).sin_cos();
            let r = r * rng.uniform(0.8, 1.05);
            [x + r * cos, y + r * sin]
        })
        .collect();
    cv.points(&p, true);
    cv.draw(Paint::FillStroke);
    cv.stroke_color(crack);
    cv.line_width(0.6);
    line(cv, [x - 0.3 * r, y + 0.1 * r], [x + 0.2 * r, y + 0.4 * r]);
}

/// Boulder of a tenth of a square.
pub fn rock(cv: &mut Canvas, p: Point, s: f64, rng: &mut Random) {
    let r = rng.uniform(0.08, 0.14);
    boulder(cv, p, s, rng, false, r);
}

/// Strokes down a slope from the line `points`, to the right of its direction (`downhill` 1) or to the left (-1).
pub fn cliff_hatch(cv: &mut Canvas, points: &[Point], s: f64, downhill: f64, lowink: bool) {
    cv.stroke_color(if lowink { LOWINK_LINE } else { BANK_LINE });
    cv.line_width(0.9);
    for w in points.windows(2) {
        let [a, b] = [w[0], w[1]];
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        if l == 0.0 {
            continue;
        }
        let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        let n = ((l / (0.18 * s)) as usize).max(1);
        for i in 0..n {
            let t = l * (i as f64 + 0.5) / n as f64;
            let p = [a[0] + u[0] * t, a[1] + u[1] * t];
            let d = downhill * 0.45 * s * (0.75 + 0.125 * (i * 7 % 3) as f64);
            line(cv, p, [p[0] + u[1] * d, p[1] - u[0] * d]);
        }
    }
}

// ---------------------------------------------------------------- made by hand

/// Door in a wall that runs along X (`level`) or along Y.
pub fn door(cv: &mut Canvas, [x, y]: Point, s: f64, level: bool) {
    let (w, h) = if level { (0.5 * s, 0.14 * s) } else { (0.14 * s, 0.5 * s) };
    style(cv, WOOD, INK, 0.8);
    rect(cv, x - 0.5 * w, y - 0.5 * h, w, h);
}

/// Five treads in a rectangle of `w` x `h` squares.
pub fn stairs(cv: &mut Canvas, [x, y]: Point, s: f64, w: f64, h: f64) {
    let (w, h) = (w * s, h * s);
    style(cv, STONE, INK, 0.8);
    rect(cv, x - 0.5 * w, y - 0.5 * h, w, h);
    for i in 1..5 {
        let y = y - 0.5 * h + f64::from(i) * h / 5.0;
        line(cv, [x - 0.5 * w, y], [x + 0.5 * w, y]);
    }
}

/// Fallen log from a to b, `width` squares thick, its roots at b.
pub fn log(cv: &mut Canvas, a: Point, b: Point, s: f64, rng: &mut Random, width: f64) {
    let (l, w) = ((b[0] - a[0]).hypot(b[1] - a[1]), width * s);
    cv.scope(|cv| {
        cv.translate(a[0], a[1]);
        cv.rotate((b[1] - a[1]).atan2(b[0] - a[0]).to_degrees());
        style(cv, WOOD, WOOD_DARK, 1.0);
        round_rect(cv, [0.0, -0.5 * w], [l, w], w / 2.5);
        cv.draw(Paint::FillStroke);
        cv.line_width(0.6);
        for i in 0..(l / (0.35 * s)) as usize {
            let x = (i as f64 + 0.5) * 0.35 * s + rng.uniform(-3.0, 3.0);
            line(cv, [x, -0.3 * w], [x + 0.2 * s, -0.05 * w]);
            line(cv, [x + 0.1 * s, 0.05 * w], [x + 0.3 * s, 0.3 * w]);
        }
        style(cv, WOOD_DARK, WOOD_DARK, 0.8);
        circle(cv, [l - 0.15 * w, 0.0], 0.55 * w, Paint::FillStroke);
        cv.stroke_color(WOOD);
        circle(cv, [l - 0.15 * w, 0.0], 0.3 * w, Paint::Stroke);
    });
}

/// Path of a rectangle with round corners, from its lower left corner.
fn round_rect(cv: &mut Canvas, [x, y]: Point, [w, h]: Point, r: f64) {
    let q = r * (1.0 - 0.552_284_75); // as in `Canvas::ellipse`
    let (x1, y1) = (x + w, y + h);
    cv.move_to(x + r, y);
    cv.line_to(x1 - r, y);
    cv.curve_to([x1 - q, y], [x1, y + q], [x1, y + r]);
    cv.line_to(x1, y1 - r);
    cv.curve_to([x1, y1 - q], [x1 - q, y1], [x1 - r, y1]);
    cv.line_to(x + r, y1);
    cv.curve_to([x + q, y1], [x, y1 - q], [x, y1 - r]);
    cv.line_to(x, y + r);
    cv.curve_to([x, y + q], [x + q, y], [x + r, y]);
    cv.close();
}

pub fn campfire(cv: &mut Canvas, [x, y]: Point, s: f64, rng: &mut Random) {
    for i in 0..8 {
        let (sin, cos) = (TAU * f64::from(i) / 8.0).sin_cos();
        rock(cv, [x + 0.28 * s * cos, y + 0.28 * s * sin], 0.9 * s, rng);
    }
    style(cv, LAVA, WOOD_DARK, 0.8);
    circle(cv, [x, y], 0.16 * s, Paint::FillStroke);
}

/// Hand cart about one square long, its shafts to +X before it is turned by `angle`.
pub fn cart(cv: &mut Canvas, [x, y]: Point, s: f64, angle: f64) {
    cv.scope(|cv| {
        cv.translate(x, y);
        cv.rotate(angle);
        style(cv, WOOD, WOOD_DARK, 1.0);
        rect(cv, -0.32 * s, -0.22 * s, 0.64 * s, 0.44 * s);
        cv.line_width(0.6);
        for k in [-0.11, 0.0, 0.11] {
            line(cv, [-0.32 * s, k * s], [0.32 * s, k * s]);
        }
        style(cv, WOOD_DARK, INK, 0.9);
        for k in [-0.27, 0.27] {
            rect(cv, -0.12 * s, (k - 0.05) * s, 0.24 * s, 0.1 * s);
        }
        cv.line_width(1.4);
        for k in [-0.12, 0.12] {
            line(cv, [0.32 * s, k * s], [0.48 * s, k * s]);
        }
    });
}

/// Small triangle to the right and below the point, in the corner of a square that is difficult terrain.
pub fn difficult_mark(cv: &mut Canvas, [x, y]: Point, s: f64) {
    let d = 0.13 * s;
    cv.fill_color(INK_SOFT);
    cv.points(&[[x, y], [x + d, y], [x, y - d]], true);
    cv.draw(Paint::Fill);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every symbol gives the commands that the Python one gives: their number, and the sum of all their numbers, each times its
    /// place (1 to 97, over and over). The figures were taken from the Python symbols with a canvas that writes down its calls.
    #[test]
    fn symbols_are_those_of_python() {
        type Draw = fn(&mut Canvas, &mut Random);
        const P: Point = [400.0, 300.0];
        const S: f64 = 72.0;
        let table: [(&str, usize, f64, Draw); 15] = [
            ("tree", 78, 5300516.861, |c, r| tree_canopy(c, P, S, r)),
            ("bush", 36, 2247567.815, |c, r| bush(c, P, S, r, BUSH_SIZE)),
            ("tuft", 11, 44096.052, |c, _| tuft(c, P, S)),
            ("reeds", 17, 102153.470, |c, r| reeds(c, P, S, r)),
            ("mushroom", 32, 1661651.038, |c, r| mushroom(c, P, S, r, MUSHROOM_SIZE)),
            ("boulder", 17, 108989.537, |c, r| boulder(c, P, S, r, false, BOULDER_SIZE)),
            ("low ink", 17, 109061.889, |c, r| boulder(c, P, S, r, true, STONE_SIZE)),
            ("rock", 17, 109111.052, |c, r| rock(c, P, S, r)),
            ("cliff", 23, 190852.053, |c, _| cliff_hatch(c, &[P, [430.0, 310.0], [430.0, 310.0], [460.0, 250.0]], S, -1.0, false)),
            ("door", 5, 6204.658, |c, _| door(c, P, S, false)),
            ("stairs", 17, 115802.939, |c, _| stairs(c, P, S, 0.5, 0.7)),
            ("log", 67, 256662.550, |c, r| log(c, P, [520.0, 350.0], S, r, 0.3)),
            ("campfire", 146, 2792190.906, |c, r| campfire(c, P, S, r)),
            ("cart", 33, 13119.442, |c, _| cart(c, P, S, 12.0)),
            ("mark", 6, 13474.024, |c, _| difficult_mark(c, P, S)),
        ];
        for (name, count, sum, draw) in table {
            let mut cv = Canvas::new();
            draw(&mut cv, &mut Random::for_map("symbols", name));
            let commands = cv.commands();
            let numbers = commands.iter().flat_map(|c| &c.1).enumerate();
            let got: f64 = numbers.map(|(i, x)| x * (i % 97 + 1) as f64).sum();
            assert_eq!(commands.len(), count, "{name}");
            assert!((got - sum).abs() < 1e-5 * sum.abs().max(1e4), "{name}: {got} {sum}");
        }
    }
}
