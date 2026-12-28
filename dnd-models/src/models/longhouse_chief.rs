//! Longhouse Chief (#1794), Medium NPC, 25 mm base: he has broken a ring from his arm and holds it out as a gift, grinning,
//! the other hand on the hilt of his sword. Red beard, the skin of a bear for a cloak, its paws tied on his chest.
//! He stands before the turf wall of his longhouse, one boot on the hearth stone. The magpie on the carved post thinks
//! that the ring is for it.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, modulo, rot, v, UP, V3};
use crate::kits::folk::*;
use crate::kits::sculpt::bump;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Func, Op, Sphere, Tube};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// Trodden earth, and the top of the hearth stone, above the base top.
const EARTH: f64 = 0.4;
const HEARTH: f64 = 1.3;
/// Middle and top of the carved post.
const POST: [f64; 2] = [-6.7, 5.4];
const POST_TOP: f64 = 18.6;
/// Radius of the ring in his hand.
const RING: f64 = 1.75;
const SIDES: [f64; 2] = [-1.0, 1.0];

/// He faces a little to his right, where the gift goes.
fn stand() -> Local {
    Local(at(0.0, 0.8, EARTH), rot(0.0, 0.0, -10.0), 1.0)
}

/// Trunk, held straight. Heights in it are those over the ground.
fn trunk() -> Local {
    let b = stand();
    let m = b.1 * rot(-3.0, 0.0, 4.0);
    Local(b.p(0.0, 0.0, 10.0) - m * v(0.0, 0.0, 10.0), m, 1.0)
}

fn skull() -> Local {
    let t = trunk();
    Local(t.p(0.0, -0.4, 19.6), t.1 * rot(6.0, -4.0, -8.0), 1.0)
}

/// The fist round the ring: its middle, the direction of the ring there, the back of the hand.
fn gift() -> (V3, V3, V3) {
    let b = stand();
    (b.p(-4.2, -5.6, 14.0), b.dir(1.0, 0.0, 0.0), b.dir(0.0, 0.5, -0.86))
}

/// Middle of the guard of the sword, and the direction of the point.
fn sword_line() -> (V3, V3) {
    let b = stand();
    (b.p(4.1, -3.0, 9.4), b.dir(0.03, 0.42, -0.9))
}

/// The bear's skin: over both shoulders, down to the ground behind.
fn skin() -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    Gown {
        rows: vec![
            [-0.2, 5.2, 3.9, 0.0, 1.5],
            [2.5, 5.1, 3.8, 0.0, 1.3],
            [6.0, 4.8, 3.5, 0.0, 1.0],
            [10.0, 4.5, 3.2, 0.0, 0.7],
            [13.5, 4.5, 2.9, 0.0, 0.5],
            [15.4, 4.2, 2.6, 0.0, 0.35],
            [16.7, 2.9, 2.1, 0.0, 0.3],
            [17.7, 1.9, 1.75, 0.0, 0.25],
        ],
        folds: |a: f64, z: f64| 0.3 * ((12.0 - z) / 9.0).clamp(0.0, 1.0) * (7.0 * a + 0.1 * z).sin(),
        frame: stand(),
    }
}

/// Where the skin ends in front: closed at the neck, thrown back behind the arms.
fn edge(z: f64) -> f64 {
    interp(z, &[(0.0, 1.0), (4.0, 0.7), (13.0, 0.5), (15.0, -0.4), (16.6, -1.4), (17.7, -1.6)])
}

