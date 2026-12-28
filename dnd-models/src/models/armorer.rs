//! Armorer (#1775), Medium NPC, 25 mm base: a dwarf woman who judges a breastplate by its ring. She has struck it once, the
//! planishing hammer is just off the steel again, and she listens with her eyes shut and her ear at the shoulder of the plate.
//! Chin cropped short because of the sparks, two thick braids, a leather apron full of burn holes.
//! A mouse has taken a rivet from the keg and waits until she looks away.
use crate::bases::base_dims;
use crate::geom::{linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::sculpt::bump;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Func, Op, Sphere, Tube};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// Flagstones of the forge, above the base top.
const FLOOR: f64 = 0.4;
/// Top of the block that carries the stake anvil.
const BLOCK: f64 = 4.6;
/// The keg of rivets.
const KEG: [f64; 2] = [-5.9, -5.5];
const SIDES: [f64; 2] = [-1.0, 1.0];

fn stand() -> Local {
    Local(at(-2.4, 1.4, FLOOR), rot(0.0, 0.0, 15.0), 1.0)
}

/// Trunk, bent a little forward and toward the plate. Heights in it are those over the floor.
fn trunk() -> Local {
    let b = stand();
    let m = b.r * rot(8.0, 5.0, 0.0);
    Local(b.p(0.0, 0.0, 6.5) - m * v(0.0, 0.0, 6.5), m, 1.0)
}

/// Her head, laid over to the left so that the ear is at the steel.
fn skull() -> Local {
    Local(trunk().p(-0.1, -0.9, 14.6), stand().r * rot(8.0, 21.0, 6.0), 1.1)
}

/// The breastplate: its front is -y, z = 0 in the middle of its height.
fn steel() -> Local {
    let b = stand();
    Local(b.p(5.25, -3.25, 10.6), b.r * rot(0.0, 0.0, -20.0), 1.0)
}

/// Middle of the hammer head, the direction of the blow, the direction from the head to the end of the handle.
fn hammer_line() -> (V3, V3, V3) {
    let (b, s) = (stand(), steel());
    let blow = s.dir(0.0, 1.0, 0.0);
    (s.p(0.1, -4.55, 0.5), blow, b.dir(-0.94, 0.35, -0.12).perp(blow).unit())
}

fn flags(cfg: &Cfg) -> Vec<Op> {
    let (hump, wide) = (Noise2::new(1.3, 352), cfg.pick(0.3, 0.42));
    let mut o = vec![ground(base_dims(DIAM).2, 1.0, move |x, y| {
        let row = ((y + 1.1) / 4.3).floor();
        let edge = |a: f64, w: f64| { let q = modulo(a, w); q.min(w - q) };
        let joint = edge(y + 1.1, 4.3).min(edge(x + 2.9 * modulo(row, 2.0) + 0.8 * row, 5.7));
        FLOOR + 0.07 * hump.at(x, y) + 0.05 * (2.3 * row + 1.7 * ((x + 2.9 * modulo(row, 2.0)) / 5.7).floor()).sin() - 0.3 * bump(joint, wide)
    })];
    // rivets that missed the keg: most on their heads
    for (x, y, a) in [(-2.6, -8.7, 0.3), (0.9, -7.2, 1.9), (3.7, -7.6, 4.0), (6.7, -5.6, 2.6), (-8.6, -2.3, 5.1), (0.2, -9.9, 0.9)] {
        o.extend(rivet(cfg, at(x, y, FLOOR), v(f64::cos(a), f64::sin(a), 0.0)));
    }
    o
}

/// Rivet lying on its side: head and shank.
fn rivet(cfg: &Cfg, c: V3, d: V3) -> Vec<Op> {
    let r = cfg.pick(0.27, 0.42);
    let c = c + UP * 0.22;
    vec![add(Ellipsoid(c, v(0.5, 0.5, 0.42), M3::ID), 0.05), add(Cone(c, c + d * 1.15, r, r), 0.05)]
}

