//! Gulon (#2685), Medium, 25 mm base: the glutton of Olaus Magnus (1555), a beast with a cat's face, a shaggy coat and a fox's
//! tail. It eats until its belly is tight as a drum and then squeezes between two trees to make room for more. This time it is
//! stuck, and a mouse sits on the last pie, just out of its reach.
//! The scene is laid out in a frame in which the beast faces -y with a tree on each side (x), then turned by `TURN`.
use crate::bases::base_dims;
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::legends::blades;
use crate::kits::sculpt::{boulder, disc, finish, ground, vine, Union};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Displace, Ellipsoid, Local, Op, Prim, Ring, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SEED: u64 = 2685;
const TURN: f64 = -50.0;
/// Middle of the skull, and where the face points: down at the pie.
const SKULL: V3 = v(0.0, -6.2, 8.8);
const FORWARD: V3 = v(-0.18, -1.0, -0.3);
/// The drum of a belly behind the trees: middle and radii.
const BELLY: [V3; 2] = [v(0.0, 5.0, 5.4), v(5.2, 4.9, 5.2)];
const CHEST: [V3; 2] = [v(0.0, -2.6, 6.3), v(3.7, 2.7, 3.7)];
/// The pie on the ground.
const PIE: V3 = v(-1.6, -9.0, 0.2);
/// Where the owl sits: the broken top of the tree on the left of the beast.
const STUMP: V3 = v(5.2, 0.3, 13.4);
/// Top of the highest leaf over the base top.
const TOP: f64 = 22.9;

fn line(l: &Local, q: &[V3], r: &[f64]) -> Tube {
    vine(&q.iter().map(|q| l.p(*q)).collect::<Vec<_>>(), r)
}

/// Pointed locks of hair on an ellipsoid, laid along `flow`. `keep` picks the places by their direction from the middle.
fn locks(o: &mut Vec<Op>, l: &Local, [c, r]: [V3; 2], n: usize, len: f64, flow: V3, cfg: &Cfg, seed: u64, keep: impl Fn(V3) -> bool) {
    let mut g = Rng::new(seed);
    for i in 0..n {
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / n as f64;
        let a = 2.39996 * i as f64;
        let d = v((1.0 - z * z).sqrt() * a.cos(), (1.0 - z * z).sqrt() * a.sin(), z);
        let long = len * g.uniform(0.8, 1.25);
        if keep(d) {
            let root = c + d.zip(r, |a, b| a * b) * 0.95;
            let end = root + (flow.perp(d) + d * 0.3) * long;
            o.push(add(l.cone(root, end, 0.6, cfg.pick(0.24, 0.42)), 0.15));
        }
    }
}

/// Paw with claws. l: x across, y the back of the paw, z toward the claws.
fn paw(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    o.push(add(l.ball(V3::default(), v(1.2, 0.85, 1.25)), 0.25));
    for x in [-0.75, 0.0, 0.75] {
        o.push(add(l.sphere(v(x, 0.0, 0.95), 0.52), 0.06));
        o.push(add(l.cone(v(x, 0.05, 1.2), v(1.25 * x, -0.25, 2.3), 0.34, cfg.pick(0.22, 0.4)), 0.04));
    }
}

