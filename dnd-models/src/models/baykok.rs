//! Baykok (#2583), Medium, 25 mm base: the malevolent spirit of Ojibwe stories, a warrior starved to skin and bones with glowing eyes,
//! who flies shrieking through the forests of the Great Lakes and hunts warriors with invisible arrows or with a club. It comes down
//! on a fallen birch with the club raised. Its quiver is full, as far as anyone can tell: the arrows cannot be seen.
use crate::geom::{basis, linspace, rot, v, V3, UP};
use crate::kits::claws;
use crate::kits::folk::{at, curve, grip, ground, hoop, lock, Local};
use crate::kits::gith::bare_foot;
use crate::kits::legends::soil;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Top of the club over the base top.
const HEIGHT: f64 = 40.0;
/// The birch: its two ends and its radius.
const LOG: [V3; 2] = [at(-9.0, -1.6, 2.2), at(9.4, -4.4, 2.0)];
const LOG_R: f64 = 2.1;

fn pose() -> Pose {
    Pose {
        pelvis: at(0.0, 0.6, 15.2),
        pelvis_rot: v(8.0, 0.0, 6.0),
        chest_rot: v(12.0, 0.0, 8.0),
        head_rot: v(-10.0, 0.0, -10.0),
        ankle: Sides(at(-3.0, 5.4, 1.35), at(3.0, -3.2, 5.0)),
        hand: Sides(at(-7.2, -0.6, 29.4), at(5.8, -6.2, 22.2)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        knee_pole: Sides(v(-0.4, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        elbow_pole: Sides(v(-0.8, 0.5, -0.5), v(0.5, 0.4, -0.9)),
        ..Pose::default()
    }
}

/// Direction of the club, from the grip to its ball.
fn club() -> V3 {
    v(0.12, 0.42, 1.0).unit()
}

/// A bone with its two ends under tight skin.
fn bone(o: &mut Vec<Op>, a: V3, b: V3, r: f64, k: f64) {
    o.push(add(union![0.5; Cone(a, b, r, 0.88 * r), Sphere(a, 1.45 * r), Sphere(b, 1.35 * r)], k));
}

fn body(o: &mut Vec<Op>, cfg: &Cfg, j: &Joints) {
    let (p, c) = (Local(j.pelvis, j.rp, 1.0), Local(j.chest, j.rc, 1.0));
    // the skin over the chest, drawn in under the ribs, and the spine
    o.push(add(c.ell([0.0, 0.15, 0.9], [2.45, 1.7, 2.7]), 0.0));
    o.push(add(curve(&[p.p(0.0, 0.8, 0.0), p.p(0.0, 0.7, 2.2), c.p(0.0, 0.9, -1.6), c.p(0.0, 1.3, 1.0), c.p(0.0, 0.8, 3.2), j.neck + j.rh * v(0.0, 0.3, 1.0)], &[1.15, 0.95, 1.0, 1.0, 0.9, 0.8]), 0.5));
    let r = cfg.pick(0.36, 0.5);
    for z in cfg.choose(vec![2.3, 1.4, 0.5, -0.4, -1.3], vec![2.2, 0.8, -0.6]) {
        let w = 2.75 - 0.05 * (z - 0.6_f64).powi(2);
        for s in [-1.0, 1.0] {
            let rib = [[0.3 * s, 1.75, z + 0.5], [0.8 * w * s, 1.15, z + 0.35], [w * s, 0.0, z - 0.2], [0.72 * w * s, -1.35, z - 0.7], [0.35 * s, -1.75, z - 0.35]];
            o.push(add(c.tube(&rib, &[r]), 0.12));
        }
    }
    o.push(add(c.cone([0.0, -1.6, 2.4], [0.0, -1.75, -0.7], 0.55, 0.45), 0.2)); // breastbone
    for z in cfg.choose(vec![-2.6, -1.7, -0.8, 0.1, 1.0, 1.9], vec![-2.4, -1.0, 0.4, 1.8]) {
        o.push(add(c.sphere([0.0, 1.95 - 0.12 * (z - 1.0) * (z - 1.0), z], cfg.pick(0.42, 0.52)), 0.15));
    }
    // hip bones, collar bones, shoulder blades
    o.push(add(p.ell([0.0, 0.5, -0.1], [1.7, 1.1, 1.0]), 0.5));
    for s in [-1.0, 1.0] {
        o.push(add(p.ell_r([s * 1.55, 0.1, 0.35], [1.15, 0.6, 1.25], rot(0.0, s * 28.0, s * -25.0)), 0.3));
        o.push(add(curve(&[c.p(0.3 * s, -1.2, 2.8), c.p(1.9 * s, -1.1, 3.0), j.sh[s]], &[0.5, 0.45, 0.6]), 0.2));
        o.push(add(c.ell_r([s * 2.0, 1.5, 1.4], [1.2, 0.5, 1.6], rot(0.0, s * -12.0, s * -18.0)), 0.3));
        o.push(add(Cone(c.p(2.4 * s, 0.6, 2.2), j.sh[s], 0.9, 0.8), 0.4));
        bone(o, j.sh[s], j.elbow[s], 0.66, 0.3);
        bone(o, j.elbow[s], j.wrist[s], 0.56, 0.2);
        bone(o, j.hip[s], j.knee[s], 0.85, 0.5);
        bone(o, j.knee[s], j.ankle[s], 0.66, 0.2);
        o.extend(bare_foot(cfg, j.ankle[s], j.toe[s], -UP, 0.85));
    }
    o.push(add(Cone(p.p(-1.4, 0.3, -0.5), j.hip[-1.0], 0.9, 1.0), 0.4));
    o.push(add(Cone(p.p(1.4, 0.3, -0.5), j.hip[1.0], 0.9, 1.0), 0.4));
    // breechcloth on a cord
    o.push(add(hoop(p.p(0.0, 0.3, 0.5), p.dir(0.0, 0.0, 1.0), 1.95, cfg.pick(0.34, 0.5)), 0.15));
    let t = cfg.pick(0.34, 0.5);
    for (y, sway) in [(-1.45, -0.5), (1.75, 0.9)] {
        o.push(add(p.cuboid_r([0.0, y + 0.45 * sway, -1.5], [1.15, t, 2.1], 0.25, rot(14.0 * sway, 0.0, 0.0)), 0.1));
    }
}

fn skull(o: &mut Vec<Op>, cfg: &Cfg, j: &Joints) {
    let l = Local(j.head, j.rh, j.hs);
    o.extend([
        add(l.ell([0.0, 0.25, 0.5], [1.75, 2.05, 1.85]), 0.3),
        add(l.ell([0.0, -0.9, -0.7], [1.15, 1.05, 1.1]), 0.5),
        add(l.ell([0.0, -1.0, -2.1], [0.85, 0.8, 0.42]), 0.35), // jaw, wide open
        add(l.cone([0.0, -0.1, -1.0], [0.0, 0.2, -2.0], 0.9, 0.7), 0.3),
        sub(l.ell([0.0, -1.75, -1.5], [0.62, 0.9, 0.42]), 0.12),
        sub(l.cone([0.0, -2.2, -0.15], [0.0, -2.1, -0.5], 0.14, 0.26), 0.08), // nose
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.1, -1.15, -0.45], [0.55, 0.6, 0.3]), 0.2));
        o.push(add(l.cone([s * 1.05, -0.3, -1.0], [s * 0.7, -0.9, -2.0], 0.35, 0.35), 0.2));
        o.push(sub(l.ell([s * 0.7, -1.95, 0.2], [0.5, 0.55, 0.46]), 0.12));
        o.push(add(l.sphere([s * 0.68, -1.45, 0.18], cfg.pick(0.33, 0.38)), 0.02)); // the glow
        o.push(sub(l.ell([s * 1.35, -1.3, -1.25], [0.35, 0.6, 0.45]), 0.25));
        o.push(add(l.tube(&[[s * 0.2, -1.9, 0.45], [s * 0.75, -1.85, 0.72], [s * 1.35, -1.3, 0.6]], &[cfg.pick(0.3, 0.42)]), 0.15));
        for p in [[[0.3, -0.9, 2.2], [1.0, 0.6, 2.4], [1.5, 2.3, 1.5], [1.4, 4.0, 1.2]], [[1.2, -0.7, 1.5], [1.8, 0.8, 0.9], [1.7, 2.4, -0.3], [1.8, 4.0, -0.5]], [[0.5, 1.6, 1.5], [0.8, 2.4, 0.2], [0.7, 3.2, -1.0], [0.8, 4.4, -1.6]]] {
            o.extend(lock(cfg, &l, &p.map(|[x, y, z]| [s * x, y, z]), [0.0, 0.5, 0.85], 0.4, 3, (0.42, 0.28), 0.1));
        }
    }
    for (z, e) in [(-1.12, -1.48), (-1.98, -1.62)] {
        for x in cfg.choose(vec![-0.42, -0.14, 0.14, 0.42], vec![-0.3, 0.3]) {
            let y = -1.62 + 0.7 * x * x;
            o.push(add(l.cone([x, y, z], [x, y - 0.03, e], cfg.pick(0.14, 0.24), cfg.pick(0.11, 0.2)), 0.03));
        }
    }
}

