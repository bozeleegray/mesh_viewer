//! Rat (#1089), Tiny, 25 mm base: the Pied Piper. The rat stands on its fee, a wheel of cheese, in a pied cape and a cap with a
//! feather, and plays the pipe. The townsfolk dance after the tune in a line and climb down the drain, one after the other. The
//! rat is well over life size and the people far below theirs. Coordinates count z from the top of the base.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{interp, modulo, rot, v, UP, V3};
use crate::kits::legends::fur;
use crate::kits::plumage::Plume;
use crate::kits::rat::{ear_ops, foot_ops, tail_ops};
use crate::kits::sculpt::{disc, finish, ground, spline, vine, Local};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Field, Func, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SEED: u64 = 10_894;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Middle of the wheel of cheese, its radius and height.
const CHEESE: (f64, f64, f64, f64) = (0.8, 3.4, 4.4, 2.6);
/// Middle of the drain, radius and height of its curb.
const DRAIN: (f64, f64, f64, f64) = (4.6, -6.9, 2.7, 1.1);
/// The way the pipe points, in the frame of the rat.
const PIPE: V3 = v(0.0, -0.55, -0.835);

fn over(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, z + base_dims(DIAM).1)
}

/// Frame of the rat: on the cheese between its feet, its front toward -y.
fn rat() -> Local {
    Local::new(over(CHEESE.0, CHEESE.1, CHEESE.3), rot(0.0, 0.0, 8.0), 1.0)
}

/// Frame of its head: middle of the skull, the muzzle toward -y and down.
fn skull() -> Local {
    let b = rat();
    Local::new(b.p(0.0, -0.5, 10.8), b.r * rot(18.0, 0.0, -4.0), 1.25)
}

/// Where the pipe leaves the mouth.
fn mouth() -> V3 {
    skull().p(0.0, -3.2, -0.95)
}

// ------------------------------------------------------------------ the rat

/// Skull, cheeks puffed up with breath, muzzle and jaw.
fn head_mass() -> Vec<Op> {
    let l = skull();
    let mut o = vec![
        add(l.ell([0.0, 0.35, 0.05], [1.5, 1.85, 1.3]), 0.4),
        add(l.ell([0.0, -1.7, -0.15], [1.0, 1.4, 0.9]), 0.5),
        add(l.ell([0.0, -2.6, -0.25], [0.75, 1.1, 0.68]), 0.45),
        add(l.ell([0.0, -3.35, -0.3], [0.52, 0.62, 0.5]), 0.4),
        add(l.cone([0.0, -1.0, -0.95], [0.0, -2.7, -0.95], 0.6, 0.4), 0.35),
    ];
    for s in SIDES {
        o.push(add(l.ell([0.88 * s, -0.95, -0.4], [0.95, 1.15, 0.95]), 0.5));
        o.push(add(l.ell([0.42 * s, -3.1, -0.5], [0.48, 0.7, 0.45]), 0.25)); // whisker pad
    }
    o
}

/// Middle of the hand on side s, on the pipe.
fn grip(s: f64) -> V3 {
    let b = rat();
    mouth() + b.r * (PIPE * if s > 0.0 { 2.3 } else { 4.1 })
}

