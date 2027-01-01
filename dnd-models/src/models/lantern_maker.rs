//! Lantern Maker (#1763), Small NPC, 25 mm base: a gnome with a firefly on one raised finger, cooing at it. In her other
//! hand is the lantern she wants it to move into, its door open on a small made bed. The frog on her paper stack has seen
//! the firefly too.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::sdf::{add, rod, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Prim, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// Middle of the palm of the raised right hand, and of the left one under the lantern.
const RAISED: V3 = v(-5.0, -4.9, 13.4 + H);
const HOLDING: V3 = v(3.9, -4.1, 7.6 + H);
/// Direction of the raised finger.
const POINT: V3 = v(-0.1, -0.2, 1.0);
/// Middle of the lantern in her hand, its radius and half height, and the way its door faces.
const LAMP: V3 = v(3.9, -4.3, 10.7 + H);
const LAMP_R: f64 = 2.35;
const LAMP_H: f64 = 2.5;
const DOOR: V3 = v(-0.756, -0.655, 0.0);
/// Stack of paper under the frog, pot under the string of lanterns, basket.
const STACK: (f64, f64) = (-6.6, -4.4);
const POT: (f64, f64) = (8.2, 2.4);
const BASKET: (f64, f64) = (-6.3, 5.6);

/// Pelvis and trunk: she leans toward the raised hand.
fn trunk() -> Local {
    Local(at(0.0, 0.8, 5.6), rot(5.0, -3.0, -4.0), 1.0)
}

fn head_frame() -> Local {
    let t = trunk();
    Local(t.p(0.0, -0.35, 9.25), t.r * rot(-17.0, -8.0, -34.0), 1.0)
}

/// Radius of a paper lantern at height z from its middle.
fn belly(r: f64, half: f64, z: f64) -> f64 {
    r * (1.0 - 0.4 * (z / half).powi(2))
}

/// Closed paper lantern: a pleated barrel between two wooden caps.
fn lantern(cfg: &Cfg, o: &mut Vec<Op>, c: V3, r: f64, half: f64, pleats: f64) {
    let deep = cfg.pick(0.12, 0.1);
    let paper = move |p: V3| {
        let q = p - c;
        let fold = deep * (PI * pleats * (q[2] / half + 1.0)).cos();
        smax((q[0].hypot(q[1]) - belly(r, half, q[2].clamp(-half, half)) + fold) * 0.75, q[2].abs() - half, 0.15)
    };
    let e = v(r + 0.3, r + 0.3, half + 0.1);
    o.push(add(Func(paper, c - e, c + e), 0.04));
    let w = 0.66 * r;
    for s in [-1.0, 1.0] {
        let z = |d: f64| c + UP * (s * (half + d));
        o.push(add(Disc(z(-0.35), z(cfg.pick(0.35, 0.45)), w, 0.12), 0.03));
    }
}

/// Hand with the palm facing `palm`, the fingers along `fwd` and the thumb on the side `thumb`. Pointing: the first finger is
/// straight, the others closed. Otherwise the hand is open and the fingers bend a little toward the palm.
fn hand(cfg: &Cfg, c: V3, fwd: V3, palm: V3, thumb: V3, s: f64, pointing: bool) -> Vec<Op> {
    let f = fwd.unit();
    let n = (palm - f * palm.dot(f)).unit();
    let mut side = n.cross(f);
    if side.dot(thumb) < 0.0 {
        side = -side;
    }
    let q = |x: f64, y: f64, z: f64| c + (side * x + n * y + f * z) * s;
    let m = basis(f, n);
    let r = cfg.pick(0.3, 0.46) * s;
    let mut o = vec![add(Ellipsoid(c, v(0.86, cfg.fdm_min(0.42 * s, 0.5) / s, 0.92) * s, m), 0.2 * s)];
    let row = cfg.choose(vec![0.6, 0.2, -0.2, -0.58], vec![0.5, -0.06, -0.6]);
    for (i, x) in row.into_iter().enumerate() {
        let long = 1.0 - 0.1 * (i as f64 - 1.0).abs();
        let path = if pointing && i == 0 {
            vec![q(x, 0.0, 0.7), q(x, 0.06, 1.7), q(x, 0.0, 2.7)]
        } else if pointing {
            vec![q(x, -0.05, 0.75), q(x, 0.45, 1.15), q(x, 0.95, 0.75), q(x, 0.6, 0.15)]
        } else {
            vec![q(x, 0.0, 0.7), q(1.1 * x, 0.1, 0.7 + 0.65 * long), q(1.15 * x, 0.4, 0.7 + 1.2 * long), q(1.15 * x, 0.8, 0.7 + 1.5 * long)]
        };
        let thick = if pointing && i == 0 { r * 1.12 } else { r };
        o.push(add(Tube::new(&path, &vec![thick; path.len()], true), 0.07 * s));
    }
    let tip = if pointing { [q(1.0, 0.55, 0.45), q(0.35, 1.2, 0.7)] } else { [q(1.3, 0.25, 0.25), q(1.65, 0.6, 0.75)] };
    o.push(add(Tube::new(&[q(0.55, 0.1, -0.35), tip[0], tip[1]], &[0.36 * s, r * 1.08, r], true), 0.1 * s));
    o
}

