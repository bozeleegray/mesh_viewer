//! Phase Spider, Large, 50 mm base: a giant, long-legged spider stepping out of the Ethereal Plane through
//! a shimmering rift in the air above a cavern floor, its front half solid and lunging with dripping fangs
//! bared, its abdomen and hind legs passing into the rift and gone, its shell cracking and breaking up into
//! shards and wisps where it crosses.
//!
//! Body: a cephalothorax and a long, tapering abdomen, hairy and patterned with the Giant Spider's heart mark
//! and chevrons (`giant_spider._abdomen_relief`, `_abdomen_hair`). Eight legs are posed by forward kinematics
//! (`giant_spider._limb_points`) and built as the Giant Spider's podomeres (`_limb_ops`, pinched at the hinges,
//! with a pile of hair) with rows of spines (`_spines`), the front legs raised to strike. Head: glassy rimmed
//! eye lenses, hairy chelicerae, long curved fangs dripping venom, two pedipalps. Rift: a filled, shimmering
//! membrane of energy (a `Func` disc) with rippling rings, a ragged, flickering rim and crackling arcs. The
//! body past its plane is gone. Cracks break up the abdomen as it nears the rift, and shards and wisps of the
//! body stream into it.
//!
//! Base (rocky): a cavern floor with rocks and stalagmites, web sheets (`membrane_ops`) slung between the rocks
//! and strung with radial and spiral threads, and a cocooned victim.
//!
//! Engraved HP 32 (SRD 5.1 Phase Spider).
//!
//! Conventions: millimetres, Z up, the spider faces -Y, x > 0 is its left side.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::bones::bezier_tube;
use crate::kits::common::largest;
use crate::kits::parts::{membrane, polyline, Panel};
use crate::kits::spider::{abdomen_hair, abdomen_relief, jointed_leg, leg_points, level, spines};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;
use std::sync::Arc;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 1032;
    let dd = DIAM;
    let (_, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.13);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(SEED);
    let rf = |r| cfg.r_feature(r);
    let rh = |r| cfg.r_haft(r);
    let ceph = v(0.0, -2.0, zz(10.0));
    let abd = v(0.0, 8.5, zz(12.0));
    let rift_c = v(0.0, 7.0, zz(13.0));
    let amp = cfg.pick(0.07, 0.06);
    let hair = Arc::new(Noise3::new(0.7, SEED + 3));
    let rel = abdomen_relief(abd + v(0.0, -1.0, 0.0));
    let ahair = abdomen_hair(abd, Noise3::new(0.9, SEED + 7), amp * 1.2);
    // head region; hairy, patterned
    let mut ops = vec![
        add(Ellipsoid(ceph, v(4.0, 4.8, 2.6), M3::ID), 0.0),
        add(Ellipsoid(ceph + v(0.0, -2.4, 0.8), v(2.6, 2.6, 2.0), M3::ID), 1.0),
        add(Cone(ceph + v(0.0, 3.6, 0.3), abd - v(0.0, 4.6, 0.4), 1.4, 1.6), 0.6),
        add(Displace(Ellipsoid(abd, v(4.6, 7.2, 4.2), rot(-10.0, 0.0, 0.0)), move |p: V3| rel(p) * 0.8 + ahair(p), 0.45), 0.8),
    ];
    // legs
    let hips = [(-3.0, -58.0, -6.0, 0.95), (-1.0, -25.0, -3.0, 0.9), (1.0, 18.0, 3.0, 0.88), (3.0, 52.0, 4.0, 1.0)];
    let lens0 = [1.2, 0.8, 8.0, 2.6, 6.6, 7.0, 2.8];
    let elevs = [-10.0, 24.0, 54.0, 6.0, -30.0];
    let ground = hh + 0.45;
    for s in [-1.0, 1.0] {
        for (i, (hy, yaw, ystep, sc)) in hips.into_iter().enumerate() {
            let hip = ceph + v(s * 3.2, hy, -0.9);
            let pts = if i == 0 {
                // front legs raised to strike
                let mut pts = vec![hip];
                let segs = [(1.2, -10.0f64), (0.8, 40.0), (7.0, 70.0), (2.4, 30.0), (6.0, -10.0), (4.0, -40.0)];
                for (j, (l, e)) in segs.into_iter().enumerate() {
                    let (sin, cos) = e.to_radians().sin_cos();
                    pts.push(pts[j] + (level(s, -70.0 - 8.0 * j as f64) * cos + UP * sin) * l);
                }
                pts
            } else {
                let mut k = sc;
                loop {
                    let mut lens = lens0.map(|l| l * k);
                    lens[..2].copy_from_slice(&lens0[..2]);
                    let pts = leg_points(hip, s, yaw, ystep, &lens, &elevs, ground);
                    if pts.iter().all(|p| p[0].hypot(p[1]) <= r_top - 1.6) {
                        break pts;
                    }
                    k *= 0.97;
                }
            };
            // podomeres as in the Giant Spider: seamless tubes pinched at the hinges, swelling at the bellies,
            // with a pile of hair and rows of spines
            let mut rj = [1.25, 1.1, 0.98, 1.0, 0.92, 0.74, 0.56, rh(0.45)];
            rj[pts.len() - 1] = rh(0.45);
            let mids = [(1.32, 0.5), (1.06, 0.5), (1.26, 0.38), (1.08, 0.5), (0.98, 0.35), (0.7, 0.3), (0.56, 0.25)];
            jointed_leg(&mut ops, &pts, &rj, &mids, &hair, amp, 0.8, 0.3);
            ops.push(add(Ellipsoid(hip, v(1.2, 1.2, 1.0), M3::ID), 0.45));
            let mut row = |j: usize, rows: &[f64], n: usize, length: f64, span: (f64, f64), rake: f64| {
                let r = |t: f64| rj[j] + (rj[j + 1] - rj[j]) * t + (mids[j].0 - rj[j]) * (PI * t).sin() * 0.6;
                spines(cfg, &mut ops, pts[j], pts[j + 1], r, &mut rng, rows, n, length, span, rake);
            };
            if cfg.fdm {
                row(4, &[-1.8, 1.8], 2, 1.1, (0.25, 0.85), 0.3);
            } else {
                row(2, &[0.0], 1, 0.8, (0.45, 0.6), 0.25);
                row(4, &[-2.2, 2.2], 3, 0.9, (0.25, 0.85), 0.3);
                row(5, &[-2.2, 2.2], 2, 0.75, (0.15, 0.6), 0.3);
            }
        }
    }
    // head: eye cluster, chelicerae, fangs, pedipalps
    let fr = ceph + v(0.0, -4.4, 0.2);
    for sx in [-1.0, 1.0] {
        let cc = fr + v(sx * 1.0, -0.6, -1.4);
        // hairy chelicerae
        ops.push(add(
            Displace(
                Ellipsoid(cc, v(1.2, 1.3, 1.8), rot(-20.0, 0.0, 0.0)),
                {
                    let hair = hair.clone();
                    move |p: V3| 0.07 * hair.at(v(p[0] * 2.0, p[1] * 2.0, p[2]))
                },
                0.08,
            ),
            0.3,
        ));
        let f0 = cc + v(sx * 0.2, -0.6, -1.4);
        ops.push(add(Sphere(f0, 0.72), 0.2)); // fang base
        let mut fang = bezier_tube(f0, f0 + v(0.0, -1.4, -1.3), f0 + v(-sx * 1.0, -0.6, -2.5), 0.72, rh(0.32), 10, 0.05);
        // long curved fangs
        fang[1..].iter_mut().for_each(|o| o.k = 0.03);
        ops.extend(fang);
        let tip = f0 + v(-sx * 1.0, -0.6, -2.5);
        // a drop of venom
        ops.extend([
            add(Cone(tip, tip + v(0.0, 0.0, -0.9), rh(0.36), rh(0.34)), 0.05),
            add(Sphere(tip + v(0.0, 0.0, -1.05), cfg.pick(0.45, 0.6)), 0.05),
        ]);
        let p0 = fr + v(sx * 1.8, -0.4, -0.8);
        // pedipalps
        ops.extend(bezier_tube(p0, p0 + v(sx * 0.6, -2.0, 0.6), p0 + v(sx * 0.4, -3.4, -0.6), 0.6, 0.45, 8, 0.1));
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(34.0)), h);
    f.apply_ops(&ops);
    for (x, z, r) in [
        (-0.8, 1.6, 0.55),
        (0.8, 1.6, 0.55),
        (-0.4, 2.2, 0.4),
        (0.4, 2.2, 0.4),
        (-1.5, 1.2, 0.35),
        (1.5, 1.2, 0.35),
        (-1.1, 2.5, 0.3),
        (1.1, 2.5, 0.3),
    ] {
        // glassy eye lenses, each set in a rim
        if let Some(q) = f.surface_point(ceph + v(x, -2.5, z - 0.6), v(0.0, -1.0, 0.3), 6.0) {
            f.add(Sphere(q, r * 1.3), 0.03);
            f.add(
                Ring(
                    q - v(0.0, -1.0, 0.3) * r * 0.25,
                    v(0.0, -1.0, 0.3).unit(),
                    r * 1.3,
                    if r > 0.4 { rf(0.27) } else { rf(0.25) },
                ),
                0.05,
            );
        }
    }
    // ridges across the abdomen
    for j in (0..5).map(f64::from) {
        let y = 4.0 + 2.2 * j;
        f.add(
            Ellipsoid(abd + v(0.0, y - 8.5, 3.4 - 0.12 * (j - 2.0).powi(2)), v(2.4 - 0.2 * (j - 2.0).abs(), 0.45, 0.6), M3::ID),
            0.2,
        );
    }
    // the rift: a filled, shimmering membrane of energy with rippling rings and a crackling edge; the
    // abdomen and hind legs pass into it and are gone, the shell breaking up into shards as it crosses
    let rn = v(0.0, 1.0, 0.1).unit();
    let fx = v(0.3, 0.1, 1.0).cross(rn).unit();
    let fy = rn.cross(fx);
    // gone past the rift plane
    f.map(|p, d| {
        let rd = p[0].hypot((p[2] - rift_c[2]) / 0.85);
        if p[1] > rift_c[1] + 0.4 && p[2] > hh + 0.5 && rd < 8.6 {
            d.max(p[1] - (rift_c[1] + 0.4))
        } else {
            d
        }
    });
    let th0 = cfg.pick(0.42, 0.6);
    let rift_fn = move |p: V3| {
        let d = p - rift_c;
        let (u, v_, w) = (d.dot(fx), d.dot(fy), d.dot(rn));
        let r = u.hypot(v_ / 0.85);
        let a = v_.atan2(u);
        let rim = 8.8 + 0.5 * (7.0 * a).sin() + 0.35 * (17.0 * a + 1.0).sin(); // a ragged, flickering edge
        let thick = th0 + 0.3 * (2.4 * r - 1.0).sin().clamp(0.0, 1.0).powi(2) * f64::from(r < rim - 0.6); // rippling rings
        (w.abs() - thick).max((r - rim) * 0.8)
    };
    f.add(Func(rift_fn, rift_c - V3::splat(11.0), rift_c + V3::splat(11.0)), 0.2);
    // crackling arcs flickering off the rim
    for j in (0..14).map(f64::from) {
        let a = 2.0 * PI * j / 14.0 + rng.uniform(-0.1, 0.1);
        let e0 = rift_c + (fx * a.cos() + fy * a.sin() * 0.85) * 8.6;
        if e0[2] < hh + 1.5 {
            continue;
        }
        let mut pts = vec![e0];
        for _ in 0..3 {
            let out = fx * a.cos() + fy * a.sin() * 0.85;
            pts.push(pts[pts.len() - 1] + out * 0.9 + rn * rng.uniform(-0.6, 0.6) + rn.cross(out) * rng.uniform(-0.6, 0.6));
        }
        for q in pts.windows(2) {
            f.add(Cone(q[0], q[1], rf(0.34), rf(0.3)), 0.03);
        }
    }
    // the dissolving shell: cracks breaking up the abdomen as it nears the rift, and wisps trailing into it
    if !cfg.fdm {
        for j in (0..8).map(f64::from) {
            let a = 2.0 * PI * j / 8.0;
            let q0 = abd + v(4.0 * a.cos(), -1.6, 3.6 * a.sin());
            if let Some(tp) = f.surface_point(abd, (q0 - abd).unit(), 8.0) {
                let tg = (q0 - abd).unit().cross(v(0.0, 1.0, 0.0)).unit();
                f.sub(Cone(tp - tg * 1.2, tp + tg * 1.2 + v(0.0, 0.8, 0.0), 0.14, 0.14), 0.04);
            }
        }
    }
    for j in (0..6).map(f64::from) {
        let a = 2.0 * PI * j / 6.0 + 0.3;
        let q0 = abd + v(3.4 * a.cos(), -0.6, 3.0 * a.sin());
        let Some(tp) = f.surface_point(abd, (q0 - abd).unit(), 8.0) else { continue };
        let out = (q0 - abd).unit();
        // a wisp of the body streaming into the rift
        f.apply_ops(&bezier_tube(
            tp,
            tp + out * 1.2 + v(0.0, 0.8, 0.0),
            v(tp[0] + out[0] * 1.8, rift_c[1] + 0.2, tp[2] + out[2] * 1.8),
            rf(0.4),
            rf(0.3),
            6,
            0.05,
        ));
    }
    // shards drifting where the body crosses the rift
    for _ in 0..18 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(1.0, 6.0));
        let q = rift_c + v(r * a.cos(), rng.uniform(-0.4, 1.4), r * a.sin() * 0.85);
        if q[2] < hh + 1.0 {
            continue;
        }
        let e = 0.5 * rng.uniform(0.9, 1.4);
        let turn = [0; 3].map(|_| rng.uniform(0.0, 90.0));
        f.add(Cuboid(q, V3::splat(e), 0.08, rot(turn[0], turn[1], turn[2])), 0.05);
    }
    f.map(|p, d| d.max(hh - 0.6 - p[2]));
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.3)));
    let tp = f.surface_point(ceph, UP, 6.0);
    let head_top = tp.map_or(ceph[2] + 2.6 - hh, |tp| tp[2] - hh);
    let m_fig = largest(f.to_solid()?);
    // cavern floor: rocks, webs, a cocoon
    let mut gops = Vec::new();
    let mut rocks = vec![v(-16.0, -12.0, zz(0.5)), v(17.0, -9.0, zz(0.5)), v(-16.0, 13.0, zz(0.5))];
    for c in rocks.iter().copied() {
        gops.push(add(Ellipsoid(c, v(2.6, 2.2, 2.4), M3::ID), 0.3));
    }
    rocks.extend([v(-6.0, -19.0, zz(0.5)), v(19.0, 3.0, zz(0.5))]);
    for c in rocks[3..].iter().copied() {
        gops.push(add(Ellipsoid(c, v(2.0, 1.8, 1.9), M3::ID), 0.3));
    }
    // stalagmites
    for (c, hgt) in [((-19.0, -4.0), 5.0), ((-12.0, 17.0), 3.6), ((11.0, -17.0), 4.2), ((20.0, -3.0), 2.6)] {
        let cc_ = v(c.0, c.1, zz(0.0));
        gops.extend([
            add(Cone(cc_, cc_ + v(0.3, 0.2, hgt), 1.4, rf(0.4)), 0.3),
            add(Ellipsoid(cc_, v(2.0, 2.0, 0.8), M3::ID), 0.4),
        ]);
    }
    let wt = cfg.pick(0.62, 1.0);
    // web sheets slung between the rocks and the floor, strung with radial and spiral threads
    for (a, b) in [(0, 1), (2, 0), (0, 3)] {
        let (p0, p1) = (rocks[a] + v(0.0, 0.0, 1.8), rocks[b] + v(0.0, 0.0, 1.8));
        let mid = (p0 + p1) / 2.0;
        let low = v(mid[0] * 0.92, mid[1] * 0.92, zz(0.1));
        let a_ = polyline(&[p0, (p0 + low) / 2.0 + v(0.0, 0.0, -0.3), low]);
        let b_ = polyline(&[p1, (p1 + low) / 2.0 + v(0.0, 0.0, -0.3), low]);
        gops.extend(membrane(a_, b_, Panel { t: wt, nu: 6, nv: 4, sag: 0.6, closed: true, ..Default::default() }));
        let hub = (p0 + p1 + low) / 3.0;
        for q in [p0, p1, low, (p0 + p1) / 2.0, (p0 + low) / 2.0, (p1 + low) / 2.0] {
            gops.push(add(Cone(hub, q, rf(0.36), rf(0.36)), 0.03));
        }
        for u in [0.35, 0.7] {
            let ring = [p0, (p0 + p1) / 2.0, p1, (p1 + low) / 2.0, low, (p0 + low) / 2.0].map(|q| hub + (q - hub) * u);
            for i in 0..6 {
                gops.push(add(Cone(ring[i], ring[(i + 1) % 6], rf(0.34), rf(0.34)), 0.03));
            }
        }
    }
    let cc = v(15.0, 8.0, zz(1.2));
    gops.push(add(Ellipsoid(cc, v(2.0, 4.0, 1.6), rot(0.0, 0.0, -30.0)), 0.2));
    for j in (0..7).map(f64::from) {
        let q = cc + rot(0.0, 0.0, -30.0) * v(0.0, -3.2 + 1.05 * j, 0.0);
        gops.push(add(
            Ring(q, (rot(0.0, 0.0, -30.0) * v(0.0, 1.0, 0.0)).unit(), 1.6 - 0.25 * (j - 3.0).abs().powf(1.2) * 0.6, 0.3),
            0.05,
        ));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    gf.map(|p, d| d.max(hh - 0.6 - p[2]));
    gf.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.4)));
    let base = textured_base(dd, Style::Rocky, SEED, cfg)?;
    Ok(Built { info: vec![("head_top", head_top)], ..Manifold::batch_union(&[base, gf.to_solid()?, m_fig]).into() })
}
