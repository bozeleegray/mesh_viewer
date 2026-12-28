//! Ogre Zombie, Large, 50 mm base: the rotting corpse of an ogre shambling out of the open grave it clawed
//! its way from, hunched and lopsided, dragging a huge uprooted tree-limb club by the haft so its root ball
//! ploughs a furrow, its left forearm snapped and dangling, its jaw lolling off one hinge, flesh torn open
//! over its ribs, spine and gut, grave soil caked on it.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, fiend, ogre, pose};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Prim, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Flat round slab (axis = local y of R): the round top of a headstone.
fn disc(c: V3, rr: M3, r: f64, t: f64) -> impl Prim {
    let fn_ = move |p: V3| {
        let d = rr.inv(p - c);
        (d[0].hypot(d[2]) - r).max(d[1].abs() - t)
    };
    let e = r + 0.5;
    Func(fn_, c - V3::splat(e), c + V3::splat(e))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1085;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.15);
    let at_z = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.7,
        pelvis: v(0.0, 1.0, at_z(19.0)),
        pelvis_rot: v(8.0, 0.0, 10.0),
        chest_rot: v(26.0, -8.0, 6.0),
        head_rot: v(-6.0, 24.0, -10.0),
        span_mul: 1.2,
        head_scale: 0.9,
        leg_mul: 0.88,
        ankle: Sides(v(-5.0, 4.0, at_z(3.4)), v(5.2, -4.0, at_z(3.4))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        knee_pole: Sides(v(-0.4, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        hand: Sides(v(-10.0, 2.0, at_z(16.0)), v(9.4, -1.0, at_z(11.0))),
        elbow_pole: Sides(v(-1.0, 0.6, 0.0), v(0.8, 0.6, -0.4)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (rc, rp) = (jt.rc, jt.rp);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let mut ops = pose::torso(&jt, 1.4, 1.35);
    // hunch sagging gut
    ops.push(add(Ellipsoid(pc(v(0.0, 1.2, 1.8)), v(3.8, 2.4, 2.4) * s, rc), 1.0));
    ops.push(add(Ellipsoid(pc(v(0.0, -1.4, -2.6)), v(3.3, 2.8, 2.6) * s, rc), 1.0));
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.3, false));
        ops.extend(pose::leg(&jt, sx, 1.35));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let sd = tf.cross(v(0.0, 0.0, 1.0));
        let fc = v(an[0], an[1], at_z(1.2)) + tf * 1.8;
        ops.push(add(Cone(an + v(0.0, 0.0, 0.6), fc, 2.0, 1.8), 0.6));
        ops.push(add(Ellipsoid(fc + tf * 0.8, v(2.0, 3.2, 1.1), M3([sd, tf, v(0.0, 0.0, 1.0)])), 0.5));
        for a in [-1.0, -0.33, 0.33, 1.0] {
            let q = fc + tf * 3.6 + sd * a * 1.2;
            ops.push(add(Sphere(q + v(0.0, 0.0, -0.3), 0.65), 0.3));
        }
    }
    // the club hand
    let gh = jt.hand[-1.0];
    let cax = v(-0.3, 0.9, -0.45).unit(); // club runs back and down from the fist
    let (fb, fd) = pose::fist(cfg, gh, -cax, v(-1.0, 0.0, 0.3).unit(), s * 1.05);
    ops.extend(fb);
    det.extend(fd);
    // limp left hand: a hanging open paw
    // the left forearm snapped: the lower half hangs at a sharp angle from the break, the hand dangling slack
    let wl = jt.wrist[1.0];
    let el = jt.elbow[1.0];
    let brk = el + (wl - el) * 0.55;
    let w2 = brk + v(0.55, -0.75, -0.35).unit() * 4.2; // the lower forearm kinks forward and out
    ops.push(add(Cone(brk, w2, 1.25, 1.0), 0.35));
    ops.push(add(Ellipsoid(brk, v(1.55, 1.55, 1.3), M3::ID), 0.4)); // swollen break
    let hdd = v(0.2, -0.25, -1.0).unit();
    ops.push(add(Ellipsoid(w2 + hdd * 1.3, v(1.25, 0.7, 1.5), fiend::frame_z(hdd)), 0.5)); // slack palm hanging down
    let sdh = hdd.cross(v(0.0, 1.0, 0.0)).unit();
    for j in 0..4 {
        let q = w2 + hdd * 2.4 + sdh * 0.55 * (j as f64 - 1.5);
        let q2 = q + hdd * 1.0 + v(0.0, -0.35, 0.0);
        ops.push(add(Cone(q, q2, 0.48, 0.42), 0.12));
        // loosely curled fingers
        ops.push(add(Cone(q2, q2 + hdd * 0.8 + v(0.0, 0.25, -0.1) * (1.0 + 0.3 * j as f64), 0.42, 0.36), 0.08));
    }
    ops.push(add(Cone(w2 + hdd * 0.6 - sdh * 1.0, w2 + hdd * 1.6 - sdh * 1.5, 0.5, 0.42), 0.15)); // thumb
    // head on a broken neck, jaw slack
    let h_r = jt.rh;
    let hc = jt.head;
    let (hb, hd) = ogre::head_ops(cfg, hc, h_r, 1.05);
    ops.extend(hb);
    det.extend(hd);
    // the uprooted tree-limb club
    let rhh = 1.1;
    let mut tip = gh + cax * 13.0; // short enough that the root ball stays clear of the base rim
    tip[2] = at_z(2.9); // the root ball rests on the soil instead of being sliced off by it
    let cpts = linspace(-0.08, 1.0, 16)
        .map(|t| gh + (tip - gh) * t + v(0.4 * (t * 7.0).sin(), 0.0, 0.3 * (t * 5.0).sin()))
        .collect::<Vec<_>>();
    for i in 0..cpts.len() - 1 {
        let r0 = rhh + 1.0 * i as f64 / 15.0;
        ops.push(add(Cone(cpts[i], cpts[i + 1], r0, r0 + 1.0 / 15.0), 0.2));
    }
    for j in 0..5 {
        // knots
        let q = cpts[3 + 2 * j];
        ops.push(add(Sphere(q + rng.normal3(0.0, 1.0) * 0.4, 1.0 + 0.1 * j as f64), 0.4));
    }
    // the root ball: a lumpy clot of roots and soil, roots twisting out of it and trailing behind
    let rb = tip + cax * 1.2;
    ops.push(add(Ellipsoid(rb, v(2.9, 3.1, 2.5), fiend::frame_z(cax)), 0.6));
    for _ in 0..7 {
        // clods
        ops.push(add(Sphere(rb + rng.normal3(0.0, 1.0).zip(v(1.6, 1.6, 1.0), |a, b| a * b), rng.uniform(1.0, 1.5)), 0.6));
    }
    for _ in 0..8 {
        let d = (rng.normal3(0.0, 1.0) * 0.8 + cax * 0.9 + v(0.0, 0.0, -0.2)).unit();
        let r0 = rb + d * 2.0;
        let mut r2 = r0 + d * rng.uniform(2.5, 4.0) + v(0.0, 0.0, -1.2);
        r2[2] = r2[2].max(at_z(0.4));
        ops.extend(bones::bezier_tube(r0, (r0 + r2) / 2.0 + rng.normal3(0.0, 1.0) * 0.6, r2, 0.75, cfg.r_feature(0.42), 8, 0.06));
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, at_z(50.0)), h);
    f.apply_ops(&ops);
    // rotting, blotchy hide
    let (n1, n2) = (Noise3::new(2.0, seed), Noise3::new(0.6, seed + 1));
    f.ripple(0.7, |p| 0.18 * n1.at(p) + 0.05 * n2.at(p));
    f.apply_each(&det);
    // slack, lolling jaw
    let pj = |q: V3| hc + h_r * (q * 1.05);
    let jaw_drop = v(0.35, -0.2, -0.9); // the jaw hangs slack and twisted off one hinge
    f.sub(Ellipsoid(pj(v(0.0, -2.75, -1.75)), v(1.7, 1.2, 1.05), h_r), 0.2); // gaping mouth
    f.add(Ellipsoid(pj(v(0.0, -2.1, -3.2) + jaw_drop), v(1.8, 1.5, 0.75), h_r * rot(-14.0, 10.0, 0.0)), 0.35); // lolling jaw
    let mut trng = Rng::new(seed + 9);
    for j in 0..7 {
        // rotted, broken, uneven teeth: some missing
        if [2, 5].contains(&j) {
            continue;
        }
        let x = -1.2 + 0.4 * j as f64;
        let ln = trng.uniform(0.35, 0.7);
        let q = pj(v(x, -3.3 + 0.15 * x.abs(), -1.05));
        // upper
        f.add(Cone(q, q + h_r * v(trng.uniform(-0.1, 0.1), -0.05, -ln), cfg.pick(0.3, 0.5), cfg.r_feature(0.26)), 0.04);
        if j % 2 == 0 {
            let q = pj(v(x * 1.05, -3.2 + 0.15 * x.abs(), -2.25) + jaw_drop * 0.9);
            f.add(Cone(q, q + h_r * v(0.0, -0.05, ln * 0.8), cfg.pick(0.3, 0.5), cfg.r_feature(0.26)), 0.04); // lower
        }
    }
    f.sub(Sphere(pj(v(1.3, -3.0, 0.2)), 0.8), 0.12); // the left eye rotted out: an empty socket
    f.sub(Ellipsoid(pj(v(1.3, -2.8, 0.2)), v(0.45, 0.6, 0.45), h_r), 0.08); // deep into the skull
    for [o, nv] in [[pj(v(-2.5, -1.9, -1.1)), h_r * v(-1.0, -0.6, 0.0)], [pj(v(1.6, -1.0, 2.0)), h_r * v(0.5, -0.2, 1.0)]] {
        let Some(tp) = f.surface_point(hc, (o - hc).unit(), 8.0) else { continue };
        let nv = nv.unit();
        f.sub(Ellipsoid(tp, v(1.0, 0.8, 0.35), fiend::frame_z(nv)), 0.15); // skin sloughed away
        let cu = nv.cross(v(0.0, 0.0, 1.0)).unit();
        // a peeling flap curling away
        f.add(Cuboid(tp + cu * 1.1 + nv * 0.5, v(0.7, 0.45, 0.9), 0.4, fiend::frame_z((nv + cu * 0.8).unit())), 0.1);
    }
    // torn wounds: the chest torn open at the front (ribs and sternum), the lower back laid open (spine and
    // ribs), the gut split with entrails spilling out
    let upc = rc * v(0.0, 0.0, 1.0);
    for (o, d, rr, kind) in [
        (pc(v(1.0, -1.0, 0.8)), (rc * v(0.25, -1.0, 0.0)).unit(), [2.4, 2.8], "ribs"),
        (pc(v(0.0, 1.2, -1.2)), (rc * v(0.0, 1.0, 0.15)).unit(), [2.0, 3.0], "spine"),
        (pc(v(-0.6, -2.6, -2.2)), (rc * v(-0.15, -1.0, 0.05)).unit(), [2.2, 2.0], "gut"),
    ] {
        let Some(tp) = f.surface_point(o, d, 14.0) else { continue };
        let mut fz = fiend::frame_z(d);
        if fz.0[1].dot(upc).abs() < fz.0[0].dot(upc).abs() {
            fz = M3([fz.0[1], -fz.0[0], fz.0[2]]);
        }
        f.sub(Ellipsoid(tp, v(rr[0], rr[1], 2.1), fz), 0.35);
        if ["ribs", "spine"].contains(&kind) {
            for j in 0..4 {
                // curved rib bars across the hole
                let y = (-1.35 + 0.9 * j as f64) * rr[1] / 2.8;
                let pts = linspace(-1.0, 1.0, 5)
                    .map(|u| tp - d * (1.1 - 0.5 * u * u) + fz.0[0] * (u * rr[0] * 1.15) + fz.0[1] * y)
                    .collect::<Vec<_>>();
                for (p0, p1) in pts.windows(2).map(|w| (w[0], w[1])) {
                    f.add(Cone(p0, p1, 0.55, 0.55), 0.1);
                }
            }
        }
        if kind == "ribs" {
            // sternum
            f.add(Cone(tp - d * 0.9 + fz.0[1] * rr[1] * 0.95, tp - d * 0.9 - fz.0[1] * rr[1] * 0.95, 0.75, 0.65), 0.15);
        }
        if kind == "spine" {
            for j in 0..5 {
                // vertebrae down the middle with their spinous processes
                let q = tp - d * 0.9 + fz.0[1] * (-2.2 + 1.1 * j as f64) * rr[1] / 3.0;
                f.add(Ellipsoid(q, v(0.9, 0.55, 0.6), fz), 0.1);
                f.add(Cone(q, q + d * 0.9, 0.42, 0.34), 0.08);
            }
        }
        if kind == "gut" {
            let mut erng = Rng::new(seed + 5);
            for j in 0..4 {
                // loops of entrails sagging out of the wound
                let a0 = tp - d * 0.6 + fz.0[0] * (-1.0 + 0.7 * j as f64);
                let a2 = a0 + v(erng.uniform(-0.6, 0.6), -0.6, -3.0 - 1.2 * j as f64);
                let a1 = (a0 + a2) / 2.0 + d * 2.2;
                f.apply_ops(&bones::bezier_tube(a0, a1, a2, 0.95, 0.85, 10, 0.05));
            }
            f.add(Ellipsoid(tp - d * 0.2 - upc * 0.4, v(1.4, 1.1, 0.9), fz), 0.3); // bulging coil in the wound
        }
        for j in 0..8 {
            // ragged flesh edge
            let a = 2.0 * PI * j as f64 / 8.0;
            let q = tp + (fz.0[0] * a.cos() * rr[0] + fz.0[1] * a.sin() * rr[1]) * 1.05;
            f.add(Ellipsoid(q, v(0.75, 0.6, 0.45), fz), 0.25);
        }
    }
    // splintered bone driven out through the skin at the break, with torn skin round it
    let bd = ((wl - el).cross(v(0.0, 0.0, 1.0)) + v(0.0, -0.6, 0.6)).unit();
    f.sub(Ellipsoid(brk + bd * 1.2, v(0.9, 0.9, 0.6), fiend::frame_z(bd)), 0.2);
    f.add(Cone(brk, brk + bd * 3.4, 0.75, cfg.r_feature(0.4)), 0.15); // the broken radius
    // splinter
    f.add(
        Cone(brk + bd * 2.6, brk + bd * 3.4 + bd.cross(v(0.0, 0.0, 1.0)).unit() * 0.5, cfg.r_feature(0.45), cfg.r_feature(0.4)),
        0.05,
    );
    for a in 0..5 {
        let dv = fiend::frame_z(bd) * v((a as f64 * 1.25).cos(), (a as f64 * 1.25).sin(), 0.0);
        f.add(Ellipsoid(brk + bd * 1.5 + dv * 1.0, v(0.55, 0.45, 0.35), fiend::frame_z(dv + bd * 0.5)), 0.15); // ragged skin
    }
    // rotted loincloth on a rope belt, hide shoulder scrap
    let pel = jt.pelvis;
    let up = rp * v(0.0, 0.0, 1.0);
    f.add(Ring(pel + up * 1.2, up.unit(), 2.9 * s, 0.55), 0.2);
    let mut crng = Rng::new(seed + 3);
    for j in 0..9 {
        // tattered loincloth: strips of rotted hide hanging round the hips, torn ragged
        let a = -PI * 0.5 + j as f64 * PI / 4.0 + crng.uniform(-0.1, 0.1);
        let d = rp * v(a.sin(), -a.cos(), 0.0);
        if d.dot(rp * v(1.0, 0.0, 0.0)).abs() > 0.8 {
            continue;
        }
        let tg = up.cross(d).unit();
        let top = pel + up * 0.9 + d * 2.8 * s;
        let ln = crng.uniform(3.5, 6.0);
        let rk = M3([tg, d, up]);
        f.add(Cuboid(top - up * ln / 2.0 + d * 0.35, v(crng.uniform(0.9, 1.4), 0.5, ln / 2.0), 0.45, rk), 0.25);
        for qq in [-0.6, 0.5] {
            f.sub(Sphere(top - up * (ln + 0.2) + tg * qq + d * 0.35, crng.uniform(0.5, 0.75)), 0.05); // torn end
        }
    }
    let sh = jt.sh[-1.0];
    f.add(Ellipsoid(sh + v(0.0, 0.2, 0.6), v(3.2, 2.8, 1.0), fiend::frame_z(v(-0.5, 0.2, 1.0))), 0.5);
    for j in 0..5 {
        // rags of a shirt hanging from the shoulder scrap across the chest and back
        let q = sh + v(0.9 * j as f64 - 0.6, 0.6 * (-1.0_f64).powf(j as f64), 0.2);
        let dn = v(0.25 + 0.1 * j as f64, 0.0, -1.0).unit();
        let ln = 3.0 + 0.8 * (j % 3) as f64;
        f.add(Cuboid(q + dn * ln / 2.0, v(0.8, 0.5, ln / 2.0), 0.45, fiend::frame_z(dn) * rot(0.0, 0.0, 25.0 * j as f64)), 0.3);
    }
    for (oo, n) in [(sh, 9), (jt.sh[1.0], 7)] {
        // grave soil caked on the shoulders
        for _ in 0..n {
            let d = (rng.normal3(0.0, 1.0).zip(v(0.7, 0.7, 0.4), |a, b| a * b) + v(0.0, 0.0, 1.0)).unit();
            if let Some(tp) = f.surface_point(oo, d, 8.0) {
                f.add(
                    Ellipsoid(
                        tp,
                        V3(std::array::from_fn(|_| rng.uniform(0.6, 1.1))).zip(v(1.0, 1.0, 0.7), |a, b| a * b),
                        fiend::frame_z(d),
                    ),
                    0.35,
                );
            }
        }
    }
    // clinging grave soil clods on the legs and feet
    for sx in [-1.0, 1.0] {
        for _ in 0..4 {
            let o = jt.ankle[sx] + v(0.0, 0.0, rng.uniform(0.5, 4.0));
            let d = rng.normal3(0.0, 1.0).zip(v(1.0, 1.0, 0.3), |a, b| a * b).unit();
            if let Some(tp) = f.surface_point(o, d, 6.0) {
                f.add(Sphere(tp, rng.uniform(0.6, 0.9)), 0.3);
            }
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(hc, v(0.0, 0.0, 1.0), 8.0);
    let head_top = tp.map_or(jt.crown[2] - hh, |tp| tp[2] - hh);
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // graveyard: a broken headstone, a split fence post, grave clods
    // a leaning, round-topped headstone: carved skull and epitaph lines, a crack and a broken shoulder
    let rh = rot(-12.0, 6.0, 30.0);
    let hs_c = v(12.0, 12.0, at_z(3.5));
    let hs = |q: V3| hs_c + rh * q;
    // rounded top broken shoulder plinth
    let mut gops = vec![
        add(Cuboid(hs_c, v(3.6, 0.9, 3.4), 0.4, rh), 0.0),
        add(disc(hs(v(0.0, 0.0, 3.4)), rh, 3.55, 0.9), 0.1),
        sub(Cuboid(hs(v(0.0, 0.0, 9.0)), v(5.0, 3.0, 2.0), 0.1, rh), 0.05),
        sub(Ellipsoid(hs(v(2.9, 0.0, 5.4)), v(2.4, 2.0, 2.2), rh), 0.2),
        add(Cuboid(hs(v(0.0, 0.0, -3.3)), v(4.2, 1.5, 0.6), 0.3, rh), 0.2),
    ];
    // skull relief
    gops.push(add(Ellipsoid(hs(v(-0.3, -0.85, 3.4)), v(1.0, 0.35, 1.1), rh), 0.1));
    gops.push(sub(Sphere(hs(v(-0.7, -1.2, 3.55)), 0.32), 0.04));
    gops.push(sub(Sphere(hs(v(0.1, -1.2, 3.55)), 0.32), 0.04));
    for (j, w) in [2.4, 2.0, 2.2, 1.4].into_iter().enumerate() {
        // epitaph lines
        gops.push(sub(Cuboid(hs(v(-0.2, -0.95, 1.4 - 0.9 * j as f64)), v(w, 0.15, 0.2), 0.08, rh), 0.02));
    }
    gops.push(sub(Cone(hs(v(1.4, -0.95, 4.6)), hs(v(0.4, -0.95, 0.6)), 0.2, 0.18), 0.02)); // crack
    // a broken picket fence: posts, rails and pointed pickets, one picket snapped and fallen
    let rff = rot(0.0, 0.0, -60.0);
    let fp = v(-15.0, -9.0, at_z(0.0));
    let fpp = |q: V3| fp + rff * q;
    for x in [0.0, 6.0] {
        gops.push(add(Cuboid(fpp(v(x, 0.0, 4.2)), v(0.75, 0.75, 4.2), 0.2, rff * rot(4.0, -5.0, 0.0)), 0.0)); // posts
        gops.push(add(Ellipsoid(fpp(v(x, 0.0, 8.6)), v(0.95, 0.95, 0.45), rff), 0.1)); // post caps
    }
    for zz in [2.6, 6.2] {
        gops.push(add(Cuboid(fpp(v(3.0, 0.75, zz)), v(3.4, cfg.pick(0.3, 0.55), 0.5), 0.15, rff), 0.05)); // rails
    }
    for (j, x) in [1.4, 2.6, 3.8, 5.0].into_iter().enumerate() {
        if j == 2 {
            continue;
        }
        let hgt = 7.2 - 0.4 * j as f64;
        // pointed tops
        gops.push(add(Cuboid(fpp(v(x, 1.15, hgt / 2.0)), v(0.5, cfg.pick(0.3, 0.55), hgt / 2.0), 0.15, rff), 0.03));
        gops.push(add(Cone(fpp(v(x, 1.15, hgt)), fpp(v(x, 1.15, hgt + 0.9)), 0.5, cfg.r_feature(0.35)), 0.05));
    }
    // fallen picket its snapped stump
    gops.push(add(Cuboid(fpp(v(3.4, 3.0, 0.4)), v(0.5, 3.2, cfg.pick(0.3, 0.55)), 0.12, rff * rot(0.0, 0.0, 18.0)), 0.05));
    gops.push(add(Cuboid(fpp(v(3.8, 1.15, 1.2)), v(0.5, cfg.pick(0.3, 0.55), 1.2), 0.12, rff), 0.03));
    // the open grave it climbed from: a heaped rim of dug earth round a dark pit, a broken coffin board
    let gc = v(3.0, 15.5, at_z(0.0));
    let rg = rot(0.0, 0.0, 10.0);
    // spoil heap board
    gops.push(add(Ellipsoid(gc, v(7.0, 4.0, 1.9), rg), 0.6));
    gops.push(sub(Ellipsoid(gc + v(0.0, 0.0, 1.0), v(5.2, 2.4, 2.6), rg), 0.4));
    gops.push(add(Ellipsoid(gc + rg * v(-6.0, 3.0, 0.4), v(2.6, 1.8, 1.4), rg), 0.6));
    gops.push(add(Cuboid(gc + rg * v(1.5, 0.6, 0.9), v(2.6, 0.45, cfg.pick(0.25, 0.55)), 0.1, rg * rot(25.0, 0.0, 15.0)), 0.05));
    // the furrow the dragged root ball has ploughed: two low ridges of turned soil either side of its track
    let t0 = v(tip[0], tip[1], at_z(0.0));
    let tdir = v(gh[0] - tip[0], gh[1] - tip[1], 0.0).unit();
    let tside = v(-tdir[1], tdir[0], 0.0);
    for sg in [-1.0, 1.0] {
        for j in 0..5 {
            let q = t0 + tdir * (-1.5 - 2.0 * j as f64) + tside * sg * 2.6;
            if q[0].hypot(q[1]) < r_top - 2.5 {
                gops.push(add(Ellipsoid(q, v(1.4, 1.1, 0.6), rot(0.0, 0.0, tdir[1].atan2(tdir[0]).to_degrees())), 0.4));
            }
        }
    }
    for _ in 0..10 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(8.0, 20.0));
        gops.push(add(
            Ellipsoid(v(r * a.cos(), r * a.sin(), at_z(0.0)), v(rng.uniform(0.8, 1.6), rng.uniform(0.7, 1.3), 0.6), M3::ID),
            0.3,
        ));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.4);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