/// Top of the raised finger.
fn fingertip() -> V3 {
    let (f, palm) = (POINT.unit(), v(0.7, 0.7, 0.0));
    let n = (palm - f * palm.dot(f)).unit();
    // the side of the thumb, as in `hand`
    RAISED + f * 3.0 + f.cross(n) * 0.6
}

/// Skirt and bodice in one, from the boards to the neck.
fn dress(cfg: &Cfg) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let deep = cfg.pick(1.0, 0.85);
    Gown {
        rows: vec![
            [-5.7, 3.95, 3.7, 0.0, -0.1],
            [-4.6, 3.85, 3.55, 0.0, -0.1],
            [-2.0, 3.45, 3.1, 0.0, 0.0],
            [0.3, 2.9, 2.55, 0.0, 0.05],
            [2.2, 2.3, 1.95, 0.0, 0.0],
            [3.3, 2.2, 1.8, 0.0, -0.05],
            [4.7, 2.4, 1.85, 0.0, -0.05],
            [5.9, 2.1, 1.55, 0.0, 0.05],
            [6.9, 1.25, 1.15, 0.0, 0.05],
            [7.5, 0.9, 0.9, 0.0, 0.0],
        ],
        folds: move |a: f64, z: f64| {
            let amp = interp(z, &[(-5.7, 0.3), (-2.0, 0.22), (1.5, 0.08), (2.6, 0.0)]);
            deep * amp * ((9.0 * a + 0.2 * z).sin() + 0.35 * (13.0 * a + 1.0).sin())
        },
        frame: trunk(),
    }
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let gown = dress(cfg);
    let mut o = Vec::new();
    // apron with a scalloped hem
    let under = dress(cfg);
    let (lo, hi) = under.bbox();
    let thick = cfg.pick(0.32, 0.48);
    let apron = move |p: V3| {
        let q = t.r.inv(p - t.c);
        let a = q[0].atan2(-q[1]).abs();
        let side = (a - interp(q[2], &[(-4.0, 0.84), (0.5, 0.8), (3.0, 0.55)])) * 2.4;
        let hem = -3.7 + 0.22 * (12.0 * a).cos();
        smax(smax(under.at(p) - thick, side, 0.12), (q[2] - 3.0).max(hem - q[2]) * 0.8, 0.12)
    };
    let pad = V3::splat(0.6);
    // waistband, its bow behind, and the pocket
    let band = cfg.pick(0.36, 0.5);
    let mut trim = vec![add(gown.band(-180.0, 180.0, 2.9, 0.22, band), 0.05)];
    let (c, n) = gown.on(180.0, 2.9, 0.4);
    let across = UP.cross(n).unit();
    for s in [-1.0, 1.0] {
        trim.push(add(Ellipsoid(c + across * (s * 0.85) + UP * 0.12, v(0.85, 0.42, 0.55), basis(UP, n)), 0.08));
        trim.push(add(curve(&[c, gown.on(180.0 + s * 9.0, 1.5, 0.35).0, gown.on(180.0 + s * 14.0, -0.6, 0.3).0], &[band, 0.42, cfg.pick(0.42, 0.52)]), 0.08));
    }
    trim.push(add(Sphere(c, cfg.pick(0.5, 0.6)), 0.05));
    let lip = gown.line(&[(-30.0, 1.0), (-15.0, 0.85), (0.0, 0.8), (15.0, 0.85), (30.0, 1.0)], thick + 0.12);
    trim.push(add(curve(&lip, &[cfg.pick(0.3, 0.45)]), 0.05));
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            trim.push(sub(curve(&gown.line(&[(s * 30.0, 0.8), (s * 28.0, -0.9), (s * 20.0, -1.7), (0.0, -1.9)], thick + 0.02), &[0.1]), 0.04));
        }
        // buttons of the bodice
        for z in [3.8, 4.6, 5.4] {
            trim.push(add(Sphere(gown.on(0.0, z, 0.05).0, 0.27), 0.03));
        }
    }
    // rolls of paper that stand in the pocket
    for (a, r, z) in [(-14.0, 0.5, 2.0), (6.0, 0.45, 1.75)] {
        let (foot, top) = (gown.on(a, 0.4, 0.45).0, gown.on(a, z, 0.55).0);
        let r = cfg.pick(r, 0.5);
        trim.push(add(Disc(foot, top, r, 0.1), 0.05));
        if !cfg.fdm {
            trim.push(sub(rod(top - (top - foot).unit() * 0.25, top + UP * 0.4, 0.16), 0.03));
        }
    }
    // kerchief round the neck, knotted in front
    trim.push(add(gown.band(-180.0, 180.0, 6.75, 0.12, cfg.pick(0.44, 0.5)), 0.12));
    let (c, _) = gown.on(8.0, 6.35, 0.45);
    trim.push(add(Sphere(c, 0.5), 0.1));
    for a in [-6.0, 24.0] {
        trim.push(add(curve(&[c, gown.on(a, 5.7, 0.3).0, gown.on(a * 1.25, 5.0, 0.22).0], &[0.4, 0.5, cfg.pick(0.32, 0.45)]), 0.08));
    }
    o.push(add(gown, 0.1));
    o.push(add(Func(apron, lo - pad, hi + pad), 0.05));
    o.extend(trim);
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(t.p(s * 0.9, -1.2, 4.75), v(1.0, 0.8, 0.95), t.r), 0.6));
        o.extend(shoe(at(s * 1.45, -1.85, 1.55), v(s * 0.3 - 0.1, -1.0, 0.0), 1.0));
    }
    o
}

