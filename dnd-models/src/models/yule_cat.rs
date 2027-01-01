//! Yule Cat (#2735), Large, 50 mm base: the Jólakötturinn of Icelandic folklore, a giant black cat that prowls through the snow at
//! Christmas and eats whoever has not been given new clothes.
//! Here a halfling has one new sock and knits the other as fast as they can, the foot for it still bare. The ball of wool has rolled away,
//! and the monster is, after all, a cat: chest down, rump up, pupils wide, one paw on the yarn. A mouse is safe, it wears a new cap and
//! scarf; the empty boots belong to somebody who had none.
//! The cat is given in the frame `prowl` and looks toward its -y, to the left front of the base. The halfling sits at its right side and
//! is given in the frame `seat`.
use crate::geom::{basis, linspace, rot, v, UP, V3};
use crate::kits::dragon_peaks::fir;
use crate::kits::folk::{mouse, Mouth};
use crate::kits::gith::bare_foot;
use crate::kits::legends::{eye, floor, fur, hide, on, person, TOP as H, WIDE};
use crate::kits::lumberwoods::{cat_head, paw, stump};
use crate::kits::place::Local;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, vine};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Op, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const SEED: u64 = 2735;
const EAR: f64 = 1.9;
/// Ball of wool in the frame `prowl`, and its radius.
const BALL: V3 = v(1.6, -20.8, 3.3);
const BALL_R: f64 = 2.9;
/// Shoulder, elbow and wrist of the cat's left foreleg, and its forepaw.
const FORELEG: [V3; 3] = [v(3.7, -3.4, 7.4), v(5.9, -1.8, 2.9), v(5.5, -10.6, 2.3)];
const FOREPAW: V3 = v(5.7, -13.9, 1.5);
/// The tail, up from the rump and hooked at its end.
const TAIL: [V3; 6] = [v(0.0, 13.6, 16.6), v(0.3, 16.4, 20.4), v(-0.6, 16.0, 24.8), v(-2.3, 14.4, 28.4), v(-1.6, 12.8, 31.8), v(0.6, 12.4, 33.2)];
const TAIL_R: [f64; 6] = [1.8, 1.9, 1.95, 1.9, 1.75, 1.2];
/// Height of the stump the halfling sits on.
const STUMP: f64 = 4.6;
/// Outer end and tip of the needle in the left hand, in the frame `seat`; the right one is its mirror image, a little in front.
const NEEDLE: [V3; 2] = [v(4.3, -3.3, 7.5), v(-1.3, -4.0, 10.7)];
/// Where the hand holds it.
const HOLD: f64 = 0.43;

fn prowl() -> Local {
    Local::new(on(5.0, 1.0, 0.0), rot(0.0, 0.0, -35.0), 1.0)
}

fn cat_face() -> Local {
    let k = prowl();
    Local::new(k.p(0.0, -11.4, 9.6), k.r * rot(9.0, 7.0, 8.0), 2.3)
}

fn seat() -> Local {
    Local::new(on(-15.0, 3.2, 0.0), rot(0.0, 0.0, 14.0), 1.0)
}

/// Height of the snow over (x, y), 1 mm at most.
fn drifts() -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let (drift, ripple) = (Noise3::new(5.0, SEED), Noise3::new(1.7, SEED + 1));
    move |x, y| (0.55 + 0.3 * drift.at(v(x, 1.7 * y, 0.0)) + 0.08 * ripple.at(v(0.6 * x, 1.6 * y, 5.0))).clamp(0.15, 1.0)
}

fn needle(s: f64, t: f64) -> V3 {
    let q = NEEDLE[0].lerp(NEEDLE[1], t);
    seat().p(s * q[0], q[1] - if s < 0.0 { 0.55 } else { 0.0 }, q[2])
}