/// Trunk, haunches and arms, without the hands.
fn body_mass() -> (Vec<Op>, Vec<(V3, V3)>) {
    let b = rat();
    let mut o = vec![
        add(b.ell([0.0, 0.3, 4.2], [2.7, 2.5, 3.1]), 0.0),
        add(b.ell([0.0, -0.1, 7.3], [2.0, 1.8, 2.6]), 0.8),
        add(b.cone([0.0, 0.0, 8.4], [0.0, -0.1, 10.4], 1.6, 1.5), 0.5),
    ];
    let mut limbs = vec![(b.p(0.0, 0.0, 8.0), b.p(0.0, 0.3, 1.0))];
    for s in SIDES {
        o.push(add(b.ell_r([1.95 * s, -0.3, 2.8], [1.45, 1.9, 2.0], rot(-20.0, 0.0, 0.0)), 0.5));
        o.push(add(b.cone([2.0 * s, -0.9, 1.8], [1.8 * s, 0.2, 0.6], 0.95, 0.65), 0.35));
        let (shoulder, hand) = (b.p(1.7 * s, -0.4, 7.9), grip(s) + b.dir(s, 0.5, 0.0) * 0.8);
        let elbow = b.p(3.1 * s, -2.4, 5.5 - 0.3 * s);
        o.push(add(vine(&[shoulder, elbow, hand], &[1.05, 0.85, 0.58]), 0.35));
        limbs.push((shoulder.lerp(elbow, 0.3), elbow));
        limbs.push((elbow, elbow.lerp(hand, 0.8)));
        limbs.push((b.p(1.95 * s, -0.5, 4.6), b.p(1.95 * s, -0.4, 1.0)));
    }
    (o, limbs)
}

/// Eyes, nose, teeth and the pits of the whiskers.
fn features(o: &mut Vec<Op>, cfg: &Cfg, face: &Field) {
    let l = skull();
    o.push(add(l.ell([0.0, -3.95, -0.2], [0.32, 0.26, 0.27]), 0.08));
    for s in SIDES {
        o.push(sub(l.sphere([0.17 * s, -4.16, -0.2], cfg.pick(0.08, 0.1)), 0.02));
        // incisors on the mouthpiece
        o.push(add(l.cuboid([0.17 * s, -3.6, -0.95], [cfg.pick(0.155, 0.2), 0.24, 0.34], 0.06), 0.03));
        let out = l.dir(0.9 * s, -0.45, 0.5);
        if let Some(e) = face.surface_point(l.p(0.5 * s, -1.3, 0.2), out, 4.0) {
            let fore = l.dir(0.0, -1.0, -0.1).perp(out).unit();
            let up = out.cross(fore) * -s;
            let c = e - out * 0.22;
            o.push(add(Sphere(c, 0.72), 0.05));
            if s > 0.0 {
                // shut in bliss: the lid with its lower edge arched
                let at = |x: f64, y: f64| c + (out + fore * x + up * y).unit() * 0.72;
                o.push(sub(vine(&[at(0.75, -0.3), at(0.4, 0.12), at(0.0, 0.25), at(-0.4, 0.12), at(-0.75, -0.3)], &[cfg.pick(0.14, 0.2); 5]), 0.03));
            } else {
                // open, to count the customers
                o.push(sub(Sphere(c + (out + fore * 0.35 - up * 0.4).unit() * 0.76, cfg.pick(0.24, 0.3)), 0.02));
                o.push(add(vine(&[c + (fore * 0.8 + up * 0.5) * 0.8, c + (out * 0.5 + up * 0.85) * 0.85, c + (up * 0.4 - fore * 0.85) * 0.8], &[0.28, 0.34, 0.28]), 0.08));
            }
        }
        for (y, z) in [(0.35, 0.3), (-0.15, 0.32), (0.1, -0.05), (-0.4, -0.02)].into_iter().take(cfg.choose(4, 2)) {
            if let Some(q) = face.surface_point(l.p(0.3 * s, -3.0, -0.45), l.dir(s, y, z), 3.0) {
                o.push(sub(Sphere(q, cfg.pick(0.12, 0.2)), 0.02));
            }
        }
    }
}

