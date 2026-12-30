//! Performer (#1069), Medium, 25 mm base: a plate spins on the tip of the shortsword, the hat goes round, and the whole audience, a
//! cat, has fallen asleep. The shards at her feet are from the rehearsal.
use crate::geom::{rot, v, V3, UP};
use crate::kits::city::combed;
use crate::kits::common::Blade;
use crate::kits::cult;
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::{at, grip, sleeping_cat, Local, H};
use crate::kits::legends::floor;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, courses};
use crate::kits::troupe::{dressed, plate, shard, slipper, studs, takings};
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const S: f64 = 0.93;
const RIGHT: V3 = at(-5.6, -2.0, 23.4);
const LEFT: V3 = at(6.0, -2.4, 15.6);
const FEET: [V3; 2] = [at(-1.9, 2.4, 1.42), at(2.9, 0.4, 1.42)];
/// Length of the blade.
const BLADE: f64 = 8.6;

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 1.8, 14.2),
        pelvis_rot: v(-2.0, 4.0, 10.0),
        chest_rot: v(-6.0, -8.0, -6.0),
        head_rot: v(-16.0, 4.0, -20.0),
        head_scale: 1.16,
        span_mul: 0.92,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(RIGHT, LEFT),
        elbow_pole: Sides(v(-1.0, 0.3, -0.6), v(0.7, 0.6, -0.8)),
        toe: Sides(v(-0.5, -1.0, 0.0), v(0.6, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Tunic with a pointed hem and bells on the points, belt, tights, puffed sleeves.
fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = dressed(j, 0.92, 1.0, 0.9);
    for s in [-1.0, 1.0] {
        o.extend(slipper(cfg, j, s));
        let (a, e) = (j.sh[s], j.elbow[s]);
        o.push(add(Ellipsoid(a.lerp(e, 0.3), v(1.95, 1.95, 2.2) * S, crate::geom::basis(e - a, UP)), 0.3));
        o.push(add(Ring(a.lerp(e, 0.68), (e - a).unit(), 1.15 * S, cfg.pick(0.34, 0.46)), 0.08));
        o.push(add(Ring(j.elbow[s].lerp(j.wrist[s], 0.92), (j.wrist[s] - e).unit(), 0.78 * S, cfg.pick(0.3, 0.44)), 0.06));
    }
    let g = cult::robe(j, H + 11.2, 10.0, [4.1, 3.5], 8.0);
    let z = g.rows[0][0];
    let n = cfg.choose(12, 8);
    for i in 0..n {
        let a = 360.0 * f64::from(i) / f64::from(n);
        let (p, q) = (g.on(a, z + 0.7, -0.45).0, g.on(a, z + 0.7, 0.0).0 - UP * 1.9);
        o.push(add(Cone(p, q, 1.05, cfg.pick(0.4, 0.52)), 0.1));
        o.push(add(crate::sdf::Sphere(q, cfg.pick(0.5, 0.6)), 0.05));
    }
    o.extend(cult::belt(cfg, &g, 28.0, 3.4));
    o.extend(studs(cfg, &g, &[(0.0, 3.4, 0.36), (0.0, 4.7, 0.36), (0.0, 6.0, 0.36)]));
    o.push(add(g, 0.25));
    o
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, 0.97 * j.hs);
    let w = Woman {
        look: (-0.08, 0.16),
        brows: [0.26, 0.26],
        nose: (0.5, 0.24),
        broad: 0.96,
        mouth: [[-0.55, -1.92, -1.24], [-0.2, -2.16, -1.38], [0.2, -2.16, -1.38], [0.55, -1.92, -1.24]],
    };
    let mut o = woman(cfg, &l, &w);
    o.extend(combed(cfg, &l, [0.0, 2.3, 0.6], 116.0));
    o.push(add(l.sphere([0.0, 2.9, 0.9], 1.15), 0.1)); // bun
    o.push(add(Ring(l.p(0.0, 2.25, 0.62), l.dir(0.0, 1.0, 0.4), 0.85 * l.s, cfg.pick(0.3, 0.44)), 0.06));
    o
}

/// The shortsword, upright, and the plate on its tip, tilted because it is about to end like the others.
fn act(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let d = v(0.05, -0.1, 1.0).unit();
    let n = v(0.55, -0.84, 0.0).perp(d);
    let r = cfg.r_haft(0.42);
    let guard = h + d * 1.5;
    let tip = guard + d * BLADE;
    let across = d.cross(n);
    let mut o = vec![
        add(Cone(h - d * 1.6, guard, r, r), 0.05),
        add(crate::sdf::Sphere(h - d * 1.9, 0.72), 0.06),
        add(Cone(guard - across * 1.8, guard + across * 1.8, r, r), 0.06),
        add(Blade::new(&[guard, guard + d * (0.75 * BLADE), tip], &[0.95, 0.85, cfg.pick(0.36, 0.5)], cfg.pick(0.8, 1.05), n), 0.05),
    ];
    if !cfg.fdm {
        for f in [-1.0, 1.0] {
            o.push(sub(Cone(guard + d * 0.5 + n * (0.42 * f), guard + d * (0.6 * BLADE) + n * (0.42 * f), 0.14, 0.1), 0.03));
        }
    }
    o.extend(grip(cfg, h, d, v(-1.0, 0.3, -0.2), r, 0.92, 1.0));
    o.extend(plate(cfg, tip + UP * 0.1, v(0.16, -0.12, 1.0), 3.5));
    o
}

/// The hat, brim up, on the palm of the left hand.
fn hat(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[1.0];
    let mut o = pose::open_hand(cfg, h + UP * 0.2, v(0.75, -0.8, 0.1), UP, 0.95, 0.6);
    o.extend(takings(cfg, &Local(h + UP * 0.35 + v(0.2, -0.3, 0.0), rot(6.0, 5.0, 0.0), 1.0), 2.7));
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let j = joints();
    // cobbles
    let mut o = vec![floor(DIAM, |x, y| 0.5 + courses(x + 0.2 * y, y - 0.2 * x, 1.9, 2.3))];
    o.extend(clothes(cfg, &j));
    o.extend(head(cfg, &j));
    o.extend(act(cfg, &j));
    o.extend(hat(cfg, &j));
    o.extend(sleeping_cat(cfg, &Local(at(-0.6, -7.2, 0.35), rot(0.0, 0.0, 8.0), 1.05)));
    for (x, y, r, a) in [(6.2, -6.4, 1.5, 200.0), (8.2, -3.6, 1.2, 80.0), (-7.6, -1.4, 1.4, 20.0)] {
        o.extend(shard(cfg, at(x, y, 0.75), r, a));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg))?, &[("top", joints().crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], RIGHT), (j.hand[1.0], LEFT), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }
}
