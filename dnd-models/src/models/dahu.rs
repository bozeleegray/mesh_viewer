//! Dahu (#2761), Medium, 25 mm base: the mountain goat of the French and Swiss Alps whose legs are shorter on one side. It stands level
//! on a steep slope and can walk round its mountain one way only. The hunter calls from behind; it turns round, its long legs are
//! uphill, and it rolls down into the sack.
//! This time a marmot on the crest called from behind, and the one who turned round was the hunter. The hunter sticks head first in
//! the sack at the foot of the slope; the dahu above wears the hunter's hat, chews an edelweiss and looks down at the boots.
//! The dahu faces -y. The mountain rises toward -x, so its left legs (x > 0) are the long ones.
use crate::bases::base_dims;
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::deer;
use crate::kits::legends::{eye, floor, fur, hat, hide, soil};
use crate::kits::limbs::limb;
use crate::kits::place::{facing, Local};
use crate::kits::sculpt::{boulder, finish, lerp, spline, step};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Func, Op, Ring};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;
use std::sync::Arc;

const DIAM: f64 = 25.0;
const SEED: u64 = 2761;
/// The parts of the deer kit are laid out at the size of an elk; this is the scale of the trunk and legs, and that of the head.
const S: f64 = 0.6;
const HEAD_S: f64 = 0.72;
/// The backbone is over this x.
const SPINE: f64 = -1.65;
/// Soles of the hooves over the base top: front and hind, right (uphill) and left (downhill).
const SOLES: [[V3; 2]; 2] = [[v(-4.3, -4.4, 9.8), v(1.0, -4.0, 3.8)], [v(-4.3, 4.6, 9.8), v(1.0, 5.0, 3.8)]];
/// Middle of the skull, and where the muzzle points.
const HEAD: V3 = v(-0.9, -6.6, 25.6);
const FORWARD: V3 = v(0.70, -0.55, -0.42);
/// Where the marmot sits, and the middle of the sack on the ground.
const MARMOT: V3 = v(-8.0, -1.1, 8.0);
const SACK: V3 = v(7.0, -4.9, 0.0);
/// The belly of the sack: height of its middle, and its radii.
const BELLY: (f64, V3) = (3.0, v(3.15, 3.0, 3.5));
/// Line of the left horn in the frame of the head, hooked back like a chamois's.
const HORN: [V3; 5] = [v(0.8, -0.2, 1.0), v(1.7, -0.2, 3.2), v(2.1, 0.1, 5.4), v(2.2, 1.3, 6.5), v(2.2, 2.4, 5.6)];

/// Origin on the top of the base.
fn frame() -> Local {
    Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0)
}

fn head_frame(at: &Local) -> Local {
    Local::new(at.at(HEAD), facing(FORWARD, UP), HEAD_S)
}

fn marmot_frame(at: &Local) -> Local {
    Local::new(at.at(MARMOT), facing(v(0.45, -0.9, 0.0), UP), 1.0)
}

/// Height of the mountain over (x, y): ledges of rock, level under the hooves and the marmot. Below 0 beyond its foot.
fn mountain(cfg: &Cfg) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let (big, small) = (Noise3::new(2.8, SEED), Noise3::new(0.9, SEED + 1));
    let rough = cfg.pick(0.16, 0.1);
    let edge = base_dims(DIAM).2 - 0.3;
    move |x, y| {
        let slope = SOLES[0][1][2] + 1.15 * (1.0 - x);
        let raw = slope.min(2.2 * (edge - x.hypot(y)));
        // layers of rock that tilt a little
        let t = (raw + 0.6 * big.at(v(x, y, 0.0)) + 0.12 * y) / 1.7;
        let layer = 1.7 * (t.floor() + step(0.3, 0.9, t - t.floor())) - 0.12 * y;
        let mut h = lerp(raw, layer, 0.65 * step(0.3, 2.0, raw)) + rough * small.at(v(x, y, 5.0));
        for (q, r) in SOLES.iter().flatten().map(|q| (*q, 1.0)).chain([(MARMOT, 1.4)]) {
            h = lerp(q[2], h, step(r, r + 0.9, (x - q[0]).hypot(y - q[1])));
        }
        h
    }
}