/// Wire snips on a cord at her right hip.
fn snips(cfg: &Cfg) -> Vec<Op> {
    let gown = dress(cfg);
    let hook = gown.on(-72.0, 2.8, 0.3).0;
    let (c, n) = gown.on(-72.0, -0.7, 0.28);
    let r = cfg.pick(0.32, 0.48);
    let l = Local(c, basis(UP, n), 1.0);
    let mut o = vec![add(curve(&[hook, gown.on(-72.0, 1.7, 0.4).0, l.p(0.0, 0.0, 1.1)], &[r]), 0.06)];
    for s in [-1.0, 1.0] {
        // bowed handle above the pivot, short jaw below it
        o.push(add(l.tube(&[[0.0, 0.0, -0.9], [s * 0.75, 0.05, -0.1], [s * 0.7, 0.05, 0.75], [0.0, 0.0, 1.2]], &[r]), 0.05));
        o.push(add(l.cone([s * 0.12, 0.0, -0.9], [s * 0.2, 0.0, -2.0], 0.4, cfg.pick(0.3, 0.42)), 0.05));
    }
    o.push(add(l.sphere([0.0, 0.2, -0.9], 0.42), 0.03));
    if !cfg.fdm {
        o.push(sub(l.cone([0.0, 0.45, -1.4], [0.0, 0.45, -2.4], 0.12, 0.12), 0.02));
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = Vec::new();
    let palm = v(0.7, 0.7, 0.0);
    let under = v(-0.15, -1.0, 0.1);
    for (s, c, f, palm, thumb, pole) in [
        (-1.0, RAISED, POINT, palm, v(-0.7, 0.7, 0.0), v(-0.8, 0.2, -1.0)),
        (1.0, HOLDING, under, UP, v(1.0, 0.0, 0.0), v(1.0, 0.7, -0.5)),
    ] {
        let sh = t.p(s * 2.0, 0.1, 5.75);
        let (e, w) = two_bone(sh, c - f.unit() * 1.15, 3.6, 3.5, pole);
        o.extend(sleeved(cfg, sh, e, w, 0.84));
        o.push(add(Cone(w, c, 0.55, 0.52), 0.2));
        o.extend(hand(cfg, c, f, palm, thumb, 1.05, s < 0.0));
    }
    o
}

/// The lantern in her hand: the door stands open, inside is a bed with a pillow.
fn lamp(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    lantern(cfg, &mut o, LAMP, LAMP_R, LAMP_H, cfg.choose(7.0, 5.0));
    let d = DOOR.unit();
    let e = UP.cross(d);
    let m = M3([-e, d, UP]);
    let q = |x: f64, y: f64, z: f64| LAMP + e * x + d * y + UP * z;
    // a niche from the door to a little past the middle; the back half stays solid
    o.push(sub(Ellipsoid(q(0.0, 1.55, 0.0), v(1.05, 1.8, 1.4), m), 0.06));
    o.push(add(Cuboid(q(0.0, 0.85, -1.0), v(0.95, 0.75, 0.35), 0.15, m), 0.05));
    o.push(add(Ellipsoid(q(-0.5, 0.9, -0.55), v(0.36, 0.55, 0.32), m), 0.03));
    if !cfg.fdm {
        // edge of the turned-down blanket
        o.push(add(rod(q(0.05, 0.3, -0.62), q(0.05, 1.5, -0.62), 0.17), 0.04));
    }
    let frame: Vec<V3> = linspace(0.0, TAU, 33)
        .map(|a| {
            let (x, z) = (1.12 * a.cos(), 1.45 * a.sin());
            q(x, (belly(LAMP_R, LAMP_H, z).powi(2) - x * x).sqrt(), z)
        })
        .collect();
    o.push(add(Tube::new(&frame, &[cfg.pick(0.27, 0.42); 33], true), 0.04));
    // the door, hinged on the side toward her
    let hinge = q(-1.2, 1.85, 0.0);
    let along = (d * 0.92 - e * 0.35).unit();
    let half = cfg.pick(0.32, 0.5);
    let leaf = Local(hinge + along * 1.0, M3([along, UP.cross(along), UP]), 1.0);
    o.push(add(leaf.cuboid([0.0, 0.0, 0.0], [1.15, half, 1.35], 0.25), 0.05));
    for z in [-0.8, 0.8] {
        o.push(add(Cone(hinge + UP * (z - 0.3), hinge + UP * (z + 0.3), cfg.pick(0.4, 0.55), cfg.pick(0.4, 0.55)), 0.04));
    }
    o.push(add(leaf.sphere([0.8, -half, 0.0], cfg.pick(0.3, 0.42)), 0.03)); // knob
    if !cfg.fdm {
        for z in [-0.85, -0.3, 0.3, 0.85] {
            for y in [-half, half] {
                o.push(sub(leaf.cone([-0.7, y, z], [0.85, y, z], 0.09, 0.09), 0.03));
            }
        }
    }
    // bail
    let top = LAMP_H + 0.25;
    let bail = [q(-1.0, 0.0, top), q(-0.95, 0.0, top + 0.9), q(0.0, 0.0, top + 1.55), q(0.95, 0.0, top + 0.9), q(1.0, 0.0, top)];
    o.push(add(curve(&bail, &[cfg.pick(0.36, 0.5)]), 0.08));
    o
}

/// The firefly: on the fingertip, looking at her, the wing cases raised.
fn firefly(cfg: &Cfg) -> Vec<Op> {
    let l = Local(fingertip() + UP * 0.1, rot(0.0, 0.0, 135.0), 1.05);
    let mut o = vec![
        add(l.cone([0.0, 0.0, -0.3], [0.0, -0.05, 0.8], 0.42, 0.4), 0.12),
        add(l.ell([0.0, -0.25, 0.9], [0.62, 0.62, 0.5]), 0.12),
        add(l.sphere([0.0, -0.95, 0.95], 0.46), 0.08),
        // the lamp hangs behind it
        add(l.ell_r([0.0, 0.95, 0.75], [0.72, 1.15, 0.66], rot(-14.0, 0.0, 0.0)), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.34, -1.15, 1.08], cfg.pick(0.26, 0.36)), 0.03));
        o.push(add(l.tube(&[[s * 0.2, -1.05, 1.25], [s * 0.45, -1.3, 1.85], [s * 0.85, -1.25, 2.1]], &[cfg.pick(0.28, 0.45)]), 0.06));
        o.push(add(l.ell_r([s * 0.72, 0.6, 1.45], [0.5, 1.15, cfg.pick(0.32, 0.46)], rot(22.0, s * -28.0, s * -24.0)), 0.08));
        // feet round the finger
        for y in cfg.choose(vec![-0.4, 0.25], vec![]) {
            o.push(add(l.tube(&[[s * 0.4, y, 0.75], [s * 0.72, y, 0.5], [s * 0.42, 0.6 * y, -0.05]], &[0.28]), 0.05));
        }
    }
    if !cfg.fdm {
        for (y, r) in [(0.75, 0.72), (1.2, 0.68), (1.62, 0.52)] {
            o.push(sub(hoop(l.p(0.0, y, 0.7 + 0.25 * (y - 0.95)), l.dir(0.0, 1.0, 0.25), r * 1.05, 0.08), 0.03));
        }
    }
    o
}

