//! Dairymaid (#1721), Medium NPC, 25 mm base: two full pails on a yoke, both hands on the ropes. The left pail swings
//! forward and slops over, and the cat that has been following her for this is already at the puddle.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::bandit;
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Sphere, Tube};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const S: f64 = 0.93;
/// End of the yoke at her left, in the frame of the chest.
const END: [f64; 3] = [7.7, 0.5, 3.35];
/// Height of a pail, and of the top of its bail above its bottom.
const TALL: f64 = 4.6;
const BAIL: f64 = 7.0;
/// Middle of the spilled milk, and of the cat.
const SPILL: V3 = at0(7.0, -4.7);
const CAT: V3 = at0(1.9, -8.3);
const STOOL: V3 = at0(-6.3, 5.7);

const fn at0(x: f64, y: f64) -> V3 {
    v(x, y, H)
}

fn joints() -> Joints {
    let hand = |s: f64| at(s * 7.0, -0.7, 15.9);
    Pose {
        scale: S,
        pelvis: at(0.0, 0.6, 13.9),
        pelvis_rot: v(3.0, 0.0, -3.0),
        chest_rot: v(5.0, 0.0, 5.0),
        head_rot: v(10.0, 0.0, 26.0),
        head_scale: 1.12,
        span_mul: 0.86,
        hand: Sides(hand(-1.0), hand(1.0)),
        elbow_pole: Sides(v(-0.6, 0.8, -0.6), v(0.6, 0.8, -0.6)),
        ankle: Sides(at(-1.5, -2.4, 1.3), at(1.6, 3.9, 1.3)),
        knee_pole: Sides(v(-0.1, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        toe: Sides(v(-0.1, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Radius of a pail at height z.
fn stave_r(z: f64) -> f64 {
    1.95 + 0.1 * z
}

/// Frame of a pail: the middle of its bottom, z toward the bail. The left one swings forward.
fn pail_frame(s: f64) -> Local {
    let (top, m) = if s > 0.0 { (at(7.8, -1.3, 11.7), rot(20.0, 0.0, 0.0)) } else { (at(-7.8, 0.1, 11.5), rot(-5.0, 0.0, 0.0)) };
    Local(top - m * v(0.0, 0.0, BAIL), m, 1.0)
}

/// Skirt in the frame of the pelvis, `out` mm wider.
fn skirt(cfg: &Cfg, j: &Joints, out: f64) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let (n, m) = cfg.choose((9.0, 14.0), (7.0, 11.0));
    let deep = cfg.pick(1.0, 0.85);
    let rows = [
        [-10.9, 4.9, 5.0, 0.0, -0.2],
        [-8.0, 4.6, 4.6, 0.0, -0.15],
        [-5.0, 4.15, 4.05, 0.0, -0.15],
        [-2.5, 3.75, 3.45, 0.0, -0.1],
        [0.0, 3.35, 2.85, 0.0, 0.0],
        [1.6, 2.6, 2.2, 0.0, 0.05],
        [2.8, 2.15, 1.8, 0.0, 0.05],
        [3.4, 2.2, 1.8, 0.0, 0.05],
    ];
    Gown {
        rows: rows.iter().map(|r| [r[0], r[1] + out, r[2] + out, r[3], r[4]]).collect(),
        folds: move |a: f64, z: f64| {
            let amp = interp(z, &[(-10.9, 0.42), (-6.0, 0.32), (-2.0, 0.18), (1.0, 0.09), (2.8, 0.0)]);
            // the hem swings after the leg that is in front
            let turn = a + 0.03 * (z + 2.0);
            deep * amp * ((n * turn).sin() + 0.4 * (m * turn + 1.1).sin())
        },
        frame: Local(j.pelvis, j.rp, 1.0),
    }
}

/// Blouse, in the frame of the chest; the bodice is the same shape `out` mm wider.
fn blouse(j: &Joints, out: f64) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let rows = [
        [-3.4, 2.2, 1.85, 0.0, 0.05],
        [-2.6, 2.1, 1.75, 0.0, 0.05],
        [-1.0, 2.5, 2.0, 0.0, 0.0],
        [0.6, 2.8, 2.05, 0.0, 0.0],
        [1.8, 2.8, 1.85, 0.0, 0.05],
        [2.5, 2.2, 1.45, 0.0, 0.1],
        [3.0, 1.4, 1.1, 0.0, 0.12],
    ];
    Gown {
        rows: rows.iter().map(|r| [r[0], r[1] + out, r[2] + out, r[3], r[4]]).collect(),
        folds: |_: f64, _: f64| 0.0,
        frame: Local(j.chest, j.rc, 1.0),
    }
}

/// Half the width of the apron as an angle (degrees) at a height in the frame of the pelvis.
fn apron_half(z: f64) -> f64 {
    interp(z, &[(-8.3, 37.0), (-3.0, 40.0), (2.6, 47.0)])
}

fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let cloth = skirt(cfg, j, 0.0);
    let l = cloth.frame;
    let mut o = vec![add(cloth, 0.0)];
    // the knee in front pushes the cloth; hollow under the hem
    o.push(add(Ellipsoid(mix(j.hip[-1.0], j.knee[-1.0], 0.8), v(1.7, 1.7, 2.6), M3::ID), 1.1));
    o.push(sub(l.ell([0.0, 0.0, -11.5], [4.1, 4.2, 2.0]), 0.12));
    // apron
    let front = Func(
        move |p: V3| {
            let q = l.r.inv(p - l.c);
            let side = (q[0].atan2(-q[1]).abs() - apron_half(q[2]).to_radians()).clamp(-1.0, 1.0) * q[0].hypot(q[1]).max(0.5);
            (side * 0.8).max(q[2] - 2.7).max(-8.3 - q[2])
        },
        l.c - v(6.0, 7.0, 9.5),
        l.c + v(6.0, 3.0, 4.0),
    );
    o.push(add(Clip(skirt(cfg, j, cfg.pick(0.26, 0.4)), front, 0.1), 0.05));
    let edge = skirt(cfg, j, 0.2);
    let side = |s: f64| [2.4, 0.0, -2.5, -5.0, -7.0, -8.2].map(|z| (s * apron_half(z), z));
    let mut line = side(-1.0).to_vec();
    line.extend(linspace(-28.0, 28.0, 7).map(|a| (a, -8.25)));
    line.extend(side(1.0).into_iter().rev());
    o.push(add(Tube::new(&edge.line(&line, 0.0), &vec![cfg.pick(0.31, 0.46); line.len()], true), 0.06));
    o.push(add(edge.band(-180.0, 180.0, 2.65, 0.0, cfg.pick(0.4, 0.55)), 0.08)); // its band, tied behind
    let (c, n) = edge.on(180.0, 2.6, 0.4);
    o.push(add(Sphere(c, 0.6), 0.1));
    for s in [-1.0, 1.0] {
        let r = cfg.pick(0.34, 0.5);
        o.push(add(curve(&[c, c + v(s * 0.9, 0.0, 0.75) + n * 0.4, c + v(s * 1.7, 0.0, 0.1) + n * 0.3, c + v(s * 0.8, 0.0, -0.15), c], &[r]), 0.06));
        o.push(add(curve(&[c, edge.on(180.0 - s * 9.0, 0.8, 0.35).0, edge.on(180.0 - s * 13.0, -1.4, 0.3).0], &[r, r + 0.08]), 0.08));
    }

    // blouse with a round neck, the laced bodice over it
    let c = Local(j.chest, j.rc, 1.0);
    let bust = |s: f64, g: f64| c.ell([s * 0.98, -1.4, 0.15], [1.08 + g, 0.82 + g, 1.0 + g]);
    o.push(add(blouse(j, 0.0), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(bust(s, 0.0), 0.7));
    }
    o.push(sub(c.ell([0.0, -1.75, 2.9], [1.05, 1.2, 1.2]), 0.25));
    let g = cfg.pick(0.24, 0.36);
    let scoop = move |p: V3| {
        let q = c.r.inv(p - c.c);
        (q[2] - 0.5 - 0.22 * q[0] * q[0]) * 0.75
    };
    let e = V3::splat(5.0);
    o.push(add(Clip(union![0.7; blouse(j, g), bust(-1.0, g), bust(1.0, g)], Func(scoop, c.c - e, c.c + e), 0.1), 0.05));
    let laced = blouse(j, g);
    let r = cfg.pick(0.3, 0.46);
    for s in [-1.0, 1.0] {
        // edges of the opening, the straps and the peplum
        o.push(add(curve(&laced.line(&[(s * 17.0, 0.35), (s * 15.0, -1.0), (s * 13.0, -2.6)], 0.12), &[r]), 0.06));
        let strap = [[s * 1.55, -1.95, 1.0], [s * 1.7, -1.3, 2.1], [s * 1.72, 0.0, 2.8], [s * 1.65, 1.2, 2.5], [s * 1.5, 1.95, 1.0]];
        o.push(add(c.tube(&strap, &[cfg.pick(0.36, 0.5)]), 0.08));
    }
    let n = cfg.choose(5, 3);
    let rungs: Vec<f64> = linspace(0.1, -2.4, n).collect();
    for z in rungs.windows(2) {
        for s in [-1.0, 1.0] {
            o.push(add(Tube::new(&laced.line(&[(-s * 14.0, z[0]), (0.0, 0.5 * (z[0] + z[1])), (s * 14.0, z[1])], 0.24), &[r; 3], true), 0.03));
        }
    }
    // bow of the lace at the top
    let (k, _) = laced.on(0.0, 0.35, 0.4);
    for s in [-1.0, 1.0] {
        o.push(add(curve(&[k, k + j.rc * v(s * 0.75, -0.15, 0.35), k + j.rc * v(s * 0.95, 0.0, -0.15), k], &[r]), 0.05));
    }
    o
}

/// Wooden shoe with a high instep and an upturned point; `a` is the ankle.
fn clog(cfg: &Cfg, a: V3, toe: V3) -> Vec<Op> {
    let f = toe.with_z(0.0).unit();
    let l = Local(a.with_z(H + 0.15), M3([f.cross(UP), f, UP]), S);
    vec![
        add(union![0.4; l.ell([0.0, -0.2, 0.9], [1.0, 1.15, 0.9]), l.ell([0.0, 1.3, 0.75], [1.05, 1.65, 0.78])], 0.0),
        add(l.tube(&[[0.0, 2.1, 0.65], [0.0, 2.85, 0.9], [0.0, 3.25, 1.4]], &[0.62, 0.5, cfg.pick(0.34, 0.52)]), 0.2),
        add(l.cuboid([0.0, -0.6, 0.12], [0.82, 0.6, 0.32], 0.1), 0.06), // heel and tread
        add(l.cuboid([0.0, 1.5, 0.12], [0.85, 0.75, 0.32], 0.1), 0.06),
        add(hoop(l.p(0.0, 0.0, 1.5), l.dir(0.0, -0.3, 1.0), 0.86, cfg.pick(0.32, 0.45)), 0.06),
    ]
}

/// Neck, arms, hands on the ropes, stockings and wooden shoes.
fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, S);
    let mut o = vec![add(Cone(c.p(0.0, 0.35, 2.2), j.neck + j.rh * v(0.0, 0.1, 1.2), 1.0 * S, 0.84 * S), 0.3)];
    let r = cfg.pick(0.38, 0.5);
    for s in [-1.0, 1.0] {
        o.extend(sleeved(cfg, j.sh[s], j.elbow[s], j.wrist[s], 0.78));
        let (h, w) = (j.hand[s], j.wrist[s]);
        // both thumbs up the rope
        let a = (rope(j, s)[0] - h).unit();
        let out = (w - h).perp(a).unit();
        o.extend(grip(cfg, h, a * s, out, r, 0.86, s));
        o.push(add(Cone(w, h + out * (r + 0.35), 0.5, 0.5), 0.22));
        o.extend(bandit::leg_ops(j, s, 0.8));
        o.extend(clog(cfg, j.ankle[s], j.toe[s]));
    }
    o
}

/// The rope of one side: the end of the yoke, her hand, the bail.
fn rope(j: &Joints, s: f64) -> [V3; 3] {
    let end = Local(j.chest, j.rc, 1.0).p(s * END[0], END[1], END[2]);
    [end, j.hand[s], pail_frame(s).p(0.0, 0.0, BAIL)]
}

/// Her face, turned down to the cat, in a white cap with a frill.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = woman(cfg, &l, &Woman {
        look: (0.12, -0.12),
        brows: [0.26, 0.12],
        nose: (0.46, 0.24),
        broad: 1.0,
        mouth: [[-0.62, -1.84, -1.22], [-0.2, -2.1, -1.37], [0.3, -2.08, -1.35], [0.72, -1.8, -1.12]],
    });
    // the cap sits on a plane that rises toward the forehead
    let m = Local(l.p(0.0, 0.35, 0.35), l.r * rot(-32.0, 0.0, 0.0), l.s);
    let pleat = cfg.pick(0.09, 0.0);
    let crown = move |p: V3| {
        let q = m.r.inv(p - m.c) / m.s;
        let u = q - v(0.0, 0.15, 0.55);
        let ball = (u.zip(v(2.35, 2.4, 2.15), |a, r| a / r).len() - 1.0) * 2.15;
        // gathers that rise from the band
        let gather = pleat * (22.0 * q[0].atan2(q[1])).cos() * smoothstep(2.2, 0.4, q[2]);
        smax(ball + gather, -0.1 - q[2], 0.2) * 0.85 * m.s
    };
    let (n, half) = (cfg.choose(11.0, 7.0), cfg.pick(0.31, 0.46) / l.s);
    let frill = move |p: V3| {
        let q = m.r.inv(p - m.c) / m.s;
        let r = q[0].hypot(q[1]);
        let wave = 0.34 * smoothstep(2.1, 3.1, r) * (n * q[0].atan2(q[1])).cos();
        smax((q[2] - wave).abs() - half, (r - 3.05).max(1.7 - r), 0.12) * 0.75 * m.s
    };
    let (c, e) = (m.p(0.0, 0.0, 0.6), V3::splat(3.7 * m.s));
    o.push(add(Func(crown, c - e, c + e), 0.08));
    o.push(add(Func(frill, c - e, c + e), 0.08));
    let band: Vec<V3> = linspace(0.0, TAU, 41).map(|a| m.p(2.3 * a.sin(), 2.35 * a.cos(), 0.3)).collect();
    o.push(add(Tube::new(&band, &[cfg.pick(0.36, 0.5); 41], true), 0.06));
    // bow on the ribbon, over her right temple
    let k = m.p(-1.75, -1.65, 0.4);
    for s in [-1.0, 1.0] {
        let side = m.dir(0.7 * s, -0.7 * s, 0.35);
        let out = m.dir(-0.7, -0.7, 0.0);
        o.push(add(curve(&[k, k + side * 0.8 + out * 0.35, k + side * 1.05 - m.dir(0.0, 0.0, 1.0) * 0.4, k], &[cfg.pick(0.31, 0.48)]), 0.06));
    }
    o
}

