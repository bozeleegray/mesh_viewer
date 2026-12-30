//! Yale (#2666), Large, 50 mm base: the eale of Pliny and the medieval bestiaries, an antelope with a boar's tusks and long
//! horns that it can swivel one by one. A halfling has asked it the way, because the signpost is broken. One horn points
//! forward and one back, each eye looks along its own horn, and the bird on the front horn points somewhere else.
//! The beast stands along x with its head at -x, turned toward -y; the halfling stands before its flank.
use crate::bases::base_dims;
use crate::geom::{basis, rot, tangents, v, M3, UP, V3};
use crate::kits::common::mushroom;
use crate::kits::legends::blades;
use crate::kits::sculpt::{boulder, bump, finish, ground, ramp, spline, step, vine, Union};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Local, Op, Prim, Ring, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 50.0;
const SEED: u64 = 2666;
/// Middle of the skull over the base top, and where the muzzle points.
const SKULL: V3 = v(-9.0, -1.5, 20.6);
const FORWARD: V3 = v(-0.72, -0.69, -0.1);
/// The neck, from the shoulders into the back of the skull.
const NECK: [V3; 4] = [v(-5.6, 3.0, 14.6), v(-7.8, 2.4, 17.6), v(-8.7, 0.9, 19.8), v(-8.9, -0.6, 20.4)];
const NECK_R: [f64; 4] = [4.0, 2.9, 2.4, 2.3];
/// Where the bird sits on the front horn, in the frame of the head.
const PERCH: V3 = v(2.05, 6.05, 8.2);
/// Where the halfling stands.
const STAND: V3 = v(8.0, -10.5, 0.0);
/// Top of the bird's head over the base top.
const TOP: f64 = 30.7;
/// Round spots of the coat on both flanks: x, z, radius.
const SPOTS: [[f64; 3]; 9] = [
    [-6.0, 15.2, 1.1],
    [-4.2, 11.6, 1.2],
    [-2.0, 15.0, 1.3],
    [0.4, 11.4, 1.0],
    [1.8, 14.6, 1.1],
    [4.4, 12.2, 1.2],
    [5.8, 15.6, 1.2],
    [8.2, 12.8, 1.3],
    [10.0, 15.4, 0.9],
];

fn skull(at: V3) -> Local {
    Local { c: at + SKULL, r: basis(FORWARD, UP), s: 1.0 }
}

/// An antelope's trunk, neck and legs, with the thin tufted tail of an elephant.
fn body(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let ell = |c: V3, r: V3| Box::new(Ellipsoid(at + c, r, M3::ID)) as Box<dyn Prim>;
    let neck = spline(&NECK.map(|q| at + q), 6);
    let mut parts = vec![
        ell(v(-4.5, 3.0, 13.4), v(5.0, 4.6, 5.4)),
        ell(v(1.5, 3.0, 13.0), v(6.6, 4.2, 4.5)),
        ell(v(7.5, 3.0, 13.4), v(5.0, 4.5, 5.0)),
        Box::new(Tube::new(&neck, &ramp(&NECK_R, neck.len()), true)),
    ];
    let thin = cfg.r_feature(1.15);
    let mut feet = Vec::new();
    for s in [-1.0, 1.0] {
        let y = |out: f64| 3.0 + out * s;
        let fore = [v(-5.5, y(2.3), 11.4), v(-6.0, y(2.7), 6.2), v(-5.9, y(2.7), 1.9)];
        let hind = [v(8.0, y(2.5), 12.0), v(6.4, y(2.8), 8.4), v(10.8, y(2.9), 5.6), v(9.6, y(2.9), 1.9)];
        parts.push(Box::new(Tube::new(&fore.map(|q| at + q), &[2.5, 1.35, thin], true)));
        parts.push(Box::new(Tube::new(&hind.map(|q| at + q), &[2.8, 1.8, 1.25, thin], true)));
        feet.extend([at + fore[2], at + hind[3]]);
    }
    let hair = Noise3::new(1.1, SEED);
    let deep = cfg.pick(0.12, 0.07);
    let high = cfg.pick(0.28, 0.34);
    let coat = move |p: V3| {
        let q = p - at;
        let spot = SPOTS.iter().map(|[x, z, r]| 1.0 - step(r - 0.15, r + 0.15, (q[0] - x).hypot(q[2] - z))).fold(0.0, f64::max);
        deep * hair.at(v(0.4 * p[0], p[1], p[2])) * (1.0 - spot) - high * spot
    };
    o.push(add(Displace(Union(parts, 1.5), coat, deep + high), 0.3));
    for f in feet {
        // cloven hoof, toward the head
        for y in [-0.6, 0.6] {
            o.push(add(Cone(f + v(0.0, 0.45 * y, -0.3), f + v(-1.1, y, -1.6), 1.1, 0.95), 0.1));
        }
    }
    let tail = [v(11.6, 3.0, 15.4), v(14.4, 3.0, 15.0), v(16.0, 3.4, 11.8), v(15.2, 3.8, 8.6)].map(|q| at + q);
    o.push(add(vine(&tail, &[1.3, 0.95, 0.8, 0.8]), 0.4));
    let tip = cfg.pick(0.35, 0.5);
    for q in [v(-0.8, -0.5, -2.6), v(0.2, 0.7, -2.9), v(0.7, -0.4, -2.2)] {
        o.push(add(Cone(tail[3], tail[3] + q, 0.95, tip), 0.2));
    }
}