/// Ball-headed war club in the right hand, claws of the left one, the quiver on its back.
fn arms(o: &mut Vec<Op>, cfg: &Cfg, j: &Joints) {
    let (h, d) = (j.hand[-1.0], club());
    let r = cfg.r_haft(0.5);
    o.extend(grip(cfg, h, d, (h - j.elbow[-1.0]).perp(d).unit() * -1.0, r, 0.9, 1.0));
    o.push(add(Cone(j.wrist[-1.0], h - (h - j.wrist[-1.0]) * 0.2, 0.55, 0.6), 0.2));
    let bend = v(0.0, -1.0, 0.4).perp(d).unit();
    let ball = h + d * 8.4 + bend * 1.5;
    o.push(add(curve(&[h - d * 2.4, h + d * 3.0, h + d * 6.6 - bend * 0.3, ball], &[r, r, 1.15 * r, 1.3 * r]), 0.1));
    o.push(add(Sphere(ball, 1.75), 0.2));
    o.push(add(Cone(ball + bend * 1.3 + d * 0.3, ball + bend * 3.0 + d * 0.6, 0.55, cfg.tip(0.15)), 0.1));
    let w = j.wrist[1.0];
    claws::hand(cfg, o, w, v(0.35, -1.0, 0.1), v(-0.2, -0.1, -1.0), 1.0, 22.0, 22.0, 1.7, 22.0);
    // quiver and its strap
    let c = Local(j.chest, j.rc, 1.0);
    let (a, b) = ([-1.6, 2.9, -2.4], [1.9, 2.6, 3.6]);
    o.push(add(c.disc(a, b, 0.95, 1.25, 0.25), 0.2));
    o.push(sub(c.cone([1.6, 2.63, 3.1], [2.1, 2.58, 3.95], 0.85, 0.95), 0.05));
    o.push(add(c.tube(&[[1.6, 2.2, 2.9], [2.3, 0.6, 3.5], [1.0, -1.6, 1.8], [-1.5, -1.5, -0.4], [-2.6, 0.4, -1.4], [-1.4, 2.3, -2.0]], &[cfg.pick(0.36, 0.5)]), 0.1));
}

