//! Smuggler (#1742), Medium NPC, 25 mm base: crouched beside his kegs, he shuts the slide of his dark lantern at a noise from
//! the beach. One hand is on the knife in his belt, and his coat hangs open on what is sewn into the lining. The noise is at his
//! feet: a hermit crab has moved into a silver goblet of his and is leaving with it, and with a coin.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::bandit;
use crate::kits::folk::*;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::noise::Noise3;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Field, Func, Op, Prim, Sphere};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const S: f64 = 0.95;
/// Both kegs stand upright: the lantern is on the first, the second is under sailcloth.
const KEG: V3 = v(5.9, -4.7, H + 0.2);
const KEG_TALL: f64 = 6.4;
const HIDDEN: V3 = v(5.3, 5.6, H + 0.2);
const HIDDEN_TALL: f64 = 5.9;
/// Foot of the lantern, on the sunk head of the keg.
const LANTERN: V3 = v(KEG.0[0], KEG.0[1], KEG.0[2] + KEG_TALL - 0.45);
/// Where his hand is on the bar of its slide: angle from the front toward his left, distance from the axis, height.
const SLIDE: (f64, f64, f64) = (-80.0, 3.4, 3.0);
/// The feet, flat on the rock.
const FEET: Sides = Sides(v(-5.0, 4.6, 1.5 + H), v(0.3, -1.6, 1.5 + H));
const TOES: Sides = Sides(v(-0.6, -0.8, 0.0), v(0.05, -1.0, 0.0));
/// Guard of the knife, and the way its hilt points.
const GUARD: V3 = v(-3.0, -0.15, 11.3 + H);
const HILT: V3 = v(-0.3, -0.3, 0.9);

/// Point round an upright axis at c: angle in degrees (0 the front, 90 his left side), radius, height.
fn around(c: V3, deg: f64, r: f64, z: f64) -> V3 {
    let (s, k) = deg.to_radians().sin_cos();
    c + v(r * s, -r * k, z)
}

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(-1.6, 2.4, 10.8),
        pelvis_rot: v(12.0, 0.0, -4.0),
        chest_rot: v(20.0, 0.0, -14.0),
        head_rot: v(-24.0, 4.0, -20.0),
        head_scale: 1.12,
        span_mul: 0.95,
        hand: Sides(GUARD + HILT.unit() * 1.5, around(LANTERN, SLIDE.0, SLIDE.1, SLIDE.2)),
        elbow_pole: Sides(v(-0.8, 0.6, 0.1), v(-0.6, 0.7, 0.0)),
        ankle: FEET,
        knee_pole: Sides(v(-0.55, -1.0, 0.0), v(-0.02, -1.0, 0.0)),
        toe: TOES,
        ..Pose::default()
    }
    .solve()
}

/// The coat above the waist, in the frame of the chest.
fn coat(cfg: &Cfg, j: &Joints) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let deep = cfg.pick(0.09, 0.06);
    Gown {
        rows: vec![
            [-3.6, 2.75, 2.25, 0.0, 0.1],
            [-2.0, 2.95, 2.4, 0.0, 0.05],
            [0.0, 3.3, 2.5, 0.0, 0.05],
            [1.6, 3.5, 2.35, 0.0, 0.15],
            [2.5, 2.9, 2.0, 0.0, 0.2],
            [3.2, 1.8, 1.5, 0.0, 0.2],
        ],
        // creases that rise from the belt
        folds: move |a: f64, z: f64| deep * smoothstep(0.5, -2.8, z) * (11.0 * a + 0.4).sin(),
        frame: Local(j.chest, j.rc, 1.0),
    }
}

/// Its skirt, hanging straight down from the hips to the shins.
fn skirt(cfg: &Cfg, j: &Joints) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync + 'static> {
    let n = cfg.choose(9.0, 6.0);
    let deep = cfg.pick(1.0, 0.7);
    Gown {
        rows: vec![
            [-7.2, 4.5, 4.4, 0.0, 0.7],
            [-4.0, 4.05, 3.7, 0.0, 0.5],
            [0.0, 3.3, 2.8, 0.0, 0.15],
            [1.8, 2.85, 2.3, 0.0, 0.0],
            [3.0, 2.8, 2.25, 0.0, -0.1],
        ],
        folds: move |a: f64, z: f64| deep * smoothstep(1.5, -7.0, z) * (0.3 * (n * a + 0.8).sin() + 0.1 * ((n + 4.0) * a).sin()),
        frame: Local(j.pelvis, rot(0.0, 0.0, -4.0), 1.0),
    }
}

