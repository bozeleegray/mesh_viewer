//! Shrine Maiden (#1807), Medium NPC, 25 mm base: in the turn of the sacred dance, bell tree and fan raised, sleeves flying, she
//! must not stop and must not laugh, although a fox kit from the shrine has got hold of one of the ribbons.
use crate::bases::base_dims;
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::city::combed;
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::kimono::{arm_flying, collar};
use crate::kits::rustic::Hold;
use crate::sdf::{add, smax, sub, Cone, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// Top of the shrine boards over the base top.
const BOARDS: f64 = 0.6;
const SIDES: [f64; 2] = [-1.0, 1.0];

/// Scale of her frames: about 20 mm tall.
const TALL: f64 = 0.92;
/// Ends of the bell tree along its handle, measured from her fist.
const POMMEL: f64 = -1.7;
const TIP: f64 = 5.6;

fn stand() -> Local {
    Local(at(0.8, 2.4, BOARDS), rot(0.0, 0.0, 8.0), TALL)
}
/// Trunk, z from the soles: turned against the hips, leaning away from the bells.
fn trunk() -> Local {
    let b = stand();
    let m = b.r * rot(-3.0, 4.0, -8.0);
    Local(b.p(0.0, 0.1, 8.9) - m * v(0.0, 0.0, 8.9 * TALL), m, TALL)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.45, 19.1), stand().r * rot(4.0, -5.0, -20.0), 0.92)
}
/// Right fist and the way the bell tree points.
fn bells_at() -> (V3, V3) {
    let b = stand();
    (b.p(-5.2, -2.9, 20.2), b.dir(-0.12, -0.22, 1.0))
}
/// Left fist and the way the fan points.
fn fan_at() -> (V3, V3) {
    let b = stand();
    (b.p(6.8, -2.7, 14.0), b.dir(0.42, -0.12, 0.9))
}
/// The fox kit sits at her right and looks up along the ribbon.
fn kit() -> Local {
    Local(at(-7.2, -2.5, BOARDS), rot(0.0, 0.0, 75.0), 1.0)
}
fn kit_head() -> Local {
    let l = kit();
    Local(l.p(0.0, -0.7, 3.7), l.r * rot(-28.0, 6.0, 0.0), 1.0)
}

/// Pleats of the skirt: as many round the hem on both layers, so that they run on from one into the other.
fn pleat(n: f64, a: f64, z: f64) -> f64 {
    let t = n * (a + 0.05 * z);
    t.cos() + 0.25 * (2.0 * t).sin()
}

/// The long skirt, its hem swung out in the turn. In the frame of `stand`.
fn skirt(cfg: &Cfg) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync + 'static> {
    let (n, deep) = cfg.choose((14.0, 0.19), (9.0, 0.26));
    Gown {
        rows: vec![[-0.1, 3.75, 3.4, 0.4, -0.5], [1.6, 3.45, 3.1, 0.35, -0.45], [4.5, 2.95, 2.7, 0.2, -0.25], [7.5, 2.6, 2.4, 0.05, 0.0], [9.6, 2.4, 2.15, 0.0, 0.1]],
        folds: move |a: f64, z: f64| deep * (1.0 - 0.055 * z).max(0.3) * pleat(n, a, z),
        frame: stand(),
    }
}

/// Its upper part, tied high above the waist. In the frame of `trunk`.
fn waist(cfg: &Cfg) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync + 'static> {
    let (n, deep) = cfg.choose((14.0, 0.08), (9.0, 0.1));
    Gown {
        rows: vec![[8.2, 2.55, 2.3, 0.0, 0.05], [10.2, 2.35, 2.05, 0.0, 0.0], [12.2, 2.45, 2.0, 0.0, -0.03]],
        folds: move |a: f64, z: f64| deep * pleat(n, a, z),
        frame: trunk(),
    }
}

fn jacket() -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync + 'static> {
    Gown {
        rows: vec![[8.6, 2.2, 1.9, 0.0, 0.1], [10.4, 2.05, 1.75, 0.0, 0.0], [12.6, 2.2, 1.78, 0.0, -0.05], [14.6, 2.4, 1.7, 0.0, 0.0], [16.0, 2.0, 1.4, 0.0, 0.15], [17.0, 1.1, 1.0, 0.0, 0.2]],
        folds: |a: f64, z: f64| 0.05 * (5.0 * a + 0.8 * z).cos() * (z - 13.0).clamp(0.0, 1.0) * ((16.0 - z) / 1.5).clamp(0.0, 1.0),
        frame: trunk(),
    }
}

