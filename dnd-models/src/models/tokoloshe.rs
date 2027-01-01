//! Tokoloshe (#174), Small, 25 mm base: the hairy, dwarf-like water spirit of Nguni mythology (South African folklore), known to bite off
//! the toes of sleepers. People raise their beds on bricks against it. This bed stands on three bricks a leg, which is almost enough: a finger to
//! its lips, the tokoloshe reaches up behind its back for the feet that stick out over the edge.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::claws;
use crate::kits::folk::*;
use crate::kits::folklore::{bare_foot, coat, earth};
use crate::kits::place;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const S: f64 = 0.58;
/// Underside of the bed, and the front edge of its mattress.
const BED: f64 = 15.6;
const EDGE: f64 = -0.4;
/// The heels of the sleeper lie on the edge.
const HEELS: [f64; 2] = [-4.6, -1.7];

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.6, -4.9, 6.0),
        pelvis_rot: v(6.0, 0.0, 0.0),
        chest_rot: v(4.0, -6.0, 10.0),
        head_rot: v(4.0, 6.0, -6.0),
        head_scale: 1.55,
        arm_mul: 1.5,
        leg_mul: 0.78,
        span_mul: 1.05,
        ankle: Sides(at(-1.3, -4.7, 1.55), at(2.6, -5.0, 1.3)),
        knee_pole: Sides(v(-0.6, -1.0, 0.1), v(0.6, -1.0, 0.1)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        hand: Sides(at(-4.3, -2.6, 18.2), at(2.2, -8.6, 11.0)),
        elbow_pole: Sides(v(-1.0, -0.2, 0.0), v(1.0, 0.1, -0.7)),
        ..Pose::default()
    }
    .solve()
}

/// The bed on its bricks, with the sleeper's feet.
fn bed(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    // four legs, three bricks under each, none laid quite straight
    for (i, (x, y)) in [(-7.6, 1.2), (7.6, 1.2), (-5.6, 8.0), (5.6, 8.0)].into_iter().enumerate() {
        for k in 0..3 {
            let turn = 14.0 * (2.3 * (i * 3 + k) as f64).sin();
            let c = at(x, y, 0.95 + 1.55 * k as f64);
            o.push(add(Cuboid(c, v(1.75, 1.15, 0.72), 0.12, rot(0.0, 0.0, turn)), 0.0));
            if k < 2 {
                o.push(add(Cuboid(c + UP * 0.78, v(1.4, 0.85, 0.3), 0.05, rot(0.0, 0.0, turn)), 0.0)); // clay between them
            }
        }
        o.push(add(place::Disc { a: at(x, y, 4.4), b: at(x, y, BED + 0.4), ra: 0.72, rb: 0.95, ease: 0.1 }, 0.05));
        o.push(add(hoop(at(x, y, 7.0), UP, 0.82, cfg.pick(0.32, 0.45)), 0.06));
    }
    // frame and mattress; `finish` cuts them to the outline of the base
    let (y0, y1) = (EDGE + 0.5, 13.0);
    let mid = 0.5 * (y0 + y1);
    let half = 0.5 * (y1 - y0);
    o.push(add(Cuboid(at(0.0, mid, BED + 0.75), v(12.5, half, 0.75), 0.15, M3::ID), 0.05));
    let tick = move |p: V3| {
        let z = p[2] - H - BED - 2.6;
        // stuffed: the sides swell, the seams are drawn in
        let swell = 0.35 * (1.0 - (z / 1.2).powi(2)).max(0.0);
        let q = smax((EDGE + 0.35 - swell) - p[1], z.abs() - 1.25 + 0.1 * (1.7 * p[0]).cos(), 0.6);
        smax(q, p[0].abs() - 11.4, 0.6)
    };
    o.push(add(Func(tick, at(-12.0, EDGE - 0.4, BED + 1.0), at(12.0, 12.6, BED + 4.4)), 0.08));
    for z in [BED + 1.5, BED + 3.7] {
        o.push(add(Cone(at(-9.8, EDGE + 0.42, z), at(9.8, EDGE + 0.42, z), cfg.pick(0.3, 0.45), cfg.pick(0.3, 0.45)), 0.06));
    }
    // blanket over the sleeper's legs, with folds, too short by a hand's breadth
    let top = BED + 3.8;
    for (x, dx) in HEELS.into_iter().zip([-0.35, 0.35]) {
        o.push(add(Cone(at(x, 1.2, top + 0.75), at(x + dx, 3.6, top + 0.9), 0.82, 1.0), 0.3));
        o.push(add(Cone(at(x + dx, 3.2, top + 0.7), at(x + 2.0 * dx, 11.0, top + 0.9), 1.6, 2.1), 0.8));
        // feet: heel on the edge, toes up, soles to the front
        let a = at(x, EDGE + 0.95, top + 0.9);
        bare_foot(cfg, &mut o, a, v(0.35 * dx, -0.12, 1.0), v(0.0, 1.0, 0.12), dx.signum() * -1.0, 1.02, 0.0);
    }
    let hem: Vec<V3> = linspace(-8.0, 3.4, 15)
        .map(|x| {
            let near = HEELS.iter().map(|h| (-((x - h) / 1.5).powi(2)).exp()).sum::<f64>();
            at(x, 3.0 + 0.3 * (2.0 * x).sin(), top + 0.25 + 1.9 * near.min(1.0))
        })
        .collect();
    o.push(add(curve(&hem, &[cfg.pick(0.5, 0.58)]), 0.25));
    o.push(add(Ellipsoid(at(-2.6, 7.6, top), v(6.4, 5.2, 1.5), M3::ID), 0.8));
    o
}

fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 1.5, 0.95);
    for s in [-1.0, 1.0] {
        o.extend(pose::leg(j, s, 0.92));
        bare_foot(cfg, &mut o, j.ankle[s], j.toe[s], UP, s, 0.95, 0.35);
        o.extend(pose::arm(j, s, 0.95, true));
    }
    // right hand: open claws, just under the toes
    let (e, w) = (j.elbow[-1.0], j.hand[-1.0]);
    o.push(add(Cone(j.wrist[-1.0], w, cfg.tip(0.45), cfg.tip(0.42)), 0.15));
    claws::hand(cfg, &mut o, w - (w - e).unit() * 0.2, v(0.25, 0.25, 1.0), v(0.3, 1.0, 0.0), 0.95, 16.0, 26.0, 0.8, 30.0);
    // left hand: a fist, one finger at the lips
    let h = j.hand[1.0];
    let l = Local(j.head, j.rh, j.hs);
    let lips = l.p(0.12, -2.62, -1.2);
    o.push(add(Cone(j.wrist[1.0], h, 0.45, 0.45), 0.15));
    o.push(add(Ellipsoid(h, v(0.72, 0.66, 0.78), M3::ID), 0.15));
    let r = cfg.pick(0.31, 0.5);
    o.push(add(curve(&[h + v(-0.2, 0.0, 0.3), mix(h, lips, 0.55) + v(0.0, -0.35, -0.1), lips, lips + v(-0.05, 0.12, 0.8)], &[r + 0.05, r + 0.02, r, r]), 0.08));
    for z in cfg.choose(vec![-0.42, 0.0, 0.42], vec![-0.3, 0.4]) {
        let k = cfg.pick(0.3, 0.45);
        o.push(add(Cone(h + v(-0.45, -0.5, z), h + v(0.3, -0.68, z), k, k), 0.06));
    }
    // a belt of hide with the flap of a skin
    let c = j.pelvis + j.rp * (UP * (1.0 * S));
    o.push(add(Ellipsoid(c, v(3.3, 2.65, 0.6) * S, j.rp), 0.1));
    for x in [-0.55, 0.0, 0.55] {
        let q = |y: f64, z: f64| c + v(x, y, z);
        o.push(add(curve(&[q(-1.45, 0.0), q(-1.85, -0.9), q(-1.8, -2.3 + 0.4 * x.abs())], &[0.4, 0.42, cfg.pick(0.32, 0.5)]), 0.1));
    }
    o
}

