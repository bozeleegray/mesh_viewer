//! Barnacle Goose Tree (#2736), on the 50 mm Large base: medieval Ireland knew that barnacle geese grow in shells on driftwood and
//! on trees by the sea. Churchmen therefore ate them in Lent, as they were not born of flesh (Gerald of Wales, about 1188).
//! This monk came to pick his dinner, napkin tucked in, plate and fork in hand. The dinner on the plate has a word with him, another
//! goose pulls at his cord, and the ones on the tree look on. One hangs head first in its shell with its feet out, one swims off with
//! half a shell on its head, and at the top of the tree the first of the year spreads its wings.
//! The monk stands in front on the right (x < 0) and turns toward the plate at x > 0; the tree stands behind him on the left.
use crate::geom::{basis, rot, tangents, v, M3, UP, V3};
use crate::kits::cult::{hem, robe, sleeve};
use crate::kits::dragon_lairs::{barnacle, surf};
use crate::kits::folk::{curve, face, grip, shoe, Mouth};
use crate::kits::goose;
use crate::kits::legends::{blades, floor, on, soil};
use crate::kits::person::open_hand;
use crate::kits::place::{facing, Local, Union};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::prims::{Inter, Plane};
use crate::kits::sculpt::{boulder, disc, finish, lerp, spline, step, vine};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 50.0;
const SEED: u64 = 2736;

/// The way the monk's front looks, in degrees about z from -y toward +x.
const YAW: f64 = 40.0;
/// The monk's size: 1 is 28 mm.
const MONK: f64 = 0.95;
const FEET: [V3; 2] = [on(-6.6, -5.6, 1.9), on(-3.0, -3.0, 1.9)];
/// The hand with the fork, the way the fork points, and the hand under the plate.
const FORK: V3 = on(-10.8, -10.2, 21.6);
const FORK_UP: V3 = v(-0.25, -0.2, 0.95);
const PALM: V3 = on(1.4, -7.4, 15.2);
/// Middle of the plate's upper side, and its radius.
const PLATE: V3 = on(2.4, -8.0, 16.6);
const PLATE_R: f64 = 3.7;

/// Center line of the trunk and its radii, foot to top. It ends in a stump that carries a goose.
const TRUNK: [V3; 5] = [on(8.5, 8.0, -0.6), on(7.2, 8.6, 8.0), on(8.2, 7.5, 16.0), on(5.5, 6.5, 24.0), on(4.2, 4.9, 30.6)];
const THICK: [f64; 5] = [4.0, 3.0, 2.5, 2.1, 1.8];
const STUMP: V3 = on(3.9, 4.4, 32.2);
/// The boughs: center lines, and the radii at both ends.
const BOUGHS: [([V3; 4], [f64; 2]); 4] = [
    ([on(7.6, 7.6, 17.5), on(12.0, 4.0, 22.5), on(16.0, 0.5, 23.6), on(18.4, -3.4, 22.2)], [1.5, 0.75]),
    ([on(6.4, 7.0, 21.0), on(0.0, 6.5, 27.0), on(-8.5, 4.6, 30.0), on(-16.4, -0.8, 27.4)], [1.6, 0.75]),
    ([on(5.2, 6.2, 25.0), on(8.0, 2.0, 29.0), on(10.4, -3.0, 30.4), on(11.2, -7.0, 29.4)], [1.3, 0.75]),
    ([on(7.0, 7.3, 21.5), on(10.4, 9.4, 26.0), on(13.0, 10.6, 29.6), on(14.8, 11.0, 31.6)], [1.3, 0.72]),
];

#[derive(Clone, Copy, PartialEq)]
enum Fruit {
    /// Not ripe: the shell is shut.
    Shut,
    /// The head is out and looks at the monk.
    Head,
    /// The feet are out and paddle.
    Feet,
}

