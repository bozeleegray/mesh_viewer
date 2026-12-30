//! Priest Acolyte (#1072), Medium, 25 mm base: the first procession. The novice swings the censer much too hard, eyes on it and not on the
//! way, the hymnal clutched to the breast. The candle that stood in the way lies on the floor in three pieces.
use crate::geom::{rot, v, UP, V3};
use crate::kits::cult::{belt, candle, hem, robe, sleeve};
use crate::kits::folk::{at, book, curve, face, grip, shoe, Local, Mouth, H};
use crate::kits::legends::floor;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, courses, disc};
use crate::kits::temple_folk::smoke;
use crate::sdf::{add, sub, Cone, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-1.9, -0.6, 1.75), at(1.9, 1.4, 1.75)];
const CHAIN: V3 = at(-6.0, -4.6, 20.6);
const PALM: V3 = at(1.5, -4.0, 18.6);
/// Middle of the censer, at the end of its swing.
const CENSER: V3 = at(-6.0, -7.3, 10.6);

fn joints() -> Joints {
    Pose {
        pelvis: at(0.0, 0.8, 15.2),
        chest_rot: v(3.0, 0.0, -6.0),
        head_rot: v(12.0, 0.0, -30.0),
        head_scale: 1.2,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(CHAIN, PALM),
        elbow_pole: Sides(v(-1.0, 0.4, -0.5), v(1.0, 0.3, -0.8)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.1, 0.95);
    let g = robe(j, H + 1.7, 0.0, [4.7, 4.2], 8.0);
    o.push(hem(cfg, &g));
    let rope = belt(cfg, &g, 25.0, 6.0);
    // sun on a cord round the neck
    let cord = g.line(&[(-38.0, 8.2), (-16.0, 5.6), (-8.0, 4.2)], 0.1);
    o.push(add(g, 0.3));
    o.extend(rope);
    o.push(add(curve(&cord, &[cfg.pick(0.28, 0.42)]), 0.06));
    o.push(add(Sphere(cord[2], 0.8), 0.06));
    for s in [-1.0, 1.0] {
        // the shins inside the robe, down to the shoes
        o.push(add(Cone(j.knee[s], j.ankle[s], 1.0, 0.8), 0.1));
        o.extend(shoe(j.ankle[s], j.toe[s], 1.0));
        o.extend(sleeve(cfg, j, s, 0.72));
    }
    o
}

/// A boy's or a girl's face under hair cut round a bowl.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.neck - UP, j.on_head(v(0.0, 0.3, -0.8)), 1.1, 1.0), 0.3)];
    o.extend(face(cfg, &l, Mouth::Purse, (-0.1, -0.12), (0.12, 0.3), 0.0));
    o.push(add(l.ell([0.0, 0.5, 0.85], [2.15, 2.15, 1.85]), 0.1));
    let n = cfg.choose(15, 9);
    for i in 0..n {
        // strands from the crown to the edge of the bowl
        let a = (24.0 * f64::from(i) * 15.0 / f64::from(n)).to_radians();
        let (s, c) = a.sin_cos();
        let low = if c > 0.35 { 0.85 } else { -0.15 };
        let line = [[0.5 * s, 0.4 - 0.5 * c, 2.65], [1.75 * s, 0.4 - 1.8 * c, 1.95], [2.2 * s, 0.4 - 2.25 * c, low]];
        o.push(add(l.tube(&line, &[cfg.pick(0.3, 0.42), cfg.pick(0.4, 0.5), cfg.pick(0.38, 0.48)]), 0.1));
    }
    o
}

/// Censer on its chain, the smoke it trails, the hand on the chain.
fn incense(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let c = CENSER;
    let d = (h - c).unit();
    let l = Local(c, crate::geom::basis(d, v(1.0, 0.0, 0.0)), 1.0);
    let mut o = vec![
        add(l.sphere([0.0, 0.0, 0.0], 1.65), 0.1),
        add(l.disc([0.0, 0.0, -2.3], [0.0, 0.0, -1.2], 1.0, 0.8, 0.15), 0.12),
        add(Ring(c, d, 1.6, cfg.pick(0.3, 0.42)), 0.06),
        add(l.cone([0.0, 0.0, 1.2], [0.0, 0.0, 2.7], 1.1, cfg.pick(0.4, 0.5)), 0.12),
    ];
    for i in 0..5 {
        let (s, k) = (1.2566 * f64::from(i)).sin_cos();
        o.push(sub(l.ell([1.45 * s, 1.45 * k, 0.75], [0.33, 0.33, 0.42]), 0.05));
    }
    // links: a bar with beads, so that it prints
    let r = cfg.r_haft(0.36);
    o.push(add(Cone(c + d * 2.4, h, r, r), 0.05));
    let n = 7;
    for i in 0..n {
        o.push(add(Sphere(c.lerp(h, 0.3 + 0.62 * f64::from(i) / f64::from(n)), r + 0.17), 0.05));
    }
    o.push(add(curve(&[h, h + v(0.2, -0.2, -1.2), h + v(1.2, -0.3, -2.0), h + v(1.5, -0.2, -3.2)], &[r]), 0.08));
    let top = l.p(0.0, 0.0, 1.6);
    o.extend(smoke(cfg, &[top, at(-8.4, -5.2, 14.0), at(-9.7, -1.4, 16.0), at(-8.9, 2.2, 19.6), at(-9.6, 1.2, 23.4)], &[0.6, 0.85, 1.0, 0.85, cfg.pick(0.35, 0.5)]));
    o.extend(grip(cfg, h, d, v(0.2, 1.0, 0.1), r, 0.95, 1.0));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = vec![floor(DIAM, |x, y| 0.7 + courses(x, y, 3.4, 3.4))];
    o.extend(clothes(cfg, j));
    o.extend(head(cfg, j));
    // hymnal, its cover to the front, the hand flat on it
    let b = Local(at(1.1, -2.5, 18.9), rot(90.0, 0.0, 0.0) * rot(0.0, 0.0, 8.0), 1.0);
    o.extend(book(cfg, &b, [1.9, 2.5, 0.8]));
    o.extend(pose::open_hand(cfg, j.hand[1.0] + v(0.0, 0.2, 0.0), v(-0.85, 0.0, 0.5), v(0.0, 1.0, 0.0), 0.95, 0.3));
    o.extend(incense(cfg, j));
    // the candle: its stump still stands, the rest does not
    o.extend(candle(cfg, at(7.6, -4.6, 0.4), 1.7, 0.9, 1.0));
    for (a, b) in [(at(3.6, -8.6, 1.05), at(6.4, -7.9, 1.05)), (at(-0.6, -9.4, 1.05), at(1.9, -9.9, 1.05))] {
        o.push(add(disc(a, b, 0.88, 0.88, 0.12), 0.05));
    }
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
        for (a, b) in [(j.hand[-1.0], CHAIN), (j.hand[1.0], PALM), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}