fn bear(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let coat = || add(shell(skin(), cfg.pick(0.75, 0.95), |q: V3| edge(q[2]) - q[1]), 0.1);
    let bare = field(cfg, &[coat()], 0.2);
    let mut o = vec![coat()];
    let spine = [b.p(0.0, 1.5, 1.4), b.p(0.0, 1.1, 6.0), b.p(0.0, 0.8, 11.0), b.p(0.0, 0.4, 15.6)];
    let covered = move |p: V3| { let q = b.1.inv(p - b.0); q[1] > edge(q[2]) + 0.35 && q[2] > 1.6 };
    o.extend(pelt(cfg, &bare, &spine, 1.05, (0.42, 1.9), 1794, move |_, out| out * 0.04 - UP, covered));
    // ruff round the neck
    let hair = Noise3::new(0.5, 1794);
    let amp = cfg.pick(0.22, 0.14);
    o.push(add(Displace(skin().band(-180.0, 180.0, 17.0, -0.1, 0.9), move |p: V3| amp * hair.at(v(p[0], p[1], p[2] * 0.5)), 0.25), 0.2));

    // the forelegs hang over his shoulders, the paws meet on the chest under a brooch
    for s in SIDES {
        let leg = [[s * 2.7, 0.0, 16.9], [s * 2.5, -1.9, 16.0], [s * 1.75, -2.55, 14.7], [s * 0.95, -2.75, 13.3]];
        let paw = t.p(s * 0.78, -2.95, 12.7);
        let down = t.dir(-s * 0.25, -0.1, -1.0);
        let m = basis(down, t.dir(0.0, -1.0, 0.0));
        o.push(add(t.tube(&leg, &[1.05, 0.95, 0.8, 0.78]), 0.25));
        o.push(add(Ellipsoid(paw, v(0.98, 0.62, 1.05), m), 0.2));
        for x in cfg.choose(vec![-0.66, -0.22, 0.22, 0.66], vec![-0.5, 0.5]) {
            let c = paw + m.0[0] * x + down * (0.75 - 0.3 * x * x) + m.0[1] * 0.2;
            o.push(add(Sphere(c, cfg.pick(0.34, 0.48)), 0.08));
            o.push(add(Cone(c + down * 0.15, c + down * 0.95 + m.0[1] * 0.1, cfg.pick(0.27, 0.45), cfg.pick(0.2, 0.42)), 0.04));
        }
        // rows of hair down the legs
        for (u, z) in [(0.2, 16.0), (0.55, 14.9), (0.85, 13.9)] {
            for x in cfg.choose(vec![-0.5, 0.0, 0.5], vec![0.0]) {
                let c = t.p(s * (2.5 - 1.6 * u) + 0.8 * x, -2.45 - 0.8 * u - 0.1, z);
                o.push(add(Cone(c + UP * 0.4, c + down * 0.85 - m.0[1] * 0.05, cfg.pick(0.34, 0.5), cfg.pick(0.28, 0.5)), 0.12));
            }
        }
    }
    let (c, front) = (t.p(0.0, -3.0, 13.9), t.dir(0.0, -1.0, 0.0));
    o.push(add(Disc(c + front * -0.6, c + front * 0.35, 0.85, 0.15), 0.06));
    o.push(add(hoop(c + front * 0.35, front, 0.68, cfg.pick(0.25, 0.36)), 0.05));
    o.push(add(Sphere(c + front * 0.38, 0.32), 0.05));
    o
}

fn legs(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let mut o = vec![add(b.ell([0.0, 0.1, 9.4], [2.6, 2.1, 1.7]), 0.1)];
    let on_stone = HEARTH - EARTH;
    for (s, ankle, toe) in [(-1.0, [-1.8, 0.7, 1.1], [-0.35, -1.0]), (1.0, [1.9, -3.0, 1.1 + on_stone], [0.3, -1.0])] {
        let hip = b.p(s * 1.35, 0.1, 9.5);
        let (k, a) = two_bone(hip, b.p(ankle[0], ankle[1], ankle[2]), 4.35, 4.35, b.dir(s * 0.2, -1.0, 0.0));
        let d = (a - k).unit();
        o.push(add(union![0.5; Cone(hip, k, 1.7, 1.25), Cone(k, a, 1.22, 0.95), Ellipsoid(mix(k, a, 0.35) + b.dir(0.0, 1.0, 0.0) * 0.25, v(1.2, 1.2, 1.7), basis(d, UP))], 0.35));
        // leg wraps, wound from the ankle to the knee
        let m = basis(d, b.dir(0.0, -1.0, 0.0));
        let turns = cfg.pick(5.0, 3.0);
        let n = (turns * 14.0) as usize;
        let wound: Vec<V3> = linspace(0.0, 1.0, n + 1)
            .map(|u| {
                let (sn, c) = (u * turns * TAU).sin_cos();
                let r = interp(u, &[(0.0, 1.0), (0.5, 1.3), (1.0, 1.25)]);
                mix(a - d * 0.4, k + d * 0.7, u) + (m.0[0] * sn + m.0[1] * c) * r
            })
            .collect();
        o.push(add(Tube::new(&wound, &vec![cfg.pick(0.27, 0.42); n + 1], true), 0.1));
        o.extend(shoe(a, b.dir(toe[0], toe[1], 0.0), 1.0));
    }
    o
}