/// Shells on the tree: point on a bough that carries it, length of the stalk, size, what it does.
const FRUITS: [(V3, f64, f64, Fruit); 7] = [
    (on(18.2, -3.1, 22.3), 2.4, 1.0, Fruit::Head),
    (on(12.0, 4.0, 22.5), 2.0, 0.85, Fruit::Shut),
    (on(-16.2, -0.7, 27.5), 2.6, 1.0, Fruit::Head),
    (on(-8.5, 4.6, 30.0), 2.4, 1.05, Fruit::Feet),
    (on(0.0, 6.5, 27.0), 1.8, 0.8, Fruit::Shut),
    (on(11.1, -6.6, 29.5), 2.2, 1.0, Fruit::Head),
    (on(14.6, 11.0, 31.4), 2.2, 0.95, Fruit::Feet),
];

/// Top of the highest feather above the base top.
const TOP: f64 = 44.1;

fn joints() -> Joints {
    let turn = |p: V3| rot(0.0, 0.0, YAW) * p;
    Pose {
        scale: MONK,
        pelvis: on(-4.7, -4.1, 14.4),
        pelvis_rot: v(0.0, 0.0, YAW),
        // he leans back, away from the bill
        chest_rot: v(-7.0, 0.0, 6.0),
        head_rot: v(-4.0, 0.0, 6.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(FORK, PALM),
        elbow_pole: Sides(turn(v(-0.7, 0.3, -0.9)), turn(v(0.6, 0.3, -0.9))),
        toe: Sides(turn(v(-0.35, -1.0, 0.0)), turn(v(0.35, -1.0, 0.0))),
        ..Pose::default()
    }
    .solve()
}

/// The robe with its cord pulled askew, the napkin, the cowl, shoes, sleeves and hands.
fn monk(o: &mut Vec<Op>, j: &Joints, cfg: &Cfg) {
    let gown = || robe(j, on(0.0, 0.0, 0.7)[2], YAW, [5.0, 4.6], 9.0);
    o.extend(pose::torso(j, 1.6, 1.0));
    for s in [-1.0, 1.0] {
        o.push(add(Cone(j.knee[s], j.ankle[s], 1.1, 0.95), 0.2));
        o.extend(shoe(j.ankle[s], j.toe[s], 1.0));
    }
    let g = gown();
    o.push(hem(cfg, &g));
    for z in [2.1, 1.35] {
        o.push(add(g.band(-180.0, 180.0, z, 0.12, cfg.pick(0.42, 0.52)), 0.08));
    }
    let [knot, bill] = cord(j);
    o.push(add(Sphere(knot, 0.85), 0.1));
    // taut to the bill, its end hangs out on the other side
    let r = cfg.r_haft(0.45);
    o.push(add(Cone(knot, bill, r, r), 0.08));
    let end = bill + v(-0.5, -0.9, -2.0);
    o.push(add(curve(&[bill, bill + v(-0.4, -0.9, -0.4), end], &[r]), 0.08));
    o.push(add(Sphere(end, 0.62), 0.08));
    o.push(add(g, 0.3));

    // napkin: a sheet that follows the robe from the collar to the belly
    let cloth = gown();
    let f = Local::new(j.pelvis, rot(0.0, 0.0, YAW), j.s);
    let half = cfg.pick(0.38, 0.5);
    let sheet = move |p: V3| {
        let q = f.local(p);
        let wave = 0.1 * (2.6 * q[0]).sin();
        let thick = (cloth.at(p) - 0.2 - wave).abs() - half;
        let wide = q[0].abs() - (2.45 - 0.13 * (q[2] - 4.0));
        0.8 * thick.max(wide).max(q[2] - 8.6).max(3.5 - q[2]).max(q[1])
    };
    let reach = V3::splat(5.0);
    let mid = f.p(0.0, -2.0, 6.0);
    o.push(add(Func(sheet, mid - reach, mid + reach), 0.06));

    // cowl: a roll round the neck and the hood on the back
    o.push(add(Ring(j.neck - UP * 0.35, (j.rc * UP).unit(), 1.75 * j.s, 0.72), 0.25));
    let back = Local::new(j.chest, j.rc, j.s);
    o.push(add(back.ell([0.0, 2.2, 2.2], [2.1, 1.2, 2.0]), 0.5));
    o.push(sub(back.ell([0.0, 2.3, 4.2], [1.15, 0.6, 0.9]), 0.2));

    for s in [-1.0, 1.0] {
        o.extend(sleeve(cfg, j, s, 0.72));
    }
    fork(o, j, cfg);
    plate(o, j, cfg);
    head(o, j, cfg);
}

/// The knot of the cord at the monk's right side, and the point where the goose holds it.
fn cord(j: &Joints) -> [V3; 2] {
    let g = robe(j, on(0.0, 0.0, 0.7)[2], YAW, [5.0, 4.6], 9.0);
    [g.on(-112.0, 1.7, 0.4).0, puller().1]
}

/// The big fork with two tines.
fn fork(o: &mut Vec<Op>, j: &Joints, cfg: &Cfg) {
    let (c, d) = (j.hand[-1.0], FORK_UP.unit());
    let r = cfg.r_haft(0.46);
    let front = rot(0.0, 0.0, YAW) * v(0.0, -1.0, 0.0);
    o.extend(grip(cfg, c, d, front, r, MONK, 1.0));
    o.push(add(Cone(c - d * 2.8, c + d * 4.0, r, r), 0.06));
    o.push(add(Sphere(c - d * 2.9, 0.66), 0.06));
    // the tines stand side by side as seen from the front
    let side = v(1.0, 0.2, 0.0).perp(d).unit();
    for s in [-1.0, 1.0] {
        let q = |x: f64, z: f64| c + side * (x * s) + d * z;
        o.push(add(curve(&[q(0.0, 3.8), q(0.95, 4.5), q(1.05, 6.0), q(0.95, 8.2)], &[r, r, cfg.pick(0.42, 0.5), cfg.pick(0.34, 0.5)]), 0.08));
    }
}

/// The plate on the spread hand.
fn plate(o: &mut Vec<Op>, j: &Joints, cfg: &Cfg) {
    let h = j.hand[1.0];
    let out = (h - j.elbow[1.0]).with_z(0.0);
    o.extend(open_hand(cfg, h, out, UP, MONK, 0.1, 0.5, true));
    // foot of the plate, on the palm
    o.push(add(Cone(h, PLATE - UP * 0.5, 0.8, 1.5), 0.15));
    o.push(add(disc(PLATE - UP * 0.95, PLATE, 2.5, PLATE_R, 0.12), 0.08));
    o.push(add(Ring(PLATE, UP, PLATE_R - 0.25, cfg.pick(0.36, 0.5)), 0.06));
}

/// Round face with raised brows, and the tonsure: a crown of hair round a bald top.
fn head(o: &mut Vec<Op>, j: &Joints, cfg: &Cfg) {
    let l = Local::new(j.head, j.rh, j.hs);
    o.extend(face(cfg, &l, Mouth::Purse, (0.16, -0.06), (0.35, 0.36), 0.0));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([1.0 * s, -1.25, -1.0], [0.75, 0.75, 0.7]), 0.35)); // cheeks
        let r = cfg.pick(0.22, 0.32);
        o.push(add(l.vine(&[[0.3 * s, -2.02, 0.75], [0.8 * s, -1.92, 1.08], [1.35 * s, -1.55, 0.85]], &[r, 1.2 * r, r]), 0.06));
    }
    o.push(add(l.ell([0.0, -1.2, -2.35], [1.05, 0.8, 0.5]), 0.35)); // second chin
    let mut g = Rng::new(SEED + 1);
    let n = cfg.choose(18, 11);
    for i in 0..n {
        let a = TAU * i as f64 / n as f64;
        let (s, c) = a.sin_cos(); // 0 is the forehead
        let fringe = c > 0.35;
        let (z, long) = if fringe { (1.5, 0.5) } else { (1.0, 1.25) };
        let q = |k: f64, z: f64| {
            let w = (1.0 - ((z - 0.35) / 2.05f64).powi(2)).max(0.1).sqrt() * k;
            [1.85 * w * s, 0.1 - 2.05 * w * c, z]
        };
        let r = cfg.pick(0.38, 0.5);
        let e = z - long * g.uniform(0.9, 1.15);
        o.push(add(l.vine(&[q(0.93, z + 0.2), q(1.06, 0.5 * (z + e)), q(1.05, e)], &[r, 1.15 * r, 0.8 * r]), 0.1));
    }
}