/// Short cape with a cut edge, its left half pleated and its right half plain.
fn cape(o: &mut Vec<Op>, cfg: &Cfg) {
    let b = rat();
    let pleat = cfg.pick(0.12, 0.16);
    let cloth = move |p: V3| {
        let q = b.local(p);
        let (y, z) = ((q[1] + 0.2) / 0.92, q[2]);
        let a = q[0].atan2(-y);
        let mut r = interp(z, &[6.4, 8.0, 9.2, 10.0], &[3.4, 2.9, 2.1, 1.5]);
        if a > 0.0 {
            r += pleat * (20.0 * a).cos();
        }
        r -= 0.2 * (1.0 - q[0].abs() / 0.25).max(0.0); // the seam between the halves
        let edge = 6.5 + 1.8 * (modulo(7.0 * a / TAU, 1.0) - 0.5).abs();
        (0.7 * (q[0].hypot(y) - r)).max(0.8 * (edge - z)).max(z - 10.0)
    };
    let e = v(4.2, 4.2, 2.2);
    o.push(add(Func(cloth, b.p(0.0, -0.2, 8.2) - e, b.p(0.0, -0.2, 8.2) + e), 0.06));
    o.push(add(b.sphere([0.0, -2.2, 8.4], cfg.pick(0.42, 0.5)), 0.04)); // clasp
}

/// Cap with a rolled brim, its point fallen over with a bell on it, and the feather.
fn cap(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = skull();
    o.push(add(l.ell([0.0, 0.45, 1.0], [1.3, 1.35, 0.9]), 0.05));
    let end = cfg.pick(0.3, 0.42);
    o.push(add(l.vine(&[[0.0, 0.45, 1.3], [-0.05, 0.75, 2.5], [-0.5, 1.3, 3.5], [-1.4, 1.8, 3.8], [-2.1, 1.95, 3.1]], &[1.15, 0.92, 0.65, 0.45, end]), 0.15));
    o.push(sub(l.vine(&[[0.0, -0.85, 1.4], [-0.05, -0.2, 2.4], [-0.5, 0.75, 3.7]], &[cfg.pick(0.1, 0.15); 3]), 0.04));
    o.push(add(Ring(l.p(0.0, 0.4, 0.98), l.dir(0.0, 0.0, 1.0), 1.4 * l.s, cfg.pick(0.4, 0.5)), 0.06));
    let bell = l.p(-2.2, 1.97, 2.65);
    o.push(add(Sphere(bell, 0.68), 0.04));
    o.push(sub(Cone(bell - UP * 0.7 - l.dir(1.0, 0.0, 0.0) * 0.35, bell - UP * 0.7 + l.dir(1.0, 0.0, 0.0) * 0.35, 0.13, 0.13), 0.02));
    let mut q = Plume::new(l.p(1.2, 0.0, 1.0), l.dir(0.35, 0.72, 0.62), l.dir(0.9, -0.1, -0.35), 5.4, 0.85, cfg.pick(0.38, 0.52));
    (q.sag, q.barbs) = (0.45, cfg.pick(0.05, 0.0));
    o.push(add(q, 0.1));
}

/// The pipe and the fingers on it, one of them lifted.
fn pipe(o: &mut Vec<Op>, cfg: &Cfg) {
    let b = rat();
    let (m, d) = (mouth(), b.r * PIPE.unit());
    // the side with the holes, away from the rat
    let front = b.dir(0.0, -0.835, 0.55);
    let r = cfg.pick(0.52, 0.62);
    let end = m + d * 6.3;
    o.push(add(Cone(m - d * 0.9, end, r, r), 0.05));
    o.push(add(disc(end - d * 0.7, end + d * 0.3, r, r + 0.4, 0.12), 0.08));
    o.push(sub(Cone(end - d * 0.4, end + d * 0.6, 0.35, 0.5), 0.04));
    for t in [0.75, 5.35] {
        o.push(add(Ring(m + d * t, d, r, cfg.pick(0.2, 0.26)), 0.03));
    }
    for t in [1.2, 3.2, 5.0] {
        o.push(sub(Sphere(m + d * t + front * (r + 0.06), cfg.pick(0.2, 0.28)), 0.02));
    }
    for s in SIDES {
        let (c, x) = (grip(s), b.dir(s, 0.0, 0.0));
        o.push(add(Sphere(c + x * 0.72 - front * 0.25, 0.68), 0.12));
        for k in 0..3 {
            let q = c + d * (0.62 * (f64::from(k) - 1.0));
            let root = q + x * 0.95 - front * 0.1;
            let finger = if s > 0.0 && k == 2 {
                [root, q + x * 1.15 + front * 0.75, q + x * 0.95 + front * 1.5]
            } else {
                [root, q + x * 0.72 + front * 0.62, q - x * 0.12 + front * 0.78]
            };
            o.push(add(vine(&finger, &[0.36, cfg.pick(0.33, 0.5), cfg.pick(0.3, 0.5)]), 0.05));
        }
    }
}

