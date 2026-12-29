//! Ninki Nanka (#174), Gargantuan, 50 mm base: the dragon of the mangrove swamps along the lower Gambia in the tales of the Mandinka: nine
//! meters long, with scales like mirrors, the neck of a giraffe, the head of a horse and three horns. Whoever looks it in the eye dies, unless a mirror
//! turns its gaze back. This one has met a mirror and is rather taken with what it sees.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{curve, spline, Local, Mouth};
use crate::kits::legends::{blades, floor, hat, horse_head, on, person, soil, toes, water, TOP, WIDE};
use crate::kits::pose::{Pose, Sides};
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Op, Ring};
use crate::{figure, union, Built, Cfg, Result};

const HEAD: V3 = on(-0.4, -7.4, 28.4);
/// The mirror: its middle.
const GLASS: V3 = on(-3.6, -17.4, 18.4);

/// Scales like small mirrors: flat lozenges, laid round a line of circles (center, along, up, radius), each tilted a little.
fn mirrors(cfg: &Cfg, line: &[V3], r: impl Fn(f64) -> f64, step: f64, seed: u64, keep: impl Fn(V3) -> bool) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let step = step * cfg.pick(1.0, 1.5);
    let mut o = Vec::new();
    let mut run = 0.0;
    let mut row = 0;
    let n = line.len();
    for i in 1..n - 1 {
        run += (line[i] - line[i - 1]).len();
        let rr = r(i as f64 / (n - 1) as f64);
        // smaller where the body is thinner
        let size = step * (0.55 + 0.45 * (rr / 5.0).min(1.0));
        if run < 0.72 * size {
            continue;
        }
        run = 0.0;
        row += 1;
        let t = (line[i + 1] - line[i - 1]).unit();
        let a = v(0.3, 1.0, 0.8).perp(t).unit();
        let b = t.cross(a);
        let count = ((6.283 * rr / size) as usize).max(5);
        for k in 0..count {
            let (s, c) = (6.283 * (k as f64 + 0.5 * (row % 2) as f64) / count as f64).sin_cos();
            let out = a * c + b * s;
            let p = line[i] + out * rr;
            if !keep(p) {
                continue;
            }
            let up = (out + t * rng.uniform(-0.12, 0.2) + b * rng.uniform(-0.1, 0.1)).unit();
            let x = t.perp(up).unit();
            let y = up.cross(x);
            // a lozenge: a square plate turned by 45 degrees
            let m = M3([(x + y).unit(), (y - x).unit(), up]);
            o.push(add(crate::sdf::Cuboid(p, v(0.44 * size, 0.44 * size, cfg.pick(0.3, 0.4)), 0.08, m), 0.03));
        }
    }
    o
}

