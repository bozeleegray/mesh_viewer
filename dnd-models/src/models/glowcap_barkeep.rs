//! Glowcap Barkeep (#1841), Small goblin NPC, 25 mm base: on a keg beside a giant mushroom he fills a tankard from the tap
//! in its stalk, and grins at the next guest instead of at the foam. What runs over ends in the mouth of a cave snail.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::sleeved;
use crate::kits::fungus::{bracket, cap, toadstool};
use crate::kits::goblin::{self, foot_ops, grip_hand_ops, Mood};
use crate::kits::limbs::{limb, limb_swell, FlatCone};
use crate::kits::sculpt::*;
use crate::noise::Noise2;
use crate::sdf::{add, rod, smax, smin, sub, Cone, Ellipsoid, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// Middle of the keg he stands on; the height of its rim and of its sunken head.
const KEG: (f64, f64) = (-2.4, 0.2);
const RIM: f64 = 5.4;
const LID: f64 = 5.05;
/// Foot of the giant mushroom.
const STALK: (f64, f64) = (6.0, 2.6);
/// Axis of the tankard, which is also where the tap runs out.
const MUG: (f64, f64) = (3.7, -1.5);
/// Bottom and rim of the tankard, mouth and axis of the tap.
const MUG_Z: (f64, f64) = (7.9, 10.9);
const TAP_Z: (f64, f64) = (12.6, 13.6);

/// A point z over the base top.
fn a(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, base_dims(DIAM).1 + z)
}

/// The goblin's own frame: the middle of the keg's head at the origin, turned toward the tap.
fn body() -> Local {
    Local::new(a(KEG.0, KEG.1, LID), rot(0.0, 0.0, 20.0), 1.0)
}

/// Level direction from the stalk to the mouth of the tap.
fn tap_dir() -> V3 {
    v(MUG.0 - STALK.0, MUG.1 - STALK.1, 0.0).unit()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let h = base_dims(DIAM).1;
    let mut o = Vec::new();
    floor(cfg, &mut o);
    keg(cfg, &mut o);
    mushroom(cfg, &mut o);
    tap(cfg, &mut o);
    snail(cfg, &mut o);
    let top = barkeep(cfg, &mut o);
    figure(finish(cfg, DIAM, 0.085, cfg.pick(0.035, 0.08), &o)?, &[("head_top", top - h)])
}

// ---------------------------------------------------------------- the cavern
fn floor(cfg: &Cfg, o: &mut Vec<Op>) {
    let (_, h, r_top) = base_dims(DIAM);
    let (n1, n2, n3) = (Noise2::new(5.0, 1841), Noise2::new(1.4, 1842), Noise2::new(3.4, 1843));
    o.push(ground(h, r_top, 1.4, move |x, y| {
        let rock = 0.55 + 0.28 * n1.at(x, y) + 0.09 * n2.at(x, y) - 0.25 * bump(n3.at(x, y), 0.09);
        // the puddle under the tankard, with rings
        let d = (x - MUG.0).hypot(y - MUG.1);
        let wet = step(2.9, 2.3, d + 0.5 * n1.at(y, x));
        lerp(rock, 0.3 + 0.08 * (TAU * d / 1.1).cos(), wet).clamp(0.05, 1.3)
    }));
    // small glowcaps
    let spots = [(-6.6, -7.2, 1.6), (-4.3, -8.7, 0.95), (-8.7, -5.0, 1.1), (-8.5, 5.2, 1.3), (0.9, 9.2, 1.5), (-1.3, 8.9, 0.9), (9.8, -2.9, 0.85)];
    for (i, (x, y, r)) in spots.into_iter().enumerate() {
        let lean = v(0.14 * (2.0 * i as f64).sin(), 0.14 * (3.1 * i as f64).cos(), 1.0).unit();
        toadstool(cfg, a(x, y, 0.35), lean, r, 1.3 * r, 1850 + i as i64, o);
    }
}

