//! Tanner (#1713), Medium NPC, 25 mm base: a half-orc leans back against the weight of a dripping hide that he lifts out of
//! the pit on a hooked pole. A cloth over his nose is not enough: there is a clothes-peg on top of it.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::rustic::{apron, arm, basket, Hold};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;

// ---------------------------------------------------------------- frames

/// Where he stands, turned toward the pit.
fn stand() -> Local {
    Local(at(-3.0, 3.0, 0.3), rot(0.0, 0.0, 30.0), 1.0)
}
/// Trunk from the pelvis up: leaning back, the left shoulder forward.
fn trunk() -> Local {
    let b = stand();
    Local(b.p(0.0, 0.7, 9.3), b.r * rot(0.0, 0.0, -24.0) * rot(-15.0, 0.0, 0.0), 1.0)
}
/// Head, turned away from the smell.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.75, 11.7), stand().r * rot(-2.0, 7.0, -22.0), 1.08)
}
/// The two fists on the pole, in `stand`.
const REAR: [f64; 3] = [-4.3, -0.7, 9.6];
const FORE: [f64; 3] = [-1.6, -3.6, 11.2];
fn pole(t: f64) -> V3 {
    let b = stand();
    let (r, f) = (b.p(REAR[0], REAR[1], REAR[2]), b.p(FORE[0], FORE[1], FORE[2]));
    f + (f - r).unit() * t
}
/// How far the pole runs beyond the forward fist, and behind the rear one.
const REACH: (f64, f64) = (6.4, 8.0);
/// Middle of the pit, its inner and outer radius, the height of its rim and of the liquor in it.
const PIT: V3 = v(3.4, -4.5, H);
const RIM: (f64, f64) = (3.95, 5.15);
const HIGH: f64 = 1.75;
const LIQUOR: f64 = 0.75;

// ---------------------------------------------------------------- pit and hide

fn pit(cfg: &Cfg) -> Vec<Op> {
    let n = 13.0;
    let (deep, wide) = (cfg.pick(0.22, 0.28), cfg.pick(0.17, 0.25));
    let rough = Noise2::new(0.9, 1713);
    let wall = move |p: V3| {
        let q = p - PIT;
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]) + PI);
        let i = (a / TAU * n).floor();
        let joint = r * (PI / n - (a - (i + 0.5) * TAU / n).abs()).sin();
        // each stone of the rim stands a little higher or lower
        let lift = 0.14 * (2.4 * i).sin();
        let worn = deep * (1.0 - joint / wide).clamp(0.0, 1.0) - 0.06 * rough.at(p[0], p[1]);
        smax((r - 0.5 * (RIM.0 + RIM.1)).abs() - 0.5 * (RIM.1 - RIM.0), q[2] - HIGH - lift, 0.35) + worn
    };
    let e = RIM.1 + 0.4;
    let mut o = vec![add(Func(wall, PIT - v(e, e, 0.6), PIT + v(e, e, HIGH + 0.4)), 0.05)];
    // rings run out from the hide
    let foot = hide_frame().c - PIT;
    let wave = cfg.pick(0.1, 0.13);
    let liquor = move |p: V3| {
        let q = p - PIT;
        let d = (q[0] - foot[0]).hypot(q[1] - foot[1]);
        (q[2] - LIQUOR - wave * (TAU * d / 1.25).cos()).max(q[0].hypot(q[1]) - RIM.0 - 0.3) * 0.85
    };
    o.push(add(Func(liquor, PIT - v(e, e, 0.6), PIT + v(e, e, LIQUOR + 0.3)), 0.05));
    // bark floating on it
    for (a, r, turn) in [(0.6f64, 2.9, 30.0), (2.3, 3.1, 100.0), (4.0, 3.0, 65.0), (5.3, 2.7, 10.0)] {
        o.push(add(Cuboid(PIT + v(r * a.cos(), r * a.sin(), LIQUOR + 0.12), v(0.75, 0.42, 0.26), 0.14, rot(0.0, 6.0, turn)), 0.05));
    }
    o
}

