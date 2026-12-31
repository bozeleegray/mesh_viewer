//! Haunted Gothic Town (#141): grave markers, raven, iron cage, noose, pillory, notice post, garlic, tavern sign, lantern.
//! A part faces -Y and stands with its foot at the origin unless it says otherwise. Parts for a face as in `kits::gothic`.
use crate::geom::{V3, v};
use crate::kits::ruin::halfspace_cut;
use crate::kits::ruin_props::{plan, skull};
use crate::kits::village::{at, bx, cone, cyl, cyl_x, cyl_y, diff, hull, prism, rod, rope, sphere, torus, union};
use crate::rng::Rng;
use crate::{Cfg, Manifold};

/// Grave markers besides those of `gothic::grave`.
#[derive(Clone, Copy, Debug)]
pub enum Marker {
    /// Slab with a round head between two shoulders, a skull over crossed bones on it.
    Skull,
    /// Obelisk on a paneled pedestal.
    Obelisk,
    /// Column broken off on purpose, a wreath round it: a life cut short.
    Column,
    /// Tomb like a chest, 8.6 mm wide and 17 mm long, with a cracked lid; h is not used.
    Chest,
    /// Two boards nailed crosswise.
    Boards,
    /// Cross with knobbed ends on three steps.
    Steps,
}

