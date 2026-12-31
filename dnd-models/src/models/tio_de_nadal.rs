//! Tió de Nadal (#2791), Large, 50 mm base: the Christmas log of Catalan folklore, with a painted face, a red cap and two front legs.
//! It is fed from early December and kept warm under a blanket. At Christmas the children beat it with sticks and sing until it drops
//! sweets and small presents; a salt herring means that it is empty.
//! Here a goblin has come back alone for a second helping and hit too hard. Everything came at once: it is stuck to the chest in parcels,
//! nuts and sweets, the stick still raised, the herring on its head. The log has its eyes shut and looks relieved.
//! The log runs from its face in front (-x, -y) to the heap behind it (+x, +y); the goblin looks out of the heap beside it.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, v, M3, UP, V3};
use crate::kits::candy::wrapped;
use crate::kits::folklore::fish;
use crate::kits::goblin::{self, Mood};
use crate::kits::legends::{blades, floor, hide, soil};
use crate::kits::place::{facing, two_bone, Local};
use crate::kits::pose::fist;
use crate::kits::sculpt::{finish, vine};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 50.0;
const SEED: u64 = 2791;
/// Middle of the cut end that carries the face, and of the other one.
const FACE: V3 = v(-11.3, -12.1, 11.3);
const REAR: V3 = v(3.1, 2.6, 6.9);
/// Radius of the log.
const R: f64 = 7.0;
/// The wood of the face lies this far behind the rim of bark.
const SUNK: f64 = 0.4;
/// The blanket: where it starts behind the face, how far it reaches past the other end, half its angle round the log.
const BLANKET: [f64; 3] = [10.5, 2.4, 1.9];
/// The heap of presents, half an ellipsoid.
const HEAP: V3 = v(12.7, 7.0, 0.0);
const HEAP_R: V3 = v(10.0, 9.5, 7.0);
const CHEST: V3 = v(14.5, 6.5, 8.8);
const HEAD: V3 = v(14.3, 5.9, 14.6);
const HEAD_S: f64 = 1.2;
/// The goblin's hands: the right one on the heap, the left one round the stick.
const HANDS: [V3; 2] = [v(11.6, 3.2, 7.2), v(20.4, 3.0, 15.4)];
const ARM: f64 = 3.9;
/// Direction of the stick, its length below and above the hand, and its radius.
const STICK: V3 = v(0.02, 0.28, 0.96);
const STICK_LEN: [f64; 2] = [2.6, 11.5];
const STICK_R: f64 = 0.95;
/// Upper end of the stick, the top of the figure.
const TOP: f64 = 27.3;

/// x to the log's left, -y out of its face, z up; the origin is the middle of the face.
fn log_frame(at: &Local) -> Local {
    Local::new(at.at(FACE), facing(FACE - REAR, UP), 1.0)
}

fn long() -> f64 {
    (REAR - FACE).len()
}

fn head_frame(at: &Local) -> Local {
    Local::new(at.at(HEAD), facing(v(-0.3, -1.0, 0.12), UP), HEAD_S)
}

fn shoulder(s: f64) -> V3 {
    CHEST + v(2.9 * s, -0.1, 2.3)
}

/// Point of the heap over (x, y), counted from its middle in parts of its radii, and the normal there.
fn on_heap(x: f64, y: f64) -> (V3, V3) {
    let u = v(x, y, (1.0 - x * x - y * y).max(0.0).sqrt());
    (HEAP + u.zip(HEAP_R, |a, b| a * b), u.zip(HEAP_R, |a, b| a / b).unit())
}

/// Bark round a straight log with cut ends: long ridges that wander and break off.
fn bark(cfg: &Cfg, l: Local, len: f64) -> Op {
    let (wave, chip) = (Noise3::new(3.0, SEED + 1), Noise3::new(0.9, SEED + 2));
    let deep = cfg.pick(0.2, 0.14);
    let f = move |p: V3| {
        let q = l.local(p);
        let w = q[0].atan2(q[2]);
        let turn = 0.5 * wave.at(v(q[0], 0.35 * q[1], q[2]));
        let ridge = deep * (22.0 * (w + 0.22 * turn) + 1.3 * (0.8 * q[1]).sin()).sin() + 0.12 * chip.at(v(q[0], 0.4 * q[1], q[2]));
        let side = q[0].hypot(q[2]) - R - ridge - 0.22 * turn;
        0.8 * smax(side, (-q[1]).max(q[1] - len), 0.25)
    };
    let (a, b) = (l.c, l.p(0.0, len, 0.0));
    let m = V3::splat(R + 0.8);
    add(Func(f, a.min(b) - m, a.max(b) + m), 0.2)
}