/// Hind feet on the cheese, the right one beating time, and the tail down to the cobbles and round to the left.
fn feet_and_tail(o: &mut Vec<Op>, cfg: &Cfg) {
    let b = rat();
    for (s, lift) in [(-1.0, 0.42), (1.0, 0.0)] {
        let (mass, claws) = foot_ops(cfg, b.p(1.8 * s, 0.2, -0.08), b.dir(0.12 * s, -1.0, lift), 3.1, 1.6);
        o.extend(mass);
        o.extend(claws);
    }
    let way = [b.p(0.0, 1.6, 2.4), over(0.9, 7.5, 3.7), over(2.5, 9.0, 1.7), over(5.5, 8.3, 0.65), over(8.0, 5.5, 0.6), over(9.2, 2.6, 0.6), over(8.9, 0.8, 0.6), over(7.6, 0.6, 0.55)];
    let line = spline(&way, 6);
    let tip = cfg.pick(0.42, 0.52);
    o.extend(tail_ops(&line, |u| 1.0 + (tip - 1.0) * u.powf(0.8), cfg.pick(0.6, 0.95), cfg.pick(0.09, 0.13), cfg.choose(8, 0)));
}

fn piper(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = skull();
    let (mut mass, mut limbs) = body_mass();
    let first_of_head = limbs.len();
    limbs.push((l.p(0.0, -1.3, 0.0), l.p(0.0, 2.0, 0.0)));
    let head = head_mass();
    let face = Field::from_ops(&head, cfg.vox(0.2), 0.5);
    mass.extend(head);
    let eyes = SIDES.map(|s| l.p(1.0 * s, -1.6, 0.55));
    let coat = fur(cfg, &mass, &limbs[..first_of_head], 0.95, (0.3, 1.1), SEED, |p| p[2] > over(0.0, 0.0, CHEESE.3 + 0.7)[2]);
    let short = fur(cfg, &mass, &limbs[first_of_head..], 0.8, (0.27, 0.75), SEED + 20, |p| eyes.iter().all(|e| (p - *e).len() > 1.15));
    o.extend(mass);
    o.extend(coat);
    o.extend(short);
    feet_and_tail(o, cfg);
    features(o, cfg, &face);
    o.extend(ear_ops(cfg, l.c, l.r, l.s));
    cape(o, cfg);
    cap(o, cfg);
    pipe(o, cfg);
}

// ------------------------------------------------------------------ the townsfolk

enum Trade {
    Mayor,
    Baker,
    Goodwife,
    Sleeper,
}

/// One of the townsfolk, 6 mm high.
struct Folk {
    /// Between the feet, the way ahead toward -y.
    l: Local,
    /// How far the head is turned, in degrees.
    turn: f64,
    trade: Trade,
    /// Right and left hand.
    hands: [V3; 2],
    /// Knee and foot on each side: ahead, height. Not used under a skirt.
    legs: [[[f64; 2]; 2]; 2],
}

impl Folk {
    /// Where the next one in the line lays its hand on side s.
    fn shoulder(l: &Local, s: f64) -> V3 {
        l.p(0.75 * s, 0.5, 3.75)
    }

