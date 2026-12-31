//! Nisse (#2745), Small, 25 mm base: the farm spirit of Denmark and Norway (the tomte of Sweden), a small old man in a pointed cap who
//! looks after the animals as long as he gets porridge with butter on Christmas Eve.
//! In the tale he finds no butter on it, takes it out on the cow, and then finds the butter at the bottom of the bowl. This is that moment:
//! he holds the butter on his spoon, bares his teeth in a sorry grin and glances at the calf, whose tail he has tied up in a big bow.
//! He sits on an upturned pail and faces -y. The calf lies behind him with its head at x > 0; spoon, cat and the bow are at x < 0.
use crate::bases::{base_dims, stones};
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::folk::mouse;
use crate::kits::legends::{eye, floor, hide};
use crate::kits::lumberwoods::{cat_head, paw, sitter};
use crate::kits::place::{facing, two_bone, Local};
use crate::kits::sculpt::finish;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SEED: u64 = 2745;
const HEAD: V3 = v(0.0, -2.2, 14.2);
/// He has turned to the butter; only his eyes go to the calf.
const FORWARD: V3 = v(-0.2, -1.0, -0.04);
/// Left shoulder, hip, knee and ankle; the right ones are mirrored.
const SHOULDER: V3 = v(2.6, -1.2, 11.0);
const HIP: V3 = v(1.5, -2.0, 5.9);
const KNEE: V3 = v(2.4, -6.3, 6.1);
const ANKLE: V3 = v(2.7, -6.6, 1.9);
const ARM: [f64; 2] = [3.1, 2.9];
/// The bowl on his lap (middle of its opening), the fist on the spoon, and the bowl of the spoon.
const BOWL: V3 = v(1.0, -6.0, 8.3);
const FIST: V3 = v(-5.2, -4.6, 11.4);
const SPOON: V3 = v(-8.0, -5.1, 14.5);
const PAIL: V3 = v(0.0, -1.6, 0.0);
const CALF_HEAD: V3 = v(7.0, 1.2, 12.8);
const CAT: V3 = v(-7.7, -3.0, 0.45);
const MOUSE: V3 = v(7.4, -5.4, 0.5);
/// The knot of the bow on the calf's tail.
const BOW: V3 = v(-7.5, 5.0, 8.0);
/// Highest point: the bend of the cap.
const TOP: f64 = 23.0;

fn mirror(q: V3, s: f64) -> V3 {
    v(q[0] * s, q[1], q[2])
}

fn head_frame(at: &Local) -> Local {
    Local::new(at.at(HEAD), facing(FORWARD, UP), 1.0)
}

/// z out of the bowl, which is tipped toward the viewer.
fn bowl_frame(at: &Local) -> Local {
    Local::new(at.at(BOWL), rot(35.0, 0.0, 0.0), 1.0)
}

fn spoon_frame(at: &Local) -> Local {
    Local::new(at.at(SPOON), rot(14.0, 0.0, 10.0), 1.0)
}

fn calf_frame(at: &Local) -> Local {
    Local::new(at.at(CALF_HEAD), facing(v(-0.45, -0.9, -0.03), UP), 1.0)
}

fn cat_frames(at: &Local) -> (Local, Local) {
    let l = Local::new(at.at(CAT), rot(0.0, 0.0, 6.0), 0.5);
    (l, Local::new(l.p(0.0, -1.0, 9.1), facing(l.dir(0.0, -1.0, 0.5), UP), 0.52))
}

/// Cobbles of the stable, the straw the calf lies on, and loose straws.
fn stable(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let cobble = stones(3.0, SEED, 0.55, 0.4);
    o.push(floor(DIAM, move |x, y| 0.1 + cobble(x, y).clamp(0.0, 0.8)));
    o.push(add(hide(at.ell([0.0, 4.8, 0.3], [8.8, 5.4, 1.1]), 0.9, 0.2, SEED + 1), 0.3));
    let mut g = Rng::new(SEED + 2);
    let r = cfg.pick(0.27, 0.42);
    for i in 0..cfg.choose(64, 30) {
        let bed = i % 3 != 0;
        let a = g.uniform(0.0, std::f64::consts::TAU);
        let (c, turn) = if bed {
            // round the edge of the bed, pointing out of it
            (v(8.2 * a.cos(), 4.8 + 4.9 * a.sin(), 0.75), a + g.uniform(-0.8, 0.8))
        } else {
            let q = 10.0 * g.uniform(0.1, 1.0).sqrt();
            (v(q * a.cos(), q * a.sin(), 0.65), g.uniform(0.0, 6.28))
        };
        let d = v(turn.cos(), turn.sin(), g.uniform(-0.12, 0.1)) * g.uniform(1.0, 1.8);
        if [c + d, c - d].iter().any(|q| q[0].hypot(q[1]) > 11.0) {
            continue;
        }
        o.push(add(at.cone((c - d).0, (c + d).0, r, r), 0.05));
    }
}