/// Tinted spectacles in the frame of the head.
fn spectacles(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let wire = cfg.pick(0.28, 0.42);
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let c = l.p(s * 0.88, -2.0, 0.05);
        let n = l.dir(s * 0.28, -1.0, 0.0);
        o.push(add(Disc(c - n * 0.6, c + n * 0.3, 0.76, 0.1), 0.03));
        o.push(add(hoop(c + n * 0.26, n, 0.76, wire), 0.03));
        if !cfg.fdm {
            // glint on the glass
            let (x, z) = (n.cross(UP).unit(), UP);
            for (k, r) in [(-0.16, 0.3), (0.14, 0.18)] {
                let m = c + n * 0.31 + (x - z) * k;
                o.push(sub(rod(m - (x + z) * r, m + (x + z) * r, 0.1), 0.02));
            }
        }
        o.push(add(l.tube(&[[s * 1.55, -1.75, 0.1], [s * 1.95, -0.95, 0.15], [s * 2.05, 0.1, 0.3]], &[wire]), 0.05));
    }
    o.push(add(l.tube(&[[-0.3, -2.25, 0.2], [0.0, -2.4, 0.32], [0.3, -2.25, 0.2]], &[wire]), 0.05));
    o
}

/// Face, pointed ears, hair swept up into a bun that holds her glue brush, scraps of paper stuck all over it.
fn head(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let l = head_frame();
    let mut o = vec![add(Cone(t.p(0.0, 0.0, 6.6), l.p(0.0, 0.2, -0.8), 1.15, 1.1), 0.3)];
    o.extend(face(cfg, &l, Mouth::Purse, (0.0, 0.0), (0.7, 0.55), 0.0));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.12, -1.4, -0.85], [0.68, 0.6, 0.6]), 0.2)); // round cheeks
        o.push(add(l.cone([s * 2.0, 0.25, 0.15], [s * 2.65, 0.65, 1.1], 0.42, cfg.pick(0.28, 0.42)), 0.12));
        // brows high above the glasses
        o.push(add(l.tube(&[[s * 0.35, -2.0, 1.0], [s * 0.85, -1.9, 1.22], [s * 1.4, -1.55, 1.02]], &[cfg.pick(0.27, 0.4)]), 0.06));
    }
    o.extend(spectacles(cfg, &l));
    // hair
    o.push(add(l.ell([0.0, 0.5, 0.35], [2.08, 2.1, 2.15]), 0.12));
    let bun = v(0.0, 1.0, 3.2);
    let c0 = v(0.0, 0.35, 0.3);
    let n = cfg.choose(16, 10);
    for a in round(n, PI / n as f64) {
        let (sn, cs) = a.sin_cos();
        // hairline: high over the forehead, behind the ears, low at the nape
        let front = (1.0 + cs) / 2.0;
        let start = v(1.95 * sn, 0.25 - 1.75 * cs, -1.35 + 2.95 * smoothstep(0.0, 0.85, front));
        let end = bun + v(0.55 * sn, -0.5 * cs, -0.75);
        let bulge = |k: f64, r: f64| (c0 + ((start - c0).unit() * (1.0 - k) + (end - c0).unit() * k).unit() * r).0;
        o.extend(lock(cfg, &l, &[start.0, bulge(0.35, 2.4), bulge(0.7, 2.5), end.0], [cs, sn, 0.0], 0.42, 3, (0.33, 0.28), 0.06));
    }
    o.push(add(l.sphere(bun.0, 1.15), 0.12));
    for (i, a0) in round(cfg.choose(3, 2), 0.4).enumerate() {
        // rolls of the bun, wound upward
        let turn: Vec<[f64; 3]> = linspace(0.0, 1.0, 12)
            .map(|k| {
                let (a, h) = (a0 + 3.6 * k, -0.85 + 1.85 * k + 0.05 * i as f64);
                let r = 1.18 * (1.0 - (h / 1.3_f64).powi(2)).max(0.05).sqrt();
                [r * a.sin(), 1.0 - r * a.cos(), 3.2 + h]
            })
            .collect();
        o.push(add(l.tube(&turn, &[0.42, 0.45, cfg.pick(0.32, 0.45)]), 0.06));
    }
    for s in [-1.0, 1.0] {
        // curls that have come loose at the temples and the nape
        o.extend(lock(cfg, &l, &[[s * 1.7, -0.95, 1.0], [s * 2.15, -1.05, 0.0], [s * 1.8, -1.2, -0.9], [s * 2.1, -1.0, -1.7]], [0.0, 1.0, 0.0], 0.16, 2, (0.32, 0.27), 0.08));
        o.push(add(l.tube(&[[s * 0.7, 1.95, -1.0], [s * 1.0, 2.35, -1.7], [s * 0.6, 2.2, -2.3]], &[0.36, cfg.pick(0.3, 0.45)]), 0.1));
    }
    // glue brush through the bun
    let (a, b) = (v(-2.3, 1.55, 2.6), v(2.0, 0.6, 3.75));
    let d = (b - a).unit();
    let p = |k: f64| (b + d * k).0;
    let r = cfg.r_haft(0.42);
    o.push(add(l.cone(a.0, b.0, r, r), 0.04));
    o.push(add(Disc(l.p(p(-0.2)[0], p(-0.2)[1], p(-0.2)[2]), l.p(p(0.7)[0], p(0.7)[1], p(0.7)[2]), 0.62, 0.1), 0.03));
    o.push(add(l.cone(p(0.7), p(1.5), 0.56, 0.72), 0.04));
    o.push(add(l.cone(p(1.6), p(2.35), 0.66, cfg.pick(0.32, 0.45)), 0.08));
    if !cfg.fdm {
        // bristles
        let m = basis(d, UP);
        for g in round(7, 0.0) {
            let k = m.0[0] * g.cos() + m.0[1] * g.sin();
            o.push(sub(l.cone((b + d * 0.85 + k * 0.63).0, (b + d * 1.7 + k * 0.76).0, 0.09, 0.09), 0.02));
        }
    }
    // scraps of paper: direction from the middle of the head, turn, half size
    let t = cfg.pick(0.31, 0.46);
    for (i, (x, y, z, w)) in [(-1.0, -0.9, 1.5, 0.62), (0.95, -0.75, 1.65, 0.55), (-1.6, 0.6, 1.0, 0.66), (1.55, 0.9, 0.8, 0.6), (0.3, 1.9, 0.6, 0.7), (-0.8, 1.6, -0.3, 0.55)].into_iter().enumerate() {
        let n = v(x, y, z).unit();
        let m = basis(n + v(0.0, 0.25, 0.15 * (i as f64).sin()), v((2.1 * i as f64).sin(), (2.1 * i as f64).cos(), 0.2));
        let c = c0 + n * 2.68;
        o.push(add(l.ell_r(c.0, [0.5, 0.5, 0.45], M3::ID), 0.1)); // root in the hair
        o.push(add(Cuboid(l.p(c[0], c[1], c[2]) + l.r * n * 0.1, v(w * 1.25, w, t), 0.18, l.r * m), 0.05));
    }
    // and one curled strip
    o.push(add(l.tube(&[[-0.5, 0.2, 4.1], [-0.95, 0.1, 4.75], [-1.5, 0.35, 4.6], [-1.35, 0.55, 4.0]], &[cfg.pick(0.34, 0.48)]), 0.08));
    o
}