/// Hollow eyes, wide grin round the finger, big ears, tousled hair.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.chest + j.rc * v(0.0, 0.2, 1.1), l.p(0.0, 0.3, -1.2), 0.9, 0.95), 0.3)];
    o.extend(face(cfg, &l, Mouth::Purse, (0.0, 0.0), (0.35, 0.72), 0.0));
    for s in [-1.0, 1.0] {
        // the witch doctor has put out the eyes: deep, dark sockets under a heavy brow
        o.push(sub(l.ell([s * 0.76, -2.0, 0.08], [0.46, 0.75, 0.44]), 0.08));
        o.push(add(l.tube(&[[s * 0.1, -2.12, 0.5], [s * 0.75, -2.15, 0.72], [s * 1.5, -1.65, 0.55]], &[cfg.pick(0.36, 0.44)]), 0.12));
        o.push(add(l.ell_r([s * 2.35, 0.2, 0.1], [cfg.pick(0.38, 0.55), 0.9, 1.15], rot(-10.0, 0.0, s * 30.0)), 0.12));
        o.push(sub(l.ell_r([s * 2.62, -0.1, 0.1], [0.24, 0.5, 0.7], rot(-10.0, 0.0, s * 30.0)), 0.08));
        // folds from the nose to the corners of the grin
        o.push(add(l.tube(&[[s * 0.6, -2.0, -0.75], [s * 1.15, -1.85, -1.1], [s * 1.2, -1.5, -1.7]], &[cfg.pick(0.24, 0.36)]), 0.12));
    }
    for (i, a) in linspace(-150.0, 150.0, cfg.choose(13, 8)).enumerate() {
        let (sn, c) = f64::to_radians(a + 180.0).sin_cos();
        let up = 0.35 * (1.9 * i as f64).sin();
        let tip = [2.55 * sn, 0.3 - 2.55 * c, 1.7 + up];
        o.extend(lock(cfg, &l, &[[0.6 * sn, 0.3 - 0.6 * c, 2.1], [1.6 * sn, 0.3 - 1.6 * c, 2.1 + up], tip], [c, sn, 0.0], 0.42, 3, (0.4, 0.27), 0.12));
    }
    o
}

/// Swept floor, the calabash he drinks from to become invisible, and the pebbles that do the same.
fn hut(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![ground(base_dims(DIAM).2, 1.2, earth(cfg, 1741))];
    let c = at(-6.3, -5.6, 1.3);
    o.push(add(union![0.5; Ellipsoid(c, v(1.7, 1.7, 1.5), M3::ID), Cone(c + UP * 1.0, c + v(0.5, -0.2, 3.2), 0.72, 0.55)], 0.1));
    o.push(add(hoop(c + v(0.5, -0.2, 3.25), v(0.15, -0.05, 1.0), 0.48, cfg.pick(0.27, 0.36)), 0.05));
    o.push(sub(Cone(c + v(0.45, -0.18, 2.7), c + v(0.55, -0.2, 3.8), 0.36, 0.42), 0.05));
    o.push(add(curve(&[c + v(-1.6, -0.3, 0.4), c + v(-1.2, -0.9, 1.6), c + v(-0.2, -0.75, 2.4)], &[cfg.pick(0.27, 0.42)]), 0.05));
    for (i, (x, y, r)) in [(5.6, -7.2, 0.75), (6.9, -6.2, 0.55), (4.6, -8.6, 0.5), (-3.8, -8.8, 0.5)].into_iter().enumerate() {
        o.push(add(Ellipsoid(at(x, y, 0.55), v(r, 0.8 * r, 0.7 * r), rot(0.0, 0.0, 40.0 * i as f64)), 0.08));
    }
    // a stone to stand on, under his right foot
    o.push(add(boulder(at(-1.3, -5.3, 0.15), v(1.7, 2.3, 0.6), M3::ID, 1742), 0.1));
    o.push(add(Sphere(at(2.6, -5.4, 0.2), 0.7), 0.1));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = hut(cfg);
    ops.extend(bed(cfg));
    let mut own = body(cfg, &j);
    own.extend(head(cfg, &j));
    ops.extend(own);
    let mut f = field(cfg, &ops, 0.1);
    let mut limbs = vec![(j.pelvis, j.chest + j.rc * v(0.0, 0.0, 1.0))];
    for s in [-1.0, 1.0] {
        limbs.extend([(j.sh[s], j.elbow[s]), (j.elbow[s], j.wrist[s]), (j.hip[s], j.knee[s]), (j.knee[s], j.ankle[s])]);
    }
    // hair everywhere below the neck, but not on the bed, the belt and the hands
    let (waist, neck) = (j.pelvis[2] + 1.2 * S, j.neck[2] - 0.6);
    let lip = j.hand[1.0];
    coat(cfg, &mut f, &limbs, 0.95, (0.3, 1.25), 1743, |p| {
        p[1] < EDGE - 1.0 && p[2] > H + 1.6 && p[2] < H + BED - 1.0 && (p[2] - waist).abs() > 0.5 && (p[2] < neck || p[0] < -2.4) && (p - lip).len() > 1.6
    });
    figure(finish(cfg, f, DIAM)?, &[("top", j.crown[2] - H)])
}
