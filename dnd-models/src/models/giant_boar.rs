//! Giant Boar (#1088), Large, 50 mm base: the hunter has fled, and the sounder shares out what he left. The old boar paws
//! the ground, a snapped boar spear in his shoulder and the seat of the hunter's breeches on his left tusk. One piglet has
//! put on the hunter's helmet, one drags his boot away, and one sleeps on its father's back.
use crate::bases::{base_dims, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::boar;
use crate::kits::common::{mushroom, on_base};
use crate::kits::deer::grass;
use crate::kits::dino::fern;
use crate::kits::foliage::Leaf;
use crate::kits::fur::{first_hit, fur_pass, LockFur};
use crate::kits::limbs::limb;
use crate::kits::parts::{sheet, surface_groove, Boulder};
use crate::kits::place::Local;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const H: f64 = 3.6; // height of the base
const SEED: u64 = 10882;
/// The beast is laid out at the size of the Boar and scaled by this; his head is a little larger.
const S: f64 = 1.6;
const HEAD: f64 = 1.08 * S;
/// How far he stands behind the middle of the base, so that the snout stays over it.
const BACK: f64 = 1.2;

/// A point of the beast, in the Boar's millimeters above the base top.
fn beast(x: f64, y: f64, z: f64) -> V3 {
    v(x * S, y * S + BACK, H + z * S)
}

/// A point of the ground, z above the base top.
fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// The head's frame: it looks along local -y, up is z. He looks a little down and to his left.
fn head_frame() -> Local {
    Local::new(beast(0.25, -5.6, 11.9), rot(20.0, 0.0, 16.0), HEAD)
}

/// A leg: shoulder or hip, elbow or knee, carpus or hock, fetlock and coronet; radii there; muscles as (middle, radii, turn
/// about X); the middle of the sole, the way the toes point and the upper side of the hoof.
struct Leg {
    joints: [V3; 5],
    r: [f64; 5],
    muscles: Vec<(V3, V3, f64)>,
    hoof: [V3; 3],
    hind: bool,
}

fn legs() -> [Leg; 4] {
    let ahead = v(0.0, -1.0, 0.0);
    let fore = [2.0, 1.35, 0.72, 0.58, 0.54];
    let hind = [2.1, 1.5, 0.74, 0.58, 0.54];
    let q = beast;
    [
        // right fore, lifted to paw the ground, the toe hanging
        Leg {
            joints: [q(-2.15, -1.9, 8.05), q(-2.35, -3.2, 5.5), q(-2.25, -5.3, 4.5), q(-2.2, -4.9, 2.6), q(-2.15, -4.55, 2.0)],
            r: fore,
            muscles: vec![(q(-2.3, -2.5, 6.6), v(1.15, 1.25, 1.7), -30.0)],
            hoof: [q(-2.13, -4.12, 1.4), v(0.0, -0.5, -0.866), v(0.0, -0.866, 0.5)],
            hind: false,
        },
        // left fore
        Leg {
            joints: [q(2.15, -1.8, 8.05), q(2.35, -1.9, 5.1), q(2.25, -2.6, 2.9), q(2.15, -2.75, 1.3), q(2.15, -3.15, 0.7)],
            r: fore,
            muscles: vec![(q(2.3, -1.8, 6.4), v(1.15, 1.25, 1.7), -5.0)],
            hoof: [q(2.15, -3.45, 0.03), ahead, UP],
            hind: false,
        },
        // right hind
        Leg {
            joints: [q(-1.95, 6.1, 8.65), q(-2.15, 4.9, 5.65), q(-2.1, 8.2, 3.3), q(-2.05, 8.3, 1.35), q(-2.05, 8.0, 0.7)],
            r: hind,
            muscles: vec![(q(-2.15, 5.3, 7.1), v(1.1, 1.5, 1.8), -28.0), (q(-2.15, 5.9, 4.95), v(0.8, 1.0, 1.2), 38.0)],
            hoof: [q(-2.05, 7.7, 0.03), ahead, UP],
            hind: true,
        },
        // left hind
        Leg {
            joints: [q(1.95, 6.1, 8.65), q(2.15, 4.3, 5.75), q(2.1, 7.2, 3.3), q(2.05, 6.9, 1.35), q(2.05, 6.55, 0.7)],
            r: hind,
            muscles: vec![(q(2.15, 4.9, 7.1), v(1.1, 1.5, 1.8), -28.0), (q(2.15, 5.1, 5.0), v(0.8, 1.0, 1.2), 38.0)],
            hoof: [q(2.05, 6.25, 0.03), ahead, UP],
            hind: true,
        },
    ]
}

/// The old boar: a wedge of a body, high in front, in coarse bristles with a crest.
fn body(cfg: &Cfg, f: &mut Field) -> Result<f64> {
    let l = head_frame();
    let ell = |c: V3, r: V3, rx: f64, k: f64| add(Ellipsoid(c, r * S, rot(rx, 0.0, 0.0)), k * S);
    let mut ops = vec![
        ell(beast(0.0, -1.3, 9.05), v(3.35, 3.8, 4.85), 0.0, 0.0), // forequarters, deep chest
        ell(beast(0.0, -1.1, 12.5), v(2.0, 3.4, 2.1), 0.0, 1.1),   // hump of the shoulders
        ell(beast(0.0, 2.5, 9.15), v(3.05, 3.4, 3.85), 0.0, 1.2),  // barrel
        ell(beast(0.0, 5.9, 9.25), v(2.5, 2.5, 3.05), 0.0, 1.0),   // rump, lower
        ell(beast(0.0, -4.0, 10.1), v(2.9, 2.5, 3.3), 0.0, 1.0),   // neck
        ell(beast(0.0, -3.6, 6.85), v(2.1, 1.9, 2.0), 0.0, 1.0),   // brisket
        ell(beast(0.0, -1.6, 13.55), v(0.85, 5.0, 0.85), -6.0, 0.9), // ridge of the back
    ];
    for s in [-1.0, 1.0] {
        ops.push(ell(beast(s * 2.4, -1.7, 7.85), v(1.45, 2.4, 3.3), -15.0, 0.8)); // shoulders
        ops.push(ell(beast(s * 1.95, 5.8, 7.85), v(1.35, 2.3, 2.8), 20.0, 0.8)); // hams
    }
    let (skull, mut det, head) = boar::head_ops(cfg, l.c, l.r, HEAD, 1.0);
    ops.extend(skull);
    let legs = legs();
    for leg in &legs {
        let j = &leg.joints;
        let muscles: Vec<(V3, V3, M3)> = leg.muscles.iter().map(|&(c, r, rx)| (c, r * S, rot(rx, 0.0, 0.0))).collect();
        ops.extend(boar::ungulate_leg_ops(cfg, j, &leg.r.map(|r| r * S), 0.3 * S, &muscles, S));
        ops.push(boar::joint_knob(j[1], j[2], j[3], v(0.7, 0.64, 0.66) * S, 0.2 * S, 0.08 * S));
        ops.push(boar::joint_knob(j[2], j[3], j[4], v(0.56, 0.54, 0.54) * S, 0.15 * S, 0.04 * S));
        if leg.hind {
            // the tendon down to the point of the hock
            let back = v(0.0, 1.0, 0.0).perp(j[2] - j[1]);
            ops.push(add(Cone(j[1].lerp(j[2], 0.35) + back * (0.75 * S), j[2] + back * (0.45 * S), 0.58 * S, 0.36 * S), 0.35 * S));
        }
        let [c, toes, top] = leg.hoof;
        let (b, d) = boar::hoof_ops(cfg, c, toes, top, 1.22 * S);
        ops.extend(b);
        det.extend(d);
    }
    f.apply_ops(&ops);

    // the coat: long and coarse on neck, back and flanks, short on the face, close on the lower legs
    let fur = |caps: Vec<(V3, V3, f64)>, flow: V3, w: f64, len: f64, amp: f64, s: u64| {
        LockFur::new(cfg, caps, flow.unit(), w * S, len * S, amp * S, SEED + s).strands(cfg, SEED + s, 0.8, 0.34)
    };
    let mut reg = vec![
        fur(vec![(head.muzzle.0, head.muzzle.1, 1.2 * S)], l.dir(0.0, 1.0, 0.25), 0.26, 0.6, 0.05, 1),
        fur(vec![(head.brow, head.skull, 1.9 * S), (head.muzzle.0, head.brow, 1.4 * S)], l.dir(0.0, 1.0, 0.3), 0.32, 0.8, 0.09, 2),
        fur(vec![(l.p(0.0, 0.3, -0.6), l.p(0.0, 1.8, -1.2), 2.3 * S)], l.dir(0.0, 1.0, -0.5), 0.4, 1.2, 0.14, 3),
        fur(vec![(beast(0.0, -4.0, 12.8), beast(0.0, 3.5, 12.8), 1.7 * S)], v(0.0, 1.0, 0.2), 0.42, 1.5, 0.17, 4),
        fur(vec![(beast(0.0, -3.8, 8.0), beast(0.0, -2.8, 5.6), 2.5 * S)], v(0.0, 0.25, -1.0), 0.44, 1.5, 0.16, 5),
        fur(vec![(beast(0.0, 5.5, 9.6), beast(0.0, 7.5, 9.1), 2.7 * S)], v(0.0, 0.2, -1.0), 0.44, 1.5, 0.14, 6),
        fur(legs.iter().map(|g| (g.joints[0], g.joints[2], 1.5 * S)).collect(), v(0.0, 0.15, -1.0), 0.38, 1.1, 0.12, 7),
        fur(legs.iter().map(|g| (g.joints[2], g.joints[4], 0.85 * S)).collect(), v(0.0, 0.05, -1.0), 0.3, 0.7, 0.05, 8),
    ];
    // flanks in pieces, each along the line of the body and drooping
    let line = [(-4.4, 10.0), (-2.2, 10.8), (0.4, 10.2), (3.0, 9.7), (5.4, 9.4)].map(|(y, z)| beast(0.0, y, z));
    for (i, w) in line.windows(2).enumerate() {
        reg.push(fur(vec![(w[0], w[1], 3.4 * S)], (w[1] - w[0]).unit() - UP * 0.75, 0.42 + 0.04 * (i % 2) as f64, 1.4, 0.15, 20 + i as u64));
    }
    let rest = fur(Vec::new(), v(0.0, 0.8, -0.6), 0.44, 1.4, 0.12, 9);
    let mut quiet = vec![(head.muzzle.1, l.p(0.0, -5.2, -0.7), 1.0 * S), (head.jaw.0, head.jaw.1, 0.6 * S)];
    quiet.extend(legs.iter().map(|g| (g.joints[3], g.joints[4], 0.6 * S)));
    fur_pass(f, &reg, &rest, &quiet, 1.2);
    let withers = f.surface_point(beast(0.0, -1.2, 11.0), UP, 9.0 * S).ok_or("no withers")?[2] - H;

    f.apply_each(&det);
    f.apply_each(&boar::ear_ops(cfg, l.c, l.r, HEAD));
    boar::eye_details(f, &head);
    // a bite out of the left ear, and old scars across the right cheek
    f.sub(l.sphere([2.35, 1.35, 2.2], 0.52), 0.08);
    for y in [-0.45, -0.75] {
        surface_groove(f, l.p(0.0, -1.7, 0.0), l.dir(-1.0, y, 1.1), l.dir(-1.0, y - 0.35, -0.45), 0.24, 0.1, 9, 0.0);
    }
    // the crest, on end from the nape to the middle of the back
    let spine = [(-4.4, 10.1, 1.5), (-3.2, 10.7, 2.3), (-1.2, 11.6, 2.8), (0.2, 11.2, 2.2), (1.1, 10.9, 1.6), (1.8, 10.8, 1.1)].map(|(y, z, len)| {
        let p = beast(0.0, y, z) / S;
        v(p[1], p[2], len)
    });
    let crest = boar::crest_ops(cfg, f, &spine, |_| 0.0, S, SEED);
    f.add(crest, 0.3);

    // tail with a tassel
    let mut ops = Vec::new();
    let line = [beast(0.0, 7.8, 10.6), beast(0.3, 8.9, 10.3), beast(0.6, 9.2, 9.0), beast(0.65, 9.1, 7.7)];
    ops.push(add(limb(&line, &[1.05, 0.85, 0.75, 0.75], 6), 0.4));
    for i in 0..cfg.choose(6, 4) {
        let a = 2.0 * PI * f64::from(i) / f64::from(cfg.choose(6, 4));
        let o = v(a.cos(), a.sin(), 0.0);
        let q = line[3] + UP * 0.3;
        ops.push(add(limb(&[q, q + o * 0.65 - UP * 1.5, q + o * 0.75 - UP * 3.4], &[0.6, 0.6, cfg.r_feature(0.34)], 5), 0.15));
    }
    // the tusks of an old boar: over the kit's, longer and thicker
    for s in [-1.0, 1.0] {
        let line = [l.p(s * 0.85, -4.05, -1.25), l.p(s * 1.42, -4.45, -0.1), l.p(s * 1.64, -4.08, 1.0), l.p(s * 1.9, -3.5, 2.0)];
        ops.push(add(limb(&line, &[0.95, 0.92, 0.72, cfg.tip(0.3)], 7), 0.12));
    }
    f.apply_ops(&ops);
    Ok(withers)
}

/// The seat of the hunter's breeches, run through by the left tusk: waistband, patch and one brace with its button.
fn breeches(cfg: &Cfg, f: &mut Field) {
    let l = head_frame();
    let m = l.p(1.64, -4.08, 1.0);
    let (ahead, out) = (l.dir(0.0, -1.0, 0.0), l.dir(1.0, 0.0, 0.0));
    let ahead = v(ahead[0], ahead[1], 0.0).unit();
    // u: from the back edge (-1) to the front one, w: from the waistband down to the torn edge
    let at = move |u: f64, w: f64| {
        let drop = 6.4 + 0.7 * (7.0 * u + 0.5).sin();
        m + ahead * (0.8 + 2.4 * u * (1.0 - 0.15 * w)) + UP * (1.0 - drop * w) + out * (0.5 * w + 0.4 * w * (3.4 * u).sin())
    };
    let net: Vec<Vec<V3>> = linspace(-1.0, 1.0, 10).map(|u| linspace(0.0, 1.0, 7).map(|w| at(u, w)).collect()).collect();
    let mut ops = sheet(&net, cfg.pick(0.9, 1.15), 0.1);
    let band: Vec<V3> = linspace(-1.0, 1.0, 9).map(|u| at(u, 0.0)).collect();
    ops.push(add(Tube::new(&band, &[0.62; 9], true), 0.08));
    let face = basis(UP, out);
    ops.push(add(Cuboid(at(0.15, 0.58) + out * 0.32, v(1.05, 0.45, 1.05), 0.12, face * rot(0.0, 9.0, 0.0)), 0.05));
    if !cfg.fdm {
        // stitches over the edge of the patch
        for i in 0..8 {
            let a = 2.0 * PI * (f64::from(i) + 0.5) / 8.0;
            let o = ahead * a.cos() + UP * a.sin();
            let e = at(0.15, 0.58) + out * 0.55 + o * 1.1;
            ops.push(add(Cone(e - o * 0.35, e + o * 0.4 - out * 0.12, 0.3, 0.3), 0.04));
        }
    }
    let r = cfg.pick(0.44, 0.55);
    let brace = [at(1.0, 0.0), at(1.0, 0.0) + ahead * 0.9 - UP * 1.6, at(1.0, 0.0) + ahead * 0.8 - UP * 4.0, at(1.0, 0.0) + ahead * 1.3 - UP * 5.6];
    ops.push(add(limb(&brace, &[r; 4], 6), 0.12));
    ops.push(add(Sphere(brace[3], r + 0.28), 0.1));
    f.apply_ops(&ops);
}

/// End of a snapped shaft at p: splinters along d.
fn splinters(cfg: &Cfg, p: V3, d: V3, ops: &mut Vec<Op>) {
    let m = basis(d, UP);
    for (x, y, len) in [(0.3, 0.2, 1.5), (-0.32, 0.1, 0.9), (0.0, -0.32, 1.9)] {
        let q = p + m * v(x, y, -0.4);
        ops.push(add(Cone(q, q + d * (len + 0.4), 0.45, cfg.r_feature(0.3)), 0.05));
    }
}

/// The boar spear in his right shoulder, stopped by its crossbar and snapped; the other half lies on the ground.
fn spear(cfg: &Cfg, f: &mut Field) {
    const R: f64 = 0.7;
    let d = v(-0.72, 0.3, 0.62).unit();
    let mut ops = Vec::new();
    if let Some(p) = first_hit(f, beast(-1.2, -1.6, 10.2), d, 6.0 * S) {
        let across = d.cross(UP).unit();
        let bar = p + d * 1.9;
        ops.push(add(Cone(p - d * 1.5, p + d * 2.4, 1.1, 0.85), 0.12)); // socket of the blade
        for s in [-1.0, 1.0] {
            ops.push(add(Cone(bar, bar + across * (s * 2.4) + d * 0.3, 0.62, cfg.r_feature(0.42)), 0.12));
        }
        ops.push(add(Cone(p + d * 2.0, p + d * 8.0, R, R), 0.08));
        for t in [3.6, 4.4, 5.2] {
            ops.push(add(Ring(p + d * t, d, R, 0.34), 0.05)); // leather wound round the grip
        }
        splinters(cfg, p + d * 8.0, d, &mut ops);
    }
    let (a, b) = (above(-19.2, -6.6, 0.55), above(-8.4, -16.6, 0.5));
    let d = (b - a).unit();
    ops.push(add(Cone(a, b, R, R), 0.1));
    splinters(cfg, a, -d, &mut ops);
    ops.push(add(Cone(b - d * 1.4, b + d * 1.9, R + 0.22, cfg.r_feature(0.34)), 0.05)); // iron shoe
    for t in [5.0, 5.8, 6.6, 7.4] {
        ops.push(add(Ring(a + d * t, d, R, 0.34), 0.05));
    }
    f.apply_ops(&ops);
}

/// How a piglet holds itself: head lowered and turned (degrees), ears along this direction of the head (left one), asleep
/// flat on its belly with the legs spread, or standing.
struct Pose {
    head: (f64, f64),
    ear: V3,
    asleep: bool,
}

/// Striped piglet standing at `l` (feet at z = 0, it looks along local -y). Returns the frame of its head.
fn piglet(cfg: &Cfg, f: &mut Field, l: &Local, pose: &Pose) -> Local {
    let low = if pose.asleep { -1.5 } else { 0.0 }; // height of the belly
    let r = |x: f64| cfg.r_haft(x * l.s) / l.s;
    let h = Local::new(l.p(0.0, -1.9, 3.1 + low), l.r * rot(pose.head.0, 0.0, pose.head.1), l.s);
    let mut ops = vec![
        add(l.ell([0.0, 0.3, 2.7 + low], [1.4, 2.5, 1.45]), 0.4),
        add(l.ell([0.0, 1.6, 2.6 + low], [1.35, 1.4, 1.4]), 0.4),
        add(l.ell([0.0, -1.4, 2.85 + low], [1.25, 1.4, 1.35]), 0.4),
        add(h.sphere([0.0, -0.2, 0.0], 1.15), 0.4),
        add(h.cone([0.0, -0.4, 0.0], [0.0, -2.5, -0.45], 0.98, 0.58), 0.25),
        add(h.disc([0.0, -2.45, -0.45], [0.0, -3.05, -0.52], 0.64, 0.68, 0.12), 0.08),
    ];
    let t = cfg.pick(0.34, 0.5) / l.s;
    for s in [-1.0, 1.0] {
        let d = v(s * pose.ear[0], pose.ear[1], pose.ear[2]).unit();
        let ear = basis(d, v(s * 0.4, -1.0, 0.4));
        let c = v(s * 0.72, 0.1, 0.72) + d * 0.6;
        ops.push(add(h.ell_r([c[0], c[1], c[2]], [0.62, t, 1.0], ear), 0.12));
        if pose.asleep {
            for (y, z) in [(-1.3, 0.9), (1.5, 0.95)] {
                let y2 = y + if y > 0.0 { 1.0 } else { -0.9 };
                ops.push(add(limb(&[l.p(s * 0.9, y, z), l.p(s * 1.95, 0.5 * (y + y2), 0.45), l.p(s * 2.5, y2, -0.75)], &[0.7, r(0.52), r(0.48)].map(|r| r * l.s), 6), 0.2));
            }
            ops.push(sub(h.cone([s * 0.98, -0.65, 0.3], [s * 0.8, -1.35, 0.2], 0.12, 0.12), 0.04)); // closed eye
        } else {
            let fore = [l.p(s * 0.8, -1.3, 2.2), l.p(s * 0.87, -1.35, 1.1), l.p(s * 0.87, -1.5, 0.0)];
            let hind = [l.p(s * 0.85, 1.7, 2.2), l.p(s * 0.92, 2.35, 1.15), l.p(s * 0.87, 1.95, 0.0)];
            ops.push(add(limb(&fore, &[0.75, r(0.52), r(0.48)].map(|r| r * l.s), 6), 0.2));
            ops.push(add(limb(&hind, &[0.95, r(0.56), r(0.48)].map(|r| r * l.s), 6), 0.2));
            for y in [-1.5, 1.95] {
                ops.push(add(l.cone([s * 0.87, y, 0.35], [s * 0.87, y - 0.28, 0.1], 0.56, 0.5), 0.05)); // hooves
            }
            ops.push(add(h.sphere([s * 0.8, -1.0, 0.32], 0.26), 0.03)); // eyes
        }
        if !cfg.fdm {
            ops.push(sub(h.sphere([s * 0.24, -3.14, -0.5], 0.17), 0.03)); // nostrils
        }
    }
    // the tail, once round
    let tail = [(0.0, 2.6, 3.0), (0.05, 3.3, 3.4), (0.55, 3.5, 3.9), (0.3, 3.2, 4.4)].map(|(x, y, z)| l.p(x, y, z + low));
    ops.push(add(limb(&tail, &[r(0.5) * l.s; 4], 7), 0.12));
    f.apply_ops(&ops);

    // the stripes of its first summer, sunk into the back and the flanks
    let steep: &[f64] = if pose.asleep { &[20.0, 50.0] } else { &[20.0, 50.0, 80.0] };
    let mut cuts = Vec::new();
    for s in [-1.0, 1.0] {
        for a in steep {
            let (sin, cos) = (s * a).to_radians().sin_cos();
            let line: Vec<V3> = linspace(-1.3, 2.5, 9).filter_map(|y| first_hit(f, l.p(0.0, y, 2.7 + low), l.dir(sin, 0.0, cos), 3.0 * l.s)).collect();
            if line.len() > 1 {
                let groove = vec![cfg.pick(0.2, 0.26); line.len()];
                cuts.push(sub(Tube::new(&line, &groove, true), 0.05));
            }
        }
    }
    f.apply_ops(&cuts);
    h
}

/// The hunter's kettle helmet, much too large, down to the piglet's eyes. `h`: the piglet's head.
fn helmet(cfg: &Cfg, f: &mut Field, h: &Local) {
    let l = Local::new(h.p(0.0, -0.15, 0.98), h.r * rot(-5.0, 9.0, 0.0), h.s);
    let bowl = l.ell([0.0, 0.0, 0.0], [1.6, 1.75, 1.65]);
    let (lo, hi) = bowl.bbox();
    let t = cfg.pick(0.3, 0.46);
    let r = cfg.r_haft(0.42);
    let ops = [
        add(Func(move |p: V3| bowl.at(p).max(-l.local(p)[2] * l.s), lo, hi), 0.06),
        add(l.disc([0.0, 0.0, -t], [0.0, 0.0, t], 2.6, 2.2, 0.12), 0.12),
        add(Ring(l.p(0.0, 0.0, -t * 0.6), l.dir(0.0, 0.0, 1.0), 2.5 * l.s, cfg.pick(0.36, 0.5)), 0.08), // rolled edge
        add(limb(&[l.p(0.0, -1.55, 0.6), l.p(0.0, -0.95, 1.45), l.p(0.0, 0.0, 1.75), l.p(0.0, 0.95, 1.45), l.p(0.0, 1.55, 0.6)], &[0.4; 5], 5), 0.12), // comb
        sub(l.sphere([1.35, -0.85, 1.55], 0.75), 0.15), // a dent
        // the chin strap swings loose
        add(limb(&[l.p(-2.1, -0.3, 0.0), l.p(-2.2, -0.45, -1.0), l.p(-1.95, -0.8, -2.0)], &[r; 3], 6), 0.1),
    ];
    f.apply_ops(&ops);
}

/// The hunter's boot on its side, dragged by the top. `at`: the piglet's mouth, `r`: the way it stands.
fn boot(cfg: &Cfg, f: &mut Field, at: V3, r: M3) {
    let b = Local::new(v(at[0], at[1], H + 1.5), r, 1.0);
    let shaft = b.dir(0.0, -1.0, 0.0);
    let ops = [
        add(b.disc([0.0, 0.0, 0.0], [0.0, -5.2, 0.0], 1.8, 1.45, 0.2), 0.1),
        add(b.sphere([0.0, -5.4, -0.05], 1.5), 0.4),
        add(b.ell([-2.2, -5.5, -0.15], [2.7, 1.35, 1.3]), 0.5),
        add(b.sphere([-3.9, -5.55, -0.25], 1.25), 0.4),
        add(b.cuboid([-1.9, -6.75, -0.1], [3.3, 0.45, 1.2], 0.3), 0.12), // sole
        add(b.cuboid([0.6, -7.25, -0.1], [0.85, 0.5, 1.15], 0.25), 0.1), // heel
        sub(b.cone([0.0, 0.7, 0.0], [0.0, -2.6, 0.0], 1.1, 0.75), 0.08),
        add(Ring(b.p(0.0, -0.6, 0.0), shaft, 1.72, 0.45), 0.08), // the turned top
        add(Ring(b.p(0.0, -4.0, 0.0), shaft, 1.48, cfg.pick(0.4, 0.5)), 0.06), // strap and buckle
        add(b.cuboid([0.0, -4.0, 1.65], [0.65, 0.7, 0.4], 0.12), 0.05),
        sub(b.cuboid([0.0, -4.0, 2.1], [0.32, 0.36, 0.28], 0.05), 0.04),
    ];
    f.apply_ops(&ops);
}

/// Acorn on its side, half sunk in the earth.
fn acorn(x: f64, y: f64, turn: f64) -> [Op; 3] {
    let l = Local::new(above(x, y, 0.45), rot(86.0, 0.0, turn), 1.35);
    [add(l.ell([0.0, 0.0, 0.35], [0.55, 0.55, 0.9]), 0.1), add(l.ell([0.0, 0.0, -0.3], [0.68, 0.68, 0.48]), 0.08), add(l.cone([0.0, 0.0, -0.6], [0.1, 0.0, -1.15], 0.28, 0.25), 0.05)]
}

/// The wood's floor: ploughed up before him, with a root laid bare; a mossy rock, mushrooms, ferns, grass and oak mast.
fn forest_floor(cfg: &Cfg, f: &mut Field) {
    let mut rng = Rng::new(SEED);
    let mut ops: Vec<Op> = Vec::new();
    // two banks of clods along the furrow under snout and hoof
    let earth = Arc::new(Noise3::new(0.7, SEED + 80));
    for i in 0..22 {
        let t = f64::from(i / 2) / 10.0;
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let c = above(-0.6 + 2.0 * t + side * (1.7 + 0.5 * t) + rng.uniform(-0.4, 0.4), -9.0 - 11.0 * t + rng.uniform(-0.4, 0.4), 0.0);
        let r = v(rng.uniform(0.9, 1.5), rng.uniform(0.9, 1.4), rng.uniform(0.6, 1.15));
        let lump = earth.clone();
        ops.push(add(Displace(Ellipsoid(c, r, rot(0.0, 0.0, rng.uniform(0.0, 180.0))), move |p: V3| 0.24 * lump.at(p), 0.26), 0.2));
    }
    let root = [above(8.6, -16.4, -0.4), above(5.4, -15.4, 0.8), above(1.4, -15.0, 1.3), above(-2.0, -16.6, 0.7), above(-4.0, -18.4, -0.4)];
    ops.push(add(limb(&root, &[1.05, 0.95, 0.85, 0.7, 0.6], 7), 0.2));
    ops.push(add(limb(&[root[2], above(1.9, -17.4, 0.9), above(3.6, -19.6, -0.3)], &[0.7, 0.6, 0.5], 6), 0.2));

    ops.push(add(Boulder::new(above(13.6, 9.8, 0.0), v(4.6, 4.2, 3.6), H + 3.5, SEED + 81), 0.1));
    let moss = Noise3::new(0.9, SEED + 83);
    ops.push(add(Displace(Ellipsoid(above(13.9, 10.6, 3.1), v(3.1, 2.6, 0.95), M3::ID), move |p: V3| 0.3 * moss.at(p), 0.32), 0.4));
    for (x, y, s) in [(8.0, 8.0, 1.9), (8.6, 10.6, 1.4), (9.0, 5.8, 1.3)] {
        ops.extend(mushroom(cfg, above(x, y, 0.0), v(-0.15, -0.1, 1.0), s));
    }
    ops.extend(fern(cfg, [3.6, 18.2], H, 7, 4.2, 0.3, &mut rng));
    ops.extend(fern(cfg, [17.6, 1.6], H, 6, 3.9, 0.9, &mut rng));
    for (x, y) in [(-19.6, 8.4), (-6.4, 19.6), (20.6, -5.4), (9.6, -18.4), (-20.6, -2.6), (-12.6, -17.2), (12.0, 17.4), (8.6, 1.0), (-15.4, 15.0)] {
        ops.extend(grass(cfg, above(x, y, -0.3), &mut rng));
    }
    for (x, y, turn) in [(7.6, -9.6, 30.0), (6.2, -12.2, 130.0), (-6.6, -10.2, 200.0), (-8.8, -7.4, 75.0), (-8.0, 2.2, 310.0), (0.4, -21.0, 160.0)] {
        ops.extend(acorn(x, y, turn));
    }
    for (x, y, a) in [(-10.6, -4.2, 0.6f64), (0.6, 2.6, 2.2), (6.8, 14.4, 4.4), (-7.2, 6.6, 5.2), (16.4, -15.2, 1.4), (-1.4, 8.0, 3.4), (5.6, -4.6, 0.2)] {
        ops.push(add(Leaf::new(above(x, y, 0.12), v(a.cos(), a.sin(), 0.1).unit(), UP, rng.uniform(3.0, 3.8), rng.uniform(1.2, 1.5), cfg.pick(0.36, 0.5), 0.3), 0.1));
    }
    f.apply_ops(&ops);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(above(-r_top - 0.5, -r_top - 0.5, -0.8), above(r_top + 0.5, r_top + 0.5, 33.0), cfg.vox(cfg.pick(0.13, 0.15)));
    let withers = body(cfg, &mut f)?;
    breeches(cfg, &mut f);
    spear(cfg, &mut f);

    // asleep across the loins, behind the crest
    let bed = f.surface_point(beast(0.1, 5.2, 9.5), UP, 6.0 * S).ok_or("no back to sleep on")?;
    piglet(cfg, &mut f, &Local::new(bed - UP * 0.35, rot(-3.0, 0.0, 14.0), 1.05), &Pose { head: (1.0, 18.0), ear: v(1.0, 0.7, 0.15), asleep: true });
    // under the helmet, proud of it
    let helmeted = Local::new(above(13.4, -6.6, 0.0), rot(0.0, 0.0, 8.0), 1.2);
    let h = piglet(cfg, &mut f, &helmeted, &Pose { head: (-6.0, -14.0), ear: v(1.0, 0.25, -0.3), asleep: false });
    helmet(cfg, &mut f, &h);
    // off with the boot
    let thief = Local::new(above(-11.6, 10.6, 0.0), rot(0.0, 0.0, -12.0), 1.2);
    let h = piglet(cfg, &mut f, &thief, &Pose { head: (5.0, 0.0), ear: v(0.8, 1.0, 0.5), asleep: false });
    boot(cfg, &mut f, h.p(0.0, -2.55, -0.5), thief.r);

    forest_floor(cfg, &mut f);
    let mut built: Built = on_base(cfg, f, DIAM, Style::Earth, SEED)?.into();
    built.info.push(("top", withers));
    Ok(built)
}