/// Tunic with woven borders, belt, drinking horn at the right hip.
fn clothes(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let mut o = Vec::new();
    let shirt = Gown {
        rows: vec![[9.4, 2.75, 2.25, 0.0, 0.0], [11.3, 2.75, 2.35, 0.0, -0.1], [13.3, 3.05, 2.3, 0.0, 0.0], [15.2, 3.2, 2.05, 0.0, 0.1], [16.6, 2.1, 1.55, 0.0, 0.15], [17.6, 1.2, 1.15, 0.0, 0.0]],
        folds: |a: f64, z: f64| 0.08 * ((13.5 - z) / 2.5).clamp(0.0, 1.0) * (9.0 * a + 1.5 * (2.0 * a).sin()).cos(),
        frame: t,
    };
    o.push(add(shirt, 0.3));
    let skirt = Gown {
        rows: vec![[4.9, 3.55, 3.05, 0.0, -0.1], [7.5, 3.2, 2.75, 0.0, -0.05], [9.6, 2.85, 2.4, 0.0, 0.0], [10.7, 2.7, 2.25, 0.0, 0.0]],
        folds: |a: f64, z: f64| {
            let low = ((9.6 - z) / 3.5).clamp(0.0, 1.0);
            // the left knee pushes the cloth out
            low * (0.95 * (-((a - 0.55) / 0.45).powi(2)).exp() + 0.17 * (9.0 * a + 0.6).cos())
        },
        frame: b,
    };
    let r = cfg.pick(0.28, 0.42);
    let border = |z: f64| -> Vec<V3> { linspace(-180.0, 180.0, 73).map(|a| skirt.on(a, z, 0.0).0).collect() };
    for z in cfg.choose(vec![5.2, 6.7], vec![5.35]) {
        o.push(add(Tube::new(&border(z), &[r; 73], true), 0.06));
    }
    if !cfg.fdm {
        let zig: Vec<V3> = (0..=88).map(|i| skirt.on(-180.0 + 360.0 * i as f64 / 88.0, 5.55 + 0.8 * (i % 4 - 2i32).abs() as f64 / 2.0, 0.0).0).collect();
        o.push(add(Tube::new(&zig, &[0.25; 89], true), 0.05));
    }
    // belt, buckle, hanging end
    let belt = |z: f64, out: f64| -> Vec<V3> { linspace(-180.0, 180.0, 49).map(|a| skirt.on(a, z, out).0).collect() };
    for z in cfg.choose(vec![9.75, 10.05, 10.35], vec![9.9, 10.3]) {
        o.push(add(Tube::new(&belt(z, 0.08), &[cfg.pick(0.34, 0.45); 49], true), 0.12));
    }
    let front = b.dir(0.0, -1.0, 0.0);
    let (buckle, _) = skirt.on(-4.0, 10.05, 0.4);
    o.push(add(hoop(buckle, front, 0.72, cfg.pick(0.27, 0.4)), 0.05));
    o.push(add(Cone(buckle, buckle + b.dir(1.0, 0.0, 0.0) * 0.8, cfg.pick(0.25, 0.38), cfg.pick(0.25, 0.38)), 0.04));
    let end = [skirt.on(-14.0, 9.9, 0.25).0, skirt.on(-16.0, 8.4, 0.2).0, skirt.on(-15.0, 6.9, 0.2).0];
    o.push(add(curve(&end, &[cfg.pick(0.38, 0.5)]), 0.08));
    o.push(add(skirt, 0.3));

    // drinking horn, mouth up, on a cord from the belt
    let horn = [[-3.35, -1.5, 9.3], [-3.75, -1.9, 7.9], [-3.8, -2.7, 6.3], [-3.2, -3.7, 5.2]];
    o.push(add(b.tube(&horn, &[1.0, 0.85, 0.6, cfg.pick(0.36, 0.5)]), 0.05));
    let (mouth, axis) = (b.p(-3.35, -1.5, 9.3), b.dir(0.28, 0.28, 0.95));
    o.push(add(Disc(mouth, mouth + axis * 1.0, 1.02, 0.1), 0.05));
    o.push(add(hoop(mouth + axis * 0.9, axis, 0.98, cfg.pick(0.27, 0.38)), 0.05));
    o.push(sub(Sphere(mouth + axis * 1.35, 0.72), 0.05));
    o.push(add(hoop(b.p(-3.8, -2.7, 6.3), b.dir(0.3, -0.75, -0.7), 0.6, cfg.pick(0.26, 0.38)), 0.05));
    o.push(add(Sphere(b.p(-3.1, -3.85, 5.1), cfg.pick(0.45, 0.55)), 0.05));
    o.push(add(b.tube(&[[-2.6, -1.2, 10.1], [-3.4, -2.0, 9.4], [-3.75, -2.3, 7.4]], &[cfg.pick(0.27, 0.42)]), 0.06));
    o
}