/// Log, the stub of a branch, and the two front legs.
fn log(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = log_frame(at);
    o.push(bark(cfg, l, long()));
    o.push(add(l.disc([5.6, 7.2, -1.6], [9.3, 6.6, 0.4], 1.5, 1.2, 0.15), 0.4));
    o.push(sub(Ring(l.p(9.3, 6.6, 0.4), l.dir(3.7, -0.6, 2.0), 0.6, cfg.pick(0.14, 0.2)), 0.04));
    for s in [-1.0, 1.0] {
        let hip = l.p(3.9 * s, 4.2, -4.8);
        let foot = hip + l.dir(1.0, 0.0, 0.0) * (2.3 * s) + l.dir(0.0, -1.0, 0.0) * 0.8;
        let foot = at.at(v(foot[0], foot[1], -0.4));
        o.push(add(hide(Cone(hip, foot, 1.55, 1.3), 0.8, 0.12, SEED + 3), 0.4));
        let knot = hip.lerp(foot, 0.55);
        o.push(add(Sphere(knot + l.dir(0.3 * s, -1.0, 0.0) * 1.1, 0.7), 0.3));
    }
}

/// The painted face on the cut end: eyes shut in relief, a peg for a nose, round cheeks, a wide smile.
fn face(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = log_frame(at);
    let y = SUNK;
    o.push(sub(l.disc([0.0, -2.0, 0.0], [0.0, y, 0.0], R - 0.9, R - 0.9, 0.1), 0.05));
    let ring = cfg.pick(0.15, 0.22);
    for r in [4.95, 5.55] {
        o.push(sub(Ring(l.p(0.0, y, 0.0), l.dir(0.0, 1.0, 0.0), r, ring), 0.04));
    }
    let b = cfg.pick(0.42, 0.52);
    for s in [-1.0, 1.0] {
        // the shut eye, an arch with two lashes at its outer end
        o.push(add(l.ell([2.2 * s, y + 0.1, 1.45], [1.35, 0.55, 1.05]), 0.15));
        let lid = [[0.95 * s, y - 0.2, 1.0], [1.5 * s, y - 0.5, 1.75], [2.25 * s, y - 0.55, 2.0], [3.0 * s, y - 0.5, 1.7], [3.5 * s, y - 0.2, 0.95]];
        o.push(add(l.vine(&lid, &[b]), 0.06));
        for (x, z) in [(4.15, 1.55), (3.75, 2.2)] {
            o.push(add(l.cone([(x - 0.95) * s, y - 0.25, z - 0.35], [x * s, y - 0.2, z], 0.9 * b, 0.8 * b), 0.06));
        }
        // brow, lifted in the middle
        o.push(add(l.vine(&[[0.9 * s, y - 0.1, 3.95], [2.0 * s, y - 0.2, 3.75], [3.2 * s, y - 0.1, 3.05]], &[1.1 * b, 1.35 * b, b]), 0.08));
        // cheek
        o.push(add(l.disc([3.75 * s, y + 0.3, -0.75], [3.75 * s, y - 0.4, -0.75], 1.15, 1.05, 0.2), 0.05));
    }
    o.push(add(l.cone([0.0, y + 0.4, 0.2], [0.0, y - 2.5, 0.35], 0.95, 1.15), 0.12));
    let smile = [[-3.2, y - 0.1, -2.0], [-1.9, y - 0.1, -3.2], [0.0, y - 0.1, -3.7], [1.9, y - 0.1, -3.2], [3.2, y - 0.1, -2.0]];
    o.push(sub(l.vine(&smile, &[0.3, 0.75, 1.0, 0.75, 0.3]), 0.06));
    // tongue
    o.push(add(l.ell([0.35, y + 0.45, -4.05], [0.95, 0.5, 0.55]), 0.06));
}

