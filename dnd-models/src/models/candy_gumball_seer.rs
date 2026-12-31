//! Gumball Seer, Medium, 25 mm base: a coin-worked oracle who has stood at the crossroads longer than the road has. A goblin
//! wanted its fortune without paying and has its arm stuck up the chute. The Seer has it by the ear, holds up the gumball
//! that rolled out, and puts out its tongue: a slip of paper that says it saw this coming.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::candy::{cane, frosting, glaze, marshmallow, sprinkles};
use crate::kits::goblin::{head_ears, Mood};
use crate::kits::limbs::{limb, limb_swell, FlatCone};
use crate::kits::person::open_hand;
use crate::kits::sculpt::*;
use crate::noise::{bubbles, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, rod, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Func, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 4824;

/// What the parts share: the height of the base top, the frames of the machine's front and of its globe.
struct Seer<'a> {
    cfg: &'a Cfg,
    h: f64,
    /// Front of the machine: x across, y into it, z up; the origin at its foot.
    front: Local,
    globe: Local,
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let s = Seer {
        cfg,
        h,
        front: Local::new(v(0.3, -2.9, h), rot(-5.0, 0.0, 0.0), 1.0),
        globe: Local::new(v(-0.5, 0.2, h + 21.0), rot(0.0, 0.0, -14.0) * rot(12.0, 0.0, 0.0) * rot(0.0, -7.0, 0.0), 1.0),
    };
    let mut o = Vec::new();
    s.robe(&mut o);
    s.machine(&mut o);
    s.shawl(&mut o);
    s.head(&mut o);
    s.arms(&mut o);
    s.goblin(&mut o);
    s.ground(&mut o, r_top);
    Ok(finish(cfg, DIAM, 0.092, cfg.pick(0.02, 0.07), &o)?.into())
}

