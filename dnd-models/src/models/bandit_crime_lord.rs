//! Bandit Crime Lord (#1046), Medium, 25 mm base: he does not get up for visitors. He sits in an armchair that has seen better houses, a flintlock
//! leveled over the armrest, and strokes the cat asleep in his lap. The scimitar leans against the chair, the second pistol is in
//! his sash, the takings are in the chest.
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::bandit::pistol_op;
use crate::kits::common::Blade;
use crate::kits::folk::{at, curve, face, grip, lock, sleeping_cat, Local, Mouth, H};
use crate::kits::legends::floor;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const S: f64 = 0.98;
/// Height of the cushion.
const SEAT: f64 = 8.0;
/// Height of the top of the armrests.
const REST: f64 = 13.4;
const GUN: V3 = at(-5.6, -4.2, REST + 1.9);
const PET: V3 = at(0.9, -3.2, 12.95);

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 1.4, SEAT + 1.7),
        pelvis_rot: v(-8.0, 0.0, 0.0),
        chest_rot: v(10.0, 0.0, -4.0),
        head_rot: v(4.0, 6.0, -8.0),
        head_scale: 1.18,
        ankle: Sides(at(-2.9, -6.2, 1.75), at(3.3, -7.0, 1.75)),
        knee_pole: Sides(v(-0.25, -1.0, 1.0), v(0.25, -1.0, 1.0)),
        hand: Sides(GUN, PET),
        elbow_pole: Sides(v(-0.8, 0.6, -0.5), v(1.0, 0.3, -0.3)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Floor boards and a corner of a carpet.
fn ground(cfg: &Cfg) -> Vec<Op> {
    let n = Noise3::new(1.2, 2401);
    let boards = move |x: f64, y: f64| {
        let u = (x / 3.1).rem_euclid(1.0);
        let gap = (u.min(1.0 - u) * 3.1 / 0.22).min(1.0);
        0.12 + 0.28 * gap + 0.05 * n.at(v(6.0 * x, 0.6 * y, 0.0))
    };
    let mut o = vec![floor(DIAM, boards)];
    // the carpet, wrinkled where the chair was pushed back
    o.push(add(Cuboid(at(0.0, -5.4, 0.45), v(6.6, 5.6, 0.42), 0.2, rot(0.0, 0.0, 9.0)), 0.05));
    if !cfg.fdm {
        let l = Local(at(0.0, -5.4, 0.87), rot(0.0, 0.0, 9.0), 1.0);
        for k in [0.0, 0.8] {
            let (x, y) = (5.9 - k, 4.9 - k);
            for (a, b) in [([-x, -y], [x, -y]), ([x, -y], [x, y]), ([x, y], [-x, y]), ([-x, y], [-x, -y])] {
                o.push(sub(l.cone([a[0], a[1], 0.05], [b[0], b[1], 0.05], 0.13, 0.13), 0.04));
            }
        }
    }
    o
}

/// Wing chair with buttons, scrolled arms, claw feet, and a patch on its cushion.
fn chair(cfg: &Cfg) -> Vec<Op> {
    let bx = |c: V3, e: V3, r: f64| add(Cuboid(c, e, r, M3::ID), 0.15);
    let mut o = vec![
        bx(at(0.0, 1.0, 3.6), v(4.7, 4.3, 3.2), 0.5),
        bx(at(0.0, 0.7, SEAT - 0.9), v(4.3, 4.3, 0.95), 0.7),
    ];
    // back, leaning a little, its top in three bows
    let lean = rot(-7.0, 0.0, 0.0);
    let b = Local(at(0.0, 4.9, SEAT), lean, 1.0);
    o.push(add(b.cuboid([0.0, 0.0, 6.5], [4.7, 1.0, 8.5], 0.7), 0.15));
    for (x, z, r) in [(0.0, 15.2, 2.5), (-3.1, 14.6, 1.7), (3.1, 14.6, 1.7)] {
        o.push(add(b.disc([x, -1.0, z], [x, 1.0, z], r, r, 0.4), 0.2));
    }
    o.push(add(b.tube(&[[-4.7, -0.9, 0.5], [-4.75, -1.0, 9.0], [-4.6, -1.0, 15.2], [-3.0, -1.0, 16.3], [-1.6, -1.0, 16.0], [0.0, -1.0, 17.7], [1.6, -1.0, 16.0], [3.0, -1.0, 16.3], [4.6, -1.0, 15.2], [4.75, -1.0, 9.0], [4.7, -0.9, 0.5]], &[cfg.pick(0.45, 0.55)]), 0.12));
    for (i, z) in [5.0, 8.0, 11.0, 14.0].into_iter().enumerate() {
        for k in [-3.0, -1.0, 1.0, 3.0f64] {
            let x = 1.05 * k + if i % 2 == 0 { 0.0 } else { 1.0 };
            if x.abs() < 4.0 {
                o.push(sub(b.sphere([x, -1.35, z], 0.62), 0.35));
                o.push(add(b.sphere([x, -0.85, z], cfg.pick(0.34, 0.5)), 0.04));
            }
        }
    }
    for s in [-1.0, 1.0] {
        o.push(bx(at(5.0 * s, 0.9, 6.8), v(0.8, 3.9, 5.8), 0.4));
        let (a, c) = (at(5.2 * s, -3.4, REST - 0.95), at(5.2 * s, 4.6, REST - 0.95));
        o.push(add(Cone(a, c, 1.0, 1.0), 0.15));
        o.push(add(Ring(a - v(0.0, 0.85, 0.0), v(0.0, 1.0, 0.0), 0.62, cfg.pick(0.24, 0.36)), 0.06)); // scroll
        // wing beside the head
        o.push(add(b.ell([4.6 * s, -1.6, 11.2], [0.75, 2.0, 4.0]), 0.3));
        for y in [-2.9, 4.8] {
            let p = at(4.4 * s, y, 0.8);
            o.push(add(Ellipsoid(p, v(0.95, 1.1, 0.9), M3::ID), 0.2));
            for k in [-0.55, 0.0, 0.55] {
                o.push(add(Sphere(p + v(k, if y < 0.0 { -0.95 } else { 0.95 }, -0.3), cfg.pick(0.36, 0.5)), 0.1));
            }
        }
    }
    // fringe along the front of the seat
    for i in 0..cfg.choose(13, 8) {
        let x = -4.2 + 8.4 * i as f64 / (cfg.choose(13, 8) - 1) as f64;
        o.push(add(Cone(at(x, -3.45, 6.6), at(x, -3.55, 5.5), cfg.pick(0.3, 0.45), cfg.pick(0.34, 0.5)), 0.06));
    }
    // patch with its stitches
    let p = at(2.6, -3.35, 3.4);
    o.push(add(Cuboid(p, v(1.2, 0.2, 1.1), 0.08, rot(0.0, 12.0, 0.0)), 0.03));
    o
}

/// Coat, sash with the second pistol, trousers and high boots.
fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.7, 1.08);
    let c = Local(j.chest, j.rc, S);
    let p = Local(j.pelvis, j.rp, S);
    for s in [-1.0, 1.0] {
        o.extend(pose::arm(j, s, 1.2, false));
        o.extend(pose::leg(j, s, 1.1));
        let (body, det) = pose::boot_ops(j, s, true, 0.72, H + 0.75);
        o.extend(body);
        o.extend(det);
        // turned-back cuff with a button
        let (e, w) = (j.elbow[s], j.wrist[s]);
        o.push(add(Cone(e.lerp(w, 0.55), e.lerp(w, 0.95), 1.12, 1.3), 0.08));
        o.push(add(Cone(w, j.hand[s], 0.66, 0.66), 0.1));
        // epaulet of fur: the collar runs on over the shoulders
        let line = [c.p(s * 0.5, 1.9, 3.7), c.p(s * 1.9, 1.3, 3.75), c.p(s * 2.4, -0.4, 3.3), c.p(s * 1.7, -1.9, 1.9), c.p(s * 0.95, -2.5, -0.4), c.p(s * 0.75, -2.55, -2.2)];
        o.push(add(curve(&line, &[1.0, 1.05, 1.0, 0.85, 0.7, 0.5]), 0.15));
        for i in 0..cfg.choose(16, 9) {
            let t = i as f64 / (cfg.choose(16, 9) - 1) as f64 * (line.len() - 1) as f64;
            let k = (t as usize).min(line.len() - 2);
            let (q, d) = (line[k].lerp(line[k + 1], t - k as f64), (line[k + 1] - line[k]).unit());
            for turn in [-1.0, 0.0, 1.0] {
                let out = (j.rc * v(0.9 * s * turn, -0.8, 0.35) + UP * 0.2).perp(d).unit();
                let a = q + out * 0.6;
                o.push(add(Cone(a, a + out * 0.45 + d * 0.95, 0.42, cfg.pick(0.24, 0.46)), 0.12));
            }
        }
        for z in [-0.6, 0.9] {
            o.push(add(c.sphere([s * 2.05, -2.0 + 0.1 * z, z - 1.2], cfg.pick(0.36, 0.5)), 0.05)); // buttons of the coat
        }
        // skirt of the coat, over the thigh and down between leg and armrest
        let (h, k) = (j.hip[s], j.knee[s]);
        o.push(add(curve(&[h + v(s * 1.4, -0.4, 0.4), h.lerp(k, 0.45) + v(s * 1.3, 0.0, 0.7), h.lerp(k, 0.75) + v(s * 1.2, 0.0, 0.3)], &[1.0, 0.95, 0.7]), 0.4));
    }
    // cravat
    for (i, z) in [2.7, 1.9, 1.0].into_iter().enumerate() {
        o.push(add(c.ell([0.0, -1.95 - 0.12 * i as f64, z], [0.75 + 0.12 * i as f64, 0.6, 0.55]), 0.08));
    }
    o.push(add(c.sphere([0.0, -2.35, 2.5], cfg.pick(0.38, 0.5)), 0.05));
    // sash
    let ring: Vec<[f64; 3]> = (0..=30).map(|i| { let (a, b) = (12.0 * f64::from(i)).to_radians().sin_cos(); [3.15 * a, -2.55 * b, 2.0 + 0.12 * a] }).collect();
    for z in [-0.45, 0.3] {
        let q: Vec<[f64; 3]> = ring.iter().map(|r| [r[0], r[1], r[2] + z]).collect();
        o.push(add(p.tube(&q, &[cfg.pick(0.52, 0.6)]), 0.1));
    }
    o.push(pistol_op(cfg, p.p(-1.7, -3.0, 3.2), p.dir(0.35, 0.15, -1.0), p.dir(-0.9, -0.3, -0.3), 0.72));
    o
}

