//! Myconid Sprout (#1068), Small, 25 mm base: the gardener's child has a bed of its own. It has planted an adventurer's
//! boot and waters it from a borrowed tankard, tongue out, hoping for an adventurer; so far a toadstool has come up through
//! the toe. A spoon and a skeleton's hand are planted in the same row, and the other boot lies ready.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, frame, interp, linspace, rot, v, Pair, M3, UP, V3};
use crate::kits::common::top_of;
use crate::kits::fungi::{bell_cap, bracket, fingers, toadstool, veil};
use crate::kits::fungus;
use crate::kits::monster::num::{one_piece, FieldExt};
use crate::kits::undead::spline;
use crate::noise::crust;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Displace, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

/// Open vessel on the third axis of l, from 0 to `top`: outer radius r(height, azimuth), wall th, filled up to `fill`.
fn vessel(l: Local, r: impl Fn(f64, f64) -> f64 + Send + Sync + 'static, top: f64, th: f64, fill: f64) -> impl Prim {
    let f = move |p: V3| {
        let [x, y, z] = l.inv(p).0;
        let (rho, w) = (x.hypot(y), r(z.clamp(0.0, top), y.atan2(x)));
        let outer = smax(rho - w, (z - top).max(-z), 0.15);
        let hollow = smax(rho - w + th, fill - z, 0.2);
        smax(outer, -hollow, 0.15) * 0.92
    };
    let e = V3::splat(top.hypot(2.4));
    Func(f, l.c - e, l.c + e)
}

/// Ankle boot: heel at the origin of l, toe along its first axis, open at the top (5 mm). side: where the buckle is (-1, 1).
fn boot(cfg: &Cfg, l: Local, side: f64) -> Vec<Op> {
    let mut o = vec![
        add(l.ball(v(1.7, 0.0, 1.05), v(2.5, 1.3, 1.15)), 0.0),
        add(l.ball(v(3.2, 0.0, 0.95), v(1.35, 1.35, 1.0)), 0.4),
        add(l.cone(v(0.3, 0.0, 2.1), v(2.2, 0.0, 1.3), 1.35, 1.05), 0.5),
        add(l.cuboid(v(1.55, 0.0, 0.12), v(3.05, 1.4, 0.32), 0.25, M3::ID), 0.08), // sole
        add(l.cuboid(v(-0.55, 0.0, -0.2), v(1.0, 1.3, 0.45), 0.2, M3::ID), 0.05),
        // shaft, creased at the ankle
        add(vessel(l, |z, a| 1.6 + 0.07 * (z - 2.0) + 0.07 * (4.2 * z + a.cos()).sin(), 5.0, cfg.pick(0.7, 1.05), 3.6), 0.25),
        add(Ring(l.p(v(0.0, 0.0, 4.75)), l.r.0[2], 1.72, cfg.pick(0.32, 0.5)), 0.1), // rolled cuff
        add(Ring(l.p(v(0.0, 0.0, 2.5)), l.r.0[2], 1.58, cfg.pick(0.27, 0.42)), 0.06), // strap
        add(l.cuboid(v(0.0, 1.75 * side, 2.5), v(0.5, 0.35, 0.5), 0.12, M3::ID), 0.05), // buckle
    ];
    if !cfg.fdm {
        o.push(sub(l.cuboid(v(0.0, 2.1 * side, 2.5), v(0.26, 0.2, 0.26), 0.05, M3::ID), 0.03));
        for z in [3.1, 3.75, 4.3] {
            // laces
            o.push(add(l.cone(v(1.5, -0.75, z), v(1.62, 0.75, z + 0.15), 0.3, 0.3), 0.05));
        }
    }
    o
}

/// Hill of soil that something is planted in.
fn hill(o: &mut Vec<Op>, c: V3, r: V3, yaw: f64, rng: &mut Rng) {
    let m = rot(0.0, 0.0, yaw);
    let soil = crust(1069, 0.16, 0.0, 0.9);
    o.push(add(Displace(Ellipsoid(c, r, m), soil, 0.2), 0.25));
    for i in 0..7 {
        // crumbs at its foot
        let a = TAU * (i as f64 + rng.uniform(-0.3, 0.3)) / 7.0;
        let q = c + m * v(r[0] * a.cos(), r[1] * a.sin(), 0.0) * 0.93;
        let s = rng.uniform(0.42, 0.62);
        o.push(add(Ellipsoid(q + UP * 0.12, v(s * 1.2, s, s * 0.85), rot(0.0, 0.0, 70.0 * i as f64)), 0.1));
    }
}

