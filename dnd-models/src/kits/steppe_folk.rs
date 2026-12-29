//! People of the steppe camp, for Rust figures (Horn Bowyer, Milk Churner, Field Smith, Horse Herder, Sky Shaman, Great Khan; no
//! Python original): grazed ground with tufts, tall boots with turned-up toes, sleeves with turned-back cuffs, the
//! side-fastened robe, head and mane of a foal.
use crate::bases::base_dims;
use crate::geom::{basis, v, UP, V3};
use crate::kits::folk::{at, curve, grip, ground, hoop, interp, mix, shoe, two_bone, Disc, Gown, Local};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{union, Cfg};
use std::f64::consts::TAU;

/// Height of the ground over the base top.
pub const TURF: f64 = 0.5;

/// Grazed ground on a base of `diam` with a tuft of grass at each of the places `tufts`.
pub fn turf(cfg: &Cfg, diam: f64, seed: u64, tufts: &[(f64, f64)]) -> Vec<Op> {
    let (big, small) = (Noise2::new(2.6, seed), Noise2::new(0.7, seed + 1));
    let fine = cfg.pick(0.09, 0.03);
    let mut o = vec![ground(base_dims(diam).2, 1.2, move |x, y| TURF + 0.17 * big.at(x, y) + fine * small.at(x, y))];
    let mut rng = Rng::new(seed);
    for &(x, y) in tufts {
        let n = cfg.choose(6, 3);
        for i in 0..n {
            let (s, c) = (TAU * (i as f64 + rng.uniform(-0.2, 0.2)) / n as f64).sin_cos();
            let (d, h) = (v(c, s, 0.0), rng.uniform(1.1, 1.8));
            let a = at(x, y, TURF - 0.2) + d * 0.25;
            o.push(add(curve(&[a, a + UP * (0.6 * h) + d * 0.2, a + UP * h + d * rng.uniform(0.6, 0.9)], &[0.38, 0.34, cfg.pick(0.25, 0.5)]), 0.1));
        }
    }
    o
}

/// Leg from the hip to the ankle: trousers stuffed into a tall boot with a turned-up toe. The sole is 1.32 mm under the
/// ankle; `pole`: where the knee points; bones: length of the thigh and of the shin.
pub fn boot_leg(cfg: &Cfg, hip: V3, ankle: V3, fwd: V3, pole: V3, bones: (f64, f64)) -> Vec<Op> {
    let (k, a) = two_bone(hip, ankle, bones.0, bones.1, pole);
    let d = (a - k).unit();
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let top = mix(k, a, 0.3);
    let mut o = vec![
        add(union![0.4; Cone(hip, k, 1.72, 1.4), Cone(k, a, 1.38, 1.0)], 0.3),
        // the cloth bulges over the boot
        add(Ellipsoid(top - d * 0.15, v(1.55, 1.6, 0.6), basis(d, f)), 0.25),
        add(Cone(top + d * 0.55, a, 1.38, 1.16), 0.06),
        add(hoop(top + d * 0.5, d, 1.36, cfg.pick(0.29, 0.42)), 0.05),
    ];
    o.extend(shoe(a, f, 1.08));
    o.push(add(curve(&[a + f * 1.9 - UP * 0.65, a + f * 3.0 - UP * 0.5, a + f * 3.45 + UP * 0.2], &[0.72, 0.55, cfg.pick(0.36, 0.5)]), 0.2));
    if !cfg.fdm {
        // welt down the shaft and over the instep
        let q = basis(d, f).0[1];
        o.push(add(curve(&[top + d * 0.6 + q * 1.4, mix(top, a, 0.7) + q * 1.22, a + f * 1.25 + UP * 0.35, a + f * 2.5 - UP * 0.05], &[0.2]), 0.06));
    }
    o
}

/// Elbow, wrist and direction of the back of a hand that is closed round a rod at c. s: -1 right, +1 left; the thumb then
/// lies toward `axis` * s. rh: distance from the middle of the rod to the wrist line, `pole`: where the elbow points.
pub fn reach(sh: V3, c: V3, axis: V3, rh: f64, pole: V3, bones: (f64, f64)) -> (V3, V3, V3) {
    let axis = axis.unit();
    let mut f = (c - sh).unit();
    let (mut e, mut w, mut out) = (c, c, c);
    for _ in 0..4 {
        f = f.perp(axis);
        out = axis.cross(f);
        (e, w) = two_bone(sh, c - f * 1.2 + out * (rh + 0.3), bones.0, bones.1, pole);
        f = (w - e).unit();
    }
    (e, w, out)
}

