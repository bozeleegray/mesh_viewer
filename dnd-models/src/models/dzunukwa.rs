//! Dzunukwa (#2583), Large, 50 mm base: the "Basket Ogress" of Kwakwakaʼwakw and Nuu-chah-nulth stories, black, with bedraggled hair and
//! pursed lips, who carries children off in the basket on her back. She sees badly and is slow of wit, and children outwit her. She
//! feels her way through the forest with one hand out; behind her head a child climbs out of the basket. An original face: it does
//! not copy a mask, as those belong to families and ceremonies.
use crate::geom::{linspace, rot, v, UP};
use crate::kits::dragon_peaks::fir;
use crate::kits::folk::{curve, face, Local, Mouth};
use crate::kits::gith::bare_foot;
use crate::kits::legends::{blades, floor, fur, on, soil, WIDE};
use crate::kits::lumberwoods::stump;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

/// Top of the child's head over the base top.
const HEIGHT: f64 = 44.5;

fn pose() -> Pose {
    Pose {
        scale: 1.45,
        pelvis: on(0.0, 1.0, 19.3),
        pelvis_rot: v(10.0, 0.0, -4.0),
        chest_rot: v(16.0, 0.0, -6.0),
        head_rot: v(-16.0, 0.0, 14.0),
        head_scale: 1.3,
        arm_mul: 1.12,
        leg_mul: 0.95,
        ankle: Sides(on(-4.6, -3.6, 1.9), on(5.4, 3.4, 1.9)),
        hand: Sides(on(-9.6, -16.0, 26.0), on(13.0, -7.0, 20.5)),
        toe: Sides(v(-0.25, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        ..Pose::default()
    }
}

/// Frame of the basket: its bottom is the origin, it opens upward. It hangs on her back.
fn basket(j: &Joints) -> Local {
    Local(j.chest + j.rc * v(0.0, 8.6, -7.6), j.rc * rot(-20.0, 0.0, 0.0), 1.0)
}

fn head(o: &mut Vec<Op>, cfg: &Cfg, j: &Joints) {
    let l = Local(j.head, j.rh, j.hs);
    o.extend([
        add(l.ell([0.0, 0.2, 0.35], [1.95, 2.1, 1.95]), 0.3),
        add(l.ell([0.0, -0.6, -0.95], [1.65, 1.4, 1.3]), 0.9),
        add(l.cone([0.0, -1.85, 0.25], [0.0, -2.35, -0.5], 0.28, 0.42), 0.3),
        add(l.ell([0.0, -2.2, -0.55], [0.62, 0.4, 0.32]), 0.2),
        // lips pushed far forward: she calls "hu"
        add(l.cone([0.0, -1.5, -1.45], [0.0, -2.55, -1.5], 0.85, 0.66), 0.35),
        sub(l.cone([0.0, -2.2, -1.5], [0.0, -3.5, -1.52], 0.34, 0.4), 0.12),
    ]);
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere([s * 0.3, -2.5, -0.7], 0.15), 0.06));
        // eyes sunk deep under the brow, half shut
        o.push(sub(l.ell([s * 0.78, -2.1, 0.12], [0.52, 0.5, 0.4]), 0.2));
        o.push(add(l.ell([s * 0.76, -1.55, 0.08], [0.45, 0.35, 0.4]), 0.04));
        o.push(sub(l.tube(&[[s * 0.4, -1.95, 0.02], [s * 0.78, -1.98, -0.06], [s * 1.16, -1.8, 0.04]], &[cfg.pick(0.12, 0.17)]), 0.03));
        o.push(add(l.tube(&[[s * 0.15, -2.1, 0.5], [s * 0.85, -2.0, 0.72], [s * 1.6, -1.3, 0.5]], &[0.42]), 0.3));
        o.push(add(l.ell([s * 1.15, -1.4, -0.55], [0.55, 0.6, 0.42]), 0.4));
        o.push(sub(l.ell([s * 1.3, -1.35, -1.3], [0.35, 0.5, 0.4]), 0.35)); // hollow cheeks
        // hair in strands over the ears and the shoulders, some before the face
        for (k, p) in [
            [[0.3, -1.1, 2.1], [1.5, -1.3, 1.4], [2.2, -1.1, -0.6], [2.5, -1.6, -3.4]],
            [[0.4, -0.4, 2.3], [1.9, -0.2, 1.3], [2.5, -0.1, -1.0], [3.1, -0.4, -4.0]],
            [[0.4, 0.5, 2.3], [1.8, 1.1, 1.2], [2.4, 1.2, -1.0], [3.0, 1.2, -3.6]],
            [[0.2, 1.2, 2.1], [0.9, 2.0, 1.1], [1.2, 2.2, -0.8], [1.6, 2.2, -2.8]],
        ].into_iter().enumerate() {
            o.extend(crate::kits::folk::lock(cfg, &l, &p.map(|[x, y, z]| [s * x, y, z]), [0.0, 1.0, 0.1], 0.55, 4, (0.8, 0.4), 0.15 + 0.03 * k as f64));
        }
    }
    o.push(add(l.ell([0.0, 0.4, 0.75], [1.98, 2.0, 1.75]), 0.4));
}

