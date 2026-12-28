//! Old Wizard (#45), Medium, 25 mm base: an elderly wizard mentor, a little stooped, leaning on a tall staff
//! in his right hand with a heavy book tucked under his left arm.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, basis, linspace, v};
use crate::kits::common::mushroom_sized;
use crate::kits::outfit::Tufts;
use crate::kits::place::Union;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::prims::{Diff, Inter, Plane, round_edge};
use crate::kits::wizard::{self, Crystal, Robe};
use crate::kits::{bandit, biped, garb, human, pose};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const CROWN: f64 = 29.6;
fn pose(hh: f64) -> (Pose, f64) {
    let s = 1.1;
    let g = hh - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 0.5, 0.0),
        pelvis_rot: v(4.0, 0.0, 4.0),
        chest_rot: v(12.0, 0.0, -6.0),
        head_rot: v(-9.0, 0.0, 10.0),
        ankle: Sides(v(-1.8, 0.9, za), v(1.7, -0.4, za)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        hand: Sides(v(-4.7, -4.1, hh + 19.2), v(3.2, -4.6, hh + 16.4)),
        elbow_pole: Sides(v(-0.35, 1.0, -0.6), v(0.3, 1.0, -0.5)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.5, hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    let j0 = p.solve();
    let bc = book_centre(&j0);
    p.hand.1 = bc + j0.rc * v(0.35, -0.6, -2.55);
    (p, g)
}

fn book_centre(jt: &Joints) -> V3 {
    jt.chest + jt.rc * (v(4.15, -2.0, -2.4) * jt.s)
}

/// Aged features over the naturalistic head: big hooked nose, bags, crow's feet, forehead
/// wrinkles, bushy eyebrows, sideburns and a drooping moustache. Returns ops.
fn old_face(cfg: &Cfg, jt: &Joints) -> Vec<Op> {
    let pp = |q: V3| jt.on_head(q);
    let (s, rr) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * s, rr);
    // long nose hooked bridge bulbous tip
    let mut ops = vec![
        add(Cone(pp(v(0.0, -2.2, 0.18)), pp(v(0.0, -2.78, -0.78)), 0.24 * s, 0.3 * s), 0.14),
        add(Sphere(pp(v(0.0, -2.47, -0.22)), 0.23 * s), 0.1),
        add(Sphere(pp(v(0.0, -2.78, -0.86)), 0.33 * s), 0.12),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(ee(v(sx * 0.3, -2.5, -0.95), v(0.22, 0.22, 0.18)), 0.08)); // nostril wings
        ops.push(add(ee(v(sx * 0.62, -2.02, -0.4), v(0.36, 0.14, 0.12)), 0.06)); // bags under the eyes
        for a in [-30.0_f64, 25.0] {
            // crow's feet (the kit adds two more)
            let d = v(sx * a.to_radians().cos(), 0.35, a.to_radians().sin());
            let p0 = v(sx * 1.02, -1.88, -0.02);
            ops.push(sub(Cone(pp(p0), pp(p0 + d * 0.5), 0.065 * s, 0.065 * s), 0.04));
        }
        // bushy eyebrows: long tufts sweeping out, up and forward from the brow ridge
        for j in 0..7 {
            let x0 = 0.12 + 0.17 * j as f64;
            let b0 = pp(v(sx * x0, -2.1, 0.4 + 0.03 * j as f64));
            let b1 =
                pp(v(sx * (x0 + 0.55 + 0.07 * j as f64), -2.5 + 0.06 * j as f64, 0.58 + 0.05 * j as f64 + 0.05 * (j % 2) as f64));
            ops.push(add(Cone(b0, b1, cfg.r_feature(0.24 * s), cfg.r_feature(0.1 * s)), 0.06));
        }
        // sideburns from the hair to the beard, in front of the ears
        ops.push(add(ee(v(sx * 1.48, -0.75, -1.05), v(0.42, 0.75, 1.05)), 0.3));
    }
    for z in [0.78, 1.0, 1.22] {
        // forehead wrinkles (just under the hat band)
        let pts = linspace(-0.8, 0.8, 7)
            .map(|x| pp(v(x, -2.0 + 0.2 * x * x, z + 0.05 * (x * 3.2 + z * 4.0).cos())))
            .collect::<Vec<_>>();
        for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
            ops.push(sub(Cone(a, b, 0.065 * s, 0.065 * s), 0.04));
        }
    }
    ops
}

fn moustache_ops(cfg: &Cfg, jt: &Joints) -> [Vec<Op>; 2] {
    let pp = |q: V3| jt.on_head(q);
    let s = jt.hs;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    for sx in [-1.0, 1.0] {
        let pts = vec![
            pp(v(sx * 0.08, -2.74, -1.1)),
            pp(v(sx * 0.58, -2.7, -1.32)),
            pp(v(sx * 0.98, -2.48, -1.75)),
            pp(v(sx * 1.1, -2.28, -2.4)),
        ];
        let rr = vec![0.3 * s, 0.31 * s, 0.25 * s, cfg.r_feature(0.14 * s)];
        for i in 0..3 {
            ops.push(add(Cone(pts[i], pts[i + 1], rr[i], rr[i + 1]), 0.1));
        }
        for &o in &[-0.1, 0.1][..cfg.choose(2, 0)] {
            // strand grooves along each lock
            let g =
                pts[..3].iter().copied().map(|p| p + v(0.0, -0.05, 0.0) + jt.rh * v(0.0, -0.2, o * 2.2) * s).collect::<Vec<_>>();
            for (a, b) in g.windows(2).map(|w| (w[0], w[1])) {
                det.push(sub(Cone(a, b, 0.06 * s, 0.06 * s), 0.03));
            }
        }
    }
    [ops, det]
}