/// Breeches, boots and the coat; the open flap with what he sells.
fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.1, 0.95);
    for s in [-1.0, 1.0] {
        o.extend(bandit::leg_ops(j, s, 1.02));
        let (boot, detail) = bandit::boot_ops(cfg, j, s, H + 0.25, 0.62, true, 0.3);
        o.extend(boot);
        o.extend(detail);
    }
    // the skirt is open in front of both thighs, up to the waist
    let open = |q: V3| {
        let half = 68.0 * smoothstep(2.2, -1.6, q[2]);
        let off = (q[0].atan2(-q[1]).to_degrees() + 10.0).abs();
        (half - off).to_radians() * q[0].hypot(q[1]) - 0.35
    };
    o.push(add(shell(skirt(cfg, j), cfg.pick(0.75, 1.05), open), 0.1));
    let c = coat(cfg, j);
    let sk = skirt(cfg, j);
    let trim = cfg.pick(0.32, 0.5);
    let mut line = |p: Vec<V3>, r: f64| o.push(add(curve(&p, &[r]), 0.08));
    // lapels, and the edge that buttons over
    line(c.line(&[(-52.0, 2.6), (-40.0, 1.5), (-12.0, 0.2)], 0.12), trim);
    line(c.line(&[(52.0, 2.6), (44.0, 1.5), (12.0, 0.2)], 0.12), trim);
    line(c.line(&[(12.0, 0.2), (14.0, -1.6), (14.0, -3.2)], 0.0), trim);
    if !cfg.fdm {
        // seam down the back
        line(c.line(&[(180.0, 2.0), (180.0, -0.5), (180.0, -3.0)], -0.08), 0.2);
    }
    for z in cfg.choose(vec![-0.6, -1.7, -2.8], vec![-0.7, -2.4]) {
        for a in [-16.0, 26.0] {
            let (p, n) = c.on(a, z, 0.08);
            o.push(add(Disc(p - n * 0.3, p + n * 0.2, cfg.pick(0.42, 0.6), 0.1), 0.03));
        }
    }
    // belt with its buckle
    for dz in cfg.choose(vec![-0.25, 0.25], vec![0.0]) {
        o.push(add(sk.band(-180.0, 180.0, 1.9 + dz, 0.12, cfg.pick(0.38, 0.55)), 0.05));
    }
    let (p, n) = sk.on(12.0, 1.9, 0.45);
    o.push(add(hoop(p, n, cfg.pick(0.62, 0.7), cfg.pick(0.27, 0.42)), 0.04));
    // purse on the belt over his left hip, drawn shut
    let (p, n) = sk.on(52.0, 1.7, 0.7);
    let l = Local(p, basis(UP, -n), 1.0);
    o.push(add(l.ell([0.0, 0.0, -1.7], [1.05, 0.85, 1.15]), 0.12));
    o.push(add(l.cone([0.0, 0.1, -0.8], [0.0, 0.0, 0.15], 0.5, 0.72), 0.15));
    o.push(add(hoop(l.p(0.0, 0.07, -0.62), UP, 0.5, cfg.pick(0.27, 0.4)), 0.04));
    o.extend(flap(cfg, j));
    // turned-up collar
    let collar = Gown {
        rows: vec![[2.1, 2.1, 1.9, 0.0, 0.2], [3.4, 2.25, 2.15, 0.0, 0.25], [4.9, 2.75, 2.7, 0.0, 0.5]],
        folds: |_: f64, _: f64| 0.0,
        frame: c.frame,
    };
    // its corners slope away from the face
    let gap = |q: V3| (62.0 + 11.0 * (q[2] - 2.4) - q[0].atan2(-q[1]).to_degrees().abs()).to_radians() * q[0].hypot(q[1]);
    o.push(add(shell(collar, cfg.pick(0.7, 1.0), gap), 0.12));
    o
}

