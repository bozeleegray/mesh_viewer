//! Kallikantzaros (#2730), Medium, 25 mm base: the Christmas goblin of Greek folklore. All year these goblins saw at the World Tree
//! that carries the earth; for the twelve days of Christmas they leave it to play pranks, and the tree heals. A colander on the
//! doorstep stops them: they have to count its holes, and cannot say "three", a holy number.
//! This one sits on a log with the colander on its lap, one claw on a hole. Two fingers of the other hand are up and the third will
//! not follow. Behind it the saw rusts in the tree, a shoot has grown round the blade, and up on the earth a cousin is stuck head
//! first in a chimney.
//! The goblin sits on the right half of the scene (x < 0), the tree stands behind it on the left.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::legends::{eye, floor, fur, hide, soil, trunk};
use crate::kits::place::{facing, two_bone, Local};
use crate::kits::prims::{Inter, Plane};
use crate::kits::satyr::hoof_ops;
use crate::kits::sculpt::{finish, hull};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Func, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SEED: u64 = 2730;
const LOG: V3 = v(-3.6, -2.4, 0.0);
const PELVIS: V3 = v(-3.6, -2.6, 5.6);
const CHEST: V3 = v(-3.6, -2.5, 9.6);
const HEAD: V3 = v(-3.7, -4.8, 14.0);
const FORWARD: V3 = v(0.2, -0.95, -0.2);
/// The colander, upside down on the lap: middle of its rim, the way its bottom points, radius and depth.
const RIM: V3 = v(-3.6, -6.5, 6.9);
const RIM_UP: V3 = v(0.0, -0.3, 0.954);
const BOWL: [f64; 2] = [2.9, 2.6];
/// Where the claw touches the colander, in its frame.
const TOUCH: V3 = v(-1.5, 0.15, 2.22);
/// Middle of the right and the left hand, and the length of upper arm and forearm.
const HANDS: [V3; 2] = [v(-6.9, -6.3, 10.6), v(1.5, -6.1, 12.4)];
const ARM: [f64; 2] = [3.7, 3.5];
/// The World Tree's foot, and the height of the saw's blade in it.
const TREE: V3 = v(4.6, 5.0, 0.0);
const CUT: f64 = 8.9;
/// Middle of the turf on the small earth.
const EARTH: V3 = v(3.6, 4.2, 22.0);
/// Sole of the higher hoof in the chimney, the top of the figure.
const HOOF: V3 = v(3.5, 4.0, 31.4);
const TOP: f64 = 32.0;

fn shoulder(s: f64) -> V3 {
    CHEST + v(2.1 * s, -0.2, 1.1)
}

fn colander_frame(at: &Local) -> Local {
    Local::new(at.at(RIM), basis(RIM_UP, v(0.0, 1.0, 0.0)), 1.0)
}

