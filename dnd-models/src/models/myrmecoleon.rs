//! Myrmecoleon (#2643), Large, 50 mm base: the ant-lion of the Physiologus and the medieval bestiaries, a lion in front and an
//! ant behind. It starves: the lion's mouth will not eat grain, and the ant's stomach cannot digest meat. This one has sat
//! down to dinner with both, a napkin round its neck and its cheek on its paw. Three real ants carry their dinner past.
//! The beast stands across the base, its abdomen at the back on the +x side, its head over a tree stump at -x, -y.
use crate::bases::base_dims;
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::legends::{blades, eye};
use crate::kits::place::Local;
use crate::kits::sculpt::{boulder, finish, ground, vine};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 50.0;
const SEED: u64 = 2643;
/// The ground under the waist; the body's frame looks along its -y.
const WAIST: V3 = v(4.6, 5.6, 0.0);
/// Middle of the skull.
const SKULL: V3 = v(-8.5, -3.5, 17.3);
/// Middle of the stump and the height of its top.
const STUMP: V3 = v(-8.5, -11.0, 0.0);
const TABLE: f64 = 6.0;
/// Top of the right feeler over the base top.
const TOP: f64 = 23.9;

fn body_frame(at: V3) -> Local {
    Local::new(at + WAIST, rot(0.0, 0.0, -60.0), 1.0)
}

/// Head down, tipped over onto the left paw.
fn head_frame(at: V3) -> Local {
    Local::new(at + SKULL, rot(13.0, 12.0, -6.0), 1.0)
}

/// The lion's half: chest, a flank with nothing on its ribs, and the fur that ends in tufts where the ant begins.
fn lion_half(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let b = body_frame(at);
    o.push(add(b.ell([0.0, -11.0, 11.0], [4.8, 5.0, 5.8]), 0.5));
    o.push(add(b.ell([0.0, -6.0, 10.2], [4.1, 5.5, 4.2]), 1.4));
    // up the neck into the mane
    o.push(add(Cone(at + v(-5.2, 0.0, 13.0), at + v(-8.2, -2.4, 16.6), 4.2, 3.5), 1.2));
    o.push(add(Ellipsoid(at + v(-7.4, -1.8, 12.4), v(3.9, 3.8, 4.0), M3::ID), 1.0));
    for s in [-1.0, 1.0] {
        o.push(add(b.ell([3.3 * s, -11.8, 10.6], [2.2, 2.9, 3.4]), 0.8)); // shoulder
        for (y, z, r) in [(-6.9, 10.2, 3.95), (-5.4, 10.2, 3.95), (-3.9, 10.2, 3.6), (-2.6, 10.1, 3.1)] {
            // a rib, from the back down the flank
            let rib: Vec<[f64; 3]> = [68.0_f64, 40.0, 12.0, -14.0]
                .iter()
                .enumerate()
                .map(|(i, a)| [s * r * a.to_radians().cos(), y - 0.35 * i as f64, z + 1.03 * r * a.to_radians().sin()])
                .collect();
            o.push(add(b.vine(&rib, &[0.4, cfg.pick(0.5, 0.62), cfg.pick(0.5, 0.62), 0.35]), 0.22));
        }
    }
    // knobs of the spine
    for (y, z) in [(-6.6, 14.3), (-5.1, 14.25), (-3.6, 13.9), (-2.3, 13.2)] {
        o.push(add(b.ell([0.0, y, z], [0.7, 0.65, 0.7]), 0.3));
    }
    let n = cfg.choose(12, 9);
    for i in 0..n {
        let (s, c) = (TAU * f64::from(i) / f64::from(n)).sin_cos();
        let tuft = [[2.5 * c, -2.4, 10.0 + 2.5 * s], [2.6 * c, -1.0, 9.8 + 2.6 * s], [2.4 * c, 0.5, 9.4 + 2.4 * s]];
        o.push(add(b.vine(&tuft, &[1.0, 0.85, cfg.pick(0.35, 0.5)]), 0.2));
    }
}

