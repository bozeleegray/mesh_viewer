//! Rainbow Serpent (#174), Gargantuan, 50 mm base: the ancestral being of many Aboriginal peoples of Australia that lives in deep, permanent
//! waterholes and rules over the water. A rainbow is the serpent on its way from one waterhole to the next. That is the pose: the body is the arch
//! of the rainbow, seven bands run along it from pool to pool, and the head rises calm under the arch. It is sacred; nothing here is a joke.
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::folk::{boulder, curve, spline, Local};
use crate::kits::legends::{blades, eye, floor, on, soil, water, WIDE};
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::sdf::{add, sub, Displace, Ellipsoid, Op, Tube};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

/// The body from the first waterhole over the arch into the second, then round the front and up to the head; its radii.
const LINE: [V3; 15] = [
    on(-15.0, 5.0, -1.0), on(-15.6, 5.6, 8.0), on(-12.0, 6.2, 19.6), on(-4.4, 6.6, 28.0), on(4.6, 6.4, 28.4), on(12.6, 5.4, 20.6), on(16.6, 3.4, 10.6),
    on(15.6, -2.0, 3.6), on(10.0, -9.4, 3.2), on(1.0, -13.0, 3.2), on(-6.6, -10.4, 3.6), on(-7.4, -4.0, 5.8), on(-3.0, -1.0, 10.4), on(0.0, -3.4, 15.6), on(0.0, -6.6, 18.6),
];
const THICK: [f64; 15] = [2.6, 2.9, 3.1, 3.3, 3.4, 3.4, 3.4, 3.5, 3.5, 3.4, 3.3, 3.1, 2.8, 2.5, 2.3];
/// Middle and radius of the two waterholes.
const POOLS: [[f64; 3]; 2] = [[-15.0, 4.0, 6.4], [15.6, 1.0, 6.4]];

fn serpent(cfg: &Cfg) -> Vec<Op> {
    let line = spline(&LINE, 8);
    let n = line.len();
    let radii: Vec<f64> = (0..n).map(|i| { let u = i as f64 / 8.0; let k = (u as usize).min(13); THICK[k] + (THICK[k + 1] - THICK[k]) * (u - k as f64) }).collect();
    let (a, big) = (cfg.pick(0.12, 0.06), Noise3::new(3.0, 1901));
    let scales = move |q: V3| a * ((3.9 * (q[0] + q[2])).sin() * (3.9 * (q[1] - q[2])).sin() + 0.5 * (5.5 * q[2]).cos()) + 0.1 * big.at(q);
    let mut o = vec![add(Displace(Tube::new(&line, &radii, true), scales, 0.35), 0.4)];
    // the seven bands, spread over the outer side of the arch and carried along the body without twisting
    let mut side = v(0.0, 1.0, 0.0);
    let mut bands: Vec<Vec<V3>> = vec![Vec::new(); 7];
    for i in 0..n {
        let t = (line[(i + 1).min(n - 1)] - line[i.saturating_sub(1)]).unit();
        side = side.perp(t).unit();
        let out = t.cross(side).unit();
        for (band, a) in bands.iter_mut().zip(linspace(-78.0, 78.0, 7)) {
            let (s, c) = f64::to_radians(a).sin_cos();
            band.push(line[i] + (out * c + side * s) * (radii[i] - 0.05));
        }
    }
    let r = cfg.pick(0.42, 0.52);
    for band in &bands {
        // they end where the neck begins
        o.push(add(curve(&band[..n - 10], &[r, r, r, r, r, 0.8 * r]), 0.12));
    }
    // tip of the tail, out of the first waterhole again
    o.push(add(curve(&[on(-15.4, -1.6, -0.6), on(-17.4, -5.4, 2.6), on(-17.2, -9.6, 5.4), on(-14.8, -12.0, 7.6)], &[1.9, 1.7, 1.2, cfg.pick(0.5, 0.65)]), 0.3));
    o
}

