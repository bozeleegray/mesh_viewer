//! Mushroom Gatherer (#1766), Small gnome NPC, 25 mm base: squatting in a ring of toadstools, he sniffs the one he has just cut
//! and has his doubts, one eye shut. The answers are all round him: a mouse is eating a piece of the same one at his feet, and a
//! snail has taken his patched red cap for another.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::bandit;
use crate::kits::folk::*;
use crate::kits::fungus::{cap, toadstool};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::noise::Noise3;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Field, Func, Op, Prim, Sphere};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const S: f64 = 0.72;
/// The feet, flat on the moss.
const FEET: Sides = Sides(v(-2.3, -1.2, 1.05 + H), v(2.3, -0.9, 1.05 + H));
const TOES: Sides = Sides(v(-0.45, -1.0, 0.0), v(0.45, -1.0, 0.0));
/// The doubtful mushroom: the middle of its cap, under his nose, and the way the cap points from his fingers.
const FOUND: V3 = v(-0.35, -4.45, 8.55 + H);
const STEM: V3 = v(0.42, 0.1, 0.9);
const FOUND_R: f64 = 1.45;
/// Left hand, the way the knife points from it, and the side to which its blade bends.
const KNIFE: V3 = v(5.4, -3.6, 7.1 + H);
const BLADE: V3 = v(0.1, -0.25, 0.95);
const BEND: V3 = v(-0.35, -1.0, 0.0);
/// Foot of the basket, straight below his left forearm.
const BASKET: V3 = v(6.25, -1.1, H + 0.2);
const BASKET_TALL: f64 = 3.8;
/// His field book, and the mouse, which looks at the viewer.
const BOOK: V3 = v(-4.7, -6.7, H + 0.35);
const MOUSE: V3 = v(0.5, -6.1, H + 0.35);
/// The cap: middle and radius (mm) from the brim to the tip, in the frame of the head.
const HAT: [([f64; 3], f64); 6] = [
    ([0.0, 0.3, 1.0], 2.3),
    ([0.0, 0.45, 2.6], 1.75),
    ([0.3, 0.7, 4.2], 1.15),
    ([1.1, 0.95, 5.3], 0.82),
    ([2.2, 1.1, 5.3], 0.66),
    ([3.0, 1.2, 4.5], 0.5),
];

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 1.7, 3.7),
        pelvis_rot: v(12.0, 0.0, 0.0),
        chest_rot: v(18.0, 0.0, -6.0),
        head_rot: v(-18.0, 5.0, 2.0),
        head_scale: 1.45,
        torso_mul: 0.85,
        leg_mul: 0.8,
        arm_mul: 0.97,
        hand: Sides(FOUND - STEM.unit() * 1.75, KNIFE),
        elbow_pole: Sides(v(-1.0, 0.1, -0.25), v(1.0, 0.5, -0.35)),
        ankle: FEET,
        knee_pole: Sides(v(-0.55, -1.0, 0.7), v(0.45, -1.0, 0.7)),
        toe: TOES,
        ..Pose::default()
    }
    .solve()
}

/// Shirt over a round belly, in the frame of the chest.
fn shirt(j: &Joints) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    Gown {
        rows: vec![
            [-4.7, 3.0, 2.5, 0.0, 0.25],
            [-3.4, 3.2, 2.9, 0.0, -0.1],
            [-2.0, 3.25, 2.9, 0.0, -0.1],
            [0.0, 3.3, 2.5, 0.0, 0.05],
            [1.4, 3.3, 2.1, 0.0, 0.2],
            [2.6, 1.9, 1.5, 0.0, 0.2],
        ],
        folds: |_: f64, _: f64| 0.0,
        frame: Local(j.chest, j.rc, S),
    }
}