/// One leg of the ant's half: hip, knee, ankle and toe in the body's frame.
fn ant_leg(o: &mut Vec<Op>, b: &Local, cfg: &Cfg, q: [[f64; 3]; 4]) {
    let [hip, knee, ankle, toe] = q.map(|q| b.at(V3(q)));
    o.push(add(Sphere(hip, 1.5), 0.4));
    o.push(add(vine(&[hip, hip.lerp(knee, 0.5) + UP * 0.5, knee], &[1.05, 1.35, 0.95]), 0.25));
    o.push(add(Sphere(knee, 1.1), 0.12));
    o.push(add(vine(&[knee, knee.lerp(ankle, 0.45) + UP * 0.4, ankle], &[0.9, 1.05, 0.8]), 0.1));
    let out = (toe - knee).with_z(0.0).unit();
    // the foot, a row of beads that ends in two hooks
    for t in [0.0, 0.34, 0.67, 1.0] {
        o.push(add(Ellipsoid(ankle.lerp(toe, t), v(0.8, 0.8, 0.95), basis(toe - ankle, out)), 0.15));
    }
    let side = out.cross(UP);
    for s in [-1.0, 1.0] {
        o.push(add(Cone(toe, toe + out * 1.5 + side * (0.75 * s) - UP * 0.25, 0.65, cfg.pick(0.32, 0.48)), 0.1));
        // spurs of the shin
        let root = knee.lerp(ankle, 0.88);
        o.push(add(Cone(root, root + out * 0.9 + side * (1.35 * s) - UP * 0.9, 0.6, cfg.pick(0.3, 0.46)), 0.1));
    }
}

/// The ant's half: a knotted waist, a plated abdomen and four legs.
fn ant_half(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let b = body_frame(at);
    o.push(add(b.cone([0.0, -2.0, 9.8], [0.0, 3.0, 9.6], 1.6, 1.5), 0.4));
    o.push(add(b.ell([0.0, 0.9, 10.4], [1.6, 1.1, 2.3]), 0.3));
    let g = Local::new(b.p(0.0, 8.2, 10.2), b.r * rot(-8.0, 0.0, 0.0), 1.0);
    o.push(add(g.ell([0.0, 0.0, 0.0], [5.4, 7.0, 5.4]), 0.3));
    let along = g.dir(0.0, 1.0, 0.0);
    for y in [-3.6, -0.6, 2.4, 4.8] {
        let r = |y: f64| 5.4 * (1.0 - (y / 7.0_f64).powi(2)).sqrt();
        // each plate ends in a lip over the next one
        o.push(add(Ring(g.p(0.0, y - 0.35, 0.0), along, r(y - 0.35) - 0.15, cfg.pick(0.45, 0.55)), 0.35));
        o.push(sub(Ring(g.p(0.0, y + 0.35, 0.0), along, r(y + 0.35) + 0.08, cfg.pick(0.32, 0.4)), 0.1));
    }
    o.push(add(g.cone([0.0, 6.2, 0.0], [0.0, 7.7, -0.4], 1.2, 0.6), 0.3));
    for s in [-1.0, 1.0] {
        ant_leg(o, &b, cfg, [[2.6 * s, -4.5, 8.0], [7.4 * s, -5.4, 13.6], [10.4 * s, -5.3, 2.4], [11.6 * s, -5.0, 0.6]]);
        ant_leg(o, &b, cfg, [[2.0 * s, -2.2, 8.3], [7.4 * s, 2.4, 14.4], [10.2 * s, 6.8, 2.4], [11.0 * s, 8.0, 0.6]]);
    }
}

/// The mane: two wreaths of locks round the head.
fn mane(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 1);
    let tip = cfg.pick(0.35, 0.5);
    o.push(add(l.ell([0.0, 1.8, -0.2], [4.0, 3.0, 4.0]), 0.8));
    for (n, y0, y1, r0, r1) in [(cfg.choose(17, 12), 0.6, 1.6, 2.5, 5.1), (cfg.choose(15, 11), 2.4, 4.4, 2.8, 5.0)] {
        for i in 0..n {
            let (s, c) = (TAU * (f64::from(i) + g.uniform(-0.2, 0.2)) / f64::from(n)).sin_cos();
            let (r, sway) = (r1 * g.uniform(0.92, 1.05), g.uniform(-0.5, 0.5));
            // out from the head, then limp
            let mid = 0.55 * r0 + 0.5 * r;
            let lock = [[r0 * c, y0, r0 * s], [mid * c, 0.5 * (y0 + y1) - 0.3, mid * s + 0.2], [r * c - sway * s, y1, r * s + sway * c - 0.7]];
            o.push(add(l.vine(&lock, &[1.25, 1.1, tip]), 0.18));
        }
    }
}