/// A goose: `k` places its trunk, the neck runs through these points of k, the head looks along `look`. Returns the head's frame.
fn bird(o: &mut Vec<Op>, cfg: &Cfg, k: &Local, neck: &[[f64; 3]], look: V3, gape: f64, folded: bool) -> Local {
    o.extend(goose::trunk(cfg, k));
    let top = neck[neck.len() - 1];
    o.push(add(k.vine(neck, &[1.05, 0.8, 0.68, 0.64]), 0.3));
    let h = Local::new(k.p(top[0], top[1], top[2]) + look.unit() * (0.3 * k.s), facing(look, UP), k.s);
    o.extend(goose::head(cfg, &h, gape));
    if folded {
        for s in [-1.0, 1.0] {
            o.push(add(k.ell_r([1.35 * s, 0.5, 3.75], [0.72, 2.45, 1.2], rot(9.0, 0.0, -5.0 * s)), 0.1));
            // the long feathers cross over the tail
            o.push(add(k.cone([1.35 * s, 1.6, 4.0], [0.3 * s, 3.9, 4.35], 0.62, cfg.pick(0.38, 0.5)), 0.1));
            // rows of feathers with dark edges
            let w = cfg.pick(0.17, 0.26);
            for (y, z) in [(-0.5, 0.0), (0.6, 0.12), (1.6, 0.25)] {
                o.push(sub(k.vine(&[[1.75 * s, y, 4.7 + z], [2.1 * s, y + 0.55, 3.9 + z], [1.9 * s, y + 0.3, 3.0 + z]], &[w]), 0.05));
            }
        }
    }
    h
}