/// Upright keg of staves with four hoops, a glowcap carved in relief on its front.
fn keg(cfg: &Cfg, o: &mut Vec<Op>) {
    let c = a(KEG.0, KEG.1, 0.0);
    let wide = |z: f64| 4.0 + 0.5 * (1.0 - (z / (0.5 * RIM) - 1.0).powi(2));
    let (n, gap) = (cfg.pick(16.0, 11.0), cfg.pick(0.17, 0.26));
    let deep = cfg.pick(0.15, 0.2);
    let wood = move |p: V3| {
        let q = p - c;
        let (rho, w) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let joint = (rho * (0.5 * n * w).sin()).abs() * 2.0 / n; // distance from the nearest joint, about
        let side = (rho - wide(q[2]) + deep * bump(joint, gap)) * 0.9;
        let well = (rho - wide(RIM) + 0.55).max(LID - q[2]);
        // boards of the head
        let board = 0.1 * bump((q[0] / 1.35 - (q[0] / 1.35).round()) * 1.35, gap) * step(LID + 0.4, LID, q[2]);
        smax(smax(side, q[2] - RIM, 0.12), -well, 0.08) + board * step(3.6, 3.3, rho)
    };
    o.push(add(Func(wood, c - v(4.7, 4.7, 0.6), c + v(4.7, 4.7, RIM + 0.1)), 0.05));
    for z in [0.95, 1.9, 3.9, 4.8] {
        let half = cfg.pick(0.3, 0.42);
        let band = move |p: V3| {
            let q = p - c;
            smax((q[0].hypot(q[1]) - wide(q[2])).abs() - 0.55 * half, (q[2] - z).abs() - half, 0.08)
        };
        o.push(add(Func(band, c + v(-4.9, -4.9, z - half), c + v(4.9, 4.9, z + half)), 0.03));
        if !cfg.fdm {
            // lap of the hoop with its rivets
            for w in [-1.05_f64, -0.95] {
                o.push(add(Sphere(c + v(w.cos(), w.sin(), 0.0) * (wide(z) + 0.2) + UP * z, 0.17), 0.03));
            }
        }
    }
    // the tavern's mark: cap and stem
    let m = c + v(0.0, -wide(2.85), 2.85);
    let mark = Ellipsoid(m, v(1.05, 0.34, 0.8), M3::ID);
    let (lo, hi) = mark.bbox();
    o.push(add(Func(move |p: V3| smax(mark.at(p), m[2] - 0.05 - p[2], 0.08), lo.with_z(m[2] - 0.05), hi), 0.04));
    o.push(add(rod(m + v(0.0, 0.05, 0.1), m - v(0.0, -0.05, 0.62), cfg.pick(0.3, 0.42)), 0.04));
}

/// The giant mushroom: a fibrous stalk with a torn skirt under a gilled cap, more fungi growing on it.
fn mushroom(cfg: &Cfg, o: &mut Vec<Op>) {
    let (sx, sy) = STALK;
    let path = [a(sx, sy, -0.4), a(sx + 0.1, sy, 2.6), a(sx, sy, 8.0), a(sx, sy, 14.0), a(sx - 0.1, sy + 0.1, 20.2)];
    let body = vine(&path, &[3.5, 2.75, 2.5, 2.3, 1.9]);
    let (lo, hi) = body.bbox();
    let fine = cfg.pick(0.1, 0.0);
    let fibers = move |p: V3| {
        let w = (p[1] - sy).atan2(p[0] - sx);
        body.at(p) * 0.9 - 0.12 * (7.0 * w + 0.35 * (0.5 * p[2]).sin()).cos() - fine * (18.0 * w + (0.7 * p[2]).sin()).cos()
    };
    o.push(add(Func(fibers, lo - V3::splat(0.3), hi + V3::splat(0.3)), 0.1));
    // skirt: what is left of the veil, its hem in tongues
    let c = a(sx, sy, 16.6);
    let wall = cfg.pick(0.32, 0.5);
    let skirt = move |p: V3| {
        let q = p - c;
        let (rho, w) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let r = 2.0 + 0.5 * (0.6 - q[2]).max(0.0) + 0.09 * (9.0 * w).cos();
        let hem = -1.25 - 0.28 * (5.0 * w + 0.6).sin() - 0.12 * (8.0 * w).sin();
        smax(((rho - r).abs() - wall) * 0.85, (q[2] - 0.6).max(hem - q[2]), 0.15)
    };
    o.push(add(Func(skirt, c - v(3.7, 3.7, 1.8), c + v(3.7, 3.7, 0.7)), 0.2));
    cap(cfg, Local::new(a(sx - 0.1, sy + 0.1, 20.4), rot(-3.0, 3.0, 0.0), 1.0), 4.9, 3.4, 1861, o);
    // growth on the stalk
    for (i, (n, z, r, len)) in [(v(0.8, -0.6, 0.0), 4.4, 1.15, 1.3), (v(0.97, 0.24, 0.0), 8.2, 0.8, 1.0), (v(0.05, 1.0, 0.0), 6.0, 1.2, 1.5)].into_iter().enumerate() {
        toadstool(cfg, a(sx, sy, z) + n * 2.45, n, r, len, 1870 + i as i64, o);
    }
    for (n, z, r) in [(v(0.55, 0.84, 0.0), 11.3, 1.2), (v(0.9, 0.44, 0.0), 13.2, 0.9)] {
        bracket(cfg, a(sx, sy, z) + n * 2.3, n, r, o);
    }
}