/// The barretina: a black band and a long red cap whose end hangs down on the log's left.
fn cap(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = log_frame(at);
    let line = [[0.0, 5.0, 7.4], [0.7, 5.2, 10.4], [3.4, 4.6, 12.2], [6.2, 3.6, 10.6], [7.5, 3.0, 7.4], [7.6, 2.9, 4.6]];
    o.push(add(l.vine(&line, &[4.2, 3.6, 2.7, 2.2, 1.8, 1.5]), 0.3));
    let w = cfg.pick(0.24, 0.32);
    for x in [-0.9, 0.5, 1.7] {
        // creases where it folds over
        o.push(sub(l.vine(&[[x - 0.8, 1.5 + 0.2 * x, 9.6], [x + 0.6, 1.6, 11.0], [x + 2.0, 2.2, 11.6]], &[0.5 * w, w, 0.5 * w]), 0.12));
    }
    o.push(add(l.disc([0.0, 5.0, 4.6], [0.0, 5.0, 8.1], 4.5, 4.55, 0.35), 0.06));
}

/// The blanket over the rear half: a shell with folds that open toward the hem, a checked weave and a fringe.
fn blanket(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = log_frame(at);
    let [y0, over, half] = BLANKET;
    let y1 = long() + over;
    let thick = cfg.pick(1.1, 1.25);
    // distance of its outside from the axis of the log
    let outside = move |w: f64, y: f64| {
        let hem = (w.abs() / half).powi(2);
        R + thick + hem * (0.42 * (1.15 * y + 0.8 * w.signum()).sin() + 0.25) + 0.3 * ((y - y1) / 4.0).exp()
    };
    let line = cfg.pick(0.17, 0.2);
    let gap = cfg.pick(2.4, 3.2);
    let f = move |p: V3| {
        let q = l.local(p);
        let (w, r) = (q[0].atan2(q[2]), q[0].hypot(q[2]));
        let seam = |x: f64| {
            let d = (x / gap - (x / gap).round()).abs() * gap;
            line * (1.0 - d / 0.38).max(0.0)
        };
        let out = r - outside(w, q[1]) + seam(q[1] - y0 - 0.5 * gap).max(seam(w * (R + thick)));
        let edge = (w.abs() - half) * r.min(R + 2.0);
        0.75 * smax(smax(out, (R - 0.6) - r, 0.2), edge.max(y0 - q[1]).max(q[1] - y1), 0.3)
    };
    let (a, b) = (l.p(0.0, y0, 0.0), l.p(0.0, y1, 0.0));
    let m = V3::splat(R + 3.0);
    o.push(add(Func(f, a.min(b) - m, a.max(b) + m), 0.05));
    // fringe: tassels that lie on the bark
    let t = cfg.pick(0.42, 0.55);
    let n = cfg.choose(12, 8);
    for s in [-1.0, 1.0] {
        for y in linspace(y0 + 0.7, long() - 0.7, n) {
            let q = |w: f64, r: f64| [r * w.sin() * s, y, r * w.cos()];
            let r = outside(half * s, y) - 0.55 * thick;
            o.push(add(l.vine(&[q(half - 0.06, r), q(half + 0.12, R + 0.55), q(half + 0.32, R + 0.3)], &[t, 1.1 * t, 1.3 * t]), 0.05));
        }
    }
}

/// Parcel with crossed ribbons and a bow. c: its middle, m: its axes, the third one up, e: half its edges.
fn parcel(o: &mut Vec<Op>, cfg: &Cfg, c: V3, m: M3, e: V3) {
    let l = Local::new(c, m, 1.0);
    o.push(add(Cuboid(c, e, 0.22, m), 0.05));
    let (w, t) = (cfg.pick(0.42, 0.55), cfg.pick(0.2, 0.26));
    o.push(add(l.cuboid([0.0; 3], [w, e[1] + t, e[2] + t], 0.12), 0.03));
    o.push(add(l.cuboid([0.0; 3], [e[0] + t, w, e[2] + t], 0.12), 0.03));
    let z = e[2] + t;
    let r = cfg.pick(0.38, 0.5);
    for s in [-1.0, 1.0] {
        // loop and loose end of the bow
        let up = z + 0.85;
        o.push(add(l.vine(&[[0.0, 0.0, z + 0.2], [0.9 * s, -0.35, up], [1.65 * s, 0.0, up - 0.2], [0.95 * s, 0.4, z + 0.3], [0.0, 0.0, z + 0.2]], &[r]), 0.05));
        o.push(add(l.vine(&[[0.0, 0.0, z + 0.2], [0.5 * s, -0.8, z + 0.25], [0.9 * s, -1.4, z + 0.1]], &[r, r, 1.1 * r]), 0.05));
    }
    o.push(add(l.sphere([0.0, 0.0, z + 0.3], 0.6), 0.05));
}

