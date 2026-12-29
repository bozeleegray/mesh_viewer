//! Berserker Commander (#1047), Medium, 25 mm base: she gives the sign for the charge. One boot on a boulder, the greataxe thrown up in the
//! right fist, she blows a war horn; five javelins stand in the quiver on her back, the sixth marks how far the enemy got. The marmot whose
//! boulder it is covers its ears.
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::animal_lord::{band, cord};
use crate::kits::folk::{at, boulder, curve, face, grip, plait, Gown, Local, Mouth, H};
use crate::kits::legends::{blades, floor, fur, soil};
use crate::kits::outfit::AxeBlade;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const S: f64 = 0.98;
const ROCK: f64 = 4.4;
const FEET: [V3; 2] = [at(-3.0, 3.6, 1.6), at(3.0, -2.6, ROCK + 1.2)];
const AXE: V3 = at(-6.6, -1.6, 27.0);

/// The joints, and the line of the horn from her lips to the middle of its mouth. Her left hand holds it.
fn joints() -> (Joints, [V3; 4]) {
    let mut p = Pose {
        scale: S,
        pelvis: at(-0.2, 0.8, 15.2),
        pelvis_rot: v(0.0, 0.0, 8.0),
        chest_rot: v(-6.0, 0.0, 4.0),
        head_rot: v(-7.0, 0.0, 4.0),
        head_scale: 1.16,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(AXE, AXE),
        elbow_pole: Sides(v(-1.0, 0.5, 0.0), v(1.0, -0.1, -0.6)),
        toe: Sides(v(-0.6, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        ..Pose::default()
    };
    let j = p.solve();
    let lips = j.on_head(v(0.0, -2.35, -1.25));
    let horn = [lips, lips + v(1.1, -2.1, -0.5), lips + v(2.9, -3.7, 0.5), lips + v(4.3, -4.0, 3.0)];
    p.hand = Sides(AXE, horn[1].lerp(horn[2], 0.35));
    (p.solve(), horn)
}

fn heath(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, soil(cfg, 2501))];
    o.push(add(boulder(at(2.6, -3.6, 1.3), v(5.0, 4.5, ROCK - 1.3), rot(0.0, 0.0, 25.0), 2502), 0.25));
    o.push(add(boulder(at(-7.4, -2.6, 0.5), v(1.9, 1.5, 1.4), rot(8.0, 0.0, 40.0), 2503), 0.2));
    for (i, (x, y)) in [(-8.0, 1.6), (6.8, 5.4), (-0.6, 9.2), (-4.6, -8.8)].into_iter().enumerate() {
        o.extend(blades(cfg, at(x, y, 0.3), 3.6, cfg.choose(8, 5), 2504 + i as u64));
    }
    // the sixth javelin
    let d = v(-0.12, 0.3, 1.0).unit();
    o.extend(javelin(cfg, at(-6.8, -5.6, 0.2) - d * 0.8, d, 16.0, false));
    o
}

/// Javelin from p along d. head: with its iron, else the point is in the ground.
fn javelin(cfg: &Cfg, p: V3, d: V3, len: f64, head: bool) -> Vec<Op> {
    let r = cfg.r_haft(0.4);
    let q = p + d * len;
    let mut o = vec![add(Cone(p, q, r, r), 0.06)];
    let mid = p + d * (0.5 * len);
    if head {
        let m = basis(d, v(0.0, 1.0, 0.0));
        o.push(add(Ellipsoid(q + d * 1.2, v(0.78, cfg.pick(0.36, 0.5), 1.9), m), 0.08));
        o.push(add(Ring(q - d * 0.4, d, r, cfg.pick(0.22, 0.34)), 0.05));
    } else {
        for k in [-0.7, 0.0, 0.7] {
            o.push(add(Ring(mid + d * k, d, r, cfg.pick(0.2, 0.32)), 0.05));
        }
        // a strip of the enemy's cloak on it
        let a = p + d * (0.82 * len);
        o.push(add(curve(&[a, a + v(-0.9, 1.2, -0.9), a + v(-0.5, 2.6, -1.7), a + v(-1.4, 3.7, -3.0)], &[0.5, 0.62, 0.6, cfg.pick(0.32, 0.5)]), 0.1));
    }
    o
}