/// Sword in its scabbard at the left hip.
fn sword(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let (g, d) = sword_line();
    let m = basis(d, b.dir(1.0, 0.0, 0.0)); // columns: width, thickness, length
    let l = Local(g, m, 1.0);
    let rh = cfg.pick(0.44, 0.52);
    let t = cfg.pick(0.42, 0.55);
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 4.9], [0.82, t, 4.6], 0.3), 0.05),
        add(l.ell([0.0, 0.0, 9.3], [0.75, t + 0.08, 0.6]), 0.08), // chape
        add(l.cuboid([0.0, 0.0, 0.0], [1.5, 0.48, 0.38], 0.2), 0.05),
        add(l.cone([0.0, 0.0, 0.0], [0.0, 0.0, -2.7], rh, rh), 0.05),
        add(l.ell([0.0, 0.0, -2.95], [1.0, 0.55, 0.6]), 0.05),
    ];
    for x in [-0.6, 0.0, 0.6] {
        // lobed pommel
        o.push(add(l.sphere([x, 0.0, -3.3 - 0.2 * (1.0 - x.abs())], 0.46), 0.08));
    }
    for z in [0.9, 2.6] {
        o.push(add(l.cuboid([0.0, 0.0, z], [0.95, t + 0.16, 0.25], 0.12), 0.04));
    }
    if !cfg.fdm {
        for s in SIDES {
            // interlace on the scabbard
            for k in SIDES {
                let line: Vec<[f64; 3]> = linspace(3.2, 8.4, 27).map(|z| [0.42 * k * (1.9 * z).sin(), s * t, z]).collect();
                o.push(add(l.tube(&line, &[0.13]), 0.04));
            }
        }
    }
    // hangers to the belt
    o.push(add(curve(&[l.p(0.0, 0.0, 0.9), b.p(3.4, -2.2, 9.6), b.p(2.4, -1.5, 10.0)], &[cfg.pick(0.34, 0.46)]), 0.08));
    o.push(add(curve(&[l.p(0.0, 0.0, 2.6), b.p(3.7, -0.9, 8.4), b.p(2.8, -0.2, 9.9)], &[cfg.pick(0.34, 0.46)]), 0.08));
    o
}

