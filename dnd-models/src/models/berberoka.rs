//! Berberoka (#173), Large, 50 mm base: the water ogre of Ilocano, Apayao and Abra folklore. It sucks a pond dry, waits until people
//! come for the stranded fish, and drowns them with the water that it lets go at once. It fears nothing but crabs. This one sits on the
//! bank with the whole pond in its belly and cheeks, and a crab has it by the toe.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::claws;
use crate::kits::folk::{boulder, curve, face, hoop, lock, mix, Local, Mouth};
use crate::kits::folklore::{bare_foot, crab, fish};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::kits::temple_folk::{bare_arm, bare_leg};
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 50.0;
const S: f64 = 1.55;
const TOP: f64 = 3.6;
const FOOT: f64 = 1.9;
/// Where the crab stands: its stone is that high over the floor.
const CRAB: V3 = up(6.7, -15.5, 2.75);
const SEAT: V3 = up(0.0, 8.4, 2.2);

const fn up(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, z + TOP)
}

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: up(0.0, 7.2, 8.0),
        pelvis_rot: v(-6.0, 0.0, 0.0),
        chest_rot: v(2.0, 0.0, 4.0),
        head_rot: v(14.0, 0.0, 14.0),
        head_scale: 1.24,
        leg_mul: 0.9,
        arm_mul: 1.12,
        ankle: Sides(up(-10.2, -9.2, 2.35), up(9.0, -8.0, 5.6)),
        knee_pole: Sides(v(-1.0, -0.3, 0.8), v(1.0, -0.3, 0.8)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.2, -0.8, 0.6)),
        hand: Sides(up(-5.7, 3.2, 22.6), up(6.4, 3.0, 22.6)),
        elbow_pole: Sides(v(-1.0, -0.3, -0.5), v(1.0, -0.3, -0.5)),
        ..Pose::default()
    }
    .solve()
}

/// The empty pond: lines that the falling water left, holes, a bank at the back, the stones, the stranded fish.
fn pond(cfg: &Cfg) -> Vec<Op> {
    let r_top = base_dims(DIAM).2;
    let (big, fine) = (Noise3::new(5.0, 1751), Noise3::new(1.1, 1752));
    let grit = cfg.pick(0.12, 0.05);
    let floor = move |x: f64, y: f64| {
        let p = v(x, y, 0.0);
        let q = (x / 21.0).hypot((y + 9.0) / 16.0) + 0.1 * big.at(p);
        let bank = 2.4 * sculpt::step(0.75, 1.35, q);
        // steps where the water stood for a while
        0.35 + bank + 0.16 * (9.0 * bank).sin() + 0.22 * big.at(p) + grit * fine.at(p)
    };
    let mut o = vec![sculpt::ground(TOP, r_top, 3.6, floor)];
    o.push(add(boulder(SEAT, v(8.0, 6.4, 3.3), M3::ID, 1753), 0.5));
    o.push(add(boulder(up(9.4, -6.6, 1.4), v(3.2, 3.1, 2.7), rot(0.0, 0.0, 20.0), 1754), 0.3));
    o.push(add(boulder(CRAB - UP * 1.75, v(3.7, 3.1, 1.75), rot(0.0, 0.0, -12.0), 1755), 0.3));
    for (i, (x, y, r)) in [(-17.5, 5.0, 2.6), (17.6, 4.6, 2.2), (-13.0, 14.0, 2.4), (12.8, 14.6, 2.8), (-19.6, -2.0, 1.6), (-15.2, -13.4, 1.5), (15.6, -11.8, 1.4)].into_iter().enumerate() {
        o.push(add(boulder(up(x, y, 1.1), v(r, 0.85 * r, 0.8 * r), rot(0.0, 0.0, 37.0 * i as f64), 1760 + i as u64), 0.25));
    }
    // fish lying on their sides, one of them bending with a jump
    for (x, y, z, turn, bend, s) in [(-3.2, -15.6, 0.95, 62.0, 0.8, 0.95), (1.0, -10.2, 0.9, -48.0, -0.9, 0.85), (-9.6, -17.0, 0.85, 140.0, 0.5, 0.75)] {
        o.extend(fish(cfg, &Local(up(x, y, z), rot(0.0, 0.0, turn) * rot(0.0, 82.0, 0.0), s), bend));
    }
    // lily pads that have come to rest on the mud
    for (x, y, r, a) in [(0.6, -19.4, 2.3, 30.0), (-6.4, -11.8, 2.0, 200.0), (13.6, -15.6, 2.0, 120.0), (-19.4, -7.6, 1.8, 80.0)] {
        let c = up(x, y, 0.72);
        let d = rot(0.0, 0.0, a) * v(1.0, 0.0, 0.0);
        let t = cfg.pick(0.36, 0.5);
        o.push(add(sculpt::disc(c - UP * 0.5, c + UP * t, 0.75 * r, r, 0.1), 0.05));
        o.push(sub(Cone(c + d * (0.35 * r) + UP * (t + 0.15), c + d * (1.15 * r) + UP * (t + 0.15), 0.12, 0.55), 0.03));
        if !cfg.fdm {
            for k in 1..7 {
                let e = rot(0.0, 0.0, a + 51.4 * k as f64) * v(0.88 * r, 0.0, t);
                o.push(add(Cone(c + UP * t, c + e, 0.16, 0.12), 0.06));
            }
        }
    }
    // bulrushes on the bank
    for (x, y, h, lean) in [(-15.4, 10.6, 15.0, -0.06), (-17.0, 8.8, 12.0, -0.09), (-13.6, 12.4, 12.8, 0.03), (16.2, 10.4, 13.0, 0.05)] {
        let p = |t: f64| up(x + lean * h * t, y, 1.2 + h * t);
        let r = cfg.r_haft(0.5);
        o.push(add(Cone(p(0.0), p(1.0), r * 1.15, r), 0.15));
        o.push(add(Cone(p(0.7), p(0.93), 0.98, 0.94), 0.08));
        for s in [-1.0, 1.0] {
            let leaf = [p(0.0), p(0.3) + v(1.0 * s, 0.4, 0.0), p(0.5) + v(2.5 * s, 0.7, 0.0), p(0.42) + v(3.7 * s, 0.9, 0.0)];
            o.push(add(curve(&leaf, &[0.7, 0.6, 0.52, cfg.tip(0.42)]), 0.15));
        }
    }
    o
}

