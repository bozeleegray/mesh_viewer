//! Guildmaster (#1726), dwarf, Medium NPC, 25 mm base: one blow and the contract is sealed; wax flies and the candle jumps. She
//! holds up the top of the second one. The rest of it, the small print, runs off the desk and down to the floor.
use crate::bases::{base_dims, Stones};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::{circle, fur, hand};
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::rustic::{arm, Hold};
use crate::kits::temple_folk::strip;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
const FLOOR: f64 = 0.5;
/// Top of the desk, its front edge, its back edge and its right end.
const DESK: f64 = 7.3;
const FRONT: f64 = -8.4;
const BACK: f64 = -3.2;
const END: f64 = -4.6;
/// Where the seal comes down.
const SEAL: (f64, f64) = (-1.5, -6.3);

// ---------------------------------------------------------------- frames

/// Trunk from the hips up, thrown forward over the desk; shoulders at (3.2, 0.1, 6.2).
fn trunk() -> Local {
    Local(at(-0.3, 1.5, FLOOR + 7.0), rot(0.0, 0.0, -6.0) * rot(29.0, -4.0, 0.0), 1.0)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.8, 9.9), rot(0.0, 0.0, 4.0) * rot(7.0, 4.0, 0.0), 1.04)
}
/// The hand with the second contract, and the contract: from the top edge over the desk to the floor.
fn sheet() -> (V3, Vec<V3>) {
    let c = at(3.9, -5.5, 12.4);
    (c, vec![at(3.7, -5.9, 13.6), at(3.8, -6.0, 12.2), at(3.9, -5.9, 10.4), at(3.9, -6.3, 8.6), at(3.9, -7.1, DESK + 0.45), at(3.9, -8.3, DESK + 0.36), at(3.9, -9.0, DESK - 0.5), at(3.9, -9.0, 4.6), at(3.9, -8.95, 2.2), at(3.9, -9.3, FLOOR + 0.5), at(3.9, -10.0, FLOOR + 0.3)])
}

// ---------------------------------------------------------------- room

fn floor() -> Op {
    let slab = Stones::new(3.8, 1726, 0.36, FLOOR);
    ground(base_dims(DIAM).2, 1.2, move |x, y| slab.at(x, y))
}

/// The corner of the desk: turned pillar, framed panels with the arms of the guild, a thick top with a carved edge.
fn desk(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let (r, mid, half) = (12.4, 0.5 * (FRONT + BACK), 0.5 * (BACK - FRONT));
    let len = 0.5 * (r - END);
    let cx = 0.5 * (r + END);
    o.push(add(Cuboid(at(cx + 0.45, mid + 0.1, 0.5 * DESK), v(len - 0.5, half - 0.55, 0.5 * DESK), 0.1, M3::ID), 0.05));
    o.push(add(Cuboid(at(cx, mid, DESK - 0.45), v(len, half, 0.45), 0.14, M3::ID), 0.05));
    o.push(add(Cuboid(at(cx + 0.2, mid, DESK - 1.05), v(len - 0.2, half - 0.22, 0.3), 0.12, M3::ID), 0.05));
    o.push(add(Cuboid(at(cx + 0.2, mid, FLOOR + 0.45), v(len - 0.2, half - 0.22, 0.55), 0.14, M3::ID), 0.05));
    // carved edge: a row of beads
    let n = cfg.choose(17, 9);
    for x in linspace(END + 0.5, 8.6, n) {
        o.push(add(Sphere(at(x, FRONT + 0.2, DESK - 1.05), cfg.pick(0.36, 0.5)), 0.05));
    }
    for y in linspace(FRONT + 0.7, BACK - 0.5, cfg.choose(6, 4)) {
        o.push(add(Sphere(at(END + 0.2, y, DESK - 1.05), cfg.pick(0.36, 0.5)), 0.05));
    }
    // twisted pillar at the corner
    let (a, b) = (at(END + 0.75, FRONT + 0.75, FLOOR + 0.9), at(END + 0.75, FRONT + 0.75, DESK - 1.2));
    o.push(add(Cone(a, b, 0.62, 0.62), 0.05));
    for k in 0..3 {
        let p: Vec<V3> = linspace(0.0, 1.0, 14).map(|t| { let (s, c) = f64::sin_cos(TAU * (0.9 * t + k as f64 / 3.0)); mix(a, b, t) + v(s, c, 0.0) * 0.52 }).collect();
        o.push(add(curve(&p, &[cfg.pick(0.34, 0.42)]), 0.05));
    }
    // panel in front, sunk, with hammer and balance: the guild of all guilds
    let y = FRONT + 0.5;
    o.push(sub(Cuboid(at(-0.35, y, 3.75), v(2.35, 0.3, 1.85), 0.1, M3::ID), 0.05));
    let l = Local(at(-0.35, y + 0.25, 3.75), rot(90.0, 0.0, 0.0), 1.0);
    let t = cfg.pick(0.3, 0.42);
    o.push(add(l.cone([0.0, -1.4, 0.0], [0.0, 1.2, 0.0], t + 0.05, t + 0.05), 0.05));
    o.push(add(l.cuboid([0.0, 1.15, 0.05], [0.95, 0.42, 0.42], 0.1), 0.05));
    o.push(add(l.cone([-1.6, 0.35, 0.05], [1.6, 0.35, 0.05], t, t), 0.05));
    for s in SIDES {
        o.push(add(l.ell([1.45 * s, -0.75, 0.05], [0.68, 0.38, 0.36]), 0.05));
        o.push(add(l.cone([1.5 * s, 0.35, 0.05], [1.5 * s, -0.7, 0.05], t - 0.04, t - 0.04), 0.05));
    }
    // panel at the end
    o.push(sub(Cuboid(at(END + 0.75, -5.4, 3.75), v(0.3, 1.45, 1.85), 0.1, M3::ID), 0.05));
    o.push(add(Ellipsoid(at(END + 1.0, -5.4, 3.75), v(0.42, 0.9, 1.25), M3::ID), 0.05));
    o
}