/// Trunk, arms and legs, which the fur covers, and the lines along which it grows.
fn body(at: &Local, cfg: &Cfg) -> (Vec<Op>, Vec<(V3, V3)>) {
    let mut o = vec![
        add(at.ell(PELVIS.0, [2.5, 2.1, 1.9]), 0.4),
        add(at.ell([PELVIS[0], PELVIS[1] - 0.6, 7.2], [2.4, 2.1, 2.0]), 0.8), // paunch
        add(at.ell(CHEST.0, [2.6, 1.9, 2.2]), 0.8),
        add(at.cone([-3.6, -2.7, 10.8], [-3.7, -4.3, 13.0], 1.6, 1.4), 0.6),
    ];
    let mut lines = vec![(at.at(PELVIS - UP), at.at(CHEST + UP * 1.6))];
    for (s, hand) in [(-1.0, HANDS[0]), (1.0, HANDS[1])] {
        let (a, w) = (at.at(shoulder(s)), at.at(hand));
        let (e, w) = two_bone(a, w, ARM[0], ARM[1], v(0.8 * s, 0.35, -0.8));
        o.push(add(Cone(a, e, 1.2, 0.95), 0.5));
        o.push(add(Cone(e, w, 0.95, 0.68), 0.3));
        lines.extend([(a, e), (e, w)]);

        let (hip, knee) = (at.p(-3.6 + 1.4 * s, -2.8, 5.5), at.p(-3.6 + 2.8 * s, -6.7, 5.6));
        let (hock, pastern) = (at.p(-3.6 + 2.5 * s, -5.8, 2.6), at.p(-3.6 + 2.7 * s, -6.9, 1.7));
        o.push(add(Cone(hip, knee, 1.7, 1.25), 0.6));
        o.push(add(Cone(knee, hock, 1.2, 0.85), 0.4));
        o.push(add(Cone(hock, pastern, 0.85, 0.72), 0.3));
        lines.extend([(hip, knee), (knee, hock)]);
        let (hoof, cleft) = hoof_ops(cfg, pastern, at.p(-3.6 + 2.8 * s, -7.3, 0.35), v(0.2 * s, -1.0, 0.0));
        o.extend(hoof);
        o.push(cleft);
    }
    (o, lines)
}

/// The tail, which lies round the log and ends in a tuft.
fn tail(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let line = [[-3.8, -1.0, 5.2], [-4.6, 0.8, 4.2], [-6.6, 1.2, 2.0], [-8.4, -0.2, 0.9], [-9.4, -2.6, 0.9], [-9.0, -4.4, 1.3]];
    o.push(add(at.vine(&line, &[0.95, 0.7, 0.6, 0.55, 0.52, 0.5]), 0.3));
    let r = cfg.pick(0.42, 0.55);
    for (x, y, z) in [(-9.3, -6.4, 2.3), (-8.4, -6.0, 2.7), (-8.9, -6.6, 1.3), (-9.9, -5.6, 1.7)] {
        o.push(add(at.vine(&[[-9.05, -4.0, 1.2], [0.5 * (x - 9.0), -5.2, 0.5 * z + 0.8], [x, y, z]], &[0.6, 1.4 * r, r]), 0.12));
    }
}

