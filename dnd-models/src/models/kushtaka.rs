//! Kushtaka (#2583), Medium, 25 mm base: the shape-shifting "land otter man" of Tlingit stories. It calls with the voice of a crying
//! child or of a woman, and whoever follows is killed or becomes a Kushtaka; other stories let it save the lost from freezing. It
//! stands on a wet rock of the shore, half otter, half man, one hand at its mouth to carry the call, and beckons with the other.
use crate::geom::{basis, rot, v, V3, UP};
use crate::kits::folk::{at, boulder, curve, ground, Local};
use crate::kits::legends::{eye, fur, toes, water};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Top of its skull over the base top.
const HEIGHT: f64 = 30.3;

fn pose() -> Pose {
    Pose {
        pelvis: at(0.0, 1.2, 15.8),
        pelvis_rot: v(6.0, 0.0, 4.0),
        chest_rot: v(12.0, 0.0, 6.0),
        head_rot: v(-8.0, 0.0, -20.0),
        leg_mul: 0.9,
        ankle: Sides(at(-3.0, 0.8, 3.6), at(3.6, -0.6, 4.2)),
        hand: Sides(at(-8.3, -5.2, 22.0), at(3.6, -7.6, 25.6)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        elbow_pole: Sides(v(-0.5, 0.5, -0.9), v(0.9, 0.0, -0.8)),
        ..Pose::default()
    }
}

/// Body, limbs and the heavy tail: what carries fur, and the lines along which it lies.
fn pelted(j: &Joints) -> (Vec<Op>, Vec<(V3, V3)>) {
    let mut o = pose::torso(j, 0.5, 0.98);
    let mut limbs = vec![(j.neck, j.chest), (j.chest, j.pelvis)];
    for s in [-1.0, 1.0] {
        o.extend(pose::arm(j, s, 1.0, true));
        o.extend(pose::leg(j, s, 1.0));
        limbs.extend([(j.sh[s], j.elbow[s]), (j.elbow[s], j.wrist[s]), (j.hip[s], j.knee[s]), (j.knee[s], j.ankle[s])]);
    }
    let t = tail(j);
    o.push(add(curve(&t, &[2.1, 1.9, 1.6, 1.25, 0.75]), 1.0));
    limbs.extend(t.windows(2).map(|w| (w[0], w[1])));
    // neck as thick as the head, as an otter has it
    o.push(add(Cone(j.chest + j.rc * v(0.0, 0.3, 2.4), j.head + j.rh * v(0.0, 0.5, -0.4), 2.1, 1.9), 1.0));
    (o, limbs)
}

fn tail(j: &Joints) -> [V3; 5] {
    [j.pelvis + j.rp * v(0.0, 1.0, 0.0), at(-0.5, 5.0, 12.0), at(-1.0, 7.6, 6.6), at(-3.4, 8.8, 2.6), at(-7.4, 7.2, 1.9)]
}

fn head(o: &mut Vec<Op>, cfg: &Cfg, j: &Joints) {
    let l = Local(j.head, j.rh, j.hs);
    o.extend([
        add(l.ell([0.0, 0.1, 0.35], [2.05, 2.25, 1.7]), 0.5),
        add(l.ell([0.0, -1.7, -0.35], [1.25, 1.1, 0.85]), 0.5), // broad muzzle
        add(l.ell([0.0, -1.5, -1.3], [0.85, 0.95, 0.42]), 0.3),
        sub(l.ell([0.0, -2.35, -1.0], [0.55, 0.85, 0.3]), 0.1), // open mouth
        add(l.ell([0.0, -2.75, 0.05], [0.62, 0.34, 0.4]), 0.06),
        sub(l.cone([0.0, -2.95, -0.25], [0.0, -2.8, -0.7], cfg.pick(0.09, 0.15), cfg.pick(0.09, 0.15)), 0.03),
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 0.6, -2.3, -0.4], [0.7, 0.55, 0.5]), 0.12)); // pads of the whiskers
        o.extend(eye(cfg, &l, [s * 0.92, -1.62, 0.72], 0.4, [-0.1, -1.0, 0.05], [0.42, 0.42]));
        o.push(add(l.tube(&[[s * 0.4, -2.0, 1.05], [s * 1.0, -1.85, 1.28], [s * 1.55, -1.3, 1.0]], &[cfg.pick(0.28, 0.42)]), 0.15));
        o.push(add(l.ell_r([s * 1.85, 0.3, 1.05], [0.55, 0.36, 0.6], rot(0.0, s * 35.0, 0.0)), 0.15));
        o.push(sub(l.ell([s * 1.95, -0.05, 1.12], [0.25, 0.2, 0.32]), 0.06));
        o.push(add(l.cone([s * 0.38, -2.5, -0.65], [s * 0.38, -2.5, -1.15], cfg.pick(0.16, 0.24), cfg.pick(0.1, 0.2)), 0.03));
        for (k, z) in cfg.choose(vec![-0.25, -0.5, -0.75], vec![-0.5]).into_iter().enumerate() {
            let d = k as f64 * 0.16;
            o.push(add(l.tube(&[[s * 0.9, -2.45, z], [s * 1.9, -2.3 + d, z - 0.05], [s * 2.8, -1.7 + d, z - 0.45]], &[cfg.pick(0.3, 0.5)]), 0.05));
        }
    }
}