/// First contract with the wax that flies from under the seal, purse with coins, candle in mid jump.
fn papers(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let z = DESK;
    let t = cfg.pick(0.16, 0.24);
    // the sheet curls up at both ends
    let m = rot(0.0, 0.0, 12.0);
    let l = Local(at(SEAL.0 + 0.1, -5.9, z + 0.12), m, 1.0);
    o.extend(strip(&[l.p(-2.3, 0.0, 0.75), l.p(-2.05, 0.0, 0.2), l.p(-1.4, 0.0, 0.0), l.p(1.6, 0.0, 0.0), l.p(2.2, 0.0, 0.25), l.p(2.45, 0.0, 0.8)], m.0[1], 1.75, t));
    if !cfg.fdm {
        for (y, a, b) in [(1.3, -1.3, 1.4), (0.85, -1.3, 1.1), (0.4, -1.3, -0.7)] {
            o.push(sub(l.cone([a, y, 0.28], [b, y, 0.28], 0.13, 0.13), 0.03));
        }
    }
    // wax: a puddle with a crown of drops
    let c = at(SEAL.0, SEAL.1, z + 0.25);
    o.push(add(Disc(c, c + UP * 0.25, 1.15, 0.12), 0.08));
    for i in 0..cfg.choose(9, 6) {
        let a = TAU * i as f64 / f64::from(cfg.choose(9, 6)) + 0.3;
        let d = v(a.sin(), -a.cos(), 0.0);
        let far = 1.65 + 0.35 * (2.7 * i as f64).sin();
        let end = c + d * far + UP * (0.55 + 0.35 * (1.9 * i as f64).cos());
        o.push(add(curve(&[c + d * 0.8, c + d * (0.65 * far) + UP * 0.1, end], &[0.36, cfg.pick(0.3, 0.42), cfg.pick(0.32, 0.44)]), 0.08));
        o.push(add(Sphere(end, cfg.pick(0.36, 0.48)), 0.06));
    }
    // the seal itself: iron foot, neck, wooden knob over the fist
    let r = cfg.r_haft(0.5);
    o.push(add(Disc(c + UP * 0.2, c + UP * 0.95, 1.0, 0.1), 0.05));
    o.push(add(Cone(c + UP * 0.9, c + UP * 4.0, r + 0.05, r), 0.12));
    o.push(add(Ellipsoid(c + UP * 4.1, v(0.85, 0.85, 0.65), M3::ID), 0.08));
    // purse, its neck open, coins before it
    let p = Local(at(1.2, -4.5, z - 0.05), rot(0.0, -6.0, 20.0), 1.0);
    o.push(add(union![0.4; p.ell([0.0, 0.0, 0.9], [1.25, 1.1, 1.0]), p.cone([0.0, 0.0, 1.5], [0.05, 0.0, 2.3], 0.7, 0.5)], 0.06));
    o.push(add(p.ell([0.05, 0.0, 2.6], [0.85, 0.75, 0.35]), 0.1));
    o.push(add(hoop(p.p(0.05, 0.0, 2.15), p.dir(0.05, 0.0, 1.0), 0.6, cfg.pick(0.28, 0.4)), 0.05));
    for (x, y, k) in [(1.4, -7.3, 3), (2.0, -6.4, 1), (0.95, -6.3, 2)] {
        for i in 0..k {
            let b = at(x + 0.08 * f64::from(i), y - 0.05 * f64::from(i), z - 0.05 + 0.34 * f64::from(i));
            o.push(add(Disc(b, b + UP * 0.38, cfg.pick(0.52, 0.6), 0.08), 0.03));
        }
    }
    // candlestick on one edge of its foot, flame blown aside
    let k = Local(at(7.6, -5.4, z + 0.12), rot(-7.0, -11.0, 0.0), 1.0);
    o.push(add(k.disc([0.0, 0.0, -0.2], [0.0, 0.0, 0.4], 1.35, 1.2, 0.12), 0.08));
    o.push(add(k.ell([0.0, 0.0, 0.75], [0.62, 0.62, 0.6]), 0.1));
    o.push(add(k.disc([0.0, 0.0, 1.2], [0.0, 0.0, 1.55], 0.95, 1.0, 0.1), 0.08));
    o.push(add(k.cone([0.0, 0.0, 1.4], [0.0, 0.0, 4.4], 0.64, 0.6), 0.05));
    o.push(tongue(cfg, k.p(0.0, 0.0, 4.35), v(0.55, 0.1, 0.0), 1.7, 0.42));
    for (a, len) in [(-30.0, 1.6), (40.0, 2.4), (160.0, 1.3)] {
        let (s, c) = f64::to_radians(a).sin_cos();
        o.push(add(k.tube(&[[0.5 * s, -0.5 * c, 4.35], [0.66 * s, -0.66 * c, 3.8], [0.7 * s, -0.7 * c, 4.3 - len]], &[cfg.pick(0.26, 0.4), cfg.pick(0.26, 0.4), cfg.pick(0.36, 0.46)]), 0.08));
    }
    o.push(add(Ellipsoid(at(7.5, -5.4, z), v(1.9, 1.7, 0.36), M3::ID), 0.1)); // old wax
    o
}