/// Soft drooping brim with a worn rolled edge, a dented, crumpled crown flopping to a hanging tip,
/// a band with a buckle. Returns (ops, tip).
fn hat_ops(cfg: &Cfg, jt: &Joints) -> (Vec<Op>, V3) {
    let pp = |q: V3| jt.on_head(q);
    let (s, rrr) = (jt.hs, jt.rh);
    let up = rrr * v(0.0, 0.0, 1.0);
    let base = pp(v(0.0, 0.3, 1.42));
    let mut ops = Vec::new();
    let (rbb, tb) = (3.55 * s, cfg.pick(0.82, 1.25));
    let (u, vv) = (rrr * v(1.0, 0.0, 0.0), rrr * v(0.0, 1.0, 0.0));
    let rb = cfg.pick(0.42, 0.68);
    let brim = move |p: V3| {
        let (dx, dy, dz) = (p[0] - base[0], p[1] - base[1], p[2] - base[2]);
        let lu = dx * u[0] + dy * u[1] + dz * u[2];
        let lv = dx * vv[0] + dy * vv[1] + dz * vv[2];
        let lz = dx * up[0] + dy * up[1] + dz * up[2];
        let r = (lu * lu + lv * lv).sqrt();
        let th = lu.atan2(-lv);
        let rr = (r - 1.7 * s).max(0.0);
        let droop = (0.17 - 0.1 * th.cos() + 0.05 * (2.0 * th).cos() + 0.04 * (3.0 * th + 0.4).sin()) * rr.powf(1.45);
        let hz = -droop + 0.09 * (5.0 * th + 0.8).sin() * rr;
        let rim = rbb * (1.0 + 0.03 * (5.0 * th + 1.0).sin() + 0.018 * (11.0 * th + 0.3).sin());
        let d_sheet = (lz - hz).abs() / 1.3 - tb / 2.0;
        let d_r = r - rim;
        let q = 0.3 * tb;
        let (q0, q1) = (d_sheet + q, d_r + q);
        let d = (q0.max(0.0).powi(2) + q1.max(0.0).powi(2)).sqrt() + q0.max(q1).min(0.0) - q;
        let bead = ((r - rim + rb * 0.9).powi(2) + ((lz - hz) / 1.2).powi(2)).sqrt() - rb;
        d.min(bead)
    };
    let e = rbb + 2.5;
    ops.push(add(Func(brim, base - V3::splat(e), base + V3::splat(e)), 0.15));
    // crown: a chain of cones, upright, then bending back and to the left and flopping over
    let (mut pts, mut rs) = (Vec::new(), Vec::new());
    let ll = 11.0;
    let r_tip = cfg.pick(0.48, 0.62);
    for t in [0.0, 0.2, 0.4].into_iter().chain(linspace(0.52, 1.0, 9)) {
        let kink = (t - 0.4).max(0.0) / 0.6;
        let bend = rrr * v(2.0 * kink.powf(1.5), 3.6 * kink.powf(1.3) + 0.7 * t, 0.0);
        let sag = -up * 4.6 * kink.powf(2.6);
        pts.push(base + up * (ll * t * (1.0 - 0.25 * kink.powi(2))) + bend + sag);
        rs.push(r_tip + (2.15 * s - r_tip) * (1.0 - t).powf(1.25));
    }
    for i in 0..pts.len() - 1 {
        ops.push(add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), 0.08));
    }
    // creases round the bends (grooves on the inside, a rumple ridge on the outside)
    for (i, j) in [(3, 0.0), (5, 1.0), (7, 0.4), (9, 0.8)] {
        let ax = (pts[i + 1] - pts[i - 1]).unit();
        let mm = basis(ax, up);
        let mut ring = Vec::new();
        for a in linspace(-1.2, 1.2, 7) {
            let dirv = -mm.0[1] * a.cos() + mm.0[0] * a.sin();
            ring.push(pts[i] + ax * 0.14 * (2.0 * a + j).cos() + dirv * rs[i] * 0.97);
        }
        for (aa, b) in ring.windows(2).map(|w| (w[0], w[1])) {
            ops.push(sub(Cone(aa, b, 0.11 + 0.03 * j, 0.11 + 0.03 * j), 0.12));
        }
    }
    ops.push(sub(Ellipsoid(pp(v(-0.55, -1.5, 3.9)), v(0.9, 0.5, 1.1) * s, rrr), 0.4)); // dent in the crown
    ops.push(sub(Cone(pp(v(-1.0, -1.45, 4.8)), pp(v(0.2, -1.2, 2.9)), 0.1, 0.1), 0.1)); // crease at the dent
    // hat band and a buckle on the left
    ops.push(add(Cone(base + up * 0.4, base + up * 1.05, rs[0] * 0.97 + 0.22, rs[0] * 0.9 + 0.22), 0.08));
    let bq = base + up * 0.7 + rrr * v(0.72, -0.69, 0.0) * (rs[0] * 0.95 + 0.4);
    let mq = basis((rrr * v(0.72, -0.69, 0.0)).unit(), up);
    ops.push(add(Cuboid(bq, v(0.45, 0.38, cfg.fdm_min(0.16, 0.4)), 0.08, mq), 0.04));
    if !cfg.fdm {
        ops.push(sub(Cuboid(bq + mq.0[2] * 0.15, v(0.22, 0.17, 0.2), 0.05, mq), 0.02));
    }
    (ops, pts[pts.len() - 1])
}