pub fn marker(cfg: &Cfg, kind: Marker, h: f64) -> Manifold {
    let block = |r: f64, z0: f64, z1: f64| bx(-r, r, -r, r, z0, z1);
    let g = cfg.pick(0.2, 0.3);
    match kind {
        Marker::Skull => {
            let (w, t, zs) = (h * 0.66, 1.0, h * 0.72);
            let disc = |x: f64, r: f64| cyl_y(x, zs, r, -t, t, cfg.seg(40));
            let slab = union(&[bx(-w / 2.0, w / 2.0, -t, t, 0.0, zs), disc(0.0, h - zs), disc(-w * 0.37, w * 0.13), disc(w * 0.37, w * 0.13)]);
            let lines = [0.12, 0.22].map(|f| bx(-w * 0.32, w * 0.32, -t - 1.0, 0.35 - t, h * f - g, h * f + g));
            let ball = |x: f64, z: f64, r: [f64; 3]| sphere(1.0, 20).scale(r[0], r[1], r[2]).translate(x, -t, zs + z);
            let face = union(&[ball(0.0, 0.4, [1.7, 0.95, 1.5]), bx(-0.9, 0.9, -t - 0.65, 0.0, zs - 1.9, zs)]);
            let eyes = [-0.7, 0.7].map(|x| ball(x, 0.2, [0.45, 1.4, 0.5]));
            let zb = h * 0.42;
            let bones = [-1.0, 1.0].map(|s| {
                let (a, b) = (v(-w * 0.3, -t, zb - s * 1.1), v(w * 0.3, -t, zb + s * 1.1));
                let r = cfg.pick(0.45, 0.6);
                union(&[rod(a, b, r, 10), at(&sphere(r * 1.5, 10), a), at(&sphere(r * 1.5, 10), b)])
            });
            let foot = bx(-w / 2.0 - 0.6, w / 2.0 + 0.6, -t - 0.6, t + 0.6, -0.5, 1.0);
            union(&[vec![foot, diff(&slab, &lines), diff(&face, &eyes)], bones.to_vec()].concat())
        }
        Marker::Obelisk => {
            let panel = |m: Manifold| (0..4).map(move |k| m.rotate(0.0, 0.0, 90.0 * k as f64)).collect::<Vec<_>>();
            let shaft = hull(&[block(1.7, 5.8, 5.9), block(1.05, h - 1.7, h - 1.6), block(0.3, h - 0.1, h)]);
            let recess = &bx(-1.6, 1.6, -4.0, -2.0, 2.4, 4.9) - &bx(-1.6 + 2.0 * g, 1.6 - 2.0 * g, -5.0, 0.0, 2.4 + 2.0 * g, 4.9 - 2.0 * g);
            union(&[
                block(3.0, -0.5, 1.0),
                hull(&[block(2.9, 0.9, 1.2), block(2.3, 1.2, 1.8)]),
                diff(&block(2.3, 1.7, 5.4), &panel(recess)),
                hull(&[block(2.2, 4.8, 4.9), block(2.7, 5.4, 6.0)]),
                shaft,
            ])
        }
        Marker::Column => {
            let shaft = cone(0.0, 0.0, 1.9, 1.65, 1.45, h - 1.9, 24);
            let cut = [
                halfspace_cut(v(0.3, 0.0, h - 2.2), v(-0.5, -0.4, 1.0), 12.0),
                halfspace_cut(v(1.0, 0.0, h - 3.0), v(1.0, 0.5, 0.9), 12.0),
            ];
            let r = cfg.pick(0.55, 0.75);
            let wreath = torus(1.7, r, 10, 28).rotate(24.0, 0.0, 0.0).translate(0.0, 0.0, h * 0.52);
            let buds = (0..7).map(|k| {
                let a = (k as f64 * 360.0 / 7.0).to_radians();
                let q = v(1.8 * a.cos(), 1.8 * a.sin(), h * 0.52 + 1.8 * a.sin() * 0.42);
                at(&sphere(r * 1.35, 10), q)
            });
            let mut parts = vec![block(2.4, -0.5, 1.2), cyl(0.0, 0.0, 1.1, 2.2, 0.9, 28), diff(&shaft, &cut), wreath];
            parts.extend(buds);
            union(&parts)
        }
        Marker::Chest => {
            let rect = |a: f64, b: f64, z0: f64, z1: f64| bx(-a, a, -b, b, z0, z1);
            let mut cuts = Vec::new();
            for s in [-1.0, 1.0] {
                for y in [-4.4, 0.0, 4.4] {
                    cuts.push(bx(s * 3.2 - 0.4, s * 3.2 + 0.4, y - 1.6, y + 1.6, 1.8, 4.6));
                }
                cuts.push(bx(-2.2, 2.2, s * 7.2 - 0.4, s * 7.2 + 0.4, 1.8, 4.6));
            }
            let lid = union(&[hull(&[rect(3.1, 7.1, 5.0, 5.1), rect(4.1, 8.1, 6.1, 6.2)]), rect(4.1, 8.1, 6.1, 7.2)]);
            let crack: Vec<Manifold> = [[-4.6, 2.0], [-1.8, 0.6], [0.4, 2.2], [2.2, 1.0], [4.6, 2.4]]
                .windows(2)
                .map(|w| rod(v(w[0][0], w[0][1], 7.3), v(w[1][0], w[1][1], 7.3), cfg.pick(0.35, 0.5), 8))
                .collect();
            let c = cfg.pick(0.5, 0.65);
            let cross = [bx(-c, c, -6.8, 6.4, 7.0, 7.6), bx(-2.4, 2.4, 3.2 - c, 3.2 + c, 7.0, 7.6)];
            let lid = diff(&union(&[vec![lid], cross.to_vec()].concat()), &crack);
            union(&[rect(4.1, 8.1, -0.5, 1.0), diff(&rect(3.2, 7.2, 0.9, 5.4), &cuts), lid])
        }
        Marker::Boards => {
            let nail = |z: f64| cyl_y(0.0, z, 0.45, -1.5, 0.0, 10);
            let arm = bx(-h * 0.3, h * 0.3, -1.2, 0.2, -0.9, 0.9).rotate(0.0, 8.0, 0.0).translate(0.0, 0.0, h * 0.68);
            union(&[bx(-0.9, 0.9, -0.6, 0.7, -0.5, h), arm, nail(h * 0.68)])
        }
        Marker::Steps => {
            let (a, za) = (0.85, h * 0.7);
            let knob = |x: f64, z: f64| cyl_y(x, z, 1.35, -a, a, 24);
            let arm = h * 0.24;
            let steps = [3.0, 2.3, 1.6].iter().enumerate().map(|(k, &r)| block(r, k as f64 * 1.1 - 0.5, (k + 1) as f64 * 1.1));
            let mut parts: Vec<Manifold> = steps.collect();
            parts.extend([bx(-a, a, -a, a, 3.0, h - 1.2), bx(-arm, arm, -a, a, za - a, za + a)]);
            parts.extend([knob(-arm, za), knob(arm, za), knob(0.0, h - 1.35), cyl_y(0.0, za, 1.5, -a - 0.4, a + 0.4, 24)]);
            union(&parts)
        }
    }
}