/// The vest over it.
fn vest(cfg: &Cfg, j: &Joints) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync + 'static> {
    let deep = cfg.pick(0.1, 0.06);
    Gown {
        rows: vec![
            [-3.7, 3.85, 3.6, 0.0, 0.2],
            [-2.0, 3.65, 3.25, 0.0, 0.0],
            [0.0, 3.7, 2.9, 0.0, 0.05],
            [1.4, 3.75, 2.55, 0.0, 0.2],
            [2.3, 3.0, 2.1, 0.0, 0.25],
            [3.0, 1.9, 1.7, 0.0, 0.25],
        ],
        folds: move |a: f64, z: f64| deep * smoothstep(0.0, -3.5, z) * (9.0 * a + 0.5).sin(),
        frame: Local(j.chest, j.rc, S),
    }
}

/// Square patch on the cloth at an angle and a height, turned by `tilt`, sewn on with coarse stitches. half: half its side.
fn patch<F: Fn(f64, f64) -> f64 + Send + Sync>(cfg: &Cfg, g: &Gown<F>, (deg, z): (f64, f64), half: f64, tilt: f64) -> Vec<Op> {
    let (p, n) = g.on(deg, z, 0.0);
    let l = Local(p, basis(n, g.frame.r * UP) * rot(0.0, 0.0, tilt), 1.0);
    let mut o = vec![add(l.cuboid([0.0, 0.0, 0.0], [half, half, cfg.pick(0.24, 0.34)], 0.12), 0.05)];
    if !cfg.fdm {
        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            for t in [-0.55, 0.0, 0.55] {
                let q = |k: f64| [half * (dx * k + dy * t), half * (dy * k + dx * t), 0.18];
                o.push(add(l.cone(q(0.72), q(1.28), 0.13, 0.13), 0.02));
            }
        }
    }
    o
}

/// Breeches, boots, shirt, belt and the patched vest.
fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.8, 0.9);
    for s in [-1.0, 1.0] {
        o.extend(bandit::leg_ops(j, s, 1.12));
        let (boot, detail) = bandit::boot_ops(cfg, j, s, H + 0.25, 0.55, true, 0.3);
        o.extend(boot);
        o.extend(detail);
    }
    o.push(add(shirt(j), 0.15));
    let sh = shirt(j);
    // belt with its buckle
    o.push(add(sh.band(-180.0, 180.0, -3.75, 0.05, cfg.pick(0.38, 0.5)), 0.05));
    let (p, n) = sh.on(0.0, -3.75, 0.36);
    o.push(add(hoop(p, n, 0.58, cfg.pick(0.27, 0.42)), 0.04));
    for z in cfg.choose(vec![-2.7, -1.6, -0.5], vec![-2.4, -0.8]) {
        o.push(add(Sphere(sh.on(0.0, z, 0.02).0, cfg.pick(0.3, 0.45)), 0.03));
    }
    // the vest does not meet over the belly
    let half = |z: f64| 40.0 - 5.0 * z;
    let open = move |q: V3| (half(q[2]) - q[0].atan2(-q[1]).to_degrees().abs()).to_radians() * q[0].hypot(q[1]);
    o.push(add(shell(vest(cfg, j), cfg.pick(0.9, 1.3), open), 0.06));
    let g = vest(cfg, j);
    for s in [-1.0, 1.0] {
        let edge: Vec<(f64, f64)> = [-3.5, -2.0, 0.0, 1.4, 2.3].iter().map(|&z| (s * (half(z) + 2.0), z)).collect();
        o.push(add(curve(&g.line(&edge, -0.05), &[cfg.pick(0.3, 0.46)]), 0.06));
    }
    o.extend(patch(cfg, &g, (160.0, -1.6), 0.85, 12.0));
    o.extend(patch(cfg, &g, (-138.0, 0.3), 0.6, -20.0));
    o.extend(patch(cfg, &g, (62.0, -2.2), 0.6, 15.0));
    o
}

/// Bare forearm out of a tied sleeve, and the closed hand. axis: what it closes round, toward the thumb. rh: radius of that.
fn arm(cfg: &Cfg, j: &Joints, s: f64, axis: V3, rh: f64) -> Vec<Op> {
    let (w, h) = (j.wrist[s], j.hand[s]);
    let mut o = sleeved(cfg, j.sh[s], j.elbow[s], w, S);
    let out = (w - h).perp(axis);
    o.push(add(Cone(w, h + out * (rh + 0.3), 0.47, 0.45), 0.2));
    o.extend(grip(cfg, h, axis * s, out, rh, 0.8, s));
    o
}

