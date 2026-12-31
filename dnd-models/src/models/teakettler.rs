//! Teakettler (#2810), Small, 25 mm base: a creature of American lumberjack folklore from Minnesota and Wisconsin, a small dog with stubby
//! legs and the ears of a cat. It walks only backward, steam pours from its mouth, and it whistles like a boiling kettle.
//! Here the camp cook has mixed the two up in the dark. The Teakettler stands on the grate over the fire with a pot holder on its back and
//! enjoys the warmth. The real kettle sits in front of it with a collar, a leash and a bone. A mouse with a thimble waits for tea.
//! The dog looks to the front and its right (x < 0), where the mouse stands; the kettle is on its left. Heights count from the base top.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::flame::Flame;
use crate::kits::legends::{blades, floor, fur, hide, soil};
use crate::kits::place::{facing, Disc, Local};
use crate::kits::sculpt::{boulder, finish, vine};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Func, Op, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SEED: u64 = 2810;
/// The dog: middle and half axes of its trunk (across, along, up), the way it stands, the middle of its head and where it looks.
const TRUNK: V3 = v(1.3, 3.2, 11.6);
const GIRTH: V3 = v(3.5, 5.2, 3.4);
const AHEAD: V3 = v(-0.55, -0.835, 0.0);
const HEAD: V3 = v(-1.2, -0.7, 16.0);
const GAZE: V3 = v(-0.6, -0.8, 0.1);
/// Tip of the left ear in the frame of the head, and its radius.
const EAR: [f64; 3] = [2.8, 0.5, 5.6];
/// The grate: height of its bars, half its width and half its length.
const GRATE: f64 = 6.2;
const FRAME: [f64; 2] = [3.9, 5.2];
const KETTLE: V3 = v(5.1, -6.4, 0.0);
const STAKE: V3 = v(9.8, -1.2, 0.0);
const MOUSE: V3 = v(-7.4, -4.4, -0.4);
/// The thimble in the frame of the mouse: how far ahead, its lower and upper end.
const THIMBLE: [f64; 3] = [-3.4, 3.4, 5.7];

fn world() -> Local {
    Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0)
}

fn dog() -> Local {
    Local::new(world().at(TRUNK), facing(AHEAD, UP), 1.0)
}

fn head_frame() -> Local {
    Local::new(world().at(HEAD), facing(GAZE, UP), 1.0)
}

fn kettle_frame() -> Local {
    Local::new(world().at(KETTLE), rot(0.0, 0.0, 14.0), 1.0)
}

fn mouse_frame() -> Local {
    Local::new(world().at(MOUSE), facing(v(0.72, -0.69, 0.0), UP), 1.0)
}

fn mouse_head() -> Local {
    let m = mouse_frame();
    Local::new(m.p(0.0, -0.8, 6.4), facing(m.dir(0.0, -1.0, 0.45), UP), 1.0)
}

fn ear_r(cfg: &Cfg) -> f64 {
    cfg.pick(0.36, 0.5)
}