/// Shoulder mantle, open at the throat, longer at the back; and its hood lying down.
fn mantle(jt: &Joints) -> (impl Prim, impl Prim, impl Fn(V3) -> V3, V3, V3) {
    let (s, rc) = (jt.s, jt.rc);
    let chest = jt.chest;
    let pc = move |q: V3| chest + rc * (q * s);
    let ee = |q: V3, r: V3| Ellipsoid(pc(q), r * s, rc);
    let up = rc * v(0.0, 0.0, 1.0);
    let fwd = rc * v(0.0, -1.0, 0.0);
    let outer = Union(
        vec![Box::new(ee(v(0.0, 0.2, 1.55), v(5.35, 3.2, 2.45))), Box::new(ee(v(0.0, 1.3, 0.1), v(4.3, 2.55, 2.9)))],
        0.8 * s,
    );
    let m = Inter(outer, Plane(pc(v(0.0, 0.0, 0.1)), (-(up - fwd * 0.42).unit()).unit()), 0.12);
    let vv = Cone(pc(v(0.0, -3.6, -1.6)), pc(v(0.0, -2.7, 2.3)), 0.35 * s, 1.15 * s);
    let hood = Union(
        vec![
            Box::new(ee(v(0.0, 2.95, 1.75), v(2.5, 1.2, 1.5))),
            Box::new(Cone(pc(v(0.0, 3.15, 0.9)), pc(v(0.0, 2.85, -0.75)), 1.05 * s, 0.45 * s)),
        ],
        0.7 * s,
    );
    (Diff(m, vv, 0.25 * s), hood, pc, up, fwd)
}

/// Embroidered hem band: two raised borders, engraved stars and crescents between them.
fn robe_band(cfg: &Cfg, f: &mut Field, jt: &Joints, g: f64) {
    let pel = jt.pelvis;
    let (z0, z1) = (g + 2.3, g + 3.75);
    let o = [pel[0], pel[1] - 0.05];
    for z in [z0, z1] {
        let mut ring = Vec::new();
        for th in linspace(0.0, 2.0 * PI, 96 + 1).take(96) {
            let q = f.surface_point(v(o[0], o[1], z), v(th.sin(), -th.cos(), 0.0), 9.0);
            ring.push(q);
        }
        for (a, b) in ring.iter().copied().zip(ring.iter().copied().cycle().skip(1)) {
            let (Some(a), Some(b)) = (a, b) else { continue };
            if (b - a).len() < 0.9 {
                f.add(Cone(a, b, cfg.r_feature(cfg.pick(0.2, 0.42)), cfg.r_feature(cfg.pick(0.2, 0.42))), 0.08);
            }
        }
    }
    let zm = (z0 + z1) / 2.0;
    for (i, th) in linspace(0.0, 2.0 * PI, 22 + 1).take(22).enumerate() {
        let d = v(th.sin(), -th.cos(), 0.0);
        let Some(q) = f.surface_point(v(o[0], o[1], zm), d, 9.0) else { continue };
        let n = f.normal(q);
        if n[2].abs() > 0.6 {
            continue;
        }
        if i % 2 == 0 {
            f.sub(Star { c: q, m: basis(n, UP), r: cfg.pick(0.48, 0.55), above: 0.3, below: cfg.pick(0.12, 0.2) }, 0.02);
        } else {
            crescent(f, q, n, UP, cfg.pick(0.42, 0.5));
        }
    }
}

