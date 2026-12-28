//! Flaming Skeleton, Medium, 25 mm base: a burning dead man striding out of its crypt, a flame scepter swung up in
//! the right fist, a ball of fire swelling in the open left hand and about to be thrown, jaw wide.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, basis, frame, linspace, rot, v};
use crate::kits::anatomy::{Curtain, arm, carpal_ops, chest_back, curtain_ops, foot_ops, grip, leg, trunk};
use crate::kits::common::grain;
use crate::kits::monster::undead::ik;
use crate::kits::monster::undead::{rf, skull_ops};
use crate::kits::sculpt::Boulder;
use crate::kits::skeleton::shoulder;
use crate::kits::undead::even;
use crate::kits::undead::spline;
use crate::kits::{bones};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Local, Op, Sphere, Tube, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// The tongues trail back from the stride.
const WIND: V3 = V3([0.1, 0.75, 0.0]);
/// One tongue of flame: swells a little above its root, then tapers evenly to a point along an S-curve.
fn fire(cfg: &Cfg, root: V3, d: V3, ll: f64, r0: f64, rng: &mut Rng, sway: f64) -> Op {
    let tip: f64 = cfg.pick(0.3, 0.54);
    let d = d.unit();
    let s = (d.cross(v(0.35, 0.2, 1.0)) + V3::splat(0.001)).unit();
    let a = rng.uniform(0.0, 6.28);
    let s = (s * a.cos() + d.cross(s) * a.sin()).unit();
    let pp = vec![
        root,
        root + d * 0.33 * ll + s * sway * 0.7 * ll,
        root + d * 0.68 * ll - s * sway * 0.6 * ll,
        root + d * ll + s * sway * 0.5 * ll,
    ];
    let qq = spline(&pp, 6);
    let m = qq.len() - 1;
    let rs = (0..m + 1)
        .map(|i| {
            tip.max(
                r0 * (1.0 + 0.22 * (PI * (1.7 * i as f64 / m as f64).min(1.0)).sin()) * (1.0 - i as f64 / m as f64).powf(0.72),
            )
        })
        .collect::<Vec<_>>();
    add(Tube::new(&qq, &rs, true), 0.14)
}

/// A tongue with n - 1 shorter ones splitting off round its root.
fn blaze(cfg: &Cfg, root: V3, d: V3, ll: f64, r0: f64, rng: &mut Rng, n: usize, spread: f64) -> Vec<Op> {
    let mut ops = vec![fire(cfg, root, d, ll, r0, rng, 0.16)];
    let (u, vv, w) = frame(d, UP);
    let a0 = rng.uniform(0.0, 6.28);
    for i in 0..n - 1 {
        let a = a0 + 2.0 * PI * i as f64 / (n as f64 - 1.0);
        let q = u * a.cos() + vv * a.sin();
        let len = ll * rng.uniform(0.45, 0.72);
        ops.push(fire(cfg, root + q * r0 * 0.5, w + q * spread, len, r0 * 0.75, rng, 0.16));
    }
    ops
}

