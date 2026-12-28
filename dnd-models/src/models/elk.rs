//! Elk (#1088), Large, 50 mm base: a bull elk bugling in the rut, too taken with its own voice to notice that it has
//! walked through a washing line. The line is strung between its antlers with a pair of drawers and a sock still pegged
//! to it, its end trails down the flank, and a wren on the top tine sings back. Base: forest floor with the tipped
//! laundry basket, the snapped clothes prop, a mossy log with mushrooms, grass and fallen leaves.
use crate::bases::{base_dims, Style};
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::common::{mushroom, on_base};
use crate::kits::foliage::Leaf;
use crate::kits::fur::{catmull, frame_at, fur_pass, limb_regions, Cap, LockFur};
use crate::kits::limbs::limb;
use crate::kits::place::{Disc, Local};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smin, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const H: f64 = 3.6; // height of the base
const SEED: u64 = 1088;

/// A point with z above the base top.
fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// The head's frame: it looks along local -y, up is z.
fn head_frame() -> Local {
    Local::new(above(1.7, -12.9, 27.6), rot(-30.0, 0.0, 15.0), 1.0)
}

/// Joints of a leg from the shoulder or hip down to the fetlock, and the middle of the hoof's sole.
fn leg(front: bool, side: f64) -> ([V3; 4], V3) {
    // the left foreleg strides out, the right hind leg pushes off
    let step = match (front, side > 0.0) {
        (true, true) => -3.4,
        (true, false) => 0.6,
        (false, true) => -1.2,
        (false, false) => 2.4,
    };
    let q = |x: f64, y: f64, z: f64, t: f64| above(side * x, y + step * t, z);
    if front {
        ([q(2.3, -4.2, 15.0, 0.0), q(2.7, -2.6, 11.2, 0.15), q(2.5, -3.8, 6.4, 0.65), q(2.4, -4.1, 2.0, 0.95)], q(2.4, -4.7, 0.1, 1.0))
    } else {
        ([q(2.2, 9.0, 16.4, 0.0), q(3.0, 6.4, 11.6, 0.2), q(2.7, 11.4, 7.4, 0.7), q(2.6, 10.7, 2.0, 0.95)], q(2.6, 10.0, 0.1, 1.0))
    }
}

/// Cloven hoof with its dewclaws; sole centered at c, toes along f.
fn hoof(cfg: &Cfg, c: V3, f: V3, fetlock: V3) -> Vec<Op> {
    let side = f.cross(UP).unit();
    let mut ops = vec![add(Cone(fetlock, c + v(0.0, 0.0, 1.0) - f * 0.1, 0.86, 0.8), 0.3)];
    for s in [-1.0, 1.0] {
        ops.push(add(Cone(c + side * s * 0.42 + UP * 0.8 - f * 0.2, c + side * s * 0.4 + UP * 0.3 + f * 0.95, 0.66, 0.4), 0.06));
        ops.push(add(Cone(c + side * s * 0.45 + UP * 0.2 - f * 0.5, c + side * s * 0.45 + UP * 0.2 + f * 0.7, 0.66, 0.56), 0.06));
        ops.push(add(Sphere(fetlock - f * 0.75 + side * s * 0.45 - UP * 0.35, cfg.r_feature(0.36)), 0.1));
    }
    ops.push(sub(Cone(c + f * 0.6 + UP * 1.0, c + f * 1.7 + UP * 0.1, 0.13, 0.2), 0.05));
    ops
}