/// A lion's face at its most sorrowful, with an ant's feelers.
fn face(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    let w = cfg.pick(0.2, 0.28);
    o.push(add(l.ell([0.0, 0.0, 0.0], [3.0, 2.9, 2.7]), 0.3));
    o.push(add(l.ell([0.0, -2.4, -0.9], [1.7, 1.7, 1.25]), 0.5));
    o.push(add(l.ell([0.0, -2.5, -2.0], [1.15, 1.2, 0.75]), 0.25));
    o.push(add(l.cone([0.0, -1.7, 0.9], [0.0, -3.6, 0.0], 1.0, 0.75), 0.4));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([0.75 * s, -3.45, -1.0], [0.95, 0.9, 0.8]), 0.15));
        // big eyes, cast down at the plates
        o.extend(eye(cfg, l, [1.3 * s, -2.25, 0.75], 0.8, [0.1 * s, -0.85, -0.5], [0.45, 0.5]));
        // brows drawn up in the middle
        let brow = [[0.45 * s, -2.5, 2.15], [1.35 * s, -2.45, 1.75], [2.25 * s, -1.8, 1.05]];
        o.push(add(l.vine(&brow, &[0.5, 0.52, 0.4]), 0.12));
        o.push(sub(l.vine(&[[0.7 * s, -2.95, -0.1], [1.4 * s, -2.75, -0.25], [2.0 * s, -2.3, -0.1]], &[w]), 0.05)); // bag under the eye
        // round ears, hanging
        o.push(add(l.vine(&[[1.9 * s, -0.4, 1.5], [3.1 * s, -0.6, 2.4], [4.2 * s, -0.8, 2.0]], &[1.0, 1.25, 0.8]), 0.2));
        o.push(sub(l.ell([3.3 * s, -1.75, 2.2], [0.75, 0.5, 0.6]), 0.15));
        // feelers: up to the elbow, then limp
        let r = cfg.r_feature(0.45);
        o.push(add(l.cone([0.9 * s, -1.6, 2.0], [2.2 * s, -2.0, 6.4], 0.6, r), 0.2));
        o.push(add(l.sphere([2.2 * s, -2.0, 6.4], r + 0.1), 0.05));
        o.push(add(l.vine(&[[2.2 * s, -2.0, 6.4], [3.6 * s, -3.0, 6.1], [4.7 * s, -3.8, 4.6]], &[r, r, r + 0.12]), 0.05));
        o.push(sub(l.sphere([0.32 * s, -4.55, -0.35], cfg.pick(0.2, 0.26)), 0.04));
    }
    o.push(add(l.ell([0.0, -4.05, -0.15], [0.8, 0.5, 0.5]), 0.08));
    o.push(sub(l.vine(&[[0.0, -4.6, -0.7], [0.0, -4.4, -1.6]], &[w]), 0.05));
    // the corners of the mouth hang
    let mouth = [[-1.6, -2.95, -2.5], [-0.8, -3.6, -1.9], [0.0, -3.8, -1.7], [0.8, -3.6, -1.9], [1.6, -2.95, -2.5]];
    o.push(sub(l.vine(&mouth, &[w + 0.05]), 0.05));
}

