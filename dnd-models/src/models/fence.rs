//! `fence` (1x1): a kobold has stolen an egg from a goose nest and got no farther than the middle post of the fence. It
//! balances there on one foot; the gander has it by the tail, the goose hisses up at it, and the egg hatches in its hand.
//! A gosling drags off the empty sack. Behind the fence the robbed nest and two more goslings.
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::limbs::FlatCone;
use crate::kits::place::{Local, frame};
use crate::kits::sculpt::vine;
use crate::kits::village::{bx, cylinder, hull, relief_slab, solid, union};
use crate::kits::village_base::{PH, S, bark, plate};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::sync::Arc;

const UP: V3 = v(0.0, 0.0, 1.0);
/// Place of the end posts, and the shoulder below their points.
const END: f64 = 10.4;
const SHOULDER: f64 = PH + 11.0;
/// Top of the middle post, which has lost its point.
const STUMP: f64 = PH + 10.9;
/// Middle of the rails across the fence, and their heights.
const RAIL_Y: f64 = 0.9;
const LOW: f64 = PH + 4.2;
const HIGH: f64 = PH + 8.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut parts = vec![plate(S, 5.6), ground(cfg)];
    for ops in [timber(cfg), litter(cfg), gander(cfg), goose(cfg), kobold(cfg), sack(cfg), nest(cfg), brood(cfg)] {
        let part = solid(Field::from_ops(&ops, cfg.vox(0.1), 0.6));
        parts.push(&part ^ &bx(-11.7, 11.7, -11.7, 11.7, PH - 0.4, 40.0));
    }
    Ok(Built { pieces: vec![("prop", union(&parts))], info: Vec::new() })
}

// ---------------------------------------------------------------- ground and fence

/// The plate widens to an oval in the middle; at both ends it stays narrow, so that segments line up.
fn ground(cfg: &Cfg) -> Manifold {
    let oval = |inset: f64, z: f64, h: f64| {
        cylinder(h, 1.0, 1.0, cfg.seg(96)).scale(9.8 - inset, 11.6 - inset, 1.0).translate(0.0, 0.0, z)
    };
    let base = hull(&[oval(0.0, 0.0, PH - 0.5), oval(0.5, PH - 0.01, 0.01)]);
    let n = Noise2::new(2.0, 12);
    let xs: Vec<f64> = linspace(-11.5, 11.5, 60).collect();
    let turf = relief_slab(&xs, &xs, PH - 0.5, |x, y| PH + 0.12 + (0.2 * n.at(x, y)).clamp(-0.2, 0.2));
    &base + &(&turf ^ &oval(0.8, 0.0, 5.0))
}

/// Split rail from a to b, with the grain along it.
fn rail(cfg: &Cfg, n: &Arc<Noise3>, a: V3, b: V3) -> Op {
    let m = frame(b - a, UP);
    let n = n.clone();
    let half = v(cfg.pick(0.62, 0.78), 0.7, (b - a).len() / 2.0);
    let grain = move |p: V3| 0.1 * n.at(v(p[0] * 0.25, p[1] * 3.0, p[2] * 3.0));
    add(Displace(Cuboid((a + b) * 0.5, half, 0.12, m), grain, 0.15), 0.0)
}

