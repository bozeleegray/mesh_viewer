//! Warrior Infantry (#1084), Medium, 25 mm base: the order was to hold the hill, and nobody said which. The recruit holds a molehill, in a
//! helmet made for someone larger, and salutes. The mole has come up to object.
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::common::Blade;
use crate::kits::folk::{at, face, grip, Gown, Local, Mouth, H};
use crate::kits::legends::{blades, soil};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, disc, step};
use crate::kits::toughs::belt;
use crate::kits::troupe::{boot, dressed, plate};
use crate::sdf::{add, sub, Cone, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Height of the hill, the whole of the position.
const HILL: f64 = 2.6;
const FEET: [V3; 2] = [at(-2.4, 0.2, 1.4 + HILL), at(2.4, 1.0, 1.4 + HILL)];
const SPEAR: (V3, V3) = (at(-7.2, -3.6, 0.3), at(-7.0, -2.8, 34.0));

fn hold() -> V3 {
    SPEAR.0.lerp(SPEAR.1, 0.6)
}

fn joints() -> Joints {
    let mut p = Pose {
        pelvis: at(0.0, 0.8, 14.5 + HILL),
        chest_rot: v(5.0, 0.0, 0.0),
        head_rot: v(5.0, 0.0, 6.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(hold(), at(5.0, -3.0, 30.0)),
        elbow_pole: Sides(v(-1.0, 0.4, -0.7), v(1.0, 0.1, -0.2)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        ..Pose::default()
    };
    // the head does not depend on the hands
    p.hand = Sides(hold(), p.solve().on_head(v(3.5, -2.3, 0.9)));
    p.solve()
}

/// The hill with its fresh crumbs.
fn hill(cfg: &Cfg) -> Vec<Op> {
    let s = soil(cfg, 10841);
    let top = |x: f64, y: f64| HILL * (1.0 - step(3.0, 9.0, (x - 0.2).hypot(y - 0.5)));
    let mut o = vec![sculpt::ground(H, crate::bases::base_dims(DIAM).2, HILL + 1.0, move |x, y| s(x, y) * 0.8 + top(x, y))];
    for i in 0..16 {
        let a = 2.4 * f64::from(i);
        let r = 4.8 + 0.25 * f64::from(i);
        let (x, y) = (r * a.sin(), r * a.cos());
        o.push(add(Sphere(at(x, y, top(x, y) + 0.25), 0.62 + 0.12 * f64::from(i % 4)), 0.12));
    }
    o.extend(blades(cfg, at(-7.4, 5.4, 0.4), 3.6, 7, 10842));
    o.extend(blades(cfg, at(8.6, 3.6, 0.4), 3.2, 6, 10843));
    o
}

/// The mole, up to its waist in its own hill, both spades raised.
fn mole(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(4.4, -7.0, 0.6), rot(-14.0, 0.0, -28.0), 1.0);
    let mut o = vec![
        add(l.ell([0.0, 0.0, -0.4], [2.7, 2.6, 1.3]), 0.3),
        add(l.ell([0.0, 0.0, 1.6], [1.7, 1.75, 2.5]), 0.2),
        add(l.ell([0.0, -0.5, 3.4], [1.3, 1.6, 1.25]), 0.4),
        add(l.cone([0.0, -1.5, 3.4], [0.0, -2.7, 3.55], 0.75, 0.42), 0.2),
        add(l.sphere([0.0, -2.85, 3.6], cfg.pick(0.42, 0.52)), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 1.3, -0.4, 2.2], [s * 2.2, -1.0, 3.1], 0.6, 0.62), 0.2));
        o.push(add(l.ell_r([s * 2.45, -1.2, 3.6], [0.85, 0.42, 0.85], rot(0.0, s * 15.0, 0.0)), 0.12));
        for i in -1..=1 {
            let x = f64::from(i);
            o.push(add(l.cone([s * 2.5 + 0.5 * x, -1.2, 4.1], [s * 2.6 + 0.85 * x, -1.35, 5.1], cfg.pick(0.3, 0.42), cfg.pick(0.16, 0.3)), 0.08));
        }
    }
    o.push(sub(l.tube(&[[-0.4, -2.1, 2.95], [0.0, -2.35, 3.05], [0.4, -2.1, 2.95]], &[cfg.pick(0.12, 0.2)]), 0.04)); // mouth, open
    o
}