/// The forelegs on the table: the left holds up the head, the right a spoon it has no use for. Napkin.
fn table_manners(o: &mut Vec<Op>, at: V3, l: &Local, cfg: &Cfg) {
    let leg = |a: V3, b: V3, c: V3, r: [f64; 3]| [add(Cone(a, b, r[0], r[1]), 0.5), add(Cone(b, c, r[1], r[2]), 0.3)];
    let elbow = at + v(-2.8, -8.0, TABLE + 1.2);
    let paw = l.p(3.5, -1.7, -1.5);
    o.extend(leg(at + v(-3.6, -2.8, 10.6), elbow, paw, [2.3, 1.55, 1.25]));
    o.push(add(Ellipsoid(paw, v(1.5, 1.7, 1.5), l.r), 0.3));
    for i in 0..4 {
        // toes sunk into the cheek
        o.push(add(l.ell([3.0, -2.85 + 0.85 * f64::from(i), -0.35], [0.7, 0.55, 0.95]), 0.08));
    }
    let fist = at + v(-13.2, -8.4, TABLE + 1.3);
    o.extend(leg(at + v(-8.6, 0.6, 10.4), at + v(-14.0, -3.4, 8.2), fist, [2.3, 1.5, 1.2]));
    o.push(add(Ellipsoid(fist, v(1.6, 1.6, 1.5), M3::ID), 0.3));
    for z in [-0.75, 0.05, 0.85] {
        o.push(add(Ellipsoid(fist + v(-0.15, -1.35, z), v(1.05, 0.7, 0.5), M3::ID), 0.06));
    }
    // the spoon, upright in the fist
    let (foot, neck) = (fist + v(0.0, -0.9, -1.6), fist + v(-0.7, -1.5, 5.4));
    let r = cfg.r_haft(0.5);
    o.push(add(Cone(foot, neck, r, r), 0.05));
    o.push(add(Ellipsoid(neck + UP * 1.5, v(1.35, cfg.pick(0.6, 0.75), 1.9), M3::ID), 0.15));
    o.push(sub(Ellipsoid(neck + v(0.0, -0.85, 1.6), v(0.95, 0.6, 1.4), M3::ID), 0.08));
    // napkin, checked, over the locks of the chest
    let n = Local::new(at + v(-8.3, -5.6, 11.6), rot(-10.0, 0.0, -6.0), 1.0);
    o.push(add(n.cuboid_r([0.0, 0.0, 0.0], [2.3, 0.75, 2.3], 0.45, rot(0.0, 45.0, 0.0)), 0.1));
    for t in [-1.3, 0.0, 1.3] {
        let q = |x: f64, z: f64| [(x + z) * std::f64::consts::FRAC_1_SQRT_2, -0.85, (z - x) * std::f64::consts::FRAC_1_SQRT_2];
        o.push(sub(n.cone(q(t, -2.6), q(t, 2.6), w_line(cfg), w_line(cfg)), 0.04));
        o.push(sub(n.cone(q(-2.6, t), q(2.6, t), w_line(cfg), w_line(cfg)), 0.04));
    }
}

fn w_line(cfg: &Cfg) -> f64 {
    cfg.pick(0.22, 0.3)
}

/// The stump that serves as a table.
fn stump(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let t = Local::new(at + STUMP, M3::ID, 1.0);
    o.push(add(t.disc([0.0, 0.0, -0.4], [0.0, 0.0, TABLE], 8.0, 7.7, 0.35), 0.1));
    let polar = |deg: f64, r: f64, z: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        [r * c, r * s, z]
    };
    for (deg, len) in [(-20.0, 10.4), (62.0, 10.6), (128.0, 10.0), (196.0, 9.2), (262.0, 9.0), (305.0, 9.8)] {
        o.push(add(t.vine(&[polar(deg, 6.4, 3.0), polar(deg, 8.0, 1.3), polar(deg + 5.0, len, 0.1)], &[1.5, 1.3, 0.7]), 0.7));
    }
    let n = cfg.choose(26, 18);
    for i in 0..n {
        let a = 360.0 * f64::from(i) / f64::from(n);
        let k = f64::from(i);
        let crack = [polar(a, 8.05, 0.4), polar(a + 3.0 * (2.1 * k).sin(), 7.95, 2.6), polar(a + 2.0 * (1.3 * k).cos(), 7.8, 5.3)];
        o.push(sub(t.vine(&crack, &[cfg.pick(0.28, 0.36)]), 0.1));
    }
    for r in [1.6, 3.4, 5.2, 6.8] {
        o.push(sub(Ring(t.p(0.15, 0.1, TABLE + 0.05), UP, r, cfg.pick(0.17, 0.25)), 0.05));
    }
}