fn knitter() -> Pose {
    let g = seat();
    Pose {
        scale: 0.62,
        pelvis: g.p(0.0, 0.1, STUMP + 1.2),
        pelvis_rot: v(0.0, 0.0, 14.0),
        chest_rot: v(7.0, 0.0, 0.0),
        head_rot: v(-4.0, 5.0, 14.0),
        head_scale: 1.5,
        torso_mul: 0.9,
        leg_mul: 0.95,
        arm_mul: 1.1,
        ankle: Sides(g.p(-2.3, -6.4, 1.9), g.p(2.0, -6.4, 1.9)),
        hand: Sides(needle(-1.0, HOLD), needle(1.0, HOLD)),
        knee_pole: Sides(g.dir(-0.5, -0.3, 1.0), g.dir(0.5, -0.3, 1.0)),
        elbow_pole: Sides(g.dir(-1.0, 0.5, -0.7), g.dir(1.0, 0.5, -0.7)),
        ..Pose::default()
    }
}

fn face_frame(j: &Joints) -> Local {
    Local::new(j.head, j.rh, j.hs)
}

/// Knitted skin of a part: rows of V-shaped stitches round the third axis of l. `n`: stitches in a row.
fn knit(cfg: &Cfg, l: Local, n: f64, p: impl Prim + 'static) -> impl Prim + 'static {
    let (amp, row) = (cfg.pick(0.1, 0.12), cfg.pick(0.62, 0.95));
    let n = cfg.pick(n, (0.6 * n).round());
    let f = move |p: V3| {
        let q = l.local(p);
        let a = q[0].atan2(-q[1]);
        amp * (TAU * (q[2] / row - 0.5 * (0.5 * n * a).sin().abs())).sin()
    };
    Displace(p, f, amp)
}

/// Body, coat, legs and tail of the cat, rump in the air.
fn cat(o: &mut Vec<Op>, cfg: &Cfg) {
    let (k, head) = (prowl(), cat_face());
    let side = |s: f64, q: V3| k.p(s * q[0], q[1], q[2]);
    let mut body = vec![
        add(k.ell([0.0, -1.6, 6.0], [5.2, 6.2, 5.3]), 0.0),
        add(k.ell_r([0.0, 4.8, 10.4], [4.7, 6.6, 4.7], rot(28.0, 0.0, 0.0)), 1.6),
        add(k.ell([0.0, 10.6, 14.4], [4.9, 5.0, 4.8]), 1.4),
        add(Cone(k.p(0.0, -4.0, 8.2), head.p(0.0, 0.8, -0.2), 4.3, 3.7), 1.4),
        add(vine(&TAIL.map(|q| k.at(q)), &TAIL_R), 0.9),
    ];
    let mut limbs = vec![
        (k.p(0.0, -6.6, 8.6), k.p(0.0, -1.0, 7.0)),
        (k.p(0.0, -1.0, 7.0), k.p(0.0, 5.0, 10.6)),
        (k.p(0.0, 5.0, 10.6), k.p(0.0, 11.0, 14.6)),
        (k.p(0.0, 11.0, 14.6), k.p(0.0, 14.6, 16.4)),
        (k.at(TAIL[0]), k.at(TAIL[1])),
        (k.at(TAIL[1]), k.at(TAIL[2])),
        (k.at(TAIL[2]), k.at(TAIL[3])),
        (k.at(TAIL[3]), k.at(TAIL[4])),
    ];
    for s in [-1.0, 1.0] {
        let [shoulder, elbow, wrist] = FORELEG.map(|q| side(s, q));
        body.push(add(Cone(shoulder, elbow, 2.7, 2.1), 1.0));
        body.push(add(Cone(elbow, wrist, 2.1, 1.65), 0.5));
        let (knee, hock) = (side(s, v(4.9, 7.4, 7.4)), side(s, v(4.6, 14.4, 4.7)));
        body.push(add(k.ell_r([3.5 * s, 10.2, 11.8], [2.7, 4.2, 5.0], rot(-18.0, 0.0, 0.0)), 1.0));
        body.push(add(Cone(side(s, v(4.0, 9.6, 10.6)), knee, 3.1, 2.3), 0.8));
        body.push(add(Cone(knee, hock, 2.2, 1.45), 0.6));
        body.push(add(Cone(hock, side(s, v(4.8, 12.0, 1.9)), 1.45, 1.4), 0.4));
        limbs.extend([(shoulder, elbow), (elbow, wrist), (side(s, v(3.6, 11.0, 14.0)), knee), (knee, hock)]);
    }
    // none near the ground, over the face, at the end of the tail, or where the forelegs meet the paws
    let keep = move |p: V3| {
        let (q, a) = (head.local(p), k.local(p));
        p[2] > H + 1.9 && a[2] < 30.0 && !(q[1] < 0.1 && q.len() < 3.3) && !(a[1] < -9.0 && a[2] < 4.6)
    };
    let coat = fur(cfg, &body, &limbs, 1.9, (0.52, 2.5), SEED + 2, keep);
    o.extend(body);
    o.extend(coat);
    for s in [-1.0, 1.0] {
        let hind = side(s, v(4.9, 10.9, 1.45));
        paw(cfg, o, hind, k.dir(0.1 * s, -1.0, 0.0), 1.95, 0.9);
        o.push(add(Cone(side(s, v(4.8, 12.4, 1.9)), hind, 1.5, 1.2), 0.4));
        let fore = side(s, FOREPAW);
        o.push(add(Cone(side(s, FORELEG[2]), fore, 1.7, 1.35), 0.4));
        paw(cfg, o, fore, k.dir(0.08 * s, -1.0, 0.0), 2.05, 0.95);
    }
}

/// Head of the cat: ears pricked, pupils as wide as they go, both on the ball.
fn stare(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = cat_face();
    o.extend(cat_head(cfg, &l, EAR));
    for s in [-1.0, 1.0] {
        o.extend(eye(cfg, &l, [0.86 * s, -1.4, 0.3], 0.72, [-0.2 * s, -1.0, -0.3], [0.66, 0.72]));
        // brow, raised
        let b = cfg.pick(0.2, 0.24);
        o.push(add(l.vine(&[[0.4 * s, -1.6, 1.05], [0.95 * s, -1.28, 1.25], [1.5 * s, -0.85, 1.05]], &[b, 1.15 * b, 0.8 * b]), 0.1));
        // fangs over the lower lip
        o.push(add(l.cone([0.45 * s, -2.3, -1.0], [0.47 * s, -2.38, -1.6], 0.2, cfg.pick(0.09, 0.19)), 0.03));
        for z in cfg.choose(vec![-0.3, -0.85], vec![-0.6]) {
            o.push(add(l.vine(&[[0.7 * s, -2.1, -0.7], [1.7 * s, -2.35, z + 0.1], [2.7 * s, -2.1, z - 0.1]], &[0.16, 0.14, cfg.pick(0.1, 0.2)]), 0.04));
        }
        // ragged fur at the cheeks and below the ears
        for (a, b) in [([1.8, 0.2, 0.3], [2.9, 0.7, 0.0]), ([1.7, 0.1, -0.9], [2.6, 0.3, -1.9]), ([0.35, 0.1, 1.5], [0.45, 0.0, 2.5])] {
            o.push(add(l.cone([a[0] * s, a[1], a[2]], [b[0] * s, b[1], b[2]], 0.5, cfg.pick(0.12, 0.22)), 0.12));
        }
    }
}

/// Ball of wool: turns of yarn round a core, in bundles that cross one another.
fn ball(o: &mut Vec<Op>, cfg: &Cfg) {
    let c = prowl().at(BALL);
    o.push(add(Sphere(c, BALL_R - 0.1), 0.0));
    let r = cfg.pick(0.34, 0.5);
    let n = cfg.choose(4, 3);
    for a in [v(0.9, 0.3, 0.4), v(-0.5, 0.35, 0.8), v(0.1, -0.5, 0.9), v(0.75, -0.3, -0.6), v(-0.2, 0.85, 0.5)] {
        let a = a.unit();
        for i in 0..n {
            let off = 2.0 * r * (f64::from(i) - 0.5 * f64::from(n - 1));
            o.push(add(Ring(c + a * off, a, (BALL_R * BALL_R - off * off).sqrt(), r), 0.02));
        }
    }
}

/// The yarn on the snow from the ball under the paw and up to the needles.
fn yarn(o: &mut Vec<Op>, cfg: &Cfg) {
    let (k, g, snow) = (prowl(), seat(), drifts());
    let lying = |p: V3| on(p[0], p[1], snow(p[0], p[1]) + 0.22);
    let mut line = vec![k.p(BALL[0] - 2.2, BALL[1] - 0.4, 1.5)];
    for p in [k.p(-2.9, -21.4, 0.0), k.p(-6.2, -18.6, 0.0), k.p(-5.7, -14.2, 0.0), k.p(-7.6, -11.4, 0.0), on(-9.2, -5.4, 0.0), g.p(4.6, -6.4, 0.0), g.p(3.9, -4.9, 0.0)] {
        line.push(lying(p));
    }
    line.extend([g.p(3.3, -4.0, 3.4), g.p(2.9, -3.7, 6.4), needle(1.0, 0.5) + g.dir(0.3, -1.0, 0.3) * 0.5, needle(1.0, 0.72)]);
    o.push(add(vine(&line, &[cfg.pick(0.42, 0.52)]), 0.06));
}

/// The halfling on the stump: curls, clenched teeth, one foot in the new sock, one bare.
fn halfling(o: &mut Vec<Op>, cfg: &Cfg) {
    let g = seat();
    o.push(stump(cfg, g.p(0.0, 0.2, 0.0), 2.7, STUMP, SEED + 3));
    let (j, body) = person(cfg, &knitter(), Mouth::Grit, (0.18, -0.03), false);
    o.extend(body);
    let l = face_frame(&j);
    for s in [-1.0, 1.0] {
        // brows, high and drawn together
        let b = cfg.pick(0.24, 0.36);
        o.push(add(l.vine(&[[0.25 * s, -1.95, 1.22], [0.8 * s, -1.85, 1.08], [1.4 * s, -1.4, 0.72]], &[b]), 0.08));
    }
    // curls: balls over the skull, none over the face
    let n = cfg.choose(58, 30);
    for i in 0..n {
        let z = 1.0 - 1.5 * (f64::from(i) + 0.5) / f64::from(n);
        let (s, c) = (2.399963 * f64::from(i)).sin_cos();
        let w = (1.0 - z * z).sqrt();
        if c * w < -0.3 && z < 0.62 {
            continue;
        }
        let q = [1.95 * w * s, 0.15 + 2.1 * w * c, 0.45 + 2.0 * z];
        o.push(add(l.sphere(q, cfg.pick(0.5, 0.68)), 0.05));
    }
    // a drop of sweat at the temple
    o.push(add(l.cone([-1.5, -1.55, 0.75], [-1.5, -1.6, 1.25], 0.3, 0.14), 0.04));

    let c = Local::new(j.chest, j.rc, j.s);
    let ring: Vec<V3> = linspace(0.0, TAU, 15).map(|a| c.p(1.75 * a.sin(), 0.1 - 1.7 * a.cos(), 3.0 - 0.3 * a.cos())).collect();
    o.push(add(crate::kits::folk::curve(&ring, &[cfg.pick(0.42, 0.52)]), 0.1));
    for s in [-1.0, 1.0] {
        o.extend(pose::leg(&j, s, 1.1));
        // patch on the old breeches, darned elbow
        let up = g.dir(0.25 * s, -0.55, 0.8);
        o.push(add(Ellipsoid(j.knee[s] + up * (0.95 * j.s), v(0.85, 0.75, 0.32), basis(up, UP)), 0.04));
        o.push(add(Ellipsoid(j.elbow[s] + g.dir(s, 0.2, -0.1) * (0.85 * j.s), v(0.35, 0.7, 0.7), g.r), 0.05));
        // rolled end of the leg
        let shin = (j.ankle[s] - j.knee[s]).unit();
        o.push(add(Ring(j.knee[s].lerp(j.ankle[s], 0.45), shin, 0.72, cfg.pick(0.34, 0.45)), 0.08));
        // fingers over the needle
        let h = needle(s, HOLD);
        let d = (needle(s, 1.0) - needle(s, 0.0)).unit();
        let front = g.dir(0.0, -1.0, 0.0).perp(d).unit();
        let top = UP.perp(d).unit();
        let r = cfg.pick(0.27, 0.42);
        for i in cfg.choose(vec![-0.75, -0.25, 0.25, 0.75], vec![-0.6, 0.4]) {
            let a = h + d * i;
            o.push(add(vine(&[a + top * 0.55, a + top * 0.3 + front * 0.62, a - top * 0.25 + front * 0.6], &[r]), 0.05));
        }
        o.push(add(Cone(h + top * 0.3 + d * 0.6, h + top * 0.6 + d * 1.5, r * 1.1, r), 0.06));
    }
    // heels in the snow, toes up, the soles toward the viewer
    let (a, toes, sole) = (j.ankle[1.0], g.dir(0.3, -0.42, 0.9), g.dir(0.0, -1.0, -0.45));
    o.extend(bare_foot(cfg, a, toes, sole, 0.9));
    let (a, toes) = (j.ankle[-1.0], g.dir(-0.3, -0.5, 0.88));
    let sole = sole.perp(toes).unit();
    let shin = (j.knee[-1.0] - a).unit();
    let foot = Local::new(a + sole * 0.35, basis(toes, -sole), 1.0);
    o.push(add(knit(cfg, foot, 12.0, foot.cone([0.0, 0.0, -0.1], [0.0, 0.0, 2.5], 1.12, 1.05)), 0.15));
    o.push(add(Sphere(a + sole * 0.5 - toes * 0.1, 1.2), 0.1));
    let leg = Local::new(a, basis(shin, sole), 1.0);
    o.push(add(knit(cfg, leg, 12.0, leg.cone([0.0, 0.0, 0.0], [0.0, 0.0, 1.9], 0.98, 1.05)), 0.15));
    for z in [1.7, 2.3] {
        o.push(add(Ring(leg.p(0.0, 0.0, z), shin, 0.95, cfg.pick(0.34, 0.45)), 0.05));
    }
}

/// Two needles and the second sock, which has got as far as the heel.
fn knitting(o: &mut Vec<Op>, cfg: &Cfg) {
    let g = seat();
    let r = cfg.pick(0.32, 0.5);
    for s in [-1.0, 1.0] {
        let (a, b) = (needle(s, 0.0), needle(s, 1.0));
        o.push(add(Cone(a, b, r, r), 0.05));
        o.push(add(Cone(b, b + (b - a).unit() * 0.8, r, cfg.pick(0.16, 0.4)), 0.02));
        o.push(add(Sphere(a, 1.9 * r), 0.05));
    }
    let l = Local::new(g.p(0.0, -4.2, 4.9), g.r, 1.0);
    o.push(add(knit(cfg, l, 12.0, l.cone([0.0, 0.0, 0.5], [0.0, 0.0, 4.3], 1.2, 1.3)), 0.06));
    for z in [0.0, 0.62] {
        o.push(add(Ring(l.p(0.0, 0.0, z), UP, 1.0, cfg.pick(0.36, 0.46)), 0.04));
    }
    // open stitches along the needles
    for s in [-1.0, 1.0] {
        for t in cfg.choose(vec![0.62, 0.7, 0.78, 0.86], vec![0.64, 0.8]) {
            o.push(add(Cone(needle(s, t) + UP * 0.12, needle(s, t) - UP * 0.7, cfg.pick(0.34, 0.55), 0.34), 0.05));
        }
    }
}

/// Mouse in a knitted cap and scarf: it need not be afraid.
fn dressed_mouse(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = Local::new(on(11.0, -15.6, 0.55), rot(0.0, 0.0, -14.0), 2.1);
    o.extend(mouse(cfg, &l, &[[0.3, 0.75, 0.3], [1.1, 0.95, 0.12], [1.7, 0.3, 0.1], [1.5, -0.5, 0.1]]));
    o.push(add(knit(cfg, l, 10.0, l.cone([0.0, 0.1, 1.95], [0.0, 0.3, 2.65], 0.42, 0.2)), 0.05));
    o.push(add(Ring(l.p(0.0, 0.0, 1.9), l.dir(0.0, 0.2, 1.0), 0.42 * l.s, cfg.pick(0.3, 0.42)), 0.05));
    o.push(add(hide(l.sphere([0.0, 0.35, 2.95], 0.27), 0.5, 0.08, SEED + 4), 0.04));
    o.push(add(Ring(l.p(0.0, -0.05, 1.08), l.dir(0.0, -0.15, 1.0), 0.52 * l.s, cfg.pick(0.38, 0.48)), 0.05));
    o.push(add(l.vine(&[[-0.3, -0.5, 1.05], [-0.5, -0.78, 0.75], [-0.55, -0.85, 0.3]], &[0.18, 0.2, 0.22]), 0.05));
}

/// Worn boot, empty: open shaft, sole that gapes at the toes. Its heel at the origin of l, its toes toward -y.
fn boot(o: &mut Vec<Op>, cfg: &Cfg, l: &Local, seed: u64) {
    o.push(add(hide(l.disc([0.0, 0.0, 0.4], [0.0, 0.25, 4.6], 1.35, 1.6, 0.15), 1.3, 0.12, seed), 0.05));
    o.push(add(l.cone([0.0, -0.3, 1.2], [0.0, -2.7, 0.95], 1.25, 1.1), 0.35));
    o.push(add(l.ell([0.0, -1.3, 0.1], [1.4, 3.0, 0.45]), 0.05));
    o.push(add(l.cuboid([0.0, 0.5, 0.0], [1.15, 0.9, 0.6], 0.2), 0.05));
    o.push(add(Ring(l.p(0.0, 0.25, 4.5), l.dir(0.0, 0.06, 1.0), 1.5, cfg.pick(0.38, 0.48)), 0.06));
    o.push(sub(l.disc([0.0, 0.15, 2.2], [0.0, 0.3, 5.6], 0.85, 1.05, 0.1), 0.05));
    o.push(sub(l.ell([0.0, -4.0, 0.72], [1.3, 1.1, cfg.pick(0.2, 0.28)]), 0.04));
    for z in cfg.choose(vec![1.9, 2.7, 3.5], vec![2.1, 3.3]) {
        o.push(add(l.cone([-0.6, -1.25, z], [0.6, -1.25, z + 0.25], cfg.pick(0.22, 0.4), cfg.pick(0.22, 0.4)), 0.04));
    }
}

/// Fir and lumps of snow.
fn winter(o: &mut Vec<Op>, cfg: &Cfg) {
    o.extend(fir(cfg, on(-6.0, 16.2, 0.2), 17.0, v(0.3, 0.0, 0.0), true, SEED + 5));
    let mut g = Rng::new(SEED + 6);
    for (x, y, s) in [(-19.6, -8.6, 1.6), (-16.6, 12.4, 2.2), (20.6, 0.8, 1.7), (1.6, -21.4, 1.3), (3.8, 20.6, 1.5), (-13.0, -17.6, 1.2)] {
        o.push(add(Ellipsoid(on(x, y, 0.3), v(s * g.uniform(1.0, 1.25), s, 0.75 * s), rot(0.0, 0.0, g.uniform(0.0, 180.0))), 0.5));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, drifts())];
    winter(&mut o, cfg);
    for (x, y, turn, lean) in [(16.0, -7.4, 28.0, 0.0), (19.4, -4.6, 64.0, 5.0)] {
        boot(&mut o, cfg, &Local::new(on(x, y, 0.75), rot(lean, 0.0, turn), 1.0), SEED + 8);
    }
    dressed_mouse(&mut o, cfg);
    halfling(&mut o, cfg);
    knitting(&mut o, cfg);
    cat(&mut o, cfg);
    stare(&mut o, cfg);
    ball(&mut o, cfg);
    yarn(&mut o, cfg);
    o
}