/// The tap in the stalk, the stream, the tankard with its foam, and what runs over.
fn tap(cfg: &Cfg, o: &mut Vec<Op>) {
    let d = tap_dir();
    let side = UP.cross(d).unit();
    let s = |r: f64, z: f64| a(STALK.0, STALK.1, z) + d * r;
    let mouth = a(MUG.0, MUG.1, TAP_Z.0);
    let z = TAP_Z.1;
    o.push(add(disc(s(1.8, z), s(2.75, z), 1.0, 0.9, 0.12), 0.08)); // bung
    o.push(add(disc(s(2.0, z), s(4.0, z), 0.68, 0.6, 0.1), 0.05));
    o.push(add(Ring(s(3.1, z), d, 0.62, cfg.pick(0.29, 0.4)), 0.04));
    o.push(add(vine(&[s(3.8, z), mouth + UP * 0.95 - d * 0.1, mouth + UP * 0.05], &[0.6, 0.58, 0.52]), 0.1)); // spout
    // key: a stem with a crossbar, turned open
    let key = s(3.75, z);
    o.push(add(Cone(key, key + UP * 1.5, 0.42, 0.36), 0.08));
    let bar = (side * 0.8 + d * 0.6).unit();
    o.push(add(rod(key + UP * 1.55 - bar * 0.95, key + UP * 1.55 + bar * 0.95, cfg.pick(0.34, 0.5)), 0.08));
    for e in [-1.0, 1.0] {
        o.push(add(Sphere(key + UP * 1.55 + bar * (0.95 * e), cfg.pick(0.46, 0.56)), 0.05));
    }
    // sap runs down from the bung
    o.push(add(vine(&[s(2.45, z - 0.8), s(2.62, z - 1.9), s(2.66, z - 2.9)], &[0.36, 0.3, 0.42].map(|r: f64| r.max(cfg.pick(0.0, 0.5)))), 0.12));

    let (z0, z1) = MUG_Z;
    let m = |z: f64| a(MUG.0, MUG.1, z);
    let r = 1.4;
    o.push(add(Cone(mouth, m(z1), cfg.pick(0.36, 0.5), cfg.pick(0.32, 0.5)), 0.08)); // stream
    o.push(add(disc(m(z0), m(z1), r, 0.92 * r, 0.12), 0.03));
    for z in [z0 + 0.45, z1 - 0.5] {
        o.push(add(Ring(m(z), UP, r - 0.04 * (z - z0), cfg.pick(0.27, 0.36)), 0.03));
    }
    if !cfg.fdm {
        for i in 0..10 {
            let w = TAU * f64::from(i) / 10.0;
            let e = v(w.cos(), w.sin(), 0.0);
            o.push(sub(rod(m(z0 + 0.8) + e * (r + 0.02), m(z1 - 0.85) + e * (0.95 * r), 0.09), 0.03));
        }
    }
    // handle, through the hand
    let g = hold();
    let e = handle_dir();
    let hr = cfg.pick(0.32, 0.5);
    let bow = [m(z1 - 0.35) + e * (0.7 * r), g + UP * 1.4 - e * 0.35, g + UP * 0.75, g - UP * 0.75, g - UP * 1.4 - e * 0.35, m(z0 + 0.35) + e * (0.7 * r)];
    o.push(add(vine(&bow, &[hr]), 0.06));
    // foam: a head of bubbles, tongues over the rim, and the trickle down to the puddle
    o.push(add(Ellipsoid(m(z1), v(1.38, 1.38, 0.62), M3::ID), 0.1));
    for i in 0..cfg.choose(13, 7) {
        let w = 2.4 * f64::from(i);
        let q = 1.15 * ((f64::from(i) + 0.5) / f64::from(cfg.choose(13, 7))).sqrt();
        let s = cfg.pick(0.36, 0.5) + 0.12 * (1.9 * f64::from(i)).sin();
        o.push(add(Sphere(m(z1 + 0.42 - 0.22 * q * q) + v(q * w.cos(), q * w.sin(), 0.0), s), 0.06));
    }
    for (w, len) in [(-1.75_f64, 1.5), (-1.1, 2.3), (-2.5, 1.0), (0.3, 1.2)] {
        let e = v(w.cos(), w.sin(), 0.0);
        let p = |r: f64, z: f64| m(z1 + z) + e * r;
        o.push(add(vine(&[p(1.0, 0.25), p(1.42, 0.05), p(1.5, -0.5 * len), p(1.48, -len)], &[0.42, 0.38, 0.36, 0.46].map(|r: f64| r.max(cfg.pick(0.0, 0.5)))), 0.12));
    }
    let t = cfg.pick(0.36, 0.52);
    o.push(add(vine(&[m(z0 + 0.3), m(z0 - 1.2), m(3.4), m(0.1)], &[0.75, 1.1 * t, t, 1.15 * t]), 0.1));
    for z in [2.4, 4.3, 5.9] {
        o.push(add(Ellipsoid(m(z), v(1.35 * t, 1.35 * t, 0.62), M3::ID), 0.15)); // drops in it
    }
    o.push(add(Ring(m(0.3), UP, 0.85, cfg.pick(0.28, 0.4)), 0.12)); // splash
}