/// The ring: two strands twisted together, pulled open at the top.
fn ring(cfg: &Cfg) -> Vec<Op> {
    let (c, axis, back) = gift();
    let up = back * -1.0;
    let mid = c + up * RING;
    let n = axis.cross(back).unit();
    let gap = cfg.pick(0.38, 0.5);
    // angle from the top, where the ring is open
    let on = |a: f64, r: f64| mid + (up * a.cos() + axis * a.sin()) * r;
    let around: Vec<f64> = linspace(gap, TAU - gap, 91).collect();
    let mut o = Vec::new();
    if cfg.fdm {
        o.push(add(Tube::new(&around.iter().map(|&a| on(a, RING)).collect::<Vec<_>>(), &[0.52; 91], true), 0.03));
    } else {
        for k in 0..2 {
            let p: Vec<V3> = around
                .iter()
                .map(|&a| { let (s, q) = (a * 9.0 + PI * k as f64).sin_cos(); on(a, RING + 0.2 * q) + n * (0.2 * s) })
                .collect();
            o.push(add(Tube::new(&p, &[0.33; 91], true), 0.03));
        }
    }
    for a in [gap, -gap] {
        o.push(add(Sphere(on(a, RING), cfg.pick(0.52, 0.6)), 0.05)); // knobs at the ends
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let mut o = ring(cfg);
    let (hold, axis, back) = gift();
    let (g, d) = sword_line();
    let hilt = g - d * 1.45;
    let outward = b.dir(0.75, 0.45, 0.5).perp(d).unit();
    for (s, hand, ax, out, rh, pole) in [(-1.0, hold, axis, back, cfg.pick(0.5, 0.52), b.dir(-0.5, 0.2, -1.0)), (1.0, hilt, d * -1.0, outward, cfg.pick(0.44, 0.52), b.dir(0.9, 0.7, -0.2))] {
        let sh = t.p(s * 3.0, -0.1, 15.3);
        let (e, w) = two_bone(sh, hand + out * 1.35, 4.1, 3.9, pole);
        o.extend(sleeved(cfg, sh, e, w, 1.0));
        o.push(add(Cone(w, hand + out * 0.85, 0.66, 0.64), 0.15));
        o.extend(grip(cfg, hand, ax, out, rh, 1.08, if s > 0.0 { 1.0 } else { -1.0 }));
        // arm rings; on the right there is room for one more
        let f = (w - e).unit();
        let places = if s < 0.0 { cfg.choose(vec![0.42, 0.86], vec![0.5]) } else { cfg.choose(vec![0.4, 0.55, 0.7, 0.85], vec![0.45, 0.78]) };
        for u in places {
            let r = 0.97 - 0.27 * u;
            o.push(add(hoop(mix(e, w, u), f, r, cfg.pick(0.3, 0.42)), 0.04));
        }
    }
    o
}

/// Teeth bared in a grin, bushy brows, the long red beard with a silver bead; a circlet on hair combed back.
fn head(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), skull());
    let mut o = vec![add(Cone(t.p(0.0, 0.1, 16.4), l.p(0.0, 0.4, -1.1), 1.4, 1.3), 0.3)];
    o.extend(face(cfg, &l, Mouth::Grit, (-0.12, 0.0), (0.45, 0.5), 0.0));
    let comb = {
        let (teeth, amp) = (cfg.pick(5.5, 3.2), cfg.pick(0.1, 0.09));
        move |p: V3| {
            let q = l.1.inv(p - l.0);
            amp * (teeth * q[0] + 0.8 * (1.1 * q[1]).sin()).sin()
        }
    };
    // combed straight back, long in the neck
    o.push(add(Displace(l.ell([0.0, 0.45, 0.62], [2.05, 2.15, 2.1]), comb.clone(), 0.2), 0.08));
    o.push(add(Displace(l.ell([0.0, 1.35, -0.9], [1.85, 1.35, 1.9]), comb, 0.2), 0.3));
    for x in linspace(-1.5, 1.5, cfg.choose(7, 4)) {
        o.extend(lock(cfg, &l, &[[x, 1.9 - 0.3 * x * x, 0.2], [x * 1.15, 2.4 - 0.35 * x * x, -1.4], [x * 1.3, 2.5 - 0.3 * x * x, -2.9]], [1.0, 0.0, 0.0], 0.3, 2, (0.36, 0.3), 0.1));
    }
    let band: Vec<[f64; 3]> = linspace(-180.0, 180.0, 37).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [2.02 * s, 0.35 - 2.22 * c, 1.12 + 0.18 * c] }).collect();
    o.push(add(l.tube(&band, &[cfg.pick(0.3, 0.42)]), 0.05));
    o.push(add(l.ell([0.0, -1.95, 1.3], [0.45, 0.35, 0.45]), 0.05));

    for s in SIDES {
        o.push(add(l.tube(&[[s * 0.28, -2.12, 0.5], [s * 0.8, -2.15, 0.78], [s * 1.45, -1.65, 0.5]], &[cfg.pick(0.27, 0.36), cfg.pick(0.3, 0.38), cfg.pick(0.2, 0.3)]), 0.08));
        o.push(add(l.ell([s * 1.5, -0.5, -1.2], [0.5, 0.95, 1.2]), 0.2));
        // moustache, parted from the grin
        o.push(add(l.tube(&[[s * 0.12, -2.4, -0.93], [s * 0.75, -2.35, -1.02], [s * 1.2, -1.95, -1.65], [s * 1.4, -1.85, -2.7]], &[0.3, 0.42, 0.4, cfg.pick(0.28, 0.5)]), 0.08));
        for (y, z) in [(-0.9, -0.6), (-0.3, -0.7)] {
            o.extend(lock(cfg, &l, &[[s * 1.75, y, z], [s * 1.75, y - 0.45, z - 1.1], [s * 1.35, y - 0.9, z - 2.2]], [0.0, 1.0, 0.2], 0.26, 2, (0.34, 0.28), 0.1));
        }
    }
    o.push(add(l.ell([0.0, -1.25, -2.35], [1.3, 0.95, 0.72]), 0.2));
    for x in linspace(-1.0, 1.0, cfg.choose(7, 4)) {
        let back = 0.5 * x * x;
        o.extend(lock(cfg, &l, &[[x * 1.2, -1.75 + back, -1.95], [x * 1.2, -2.35 + back, -2.9], [x * 0.75, -2.45 + 0.6 * back, -4.0], [x * 0.35, -2.4, -5.3 + 0.3 * back]], [1.0, 0.0, 0.0], 0.3, 3, (0.36, 0.3), 0.1));
    }
    o.push(add(l.ell([0.0, -2.0, -3.3], [0.95, 0.6, 1.2]), 0.3)); // no gaps between the locks
    o.push(add(hoop(l.p(0.0, -2.4, -4.5), l.dir(0.0, 0.0, 1.0), 0.72, cfg.pick(0.32, 0.45)), 0.05));
    o
}