/// Cap of the helm, the arming stand under it, shoulder plates on the arms of the stand.
fn armor_stand(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-6.2, 6.2, FLOOR), rot(0.0, 0.0, 45.0), 1.0); // its arms along the edge of the base
    let r = cfg.pick(0.62, 0.7);
    let mut o = vec![add(l.cone([0.0, 0.0, 0.2], [0.0, 0.0, 12.6], r, r), 0.05), add(l.cone([-2.9, 0.0, 9.7], [2.9, 0.0, 9.7], r * 0.9, r * 0.9), 0.08)];
    for a in [35.0f64, 145.0] {
        // crossed feet, a brace on each
        let (s, c) = a.to_radians().sin_cos();
        let (w, m) = (3.0, l.r * rot(0.0, 0.0, a));
        o.push(add(Cuboid(l.p(0.0, 0.0, 0.4), v(w, 0.55, 0.5), 0.12, m), 0.03));
        for k in SIDES {
            o.push(add(l.cone([k * c * 2.0, k * s * 2.0, 0.7], [0.0, 0.0, 3.0], r * 0.7, r * 0.7), 0.05));
        }
    }
    for s in SIDES {
        // three lames each, the lower one under the upper one
        for k in [2.0, 1.0, 0.0] {
            let c = [s * (2.55 + 0.22 * k), 0.0, 9.75 - 0.85 * k];
            o.push(add(Clip(l.ell(c, [1.35, 1.5, 1.15]), l.cuboid([c[0], 0.0, c[2] + 0.6], [1.6, 1.7, 0.85], 0.1), 0.12), 0.02));
        }
        if !cfg.fdm {
            for y in [-1.0, 1.0] {
                o.push(add(l.sphere([s * 3.1, y, 9.95], 0.22), 0.03));
            }
        }
    }

    // helm: dome with a ridge, brow band, spectacle guard, cheek plates
    let h = Local(l.p(0.0, 0.0, 12.3), l.r * rot(-4.0, 0.0, -32.0), 1.0);
    o.push(add(union![0.3; Clip(h.ell([0.0, 0.0, 0.9], [2.0, 2.2, 2.35]), h.cuboid([0.0, 0.0, 2.0], [2.6, 2.8, 2.0], 0.1), 0.1), h.ell([0.0, 0.35, 0.2], [1.75, 1.75, 1.4])], 0.05));
    for s in SIDES {
        o.push(add(h.ell_r([s * 1.62, -0.75, -0.75], [0.5, 0.95, 1.35], rot(0.0, s * 8.0, 0.0)), 0.06));
    }
    o.push(sub(h.ell([0.0, -2.0, -0.5], [1.15, 1.25, 1.1]), 0.08)); // open face
    let brow = |x: f64, z: f64| { let y = -2.24 * (1.0 - (x / 2.1).powi(2)).max(0.0).sqrt(); h.p(x, y, z) };
    for s in SIDES {
        o.push(add(hoop(brow(s * 0.8, 0.3) + h.dir(0.0, -1.0, 0.0) * 0.02, h.dir(s * 0.35, -1.0, 0.0), 0.62, cfg.pick(0.27, 0.36)), 0.05));
    }
    o.push(add(curve(&[brow(0.0, 0.7), h.p(0.0, -2.55, -0.1), h.p(0.0, -2.5, -1.0)], &[cfg.pick(0.32, 0.45), cfg.pick(0.36, 0.5)]), 0.06));
    let ring = |a: f64| h.p(2.05 * a.sin(), -2.25 * a.cos(), 0.95);
    o.push(add(Tube::new(&linspace(0.0, TAU, 41).map(ring).collect::<Vec<_>>(), &[cfg.pick(0.34, 0.45); 41], true), 0.05));
    let ridge: Vec<V3> = linspace(-85.0, 85.0, 15).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); h.p(0.0, 2.25 * s, 0.9 + 2.4 * c) }).collect();
    o.push(add(Tube::new(&ridge, &[cfg.pick(0.32, 0.45); 15], true), 0.08));
    for a in round(cfg.choose(12, 8), 0.26) {
        o.push(add(Sphere(ring(a) + (ring(a) - h.p(0.0, 0.0, 0.95)).unit() * 0.28, cfg.pick(0.22, 0.32)), 0.03));
    }
    o
}

