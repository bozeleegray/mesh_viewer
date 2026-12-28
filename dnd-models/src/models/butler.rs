//! Butler (#1732), Medium NPC, 25 mm base: nose in the air and eyes shut, he carries a covered tray past the boots that
//! stick out from under the rug. One arm is behind his back, as it should be. It holds the candlestick.
//! The body under the rug lies on its back across the front of the base, bent round to his left.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Prim, Sphere};
use crate::{union, Built, Cfg, Result};
use std::sync::Arc;

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
const FLOOR: f64 = 0.35;
/// Corner of the rug, and the directions of its long edge (away from the boots) and of its fringed short edge.
const CORNER: (f64, f64) = (-4.7, -2.3);
const ALONG: (f64, f64) = (0.966, 0.259);
/// Where the coat is cut off in front.
const WAIST: f64 = 11.7;

// ---------------------------------------------------------------- floor, rug and boots
/// Rug coordinates: from the fringed edge inward, from the long edge toward the front.
fn on_rug(x: f64, y: f64) -> (f64, f64) {
    let (a, b) = (x - CORNER.0, y - CORNER.1);
    (a * ALONG.0 + b * ALONG.1, a * ALONG.1 - b * ALONG.0)
}

fn off_rug(s: f64, t: f64) -> V3 {
    v(CORNER.0 + s * ALONG.0 + t * ALONG.1, CORNER.1 + s * ALONG.1 - t * ALONG.0, 0.0)
}