/// The hide: x across it, y along the pole, away from him, z up; the origin under the hook.
fn hide_frame() -> Local {
    let d = pole(1.0) - pole(0.0);
    let y = v(d[0], d[1], 0.0).unit();
    let e = pole(REACH.0) + y * 0.5;
    Local(v(e[0], e[1], H), M3([y.cross(UP), y, UP]), 1.0)
}
fn hide_top() -> f64 {
    pole(REACH.0)[2] - H - 0.35
}

/// Half width of the hide by height: gathered at the hook, wide at the flanks, the hind legs in the pit.
const FLANK: &[(f64, f64)] = &[(0.0, 2.5), (2.2, 2.9), (4.2, 2.55), (6.2, 2.75), (8.3, 2.2), (10.2, 1.25), (12.0, 0.72), (14.0, 0.6)];

fn hide(cfg: &Cfg) -> Vec<Op> {
    let l = hide_frame();
    let z1 = hide_top();
    // folds run together toward the hook
    let fold = move |x: f64, z: f64| {
        let u = x / interp(z, FLANK);
        0.42 * (4.2 * u + 0.5).cos() * (0.55 + 0.45 * (z / z1)) + 0.2 * (0.9 * z).sin()
    };
    let th = cfg.pick(0.46, 0.56);
    let (coarse, fine) = (Noise2::new(1.1, 1714), Noise2::new(0.5, 1715));
    let bump = cfg.pick(0.1, 0.06);
    let sheet = move |p: V3| {
        let q = l.r.inv(p - l.c);
        let (x, z) = (q[0], q[2]);
        let edge = x.abs() - interp(z, FLANK) - 0.16 * (2.1 * z + if x > 0.0 { 1.0 } else { 0.0 }).sin();
        let relief = bump * (coarse.at(x, z) + 0.5 * fine.at(x, z));
        smax(smax(edge, z - z1, 0.4), (q[1] - fold(x, z)).abs() - th - relief, 0.25).max(0.2 - z) * 0.72
    };
    let c = l.p(0.0, 0.0, 0.5 * z1);
    let e = l.r.extent(v(3.3, 1.5, 0.5 * z1 + 0.3));
    let mut o = vec![add(Func(sheet, c - e, c + e), 0.05)];
    for s in [-1.0, 1.0] {
        // forelegs, hanging as flaps from the shoulder
        let r = cfg.pick(0.5, 0.58);
        o.push(add(l.tube(&[[s * 1.3, fold(s * 1.3, 9.0), 9.0], [s * 2.5, 0.2, 8.3], [s * 3.0, 0.25, 7.0], [s * 3.15, 0.1, 5.6]], &[0.7, 0.62, r, r]), 0.25));
        o.push(add(l.ell([s * 3.15, 0.1, 5.4], [0.62, 0.55, 0.75]), 0.12));
        // drops running off
        for (x, z) in [(3.15, 4.55), (2.62, 4.0)] {
            let r = cfg.pick(0.34, 0.5);
            let x = s * if z < 4.2 { interp(z, FLANK) - 0.1 } else { x };
            o.push(add(l.cone([x, 0.1, z + 0.55], [x, 0.1, z - 0.15], cfg.pick(0.3, 0.48), r), 0.08));
        }
    }
    // runs of liquor down the front
    for (x, a, b) in [(-1.5, 6.8, 4.3), (0.2, 8.8, 5.2), (1.4, 5.6, 2.6)] {
        let q = |z: f64| [x, fold(x, z) + th + 0.02, z];
        o.push(add(l.tube(&[q(a), q(0.5 * (a + b)), q(b)], &[cfg.pick(0.3, 0.42)]), 0.1));
        o.push(add(l.sphere(q(b), cfg.pick(0.4, 0.52)), 0.08));
    }
    // splash where it leaves the pit
    for a in round(cfg.choose(7, 5), 0.4) {
        o.push(add(l.cone([2.6 * a.sin(), 0.95 * a.cos(), LIQUOR], [2.95 * a.sin(), 1.25 * a.cos(), LIQUOR + 0.75], 0.45, cfg.pick(0.34, 0.5)), 0.15));
    }
    o
}