/// The mushroom under his nose, earth still on its foot.
fn found(cfg: &Cfg) -> Vec<Op> {
    let a = STEM.unit();
    let r = cfg.r_haft(0.46);
    let foot = FOUND - a * 2.75;
    let mut o = vec![add(Cone(foot, FOUND, r * 1.1, r), 0.0), add(Sphere(foot, r + 0.2), 0.1)];
    for (x, y) in cfg.choose(vec![(0.35, 0.1), (-0.2, 0.3), (-0.1, -0.35)], vec![(0.2, -0.2)]) {
        o.push(add(Sphere(foot + v(x, y, -0.2), cfg.pick(0.27, 0.45)), 0.05));
    }
    cap(cfg, Local(FOUND, basis(a, v(0.0, 1.0, 0.0)), 1.0), FOUND_R, 0.9, 1766, &mut o);
    o
}

/// Mushroom knife with a hooked blade.
fn knife(cfg: &Cfg) -> Vec<Op> {
    let a = BLADE.unit();
    let side = BEND.perp(a);
    let r = cfg.r_haft(0.45);
    let q = |up: f64, out: f64| KNIFE + a * up + side * out;
    let mut o = vec![
        add(Cone(q(-1.3, 0.0), q(1.25, 0.0), r, r), 0.0),
        add(Sphere(q(-1.4, 0.0), r + 0.14), 0.08),
        add(hoop(q(1.25, 0.0), a, 0.36, cfg.pick(0.27, 0.36)), 0.04),
    ];
    let edge = spline(&[q(1.1, 0.0), q(2.2, -0.1), q(3.3, 0.25), q(4.1, 1.1)], 4);
    let n = edge.len() - 1;
    for (i, w) in edge.windows(2).enumerate() {
        let wide = 0.62 - 0.22 * (i as f64 / n as f64).powi(2);
        let along = w[1] - w[0];
        let radii = v(cfg.pick(0.3, 0.5), wide.max(cfg.pick(0.0, 0.5)), along.len() * 0.9);
        o.push(add(Ellipsoid(mix(w[0], w[1], 0.5), radii, basis(along, side)), 0.12));
    }
    o
}

/// Middle of the cap, its radius and the direction `deg` round it (0 the front, 90 his left), at a height in the frame of the
/// head; for the part below the bend.
fn on_hat(l: &Local, deg: f64, z: f64) -> (V3, V3) {
    let t = |k: usize| HAT.map(|(p, r)| (p[2], [p[0], p[1], r / l.s][k]))[..4].to_vec();
    let (x, y, r) = (interp(z, &t(0)), interp(z, &t(1)), interp(z, &t(2)));
    let (s, c) = deg.to_radians().sin_cos();
    (l.p(x + r * s, y - r * c, z), l.dir(s, -c, 0.38))
}