/// Logs, tongues of flame up to the grate, and stones around them.
fn fire(o: &mut Vec<Op>, cfg: &Cfg) {
    let w = world();
    let mut g = Rng::new(SEED + 1);
    for (x, y, r) in [(-3.4, -1.0, 1.3), (4.6, -1.0, 1.25), (-4.4, 5.6, 1.5), (6.9, 7.4, 1.3), (-1.4, 9.6, 1.4), (8.2, 3.2, 1.2)] {
        o.push(add(boulder(w.p(x, y, 0.5), v(r, 0.9 * r, 0.8 * r), &mut g, 16), 0.1));
    }
    let logs = [([-3.6, 1.0, 1.1], [6.0, 4.8, 1.2]), ([-0.6, 8.0, 1.2], [2.6, -2.4, 1.6]), ([5.4, 0.2, 1.2], [-2.6, 6.4, 2.2])];
    for (i, (a, b)) in logs.into_iter().enumerate() {
        let (a, b) = (w.at(V3(a)), w.at(V3(b)));
        o.push(add(hide(Disc::new(a, b, 1.2, 1.05), 0.8, 0.14, SEED + 2 + i as u64), 0.1));
        let d = (b - a).unit();
        for (p, d) in [(a, -d), (b, d)] {
            o.push(sub(Ring(p + d * 0.05, d, 0.6, cfg.pick(0.13, 0.2)), 0.04)); // year ring
        }
    }
    // foot, lean, height, half width
    let tongues = [
        ([-0.6, 0.4], [-1.5, -1.2], 5.4, 1.0),
        ([1.6, -0.6], [0.8, -1.4], 4.6, 0.95),
        ([-2.2, 2.2], [-1.4, 0.2], 4.9, 0.9),
        ([3.6, 1.0], [0.9, -0.8], 5.0, 1.0),
        ([1.2, 3.2], [-0.4, -0.4], 5.2, 1.2),
        ([4.9, 4.2], [1.2, 0.3], 4.8, 0.9),
        ([0.6, 6.4], [-1.0, 0.7], 4.8, 1.0),
    ];
    for ([x, y], [dx, dy], h, wide) in tongues {
        let line = [w.p(x, y, 0.8), w.p(x + 0.5 * dx, y + 0.5 * dy, 0.4 * h), w.p(x + 0.4 * dx, y + 0.4 * dy, 0.72 * h), w.p(x + dx, y + dy, h)];
        o.push(add(Flame::new(cfg, &line, v(1.0, 0.25, 0.0), wide, 0.6 * wide), 0.12));
    }
}

/// Iron grate on four legs.
fn grate(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = Local::new(world().p(TRUNK[0], TRUNK[1], GRATE), facing(AHEAD, UP), 1.0);
    let r = cfg.pick(0.5, 0.62);
    let [x, y] = FRAME;
    let corners = [[-x, -y], [x, -y], [x, y], [-x, y]];
    for i in 0..4 {
        let ([ax, ay], [bx, by]) = (corners[i], corners[(i + 1) % 4]);
        o.push(add(l.cone([ax, ay, 0.0], [bx, by, 0.0], r, r), 0.05));
        o.push(add(l.cone([ax, ay, 0.0], [ax, ay, -GRATE - 0.3], 1.15 * r, 1.25 * r), 0.1));
        o.push(add(l.sphere([ax, ay, 0.15], 1.5 * r), 0.06)); // rivet
    }
    let n = cfg.choose(6, 5);
    for t in linspace(-y, y, n + 2).skip(1).take(n) {
        o.push(add(l.cone([-x, t, 0.0], [x, t, 0.0], 0.88 * r, 0.88 * r), 0.05));
    }
}