/// The belly holds the pond. Scales on the shoulders and shins, weed round the hips.
fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 2.0, 1.12);
    let sag = Noise3::new(3.2, 1756);
    let belly = up(0.0, 2.6, 12.8);
    let ripple = cfg.pick(0.12, 0.08);
    let drum = Displace(Ellipsoid(belly, v(9.0, 8.4, 8.0), rot(-8.0, 0.0, 0.0)), move |p: V3| {
        // the water moves inside
        ripple * (1.5 * p[2] + 0.8 * (0.5 * p[0]).sin()).sin() + 0.18 * sag.at(p)
    }, 0.35);
    o.push(add(drum, 1.6));
    o.push(sub(Sphere(belly + v(0.0, -8.75, -1.2), 0.85), 0.4));
    o.push(add(Sphere(belly + v(0.0, -8.05, -1.25), 0.5), 0.12));
    for s in [-1.0, 1.0] {
        o.extend(bare_leg([j.hip[s], j.knee[s], j.ankle[s]], v(0.0, 1.0, -0.4), 1.12 * S));
        let sole = if s < 0.0 { UP } else { v(0.1, 0.6, 0.8) };
        bare_foot(cfg, &mut o, j.ankle[s], j.toe[s], sole, s, FOOT, 0.3);
        o.extend(bare_arm(cfg, [j.sh[s], j.elbow[s], j.wrist[s]], 1.12 * S, 0.0));
        // both hands on the cheeks
        let w = j.wrist[s];
        let cheek = Local(j.head, j.rh, j.hs).p(1.7 * s, -1.2, -0.6);
        let palm = (cheek - j.hand[s]).with_z(0.0).unit();
        o.push(add(Cone(w, j.hand[s], 0.95, 0.9), 0.3));
        claws::hand(cfg, &mut o, j.hand[s] - UP * 0.3, v(-0.12 * s, -0.12, 1.0), palm, 1.5, 15.0, 14.0, 0.7, 20.0);
        // scales
        for (a, b, r) in [(j.sh[s], j.elbow[s], 1.75), (j.knee[s], j.ankle[s], 1.45)] {
            let d = (b - a).unit();
            let out = v(s, -0.5, 0.35).perp(d).unit();
            let side = d.cross(out);
            for row in 0..cfg.choose(5, 3) {
                let t = if cfg.fdm { 0.12 + 0.2 * row as f64 } else { 0.08 + 0.12 * row as f64 };
                for k in -1..=1 {
                    let q = 0.75 * (k as f64 + 0.5 * (row % 2) as f64 - 0.25);
                    let n = out * q.cos() + side * q.sin();
                    let c = mix(a, b, t) + n * r;
                    o.push(add(Ellipsoid(c, v(0.68, 0.36, 0.85), M3([n.cross(d), n, d])), 0.1));
                }
            }
        }
    }
    // skirt of pond weed
    let c = j.pelvis + UP * 1.2;
    for a in linspace(-150.0, 150.0, cfg.choose(17, 9)) {
        let (n, k) = f64::to_radians(a + 180.0).sin_cos();
        let q = |r: f64, z: f64| c + v(r * n, -0.8 * r * k, z);
        o.push(add(curve(&[q(5.0, 0.6), q(6.4, -1.2), q(6.7 + 0.4 * (3.0 * a).sin(), -4.0)], &[0.7, 0.85, cfg.pick(0.42, 0.55)]), 0.25));
    }
    o
}


