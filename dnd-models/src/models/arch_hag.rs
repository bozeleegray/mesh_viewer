//! Arch-hag, Large, 50 mm base: the apex crone of the Feywild, tall and upright in a gown of moss and bramble,
//! wearing a crown of antler tines and thorn, leaning on a long thorned staff topped with a seed-pod orb, the free
//! hand raised in a gesture of binding with spread, clawed fingers.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::monster::parts::skull_ops;
use crate::kits::parts::bezier_tube_ops;
use crate::kits::pose::{arm, fist, head, leg, torso, Pose, Sides};
use crate::kits::talons::hand;
use crate::rng::Rng;
use crate::sdf::{add, rod, Cone, Ellipsoid, Field, Op, Prim, Sphere};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::TAU;

/// Flat leaf-shaped ellipsoid centred at c, its long axis along d, its flat face turned by t radians.
fn leaf(c: V3, d: V3, w: f64, ln: f64, t: f64) -> impl Prim {
    let d = d.unit();
    let u = d.cross(UP).unit();
    let side = d.cross(u);
    let s = u * t.cos() + side * t.sin();
    Ellipsoid(c, v(ln, w, 0.5), M3([d, s, d.cross(s)]))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 1099;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(fp(0.12, 0.125));
    let zs = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let pose = Pose {
        scale: 1.45,
        pelvis: v(0.3, 1.0, zs(20.0)),
        pelvis_rot: v(3.0, 0.0, 4.0),
        chest_rot: v(-6.0, 0.0, -4.0),
        head_rot: v(-10.0, 0.0, 5.0),
        head_scale: 1.06,
        span_mul: 1.0,
        arm_mul: 1.1,
        leg_mul: 1.0,
        ankle: Sides(v(-2.7, 3.4, zs(1.8)), v(2.7, 1.8, zs(1.8))),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        knee_pole: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        hand: Sides(v(-6.8, -4.6, zs(17.2)), v(8.4, -6.4, zs(24.6))),
        elbow_pole: Sides(v(-0.9, 0.4, -0.5), v(1.2, 0.5, 0.2)),
        ..Pose::default()
    };
    let js = Pose::solve(&pose);
    let (s, hs, rc, rp, rh) = (js.s, js.hs, js.rc, js.rp, js.rh);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(torso(&js, -0.3, 0.95));
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, 0.9, true));
        ops.extend(leg(&js, sx, 0.85));
    }
    let (hb, hd) = head(cfg, &js, false, false, 0.8, false);
    let ps = |q: V3| js.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    let e = |q: V3, r: V3, ms: M3| Ellipsoid(ps(q), r * hs, rh * ms);
    let pp = |q: V3| js.pelvis + rp * (q * s);
    let pc = |q: V3| js.chest + rc * (q * s);

    // gown: a long skirt in pipe folds to a moss-fringed hem, falling clear of the bare feet
    ops.push(add(Cone(pp(v(0.0, 0.0, 0.8)), v(0.4, 1.0, zs(4.2)), 2.9 * s, 4.6 * s), 0.6));
    for j in 0..16 {
        let a = TAU * j as f64 / 16.0;
        let top = pp(v(2.6 * a.cos(), 1.8 * a.sin(), 0.6));
        let bot = v(0.4 + 4.9 * a.cos(), 1.0 + 4.0 * a.sin(), zs(4.4));
        ops.push(add(Cone(top, bot, 0.55 * s, 0.85 * s), 0.25));
    }
    let kc = (js.knee[-1.0] + js.knee[1.0]) / 2.0;
    ops.push(add(Ellipsoid(kc + v(0.0, 0.2, 0.0), v(3.2, 1.8, 2.4) * s / 1.45, js.rp), 0.8));
    // the gown pulled to each knee, sagging folds slung between them
    for sx in [-1.0, 1.0] {
        let kn = js.knee[sx] + v(0.0, -0.7, 0.2);
        for a in [-50.0_f64, -15.0, 20.0].map(f64::to_radians) {
            let d = v(a.sin() * 0.25, -0.1, -1.0);
            ops.push(add(Cone(kn + d * 0.3, kn + d * (kn[2] - zs(4.4)), 0.45, 0.75), 0.3));
        }
    }
    for (j, dz) in [-0.6, -1.8].into_iter().enumerate() {
        let (a0, a1) = (js.knee[-1.0] + v(0.3, -0.8, dz), js.knee[1.0] + v(-0.3, -0.8, dz));
        ops.extend(bezier_tube_ops(
            a0,
            (a0 + a1) / 2.0 + v(0.0, -0.6 - 0.2 * j as f64, -1.2 - 0.3 * j as f64),
            a1,
            0.42,
            0.42,
            8,
            0.25,
        ));
    }

    // mantle of moss over the shoulders, with leaves and thorned edges
    ops.push(add(Ellipsoid(pc(v(0.0, 0.5, 1.2)), v(4.6, 3.4, 2.2) * s / 1.45 * 1.0, rc), 0.7));
    for (_, sx) in [-1.0, 1.0].into_iter().enumerate() {
        ops.push(add(Ellipsoid(pc(v(sx * 3.4, 0.0, 1.8)), v(2.2, 2.0, 1.4), rc), 0.5));
    }

    // the staff, planted at her right, gripped at the hand
    let g_r = js.hand[-1.0];
    let butt = v(-8.0, -5.2, zs(0.2));
    let ax = (g_r - butt).unit();
    let top = g_r + ax * 10.5;
    let (fb, fd) = fist(cfg, g_r, ax, v(-1.0, 0.2, 0.2).unit(), 1.0);
    ops.extend(fb);
    let own = det.len();
    det.extend(fd);
    let staff = bezier_tube_ops(butt, (butt + top) / 2.0 + v(0.5, 0.3, 0.0), top, cfg.r_haft(0.55), cfg.r_haft(0.45), 12, 0.1);

    // the free hand, raised and open
    let mut hops = Vec::<Op>::new();
    hops.extend(hand(
        cfg,
        js.wrist[1.0],
        (js.hand[1.0] - js.elbow[1.0] + v(0.0, 0.0, 0.4)).unit(),
        v(0.0, 0.2, -1.0),
        1.2,
        24.0,
        18.0,
        1.0,
    ));
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(56.0)), h1);
    f.apply_ops(&ops);
    f.apply_ops(&staff);
    f.apply_each(&det);
    f.apply_each(&det[own..]);
    f.apply_each(&hops);

    // the face: long hooked nose, high cheekbones, sharp chin, fey ears
    // long nose
    f.add(Cone(ps(v(0.0, -2.1, 0.3)), ps(v(0.0, -3.5, -0.95)), rf(0.36 * hs), rf(0.22 * hs)), 0.25);
    // its hook
    f.add(Cone(ps(v(0.0, -3.5, -0.95)), ps(v(0.0, -3.2, -1.35)), rf(0.22 * hs), fp(cfg.tip(0.1), 0.45)), 0.1);
    // sharp chin
    f.add(e(v(0.0, -2.0, -2.1), v(0.5, 0.45, 0.45), M3::ID), 0.3);
    for sx in [-1.0, 1.0] {
        // sunken cheeks under high bones
        f.sub(e(v(sx * 1.25, -1.6, -0.95), v(0.4, 0.5, 0.55), M3::ID), 0.25);
        // heavy brow
        f.add(e(v(sx * 0.62, -2.05, 0.4), v(0.5, 0.25, 0.2), M3::ID), 0.12);
        // a glint in each eye
        f.add(Sphere(ps(v(sx * 0.6, -2.1, 0.1)), rf(0.2)), 0.03);
        // long pointed fey ears
        let (b0, tips) = (ps(v(sx * 1.85, 0.2, -0.1)), ps(v(sx * 3.9, 0.6, 1.2)));
        f.add(Cone(b0, tips, rf(0.5), cfg.tip(0.12)), 0.2);
    }
    // thin mouth
    f.sub(rod(ps(v(-0.7, -2.2, -1.55)), ps(v(0.7, -2.2, -1.55)), 0.1 * hs), 0.05);

    // antler crown of thorned tines round the skull
    for j in 0..7 {
        let a = TAU * j as f64 / 7.0 + 0.2;
        let base = ps(v(1.9 * a.cos(), 0.5 + 1.9 * a.sin(), 1.9));
        let dirn = (rh * v(0.55 * a.cos(), 0.55 * a.sin(), 1.0)).unit();
        // tall and short tines alternate
        let ln = if j % 2 == 0 { 4.6 } else { 2.6 };
        let q = [base, base + dirn * ln * 0.45 + v(0.0, 0.0, 0.2), base + dirn * ln * 0.85, base + dirn * ln];
        // five points on each straight part
        let mut q: Vec<V3> =
            q.windows(2).flat_map(|w| (0..5).map(|i| w[0].lerp(w[1], 0.2 * i as f64)).collect::<Vec<_>>()).collect();
        q.push(base + dirn * ln);
        f.apply_ops(&bezier_tube_ops(q[0], q[q.len() / 3], q[q.len() - 1], rf(0.42), cfg.tip(0.2), 6, 0.1));
        // a thorn on the tall tine
        if j % 2 == 0 {
            let m = q[q.len() / 2];
            f.add(Cone(m, m + (dirn + v(0.0, 0.0, 0.5)).unit() * 1.2, rf(0.26), cfg.tip(0.1)), 0.06);
        }
    }
    let band = linspace(0.0, TAU, 16).map(|a: f64| ps(v(2.2 * a.cos(), 0.5 + 2.2 * a.sin(), 2.2))).collect::<Vec<_>>();
    for i in 0..band.len() {
        // circlet of bramble
        f.add(Cone(band[i], band[(i + 1) % band.len()], rf(0.34), rf(0.34)), 0.1);
    }

    // long grey-green hair streaming back, matted with burrs
    for j in 0..16 {
        let a = (-140.0 + 280.0 * j as f64 / 15.0).to_radians();
        let q0 = ps(v(1.9 * a.sin(), 0.4 + 1.5 * a.cos() * 0.6, 1.0));
        let out = (rh * v(a.sin(), 0.4 * a.cos() + 0.3, 0.0)).unit();
        let ln = rng.uniform(7.0, 10.0);
        let mut q2 = q0 + out * 1.6 + v(0.0, 0.0, -ln);
        q2[2] = q2[2].max(zs(4.5));
        let q1 = q0 + out * 1.8 + v(0.0, 0.0, -1.2);
        f.apply_ops(&bezier_tube_ops(q0, q1, q2, rf(0.45), rf(0.26), 8, 0.12));
        // matted knots and burrs
        for t in rng.uniforms(0.35, 0.9, 2).iter().copied() {
            let c = q0 * (1.0 - t).powi(2) + q1 * (2.0 * (1.0 - t) * t) + q2 * (t * t);
            f.add(Sphere(c, rf(0.42)), 0.14);
        }
    }

    // the staff: wrapping bramble, knots, thorns and a seed-pod orb in a cage of tines
    for t in [0.2, 0.42, 0.66, 0.84] {
        let q = butt + (top - butt) * t;
        f.add(Sphere(q + v(0.3, 0.2, 0.0), rf(0.55)), 0.15);
        for j in 0..4 {
            let a = TAU * j as f64 / 4.0 + t * 7.0;
            let side = ax.cross(UP).unit();
            let d = (side * a.cos() + ax.cross(side) * a.sin() + ax * 0.2).unit();
            // bramble thorns
            f.add(Cone(q + d * 0.3, q + d * 1.5, rf(0.22), cfg.tip(0.08)), 0.04);
        }
    }
    let orb = top + ax * 1.6;
    // seed-pod orb
    f.add(Ellipsoid(orb, v(1.5, 1.5, 2.0), M3::ID), 0.2);
    for j in 0..4 {
        let a = TAU * j as f64 / 4.0;
        let side = ax.cross(UP).unit();
        let d = (side * a.cos() + ax.cross(side) * a.sin()).unit();
        let c0 = orb + d * 1.3 + ax * 0.3;
        f.apply_ops(&bezier_tube_ops(c0, c0 + d * 0.8 + ax * 1.0, orb + d * 2.0 + ax * 2.4, rf(0.3), cfg.tip(0.1), 5, 0.06));
    }

    // sleeves hanging in tatters, the mantle's thorned edge
    for sx in [-1.0, 1.0] {
        let el = js.elbow[sx];
        for _ in 0..4 {
            let a = rng.uniform(-0.6, 0.6);
            let q = el + v(sx * 0.8 + a, 0.2, 0.0);
            f.add(Cone(q, q + v(sx * 0.3, 0.1, -rng.uniform(2.6, 3.6)), rf(0.7), rf(0.42)), 0.12);
        }
    }
    for j in 0..8 {
        let a = TAU * j as f64 / 8.0;
        let q = v(0.4 + 4.4 * a.cos(), 1.0 + 3.4 * a.sin(), zs(4.5));
        f.add(Cone(q, q + v(0.25 * a.cos(), 0.25 * a.sin(), -rng.uniform(0.7, 1.2)), rf(0.5), rf(0.32)), 0.12);
    }
    // leaves on the gown's hem
    for j in 0..6 {
        let a = TAU * (j as f64 + 0.5) / 6.0;
        let q = v(0.4 + 5.3 * a.cos(), 1.0 + 4.3 * a.sin(), zs(3.2));
        let d = v(a.cos(), a.sin(), -0.6).unit();
        f.add(leaf(q, d, 0.9, 1.5, 0.3 * j as f64), 0.08);
    }
    f.floor(h - 0.6);
    f.within(r_top - 0.25);
    let head_top = ps(v(0.0, 0.15, 3.75))[2] - h;
    let m_fig = f.to_solid()?;

    // the fairy ring: toadstools, moss stones, a fern, a stag skull and bramble runners
    let mut gops = Vec::new();
    for j in 0..7 {
        let a = TAU * j as f64 / 7.0 + 0.3;
        let c = v(12.6 * a.cos(), 12.6 * a.sin() - 1.0, zs(0.0));
        let r = rng.uniform(1.0, 1.5);
        gops.extend([
            add(Cone(c, c + v(0.0, 0.0, 2.8 * r / 1.2), rf(0.5 * r), rf(0.4 * r)), 0.15),
            add(Ellipsoid(c + v(0.0, 0.0, 2.8 * r / 1.2 + 0.2), v(1.5 * r, 1.5 * r, 0.7 * r), M3::ID), 0.15),
        ]);
        // spots on the cap
        for k in 0..3 {
            let b = c + v(0.6 * r * (k as f64 * 2.1).cos(), 0.6 * r * (k as f64 * 2.1).sin(), 2.8 * r / 1.2 + 0.85 * r);
            gops.push(add(Sphere(b, 0.22 * r), 0.06));
        }
    }
    for (x, y, r, ht) in [(-13.6, -7.4, 2.3, 4.0), (9.8, 11.4, 2.0, 3.2), (-6.4, 14.2, 1.8, 2.6), (15.8, -6.2, 1.7, 2.4)] {
        // moss stones
        gops.push(add(Ellipsoid(v(x, y, zs(0.4)), v(r * 1.2, r, ht * 0.5), M3::ID), 0.45));
    }
    // a fern clump: fronds from the root
    for j in 0..5 {
        let a = TAU * j as f64 / 5.0;
        let root = v(-10.2, 9.0, zs(0.2));
        let tips = root + v(2.6 * a.cos(), 2.6 * a.sin(), 2.4);
        gops.extend(bezier_tube_ops(root, (root + tips) / 2.0 + v(0.0, 0.0, 1.2), tips, 0.4, 0.3, 6, 0.06));
    }
    for (a, b) in [(v(-2.0, -18.0, zs(0.3)), v(-7.6, -16.0, zs(0.3))), (v(9.0, -14.0, zs(0.3)), v(11.6, -18.5, zs(0.3)))] {
        gops.extend(bezier_tube_ops(a, (a + b) / 2.0 + v(0.0, 0.0, 0.9), b, rf(0.5), rf(0.3), 8, 0.1));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.09), 0.6);
    ground.apply_each(&skull_ops(cfg, v(-6.8, 14.8, zs(1.4)), 40.0, -14.0, 0.0, 0.9, false, None));
    // the stag skull, half in the loam
    ground.floor(h - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    figure(Manifold::batch_union(&[base, ground.to_solid()?, m_fig]), &[("head_top", head_top)])
}