fn belt_and_gear(cfg: &Cfg, f: &mut Field, jt: &Joints, _s: f64, waist: V3) {
    let rp = jt.rp;
    let ax_up = rp * v(0.0, 0.0, 1.0);
    let rr = cfg.pick(0.4, 0.62);
    let ring = pose::surface_ring(f, waist, ax_up, rp * v(0.0, -1.0, 0.0), 56, rr * 0.5, 12.0, None);
    if ring.len() > 10 {
        if cfg.fdm {
            // a plain cord: the twisted strands leave grooves under the FDM minimum
            for (aa, b) in ring.iter().copied().zip(ring.iter().copied().cycle().skip(1)) {
                f.add(Cone(aa, b, rr, rr), 0.1);
            }
        } else {
            f.apply_each(&biped::rope_ops(&[&ring[..], &ring[..1]].concat(), rr, 3.2));
        }
    }
    let at = |f: &Field, ang: f64, dz: f64| {
        let a = ang.to_radians();
        let d = rp * v(a.sin(), -a.cos(), 0.0);
        let q = f.surface_point(waist - UP * dz, d, 9.0);
        (q, d)
    };
    // knot at the front left, two tasselled cord ends
    let (q, d) = at(f, 34.0, 0.0);
    if let Some(q) = q {
        let kc = q + d * 0.25;
        f.add(Ellipsoid(kc, v(0.62, 0.5, 0.55), basis(d, UP)), 0.1);
        for (_, [ox, ln]) in [[-0.45, 4.6], [0.35, 3.5]].into_iter().enumerate() {
            let mut pts = vec![kc];
            for dz in linspace(0.7, ln, 5) {
                let a = (34.0 + ox * 12.0 + 4.0 * dz.sin()).to_radians();
                let dd = rp * v(a.sin(), -a.cos(), 0.0);
                if let Some(q2) = f.surface_point(waist - UP * dz, dd, 9.0) {
                    pts.push(q2 + dd * rr * 0.9);
                }
            }
            if pts.len() > 2 {
                if cfg.fdm {
                    biped::tube_even(f, &pts, rr * 0.9, 0.1, false);
                } else {
                    f.apply_each(&biped::rope_ops(&pts, rr * 0.85, 2.6));
                }
                let e = pts[pts.len() - 1];
                f.add(Cone(e, e - UP * 0.25, rr * 0.9, rr * 1.0), 0.05); // whipping
                f.add(Cone(e - UP * 0.3, e - UP * 1.15, rr * 0.85, rr * 1.15), 0.1); // tassel
                if !cfg.fdm {
                    for sgn in [-1.0, 0.0, 1.0] {
                        let side = UP.cross(d) * sgn * 0.3;
                        f.sub(Cone(e - UP * 0.45 + side + d * rr, e - UP * 1.2 + side * 1.2 + d * rr * 1.1, 0.05, 0.05), 0.02);
                    }
                }
            }
        }
    }
    // scroll case at the back left
    let (q, d) = at(f, 150.0, 0.0);
    if let Some(q) = q {
        let rc = cfg.pick(0.62, 0.72);
        let sd = UP.cross(d);
        let axc = (-UP + d * 0.28 + sd * 0.38).unit();
        let top = q + d * (rc + 0.35) - UP * 0.7;
        let bot = top + axc * 4.6;
        f.add(Cone(q + d * 0.1, top - axc * 0.2, cfg.r_feature(0.25), cfg.r_feature(0.25)), 0.06); // cord loop to the belt
        f.add(Cone(top, bot, rc, rc), 0.05);
        for (ee, sg) in [(top, -1.0), (bot, 1.0)] {
            f.add(Cone(ee - axc * sg * 0.75, ee + axc * sg * 0.05, rc + 0.12, rc + 0.12), 0.03); // caps
        }
        for t in [0.35, 0.65] {
            f.add(Ring(top + (bot - top) * t, axc.unit(), rc - 0.05, cfg.r_feature(0.12)), 0.03);
        }
    }
    // flap pouch at the back right
    let (q, d) = at(f, -145.0, 0.2);
    if let Some(q) = q {
        let mm = basis(UP, d); // columns: side, out, up
        let c = q + d * 0.55 - UP * 1.4;
        f.add(Ellipsoid(c, v(1.0, 0.62, 1.05), mm), 0.12);
        f.add(Cuboid(c + d * 0.38 + UP * 0.45, v(1.02, cfg.fdm_min(0.18, 0.5), 0.7), 0.15, mm), 0.06); // flap
        f.add(Sphere(c + d * 0.62 + UP * 0.0, cfg.r_feature(0.25)), 0.04); // toggle
        f.add(Cuboid(q + d * 0.2 - UP * 0.2, v(0.38, cfg.fdm_min(0.2, 0.5), 0.6), 0.1, mm), 0.06); // loop strap
    }
    // small potion flask on a cord at the front right
    let (q, d) = at(f, -30.0, 0.0);
    if let Some(q) = q {
        let bc = q + d * 0.72 - UP * 2.1;
        f.add(Sphere(bc, 0.78), 0.1);
        f.add(Cone(bc + UP * 0.5, bc + UP * 1.35, cfg.r_feature(0.32), cfg.r_feature(0.3)), 0.08); // neck
        f.add(Ring(bc + UP * 1.3, UP.unit(), 0.32, cfg.r_feature(0.12)), 0.03); // lip
        f.add(Cone(bc + UP * 1.35, bc + UP * 1.75, cfg.r_feature(0.34), cfg.r_feature(0.36)), 0.04); // cork
        f.add(Cone(q + d * 0.15, bc + UP * 1.2 + d * 0.05, cfg.r_feature(0.16), cfg.r_feature(0.16)), 0.05); // cord to the belt
    }
}