/// The right front of the coat, swung out behind his arm: lining to the viewer, a pocket for the bottle, one for the spoons, and a
/// watch on a chain.
fn flap(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let out = v(-0.98, 0.17, 0.0).unit();
    let l = Local(j.pelvis + v(-3.1, -0.3, -2.3), M3([out, UP.cross(out), UP]), 1.0);
    let half = cfg.pick(0.36, 0.52);
    let wave = |x: f64, z: f64| 0.22 * (1.5 * x + 0.35 * z).sin() * smoothstep(0.0, 2.0, x);
    let cloth = move |p: V3| {
        let q = l.local(p);
        // the lower corner is rounded, the top slopes down from the hip
        let edge = smax(smax(q[0] - 4.9, -0.6 - q[0], 0.1), smax(-3.0 - q[2] + 0.12 * q[0], q[2] - 3.1 + 0.28 * q[0], 0.1), 0.7);
        smax((q[1] - wave(q[0], q[2])).abs() - half, edge, 0.15) * 0.92
    };
    let (mid, e) = (l.p(2.15, 0.0, 0.0), l.r.extent(v(3.0, 1.0, 3.4)));
    let mut o = vec![add(Func(cloth, mid - e, mid + e), 0.15)];
    let on = |x: f64, y: f64, z: f64| [x, wave(x, z) + half + y, z];
    // pockets with a rolled edge
    for (x, w, z) in [(1.35, 0.75, -0.2), (3.5, 0.95, -0.7)] {
        o.push(add(l.cuboid(on(x, 0.12, z), [w, 0.32, 0.85], 0.2), 0.06));
        o.push(add(l.tube(&[on(x - w, 0.3, z + 0.8), on(x, 0.42, z + 0.72), on(x + w, 0.3, z + 0.8)], &[cfg.pick(0.3, 0.45)]), 0.05));
    }
    // bottle, corked
    o.push(add(l.cone(on(1.35, 0.22, 0.0), on(1.35, 0.22, 1.15), 0.52, 0.52), 0.05));
    o.push(add(l.cone(on(1.35, 0.22, 1.35), on(1.35, 0.15, 2.1), 0.36, cfg.pick(0.31, 0.5)), 0.12));
    o.push(add(l.sphere(on(1.35, 0.15, 2.3), cfg.pick(0.36, 0.52)), 0.03));
    // spoons, bowls up
    for (x, lean, z) in cfg.choose(vec![(3.05, -0.12, 1.15), (3.85, 0.16, 0.95)], vec![(3.45, 0.0, 1.05)]) {
        o.push(add(l.cone(on(x, 0.12, -0.2), on(x + lean, 0.1, z), cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5)), 0.04));
        o.push(add(l.ell(on(x + lean, 0.1, z + 0.35), [cfg.pick(0.42, 0.6), 0.34, 0.58]), 0.05));
        if !cfg.fdm {
            o.push(sub(l.ell(on(x + lean, 0.46, z + 0.35), [0.24, 0.16, 0.38]), 0.03));
        }
    }
    if !cfg.fdm {
        // watch under the first pocket, its chain in a loop from the second
        o.push(add(l.tube(&[on(3.0, 0.1, -1.5), on(2.7, 0.1, -2.1), on(2.2, 0.1, -2.05), on(1.75, 0.1, -1.6)], &[0.2]), 0.03));
        o.push(add(l.ell(on(1.5, 0.05, -1.85), [0.55, 0.34, 0.55]), 0.03));
    }
    o
}

/// Coat sleeve with a deep turned-back cuff, the wrist and the hand.
/// axis: what the hand closes round, toward the thumb. rh: radius of that.
fn arm(cfg: &Cfg, j: &Joints, s: f64, axis: V3, rh: f64) -> Vec<Op> {
    let (sh, e, w, h) = (j.sh[s], j.elbow[s], j.wrist[s], j.hand[s]);
    let d = (w - e).unit();
    let sleeve = union![0.5; Sphere(sh, 1.42), Cone(sh, e, 1.4, 1.18), Cone(e, w - d * 0.9, 1.18, 1.05)];
    let along = ((e - sh).unit() + d).unit();
    let (lo, hi) = sleeve.bbox();
    let crease = cfg.pick(0.13, 0.09);
    let cloth = move |p: V3| {
        let q = p - e;
        sleeve.at(p) * 0.9 + crease * (-q.dot(q) / 6.0).exp() * (4.4 * q.dot(along)).cos()
    };
    let mut o = vec![
        add(Func(cloth, lo, hi), 0.35),
        add(Disc(w - d * 2.1, w - d * 0.45, 1.36, 0.15), 0.06),
        sub(Disc(w - d * 0.75, w + d * 0.3, 0.92, 0.05), 0.05),
        add(Cone(e, w, 0.72, 0.64), 0.05),
    ];
    if !cfg.fdm {
        // two buttons on the outside of the cuff
        let out = (e - sh).unit().perp(d);
        for t in [0.9, 1.65] {
            o.push(add(Sphere(w - d * t + out * 1.36, 0.3), 0.03));
        }
    }
    let out = (w - h).perp(axis);
    o.push(add(Cone(w, h + out * (rh + 0.35), 0.6, 0.54), 0.2));
    o.extend(grip(cfg, h, axis * s, out, rh, 0.92, s));
    o
}

