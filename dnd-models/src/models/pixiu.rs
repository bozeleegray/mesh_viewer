//! Pixiu, Medium, 25 mm base: the winged guardian beast of Chinese legend, with the head of a Chinese dragon on
//! the body of a lion, protruding eyes, sharp teeth, deer-like antlers (one on the male, the tianlu, who goes
//! out into the world to search for gold; two on the female, the bixie) and a split tail hanging low over its
//! rear. It has a voracious appetite for gold, silver and jewels alone, and brings its master money in its mouth.
//! Stone pixiu guarded the tombs of Han emperors. This is a tianlu guarding a tomb hoard, in the pose of the
//! Han tomb statues: chest thrust out, haunches low, neck arched and head raised, a cash coin in its jaws, one
//! forepaw planted on a silver ingot on top of a heap of coins.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, modulo, rot, v};
use crate::kits::limbs::FlatCone;
use crate::kits::prims::Disc;
use crate::kits::{bones, quadruped, wolf};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Prim, Sphere, add, ops_bounds, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const HEAD_S: f64 = 1.22;
/// Flat-ended cylinder.
fn cyl(a: V3, b: V3, r: f64) -> Disc {
    Disc((a + b) / 2.0, (b - a).unit(), r, (b - a).len() / 2.0, 0.0)
}
/// A boat-shaped silver ingot: a hull with upturned ends and a domed centre.
fn ingot(ops: &mut Vec<Op>, c: V3, a: f64, k: f64) {
    let i_r = rot(0.0, 0.0, a);
    ops.push(add(Ellipsoid(c, v(1.25, 0.75, 0.48) * k, i_r), 0.0));
    for e in [-1.0, 1.0] {
        ops.push(add(
            Ellipsoid(c + i_r * v(e * 1.0, 0.0, 0.42) * k, v(0.42, 0.66, 0.34) * k, i_r * rot(0.0, -e * 30.0, 0.0)),
            0.25 * k,
        ));
    }
    ops.push(add(Ellipsoid(c + v(0.0, 0.0, 0.48) * k, v(0.48, 0.44, 0.42) * k, M3::ID), 0.15 * k));
}

/// A cash coin lying on face c (normal R z), on resin with its square hole.
fn coin(ops: &mut Vec<Op>, c: V3, rr: M3, r: f64, t: f64, hole: bool) {
    let ax = rr.0[2];
    ops.push(add(cyl(c, c + ax * t, r), 0.03));
    if hole {
        let e = r * 0.24;
        ops.push(sub(Cuboid(c + ax * t * 0.5, v(e, e, t + 0.3), 0.03, rr), 0.02));
    }
}

/// A raised curl laid on the surface of field f, round `centre`, seen along `out`.
fn spiral(f: &mut Field, centre: V3, out: V3, r: f64, width: f64, turns: f64, start: f64, hand: f64) {
    let out = out.unit();
    let u = out.cross(UP).unit();
    let vv = u.cross(out);
    let mut pts = Vec::new();
    for q in linspace(0.0, 1.0, 26) {
        let a = start + hand * turns * 2.0 * PI * q;
        let rad = r * (1.0 - 0.82 * q);
        let p = centre + (u * a.cos() + vv * a.sin()) * rad;
        pts.push(f.surface_point(p, out, 5.0).map(|s| s - out * width * 0.25));
    }
    for w in pts.windows(2) {
        let [Some(a), Some(b)] = *w else { continue };
        if (a - b).len() < r {
            f.add(Cone(a, b, width, width), 0.08);
        }
    }
}