/// One pail: staves, two hoops, ears, bail, the milk rippling below the rim. `level`: height of the milk in the middle.
fn pail(cfg: &Cfg, l: Local, level: f64) -> Vec<Op> {
    let n = cfg.choose(14.0, 10.0);
    let (joint, wall) = (cfg.pick(0.12, 0.14), cfg.pick(0.55, 0.85));
    let surface = l.p(0.0, 0.0, level); // the milk stays level when the pail tilts
    let staves = move |p: V3| {
        let q = l.r.inv(p - l.c);
        let (r, a) = (q[0].hypot(q[1]), q[0].atan2(q[1]));
        let groove = joint * (1.0 - (0.5 * n * a).sin().abs() * 5.0).max(0.0);
        let out = smax((r - stave_r(q[2]) + groove) * 0.9, (q[2] - TALL).max(-q[2]), 0.1);
        let ripple = 0.1 * (TAU * (q[0] - 0.5).hypot(q[1] + 0.4) / 1.1).cos();
        smax(out, -(r - stave_r(q[2]) + wall).max(ripple - (p - surface)[2]), 0.08)
    };
    let (c, e) = (l.p(0.0, 0.0, TALL / 2.0), V3::splat(3.5));
    let mut o = vec![add(Func(staves, c - e, c + e), 0.0)];
    let axis = l.dir(0.0, 0.0, 1.0);
    for z in [0.95, 3.35] {
        for dz in cfg.choose(vec![-0.22, 0.22], vec![0.0]) {
            o.push(add(hoop(l.p(0.0, 0.0, z + dz), axis, stave_r(z + dz), cfg.pick(0.3, 0.45)), 0.04));
        }
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.cuboid([s * (stave_r(TALL) - 0.2), 0.0, TALL + 0.1], [0.36, 0.62, 0.75], 0.15), 0.06)); // ears
    }
    let arc = [[-2.25, 0.0, TALL + 0.35], [-1.9, 0.0, TALL + 1.6], [0.0, 0.0, BAIL], [1.9, 0.0, TALL + 1.6], [2.25, 0.0, TALL + 0.35]];
    o.push(add(l.tube(&arc, &[cfg.pick(0.36, 0.5)]), 0.06));
    o
}