/// The knife in its sheath, which hangs from the belt by a loop.
fn knife(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let a = HILT.unit();
    let r = cfg.r_haft(0.46);
    let across = a.cross(v(0.0, 1.0, 0.0)).unit();
    let m = basis(a, v(0.0, -1.0, 0.0));
    vec![
        add(Cone(GUARD, GUARD + a * 2.9, r, r), 0.0),
        add(Sphere(GUARD + a * 3.05, r + 0.16), 0.08),
        add(Cone(GUARD - across * 0.95, GUARD + across * 0.95, cfg.pick(0.34, 0.5), cfg.pick(0.34, 0.5)), 0.06),
        add(Ellipsoid(GUARD - a * 2.0, v(0.78, 0.5, 2.3), m), 0.05),
        add(hoop(GUARD - a * 0.45, a, cfg.pick(0.55, 0.6), cfg.pick(0.27, 0.4)), 0.04),
        add(Sphere(GUARD - a * 4.1, cfg.pick(0.4, 0.52)), 0.05),
        add(curve(&[skirt(cfg, j).on(-32.0, 1.9, 0.0).0, GUARD - a * 0.6 + v(0.35, 0.3, 0.2), GUARD - a * 1.5], &[cfg.pick(0.4, 0.52)]), 0.1),
    ]
}

/// Teeth clenched, eyes toward the beach; neckerchief up over the chin, knitted cap falling to his left.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.chest + j.rc * v(0.0, 0.3, 2.0), l.p(0.0, 0.3, -1.2), 1.15, 1.1), 0.3)];
    o.extend(face(cfg, &l, Mouth::Grit, (-0.18, 0.05), (0.75, 0.36), 0.6));
    for s in [-1.0, 1.0] {
        // brows drawn together, the right one up
        let up = if s < 0.0 { 0.16 } else { 0.0 };
        o.push(add(l.tube(&[[s * 0.28, -2.12, 0.52 + up * 0.4], [s * 0.75, -2.08, 0.72 + up], [s * 1.3, -1.72, 0.6 + up]], &[cfg.pick(0.24, 0.34), cfg.pick(0.28, 0.36), cfg.pick(0.2, 0.32)]), 0.08));
        // side whiskers and the hair at the neck
        o.extend(lock(cfg, &l, &[[s * 1.72, -0.55, 0.9], [s * 1.74, -0.72, -0.1], [s * 1.58, -0.95, -0.95]], [0.0, 1.0, 0.0], 0.28, 3, (0.26, 0.22), 0.08));
        o.extend(lock(cfg, &l, &[[s * 0.9, 1.75, 0.3], [s * 1.0, 2.0, -0.9], [s * 1.15, 2.15, -1.9]], [1.0, 0.0, 0.0], 0.5, 4, (0.32, 0.24), 0.1));
    }
    // neckerchief: a roll across the chin, the cloth under it, its point on the chest
    o.push(add(l.ell([0.0, -0.45, -2.5], [1.8, 1.72, 0.82]), 0.12));
    o.push(add(l.ell_r([0.0, -1.55, -3.35], [1.15, 0.6, 1.15], rot(14.0, 0.0, 0.0)), 0.25));
    let roll = [[-1.85, 0.5, -1.45], [-1.62, -1.05, -1.75], [0.0, -2.1, -1.92], [1.62, -1.05, -1.75], [1.85, 0.5, -1.45]];
    o.push(add(l.tube(&roll, &[cfg.pick(0.34, 0.46)]), 0.1));
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            o.push(sub(l.tube(&[[s * 1.5, -1.3, -2.2], [s * 0.85, -1.95, -2.65], [s * 0.2, -2.15, -3.2]], &[0.1]), 0.06));
        }
    }
    // cap
    let ribs = cfg.pick(0.07, 0.05);
    let knit = union![0.7; l.ell([0.0, 0.35, 1.4], [2.06, 2.26, 1.5]), l.cone([0.1, 0.9, 2.2], [1.3, 1.9, 2.35], 1.05, 0.95), l.cone([1.3, 1.9, 2.35], [2.35, 2.2, 0.9], 0.95, 0.62)];
    let (lo, hi) = knit.bbox();
    let wool = move |p: V3| {
        let q = l.local(p);
        // cut off level above the ears; ribs run up to the crown
        let rib = ribs * (18.0 * q[0].atan2(0.35 - q[1])).cos() * smoothstep(0.7, 1.7, q[0].hypot(q[1] - 0.35));
        let below = 0.95 - 0.1 * q[1] - q[2] - 0.9 * smoothstep(1.9, 2.4, q[0]);
        smax(knit.at(p) * 0.9 + rib, below * l.s, 0.1)
    };
    o.push(add(Func(wool, lo, hi), 0.04));
    let cuff: Vec<[f64; 3]> = linspace(0.0, TAU, 33).map(|a| [2.03 * a.sin(), 0.32 - 2.22 * a.cos(), 1.2 + 0.2 * a.cos()]).collect();
    for dz in cfg.choose(vec![-0.12, 0.3], vec![0.1]) {
        o.push(add(l.tube(&cuff.iter().map(|q| [q[0], q[1], q[2] + dz]).collect::<Vec<_>>(), &[cfg.pick(0.36, 0.52)]), 0.06));
    }
    o.push(add(l.sphere([2.45, 2.2, 0.45], 0.62), 0.08)); // bobble
    o
}

