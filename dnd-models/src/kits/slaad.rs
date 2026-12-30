//! The slaadi (#1078; no Python original): toads that stand upright, on the joints of `pose`. Trunk and limbs, the wide head with its
//! teeth, clawed hands and feet, warts, the drifting ground of Limbo, and the four-sided die that decides what chaos does.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{curve, Local};
use crate::kits::legends::{eye, toes};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::pose::{self, Joints};
use crate::kits::sculpt;
use crate::kits::true_dragon::claw;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::Cfg;

/// How a slaad is built: thickness of the limbs, of the chest, and the size of the paunch; 1, 1, 1 for the common red one.
pub struct Build {
    pub limbs: f64,
    pub chest: f64,
    pub paunch: f64,
}

/// Trunk with a humped back and a paunch, arms and legs without hands and feet.
pub fn body(j: &Joints, b: &Build) -> Vec<Op> {
    let s = j.s;
    let (p, c) = (Local(j.pelvis, j.rp, s), Local(j.chest, j.rc, s));
    let mut o = pose::torso(j, 0.6 * b.paunch, b.chest);
    o.push(add(p.ell([0.0, -0.5, 1.9], [2.6 + 0.9 * b.paunch, 1.9 + b.paunch, 2.4 + 0.6 * b.paunch]), 0.8 * s));
    o.push(add(c.ell([0.0, 0.9, 1.7], [3.7 * b.chest, 2.1 * b.chest, 2.4]), 0.9 * s));
    // the neck is as wide as the head
    let l = Local(j.head, j.rh, j.hs);
    o.push(add(Cone(c.p(0.0, 0.3, 2.2), l.p(0.0, 0.6, -0.3), 2.1 * s, 1.75 * j.hs), 0.8 * s));
    for sx in [-1.0, 1.0] {
        o.extend(pose::arm(j, sx, 1.08 * b.limbs, true));
        o.extend(pose::leg(j, sx, 1.12 * b.limbs));
        // thigh of a frog
        o.push(add(Ellipsoid(j.hip[sx].lerp(j.knee[sx], 0.5), v(1.9, 1.9, 4.0) * (s * b.limbs), crate::geom::basis(j.knee[sx] - j.hip[sx], UP)), 0.7 * s));
    }
    o
}

/// What a head looks like. open: how far the jaw drops, in degrees; 0 leaves a closed mouth. look: where the eyes point, in the frame of
/// the head. teeth: how long they are.
pub struct Look {
    pub open: f64,
    pub look: [f64; 3],
    pub teeth: f64,
}

/// Frame of the lower jaw.
pub fn jaw(l: &Local, open: f64) -> Local {
    Local(l.p(0.0, 0.9, -0.7), l.r * rot(open, 0.0, 0.0), l.s)
}

