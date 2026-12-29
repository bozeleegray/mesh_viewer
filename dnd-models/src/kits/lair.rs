//! What lies round an adult or ancient dragon of `great_dragon` (no Python original): coins, heaps of them, a strongbox, a goblet,
//! metal in bars and a pickaxe; and points on the wall of the thing an ancient one sits on. Sizes are in the units of the dragon.
use crate::geom::{v, M3, UP, V3};
use crate::kits::folk::{curve, hoop, Local};
use crate::kits::great_dragon::{up, TOWER};
use crate::kits::place::Disc;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::Cfg;

/// Point on the wall of the `TOWER`, or of anything of its shape, at an angle in degrees: 0 at the front, 90 on its left.
pub fn on_wall(deg: f64, out: f64, z: f64) -> V3 {
    let (s, c) = deg.to_radians().sin_cos();
    let r = TOWER[0] + 0.06 * (TOWER[1] - z) + out;
    up(r * s, -r * c, z)
}

/// Coin about c with its face along n: a rim round a sunken field.
pub fn coin(cfg: &Cfg, c: V3, n: V3, r: f64) -> [Op; 2] {
    let n = n.unit();
    let t = cfg.pick(0.27, 0.36);
    let field = Disc { a: c + n * (t - 0.09), b: c + n * (t + 0.12), ra: 0.68 * r, rb: 0.68 * r, ease: 0.03 };
    [add(Disc { a: c - n * t, b: c + n * t, ra: r, rb: r, ease: 0.08 }, 0.04), sub(field, 0.03)]
}

/// Heap of n coins: half an ellipsoid of the radii r, c its middle on the ground, with a few pearls among them.
pub fn heap(cfg: &Cfg, c: V3, r: V3, n: usize, pearls: usize, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let mut o = vec![add(Ellipsoid(c, r, M3::ID), 0.1)];
    for i in 0..n + pearls {
        // spread evenly over the heap, then shaken
        let u = ((i as f64 + 0.5) / (n + pearls) as f64).sqrt();
        let a = 2.4 * i as f64 + rng.uniform(-0.3, 0.3);
        let q = v(u * a.cos(), u * a.sin(), (1.0 - u * u).sqrt());
        let p = c + q.zip(r, |a, b| a * b);
        // the pearls lie at even steps among the coins
        if pearls > 0 && i % ((n + pearls) / pearls) == 1 {
            o.push(add(Sphere(p, rng.uniform(0.5, 0.75)), 0.04));
        } else {
            let out = q.zip(r, |a, b| a / b).unit() + rng.normal3(0.0, 0.2);
            o.extend(coin(cfg, p, out, rng.uniform(0.65, 0.88)));
        }
    }
    o
}

/// Strongbox with a flat lid, iron bands, a lock and rings at its ends. l: its middle on the ground, the lock toward -y;
/// w, d: half its width and depth, h: its height without the bands.
pub fn strongbox(cfg: &Cfg, l: &Local, w: f64, d: f64, h: f64) -> Vec<Op> {
    let split = 0.7 * h;
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 0.5 * split], [w - 0.15, d - 0.15, 0.5 * split], 0.15), 0.05),
        add(l.cuboid([0.0, 0.0, 0.5 * (split + h) + 0.08], [w, d, 0.5 * (h - split) - 0.08], 0.2), 0.02),
    ];
    // boards
    for z in [0.25 * h, 0.48 * h] {
        o.push(sub(l.cone([-w, -d + 0.1, z], [w, -d + 0.1, z], 0.13, 0.13), 0.04));
    }
    for x in [-0.86 * w, -0.45 * w, 0.45 * w, 0.86 * w] {
        o.push(add(l.cuboid([x, 0.0, 0.5 * h], [0.38, d + 0.12, 0.5 * h + 0.12], 0.1), 0.04));
        for z in [0.12, 0.36, 0.6, 0.86] {
            o.push(add(l.sphere([x, -d - 0.12, z * h], 0.24), 0.05)); // rivets
        }
    }
    // hasp and lock
    o.push(add(l.cuboid([0.0, -d - 0.05, 0.76 * h], [0.42, 0.3, 0.15 * h], 0.1), 0.05));
    o.push(add(l.disc([0.0, -d + 0.2, 0.52 * h], [0.0, -d - 0.55, 0.52 * h], 0.85, 0.8, 0.12), 0.05));
    o.push(sub(l.sphere([0.0, -d - 0.6, 0.56 * h], 0.24), 0.04));
    o.push(sub(l.cone([0.0, -d - 0.6, 0.54 * h], [0.0, -d - 0.6, 0.45 * h], 0.13, 0.2), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(hoop(l.p(s * (w + 0.05), 0.0, 0.42 * h), l.dir(1.0, 0.0, 0.0), 0.8 * l.s, cfg.r_feature(0.28)), 0.08));
    }
    o
}

/// Goblet standing on the origin of l, 3.6 units high.
pub fn goblet(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let stem = cfg.r_haft(0.36) / l.s;
    vec![
        add(l.disc([0.0, 0.0, -0.1], [0.0, 0.0, 0.3], 1.0, 0.85, 0.1), 0.05),
        add(l.cone([0.0, 0.0, 0.2], [0.0, 0.0, 1.7], stem, stem), 0.25),
        add(l.sphere([0.0, 0.0, 1.0], 0.55), 0.08),
        add(l.disc([0.0, 0.0, 1.6], [0.0, 0.0, 3.6], 0.65, 1.2, 0.15), 0.1),
        sub(l.disc([0.0, 0.0, 2.3], [0.0, 0.0, 3.9], 0.35, 0.78, 0.1), 0.06),
        add(hoop(l.p(0.0, 0.0, 2.6), l.dir(0.0, 0.0, 1.0), 0.95 * l.s, 0.2), 0.05),
    ]
}

/// Six bars of metal, three below, two on them and one on top, along x of l; 4 units long.
pub fn bars(l: &Local) -> Vec<Op> {
    let mut o = Vec::new();
    for (row, n) in [3, 2, 1].into_iter().enumerate() {
        for i in 0..n {
            let (y, z) = (1.35 * (i as f64 - 0.5 * f64::from(n - 1)), 0.45 + 0.92 * row as f64);
            let x = 0.16 * ((i + 2 * row as i32) % 3 - 1) as f64;
            o.push(add(l.cuboid([x, y, z - 0.1], [2.0, 0.66, 0.4], 0.12), 0.02));
            o.push(add(l.cuboid([x, y, z + 0.1], [1.85, 0.52, 0.4], 0.12), 0.02));
            o.push(sub(l.cuboid([x, y, z + 0.52], [0.8, 0.24, 0.12], 0.05), 0.03)); // stamp
        }
    }
    o
}

/// Pickaxe, its haft from a to its head at b, the two points level.
pub fn pickaxe(cfg: &Cfg, a: V3, b: V3) -> Vec<Op> {
    let d = (b - a).unit();
    let s = d.cross(UP).unit();
    let r = cfg.r_haft(0.45);
    let point = |k: f64| b + s * (3.0 * k) - d * 0.8;
    vec![
        add(Cone(a, b + d * 0.5, r, r), 0.05),
        add(curve(&[b, b + s * 1.6 - d * 0.15, point(1.0)], &[0.7, 0.55, cfg.tip(0.22)]), 0.05),
        add(curve(&[b, b - s * 1.6 - d * 0.15, point(-1.0)], &[0.7, 0.55, cfg.tip(0.22)]), 0.05),
        add(hoop(b - d * 0.75, d, r + 0.05, 0.25), 0.08),
    ]
}