fn rock(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let h = mountain(cfg);
    let c = at.c[2];
    let r = base_dims(DIAM).2;
    o.push(add(Func(move |p: V3| 0.35 * (p[2] - c - h(p[0], p[1])), v(-r, -r, c - 0.5), v(6.5, r, c + 14.5)), 0.2));
    // stones that came down with the hunter
    let mut rng = Rng::new(SEED + 2);
    for (x, y, s) in [(3.4, -8.6, 1.3), (5.0, -9.6, 0.85), (6.6, 1.2, 1.1), (3.9, 8.8, 1.4)] {
        o.push(add(boulder(at.p(x, y, 0.7), v(1.0, 0.85, 0.8) * s, &mut rng, 14), 0.08));
    }
}

/// Edelweiss: stem from `root`, the flower at `c` facing `n`.
fn edelweiss(o: &mut Vec<Op>, cfg: &Cfg, root: V3, c: V3, n: V3) {
    let stem = cfg.r_haft(0.42);
    o.push(add(Cone(root, c, stem, stem), 0.08));
    let l = Local::new(c, facing(n, if n[2].abs() > 0.8 { v(0.0, 1.0, 0.0) } else { UP }), 1.0);
    let petals = cfg.choose(7, 5);
    for i in 0..petals {
        let (s, k) = (TAU * f64::from(i) / f64::from(petals)).sin_cos();
        let long = if i % 2 == 0 { 1.35 } else { 1.1 };
        o.push(add(l.cone([0.25 * k, 0.0, 0.25 * s], [long * k, -0.2, long * s], cfg.pick(0.42, 0.5), cfg.pick(0.32, 0.5)), 0.05));
    }
    o.push(add(l.sphere([0.0, -0.3, 0.0], 0.5), 0.03));
}

/// Joints of a leg from the shoulder or hip to the fetlock. side: 0 right and short, 1 left and long.
fn leg(front: bool, side: usize) -> [V3; 4] {
    let sole = SOLES[usize::from(!front)][side];
    let x = |out: f64| SPINE + if side == 1 { out } else { -out };
    let down = |z: f64, t: f64| lerp(z, sole[2], t);
    if front {
        [v(x(1.3), -3.6, 17.0), v(x(1.7), -2.9, 14.8), v(x(2.3), sole[1] - 0.1, down(14.8, 0.48)), sole + v(0.0, 0.3, 1.2)]
    } else {
        [v(x(1.2), 4.6, 17.2), v(x(1.8), 3.2, 14.9), v(x(2.4), sole[1] + 0.9, down(14.9, 0.45)), sole + v(0.0, 0.45, 1.2)]
    }
}

fn dahu(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = head_frame(at);
    let q = |x: f64, y: f64, z: f64| at.p(SPINE + x, y, z);
    let ctrl = [q(0.0, 6.7, 16.8), q(0.0, 5.7, 17.4), q(0.0, 3.4, 17.6), q(0.0, 0.5, 17.0), q(0.0, -2.3, 17.2), q(0.0, -4.0, 18.0),
        q(0.1, -4.9, 20.3), q(0.3, -5.6, 22.5), q(0.55, -6.1, 24.4), q(0.7, -6.3, 25.3)];
    const WIDE: [(f64, f64); 10] = [(1.6, 2.1), (2.9, 3.3), (3.7, 4.2), (4.4, 4.9), (3.9, 4.7), (3.0, 4.1), (2.3, 3.0), (2.0, 2.5), (1.9, 2.1), (1.8, 1.8)];
    let mut body = deer::torso(&ctrl, &WIDE, S);
    let mut limbs = vec![(ctrl[8], ctrl[5]), (ctrl[4], ctrl[1])];
    let mut hooves = Vec::new();
    for front in [true, false] {
        for side in [0, 1] {
            let joints = leg(front, side).map(|p| at.at(p));
            let sx = if side == 1 { 1.0 } else { -1.0 };
            body.extend(deer::leg(&joints, front, sx, 8.0, S));
            let [a, b, c, d] = joints;
            // sturdier than a deer's
            body.push(add(limb(&[b, c, d], &[1.0, 0.76, cfg.r_haft(0.62)], 7), 0.2));
            limbs.push((a, b.lerp(c, 0.4)));
            hooves.extend(deer::hoof(cfg, at.at(SOLES[usize::from(!front)][side]) - UP * 0.15, v(0.0, -1.0, 0.0), UP, d, 0.78));
        }
    }
    // short cocked tail
    body.push(add(Cone(q(0.0, 6.3, 17.6), q(0.0, 7.9, 19.2), 0.85, cfg.pick(0.45, 0.55)), 0.3));
    let skull = l.c;
    let tufts = fur(cfg, &body, &limbs, 1.5, (0.42, 1.5), SEED + 10, move |p| (p - skull).len() > 2.7);

    // short hair over all of it
    let hair = Arc::new(Noise3::new(0.75, SEED + 3));
    let deep = cfg.pick(0.1, 0.05);
    o.extend(body.into_iter().map(|b| {
        let hair = Arc::clone(&hair);
        add(Displace(b.prim, move |p: V3| deep * hair.at(v(p[0], p[1], 0.45 * p[2])), deep), b.k)
    }));
    o.extend(tufts);
    o.extend(hooves);
    face(o, &l, cfg);
}

