//! Archpriest (#1072), Medium, 25 mm base: morning at the end of a crozier. Three suns rise from the raised hand on a ribbon of light, one
//! for each radiant burst. The cope is embroidered with rays. On its train a cat sleeps; nobody has dared to move it since matins.
use crate::geom::{rot, v, UP, V3};
use crate::kits::animal_lord::glory;
use crate::kits::cult::{breastplate, cape, hem, robe, sleeve};
use crate::kits::folk::{at, curve, face, grip, lock, shoe, sleeping_cat, Local, Mouth, H};
use crate::kits::legends::floor;
use crate::kits::person::open_hand;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, disc};
use crate::sdf::{add, sub, Cone, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-2.0, 0.2, 1.75), at(2.1, 0.8, 1.75)];
const PALM: V3 = at(-5.8, -2.6, 27.6);
const CROZIER: (V3, V3) = (at(7.4, -4.6, 0.2), at(6.6, -4.0, 29.0));
/// The three suns: middle, radius.
const SUNS: [(V3, f64); 3] = [(at(-6.3, -3.6, 31.2), 1.15), (at(-2.2, -3.9, 34.4), 1.35), (at(2.6, -3.0, 35.6), 1.1)];

fn hold() -> V3 {
    CROZIER.0.lerp(CROZIER.1, 0.63)
}

