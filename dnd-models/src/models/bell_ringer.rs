//! Bell Ringer (#1818), Medium, 25 mm base: a young man swinging the striker beam of the temple bell with his whole body.
//! He hangs back on the two ropes, both feet braced on the stone, cloth wound round his head to keep the ringing out of
//! his ears. Rolled robe, straw sandals, bare calves. The striker is a long timber hung from two ropes between two posts;
//! two sparrows, startled off the frame, sit on the base.
//! He stands on the right half of the base, turned toward the posts.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::sdf::{add, Cone, Cuboid, Ellipsoid, Op, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;

/// Where he stands: his left side toward the bell.
fn stand() -> Local {
    Local(at(-0.6, 0.8, 0.35), rot(0.0, 0.0, -8.0), 1.0)
}

/// Trunk: upright, hung back on the ropes.
fn trunk() -> Local {
    let b = stand();
    let m = b.1 * rot(-12.0, 0.0, 0.0);
    Local(b.p(0.0, 0.0, 11.0) - m * v(0.0, 0.0, 11.0), m, 1.0)
}

/// Hands on the ropes, above his head.
fn hand(s: f64) -> V3 {
    trunk().p(s * 2.6, 2.4, 22.6)
}

/// Robe: a short rolled robe to mid-calf, belted at the waist, the bodice and shoulders above it.
fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let mut o = Vec::new();
    let folds = |a: f64, z: f64| {
        let k = ((9.0 - z) / 6.0).clamp(0.0, 1.0);
        k * (0.22 * (6.0 * a + 0.6 * (2.0 * a).sin()).cos() + 0.08 * (3.0 * a + 0.4).cos())
    };
    let robe = Gown {
        rows: vec![[1.4, 2.7, 2.4, 0.0, 0.1], [4.0, 2.55, 2.25, 0.0, 0.0], [7.0, 2.45, 2.15, 0.0, 0.0], [9.6, 2.35, 2.0, 0.0, 0.0], [11.2, 2.3, 1.9, 0.0, 0.0]],
        folds,
        frame: b,
    };
    let hem = robe.band(-180.0, 180.0, 1.6, 0.0, cfg.pick(0.24, 0.36));
    o.push(add(robe, 0.0));
    o.push(add(hem, 0.1));
    let jacket = Gown {
        rows: vec![[11.0, 2.5, 1.95, 0.0, 0.0], [12.6, 2.6, 2.0, 0.0, 0.0], [14.8, 2.95, 2.1, 0.0, 0.0], [16.4, 2.6, 1.8, 0.0, 0.1], [17.4, 1.6, 1.3, 0.0, 0.1]],
        folds: |_, _| 0.0,
        frame: t,
    };
    o.push(add(jacket, 0.35));
    // sash at the waist
    let sash = Gown {
        rows: vec![[9.8, 2.42, 2.02, 0.0, 0.0], [10.9, 2.44, 2.04, 0.0, 0.0]],
        folds: |_, _| 0.0,
        frame: b,
    };
    o.push(add(sash, 0.06));
    // shoulders
    for s in [-1.0, 1.0] {
        o.push(add(t.ell([s * 2.0, -0.2, 15.2], [1.4, 1.2, 1.5]), 0.5));
    }
    // straw sandals on bare calves, one foot braced forward, the other back
    for (s, x, y, turn) in [(1.0, 1.4, -1.4, 0.15), (-1.0, -1.5, 0.2, -0.2)] {
        let (a, f) = (b.p(x, y, 0.9), b.dir(turn, -1.0, 0.0));
        o.push(add(Cone(a, b.p(s * 1.2, 0.0, 4.6), 0.75, 0.9), 0.1));
        o.extend(shoe(a, f, 0.85));
    }
    o
}