/// Belly, waist, chest, neck and legs under one shaggy coat, the fox's tail and the napkin.
fn body(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    let ell = |c: V3, r: V3| Box::new(l.ball(c, r)) as Box<dyn Prim>;
    let tube = |q: &[V3], r: &[f64]| Box::new(line(l, q, r)) as Box<dyn Prim>;
    let hair = Noise3::new(0.9, SEED);
    let deep = cfg.pick(0.13, 0.09);
    let q = *l;
    // strands along the body; the skin of the belly is stretched smooth at the back of the drum
    let coat = move |p: V3| {
        let p = q.inv(p);
        deep * hair.at(v(p[0], 0.35 * p[1], p[2])) * (if p[1] > 4.0 { 0.6 } else { 1.0 })
    };
    let trunk = vec![
        ell(BELLY[0], BELLY[1]),
        ell(v(0.0, 0.0, 6.0), v(3.0, 3.2, 3.6)),
        ell(CHEST[0], CHEST[1]),
        tube(&[v(0.0, -2.8, 7.0), v(0.0, -4.6, 8.0), SKULL], &[2.9, 2.5, 2.1]),
    ];
    o.push(add(Displace(Union(trunk, 0.7), coat.clone(), deep), 0.3));
    let reach = v(3.1, -6.7, 1.15);
    let brace = v(-4.7, -2.0, 8.6);
    let limbs = vec![
        // one foreleg grabs at the pie, the other pushes against the tree
        tube(&[v(2.4, -3.2, 5.6), v(4.1, -4.9, 3.4), reach], &[1.9, 1.4, 1.0]),
        tube(&[v(-2.2, -3.2, 6.0), v(-4.6, -4.4, 6.2), brace], &[1.9, 1.35, 1.0]),
        // hind legs braced against the ground
        tube(&[v(3.4, 5.4, 3.2), v(5.2, 5.8, 2.4), v(4.7, 7.4, 1.0)], &[2.2, 1.6, 1.05]),
        tube(&[v(-3.4, 5.4, 3.2), v(-5.2, 5.8, 2.4), v(-4.7, 7.4, 1.0)], &[2.2, 1.6, 1.05]),
    ];
    for limb in limbs {
        o.push(add(Displace(limb, coat.clone(), deep), 0.5));
    }
    paw(o, &Local { c: l.p(reach), r: l.r * basis(v(-0.75, -0.65, -0.08), UP), s: l.s }, cfg);
    paw(o, &Local { c: l.p(brace), r: l.r * basis(v(-0.15, 0.1, 1.0), v(0.0, -1.0, 0.1)), s: l.s }, cfg);
    for s in [-1.0, 1.0] {
        paw(o, &Local { c: l.p(v(4.7 * s, 7.6, 0.95)), r: l.r * basis(v(0.7 * s, 0.6, -0.1), UP), s: 0.95 }, cfg);
    }
    // long hair hangs from chest and neck; the belly has lost most of it
    let back = v(0.0, 1.0, -0.5);
    let n = cfg.choose(64, 34);
    // none under the napkin
    locks(o, l, CHEST, n, 1.7, back, cfg, SEED + 1, |d| d[1] < 0.35 && (d[1] > -0.55 || d[0].abs() > 0.6));
    locks(o, l, [v(0.0, -4.3, 7.8), v(2.6, 2.0, 2.6)], n / 2, 1.5, back, cfg, SEED + 2, |d| d[1] > 0.0 && d[1] < 0.6 && d[2] > -0.4);
    locks(o, l, BELLY, n, 1.3, back, cfg, SEED + 3, |d| d[2] > 0.55 && d[1] < 0.75);
    // the tail of a fox, straight up in alarm
    let tail = [v(0.0, 9.2, 6.6), v(0.4, 9.9, 9.4), v(0.4, 9.2, 12.4), v(-0.5, 8.0, 15.4)];
    o.push(add(Displace(line(l, &tail, &[1.0, 1.75, 1.75, cfg.pick(0.35, 0.5)]), coat, deep), 0.4));
    for (i, (x, y)) in [(1.0, 0.0), (0.3, 0.9), (-0.8, 0.5), (-0.8, -0.6), (0.3, -0.95)].into_iter().enumerate() {
        for z in [9.2, 11.2] {
            let root = v(0.4 + 1.2 * x, 9.4 + 1.2 * y, z + 0.3 * i as f64);
            let tip = root + v(0.7 * x - 0.2, 0.6 * y - 0.4, 2.0);
            o.push(add(l.cone(root, tip, 0.65, cfg.pick(0.26, 0.42)), 0.15));
        }
    }
    // napkin: a roll round the neck, the cloth on the chest, the knot behind
    o.push(add(Ring(l.p(v(0.0, -4.5, 7.9)), (l.r * v(0.0, -0.85, 0.5)).unit(), 2.45, 0.55), 0.1));
    o.push(add(l.cuboid(v(0.0, -5.2, 5.2), v(1.9, 1.9, 0.5), 0.15, basis(v(0.0, -1.0, -0.1), v(1.0, 0.0, 1.0))), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(l.cone(v(0.0, -3.3, 9.9), v(1.5 * s, -2.7, 11.3), 0.6, cfg.pick(0.4, 0.5)), 0.1));
    }
}

