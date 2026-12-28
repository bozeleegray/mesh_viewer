//! Midwife (#1715), Medium NPC, 25 mm base: a middle-aged woman hurrying out at night, lantern held out in front of her
//! in the right hand, a folded blanket over the left forearm and a satchel on the left hip. Her cloak swings with the
//! stride, sleeves pinned up above the elbow, and a kerchief knotted under the chin. She has just stepped off the garden
//! path, the gate post at her back.
//! She stands on the left half of the base, turned toward the gate, the path slabs running under her.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::sdf::{add, smax, Cone, Cuboid, Func, Op, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;

/// Where she stands: her left side toward the gate.
fn stand() -> Local {
    Local(at(-1.4, 2.0, 0.35), rot(0.0, 0.0, 10.0), 1.0)
}

/// Trunk: upright, a little forward on the stride.
fn trunk() -> Local {
    let b = stand();
    let m = b.1 * rot(3.0, 0.0, 0.0);
    Local(b.p(0.0, 0.0, 11.0) - m * v(0.0, 0.0, 11.0), m, 1.0)
}

/// Lantern: the grip of the ring handle, held out in front of her right side.
fn grip_point() -> V3 {
    stand().p(-3.4, -6.4, 11.4)
}

/// Long skirt and bodice, slim, with a rolled hem a little above the ankle.
fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let mut o = Vec::new();
    let folds = |a: f64, z: f64| {
        let k = ((12.0 - z) / 9.0).clamp(0.0, 1.0);
        k * (0.25 * (7.0 * a + 0.8 * (2.0 * a).sin()).cos() + 0.1 * (4.0 * a + 0.7).cos())
    };
    let skirt = Gown {
        rows: vec![[1.4, 3.05, 2.8, 0.0, 0.15], [4.2, 2.9, 2.65, 0.0, 0.05], [8.0, 2.7, 2.45, 0.0, 0.0], [11.0, 2.45, 2.05, 0.0, 0.0], [13.2, 2.1, 1.7, 0.0, 0.1]],
        folds,
        frame: b,
    };
    let hem = skirt.band(-180.0, 180.0, 1.6, 0.0, cfg.pick(0.26, 0.4));
    o.push(add(skirt, 0.0));
    o.push(add(hem, 0.1));
    let bodice = Gown {
        rows: vec![[11.4, 2.3, 1.95, 0.0, 0.0], [12.6, 2.25, 1.9, 0.0, 0.0], [14.6, 2.55, 1.95, 0.0, 0.0], [16.2, 2.45, 1.7, 0.0, 0.15], [17.4, 1.5, 1.25, 0.0, 0.1]],
        folds: |_, _| 0.0,
        frame: t,
    };
    o.push(add(bodice, 0.35));
    for s in [-1.0, 1.0] {
        o.push(add(t.ell([s * 1.05, -1.2, 13.8], [1.15, 0.95, 1.15]), 0.5));
    }
    // boots under the hem: the left foot a step forward
    for (s, x, y, turn) in [(1.0, 1.6, -1.6, 0.2), (-1.0, -1.7, -1.1, -0.25)] {
        let (a, f) = (b.p(x, y, 1.1), b.dir(turn, -1.0, 0.0));
        o.push(add(Cone(a, b.p(s * 1.3, 0.0, 5.0), 0.9, 1.1), 0.1));
        o.extend(shoe(a, f, 0.9));
    }
    // cloak over the shoulders: open at the front, falling to the calf, hanging from a shoulder clasp
    let cloak = Gown {
        rows: vec![[9.0, 3.5, 3.05, 0.0, 0.0], [12.0, 3.35, 2.95, 0.0, 0.0], [14.6, 3.3, 2.6, 0.0, 0.1], [16.6, 2.4, 1.85, 0.0, 0.2], [17.7, 1.6, 1.25, 0.0, 0.25]],
        folds: |a: f64, z: f64| ((13.0 - z) / 5.0).clamp(0.0, 1.0) * 0.18 * (5.0 * a + 0.4).cos(),
        frame: t,
    };
    let front = Func(move |p: V3| {
        let q = t.1.inv(p - t.0);
        (q[0].abs() - interp(q[2], &[(9.0, 1.3), (14.6, 0.9), (17.7, 0.4)])).max(-q[1] - 1.2)
    }, t.0 - v(6.0, 6.0, 0.0), t.0 + v(6.0, 6.0, 20.0));
    // o.push(add(Clip(cloak, front, 0.12), 0.05));
    // clasp: a round brooch on the breastbone, and the cloak's edge curving down
    o.push(add(Sphere(t.p(0.0, -1.5, 16.2), cfg.pick(0.34, 0.5)), 0.08));
    o
}