/// The goose that stands on the plate and faces the monk: its frame, and where it looks.
fn dinner(j: &Joints) -> (Local, V3) {
    let to = (j.head - PLATE).with_z(0.0).unit();
    let k = Local::new(PLATE - to * 0.3 - UP * 0.05, facing(to, UP), 0.9);
    let nose = j.on_head(v(0.0, -2.4, -0.6));
    (k, nose - k.p(0.0, -2.2, 8.6))
}

/// The goose that pulls the cord: its frame, and the point between the halves of its bill.
fn puller() -> (Local, V3) {
    let k = Local::new(on(-18.2, -7.0, 0.55), rot(0.0, 0.0, 84.0), 1.0);
    let bill = k.p(0.0, -5.0, 7.4) + pull(&k) * 1.75 - UP * 0.1;
    (k, bill)
}

fn pull(k: &Local) -> V3 {
    k.dir(0.0, -1.0, 0.12)
}

fn geese(o: &mut Vec<Op>, j: &Joints, cfg: &Cfg) {
    // on the plate, neck drawn back in a curve, bill open at the monk's nose
    let (k, look) = dinner(j);
    bird(o, cfg, &k, &[[0.0, -1.7, 4.2], [0.0, -2.5, 5.8], [0.0, -1.7, 7.3], [0.0, -2.2, 8.6]], look, 30.0, true);

    // at the cord, neck stretched
    let (k, _) = puller();
    bird(o, cfg, &k, &[[0.0, -1.7, 4.2], [0.0, -3.0, 5.6], [0.0, -4.1, 6.7], [0.0, -4.9, 7.4]], pull(&k), 14.0, true);

    // swims off, its feet under the water, half the shell still on its head
    let k = Local::new(on(12.0, -13.4, -1.9), rot(0.0, 0.0, -28.0), 1.05);
    let h = bird(o, cfg, &k, &[[0.0, -1.7, 4.2], [0.0, -2.6, 5.6], [0.0, -2.4, 7.2], [0.0, -2.7, 8.5]], k.dir(0.1, -1.0, 0.0), 0.0, true);
    let up = h.dir(0.0, 0.12, 1.0);
    let rim = h.p(0.0, 0.25, 0.35);
    let cap = Local::new(rim, basis(up, h.dir(1.0, 0.0, 0.0)), h.s);
    o.push(add(Inter(cap.ell([0.0; 3], [1.35, 1.35, 1.5]), Plane(rim, -up), 0.08), 0.05));
    for i in 0..cfg.choose(8, 6) {
        // jagged where it broke
        let (s, c) = (TAU * f64::from(i) / f64::from(cfg.choose(8, 6))).sin_cos();
        o.push(add(cap.cone([1.02 * c, 1.02 * s, 0.25], [1.1 * c, 1.1 * s, -0.3], 0.36, cfg.pick(0.27, 0.45)), 0.04));
    }

    // on top of the tree, wings spread
    let k = Local::new(STUMP - UP * 0.05, rot(0.0, 0.0, -8.0), 0.95);
    bird(o, cfg, &k, &[[0.0, -1.7, 4.2], [0.0, -2.5, 5.9], [0.0, -2.3, 7.7], [0.0, -2.8, 9.3]], k.dir(-0.15, -1.0, 0.25), 34.0, false);
    for q in [-1.0, 1.0] {
        o.extend(goose::spread_wing(cfg, &k, q));
    }
}