/// A Chinese dragon's head (local -Y forward, +X the figure's left) with a coin in its jaws.
/// Returns (body ops, detail ops).
fn head_ops(cfg: &Cfg, c: V3, rrr: M3, s: f64, jaw_open: f64) -> (Vec<Op>, Vec<Op>) {
    let cc = c;
    let pp = |q: V3| cc + rrr * q * s;
    let ee = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(pp(q), rad * s, rr.map_or(rrr, |rr| rrr * rr));
    let (mut body, mut det) = (Vec::new(), Vec::new());
    // cranium forehead long snout broad end of the snout
    body.push(add(ee(v(0.0, 0.3, 0.15), v(1.1, 1.3, 1.0), None), 0.0));
    body.push(add(ee(v(0.0, -0.6, 0.45), v(0.95, 0.8, 0.6), None), 0.35 * s));
    body.push(add(ee(v(0.0, -1.75, -0.05), v(0.7, 1.3, 0.48), None), 0.3 * s));
    body.push(add(ee(v(0.0, -2.75, 0.08), v(0.76, 0.55, 0.5), None), 0.25 * s));
    for sx in [-1.0, 1.0] {
        body.push(add(ee(v(sx * 0.85, -0.45, -0.32), v(0.55, 0.85, 0.6), None), 0.35 * s)); // cheeks
    }
    body.push(sub(ee(v(0.0, -2.0, -0.72), v(0.9, 1.6, 0.34), Some(rot(jaw_open * 0.45, 0.0, 0.0))), 0.08 * s)); // gape
    let piv = v(0.0, -0.25, -0.6);
    let rj0 = rot(jaw_open, 0.0, 0.0);
    let jt = |q: V3| cc + rrr * (piv + rj0 * (q - piv)) * s;
    let rj = rrr * rj0;
    body.push(add(Ellipsoid(jt(v(0.0, -1.5, -0.9)), v(0.66, 1.3, 0.3) * s, rj), 0.2 * s)); // lower jaw
    body.push(add(Ellipsoid(jt(v(0.0, -2.55, -0.86)), v(0.46, 0.4, 0.3) * s, rj), 0.2 * s)); // chin
    body.push(add(Ellipsoid(jt(v(0.0, -1.7, -0.68)), v(0.36, 0.95, 0.16) * s, rj), 0.06 * s)); // tongue
    for sx in [-1.0, 1.0] {
        det.push(add(Sphere(pp(v(sx * 0.36, -3.02, 0.3)), 0.31 * s), 0.08 * s)); // flared nostrils
        det.push(sub(Sphere(pp(v(sx * 0.4, -3.32, 0.3)), 0.13 * s), 0.03 * s));
        // protruding eyes under heavy brows that curl up at the outer end
        let ec = v(sx * 0.74, -1.02, 0.46);
        det.push(sub(Sphere(pp(ec + v(0.0, -0.05, 0.0)), 0.54 * s), 0.08 * s)); // socket
        det.push(add(Sphere(pp(ec), 0.42 * s), 0.02 * s)); // eyeball
        if !cfg.fdm {
            det.push(sub(Sphere(pp(ec + v(sx * 0.17, -0.42, 0.0)), 0.12 * s), 0.02 * s)); // pupil
        }
        det.extend(bones::bezier_tube(
            pp(v(sx * 0.18, -1.35, 0.9)),
            pp(v(sx * 0.8, -1.35, 1.25)),
            pp(v(sx * 1.3, -0.55, 0.98)),
            cfg.r_feature(0.25 * s),
            cfg.r_feature(0.2 * s),
            8,
            0.06 * s,
        ));
        det.push(add(Sphere(pp(v(sx * 1.3, -0.45, 1.12)), cfg.r_feature(0.24 * s)), 0.05 * s));
        // fangs and rows of pointed teeth
        det.push(add(
            Cone(pp(v(sx * 0.55, -2.8, -0.3)), pp(v(sx * 0.56, -2.82, -1.2)), cfg.r_feature(0.24 * s), cfg.tip(0.1 * s)),
            0.03 * s,
        ));
        det.push(add(
            Cone(jt(v(sx * 0.46, -2.55, -0.8)), jt(v(sx * 0.5, -2.62, -0.2)), cfg.r_feature(0.23 * s), cfg.tip(0.1 * s)),
            0.03 * s,
        ));
        for k in 0..4 {
            let yk = -2.25 + 0.42 * k as f64;
            det.push(add(
                Cone(pp(v(sx * 0.62, yk, -0.36)), pp(v(sx * 0.62, yk, -0.74)), cfg.r_feature(0.19 * s), cfg.tip(0.09 * s)),
                0.02 * s,
            ));
            det.push(add(
                Cone(
                    jt(v(sx * 0.54, yk + 0.2, -0.82)),
                    jt(v(sx * 0.55, yk + 0.2, -0.46)),
                    cfg.r_feature(0.18 * s),
                    cfg.tip(0.09 * s),
                ),
                0.02 * s,
            ));
        }
        // lip line
        det.extend(bones::bezier_tube(
            pp(v(sx * 0.72, -2.95, -0.22)),
            pp(v(sx * 0.85, -1.7, -0.45)),
            pp(v(sx * 1.05, -0.5, -0.45)),
            cfg.r_feature(0.2 * s),
            cfg.r_feature(0.18 * s),
            8,
            0.06 * s,
        ));
        // long whiskers sweeping out and back, curled at the tip
        let (w0, w1, w2) = (pp(v(sx * 0.68, -2.75, 0.02)), pp(v(sx * 2.0, -2.5, 0.25)), pp(v(sx * 2.05, -1.0, -0.55)));
        det.extend(bones::bezier_tube(w0, w1, w2, cfg.r_feature(0.2 * s), cfg.r_feature(0.16 * s), 10, 0.04 * s));
        det.extend(bones::bezier_tube(
            w2,
            pp(v(sx * 2.05, -0.55, -0.95)),
            pp(v(sx * 1.7, -0.85, -0.75)),
            cfg.r_feature(0.16 * s),
            cfg.r_feature(0.15 * s),
            6,
            0.04 * s,
        ));
        // small pointed ears laid back
        let (b0, tip) = (pp(v(sx * 0.85, 0.45, 0.6)), pp(v(sx * 1.95, 1.15, 1.15)));
        let opening = rrr * v(sx * 0.4, -0.7, 0.5).unit();
        det.push(add(
            FlatCone::new(b0, tip, 0.48 * s, cfg.r_feature(0.2 * s), cfg.pick(0.6, 1.1), opening.cross(tip - b0)).rounded(0.2),
            0.15 * s,
        ));
    }
    // beard: three curling locks under the chin
    for [x, ln] in [[-0.38, 0.8], [0.0, 1.15], [0.38, 0.8]] {
        det.extend(bones::bezier_tube(
            jt(v(x, -2.25, -1.0)),
            jt(v(x * 1.6, -2.3, -1.4 - ln * 0.6)),
            jt(v(x * 1.8, -1.4, -1.35 - ln * 0.55)),
            0.24 * s,
            cfg.r_feature(0.14 * s),
            8,
            0.08 * s,
        ));
    }
    // the coin, held upright between the front fangs
    let c_r = rrr * rot(90.0, 0.0, 0.0); // face forward
    coin(&mut det, pp(v(0.0, -2.98, -0.82)), c_r, 0.66 * s, cfg.pick(0.7, 0.95), !cfg.fdm);
    (body, det)
}