// ---------------------------------------------------------------- the shrine floor

fn floor(cfg: &Cfg) -> Op {
    let gap = cfg.pick(0.13, 0.2);
    let grain = cfg.pick(0.04, 0.0);
    ground(base_dims(DIAM).2, 1.0, move |x, y| {
        let row = (y / 2.5).floor();
        let d = (y - 2.5 * row).min(2.5 * (row + 1.0) - y);
        // butt joints, shifted from board to board
        let e = ((x + 3.7 * row).rem_euclid(13.0) - 6.5).abs();
        if d.min(e) < gap {
            return BOARDS - 0.35;
        }
        BOARDS + grain * (5.5 * y + 0.7 * (0.55 * x + 2.0 * row).sin()).cos()
    })
}

/// Maple leaf, lying on the point c with its normal n, its tip toward `to`.
fn leaf(cfg: &Cfg, c: V3, n: V3, to: V3, s: f64) -> Vec<Op> {
    let m = basis(n, to);
    let d = |deg: f64| { let (s, c) = deg.to_radians().sin_cos(); m.0[1] * c + m.0[0] * s };
    let (a, b) = (cfg.pick(0.42, 0.52), cfg.pick(0.25, 0.42));
    let mut o: Vec<Op> = [(-112.0, 0.85), (-56.0, 1.25), (0.0, 1.5), (56.0, 1.25), (112.0, 0.85)].iter().map(|&(deg, len)| add(Cone(c, c + d(deg) * (len * s), a, b), 0.05)).collect();
    o.push(add(Cone(c, c - m.0[1] * (1.15 * s), b, b), 0.05));
    o
}

fn leaves(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (x, y, deg, s) in [(-3.2, -8.4, 30.0, 1.0), (1.2, -7.3, 160.0, 0.9), (-0.9, -9.4, -75.0, 0.75), (8.8, -1.6, 100.0, 0.95), (-6.6, 5.6, 215.0, 1.0), (-3.4, 8.6, 60.0, 0.8), (5.6, 7.2, 310.0, 0.9)] {
        let (sn, c) = f64::to_radians(deg).sin_cos();
        o.extend(leaf(cfg, at(x, y, BOARDS + 0.05), UP, v(c, sn, 0.0), s));
    }
    // one has settled on her skirt
    let (p, n) = skirt(cfg).on(42.0, 3.4, 0.12);
    o.extend(leaf(cfg, p, n, v(0.5, 0.2, -1.0), 0.8));
    o
}

/// Stand with the wand of folded paper streamers.
fn streamers(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(6.0, -6.5, BOARDS), rot(0.0, 0.0, 14.0), 1.0);
    let r = cfg.pick(0.42, 0.55);
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 0.2], [1.45, 1.45, 0.45], 0.1), 0.03),
        add(l.cuboid([0.0, 0.0, 0.85], [0.95, 0.95, 0.35], 0.1), 0.03),
        add(l.cone([0.0, 0.0, 0.8], [0.0, 0.0, 8.7], r, r), 0.1),
        add(l.sphere([0.0, 0.0, 8.8], r + 0.12), 0.05),
    ];
    let t = cfg.pick(0.27, 0.42);
    for s in SIDES {
        let n = cfg.choose(4, 3);
        for i in 0..n {
            // each fold hangs outside and in front of the one above
            let (x, y, z) = (s * (0.7 + 0.5 * i as f64), -0.08 * i as f64, 7.5 - 1.15 * i as f64);
            o.push(add(l.cuboid_r([x, y, z], [0.56, t, 0.82], 0.08, rot(0.0, s * -7.0, 0.0)), 0.03));
            if !cfg.fdm && i > 0 {
                o.push(sub(l.cone([x - s * 0.5, y - t, z + 0.5], [x + s * 0.5, y - t, z + 0.78], 0.08, 0.08), 0.03));
            }
        }
    }
    // the cord that ties them on
    o.push(add(l.cone([-0.5, -0.05, 8.0], [0.5, -0.05, 8.0], cfg.pick(0.4, 0.5), cfg.pick(0.4, 0.5)), 0.05));
    o
}