/// Square post with interlace on its faces under a molded cap.
fn post(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(POST[0], POST[1], 0.0), rot(0.0, 0.0, 14.0), 1.0);
    let half = 1.4;
    let (deep, wide) = (cfg.pick(0.26, 0.3), cfg.pick(0.34, 0.5));
    let waves = cfg.pick(1.15, 0.8);
    let grain = Noise2::new(0.5, 91);
    let shape = move |p: V3| {
        let q = l.1.inv(p - l.0);
        let z = q[2];
        let (u, side) = if q[0].abs() > q[1].abs() { (q[1], q[0].abs()) } else { (q[0], q[1].abs()) };
        // two bands that cross, inside a frame
        let band = |k: f64| bump(u - k * 0.62 * (waves * z).sin(), wide);
        let frame = bump(u.abs() - 1.25, 0.24);
        let carved = if (2.4..16.6).contains(&z) { band(1.0).max(band(-1.0)).max(frame) } else { 1.0 };
        let wood = 0.04 * grain.at(u * 2.5 + 9.0, z * 0.3);
        smax(side - half + deep * (1.0 - carved) - wood, z - 17.4, 0.1) * 0.8
    };
    let m = v(2.4, 2.4, 9.0);
    let c = l.p(0.0, 0.0, 8.7);
    vec![
        add(Func(shape, c - m, c + m), 0.0),
        add(l.cuboid([0.0, 0.0, 17.3], [1.6, 1.6, 0.3], 0.12), 0.05),
        add(l.cuboid([0.0, 0.0, 18.05], [1.85, 1.85, POST_TOP - 18.05], 0.15), 0.08),
        add(l.cuboid([0.0, 0.0, 1.0], [1.62, 1.62, 1.0], 0.15), 0.05),
    ]
}

/// The magpie: low over the edge of the post, one eye on the ring, its long tail up.
fn magpie(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(POST[0] + 0.1, POST[1] - 0.3, POST_TOP), rot(0.0, 0.0, 16.0), 1.0);
    let mut o = vec![
        add(l.ell_r([0.0, 0.1, 1.45], [0.98, 1.6, 0.98], rot(14.0, 0.0, 0.0)), 0.05),
        // head on one side
        add(l.sphere([0.12, -1.65, 1.75], 0.82), 0.3),
        add(l.cone([0.15, -2.2, 1.65], [0.25, -3.35, 1.3], 0.38, cfg.pick(0.27, 0.48)), 0.08),
        // tail: long feathers in steps
        add(l.tube(&[[0.0, 1.2, 1.8], [0.0, 2.3, 2.35], [0.0, 3.7, 3.2]], &[0.55, 0.52, cfg.pick(0.4, 0.55)]), 0.12),
    ];
    for s in SIDES {
        o.push(add(l.tube(&[[s * 0.3, 1.2, 1.75], [s * 0.52, 2.1, 2.2], [s * 0.42, 3.0, 2.75]], &[0.4, 0.4, cfg.pick(0.33, 0.5)]), 0.08));
        // wings half lifted
        o.push(add(l.ell_r([s * 0.98, 0.35, 1.75], [cfg.pick(0.34, 0.48), 1.5, 0.75], rot(16.0, s * 14.0, 0.0)), 0.08));
        o.push(add(l.cone([s * 0.95, 1.2, 1.95], [s * 0.62, 2.35, 2.35], 0.42, cfg.pick(0.3, 0.5)), 0.08));
        o.push(add(l.cone([s * 0.45, -0.1, 0.75], [s * 0.52, -0.35, 0.05], cfg.pick(0.34, 0.5), cfg.pick(0.32, 0.5)), 0.08));
        for x in cfg.choose(vec![-0.28, 0.28], vec![0.0]) {
            o.push(add(l.cone([s * 0.52, -0.35, 0.06], [s * 0.52 + x, -1.05, 0.05], cfg.pick(0.27, 0.48), cfg.pick(0.25, 0.48)), 0.05));
        }
        o.push(add(l.sphere([0.12 + s * 0.68, -1.95, 1.95], cfg.pick(0.24, 0.34)), 0.03));
        if !cfg.fdm {
            o.push(sub(l.sphere([0.12 + s * 0.88, -2.05, 1.98], 0.09), 0.02));
            // pinions, and the edge of the white shoulder
            for (y, z) in [(0.2, 1.55), (0.7, 1.75), (1.15, 1.95)] {
                o.push(sub(l.tube(&[[s * 1.36, y - 0.25, z + 0.5], [s * 1.42, y, z], [s * 1.3, y + 0.35, z - 0.45]], &[0.09]), 0.04));
            }
        }
    }
    o
}