/// Trunk, stubby legs, curled tail, coat, and the cook's pot holder on its back.
fn body(o: &mut Vec<Op>, cfg: &Cfg) {
    let (b, h) = (dog(), head_frame());
    let trunk = vec![
        add(b.ell([0.0; 3], GIRTH.0), 0.5),
        add(b.ell([0.0, -3.2, 0.3], [3.0, 2.7, 3.2]), 0.8),
        add(Cone(b.p(0.0, -2.8, 1.4), h.p(0.0, 0.8, -0.8), 2.8, 2.3), 0.8),
    ];
    let holder = move |p: V3| {
        let q = b_local(p);
        q[2] > 0.6 && q[0].abs() < 3.4 && (q[1] - 0.9).abs() < 2.7
    };
    let low = move |p: V3| b_local(p)[2] < -2.6;
    let coat = fur(
        cfg,
        &trunk,
        &[(h.p(0.0, 0.9, -1.0), b.p(0.0, -2.6, 1.2)), (b.p(0.0, -4.2, 0.2), b.p(0.0, 4.8, 0.0))],
        1.3,
        (0.42, 1.8),
        SEED + 6,
        move |p| !holder(p) && !low(p),
    );
    o.extend(trunk);
    o.extend(coat);
    let paw = GRATE + 1.0 - TRUNK[2];
    for s in [-1.0, 1.0] {
        for y in [-3.1, 2.9] {
            o.push(add(b.cone([2.0 * s, y, -1.3], [2.2 * s, y, paw + 0.3], 1.75, 1.15), 0.4));
            o.push(add(b.ell([2.2 * s, y - 0.5, paw], [1.3, 1.6, 0.85]), 0.2));
            for x in [-0.8, 0.0, 0.8] {
                o.push(add(b.sphere([2.2 * s + x, y - 1.85 + 0.25 * f64::abs(x), paw - 0.05], cfg.pick(0.5, 0.58)), 0.06));
            }
        }
    }
    let tail = [[0.0, 4.4, 0.8], [0.1, 6.0, 2.2], [0.3, 6.2, 4.2], [0.9, 5.0, 5.3], [1.5, 3.9, 4.8]];
    o.push(add(b.vine(&tail, &[1.3, 1.35, 1.25, 1.0, 0.6]), 0.3));
    for (i, y) in [(1, 0.7), (2, 0.8), (3, 0.6)] {
        // locks on the outside of the tail
        let [a, c] = [tail[i], tail[i + 1]];
        for x in [-0.8, 0.0, 0.8] {
            let q = [a[0] + x, a[1] + y, a[2] + 0.25 * i as f64];
            let e = [c[0] + 1.3 * x, c[1] + 1.35 * y + 0.2, c[2] + 0.3 * i as f64];
            o.push(add(b.vine(&[q, [0.5 * (q[0] + e[0]), 0.5 * (q[1] + e[1]) + 0.15, 0.5 * (q[2] + e[2])], e], &[0.6, 0.5, cfg.pick(0.24, 0.45)]), 0.15));
        }
    }

    // quilted square that hangs over the back, with a hem and a loop
    let e = b.ell([0.0; 3], GIRTH.0);
    let half = cfg.pick(0.42, 0.52);
    let quilt = cfg.pick(0.16, 0.2);
    let f = move |p: V3| {
        let q = b_local(p);
        let (x, y) = (q[0], q[1] - 0.9);
        let edge = (x.abs() - 2.9).max(y.abs() - 2.3);
        let seam = |t: f64| (1.0 - (t - 1.5 * (t / 1.5).round()).abs() / 0.3).max(0.0);
        let relief = if edge > -0.5 { 0.12 } else { -quilt * seam(x + y).max(seam(x - y)) };
        0.8 * smax((e.at(p) - 0.45).abs() - half - relief, edge.max(0.2 - q[2]), 0.2)
    };
    o.push(add(Func(f, b.c - V3::splat(5.4), b.c + V3::splat(5.4)), 0.04));
    o.push(add(Ring(b.p(2.9, 3.4, 1.5), b.dir(1.0, 0.3, 0.6), 0.75, cfg.pick(0.32, 0.45)), 0.06));
}

/// Coordinates of a point in the frame of the trunk.
fn b_local(p: V3) -> V3 {
    dog().local(p)
}

/// Middle of an eyelid in the frame of the head, and its radius.
fn lid(s: f64) -> ([f64; 3], f64) {
    ([1.45 * s, -1.95, 1.0], 1.0)
}

/// The dog's head: puffed cheeks, pursed lips, eyes shut with pleasure, the ears of a cat.
fn head(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = head_frame();
    let line = cfg.pick(0.17, 0.25);
    o.push(add(l.ell([0.0; 3], [3.1, 3.0, 2.8]), 0.7));
    o.push(add(l.cone([0.0, -2.0, -0.7], [0.0, -4.3, -0.6], 1.75, 1.2), 0.5));
    o.push(add(l.ell([0.0, -5.25, 0.35], [0.8, 0.6, 0.55]), 0.08));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([1.7 * s, -2.0, -1.0], 1.45), 0.35));
        let (c, r) = lid(s);
        o.push(add(l.sphere(c, r), 0.1));
        let arc = [(-0.72, -0.3), (-0.4, 0.12), (0.0, 0.28), (0.4, 0.12), (0.72, -0.3)]
            .map(|(x, z): (f64, f64)| [c[0] + r * x, c[1] - r * (1.0 - x * x - z * z).sqrt(), c[2] + r * z]);
        o.push(sub(l.vine(&arc, &[line]), 0.03));
        let b = cfg.pick(0.32, 0.45);
        o.push(add(l.vine(&[[0.75 * s, -2.25, 2.0], [1.5 * s, -1.85, 2.45], [2.25 * s, -1.2, 2.05]], &[b, 1.2 * b, b]), 0.1));
        // ear
        let tip = [EAR[0] * s, EAR[1], EAR[2]];
        o.push(add(l.cone([1.75 * s, 0.4, 1.7], tip, 1.45, ear_r(cfg)), 0.2));
        o.push(sub(l.cone([1.85 * s, -0.95, 2.5], [2.6 * s, -0.2, 4.6], 0.75, 0.25), 0.1));
        // tuft of the cheek
        for (z, k) in [(-0.4, 1.0), (-1.3, 0.85)] {
            o.push(add(l.vine(&[[2.4 * s, -0.9, z], [3.2 * s, -0.2, z - 0.4], [(3.2 + 0.7 * k) * s, 0.5, z - 1.0]], &[0.7, 0.55, cfg.pick(0.25, 0.45)]), 0.15));
        }
        for k in 0..cfg.choose(2, 0) {
            // whisker pits
            o.push(sub(l.sphere([1.13 * s, -3.9 + 0.65 * f64::from(k), -0.35 - 0.3 * f64::from(k % 2)], 0.17), 0.03));
        }
    }
    for x in [-0.6, 0.0, 0.6] {
        o.push(add(l.vine(&[[0.6 * x, 0.2, 2.6], [x, -1.0, 3.05], [1.4 * x, -2.0, 2.65]], &[0.55, 0.45, cfg.pick(0.26, 0.45)]), 0.12));
    }
    o.push(add(Ring(l.p(0.0, -5.2, -0.85), l.dir(0.0, 1.0, 0.0), 0.72, cfg.pick(0.38, 0.45)), 0.1)); // lips
}