/// Level direction from the tankard to its handle.
fn handle_dir() -> V3 {
    v(-0.85, 0.53, 0.0).unit()
}

/// Middle of the hand on the handle.
fn hold() -> V3 {
    a(MUG.0, MUG.1, 0.5 * (MUG_Z.0 + MUG_Z.1)) + handle_dir() * 2.35
}

/// A cave snail reared up to drink from the trickle.
fn snail(cfg: &Cfg, o: &mut Vec<Op>) {
    // its lips are 4.1 in front of the origin, the trickle 4.65
    let l = Local::new(a(MUG.0 + 1.5, MUG.1 - 4.4, 0.45), rot(0.0, 0.0, 198.8), 1.0);
    o.push(add(l.vine(&[[0.35, 2.9, 0.1], [0.1, 1.3, 0.3], [0.0, -0.9, 0.4], [0.0, -2.4, 0.85], [0.0, -3.4, 1.75]], &[cfg.pick(0.36, 0.5), 0.8, 0.9, 0.75, 0.68]), 0.2));
    o.push(add(l.ell([0.0, 0.6, 0.0], [1.15, 2.7, 0.35]), 0.2)); // edge of the foot
    o.push(add(l.ell([0.0, -3.95, 1.75], [0.46, 0.62, 0.42]), 0.15)); // lips in the stream
    for s in [-1.0, 1.0] {
        o.push(add(l.vine(&[[0.32 * s, -3.3, 2.1], [0.6 * s, -3.2, 2.9], [0.85 * s, -3.35, 3.6]], &[cfg.pick(0.32, 0.5)]), 0.1));
        o.push(add(l.sphere([0.87 * s, -3.38, 3.75], cfg.pick(0.46, 0.58)), 0.05));
        if !cfg.fdm {
            o.push(sub(l.sphere([0.89 * s, -3.86, 3.8], 0.17), 0.03));
        }
    }
    // shell: a coil that narrows and leans out to its right side
    let n = 40;
    let turn = |t: f64| 0.55 + 0.17 * TAU * 2.1 * t;
    let line: Vec<V3> = linspace(0.0, 1.0, n)
        .map(|t| {
            let (rho, w) = (1.12 * (0.55 - turn(t)).exp(), -0.9 + 2.1 * TAU * t);
            l.p(-0.95 * (1.0 - rho / 1.12), 0.75 - rho * w.cos(), 2.05 + rho * w.sin())
        })
        .collect();
    let thick: Vec<f64> = linspace(0.0, 1.0, n).map(|t| (0.88 * (0.55 - turn(t)).exp()).max(0.3)).collect();
    o.push(add(l.ell([-0.2, 0.75, 1.95], [0.75, 1.2, 1.2]), 0.15));
    o.push(add(Tube::new(&line, &thick, true), 0.05));
}