/// A cat's face, eyes on the pie, tongue out. x to its left, y up, z forward.
fn head(o: &mut Vec<Op>, scene: &Local, cfg: &Cfg) {
    let l = Local { c: scene.p(SKULL), r: scene.r * basis(FORWARD, UP), s: 1.0 };
    let tip = cfg.pick(0.28, 0.45);
    o.push(add(l.ball(V3::default(), v(2.65, 2.35, 2.4)), 0.3));
    // the mouth, open for the pie
    o.push(add(l.ball(v(0.0, -1.75, 1.5), v(1.25, 0.75, 1.25)), 0.25));
    o.push(sub(l.ball(v(0.0, -1.3, 2.5), v(0.95, 0.5, 1.1)), 0.08));
    o.push(add(line(&l, &[v(0.0, -1.6, 1.2), v(0.15, -1.6, 2.7), v(0.35, -2.4, 3.4), v(0.4, -3.3, 3.2)], &[0.55, 0.55, 0.5, 0.45]), 0.05));
    o.push(add(l.ball(v(0.0, -0.05, 2.45), v(0.55, 0.4, 0.45)), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere(v(0.62 * s, -0.6, 2.1), 0.78), 0.1));
        // cheeks still full of the last course
        o.push(add(l.ball(v(1.95 * s, -0.85, 0.9), v(1.2, 1.15, 1.2)), 0.3));
        o.push(add(l.cone(v(0.75 * s, -0.95, 2.35), v(0.8 * s, -1.75, 2.45), 0.34, tip), 0.04));
        // slit pupils, turned down to the pie
        let eye = v(1.05 * s, 0.7, 1.75);
        o.push(add(l.sphere(eye, 0.78), 0.05));
        o.push(sub(l.ball(eye + v(-0.12, -0.18, 0.78), v(cfg.pick(0.22, 0.3), 0.45, 0.35)), 0.03));
        // brows raised in the middle
        o.push(add(l.cone(v(0.5 * s, 1.75, 1.75), v(1.75 * s, 1.3, 1.35), 0.4, 0.32), 0.08));
        // ears with a tuft
        o.push(add(l.cone(v(1.45 * s, 1.5, 0.0), v(2.25 * s, 3.5, -0.2), 1.05, 0.42), 0.15));
        o.push(sub(l.cone(v(1.6 * s, 1.95, 0.95), v(2.15 * s, 3.1, 0.35), 0.42, 0.18), 0.06));
        o.push(add(l.cone(v(2.2 * s, 3.4, -0.2), v(2.65 * s, 4.4, -0.4), 0.42, tip), 0.08));
        // ruff of a lynx on the cheeks
        for (y, z) in [(-0.2, 0.2), (-1.1, 0.4), (-1.8, 0.7)] {
            o.push(add(l.cone(v(2.1 * s, y, z), v(3.7 * s, y - 0.9, z - 0.7), 0.65, tip), 0.15));
        }
        for (x, y) in [(0.55, -0.45), (0.95, -0.65)] {
            o.push(sub(l.sphere(v(x * s, y, 2.88 - 0.12 * x), cfg.pick(0.14, 0.2)), 0.02));
        }
    }
    // a leaf the trees have shed
    leaf(o, l.p(v(0.1, 2.2, 0.0)), l.r * v(0.4, 0.35, 0.8), cfg);
}

/// Leaf from a point along d.
fn leaf(o: &mut Vec<Op>, at: V3, d: V3, cfg: &Cfg) {
    let d = d.unit();
    o.push(add(Ellipsoid(at + d * 0.75, v(0.72, cfg.pick(0.36, 0.48), 1.15), basis(d, UP)), 0.05));
}