/// Leather cuirass with a studded yoke, a kilt of fur strips, trousers and wrapped boots.
fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.0, 1.04);
    let c = Local(j.chest, j.rc, S);
    for s in [-1.0, 1.0] {
        o.extend(pose::arm(j, s, 1.04, true));
        o.extend(pose::leg(j, s, 1.08));
        let (body, det) = pose::boot_ops(j, s, true, 0.62, j.ankle[s][2] - 1.2);
        o.extend(body);
        o.extend(det);
        o.push(add(c.ell([s * 1.35, -1.75, 0.7], [1.45, 1.0, 1.25]), 0.35));
        o.push(add(Cone(j.wrist[s], j.hand[s], 0.64, 0.64), 0.15));
        o.push(band(cfg, j.sh[s], j.elbow[s], 0.72, 1.02));
        let (e, w) = (j.elbow[s], j.wrist[s]);
        o.push(add(Cone(e.lerp(w, 0.35), e.lerp(w, 0.98), 1.0, 0.82), 0.06));
        o.push(band(cfg, e, w, 0.36, 0.98));
        o.push(band(cfg, e, w, 0.96, 0.82));
        // cords wound round the boots
        let (a, k) = (j.ankle[s], j.knee[s]);
        for t in [0.12, 0.26, 0.4] {
            o.push(add(Ring(a.lerp(k, t), ((k - a).unit() + v(0.25 * s, 0.1, 0.0)).unit(), 1.0 + 0.2 * t, cfg.pick(0.24, 0.38)), 0.05));
        }
    }
    // seams and studs of the cuirass
    if !cfg.fdm {
        o.push(sub(c.tube(&[[0.0, -2.5, 2.2], [0.0, -2.45, 0.5], [0.0, -2.35, -2.0]], &[0.12]), 0.05));
        for z in [1.6, 0.6, -0.4, -1.4] {
            o.push(add(c.cone([-0.45, -2.45, z], [0.45, -2.45, z + 0.3], 0.16, 0.16), 0.04));
        }
    }
    let l = Local(j.pelvis, rot(0.0, 0.0, 8.0), S);
    let g = Gown {
        rows: vec![[-4.2, 4.1, 3.7, 0.0, -0.2], [-1.0, 3.55, 2.8, 0.0, 0.0], [1.4, 2.95, 2.2, 0.0, 0.0], [2.4, 2.8, 2.1, 0.0, 0.0]],
        folds: |a: f64, z: f64| 0.3 * ((1.4 - z) / 5.0).clamp(0.0, 1.0) * (6.0 * a).cos(),
        frame: l,
    };
    let n = cfg.choose(18, 11);
    for row in 0..3 {
        for i in 0..n {
            let a = 360.0 * (i as f64 + 0.5 * f64::from(row % 2)) / n as f64;
            let z = 0.2 - 1.5 * f64::from(row);
            let (p, q) = (g.on(a, z, 0.1).0, g.on(a + 5.0, z - 2.3, 0.25).0);
            o.push(add(curve(&[p, p.lerp(q, 0.5) + g.on(a, z, 0.0).1 * 0.15, q], &[0.42, 0.5, cfg.pick(0.27, 0.48)]), 0.1));
        }
    }
    o.push(add(g.band(-180.0, 180.0, 1.5, 0.15, cfg.pick(0.6, 0.68)), 0.1));
    let (b, out) = g.on(0.0, 1.5, 0.6);
    o.push(add(Ring(b, out, 0.95, cfg.pick(0.34, 0.48)), 0.08));
    o.push(add(Sphere(b, 0.5), 0.1));
    o.push(add(g, 0.3));
    o
}