/// Height of the body under the rug, from rounded ridges between points (s, t, height, half width).
fn body_under(s: f64, t: f64) -> f64 {
    let ridge = |a: [f64; 4], b: [f64; 4]| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let u = (((s - a[0]) * dx + (t - a[1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        let d = (s - a[0] - u * dx).hypot(t - a[1] - u * dy) / (a[3] + (b[3] - a[3]) * u);
        let q = (1.0 - d * d).max(0.0);
        (a[2] + (b[2] - a[2]) * u) * q.powf(1.35)
    };
    let mut h = 0.0;
    for r in [
        ridge([-0.6, 3.3, 1.75, 1.75], [7.4, 4.0, 2.3, 2.2]), // legs
        ridge([-0.6, 6.0, 1.75, 1.75], [7.4, 5.4, 2.3, 2.2]),
        ridge([7.4, 4.8, 2.7, 3.4], [12.4, 2.6, 3.1, 3.4]), // trunk
    ] {
        h = smax(h, r, 0.5);
    }
    h
}

fn floor(cfg: &Cfg) -> Op {
    let fdm = cfg.fdm;
    let (vein, wave) = (Noise2::new(1.7, 1732), Noise2::new(3.4, 1733));
    ground(base_dims(DIAM).2, 4.5, move |x, y| {
        // marble squares laid on the diagonal, every second one veined and a little lower
        const W: f64 = 3.3;
        let (a, b) = ((x + y) * 0.7071 / W, (x - y) * 0.7071 / W);
        let joint = [a, b].map(|q| (q - q.round()).abs() * W).into_iter().fold(9.0, f64::min);
        let dark = (a.floor() + b.floor()).rem_euclid(2.0) > 0.5;
        let mut z = FLOOR - 0.24 * (1.0 - joint / 0.24).clamp(0.0, 1.0);
        if dark {
            z -= if fdm { 0.14 } else { 0.07 + 0.11 * (1.0 - vein.at(x, y).abs() / 0.1).clamp(0.0, 1.0) };
        }
        let (s, t) = on_rug(x, y);
        let inside = s.min(t);
        if inside < -0.4 {
            return z;
        }
        // rug: border, a guard stripe, a row of diamonds and a lattice in the field, creased round the body
        let h = body_under(s, t);
        let stripe = |c: f64, w: f64| (1.0 - (inside - c).abs() / w).clamp(0.0, 0.5) * 2.0;
        let mut pile = 0.17 * stripe(0.35, 0.5) + 0.15 * stripe(2.55, 0.4);
        let tri = |q: f64, p: f64| ((q / p).rem_euclid(1.0) - 0.5).abs() * 2.0;
        if inside > 0.8 && inside < 2.2 {
            let d = tri(if s < t { t } else { s }, 1.7) + (inside - 1.5).abs() / 0.75;
            pile += 0.17 * ((1.0 - d) * 4.0).clamp(0.0, 1.0);
        } else if inside > 3.0 && !fdm {
            let d = (tri(s, 2.4) + tri(t, 2.4) - 1.0).abs();
            pile += 0.13 * (1.0 - d / 0.22).clamp(0.0, 1.0);
        }
        let crease = 0.16 * (2.1 * s - 0.9 * t + 2.0 * wave.at(x, y)).sin() * (h / 0.8).min(1.0) * (1.0 - h / 3.4).max(0.0);
        let rug = FLOOR + 0.5 + h + pile + crease;
        z + (rug - z) * ((inside + 0.4) / 0.4).clamp(0.0, 1.0)
    })
}

/// Boots toes up at the edge of the rug, the fringe between them, and the candle that fell out of its stick.
fn evidence(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let out = v(-ALONG.0, -ALONG.1, 0.0);
    for (t, lean, turn, holed) in [(3.1, 13.0, -5.0, true), (6.25, -27.0, 7.0, false)] {
        // frame: y toward the sole, z toward the toes
        let l = Local(off_rug(-1.2, t) + UP * (3.2 + FLOOR), basis(UP, out) * rot(0.0, 0.0, turn) * rot(0.0, lean, 0.0), 1.0);
        o.push(add(l.cone([0.0, -3.2, 1.15], [0.0, -0.2, 1.0], 1.1, 0.95), 0.1)); // leg of the boot
        o.push(add(union![0.4; l.ell([0.0, 0.0, 0.95], [0.95, 0.95, 1.0]), l.cone([0.0, 0.1, 1.5], [0.0, 0.2, 3.35], 0.92, 0.88)], 0.2));
        o.push(add(l.cuboid([0.0, 0.85, 2.1], [0.98, cfg.pick(0.26, 0.4), 2.12], 0.22), 0.04));
        o.push(add(l.cuboid([0.0, 1.2, 0.75], [0.86, 0.28, 0.72], 0.12), 0.03));
        if !cfg.fdm {
            for x in linspace(-0.55, 0.55, 3) {
                o.push(sub(l.sphere([x, 1.5, 0.5 + 0.35 * (1.0 - x.abs())], 0.1), 0.02)); // nails of the heel
            }
            for z in [1.55, 2.0, 2.45] {
                o.push(add(l.tube(&[[-0.5, -0.72, z], [0.0, -0.92, z + 0.1], [0.5, -0.72, z]], &[0.16]), 0.03)); // laces
            }
        }
        if holed {
            o.push(sub(l.ell([0.1, 1.15, 2.95], [0.42, 0.28, 0.5]), 0.06));
        }
    }
    // fringe
    let (n, r) = (if cfg.fdm { 8 } else { 15 }, cfg.pick(0.24, 0.42));
    for (i, t) in linspace(0.3, 8.6, n).enumerate() {
        let (a, w) = (off_rug(0.15, t), 0.35 * (2.7 * i as f64).sin());
        let b = off_rug(-1.0 - 0.15 * (1.9 * i as f64).cos(), t + w);
        if b.len() < 10.2 {
            o.push(add(curve(&[a + UP * (3.5 + FLOOR), a.lerp(b, 0.5) + UP * (3.36 + FLOOR), b + UP * (3.26 + FLOOR)], &[r]), 0.06));
        }
    }
    // candle, snapped, still hanging together by the wick
    let c = |x: f64, y: f64| at(x, y, FLOOR + 0.42);
    let r = cfg.pick(0.56, 0.62);
    let (a, b, d) = (c(-8.7, -0.2), c(-8.35, 2.0), c(-7.1, 4.0));
    o.push(add(Disc(a, b, r, 0.1), 0.05));
    o.push(add(Disc(b + v(0.2, 0.15, 0.0), d, r, 0.1), 0.05));
    o.push(add(Cone(d, d + v(0.45, 0.7, 0.05), r * 0.7, cfg.pick(0.22, 0.42)), 0.05));
    o.push(add(Ellipsoid(d + v(-0.3, -0.2, -0.35), v(0.95, 0.8, 0.35), M3::ID), 0.1)); // spilled wax
    o
}

// ---------------------------------------------------------------- the butler
/// Half the opening of the coat above the waist, then the front edge of its tails, in degrees from the front.
fn opening(z: f64) -> f64 {
    interp(z, &[(WAIST, 33.0), (14.0, 35.0), (16.5, 33.0), (18.2, 26.0), (19.4, 24.0)])
}

fn tails(z: f64) -> f64 {
    interp(z, &[(4.4, 142.0), (8.0, 122.0), (10.6, 100.0), (WAIST, 84.0)])
}

fn stand() -> Local {
    Local(at(-1.9, 3.1, FLOOR), rot(0.0, 0.0, 6.0), 1.0)
}

/// Trunk: chest out, shoulders back.
fn trunk() -> Local {
    let b = stand();
    let m = b.1 * rot(-4.0, 0.0, 0.0);
    Local(b.p(0.0, 0.0, 10.8) - m * v(0.0, 0.0, 10.8), m, 1.0)
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let mut o = Vec::new();
    // trousers: a stride, knife creases, over polished shoes
    o.push(add(t.ell([0.0, 0.1, 10.9], [1.95, 1.6, 1.5]), 0.0));
    for (s, y) in [(-1.0, -1.9), (1.0, 1.5)] {
        let hip = t.p(s * 0.95, 0.05, 10.8);
        let f = b.dir(s * 0.16, -1.0, 0.0);
        let (k, a) = two_bone(hip, b.p(s * 1.15, y, 1.2), 5.0, 4.9, f);
        o.push(add(union![0.4; Cone(hip, k, 1.35, 1.02), Cone(k, mix(k, a, 0.75), 1.02, 0.92), Cone(mix(k, a, 0.7), a - UP * 0.1, 0.92, 1.05)], 0.3));
        let front = |p: V3, r: f64| p + f * r;
        o.push(add(curve(&[front(mix(hip, k, 0.3), 1.12), front(k, 0.93), front(a, 0.95)], &[cfg.pick(0.2, 0.32)]), 0.15));
        o.extend(shoe(a, f, 0.95).into_iter().take(1));
        // sole, cut to the shoe
        let (heel, ball) = (a + f * 0.05 - UP * 1.2, a + f * 1.85 - UP * 1.2);
        let up = UP * 0.42;
        o.push(add(union![0.5; Disc(heel, heel + up, 0.88, 0.08), Disc(ball, ball + up, 0.94, 0.08)], 0.05));
        if !cfg.fdm {
            // stripes
            for deg in [55.0, 95.0, 135.0, 225.0, 265.0, 305.0f64] {
                let d = f * deg.to_radians().cos() + f.cross(UP) * deg.to_radians().sin();
                o.push(sub(curve(&[mix(hip, k, 0.35) + d * 1.28, k + d * 1.06, mix(k, a, 0.7) + d * 0.97, a + d * 1.07], &[0.08]), 0.04));
            }
            for h in [0.25, 0.6] {
                let q = a + f * (1.05 + 0.75 * h) + UP * (0.42 - 0.5 * h);
                let w = f.cross(UP) * 0.42;
                o.push(add(curve(&[q - w - UP * 0.15, q + UP * 0.08, q + w - UP * 0.15], &[0.14]), 0.03)); // laces
            }
        }
    }
    // shirt front and waistcoat with its V, seen in the opening of the coat
    let rows = vec![[10.7, 1.95, 1.62, 0.0, 0.05], [12.3, 1.8, 1.5, 0.0, 0.0], [14.6, 2.15, 1.8, 0.0, -0.2], [16.8, 2.4, 1.65, 0.0, 0.0], [18.2, 1.85, 1.3, 0.0, 0.15], [19.3, 0.95, 0.95, 0.0, 0.1]];
    let plain = |_: f64, _: f64| 0.0;
    let shirt = Gown { rows: rows.clone(), folds: plain, frame: t };
    let vest = Arc::new(Gown { rows: rows.iter().map(|r| [r[0], r[1] + 0.25, r[2] + 0.25, r[3], r[4]]).collect(), folds: plain, frame: t });
    let (lo, hi) = vest.bbox();
    let u = vest.clone();
    let cut = Func(move |p: V3| {
        let q = t.1.inv(p - t.0);
        let neck = (q[2] - 14.6) * 0.38 - q[0].abs();
        let hem = 10.95 + 0.28 * (q[0].abs() - 0.45).abs() - q[2];
        smax(u.at(p), (if q[1] < 0.6 { neck * 0.9 } else { -1.0 }).max(hem * 0.9), 0.06)
    }, lo, hi);
    o.push(add(shirt, 0.15));
    o.push(add(cut, 0.0));
    for s in SIDES {
        // shawl edge of the waistcoat
        let p: Vec<V3> = linspace(14.6, 18.2, 6).map(|z| vest.on(s * ((z - 14.6) * 0.38 / 1.9 + 0.08).min(1.0).asin().to_degrees(), z, 0.02).0).collect();
        o.push(add(curve(&p, &[cfg.pick(0.24, 0.34)]), 0.05));
    }
    for z in [11.7, 12.6, 13.5, 14.35] {
        o.push(add(Sphere(vest.on(0.0, z, 0.1).0, cfg.pick(0.27, 0.36)), 0.03));
    }
    if !cfg.fdm {
        for z in [15.7, 16.6] {
            o.push(add(Sphere(vest.on(0.0, z, -0.2).0, 0.2), 0.03)); // shirt studs
        }
    }
    // watch chain, from the middle button to the pocket
    o.push(add(curve(&vest.line(&[(0.0, 12.6), (14.0, 11.95), (32.0, 12.4)], 0.08), &[cfg.pick(0.19, 0.32)]), 0.04));

    // tailcoat
    let th = cfg.pick(1.05, 9.0); // FDM: solid down to the legs, no gaps between them and the cloth
    let folds = |a: f64, z: f64| ((WAIST - z) / 7.0).clamp(0.0, 1.0) * 0.26 * (6.0 * a).cos();
    let coat = Arc::new(Gown {
        rows: vec![[4.0, 3.05, 3.1, 0.0, 0.95], [8.0, 2.9, 2.8, 0.0, 0.5], [10.8, 2.55, 2.2, 0.0, 0.15], [12.3, 2.25, 1.95, 0.0, 0.0], [14.6, 2.6, 2.2, 0.0, -0.15], [16.8, 2.8, 2.05, 0.0, 0.05], [18.2, 2.2, 1.65, 0.0, 0.2], [19.2, 1.35, 1.35, 0.0, 0.15]],
        folds,
        frame: t,
    });
    let (lo, hi) = coat.bbox();
    let (lap, slit) = (cfg.pick(0.24, 0.32), cfg.pick(9.0, 0.6)); // relief of the lapels, depth of the vent
    let u = coat.clone();
    let cloth = Func(move |p: V3| {
        let q = t.1.inv(p - t.0);
        let (x, y, z) = (q[0], q[1] - 0.1, q[2]);
        let (a, r) = (x.atan2(-y).abs().to_degrees(), x.hypot(y));
        let arc = r.min(3.0) * 0.0175 * 0.85;
        let keep = ((opening(z) - a) * arc).max(WAIST - z).min((tails(z) - a) * arc);
        // lapels: turned back along the opening, notched below the collar
        let turned = interp(z, &[(12.0, 0.0), (15.3, 23.0), (16.5, 25.0), (16.75, 9.0), (17.05, 9.0), (17.3, 25.0), (18.8, 22.0)]);
        let d = u.at(p) - lap * ((opening(z) + turned - a) * arc / 0.12).clamp(0.0, 1.0) * if y < 0.3 { 1.0 } else { 0.0 };
        // a shell below the waist, split up the back
        let hollow = (d + th).max(z - 8.8);
        let vent = if y > 0.0 { (x.abs() - 0.16 - 0.05 * (10.0 - z)).max(z - 10.0).max(-(d + slit)) * 0.9 } else { 1.0 };
        smax(smax(d.max(-hollow), keep, 0.12), -vent, 0.12).max(4.6 - z)
    }, lo, hi);
    o.push(add(cloth, 0.0));
    for s in SIDES {
        let edge: Vec<(f64, f64)> = linspace(5.0, WAIST - 0.1, 8).map(|z| (s * (tails(z) + 3.0), z)).collect();
        o.push(add(curve(&coat.line(&edge, -0.12), &[cfg.pick(0.3, 0.48)]), 0.08));
        let hem = [(s * (tails(WAIST) + 1.0), WAIST + 0.1), (s * 60.0, WAIST + 0.2), (s * 37.0, WAIST + 0.25)];
        o.push(add(curve(&coat.line(&hem, -0.1), &[cfg.pick(0.28, 0.42)]), 0.06));
        let collar = [(44.0, 18.35), (75.0, 18.7), (130.0, 18.95), (180.0, 19.0)].map(|(a, z)| (s * a, z));
        o.push(add(curve(&coat.line(&collar, 0.0), &[0.34, 0.44, 0.46, 0.46]), 0.08));
        for z in [12.6, 13.7] {
            o.push(add(Sphere(coat.on(s * 58.0, z, 0.08).0, cfg.pick(0.28, 0.38)), 0.03));
        }
        o.push(add(Sphere(coat.on(s * 157.0, 11.2, 0.12).0, cfg.pick(0.32, 0.4)), 0.04)); // buttons over the tails
    }
    // stand-up collar with its wings, and the bow tie
    o.push(add(union![0.1; Disc(t.p(0.0, 0.1, 18.7), t.p(0.0, 0.1, 19.95), 1.2, 0.12)], 0.05));
    let k = t.p(0.0, -1.2, 19.05);
    let l = Local(k, t.1, 1.0);
    let thick = cfg.pick(0.3, 0.42);
    let bow = move |p: V3| {
        let q = l.1.inv(p - l.0);
        let x = q[0].abs();
        let fold = 0.09 * (1.0 - (q[2] / 0.12).abs()).max(0.0) * (1.0 - x / 0.9).max(0.0);
        smax(smax((q[2].abs() - 0.24 - 0.4 * x) * 0.9, (q[1] + 0.15 - 0.1 * x).abs() - thick + fold, 0.15), x - 1.3, 0.15)
    };
    o.push(add(Func(bow, k - V3::splat(1.6), k + V3::splat(1.6)), 0.03));
    for s in SIDES {
        o.push(add(l.cone([s * 0.3, 0.05, 0.75], [s * 0.75, 0.1, 0.5], cfg.pick(0.24, 0.34), cfg.pick(0.24, 0.34)), 0.05));
    }
    o.push(add(l.ell([0.0, -0.3, 0.0], [0.3, 0.32, 0.4]), 0.03));
    o.extend(keys(cfg, &vest.on(-30.0, 11.5, 0.15).0));
    o
}

/// Household keys on a ring, hanging from the waistband over his right thigh.
fn keys(cfg: &Cfg, from: &V3) -> Vec<Op> {
    let b = stand();
    let l = Local(*from, b.1 * rot(-8.0, 0.0, -14.0), 1.0);
    let r = cfg.pick(0.3, 0.5);
    let near = cfg.pick(0.3, -0.05); // FDM: half sunk into the cloth
    let mut o = vec![
        add(l.sphere([0.0, 0.0, 0.1], cfg.pick(0.34, 0.45)), 0.06),
        add(hoop(l.p(0.0, -near, -0.85), l.dir(0.0, 1.0, 0.0), 0.85 * l.2, r), 0.05),
    ];
    for (x, swing, n) in [(-0.5, -13.0, 3.5), (0.45, 9.0, 3.0)].into_iter().take(if cfg.fdm { 1 } else { 2 }) {
        let k = Local(l.p(x, -near - 0.1, -1.55), l.1 * rot(0.0, swing, 0.0), 1.0);
        o.push(add(hoop(k.p(0.0, 0.0, -0.35), k.dir(0.0, 1.0, 0.0), 0.45, r), 0.04));
        o.push(add(k.cone([0.0, 0.0, -0.7], [0.0, 0.05, -n], r, r), 0.05));
        o.push(add(k.cone([0.0, 0.05, -n + 0.75], [0.0, 0.5, -n + 0.75], r, r), 0.05)); // rests on the trousers
        o.push(add(k.cuboid([-0.42, 0.05, -n + 0.3], [0.4, r, 0.38], 0.08), 0.03));
        if !cfg.fdm {
            o.push(sub(k.cuboid([-0.6, 0.05, -n + 0.3], [0.3, 0.5, 0.08], 0.02), 0.02));
        }
    }
    o
}

/// Coat sleeve, shirt cuff and the hem of the glove.
fn sleeve(cfg: &Cfg, o: &mut Vec<Op>, sh: V3, e: V3, w: V3) {
    let d = (w - e).unit();
    o.push(add(union![0.4; Sphere(sh, 1.2), Cone(sh, e, 1.12, 0.95), Cone(e, mix(e, w, 0.72), 0.95, 0.82)], 0.3));
    o.push(add(Disc(mix(e, w, 0.55), mix(e, w, 0.76), 0.95, 0.12), 0.05));
    o.push(add(Disc(mix(e, w, 0.7), mix(e, w, 0.88), 0.8, 0.1), 0.03));
    o.push(add(Cone(mix(e, w, 0.8), w, 0.62, 0.56), 0.05));
    o.push(add(hoop(mix(e, w, 0.96), d, 0.6, cfg.pick(0.26, 0.38)), 0.05));
    // creases inside the elbow
    let inner = ((sh - e).unit() + (w - e).unit()).unit();
    for (p, ax) in [(mix(e, sh, 0.3), (sh - e).unit()), (mix(e, w, 0.28), d)] {
        let m = basis(ax, inner);
        let arc: Vec<V3> = linspace(-75.0, 75.0, 7).map(|a: f64| {
            let (n, c) = a.to_radians().sin_cos();
            p + (m.0[1] * c + m.0[0] * n) * 1.02 - ax * (0.25 * n.abs())
        }).collect();
        o.push(sub(curve(&arc, &[0.06, 0.17, 0.06]), 0.12));
    }
}

/// Left hand: the tray on its fingertips. The centre of the underside of the tray.
fn tray_centre() -> V3 {
    trunk().p(6.6, -2.6, 18.6)
}

fn serving_arm(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = Vec::new();
    let c = tray_centre();
    let palm = c - UP * 1.45;
    let sh = t.p(2.45, 0.15, 17.35);
    let (e, w) = two_bone(sh, palm + t.dir(-0.55, 0.65, -0.55) * 0.9, 4.4, 4.3, t.dir(0.25, 0.5, -1.0));
    sleeve(cfg, &mut o, sh, e, w);
    let fwd = v((palm - w)[0], (palm - w)[1], 0.0).unit();
    let side = fwd.cross(UP);
    o.push(add(union![0.3; Cone(w, palm, 0.56, 0.6), Ellipsoid(palm, v(0.85, 0.9, 0.5), M3([side, fwd, UP]))], 0.15));
    let r = cfg.pick(0.32, 0.52);
    let fingers: &[f64] = if cfg.fdm { &[-115.0, -35.0, 35.0] } else { &[-125.0, -48.0, -16.0, 16.0, 48.0] };
    for a in fingers {
        let d = fwd * a.to_radians().cos() + side * a.to_radians().sin();
        let (p, q) = (palm + d * 0.6, palm + d * 1.35 + UP * 0.45);
        o.push(add(Cone(p, q, r * 1.15, r * 1.05), 0.08));
        o.push(add(Sphere(q, r * 1.1), 0.05));
        o.push(add(Cone(q, c + d * 1.35 + UP * 0.1, r, r * 0.95), 0.05));
    }
    o.extend(tray(cfg, c));

    // napkin over the forearm, folded, with a stitched hem
    let (m, f) = (mix(e, w, 0.36), w - e);
    let fh = v(f[0], f[1], 0.0);
    let rise = f[2] / fh.len();
    let (fh, n) = (fh.unit(), fh.unit().cross(UP));
    let fine = !cfg.fdm;
    let cloth = move |p: V3| {
        let q = p - m;
        let (s, x) = (q.dot(fh), q.dot(n));
        let z = q[2] - (s * rise).clamp(-1.5, 1.5);
        let wide = 1.22 + 0.1 * (3.4 * s + 0.6).sin() * (-z / 3.0).clamp(0.0, 1.0);
        let d = if z > 0.0 { x.hypot(z) - wide } else { x.abs() - wide + 0.16 * z.max(-2.5) * -0.6 };
        let hem = -4.3 + if x > 0.0 { 0.0 } else { 0.9 };
        let low = q[2] - (s * rise).clamp(-1.5, 1.5) * 0.45; // the hem hangs more level than the arm
        let split = if fine && low < -2.9 { 0.12 - x.abs() } else { -1.0 };
        let line = if fine { 0.15 * (1.0 - (low - hem - 0.8).abs() / 0.26).max(0.0) } else { 0.0 };
        smax(smax(d + line, s.abs() - 1.45, 0.2), hem - low, 0.15).max(split) * 0.75
    };
    o.push(add(Func(cloth, m - v(2.6, 2.6, 6.2), m + v(2.6, 2.6, 3.2)), 0.05));
    o
}

/// Round tray with a gallery rim and two handles; the dome on it, fluted at the foot, with a turned knob.
fn tray(cfg: &Cfg, c: V3) -> Vec<Op> {
    let l = Local(c, trunk().1 * rot(4.0, 0.0, 0.0), 1.0);
    let r = 3.65;
    let mut o = vec![
        add(Disc(l.p(0.0, 0.0, 0.0), l.p(0.0, 0.0, cfg.pick(0.6, 0.9)), r, 0.15), 0.03),
        add(hoop(l.p(0.0, 0.0, 0.55), UP, r, cfg.pick(0.36, 0.48)), 0.05),
    ];
    for s in SIDES {
        // handle: a flat loop at each side
        let loop_: Vec<[f64; 3]> = linspace(-1.0, 1.0, 7).map(|u| [s * (r - 0.1 + (1.0 - u * u).sqrt()), 1.25 * u, 0.5]).collect();
        o.push(add(l.tube(&loop_, &[cfg.pick(0.36, 0.52)]), 0.06));
    }
    let z0 = cfg.pick(0.55, 0.85);
    let m = l;
    let dome = move |p: V3| {
        let q = m.1.inv(p - m.0) - v(0.0, 0.0, z0);
        let k = v(q[0] / 2.75, q[1] / 2.75, q[2] / 2.6);
        smax((k.len() - 1.0) * 2.6, -q[2] - 0.2, 0.05)
    };
    o.push(add(Func(dome, c - v(3.2, 3.2, 0.5), c + v(3.2, 3.2, 4.0)), 0.03));
    o.push(add(hoop(l.p(0.0, 0.0, z0 + 0.2), UP, 2.75, cfg.pick(0.28, 0.4)), 0.04));
    if !cfg.fdm {
        for a in round(28, 0.0) {
            let (s, k) = a.sin_cos();
            o.push(add(l.tube(&[[2.76 * s, 2.76 * k, z0 + 0.35], [2.66 * s, 2.66 * k, z0 + 0.85]], &[0.2]), 0.03));
        }
        o.push(add(hoop(l.p(0.0, 0.0, z0 + 1.12), UP, 2.52, 0.13), 0.03));
    }
    o.push(add(Disc(l.p(0.0, 0.0, z0 + 2.45), l.p(0.0, 0.0, z0 + 2.8), 0.8, 0.12), 0.05));
    o.push(add(l.cone([0.0, 0.0, z0 + 2.7], [0.0, 0.0, z0 + 3.2], cfg.pick(0.32, 0.46), cfg.pick(0.32, 0.46)), 0.06));
    o.push(add(l.ell([0.0, 0.0, z0 + 3.5], [0.62, 0.62, 0.48]), 0.05));
    o
}

/// Right hand behind his back, closed round a heavy candlestick held by the wrong end.
fn guilty_arm(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = Vec::new();
    let c = t.p(0.35, 3.25, 12.6);
    let ax = t.dir(0.5, 0.0, 0.87);
    let out = t.dir(-0.55, 0.8, 0.3);
    let out = (out - ax * out.dot(ax)).unit();
    let rh = cfg.pick(0.42, 0.52);
    let sh = t.p(-2.45, 0.15, 17.35);
    let (e, w) = two_bone(sh, c + out * (rh + 0.7) + t.dir(-1.0, 0.1, 0.1) * 0.8, 4.4, 4.1, t.dir(-1.0, 0.55, -0.4));
    sleeve(cfg, &mut o, sh, e, w);
    o.push(add(Cone(w, c + out * (rh + 0.35), 0.56, 0.58), 0.15));
    o.extend(grip(cfg, c, ax, out, rh, 0.98, 1.0));
    let p = |h: f64| c + ax * h;
    o.push(add(Cone(p(-2.0), p(4.6), rh, rh), 0.04));
    // socket and drip pan below the fist
    o.push(add(Disc(p(-1.85), p(-1.4), 1.05, 0.15), 0.05));
    o.push(add(Disc(p(-2.9), p(-1.8), 0.85, 0.15), 0.05));
    if !cfg.fdm {
        o.push(sub(Disc(p(-3.2), p(-2.6), 0.3, 0.05), 0.03));
    }
    // knops, then the stepped foot
    for (h, r) in [(1.6, 0.72), (3.6, 0.8)] {
        o.push(add(Ellipsoid(p(h), v(r, r, 0.42), basis(ax, out)), 0.06));
    }
    o.push(add(Cone(p(4.2), p(4.85), 0.5, 0.95), 0.08));
    o.push(add(Disc(p(4.7), p(5.25), 1.35, 0.15), 0.05));
    o.push(add(Disc(p(5.1), p(cfg.pick(5.75, 6.1)), 1.75, 0.15), 0.04));
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let l = Local(t.p(0.05, -0.1, 22.15), stand().1 * rot(-17.0, -4.0, 20.0), 1.0);
    let mut o = vec![add(Cone(t.p(0.0, 0.2, 18.8), l.p(0.0, 0.4, -1.1), 0.98, 0.95), 0.2)];
    o.extend(face(cfg, &l));
    o.extend(hair(cfg, &l));
    o
}

/// Long, spare face with the eyes closed, brows up and the corners of the mouth down. Units as in `folk::face`.
fn face(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.1, 0.35], [1.8, 2.05, 2.1]), 0.1),
        add(l.ell([0.0, -0.7, -0.9], [1.35, 1.35, 1.55]), 0.5),
        add(l.ell([0.0, -1.5, -2.1], [0.66, 0.6, 0.5]), 0.35), // chin
        add(l.ell([0.0, -1.72, 0.75], [1.15, 0.3, 0.3]), 0.3),
    ];
    for s in SIDES {
        o.push(add(l.ell([s * 0.95, -1.38, -0.65], [0.5, 0.45, 0.4]), 0.45)); // cheekbone
        o.push(sub(l.ell([s * 1.3, -1.6, -1.45], [0.26, 0.45, 0.5]), 0.35));
        o.push(sub(l.ell([s * 0.74, -2.2, 0.1], [0.52, 0.34, 0.4]), 0.25));
        o.push(add(l.ell([s * 0.74, -1.66, 0.08], [0.5, 0.34, 0.34]), 0.06)); // closed lid
        if !cfg.fdm {
            o.push(sub(l.tube(&[[s * 0.32, -1.92, 0.02], [s * 0.74, -2.07, -0.16], [s * 1.2, -1.76, 0.0]], &[0.12]), 0.04));
            o.push(sub(l.tube(&[[s * 0.36, -2.4, -0.7], [s * 0.72, -2.02, -1.15], [s * 0.78, -1.9, -1.55]], &[0.05, 0.1, 0.05]), 0.06));
        }
        // eyebrow, lifted as far as it goes
        o.push(add(l.tube(&[[s * 0.3, -2.0, 0.72], [s * 0.8, -1.9, 1.12], [s * 1.38, -1.5, 0.82]], &[cfg.pick(0.22, 0.4), cfg.pick(0.22, 0.4), cfg.pick(0.17, 0.38)]), 0.05));
        // ear
        o.push(add(l.ell_r([s * 1.98, 0.25, -0.2], [cfg.pick(0.36, 0.55), 0.6, 0.85], rot(-12.0, 0.0, s * 28.0)), 0.1));
        if !cfg.fdm {
            o.push(sub(l.ell([s * 2.24, 0.02, -0.12], [0.15, 0.28, 0.48]), 0.06));
        }
        o.push(add(l.sphere([s * 0.32, -2.32, -0.7], cfg.pick(0.24, 0.32)), 0.12)); // nostril
    }
    // aquiline nose
    o.push(add(l.tube(&[[0.0, -1.9, 0.45], [0.0, -2.5, 0.05], [0.0, -2.72, -0.6]], &[cfg.pick(0.23, 0.32), cfg.pick(0.3, 0.42), cfg.pick(0.31, 0.44)]), 0.12));
    // thin lips, drawn down
    o.push(add(l.ell([0.0, -1.78, -1.4], [0.7, 0.42, 0.45]), 0.25));
    for (z, w, r) in [(-1.27, 0.55, 0.19), (-1.72, 0.42, 0.2)] {
        o.push(add(l.tube(&[[-w, -1.98, z - 0.16], [0.0, -2.2, z], [w, -1.98, z - 0.16]], &[cfg.pick(r + 0.03, 0.3)]), cfg.pick(0.06, 0.12)));
    }
    o.push(sub(l.tube(&[[-0.72, -1.96, -1.78], [-0.35, -2.3, -1.5], [0.35, -2.3, -1.5], [0.72, -1.96, -1.78]], &[0.12]), 0.05));
    o
}