/// Head of a toad in the frame l, 5.4 units wide, the snout toward -y: raised eyes with level pupils, a mouth from ear to ear.
pub fn head(cfg: &Cfg, l: &Local, k: &Look) -> Vec<Op> {
    let s = l.s;
    let j = jaw(l, k.open);
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.2], [2.6, 2.4, 1.75]), 0.4 * s),
        add(l.ell([0.0, -1.3, -0.3], [2.6, 1.9, 1.15]), 0.5 * s),
        add(j.ell([0.0, -1.9, -0.5], [2.45, 2.3, 0.75]), 0.25 * s),
        add(j.ell([0.0, -0.4, -0.5], [2.3, 1.5, 0.9]), 0.4 * s),
    ];
    let r = |x: f64| cfg.r_feature(x * s) / s;
    if k.open > 4.0 {
        let m = jaw(l, 0.5 * k.open);
        o.push(sub(m.ell([0.0, -2.3, -0.2], [2.15, 2.25, 0.12 + 0.024 * k.open]), 0.12 * s));
        o.push(add(j.tube(&[[0.0, -0.3, -0.15], [0.1, -2.0, 0.2], [0.3, -3.6, 0.15]], &[0.75 * s, 0.65 * s, 0.5 * s]), 0.12 * s));
        // rows of teeth, the outer ones longer
        let n = cfg.choose(9, 5);
        for (i, a) in linspace(-68.0, 68.0, n).enumerate() {
            let (sn, cs) = f64::to_radians(a).sin_cos();
            let long = k.teeth * if i % 2 == 1 { 1.25 } else { 0.85 };
            o.push(add(l.cone([2.05 * sn, -1.3 - 1.5 * cs, -0.7], [2.05 * sn, -1.35 - 1.55 * cs, -1.0 - 0.6 * long], r(0.26), cfg.tip(0.12 * s) / s), 0.04 * s));
            let b = f64::to_radians(0.92 * a + 5.0).sin_cos();
            o.push(add(j.cone([1.9 * b.0, -1.9 - 1.8 * b.1, -0.25], [1.9 * b.0, -1.95 - 1.8 * b.1, 0.1 + 0.5 * long], r(0.25), cfg.tip(0.12 * s) / s), 0.04 * s));
        }
    } else {
        let line: Vec<[f64; 3]> = linspace(-80.0, 80.0, 13).map(|a| { let (sn, cs) = f64::to_radians(a).sin_cos(); [2.5 * sn, -1.35 - 1.95 * cs, -0.85 + 0.35 * sn * sn] }).collect();
        o.push(sub(l.tube(&line, &[cfg.pick(0.2, 0.3)]), 0.12));
        // fangs that do not fit in
        for x in [-1.45, -0.7, 0.7, 1.45f64] {
            let y = -1.45 - 1.8 * (1.0 - (x / 2.5) * (x / 2.5)).sqrt();
            o.push(add(l.cone([x, y + 0.15, -1.0], [x, y, -0.45 + 0.45 * k.teeth], r(0.27), cfg.tip(0.12 * s) / s), 0.05 * s));
        }
    }
    for x in [-1.0, 1.0] {
        o.push(add(l.ell([x * 1.6, -0.7, 1.35], [1.0, 1.05, 0.95]), 0.3 * s));
        o.extend(eye(cfg, l, [x * 1.72, -0.95, 1.62], 0.84, [x * k.look[0].abs().max(0.55) * 0.6 + k.look[0] * 0.5, k.look[1], k.look[2]], [0.62, 0.22]));
        // lid, heavy
        o.push(add(l.ell_r([x * 1.68, -0.8, 2.12], [0.98, 1.0, 0.5], rot(10.0, x * 12.0, 0.0)), 0.1 * s));
        o.push(sub(l.sphere([x * 0.55, -3.0, 0.25], cfg.pick(0.17, 0.24)), 0.06 * s));
        // eardrum
        o.push(add(l.ell([x * 2.4, 0.45, 0.2], [0.35, 0.75, 0.7]), 0.12 * s));
    }
    o
}

/// Blown-up vocal sac under the jaw: center in the frame of the head, radius in its units.
pub fn sac(l: &Local, q: [f64; 3], r: f64) -> Vec<Op> {
    let mut o = vec![add(l.ell(q, [1.08 * r, r, 0.98 * r]), 0.35 * l.s)];
    // creases where the skin is folded when it is empty
    for a in [-54.0, -27.0, 0.0, 27.0, 54.0] {
        let line: Vec<[f64; 3]> = linspace(-50.0, 20.0, 7)
            .map(|b| {
                let ((sa, ca), (sb, cb)) = (f64::to_radians(a).sin_cos(), f64::to_radians(b).sin_cos());
                [q[0] + 1.1 * r * sa * cb, q[1] - 1.02 * r * ca * cb, q[2] + r * sb]
            })
            .collect();
        o.push(sub(l.tube(&line, &[0.1 * l.s, 0.18 * l.s, 0.1 * l.s]), 0.25 * l.s));
    }
    o
}

/// Hand with three fingers and a thumb: the palm at c, the fingers toward `fwd`, bent by `bend` (0 straight, 1 half closed) toward `palm`.
/// claws: their length.
#[allow(clippy::too_many_arguments)]
pub fn hand(cfg: &Cfg, c: V3, fwd: V3, palm: V3, thumb: f64, s: f64, bend: f64, claws: f64) -> Vec<Op> {
    let f = fwd.unit();
    let p = palm.perp(f).unit();
    let side = f.cross(p) * thumb;
    let mut o = vec![add(Ellipsoid(c, v(1.25, 0.72, 1.25) * s, M3([p.cross(f), p, f])), 0.35 * s)];
    let r = cfg.r_haft(0.42 * s);
    for (x, len) in [(-0.8, 0.9), (0.0, 1.05), (0.8, 0.95)] {
        let d = (f + side * (0.26 * x)).unit();
        let a = c + side * (x * s) + f * (0.6 * s);
        let m = a + (d + p * (0.35 * bend)).unit() * (1.25 * len * s);
        let e = (d + p * (1.5 * bend)).unit();
        let t = m + e * (1.1 * len * s);
        o.push(add(limb(&[a, m, t], &[1.15 * r, r, 0.95 * r], 5), 0.15 * s));
        if claws > 0.0 {
            o.extend(claw(cfg, t, e, (p + e * 0.2).unit(), claws, 0.85 * r));
        }
    }
    let a = c + side * (0.8 * s) - f * (0.2 * s);
    let t = a + (side * 0.8 + f * 0.6 + p * (0.4 + 0.5 * bend)).unit() * (1.5 * s);
    o.push(add(Cone(a, t, 1.15 * r, r), 0.2 * s));
    if claws > 0.0 {
        o.extend(claw(cfg, t, (t - a).unit(), p, 0.75 * claws, 0.85 * r));
    }
    o
}