// ---------------------------------------------------------------- the barkeep
/// Hips, belly and chest, blended.
#[derive(Clone, Copy)]
struct Trunk(Local, [Ellipsoid; 3]);

impl Trunk {
    fn new(k: Local) -> Trunk {
        let chest = k.ell_r([0.0, -0.05, 7.8], [2.0, 1.45, 1.7], rot(9.0, 0.0, 0.0));
        Trunk(k, [k.ell([0.0, 0.4, 4.5], [1.7, 1.45, 1.3]), k.ell([0.0, -0.15, 5.9], [1.8, 1.75, 1.5]), chest])
    }
    fn at(&self, p: V3) -> f64 {
        let [hips, belly, chest] = self.1.map(|e| e.at(p));
        smin(smin(hips, belly, 0.5), chest, 0.5)
    }
    /// Point `out` over the skin at height z, at an angle from his front toward his left.
    fn on(&self, w: f64, z: f64, out: f64) -> V3 {
        let (c, d) = (self.0.p(0.0, 0.05, z), self.0.dir(w.sin(), -w.cos(), 0.0));
        let (mut near, mut far) = (0.0, 4.0);
        for _ in 0..30 {
            let r = 0.5 * (near + far);
            if self.at(c + d * r) < 0.0 {
                near = r
            } else {
                far = r
            }
        }
        c + d * (near + out)
    }
}

