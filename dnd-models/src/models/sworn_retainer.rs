//! Sworn Retainer (#1809), human, Medium NPC, 25 mm base: low stance, his thumb has pushed the blade a finger's width out of
//! the scabbard, the right hand hovers over the grip. It has to wait: a sparrow has settled on the end of it.
use crate::bases::base_dims;
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::city::brows;
use crate::kits::folk::*;
use crate::kits::person::open_hand;
use crate::kits::samurai::*;
use crate::sdf::{add, smin, sub, Cone, Cuboid, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// Height of the raked gravel.
const GRAVEL: f64 = 0.35;
/// The garden stone and its half axes.
const STONE: [f64; 2] = [6.3, -5.2];
const STONE_R: V3 = v(2.5, 1.9, 2.3);
/// Foot of the bamboo that is still standing.
const CULM: [f64; 2] = [-6.4, 6.2];

/// Turned with the right shoulder forward.
fn stance() -> Local {
    Local(at(-0.6, 0.9, GRAVEL), rot(0.0, 0.0, 16.0), 1.0)
}
/// Trunk from the pelvis up, bent forward.
fn trunk() -> Local {
    let b = stance();
    Local(b.p(0.0, 0.0, 6.2), b.r * rot(12.0, 0.0, 0.0), 0.93)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.6, 11.1), rot(5.0, 0.0, -4.0), 0.93)
}
fn long_sword() -> Sword {
    let (b, t) = (stance(), trunk());
    Sword { g: t.p(1.0, -4.0, 2.7), d: b.dir(0.4, 0.9, -0.08), hilt: 4.7, sheath: 10.6, drawn: 0.95 }
}
fn short_sword() -> Sword {
    let (b, t) = (stance(), trunk());
    Sword { g: t.p(-0.9, -3.2, 1.7), d: b.dir(0.5, 0.86, -0.02), hilt: 2.3, sheath: 7.0, drawn: 0.0 }
}

/// Gravel raked in lines, and in rings round the stone and the bamboo.
fn gravel(cfg: &Cfg) -> Op {
    let (pitch, deep) = cfg.choose((1.05, 0.15), (1.7, 0.18));
    ground(base_dims(DIAM).2, 0.9, move |x, y| {
        // distance from the stone and from the culm
        let a = ((x - STONE[0]) / STONE_R[0]).hypot((y - STONE[1]) / STONE_R[1]) * STONE_R[1] - STONE_R[1];
        let b = (x - CULM[0]).hypot(y - CULM[1]) - 1.0;
        let d = smin(a, b, 0.5);
        let rings = 2.6 * pitch;
        let w = if d < rings { d } else { y + 0.12 * x };
        GRAVEL + deep * (TAU * w / pitch).cos()
    })
}

/// Bamboo: the stump with its slanting cut, a side shoot, and the piece that was cut off.
fn bamboo(cfg: &Cfg) -> Vec<Op> {
    let p = at(CULM[0], CULM[1], 0.0);
    let r = 1.05;
    let mut o = vec![add(Cone(p - UP * 0.2, p + UP * 11.0, r, r * 0.95), 0.05)];
    let n = v(0.45, -0.62, 0.64).unit(); // the cut looks at the viewer
    let top = p + UP * 9.6;
    o.push(sub(Cuboid(top + n * 3.0, v(4.0, 4.0, 3.0), 0.05, basis(n, UP)), 0.03));
    o.push(sub(Cone(top + UP * 1.5, top - UP * 1.6, cfg.pick(0.58, 0.5), cfg.pick(0.5, 0.4)), 0.05));
    let ring = cfg.pick(0.24, 0.34);
    for z in [1.4, 4.6, 7.3] {
        o.push(add(hoop(p + UP * z, UP, r, ring), 0.06));
    }
    // a shoot with three leaves
    let q = p + v(-0.75, -0.55, 4.7);
    let e = q + v(-1.0, -0.7, 1.9);
    let t = cfg.pick(0.32, 0.5);
    o.push(add(curve(&[q, mix(q, e, 0.5) + UP * 0.1, e], &[t]), 0.08));
    for d in [v(-0.55, -0.5, 0.7), v(0.35, -0.75, 0.6), v(-0.25, 0.2, 1.0)] {
        let d = d.unit();
        o.push(add(Ellipsoid(e + d * 1.05, v(0.46, cfg.pick(0.31, 0.46), 1.25), basis(d, v(0.0, -1.0, 0.4))), 0.08));
    }

    // cut piece on the gravel: its lower end has the same slant
    let (a, b) = (at(-9.3, 1.6, GRAVEL + 0.75), at(-7.0, -7.1, GRAVEL + 0.75));
    let d = (b - a).unit();
    o.push(add(Disc(a, b, r, 0.12), 0.04));
    let n = (d + UP * 0.9).unit();
    o.push(sub(Cuboid(b - d * 0.6 + n * 2.0, v(3.0, 3.0, 2.0), 0.05, basis(n, UP)), 0.03));
    let c = b - d * 0.6;
    o.push(sub(Cone(c + d, c - d * 1.5, cfg.pick(0.58, 0.5), cfg.pick(0.5, 0.4)), 0.05));
    for u in [0.22, 0.62] {
        o.push(add(hoop(mix(a, b, u), d, r, ring), 0.06));
    }
    o
}

