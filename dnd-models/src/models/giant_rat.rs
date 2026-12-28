//! Giant Rat (#66), Small, 25 mm base: a brown (sewer) rat scaled up, crouched low on all fours with the
//! head lowered and turned a little to its right, sniffing and snarling; the long tail lies on the sewer
//! cobbles around its left side.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, rot, v};
use crate::kits::common::arclen;
use crate::kits::fur::{LockFur, fur_pass, leg_ops};
use crate::kits::parts::paw_frame;
use crate::kits::rat::{ear_ops, foot_ops, head_ops, head_surface_details, tail_ops as tail_scales, transport_frames};
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Sphere, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Forefoot planted on the ground: small palm from the wrist c forward along f, four splayed
/// fingers and a thumb nub on the inner side. Returns (body ops, detail ops).
fn hand_ops(cfg: &Cfg, c: V3, f: V3, length: f64, width: f64) -> (Vec<Op>, Vec<Op>) {
    let mm = paw_frame(f, UP); // columns: side, forward, up
    let pp = |q: V3| c + mm * q;
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.push(add(Ellipsoid(pp(v(0.0, length * 0.45, 0.3)), v(width / 2.0, length * 0.55, 0.3), mm), 0.1));
    let fingers = [v(-0.3, -32.0, 0.55), v(-0.1, -10.0, 0.72), v(0.1, 10.0, 0.72), v(0.3, 32.0, 0.55)];
    for V3([x, a, ln]) in fingers.iter().copied() {
        let b = pp(v(x * width, length * 0.8, 0.26));
        let d = mm * v(a.to_radians().sin(), a.to_radians().cos(), -0.25).unit();
        let tip = b + d * ln;
        body.push(add(Cone(b, tip, cfg.r_feature(0.17), cfg.r_feature(0.15)), 0.08));
        det.push(add(Cone(tip + d * 0.02, tip + d * 0.3 + v(0.0, 0.0, -0.18), cfg.r_feature(0.12), cfg.tip(0.05)), 0.03));
    }
    (body, det)
}

/// Centre line of the tail: back and down out of the rump to the cobbles, then lying on the ground
/// around the rat's left side toward the front. Catmull-Rom through control points.
fn tail_curve() -> Vec<V3> {
    let (_, hh, _) = base_dims(25.0);
    let g = hh + 0.15;
    let ctrl = vec![
        v(0.0, 6.3, g + 3.3),
        v(0.2, 7.9, g + 2.3),
        v(0.6, 9.3, hh + 1.25),
        v(2.3, 10.2, hh + 0.95),
        v(5.0, 9.4, hh + 0.85),
        v(7.4, 7.0, hh + 0.75),
        v(8.8, 3.8, hh + 0.68),
        v(9.25, 0.4, hh + 0.62),
        v(8.7, -3.0, hh + 0.58),
        v(7.3, -5.9, hh + 0.56),
        v(5.3, -7.9, hh + 0.62),
        v(3.5, -8.6, hh + 0.85),
    ];
    spline(&ctrl, 8)
}