fn face(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    o.extend(deer::head(l, [[0.0, -0.8, -0.95], [0.0, -5.2, -1.15], [0.0, -5.6, -1.15]]));
    let line = cfg.pick(0.17, 0.24) / l.s;
    let thin = cfg.pick(0.34, 0.5) / l.s;
    for s in [-1.0, 1.0] {
        // a smile that runs far back
        o.push(sub(l.vine(&[[0.35 * s, -7.0, -0.7], [0.85 * s, -5.9, -0.8], [1.1 * s, -4.3, -0.75], [1.4 * s, -3.2, -0.2]], &[line]), 0.04));
        o.push(sub(l.ell([0.6 * s, -6.8, 0.35], [0.3, 0.42, 0.3]), 0.05));
        // the pupils of a goat lie flat
        o.extend(eye(cfg, l, [1.05 * s, -1.75, 0.75], 0.75, [0.5 * s, -0.6, -0.5], [0.5, 0.28]));
        // ears, pressed down by the hat
        o.push(add(l.vine(&[[1.2 * s, 0.6, 0.5], [2.6 * s, 0.8, 0.5], [4.2 * s, 0.9, -0.3]], &[0.7, 0.95, thin]), 0.2));
        o.push(sub(l.vine(&[[2.0 * s, -0.15, 0.45], [2.8 * s, -0.05, 0.4], [3.6 * s, 0.3, 0.0]], &[0.35, 0.42, 0.2]), 0.08));
    }
    // goatee
    for (x, y, z) in [(-0.4, -4.9, -3.4), (0.05, -5.3, -4.1), (0.45, -4.7, -3.2)] {
        o.push(add(l.cone([0.5 * x, -5.1, -1.3], [x, y, z], 0.62, thin), 0.12));
    }
    // the hunter's hat; the horns come out through its brim
    let h = Local::new(l.p(0.0, 0.3, 1.7), l.r * rot(-8.0, 5.0, 0.0), l.s);
    o.extend(hat(cfg, &h, 3.0));
    o.push(add(Ring(h.p(0.0, 0.0, 0.55), h.dir(0.0, 0.0, 1.0), 1.75 * h.s, cfg.pick(0.32, 0.45)), 0.05));
    // its feather, on the side of the viewer
    o.push(add(h.cone([-1.5, -0.4, 0.5], [-1.9, 1.6, 2.4], thin * 1.15, thin * 1.15), 0.06));
    o.push(add(h.ell_r([-1.95, 1.9, 2.7], [thin, 0.75, 1.7], rot(-45.0, 0.0, 0.0)), 0.06));
    let radii = [0.62, 0.58, 0.5, 0.45, 0.36].map(|r| cfg.r_feature(r) / l.s);
    for s in [-1.0, 1.0] {
        o.push(add(l.vine(&HORN.map(|q| [s * q[0], q[1], q[2]]), &radii), 0.08));
        if !cfg.fdm {
            for t in [0.25, 0.45, 0.65] {
                let (a, b) = (HORN[1], HORN[2]);
                let q = a.lerp(b, t);
                o.push(add(Ring(l.p(s * q[0], q[1], q[2]), l.dir(s * (b - a)[0], (b - a)[1], (b - a)[2]), 0.52, 0.16), 0.04));
            }
        }
    }
    // an edelweiss out of the corner of its mouth
    edelweiss(o, cfg, l.p(-0.4, -5.9, -0.75), l.p(-3.3, -6.8, -0.5), l.dir(-0.75, -0.65, 0.2));
}

