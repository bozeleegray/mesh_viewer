//! Cultist Hierophant (#1052), Medium, 25 mm base: the head of the cult in full splendor on the steps of the altar, a sun of raw
//! radiance over one palm, the other hand on the pact blade. The train of the cope lies too close to a candle. It has caught fire. The only one
//! who has noticed is a mouse.
use crate::geom::{basis, linspace, rot, v, UP, V3};
use crate::kits::animal_lord::glory;
use crate::kits::cult::{breastplate, candle, cape, hem, pact_blade, robe, sleeve};
use crate::kits::folk::{at, curve, face, grip, lock, mouse, shoe, tongue, Local, Mouth, H};
use crate::kits::legends::floor;
use crate::kits::person::open_hand;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, courses, disc};
use crate::sdf::{add, sub, Cone, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Heights of the two steps, and their center.
const STEP: [f64; 2] = [1.6, 3.2];
const MID: V3 = at(0.0, 1.2, 0.0);
const FEET: [V3; 2] = [at(-2.2, 1.6, STEP[1] + 1.3), at(2.2, -0.4, STEP[1] + 1.3)];
const LIGHT: V3 = at(-7.0, -3.4, STEP[1] + 23.6);
const SWORD: V3 = at(5.0, -5.3, STEP[1] + 14.4);

fn joints() -> Joints {
    Pose {
        pelvis: at(0.0, 0.8, STEP[1] + 14.9),
        chest_rot: v(-3.0, 0.0, 0.0),
        head_rot: v(-4.0, 0.0, -14.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(LIGHT, SWORD),
        elbow_pole: Sides(v(-1.0, 0.3, -0.8), v(1.0, 0.3, -0.3)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

fn steps(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, |x, y| 0.4 + courses(x, y, 2.9, 2.9))];
    for (r, z) in [(8.9, STEP[0]), (6.1, STEP[1])] {
        o.push(add(disc(MID - UP * 0.4, MID + UP * z, r, r, 0.22), 0.04));
        o.push(add(Ring(MID + UP * (z - 0.4), UP, r, cfg.pick(0.32, 0.4)), 0.05)); // nosing
        let n = (r * 1.9) as usize;
        for i in 0..n {
            // joints between the stones
            let (s, c) = (std::f64::consts::TAU * i as f64 / n as f64).sin_cos();
            let q = MID + v(s, c, 0.0) * (r + 0.05);
            let w = cfg.pick(0.13, 0.2);
            o.push(sub(Cone(q + UP * (z - 1.3), q + UP * (z - 0.6), w, w), 0.03));
        }
    }
    o
}

fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.2, 1.0);
    let g = robe(j, H + STEP[1] + 0.2, 0.0, [4.9, 4.3], 9.0);
    o.push(hem(cfg, &g));
    // stole: two bands with a sun at each end
    let mut stole = Vec::new();
    for s in [-1.0, 1.0] {
        let line = g.line(&[(s * 17.0, 0.8), (s * 16.0, -4.0), (s * 15.0, -9.6)], 0.15);
        for d in [-0.75, 0.0, 0.75] {
            let q: Vec<V3> = line.iter().map(|p| *p + v(d, 0.0, 0.0)).collect();
            stole.push(add(curve(&q, &[cfg.pick(0.42, 0.52)]), 0.12));
        }
        let (p, n) = g.on(s * 15.5, -7.6, 0.55);
        stole.push(add(Ring(p, n, 0.72, cfg.pick(0.26, 0.4)), 0.04));
        stole.push(add(Sphere(p - n * 0.1, 0.42), 0.04));
        for k in 0..4 {
            // fringe
            let x = -0.9 + 0.6 * f64::from(k);
            let e = line[2] + v(x, 0.0, 0.0);
            stole.push(add(Cone(e, e - UP * 1.3, cfg.pick(0.3, 0.42), cfg.pick(0.3, 0.42)), 0.05));
        }
    }
    o.push(add(g, 0.3));
    o.extend(stole);
    for s in [-1.0, 1.0] {
        o.extend(shoe(j.ankle[s], j.toe[s], 1.0));
        o.extend(sleeve(cfg, j, s, 0.8));
    }
    let (plate, l) = breastplate(cfg, j);
    o.extend(plate);
    // a sun on the breastplate
    let c = [0.0, -3.05, 0.5];
    o.push(add(l.ell(c, [1.0, 0.5, 1.0]), 0.05));
    for i in 0..12 {
        let (s, k) = (std::f64::consts::TAU * f64::from(i) / 12.0).sin_cos();
        let far = if i % 2 == 0 { 2.3 } else { 1.75 };
        let y = |r: f64| -3.05 + 0.13 * (r * s).powi(2);
        o.push(add(l.cone([1.0 * s, y(1.0), 0.5 + k], [far * s, y(far), 0.5 + far * k], 0.32, cfg.pick(0.2, 0.42)), 0.05));
    }
    o
}

/// The cope with its train down the steps, its clasp, and the fire.
fn cope(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let top = j.chest[2] + 2.9;
    let z = |h: f64| H + h;
    let rows = [[2.7, top], [3.9, top - 2.6], [4.4, top - 8.0], [5.0, top - 14.0], [5.6, z(STEP[1] + 1.0)], [6.3, z(STEP[1] + 0.35)], [7.0, z(STEP[0] + 0.6)], [8.5, z(STEP[0] + 0.35)], [9.3, z(0.95)], [9.9, z(0.6)]];
    let mut o = vec![cape(cfg, MID, &rows, [80.0, 64.0], 9.0)];
    // fur along its upper edge
    let n = Local(j.neck, j.rc, 1.0);
    let ring: Vec<[f64; 3]> = linspace(-152.0, 152.0, 17).map(|a| { let (s, c) = a.to_radians().sin_cos(); [2.9 * s, 0.3 + 2.4 * c, -0.75 + 0.45 * c] }).collect();
    o.push(add(n.tube(&ring, &[0.7, 1.0, 1.1, 1.0, 0.7]), 0.15));
    for (i, q) in ring.iter().enumerate() {
        let k = if i % 2 == 0 { 0.5 } else { -0.1 };
        o.push(add(n.sphere([1.14 * q[0], 1.14 * q[1], q[2] + k], 0.62), 0.15));
    }
    // the candle and the burning hem, on the side the hierophant does not look at
    o.extend(candle(cfg, at(9.0, 0.4, 0.4), 3.6, 0.85, 0.8));
    for (a, h, r) in [(112.0f64, 3.6, 0.72), (121.0, 4.6, 0.8), (131.0, 2.9, 0.65), (106.0, 2.4, 0.55)] {
        let (s, c) = a.to_radians().sin_cos();
        let q = MID + v(8.6 * s, -8.6 * c, STEP[0] + 0.2);
        o.push(tongue(cfg, q, v(-0.5, 0.3, 0.0), h, r));
    }
    o.push(sub(Sphere(MID + v(10.3, 3.6, 0.9), 0.7), 0.1)); // a hole already burnt
    o
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.neck - UP, j.on_head(v(0.0, 0.3, -0.8)), 1.2, 1.1), 0.3)];
    o.extend(face(cfg, &l, Mouth::Shut, (-0.1, 0.12), (0.45, 0.36), 0.5));
    // miter: a band, two horns, a stone
    o.push(add(l.disc([0.0, 0.1, 1.05], [0.0, 0.35, 4.6], 2.02, 1.5, 0.3), 0.1));
    o.push(add(l.cone([0.0, 0.35, 4.0], [0.0, 0.45, 6.6], 1.45, cfg.pick(0.4, 0.55)), 0.3));
    let ring: Vec<[f64; 3]> = (0..=24).map(|i| { let (s, c) = (15.0 * f64::from(i)).to_radians().sin_cos(); [2.02 * s, 0.12 - 2.02 * c, 1.3] }).collect();
    o.push(add(l.tube(&ring, &[cfg.pick(0.4, 0.52)]), 0.06));
    o.push(add(l.ell([0.0, -1.62, 3.0], [0.62, 0.42, 0.95]), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 1.55, -1.2, 1.5], [s * 0.95, -1.5, 3.4], [s * 0.1, -0.75, 6.2]], &[cfg.pick(0.28, 0.42)]), 0.05));
        // lappets down the back
        o.push(add(l.tube(&[[s * 0.8, 2.0, 1.2], [s * 0.95, 2.4, -0.8], [s * 1.0, 2.9, -2.6]], &[0.45, 0.5, 0.5]), 0.12));
    }
    // long beard, combed for the occasion
    for (x, k) in [(-1.0, 0.75), (-0.5, 0.95), (0.0, 1.05), (0.5, 0.95), (1.0, 0.75)] {
        let q = [[x, -1.35, -1.9], [0.9 * x, -2.3, -3.0], [0.5 * x, -2.5, -2.2 - 3.0 * k]];
        o.extend(lock(cfg, &l, &q, [1.0, 0.0, 0.0], 0.36, 3, (0.4, 0.26), 0.12));
        o.push(add(l.tube(&[[0.1 * x, -2.35, -1.02], [0.75 * x, -2.2, -1.15], [1.15 * x, -1.75, -2.0]], &[0.26, 0.3, 0.3]), 0.08));
    }
    o.extend(glory(cfg, &l, [0.0, 0.9, 1.0], [1.0, 3.3, 4.7], 11, [-118.0, 118.0]));
    o
}