/// End of the turf wall behind him: sods laid in slanting courses, grass on top.
fn wall(cfg: &Cfg) -> Vec<Op> {
    let top = 5.4;
    let (n, cut) = (Noise2::new(1.1, 369), cfg.pick(0.3, 0.34));
    let shape = move |p: V3| {
        let (x, y, z) = (p[0] - 2.9, p[1] - 9.1, p[2] - H);
        let course = (z / 1.35).floor();
        let slant = if modulo(course, 2.0) < 1.0 { 1.0 } else { -1.0 };
        let seam = |a: f64, w: f64| { let q = modulo(a, w); q.min(w - q) };
        // herringbone, a flat strip of sod between the courses
        let joint = bump(seam(x + slant * 0.9 * z, 1.5), 0.24).max(bump(seam(z, 1.35), 0.24));
        let rough = 0.14 * n.at(x, z + 3.0 * y);
        // battered: the wall gets thinner upward
        let side = y.abs() - 1.95 + 0.1 * z + cut * joint - rough;
        smax(smax(side, x.abs() - 6.6 + 0.6 * cut * joint - rough, 0.35), z - top - 0.25 * n.at(x * 0.7, y), 0.4) * 0.75
    };
    let mut o = vec![add(Func(shape, at(-4.2, 6.6, -0.6), at(10.0, 11.6, top + 0.8)), 0.15)];
    let mut rng = Rng::new(1794);
    for _ in 0..cfg.choose(46, 20) {
        let (x, y) = (rng.uniform(-3.2, 8.4), rng.uniform(7.9, 10.4));
        if x.hypot(y) > 11.2 {
            continue;
        }
        let a = at(x, y, top - 0.3);
        let lean = v(rng.uniform(-0.6, 0.6), rng.uniform(-0.7, 0.3), 0.0);
        let h = rng.uniform(1.1, 2.0);
        o.push(add(curve(&[a, a + UP * (h * 0.6) + lean * 0.3, a + UP * h + lean], &[cfg.pick(0.36, 0.55), cfg.pick(0.32, 0.52), cfg.pick(0.25, 0.48)]), 0.12));
    }
    o
}

/// Round shield leaning on the wall.
fn shield(cfg: &Cfg) -> Vec<Op> {
    let tilt = 15f64.to_radians();
    let n = v(0.0, -tilt.cos(), tilt.sin());
    let r = 3.25;
    let c = at(6.3, 5.75, EARTH + r * tilt.cos() + 0.15);
    let m = basis(n, UP); // columns: across, up, out
    let half = cfg.pick(0.4, 0.5);
    let grain = Noise2::new(0.4, 12);
    let boards = move |p: V3| {
        let q = m.inv(p - c);
        let rr = q[0].hypot(q[1]);
        let seam = modulo(q[0] + 0.55, 1.1) - 0.55;
        // painted in quarters: two of them lie a little deeper
        let paint = if q[0] * q[1] > 0.0 { 0.1 } else { 0.0 };
        let face = q[2].abs() - half + 0.13 * bump(0.55 - seam.abs(), 0.16) + paint - 0.04 * grain.at(q[0] * 3.0, q[1] * 0.4);
        smax(face, rr - r, 0.1) * 0.85
    };
    let e = V3::splat(r + 0.4);
    let mut o = vec![
        add(Func(boards, c - e, c + e), 0.03),
        add(hoop(c, n, r - 0.1, cfg.pick(0.45, 0.55)), 0.04),
        add(Ellipsoid(c + n * half, v(0.95, 0.95, 0.75), m), 0.06),
        add(Disc(c, c + n * (half + 0.16), 1.3, 0.1), 0.04),
    ];
    for a in round(cfg.choose(12, 8), 0.2) {
        o.push(add(Sphere(c + (m.0[0] * a.cos() + m.0[1] * a.sin()) * (r - 0.1) + n * 0.42, cfg.pick(0.24, 0.32)), 0.03));
    }
    for a in round(4, PI / 4.0) {
        o.push(add(Sphere(c + (m.0[0] * a.cos() + m.0[1] * a.sin()) * 1.08 + n * (half + 0.16), cfg.pick(0.2, 0.28)), 0.03));
    }
    // an axe has been here before
    let hit = c + m.0[0] * 1.9 + m.0[1] * 1.7;
    o.push(sub(Cuboid(hit + n * half, v(0.14, 0.9, 0.35), 0.05, m * rot(0.0, 0.0, 35.0)), 0.03));
    o
}