fn timber(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let foot = PH - 0.6;
    let post = |x: f64, half: f64, top: f64, seed: u64| {
        let c = v(x, 0.0, (foot + top) / 2.0);
        add(Displace(Cuboid(c, v(half, half, (top - foot) / 2.0), 0.12, M3::ID), bark(1.0, seed, 0.1), 0.15), 0.0)
    };
    for (x, seed) in [(-END, 3), (END, 4)] {
        o.push(post(x, 0.9, PH + 12.4, seed));
        // four cuts make the point
        for d in [v(1.0, 0.0, 0.0), v(-1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, -1.0, 0.0)] {
            let out = (d * 1.4 + UP * 0.65).unit();
            let face = v(x, 0.0, SHOULDER + 0.7) + d * 0.575;
            o.push(sub(Cuboid(face + out * 1.5, v(1.4, 1.4, 1.5), 0.02, frame(out, UP)), 0.04));
        }
    }
    o.push(post(0.0, 1.25, STUMP, 5));

    let n = Arc::new(Noise3::new(1.0, 6));
    let at = |x: f64, z: f64| v(x, RAIL_Y, z);
    o.push(rail(cfg, &n, at(-11.3, HIGH + 0.1), at(0.6, HIGH - 0.15)));
    o.push(rail(cfg, &n, at(-0.6, HIGH + 0.15), at(11.3, HIGH - 0.05)));
    o.push(rail(cfg, &n, at(-11.3, LOW - 0.1), at(0.6, LOW + 0.2)));
    // the broken rail sags where the cord holds it together
    o.push(rail(cfg, &n, at(-0.6, LOW + 0.1), at(6.1, LOW - 0.95)));
    o.push(rail(cfg, &n, at(5.0, LOW - 0.85), at(11.3, LOW)));
    let r = cfg.pick(0.38, 0.5);
    for x in [4.75, 5.5, 6.25] {
        o.push(add(Ring(at(x, LOW - 0.8), v(1.0, 0.0, 0.12).unit(), 0.85, r), 0.04));
    }
    o.push(add(Cone(at(5.5, LOW - 1.5), at(5.8, LOW - 2.5) + v(0.0, -0.3, 0.0), r, r), 0.05)); // loose end
    if !cfg.fdm {
        // pegs that hold the rails, on the back
        for (x, z) in [(-END, HIGH), (-END, LOW), (0.0, HIGH), (0.0, LOW + 0.15), (END, HIGH), (END, LOW)] {
            o.push(add(Sphere(v(x, RAIL_Y + 0.62, z), 0.36), 0.03));
        }
    }
    o
}

/// Grass at the posts, and two feathers that the gander has lost.
fn litter(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let r = cfg.r_feature(0.33);
    for (x, y, h, turn) in [
        (-9.2, -1.0, 2.2, 20.0),
        (8.9, -1.1, 1.9, 50.0),
        (1.7, 1.9, 2.1, 10.0),
        (-1.7, -1.5, 1.7, 65.0),
        (-6.4, 7.4, 1.8, 35.0),
        (0.6, 9.4, 1.6, 80.0),
        (-6.0, -8.0, 1.5, 5.0),
    ] {
        let foot = v(x, y, PH - 0.1);
        for (i, len) in [1.0, 0.75, 0.85, 0.65].into_iter().enumerate() {
            let (s, c) = (turn + 90.0 * i as f64).to_radians().sin_cos();
            o.push(add(Cone(foot, foot + v(0.45 * h * c, 0.45 * h * s, h * len), r + 0.1, r), 0.08));
        }
    }
    for (x, y, a) in [(-1.6, -4.6, 25.0_f64), (1.6, -3.4, 140.0)] {
        let (s, c) = a.to_radians().sin_cos();
        let (d, side) = (v(c, s, 0.0), v(-s, c, 0.0));
        let p = v(x, y, PH + 0.3);
        o.push(add(FlatCone::new(p, p + d * 1.8, 0.6, 0.35, cfg.pick(0.6, 0.9), side), 0.0));
        o.push(add(Cone(p, p - d * 1.1, r, r), 0.05));
    }
    o
}

// ---------------------------------------------------------------- geese

/// Trunk, tail, legs and webbed feet of a goose in the frame k, which stands on the ground; it looks toward -Y.
fn trunk(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = vec![
        add(k.ell_r([0.0, 0.0, 3.3], [1.8, 2.7, 1.65], rot(-10.0, 0.0, 0.0)), 0.0),
        add(k.ell([0.0, -1.5, 3.7], [1.4, 1.4, 1.45]), 0.4),
        add(k.ell_r([0.0, 2.7, 3.3], [1.05, 1.2, 0.6], rot(28.0, 0.0, 0.0)), 0.35),
    ];
    let r = cfg.r_haft(0.48);
    for (s, y) in [(-1.0, 0.3), (1.0, -0.4)] {
        o.push(add(k.cone([0.8 * s, y, 2.2], [0.9 * s, y, 0.1], r + 0.15, r), 0.15));
        for dx in [-0.5, 0.0, 0.5] {
            o.push(add(k.cone([0.9 * s, y, 0.2], [0.9 * s + dx, y - 1.25, 0.15], 0.34, cfg.r_feature(0.32)), 0.15));
        }
    }
    o
}