fn dragon(cfg: &Cfg) -> Vec<Op> {
    let line = [HEAD + v(0.0, 2.4, 0.2), on(0.2, -1.4, 27.0), on(1.0, 1.6, 22.0), on(1.6, 1.6, 16.4), on(2.0, 2.0, 11.4), on(2.0, 7.4, 9.2), on(-0.6, 13.4, 7.4), on(-7.6, 16.6, 4.6), on(-14.8, 12.6, 2.8), on(-18.8, 5.0, 2.0), on(-18.8, -3.6, 1.6), on(-15.6, -10.4, 1.3)];
    let r = [1.7, 1.75, 2.0, 2.7, 4.6, 5.9, 4.9, 3.4, 2.4, 1.7, 1.1, 0.5];
    let at_u = move |u: f64| { let q = u * 11.0; let k = (q as usize).min(10); r[k] + (r[k + 1] - r[k]) * (q - k as f64) };
    let skin = Noise3::new(1.6, 1921);
    let mut o = vec![add(Displace(curve(&line, &r), move |p: V3| 0.12 * skin.at(p), 0.2), 0.5)];
    let dense = spline(&line, 10);
    o.extend(mirrors(cfg, &dense, at_u, 2.1, 1922, |p| p[2] > TOP + 1.0 && (p - HEAD).len() > 2.6));
    // short legs with webbed feet
    for (y, x0) in [(3.0, 2.0), (11.0, 0.8)] {
        for s in [-1.0, 1.0] {
            let step = if y < 5.0 { -2.4 * s } else { 1.4 * s };
            let (hip, knee, foot) = (on(x0 + 3.6 * s, y, 8.6), on(x0 + 8.6 * s, y + 1.0, 7.4), on(x0 + 8.8 * s, y - 1.4 + step, 1.4));
            o.push(add(union![0.8; Cone(hip, knee, 3.1, 2.0), Ellipsoid(hip.lerp(knee, 0.4), v(3.4, 2.7, 3.0), M3::ID)], 0.9));
            o.push(add(Cone(knee, foot, 1.95, 1.35), 0.5));
            o.extend(mirrors(cfg, &spline(&[hip.lerp(knee, 0.3), knee, foot + UP * 0.6], 8), |u| 2.6 - 1.1 * u, 1.6, 1923, |p| (p[0] - x0).abs() > 5.2));
            toes(cfg, &mut o, foot - UP * 0.5, v(0.35 * s, -1.0, 0.0), &[-34.0, 0.0, 34.0], 3.0, 0.72, 1.5);
            for a in [-17.0, 17.0] {
                let d = rot(0.0, 0.0, a) * v(0.35 * s, -1.0, 0.0).unit();
                o.push(add(Ellipsoid(foot - UP * 0.7 + d * 1.4, v(1.0, 1.3, 0.4), rot(0.0, 0.0, a)), 0.3));
            }
        }
    }
    let l = Local(HEAD, rot(24.0, 0.0, -12.0), 1.15);
    o.extend(horse_head(cfg, &l, 0.0, [0.45, -1.0, -0.25]));
    // three horns
    for (x, lean, h) in [(0.0, 0.0, 5.4), (-0.9, -1.6, 4.4), (0.9, 1.6, 4.4)] {
        let y = if x == 0.0 { -1.0 } else { 0.2 };
        let p = [[x, y, 1.6], [x + 0.4 * lean, y + 0.1, 1.8 + 0.5 * h], [x + lean, y - 0.6, 1.8 + h]];
        o.push(add(l.tube(&p, &[0.75, 0.55, cfg.pick(0.22, 0.38)]), 0.15));
        for t in [0.25, 0.45, 0.65] {
            let c = [x + 0.8 * lean * t, y + 0.05, 1.7 + h * t];
            o.push(add(Ring(l.p(c[0], c[1], c[2]), l.dir(0.5 * lean, 0.0, h), (0.74 - 0.45 * t) * l.s, 0.24), 0.05));
        }
    }
    // the mane has been combed for the occasion: short, even locks
    for i in (2..34).step_by(cfg.choose(2, 3)) {
        let (p, t) = (dense[i], (dense[i + 1] - dense[i - 1]).unit());
        let out = v(0.2, 1.0, 0.45).perp(t).unit();
        let rr = at_u(i as f64 / (dense.len() - 1) as f64);
        o.push(add(curve(&[p + out * (rr - 0.3), p + out * (rr + 1.1) + t * 0.2, p + out * (rr + 1.7) + t * 1.5], &[0.75, 0.62, cfg.pick(0.32, 0.45)]), 0.2));
    }
    o
}

/// The one with the mirror: face turned away, eyes on the ground, arms up.
fn hero(cfg: &Cfg) -> Vec<Op> {
    let s = 0.52;
    let pose = Pose {
        scale: s,
        pelvis: on(-3.4, -20.2, 8.2),
        pelvis_rot: v(-4.0, 0.0, 180.0),
        chest_rot: v(-6.0, 0.0, 0.0),
        head_rot: v(24.0, 0.0, 58.0),
        ankle: Sides(on(-1.6, -19.4, 1.1), on(-5.0, -20.6, 1.1)),
        toe: Sides(v(0.3, 1.0, 0.0), v(-0.4, 1.0, 0.0)),
        knee_pole: Sides(v(0.2, 1.0, 0.0), v(-0.2, 1.0, 0.0)),
        hand: Sides(GLASS + v(1.5, -0.7, -1.4), GLASS + v(-1.5, -0.7, -1.4)),
        elbow_pole: Sides(v(1.0, 0.2, -0.4), v(-1.0, 0.2, -0.4)),
        ..Pose::default()
    };
    let (j, mut o) = person(cfg, &pose, Mouth::Grit, (0.0, -0.15), true);
    o.extend(hat(cfg, &Local(j.on_head(v(0.0, 0.2, 1.3)), j.rh * rot(-6.0, 0.0, 0.0), 1.0), 1.75));
    // hand mirror as large as a tray: rim, glass toward the dragon, handle in both fists
    let d = (HEAD + v(0.0, -4.0, -2.0) - GLASS).unit();
    let m = M3([v(1.0, 0.0, 0.0).perp(d).unit(), d.cross(v(1.0, 0.0, 0.0)).unit(), d]);
    o.push(add(sculpt::disc(GLASS - d * 0.6, GLASS + d * 0.45, 2.9, 2.9, 0.1), 0.05));
    o.push(sub(sculpt::disc(GLASS + d * 0.25, GLASS + d * 1.2, 2.35, 2.35, 0.02), 0.03));
    o.push(add(Ring(GLASS + d * 0.4, d, 2.75, cfg.pick(0.34, 0.45)), 0.05));
    for i in 0..8 {
        let (s, c) = (6.283 * i as f64 / 8.0).sin_cos();
        o.push(add(crate::sdf::Sphere(GLASS + m * v(3.0 * c, 3.0 * s, 0.0), 0.55), 0.1));
    }
    // struts to the fists
    for x in [-1.0, 1.0] {
        o.push(add(Cone(j.hand[x], GLASS + v(-1.3 * x, 0.0, -1.7), 0.5, 0.5), 0.15));
    }
    o
}