/// Human hands with the webs of an otter, and its feet.
fn hands(o: &mut Vec<Op>, cfg: &Cfg, j: &Joints) {
    for s in [-1.0, 1.0] {
        let (w, c) = (j.wrist[s], j.hand[s]);
        let d = (c - w).unit();
        // the right palm is turned up and its fingers curl toward itself; the left one lies beside the mouth like half a funnel
        let (n, curl) = if s < 0.0 { (v(0.1, 0.3, 1.0), 0.9) } else { (j.head - c, 0.55) };
        let n = n.perp(d).unit();
        let side = d.cross(n);
        o.push(add(Ellipsoid(c, v(1.15, 0.5, 1.15), basis(d, n)), 0.3));
        o.push(add(Cone(w, c, 0.66, 0.6), 0.3));
        let fan = cfg.choose(vec![-0.8, -0.27, 0.27, 0.8], vec![-0.8, 0.0, 0.8]);
        for (i, u) in fan.into_iter().enumerate() {
            // the forefinger beckons most
            let curl = if s < 0.0 { curl * (1.0 - 0.2 * i as f64) } else { curl };
            let a = c + side * u + d * 0.6;
            let b = a + (d + side * (0.25 * u)) * 1.3 + n * (0.5 * curl);
            o.push(add(curve(&[a, b, b + d * (1.1 * (1.0 - 0.7 * curl)) + n * (1.3 * curl)], &[0.42_f64.max(cfg.r_feature(0.4)), cfg.r_feature(0.38), cfg.r_feature(0.3)]), 0.1));
        }
        o.push(add(Ellipsoid(c + d * 1.15 + n * (0.2 * curl), v(1.1, cfg.pick(0.32, 0.5), 0.8), basis(d, n)), 0.12)); // web
        let thumb = if s < 0.0 { 1.0 } else { -1.0 };
        o.push(add(curve(&[c + side * (0.7 * thumb), c + side * (1.35 * thumb) + d * 0.5 + n * 0.3, c + side * (1.3 * thumb) + d * 1.3 + n * 0.8], &[0.45, cfg.r_feature(0.4), cfg.r_feature(0.32)]), 0.15));
        // broad webbed feet
        let (a, f) = (j.ankle[s], j.toe[s]);
        let sole = a - UP * 0.95;
        o.push(add(union![0.5; Sphere(a, 1.0), Cone(a - UP * 0.3, sole + f * 1.6, 0.95, 0.75)], 0.4));
        o.push(add(Ellipsoid(sole + f * 2.3 - UP * 0.1, v(1.5, 1.5, 0.45), rot(0.0, 0.0, f[0].atan2(-f[1]).to_degrees())), 0.15));
        toes(cfg, o, sole + f * 1.6 - UP * 0.05, f, cfg.choose(&[-30.0, -10.0, 10.0, 30.0], &[-26.0, 0.0, 26.0]), 2.1, 0.42, 0.9);
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let j = pose().solve();
    let mut o = vec![ground(crate::bases::base_dims(DIAM).2, 1.1, water(2610, vec![[7.0, 6.0, 4.5]]))];
    let (bare, limbs) = pelted(&j);
    let coat = fur(cfg, &bare, &limbs, cfg.pick(1.1, 1.5), (0.36, 1.7), 2611, |p| {
        (p - j.head).len() > 2.4 && [-1.0, 1.0].iter().all(|&s| (p - j.hand[s]).len() > 1.6 && (p - j.ankle[s]).len() > 1.4)
    });
    o.extend(bare);
    o.extend(coat);
    head(&mut o, cfg, &j);
    hands(&mut o, cfg, &j);
    // the rock it stands on, smaller ones, and a strand of kelp
    o.push(add(boulder(at(0.2, -0.6, 0.6), v(8.0, 5.6, 2.3), rot(0.0, 0.0, -8.0), 2612), 0.2));
    o.push(add(boulder(at(3.6, -0.8, 1.6), v(3.6, 3.4, 1.9), rot(0.0, 0.0, 20.0), 2613), 0.3));
    o.push(add(boulder(at(-6.6, 7.0, 0.3), v(3.4, 2.8, 1.2), rot(0.0, 0.0, 30.0), 2614), 0.2));
    o.push(add(boulder(at(6.8, 7.0, 0.2), v(2.2, 1.8, 1.3), rot(0.0, 0.0, 50.0), 2615), 0.2));
    o.push(add(curve(&[at(-6.0, -5.6, 0.9), at(-3.4, -5.4, 2.4), at(-0.6, -6.0, 1.9), at(2.0, -7.2, 0.7)], &[0.5, 0.62, 0.62, 0.5]), 0.12));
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
    fn face_is_in_view() {
        let j = pose().solve();
        let l = Local(j.head, j.rh, j.hs);
        let points = [("right eye", l.p(-0.95, -2.25, 0.75)), ("nose", l.p(0.0, -3.3, 0.1)), ("beckoning hand", j.hand[-1.0] + v(-0.25, -0.91, 0.34) * 4.0)];
        assert_seen(parts, v(-0.25, -0.91, 0.34), &points);
    }
}