/// Short stiff mane down the back of the neck.
fn mane(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 1);
    let line = spline(&NECK.map(|q| at + q), 6);
    let (dirs, radii) = (tangents(&line), ramp(&NECK_R, line.len()));
    for i in (4..line.len() - 1).step_by(cfg.choose(1, 2)) {
        let (c, d, r) = (line[i], dirs[i], radii[i]);
        let top = UP.perp(d);
        let end = c + top * (r + g.uniform(1.0, 1.6)) - d * g.uniform(0.3, 0.9);
        o.push(add(Cone(c + top * (0.75 * r), end, 0.85, cfg.pick(0.35, 0.5)), 0.2));
    }
}

/// The head with its tusks, beard and swiveling horns. x to its left, y up, z forward.
fn head(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let l = skull(at);
    let line = |q: &[V3], r: &[f64]| vine(&q.iter().map(|q| l.p(*q)).collect::<Vec<_>>(), r);
    let tip = cfg.pick(0.35, 0.5);
    o.push(add(l.ball(V3::default(), v(2.5, 2.5, 2.7)), 0.5));
    o.push(add(l.cone(v(0.0, -0.2, 1.2), v(0.0, -1.1, 5.6), 2.1, 1.35), 0.6));
    o.push(add(l.ball(v(0.0, -1.0, 5.9), v(1.5, 1.25, 1.1)), 0.3));
    let w = cfg.pick(0.2, 0.28);
    // a very sure smile, higher on the side of the halfling
    let mouth = [v(-1.4, -1.6, 4.2), v(-0.9, -1.75, 6.4), v(0.3, -1.8, 6.65), v(1.3, -1.6, 5.8), v(1.6, -1.0, 4.4)];
    o.push(sub(line(&mouth, &[w]), 0.04));
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere(v(0.65 * s, -0.5, 6.85), cfg.pick(0.32, 0.4)), 0.05));
        // boar's tusks out of the lower jaw
        let tusk = [v(1.0 * s, -1.7, 4.7), v(1.9 * s, -1.7, 5.2), v(2.35 * s, -0.6, 5.5), v(2.1 * s, 0.7, 5.3)];
        o.push(add(line(&tusk, &[0.65, 0.6, 0.52, cfg.pick(0.32, 0.5)]), 0.08));
        // each eye looks along the horn of its own side, under a heavy lid
        let eye = v(1.6 * s, 0.55, 2.3);
        let look = if s > 0.0 { v(0.62, 0.0, 0.78) } else { v(-0.96, 0.1, -0.25) };
        o.push(add(l.sphere(eye, 0.9), 0.08));
        o.push(sub(l.sphere(eye + look * 0.9, cfg.pick(0.32, 0.4)), 0.03));
        o.push(add(line(&[eye + v(-0.5 * s, 0.6, 0.65), eye + v(0.35 * s, 0.85, 0.3), eye + v(0.6 * s, 0.6, -0.6)], &[0.38, 0.48, 0.38]), 0.08));
        // ears
        o.push(add(line(&[v(2.0 * s, 0.9, -1.0), v(3.7 * s, 1.0, -1.5), v(5.1 * s, 0.4, -1.8)], &[0.8, 1.0, tip]), 0.2));
        // horns: the left one swung forward, the right one back
        let horn = if s > 0.0 {
            [v(1.3, 1.9, 0.0), v(1.6, 4.4, 1.5), v(1.9, 5.6, 5.0), v(2.1, 6.2, 9.0), v(2.1, 7.6, 12.2)]
        } else {
            [v(-1.3, 1.9, -0.6), v(-1.6, 4.2, -2.4), v(-1.9, 5.2, -6.0), v(-2.1, 5.6, -10.0), v(-2.1, 6.8, -13.0)]
        };
        let pts = spline(&horn.map(|q| l.p(q)), 6);
        let radii = ramp(&[1.25, 1.1, 0.95, 0.8, cfg.pick(0.45, 0.55)], pts.len());
        o.push(add(Tube::new(&pts, &radii, true), 0.15));
        // rings on the lower half, and the socket in which the horn turns
        let dirs = tangents(&pts);
        for i in (4..15).step_by(cfg.choose(1, 2)) {
            o.push(add(Ring(pts[i], dirs[i], radii[i] - 0.05, cfg.pick(0.25, 0.34)), 0.05));
        }
        o.push(add(Ring(l.p(v(1.4 * s, 2.45, if s > 0.0 { 0.3 } else { -0.9 })), l.r * v(0.0, 1.0, 0.0), 1.25, 0.45), 0.1));
    }
    // goatee
    for (x, y, z) in [(-0.7, -4.6, 3.4), (0.0, -5.4, 3.0), (0.7, -4.5, 3.8)] {
        o.push(add(l.cone(v(0.5 * x, -1.7, 4.0), v(x, y, z), 0.85, tip), 0.2));
    }
}