/// Line of the steam: out of the mouth, up on the right side of the dog.
fn steam_line() -> Vec<V3> {
    let (l, w) = (head_frame(), world());
    vec![l.p(0.0, -4.9, -0.85), l.p(0.0, -6.0, -0.75), w.p(-6.7, -6.3, 16.0), w.p(-7.9, -5.2, 17.6), w.p(-7.4, -3.8, 19.2)]
}

/// Steam: a stream that swells into round clouds.
fn steam(o: &mut Vec<Op>, cfg: &Cfg) {
    let p = steam_line();
    o.push(add(vine(&p, &[cfg.pick(0.55, 0.65), 0.65, 0.95, 1.2, 1.0]), 0.1));
    let puffs = [
        (2, v(-0.4, -0.5, 0.3), 1.05),
        (2, v(0.4, 0.3, 0.9), 0.85),
        (3, v(-0.9, -0.3, -0.1), 1.15),
        (3, v(0.5, -0.8, 0.4), 1.1),
        (3, v(0.4, 0.9, 0.2), 1.0),
        (4, v(-0.7, -0.4, -0.2), 1.1),
        (4, v(0.6, 0.1, 0.0), 1.05),
        (4, v(0.0, -0.4, 0.7), 0.95),
    ];
    for (i, d, r) in puffs {
        o.push(add(Sphere(p[i] + d, r), 0.12));
    }
}