// ---------------------------------------------------------------- the fox kit

fn fox(cfg: &Cfg) -> Vec<Op> {
    let (l, h) = (kit(), kit_head());
    let mut o = vec![
        add(union![0.6; l.ell([0.0, 0.75, 1.15], [1.1, 1.25, 1.2]), l.cone([0.0, 0.3, 1.5], [0.0, -0.4, 2.7], 0.95, 0.72)], 0.05),
        add(l.cone([0.0, -0.4, 2.7], [0.0, -0.6, 3.5], 0.7, 0.68), 0.2),
        // the brush laid round its side
        add(l.tube(&[[0.0, 1.7, 0.6], [-1.3, 2.3, 0.75], [-2.2, 1.3, 0.85], [-2.1, 0.0, 0.8], [-1.6, -0.8, 0.75]], &[0.5, 0.8, 0.92, 0.8, cfg.pick(0.32, 0.5)]), 0.08),
        add(h.ell([0.0, 0.0, 0.0], [0.98, 0.92, 0.85]), 0.12),
        add(h.cone([0.0, -0.6, -0.15], [0.0, -1.7, -0.25], 0.46, cfg.pick(0.27, 0.42)), 0.12),
        add(h.sphere([0.0, -1.85, -0.12], cfg.pick(0.23, 0.34)), 0.04),
        // the red bib of a shrine fox
        add(hoop(l.p(0.0, -0.42, 2.85), l.dir(0.0, -0.4, 0.92), 0.76, cfg.pick(0.28, 0.4)), 0.05),
        add(l.ell_r([0.0, -1.08, 2.15], [0.68, cfg.pick(0.28, 0.4), 0.72], rot(-18.0, 0.0, 0.0)), 0.06),
    ];
    for s in SIDES {
        o.push(add(h.cone([s * 0.55, -0.15, -0.2], [s * 1.12, 0.15, -0.42], 0.42, cfg.pick(0.27, 0.42)), 0.12));
        o.push(add(h.cone([s * 0.52, 0.15, 0.5], [s * 0.82, 0.2, 1.75], 0.48, cfg.pick(0.24, 0.42)), 0.08));
        // haunches and hind feet
        o.push(add(l.ell([s * 0.8, 0.5, 0.95], [0.52, 0.95, 0.9]), 0.1));
        o.push(add(l.ell([s * 0.9, -0.35, 0.22], [0.4, 0.8, 0.34]), 0.06));
        if !cfg.fdm {
            o.push(sub(h.cone([s * 0.62, -0.3, 0.85], [s * 0.78, -0.12, 1.4], 0.2, 0.1), 0.05));
            o.push(sub(h.tube(&[[s * 0.28, -0.98, 0.1], [s * 0.5, -0.88, 0.24], [s * 0.74, -0.66, 0.24]], &[0.1]), 0.03));
            for i in 0..2 {
                // white tip and fur of the brush
                let y = -0.15 + 0.7 * i as f64;
                o.push(sub(l.tube(&[[-2.1 + s * 0.6, y, 1.35], [-2.15 + s * 0.25, y - 0.45, 1.62], [-2.1, y - 0.6, 1.66]], &[0.1]), 0.05));
            }
        }
    }
    // one paw on the boards, the other at the end of the ribbon
    o.push(add(l.cone([0.48, -0.5, 2.0], [0.5, -0.95, 0.35], 0.44, cfg.pick(0.35, 0.46)), 0.1));
    o.push(add(l.ell([0.5, -1.15, 0.2], [0.38, 0.52, 0.32]), 0.06));
    o.push(add(l.cone([-0.48, -0.5, 2.0], [-0.5, -1.35, 1.65], 0.44, cfg.pick(0.35, 0.46)), 0.1));
    o.push(add(l.cone([-0.5, -1.35, 1.65], [-0.35, -1.85, 2.15], cfg.pick(0.35, 0.46), cfg.pick(0.37, 0.47)), 0.05));
    o
}

/// Silk ribbon through the points: two strands side by side along `side`, melted into one band.
fn ribbon(cfg: &Cfg, p: &[V3], side: V3) -> Vec<Op> {
    let (r, w) = (cfg.pick(0.31, 0.46), side.unit() * cfg.pick(0.27, 0.32));
    SIDES.map(|s| add(curve(&p.iter().map(|&q| q + w * s).collect::<Vec<_>>(), &[r]), cfg.pick(0.12, 0.2))).into()
}

