//! Ghast, Medium, 25 mm base: a bloated, rotting ghoul-lord loping on all fours over the floor of a
//! charnel pit beside a half-eaten corpse, its swollen belly sagging nearly to the ground, a long, flat tongue
//! lolling from a lipless snarl of fangs, both long-clawed hands splayed on the bones as it lunges, the reek
//! of the grave pooled round its feet.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::parts::polyline;
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, claws, parts, pose};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Sphere, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1036;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.08);
    let at_z = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 0.95,
        pelvis: v(0.0, 3.6, at_z(8.6)),
        pelvis_rot: v(52.0, 0.0, 6.0),
        chest_rot: v(30.0, 0.0, -4.0),
        head_rot: v(-62.0, 0.0, 12.0),
        span_mul: 0.92,
        head_scale: 1.0,
        ankle: Sides(v(-2.6, 5.0, at_z(1.6)), v(2.8, 3.0, at_z(1.6))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.6, -1.0, 0.0), v(0.6, -1.0, 0.0)),
        hand: Sides(v(-3.6, -6.6, at_z(1.6)), v(3.2, -5.6, at_z(2.6))),
        elbow_pole: Sides(v(-1.0, 0.6, 0.2), v(1.0, 0.6, 0.2)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (rc, rp) = (jt.rc, jt.rp);
    let mut ops = pose::torso(&jt, 0.4, 0.9);
    let belly_c = jt.pelvis + rp * v(0.0, -1.8, 2.4) * s + v(0.0, 0.0, -0.9);
    ops.push(add(Ellipsoid(belly_c, v(3.1, 2.9, 2.6) * s, rp), 0.8)); // a grossly swollen belly
    ops.push(add(Ellipsoid(belly_c + v(0.0, 0.0, -0.8), v(2.5, 2.4, 1.5) * s, rp), 0.9)); // sagging low, nearly dragging
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.8, true));
        ops.extend(pose::leg(&jt, sx, 0.82));
    }
    let (hb, hd) = pose::head(cfg, &jt, true, false, 1.0, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    let mut hops = Vec::new();
    for sx in [-1.0, 1.0] {
        claws::hand(
            cfg,
            &mut hops,
            jt.wrist[sx],
            (jt.hand[sx] - jt.elbow[sx] + v(0.0, -0.6, 0.0)).unit(),
            v(0.0, 0.0, -1.0),
            1.1,
            34.0,
            30.0,
            1.65,
            18.0,
        );
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        claws::hand(cfg, &mut hops, an, (tf + v(0.0, 0.0, -0.6)).unit(), v(0.0, 0.0, -1.0), 0.95, 26.0, 24.0, 1.4, 18.0);
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, at_z(24.0)), h);
    f.apply_ops(&ops);
    // blotchy, sloughing hide with open sores
    let (n1, n2) = (Noise3::new(1.4, seed), Noise3::new(0.4, seed + 1));
    f.ripple(0.45, |p| 0.07 * n1.at(p) + 0.03 * n2.at(p));
    f.apply_each(&det);
    f.apply_each(&hops);
    for _ in 0..9 {
        // large open sores, the flesh eaten back to raw, striated muscle
        let d = (rng.normal3(0.0, 1.0) + v(0.0, 0.0, 0.4)).unit();
        let Some(tp) = f.surface_point(jt.chest, d, 6.0) else { continue };
        let rr = rng.uniform(0.6, 0.9);
        f.sub(Sphere(tp, rr), 0.15);
        let mx = d.cross(rng.normal3(0.0, 1.0)).unit();
        let my = d.cross(mx);
        for j in 0..7 {
            // a puffy, ragged rim of swollen flesh
            let a = 2.0 * PI * j as f64 / 7.0 + rng.uniform(-0.3, 0.3);
            f.add(Sphere(tp + (mx * a.cos() + my * a.sin()) * rr * 0.95, rng.uniform(0.32, 0.42) * cfg.pick(1.0, 1.3)), 0.12);
        }
        // raw muscle bulging in the hole
        f.add(Ellipsoid(tp - d * rr * 0.6, v(rr * 0.7, rr * 0.45, 0.3), M3([mx, my, d])), 0.2);
        for j in [-1.0, 1.0] {
            // its fibres
            let q = tp - d * rr * 0.35 + my * j * rr * 0.22;
            f.add(Cone(q - mx * rr * 0.55, q + mx * rr * 0.55, cfg.pick(0.16, 0.28), cfg.pick(0.16, 0.28)), 0.12);
        }
    }
    if !cfg.fdm {
        // stretch marks across the distended belly
        for j in 0..6 {
            let a = -0.8 + 0.32 * j as f64;
            let dv = (rp * v(a.sin(), -a.cos() * 0.6, -0.8)).unit();
            if let Some(tp) = f.surface_point(belly_c, dv, 6.0) {
                let tg = dv.cross(rp * v(1.0, 0.0, 0.0)).unit();
                f.sub(Cone(tp - tg * 0.7, tp + tg * 0.7, 0.09, 0.09), 0.05);
            }
        }
    }
    // knobbly hunched spine
    for j in 0..9 {
        let t = j as f64 / 8.0;
        let o = jt.chest + (jt.pelvis - jt.chest) * t;
        let d = (rc * v(0.0, 1.0, 0.6)).unit();
        if let Some(tp) = f.surface_point(o, d, 6.0) {
            f.add(Sphere(tp, 0.45), 0.15);
        }
    }
    let (hs, rh) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rh);
    // face: sunken eyes, wide jaw of jagged fangs, long lolling tongue
    // a ghoulish, elongated face: the muzzle and jaw drawn forward, deep sunken sockets, sunken cheeks,
    // a nose rotted to slits, and a lipless snarl baring long jagged fangs round a gaping mouth
    f.add(ee(v(0.0, -2.5, -1.2), v(0.95, 0.95, 0.85)), 0.35); // muzzle drawn forward
    f.add(ee(v(0.0, -2.0, -2.5), v(1.1, 1.15, 0.6)), 0.3); // long jaw, hanging open
    for sx in [-1.0, 1.0] {
        f.sub(Ellipsoid(pp(v(sx * 0.62, -2.2, 0.05)), v(0.5, 0.55, 0.48) * hs, rh), 0.1); // deep sockets
        f.add(Sphere(pp(v(sx * 0.6, -1.95, 0.05)), 0.2 * hs), 0.03); // a pinpoint eye deep inside
        f.sub(ee(v(sx * 1.05, -1.6, -0.95), v(0.4, 0.6, 0.5)), 0.25); // sunken cheeks
        // long pointed ears
        f.add(Cone(pp(v(sx * 1.9, 0.2, 0.2)), pp(v(sx * 3.0, 1.1, 1.2)), cfg.r_feature(0.38), cfg.r_feature(0.28)), 0.12);
        f.sub(ee(v(sx * 0.18, -2.95, -0.55), v(0.1, 0.22, 0.14)), 0.04); // nasal slits
    }
    f.sub(ee(v(0.0, -2.8, -1.75), v(0.8, 0.75, 0.55)), 0.1); // gaping, lipless mouth
    for j in 0..8 {
        // long jagged upper and lower fangs
        let x = -0.9 + 0.257 * j as f64;
        let ln = 0.55 + (if [1, 6].contains(&j) { 0.25 } else { 0.0 });
        f.add(
            Cone(
                pp(v(x, -2.95 + 0.1 * x.abs(), -1.15)),
                pp(v(x + rng.uniform(-0.1, 0.1), -3.0 + 0.1 * x.abs(), -1.15 - ln)),
                cfg.r_feature(0.36),
                cfg.r_feature(0.27),
            ),
            0.03,
        );
        f.add(
            Cone(
                pp(v(x * 0.92, -2.8 + 0.1 * x.abs(), -2.35)),
                pp(v(x * 0.92, -2.85 + 0.1 * x.abs(), -2.35 + ln * 0.8)),
                cfg.r_feature(0.34),
                cfg.r_feature(0.27),
            ),
            0.03,
        );
    }
    // the tongue: long, flat and prehensile, lolling out of the mouth and curling on the bones below
    let t0 = pp(v(0.0, -2.3, -1.9));
    let tpts = vec![
        t0,
        pp(v(0.1, -3.6, -2.4)),
        pp(v(0.4, -3.9, -4.2)),
        pp(v(0.9, -3.4, -5.6)),
        pp(v(1.5, -2.8, -5.4)),
        pp(v(1.6, -2.6, -4.7)),
    ];
    let (tw, tt) = (cfg.pick(0.62, 0.7), cfg.pick(0.34, 0.6));
    let tl = polyline(&tpts);
    let mut prev = None;
    for (i, u) in linspace(0.0, 1.0, 20).enumerate() {
        let q = tl(u);
        if let Some(prev) = prev {
            let zz = (q - prev).unit();
            let xx = (zz.cross(rh * v(0.0, 0.0, 1.0)) + v(1e-06, 0.0, 0.0)).unit();
            let w = tw * (1.0 - 0.45 * u);
            f.add(
                Ellipsoid((q + prev) / 2.0, v(w, tt, (q - prev).len() * 0.5 + 0.35), M3([xx, zz.cross(xx), zz])),
                if i == 1 { 0.15 } else { 0.1 },
            );
        }
        prev = Some(q);
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 4.0);
    let head_top = tp.map_or(jt.crown[2] - hh, |tp| tp[2] - hh);
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // charnel pit floor: skulls, long bones, ribs
    let mut gops = Vec::new();
    // the edge of the charnel pit: a broken rim of heaped stones along the back
    let mut erng = Rng::new(seed + 4);
    for j in 0..9 {
        let a = (55.0 + 70.0 * j as f64 / 8.0).to_radians();
        let q = v(9.3 * a.cos(), 9.3 * a.sin(), at_z(0.3));
        gops.push(add(
            Ellipsoid(q, V3(std::array::from_fn(|_| erng.uniform(0.9, 1.4))).zip(v(1.0, 1.0, 1.3), |a, b| a * b), {
                let r = V3(std::array::from_fn(|_| erng.uniform(-25.0, 25.0)));
                rot(r[0], r[1], r[2])
            }),
            0.4,
        ));
    }
    // a half-eaten corpse: ribs gnawed open, the spine, a pelvis, a severed arm and a skull with flesh still on it
    let cc = v(7.2, 0.8, at_z(0.5));
    let rcr = rot(90.0, 0.0, 80.0);
    for j in 0..4 {
        gops.extend(bones::rib(
            cfg,
            cc + rot(0.0, 0.0, 80.0) * v(0.0, -1.0 + 0.7 * j as f64, -0.4),
            rcr,
            1.9 - 0.15 * j as f64,
            0.2,
            2.6,
            cfg.pick(0.36, 0.52),
        ));
    }
    gops.extend(bones::bone(cfg, cc + v(0.2, -2.4, 0.0), cc + v(-0.3, 3.4, 0.0), 0.45, 0.6)); // spine
    gops.push(add(Ellipsoid(cc + v(0.3, 4.2, 0.0), v(1.6, 0.9, 0.6), M3::ID), 0.2)); // pelvis
    gops.push(add(Ellipsoid(cc + v(0.6, 0.5, -0.1), v(1.8, 2.4, 0.55), M3::ID), 0.4)); // what flesh is left
    gops.extend(bones::bone(cfg, cc + v(-1.6, -1.5, 0.0), cc + v(-4.8, -2.8, 0.0), 0.4, 0.6)); // severed arm
    gops.extend(parts::small_skull(cfg, cc + v(0.0, -3.8, 0.5), 100.0, -15.0, 0.0, 0.85, false, None));
    // gore: a spreading pool with clots and gobbets round the kill
    for _ in 0..8 {
        let a = erng.uniform(0.0, 2.0 * PI);
        let q = cc + v(erng.uniform(0.5, 3.0) * a.cos(), erng.uniform(0.5, 3.5) * a.sin(), -0.5);
        gops.push(add(Ellipsoid(q, v(erng.uniform(0.9, 1.6), erng.uniform(0.7, 1.3), 0.28), M3::ID), 0.4));
    }
    for _ in 0..6 {
        let q = cc + v(erng.uniform(-3.0, 3.0), erng.uniform(-4.0, 4.0), -0.1);
        gops.push(add(Sphere(q, erng.uniform(0.35, 0.5)), 0.1));
    }
    // the reek of the grave: low, clinging mist pooled round its hands and feet
    for ccc in [jt.hand[-1.0], jt.hand[1.0], jt.ankle[-1.0], jt.ankle[1.0]] {
        for _ in 0..4 {
            let a = erng.uniform(0.0, 2.0 * PI);
            let q = v(ccc[0] + 0.9 * a.cos(), ccc[1] + 0.9 * a.sin(), at_z(0.2));
            gops.push(add(Ellipsoid(q, v(erng.uniform(1.0, 1.6), erng.uniform(0.8, 1.3), 0.45), M3::ID), 0.6));
        }
    }
    for (c, yaw) in [([5.0, -8.5], 40.0), ([-7.5, 4.0], -120.0)] {
        gops.extend(parts::small_skull(cfg, v(c[0], c[1], at_z(0.95)), yaw, -12.0, 0.0, 0.85, false, None));
    }
    for [a, b] in [[[-8.0, -4.0], [-4.0, -8.0]], [[5.0, 6.0], [9.0, 2.0]], [[-2.0, 8.0], [2.5, 9.0]]] {
        gops.extend(bones::bone(cfg, v(a[0], a[1], at_z(0.35)), v(b[0], b[1], at_z(0.35)), 0.42, 0.7));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
