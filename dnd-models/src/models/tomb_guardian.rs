//! Tomb Guardian (#1779), Medium NPC, 25 mm base: an old dwarf on one knee before the tomb of his kings, both hands on an
//! upright greathammer. He has knelt there for forty years: his beard has grown down over the hammer and the step to the
//! ground, and the vigil candles have burned down on his shoulders and his helmet, one after the other. One eye is still
//! open behind the half mask, on the mouse that helps itself from the offering bowl.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, UP, V3};
use crate::kits::folk::*;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Prim, Sphere};
use crate::{union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Height of the tomb step and its front face.
const STEP: f64 = 2.5;
const FRONT: f64 = -6.7;
/// The hammer stands here, head down.
const HAMMER: f64 = -4.5;

/// Point with z counted from the top of the step.
fn on(x: f64, y: f64, z: f64) -> V3 {
    at(x, y, z + STEP)
}
/// Trunk from the pelvis up, bowed over the hammer.
fn trunk() -> Local {
    Local(on(0.0, 3.3, 6.1), rot(8.0, 0.0, 0.0), 1.0)
}
fn head_frame() -> Local {
    let t = trunk();
    Local(t.p(0.0, -1.1, 11.4), t.1 * rot(9.0, 0.0, 0.0), 1.18)
}
fn hammer() -> Local {
    Local(on(0.0, HAMMER, 0.0), rot(0.0, 0.0, 0.0), 1.0)
}

/// Lower step of the tomb: worn slabs, a molding, runes in the front.
fn step(cfg: &Cfg) -> Vec<Op> {
    let (coarse, fine) = (Noise3::new(2.4, 1779), Noise3::new(0.7, 79));
    let r = base_dims(DIAM).2 - 0.35;
    let rough = cfg.pick(0.07, 0.04);
    let f = move |p: V3| {
        let z = p[2] - H;
        let n = 0.1 * coarse.at(p) + rough * fine.at(p);
        // hollowed where the pilgrims tread
        let worn = 0.12 * (-(p[0] * p[0]) / 30.0 - (p[1] - FRONT).powi(2) / 6.0).exp();
        let d = smax(p[0].hypot(p[1]) - r, FRONT - p[1], 0.15);
        (smax(d, z - STEP + worn, 0.22) + n) * 0.9
    };
    let mut o = vec![add(Func(f, at(-r - 0.2, FRONT - 0.3, -0.6), at(r + 0.2, r + 0.2, STEP + 0.3)), 0.0)];
    // joints between the slabs
    let g = cfg.pick(0.16, 0.26);
    for (a, b) in [((-11.0, 1.9), (11.0, 2.3)), ((-5.6, FRONT - 0.5), (-5.9, 2.0)), ((6.1, FRONT - 0.5), (5.8, 2.1)), ((0.4, 2.0), (0.2, 12.0))] {
        o.push(sub(Cone(on(a.0, a.1, 0.08), on(b.0, b.1, 0.08), g, g), 0.1));
    }
    // sunk panel with a row of runes
    o.push(add(Cone(at(-8.4, FRONT, 0.35), at(8.4, FRONT, 0.35), cfg.pick(0.32, 0.45), cfg.pick(0.32, 0.45)), 0.1));
    let runes: [&[[f64; 4]]; 8] = [
        &[[0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.6, 0.6], [0.0, 0.6, 0.6, 0.2]],
        &[[0.0, 0.0, 0.0, 1.0], [0.6, 0.0, 0.6, 1.0], [0.0, 0.7, 0.6, 0.3]],
        &[[0.3, 0.0, 0.3, 1.0], [0.0, 0.6, 0.3, 1.0], [0.6, 0.6, 0.3, 1.0]],
        &[[0.0, 0.0, 0.6, 1.0], [0.0, 1.0, 0.6, 0.0]],
        &[[0.0, 0.0, 0.0, 1.0], [0.0, 0.5, 0.6, 1.0], [0.0, 0.5, 0.6, 0.0]],
        &[[0.3, 0.0, 0.0, 0.5], [0.0, 0.5, 0.3, 1.0], [0.3, 1.0, 0.6, 0.5], [0.6, 0.5, 0.3, 0.0]],
        &[[0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.6, 0.7], [0.6, 0.7, 0.6, 0.0]],
        &[[0.3, 0.0, 0.3, 1.0], [0.0, 0.3, 0.6, 0.7]],
    ];
    let q = cfg.pick(0.24, 0.3);
    let xs: &[f64] = if cfg.fdm { &[-7.9, -4.9, 4.0, 7.0] } else { &[-8.2, -6.9, -5.1, -1.35, 0.7, 4.0, 6.6, 7.9] };
    for (i, x) in xs.iter().enumerate() {
        for s in runes[i] {
            let p = |a: f64, b: f64| at(x + 1.05 * a, FRONT, 0.9 + 1.15 * b);
            o.push(sub(Cone(p(s[0], s[1]), p(s[2], s[3]), q, q), 0.04));
        }
    }
    o
}

/// Candle of radius r and height h on the point c: wax run down its side and over what it stands on, a wick or a flame.
fn candle(cfg: &Cfg, c: V3, r: f64, h: f64, lit: bool, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let r = cfg.fdm_min(r, 0.75);
    let top = c + UP * h;
    let mut o = vec![
        add(Cone(c, top - UP * 0.2, r * 1.06, r), 0.15),
        add(hoop(top - UP * 0.15, UP, r * 0.86, r * 0.24), 0.08),
        add(Ellipsoid(c + UP * 0.05, v(r * 1.75, r * 1.65, r * 0.55), rot(0.0, 0.0, 30.0 * seed as f64)), 0.25),
    ];
    let n = if cfg.fdm { 3 } else { 5 };
    for a in round(n, rng.uniform(0.0, 6.0)) {
        let d = v(a.cos(), a.sin(), 0.0);
        let low = h * rng.uniform(0.05, 0.6);
        let w = cfg.pick(0.22, 0.4) * rng.uniform(0.9, 1.25);
        o.push(add(Cone(top + d * (r * 0.92) - UP * 0.2, c + d * (r * 1.08) + UP * low, w, w * 1.35), 0.1));
    }
    if lit {
        let w = cfg.pick(0.42, 0.62);
        let p = [top - UP * 0.2, top + UP * 0.75, top + UP * 1.5 + v(0.12, 0.0, 0.0), top + UP * 2.3 + v(-0.1, 0.1, 0.0)];
        o.push(add(curve(&p, &[w * 0.75, w * 1.35, w * 0.95, cfg.pick(0.3, 0.42)]), 0.08));
    } else {
        o.push(add(Cone(top - UP * 0.4, top + UP * 0.4 + v(0.1, 0.05, 0.0), cfg.pick(0.24, 0.42), cfg.pick(0.2, 0.42)), 0.05));
    }
    o
}

/// A run of wax over the armor through the points.
fn wax(cfg: &Cfg, p: &[V3], w: f64) -> Vec<Op> {
    let w = cfg.fdm_min(w, 0.45);
    let e = p[p.len() - 1];
    vec![add(curve(p, &[w * 1.3, w, w]), 0.15), add(Sphere(e, w * 1.35), 0.1)]
}

/// Greathammer, head down on the step.
fn greathammer(cfg: &Cfg) -> Vec<Op> {
    let k = hammer();
    let mut o = vec![
        add(k.cuboid([0.0, 0.0, 2.0], [3.1, 1.45, 1.6], 0.3), 0.05),
        add(k.cone([0.0, 0.0, 3.0], [0.0, 0.0, 13.2], cfg.pick(0.56, 0.68), cfg.pick(0.52, 0.65)), 0.05),
        add(Disc(k.p(0.0, 0.0, 3.4), k.p(0.0, 0.0, 4.5), 1.0, 0.2), 0.15),
        add(k.sphere([0.0, 0.0, 13.4], 0.92), 0.05),
        add(Disc(k.p(0.0, 0.0, 12.35), k.p(0.0, 0.0, 12.8), 0.85, 0.12), 0.05),
    ];
    for s in [-1.0, 1.0] {
        // faces with a chamfer, a band behind each
        o.push(add(k.cuboid([s * 3.7, 0.0, 2.0], [0.75, 1.8, 1.95], 0.35), 0.08));
        o.push(sub(k.cuboid([s * 2.72, 0.0, 2.0], [0.12, 3.0, 3.0], 0.05), 0.08));
        // knot in the front and the back: a lozenge
        o.push(sub(k.tube(&[[-1.0, s * 1.47, 2.0], [0.0, s * 1.47, 2.95]], &[cfg.pick(0.15, 0.25)]), 0.04));
        o.push(sub(k.tube(&[[0.0, s * 1.47, 2.95], [1.0, s * 1.47, 2.0]], &[cfg.pick(0.15, 0.25)]), 0.04));
        o.push(sub(k.tube(&[[1.0, s * 1.47, 2.0], [0.0, s * 1.47, 1.05]], &[cfg.pick(0.15, 0.25)]), 0.04));
        o.push(sub(k.tube(&[[0.0, s * 1.47, 1.05], [-1.0, s * 1.47, 2.0]], &[cfg.pick(0.15, 0.25)]), 0.04));
    }
    // leather wound round the haft below the hands
    if !cfg.fdm {
        for i in 0..4 {
            o.push(add(hoop(k.p(0.0, 0.0, 5.6 + 0.62 * f64::from(i)), v(0.12, 0.0, 1.0), 0.5, 0.2), 0.05));
        }
    }
    o
}

struct Arm {
    sh: V3,
    e: V3,
    w: V3,
    hand: Vec<Op>,
}

/// Arm whose hand closes round the haft at height z, thumb up.
fn arm(cfg: &Cfg, s: f64, z: f64) -> Arm {
    let (c, axis) = (hammer().p(0.0, 0.0, z), UP * s);
    let sh = trunk().p(s * 4.3, 0.1, 8.0);
    let rh = cfg.pick(0.55, 0.66);
    let mut f = (c - sh).unit();
    let (mut e, mut w, mut out) = (c, c, c);
    for _ in 0..4 {
        f = f.perp(axis);
        out = axis.cross(f);
        (e, w) = two_bone(sh, c - f * 1.35 + out * (rh + 0.3), 4.7, 4.6, v(s * 0.9, 0.2, -0.8));
        f = (w - e).unit();
    }
    Arm { sh, e, w, hand: grip(cfg, c, axis, out, rh, 1.2, s) }
}
fn arms(cfg: &Cfg) -> [(f64, Arm); 2] {
    [(1.0, arm(cfg, 1.0, 10.9)), (-1.0, arm(cfg, -1.0, 8.7))]
}

/// Breastplate with a ridge, bands over the belly, belt.
fn cuirass(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = vec![
        add(t.ell([0.0, 0.1, 0.4], [3.6, 2.8, 2.2]), 0.0),
        add(t.ell([0.0, -0.1, 3.4], [3.7, 2.9, 3.2]), 0.7),
        add(t.ell([0.0, 0.1, 6.6], [4.3, 3.05, 3.1]), 0.6),
        add(t.cone([-3.4, 0.2, 8.2], [3.4, 0.2, 8.2], 1.5, 1.5), 0.6),
        add(Cone(t.p(0.0, 0.2, 9.0), head_frame().p(0.0, 0.3, -1.2), 2.1, 1.8), 0.4),
        add(t.tube(&[[0.0, -2.75, 4.4], [0.0, -3.15, 6.6], [0.0, -2.5, 8.8]], &[0.35]), 0.5),
    ];
    let g = Gown { rows: vec![[0.0, 3.72, 2.95, 0.0, 0.05], [2.0, 3.8, 3.0, 0.0, -0.03], [4.6, 4.05, 3.08, 0.0, 0.0], [7.0, 4.35, 3.15, 0.0, 0.05]], folds: |_: f64, _: f64| 0.0, frame: t };
    for z in [4.3, 3.0, 1.7] {
        o.push(add(g.band(-180.0, 180.0, z, -0.1, cfg.pick(0.36, 0.46)), 0.12));
        o.push(sub(g.band(-180.0, 180.0, z - 0.45, 0.12, cfg.pick(0.17, 0.25)), 0.06));
    }
    // belt and buckle
    for z in [0.35, 0.85] {
        o.push(add(g.band(-180.0, 180.0, z, 0.12, cfg.pick(0.45, 0.5)), 0.1));
    }
    let (c, n) = g.on(0.0, 0.6, 0.5);
    o.push(add(Cuboid(c, v(1.05, 0.95, 0.32), 0.15, basis(n, UP)), 0.05));
    o.push(sub(hoop(c + n * 0.35, n, 0.5, cfg.pick(0.14, 0.22)), 0.04));
    // gorget
    for (z, r) in [(9.2, 2.35), (9.75, 2.15)] {
        o.push(add(hoop(t.p(0.0, -0.05, z), t.dir(0.0, -0.15, 1.0), r, cfg.pick(0.42, 0.5)), 0.08));
    }
    o
}

/// Right knee on the step, left foot flat; cuisses, knee cops, greaves, sabatons, tassets.
fn legs(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = Vec::new();
    let (lh, lk, la) = (on(2.0, 2.9, 5.9), on(5.0, -1.4, 6.0), on(5.4, -0.6, 1.35));
    let (rh, rk, ra) = (on(-2.1, 2.9, 5.7), on(-3.7, -0.4, 1.55), on(-3.6, 5.0, 1.45));
    for (h, k, a) in [(lh, lk, la), (rh, rk, ra)] {
        o.push(add(union![0.5; Cone(h, k, 2.15, 1.55), Sphere(h, 2.2)], 0.3));
        o.push(add(union![0.4; Cone(k, a, 1.4, 1.05), Ellipsoid(mix(k, a, 0.38), v(1.5, 1.5, 1.9), basis(a - k, UP + v(0.0, 0.1, 0.0)))], 0.15));
        // plates of the thigh
        for u in [0.45, 0.68] {
            o.push(add(hoop(mix(h, k, u), k - h, 1.86 - 0.62 * (u - 0.4), cfg.pick(0.3, 0.42)), 0.1));
        }
        // knee cop: a bowl with a rim and a stud
        let d = ((k - h).unit() + (k - a).unit()).unit();
        o.push(add(Ellipsoid(k + d * 0.35, v(1.6, 1.6, 1.25), basis(d, UP)), 0.08));
        o.push(add(hoop(k + d * 0.2, d, 1.5, cfg.pick(0.3, 0.42)), 0.06));
        o.push(add(Sphere(k + d * 1.55, cfg.pick(0.42, 0.55)), 0.08));
        o.push(add(hoop(mix(k, a, 0.82), a - k, 1.12, cfg.pick(0.3, 0.42)), 0.08));
    }
    // ridge of the left greave
    let f = v(0.0, -1.0, 0.0);
    o.push(add(Cone(mix(lk, la, 0.3) + f * 1.3, mix(lk, la, 0.9) + f * 0.9, 0.3, 0.3), 0.3));
    // left foot, the right one on its toes behind him
    o.extend(shoe(la, v(0.12, -1.0, 0.0), 1.12));
    for y in [0.9, 1.6, 2.3] {
        let u = y - 0.67;
        o.push(add(hoop(la + v(0.12 * y, -y, -0.28 - 0.18 * u), v(0.12, -1.0, -0.1), 0.92 - 0.09 * u, cfg.pick(0.26, 0.38)), 0.08));
    }
    o.push(add(union![0.4; Sphere(ra, 1.1), Cone(ra, on(-3.6, 6.3, 0.75), 1.1, 0.85), Cone(on(-3.6, 6.3, 0.75), on(-3.6, 5.6, 0.45), 0.85, 0.7)], 0.15));
    // tassets hang from the belt over the thighs
    for (s, k, h) in [(1.0, lk, lh), (-1.0, rk, rh)] {
        let d = (k - h).unit();
        let up = (UP + v(0.25 * s, -0.2, 0.0)).perp(d);
        for i in 0..3 {
            let u = 0.55 + 1.15 * f64::from(i);
            let c = h + d * u + up * (2.05 - 0.09 * f64::from(i));
            o.push(add(Ellipsoid(c, v(1.75 - 0.1 * f64::from(i), 0.5, 0.85), basis(d, up)), 0.05));
        }
    }
    // skirt of mail between them
    o.push(add(t.ell([0.0, -1.6, -0.9], [2.0, 1.4, 1.7]), 0.3));
    o
}

/// Pauldron of three plates, sleeve, elbow cop, vambrace.
fn sleeves(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = Vec::new();
    for (s, a) in arms(cfg) {
        let d = (a.e - a.sh).unit();
        let g = (a.w - a.e).unit();
        o.push(add(Cone(a.sh, a.e, 1.5, 1.15), 0.2));
        o.push(add(union![0.3; Cone(a.e, a.w, 1.15, 0.9), Ellipsoid(mix(a.e, a.w, 0.35), v(1.25, 1.25, 1.7), basis(g, UP))], 0.1));
        // plates, each under the one above
        let out = t.dir(s * 0.75, 0.0, 0.65);
        for (i, r) in [(2, 1.75), (1, 1.95), (0, 2.2)] {
            let c = a.sh + d * (0.95 * f64::from(i) - 0.1) + out * 0.25;
            let m = basis(mix(out, d * -1.0, 0.5).unit(), v(0.0, 1.0, 0.0));
            o.push(add(Ellipsoid(c, v(r, r * 1.03, r * 0.8), m), 0.03));
            o.push(add(hoop(c - m.0[2] * (0.25 * r), m.0[2], r * 0.93, cfg.pick(0.24, 0.4)), 0.05));
        }
        // elbow
        let p = ((a.e - a.sh).unit() + (a.e - a.w).unit()).unit();
        o.push(add(Ellipsoid(a.e + p * 0.3, v(1.4, 1.4, 1.05), basis(p, UP)), 0.06));
        o.push(add(Sphere(a.e + p * 1.3, cfg.pick(0.38, 0.52)), 0.08));
        for u in [0.4, 0.95] {
            o.push(add(hoop(mix(a.e, a.w, u), g, if u < 0.5 { 1.25 } else { 1.02 }, cfg.pick(0.26, 0.4)), 0.06));
        }
        o.push(add(Cone(a.w - g * 0.3, a.w + g * 0.5, 0.78, 0.72), 0.2));
    }
    o
}

/// Head with an antique helmet and the half mask over brow and eyes.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    // mask: a shell in front of the face, down to the cheeks
    let shell = l.ell([0.0, 0.05, 0.3], [2.12, 2.42, 2.35]);
    let c = l;
    let (lo, hi) = {
        let e = V3::splat(3.6);
        (l.0 - e, l.0 + e)
    };
    let edge = Func(
        move |p: V3| {
            let q = c.1.inv(p - c.0) / c.2;
            // lower edge swings up beside the nose
            (smax(-0.75 + 0.32 * (2.1 * q[0]).cos() - q[2], q[1] + 0.1, 0.1)).max(q[2] - 1.6) * c.2 * 0.85
        },
        lo,
        hi,
    );
    let mut o = vec![add(Clip(shell, edge, 0.1), 0.0)];
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell_r([s * 0.76, -2.3, 0.05], [0.62, 0.75, 0.46], rot(0.0, s * 12.0, 0.0)), 0.06));
    }
    o.extend(face(cfg, &l, Mouth::Purse, (0.0, -0.15), (1.0, 0.72), 0.3));
    // y of the mask's surface
    let front = |x: f64, z: f64| 0.05 - 2.42 * (1.0 - (x / 2.12).powi(2) - ((z - 0.3) / 2.35).powi(2)).max(0.0).sqrt();
    for s in [-1.0, 1.0] {
        // rims of the eyes, frowning
        let rim: Vec<[f64; 3]> = linspace(0.0, 360.0, 13).map(|a: f64| { let (n, c) = a.to_radians().sin_cos(); let (x, z) = (0.78 + 0.62 * n, 0.07 + 0.5 * c + 0.12 * n); [s * x, front(x, z), z] }).collect();
        if !cfg.fdm {
            o.push(add(l.tube(&rim, &[0.15]), 0.05));
        }
        o.push(add(l.tube(&[[s * 0.25, front(0.25, 0.6), 0.6], [s * 0.85, front(0.85, 0.85), 0.85], [s * 1.6, front(1.6, 1.0), 1.0]], &[cfg.pick(0.27, 0.4)]), 0.1));
    }
    // his right eye is shut: he sleeps on that side
    o.push(add(l.ell([-0.74, -1.88, 0.02], [0.52, 0.36, 0.4]), 0.05));
    if !cfg.fdm {
        o.push(sub(l.tube(&[[-0.35, -2.2, -0.08], [-0.74, -2.3, -0.2], [-1.12, -2.1, -0.08]], &[0.12]), 0.03));
    }
    o.push(add(l.cone([0.0, -2.35, 0.75], [0.0, -2.62, -0.3], 0.3, 0.36), 0.12)); // nasal
    // helmet: bowl, brow band with rivets, ridge, neck guard
    let above = Func(move |p: V3| (1.0 - l.1.inv(p - l.0)[2] / l.2) * l.2, lo, hi + V3::splat(1.0));
    o.push(add(Clip(l.ell([0.0, 0.2, 1.0], [2.4, 2.65, 2.25]), above, 0.1), 0.03));
    let band = |a: f64, r: f64| l.p(2.4 * r * a.sin(), 0.2 - 2.65 * r * a.cos(), 1.05 + 0.1 * a.cos());
    let ring: Vec<V3> = linspace(0.0, std::f64::consts::TAU, 41).map(|a| band(a, 1.0)).collect();
    o.push(add(curve(&ring, &[cfg.pick(0.42, 0.52)]), 0.06));
    for a in round(if cfg.fdm { 8 } else { 14 }, 0.2) {
        o.push(add(Sphere(band(a, 1.14), cfg.pick(0.24, 0.4)), 0.04));
    }
    o.push(add(l.tube(&[[0.0, -2.35, 1.5], [0.0, -1.6, 2.95], [0.0, 0.2, 3.45], [0.0, 2.0, 2.8], [0.0, 2.75, 1.4]], &[0.4]), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 2.3, 0.0, 1.5], [s * 1.6, 0.15, 2.75], [s * 0.4, 0.2, 3.3]], &[cfg.pick(0.28, 0.4)]), 0.1));
        // cheek plate
        o.push(add(l.ell_r([s * 1.95, -0.35, -0.8], [0.4, 0.95, 1.5], rot(-8.0, 0.0, s * 10.0)), 0.08));
    }
    for (i, z) in [0.5, -0.35, -1.15].into_iter().enumerate() {
        let y = 2.35 + 0.28 * i as f64;
        let p = [-95.0, -50.0, 0.0, 50.0, 95.0].map(|a: f64| [2.35 * a.to_radians().sin(), 0.1 + (y - 0.1) * a.to_radians().cos(), z]);
        o.push(add(l.tube(&p, &[0.6]), 0.05));
    }
    o.push(add(l.ell([0.0, 0.9, -0.8], [2.0, 1.6, 1.5]), 0.1));
    o
}