/// The upturned milk pail he sits on.
fn pail(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = Local::new(at.at(PAIL), M3::ID, 1.0);
    let radius = |z: f64| 3.1 - 0.11 * z;
    o.push(add(l.disc([0.0, 0.0, 0.2], [0.0, 0.0, 4.9], radius(0.2), radius(4.9), 0.15), 0.05));
    let (n, r) = (cfg.choose(14, 10), cfg.pick(0.12, 0.18));
    for i in 0..n {
        let (s, c) = (std::f64::consts::TAU * i as f64 / n as f64).sin_cos();
        let q = |z: f64| [radius(z) * c, radius(z) * s, z];
        o.push(sub(l.cone(q(0.0), q(4.9), r, r), 0.04));
    }
    for z in [1.2, 3.8] {
        o.push(add(Ring(l.p(0.0, 0.0, z), UP, radius(z), cfg.pick(0.28, 0.42)), 0.04));
    }
}

/// Coat, breeches, striped stockings, a patched knee and wooden shoes.
fn body(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    o.push(add(at.ell([0.0, -1.2, 6.3], [3.1, 2.7, 2.0]), 0.3));
    o.push(add(at.cone([0.0, -1.0, 7.6], [0.0, -1.3, 10.6], 2.8, 2.35), 0.6));
    o.push(add(at.cone([0.0, -1.4, 11.2], [0.0, -2.0, 13.0], 1.9, 1.7), 0.4));
    // skirts of the coat, which hang over the pail at the sides and the back
    for (x, y) in [(-2.6, -0.6), (2.6, -0.6), (-1.5, 0.7), (1.5, 0.7)] {
        o.push(add(at.cone([0.8 * x, 0.8 * y - 0.3, 6.6], [1.12 * x, 1.12 * y - 0.2, 4.2], 1.3, 0.75), 0.4));
    }
    for s in [-1.0, 1.0] {
        let [hip, knee, ankle] = [HIP, KNEE, ANKLE].map(|q| at.at(mirror(q, s)));
        o.push(add(Cone(hip, knee, 1.55, 1.25), 0.5));
        o.push(add(Cone(knee, knee.lerp(ankle, 0.3), 1.25, 1.15), 0.2));
        o.push(add(Cone(knee, ankle, 0.95, 0.8), 0.2));
        let along = (ankle - knee).unit();
        o.push(add(Ring(knee.lerp(ankle, 0.38), along, 0.95, cfg.pick(0.32, 0.42)), 0.06)); // band of the breeches
        for t in cfg.choose(vec![0.55, 0.7, 0.85], vec![0.58, 0.82]) {
            o.push(add(Ring(knee.lerp(ankle, t), along, 0.86, cfg.pick(0.2, 0.28)), 0.05));
        }
        clog(o, at, cfg, s);
    }
    // patch on the right knee, with stitches
    let k = Local::new(at.at(mirror(KNEE, -1.0)), rot(0.0, 0.0, -8.0), 1.0);
    o.push(add(k.cuboid([0.0, -0.95, -0.1], [0.62, 0.42, 0.62], 0.12), 0.04));
    for (x, z) in cfg.choose(vec![(-0.6, -0.4), (-0.6, 0.2), (0.6, -0.4), (0.6, 0.2)], vec![]) {
        o.push(sub(k.cone([x - 0.25, -1.4, z], [x + 0.25, -1.4, z], 0.1, 0.1), 0.02));
    }
}

/// Wooden shoe with an upturned point.
fn clog(o: &mut Vec<Op>, at: &Local, cfg: &Cfg, s: f64) {
    let l = Local::new(at.at(mirror(ANKLE, s)).perp(UP) + UP * (at.c[2] + 0.4), rot(0.0, 0.0, 10.0 * s), 1.0);
    o.push(add(l.ell([0.0, 0.1, 0.75], [1.1, 1.2, 0.95]), 0.15));
    o.push(add(l.ell([0.0, -1.4, 0.65], [1.15, 1.75, 0.85]), 0.3));
    o.push(add(l.vine(&[[0.0, -2.2, 0.6], [0.0, -3.0, 0.8], [0.0, -3.3, 1.5]], &[0.72, 0.58, cfg.pick(0.34, 0.48)]), 0.2));
    o.push(add(l.cuboid([0.0, 0.4, 0.1], [0.85, 0.6, 0.4], 0.1), 0.06));
    o.push(add(Ring(l.p(0.0, 0.05, 1.45), l.dir(0.0, -0.3, 1.0), 0.9, cfg.pick(0.3, 0.42)), 0.06));
}

