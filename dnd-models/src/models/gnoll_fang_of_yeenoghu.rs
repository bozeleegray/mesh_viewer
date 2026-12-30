//! Gnoll Fang of Yeenoghu (#1058), Medium, 25 mm base: the seeker of omens. It holds a skull to its ear, poison running from its jaw, and
//! listens to the voice of its god. The voice is a mouse that lives in the skull and has something to say about the noise.
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::animal_lord::{band, cord, fangs, torc};
use crate::kits::bones::bone;
use crate::kits::folk::{at, boulder, curve, mouse, Local, H};
use crate::kits::garb::Drape;
use crate::kits::gnoll::{grip_hand, raised_claw_hand};
use crate::kits::gnoll_pack::{build_of, Gnoll};
use crate::kits::legends::{blades, floor, soil};
use crate::kits::parts::small_skull;
use crate::kits::pose::{Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const HOCKS: [V3; 2] = [at(-3.4, 0.4, 4.2), at(3.4, 4.2, 4.2)];
const BALLS: [V3; 2] = [at(-3.7, -2.3, 0.95), at(3.9, 1.6, 0.95)];
const FLAIL: V3 = at(-6.2, -3.4, 18.4);
/// Size of the skull at its ear.
const SKULL: f64 = 0.86;

/// The gnoll and the middle of the skull, which lies against its left ear.
fn fang() -> (Gnoll, V3) {
    let pose = |hand: V3| Pose {
        pelvis: at(0.0, 1.8, 15.0),
        pelvis_rot: v(5.0, 0.0, -6.0),
        chest_rot: v(9.0, 4.0, 10.0),
        ankle: Sides(HOCKS[0], HOCKS[1]),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        hand: Sides(FLAIL, hand),
        elbow_pole: Sides(v(-1.0, 0.6, -0.4), v(0.9, -0.2, -1.0)),
        ..build_of(1.0)
    };
    // the head leans toward the voice
    let make = |hand: V3| Gnoll::new(&pose(hand), Sides(BALLS[0], BALLS[1]), rot(0.0, 14.0, 0.0) * rot(0.0, 0.0, -14.0) * rot(4.0, 0.0, 0.0), 20.0);
    let skull = make(FLAIL).head.p(4.3, -0.3, 2.0);
    (make(skull + v(0.9, 0.9, -2.5)), skull)
}

fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, soil(cfg, 2701))];
    o.push(add(boulder(at(-7.6, 3.6, 0.4), v(2.3, 1.9, 1.6), rot(0.0, 6.0, 40.0), 2702), 0.2));
    // the bones it has thrown to read them: they agree with the voice
    for (a, b) in [
        (at(-0.6, -7.8, 0.9), at(3.0, -5.6, 0.9)),
        (at(1.6, -8.6, 0.8), at(1.0, -4.6, 1.5)),
        (at(4.0, -8.4, 0.8), at(5.6, -5.4, 0.8)),
        (at(-2.4, -9.2, 0.8), at(-4.6, -7.4, 0.8)),
    ] {
        o.extend(bone(cfg, a, b, 0.42, 0.72));
    }
    o.extend(small_skull(cfg, at(7.9, -3.0, 1.4), 24.0, -12.0, -10.0, 0.76, false, Some(2703)));
    // the circle scratched round them
    if !cfg.fdm {
        let ring: Vec<V3> = (0..=36).map(|i| { let (s, c) = (10.0 * f64::from(i)).to_radians().sin_cos(); at(1.0 + 4.7 * s, -6.6 + 3.4 * c, 0.75) }).collect();
        o.push(sub(curve(&ring, &[0.3]), 0.1));
    }
    for (i, (x, y)) in [(-9.2, -2.4), (6.4, 6.8), (-2.4, 8.8), (9.2, 1.6)].into_iter().enumerate() {
        o.extend(blades(cfg, at(x, y, 0.3), 3.8, cfg.choose(8, 5), 2704 + i as u64));
    }
    o
}