/// The two birches, bowed apart by the beast; one has lost its top.
fn trees(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    let bark = Noise3::new(0.8, SEED + 5);
    let deep = cfg.pick(0.28, 0.32);
    let q = *l;
    // dark bands across the white bark
    let bands = move |p: V3| {
        let p = q.inv(p);
        let a = bark.at(v(0.4 * p[0], 0.4 * p[1], 1.4 * p[2]));
        deep * ((a - 0.25) / 0.2).clamp(0.0, 1.0)
    };
    let left = [v(4.6, 0.0, -0.3), v(5.0, 0.0, 5.5), v(5.4, 0.1, 9.5), STUMP];
    let right = [v(-4.6, 0.0, -0.3), v(-5.0, 0.0, 5.5), v(-5.5, 0.1, 10.0), v(-5.2, 0.2, 15.0), v(-4.2, 0.0, 19.6)];
    for (path, radii) in [(&left[..], &[2.0, 1.75, 1.65, 1.55][..]), (&right[..], &[2.0, 1.75, 1.6, 1.2, 0.6][..])] {
        o.push(add(Displace(line(l, path, radii), bands.clone(), deep), 0.15));
        // roots
        let foot = path[0];
        for (x, y) in [(0.9, 0.5), (0.6, -0.9), (-0.3, 1.0), (-0.5, -1.0)] {
            let out = v(x * foot[0].signum(), y, 0.0);
            o.push(add(l.cone(v(foot[0], 0.0, 1.0) + out * 0.9, v(foot[0], 0.0, 0.2) + out * 2.8, 0.9, 0.45), 0.3));
        }
    }
    // the broken top is flat, for the owl to sit on
    o.push(sub(disc(l.p(STUMP), l.p(STUMP + UP * 2.4), 2.2, 2.2, 0.05), 0.05));
    for i in 0..7 {
        // splinters round the break
        let a = 0.9 * f64::from(i) + 0.3;
        let d = v(a.cos(), a.sin(), 0.0);
        let high = [1.9, 1.2, 1.6, 0.9, 1.5, 1.1, 1.7][i as usize];
        o.push(add(l.cone(STUMP + d * 1.1 - UP * 0.2, STUMP + d * 1.55 + UP * high, 0.55, cfg.pick(0.26, 0.42)), 0.08));
    }
    // twigs with leaves
    let twigs = [
        [v(-5.4, 0.2, 13.0), v(-6.9, -0.9, 14.6), v(-8.4, -1.6, 15.2)],
        [v(-5.2, 0.2, 15.0), v(-4.2, -1.8, 16.4), v(-3.4, -3.4, 16.6)],
        [v(-4.9, 0.2, 16.6), v(-6.2, 1.8, 18.0), v(-7.2, 3.0, 18.4)],
        [v(-4.4, 0.0, 18.8), v(-3.8, 0.0, 20.2), v(-3.0, 0.2, 21.1)],
    ];
    let fine = cfg.r_feature(0.5);
    for t in twigs {
        o.push(add(line(l, &t, &[0.75, 0.6, fine]), 0.12));
        let d = (t[2] - t[1]).unit();
        let side = d.cross(UP).unit();
        for k in [d + UP * 0.2, d * 0.4 + side, d * 0.4 - side, UP * 0.9 + side * 0.3] {
            leaf(o, l.p(t[2]), l.r * k, cfg);
        }
        for s in [-1.0, 1.0] {
            leaf(o, l.p(t[1]), l.r * (side * s + UP * 0.3), cfg);
        }
    }
}

/// The owl on the broken tree cannot look, but does. b: under its feet, facing -y.
fn owl(o: &mut Vec<Op>, b: &Local, cfg: &Cfg) {
    let tip = cfg.pick(0.28, 0.45);
    o.push(add(b.ball(v(0.0, 0.0, 1.8), v(1.5, 1.35, 2.0)), 0.1));
    o.push(add(b.ball(v(0.0, -0.1, 4.0), v(1.55, 1.3, 1.35)), 0.2));
    o.push(add(b.cone(v(0.0, 1.0, 1.4), v(0.0, 1.9, 0.2), 0.75, 0.5), 0.2));
    o.push(add(b.cone(v(0.0, -1.2, 3.8), v(0.0, -1.75, 3.35), 0.38, tip), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(b.cone(v(0.8 * s, -0.2, 4.9), v(1.4 * s, -0.2, 6.0), 0.55, tip), 0.12));
        o.push(add(b.sphere(v(0.65 * s, -1.0, 4.25), 0.62), 0.05));
        // the wing over one eye; the other wing has slipped
        let low = if s > 0.0 { 0.0 } else { -0.95 };
        o.push(add(b.cone(v(1.35 * s, -0.1, 2.5), v(1.3 * s, -1.2, 3.8 + low), 0.75, 0.6), 0.15));
        for (x, z) in [(0.25, 4.75), (0.1, 4.2), (0.3, 3.7)] {
            o.push(add(b.cone(v(1.3 * s, -1.25, 3.8 + low), v(x * s, -1.6, z + low), 0.5, cfg.pick(0.3, 0.42)), 0.05));
        }
    }
    // the eye that peeks
    o.push(sub(b.sphere(v(-0.55, -1.6, 4.4), cfg.pick(0.26, 0.34)), 0.03));
    // breast feathers
    for (x, z) in [(-0.6, 2.0), (0.0, 1.9), (0.6, 2.0), (-0.35, 1.2), (0.35, 1.2)] {
        o.push(sub(Ring(b.p(v(x, -1.25, z + 0.25)), b.r * v(0.0, 1.0, 0.0), 0.4, cfg.pick(0.12, 0.18)), 0.03));
    }
}