/// Shirt of mail to the thighs; a belt taken in to its last hole.
fn mail(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.pelvis, rot(0.0, 0.0, 0.0), j.s);
    let (c, sh) = (l.local(j.chest), l.local(j.sh[-1.0].lerp(j.sh[1.0], 0.5)));
    // rows of rings, each row set half a ring aside
    let depth = cfg.pick(0.17, 0.12);
    let rings = move |a: f64, z: f64| {
        let q = z / 0.62;
        let side = std::f64::consts::PI * q.floor().rem_euclid(2.0);
        depth * (std::f64::consts::PI * (q - q.floor())).sin() * (0.35 + 0.65 * (16.0 * a + side).cos().abs())
    };
    let g = Gown {
        rows: vec![
            [-4.3, 4.3, 3.7, 0.0, 0.0],
            [-0.8, 3.55, 2.85, 0.0, 0.0],
            [2.0, 3.15, 2.45, 0.4 * c[0], 0.4 * c[1]],
            [c[2] + 0.2, 3.6, 2.65, c[0], c[1]],
            [sh[2] + 0.1, 3.8, 2.2, sh[0], sh[1]],
            [sh[2] + 1.2, 2.1, 1.75, sh[0], sh[1]],
        ],
        folds: rings,
        frame: l,
    };
    let edge = add(g.band(-180.0, 180.0, -4.1, 0.0, cfg.pick(0.4, 0.55)), 0.08);
    let mut o = dressed(j, 0.98, 1.1, 0.98);
    o.push(add(g, 0.15));
    o.push(edge);
    for s in [-1.0, 1.0] {
        o.push(add(Cone(j.sh[s], j.sh[s].lerp(j.elbow[s], 0.75), 1.75, 1.6), 0.3)); // short sleeves
        for t in [0.3, 0.52, 0.75] {
            o.push(add(Ring(j.sh[s].lerp(j.elbow[s], t), (j.elbow[s] - j.sh[s]).unit(), 1.62 - 0.12 * t, cfg.pick(0.28, 0.4)), 0.1));
        }
        o.extend(boot(cfg, j, s, 0.5));
    }
    o.extend(belt(cfg, j, 1.6, [3.35, 2.65]));
    // the shield rides on the back
    let c = Local(j.chest, j.rc, 1.0);
    o.push(add(c.cone([0.0, 1.5, -0.6], [0.0, 3.4, -0.6], 1.2, 1.2), 0.1));
    o.extend(plate(cfg, c.p(0.0, 3.5, -0.8), c.dir(0.0, 1.0, 0.0), 4.7));
    o.push(add(c.ell([0.0, 4.1, -0.8], [1.3, 0.9, 1.3]), 0.1));
    o.push(add(c.tube(&[[-2.9, 1.9, 2.4], [-1.9, -1.6, 2.7], [0.6, -2.9, 0.2], [3.0, -1.0, -2.4], [2.9, 2.2, -2.6]], &[cfg.pick(0.42, 0.55)]), 0.06));
    o
}

