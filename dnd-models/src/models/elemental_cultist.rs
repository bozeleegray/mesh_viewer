//! Elemental Cultist (#1052), Medium, 25 mm base: all four elements at once. The head of the flail is a ball of fire, the left hand draws a
//! column of water out of the ground, stone breaks through behind, a whirlwind stands beside it. A frog has moved into the quarter that is
//! water and finds nothing wrong with the end of civilization.
use crate::geom::{basis, linspace, rot, v, UP, V3};
use crate::kits::bandit::hood_ops;
use crate::kits::claws;
use crate::kits::cult::{belt, fire, hem, robe};
use crate::kits::folk::{at, boulder, curve, face, grip, shoe, tongue, Gown, Local, Mouth, H};
use crate::kits::forest_folk::frog;
use crate::kits::legends::{floor, water};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, disc};
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-2.5, 2.0, 2.0), at(2.4, -0.4, 2.0)];
const FLAIL: V3 = at(-5.6, -1.4, 30.2);
const WAVE: V3 = at(6.6, -4.8, 15.6);

fn joints() -> Joints {
    Pose {
        pelvis: at(0.0, 1.0, 15.3),
        pelvis_rot: v(0.0, 0.0, 6.0),
        chest_rot: v(2.0, 5.0, 4.0),
        head_rot: v(6.0, -4.0, 6.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(FLAIL, WAVE),
        elbow_pole: Sides(v(-1.0, 0.1, -0.2), v(1.0, 0.5, -0.5)),
        toe: Sides(v(-0.45, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// The ground in four quarters: water in front on the left, embers in front on the right, stone behind that, and dust drawn
/// into a spiral by the wind.
fn ground(cfg: &Cfg) -> Op {
    let pool = water(5211, vec![[6.6, -5.0, 6.0]]);
    let rough = Noise3::new(1.5, 5212);
    let cut = cfg.pick(0.3, 0.38);
    floor(DIAM, move |x, y| {
        // a seam runs along both axes
        let seam = cut * (1.0 - (x.abs().min((y - 0.8).abs()) / 0.5).min(1.0));
        let h = if x > 0.0 && y < 0.8 {
            pool(x, y) - 0.1
        } else if x <= 0.0 && y < 0.8 {
            // cracked crust
            0.65 - 0.4 * (1.0 - rough.at(v(x, y, 0.0)).abs() / 0.22).max(0.0)
        } else if x <= 0.0 {
            0.5 + 0.3 * rough.at(v(0.8 * x, 0.8 * y, 7.0))
        } else {
            let (dx, dy) = (x - 6.4, y - 5.6);
            0.5 + 0.2 * (3.0 * dx.hypot(dy) - 2.0 * dy.atan2(dx)).cos()
        };
        (h - seam).clamp(0.1, 1.0)
    })
}

/// Hauberk of mail over the robe, a tabard with the four signs, the hood.
fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.1, 1.05);
    let g = robe(j, H + 0.7, 6.0, [4.9, 4.4], 8.0);
    o.push(hem(cfg, &g));
    o.push(add(g, 0.3));
    let deep = cfg.pick(0.13, 0.0);
    // rings: bumps in rows, every second row shifted by half a ring
    let rings = move |a: f64, z: f64| {
        let row = (z / 0.62).floor();
        deep * ((22.0 * a + std::f64::consts::PI * row).cos() * (std::f64::consts::PI * (z / 0.62 - row)).sin())
    };
    let c = Local(j.chest, j.rc, 1.0);
    let top = Gown { rows: vec![[-4.2, 3.4, 2.65, 0.0, 0.0], [-2.0, 3.35, 2.6, 0.0, 0.0], [0.6, 3.85, 2.8, 0.0, 0.0], [2.4, 3.6, 2.45, 0.0, 0.1], [3.3, 2.4, 1.9, 0.0, 0.15]], folds: rings, frame: c };
    let p = Local(j.pelvis, j.rp, 1.0);
    let low = Gown { rows: vec![[-6.6, 4.7, 4.1, 0.0, 0.0], [-3.0, 4.1, 3.45, 0.0, 0.0], [0.6, 3.5, 2.8, 0.0, 0.0], [2.4, 3.25, 2.5, 0.0, 0.0]], folds: rings, frame: p };
    let belt_ops = belt(cfg, &low, 28.0, 6.4);
    let edge = low.band(-180.0, 180.0, -6.3, 0.05, cfg.pick(0.38, 0.52));
    // tabard: a strip down the front with a disc in four quarters
    let strip: Vec<Op> = [-1.5, -0.75, 0.0, 0.75, 1.5]
        .iter()
        .map(|&x| {
            let q: Vec<V3> = [2.2, 0.6, -1.4].iter().map(|&z| top.on(15.0 * x, z, 0.2).0).chain([0.4, -2.6, -5.0, -7.4].iter().map(|&z| low.on(13.0 * x, z, 0.35).0)).collect();
            add(curve(&q, &[cfg.pick(0.44, 0.54)]), 0.14)
        })
        .collect();
    let (m, n) = top.on(0.0, 0.5, 0.75);
    o.push(add(top, 0.1));
    o.push(add(low, 0.1));
    o.push(add(edge, 0.06));
    o.extend(strip);
    let b = basis(n, UP);
    o.push(add(disc(m - n * 0.5, m + n * 0.15, 1.75, 1.7, 0.12), 0.05));
    o.push(add(Ring(m + n * 0.1, n, 1.65, cfg.pick(0.26, 0.38)), 0.04));
    let w = cfg.pick(0.13, 0.2);
    for k in [0, 1] {
        let d = b.0[k];
        o.push(sub(Cone(m + n * 0.2 - d * 1.5, m + n * 0.2 + d * 1.5, w, w), 0.03));
    }
    for (x, y) in [(0.75, 0.75), (-0.75, 0.75), (-0.75, -0.75), (0.75, -0.75)] {
        o.push(add(Ellipsoid(m + b.0[0] * x + b.0[1] * y + n * 0.12, v(0.32, 0.32, 0.32), b), 0.04));
    }
    o.extend(belt_ops);
    for s in [-1.0, 1.0] {
        o.push(add(Cone(j.knee[s], j.ankle[s], 1.05, 0.9), 0.2));
        o.extend(shoe(j.ankle[s], j.toe[s], 1.0));
        o.extend(pose::arm(j, s, 1.14, false));
        let (e, w) = (j.elbow[s], j.wrist[s]);
        // mail sleeve to the elbow, a bracer on the forearm
        for t in linspace(0.2, 0.95, 7) {
            o.push(add(Ring(j.sh[s].lerp(e, t), (e - j.sh[s]).unit(), 1.2 - 0.22 * t, cfg.pick(0.22, 0.34)), 0.08));
        }
        o.push(add(Cone(e.lerp(w, 0.3), e.lerp(w, 0.95), 1.1, 0.9), 0.08));
        for t in [0.3, 0.62, 0.95] {
            o.push(add(Ring(e.lerp(w, t), (w - e).unit(), 1.15 - 0.27 * t, cfg.pick(0.28, 0.44)), 0.05));
        }
        o.push(add(Cone(w, j.hand[s], 0.68, 0.64), 0.15));
    }
    let (hood, det) = hood_ops(cfg, j);
    o.extend(hood);
    o.extend(det);
    // a mask without a mouth: each quarter of it is of another make
    let l = Local(j.head, j.rh, j.hs * 0.97);
    o.extend(face(cfg, &l, Mouth::Shut, (0.0, 0.0), (0.3, 0.32), 0.0));
    o.push(add(l.ell([0.0, -0.95, -0.45], [1.62, 1.45, 2.05]), 0.08));
    o.push(add(l.cone([0.0, -2.2, 0.9], [0.0, -2.5, -0.7], 0.26, 0.32), 0.12));
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell_r([s * 0.72, -2.2, 0.12], [0.44, 0.45, cfg.pick(0.19, 0.26)], rot(0.0, s * 16.0, 0.0)), 0.04));
    }
    let w = cfg.pick(0.1, 0.16);
    o.push(sub(l.tube(&[[0.0, -2.05, 1.3], [0.0, -2.35, 0.8]], &[w]), 0.03));
    o.push(sub(l.tube(&[[0.0, -2.3, -1.3], [0.0, -1.9, -2.2]], &[w]), 0.03));
    for (z, k) in [(-1.25, 0.9), (-1.7, 0.75)] {
        o.push(sub(l.tube(&[[-0.25, -2.35, z], [-k, -2.05, z + 0.05]], &[w]), 0.03));
        o.push(add(l.tube(&[[0.25, -2.25, z], [0.5 * k, -2.2, z + 0.15], [0.75 * k, -2.05, z - 0.1], [k, -1.9, z + 0.1]], &[1.4 * w]), 0.03));
    }
    o
}

