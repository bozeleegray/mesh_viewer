//! Dryad, Medium, 25 mm base: a fey spirit of an ancient oak stepping half out of its trunk, her body
//! still part bark where it meets the tree, one hand resting on the trunk and the other reaching out to
//! beckon, her hair a crown of leafy twigs, a gown of overlapping leaves, on a mossy forest floor with roots,
//! mushrooms and fallen leaves.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::largest;
use crate::kits::fiend::frame_z;
use crate::kits::foliage::{bough, branch};
use crate::kits::parts::bezier_tube_ops;
use crate::kits::pose::{arm, head, leg, open_hand, torso, Pose, Sides};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

/// A lobed oak leaf centred at c (half-length ln, half-width w), pointing along `along`, face normal nrm:
/// a blade of even thickness with two rounded lobes down each side and a rounded tip lobe, a short stalk,
/// and a midrib and side veins pressed into its upper face.
fn oak_leaf_ops(cfg: &Cfg, c: V3, along: V3, nrm: V3, ln: f64, w: f64, t: f64, veins: bool) -> Vec<Op> {
    let rf = |r| cfg.r_feature(r);

    let a = along.unit();
    let nn = (nrm - a * nrm.dot(a)).unit();
    let sd = nn.cross(a);
    let r = M3([sd, a, nn]);
    let mut ops = vec![add(Cuboid(c, v(w * 0.55, ln * 0.92, t), t * 0.95, r), 0.06)];
    for (y, sc) in [(-0.35, 1.0), (0.3, 0.9)] {
        for sg in [-1.0, 1.0] {
            ops.push(add(Cuboid(c + a * y * ln + sd * sg * w * 0.45, v(w * 0.55 * sc, ln * 0.24, t), t * 0.95, r), 0.04));
        }
    }
    // tip lobe
    ops.push(add(Cuboid(c + a * ln * 0.8, v(w * 0.42, ln * 0.25, t), t * 0.95, r), 0.04));
    // stalk
    ops.push(add(Cone(c - a * ln * 0.9, c - a * ln * 1.25, rf(0.3), rf(0.3)), 0.04));
    if veins && ln > 0.95 && !cfg.fdm {
        let top = nn * (t + 0.03);
        // midrib
        ops.push(sub(Cone(c - a * ln * 0.8 + top, c + a * ln * 0.8 + top, 0.09, 0.07), 0.02));
        for y in [-0.35, 0.3] {
            for sg in [-1.0, 1.0] {
                ops.push(sub(Cone(c + a * (y - 0.18) * ln + top, c + a * y * ln + sd * sg * w * 0.75 + top, 0.07, 0.06), 0.02));
            }
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1022;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(fp(0.126, 0.13));
    let zs = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let js = Pose {
        scale: 0.92,
        pelvis: v(-0.6, -0.4, zs(12.8)),
        pelvis_rot: v(0.0, 0.0, 14.0),
        chest_rot: v(-4.0, 0.0, 18.0),
        head_rot: v(-6.0, 0.0, -20.0),
        span_mul: 0.86,
        head_scale: 1.02,
        ankle: Sides(v(-2.8, -3.6, zs(1.5)), v(1.6, 1.8, zs(1.5))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        hand: Sides(v(-6.6, -5.0, zs(16.0)), v(5.0, 2.6, zs(20.0))),
        elbow_pole: Sides(v(-0.8, 0.4, -0.6), v(1.0, -0.2, -0.6)),
        ..Pose::default()
    }
    .solve();
    let s = js.s;
    let rc = js.rc;
    let mut ops = torso(&js, -0.5, 0.88);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, 0.82, true));
        ops.extend(leg(&js, sx, 0.82));
        let (an, tf) = (js.ankle[sx], js.toe[sx]);
        let fc = v(an[0], an[1], zs(0.5)) + tf * 1.0;
        ops.push(add(Ellipsoid(fc, v(0.6, 1.5, 0.45), M3([tf.cross(UP), tf, UP])), 0.4));
    }
    let (hb, hd) = head(cfg, &js, false, false, 0.78, false);
    // cranium and face only: no heavy brow ridge, cheekbones or jaw angles (they read old and male)
    ops.extend(hb.into_iter().take(2));
    det.extend(hd);
    ops.extend(open_hand(cfg, js.hand[-1.0], v(-0.4, -1.0, 0.4).unit(), v(0.0, -0.2, 1.0), 0.9, 1.2));
    ops.extend(open_hand(cfg, js.hand[1.0], v(0.3, 1.0, 0.2).unit(), v(0.6, 1.0, 0.0), 0.9, 1.0));

    // the tree behind her to her left, the hip and leg merging into it
    let mut tops = Vec::new();
    let tb = v(3.2, 4.0, zs(-0.5));
    bough(&mut tops, [tb, tb + v(0.6, 0.4, 12.0), tb + v(-0.4, 0.8, 23.0)], (3.6, 2.2), 20, 0.3);
    // flaring roots
    for j in 0..6 {
        let a = TAU * j as f64 / 6.0 + 0.3;
        let d = v(a.cos(), a.sin(), 0.0);
        let foot = tb + d * 7.0;
        if foot[0].hypot(foot[1]) > r_top - 1.0 {
            continue;
        }
        bough(&mut tops, [tb + UP * 2.5 + d * 1.5, tb + d * 4.0 + UP * 0.8, tb + d * 6.5 + UP * 0.4], (1.6, 0.6), 10, 0.6);
    }
    let mut tips = Vec::new();
    for (d, ln, z) in [(v(0.8, -0.5, 0.7), 6.0, 19.5), (v(-0.7, 0.6, 0.8), 5.0, 20.5), (v(0.1, 0.3, 1.0), 4.5, 22.5)] {
        let z = z + rng.uniform(-0.5, 0.5);
        let from = tb + v(-0.4 * z / 23.0, 0.8 * z / 23.0, z);
        branch(&mut tops, from, d, ln, fp(1.4, 2.2), &mut rng, 2, &mut tips);
    }
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(33.0)), h1);
    f.apply_ops(&ops);
    f.apply_ops(&tops);
    // hip grown into the trunk
    f.add(Ellipsoid(js.hip[1.0] + v(1.2, 1.3, 0.2), v(1.5, 1.3, 2.6), M3::ID), 0.8);
    // bark growing over her skin: tendrils of bark climbing from the trunk up round the leg, hip and arm
    let mut tw = Vec::new();
    let tdir = (v(tb[0], tb[1], 0.0) - v(js.knee[1.0][0], js.knee[1.0][1], 0.0)).unit();
    for (a0, z0, z1, tgt) in [
        (0.0_f64, 1.0, 9.5, js.knee[1.0]),
        (1.2, 3.0, 12.0, js.hip[1.0]),
        (-0.9, 6.0, 13.5, js.pelvis),
        (2.2, 0.5, 5.0, js.ankle[1.0]),
    ] {
        let start = tb + v(-2.6 * tdir[0] * 1.0, -2.6 * tdir[1] * 1.0, z0) + v(0.6 * a0.cos(), 0.6 * a0.sin(), 0.0);
        let end = tgt + v(0.5 * (a0 + 2.0).cos(), -0.6, z1 - z0 - 3.0) * 0.35;
        let mid = (start + end) / 2.0 + v(-0.8, -0.8, 0.5);
        tw.extend(bezier_tube_ops(start, mid, end, fp(rf(0.6), 0.75), fp(rf(0.35), 0.6), 9, 0.25));
    }
    tw.iter_mut().skip(1).for_each(|op| op.k = op.k.min(0.06));
    f.apply_ops(&tw);
    let wr = js.wrist[1.0];
    // bark creeping from the trunk over the resting hand and wrist
    for a0 in [0.0_f64, 2.1, 4.2] {
        let q0 = js.hand[1.0] + v(0.9, 1.2, -0.6 + 0.5 * a0.sin());
        let q2 = wr + (js.elbow[1.0] - wr) * 0.35 + v(0.4 * a0.cos(), 0.4 * a0.sin(), 0.0);
        f.apply_ops(&bezier_tube_ops(
            q0,
            (q0 + q2) / 2.0 + v(0.3 * a0.cos(), 0.3 * a0.sin(), 0.4),
            q2,
            fp(rf(0.45), 0.7),
            fp(rf(0.38), 0.6),
            6,
            0.2,
        ));
    }
    // the oak: gnarls and burls, a knothole with a rolled lip, a hollow
    for (z, a, r) in [(5.5, 2.4_f64, 1.2), (10.5, 0.6, 0.9), (14.0, 3.6, 1.0), (17.5, 1.5, 0.8)] {
        let q = tb + v(0.6 * z / 23.0, 0.4 * z / 23.0, z) + v(a.cos(), a.sin(), 0.0) * (3.4 - 1.2 * z / 23.0);
        f.add(Ellipsoid(q, v(r, r, r * 1.3), M3::ID), 0.6);
    }
    let kh = tb + v(0.6, 3.0, 8.0);
    // hollow in the trunk
    f.sub(Ellipsoid(kh, v(1.3, 1.1, 2.2), M3::ID), 0.3);
    // its rolled lip
    f.add(Ring(kh - v(0.0, 0.6, 0.0), v(0.0, 1.0, 0.0), 1.15, 0.45), 0.2);
    let k2 = tb + v(3.0, -0.6, 13.0);
    // a knothole
    f.sub(Sphere(k2, 0.8), 0.2);
    f.add(Ring(k2 - v(0.25, 0.0, 0.0), v(1.0, -0.2, 0.0).unit(), 0.85, 0.35), 0.15);

    // bark texture: vertical furrows over the tree and her bark-clad leg and left side
    let n1 = Noise3::new(1.4, SEED);
    // vertical furrows
    // broken into plates
    f.ripple(0.5, |p| {
        let barky = (p[0] - tb[0]).hypot(p[1] - tb[1]) < 4.4 || (p[0] > 0.4 && p[2] < zs(12.5) && p[1] > -3.0);
        let ang = (p[1] - tb[1]).atan2(p[0] - tb[0]);
        let plates = (1.6 * p[2] + 2.5 * n1.at(v(p[0] * 0.7, p[1] * 0.7, p[2] * 0.4)) + 3.0 * ang).sin().abs() > 0.9;
        let furrow = 0.14 * (9.0 * ang + 1.3 * n1.at(v(p[0], p[1], p[2] * 0.25))).sin().abs() + if plates { 0.08 } else { 0.0 };
        if barky {
            furrow + 0.05 * n1.at(v(p[0] * 2.0, p[1] * 2.0, p[2]))
        } else {
            0.0
        }
    });
    f.apply_each(&det);

    // a youthful fey face: smooth full cheeks, large eyes, small nose and chin, long pointed ears
    let (rh, hs) = (js.rh, js.hs);
    for sx in [-1.0, 1.0] {
        // soft, full cheeks
        f.add(Ellipsoid(js.on_head(v(sx * 0.85, -1.4, -0.75)), v(0.65, 0.6, 0.65) * hs, rh), 0.5);
        // large almond eyes
        f.sub(Ellipsoid(js.on_head(v(sx * 0.62, -2.15, -0.05)), v(0.46, 0.25, 0.36) * hs, rh), 0.12);
        f.add(Ellipsoid(js.on_head(v(sx * 0.62, -1.98, -0.05)), v(0.34, 0.2, 0.28) * hs, rh), 0.04);
        // fine arched brows
        f.add(Cone(js.on_head(v(sx * 0.3, -2.1, 0.42)), js.on_head(v(sx * 1.0, -1.9, 0.5)), 0.08, 0.06), 0.05);
        let e0 = js.on_head(v(sx * 1.85, 0.1, -0.3));
        // the ear
        f.add(Ellipsoid(e0, v(0.25, 0.5, 0.7) * hs, rh * rot(0.0, -sx * 25.0, 0.0)), 0.12);
        // its long point, swept back
        f.add(Cone(e0 + rh * v(sx * 0.1, 0.2, 0.5) * hs, js.on_head(v(sx * 2.6, 1.0, 1.4)), rf(0.36), rf(0.3)), 0.1);
    }
    // small rounded chin
    f.add(Ellipsoid(js.on_head(v(0.0, -1.65, -1.8)), v(0.48, 0.45, 0.42) * hs, rh), 0.35);

    // leaf gown: overlapping scales on the torso, long leaves for the skirt
    let blade = fp(0.4, 0.78);
    let pc = |q: V3| js.chest + rc * (q * s);
    // bodice: rows of oak leaves, each row overlapping the one below
    for (row, zz) in [1.5, -0.4, -2.3].into_iter().enumerate() {
        for j in 0..6 {
            let a = -PI * 0.9 + j as f64 * PI * 1.8 / 5.0 + 0.3 * (row % 2) as f64;
            let d = rc * v(a.sin(), -a.cos(), 0.0);
            let tp = f.surface_point(pc(v(0.0, 0.0, zz)), d, 6.0);
            if let Some(tp) = tp {
                let (c, down) = (tp + d * 0.12 - rc * v(0.0, 0.0, 0.7), d * 0.25 - rc * UP);
                f.apply_ops(&oak_leaf_ops(cfg, c, down, d, 1.3, 1.15, blade, false));
            }
        }
    }
    let pel = js.pelvis;
    for (ring, (zo, rr, ln)) in [(0.2, 2.6, 1.6), (-1.6, 2.9, 1.9), (-3.4, 3.1, 2.1)].into_iter().enumerate() {
        for j in 0..9 {
            let a = -PI + j as f64 * 2.0 * PI / 9.0 + 0.35 * ring as f64;
            let d = v(a.sin(), -a.cos(), 0.0);
            if d[0] > 0.6 && d[1] > 0.2 {
                // where she merges with the tree
                continue;
            }
            let c = pel + v(0.0, 0.0, zo) + d * rr * s;
            f.apply_ops(&oak_leaf_ops(cfg, c, d * 0.35 - UP, d, ln, 1.45, blade, true));
        }
    }

    // hair: long locks and a crown of leafy twigs
    // hair over the crown
    f.add(Ellipsoid(js.on_head(v(0.0, 0.25, 0.75)), v(2.08, 2.3, 2.0) * hs, rh), 0.3);
    // swept down from a centre parting over the temples
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(js.on_head(v(sx * 0.95, -1.35, 1.15)), v(1.05, 0.7, 0.55) * hs, rh * rot(0.0, sx * 28.0, 0.0)), 0.3);
    }
    // the parting
    f.sub(Cone(js.on_head(v(0.0, -2.0, 1.9)), js.on_head(v(0.0, 1.2, 2.3)), 0.12, 0.1), 0.04);
    // locks framing the face, falling past the ears to the shoulders
    for sx in [-1.0, 1.0] {
        for j in 0..2 {
            let r0 = js.on_head(v(sx * (1.55 + 0.2 * j as f64), -1.0 + 0.6 * j as f64, 0.7));
            let r2 = r0 + rh * v(sx * 0.4, 0.4 + 0.3 * j as f64, -3.6);
            let mut lock = bezier_tube_ops(r0, r0 + rh * v(sx * 0.5, 0.1, -1.6), r2, rf(0.42), rf(0.3), 8, 0.15);
            lock.iter_mut().skip(1).for_each(|op| op.k = 0.04);
            f.apply_ops(&lock);
        }
    }
    // long hair: locks framing the face and falling down her back
    for j in 0..11 {
        let a = -1.5 + 3.0 * j as f64 / 10.0;
        let root = js.on_head(v(1.75 * a.sin(), 0.3 + 0.8 * a.cos() * 0.5, 1.2 - 0.4 * a.abs()));
        let end = root + v(0.6 * a.sin(), 1.2 + 0.4 * a.cos(), -5.0 - rng.uniform(0.0, 1.2));
        let mut lock = bezier_tube_ops(root, root + v(0.5 * a.sin(), 1.0, -1.6), end, rf(0.42), rf(0.3), 9, 0.15);
        lock.iter_mut().skip(1).for_each(|op| op.k = 0.04);
        f.apply_ops(&lock);
    }
    let (mut twigs, mut ttips) = (Vec::new(), Vec::new());
    for j in 0..5 {
        let a = -1.2 + 2.4 * j as f64 / 4.0;
        let root = js.on_head(v(1.4 * a.sin(), 0.2, 1.8));
        let up = rh * v(1.2 * a.sin(), 0.4, 1.0);
        branch(&mut twigs, root, up, 1.8, fp(rf(0.5), 0.85), &mut rng, cfg.choose(1, 0), &mut ttips);
    }
    twigs.iter_mut().for_each(|op| op.k = op.k.min(0.08));
    f.apply_ops(&twigs);
    // little oak leaves on the twigs of her crown
    for t in ttips {
        for _ in 0..3 {
            let d = (rng.normal3(0.0, 1.0) + v(0.0, 0.0, 0.6)).unit();
            let face = d.cross(rng.normal3(0.0, 1.0)).unit();
            f.apply_ops(&oak_leaf_ops(cfg, t + d * 0.7, d, face, 0.85, 0.85, fp(0.45, 0.65), false));
        }
    }
    // a spreading canopy: sprays of oak leaves fanning out from every branch tip
    for t in tips {
        let nl = cfg.choose(5, 3);
        for j in 0..nl {
            let a = TAU * j as f64 / nl as f64 + rng.uniform(-0.3, 0.3);
            let d = v(a.cos(), a.sin(), rng.uniform(-0.1, 0.5)).unit();
            let q = t + d * 1.3;
            if q[0].hypot(q[1]) < r_top - 1.6 {
                let face = (UP - d * d[2] + rng.normal3(0.0, 1.0) * 0.2).unit();
                f.apply_ops(&oak_leaf_ops(cfg, q, d, face, 1.2, 1.1, blade, false));
            }
        }
        f.add(Sphere(t, 0.6), 0.2);
    }
    f.floor(h - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(js.head, UP, 4.0);
    let head_top = tp.unwrap_or(js.crown)[2] - h;
    let m_fig = largest(f.to_solid()?);

    // forest floor: moss, mushrooms, acorns, ferns and a carpet of fallen oak leaves
    let mut gops = Vec::new();
    for _ in 0..5 {
        let (a, r) = (rng.uniform(PI * 0.9, PI * 2.1), rng.uniform(6.0, 10.0));
        let c = v(r * a.cos(), r * a.sin(), zs(0.0));
        let hh = rng.uniform(0.9, 1.6);
        gops.extend([
            add(Cone(c, c + v(0.0, 0.0, hh), fp(0.36, 0.55), fp(0.3, 0.5)), 0.05),
            add(Ellipsoid(c + v(0.0, 0.0, hh), v(0.75, 0.75, fp(0.4, 0.6)), M3::ID), 0.15),
        ]);
    }
    for _ in 0..4 {
        let (a, r) = (rng.uniform(0.0, TAU), rng.uniform(4.0, 9.0));
        // moss
        gops.push(add(Ellipsoid(v(r * a.cos(), r * a.sin(), zs(-0.1)), v(2.0, 1.6, 0.5), M3::ID), 0.4));
    }
    // fallen oak leaves lying flat, overlapping (FDM: their edges are too thin)
    for _ in 0..cfg.choose(12, 0) {
        let (a, r) = (rng.uniform(0.0, TAU), rng.uniform(3.5, 10.6));
        let yaw = rng.uniform(0.0, TAU);
        let c = v(r * a.cos(), r * a.sin(), zs(0.4));
        let along = v(yaw.cos(), yaw.sin(), rng.uniform(-0.1, 0.1));
        let ln = rng.uniform(0.9, 1.3);
        gops.extend(oak_leaf_ops(cfg, c, along, UP, ln, 1.0, blade, true));
    }
    // acorns with scaly cups
    for c in [(-6.5, -6.0), (-7.4, -5.0), (6.8, -6.8), (-3.0, -9.2)] {
        let q = v(c.0, c.1, zs(0.45));
        let yaw = rng.uniform(0.0, PI);
        let dv = v(yaw.cos(), yaw.sin(), 0.15);
        // cup
        // stem
        let (stem, turn) = (dv.unit(), frame_z(dv));
        gops.extend([
            add(Ellipsoid(q, v(0.45, 0.45, 0.65), turn), 0.05),
            add(Ellipsoid(q - stem * 0.42, v(0.55, 0.55, 0.35), turn), 0.05),
            add(Cone(q - stem * 0.7, q - stem * 1.0, 0.3, 0.3), 0.03),
        ]);
    }
    // ferns: arching fronds of paired leaflets
    for (fc, yaw0) in [((-8.6, 2.5), 0.3), ((7.6, 6.0), 2.4), ((-4.5, 9.0), 1.6)] {
        let bases = v(fc.0, fc.1, zs(0.1));
        for fr_i in 0..4 {
            let yaw = yaw0 + fr_i as f64 * 1.4;
            let dv = v(yaw.cos(), yaw.sin(), 0.0);
            let pts_f =
                linspace(0.0, 1.0, 7).map(|t: f64| bases + dv * 3.2 * t + v(0.0, 0.0, 2.2 * t * (1.1 - t))).collect::<Vec<_>>();
            for (q0, q1) in pts_f.windows(2).map(|w| (w[0], w[1])) {
                gops.push(add(Cone(q0, q1, rf(0.36), rf(0.36)), 0.03));
            }
            let sdv = v(-dv[1], dv[0], 0.0);
            for (i, q) in pts_f[1..pts_f.len() - 1].iter().copied().enumerate() {
                for sg in [-1.0, 1.0] {
                    let l = 0.9 * (1.0 - i as f64 / 6.0);
                    gops.push(add(
                        Ellipsoid(
                            q + sdv * sg * l * 0.55 + dv * 0.1,
                            v(fp(0.32, 0.45), l * 0.6, fp(0.38, 0.62)),
                            M3([dv, sdv * sg, UP]),
                        ),
                        0.04,
                    ));
                }
            }
        }
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(h - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