fn staff(cfg: &Cfg, f: &mut Field, _jt: &Joints, bb: V3, tt: V3, rs: f64, seed: u64) {
    let mut rng = Rng::new(seed + 3);
    let sd = (tt - bb).unit();
    let u = sd.cross(v(0.3, 0.6, 0.1)).unit();
    let vv = sd.cross(u);
    let ls = (tt - bb).len();
    let ts = linspace(0.0, ls, 22).collect::<Vec<_>>();
    let pts = ts
        .iter()
        .copied()
        .map(|t| bb + sd * t + u * 0.16 * (t * 0.55 + 0.4).sin() + vv * 0.13 * (t * 0.37 + 1.7).sin())
        .collect::<Vec<_>>();
    let rad = (0..pts.len()).map(|i| rs * (if i == 0 { 1.15 } else { 1.0 + 0.08 * (i as f64 * 1.7).sin() })).collect::<Vec<_>>();
    biped::tube(f, &pts, &rad, 0.06, false);
    for ttt in [0.1, 0.27, 0.46, 0.7, 0.86] {
        // knots
        let i = (ttt * (pts.len() as f64 - 1.0)) as usize;
        let a = rng.uniform(0.0, 2.0 * PI);
        let dr = u * a.cos() + vv * a.sin();
        f.add(Ellipsoid(pts[i] + dr * rs * 0.3, v(rs * 1.12, rs * 1.12, rs * 2.4), basis(sd, dr)), 0.25);
        if !cfg.fdm {
            f.sub(Sphere(pts[i] + dr * rs * 1.25, 0.16), 0.06); // knot hole
        }
    }
    for [ttt, a] in [[0.38_f64, 1.0_f64], [0.6, 4.0]] {
        // twig stubs
        let i = (ttt * (pts.len() as f64 - 1.0)) as usize;
        let dr = u * a.cos() + vv * a.sin();
        f.add(Cone(pts[i], pts[i] + dr * 0.9 + sd * 0.7, rs * 0.65, cfg.r_haft(0.34)), 0.12);
    }
    if !cfg.fdm {
        // bark grooves twisting up the shaft
        for j in 0..3 {
            let mut gp = Vec::new();
            for (i, p) in pts[1..pts.len() - 3].iter().copied().enumerate() {
                let a = j as f64 * 2.1 + i as f64 * 0.35;
                gp.push(p + (u * a.cos() + vv * a.sin()) * rad[i + 1] * 1.0);
            }
            for (aa, b) in gp.windows(2).map(|w| (w[0], w[1])) {
                f.sub(Cone(aa, b, 0.06, 0.06), 0.03);
            }
        }
    }
    // head: roots clutching a tall crystal
    let cr_c = tt + sd * 2.1;
    f.add(Crystal::new(cr_c, sd, cfg.pick(0.68, 0.75), (1.0, 1.9), 27.0, 10.0), 0.02);
    for [a, ln] in [[0.9_f64, 1.0_f64], [3.6, 0.75]] {
        // smaller crystals budding from its foot
        let dr = u * a.cos() + vv * a.sin();
        f.add(
            Crystal::new(cr_c - sd * 0.6 + dr * 0.55, (sd + dr * 0.75).unit(), cfg.pick(0.3, 0.5), (0.3, ln * 0.5), 30.0, 0.0),
            0.02,
        );
    }
    f.add(Ellipsoid(tt, v(rs * 1.55, rs * 1.55, rs * 1.4), basis(sd, v(1.0, 0.0, 0.0))), 0.2);
    for k in 0..4 {
        let a = k as f64 * PI / 2.0 + 0.4 + 0.15 * (k as f64 * 2.3).sin();
        let dr = u * a.cos() + vv * a.sin();
        let claw = vec![
            tt - sd * 0.6,
            tt + dr * 1.0 + sd * 0.4,
            cr_c + dr * 1.4 - sd * 0.7,
            cr_c + dr * 1.15 + sd * 0.4,
            cr_c + dr * 0.72 + sd * (0.95 + 0.2 * k as f64),
        ];
        let rr = vec![rs * 0.8, rs * 0.7, cfg.r_haft(0.4), cfg.r_haft(0.36), cfg.r_feature(0.3)];
        biped::tube(f, &claw, &rr.iter().map(|&x| cfg.fdm_min(x, 0.5)).collect::<Vec<_>>(), 0.12, false);
        f.add(Sphere(claw[2], rr[2] * 1.25), 0.08); // knuckle
    }
}

fn base_vignette(cfg: &Cfg, f: &mut Field, hh: f64, _seed: u64) {
    // dropped scroll, half unrolled
    let a = v(1.0, 0.35, 0.0).unit();
    let c = v(4.8, -6.6, hh + 0.45);
    let rr = cfg.pick(0.55, 0.65);
    f.add(Cone(c - a * 1.5, c + a * 1.5, rr, rr), 0.05);
    for sg in [-1.0, 1.0] {
        f.add(Cone(c + a * sg * 1.5, c + a * sg * 1.75, rr * 0.55, rr * 0.55), 0.05); // rod ends
        f.add(Sphere(c + a * sg * 1.85, cfg.r_feature(0.28)), 0.04);
    }
    let n = UP.cross(a); // toward the base edge
    let sh_t = cfg.fdm_min(0.42, 1.0);
    let sheet_c = c - n * 1.45 + UP * (sh_t / 2.0 - rr - 0.05);
    f.add(Cuboid(sheet_c, v(1.4, 1.2, sh_t / 2.0), 0.12, M3([a, -n, UP])), 0.15);
    // curled far edge
    f.add(Cone(sheet_c - n * 1.1 - a * 1.35, sheet_c - n * 1.1 + a * 1.35, cfg.r_feature(0.32), cfg.r_feature(0.32)), 0.08);
    if !cfg.fdm {
        for i in 0..4 {
            // lines of writing
            let p0 = sheet_c - n * (0.75 - 0.38 * i as f64) - a * 1.0 + UP * sh_t / 2.0;
            f.sub(Cone(p0, p0 + a * (2.0 - 0.3 * (i % 2) as f64), 0.05, 0.05), 0.02);
        }
    }
    // candle stub with drips in a dish
    let cc = v(-7.6, 5.0, hh - 0.1);
    f.add(Cone(cc, cc + UP * 0.45, 1.35, 1.45), 0.1);
    f.add(Ring(cc + UP * 0.45, UP.unit(), 1.35, cfg.r_feature(0.25)), 0.05);
    let rc = 0.62;
    f.add(Cone(cc + UP * 0.4, cc + UP * 2.6, rc, rc * 0.95), 0.06);
    f.sub(Sphere(cc + UP * 3.15, 0.65), 0.08); // melted hollow top
    f.add(Cone(cc + UP * 2.45, cc + UP * 2.95, cfg.r_feature(0.14), cfg.r_feature(0.14)), 0.04); // wick
    for (i, ang) in [0.4_f64, 2.3, 4.4].into_iter().enumerate() {
        let dd = v(ang.cos(), ang.sin(), 0.0);
        f.add(
            Cone(
                cc + UP * 2.55 + dd * rc * 0.9,
                cc + UP * (1.6 - 0.35 * i as f64) + dd * rc * 0.95,
                cfg.r_feature(0.2),
                cfg.r_feature(0.24),
            ),
            0.08,
        );
    }
    f.add(Ellipsoid(cc + UP * 0.5 + v(0.6, -0.3, 0.0), v(0.6, 0.45, 0.16), M3::ID), 0.1); // wax puddle
    // mushrooms
    for (x, y, sz, tilt) in [(6.6, 6.2, 1.0, (0.2, 0.1)), (7.7, 4.9, 0.75, (0.3, -0.25)), (5.5, 7.4, 0.6, (-0.2, 0.3))] {
        let b = v(x, y, hh - 0.1);
        f.apply_each(&mushroom_sized(cfg, b, v(tilt.0, tilt.1, 1.0), sz * 1.3, 0.95, 1.25));
    }
}