/// Walnut with its seam and wrinkles, the seam round the axis d.
fn walnut(o: &mut Vec<Op>, cfg: &Cfg, c: V3, d: V3, r: f64, seed: u64) {
    let m = basis(d, UP + v(0.1, 0.2, 0.0));
    o.push(add(hide(Ellipsoid(c, v(r, 1.1 * r, 0.95 * r), m), 0.55, cfg.pick(0.14, 0.1), seed), 0.04));
    o.push(add(Ring(c, d.unit(), 1.02 * r, cfg.pick(0.2, 0.3)), 0.06));
}

/// Hazelnut: smooth, pointed along d, with a rough disc at its foot.
fn hazelnut(o: &mut Vec<Op>, c: V3, d: V3, r: f64) {
    let d = d.unit();
    o.push(add(Sphere(c, r), 0.04));
    o.push(add(Cone(c + d * (0.4 * r), c + d * (1.15 * r), 0.65 * r, 0.25 * r), 0.2));
    o.push(sub(Ring(c - d * (0.62 * r), d, 0.8 * r, 0.14), 0.04));
}

/// Bar of nougat with almonds in it, on a wafer.
fn nougat(o: &mut Vec<Op>, c: V3, m: M3) {
    let l = Local::new(c, m, 1.0);
    o.push(add(l.cuboid([0.0; 3], [2.9, 1.25, 0.65], 0.2), 0.05));
    for (x, y) in [(-2.1_f64, 0.4), (-1.2, -0.5), (-0.2, 0.45), (0.8, -0.35), (1.7, 0.5), (2.2, -0.6)] {
        let turn = basis(UP, v(x.sin(), y, 0.0));
        o.push(add(l.ell_r([x, y, 0.6], [0.35, 0.58, 0.32], turn), 0.05));
    }
}

/// The parcels: (middle, half edges, turn in degrees, lean of the upper side).
fn parcels() -> Vec<(V3, V3, f64, V3)> {
    let on = |x: f64, y: f64, sink: f64| {
        let (p, n) = on_heap(x, y);
        (p + n * sink, (n + UP * 0.8).unit())
    };
    let (a, b, c, d) = (on(0.62, -0.42, 0.7), on(0.4, 0.5, 0.8), on(-0.12, 0.78, 0.7), on(-0.12, 0.2, 1.2));
    vec![
        (v(12.6, -4.4, 2.2), v(2.9, 2.4, 2.2), 14.0, UP),
        (v(17.6, -9.4, 1.6), v(2.1, 1.7, 1.6), -28.0, v(0.1, -0.08, 1.0)),
        (a.0, v(2.2, 1.9, 1.7), -20.0, a.1),
        (b.0, v(2.3, 2.0, 1.8), 35.0, b.1),
        (c.0, v(2.5, 1.8, 1.7), 10.0, c.1),
        (d.0, v(1.9, 1.7, 1.5), 50.0, d.1),
    ]
}

fn turned(deg: f64, up: V3) -> M3 {
    let (s, c) = deg.to_radians().sin_cos();
    basis(up, v(-s, c, 0.0))
}