/// Face, donkey's ears and tangled hair. It squints at its own third finger.
fn head(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    // x to its left, -y forward
    let l = Local::new(at.at(HEAD), facing(FORWARD, UP), 1.0);
    o.push(add(l.ell([0.0, 0.2, 0.4], [2.5, 2.4, 2.3]), 0.6));
    o.push(add(l.ell([0.0, -1.9, -0.9], [1.6, 1.3, 1.1]), 0.5));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([1.45 * s, -1.6, -0.35], [0.75, 0.7, 0.6]), 0.3));
        o.extend(eye(cfg, &l, [0.98 * s, -1.85, 0.8], 0.78, [0.68, -0.72, 0.12], [0.3, 0.36]));
    }
    // one brow up, one down
    let b = cfg.pick(0.42, 0.5);
    o.push(add(l.vine(&[[-0.25, -2.55, 1.2], [-1.0, -2.45, 1.55], [-1.95, -1.75, 1.45]], &[b, 1.25 * b, b]), 0.12));
    o.push(add(l.vine(&[[0.3, -2.45, 1.65], [1.1, -2.1, 2.3], [2.0, -1.5, 1.9]], &[b, 1.25 * b, b]), 0.12));
    // a long nose that hangs over the mouth
    o.push(add(l.vine(&[[0.0, -2.1, 0.7], [0.0, -3.2, 0.35], [0.05, -3.95, -0.45]], &[0.5, 0.62, 0.72]), 0.2));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([0.5 * s, -3.45, -0.45], 0.42), 0.12));
    }
    // mouth, two tusks from below, and the tongue out at the corner as with anyone who counts
    let mouth = [[-1.35, -2.45, -0.85], [-0.6, -2.98, -1.3], [0.4, -3.05, -1.3], [1.35, -2.45, -1.15]];
    o.push(sub(l.vine(&mouth, &[cfg.pick(0.22, 0.3)]), 0.05));
    let tip = cfg.pick(0.18, 0.42);
    o.push(add(l.cone([-1.0, -2.55, -1.45], [-1.15, -3.1, -0.3], cfg.pick(0.38, 0.5), tip), 0.05));
    o.push(add(l.cone([0.35, -2.85, -1.5], [0.4, -3.3, -0.75], cfg.pick(0.32, 0.46), tip), 0.05));
    let t = cfg.pick(0.44, 0.55);
    o.push(add(l.vine(&[[0.95, -2.3, -1.2], [1.35, -3.2, -1.5], [1.5, -3.4, -2.5]], &[t, 1.15 * t, t]), 0.08));

    // the right ear has given up, the left one stands
    let ears = [[[-2.0, 0.3, 1.2], [-3.6, 0.3, 2.3], [-4.7, 0.0, 1.5], [-4.9, -0.4, 0.0]], [[1.7, 0.4, 1.7], [2.4, 0.6, 3.2], [2.7, 0.7, 4.6], [2.6, 0.5, 5.9]]];
    for q in ears {
        o.push(add(l.vine(&q, &[0.7, 1.05, 1.0, cfg.pick(0.35, 0.5)]), 0.25));
        let inner = q.map(|[x, y, z]| [x, y - 0.95, z]);
        o.push(sub(l.vine(&inner[..3], &[0.2, 0.5, 0.35]), 0.1));
    }
    // hair to the back and sides, a fringe over the brow
    let mut g = Rng::new(SEED + 1);
    let end = cfg.pick(0.24, 0.45);
    for row in 0..3 {
        let n = cfg.choose(9, 6);
        for i in 0..n {
            let a = -100.0 + 200.0 * (i as f64 + 0.5 * f64::from(row % 2)) / (n as f64 - 0.5);
            let (s, c) = (a + g.uniform(-6.0, 6.0)).to_radians().sin_cos();
            let el = f64::from([62, 32, 2][row as usize]).to_radians();
            let out = v(s * el.cos(), c * el.cos(), el.sin());
            let q = v(0.0, 0.2, 0.4) + out.zip(v(2.5, 2.4, 2.3), |a, b| a * b);
            let down = (v(0.0, 0.5, -1.0) + v(0.3 * s, 0.0, 0.0)).perp(out).unit();
            let len = g.uniform(1.8, 2.7);
            let line = [q - out * 0.4, q + down * (0.5 * len) + out * 0.45, q + down * len + out * 0.5];
            o.push(add(l.vine(&line.map(|p| p.0), &[0.55, 0.5, end]), 0.14));
        }
    }
    for (x, z) in [(-0.9, 1.7), (0.0, 1.45), (0.8, 2.0)] {
        o.push(add(l.vine(&[[0.5 * x, -0.6, 2.5], [0.8 * x, -1.9, 2.3], [1.1 * x, -2.55, z]], &[0.5, 0.45, end]), 0.12));
    }
}

/// A finger through these points, with its nail.
fn finger(o: &mut Vec<Op>, p: &[V3], cfg: &Cfg) {
    let r = cfg.pick(0.44, 0.55);
    o.push(add(Tube::new(p, &vec![r; p.len()], true), 0.1));
    let (a, b) = (p[p.len() - 2], p[p.len() - 1]);
    o.push(add(Cone(b, b + (b - a).unit() * 0.55, 0.8 * r, cfg.pick(0.2, 0.42)), 0.04));
}