/// Big nose over the mushroom, one eye shut, the other wide open under a raised brow; beard, and the red cap.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.chest + j.rc * v(0.0, 0.2, 1.3), l.p(0.0, 0.3, -1.2), 0.95, 1.0), 0.3)];
    o.extend(face(cfg, &l, Mouth::Purse, (0.0, -0.14), (0.9, 0.55), 0.0));
    // nose, its wings drawn wide
    o.push(add(l.ell([0.0, -2.8, -0.6], [0.7, 0.72, 0.62]), 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.56, -2.6, -0.8], 0.33), 0.1));
        o.push(add(l.ell([s * 1.15, -1.62, -0.75], [0.55, 0.5, 0.48]), 0.2)); // round cheeks
        // pointed ears under the brim
        o.push(add(l.cone([s * 1.95, 0.15, -0.1], [s * 2.75, 0.6, 0.55], 0.48, cfg.pick(0.27, 0.46)), 0.12));
        // hair over and behind the ears
        o.extend(lock(cfg, &l, &[[s * 1.7, -0.55, 0.9], [s * 1.8, -0.7, -0.2], [s * 1.6, -1.0, -1.2]], [0.0, 1.0, 0.0], 0.3, 3, (0.27, 0.24), 0.08));
        for x in [0.5, 1.25] {
            o.extend(lock(cfg, &l, &[[s * x, 1.85, 0.7], [s * x * 1.05, 2.1, -0.6], [s * x * 1.15, 2.2, -1.7]], [1.0, 0.0, 0.0], 0.36, 3, (0.34, 0.26), 0.1));
        }
        // the right brow is up, the left one down on the shut eye
        let up = if s < 0.0 { 0.24 } else { -0.12 };
        let brow = [[s * 0.25, -2.1, 0.55 + up * 0.5], [s * 0.75, -2.1, 0.72 + up], [s * 1.35, -1.72, 0.55 + up]];
        o.push(add(l.tube(&brow, &[cfg.pick(0.28, 0.36), cfg.pick(0.32, 0.4), cfg.pick(0.24, 0.34)]), 0.08));
        // moustache, turned up at the ends
        o.extend(lock(cfg, &l, &[[s * 0.15, -2.3, -1.1], [s * 0.85, -2.2, -1.35], [s * 1.5, -1.95, -1.2], [s * 1.85, -1.75, -0.8]], [0.0, 0.0, 1.0], 0.22, 2, (0.34, 0.27), 0.08));
    }
    // left eye: lid closed, creased at the corner
    o.push(add(l.ell([0.72, -1.8, 0.02], [0.5, 0.36, 0.42]), 0.05));
    let slit = [[0.28, -2.12, -0.02], [0.72, -2.18, -0.16], [1.18, -1.98, -0.02]];
    o.push(sub(l.tube(&slit, &[cfg.pick(0.09, 0.14)]), 0.03));
    if !cfg.fdm {
        for z in [-0.18, 0.12] {
            o.push(sub(l.tube(&[[1.25, -1.9, 0.0], [1.6, -1.55, z]], &[0.08]), 0.03));
        }
    }
    // beard
    o.push(add(l.ell([0.0, -1.3, -2.2], [1.5, 0.95, 1.0]), 0.2));
    for x in [-1.3, -0.65, 0.0, 0.65, 1.3_f64] {
        let end = -3.7 + 0.5 * x.abs();
        o.extend(lock(cfg, &l, &[[x, -1.6 + 0.3 * x.abs(), -1.65], [x * 1.12, -2.05 + 0.3 * x.abs(), -2.6], [x * 0.95, -1.75 + 0.2 * x.abs(), end]], [1.0, 0.0, 0.0], 0.34, 3, (0.33, 0.27), 0.1));
    }
    // cap: felt, cut off along the brow
    let felt = l.tube(&HAT.map(|(p, _)| p), &HAT.map(|(_, r)| r));
    let (lo, hi) = felt.bbox();
    let lumps = Noise3::new(1.1, 1766);
    let cloth = move |p: V3| {
        let q = l.local(p);
        smax(felt.at(p) + 0.07 * lumps.at(p), (1.0 - 0.1 * q[1] - q[2]) * l.s, 0.1)
    };
    o.push(add(Func(cloth, lo, hi), 0.04));
    let brim: Vec<[f64; 3]> = linspace(0.0, TAU, 33).map(|a| [2.15 * a.sin(), 0.3 - 2.3 * a.cos(), 1.18 + 0.23 * a.cos()]).collect();
    o.push(add(l.tube(&brim, &[cfg.pick(0.42, 0.55)]), 0.08));
    // round patches, like the scales on a toadstool
    let spots = [(-22.0, 2.35, 0.62), (38.0, 3.1, 0.56), (-68.0, 3.3, 0.5), (92.0, 2.3, 0.6), (150.0, 2.9, 0.62), (-140.0, 2.3, 0.6), (-8.0, 4.0, 0.42)];
    for (deg, z, r) in spots {
        let (p, n) = on_hat(&l, deg, z);
        let r = cfg.fdm_min(r, 0.52);
        o.push(add(Ellipsoid(p, v(r, r, cfg.pick(0.27, 0.36)), basis(n, l.dir(0.0, 0.0, 1.0))), 0.04));
    }
    o.extend(snail(cfg, &Local(l.p(1.6, 1.03, 5.3) + l.dir(0.0, 0.0, 1.0) * 0.72, l.r * rot(0.0, 0.0, 78.0), 1.0)));
    o
}