/// Stack of paper with the frog on it, looking straight up at the firefly.
fn stack(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let turns = cfg.choose(vec![14.0, 9.0, 17.0, 11.0, 20.0], vec![14.0, 9.0, 18.0]);
    let half = 1.5 / turns.len() as f64;
    let c = |z: f64| at(STACK.0, STACK.1, z);
    o.push(add(Cuboid(c(1.55), v(1.75, 1.35, 1.6), 0.1, rot(0.0, 0.0, 14.0)), 0.0));
    for (i, a) in turns.iter().enumerate() {
        let k = i as f64;
        let shift = v(0.12 * (2.3 * k).sin(), 0.12 * (1.7 * k).cos(), 0.0);
        o.push(add(Cuboid(c(0.35 + half * (2.0 * k + 1.0)) + shift, v(2.0, 1.6, half * 0.9), 0.08, rot(0.0, 0.0, *a)), 0.0));
    }
    // corner of the top sheet, curling up
    o.push(add(Ellipsoid(c(3.35) + rot(0.0, 0.0, 20.0) * v(1.6, 1.25, 0.0), v(0.55, 0.5, cfg.fdm_min(0.36, 0.5)), rot(12.0, -20.0, 20.0)), 0.12));
    let l = Local(c(3.3), rot(0.0, 0.0, 10.0), 1.0);
    o.extend([
        add(l.ell_r([0.0, 0.3, 0.95], [1.1, 1.3, 0.85], rot(-30.0, 0.0, 0.0)), 0.1),
        add(l.ell_r([0.0, -0.6, 1.75], [0.98, 0.85, 0.62], rot(-42.0, 0.0, 0.0)), 0.25),
        add(l.ell([0.0, -0.8, 1.15], [0.65, 0.5, 0.6]), 0.2), // throat
        // the tip of the tongue is out already
        add(l.tube(&[[0.0, -1.0, 2.1], [0.0, -1.45, 2.55], [0.0, -1.35, 3.0]], &[cfg.pick(0.34, 0.48)]), 0.06),
    ]);
    if !cfg.fdm {
        let smile = [[-0.85, -0.5, 2.1], [-0.6, -1.15, 1.95], [0.0, -1.42, 1.9], [0.6, -1.15, 1.95], [0.85, -0.5, 2.1]];
        o.push(sub(l.tube(&smile, &[0.1]), 0.03));
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.62, -0.25, 2.3], 0.45), 0.08));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.68, -0.5, 2.68], 0.16), 0.02)); // pupil
        }
        o.push(add(l.tube(&[[s * 0.75, -0.45, 1.2], [s * 1.12, -0.75, 0.7], [s * 0.95, -1.05, 0.1]], &[0.42, 0.34, cfg.pick(0.32, 0.45)]), 0.1));
        o.push(add(l.ell([s * 0.98, -1.2, 0.08], [0.45, 0.4, cfg.pick(0.27, 0.4)]), 0.08));
        o.push(add(l.ell_r([s * 1.1, 0.75, 0.55], [0.48, 0.95, 0.55], rot(0.0, 0.0, s * 14.0)), 0.1));
        o.push(add(l.ell([s * 1.35, 0.0, 0.1], [0.42, 0.75, cfg.pick(0.28, 0.4)]), 0.08));
    }
    o
}