/// Head of a goose in the frame h: the bill points toward -Y and is open by `gape` degrees.
fn head(cfg: &Cfg, h: &Local, gape: f64) -> Vec<Op> {
    let mut o = vec![add(h.ell([0.0, 0.0, 0.0], [0.78, 1.0, 0.78]), 0.2)];
    for (turn, z, len) in [(-gape / 2.0, 0.08, 1.35), (gape / 2.0, -0.28, 1.15)] {
        let m = rot(turn, 0.0, 0.0);
        let root = v(0.0, -0.65, z);
        let tip = root + m * v(0.0, -len, -0.1);
        let thin = cfg.pick(0.32, 0.42);
        o.push(add(h.cone(root.0, tip.0, 0.45, thin), 0.08));
        o.push(add(h.ell_r((tip + v(0.0, 0.1, 0.0)).0, [0.48, 0.42, thin], m), 0.08));
    }
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.62 * s, -0.4, 0.25], cfg.pick(0.27, 0.36)), 0.02));
    }
    o
}

fn gander_head() -> Local {
    let k = gander_frame();
    Local::new(k.p(0.0, -1.2, 8.8), k.r * rot(-14.0, 0.0, 0.0), 1.0)
}

fn gander_frame() -> Local {
    Local::new(v(-7.1, -4.3, PH), rot(0.0, 0.0, 95.0), 1.0)
}

/// The gander: he leans back and pulls, his wings raised.
fn gander(cfg: &Cfg) -> Vec<Op> {
    let k = gander_frame();
    let mut o = trunk(cfg, &k);
    let neck = [[0.0, -1.7, 4.2], [0.0, -2.5, 5.7], [0.0, -1.9, 7.2], [0.0, -1.1, 8.6]];
    o.push(add(k.vine(&neck, &[1.05, 0.78, 0.66, 0.64]), 0.3));
    let h = gander_head();
    o.extend(head(cfg, &h, 24.0));
    o.push(add(h.sphere([0.0, -0.85, 0.5], 0.42), 0.1)); // knob on the bill
    for s in [-1.0, 1.0] {
        let (root, wrist) = (v(1.2 * s, -0.4, 4.3), v(2.3 * s, 0.2, 7.3));
        o.push(add(k.cone(root.0, wrist.0, 0.75, 0.55), 0.25));
        // feathers in a fan, each one a step behind the next
        let count = cfg.choose(7, 5);
        for i in 0..count {
            let t = f64::from(i) / f64::from(count - 1);
            let base = root.lerp(wrist, 0.15 + 0.85 * t);
            let d = v(0.2 * s, 1.0, 0.2).lerp(v(0.12 * s, 0.35, 1.0), t).unit();
            let across = v(1.0, 0.0, -0.3 * s).cross(d);
            let tip = base + d * (2.4 + 1.5 * t);
            let (a, b) = (k.at(base), k.at(tip));
            o.push(add(FlatCone::new(a, b, 0.62, 0.45, cfg.pick(0.65, 1.0), k.r * across), 0.06));
        }
    }
    o
}

/// The goose: neck stretched up, bill wide open.
fn goose(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(6.6, -4.6, PH), rot(0.0, 0.0, -62.0), 1.0);
    let mut o = trunk(cfg, &k);
    let neck = [[0.0, -1.7, 4.2], [0.0, -2.6, 5.6], [0.0, -2.7, 7.4], [0.0, -3.0, 9.2]];
    o.push(add(k.vine(&neck, &[1.05, 0.78, 0.66, 0.64]), 0.3));
    let h = Local::new(k.p(0.0, -3.2, 9.4), rot(-32.0, 0.0, -100.0), 1.0);
    o.extend(head(cfg, &h, 42.0));
    if !cfg.fdm {
        o.push(add(h.cone([0.0, -0.6, -0.12], [0.0, -1.35, -0.15], 0.3, 0.3), 0.05)); // tongue
    }
    for s in [-1.0, 1.0] {
        // folded wing, and the ends of its long feathers over the tail
        o.push(add(k.ell_r([1.5 * s, -0.1, 3.75], [0.62, 2.0, 1.15], rot(-8.0, 0.0, 0.0)), 0.06));
        for (z, len) in [(3.2, 1.4), (3.7, 1.9), (4.2, 2.2)] {
            let (a, b) = (k.p(1.55 * s, 0.6, z), k.p(1.0 * s, 1.0 + len, z + 0.1));
            o.push(add(FlatCone::new(a, b, 0.55, 0.35, cfg.pick(0.65, 1.0), UP), 0.05));
        }
    }
    o
}