/// Right arm: holds the lantern out in front. Left arm: the blanket folded over the forearm.
fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = Vec::new();
    let arm = |o: &mut Vec<Op>, s: f64, hand: V3, out: V3, reach: f64, pole: V3| {
        let sh = t.p(s * 2.6, 0.15, 15.5);
        let (e, w) = two_bone(sh, hand + out * reach, 4.0, 3.8, pole);
        let (d1, d2) = ((e - sh).unit(), (w - e).unit());
        let cuff = mix(sh, e, 0.66);
        o.push(add(Sphere(sh, 1.25), 0.35));
        o.push(add(Cone(sh, cuff, 1.25, 1.3), 0.35));
        for (z, r) in [(0.0, 1.05), (0.42, 0.98)] {
            o.push(add(hoop(cuff + d1 * z, d1, r, cfg.pick(0.34, 0.44)), 0.06)); // sleeve pinned up above the elbow
        }
        o.push(add(Cone(cuff, e, 1.08, 0.95), 0.12));
        o.push(add(Cone(e, mix(e, w, 0.4), 0.96, 1.05), 0.12));
        o.push(add(Cone(mix(e, w, 0.4), w, 1.05, 0.66), 0.12));
        o.push(add(Cone(w - d2 * 0.3, hand + out * (reach - 0.5), 0.68, 0.6), 0.15));
    };
    // right arm: the lantern ring in the fist
    let hand = grip_point();
    let b = stand();
    let out = b.dir(0.0, -1.0, 0.0);
    let pole = b.dir(-0.6, 0.5, -1.0);
    arm(&mut o, -1.0, hand, out * 0.2 - UP * 0.1, 0.6, pole);
    o.extend(grip(cfg, hand, b.dir(1.0, 0.0, 0.0), UP, 0.4, 0.95, -1.0));

    // left arm: the blanket folded over the forearm, the hand under its end
    let hand = b.p(4.4, -4.0, 8.2);
    let out = b.dir(0.3, -0.5, 0.1);
    arm(&mut o, 1.0, hand, out, 0.8, b.dir(0.8, 0.3, -1.0));
    let (e, w) = two_bone(t.p(2.6, 0.15, 15.5), hand + out * 0.8, 4.0, 3.8, b.dir(0.8, 0.3, -1.0));
    let blanket = curve(&[mix(e, w, 0.2) + UP * 0.2, mix(e, w, 0.6) + UP * 1.2, w + UP * 1.4, w - UP * 0.2], &[cfg.pick(1.0, 1.2), cfg.pick(1.1, 1.3), 1.0]);
    o.push(add(blanket, 0.2));
    o.push(add(Cuboid(w + UP * 1.3, v(1.3, 1.3, 0.3), 0.2, M3::ID), 0.08)); // folded top edge
    o
}

/// Lantern: a tin box with a cap and a ring handle, the grip above it.
fn lantern(cfg: &Cfg) -> Vec<Op> {
    let hand = grip_point();
    let c = hand - UP * 2.6;
    let mut o = vec![
        add(Cuboid(c, v(1.05, 1.05, 1.9), 0.35, M3::ID), 0.1),
        add(Cone(c + UP * 1.95, c + UP * 2.9, 1.35, 0.5), 0.1), // cap
        add(Sphere(c + UP * 3.0, cfg.pick(0.32, 0.45)), 0.06),  // finial
    ];
    // bail: a loop from the cap up to the grip
    let s = cfg.pick(0.3, 0.42);
    o.push(add(curve(&[c + v(-0.9, 0.0, 2.0), hand + v(-0.6, 0.0, 0.5), hand, hand + v(0.6, 0.0, 0.5), c + v(0.9, 0.0, 2.0)], &[s, s, s, s, s]), 0.08));
    // a bright pane: the flame is not modeled, only the cage bars
    for x in [-0.5, 0.5] {
        o.push(add(Cuboid(c + v(x, -1.06, 0.0), v(0.1, 0.1, 1.85), 0.02, M3::ID), 0.04));
    }
    o
}

/// Satchel on the left hip, its strap over the right shoulder.
fn satchel(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let c = b.p(3.6, 0.8, 6.9);
    let mut o = vec![
        add(Cuboid(c, v(1.35, 1.0, 1.25), 0.35, b.1 * rot(0.0, 0.0, 12.0)), 0.1),
        add(Cuboid(c + UP * 1.3, v(1.35, 1.0, 0.25), 0.15, b.1 * rot(0.0, 0.0, 12.0)), 0.08), // flap
    ];
    let strap = curve(&[c + UP * 1.2 + b.dir(0.0, 0.8, 0.0), b.p(0.5, 0.0, 14.4), b.p(-1.8, -0.5, 14.5)], &[cfg.pick(0.26, 0.36), 0.26, 0.26]);
    o.push(add(strap, 0.05));
    o
}