/// The second contract, from her thumb to the floor; the end is still rolled up.
fn small_print(cfg: &Cfg) -> Vec<Op> {
    let (_, p) = sheet();
    let q = spline(&p, 4);
    let side = v(1.0, -0.06, 0.0);
    let w = 1.55;
    let t = cfg.pick(0.18, 0.28);
    let mut o = strip(&q, side, w, t);
    let e = p[p.len() - 1] + UP * 0.35;
    o.push(add(Cone(e - side * w, e + side * w, 0.62, 0.62), 0.05));
    for s in SIDES {
        o.push(sub(Sphere(e + side * ((w + 0.45) * s), 0.52), 0.05));
    }
    if !cfg.fdm {
        // lines, closer and closer toward the end
        let (mut run, mut next) = (0.0, 1.9);
        for k in q.windows(2) {
            let l = (k[1] - k[0]).len();
            let d = (k[1] - k[0]).unit();
            let n = side.cross(d).unit() * -1.0;
            let n = if n[1] < 0.0 || (n[1].abs() < 0.3 && n[2] > 0.0) { n } else { n * -1.0 };
            while next < run + l && next < 16.4 {
                let c = k[0] + d * (next - run) + n * (t + 0.03);
                let short = if (next * 7.0).sin() > 0.55 { 0.5 } else { 0.0 };
                o.push(sub(Cone(c - side * 1.2, c + side * (1.2 - short), 0.12, 0.12), 0.03));
                next += if next < 6.0 { 0.7 } else { 0.46 };
            }
            run += l;
        }
    }
    o
}