/// The right hand points at a hole. The left one shows two fingers; the third is half up, the little one holds it back.
fn hands(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let c = at.at(HANDS[0]);
    let tip = colander_frame(at).at(TOUCH);
    let d = (tip - c).unit();
    o.push(add(Sphere(c, 0.95), 0.25));
    finger(o, &[c, c.lerp(tip, 0.45) + UP * 0.45, tip - d * 0.4], cfg);
    let side = d.cross(UP).unit();
    for i in [-1.0, 0.0, 1.0] {
        let q = c + side * (0.62 * i) + d * 0.75 - UP * 0.35;
        o.push(add(Tube::new(&[c + side * (0.5 * i), q, q - UP * 0.65 - d * 0.55], &[0.46, 0.46, 0.44], true), 0.08));
    }

    // palm toward its own face, so that it can see them
    let l = Local::new(at.at(HANDS[1]), rot(0.0, 6.0, -20.0), 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.5], [1.2, 0.65, 1.2]), 0.2));
    let line = |q: &[[f64; 3]]| q.iter().map(|q| l.at(V3(*q))).collect::<Vec<_>>();
    finger(o, &line(&[[-0.8, 0.0, 1.0], [-1.1, 0.0, 2.6], [-1.3, 0.1, 4.0]]), cfg);
    finger(o, &line(&[[0.0, 0.0, 1.2], [0.15, -0.1, 2.9], [0.25, 0.0, 4.4]]), cfg);
    finger(o, &line(&[[0.75, 0.0, 1.0], [1.35, -0.7, 2.1], [1.55, -0.1, 2.9]]), cfg);
    finger(o, &line(&[[1.0, 0.0, 0.5], [1.75, -0.8, 0.9], [1.5, -1.2, 1.7]]), cfg);
    o.push(add(Tube::new(&line(&[[-0.8, 0.1, -0.1], [-0.9, 0.9, 0.5], [0.1, 1.05, 0.7]]), &[0.5, 0.48, 0.45], true), 0.1));
}

/// Colander with rings of holes, a foot and two handles.
fn colander(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = colander_frame(at);
    let up = l.dir(0.0, 0.0, 1.0);
    let [r, deep] = BOWL;
    o.push(add(Inter(l.ell([0.0; 3], [r, r, deep]), Plane(l.p(0.0, 0.0, -0.2), -up), 0.1), 0.05));
    o.push(add(Ring(l.c, up, r + 0.1, cfg.pick(0.42, 0.52)), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(Ring(l.p(3.6 * s, 0.0, 0.0), up, 0.85, cfg.pick(0.4, 0.5)), 0.08));
    }
    let hole = cfg.pick(0.3, 0.42);
    o.push(sub(l.cone([0.0, 0.0, deep - 0.7], [0.0, 0.0, deep + 0.5], hole, hole), 0.03));
    for (deg, n) in [(27.0_f64, cfg.choose(6, 4)), (48.0, cfg.choose(10, 7)), (68.0, cfg.choose(13, 9))] {
        for i in 0..n {
            let a = TAU * (i as f64 + 0.25) / n as f64;
            let (s, c) = deg.to_radians().sin_cos();
            let q = v(r * s * a.cos(), r * s * a.sin(), deep * c);
            let out = v(q[0] / (r * r), q[1] / (r * r), q[2] / (deep * deep)).unit();
            o.push(sub(l.cone((q - out * 0.7).0, (q + out * 0.5).0, hole, hole), 0.03));
        }
    }
}

/// The log it sits on, bark round the side and rings on top.
fn log(at: &Local, cfg: &Cfg) -> Op {
    let l = Local::new(at.at(LOG), M3::ID, 1.0);
    let deep = cfg.pick(0.14, 0.18);
    let ridges = cfg.choose(17.0, 11.0);
    let bark = move |p: V3| {
        let q = p - l.c;
        deep * (ridges * q[1].atan2(q[0]) + 0.6 * (1.3 * q[2]).sin()).sin()
    };
    add(Displace(l.disc([0.0, 0.0, -0.4], [0.0, 0.0, 4.4], 3.1, 2.8, 0.2), bark, deep), 0.1)
}