/// The hearth stone, with a knot cut into it.
fn hearth(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(3.0, -4.7, HEARTH - 0.7), rot(0.0, 0.0, -10.0), 1.0);
    let worn = Noise3::new(1.4, 5);
    let e = v(3.9, 2.95, 0.7);
    let stone = move |p: V3| {
        let q = l.1.inv(p - l.0);
        let corner = (q[0].abs() * 0.75 + q[1].abs() * 0.8) - 4.5;
        let side = smax(smax(q[0].abs() - e[0], q[1].abs() - e[1], 0.5), corner, 0.4);
        smax(side - 0.2 * worn.at(p), q[2] - e[2] - 0.05 * worn.at(p * 1.7), 0.25) * 0.85
    };
    let r = l.1.extent(e + v(0.4, 0.4, 0.6));
    let mut o = vec![add(Func(stone, l.0 - r, l.0 + r), 0.1)];
    // three loops in one line, cut into the corner that the boot leaves free
    let knot: Vec<[f64; 3]> = linspace(0.0, TAU, 73)
        .map(|a| {
            let q = 0.75 + 0.45 * (3.0 * a).cos();
            [2.35 + q * (2.0 * a).cos(), -1.05 + q * (2.0 * a).sin(), 0.72]
        })
        .collect();
    if !cfg.fdm {
        o.push(sub(l.tube(&knot, &[0.12]), 0.03));
    }
    o.push(sub(hoop(l.p(2.35, -1.05, 0.74), UP, 1.42, cfg.pick(0.12, 0.2)), 0.03));
    o
}

fn earth(cfg: &Cfg) -> Vec<Op> {
    let (hump, grit) = (Noise2::new(2.6, 17), Noise2::new(0.7, 94));
    let mut o = vec![ground(base_dims(DIAM).2, 1.4, move |x, y| EARTH + 0.14 * hump.at(x, y) + 0.06 * grit.at(x, y))];
    // stones and grass along the edges
    for (x, y, r, k) in [(-7.6, -5.6, 0.95, 1), (-8.7, -4.2, 0.7, 2), (9.4, 1.2, 0.85, 3), (-3.6, -8.9, 0.75, 4), (8.2, -2.0, 0.6, 5)] {
        o.push(add(boulder(at(x, y, EARTH), v(r, r * 0.85, r * 0.7), rot(0.0, 0.0, 40.0 * k as f64), k), 0.1));
    }
    for (i, (x, y)) in [(-9.6, -1.4), (-9.2, 0.6), (-6.2, -7.6), (9.7, -1.0), (9.2, 3.0), (-1.6, -9.6)].into_iter().enumerate() {
        for k in 0..cfg.choose(4, 2) {
            let a = 2.1 * k as f64 + i as f64;
            let p = at(x + 0.4 * a.cos(), y + 0.4 * a.sin(), EARTH - 0.2);
            let lean = v(a.cos(), a.sin(), 0.0) * 0.6;
            let h = 1.4 + 0.25 * (k % 3) as f64;
            o.push(add(curve(&[p, p + UP * (h * 0.6) + lean * 0.3, p + UP * h + lean], &[cfg.pick(0.36, 0.55), cfg.pick(0.32, 0.52), cfg.pick(0.25, 0.48)]), 0.1));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = earth(cfg);
    ops.extend(hearth(cfg));
    ops.extend(wall(cfg));
    ops.extend(shield(cfg));
    ops.extend(post(cfg));
    ops.extend(magpie(cfg));
    ops.extend(legs(cfg));
    ops.extend(clothes(cfg));
    ops.extend(bear(cfg));
    ops.extend(sword(cfg));
    ops.extend(arms(cfg));
    ops.extend(head(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}
