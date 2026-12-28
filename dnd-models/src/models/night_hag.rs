//! Night Hag, Medium, 25 mm base: a fiendish crone of the Gray Waste standing tall and hooded over a
//! sleeper's soul, ridged horns breaking out through her hood, holding up a glowing heartstone on its chain
//! in her long-taloned left hand, a gnarled staff crowned with a skull in her right, a bulging soul bag at
//! her feet.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, claws, parts, pose};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Prim, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

fn basis_z(fwd: V3) -> M3 {
    M3([fwd.unit().cross(v(0.0, 0.0, 1.0)), fwd.unit(), v(0.0, 0.0, 1.0)])
}

/// Faceted stone, axis Z: n crown facets cut to a flat table, a short girdle band, n pavilion facets to a culet.
fn gem(c: V3, r: f64, crown: f64, table: f64, pav: f64, n: usize) -> impl Prim {
    let th = (0..n).map(|k| 2.0 * PI * k as f64 / n as f64).collect::<Vec<_>>();
    let nu = th.iter().copied().map(|t| v(crown * t.cos(), crown * t.sin(), r) / crown.hypot(r)).collect::<Vec<_>>();
    let nl = th.iter().copied().map(|t| v(pav * t.cos(), pav * t.sin(), -r) / pav.hypot(r)).collect::<Vec<_>>();
    let (ou, ol) = (r * crown / crown.hypot(r), r * pav / pav.hypot(r));
    let fn_ = move |p: V3| {
        let [x, y, z] = (p - c).0;
        let mut d = z - crown * table;
        for k in 0..n {
            d = d.max(x * nu[k][0] + y * nu[k][1] + (z - 0.12) * nu[k][2] - ou);
            d = d.max(x * nl[k][0] + y * nl[k][1] + (z + 0.12) * nl[k][2] - ol);
            d = d.max(x * th[k].cos() + y * th[k].sin() - r);
        }
        d
    };
    let e = r + 0.3;
    Func(fn_, c - v(e, e, pav + 0.3), c + v(e, e, crown + 0.3))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1122;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.095);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 0.94,
        pelvis: v(0.4, 1.8, zz(14.2)),
        pelvis_rot: v(8.0, 0.0, 8.0),
        chest_rot: v(22.0, 0.0, -4.0),
        head_rot: v(-14.0, 0.0, 6.0),
        span_mul: 0.86,
        head_scale: 1.18,
        ankle: Sides(v(-1.6, 3.2, zz(1.7)), v(1.8, 2.4, zz(1.7))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        knee_pole: Sides(v(-0.1, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        hand: Sides(v(-5.0, -3.4, zz(16.4)), v(5.6, -4.8, zz(20.6))),
        elbow_pole: Sides(v(-0.8, 0.5, -0.3), v(0.7, 0.6, -0.4)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(pose::torso(&jt, -0.5, 0.9));
    ops.push(add(Ellipsoid(jt.chest + jt.rc * v(0.0, 1.4, 1.6) * s, v(3.0, 1.8, 2.4) * s, jt.rc), 1.2)); // the hump
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.8, true));
        ops.extend(pose::leg(&jt, sx, 0.85));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let fc = v(an[0], an[1], zz(0.55)) + tf * 1.0;
        ops.push(add(Ellipsoid(fc, v(0.85, 1.9, 0.6), basis_z(tf)), 0.4)); // bare bony foot
        for t in 0..4 {
            let tq = fc + tf * 1.8 + tf.cross(v(0.0, 0.0, 1.0)) * (t as f64 - 1.5) * 0.36;
            // long toes
            det.push(add(
                Cone(tq - tf * 0.4, tq + tf * 0.55 + v(0.0, 0.0, -0.15), cfg.r_feature(0.26), cfg.r_feature(0.18)),
                0.06,
            ));
        }
    }
    let (hb, hd) = pose::head(cfg, &jt, false, false, 0.85, false);
    let pp = |q: V3| jt.on_head(q);
    let hood_out = Ellipsoid(pp(v(0.0, 0.6, 0.3)), v(2.45, 2.7, 2.6) * jt.hs, jt.rh);
    let hood_in = Ellipsoid(pp(v(0.0, -2.6, -0.7)), v(1.75, 1.9, 2.45) * jt.hs, jt.rh);
    let (lo, hi) = hood_out.bbox();
    let hood = Func(move |p: V3| hood_out.at(p).max(-hood_in.at(p)), lo, hi);
    ops.extend(hb);
    det.extend(hd);
    let hs = jt.hs;
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, jt.rh);
    // ragged dress and shawl
    let ppp = |q: V3| jt.pelvis + jt.rp * (q * s);
    let pc = |q: V3| jt.chest + jt.rc * (q * s);
    for j in 0..14 {
        let a = 2.0 * PI * j as f64 / 14.0;
        let top = ppp(v(2.8 * a.cos(), 2.0 * a.sin(), 0.6));
        let bot = v(0.3 + 4.0 * a.cos(), 1.2 + 3.4 * a.sin(), zz(1.6));
        ops.push(add(Cone(top, bot, 0.7 * s, 0.95 * s), 0.25));
    }
    ops.push(add(Cone(ppp(v(0.0, 0.0, 0.6)), v(0.3, 1.2, zz(1.8)), 2.6 * s, 3.4), 0.5)); // skirt body
    ops.push(add(Cone(ppp(v(0.0, -0.8, 0.2)), v(0.3, -1.2, zz(1.8)), 2.5 * s, 3.1), 0.9)); // robe front falling straight
    for dx in [-2.2_f64, -0.9, 0.5, 1.9] {
        // long folds down the robe front
        ops.push(add(
            Cone(ppp(v(dx * 0.6, -2.2, -0.4)), v(0.3 + dx * 1.25, -3.9 + 0.35 * dx.abs(), zz(1.7)), 0.45 * s, 0.75),
            0.6,
        ));
    }
    // hooded cape: from the shawl down the back to the floor, in folds
    for j in 0..9 {
        let a = (15.0 + 150.0 * j as f64 / 8.0).to_radians();
        let top = pc(v(3.0 * a.cos(), 1.0 + 1.4 * a.sin(), 1.8));
        let bot = v(0.3 + 4.6 * a.cos(), 1.6 + 3.6 * a.sin(), zz(1.4));
        ops.push(add(Cone(top, bot, 0.75 * s, 1.05 * s), 0.35));
    }
    ops.push(add(Ellipsoid(v(0.4, 3.0, zz(10.5)), v(3.6, 1.9, 4.6), M3::ID), 1.0)); // the cape hangs clear of the hips
    ops.push(add(Ellipsoid(pc(v(0.0, 0.4, 1.8)), v(4.0, 2.8, 1.7) * s, jt.rc), 0.6)); // shawl over the hump
    // the staff, planted, in the right fist
    let g_r = jt.hand[-1.0];
    let butt = v(-5.6, -4.6, zz(0.3));
    let ax = (g_r - butt).unit();
    let top = g_r + ax * 7.0;
    let (fb, fd) = pose::fist(cfg, g_r, ax, v(-1.0, 0.2, 0.2).unit(), 1.0);
    ops.extend(fb);
    let grip = fd.len();
    det.extend(fd);
    let staff = bones::bezier_tube(butt, (butt + top) / 2.0 + v(0.5, 0.3, 0.0), top, cfg.r_haft(0.5), cfg.r_haft(0.42), 12, 0.1);
    // the free hand: long knuckled claws over the pot
    let mut hops = Vec::new();
    claws::hand(
        cfg,
        &mut hops,
        jt.wrist[1.0],
        (jt.hand[1.0] - jt.elbow[1.0] + v(0.0, 0.0, 0.4)).unit(),
        v(0.0, 0.0, 1.0),
        1.15,
        22.0,
        30.0,
        1.9,
        18.0,
    );
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(33.0)), h);
    ops.extend(staff);
    f.apply_ops(&ops);
    f.apply_each(&det);
    f.apply_each(&det[det.len() - grip..]);
    f.apply_each(&hops);
    // the face
    // long hooked nose
    f.add(Cone(pp(v(0.0, -2.1, 0.3)), pp(v(0.0, -3.4, -1.05)), cfg.r_feature(0.36 * hs), cfg.r_feature(0.22 * hs)), 0.25);
    f.add(Cone(pp(v(0.0, -3.4, -1.05)), pp(v(0.0, -3.1, -1.45)), cfg.r_feature(0.22 * hs), cfg.tip(0.1)), 0.1); // its hook
    f.add(Sphere(pp(v(0.22, -2.95, -0.55)), cfg.r_feature(0.2)), 0.04); // wart
    f.add(ee(v(0.0, -2.0, -2.05), v(0.5, 0.45, 0.45)), 0.3); // jutting chin
    for sx in [-1.0, 1.0] {
        f.sub(ee(v(sx * 1.2, -1.6, -0.95), v(0.4, 0.5, 0.55)), 0.25); // sunken cheeks
        f.add(ee(v(sx * 0.62, -2.05, 0.4), v(0.5, 0.25, 0.2)), 0.12); // heavy brow
    }
    f.sub(Cone(pp(v(-0.7, -2.2, -1.5)), pp(v(0.7, -2.2, -1.5)), 0.1 * hs, 0.1 * hs), 0.05); // thin wide mouth
    // the hood, its rolled rim round the face, and a seam down the crown
    f.add(hood, 0.3);
    let rim = linspace(-0.35, PI + 0.35, 25)
        .map(|a| pp(v(1.62 * a.cos(), -1.95 + 0.3 * a.cos().abs(), -0.75 + 2.3 * a.sin())))
        .collect::<Vec<_>>();
    for (q0, q1) in rim.windows(2).map(|w| (w[0], w[1])) {
        // rolled rim round the face
        f.add(Cone(q0, q1, cfg.r_feature(0.34), cfg.r_feature(0.34)), 0.25);
    }
    let seam =
        linspace(0.0, 1.0, 9).map(|t| pp(v(0.0, -1.5 + 4.0 * t, 0.3 + 2.55 * (PI * (0.25 + 0.6 * t)).sin()))).collect::<Vec<_>>();
    for (q0, q1) in seam.windows(2).map(|w| (w[0], w[1])) {
        // the seam over the crown
        f.add(Cone(q0, q1, cfg.r_feature(0.2), cfg.r_feature(0.2)), 0.15);
    }
    f.add(Ellipsoid(pp(v(0.0, 1.7, -1.9)), v(2.0, 1.4, 2.3) * hs, jt.rh), 0.8); // hood falling onto the cape
    // ram-like horns: rooted in the brow under the hood, breaking out through it and curling back, ridged
    for sx in [-1.0, 1.0] {
        let (p0, p1, p2) = (pp(v(sx * 0.75, -1.5, 1.5)), pp(v(sx * 3.4, -0.6, 3.8)), pp(v(sx * 3.6, 1.7, 1.2)));
        let (p3, p4) = (pp(v(sx * 3.3, 0.6, -0.6)), pp(v(sx * 2.7, -0.8, -0.2)));
        f.apply_ops(&bones::bezier_tube(p0, p1, p2, cfg.r_feature(0.62 * hs), cfg.r_feature(0.36), 14, 0.2));
        f.apply_ops(&bones::bezier_tube(p2, p3, p4, cfg.r_feature(0.36), cfg.r_feature(0.27), 7, 0.08));
        for t in linspace(0.3, 0.95, 8) {
            // annular ridges
            let c = p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t);
            let d = ((p1 - p0) * (2.0 * (1.0 - t)) + (p2 - p1) * (2.0 * t)).unit();
            f.add(
                Ring(c, d.unit(), cfg.r_feature(0.62 * hs) * (1.0 - t) + cfg.r_feature(0.36) * t - 0.02, cfg.r_feature(0.14)),
                0.06,
            );
        }
    }
    f.add(Cone(pp(v(0.3, -2.25, -1.45)), pp(v(0.32, -2.3, -1.8)), cfg.r_feature(0.16), cfg.tip(0.08)), 0.03); // snaggle tooth
    // lank, matted hair hanging forward and down the back
    for j in 0..12 {
        let a = (if j < 6 { -165.0 + 70.0 * j as f64 / 5.0 } else { 95.0 + 70.0 * (j as f64 - 6.0) / 5.0 }).to_radians();
        let q0 = pp(v(1.9 * a.sin(), 0.4 + 1.6 * a.cos() * 0.6, 1.2));
        let out = (jt.rh * v(a.sin(), 0.4 * a.cos() + 0.3, 0.0)).unit();
        let ln = rng.uniform(5.0, 8.0);
        let mut q2 = q0 + out * 1.2 + v(0.0, 0.0, -ln);
        q2[2] = q2[2].max(zz(4.0));
        f.apply_ops(&bones::bezier_tube(
            q0,
            q0 + out * 1.4 + v(0.0, 0.0, -1.0),
            q2,
            cfg.r_feature(0.45),
            cfg.r_feature(0.26),
            8,
            0.12,
        ));
    }
    // staff: knots, a cord binding, an antlered skull and charms
    for t in [0.25, 0.5, 0.7] {
        let q = butt + (top - butt) * t;
        f.add(Sphere(q + v(0.3, 0.2, 0.0), cfg.r_feature(0.5)), 0.15);
    }
    for j in 0..5 {
        f.add(Ring(top - ax * (0.6 + 0.3 * j as f64), ax.unit(), cfg.r_haft(0.45) + 0.05, cfg.r_feature(0.16)), 0.03);
    }
    let sk = parts::small_skull(cfg, top + ax * 1.0, -20.0, -10.0, 0.0, 0.68, false, None);
    f.apply_each(&sk);
    for sx in [-1.0, 1.0] {
        // antlers
        let a0 = top + ax * 1.8 + v(sx * 0.8, 0.3, 0.0);
        f.apply_ops(&bones::bezier_tube(
            a0,
            a0 + v(sx * 1.4, 0.6, 1.4),
            a0 + v(sx * 1.6, 1.4, 3.0),
            cfg.r_feature(0.44),
            cfg.r_feature(0.26),
            7,
            0.08,
        ));
        f.apply_ops(&bones::bezier_tube(
            a0 + v(sx * 1.3, 0.5, 1.2),
            a0 + v(sx * 2.2, 0.0, 1.6),
            a0 + v(sx * 2.6, -0.2, 2.4),
            cfg.r_feature(0.36),
            cfg.r_feature(0.26),
            5,
            0.06,
        ));
    }
    for (j, dx) in [-0.6, 0.6].into_iter().enumerate() {
        // two charms on cords
        let c0 = top - ax * 0.8 + v(dx, -0.4, 0.0);
        let c1 = c0 + v(dx * 0.3, -0.2, -1.8 - 0.6 * j as f64);
        f.add(Cone(c0, c1, cfg.r_feature(0.26), cfg.r_feature(0.26)), 0.04);
        f.add(Ellipsoid(c1 + v(0.0, 0.0, -0.4), v(0.4, 0.25, 0.55), M3::ID), 0.06);
    }
    // the heartstone on its chain, held up in the clawed left hand
    let hs_c = jt.hand[1.0] + v(0.0, -0.4, 2.4);
    f.add(gem(hs_c, 1.2, 1.05, 0.6, 1.9, 6), 0.0); // a cut hexagonal stone: table, crown facets, girdle, pavilion
    for j in 0..6 {
        // bright rays from the girdle points: the stone reads as glowing
        let a = (30.0 + 60.0 * j as f64).to_radians();
        let u = v(a.cos(), a.sin(), 0.0);
        let g0 = hs_c + u * 1.2 / 30.0_f64.to_radians().cos() * 0.92 + v(0.0, 0.0, -0.1);
        f.add(
            Cone(g0, g0 + u * 0.75 + v(0.0, 0.0, 0.12 * ((j % 2) as f64 * 2.0 - 1.0)), cfg.r_feature(0.32), cfg.tip(0.12)),
            0.05,
        );
    }
    // the bail at the culet
    f.add(Cone(hs_c + v(0.0, 0.0, -2.1), hs_c + v(0.0, 0.0, -1.4), cfg.r_feature(0.3), cfg.r_feature(0.38)), 0.05);
    for j in 0..5 {
        // the chain looping down over the fingers
        f.add(
            Ring(
                hs_c + v(0.3, 0.0, -2.5 - 0.45 * j as f64),
                (if j % 2 == 1 { v(1.0, 0.0, 0.0) } else { v(0.0, 1.0, 0.0) }).unit(),
                0.3,
                cfg.r_feature(0.16),
            ),
            0.04,
        );
    }
    // ragged hem tatters and the shawl's fringe
    for j in 0..14 {
        let a = 2.0 * PI * j as f64 / 14.0;
        let q = v(0.3 + 3.9 * a.cos(), 1.2 + 3.3 * a.sin(), zz(1.8));
        f.add(
            Cone(q, q + v(0.3 * a.cos(), 0.3 * a.sin(), -rng.uniform(0.8, 1.4)), cfg.r_feature(0.5), cfg.r_feature(0.35)),
            0.12,
        );
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 4.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?;
    // lair floor: the soul bag, candles, a cracked hand mirror
    let sb = v(3.8, -6.6, zz(2.0));
    // neck, cord and the gathered mouth
    let mut gops = vec![
        add(Ellipsoid(sb, v(2.9, 2.6, 2.1), M3::ID), 0.0),
        add(Cone(sb + v(0.0, 0.0, 1.7), sb + v(0.3, 0.2, 3.2), 0.8, 0.6), 0.4),
        add(Ring(sb + v(0.1, 0.05, 2.25), UP, 0.78, 0.22), 0.05),
        add(Ellipsoid(sb + v(0.35, 0.25, 3.35), v(0.9, 0.8, 0.35), M3::ID), 0.2),
    ];
    let faces = [[-150.0_f64, 0.2], [-110.0, -0.5], [-70.0, 0.5], [-30.0, -0.3], [15.0, 0.6], [60.0, -0.1], [-90.0, 1.4]];
    for [az, el] in faces {
        // faces pressing out through the sack: brow, sockets, nose, screaming mouth
        let a = az.to_radians();
        let nrm = v(a.cos() * 2.9, a.sin() * 2.6, el * 1.4).unit();
        let c = sb + v(a.cos() * 2.6, a.sin() * 2.3, el * 1.3);
        let sd = v(0.0, 0.0, 1.0).cross(nrm).unit();
        let up = nrm.cross(sd).unit();
        let mm = M3([sd, nrm, up]);
        // brow nose
        gops.push(add(Ellipsoid(c, v(0.72, 0.42, 0.92), mm), 0.3));
        gops.push(add(Ellipsoid(c + nrm * 0.3 + up * 0.32, v(0.62, 0.22, 0.16), mm), 0.12));
        gops.push(add(Ellipsoid(c + nrm * 0.42 - up * 0.02, v(0.14, 0.18, 0.24), mm), 0.08));
        for sx in [-1.0, 1.0] {
            gops.push(sub(Sphere(c + nrm * 0.42 + sd * sx * 0.3 + up * 0.14, 0.18), 0.04)); // eye sockets
        }
        gops.push(sub(Ellipsoid(c + nrm * 0.38 - up * 0.45, v(0.2, 0.2, 0.28), mm), 0.04)); // wailing mouth
    }
    let hc = sb + v(1.5, -2.1, -0.4); // a hand pressing out of the sack
    let hn = (hc - sb).unit();
    gops.push(add(
        Ellipsoid(
            hc,
            v(0.75, 0.75, 0.35),
            M3([v(0.0, 0.0, 1.0).cross(hn).unit(), hn.cross(v(0.0, 0.0, 1.0).cross(hn)).unit(), hn]),
        ),
        0.3,
    ));
    for t in 0..4 {
        let fq = hc + v(0.0, 0.0, 0.7) + v(0.0, 0.0, 1.0).cross(hn).unit() * (t as f64 - 1.5) * 0.36 + hn * 0.1;
        gops.push(add(Cone(fq - v(0.0, 0.0, 0.4), fq + v(0.0, 0.0, 0.45), 0.2, 0.17), 0.12));
    }
    for (j, c) in [[-7.6, -3.6], [-6.2, -6.2], [-8.6, 0.2]].into_iter().enumerate() {
        let b0 = v(c[0], c[1], zz(0.0));
        let hgt = 1.4 + 0.5 * j as f64;
        // a run of wax
        gops.push(add(Cone(b0, b0 + v(0.0, 0.0, hgt), 0.55, 0.5), 0.1));
        gops.push(add(Ellipsoid(b0 + v(0.0, 0.0, 0.15), v(0.9, 0.9, 0.3), M3::ID), 0.2));
        gops.push(add(Ellipsoid(b0 + v(0.45, 0.0, hgt - 0.5), v(0.22, 0.22, 0.45), M3::ID), 0.1));
        gops.push(add(Cone(b0 + v(0.0, 0.0, hgt), b0 + v(0.0, 0.0, hgt + 0.45), cfg.r_feature(0.2), cfg.r_feature(0.2)), 0.04));
    }
    // the cracked hand mirror, face up in front of her: frame, glass, radiating cracks, a dropped shard
    let mc = v(-2.4, -8.4, zz(0.3));
    gops.push(add(Ellipsoid(mc, v(1.6, 1.3, 0.3), M3::ID), 0.0));
    gops.push(add(Ring(mc + v(0.0, 0.0, 0.18), UP, 1.35, 0.22), 0.05));
    gops.push(add(Cone(mc + v(1.5, -0.6, 0.0), mc + v(3.6, -1.6, 0.0), 0.34, 0.28), 0.1));
    gops.push(add(Sphere(mc + v(3.7, -1.65, 0.0), 0.38), 0.05));
    let hit = mc + v(0.35, 0.2, 0.32);
    for j in 0..6 {
        let a = (20.0 + 60.0 * j as f64).to_radians();
        gops.push(sub(Cone(hit, hit + v(a.cos(), a.sin() * 0.85, 0.0) * 1.1, 0.075, 0.075), 0.01));
    }
    gops.push(add(Cuboid(mc + v(-2.0, 1.1, -0.15), v(0.45, 0.3, 0.12), 0.05, rot(0.0, 0.0, 35.0)), 0.02));
    // cobwebs: a web strung from the staff to the candles, and a sheet web on the flagstones behind her
    let st_a = butt + ax * 4.2;
    let hub = v(-7.4, -3.0, zz(3.0));
    let anchors = vec![st_a, v(-8.6, 0.2, zz(2.6)), v(-6.2, -6.2, zz(2.2)), v(-9.2, -2.4, zz(0.1)), v(-7.6, -3.6, zz(1.5))];
    let wr = cfg.r_haft(0.3);
    for q in anchors.iter().copied() {
        gops.push(add(Cone(hub, q, wr, wr), 0.05));
    }
    for fr in [0.4, 0.72] {
        let pts = anchors.iter().copied().map(|q| hub + (q - hub) * fr).collect::<Vec<_>>();
        for (q0, q1) in pts.iter().copied().zip([&pts[1..], &pts[..1]].concat().iter().copied()) {
            if (q1 - q0).len() < 4.5 {
                gops.push(add(Cone(q0, q1 + (hub - q1) * 0.0 - v(0.0, 0.0, 0.1), wr, wr), 0.05));
            }
        }
    }
    let wc = v(-3.2, 7.4, zz(0.0));
    for j in 0..7 {
        let a = (-40.0 + 160.0 * j as f64 / 6.0).to_radians();
        gops.push(add(Cone(wc, wc + v(a.cos(), a.sin(), 0.0) * 3.0, cfg.r_haft(0.28), cfg.r_haft(0.28)), 0.03));
    }
    for rr in [1.0, 1.9, 2.7] {
        for j in 0..6 {
            let (a0, a1) = ((-40.0 + 160.0 * j as f64 / 6.0).to_radians(), (-40.0 + 160.0 * (j as f64 + 1.0) / 6.0).to_radians());
            let q0 = wc + v(a0.cos(), a0.sin(), 0.0) * rr;
            let q1 = wc + v(a1.cos(), a1.sin(), 0.0) * rr;
            gops.push(add(
                Cone(q0, (q0 + q1) / 2.0 + (wc - (q0 + q1) / 2.0).unit() * 0.12 * rr, cfg.r_haft(0.24), cfg.r_haft(0.24)),
                0.02,
            ));
            gops.push(add(
                Cone((q0 + q1) / 2.0 + (wc - (q0 + q1) / 2.0).unit() * 0.12 * rr, q1, cfg.r_haft(0.24), cfg.r_haft(0.24)),
                0.02,
            ));
        }
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
