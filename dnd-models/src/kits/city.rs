//! People of the Royal Capital, for Rust figures (Playwright, Coachman, Dressmaker; no Python original): a leg in breeches
//! with stocking or boot, an arm whose hand holds a rod, a billowing sleeve with a ruffle, a talking mouth, eyebrows, hair
//! combed to the nape.
use crate::geom::{basis, linspace, v, UP, V3};
use crate::kits::folk::{curve, grip, hoop, mix, shoe, two_bone, Disc, Gown, Local};
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{union, Cfg};
use std::f64::consts::PI;

/// Height of the ankle over the ground for a shoe of scale s, its sole a little sunk in.
pub fn sole(s: f64) -> f64 {
    1.14 * s
}

/// Leg from the hip in breeches; `boot`: up to below the knee, else stocking and buckled shoe. fwd: direction of the toes,
/// pole: where the knee points, len: thigh and shin, s: scale of the shoe. Returns the parts and the knee.
#[allow(clippy::too_many_arguments)]
pub fn leg(cfg: &Cfg, hip: V3, ankle: V3, fwd: V3, pole: V3, len: (f64, f64), s: f64, boot: bool) -> (Vec<Op>, V3) {
    let (k, a) = two_bone(hip, ankle, len.0, len.1, pole);
    let d = (a - k).unit();
    let mut o = vec![add(union![0.4; Cone(hip, k, 1.45 * s, 1.12 * s), Sphere(k, 1.15 * s)], 0.3)];
    o.extend(shoe(a, fwd, s));
    if boot {
        o.push(add(Cone(mix(k, a, 0.28), a, 1.25 * s, 0.95 * s), 0.12));
        o.push(add(hoop(mix(k, a, 0.28), d, 1.18 * s, cfg.pick(0.34, 0.45)), 0.06));
        o.push(add(hoop(mix(k, a, 0.88), d, 0.95 * s, cfg.pick(0.26, 0.36)), 0.12)); // creases over the instep
        o.push(add(Disc(a - UP * 1.2 * s - fwd.unit() * 0.45 * s, a - UP * 0.7 * s - fwd.unit() * 0.45 * s, 0.95 * s, 0.1), 0.05));
    } else {
        // breeches gathered under the knee, calf, bow of the garter
        let g = mix(k, a, 0.24);
        o.push(add(Cone(k, g, 1.15 * s, 0.98 * s), 0.2));
        o.push(add(hoop(g, d, 0.9 * s, cfg.pick(0.32, 0.42)), 0.06));
        let calf = mix(k, a, 0.45) - fwd.unit() * 0.15;
        o.push(add(union![0.5; Cone(g, calf, 0.75 * s, 0.92 * s), Cone(calf, a, 0.92 * s, 0.62 * s)], 0.1));
        let n = fwd.perp(d).unit();
        let side = d.cross(n);
        for t in [-1.0, 1.0] {
            o.push(add(Ellipsoid(g + n * (0.95 * s) + side * (0.5 * t), v(0.5, 0.32, 0.34), basis(d, n)), 0.06));
        }
        let b = a + fwd.unit() * (1.25 * s) + UP * (0.42 * s);
        o.push(add(hoop(b, UP + fwd.unit() * 0.4, 0.45, cfg.pick(0.26, 0.36)), 0.05));
    }
    (o, k)
}

/// Elbow, wrist and the direction out of the back of the hand, for a hand closed round a rod of radius rh at c.
pub fn reach(sh: V3, c: V3, axis: V3, rh: f64, len: (f64, f64), pole: V3) -> (V3, V3, V3) {
    let out = (sh - c).perp(axis.unit()).unit();
    let (e, w) = two_bone(sh, c + out * (rh + 0.8), len.0, len.1, pole);
    (e, w, out)
}

/// The hand of `reach` with the end of the forearm; the thumb lies at the `thumb` (+1 or -1) end of the axis.
pub fn hold(cfg: &Cfg, w: V3, c: V3, axis: V3, out: V3, rh: f64, s: f64, thumb: f64) -> Vec<Op> {
    let mut o = vec![add(Cone(w, c + out * (rh + 0.4), 0.62 * s, 0.56 * s), 0.15)];
    o.extend(grip(cfg, c, axis.unit(), out, rh, s, thumb));
    o
}

/// Wide shirt sleeve, gathered at the wrist, with a ruffle that spreads over the hand.
pub fn ruffled_sleeve(cfg: &Cfg, sh: V3, e: V3, w: V3) -> Vec<Op> {
    let d = (w - e).unit();
    let end = mix(e, w, 0.86);
    let arm = union![0.6; Sphere(sh, 1.2), Cone(sh, e, 1.25, 1.3), Cone(e, mix(e, w, 0.55), 1.3, 1.35), Cone(mix(e, w, 0.55), end, 1.35, 0.72)];
    let (lo, hi) = crate::sdf::Prim::bbox(&arm);
    let m = basis(d, UP + v(0.1, 0.2, 0.0));
    let cloth = move |p: V3| {
        // gathers that run into the cuff, deepest near it
        let q = m.inv(p - e);
        let near = ((q[2] - 0.8) / 2.2).clamp(0.0, 1.0);
        crate::sdf::Prim::at(&arm, p) * 0.9 + 0.1 * near * (8.0 * q[0].atan2(q[1])).cos() * (q[0].hypot(q[1]) / 0.5).min(1.0)
    };
    let mut o = vec![add(Func(cloth, lo, hi), 0.3)];
    o.push(add(hoop(end, d, 0.68, cfg.pick(0.3, 0.42)), 0.05));
    let n = cfg.choose(9, 6);
    for i in 0..n {
        let a = 2.0 * PI * i as f64 / n as f64;
        let x = m.0[0] * a.cos() + m.0[1] * a.sin();
        o.push(add(curve(&[end + x * 0.45, end + d * 0.6 + x * 0.95, end + d * 0.95 + x * 1.4], &[0.36, cfg.pick(0.42, 0.52), cfg.pick(0.34, 0.5)]), 0.12));
    }
    o
}