fn joints() -> Joints {
    Pose {
        pelvis: at(0.0, 0.8, 15.4),
        chest_rot: v(-4.0, 0.0, 0.0),
        head_rot: v(-6.0, 0.0, -10.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(PALM, hold()),
        elbow_pole: Sides(v(-1.0, 0.2, -0.6), v(1.0, 0.4, -0.5)),
        toe: Sides(v(-0.25, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Paving with a sun laid into it.
fn paving(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, |_, _| 0.55)];
    let w = cfg.pick(0.24, 0.36);
    let p = at(0.0, 0.0, 0.62);
    o.push(sub(Ring(p, UP, 10.4, w), 0.05));
    o.push(sub(Ring(p, UP, 6.2, w), 0.05));
    for i in 0..24 {
        let (s, c) = (15.0 * f64::from(i)).to_radians().sin_cos();
        let d = v(s, c, 0.0);
        let e = if i % 2 == 0 { 9.8 } else { 8.2 };
        o.push(sub(Cone(p + d * 6.6, p + d * e, 1.3 * w, 0.8 * w), 0.05));
    }
    o
}

fn vestments(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.2, 1.0);
    let g = robe(j, H + 1.7, 0.0, [4.7, 4.2], 9.0);
    o.push(hem(cfg, &g));
    let mut stole = Vec::new();
    for s in [-1.0, 1.0] {
        let line = g.line(&[(s * 18.0, 1.0), (s * 17.0, -4.0), (s * 15.0, -10.0)], 0.15);
        for d in [-0.7, 0.0, 0.7] {
            let q: Vec<V3> = line.iter().map(|p| *p + v(d, 0.0, 0.0)).collect();
            stole.push(add(curve(&q, &[cfg.pick(0.42, 0.52)]), 0.12));
        }
        for z in [-3.0, -6.0, -9.0] {
            stole.push(add(Sphere(g.on(s * 16.0, z, 0.5).0, cfg.pick(0.42, 0.55)), 0.05));
        }
    }
    o.push(add(g, 0.3));
    o.extend(stole);
    for s in [-1.0, 1.0] {
        o.push(add(Cone(j.knee[s], j.ankle[s], 1.0, 0.8), 0.1));
        o.extend(shoe(j.ankle[s], j.toe[s], 1.0));
        o.extend(sleeve(cfg, j, s, 0.75));
    }
    let (plate, l) = breastplate(cfg, j);
    o.extend(plate);
    // open hand of light on the breastplate
    o.push(add(l.ell([0.0, -2.95, 0.0], [0.85, 0.5, 0.85]), 0.05));
    for (i, a) in [-64.0, -32.0, 0.0, 32.0, 64.0f64].into_iter().enumerate() {
        let (s, c) = a.to_radians().sin_cos();
        let e = [1.7, 2.1, 2.3, 2.1, 1.7][i];
        o.push(add(l.cone([0.6 * s, -2.98, 0.6 * c], [e * s, -2.85 + 0.12 * (e * s).powi(2), e * c], 0.34, cfg.pick(0.24, 0.42)), 0.05));
    }
    o
}

/// The cope with its embroidered rays, its clasp, and the cat.
fn cope(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let top = j.chest[2] + 2.9;
    let c = at(0.0, 0.9, 0.0);
    let rows = [[2.7, top], [3.9, top - 2.6], [4.5, top - 8.0], [5.2, top - 14.0], [6.2, H + 2.0], [7.4, H + 1.15], [8.8, H + 1.0], [10.0, H + 0.9]];
    let mut o = vec![cape(cfg, c, &rows, [84.0, 58.0], 8.0)];
    for i in 0..7 {
        // rays run down the back
        let a = (180.0 + 17.0 * (f64::from(i) - 3.0)).to_radians();
        let (s, k) = a.sin_cos();
        let p = |r: f64, z: f64| c.with_z(z) + v(r * s, -r * k, 0.0);
        let end = if i % 2 == 1 { 9.0 } else { 14.0 };
        o.push(add(curve(&[p(4.3, top - 3.6), p(4.95, top - 0.5 * end - 1.5), p(5.75, top - end)], &[cfg.pick(0.5, 0.6), cfg.pick(0.42, 0.55), cfg.pick(0.32, 0.5)]), 0.12));
    }
    let l = Local(j.neck - j.rc * v(0.0, 1.9, 1.6), j.rc, 1.0);
    o.push(add(l.tube(&[[-2.4, 1.0, 0.7], [0.0, -0.7, 0.0], [2.4, 1.0, 0.7]], &[cfg.pick(0.36, 0.5)]), 0.08));
    o.push(add(l.sphere([0.0, -0.8, 0.0], 0.85), 0.08));
    o.extend(sleeping_cat(cfg, &Local(at(1.4, 8.3, 0.9), rot(0.0, 0.0, 190.0), 0.72)));
    o
}

/// An old face, white hair combed back into a knot, a circlet, the glory behind it.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.neck - UP, j.on_head(v(0.0, 0.3, -0.8)), 1.15, 1.05), 0.3)];
    o.extend(face(cfg, &l, Mouth::Shut, (-0.05, 0.14), (0.3, 0.34), 0.6));
    o.push(add(l.ell([0.0, 0.55, 0.75], [2.05, 2.05, 1.9]), 0.12));
    o.push(add(l.sphere([0.0, 2.6, 1.5], 1.05), 0.2));
    for s in [-1.0, 1.0] {
        for (i, z) in [1.9, 1.1, 0.2].into_iter().enumerate() {
            let k = i as f64;
            let q = [[s * (0.6 + 0.4 * k), -1.45 + 0.35 * k, z], [s * (1.5 + 0.3 * k), 0.4, z + 0.2], [s * 0.45, 2.4, 1.5]];
            o.extend(lock(cfg, &l, &q, [0.0, 0.2, 1.0], 0.36, 3, (0.36, 0.28), 0.1));
        }
    }
    let ring: Vec<[f64; 3]> = (0..=24).map(|i| { let (s, c) = (15.0 * f64::from(i)).to_radians().sin_cos(); [2.14 * s, 0.4 - 2.2 * c, 1.25] }).collect();
    o.push(add(l.tube(&ring, &[cfg.pick(0.34, 0.48)]), 0.05));
    o.push(add(l.ell([0.0, -1.85, 1.45], [0.42, 0.4, 0.62]), 0.05));
    o.extend(glory(cfg, &l, [0.0, 2.2, 0.9], [0.8, 3.5, 5.0], 13, [-125.0, 125.0]));
    o
}

/// Suns on their ribbon, from the palm on.
fn dawn(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let mut o = open_hand(cfg, h, v(-0.15, -0.45, 0.9), v(0.4, -0.8, 0.3), 1.0, 0.2, 0.5, false);
    o.push(add(Cone(j.wrist[-1.0], h, 0.6, 0.65), 0.15));
    let line = [h + v(0.1, -0.2, 0.2), SUNS[0].0, SUNS[1].0, SUNS[2].0];
    o.push(add(curve(&line, &[0.75, 0.7, 0.65, 0.6]), 0.1));
    for (c, r) in SUNS {
        o.push(add(Sphere(c, r), 0.12));
        let n = cfg.choose(16, 10);
        for i in 0..n {
            let z = 1.0 - 2.0 * (f64::from(i) + 0.5) / f64::from(n);
            let (s, k) = (2.39996 * f64::from(i)).sin_cos();
            let q = (1.0 - z * z).sqrt();
            let d = v(q * s, q * k, z);
            if d[2] < -0.65 {
                continue; // no spikes toward the hand
            }
            let e = if i % 2 == 0 { 2.0 } else { 1.65 };
            o.push(add(Cone(c + d * (0.7 * r), c + d * (e * r), 0.48 * r, cfg.pick(0.2, 0.46)), 0.08));
        }
    }
    o
}

fn crozier(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (a, b) = CROZIER;
    let d = (b - a).unit();
    let r = cfg.r_haft(0.46);
    let mut o = vec![add(Cone(a, b, r, r), 0.0), add(Sphere(b, 0.95), 0.08)];
    for t in [0.72, 0.95] {
        o.push(add(Ring(a.lerp(b, t), d, r + 0.1, cfg.pick(0.3, 0.42)), 0.05));
    }
    // crook, rolled up round a small sun
    let q = |x: f64, z: f64| b + v(x, 0.0, z);
    let line = [q(0.0, -0.3), q(0.3, 2.2), q(-0.4, 4.6), q(-2.4, 5.3), q(-3.9, 3.9), q(-3.3, 2.1), q(-1.8, 2.3)];
    o.push(add(curve(&line, &[0.6, 0.6, 0.58, 0.55, 0.52, 0.5, 0.5]), 0.08));
    o.push(add(Sphere(q(-1.9, 2.7), 0.85), 0.1));
    o.push(add(disc(a - UP * 0.2, a + UP * 0.8, 0.7, 0.6, 0.12), 0.06));
    o.extend(grip(cfg, j.hand[1.0], d, v(-0.3, 1.0, 0.0), r, 0.96, 1.0));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = paving(cfg);
    o.extend(vestments(cfg, j));
    o.extend(cope(cfg, j));
    o.extend(head(cfg, j));
    o.extend(dawn(cfg, j));
    o.extend(crozier(cfg, j));
    o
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
        for (a, b) in [(j.hand[-1.0], PALM), (j.hand[1.0], hold()), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}