/// The World Tree with a bite of the saw out of its front, the saw in it, and a shoot round the blade.
fn tree(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let foot = at.at(TREE);
    o.push(trunk(cfg, foot, at.p(4.2, 4.6, 19.5), [3.4, 2.9], SEED + 2));
    // the notch: level below, sloping above, 5.6 deep in y
    let z = at.p(0.0, 0.0, CUT)[2];
    let wedge = move |p: V3| (z - p[2]).max(0.78 * (p[2] - z - 0.6 - (5.4 - p[1]) * 0.8)).max(p[1] - 5.4);
    o.push(sub(Func(wedge, v(-0.5, -0.5, z - 0.3), v(9.5, 5.7, z + 5.6)), 0.08));

    let half = cfg.pick(0.42, 0.55);
    let (x0, x1, y0, y1) = (-0.6, 9.9, 1.0, 5.0);
    o.push(add(at.cuboid([0.5 * (x0 + x1), 0.5 * (y0 + y1), CUT], [0.5 * (x1 - x0), 0.5 * (y1 - y0), half], 0.12), 0.04));
    let n = cfg.choose(11, 7);
    let w = (x1 - x0) / n as f64;
    for i in 0..n {
        let x = x0 + w * (i as f64 + 0.5);
        o.push(add(at.cone([x, y1 - 0.1, CUT], [x, y1 + 0.95, CUT], 0.9 * half, cfg.pick(0.2, 0.42)), 0.05));
    }
    // upright handle at the free end
    let r = cfg.pick(0.62, 0.7);
    o.push(add(at.cone([9.6, 2.4, CUT - 1.3], [9.6, 2.4, CUT + 3.0], r, r), 0.06));
    for z in [CUT - 1.4, CUT + 3.1] {
        o.push(add(at.sphere([9.6, 2.4, z], 0.85), 0.06));
    }

    // the shoot grows out under the notch, once round the blade, and up
    let s = cfg.pick(0.45, 0.52);
    let shoot = [[5.6, 2.6, 6.4], [5.7, 0.9, 7.2], [5.8, 0.1, 8.7], [5.9, 0.9, 10.0], [6.3, 1.6, 10.3], [6.7, 0.7, 11.2], [6.6, 0.2, 12.6]];
    o.push(add(at.vine(&shoot, &[0.65, s, s, s, s, s, s]), 0.12));
    let leaves = [([5.8, 0.1, 8.6], [4.5, -1.0, 9.2]), ([6.2, 1.5, 10.3], [4.8, 0.7, 11.2]), ([6.7, 0.6, 11.3], [8.1, -0.2, 11.9]), ([6.6, 0.2, 12.5], [6.1, -0.5, 14.1])];
    for (a, b) in leaves {
        let (a, b) = (at.at(V3(a)), at.at(V3(b)));
        let d = b - a;
        let m = basis(d, v(0.2, -1.0, 0.5));
        let leaf = Local::new(a.lerp(b, 0.55), m, 1.0);
        o.push(add(leaf.ell([0.0; 3], [0.72, cfg.pick(0.38, 0.5), 0.6 * d.len()]), 0.08));
    }

    // boughs that carry the earth
    for i in 0..5 {
        let (s, c) = (TAU * (i as f64 + 0.15) / 5.0).sin_cos();
        let q = |r: f64, z: f64| [4.3 - 0.12 * (z - 15.0) + r * s, 4.7 - 0.08 * (z - 15.0) + r * c, z];
        o.push(add(at.vine(&[q(1.6, 14.6), q(3.0, 17.2), q(4.7, 19.6), q(4.9, 21.2)], &[1.2, 1.05, 0.8, 0.6]), 0.5));
    }
}