/// Top of the hooked tail over the base top.
fn tail_top() -> f64 {
    TAIL[5][2] + TAIL_R[5]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, WIDE, 0.12, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", tail_top())])
}

#[cfg(test)]
mod tests {
    use super::*;

    type Boxed = Vec<(Op, V3, V3)>;

    fn both() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { fdm, ..Cfg::default() })
    }

    fn boxed(o: Vec<Op>) -> Boxed {
        o.into_iter().map(|a| { let (lo, hi) = a.prim.bbox(); (a, lo, hi) }).collect()
    }

    fn made(cfg: &Cfg, makers: &[fn(&mut Vec<Op>, &Cfg)]) -> Boxed {
        let mut o = Vec::new();
        makers.iter().for_each(|m| m(&mut o, cfg));
        boxed(o)
    }

    /// Distance to the parts, added and cut in order without the blends. Far from the box of a part, the distance to the box will do.
    fn distance(o: &[(Op, V3, V3)], p: V3) -> f64 {
        o.iter().fold(1e3, |d: f64, (a, lo, hi)| {
            let far = (*lo - p).max(p - *hi).max(V3::splat(0.0)).len();
            let near = if far > 1.5 { far } else { a.prim.at(p) };
            if a.cut { d.max(-near) } else { d.min(near) }
        })
    }

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(WIDE, parts);
    }

    #[test]
    fn limbs_are_within_reach() {
        let (p, j) = (knitter(), knitter().solve());
        for s in [-1.0, 1.0] {
            assert!((j.hand[s] - p.hand[s]).len() < 0.05 && (j.ankle[s] - p.ankle[s]).len() < 0.05, "side {s}");
        }
    }

    #[test]
    fn what_tells_the_story_is_in_view() {
        // seen from the front and a little above
        let view = v(0.0, -0.94, 0.34).unit();
        let (k, l, g, j) = (prowl(), cat_face(), seat(), knitter().solve());
        let f = face_frame(&j);
        let points = [
            ("cat's right eye", l.p(-0.95, -2.3, 0.3)),
            ("cat's left eye", l.p(0.8, -2.3, 0.3)),
            ("nose", l.p(0.0, -2.85, -0.3)),
            ("ball", k.at(BALL) + view * 3.5),
            ("paw on the yarn", k.p(-5.8, -15.0, 3.2)),
            ("rump", k.p(0.0, 9.0, 19.2) + view * 1.2),
            ("hook of the tail", k.at(TAIL[5]) + view * 1.6),
            ("halfling's right eye", f.p(-0.72, -2.45, 0.0)),
            ("halfling's left eye", f.p(0.72, -2.45, 0.0)),
            ("teeth", f.p(0.0, -2.45, -1.25)),
            ("toes of the bare foot", j.ankle[1.0] + g.dir(0.3, -0.42, 0.9) * 2.0 + view * 1.5),
            ("sock on the foot", j.ankle[-1.0] + g.dir(-0.3, -0.5, 0.88) * 1.4 + view * 2.6),
            ("sock on the needles", g.p(0.0, -5.7, 7.2)),
            ("crossing of the needles", needle(-1.0, 0.77) + view * 0.9),
            ("mouse's face", on(10.5, -17.6, 3.6) + view * 0.6),
            ("boot", on(16.5, -9.6, 2.4) + view * 0.6),
        ];
        let mut covered = Vec::new();
        for cfg in both() {
            let o = boxed(parts(&cfg));
            for (name, q) in &points {
                if let Some((t, d)) = linspace(0.0, 45.0, 260).map(|t| (t, distance(&o, *q + view * t))).find(|(_, d)| *d <= 0.0) {
                    covered.push(format!("fdm {}: {name}, {t:.1} mm before it ({d:.2})", cfg.fdm));
                }
                let near = distance(&o, *q);
                if near > 1.5 {
                    covered.push(format!("fdm {}: {name} is {near:.2} mm away from the figure", cfg.fdm));
                }
            }
        }
        assert!(covered.is_empty(), "covered: {covered:#?}");
    }

    /// Only the yarn ties them together.
    #[test]
    fn everyone_is_apart() {
        let boots: fn(&mut Vec<Op>, &Cfg) = |o, cfg| {
            for (x, y, turn) in [(16.0, -7.4, 28.0), (19.4, -4.6, 64.0)] {
                boot(o, cfg, &Local::new(on(x, y, 0.75), rot(0.0, 0.0, turn), 1.0), SEED);
            }
        };
        let groups: [(&str, &[fn(&mut Vec<Op>, &Cfg)]); 6] = [
            ("cat", &[cat, stare]),
            ("halfling", &[halfling, knitting]),
            ("ball", &[ball]),
            ("mouse", &[dressed_mouse]),
            ("boots", &[boots]),
            ("fir", &[winter]),
        ];
        const N: usize = 6;
        let mut close = Vec::new();
        for cfg in both() {
            let made: Vec<_> = groups.iter().map(|(n, m)| (n, made(&cfg, m))).collect();
            let boxes: Vec<_> = made.iter().map(|(_, o)| o.iter().filter(|a| !a.0.cut).map(|a| (a.1, a.2)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap()).collect();
            let mut least = [[(f64::INFINITY, V3::default()); N]; N];
            for x in linspace(-24.0, 24.0, 81) {
                for y in linspace(-24.0, 24.0, 81) {
                    for z in linspace(1.5, 35.0, 57) {
                        let p = on(x, y, z);
                        if boxes.iter().filter(|(lo, hi)| (*lo - p).max(p - *hi).max(V3::splat(0.0)).len() < 1.0).count() < 2 {
                            continue;
                        }
                        let d: Vec<f64> = made.iter().map(|(_, o)| distance(o, p).max(0.0)).collect();
                        for i in 0..N {
                            for j in 0..i {
                                if d[i] + d[j] < least[i][j].0 {
                                    least[i][j] = (d[i] + d[j], p - UP * H);
                                }
                            }
                        }
                    }
                }
            }
            for i in 0..N {
                for j in 0..i {
                    if least[i][j].0 < 0.7 {
                        close.push(format!("fdm {}: {} and {}, {:.2} mm at {:.1?}", cfg.fdm, made[i].0, made[j].0, least[i][j].0, least[i][j].1));
                    }
                }
            }
        }
        assert!(close.is_empty(), "{close:#?}");
    }

    #[test]
    fn height_and_outline() {
        let mut wrong = Vec::new();
        // the height in the Python file
        assert!((tail_top() - 34.4).abs() < 0.1, "{}", tail_top());
        for cfg in both() {
            let o = boxed(parts(&cfg));
            for x in linspace(-24.0, 24.0, 97) {
                for y in linspace(-24.0, 24.0, 97) {
                    if distance(&o, on(x, y, tail_top() + 0.2)) < 0.0 {
                        wrong.push(format!("fdm {}: higher than the tail at {x:.1}, {y:.1}", cfg.fdm));
                    }
                }
            }
            for a in linspace(0.0, 360.0, 361) {
                let (s, c) = a.to_radians().sin_cos();
                for z in linspace(1.3, 34.0, 100) {
                    if distance(&o, on(24.6 * c, 24.6 * s, z)) < 0.0 {
                        wrong.push(format!("fdm {}: over the rim at {a:.0} degrees, {z:.1}", cfg.fdm));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{:#?}", &wrong[..wrong.len().min(20)]);
    }
}
