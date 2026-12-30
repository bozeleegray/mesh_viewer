//! Hobgoblin Warlord (#1060), Medium, 25 mm base: in full plate, the crown of the last king on the helm, a boot on the king's own statue.
//! The stone eyes look up at the boot. Nine javelins stand like a peacock's tail behind the shoulders.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{at, boulder, curve, face, Local, Mouth, H};
use crate::kits::garb::Drape;
use crate::kits::great_dragon::crown;
use crate::kits::legends::{blades, floor, soil};
use crate::kits::legion::{cuirass, greave, pauldron, skirt, soldier, sword, vambrace};
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::prims::Plate;
use crate::kits::sculpt;
use crate::models::hobgoblin;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Where the boot stands on the statue.
const BROW: f64 = 5.6;
const FEET: [V3; 2] = [at(-3.3, 3.4, 1.4), at(3.0, -3.2, BROW + 1.2)];
const SWORD: V3 = at(-7.2, -1.8, 29.0);
/// Middle of the shield, and the way it faces.
const SHIELD: V3 = at(7.0, -4.6, 18.6);
const FACES: V3 = v(0.5, -0.86, 0.06);
/// Its half width.
const WIDE: f64 = 3.3;

fn strap() -> V3 {
    SHIELD - FACES.unit() * 1.35
}

fn joints() -> Joints {
    Pose {
        scale: 1.04,
        pelvis: at(-0.2, 1.5, 15.6),
        pelvis_rot: v(0.0, 0.0, 6.0),
        chest_rot: v(-2.0, 0.0, 4.0),
        head_rot: v(4.0, 0.0, 4.0),
        head_scale: 1.12,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(SWORD, strap()),
        elbow_pole: Sides(v(-1.0, 0.3, -0.3), v(1.0, 0.5, -0.5)),
        toe: Sides(v(-0.55, -1.0, 0.0), v(0.15, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// The statue has sunk to the lip. It wore the same crown: there is only the dent.
fn ruins(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, soil(cfg, 3101))];
    let l = Local(at(3.1, -4.3, 2.35), rot(0.0, 0.0, 14.0) * rot(-16.0, 5.0, 0.0), 1.5);
    let mut king = face(cfg, &l, Mouth::Shut, (0.0, 0.2), (0.35, 0.36), 0.2);
    king[0].k = 0.2;
    o.extend(king);
    o.push(add(l.ell([0.0, 0.6, 0.45], [2.0, 1.95, 1.75]), 0.15));
    // curls below the dent, brows, the nose has lost its tip
    let n = cfg.choose(13, 9);
    for a in linspace(-105.0, 105.0, n) {
        let (s, c) = a.to_radians().sin_cos();
        o.push(add(l.sphere([1.98 * s, 0.25 - 2.12 * c, 1.0 - 0.1 * s.abs()], cfg.pick(0.34, 0.42)), 0.08));
    }
    let dent: Vec<[f64; 3]> = linspace(0.0, 360.0, 33).map(|a| { let (s, c) = a.to_radians().sin_cos(); [1.9 * s, 0.45 - 2.0 * c, 1.42] }).collect();
    o.push(sub(l.tube(&dent, &[0.28]), 0.08));
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[0.25 * s, -2.05, 0.62], [0.8 * s, -2.05, 0.78], [1.35 * s, -1.6, 0.55]], &[0.24, 0.28, 0.18]), 0.08)); // raised brows
    }
    o.push(sub(l.sphere([0.35, -3.0, -0.55], 0.5), 0.05));
    o.push(sub(l.tube(&[[1.7, -1.35, 1.2], [1.3, -1.8, 0.3], [1.75, -1.3, -0.5], [1.5, -1.3, -1.4]], &[0.16, 0.13, 0.13, 0.1]), 0.04)); // a crack
    // the rest of him: a stone hand that still points, blocks of the plinth
    let h = Local(at(-3.6, -8.0, 0.9), rot(0.0, 0.0, -30.0) * rot(8.0, 6.0, 0.0), 1.15);
    o.push(add(h.cone([0.0, 2.1, -0.1], [0.0, 0.7, 0.1], 0.95, 0.72), 0.1));
    o.push(add(h.ell([0.0, 0.0, 0.15], [0.95, 1.05, 0.62]), 0.2));
    o.push(add(h.tube(&[[-0.6, -0.8, 0.3], [-0.68, -1.7, 0.42], [-0.7, -2.5, 0.38]], &[0.36, 0.33, cfg.pick(0.3, 0.42)]), 0.08));
    for x in [-0.12, 0.34, 0.76] {
        o.push(add(h.tube(&[[x, -0.75, 0.35], [x, -1.35, 0.35], [x, -1.2, -0.25]], &[0.34, 0.33, 0.3]), 0.06));
    }
    o.push(add(h.cuboid([0.0, 1.75, 0.0], [1.05, 0.22, 1.0], 0.1), 0.05)); // cuff
    o.push(add(boulder(at(-8.0, -2.6, 0.5), v(1.9, 1.6, 1.4), rot(0.0, 7.0, 30.0), 3102), 0.2));
    o.push(add(boulder(at(7.6, 3.4, 0.5), v(2.4, 1.8, 1.7), rot(6.0, 0.0, 75.0), 3103), 0.2));
    for (i, (x, y)) in [(-8.6, 3.0), (4.4, 8.0), (8.4, -4.2), (-0.6, -9.6)].into_iter().enumerate() {
        o.extend(blades(cfg, at(x, y, 0.3), 3.4, cfg.choose(8, 5), 3104 + i as u64));
    }
    o
}