/// Block, stake and the breastplate that hangs over it.
fn work(cfg: &Cfg) -> Vec<Op> {
    let s = steel();
    let foot = s.c - UP * (s.c[2] - H - FLOOR);
    let bark = Noise3::new(0.9, 41);
    let hi = BLOCK - FLOOR;
    let mut o = vec![
        add(Displace(Disc(foot - UP * 0.3, foot + UP * hi, 2.3, 0.2), move |p: V3| 0.12 * bark.at(v(p[0] * 2.0, p[1] * 2.0, p[2] * 0.35)), 0.2), 0.05),
        // stake: square shank, neck, mushroom head
        add(Cuboid(foot + UP * (hi + 0.2), v(1.0, 1.0, 0.4), 0.12, s.r), 0.04),
        add(Cone(foot + UP * hi, s.p(0.0, -0.1, -1.6), 0.95, 0.68), 0.05),
        add(Cone(s.p(0.0, -0.1, -1.6), s.p(0.0, -0.8, -0.3), 0.7, 0.85), 0.2),
        add(s.ell([0.0, -1.0, -0.2], [1.45, 1.15, 1.0]), 0.25),
    ];
    for z in [0.8, hi - 0.8] {
        o.push(add(hoop(foot + UP * z, UP, 2.24, cfg.pick(0.36, 0.45)), 0.04));
    }
    for r in [1.35, 1.85] {
        o.push(sub(hoop(foot + UP * hi, UP, r, cfg.pick(0.09, 0.14)), 0.03)); // year rings
    }

    let g = || Gown {
        rows: vec![
            [-3.9, 3.05, 2.2, 0.0, 0.0],
            [-3.0, 2.5, 1.85, 0.0, 0.0],
            [-1.4, 2.7, 2.2, 0.0, 0.0],
            [0.6, 3.0, 2.45, 0.0, 0.0],
            [2.2, 2.85, 2.1, 0.0, 0.0],
            [3.4, 2.5, 1.5, 0.0, 0.0],
            [3.9, 2.3, 1.2, 0.0, 0.0],
        ],
        // keel down the middle
        folds: |a: f64, z: f64| 0.28 * (-(a / 0.13).powi(2)).exp() * ((3.0 - z) / 1.5).clamp(0.0, 1.0),
        frame: steel(),
    };
    let out = |c: [f64; 3], r: [f64; 3]| move |q: V3| { let k = ((q[0] - c[0]) / r[0]).hypot((q[1] - c[1]) / r[1]).hypot((q[2] - c[2]) / r[2]); (1.0 - k) * r[0].min(r[2]) };
    let (neck, left, right) = (out([0.0, -1.0, 4.4], [1.45, 3.0, 1.9]), out([3.2, -0.3, 2.5], [1.05, 2.3, 1.7]), out([-3.2, -0.3, 2.5], [1.05, 2.3, 1.7]));
    o.push(add(shell(g(), cfg.pick(0.48, 0.62), move |q| (q[1] + 0.05).max(neck(q)).max(left(q)).max(right(q))), 0.02));
    let g = g();
    // rolled edge at the neck, a band above the flare of the waist, a line inside each arm hole
    let r = cfg.pick(0.29, 0.42);
    let neckline: Vec<V3> = linspace(-1.0, 1.0, 15)
        .map(|t: f64| { let x = 1.42 * t; let z = (4.4 - 1.86 * (1.0 - t * t).max(0.0).sqrt()).min(3.7); let (w, d) = (interp(z, &[(2.2, 2.85), (3.4, 2.5), (3.9, 2.3)]), interp(z, &[(2.2, 2.1), (3.4, 1.5), (3.9, 1.2)])); s.p(x, -d * (1.0 - (x / w).powi(2)).sqrt(), z) })
        .collect();
    o.push(add(Tube::new(&neckline, &[r; 15], true), 0.05));
    for z in cfg.choose(vec![-3.0, -2.55], vec![-2.9]) {
        o.push(add(Tube::new(&linspace(-0.97, 0.97, 25).map(|t| g.on(90.0 * t, z, 0.0).0).collect::<Vec<_>>(), &[r; 25], true), 0.05));
    }
    o.push(add(Tube::new(&linspace(-0.97, 0.97, 25).map(|t| g.on(90.0 * t, -3.75, -0.1).0).collect::<Vec<_>>(), &[r * 1.1; 25], true), 0.05));
    for k in SIDES {
        for a in cfg.choose(vec![14.0, 28.0, 42.0, 56.0, 70.0], vec![22.0, 50.0]) {
            o.push(add(Sphere(g.on(k * a, -3.4, 0.02).0, cfg.pick(0.23, 0.34)), 0.03));
        }
        // buckle of the shoulder strap
        let (c, n) = g.on(k * 48.0, 3.45, 0.1);
        o.push(add(hoop(c, n, 0.42, cfg.pick(0.25, 0.36)), 0.04));
        if !cfg.fdm {
            // two chased lines from the arm hole to the keel
            for dz in [0.0, 0.45] {
                o.push(sub(curve(&g.line(&[(k * 52.0, 1.5 - dz), (k * 30.0, 0.2 - dz), (k * 9.0, -1.6 - dz)], 0.02), &[0.09]), 0.03));
            }
        }
    }
    o
}