/// Snail on the bend of the cap, on its way to the tip; -y is forward, the origin on what it crawls over.
fn snail(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = cfg.pick(0.27, 0.45);
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.05], [0.5, 1.55, 0.36]), 0.06),
        add(l.tube(&[[0.0, -0.75, 0.15], [0.0, -1.3, 0.45], [0.0, -1.6, 0.95]], &[0.42, 0.42, cfg.pick(0.38, 0.46)]), 0.1),
        add(l.ell([0.0, 0.3, 0.98], [cfg.pick(0.62, 0.68), 1.0, 0.98]), 0.05),
    ];
    for s in [-1.0, 1.0] {
        let eye = [s * cfg.pick(0.42, 0.5), -1.95, 1.75];
        o.push(add(l.cone([s * 0.14, -1.62, 1.05], eye, r, r * 0.95), 0.05));
        o.push(add(l.sphere(eye, r + 0.07), 0.03));
        o.push(add(l.sphere([s * 0.6, 0.3, 0.98], cfg.pick(0.3, 0.36)), 0.05)); // hub of the shell
        if !cfg.fdm {
            // the coil, cut into both sides
            let coil: Vec<[f64; 3]> = linspace(0.0, 1.7 * TAU, 30)
                .map(|a| {
                    let q = 0.36 + 0.5 * a / (1.7 * TAU);
                    [s * (0.03 + 0.62 * (1.0 - (q / 0.99).powi(2)).sqrt()), 0.3 - q * a.cos(), 0.98 + q * a.sin()]
                })
                .collect();
            o.push(sub(l.tube(&coil, &[0.09]), 0.03));
        }
    }
    o
}

/// Basket on the ground, its handle over his forearm, half full of ceps.
fn basket(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(BASKET, M3::ID, 1.0);
    let rad = |z: f64| 1.7 + 0.13 * z;
    let (n, amp) = cfg.choose((9.0, 0.12), (7.0, 0.09));
    let row = cfg.pick(0.62, 1.0);
    let wicker = move |p: V3| {
        let q = p - BASKET;
        let r = q[0].hypot(q[1]);
        // every row of canes passes the stakes on the other side
        let weave = amp * (n * q[0].atan2(q[1])).sin() * (PI * q[2] / row).sin();
        let wall = smax((r - rad(q[2]) - weave) * 0.8, q[2] - BASKET_TALL, 0.2);
        // hollow at the top only: the ceps lie on the rest
        smax(wall, -(r - rad(q[2]) + 0.6).max(BASKET_TALL - 1.0 - q[2]) * 0.8, 0.1)
    };
    let e = v(2.6, 2.6, 0.0);
    let mut o = vec![add(Func(wicker, BASKET - e - UP * 0.6, BASKET + e + UP * (BASKET_TALL + 0.3)), 0.0)];
    for (z, t) in [(0.25, 0.3), (BASKET_TALL, 0.4)] {
        o.push(add(hoop(l.p(0.0, 0.0, z), UP, rad(z), cfg.pick(t, 0.5)), 0.05));
    }
    // the handle crosses the forearm at a right angle and lies on it
    let (a, b) = (j.elbow[1.0], j.hand[1.0]);
    let t = (BASKET - a).with_z(0.0).dot((b - a).with_z(0.0)) / (b - a).with_z(0.0).dot((b - a).with_z(0.0));
    let r = cfg.pick(0.42, 0.55);
    let top = mix(a, b, t) + UP * (0.62 + 0.6 * r);
    let across = (b - a).with_z(0.0).unit().cross(UP);
    let rim = |s: f64, z: f64, k: f64| l.p(0.0, 0.0, z) + across * (s * rad(BASKET_TALL) * k);
    let bow = [rim(-1.0, BASKET_TALL - 0.5, 0.97), rim(-1.0, BASKET_TALL + 1.6, 0.98), top - across * 0.95 - UP * 0.25, top, top + across * 0.95 - UP * 0.25, rim(1.0, BASKET_TALL + 1.6, 0.98), rim(1.0, BASKET_TALL - 0.5, 0.97)];
    o.push(add(curve(&bow, &[r]), 0.06));
    if !cfg.fdm {
        // cane wound round it, on the front side of the arm
        for k in [0.15, 0.4, 0.65] {
            for s in [-1.0, 1.0] {
                let p = mix(bow[if s < 0.0 { 0 } else { 6 }], bow[if s < 0.0 { 1 } else { 5 }], 0.35 + k);
                o.push(add(hoop(p, v(0.0, 0.35, 1.0), r - 0.08, 0.19), 0.03));
            }
        }
    }
    // ceps: fat stems, smooth caps
    let z = BASKET_TALL - 0.55;
    for (x, y, z, r, lean) in [
        (-0.75, -0.95, z + 0.25, 1.0, v(-0.3, -0.5, 1.0)),
        (0.95, -0.75, z + 0.3, 0.92, v(0.45, -0.35, 1.0)),
        (-0.7, 0.9, z + 0.25, 0.95, v(-0.25, 0.4, 1.0)),
        (0.85, 0.85, z + 0.2, 0.9, v(0.4, 0.5, 1.0)),
    ] {
        let m = basis(lean, v(0.0, 1.0, 0.0));
        let c = l.p(x, y, z);
        o.push(add(Clip(Ellipsoid(c, v(r, r, 0.8), m), Func(move |p: V3| -(p - c).dot(lean.unit()) - 0.25, c - V3::splat(1.2), c + V3::splat(1.2)), 0.2), 0.03));
        o.push(add(Cone(c - lean.unit() * 0.9, c, 0.55, 0.5), 0.05));
    }
    // one lies across the others, stem to the front
    o.push(add(l.cone([0.0, -1.35, z + 0.75], [0.05, -0.1, z + 0.75], 0.58, cfg.pick(0.42, 0.52)), 0.04));
    o.push(add(l.ell([0.05, 0.25, z + 0.75], [0.85, 0.5, 0.8]), 0.05));
    o
}