/// Arms up to the ropes; the right hand fists the rope, the left hand is open on the rope above it.
fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let b = stand();
    let mut o = Vec::new();
    let arm = |o: &mut Vec<Op>, s: f64, hand: V3, pole: V3| {
        let sh = t.p(s * 2.6, 0.15, 15.5);
        let (e, w) = two_bone(sh, hand, 4.0, 3.8, pole);
        let (d1, d2) = ((e - sh).unit(), (w - e).unit());
        let cuff = mix(sh, e, 0.66);
        o.push(add(Sphere(sh, 1.25), 0.35));
        o.push(add(Cone(sh, cuff, 1.25, 1.2), 0.35));
        for (z, r) in [(0.0, 1.0), (0.4, 0.94)] {
            o.push(add(hoop(cuff + d1 * z, d1, r, cfg.pick(0.34, 0.44)), 0.06)); // robe sleeve rolled up above the elbow
        }
        o.push(add(Cone(cuff, e, 1.0, 0.9), 0.12));
        o.push(add(Cone(e, mix(e, w, 0.4), 0.9, 0.98), 0.12));
        o.push(add(Cone(mix(e, w, 0.4), w, 0.98, 0.62), 0.12));
        o.push(add(Cone(w - d2 * 0.3, w + d2 * 0.6, 0.64, 0.58), 0.15));
    };
    for s in [-1.0, 1.0] {
        let h = hand(s);
        arm(&mut o, s, h, b.dir(s * 0.4, 0.2, -1.0));
        o.extend(grip(cfg, h, UP, b.dir(0.0, -1.0, 0.0), 0.42, 0.95, s));
    }
    o
}

/// The ropes from the hands to the crossbeam overhead.
fn ropes(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.pick(0.55, 0.65);
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let h = hand(s);
        o.push(add(curve(&[h + UP * 0.6, mix(h, beam(s * 2.6), 0.5) + UP * 0.2, beam(s * 2.6)], &[r, r, r]), 0.06));
    }
    o
}

/// Crossbeam under the top of the two posts, and the point under it where a rope hangs.
fn beam(x: f64) -> V3 {
    at(x, 8.0, 26.8)
}

/// The two posts, the crossbeam over them, and the striker hung from it on two ropes.
fn frame(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        o.push(add(Cone(at(s * 8.5, 8.0, 0.0), at(s * 8.5, 8.0, 26.0), 1.0, 0.9), 0.1));
    }
    o.push(add(Cuboid(at(0.0, 8.0, 26.8), v(8.9, 1.2, 0.9), 0.2, M3::ID), 0.1));
    // striker: a squared timber, hung level from two ropes
    o.push(add(Cuboid(at(0.0, 8.0, 8.4), v(7.0, 0.95, 0.95), 0.25, M3::ID), 0.08));
    let r = cfg.pick(0.5, 0.6);
    for s in [-1.0, 1.0] {
        o.push(add(curve(&[at(s * 6.2, 8.0, 26.8), at(s * 6.2, 8.0, 17.0), at(s * 6.2, 8.0, 9.4)], &[r, r, r]), 0.06));
    }
    o
}

/// Sparrows, startled off the frame: a small plump body, a head and a tail.
fn sparrows(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (x, y, a) in [(-7.4f64, -4.6f64, 0.2f64), (5.6, -6.3, -0.9)] {
        let c = at(x, y, 0.4);
        let f = v(a.sin(), -a.cos(), 0.0);
        o.push(add(Ellipsoid(c, v(0.95, 1.25, 0.8), M3([f.cross(UP), f, UP])), 0.06));
        o.push(add(Sphere(c + f * 1.3 + UP * 0.6, cfg.pick(0.6, 0.7)), 0.06));
        o.push(add(Cone(c - f * 1.0 + UP * 0.3, c - f * 2.0 + UP * 0.9, 0.55, 0.4), 0.06));
    }
    o
}

/// Face, cloth wound round the head over the ears, looking up at the beam.
fn head(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let l = Local(t.p(0.0, -0.4, 19.6), rot(-4.0, 4.0, -3.0), 0.98);
    let mut o = face(cfg, &l, Mouth::Grit, (0.05, 0.25), (0.5, 0.46), 0.0);
    // cloth round the head: a band over the brow and the ears
    let ring = |r: f64, up: f64| -> Vec<[f64; 3]> {
        linspace(0.0, 2.0 * PI, 33).map(|a: f64| [r * a.sin(), 0.12 - 1.07 * r * a.cos(), 0.55 + 0.75 * a.cos() + up]).collect()
    };
    o.push(add(l.tube(&ring(2.0, 0.6), &[cfg.pick(0.42, 0.5)]), 0.06));
    // the cloth wads stuffed in the ears
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.85, 0.1, -0.2], [0.5, 0.5, 0.55]), 0.06));
    }
    o
}

/// The base: a stone platform, worn at the edges.
pub fn build(cfg: &Cfg) -> Result<Built> {
    let relief = heightfield(Style::Flagstone, 1818);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| relief(x, y))];
    ops.extend(frame(cfg));
    ops.extend(sparrows(cfg));
    ops.extend(body(cfg));
    ops.extend(arms(cfg));
    ops.extend(ropes(cfg));
    ops.extend(head(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}