/// Gosling in the frame k; `look` turns its head, `nod` lowers its bill.
fn gosling(cfg: &Cfg, k: &Local, nod: f64, look: f64) -> Vec<Op> {
    let mut o = vec![
        add(k.ell([0.0, 0.1, 1.3], [0.88, 1.2, 0.88]), 0.0),
        add(k.cone([0.0, -0.55, 1.6], [0.0, -0.8, 2.4], 0.6, 0.5), 0.2),
        add(k.cone([0.0, 1.0, 1.5], [0.0, 1.5, 1.85], 0.42, 0.33), 0.15),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([0.82 * s, 0.25, 1.4], [0.33, 0.65, 0.42], rot(-12.0, 0.0, 0.0)), 0.06));
        o.push(add(k.cone([0.42 * s, 0.0, 0.8], [0.45 * s, 0.0, 0.05], 0.45, 0.45), 0.1));
        o.push(add(k.ell([0.45 * s, -0.4, 0.15], [0.45, 0.65, 0.3]), 0.1));
    }
    let h = Local::new(k.p(0.0, -0.85, 2.65), k.r * rot(nod, 0.0, look), 1.0);
    o.extend(chick_head(cfg, &h));
    o
}

fn chick_head(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [0.65, 0.72, 0.65]), 0.1),
        add(h.cone([0.0, -0.5, -0.1], [0.0, -1.05, -0.15], 0.38, cfg.r_feature(0.31)), 0.06),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.5 * s, -0.34, 0.15], cfg.pick(0.22, 0.32)), 0.02));
    }
    o
}

// ---------------------------------------------------------------- thief

