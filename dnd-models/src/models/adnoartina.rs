//! Adnoartina (#174), Large, 50 mm base: the lizard that guards Uluru, an ancestral being held in special honor by the Dieri (Diyari) people of
//! Australia. In the story it fought the dog Marindi, whose blood reddened the rocks. It is shown on watch, not in the fight: head high on a ribbed
//! dome of rock, and the dog's tracks pass along the foot. It is sacred; nothing here is a joke.
use crate::geom::{linspace, rot, v, UP, V3};
use crate::kits::folk::{boulder, curve, spline, Local};
use crate::kits::legends::{beads, blades, eye, floor, on, soil, TOP, WIDE};
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

/// The rock: middle, half lengths, height.
const ROCK: [f64; 5] = [0.0, 2.0, 19.0, 16.0, 11.0];

/// Point on top of the rock, `z` above its surface.
fn top(x: f64, y: f64, z: f64) -> V3 {
    let rho = ((x - ROCK[0]) / ROCK[2]).hypot((y - ROCK[1]) / ROCK[3]);
    on(x, y, ROCK[4] * (1.0 - rho.powi(4)).max(0.0).sqrt().sqrt() + z)
}

/// Dome with steep sides, ribbed by running water, its top worn smooth.
fn rock() -> Op {
    let (big, small) = (Noise3::new(4.0, 1971), Noise3::new(1.1, 1972));
    let f = move |p: V3| {
        let (x, y, z) = ((p[0] - ROCK[0]) / ROCK[2], (p[1] - ROCK[1]) / ROCK[3], (p[2] - TOP) / ROCK[4]);
        let (rho, w) = (x.hypot(y), y.atan2(x));
        let k = (rho.powi(4) + z.powi(4)).sqrt().sqrt();
        let side = sculpt::step(0.75, 0.98, rho);
        let rib = 0.5 * (19.0 * w + 1.3 * (3.0 * w).sin()).sin() + 0.4 * big.at(p) + 0.12 * small.at(p);
        0.6 * ((k - 1.0) * 13.5 - side * rib)
    };
    add(Func(f, on(-20.6, -15.6, -1.0), on(20.6, 19.6, 12.2)), 0.3)
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let back = [
        on(-1.4, -7.4, 18.2), on(-1.0, -3.6, 16.0), on(0.6, 2.4, 14.4), on(2.2, 8.0, 13.6), on(3.2, 12.6, 12.4), on(3.4, 16.6, 10.2), on(2.0, 19.4, 6.4), on(-1.6, 20.2, 3.0),
        on(-6.4, 19.6, 1.6), on(-11.0, 17.4, 1.2),
    ];
    let r = [2.7, 3.9, 4.3, 3.5, 2.5, 2.7, 2.3, 1.7, 1.2, 0.7];
    let mut o = vec![add(beads(cfg, 1973, curve(&back, &r)), 0.5)];
    // rows of larger scales on both sides of the spine
    let line = spline(&back, 6);
    let n = line.len();
    for i in (3..n - 14).step_by(2) {
        let u = i as f64 / (n - 1) as f64 * 9.0;
        let k = (u as usize).min(8);
        let rr = r[k] + (r[k + 1] - r[k]) * (u - k as f64);
        let t = (line[i + 1] - line[i - 1]).unit();
        let up = (UP + v(0.0, 0.3, 0.0)).perp(t).unit();
        let side = t.cross(up);
        for a in cfg.choose(vec![-52.0, -18.0, 18.0, 52.0], vec![-30.0, 30.0]) {
            let (s, c) = f64::to_radians(a).sin_cos();
            o.push(add(Sphere(line[i] + (up * c + side * s) * (rr + 0.05), cfg.pick(0.36, 0.55)), 0.12));
        }
    }
    // four legs, bent out and braced
    for s in [-1.0, 1.0] {
        let legs = [
            (on(-1.0 + 2.6 * s, -3.4, 15.4), on(-1.0 + 8.4 * s, -1.6, 15.2), top(-1.0 + 9.2 * s, -5.6, 0.8), 2.3),
            (on(2.0 + 2.2 * s, 7.4, 13.6), on(1.6 + 8.6 * s, 4.6, 14.4), top(1.6 + 9.6 * s, 8.0, 0.8), 2.5),
        ];
        for (hip, knee, foot, w) in legs {
            o.push(add(beads(cfg, 1974, union![0.8; Cone(hip, knee, w, 1.6), Ellipsoid(hip.lerp(knee, 0.4), v(3.0, 1.9, 2.0), rot(0.0, 0.0, 0.0))]), 0.8));
            o.push(add(beads(cfg, 1974, curve(&[knee, knee.lerp(foot, 0.5) + v(0.5 * s, 0.0, 0.0), foot], &[1.65, 1.35, 1.1])), 0.4));
            // toes with broad pads that follow the rock
            for a in linspace(-64.0, 64.0, cfg.choose(5, 4)) {
                let d = rot(0.0, 0.0, a + 26.0 * s) * v(0.0, -1.0, 0.0);
                let (m, e) = (foot + d * 1.6, foot + d * 3.1);
                let (m, e) = (top(m[0], m[1], 0.5), top(e[0], e[1], 0.35));
                o.push(add(curve(&[foot, m, e], &[0.8, 0.55, 0.55]), 0.25));
                o.push(add(Ellipsoid(e, v(0.95, 0.95, 0.5), rot(0.0, 0.0, a)), 0.15));
            }
        }
    }
    o
}