/// Five-pointed star of radius r in the frame m at c, one point along m.0[1], from `below` the surface to `above` it.
struct Star {
    c: V3,
    m: M3,
    r: f64,
    above: f64,
    below: f64,
}

impl Prim for Star {
    fn bbox(&self) -> (V3, V3) {
        let e = V3::splat(self.r + self.above + self.below + 0.1);
        (self.c - e, self.c + e)
    }
    fn at(&self, p: V3) -> f64 {
        let V3([x, mut y, z]) = self.m.inv(p - self.c);
        let mut x = x.abs();
        let (k, ky) = (0.809016994375, -0.587785252292);
        for kx in [k, -k] {
            let d = 2.0 * (kx * x + ky * y).max(0.0);
            (x, y) = (x - d * kx, y - d * ky);
        }
        (x, y) = (x.abs(), y - self.r);
        let (bx, by) = (0.45 * -ky, 0.45 * k - 1.0);
        let h = ((x * bx + y * by) / (bx * bx + by * by)).clamp(0.0, self.r);
        let d2 = (x - bx * h).hypot(y - by * h) * (y * bx - x * by).signum();
        let dz = (z - (self.above - self.below) / 2.0).abs() - (self.above + self.below) / 2.0;
        round_edge(d2 + 0.06, dz + 0.06, 0.06)
    }
}

