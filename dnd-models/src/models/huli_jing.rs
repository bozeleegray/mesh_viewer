//! Huli jing, Medium, 25 mm base: the fox spirit of Chinese mythology, a shapeshifter that may be benevolent or
//! malevolent. The Shanhaijing tells of a fox with nine tails; older depictions branch the other eight tails out
//! of the main one. A Tang story says a fox could become human by wearing a skull and worshipping the Big Dipper,
//! trying skull after skull until one fitted without falling off. Here a nine-tailed fox stands up on its hind
//! legs in a graveyard, a human skull balanced on its head, its forepaws pressed together and its face raised to
//! the sky; two skulls that did not fit lie at its feet, and the seven stars of the Dipper are cut on a grave stele.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::common::largest;
use crate::kits::fur::{fur_pass, surface_details, Cap, LockFur};
use crate::kits::limbs::FlatCone;
use crate::kits::parts::bezier_tube_ops;
use crate::kits::quadruped::{foreleg, hindleg, wolf_paw};
use crate::kits::wolf::head_ops;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

/// The seven stars of the Big Dipper on the stele, across and up.
const DIPPER: [(f64, f64); 7] =
    [(-0.75, 0.55), (-0.3, 0.45), (0.05, 0.25), (0.35, 0.0), (0.38, -0.5), (0.85, -0.6), (0.85, -0.05)];