/// The last pie, and the mouse that has got there first.
fn pie(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    let at = |x: f64, y: f64, z: f64| l.p(PIE + v(x, y, z));
    o.push(add(disc(at(0.0, 0.0, -0.2), at(0.0, 0.0, 1.25), 1.5, 1.95, 0.1), 0.1));
    o.push(add(l.ball(PIE + v(0.0, 0.0, 1.2), v(1.75, 1.75, 0.8)), 0.1));
    for i in 0..12 {
        let a = std::f64::consts::TAU * f64::from(i) / 12.0;
        o.push(add(l.sphere(PIE + v(1.75 * a.cos(), 1.75 * a.sin(), 1.35), 0.42), 0.06));
    }
    for (x, y) in [(0.75, 0.55), (0.1, 0.95), (1.0, -0.2)] {
        let w = cfg.pick(0.16, 0.22);
        o.push(sub(l.cone(PIE + v(0.7 * x, 0.7 * y, 2.0), PIE + v(1.3 * x, 1.3 * y, 1.85), w, w), 0.03));
    }
    // it faces the beast and holds up a piece of crust. x to its left, y up, z forward
    let m = Local { c: at(-0.45, -0.55, 1.8), r: l.r * basis(v(0.25, 1.0, 0.0), UP), s: 1.0 };
    let tip = cfg.pick(0.28, 0.42);
    o.push(add(m.ball(v(0.0, 0.85, -0.1), v(0.95, 1.1, 0.9)), 0.1));
    let f = Local { c: m.p(v(0.0, 2.35, 0.2)), r: m.r * rot(-20.0, 0.0, 0.0), s: 1.0 };
    o.push(add(f.sphere(V3::default(), 0.85), 0.12));
    o.push(add(f.cone(v(0.0, -0.1, 0.4), v(0.0, -0.2, 1.35), 0.6, 0.3), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(f.ball(v(0.85 * s, 0.75, -0.2), v(0.7, 0.7, cfg.pick(0.36, 0.45))), 0.05));
        o.push(sub(f.sphere(v(0.42 * s, 0.25, 0.78), cfg.pick(0.18, 0.24)), 0.02));
        o.push(add(m.ball(v(0.6 * s, 0.15, 0.7), v(0.4, 0.35, 0.6)), 0.08));
    }
    o.push(add(m.cone(v(-0.6, 1.3, 0.2), v(-0.65, 1.1, 1.0), 0.42, 0.36), 0.08));
    o.push(add(m.cone(v(0.6, 1.4, 0.0), v(1.5, 2.1, 0.5), 0.42, 0.36), 0.08));
    o.push(add(m.cuboid(v(1.75, 2.5, 0.55), v(0.65, 0.6, cfg.pick(0.4, 0.48)), 0.12, rot(0.0, 0.0, 30.0)), 0.05));
    let tail = [v(0.0, 0.3, -0.7), v(0.5, -0.4, -1.2), v(1.5, -0.55, -1.0), v(2.2, -0.6, -0.1)];
    o.push(add(line(&m, &tail, &[0.4, cfg.pick(0.32, 0.42), cfg.pick(0.3, 0.42), tip]), 0.08));
}

/// Bone from a to b with two knobs at each end.
fn bone(o: &mut Vec<Op>, l: &Local, a: V3, b: V3, r: f64) {
    o.push(add(l.cone(a, b, r, r), 0.05));
    let side = (b - a).unit().cross(UP).unit() * (0.9 * r);
    for end in [a, b] {
        for s in [-1.0, 1.0] {
            o.push(add(l.sphere(end + side * s, 1.25 * r), 0.1));
        }
    }
}

