//! Green Hag, Medium, 25 mm base: a hunched, gaunt crone in swamp rags stooping over a bubbling
//! cauldron, leaning on a gnarled staff crowned with an animal skull in her right hand, the left hand
//! hooked over the pot, long clawed fingers spread as she casts a pinch of something into the brew.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::monster::parts::skull_ops;
use crate::kits::parts::{bezier_tube_ops, bone_ops};
use crate::kits::pose::{arm, fist, head, leg, torso, Pose, Sides};
use crate::kits::talons::hand;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

/// Columns to the side, forward and up.
fn basis_z(fwd: V3) -> M3 {
    M3([fwd.unit().cross(UP), fwd.unit(), UP])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 8282;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(fp(0.1, 0.105));
    let zs = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let pose = Pose {
        scale: 0.92,
        pelvis: v(0.4, 2.2, zs(13.6)),
        pelvis_rot: v(14.0, 0.0, 8.0),
        chest_rot: v(34.0, 0.0, -4.0),
        head_rot: v(-30.0, 0.0, 6.0),
        span_mul: 0.86,
        head_scale: 1.18,
        ankle: Sides(v(-1.8, 3.6, zs(1.7)), v(2.0, 1.0, zs(1.7))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        knee_pole: Sides(v(-0.1, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        hand: Sides(v(-4.8, -3.2, zs(15.0)), v(2.6, -6.2, zs(14.6))),
        elbow_pole: Sides(v(-0.8, 0.5, -0.3), v(0.7, 0.6, -0.4)),
        ..Pose::default()
    };
    let js = Pose::solve(&pose);
    let s = js.s;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(torso(&js, -0.5, 0.9));
    // the hump
    ops.push(add(Ellipsoid(js.chest + js.rc * v(0.0, 1.4, 1.6) * s, v(3.0, 1.8, 2.4) * s, js.rc), 1.2));
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, 0.8, true));
        ops.extend(leg(&js, sx, 0.85));
        let (an, tf) = (js.ankle[sx], js.toe[sx]);
        let fc = v(an[0], an[1], zs(0.55)) + tf * 1.0;
        // bare bony foot
        ops.push(add(Ellipsoid(fc, v(0.85, 1.9, 0.6), basis_z(tf)), 0.4));
        for t in 0..4 {
            let tq = fc + tf * 1.8 + tf.cross(UP) * (t as f64 - 1.5) * 0.36;
            // long toes
            det.push(add(Cone(tq - tf * 0.4, tq + tf * 0.55 + v(0.0, 0.0, -0.15), rf(0.26), rf(0.18)), 0.06));
        }
    }
    let (hb, hd) = head(cfg, &js, false, false, 0.85, false);
    let ps = |q: V3| js.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    let hs = js.hs;
    let e = |q: V3, r: V3, rr: M3| Ellipsoid(ps(q), r * hs, js.rh * rr);

    // ragged dress and shawl
    let pp = |q: V3| js.pelvis + js.rp * (q * s);
    let pc = |q: V3| js.chest + js.rc * (q * s);
    for j in 0..14 {
        let a = TAU * j as f64 / 14.0;
        let top = pp(v(2.8 * a.cos(), 2.0 * a.sin(), 0.6));
        let bot = v(0.3 + 4.0 * a.cos(), 1.2 + 3.4 * a.sin(), zs(1.6));
        ops.push(add(Cone(top, bot, 0.7 * s, 0.95 * s), 0.25));
    }
    // skirt body
    ops.push(add(Cone(pp(v(0.0, 0.0, 0.6)), v(0.3, 1.2, zs(1.8)), 2.6 * s, 3.4), 0.5));
    let kc = (js.knee[-1.0] + js.knee[1.0]) / 2.0;
    // dress over the knees, smaller
    ops.push(add(Ellipsoid(kc + v(0.0, 0.2, 0.0), v(3.0, 1.6, 2.2), js.rp), 0.9));
    // the cloth pulled tight over each bent knee and falling from it in folds to the hem
    for sx in [-1.0, 1.0] {
        let kn = js.knee[sx] + v(0.0, -0.7, 0.2);
        ops.push(add(Sphere(kn, 1.25), 0.5));
        for (_, a) in [-55.0, -20.0, 15.0, 50.0].map(f64::to_radians).into_iter().enumerate() {
            let d = v(a.sin() * 0.28, -0.12, -1.0);
            let bot = kn + d * (kn[2] - zs(1.7));
            ops.push(add(Cone(kn + d * 0.3 + v(a.sin() * 0.6, 0.0, 0.0), bot, 0.4, 0.7), 0.35));
        }
    }
    // sagging folds slung between the knees
    for (j, dz) in [-0.4, -1.5, -2.7].into_iter().enumerate() {
        let (a0, a1) = (js.knee[-1.0] + v(0.3, -0.8, dz), js.knee[1.0] + v(-0.3, -0.8, dz));
        ops.extend(bezier_tube_ops(
            a0,
            (a0 + a1) / 2.0 + v(0.0, -0.5 - 0.2 * j as f64, -1.0 - 0.3 * j as f64),
            a1,
            0.4,
            0.4,
            8,
            0.25,
        ));
    }
    // shawl over the hump
    ops.push(add(Ellipsoid(pc(v(0.0, 0.8, 1.8)), v(4.1, 3.2, 2.0) * s, js.rc), 0.5));

    // the staff, planted, in the right fist
    let g_r = js.hand[-1.0];
    let butt = v(-5.6, -4.6, zs(0.3));
    let ax = (g_r - butt).unit();
    let top = g_r + ax * 7.0;
    let (fb, fd) = fist(cfg, g_r, ax, v(-1.0, 0.2, 0.2).unit(), 1.0);
    ops.extend(fb);
    let own = det.len();
    det.extend(fd);
    let staff = bezier_tube_ops(butt, (butt + top) / 2.0 + v(0.5, 0.3, 0.0), top, cfg.r_haft(0.5), cfg.r_haft(0.42), 12, 0.1);

    // the free hand: long knuckled claws over the pot
    let mut hops = Vec::<Op>::new();
    hops.extend(hand(
        cfg,
        js.wrist[1.0],
        (js.hand[1.0] - js.elbow[1.0] + v(0.0, 0.0, -0.6)).unit(),
        v(0.0, 0.2, -1.0),
        1.15,
        20.0,
        26.0,
        1.0,
    ));
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(30.0)), h1);
    f.apply_ops(&ops);
    f.apply_ops(&staff);
    f.apply_each(&det);
    f.apply_each(&det[own..]);
    f.apply_each(&hops);

    // the face
    // long hooked nose
    f.add(Cone(ps(v(0.0, -2.1, 0.3)), ps(v(0.0, -3.4, -1.05)), rf(0.36 * hs), rf(0.22 * hs)), 0.25);
    // its hook
    f.add(Cone(ps(v(0.0, -3.4, -1.05)), ps(v(0.0, -3.1, -1.45)), rf(0.22 * hs), fp(cfg.tip(0.1), 0.45)), 0.1);
    // wart, big enough to read at 25 mm
    f.add(Sphere(ps(v(0.24, -2.95, -0.55)), rf(0.3)), 0.05);
    // a second on the cheek
    f.add(Sphere(ps(v(-0.9, -2.05, -0.75)), rf(0.24)), 0.04);
    for sx in [-1.0, 1.0] {
        // a glint in each sunken eye
        f.add(Sphere(ps(v(sx * 0.6, -2.1, 0.1)), rf(0.2)), 0.03);
    }
    // jutting chin
    f.add(e(v(0.0, -2.0, -2.05), v(0.5, 0.45, 0.45), M3::ID), 0.3);
    for sx in [-1.0, 1.0] {
        // sunken cheeks
        f.sub(e(v(sx * 1.2, -1.6, -0.95), v(0.4, 0.5, 0.55), M3::ID), 0.25);
        // heavy brow
        f.add(e(v(sx * 0.62, -2.05, 0.4), v(0.5, 0.25, 0.2), M3::ID), 0.12);
        // big pointed ears
        let (b0, tips) = (ps(v(sx * 1.85, 0.2, -0.2)), ps(v(sx * 3.3, 0.9, 0.9)));
        f.add(Cone(b0, tips, rf(0.5), cfg.tip(0.14)), 0.2);
    }
    // thin wide mouth
    f.sub(rod(ps(v(-0.7, -2.2, -1.5)), ps(v(0.7, -2.2, -1.5)), 0.1 * hs), 0.05);
    if !cfg.fdm {
        // snaggle tooth
        f.add(Cone(ps(v(0.3, -2.25, -1.45)), ps(v(0.32, -2.3, -1.8)), rf(0.16), cfg.tip(0.08)), 0.03);
    }

    // lank, matted hair hanging forward and down the back
    for j in 0..18 {
        let a = (-150.0 + 300.0 * j as f64 / 17.0).to_radians();
        let q0 = ps(v(1.9 * a.sin(), 0.4 + 1.6 * a.cos() * 0.6, 1.2));
        let out = (js.rh * v(a.sin(), 0.4 * a.cos() + 0.3, 0.0)).unit();
        let ln = rng.uniform(5.0, 8.0);
        let mut q2 = q0 + out * 1.2 + v(0.0, 0.0, -ln);
        q2[2] = q2[2].max(zs(4.0));
        let q1 = q0 + out * 1.4 + v(0.0, 0.0, -1.0);
        f.apply_ops(&bezier_tube_ops(q0, q1, q2, rf(0.45), rf(0.28), 8, 0.12));
        let mut knot = q0;
        // matted knots along the lock
        for t in rng.uniforms(0.3, 0.9, 2).iter().copied() {
            let c = q0 * (1.0 - t).powi(2) + q1 * (2.0 * (1.0 - t) * t) + q2 * (t * t);
            knot = c;
            f.add(Ellipsoid(c, v(0.5, 0.5, 0.7), M3::ID), 0.15);
        }
        // clumped with its neighbour: a web of matted hair between them
        if j % 3 == 0 && j < 17 {
            let b2 = q2 + v(0.0, 0.0, 1.2);
            f.add(rod(knot, b2 + out * 0.6, 0.38), 0.2);
        }
    }

    // staff: knots, a cord binding, an antlered skull and charms
    for t in [0.25, 0.5, 0.7] {
        let q = butt + (top - butt) * t;
        f.add(Sphere(q + v(0.3, 0.2, 0.0), rf(0.5)), 0.15);
    }
    for j in 0..5 {
        f.add(Ring(top - ax * (0.6 + 0.3 * j as f64), ax.unit(), cfg.r_haft(0.45) + 0.05, rf(0.16)), 0.03);
    }
    let sk = skull_ops(cfg, top + ax * 1.0, -20.0, -10.0, 0.0, 0.68, false, None);
    f.apply_each(&sk);
    // antlers
    for sx in [-1.0, 1.0] {
        let a0 = top + ax * 1.8 + v(sx * 0.8, 0.3, 0.0);
        f.apply_ops(&bezier_tube_ops(a0, a0 + v(sx * 1.4, 0.6, 1.4), a0 + v(sx * 1.6, 1.4, 3.0), rf(0.44), rf(0.26), 7, 0.08));
        f.apply_ops(&bezier_tube_ops(
            a0 + v(sx * 1.3, 0.5, 1.2),
            a0 + v(sx * 2.2, 0.0, 1.6),
            a0 + v(sx * 2.6, -0.2, 2.4),
            rf(0.36),
            rf(0.26),
            5,
            0.06,
        ));
        // extra tines
        for (t0, dv) in [(0.35, v(sx * 0.3, -0.9, 0.9)), (0.75, v(-sx * 0.5, -0.6, 1.0))] {
            let q = a0 + v(sx * 1.4, 0.6, 1.4) * (2.0 * t0 * (1.0 - t0)) * 2.0 + v(sx * 1.6, 1.4, 3.0) * t0 * t0;
            f.apply_ops(&bezier_tube_ops(q, q + dv * 0.6, q + dv * 1.2, rf(0.34), rf(0.26), 4, 0.06));
        }
    }
    // two charms on cords
    for (j, dx) in [-0.6, 0.6].into_iter().enumerate() {
        let c0 = top - ax * 0.8 + v(dx, -0.4, 0.0);
        let c1 = c0 + v(dx * 0.3, -0.2, -1.8 - 0.6 * j as f64);
        f.add(rod(c0, c1, rf(0.26)), 0.04);
        // a bone-and-feather charm, large enough to read
        f.add(Ellipsoid(c1 + v(0.0, 0.0, -0.5), v(0.55, 0.35, 0.72), M3::ID), 0.06);
        // a bead above it
        f.add(Sphere(c1 + v(0.0, 0.0, 0.1), rf(0.32)), 0.04);
    }
    // the shawl's rolled edge round the hump and a tattered fringe hanging from it
    let sc = pc(v(0.0, 0.8, 1.0));
    let mut edge = Vec::new();
    for a in linspace(-0.85 * PI, 0.85 * PI, 23) {
        let dirn = (js.rc * v(a.sin(), a.cos(), -0.15)).unit();
        let q = f.surface_point(sc, dirn, 7.0);
        if let Some(q) = q {
            edge.push((q, dirn));
        }
    }
    for ((q0, d0), (q1, d1)) in edge[..edge.len() - 1].to_vec().iter().copied().zip(edge[1..].to_vec().iter().copied()) {
        if (q1 - q0).len() < 2.0 {
            f.add(rod(q0 + d0 * 0.15, q1 + d1 * 0.15, rf(0.36)), 0.1);
        }
    }
    for (_, (q, d0)) in edge.iter().step_by(2).copied().enumerate() {
        let ln = rng.uniform(1.0, 2.2);
        // tatters
        f.add(Cone(q + d0 * 0.1, q + d0 * 0.35 + v(0.0, 0.0, -ln), rf(0.4), rf(0.3)), 0.1);
    }
    // ragged hem tatters
    for j in 0..14 {
        let a = TAU * j as f64 / 14.0;
        let q = v(0.3 + 3.9 * a.cos(), 1.2 + 3.3 * a.sin(), zs(1.8));
        f.add(Cone(q, q + v(0.3 * a.cos(), 0.3 * a.sin(), -rng.uniform(0.8, 1.4)), rf(0.5), rf(0.35)), 0.12);
    }
    f.floor(h - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(js.head, UP, 4.0);
    let head_top = tp.ok_or("no surface above the head")?[2] - h;
    let m_fig = f.to_solid()?;

    // the swamp bank: cauldron on three legs over a fire of sticks, bubbling brew, toad, mushrooms, bones
    let cc = v(1.6, -7.4, zs(3.6));
    // the open pot
    // rim
    // the brew's surface
    let mut gops = vec![
        add(Ellipsoid(cc, v(3.0, 3.0, 2.6), M3::ID), 0.0),
        sub(Ellipsoid(cc + v(0.0, 0.0, 1.5), v(2.05, 2.05, 1.5), M3::ID), 0.1),
        add(Ring(cc + v(0.0, 0.0, 1.75), UP, 2.45, 0.5), 0.2),
        add(Ellipsoid(cc + v(0.0, 0.0, fp(1.05, 0.85)), v(2.2, 2.2, fp(0.4, 0.75)), M3::ID), 0.1),
    ];
    // bubbles and a burst one
    for j in 0..11 {
        let (a, r) = (rng.uniform(0.0, TAU), rng.uniform(0.0, 1.3));
        let b = cc + v(r * a.cos(), r * a.sin(), 1.35);
        gops.push(add(Sphere(b, rng.uniform(0.35, 0.6)), 0.1));
        if j == 0 {
            gops.push(sub(Sphere(b + v(0.0, 0.0, 0.35), 0.3), 0.05));
        }
    }
    // steam curling up off the brew
    for j in 0..3 {
        let a = TAU * j as f64 / 4.0 + 0.3;
        let b0 = cc + v(0.9 * a.cos(), 0.9 * a.sin(), 1.3);
        // a wisp of swelling puffs, curling as it rises
        for i in 0..5 {
            let t = i as f64 / 4.0;
            let q = b0 + v(0.5 * (3.0 * t + a).sin(), 0.5 * (3.0 * t + a).cos(), 0.55 * i as f64);
            gops.push(add(Sphere(q, 0.42 + 0.22 * t), 0.35));
        }
    }
    // three legs
    for j in 0..3 {
        let a = TAU * j as f64 / 3.0 + 0.4;
        let d = v(a.cos(), a.sin(), 0.0);
        gops.push(add(Cone(cc + d * 2.0 + v(0.0, 0.0, -1.2), cc + d * 2.6 + v(0.0, 0.0, -3.5), 0.5, 0.42), 0.2));
    }
    // fire of crossed sticks under the pot
    for j in 0..6 {
        let a = PI * j as f64 / 6.0;
        let d = v(a.cos(), a.sin(), 0.25);
        gops.push(add(rod(cc + v(0.0, 0.0, -3.3) - d * 1.8, cc + v(0.0, 0.0, -2.6) + d * 1.4, fp(rf(0.36), 0.62)), 0.05));
    }
    // a toad
    let tc = v(-7.6, -3.8, zs(0.7));
    gops.extend([
        add(Ellipsoid(tc, v(1.2, 1.5, 0.8), M3::ID), 0.0),
        add(Ellipsoid(tc + v(0.0, -1.1, 0.25), v(0.8, 0.6, 0.5), M3::ID), 0.3),
    ]);
    for sx in [-1.0, 1.0] {
        gops.push(add(Sphere(tc + v(sx * 0.45, -1.3, 0.65), 0.28), 0.05));
    }
    // mushrooms
    for c in [(7.6, 3.6), (8.6, 1.8), (7.0, 5.6)] {
        gops.extend([
            add(Cone(v(c.0, c.1, zs(0.0)), v(c.0, c.1, zs(1.3)), rf(0.38), rf(0.32)), 0.1),
            add(Ellipsoid(v(c.0, c.1, zs(1.5)), v(0.95, 0.95, 0.5), M3::ID), 0.12),
        ]);
    }
    gops.extend(bone_ops(cfg, v(-6.0, 6.0, zs(0.45)), v(-3.0, 8.4, zs(0.45)), 0.38, 0.65));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.09), 0.6);
    ground.floor(h - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    figure(Manifold::batch_union(&[base, ground.to_solid()?, m_fig]), &[("head_top", head_top)])
}