/// A small bird on the front horn that points a third way with its wing. b: under its feet, facing -y.
fn bird(o: &mut Vec<Op>, b: &Local, cfg: &Cfg) {
    let tip = cfg.pick(0.35, 0.5);
    o.push(add(b.ball(v(0.0, 0.1, 1.9), v(1.4, 1.8, 1.5)), 0.1));
    o.push(add(b.sphere(v(0.0, -1.0, 3.7), 1.15), 0.2));
    o.push(add(b.cone(v(0.0, -1.8, 3.6), v(0.0, -3.0, 3.4), 0.55, tip), 0.08));
    o.push(add(b.cone(v(0.0, 1.2, 1.9), v(0.0, 3.9, 1.5), 0.85, 0.5), 0.2));
    for s in [-1.0, 1.0] {
        o.push(sub(b.sphere(v(0.62 * s, -1.95, 4.0), cfg.pick(0.24, 0.32)), 0.03));
    }
    // one wing folded, the other stretched out, its longest feather for a finger
    o.push(add(b.ell(v(-1.25, 0.5, 2.0), v(0.5, 1.7, 1.0), rot(-12.0, 0.0, 0.0)), 0.08));
    o.push(add(b.cone(v(0.8, 0.0, 2.4), v(2.6, -0.2, 2.8), 0.8, 0.7), 0.2));
    for (x, y, z) in [(5.0, -0.5, 3.1), (3.6, -0.1, 1.7), (2.6, 0.1, 1.2)] {
        o.push(add(b.cone(v(0.45 * x, 0.4 * y, 2.6), v(x, y, z), 0.6, tip), 0.12));
    }
}