/// Returns the height of the top of his head.
fn barkeep(cfg: &Cfg, o: &mut Vec<Op>) -> f64 {
    let k = body();
    let kp = |q: [f64; 3]| k.p(q[0], q[1], q[2]);
    let trunk = Trunk::new(k);
    legs(cfg, &k, o);
    let (c, e) = (k.p(0.0, 0.0, 6.3), V3::splat(4.0));
    o.push(add(Func(move |p: V3| trunk.at(p), c - e, c + e), 0.3)); // shirt
    o.push(add(k.cone([0.0, 0.1, 8.8], [0.0, -0.9, 11.2], 0.95, 0.9), 0.35));
    waistcoat(cfg, &trunk, o);
    apron(cfg, &trunk, o);

    // head: turned from the tap to the guest in front of him
    let head = Local::new(k.p(0.0, -1.3, 12.4), k.r * rot(0.0, 0.0, -28.0) * rot(3.0, 6.0, 0.0), 1.05);
    o.extend(goblin::head_ears(cfg, &head, Mood::Grin, [[4.6, 1.9, 0.7], [4.6, 1.6, 0.9]]));
    // the ring in his left ear
    o.push(add(Ring(head.p(3.55, 1.12, -0.4), head.dir(0.95, 0.3, 0.0), 0.58, cfg.pick(0.29, 0.42)), 0.03));
    for (x, y, z) in [(-1.5, -1.7, -0.7), (0.5, -2.0, -2.1)] {
        o.push(add(head.sphere([x, y, z], cfg.pick(0.29, 0.34)), 0.05)); // warts
    }
    // the last of his hair, combed over
    let skull = |x: f64, y: f64| 0.4 + 1.85 * (1.0 - (x / 2.1).powi(2) - ((y - 0.25) / 2.15).powi(2)).max(0.0).sqrt();
    let strands = cfg.choose(5, 3);
    for i in 0..strands {
        let y = lerp(-0.6, 1.3, f64::from(i) / f64::from(strands - 1));
        let lock: Vec<[f64; 3]> = linspace(-1.75, 1.6, 7).map(|x| {
            let y = y + 0.22 * (1.4 * x + f64::from(i)).sin();
            [x, y, skull(x, y) + 0.08]
        }).collect();
        o.push(add(head.vine(&lock, &[cfg.pick(0.28, 0.45), cfg.pick(0.34, 0.5), cfg.pick(0.24, 0.45)]), 0.06));
    }

    // collar and bow tie
    o.push(add(Ring(k.p(0.0, -0.2, 9.35), k.dir(0.0, -0.35, 1.0), 0.98, cfg.pick(0.34, 0.45)), 0.08));
    let knot = kp([0.0, -1.8, 8.85]);
    for s in [-1.0, 1.0] {
        let end = kp([1.15 * s, -1.85, 8.9]);
        o.push(add(FlatCone::new(knot, end, 0.32, 0.62, cfg.pick(0.62, 0.85), UP).rounded(0.15), 0.06));
        if !cfg.fdm {
            for z in [-0.12, 0.16] {
                o.push(sub(k.cone([0.5 * s, -2.13, 8.86 + z], [1.0 * s, -2.17, 8.88 + 2.0 * z], 0.09, 0.07), 0.04)); // pleats
            }
        }
    }
    o.push(add(Ellipsoid(knot + k.dir(0.0, 1.0, 0.0) * 0.12, v(0.42, 0.66, 0.46), k.r), 0.05));
    towel(cfg, &k, o);
    arms(cfg, &k, o);
    head.p(0.0, 0.25, 2.25)[2]
}

fn legs(cfg: &Cfg, k: &Local, o: &mut Vec<Op>) {
    // the left heel is up: he leans toward the tap
    for (s, lift) in [(-1.0, 0.0), (1.0, 0.35)] {
        let hip = k.p(0.95 * s, 0.4, 4.4);
        let knee = k.p(2.0 * s, -0.75, 2.9);
        let foot = k.p(1.8 * s, 0.75, 1.1 + lift);
        o.push(add(limb(&[hip, hip.lerp(knee, 0.5), knee], &[1.2, 1.08, 0.92], 6), 0.4));
        let hem = knee.lerp(foot, 0.5);
        o.push(add(Cone(knee, hem, 0.92, 0.82), 0.12));
        o.push(add(limb_swell(&[knee, hem, foot], &[0.7, 0.62, 0.46], 6, &[]), 0.1));
        // trouser leg turned up below the knee
        let d = (foot - knee).unit();
        o.push(add(Ring(hem, d, 0.72, cfg.pick(0.34, 0.45)), 0.06));
        if !cfg.fdm {
            // creases behind the knee
            for t in [-0.25, 0.1] {
                o.push(sub(Ring(knee + d * (t + 0.15), (d + k.dir(0.0, 0.5, 0.2)).unit(), 1.0, 0.1), 0.08));
            }
        }
        let (b, det) = foot_ops(cfg, foot, k.dir(0.38 * s, -1.0, 0.0), k.c[2] - 0.12, s, lift, 0.95, knee - foot);
        o.extend(b);
        o.extend(det);
    }
}