/// A steak with one bite out of it, and a bowl of grain with one ear.
fn dinner(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let p = Local::new(at + v(-5.0, -13.6, TABLE), rot(0.0, 0.0, 25.0), 1.0);
    o.push(add(p.disc([0.0, 0.0, -0.3], [0.0, 0.0, 0.75], 2.4, 3.05, 0.2), 0.05));
    o.push(sub(p.ell([0.0, 0.0, 1.2], [2.5, 2.5, 0.75]), 0.1));
    o.push(add(p.ell([-0.5, 0.0, 0.95], [1.7, 1.6, 0.8]), 0.05));
    o.push(add(p.ell([0.9, 0.3, 0.95], [1.4, 1.2, 0.75]), 0.4));
    // the bone, a T
    let r = cfg.pick(0.3, 0.4);
    o.push(add(p.vine(&[[-1.7, 0.6, 1.55], [-0.4, 0.9, 1.75], [1.4, 0.8, 1.6]], &[r]), 0.08));
    o.push(add(p.cone([-0.3, 0.9, 1.65], [-0.5, -1.0, 1.6], r, r), 0.08));
    for (x, y) in [(2.3, -0.5), (1.7, -1.0), (1.0, -1.35)] {
        o.push(sub(p.sphere([x, y, 1.45], 0.6), 0.03));
    }

    let mut g = Rng::new(SEED + 2);
    let b = Local::new(at + v(-11.6, -14.2, TABLE), M3::ID, 1.0);
    o.push(add(b.disc([0.0, 0.0, -0.3], [0.0, 0.0, 2.2], 1.6, 2.7, 0.2), 0.05));
    o.push(add(Ring(b.p(0.0, 0.0, 2.05), UP, 2.45, cfg.pick(0.4, 0.5)), 0.08));
    o.push(add(b.ell([0.0, 0.0, 2.0], [2.1, 2.1, 1.15]), 0.05));
    let n = cfg.choose(22, 13);
    for i in 0..n {
        let t = (f64::from(i) + 0.5) / f64::from(n);
        let (r, a) = (1.75 * t.sqrt(), 2.39996 * f64::from(i));
        let q = [r * a.cos(), r * a.sin(), 2.0 + 1.1 * (1.0 - (r / 2.1).powi(2)).sqrt()];
        let long = V3([g.uniform(-1.0, 1.0), g.uniform(-1.0, 1.0), 0.2]);
        o.push(add(Ellipsoid(b.at(V3(q)), v(0.42, 0.42, 0.75) * cfg.pick(1.0, 1.25), basis(long, UP)), 0.03));
    }
    let (root, top) = (b.p(-0.5, -0.4, 2.2), b.p(-1.7, -1.4, 7.6));
    let d = (top - root).unit();
    let stalk = cfg.r_feature(0.42);
    o.push(add(Cone(root, top, stalk, stalk), 0.05));
    let side = d.cross(v(0.0, 1.0, 0.0)).unit();
    for i in 0..4 {
        let c = top - d * (2.7 - 0.9 * f64::from(i));
        for s in [-1.0, 1.0] {
            let out = (d + side * (0.45 * s)).unit();
            o.push(add(Ellipsoid(c + side * (0.5 * s), v(0.5, 0.5, 0.85), basis(out, UP)), 0.05));
        }
    }
    o.push(add(Ellipsoid(top + d * 0.5, v(0.5, 0.5, 0.95), basis(d, UP)), 0.05));
}

/// A real ant, 6 mm long, its forelegs up to its load or, if it has none, one up to beckon. Faces the frame's -y.
fn ant(o: &mut Vec<Op>, l: &Local, cfg: &Cfg, loaded: bool) {
    let r = cfg.r_feature(0.4);
    o.push(add(l.ell([0.0, 0.0, 1.7], [0.8, 1.2, 0.8]), 0.1));
    o.push(add(l.ell([0.0, -1.7, 2.3], [1.05, 1.0, 0.95]), 0.15));
    o.push(add(l.ell([0.0, 2.2, 1.8], [1.15, 1.6, 1.15]), 0.15));
    for y in [1.9, 2.8] {
        o.push(sub(Ring(l.p(0.0, y, 1.8), l.dir(0.0, 1.0, 0.0), 1.13, cfg.pick(0.16, 0.24)), 0.04));
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([0.6 * s, -2.3, 2.65], 0.42), 0.04));
        o.push(add(l.vine(&[[0.5 * s, 0.1, 1.7], [1.8 * s, 0.2, 2.2], [2.4 * s, 0.1, 0.2]], &[r]), 0.1));
        o.push(add(l.vine(&[[0.5 * s, 0.7, 1.7], [1.7 * s, 1.5, 2.3], [2.2 * s, 2.5, 0.2]], &[r]), 0.1));
        let fore = if loaded {
            [[0.5 * s, -0.6, 1.7], [1.7 * s, -0.9, 2.4], [1.0 * s, -0.8, 4.1]]
        } else if s > 0.0 {
            [[0.5, -0.6, 1.7], [1.8, -1.2, 2.2], [2.1, -1.9, 4.0]]
        } else {
            [[-0.5, -0.6, 1.7], [-1.7, -1.4, 2.2], [-2.0, -2.2, 0.2]]
        };
        o.push(add(l.vine(&fore, &[r]), 0.1));
        let feeler = if loaded {
            [[0.4 * s, -2.3, 2.7], [1.1 * s, -3.2, 3.4], [1.4 * s, -4.1, 3.0]]
        } else {
            [[0.4 * s, -2.1, 2.9], [0.9 * s, -2.4, 4.4], [1.4 * s, -3.4, 4.9]]
        };
        o.push(add(l.vine(&feeler, &[r]), 0.06));
    }
}