/// Everything the log had in it: a mound covered with parcels, nuts, nougat and wrapped sweets, some of them rolled away.
fn heap(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    o.push(add(hide(Ellipsoid(at.at(HEAP), HEAP_R - V3::splat(0.3), M3::ID), 1.6, 0.3, SEED + 4), 0.3));
    let boxes = parcels();
    for (c, e, deg, up) in &boxes {
        parcel(o, cfg, at.at(*c), turned(*deg, *up), *e);
    }
    let bars = [(0.1, -0.68, 65.0), (0.7, 0.05, 80.0), (-0.5, 0.62, -40.0)];
    let mut taken: Vec<(V3, f64)> = boxes.iter().map(|(c, e, _, _)| (*c, 0.85 * e.len())).collect();
    for (x, y, deg) in bars {
        let (p, n) = on_heap(x, y);
        nougat(o, at.at(p + n * 0.5), turned(deg, n));
        taken.push((p, 2.3));
    }
    let l = log_frame(&Local::new(v(0.0, 0.0, 0.0), M3::ID, 1.0));
    let mut g = Rng::new(SEED + 5);
    let n = cfg.choose(95, 62);
    let mut kind = 0;
    for i in 0..n {
        let z = 0.12 + 0.86 * (i as f64 + 0.5) / n as f64;
        let (s, c) = (2.39996 * i as f64).sin_cos();
        let w = (1.0 - z * z).sqrt();
        let (p, out) = on_heap(w * c, w * s);
        let r = g.uniform(0.95, 1.3);
        let d = v(g.uniform(-1.0, 1.0), g.uniform(-1.0, 1.0), g.uniform(-0.3, 0.3)).perp(out).unit();
        let q = l.local(p);
        let hidden = q[1] < long() + 1.0 && q[0].hypot(q[2]) < R + 1.5;
        let goblin = (p - CHEST).with_z(0.0).len() < 3.4 || (p - HANDS[0]).len() < 1.9;
        if hidden || goblin || p.with_z(0.0).len() > 21.6 || taken.iter().any(|(c, far)| (p - *c).len() < far + 0.5 * r) {
            continue;
        }
        let c = at.at(p + out * (0.35 * r));
        match kind % 5 {
            0 | 2 | 4 => o.extend(wrapped(cfg, c, d, r)),
            1 => walnut(o, cfg, c, d, 1.1 * r, SEED + 20 + i as u64),
            _ => hazelnut(o, c, (d + out).unit(), 0.95 * r),
        }
        kind += 1;
    }
    // rolled away
    for (i, (x, y, deg)) in [(7.2, -8.2, 20.0_f64), (10.8, -11.4, 80.0), (12.6, -15.4, 140.0), (20.6, -4.4, 60.0), (7.6, -4.2, 110.0)].into_iter().enumerate() {
        let (s, k) = deg.to_radians().sin_cos();
        let (c, d) = (at.p(x, y, 1.15), v(k, s, 0.1));
        match i {
            1 => walnut(o, cfg, c, d, 1.3, SEED + 10),
            4 => hazelnut(o, c, d, 1.15),
            _ => o.extend(wrapped(cfg, c, d, 1.2)),
        }
    }
}

/// The goblin, stuck to the chest: shirt with a collar, the right hand on the heap, the left one with the stick, the herring on its head.
fn goblin_child(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let b = Local::new(at.at(CHEST), facing(v(-0.12, -1.0, 0.0), UP), 1.0);
    o.push(add(b.ell([0.0, 0.0, 0.0], [2.9, 2.25, 3.4]), 0.1));
    o.push(add(b.ell([0.0, 0.1, 2.1], [3.3, 1.7, 1.35]), 0.5));
    o.push(add(b.cone([0.0, 0.0, 2.6], [0.0, -0.3, 4.4], 1.25, 1.15), 0.3));
    o.push(add(b.vine(&[[-1.6, 0.3, 3.2], [-0.9, -1.2, 3.0], [0.0, -1.7, 2.6], [0.9, -1.2, 3.0], [1.6, 0.3, 3.2]], &[cfg.pick(0.45, 0.55)]), 0.1));
    for z in [1.5, 0.2] {
        o.push(add(b.sphere([0.0, -2.15 + 0.12 * z, z], cfg.pick(0.38, 0.5)), 0.04)); // buttons
    }
    let grip = STICK.unit();
    for (s, hand) in [(-1.0, HANDS[0]), (1.0, HANDS[1])] {
        let (a, w) = (at.at(shoulder(s)), at.at(hand));
        let (e, w) = two_bone(a, w, ARM, ARM, v(0.9 * s, 0.3, -0.3));
        o.push(add(Cone(a, e, 1.35, 1.1), 0.4));
        o.push(add(Cone(e, e.lerp(w, 0.55), 1.1, 1.2), 0.25)); // sleeve
        o.push(add(Cone(e, w, 0.8, 0.72), 0.1));
    }
    let (body, detail) = fist(cfg, at.at(HANDS[1]), grip, v(0.6, 0.8, 0.0), 1.15);
    o.extend(body);
    o.push(add(hide(Cone(at.at(HANDS[1] - grip * STICK_LEN[0]), at.at(HANDS[1] + grip * STICK_LEN[1]), 0.85, STICK_R), 0.7, 0.06, SEED + 6), 0.05));
    let twig = at.at(HANDS[1] + grip * 7.2);
    o.push(add(Cone(twig, twig + v(-0.9, -0.9, 1.1), 0.7, 0.55), 0.2));
    o.extend(detail);
    // the right hand, flat on the heap, fingers toward the viewer
    let h = at.at(HANDS[0]);
    o.push(add(Ellipsoid(h, v(1.05, 1.1, 0.65), M3::ID), 0.2));
    let f = cfg.pick(0.42, 0.52);
    for i in 0..4 {
        let x = -0.75 + 0.5 * i as f64;
        o.push(add(vine(&[h + v(x, -0.5, 0.1), h + v(1.35 * x, -1.6, 0.05), h + v(1.6 * x, -2.4, -0.9)], &[f, f, 0.9 * f]), 0.06));
    }
    let k = head_frame(at);
    o.extend(goblin::head_ears(cfg, &k, Mood::Stare, [[3.7, 1.0, 1.7], [3.4, 1.6, -0.5]]));
    for s in [-1.0, 1.0] {
        // ridge that carries the brow, which reaches past the skull
        o.push(add(k.ell([1.05 * s, -0.95, 1.65], [0.8, 0.75, 0.36]), 0.15));
    }
    // salt herring across the crown, its head on the goblin's right
    let f = Local::new(k.p(0.0, 0.15, 2.85), k.r * basis(UP, v(1.0, 0.15, 0.0)), 1.15);
    o.extend(fish(cfg, &f, 0.35));
}