/// The flail in full swing: haft, chain and the burning head, which trails its flames.
fn flail(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let d = v(-0.22, 0.05, 1.0).unit();
    let r = cfg.r_haft(0.5);
    let top = h + d * 4.6;
    let mut o = vec![add(Cone(h - d * 3.0, top, r, r), 0.05), add(Sphere(h - d * 3.1, 0.8), 0.06), add(Ring(top - d * 0.4, d, r + 0.1, cfg.pick(0.32, 0.44)), 0.05), add(Sphere(top, 0.75), 0.06)];
    o.extend(grip(cfg, h, d, v(-0.7, 0.7, 0.0), r, 0.96, 1.0));
    let c = h + v(5.4, -3.0, 6.6);
    let line = [top, top + v(0.7, -0.3, 1.8), top + v(2.4, -1.2, 3.0), top.lerp(c, 0.72) + UP * 2.0, c];
    let line = crate::kits::undead::spline(&line, 8);
    o.push(add(curve(&[line[0], line[8], line[16], line[24], line[32]], &[cfg.pick(0.3, 0.5)]), 0.04));
    let mut run = 0.0;
    let mut turn = false;
    for w in line.windows(2) {
        run += (w[1] - w[0]).len();
        if run > 1.0 {
            // links, one flat, one upright
            run = 0.0;
            turn = !turn;
            let t = (w[1] - w[0]).unit();
            let m = basis(t, if turn { UP } else { UP.cross(t) });
            o.push(add(Ellipsoid(w[1], v(0.62, cfg.pick(0.34, 0.5), 0.78), m), 0.04));
        }
    }
    o.push(add(Sphere(c, 1.9), 0.05));
    let back = (v(-0.4, 0.5, 0.75)).unit();
    let n = cfg.choose(16, 10);
    for i in 0..n {
        let z = 1.0 - 2.0 * (f64::from(i) + 0.5) / f64::from(n);
        let (s, k) = (2.39996 * f64::from(i)).sin_cos();
        let q = (1.0 - z * z).sqrt();
        let e = v(q * s, q * k, z);
        let p = c + e * 1.3;
        let far = 1.5 + 1.5 * (e.dot(back) + 0.6).max(0.0);
        o.push(add(curve(&[p, p + e * 1.1 + back * (0.3 * far), p + e * 1.2 + back * far], &[0.85, 0.6, cfg.pick(0.25, 0.5)]), 0.15));
    }
    o
}