fn ribbons(cfg: &Cfg) -> Vec<Op> {
    let (c, ax) = bells_at();
    let from = c + ax * (POMMEL + 0.1);
    let (l, h) = (kit(), kit_head());
    let mouth = h.p(0.0, -1.35, -0.42);
    let away = v(-0.8, -0.6, 0.0);
    // the one the kit has caught, pulled out of its fall
    let mut o = ribbon(cfg, &[from, from + away * 1.3 - UP * 2.6, mix(from, mouth, 0.5) + away * 0.4, mix(from, mouth, 0.78) - UP * 0.5, mouth], l.dir(1.0, 0.0, 0.0));
    o.extend(ribbon(cfg, &[mouth, h.p(0.0, -1.55, -0.8), l.p(-0.3, -1.9, 2.3)], l.dir(1.0, 0.0, 0.0)));
    // and the one that falls as it should, over jacket and skirt
    let (g, s) = (waist(cfg), skirt(cfg));
    let on = [jacket().on(-52.0, 14.0, 0.45).0, g.on(-46.0, 11.4, 0.6).0, g.on(-38.0, 9.2, 0.4).0, s.on(-34.0, 6.6, 0.3).0, s.on(-42.0, 4.4, 0.3).0, s.on(-37.0, 2.4, 0.3).0];
    let line: Vec<V3> = [from, from + v(0.35, -0.55, -2.6)].into_iter().chain(on).collect();
    o.extend(ribbon(cfg, &line, stand().dir(0.85, -0.5, 0.0)));
    o
}

// ---------------------------------------------------------------- the dancer

/// Handle, guard and three tiers of round bells, seven, five and three.
fn bell_tree(cfg: &Cfg) -> Vec<Op> {
    let (c, ax) = bells_at();
    let q = |t: f64| c + ax * t;
    let r = cfg.r_haft(0.45);
    let mut o = vec![
        add(Cone(q(POMMEL), q(TIP), r, r), 0.05),
        add(Sphere(q(POMMEL), r + 0.2), 0.05),
        add(Disc(q(1.25), q(1.7), 1.05, 0.12), 0.04),
        add(Cone(q(TIP), q(TIP + 0.65), cfg.pick(0.5, 0.6), cfg.pick(0.27, 0.42)), 0.05),
    ];
    let m = basis(ax, v(0.0, -1.0, 0.0));
    let b = cfg.pick(0.5, 0.62);
    for (t, wide, n) in [(2.55, 1.6, cfg.choose(7, 6)), (3.8, 1.2, cfg.choose(5, 4)), (5.0, 0.8, 3)] {
        // a dish carries the bells of a tier
        o.push(add(Cone(q(t + 0.55), q(t + 0.15), 0.5, 0.55), 0.1));
        o.push(add(Disc(q(t), q(t + cfg.pick(0.5, 0.65)), wide, 0.15), 0.08));
        for a in round(n, 0.45 * t) {
            let d = m.0[0] * a.cos() + m.0[1] * a.sin();
            let p = q(t + 0.05) + d * wide;
            o.push(add(Sphere(p, b), 0.04));
            if !cfg.fdm {
                // slit of the bell
                let u = ax.cross(d);
                o.push(sub(curve(&[p + u * 0.42 - ax * 0.24, p + d * 0.47 - ax * 0.24, p - u * 0.42 - ax * 0.24], &[0.09]), 0.03));
            }
        }
    }
    o
}