/// What it was fed: a bowl with bread and a mandarin, and peel beside it.
fn supper(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = Local::new(at.at(v(3.4, -16.2, 0.0)), M3::ID, 1.0);
    o.push(add(l.disc([0.0, 0.0, -0.4], [0.0, 0.0, 2.4], 2.1, 3.2, 0.2), 0.08));
    o.push(add(Ring(l.p(0.0, 0.0, 2.3), UP, 3.0, cfg.pick(0.4, 0.5)), 0.08));
    o.push(sub(l.ell([0.0, 0.0, 2.9], [2.5, 2.5, 1.5]), 0.08));
    // mandarin, half peeled: segments round its axis
    let c = l.p(-0.8, 0.3, 2.5);
    o.push(add(Sphere(c, 1.35), 0.05));
    for i in 0..8 {
        let (s, k) = (TAU * i as f64 / 8.0).sin_cos();
        let out = v(k, s, 0.0) * 1.38;
        o.push(sub(vine(&[c + out * 0.9 + UP * 0.3, c + out * 0.8 + UP * 0.85, c + UP * 1.4], &[cfg.pick(0.14, 0.2)]), 0.04));
    }
    // heel of bread
    let m = basis(v(0.5, -0.4, 0.8), UP + v(0.3, 0.0, 0.0));
    o.push(add(hide(Ellipsoid(l.p(1.1, -0.4, 2.3), v(1.2, 0.9, 1.6), m), 0.5, 0.1, SEED + 7), 0.05));
    // peel on the ground
    let r = cfg.pick(0.5, 0.6);
    for (x, y) in [(-4.6, -0.6), (-4.2, 1.6)] {
        o.push(add(l.vine(&[[x - 0.9, y, 0.9], [x, y + 0.4, 0.45], [x + 0.9, y - 0.2, 0.95]], &[r, 1.5 * r, r]), 0.06));
    }
}

