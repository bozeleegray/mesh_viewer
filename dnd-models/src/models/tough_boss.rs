//! Tough Boss (#1081), Medium, 25 mm base: time is up. She holds the hourglass where the debtor can see it, all the sand at the bottom.
//! The warhammer has already come down once, next to somebody's foot, as a courtesy.
use crate::bases::stones;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::cult::breastplate;
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::{at, curve, grip, plait, Local, H};
use crate::kits::legends::floor;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt::{self, disc};
use crate::kits::toughs::{belt, crossbow};
use crate::kits::troupe::{boot, coat, dressed};
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-2.5, -0.8, 1.5), at(2.7, 1.4, 1.5)];
/// Middle of the hammer's head on the ground, and the end of its haft.
const HAMMER: (V3, V3) = (at(5.6, -6.4, 1.9), at(6.8, -3.6, 21.6));
const GLASS: V3 = at(-6.6, -5.4, 22.6);

fn hold() -> V3 {
    HAMMER.0.lerp(HAMMER.1, 0.88)
}

fn joints() -> Joints {
    Pose {
        pelvis: at(0.0, 0.8, 14.6),
        pelvis_rot: v(0.0, 3.0, -8.0),
        chest_rot: v(-3.0, -3.0, 4.0),
        head_rot: v(3.0, 5.0, -6.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(GLASS, hold()),
        elbow_pole: Sides(v(-1.0, 0.2, -0.9), v(1.0, 0.5, -0.4)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.7, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Cobbles; those under the hammer are broken.
fn street(cfg: &Cfg) -> Vec<Op> {
    let s = stones(3.0, 1082, 0.45, 0.5);
    let c = HAMMER.0;
    let mut o = vec![floor(DIAM, move |x, y| {
        let d = (x - c[0]).hypot(y - c[1]);
        0.15 + s(x, y) * (0.35 + 0.65 * ((d - 1.5) / 2.5).clamp(0.0, 1.0))
    })];
    let w = cfg.pick(0.26, 0.36);
    for (i, a) in [20.0, 95.0, 150.0, 205.0, 265.0, 325.0f64].into_iter().enumerate() {
        let (s, k) = a.to_radians().sin_cos();
        let q = |r: f64, b: f64| at(c[0] + r * s - b * k, c[1] + r * k + b * s, 0.72);
        let e = 3.8 + 0.9 * (i % 3) as f64;
        o.push(sub(curve(&[q(1.0, 0.0), q(0.5 * e, 0.5), q(0.75 * e, -0.3), q(e, 0.3)], &[1.5 * w, w, 0.6 * w]), 0.05));
    }
    // splinters of stone thrown up round it
    for (i, (x, y)) in [(2.2, -8.4), (8.6, -4.4), (4.8, -10.0), (1.9, -5.6), (8.9, -7.2)].into_iter().enumerate() {
        let i = i as f64;
        o.push(add(Cuboid(at(x, y, 0.7), v(0.95, 0.7, 0.75), 0.12, rot(24.0 * i, 31.0, 47.0 * i)), 0.06));
    }
    o
}

fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (mut o, edge) = coat(cfg, j, H + 3.6, -4.0, [5.0, 4.7], [30.0, 48.0]);
    o.extend(dressed(j, 1.0, 1.18, 1.0));
    o.extend(edge);
    let (plate, l) = breastplate(cfg, j);
    o.extend(plate);
    // a fist, raised on the plate: the sign of the house
    o.push(add(l.cuboid([0.0, -2.95, 0.6], [0.85, 0.42, 0.75], 0.25), 0.06));
    for x in linspace(-0.6, 0.6, cfg.choose(4, 3)) {
        o.push(add(l.sphere([x, -3.25, 1.1], cfg.pick(0.27, 0.38)), 0.04));
    }
    o.push(add(l.cuboid([0.0, -2.8, -0.6], [0.55, 0.38, 0.6], 0.2), 0.06));
    for s in [-1.0, 1.0] {
        o.extend(boot(cfg, j, s, 0.62));
        let (e, w) = (j.elbow[s], j.wrist[s]);
        o.push(add(Cone(e.lerp(w, 0.5), e.lerp(w, 0.9), 1.1, 1.3), 0.08));
        o.push(add(Ring(e.lerp(w, 0.9), (w - e).unit(), 1.15, cfg.pick(0.32, 0.45)), 0.06));
        o.push(add(Sphere(e.lerp(w, 0.7) + (w - e).cross(UP).unit() * (1.25 * s), cfg.pick(0.36, 0.48)), 0.05));
    }
    o.extend(belt(cfg, j, 1.3, [3.45, 2.8]));
    // keys of the doors that now belong to her
    let p = Local(j.pelvis, j.rp, 1.0);
    let ring = p.p(-2.5, -3.0, 0.0);
    o.push(add(Ring(ring, p.dir(0.4, 1.0, 0.0), 0.85, cfg.pick(0.3, 0.42)), 0.06));
    for (x, z) in [(-0.6, -2.7), (0.1, -3.1), (0.75, -2.5)] {
        let e = ring + p.r * v(x, -0.15, z);
        let r = cfg.pick(0.34, 0.48);
        o.push(add(Cone(ring + p.r * v(0.5 * x, 0.0, -0.75), e, r, r), 0.05));
        o.push(add(Cuboid(e + p.r * v(0.35, 0.0, 0.15), v(0.5, 0.35, 0.36), 0.1, p.r), 0.05));
    }
    let back = basis(j.rc * v(-0.62, 0.0, 0.78), j.rc * v(0.0, -1.0, 0.0));
    o.extend(crossbow(cfg, &Local(l.p(0.0, 3.5, -1.2), back, 1.0)));
    o
}

/// Collar of fur over both shoulders.
fn fur(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, 1.0);
    let mut o = Vec::new();
    let n = cfg.choose(15, 9);
    for s in [-1.0, 1.0] {
        let line = [c.p(0.0, 2.5, 3.5), c.p(s * 2.0, 2.1, 3.6), c.p(s * 3.3, 0.5, 3.4), c.p(s * 2.7, -1.6, 2.8), c.p(s * 1.7, -2.6, 1.6)];
        o.push(add(curve(&line, &[1.1, 1.15, 1.15, 1.0, 0.7]), 0.2));
        for i in 0..n {
            let t = i as f64 / (n - 1) as f64 * 3.98;
            let k = t as usize;
            let (q, d) = (line[k].lerp(line[k + 1], t - k as f64), (line[k + 1] - line[k]).unit());
            for turn in [-0.9, -0.1, 0.8] {
                let out = (d.cross(j.rc * UP) * (s * turn) + UP * (0.9 - 0.7 * f64::abs(turn))).perp(d).unit();
                let a = q + out * 0.6;
                o.push(add(Cone(a, a + out * 0.6 + d * 1.0, 0.46, cfg.pick(0.24, 0.46)), 0.12));
            }
        }
    }
    o
}

/// A patient smile, a plait over the shoulder, a tall hat that has been sat on.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.neck - UP, j.on_head(v(0.0, 0.3, -0.8)), 1.15, 1.05), 0.3)];
    let look = Woman { look: (-0.12, 0.0), brows: [0.3, 0.05], nose: (0.5, 0.25), broad: 1.06, mouth: [[-0.6, -1.95, -1.2], [-0.2, -2.1, -1.36], [0.25, -2.1, -1.36], [0.65, -1.9, -1.28]] };
    o.extend(woman(cfg, &l, &look));
    o.push(sub(l.tube(&[[1.2, -1.9, -0.35], [1.1, -2.0, -0.9], [0.8, -2.0, -1.5]], &[cfg.pick(0.11, 0.18)]), 0.04)); // scar
    let p = [l.p(1.1, 1.5, -1.3), l.p(2.3, 0.6, -2.8), l.p(2.9, -1.6, -3.9), l.p(2.9, -2.7, -6.0), l.p(2.7, -2.7, -8.0)];
    o.extend(plait(cfg, &p, j.rc * v(0.3, -1.0, 0.0), 0.95));
    let m = Local(l.p(0.2, 0.2, 1.5), j.rh * rot(-5.0, 9.0, 0.0), l.s);
    o.push(add(m.disc([0.0, 0.0, -0.32], [0.0, 0.0, 0.32], 3.2, 3.2, 0.2), 0.08));
    o.push(add(m.disc([0.0, 0.0, 0.0], [0.15, 0.0, 2.3], 2.0, 1.85, 0.3), 0.1));
    o.push(add(m.disc([0.15, 0.0, 2.1], [0.75, 0.1, 4.4], 1.8, 2.15, 0.3), 0.15)); // bent in the middle
    let band = |r: f64, z: f64| -> Vec<[f64; 3]> { (0..=30).map(|i| { let (s, c) = (12.0 * f64::from(i)).to_radians().sin_cos(); [r * s, -r * c, z] }).collect() };
    o.push(add(m.tube(&band(2.0, 0.75), &[cfg.pick(0.42, 0.52)]), 0.05));
    // a coin in the band
    o.push(add(disc(m.p(-0.9, -1.75, 0.9), m.p(-1.1, -2.4, 0.95), 0.75 * l.s, 0.75 * l.s, 0.1), 0.04));
    o
}

/// Hourglass between two plates, the sand run down.
fn hourglass(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let l = Local(h, rot(4.0, -5.0, 0.0), 1.0);
    let r = cfg.r_haft(0.45);
    let mut o = vec![add(l.cone([0.0, 0.0, -1.5], [0.0, 0.0, 1.5], 0.62, 0.62), 0.1)];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([0.0, 0.0, 2.25 * s], [1.35, 1.35, 1.3]), 0.3));
        o.push(add(l.disc([0.0, 0.0, 3.3 * s], [0.0, 0.0, 4.0 * s], 1.95, 1.95, 0.15), 0.05));
        o.push(add(l.disc([0.0, 0.0, 3.9 * s], [0.0, 0.0, 4.4 * s], 1.5, 1.3, 0.15), 0.05));
    }
    for i in 0..3 {
        // posts, clear of the hand that closes round the waist
        let (s, c) = (120.0 * f64::from(i) + 20.0).to_radians().sin_cos();
        o.push(add(l.cone([1.62 * s, 1.62 * c, -3.5], [1.62 * s, 1.62 * c, 3.5], r, r), 0.05));
    }
    // empty above: the glass is hollow there on resin
    if !cfg.fdm {
        o.push(sub(l.sphere([0.0, -1.0, 2.5], 0.75), 0.1));
    }
    let back = (j.wrist[-1.0] - h).perp(l.r.0[2]).unit();
    o.extend(grip(cfg, h, l.r.0[2], back, 0.62, 1.0, 1.0));
    o
}