/// The open folding fan: pleated paper on ribs, the sun on its face.
fn fan(cfg: &Cfg) -> Vec<Op> {
    let (c, ax) = fan_at();
    let l = Local(c + ax * 0.4, basis(ax, stand().dir(0.0, 1.0, 0.0)), 1.0); // x across, y back, z out along the middle rib
    let (reach, half, n) = (3.9, 62f64.to_radians(), cfg.choose(9.0, 6.0));
    let (t, amp) = cfg.choose((0.28, 0.13), (0.42, 0.15));
    let sheet = move |p: V3| {
        let q = l.local(p);
        let (r, a) = (q[0].hypot(q[2]), q[0].atan2(q[2]));
        let wave = amp * (r / reach).min(1.0) * (TAU * n * (a + half) / (2.0 * half)).cos();
        let side = (a.abs() - half).clamp(-1.0, 1.0) * r;
        smax(smax((q[1] - wave).abs() - t, r - reach, 0.12), side, 0.12) * 0.85
    };
    let e = l.r.extent(v(reach + 0.3, 0.9, reach + 0.3));
    let r = cfg.pick(0.34, 0.48);
    let mut o = vec![add(Func(sheet, l.c - e, l.c + e), 0.05), add(Cone(c - ax * 1.35, c + ax * 1.1, 0.46, 0.5), 0.1)];
    for s in SIDES {
        // guard ribs
        let (x, z) = (reach * (s * half).sin(), reach * half.cos());
        o.push(add(l.cone([0.0, 0.0, 0.0], [0.97 * x, 0.0, 0.97 * z], r, r), 0.05));
    }
    if !cfg.fdm {
        for i in 1..9 {
            // below the paper the ribs lie apart
            let a = half * (i as f64 / 4.5 - 1.0);
            o.push(sub(l.cone([0.95 * a.sin(), -0.3, 0.95 * a.cos()], [1.75 * a.sin(), -0.32, 1.75 * a.cos()], 0.07, 0.12), 0.03));
        }
    }
    o.push(add(l.ell([0.0, -0.3, 2.75], [0.72, cfg.pick(0.32, 0.45), 0.72]), 0.04));
    o
}