/// Long sleeve with a turned-back cuff on an arm whose shoulder, elbow and wrist are known, and the bare wrist.
pub fn sleeve_on(cfg: &Cfg, [sh, e, w]: [V3; 3]) -> Vec<Op> {
    let (u, d) = ((e - sh).unit(), (w - e).unit());
    let cuff = w - d * 0.75;
    let mut o = vec![add(union![0.4; Sphere(sh, 1.65), Cone(sh, e, 1.55, 1.35), Cone(e, cuff, 1.35, 1.0)], 0.4)];
    // creases on the inner side of the elbow
    let inner = (mix(sh, w, 0.5) - e).unit() * 0.13;
    for (p, a, r) in [(mix(sh, e, 0.62), (u + d * 0.25).unit(), 1.6), (mix(sh, e, 0.86), (u + d * 0.5).unit(), 1.55), (mix(e, w, 0.2), (d + u * 0.5).unit(), 1.48)] {
        o.push(sub(hoop(p + inner, a, r, 0.18), 0.25));
    }
    o.push(add(Cone(cuff - d * 0.75, cuff, 1.12, 1.24), 0.05));
    o.push(add(hoop(cuff + d * 0.1, d, 1.05, cfg.pick(0.27, 0.4)), 0.05));
    o.push(add(Cone(cuff, w, 0.72, 0.6), 0.08));
    o
}

/// `sleeve_on` with the hand round a rod of radius rh at c; arguments as for `reach`.
#[allow(clippy::too_many_arguments)]
pub fn sleeve(cfg: &Cfg, s: f64, sh: V3, c: V3, axis: V3, rh: f64, pole: V3, bones: (f64, f64)) -> Vec<Op> {
    let axis = axis.unit();
    let (e, w, out) = reach(sh, c, axis, rh, pole, bones);
    let mut o = sleeve_on(cfg, [sh, e, w]);
    o.push(add(Cone(w, c + out * (rh + 0.4) - (w - e).unit().perp(axis) * 0.2, 0.6, 0.55), 0.2));
    o.extend(grip(cfg, c, axis, out, rh, 1.08, s));
    o
}

/// Closing edge of the robe (a gown of `arctic::coat`): from the throat over the breast to the right armpit and down the
/// side to the height `low`, with toggles; and the standing collar.
pub fn closing(cfg: &Cfg, g: &Gown<fn(f64, f64) -> f64>, low: f64) -> Vec<Op> {
    let r = cfg.pick(0.3, 0.44);
    let edge = [(4.0, 8.1), (-18.0, 7.5), (-44.0, 6.4), (-66.0, 4.9), (-80.0, 2.9), (-84.0, 1.2)];
    let mut o = vec![add(curve(&g.line(&edge, 0.06), &[r]), 0.06)];
    let side: Vec<(f64, f64)> = [0.9, 0.5 * low, low].map(|z| (-84.0, z)).to_vec();
    o.push(add(curve(&g.line(&side, 0.06), &[r]), 0.06));
    if !cfg.fdm {
        // second line of the trim
        let second: Vec<(f64, f64)> = edge[..4].iter().map(|&(a, z)| (a - 3.0, z - 0.75)).collect();
        o.push(add(curve(&g.line(&second, 0.0), &[0.19]), 0.05));
    }
    for (a, z) in [(-20.0, 7.35), (-55.0, 5.75)] {
        let (q, n) = g.on(a, z, 0.3);
        let t = n.cross(UP).unit() * 0.55;
        o.push(add(Cone(q - t, q + t, cfg.pick(0.3, 0.46), cfg.pick(0.3, 0.46)), 0.05));
    }
    o.push(add(g.band(-180.0, 180.0, 8.35, 0.0, cfg.pick(0.48, 0.55)), 0.12));
    o
}

/// Sash wound three times round the waist of a robe, with a knot at the angle `knot` and two ends.
pub fn sash(cfg: &Cfg, g: &Gown<fn(f64, f64) -> f64>, knot: f64) -> Vec<Op> {
    let mut o = Vec::new();
    for (z, r) in cfg.choose(vec![(0.65, 0.42), (1.2, 0.48), (1.75, 0.42)], vec![(0.75, 0.55), (1.6, 0.55)]) {
        o.push(add(g.band(-180.0, 180.0, z, 0.1, r), 0.06));
    }
    let c = g.on(knot, 1.2, 0.5).0;
    o.push(add(Sphere(c, 0.72), 0.08));
    for (a, z) in [(-9.0, -1.7), (7.0, -2.3)] {
        o.push(add(curve(&[c, g.on(knot + 0.5 * a, 0.0, 0.45).0, g.on(knot + a, z, 0.3).0], &[0.4, 0.42, cfg.pick(0.45, 0.55)]), 0.06));
    }
    o
}

/// Fold where cloth is stuffed round something that comes through it.
pub fn slit(cfg: &Cfg, c: V3, axis: V3, r: f64) -> Op {
    add(hoop(c, axis, r, cfg.pick(0.4, 0.5)), 0.2)
}

