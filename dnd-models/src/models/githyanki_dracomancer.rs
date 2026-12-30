//! Githyanki Dracomancer (#1056), Medium, 25 mm base: a lesson in breathing fire. He hovers on a twist of flames and calls up a dragon's head of
//! fire, one hand under its jaw, the other showing it where to aim. The red wyrmling at his feet does its best to keep up and has produced a
//! smoke ring.
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::folk::{at, curve, lock, tongue, wide_sleeve_on, Gown, Local, Mouth, H};
use crate::kits::gith;
use crate::kits::legends::{fins, floor, shingles, toes};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-1.4, 2.4, 5.4), at(1.5, 0.2, 7.2)];
const AIM: V3 = at(-4.9, -6.8, 26.4);
const CHIN: V3 = at(7.2, -3.4, 25.8);
/// Middle of the skull of the dragon of fire.
const FIRE: V3 = at(7.4, -1.6, 29.2);

fn joints() -> Joints {
    Pose {
        scale: 1.0,
        pelvis: at(-0.4, 1.2, 18.6),
        pelvis_rot: v(-3.0, 0.0, 4.0),
        chest_rot: v(5.0, 0.0, 6.0),
        head_rot: v(4.0, 0.0, -22.0),
        head_scale: 1.12,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(AIM, CHIN),
        elbow_pole: Sides(v(-0.9, 0.4, -0.7), v(0.6, 0.6, -1.0)),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Head of a dragon in the frame l: the skull 2 units wide at the origin, the snout toward -y. open: how far the jaw drops, in degrees.
fn dragon_head(cfg: &Cfg, l: &Local, open: f64) -> Vec<Op> {
    let least = |r: f64| (cfg.pick(r * l.s, (r * l.s).max(0.5))) / l.s;
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.0], [1.15, 1.35, 1.0]), 0.1),
        add(l.cone([0.0, -0.6, 0.0], [0.0, -3.4, -0.1], 0.95, 0.58), 0.25 * l.s),
        add(l.ell([0.0, -3.5, 0.1], [0.62, 0.55, 0.5]), 0.12),
    ];
    let j = Local(l.p(0.0, 0.1, -0.5), l.r * rot(open, 0.0, 0.0), l.s);
    o.push(add(j.cone([0.0, 0.0, -0.1], [0.0, -3.0, -0.2], 0.78, least(0.42)), 0.1));
    o.push(add(j.cone([0.0, -2.9, -0.3], [0.0, -3.1, -1.0], 0.35, least(0.2)), 0.08)); // horn of the chin
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.7, 0.4, 0.6], [s * 1.2, 1.7, 1.3], [s * 1.3, 3.3, 1.4], [s * 1.0, 4.4, 2.1]], &[0.45 * l.s, 0.4 * l.s, 0.33 * l.s, least(0.2) * l.s]), 0.1));
        o.push(add(l.cone([s * 0.9, 0.5, -0.3], [s * 1.9, 1.7, -0.5], 0.38, least(0.18)), 0.1));
        o.push(add(l.cone([s * 0.3, -0.8, 0.85], [s * 0.95, 0.2, 0.85], 0.32, 0.32), 0.1)); // brow
        o.push(add(l.sphere([s * 0.72, -0.75, 0.42], 0.3), 0.04));
        o.push(add(l.cone([s * 0.28, -3.6, 0.5], [s * 0.32, -3.3, 0.85], 0.24, least(0.14)), 0.06));
        for y in [-3.3, -2.5, -1.7] {
            if !cfg.fdm || y < -3.0 {
                o.push(add(l.cone([s * 0.46, y, -0.3], [s * 0.48, y - 0.1, -0.95], 0.2, least(0.12)), 0.03));
            }
        }
    }
    o
}

/// Scorched stone with cracks, and the fire that carries him.
fn below(cfg: &Cfg) -> Vec<Op> {
    let (a, b) = (Noise3::new(3.0, 3001), Noise3::new(0.8, 3002));
    let crust = move |x: f64, y: f64| 0.18 + 0.42 * (a.at(v(x, y, 0.0)).abs() / 0.16).min(1.0) + 0.07 * b.at(v(x, y, 1.0));
    let mut o = vec![floor(DIAM, crust)];
    let c = at(-0.2, 1.2, 0.0);
    o.extend(gith::strands(cfg, c, [3.6, 1.4], [H - 0.2, H + 11.5], 0.9, 4, [1.15, 0.8]));
    for i in 0..9 {
        let a = f64::to_radians(40.0 * f64::from(i) + 12.0);
        let r = 3.5 + 0.5 * f64::from(i % 2);
        let d = v(a.cos(), a.sin(), 0.0);
        o.push(tongue(cfg, c + d * r, v(-d[1], d[0], 0.0) * 0.9, 3.0 + 1.5 * f64::from(i % 3), 0.85));
    }
    o
}