/// Planishing hammer: two round polished faces on a slim body.
fn hammer(cfg: &Cfg) -> Vec<Op> {
    let (c, blow, haft) = hammer_line();
    let r = cfg.r_haft(0.42);
    let mut o = vec![
        add(Cone(c - blow * 0.9, c + blow * 0.9, 0.6, 0.6), 0.03),
        add(Cone(c - haft * 0.95, c + haft * 5.6, r, r * 1.1), 0.05),
        add(Sphere(c + haft * 5.6, r * 1.35), 0.12),
    ];
    for s in SIDES {
        o.push(add(Disc(c + blow * (s * 0.65), c + blow * (s * 1.2), 0.86, 0.12), 0.06));
    }
    o
}

fn legs(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let mut o = vec![add(b.ell([0.0, 0.1, 6.3], [3.0, 2.5, 1.7]), 0.1)];
    for (s, ankle, toe) in [(-1.0, [-2.0, 0.6], [-0.4, -1.0]), (1.0, [1.9, -0.5], [0.15, -1.0])] {
        let hip = b.p(s * 1.5, 0.1, 6.2);
        let (k, a) = two_bone(hip, b.p(ankle[0], ankle[1], 1.15), 2.85, 2.85, b.dir(s * 0.3, -1.0, 0.0));
        let d = (a - k).unit();
        o.push(add(union![0.5; Cone(hip, k, 1.75, 1.42), Cone(k, a, 1.42, 1.1)], 0.3));
        o.push(add(Cone(mix(k, a, 0.35), a, 1.45, 1.12), 0.08));
        o.push(add(hoop(mix(k, a, 0.35), d, 1.34, cfg.pick(0.34, 0.46)), 0.08));
        o.extend(shoe(a, b.dir(toe[0], toe[1], 0.0), 1.08));
        // steel cap on the toe
        o.push(add(b.ell_r([ankle[0] + toe[0] * 1.9, ankle[1] - 2.0, 0.62], [0.92, 0.95, 0.62], rot(0.0, 0.0, toe[0] * 50.0)), 0.04));
    }
    o
}