/// Mud and water of the mangrove swamp, stilt roots, a crab hole or two.
fn swamp(cfg: &Cfg) -> Vec<Op> {
    let (mud, wet) = (soil(cfg, 1924), water(1925, vec![[-18.8, 4.0, 6.0], [-10.0, 15.6, 6.0], [9.0, -4.0, 6.0]]));
    let edge = Noise3::new(5.0, 1926);
    let mut o = vec![floor(WIDE, move |x, y| {
        // an islet at the front, water round it
        let w = sculpt::step(-0.6, 0.8, (x + 3.0).hypot(1.3 * (y + 20.0)) - 9.0 + 1.6 * edge.at(v(x, y, 0.0)));
        (0.35 + mud(x, y)) * (1.0 - w) + 0.75 * wet(x, y) * w
    })];
    let mut rng = Rng::new(1927);
    // a young mangrove on its stilts
    let c = on(16.0, -9.0, 0.0);
    for i in 0..6 {
        let a = 6.283 * i as f64 / 6.0 + 0.3;
        let d = v(a.cos(), a.sin(), 0.0) * rng.uniform(3.6, 4.6);
        o.push(add(curve(&[c + UP * (6.4 + 0.5 * i as f64), c + d * 0.55 + UP * 5.0, c + d + UP * 0.2], &[0.8, 0.62, 0.72]), 0.25));
    }
    o.push(add(curve(&[c + UP * 5.6, c + v(0.4, 0.4, 11.0), c + v(-0.4, 1.0, 16.0)], &[1.25, 1.0, 0.7]), 0.3));
    for (z, d) in [(10.0, v(0.8, -0.5, 0.6)), (12.0, v(-0.8, -0.4, 0.7)), (14.0, v(0.5, 0.8, 0.7)), (15.6, v(-0.2, -0.6, 1.0)), (15.8, v(0.4, 0.2, 1.0))] {
        let d = d.unit();
        let a = c + v(0.0, 0.5, z);
        let e = a + d * 3.6;
        o.push(add(Cone(a, e, 0.55, cfg.r_haft(0.4)), 0.15));
        for (t, k) in [(0.5, 1.0), (0.7, -1.0), (1.0, 0.7), (1.0, -0.7), (1.0, 0.0)] {
            let f = (d + d.cross(UP) * k).unit();
            o.extend(crate::kits::common::leaf(cfg, a.lerp(e, t) + f * 1.2, UP.perp(f).unit(), f, 1.9));
        }
    }
    // breathing roots
    for i in 0..cfg.choose(16, 10) {
        let a = 2.4 * i as f64;
        let q = 14.0 + 7.4 * ((i * 7 % 16) as f64 / 16.0);
        let (x, y) = (q * a.cos(), q * a.sin());
        if y > -13.0 && (x > 9.0 || y > 19.0 || x < -20.6) {
            o.push(add(Cone(on(x, y, 0.0), on(x + 0.2, y, rng.uniform(1.8, 3.0)), 0.6, 0.46), 0.15));
        }
    }
    for (i, (x, y)) in [(-19.4, -9.4), (8.6, 19.4), (12.6, 15.6), (5.4, -20.6)].into_iter().enumerate() {
        o.extend(blades(cfg, on(x, y, 0.4), 5.6, cfg.choose(9, 6), 1930 + i as u64));
    }
    for x in linspace(-6.0, 0.0, 3) {
        o.push(add(Ellipsoid(on(x - 2.0, -22.0 + 0.1 * x * x, 0.9), v(0.8, 0.6, 0.5), M3::ID), 0.1));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = swamp(cfg);
    ops.extend(dragon(cfg));
    ops.extend(hero(cfg));
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &ops)?, &[("top", 34.0)])
}