/// Three-part flail: a thighbone, a chain, and the skull of a beast full of teeth that are not its own.
fn flail(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let h = g.j.hand[-1.0];
    let d = v(-0.12, -0.24, 0.96).unit();
    let r = cfg.r_haft(0.58);
    let top = h + d * 6.4;
    let mut o = bone(cfg, h - d * 3.4, top, r, 1.0);
    o[0].k = 0.05;
    for k in [1.7, 2.1, 5.0, 5.4] {
        o.push(add(Ring(h + d * k, d, r, cfg.pick(0.24, 0.36)), 0.05));
    }
    let (hand, claws) = grip_hand(cfg, h, d, v(-1.0, 0.4, 0.0), r, 1.0);
    o.extend(hand);
    o.extend(claws);
    let c = h + v(-1.0, -3.2, -2.0);
    let (a, b) = (top + v(-0.3, -0.9, -0.4), c + UP * 1.6);
    // links on a core that carries them
    o.push(add(curve(&[top, a, a.lerp(b, 0.5) + v(-0.2, -0.2, 0.0), b], &[cfg.pick(0.36, 0.52)]), 0.05));
    let n = cfg.choose(5, 3);
    for i in 0..n {
        let p = a.lerp(b, (i as f64 + 0.4) / n as f64) + v(-0.15, -0.15, 0.0);
        let turn = if i % 2 == 0 { v(1.0, 0.3, 0.0) } else { v(-0.3, 1.0, 0.0) };
        o.push(add(Ring(p, turn, cfg.pick(0.48, 0.55), cfg.pick(0.25, 0.34)), 0.04));
    }
    o.extend(small_skull(cfg, c, -24.0, 0.0, 0.0, 0.72, false, None));
    for q in [v(-0.9, 0.35, 0.3), v(0.9, 0.35, 0.3), v(-0.6, 0.2, 0.95), v(0.6, 0.2, 0.95), v(0.0, 1.0, 0.2), v(0.0, -0.45, 1.0), v(-0.7, 0.4, -0.7), v(0.7, 0.4, -0.7)] {
        let u = (rot(0.0, 0.0, -24.0) * q).unit();
        o.push(add(Cone(c + u * 1.1, c + u * 2.35, cfg.pick(0.38, 0.5), cfg.pick(0.24, 0.45)), 0.08));
    }
    o
}

/// The skull in its left hand, and who speaks out of it.
fn oracle(cfg: &Cfg, g: &Gnoll, c: V3) -> Vec<Op> {
    let mut o = small_skull(cfg, c, -40.0, 0.0, 8.0, SKULL, false, None);
    // it lies in the palm, the claws come up round it
    let w = g.j.wrist[1.0];
    let palm = c + v(0.75, 0.55, -2.0);
    let fwd = v(-0.55, -0.75, 0.1);
    o.push(add(Cone(w, palm, 0.72, 0.7), 0.25));
    let (hand, claws) = raised_claw_hand(cfg, palm, fwd, UP + v(-0.3, -0.2, 0.0), 1.05, 1.5, 1.0);
    o.extend(hand);
    o.extend(claws);
    // the mouse on the crown, a paw to the ear of the gnoll
    let l = Local(c + UP * (1.62 * SKULL), rot(0.0, 0.0, -58.0), 0.95);
    o.extend(mouse(cfg, &l, &[[0.0, 0.7, 0.4], [-0.6, 1.5, 0.1], [-0.4, 2.1, -0.9], [0.2, 2.2, -1.7]]));
    o
}