/// The sorry grin, the big nose and the eyes that go to the calf.
fn face(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = head_frame(at);
    o.push(add(l.ell([0.0, 0.0, 0.0], [2.5, 2.4, 2.5]), 0.3));
    o.push(add(l.ell([0.0, -1.3, -1.75], [1.85, 1.25, 1.15]), 0.4));
    // teeth, clenched
    o.push(sub(l.ell([0.0, -2.75, -1.85], [1.15, 0.62, 0.44]), 0.06));
    o.push(add(l.cuboid([0.0, -2.05, -1.85], [0.98, 0.34, 0.42], 0.08), 0.04));
    let r = cfg.pick(0.08, 0.13);
    o.push(sub(l.cone([-1.0, -2.42, -1.85], [1.0, -2.42, -1.85], r, r), 0.02));
    for x in cfg.choose(vec![-0.66, -0.22, 0.22, 0.66], vec![-0.45, 0.45]) {
        o.push(sub(l.cone([x, -2.42, -2.3], [x, -2.42, -1.4], r, r), 0.02));
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([1.45 * s, -1.85, -0.6], [0.8, 0.65, 0.58]), 0.25));
        o.extend(eye(cfg, &l, [0.95 * s, -1.9, 0.35], 0.7, [0.7, -1.0, 0.0], [0.42, 0.48]));
        // brows, high in the middle
        let b = cfg.pick(0.32, 0.45);
        o.push(add(l.vine(&[[0.4 * s, -2.55, 1.4], [1.15 * s, -2.4, 1.25], [2.1 * s, -1.75, 0.65]], &[b, 1.25 * b, b]), 0.08));
        // moustache
        let m = [[0.15 * s, -2.75, -1.0], [1.3 * s, -2.5, -1.1], [2.3 * s, -1.75, -1.55], [2.9 * s, -1.3, -1.35]];
        o.push(add(l.vine(&m, &[0.36, 0.46, 0.38, cfg.pick(0.24, 0.44)]), 0.08));
        // ears, pushed out by the cap
        o.push(add(l.vine(&[[2.1 * s, 0.0, 0.0], [2.9 * s, 0.3, 0.3], [3.5 * s, 0.6, 1.0]], &[0.6, 0.72, cfg.pick(0.34, 0.48)]), 0.15));
        o.push(sub(l.vine(&[[2.7 * s, -0.4, 0.15], [3.1 * s, -0.2, 0.6]], &[0.28, 0.2]), 0.08));
        // hair under the cap
        for (y, z) in [(0.7, -0.4), (1.5, -0.7)] {
            o.push(add(l.vine(&[[2.0 * s, y, 0.8], [2.45 * s, y, z], [2.3 * s, y + 0.2, z - 1.5]], &[0.6, 0.65, cfg.pick(0.3, 0.45)]), 0.15));
        }
    }
    o.push(add(l.ell([0.0, -2.95, -0.35], [0.76, 0.82, 0.7]), 0.12));
}

/// Tall knitted cap, bent over at the top, with a pompom.
fn cap(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = head_frame(at);
    let line = [[0.0, 0.25, 1.7], [0.0, 0.6, 3.6], [0.2, 1.1, 5.7], [1.2, 1.4, 7.6], [2.7, 1.2, 8.0], [3.7, 0.8, 7.0]];
    let cone = l.vine(&line, &[2.2, 1.85, 1.4, 0.98, 0.72, 0.5]);
    o.push(add(hide(cone, 1.4, 0.12, SEED + 3), 0.1));
    // folds where it bends
    let f = cfg.pick(0.15, 0.22);
    for (z, x) in [(4.4, -0.3), (5.5, 0.1)] {
        o.push(sub(l.vine(&[[x - 1.5, -0.4, z + 0.2], [x, -0.95, z - 0.2], [x + 1.5, -0.2, z + 0.25]], &[f]), 0.1));
    }
    o.push(add(Ring(l.p(0.0, 0.1, 1.75), l.dir(0.0, 0.12, 1.0), 2.0, 0.62), 0.05));
    let n = cfg.choose(22, 14);
    for i in 0..n {
        // ribs of the band
        let (s, c) = (std::f64::consts::TAU * i as f64 / n as f64).sin_cos();
        o.push(sub(l.cone([2.66 * s, 0.1 - 2.66 * c, 1.1], [2.66 * s, 0.1 - 2.66 * c, 2.4], cfg.pick(0.11, 0.17), cfg.pick(0.11, 0.17)), 0.04));
    }
    o.push(add(hide(l.sphere([4.0, 0.7, 6.1], 0.95), 0.5, 0.15, SEED + 4), 0.05));
}