/// The real kettle: collar with a name tag, leash to a stake, and a bone.
fn kettle(o: &mut Vec<Op>, cfg: &Cfg) {
    let (l, w) = (kettle_frame(), world());
    o.push(add(l.disc([0.0, 0.0, -0.2], [0.0, 0.0, 1.0], 2.5, 2.6, 0.2), 0.1));
    o.push(add(l.ell([0.0, 0.0, 2.7], [3.0, 3.0, 2.5]), 0.2));
    o.push(add(l.vine(&[[-2.2, 0.0, 2.2], [-3.7, 0.0, 2.9], [-4.1, 0.0, 4.2], [-4.8, 0.0, 5.2]], &[1.15, 0.9, 0.72, 0.75]), 0.25));
    o.push(sub(l.sphere([-5.15, 0.0, 5.75], cfg.pick(0.5, 0.55)), 0.05));
    o.push(add(l.disc([0.0, 0.0, 4.6], [0.0, 0.0, 5.15], 1.85, 1.75, 0.15), 0.06));
    o.push(add(l.ell([0.0, 0.0, 5.1], [1.6, 1.6, 0.6]), 0.08));
    o.push(add(l.sphere([0.0, 0.0, 5.95], cfg.pick(0.5, 0.58)), 0.1));
    let r = cfg.pick(0.44, 0.56);
    o.push(add(l.vine(&[[-2.0, 0.0, 4.2], [-2.5, 0.0, 6.2], [-1.5, 0.0, 8.0], [1.5, 0.0, 8.0], [2.5, 0.0, 6.2], [2.0, 0.0, 4.2]], &[r]), 0.1));
    o.push(add(l.cone([-1.2, 0.0, 8.15], [1.2, 0.0, 8.15], 1.5 * r, 1.5 * r), 0.06)); // wooden grip
    // collar
    let collar = |deg: f64, out: f64, z: f64| {
        let (s, c) = f64::to_radians(deg).sin_cos();
        [out * s, -out * c, z] // 0 in front, positive to the left
    };
    o.push(add(l.disc([0.0, 0.0, 3.1], [0.0, 0.0, 4.0], 3.25, 3.15, 0.12), 0.04));
    for deg in [-52.0, -26.0, 52.0, 78.0] {
        o.push(add(l.sphere(collar(deg, 3.2, 3.55), cfg.pick(0.3, 0.4)), 0.04));
    }
    let q = |a: [f64; 3]| l.p(a[0], a[1], a[2]);
    let front = l.dir(0.0, -1.0, 0.0);
    o.push(add(l.cuboid(collar(26.0, 3.25, 3.55), [0.62, 0.35, 0.62], 0.1), 0.04)); // buckle
    let tag = q(collar(0.0, 2.95, 2.1));
    o.push(add(Disc::new(tag, tag + front * 0.75, 1.05, 1.0), 0.05));
    o.push(add(Cone(tag + front * 0.35 + UP * 0.8, tag + front * 0.35 + UP * 1.5, 0.4, 0.4), 0.05));
    let line = cfg.pick(0.14, 0.2);
    for x in [-0.3, 0.3] {
        // a paw print would be too small: two strokes for a name
        let c = tag + front * 0.75 + l.dir(1.0, 0.0, 0.0) * x;
        o.push(sub(Cone(c - UP * 0.4, c + UP * 0.4, line, line), 0.02));
    }
    // leash and stake
    let (a, b) = (q(collar(105.0, 3.1, 3.5)), w.at(STAKE + UP * 3.3));
    let rope = cfg.pick(0.38, 0.52);
    o.push(add(vine(&[a, a.lerp(b, 0.3) + v(0.5, 0.0, -1.3), a.lerp(b, 0.7) + v(0.4, 0.0, -1.7), b], &[rope]), 0.08));
    o.push(add(w.disc([STAKE[0], STAKE[1], -0.3], [STAKE[0], STAKE[1], 4.9], 0.65, 0.85, 0.15), 0.1));
    for z in [2.9, 3.6] {
        o.push(add(Ring(w.at(STAKE + UP * z), UP, 0.85, rope), 0.05));
    }
    // bone
    let l = Local::new(w.p(0.0, -9.5, 0.85), rot(0.0, 0.0, 8.0), 1.0);
    o.push(add(l.cone([-1.7, 0.0, 0.0], [1.7, 0.0, 0.0], 0.62, 0.62), 0.1));
    for s in [-1.0, 1.0] {
        for y in [-0.55, 0.55] {
            o.push(add(l.sphere([2.0 * s, y, 0.0], 0.78), 0.12));
        }
    }
}