/// Head of a gecko: broad, with large eyes without lids and a closed mouth.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = Local(on(-1.6, -9.4, 19.4), rot(4.0, 0.0, 14.0), 1.05);
    let mut o = vec![
        add(beads(cfg, 1975, union![1.2; l.ell([0.0, 0.6, 0.2], [3.7, 3.4, 2.4]), l.ell([0.0, -2.8, -0.2], [2.8, 3.2, 1.75])]), 1.0),
        add(l.ell([0.0, 0.2, -1.5], [2.7, 3.0, 1.3]), 0.7), // throat
    ];
    let lip = [[-3.5, 0.2, -0.75], [-2.9, -2.6, -0.7], [-1.7, -5.0, -0.6], [0.0, -5.9, -0.55], [1.7, -5.0, -0.6], [2.9, -2.6, -0.7], [3.5, 0.2, -0.75]];
    o.push(sub(l.tube(&lip, &[cfg.pick(0.16, 0.22)]), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 2.35, -1.5, 1.2], 1.5), 0.4));
        o.extend(eye(cfg, &l, [s * 2.55, -1.7, 1.35], 1.35, [0.9 * s, -0.75, 0.1], [0.2, 0.8]));
        o.push(add(l.tube(&[[s * 1.5, -3.1, 1.9], [s * 2.1, -1.9, 2.75], [s * 2.4, -0.3, 2.5]], &[0.42]), 0.2));
        o.push(sub(l.sphere([s * 0.8, -5.5, 0.35], 0.26), 0.08));
        o.push(sub(l.ell([s * 3.6, 1.6, -0.1], [0.4, 0.4, 0.65]), 0.12)); // ear
    }
    o
}

/// Soil round the rock with the tracks of the dog, fallen stones and hummocks of grass.
fn country(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, soil(cfg, 1976)), rock()];
    let path = [(18.4, -11.2), (15.6, -14.2), (11.6, -15.8), (7.6, -18.0), (3.0, -17.6), (-1.6, -19.0), (-6.2, -17.6), (-10.4, -17.4), (-14.0, -14.4)];
    for w in path.windows(2) {
        let d = v(w[1].0 - w[0].0, w[1].1 - w[0].1, 0.0).unit();
        let side = d.cross(UP);
        let c = on(w[0].0, w[0].1, 0.45);
        let turn = rot(0.0, 0.0, d[1].atan2(d[0]).to_degrees() - 90.0);
        o.push(sub(Ellipsoid(c, v(0.75, 0.6, 0.6), turn), 0.08));
        for (x, y) in [(-0.95, 0.65), (-0.36, 1.25), (0.36, 1.25), (0.95, 0.65)] {
            o.push(sub(Ellipsoid(c + side * x + d * y, v(0.3, 0.42, 0.55), turn), 0.05));
        }
    }
    for (i, (x, y, r)) in [(-18.6, -8.0, 1.8), (-20.6, -3.8, 1.2), (20.2, -4.6, 1.5), (18.0, 12.4, 1.9), (14.6, 15.8, 1.3), (-17.4, 12.4, 1.6)].into_iter().enumerate() {
        o.push(add(boulder(on(x, y, 0.6), v(1.15 * r, r, 0.95 * r), rot(0.0, 10.0, 77.0 * i as f64), 1980 + i as u64), 0.2));
    }
    for (i, (x, y)) in [(-19.6, 6.0), (20.6, 5.6), (9.6, 19.6), (-15.6, -11.4)].into_iter().enumerate() {
        o.extend(blades(cfg, on(x, y, 0.3), 3.8, cfg.choose(11, 7), 1990 + i as u64));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = country(cfg);
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &ops)?, &[("top", 22.4)])
}