/// Waistcoat, open over the shirt, with two points below and its buttons on one side.
fn waistcoat(cfg: &Cfg, t: &Trunk, o: &mut Vec<Op>) {
    let (t, k) = (*t, t.0);
    let thick = cfg.pick(0.3, 0.42);
    let gap = |z: f64| lerp(0.2, 1.3, ((z - 6.0) / 3.2).clamp(0.0, 1.0));
    let cloth = move |p: V3| {
        let q = k.local(p);
        let open = (q[0].abs() - gap(q[2])).max(q[1]);
        let hem = 5.15 - 0.6 * bump(q[0].abs() - 0.7, 0.7) * step(0.5, -0.5, q[1]);
        smax(smax(t.at(p) - thick, -open, 0.1), (hem - q[2]).max(q[2] - 9.25), 0.12)
    };
    let (c, e) = (k.p(0.0, 0.0, 6.9), V3::splat(3.9));
    o.push(add(Func(cloth, c - e, c + e), 0.03));
    // edge of the opening, buttons
    for s in [-1.0, 1.0] {
        let line: Vec<V3> = linspace(5.5, 9.0, 9).map(|z| t.on(s * (gap(z) + 0.12).atan2(1.75), z, thick)).collect();
        o.push(add(Tube::new(&line, &[cfg.pick(0.2, 0.32); 9], false), 0.05));
    }
    for z in cfg.choose(vec![5.95, 6.75, 7.55], vec![6.1, 7.4]) {
        o.push(add(Sphere(t.on(-(gap(z) + 0.55).atan2(1.75), z, thick + 0.02), cfg.pick(0.29, 0.42)), 0.03));
        if !cfg.fdm {
            // buttonhole on the other side
            let w = (gap(z) + 0.5).atan2(1.75);
            o.push(sub(rod(t.on(w - 0.09, z, thick + 0.04), t.on(w + 0.09, z, thick + 0.04), 0.09), 0.03));
        }
    }
}

/// Short apron with folds, tied behind in a bow.
fn apron(cfg: &Cfg, t: &Trunk, o: &mut Vec<Op>) {
    let k = t.0;
    let half = cfg.pick(0.26, 0.45);
    let cloth = move |p: V3| {
        let q = k.local(p);
        let low = (5.2 - q[2]).clamp(0.0, 3.0) / 3.0;
        let y = -1.95 - 0.35 * low + 0.17 * q[0] * q[0] + 0.14 * low * (3.3 * q[0] + 0.5).sin();
        let hem = 2.35 + 0.15 * (2.1 * q[0] + 1.0).sin();
        let side = q[0].abs() - 1.55 - 0.4 * low;
        smax(((q[1] - y).abs() - half) * 0.8, side.max(q[2] - 5.25).max(hem - q[2]), 0.15)
    };
    let (c, e) = (k.p(0.0, -1.6, 3.8), v(2.9, 2.9, 1.9));
    o.push(add(Func(cloth, c - e, c + e), 0.15));
    let string: Vec<V3> = linspace(0.0, TAU, 41).map(|w| t.on(w, 5.15, cfg.pick(0.3, 0.4))).collect();
    o.push(add(Tube::new(&string, &[cfg.pick(0.34, 0.5); 41], false), 0.06));
    let knot = t.on(PI, 5.15, 0.5);
    o.push(add(Sphere(knot, 0.48), 0.06));
    let (x, y) = (k.dir(1.0, 0.0, 0.0), k.dir(0.0, 1.0, 0.0));
    for s in [-1.0, 1.0] {
        let r = cfg.pick(0.3, 0.5);
        let w = [knot, knot + x * (0.9 * s) + y * 0.35 + UP * 0.55, knot + x * (1.45 * s) + y * 0.3 + UP * 0.05, knot + x * (0.8 * s) + y * 0.2 - UP * 0.3, knot];
        o.push(add(vine(&w, &[r]), 0.05));
        o.push(add(vine(&[knot, knot + x * (0.35 * s) + y * 0.2 - UP * 0.9, knot + x * (0.75 * s) - UP * 1.9], &[r, 1.1 * r, 1.2 * r]), 0.08));
    }
}