/// Robe with wide sleeves under a mantle of dragon scales with a tall collar.
fn robe(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.0, 0.94);
    let c = Local(j.chest, j.rc, 1.0);
    let p = Local(j.pelvis, j.rp, 1.0);
    for s in [-1.0, 1.0] {
        o.extend(pose::leg(j, s, 0.95));
        let (body, det) = pose::boot_ops(j, s, true, 0.5, j.ankle[s][2] - 1.2);
        o.extend(body);
        o.extend(det);
        o.extend(wide_sleeve_on(cfg, [j.sh[s], j.elbow[s], j.wrist[s]], 0.7, j.hand[s], 2.0, cfg.pick(0.6, 0.75)));
        // spike on the shoulder
        o.push(add(curve(&[c.p(s * 3.6, 0.3, 2.9), c.p(s * 5.0, 0.7, 4.3), c.p(s * 5.3, 1.3, 6.0)], &[0.95, 0.65, cfg.pick(0.26, 0.45)]), 0.15));
        // wing of the collar
        o.push(add(curve(&[c.p(s * 1.5, -0.9, 3.0), c.p(s * 2.2, 0.6, 4.3), c.p(s * 2.6, 1.6, 6.4)], &[0.6, 0.62, cfg.pick(0.3, 0.45)]), 0.2));
        o.push(add(curve(&[c.p(s * 0.8, 1.6, 3.0), c.p(s * 1.4, 2.1, 4.6), c.p(s * 1.5, 2.6, 6.0)], &[0.7, 0.62, cfg.pick(0.3, 0.45)]), 0.2));
    }
    o.push(add(c.ell([0.0, 0.45, 2.0], [4.75, 2.45, 1.75]), 0.2));
    let front = c.dir(0.0, -1.0, 0.0);
    let scale = |q: V3| (q - c.c).dot(c.dir(0.0, 0.0, 1.0)) > 0.4 && !((q - c.c).dot(front) > 1.2 && (q - c.c).dot(c.dir(1.0, 0.0, 0.0)).abs() < 1.0);
    o.extend(shingles(cfg, (c.p(0.0, 0.45, 2.0), v(4.85, 2.55, 1.85), c.r), (0.72, 1.05), 3003, scale));
    // clasp: a dragon's eye
    o.push(add(c.ell([0.0, -2.35, 1.6], [0.95, 0.5, 0.75]), 0.06));
    o.push(sub(c.ell([0.0, -2.85, 1.6], [0.2, 0.3, 0.55]), 0.03));
    let g = Gown {
        rows: vec![[-10.4, 5.0, 4.3, 0.0, 0.9], [-5.0, 3.9, 3.3, 0.0, 0.3], [0.0, 3.3, 2.55, 0.0, 0.0], [2.6, 2.75, 2.05, 0.0, 0.0]],
        folds: |a: f64, z: f64| 0.42 * ((0.5 - z) / 10.0).clamp(0.0, 1.0) * (8.0 * a + 0.3 * z).cos(),
        frame: p,
    };
    // border of the hem, belt, stole with claw marks
    o.push(add(g.band(-180.0, 180.0, -9.6, 0.05, cfg.pick(0.42, 0.52)), 0.12));
    o.push(add(g.band(-180.0, 180.0, 1.9, 0.15, cfg.pick(0.55, 0.62)), 0.08));
    for a in [-17.0, 17.0] {
        let line: Vec<(f64, f64)> = (0..=8).map(|i| (a * (1.0 - 0.03 * f64::from(i)), 1.6 - 1.2 * f64::from(i))).collect();
        o.push(add(curve(&g.line(&line, 0.1), &[cfg.pick(0.5, 0.58)]), 0.08));
    }
    o.push(add(g, 0.3));
    o
}