/// Raven at rest, 9.5 mm from beak to tail and 6.3 mm high. A small bird without legs: `village_props::crow`.
pub fn raven(cfg: &Cfg) -> Manifold {
    let ball = |x: f64, y: f64, z: f64, r: [f64; 3]| sphere(1.0, 20).scale(r[0], r[1], r[2]).translate(x, y, z);
    let round = |x: f64, y: f64, z: f64, r: f64| ball(x, y, z, [r; 3]);
    let t = cfg.pick(0.4, 0.55);
    let mut parts = vec![
        hull(&[round(0.0, -1.0, 3.2, 1.45), round(0.0, 2.0, 2.5, 0.95)]),
        hull(&[round(0.0, -1.3, 3.8, 1.15), round(0.0, -2.0, 5.1, 1.0)]),
        // beak, tail
        hull(&[round(0.0, -2.7, 5.1, 0.6), round(0.0, -4.2, 4.7, t)]),
        hull(&[ball(0.0, 1.8, 2.5, [0.8, 0.8, t]), ball(0.0, 4.7, 1.7, [1.15, 0.8, t])]),
        // ruffled throat
        hull(&[round(0.0, -2.3, 4.3, 0.6), round(0.0, -2.5, 3.3, t)]),
    ];
    for s in [-1.0, 1.0] {
        let wing = [ball(s * 1.05, -0.7, 3.6, [0.75, 1.0, 1.05]), ball(s * 0.75, 3.7, 2.3, [0.5, 0.6, t])];
        parts.push(hull(&wing));
        parts.push(cyl(s * 0.65, 0.1, -0.3, cfg.pick(0.45, 0.6), 2.6, 10));
        parts.push(bx(s * 0.65 - 0.45, s * 0.65 + 0.45, -1.1, 0.7, -0.3, 0.45));
    }
    union(&parts)
}

/// Chain that hangs from p over the length l.
pub fn hanging_chain(cfg: &Cfg, p: V3, l: f64) -> Manifold {
    let (r, wire) = cfg.choose((0.62, 0.36), (0.75, 0.55));
    let link = torus(r, wire, 8, 14).rotate(90.0, 0.0, 0.0).scale(1.0, 1.0, 1.5);
    let n = (l / (2.0 * r * 1.5)).round().max(1.0) as usize;
    // the core keeps the links in one piece
    let mut parts = vec![cyl(p[0], p[1], p[2] - l, cfg.pick(0.4, 0.55), l, 10)];
    parts.extend((0..n).map(|k| at(&link.rotate(0.0, 0.0, 90.0 * (k % 2) as f64), p - v(0.0, 0.0, l * (k as f64 + 0.5) / n as f64))));
    union(&parts)
}

/// Height of `cage` from its floor to the top of its ring.
pub fn cage_top(r: f64, h: f64) -> f64 {
    h + 0.8 * r + 1.0
}