/// Lump of glue, milk or mud on something: a drop that has run down.
pub fn drip(cfg: &Cfg, p: V3, len: f64) -> Vec<Op> {
    let r = cfg.pick(0.28, 0.42);
    vec![add(Cone(p, p - UP * len, r, r), 0.12), add(Sphere(p - UP * len, r * 1.3), 0.08)]
}

/// Grooves round a rod or horn from a to b, `n` of them.
pub fn grooves(cfg: &Cfg, a: V3, b: V3, r: f64, n: usize) -> Vec<Op> {
    (0..n).map(|i| sub(hoop(mix(a, b, (i as f64 + 0.5) / n as f64), b - a, r, cfg.pick(0.1, 0.14)), 0.05)).collect()
}

/// Head of a foal in the frame q: origin at the poll, the face along -y, about 3.4 units long. tips: of the right and the
/// left ear. The mouth is wide open or shut.
pub fn foal_head(cfg: &Cfg, q: &Local, tips: [[f64; 3]; 2], open: bool) -> Vec<Op> {
    let mut o = vec![add(union![0.35; q.ell([0.0, 0.1, 0.0], [0.98, 1.2, 1.05]), q.cone([0.0, -0.7, 0.1], [0.0, -2.7, 0.0], 0.78, 0.55), q.ell([0.0, -2.85, 0.0], [0.6, 0.55, 0.52])], 0.3)];
    if open {
        o.push(add(union![0.25; q.cone([0.0, -0.5, -0.55], [0.0, -2.1, -1.35], 0.55, 0.36), q.ell([0.0, -2.25, -1.42], [0.44, 0.45, 0.34])], 0.15));
    } else {
        o.push(add(union![0.25; q.cone([0.0, -0.4, -0.55], [0.0, -2.2, -0.45], 0.62, 0.42), q.ell([0.0, -2.7, -0.42], [0.45, 0.46, 0.34])], 0.12));
        o.push(sub(q.tube(&[[-0.52, -2.5, -0.27], [-0.35, -3.12, -0.28], [0.0, -3.32, -0.29], [0.35, -3.12, -0.28], [0.52, -2.5, -0.27]], &[cfg.pick(0.1, 0.14)]), 0.03));
    }
    o.push(add(q.cone([0.0, 0.0, -0.3], [0.0, 0.5, -0.9], 0.85, 0.85), 0.3));
    for (s, tip) in [(-1.0, tips[0]), (1.0, tips[1])] {
        o.push(add(q.sphere([s * 0.78, -0.72, 0.38], cfg.pick(0.3, 0.38)), 0.04));
        o.push(sub(q.sphere([s * 0.42, -3.3, 0.15], cfg.pick(0.16, 0.22)), 0.05));
        o.push(add(q.tube(&[[s * 0.5, 0.45, 0.75], [0.55 * (tip[0] + s * 0.5), 0.5, 0.6 * (tip[2] + 0.2)], tip], &[0.42, 0.5, cfg.pick(0.25, 0.48)]), 0.08));
    }
    o.push(add(q.tube(&[[0.0, 0.6, 1.0], [0.05, -0.1, 1.2], [0.1, -0.8, 0.85]], &[0.45, 0.42, cfg.pick(0.27, 0.48)]), 0.08));
    o
}

/// Short mane that stands up from the neck line `m` (withers to poll) toward `back`; radii: of the neck along the line (0 to 1).
pub fn foal_mane(cfg: &Cfg, m: &[V3], back: V3, radii: &[(f64, f64)]) -> Vec<Op> {
    let tuft = |(i, p): (usize, &V3)| {
        let r = interp(i as f64 / (m.len() - 1) as f64, radii);
        add(Cone(*p + back * (r - 0.2), *p + back * (r + 0.45) + UP * 0.35, 0.42, cfg.pick(0.27, 0.48)), 0.08)
    };
    m.iter().enumerate().skip(2).step_by(cfg.choose(1, 2)).map(tuft).collect()
}

/// Frame drum of radius r, open at the back, with the upright bar it is held by, 0.95 mm behind the middle c of the skin; n: the
/// way the skin faces.
pub fn frame_drum(cfg: &Cfg, c: V3, n: V3, r: f64) -> Vec<Op> {
    let up = UP.perp(n).unit();
    let mut o = vec![
        add(Disc(c - n * 1.6, c + n * 0.3, r, 0.2), 0.05),
        sub(Disc(c - n * 2.4, c - n * 0.35, r - cfg.pick(0.62, 0.75), 0.15), 0.05),
        add(hoop(c + n * 0.05, n, r - 0.05, cfg.pick(0.33, 0.45)), 0.05),
        add(hoop(c - n * 1.45, n, r - 0.1, cfg.pick(0.3, 0.42)), 0.05),
    ];
    let b = c - n * 0.95;
    let q = cfg.r_haft(0.45);
    o.push(add(Cone(b - up * (r - 0.3), b + up * (r - 0.3), q, q), 0.06));
    o
}