/// Crown of horns, long hair rising with the heat.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs * 0.97);
    let mut o = gith::head(cfg, &l, Mouth::Grit, (-0.1, 0.0), true);
    o.push(add(l.ell([0.0, 0.6, 0.8], [1.88, 1.95, 1.8]), 0.12));
    let ring: Vec<[f64; 3]> = (0..=30).map(|i| { let (a, b) = (12.0 * f64::from(i)).to_radians().sin_cos(); [1.95 * a, 0.3 - 2.15 * b, 1.2 + 0.1 * b] }).collect();
    o.push(add(l.tube(&ring, &[cfg.pick(0.34, 0.46)]), 0.06));
    for (x, y, len) in [(0.0, -1.85, 1.7), (-1.1, -1.4, 2.3), (1.1, -1.4, 2.3), (-1.85, -0.2, 3.0), (1.85, -0.2, 3.0)] {
        o.push(add(l.tube(&[[x, y, 1.2], [1.25 * x, y + 0.2, 1.3 + 0.5 * len], [1.2 * x, y + 0.9, 1.3 + len]], &[0.45, 0.36, cfg.pick(0.24, 0.45)]), 0.08));
    }
    for (x, w) in [(-1.0, 0.6), (0.0, 0.7), (1.0, 0.6)] {
        let line = [[0.7 * x, 1.9, 1.0], [x, 3.2, 1.2], [1.3 * x + 0.3, 4.2, 2.6], [1.2 * x, 4.9, 4.6 - x * x]];
        o.extend(lock(cfg, &l, &line, [1.0, 0.0, 0.0], w, 3, (0.45, 0.3), 0.12));
    }
    o
}

/// The dragon of fire: a neck that rises from the stone behind him, the head over his hand, flames for a crest and between the teeth.
fn conjured(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let neck = [at(5.2, 6.4, 0.2), at(8.2, 5.6, 7.0), at(8.6, 5.4, 15.0), at(8.0, 4.4, 22.0), at(7.8, 2.6, 27.0), FIRE];
    let radii = [2.3, 1.9, 1.7, 1.55, 1.45, 1.2];
    let line = crate::kits::folk::spline(&neck, 6);
    let mut o = vec![add(curve(&neck, &radii), 0.2)];
    o.extend(fins(cfg, &line, &radii, 1.7, [1.7, 1.5], |p| v(p[0] - 5.0, p[1] + 3.0, 0.0) + UP * 0.3));
    // fire licks up round the neck
    for i in 0..5 {
        let q = line[3 + 5 * i];
        let a = 2.1 * i as f64;
        let d = v(a.cos(), a.sin(), 0.0);
        o.push(tongue(cfg, q + d * (0.8 * radii[i]), d * 0.7, 3.0, 0.6));
    }
    let l = Local(FIRE, rot(10.0, 0.0, 6.0), 1.25);
    o.extend(dragon_head(cfg, &l, 26.0));
    // the breath
    let (a, m) = (l.p(0.0, -1.8, -0.9), l.p(0.0, -4.6, -1.3));
    o.push(add(Tube::new(&[a, m], &[0.5, 0.8], true), 0.1));
    for (x, z, len) in [(0.0, 0.1, 2.0), (-0.5, 0.35, 1.5), (0.5, 0.3, 1.6), (-0.4, -0.4, 1.4), (0.45, -0.45, 1.3)] {
        let e = l.p(1.5 * x, -4.4 - len, -1.3 + 1.5 * z);
        o.push(add(curve(&[l.p(0.4 * x, -4.2, -1.3 + 0.4 * z), l.p(1.4 * x, -4.4 - 0.5 * len, -1.4 + 1.2 * z), e], &[0.55, 0.5, cfg.pick(0.25, 0.45)]), 0.1));
    }
    // hands: one under the jaw, one that aims
    o.extend(pose::open_hand(cfg, j.hand[1.0], v(0.2, -1.0, 0.25), UP, 1.0, 0.8));
    // the jaw lies in the palm
    o.push(add(Cone(j.hand[1.0] + UP * 0.2, l.p(0.0, -1.2, -1.3), 0.55, 0.6), 0.2));
    let h = j.hand[-1.0];
    let to = v(0.25, -1.0, 0.1).unit();
    let b = basis(to, UP);
    o.push(add(Ellipsoid(h, v(0.85, 0.55, 0.95), b), 0.2));
    for (i, x) in [-0.6, -0.2, 0.2, 0.6].into_iter().enumerate() {
        let r = cfg.r_feature(0.28);
        let k = h + b * v(x, 0.05, 0.7);
        if i == 2 {
            o.push(add(Cone(k, k + to * 1.7, r, r), 0.08));
        } else {
            o.push(add(curve(&[k, k + to * 0.7 - UP * 0.1, k + to * 0.3 - UP * 0.8], &[r]), 0.08));
        }
    }
    o.push(add(Cone(h + b * v(0.7, 0.0, -0.1), h + b * v(1.0, 0.0, 0.0) + to * 0.9, cfg.r_feature(0.3), cfg.r_feature(0.27)), 0.1));
    o
}