/// Beard, from the jaw down behind the bowl.
fn beard(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let n = cfg.choose(9, 7);
    for i in 0..n {
        let u = -1.0 + 2.0 * i as f64 / (n - 1) as f64;
        let w = u * u;
        let odd = 0.6 * f64::from(i as u8 % 2);
        let line = [
            [1.9 * u - 0.3, -3.9 + 1.3 * w, 11.7 + 1.5 * w],
            [2.5 * u - 0.2, -4.3 + 1.4 * w, 10.6 + 0.8 * w],
            [2.4 * u, -4.4 + 1.3 * w, 9.4 + 0.7 * w + 0.5 * odd],
            [1.8 * u, -4.4 + 1.0 * w, 8.2 + 0.9 * w + odd],
        ];
        o.push(add(at.vine(&line, &[0.8, 0.82, 0.7, cfg.pick(0.32, 0.48)]), 0.13));
    }
}

/// The bowl, scraped out to the bottom, where the butter lay.
fn bowl(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = bowl_frame(at);
    o.push(add(l.ell([0.0, 0.0, 0.0], [2.75, 2.75, 2.3]), 0.05));
    o.push(add(Ring(l.p(0.0, 0.0, 0.2), l.dir(0.0, 0.0, 1.0), 2.55, cfg.pick(0.36, 0.45)), 0.08));
    let wall = cfg.pick(0.5, 0.7);
    // clears the opening as well as the inside
    o.push(sub(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, 2.3], 2.8 - wall, 2.8 - wall, 0.1), 0.05));
    o.push(sub(l.disc([0.0, 0.0, 0.55], [0.0, 0.0, 2.3], 3.1, 3.1, 0.05), 0.05));
    o.push(sub(l.ell([0.0, 0.0, 0.3], [2.75 - wall, 2.75 - wall, 1.75]), 0.05));
    let mut g = Rng::new(SEED + 5);
    for i in 0..9 {
        // what is left of the porridge sticks to the side
        let (s, c) = (std::f64::consts::TAU * i as f64 / 9.0).sin_cos();
        let r = g.uniform(0.45, 0.75);
        o.push(add(l.ell([1.75 * s, 1.75 * c, -0.75], [r, r, 0.45]), 0.2));
    }
}

/// Both arms: one hand on the bowl, the other round the handle of the spoon.
fn arms(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let b = bowl_frame(at);
    let holds = b.p(2.95, 0.2, -0.5);
    for (s, target, pole) in [(1.0, holds, v(1.0, 0.4, -0.3)), (-1.0, at.at(FIST), v(-0.4, 0.3, -1.0))] {
        let sh = at.at(mirror(SHOULDER, s));
        let (e, w) = two_bone(sh, target, ARM[0], ARM[1], pole);
        o.push(add(Cone(sh, e, 1.35, 1.1), 0.5));
        o.push(add(Cone(e, e.lerp(w, 0.62), 1.1, 0.98), 0.25));
        o.push(add(Cone(e.lerp(w, 0.5), w, 0.65, 0.62), 0.1));
        o.push(add(Ring(e.lerp(w, 0.62), (w - e).unit(), 0.75, cfg.pick(0.38, 0.45)), 0.06)); // cuff
    }
    let r = cfg.pick(0.4, 0.52);
    // left: fingers under the bowl, thumb over its rim
    o.push(add(b.ell([2.9, 0.1, -0.45], [0.6, 1.1, 0.85]), 0.15));
    for y in cfg.choose(vec![-1.1, -0.4, 0.3, 1.0], vec![-1.0, 0.0, 1.0]) {
        o.push(add(b.vine(&[[3.0, y, -0.5], [2.75, y, -1.2], [2.1, y, -1.75]], &[r, r, 0.9 * r]), 0.06));
    }
    o.push(add(b.vine(&[[2.95, 0.7, -0.1], [2.7, 0.5, 0.65], [2.05, 0.3, 0.4]], &[1.1 * r, 1.1 * r, r]), 0.06));
    // right: fist
    let c = at.at(FIST);
    let d = (at.at(SPOON) - c).unit();
    o.push(add(Ellipsoid(c + v(0.35, 0.35, -0.1), v(0.9, 0.9, 1.05), basis(d, UP)), 0.15));
    for t in cfg.choose(vec![-0.95, -0.32, 0.32, 0.95], vec![-0.85, 0.0, 0.85]) {
        o.push(add(Ring(c + d * t, d, 0.62, cfg.pick(0.37, 0.46)), 0.05));
    }
}

