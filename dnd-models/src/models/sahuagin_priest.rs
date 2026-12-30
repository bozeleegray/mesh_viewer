//! Sahuagin Priest (#1075), Medium, 25 mm base: the sermon has teeth. Over the raised claw the priest opens a pair of spectral jaws, larger
//! than its own; the staff in the other one carries the bones of real ones. A hermit crab has moved into the offering bowl.
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::dragon_lairs::{barnacle, starfish};
use crate::kits::folk::{at, boulder, curve, grip, Gown, Local, H};
use crate::kits::folklore::crab;
use crate::kits::kuo_toa::{rock, scallop};
use crate::kits::legends::floor;
use crate::kits::manes;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::kits::sea_devil::{body, head, tail};
use crate::sdf::{add, sub, Cone, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-2.9, 0.6, 1.7), at(2.8, -1.2, 1.7)];
const STAFF: (V3, V3) = (at(-7.6, -3.6, 0.0), at(-7.0, -3.0, 25.4));
const CLAW: V3 = at(5.6, -5.2, 20.2);

fn hold() -> V3 {
    STAFF.0.lerp(STAFF.1, 0.66)
}

fn joints() -> Joints {
    Pose {
        pelvis: at(0.0, 0.8, 13.8),
        pelvis_rot: v(8.0, 0.0, 0.0),
        chest_rot: v(8.0, 0.0, 4.0),
        head_rot: v(-12.0, 0.0, 12.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(hold(), CLAW),
        elbow_pole: Sides(v(-1.0, 0.5, -0.6), v(1.0, 0.2, -0.9)),
        toe: Sides(v(-0.4, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Two rows of teeth on a pair of bows that gape toward -y of l; `bone` thick, w wide.
fn jaws(cfg: &Cfg, l: &Local, w: f64, bone: f64, teeth: usize) -> Vec<Op> {
    let mut o = Vec::new();
    for (z, t) in [(1.0, 1.0), (-1.0, 0.92)] {
        // from one hinge round to the other
        let q = |u: f64| {
            let (s, c) = (u * 1.57).sin_cos();
            [t * w * s, 0.4 * w - 1.25 * w * c, z * (0.12 * w + 0.52 * w * c)]
        };
        let line: Vec<[f64; 3]> = (0..=12).map(|i| q(-1.0 + f64::from(i) / 6.0)).collect();
        o.push(add(l.tube(&line, &[1.15 * bone, bone, 0.95 * bone, bone, 1.15 * bone]), 0.12));
        for i in 0..teeth {
            let u = -0.72 + 1.44 * i as f64 / (teeth - 1) as f64;
            let p = q(u);
            let len = w * (0.42 - 0.14 * u.abs());
            o.push(add(l.cone([p[0], p[1], p[2]], [0.94 * p[0], p[1] + 0.05 * w, p[2] - z * len - z * 0.5 * bone], 0.75 * bone, cfg.pick(0.14, 0.34) / l.s), 0.05));
        }
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([0.97 * s * w, 0.4 * w, 0.0], 1.35 * bone), 0.12)); // hinge
    }
    o
}

fn dress(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let p = Local(j.pelvis, j.rp, 1.0);
    let g = Gown {
        rows: vec![[-7.2, 4.3, 3.7, 0.0, 0.2], [-3.0, 3.7, 3.0, 0.0, 0.1], [0.4, 3.05, 2.35, 0.0, 0.0], [1.6, 2.9, 2.2, 0.0, 0.0]],
        folds: |a: f64, z: f64| 0.34 * ((1.0 - z) / 8.0).clamp(0.0, 1.0) * (8.0 * a).cos(),
        frame: p,
    };
    let mut o = Vec::new();
    // belt with scallops; strips of kelp over the skirt of fish skin
    for z in [0.8, 1.45] {
        o.push(add(g.band(-180.0, 180.0, z, 0.12, cfg.pick(0.38, 0.5)), 0.08));
    }
    for i in 0..5 {
        let (c, n) = g.on(-60.0 + 30.0 * f64::from(i), 0.9, 0.35);
        o.push(scallop(cfg, c, basis(n, -UP), 0.85));
    }
    for (i, a) in [-75.0, -38.0, -12.0, 14.0, 41.0, 78.0, 150.0, 180.0, 210.0].into_iter().enumerate() {
        let end = -5.6 - 1.2 * (1.9 * i as f64).sin();
        o.push(add(curve(&g.line(&[(a, 0.4), (a + 4.0, -2.6), (a - 3.0, end)], 0.2), &[cfg.pick(0.42, 0.52), 0.55, cfg.pick(0.32, 0.5)]), 0.1));
    }
    o.insert(0, add(g, 0.25));
    // necklace of teeth, a shell on the breast
    let c = Local(j.chest, j.rc, 1.0);
    let q = |a: f64, z: f64| [3.0 * a.sin(), 0.2 - 2.8 * a.cos(), 2.6 - 1.5 * a.cos().max(0.0) + z];
    let line: Vec<[f64; 3]> = (0..=10).map(|i| q(-1.5 + 0.3 * f64::from(i), 0.0)).collect();
    o.push(add(c.tube(&line, &[cfg.pick(0.34, 0.5)]), 0.1));
    for i in 0..cfg.choose(8, 5) {
        let n = f64::from(cfg.choose(8, 5) - 1);
        let a = -1.05 + 2.1 * f64::from(i) / n;
        let (b, e) = (q(a, 0.0), q(1.03 * a, -1.5));
        o.push(add(c.cone(b, [e[0], e[1] + 0.15, e[2]], 0.42, cfg.pick(0.18, 0.42)), 0.05));
    }
    o
}

fn staff(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (a, b) = STAFF;
    let d = (b - a).unit();
    let r = cfg.r_haft(0.46);
    let mut o = crate::kits::kuo_toa::shaft(cfg, a, b, 0.46, 4);
    let l = Local(b + d * 2.0 + v(0.0, 0.3, 0.0), rot(-6.0, 0.0, 10.0), 1.0);
    // a fork carries the jaw bones at their hinges
    for s in [-1.0, 1.0] {
        o.push(add(curve(&[b - d * 0.4, b + d * 0.5 + v(1.2 * s, 0.4, 0.0), l.p(1.95 * s, 0.8, 0.0)], &[0.6, 0.5, 0.5]), 0.1));
    }
    o.extend(jaws(cfg, &l, 2.0, 0.42, cfg.choose(7, 5)));
    // kelp and a shell on a cord
    let q = b - d * 1.6;
    o.push(add(curve(&[q, q + v(-1.1, 0.3, -0.8), q + v(-1.4, 0.4, -4.0), q + v(-1.0, 0.5, -6.4)], &[0.5, 0.45, 0.6, cfg.pick(0.32, 0.5)]), 0.08));
    o.push(add(Ring(q, d, r + 0.1, cfg.pick(0.3, 0.42)), 0.05));
    o.extend(grip(cfg, j.hand[-1.0], d, v(0.1, 1.0, 0.0), r, 1.0, 1.0));
    o
}

/// The spectral jaws: they stand on a wisp that rises from the palm.
fn spell(cfg: &Cfg, h: V3) -> Vec<Op> {
    let l = Local(h + v(0.1, -0.9, 5.6), rot(-10.0, 0.0, 14.0), 1.0);
    let mut o = jaws(cfg, &l, 3.0, cfg.pick(0.5, 0.6), cfg.choose(9, 6));
    for s in [-1.0, 1.0] {
        let e = l.p(2.9 * s, 1.2, 0.0);
        let side = l.dir(s, 0.0, 0.0);
        o.push(add(curve(&[h - UP * 0.2, h + UP * 1.6 - side * 0.8, h + UP * 3.4 + side * 1.9 + v(0.0, 0.8, 0.0), e], &[0.75, 0.65, 0.6, 0.6]), 0.15));
        // wisps that trail behind the hinges
        o.push(add(curve(&[e, e + v(0.4 * s, 1.6, 0.8), e + v(0.1 * s, 2.8, 2.2), e + v(0.6 * s, 3.4, 3.8)], &[0.62, 0.6, 0.48, cfg.pick(0.26, 0.48)]), 0.12));
    }
    o.push(add(Sphere(h + UP * 0.6, 0.95), 0.2));
    o
}

/// Tide pool with a bowl on a stone.
fn shore(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, rock(cfg, 10751)), add(boulder(at(5.8, -7.6, 0.5), v(3.0, 2.7, 1.2), rot(0.0, 0.0, 20.0), 10752), 0.1)];
    let b = at(5.8, -7.6, 1.6);
    o.push(add(Cone(b - UP * 0.2, b + UP * 0.9, 1.0, 1.5), 0.15));
    o.push(add(Ring(b + UP * 1.5, UP, 1.75, cfg.pick(0.36, 0.48)), 0.15));
    o.extend(crab(cfg, &Local(b + UP * 1.5, rot(0.0, 0.0, 25.0), 0.62)));
    o.extend(starfish(cfg, at(-3.6, -8.6, 0.6), UP, 2.0, 0.4));
    for (x, y, r) in [(8.8, 4.2, 1.0), (7.2, 6.0, 0.8), (9.6, 2.2, 0.75), (-9.6, 2.6, 0.9)] {
        o.extend(barnacle(at(x, y, 0.4), UP + v(0.02 * x, 0.02 * y, 0.0), r));
    }
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = shore(cfg);
    o.extend(body(cfg, j));
    o.extend(tail(cfg, j, &[at(-0.6, 4.6, 9.6), at(-1.8, 7.6, 5.4), at(-3.4, 8.8, 2.6)], v(-0.2, 0.05, 1.0).unit(), 4.0));
    o.extend(dress(cfg, j));
    o.extend(head(cfg, &Local(j.head, j.rh, 1.0), 0.9));
    o.extend(staff(cfg, j));
    let h = j.hand[1.0];
    o.extend(manes::hand(cfg, 1.0, h, v(0.2, -0.75, 0.6), v(-0.1, 0.4, 1.0), 1.0));
    o.extend(spell(cfg, h));
    // a hole worn into the rock under the staff
    o.push(sub(Ring(STAFF.0.with_z(H + 0.7), UP, 1.4, 0.25), 0.1));
    o.push(add(Sphere(STAFF.0, 0.8), 0.1));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let top = j.head[2] + 1.85 - H;
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg, &j))?, &[("top", top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], hold()), (j.hand[1.0], CLAW), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}