/// Cheeks full to bursting, eyes on the crab, hair full of weed, water at the corners of the mouth.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.chest + j.rc * v(0.0, 0.4, 3.6), l.p(0.0, 0.4, -1.3), 2.3, 1.9), 0.6)];
    o.extend(face(cfg, &l, Mouth::Purse, (0.14, -0.14), (0.25, 0.68), 0.0));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.42, -1.25, -0.95], [1.12, 1.15, 0.98]), 0.3));
        // eyes start from their sockets
        o.push(add(l.sphere([s * 0.74, -1.88, 0.2], 0.55), 0.03));
        o.push(sub(l.sphere([s * 0.72 + 0.16, -2.44, 0.04], cfg.pick(0.17, 0.2)), 0.02));
        o.push(add(l.tube(&[[s * 0.2, -2.12, 1.15], [s * 0.75, -2.0, 1.2], [s * 1.45, -1.55, 0.7]], &[0.3]), 0.15)); // brows, up in the middle
        // tusks out of the lower lip
        o.push(add(l.cone([s * 0.42, -2.1, -1.5], [s * 0.6, -2.42, -0.82], 0.24, cfg.tip(0.1) / l.s), 0.05));
        // pointed ears
        o.push(add(l.tube(&[[s * 1.9, 0.2, -0.1], [s * 2.7, 0.6, 0.4], [s * 3.3, 0.9, 1.0]], &[0.6, 0.45, 0.22]), 0.15));
        // a thread of water from each corner of the mouth down to the breast
        let line = [[s * 0.35, -2.2, -1.35], [s * 0.6, -2.0, -2.1], [s * 0.7, -1.5, -2.8]];
        o.push(add(l.tube(&line, &[cfg.pick(0.17, 0.27), 0.22, 0.28]), 0.12));
        o.push(add(l.sphere([s * 0.68, -1.75, -2.55], 0.32), 0.12));
    }
    let n = cfg.choose(15, 9);
    for (i, a) in linspace(-140.0, 140.0, n).enumerate() {
        let (sn, c) = f64::to_radians(a + 180.0).sin_cos();
        let long = 1.0 + 0.25 * (2.3 * i as f64).sin();
        let p = [[0.5 * sn, 0.2 - 0.5 * c, 2.35], [1.75 * sn, 0.2 - 1.85 * c, 1.6], [2.15 * sn, 0.3 - 2.3 * c, -0.2], [2.3 * sn, 0.4 - 2.5 * c, -1.9 * long]];
        // the hair leaves the ears and the hands free
        let p = if a.abs() > 95.0 { &p[..3] } else { &p[..] };
        o.extend(lock(cfg, &l, p, [c, sn, 0.0], 0.42, 3, (0.34, 0.24), 0.12));
    }
    // a lily has stayed on its head
    let c = l.p(0.3, 0.2, 2.45);
    o.push(add(sculpt::disc(c, c + UP * 0.55, 1.5, 1.95, 0.1), 0.1));
    for a in linspace(0.0, 288.0, 5) {
        let d = rot(0.0, 0.0, a) * v(1.0, 0.0, 0.0);
        let e = c + UP * 0.5;
        o.push(add(Cone(e + d * 0.25, e + d * 0.95 + UP * 0.85, 0.45, cfg.pick(0.26, 0.45)), 0.06));
    }
    o.push(add(Sphere(c + UP * 0.9, 0.45), 0.05));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = pond(cfg);
    ops.extend(body(cfg, &j));
    ops.extend(head(cfg, &j));
    ops.extend(crab(cfg, &Local(CRAB, rot(0.0, 0.0, 180.0), 1.7)));
    // a string of teeth of those who came for the fish
    let l = Local(j.chest, j.rc, S);
    necklace(cfg, &mut ops, &l);
    figure(sculpt::finish(cfg, DIAM, 0.13, 0.0, &ops)?, &[("top", j.crown[2] - TOP)])
}

fn necklace(cfg: &Cfg, o: &mut Vec<Op>, l: &Local) {
    for x in linspace(-1.6, 1.6, cfg.choose(7, 5)) {
        let (y, z) = (-2.45 + 0.28 * x * x, 1.9 + 0.32 * x * x);
        o.push(add(union![0.1; l.sphere([x, y, z], 0.3), l.cone([x, y, z], [x, y - 0.15, z - 0.75], 0.27, 0.2)], 0.05));
    }
    o.push(add(hoop(l.p(0.0, -0.2, 2.9), l.dir(0.0, -0.45, 1.0), 2.35 * l.s, cfg.pick(0.35, 0.5)), 0.1));
}