/// The column of water that follows the left hand.
fn column(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[1.0];
    let foot = at(6.8, -5.4, 0.3);
    let mut o = Vec::new();
    claws::hand(cfg, &mut o, j.wrist[1.0], v(0.15, -0.8, -0.45), v(0.05, -0.45, -0.9), 1.05, 16.0, 14.0, 0.5, 24.0);
    let top = h + v(0.1, -0.7, -0.6);
    let axis = |t: f64| foot.lerp(top, t) + v(0.5 * (5.0 * t).sin() * (1.0 - t), 0.4 * (4.0 * t).cos() * (1.0 - t), 0.0);
    let core: Vec<V3> = linspace(0.0, 1.0, 7).map(axis).collect();
    o.push(add(curve(&core, &[1.7, 0.95, 0.75, 0.7]), 0.35));
    for k in 0..3 {
        let p: Vec<V3> = linspace(0.0, 0.97, 15)
            .map(|t| {
                let (s, c) = (2.1 * f64::from(k) + 8.0 * t).sin_cos();
                axis(t) + v(s, c, 0.0) * (1.55 * (1.0 - t).powi(2) + 0.62)
            })
            .collect();
        o.push(add(curve(&p, &[0.6, 0.5, 0.42]), 0.15));
    }
    // splashes round its foot, drops at the top
    for i in 0..7 {
        let (s, c) = (0.4 + 0.9 * f64::from(i)).sin_cos();
        let e = v(s, c, 0.0);
        o.push(tongue(cfg, foot + e * 1.7, e * 0.9, 1.6 + 0.7 * f64::from(i % 2), 0.45));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = vec![ground(cfg)];
    ops.extend(clothes(cfg, &j));
    ops.extend(flail(cfg, &j));
    ops.extend(column(cfg, &j));
    // fire out of the crust
    ops.extend(fire(cfg, at(-7.4, -5.0, 0.4), 1.2, 5.2, 5));
    ops.extend(fire(cfg, at(-3.4, -8.8, 0.4), 0.8, 3.0, 4));
    ops.extend(fire(cfg, at(-9.6, -1.4, 0.4), 0.7, 2.6, 3));
    // stone
    for (i, (x, y, r, z, a)) in [(-7.0, 5.8, 2.0, 6.4, 8.0), (-9.0, 3.4, 1.4, 3.8, -14.0), (-3.6, 8.4, 1.6, 4.4, 12.0), (-5.0, 3.6, 1.2, 2.4, 0.0)].into_iter().enumerate() {
        ops.push(add(boulder(at(x, y, 0.35 * z), v(r, 0.9 * r, 0.75 * z), rot(a, -a, 40.0 * i as f64), 5213 + i as u64), 0.15));
    }
    // the whirlwind: two strands that widen upward, with a leaf and a pebble in it
    for k in [0.0, std::f64::consts::PI] {
        let p: Vec<V3> = linspace(0.0, 1.0, 26)
            .map(|t| {
                let (s, c) = (k + 15.0 * t).sin_cos();
                let r = 0.55 + 1.9 * t;
                at(6.4 + r * c + 0.5 * (3.0 * t).sin(), 5.6 + r * s, 0.3 + 9.6 * t)
            })
            .collect();
        ops.push(add(curve(&p, &[0.7, 0.62, 0.55, cfg.pick(0.36, 0.5)]), 0.2));
    }
    ops.push(add(curve(&[at(6.4, 5.6, 0.2), at(6.7, 5.7, 3.4), at(6.9, 5.6, 6.4)], &[0.95, 0.85, 0.6]), 0.4));
    ops.push(add(Ellipsoid(at(9.0, 5.4, 8.4), v(0.9, 0.5, cfg.fdm_min(0.35, 0.5)), rot(20.0, 30.0, 50.0)), 0.1));
    // the new owner of the pond
    ops.extend(frog(cfg, &Local(at(2.9, -8.6, 0.5), rot(0.0, 0.0, 14.0), 1.0)));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], FLAIL), (j.hand[1.0], WAVE), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }
}