/// The wooden spoon with the lump of butter, which drips.
fn spoon(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = spoon_frame(at);
    let (c, e) = (at.at(FIST), at.at(SPOON));
    let d = (e - c).unit();
    let r = cfg.pick(0.42, 0.55);
    o.push(add(Cone(c - d * 1.9, e - d * 0.7 - UP * 0.1, 1.1 * r, r), 0.05));
    o.push(add(l.ell([0.0, 0.0, 0.0], [1.95, 1.55, 0.85]), 0.25));
    o.push(sub(l.ell([0.0, 0.0, 0.85], [1.65, 1.25, 0.75]), 0.08));
    o.push(add(l.cuboid_r([0.0, 0.0, 0.85], [1.0, 0.85, 0.85], 0.22, rot(0.0, 0.0, 24.0)), 0.08));
    // the cut of the butter knife over the top
    o.push(sub(l.cone([-0.9, -0.5, 1.8], [0.9, 0.4, 1.8], cfg.pick(0.2, 0.26), cfg.pick(0.2, 0.26)), 0.1));
    for (x, y) in [(-1.2, 0.3), (0.2, 1.0), (1.15, -0.35)] {
        o.push(add(l.sphere([x, y, 0.45], 0.42), 0.12)); // porridge
    }
    let t = cfg.pick(0.36, 0.48);
    o.push(add(l.vine(&[[-0.2, -0.9, 0.6], [-0.25, -1.5, 0.35], [-0.25, -1.7, -0.6], [-0.25, -1.75, -1.4]], &[t, t, 0.9 * t, 1.25 * t]), 0.1));
}