/// The small earth on the tree: a clod with turf, a house, cypresses, and the cousin in the chimney.
fn earth(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = Local::new(at.at(EARTH), M3::ID, 1.0);
    let lumps = Noise3::new(1.7, SEED + 4);
    let clod = l.disc([0.4, 0.3, -4.6], [0.0, 0.0, -0.9], 2.6, 5.7, 0.4);
    o.push(add(Displace(clod, move |p: V3| 0.4 * lumps.at(p), 0.4), 0.3));
    o.push(add(hide(l.disc([0.0, 0.0, -1.3], [0.0, 0.0, 0.0], 5.9, 5.8, 0.4), 1.6, 0.18, SEED + 5), 0.1));

    // house: walls, roof with eaves, door, window
    let h = Local::new(l.p(-1.3, -1.6, 0.0), rot(0.0, 0.0, -12.0), 1.0);
    o.push(add(h.cuboid([0.0, 0.0, 1.0], [1.9, 1.6, 1.4], 0.08), 0.05));
    let slope = v(0.65, 0.0, 0.76);
    let normals = [slope, v(-0.65, 0.0, 0.76), v(0.0, 1.0, 0.0), v(0.0, -1.0, 0.0), -UP].map(|n| h.r * n);
    o.push(add(hull(h.p(0.0, 0.0, 2.6), &normals, &[1.4, 1.4, 2.0, 2.0, 0.35], 3.6), 0.04));
    o.push(sub(h.cuboid([-0.6, -1.65, 0.75], [0.5, 0.35, 0.95], 0.1), 0.03));
    o.push(sub(h.cuboid([0.85, -1.65, 1.25], [0.42, 0.3, 0.42], 0.05), 0.03));
    // tiles
    let groove = cfg.pick(0.14, 0.2);
    for s in [-1.0, 1.0] {
        for y in linspace(-1.5, 1.5, cfg.choose(5, 4)) {
            o.push(sub(h.cone([0.35 * s, y, 4.2], [2.5 * s, y, 2.35], groove, groove), 0.03));
        }
    }

    for (x, y, z) in [(3.6, -1.8, 3.6), (2.7, 3.2, 3.2), (-3.4, 2.8, 3.8)] {
        o.push(add(l.cone([x, y, 0.5], [x, y, z], 1.0, cfg.pick(0.35, 0.5)), 0.08));
    }

    // chimney, and the hind part of the cousin
    let q = v(HOOF[0], HOOF[1] + 0.4, 0.0);
    o.push(add(at.cuboid([q[0], q[1], 23.8], [0.95, 0.95, 2.2], 0.08), 0.04));
    o.push(add(at.cuboid([q[0], q[1], 26.1], [1.2, 1.2, 0.35], 0.1), 0.04));
    let rump = v(q[0], q[1], 27.0);
    o.push(add(at.ell(rump.0, [1.15, 1.05, 1.0]), 0.08));
    let foot = cfg.pick(0.6, 0.65);
    for (knee, sole) in [([2.7, 3.7, 29.3], HOOF), ([5.0, 4.0, 28.7], v(6.0, 3.6, 30.2))] {
        let (hip, sole) = (rump + v(0.45 * (knee[0] - rump[0]).signum(), 0.0, 0.3), at.at(sole));
        let knee = at.at(V3(knee));
        o.push(add(Cone(at.at(hip), knee, 0.72, 0.56), 0.15));
        o.push(add(Cone(knee, sole, 0.55, 0.5), 0.1));
        o.push(add(Sphere(sole, foot), 0.05));
    }
    o.push(add(at.vine(&[[3.6, 4.9, 27.3], [3.8, 6.0, 28.0], [4.4, 6.3, 29.2], [4.0, 5.8, 30.2]], &[cfg.r_haft(0.45)]), 0.1));
    o.push(add(at.sphere([4.0, 5.7, 30.4], 0.68), 0.1));
}