/// Iron cage of radius r on z = 0 with what is left of its last guest; the bars are h high and meet over it.
pub fn cage(cfg: &Cfg, r: f64, h: f64) -> Manifold {
    let (b, n) = cfg.choose((0.45, 10), (0.65, 7));
    let hoop = |z: f64| &cyl(0.0, 0.0, z, r, 1.0, cfg.seg(40)) - &cyl(0.0, 0.0, z - 1.0, r - 2.2 * b, 3.0, cfg.seg(40));
    let q = r - 1.1 * b;
    let mut parts = vec![cyl(0.0, 0.0, 0.0, r, 1.2, cfg.seg(40)), hoop(h * 0.5), hoop(h - 0.6)];
    for k in 0..n {
        let a = (360.0 * (k as f64 + 0.5) / n as f64 - 90.0).to_radians();
        let p = |f: f64, z: f64| v(f * q * a.cos(), f * q * a.sin(), z);
        parts.push(rope(&[p(1.0, 0.5), p(1.0, h), p(0.72, h + 0.5 * r), p(0.0, h + 0.8 * r)], b));
    }
    let top = h + 0.8 * r;
    parts.push(sphere(1.0, 16).translate(0.0, 0.0, top));
    // lock
    parts.push(bx(-1.0, 1.0, -r - 0.5, -r + 2.0 * b, h * 0.5 - 0.7, h * 0.5 + 1.7));
    // slumped against the bars: spine, ribs, skull; shin bones on the floor
    let y = q - 1.2;
    let bone = cfg.pick(0.45, 0.6);
    parts.push(rope(&[v(0.0, y - 0.6, 0.9), v(0.0, y, 3.0), v(0.0, y - 0.5, 6.2)], bone * 1.2));
    for (z, w) in [(3.4, 1.3), (4.7, 1.5)] {
        parts.push(rope(&[v(-w * 0.8, y - 1.7, z - 0.5), v(-w, y - 0.6, z), v(0.0, y, z + 0.1), v(w, y - 0.6, z), v(w * 0.8, y - 1.7, z - 0.5)], bone));
    }
    parts.push(skull(0.0, y - 1.2, 5.6, 1.15, 14.0));
    parts.push(rod(v(-1.6, -1.8, 1.4), v(-0.5, 0.9, 1.4), bone, 10));
    parts.push(rod(v(1.7, -1.4, 1.4), v(0.4, 1.1, 1.4), bone, 10));
    union(&parts)
}

/// Noose on a rope from p down to the foot of the loop, l below; the loop lies in the plane of x and z.
pub fn noose(cfg: &Cfg, p: V3, l: f64) -> Manifold {
    let r = cfg.pick(0.5, 0.7);
    let (loop_r, coil) = (1.5, 2.6);
    let hi = p[2] - l + 2.0 * r + 3.0 * loop_r;
    let ring = torus(loop_r, r, 10, 28).rotate(90.0, 0.0, 0.0).scale(1.0, 1.0, 1.25);
    let mut parts = vec![cyl(p[0], p[1], hi, r, p[2] - hi, 12), at(&ring, v(p[0], p[1], p[2] - l + 1.25 * (loop_r + r)))];
    let turns = cfg.choose(4, 3);
    let pitch = coil / turns as f64;
    let z0 = p[2] - l + 1.25 * (2.0 * loop_r + r);
    parts.push(cyl(p[0], p[1], z0 - 0.4, 0.95, coil + 0.4, 16));
    parts.extend((0..turns).map(|k| at(&sphere(1.0, 16).scale(1.2, 1.2, pitch * 0.55), v(p[0], p[1], z0 + pitch * (k as f64 + 0.5)))));
    parts.push(rod(v(p[0], p[1], z0 + coil - 0.2), v(p[0], p[1], hi + 1.0), r, 12));
    union(&parts)
}

/// Pillory on a step, 14 mm wide: two posts, a hinged board with holes for neck and hands, a small roof.
pub fn pillory(cfg: &Cfg) -> Manifold {
    let g = cfg.pick(0.2, 0.32);
    let (z0, z1, zm) = (17.6, 25.0, 21.0);
    let joints = [-1.4, 1.2].map(|y| bx(-8.0, 8.0, y - g, y + g, 1.8, 3.0));
    let step = diff(&bx(-7.0, 7.0, -4.0, 3.6, -0.4, 2.2), &joints);
    let holes = [(-3.7, 1.0), (0.0, 1.8), (3.7, 1.0)].map(|(x, r)| cyl_y(x, zm, r, -3.0, 3.0, 28));
    let split = [-1.0, 1.0].map(|s: f64| bx(-5.4, 5.4, (s * 1.0).min(s * 0.65), (s * 1.0).max(s * 0.65), zm - g, zm + g));
    let board = diff(&bx(-6.0, 6.0, -0.95, 0.95, z0, z1), &[holes.to_vec(), split.to_vec()].concat());
    let mut parts = vec![step, board];
    for s in [-1.0, 1.0] {
        let x = s * 5.6;
        parts.push(bx(x - 1.1, x + 1.1, -1.1, 1.1, 2.0, 28.4));
        // struts before and behind
        for d in [-1.0, 1.0] {
            parts.push(prism(&[[d * 1.0, 6.4], [d * 1.0, 4.2], [d * 3.0, 2.1], [d * 3.4, 2.1], [d * 3.4, 3.0]], x - 0.7, x + 0.7));
        }
        // hinge and hasp
        parts.push(bx(x - 0.8, x + 0.8, -1.7, 0.0, zm - 1.4, zm + 1.4));
    }
    let ridge = prism(&[[-2.6, 27.4], [-2.6, 28.0], [0.0, 30.4], [2.6, 28.0], [2.6, 27.4], [0.0, 28.4]], -7.4, 7.4);
    parts.push(ridge);
    union(&parts)
}