/// Bones of an open hand from the wrist W: fingers along fd, spread and curling toward the palm normal nrm.
fn open_hand(cfg: &Cfg, ww: V3, fd: V3, nrm: V3, thumb: f64) -> Vec<Op> {
    let fd = fd.unit();
    let nrm = (nrm - fd * nrm.dot(fd)).unit();
    let a = fd.cross(nrm) * thumb; // toward the thumb
    let mut ops = carpal_ops(cfg, ww, a, fd);
    for (i, t) in [-1.0, -0.35, 0.33, 1.0].into_iter().enumerate() {
        let g = (fd + a * t * 0.42).unit();
        let kk = ww + fd * 1.45 + a * t * 0.85;
        let ln = [0.82, 0.98, 1.03, 0.93][i];
        let pp = vec![kk, kk + (g * 0.88 + nrm * 0.42) * ln, kk + (g * 1.25 + nrm * 1.2) * ln, kk + (g * 1.2 + nrm * 1.95) * ln];
        ops.push(add(Cone(ww + a * t * 0.4, kk, rf(cfg, 0.26), rf(cfg, 0.3)), 0.08));
        for (j, (p, q)) in pp.windows(2).map(|w| (w[0], w[1])).enumerate() {
            ops.extend([
                add(Sphere(p, rf(cfg, 0.37) - 0.02 * j as f64), 0.06),
                add(Cone(p, q, rf(cfg, 0.3), rf(cfg, 0.25)), 0.05),
            ]);
        }
    }
    let tt = vec![ww + a * 0.5, ww + a * 1.35 + fd * 0.55 + nrm * 0.35, ww + a * 1.85 + fd * 0.95 + nrm * 1.15];
    for (p, q) in tt.windows(2).map(|w| (w[0], w[1])) {
        ops.extend([add(Sphere(q, rf(cfg, 0.34)), 0.06), add(Cone(p, q, rf(cfg, 0.31), rf(cfg, 0.28)), 0.05)]);
    }
    ops
}