/// The basket: a cedar weave of bands, straps over her shoulders, and the child that gets away.
fn load(o: &mut Vec<Op>, cfg: &Cfg, j: &Joints) {
    let l = basket(j);
    let (r0, r1, h) = (4.3, 6.0, 12.0);
    o.push(add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, h], r0, r1, 0.5), 0.3));
    o.push(sub(l.disc([0.0, 0.0, 2.0], [0.0, 0.0, h + 2.0], r0 - 0.9, r1 - 0.7, 0.3), 0.15));
    // staves and bands stand out in turn
    let n = cfg.choose(20, 14);
    let bands = cfg.choose(6, 4);
    for b in 0..bands {
        let z = 1.1 + (h - 2.0) * b as f64 / (bands - 1) as f64;
        let r = r0 + (r1 - r0) * z / h;
        for i in 0..n {
            if (i + b) % 2 == 0 {
                let a = 6.283 * i as f64 / n as f64;
                o.push(add(l.ell_r([r * a.cos(), r * a.sin(), z], [0.42, 1.1, 0.72], rot(0.0, 0.0, a.to_degrees())), 0.1));
            }
        }
    }
    let rim = linspace(0.0, 6.283, 25).map(|a| l.p(r1 * a.cos(), r1 * a.sin(), h)).collect::<Vec<_>>();
    o.push(add(curve(&rim, &[0.75]), 0.1));
    let c = Local(j.chest, j.rc, j.s);
    for s in [-1.0, 1.0] {
        let p = [l.p(3.4 * s, -4.9, h - 1.0), c.p(2.1 * s, 1.2, 3.6), c.p(2.3 * s, -1.9, 2.4), c.p(2.9 * s, -2.1, 0.2), c.p(3.5 * s, 0.3, -2.0), l.p(3.0 * s, -3.0, 2.0)];
        o.push(add(curve(&p, &[0.7]), 0.12));
    }
    // the child: one leg over the rim on the left, both hands on it, watching her
    let k = Local(l.p(1.6, 0.6, h + 1.6), rot(6.0, 0.0, 12.0), 0.62);
    o.push(add(k.cone([0.0, 0.3, -3.6], [0.0, 0.0, 2.6], 2.3, 2.0), 0.15));
    o.push(add(k.cone([0.0, 0.0, 2.6], [0.0, -0.2, 4.6], 1.1, 1.0), 0.3));
    let f = Local(k.p(0.0, -0.3, 6.6), k.r * rot(10.0, 0.0, -10.0), 0.9);
    o.extend(face(cfg, &f, Mouth::Shut, (-0.1, -0.12), (0.2, 0.3), 0.0));
    o.push(add(f.ell([0.0, 0.35, 0.65], [2.05, 2.05, 1.95]), 0.1)); // hair
    for s in [-1.0, 1.0] {
        o.push(add(f.cone([s * 1.5, 0.3, 0.6], [s * 1.7, -0.1, -2.0], 0.72, 0.6), 0.1));
        let hand = l.p(1.6 + 2.2 * s, -(r1 * r1 - (1.6 + 2.2 * s).powi(2)).sqrt(), h + 0.6);
        let sh = k.p(1.9 * s, 0.0, 1.9);
        o.push(add(curve(&[sh, sh.lerp(hand, 0.5) + v(0.8 * s, 0.0, 0.3), hand], &[0.95, 0.8, 0.7]), 0.2));
        o.push(add(Sphere(hand, 0.9), 0.1));
    }
    let knee = l.p(6.0, 0.9, h + 2.2);
    o.push(add(curve(&[k.p(0.9, 0.2, -2.0), knee, l.p(7.2, 0.4, h - 2.6)], &[1.25, 1.1, 0.75]), 0.2));
    o.push(add(Ellipsoid(l.p(7.5, -0.5, h - 3.2), v(0.8, 1.4, 0.7), l.r), 0.2));
}

