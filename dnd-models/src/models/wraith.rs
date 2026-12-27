//! Wraith, Medium, 25 mm base: a malevolent undead shade drifting over a barrow floor, its hooded,
//! armoured upper body solid, its lower body unravelling into loose, tattered ribbons of shadow streaming
//! back as it moves, a notched longsword levelled at the viewer in the right hand, the left claw reaching
//! out to drain life.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, linspace, rot, v};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, claws, parts, pose};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Crisp blade from its tip along direction: a diamond section (edges at +-hw, spine thickness T)
/// tapering straight to the point over the last `point` mm.
fn blade(tip: V3, direction: V3, blade_len: f64, spin: f64, hw: f64, tt: f64, point: f64) -> impl Prim {
    let (u, vv, w) = frame(direction, UP);
    let rr = M3([u, vv, w]) * rot(0.0, 0.0, spin);
    let (a, b, c) = (rr.0[0], rr.0[1], rr.0[2]);
    let fn_ = move |p: V3| {
        let [dx, dy, dz] = (p - tip).0;
        let lu = dx * a[0] + dy * a[1] + dz * a[2];
        let lv = dx * b[0] + dy * b[1] + dz * b[2];
        let lw = dx * c[0] + dy * c[1] + dz * c[2];
        let wid = hw * (lw / point).clamp(0.02, 1.0);
        let th = tt * (0.7 + 0.3 * lw / point).clamp(0.7, 1.0);
        let (w2, t2) = (wid * 1.3, th * 1.5); // diamond section with flat edge bands, so the edges are not knife-thin
        let d = (lu.abs() * t2 + lv.abs() * w2 - w2 * t2) / (t2 * t2 + w2 * w2).sqrt();
        let d = d.max((lu.abs() - wid).max(lv.abs() - th));
        d.max((-lw).max(lw - blade_len))
    };
    let e = blade_len + hw + 0.5;
    Func(fn_, tip - V3::splat(e), tip + V3::splat(e))
}