/// Outside of a keg at height z.
fn bulge(z: f64, tall: f64) -> f64 {
    2.35 + 0.38 * (1.0 - (z / tall * 2.0 - 1.0).powi(2))
}

/// Keg on end: staves, two pairs of hoops, a sunk head, two crosses cut into the side at angle `mark`.
fn keg(cfg: &Cfg, c: V3, tall: f64, mark: f64) -> Vec<Op> {
    let n = cfg.pick(14.0, 10.0);
    let groove = cfg.pick(0.13, 0.16);
    let staves = move |p: V3| {
        let q = p - c;
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let joint = (1.0 - (0.5 * n * a).sin().abs() / 0.28).max(0.0);
        let wall = (r - bulge(q[2].clamp(0.0, tall), tall) + groove * joint) * 0.9;
        smax(smax(wall, q[2] - tall, 0.12), -(r - 1.9).max(tall - 0.5 - q[2]) * 0.9, 0.08)
    };
    let e = v(3.0, 3.0, 0.0);
    let mut o = vec![add(Func(staves, c - e - UP * 0.6, c + e + UP * (tall + 0.2)), 0.0)];
    for z in [0.5, tall * 0.27, tall * 0.73, tall - 0.5] {
        let band = move |p: V3| {
            let q = p - c;
            ((q[0].hypot(q[1]) - bulge(z, tall)).abs() - 0.22).max((q[2] - z).abs() - 0.34) * 0.9
        };
        o.push(add(Func(band, c - e + UP * (z - 0.4), c + e + UP * (z + 0.4)), 0.04));
    }
    let r = cfg.pick(0.15, 0.24);
    for x in [-14.0, 14.0] {
        for t in [-1.0, 1.0] {
            let p = |k: f64| around(c, mark + x + 9.0 * k * t, bulge(tall * 0.5, tall) + 0.03, tall * 0.5 + 0.72 * k);
            o.push(sub(Cone(p(-1.0), p(1.0), r, r), 0.04));
        }
    }
    o
}