/// The single branching antler of a tianlu, from the crown, with a ridged burr at the root.
fn antler_ops(cfg: &Cfg, c: V3, rr: M3, s: f64) -> Vec<Op> {
    let cc = c;
    let pp = |q: V3| cc + rr * q * s;
    let (a0, a1, a2) = (pp(v(0.0, -0.15, 0.95)), pp(v(0.0, 0.0, 3.0)), pp(v(0.0, 1.75, 3.55)));
    let mut ops = bones::bezier_tube(a0, a1, a2, 0.4 * s, cfg.r_feature(0.22 * s), 14, 0.1 * s);
    for i in 0..7 {
        let a = 2.0 * PI * i as f64 / 7.0;
        ops.push(add(Sphere(pp(v(0.4 * a.cos(), -0.15 + 0.4 * a.sin(), 1.2)), cfg.r_feature(0.16 * s)), 0.05 * s));
    }
    let q = |t: f64| a0 * (1.0 - t).powi(2) + a1 * (2.0 * (1.0 - t) * t) + a2 * (t * t);
    for (t, mid, end) in [(0.3, v(0.0, -0.85, 0.2), v(0.0, -1.05, 1.15)), (0.62, v(0.0, -0.35, 0.55), v(0.0, -0.3, 1.3))] {
        let b = q(t);
        ops.extend(bones::bezier_tube(
            b,
            b + rr * mid * s,
            b + rr * end * s,
            cfg.r_feature(0.27 * s),
            cfg.r_feature(0.17 * s),
            8,
            0.06 * s,
        ));
    }
    ops
}