/// The pole with its iron hook.
fn hook(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.r_haft(0.5);
    let l = hide_frame();
    let tip = pole(REACH.0);
    let d = (pole(1.0) - pole(0.0)).unit();
    let iron = cfg.pick(0.42, 0.52);
    let mut o = vec![
        add(Cone(pole(-REACH.1), pole(REACH.0 - 1.2), r, r), 0.05),
        add(Sphere(pole(-REACH.1), r + 0.15), 0.08),
        // socket
        add(Disc(pole(REACH.0 - 2.4), pole(REACH.0 - 0.6), r + 0.22, 0.12), 0.05),
        add(curve(&[pole(REACH.0 - 0.8), tip + d * 0.5, tip + l.dir(0.0, 1.0, 0.0) * 1.35 - UP * 0.1, tip + l.dir(0.0, 1.0, 0.0) * 1.45 - UP * 1.0, tip + l.dir(0.0, 1.0, 0.0) * 0.7 - UP * 1.35], &[iron]), 0.05),
    ];
    for t in [REACH.0 - 2.4, REACH.0 - 0.8] {
        o.push(add(hoop(pole(t), d, r + 0.2, cfg.pick(0.24, 0.32)), 0.04));
    }
    o
}

// ---------------------------------------------------------------- the tanner

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let l = head_frame();
    let mut o = Vec::new();
    // the left foot against the rim of the pit, the right one behind him
    for (s, ankle, toe) in [(1.0, [1.7, -1.2, 1.2], [0.1, -1.0, 0.0]), (-1.0, [-2.1, 2.1, 1.2], [-0.6, -1.0, 0.0])] {
        let (hip, a, f) = (t.p(1.6 * s, 0.1, -0.2), b.p(ankle[0], ankle[1], ankle[2]), b.dir(toe[0], toe[1], toe[2]));
        let (k, a) = two_bone(hip, a, 4.5, 4.4, f);
        let d = (a - k).unit();
        o.push(add(union![0.5; Cone(hip, k, 2.0, 1.55), Cone(k, mix(k, a, 0.45), 1.5, 1.35)], 0.3));
        // boots, their tops turned down
        o.push(add(Cone(mix(k, a, 0.4), a, 1.4, 1.15), 0.08));
        o.push(add(hoop(mix(k, a, 0.42), d, 1.3, cfg.pick(0.42, 0.52)), 0.08));
        o.extend(shoe(a, f, 1.15));
    }
    let shirt = Gown {
        rows: vec![[-2.2, 3.25, 2.85, 0.0, 0.1], [0.0, 3.1, 2.65, 0.0, 0.0], [2.4, 3.1, 2.55, 0.0, 0.0], [5.0, 3.65, 2.7, 0.0, 0.05], [7.0, 3.5, 2.4, 0.0, 0.2], [8.4, 2.3, 1.85, 0.0, 0.25], [9.3, 1.55, 1.4, 0.0, 0.1]],
        folds: |a: f64, z: f64| ((1.5 - z) / 3.0).clamp(0.0, 1.0) * 0.2 * (8.0 * a + (2.0 * a).sin()).cos() + 0.08 * (5.0 * a + 1.2 * z).cos(),
        frame: t,
    };
    let sheet = Gown {
        rows: vec![[-6.0, 4.3, 4.4, 0.0, -0.2], [-2.6, 3.9, 3.7, 0.0, 0.0], [0.0, 3.45, 3.0, 0.0, 0.0], [2.4, 3.45, 2.9, 0.0, 0.0], [5.0, 3.95, 3.0, 0.0, 0.05], [6.6, 3.8, 2.75, 0.0, 0.15]],
        folds: |a: f64, z: f64| ((0.5 - z) / 4.0).clamp(0.0, 1.0) * 0.18 * (5.0 * a + 0.6).cos(),
        frame: t,
    };
    let mut trim = vec![add(shirt.band(-180.0, 180.0, -2.0, 0.0, cfg.pick(0.3, 0.42)), 0.1), add(sheet.band(-180.0, 180.0, 0.6, -0.05, cfg.pick(0.42, 0.52)), 0.12)];
    // splashes on the oiled leather
    for (i, (a, z)) in [(-22.0, 3.2), (12.0, 1.9), (24.0, -1.4), (-12.0, -2.6), (4.0, -4.2)].into_iter().enumerate() {
        let (p, n) = sheet.on(a, z, 0.0);
        let r = cfg.pick(0.42, 0.55) + 0.12 * (i % 3) as f64;
        trim.push(add(Ellipsoid(p, v(r, cfg.pick(0.3, 0.38), r), basis(UP, n)), 0.1));
        trim.push(add(Cone(p, p - t.r.0[2] * 1.3, cfg.pick(0.3, 0.42), cfg.pick(0.3, 0.42)), 0.1));
    }
    for s in [-1.0, 1.0] {
        // straps over the shoulders, crossed behind, and the bow
        trim.push(add(t.tube(&[[1.55 * s, -2.55, 6.2], [2.0 * s, -1.6, 7.9], [1.75 * s, 0.6, 8.6], [0.9 * s, 2.5, 7.0], [-0.5 * s, 2.8, 4.6], [-1.6 * s, 2.7, 0.8]], &[cfg.pick(0.4, 0.5)]), 0.12));
        trim.push(add(t.tube(&[[0.0, 3.1, 0.6], [s * 0.95, 3.6, 1.3], [s * 1.7, 3.35, 0.7], [s * 0.85, 3.25, 0.3], [0.0, 3.1, 0.6]], &[cfg.pick(0.33, 0.5)]), 0.06));
        trim.push(add(t.tube(&[[0.0, 3.1, 0.6], [s * 0.6, 3.35, -0.6], [s * 0.9, 3.2, -1.7]], &[cfg.pick(0.34, 0.5)]), 0.06));
    }
    // two-handed fleshing knife through the belt at his left hip
    let (p, n) = sheet.on(84.0, 0.4, 0.3);
    let m = Local(p, basis(t.r.0[2], n) * rot(0.0, -14.0, 0.0), 1.0);
    trim.push(add(m.cuboid([0.0, 0.0, 0.0], [cfg.pick(0.62, 0.7), cfg.pick(0.34, 0.5), 2.0], 0.12), 0.06));
    for s in [-1.0, 1.0] {
        trim.push(add(m.tube(&[[0.0, 0.0, s * 1.9], [0.25, 0.1, s * 2.5], [0.55, 0.1, s * 3.6]], &[0.42, 0.48, 0.52]), 0.08));
    }
    o.push(add(Cone(t.p(0.0, 0.3, 8.0), l.p(0.0, 0.4, -1.1), 1.75, 1.6), 0.4));
    o.push(add(shirt, 0.25));
    o.extend(apron(cfg, sheet, &[(-6.0, 3.5), (-2.6, 3.2), (0.6, 2.75), (2.2, 2.2), (6.6, 1.75)]));
    o.extend(trim);
    let ax = (pole(1.0) - pole(0.0)).unit();
    let rear = Hold { c: b.p(REAR[0], REAR[1], REAR[2]), axis: ax, rh: cfg.r_haft(0.5), out: b.dir(-0.6, 0.9, 0.2), thumb: 1.0 };
    let fore = Hold { c: pole(0.0), axis: ax, rh: cfg.r_haft(0.5), out: b.dir(0.5, 0.7, -0.3), thumb: 1.0 };
    for (s, hold, elbow) in [(-1.0, rear, b.dir(-0.7, 0.6, -0.6)), (1.0, fore, b.dir(0.8, 0.1, -1.0))] {
        let (parts, e, w) = arm(cfg, t.p(3.35 * s, 0.15, 7.0), hold, elbow, 1.14, 1.22);
        o.extend(parts);
        // long gloves with a stiff cuff
        let d = (w - e).unit();
        let c = mix(e, w, 0.22);
        o.push(add(Cone(c, w, 1.3, 0.92), 0.1));
        o.push(add(Cone(c, c + d * 1.1, 1.52, 1.22), 0.06));
        o.push(add(hoop(c + d * 0.1, d, 1.36, cfg.pick(0.32, 0.45)), 0.06));
        o.push(add(hoop(mix(e, w, 0.92), d, 0.9, cfg.pick(0.28, 0.4)), 0.06));
    }
    o
}