/// The yoke across her shoulders, its ropes and pails, and the milk that runs over.
fn load(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, 1.0);
    let mut half = vec![END, [5.2, 0.75, 3.75], [2.8, 1.15, 3.7]];
    half.push([0.0, 1.9, 3.35]);
    let line: Vec<[f64; 3]> = half.iter().map(|q| [-q[0], q[1], q[2]]).chain(half.iter().rev().skip(1).copied()).collect();
    let mut o = vec![add(c.tube(&line, &[0.52, 0.64, 0.78, 0.82, 0.78, 0.64, 0.52]), 0.05)];
    let r = cfg.pick(0.38, 0.5);
    for s in [-1.0, 1.0] {
        let [end, hand, bail] = rope(j, s);
        o.push(add(c.sphere([s * (END[0] + 0.45), END[1] - 0.05, END[2] - 0.05], 0.66), 0.1)); // knob
        for dx in cfg.choose(vec![-0.35, 0.05], vec![-0.15]) {
            o.push(add(hoop(end + j.rc * v(s * dx, 0.0, 0.0), j.rc * v(1.0, 0.0, 0.0), 0.55, r), 0.05));
        }
        o.push(add(curve(&[end - UP * 0.4, mix(end, hand, 0.5) - v(s * 0.1, 0.0, 0.0), hand, mix(hand, bail, 0.5), bail], &[r]), 0.06));
        // the hook that takes the bail
        o.push(add(Sphere(bail + UP * 0.45, r + 0.22), 0.1));
        o.push(add(hoop(bail + UP * 0.05, v(0.0, 1.0, 0.0), 0.5, cfg.pick(0.34, 0.48)), 0.06));
        o.extend(pail(cfg, pail_frame(s), if s > 0.0 { TALL - 0.75 } else { TALL - 0.95 }));
    }
    // over the lip of the left pail, down to the grass
    let l = pail_frame(1.0);
    let lip = stave_r(TALL);
    let over = [l.p(-0.2, -1.2, TALL - 0.8), l.p(-0.2, -lip + 0.1, TALL + 0.05), l.p(-0.2, -lip - 0.65, TALL - 0.7)];
    let mut fall = over.to_vec();
    let last = over[2];
    fall.push(v(last[0] - 0.1, last[1] - 0.55, H + 4.6));
    fall.push(v(last[0] - 0.2, last[1] - 0.75, H + 2.2));
    fall.push(v(last[0] - 0.25, last[1] - 0.8, H));
    o.push(add(curve(&fall, &[0.75, 0.7, 0.62, 0.5, 0.52, 0.68]), 0.15));
    o.push(add(Ellipsoid(over[1] - UP * 0.15, v(1.0, 0.7, 0.4), l.r), 0.2));
    // splashes round its foot
    let foot = fall[5];
    for a in round(cfg.choose(6, 4), 0.4) {
        let d = v(a.cos(), a.sin(), 0.0);
        o.push(add(curve(&[foot + UP * 0.1, foot + d * 0.75 + UP * 0.55, foot + d * 1.15 + UP * 1.0], &[0.45, 0.36, cfg.pick(0.32, 0.5)]), 0.12));
    }
    o
}