fn ground_things(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 8);
    for (x, y, r) in [(-20.0, 1.5, 1.7), (-18.2, 4.0, 1.2), (-7.0, 17.6, 1.9), (-4.2, 19.2, 1.2), (-12.0, 9.0, 1.3)] {
        let turn = basis(UP, v(g.uniform(-1.0, 1.0), 1.0, 0.0));
        o.push(add(hide(at.ell_r([x, y, 0.35], [r, 0.8 * r, 0.65 * r], turn), 0.9, 0.12, SEED + 9), 0.08));
    }
    for (i, (x, y, z)) in [(-20.4, -3.0, 4.0), (-14.8, 11.8, 4.6), (-9.6, 13.4, 3.6), (0.6, 20.0, 4.2), (-1.0, -20.6, 3.0), (-16.4, 6.6, 3.4)].into_iter().enumerate() {
        o.extend(blades(cfg, at.p(x, y, 0.2), z, 6, SEED + 40 + i as u64));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let at = Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0);
    let mut o = vec![floor(DIAM, soil(cfg, SEED))];
    ground_things(&mut o, &at, cfg);
    log(&mut o, &at, cfg);
    face(&mut o, &at, cfg);
    cap(&mut o, &at, cfg);
    blanket(&mut o, &at, cfg);
    heap(&mut o, &at, cfg);
    supper(&mut o, &at, cfg);
    goblin_child(&mut o, &at, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.13, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> Local {
        Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0)
    }

    /// Distance to the nearest added part.
    fn near(o: &[Op], p: V3) -> f64 {
        o.iter().filter(|a| !a.cut).map(|a| a.prim.at(p)).fold(f64::INFINITY, f64::min)
    }

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    #[test]
    fn hands_are_within_reach() {
        for (s, hand) in [(-1.0, HANDS[0]), (1.0, HANDS[1])] {
            let far = (shoulder(s) - hand).len();
            assert!(far < 0.98 * 2.0 * ARM, "side {s}: {far:.2}");
        }
    }

    #[test]
    fn both_faces_and_the_herring_show() {
        // seen from the front and a little above
        let (o, at) = (parts(&Cfg::default()), world());
        let (l, k) = (log_frame(&at), head_frame(&at));
        let view = v(0.0, -0.94, 0.34).unit();
        let points = [
            l.p(-2.2, -0.9, 1.4),
            l.p(2.2, -0.9, 1.4),
            l.p(0.0, -0.9, -3.5),
            k.p(-0.9, -2.75, 0.7),
            k.p(0.9, -2.75, 0.7),
            k.p(0.0, -1.2, 3.6),
        ];
        for (i, q) in points.into_iter().enumerate() {
            for t in linspace(0.3, 40.0, 200) {
                let d = near(&o, q + view * t);
                assert!(d > 0.0, "point {i} is covered {t:.1} mm before it");
            }
        }
    }

    #[test]
    fn parcels_stay_on_the_base() {
        for (c, e, deg, up) in parcels() {
            let m = turned(deg, up);
            for i in 0..8 {
                let sign = |k: usize| if i >> k & 1 == 0 { -1.0 } else { 1.0 };
                let q = c + m * v(sign(0) * e[0], sign(1) * e[1], sign(2) * e[2]);
                assert!(q[0].hypot(q[1]) < DIAM / 2.0 - 0.6, "corner {q:?} of the parcel at {c:?}");
            }
        }
    }

    #[test]
    fn log_and_goblin_are_apart_above_the_heap() {
        for fdm in [false, true] {
            let (cfg, at) = (Cfg { fdm, ..Cfg::default() }, world());
            let (mut a, mut b) = (Vec::new(), Vec::new());
            log(&mut a, &at, &cfg);
            blanket(&mut a, &at, &cfg);
            cap(&mut a, &at, &cfg);
            goblin_child(&mut b, &at, &cfg);
            let h = base_dims(DIAM).1;
            for x in linspace(0.0, 24.0, 49) {
                for y in linspace(-8.0, 16.0, 49) {
                    for z in linspace(h + 7.5, h + 28.0, 42) {
                        let p = v(x, y, z);
                        let d = near(&a, p) + near(&b, p);
                        assert!(d > 0.8, "fdm {fdm}: {d:.2} mm at {p:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_stick_is_the_top() {
        let h = base_dims(DIAM).1;
        for fdm in [false, true] {
            let o = parts(&Cfg { fdm, ..Cfg::default() });
            let tip = HANDS[1] + STICK.unit() * STICK_LEN[1];
            assert!((tip[2] + STICK_R - TOP).abs() < 0.1, "tip at {:.2}", tip[2] + STICK_R);
            for x in linspace(-24.0, 24.0, 97) {
                for y in linspace(-24.0, 24.0, 97) {
                    let p = v(x, y, h + TOP + 0.15);
                    assert!(near(&o, p) > 0.0, "higher at {p:?}");
                }
            }
        }
    }
}
