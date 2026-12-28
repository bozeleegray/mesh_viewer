//! Sprite, Tiny (on a 25 mm base), a fierce little fey warrior perched on the cap of a great spotted
//! toadstool, its shortbow drawn to the cheek with an arrow nocked, four dragonfly wings spread wide behind it,
//! a leaf cap on its head and a leaf tunic, a quiver of thorn-arrows on its back, in a ring of smaller
//! mushrooms on a mossy forest floor.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{rot, v, M3, UP};
use crate::kits::common::largest;
use crate::kits::fur::first_hit;
use crate::kits::garb::bow_ops;
use crate::kits::membrane::{membrane_ops, polyline};
use crate::kits::pose::{arm, fist, head, leg, torso, Pose, Sides};
use crate::rng::Rng;
use crate::sdf::{add, Cone, Cuboid, Ellipsoid, Field, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1002;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(fp(0.082, 0.088));
    let zs = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let cap_top = zs(8.4);
    let s0 = 0.6;
    let mut pose = Pose {
        scale: s0,
        pelvis: v(0.0, 0.2, cap_top + 14.0 * s0),
        pelvis_rot: v(0.0, 0.0, -30.0),
        chest_rot: v(0.0, 0.0, -40.0),
        head_rot: v(0.0, 0.0, 30.0),
        span_mul: 1.0,
        head_scale: 1.15,
        leg_mul: 1.08,
        ankle: Sides(v(-1.1, -0.6, cap_top + 0.9), v(1.1, 1.0, cap_top + 0.9)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        hand: Sides(v(-1.8, -5.4, cap_top + 12.8), v(0.9, -0.6, cap_top + 13.2)),
        elbow_pole: Sides(v(-0.6, 0.4, -0.6), v(1.0, 0.6, 0.0)),
        ..Pose::default()
    };
    let j0 = pose.solve();
    // the draw hand pulled right back to the cheek, the bow arm pushed out straight along the aim
    let cheek = j0.head + j0.rh * v(0.95, -0.6, -0.55) * j0.hs;
    pose.hand = Sides(cheek + v(-0.55, -1.0, -0.05).unit() * 7.0, cheek);
    let js = pose.solve();
    let s = js.s;
    let rc = js.rc;
    // slimmer
    let mut ops = torso(&js, -0.6, 0.98);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        // slimmer limbs, still thick enough to print
        ops.extend(arm(&js, sx, 1.25, false));
        ops.extend(leg(&js, sx, 1.12));
        let (an, tf) = (js.ankle[sx], js.toe[sx]);
        ops.push(add(
            Ellipsoid(v(an[0], an[1], cap_top + 0.35) + tf * 0.5, v(0.45, 0.85, 0.35), M3([tf.cross(UP), tf, UP])),
            0.25,
        ));
    }
    let (hb, hd) = head(cfg, &js, false, true, 0.95, false);
    ops.extend(hb);
    det.extend(hd);

    // the drawn bow: held in the right fist, pointing forward-left, string to the left hand
    let g = js.hand[-1.0];
    let aim = (js.hand[-1.0] - js.hand[1.0]).unit();
    let up = aim.cross(UP.cross(aim)).unit();
    // a bow nearly the sprite's height
    let (bow, _) = bow_ops(cfg, g, up, -aim, 9.0, 0.85, 0.0, Some(js.hand[1.0]));
    ops.extend(bow);
    for sx in [-1.0, 1.0] {
        let (fb, fd) = fist(
            cfg,
            js.hand[sx],
            if sx == -1.0 { up } else { aim.cross(up).unit() },
            if sx == -1.0 { -aim } else { v(0.5, 0.5, 0.2).unit() },
            0.6,
        );
        ops.extend(fb);
        det.extend(fd);
    }
    // arrow shaft
    ops.push(add(Cone(js.hand[1.0] - aim * 0.4, g + aim * 2.2, rf(0.3), rf(0.3)), 0.05));
    // thorn head
    ops.push(add(Cone(g + aim * 2.2, g + aim * 3.2, 0.42, rf(0.28)), 0.05));
    let fl = aim.cross(up).unit();
    // fletching at the nock, past the cheek
    for sg in [-1.0, 1.0] {
        let q = js.hand[1.0] - aim * 0.3;
        ops.push(add(
            Cuboid(q - aim * 0.4 + up * sg * 0.3, v(0.12 + fp(0.08, 0.2), 0.32, 0.5), 0.1, M3([fl, up * sg, aim])),
            0.05,
        ));
    }

    // the great toadstool
    let stem_b = v(0.0, 0.6, zs(-0.2));
    // bulb
    // cap
    // ring on the stem
    ops.extend([
        add(Cone(stem_b, v(0.0, 0.4, cap_top - 1.2), 2.0, 1.4), 0.4),
        add(Ellipsoid(stem_b + v(0.0, 0.0, 0.6), v(2.6, 2.6, 1.0), M3::ID), 0.5),
        add(Ellipsoid(v(0.0, 0.4, cap_top - 1.0), v(5.6, 5.6, 1.6), M3::ID), 0.4),
        add(Ring(v(0.0, 0.4, cap_top - 3.4), UP, 1.65, 0.42), 0.2),
    ]);
    // the ring's frilly skirt, hanging in scallops
    for j in 0..14 {
        let a = TAU * j as f64 / 14.0;
        let dv = v(a.cos(), a.sin(), 0.0);
        let q = v(0.0, 0.4, cap_top - 3.65) + dv * 1.75;
        ops.push(add(
            Ellipsoid(q + v(0.0, 0.0, -0.35 - 0.12 * (j % 2) as f64), v(0.5, fp(0.32, 0.5), 0.55), M3([UP.cross(dv), dv, UP])),
            0.12,
        ));
    }
    let tg = fp(0.3, 0.5);
    let cc = v(0.0, 0.4, cap_top - 1.0);
    // gills under the cap, radiating from the stem to the rim, each hugging the cap's underside
    for j in 0..28 {
        let a = TAU * j as f64 / 28.0;
        let dv = v(a.cos(), a.sin(), 0.0);
        let rg = M3([UP.cross(dv), dv, UP]);
        for (r0, r1) in [(1.5_f64, 2.6), (2.6, 3.5), (3.5, 4.4)] {
            let rm = (r0 + r1) / 2.0;
            // the cap's underside at this radius
            let zu = -1.6 * 0.0_f64.max(1.0 - (rm / 5.6).powi(2)).sqrt();
            ops.push(add(
                Cuboid(cc + dv * rm + v(0.0, 0.0, zu - 0.12), v(tg, (r1 - r0) / 2.0 + 0.1, fp(0.32, 0.5)), tg * 0.9, rg),
                0.04,
            ));
        }
    }

    // dragonfly wings: four long veined membranes in an X
    let root = js.chest + rc * v(0.0, 1.2, 1.0) * s;
    let mut wings = Vec::new();
    for sx in [-1.0, 1.0] {
        // spread wide and nearly flat, so they read clear of the body
        for (ups, ln) in [(1.0, 7.6), (-1.0, 6.6)] {
            let d = (rc * v(sx * 1.0, 0.55, 0.2 * ups)).unit();
            let tip = root + d * ln;
            let mut side = d.cross(rc * v(0.0, 1.0, 0.0)).unit();
            if side.dot(UP) < 0.0 {
                side = -side;
            }
            let side = side * ups;
            // leading edge
            let lead = polyline(&[root, root + d * ln * 0.3 + side * 0.9, root + d * ln * 0.7 + side * 1.25, tip]);
            // trailing edge
            let trail = polyline(&[root, root + d * ln * 0.35 - side * 0.5, root + d * ln * 0.75 - side * 0.7, tip]);
            wings.extend(membrane_ops(lead, trail, fp(0.62, 0.85), (10, 2), 0.0, 0.0, v(0.0, 1.0, 0.0), 0.04));
            // costa (leading vein)
            wings.push(add(Cone(root, root + d * ln * 0.7 + side * 1.2, 0.42, rf(0.32)), 0.05));
            wings.push(add(Cone(root + d * ln * 0.7 + side * 1.2, tip, rf(0.32), rf(0.3)), 0.03));
            // middle longitudinal vein
            wings.push(add(Cone(root, tip - side * 0.1, rf(0.3), rf(0.3)), 0.03));
            // cross veins dividing the panels
            for t in [0.22_f64, 0.38, 0.54, 0.7, 0.84] {
                let q = root + d * ln * t;
                let wd = 1.25 * (PI * (t * 1.15).min(0.98)).sin() + 0.1;
                wings.push(add(Cone(q + side * wd, q - side * wd * 0.6, rf(0.27), rf(0.27)), 0.03));
            }
            // pterostigma
            wings.push(add(
                Ellipsoid(root + d * ln * 0.88 + side * 0.65, v(0.45, 0.22, fp(0.34, 0.45)), M3([d, side, d.cross(side)])),
                0.05,
            ));
        }
    }
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(32.0)), h1);
    ops.extend(wings);
    f.apply_ops(&ops);
    f.apply_each(&det);
    // white spots on the toadstool cap
    for _ in 0..13 {
        let (a, r) = (rng.uniform(0.0, TAU), rng.uniform(1.6, 4.8));
        // inside the cap
        let q = v(r * a.cos(), 0.4 + r * a.sin(), cap_top - 1.0);

        if let Some(tp) = first_hit(&f, q, UP, 3.0) {
            if (tp[0] - js.pelvis[0]).hypot(tp[1] - js.pelvis[1]) > 1.6 {
                f.add(Ellipsoid(tp + v(0.0, 0.0, 0.12), v(0.7, 0.7, 0.38), M3::ID), 0.05);
                // raised wart-spot
            }
        }
    }
    let (hs, rh) = (js.hs, js.rh);

    // leaf cap, pointed ears, leaf tunic, belt, quiver
    f.add(Ellipsoid(js.on_head(v(0.0, 0.4, 1.0)), v(2.3, 2.6, 1.6) * hs, rh), 0.2);
    // leaf-cap stem
    f.add(Cone(js.on_head(v(0.0, 0.6, 2.4)), js.on_head(v(0.6, 1.8, 4.4)), 0.35, rf(0.3)), 0.05);
    for sx in [-1.0, 1.0] {
        // long pointed ears
        f.add(Cone(js.on_head(v(sx * 1.85, 0.2, -0.1)), js.on_head(v(sx * 3.8, 1.3, 1.3)), 0.48, rf(0.3)), 0.08);
        // fierce brows slanting down to the nose
        f.add(Cone(js.on_head(v(sx * 0.25, -2.1, 0.6)), js.on_head(v(sx * 1.05, -1.95, 0.95)), rf(0.3), rf(0.3)), 0.08);
    }
    // gritted snarl
    f.sub(Ellipsoid(js.on_head(v(0.0, -2.2, -1.35)), v(0.6, 0.3, 0.14) * hs, rh), 0.05);
    let lt = fp(0.3, 0.45);
    // rows of pointed leaves overlapping like scales, tips down
    for (row, zz) in [1.0, -0.4, -1.8, -3.2].into_iter().enumerate() {
        let nl = 7;
        for j in 0..nl {
            let a = -PI + (j as f64 + 0.5 * (row % 2) as f64) * 2.0 * PI / nl as f64;
            let d = rc * v(a.sin(), -a.cos(), 0.0);
            let tp = f.surface_point(js.chest + rc * v(0.0, 0.0, zz) * s, d, 4.0);
            let Some(tp) = tp else { continue };
            let dn = (v(0.0, 0.0, -1.0) - d * -d[2] + d * 0.25).unit();
            let rl = {
                let side = dn.cross(d).unit();
                M3([side, dn, side.cross(dn).unit()])
            };
            let ln = if row < 3 { 1.05 } else { 1.35 };
            // leaf blade
            f.add(Ellipsoid(tp + d * 0.12 + dn * 0.35, v(0.55, ln, lt), rl), 0.06);
            // midrib to the tip
            f.add(Cone(tp + d * 0.2 - dn * 0.4, tp + d * 0.25 + dn * (ln + 0.25), rf(0.27), rf(0.27)), 0.04);
        }
    }
    let pel = js.pelvis;
    f.add(Ring(pel + v(0.0, 0.0, 0.6), (js.rp * UP).unit(), 1.85 * s + 0.3, rf(0.3)), 0.08);
    let qb = js.chest + rc * v(0.6, 2.0, 0.0) * s;
    let qa = (rc * v(0.4, 0.2, 1.0)).unit();
    // quiver
    f.add(Cone(qb - qa * 2.0, qb + qa * 2.0, 0.6, 0.7), 0.2);
    for j in 0..3 {
        let q = qb + qa * 2.2 + rc * v(0.25 * (j as f64 - 1.0), 0.0, 0.0);
        f.add(Cone(q, q + qa * 1.2, rf(0.3), rf(0.3)), 0.03);
    }
    f.floor(h - 0.6);
    f.within(r_top - 0.25);
    let head_top = f.surface_point(js.head, UP, 3.0).unwrap_or(js.crown)[2] - h;

    let m_fig = largest(f.to_solid()?);

    // forest floor: a fairy ring of small mushrooms, an acorn, a fern, moss
    let mut gops = Vec::new();
    // the fairy ring: mushrooms of different kinds, leaning, some in clusters
    for j in 0..11 {
        let a = TAU * j as f64 / 11.0 + rng.uniform(-0.12, 0.12);
        let c = v(8.7 * a.cos(), 8.7 * a.sin(), zs(0.0));
        let hh = rng.uniform(1.0, 2.2);
        let lean = v(rng.uniform(-0.35, 0.35), rng.uniform(-0.35, 0.35), 1.0);
        let top = c + lean.unit() * hh;
        let kind = j % 3;
        gops.push(add(Cone(c, top, fp(0.42, 0.58), fp(0.34, 0.52)), 0.05));
        // round cap with a raised rim
        if kind == 0 {
            gops.extend([
                add(Ellipsoid(top, v(0.95, 0.95, fp(0.5, 0.6)), M3::ID), 0.12),
                add(Ring(top - v(0.0, 0.0, 0.15), UP, 0.8, fp(0.25, 0.4)), 0.05),
            ]);
        } else {
            // conical cap
            if kind == 1 {
                gops.push(add(Cone(top - v(0.0, 0.0, 0.1), top + UP, 0.85, rf(0.3)), 0.1));
            } else {
                // flat parasol cap with a central boss and a pair of small companions
                gops.extend([
                    add(Ellipsoid(top, v(1.1, 1.1, fp(0.36, 0.55)), M3::ID), 0.12),
                    add(Sphere(top + v(0.0, 0.0, 0.3), 0.35), 0.05),
                ]);
                for sg in [-1.0, 1.0] {
                    let c2 = c + v(sg * 0.9, 0.5, 0.0);
                    gops.extend([
                        add(Cone(c2, c2 + v(0.0, 0.0, 0.8), fp(0.32, 0.52), fp(0.3, 0.5)), 0.05),
                        add(Ellipsoid(c2 + v(0.0, 0.0, 0.8), v(0.6, 0.6, fp(0.32, 0.52)), M3::ID), 0.08),
                    ]);
                }
            }
        }
    }
    // a tiny sword dropped at the toadstool's foot, and dewdrops on the moss and the fairy-ring caps
    let sw0 = v(2.6, -3.4, zs(0.35));
    let swd = v(1.0, -0.35, 0.0).unit();
    let swn = v(-swd[1], swd[0], 0.0);
    // blade
    // point
    // crossguard
    // grip
    // pommel
    gops.extend([
        add(Cuboid(sw0 + swd * 2.2, v(2.0, fp(0.32, 0.5), fp(0.28, 0.5)), 0.1, M3([swd, swn, UP])), 0.05),
        add(Cone(sw0 + swd * 4.2, sw0 + swd * 4.7, 0.3, rf(0.28)), 0.04),
        add(Cuboid(sw0, v(0.25, 0.95, 0.3), 0.1, M3([swd, swn, UP])), 0.04),
        add(Cone(sw0 - swd * 0.2, sw0 - swd * 1.2, 0.32, 0.32), 0.04),
        add(Sphere(sw0 - swd * 1.4, 0.42), 0.04),
    ]);
    for q in [(-3.6, -4.4), (4.4, 2.6), (-2.2, 5.0), (6.0, -2.0), (-6.4, 1.4)] {
        // dewdrop
        gops.push(add(Sphere(v(q.0, q.1, zs(0.25)), fp(0.42, 0.55)), 0.05));
    }
    let ac = v(-5.5, -6.0, zs(0.6));
    gops.extend([
        add(Ellipsoid(ac, v(0.9, 0.7, 0.7), rot(0.0, 70.0, 20.0)), 0.1),
        add(Ellipsoid(ac + rot(0.0, 70.0, 20.0) * v(0.0, 0.0, 0.6), v(0.85, 0.85, 0.45), rot(0.0, 70.0, 20.0)), 0.1),
    ]);
    let fc = v(5.0, -6.5, zs(0.2));
    // fern frond
    for j in 0..7 {
        let q = fc + v(0.6 * j as f64, 0.3 * j as f64, 0.12 * j as f64);
        gops.extend([
            add(Cone(q, q + v(0.6, 0.3, 0.12), rf(0.3), rf(0.3)), 0.03),
            add(Ellipsoid(q + v(0.2, 0.8, 0.0), v(0.38, 0.6, fp(0.36, 0.52)), M3::ID), 0.05),
            add(Ellipsoid(q + v(0.2, -0.6, 0.0), v(0.38, 0.6, fp(0.36, 0.52)), M3::ID), 0.05),
        ]);
    }
    for _ in 0..4 {
        let (a, r) = (rng.uniform(0.0, TAU), rng.uniform(4.5, 7.5));
        gops.push(add(Ellipsoid(v(r * a.cos(), r * a.sin(), zs(-0.1)), v(1.8, 1.4, 0.45), M3::ID), 0.4));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(h - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