/// The cat, crouched at the milk with its eyes shut and its tail in the air.
fn cat(cfg: &Cfg) -> Vec<Op> {
    let l = Local(CAT + UP * 0.15, rot(0.0, 0.0, 121.0), 0.95);
    let mut o = vec![
        add(l.tube(&[[0.0, 1.7, 1.5], [0.0, 0.2, 1.65], [0.0, -1.3, 1.3]], &[1.25, 1.12, 0.92]), 0.1),
        add(l.tube(&[[0.0, 2.6, 1.5], [0.35, 3.4, 2.1], [0.3, 3.55, 3.6], [-0.35, 3.2, 4.7]], &[0.55, 0.52, 0.5, cfg.pick(0.44, 0.52)]), 0.2),
    ];
    let h = Local(l.p(0.0, -2.35, 1.4), l.r * rot(22.0, 0.0, 0.0), 0.86);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.3, 1.08, 1.02]), 0.25));
    o.push(add(h.ell([0.0, -0.9, -0.35], [0.64, 0.5, 0.42]), 0.14));
    o.push(add(h.sphere([0.0, -1.38, -0.16], cfg.pick(0.17, 0.28)), 0.05));
    o.push(add(h.cone([0.0, -1.15, -0.55], [0.0, -1.35, -1.5], cfg.pick(0.36, 0.56), cfg.pick(0.36, 0.56)), 0.08)); // tongue in the milk
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 0.9, 1.45, 1.1], [0.72, 1.3, 1.12]), 0.2)); // haunch
        o.push(add(l.ell([s * 1.0, 0.6, 0.3], [0.45, 0.85, 0.36]), 0.12));
        o.push(add(l.tube(&[[s * 0.7, -0.9, 1.5], [s * 0.95, -0.7, 0.8], [s * 0.85, -1.5, 0.3]], &[0.6, 0.48, 0.45]), 0.15));
        o.push(add(h.cone([s * 0.75, 0.1, 0.6], [s * 1.12, 0.2, 1.5], 0.55, cfg.pick(0.26, 0.52)), 0.12));
        o.push(sub(h.cone([s * 0.86, -0.38, 0.85], [s * 1.08, -0.12, 1.35], 0.2, 0.1), 0.05));
        if !cfg.fdm {
            o.push(sub(h.tube(&[[s * 0.25, -1.08, 0.2], [s * 0.52, -1.02, 0.04], [s * 0.82, -0.82, 0.2]], &[0.1]), 0.03));
        }
    }
    if !cfg.fdm {
        for y in [-0.6, 0.1, 0.8, 1.5, 2.2] {
            // tabby stripes
            let stripe: Vec<[f64; 3]> = linspace(-65.0, 65.0, 7).map(|a: f64| {
                let (n, c) = a.to_radians().sin_cos();
                [1.28 * n, y + 0.12 * n.abs(), 1.55 + 1.28 * c]
            }).collect();
            o.push(sub(l.tube(&stripe, &[0.08, 0.13, 0.08]), 0.06));
        }
    }
    o
}