/// The beast without its antlers: body, neck, legs and head in one coat.
fn elk(cfg: &Cfg, f: &mut Field) {
    let l = head_frame();
    let ctrl = [above(0.0, 12.9, 15.8), above(0.0, 11.2, 16.2), above(0.0, 7.4, 16.6), above(0.0, 2.4, 15.7), above(0.0, -2.4, 15.9), above(0.0, -5.6, 16.7), above(0.2, -8.3, 19.4),
        above(0.8, -10.4, 22.7), above(1.4, -12.0, 25.6), above(1.65, -12.5, 27.2)];
    // (half width, half height) at the control points
    const WIDE: [(f64, f64); 10] = [(1.7, 2.4), (3.0, 3.7), (3.7, 4.3), (4.2, 4.8), (3.9, 5.2), (3.4, 4.9), (2.7, 3.9), (2.15, 3.1), (1.75, 2.4), (1.5, 1.7)];
    let (pts, u) = catmull(&ctrl, 260);
    let at: Vec<f64> = ctrl.iter().map(|c| u[(0..pts.len()).min_by(|&i, &j| (pts[i] - *c).len().total_cmp(&(pts[j] - *c).len())).unwrap_or(0)]).collect();
    let mut ops: Vec<Op> = Vec::new();
    for i in (0..pts.len()).step_by(2) {
        let k = at.partition_point(|&a| a <= u[i]).clamp(1, 9);
        let t = smoothstep(at[k - 1], at[k], u[i]);
        let mix = |a: f64, b: f64| a + (b - a) * t;
        let r = v(mix(WIDE[k - 1].0, WIDE[k].0), 0.9, mix(WIDE[k - 1].1, WIDE[k].1));
        let tang = pts[(i + 1).min(pts.len() - 1)] - pts[i.saturating_sub(1)];
        ops.push(add(Ellipsoid(pts[i], r, frame_at(tang)), 0.7));
    }
    ops.push(add(Ellipsoid(above(0.0, -2.8, 19.6), v(1.7, 3.2, 2.0), M3::ID), 1.4)); // withers
    ops.push(add(Ellipsoid(above(0.0, -7.6, 14.6), v(2.0, 1.8, 2.8), rot(-20.0, 0.0, 0.0)), 1.2)); // breast
    ops.push(add(Cone(above(0.0, 13.6, 17.6), above(0.0, 15.0, 15.6), 0.85, 0.65), 0.5)); // stub tail
    let mut segs: Vec<Cap> = Vec::new();
    let mut feet = Vec::new();
    for front in [true, false] {
        for s in [-1.0, 1.0] {
            let ([a, b, c, d], sole) = leg(front, s);
            let back = v(0.0, 1.0, 0.0);
            if front {
                ops.push(add(Ellipsoid(a.lerp(b, 0.25) + v(s * 0.2, 0.0, 0.0), v(1.7, 2.6, 3.9), rot(-14.0, 0.0, 0.0)), 1.1)); // shoulder
                ops.push(add(limb(&[a, b, c.lerp(b, 0.12), d], &[1.9, 1.65, 0.98, 0.78], 8), 0.8));
                ops.push(add(Ellipsoid(b.lerp(c, 0.25), v(1.3, 1.5, 2.3), rot(10.0, 0.0, 0.0)), 0.8)); // forearm
                ops.push(add(Ellipsoid(c, v(0.98, 1.05, 1.15), M3::ID), 0.35)); // knee
            } else {
                ops.push(add(Ellipsoid(a.lerp(b, 0.35) + v(s * 0.2, 0.7, 0.0), v(1.9, 3.5, 4.6), rot(-22.0, 0.0, 0.0)), 1.2)); // thigh
                ops.push(add(Cone(b, c, 1.95, 1.0), 0.8));
                ops.push(add(Ellipsoid(b.lerp(c, 0.35) + back * 0.3, v(1.25, 1.8, 2.1), rot(35.0, 0.0, 0.0)), 0.8));
                ops.push(add(Cone(b.lerp(c, 0.4) + back * 1.4, c + back * 0.55 + UP * 0.35, 0.6, 0.55), 0.5)); // Achilles
                ops.push(add(Sphere(c + back * 0.3, 0.95), 0.3)); // hock
                ops.push(add(Cone(c, d, 0.95, 0.8), 0.3));
            }
            ops.push(add(Sphere(d, 0.95), 0.3));
            segs.extend([(a, b, 2.6), (b, c, 1.8), (c, d, 1.0)]);
            feet.push((sole, d));
        }
    }
    // head: skull, long muzzle, round cheeks, the jaw dropped for the bugle
    ops.extend([
        add(l.ell([0.0, 0.0, 0.0], [1.6, 2.0, 1.6]), 0.8),
        add(l.cone([0.0, -0.9, -0.1], [0.0, -5.5, 0.0], 1.42, 0.9), 0.5),
        add(l.ell([0.0, -6.1, 0.05], [0.98, 1.0, 0.82]), 0.35),
        add(l.ell([0.0, -2.6, 0.75], [0.75, 2.6, 0.7]), 0.5),
        add(l.cone([0.0, -0.6, -1.2], [0.0, -4.9, -2.75], 1.0, 0.58), 0.5),
        add(l.ell([0.0, -5.0, -2.75], [0.68, 0.7, 0.5]), 0.25),
    ]);
    for s in [-1.0, 1.0] {
        ops.push(add(l.ell([s * 0.75, -1.0, -0.75], [0.85, 1.6, 1.15]), 0.5));
        ops.push(add(l.ell([s * 1.15, -1.75, 0.95], [0.45, 0.85, 0.32]), 0.3)); // brow
    }
    f.apply_ops(&ops);

    // coat: short on the body and legs, a shaggy mane from the throat to the breast
    let fur = |caps: Vec<Cap>, flow: V3, w: f64, len: f64, amp: f64, s: u64| LockFur::new(cfg, caps, flow.unit(), w, len, amp, SEED + s);
    let mut reg = vec![
        fur(vec![(ctrl[8], ctrl[7], 2.9)], v(0.0, 0.25, -1.0), 0.95, 2.6, 0.26, 1),
        fur(vec![(ctrl[7], ctrl[6], 3.7)], v(0.0, 0.3, -1.0), 1.1, 3.0, 0.3, 2),
        fur(vec![(ctrl[6], ctrl[5] + v(0.0, -1.2, -0.6), 4.2), (above(0.0, -7.4, 15.4), above(0.0, -7.4, 13.0), 2.0)], v(0.0, 0.35, -1.0), 1.15, 3.2, 0.3, 3),
        fur(vec![(ctrl[4], ctrl[3], 5.0)], v(0.0, 1.0, -0.35), 0.8, 2.1, 0.09, 4),
        fur(vec![(ctrl[3], ctrl[1], 4.8)], v(0.0, 0.9, -0.5), 0.8, 2.1, 0.09, 5),
        fur(vec![(ctrl[1], ctrl[0], 3.6)], v(0.0, 0.3, -1.0), 0.7, 1.5, 0.08, 6),
    ];
    reg.extend(limb_regions(cfg, &segs, SEED + 20, 0.7, 1.8, 0.07));
    let rest = fur(Vec::new(), v(0.0, 1.0, -0.4), 0.6, 1.4, 0.05, 40);
    fur_pass(f, &reg, &rest, &[(l.p(0.0, -2.2, -0.3), l.p(0.0, -6.4, -0.4), 1.8)], 1.2);

    // hooves, and what the head needs on top of the coat
    let mut det: Vec<Op> = feet.iter().flat_map(|&(c, d)| hoof(cfg, c, v(0.0, -1.0, 0.0), d)).collect();
    let mouth: Vec<V3> = [(-2.3, -1.2), (-3.6, -1.42), (-5.0, -1.62), (-6.6, -1.8)].map(|(y, z)| l.p(0.0, y, z)).to_vec();
    det.push(sub(Tube::new(&mouth, &[0.22, 0.4, 0.52, 0.62], true), 0.15));
    for s in [-1.0, 1.0] {
        det.push(sub(l.cone([s * 0.45, -2.0, -1.12], [s * 0.9, -5.4, -1.62], 0.18, 0.4), 0.12)); // the corners of the mouth
    }
    det.push(add(l.ell([0.0, -3.9, -1.98], [0.42, 1.3, 0.26]), 0.1)); // tongue
    det.push(sub(l.cone([0.0, -7.1, -0.75], [0.0, -7.1, -0.15], 0.1, 0.1), 0.05));
    f.apply_ops(&det);
    for s in [-1.0, 1.0] {
        let o = l.dir(s, -0.18, 0.3);
        if let Some(e) = f.surface_point(l.p(0.0, -1.75, 0.15), o, 4.0) {
            f.sub(Ellipsoid(e, v(0.62, 0.42, 0.3), M3([l.r.0[1], l.r.0[2], o])), 0.12);
            f.add(Sphere(e - o * 0.26, 0.44), 0.03);
        }
        // the dark gland before the eye, and the flared nostril
        if let (Some(a), Some(b)) = (f.surface_point(l.p(0.0, -2.75, 0.0), o, 4.0), f.surface_point(l.p(0.0, -3.5, -0.15), o, 4.0)) {
            f.sub(Cone(a, b, 0.17, 0.12), 0.06);
        }
        f.sub(l.ell_r([s * 0.72, -6.6, 0.3], [0.24, 0.46, 0.28], rot(0.0, 0.0, s * 35.0)), 0.06);
        // ears laid back
        let (a, d) = (l.p(s * 1.25, 0.7, 0.55), l.dir(s * 1.0, 0.75, 0.05));
        let m = basis(d, l.dir(s * 0.35, -0.6, 0.75)); // z: along the ear, y: out of its opening
        f.add(Cone(a - d * 0.4, a + d * 0.8, 0.62, 0.7), 0.3);
        f.add(Ellipsoid(a + d * 2.0, v(1.05, 0.62, 2.0), m), 0.2);
        f.sub(Ellipsoid(a + d * 2.1 + m.0[1] * 0.62, v(0.6, 0.45, 1.4), m), 0.1);
    }
}