/// Shirt, the burned apron with its string, tongs in the string.
fn clothes(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let mut o = Vec::new();
    let shirt = Gown {
        rows: vec![[5.6, 3.05, 2.55, 0.0, 0.0], [7.4, 3.0, 2.5, 0.0, 0.0], [9.3, 3.3, 2.5, 0.0, 0.0], [11.0, 3.4, 2.2, 0.0, 0.1], [12.2, 2.4, 1.7, 0.0, 0.1], [13.0, 1.45, 1.35, 0.0, -0.1]],
        folds: |a: f64, z: f64| 0.09 * ((9.5 - z) / 2.0).clamp(0.0, 1.0) * (10.0 * a + 1.5 * (2.0 * a).sin()).cos(),
        frame: t,
    };
    o.push(add(shirt, 0.35));
    for s in SIDES {
        o.push(add(t.ell([s * 1.3, -1.75, 9.6], [1.4, 1.1, 1.25]), 0.5));
        o.push(add(t.tube(&[[0.0, 1.2, 12.8], [s * 1.35, 0.5, 12.8], [s * 1.1, -1.0, 12.3], [s * 0.25, -1.8, 11.6]], &[cfg.pick(0.36, 0.48)]), 0.1)); // collar
    }

    let wall = cfg.pick(0.65, 0.85);
    let skirt = || Gown {
        rows: vec![[2.0, 3.9, 3.5, 0.0, -0.2], [4.2, 3.75, 3.35, 0.0, -0.15], [6.3, 3.45, 3.1, 0.0, -0.05], [7.7, 3.25, 2.8, 0.0, 0.0]],
        folds: |a: f64, z: f64| 0.14 * ((6.5 - z) / 2.5).clamp(0.0, 1.0) * (6.0 * a + 0.8).cos(),
        frame: stand(),
    };
    let bib = || Gown {
        rows: vec![[6.9, 3.2, 2.75, 0.0, 0.0], [8.0, 3.3, 2.85, 0.0, 0.0], [9.5, 3.55, 3.2, 0.0, 0.0], [10.8, 3.5, 2.95, 0.0, 0.0], [11.5, 3.3, 2.5, 0.0, 0.0]],
        folds: |_, _| 0.0,
        frame: trunk(),
    };
    o.push(add(shell(skirt(), wall, |q: V3| (q[0].abs() - interp(q[2], &[(2.0, 3.35), (7.7, 2.9)])).max(q[1] + 0.8)), 0.05));
    o.push(add(shell(bib(), wall, |q: V3| (q[0].abs() - interp(q[2], &[(7.3, 2.5), (11.3, 1.65)])).max(q[1] + 0.8)), 0.05));
    let (skirt, bib) = (skirt(), bib());
    let seam = cfg.pick(0.3, 0.44);
    o.push(add(curve(&linspace(-54.0, 54.0, 13).map(|a| skirt.on(a, 2.25, -0.05).0).collect::<Vec<_>>(), &[seam]), 0.08));
    o.push(add(curve(&bib.line(&[(-27.0, 11.2), (0.0, 11.25), (27.0, 11.2)], 0.0), &[seam]), 0.08));
    o.push(add(bib.band(-180.0, 180.0, 7.4, 0.02, cfg.pick(0.38, 0.5)), 0.08));
    // pocket with a scriber and a punch
    let pocket: Vec<V3> = [(8.0, 6.3), (9.0, 4.4), (20.0, 4.1), (33.0, 4.4), (34.0, 6.3), (21.0, 6.2), (8.0, 6.3)].map(|(a, z)| skirt.on(a, z, 0.02).0).to_vec();
    o.push(add(Tube::new(&pocket, &[cfg.pick(0.25, 0.37); 7], true), 0.06));
    for (a, h) in cfg.choose(vec![(15.0, 1.3), (26.0, 0.9)], vec![(20.0, 1.1)]) {
        let (c, r) = (skirt.on(a, 6.0, 0.2).0, cfg.pick(0.34, 0.5));
        o.push(add(Cone(c, c + UP * h, r, r), 0.05));
    }
    // burned by sparks: holes with a curled rim
    for (a, z, r) in cfg.choose(vec![(-34.0, 5.6, 0.34), (-22.0, 3.4, 0.42), (-12.0, 5.2, 0.27), (-6.0, 3.0, 0.3), (-40.0, 3.6, 0.27), (3.0, 4.6, 0.24), (42.0, 3.2, 0.3)], vec![(-28.0, 5.0, 0.42), (-14.0, 3.4, 0.46)]) {
        let (c, n) = skirt.on(a, z, 0.0);
        if !cfg.fdm {
            o.push(add(hoop(c, n, r + 0.08, 0.17), 0.05));
        }
        o.push(sub(Cone(c + n * 0.4, c - n * (0.6 * wall), r, r * 0.8), 0.04));
    }
    for (a, z, r) in cfg.choose(vec![(-14.0, 9.9, 0.27), (10.0, 8.9, 0.3), (2.0, 10.5, 0.22)], vec![(8.0, 9.2, 0.4)]) {
        let (c, n) = bib.on(a, z, 0.0);
        o.push(sub(Cone(c + n * 0.4, c - n * (0.6 * wall), r, r * 0.8), 0.04));
    }
    for s in SIDES {
        // straps over the shoulders to the string, bow behind
        let r = cfg.pick(0.36, 0.5);
        o.push(add(t.tube(&[[s * 1.4, -2.3, 11.2], [s * 1.75, -1.1, 12.3], [s * 1.7, 0.6, 12.5], [s * 1.5, 2.1, 11.2], [s * 1.0, 2.6, 9.0], [s * 0.6, 2.8, 7.4]], &[r]), 0.12));
        o.push(add(t.tube(&[[0.0, 2.8, 7.4], [s * 1.0, 3.3, 8.2], [s * 1.75, 3.05, 7.5], [s * 0.9, 3.0, 7.0], [0.0, 2.8, 7.4]], &[r * 0.9]), 0.06));
        o.push(add(t.tube(&[[0.0, 2.8, 7.4], [s * 0.6, 3.2, 6.2], [s * 0.95, 3.2, 5.0]], &[cfg.pick(0.36, 0.5)]), 0.08));
    }

    // tongs through the string at the right hip
    let q = Local(b.p(-3.65, -0.3, 5.6), b.r * rot(4.0, 6.0, 10.0), 1.0);
    let r = cfg.pick(0.33, 0.48);
    for s in SIDES {
        o.push(add(q.tube(&[[0.0, s * 0.62, 3.6], [0.05, s * 0.5, 1.6], [0.0, 0.0, 0.0], [0.0, -s * 0.62, -0.8], [0.0, -s * 0.22, -2.0]], &[r]), 0.05));
    }
    o.push(add(Disc(q.p(-0.5, 0.0, 0.0), q.p(0.5, 0.0, 0.0), 0.52, 0.1), 0.05));
    o.push(add(hoop(q.p(0.0, 0.0, 1.8), q.dir(0.0, 0.0, 1.0), 0.72, cfg.pick(0.29, 0.42)), 0.06));
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let (b, t, s) = (stand(), trunk(), steel());
    let (c, _, haft) = hammer_line();
    let mut o = hammer(cfg);
    // right: the hammer; left: through the hollow of the plate, the fingers round its far edge
    let hold = c + haft * 4.1;
    let shoulder = |k: f64| t.p(k * 3.2, 0.0, 10.9);
    let far = s.p(2.72, -0.2, -0.9);
    let back = (shoulder(-1.0) - hold).perp(haft).unit();
    for (k, hand, ax, out, rh, pole) in [(-1.0, hold, haft, back, cfg.r_haft(0.44), b.dir(-1.0, -0.6, -0.3)), (1.0, far, UP, s.dir(-0.15, 1.0, 0.0), 0.36, b.dir(0.3, 0.9, -0.6))] {
        let sh = shoulder(k);
        let (e, w) = two_bone(sh, hand + out * 1.3, 3.35, 3.25, pole);
        o.extend(sleeved(cfg, sh, e, w, 1.04));
        o.push(add(Cone(w, hand + out * 0.85, 0.7, 0.68), 0.15));
        o.extend(grip(cfg, hand, ax, out, rh, 1.12, 1.0));
        // leather cuff
        let f = (w - e).unit();
        for u in cfg.choose(vec![0.68, 0.8, 0.92], vec![0.72, 0.9]) {
            o.push(add(hoop(mix(e, w, u), f, 0.72, cfg.pick(0.34, 0.44)), 0.1));
        }
    }
    o
}