/// Oiled hair combed flat from a parting, and side whiskers.
fn hair(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = Vec::new();
    let (c, r) = (v(0.0, 0.1, 0.35), v(1.8, 2.05, 2.1));
    let skin = |p: V3, up: f64| {
        let q = p - c;
        (c + q / q.zip(r, |a, b| a / b).len() * up).0
    };
    let (n, w) = if cfg.fdm { (8, 0.42) } else { (12, 0.28) };
    for s in SIDES {
        for i in 0..n {
            let u = i as f64 / (n - 1) as f64;
            // from the parting to over the ear and round to the nape
            let a = v(0.4 + s * 0.2, -1.2 + 2.6 * u, 2.2 - 0.9 * u * u);
            let (x, y) = (66.0 + 108.0 * u).to_radians().sin_cos();
            let b = v(s * 1.8 * x, 0.1 - 2.05 * y, interp(u, &[(0.0, 0.95), (0.35, 0.75), (0.55, 0.0), (1.0, -1.05)]));
            let p: Vec<[f64; 3]> = linspace(0.0, 1.0, 7).map(|t| skin(a.lerp(b, t) + UP * (1.3 * t * (1.0 - t)), 1.02)).collect();
            o.push(add(l.tube(&p, &[w * 0.85, w * 1.15, w * 1.2, w * 0.9]), cfg.pick(0.02, 0.12)));
        }
        // whiskers: three locks from the temple to the jaw
        for (y, e) in [(-0.45, 0.0), (-0.75, 0.22), (-1.0, 0.45)] {
            let q = |y: f64, z: f64, x: f64| [s * x, y, z];
            o.push(add(l.tube(&[q(y + 0.1, 0.75 - 0.3 * e, 1.62 - 0.12 * e), q(y, -0.35, 1.58 - 0.2 * e), q(y - 0.12, -1.35 + 0.4 * e, 1.3 - 0.1 * e)], &[0.2, 0.29, cfg.pick(0.24, 0.42)]), 0.05));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor(cfg)];
    ops.extend(evidence(cfg));
    ops.extend(clothes(cfg));
    ops.extend(guilty_arm(cfg));
    ops.extend(serving_arm(cfg));
    ops.extend(head(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}
