//! Cylinders, rings and rope of a local frame (`detailed/beacon_keeper.py`) and a planked round shield
//! (`detailed/human_fighter.py`), books and scrolls (`detailed/arcanaloth.py`).
use crate::Cfg;
use crate::geom::{M3, UP, V3, basis, linspace, rot, v};
use crate::kits::biped;
use crate::kits::prims::{Disc, Inter, Plane, round_edge};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, add, rod, sub};

/// Upright (tapered) cylinder in the local frame k, sizes in local units; `round` rounds its edges.
pub fn cyl(k: &Local, z0: f64, z1: f64, r0: f64, r1: f64, round: f64) -> impl Prim + 'static {
    let k = *k;
    let e = V3::splat((r0.max(r1) + (z1 - z0).abs()) * k.s);
    let mid = k.p(UP * ((z0 + z1) / 2.0));
    let at = move |p: V3| {
        let q = k.r.inv(p - k.c) / k.s;
        let t = ((q[2] - z0) / (z1 - z0)).clamp(0.0, 1.0);
        let a = q[0].hypot(q[1]) - (r0 + (r1 - r0) * t) + round;
        let b = (q[2] - (z0 + z1) / 2.0).abs() - (z1 - z0).abs() / 2.0 + round;
        round_edge(a, b, round) * k.s
    };
    Func(at, mid - e, mid + e)
}

/// Ring round the local z axis, stretched by `sq` along y; twist > 0 lays that many turns of three-strand rope on it,
/// `amp` deep.
pub fn ring(k: &Local, z: f64, major: f64, r: f64, twist: f64, amp: f64, sq: f64) -> impl Prim + 'static {
    let k = *k;
    let e = V3::splat((major + r + amp) * k.s * sq.max(1.0));
    let at = move |p: V3| {
        let q = k.r.inv(p - k.c) / k.s;
        let (a, b) = (q[0].hypot(q[1] / sq) - major, q[2] - z);
        let d = a.hypot(b) - r;
        let strands = if twist > 0.0 { amp * (3.0 * b.atan2(a) + twist * q[1].atan2(q[0])).cos() } else { 0.0 };
        (d - strands) * k.s * if twist > 0.0 { 0.85 } else { 1.0 }
    };
    let p = k.p(UP * z);
    Func(at, p - e, p + e)
}

/// Planked round shield: iron rim with nails, two notches, domed boss on a riveted flange.
pub fn shield(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3, up_hint: V3, seed: u64) {
    let nrm = nrm.unit();
    let m = basis(nrm, up_hint);
    let (a_, b_) = (m.0[0], m.0[1]);
    let (rs, t) = (4.7, cfg.pick(0.85, 1.2));
    f.add(Disc(c, nrm, rs, t / 2.0, 0.2), 0.0);
    let front = c + nrm * t / 2.0;
    let w = |x: f64, y: f64, z: f64| front + a_ * x + b_ * y + nrm * z;
    let mut rng = Rng::new(seed);
    if !cfg.fdm {
        // plank seams, with a little grain between them
        for x in linspace(-3.6, 3.6, 9) {
            let hl = (rs * rs - x * x).max(0.0).sqrt() - 0.35;
            f.sub(rod(w(x, -hl, 0.03), w(x, hl, 0.03), 0.07), 0.03);
            for j in 0..2 {
                let xx = x + 0.3 + 0.3 * (j as f64);
                let hg = (rs * rs - xx * xx).max(0.0).sqrt() - 0.6;
                let y0 = rng.uniform(-hg, 0.0);
                f.sub(rod(w(xx, y0, 0.02), w(xx, y0 + rng.uniform(1.0, 2.2), 0.02), 0.04), 0.02);
            }
        }
    }
    let ring =
        linspace(0.0, 360.0, 46).map(f64::to_radians).map(|a| c + a_ * rs * a.cos() + b_ * rs * a.sin()).collect::<Vec<_>>();
    biped::tube(f, &ring, &[(t * 0.62).max(cfg.r_feature(0.4)); 46], 0.05, false); // iron rim, clenched round the edge
    for a in linspace(5.0, 341.0, 15).map(f64::to_radians) {
        f.add(Sphere(w((rs - 0.45) * a.cos(), (rs - 0.45) * a.sin(), 0.05), cfg.r_feature(0.19)), 0.03);
    }
    // boss: a flange ring with rivets and a dome
    f.add(Disc(w(0.0, 0.0, 0.05), nrm, 1.75, cfg.pick(0.15, 0.3), 0.1), 0.04);
    for a in [45.0_f64, 135.0, 225.0, 315.0].map(f64::to_radians) {
        f.add(Sphere(w(1.4 * a.cos(), 1.4 * a.sin(), 0.2), cfg.r_feature(0.2)), 0.03);
    }
    f.add(Inter(Sphere(w(0.0, 0.0, -0.55), 1.55), Plane(w(0.0, 0.0, 0.1), -nrm), 0.05), 0.08);
    f.add(Ring(w(0.0, 0.0, 0.12), nrm.unit(), 1.38, cfg.r_feature(0.14)), 0.04);
    // notches hacked into the rim
    for a in [62.0_f64, 200.0].map(f64::to_radians) {
        let p0 = c + (a_ * a.cos() + b_ * a.sin()) * (rs + 0.15);
        f.sub(
            Cuboid(
                p0,
                v(0.3, 0.42, t),
                0.05,
                M3([nrm.cross(a_ * a.cos() + b_ * a.sin()).unit(), a_ * a.cos() + b_ * a.sin(), nrm]),
            ),
            0.03,
        );
    }
}