/// Dark lantern: round, with a window to the front, half of it already behind the slide.
fn lantern(cfg: &Cfg) -> Vec<Op> {
    let c = LANTERN;
    let up = |z: f64| c + UP * z;
    let mut o = vec![
        add(Disc(up(-0.2), up(0.55), 2.0, 0.12), 0.03),
        add(Disc(up(0.4), up(4.6), 1.62, 0.1), 0.05),
        sub(Disc(up(0.8), up(4.05), cfg.pick(1.12, 0.6), 0.1), 0.05),
        // the window
        sub(Local(around(c, -8.0, 1.5, 2.45), rot(0.0, 0.0, -8.0), 1.0).cuboid([0.0, 0.0, 0.0], [1.0, 1.0, 1.4], 0.15), 0.08),
        // candle and flame, clear of the back wall in resin
        add(Disc(up(0.6), up(1.9), cfg.pick(0.5, 0.6), 0.1), 0.05),
        add(curve(&[up(1.8), up(2.35), up(2.95) + v(0.1, 0.0, 0.0), up(3.5)], &[cfg.pick(0.3, 0.5), 0.42, 0.36, cfg.pick(0.28, 0.5)]), 0.04),
    ];
    // slide: a curved plate that runs between two rims
    let half = cfg.pick(0.32, 0.5);
    let plate = move |p: V3| {
        let q = p - c;
        let r = q[0].hypot(q[1]);
        let off = (q[0].atan2(-q[1]).to_degrees() + 75.0).abs();
        smax(smax((r - 1.82).abs() - half, (off - 62.0).to_radians() * r, 0.1), (q[2] - 4.4).max(0.5 - q[2]), 0.1) * 0.95
    };
    let e = v(2.3, 2.3, 0.0);
    o.push(add(Func(plate, c - e, c + e + UP * 4.7), 0.03));
    let rim = cfg.pick(0.3, 0.42);
    for z in [0.55, 4.45] {
        o.push(add(hoop(up(z), UP, 1.95, rim), 0.05));
    }
    // bar of the slide, sticking out toward him, with a knob
    let (deg, _, z) = SLIDE;
    let bar = cfg.r_haft(0.46);
    o.push(add(Cone(around(c, deg, 1.7, z), around(c, deg, 4.6, z), bar, bar), 0.08));
    o.push(add(Sphere(around(c, deg, 4.75, z), bar + 0.16), 0.08));
    // roof with holes for the smoke, chimney, cap and ring
    let l = Local(c, M3::ID, 1.0);
    o.push(add(l.disc([0.0, 0.0, 4.4], [0.0, 0.0, 5.95], 1.9, 0.75, 0.08), 0.04));
    for a in round(cfg.choose(8, 5), 0.2) {
        let q = up(5.15) + v(a.cos(), a.sin(), 0.0) * 1.42;
        o.push(sub(Sphere(q, cfg.pick(0.24, 0.32)), 0.03));
    }
    o.push(add(Disc(up(5.8), up(6.9), 0.72, 0.08), 0.06));
    o.push(add(l.disc([0.0, 0.0, 6.7], [0.0, 0.0, 7.25], 1.15, 0.65, 0.08), 0.05));
    o.push(add(hoop(up(7.85), v(0.25, -1.0, 0.0), 0.72, cfg.pick(0.32, 0.46)), 0.05));
    o
}

/// The second keg under sailcloth, roped; the cloth is lifted at the front and shows the mark.
fn stash(cfg: &Cfg) -> Vec<Op> {
    const LIFTED: f64 = -12.0;
    let mut o = keg(cfg, HIDDEN, HIDDEN_TALL, LIFTED);
    let deep = cfg.pick(1.0, 0.7);
    let sail = || Gown {
        rows: vec![[0.2, 3.5, 3.45, 0.0, 0.0], [3.0, 3.2, 3.2, 0.0, 0.0], [5.2, 2.95, 2.95, 0.0, 0.0], [6.1, 2.5, 2.5, 0.0, 0.0], [6.6, 1.3, 1.3, 0.0, 0.0]],
        folds: move |a: f64, z: f64| deep * smoothstep(5.6, 0.5, z) * (0.26 * (7.0 * a).sin() + 0.1 * (11.0 * a + 1.0).sin()),
        frame: Local(HIDDEN, M3::ID, 1.0),
    };
    let g = sail();
    let (lo, hi) = g.bbox();
    let cloth = move |p: V3| {
        let q = p - HIDDEN;
        let a = q[0].atan2(-q[1]) - LIFTED.to_radians();
        let hem = 0.5 + 3.9 * a.cos().max(0.0).powi(3) + 0.15 * (5.0 * a).sin();
        smax(g.at(p), (hem - q[2]) * 0.6, 0.15)
    };
    o.push(add(Func(cloth, lo, hi), 0.04));
    let g = sail();
    let r = cfg.pick(0.36, 0.5);
    o.push(add(g.band(-180.0, 180.0, 4.95, 0.12, r), 0.06));
    let (p, n) = g.on(-40.0, 4.95, 0.35);
    o.push(add(Sphere(p, 0.6), 0.08));
    for a in [-50.0, -30.0] {
        o.push(add(curve(&[p, g.on(a, 4.4, 0.45).0, g.on(a - 3.0, 3.3, 0.2).0 + n * 0.05], &[r]), 0.06));
    }
    o
}