/// The calf, lying on its folded legs with a bell round its neck.
fn calf(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let body = at.ell([-0.4, 5.1, 3.6], [6.5, 3.4, 3.3]);
    o.push(add(hide(body, 2.2, 0.15, SEED + 6), 0.2));
    o.push(add(at.ell([-4.7, 4.6, 3.3], [2.5, 2.9, 2.9]), 0.5));
    o.push(add(at.ell([4.2, 4.4, 4.0], [2.6, 2.9, 3.2]), 0.6));
    let hoof = |o: &mut Vec<Op>, a: V3, b: V3| {
        o.push(add(at.disc(a.0, b.0, 0.68, 0.82, 0.12), 0.06));
        let d = (b - a).unit();
        o.push(sub(at.cone((b - d * 0.2 + UP * 0.8).0, (b + d * 0.3 - UP * 0.8).0, cfg.pick(0.13, 0.2), cfg.pick(0.13, 0.2)), 0.04));
    };
    // forelegs, folded at the knee
    for (x, y) in [(5.6, 0.0), (7.8, 1.5)] {
        let (a, b, c) = (v(x - 0.6, y + 2.8, 2.6), v(x + 0.5, y - 0.7, 1.35), v(x - 1.3, y + 0.4, 0.95));
        o.push(add(at.cone(a.0, b.0, 1.35, 0.85), 0.35));
        o.push(add(at.cone(b.0, c.0, 0.8, 0.62), 0.1));
        hoof(o, c, c + v(-0.95, 0.5, -0.05));
    }
    // hind leg
    o.push(add(at.cone([-6.2, 3.0, 2.2], [-6.4, 1.3, 1.4], 1.5, 0.9), 0.4));
    o.push(add(at.cone([-6.4, 1.3, 1.3], [-4.6, 0.7, 0.95], 0.8, 0.62), 0.12));
    hoof(o, v(-4.6, 0.7, 0.95), v(-3.6, 0.35, 0.9));

    // tail, on end because of the bow
    let line = [[-6.0, 5.8, 4.6], [-7.4, 6.0, 5.9], BOW.0, [-6.9, 4.8, 9.8], [-6.0, 4.7, 11.0]];
    o.push(add(at.vine(&line, &[0.75, 0.6, 0.52, 0.8, cfg.pick(0.35, 0.5)]), 0.2));
    for (x, z) in [(-7.3, 11.3), (-6.5, 11.6)] {
        o.push(add(at.vine(&[[-7.0, 4.9, 9.2], [x - 0.1, 4.7, 10.2], [x, 4.6, z]], &[0.55, 0.6, cfg.pick(0.32, 0.46)]), 0.12));
    }
    let b = Local::new(at.at(BOW), rot(0.0, 8.0, 0.0), 1.0);
    for s in [-1.0, 1.0] {
        o.push(add(b.ell_r([1.45 * s, -0.35, 0.25], [1.4, 0.62, 1.0], rot(0.0, -14.0 * s, 0.0)), 0.05));
        o.push(sub(b.ell_r([1.7 * s, -0.95, 0.3], [0.75, 0.35, 0.5], rot(0.0, -14.0 * s, 0.0)), 0.08));
        o.push(add(b.vine(&[[0.2 * s, -0.5, -0.2], [0.8 * s, -0.75, -1.3], [1.3 * s, -0.6, -2.4]], &[0.42, 0.5, 0.52]), 0.06));
    }
    o.push(add(b.sphere([0.0, -0.4, 0.0], 0.78), 0.05));

    // neck, collar and bell
    let (n0, n1) = (at.p(4.9, 4.5, 5.0), at.p(7.0, 2.2, 11.6));
    o.push(add(Cone(n0, n1, 2.5, 1.5), 0.6));
    let axis = (n1 - n0).unit();
    let m = n0.lerp(n1, 0.5);
    o.push(add(Ring(m, axis, 2.02, cfg.pick(0.34, 0.45)), 0.05));
    let front = m + v(-0.1, -1.0, 0.0).perp(axis).unit() * 2.1;
    let g = Local::new(front, M3::ID, 1.0);
    o.push(add(g.disc([0.0, -0.25, 0.1], [0.0, -0.45, -1.7], 0.6, 1.0, 0.12), 0.06));
    o.push(add(Ring(g.p(0.0, -0.45, -1.6), UP, 0.9, cfg.pick(0.22, 0.3)), 0.04));
    o.push(add(g.sphere([0.0, -0.5, -1.85], 0.45), 0.04));
    calf_face(o, at, cfg);
}

/// Not impressed.
fn calf_face(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = calf_frame(at);
    o.push(add(l.ell([0.0, 0.0, 0.0], [1.75, 1.75, 1.65]), 0.4));
    o.push(add(l.cone([0.0, -0.8, -0.1], [0.0, -2.9, -0.55], 1.4, 1.1), 0.3));
    o.push(add(l.ell([0.0, -3.4, -0.6], [1.35, 1.0, 1.0]), 0.2));
    let r = cfg.pick(0.13, 0.2);
    o.push(sub(l.vine(&[[-1.35, -3.3, -1.05], [-0.8, -4.1, -1.0], [0.0, -4.38, -1.0], [0.8, -4.1, -1.0], [1.35, -3.3, -1.05]], &[r]), 0.04));
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell([0.58 * s, -4.25, -0.25], [0.26, 0.4, 0.24]), 0.05));
        o.extend(eye(cfg, &l, [1.2 * s, -1.2, 0.45], 0.66, [-0.7, -1.0, -0.2], [0.42, 0.45]));
        // upper lid, half shut
        o.push(add(l.ell_r([1.22 * s, -1.2, 0.98], [0.78, 0.8, 0.42], rot(0.0, 6.0 * s, 0.0)), 0.05));
        o.push(add(l.vine(&[[1.4 * s, 0.4, 0.5], [2.6 * s, 0.8, 0.4], [3.5 * s, 0.9, -0.3]], &[0.55, 0.95, cfg.pick(0.35, 0.5)]), 0.15));
        o.push(sub(l.vine(&[[2.1 * s, 0.0, 0.4], [2.7 * s, 0.05, 0.3], [3.2 * s, 0.3, -0.05]], &[0.25, 0.4, 0.2]), 0.08));
        o.push(add(l.cone([0.8 * s, 0.2, 1.2], [1.05 * s, 0.2, 2.2], 0.5, cfg.pick(0.34, 0.45)), 0.12)); // horn buds
    }
    for (x, y) in [(-0.5, -1.75), (0.05, -1.95), (0.55, -1.7)] {
        o.push(add(l.vine(&[[0.3 * x, 0.1, 1.6], [0.8 * x, -0.9, 1.85], [x, y, 1.2]], &[0.5, 0.45, cfg.pick(0.26, 0.42)]), 0.1));
    }
    // it has not stopped chewing
    let t = cfg.pick(0.26, 0.42);
    o.push(add(l.cone([0.7, -3.6, -1.0], [2.0, -4.9, -1.35], t, t), 0.03));
}