/// The sun over the right palm: a ball with rays, carried by a stalk of light from the palm.
fn light(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let mut o = open_hand(cfg, h, v(-0.35, -0.8, 0.35), UP, 1.0, 0.25, 0.5, false);
    let c = h + v(-0.35, -0.5, 3.2);
    o.push(add(Cone(h, c, 0.55, 0.9), 0.3));
    o.push(add(Sphere(c, 1.6), 0.15));
    let n = cfg.choose(22, 13);
    for i in 0..n {
        let z = 1.0 - 2.0 * (f64::from(i) + 0.5) / f64::from(n);
        let (s, k) = (2.39996 * f64::from(i)).sin_cos();
        let q = (1.0 - z * z).sqrt();
        let e = v(q * s, q * k, z);
        if e[2] < -0.6 {
            continue;
        }
        let len = if i % 2 == 0 { 3.6 } else { 2.7 };
        o.push(add(Cone(c + e, c + e * len, 0.62, cfg.pick(0.22, 0.48)), 0.12));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = steps(cfg);
    ops.extend(clothes(cfg, &j));
    ops.extend(cope(cfg, &j));
    ops.extend(head(cfg, &j));
    ops.extend(light(cfg, &j));
    // the blade stands on the lower step
    let h = j.hand[1.0];
    let foot = v(h[0] + 0.3, h[1] - 0.6, H + STEP[0] - 0.4);
    let d = (foot - h).unit();
    let l = Local(h + d * 1.6, basis(d, v(0.0, -1.0, 0.0)), 1.0);
    let (blade, mid) = pact_blade(cfg, &l, (foot - l.c).len(), 0.4);
    ops.extend(blade);
    ops.extend(grip(cfg, mid, d, v(0.7, -0.7, 0.0), cfg.r_haft(0.45), 0.96, -1.0));
    // two more candles, and the mouse that has seen it
    ops.extend(candle(cfg, at(-9.2, -1.6, 0.4), 2.4, 0.9, 2.0));
    ops.extend(candle(cfg, at(-8.0, -4.6, 0.4), 4.0, 0.8, 4.0));
    let l = Local(at(0.2, -6.2, STEP[0] - 0.05), rot(0.0, 0.0, 70.0), 0.95);
    ops.extend(mouse(cfg, &l, &[[0.0, 0.7, 0.35], [-0.6, 1.7, 0.3], [0.1, 2.6, 0.3]]));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], LIGHT), (j.hand[1.0], SWORD), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }
}