/// A skeleton's hand reaching out of its hill at c, palm to the front.
fn bone_hand(cfg: &Cfg, o: &mut Vec<Op>, c: V3) {
    let l = Local { c, r: rot(6.0, -5.0, 12.0), s: 1.0 };
    let r = cfg.pick(0.34, 0.5);
    for x in [-0.45, 0.45] {
        o.push(add(l.cone(v(x, 0.0, -0.6), v(x * 0.9, 0.0, 1.9), r * 1.1, r * 1.1), 0.05));
    }
    o.push(add(l.ball(v(0.0, 0.0, 2.2), v(1.0, 0.55, 0.65)), 0.2));
    let hand: &[(f64, f64, f64)] = cfg.choose(
        &[(-52.0, 2.5, 0.95), (-21.0, 3.5, 0.57), (-3.0, 3.9, 0.19), (15.0, 3.6, -0.19), (34.0, 3.0, -0.57)],
        &[(-55.0, 2.6, 0.9), (-18.0, 3.6, 0.4), (8.0, 3.8, -0.1), (35.0, 3.2, -0.6)],
    );
    for &(a, len, x) in hand {
        let (s, k) = f64::to_radians(a).sin_cos();
        // three bones, bent forward a little more at every joint
        let at = |t: f64| l.p(v(-x + s * len * t, -0.75 * t * t, 2.3 + k * len * t));
        for (t0, t1) in [(0.05, 0.42), (0.42, 0.74), (0.74, 1.0)] {
            o.push(add(Cone(at(t0), at(t1), r, r * 0.92), 0.04));
            o.push(add(Sphere(at(t1), r * 1.22), 0.06));
        }
    }
}