/// Wolf pelt over the shoulders; its fur grows on `skin`.
fn pelt(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, S);
    let mut skin = vec![
        add(c.ell([0.0, 1.0, 2.5], [3.9, 1.95, 1.5]), 0.0),
        add(c.cone([0.0, 1.9, 2.2], [0.2, 2.6, -4.0], 1.7, 1.2), 0.6),
    ];
    for s in [-1.0, 1.0] {
        skin.push(add(c.ell_r([s * 3.7, 0.2, 2.9], [1.75, 1.9, 1.2], rot(0.0, s * 24.0, 0.0)), 0.6));
        // forelegs, crossed and pinned on the breast
        skin.push(add(c.tube(&[[s * 3.0, -0.8, 3.2], [s * 1.9, -2.1, 2.9], [-s * 0.2, -2.75, 1.8]], &[1.0, 0.75, 0.55]), 0.4));
    }
    let limbs = [
        (c.p(-4.6, 0.3, 2.5), c.p(0.0, 0.9, 2.7)),
        (c.p(4.6, 0.3, 2.5), c.p(0.0, 0.9, 2.7)),
        (c.p(0.0, 1.6, 2.4), c.p(0.2, 2.5, -4.2)),
    ];
    let coat = fur(cfg, &skin, &limbs, 0.95, (0.36, 1.7), 2520, |p| {
        let q = c.local(p);
        q[2] > -5.0 && !(q[1] < -1.6 && q[0].abs() < 1.2)
    });
    skin.extend(coat);
    skin.push(add(c.sphere([0.0, -2.95, 1.8], cfg.pick(0.72, 0.8)), 0.06)); // brooch
    skin
}

fn quiver(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, S);
    let (a, b) = (c.p(2.6, 3.6, -6.0), c.p(-1.4, 4.8, 3.0));
    let d = (b - a).unit();
    let mut o = vec![add(Cone(a, b, 1.25, 1.55), 0.15), add(Ring(b, d, 1.5, cfg.pick(0.34, 0.5)), 0.06), add(Ring(a.lerp(b, 0.35), d, 1.38, cfg.pick(0.3, 0.45)), 0.06)];
    let m = basis(d, UP);
    for (i, (x, y)) in [(0.0, 0.0), (0.85, 0.35), (-0.85, 0.35), (0.45, -0.75), (-0.5, -0.75)].into_iter().enumerate() {
        let e = (d + m * v(0.1 * x, 0.1 * y, 0.0)).unit();
        let len = 6.6 + 1.2 * (1.9 * i as f64).sin();
        o.extend(javelin(cfg, b + m * v(x, y, -1.0), e, len, true));
    }
    // strap over the breast
    let strap = [c.p(-2.6, 1.6, 3.0), c.p(-1.7, -2.2, 0.4), c.p(0.6, -2.5, -1.8), c.p(2.7, -1.1, -4.2), c.p(2.8, 2.2, -5.2)];
    o.push(add(curve(&strap, &[cfg.pick(0.44, 0.55)]), 0.1));
    o
}