/// Eyes screwed to slits over the cloth, the peg on his nose, the tusks standing out against the cloth from below.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Purse, (0.12, -0.08), (0.45, 0.62), 0.0);
    o.push(add(l.ell([0.0, -1.45, -1.9], [1.25, 0.8, 0.6]), 0.3)); // jaw
    for s in [-1.0, 1.0] {
        // heavy brow drawn down to the middle, lids half shut
        o.push(add(l.tube(&[[s * 0.2, -2.32, 0.4], [s * 0.8, -2.2, 0.72], [s * 1.45, -1.7, 0.75]], &[cfg.pick(0.36, 0.48), cfg.pick(0.38, 0.48), cfg.pick(0.3, 0.44)]), 0.1));
        o.push(add(l.tube(&[[s * 0.3, -2.1, 0.22], [s * 0.72, -2.2, 0.3], [s * 1.15, -1.95, 0.2]], &[cfg.pick(0.18, 0.3)]), 0.05));
        // tear
        o.push(add(l.cone([s * 1.12, -1.92, -0.2], [s * 1.25, -1.9, -0.55], cfg.pick(0.16, 0.26), cfg.pick(0.24, 0.36)), 0.04));
        // pointed ears with a ring
        o.push(add(l.cone([s * 1.7, 0.3, -0.2], [s * 2.95, 1.0, 0.75], 0.68, cfg.pick(0.32, 0.48)), 0.2));
        if !cfg.fdm {
            o.push(sub(l.cone([s * 2.0, -0.28, -0.05], [s * 2.6, 0.4, 0.4], 0.28, 0.14), 0.1));
        }
        // tusks under the cloth
        o.push(add(l.cone([s * 0.85, -2.05, -1.95], [s * 0.98, -2.42, -1.1], 0.5, cfg.pick(0.36, 0.48)), 0.1));
    }
    // the cloth: from the bridge of the nose down over the chin to a point, tied behind
    let cloth = move |p: V3| {
        let q = l.local(p);
        let r = v(q[0] / 2.02, (q[1] + 0.12) / 2.36, (q[2] + 0.9) / 2.15).len();
        let a = q[0].atan2(-q[1]);
        let up = -0.3 - 0.35 * (1.0 - a.cos());
        let low = -2.95 + 1.9 * (1.0 - a.cos()).min(1.0);
        let crease = 0.07 * (7.0 * a + 1.6 * q[2]).cos();
        smax(smax((r - 1.0) * 1.9 + crease, q[2] - up, 0.12), (low - q[2]) * 0.8, 0.15).max(q[1] - 0.6) * 0.85 * l.s
    };
    o.push(add(Func(cloth, l.c - V3::splat(3.6), l.c + V3::splat(3.6)), 0.06));
    // its tip on the chest
    o.push(add(l.ell_r([0.0, -1.75, -2.75], [1.15, cfg.pick(0.45, 0.55), 1.0], rot(-14.0, 0.0, 0.0)), 0.25));
    let edge: Vec<[f64; 3]> = linspace(-105.0, 105.0, 17).map(|a: f64| {
        let (s, c) = a.to_radians().sin_cos();
        let z = -0.35 - 0.35 * (1.0 - c);
        let k = (1.0 - ((z + 0.9) / 2.15f64).powi(2)).sqrt();
        [2.04 * k * s, -0.12 - 2.38 * k * c - 0.28 * (-(a / 14.0).powi(2)).exp(), z]
    }).collect();
    o.push(add(l.tube(&edge, &[cfg.pick(0.3, 0.44)]), 0.06));
    // the peg: two legs side by side over the nose, a wire spring between them
    for s in [-1.0, 1.0] {
        o.push(add(l.cuboid_r([s * 0.52, -3.05, -0.72], [cfg.pick(0.32, 0.4), 1.15, 0.42], 0.1, rot(0.0, 0.0, -s * 6.0)), 0.04));
    }
    o.push(add(l.cone([-0.75, -3.2, -0.72], [0.75, -3.2, -0.72], cfg.pick(0.3, 0.42), cfg.pick(0.3, 0.42)), 0.03));
    // shaved sides, hair drawn up into a knot
    o.push(add(l.ell([0.0, 0.35, 1.0], [1.72, 1.9, 1.62]), 0.1));
    for x in linspace(-1.05, 1.05, cfg.choose(6, 4)) {
        o.push(add(l.tube(&[[x, -1.35 + 0.2 * x.abs(), 1.75], [x * 0.9, -0.4, 2.45], [x * 0.45, 0.7, 2.75]], &[cfg.pick(0.34, 0.5)]), 0.07));
        o.push(add(l.tube(&[[x * 1.2, 2.1 - 0.2 * x.abs(), 0.5], [x, 1.9, 1.8], [x * 0.4, 0.95, 2.75]], &[cfg.pick(0.34, 0.5)]), 0.07));
    }
    o.push(add(hoop(l.p(0.0, 0.85, 2.95), l.dir(0.0, 0.25, 1.0), 0.55, cfg.pick(0.32, 0.42)), 0.05));
    o.push(add(l.cone([0.0, 0.8, 2.6], [0.0, 0.95, 3.3], 0.6, 0.6), 0.08));
    o.extend(lock(cfg, &l, &[[0.0, 0.9, 3.2], [0.0, 1.4, 4.0], [0.1, 2.4, 3.8], [0.2, 2.9, 2.7]], [1.0, 0.0, 0.0], 0.55, 4, (0.38, 0.27), 0.08));
    // knot of the cloth at the nape
    o.push(add(l.tube(&[[1.95, 0.4, -0.75], [1.3, 1.75, -0.75], [0.0, 2.35, -0.7], [-1.3, 1.75, -0.75], [-1.95, 0.4, -0.75]], &[cfg.pick(0.4, 0.5)]), 0.08));
    o.push(add(l.sphere([0.0, 2.5, -0.7], 0.62), 0.08));
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.2, 2.6, -0.8], [s * 0.75, 2.85, -1.5], [s * 0.85, 2.7, -2.4]], &[0.42, 0.52, cfg.pick(0.34, 0.5)]), 0.08));
    }
    o
}