/// The kobold on the middle post, one foot in the air, the tail in the gander's bill, the egg held out of reach.
fn kobold(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(0.0, 0.0, STUMP - 0.3), rot(0.0, 0.0, 25.0), 1.0);
    let r = cfg.r_haft(0.5);

    // the egg first: its top is cut off, and the gosling looks out at the first face it sees
    let e = Local::new(k.p(3.6, -0.6, 8.9), k.r * rot(0.0, 6.0, 0.0), 1.0);
    let mut o = vec![
        add(e.ell([0.0, 0.0, 0.0], [1.2, 1.2, 1.5]), 0.0),
        sub(e.cuboid([0.0, 0.0, 1.4], [1.6, 1.6, 0.95], 0.02), 0.02),
    ];
    let teeth = cfg.choose(7, 5);
    for i in 0..teeth {
        let (s, c) = (360.0 / f64::from(teeth) * f64::from(i)).to_radians().sin_cos();
        let t = cfg.r_feature(0.3);
        o.push(add(e.cone([0.82 * c, 0.82 * s, 0.3], [0.92 * c, 0.92 * s, 0.75], t + 0.05, t), 0.03));
    }
    o.push(add(e.sphere([0.0, 0.0, 0.5], 0.72), 0.05));
    let chick = Local::new(e.p(0.0, 0.0, 1.55), rot(24.0, 0.0, -62.0), 1.0);
    o.push(add(Cone(e.p(0.0, 0.0, 0.7), chick.c, 0.5, 0.5), 0.1));
    o.extend(chick_head(cfg, &chick));

    // trunk, leaning away from the gander
    o.extend([
        add(k.ell([0.0, 0.2, 3.2], [1.0, 0.92, 0.9]), 0.0),
        add(k.ell([0.2, -0.1, 4.7], [1.12, 0.92, 1.25]), 0.4),
        add(k.cone([0.25, -0.2, 5.6], [0.4, -0.6, 6.9], 0.68, 0.6), 0.25),
    ]);
    if !cfg.fdm {
        for z in [4.1, 4.6, 5.1] {
            o.push(sub(k.cone([-0.4, -1.03, z], [0.8, -1.03, z], 0.13, 0.13), 0.02)); // belly scutes
        }
    }
    // belt and loincloth
    o.push(add(Ring(k.p(0.0, 0.15, 3.35), k.dir(0.1, 0.0, 1.0), 0.95, cfg.pick(0.3, 0.42)), 0.04));
    let cloth = cfg.pick(0.6, 0.9);
    let across = k.dir(1.0, 0.0, 0.0);
    o.push(add(FlatCone::new(k.p(0.0, -0.75, 3.3), k.p(0.35, -1.15, 1.75), 0.6, 0.7, cloth, across), 0.05));

    // it stands on one foot; the other leg is drawn up
    let (stand, lift) = (
        [[-0.5, 0.1, 2.9], [-0.75, -0.8, 1.75], [-0.1, 0.35, 0.75]],
        [[0.6, 0.0, 2.9], [1.7, -1.2, 3.1], [1.9, -0.7, 1.7]],
    );
    for (leg, toe) in [(stand, [0.0, -0.95, -0.45]), (lift, [0.15, -1.0, -0.35])] {
        o.push(add(k.cone(leg[0], leg[1], 0.8, 0.6), 0.2));
        o.push(add(k.cone(leg[1], leg[2], 0.55, r), 0.1));
        let heel = v(leg[2][0], leg[2][1], leg[2][2]);
        o.push(add(k.cone(heel.0, (heel + V3(toe)).0, r, 0.42), 0.1));
        for dx in [-0.42, 0.0, 0.42] {
            let a = heel + V3(toe) * 0.8;
            o.push(add(k.cone(a.0, (a + v(dx, -0.65, -0.1)).0, 0.36, cfg.r_feature(0.3)), 0.08));
        }
    }

    // left arm: the egg on the palm
    let (elbow, palm) = ([2.75, 0.1, 5.8], [3.45, -0.5, 7.25]);
    o.push(add(k.cone([1.05, -0.15, 5.35], elbow, 0.62, r), 0.2));
    o.push(add(k.cone(elbow, palm, r, r), 0.06));
    for (x, y) in [(-0.75, -0.75), (0.85, -0.65), (0.1, 0.95)] {
        o.push(add(k.cone(palm, [3.55 + 1.15 * x, -0.6 + 1.15 * y, 8.2], 0.42, cfg.r_feature(0.33)), 0.06));
    }
    // right arm flung out for balance
    let (elbow, hand) = ([-2.05, 0.2, 5.3], [-3.0, -0.6, 6.5]);
    o.push(add(k.cone([-0.7, -0.15, 5.35], elbow, 0.62, r), 0.2));
    o.push(add(k.cone(elbow, hand, r, r), 0.06));
    for d in [[-0.95, 0.1, 0.25], [-0.45, -0.35, 0.85], [0.3, -0.25, 0.9]] {
        o.push(add(k.cone(hand, (V3(hand) + V3(d)).0, 0.4, cfg.r_feature(0.3)), 0.06));
    }

    // tail, through the bill of the gander
    let g = gander_head();
    let bite = g.p(0.0, -1.45, -0.12);
    let tail = [
        k.p(0.0, 0.6, 3.1),
        v(-1.9, 1.0, STUMP + 2.6),
        v(-3.6, -0.6, STUMP + 1.2),
        bite + v(0.3, 1.5, 0.9),
        bite,
        bite + v(-0.1, -1.4, -0.9),
    ];
    o.push(add(vine(&tail, &[0.85, 0.72, 0.6, 0.5, r, r]), 0.2));

    // the head turned back to the gander, screaming
    let h = Local::new(k.p(0.45, -0.75, 7.2), rot(16.0, 0.0, -38.0), 1.0);
    o.extend([
        add(h.ell([0.0, 0.0, 0.0], [0.98, 1.05, 0.88]), 0.2),
        add(h.cone([0.0, -0.6, 0.0], [0.0, -2.0, -0.12], 0.6, 0.4), 0.15),
        add(h.cone([0.0, -0.3, -0.55], [0.0, -1.55, -1.4], 0.45, 0.33), 0.1),
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([0.5 * s, 0.35, 0.55], [0.65 * s, 1.1, 1.15], 0.38, cfg.r_feature(0.3)), 0.08)); // horn
        o.push(add(h.sphere([0.6 * s, -0.55, 0.42], cfg.pick(0.33, 0.42)), 0.02));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.2 * s, -2.3, 0.05], 0.13), 0.02));
            o.push(add(h.ell_r([0.95 * s, 0.35, -0.1], [0.5, 0.32, 0.45], rot(0.0, 0.0, 25.0 * s)), 0.06)); // frill
        }
    }
    o
}