/// Main beam of an antler, from the burr to the tip.
fn beam(side: f64) -> Vec<V3> {
    let l = head_frame();
    let q: Vec<V3> = [(0.95, 0.1, 1.2), (1.5, 0.6, 3.0), (3.2, 2.4, 6.2), (5.1, 5.0, 8.9), (6.0, 7.9, 11.4), (5.9, 10.2, 14.0)].map(|(x, y, z)| l.p(side * x, y, z)).to_vec();
    catmull(&q, 41).0
}

/// Antlers with six points a side; returns the tip of the right royal tine, where the wren sits.
fn antlers(cfg: &Cfg, f: &mut Field) -> V3 {
    let l = head_frame();
    let min = cfg.pick(0.45, 0.6);
    let mut perch = V3::default();
    let mut ops = Vec::new();
    let bark = Arc::new(Noise3::new(0.7, SEED + 60));
    for s in [-1.0, 1.0] {
        let b = beam(s);
        let r: Vec<f64> = linspace(1.0, 0.0, b.len()).map(|t| min + 0.52 * t.powf(0.8)).collect();
        let pearl = bark.clone();
        ops.push(add(Displace(Tube::new(&b, &r, true), move |p: V3| 0.07 * pearl.at(p), 0.08), 0.3));
        let ring = basis(b[2] - b[0], UP);
        for k in 0..9 {
            // the burr: a crown of small knobs
            let a = 2.0 * PI * f64::from(k) / 9.0;
            ops.push(add(Sphere(b[2] + ring * v(a.cos() * 0.98, a.sin() * 0.98, 0.0), 0.36), 0.12));
        }
        // (place on the beam, direction at the root, direction at the tip, length)
        for (i, d0, d1, len) in [
            (4, (0.55, -1.0, 0.35), (0.15, -0.5, 1.0), 5.0),
            (9, (0.8, -0.95, 0.4), (0.1, -0.35, 1.0), 5.0),
            (18, (0.75, -0.8, 0.6), (-0.1, -0.2, 1.0), 4.6),
            (27, (0.35, -0.75, 0.9), (-0.2, 0.0, 1.0), 6.2),
            (34, (-0.35, 0.9, 0.55), (-0.3, 0.45, 1.0), 4.2),
        ] {
            let (d0, d1): (V3, V3) = (l.dir(s * d0.0, d0.1, d0.2), l.dir(s * d1.0, d1.1, d1.2));
            let mut line = vec![b[i]];
            for t in linspace(0.0, 1.0, 8) {
                line.push(line[line.len() - 1] + d0.lerp(d1, t).unit() * (len / 8.0));
            }
            let r: Vec<f64> = linspace(1.0, 0.0, line.len()).map(|t| cfg.pick(0.38, 0.6) + 0.36 * t).collect();
            ops.push(add(Tube::new(&line, &r, true), 0.35));
            if i == 27 && s < 0.0 {
                perch = line[line.len() - 1];
            }
        }
    }
    f.apply_ops(&ops);
    perch
}