/// Fangs, omens on cords, and a hide with the paws still on it.
fn trappings(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let j = &g.j;
    let c = Local(j.chest, j.rc, j.s);
    let mut o = torc(cfg, j, 2.75);
    o.extend(fangs(cfg, j, 2.75, 8));
    let a = c.p(0.0, 2.6, 2.4);
    let hem = at(0.0, 7.2, 4.6);
    o.push(add(Drape::new(a[0], (2.9, 4.3), (a[1], hem[1]), (a[2], hem[2]), cfg.pick(0.9, 1.3), 2710, (2.4, 0.4, 0.3)), 0.35));
    for s in [-1.0, 1.0] {
        // its paws, tied over the shoulders
        o.push(add(c.tube(&[[s * 2.6, 2.3, 3.0], [s * 2.9, 0.2, 4.1], [s * 2.3, -1.9, 2.9], [s * 1.3, -2.6, 1.5]], &[1.0, 0.8, 0.62, 0.5]), 0.25));
        o.push(add(c.ell([s * 1.2, -2.75, 1.1], [0.62, 0.5, 0.7]), 0.12));
        for k in [-0.3, 0.0, 0.3] {
            o.push(add(c.cone([s * 1.2 + k, -2.95, 0.7], [s * 1.2 + 1.3 * k, -3.1, 0.05], cfg.pick(0.27, 0.4), cfg.pick(0.22, 0.4)), 0.05));
        }
        o.push(band(cfg, j.elbow[s], j.wrist[s], 0.62, 0.98));
        o.push(band(cfg, j.sh[s], j.elbow[s], 0.7, 1.12));
    }
    // omens on the belt: a jawbone, knuckles on a cord
    let p = Local(j.pelvis, j.rp, j.s);
    let arch: Vec<[f64; 3]> = (0..=8).map(|i| { let (s, c) = (-80.0 + 20.0 * f64::from(i)).to_radians().sin_cos(); [-2.4 + 1.25 * s, -1.75, -0.6 - 1.7 * c] }).collect();
    o.push(add(p.tube(&arch, &[cfg.pick(0.36, 0.5)]), 0.08));
    for q in &arch[1..8] {
        o.push(add(p.cone(*q, [q[0], q[1] - 0.55, q[2] + 0.35], cfg.pick(0.26, 0.4), cfg.pick(0.22, 0.4)), 0.04));
    }
    let line = [p.p(2.5, -1.4, 0.6), p.p(2.9, -1.7, -1.0), p.p(3.0, -1.9, -3.2)];
    o.push(cord(cfg, &line, 0.36));
    for t in [0.35, 0.65, 1.0] {
        o.push(add(Ellipsoid(line[0].lerp(line[2], t) + v(0.1, -0.1, 0.0), v(0.55, 0.5, 0.62), M3::ID), 0.05));
    }
    o
}

/// Poison: it runs from the lip and hangs from the jaw in threads.
fn poison(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let mut o = Vec::new();
    for (x, y, len) in [(-0.45, -4.6, 1.9), (0.3, -4.75, 1.2), (0.75, -3.6, 1.5)] {
        let a = g.on_jaw(v(x, y, -1.35));
        o.push(add(curve(&[a, a - UP * (0.5 * len), a - UP * len], &[cfg.pick(0.36, 0.5), cfg.pick(0.29, 0.48), cfg.pick(0.34, 0.5)]), 0.1));
        o.push(add(Sphere(a - UP * len, cfg.pick(0.4, 0.55)), 0.1));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (g, skull) = fang();
    let j = &g.j;
    let rump = j.pelvis + j.rp * v(0.0, 1.9, 0.4);
    let tail = [rump, at(0.8, 5.4, 13.6), at(1.8, 8.0, 10.4), at(1.9, 8.8, 7.2), at(1.4, 8.6, 5.2)];
    let mut ops = ground(cfg);
    ops.extend(g.flesh(cfg, &tail, 1.6, Vec::new(), 2720));
    ops.extend(g.loincloth(cfg, [6.6, 7.0], 2730));
    ops.extend(trappings(cfg, &g));
    ops.extend(poison(cfg, &g));
    ops.extend(flail(cfg, &g));
    ops.extend(oracle(cfg, &g, skull));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", g.head.p(0.0, 0.1, 1.7)[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let (g, skull) = fang();
        let (j, hold) = (&g.j, skull + v(0.9, 0.9, -2.5));
        for (a, b) in [(j.hand[-1.0], FLAIL), (j.hand[1.0], hold), (j.ankle[-1.0], HOCKS[0]), (j.ankle[1.0], HOCKS[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }
}
