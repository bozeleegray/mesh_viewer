//! Wampus Cat (#2583), Large, 50 mm base: the great cat of Appalachian legend, with its origins in Cherokee stories, dark of fur and with
//! glowing eyes. Some count four legs, some six; this one has six. Its howl sounds like a scream, and when dogs or livestock are found
//! dead, it gets the blame. It prowls over a fallen trunk in the swamp and screams; the chicken that hides behind the trunk is silent.
use crate::geom::{rot, v, V3, UP};
use crate::kits::folk::{curve, Local};
use crate::kits::legends::{blades, eye, floor, fur, hide, on, soil, TOP, WIDE};
use crate::kits::lumberwoods::{cat_head, paw, stump};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op};
use crate::{figure, union, Built, Cfg, Result};

/// Top of its tail over the base top.
const HEIGHT: f64 = 35.5;

/// Spine from the rump to the back of the skull.
const BACK: [V3; 5] = [on(3.4, 14.6, 17.4), on(1.6, 7.4, 17.6), on(0.0, -1.0, 16.8), on(-0.8, -8.6, 18.4), on(-2.2, -13.4, 22.6)];
/// Tail from the rump to its tip.
const TAIL: [V3; 5] = [on(3.6, 16.0, 17.4), on(6.6, 19.6, 19.6), on(9.4, 18.0, 25.0), on(7.4, 14.6, 30.0), on(9.4, 12.6, 34.0)];

/// Shoulder or hip, elbow or knee, wrist or heel, and the middle of the paw of the six legs. s: -1 right, 1 left.
fn legs() -> [[V3; 4]; 6] {
    [
        [on(-3.4, -8.0, 16.4), on(-5.6, -8.8, 9.6), on(-6.4, -13.0, 6.4), on(-6.6, -14.4, 5.0)],
        [on(2.2, -8.0, 16.4), on(4.0, -6.2, 9.0), on(4.8, -9.0, 2.6), on(4.9, -10.0, 1.4)],
        [on(-3.0, 1.6, 15.6), on(-5.8, 3.2, 9.0), on(-6.6, 0.4, 2.6), on(-6.8, -0.8, 1.4)],
        [on(3.8, 1.2, 15.6), on(6.4, 1.6, 9.2), on(8.4, -2.0, 2.6), on(8.7, -3.2, 1.4)],
        [on(0.2, 12.8, 16.4), on(-2.6, 9.8, 9.4), on(-3.4, 14.6, 4.4), on(-3.7, 12.8, 1.4)],
        [on(6.4, 12.4, 16.4), on(9.4, 8.6, 9.6), on(9.8, 13.2, 4.4), on(10.0, 11.2, 1.4)],
    ]
}

fn skull() -> Local {
    Local(on(-3.0, -15.4, 24.4), rot(-6.0, 0.0, -14.0), 1.65)
}

fn frame() -> (Vec<Op>, Vec<(V3, V3)>) {
    let mut o = vec![add(curve(&BACK, &[4.0, 4.1, 4.3, 4.6, 3.0]), 0.0)];
    let mut limbs: Vec<(V3, V3)> = BACK.windows(2).map(|w| (w[1], w[0])).collect();
    for (i, [a, b, c, _]) in legs().into_iter().enumerate() {
        let hind = i > 3;
        o.push(add(union![1.0; Cone(a, b, if hind { 3.5 } else { 2.9 }, 1.9), Cone(b, c, 1.75, 1.15)], 1.2));
        limbs.extend([(a, b), (b, c)]);
    }
    o.push(add(curve(&TAIL, &[1.7, 1.5, 1.4, 1.4, 1.1]), 0.8));
    limbs.extend(TAIL.windows(2).map(|w| (w[0], w[1])));
    (o, limbs)
}

fn head(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = skull();
    o.extend(cat_head(cfg, &l, 1.5));
    // the scream: the jaw hangs wide open
    o.push(add(union![0.4; l.cone([0.0, -0.6, -1.5], [0.0, -1.7, -2.75], 1.1, 0.72), l.ell([0.0, -1.8, -2.8], [0.8, 0.6, 0.4])], 0.3));
    o.push(sub(l.ell_r([0.0, -2.1, -1.85], [0.78, 1.15, 0.75], rot(35.0, 0.0, 0.0)), 0.1));
    o.push(add(l.ell_r([0.0, -1.5, -2.35], [0.42, 0.95, 0.26], rot(42.0, 0.0, 0.0)), 0.1)); // tongue
    for s in [-1.0, 1.0] {
        o.extend(eye(cfg, &l, [s * 0.95, -1.55, 0.42], 0.5, [0.0, -1.0, 0.0], [0.18, 0.75]));
        o.push(add(l.tube(&[[s * 0.25, -2.05, 0.45], [s * 0.95, -1.95, 0.98], [s * 1.7, -1.2, 1.15]], &[0.42]), 0.15));
        let r = [cfg.pick(0.22, 0.34), cfg.pick(0.1, 0.3)];
        o.push(add(l.cone([s * 0.5, -2.2, -1.1], [s * 0.5, -2.4, -2.0], r[0], r[1]), 0.04));
        o.push(add(l.cone([s * 0.5, -2.05, -2.7], [s * 0.48, -2.25, -2.0], r[0], r[1]), 0.04));
        // wrinkles on the bridge of the nose
        for y in cfg.choose(vec![-1.95, -2.15], vec![]) {
            o.push(sub(l.tube(&[[0.1 * s, y - 0.12, 0.1 + 0.3 * (y + 2.15)], [0.55 * s, y + 0.1, 0.0 + 0.3 * (y + 2.15)]], &[0.14]), 0.05));
        }
    }
}