/// It sits on the crest and calls, both paws at its mouth.
fn marmot(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let m = marmot_frame(at);
    o.push(add(hide(m.ell([0.0, 0.1, 1.7], [1.6, 1.45, 2.1]), 0.7, cfg.pick(0.12, 0.07), SEED + 20), 0.1));
    o.push(add(hide(m.ell([0.0, -0.2, 4.1], [1.2, 1.25, 1.15]), 0.7, cfg.pick(0.08, 0.05), SEED + 21), 0.35));
    o.push(add(m.ell([0.0, -1.15, 3.95], [0.72, 0.7, 0.6]), 0.15));
    o.push(sub(m.ell([0.0, -1.95, 3.7], [0.4, 0.5, 0.42]), 0.05));
    o.push(add(m.sphere([0.0, -1.75, 4.35], cfg.pick(0.28, 0.36)), 0.04));
    o.push(add(m.vine(&[[0.0, 1.0, 0.7], [0.5, 1.9, 0.5], [1.3, 2.3, 0.6]], &[0.75, 0.75, 0.55]), 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(m.sphere([0.95 * s, 0.1, 5.0], 0.42), 0.08));
        o.push(add(m.sphere([0.62 * s, -1.05, 4.65], cfg.pick(0.27, 0.36)), 0.03));
        o.push(add(m.ell([0.85 * s, -1.3, 0.35], [0.6, 1.0, 0.45]), 0.1));
        o.push(add(m.cone([1.15 * s, -0.4, 2.7], [1.5 * s, -1.4, 2.7], 0.6, 0.5), 0.15));
        o.push(add(m.cone([1.5 * s, -1.4, 2.7], [0.85 * s, -1.75, 3.6], 0.5, 0.48), 0.1));
    }
}

/// Point on the front of the sack, dx beside its middle.
fn on_sack(at: &Local, dx: f64, z: f64) -> V3 {
    let (c, r) = BELLY;
    let y = r[1] * (1.0 - (dx / r[0]).powi(2) - ((z - c) / r[2]).powi(2)).max(0.0).sqrt();
    at.p(SACK[0] + dx, SACK[1] - y, z)
}

/// "DAHU" on the sack: strokes of each letter in a box 0.8 wide and 1 high.
fn letters(o: &mut Vec<Op>, at: &Local) {
    let word: [&[&[[f64; 2]]]; 4] = [
        &[&[[0.0, 0.0], [0.0, 1.0], [0.45, 0.95], [0.75, 0.5], [0.45, 0.05], [0.0, 0.0]]],
        &[&[[0.0, 0.0], [0.38, 1.0], [0.76, 0.0]], &[[0.2, 0.36], [0.56, 0.36]]],
        &[&[[0.0, 0.0], [0.0, 1.0]], &[[0.75, 0.0], [0.75, 1.0]], &[[0.0, 0.5], [0.75, 0.5]]],
        &[&[[0.0, 1.0], [0.0, 0.3], [0.38, 0.0], [0.75, 0.3], [0.75, 1.0]]],
    ];
    for (i, letter) in word.iter().enumerate() {
        for stroke in *letter {
            for w in stroke.windows(2) {
                let [a, b] = [w[0], w[1]].map(|q| on_sack(at, -2.3 + 1.24 * i as f64 + 1.1 * q[0], 2.2 + 1.8 * q[1]));
                o.push(add(Cone(a, b, 0.21, 0.21), 0.02));
            }
        }
    }
}