    fn ops(&self, cfg: &Cfg) -> Vec<Op> {
        let l = &self.l;
        let thin = cfg.pick(0.4, 0.52);
        let mut o = vec![add(l.cone([0.0, 0.0, 2.3], [0.0, 0.0, 3.4], 1.05, 0.92), 0.1)];
        for (i, s) in SIDES.into_iter().enumerate() {
            let (root, hand) = (l.p(0.85 * s, 0.0, 3.6), self.hands[i]);
            let elbow = root.lerp(hand, 0.5) + l.dir(0.7 * s, 0.0, -0.7) * 0.35;
            o.push(add(vine(&[root, elbow, hand], &[0.5, 0.44, thin]), 0.1));
            o.push(add(Sphere(hand, 0.47), 0.06));
            if !matches!(self.trade, Trade::Goodwife | Trade::Sleeper) {
                let [knee, foot] = self.legs[i];
                let x = 0.52 * s;
                o.push(add(l.vine(&[[0.8 * x, 0.0, 2.2], [x, -knee[0], knee[1]], [x, -foot[0], foot[1] + 0.2]], &[0.62, 0.52, 0.45]), 0.1));
                o.push(add(l.ell([x, -foot[0] - 0.3, foot[1]], [0.45, 0.8, 0.38]), 0.08));
            }
        }

        // the head: round eyes, open mouth, all ear
        let h = Local::new(l.p(0.0, -0.05, 4.95), l.r * rot(0.0, 0.0, self.turn), 1.0);
        o.push(add(h.sphere([0.0; 3], 1.08), 0.08));
        o.push(add(h.sphere([0.0, -1.12, -0.08], cfg.pick(0.32, 0.4)), 0.05));
        o.push(sub(h.ell([0.0, -1.0, -0.58], [cfg.pick(0.28, 0.34), 0.3, cfg.pick(0.17, 0.22)]), 0.03));
        for s in SIDES {
            o.push(add(h.sphere([0.42 * s, -0.88, 0.24], cfg.pick(0.29, 0.34)), 0.02));
            if !cfg.fdm {
                o.push(sub(h.sphere([0.45 * s, -1.17, 0.28], 0.12), 0.01));
            }
        }

        match self.trade {
            Trade::Mayor => {
                o.push(add(l.disc([0.0, 0.0, 1.5], [0.0, 0.0, 3.0], 1.3, 0.95, 0.12), 0.1));
                o.push(add(l.ell([0.0, -0.35, 2.6], [1.2, 1.25, 1.15]), 0.15));
                let chain = cfg.pick(0.24, 0.32);
                o.push(add(l.vine(&[[-0.8, -0.6, 3.75], [-0.6, -1.25, 3.3], [0.0, -1.6, 2.8], [0.6, -1.25, 3.3], [0.8, -0.6, 3.75]], &[chain; 5]), 0.03));
                o.push(add(l.ell([0.0, -1.62, 2.65], [0.42, 0.3, 0.42]), 0.03));
                // top hat
                o.push(add(h.disc([0.0, 0.05, 0.6], [0.0, 0.05, cfg.pick(1.1, 1.2)], 1.5, 1.5, 0.12), 0.04));
                o.push(add(h.disc([0.0, 0.05, 0.8], [0.0, 0.05, 2.5], 0.95, 1.08, 0.12), 0.05));
            }
            Trade::Baker => {
                o.push(add(l.disc([0.0, 0.0, 1.5], [0.0, 0.0, 3.0], 1.25, 0.95, 0.12), 0.1));
                o.push(add(l.cuboid([0.0, -1.05, 2.1], [0.75, 0.28, 1.15], 0.1), 0.03));
                o.push(add(Ring(l.p(0.0, 0.0, 2.75), UP, 1.02, cfg.pick(0.22, 0.3)), 0.03));
                o.push(add(h.disc([0.0, 0.05, 0.45], [0.0, 0.05, 1.6], 1.02, 0.98, 0.1), 0.04));
                for k in 0..5 {
                    let (s, c) = (TAU * f64::from(k) / 5.0).sin_cos();
                    o.push(add(h.sphere([0.6 * s, 0.05 + 0.6 * c, 1.95], 0.72), 0.06));
                }
            }
            Trade::Goodwife => {
                o.push(add(l.disc([0.0, 0.0, -0.2], [0.0, 0.0, 2.9], 1.65, 0.85, 0.15), 0.12));
                o.push(add(Ring(l.p(0.0, 0.0, 0.45), UP, 1.52, cfg.pick(0.24, 0.32)), 0.04));
                o.push(add(l.ell([0.4, -1.65, 0.3], [0.42, 0.6, 0.38]), 0.06));
                for a in [-1.0, -0.35, 0.35, 1.0] {
                    let (s, c) = f64::sin_cos(a);
                    o.push(sub(l.cone([1.62 * s, -1.62 * c, 0.75], [1.05 * s, -1.05 * c, 2.3], cfg.pick(0.13, 0.18), 0.1), 0.05));
                }
                // bonnet with a frill and its bow
                o.push(add(h.ell([0.0, 0.25, 0.2], [1.22, 1.12, 1.2]), 0.04));
                o.push(add(Ring(h.p(0.0, -0.38, 0.12), h.dir(0.0, 1.0, -0.1), 1.08, cfg.pick(0.3, 0.36)), 0.05));
                o.push(add(h.sphere([0.0, -0.75, -1.05], cfg.pick(0.32, 0.4)), 0.05));
            }
            Trade::Sleeper => {
                o.push(add(l.disc([0.0, 0.0, 1.2], [0.0, 0.0, 3.0], 1.3, 0.95, 0.12), 0.1));
                o.push(add(h.vine(&[[0.0, 0.1, 0.6], [0.1, 0.4, 1.7], [0.9, 0.5, 2.0], [1.6, 0.4, 1.2]], &[1.0, 0.72, 0.48, 0.4]), 0.06));
                o.push(add(Ring(h.p(0.0, 0.05, 0.62), h.dir(0.0, -0.1, 1.0), 0.96, cfg.pick(0.3, 0.36)), 0.05));
                o.push(add(h.sphere([1.7, 0.38, 0.85], 0.5), 0.05));
            }
        }
        o
    }
}