/// A hen pressed against the far side of the trunk, one eye on the cat.
fn hen(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = Local(on(12.6, -13.0, 0.5), rot(0.0, 0.0, 30.0), 0.95);
    o.push(add(l.ell([0.0, 0.4, 2.4], [1.9, 2.5, 1.9]), 0.1));
    o.push(add(l.cone([0.0, -1.2, 3.0], [0.0, -1.9, 5.4], 1.2, 0.85), 0.5));
    o.push(add(l.sphere([0.0, -2.0, 5.7], 1.0), 0.2));
    o.push(add(l.cone([0.0, -2.7, 5.6], [0.0, -3.7, 5.4], 0.5, cfg.pick(0.26, 0.5)), 0.05));
    for (y, z) in [(-2.5, 6.7), (-1.9, 6.95), (-1.3, 6.7)] {
        o.push(add(l.sphere([0.0, y, z], cfg.pick(0.42, 0.52)), 0.12)); // comb
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.72, -2.35, 5.9], cfg.pick(0.34, 0.44)), 0.02));
        o.push(add(l.ell_r([s * 1.7, 0.6, 2.5], [0.5, 1.8, 1.2], rot(-12.0, 0.0, 0.0)), 0.1));
        o.push(add(l.cone([s * 0.8, 0.0, 1.2], [s * 0.9, -0.2, -0.4], 0.55, 0.5), 0.15));
    }
    for s in [-0.7, 0.0, 0.7] {
        o.push(add(l.cone([0.5 * s, 2.0, 2.9], [s * 1.2, 3.7, 4.9], 0.8, cfg.pick(0.45, 0.55)), 0.2));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, soil(cfg, 2700))];
    let (bare, limbs) = frame();
    let head_at = skull().c;
    let coat = fur(cfg, &bare, &limbs, cfg.pick(1.6, 2.1), (0.5, 2.3), 2701, |p| {
        (p - head_at).len() > 4.0 && legs().iter().all(|q| (p - q[3]).len() > 2.6) && p[2] > TOP + 2.6
    });
    o.extend(bare);
    o.extend(coat);
    head(&mut o, cfg);
    for [_, _, c, p] in legs() {
        o.push(add(Cone(c, p, 1.15, 1.1), 0.5));
        paw(cfg, &mut o, p - UP * 0.25, v(-0.12, -1.0, 0.0), 1.9, 1.5);
    }
    // the trunk under its right fore paw, lying across; stumps, reeds
    let (a, b) = (on(-17.0, -12.0, 2.0), on(9.0, -17.4, 1.7));
    o.push(add(hide(Cone(a, b, 2.5, 2.1), 1.6, 0.3, 2702), 0.3));
    o.push(add(Cone(a.lerp(b, 0.72), a.lerp(b, 0.72) + v(1.2, -0.6, 4.2), 0.9, 0.65), 0.3));
    o.push(add(Ellipsoid(on(-14.4, -12.4, 4.2), v(1.9, 1.4, 0.6), rot(0.0, 12.0, 10.0)), 0.1)); // bracket fungus
    o.push(stump(cfg, on(-16.4, 7.4, 0.2), 3.4, 4.2, 2703));
    for (i, (x, y)) in [(17.6, 1.6), (-11.0, 16.0), (-18.4, -3.6), (16.0, 12.6)].into_iter().enumerate() {
        o.extend(blades(cfg, on(x, y, 0.3), 5.4, cfg.choose(9, 6), 2704 + i as u64));
    }
    hen(&mut o, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &parts(cfg))?, &[("top", HEIGHT)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::gith::{assert_seen, assert_top, assert_whole};

    #[test]
    fn parts_hang_together() {
        assert_whole(WIDE, parts);
        assert_top(parts, TOP, HEIGHT);
    }

    #[test]
    fn face_is_in_view() {
        let l = skull();
        let points = [("right eye", l.p(-0.95, -2.4, 0.42)), ("left eye", l.p(0.95, -2.4, 0.42)), ("mouth", l.p(0.0, -3.4, -2.0)), ("hen", on(12.6, -13.0, 8.0) + v(0.3, -2.6, 0.0))];
        assert_seen(parts, v(-0.1, -0.93, 0.34), &points);
    }
}