/// The naked scaly tail, and sparse short hairs lying along it out of its scale rings (resin only).
fn tail_ops(cfg: &Cfg, seed: u64) -> (Vec<Op>, Vec<Op>) {
    let pts = tail_curve();
    let n = pts.len();
    let s = arclen(&pts);
    let (pitch, amp) = (cfg.pick(0.28, 0.7), cfg.pick(0.05, 0.08));
    let r_tip = cfg.r_haft(0.45) + amp; // groove floor stays at the haft minimum
    let radius = move |t: f64| r_tip + (1.2 - r_tip) * (1.0 - t).powf(1.7); // thick root, strong taper to a fine tip
    let nn = transport_frames(&pts);
    let ops = tail_scales(&pts, radius, pitch, amp, cfg.choose(14, 0));
    // sparse short hairs lying along the tail, out of the ring edges (resin only: far below FDM detail)
    let mut hairs = Vec::new();
    if !cfg.fdm {
        let mut rng = Rng::new(seed);
        for k in (4..n - 8).step_by(3) {
            let tt = (pts[k + 1] - pts[k]).unit();
            let a = rng.uniform(0.0, 2.0 * PI);
            let nk = nn[k.min(nn.len() - 1)];
            let u = (nk * a.cos() + tt.cross(nk) * a.sin()).unit();
            if u[2] < -0.3 {
                // not on the underside, against the cobbles
                continue;
            }
            let p0 = pts[k] + u * (radius(s[k] / s[n - 1]) - 0.05);
            hairs.push(add(Cone(p0, p0 + tt * 0.55 + u * 0.06, 0.1, 0.06), 0.03));
        }
    }
    (ops, hairs)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 31;
    let diam = 25.0;
    let (_, hh, _) = base_dims(diam);
    let h = cfg.vox(0.075);
    let g = hh + 0.15;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // torso: long and low, the back arching up to a heavy rump
    // rump loin, top of the arch thorax belly tail root furred sheath over the tail root
    ops.push(add(Ellipsoid(v(0.0, 3.5, g + 3.85), v(2.9, 3.2, 3.05), M3::ID), 0.0));
    ops.push(add(Ellipsoid(v(0.0, 0.6, g + 3.95), v(2.45, 3.1, 2.75), M3::ID), 1.1));
    ops.push(add(Ellipsoid(v(0.0, -2.5, g + 3.2), v(2.0, 2.6, 2.15), M3::ID), 1.0));
    ops.push(add(Ellipsoid(v(0.0, 0.2, g + 2.5), v(2.05, 3.4, 1.6), M3::ID), 0.8));
    ops.push(add(Ellipsoid(v(0.0, 6.1, g + 3.35), v(1.45, 1.3, 1.5), M3::ID), 0.7));
    ops.push(add(Cone(v(0.0, 6.4, g + 3.25), v(0.12, 7.5, g + 2.6), 1.35, 1.2), 0.5));
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 2.0, 3.3, g + 2.8), v(1.35, 2.45, 2.05), rot(-22.0, 0.0, 0.0)), 0.8)); // haunches
        ops.push(add(Ellipsoid(v(sx * 1.55, -2.6, g + 2.9), v(0.95, 1.35, 1.45), rot(-20.0, 0.0, 0.0)), 0.6)); // shoulders
    }
    // neck and head, lowered and turned a little to the rat's right: sniffing, snarling
    let head_c = v(-0.35, -6.1, g + 4.5);
    let head_r = rot(16.0, 0.0, -11.0);
    ops.push(add(Cone(v(0.0, -2.9, g + 3.6), v(-0.25, -5.3, g + 4.4), 2.0, 1.75), 0.9)); // neck
    let (hb, hd, info) = head_ops(cfg, head_c, head_r, 1.16);
    ops.extend(hb);
    det.extend(hd);
    // legs (front: shoulder, elbow, wrist; hind: hip, knee, heel)
    let legs = [
        (vec![v(1.6, -2.7, g + 2.7), v(1.8, -2.45, g + 1.35), v(1.85, -4.15, g + 0.45)], vec![0.95, 0.7, 0.45]),
        (vec![v(2.15, 3.8, g + 3.1), v(2.5, 1.9, g + 1.9), v(2.35, 5.2, g + 0.55)], vec![1.45, 0.85, 0.48]),
        (vec![v(-1.6, -2.7, g + 2.7), v(-1.75, -2.2, g + 1.35), v(-1.75, -3.6, g + 0.45)], vec![0.95, 0.7, 0.45]),
        (vec![v(-2.15, 3.8, g + 3.1), v(-2.5, 1.7, g + 1.9), v(-2.35, 5.0, g + 0.55)], vec![1.45, 0.85, 0.48]),
    ];
    for leg in [2, 0, 3, 1] {
        let (jt, r) = &legs[leg];
        ops.extend(leg_ops(jt, &r.iter().copied().map(|x| cfg.r_haft(x)).collect::<Vec<_>>(), 0.25, &[]));
    }
    let hands = Pair([[v(1.85, -4.15, g - 0.12), v(0.15, -1.0, 0.0)], [v(-1.75, -3.6, g - 0.12), v(-0.2, -1.0, 0.0)]]);
    let feet = Pair([[v(2.35, 5.45, g - 0.12), v(0.1, -1.0, 0.0)], [v(-2.35, 5.25, g - 0.12), v(-0.12, -1.0, 0.0)]]);
    for [c, fdir] in [hands[-1.0], hands[1.0]] {
        let (b, d) = hand_ops(cfg, c, fdir, 0.75, 0.85);
        ops.extend(b);
        det.extend(d);
    }
    for [c, fdir] in [feet[-1.0], feet[1.0]] {
        let (b, d) = foot_ops(cfg, c, fdir, 3.1, 1.15);
        ops.extend(b);
        det.extend(d);
    }
    // thumb nubs on the inner side of each hand
    for sx in [-1.0, 1.0] {
        let [c, fdir] = hands[sx];

        let mm = paw_frame(fdir, UP);
        let p = c + mm * v(0.0, 0.35, 0.22) + v(-sx * 0.42, 0.0, 0.0);
        ops.push(add(Sphere(p, cfg.r_feature(0.2)), 0.08));
    }
    // field sized to the body
    let boxes = ops.iter().chain(&det).filter(|o| !o.cut).map(|o| o.prim.bbox());
    let (lo, hi) = boxes.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap();
    let (lo, hi) = (lo - V3::splat(1.4), hi + V3::splat(1.6));
    let mut f = Field::new(lo, hi, h);
    f.apply_ops(&ops); // windows sized to the largest later blend radius (#99)
    // coarse directional lock fur: from the nose back over the body; short on the head and legs,
    // longest over the rump

    let loo = legs.iter().map(|(jt, _)| (jt[1], jt[2], 0.75)).collect::<Vec<_>>();
    let up = legs.iter().map(|(jt, _)| (jt[0], jt[1], 1.1)).collect::<Vec<_>>();
    // muzzle crown, cheeks nape, shoulders along the spine rump: guard hairs upper legs: down lower legs: short and close belly
    let regions = vec![
        LockFur::plain(&[(info.muzzle.0, info.muzzle.1, 0.9)], head_r * v(0.0, 1.0, 0.15), 0.16, 0.3, 0.035, seed),
        LockFur::plain(
            &[(info.brow, info.skull, 1.6), (head_c + head_r * v(0.0, 0.3, -0.8), head_c + head_r * v(0.0, -1.5, -0.6), 1.0)],
            head_r * v(0.0, 1.0, 0.1),
            0.22,
            0.5,
            0.06,
            seed + 1,
        ),
        LockFur::plain(&[(v(0.0, -4.6, g + 3.9), v(0.0, -2.0, g + 4.9), 1.9)], v(0.0, 1.0, -0.15), 0.3, 0.8, 0.09, seed + 2),
        LockFur::plain(&[(v(0.0, -1.5, g + 6.0), v(0.0, 3.0, g + 6.6), 1.9)], v(0.0, 1.0, -0.1), 0.3, 1.4, 0.095, seed + 3),
        LockFur::plain(&[(v(0.0, 3.2, g + 5.5), v(0.0, 6.2, g + 4.4), 2.9)], v(0.0, 0.75, -0.65), 0.36, 1.7, 0.11, seed + 4),
        LockFur::plain(&up, v(0.0, 0.25, -1.0), 0.28, 0.7, 0.08, seed + 5),
        LockFur::plain(&loo, v(0.0, 0.1, -1.0), 0.2, 0.35, 0.035, seed + 6),
        LockFur::plain(&[(v(0.0, -2.5, g + 1.2), v(0.0, 2.5, g + 1.1), 1.6)], v(0.0, 0.5, -0.85), 0.26, 0.6, 0.06, seed + 7),
    ];
    // flanks: back and down, sleek and long
    let body_fur = LockFur::plain(&[], v(0.0, 0.85, -0.5), 0.3, 1.4, 0.09, seed + 8);
    let mut quiet = vec![(info.muzzle.1, info.nose, 0.65), (info.jaw.0, info.jaw.1, 0.55)];
    quiet.extend([-1.0, 1.0].map(|s| (hands[s][0], hands[s][0] + v(0.0, 0.0, 0.3), 1.1)));
    quiet.extend([-1.0, 1.0].map(|s| (feet[s][0], feet[s][0] + v(0.0, -2.2, 0.1), 1.0)));
    fur_pass(&mut f, &regions, &body_fur, &quiet, 0.7);
    f.apply_each(&det);
    f.apply_each(&ear_ops(cfg, head_c, head_r, 1.16));
    head_surface_details(cfg, &mut f, &info, head_c, head_r);
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    // crown, top of the arched back
    let probes = [head_c, v(0.0, 0.0, g + 3.0), v(0.0, 1.5, g + 3.0), v(0.0, 3.0, g + 3.0)]; // the back is the highest
    let head_top = probes.iter().filter_map(|&o| f.surface_point(o, UP, 40.0)).map(|p| p[2]).fold(f64::MIN, f64::max) - hh;
    // tail: own field (lock fur stops at the root), root buried in the rump
    let (tops, hairs) = tail_ops(cfg, seed);
    let mut tail = Field::from_ops(&tops, cfg.vox(0.05), 0.4);
    tail.apply_each(&hairs);
    tail.floor(hh - 0.6);
    let base = textured_base(diam, Style::Cobblestone, seed, cfg)?;
    figure(base.union(&tail.to_solid()?).union(&m_body), &[("head_top", head_top)])
}