/// Cheeks full of air, war paint, a circlet, two plaits.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs * 0.97);
    let mut o = face(cfg, &l, Mouth::Purse, (0.0, 0.05), (0.2, 0.3), 0.0);
    o.push(add(l.ell([0.0, 0.5, 0.65], [2.08, 2.08, 2.05]), 0.12));
    let hair = |s: f64, y: f64, z: f64| [s * 2.06 * (1.0 - ((y - 0.5) / 2.08).powi(2) - ((z - 0.65) / 2.05).powi(2)).max(0.0).sqrt(), y, z];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.15, -1.6, -1.15], [0.72, 0.65, 0.6]), 0.2)); // blown out
        o.push(add(l.tube(&[[s * 0.25, -2.1, 0.62], [s * 0.8, -2.05, 0.72], [s * 1.35, -1.6, 0.5]], &[0.2, 0.22, 0.14]), 0.06));
        for z in [-0.35, -0.75] {
            // stripes of paint, raised so that a brush finds them
            o.push(add(l.tube(&[[s * 0.85, -2.02, z], [s * 1.55, -1.45, z - 0.1]], &[cfg.pick(0.15, 0.25)]), 0.05));
        }
        let (a, b) = (l.p(s * 1.95, 0.5, -0.6), j.chest + j.rc * v(s * 2.9, -2.3, 1.4));
        o.extend(plait(cfg, &[a, a.lerp(b, 0.4) + v(0.9 * s, -0.5, 0.2), b, b + v(0.2 * s, -0.35, -3.2)], v(0.6 * s, -1.0, 0.0), 0.85));
        if !cfg.fdm {
            for z in [0.4, 1.1, 1.8] {
                o.push(sub(l.tube(&[hair(s, -0.7, z), hair(s, 0.6, z - 0.2), hair(s, 1.6, z - 0.7)], &[0.1, 0.13, 0.1]), 0.05));
            }
        }
    }
    let ring: Vec<[f64; 3]> = (0..=30).map(|i| { let (a, b) = (12.0 * f64::from(i)).to_radians().sin_cos(); [2.12 * a, 0.4 - 2.3 * b, 1.15 + 0.12 * b] }).collect();
    o.push(add(l.tube(&ring, &[cfg.pick(0.3, 0.45)]), 0.06));
    o.push(add(l.cone([0.0, -1.95, 1.1], [0.0, -2.05, 2.4], 0.5, cfg.pick(0.26, 0.45)), 0.08)); // spike of the circlet
    o
}

fn horn(cfg: &Cfg, j: &Joints, line: &[V3; 4]) -> Vec<Op> {
    let [a, b, c, e] = *line;
    let d = (e - c).unit();
    let mut o = vec![add(curve(&[a + v(0.0, 0.35, 0.0), b, c, e], &[cfg.pick(0.42, 0.52), 0.75, 1.15, 1.75]), 0.06)];
    o.push(add(Ring(e - d * 0.1, d, 1.62, cfg.pick(0.34, 0.48)), 0.08));
    o.push(sub(Cone(e - d * 1.6, e + d * 1.2, 0.5, 1.5), 0.08));
    for t in [0.05, 0.62] {
        o.push(add(Ring(c.lerp(e, t), (e - c).unit(), 1.22 + 0.4 * t, cfg.pick(0.27, 0.4)), 0.06));
    }
    let h = j.hand[1.0];
    let axis = (c - b).unit();
    let along = (h - j.elbow[1.0]).unit();
    // the fist closes round it from below
    o.extend(grip(cfg, h, axis, (v(0.35, 0.1, -1.0) + along * 0.2).perp(axis).unit(), 0.9, 0.95, 1.0));
    // strap from the horn to the belt side
    let end = j.chest + j.rc * v(2.2, -1.9, -2.6);
    o.push(cord(cfg, &[c + v(0.0, 0.0, -0.9), c.lerp(end, 0.5) + v(1.4, -0.6, -2.0), end], 0.45));
    o
}