/// Mustache, the beard over the breastplate, and the two braids into which it runs: over the hammer, over the step, to the
/// ground.
fn beard(cfg: &Cfg) -> Vec<Op> {
    let (l, t) = (head_frame(), trunk());
    let mut o = vec![
        add(l.ell([0.0, -1.6, -2.0], [1.75, 1.0, 0.95]), 0.15),
        add(union![1.0; Ellipsoid(mix(l.p(0.0, -1.9, -2.6), t.p(0.0, -3.4, 6.6), 0.4), v(2.1, 1.1, 1.9), rot(0.0, 0.0, 0.0)), Ellipsoid(t.p(0.0, -3.5, 5.4), v(2.15, 0.95, 2.6), t.1)], 0.3),
    ];
    // strands: from the jaw to the root of the braid on their side
    let n = if cfg.fdm { 6 } else { 12 };
    for (i, u) in linspace(-1.0, 1.0, n).enumerate() {
        let s = if u < 0.0 { -1.0 } else { 1.0 };
        let j = 0.12 * f64::from(u8::from(i % 2 == 0));
        let p = [
            l.p(1.75 * u, -1.55 - 1.0 * (1.0 - u * u) - j, -1.75 - 0.35 * (1.0 - u * u)),
            l.p(2.0 * u, -1.75 - 1.15 * (1.0 - u * u) - j, -3.0),
            t.p(2.25 * u, -3.3 - 1.0 * (1.0 - u * u) - j, 6.2),
            t.p(1.95 * u + s * 0.1, -3.5 - 0.9 * (1.0 - u * u) - j, 4.2),
            t.p(s * (0.95 + 0.5 * u.abs()), -4.0, 2.6),
        ];
        o.push(add(curve(&p, &[cfg.pick(0.32, 0.5), cfg.pick(0.4, 0.55), cfg.pick(0.42, 0.55), 0.4, cfg.pick(0.34, 0.5)]), cfg.pick(0.04, 0.12)));
    }
    for s in [-1.0, 1.0] {
        for (z, w) in [(0.0, 1.0), (-0.3, 0.85)] {
            let p = [[s * 0.2, -2.75, -1.15 + z * 0.5], [s * 1.0, -2.75, -1.4 + z], [s * 1.8, -2.35, -2.2 + z], [s * (2.35 - 0.3 * z), -2.2, -3.4 + z]];
            o.push(add(l.tube(&p, &[0.42 * w, 0.55 * w, 0.45 * w, cfg.pick(0.27, 0.45)]), 0.06));
        }
        // the braid
        let y = HAMMER;
        let line = spline(
            &[
                t.p(s * 1.2, -3.9, 3.0),
                on(s * 1.45, y + 1.95, 6.2),
                on(s * 1.6, y + 1.0, 4.6),
                on(s * 1.75, y - 0.6, 4.1),
                on(s * 1.9, y - 1.95, 3.0),
                on(s * 2.1, y - 2.15, 0.9),
                on(s * 2.4, FRONT - 0.75, -0.3),
                at(s * 2.6, FRONT - 1.15, 1.0),
                at(s * 3.0, FRONT - 2.0, 0.4),
                at(s * 3.9, FRONT - 2.5, 0.3),
            ],
            6,
        );
        o.extend(plait(cfg, &line, 0.95));
    }
    o
}