/// Wide eyes under a kettle hat that rests on the ears.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.neck - UP, j.on_head(v(0.0, 0.3, -0.8)), 1.05, 0.95), 0.3)];
    o.extend(face(cfg, &l, Mouth::Shut, (0.0, 0.1), (0.2, 0.38), 0.0));
    let m = Local(l.p(0.0, 0.1, 1.05), j.rh * rot(5.0, -6.0, 0.0), l.s);
    o.push(add(m.disc([0.0, 0.0, -0.45], [0.0, 0.0, 0.2], 3.55, 2.8, 0.15), 0.06));
    o.push(add(m.ell([0.0, 0.1, 0.1], [2.55, 2.7, 2.35]), 0.12));
    let round = |r: f64, z: f64| -> Vec<[f64; 3]> { (0..=36).map(|i| { let (s, c) = (10.0 * f64::from(i)).to_radians().sin_cos(); [r * s, -r * c, z] }).collect() };
    o.push(add(m.tube(&round(3.5, -0.45), &[cfg.pick(0.32, 0.45)]), 0.05));
    o.push(add(m.tube(&[[0.0, -2.65, 0.3], [0.0, -1.9, 1.75], [0.0, 0.1, 2.5], [0.0, 2.1, 1.75], [0.0, 2.8, 0.3]], &[cfg.pick(0.32, 0.45)]), 0.08)); // comb
    // strap, far too long
    o.push(add(l.tube(&[[1.85, -0.3, 0.6], [1.75, -0.9, -1.2], [0.7, -1.6, -2.4], [-0.7, -1.6, -2.4], [-1.75, -0.9, -1.2], [-1.85, -0.3, 0.6]], &[cfg.pick(0.27, 0.4)]), 0.08));
    o
}

fn arms(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (a, b) = SPEAR;
    let d = (b - a).unit();
    let r = cfg.r_haft(0.45);
    let mut o = vec![add(Cone(a, b, r, r), 0.05), add(Sphere(a + d * 0.6, 0.8), 0.1)];
    o.push(add(Cone(b - d * 1.6, b + d * 0.8, 0.75, 0.6), 0.06));
    o.push(add(Blade::new(&[b, b + d * 1.6, b + d * 3.0, b + d * 5.0], &[0.6, 1.25, 0.95, 0.28], cfg.pick(0.8, 1.1), v(0.2, -1.0, 0.0)), 0.06));
    // the flag for the top of the hill
    let f = b - d * 4.4;
    let p = [f, f + v(1.6, 1.2, 0.2), f + v(3.2, 1.6, -0.3), f + v(4.8, 2.7, -0.2)];
    o.push(add(Blade::new(&p, &[2.0, 1.5, 0.95, 0.35], cfg.pick(0.8, 1.05), v(-0.5, 1.0, 0.0)), 0.08));
    let h = j.hand[-1.0];
    o.extend(grip(cfg, h, d, (j.wrist[-1.0] - h).perp(d).unit(), r, 1.0, 1.0));
    // the salute: finger tips at the brim
    let h = j.hand[1.0];
    o.extend(pose::open_hand(cfg, h, v(-0.75, -0.3, 0.45), v(-0.1, -0.3, -1.0), 1.0, 0.2));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = hill(cfg);
    o.extend(mail(cfg, j));
    o.extend(head(cfg, j));
    o.extend(arms(cfg, j));
    o.extend(mole(cfg));
    // a short sword that has not left its sheath
    let p = Local(j.pelvis, j.rp, 1.0);
    let (a, b) = (p.p(3.6, -0.9, 1.5), p.p(5.0, 2.4, -7.2));
    let d = (b - a).unit();
    o.push(add(Cone(a, b, 0.85, 0.65), 0.1));
    o.push(add(disc(b - d * 0.8, b + d * 0.2, 0.85, 0.5, 0.15), 0.05));
    o.push(add(Cone(a - d * 2.6, a, cfg.r_haft(0.42), cfg.r_haft(0.42)), 0.05));
    o.push(add(Sphere(a - d * 2.8, 0.75), 0.06));
    let x = basis(d, v(1.0, 0.0, 0.0)).0[0];
    o.push(add(Cone(a - x * 1.5 - d * 0.3, a + x * 1.5 - d * 0.3, cfg.tip(0.42), cfg.tip(0.42)), 0.06));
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
        for (a, b) in [(j.hand[-1.0], hold()), (j.hand[1.0], j.on_head(v(3.5, -2.3, 0.9))), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}