/// Nine javelins in a fan, on a hub of leather over the cape.
fn fan(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, j.s);
    let hub = c.p(0.0, 4.1, -2.2);
    let r = cfg.r_haft(0.4);
    let dir = |a: f64| { let (s, n) = a.to_radians().sin_cos(); c.dir(s, 0.02, n) };
    let mut o = vec![
        add(Cone(c.p(0.0, 1.8, -2.0), hub, 1.7, 1.65), 0.15),
        add(Cone(hub, hub + c.dir(0.0, 1.0, 0.0) * 0.8, 1.75, 1.2), 0.1),
    ];
    let mut tie = Vec::new();
    for i in 0..9 {
        let d = dir(-40.0 + 10.0 * f64::from(i));
        let len = 12.6 - 2.4 * (f64::from(i - 4) / 4.0).powi(2) + if i % 2 == 0 { 0.8 } else { 0.0 };
        let (p, q) = (hub - d * 0.6, hub + d * len);
        o.push(add(Cone(p, q, r, r), 0.06));
        o.push(add(Ellipsoid(q + d * 1.1, v(0.72, cfg.pick(0.36, 0.5), 1.8), basis(d, c.dir(0.0, 1.0, 0.0))), 0.08));
        o.push(add(Ring(q - d * 0.4, d, r, cfg.pick(0.22, 0.34)), 0.05));
        tie.push(hub + d * 5.4);
    }
    // the bow that keeps them apart
    let (first, last) = (hub + dir(-46.0) * 5.4, hub + dir(46.0) * 5.4);
    let line = [vec![first], tie, vec![last]].concat();
    o.push(add(curve(&line, &[cfg.pick(0.42, 0.54)]), 0.08));
    o.push(add(Sphere(first, 0.62), 0.06));
    o.push(add(Sphere(last, 0.62), 0.06));
    o
}