/// The mouse holds up a thimble and looks at the dog's mouth.
fn mouse(o: &mut Vec<Op>, cfg: &Cfg) {
    let (m, l) = (mouse_frame(), mouse_head());
    o.push(add(m.ell([0.0, 0.0, 2.9], [1.85, 1.75, 2.6]), 0.3));
    o.push(add(m.cone([0.0, -0.2, 4.4], [0.0, -0.7, 6.0], 1.3, 1.1), 0.4));
    o.push(add(m.vine(&[[0.0, 1.3, 1.1], [-0.6, 2.6, 0.9], [-2.0, 2.7, 0.9], [-3.0, 1.7, 0.9]], &[0.62, 0.55, 0.5, cfg.pick(0.35, 0.48)]), 0.12));
    o.push(add(l.ell([0.0; 3], [1.6, 1.7, 1.5]), 0.3));
    o.push(add(l.cone([0.0, -1.0, -0.2], [0.0, -2.6, -0.3], 1.0, 0.5), 0.3));
    o.push(add(l.sphere([0.0, -3.05, -0.2], 0.42), 0.05));
    let [y, low, high] = THIMBLE;
    for s in [-1.0, 1.0] {
        o.push(add(m.ell([1.05 * s, -1.2, 0.8], [0.7, 1.3, 0.55]), 0.12));
        o.push(add(m.sphere([1.2 * s, -0.2, 1.5], 1.2), 0.3));
        // round ears, hollow in front
        let c = [1.45 * s, 0.5, 1.45];
        o.push(add(l.ell_r(c, [1.35, 0.55, 1.35], rot(0.0, 0.0, 12.0 * s)), 0.1));
        o.push(sub(l.ell_r([c[0] + 0.05 * s, c[1] - 0.6, c[2] + 0.1], [0.85, 0.35, 0.85], rot(0.0, 0.0, 12.0 * s)), 0.06));
        o.push(add(l.sphere([0.88 * s, -1.25, 0.45], cfg.pick(0.42, 0.5)), 0.03));
        let hand = [1.35 * s, y + 0.2, low + 0.9];
        o.push(add(m.vine(&[[1.2 * s, -0.7, 4.3], [1.9 * s, -1.8, 3.7], hand], &[0.72, 0.58, 0.55]), 0.15));
        o.push(add(m.sphere(hand, 0.65), 0.06));
        o.push(add(m.cone(hand, [0.75 * s, y - 1.05, low + 0.9], 0.45, 0.42), 0.06));
    }
    // thimble, open at the top, with dimples and a rim
    o.push(add(m.disc([0.0, y, low], [0.0, y, high], 1.05, 1.4, 0.15), 0.05));
    o.push(add(Ring(m.p(0.0, y, high - 0.15), UP, 1.4, cfg.pick(0.25, 0.32)), 0.05));
    o.push(sub(m.disc([0.0, y, high - 1.1], [0.0, y, high + 1.0], 0.8, 0.95, 0.1), 0.04));
    for i in 0..cfg.choose(8, 0) {
        let (s, c) = (TAU * f64::from(i) / 8.0).sin_cos();
        o.push(sub(m.sphere([1.38 * s, y + 1.38 * c, high - 0.75], 0.17), 0.02));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    // what is cut out of the faces must not cut what comes near them later
    let mut o = vec![floor(DIAM, soil(cfg, SEED))];
    let w = world();
    for (i, (x, y, z)) in [(-8.8, 3.6, 3.4), (3.7, 9.0, 2.8), (-7.0, 7.4, 2.8)].into_iter().enumerate() {
        o.extend(blades(cfg, w.p(x, y, 0.2), z, 5, SEED + 10 + i as u64));
    }
    fire(&mut o, cfg);
    grate(&mut o, cfg);
    kettle(&mut o, cfg);
    mouse(&mut o, cfg);
    body(&mut o, cfg);
    head(&mut o, cfg);
    steam(&mut o, cfg);
    o
}

/// Top of the ears over the base top.
fn ear_top(cfg: &Cfg) -> f64 {
    let l = head_frame();
    [-1.0, 1.0].map(|s| l.p(EAR[0] * s, EAR[1], EAR[2])[2]).into_iter().fold(0.0, f64::max) + ear_r(cfg) - base_dims(DIAM).1
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.1, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", ear_top(cfg))])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Height in the Python file.
    const TOP: f64 = 21.9;

    fn both() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { fdm, ..Cfg::default() })
    }

    /// Distance to the nearest added part; what is cut out is not counted.
    fn near(o: &[Op], p: V3) -> f64 {
        o.iter().filter(|a| !a.cut).map(|a| a.prim.at(p)).fold(f64::INFINITY, f64::min)
    }

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    #[test]
    fn the_paws_stand_on_the_grate() {
        for cfg in both() {
            let mut o = Vec::new();
            grate(&mut o, &cfg);
            let b = dog();
            for s in [-1.0, 1.0] {
                for y in [-3.1, 2.9] {
                    let paw = b.ell([2.2 * s, y - 0.5, GRATE + 1.0 - TRUNK[2]], [1.3, 1.6, 0.85]);
                    let (lo, hi) = paw.bbox();
                    let mut deep: f64 = 0.0;
                    for x in linspace(lo[0], hi[0], 25) {
                        for y in linspace(lo[1], hi[1], 25) {
                            for z in linspace(lo[2], hi[2], 25) {
                                deep = deep.min(paw.at(v(x, y, z)).max(near(&o, v(x, y, z))));
                            }
                        }
                    }
                    assert!(deep < -0.12, "fdm {}: paw {s} {y}: {deep:.2}", cfg.fdm);
                }
            }
        }
    }

    #[test]
    fn what_tells_the_story_is_in_view() {
        // seen from the front and a little above
        let view = v(0.0, -0.94, 0.34).unit();
        let (h, k, m, n) = (head_frame(), kettle_frame(), mouse_frame(), mouse_head());
        let eye = |s: f64| {
            let (c, r) = lid(s);
            h.p(c[0], c[1] - r - 0.15, c[2])
        };
        let [y, _, high] = THIMBLE;
        let points = [
            ("right eye", eye(-1.0)),
            ("left eye", eye(1.0)),
            ("nose", h.p(0.3, -5.95, 0.5)),
            ("right ear", h.p(-2.3, -1.3, 3.6)),
            ("left ear", h.p(2.3, -1.3, 3.6)),
            ("name tag", k.p(0.0, -4.0, 2.1)),
            ("kettle's lid", k.p(0.0, -1.9, 5.5)),
            ("bone", world().p(0.0, -10.4, 1.1)),
            ("thimble", m.p(0.0, y, high + 0.3)),
            ("mouse's left eye", n.p(1.0, -1.85, 0.6)),
            ("flame", world().p(-0.6, -1.9, 3.4)),
            ("paw", dog().p(2.2, -5.7, GRATE + 1.0 - TRUNK[2])),
        ];
        let mut covered = Vec::new();
        for cfg in both() {
            let o = parts(&cfg);
            for (name, q) in &points {
                if let Some(t) = linspace(0.0, 24.0, 160).find(|t| near(&o, *q + view * *t) <= 0.0) {
                    covered.push(format!("fdm {}: {name}, {t:.1} mm before it", cfg.fdm));
                }
            }
        }
        assert!(covered.is_empty(), "{covered:#?}");
    }

    #[test]
    fn neighbors_are_apart() {
        for cfg in both() {
            let part = |f: fn(&mut Vec<Op>, &Cfg)| {
                let mut o = Vec::new();
                f(&mut o, &cfg);
                o
            };
            let (animal, face, cloud) = (part(body), part(head), part(steam));
            let (pot, guest, iron) = (part(kettle), part(mouse), part(grate));
            let pairs = [("kettle, grate", &pot, &iron), ("kettle, dog", &pot, &face), ("mouse, dog", &guest, &face), ("mouse, grate", &guest, &iron), ("mouse, kettle", &guest, &pot), ("mouse, steam", &guest, &cloud), ("steam, body", &cloud, &animal)];
            for (name, a, b) in pairs {
                let mut least = f64::INFINITY;
                for x in linspace(-11.0, 11.0, 45) {
                    for y in linspace(-11.0, 6.0, 35) {
                        for z in linspace(0.0, 22.0, 45) {
                            let p = world().p(x, y, z);
                            least = least.min(near(a, p).max(0.0) + near(b, p).max(0.0));
                        }
                    }
                }
                assert!(least > 0.5, "fdm {}: {name}: {least:.2} mm", cfg.fdm);
            }
        }
    }

    #[test]
    fn height_and_outline() {
        assert!((ear_top(&Cfg::default()) - TOP).abs() < 0.1, "the ears end at {:.2}", ear_top(&Cfg::default()));
        for cfg in both() {
            let (o, w) = (parts(&cfg), world());
            let z = ear_top(&cfg) + 0.05;
            for x in linspace(-12.0, 12.0, 49) {
                for y in linspace(-12.0, 12.0, 49) {
                    assert!(near(&o, w.p(x, y, z)) > 0.0, "fdm {}: higher than the ears at {x:.1}, {y:.1}", cfg.fdm);
                }
            }
            for a in linspace(0.0, TAU, 180) {
                for z in linspace(1.0, 22.0, 64) {
                    assert!(near(&o, w.p(12.1 * a.cos(), 12.1 * a.sin(), z)) > 0.0, "fdm {}: over the rim at {:.0} degrees, {z:.1}", cfg.fdm, a.to_degrees());
                }
            }
        }
    }
}