/// Open book in frame B (x across, y up the page, z out of the page); hw page width, hh half height, t thickness.
pub fn open_book(cfg: &Cfg, bb: &Local, hw: f64, hh: f64, t: f64) -> Vec<Op> {
    let mut ops = vec![add(bb.cuboid(v(0.0, 0.0, -0.1), v(0.55, hh + 0.2, 0.45), 0.2, M3::ID), 0.0)];
    for sx in [-1.0, 1.0] {
        let rr = rot(0.0, -sx * 11.0, 0.0);
        let o = rr * v(sx * hw / 2.0, 0.0, 0.0);
        ops.push(add(bb.cuboid(o, v(hw / 2.0 + 0.2, hh + 0.25, cfg.pick(0.36, 0.56)), 0.12, rr), 0.05));
        ops.push(add(bb.cuboid(o + rr * v(0.0, 0.0, 0.3 + t / 2.0), v(hw / 2.0, hh, t / 2.0 + 0.15), 0.12, rr), 0.03));
        ops.push(add(bb.ell(o + rr * v(-sx * hw * 0.12, 0.0, 0.3 + t), v(hw * 0.4, hh * 0.98, 0.32), rr), 0.15));
        for j in 0..5 {
            // lines of writing
            let y = hh * (0.66 - 0.33 * j as f64);
            let x1 = hw * (if j != 4 { 0.78 } else { 0.5 });
            let z = 0.3 + t + 0.28;
            let [a, b] = (if sx > 0.0 { [0.24 * hw, x1] } else { [x1, 0.24 * hw] }).map(|x| rr * v(sx * x, y, z));
            ops.push(sub(bb.cone(a, b, 0.15, 0.15), 0.04));
        }
        for &dz in cfg.choose(&[0.38, 0.72][..], &[]) {
            // page edges
            let [a, b] = [-hh, hh].map(|y| rr * v(sx * (hw + 0.05), y, dz));
            ops.push(sub(bb.cone(a, b, 0.09, 0.09), 0.03));
        }
    }
    ops
}

/// Rolled parchment from a to b, tied and sealed in the middle.
pub fn scroll(cfg: &Cfg, a: V3, b: V3, r: f64) -> Vec<Op> {
    let d = (b - a).unit();
    let mut ops = vec![add(Cone(a, b, r, r), 0.0)];
    for (e, s) in [(a, -1.0), (b, 1.0)] {
        ops.push(sub(Sphere(e + d * s * (r + 0.55), r * 0.95), 0.05));
        ops.push(add(Sphere(e + d * s * r * 0.35, r * 0.42), 0.05));
    }
    let m = (a + b) / 2.0;
    ops.push(add(Ring(m, d.unit(), r + 0.02, cfg.pick(0.22, 0.32)), 0.05));
    ops.push(add(Ellipsoid(m + v(0.0, 0.0, r), v(0.6, 0.6, 0.35), M3::ID), 0.06));
    ops
}

/// Lightning: straight, tapering segments of diamond section that overlap in sharp elbows. flare: width factors at the
/// start and end of every segment; (>1, <1) gives the stepped outline of a drawn thunderbolt.
pub fn bolt(cfg: &Cfg, pts: &[V3], ws: &[f64], flat: V3, thick: f64, flare: [f64; 2]) -> impl Prim + 'static {
    let segs = (1..pts.len()).map(|i| {
        let (a, b, wa, wb) = (pts[i - 1], pts[i], ws[i - 1] * flare[0], ws[i] * flare[1]);
        let d = (b - a).unit();
        let nrm = (flat - d * flat.dot(d)).unit();
        (a - d * wa * 0.45, M3([d, d.cross(nrm), nrm]), (b - a).len() + (wa + wb) * 0.45, wa, wb)
    });
    let segs: Vec<_> = segs.collect();
    let thin = cfg.min_feature() * 0.5;
    let at = move |p: V3| {
        let one = |&(a, m, len, wa, wb): &(V3, M3, f64, f64, f64)| {
            let V3([v, u, h]) = m.inv(p - a);
            let w = wa + (wb - wa) * (v / len).clamp(0.0, 1.0);
            let th = (w * thick).max(thin);
            let k = (u.abs() / w + h.abs() / (th * 1.5) - 1.0).max(h.abs() / th - 1.0) * th * 0.8;
            k.max((-v).max(v - len))
        };
        segs.iter().map(one).fold(f64::MAX, f64::min)
    };
    let m = V3::splat(ws.iter().fold(0.0, |a: f64, &b| a.max(b)) * flare[0].max(flare[1]) * 1.6 + 0.2);
    let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(a, b), &q| (a.min(q), b.max(q)));
    Func(at, lo - m, hi + m)
}
