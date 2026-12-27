//! Lich, Medium, 25 mm base: an undead archmage standing tall in the centre of a ritual circle, the
//! left hand raised palm-up conjuring a crackling orb of necrotic power wound with bands of energy, the right
//! hand gripping a tall staff topped with a horned skull and a caged gem.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, rot, v};
use crate::kits::parts::{Panel, membrane, polyline};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, claws, parts, pose};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Ring, Sphere, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1351;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.097);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let rr = |r: f64| cfg.r_feature(r).max(cfg.pick(0.0, 0.56));
    let pose = Pose {
        scale: 0.95,
        pelvis: v(0.0, 0.8, zz(14.6)),
        pelvis_rot: v(0.0, 0.0, 0.0),
        chest_rot: v(3.0, 0.0, 4.0),
        head_rot: v(-6.0, 0.0, -8.0),
        span_mul: 0.9,
        head_scale: 1.0,
        ankle: Sides(v(-2.0, 1.4, zz(1.5)), v(2.0, -0.4, zz(1.5))),
        hand: Sides(v(-6.0, -2.6, zz(14.4)), v(5.2, -4.6, zz(19.6))),
        elbow_pole: Sides(v(-1.0, 0.4, -0.6), v(1.0, 0.3, -0.8)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let pp = |q: V3| jt.pelvis + jt.rp * (q * s);
    let pc = |q: V3| jt.chest + jt.rc * (q * s);
    let ec = |q: V3, r: V3, k: f64| add(Ellipsoid(pc(q), r * s, jt.rc), k);
    // gaunt chest, shoulders the robe bodice, hiding the frame the mantle over the shoulders
    let mut ops = vec![
        ec(v(0.0, 0.1, 0.0), v(2.9, 2.0, 3.0), 0.0),
        ec(v(0.0, 0.3, 1.9), v(3.7, 1.9, 1.5), 1.0),
        ec(v(0.0, 0.05, 0.4), v(3.15, 2.25, 3.2), 0.6),
        ec(v(0.0, 0.35, 2.0), v(4.3, 2.55, 1.75), 0.5),
        add(Ellipsoid(pp(v(0.0, 0.0, 1.4)), v(2.5, 1.9, 2.6) * s, jt.rp), 1.0),
        add(Cone(pc(v(0.0, 0.3, 2.4)), jt.neck + v(0.0, 0.0, 0.8), 0.85 * s, 0.75 * s), 0.4),
    ];
    let det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.85, true));
        ops.push(add(Sphere(jt.sh[sx], 1.35 * s), 0.8)); // mantle over the shoulder
    }
    // long robe: a flared skirt in pipe folds pooling on the floor
    for j in 0..16 {
        let a = 2.0 * PI * j as f64 / 16.0;
        let top = pp(v(2.4 * a.cos(), 1.8 * a.sin(), 1.0));
        let bot = v(4.3 * a.cos(), 0.6 + 4.1 * a.sin(), zz(1.0));
        ops.push(add(Cone(top, bot, 0.7 * s, 1.05), 0.3));
    }
    ops.push(add(Cone(pp(v(0.0, 0.0, 1.4)), v(0.0, 0.6, zz(1.2)), 2.4 * s, 3.9), 0.5));
    ops.push(add(Ellipsoid(v(0.0, 0.8, zz(0.6)), v(4.9, 4.7, 0.9), M3::ID), 0.6)); // pooled hem
    // staff in the right hand
    let h_r = jt.hand[-1.0];
    let butt = v(-6.8, -3.2, zz(0.3));
    let ax = (h_r - butt).unit();
    let stop = h_r + ax * 9.0;
    let staff = bones::bezier_tube(
        butt,
        (butt + stop) / 2.0 + v(0.2, 0.2, 0.0),
        stop,
        cfg.r_haft(0.45).max(cfg.pick(0.0, 0.58)),
        cfg.r_haft(0.4).max(cfg.pick(0.0, 0.58)),
        10,
        0.05,
    );
    let mut hops = Vec::new();
    // right hand wrapped round the staff (fingers curled hard), left hand palm-up under the orb
    claws::hand(
        cfg,
        &mut hops,
        jt.wrist[-1.0],
        (h_r - jt.wrist[-1.0] + v(0.0, -0.5, 0.0)).unit(),
        v(1.0, 0.0, 0.2),
        1.1,
        6.0,
        70.0,
        0.6,
        18.0,
    );
    let wl = jt.wrist[1.0];
    claws::hand(
        cfg,
        &mut hops,
        wl,
        (jt.hand[1.0] - jt.elbow[1.0] + v(0.0, 0.0, 0.3)).unit(),
        v(0.0, 0.0, 1.0),
        1.1,
        22.0,
        34.0,
        0.7,
        18.0,
    );
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(31.0)), h);
    ops.extend(staff);
    f.apply_ops(&ops);
    f.apply_each(&det);
    f.apply_each(&hops);
    // bell sleeves hanging open over the bony forearms
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let cuff = wr - (wr - el) * 0.12;
        f.add(Cone(el, cuff + v(0.0, 0.0, -0.6), 1.1 * s, 1.55), 0.4);
        // the sleeve drooping below the arm
        f.add(Ellipsoid(el + (cuff - el) * 0.65 + v(0.0, 0.0, -1.1), v(1.25, 1.25, 1.35), M3::ID), 0.6);
        let fa = (wr - el).unit();
        for o in [0.0_f64, 2.1, 4.2] {
            // folds down the sleeve
            let rd = fa.cross(v(o.cos(), o.sin(), 0.4)).unit();
            f.add(Cone(el + rd * 1.0 * s, cuff + rd * 1.4 + v(0.0, 0.0, -0.5), cfg.r_feature(0.32), cfg.r_feature(0.36)), 0.25);
        }
        f.sub(
            Cone(
                cuff - (wr - el) * 0.3 + v(0.0, 0.0, -0.5),
                cuff + (wr - el) * 0.2 + v(0.0, 0.0, -0.6),
                0.45,
                cfg.pick(0.8, 0.6),
            ),
            0.15,
        );
        let e1 = fa.cross(v(0.0, 0.0, 1.0)).unit();
        let e2 = fa.cross(e1);
        for j in 0..8 {
            // a ragged edge: bites out of the cuff rim
            let a = 2.0 * PI * j as f64 / 8.0 + 0.3;
            let rim = cuff + v(0.0, 0.0, -0.6) + (e1 * a.cos() + e2 * a.sin()) * 1.5 + fa * 0.3;
            if !cfg.fdm {
                f.sub(Sphere(rim + fa * 0.15, 0.28 + 0.08 * (j % 2) as f64), 0.05);
            }
        }
        f.add(Cone(el + (wr - el) * 0.2, wr, cfg.r_feature(0.45), cfg.r_feature(0.4)), 0.2); // radius/ulna inside the cuff
    }
    // skull head with ember eyes, slack jaw and a spiked circlet
    let hc = jt.head;
    let (pitch, yaw) = (-3.0, -4.0);
    let ssc = jt.hs * 1.1; // the skull larger under the crown
    let sk = parts::small_skull(cfg, hc, yaw, pitch, 0.0, ssc, true, None);
    f.apply_each(&sk);
    let rs = rot(pitch, 0.0, yaw);
    let ps = |q: V3| hc + rs * (q * ssc);
    for sx in [-1.0, 1.0] {
        f.add(Sphere(ps(v(sx * 0.72, -1.82, -0.3)), cfg.r_feature(0.38)), 0.04); // ember points, rooted on the orbit back
        // a wisp of flame rising from each
        f.add(Cone(ps(v(sx * 0.72, -1.9, -0.15)), ps(v(sx * 0.85, -1.7, 0.55)), cfg.r_feature(0.35), cfg.r_feature(0.34)), 0.04);
    }
    let cz = ps(v(0.0, 0.2, 1.05));
    let up = rs * v(0.0, 0.0, 1.0);
    f.add(Ring(cz, up.unit(), 1.85 * ssc, rr(0.46)), 0.15);
    for j in 0..7 {
        let a = (-90.0 + (j as f64 - 3.0) * 26.0).to_radians();
        let b = cz + rs * v(1.85 * a.cos(), 1.85 * a.sin(), 0.0) * ssc;
        f.add(Cone(b, b + up * (1.6 - 0.25 * (j as f64 - 3.0).abs()), rr(0.5), rr(0.28)), 0.08);
    }
    // the high flared collar standing up behind the skull
    let mut ribs = Vec::new();
    for j in 0..9 {
        let a = (30.0 + 120.0 * j as f64 / 8.0).to_radians();
        let b0 = pc(v(3.0 * a.cos(), 1.0 + 1.6 * a.sin(), 2.5));
        let b1 = b0 + v(1.6 * a.cos(), 1.2 * a.sin(), 4.0);
        f.add(Cone(b0, b1, rr(0.42), rr(0.34)), 0.2);
        ribs.push((b0, b1));
    }
    for ((a0, a1), (c0, c1)) in ribs.windows(2).map(|w| (w[0], w[1])) {
        // the stiff web between the ribs
        f.apply_ops(&membrane(
            polyline(&[a0, (a0 + a1) / 2.0, a1]),
            polyline(&[c0, (c0 + c1) / 2.0, c1]),
            Panel { t: cfg.pick(0.74, 1.05), nu: 5, nv: 2, sag: 0.15, hint: v(0.0, 1.0, 0.0), ..Panel::default() },
        ));
    }
    for ((_, a1), (_, c1)) in ribs.windows(2).map(|w| (w[0], w[1])) {
        // a rolled hem along the top
        f.add(Cone(a1, c1, rr(0.36), rr(0.36)), 0.08);
    }
    for (j, (_, b1)) in ribs.iter().copied().enumerate() {
        // gems tipping the ribs, and a jewel at the centre
        f.add(Sphere(b1, cfg.r_feature(if j == 4 { 0.46 } else { 0.36 })), 0.04);
    }
    // sash with tails, phylactery on its chain, ribs through a rent in the robe
    f.add(Ring(pp(v(0.0, 0.0, 2.6)), (jt.rp * v(0.0, 0.0, 1.0)).unit(), 2.45 * s, cfg.r_feature(0.42)), 0.15);
    for dx in [-0.6, 0.5] {
        let q = pp(v(dx, -2.1, 2.5));
        f.add(Cone(q, q + v(dx * 0.3, -0.3, -4.8), cfg.r_feature(0.45), cfg.r_feature(0.38)), 0.15);
    }
    for j in 0..10 {
        // the chain over the shoulders
        let t = j as f64 / 9.0;
        let a = (-160.0 + 140.0 * t).to_radians();
        let q = pc(v(2.2 * a.cos(), -2.0 * a.sin().abs() - 0.1, 2.2 - 1.6 * (PI * t).sin()));
        f.add(Sphere(q, rr(0.24)), 0.08);
    }
    for sx in [-1.0, 1.0] {
        // the V neckline's edge
        f.add(Cone(pc(v(sx * 1.25, -1.95, 2.55)), pc(v(0.0, -2.4, 0.95)), cfg.r_feature(0.34), cfg.r_feature(0.34)), 0.08);
    }
    for x in [-1.7, -0.8, 0.9, 1.8] {
        // drape folds down the bodice
        f.add(Cone(pc(v(x, -2.05, 1.0)), pp(v(x * 0.85, -2.05, 2.7)), cfg.r_feature(0.3), cfg.r_feature(0.34)), 0.3);
    }
    let mut prev = None;
    for j in 0..25 {
        // the mantle's hem round the shoulders
        let a = 2.0 * PI * j as f64 / 24.0;
        let q = pc(v(4.3 * 0.83 * a.cos(), 0.35 + 2.55 * 0.83 * a.sin(), 2.0 - 1.75 * 0.56));
        if let Some(prev) = prev {
            f.add(Cone(prev, q, rr(0.36), rr(0.36)), 0.1);
        }
        prev = Some(q);
    }
    let ph = pc(v(0.0, -2.35, 0.3));
    f.add(Cuboid(ph, v(0.75, 0.35, 0.95), 0.15, jt.rc), 0.08);
    f.add(Sphere(ph + jt.rc * v(0.0, -0.35, 0.0), cfg.r_feature(0.4)), 0.04); // the gem
    f.sub(Ellipsoid(pc(v(0.9, -2.1, -1.4)), v(0.8, 0.5, 1.1) * s, jt.rc), 0.15); // rent in the robe
    for j in 0..3 {
        let a = pc(v(0.4, -1.75, -0.9 - 0.55 * j as f64));
        f.add(Cone(a, a + jt.rc * v(1.0, 0.25, 0.1), cfg.r_feature(0.22), cfg.r_feature(0.22)), 0.05);
    }
    // robe: a band of embroidered runes round the skirt, and a tattered hem
    for j in 0..26 {
        let a = 2.0 * PI * j as f64 / 26.0;
        let dv = v(a.cos(), a.sin(), 0.0);
        if let Some(tp) = f.surface_point(v(0.0, 0.6, zz(4.2)), dv, 7.0) {
            let rot_ = rot(0.0, 0.0, a.to_degrees() + 90.0);
            // rune
            f.add(
                Cuboid(
                    tp - dv * 0.08,
                    cfg.choose(v(0.34, 0.36, 0.42), v(0.5, 0.52, 0.55)),
                    0.08,
                    rot_ * rot(0.0, if j % 2 == 1 { 25.0 } else { -25.0 }, 0.0),
                ),
                0.04,
            );
            // band edge above
            f.add(
                Cuboid(tp - dv * 0.08 + v(0.0, 0.0, 0.8), cfg.choose(v(0.42, 0.36, 0.32), v(0.5, 0.52, 0.52)), 0.06, rot_),
                0.04,
            );
            // and below
            f.add(
                Cuboid(tp - dv * 0.08 - v(0.0, 0.0, 0.8), cfg.choose(v(0.42, 0.36, 0.32), v(0.5, 0.52, 0.52)), 0.06, rot_),
                0.04,
            );
        }
    }
    for j in 0..18 {
        // bites and rents along the pooled hem
        let a = 2.0 * PI * j as f64 / 18.0 + rng.uniform(-0.1, 0.1);
        let dv = v(a.cos(), a.sin(), 0.0);
        if let Some(tp) = f.surface_point(v(0.0, 0.8, zz(0.9)), dv, 8.0) {
            if !cfg.fdm {
                f.sub(Ellipsoid(tp + dv * 0.25 + v(0.0, 0.0, 0.15), v(0.45, 0.45, 0.6), rot(0.0, 0.0, a.to_degrees())), 0.08);
            }
        }
    }
    // staff head: a horned skull and a caged gem
    let sk2 = parts::small_skull(cfg, stop + ax * 1.2, -15.0, -8.0, 0.0, 0.5, false, None);
    f.apply_each(&sk2);
    for sx in [-1.0, 1.0] {
        let b = stop + ax * 1.6 + v(sx * 0.9, 0.2, 0.0);
        f.apply_ops(&bones::bezier_tube(
            b,
            b + v(sx * 1.3, 0.3, 0.6),
            b + v(sx * 1.0, 0.4, 2.2),
            cfg.r_feature(0.38),
            cfg.r_feature(0.22),
            6,
            0.06,
        ));
    }
    let gem = stop + ax * 3.6;
    f.add(Sphere(gem, 0.7), 0.05);
    for j in 0..4 {
        let a = PI / 2.0 * j as f64;
        let d = v(a.cos(), a.sin(), 0.0);
        f.apply_ops(&bones::bezier_tube(
            stop + ax * 2.2 + d * 0.4,
            gem + d * 1.0,
            gem + ax * 1.0,
            cfg.r_feature(0.24),
            cfg.r_feature(0.24),
            6,
            0.03,
        ));
    }
    // the conjured orb wound with bands of energy, cupped over the left palm
    // Detail pass: the orb is pushed out in front of the bodice and enlarged so it reads from the front
    // and 3/4 views; the bands and the lightning are scaled to match.
    let oc = jt.hand[1.0] + v(0.6, -1.4, 2.4);
    f.add(Sphere(oc, 1.6), 0.3);
    for _ in 0..3 {
        let n = rng.normal3(0.0, 1.0).unit();
        f.add(Ring(oc, n.unit(), 2.0, rr(0.34)), 0.15);
    }
    for _ in 0..7 {
        // jagged, forked lightning crackling off the orb
        let d = (rng.normal3(0.0, 1.0) + v(0.0, 0.0, 0.6)).unit();
        let mut ppp = oc + d * 1.4;
        for kk in 0..4 {
            let qq = ppp + d * 0.7 + d.cross(rng.normal3(0.0, 1.0)).unit() * 0.45;
            f.add(Cone(ppp, qq, rr(0.38), rr(0.36)), 0.03);
            if kk == 1 {
                // a fork
                let fq = qq + (d + rng.normal3(0.0, 1.0).unit() * 0.9).unit() * 0.9;
                f.add(Cone(qq, fq, rr(0.36), rr(0.34)), 0.03);
            }
            ppp = qq;
        }
    }
    f.add(Cone(oc, jt.hand[1.0], rr(0.4), rr(0.4)), 0.2); // the stalk of power from the palm
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(hc, v(0.0, 0.0, 1.0), 5.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?;
    // ritual circle, candles, a tome, bones
    let mut gops = Vec::new();
    for j in 0..3 {
        let a = (40.0 + 120.0 * j as f64).to_radians();
        let c = v(9.0 * a.cos(), 9.0 * a.sin(), zz(0.0));
        let hgt = 1.6 + 0.5 * j as f64;
        // wax pool drip wick
        gops.push(add(Cone(c, c + v(0.0, 0.0, hgt), 0.7, 0.6), 0.1));
        gops.push(add(Ellipsoid(c + v(0.0, 0.0, 0.2), v(1.1, 1.1, 0.35), M3::ID), 0.2));
        gops.push(add(Cone(c + v(0.55, 0.0, hgt - 0.2), c + v(0.62, 0.0, hgt - 1.1), 0.24, 0.22), 0.1));
        gops.push(add(Cone(c + v(0.0, 0.0, hgt), c + v(0.0, 0.0, hgt + 0.5), rr(0.2), rr(0.2)), 0.05));
    }
    let bc = v(-7.6, -6.0, zz(0.5));
    let rb = rot(0.0, 0.0, 30.0);
    for sx in [-1.0, 1.0] {
        // open tome: two splayed boards with page blocks
        gops.push(add(
            Cuboid(bc + rb * v(sx * 1.15, 0.0, 0.1 + 0.25), v(1.1, 1.5, cfg.pick(0.3, 0.52)), 0.1, rb * rot(0.0, sx * 8.0, 0.0)),
            0.1,
        ));
    }
    gops.extend(bones::bone(cfg, v(7.0, -6.2, zz(0.45)), v(3.5, -9.0, zz(0.45)), 0.38, 0.65));
    gops.extend(parts::small_skull(cfg, v(-8.4, 4.8, zz(1.3)), 60.0, -10.0, 0.0, 0.62, false, None));
    for rr in [9.6, 10.6] {
        // the ritual circle: a raised double ring inlaid in the floor, with rune bars
        gops.push(add(Ring(v(0.0, 0.5, zz(-0.1)), UP, rr, 0.36), 0.0));
    }
    for j in 0..16 {
        let a = 2.0 * PI * j as f64 / 16.0;
        let c = v(10.1 * a.cos(), 0.5 + 10.1 * a.sin(), zz(-0.05));
        gops.push(add(
            Cuboid(c, v(0.3, 0.55, 0.3), 0.1, rot(0.0, 0.0, a.to_degrees() + (if j % 2 == 1 { 30.0 } else { -20.0 }))),
            0.05,
        ));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