/// Post with a roofed board of proclamations, nailed over one another; its top is level at z = 31.
pub fn notice_post(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (z0, z1) = (16.6, 27.4);
    let g = cfg.pick(0.17, 0.28);
    let y = -1.1;
    let grooves = [20.2, 23.8].map(|z| bx(-7.0, 7.0, y - 2.4, y - 0.9, z - g, z + g));
    let mut parts = vec![
        // stones packed round the foot
        hull(&[cyl(0.0, 0.0, -0.4, 3.0, 0.8, 9), cyl(0.0, 0.0, 0.8, 2.0, 0.8, 9)]),
        bx(-1.2, 1.2, -1.2, 1.2, -0.4, 31.0),
        diff(&bx(-6.2, 6.2, y - 1.2, 0.0, z0, z1), &grooves),
        bx(-6.8, 6.8, y - 1.6, 0.3, z0 - 0.9, z0 + 0.7),
    ];
    parts.extend([-1.0, 1.0].map(|s| rod(v(s * 0.6, 0.0, 11.6), v(s * 4.6, -0.9, z0), cfg.pick(0.7, 0.85), 12)));
    // sheets [x, z, width, height]
    let sheets = [[-3.7, 23.0, 3.8, 5.6], [0.9, 23.8, 4.4, 5.0], [4.4, 21.0, 2.8, 4.6], [-0.6, 19.6, 3.4, 3.8]];
    for (k, [x, z, w, h]) in sheets.into_iter().enumerate() {
        let (a, b) = (y - 1.55 - 0.12 * k as f64, y - 1.0);
        let page = bx(-w / 2.0, w / 2.0, a, b, -h / 2.0, h / 2.0);
        let mut m = page;
        if !cfg.fdm {
            let rows = ((h - 1.6) / 0.95) as usize;
            let lines: Vec<Manifold> = (0..rows)
                .map(|i| {
                    let z = h / 2.0 - 1.3 - 0.95 * i as f64;
                    let end = if i + 1 == rows { 0.1 } else { w / 2.0 - 0.5 };
                    bx(0.5 - w / 2.0, end, a - 1.0, a + 0.25, z - 0.18, z + 0.18)
                })
                .collect();
            m = diff(&m, &lines);
            m = &m + &sphere(0.42, 10).translate(0.0, a, h / 2.0 - 0.6);
        }
        // a seal
        if k == 1 {
            m = &m + &cyl_y(w / 2.0 - 1.0, 1.0 - h / 2.0, 0.65, a - 0.4, b, 14);
        }
        parts.push(m.rotate(0.0, rng.uniform(-7.0, 7.0), 0.0).translate(x, 0.0, z));
    }
    parts.push(prism(&[[-4.6, 26.6], [-4.6, 27.4], [0.0, 31.0], [3.0, 28.6], [3.0, 27.8], [0.0, 29.6], [-1.0, 28.8]], -7.6, 7.6));
    parts.push(prism(&[[-3.4, 27.6], [-1.0, 27.0], [-1.0, 29.4]], -6.0, 6.0));
    union(&parts)
}