// ---------------------------------------------------------------- yard

/// A small hide laced into a frame of poles, at the back.
fn frame_with_hide(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(5.9, 5.6, 0.0), rot(0.0, 0.0, -46.0) * rot(-7.0, 0.0, 0.0), 1.0);
    let r = cfg.pick(0.5, 0.58);
    let (w, z0, z1) = (3.1, 1.3, 8.3);
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * w, 0.0, -0.4], [s * w, 0.0, z1 + 1.0], r, r * 0.92), 0.06));
        // prop behind it
        o.push(add(l.cone([s * w, 0.0, 6.6], [s * (w - 0.5), 2.4, -0.1], r, r), 0.08));
    }
    for z in [z0, z1] {
        o.push(add(l.cone([-w - 0.8, 0.05, z], [w + 0.8, 0.05, z], r, r * 0.92), 0.06));
        for s in [-1.0, 1.0] {
            for d in [l.dir(1.0, 0.0, 1.0), l.dir(1.0, 0.0, -1.0)] {
                o.push(add(hoop(l.p(s * w, 0.0, z), d, r + 0.28, cfg.pick(0.26, 0.36)), 0.05));
            }
        }
    }
    let mid = 0.5 * (z0 + z1);
    let (a, b) = (2.2, 2.65);
    let n = cfg.choose(14, 10);
    let rim = move |x: f64, z: f64| ((x / a).abs().powf(2.6) + (z / b).abs().powf(2.6)).powf(1.0 / 2.6);
    let th = cfg.pick(0.38, 0.52);
    let grain = Noise2::new(0.7, 1717);
    let bump = cfg.pick(0.09, 0.05);
    let sheet = move |p: V3| {
        let q = l.r.inv(p - l.c);
        let (x, z) = (q[0], q[2] - mid);
        let t = rim(x, z);
        let edge = (t - 1.0 - 0.07 * (n as f64 * z.atan2(x)).cos()) * 1.8;
        smax(edge, (q[1] - 0.3 * (1.0 - t * t).max(0.0)).abs() - th - bump * grain.at(x, z), 0.2) * 0.75
    };
    let e = l.r.extent(v(a + 0.5, 1.0, b + 0.5));
    let c = l.p(0.0, 0.0, mid);
    o.push(add(Func(sheet, c - e, c + e), 0.03));
    for g in round(n, 0.0) {
        let (s, k) = g.sin_cos();
        let u = 0.95 / rim(k, s);
        let out = (w / k.abs().max(1e-6)).min(0.5 * (z1 - z0) / s.abs().max(1e-6));
        o.push(add(l.tube(&[[k * u, 0.0, mid + s * u], [k * out, 0.0, mid + s * out]], &[cfg.pick(0.3, 0.42)]), 0.05));
    }
    o
}