/// Crooked pole with three lanterns on a string, the lowest standing on the lid of the glue pot.
fn string(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let hook = at(POT.0, POT.1, 15.4);
    let foot = at(5.6, 7.3, -0.3);
    let pole = [foot, at(5.9, 7.5, 5.0), at(5.4, 7.2, 10.5), at(5.7, 6.7, 15.0), at(6.9, 5.0, 17.3), at(8.0, 3.1, 16.8), hook];
    o.push(add(curve(&pole, &[0.95, 0.75, 0.7, 0.66, 0.6, 0.55, 0.5]), 0.1));
    o.push(add(Cone(foot, foot + UP * 1.2, 1.5, 0.8), 0.4));
    // a side shoot with a leaf, and a knot in the wood
    o.push(add(curve(&[at(5.4, 7.2, 10.5), at(4.7, 7.8, 11.6), at(4.6, 8.0, 12.6)], &[0.5, cfg.pick(0.34, 0.48)]), 0.12));
    o.push(add(Ellipsoid(at(4.5, 7.8, 13.1), v(0.62, cfg.pick(0.34, 0.48), 1.0), rot(20.0, -15.0, 25.0)), 0.1));
    o.push(add(Ellipsoid(at(5.5, 6.55, 6.3), v(0.6, 0.45, 0.8), M3::ID), 0.25));
    // pot of glue
    let p = |z: f64| at(POT.0, POT.1, z);
    o.push(add(Disc(p(-0.3), p(2.5), 1.65, 0.3), 0.03));
    o.push(add(hoop(p(2.1), UP, 1.62, cfg.pick(0.3, 0.42)), 0.05));
    o.push(add(Disc(p(2.2), p(2.95), 1.4, 0.15), 0.04));
    for (a, z, r) in [(-1.9_f64, 0.9, 0.36), (-1.45, 1.35, 0.32), (-2.7, 1.2, 0.34)] {
        // drips
        let d = v(a.cos(), a.sin(), 0.0) * 1.66;
        let r = cfg.pick(r, 0.45);
        o.push(add(Cone(p(2.3) + d, p(z) + d, r * 0.9, r), 0.06));
    }
    // the string, then the lanterns on it
    let r = cfg.r_haft(0.42);
    o.push(add(rod(p(3.0), hook, r), 0.05));
    lantern(cfg, &mut o, p(4.6), 1.5, 1.35, cfg.choose(4.0, 3.0));
    lantern(cfg, &mut o, p(8.7), 1.25, 1.6, cfg.choose(5.0, 4.0));
    lantern(cfg, &mut o, p(12.75), 1.55, 1.25, cfg.choose(4.0, 3.0));
    for z in [6.5, 10.85, 14.45] {
        o.push(add(Sphere(p(z), cfg.pick(0.6, 0.68)), 0.06)); // knots
    }
    o
}