/// Trodden grass with daisies, the puddle of milk, the milking stool.
fn meadow(cfg: &Cfg, j: &Joints, rng: &mut Rng) -> Vec<Op> {
    let soil = Noise3::new(2.4, 1721);
    let wet = |x: f64, y: f64| {
        let q = v(x, y, H) - SPILL;
        let a = q[1].atan2(q[0]);
        q[0].hypot(q[1]) - 2.75 - 0.35 * (3.0 * a + 0.5).sin() - 0.2 * (5.0 * a).cos()
    };
    let relief = move |x: f64, y: f64| {
        let d = wet(x, y);
        // the milk stands a little above the ground it soaks, with a round edge
        let milk = 0.42 * (1.0 - smoothstep(-0.55, 0.05, d)) + 0.05 * (TAU * (x - 7.4).hypot(y + 4.6) / 1.2).cos() * smoothstep(0.0, -0.8, d);
        let land = 0.3 + 0.16 * soil.at(v(x, y, 0.0));
        land + (0.12 + milk - land) * smoothstep(0.3, 0.0, d)
    };
    let mut o = vec![ground(base_dims(DIAM).2, 1.2, relief)];
    let reach = base_dims(DIAM).2 - 0.6;
    let shoe = [-1.0, 1.0].map(|s| j.ankle[s] + j.toe[s].with_z(0.0).unit() * 1.1);
    let mut left = cfg.choose(120, 45);
    while left > 0 {
        left -= 1;
        let (a, r) = (rng.uniform(0.0, TAU), reach * rng.uniform(0.0, 1.0).sqrt());
        let (x, y) = (r * a.cos(), r * a.sin());
        let (turn, h) = (rng.uniform(-0.8, 0.8), rng.uniform(0.7, 1.5));
        let on_shoe = shoe.iter().any(|q| ((x - q[0]) / 1.7).hypot((y - q[1]) / 3.0) < 1.0);
        let on_cat = (x - CAT[0]).hypot(y - CAT[1]) < 2.7 || (x - 4.4).hypot(y + 6.6) < 1.8;
        if on_shoe || on_cat || wet(x, y) < 0.7 {
            continue;
        }
        // pressed down the way she walks
        let d = v(f64::sin(turn), -f64::cos(turn), 0.0);
        let p = at(x, y, 0.1);
        let tip = p + d * (1.3 * h) + UP * (0.35 * h);
        if tip[0].hypot(tip[1]) > reach + 0.3 {
            continue;
        }
        let r = cfg.pick(0.31, 0.5);
        o.push(add(curve(&[p, p + d * (0.35 * h) + UP * (0.6 * h), tip], &[r + 0.08, r + 0.03, r]), 0.12));
    }
    // daisies
    for (x, y, h) in [(-5.0, -7.2, 1.5), (-7.4, -5.6, 1.1), (-3.6, 9.6, 1.3), (5.2, 8.0, 1.6), (9.6, 3.0, 1.2)] {
        let c = at(x, y, h);
        o.push(add(Cone(at(x, y, -0.2), c, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.12));
        if cfg.fdm {
            o.push(add(Ellipsoid(c, v(1.05, 1.05, 0.5), M3::ID), 0.05));
        } else {
            for a in round(8, 0.2) {
                let d = v(a.cos(), a.sin(), 0.12);
                o.push(add(Cone(c + d * 0.4, c + d * 0.95, 0.3, 0.32), 0.04));
            }
        }
        o.push(add(Sphere(c + UP * 0.2, 0.48), 0.04));
    }
    // three-legged stool with a hand hole
    let seat = Local(STOOL + UP * 3.7, rot(0.0, 0.0, 25.0), 1.0);
    o.push(add(Disc(seat.p(0.0, 0.0, -0.5), seat.p(0.0, 0.0, 0.5), 2.35, 0.22), 0.05));
    for a in round(3, 0.9) {
        let d = v(a.cos(), a.sin(), 0.0);
        o.push(add(Cone(STOOL + d * 1.2 + UP * 3.5, STOOL + d * 1.95 - UP * 0.1, 0.62, 0.5), 0.1));
    }
    o.push(sub(seat.cuboid([0.0, 0.0, 0.6], [0.85, 0.36, 0.45], 0.25), 0.08));
    if !cfg.fdm {
        for x in [-1.5, -0.75, 0.8, 1.55] {
            let y = (2.3_f64.powi(2) - x * x).sqrt();
            let grain = [[x, -y, 0.5], [x + 0.12 * (PI * x).sin(), 0.0, 0.5], [x, y, 0.5]];
            o.push(sub(seat.tube(&grain, &[0.08]), 0.03));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut rng = Rng::new(1721);
    let mut ops = clothes(cfg, &j);
    ops.extend(meadow(cfg, &j, &mut rng)); // after the hollow of the skirt
    ops.extend(body(cfg, &j));
    ops.extend(head(cfg, &j));
    ops.extend(load(cfg, &j));
    ops.extend(cat(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.112), DIAM)?.into())
}