/// One shell on its stalk: `hang` is a point in the bough, `to` what the goose in it looks at.
fn fruit(o: &mut Vec<Op>, cfg: &Cfg, hang: V3, len: f64, s: f64, kind: Fruit, to: V3) {
    let top = hang - UP * len;
    let wrinkles = |p: V3| 0.07 * (5.2 * p[2]).sin();
    let bow = v(0.35, -0.3, 0.0);
    o.push(add(Displace(vine(&[hang, hang.lerp(top, 0.5) + bow, top - UP * (0.9 * s)], &[0.95, 0.8, 0.95]), wrinkles, 0.07), 0.25));

    // x of the shell is its edge that opens, toward `to`; its flat sides face +y and -y
    let d = to - top;
    let l = Local::new(top - UP * (2.5 * s), rot(0.0, 0.0, d[1].atan2(d[0]).to_degrees()), s);
    let mut parts: Vec<Box<dyn Prim>> = vec![Box::new(l.ell([0.0; 3], [2.0, 1.3, 2.8]))];
    if kind == Fruit::Shut {
        parts.push(Box::new(l.cone([0.1, 0.0, -1.2], [0.5, 0.0, -3.5], 1.05, 0.42)));
    } else {
        // the two halves stand apart below
        for y in [-1.0, 1.0] {
            parts.push(Box::new(l.cone([0.1, 0.35 * y, -1.2], [0.4, 1.15 * y, -3.5], 0.9, 0.42)));
        }
    }
    let apex = l.p(-0.6, 0.0, 3.4);
    let (amp, lines) = (cfg.pick(0.07, 0.04), 5.0 / s);
    o.push(add(Displace(Union(parts, 0.4 * s), move |p: V3| amp * (lines * (p - apex).len()).sin(), amp), 0.1));
    // joints between the plates
    let w = cfg.pick(0.19, 0.27);
    for y in [-1.0, 1.0] {
        let q = |x: f64, z: f64| [x, y * 1.3 * (1.0 - (x / 2.0).powi(2) - (z / 2.8).powi(2)).max(0.0).sqrt(), z];
        o.push(sub(l.vine(&[q(-0.9, 2.3), q(-1.25, 0.6), q(-1.0, -1.3)], &[w]), 0.06));
        o.push(sub(l.vine(&[q(-1.1, -0.4), q(0.1, -0.2), q(1.6, 0.8)], &[w]), 0.06));
    }
    match kind {
        Fruit::Shut => o.push(sub(l.vine(&[[1.7, 0.0, 1.6], [2.02, 0.0, 0.0], [1.5, 0.0, -2.0]], &[w]), 0.06)),
        Fruit::Head => {
            let neck = [[0.2, 0.0, -1.6], [0.5, 0.0, -3.6], [1.6, 0.0, -4.9], [2.7, 0.0, -4.5]];
            o.push(add(l.vine(&neck, &[0.85, 0.72, 0.66, 0.64]), 0.12));
            let c = l.p(2.9, 0.0, -4.4);
            o.extend(goose::head(cfg, &Local::new(c, facing(to - c, UP), 0.95), 0.0));
        }
        Fruit::Feet => {
            let r = cfg.r_haft(0.48) / s;
            o.push(add(l.ell([0.2, 0.0, -2.6], [1.0, 0.85, 1.0]), 0.1)); // its rump
            for (y, kick) in [(-0.5, 1.5), (0.5, -0.9)] {
                let foot = [0.2 + kick, 1.1 * y, -5.3];
                o.push(add(l.cone([0.2, y, -2.8], foot, r + 0.1, r), 0.12));
                for a in [-0.5, 0.0, 0.5] {
                    o.push(add(l.cone(foot, [foot[0] + 1.15, foot[1] + a, foot[2] - 0.45], 0.36, cfg.pick(0.32, 0.5)), 0.12));
                }
            }
        }
    }
}