/// The bar cloth over his left shoulder, two stripes near each end.
fn towel(cfg: &Cfg, k: &Local, o: &mut Vec<Op>) {
    let t = cfg.pick(0.62, 0.9);
    let kp = |q: [f64; 3]| k.p(q[0], q[1], q[2]);
    let x = k.dir(1.0, 0.0, 0.0);
    let front = [kp([1.6, -1.1, 9.35]), kp([1.75, -1.7, 7.7]), kp([1.8, -1.75, 6.1])];
    let back = [kp([1.6, 0.95, 9.35]), kp([1.75, 1.45, 7.7]), kp([1.75, 1.6, 6.6])];
    o.push(add(k.ell([1.6, -0.1, 9.35], [0.88, 1.35, 0.5]), 0.1));
    for p in [front, back] {
        o.push(add(FlatCone::new(p[0], p[1], 0.8, 0.86, t, x).rounded(0.2), 0.15));
        o.push(add(FlatCone::new(p[1], p[2], 0.86, 0.92, t, x).rounded(0.2), 0.15));
        let d = (p[2] - p[1]).unit();
        let out = (p[1] - kp([1.75, 0.0, 7.7])).perp(d);
        for u in [0.0, -0.5] {
            let c = p[2] + d * u + out * (0.5 * t);
            o.push(add(rod(c - x * 0.72, c + x * 0.72, cfg.pick(0.17, 0.3)), 0.04));
        }
    }
}

/// Left hand on the tankard, right hand up with the mallet that has driven in the tap.
fn arms(cfg: &Cfg, k: &Local, o: &mut Vec<Op>) {
    let s = 0.68;
    let bones = 3.35;
    let (g, e) = (hold(), handle_dir());
    let sh = k.p(2.0, -0.1, 8.35);
    let (el, wr) = two_bone(sh, g + e * 0.95, bones, bones, k.dir(0.35, 1.0, 0.0));
    o.extend(sleeved(cfg, sh, el, wr, s));
    o.extend(grip_hand_ops(cfg, g, UP, e, cfg.pick(0.32, 0.5), 1.0, 235.0));
    o.push(add(Cone(wr, g + e * 0.75, 0.46, 0.5), 0.15));

    let c = a(-7.0, -3.6, 12.6);
    let ax = v(-0.3, -0.2, 0.93).unit();
    let out = v(0.65, 0.7, -0.3).perp(ax);
    let r = cfg.r_haft(0.42);
    let sh = k.p(-2.0, -0.1, 8.35);
    let (el, wr) = two_bone(sh, c + out * 0.95 - UP * 0.2, bones, bones, k.dir(-0.45, 0.2, -1.0));
    o.extend(sleeved(cfg, sh, el, wr, s));
    o.extend(grip_hand_ops(cfg, c, ax, out, r, 1.0, 235.0));
    o.push(add(Cone(wr, c + out * 0.75, 0.46, 0.5), 0.15));

    // mallet: a wooden head with two iron bands
    let top = c + ax * 3.2;
    o.push(add(rod(c - ax * 1.7, top + ax * 1.3, r), 0.03));
    o.push(add(Sphere(c - ax * 1.75, r + 0.14), 0.08));
    let d = v(0.6, -0.8, 0.0).perp(ax);
    o.push(add(disc(top - d * 1.65, top + d * 1.65, 1.08, 1.08, 0.16), 0.05));
    for s in [-1.0, 1.0] {
        let p = top + d * (1.12 * s);
        o.push(add(disc(p - d * 0.24, p + d * 0.24, cfg.pick(1.22, 1.3), cfg.pick(1.22, 1.3), 0.08), 0.03));
        if !cfg.fdm {
            // grain and dents in the faces
            for q in [0.35, 0.68] {
                o.push(sub(Ring(top + d * (1.67 * s), d, q, 0.08), 0.03));
            }
        }
    }
    let m = basis(d, ax);
    if !cfg.fdm {
        for w in [0.4_f64, 1.5, 2.7, 3.9, 5.1] {
            let e = (m.0[0] * w.cos() + m.0[1] * w.sin()) * 1.1;
            o.push(sub(rod(top + e - d * 0.7, top + e + d * 0.7, 0.09), 0.03));
        }
    }
}