/// The cat under the spoon, one paw up, tongue out.
fn cat(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let (l, h) = cat_frames(at);
    o.extend(sitter(&l));
    o.push(add(Cone(l.p(0.0, -0.6, 7.4), h.c, 0.85, 0.8), 0.2));
    for s in [-1.0, 1.0] {
        paw(cfg, o, l.p(2.5 * s, -2.6, 0.5), l.dir(0.2 * s, -1.0, 0.0), 0.6, 0.0);
    }
    o.push(add(l.cone([1.0, -1.4, 5.4], [1.1, -2.4, 0.9], 1.05, 0.85), 0.15));
    paw(cfg, o, l.p(1.1, -2.6, 0.5), l.dir(0.0, -1.0, 0.0), 0.55, 0.0);
    o.push(add(l.vine(&[[-1.1, -1.2, 5.6], [-2.1, -2.7, 5.5], [-2.3, -3.5, 7.4]], &[1.05, 0.88, 0.95]), 0.15));
    o.push(add(l.sphere([-2.3, -3.6, 7.8], 1.15), 0.1));
    let t = cfg.pick(0.9, 1.05);
    o.push(add(l.vine(&[[0.0, 2.6, 0.9], [-2.6, 2.8, 0.8], [-4.2, 0.9, 0.8], [-4.2, -1.2, 1.1]], &[1.1, t, t, 0.95 * t]), 0.15));
    o.extend(cat_head(cfg, &h, 1.7));
    for s in [-1.0, 1.0] {
        o.extend(eye(cfg, &h, [0.88 * s, -1.4, 0.5], 0.68, [0.0, -1.0, 0.5], [0.5, 0.62]));
    }
    let r = cfg.pick(0.55, 0.85);
    o.push(add(h.vine(&[[0.0, -1.9, -1.3], [0.0, -2.6, -1.5], [0.0, -2.75, -2.1]], &[r, r, 0.9 * r]), 0.05));
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let at = Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0);
    let mut o = Vec::new();
    stable(&mut o, &at, cfg);
    calf(&mut o, &at, cfg);
    pail(&mut o, &at, cfg);
    body(&mut o, &at, cfg);
    beard(&mut o, &at, cfg);
    face(&mut o, &at, cfg);
    cap(&mut o, &at, cfg);
    bowl(&mut o, &at, cfg);
    spoon(&mut o, &at, cfg);
    arms(&mut o, &at, cfg);
    cat(&mut o, &at, cfg);
    // a mouse has got its share already
    let l = Local::new(at.at(MOUSE), rot(0.0, 0.0, -20.0), 1.15);
    o.extend(mouse(cfg, &l, &[[0.0, 0.7, 0.25], [0.9, 1.3, 0.2], [1.7, 0.8, 0.2]]));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.1, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::linspace;

    fn frame() -> Local {
        Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0)
    }

    /// Distance from p to the nearest of these added parts.
    fn near(o: &[Op], p: V3) -> f64 {
        o.iter().filter(|a| !a.cut).map(|a| a.prim.at(p)).fold(f64::INFINITY, f64::min)
    }

    /// Whether p is inside the figure, with what was cut out of it.
    fn inside(o: &[Op], p: V3) -> bool {
        o.iter().fold(false, |was, q| if q.prim.at(p) < 0.0 { !q.cut } else { was })
    }

    fn some(cfg: &Cfg, f: &[fn(&mut Vec<Op>, &Local, &Cfg)]) -> Vec<Op> {
        let mut o = Vec::new();
        f.iter().for_each(|f| f(&mut o, &frame(), cfg));
        o
    }

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    #[test]
    fn arms_reach_the_bowl_and_the_spoon() {
        let at = frame();
        for (s, q) in [(1.0, bowl_frame(&at).p(2.95, 0.2, -0.5)), (-1.0, at.at(FIST))] {
            assert!((at.at(mirror(SHOULDER, s)) - q).len() < 0.98 * (ARM[0] + ARM[1]));
        }
    }

    #[test]
    fn everything_stays_on_the_base() {
        // `finish` cuts off what is outside this radius
        let reach = DIAM / 2.0 - 0.15;
        let h = frame().c[2];
        for fdm in [false, true] {
            let o = parts(&Cfg { fdm, ..Cfg::default() });
            for z in linspace(h + 1.2, h + 24.0, 150) {
                for a in linspace(0.0, std::f64::consts::TAU, 240) {
                    let p = v(reach * a.cos(), reach * a.sin(), z);
                    assert!(near(&o, p) > 0.0, "fdm {fdm}: cut at {:.1?}", p - UP * h);
                }
            }
        }
    }

    #[test]
    fn nothing_covers_the_faces_and_the_bow() {
        // seen from the front and a little above
        let view = v(0.0, -0.94, 0.34).unit();
        let at = frame();
        let (l, k, h) = (head_frame(&at), calf_frame(&at), cat_frames(&at).1);
        for fdm in [false, true] {
            let o = parts(&Cfg { fdm, ..Cfg::default() });
            let points = [
                ("eye", l.p(-0.8, -2.62, 0.35)),
                ("eye", l.p(1.1, -2.62, 0.35)),
                ("teeth", l.p(0.0, -2.6, -1.95)),
                ("eye of the calf", k.p(-1.5, -1.95, 0.2)),
                ("nose of the calf", k.p(0.0, -4.5, -0.4)),
                ("eye of the cat", h.p(-0.88, -2.1, 0.5)),
                ("eye of the cat", h.p(0.88, -2.1, 0.5)),
                ("bow", at.at(BOW) + v(0.0, -1.3, 0.0)),
                ("bow", at.at(BOW) + v(-1.6, -1.1, 0.3)),
                ("bowl", bowl_frame(&at).p(0.0, 0.0, -0.4)),
            ];
            for (what, q) in points {
                for t in linspace(0.3, 16.0, 100) {
                    assert!(!inside(&o, q + view * t), "fdm {fdm}: {what} is covered {t:.1} mm before it");
                }
            }
        }
    }

    #[test]
    fn he_touches_neither_the_calf_s_head_nor_the_cat() {
        for fdm in [false, true] {
            let cfg = Cfg { fdm, ..Cfg::default() };
            let a = some(&cfg, &[face, cap, spoon, arms]);
            let b = some(&cfg, &[calf_face, cat]);
            for x in linspace(-11.0, 11.0, 56) {
                for y in linspace(-9.0, 5.0, 36) {
                    for z in linspace(5.0, 21.0, 41) {
                        let p = v(x, y, z);
                        assert!(near(&a, p).max(near(&b, p)) > 0.2, "fdm {fdm}: contact at {p:.1?}");
                    }
                }
            }
        }
    }

    #[test]
    fn mouth_and_bowl_are_open_and_the_butter_is_on_the_spoon() {
        let at = frame();
        let (l, b, s) = (head_frame(&at), bowl_frame(&at), spoon_frame(&at));
        for fdm in [false, true] {
            let o = parts(&Cfg { fdm, ..Cfg::default() });
            assert!(!inside(&o, l.p(0.0, -2.55, -1.95)) && inside(&o, l.p(0.2, -2.2, -2.0)), "fdm {fdm}: teeth");
            assert!(!inside(&o, b.p(0.0, 0.0, -0.8)) && !inside(&o, b.p(0.0, 1.5, 0.3)), "fdm {fdm}: bowl is full");
            assert!(inside(&o, b.p(0.0, 0.0, -1.9)), "fdm {fdm}: bowl has no bottom");
            // butter, and no gap between it and the spoon
            for z in linspace(-0.6, 1.4, 21) {
                assert!(inside(&o, s.p(0.0, 0.0, z)), "fdm {fdm}: hole at {z:.1}");
            }
        }
    }

    #[test]
    fn the_cap_is_the_top() {
        let o = parts(&Cfg::default());
        let h = frame().c[2];
        assert!(o.iter().filter(|q| !q.cut && q.prim.bbox().1[2] > h + 21.0).count() <= 2);
        let o = some(&Cfg::default(), &[cap]);
        let mut top: f64 = 0.0;
        for x in linspace(-3.0, 6.0, 61) {
            for y in linspace(-5.0, 3.0, 55) {
                for z in linspace(22.0, 24.0, 41) {
                    if inside(&o, v(x, y, z + h)) {
                        top = top.max(z);
                    }
                }
            }
        }
        assert!((top - TOP).abs() < 0.1, "{top:.2}");
    }
}