/// Boot with hobnails: the ankle at the origin of l, toes along -y, the sole toward -z.
fn boot(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    o.push(add(l.disc([0.0, 0.1, 1.7], [0.0, 0.1, -0.5], 1.0, 0.95, 0.2), 0.1));
    o.push(add(l.cone([0.0, 0.0, -0.4], [0.0, -1.7, -0.65], 0.95, 0.8), 0.15));
    o.push(add(l.cuboid([0.0, -0.75, -1.3], [0.92, 1.85, 0.28], 0.15), 0.04));
    o.push(add(l.cuboid([0.0, 0.55, -1.65], [0.88, 0.6, 0.3], 0.1), 0.03));
    o.push(add(Ring(l.p(0.0, 0.1, 1.75), l.dir(0.0, 0.0, 1.0), 0.95, cfg.pick(0.38, 0.5)), 0.06)); // rolled sock
    let r = cfg.pick(0.24, 0.32);
    for (x, y) in [(-0.5, -0.6), (0.5, -0.6), (-0.5, -1.4), (0.5, -1.4), (0.0, -2.1)] {
        o.push(add(l.sphere([x, y, -1.58], r), 0.02));
    }
    if !cfg.fdm {
        for t in [0.0, 0.5, 1.0] {
            let (y, z) = (-0.95 - 0.6 * t, 0.35 - 0.45 * t);
            o.push(add(l.cone([-0.45, y, z], [0.45, y, z], 0.17, 0.17), 0.03));
        }
    }
}

/// Hip, knee, ankle and direction of the toes. The ankles are above the knees.
fn hunter_leg(left: bool) -> ([V3; 3], V3) {
    if left {
        ([v(6.2, -5.0, 6.7), v(5.6, -5.6, 10.4), v(5.3, -4.4, 13.7)], v(-0.25, -1.0, 0.3))
    } else {
        ([v(7.9, -5.0, 6.7), v(8.7, -5.7, 10.1), v(8.4, -3.2, 12.2)], v(0.15, -0.35, 1.0))
    }
}

fn boot_frame(at: &Local, left: bool) -> Local {
    let ([_, knee, ankle], toes) = hunter_leg(left);
    Local::new(at.at(ankle), facing(toes, knee - ankle), 0.92)
}

fn hunter(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let (x, y) = (SACK[0], SACK[1]);
    let c = at.at(SACK);
    let folds = move |p: V3| {
        let a = (p[0] - c[0]).atan2(c[1] - p[1]);
        // none where the letters are
        let z = p[2] - c[2];
        0.16 * (9.0 * a).sin() * step(4.2, 6.2, z).max(step(0.9, 1.6, a.abs()))
    };
    let (z, r) = BELLY;
    o.push(add(Displace(at.ell([x, y, z], [r[0], r[1], r[2]]), folds, 0.16), 0.1));
    o.push(add(Displace(at.disc([x, y, 4.6], [x, y, 7.3], 2.5, 2.75, 0.2), folds, 0.16), 0.5));
    o.push(sub(at.ell([x, y, 7.9], [2.25, 2.25, 1.6]), 0.1));
    let sag = move |p: V3| 0.2 * (4.0 * (p[0] - c[0]).atan2(p[1] - c[1])).sin();
    o.push(add(Displace(Ring(at.p(x, y, 7.2), UP, 2.6, 0.45), sag, 0.2), 0.1));
    if !cfg.fdm {
        letters(o, at);
    }
    // the seat of the breeches with a patch, and the legs
    o.push(add(at.ell([x, y, 6.9], [2.25, 1.85, 1.75]), 0.1));
    o.push(add(at.cuboid_r([x + 0.6, y + 1.35, 7.4], [0.75, 0.5, 0.75], 0.15, rot(28.0, 0.0, 0.0)), 0.04));
    for left in [true, false] {
        let ([h, k, a], _) = hunter_leg(left);
        let [h, k, a] = [h, k, a].map(|q| at.at(q));
        o.push(add(Cone(h, k, 1.6, 1.4), 0.3));
        o.push(add(Ring(k + (a - k).unit() * 0.75, a - k, 1.05, cfg.pick(0.38, 0.5)), 0.08)); // cuff
        let n = (a - k).unit();
        let ribs = move |p: V3| 0.07 * (5.5 * (p - k).dot(n)).sin();
        o.push(add(Displace(Cone(k, a, 1.05, 0.85), ribs, 0.07), 0.1));
        boot(o, &boot_frame(at, left), cfg);
    }
    // a hand on the rim: only the fingers are out
    let fingers: &[f64] = cfg.choose(&[-0.9, -0.3, 0.3, 0.9], &[-0.65, 0.65]);
    for d in fingers {
        let a = 0.95 + d / 2.7;
        let (s, k) = a.sin_cos();
        let q = |r: f64, z: f64| [x + r * s, y - r * k, z];
        o.push(add(at.vine(&[q(2.1, 7.4), q(2.7, 7.9), q(3.15, 7.3), q(3.05, 6.4)], &[cfg.pick(0.36, 0.5)]), 0.06));
    }
    // the walking stick lies behind the sack
    let w = cfg.r_haft(0.5);
    o.push(add(at.vine(&[[9.8, 0.2, 0.7], [7.4, 4.0, 0.75], [5.6, 6.9, 0.8], [5.3, 8.3, 0.85], [6.3, 8.9, 0.85], [7.2, 8.2, 0.8]], &[w]), 0.06));
}