impl Seer<'_> {
    fn a(&self, x: f64, y: f64, z: f64) -> V3 {
        v(x, y, self.h + z)
    }

    fn profile(&self, rows: &[[f64; 5]]) -> Profile {
        Profile(rows.iter().map(|r| [r[0] + self.h, r[1], r[2], r[3], r[4]]).collect())
    }

    // ------------------------------------------------------------ robe and shawl
    /// Robe in heavy folds, drawn up in front over the foot of the machine.
    fn robe(&self, o: &mut Vec<Op>) {
        let h = self.h;
        let body = self.profile(&[
            [0.0, 6.0, 5.7, 0.2, 3.3],
            [4.0, 5.2, 4.9, 0.1, 3.1],
            [8.0, 4.4, 4.0, 0.0, 2.8],
            [12.0, 3.9, 3.3, -0.1, 2.2],
            [15.0, 3.3, 2.9, -0.2, 1.6],
            [17.0, 2.5, 2.4, -0.3, 1.2],
        ]);
        let (lo, hi) = body.bbox(1.0);
        let wide = Noise3::new(3.6, SEED + 1);
        let bead = self.cfg.pick(0.22, 0.32);
        let f = move |p: V3| {
            let (a, q, r) = body.polar(p[0], p[1], p[2]);
            let down = step(13.0, 0.0, p[2] - h);
            let wave = (12.0 * a + 1.6 * wide.at(v(p[0], p[1], 0.35 * p[2])) + 0.6 * (2.0 * a).sin()).sin();
            let fold = (0.12 + 0.46 * down) * (1.0 - 1.7 * (0.5 - 0.5 * wave).powi(2));
            // homespun: soft dents and, low down, the creases of years on the road
            let worn = 0.07 * wide.at(p * 2.6) + 0.09 * down * (1.0 - wide.at(p * 1.4).abs() / 0.09).max(0.0);
            let hem = h + 0.35 + 2.6 * step(1.25, 0.35, a.abs()) + 0.22 * wave;
            let edge = bead * bump(p[2] - hem - 0.4, 0.55);
            smax((q - r - fold - edge + worn) * 0.78, hem - p[2], 0.35)
        };
        o.push(add(Func(f, v(lo[0], lo[1], h), hi), 0.0));
    }

    /// Outline of the shawl.
    fn wrap(&self) -> Profile {
        self.profile(&[
            [5.0, 6.3, 6.1, 0.0, 2.9],
            [9.0, 5.9, 5.3, 0.0, 2.6],
            [12.0, 5.5, 4.5, -0.1, 2.1],
            [14.4, 4.7, 3.8, -0.2, 1.6],
            [16.0, 3.4, 3.1, -0.3, 1.2],
            [17.0, 2.6, 2.6, -0.35, 1.0],
        ])
    }

    /// Shawl with a long point down the back: a border, stars, a fringe, and rolled edges down the front.
    fn shawl(&self, o: &mut Vec<Op>) {
        let (cfg, h) = (self.cfg, self.h);
        let body = self.wrap();
        let fold = |a: f64, z: f64| (0.10 + 0.26 * step(16.0, 8.0, z)) * (9.0 * a + 0.8 * (3.0 * a).sin()).sin();
        // lower edge at an angle from the front
        let hem = |a: f64| 10.4 - 5.4 * ((a.abs() - 1.1).max(0.0) / (PI - 1.1)).powf(1.35);
        let (lo, hi) = body.bbox(1.2);
        let (wall, deep) = (cfg.pick(0.95, 1.2), cfg.pick(0.16, 0.0));
        let shape = body.clone();
        let f = move |p: V3| {
            let (a, q, r) = shape.polar(p[0], p[1], p[2]);
            let z = p[2] - h;
            let up = z - hem(a);
            // border of two cords, stars of raised thread above it
            let mut thread = deep * (bump(up - 0.45, 0.4) + bump(up - 1.75, 0.35));
            let (row, col) = ((up - 3.4) / 2.6, a * 14.0 / TAU);
            let n = row.round();
            let (u, w) = ((col + 0.5 * n.rem_euclid(2.0)).rem_euclid(1.0) - 0.5, row - n);
            let (x, y) = (u * TAU / 14.0 * q, w * 2.6);
            let (s, t) = (x.hypot(y), y.atan2(x));
            let star = 0.62 + 0.26 * (5.0 * t).cos();
            thread += 1.2 * deep * step(star + 0.12, star - 0.12, s) * step(-0.5, 0.0, n + 0.1);
            // the small zigzag between the cords
            let zig = ((a * 34.0 / PI).rem_euclid(2.0) - 1.0).abs() - 0.5;
            thread += 0.9 * deep * bump(up - 1.1 - 0.5 * zig, 0.22);
            let out = (q - r - fold(a, z) - thread) * 0.8;
            let open = (0.66 + 0.012 * (16.5 - z).powi(2).min(16.0) - a.abs()) * q;
            let mut d = smax(smax(out, -up, 0.3), open, 0.35);
            // hollow behind the edge
            d = smax(d, -smax(q - (r + fold(a, z) - wall), up - 1.1, 0.4), 0.2);
            d.max(z - 17.2) * 0.95
        };
        o.push(add(Func(f, v(lo[0], lo[1], h + 4.0), hi), 0.12));
        // fringe: a knot and a tassel that swings a little
        let n = cfg.choose(27, 17);
        let mut rng = Rng::new(SEED + 3);
        for t in linspace(-1.0, 1.0, n) {
            let a = PI + t * (PI - 0.86);
            let a = if a > PI { a - TAU } else { a };
            let z = h + hem(a);
            let (c, d) = body.ray(a.to_degrees(), z);
            let [rx, ry, ..] = body.at(z);
            let r = 1.0 / (a.sin() / rx).hypot(a.cos() / ry);
            let p = c + d * (r + fold(a, z - h) - 0.4) + UP * 0.12;
            let sway = v(rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25), 0.0);
            o.push(add(Sphere(p, cfg.pick(0.46, 0.62)), 0.08));
            o.push(add(Cone(p, p - UP * rng.uniform(1.25, 1.7) + d * 0.1 + sway, cfg.pick(0.3, 0.52), cfg.pick(0.42, 0.56)), 0.05));
        }
        // rolled edges down the front
        for s in [-1.0, 1.0] {
            let edge: Vec<V3> = [16.4, 15.0, 13.4, 11.8, 10.5]
                .iter()
                .map(|&z: &f64| {
                    let a = s * (0.72 + 0.012 * (16.5 - z).powi(2).min(16.0));
                    let (c, d) = body.ray(a.to_degrees(), h + z);
                    let [rx, ry, ..] = body.at(h + z);
                    c + d * (1.0 / (a.sin() / rx).hypot(a.cos() / ry) + fold(a, z) - 0.05)
                })
                .collect();
            o.push(add(vine(&edge, &[0.42, 0.5, 0.52, 0.5, 0.46]), 0.15));
        }
    }

    // ------------------------------------------------------------ the machine
    /// The cast front: foot, coin plate with slot and key, the chute with its flap pushed up.
    fn machine(&self, o: &mut Vec<Op>) {
        let (cfg, k) = (self.cfg, &self.front);
        // sand-cast iron, its enamel chipped
        let (cast, chips) = (Noise3::new(0.7, SEED + 11), bubbles(1.9, cfg.pick(0.35, 0.0), (0.3, 0.7), SEED + 12));
        let iron = move |p: V3| 0.03 * cast.at(p) + 0.12 * (4.0 * chips(p)).min(1.0);
        o.push(add(Displace(k.cuboid([0.0, 1.3, 7.2], [2.35, 1.3, 7.0], 0.35), iron, 0.05), 0.1));
        // stepped foot on two ball-and-claw feet
        o.push(add(k.cuboid([0.0, 1.0, 1.9], [2.9, 1.7, 0.5], 0.25), 0.08));
        o.push(add(k.cuboid([0.0, 1.0, 1.15], [3.3, 2.1, 0.55], 0.25), 0.08));
        for s in [-1.0, 1.0] {
            o.push(add(k.sphere([2.7 * s, -0.8, 0.75], 0.85), 0.1));
            for x in [-0.5, 0.0, 0.5] {
                o.push(add(k.vine(&[[2.7 * s + 0.7 * x, -0.6, 1.6], [2.7 * s + 1.1 * x, -1.6, 1.15], [2.7 * s + x, -1.65, 0.4]], &[cfg.pick(0.3, 0.42), cfg.pick(0.24, 0.42)]), 0.08));
            }
            // robe drawn back like a curtain
            o.push(add(k.vine(&[[2.5 * s, 0.3, 13.6], [2.6 * s, -0.1, 9.0], [2.9 * s, 0.0, 5.4], [3.7 * s, 0.3, 2.7]], &[0.45, 0.55, 0.6, 0.55]), 0.25));
        }
        // coin plate
        o.push(add(k.cuboid([0.0, -0.1, 11.3], [1.95, 0.5, 2.3], 0.2), 0.05));
        for (x, z) in [(-1.55, 9.4), (1.55, 9.4), (-1.55, 13.2), (1.55, 13.2)] {
            o.push(add(k.sphere([x, -0.6, z], cfg.pick(0.26, 0.36)), 0.04));
        }
        o.push(add(k.disc([0.0, -0.4, 10.9], [0.0, -0.95, 10.9], 1.42, 1.3, 0.12), 0.04));
        o.push(add(Ring(k.p(0.0, -0.95, 10.9), k.dir(0.0, 1.0, 0.0), 1.16, cfg.pick(0.16, 0.24)), 0.04));
        let turn = 0.5_f64;
        let (sn, cs) = turn.sin_cos();
        o.push(add(k.cone([0.0, -0.8, 10.9], [0.0, -1.7, 10.9], 0.5, 0.42), 0.08));
        o.push(add(FlatCone::new(k.p(-0.95 * cs, -1.65, 10.9 - 0.95 * sn), k.p(0.95 * cs, -1.65, 10.9 + 0.95 * sn), 0.46, 0.46, cfg.pick(0.5, 0.8), k.dir(-sn, 0.0, cs)).rounded(0.18), 0.08));
        // coin slot in a raised lip
        o.push(add(k.cuboid([0.0, -0.65, 12.85], [0.95, 0.3, cfg.pick(0.5, 0.62)], 0.15), 0.05));
        o.push(sub(k.cuboid([0.0, -1.0, 12.85], [0.62, cfg.pick(0.5, 0.3), cfg.pick(0.13, 0.18)], 0.03), 0.03));

        // chute: a hood with a rolled lip, the hollow, the flap up on the arm
        o.push(add(k.cuboid([0.0, -0.8, 6.3], [1.95, 1.7, 1.75], 0.4), 0.15));
        o.push(add(k.disc([0.0, -0.8, 6.2], [0.0, -2.75, 6.2], 1.75, cfg.pick(1.9, 2.05), 0.2), 0.15));
        let mouth = cfg.pick(1.42, 1.15);
        o.push(sub(k.ell([0.0, -2.9, 6.2], [mouth, 2.2, mouth]), 0.1));
        o.push(add(FlatCone::new(k.p(0.0, -2.5, 7.8), k.p(0.0, -4.0, 8.35), 1.35, 1.25, cfg.pick(0.68, 1.08), k.dir(1.0, 0.0, 0.0)).rounded(0.15), 0.08));
        o.push(add(k.cone([-1.5, -2.45, 7.85], [1.5, -2.45, 7.85], cfg.pick(0.36, 0.52), cfg.pick(0.36, 0.52)), 0.06));
        if !cfg.fdm {
            for s in [-1.0, 1.0] {
                // scrollwork beside the chute and on the foot
                o.push(add(k.vine(&[[1.5 * s, -0.05, 3.9], [0.5 * s, -0.1, 3.5], [0.3 * s, -0.1, 2.9], [0.8 * s, -0.1, 2.75], [0.95 * s, -0.1, 3.1]], &[0.24, 0.2, 0.16]), 0.05));
            }
        }
    }

    // ------------------------------------------------------------ the head
    /// Globe of gumballs in a brass cage: two are its eyes, one its nose; the mouth is a slot that pays out fortunes.
    fn head(&self, o: &mut Vec<Op>) {
        let (cfg, k) = (self.cfg, &self.globe);
        const R: f64 = 4.45;
        // collar
        let neck = self.a(-0.3, 1.2, 16.0);
        o.push(add(Cone(neck, k.p(0.0, 0.0, -4.6), 2.5, 2.7), 0.2));
        o.push(add(Ring(k.p(0.0, 0.0, -5.3), k.dir(0.0, 0.0, 1.0), 2.75, 0.5), 0.1));
        o.push(add(k.disc([0.0, 0.0, -4.9], [0.0, 0.0, -3.6], 2.9, 3.6, 0.15), 0.1));
        o.push(add(Ring(k.p(0.0, 0.0, -3.7), k.dir(0.0, 0.0, 1.0), 3.55, 0.5), 0.08));
        for i in 0..cfg.choose(16, 10) {
            let (s, c) = (TAU * i as f64 / cfg.choose(16, 10) as f64).sin_cos();
            o.push(add(k.sphere([3.4 * c, 3.4 * s, -4.4], cfg.pick(0.27, 0.4)), 0.04));
        }

        // the gumballs, no two sizes next to each other
        o.push(add(k.sphere([0.0; 3], R), 0.0));
        let eyes = [-1.0, 1.0].map(|s| v(0.41 * s, -1.0, 0.16).unit());
        let nose = v(0.0, -1.0, -0.16).unit();
        let mouth = v(0.0, -1.0, -0.52).unit();
        let mut rng = Rng::new(SEED + 5);
        let mut balls: Vec<(V3, f64)> = Vec::new();
        for i in 0..12000 {
            let u = rng.normal3(0.0, 1.0).unit();
            let r = if i < 4000 { rng.uniform(0.98, 1.14) } else { rng.uniform(0.72, 0.92) };
            let near = |d: V3, a: f64| (u - d).len() * R < a;
            if u[2] > 0.72 || u[2] < -0.8 || eyes.iter().any(|&e| near(e, 1.4 + 0.6 * r)) || near(nose, 0.9 + 0.7 * r) || near(mouth, 1.2 + 0.7 * r) {
                continue;
            }
            if balls.iter().all(|(w, q)| (u - *w).len() * R > 0.79 * (q + r)) {
                balls.push((u, r));
            }
        }
        // their glaze is chipped and crazed; a few have been cracked open against one another, and are hollow
        let skin = glaze(SEED, cfg.pick(0.13, 0.0));
        for (i, (u, r)) in balls.iter().enumerate() {
            let c = k.at(*u * R);
            let own = skin.clone();
            o.push(add(Displace(Sphere(c, *r), move |p: V3| own(p + c * 2.3), 0.05), 0.03));
            if !cfg.fdm && i % 11 == 6 {
                let n = (k.r * *u + UP * 0.3).unit();
                let m = basis(n, v(0.3, 0.2, 1.0));
                let crack: Vec<V3> = [(-0.8, 0.1), (-0.4, -0.12), (0.0, 0.1), (0.35, -0.08), (0.75, 0.12)].iter().map(|&(x, y)| c + (m.0[0] * x + m.0[1] * y + n * (1.0_f64 - x * x).max(0.1).sqrt()) * *r).collect();
                o.push(sub(Tube::new(&crack, &[0.1, 0.15, 0.17, 0.15, 0.1], false), 0.04));
                o.push(sub(Sphere(c + n * (1.02 * r), 0.3 * r), 0.04));
            }
        }

        // eyes turned down to the thief, under brass lids
        let look = k.r.inv((self.a(-5.5, -8.0, 9.5) - k.c).unit());
        for (e, s) in eyes.into_iter().zip([-1.0, 1.0]) {
            let c = e * 4.55;
            o.push(add(Sphere(k.at(c), 1.62), 0.03));
            let g = (e + look * 0.55).unit();
            let pupil = k.at(c + g * 1.62);
            o.push(sub(Ellipsoid(pupil, v(0.66, 0.66, 0.4), basis(k.r * g, UP)), 0.05));
            o.push(add(Sphere(k.at(c + g * 1.3), 0.3), 0.03));
            // lid: the upper part of a slightly larger shell, lower on one side
            let m = basis(e, v(0.16 * s, 0.0, 1.0));
            let low = if s < 0.0 { 0.35 } else { 0.62 };
            let (r1, frame) = (cfg.pick(1.9, 1.98), *k);
            let lid = move |p: V3| {
                let q = m.inv(frame.local(p) - c);
                smax(q.len() - r1, low - q[1], 0.12)
            };
            let b = V3::splat(2.1);
            o.push(add(Func(lid, k.at(c) - b, k.at(c) + b), 0.05));
            let brow = [[-1.7, 1.15 - 0.2 * s, 0.9], [-0.7, 2.25, 1.1], [0.7, 2.3, 1.0], [1.8, 1.2 + 0.2 * s, 0.5]].map(|q| k.at(c + m * V3(q)));
            o.push(add(vine(&brow, &[cfg.pick(0.3, 0.42), cfg.pick(0.48, 0.5), cfg.pick(0.3, 0.42)]), 0.1));
        }
        o.push(add(Sphere(k.at(nose * 5.2), 1.12), 0.04));

        // mouth: a brass letterbox, the fortune put out like a tongue
        let m = basis(mouth, v(0.0, 0.0, 1.0));
        let l = Local::new(k.at(mouth * 4.9), k.r * m, 1.0);
        o.push(add(l.cuboid([0.0, 0.0, 0.0], [1.95, 1.0, 0.75], 0.3), 0.06));
        o.push(sub(l.cuboid([0.0, 0.0, 0.9], [1.35, 0.42, 0.6], 0.12), 0.06));
        let slip = [[0.0, 0.0, 0.0], [0.0, 0.0, 1.5], [0.0, -0.7, 2.7], [0.0, -2.0, 3.2], [0.0, -3.2, 3.5], [0.0, -4.0, 4.2], [0.0, -3.8, 5.1], [0.0, -3.1, 5.2]].map(|q| l.at(V3(q)));
        self.ribbon(o, &spline(&slip, 4), l.r.0[0], 1.05, !cfg.fdm);

        // cage
        for t in [-52.0_f64, 52.0, 128.0, -128.0].map(f64::to_radians) {
            let d = v(t.sin(), -t.cos(), 0.0);
            let hoop: Vec<V3> = linspace(-0.82, 0.95, 15).map(|a: f64| k.at((d * a.cos() + UP * a.sin()) * 5.5)).collect();
            o.push(add(Tube::new(&hoop, &[cfg.pick(0.44, 0.55); 15], false), 0.06));
        }

        self.lid(o);
    }

    /// Strip of paper along a line, `half` wide to each side, with lines of writing.
    fn ribbon(&self, o: &mut Vec<Op>, line: &[V3], side: V3, half: f64, written: bool) {
        let t = self.cfg.pick(0.62, 1.08);
        for (i, w) in line.windows(2).enumerate() {
            let d = (w[1] - w[0]).unit();
            let n = d.cross(side).unit();
            // square ends: a box for each piece
            let half_len = (w[1] - w[0]).len() * 0.5 + 0.12;
            o.push(add(Cuboid((w[0] + w[1]) * 0.5, v(half, t * 0.5, half_len), 0.1, M3([side, d.cross(side), d])), 0.06));
            if written && i > 6 && i % 2 == 0 {
                let c = w[0] + n * (t * 0.5);
                let e = half * if i % 4 == 0 { 0.7 } else { 0.45 };
                o.push(sub(Cone(c - side * (half * 0.7), c + side * e, 0.12, 0.12), 0.02));
            }
        }
    }

    /// Brass lid with a crescent on it, a kerchief hung with coins wound round it and knotted behind.
    fn lid(&self, o: &mut Vec<Op>) {
        let (cfg, k) = (self.cfg, &self.globe);
        o.push(add(k.ell([0.0, 0.0, 4.2], [3.7, 3.7, 1.75]), 0.1));
        for i in 0..cfg.choose(12, 8) {
            let (s, c) = (TAU * i as f64 / cfg.choose(12, 8) as f64).sin_cos();
            // gadroons
            o.push(add(k.vine(&[[3.1 * c, 3.1 * s, 5.0], [2.0 * c, 2.0 * s, 5.68], [1.0 * c, 1.0 * s, 5.95]], &[cfg.pick(0.42, 0.55), 0.3]), 0.12));
        }
        o.push(add(k.disc([0.0, 0.0, 5.7], [0.0, 0.0, 6.4], 1.15, 0.9, 0.15), 0.08));
        o.push(add(k.sphere([0.0, 0.0, 7.0], 0.85), 0.08));
        o.push(add(k.cone([0.0, 0.0, 7.4], [0.0, 0.0, 8.3], 0.5, 0.45), 0.08));
        let moon: Vec<[f64; 3]> = linspace(-1.05 * PI, 0.05 * PI, 11).map(|a: f64| [1.15 * a.cos(), 0.0, 9.35 + 1.15 * a.sin()]).collect();
        o.push(add(k.vine(&moon, &[cfg.pick(0.24, 0.45), 0.5, 0.62, 0.5, cfg.pick(0.24, 0.45)]), 0.06));

        // kerchief: three twisted folds round the brim, lower over the brow's corners
        let ring = |a: f64, r: f64, z: f64| k.p(r * a.sin(), -r * a.cos(), z + 0.25 * (2.0 * a).cos());
        for i in 0..3 {
            let (r, z, ph) = [(4.35, 3.15, 0.0), (4.35, 3.85, 1.9), (3.95, 4.5, 3.8)][i];
            let line: Vec<V3> = linspace(0.0, TAU, 49).map(|a| ring(a, r, z + 0.16 * (3.0 * a + ph).sin())).collect();
            let radii: Vec<f64> = linspace(0.0, TAU, 49).map(|a| 0.56 + 0.07 * (5.0 * a + ph).sin()).collect();
            o.push(add(Tube::new(&line, &radii, false), 0.1));
        }
        let n = cfg.choose(9, 5);
        for a in linspace(-1.25, 1.25, n) {
            // coins sewn to it over the forehead
            let (p, d) = (ring(a, 4.95, 3.2), k.dir(a.sin(), -a.cos(), 0.1));
            o.push(add(disc(p - d * 0.25, p + d * cfg.pick(0.22, 0.4), cfg.pick(0.56, 0.72), cfg.pick(0.52, 0.68), 0.1), 0.05));
        }
        // knot and two tails, blown to its left
        let q = ring(2.55, 4.8, 3.5);
        o.push(add(Ellipsoid(q, v(0.95, 0.8, 0.85), k.r), 0.15));
        for (dx, dz, w) in [(1.0, -4.6, 0.95), (2.7, -3.2, 0.8)] {
            let pts = [q, q + v(0.35 * dx, 1.0, -0.6), q + v(0.7 * dx, 1.0, 0.55 * dz), q + v(dx, 1.5, dz)];
            let line = spline(&pts, 4);
            for (i, p) in line.windows(2).enumerate() {
                let u = i as f64 / (line.len() - 1) as f64;
                let side = v(0.9, -0.3, 0.3 * (4.0 * u).sin());
                let r = |u: f64| w * (0.5 + 0.6 * u);
                o.push(add(FlatCone::new(p[0], p[1], r(u), r(u + 0.1), cfg.pick(0.62, 0.95), side).rounded(0.2), 0.1));
            }
        }
    }

    // ------------------------------------------------------------ the arms
    /// Upper arm of telescoping tubes, elbow with a wing nut, forearm of two rods and a piston.
    fn arm(&self, [sh, el, wr]: [V3; 3], o: &mut Vec<Op>) {
        let cfg = self.cfg;
        let d = (el - sh).unit();
        o.push(add(Sphere(sh, 1.35), 0.12));
        o.push(add(Ring(sh + d * 1.05, d, 0.85, 0.3), 0.06));
        o.push(add(disc(sh, sh.lerp(el, 0.62), 0.95, 0.95, 0.1), 0.05));
        o.push(add(Ring(sh.lerp(el, 0.6), d, 0.85, 0.26), 0.05));
        o.push(add(rod(sh, el, 0.68), 0.05));
        o.push(add(Sphere(el, 1.08), 0.06));
        let e = (wr - el).unit();
        let hinge = d.cross(e).unit();
        o.push(add(disc(el - hinge * 1.25, el + hinge * 1.25, 0.62, 0.62, 0.12), 0.05));
        for s in [-1.0, 1.0] {
            let off = hinge * (0.46 * s);
            o.push(add(rod(el + off, wr + off * 0.8, cfg.pick(0.46, 0.55)), 0.03));
        }
        o.push(add(disc(el + e * 0.8, el.lerp(wr, 0.55), 0.82, 0.82, 0.12), 0.05));
        o.push(add(Ring(el.lerp(wr, 0.55), e, 0.7, 0.24), 0.05));
        o.push(add(disc(wr - e * 0.9, wr - e * 0.3, 0.75, 1.0, 0.12), 0.05));
        o.push(add(Sphere(wr, 0.82), 0.06));
    }

    /// Finger of rods between ball knuckles.
    fn finger(&self, pts: &[V3], o: &mut Vec<Op>) {
        let r = self.cfg.pick(0.36, 0.52);
        for w in pts.windows(2) {
            o.push(add(Cone(w[0], w[1], r, r * 0.92), 0.03));
        }
        o.extend(pts[..pts.len() - 1].iter().map(|p| add(Sphere(*p, r * 1.28), 0.04)));
    }

    fn arms(&self, o: &mut Vec<Op>) {
        let cfg = self.cfg;
        // left: the gumball that rolled out, held up on five fingertips
        let left = [self.a(4.3, 1.0, 14.0), self.a(8.6, -0.8, 12.2), self.a(8.0, -4.4, 16.0)];
        self.arm(left, o);
        let up = v(-0.1, -0.3, 1.0).unit();
        let palm = left[2] + up * 0.9;
        o.push(add(Ellipsoid(palm, v(1.0, 1.0, 0.6), basis(up, v(0.0, 1.0, 0.0))), 0.15));
        let ball = palm + up * 2.75;
        let m = basis(up, v(0.0, 1.0, 0.0));
        o.push(add(Displace(Sphere(ball, 1.75), glaze(SEED + 13, cfg.pick(0.12, 0.0)), 0.05), 0.04));
        // its reading: an eye engraved on it
        let eye = Local::new(ball + v(-0.25, -0.95, 0.12).unit() * 1.66, basis(v(-0.25, -0.95, 0.12), UP), 1.0);
        o.push(sub(eye.ell([0.0, 0.0, 0.0], [1.0, 0.58, 0.32]), 0.06));
        o.push(add(eye.sphere([0.0, 0.0, -0.2], 0.42), 0.04));
        for i in 0..cfg.choose(5, 4) {
            let (s, c) = (TAU * i as f64 / cfg.choose(5, 4) as f64 + PI / 2.0).sin_cos(); // a gap in front
            let e = m * v(c, s, 0.0);
            self.finger(&[palm + e * 0.75, palm + e * 1.95 + up * 1.0, ball + e * 1.75 - up * 0.45, ball + e * 1.6 + up * 0.5], o);
        }
        // the cane, hung over that arm
        let (x, y) = (7.3, -2.2);
        let hook = [self.a(x + 0.6, y - 0.3, 0.3), self.a(x + 0.3, y - 0.1, 6.5), self.a(x, y, 12.6), self.a(x - 0.1, y + 0.5, 14.4), self.a(x - 0.2, y + 2.0, 15.0), self.a(x - 0.2, y + 3.5, 14.2), self.a(x - 0.1, y + 3.9, 12.6)];
        o.push(cane(cfg, &hook, 0.72));

        // right: the thief's ear between finger and thumb
        let tip = self.ear();
        let wr = tip + v(-1.5, 2.1, 2.7);
        let sh = self.a(-4.8, 1.0, 14.0);
        let (el, wr) = two_bone(sh, wr, 4.8, 4.8, v(-1.0, 0.3, -0.7));
        self.arm([sh, el, wr], o);
        let d = (tip - wr).unit();
        let m = basis(d, v(-0.3, 1.0, 0.6));
        let palm = wr + d * 0.95;
        o.push(add(Ellipsoid(palm, v(1.05, 0.62, 1.0), m), 0.15));
        self.finger(&[palm + m * v(0.45, 0.1, 0.5), palm + m * v(0.7, 1.15, 1.5), tip + m * v(0.1, 0.62, 0.35)], o);
        self.finger(&[palm + m * v(0.3, -0.3, 0.3), palm + m * v(0.5, -1.15, 1.3), tip + m * v(0.1, -0.6, 0.3)], o);
        // the others spread, very genteel
        for (x, y, z) in [(-0.35, 0.35, 0.2), (-0.95, 0.2, -0.15)] {
            self.finger(&[palm + m * v(x, 0.1, 0.4), palm + m * v(x * 1.9, 1.2 + y, 1.3), palm + m * v(x * 2.7, 1.5 + y, 2.4 + z)], o);
        }
    }

    // ------------------------------------------------------------ the goblin
    fn skull(&self) -> Local {
        Local::new(self.a(-4.5, -7.2, 9.3), rot(0.0, 0.0, 16.0) * rot(-6.0, 0.0, 0.0) * rot(0.0, 12.0, 0.0), 0.86)
    }

    const EARS: [[f64; 3]; 2] = [[3.0, 0.9, 5.2], [4.7, 1.3, -0.5]];

    /// Tip of the ear that the Seer holds.
    fn ear(&self) -> V3 {
        let [x, y, z] = Self::EARS[0];
        self.skull().p(-x, y, z)
    }

    /// Squatting, one foot braced on the machine, one arm in it to the elbow, the free hand thrown up.
    fn goblin(&self, o: &mut Vec<Op>) {
        let cfg = self.cfg;
        let (f, l) = (v(0.8, -0.6, 0.0), v(0.6, 0.8, 0.0)); // ahead, its left
        let hip = self.a(-5.7, -6.6, 2.5);
        let chest = self.a(-5.1, -6.7, 6.0);
        let m = basis(chest - hip, -f);
        o.push(add(Ellipsoid(hip, v(1.75, 1.6, 1.4), m), 0.1));
        o.push(add(Ellipsoid(hip.lerp(chest, 0.45) + f * 0.35, v(1.6, 1.55, 1.7), m), 0.5));
        o.push(add(Ellipsoid(chest, v(1.95, 1.4, 1.6), m), 0.5));
        let skull = self.skull();
        o.push(add(limb(&[chest + UP * 0.8, skull.p(0.0, 0.5, -0.8)], &[0.95, 0.8], 4), 0.35));
        o.extend(head_ears(cfg, &skull, Mood::Wince, Self::EARS));
        if cfg.fdm {
            // sturdier for the nozzle: a second layer behind the hollows of the ears, a plumper nose
            for (s, [x, y, z]) in [(-1.0, Self::EARS[0]), (1.0, Self::EARS[1])] {
                let (p, q) = (skull.p(1.75 * s, 0.7, 0.3), skull.p(x * s, y + 0.3, z));
                o.push(add(FlatCone::new(p, q, 1.0, 0.55, 1.1, skull.dir(-0.25 * s * z, 0.1, 1.0)).rounded(0.3), 0.15));
            }
            o.push(add(skull.vine(&[[0.0, -1.7, 0.4], [0.0, -2.6, 0.1], [0.0, -3.2, -0.05]], &[0.55, 0.64, 0.62]), 0.1));
        }
        for (i, (x, y)) in [(-0.4, -0.3), (0.35, 0.3), (0.0, 1.0)].into_iter().enumerate() {
            // a few hairs
            let t = f64::from(i as u8);
            o.push(add(skull.vine(&[[x, y, 2.0], [x * 1.5, y + 0.3, 3.0], [x * 2.2 + 0.4, y + 0.9, 3.5 + 0.2 * t]], &[0.42, cfg.pick(0.34, 0.55), cfg.pick(0.24, 0.5)]), 0.1));
        }
        // backbone through the skin above the vest
        let back = spline(&[hip - f * 1.35 + UP * 0.4, hip.lerp(chest, 0.5) - f * 1.4, chest - f * 1.3 + UP * 0.5], 3);
        o.extend(back.iter().map(|p| add(Sphere(*p, cfg.pick(0.32, 0.45)), 0.12)));

        // legs
        let foot = self.front.p(-1.6, -1.35, 2.3);
        for (s, knee, ankle, toe) in [
            (1.0, self.a(-3.7, -7.0, 4.3), foot - v(0.75, 1.0, -0.1), foot + v(0.0, 0.3, 1.3)),
            (-1.0, self.a(-4.5, -10.0, 4.2), self.a(-5.2, -9.3, 0.95), self.a(-3.2, -10.3, 0.75)),
        ] {
            let h = hip + l * (0.95 * s);
            o.push(add(limb(&[h, h.lerp(knee, 0.5) + UP * 0.2, knee], &[1.15, 1.0, 0.74], 6), 0.3));
            o.push(add(limb_swell(&[knee, knee.lerp(ankle, 0.5) - f * 0.1, ankle], &[0.72, 0.72, 0.48], 6, &[(0.32, 0.12)]), 0.15));
            let d = (toe - ankle).unit();
            let sole = (if s > 0.0 { v(-0.6, -0.8, 0.0) } else { UP }).perp(d).unit();
            let side = d.cross(sole);
            o.push(add(Sphere(ankle, 0.66), 0.15));
            o.push(add(FlatCone::new(ankle, toe, 0.52, 0.86, 0.85, side).rounded(0.3), 0.2));
            for x in [-0.62, 0.0, 0.62] {
                let q = toe + side * x;
                o.push(add(Cone(q, q + d * 0.85 + side * (0.3 * x), 0.42, cfg.pick(0.28, 0.48)), 0.1));
            }
            // rags round the shin
            for u in [0.45, 0.62] {
                o.push(add(Ring(knee.lerp(ankle, u), (ankle - knee).unit() + side * 0.2, 0.62, cfg.pick(0.24, 0.36)), 0.06));
            }
        }

        // the arm in the chute
        let sh = chest + l * 1.6 + UP * 0.6;
        let end = self.front.p(0.0, -0.9, 6.2);
        let el = self.a(-2.3, -8.1, 5.4);
        self.limb(sh, el, end, o);
        // the free hand thrown up
        let sh = chest - l * 1.6 + UP * 0.6;
        let hand = self.a(-8.5, -6.0, 10.7);
        let (el, wr) = two_bone(sh, hand, 2.8, 2.8, v(-0.5, -0.3, -1.0));
        self.limb(sh, el, wr, o);
        let up = v(-0.15, 0.1, 1.0).unit();
        o.extend(open_hand(cfg, wr + up * 0.75, up, v(0.5, -0.85, 0.1), 1.15, 0.12, 0.75, false));

        // ragged vest: armholes, hem, belt with a bent wire that did not open the machine either
        let belt: Vec<V3> = linspace(0.0, TAU, 25).map(|w| hip.lerp(chest, 0.2) + f * 0.12 + m * v(1.82 * w.cos(), 1.72 * w.sin(), 0.0)).collect();
        o.push(add(Tube::new(&belt, &[cfg.pick(0.34, 0.45); 25], false), 0.06));
        let n = cfg.choose(9, 6);
        for i in 0..n {
            let w = PI * (0.12 + 1.76 * i as f64 / n as f64);
            let r = m * v(w.cos(), w.sin(), 0.0);
            let p = hip.lerp(chest, 0.17) + m * v(1.6 * w.cos(), 1.5 * w.sin(), 0.0);
            let q = p - UP * (1.15 + 0.35 * (2.7 * i as f64).sin()) + r * 0.45;
            o.push(add(FlatCone::new(p, q, 0.72, cfg.pick(0.34, 0.5), cfg.pick(0.65, 1.0), UP.cross(r)).rounded(0.18), 0.1));
        }
        let strap: Vec<V3> = [(-1.5, 0.3, 1.0), (-0.7, -1.35, 0.5), (0.6, -1.6, -0.8), (1.6, -0.9, -2.0), (1.75, -0.2, -3.0)].map(|(x, y, z)| chest + m * v(x, y, z)).to_vec();
        o.push(add(vine(&strap, &[cfg.pick(0.32, 0.42)]), 0.06));
    }

    fn limb(&self, sh: V3, el: V3, wr: V3, o: &mut Vec<Op>) {
        o.push(add(Sphere(sh, 0.85), 0.3));
        o.push(add(limb_swell(&[sh, sh.lerp(el, 0.5), el], &[0.78, 0.7, 0.56], 6, &[(0.45, 0.12)]), 0.2));
        o.push(add(limb_swell(&[el, el.lerp(wr, 0.5), wr], &[0.6, 0.62, 0.46], 6, &[(0.3, 0.12)]), 0.12));
    }

    // ------------------------------------------------------------ the ground
    fn ground(&self, o: &mut Vec<Op>, r_top: f64) {
        let (cfg, h) = (self.cfg, self.h);
        o.push(frosting(h, r_top, SEED, 0.6, 1.0));
        let balls = [(2.6, -8.6, 1.15), (5.0, -7.9, 1.25), (4.0, -10.0, 1.0), (9.2, 3.6, 1.25), (7.6, 6.6, 1.1), (-9.6, 0.4, 1.2), (-8.4, -2.2, 1.0)];
        o.extend(balls.map(|(x, y, r)| add(Sphere(self.a(x, y, 0.45 + 0.8 * r), r), 0.06)));
        // one of them was trodden on: half a hollow shell, its wall as thick as it was, and the splinters
        let (c, r) = (self.a(-0.9, -8.4, 0.75), 1.2);
        let wall = cfg.pick(0.62, 1.05);
        let edge = Noise3::with_size(0.8, SEED + 14, 24);
        let half = move |p: V3| {
            let q = p - c;
            let broken = q.dot(v(0.25, -0.55, 0.8).unit()) - 0.1 - 0.3 * edge.at(p);
            smax((q.len() - r).max(r - wall - q.len()), broken, 0.06)
        };
        o.push(add(Func(half, c - V3::splat(r + 0.2), c + V3::splat(r + 0.2)), 0.06));
        for (x, y, e, a) in [(-2.5, -8.3, 0.55, 20.0), (0.5, -7.3, 0.45, 75.0), (-2.0, -9.4, 0.4, 130.0), (0.9, -8.9, 0.36, 50.0)] {
            o.push(add(Cuboid(self.a(x, y, 0.78), v(e, 0.7 * e, 0.22), 0.08, rot(18.0, -14.0, a)), 0.04));
        }
        // coins of those who paid
        let coins = [(0.4, -9.9), (7.6, -5.9), (-1.6, -10.4)];
        for (i, (x, y)) in coins.into_iter().enumerate() {
            let n = v(0.15, 0.12 * i as f64 - 0.1, 1.0).unit();
            let c = self.a(x, y, 0.95);
            o.push(add(marshmallow(c, n, 1.1, cfg.pick(0.32, 0.5), 0.1), 0.04));
            if !cfg.fdm {
                o.push(add(Ring(c + n * 0.3, n, 0.86, 0.12), 0.03));
            }
        }
        // signpost of the crossroads
        let (x, y) = (-8.4, 5.4);
        o.push(cane(cfg, &[self.a(x, y, 0.2), self.a(x - 0.1, y, 4.0), self.a(x - 0.2, y + 0.1, 9.4)], 0.62));
        o.push(add(Sphere(self.a(x - 0.2, y + 0.1, 9.6), 0.9), 0.06));
        for (z, a, len) in [(7.7, 118.0_f64, 2.5), (5.6, 215.0, 2.3)] {
            let b = Local::new(self.a(x - 0.15, y, z), rot(0.0, 4.0, a), 1.0);
            // a wafer board with an arrow's end
            let t = cfg.pick(0.42, 0.55);
            let board = move |p: V3| {
                let q = b.local(p);
                let half = 0.95_f64.min((len + 0.95 - q[0]) * 0.8);
                let grid = 0.09 * bump((q[0] * 1.25).rem_euclid(1.0) - 0.5, 0.3);
                smax((q[2].abs() - half) * 0.8, smax(-1.6 - q[0], q[1].abs() - t + grid, 0.12), 0.12)
            };
            let e = V3::splat(len + 1.4);
            o.push(add(Func(board, b.c - e, b.c + e), 0.05));
        }
        let mut clear = vec![(0.2, 3.3, 6.9), (0.3, -2.6, 4.2), (-6.0, -7.0, 2.6), (-3.8, -10.0, 2.4), (-0.9, -8.4, 2.4), (x, y, 1.3), (7.9, -2.5, 1.4)];
        clear.extend(balls.map(|(x, y, r)| (x, y, r + 0.6)));
        clear.extend(coins.map(|(x, y)| (x, y, 1.7)));
        o.extend(sprinkles(cfg, h, r_top, 26, SEED, &clear, 0.6));
    }
}