/// The wyrmling, sitting like a dog, wings half open, a smoke ring at its nose.
fn wyrmling(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let t = |r: f64| cfg.pick(r, r.max(0.5 / l.s));
    let mut o = vec![
        add(l.cone([0.0, 0.9, 1.3], [0.0, -0.2, 3.2], 1.35, 1.0), 0.15),
        add(l.tube(&[[0.0, 0.0, 3.2], [0.0, -0.1, 4.6], [0.0, -0.6, 5.6]], &[0.9, 0.65, 0.65]), 0.15),
        add(l.tube(&[[0.0, 1.6, 0.9], [1.6, 2.5, 0.5], [3.0, 1.4, 0.45], [3.2, -0.2, 0.5]], &[0.8, 0.6, t(0.5), t(0.36)]), 0.15),
        add(l.cone([3.2, -0.1, 0.5], [3.1, -1.1, 0.7], 0.65, t(0.25)), 0.08),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.1, 0.5, 1.0], [0.75, 1.2, 1.05]), 0.12));
        o.push(add(l.tube(&[[s * 0.75, -0.6, 2.9], [s * 0.9, -1.1, 1.6], [s * 0.8, -1.2, 0.4]], &[0.5, t(0.42), t(0.4)]), 0.12));
        toes(cfg, &mut o, l.p(s * 0.8, -1.3, 0.35), l.dir(0.15 * s, -1.0, 0.0), &[-24.0, 0.0, 24.0], 0.65 * l.s, 0.27 * l.s, 0.0);
        toes(cfg, &mut o, l.p(s * 1.25, -0.5, 0.35), l.dir(0.3 * s, -1.0, 0.0), &[-22.0, 0.0, 22.0], 0.65 * l.s, 0.27 * l.s, 0.0);
        // wing: arm, three fingers, the skin between them
        let (root, wrist) = ([s * 0.6, 0.6, 3.0], [s * 1.7, 1.2, 5.0]);
        o.push(add(l.tube(&[root, wrist], &[t(0.4)]), 0.1));
        let ends = [[s * 3.3, 1.7, 4.4], [s * 3.0, 1.9, 3.0], [s * 1.9, 1.9, 2.1]];
        for e in ends {
            o.push(add(l.tube(&[wrist, e], &[t(0.32), t(0.26)]), 0.06));
        }
        let skin = cfg.pick(0.22, 0.42) / l.s;
        for (a, b) in [(ends[0], ends[1]), (ends[1], ends[2]), (ends[2], root)] {
            for k in [0.2, 0.4, 0.6, 0.8] {
                let e: [f64; 3] = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k);
                let e: [f64; 3] = std::array::from_fn(|i| wrist[i] + (e[i] - wrist[i]) * (0.93 - 0.3 * k * (1.0 - k)));
                o.push(add(l.cone(wrist, e, skin, 1.35 * skin), 0.25));
            }
        }
    }
    let h = Local(l.p(0.0, -0.9, 6.0), l.r * rot(-12.0, 0.0, 0.0), 0.8 * l.s);
    o.extend(dragon_head(cfg, &h, 20.0));
    let q = h.p(0.0, -4.0, 0.2);
    let n = h.dir(0.0, -1.0, 0.25);
    let up = UP.perp(n).unit();
    let r = cfg.pick(1.05, 1.25);
    o.push(add(Ring(q + up * (0.9 * r), n, r, cfg.pick(0.34, 0.48)), 0.06));
    o.push(add(Sphere(q, 0.42), 0.1));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut ops = below(cfg);
    ops.extend(robe(cfg, j));
    ops.extend(head(cfg, j));
    ops.extend(conjured(cfg, j));
    ops.extend(wyrmling(cfg, &Local(at(-5.6, -4.6, 0.3), rot(0.0, 0.0, -8.0), 0.92)));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg, &j))?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], AIM), (j.hand[1.0], CHIN), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}