/// Wren with its tail cocked and its beak open, feet at p, looking along `dir`.
fn wren(cfg: &Cfg, p: V3, dir: V3) -> Vec<Op> {
    let l = Local::new(p + UP * 1.15, basis(UP, -dir), 1.0); // local -y: the way it looks
    let r = cfg.r_feature(0.32);
    let mut ops = vec![
        add(l.cone([0.0, 0.0, -1.2], [0.0, 0.0, 0.0], 0.62, 0.7), 0.2),
        add(l.ell_r([0.0, 0.1, 0.2], [1.15, 1.5, 1.15], rot(-25.0, 0.0, 0.0)), 0.3),
        add(l.sphere([0.0, -1.15, 1.35], 0.92), 0.3),
        add(l.cone([0.0, -1.9, 1.62], [0.0, -2.75, 2.0], r, cfg.tip(0.16)), 0.1),
        add(l.cuboid_r([0.0, 1.75, 1.35], [0.5, 1.15, 0.34], 0.15, rot(58.0, 0.0, 0.0)), 0.25),
    ];
    if !cfg.fdm {
        ops.push(add(l.cone([0.0, -1.85, 1.3], [0.0, -2.65, 1.3], r, 0.16), 0.08)); // the beak is shut on FDM
    }
    for s in [-1.0, 1.0] {
        ops.push(add(l.ell_r([s * 0.95, 0.35, 0.3], [0.35, 1.15, 0.7], rot(-20.0, 0.0, 0.0)), 0.08)); // wings
        ops.push(sub(l.sphere([s * 0.78, -1.55, 1.6], 0.2), 0.03));
    }
    ops
}