/// Sawdust, and the slate with its attempts: one, two, crossed out; one, two, crossed out; one, two.
fn floor_things(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    o.push(add(hide(at.ell([6.9, 0.2, 0.2], [2.6, 2.0, 1.2]), 0.7, 0.18, SEED + 6), 0.3));
    let s = Local::new(at.p(4.7, -5.9, 2.0), rot(-22.0, 0.0, 14.0), 1.0);
    o.push(add(s.cuboid([0.0, 0.0, 0.0], [2.7, 0.6, 2.5], 0.15), 0.08));
    o.push(add(at.ell([5.0, -4.7, 0.6], [1.5, 1.3, 1.3]), 0.1)); // the stone it leans on
    let w = cfg.pick(0.17, 0.26);
    let mut line = |a: [f64; 2], b: [f64; 2]| o.push(sub(s.cone([a[0], -0.62, a[1]], [b[0], -0.62, b[1]], w, w), 0.03));
    for (row, z) in [1.55, 0.1, -1.35].into_iter().enumerate() {
        for x in [-1.8, -0.5, 0.2] {
            line([x, z - 0.45], [x + 0.08, z + 0.45]);
        }
        if row < 2 {
            line([1.2, z - 0.42], [2.05, z + 0.42]);
            line([1.2, z + 0.42], [2.05, z - 0.42]);
        }
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let (_, h, _) = base_dims(DIAM);
    let at = Local::new(UP * h, M3::ID, 1.0);
    let mut o = vec![floor(DIAM, soil(cfg, SEED)), log(&at, cfg)];
    tree(&mut o, &at, cfg);
    earth(&mut o, &at, cfg);
    floor_things(&mut o, &at, cfg);
    let (skin, lines) = body(&at, cfg);
    let rim = colander_frame(&at);
    let coat = fur(cfg, &skin, &lines, 1.05, (0.36, 1.6), SEED + 10, |q| {
        let k = rim.local(q);
        q[2] > h + 2.2 && !(k[0].hypot(k[1]) < BOWL[0] + 0.9 && k[2] > -0.6)
    });
    o.extend(skin);
    o.extend(coat);
    tail(&mut o, &at, cfg);
    head(&mut o, &at, cfg);
    colander(&mut o, &at, cfg);
    hands(&mut o, &at, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.1, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    #[test]
    fn arms_reach_the_hands_and_the_claw_the_colander() {
        for (s, hand) in [(-1.0, HANDS[0]), (1.0, HANDS[1])] {
            let far = (shoulder(s) - hand).len();
            assert!(far < 0.98 * (ARM[0] + ARM[1]), "side {s}: {far:.2}");
        }
        let [r, deep] = BOWL;
        let on = (TOUCH[0].hypot(TOUCH[1]) / r).hypot(TOUCH[2] / deep);
        assert!((on - 1.0).abs() < 0.05, "{on:.3}");
    }

    #[test]
    fn nothing_covers_the_eyes_and_the_two_fingers() {
        // seen from the front and a little above, by the parts that come before them
        let cfg = Cfg::default();
        let o = parts(&cfg);
        let at = Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0);
        let l = Local::new(at.at(HEAD), facing(FORWARD, UP), 1.0);
        let view = v(0.0, -0.94, 0.34).unit();
        let hand = Local::new(at.at(HANDS[1]), rot(0.0, 6.0, -20.0), 1.0);
        let points = [l.p(-0.98, -2.7, 0.8), l.p(0.98, -2.7, 0.8), hand.p(-1.3, -0.6, 4.0), hand.p(0.25, -0.6, 4.4)];
        for (i, q) in points.into_iter().enumerate() {
            for t in linspace(0.5, 14.0, 80) {
                let p = q + view * t;
                let near = o.iter().filter(|a| !a.cut).map(|a| a.prim.at(p)).fold(f64::INFINITY, f64::min);
                assert!(near > 0.0, "point {i} is covered {t:.1} mm before it");
            }
        }
    }

    #[test]
    fn the_hoof_is_the_top() {
        let h = base_dims(DIAM).1;
        let top = parts(&Cfg::default()).iter().filter(|q| !q.cut).map(|q| q.prim.bbox().1[2]).fold(0.0, f64::max) - h;
        assert!((top - TOP).abs() < 0.06, "{top:.2}");
    }
}
