//! Gnoll Pack Lord (#1058), Medium, 25 mm base: his whip is somebody's backbone, and he cracks it at the pack. The smallest of the pack has
//! caught the end of it and thinks that this is the game; it will not let go. He holds the best of the spoils out of its reach.
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::animal_lord::{band, fangs, torc};
use crate::kits::bones::bone;
use crate::kits::folk::{at, boulder, curve, Local, H};
use crate::kits::gnoll::grip_hand;
use crate::kits::gnoll_pack::{backbone, build_of, Gnoll};
use crate::kits::legends::{blades, floor, soil};
use crate::kits::parts::small_skull;
use crate::kits::pose::{Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Top of the heap of bones under his left foot.
const HEAP: f64 = 3.0;
const HOCKS: [V3; 2] = [at(-3.3, 4.0, 4.2), at(2.6, -1.0, HEAP + 3.9)];
const BALLS: [V3; 2] = [at(-3.5, 1.3, 1.0), at(2.7, -3.7, HEAP + 0.6)];
const WHIP: V3 = at(-6.8, 0.6, 30.4);
const MEAT: V3 = at(6.4, -5.2, 24.4);

fn lord() -> Gnoll {
    let pose = Pose {
        pelvis: at(0.0, 1.6, 15.0),
        pelvis_rot: v(6.0, 0.0, 6.0),
        chest_rot: v(8.0, 0.0, 6.0),
        ankle: Sides(HOCKS[0], HOCKS[1]),
        knee_pole: Sides(v(-0.45, -1.0, 0.0), v(0.35, -1.0, 0.2)),
        hand: Sides(WHIP, MEAT),
        elbow_pole: Sides(v(-1.0, 0.3, -0.3), v(0.7, 0.1, -1.0)),
        ..build_of(1.0)
    };
    Gnoll::new(&pose, Sides(BALLS[0], BALLS[1]), rot(0.0, 0.0, 26.0) * rot(12.0, 0.0, 0.0), 26.0)
}

/// The cub, on its haunches and leaning back.
fn cub() -> Local {
    Local(at(6.9, -5.0, 0.2), rot(0.0, 0.0, 16.0), 1.0)
}

fn waste(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, soil(cfg, 2601))];
    o.push(add(boulder(at(2.3, -3.2, 0.7), v(3.3, 3.5, HEAP - 0.7), rot(0.0, 0.0, 30.0), 2602), 0.25));
    // the spoils that nobody claimed
    o.extend(small_skull(cfg, at(0.4, -7.4, 1.5), -14.0, -10.0, 6.0, 0.82, false, None));
    o.extend(small_skull(cfg, at(-1.6, -4.4, 1.3), -52.0, 4.0, -14.0, 0.74, false, None));
    for (a, b, r) in [
        (at(-3.4, -7.8, 0.8), at(-6.9, -5.2, 0.9), 0.5),
        (at(-0.9, -2.6, 2.4), at(1.4, -6.2, 2.5), 0.5),
        (at(5.0, 5.8, 0.7), at(1.0, 8.4, 0.7), 0.52),
        (at(-7.8, -2.0, 0.7), at(-8.8, 1.8, 0.8), 0.45),
    ] {
        o.extend(bone(cfg, a, b, r, 0.85));
    }
    for i in 0..3 {
        // ribs that stand up from the ground
        let (x, y) = (-6.0 - 0.7 * f64::from(i), 5.0 + 1.5 * f64::from(i));
        o.push(add(curve(&[at(x, y, -0.2), at(x - 0.9, y, 1.8), at(x - 0.5, y - 0.1, 3.6 - 0.4 * f64::from(i)), at(x + 0.7, y - 0.1, 4.4 - 0.5 * f64::from(i))], &[0.5, 0.45, 0.4, cfg.pick(0.3, 0.5)]), 0.12));
    }
    for (i, (x, y)) in [(8.6, 1.8), (-8.4, -4.6), (5.4, 8.2)].into_iter().enumerate() {
        o.extend(blades(cfg, at(x, y, 0.3), 3.4, cfg.choose(8, 5), 2603 + i as u64));
    }
    o
}