/// Braid along a line: lobes that alternate, an iron ring at intervals, a tuft at the end.
fn plait(cfg: &Cfg, p: &[V3], r: f64) -> Vec<Op> {
    let mut o = vec![add(curve(p, &[r * 0.72, r * 0.62]), 0.1)];
    let len: f64 = p.windows(2).map(|w| (w[1] - w[0]).len()).sum();
    let pitch = cfg.pick(0.72, 1.0);
    let n = (len / pitch) as usize;
    let place = |s: f64| {
        let mut left = s;
        for w in p.windows(2) {
            let d = (w[1] - w[0]).len();
            if left <= d {
                return (mix(w[0], w[1], left / d), (w[1] - w[0]).unit());
            }
            left -= d;
        }
        (p[p.len() - 1], (p[p.len() - 1] - p[p.len() - 2]).unit())
    };
    let rings = [0.3, 0.62, 0.93].map(|u| (u * n as f64) as usize);
    for i in 0..n {
        let (c, d) = place((i as f64 + 0.5) * pitch);
        let side = v(1.0, 0.0, 0.0).perp(d);
        let front = side.cross(d);
        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
        let k = r * (1.0 - 0.22 * i as f64 / n as f64);
        if rings.contains(&i) {
            o.push(add(Disc(c - d * 0.42, c + d * 0.42, k * 1.02, 0.15), 0.03));
            continue;
        }
        o.push(add(Ellipsoid(c + side * (s * 0.36 * k), v(0.62 * k, 0.86 * k, 0.95 * k), basis(d + side * (s * -0.75), front)), cfg.pick(0.03, 0.1)));
    }
    o
}