/// Eyes shut, brows raised, lips a little apart; broad nose and bare square jaw. Hair parted, two thick braids.
fn head(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), skull());
    let mut o = vec![
        add(Cone(t.p(0.0, 0.1, 12.0), l.p(0.0, 0.4, -1.1), 1.5, 1.4), 0.3),
        add(l.ell([0.0, 0.1, 0.35], [1.9, 2.0, 1.95]), 0.1),
        add(l.ell([0.0, -0.65, -0.85], [1.68, 1.4, 1.35]), 0.5),
        add(l.ell([0.0, -1.4, -1.85], [0.95, 0.6, 0.5]), 0.35), // square chin
        add(l.ell([0.0, -1.62, -1.35], [0.8, 0.45, 0.45]), 0.2),
    ];
    let thin = |r: f64, f: f64| cfg.pick(r, f);
    for s in SIDES {
        o.push(add(l.ell([s * 1.15, -0.95, -1.5], [0.6, 0.75, 0.55]), 0.3)); // angle of the jaw
        o.push(add(l.ell([s * 1.05, -1.45, -0.62], [0.62, 0.55, 0.5]), 0.25)); // cheeks
        o.push(sub(l.ell([s * 0.74, -2.15, 0.12], [0.48, 0.3, 0.3]), 0.2));
        // shut lids: a smooth ball, the lashes in a curve below
        o.push(add(l.ell([s * 0.74, -1.7, 0.06], [0.46, 0.36, 0.34]), 0.05));
        o.push(add(l.tube(&[[s * 0.3, -1.95, 0.02], [s * 0.74, -2.05, -0.2], [s * 1.2, -1.75, 0.0]], &[thin(0.13, 0.22)]), 0.04));
        if !cfg.fdm {
            o.push(sub(l.tube(&[[s * 0.34, -2.0, 0.34], [s * 0.74, -2.04, 0.46], [s * 1.18, -1.8, 0.32]], &[0.07]), 0.04));
        }
        o.push(add(l.tube(&[[s * 0.3, -2.0, 0.72], [s * 0.82, -1.98, 1.0], [s * 1.42, -1.55, 0.72]], &[thin(0.24, 0.3), thin(0.25, 0.32), thin(0.15, 0.26)]), 0.08));
        o.push(add(l.sphere([s * 0.34, -2.2, -0.52], 0.25), 0.1));
        o.push(add(l.ell_r([s * 1.95, 0.05, -0.2], [thin(0.32, 0.44), 0.52, 0.72], rot(-10.0, 0.0, s * 16.0)), 0.1));
        if !cfg.fdm {
            o.push(sub(l.ell([s * 2.24, -0.1, -0.14], [0.17, 0.24, 0.4]), 0.05));
            o.push(add(hoop(l.p(s * 2.05, -0.1, -1.05), l.dir(0.0, 1.0, 0.0), 0.28, 0.16), 0.03)); // ear ring
        }
    }
    o.push(add(l.cone([0.0, -1.9, 0.3], [0.0, -2.35, -0.38], 0.24, 0.36), 0.14));
    let lip = |y: f64, z: f64, x: f64| [[-x, -1.9 - y, -1.38 + z], [0.0, -2.08 - y, -1.32 + z], [x, -1.9 - y, -1.38 + z]];
    o.push(add(l.tube(&lip(0.0, 0.14, 0.5), &[0.13, thin(0.18, 0.23), 0.13]), 0.06));
    o.push(add(l.tube(&lip(0.0, -0.2, 0.42), &[0.14, thin(0.2, 0.25), 0.14]), 0.06));
    o.push(sub(l.ell([0.0, -2.22, -1.35], [0.36, 0.2, thin(0.1, 0.14)]), 0.03));

    // hair from the parting to both sides, held by a leather band
    let (teeth, amp) = (cfg.pick(5.5, 3.2), cfg.pick(0.1, 0.09));
    let comb = move |p: V3| {
        let q = l.r.inv(p - l.c) / l.s;
        amp * (teeth * q[1] + 1.2 * q[0].abs()).sin() * (q[0].abs() / 0.5).min(1.0) + 0.22 * bump(q[0], 0.2)
    };
    o.push(add(Displace(l.ell([0.0, 0.5, 0.6], [2.08, 2.12, 2.05]), comb.clone(), 0.35), 0.06));
    o.push(add(Displace(l.ell([0.0, 1.2, -0.5], [1.85, 1.35, 1.6]), comb, 0.35), 0.3));
    let band: Vec<[f64; 3]> = linspace(-180.0, 180.0, 37).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [2.06 * s, 0.4 - 2.2 * c, 1.0 + 0.3 * c] }).collect();
    o.push(add(l.tube(&band, &[thin(0.33, 0.44)]), 0.06));

    let w = cfg.pick(0.9, 1.0);
    let right = [l.p(-1.6, 0.5, -0.9), l.p(-1.95, -0.2, -2.0), t.p(-2.05, -2.5, 11.0), t.p(-1.75, -3.4, 9.3), t.p(-1.6, -3.4, 7.4)];
    let left = [l.p(1.45, 1.2, -0.9), t.p(2.1, 1.7, 12.2), t.p(2.1, 2.6, 10.4), t.p(1.9, 2.95, 8.4), t.p(1.8, 3.1, 6.6)];
    o.extend(plait(cfg, &right, t.dir(-0.35, -1.0, 0.1), w));
    o.extend(plait(cfg, &left, t.dir(0.3, 1.0, 0.15), w));
    o
}

