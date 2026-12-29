//! Aswang (#173), Medium, 25 mm base: the shape-shifting vampire of Philippine folklore, a beautiful woman by day. At night she
//! crouches on the ridge of a thatched roof and lets her long tubular tongue down through a hole in the thatch. The cat
//! beside her has no tail: it is another aswang in disguise, and it is waiting for its turn.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::claws;
use crate::kits::drow_folk::long_hair;
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::folklore::{bar, bare_foot};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::temple_folk::bare_arm;
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const S: f64 = 0.9;
/// Height of the ridge over the base top, and how far the roof falls for each mm beside it.
const RIDGE: f64 = 6.9;
const FALL: f64 = 0.62;
/// Where the tongue goes through the thatch.
const HOLE: [f64; 2] = [0.0, -7.0];

/// Height of the thatch (without its straws) over (x, y).
fn roof(y: f64) -> f64 {
    RIDGE - FALL * (y.hypot(0.6) - 0.6)
}

/// Point `lift` mm out of the front slope, and that direction.
fn on_roof(x: f64, y: f64, lift: f64) -> V3 {
    at(x, y, roof(y)) + out() * lift
}

fn out() -> V3 {
    v(0.0, -FALL, 1.0).unit()
}

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 1.6, 10.3),
        pelvis_rot: v(30.0, 0.0, 0.0),
        chest_rot: v(20.0, 0.0, 0.0),
        head_rot: v(-10.0, 0.0, 0.0),
        arm_mul: 1.2,
        ankle: Sides(on_roof(-3.0, -1.6, 0.92), on_roof(3.0, -1.6, 0.92)),
        knee_pole: Sides(v(-0.7, -0.5, 0.9), v(0.7, -0.5, 0.9)),
        hand: Sides(on_roof(-5.2, -4.3, 0.42), on_roof(5.2, -4.3, 0.42)),
        elbow_pole: Sides(v(-1.0, 0.5, 0.1), v(1.0, 0.5, 0.1)),
        ..Pose::default()
    }
    .solve()
}

/// Thatch in courses on both slopes, the ridge pole and its lashings.
fn house(cfg: &Cfg) -> Vec<Op> {
    let r_top = base_dims(DIAM).2 - 0.4;
    let wild = Noise3::new(1.7, 1731);
    let (deep, wide) = cfg.choose((0.14, 0.72), (0.12, 1.15));
    let thatch = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let n = wild.at(v(x, 0.4 * y, 0.0));
        // each course lies on the next lower one
        let course = ((y.abs() + 0.25 * n) / 2.7).fract();
        let straw = deep * (TAU * (x + 0.35 * n) / wide).sin();
        let h = roof(y) + 0.42 * course - 0.2 + straw;
        ((p[2] - H - h) * 0.8).max(x.hypot(y) - r_top)
    };
    let mut o = vec![add(Func(thatch, v(-r_top, -r_top, H - 0.7), v(r_top, r_top, H + RIDGE + 0.8)), 0.0)];
    let r = 0.78;
    o.push(add(Cone(at(-10.9, 0.0, RIDGE + 0.35), at(10.9, 0.0, RIDGE + 0.35), r, r), 0.05));
    for x in [-9.6, -4.9, 4.9, 9.6] {
        for t in [-0.22, 0.22] {
            o.push(add(hoop(at(x + t, 0.0, RIDGE + 0.35), v(1.0, 1.6 * t, 0.0), r + 0.08, cfg.pick(0.27, 0.4)), 0.04));
        }
        // canes that hold the thatch down
        for s in [-1.0, 1.0] {
            let y = 5.6 * s;
            o.push(add(bar(cfg, at(x, 0.6 * s, RIDGE), at(x + 0.2, y, roof(y) + 0.25), 0.42), 0.05));
        }
    }
    o.push(sub(Sphere(at(HOLE[0], HOLE[1], roof(HOLE[1]) + 0.2), 1.25), 0.2));
    // straws bent up round the hole
    for (i, a) in round(cfg.choose(9, 6), 0.3).enumerate() {
        let q = |r: f64, z: f64| at(HOLE[0] + r * a.sin(), HOLE[1] - r * a.cos(), roof(HOLE[1] - r * a.cos()) + z);
        let tip = 0.9 + 0.35 * (2.3 * i as f64).sin();
        o.push(add(bar(cfg, q(1.7, -0.2), q(1.35, tip), 0.3), 0.06));
    }
    o
}

fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.1, 0.82);
    // the wrapped skirt, drawn tight between the knees
    let mid = mix(j.knee[-1.0], j.knee[1.0], 0.5);
    let along = mid - j.pelvis;
    let half = 0.5 * (j.knee[1.0][0] - j.knee[-1.0][0]);
    let x = v(1.0, 0.0, 0.0);
    let w = along.perp(x).unit();
    o.push(add(Ellipsoid(mix(j.pelvis, mid, 0.55), v(half, 0.62 * along.len(), 0.8), M3([x, w, x.cross(w)])), 0.6));
    for s in [-1.0, 1.0] {
        o.extend(pose::leg(j, s, 1.0));
        // hem under the knee
        let (k, a) = (j.knee[s], j.ankle[s]);
        o.push(add(hoop(mix(k, a, 0.2), a - k, 0.98 * S, cfg.pick(0.3, 0.42)), 0.12));
        bare_foot(cfg, &mut o, a, v(0.15 * s, -1.0, -FALL), out(), s, S, 0.35);
        o.extend(bare_arm(cfg, [j.sh[s], j.elbow[s], j.wrist[s]], S, 1.0));
        let down = v(0.12 * s, -1.0, -FALL).unit();
        o.push(add(Cone(j.wrist[s], j.hand[s], 0.5, 0.46), 0.15));
        claws::hand(cfg, &mut o, j.hand[s] - down * 0.3, down, -out(), 0.95, 13.0, 12.0, 0.9, 16.0);
    }
    // breast cloth, wound round
    let c = |x: f64, y: f64, z: f64| j.chest + j.rc * (v(x, y, z) * S);
    o.push(add(Ellipsoid(c(0.0, -0.1, 0.45), v(2.95, 2.5, 1.55) * S, j.rc), 0.15));
    for (z, tilt) in [(-0.35, 0.12), (0.45, -0.1), (1.2, 0.08)] {
        o.push(add(hoop(c(0.0, -0.1, z), j.rc * v(tilt, 0.0, 1.0), 2.45 * S, cfg.pick(0.27, 0.4)), 0.12));
    }
    // folds of the skirt over the lap, and its roll at the waist
    for x in [-0.55, -0.2, 0.2, 0.55] {
        let p = |t: f64, k: f64| mix(j.pelvis, mid, t) + v(x * half * k, 0.0, 0.0) + UP * 0.85;
        o.push(add(curve(&[p(0.35, 0.5), p(0.7, 0.9), p(1.05, 1.1)], &[0.2, cfg.pick(0.34, 0.45), 0.25]), 0.2));
    }
    let waist = j.pelvis + j.rp * (UP * (2.1 * S));
    o.push(add(Ellipsoid(waist, v(2.75, 2.15, 0.55) * S, j.rp), 0.15));
    o
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let look = Woman { look: (0.0, -0.16), brows: [0.25, 0.25], nose: (0.45, 0.24), broad: 0.94, mouth: [[-0.55, -1.98, -1.3], [-0.2, -2.12, -1.34], [0.2, -2.12, -1.34], [0.55, -1.98, -1.3]] };
    let mut o = woman(cfg, &l, &look);
    o.extend(long_hair(cfg, &l, 118.0, -5.2));
    // the lips close round the tongue
    o.push(add(l.ell([0.0, -1.98, -1.35], [0.62, 0.42, 0.46]), 0.12));
    let from = l.p(0.0, -1.6, -1.35);
    let lip = l.p(0.0, -2.5, -1.45);
    let hole = at(HOLE[0], HOLE[1], roof(HOLE[1]));
    let (dz, r) = (lip[2] - hole[2], cfg.pick(0.46, 0.58));
    let q = |x: f64, y: f64, t: f64| v(x, hole[1] + y, hole[2] + dz * t);
    let line = [from, lip, q(0.35, -0.35, 0.78), q(-0.5, 0.05, 0.52), q(0.45, -0.1, 0.26), q(0.0, 0.0, 0.0), q(0.0, 0.1, -0.15)];
    o.push(add(curve(&line, &[r + 0.08, r + 0.04, r]), 0.08));
    // rings of the tube
    if !cfg.fdm {
        let p = spline(&line, 6);
        for i in (8..p.len() - 6).step_by(2) {
            o.push(add(hoop(p[i], p[i + 1] - p[i - 1], r - 0.04, 0.14), 0.04));
        }
    }
    o
}

/// Cat without a tail, sitting on the ridge and looking at the hole.
fn cat(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-7.4, -0.1, RIDGE + 0.95), rot(0.0, 0.0, 38.0), 0.95);
    let mut o = vec![
        add(l.ell([0.0, 0.35, 1.0], [1.15, 1.3, 1.2]), 0.12),
        add(l.ell([0.0, -0.3, 2.1], [0.85, 0.85, 1.3]), 0.35),
        // the stump
        add(l.sphere([0.0, 1.55, 0.75], 0.42), 0.15),
    ];
    let h = Local(l.p(0.0, -0.75, 3.85), l.r * rot(16.0, 0.0, 0.0), 0.95);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.12, 0.98, 0.95]), 0.2));
    o.push(add(h.ell([0.0, -0.85, -0.32], [0.56, 0.42, 0.36]), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([s * 0.62, 0.1, 0.55], [s * 0.95, 0.1, 1.45], 0.5, cfg.pick(0.24, 0.46)), 0.1));
        o.push(add(h.sphere([s * 0.45, -0.75, 0.18], cfg.pick(0.29, 0.34)), 0.03));
        if !cfg.fdm {
            // upright slits
            o.push(sub(h.cone([s * 0.47, -1.05, 0.02], [s * 0.47, -1.05, 0.34], 0.09, 0.09), 0.02));
        }
        o.push(add(l.cone([s * 0.45, -0.75, 1.9], [s * 0.45, -1.15, 0.0], 0.46, 0.42), 0.1));
        o.push(add(l.ell([s * 0.45, -1.35, -0.15], [0.42, 0.6, 0.38]), 0.08));
        o.push(add(l.ell([s * 0.95, 0.1, 0.45], [0.55, 1.0, 0.75]), 0.12)); // haunches
    }
    o.push(add(Cone(l.p(0.0, 0.2, 0.5), l.p(0.0, 0.2, -0.9), 0.9, 0.9), 0.1)); // sits down on the pole
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = house(cfg);
    ops.extend(body(cfg, &j));
    ops.extend(head(cfg, &j));
    ops.extend(cat(cfg));
    // claw marks beside her right hand
    if !cfg.fdm {
        for x in linspace(-8.6, -7.4, 3) {
            ops.push(sub(curve(&[on_roof(x, -3.6, 0.1), on_roof(x - 0.3, -5.6, 0.1)], &[0.2, 0.14]), 0.05));
        }
    }
    figure(finish(cfg, field(cfg, &ops, 0.11), DIAM)?, &[("top", j.crown[2] - H)])
}