/// Old cloak: from the shoulders over the bent leg, spread over the step behind him, its hem frayed.
fn cloak(cfg: &Cfg) -> Vec<Op> {
    let g = Gown {
        rows: vec![
            [0.0, 7.0, 6.0, 0.0, 3.4],
            [1.6, 6.3, 5.2, 0.0, 3.2],
            [4.5, 5.6, 4.1, 0.0, 3.1],
            [8.5, 5.3, 3.6, 0.0, 2.7],
            [12.2, 5.0, 3.3, 0.0, 2.2],
            [14.6, 3.7, 2.7, 0.0, 1.8],
            [16.0, 2.5, 2.3, 0.0, 1.4],
        ],
        folds: |a: f64, z: f64| {
            let low = ((13.5 - z) / 11.0).clamp(0.0, 1.0);
            0.62 * low * (9.0 * a + 0.35 * (0.6 * z).sin()).cos() + 0.18 * low * (17.0 * a).sin()
        },
        frame: Local(on(0.0, 0.0, -0.15), rot(0.0, 0.0, 0.0), 1.0),
    };
    let wall = cfg.pick(0.85, 1.1);
    let mut trim = Vec::new();
    // worked border and the sign of his clan: a hammer under an arch
    let r = cfg.pick(0.24, 0.42);
    let rows: &[f64] = if cfg.fdm { &[1.5] } else { &[1.1, 2.1] };
    for &z in rows {
        trim.push(add(g.band(108.0, 252.0, z, 0.0, r), 0.06));
    }
    if !cfg.fdm {
        for a in linspace(112.0, 248.0, 24) {
            trim.push(add(Sphere(g.on(a, 1.6, 0.02).0, 0.24), 0.04));
        }
    }
    let e = cfg.pick(0.3, 0.45);
    let arch = [(158.0, 6.2), (157.0, 9.2), (166.0, 11.2), (180.0, 12.0), (194.0, 11.2), (203.0, 9.2), (202.0, 6.2)];
    trim.push(add(curve(&g.line(&arch, 0.05), &[e]), 0.06));
    trim.push(add(curve(&g.line(&[(180.0, 5.6), (180.0, 7.4), (180.0, 9.4)], 0.05), &[e]), 0.06));
    for z in [9.3, 9.9] {
        trim.push(add(curve(&g.line(&[(169.0, z), (180.0, z), (191.0, z)], 0.1), &[e * 1.25]), 0.08));
    }
    let shell = move |p: V3| {
        let d = g.at(p);
        let q = p - on(0.0, 1.6, 0.0);
        let a = q[0].atan2(-q[1]).abs();
        // open in front; the edges run back toward the shoulders
        let open = (1.72 - a) * q[0].hypot(q[1]).max(0.4);
        smax(smax(d, -(d + wall), 0.1), open, 0.25)
    };
    let mut o = vec![add(Func(shell, on(-8.2, -1.5, -0.4), on(8.2, 11.0, 16.2)), 0.05)];
    o.extend(trim);
    // rolled collar and the clasps on the breast
    let t = trunk();
    o.push(add(t.tube(&[[-3.3, -1.6, 8.9], [-2.9, 0.6, 10.2], [0.0, 2.35, 10.4], [2.9, 0.6, 10.2], [3.3, -1.6, 8.9]], &[0.55, 0.75, 0.55]), 0.2));
    for s in [-1.0, 1.0] {
        o.push(add(t.ell([s * 3.2, -2.05, 8.6], [0.75, 0.5, 0.75]), 0.05));
    }
    o
}