/// A pair of drawers hanging from its waistband at `l`: x across, z up, the cloth waving in y.
fn drawers(cfg: &Cfg, l: Local, len: f64) -> Vec<Op> {
    let t = cfg.pick(0.56, 0.66); // half thickness
    let cloth = move |p: V3| {
        let q = l.local(p);
        let (x, z) = (q[0], q[2]);
        let seat = (x.abs() - (2.35 - 0.12 * z)).max(z).max(-0.42 * len - z);
        let k = ((-0.25 * len - z) / (0.75 * len)).clamp(0.0, 1.0);
        let legs = (x.abs() - 1.55 - 0.75 * k).abs() - (1.2 - 0.12 * k);
        let legs = legs.max(-len - z).max(z + 0.25 * len);
        let flat = smin(seat, legs, 0.25);
        let drop = (-z / len).clamp(0.0, 1.0);
        let y = q[1] - drop * (0.55 * (1.5 * x + 1.0).sin() + 0.35 * (2.9 * x - z).sin());
        // waistband, cuffs and the seam of the fly stand out
        let hem = 0.17 * smoothstep(-1.0, -0.8, z) + 0.17 * smoothstep(-len + 1.0, -len + 0.8, z);
        let fly = 0.12 * (1.0 - (x.abs() / 0.35).powi(4)).max(0.0) * smoothstep(-0.42 * len, -0.38 * len, z);
        let (a, b) = (flat + 0.2, y.abs() - t - hem - fly + 0.2);
        0.8 * (a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - 0.2)
    };
    let (a, b) = (l.p(-4.2, -2.0, -len - 0.5), l.p(4.2, 2.0, 0.6));
    let m = V3::splat(1.6);
    let mut ops = vec![add(Func(cloth, a.min(b) - m, a.max(b) + m), 0.1)];
    for z in [-1.7, -2.9] {
        ops.push(add(l.ell([0.0, -t - 0.2, z], [0.32, 0.25, 0.32]), 0.03)); // buttons
    }
    ops
}