/// Strongbox at her right, and the shield of the guild against the end of the desk.
fn treasure(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-7.6, 1.2, FLOOR), rot(0.0, 0.0, -24.0), 1.0);
    let t = cfg.pick(0.3, 0.4);
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 1.3], [2.3, 1.5, 1.4], 0.12), 0.05),
        add(l.cuboid([0.0, 0.0, 2.85], [2.4, 1.6, 0.42], 0.3), 0.05),
        sub(l.cuboid([0.0, -1.75, 2.42], [2.6, 0.3, 0.1], 0.03), 0.03),
    ];
    for x in [-1.6, 0.0, 1.6] {
        // iron bands with nails
        o.push(add(l.cuboid([x, 0.0, 1.75], [0.34, 1.72, 1.7], 0.15), 0.04));
        for z in cfg.choose(vec![0.6, 1.9], vec![1.2]) {
            o.push(add(Sphere(l.p(x, -1.72, z), t), 0.04));
        }
    }
    o.push(add(l.cuboid([0.0, -1.8, 2.0], [0.62, 0.36, 0.62], 0.12), 0.04)); // lock
    o.push(sub(l.cone([0.0, -2.0, 1.95], [0.0, -2.5, 1.95], 0.2, 0.2), 0.03));
    // shield
    let n = v(-0.82, -0.36, 0.4).unit();
    let m = basis(n, UP);
    let s = Local(at(-5.85, -6.0, FLOOR + 2.6), M3([m.0[0], m.0[1], n]), 1.0);
    let half = |y: f64| interp(y, &[(-2.9, 0.12), (-2.2, 1.0), (-1.2, 1.72), (0.2, 2.1), (2.4, 2.2)]);
    let bow = move |p: V3| {
        let q = s.local(p);
        let z = q[2] + 0.09 * q[0] * q[0];
        smax(((q[0].abs() - half(q[1])) * 0.85).max(q[1] - 2.4).max(-2.95 - q[1]), z.abs() - 0.36, 0.1) * 0.85
    };
    let e = s.r.extent(v(2.4, 3.1, 0.9));
    o.push(add(Func(bow, s.c - e, s.c + e), 0.05));
    let arch = |x: f64, y: f64, z: f64| [x, y, z - 0.09 * x * x];
    let mut rim: Vec<[f64; 3]> = linspace(2.25, -2.8, 9).map(|y| arch(half(y) - 0.12, y, 0.25)).collect();
    rim.extend(linspace(-2.6, 2.25, 9).map(|y| arch(-half(y) + 0.12, y, 0.25)));
    rim.push(arch(half(2.25) - 0.12, 2.25, 0.25));
    o.push(add(s.tube(&rim, &[t]), 0.05));
    // hammer and two coins
    o.push(add(s.cone([0.0, -1.9, 0.35], [0.0, 1.2, 0.35], t + 0.04, t + 0.04), 0.05));
    o.push(add(s.cuboid([0.0, 1.2, 0.4], [1.05, 0.5, 0.36], 0.1), 0.05));
    for x in SIDES {
        o.push(add(s.disc([1.15 * x, -0.4, -0.1], [1.15 * x, -0.4, 0.52], 0.58, 0.52, 0.08), 0.05));
    }
    o
}

// ---------------------------------------------------------------- the guildmaster

type Cloth = Gown<fn(f64, f64) -> f64>;