/// The sack for the loot, with nothing in it, and the gosling that pulls at its cord.
fn sack(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-2.0, -8.0, PH), rot(0.0, 0.0, 4.0), 1.0);
    let n = Arc::new(Noise3::new(0.8, 21));
    let folds = move |p: V3| 0.2 * n.at(p);
    let mut o = vec![
        add(Displace(k.ell([-0.3, 0.0, 0.45], [2.0, 1.45, 0.85]), folds.clone(), 0.3), 0.0),
        add(Displace(k.disc([1.2, 0.0, 0.65], [2.4, 0.0, 0.8], 0.6, 0.95, 0.2), folds, 0.3), 0.3),
        sub(k.sphere([2.75, 0.0, 0.95], 0.65), 0.05),
        add(Ring(k.p(1.4, 0.0, 0.65), k.dir(1.0, 0.0, 0.1), 0.7, cfg.pick(0.3, 0.42)), 0.04),
    ];
    let g = Local::new(v(3.7, -8.3, PH), rot(0.0, 0.0, -90.0) * rot(-8.0, 0.0, 0.0), 1.0);
    o.extend(gosling(cfg, &g, 10.0, 0.0));
    // bill of the gosling: the end of `chick_head` in its frame
    let bill = Local::new(g.p(0.0, -0.85, 2.65), g.r * rot(10.0, 0.0, 0.0), 1.0).p(0.0, -1.05, -0.2);
    let r = cfg.r_haft(0.45);
    let cord = [k.p(1.4, 0.3, 1.35), v(0.6, -8.05, PH + 1.75), bill, bill + v(-0.1, -0.7, -0.6)];
    o.push(add(vine(&cord, &[r; 4]), 0.05));
    o
}

/// The nest: two eggs, and the hollow where the third one lay.
fn nest(cfg: &Cfg) -> Vec<Op> {
    let c = v(4.6, 5.4, PH);
    let mut rng = Rng::new(9);
    let mut o = vec![add(Ellipsoid(c, v(2.2, 2.2, 0.55), M3::ID), 0.0)];
    for (z, r) in [(0.35, 2.1), (0.8, 2.15), (1.2, 2.05)] {
        let axis = v(rng.uniform(-0.08, 0.08), rng.uniform(-0.08, 0.08), 1.0).unit();
        o.push(add(Ring(c + UP * z, axis, r, 0.48), 0.1));
    }
    let r = cfg.r_feature(0.31);
    for i in 0..cfg.choose(18, 10) {
        // straw laid round the rim
        let a = f64::from(i) * 360.0 / cfg.pick(18.0, 10.0) + rng.uniform(-8.0, 8.0);
        let (s, cs) = a.to_radians().sin_cos();
        let p = c + v(2.3 * cs, 2.3 * s, rng.uniform(0.5, 1.4));
        let d = v(-s, cs, rng.uniform(-0.25, 0.35)) * 1.1 + v(cs, s, 0.0) * rng.uniform(-0.1, 0.35);
        o.push(add(Cone(p - d, p + d, r, r), 0.05));
    }
    for (x, y, turn) in [(-0.65, 0.55, 30.0), (0.75, 0.35, -50.0)] {
        o.push(add(Ellipsoid(c + v(x, y, 1.0), v(0.85, 1.1, 0.85), rot(12.0, 0.0, turn)), 0.02));
    }
    o.push(sub(Ellipsoid(c + v(0.0, -1.0, 1.0), v(0.7, 0.6, 0.6), M3::ID), 0.05));
    o
}

/// Two goslings on their way back to the nest; the second one looks up at the thief.
fn brood(cfg: &Cfg) -> Vec<Op> {
    let mut o = gosling(cfg, &Local::new(v(-1.5, 5.6, PH), rot(0.0, 0.0, 88.0), 1.0), 6.0, 0.0);
    o.extend(gosling(cfg, &Local::new(v(-5.3, 5.0, PH), rot(0.0, 0.0, 78.0), 1.0), -28.0, -40.0));
    o
}