/// One wing swept up and back from the shoulder: a thick curled leading edge and three rows of
/// feathers lying in a plane that leans outward.
fn wing_ops(cfg: &Cfg, sx: f64, root: V3) -> Vec<Op> {
    let root = root;
    let xx = |x: f64, y: f64, z: f64| root + v(sx * x, y, z);
    let lead = vec![xx(0.0, 0.0, 0.0), xx(1.6, 0.3, 2.8), xx(2.7, 3.2, 4.2)];
    let q = |t: f64| lead[0] * (1.0 - t).powi(2) + lead[1] * (2.0 * (1.0 - t) * t) + lead[2] * (t * t);
    let mut ops = bones::bezier_tube(lead[0], lead[1], lead[2], 0.66, cfg.r_feature(0.3), 14, 0.15);
    let th = cfg.pick(0.78, 1.15);
    let nrm = v(sx * 1.0, -0.3, -0.35).unit();
    // long flight feathers, then shorter coverts over them, each row standing a little proud of the last
    for (row, (n, ln, w, off)) in [(8, 4.3, 0.64, 0.0), (7, 2.6, 0.62, 0.24), (6, 1.35, 0.56, 0.46)].into_iter().enumerate() {
        for i in 0..n {
            let t = 0.08 + 0.9 * i as f64 / (n as f64 - 1.0);
            let b = q(t) + nrm * off;
            let d = v(sx * (0.1 + 0.25 * t), 0.55 + 0.45 * t, -0.95 + 1.25 * t);
            let d = (d - nrm * d.dot(nrm)).unit();
            let ll = ln * (0.72 + 0.4 * (PI * (t * 0.85 + 0.1).min(1.0)).sin());
            let side = nrm.cross(d);
            ops.push(add(FlatCone::new(b - d * 0.15, b + d * ll, w, cfg.r_feature(0.4), th, side).rounded(0.18), 0.03));
            if !cfg.fdm && row == 0 {
                // quill down each flight feather
                ops.push(add(Cone(b + nrm * th * 0.5, b + d * ll * 0.85 + nrm * th * 0.5, 0.12, 0.1), 0.03));
            }
        }
    }
    // the whorl at the wing's root
    let u = nrm.cross(UP).unit();
    let vv = u.cross(nrm);
    let c = q(0.12) + nrm * 0.65;
    let pts = linspace(0.0, 9.0, 22).map(|a| c + (u * a.cos() + vv * a.sin()) * 0.95 * (1.0 - a / 12.0)).collect::<Vec<_>>();
    for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
        ops.push(add(Cone(a, b, cfg.r_feature(0.24), cfg.r_feature(0.24)), 0.05));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 8888;
    let diam = 25.0;
    let (_, hhh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.082, 0.09));
    let g = hhh + 0.15;
    let vv = |x: f64, y: f64, z: f64| v(x, y, g + z);
    // torso: thrust-out chest, slim loin, haunches low
    // ribcage chest loin rump
    let mut ops = vec![
        add(Ellipsoid(vv(0.0, -1.6, 6.9), v(2.15, 2.6, 2.6), rot(-24.0, 0.0, 0.0)), 0.0),
        add(Ellipsoid(vv(0.0, -3.0, 6.6), v(1.85, 1.6, 2.2), rot(-15.0, 0.0, 0.0)), 0.8),
        add(Ellipsoid(vv(0.0, 1.2, 6.4), v(1.45, 2.4, 1.6), rot(-18.0, 0.0, 0.0)), 0.9),
        add(Ellipsoid(vv(0.0, 3.9, 5.6), v(1.9, 2.0, 1.9), M3::ID), 0.9),
    ];
    let [lf, lh, rf, rh] = [
        [v(1.75, -2.8, 7.0), v(2.4, -3.0, 4.4), v(2.2, -5.3, 4.4), v(2.2, -5.9, 3.65)],
        [v(1.6, 3.9, 5.8), v(2.55, 2.8, 3.4), v(2.3, 6.8, 1.8), v(2.3, 6.1, 0.75)],
        [v(-1.75, -2.5, 6.8), v(-2.2, -1.7, 4.0), v(-2.15, -3.6, 1.6), v(-2.15, -4.1, 0.75)],
        [v(-1.6, 3.9, 5.8), v(-2.55, 1.6, 3.5), v(-2.3, 5.4, 1.9), v(-2.3, 4.6, 0.75)],
    ]
    .map(|leg| leg.map(|p| vv(p[0], p[1], p[2])));
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(vv(sx * 1.55, -2.1, 7.2), v(0.95, 1.35, 1.9), rot(12.0, sx * 8.0, 0.0)), 0.7));
        ops.push(add(Ellipsoid(vv(sx * 1.55, 3.6, 5.0), v(1.15, 2.0, 2.1), rot(30.0, 0.0, 0.0)), 0.7));
    }
    for jt in [rf, lf] {
        ops.extend(quadruped::foreleg(cfg, &jt));
        ops.push(add(Cone(jt[0], jt[1], 1.15, 0.9), 0.45));
        ops.push(add(Cone(jt[1], jt[2], 0.95, 0.74), 0.35));
        ops.push(add(Cone(jt[2], jt[3], 0.72, 0.72), 0.2));
    }
    for jt in [lh, rh] {
        ops.extend(quadruped::hindleg(cfg, &jt));
        ops.push(add(quadruped::seg_ell(jt[0], jt[1], 0.55, v(1.1, 1.25, 1.75), V3::default(), v(0.0, -1.0, 0.0)), 0.55));
        ops.push(add(Cone(jt[2], jt[3], 0.68, 0.66), 0.25));
    }
    // neck arched up from the chest
    let neck = vec![vv(0.0, -2.6, 7.9), vv(0.0, -5.0, 9.8), vv(0.0, -4.5, 11.8)];
    ops.extend(bones::bezier_tube(neck[0], neck[1], neck[2], 1.75, 1.0, 10, 0.5));
    // head, raised and turned a little to its left
    let hc = vv(0.15, -5.0, 12.4);
    let h_r = rot(-2.0, 0.0, 17.0);
    let (hb, hd) = head_ops(cfg, hc, h_r, HEAD_S, 26.0);
    let mut paw_det = Vec::new();
    for (leg, front, ff, uu, side, sc) in [
        (rf, true, v(-0.1, -1.0, 0.0), UP, -1.0, 1.25),
        (rh, false, v(-0.1, -1.0, 0.0), UP, -1.0, 1.15),
        (lh, false, v(0.1, -1.0, 0.0), UP, 1.0, 1.15),
        (lf, true, v(0.05, -1.0, -0.2), v(0.0, -0.2, 1.0), 1.0, 1.2),
    ] {
        let c = leg[3] + v(0.0, -0.2, -0.85);
        let (b, d) = wolf::paw_ops(cfg, c, ff, uu, sc, front, side, false);
        ops.extend(b);
        paw_det.extend(d);
    }
    let mut extra = antler_ops(cfg, hc, h_r, HEAD_S);
    extra.extend([-1.0, 1.0].into_iter().flat_map(|sx| wing_ops(cfg, sx, vv(sx * 1.35, -1.8, 8.3))));
    // room for the mane and the tail as well
    let room = [ops_bounds(&ops), ops_bounds(&extra), Sphere(hc, 4.8 * HEAD_S).bbox(), Sphere(vv(0.0, 8.0, 2.0), 4.0).bbox()];
    let (lo, hi) = room.into_iter().fold(room[0], |a, b| (a.0.min(b.0), a.1.max(b.1)));
    let mut f = Field::new(lo - V3::splat(1.4), hi + V3::splat(1.4), h);
    f.apply_ops(&ops); // scales over flanks and thighs
    let sz = cfg.pick(1.05, 1.3);
    f.ripple(0.5, |p| {
        if p[2] <= g + 2.6 || p[1] <= -2.6 || p[1] >= 5.6 {
            return 0.0;
        }
        let ang = p[0].abs().atan2(p[2] - (g + 5.8)) * 2.4 / sz; // round the body from the spine
        let row = ang.floor();
        let u = modulo(p[1] / sz + 0.5 * modulo(row, 2.0), 1.0) - 0.5;
        let lap = (ang - row - (1.0 - 3.2 * u * u) * 0.45).clamp(-0.5, 0.5); // distance to the scalloped edge
        let groove = (-(lap / 0.14).powi(2)).exp();
        let fade =
            (p[1] + 2.6).clamp(0.0, 1.0) * ((5.6 - p[1]) / 0.8).clamp(0.0, 1.0) * ((p[2] - (g + 2.6)) / 0.8).clamp(0.0, 1.0);
        cfg.pick(0.13, 0.16) * groove * fade
    });
    // short coat ripple elsewhere
    let coat = Noise3::new(1.3, seed);
    f.ripple(0.4, |p| 0.025 * coat.at(p));
    // throat and chest plates: grooves across the front of the neck and chest
    let bez = |t: f64| neck[0] * (1.0 - t).powi(2) + neck[1] * (2.0 * (1.0 - t) * t) + neck[2] * (t * t);
    let path = [
        vec![vv(0.0, -2.6, 4.4), vv(0.0, -3.6, 5.3), vv(0.0, -4.1, 6.4), vv(0.0, -4.3, 7.6)],
        [0.4, 0.55, 0.7, 0.85].into_iter().map(|t| bez(t)).collect::<Vec<_>>(),
    ]
    .concat();
    for p in path.iter().copied() {
        let mut pts = Vec::new();
        for a in linspace(-55.0, 55.0, 11) {
            let d = v(a.to_radians().sin(), -a.to_radians().cos(), -0.15);
            let s = f.surface_point(v(0.0, p[1] + 0.9, p[2] + 0.15 * a.abs() / 55.0), d.unit(), 5.0);
            pts.push(s.filter(|s| s[0].abs() < 1.75));
        }
        for w in pts.windows(2) {
            let [Some(a), Some(b)] = *w else { continue };
            if (a - b).len() < 1.2 {
                f.sub(Cone(a, b, 0.13, 0.13), 0.08);
            }
        }
    }
    // raised curls on shoulders and hips
    for sx in [-1.0, 1.0] {
        let out = v(sx, -0.1, 0.05);
        spiral(&mut f, vv(0.0, -1.9, 6.6), out, 1.25, cfg.r_feature(0.22), 1.6, PI / 2.0, sx);
        spiral(&mut f, vv(0.0, 3.7, 5.1), out, 1.35, cfg.r_feature(0.22), 1.6, -PI / 2.0, -sx);
    }
    // spine ridge from the back of the neck to the root of the tail
    for k in 0..11 {
        let y = -1.2 + 0.6 * k as f64;
        let Some(s) = f.surface_point(vv(0.0, y, 6.0), UP, 8.0) else { continue };
        let ll = 0.8 - 0.025 * k as f64;
        f.add(
            FlatCone::new(
                s + v(0.0, -0.05, -0.3),
                s + v(0.0, 0.55, ll),
                0.42,
                cfg.r_feature(0.18),
                cfg.pick(0.6, 1.0),
                v(0.0, 1.0, -0.4),
            )
            .rounded(0.15),
            0.08,
        );
    }
    f.apply_each(&paw_det);
    f.apply_each(&hb);
    // mane: separate curled locks in two ranks behind the jaws, lying back down the neck
    let pp = |q: V3| hc + h_r * q * HEAD_S;
    let mut lrng = Rng::new(seed);
    let ranks: [(&[f64], f64, f64, f64, f64); 2] = [
        (&[-150.0, -112.0, -74.0, -38.0, 38.0, 74.0, 112.0, 150.0], 0.55, 0.95, 2.0, 0.42),
        (&[-128.0, -90.0, -52.0, 52.0, 90.0, 128.0], 1.2, 0.75, 1.8, 0.4),
    ];
    for (turns, yy, rad, ln, r0) in ranks {
        for &a in turns {
            let (ca, sa) = (a.to_radians().cos(), a.to_radians().sin()); // a: from the crown round the sides
            let b = pp(v(rad * sa, yy, rad * ca));
            let m = pp(v(sa * (rad + 0.95), yy + 0.9, ca * (rad + 0.55) - 0.45));
            let e = pp(v(sa * (rad + 0.6), yy + ln, ca * (rad + 0.75) - 0.4 + lrng.uniform(-0.15, 0.15)));
            f.apply_each(&bones::bezier_tube(b, m, e, r0 * HEAD_S, cfg.r_feature(0.3), 10, 0.12));
            let curl = e + (e - m) * 0.22 + h_r * v(sa * 0.3, -0.25, ca * 0.45);
            f.apply_each(&bones::bezier_tube(e, e + (e - m) * 0.45, curl, cfg.r_feature(0.3), cfg.r_feature(0.28), 6, 0.05));
        }
    }
    f.apply_each(&hd);
    f.apply_each(&antler_ops(cfg, hc, h_r, HEAD_S));
    // wings
    for sx in [-1.0, 1.0] {
        let root = vv(sx * 1.35, -1.8, 8.3);
        f.apply_each(&wing_ops(cfg, sx, root));
        f.add(Ellipsoid(root + v(sx * 0.1, 0.1, -0.15), v(0.75, 1.15, 0.75), rot(30.0, 0.0, 0.0)), 0.45);
    }
    // tail: hanging from the rump, split into two curled tufts resting on the floor
    let fork = vv(0.0, 7.4, 3.0);
    f.apply_each(&bones::bezier_tube(vv(0.0, 5.3, 6.2), vv(0.0, 7.9, 6.0), fork, 0.62, 0.48, 14, 0.2));
    for sx in [-1.0, 1.0] {
        let e = vv(sx * 1.9, 8.1, 0.45);
        f.apply_each(&bones::bezier_tube(fork, vv(sx * 0.6, 7.6, 0.9), e, 0.5, cfg.r_feature(0.34), 10, 0.15));
        // tuft: three flame locks curling off the end
        for (dx, dy, z) in [(1.7, -0.2, 0.55), (1.4, 0.9, 1.0), (0.5, 1.35, 0.4)] {
            let m = e + v(sx * dx * 0.7, dy * 0.9, 0.0);
            let tip = e + v(sx * dx * 0.75, dy * 0.8, z + 0.5);
            f.apply_each(&bones::bezier_tube(e, m + v(sx * 0.3, 0.2, 0.0), tip, cfg.r_haft(0.45), cfg.r_feature(0.18), 9, 0.12));
        }
    }
    f.floor(hhh - 0.6);
    let m_body = f.to_solid()?;
    // the hoard
    let lf = lf[3];
    let heap = v(lf[0], lf[1] - 0.7, hhh);
    let under = lf[2] - 0.85; // sole of the raised paw
    let mut gops = vec![add(Ellipsoid(heap, v(2.5, 2.3, under - hhh - 0.85), M3::ID), 0.0)];
    let mut rng = Rng::new(seed + 5);
    let hh = under - hhh - 0.85; // height of the heap under its coins
    for (n, r, zf) in [(11, 0.9, 0.3), (7, 0.62, 0.72), (3, 0.3, 0.95)] {
        // three rings of coins bedded in the heap
        for i in 0..n {
            let a = 2.0 * PI * i as f64 / n as f64 + rng.uniform(-0.2, 0.2);
            let (x, y) = (2.45 * r * a.cos(), 2.25 * r * a.sin());
            let tilt = rot(-a.sin() * 40.0 * r, a.cos() * 40.0 * r, rng.uniform(0.0, 90.0));
            let c = heap + v(x, y, hh * zf - 0.2);
            gops.push(add(cyl(c, c + tilt * v(0.0, 0.0, 0.62), 0.78), 0.03));
            if !cfg.fdm {
                // raised square and rim of the coin's face
                let top = c + tilt * v(0.0, 0.0, 0.62);
                gops.push(add(Cuboid(top, v(0.24, 0.24, 0.13), 0.04, tilt), 0.02));
                gops.push(sub(Cuboid(top, v(0.1, 0.1, 0.3), 0.02, tilt), 0.02));
            }
        }
    }
    ingot(&mut gops, v(heap[0], lf[1] - 0.2, under - 0.6), 10.0, 1.3);
    ingot(&mut gops, v(-5.4, -6.2, hhh + 0.45), 38.0, 1.0);
    ingot(&mut gops, v(7.3, 1.2, hhh + 0.45), -65.0, 0.9);
    for (cx, cy, n) in [(6.4, -5.8, 5), (7.6, -4.0, 3), (-7.6, 1.0, 4)] {
        // stacks
        for j in 0..n {
            coin(&mut gops,
                v(cx + rng.uniform(-0.12, 0.12), cy + rng.uniform(-0.12, 0.12), hhh + j as f64 * cfg.pick(0.56, 0.7)),
                rot(0.0, 0.0, rng.uniform(0.0, 90.0)),
                0.85,
                cfg.pick(0.55, 0.7),
                j == n - 1 && !cfg.fdm,
            );
        }
    }
    for (x, y, a) in [
        (-3.0, -8.8, 20.0),
        (-1.6, -9.4, 65.0),
        (0.2, -8.3, 5.0),
        (-7.0, -3.6, 40.0),
        (5.0, 6.6, 75.0),
        (8.6, -1.6, 12.0),
        (-6.6, 5.6, 30.0),
        (4.4, -9.0, 50.0),
    ] {
        coin(&mut gops,
            v(x, y, hhh - 0.02),
            rot(rng.uniform(-7.0, 7.0), rng.uniform(-7.0, 7.0), a),
            0.85,
            cfg.pick(0.55, 0.7),
            !cfg.fdm,
        );
    }
    let bi = v(-6.0, 3.3, hhh + 0.15); // jade bi disc with its grain pattern
    gops.push(add(cyl(bi, bi + v(0.0, 0.0, 0.55), 1.7), 0.05));
    gops.push(sub(cyl(bi - v(0.0, 0.0, 0.5), bi + v(0.0, 0.0, 1.2), 0.55), 0.05));
    for (n, r) in [(7, 0.95), (12, 1.35)] {
        for i in 0..n {
            let a = 2.0 * PI * i as f64 / n as f64;
            gops.push(add(Sphere(bi + v(r * a.cos(), r * a.sin(), 0.55), cfg.r_feature(0.3)), 0.03));
        }
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.07), 0.6);
    gf.floor(hhh - 0.6);
    gf.within(r_top - 0.3);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    let m = base.union(&gf.to_solid()?).union(&m_body);
    let m = largest(m);
    figure(m, &[("top", g + 9.2 - hhh)])
}