/// The driftwood tree: a leaning trunk with furrowed bark, roots, four boughs, leaves, barnacles, weed; and its fruit.
fn tree(o: &mut Vec<Op>, j: &Joints, cfg: &Cfg) {
    let furrows = Noise3::new(0.95, SEED + 2);
    let amp = cfg.pick(0.24, 0.18);
    let bark = std::sync::Arc::new(move |p: V3| amp * furrows.at(v(p[0], p[1], 0.22 * p[2])));
    let mut wood = |line: &[V3], r: &[f64], k: f64| {
        let bark = bark.clone();
        o.push(add(Displace(vine(line, r), move |p: V3| bark(p), amp), k));
    };
    wood(&TRUNK, &THICK, 0.0);
    for (line, r) in &BOUGHS {
        wood(line, r, 0.7);
    }
    let foot = TRUNK[0];
    for (x, y, r) in [(-5.4, -2.2, 1.5), (-1.0, -6.2, 1.6), (5.2, -4.6, 1.4), (6.6, 2.0, 1.3), (-4.4, 4.6, 1.3), (1.4, 6.0, 1.3)] {
        let e = foot + v(x, y, 0.7);
        wood(&[foot + v(0.25 * x, 0.25 * y, 3.6), foot + v(0.65 * x, 0.65 * y, 1.6), e], &[1.6, r, 0.7], 0.6);
    }
    // the stump at the top, with the rings of the wood
    let a = TRUNK[4] - UP * 0.6;
    o.push(add(disc(a, STUMP, 1.9, 2.0, 0.15), 0.2));
    // a knot hole
    o.push(sub(Ellipsoid(on(7.0, 5.9, 11.6), v(0.85, 1.0, 1.3), M3::ID), 0.3));
    o.push(add(Ring(on(7.1, 5.55, 11.6), v(0.1, 1.0, -0.05).unit(), 1.15, 0.45), 0.3));

    // leaves on the boughs, away from the shells
    let mut g = Rng::new(SEED + 3);
    for (line, r) in &BOUGHS {
        let p = spline(line, 8);
        let t = tangents(&p);
        for i in (8..p.len()).step_by(cfg.choose(2, 3)) {
            let r = lerp(r[0], r[1], i as f64 / (p.len() - 1) as f64);
            let side = t[i].cross(UP).unit() * if i % 4 < 2 { 1.0 } else { -1.0 };
            let d = (side * g.uniform(0.5, 0.9) + UP * g.uniform(0.5, 0.9) + t[i] * 0.7).unit();
            let half = g.uniform(1.25, 1.6);
            let c = p[i] + d * (0.5 * r + half);
            o.push(add(Ellipsoid(c, v(0.72, cfg.pick(0.36, 0.5), half), basis(d, UP)), 0.1));
        }
    }
    // barnacles on the trunk as high as the spring tide
    let p = spline(&TRUNK, 12);
    let t = tangents(&p);
    for i in 0..cfg.choose(16, 9) {
        let n = 5 + (7 * i) % 15;
        let a = (-150.0 + 21.0 * i as f64 * 7.0 % 200.0).to_radians();
        let d = v(a.cos(), a.sin(), 0.0).perp(t[n]).unit();
        let r = interp_radius(n as f64 / 12.0);
        o.extend(barnacle(p[n] + d * (r - 0.25), d, g.uniform(0.62, 1.0)));
    }
    for (hang, len, s, kind) in FRUITS {
        fruit(o, cfg, hang, len, s, kind, if hang[2] > on(0.0, 0.0, 31.0)[2] { v(14.0, -20.0, 20.0) } else { j.head });
    }
}

/// Radius of the trunk at `t` spans from its foot.
fn interp_radius(t: f64) -> f64 {
    let i = (t as usize).min(THICK.len() - 2);
    lerp(THICK[i], THICK[i + 1], t - i as f64)
}