/// His field book, open on the moss: the toadstool drawn on one page, a question mark on the other, a pencil in the fold.
fn field_book(cfg: &Cfg) -> Vec<Op> {
    // he reads it from his side: the head of the pages (+y here) is turned to the viewer
    let l = Local(BOOK, rot(0.0, 0.0, 180.0 - 24.0), 1.0);
    let (w, h) = (2.05, 1.45);
    let swell = move |x: f64| 0.62 + 0.34 * (PI * (x.abs() / w).min(1.0).powf(0.7)).sin();
    let pages = move |p: V3| {
        let q = l.local(p);
        smax(smax((q[2] - swell(q[0])) * 0.85, -0.4 - q[2], 0.08), smax(q[0].abs() - w, q[1].abs() - h, 0.1), 0.08)
    };
    let (mid, e) = (l.p(0.0, 0.0, 0.35), l.r.extent(v(w + 0.1, h + 0.1, 0.9)));
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 0.12], [w + 0.22, h + 0.22, cfg.pick(0.24, 0.35)], 0.1), 0.0),
        add(Func(pages, mid - e, mid + e), 0.03),
    ];
    let ink = cfg.pick(0.12, 0.2);
    let mut draw = |p: &[[f64; 2]]| o.push(sub(l.tube(&p.iter().map(|q| [q[0], q[1], swell(q[0]) + 0.02]).collect::<Vec<_>>(), &[ink]), 0.02));
    // cap and stem
    draw(&[[-1.6, 0.05], [-1.45, 0.6], [-1.05, 0.85], [-0.65, 0.6], [-0.5, 0.05]]);
    draw(&[[-1.6, 0.05], [-0.5, 0.05]]);
    draw(&[[-1.05, 0.05], [-1.05, -0.9]]);
    // question mark
    draw(&[[0.7, 0.5], [0.85, 0.85], [1.25, 0.9], [1.45, 0.55], [1.2, 0.15], [1.08, -0.3]]);
    draw(&[[1.08, -0.8], [1.09, -0.86]]);
    let r = cfg.pick(0.32, 0.5);
    o.push(add(l.cone([0.02, -1.3, 0.72], [0.0, 1.0, 0.74], r, r), 0.03));
    o.push(add(l.cone([0.0, 1.0, 0.74], [0.0, 1.6, 0.72], r, cfg.pick(0.27, 0.45)), 0.02));
    o
}