/// Forty years of candles: on helmet, shoulders and step.
fn candles(cfg: &Cfg) -> Vec<Op> {
    let (l, t) = (head_frame(), trunk());
    let armor: Vec<Op> = [cuirass(cfg), sleeves(cfg), head(cfg)].into_iter().flatten().collect();
    let f = field(cfg, &armor, 0.2);
    let onto = |c: V3, d: V3| f.surface_point(c, d.unit(), 5.0);
    let crown = l.p(0.0, 0.15, 3.55);
    let mut o = candle(cfg, crown, 0.95, 2.0, true, 1);
    // each run from the candle down to where it froze, turned by `a` round the helmet
    let c = l.p(0.0, 0.2, 1.0);
    for (a, low) in [(-55.0, 0.35), (38.0, 0.75), (115.0, 0.3), (-140.0, 0.45)] {
        let (n, k) = f64::to_radians(a).sin_cos();
        let p: Vec<V3> = [(0.25, 1.0), (0.65, 0.95), (1.0, low)].iter().filter_map(|&(q, z)| onto(c, l.1 * v(q * n, -q * k, z))).collect();
        if p.len() == 3 {
            o.extend(wax(cfg, &p, 0.32));
        }
    }
    for (s, h, r, lit) in [(1.0, 1.1, 0.95, false), (-1.0, 1.9, 0.85, true)] {
        let c = t.p(s * 5.0, 0.15, 9.6);
        o.extend(candle(cfg, c, r, h, lit, if lit { 2 } else { 3 }));
        let sh = t.p(s * 4.3, 0.1, 8.0);
        for (x, y, z) in [(0.55, -0.9, 0.35), (1.0, -0.35, 0.1), (0.75, 0.75, 0.3)] {
            let to = v(s * x, y, z).unit();
            let p: Vec<V3> = [0.25, 0.6, 1.0].iter().filter_map(|&u| onto(sh, mix((c - sh).unit(), to, u))).collect();
            if p.len() == 3 {
                o.extend(wax(cfg, &p, 0.32));
            }
        }
    }
    // on the step
    for (i, (x, y, r, h, lit)) in [(8.0, -3.6, 0.95, 3.6, true), (9.0, -1.5, 0.85, 1.7, false), (-7.4, -4.2, 0.95, 2.2, true), (-8.9, -2.3, 0.85, 4.4, true), (-7.0, -2.0, 0.75, 1.1, false)].into_iter().enumerate() {
        o.extend(candle(cfg, on(x, y, -0.05), r, h, lit, 10 + i as u64));
    }
    // wax over the edge of the step
    o.extend(wax(cfg, &[on(-7.4, -4.6, 0.1), on(-7.2, FRONT + 0.1, 0.05), on(-7.15, FRONT - 0.15, -1.3)], 0.36));
    o
}