/// String of garlic on a face along the points [u, z], its bulbs to both sides in turn; a knot at each end.
pub fn garlic(cfg: &Cfg, path: &[[f64; 2]]) -> Manifold {
    let (r, pitch, cord) = cfg.choose((0.95, 1.55, 0.5), (1.2, 2.1, 0.65));
    let y = -0.45;
    let to = |p: [f64; 2]| v(p[0], y, p[1]);
    let bulb = hull(&[sphere(r, 14), sphere(cfg.pick(0.35, 0.55), 10).translate(0.0, -0.1, r * 1.35)]);
    let mut parts = vec![rope(&path.iter().map(|&p| to(p)).collect::<Vec<_>>(), cord)];
    parts.extend([path[0], path[path.len() - 1]].map(|p| at(&sphere(cord * 1.5, 12), to(p))));
    let (mut left, mut side) = (pitch * 0.8, 1.0);
    for q in path.windows(2) {
        let (a, b) = (to(q[0]), to(q[1]));
        let (l, d) = ((b - a).len(), (b - a).unit());
        while left < l {
            // off the cord, square to it
            let c = a + d * left + v(-d[2], 0.0, d[0]) * (side * r * 0.85) - v(0.0, 0.25, 0.0);
            parts.push(at(&bulb.rotate(0.0, side * 24.0 * d[2].abs(), 0.0), c));
            side = -side;
            left += pitch;
        }
        left -= l;
    }
    union(&parts)
}

/// Radius of `raven_sign`.
pub const SIGN_R: f64 = 4.8;

/// Round signboard in the plane x = 0, its middle at the origin: a black raven on a dead branch, on both sides.
pub fn raven_sign(cfg: &Cfg) -> Manifold {
    let s = SIGN_R / 5.2;
    let disc = |r: f64, t: f64| cyl_x(0.0, 0.0, r, -t, t, cfg.seg(56));
    let bird = [
        [-3.9, 1.5], [-2.3, 1.1], [-1.9, 0.6], [-1.8, -0.4], [-0.9, -1.6], [0.4, -2.0], [1.7, -1.9], [3.2, -3.0], [4.1, -2.4], [1.7, 0.4],
        [0.3, 1.8], [-0.5, 2.8], [-1.6, 3.0], [-2.4, 2.3],
    ];
    let bird = prism(&bird.map(|p| [p[0] * s, p[1] * s]), -1.15, 1.15);
    let eye = cyl_x(-1.5 * s, 2.1 * s, 0.4, 0.8, 2.0, 10);
    let line = |a: [f64; 2], b: [f64; 2]| {
        let e = |p: [f64; 2]| cyl_x(p[0] * s, p[1] * s, cfg.pick(0.4, 0.55), -1.1, 1.1, 12);
        hull(&[e(a), e(b)])
    };
    let mut parts = vec![disc(SIGN_R, 0.7), &disc(SIGN_R, 1.1) - &disc(SIGN_R - 0.9, 3.0), diff(&bird, &[eye.clone(), eye.mirror([1.0, 0.0, 0.0])])];
    // branch with twigs, legs
    parts.extend([line([-3.6, -3.0], [2.4, -3.9]), line([-3.0, -3.1], [-3.8, -1.6]), line([-0.4, -1.8], [-0.6, -3.4]), line([0.6, -1.9], [0.6, -3.5])]);
    union(&parts)
}