/// Calm face under a kerchief knotted beneath the chin; eyes lowered in thought, a closed mouth.
fn head(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let l = Local(t.p(0.0, -0.4, 19.6), rot(-4.0, 4.0, -3.0), 0.98);
    let mut o = vec![
        add(Cone(t.p(0.0, 0.2, 16.6), l.p(0.0, 0.3, -1.0), 1.1, 1.02), 0.3),
        add(l.ell([0.0, 0.1, 0.3], [1.8, 1.95, 1.95]), 0.1),
        add(l.ell([0.0, -0.6, -0.8], [1.5, 1.3, 1.35]), 0.5),
        add(l.ell([0.0, -1.45, -1.55], [0.9, 0.85, 0.72]), 0.35), // chin
        add(l.ell([0.0, -1.3, -0.3], [0.5, 0.55, 0.5]), 0.1),     // nose bridge
        add(l.sphere([0.0, -1.95, -0.25], 0.36), 0.08),           // nose tip
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.0, -1.25, -0.62], [0.58, 0.5, 0.5]), 0.25)); // cheeks
        o.push(add(l.ell([s * 0.6, -1.84, 0.12], [0.44, 0.2, 0.16]), 0.05)); // lids, lowered
        o.push(add(l.tube(&[[s * 0.3, -2.0, 0.6], [s * 0.7, -2.02, 0.7], [s * 1.1, -1.7, 0.4]], &[cfg.pick(0.13, 0.2)]), 0.05)); // laugh lines, soft
        o.push(add(l.ell([s * 1.85, 0.1, -0.2], [cfg.pick(0.28, 0.4), 0.42, 0.55]), 0.1)); // ears
    }
    // closed mouth, a small firm line
    o.push(add(l.tube(&[[-0.45, -1.92, -1.05], [0.0, -2.0, -1.02], [0.45, -1.92, -1.05]], &[cfg.pick(0.12, 0.18)]), 0.05));
    // kerchief: a cloth cap round the head, a rolled edge over the brow, the knot under the chin
    let ring = |r: f64, up: f64| -> Vec<[f64; 3]> {
        linspace(0.0, 2.0 * PI, 33).map(|a: f64| [r * a.sin(), 0.12 - 1.07 * r * a.cos(), 0.55 + 0.75 * a.cos() + up]).collect()
    };
    let m = l;
    let cloth = move |p: V3| {
        let q = m.1.inv(p - m.0) / m.2;
        let r = v(q[0] / 2.05, (q[1] - 0.2) / 2.22, (q[2] - 0.4) / 2.2).len();
        let a = q[0].atan2(0.12 - q[1]);
        let low = 0.55 + 0.75 * a.cos();
        let crease = if q[2] < 2.2 { 0.06 * (9.0 * a + 3.0 * q[2]).sin() } else { 0.06 * (3.0 * q[0] + q[1]).sin() };
        smax((r - 1.0) * 1.9 + crease, (low - q[2]) * 0.8, 0.1) * m.2 * 0.85
    };
    o.push(add(Func(cloth, l.0 - V3::splat(3.0), l.0 + V3::splat(3.1)), 0.04));
    o.push(add(l.tube(&ring(2.0, 0.1), &[cfg.pick(0.32, 0.42)]), 0.06));
    // knot under the chin with two ends hanging
    o.push(add(l.ell([0.0, -2.1, 1.6], [0.6, 0.5, 0.5]), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.25, -2.05, 1.7], [s * 0.95, -2.3, 1.2], [s * 1.25, -2.05, 0.4]], &[0.38, 0.42, cfg.pick(0.28, 0.36)]), 0.08));
    }
    o
}

/// The base: a path of flagstones under her and a low gate post at the edge.
fn gate(cfg: &Cfg) -> Vec<Op> {
    let c = at(-8.6, -6.4, 0.0);
    let mut o = vec![add(Cuboid(c + UP * 3.0, v(1.1, 1.1, 3.0), 0.2, M3::ID), 0.05)];
    o.push(add(Cuboid(c + UP * 4.6 + v(0.0, 0.0, 0.0), v(0.6, 0.6, 0.6), 0.2, M3::ID), 0.05));
    let _ = cfg;
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let relief = heightfield(Style::Flagstone, 1715);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| relief(x, y))];
    ops.extend(gate(cfg));
    ops.extend(body(cfg));
    ops.extend(arms(cfg));
    ops.extend(satchel(cfg));
    ops.extend(lantern(cfg));
    ops.extend(head(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}