/// The halfling who asked. b: under the feet, facing -y.
fn halfling(o: &mut Vec<Op>, b: &Local, cfg: &Cfg) {
    let tube = |q: [V3; 3], r: [f64; 3]| Tube::new(&q.map(|q| b.p(q)), &r, true);
    for s in [-1.0, 1.0] {
        o.push(add(b.cone(v(1.0 * s, 0.2, 5.2), v(1.4 * s, 0.1, 1.0), 1.35, 0.95), 0.3));
        // bare feet with a tuft of hair
        o.push(add(b.ball(v(1.5 * s, -0.8, 0.8), v(1.0, 1.9, 0.8)), 0.2));
        o.push(add(b.sphere(v(1.5 * s, -0.9, 1.55), 0.5), 0.1));
    }
    o.push(add(b.cone(v(0.0, 0.1, 5.2), v(0.0, 0.0, 8.8), 2.2, 1.8), 0.4));
    o.push(add(Ring(b.p(v(0.0, 0.1, 5.6)), UP, 2.15, 0.36), 0.08));
    o.push(add(b.cuboid(v(0.0, -2.2, 5.6), v(0.6, 0.35, 0.55), 0.15, M3::ID), 0.05));
    o.push(add(b.cone(v(0.0, 0.0, 8.8), v(0.0, -0.3, 10.6), 1.2, 1.1), 0.3));
    // knapsack and bedroll
    o.push(add(b.cuboid(v(0.0, 2.7, 7.0), v(1.9, 1.2, 2.1), 0.5, M3::ID), 0.15));
    o.push(add(b.cuboid(v(0.0, 3.2, 7.9), v(1.6, 1.0, 0.9), 0.3, M3::ID), 0.05));
    o.push(add(b.cone(v(-2.5, 2.7, 9.6), v(2.5, 2.7, 9.6), 0.95, 0.95), 0.08));
    for x in [-1.3, 1.3] {
        o.push(add(Ring(b.p(v(x, 2.7, 9.6)), b.r * v(1.0, 0.0, 0.0), 0.9, 0.3), 0.05));
    }
    // the head turned up toward the horns, one brow raised
    let f = Local { c: b.p(v(0.0, -0.3, 11.6)), r: b.r * rot(-15.0, 0.0, -42.0), s: 1.0 };
    o.push(add(f.sphere(V3::default(), 2.3), 0.2));
    o.push(add(f.sphere(v(0.0, -2.35, -0.2), 0.6), 0.12));
    for s in [-1.0, 1.0] {
        let eye = v(0.85 * s, -1.85, 0.5);
        o.push(add(f.sphere(eye, 0.62), 0.05));
        o.push(sub(f.sphere(eye + v(-0.12, -0.5, 0.25), cfg.pick(0.26, 0.33)), 0.03));
        // the raised brow lies further back, where the forehead curves away
        let (lift, back) = if s > 0.0 { (0.35, 0.35) } else { (0.0, 0.05) };
        o.push(add(f.cone(v(0.4 * s, back - 2.0, 1.2 + lift), v(1.35 * s, back - 1.6, 1.25 + lift), 0.3, 0.3), 0.06));
        o.push(add(f.ball(v(2.3 * s, 0.0, 0.0), v(0.55, 0.7, 0.85)), 0.1));
    }
    let w = cfg.pick(0.2, 0.28);
    o.push(sub(f.cone(v(-0.65, -2.05, -1.05), v(0.6, -1.85, -1.3), w, w), 0.04));
    // curls
    for i in 0..13 {
        let z = 0.95 - 0.09 * f64::from(i);
        let a = 2.4 * f64::from(i);
        let d = v((1.0 - z * z).sqrt() * a.cos(), (1.0 - z * z).sqrt() * a.sin(), z);
        // none over the face
        if d[1] > -0.45 {
            o.push(add(f.sphere(d * 2.1, 0.85), 0.1));
        }
    }
    // one hand scratches the head, the other holds the map
    let scratch = v(-2.1, -0.2, 13.1);
    o.push(add(tube([v(-1.5, 0.0, 8.4), v(-4.1, -0.4, 9.6), scratch], [1.1, 0.95, 0.75]), 0.2));
    o.push(add(b.sphere(scratch, 0.9), 0.1));
    let hand = v(3.0, -1.5, 8.2);
    o.push(add(tube([v(1.5, 0.0, 8.4), v(3.3, 0.7, 6.7), hand], [1.1, 0.95, 0.8]), 0.2));
    o.push(add(b.sphere(hand, 0.95), 0.1));
    map(o, b, cfg);
}