fn bodice() -> Cloth {
    fn folds(_: f64, _: f64) -> f64 {
        0.0
    }
    let rows = vec![[-1.6, 3.5, 3.1, 0.0, 0.0], [0.4, 3.35, 2.9, 0.0, 0.0], [2.2, 3.25, 2.75, 0.0, 0.0], [4.0, 3.45, 2.75, 0.0, 0.0], [5.7, 3.5, 2.45, 0.0, 0.05], [6.9, 2.6, 1.95, 0.0, 0.1], [7.8, 1.75, 1.6, 0.0, 0.05]];
    Gown { rows, folds, frame: trunk() }
}
/// Skirt of heavy cloth to the floor.
fn skirt() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.3 * (9.0 * a + 0.6 * (2.0 * a).sin()).cos() * ((7.5 - z) / 6.0).clamp(0.0, 1.0)
    }
    let rows = vec![[FLOOR, 4.9, 4.6, 0.0, 0.5], [2.4, 4.5, 4.2, 0.0, 0.4], [4.8, 4.0, 3.7, 0.0, 0.2], [6.8, 3.55, 3.2, 0.0, 0.0], [8.0, 3.2, 2.9, 0.0, -0.2], [8.9, 2.2, 2.0, 0.0, -0.3]];
    Gown { rows, folds, frame: Local(at(-0.3, 1.5, 0.0), M3::ID, 1.0) }
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (t, l, g, k) = (trunk(), head_frame(), bodice(), skirt());
    let mut o = Vec::new();
    // fur along the hem, on the side that is seen
    let (p, x): (Vec<V3>, Vec<V3>) = linspace(-120.0, 230.0, 37).map(|a| k.on(a, FLOOR + 0.55, 0.0)).unzip();
    let hem = fur(cfg, &p, &x, 0.6, 0.8, UP * -0.7, 1726);
    o.push(add(k, 0.2));
    o.extend(hem);
    for s in SIDES {
        o.push(add(t.ell([1.3 * s, -1.75, 4.6], [1.45, 1.15, 1.3]), 0.6));
    }
    // girdle with a clasp
    let belt = g.band(0.0, 360.0, 0.5, 0.15, cfg.pick(0.55, 0.62));
    let chain = [(-74.0, 7.0), (-52.0, 6.1), (-34.0, 4.9), (-15.0, 3.9), (0.0, 3.5), (15.0, 3.9), (34.0, 4.9), (52.0, 6.1), (74.0, 7.0)];
    let links = spline(&g.line(&chain, 0.75), 8);
    o.push(add(g, 0.5));
    o.push(add(belt, 0.1));
    o.push(add(Cone(t.p(0.0, 0.0, 6.8), l.p(0.0, 0.4, -1.2), 1.6, 1.45), 0.4));
    // fur collar, open in front
    let ring: Vec<V3> = linspace(28.0, 332.0, 21).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); t.p(2.45 * s, 0.15 - 2.1 * c, 6.9 + 0.35 * (1.0 - c)) }).collect();
    let out: Vec<V3> = linspace(28.0, 332.0, 21).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); t.dir(s, -c, 0.25) }).collect();
    o.extend(fur(cfg, &ring, &out, 0.8, 1.0, t.dir(0.0, 0.0, -0.6), 1727));
    // chain of office: plates on a cord, the great seal at its lowest point
    o.push(add(curve(&links, &[cfg.pick(0.34, 0.44)]), 0.05));
    let step = cfg.choose(5, 9);
    let n = t.dir(0.0, -1.0, 0.1);
    for (i, w) in links.windows(2).enumerate() {
        if i % step == step / 2 {
            let q = (n + t.dir(0.0, 0.0, 0.35) + (w[0] - t.p(0.0, 0.0, 5.0)) * 0.12).perp((w[1] - w[0]).unit()).unit();
            o.push(add(Disc(w[0] - q * 0.4, w[0] + q * 0.42, cfg.pick(0.52, 0.66), 0.1), 0.04));
        }
    }
    let c = links[links.len() / 2] - t.dir(0.0, 0.0, 1.0) * 0.9;
    o.push(add(Disc(c - n * 0.5, c + n * 0.42, 1.0, 0.12), 0.05));
    o.push(add(hoop(c + n * 0.4, n, 0.78, cfg.pick(0.24, 0.32)), 0.04));
    o.push(add(Sphere(c + n * 0.35, 0.42), 0.05));
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    // right fist round the seal, still trembling
    let hold = Hold { c: at(SEAL.0, SEAL.1, DESK + 2.95), axis: UP, rh: cfg.r_haft(0.5), out: v(-0.75, 0.35, 0.0), thumb: 1.0 };
    let (mut o, e, w) = arm(cfg, t.p(-3.1, 0.1, 6.1), hold, v(-1.0, 0.5, 0.6), 1.06, 1.16);
    let mut cuffs = vec![(e, w)];
    // left hand holds the sheet by its edge, thumb over a clause
    let (c, _) = sheet();
    let sh = t.p(3.1, 0.1, 6.1);
    let f = v(-0.75, -0.25, 0.45).unit();
    let c = c + v(1.55, 0.35, -0.2);
    let (e, w) = two_bone(sh, c - f * 1.05, 4.2, 4.0, v(1.0, 0.6, -0.6));
    o.extend(sleeved(cfg, sh, e, w, 1.06));
    o.push(add(Cone(w, c, 0.68, 0.6), 0.2));
    o.extend(hand(cfg, c, f, v(-0.2, -1.0, 0.0), 1.14, true, [(9.0, 1.0), (7.0, 1.05), (9.0, 1.0), (14.0, 0.95)], 0.2));
    cuffs.push((e, w));
    for (i, (e, w)) in cuffs.into_iter().enumerate() {
        // sleeve to the forearm, a cuff of fur
        let d = (w - e).unit();
        let p = mix(e, w, 0.55);
        o.push(add(union![0.3; Sphere(e, 1.12), Cone(e, p, 1.12, 1.25)], 0.2));
        let (q, x) = circle(p, basis(d, v(0.1, 0.2, 1.0)), 1.15, 1.15);
        o.extend(fur(cfg, &q, &x, 0.52, 0.7, d * 0.4, 1730 + i as u64));
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let (l, t) = (head_frame(), trunk());
    let who = Woman {
        look: (0.08, 0.0),
        brows: [0.0, 0.2],
        nose: (0.66, 0.42),
        broad: 1.17,
        // content
        mouth: [[-0.7, -1.8, -1.2], [-0.25, -2.1, -1.38], [0.25, -2.1, -1.38], [0.72, -1.78, -1.12]],
    };
    let mut o = woman(cfg, &l, &who);
    let gold = |p: V3, d: V3, r: f64| [add(hoop(p, d, r, cfg.pick(0.32, 0.42)), 0.05), add(hoop(p + d.unit() * 0.5, d, r, cfg.pick(0.32, 0.42)), 0.05)];
    // a braid laid over the head like a crown, with three rings
    let crown: Vec<V3> = linspace(-100.0, 100.0, 9).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); l.p(2.05 * s, 0.05, 0.35 + 2.15 * c) }).collect();
    o.push(add(curve(&crown, &[0.6]), 0.06));
    o.extend(plait(cfg, &crown, l.dir(0.0, -0.5, 1.0), 0.85));
    for i in [2usize, 4, 6] {
        o.extend(gold(crown[i], crown[i + 1] - crown[i - 1], 0.86));
    }
    // two braids that swing forward over the desk
    for s in SIDES {
        let line = [l.p(1.6 * s, 0.4, -1.0), l.p(1.9 * s, -0.5, -2.1), t.p(1.9 * s, -3.0, 7.0) - UP * 0.4, t.p(2.0 * s, -3.4, 6.0) - UP * 1.6, t.p(2.0 * s + 0.2, -3.6, 5.2) - UP * 2.8];
        o.push(add(curve(&line[..4], &[0.55]), 0.06));
        o.extend(plait(cfg, &line, v(0.2 * s, -1.0, 0.2), 0.88));
        o.extend(gold(mix(line[2], line[3], 0.2), line[3] - line[2], 0.84));
        o.extend(gold(mix(line[3], line[4], 0.45), line[4] - line[3], 0.8));
        o.push(add(l.sphere([2.0 * s, -0.25, -1.1], 0.42), 0.08));
    }
    // knot at the back
    o.push(add(l.ell([0.0, 2.35, 0.1], [1.35, 1.0, 1.2]), 0.15));
    for k in cfg.choose(vec![-0.5, 0.0, 0.5], vec![0.0]) {
        o.push(sub(hoop(l.p(0.0, 2.35 + 0.1 * k, 0.1 + 0.9 * k), l.dir(0.3, 0.2, 1.0), 1.4 - 0.5 * f64::abs(k), 0.16), 0.1));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor()];
    ops.extend(desk(cfg));
    ops.extend(treasure(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(papers(cfg));
    ops.extend(small_print(cfg));
    ops.extend(arms(cfg));
    let crown = head_frame().p(0.0, 0.1, 3.2)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
