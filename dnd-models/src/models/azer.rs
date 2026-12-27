//! Azer, Medium, 25 mm base: a stocky dwarf-like being of living bronze striding across a forge floor of
//! cracked basalt, a heavy warhammer raised over its right shoulder and a round bronze shield on its left
//! arm. Its hair and beard are a mane of flames, its body is smooth, plated metal with riveted seams, and
//! it wears only a short kilt of bronze scales and a wide belt.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::bandit::head_ops;
use crate::kits::common::largest;
use crate::kits::dwarf::{dwarf, dwarf_face_ops, wide_belt};
use crate::kits::fiend::lick;
use crate::kits::pose::{arm, fist, leg, torso, Pose, Sides};
use crate::kits::props::shield;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Cuboid, Ellipsoid, Field, Ring, Sphere};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

const CROWN: f64 = 21.5;
pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1583;
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(0.085);
    let mut rng = Rng::new(SEED);
    let g = h - 0.15;
    let za = g + 1.35;
    let mut p = Pose {
        pelvis: V3::splat(0.0),
        pelvis_rot: v(-4.0, 0.0, 12.0),
        chest_rot: v(6.0, 0.0, 8.0),
        head_rot: v(-6.0, 0.0, -10.0),
        ankle: Sides(v(-2.6, -2.6, za), v(2.6, 2.2, za)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-4.2, 0.6, h + CROWN - 2.4), v(4.6, -2.6, h + CROWN - 9.0)),
        elbow_pole: Sides(v(-1.0, 0.3, -0.4), v(1.0, 0.2, -0.6)),
        ..dwarf()
    };
    let j0 = Pose::solve(&p);
    p.pelvis = v(0.0, 0.0, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    let js = Pose::solve(&p);
    let (s, hs, rc, rp) = (js.s, js.hs, js.rc, js.rp);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(torso(&js, 0.5, 1.3));
    ops.push(add(Ellipsoid(js.chest + rc * (v(0.0, -0.9, 0.3) * s), v(3.6, 1.6, 2.8) * s, rc), 1.2));
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, 1.2, true));
        ops.extend(leg(&js, sx, 1.15));
        let (an, tf) = (js.ankle[sx], js.toe[sx]);
        let fc = v(an[0], an[1], g + 0.55) + tf * 0.7;
        ops.push(add(Cone(an, fc, 0.85, 0.8), 0.3));
        // metal foot
        ops.push(add(Ellipsoid(fc + tf * 0.5, v(1.0, 1.55, 0.6), M3([tf.cross(UP), tf, UP])), 0.2));
    }
    let (hb, hd) = head_ops(cfg, &js, false, false, 1.15, 0.6, true);
    let ps = |q: V3| js.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    det.extend(dwarf_face_ops(cfg, &js));
    // fists: the right (-1) on the hammer haft, the left (+1) gripping the shield straps
    let (hand_r, hand_l) = (js.hand[-1.0], js.hand[1.0]);
    // haft runs up, back and out over the right shoulder
    let hax = v(-0.6, 0.45, 0.7).unit();
    let (fb, fd) = fist(cfg, hand_r, hax, v(-0.8, 0.1, 0.3), s * 1.05);
    ops.extend(fb);
    det.extend(fd);
    let (fb, fd) = fist(cfg, hand_l, v(0.0, 0.2, 1.0), v(1.0, 0.0, 0.0), s * 1.05);
    ops.extend(fb);
    det.extend(fd);
    // warhammer
    let butt = hand_r - hax * 2.2;
    let top = hand_r + hax * 7.6;
    let rh = cfg.r_haft(0.48);
    ops.push(add(Cone(butt, top, rh, rh), 0.0));
    // striking direction: forward
    let mut hd_ax = hax.cross(v(1.0, 0.0, 0.0)).unit();
    if hd_ax[1] > 0.0 {
        hd_ax = -hd_ax;
    }
    let rhm = M3([hd_ax.cross(hax), hd_ax, hax]);
    let hc = top - hax * 0.4;
    // squared head
    ops.push(add(Cuboid(hc + hd_ax * 0.5, v(0.9, 1.3, 0.9), 0.15, rhm), 0.1));
    // striking face flange
    ops.push(add(Cuboid(hc + hd_ax * 1.75, v(1.1, 0.3, 1.1), 0.08, rhm), 0.05));
    // back spike
    ops.push(add(Cone(hc - hd_ax * 0.6, hc - hd_ax * 2.2, 0.55, rf(0.24)), 0.1));
    // top spike
    ops.push(add(Cone(top, top + hax * 0.9, 0.4, rf(0.24)), 0.08));

    // field
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + CROWN + 6.5), h1);
    f.apply_ops(&ops);
    f.apply_each(&det);
    wide_belt(cfg, &mut f, &js);
    // metal plate seams with rivets
    let cc = js.chest;
    let up_c = rc * UP;
    for z in [-1.0, 1.2] {
        let ring = cc + up_c * z * s;
        f.sub(Ring(ring, up_c.unit(), 3.15 * s, 0.1), 0.04);
    }
    for sx in [-1.0, 1.0] {
        for (a, b, rr) in [(js.sh[sx], js.elbow[sx], 1.05), (js.hip[sx], js.knee[sx], 1.55)] {
            let ax = (b - a).unit();
            let m = a + (b - a) * 0.5;
            f.sub(Ring(m, ax.unit(), rr * s * 1.1, 0.09), 0.03);
            let nrm = (ax.cross(UP) + v(0.0, 0.001, 0.0)).unit();
            for j in 0..4 {
                let ang = TAU * j as f64 / 4.0;
                let dd = (nrm * ang.cos() + ax.cross(nrm) * ang.sin()).unit();
                let tp = f.surface_point(m + ax * 0.4, dd, 4.0);
                if let Some(tp) = tp {
                    f.add(Sphere(tp, rf(0.32)), 0.1);
                }
            }
        }
    }
    // scale kilt below the belt
    let pel = js.pelvis;
    let upp = rp * UP;
    for row in 0..3 {
        let z = 0.6 - 1.0 * row as f64;
        let ns = 12;
        for j in 0..ns {
            let a = TAU * (j as f64 + 0.5 * (row % 2) as f64) / ns as f64;
            let d = rp * v(a.sin(), -a.cos(), 0.0);
            let c = pel + upp * z * s + d * (3.1 + 0.25 * row as f64) * s;
            f.add(Ellipsoid(c, v(0.75, 0.45, 0.7) * s, M3([upp.cross(d).unit(), d, upp]) * rot(-12.0, 0.0, 0.0)), 0.1);
        }
    }
    // round bronze shield on the left forearm
    let (el, wr) = (js.elbow[1.0], js.wrist[1.0]);
    let sc = el + (wr - el) * 0.55 + v(0.6, -1.0, 0.05).unit() * 1.2;
    shield(cfg, &mut f, sc, v(0.6, -1.0, 0.05).unit(), UP, SEED);

    // fire: mane off the scalp and a forked beard of flames
    let mut fops = Vec::new();
    let rhs = js.rh;
    // mane: flames streaming up and back off the scalp
    for j in 0..11 {
        let a = PI * (0.05 + 0.9 * j as f64 / 10.0);
        let root = ps(v(1.3 * a.cos(), 0.4 + 0.9 * a.sin(), 1.6 + 0.6 * a.sin()));
        let d = rhs * v(0.35 * a.cos(), 0.45, 1.0).unit();
        lick(cfg, &mut fops, root, d, rng.uniform(3.4, 4.6), rf(0.95), &mut rng, rhs * v(0.0, 1.0, 0.6), j % 3 == 0, 8);
    }
    // beard mass
    fops.push(add(Ellipsoid(ps(v(0.0, -1.7, -2.3)), v(1.3, 0.8, 0.9) * hs, rhs), 0.4));
    // beard flames licking forward and up
    for sx in [-1.0_f64, 0.0, 1.0] {
        let root = ps(v(sx * 0.7, -2.3, -2.6));
        let d = rhs * v(sx * 0.35, -1.0, 0.15).unit();
        lick(cfg, &mut fops, root, d, 2.2 - 0.3 * sx.abs(), rf(0.75), &mut rng, UP, false, 7);
    }
    f.apply_each(&fops);
    f.floor(h - 0.6);
    f.within(r_top - 0.25);
    let head_top = js.crown[2] - h;
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);

    // forge floor: glowing seams between basalt slabs, an anvil, ingots
    let mut gops = Vec::new();
    for _ in 0..5 {
        let mut a0 = rng.uniform(0.0, TAU);
        let mut q0 = v(rng.uniform(-9.0, 9.0), rng.uniform(-9.0, 9.0), h);
        for _ in 0..3 {
            a0 += rng.uniform(-0.7, 0.7);
            let q1 = q0 + v(a0.cos(), a0.sin(), 0.0) * rng.uniform(2.0, 3.2);
            gops.push(add(Cone(q0 + v(0.0, 0.0, 0.05), q1 + v(0.0, 0.0, 0.05), 0.38, 0.36), 0.15));
            q0 = q1;
        }
    }
    // anvil
    let av = v(6.6, 5.6, h);
    // horn
    gops.extend([
        add(Cuboid(av + v(0.0, 0.0, 0.6), v(1.0, 0.8, 0.6), 0.1, M3::ID), 0.2),
        add(Cuboid(av + v(0.0, 0.0, 1.6), v(0.6, 0.5, 0.5), 0.08, M3::ID), 0.15),
        add(Cuboid(av + v(0.0, -0.3, 2.35), v(0.8, 1.6, 0.35), 0.08, M3::ID), 0.1),
        add(Cone(av + v(0.0, -1.9, 2.4), av + v(0.0, -3.0, 2.3), 0.4, rf(0.24)), 0.08),
    ]);
    for (c, a) in [((-7.0, 5.0), 20.0), ((-6.0, 6.6), -15.0), ((8.4, -5.0), 60.0)] {
        // ingots
        gops.push(add(Cuboid(v(c.0, c.1, h + 0.3), v(1.0, 0.45, 0.3), 0.1, rot(0.0, 0.0, a)), 0.05));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(h - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    figure(Manifold::batch_union(&[base, ground.to_solid()?, m_fig]), &[("head_top", head_top)])
}