/// Hermit crab in the goblet, walking off to his right with a coin held up. -y is forward.
fn crab(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-4.5, -5.85, 0.25), rot(0.0, 0.0, -38.0), 0.92);
    let axis = l.dir(0.0, 4.4, -0.45);
    let q = |t: f64| [0.0, 0.3 + t, 1.72 - 0.1 * t];
    let mut o = vec![
        // bowl, stem with a knop, and foot
        add(l.ell([0.0, 1.35, 1.6], [1.52, 1.65, 1.52]), 0.0),
        add(l.cone(q(2.2), q(3.7), 0.55, cfg.pick(0.42, 0.55)), 0.25),
        add(l.sphere(q(3.0), 0.68), 0.08),
        add(Disc(l.at(V3(q(3.6))), l.at(V3(q(4.1))), 1.2, 0.12), 0.08),
        add(hoop(l.at(V3(q(-0.1))), axis, 1.28, cfg.pick(0.32, 0.46)), 0.06),
    ];
    // stones set round the bowl
    let m = basis(axis, UP);
    for a in round(cfg.choose(8, 6), 0.0) {
        o.push(add(Sphere(l.p(0.0, 1.35, 1.6) + (m.0[0] * a.sin() + m.0[1] * a.cos()) * 1.4, cfg.pick(0.32, 0.46)), 0.03));
    }
    o.push(add(l.ell([0.0, -0.45, 1.4], [1.0, 1.05, 0.8]), 0.06));
    let r = cfg.pick(0.34, 0.5);
    for s in [-1.0, 1.0] {
        let eye = [s * 0.5, -1.45, 2.75];
        o.push(add(l.tube(&[[s * 0.32, -0.95, 1.75], [s * 0.38, -1.3, 2.25], eye], &[r * 0.95]), 0.06));
        o.push(add(l.sphere(eye, cfg.pick(0.42, 0.56)), 0.03));
        for (y0, y1) in cfg.choose(vec![(-0.55, -1.1), (0.0, 0.15)], vec![(-0.2, -0.5)]) {
            o.push(add(l.tube(&[[s * 0.75, y0, 1.25], [s * 1.75, (y0 + y1) / 2.0, 1.75], [s * 2.2, y1 * 0.9, 1.0], [s * 2.55, y1, 0.0]], &[r * 1.15, r * 1.1, r, r * 0.92]), 0.06));
        }
    }
    // the large claw, on its left side, low and open
    o.push(add(l.tube(&[[0.65, -0.95, 1.25], [1.45, -1.45, 1.35], [1.25, -2.1, 1.0]], &[0.42, 0.46, 0.42]), 0.08));
    o.push(add(l.ell_r([1.0, -2.5, 0.95], [0.68, 0.85, 0.58], rot(0.0, 0.0, -14.0)), 0.08));
    o.push(add(l.cone([1.2, -2.9, 0.95], [0.85, -3.65, 0.9], 0.4, cfg.pick(0.32, 0.5)), 0.06));
    if !cfg.fdm {
        o.push(add(l.cone([0.6, -2.85, 1.0], [0.2, -3.45, 0.95], 0.34, 0.31), 0.05));
    }
    // the small one, with the coin
    o.push(add(l.tube(&[[-0.65, -0.95, 1.25], [-1.4, -1.35, 1.6], [-1.3, -1.8, 2.1]], &[0.38, 0.4, 0.38]), 0.08));
    o.push(add(l.ell([-1.25, -1.95, 2.45], [0.46, 0.5, 0.62]), 0.08));
    let coin = l.p(-1.25, -2.0, 3.65);
    let face = l.dir(0.15, -1.0, 0.1);
    let thick = cfg.pick(0.32, 0.5);
    o.push(add(Disc(coin - face * thick, coin + face * thick, 0.98, 0.08), 0.04));
    if !cfg.fdm {
        for t in [-thick, thick] {
            o.push(add(hoop(coin + face * t, face, 0.8, 0.13), 0.02));
        }
    }
    o
}