/// A human skull, face toward local -Y, crown up: vault, brow, cheekbones, orbits, nose, teeth.
fn skull(cfg: &Cfg, ops: &mut Vec<Op>, c: V3, r: M3, k: f64, jaw: bool) {
    let rf = |r| cfg.r_feature(r);
    let cs = c;
    let p = |q: V3| cs + r * q * k;
    let e = |q: V3, rad: V3| Ellipsoid(p(q), rad * k, r);
    // vault
    // forehead
    // brow ridge
    // upper jaw
    ops.extend([
        add(e(v(0.0, 0.3, 0.5), v(1.0, 1.25, 0.95)), 0.0),
        add(e(v(0.0, -0.55, 0.5), v(0.86, 0.52, 0.72)), 0.3 * k),
        add(e(v(0.0, -0.92, 0.6), v(0.82, 0.3, 0.22)), 0.12 * k),
        add(e(v(0.0, -0.95, -0.28), v(0.5, 0.36, 0.38)), 0.2 * k),
    ]);
    for sx in [-1.0, 1.0] {
        // cheekbones
        ops.push(add(e(v(sx * 0.62, -0.82, 0.0), v(0.3, 0.34, 0.26)), 0.15 * k));
        // orbits
        ops.push(sub(e(v(sx * 0.38, -1.12, 0.26), v(0.26, 0.24, 0.23)), 0.06 * k));
        // temples
        ops.push(sub(e(v(sx * 1.12, 0.05, 0.05), v(0.2, 0.55, 0.35)), 0.25 * k));
    }
    // nasal cavity
    ops.push(sub(e(v(0.0, -1.22, -0.08), v(0.12, 0.2, 0.19)), 0.04 * k));
    // upper teeth
    for j in 0..6 {
        let x = -0.32 + 0.128 * j as f64;
        ops.push(add(Sphere(p(v(x, -1.18 + 0.12 * x.abs(), -0.6)), rf(0.12 * k)), 0.03 * k));
    }
    if jaw {
        // mandible
        ops.push(add(e(v(0.0, -0.78, -0.9), v(0.5, 0.42, 0.2)), 0.12 * k));
        for sx in [-1.0, 1.0] {
            // ramus
            ops.push(add(Cone(p(v(sx * 0.42, -0.62, -0.9)), p(v(sx * 0.62, -0.15, -0.35)), 0.16 * k, 0.12 * k), 0.08 * k));
        }
        for j in 0..6 {
            let x = -0.28 + 0.112 * j as f64;
            ops.push(add(Sphere(p(v(x, -1.08 + 0.12 * x.abs(), -0.74)), rf(0.09 * k)), 0.02 * k));
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 4242;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let hs = cfg.vox(fp(0.085, 0.095));
    let g = h + 0.15;
    // face raised to the sky, a little to its left
    let (hc, hr) = (v(0.0, -1.0, g + 15.2), rot(-36.0, 0.0, 6.0));
    // hind: hip, stifle, hock, paw (bent under the upright trunk); fore: shoulder, elbow, carpus, paw (raised)
    let at = |sx: f64, q: [[f64; 3]; 4]| q.map(|q| v(sx * q[0], q[1], g + q[2]));
    let hind = |sx: f64| at(sx, [[1.25, 1.5, 7.6], [1.6, -0.5, 5.0], [1.5, 1.7, 2.3], [1.5, 0.4, 0.85]]);
    let fore = |sx: f64| at(sx, [[1.3, 0.1, 12.6], [1.55, -1.25, 10.7], [0.6, -2.45, 12.0], [0.32, -2.75, 12.8]]);
    let mut rng = Rng::new(SEED);
    let (mut ops, mut det): (Vec<Op>, Vec<Op>) = (Vec::new(), Vec::new());

    // upright trunk: haunches, belly, a deep ribcage and a narrow chest
    // pelvis
    // belly
    // ribcage
    // chest
    ops.extend([
        add(Ellipsoid(v(0.0, 1.5, g + 8.2), v(1.5, 1.4, 1.6), M3::ID), 0.0),
        add(Ellipsoid(v(0.0, 0.95, g + 9.8), v(1.35, 1.3, 1.6), M3::ID), 0.8),
        add(Ellipsoid(v(0.0, 0.65, g + 11.6), v(1.6, 1.5, 2.0), rot(10.0, 0.0, 0.0)), 0.8),
        add(Ellipsoid(v(0.0, -0.45, g + 11.9), v(1.2, 0.85, 1.45), M3::ID), 0.7),
    ]);
    for sx in [-1.0, 1.0] {
        // haunch
        ops.push(add(Ellipsoid(v(sx * 1.2, 1.8, g + 7.3), v(0.95, 1.5, 1.8), rot(-25.0, 0.0, 0.0)), 0.7));
        // shoulder
        ops.push(add(Ellipsoid(v(sx * 1.2, 0.5, g + 12.6), v(0.7, 1.0, 1.3), rot(15.0, 0.0, 0.0)), 0.6));
    }

    // neck: up from the shoulders to the back of the tipped-back head

    let nape = hc + hr * v(0.0, 1.3, -0.1) * 0.9;
    let root = v(0.0, 0.35, g + 12.8);
    ops.extend(bezier_tube_ops(root, root.lerp(nape, 0.5) + v(0.0, 0.25, 0.0), nape, 1.45, 1.05, 6, 0.6));
    // throat
    ops.push(add(Ellipsoid(root.lerp(nape, 0.4) + v(0.0, -0.7, 0.0), v(1.05, 0.9, 1.2), M3::ID), 0.6));

    // legs
    for sx in [1.0, -1.0] {
        let leg = hind(sx);
        ops.extend(hindleg(cfg, &leg));
        let c = leg[0].lerp(leg[1], 0.4) + v(0.0, 0.5, 0.0);
        ops.push(add(Ellipsoid(c, v(0.7, 0.75, 1.5), rot(30.0, 0.0, 0.0)), 0.5));
    }
    for sx in [1.0, -1.0] {
        ops.extend(foreleg(cfg, &fore(sx)));
    }
    for sx in [1.0, -1.0] {
        let foot = hind(sx)[3];
        let c = v(foot[0], foot[1] - 0.25, g - 0.1);
        let (b, d) = wolf_paw(cfg, c, v(sx * 0.15, -1.0, 0.0).unit(), UP, 0.85, false, sx, false);
        ops.extend(b);
        det.extend(d);
    }
    // forepaws raised and pressed together, toes up
    for sx in [1.0, -1.0] {
        let c = fore(sx)[3] + v(0.0, -0.1, 0.35);
        let (b, d) = wolf_paw(cfg, c, v(0.0, -0.2, 1.0).unit(), v(sx, 0.0, 0.0), 0.78, true, sx, false);
        ops.extend(b);
        det.extend(d);
    }

    // tails: the main tail down to the ground, eight more branching out of it in pairs
    let cr = v(0.0, 2.7, g + 7.8);
    let main = [cr, cr + v(0.0, 1.4, -1.2), cr + v(0.2, 3.0, -3.6), cr + v(0.3, 4.4, -5.4), cr + v(0.2, 5.6, -6.2)];
    let tail_r = [1.05, 1.15, 1.15, 1.05, 0.95];
    for i in 0..(main.len() - 1) {
        let mid = (main[i] + main[i + 1]) / 2.0 + v(0.0, 0.25, 0.1);
        ops.extend(bezier_tube_ops(main[i], mid, main[i + 1], tail_r[i], tail_r[i + 1], 5, if i > 0 { 0.45 } else { 0.7 }));
    }
    // its tip
    ops.push(add(Ellipsoid(main[4] + v(0.0, 0.6, 0.15), v(0.95, 1.3, 0.85), M3::ID), 0.4));
    let mut tail_caps: Vec<Cap> = main.windows(2).map(|w| (w[0], w[1], 1.4)).collect();
    let tips = [(-7.3, 3.2), (7.3, 3.2), (-7.6, 6.4), (7.6, 6.4), (-5.6, 8.6), (5.6, 8.6), (-2.9, 9.6), (2.9, 9.6)];
    for (j, (tx, ty)) in tips.iter().copied().enumerate() {
        // branch roots in pairs down the main tail
        let a = main[1].lerp(main[3], (j / 2) as f64 / 3.0);
        // the brush tips curl up off the ground
        let tip = v(tx, ty, g + 3.4 + 0.6 * (j % 3) as f64);
        let mut low = a.lerp(tip, 0.55);
        low[2] = g + 1.3;
        let mid = a.lerp(low, 0.5) + v(0.0, 0.0, -0.4);
        // narrow at the root, swelling
        ops.extend(bezier_tube_ops(a, mid, low, 0.55, 1.0, 6, 0.4));
        ops.extend(bezier_tube_ops(low, low.lerp(tip, 0.5) + v(0.0, 0.0, -0.5), tip, 1.0, 0.78, 6, 0.4));
        let d = (tip - low.lerp(tip, 0.5)).unit();
        // drawn to a point
        ops.push(add(Cone(tip, tip + d * 1.5, 0.78, rf(0.25)), 0.35));
        tail_caps.push((a, low, 1.3));
        tail_caps.push((low, tip + d * 1.5, 1.3));
    }

    // head: narrow fox head, face raised
    let (hb, hd, head) = head_ops(cfg, hc, hr, 0.9, 0.82, 0.78, 14.0, 0.24);
    ops.extend(hb);
    det.extend(hd);
    let mut f = Field::from_ops(&ops, hs, 2.0);

    // coat
    let lower = [fore(1.0), fore(-1.0), hind(1.0), hind(-1.0)].map(|l| (l[1].lerp(l[2], 0.5), l[3], 0.9));
    let a = fp(1.0, 0.7);
    let lock = |caps: &[Cap], flow: V3, w: f64, l: f64, amp: f64, seed: u64| LockFur::plain(caps, flow, w, l, amp * a, seed);
    let crown = [(hc, head.skull, 1.6), (head.brow, head.muzzle.0, 0.9)];
    let chest = (v(0.0, -0.6, g + 12.8), v(0.0, -0.4, g + 10.2), 1.5);
    let regions = [
        lock(&[(head.muzzle.0, head.muzzle.1, 1.0)], hr * v(0.0, 1.0, 0.3), 0.18, 0.3, 0.025, SEED),
        lock(&crown, hr * v(0.0, 1.0, 0.2), 0.22, 0.4, 0.05, SEED + 1),
        lock(&[(root, nape, 1.8)], v(0.0, 0.3, -1.0), 0.3, 0.7, 0.1, SEED + 2), // neck
        lock(&[chest], v(0.0, -0.1, -1.0), 0.34, 0.9, 0.16, SEED + 3),          // chest ruff
        lock(&lower, v(0.0, 0.15, -1.0).unit(), 0.2, 0.34, 0.03, SEED + 4),     // lower legs: close
        lock(&tail_caps, v(0.0, 0.6, -0.8), 0.4, 1.0, 0.15, SEED + 5),          // tails: bushy
    ];
    let body_fur = lock(&[], v(0.0, 0.3, -0.95), 0.3, 0.6, 0.08, SEED + 6);
    let quiet = [(head.muzzle.1, head.nose, 0.6), (head.jaw.0, head.jaw.1, 0.6)];
    fur_pass(&mut f, &regions, &body_fur, &quiet, 0.8);
    f.apply_each(&det);
    surface_details(&mut f, &head);

    // ears laid back under the skull, then the skull itself set over the crown
    let pe = |q: V3| hc + hr * (q * 0.9);
    let mut sk = Vec::new();
    for sx in [-1.0, 1.0] {
        // pricked up and out from under the skull
        let (b0, tip) = (pe(v(sx * 0.95, 0.5, 0.75)), pe(v(sx * 2.0, 1.2, 2.5)));
        let opening = hr * v(sx * 0.35, -1.0, 0.1).unit();
        sk.push(add(FlatCone::new(b0, tip, 0.75, rf(0.2), fp(0.8, 1.1), opening.cross(tip - b0)).rounded(0.25), 0.25));
    }
    let skull_c = pe(v(0.0, -0.9, 1.45));
    skull(cfg, &mut sk, skull_c, hr * rot(12.0, 0.0, 0.0), 1.1, false);
    f.apply_each(&sk);
    f.floor(h - 0.6);
    f.within(r_top - 0.25);
    let top = f.surface_point(skull_c, UP, 4.0);
    let head_top = top.ok_or("no skull")?[2] - h;
    let m_body = f.to_solid()?;

    // graveyard: a stele cut with the Big Dipper, fallen skulls, pebbles, grass
    let mut gops = Vec::new();
    let st_c = v(-7.4, -1.6, h);
    // turned toward the front
    let st_r = rot(0.0, 0.0, -28.0);
    let (sw, sd, sh) = (1.5, 0.55, 2.6);
    gops.push(add(Cuboid(st_c + v(0.0, 0.0, sh), v(sw, sd, sh), 0.12, st_r), 0.0));
    // rounded head
    gops.push(add(Ellipsoid(st_c + v(0.0, 0.0, 2.0 * sh), v(sw, sd, 0.75), st_r), 0.1));
    // plinth
    gops.push(add(Cuboid(st_c + v(0.0, 0.0, 0.3), v(sw + 0.35, sd + 0.3, 0.4), 0.1, st_r), 0.15));
    let face = st_r * v(0.0, -1.0, 0.0);
    let lat = st_r * v(1.0, 0.0, 0.0);
    let stars = DIPPER.map(|(x, z)| st_c + UP * (sh * 1.25 + z * 2.0) + lat * (x * 1.05) + face * (sd - 0.05));
    gops.extend(stars.map(|p| add(Sphere(p, rf(0.2)), 0.04)));
    if !cfg.fdm {
        for (i, j) in [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (3, 6)] {
            gops.push(sub(Cone(stars[i] - face * 0.05, stars[j] - face * 0.05, 0.06, 0.06), 0.02));
        }
    }
    // fallen, on its side
    skull(cfg, &mut gops, v(-3.9, -7.4, h + 0.55), rot(-18.0, 12.0, 35.0), 0.62, true);
    // fallen, upside down
    skull(cfg, &mut gops, v(5.6, -5.6, h + 0.5), rot(160.0, 0.0, -40.0), 0.6, false);
    for (c, r) in [((-9.4, -6.0), 0.5), ((8.8, -2.8), 0.45), ((1.2, -9.8), 0.42), ((-2.6, -10.4), 0.36)] {
        gops.push(add(Ellipsoid(v(c.0, c.1, h + 0.1), v(r * 1.2, r, r * 0.7), rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.12));
    }
    for (cx, cy) in [(-6.8, -7.4), (8.2, -6.4)] {
        for _ in 0..8 {
            let (ang, r) = (rng.uniform(0.0, TAU), rng.uniform(0.0, 0.7));
            let p0 = v(cx + r * ang.cos(), cy + r * ang.sin(), h - 0.2);
            let lean = rng.uniform(25.0, 50.0);
            let ln = rng.uniform(1.0, 1.7);
            let d = v(ang.cos() * lean.to_radians().sin(), ang.sin() * lean.to_radians().sin(), lean.to_radians().cos());
            gops.extend(bezier_tube_ops(
                p0,
                p0 + v(0.0, 0.0, ln * 0.5) + d * ln * 0.2,
                p0 + d * ln,
                rf(fp(0.3, 0.4)),
                rf(0.2),
                4,
                0.05,
            ));
        }
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    gf.floor(h - 0.6);
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    let out = largest(base.union(&gf.to_solid()?).union(&m_body));
    figure(out, &[("head_top", head_top)])
}