/// Basket of rolled paper and split cane.
fn basket(cfg: &Cfg) -> Vec<Op> {
    let c = |z: f64| at(BASKET.0, BASKET.1, z);
    let (r, h) = (1.9, 3.9);
    let deep = cfg.pick(0.1, 0.08);
    let mid = c(0.0);
    // uprights, and the height of one row of the weave
    let (n, row) = cfg.choose((9.0, 0.55), (6.0, 0.8));
    let weave = move |p: V3| {
        let q = p - mid;
        let (a, z) = (q[1].atan2(q[0]), q[2]);
        let over = (n * a).sin() * (PI * z / row).sin();
        smax((q[0].hypot(q[1]) - r - 0.08 * z - deep * over) * 0.85, (z - h).max(-0.4 - z), 0.12)
    };
    let e = r + 0.6;
    let mut o = vec![add(Func(weave, c(-0.5) - v(e, e, 0.0), c(h + 0.1) + v(e, e, 0.0)), 0.03)];
    o.push(add(hoop(c(h), UP, r + 0.2, cfg.pick(0.36, 0.48)), 0.06));
    o.push(sub(Disc(c(h - 0.5), c(h + 1.0), r - 0.25, 0.1), 0.04));
    for (x, y, lean, z, r) in [(-0.75, -0.55, v(-0.12, -0.1, 1.0), 7.6, 0.72), (0.7, -0.6, v(0.12, -0.05, 1.0), 6.6, 0.66), (0.05, 0.75, v(0.02, 0.1, 1.0), 8.4, 0.75)] {
        let foot = c(h - 1.0) + v(x, y, 0.0);
        let d = lean.unit();
        let top = foot + d * (z - h + 1.0);
        o.push(add(Disc(foot, top, r, 0.12), 0.05));
        if !cfg.fdm {
            // the paper is wound: a spiral in the end, a seam down the side
            let m = basis(d, v(0.0, -1.0, 0.0));
            let turn: Vec<V3> = linspace(0.0, 1.0, 14).map(|k| { let (s, c) = (k * 2.0 * TAU).sin_cos(); top + (m.0[0] * s + m.0[1] * c) * (0.1 + 0.42 * k) }).collect();
            o.push(sub(Tube::new(&turn, &[0.09; 14], true), 0.02));
            o.push(sub(rod(foot + m.0[1] * r, top + m.0[1] * r, 0.09), 0.03));
        }
    }
    // split cane, bowed
    let k = cfg.r_haft(0.4);
    o.push(add(curve(&[c(h - 1.0) + v(-0.9, 0.7, 0.0), c(6.5) + v(-1.3, 1.1, 0.0), c(8.6) + v(-1.0, 1.6, 0.0)], &[k]), 0.05));
    o.push(add(curve(&[c(h - 1.0) + v(1.0, 0.6, 0.0), c(6.2) + v(1.5, 0.9, 0.0), c(7.8) + v(1.5, 1.6, 0.0)], &[k]), 0.05));
    o
}