/// Engrave a crescent moon of radius r at surface point q (normal n), horns toward +side.
fn crescent(f: &mut Field, q: V3, n: V3, up: V3, r: f64) {
    let mm = basis(n, up);
    let side = mm.0[0];
    let outer = Ellipsoid(q, v(r, r, 0.14), mm);
    let inner = Ellipsoid(q + side * r * 0.45, v(r * 0.85, r * 0.85, 0.4), mm);
    f.sub(Diff(outer, inner, 0.02), 0.02);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 45;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.112, 0.117));
    let (p, g) = pose(hh);
    let jt = p.solve();
    let s = jt.s;
    let (hs, rhh, rc, rp) = (jt.hs, jt.rh, jt.rc, jt.rp);
    let mut rng = Rng::new(seed);
    // torso without the ball deltoids (the mantle and sleeve caps shape the shoulders)
    let mut ops = wizard::torso(&jt, 0.3, 0.9);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.8, false));
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, false, 0.95, 1.0, true);
    let pp = |q: V3| jt.on_head(q);
    let face = old_face(cfg, &jt);
    let [must, must_det] = moustache_ops(cfg, &jt);
    let mut hair =
        Tufts { n: 40, whorl: v(0.0, 0.6, 2.3), fringe: false, length: (2.0, 3.2), r: 0.4, lift: 0.12, ..Tufts::default() }
            .ops(cfg, pp, hs, &mut rng);
    hair.push(add(Ellipsoid(pp(v(0.0, 0.95, -1.25)), v(1.95, 1.35, 2.0) * hs, rhh), 0.5)); // hair down the nape
    for sx in [-1.0, 1.0] {
        hair.push(add(Ellipsoid(pp(v(sx * 1.5, 0.5, -1.75)), v(0.7, 0.95, 1.75) * hs, rhh), 0.5)); // locks behind the ears
    }
    let (hat, hat_tip) = hat_ops(cfg, &jt);
    let pel = jt.pelvis;
    let waist = pel + rp * (v(0.0, 0.0, 1.3) * s);
    let mut folds = Vec::new();
    for i in 0..15 {
        let th = -PI + 2.0 * PI * (i as f64 + rng.uniform(-0.3, 0.3)) / 15.0;
        if i % 2 == 1 {
            folds.push([th, rng.uniform(0.1, 0.17), -rng.uniform(0.5, 0.8), rng.uniform(0.0, 4.0)]);
        } else {
            folds.push([th, rng.uniform(0.18, 0.3), rng.uniform(0.5, 0.85), rng.uniform(0.0, 5.0)]);
        }
    }
    // deep valleys at the back and sides
    folds.extend([-150.0_f64, 165.0, 95.0, -95.0].into_iter().map(|a| [a.to_radians(), 0.14, -0.8, 1.0]).collect::<Vec<_>>());
    let robe = Robe {
        c: v(pel[0], pel[1] - 0.05, 0.0),
        r: (3.2 * s, 2.6 * s),
        z_top: waist[2] + 0.6,
        ground: g,
        flare: 0.2,
        folds,
        pool: 0.65,
        lift: cfg.pick(0.95, 1.1),
        back: 0.6,
        gather: 0.1,
    };
    let (man, hood, pc, up_c, fwd_c) = mantle(&jt);
    // staff and hand
    let rh = jt.hand[-1.0];
    let bb = v(-6.0, -5.0, hh - 0.2);
    let sd = (rh - bb).unit();
    let rs = cfg.r_haft(0.6);
    let tt = bb + sd * ((jt.crown[2] + 3.3 - bb[2]) / sd[2]);
    let bc = book_centre(&jt);
    let mut b_r = M3([(rc * v(0.05, -1.0, -0.12)).unit(), (rc * v(1.0, 0.05, 0.0)).unit(), V3::default()]);
    b_r.0[2] = b_r.0[0].cross(b_r.0[1]);
    let lo = v(-r_top - 0.4, -r_top - 0.4, hh - 1.0);
    let hi = v(r_top + 0.4, r_top + 0.4, (tt[2] + 6.5).max(hat_tip[2] + 1.5));
    let mut f = Field::new(lo, hi, h);
    f.apply_each(&ops);
    f.add(robe, 0.8);
    garb::cloth_noise(&mut f, seed, 0.06, 1.5, &[(jt.head, 3.0 * hs)]);
    // robe: gathers under the belt
    for x in linspace(-2.6, 2.6, cfg.choose(13, 7)) {
        for side in [-1.0, 1.0] {
            if let Some(q) = f.surface_point(waist - UP * 0.9 + rp * v(x, 0.0, 0.0), rp * v(0.0, side * 1.0, 0.0), 6.0) {
                f.sub(Cone(q + UP * 0.45, q - UP * (0.9 + 0.3 * (x * 3.0).sin().abs()), 0.08, 0.04), 0.04);
            }
        }
    }
    robe_band(cfg, &mut f, &jt, g);
    belt_and_gear(cfg, &mut f, &jt, s, waist); // before the sleeves, so the belt and its gear sit on the robe
    let cuffs = wizard::sleeves(cfg, &mut f, &jt);
    f.add(man, 0.3);
    f.add(hood, 0.35);
    wizard::mantle_details(cfg, &mut f, &jt, pc, up_c, fwd_c);
    // head, face, hair
    f.apply_each(&hb);
    f.apply_each(&hd);
    f.apply_each(&face);
    f.apply_each(&hair);
    // strand grooves through the long hair at the back and sides
    for (_, a) in linspace(-2.3, 2.3, 15).enumerate() {
        let mut pts = Vec::new();
        for z in linspace(-0.3, -2.9, 6) {
            let d = rhh * v(a.sin(), a.cos(), 0.0).unit();
            if let Some(q) = f.surface_point(pp(v(0.0, 0.4, z)), d, 5.0) {
                pts.push(q);
            }
        }
        for (aa, b) in pts.windows(2).map(|w| (w[0], w[1])) {
            if (b - aa).len() < 1.2 {
                f.sub(Cone(aa, b, cfg.pick(0.07, 0.13), cfg.pick(0.07, 0.13)), 0.04);
            }
        }
    }
    // beard: a mass from the jaw over the chest to below the belt, combed into strands
    let chin = pp(v(0.0, -2.0, -2.0));
    let fy = (rc * v(0.0, -1.0, 0.0)).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let sideb = UP.cross(fy);
    let zb = waist[2] - 0.6;
    let mut beard_ax = Vec::new();
    let n_b = 10;
    for i in 0..n_b {
        let t = i as f64 / (n_b as f64 - 1.0);
        let z = chin[2] + 0.3 - (chin[2] + 0.3 - zb) * t;
        let o = v(pel[0] + 0.2 * (t * 2.5).sin(), pel[1] - 0.6, z);
        let q = if i == 0 { Some(chin) } else { f.surface_point(o, fy, 10.0) };
        let Some(q) = q else { continue };
        let w = (2.15 - 1.45 * t.powf(1.2)) * s;
        let dep = (1.05 - 0.4 * t) * s;
        beard_ax.push((q, w, dep));
    }
    let mb = M3([sideb, fy, UP]);
    for sx in [-1.0, 1.0] {
        // cheeks and jaw covered
        f.add(Ellipsoid(pp(v(sx * 1.1, -1.45, -1.6)), v(0.6, 0.65, 0.95) * hs, rhh), 0.4);
    }
    f.add(Ellipsoid(pp(v(0.0, -1.9, -2.0)), v(1.0, 0.5, 0.7) * hs, rhh), 0.4);
    for (i, (q, w, dep)) in beard_ax.iter().copied().enumerate() {
        if i == 0 {
            continue;
        }
        f.add(Ellipsoid(q + fy * (dep * 0.4), v(w, dep * (if i == 1 { 0.75 } else { 1.0 }), 1.2), mb), 0.7);
    }
    for x0 in linspace(-1.15, 1.15, cfg.choose(11, 6)) {
        // strands over the cheeks and chin
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 5) {
            let loc = v(x0 * (1.15 - 0.3 * t), -1.45 - 0.5 * t - 0.25 * (1.0 - x0.abs()), -1.0 - 1.5 * t);
            if let Some(q) = f.surface_point(jt.head, (pp(loc) - jt.head).unit(), 6.0) {
                pts.push(q);
            }
        }
        for (aa, b) in pts.windows(2).map(|w| (w[0], w[1])) {
            if (b - aa).len() < 1.2 {
                f.sub(Cone(aa, b, cfg.pick(0.07, 0.13), cfg.pick(0.07, 0.13)), 0.03);
            }
        }
    }
    f.apply_each(&must);
    let m = beard_ax.len();
    let mut lock_roots = Vec::new();
    if m > 2 {
        // three twisting locks at the end
        let (q, w, dep) = beard_ax[beard_ax.len() - 1];
        let c_end = q + fy * dep * 0.45;
        for (dx, ln, cu) in [(-0.55, 2.0, 0.3), (0.05, 2.7, -0.25), (0.6, 1.8, 0.35)] {
            let p0 = c_end + sideb * dx * w * 0.6 + UP * 0.4;
            let p1 = c_end + sideb * dx * w * 0.9 + fy * 0.15 - UP * ln * 0.55;
            let p2 = c_end + sideb * (dx * w * 0.8 + cu) + fy * 0.35 - UP * ln;
            biped::tube(&mut f, &[p0, p1, p2], &[0.55 * s, 0.4 * s, cfg.r_feature(0.2 * s)], 0.2, false);
            lock_roots.push((p0, p1));
        }
        // strand grooves converging downward, gently waving
        let ng = cfg.choose(15, 7);
        for (j, a0) in linspace(-1.25, 1.25, ng).enumerate() {
            let mut pts = Vec::new();
            for (i, (q, _, dep)) in beard_ax.iter().copied().enumerate() {
                if i == 0 {
                    continue;
                }
                let t = i as f64 / (m as f64 - 1.0);
                let a = a0 * (1.0 - 0.55 * t) + 0.12 * (4.5 * t + j as f64 * 1.3).sin();
                let d = (fy * a.cos() + sideb * a.sin() * 1.5).unit();
                if let Some(sp) = f.surface_point(q + fy * dep * 0.45, d, 4.0) {
                    pts.push(sp);
                }
            }
            for (_, (aa, b)) in pts.windows(2).map(|w| (w[0], w[1])).enumerate() {
                if (b - aa).len() < 1.8 {
                    f.sub(Cone(aa, b, cfg.pick(0.085, 0.15), cfg.pick(0.085, 0.15)), 0.05);
                }
            }
        }
        for (p0, p1) in lock_roots {
            // one groove down each lock
            let o = fy * cfg.pick(0.42, 0.45);
            f.sub(Cone(p0 + o * 1.1, p1 + o * 0.85, cfg.pick(0.07, 0.12), cfg.pick(0.07, 0.12)), 0.04);
        }
    }
    f.apply_each(&must_det);
    f.apply_each(&hat);
    // book under the left arm, fingers curled round its bottom
    wizard::book(cfg, &mut f, bc, b_r);
    let lb = Local { c: bc, r: b_r, s: 1.0 };
    f.add(Cone(jt.wrist[1.0] - cuffs[1][1] * 0.8, lb.p(v(0.6, 0.0, -1.8)), 0.58 * s, 0.66 * s), 0.3); // wrist to palm
    f.add(lb.ell(v(0.6, 0.0, -2.05), v(1.2, 0.95, 0.42), M3::ID), 0.25); // palm under the book
    for (_, x) in [-0.05, 0.5, 1.05, 1.6][..cfg.choose(4, 3)].iter().copied().enumerate() {
        biped::tube_even(
            &mut f,
            &[lb.p(v(x, -0.75, -1.95)), lb.p(v(x, -1.45, -1.55)), lb.p(v(x + 0.05, -1.4, -0.85))],
            cfg.pick(0.27, 0.5),
            0.1,
            false,
        );
        if !cfg.fdm {
            f.add(Sphere(lb.p(v(x, -1.47, -1.55)), 0.3), 0.04); // finger joints
        }
    }
    f.add(Cone(lb.p(v(0.0, 0.85, -1.9)), lb.p(v(0.3, 1.25, -1.0)), 0.3, 0.27), 0.12); // thumb
    // staff and the right hand round it
    staff(cfg, &mut f, &jt, bb, tt, rs, seed);
    let out = v(-1.0, -0.3, 0.15).unit();
    for kk in 0..4 {
        // leather binding below the hand
        f.add(
            Ring(
                rh - sd * (1.35 + 0.42 * kk as f64),
                (sd + out * 0.12 * (if kk % 2 == 0 { 1.0 } else { -1.0 })).unit(),
                rs - 0.05,
                cfg.r_feature(0.17),
            ),
            0.04,
        );
    }
    // thong end
    f.add(Cone(rh - sd * 2.9 + out * rs, rh - sd * 4.2 + out * (rs + 0.25), cfg.r_feature(0.2), cfg.r_feature(0.18)), 0.05);
    let cr = cuffs[0];
    f.add(Cone(jt.wrist[-1.0] - cr[1] * 1.0, rh + out * 0.75 + cr[1] * 0.1, 0.56 * s, 0.5 * s), 0.2); // wrist
    f.apply_each(&human::grip_ops(cfg, rh, sd, out, rs, s * 0.92, 1.0, 245.0, true));
    // pointed shoes peeking out under the lifted hem
    for (x, y, yaw) in [(1.7, -4.9, 15.0_f64), (-1.75, -4.3, -20.0)] {
        let fw = v(yaw.to_radians().sin(), -yaw.to_radians().cos(), 0.0);
        let c0 = v(x, y, hh + 0.5);
        f.add(Ellipsoid(c0, v(0.85, 1.3, 0.6), basis(v(0.0, 0.0, 1.0), fw)), 0.3);
        biped::tube(
            &mut f,
            &[c0 + fw * 0.8, c0 + fw * 1.7 + v(0.0, 0.0, 0.1), c0 + fw * 2.2 + v(0.0, 0.0, 0.55)],
            &[0.6, 0.42, cfg.r_feature(0.3)],
            0.2,
            false,
        );
    }
    base_vignette(cfg, &mut f, hh, seed);
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let base = textured_base(diam, Style::Cobblestone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", jt.crown[2] - hh)])
}