/// Lantern on a bracket from a face at (0, 0, 0), its body in front of the face and below the arm. One that hangs from a point:
/// `gothic_outskirts::hung_lantern`.
pub fn wall_lantern(cfg: &Cfg) -> Manifold {
    let (r, y) = (cfg.pick(0.6, 0.75), -3.6);
    let six = |a: f64, b: f64, z: f64, h: f64| cone(0.0, y, z, a, b, h, 6);
    let mut glass = vec![six(1.45, 1.75, -6.3, 3.4)];
    // glazing bars
    glass.extend((0..6).map(|k| {
        let a = (60.0 * k as f64).to_radians();
        rod(v(1.45 * a.cos(), y + 1.45 * a.sin(), -6.3), v(1.75 * a.cos(), y + 1.75 * a.sin(), -2.9), cfg.pick(0.35, 0.5), 8)
    }));
    union(&[
        vec![
            bx(-0.9, 0.9, -0.5, 0.3, -3.2, 1.2),
            rod(v(0.0, 0.1, 0.0), v(0.0, y, 0.0), r, 12),
            rod(v(0.0, -0.1, -2.6), v(0.0, y * 0.65, 0.0), r, 12),
            sphere(r * 1.4, 12).translate(0.0, y, 0.0),
            cyl(0.0, y, -2.0, r, 2.0, 12),
            six(2.3, 0.7, -2.9, 1.7),
            six(1.0, 1.9, -7.2, 1.0),
        ],
        glass,
    ]
    .concat())
}

/// Spade of length l, its handle up from the origin, the blade below it.
pub fn spade(cfg: &Cfg, l: f64) -> Manifold {
    let t = cfg.pick(0.45, 0.6);
    let blade = plan(&[[-1.8, 0.0], [1.8, 0.0], [1.7, 3.0], [0.0, 4.4], [-1.7, 3.0]], -t, t).rotate(-90.0, 0.0, 0.0);
    union(&[
        blade,
        cyl(0.0, 0.0, -1.4, cfg.pick(0.6, 0.75), l + 1.0, 14),
        rod(v(-1.5, 0.0, l), v(1.5, 0.0, l), cfg.pick(0.6, 0.75), 12),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_parts_are_whole() {
        for fdm in [false, true] {
            let cfg = Cfg { fdm, ..Cfg::default() };
            let face = bx(-12.0, 12.0, 0.0, 2.4, -10.0, 20.0);
            let kinds = [Marker::Skull, Marker::Obelisk, Marker::Column, Marker::Chest, Marker::Boards, Marker::Steps];
            let mut parts: Vec<_> = kinds.map(|k| (format!("{k:?}"), marker(&cfg, k, 13.0))).to_vec();
            let named = [
                ("raven", raven(&cfg)),
                ("chain", hanging_chain(&cfg, v(0.0, 0.0, 0.0), 6.0)),
                ("cage", cage(&cfg, 4.2, 12.0)),
                ("small cage", cage(&cfg, 3.65, 11.5)),
                ("noose", noose(&cfg, v(0.0, 0.0, 0.0), 10.0)),
                ("pillory", pillory(&cfg)),
                ("notices", notice_post(&cfg, &mut Rng::new(1))),
                ("garlic", &face + &garlic(&cfg, &[[-6.0, 12.0], [-3.0, 9.0], [3.0, 9.0], [6.0, 12.0]])),
                ("sign", raven_sign(&cfg)),
                ("lantern", wall_lantern(&cfg)),
                ("spade", spade(&cfg, 13.0)),
            ];
            parts.extend(named.map(|(name, m)| (name.to_string(), m)));
            let bodies: Vec<_> = parts.iter().map(|(name, m)| (name, m.decompose().len())).filter(|p| p.1 != 1).collect();
            assert!(bodies.is_empty(), "fdm {fdm}: {bodies:?}");
        }
    }

    #[test]
    fn parts_keep_their_measures() {
        let cfg = Cfg::default();
        let bounds = |m: &Manifold| crate::kits::village::bounds(m);
        let c = bounds(&cage(&cfg, 4.2, 12.0));
        assert!((c[5] - cage_top(4.2, 12.0)).abs() < 0.3 && c[2].abs() < 1e-6, "{c:?}");
        let n = bounds(&noose(&cfg, v(0.0, 0.0, 0.0), 10.0));
        assert!(n[5].abs() < 0.01 && (n[2] + 10.0).abs() < 0.1, "{n:?}");
        let post = bounds(&notice_post(&cfg, &mut Rng::new(1)));
        assert!((post[5] - 31.0).abs() < 1e-6, "{post:?}");
        let sign = bounds(&raven_sign(&cfg));
        assert!(sign[4] - sign[1] < 2.0 * SIGN_R + 0.1, "{sign:?}");
    }
}