/// Planks of the market platform, nails, and what has fallen on them.
fn planks(cfg: &Cfg) -> Vec<Op> {
    let r = base_dims(DIAM).2;
    let gap = cfg.pick(0.16, 0.24);
    const W: f64 = 2.9;
    let joint = |row: f64| 5.5 * (2.4 * row + 0.8).sin();
    let mut o = vec![ground(r, 1.0, move |x, y| {
        let row = ((y + 0.7) / W).floor();
        let across = W / 2.0 - (y + 0.7 - (row + 0.5) * W).abs();
        let edge = across.min((x - joint(row)).abs());
        let grain = 0.05 * (5.5 * y + 0.6 * (0.5 * x + 2.0 * row).sin()).sin();
        0.12 + (0.3 + 0.06 * (3.1 * row).sin() + grain) * smoothstep(0.5 * gap, 1.8 * gap, edge)
    })];
    if !cfg.fdm {
        for row in -4..4 {
            let k = row as f64;
            for (dx, dy) in [(-0.55, 0.7), (-0.55, W - 0.7), (0.55, 0.7), (0.55, W - 0.7)] {
                let (x, y) = (joint(k) + dx, k * W - 0.7 + dy);
                if x.hypot(y) < r - 1.2 {
                    o.push(add(Ellipsoid(at(x, y, 0.42), v(0.26, 0.26, 0.16), M3::ID), 0.02));
                }
            }
        }
    }
    let t = cfg.pick(0.3, 0.42);
    for (x, y, a, w) in [(-2.6, -8.7, 25.0, 0.85), (1.7, -7.6, -40.0, 0.7), (6.2, -7.1, 12.0, 0.9), (8.8, -2.4, 65.0, 0.75), (-9.4, 0.6, -20.0, 0.75), (0.2, 8.6, 50.0, 0.85)] {
        o.push(add(Cuboid(at(x, y, 0.55), v(w, 0.62 * w, t), 0.12, rot(5.0, -6.0, a)), 0.06));
    }
    // a curled offcut of cane
    let c = at(3.6, -8.9, 0.65);
    let coil: Vec<V3> = linspace(0.0, 1.0, 16).map(|k| c + v((5.5 * k).cos(), (5.5 * k).sin(), 0.0) * (1.15 - 0.5 * k)).collect();
    o.push(add(Tube::new(&coil, &[cfg.pick(0.34, 0.48); 16], true), 0.06));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = planks(cfg);
    ops.extend(basket(cfg));
    ops.extend(string(cfg));
    ops.extend(stack(cfg));
    ops.extend(clothes(cfg));
    ops.extend(snips(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    ops.extend(lamp(cfg));
    ops.extend(firefly(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.115), DIAM)?.into())
}