/// Keg full of rivets, and the mouse that has one.
fn keg(cfg: &Cfg) -> Vec<Op> {
    let c = at(KEG[0], KEG[1], FLOOR);
    let high = 3.0;
    let staves = move |p: V3| {
        let q = p - c;
        let (r, z) = (q[0].hypot(q[1]), q[2]);
        let u = modulo(q[1].atan2(q[0]) / TAU * 13.0, 1.0) - 0.5;
        let belly = 1.55 + 0.22 * (1.0 - ((z - high / 2.0) / (high / 2.0)).powi(2));
        smax((r - belly + 0.13 * bump(0.5 - u.abs(), 0.2)) * 0.9, z - high, 0.1).max(-0.3 - z)
    };
    let e = v(2.1, 2.1, 0.0);
    let mut o = vec![
        add(Func(staves, c - e - UP * 0.4, c + e + UP * (high + 0.3)), 0.05),
        sub(Disc(c + UP * (high - 0.5), c + UP * (high + 1.0), 1.55 - cfg.pick(0.42, 0.52), 0.08), 0.05),
    ];
    for z in [0.75, high - 0.7] {
        o.push(add(hoop(c + UP * z, UP, 1.68, cfg.pick(0.33, 0.42)), 0.04));
    }
    let mut rng = Rng::new(1775);
    o.push(add(Ellipsoid(c + UP * (high - 0.5), v(1.25, 1.25, 0.75), M3::ID), 0.1));
    for k in 0..cfg.choose(15, 8) {
        let (a, r) = (2.4 * k as f64, 1.0 * (k as f64 / cfg.pick(15.0, 8.0)).sqrt());
        let p = c + v(r * a.cos(), r * a.sin(), high + 0.12 - 0.25 * r * r);
        o.push(add(Sphere(p, cfg.pick(0.38, 0.5)), 0.03));
        let d = v(rng.uniform(-1.0, 1.0), rng.uniform(-1.0, 1.0), rng.uniform(0.2, 0.9)).unit();
        if k % 3 == 0 {
            o.push(add(Cone(p, p + d * 0.95, cfg.pick(0.27, 0.42), cfg.pick(0.27, 0.42)), 0.04)); // shank up
        }
    }
    let l = Local(at(-3.0, -6.6, FLOOR), rot(0.0, 0.0, 20.0), 0.95);
    o.extend(mouse(cfg, &l, &[[0.0, 0.7, 0.3], [0.7, 1.4, 0.25], [1.7, 1.2, 0.25], [2.2, 0.4, 0.25]]));
    // the shank of its rivet
    let r = cfg.pick(0.24, 0.38);
    o.push(add(l.cone([0.0, -0.72, 0.72], [0.0, -1.55, 0.95], r, r), 0.04));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = flags(cfg);
    ops.extend(armor_stand(cfg));
    ops.extend(keg(cfg));
    ops.extend(legs(cfg));
    ops.extend(clothes(cfg));
    ops.extend(head(cfg));
    ops.extend(work(cfg));
    ops.extend(arms(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}