/// Offering bowl with bread and fruit, and the mouse at it.
fn offering(cfg: &Cfg) -> Vec<Op> {
    let c = |z: f64| at(0.0, FRONT - 2.35, z);
    let mut o = vec![
        add(Disc(c(0.0), c(0.55), 0.95, 0.15), 0.05),
        add(Cone(c(1.0), c(1.55), 1.05, 1.6), 0.2),
        sub(Disc(c(1.75), c(6.0), 4.0, 0.05), 0.05),
        add(hoop(c(1.65), UP, 1.52, cfg.pick(0.28, 0.42)), 0.04),
        add(Ellipsoid(c(1.55), v(1.35, 1.35, 0.5), rot(0.0, 0.0, 0.0)), 0.05),
    ];
    let m = Local(c(1.75) + v(0.1, 0.1, 0.0), rot(0.0, 0.0, -28.0), 0.95);
    o.extend(mouse(cfg, &m, &[[0.0, 0.8, 0.3], [0.7, 1.3, 0.15], [1.45, 0.9, -0.3], [1.75, 0.1, -1.0]]));
    for (x, y) in [(-0.95, -0.35), (0.75, -0.8)] {
        o.push(add(Sphere(c(1.95) + v(x, y, 0.0), cfg.pick(0.5, 0.58)), 0.04));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (big, small) = (Noise2::new(3.0, 1779), Noise2::new(0.9, 9));
    let floor = move |x: f64, y: f64| 0.22 + 0.16 * big.at(x, y) + 0.09 * small.at(x, y);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.0, floor)];
    // the bowl first: its hollow would cut into the braids
    ops.extend(offering(cfg));
    ops.extend(step(cfg));
    ops.extend(greathammer(cfg));
    ops.extend(cuirass(cfg));
    ops.extend(legs(cfg));
    ops.extend(cloak(cfg));
    ops.extend(sleeves(cfg));
    ops.extend(head(cfg));
    ops.extend(beard(cfg));
    for (_, a) in arms(cfg) {
        ops.extend(a.hand);
    }
    ops.extend(candles(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}