fn dancer(cfg: &Cfg) -> Vec<Op> {
    let (b, t, h) = (stand(), trunk(), head_frame());
    let (s, g, w) = (skirt(cfg), jacket(), waist(cfg));
    let r = cfg.pick(0.31, 0.44);
    let mut trim = vec![add(s.band(-180.0, 180.0, 0.25, -0.1, cfg.pick(0.3, 0.42)), 0.06)];
    // two turns of the skirt's ties and their bow, the ends hanging down in front
    for z in cfg.choose(vec![11.75, 11.15], vec![11.5]) {
        trim.push(add(w.band(-180.0, 180.0, z, 0.12, cfg.pick(0.33, 0.48)), 0.05));
    }
    let (p, n) = w.on(4.0, 11.45, 0.45);
    let side = UP.cross(n).unit();
    trim.push(add(Sphere(p, cfg.pick(0.5, 0.6)), 0.05));
    for k in SIDES {
        trim.push(add(curve(&[p, p + side * (k * 1.0) + UP * 0.6 + n * 0.15, p + side * (k * 1.75) + UP * 0.1, p + side * (k * 1.0) - UP * 0.3, p], &[r]), 0.06));
        let end = [p, w.on(4.0 + 8.0 * k, 10.0, 0.25).0, w.on(4.0 + 7.0 * k, 8.8, 0.3).0, s.on(4.0 + 9.0 * k, 6.6, 0.25).0];
        trim.push(add(curve(&end, &[r, r, r, cfg.pick(0.36, 0.48)]), 0.06));
    }
    // the knee that carries the slide shows under the cloth
    let mut o = vec![add(s, 0.05), add(w, 0.5), add(b.cone([1.2, -0.9, 7.0], [1.7, -2.1, 4.4], 1.3, 1.1), 0.9), add(b.cone([1.7, -2.1, 4.4], [2.0, -3.0, 1.0], 1.1, 0.8), 0.7)];
    o.push(add(g, 0.12));
    o.extend(trim);
    o.push(add(Cone(t.p(0.0, 0.1, 16.0), h.p(0.0, 0.4, -1.2), 0.95, 0.88), 0.25));
    o.push(sub(t.ell([0.0, -1.4, 16.6], [0.6, 0.6, 1.0]), 0.12));
    o.extend(collar(cfg, &jacket(), 16.7, 3.4));

    // the sliding foot in its split-toed sock
    let f = Local(b.p(2.0, -4.2, -0.05), b.r * rot(0.0, 0.0, 14.0), 1.05);
    o.push(add(union![0.35; f.ell([0.0, 1.1, 0.95], [0.66, 0.9, 0.85]), f.ell([0.0, -0.1, 0.62], [0.68, 1.35, 0.52]), f.ell([0.05, -0.95, 0.4], [0.72, 0.75, 0.4])], 0.05));
    if !cfg.fdm {
        o.push(sub(f.cone([-0.24, -1.75, 0.5], [-0.2, -0.95, 0.92], 0.11, 0.08), 0.04));
    }

    // arms: the sleeves lag behind the turn
    let (c, ax) = bells_at();
    let hold = Hold { c, axis: ax, rh: cfg.r_haft(0.45), out: b.dir(-0.6, 0.8, 0.0), thumb: 1.0 };
    o.extend(arm_flying(cfg, t.p(-2.15, 0.1, 15.2), hold, b.dir(-1.0, 0.3, -0.5), 0.55, TALL, 0.92, v(-0.9, 2.0, -3.0)).0);
    let (c, ax) = fan_at();
    let hold = Hold { c, axis: ax, rh: 0.5, out: b.dir(-0.35, 0.9, 0.1), thumb: 1.0 };
    o.extend(arm_flying(cfg, t.p(2.15, 0.1, 15.2), hold, b.dir(0.3, 0.5, -1.0), 0.55, TALL, 0.92, v(0.2, 1.6, -3.4)).0);
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = woman(cfg, &l, &Woman {
        look: (-0.16, -0.12), // down at the kit, from the corner of the eye
        brows: [0.24, 0.12],
        nose: (0.42, 0.25),
        broad: 0.96,
        mouth: [[-0.55, -1.95, -1.2], [-0.2, -2.1, -1.33], [0.2, -2.1, -1.35], [0.48, -1.97, -1.27]],
    });
    let knot = [0.0, 2.15, -1.15];
    o.extend(combed(cfg, &l, knot, 98.0));
    // the tail in its paper sleeve, then loose down the back and off to the side
    let (g, w, s) = (jacket(), waist(cfg), skirt(cfg));
    let tie = l.p(0.0, 2.3, -2.6);
    o.push(add(Cone(l.p(0.0, 2.1, -1.0), tie, 0.72, 0.62), 0.12));
    for k in [0.3, 0.95] {
        let a = mix(l.at(V3(knot)), tie, k);
        o.push(add(hoop(a, tie - l.at(V3(knot)), 0.62, cfg.pick(0.27, 0.4)), 0.04));
    }
    let line = [tie, g.on(181.0, 14.6, 0.35).0, g.on(184.0, 13.0, 0.45).0, w.on(190.0, 11.2, 0.55).0, w.on(200.0, 9.4, 0.4).0, s.on(212.0, 7.4, 0.35).0];
    let world = Local(V3::splat(0.0), M3::ID, 1.0);
    let side = l.dir(1.0, 0.0, 0.0);
    o.extend(lock(cfg, &world, &line.map(|p| p.0), side.0, 0.75, 5, (0.36, 0.3), 0.08));

    // blossoms over the brow, beads at the temples
    let r = cfg.pick(0.3, 0.44);
    let band = [[-1.95, 0.0, 1.05], [-1.35, -0.75, 1.95], [0.0, -1.0, 2.4], [1.35, -0.75, 1.95], [1.95, 0.0, 1.05]];
    o.push(add(l.tube(&band, &[r]), 0.06));
    for (i, q) in band.into_iter().enumerate() {
        let c = V3(q);
        let n = (c - v(0.0, 0.35, 0.55)).unit();
        let m = basis(n, UP);
        let size = if i == 2 { 0.62 } else { 0.5 };
        for a in round(5, PI / 2.0) {
            let p = c + n * 0.2 + (m.0[0] * a.cos() + m.0[1] * a.sin()) * size;
            o.push(add(l.sphere(p.0, cfg.pick(0.33, 0.42)), 0.04));
        }
        o.push(add(l.sphere((c + n * 0.42).0, cfg.pick(0.28, 0.42)), 0.03));
    }
    for s in SIDES {
        o.push(add(l.tube(&[[s * 2.0, -0.05, 1.0], [s * 2.05, -0.35, 0.2], [s * 1.95, -0.5, -0.6]], &[cfg.pick(0.29, 0.42)]), 0.08));
        o.push(add(l.sphere([s * 1.95, -0.5, -0.75], cfg.pick(0.38, 0.48)), 0.05));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor(cfg)];
    ops.extend(streamers(cfg));
    ops.extend(dancer(cfg));
    ops.extend(leaves(cfg));
    ops.extend(head(cfg));
    ops.extend(bell_tree(cfg));
    ops.extend(fan(cfg));
    ops.extend(fox(cfg));
    ops.extend(ribbons(cfg));
    let crown = head_frame().p(0.0, 0.35, 2.57)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