fn scene(o: &mut Vec<Op>, cfg: &Cfg) {
    let d = (LOG[1] - LOG[0]).unit();
    o.push(add(sculpt::disc(LOG[0], LOG[1], LOG_R, 0.92 * LOG_R, 0.2), 0.3));
    // heart wood at both ends, dark bands of the bark, a stump of a branch
    for (e, s) in [(LOG[0], -1.0), (LOG[1], 1.0)] {
        o.push(sub(hoop(e + d * (0.02 * s), d, 1.2, cfg.pick(0.14, 0.2)), 0.03));
    }
    for (i, t) in linspace(0.1, 0.9, cfg.choose(8, 5)).enumerate() {
        let c = LOG[0].lerp(LOG[1], t);
        let n = v(0.0, -1.0, 0.0);
        let a = 0.5 + 0.9 * (2.3 * i as f64).sin();
        let q = (n * a.cos() + UP * a.sin()).perp(d).unit();
        o.push(sub(Ellipsoid(c + q * LOG_R, v(0.9, 0.25, cfg.pick(0.16, 0.24)), basis(d, q)), 0.04));
    }
    let b = LOG[0].lerp(LOG[1], 0.14);
    o.push(add(Cone(b, b + v(-0.5, 0.9, 3.0), 0.75, 0.6), 0.2));
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let j = pose().solve();
    let mut o = vec![ground(crate::bases::base_dims(DIAM).2, 0.9, soil(cfg, 2600))];
    body(&mut o, cfg, &j);
    skull(&mut o, cfg, &j);
    arms(&mut o, cfg, &j);
    scene(&mut o, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg))?, &[("top", HEIGHT)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::gith::{assert_seen, assert_top, assert_whole};

    #[test]
    fn parts_hang_together() {
        assert_whole(DIAM, parts);
        assert_top(parts, crate::kits::folk::H, HEIGHT);
    }

    #[test]
    fn limbs_reach() {
        let (p, j) = (pose(), pose().solve());
        for s in [-1.0, 1.0] {
            assert!((j.ankle[s] - p.ankle[s]).len() < 0.05 && (j.hand[s] - p.hand[s]).len() < 0.05, "side {s}");
        }
    }

    #[test]
    fn eyes_and_ribs_are_in_view() {
        let j = pose().solve();
        let (l, c) = (Local(j.head, j.rh, j.hs), Local(j.chest, j.rc, 1.0));
        let points = [("right eye", l.p(-0.68, -2.1, 0.18)), ("left eye", l.p(0.68, -2.1, 0.18)), ("mouth", l.p(0.0, -2.2, -1.55)), ("ribs", c.p(0.9, -2.9, 0.0))];
        assert_seen(parts, v(0.0, -0.94, 0.34), &points);
    }
}