/// Heater shield with the crown of the conquered on it, upside down.
fn shield(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let n = FACES.unit();
    let up = UP.perp(n);
    let side = up.cross(n);
    let w = WIDE;
    let half = [(1.0, 3.9), (1.0, 0.9), (0.93, -0.9), (0.72, -2.8), (0.4, -4.4), (0.0, -5.6)];
    let mut line: Vec<(f64, f64)> = vec![(0.0, 4.25)];
    line.extend(half.iter().map(|&(x, z)| (w * x, z)));
    line.extend(half[..5].iter().rev().map(|&(x, z)| (-w * x, z)));
    let t = cfg.pick(0.95, 1.25);
    let p = |x: f64, z: f64, out: f64| SHIELD + side * x + up * z + n * out;
    let mut o = vec![add(Plate::new(SHIELD, side, up, &line, t).rounded(0.15), 0.05)];
    for i in 0..line.len() {
        let (a, b) = (line[i], line[(i + 1) % line.len()]);
        let k = 0.93;
        o.push(add(Cone(p(k * a.0, k * a.1, 0.42), p(k * b.0, k * b.1, 0.42), cfg.pick(0.34, 0.46), cfg.pick(0.34, 0.46)), 0.06));
    }
    let device = [(-1.7, 1.6), (1.7, 1.6), (1.95, -1.5), (1.0, -0.1), (0.0, -2.1), (-1.0, -0.1), (-1.95, -1.5)];
    o.push(add(Plate::new(SHIELD + n * 0.6, side, up, &device, cfg.pick(0.9, 1.1)).rounded(0.08), 0.05));
    for (x, z) in [(-1.95, -1.5), (0.0, -2.1), (1.95, -1.5)] {
        o.push(add(Sphere(p(x, z, 0.75), cfg.pick(0.4, 0.5)), 0.04));
    }
    for x in [-1.0, 0.0, 1.0] {
        o.push(add(Sphere(p(x, 1.05, 1.05), cfg.pick(0.29, 0.42)), 0.03));
    }
    if !cfg.fdm {
        // it has been in use
        for (a, b) in [((-2.6, 2.9), (-1.4, 2.2)), ((1.2, -2.9), (2.0, -2.2)), ((-1.6, -3.2), (-0.7, -2.7))] {
            o.push(sub(Cone(p(a.0, a.1, 0.5), p(b.0, b.1, 0.5), 0.14, 0.14), 0.03));
        }
    }
    // the arm in its straps
    let h = j.hand[1.0];
    o.push(add(Ellipsoid(h, v(1.0, 0.95, 1.0), M3::ID), 0.15));
    for z in [-0.6, 0.0, 0.6] {
        o.push(add(Cone(h + side * 0.9 + up * z - n * 0.4, h - side * 0.7 + up * z - n * 0.6, cfg.pick(0.32, 0.48), cfg.pick(0.3, 0.48)), 0.06));
    }
    o.push(add(Cone(h, h + n * 1.2, 0.85, 0.95), 0.1));
    o
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (mut o, det, ears) = hobgoblin::head_ops(cfg, j);
    // it is the first part of its own list and takes no blend there
    o[0].k = 0.4;
    o.extend(ears);
    o.extend(det);
    o.extend(hobgoblin::helm_ops(cfg, j));
    // gold on iron, and it does not quite fit
    let l = Local(j.on_head(v(0.0, 0.2, 1.35)), j.rh * rot(-4.0, 6.0, 0.0), j.hs);
    o.extend(crown(cfg, &l, 2.42));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = ruins(cfg);
    ops.extend(soldier(&j, [H + 0.15, H + BROW - 0.05]));
    ops.extend(cuirass(cfg, &j));
    ops.extend(skirt(cfg, &j, 4.4));
    for s in [-1.0, 1.0] {
        ops.extend(greave(cfg, &j, s));
        ops.extend(vambrace(cfg, &j, s));
        ops.extend(pauldron(cfg, &j, s, 1.08));
        // sabatons: lames over the instep
        let f = j.toe[s].with_z(0.0).unit();
        for (y, z, r) in [(0.7, -0.05, 0.92), (1.45, -0.35, 0.9), (2.2, -0.62, 0.82)] {
            ops.push(add(Ring(j.ankle[s] + f * y + UP * (z - 0.35), (f - UP * 0.35).unit(), r, cfg.pick(0.27, 0.4)), 0.08));
        }
    }
    // cape, held by two bosses
    let c = Local(j.chest, j.rc, j.s);
    let top = c.p(0.0, 2.5, 2.9);
    ops.push(add(Drape::new(top[0], (3.3, 5.4), (top[1], 6.6), (top[2], H + 1.5), cfg.pick(1.0, 1.35), 3110, (2.7, 0.45, 0.2)), 0.25));
    for s in [-1.0, 1.0] {
        ops.push(add(Cone(c.p(2.9 * s, 2.4, 2.8), c.p(2.3 * s, -1.6, 3.0), 0.7, 0.55), 0.2));
        ops.push(add(Sphere(c.p(2.3 * s, -2.0, 2.8), 0.68), 0.06));
    }
    ops.extend(fan(cfg, &j));
    ops.extend(head(cfg, &j));
    ops.extend(shield(cfg, &j));
    ops.extend(sword(cfg, j.hand[-1.0], v(-0.04, -0.3, 0.95), v(0.6, -1.0, 0.0), [10.6, 0.85], [3.2, 1.9], 1.4, v(-1.0, 0.2, 0.0)));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], SWORD), (j.hand[1.0], strap()), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }
}