/// Grass and flowers.
fn meadow(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let mut rng = Rng::new(SEED + 30);
    for (x, y) in [(8.6, 3.2), (2.0, -8.8), (3.2, 5.9)] {
        o.extend(deer::grass(cfg, at.p(x, y, 0.1), &mut rng));
    }
    edelweiss(o, cfg, at.p(8.6, 5.7, 0.0), at.p(8.5, 5.5, 2.6), v(-0.1, -0.5, 0.85));
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let at = frame();
    // the hunter and the marmot first: what is cut out of them must not cut the ground
    let mut o = Vec::new();
    hunter(&mut o, &at, cfg);
    marmot(&mut o, &at, cfg);
    dahu(&mut o, &at, cfg);
    o.push(floor(DIAM, soil(cfg, SEED + 40)));
    rock(&mut o, &at, cfg);
    meadow(&mut o, &at, cfg);
    o
}

/// Highest point of the horns over the base top, from their line.
fn horn_top(cfg: &Cfg) -> f64 {
    let at = frame();
    let l = head_frame(&at);
    let line = spline(&HORN.map(|q| l.at(q)), 6);
    line.iter().map(|p| p[2]).fold(0.0, f64::max) - at.c[2] + cfg.r_feature(0.45)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.1, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", horn_top(cfg))])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::linspace;
    use crate::sdf::Prim;

    /// Height of the figure in the Python file: top of the horns over the base top.
    const TOP: f64 = 30.7;

    fn both() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { fdm, ..Cfg::default() })
    }

    /// The parts with their boxes: far from a box, the distance to the box will do. It can be less than that to the part, so "far"
    /// has to be more than any gap that is tested.
    struct Shape(Vec<(Op, V3, V3)>);

    impl Shape {
        fn new(o: Vec<Op>) -> Shape {
            Shape(o.into_iter().map(|a| { let (lo, hi) = a.prim.bbox(); (a, lo, hi) }).collect())
        }
        /// Added and cut in order, without the blends.
        fn at(&self, p: V3) -> f64 {
            self.0.iter().fold(1e3, |d: f64, (a, lo, hi)| {
                let far = (*lo - p).max(p - *hi).max(V3::splat(0.0)).len();
                let near = if far > 1.5 { far } else { a.prim.at(p) };
                if a.cut { d.max(-near) } else { d.min(near) }
            })
        }
    }

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    #[test]
    fn stands_level_on_the_slope() {
        for cfg in both() {
            let h = mountain(&cfg);
            for q in SOLES.iter().flatten().chain([&MARMOT]) {
                assert!((h(q[0], q[1]) - q[2]).abs() < 0.05, "the ledge at {q:?} is at {:.2}", h(q[0], q[1]));
            }
        }
        for front in [true, false] {
            let long = |side: usize| leg(front, side)[1][2] - SOLES[usize::from(!front)][side][2];
            assert!(long(1) > 2.0 * long(0), "the legs do not differ enough: {:.1} and {:.1}", long(1), long(0));
        }
    }

    #[test]
    fn what_tells_the_story_is_in_view() {
        // seen from the front and a little above
        let view = v(0.0, -0.96, 0.28).unit();
        let at = frame();
        let (l, m) = (head_frame(&at), marmot_frame(&at));
        let points = [
            ("dahu's right eye", l.p(-1.6, -2.45, 0.2)),
            ("flower", l.p(-3.3, -6.8, -0.5) + l.dir(-0.75, -0.65, 0.2) * 1.0),
            ("marmot's mouth", m.p(0.0, -2.1, 3.7)),
            ("D on the sack", on_sack(&at, -2.0, 3.1) - v(0.0, 0.5, 0.0)),
            ("U on the sack", on_sack(&at, 2.0, 3.1) - v(0.0, 0.5, 0.0)),
            ("left boot", boot_frame(&at, true).p(0.0, -2.9, -0.8)),
            ("right boot", boot_frame(&at, false).p(0.0, -1.0, 1.5) - v(0.0, 1.9, 0.0)),
            ("short leg", at.at(SOLES[0][0]) + v(0.0, -1.7, 0.9)),
            ("long leg", at.at(leg(true, 1)[2]) - v(0.0, 1.2, 0.0)),
        ];
        let mut covered = Vec::new();
        for cfg in both() {
            let o = Shape::new(parts(&cfg));
            for (name, q) in &points {
                if let Some((t, d)) = linspace(0.0, 22.0, 200).map(|t| (t, o.at(*q + view * t))).find(|(_, d)| *d <= 0.0) {
                    covered.push(format!("fdm {}: {name}, {t:.1} mm before it ({d:.2})", cfg.fdm));
                }
            }
        }
        assert!(covered.is_empty(), "covered: {covered:#?}");
    }

    #[test]
    fn dahu_hunter_and_marmot_keep_apart() {
        let at = frame();
        for cfg in both() {
            let [mut a, mut b, mut c] = [vec![], vec![], vec![]];
            dahu(&mut a, &at, &cfg);
            hunter(&mut b, &at, &cfg);
            marmot(&mut c, &at, &cfg);
            let [a, b, c] = [a, b, c].map(Shape::new);
            let mut least = [(f64::INFINITY, V3::splat(0.0)); 2];
            for x in linspace(-10.0, 11.0, 53) {
                for y in linspace(-12.0, 10.0, 55) {
                    for z in linspace(1.0, 27.0, 66) {
                        let p = at.p(x, y, z);
                        let [a, b, c] = [&a, &b, &c].map(|o| o.at(p).max(0.0));
                        for (w, d) in least.iter_mut().zip([a + b, a + c]) {
                            if d < w.0 {
                                *w = (d, at.local(p));
                            }
                        }
                    }
                }
            }
            assert!(least.iter().all(|w| w.0 > 0.6), "fdm {}: {least:.1?}", cfg.fdm);
        }
    }

    #[test]
    fn horns_are_the_top_and_all_stays_on_the_base() {
        let at = frame();
        let mut wrong = Vec::new();
        for cfg in both() {
            let o = Shape::new(parts(&cfg));
            let top = horn_top(&cfg);
            if (top - TOP).abs() > 0.25 {
                wrong.push(format!("fdm {}: the horns end at {top:.2}", cfg.fdm));
            }
            for x in linspace(-9.0, 9.0, 91) {
                for y in linspace(-12.0, 6.0, 91) {
                    if o.at(at.p(x, y, top + 0.15)) < 0.0 {
                        wrong.push(format!("fdm {}: something is higher than the horns at {x:.1}, {y:.1}", cfg.fdm));
                    }
                }
            }
            for a in linspace(0.0, 360.0, 241) {
                let (s, k) = a.to_radians().sin_cos();
                for z in linspace(1.3, 32.0, 120) {
                    if o.at(at.p(12.2 * k, 12.2 * s, z)) < 0.0 {
                        wrong.push(format!("fdm {}: over the rim at {a:.0} degrees, {z:.1}", cfg.fdm));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{:#?}", &wrong[..wrong.len().min(20)]);
    }
}