fn garden(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![gravel(cfg), add(boulder(at(STONE[0], STONE[1], 0.5), STONE_R, rot(6.0, -8.0, 20.0), 1809), 0.05)];
    // moss on its shoulder
    for (x, y, r) in cfg.choose(vec![(-0.9, -0.3, 0.75), (0.2, -0.8, 0.85), (-0.1, 0.4, 0.7), (1.0, -0.2, 0.6)], vec![(-0.6, -0.5, 0.95), (0.6, -0.4, 0.95)]) {
        o.push(add(Sphere(at(STONE[0] + x, STONE[1] + y, 2.05), r), 0.2));
    }
    o.extend(bamboo(cfg));
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (stance(), trunk(), head_frame());
    // legs: the right one ahead, the left one far back
    let mut o = vec![add(t.ell([0.0, 0.1, 0.1], [2.4, 2.1, 1.7]), 0.1)];
    let z = GRAVEL + 1.25;
    for (s, ankle, fwd, pole) in [
        (-1.0, at(-3.5, -3.7, z), v(-0.12, -1.0, 0.0), b.dir(-0.5, -1.0, 0.4)),
        (1.0, at(3.7, 4.5, z), v(0.85, -0.5, 0.0), b.dir(1.0, -0.7, 0.3)),
    ] {
        o.extend(armored_leg(cfg, t.p(s * 1.25, 0.1, -0.1), ankle, fwd, pole).0);
    }
    o.extend(tassets(cfg, &t, -3.0));
    o.extend(cuirass(cfg, &t));
    o.push(add(Cone(t.p(0.0, 0.1, 8.0), l.p(0.0, 0.4, -1.2), 1.15, 1.08), 0.25));

    // left hand on the scabbard, the thumb against the guard
    let w = long_sword();
    let d = w.d.unit();
    let sh = t.p(2.75, 0.1, 7.6);
    let (arm, hand) = grasp(cfg, sh, w.at(w.drawn + 0.85), d * -1.0, haft(cfg), 1.0, 0.98, b.dir(1.0, 0.8, -0.3));
    o.extend(armored_arm(cfg, arm, b.dir(1.0, -0.3, 0.3), 0.98));
    o.extend(shoulder_plate(cfg, sh, arm[1], b.dir(1.0, -0.15, 0.3), 0.95));
    o.extend(hand);

    // right hand over the grip, fingers spread, not daring to close
    let c = w.at(-1.9) + UP * 1.95 + b.dir(-1.0, 0.0, 0.0) * 0.3;
    let fwd = b.dir(0.78, -0.5, -0.12);
    let sh = t.p(-2.75, 0.1, 7.6);
    let (e, wr) = two_bone(sh, c - fwd * 1.3 + UP * 0.2, 4.0, 3.8, b.dir(-1.0, 0.1, -0.5));
    o.extend(armored_arm(cfg, [sh, e, wr], b.dir(-0.4, -0.4, 1.0), 0.98));
    o.extend(shoulder_plate(cfg, sh, e, b.dir(-1.0, -0.2, 0.3), 0.95));
    o.push(add(Cone(wr, c - fwd * 0.3, 0.6, 0.5), 0.15));
    o.extend(open_hand(cfg, c, fwd, UP * -1.0, 1.0, 0.3, 0.35, false));

    // swords, the bird on the end of the grip
    o.extend(sword(cfg, &w));
    o.extend(sword(cfg, &short_sword()));
    let bird = Local(w.at(0.25 - w.hilt) + UP * 0.4, rot(-6.0, 0.0, 38.0), 0.92);
    o.extend(sparrow(cfg, &bird));
    // cord of the scabbard, looped below the hand
    let r = cfg.pick(0.31, 0.46);
    let q = |s: f64, side: f64, z: f64| w.at(s) + d.cross(UP).unit() * side + UP * z;
    o.push(add(curve(&[q(2.6, 0.5, 0.1), q(3.0, 0.6, -0.75), q(4.0, 0.55, -1.1), q(5.0, 0.6, -0.8), q(5.6, 0.5, 0.0)], &[r]), 0.06));
    for s in [2.6, 5.6] {
        o.push(add(hoop(w.at(s), d, haft(cfg), cfg.pick(0.26, 0.36)), 0.04));
    }

    // the helmet hangs at the right hip by its chin cord
    let h = Local(t.p(-3.3, 1.5, 0.3), b.r * rot(0.0, -14.0, 0.0) * rot(0.0, 0.0, -70.0), 0.72);
    o.extend(helmet(cfg, &h, true));
    let top = h.p(0.0, 0.25, 3.2);
    let knot = t.p(-2.3, 1.2, 1.4);
    o.push(add(curve(&[top, mix(top, knot, 0.5) + UP * 0.35, knot], &[cfg.pick(0.36, 0.5)]), 0.08));
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    // his eyes are on the opponent, not on the bird
    let mut o = face(cfg, &l, Mouth::Shut, (0.0, 0.0), (0.55, 0.45), 0.4);
    o.extend(brows(cfg, &l, [(0.42, 0.78), (0.42, 0.78)], 0.24));
    o.extend(topknot(cfg, &l));
    if !cfg.fdm {
        // frown
        for s in [-1.0, 1.0] {
            o.push(sub(l.cone([s * 0.12, -2.2, 0.5], [s * 0.16, -1.98, 0.95], 0.07, 0.05), 0.04));
        }
    }
    o.push(add(union![0.3; l.sphere([0.0, -1.62, -2.0], 0.42), l.cone([0.0, -1.5, -2.0], [0.0, -1.55, -2.5], 0.3, cfg.pick(0.22, 0.36))], 0.12)); // chin beard
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = garden(cfg);
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    let crown = head_frame().p(0.0, 0.8, 3.8)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.11), DIAM)?, &[("crown", crown)])
}