/// The whip: a thighbone for a handle, a backbone for the lash. It runs behind his back and down to the cub.
fn whip(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let h = g.j.hand[-1.0];
    let d = v(0.02, 0.34, 0.94).unit();
    let r = cfg.r_haft(0.6);
    let (butt, top) = (h - d * 2.8, h + d * 3.2);
    let mut o = bone(cfg, butt, top, r, 1.0);
    o[0].k = 0.05;
    for k in [2.0, 2.4] {
        o.push(add(Ring(h + d * k, d, r, cfg.pick(0.24, 0.36)), 0.05));
    }
    let (hand, claws) = grip_hand(cfg, h, d, v(-1.0, 0.3, 0.0), r, 1.0);
    o.extend(hand);
    o.extend(claws);
    let c = cub();
    let line = [
        top - d * 0.3,
        at(-5.4, 3.9, 36.2),
        at(-1.0, 6.2, 37.2),
        at(4.6, 6.6, 33.0),
        at(8.2, 4.4, 26.0),
        at(9.8, 0.8, 17.0),
        at(9.1, -2.6, 10.0),
        c.p(1.1, -2.0, 5.6),
        c.p(0.0, -2.55, 3.95),
        c.p(-1.9, -2.7, 3.5),
        c.p(-3.0, -2.8, 2.2),
    ];
    o.extend(backbone(cfg, &line, [0.88, 0.56], at(2.0, 1.0, 20.0)));
    o
}

/// A haunch with a bite out of it, held by the bone.
fn haunch(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let h = g.j.hand[1.0];
    let d = v(0.2, -0.16, 1.0).unit();
    let r = cfg.r_haft(0.62);
    let mut o = bone(cfg, h - d * 2.1, h + d * 5.0, r, 0.95);
    o[0].k = 0.05;
    let m = M3([v(1.0, 0.0, 0.0).perp(d), d.cross(v(1.0, 0.0, 0.0).perp(d)), d]);
    o.push(add(Ellipsoid(h + d * 4.7, v(1.95, 1.75, 2.7), m), 0.35));
    o.push(add(Cone(h + d * 1.6, h + d * 4.0, 0.95, 1.6), 0.5));
    let bite = h + d * 5.9 + m.0[0] * 1.5 - v(0.0, 1.2, 0.0);
    for q in [v(0.0, 0.0, 0.0), v(-0.75, -0.2, 0.75), v(0.35, 0.1, -0.95)] {
        o.push(sub(Sphere(bite + q, 0.85), 0.05));
    }
    let (hand, claws) = grip_hand(cfg, h, d, v(1.0, 0.2, 0.0), r, 1.0);
    o.extend(hand);
    o.extend(claws);
    o
}

/// Hyena cub of a few weeks, all ears and paws, its teeth in the end of the whip.
fn pup(cfg: &Cfg) -> Vec<Op> {
    let l = cub();
    let mut o = vec![
        add(l.cone([0.0, 1.0, 1.25], [0.0, -0.3, 3.1], 1.4, 1.02), 0.15),
        add(l.ell([0.0, -0.75, 4.65], [1.15, 1.15, 1.05]), 0.3),
        add(l.ell([0.0, -1.95, 4.5], [0.66, 0.85, 0.48]), 0.2),
        add(l.ell([0.0, -1.8, 3.4], [0.55, 0.8, 0.34]), 0.15),
        add(l.sphere([0.0, -2.75, 4.68], cfg.pick(0.26, 0.36)), 0.05),
        add(l.tube(&[[0.0, 2.1, 0.8], [0.3, 3.0, 1.7], [0.0, 3.1, 2.9]], &[0.5, 0.5, cfg.pick(0.34, 0.5)]), 0.15), // it wags
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 1.0, -0.35, 5.8], [0.62, cfg.pick(0.3, 0.42), 0.8], rot(0.0, s * 18.0, s * 20.0)), 0.12));
        o.push(add(l.cone([s * 0.7, -0.7, 2.7], [s * 0.95, -1.9, 0.5], 0.52, 0.42), 0.12)); // forelegs, braced
        o.push(add(l.ell([s * 0.98, -2.2, 0.35], [0.5, 0.65, 0.36]), 0.1));
        o.push(add(l.ell([s * 1.2, 0.9, 1.0], [0.7, 1.15, 1.05]), 0.2));
        o.push(add(l.ell([s * 1.5, -0.25, 0.35], [0.45, 0.95, 0.36]), 0.12));
        o.push(add(l.sphere([s * 0.52, -1.62, 5.0], 0.25), 0.02));
        if !cfg.fdm {
            o.push(sub(l.ell_r([s * 1.05, -0.62, 5.85], [0.36, 0.16, 0.52], rot(0.0, s * 18.0, s * 20.0)), 0.05));
            o.push(sub(l.tube(&[[s * 0.3, -1.75, 5.38], [s * 0.6, -1.62, 5.5], [s * 0.85, -1.4, 5.35]], &[0.09]), 0.03)); // brow up
            for (y, z) in [(0.7, 2.6), (1.5, 2.0), (0.0, 3.0)] {
                o.push(sub(l.sphere([s * 1.5, y, z], 0.42), 0.08)); // spots
            }
        }
    }
    for i in 0..5 {
        // down where the mane will be
        let t = f64::from(i) / 4.0;
        let (y, z) = (0.2 + 1.1 * t, 5.4 - 2.6 * t);
        o.push(add(l.cone([0.0, y - 0.3, z], [0.0, y + 0.6, z + 0.7], 0.36, cfg.pick(0.27, 0.48)), 0.12));
    }
    o
}