/// Slicked-back hair in a tail, a patch over the right eye, a scar under it, a waxed mustache and a pointed beard.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs * 0.98);
    let mut o = face(cfg, &l, Mouth::Shut, (0.0, 0.04), (0.35, 0.36), 0.5);
    o.push(add(l.ell([0.0, 0.55, 0.75], [2.05, 2.05, 1.95]), 0.12));
    if !cfg.fdm {
        for x in [-1.5, -1.0, -0.5, 0.0, 0.5, 1.0, 1.5] {
            let z = |y: f64| 0.75 + 2.0 * (1.0 - (x / 2.05f64).powi(2) - ((y - 0.55) / 2.05f64).powi(2)).max(0.0).sqrt();
            o.push(sub(l.tube(&[[x, -0.9, z(-0.9)], [0.95 * x, 0.2, z(0.2)], [0.8 * x, 1.4, z(1.4)]], &[0.1, 0.13, 0.1]), 0.05));
        }
    }
    o.extend(lock(cfg, &l, &[[0.0, 2.3, 0.6], [0.2, 3.0, -0.4], [0.7, 2.9, -2.0]], [1.0, 0.0, 0.0], 0.5, 3, (0.45, 0.3), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.28, -2.12, 0.55], [s * 0.8, -2.05, if s > 0.0 { 0.95 } else { 0.66 }], [s * 1.35, -1.6, 0.6]], &[0.2, 0.24, 0.16]), 0.06));
        o.push(add(l.tube(&[[s * 0.08, -2.3, -0.98], [s * 0.7, -2.15, -1.08], [s * 1.25, -1.85, -0.75], [s * 1.35, -1.9, -0.35]], &[0.26, 0.26, 0.2, cfg.pick(0.18, 0.3)]), 0.06));
    }
    o.push(add(l.tube(&[[0.0, -1.95, -1.85], [0.0, -2.15, -2.5], [0.05, -2.35, -3.3]], &[0.6, 0.45, cfg.pick(0.2, 0.4)]), 0.12));
    o.push(add(l.ell_r([-0.74, -1.98, 0.02], [0.62, 0.3, 0.56], rot(0.0, 0.0, -18.0)), 0.04));
    let strap = [[-1.3, -1.75, 0.4], [-0.6, -1.9, 0.95], [0.6, -1.65, 1.65], [1.7, -0.5, 1.7]];
    o.push(add(l.tube(&strap, &[cfg.pick(0.22, 0.32)]), 0.04));
    o.push(sub(l.tube(&[[-1.05, -1.95, -0.45], [-1.15, -1.8, -1.0], [-1.1, -1.6, -1.5]], &[0.11, 0.14, 0.1]), 0.04));
    o.push(add(Ring(l.p(2.1, 0.0, -1.05), l.dir(1.0, 0.0, 0.0), 0.4, cfg.pick(0.24, 0.36)), 0.05)); // earring
    o
}