/// Flat tattered ribbon along a quadratic Bezier, its broad face turned outward from the funnel axis.
fn ribbon(cfg: &Cfg, p0: V3, p1: V3, p2: V3, w0: f64, w1: f64, th: f64, n: usize, k: f64) -> Vec<Op> {
    let ts = linspace(0.0, 1.0, n).collect::<Vec<_>>();
    let pts = ts.iter().copied().map(|t| p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t)).collect::<Vec<_>>();
    let mut ops = Vec::new();
    for (i, t) in ts[..ts.len() - 1].iter().copied().enumerate() {
        let c = (pts[i] + pts[i + 1]) / 2.0;
        let tg = (pts[i + 1] - pts[i]).unit();
        let rad = v(c[0] - p0[0], c[1] - p0[1], 0.0) + v(0.001, 0.0, 0.0);
        let rad = (rad - tg * rad.dot(tg)).unit();
        let wd = tg.cross(rad).unit();
        let mm = M3([wd, tg, rad]);
        let ll = (pts[i + 1] - pts[i]).len();
        let wt = w0 + (w1 - w0) * t;
        ops.push(add(Ellipsoid(c, v(wt, ll * 1.3, (th * (1.0 - 0.4 * t)).max(cfg.r_feature(0.36))), mm), k));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 6767;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.09, 0.095));
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.0,
        pelvis: v(0.0, 1.0, zz(13.0)),
        pelvis_rot: v(8.0, 0.0, -10.0),
        chest_rot: v(16.0, 0.0, -8.0),
        head_rot: v(-14.0, 0.0, 12.0),
        span_mul: 1.0,
        head_scale: 1.0,
        ankle: Sides(v(-2.0, 2.0, zz(5.0)), v(2.0, 2.0, zz(5.0))),
        hand: Sides(v(-4.2, -1.6, zz(17.6)), v(4.6, -7.4, zz(17.0))),
        elbow_pole: Sides(v(-1.0, 0.6, -0.4), v(0.6, 0.2, -1.0)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let mut ops = pose::torso(&jt, -0.6, 0.95);
    let pp = |q: V3| jt.pelvis + jt.rp * (q * s);
    let pc = |q: V3| jt.chest + jt.rc * (q * s);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.0, false));
    }
    // the lower body unravelling into twisting wisps of shadow down to the floor
    let top_c = pp(v(0.0, 0.0, 0.4));
    let bot = v(0.6, 1.8, zz(0.5));
    ops.push(add(Cone(top_c, top_c + (bot - top_c) * 0.45, 2.6 * s, 1.4), 0.8));
    for j in 0..14 {
        // the trunk twisting down to the floor
        let (t0, t1) = (j as f64 / 14.0, (j as f64 + 1.0) / 14.0);
        let c0 = top_c + (bot - top_c) * t0 + v(0.6 * (5.0 * t0).sin(), 0.5 * (4.0 * t0).cos(), 0.0);
        let c1 = top_c + (bot - top_c) * t1 + v(0.6 * (5.0 * t1).sin(), 0.5 * (4.0 * t1).cos(), 0.0);
        ops.push(add(Cone(c0, c1, 2.2 * (1.0 - t0) + 0.75 * t0, 2.2 * (1.0 - t1) + 0.75 * t1), 0.4));
    }
    for b in 0..9 {
        // loose, tattered, flame-like ribbons of shadow streaming back from the waist
        let a0 = (-90.0 + 40.0 * b as f64 + rng.uniform(-8.0, 8.0)).to_radians();
        let q0 = top_c + v(2.0 * a0.cos(), 2.0 * a0.sin(), -0.6);
        if b % 3 == 0 {
            // three reach the floor and carry the figure
            let q2 = bot + v(1.8 * (a0 + 1.0).cos(), 1.8 * (a0 + 1.0).sin() + 0.8, -0.1);
            let q1 = (q0 + q2) / 2.0 + v(2.2 * (a0 + 0.8).cos(), 2.2 * (a0 + 0.8).sin() + 1.2, 0.0);
            ops.extend(ribbon(cfg, q0, q1, q2, 1.3, 0.7, 0.45, 24, 0.3));
        } else {
            // the rest stream back and end in free flame tips
            let back = rng.uniform(4.0, 6.0);
            let zt = rng.uniform(3.0, 7.5);
            let mut q2 = v(q0[0] * 1.5 + 0.6 * (a0 + 0.6).cos(), top_c[1] + back + 0.8 * a0.sin(), zz(zt));
            let reach = ((r_top - 1.6) / q2[0].hypot(q2[1]).max(1e-06)).min(1.0);
            q2 = v(q2[0] * reach, q2[1] * reach, q2[2]);
            let q1 = (q0 + q2) / 2.0 + v(1.4 * (a0 + 0.7).cos(), -0.8, -1.6);
            ops.extend(ribbon(cfg, q0, q1, q2, 1.25, 0.3, 0.42, 22, 0.3));
            let tg = (q2 - q1).unit();
            // the flickering tip
            ops.push(add(Cone(q2 - tg * 0.4, q2 + tg * 0.9 + v(0.0, 0.0, 0.5), cfg.r_feature(0.32), cfg.tip(0.1)), 0.15));
        }
    }
    ops.push(add(Ellipsoid(bot + v(0.0, 0.0, -0.2), v(3.2, 3.0, 0.6), M3::ID), 0.6)); // pooling shadow on the stones
    // the right fist with the sword drawn back
    let h_r = jt.hand[-1.0];
    let bl_dir = v(0.38, -0.88, -0.2).unit(); // blade levelled at the viewer across the body
    let (fb, fd) = pose::fist(cfg, h_r, -bl_dir, (h_r - jt.elbow[-1.0]).unit(), 1.0);
    ops.extend(fb);
    let tip_s = h_r + bl_dir * 10.6;
    let mut sw = vec![add(blade(tip_s, -bl_dir, 9.0, 70.0, 1.0, cfg.pick(0.5, 0.75), 2.6), 0.0)];
    sw.extend(bones::sword(cfg, tip_s, -bl_dir, 9.0, 70.0).into_iter().skip(2));
    let mut hops = Vec::new();
    let wl = jt.wrist[1.0];
    claws::hand(cfg, &mut hops, wl, (jt.hand[1.0] - jt.elbow[1.0]).unit(), v(0.0, -0.3, -1.0), 1.1, 24.0, 34.0, 0.9, 18.0);
    // head under a deep cowl
    let rh = jt.rh;
    let hc = jt.head;
    let ppp = |q: V3| hc + rh * (q * jt.hs);
    let ee = |q: V3, r: V3| Ellipsoid(ppp(q), r * jt.hs, rh);
    // the hood falling back in a draped tail
    ops.push(add(Cone(ppp(v(0.0, 0.9, 0.6)), ppp(v(0.0, 3.0, -1.4)), 1.7 * jt.hs, 0.8), 0.9));
    // hood skirts over the shoulders
    ops.push(add(Cone(ppp(v(0.0, 0.6, -1.4)), pc(v(0.0, 0.6, 2.4)), 1.9 * jt.hs, 2.6 * s), 0.8));
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(31.0)), h);
    ops.extend(sw);
    f.apply_ops(&ops);
    f.apply_each(&fd);
    f.apply_each(&hops);
    // the draped hood: a cloth shell with an irregular opening, a deep void, a skull's suggestion in it
    let hs = jt.hs;
    let h_out = ee(v(0.0, 0.3, 0.25), v(2.4, 2.65, 2.55));
    let (o1, o2, o3) = (
        ee(v(0.0, -2.5, -0.6), v(1.6, 1.75, 2.0)),
        ee(v(0.4, -2.6, -1.7), v(1.25, 1.5, 1.15)),
        ee(v(-0.55, -2.4, 0.75), v(0.85, 1.3, 0.85)),
    );
    let (lo, hi) = h_out.bbox();
    f.add(Func(move |p: V3| h_out.at(p).max(-o1.at(p).min(o2.at(p)).min(o3.at(p))), lo, hi), 0.3);
    f.add(ee(v(0.1, -1.75, 1.55), v(1.75, 0.95, 0.7)), 0.5); // the brow of the hood sagging over the opening
    f.sub(ee(v(0.0, -1.3, -0.45), v(1.55, 1.7, 1.9)), 0.35); // the void
    let fw = rh * v(0.0, -1.0, 0.0);
    let (yaw, pitch) = (fw[0].atan2(-fw[1]).to_degrees(), -fw[2].clamp(-1.0, 1.0).asin().to_degrees());
    let scc = 0.5 * hs;
    let skc = ppp(v(0.0, -0.15, -0.35));
    f.apply_each(&parts::small_skull(cfg, skc, yaw, pitch, 0.0, scc, true, None));
    let ls = Local { c: skc, r: rot(pitch, 0.0, yaw), s: scc };
    for sx in [-1.0, 1.0] {
        f.add(Sphere(ls.p(v(sx * 0.72, -1.75, -0.3)), cfg.r_feature(0.36)), 0.05); // burning eyes deep in the orbits
        // a lick of flame off each
        f.add(Cone(ls.p(v(sx * 0.72, -1.95, -0.1)), ls.p(v(sx * 0.85, -2.0, 0.9)), cfg.r_feature(0.3), cfg.tip(0.08)), 0.06);
    }
    for (j, sx) in [-1.0, -0.4, 0.3, 0.9].into_iter().enumerate() {
        // cloth folds running from the crown down the back
        f.apply_ops(&bones::bezier_tube(
            ppp(v(sx * 0.9, -0.9, 2.35)),
            ppp(v(sx * 2.0, 1.4, 2.0)),
            ppp(v(sx * 1.9, 2.8, -1.2 - 0.3 * j as f64)),
            cfg.r_feature(0.42),
            cfg.r_feature(0.3),
            9,
            0.35,
        ));
    }
    for sx in [-1.0, 1.0] {
        // folds gathered at the cheeks of the hood
        f.apply_ops(&bones::bezier_tube(
            ppp(v(sx * 1.85, -1.6, 0.9)),
            ppp(v(sx * 2.25, -1.2, -0.6)),
            ppp(v(sx * 1.9, -1.0, -2.4)),
            cfg.r_feature(0.4),
            cfg.r_feature(0.32),
            7,
            0.3,
        ));
    }
    // ragged mantle over rusted pauldrons, a mail band over the chest, tattered sleeves
    for sx in [-1.0, 1.0] {
        let sh = jt.sh[sx];
        for rr in 0..3 {
            // three overlapping lames, the lowest smallest
            let d = v(sx * 1.0, 0.0, 1.1 - 0.45 * rr as f64).unit();
            let (u, vv, w) = frame(d, UP);
            let c = sh + d * 1.0 + v(sx * 0.25 * rr as f64, 0.0, -0.75 * rr as f64);
            f.add(Ellipsoid(c, v(1.95 - 0.2 * rr as f64, 1.85 - 0.2 * rr as f64, 0.62), M3([u, vv, w])), 0.08);
            // raised rim
            f.add(Ellipsoid(c + d * 0.45, v(1.6 - 0.2 * rr as f64, 1.5 - 0.2 * rr as f64, 0.25), M3([u, vv, w])), 0.15);
            for t in 0..4 {
                // rivets along the lower edge
                let ang = (-60.0 + 40.0 * t as f64).to_radians();
                let q = c + (u * ang.cos() + vv * ang.sin()) * (1.6 - 0.2 * rr as f64) * 0.85 + w * 0.35;
                f.add(Sphere(q, cfg.r_feature(0.24)), 0.04);
            }
        }
        let top = sh + v(sx * 1.0, 0.0, 1.1).unit() * 1.65;
        for _ in 0..2 {
            // dents
            f.sub(Sphere(top + rng.normal3(0.0, 0.6).zip(v(1.0, 1.0, 0.4), |a, b| a * b) + v(0.0, 0.0, 0.75), 0.45), 0.15);
        }
        for _ in 0..9 {
            // rust pitting
            f.sub(
                Sphere(
                    top + rng.normal3(0.0, 0.9).zip(v(1.0, 1.0, 0.5), |a, b| a * b) + v(0.0, 0.0, 0.55),
                    rng.uniform(0.14, 0.2),
                ),
                0.03,
            );
        }
        // a bite out of the rim
        f.sub(Cuboid(top + v(sx * 1.4, -1.2, -0.6), v(0.35, 0.5, 0.9), 0.05, rot(0.0, 0.0, 30.0)), 0.05);
        for j in 0..3 {
            let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
            let q = wr - (wr - el) * 0.2 + v(0.0, 0.3 * (j as f64 - 1.0), -0.2);
            f.apply_ops(&bones::bezier_tube(
                q,
                q + v(0.1 * sx, 0.3, -1.4),
                q + v(0.2 * sx, 0.8, -2.6 - 0.4 * j as f64),
                cfg.r_feature(0.4),
                cfg.r_feature(0.3),
                6,
                0.1,
            ));
        }
    }
    for j in 0..14 {
        // mantle tatters
        let a = (-170.0 + 340.0 * j as f64 / 13.0).to_radians();
        let q = pc(v(3.0 * a.sin(), 1.2 * a.cos() + 0.6, 2.8));
        let d = (jt.rc * v(a.sin() * 0.3, a.cos() * 0.3 + 0.3, -1.0)).unit();
        f.add(Cone(q, q + d * rng.uniform(2.6, 4.6), cfg.r_feature(0.55), cfg.r_feature(0.32)), 0.25);
    }
    for rr in 0..12 {
        // mail hauberk: staggered rings of domed links over the chest and belly
        let cz = pc(v(0.0, 0.2, 1.4 - 0.46 * rr as f64));
        for j in 0..30 {
            let ang = 2.0 * PI * (j as f64 + 0.5 * (rr % 2) as f64) / 30.0;
            let dr = (jt.rc * v(ang.sin(), -ang.cos(), 0.0)).unit();
            let Some(q) = f.surface_point(cz, dr, 5.0) else { continue };
            if dr.dot(v(0.0, 1.0, 0.0)) > 0.55 {
                continue;
            }
            f.add(Sphere(q - dr * 0.16, cfg.r_feature(0.3)), 0.04);
        }
    }
    // notches in the sword blade
    for j in 0..3 {
        let q = h_r + bl_dir * (4.0 + 2.2 * j as f64);
        f.sub(Sphere(q + bl_dir.cross(v(1.0, 0.0, 0.0)).unit() * 0.55, 0.25), 0.03);
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(hc, v(0.0, 0.0, 1.0), 5.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?;
    // barrow floor: a broken grave slab, bones
    let sc = v(-6.6, -5.8, zz(0.45));
    let rs = rot(0.0, 0.0, 35.0);
    // crack carved cross
    let mut gops = vec![
        add(Cuboid(sc, v(1.8, 3.0, 0.45), 0.15, rs), 0.0),
        sub(Cone(sc + rs * v(-2.0, 0.6, 0.5), sc + rs * v(2.0, -0.4, 0.5), 0.2, 0.2), 0.04),
        add(Cuboid(sc + rs * v(0.0, 1.0, 0.5), v(0.2, 1.1, 0.12), 0.05, rs), 0.04),
        add(Cuboid(sc + rs * v(0.0, 1.5, 0.5), v(0.8, 0.2, 0.12), 0.05, rs), 0.04),
    ];
    // the barrow mound rising behind, kerbed with standing stones
    let mc = v(0.0, 8.4, zz(-0.9));
    gops.push(add(Ellipsoid(mc, v(7.2, 3.0, 2.1), M3::ID), 0.0));
    for j in 0..6 {
        // kerb stones along its foot, weathered and leaning
        let a = (-70.0 + 140.0 * j as f64 / 5.0).to_radians();
        let q = mc + v(7.4 * a.sin(), -3.2 * a.cos(), 0.9);
        let hgt = 0.5 + 0.35 * rng.unit();
        gops.push(add(
            Ellipsoid(
                q + v(0.0, 0.0, hgt * 0.4),
                v(0.85, 0.55, hgt + 0.2),
                rot(rng.uniform(-12.0, 12.0), rng.uniform(-12.0, 12.0), a.to_degrees()),
            ),
            0.25,
        ));
    }
    for _ in 0..10 {
        // turf tufts and stones on the mound
        let mut q = mc + v(rng.uniform(-5.5, 5.5), rng.uniform(-1.2, 2.0), 0.0);
        q[2] = zz(-0.9) + 2.1 * (1.0 - (q[0] / 7.2).powi(2) - ((q[1] - mc[1]) / 3.0).powi(2)).max(0.0).sqrt() - 0.1;
        gops.push(add(Sphere(q, rng.uniform(0.35, 0.55)), 0.2));
    }
    // grave goods: a toppled urn spilling coins, a rusted helm, a broken dagger, a torc, a skull by the slab
    let uc = v(7.4, -2.4, zz(1.2));
    let ru = rot(0.0, 80.0, 20.0);
    // the dark mouth
    gops.push(add(Ellipsoid(uc, v(1.3, 1.3, 1.6), ru), 0.0));
    gops.push(add(Cone(uc + ru * v(0.0, 0.0, 1.2), uc + ru * v(0.0, 0.0, 2.2), 0.75, 0.95), 0.3));
    gops.push(sub(Cone(uc + ru * v(0.0, 0.0, 1.95), uc + ru * v(0.0, 0.0, 2.4), 0.2, cfg.pick(0.45, 0.3)), 0.1));
    gops.push(add(Ring(uc + ru * v(0.0, 0.0, 0.3), (ru * v(0.0, 0.0, 1.0)).unit(), 1.3, cfg.r_feature(0.3)), 0.1));
    for _ in 0..8 {
        let mut q = uc + ru * v(0.0, 0.0, 2.6) + v(rng.uniform(-1.6, 0.6), rng.uniform(-1.8, 0.4), 0.0);
        q[2] = zz(-0.3);
        gops.push(add(Cone(q, q + v(0.0, 0.0, 0.75), 0.55, 0.55), 0.05)); // coins, seated in the floor
    }
    let hm = v(-8.2, 1.8, zz(0.9));
    gops.push(add(Ellipsoid(hm, v(1.5, 1.7, 1.3), rot(70.0, 0.0, 30.0)), 0.0));
    gops.push(sub(Ellipsoid(hm + v(1.1, -0.9, -1.4), v(0.8, 1.0, 0.7), rot(70.0, 0.0, 30.0)), 0.05));
    gops.push(add(Cuboid(hm + v(-0.5, -1.0, 0.4), v(0.36, 0.32, 0.9), 0.08, rot(20.0, 0.0, 30.0)), 0.08));
    gops.push(sub(Sphere(hm + v(-0.9, 0.6, 1.0), 0.4), 0.05));
    let dg = v(2.6, -9.4, zz(0.3));
    gops.push(add(Cuboid(dg, v(0.5, 1.7, 0.25), 0.1, rot(0.0, 0.0, -25.0)), 0.0));
    gops.push(add(Cuboid(dg + rot(0.0, 0.0, -25.0) * v(0.0, 1.9, 0.05), v(1.2, 0.25, 0.3), 0.1, rot(0.0, 0.0, -25.0)), 0.05));
    gops.push(add(
        Cone(dg + rot(0.0, 0.0, -25.0) * v(0.0, 2.1, 0.05), dg + rot(0.0, 0.0, -25.0) * v(0.0, 3.5, 0.05), 0.35, 0.3),
        0.05,
    ));
    gops.push(add(Ring(v(4.4, -5.6, zz(0.2)), UP, 0.95, 0.25), 0.05));
    gops.extend(parts::small_skull(cfg, v(-4.2, -8.6, zz(1.0)), -30.0, 20.0, 0.0, 0.5, false, None));
    gops.extend(bones::bone(cfg, v(6.0, -7.4, zz(0.4)), v(8.4, -5.0, zz(0.4)), 0.38, 0.65));
    gops.extend(bones::bone(cfg, v(-9.4, -2.0, zz(0.4)), v(-7.0, -1.0, zz(0.4)), 0.36, 0.6));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