/// The washing line between the antlers, what hangs on it, and its loose end down the left flank.
fn washing(cfg: &Cfg, f: &mut Field) {
    let r = cfg.pick(0.45, 0.58);
    let (a, b) = (beam(-1.0)[25], beam(1.0)[25]);
    let line: Vec<V3> = linspace(0.0, 1.0, 17).map(|t| a.lerp(b, t) - UP * 1.1 * (4.0 * t * (1.0 - t))).collect();
    let mut ops = vec![add(Tube::new(&line, &[r; 17], true), 0.1)];
    for (s, p) in [(-1.0, a), (1.0, b)] {
        // two turns round the beam
        let line = beam(s);
        let d = (line[27] - line[23]).unit();
        for k in [-0.45, 0.45] {
            ops.push(add(Ring(p + d * k, (d + UP * 0.2 * k).unit(), 0.75, r), 0.08));
        }
    }
    let across = (b - a).unit();
    let m = basis(UP, V3::default() - across.cross(UP)); // x along the line, -y to the front
    let mid = a.lerp(b, (0.3 - a[0]) / (b[0] - a[0])) - UP * 1.0; // over the backbone
    // the legs of the drawers end on the elk's back
    let back = f.surface_point(above(mid[0], mid[1] + 1.2, 16.0), UP, 9.0).map_or(H + 21.0, |p| p[2]);
    let len = mid[2] - back + 0.5;
    ops.extend(drawers(cfg, Local::new(mid + UP * 0.1, m * rot(6.0, 0.0, 0.0), 1.0), len));
    let peg = |p: V3, ops: &mut Vec<Op>| {
        ops.push(add(Cuboid(p + UP * 0.1, v(0.42, 0.85, 1.05), 0.12, m), 0.05));
        ops.push(sub(Cone(p + m * v(-0.8, 0.0, 1.15), p + m * v(0.8, 0.0, 1.15), 0.18, 0.18), 0.05));
    };
    for x in [-1.9, 1.9] {
        peg(mid + across * x, &mut ops);
    }
    // the sock, toe to the front
    let s = Local::new(a.lerp(b, 0.14) - UP * 0.5, m, 1.0);
    ops.extend([
        add(s.cone([0.0, 0.0, 0.0], [0.0, 0.25, -3.6], 0.85, 0.8), 0.1),
        add(s.cone([0.0, 0.35, -3.9], [0.0, -1.9, -4.9], 0.92, 0.78), 0.3),
        add(Ring(s.p(0.0, 0.0, -0.4), UP, 0.72, 0.36), 0.08),
        add(Ring(s.p(0.0, 0.1, -1.7), UP, 0.66, 0.3), 0.06),
        add(Ring(s.p(0.0, 0.2, -2.8), UP, 0.64, 0.3), 0.06),
    ]);
    peg(s.p(0.0, 0.0, 0.5), &mut ops);
    f.apply_ops(&ops);
    // the loose end: from the left beam over the withers and down behind the shoulder to the ground
    let mut end = vec![b, b + v(-0.7, 1.2, -2.6), b + v(-2.4, 2.6, -6.4)];
    for (y, z, deg) in [(2.2, 15.8, 62.0f64), (2.8, 15.8, 40.0), (3.4, 15.6, 15.0), (3.6, 15.4, -12.0), (3.4, 15.0, -38.0)] {
        let d = v(deg.to_radians().cos(), 0.0, deg.to_radians().sin());
        if let Some(p) = f.surface_point(above(0.0, y, z), d, 8.0) {
            end.push(p + d * 0.2);
        }
    }
    end.extend([above(4.2, 3.6, 7.4), above(5.0, 4.4, 3.4), above(6.0, 5.6, 0.5), above(8.0, 7.6, 0.35), above(9.2, 10.4, 0.35), above(7.6, 13.4, 0.35), above(8.6, 16.6, 0.4)]);
    let (pts, _) = catmull(&end, 90);
    f.add(Tube::new(&pts, &[r; 90], true), 0.12);
}