/// Hands with thick fingers: the right one feels for the way, the left one is spread to keep the balance.
fn hands(o: &mut Vec<Op>, cfg: &Cfg, j: &Joints) {
    for s in [-1.0, 1.0] {
        let d = (j.hand[s] - j.elbow[s]).unit();
        let palm = if s < 0.0 { v(0.2, -1.0, -0.2) } else { -UP };
        let d = if s < 0.0 { (d + UP * 0.9).unit() } else { (d + UP * 0.35).unit() };
        o.push(add(Cone(j.wrist[s], j.hand[s], 1.1, 1.0), 0.3));
        o.extend(pose::open_hand(cfg, j.hand[s] + d * 0.4, d, palm, 1.9, 1.6));
        o.extend(bare_foot(cfg, j.ankle[s], j.toe[s], -UP, 1.55));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let j = pose().solve();
    let mut o = vec![floor(WIDE, soil(cfg, 2640))];
    let mut bare = pose::torso(&j, 1.6, 1.05);
    let mut limbs = vec![(j.neck, j.chest), (j.chest, j.pelvis), (j.pelvis, j.pelvis - j.rp * v(0.0, 0.0, 3.0))];
    for s in [-1.0, 1.0] {
        bare.extend(pose::arm(&j, s, 1.05, true));
        bare.extend(pose::leg(&j, s, 1.05));
        limbs.extend([(j.sh[s], j.elbow[s]), (j.elbow[s], j.wrist[s]), (j.hip[s], j.knee[s]), (j.knee[s], j.ankle[s])]);
    }
    // long fur covers her from the neck to the knees
    let coat = fur(cfg, &bare, &limbs, cfg.pick(1.7, 2.2), (0.6, 3.2), 2641, |p| {
        (p - j.head).len() > 4.2 && [-1.0, 1.0].iter().all(|&s| (p - j.hand[s]).len() > 2.4 && (p - j.ankle[s]).len() > 2.6)
    });
    o.extend(bare);
    o.extend(coat);
    head(&mut o, cfg, &j);
    load(&mut o, cfg, &j);
    hands(&mut o, cfg, &j);
    // forest of the coast: a stump with a young fir, ferns, a root
    o.push(stump(cfg, on(-15.0, 9.0, 0.2), 4.2, 5.2, 2642));
    o.extend(fir(cfg, on(-15.0, 9.4, 4.8), 11.0, v(0.4, 0.3, 0.0), false, 2650));
    for (i, (x, y)) in [(14.4, -12.6), (-17.0, -7.4), (17.6, 8.0), (3.6, -19.4)].into_iter().enumerate() {
        o.extend(blades(cfg, on(x, y, 0.3), 4.6, cfg.choose(9, 6), 2643 + i as u64));
    }
    o.push(add(curve(&[on(-3.4, -12.0, 0.2), on(2.6, -11.0, 1.3), on(8.6, -13.4, 0.3)], &[0.9, 1.2, 0.8]), 0.3));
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
        assert_top(parts, crate::kits::legends::TOP, HEIGHT);
    }

    #[test]
    fn limbs_reach() {
        let (p, j) = (pose(), pose().solve());
        for s in [-1.0, 1.0] {
            assert!((j.ankle[s] - p.ankle[s]).len() < 0.05 && (j.hand[s] - p.hand[s]).len() < 0.05, "side {s}");
        }
    }

    #[test]
    fn faces_are_in_view() {
        let j = pose().solve();
        let (l, b) = (Local(j.head, j.rh, j.hs), basket(&j));
        let k = b.p(1.6, 0.6, 13.6);
        assert_seen(parts, v(0.0, -0.94, 0.34), &[("right eye", l.p(-0.76, -2.3, 0.0)), ("left eye", l.p(0.76, -2.3, 0.0)), ("lips", l.p(0.0, -3.7, -1.5)), ("child", k + v(0.0, -2.6, 4.6))]);
    }
}