/// Basket of oak bark for the pit, some strips beside it.
fn bark(cfg: &Cfg) -> Vec<Op> {
    let c = at(-7.2, -4.5, 0.2);
    let mut o = basket(cfg, c, 2.15, 3.0);
    let mut rng = Rng::new(1713);
    let strip = |p: V3, m: M3, len: f64| {
        // arched outside, flat inside
        let t = cfg.pick(0.65, 0.85);
        let f = move |x: V3| {
            let q = m.inv(x - p);
            let ridge = 0.08 * (9.0 * q[0].atan2(q[1] + 0.35)).cos();
            smax(smax(q[0].hypot(q[1] + 0.35) - 0.35 - t - ridge, -q[1], 0.12), q[2].abs() - len, 0.1) * 0.85
        };
        let e = m.extent(v(1.4, 1.4, len + 0.2));
        add(Func(f, p - e, p + e), 0.05)
    };
    for a in round(cfg.choose(7, 5), 0.3) {
        let d = v(a.cos(), a.sin(), 0.0);
        let up = (UP + d * rng.uniform(0.1, 0.4)).unit();
        o.push(strip(c + d * 1.15 + UP * (3.0 + rng.uniform(0.0, 0.7)), basis(up, d), 1.7));
    }
    o.push(strip(c + UP * 3.6, basis(v(0.2, 0.1, 1.0), v(0.0, -1.0, 0.0)), 1.9));
    for (x, y, a) in [(-3.4, -8.8, 25.0f64), (-1.9, -10.0, -40.0)] {
        o.push(strip(at(x, y, 0.05), basis(v(a.to_radians().cos(), a.to_radians().sin(), 0.05), UP), 1.0));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let relief = heightfield(Style::Earth, 1713);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| 0.15 + relief(x, y))];
    ops.extend(pit(cfg));
    ops.extend(frame_with_hide(cfg));
    ops.extend(bark(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(hook(cfg));
    ops.extend(hide(cfg));
    let crown = head_frame().p(0.0, 0.4, 2.7)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.12), DIAM)?, &[("crown", crown)])
}