/// The map: it hangs from the halfling's hand to the ground and runs on over the grass.
fn map(o: &mut Vec<Op>, b: &Local, cfg: &Cfg) {
    const X: f64 = 4.6;
    let t = cfg.pick(0.45, 0.55);
    let run = [v(X, -1.6, 8.7), v(X, -1.6, 3.2), v(X, -2.0, 1.7), v(X, -3.0, 1.0), v(X, -5.0, 0.95), v(X, -7.0, 1.0)];
    for q in run.windows(2) {
        let d = q[1] - q[0];
        o.push(add(b.cuboid(q[0].lerp(q[1], 0.5), v(t, 2.1, 0.5 * d.len() + 0.5 * t), 0.15, basis(d, v(1.0, 0.0, 0.0))), 0.1));
    }
    // the part not yet unrolled
    o.push(add(b.cone(v(X - 1.9, -7.4, 1.3), v(X + 1.9, -7.4, 1.3), 0.95, 0.95), 0.08));
    // the route: dots that wander, cross themselves and end at a cross
    let front = -1.6 - t;
    let route = [(-1.4, 3.4), (-0.6, 4.0), (0.4, 4.0), (1.2, 4.6), (0.8, 5.5), (-0.2, 5.4), (-0.9, 4.8), (-1.4, 5.7)];
    for (x, z) in route {
        o.push(sub(b.sphere(v(X + x, front - 0.05, z), cfg.pick(0.26, 0.34)), 0.03));
    }
    let w = cfg.pick(0.18, 0.26);
    for s in [-1.0, 1.0] {
        o.push(sub(b.cone(v(X + 0.7 - 0.6 * s, front, 6.7), v(X + 0.7 + 0.6 * s, front, 7.9), w, w), 0.03));
    }
}

/// Arrow-shaped board with writing on its upper side: it points along x, z is its face. half: half its length without the point.
fn board(o: &mut Vec<Op>, l: &Local, half: f64, cfg: &Cfg) {
    let t = cfg.pick(0.45, 0.55);
    o.push(add(l.cuboid(V3::default(), v(half, 1.3, t), 0.1, M3::ID), 0.05));
    o.push(add(l.cuboid(v(half, 0.0, 0.0), v(0.92, 0.92, t), 0.1, rot(0.0, 0.0, 45.0)), 0.05));
    let w = cfg.pick(0.18, 0.26);
    let n = (2.0 * half / 0.9) as usize;
    let scrawl: Vec<V3> = (0..n).map(|i| l.p(v(0.9 * i as f64 - half + 0.6, if i % 2 == 0 { 0.5 } else { -0.5 }, t))).collect();
    o.push(sub(Tube::new(&scrawl, &vec![w; n], false), 0.03));
}

/// The broken signpost: one board hangs by a nail and points at the ground, one lies in the grass.
fn signpost(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let foot = at + v(-17.0, -9.0, 0.0);
    o.push(add(Cone(foot - UP * 0.4, foot + v(-0.3, 0.2, 7.0), 1.15, 1.05), 0.2));
    for (x, y, z) in [(-0.7, 0.3, 8.9), (0.2, 0.7, 8.2), (0.1, -0.3, 7.9)] {
        // splinters
        o.push(add(Cone(foot + v(0.6 * x - 0.2, 0.6 * y, 6.6), foot + v(x, y, z), 0.6, cfg.pick(0.32, 0.5)), 0.08));
    }
    let hung = Local { c: foot + v(0.1, -1.3, 4.0), r: basis(v(0.0, -1.0, 0.0), v(1.0, 0.0, 0.22)), s: 1.0 };
    board(o, &hung, 2.2, cfg);
    o.push(add(hung.sphere(v(-1.7, 0.0, 0.45), cfg.pick(0.4, 0.55)), 0.03));
    let fallen = Local { c: at + v(-8.0, -15.5, 0.85), r: rot(0.0, 3.0, 14.0), s: 1.0 };
    board(o, &fallen, 3.4, cfg);
}