/// Head of a python, the mouth closed: broad behind, a blunt snout, pits along the lip.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = Local(LINE[14] + v(0.0, -1.4, 0.8), rot(8.0, 0.0, 6.0), 1.12);
    let mut o = vec![
        add(union![0.9; l.ell([0.0, 0.0, 0.0], [2.9, 3.1, 1.9]), l.cone([0.0, -1.6, 0.0], [0.0, -5.0, -0.25], 2.0, 1.35)], 0.9),
        add(l.ell([0.0, -2.0, -1.0], [2.2, 3.6, 1.0]), 0.5),
    ];
    let w = cfg.pick(0.14, 0.2);
    let lip = [[-2.6, 0.2, -0.75], [-2.3, -2.4, -0.7], [-1.5, -5.2, -0.65], [0.0, -6.5, -0.6], [1.5, -5.2, -0.65], [2.3, -2.4, -0.7], [2.6, 0.2, -0.75]];
    o.push(sub(l.tube(&lip, &[w]), 0.06));
    for s in [-1.0, 1.0] {
        // ridge from the snout over the eye to the back of the head
        o.push(add(l.tube(&[[s * 0.9, -5.2, 0.75], [s * 1.6, -3.0, 1.45], [s * 2.1, -1.2, 1.5], [s * 1.8, 1.2, 1.4]], &[0.4, 0.5, 0.5, 0.35]), 0.35));
        o.extend(eye(cfg, &l, [s * 1.85, -2.5, 0.65], 0.72, [0.9 * s, -0.7, 0.05], [0.22, 0.75]));
        o.push(sub(l.sphere([s * 0.75, -6.1, 0.35], 0.26), 0.08));
        for k in 0..cfg.choose(4, 2) {
            let u = k as f64 / cfg.choose(3.0, 1.0);
            o.push(sub(l.sphere([s * (1.25 + 0.85 * u), -5.6 + 2.6 * u, -0.1], cfg.pick(0.2, 0.28)), 0.05));
        }
        // forked tongue
        let t = cfg.pick(0.28, 0.46);
        o.push(add(l.tube(&[[0.0, -5.6, -0.7], [0.0, -7.4, -1.0], [s * 0.7, -8.8, -0.8]], &[1.25 * t, 1.1 * t, t]), 0.08));
    }
    o
}

/// The two waterholes in dry ground, ringed with stones, with reeds and lily pads.
fn country(cfg: &Cfg) -> Vec<Op> {
    let dry = soil(cfg, 1902);
    let wet = water(1903, POOLS.iter().map(|p| [p[0], p[1], 8.0]).collect());
    let mut o = vec![floor(WIDE, move |x, y| {
        let d = POOLS.iter().map(|p| (x - p[0]).hypot(y - p[1]) - p[2]).fold(f64::MAX, f64::min);
        let k = sculpt::step(-0.6, 0.6, d);
        (0.55 * wet(x, y)) * (1.0 - k) + (dry(x, y) + 0.3) * k
    })];
    for (i, p) in POOLS.iter().enumerate() {
        let stones = 13;
        for q in 0..stones {
            let a = TAU * (q as f64 + 0.3 * i as f64) / stones as f64;
            let c = on(p[0] + (p[2] + 0.4) * a.cos(), p[1] + (p[2] + 0.4) * a.sin(), 0.7);
            let r = [1.3, 1.0, 1.5, 0.9][(q + i) % 4];
            // none over the rim of the base
            if c[0].hypot(c[1]) + r < 22.6 {
                o.push(add(boulder(c, v(1.15 * r, r, 0.8 * r), rot(0.0, 8.0, 71.0 * q as f64), 1910 + (20 * i + q) as u64), 0.15));
            }
        }
    }
    let t = cfg.pick(0.35, 0.5);
    for (x, y, r) in [(-11.4, 1.4, 1.5), (-18.6, 7.2, 1.3), (12.0, 4.6, 1.4), (19.0, -1.6, 1.2)] {
        o.push(add(sculpt::disc(on(x, y, 0.1), on(x, y, 0.5 + t), r, r, 0.1), 0.05));
        o.push(sub(Ellipsoid(on(x + 0.8 * r, y - 0.4, 0.6 + t), v(0.7 * r, 0.22, 0.4), rot(0.0, 0.0, -20.0)), 0.05));
    }
    for (i, (x, y, h)) in [(-9.6, 10.6, 7.0), (-18.8, 11.4, 6.0), (10.4, 9.6, 6.4), (7.4, -18.6, 4.0), (-10.0, -17.8, 4.4)].into_iter().enumerate() {
        o.extend(blades(cfg, on(x, y, 0.4), h, cfg.choose(9, 6), 1950 + i as u64));
    }
    for (i, (x, y, r)) in [(0.6, 17.4, 2.8), (4.6, 18.8, 1.7), (15.4, -14.8, 1.8), (-4.2, -20.0, 1.3)].into_iter().enumerate() {
        o.push(add(boulder(on(x, y, 0.6), v(1.2 * r, r, 0.9 * r), rot(0.0, 10.0, 77.0 * i as f64), 1960 + i as u64), 0.2));
    }
    // sand pushed up beside the coil
    o.push(add(Ellipsoid(on(2.0, -16.4, 0.2), v(7.0, 1.6, 1.1), M3::ID), 0.6));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = country(cfg);
    ops.extend(serpent(cfg));
    ops.extend(head(cfg));
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &ops)?, &[("top", 32.4)])
}
