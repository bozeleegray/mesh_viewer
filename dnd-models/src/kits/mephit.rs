//! Parts of the mephits: clawed hands and feet, bony limbs, bat wings.
use crate::geom::{basis, v, M3, UP, V3};
use crate::kits::limbs::limb;
use crate::kits::membrane::Sheet;
use crate::kits::undead::{spline, taper};
use crate::sdf::{add, Ellipsoid, Op, Sphere, Tube};
use crate::Cfg;

/// Hand or foot of three clawed digits, `fat` times as thick as the thinnest that print: the palm at c, digits along `fwd`, bent toward `palm` by `bend` at each joint.
#[allow(clippy::too_many_arguments)]
pub fn claw(o: &mut Vec<Op>, c: V3, fwd: V3, palm: V3, s: f64, bend: f64, spread: f64, thumb: f64, fat: f64, cfg: &Cfg) {
    let m = basis(fwd, palm);
    let [x, n, f] = m.0;
    o.push(add(Ellipsoid(c, v(0.8, 0.5, 0.92) * s, m), 0.2));
    let r = fat * cfg.pick(0.35, 0.52);
    let mut digit = |a: V3, d: V3, ln: f64, bend: f64| {
        let to = |k: f64| d * (k * bend).cos() + n * (k * bend).sin();
        let b = a + to(0.0) * (0.95 * ln);
        let e = b + to(1.0) * (0.8 * ln);
        let t = e + to(2.1) * (0.9 * ln);
        o.push(add(Tube::new(&[a, b, e], &[r * 1.1, r, r * 0.92], true), 0.1));
        o.push(add(Sphere(b - n * 0.06, r * 1.2), 0.08));
        o.push(add(Sphere(e - n * 0.04, r * 1.1), 0.05));
        o.push(add(Tube::new(&[e, e.lerp(t, 0.5) - n * 0.1, t], &[r * 0.98, r * cfg.pick(0.82, 0.97), fat * cfg.pick(0.24, 0.5)], true), 0.02));
    };
    for i in [-1.0, 0.0, 1.0] {
        digit(c + x * (0.54 * i * s) + f * (0.45 * s), (f + x * (spread * i)).unit(), s * if i == 0.0 { 1.08 } else { 0.95 }, bend);
    }
    if thumb != 0.0 {
        digit(c + x * (0.55 * thumb * s) - f * (0.2 * s), (x * thumb + f * 0.5 + n * 0.5).unit(), 0.75 * s, bend.max(0.3));
    }
}

/// Arm or leg of two bones with a swelling muscle on each and a bony joint.
pub fn bones(o: &mut Vec<Op>, a: V3, b: V3, c: V3, r: [f64; 4], cfg: &Cfg) {
    let bend = ((b - a).unit() + (b - c).unit()).unit(); // the way the joint points
    let r = r.map(|r| r.max(cfg.pick(0.42, 0.52)));
    o.push(add(limb(&[a, a.lerp(b, 0.4) - bend * 0.12, b], &[r[0], r[1], r[2] * 0.88], 6), 0.3));
    o.push(add(limb(&[b, b.lerp(c, 0.35) - bend * 0.1, c], &[r[2] * 0.88, r[2] * 1.12, r[3]], 6), 0.12));
    o.push(add(Ellipsoid(b + bend * 0.2, v(0.75, 0.75, 0.85) * r[2], M3::ID), 0.12));
    let s = (c - b).cross(bend).unit();
    for q in [-1.0, 1.0] {
        o.push(add(taper(&[a.lerp(b, 0.3) + s * (q * r[1] * 0.55), b + s * (q * r[2] * 0.62), b.lerp(c, 0.4) + s * (q * r[2] * 0.75)], 0.3, 0.2), 0.16));
    }
}

/// Wing: root, elbow, wrist, the tips of three fingers, and where the skin meets the back.
pub fn wing(o: &mut Vec<Op>, root: V3, el: V3, wr: V3, tips: [V3; 3], low: V3, cfg: &Cfg) {
    let t = cfg.pick(0.31, 0.5);
    o.push(add(limb(&[root, root.lerp(el, 0.5) + UP * 0.35, el], &[0.85, 0.72, 0.55], 5), 0.25));
    o.push(add(limb(&[el, el.lerp(wr, 0.5) + v(0.0, 0.25, 0.0), wr], &[0.55, 0.55, 0.45f64.max(t)], 5), 0.12));
    o.push(add(Sphere(el, 0.66), 0.12));
    o.push(add(Sphere(wr, 0.6), 0.12));
    let up = (wr - el).unit();
    o.push(add(Tube::new(&[wr, wr + up * 0.8 - v(0.0, 0.35, 0.0), wr + up * 1.3 - v(0.0, 1.1, 0.0)], &[0.5, 0.42, cfg.pick(0.26, 0.5)], true), 0.08));
    let back = v(0.0, 1.0, 0.0);
    let finger = |tp: V3| spline(&[wr, wr.lerp(tp, 0.5) + back * 0.75 + UP * 0.45, tp], 7);
    let mut ribs: Vec<Vec<V3>> = tips.iter().map(|&t| finger(t)).collect();
    for f in &ribs {
        o.push(add(taper(f, 0.45f64.max(t), cfg.pick(0.32, 0.5)), 0.08));
        for i in [5, 10] {
            o.push(add(Sphere(f[i], cfg.pick(0.44, 0.56)), 0.12));
        }
    }
    ribs.push(spline(&[wr, el, root.lerp(low, 0.5) + back * 0.3, low], 5));
    for (i, w) in ribs.windows(2).enumerate() {
        let sag = back * 0.7;
        if i == 2 {
            // the skin between the last finger and the body hangs from the arm
            let (a, b) = (spline(&[el, el.lerp(w[0][14], 0.5), w[0][14]], 7), spline(&[root, root.lerp(low, 0.5) + back * 0.2, low], 7));
            o.push(add(Sheet::new(&a, &b, 0.3, sag, t), 0.06));
            o.push(add(Sheet::new(&w[0], &spline(&[el, el.lerp(w[0][14], 0.5), w[0][14]], 7), 0.0, sag * 0.2, t), 0.06));
        } else {
            o.push(add(Sheet::new(&w[0], &w[1], 0.26, sag, t), 0.06));
        }
    }
}