/// What the servants handed over: javelins of bone, the skull on his shoulder, fangs, rings on the arms.
fn spoils(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let j = &g.j;
    let c = Local(j.chest, j.rc, j.s);
    let (a, b) = (c.p(3.0, 2.8, -5.4), c.p(-0.2, 4.0, 2.2));
    let d = (b - a).unit();
    let mut o = vec![add(Cone(a, b, 1.1, 1.4), 0.2), add(Ring(b, d, 1.35, cfg.pick(0.34, 0.5)), 0.06), add(Ring(a.lerp(b, 0.4), d, 1.25, cfg.pick(0.3, 0.45)), 0.06)];
    let m = crate::geom::basis(d, UP);
    for (i, (x, y)) in [(0.0, 0.55), (0.65, -0.35), (-0.65, -0.35)].into_iter().enumerate() {
        let e = (d + m * v(0.08 * x, 0.08 * y, 0.0)).unit();
        let (p, len) = (b + m * v(x, y, -1.0), 5.0 + 0.9 * i as f64);
        let r = cfg.r_haft(0.42);
        o.push(add(Cone(p, p + e * len, r, r), 0.06));
        o.push(add(Cone(p + e * (len - 0.3), p + e * (len + 2.4), cfg.pick(0.62, 0.7), cfg.pick(0.26, 0.5)), 0.08)); // splintered point
        o.push(add(Ring(p + e * (len - 0.5), e, r, cfg.pick(0.22, 0.34)), 0.05));
    }
    let strap = [c.p(-2.9, 1.4, 3.1), c.p(-1.9, -2.2, 1.2), c.p(0.6, -2.5, -1.4), c.p(2.7, -1.2, -3.9), c.p(3.0, 2.0, -4.8)];
    o.push(add(curve(&strap, &[cfg.pick(0.44, 0.55)]), 0.1));
    o.extend(small_skull(cfg, j.sh[1.0] + v(0.9, 0.0, 1.7), 42.0, 14.0, 10.0, 0.8, false, Some(2610)));
    o.extend(torc(cfg, j, 2.75));
    o.extend(fangs(cfg, j, 2.75, 6));
    o.push(band(cfg, j.sh[-1.0], j.elbow[-1.0], 0.62, 1.15));
    for s in [-1.0, 1.0] {
        for t in [0.68, 0.8] {
            o.push(band(cfg, j.elbow[s], j.wrist[s], t, 0.92));
        }
    }
    // scalps on the belt
    let p = Local(j.pelvis, j.rp, j.s);
    for (x, len) in [(-2.7, 3.0), (2.8, 2.6)] {
        let y = -1.35;
        o.push(add(p.sphere([x, y, 0.4], 0.62), 0.1));
        for k in [-0.35, 0.0, 0.35] {
            o.push(add(p.tube(&[[x + k, y, 0.2], [x + 1.4 * k, y - 0.45, -0.5 * len], [x + 1.1 * k, y - 0.3, -len]], &[0.36, 0.4, cfg.pick(0.27, 0.5)]), 0.08));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let g = lord();
    let j = &g.j;
    let rump = j.pelvis + j.rp * v(0.0, 1.9, 0.6);
    let tail = [rump, at(-0.6, 5.6, 14.8), at(-2.0, 7.2, 11.6), at(-2.6, 7.4, 8.8), at(-2.2, 7.0, 7.0)];
    let mut ops = waste(cfg);
    ops.extend(g.flesh(cfg, &tail, 1.5, Vec::new(), 2620));
    ops.extend(g.loincloth(cfg, [7.4, 7.0], 2630));
    ops.extend(spoils(cfg, &g));
    ops.extend(pup(cfg));
    ops.extend(haunch(cfg, &g));
    ops.extend(whip(cfg, &g));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", g.head.p(0.0, 0.1, 1.7)[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = lord().j;
        for (a, b) in [(j.hand[-1.0], WHIP), (j.hand[1.0], MEAT), (j.ankle[-1.0], HOCKS[0]), (j.ankle[1.0], HOCKS[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }
}
