//! Gnoll Demoniac (#1058), Medium, 25 mm base: the hunger of Yeenoghu. It has eaten the enemy down to the boot, which still sticks out of its
//! mouth, and the darkness round its legs is no less hungry: one of its maws gapes at whoever comes next, the other has begun on the
//! demoniac's own tail.
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::folk::{at, curve, tongue, Local, H};
use crate::kits::gith::coil;
use crate::kits::gnoll::raised_claw_hand;
use crate::kits::hyena::{self, Gnoll};
use crate::kits::legends::{floor, soil};
use crate::kits::pose::{Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FIRE: V3 = at(-8.2, -3.2, 26.0);
const CLAW: V3 = at(8.0, -3.4, 24.5);

fn gnoll() -> Gnoll {
    let p = Pose {
        pelvis: at(0.0, 1.2, 15.0),
        pelvis_rot: v(4.0, 0.0, 0.0),
        chest_rot: v(4.0, 0.0, -4.0),
        hand: Sides(FIRE, CLAW),
        elbow_pole: Sides(v(-1.0, 0.5, -0.9), v(1.0, 0.5, -0.9)),
        toe: Sides(v(-0.5, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        ..Pose::default()
    };
    hyena::stand(p, Sides(at(-4.4, -1.2, 1.1), at(4.4, -0.2, 1.1)), v(-34.0, 0.0, 8.0), v(0.0, -1.9, 2.6))
}

/// The boot between its jaws, sole first.
fn boot(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.cone([0.0, -1.8, -1.2], [0.0, -6.1, -1.7], 0.85, 0.95), 0.1),
        add(l.cone([0.0, -6.3, -1.5], [0.0, -6.5, 0.9], 1.0, 0.85), 0.2),
        add(l.cuboid_r([0.0, -7.45, -0.35], [1.0, cfg.pick(0.28, 0.38), 2.15], 0.2, rot(4.0, 0.0, 0.0)), 0.05),
        add(l.cuboid([0.0, -7.75, -1.95], [0.95, 0.42, 0.62], 0.12), 0.05), // heel
    ];
    // laces
    if !cfg.fdm {
        for y in [-4.6, -5.3] {
            o.push(add(l.tube(&[[-0.85, y, -1.2], [0.0, y - 0.1, -0.62], [0.85, y, -1.2]], &[0.24]), 0.05));
        }
    }
    o
}

/// Hand of the arm on side s, claws up.
fn hand(cfg: &Cfg, g: &Gnoll, s: f64) -> Vec<Op> {
    let (h, w) = (g.j.hand[s], g.j.wrist[s]);
    let (mut a, b) = raised_claw_hand(cfg, h, v(0.15 * s, -0.2, 1.0), v(-0.5 * s, -0.8, 0.3), cfg.pick(1.1, 1.25), 1.4, 1.05);
    a.push(add(Cone(w, h, 0.75, 0.8), 0.25));
    a.extend(b);
    a
}

/// Abyssal fire that runs up from the right hand.
fn fire(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let h = g.j.hand[-1.0];
    let mut o = vec![add(Sphere(h + v(0.7, -1.0, 1.6), 1.35), 0.25)];
    for (x, y, len, lean) in [(0.7, -1.0, 6.6, 0.5), (-0.3, -1.5, 4.6, -0.7), (1.6, -1.2, 4.9, 1.0), (0.6, -0.1, 5.2, 0.2)] {
        o.push(tongue(cfg, h + v(x, y, 1.9), v(lean, 0.5, 0.0), len, 0.85));
    }
    o
}

/// Open maw at the end of a coil, in the frame l, facing -y.
fn maw(cfg: &Cfg, l: &Local, open: f64) -> Vec<Op> {
    let mut o = vec![add(l.ell([0.0, 0.6, 0.0], [1.5, 1.6, 1.5]), 0.5)];
    for (s, a) in [(1.0, -open), (-1.0, open)] {
        let q = Local(l.p(0.0, 0.0, 0.2 * s), l.r * rot(a, 0.0, 0.0), l.s);
        o.push(add(q.ell([0.0, -1.4, 0.3 * s], [1.35, 2.0, 0.7]), 0.2));
        for (x, y) in [(-0.95, -2.0), (-0.5, -2.9), (0.0, -3.15), (0.5, -2.9), (0.95, -2.0)] {
            o.push(add(q.cone([x, y, 0.2 * s], [0.95 * x, y - 0.1, -0.95 * s], 0.36, cfg.pick(0.2, 0.42)), 0.06));
        }
    }
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell_r([s * 0.75, -0.55, 1.55], [0.5, 0.42, 0.24], rot(0.0, s * 25.0, 0.0)), 0.08)); // empty eyes
    }
    o
}

/// Two coils of darkness out of the ground. Returns the parts and where the second maw bites.
fn darkness(cfg: &Cfg) -> (Vec<Op>, V3) {
    let c = at(0.0, 0.0, 0.0);
    let mut o = Vec::new();
    let mut bite = c;
    for (a0, turns, r, z, open) in [(110.0, 0.55, [9.4, 8.6], [H + 0.2, H + 9.5], 30.0), (-60.0, 0.4, [9.6, 8.6], [H + 0.2, H + 8.0], 20.0)] {
        let p = coil(c, r, z, turns, a0);
        let n = p.len();
        o.push(add(curve(&p, &[1.0, 1.7, 1.5, 1.2]), 0.4));
        // wisps
        for i in [2, n / 2, n - 3] {
            o.push(tongue(cfg, p[i] + UP * 0.6, v(0.5, 0.4, 0.0), 3.6, 0.7));
        }
        let d = (p[n - 1] - p[n - 2]).unit();
        let m = basis(UP, -d);
        let l = Local(p[n - 1], m, 0.9);
        o.extend(maw(cfg, &l, open));
        bite = l.p(0.0, -2.2, 0.0);
    }
    (o, bite)
}

fn parts(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let mut ops = vec![floor(DIAM, soil(cfg, 5821))];
    let hands = g.j.hand;
    ops.extend(hyena::body(cfg, g, 5822, move |p| (p - hands.0).len() > 2.4 && (p - hands.1).len() > 2.4));
    ops.extend(hyena::head(cfg, &g.head, 40.0, [0.2, -1.0, 0.5]));
    ops.extend(boot(cfg, &g.head));
    ops.extend(hyena::mane(cfg, g, 3.2));
    ops.extend(hyena::loincloth(cfg, g));
    for s in [-1.0, 1.0] {
        ops.extend(hand(cfg, g, s));
    }
    ops.extend(fire(cfg, g));
    let (o, bite) = darkness(cfg);
    ops.extend(o);
    ops.extend(hyena::tail(cfg, g, &[(g.j.pelvis + v(1.0, 5.0, -2.0)).lerp(bite, 0.4), bite]));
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
        for (a, b) in [(g.j.hand[-1.0], FIRE), (g.j.hand[1.0], CLAW)] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
        // the second maw is behind it, where the tail can get to
        let (_, bite) = darkness(&Cfg::default());
        assert!(bite[1] > 4.0, "{bite:?}");
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &gnoll()));
    }

}
