//! Gnoll Fang of Yeenoghu (#1058), Medium, 25 mm base: the omen. The fanatic has thrown the bones to learn the will of the demon lord. Two
//! skulls and a curved rib have fallen so that they smile at him. He has never seen anything so terrible: one claw is raised against it, the
//! bone flail is already in the air.
use crate::geom::{rot, v, UP, V3};
use crate::kits::cult::candle;
use crate::kits::folk::{at, curve, Local, H};
use crate::kits::gnoll::{grip_hand, raised_claw_hand};
use crate::kits::hyena::{self, Gnoll};
use crate::kits::legends::{floor, soil};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, sculpt};
use crate::sdf::{add, sub, Cone, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const FLAIL: V3 = at(-8.4, -1.0, 28.5);
const CLAW: V3 = at(7.6, -4.8, 23.5);
const HAFT: V3 = v(0.25, 0.3, 1.0);

fn gnoll() -> Gnoll {
    let p = Pose {
        pelvis: at(0.4, 2.6, 15.2),
        pelvis_rot: v(8.0, 0.0, -4.0),
        chest_rot: v(16.0, 0.0, -4.0),
        hand: Sides(FLAIL, CLAW),
        elbow_pole: Sides(v(-1.0, 0.4, -0.4), v(1.0, 0.5, -0.8)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        ..Pose::default()
    };
    hyena::stand(p, Sides(at(-4.6, -1.2, 1.1), at(4.4, 2.0, 1.1)), v(34.0, 0.0, 2.0), v(0.0, -2.8, 2.0))
}

/// Haft of a thighbone, a chain of vertebrae, a skull bristling with fangs.
fn flail(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let h = g.j.hand[-1.0];
    let d = HAFT.unit();
    let r = cfg.r_haft(0.52);
    let top = h + d * 6.0;
    let mut o = bones::bone(cfg, h - d * 3.0, top, r, 1.05);
    let c = at(-6.4, 6.0, 26.0);
    o.extend(hyena::vertebrae(cfg, &[top - d * 0.4, top + v(-0.4, 1.8, 0.9), top + v(-0.6, 4.2, -1.4), c + v(0.0, 0.4, 2.0), c], [0.85, 0.78], v(0.2, 0.8, 0.6)));
    let l = Local(c, rot(0.0, 0.0, 150.0), 0.95);
    o.extend(bones::plain_skull(cfg, l.c, l.r, l.s, None));
    for (z, n) in [(0.9, 6), (-0.4, 5)] {
        for i in 0..n {
            // not over the face
            let (s, k) = (35.0 + 290.0 * (f64::from(i) + 0.5) / f64::from(n)).to_radians().sin_cos();
            let u = v(s, -k, 0.35 * z).unit();
            let q = [1.6 * u[0], 0.2 + 1.9 * u[1], z];
            o.push(add(l.cone(q, [q[0] + 2.1 * u[0], q[1] + 2.1 * u[1], q[2] + 2.1 * u[2]], 0.52, cfg.pick(0.24, 0.48)), 0.12));
        }
    }
    let (a, b) = grip_hand(cfg, h, d, (g.j.elbow[-1.0] - h).perp(d).unit(), r, 1.0);
    o.extend(a);
    o.extend(b);
    o
}

fn claw(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let (h, w) = (g.j.hand[1.0], g.j.wrist[1.0]);
    let (mut a, b) = raised_claw_hand(cfg, h, v(0.25, -0.15, 1.0), v(-0.2, -1.0, -0.35), cfg.pick(1.05, 1.2), 1.35, 1.0);
    a.push(add(Cone(w, h, 0.72, 0.75), 0.25));
    a.extend(b);
    a
}

/// The omen in its ring, and two candles.
fn omen(cfg: &Cfg) -> Vec<Op> {
    let c = at(0.0, -7.4, 0.45);
    let mut o = vec![sub(Ring(c, UP, 4.3, cfg.pick(0.32, 0.45)), 0.08)];
    for s in [-1.0, 1.0] {
        o.extend(bones::plain_skull(cfg, at(1.7 * s, -6.2, 1.25), rot(-24.0, 0.0, -14.0 * s), 0.62, None));
        o.extend(candle(cfg, at(6.9 * s, -7.2, 0.5), 2.6 + 0.5 * s, 0.85, 2.0 + s));
    }
    let rib: Vec<V3> = (0..=10).map(|i| { let (s, k) = (-62.0 + 12.4 * f64::from(i)).to_radians().sin_cos(); at(3.1 * s, -7.5 - 3.1 * k, 0.85) }).collect();
    o.push(add(curve(&rib, &[0.5, 0.66, 0.66, 0.5]), 0.08));
    o.push(add(Sphere(rib[0], 0.72), 0.06));
    o
}

/// The sign of Yeenoghu does not appear: a jawbone on a cord, and small skulls at the belt.
fn gear(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let l = Local(g.j.chest, g.j.rc, g.j.s);
    let r = cfg.pick(0.42, 0.52);
    let mut o = vec![add(l.tube(&[[-2.2, 0.8, 3.6], [-2.0, -2.0, 2.4], [0.0, -3.1, 0.7], [2.0, -2.0, 2.4], [2.2, 0.8, 3.6]], &[r]), 0.1)];
    for i in 0..5 {
        let t = -1.0 + 0.5 * f64::from(i);
        let q = [1.7 * t, -3.05 + 0.75 * t * t, 0.75 + 1.3 * t * t];
        o.push(add(l.cone([q[0], q[1] + 0.3, q[2]], [1.15 * q[0], q[1] - 0.35, q[2] - 1.7], 0.46, cfg.pick(0.24, 0.46)), 0.08));
    }
    let p = Local(g.j.pelvis, g.j.rp, g.j.s);
    for a in [-58.0, 58.0f64] {
        let (s, c) = a.to_radians().sin_cos();
        let q = p.p(3.35 * s, -2.55 * c, 0.1);
        o.extend(bones::plain_skull(cfg, q, p.r * rot(0.0, 0.0, a), 0.5, None));
    }
    o
}

/// Smoke of the possession that rises off the mane.
fn smoke(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let l = Local(g.j.chest, g.j.rc, g.j.s);
    (0..3)
        .map(|i| {
            let a = TAU * f64::from(i) / 3.0;
            let q = l.p(1.4 * a.sin(), 2.2, 2.4 - 1.5 * f64::from(i));
            let e = q + v(1.2 * a.cos(), 2.6, 5.0 - 0.8 * f64::from(i));
            add(curve(&[q, q + v(0.8, 1.9, 1.5), q.lerp(e, 0.65) + v(-0.7, 0.3, 0.2), e], &[1.0, 0.85, 0.65, cfg.pick(0.32, 0.5)]), 0.3)
        })
        .collect()
}

fn parts(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let mut ops = vec![floor(DIAM, soil(cfg, 5811))];
    let hands = g.j.hand;
    ops.extend(hyena::body(cfg, g, 5812, move |p| (p - hands.0).len() > 3.0 && (p - hands.1).len() > 2.4));
    ops.extend(hyena::head(cfg, &g.head, 34.0, [0.1, -1.0, -0.4]));
    ops.extend(hyena::mane(cfg, g, 2.9));
    ops.extend(hyena::tail(cfg, g, &[at(1.6, 8.4, 12.0), at(3.4, 9.0, 8.4)]));
    ops.extend(hyena::loincloth(cfg, g));
    ops.extend(gear(cfg, g));
    ops.extend(smoke(cfg, g));
    ops.extend(flail(cfg, g));
    ops.extend(claw(cfg, g));
    ops.extend(omen(cfg));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let g = gnoll();
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg, &g))?, &[("top", g.head.p(0.0, 0.1, 1.7)[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let g = gnoll();
        for (a, b) in [(g.j.hand[-1.0], FLAIL), (g.j.hand[1.0], CLAW)] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
        // he looks at the omen
        let d = g.head.dir(0.0, -1.0, -0.4);
        let q = at(0.0, -7.4, 0.0) - g.head.c;
        assert!(q.unit().dot(d) > 0.7, "looks past it: {}", q.unit().dot(d));
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &gnoll()));
    }

}