/// Laundry basket tipped on its side, the wash spilling out toward the front.
fn basket(cfg: &Cfg, f: &mut Field) {
    let axis = v(0.38, -1.0, 0.12).unit(); // from the bottom to the mouth
    let c = above(15.2, 3.2, 3.2);
    let m = basis(axis, UP);
    let (lb, r0, r1) = (5.2, 2.75, 3.75);
    let weave = cfg.pick(0.13, 0.16);
    let wall = move |p: V3| {
        let q = m.inv(p - c);
        let (rad, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let r = r0 + (r1 - r0) * (q[2] / lb).clamp(0.0, 1.0);
        let row = (q[2] / 0.75).floor();
        let over = (9.0 * a + PI * row).sin() * (PI * q[2] / 0.75).sin().abs();
        let (outer, inner) = (rad - r - weave * over, rad - r + 0.95);
        0.85 * outer.max(-inner.max(0.9 - q[2])).max(-q[2]).max(q[2] - lb)
    };
    let e = V3::splat(6.8);
    let mut ops = vec![add(Func(wall, c - e, c + e), 0.05)];
    ops.push(add(Ring(c + axis * lb, axis, r1 - 0.4, 0.62), 0.08));
    ops.push(add(Ring(c + axis * 0.2, axis, r0 - 0.35, 0.55), 0.1));
    // the wash: crumpled linen, creased along a noise
    let n = Arc::new(Noise3::new(1.5, SEED + 70));
    for (y, x, z, rad) in [(3.2, 0.0, -0.8, v(2.5, 1.7, 2.4)), (6.0, 0.4, -1.9, v(2.6, 1.0, 2.2)), (8.2, -0.7, -2.5, v(1.9, 0.75, 1.9))] {
        let n = n.clone();
        ops.push(add(Displace(Ellipsoid(c + m * v(x, z, y), rad, m), move |p: V3| 0.4 * (n.at(p).abs() * 2.0).min(1.0) - 0.15, 0.4), 0.2));
    }
    f.apply_ops(&ops);
}

/// Snapped clothes prop, mossy log, mushrooms, grass and fallen leaves.
fn forest_floor(cfg: &Cfg, f: &mut Field, r_top: f64) {
    let mut rng = Rng::new(SEED);
    let mut ops: Vec<Op> = Vec::new();
    // the prop: a pole with a forked end, broken in the middle
    let (a, b, c) = (above(-3.6, 19.8, 0.75), above(4.4, 18.6, 0.75), above(12.6, 14.8, 0.8));
    ops.push(add(Cone(a, b, 0.72, 0.76), 0.1));
    ops.push(add(Cone(b + v(1.6, -1.1, 0.25), c, 0.76, 0.72), 0.1));
    for (p, d) in [(b, (b - a).unit()), (b + v(1.6, -1.1, 0.25), (b - c).unit())] {
        for (y, z, l) in [(0.3, 0.25, 0.9), (-0.3, 0.1, 1.3), (0.0, -0.3, 0.7)] {
            ops.push(add(Cone(p + v(0.0, y, z), p + v(0.0, y, z) + d * l, 0.42, cfg.r_feature(0.3)), 0.05));
        }
    }
    for (dy, l) in [(0.75, 2.3), (-0.65, 2.0)] {
        ops.push(add(Cone(a, a + v(-1.0, dy, 0.15) * l, 0.66, cfg.r_haft(0.5)), 0.15));
    }
    // the log, its bark in long ridges, the cut end toward the front
    let (p, q) = (above(-14.2, -9.8, 1.7), above(-17.0, 4.4, 1.5));
    let m = basis(q - p, UP);
    let n = Noise3::new(1.0, SEED + 80);
    let ridge = move |x: V3| {
        let y = m.inv(x - p);
        let rad = y[0].hypot(y[1]);
        let o = v(y[0], y[1], 0.0) * (2.6 / rad.max(0.3));
        0.42 * smoothstep(1.3, 1.9, rad) * (1.0 - n.at(v(o[0], o[1], y[2] / 6.0)).abs() * 2.6).max(0.0) - 0.12
    };
    ops.push(add(Displace(Disc { a: p, b: q, ra: 2.3, rb: 2.05, ease: 0.3 }, ridge, 0.4), 0.1));
    let ax = (q - p).unit();
    for r in [0.7, 1.45] {
        ops.push(sub(Ring(p, ax, r, 0.22), 0.05));
    }
    ops.push(add(Cone(p.lerp(q, 0.62), p.lerp(q, 0.62) + v(-1.2, 0.2, 3.0), 0.85, 0.62), 0.4));
    let moss = Noise3::new(0.7, SEED + 81);
    let cover = Ellipsoid(p.lerp(q, 0.36) + UP * 1.25, v(1.9, 1.35, 3.4), m);
    ops.push(add(Displace(cover, move |x: V3| 0.22 * moss.at(x), 0.25), 0.25));
    for (t, s, lean) in [(0.8, 1.7, 0.35), (0.92, 1.25, -0.3)] {
        ops.extend(mushroom(cfg, p.lerp(q, t) + UP * 1.7, v(lean, 0.0, 1.0), s));
    }
    for (x, y, s) in [(-11.0, -4.2, 1.9), (-10.0, -6.2, 1.35)] {
        ops.extend(mushroom(cfg, above(x, y, 0.0), v(0.12, -0.1, 1.0), s));
    }
    // grass, thickest at the log and the edge
    for (x, y) in [(-11.8, -12.4), (-18.6, -5.4), (-19.2, 1.6), (-13.4, 7.4), (-15.4, 13.6), (-8.6, 15.4), (11.6, -16.6), (17.6, -9.4), (7.0, -19.6), (20.6, 5.6), (15.4, 11.8), (-5.8, -20.6), (0.6, 14.8)] {
        let k = cfg.choose(8, 5);
        for i in 0..k {
            let a = 2.0 * PI * (f64::from(i) + rng.uniform(-0.3, 0.3)) / f64::from(k);
            let o = v(a.cos(), a.sin(), 0.0);
            let (h, lean) = (rng.uniform(1.9, 3.3), rng.uniform(0.3, 0.8));
            let root = above(x, y, -0.3) + o * 0.28;
            let mid = root + UP * h * 0.6 + o * h * lean * 0.3;
            let tip = mid + UP * h * 0.35 + o * h * lean * 0.7;
            ops.push(add(limb(&[root, mid, tip], &[cfg.pick(0.52, 0.62), cfg.pick(0.48, 0.58), cfg.pick(0.34, 0.52)], 5), 0.12));
        }
    }
    for (x, y) in [(3.6, -12.4), (-6.2, -13.4), (8.8, -11.8), (-8.4, 2.4), (-7.4, 9.4), (10.8, 19.0), (19.6, -4.4), (-3.0, 4.2), (13.8, -13.0)] {
        let a = rng.uniform(0.0, 2.0 * PI);
        ops.push(add(Leaf::new(above(x, y, 0.12), v(a.cos(), a.sin(), 0.1).unit(), UP, rng.uniform(3.2, 4.2), rng.uniform(1.25, 1.55), cfg.pick(0.36, 0.5), 0.3), 0.1));
    }
    // nothing of this may stand over the rim
    let mut g = Field::new(f.lo, v(-f.lo[0], -f.lo[1], H + 7.5), f.h);
    g.apply_ops(&ops);
    g.within(r_top - 0.3);
    let ([_, fy, fz], [gx, gy, gz]) = (f.n, g.n);
    for x in 0..gx {
        for y in 0..gy {
            for z in 0..gz {
                let d = &mut f.d[(x * fy + y) * fz + z];
                *d = d.min(g.d[(x * gy + y) * gz + z]);
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(above(-r_top - 0.5, -r_top - 0.5, -0.8), above(r_top + 0.5, r_top + 0.5, 46.0), cfg.vox(cfg.pick(0.135, 0.15)));
    elk(cfg, &mut f);
    let withers = f.surface_point(above(0.0, -2.8, 17.0), UP, 8.0).ok_or("no withers")?[2] - H;
    let perch = antlers(cfg, &mut f);
    washing(cfg, &mut f);
    f.apply_ops(&wren(cfg, perch, v(0.75, -0.7, 0.0).unit()));
    basket(cfg, &mut f);
    forest_floor(cfg, &mut f, r_top);
    let mut built: Built = on_base(cfg, f, DIAM, Style::Earth, SEED)?.into();
    built.info.push(("top", withers));
    Ok(built)
}