/// Mouth open in speech, over the mouth of `folk::face`: half width w, half height h, the upper teeth showing.
pub fn talking(cfg: &Cfg, l: &Local, w: f64, h: f64) -> Vec<Op> {
    let z = -1.32;
    let mut o = vec![
        add(l.ell([0.0, -1.62, z], [w + 0.32, 0.55, h + 0.28]), 0.15),
        add(l.ell([0.0, -1.45, z - h - 0.55], [0.7, 0.6, 0.45]), 0.3), // chin, dropped
        sub(l.ell([0.0, -2.2, z], [w, cfg.pick(0.55, 0.4), h]), 0.07),
    ];
    if !cfg.fdm {
        o.push(add(l.ell([0.0, -1.76, z + 0.7 * h], [0.8 * w, 0.24, 0.13]), 0.03));
        o.push(add(l.ell([0.0, -1.66, z - 0.6 * h], [0.6 * w, 0.3, 0.14]), 0.05)); // tongue
    }
    o
}

/// Eyebrows over the eyes of `folk::face`: (height of the inner end, height of the arch) of the right and the left one.
pub fn brows(cfg: &Cfg, l: &Local, b: [(f64, f64); 2], r: f64) -> Vec<Op> {
    let r = cfg.pick(r, r.max(0.26));
    [(-1.0, b[0]), (1.0, b[1])].map(|(s, (z0, z1))| {
        add(l.tube(&[[s * 0.26, -2.04, z0], [s * 0.8, -2.08, z1], [s * 1.42, -1.68, 0.5 * (z0 + z1)]], &[r, r * 1.1, r * 0.7]), 0.07)
    }).into()
}

/// Hair combed from the hairline over the skull to the point `knot` at the nape. half: the angle from the back at which it
/// starts at the temples, in degrees.
pub fn combed(cfg: &Cfg, l: &Local, knot: [f64; 3], half: f64) -> Vec<Op> {
    let mut o = vec![add(l.ell([0.0, 0.35, 0.55], [1.92, 2.02, 2.02]), 0.1)];
    let r = cfg.pick(0.34, 0.52);
    let k = cfg.pick(0.08, 0.2);
    for a in linspace(180.0 - half, 180.0 + half, cfg.choose(15, 9)) {
        let (s, c) = f64::to_radians(a).sin_cos();
        let q = |r: f64, z: f64| [r * s, 0.25 - 1.06 * r * c, z];
        let m = [0.45 * knot[0] + 0.8 * s, knot[1] - 0.35, 0.5 * knot[2] - 0.2];
        o.push(add(l.tube(&[q(1.72, 1.35), q(1.98, 0.5), q(1.8, -0.3), m, knot], &[r, r, r, 0.9 * r]), k));
    }
    // over the crown, from the forehead back
    for x in linspace(-1.15, 1.15, cfg.choose(7, 4)) {
        o.push(add(l.tube(&[[x, -1.5 + 0.35 * x.abs(), 1.75 - 0.2 * x.abs()], [1.1 * x, -0.5, 2.55 - 0.25 * x * x], [1.1 * x, 0.9, 2.4 - 0.25 * x * x], [0.8 * x, 2.1, 1.0], knot], &[r, r, r, r, 0.9 * r]), k));
    }
    o
}

/// The wedge that opens a garment in front: angles below `open(z)` degrees, seen from the axis of its frame, between the
/// heights z0 and z1. Subtract it before what is worn underneath is added.
pub fn front_opening(t: Local, z0: f64, z1: f64, open: impl Fn(f64) -> f64 + Send + Sync + 'static) -> Op {
    let (c, e) = (t.p(0.0, 0.0, 0.5 * (z0 + z1)), t.r.extent(v(6.5, 6.5, 0.5 * (z1 - z0) + 0.3) * t.s));
    sub(Func(move |p: V3| {
        let q = t.local(p);
        let a = q[0].atan2(-q[1]).abs().to_degrees();
        let side = (a - open(q[2])).to_radians().clamp(-1.0, 1.0) * q[0].hypot(q[1]).max(0.3) * 0.8;
        smax(side, (z0 - q[2]).max(q[2] - z1), 0.1) * t.s
    }, c - e, c + e), 0.05)
}

/// Row of buttons down the cloth at an angle.
pub fn buttons<F: Fn(f64, f64) -> f64 + Send + Sync>(cfg: &Cfg, g: &Gown<F>, deg: f64, z: &[f64], r: f64) -> Vec<Op> {
    z.iter().map(|&z| add(Sphere(g.on(deg, z, 0.12).0, cfg.pick(r, r.max(0.42))), 0.04)).collect()
}