/// The line of dancers, each with its hands on the shoulders of the one ahead, and the first of them in the drain.
fn townsfolk(o: &mut Vec<Op>, cfg: &Cfg) {
    let stand = |x: f64, y: f64, z: f64, deg: f64| Local::new(over(x, y, z), rot(0.0, 0.0, deg), 1.0);
    let sleeper = stand(DRAIN.0, DRAIN.1, -1.4, 10.0);
    let mayor = stand(0.4, -7.6, 0.2, 99.0);
    let baker = stand(-2.9, -7.3, 0.2, 85.0);
    let wife = stand(-5.8, -5.7, 0.15, 61.0);
    let flat = [[0.0, 1.2], [0.0, 0.3]];
    let line = [
        Folk { l: sleeper, turn: 0.0, trade: Trade::Sleeper, hands: [sleeper.p(-1.4, -0.2, 6.2), sleeper.p(1.9, -0.3, 5.7)], legs: [flat; 2] },
        // a foot on the curb already
        Folk { l: mayor, turn: -42.0, trade: Trade::Mayor, hands: [mayor.p(-0.8, -1.7, 3.5), mayor.p(0.8, -1.7, 3.7)], legs: [[[-0.1, 1.2], [-0.2, 0.25]], [[1.25, 2.15], [1.75, 1.1]]] },
        Folk { l: baker, turn: -36.0, trade: Trade::Baker, hands: SIDES.map(|s| Folk::shoulder(&mayor, s)), legs: [[[0.6, 1.3], [0.7, 0.25]], [[-0.1, 1.2], [-0.6, 0.25]]] },
        Folk { l: wife, turn: -24.0, trade: Trade::Goodwife, hands: SIDES.map(|s| Folk::shoulder(&baker, s)), legs: [flat; 2] },
    ];
    for f in &line {
        o.extend(f.ops(cfg));
    }
}

// ------------------------------------------------------------------ the ground