/// How far (x, y) lies outside the shore, in mm; land is negative.
fn offshore(x: f64, y: f64) -> f64 {
    0.75 * x - 0.66 * y - 12.6 + 0.7 * (0.55 * (x + y)).sin()
}

/// Beach and sea, rocks, foam, grass, and a shell that fell unripe.
fn shore(o: &mut Vec<Op>, cfg: &Cfg) {
    let land = soil(cfg, SEED + 4);
    let sea = crate::kits::legends::water(SEED + 5, vec![[12.0, -13.4, 6.5]]);
    o.push(floor(DIAM, move |x, y| lerp((land(x, y) + 0.3).min(1.05), 0.75 * sea(x, y), step(-1.2, 0.8, offshore(x, y)))));
    // foam along the shore, on its line from the front to the side
    let line: Vec<[f64; 2]> = [-20.5, -15.5, -10.0, -4.0]
        .iter()
        .map(|&y| {
            let x = (0..400).map(|i| 0.1 * f64::from(i) - 8.0).find(|&x| offshore(x, y) > 0.3).unwrap_or(20.0);
            [x, y]
        })
        .collect();
    o.extend(surf(&line, 0.75, SEED + 6));
    let mut g = Rng::new(SEED + 7);
    for (x, y, r) in [(18.6, 3.4, 2.3), (17.0, 7.6, 1.6), (-1.6, 12.6, 2.2), (-4.8, 13.8, 1.4), (19.8, -3.0, 1.4), (1.6, -18.6, 1.3)] {
        o.push(add(boulder(on(x, y, 0.4), v(r, 0.85 * r, 0.8 * r), &mut g, 15), 0.15));
    }
    for (x, y, z, r) in [(18.4, 2.2, 1.8, 0.8), (17.4, 3.0, 2.0, 0.65), (-1.8, 11.4, 1.7, 0.7)] {
        let c = on(x, y, z);
        o.extend(barnacle(c, v(-0.2, -0.6, 0.75).unit(), r));
    }
    for (i, (x, y, h)) in [(-12.6, 8.4, 4.2), (-17.4, 6.2, 3.6), (-9.0, 16.4, 4.6), (3.4, 18.4, 4.0), (-14.0, 13.2, 3.4)].into_iter().enumerate() {
        o.extend(blades(cfg, on(x, y, 0.3), h, cfg.choose(8, 5), SEED + 20 + i as u64));
    }
    // it lies on its side with a bit of the stalk
    let l = Local::new(on(-9.4, -16.6, 1.5), rot(0.0, 78.0, 25.0) * rot(0.0, 0.0, 90.0), 0.85);
    o.push(add(Union(vec![Box::new(l.ell([0.0; 3], [2.0, 1.3, 2.8])), Box::new(l.cone([0.1, 0.0, -1.2], [0.5, 0.0, -3.5], 1.05, 0.42))], 0.35), 0.15));
    o.push(add(l.vine(&[[0.0, 0.0, 2.2], [-0.2, 0.0, 3.6], [0.4, 0.0, 4.8]], &[1.0, 0.85, 0.75]), 0.2));
    // weed the tide left behind
    for (x, y, a) in [(-15.6, -13.6, 20.0_f64), (5.0, -15.4, -30.0), (-3.4, -13.2, 65.0)] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let n = v(-d[1], d[0], 0.0);
        let c = on(x, y, 0.75);
        let r = cfg.pick(0.5, 0.6);
        o.push(add(Tube::new(&spline(&[c - d * 2.4, c - d * 0.8 + n * 0.7, c + d * 0.8 - n * 0.7, c + d * 2.4], 5), &[r; 16], true), 0.1));
        for k in [-1.4, 0.0, 1.4] {
            o.push(add(Sphere(c + d * k + UP * 0.25, 0.62), 0.08));
        }
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let j = joints();
    let mut o = Vec::new();
    shore(&mut o, cfg);
    tree(&mut o, &j, cfg);
    monk(&mut o, &j, cfg);
    geese(&mut o, &j, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.12, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bases::base_dims;
    use crate::geom::linspace;

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    #[test]
    fn hands_and_feet_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], FORK), (j.hand[1.0], PALM), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    /// Smallest distance between two groups of parts, from points inside the first; infinite if it is more than 3 mm.
    fn gap(a: &[Op], b: &[Op]) -> f64 {
        let mut g = Rng::new(1);
        let mut least = f64::INFINITY;
        for q in a.iter().filter(|q| !q.cut) {
            let (lo, hi) = q.prim.bbox();
            let close = |q: &&Op| {
                let (l, h) = q.prim.bbox();
                !q.cut && (0..3).all(|k| l[k] < hi[k] + 3.0 && h[k] > lo[k] - 3.0)
            };
            let near: Vec<&Op> = b.iter().filter(close).collect();
            for _ in 0..1500 {
                let p = V3(std::array::from_fn(|k| g.uniform(lo[k], hi[k])));
                if q.prim.at(p) < 0.0 {
                    least = near.iter().map(|q| q.prim.at(p)).fold(least, f64::min);
                }
            }
        }
        least
    }

    #[test]
    fn the_bill_stops_short_of_the_nose() {
        let (cfg, j) = (Cfg::default(), joints());
        let mut face = Vec::new();
        head(&mut face, &j, &cfg);
        let (k, look) = dinner(&j);
        let mut goose = Vec::new();
        bird(&mut goose, &cfg, &k, &[[0.0, -1.7, 4.2], [0.0, -2.5, 5.8], [0.0, -1.7, 7.3], [0.0, -2.2, 8.6]], look, 30.0, true);
        let d = gap(&goose, &face);
        assert!((0.4..2.5).contains(&d), "{d:.2}");
    }

    #[test]
    fn shells_hang_free() {
        // of the monk, the geese, the trunk and each other
        let (cfg, j) = (Cfg::default(), joints());
        let shells: Vec<Vec<Op>> = FRUITS
            .iter()
            .map(|&(hang, len, s, kind)| {
                let mut o = Vec::new();
                fruit(&mut o, &cfg, hang, len, s, kind, j.head);
                o
            })
            .collect();
        let mut others = Vec::new();
        monk(&mut others, &j, &cfg);
        geese(&mut others, &j, &cfg);
        others.push(add(vine(&TRUNK, &THICK), 0.0));
        for (i, a) in shells.iter().enumerate() {
            let d = gap(a, &others);
            assert!(d > 0.5, "shell {i}: {d:.2} from the others");
            for (k, b) in shells.iter().enumerate().skip(i + 1) {
                let d = gap(a, b);
                assert!(d > 0.5, "shells {i} and {k}: {d:.2}");
            }
        }
    }

    #[test]
    fn faces_are_seen_from_the_front() {
        let (cfg, j) = (Cfg::default(), joints());
        let o = parts(&cfg);
        let (k, _) = dinner(&j);
        let view = v(0.15, -0.94, 0.3).unit();
        let points = [j.on_head(v(-0.6, -2.6, 0.05)), j.on_head(v(0.7, -2.9, 0.05)), k.p(0.0, -2.2, 8.6) - UP * 0.1 + view * 1.6, STUMP + v(0.0, -4.2, 9.0)];
        for (i, q) in points.into_iter().enumerate() {
            for t in linspace(0.3, 30.0, 150) {
                let p = q + view * t;
                let near = o.iter().filter(|a| !a.cut).map(|a| a.prim.at(p)).fold(f64::INFINITY, f64::min);
                assert!(near > 0.0, "point {i} is covered {t:.1} mm before it");
            }
        }
    }

    #[test]
    fn stays_on_the_base_and_the_wing_is_the_top() {
        let h = base_dims(DIAM).1;
        let mut top: f64 = 0.0;
        let mut g = Rng::new(2);
        for (i, q) in parts(&Cfg::default()).iter().enumerate().filter(|(_, q)| !q.cut) {
            let (lo, hi) = q.prim.bbox();
            for _ in 0..4000 {
                let p = V3(std::array::from_fn(|k| g.uniform(lo[k], hi[k])));
                if q.prim.at(p) < 0.0 {
                    top = top.max(p[2] - h);
                    assert!(p[0].hypot(p[1]) < 24.8, "part {i} leaves the base at {p:.1?}");
                }
            }
        }
        assert!((top - TOP).abs() < 0.15, "{top:.2}");
    }
}