/// The hands with what they are busy with.
fn hands(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = Vec::new();
    let r = j.hand[-1.0];
    o.push(pistol_op(cfg, r + v(0.0, 0.1, 0.25), v(0.18, -1.0, 0.03), UP, 1.0));
    o.extend(grip(cfg, r, v(0.0, -0.3, -1.0), v(-1.0, 0.0, 0.0), 0.5, 0.95, -1.0));
    // the cat: it lies across both thighs
    let lap = Local(at(0.1, -3.1, SEAT + 2.4), rot(0.0, 0.0, -8.0), 0.82);
    o.extend(sleeping_cat(cfg, &lap));
    o.extend(pose::open_hand(cfg, j.hand[1.0], v(-0.75, -0.55, -0.3), v(-0.1, -0.1, -1.0), 0.95, 0.5));
    o
}

/// Chest with the takings, a few coins that did not fit, the scimitar.
fn loot(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(8.2, -2.8, 0.3), rot(0.0, 0.0, 12.0), 1.0);
    let (w, d) = (1.75, 2.3);
    let mut o = vec![add(l.cuboid([0.0, 0.0, 1.3], [w, d, 1.35], 0.15), 0.08)];
    for y in [-1.7, 1.7] {
        o.push(add(l.cuboid([0.0, y, 1.3], [w + 0.18, 0.32, 1.45], 0.08), 0.04));
    }
    o.push(add(l.ell([0.0, 0.0, 2.6], [w - 0.35, d - 0.35, 0.9]), 0.05));
    // lid thrown back against the chair
    o.push(add(l.cuboid_r([-w - 0.35, 0.0, 3.8], [0.4, d, 1.5], 0.25, rot(0.0, -14.0, 0.0)), 0.15));
    let coin = |p: V3, n: V3| {
        let (n, t) = (n.unit(), cfg.pick(0.2, 0.3));
        sculpt::disc(p - n * t, p + n * t, cfg.pick(0.6, 0.72), cfg.pick(0.6, 0.72), 0.1)
    };
    for i in 0..cfg.choose(14, 9) {
        let a = 2.4 * i as f64;
        let q = 0.33 * (i as f64).sqrt();
        let (x, y) = (1.05 * q * a.sin(), 1.6 * q * a.cos());
        let z = 2.6 + 0.9 * (1.0 - (x / 1.4f64).powi(2) - (y / 1.95f64).powi(2)).max(0.0).sqrt();
        o.push(add(coin(l.p(x, y, z), v(0.5 * a.cos(), 0.5 * a.sin(), 1.0)), 0.02));
    }
    for (x, y) in [(6.4, -7.0), (7.3, -7.7), (8.6, -6.4), (-6.2, -7.6)] {
        o.push(add(coin(at(x, y, if x < 6.6 { 1.0 } else { 0.55 }), v(0.1, 0.1 * x, 3.0)), 0.03));
    }
    // scimitar, point down, against the right armrest
    let q = |x: f64, z: f64| at(x, 2.9, z);
    let blade = [q(-10.2, 0.2), q(-9.0, 2.4), q(-7.9, 5.2), q(-7.2, 8.2), q(-6.9, 11.0)];
    o.push(add(Blade::new(&blade, &[0.35, 0.95, 1.0, 0.85, 0.75], cfg.pick(0.7, 1.05), v(0.0, 1.0, 0.0)), 0.05));
    let guard = q(-6.88, 11.2);
    o.push(add(Cone(guard - v(1.5, 0.0, 0.1), guard + v(1.5, 0.0, 0.2), cfg.pick(0.4, 0.5), cfg.pick(0.4, 0.5)), 0.08));
    o.push(add(curve(&[guard, guard + v(0.1, 0.0, 1.8), guard + v(0.75, 0.0, 3.5)], &[cfg.r_haft(0.46)]), 0.05));
    o.push(add(Sphere(guard + v(0.75, 0.0, 3.5), 0.68), 0.05));
    o.push(add(Tube::new(&[guard + v(-1.4, 0.0, 0.0), guard + v(-1.2, 0.0, 2.0), guard + v(0.5, 0.0, 3.5)], &[cfg.pick(0.32, 0.5); 3], true), 0.05));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = ground(cfg);
    ops.extend(chair(cfg));
    ops.extend(clothes(cfg, &j));
    ops.extend(head(cfg, &j));
    ops.extend(hands(cfg, &j));
    ops.extend(loot(cfg));
    // ring on the hand that strokes the cat
    let h = j.hand[1.0] + v(-0.75, -0.55, -0.3).unit() * 1.1;
    ops.push(add(Ring(h, basis(v(-0.75, -0.55, -0.3), UP).0[2], 0.3, cfg.pick(0.2, 0.3)), 0.05));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], GUN), (j.hand[1.0], PET), (j.ankle[-1.0], at(-2.9, -6.2, 1.75)), (j.ankle[1.0], at(3.3, -7.0, 1.75))] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
        // the lap has to be as high as the cat lies
        for s in [-1.0, 1.0] {
            let lap = j.hip[s].lerp(j.knee[s], 0.5)[2] - H + 1.4;
            assert!((lap - SEAT - 2.4).abs() < 0.9, "thigh {s}: {lap}");
        }
    }
}