/// A snail that knows the way and has set off. b: under it, it creeps toward -y.
fn snail(o: &mut Vec<Op>, b: &Local, cfg: &Cfg) {
    let line = |q: &[V3], r: &[f64]| vine(&q.iter().map(|q| b.p(*q)).collect::<Vec<_>>(), r);
    o.push(add(line(&[v(0.0, 2.6, 0.5), v(0.0, 0.0, 0.8), v(0.0, -2.0, 0.9), v(0.0, -2.8, 1.9)], &[0.5, 0.95, 0.85, 0.8]), 0.1));
    o.push(add(b.ball(v(0.0, 0.5, 2.3), v(1.05, 1.6, 1.6)), 0.1));
    for s in [-1.0, 1.0] {
        o.push(sub(Ring(b.p(v(1.0 * s, 0.5, 2.3)), b.r * v(1.0, 0.0, 0.0), 0.75, cfg.pick(0.2, 0.26)), 0.04));
        let stalk = cfg.r_feature(0.32);
        o.push(add(b.cone(v(0.35 * s, -2.9, 2.2), v(0.75 * s, -3.2, 3.5), stalk, stalk), 0.05));
        o.push(add(b.sphere(v(0.75 * s, -3.2, 3.6), cfg.pick(0.45, 0.58)), 0.03));
    }
}

/// Grass, stones and toadstools beside the road.
fn meadow(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 5);
    let tufts = [(-19.0, 5.6, 3.4, 7), (-12.0, 14.0, 4.0, 8), (0.0, 15.6, 4.2, 8), (13.0, 12.6, 3.6, 8), (19.6, -3.0, 3.0, 7), (-14.4, -8.4, 2.6, 6)];
    for (i, (x, y, z, n)) in tufts.into_iter().enumerate() {
        o.extend(blades(cfg, at + v(x, y, 0.2), z, n, SEED + 10 + i as u64));
    }
    for (x, y, s) in [(-15.6, 10.6, 1.9), (7.0, 15.8, 1.7), (9.4, 17.4, 1.1), (18.0, -9.4, 1.4), (-20.6, -3.2, 1.2)] {
        o.push(add(boulder(at + v(x, y, 0.3), v(s, 0.85 * s, 0.75 * s), &mut g, 18), 0.1));
    }
    for (x, y, s) in [(-5.6, 16.6, 2.0), (-7.4, 17.8, 1.4), (18.6, 6.4, 1.8)] {
        o.extend(mushroom(cfg, at + v(x, y, 0.0), v(0.1, -0.1, 1.0), s));
    }
}

/// Grass with a trodden road that comes from -x and forks.
fn turf(x: f64, y: f64) -> f64 {
    let past = (x + 9.0).max(0.0);
    let road = bump(y + 12.5 - 0.45 * past, 3.4).max(bump(y + 12.5 + 0.3 * past, 3.4));
    let grass = 0.55 + 0.14 * (0.6 * x + 0.8 * (0.45 * y).sin()).sin() + 0.1 * (0.7 * y - 0.35 * x).sin();
    grass * (1.0 - 0.6 * road)
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let (_, h, r_top) = base_dims(DIAM);
    let at = UP * h;
    let mut o = vec![ground(h, r_top, 1.2, turf)];
    body(&mut o, at, cfg);
    mane(&mut o, at, cfg);
    head(&mut o, at, cfg);
    bird(&mut o, &Local { c: skull(at).p(PERCH), r: rot(0.0, 0.0, 15.0), s: 1.0 }, cfg);
    halfling(&mut o, &Local { c: at + STAND, r: rot(0.0, 0.0, -30.0), s: 1.0 }, cfg);
    signpost(&mut o, at, cfg);
    snail(&mut o, &Local { c: at + v(-1.0, -19.6, 0.2), r: rot(0.0, 0.0, 75.0), s: 1.0 }, cfg);
    meadow(&mut o, at, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.14, cfg.pick(0.04, 0.09), &parts(cfg))?, &[("top", TOP)])
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(super::DIAM, super::parts);
    }
}