/// Two ants carry a drumstick home, a third goes ahead and beckons to its cousin.
fn procession(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let (a, b) = (at + v(4.6, -16.4, 0.4), at + v(12.0, -13.2, 0.4));
    let way = (b - a).unit();
    let turn = way[0].atan2(-way[1]).to_degrees();
    for c in [a, b] {
        ant(o, &Local::new(c, rot(0.0, 0.0, turn), 1.0), cfg, true);
    }
    let lift = |c: V3, z: f64| c + UP * z;
    o.push(add(Ellipsoid(lift(b, 5.1), v(2.0, 2.0, 3.0), basis(way, UP)), 0.1));
    o.push(add(Cone(lift(b, 5.0) - way * 1.5, lift(b, 4.6) - way * 4.2, 1.7, 0.95), 0.5));
    o.push(add(Cone(lift(b, 4.7) - way * 3.6, lift(a, 4.0) - way * 0.4, 0.8, 0.75), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(lift(a, 4.05) - way * 0.8 + way.cross(UP) * (0.6 * s), 0.85), 0.1));
    }
    o.push(add(Cone(lift(a, 2.4) + way * 1.4, lift(a, 4.0) + way * 0.6, 0.8, 0.75), 0.1)); // the bone rests on the first head
    ant(o, &Local::new(at + v(17.6, -6.4, 0.4), rot(0.0, 0.0, -68.0), 1.0), cfg, false);
}

/// The ants' hill, grass and stones.
fn meadow(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 3);
    let hill = at + v(-14.4, 9.6, 0.0);
    o.push(add(Ellipsoid(hill, v(5.0, 5.0, 4.4), M3::ID), 0.8));
    let n = cfg.choose(34, 18);
    for i in 0..n {
        // crumbs of earth
        let t = (f64::from(i) + 2.5) / (f64::from(n) + 3.0);
        let (s, c) = (2.39996 * f64::from(i)).sin_cos();
        let q = v(5.0 * t.sqrt() * c, 5.0 * t.sqrt() * s, 4.4 * (1.0 - t).sqrt());
        let r = g.uniform(0.5, 0.8) * cfg.pick(1.0, 1.25);
        o.push(add(boulder(hill + q, v(r, r, 0.85 * r), &mut g, 12), 0.08));
    }
    o.push(sub(Cone(hill + UP * 5.4, hill + UP * 2.6, 1.3, 0.8), 0.2));
    for (x, y, z, n) in [(-20.4, 1.6, 3.6, 7), (-5.6, 18.6, 4.0, 8), (15.8, 15.0, 3.4, 7), (0.6, -20.6, 2.4, 6), (9.6, -8.4, 2.6, 6)] {
        o.extend(blades(cfg, at + v(x, y, 0.2), z, n, SEED + 10 + (x * x) as u64));
    }
    for (x, y, s) in [(0.8, 14.2, 1.5), (2.8, 13.2, 1.0), (20.0, 5.6, 1.3), (-19.4, -4.4, 1.2), (12.4, 1.2, 0.9)] {
        o.push(add(boulder(at + v(x, y, 0.3), v(s, 0.85 * s, 0.75 * s), &mut g, 18), 0.1));
    }
}

/// Trodden grassland.
fn turf(x: f64, y: f64) -> f64 {
    0.48 + 0.13 * (0.55 * x + 0.9 * (0.5 * y).sin()).sin() + 0.1 * (0.75 * y - 0.3 * x).sin() + 0.05 * (1.7 * x + 1.3 * y).sin()
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let (_, h, r_top) = base_dims(DIAM);
    let at = UP * h;
    let l = head_frame(at);
    let mut o = vec![ground(h, r_top, 1.1, turf)];
    meadow(&mut o, at, cfg);
    stump(&mut o, at, cfg);
    lion_half(&mut o, at, cfg);
    ant_half(&mut o, at, cfg);
    mane(&mut o, &l, cfg);
    face(&mut o, &l, cfg);
    table_manners(&mut o, at, &l, cfg);
    dinner(&mut o, at, cfg);
    procession(&mut o, at, cfg);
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