/// The wheel of cheese with a wedge cut out, the drain with its cover beside it, and a slipper someone has lost.
fn scene(o: &mut Vec<Op>, cfg: &Cfg) {
    let (cx, cy, r, high) = CHEESE;
    o.push(add(disc(over(cx, cy, -0.3), over(cx, cy, high), r, r, 0.3), 0.05));
    for z in [0.55, high - 0.5] {
        o.push(sub(Ring(over(cx, cy, z), UP, r + 0.05, cfg.pick(0.15, 0.2)), 0.05));
    }
    let apex = over(cx - 2.7, cy - 1.25, 0.0);
    let (s, c) = 205.0_f64.to_radians().sin_cos();
    let wedge = move |p: V3| {
        let q = p - apex;
        let (t, w) = (q[0] * c + q[1] * s, q[1] * c - q[0] * s);
        0.88 * (w.abs() - 0.53 * t)
    };
    o.push(sub(Func(wedge, apex + v(-3.0, -3.2, 0.3), apex + v(0.6, 1.8, high + 0.5)), 0.04));
    let mut g = Rng::new(SEED + 40);
    for k in 0..9 {
        // holes in the rind, in front and at the sides
        let a = f64::to_radians(-165.0 + 40.0 * f64::from(k) + g.uniform(-8.0, 8.0));
        let hole = g.uniform(0.38, 0.62);
        o.push(sub(Sphere(over(cx + r * a.cos(), cy + r * a.sin(), g.uniform(0.95, 1.7)), hole), 0.04));
    }
    for (x, y, hole) in [(-3.0, 1.6, 0.6), (3.2, 1.3, 0.55), (0.2, -3.1, 0.6), (-1.3, 3.2, 0.5), (3.4, -1.2, 0.4)] {
        o.push(sub(Sphere(over(cx + x, cy + y, high + 0.1), hole), 0.04));
    }

    let (dx, dy, r, high) = DRAIN;
    o.push(add(disc(over(dx, dy, -0.3), over(dx, dy, high), r, r - 0.12, 0.15), 0.05));
    o.push(sub(disc(over(dx, dy, 0.15), over(dx, dy, high + 0.6), r - 0.8, r - 0.8, 0.05), 0.04));
    for k in 0..9 {
        // joints between the stones of the curb
        let (s, c) = (TAU * (f64::from(k) + 0.3) / 9.0).sin_cos();
        let at = |q: f64, z: f64| over(dx + q * c, dy + q * s, z);
        let w = cfg.pick(0.13, 0.18);
        o.push(sub(Cone(at(r - 0.9, high), at(r, high), w, w), 0.04));
        o.push(sub(Cone(at(r, high), at(r, 0.4), w, w), 0.04));
    }

    let (lx, ly, r) = (7.6, -2.6, 2.0);
    o.push(add(disc(over(lx, ly, -0.1), over(lx, ly, 0.95), r, r, 0.12), 0.05));
    o.push(sub(Ring(over(lx, ly, 0.98), UP, r - 0.45, cfg.pick(0.14, 0.2)), 0.03));
    for k in [-1.0, 0.0, 1.0] {
        let half = if k == 0.0 { 1.0 } else { 0.7 };
        o.push(sub(Cone(over(lx - half, ly + 0.62 * k, 0.98), over(lx + half, ly + 0.62 * k, 0.98), cfg.pick(0.18, 0.22), cfg.pick(0.18, 0.22)), 0.03));
    }

    let l = Local::new(over(-8.4, -1.2, 0.5), rot(0.0, 0.0, 40.0), 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.0], [0.7, 1.35, 0.6]), 0.05));
    o.push(add(l.sphere([0.0, -1.2, 0.35], 0.42), 0.1)); // turned-up toe
    o.push(sub(l.ell([0.0, 0.5, 0.6], [0.38, 0.65, 0.5]), 0.05));
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut o = vec![ground(h, r_top, 1.2, heightfield(Style::Cobblestone, SEED))];
    scene(&mut o, cfg);
    piper(&mut o, cfg);
    townsfolk(&mut o, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    // the crown of the head under the cap
    let top = skull().p(0.0, 0.35, 1.35)[2] - base_dims(DIAM).1;
    figure(finish(cfg, DIAM, 0.09, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }
}