/// Broad foot with three webbed toes on ground at the height z; a: ankle.
pub fn foot(cfg: &Cfg, a: V3, fwd: V3, z: f64, s: f64, claws: f64) -> Vec<Op> {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let side = f.cross(UP);
    let ball = (a + f * (1.2 * s)).with_z(z + 0.55 * s);
    let mut o = vec![
        add(Cone(a, ball, 0.95 * s, 0.75 * s), 0.35 * s),
        add(Cone(a, (a - f * (0.7 * s)).with_z(z + 0.5 * s), 0.85 * s, 0.6 * s), 0.3 * s),
        add(Ellipsoid(ball + f * (1.1 * s) - UP * (0.22 * s), v(1.7 * s, 1.75 * s, 0.38 * s), M3([side, f, UP])), 0.25 * s),
    ];
    toes(cfg, &mut o, ball, f, &[-36.0, 0.0, 36.0], 3.1 * s, 0.5 * s, claws);
    o
}

/// Warts on an ellipsoid (center, radii, frame); `keep` leaves out places. size: smallest and largest radius.
pub fn warts(cfg: &Cfg, (c, r, m): (V3, V3, M3), n: usize, size: [f64; 2], seed: u64, keep: impl Fn(V3) -> bool) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let mut o = Vec::new();
    for i in 0..cfg.choose(n, n / 2) {
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / cfg.choose(n, n / 2) as f64;
        let (a, q) = (2.39996 * i as f64 + rng.uniform(-0.3, 0.3), (1.0 - z * z).sqrt());
        let p = c + m * v(r[0] * q * a.cos(), r[1] * q * a.sin(), r[2] * z);
        let w = rng.uniform(size[0], size[1]);
        if keep(p) {
            o.push(add(Sphere(p, w), 0.3 * w));
        }
    }
    o
}

/// Warts on the hump of the back and the shoulders.
pub fn back_warts(cfg: &Cfg, j: &Joints, b: &Build, n: usize, seed: u64) -> Vec<Op> {
    let c = Local(j.chest, j.rc, j.s);
    let e = v(3.75 * b.chest, 2.2 * b.chest, 2.45) * j.s;
    let back = c.dir(0.0, 1.0, 0.35);
    let m = c.p(0.0, 0.9, 1.7);
    warts(cfg, (m, e, j.rc), n, [0.3 * j.s, 0.58 * j.s], seed, move |p| (p - m).dot(back) > 0.0)
}

/// Pair of long blades from the back of a hand (see `hand`), l long.
pub fn hand_blades(cfg: &Cfg, c: V3, fwd: V3, palm: V3, s: f64, l: f64) -> Vec<Op> {
    let f = fwd.unit();
    let p = palm.perp(f).unit();
    let side = f.cross(p);
    let t = cfg.pick(0.8, 1.1);
    [-0.62, 0.62]
        .iter()
        .flat_map(|x| {
            let a = c - p * (0.45 * s) + side * (x * s) - f * (0.5 * s);
            let m = a + (f - p * 0.12).unit() * (0.62 * l);
            let e = m + (f + p * 0.16).unit() * (0.38 * l);
            [add(FlatCone::new(a, m, 0.62 * s, 0.6 * s, t, p).rounded(0.3 * t), 0.15), add(FlatCone::new(m, e, 0.6 * s, cfg.r_feature(0.2), t, p).rounded(0.3 * t), 0.05)]
        })
        .collect()
}

/// Four-sided die with worn edges: center, distance from the center to a corner, frame. One corner points to +z.
pub fn die(c: V3, r: f64, m: M3) -> Op {
    let k = 1.0 / 3.0;
    let q = (8.0f64 / 9.0).sqrt();
    // the outward normals are opposite the corners
    let n = [v(0.0, 0.0, -1.0), v(-q, 0.0, k), v(0.5 * q, -0.866 * q, k), v(0.5 * q, 0.866 * q, k)].map(|n| m * n);
    let f = move |p: V3| n.iter().map(|n| (p - c).dot(*n) - k * r).reduce(|a, b| smax(a, b, 0.12 * r)).unwrap_or(1.0);
    add(Func(f, c - V3::splat(1.05 * r), c + V3::splat(1.05 * r)), 0.05)
}