/// Greataxe with two bearded blades and a zigzag of thunder cut into them.
fn axe(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let d = v(0.12, -0.16, 1.0).unit();
    let r = cfg.r_haft(0.5);
    let (butt, eye) = (h - d * 6.4, h + d * 6.6);
    let mut o = vec![add(Cone(butt, eye + d * 1.9, 1.08 * r, r), 0.04), add(Sphere(butt, 0.82), 0.08)];
    o.push(add(Cone(eye + d * 1.6, eye + d * 3.8, 0.62, cfg.pick(0.22, 0.46)), 0.08));
    for i in 0..cfg.choose(9, 5) {
        let k = -2.0 + 4.0 * i as f64 / (cfg.choose(9, 5) - 1) as f64;
        o.push(add(Ring(h + d * k, d, r, cfg.pick(0.18, 0.28)), 0.05));
    }
    o.extend(grip(cfg, h, -d, v(-1.0, 0.5, 0.0), r, 0.98, -1.0));
    let side = v(1.0, 0.25, 0.0).perp(d).unit();
    let face = d.cross(side);
    o.push(add(Cuboid(eye, v(0.95, 0.85, 1.3), 0.3, M3([side, face, d])), 0.1));
    let outline = [[1.1, 0.4], [1.4, 1.5], [2.6, 2.7], [3.2, 3.2], [1.9, 3.85], [0.2, 4.1], [-1.6, 3.8], [-3.1, 3.0], [-2.2, 2.3], [-1.3, 1.4], [-1.1, 0.4]];
    let body = (cfg.pick(1.45, 1.7), cfg.pick(0.95, 1.3), 2.6);
    for s in [-1.0, 1.0] {
        o.push(add(AxeBlade::new(eye, d, side * s, face, &outline, body, (cfg.pick(0.6, 1.0), 0.24), 2530), 0.12));
        if !cfg.fdm {
            for f in [-1.0, 1.0] {
                let p = |a: f64, b: f64| eye + d * a + side * (s * b) + face * (f * 0.56);
                for w in [p(1.6, 2.5), p(0.3, 1.9), p(0.0, 2.9), p(-1.6, 2.3)].windows(2) {
                    o.push(sub(Cone(w[0], w[1], 0.17, 0.17), 0.03));
                }
            }
        }
    }
    o
}

/// Marmot on its hind legs, eyes shut, a paw on either ear.
fn marmot(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.cone([0.0, 0.2, 0.9], [0.0, 0.0, 2.8], 1.15, 0.85), 0.15),
        add(l.ell([0.0, -0.15, 3.8], [0.95, 1.0, 0.85]), 0.25),
        add(l.ell([0.0, -1.0, 3.6], [0.55, 0.5, 0.45]), 0.15),
        add(l.tube(&[[0.0, 1.1, 0.5], [0.4, 2.0, 0.4], [1.2, 2.5, 0.5]], &[0.55, 0.55, cfg.pick(0.35, 0.5)]), 0.15),
        add(l.sphere([0.0, -1.48, 3.75], cfg.pick(0.2, 0.3)), 0.04),
        sub(l.ell([0.0, -1.35, 3.28], [0.26, 0.3, 0.2]), 0.05), // it shouts, too
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 0.75, -0.6, 0.35], [0.45, 0.95, 0.4]), 0.12));
        o.push(add(l.tube(&[[s * 0.75, -0.25, 2.4], [s * 1.55, -0.45, 3.0], [s * 1.05, -0.2, 4.1]], &[0.45, 0.42, 0.45]), 0.08));
        if !cfg.fdm {
            o.push(sub(l.tube(&[[s * 0.3, -1.02, 4.12], [s * 0.52, -0.95, 3.98], [s * 0.72, -0.8, 4.1]], &[0.1]), 0.03));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (j, line) = joints();
    let mut ops = heath(cfg);
    ops.extend(clothes(cfg, &j));
    ops.extend(quiver(cfg, &j));
    ops.extend(pelt(cfg, &j));
    ops.extend(head(cfg, &j));
    ops.extend(axe(cfg, &j));
    ops.extend(horn(cfg, &j, &line));
    ops.extend(marmot(cfg, &Local(at(6.0, -4.5, ROCK - 1.6), rot(0.0, 0.0, 35.0), 0.95)));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let (j, horn) = joints();
        let hold = horn[1].lerp(horn[2], 0.35);
        for (a, b) in [(j.hand[-1.0], AXE), (j.hand[1.0], hold), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }
}
