//! Fire Elemental (new monster, #661), Large, 50 mm base. A towering figure of living flame: the lower
//! body is a twisting column of fire that flares out over the ground into a ring of licking flames,
//! narrows at the waist and swells into a broad chest and shoulders. Flame streaks run up the whole
//! body in twisting tongues. The head is a skull-like mask of fire with hollow ember eyes, a gaping
//! mouth and a mane of long flame tongues streaming back and up. The right arm is raised, cradling a
//! fireball in an open, clawed hand of flame; the left arm swings forward and out, its fingers
//! trailing off into tongues of fire. Flames peel off the shoulders and the back. Base: cracked,
//! scorched flagstone with glowing embers. Engraved HP 102 (SRD 5.1 Fire Elemental).
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::parts_over;
use crate::kits::elemental::{blade_ops, groove_cutter, rock, tube_ops, Vortex};
use crate::kits::pose::Sides;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, cuts, rod, Cone, Displace, Ellipsoid, Field, Sphere};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 63;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let (_, h, _) = base_dims(DIAM);
    let hs = cfg.vox(0.146);
    let g = h + 0.1;
    let radius = move |z: f64| {
        let t = z - g;
        3.6 + 6.4 * (-t / 2.4).exp() + 2.6 * ((t - 8.0) / 10.0).clamp(0.0, 1.0).powf(1.5)
    };
    let axis = move |z: f64| {
        let t = ((z - g) / 20.0).clamp(0.0, 1.0);
        (0.9 * (t * 2.4).sin(), 0.6 * t)
    };
    let nz = Noise3::new(1.8, SEED);
    // stretched upward: flickering streaks
    let noise = move |p: V3| nz.at(v(p[0], p[1], p[2] * 0.35));
    // flutes fade into the chest
    let amp = move |_: f64, z: f64| 0.16 * ((g + 24.0 - z) / 7.0).clamp(0.0, 1.0);
    let column = Vortex {
        z: (g - 0.8, g + 24.0),
        radius,
        axis,
        lobes: 8.0,
        amp,
        twist: 0.22,
        noise: noise.clone(),
        namp: 0.35,
        rmax: 11.5,
        lip: 0.55,
    };
    let mut ops = vec![add(column, 0.0)];

    // chest and shoulders
    ops.push(add(Displace(Ellipsoid(v(0.4, 0.6, g + 22.5), v(6.6, 4.8, 5.8), rot(-8.0, 0.0, 0.0)), noise.clone(), 0.45), 2.2));
    ops.push(add(Displace(Ellipsoid(v(0.2, -0.6, g + 27.6), v(8.2, 5.0, 3.8), rot(-10.0, 0.0, 0.0)), noise, 0.4), 1.8));
    let sh = Sides(v(-7.6, -0.6, g + 28.4), v(7.8, 0.2, g + 27.8));
    for (_, c) in sh.both() {
        ops.push(add(Ellipsoid(c, v(3.2, 3.0, 2.8), M3::ID), 1.4));
    }
    // neck
    ops.push(add(Cone(v(0.2, -0.8, g + 29.0), v(0.4, -1.8, g + 32.0), 2.6, 2.2), 1.2));

    // head: a flame-skull mask, looking a little up
    let hc = v(0.4, -2.6, g + 34.4);
    let h_r = rot(10.0, 0.0, 0.0);
    ops.push(add(Ellipsoid(hc, v(3.3, 3.5, 3.9), h_r), 1.0));
    // jaw
    ops.push(add(Ellipsoid(hc + v(0.0, -1.4, -2.6), v(2.5, 2.2, 1.6), h_r), 0.8));
    // brow
    ops.push(add(Ellipsoid(hc + v(0.0, -2.4, 1.2), v(3.2, 1.3, 1.0), h_r), 0.6));

    // right arm raised, open hand cradling a fireball
    let ar = [sh[-1.0] + v(-0.8, 0.0, 0.4), v(-12.0, -1.6, g + 27.0), v(-15.0, -3.6, g + 32.0), v(-15.0, -5.0, g + 36.0)];
    ops.extend(tube_ops(&ar, 2.6, 1.9, 6, 0.9, 1.0));
    let hand_r = v(-14.8, -5.4, g + 37.0);
    ops.push(add(Ellipsoid(hand_r, v(2.0, 1.8, 1.0), rot(-10.0, 0.0, 0.0)), 0.7));
    let ball = hand_r + v(0.2, -0.4, 4.0);
    ops.push(add(Sphere(ball, 3.1), 0.6));
    // fingers curled up round the ball
    for a in linspace(0.0, TAU, 6).take(5) {
        let b = hand_r + v(2.0 * (a + 0.3).cos(), 2.0 * (a + 0.3).sin(), 0.6);
        let tip = ball + v((a + 0.3).cos(), (a + 0.3).sin(), -0.2).unit() * 2.9;
        ops.push(add(Cone(b, tip, 0.75, cfg.r_haft(0.5)), 0.3));
    }

    // left arm forward and out, fingers trailing into flame
    let al = [sh[1.0] + v(0.8, 0.0, 0.3), v(12.8, -2.4, g + 24.5), v(15.0, -7.5, g + 22.0), v(15.6, -11.0, g + 21.5)];
    ops.extend(tube_ops(&al, 2.5, 1.8, 6, 0.9, 1.0));
    let hand_l = v(15.8, -12.6, g + 21.6);
    ops.push(add(Ellipsoid(hand_l, v(1.9, 1.6, 1.0), rot(0.0, -20.0, 0.0)), 0.7));
    for (i, sx) in [-1.2, -0.4, 0.4, 1.2].into_iter().enumerate() {
        let root = hand_l + v(sx, -1.0, 0.0);
        let d = v(sx * 0.25, -0.6, 0.9 + 0.1 * i as f64);
        let sway = v(sx * 0.4, 0.3, 0.3);
        ops.extend(blade_ops(cfg, root, d, 3.8 + 0.5 * (i % 2) as f64, 0.75, sway, v(0.0, -1.0, 0.2), 0.25, 5, 0.3));
    }
    let mut f = Field::from_ops(&ops, hs, 3.0);

    // the smooth upper body broken up: ridged, upward-stretched flame noise over the arms, the
    // shoulders and the chest (faded out over the face), so they read as licking flame, not anatomy
    let to_line = |p: V3, pts: &[V3]| {
        let to = |w: &[V3]| {
            let ab = w[1] - w[0];
            (p - w[0] - ab * ((p - w[0]).dot(ab) / ab.dot(ab)).clamp(0.0, 1.0)).len()
        };
        pts.windows(2).map(to).fold(1e9, f64::min)
    };
    let nr = Noise3::new(1.3, SEED + 21);
    let depth = fp(0.55, 0.45);
    f.ripple(1.0, |p| {
        let arms = (1.0 - (to_line(p, &ar).min(to_line(p, &al)) - 2.2) / 1.6).clamp(0.0, 1.0);
        let chest = ((p[2] - (g + 18.0)) / 4.0).clamp(0.0, 1.0);
        let face = (((p - hc).len() - 4.2) / 1.5).clamp(0.0, 1.0);
        -depth * arms.max(chest) * face * (0.5 - nr.at(v(p[0], p[1], p[2] * 0.3)).abs())
    });

    // face: hollow ember eyes, gaping mouth
    for sx in [-1.0, 1.0] {
        let e = hc + h_r * v(sx * 1.35, -3.0, 0.4);
        f.sub(Ellipsoid(e, v(0.95, 1.3, 0.85), h_r), 0.3);
        // ember, fused to the back of the socket
        f.add(Sphere(e + h_r * v(0.0, 1.0, 0.0), 0.62), 0.25);
    }
    f.sub(Ellipsoid(hc + h_r * v(0.0, -3.4, -2.2), v(1.5, 1.5, 1.2), h_r), 0.4);

    // fireball swirl grooves
    for j in 0..3 {
        let a0 = j as f64 * 2.0 * PI / 3.0;
        let pts = linspace(0.0, 2.4, 6)
            .map(|t: f64| ball + v((a0 + t).cos(), (a0 + t).sin(), 0.9 * (t - 1.2)).unit() * 3.15)
            .collect::<Vec<_>>();
        f.apply_each(&cuts(tube_ops(&pts, fp(0.35, 0.45), fp(0.3, 0.45), 5, 0.1, 1.0)));
    }

    // flames: blade-section tongues, flat face outward, merging at their roots
    let mut rng = Rng::new(SEED);
    let radial = |q: V3, c: V3| {
        let vs = v(q[0] - c[0], q[1] - c[1], 0.0);
        if vs.len() > 0.001 {
            vs.unit()
        } else {
            v(0.0, -1.0, 0.0)
        }
    };
    // (root, direction, length, half-width, sway, face)
    let mut flames = Vec::new();
    // mane: three rows from brow to nape, sweeping back; the nape row runs down into the back flames
    // four rows, layered in depth and swept hard back: the front row rises off the brow, the rows
    // behind lie lower and longer, and the nape row runs down into the flames on the back
    for (row, (ry, rz, ns, ln, back)) in
        [(-1.8, 3.0, 5, 5.6, 1.0), (0.2, 3.3, 6, 7.4, 1.6), (2.2, 2.0, 6, 8.2, 2.3), (3.4, -0.6, 5, 7.6, 3.0)]
            .into_iter()
            .enumerate()
    {
        for i in 0..ns {
            let a = (-75.0 + 150.0 * i as f64 / (ns as f64 - 1.0)).to_radians();
            let root = hc + h_r * v(2.9 * a.sin(), ry + 0.4 * a.cos(), rz - 0.8 * (1.0 - a.cos()));
            let d = v(0.55 * a.sin(), back + 0.3 * rng.unit(), 1.0 - 0.3 * row as f64).unit();
            let sw = v(0.9 * a.sin() + rng.uniform(-0.5, 0.5), 0.8, 0.0);
            flames.push((
                root,
                d,
                ln + 1.4 * a.cos() + rng.uniform(-0.6, 0.6),
                1.3,
                sw,
                radial(root, v(hc[0], hc[1], 0.0)) + v(0.0, 0.0, 0.3),
            ));
        }
    }
    // shoulders
    for (sx, c) in sh.both() {
        for j in 0..4 {
            let root = c + v(sx * (0.4 + 0.6 * j as f64), 0.6 + 0.9 * j as f64, 1.5 - 0.2 * j as f64);
            flames.push((root, v(sx * 0.4, 0.45, 1.0), 5.2 - 0.6 * j as f64, 1.35, v(sx * 0.8, 0.4, 0.0), v(sx * 1.0, 0.3, 0.0)));
        }
    }
    // back
    for j in 0..7 {
        let root = v(-4.2 + 1.4 * j as f64, 4.4, g + 21.0 + 1.2 * (j % 2) as f64);
        flames.push((
            root,
            v(0.15 * (j as f64 - 3.0), 0.8, 1.0),
            6.4 + rng.uniform(-0.8, 0.8),
            1.45,
            v(0.4 * (j as f64 - 3.0), 0.0, 0.0),
            v(0.0, 1.0, 0.2),
        ));
    }
    // sheets licking up over the upper chest and round the neck
    for j in 0..9 {
        let a = (-160.0 + 40.0 * j as f64 + rng.uniform(-8.0, 8.0)).to_radians();
        let z = g + 22.0 + 2.0 * (j % 3) as f64;
        let q = f.surface_point(v(0.4, 0.4, z), v(a.cos(), a.sin(), 0.0), 12.0);
        if let Some(q) = q {
            let o = v(a.cos(), a.sin(), 0.0);
            flames.push((q - o * 0.7, o * 0.2 + UP, 3.8 + rng.uniform(-0.4, 1.0), 1.3, v(-a.sin() * 0.7, a.cos() * 0.7, 0.0), o));
        }
    }
    // flame sheets rising over the chest and belly
    for j in 0..13 {
        let a = (-170.0 + 27.7 * j as f64 + rng.uniform(-6.0, 6.0)).to_radians();
        let z = g + 16.5 + 2.6 * (j % 4) as f64;
        let q = f.surface_point(v(0.4, 0.4, z), v(a.cos(), a.sin(), 0.0), 12.0);
        if let Some(q) = q {
            let o = v(a.cos(), a.sin(), 0.0);
            flames.push((
                q - o * 0.6,
                o * 0.35 + UP,
                4.6 + rng.uniform(-0.6, 1.0),
                1.5,
                v(-a.sin() * 0.8, a.cos() * 0.8, 0.0),
                o,
            ));
        }
    }
    // ragged flames streaming off the arms
    for (arm, lift) in [(ar, v(0.0, 0.6, 1.0)), (al, v(0.2, 0.7, 1.0))] {
        let cpts = arm.iter().copied().map(|p2| p2).collect::<Vec<_>>();
        for j in 0..9 {
            let t = 0.08 + 0.1 * j as f64;
            let i0 = ((t * (cpts.len() as f64 - 1.0)) as usize).min(cpts.len() - 2);
            let q0 = cpts[i0] + (cpts[i0 + 1] - cpts[i0]) * (t * (cpts.len() as f64 - 1.0) - i0 as f64);
            let d = (lift + V3(std::array::from_fn(|_| rng.uniform(-0.25, 0.25)))).unit();
            let root = q0 + d * 1.2;
            flames.push((
                root - d * 0.5,
                d,
                3.4 + rng.uniform(0.0, 1.8),
                1.15,
                v(rng.uniform(-0.6, 0.6), 0.5, 0.0),
                d.cross(cpts[i0 + 1] - cpts[i0]).unit(),
            ));
        }
    }
    // tongues licking up the column
    for j in 0..14 {
        let a = j as f64 * 2.0 * PI / 14.0 + 0.2;
        let z = g + 3.0 + 3.5 * (j % 3) as f64;
        let rr = radius(z);
        let (cx, cy) = axis(z);
        let o = v(a.cos(), a.sin(), 0.0);
        let root = v(cx, cy, z) + o * (rr - 0.7);
        flames.push((root, o * 0.45 + UP, 5.4 + rng.uniform(-1.0, 1.0), 1.4, v(-a.sin() * 0.9, a.cos() * 0.9, 0.0), o));
    }
    // ring of flames round the foot of the column
    for j in 0..13 {
        let a = j as f64 * 2.0 * PI / 13.0;
        let o = v(a.cos(), a.sin(), 0.0);
        let root = v(8.8 * a.cos(), 8.8 * a.sin(), g + 0.3);
        flames.push((root, o * 0.15 + UP, 4.8 + 1.8 * (j % 2) as f64, 1.45, v(-a.sin() * 0.8, a.cos() * 0.8, 0.0), o));
    }
    for (root, d, ln, w, sw, face) in flames.iter().copied() {
        f.apply_each(&blade_ops(cfg, root, d, ln, w * 1.9, sw, face, 0.6, 5, 0.3));
    }
    f.floor(h - 0.6);
    let m_body = f.to_solid()?;

    // ground: embers, a charred log, scorch cracks
    let mut gops = Vec::new();
    for (i, (x, y)) in
        [(-15.0, -11.0), (-12.0, -15.5), (14.0, 14.0), (18.0, 6.0), (-18.0, 4.0), (5.0, -19.0), (-8.0, 18.0), (11.0, -17.5)]
            .into_iter()
            .enumerate()
    {
        gops.push(add(rock(v(x, y, h + 0.1), v(0.9, 0.8, 0.6), M3::ID, SEED + 70 + i as u64, 0.2, 0.7), 0.15));
    }
    // charred log
    gops.extend(tube_ops(&[v(-19.0, 9.0, h + 0.8), v(-14.5, 14.0, h + 0.9), v(-10.0, 17.5, h + 0.8)], 1.2, 1.0, 6, 0.2, 1.0));
    // a larger burning patch where the log has caught: a bed of embers with flames licking up off it
    let bp = v(-13.0, 13.5, h);
    let nb = Noise3::new(0.8, SEED + 13);
    let bed = Ellipsoid(bp + v(0.0, 0.0, -0.1), v(5.0, 3.4, 0.9), rot(0.0, 0.0, -40.0));
    gops.push(add(Displace(bed, move |p: V3| 0.3 * nb.at(p), 0.3), 0.5));
    let mut rngp = Rng::new(SEED + 31);
    for j in 0..9 {
        let a = TAU * j as f64 / 9.0 + rngp.uniform(-0.2, 0.2);
        let rr = rngp.uniform(0.6, 3.2);
        let root = bp + rot(0.0, 0.0, 40.0) * v(rr * a.cos() * 1.3, rr * a.sin(), 0.4);
        let o = v(a.cos(), a.sin(), 0.0);
        gops.extend(blade_ops(
            cfg,
            root,
            o * 0.25 + UP,
            2.6 + rngp.uniform(0.0, 2.2),
            0.95,
            v(-o[1] * 0.6, o[0] * 0.6, 0.0),
            o,
            0.4,
            5,
            0.42,
        ));
    }
    let pn = Noise3::new(1.6, SEED + 5);
    let puddle = move |p: V3| 0.2 * pn.at(v(p[0] * 2.0, p[1] * 2.0, p[2]));
    // a sword half melted: blade slumping into a puddle of metal, crossguard and grip intact
    let (s0, s1) = (v(7.0, 15.5, h + 0.75), v(16.0, 11.0, h + 0.6));
    let sd = (s1 - s0).unit();
    let s_r = M3([sd, UP.cross(sd), UP]);
    // blade, bedded into the ground
    gops.push(add(Ellipsoid(s0 + sd * 3.6 - v(0.0, 0.0, 0.4), v(3.8, 0.75, fp(0.6, 0.75)), s_r), 0.2));
    // melt puddle
    gops.push(add(Displace(Ellipsoid(s0 + sd * 7.6 - v(0.0, 0.0, 0.5), v(2.0, 1.6, 0.9), s_r), puddle.clone(), 0.2), 0.6));
    // crossguard
    gops.push(add(rod(s0 - UP.cross(sd) * 1.8, s0 + UP.cross(sd) * 1.8, cfg.r_haft(0.5)), 0.15));
    // grip
    gops.push(add(rod(s0, s0 - sd * 2.6, cfg.r_haft(0.55)), 0.1));
    // pommel
    gops.push(add(Sphere(s0 - sd * 2.9, 0.75), 0.1));
    // a helm sagging as it melts, its rim run out into a puddle
    let hm = v(-15.5, -8.5, h + 0.3);
    gops.push(add(Ellipsoid(hm + v(0.0, 0.0, 0.6), v(2.6, 2.4, 2.2), rot(0.0, 18.0, 0.0)), 0.3));
    gops.push(add(Displace(Ellipsoid(hm + v(2.4, 0.6, -0.6), v(2.6, 2.0, 0.9), M3::ID), puddle, 0.2), 0.7));
    // nose guard
    gops.push(add(Ellipsoid(hm + v(-0.6, -2.1, 0.9), v(1.6, 0.6, 0.5), rot(0.0, 0.0, -10.0)), 0.3));
    // scorch: a crust of char flakes baked onto the flagstones
    let sn = Noise3::new(0.9, SEED + 9);
    for (x, y, rx, ry, rz) in
        [(-9.0, 17.0, 4.0, 2.4, 30.0), (17.5, -3.0, 3.2, 2.2, -60.0), (-18.5, -1.5, 2.6, 1.8, 80.0), (4.0, -17.5, 3.4, 2.0, 10.0)]
    {
        let sn = sn.clone();
        gops.push(add(
            Displace(Ellipsoid(v(x, y, h - 0.3), v(rx, ry, 0.85), rot(0.0, 0.0, rz)), move |p: V3| 0.25 * sn.at(p).abs(), 0.25),
            0.4,
        ));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    // eye slit of the helm
    ground.sub(Ellipsoid(hm + v(0.3, -1.9, 1.2), v(1.4, 0.7, 0.4), M3::ID), 0.1);
    // char checks across the log
    for i in 0..6 {
        let t = 0.15 + 0.14 * i as f64;
        let q = v(-19.0 + 9.0 * t, 9.0 + 8.5 * t, h + 2.0);
        ground.sub(rod(q + v(-0.7, 0.5, 0.0), q + v(0.7, -0.5, 0.0), 0.25), 0.05);
    }
    ground.floor(h - 0.7);
    let base = textured_base(DIAM, Style::Flagstone, SEED, cfg)?;
    let mut cops = Vec::new();
    for a in linspace(0.5, TAU + 0.5, 6).take(5) {
        let p0 = v(11.0 * a.cos(), 11.0 * a.sin(), h + 0.25);
        let p1 = v(20.5 * (a + 0.25).cos(), 20.5 * (a + 0.25).sin(), h + 0.25);
        cops.push((p0, p1, 0.5, 0.25));
    }
    let m = Manifold::batch_union(&[base.difference(&groove_cutter(&cops)), ground.to_solid()?, m_body]);
    // without the slivers the crack cutter can leave on the flagstones, and flecks that the noise cut off
    figure(parts_over(m, 0.5), &[])
}