/// Wet rock with a puddle and the rings of the crab's steps, a starfish, a boulder with barnacles, a dripstone.
fn cave(cfg: &Cfg) -> Vec<Op> {
    let rough = Noise3::new(2.6, 1742);
    let fine = Noise3::new(0.8, 17);
    let relief = move |x: f64, y: f64| {
        let p = v(x, y, 0.0);
        // steps in the rock, worn round
        let h = 0.45 + 0.4 * rough.at(p);
        let step = (h / 0.3).floor() * 0.3 + 0.3 * smoothstep(0.55, 1.0, (h / 0.3).fract());
        let rock = step.clamp(0.1, 0.85) + 0.06 * fine.at(p);
        // level under his boots
        let foot = FEET.both().map(|(s, a)| {
            let (f, q) = (TOES[s].unit(), p - a.with_z(0.0));
            let along = q.dot(f) - 1.0;
            (along / 2.9).hypot(q.dot(f.cross(UP)) / 1.6)
        });
        let rock = 0.32 + (rock - 0.32) * smoothstep(0.85, 1.3, foot[0].min(foot[1]));
        let far = ((x + 5.0) / 4.6).hypot((y + 6.6) / 3.6);
        let ring = 0.24 + 0.05 * (TAU * (x + 4.5).hypot(y + 5.85) / 1.15).cos();
        ring + (rock - ring) * smoothstep(0.85, 1.15, far)
    };
    let mut o = vec![ground(base_dims(DIAM).2, 1.3, relief)];
    // starfish
    let star = at(1.5, -8.7, 0.45);
    for (i, a) in round(5, 0.5).enumerate() {
        let d = v(a.cos(), a.sin(), 0.0);
        let bend = v(-d[1], d[0], 0.0) * if i % 2 == 0 { 0.25 } else { -0.2 };
        o.push(add(curve(&[star + UP * 0.25, star + d * 1.05 + UP * 0.22, star + d * 2.1 + bend - UP * 0.05], &[0.68, 0.56, cfg.pick(0.34, 0.5)]), 0.12));
        if !cfg.fdm {
            for t in [0.5, 1.0, 1.5] {
                o.push(add(Sphere(star + d * t + bend * (t / 2.1).powi(2) + UP * (0.86 - 0.17 * t), 0.2), 0.03));
            }
        }
    }
    let rock = at(-8.0, 5.3, 0.7);
    o.push(add(boulder(rock, v(1.9, 1.8, 1.7), rot(0.0, 0.0, 25.0), 1742), 0.15));
    for (x, y, z, s) in [(-0.7, -0.9, 0.9, 1.0), (0.5, -0.8, 1.0, 0.85), (-0.1, 0.3, 1.45, 1.1), (-1.3, 0.1, 0.8, 0.9)] {
        // barnacles: cones with a hole at the top
        let d = v(x, y, z).unit();
        let p = rock + v(x, y, z);
        o.push(add(Cone(p - d * 0.2, p + d * (0.45 * s), 0.62 * s, cfg.pick(0.4, 0.52) * s), 0.05));
        o.push(sub(Sphere(p + d * (0.98 * s), cfg.pick(0.27, 0.32) * s), 0.03));
    }
    // dripstone behind him, and a smaller one beside it
    let foot = at(-3.4, 9.6, -0.2);
    o.push(add(curve(&[foot, foot + v(0.1, 0.0, 2.0), foot + v(-0.1, -0.1, 4.2), foot + v(0.0, 0.0, 6.0)], &[1.25, 1.0, 0.75, cfg.pick(0.42, 0.55)]), 0.3));
    for z in [1.5, 2.9, 4.2] {
        o.push(add(hoop(foot + UP * z, v(0.1, 0.05, 1.0), 1.0 - 0.13 * z, 0.32), 0.25));
    }
    o.push(add(Cone(at(-1.2, 10.0, -0.2), at(-1.2, 9.9, 2.4), 0.85, cfg.pick(0.4, 0.52)), 0.3));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = cave(cfg);
    ops.extend(clothes(cfg, &j)); // before the props: the body blends over a wide radius
    ops.extend(keg(cfg, KEG, KEG_TALL, -8.0));
    ops.extend(stash(cfg));
    ops.extend(lantern(cfg));
    ops.extend(crab(cfg));
    ops.extend(knife(cfg, &j));
    let r = cfg.r_haft(0.46);
    // the right thumb lies toward the pommel, the left one toward the knob
    ops.extend(arm(cfg, &j, -1.0, HILT.unit(), r));
    ops.extend(arm(cfg, &j, 1.0, around(V3::default(), SLIDE.0, 1.0, 0.0), r));
    ops.extend(head(cfg, &j));
    let f: Field = field(cfg, &ops, 0.112);
    Ok(finish(cfg, f, DIAM)?.into())
}