fn r(cfg: &Cfg, r: f64) -> f64 {
    cfg.pick(r, r.max(0.54))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1127;
    let diam = 25.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.104, 0.109));
    let zz = |z: f64| hh + z;
    let ground = hh + 0.1;
    let mut rng = Rng::new(seed);
    // trunk: leaning into the stride, chest opened toward the raised scepter
    let (pel_c, pel_r, pel_s) = (v(0.0, 0.9, zz(15.2)), rot(-3.0, 2.0, 10.0), 1.05);
    let (chest_c, chest_r, chest_s) = (v(0.1, -0.2, zz(21.6)), rot(8.0, 5.0, -14.0), 1.1);
    let (skull_c, skull_r, skull_s) = (v(0.35, -1.0, zz(28.2)), rot(-4.0, 5.0, 8.0), 1.0);
    let chest = (chest_c, chest_r, chest_s);
    let (mut ops, hip) = trunk(cfg, (pel_c, pel_r, pel_s), chest, (skull_c, skull_r, skull_s), 30.0);
    let back = chest_back(chest_r);
    // legs: a long stride, right foot forward, left foot pushing off on the ball
    let mut heels = Vec::new();
    for (sx, ball, fw, lift) in
        [(-1.0, v(-2.6, -5.3, 0.0), v(-0.1, -1.0, 0.0), 0.0), (1.0, v(2.5, 4.6, 0.0), v(0.22, -1.0, 0.0), 30.0)]
    {
        let (fo, aa) = foot_ops(cfg, ball, fw, ground, v(-sx, 0.0, 0.0), lift);
        let hp = hip.hips[sx];
        let kk = ik(hp, aa, 7.05, 6.75, v(sx * 0.25, -1.0, 0.15));
        ops.extend(leg(cfg, hp, kk, aa, v(sx, 0.0, 0.0), v(0.0, -1.0, 0.0)));
        ops.extend(fo);
        heels.push(aa);
    }
    // arms: right swung up with the scepter, left low and forward with the fireball
    let mut arms = Pair([(V3::default(), V3::default()); 2]);
    for (sx, mut ww, pole) in
        [(-1.0, v(-7.3, -1.7, zz(28.0)), v(-1.0, 0.4, -0.9)), (1.0, v(5.0, -5.6, zz(20.6)), v(0.9, 0.7, -0.8))]
    {
        let ss = shoulder(chest_c, chest_r, chest_s, sx);
        let ll = 4.9 + 4.2;
        if (ww - ss).len() > 0.96 * ll {
            ww = ss + (ww - ss).unit() * 0.96 * ll;
        }
        let ee = ik(ss, ww, 4.9, 4.2, pole);
        ops.extend(arm(cfg, ss, ee, ww, v(sx, 0.0, 0.0)));
        arms[sx] = (ee, ww);
    }
    let mut f = Field::new(v(-r_b, -r_b, hh - 0.8), v(r_b, r_b, zz(44.0)), h);
    f.apply_ops(&ops);
    // heat cracks scored into the bone
    let (rough, cracks) = (Noise3::new(0.45, seed), Noise3::new(1.5, seed + 1));
    let face = skull_c + skull_r * v(0.0, -1.8, -0.9);
    f.map(|p, d| {
        if d.abs() >= 0.3 {
            return d;
        }
        let from_crack = cracks.at(p).abs() + if (p - face).len() < 2.4 { 1.0 } else { 0.0 }; // not on the face
        d + 0.025 * rough.at(p) + cfg.pick(0.13, 0.05) * (1.0 - from_crack / 0.055).clamp(0.0, 1.0)
    });
    // scepter
    let (ee, ww) = arms[-1.0];
    let fdir = (ww - ee).unit();
    let gg = ww + fdir * 1.15;
    let ax = v(-0.16, -0.3, 1.0).unit();
    let rh = cfg.r_haft(0.46);
    let (foot, top) = (gg - ax * 3.6, gg + ax * 5.0);
    let mut g = vec![
        add(Cone(foot, top, rh, rh), 0.0),
        add(Sphere(foot, 0.78), 0.12),
        add(Cone(foot - ax * 0.4, foot - ax * 1.15, 0.5, r(cfg, 0.24)), 0.12),
    ];
    for t in [0.32, 0.36, 0.72, 0.84, 0.88] {
        let q = foot + (top - foot) * t;
        if (q - gg).len() > 1.6 {
            g.push(add(Cone(q - ax * 0.1, q + ax * 0.1, rh + 0.2, rh + 0.2), 0.08));
        }
    }
    g.push(add(Cone(top - ax * 0.5, top + ax * 0.45, 0.62, 1.05), 0.12));
    g.push(add(Cone(top + ax * 0.3, top + ax * 0.55, 1.12, 1.12), 0.08));
    let (u, vv, _) = frame(ax, UP);
    for i in 0..4 {
        // hooked prongs of the cage
        let a = PI / 4.0 + PI / 2.0 * i as f64;
        let o = u * a.cos() + vv * a.sin();
        let pp = vec![
            top + ax * 0.4 + o * 0.8,
            top + ax * 1.1 + o * 1.65,
            top + ax * 2.3 + o * 1.75,
            top + ax * 3.3 + o * 1.15,
            top + ax * 3.9 + o * 1.45,
        ];
        let qq = spline(&pp, 5);
        g.push(add(Tube::new(&qq, &linspace(0.44, r(cfg, 0.32), qq.len()).collect::<Vec<_>>(), false), 0.12));
    }
    g.extend(grip(cfg, gg, ax, ww, rh + 0.12, 4));
    f.apply_ops(&g);
    let mut fires = vec![add(Ellipsoid(top + ax * 1.6, v(1.15, 1.15, 1.45), basis(ax, u)), 0.2)];
    let lean = (UP + WIND * 0.35).unit();
    fires.extend(blaze(cfg, top + ax * 2.0, lean, 6.6, 1.0, &mut rng, 5, 0.35));
    // the fireball, cradled in the left hand, its flames streaming back over the wrist
    let ww = arms[1.0].1;
    let fd = v(0.05, -1.0, 0.12).unit();
    let nr = v(0.0, 0.15, 1.0).unit();
    f.apply_ops(&open_hand(cfg, ww, fd, nr, -1.0));
    let bb = ww + fd * 1.7 + nr * 2.1;
    let nb = Arc::new(Noise3::new(0.9, seed + 4));
    fires.push(add(Displace(Sphere(bb, 1.5), grain([(0.22, &nb)]), 0.25), 0.1));
    for i in 0..9 {
        // tongues swirl round the ball, then stream up and back
        let a = 2.0 * PI * i as f64 / 9.0;
        let o = v(a.cos(), 0.15, a.sin());
        if o[2] < -0.5 {
            continue;
        }
        let len = 2.6 + 1.6 * o[2].max(0.0) + rng.uniform(0.0, 0.8);
        fires.push(fire(cfg, bb + o * 0.9, o * 0.55 + WIND * 0.7 + UP * 0.75, len, 0.62, &mut rng, 0.2));
    }
    // the furnace in the rib cage, licking out between the ribs
    let lc = Local { c: chest_c, r: chest_r, s: chest_s };
    let nf = Arc::new(Noise3::new(1.0, seed + 5));
    fires.push(add(Displace(lc.ell(v(0.0, 0.0, -0.4), v(1.75, 1.35, 2.6), M3::ID), grain([(0.35, &nf)]), 0.4), 0.1));
    for [x, y, z, dx, dy, ll] in [
        [1.4, -0.6, -1.6, 0.8, -0.35, 2.7],
        [-1.4, -0.7, -0.6, -0.8, -0.4, 2.6],
        [0.5, -1.1, -2.3, 0.2, -0.9, 2.6],
        [1.5, 0.5, 0.3, 0.9, 0.5, 3.0],
        [-1.5, 0.5, -1.9, -0.9, 0.5, 3.0],
        [-0.4, -1.0, 0.0, -0.2, -0.8, 2.2],
    ] {
        fires.push(fire(cfg, lc.p(v(x, y, z)), chest_r * v(dx, dy, 0.0) + UP * 0.95 + WIND * 0.3, ll, 0.62, &mut rng, 0.16));
    }
    for [x, y, z, ll] in
        [[2.6, 1.5, 2.7, 4.2], [-2.6, 1.6, 2.7, 3.7], [0.9, 2.2, 1.6, 4.2], [-0.9, 2.2, 0.4, 3.8], [0.3, 2.3, -1.2, 3.4]]
    {
        // off the shoulders and spine
        fires.push(fire(cfg, lc.p(v(x, y, z)), UP + WIND * 1.1, ll, 0.66, &mut rng, 0.16));
    }
    fires.push(fire(cfg, hip.sacrum_top + back * 0.3, UP * 0.8 + WIND * 1.3, 3.4, 0.62, &mut rng, 0.16));
    // the skull ablaze: a mane of fire from the crown and the back of the head
    let ls = Local { c: skull_c, r: skull_r, s: skull_s };
    for [az, el, ll, r] in [
        [0.0_f64, 88.0_f64, 7.2_f64, 0.95_f64],
        [35.0, 62.0, 5.6, 0.85],
        [-35.0, 62.0, 5.9, 0.85],
        [90.0, 52.0, 4.3, 0.75],
        [-90.0, 52.0, 4.0, 0.75],
        [0.0, 38.0, 5.6, 0.9],
        [50.0, 20.0, 4.4, 0.75],
        [-50.0, 20.0, 4.6, 0.75],
        [180.0, 66.0, 4.6, 0.75],
        [140.0, 58.0, 3.7, 0.65],
        [-140.0, 58.0, 3.9, 0.65],
        [0.0, -5.0, 3.6, 0.7],
    ] {
        let (a, e) = (az.to_radians(), el.to_radians());
        let o = v(a.sin() * e.cos(), a.cos() * e.cos(), e.sin());
        let q = ls.p(o.zip(v(1.6, 2.0, 1.75), |a, b| a * b) + v(0.0, 0.3, 0.1));
        fires.push(fire(cfg, q, skull_r * o * 0.45 + UP * 0.95 + WIND * 0.6, ll, r, &mut rng, 0.12));
    }
    // licks from joints and heels
    for (q, ll) in
        [(heels[0] + v(0.0, 0.7, -0.4), 3.2), (heels[1] + v(0.0, 0.6, 0.0), 3.4), (arms[-1.0].0, 2.8), (arms[1.0].0, 2.9)]
    {
        fires.push(fire(cfg, q, UP * 0.9 + WIND, ll, 0.6, &mut rng, 0.16));
    }
    f.apply_ops(&fires);
    // rope belt and charred kilt
    let pp = Local { c: pel_c, r: pel_r, s: pel_s };
    let (al, ar, cl, cr) = (hip.asis[1.0], hip.asis[-1.0], hip.crest[1.0], hip.crest[-1.0]);
    let cord = vec![
        al + v(0.1, -0.3, 0.1),
        pp.p(v(0.0, -1.8, 0.4)),
        ar + v(-0.1, -0.3, 0.1),
        cr + v(-0.35, 0.1, 0.0),
        pp.p(v(0.0, 1.6, 1.0)),
        cl + v(0.35, 0.1, 0.0),
        al + v(0.1, -0.3, 0.1),
    ];
    f.add(even(&spline(&cord, 6), cfg.r_haft(0.42)), 0.1);
    let th = cfg.pick(0.8, 1.12);
    for (s, z0, ll, sd) in [(-1.0, 0.35, 5.6, 1), (1.0, 0.95, 6.2, 2)] {
        // hanging in folds, the hem burnt away
        let edge = [1.5, 0.5, -0.5, -1.5].into_iter().map(|x| pp.p(v(x * s, s * (1.95 - 0.13 * x * x), z0))).collect::<Vec<_>>();
        let shape = Curtain { folds: 2.5, amp: 0.34, flare: 0.7, nu: 14, nv: 7, rag: 0.4 };
        f.apply_ops(&curtain_ops(&edge, pel_c, ll, th, seed + sd, shape));
    }
    let head_top = skull_c[2] + 2.15 - hh;
    // base: burning footprints, charred skull and bones, heaved flagstone chips
    let mut gops = Vec::new();
    for (x, y, ll) in [
        (-3.9, -3.0, 2.6),
        (-1.4, -2.4, 2.1),
        (4.2, 5.4, 2.8),
        (1.2, 6.2, 2.2),
        (-5.2, 5.6, 3.2),
        (-6.0, 6.5, 2.3),
        (-4.3, 6.8, 2.2),
        (6.8, 0.6, 2.4),
    ] {
        gops.push(fire(cfg, v(x, y, hh), UP + WIND * 0.35, ll, 0.68, &mut rng, 0.16));
        gops.push(add(Ellipsoid(v(x, y, hh + 0.1), v(1.2, 1.0, 0.45), M3::ID), 0.25));
    }
    let (s2, _) = skull_ops(cfg, v(5.9, -5.9, zz(1.35)), rot(-12.0, 12.0, 28.0), 0.85, 0.0, true);
    gops.extend(s2);
    gops.extend(bones::bone(cfg, v(1.6, -8.9, zz(0.65)), v(-2.2, -9.6, zz(0.65)), 0.42, 0.75));
    gops.extend(bones::bone(cfg, v(7.9, -2.6, zz(0.6)), v(9.3, 0.9, zz(0.6)), 0.4, 0.7));
    gops.extend(bones::bone(cfg, v(-8.7, -2.4, zz(0.6)), v(-9.2, 1.6, zz(0.6)), 0.4, 0.7));
    for (i, [x, y, s]) in [
        [-7.4, -6.4, 1.0],
        [-6.3, -7.3, 0.7],
        [8.6, 4.2, 1.1],
        [7.5, 5.5, 0.7],
        [-9.3, 3.6, 0.7],
        [0.5, 9.7, 0.9],
        [3.6, -9.0, 0.55],
    ]
    .into_iter()
    .enumerate()
    {
        gops.push(add(
            Boulder::new(
                v(x, y, hh + 0.35 * s),
                v(s, 0.8 * s, 0.65 * s),
                rot(12.0, -10.0, 50.0 * i as f64),
                seed + i as u64,
                12,
                0.12,
            ),
            0.08,
        ));
    }
    f.apply_ops(&gops);
    f.map(|p, d| {
        d.max(if p[2] < hh + 1.5 {
            (hh - 0.6 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.1))
        } else {
            (p[0].powi(2) + p[1].powi(2)).sqrt() - (r_b - 0.1)
        })
    });
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&f.to_solid()?), &[("head_top", head_top)])
}