fn hammer(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (a, b) = HAMMER;
    let d = (b - a).unit();
    let m = basis(d, v(-0.5, -1.0, 0.0));
    let l = Local(a, m, 1.0);
    let r = cfg.r_haft(0.55);
    let mut o = vec![add(Cone(a, b, r, r), 0.0), add(Sphere(b, 0.9), 0.06)];
    o.push(add(l.cuboid([0.0, 0.0, 0.0], [2.5, 1.35, 1.35], 0.2), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(l.cuboid([2.35 * s, 0.0, 0.0], [0.6, 1.75, 1.75], 0.25), 0.08)); // faces
        o.push(add(l.cuboid([1.05 * s, 0.0, 0.0], [0.3, 1.55, 1.55], 0.12), 0.05)); // bands
    }
    o.push(add(l.disc([0.0, 0.0, 1.2], [0.0, 0.0, 2.6], 0.95, 0.75, 0.12), 0.06));
    // leather wound round the haft
    for t in [0.72, 0.755, 0.79, 0.825, 0.935, 0.97] {
        o.push(add(Ring(a.lerp(b, t), (d + m.0[0] * 0.25).unit(), r, cfg.pick(0.26, 0.38)), 0.06));
    }
    let h = j.hand[1.0];
    let back = (j.wrist[1.0] - h).perp(d).unit();
    o.extend(grip(cfg, h, d, back, r, 1.0, 1.0));
    o.push(add(Ellipsoid(a - UP * 1.4, v(2.6, 2.0, 0.8), M3::ID), 0.3)); // it stands in the hole it made
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = street(cfg);
    o.extend(clothes(cfg, j));
    o.extend(fur(cfg, j));
    o.extend(head(cfg, j));
    o.extend(hourglass(cfg, j));
    o.extend(hammer(cfg, j));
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
        for (a, b) in [(j.hand[-1.0], GLASS), (j.hand[1.0], hold()), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}