/// What is left of the feast: a stack of plates licked clean, bones, a tipped tankard.
fn feast(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    let mut top = v(7.7, -4.9, 0.1);
    for (dx, dy) in [(0.0, 0.0), (0.2, -0.1), (-0.15, 0.1), (0.1, 0.15), (-0.2, -0.1), (0.15, 0.0)] {
        let c = v(7.7 + dx, -4.9 + dy, top[2]);
        o.push(add(disc(l.p(c), l.p(c + UP * 0.75), 1.15, 1.85, 0.08), 0.03));
        top = c + UP * 0.6;
    }
    bone(o, l, top + v(-1.1, 0.3, 0.45), top + v(1.1, -0.4, 0.5), 0.48);
    bone(o, l, v(-6.6, -5.0, 0.8), v(-8.6, -3.4, 0.8), 0.5);
    bone(o, l, v(-5.6, -7.2, 0.8), v(-7.4, -6.6, 0.8), 0.45);
    // tankard on its side
    let (a, b) = (v(9.0, 1.6, 1.3), v(9.0, 4.2, 1.4));
    o.push(add(disc(l.p(a), l.p(b), 1.15, 1.3, 0.1), 0.05));
    o.push(sub(disc(l.p(a - v(0.0, 0.6, 0.0)), l.p(a + v(0.0, 1.5, 0.0)), 0.72, 0.72, 0.05), 0.04));
    for t in [0.2, 0.8] {
        o.push(add(Ring(l.p(a.lerp(b, t)), l.r * v(0.0, 1.0, 0.0), 1.15 + 0.12 * t, cfg.pick(0.24, 0.32)), 0.04));
    }
    o.push(add(line(l, &[v(9.0, 2.0, 2.3), v(9.1, 2.2, 3.5), v(9.1, 3.5, 3.6), v(9.0, 3.8, 2.4)], &[0.42, 0.42]), 0.08));
}

/// Forest floor, torn up where the claws have scrabbled.
fn floor(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    let w = cfg.pick(0.24, 0.32);
    for x in [-0.8, 0.0, 0.8] {
        // furrows in front of the reaching paw and behind the hind feet
        o.push(sub(l.cone(v(1.2 + 0.7 * x, -8.6 - 0.8 * x, 0.55), v(2.4 + 0.7 * x, -7.5 - 0.8 * x, 0.5), w, w), 0.05));
        for s in [-1.0, 1.0] {
            o.push(sub(l.cone(v(s * (5.6 + 0.6 * x), 8.6 - 0.6 * x, 0.55), v(s * (6.5 + 0.6 * x), 9.4 - 0.6 * x, 0.6), w, w), 0.05));
        }
    }
    let mut g = Rng::new(SEED + 7);
    for (x, y, s) in [(-9.6, 2.4, 1.1), (0.8, 10.6, 0.8), (4.4, -9.6, 0.9)] {
        o.push(add(boulder(l.p(v(x, y, 0.3)), v(s, 0.85 * s, 0.75 * s), &mut g, 16), 0.08));
    }
    for (i, (x, y, z)) in [(-8.0, 5.6, 2.8), (-9.6, -0.4, 2.3), (8.2, 6.4, 2.4), (-4.2, -9.6, 1.9)].into_iter().enumerate() {
        o.extend(blades(cfg, l.p(v(x, y, 0.2)), z, 6, SEED + 10 + i as u64));
    }
    for (x, y, a) in [(9.9, -1.0, 0.4), (2.4, -10.2, 2.2), (-8.0, 7.8, 4.0)] {
        leaf(o, l.p(v(x, y, 0.5)), v(f64::cos(a), f64::sin(a), 0.1), cfg);
    }
}

fn turf(x: f64, y: f64) -> f64 {
    0.45 + 0.12 * (0.9 * x + (0.6 * y).sin()).sin() + 0.09 * (1.1 * y - 0.5 * x).sin()
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let (_, h, r_top) = base_dims(DIAM);
    let l = Local { c: UP * h, r: rot(0.0, 0.0, TURN), s: 1.0 };
    let mut o = vec![ground(h, r_top, 1.0, turf)];
    trees(&mut o, &l, cfg);
    body(&mut o, &l, cfg);
    head(&mut o, &l, cfg);
    owl(&mut o, &Local { c: l.p(STUMP - UP * 0.4), r: l.r * rot(0.0, 0.0, 15.0), s: 1.0 }, cfg);
    pie(&mut o, &l, cfg);
    feast(&mut o, &l, cfg);
    floor(&mut o, &l, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.1, cfg.pick(0.0, 0.05), &parts(cfg))?, &[("top", TOP)])
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(super::DIAM, super::parts);
    }
}