/// A spoon with its handle in the soil at c, the hollow of its bowl to the front.
fn spoon(cfg: &Cfg, o: &mut Vec<Op>, c: V3) {
    let l = Local { c, r: rot(-4.0, 7.0, -16.0), s: 1.0 };
    let r = cfg.r_haft(0.45);
    o.push(add(l.cone(v(0.0, 0.0, -0.6), v(0.0, 0.0, 4.4), r * 1.1, r), 0.0));
    o.push(add(l.ball(v(0.0, 0.0, 5.9), v(1.3, cfg.pick(0.72, 0.9), 1.75)), 0.3));
    o.push(sub(l.ball(v(0.0, -0.85, 5.95), v(0.92, cfg.pick(0.75, 0.6), 1.35)), 0.1));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1070;
    let diam = 25.0;
    let (_, h, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let at = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let lumpy = crust(seed, 0.09, 0.0, 1.3);
    let w = r_top + 1.6;
    let mut f = Field::new(v(-w, -w, h - 0.7), v(w, w, h + 24.5), cfg.vox(0.135));
    let (bx, by) = (-1.2, 3.0); // the stalk stands here
    let fibres = {
        let lumpy = lumpy.clone();
        move |p: V3| {
            let a = (p[1] - by).atan2(p[0] - bx);
            let q = (13.0 * a + 0.8 * (0.7 * p[2]).sin() + 1.1 * (3.0 * a + 0.25 * p[2]).sin()).sin();
            0.15 * q.abs() * ((p[2] - h - 2.6) / 1.0).clamp(0.0, 1.0) + lumpy(p)
        }
    };

    // pot belly, neck and stub legs
    let mut o = vec![
        add(Displace(Ellipsoid(at(bx, by, 4.9), v(3.25, 3.05, 3.5), M3::ID), fibres.clone(), 0.3), 0.0),
        add(Displace(Cone(at(bx, by, 6.6), at(bx, by, 11.4), 2.75, 2.4), fibres, 0.3), 0.9),
    ];
    let shins =
        Pair([[at(bx - 1.7, by, 3.0), at(bx - 2.3, by - 0.7, 1.0)], [at(bx + 1.7, by, 3.0), at(bx + 2.2, by + 0.4, 1.0)]]);
    for s in [-1.0, 1.0] {
        let [hip, foot] = shins[s];
        o.push(add(Displace(Cone(hip, foot, 1.65, 1.45), lumpy.clone(), 0.12), 0.6));
        let m = rot(0.0, 0.0, 14.0 * s);
        o.push(add(Displace(Ellipsoid(foot + m * v(0.0, -0.7, -0.35), v(1.65, 2.2, 1.05), m), lumpy.clone(), 0.12), 0.5));
        for j in 0..7 {
            // root toes: long in front, short behind
            let a = PI * (-1.12 + 1.24 * j as f64 / 6.0) + rng.uniform(-0.07, 0.07);
            let d = m * v(a.cos(), a.sin(), 0.0);
            let g = (foot + m * v(0.0, -0.7, 0.0)).with_z(h);
            let len = 2.75 + 0.75 * (-a.sin()).max(0.0);
            o.push(add(
                Tube::new(
                    &[g + d * 1.1 + UP * 0.8, g + d * (len - 0.7) + UP * 0.45, g + d * len + UP * 0.1],
                    &[0.66, 0.55, cfg.r_feature(0.38)],
                    false,
                ),
                0.25,
            ));
        }
    }
    // rag of the egg skin it hatched from, still round its hips; brackets on its back
    o.push(add(veil(at(bx, by, 4.9), 3.1, 0.95, 2.5, cfg.pick(0.75, 1.2), seed + 3, 0.0), 0.3));
    for (x, z, r) in [(-0.9, 8.6, 1.25), (0.8, 7.3, 1.45), (-1.0, 6.0, 1.1)] {
        o.extend(bracket(at(bx + x, by + 2.4, z), v(x * 0.2, 1.0, 0.1), r, cfg.pick(0.48, 0.66)));
    }
    f.apply_ops(&o);

    // face, turned to the boot: big eyes, raised brows, the tongue out in the corner of the mouth
    let front = |deg: f64, z: f64| {
        let a = f64::to_radians(20.0 + deg);
        let d = v(a.sin(), -a.cos(), 0.0);
        f.surface_point(at(bx, by, z), d, 5.0).map(|p| (p, d)).expect("no stalk under the face")
    };
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let (e, d) = front(s * 27.0, 9.35);
        o.push(sub(Sphere(e, 0.98), 0.12));
        o.push(add(Sphere(e - d * 0.22, 0.84), 0.0));
        let look = (d + v(0.42, -0.1, -0.36)).unit();
        o.push(sub(Sphere(e - d * 0.22 + look * 0.86, cfg.pick(0.3, 0.36)), 0.04));
        let brow = [(9.0, 10.55), (26.0, 10.95), (44.0, 10.6)].map(|(a, z)| front(s * a, z)).map(|(p, d)| p + d * 0.05);
        o.push(add(Tube::new(&brow, &[0.34, 0.42, 0.32], false), 0.15));
    }
    let mouth = linspace(-17.0, 17.0, 7).map(|a| front(a, 7.75 + 0.0016 * a * a).0).collect::<Vec<_>>();
    o.push(sub(Tube::new(&mouth, &[0.16, 0.26, 0.32, 0.34, 0.32, 0.26, 0.16], false), 0.06));
    let (t, d) = front(9.0, 7.6);
    let across = UP.cross(d);
    o.push(add(Ellipsoid(t + d * 0.2 - UP * 0.1, v(0.55, 0.62, 0.42), M3([across, -d, UP])), 0.1));

    // cap, too big for it, pushed back off the face
    let (cc, m, s) = (at(bx, by + 0.2, 11.1), rot(-17.0, -7.0, 0.0), 0.72);
    o.push(add(bell_cap(cc, m, s, [-3.4, 3.0], seed, cfg.pick(18.0, 12.0), cfg.pick(0.62, 1.05)), 0.15));
    o.push(add(Cone(at(bx, by, 10.6), cc + m * v(0.0, 0.0, 2.7), 2.4, 2.5), 0.4));
    f.apply_ops(&o);
    let crown = cc + m * v(0.0, 0.0, 3.3);
    let mut o = Vec::new();
    for (ring, (t, n, size)) in [(1.4, 11, 0.5), (1.08, 9, 0.66), (0.74, 7, 0.62), (0.42, 5, 0.5)].into_iter().enumerate() {
        // scabs
        for j in 0..n {
            let a = TAU * (j as f64 + rng.uniform(-0.28, 0.28)) / n as f64 + 0.7 * ring as f64;
            let t = f64::to_radians(f64::to_degrees(t) + rng.uniform(-5.0, 5.0));
            let r = size * rng.uniform(0.8, 1.25);
            let Some(p) = f.surface_point(crown, m * v(t.sin() * a.cos(), t.sin() * a.sin(), t.cos()), 9.0) else {
                continue;
            };
            let nr = f.grad(p, 0.4).unit();
            let (a, b, c) = frame(nr, UP);
            o.push(add(Ellipsoid(p + nr * 0.03, v(r, r * rng.uniform(0.65, 0.95), 0.3 * r + 0.14), M3([a, b, c])), 0.08));
        }
    }

    // the bed: boot, spoon and hand in a row along the front
    let toe = v(-0.894, -0.447, 0.0);
    let l = Local { c: at(5.7, -5.7, 0.55), r: M3([toe, UP.cross(toe), UP]), s: 1.0 };
    o.extend(boot(cfg, l, 1.0));
    hill(&mut o, at(3.9, -6.6, 0.0), v(4.6, 2.7, 1.25), 26.6, &mut rng);
    fungus::toadstool(cfg, l.p(v(3.1, 0.0, 1.75)), l.r * v(0.4, 0.0, 1.0).unit(), 1.25, 2.3, 5, &mut o);
    for a in [20.0_f64, 95.0, 165.0, 240.0, 310.0] {
        // flaps of the burst toe round its stem
        let (s, c) = a.to_radians().sin_cos();
        o.push(add(l.cone(v(3.1 + 0.6 * c, 0.6 * s, 1.75), v(3.15 + 1.05 * c, 1.05 * s, 2.25), 0.4, cfg.r_feature(0.3)), 0.1));
    }
    let (s_at, h_at) = (at(-8.5, -3.4, 0.7), at(-4.9, -7.7, 0.7));
    hill(&mut o, s_at.with_z(h), v(1.9, 1.8, 1.1), 0.0, &mut rng);
    hill(&mut o, h_at.with_z(h), v(2.1, 1.8, 1.1), 20.0, &mut rng);
    spoon(cfg, &mut o, s_at);
    bone_hand(cfg, &mut o, h_at);
    // the other boot, on its side
    let toe = v(-0.94, -0.35, 0.0).unit();
    let l = Local { c: at(7.6, 6.0, 1.35), r: M3([toe, -UP, UP.cross(toe)]), s: 1.0 };
    o.extend(boot(cfg, l, -1.0));

    // tankard: its mouth over the boot, water running out over the lowest point of the lip
    let d = v(0.53, -0.80, -0.28).unit();
    let mug = basis(d, v(0.833, 0.552, 0.0)); // axes: down, to the sprout's left, out of the mouth
    let (r, len) = (1.45, 3.4);
    let t = Local { c: at(4.65, -4.1, 9.3) - d * (len / 2.0), r: mug, s: 1.0 };
    let stave = cfg.pick(0.09, 0.0);
    let side = move |z: f64, a: f64| r + 0.12 - 0.05 * z - stave * (1.0 - (4.5 * a).sin().abs().min(0.5) * 2.0);
    o.push(add(vessel(t, side, len, cfg.pick(0.62, 0.95), 1.5), 0.0));
    for z in [0.65, 2.75] {
        // hoops
        o.push(add(Ring(t.p(v(0.0, 0.0, z)), mug.0[2], r, cfg.pick(0.24, 0.36)), 0.04));
    }
    let grip = [[-1.35, 0.6], [-2.5, 0.75], [-2.75, 1.6], [-2.45, 2.55], [-1.35, 2.7]].map(|[x, z]| t.p(v(x, 0.0, z)));
    let grip = spline(&grip, 4);
    o.push(add(Tube::new(&grip, &vec![cfg.r_haft(0.45); grip.len()], false), 0.12));
    let lip = t.p(v(r - 0.25, 0.0, len));
    let pool = at(5.7, -5.7, 4.2); // on the soil in the boot
    let fall = spline(
        &[
            t.p(v(0.75, 0.0, 1.8)),
            t.p(v(0.8, 0.0, 2.8)),
            lip + d * 0.3,
            v(lip[0] * 0.4 + pool[0] * 0.6, lip[1] * 0.4 + pool[1] * 0.6, h + 6.3),
            pool,
        ],
        5,
    );
    let wide =
        linspace(0.0, 1.0, fall.len()).map(|t| interp(t, &[0.0, 0.5, 0.75, 1.0], &[0.6, 0.72, 0.58, 0.72])).collect::<Vec<_>>();
    o.push(add(Tube::new(&fall, &wide, false), 0.1));
    for i in 0..6 {
        // splash
        let (s, c) = (TAU * i as f64 / 6.0 + 0.4).sin_cos();
        o.push(add(Sphere(pool + v(0.75 * c, 0.75 * s, 0.15), 0.38), 0.15));
    }

    // arms: the left hand on the side of the tankard, the right one under it
    let on = |deg: f64, z: f64, out: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        t.p(v((r + out) * c, (r + out) * s, z))
    };
    let palms = Pair([(on(-22.0, 1.15, 0.65), -22.0), (on(88.0, 1.25, 0.65), 88.0)]);
    let arms = Pair([
        [at(-3.4, 1.6, 6.9), at(-3.5, -0.8, 5.4), at(-0.9, -2.3, 5.3), on(-22.0, 0.7, 1.5)],
        [at(1.0, 2.2, 7.0), at(3.7, 1.7, 6.4), at(5.3, 0.0, 7.0), on(88.0, 0.6, 1.4)],
    ]);
    for s in [-1.0, 1.0] {
        let line = spline(&arms[s], 5);
        let rad = linspace(0.0, 1.0, line.len())
            .map(|t| interp(t, &[0.0, 0.35, 0.7, 1.0], &[1.25, 1.0, 0.92, 0.8]))
            .collect::<Vec<_>>();
        o.push(add(Displace(Tube::new(&line, &rad, false), lumpy.clone(), 0.1), 0.5));
        let (palm, deg) = palms[s];
        let (a, b, c) = frame(palm - on(deg, 1.2, 0.0), mug.0[2]);
        o.push(add(Ellipsoid(palm, v(1.15, 1.35, 0.72), M3([a, b, c])), 0.35));
        // three fingers round one side, the thumb round the other
        let way = s; // left: over the top, right: round the front
        let mut hand = Vec::new();
        for z in [0.35, 1.3, 2.25] {
            hand.push([10.0, 34.0, 56.0].map(|a| on(deg + way * a, z, if a < 30.0 { 0.5 } else { 0.38 })).to_vec());
        }
        hand.push([-8.0, -26.0, -42.0].map(|a| on(deg + way * a, 1.45 + 0.55 * s, 0.4)).to_vec());
        fingers(&mut o, &hand, cfg.pick(0.52, 0.6), cfg.pick(0.44, 0.54), 0.15);
    }

    // ground behind it: toadstools and puffballs
    for (x, y, hh, r, lean) in [
        (-5.6, 8.3, 4.6, 1.7, (-0.5, 0.4)),
        (-2.2, 9.8, 3.1, 1.35, (0.0, 0.5)),
        (-8.4, 5.6, 2.8, 1.25, (-0.5, 0.1)),
        (2.4, 9.6, 2.3, 1.1, (0.2, 0.3)),
    ] {
        o.extend(toadstool(cfg, x, y, h, hh, r * cfg.pick(1.0, 1.2), lean));
    }
    for (x, y, r) in [(-9.6, 1.6, 1.15), (-8.0, 2.6, 0.75), (4.9, 9.0, 0.85)] {
        let c = at(x, y, r * 0.6);
        o.push(add(Displace(Sphere(c, r), lumpy.clone(), 0.12), 0.2));
        o.push(add(Sphere(c + UP * r * 0.95, r * 0.36), 0.2));
    }
    f.apply_ops(&o);
    f.floor(h - 0.6);
    // nothing low reaches past the top of the base
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.15) - ((p[2] - h - 1.0) / 3.0).clamp(0.0, 1.0)));
    f.fill_voids();
    let head_top = top_of(&f) - h;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(one_piece(&base + &f.to_solid()?)?, &[("head_top", head_top)])
}