/// Moss in cushions, the ring of toadstools, and the stub of the one he cut.
fn glade(cfg: &Cfg) -> Vec<Op> {
    let (coarse, tuft) = (Noise3::new(2.3, 1766), Noise3::new(0.62, 66));
    let deep = cfg.pick(0.13, 0.08);
    let relief = move |x: f64, y: f64| {
        let p = v(x, y, 0.0);
        let moss = (0.5 + 0.4 * coarse.at(p)).clamp(0.15, 0.95) + deep * tuft.at(p);
        // pressed flat under his boots
        let foot = FEET.both().map(|(s, a)| {
            let (f, q) = (TOES[s].unit(), p - a.with_z(0.0));
            ((q.dot(f) - 0.75) / 2.2).hypot(q.dot(f.cross(UP)) / 1.2)
        });
        // and under what stands on it
        let flat = [(BOOK, 2.5), (MOUSE, 1.9), (BASKET, 1.9)].map(|(c, r)| (x - c[0]).hypot(y - c[1]) / r);
        let near = flat.into_iter().chain(foot).fold(f64::MAX, f64::min);
        0.32 + (moss - 0.32) * smoothstep(0.9, 1.3, near)
    };
    let mut o = vec![ground(base_dims(DIAM).2, 1.3, relief)];
    // clockwise from the front, as degrees toward his left; the gap is at the front
    let ring = [
        (31.0, 1.25, 1.35),
        (60.0, 1.0, 0.95),
        (112.0, 1.3, 1.5),
        (136.0, 1.05, 1.05),
        (160.0, 1.6, 2.1),
        (187.0, 1.15, 1.2),
        (211.0, 1.5, 1.75),
        (237.0, 1.05, 1.0),
        (260.0, 1.35, 1.5),
        (284.0, 1.0, 0.9),
    ];
    for (i, (deg, r, len)) in ring.into_iter().enumerate() {
        let a = f64::to_radians(deg);
        let p = at(9.25 * a.sin(), -9.25 * a.cos(), 0.3);
        let lean = v(0.12 * (2.1 * i as f64).sin(), 0.12 * (1.3 * i as f64).cos(), 1.0).unit();
        toadstool(cfg, p, lean, cfg.fdm_min(r, 1.15), len, 20 + i as i64, &mut o);
    }
    // the stub, cut on a slant
    let stub = at(1.0, -9.1, 0.0);
    let slant = v(0.3, -0.35, 1.0).unit();
    let cut = Func(move |p: V3| (p - stub - UP * 1.15).dot(slant), stub - V3::splat(1.5), stub + V3::splat(2.0));
    o.push(add(Clip(union![0.3; Cone(stub - UP * 0.4, stub + UP * 1.6, 0.62, 0.5), Sphere(stub + UP * 0.2, 0.8)], cut, 0.06), 0.12));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = glade(cfg);
    ops.extend(clothes(cfg, &j)); // before the props: the body blends over a wide radius
    ops.extend(basket(cfg, &j));
    ops.extend(field_book(cfg));
    ops.extend(mouse(cfg, &Local(MOUSE, rot(0.0, 0.0, 14.0), 0.95), &[[0.0, 0.8, 0.2], [0.9, 1.15, 0.2], [1.7, 0.7, 0.15], [1.9, -0.2, 0.1]]));
    ops.extend(knife(cfg));
    ops.extend(arm(cfg, &j, 1.0, BLADE.unit(), cfg.r_haft(0.45)));
    ops.extend(head(cfg, &j));
    // after the beard, so that the cap keeps its edge against it
    ops.extend(found(cfg));
    ops.extend(arm(cfg, &j, -1.0, STEM.unit(), cfg.r_haft(0.46)));
    let f: Field = field(cfg, &ops, 0.112);
    Ok(finish(cfg, f, DIAM)?.into())
}