/// Ground of Limbo over a base of this diameter: plates of matter that has just been put together, each at its own height, up to `max`.
pub fn limbo(cfg: &Cfg, diam: f64, max: f64, seed: u64) -> Op {
    let (_, top, r_top) = crate::bases::base_dims(diam);
    let mut rng = Rng::new(seed);
    let n = (0.055 * diam * diam) as usize;
    let cells: Vec<[f64; 3]> = (0..n)
        .map(|i| {
            let (a, q) = (2.39996 * i as f64, 0.5 * diam * ((i as f64 + 0.5) / n as f64).sqrt());
            [q * a.cos() + rng.uniform(-0.8, 0.8), q * a.sin() + rng.uniform(-0.8, 0.8), rng.uniform(0.35, 1.0) * max]
        })
        .collect();
    let grit = Noise3::new(0.7, seed);
    let fine = cfg.pick(0.06, 0.03);
    sculpt::ground(top, r_top, max + 0.1, move |x, y| {
        // the nearest two cells: the gap between them is a joint
        let (mut a, mut b) = ([1e9, 0.0], 1e9);
        for c in &cells {
            let d = (x - c[0]).hypot(y - c[1]);
            if d < a[0] {
                (a, b) = ([d, c[2]], a[0]);
            } else if d < b {
                b = d;
            }
        }
        let joint = ((b - a[0]) / 0.7).min(1.0);
        (0.1 + (a[1] - 0.1) * joint + fine * grit.at(v(x, y, 0.0))).clamp(0.05, max)
    })
}

/// Lump of rock that drifts, joined to the ground by a trail of matter that is not there yet or no longer.
pub fn drifting(cfg: &Cfg, root: V3, c: V3, r: f64, seed: u64) -> Vec<Op> {
    let m = rot(17.0 * (seed % 7) as f64, 23.0, 41.0 * (seed % 5) as f64);
    let bow = (c - root).cross(UP).unit() * (0.16 * (c - root).len());
    let mut o = vec![
        add(crate::kits::folk::boulder(c, v(1.15, 0.9, 0.85) * r, m, seed), 0.15),
        add(curve(&[root, root.lerp(c, 0.5) + bow, c], &[0.75 * r, cfg.r_haft(0.4 * r), 0.55 * r]), 0.3),
    ];
    for (t, k) in [(0.3, 0.42), (0.62, 0.36)] {
        let q = root.lerp(c, t) + bow * (4.0 * t * (1.0 - t));
        o.push(add(crate::kits::folk::boulder(q, V3::splat(k * r + 0.25), m, seed + 1), 0.1));
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sdf::Prim;

    #[test]
    fn die_has_its_corners_where_the_name_says() {
        let d = die(V3::default(), 1.0, M3::ID).prim;
        let q = (8.0f64 / 9.0).sqrt();
        for n in [v(0.0, 0.0, 1.0), v(q, 0.0, -1.0 / 3.0)] {
            assert!(d.at(n * 0.75) < 0.0 && d.at(n * 1.05) > 0.0);
        }
        assert!(d.at(v(0.0, 0.0, -0.4)) > 0.0);
    }

    #[test]
    fn head_and_hands_hang_together() {
        for fdm in [false, true] {
            let cfg = Cfg { fdm, ..Cfg::default() };
            let l = Local(V3::default(), M3::ID, 1.2);
            for open in [0.0, 30.0] {
                let o = head(&cfg, &l, &Look { open, look: [0.0, -1.0, 0.0], teeth: 1.0 });
                assert!(crate::kits::gith::loose_parts(&o).is_empty(), "fdm {fdm}, jaw {open}: {:?}", crate::kits::gith::loose_parts(&o));
            }
            let mut o = hand(&cfg, V3::default(), UP, v(0.0, -1.0, 0.0), 1.0, 1.0, 0.6, 1.6);
            o.extend(hand_blades(&cfg, V3::default(), UP, v(0.0, -1.0, 0.0), 1.0, 8.0));
            o.extend(foot(&cfg, v(0.0, 0.0, -4.0), v(0.0, -1.0, 0.0), -5.2, 1.0, 1.2));
            o.push(add(Cone(v(0.0, 0.0, -4.0), V3::default(), 0.8, 0.8), 0.1));
            assert!(crate::kits::gith::loose_parts(&o).is_empty(), "fdm {fdm}");
        }
    }
}
