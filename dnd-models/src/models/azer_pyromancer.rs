//! Azer Pyromancer (#1045), Medium, 25 mm base: a squat fire-dwarf of living bronze calling a serpent of flame out of a
//! lava vent. The serpent climbs behind its back, arches over its head and rears above the raised open hand.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{basis, interp, linspace, v, M3, UP, V3};
use crate::kits::bandit;
use crate::kits::common::largest;
use crate::kits::dwarf::{dwarf, dwarf_face_ops, wide_belt};
use crate::kits::figure::open_hand_least;
use crate::kits::monster::num::{arclen, gradient, interp3};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::prims::Skirt;
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const CROWN: f64 = 23.0;
const STEP: f64 = 2.1; // height of the column under the right boot
const VENT_X: f64 = -4.9;
const VENT_Y: f64 = 6.2;

/// The calling pose: right boot up on a basalt column, the staff hand low, the open hand raised over the head.
fn pose_for(hh: f64) -> Pose {
    let za = hh + 1.3;
    let mut p = Pose {
        pelvis: v(0.3, 0.6, 0.0),
        pelvis_rot: v(-3.0, 2.0, -8.0),
        chest_rot: v(-6.0, -3.0, -4.0),
        head_rot: v(-7.0, 2.0, -12.0),
        ankle: Sides(v(-3.0, -3.0, za + STEP), v(3.2, 1.3, za)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.55, -0.85, 0.0)),
        knee_pole: Sides(v(-0.5, -1.0, 0.1), v(0.45, -1.0, 0.0)),
        hand: Sides(v(-8.0, -4.4, hh + 20.6), v(7.6, -4.0, hh + 13.6)),
        elbow_pole: Sides(v(-0.8, 0.5, -0.7), v(0.8, 0.5, -0.7)),
        ..dwarf()
    };
    let j0 = p.solve();
    p.pelvis = v(0.3, 0.6, hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    p
}

/// A flame: a spline tube, swelling a third of the way up and drawn out to a point.
fn tongue(cfg: &Cfg, f: &mut Field, pts: &[V3], r: f64, k: f64, tip: Option<f64>) {
    let q = spline(pts, 5);
    let tip = tip.unwrap_or_else(|| cfg.pick(0.34, 0.6));
    let rs: Vec<f64> = linspace(0.0, 1.0, q.len())
        .map(|t| interp(t, &[0.0, 0.3, 0.7, 1.0], &[r * 0.85, r, r * 0.58, tip]).max(tip))
        .collect();
    f.add(Tube::new(&q, &rs, false), k);
}

/// Rows of flames rooted all over the scalp, swept up and back.
fn flame_hair(cfg: &Cfg, f: &mut Field, js: &Joints, rh: M3, hs: f64, rng: &mut Rng) {
    f.add(Ellipsoid(js.on_head(v(0.0, 0.45, 0.75)), v(1.95, 2.0, 1.85) * hs, rh), 0.3);
    let rows = cfg.choose(
        vec![v(-0.75, 5.0, 3.6), v(0.35, 7.0, 4.2), v(1.4, 7.0, 3.6), v(2.0, 6.0, 2.6)],
        vec![v(-0.6, 4.0, 3.4), v(0.8, 5.0, 4.0), v(1.9, 5.0, 2.8)],
    );
    for row in rows {
        let (y, n, ln) = (row[0], row[1], row[2]);
        for i in 0..n as usize {
            let a = (-78.0 + 156.0 * (i as f64 + 0.5 * rng.uniform(-0.3, 0.3)) / (n - 1.0)).to_radians();
            let low = (y - 1.2).max(0.0);
            let u = v(1.75 * a.sin(), y, 0.75 - 0.9 * low + 1.65 * a.cos());
            let o = v(a.sin(), 0.5 + 0.45 * y, 1.15 * a.cos() + 0.35 - 0.3 * low).unit();
            let len = ln * (1.0 - 0.22 * a.sin().abs()) * rng.uniform(0.85, 1.15);
            let w = rng.choice(&[-1.0, 1.0]) * rng.uniform(0.3, 0.55);
            let sd = v(a.cos(), 0.0, -a.sin());
            let sweep = v(0.0, 0.55, 0.6);
            tongue(
                cfg,
                f,
                &[
                    js.on_head(u - o * 0.35),
                    js.on_head(u + o * len * 0.3 + sd * w),
                    js.on_head(u + o * len * 0.5 + sweep * len * 0.22 - sd * w * 0.5),
                    js.on_head(u + o * len * 0.55 + sweep * len * 0.55 + sd * w * 0.4),
                ],
                cfg.pick(0.66, 0.8) * hs,
                0.1,
                None,
            );
        }
    }
}

/// Two layers of flame tongues hanging from the jaw, their tips curling away from the chest, and moustaches.
fn flame_beard(cfg: &Cfg, f: &mut Field, js: &Joints, rh: M3, hs: f64, rng: &mut Rng) {
    f.add(Ellipsoid(js.on_head(v(0.0, -1.45, -2.05)), v(1.75, 1.0, 0.95) * hs, rh), 0.3);
    f.add(Ellipsoid(js.on_head(v(0.0, -1.7, -3.3)), v(1.45, 0.85, 1.4) * hs, rh), 0.4);
    for (lay, n, ln, r) in [(0.0, cfg.pick(7.0, 5.0), 5.0, 0.62), (1.0, cfg.pick(6.0, 4.0), 3.4, 0.56)] {
        for i in 0..n as usize {
            let t = -1.0 + 2.0 * i as f64 / (n - 1.0);
            let u = v(
                1.65 * t,
                -1.35 - 0.75 * (1.0 - 0.85 * t * t).sqrt() - 0.28 * lay,
                -1.55 - 0.6 * (1.0 - t.abs()) + 0.15 * lay,
            );
            let len = ln * (1.0 - 0.42 * t.abs().powf(1.5)) * rng.uniform(0.92, 1.08);
            let w = 0.35 * (-1.0_f64).powi(i as i32);
            let c = 1.0 + 0.4 * lay;
            tongue(
                cfg,
                f,
                &[
                    js.on_head(u),
                    js.on_head(u + v(0.3 * t + w, -0.35, -0.36 * len)),
                    js.on_head(u + v(0.15 * t - 0.6 * w, -0.45 * c, -0.75 * len)),
                    js.on_head(u + v(0.7 * t + 0.4 * w, -1.25 * c, -0.98 * len)),
                ],
                cfg.pick(r, r + 0.16) * hs,
                cfg.pick(0.08, 0.14),
                None,
            );
        }
    }
    for sx in [-1.0, 1.0] {
        // moustaches, tips up
        tongue(
            cfg,
            f,
            &[
                js.on_head(v(sx * 0.15, -2.55, -1.32)),
                js.on_head(v(sx * 0.95, -2.6, -1.6)),
                js.on_head(v(sx * 1.9, -2.3, -1.5)),
                js.on_head(v(sx * 2.55, -2.1, -0.75)),
            ],
            cfg.pick(0.4, 0.5) * hs,
            0.06,
            None,
        );
    }
}

/// The serpent of flame, from the vent, up behind the back, over the head and down to face forward at target.
fn serpent(cfg: &Cfg, f: &mut Field, hh: f64, target: V3, rng: &mut Rng) {
    let pts = vec![
        v(VENT_X, VENT_Y, hh - 0.3),
        v(-6.0, 6.2, hh + 3.4),
        v(-4.7, 7.1, hh + 8.0),
        v(-0.2, 7.7, hh + 12.5),
        v(3.9, 6.8, hh + 18.5),
        v(4.2, 4.2, hh + 25.0),
        v(0.4, 1.4, hh + 29.6),
        v(-4.6, -0.9, hh + 30.2),
        target,
    ];
    let q = spline(&pts, 14);
    let r: Vec<f64> = linspace(0.0, 1.0, q.len())
        .map(|t| interp(t, &[0.0, 0.12, 0.45, 0.8, 0.95, 1.0], &[2.1, 1.55, 1.45, 1.2, 1.0, 1.05]))
        .collect();
    f.add(Tube::new(&q, &r, false), 0.35);
    let tan: Vec<V3> = gradient(&q).iter().map(|t| t.unit()).collect();
    // the back of the serpent is the outside of the arch
    let ctr = v(-1.0, 0.0, hh + 15.0);
    let back: Vec<V3> = q
        .iter()
        .zip(&tan)
        .map(|(&p, &tg)| {
            let b = p - ctr;
            (b - tg * b.dot(tg)).unit()
        })
        .collect();
    let seg = arclen(&q);
    let end = seg[seg.len() - 1];
    let at = |s: f64, a: &[V3]| interp3(s, &seg, a);
    let rad = |s: f64| interp(s, &seg, &r);
    let mut s = 2.6;
    while s < end - 1.0 {
        // belly bands
        let (c, a, b, rr) = (at(s, &q), at(s, &tan).unit(), at(s, &back).unit(), rad(s));
        let sd = a.cross(b);
        let arc: Vec<V3> = linspace(-1.15, 1.15, 11)
            .map(|x| c + (-b * x.cos() + sd * x.sin()) * rr * 0.99)
            .collect();
        f.add(Tube::new(&arc, &vec![cfg.pick(0.24, 0.36); 11], false), 0.06);
        s += cfg.pick(0.95, 1.5);
    }
    let (mut s, mut i) = (2.0, 0usize);
    while s < end - 0.6 {
        // crest: a tall row down the middle, short ones each side
        let (c, a, b, rr) = (at(s, &q), at(s, &tan).unit(), at(s, &back).unit(), rad(s));
        let sd = a.cross(b);
        for (o, h) in [(0.0, 2.7), (0.85, 1.7), (-0.85, 1.7)] {
            if o != 0.0 && i % 2 == 1 {
                continue;
            }
            let d = (b + sd * o).unit();
            let mut h_ = h * rng.uniform(0.85, 1.15);
            let p = c + d * rr * 0.8;
            // stay inside the rim, not clipped by it
            let reach = |hh_: f64| {
                let e = p + d * hh_ * 0.85 - a * hh_ * 0.95;
                e[0].hypot(e[1])
            };
            while h_ > 0.6 && reach(h_) > 10.3 {
                h_ *= 0.85;
            }
            let w = sd * 0.35 * (-1.0_f64).powi(i as i32);
            tongue(
                cfg,
                f,
                &[
                    p,
                    p + d * h_ * 0.4 - a * h_ * 0.12 + w,
                    p + d * h_ * 0.7 - a * h_ * 0.5 - w * 0.4,
                    p + d * h_ * 0.85 - a * h_ * 0.95,
                ],
                cfg.pick(0.58, 0.72),
                0.15,
                None,
            );
        }
        s += cfg.pick(1.35, 1.7);
        i += 1;
    }
    // head, looking along the figure's front and a little down
    let fw = v(-0.28, -1.0, -0.38).unit();
    let sd = fw.cross(UP).unit();
    let u = sd.cross(fw);
    let mm = M3([sd, fw, u]);
    let c = q[q.len() - 1];
    let ll = |x: f64, y: f64, z: f64| c + mm * v(x, y, z);
    f.add(Ellipsoid(ll(0.0, 0.6, 0.15), v(1.6, 1.75, 1.25), mm), 0.3);
    f.add(Ellipsoid(ll(0.0, 2.3, 0.35), v(1.05, 1.75, 0.62), mm), 0.3); // upper jaw
    f.add(Ellipsoid(ll(0.0, 3.55, 0.45), v(0.75, 0.6, 0.55), mm), 0.2);
    let jd = v(0.0, 1.0, -0.62).unit();
    let mj = mm * M3([v(1.0, 0.0, 0.0), jd, v(1.0, 0.0, 0.0).cross(jd)]);
    f.add(Ellipsoid(ll(0.0, 0.9, -0.7) + mj * v(0.0, 0.95, 0.0), v(0.92, 1.75, cfg.pick(0.45, 0.55)), mj), 0.2);
    tongue(
        cfg,
        f,
        &[ll(0.0, 1.0, -0.45), ll(0.0, 2.1, -0.65), ll(0.1, 3.1, -0.6), ll(0.0, 3.9, -0.1)],
        cfg.pick(0.36, 0.5),
        0.05,
        None,
    );
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(ll(sx * 0.95, 1.35, 0.95), v(0.45, 0.85, 0.32), mm), 0.12); // brow
        f.sub(Sphere(ll(sx * 1.25, 1.65, 0.6), 0.3), 0.05);
        f.add(Sphere(ll(sx * 1.05, 1.6, 0.6), 0.3), 0.02);
        f.sub(Sphere(ll(sx * 0.36, 4.05, 0.7), 0.16), 0.05);
        // fangs
        f.add(Cone(ll(sx * 0.5, 3.35, 0.15), ll(sx * 0.5, 3.45, -0.75), cfg.pick(0.27, 0.42), cfg.pick(0.13, 0.36)), 0.05);
        f.add(Cone(ll(sx * 0.5, 2.35, -1.45), ll(sx * 0.52, 2.65, -0.85), cfg.pick(0.24, 0.4), cfg.pick(0.13, 0.36)), 0.05);
        // horns and frills of flame
        for (a, b, ln, r_) in [(0.75, 0.95, 3.3, 0.55), (1.25, 0.2, 2.5, 0.5), (1.2, -0.45, 1.9, 0.46)] {
            let p = ll(sx * a, 0.1, b);
            tongue(
                cfg,
                f,
                &[
                    p,
                    p + mm * v(sx * 0.5, -0.35 * ln, 0.18 * ln + 0.2 * b),
                    p + mm * v(sx * 0.8, -0.7 * ln, 0.2 * ln + 0.3 * b),
                    p + mm * v(sx * 0.75, -0.95 * ln, 0.45 * ln),
                ],
                cfg.pick(r_, r_ + 0.1),
                0.12,
                None,
            );
        }
    }
}

/// Staff through the hand with a fire basket on top.
fn staff(cfg: &Cfg, f: &mut Field, hand: V3, ax: V3, g: f64, rng: &mut Rng) {
    let rh = cfg.pick(0.5, 0.62);
    let foot = hand + ax * ((g - hand[2]) / ax[2]);
    let top = hand + ax * 7.2;
    let m = basis(ax, v(0.0, -1.0, 0.0));
    f.add(Cone(foot, top, rh, rh), 0.0);
    f.add(Cone(foot, foot + ax * 1.0, rh + 0.28, rh + 0.12), 0.06);
    for d in [2.4, 3.0, -2.2, -2.8, 6.4] {
        f.add(Ring(hand + ax * d, ax.unit(), rh + 0.02, cfg.pick(0.26, 0.34)), 0.05);
    }
    if !cfg.fdm {
        // spiral groove below the hand
        let n = 70;
        let (l0, l1) = (3.4, (hand - foot).len() - 1.4);
        let q: Vec<V3> = (0..=n)
            .map(|i| {
                let fi = i as f64;
                hand - ax * (l0 + (l1 - l0) * fi / n as f64)
                    + (m.0[0] * (fi * 0.42).cos() + m.0[1] * (fi * 0.42).sin()) * rh
            })
            .collect();
        f.sub(Tube::new(&q, &vec![0.11; q.len()], false), 0.04);
    }
    f.add(Ellipsoid(top + ax * 0.45, v(1.15, 1.15, 0.6), m), 0.15); // pan
    let c = top + ax * 1.9;
    f.add(Ellipsoid(c, v(1.1, 1.1, 1.2), m), 0.1); // coals
    for _ in 0..cfg.pick(20.0, 9.0) as usize {
        let d = (rng.normal3(0.0, 1.0) + v(0.0, 0.0, 0.4)).unit();
        let r = rng.uniform(0.32, 0.5);
        f.add(Sphere(c + d * 1.0, r), 0.05);
    }
    for i in 0..6 {
        // bars of the basket, tips turned out
        let a = 2.0 * PI * i as f64 / 6.0;
        let o = m.0[0] * a.cos() + m.0[1] * a.sin();
        let q = spline(
            &[
                top + ax * 0.3 + o * 0.9,
                c - ax * 0.6 + o * 1.6,
                c + ax * 0.7 + o * 1.75,
                c + ax * 1.7 + o * 1.75,
                c + ax * 2.15 + o * 2.3,
            ],
            4,
        );
        f.add(Tube::new(&q, &vec![cfg.pick(0.35, 0.57); q.len()], false), 0.04);
    }
    for (h, r) in [(-0.55, 1.62), (0.95, 1.8)] {
        f.add(Ring(c + ax * h, ax.unit(), r, cfg.pick(0.35, 0.56)), 0.04);
    }
    for i in 0..6 {
        // fire
        let a = 2.0 * PI * i as f64 / 5.0 + 0.3;
        let o = (m.0[0] * a.cos() + m.0[1] * a.sin()) * if i < 5 { 0.85 } else { 0.0 };
        let h = [3.6, 2.8, 3.9, 3.0, 3.3, 4.9][i];
        let w = v(-o[1], o[0], 0.0) * 0.5;
        let p = c + o + ax * 0.6;
        tongue(
            cfg,
            f,
            &[
                p,
                p + UP * h * 0.35 + o * 0.25 + w,
                p + UP * h * 0.7 - o * 0.35 - w * 0.5,
                p + UP * h + v(0.1, 0.55, 0.0) + o * 0.1,
            ],
            cfg.pick(0.68, 0.78),
            0.15,
            None,
        );
    }
}

/// Nearest hexagon of the basalt grid: its row, column, centre and distance to its edge.
fn hex_cell(x: f64, y: f64) -> (f64, f64, f64, f64, f64) {
    const A: f64 = 3.0; // spacing of the columns
    let s3 = 3.0_f64.sqrt();
    let r0 = (y / (A * s3 / 2.0)).floor();
    let mut best: Option<(f64, f64, f64, f64, f64)> = None;
    for k in [0.0, 1.0] {
        let rr = r0 + k;
        let off = 0.5 * rr.rem_euclid(2.0);
        let cc = (x / A - off).round_ties_even();
        let (cx, cy) = ((cc + off) * A, rr * A * s3 / 2.0);
        let d2 = (x - cx).powi(2) + (y - cy).powi(2);
        match best {
            Some(b) if d2 >= b.0 => {}
            _ => best = Some((d2, rr, cc, cx, cy)),
        }
    }
    let (_, rr, cc, cx, cy) = best.unwrap_or((0.0, 0.0, 0.0, 0.0, 0.0));
    let (dx, dy) = ((x - cx).abs(), (y - cy).abs());
    (rr, cc, cx, cy, 0.5 * A - dx.max(0.5 * dx + dy * s3 / 2.0))
}

/// Six-sided columns of different heights; the low ones are flooded with lava whose skin has wrinkled.
fn basalt(cfg: &Cfg, hh: f64, rw: f64, seed: u64) -> impl Prim {
    let cfg = *cfg;
    let mut rng = Rng::new(seed);
    let hv = rng.uniforms(0.35, 1.25, 576);
    let lava: Vec<bool> = rng.uniforms(0.0, 1.0, 576).iter().map(|&x| x < 0.16).collect();
    let fun = move |p: V3| {
        let (rr, cc, cx, cy, e) = hex_cell(p[0], p[1]);
        let i = ((rr + 12.0) as i64).rem_euclid(24) as usize;
        let j = ((cc + 12.0) as i64).rem_euclid(24) as usize;
        let top = hv[i * 24 + j];
        let near = |x: f64, y: f64, d: f64| (cx - x).powi(2) + (cy - y).powi(2) < d * d;
        let left = near(3.7, 0.4, 2.6);
        let right = near(-3.4, -4.3, 2.5);
        let lv = (lava[i * 24 + j] || near(VENT_X, VENT_Y, 3.3)) && !left && !right;
        let top = if left { 0.0 } else { top };
        let top = if right { STEP } else { top };
        let r = ((p[0] - VENT_X).powi(2) + (p[1] - VENT_Y).powi(2)).sqrt();
        let skin = -0.1 + cfg.pick(0.13, 0.17) * (3.2 * r + 1.1 * (1.3 * p[0]).sin() + 0.9 * (1.7 * p[1]).sin()).sin();
        let col = top - 0.42 * (1.0 - e / cfg.pick(0.24, 0.32)).clamp(0.0, 1.0);
        let h = hh + if lv { skin } else { col };
        ((p[2] - h) * 0.7).max((p[0] * p[0] + p[1] * p[1]).sqrt() - rw)
    };
    Func(fun, v(-rw, -rw, hh - 0.7), v(rw, rw, hh + STEP + 0.5))
}

/// Collar of overlapping bronze plates, two rows, each plate with a raised rim and a rivet.
fn mantle(cfg: &Cfg, f: &mut Field, jt: &Joints) {
    let rc = jt.rc;
    let c = jt.chest + rc * v(0.0, 0.3, 1.4);
    let up = rc * UP;
    let rows: [(usize, f64, f64); 2] = [(cfg.pick(13.0, 11.0) as usize, -0.55, 4.0), (cfg.pick(11.0, 9.0) as usize, 0.75, 30.0)];
    for (row, &(n, z, el)) in rows.iter().enumerate() {
        for i in 0..n {
            let a = 2.0 * PI * (i as f64 + 0.5 * (row % 2) as f64) / n as f64;
            let d = rc * v(a.sin() * 1.25, -a.cos(), 0.0);
            let o = (d.unit() * el.to_radians().cos() + up * el.to_radians().sin()).unit();
            let Some(p) = f.surface_point(c + up * z, o, 9.0) else { continue };
            if (p - c).len() > 5.6 {
                continue; // a ray that ran out along an arm
            }
            let nr = (o + up * 0.45).unit();
            let dn = (-up + nr * up.dot(nr)).unit();
            let m = M3([dn.cross(nr), dn, nr]);
            let w = if row == 0 { 1.3 } else { 1.1 };
            f.add(Ellipsoid(p + nr * 0.15 + dn * 0.2, v(w, 1.55, cfg.pick(0.58, 0.9)), m), 0.05);
            let rim: Vec<V3> = linspace(-1.7, 1.7, 13)
                .map(|x| p + nr * 0.2 + dn * 0.2 + m * v(w * x.sin(), 1.5 * x.cos(), 0.0))
                .collect();
            f.add(Tube::new(&rim, &vec![cfg.pick(0.24, 0.36); 13], false), 0.04);
            if !cfg.fdm {
                f.add(Sphere(p + nr * 0.68 + dn * 0.75, 0.26), 0.03);
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1045;
    let (rr, hh, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(SEED);
    let p = pose_for(hh);
    let js = p.solve();
    let (hs, rp, rh) = (js.hs, js.rp, js.rh);
    let crown = js.crown[2] - hh;
    let ground = |sx: f64| if sx < 0.0 { hh + STEP } else { hh };
    let fwd_p = rp * v(0.0, -1.0, 0.0);
    let mut f = Field::new(
        v(-rr - 0.3, -rr - 0.3, hh - 0.7),
        v(rr + 0.3, rr + 0.3, hh + 35.5),
        cfg.vox(cfg.pick(0.13, 0.134)),
    );

    // body, boots, head
    let mut ops = pose::torso(&js, 0.6, 1.16);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::leg_ops(&js, sx, 1.12));
        ops.extend(bandit::arm_ops(&js, sx, 1.3, true));
        let (b, d) = bandit::boot_ops(cfg, &js, sx, ground(sx), 0.6, true, 0.3);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &js, false, false, 1.12, 0.3, true);
    ops.extend(hb);
    f.apply_ops(&ops);

    // robe split at the front over the raised knee
    let pel = js.pelvis;
    let (zt, zb) = (pel[2] + 1.0, hh + 2.5);
    let mut skirt = Skirt::new(v(pel[0], pel[1] + 0.1, 0.0), 3.05, 2.3, zt, zb, cfg.pick(0.9, 1.3));
    skirt.flare = 0.3;
    skirt.open = (0.3, 0.95);
    skirt.folds = (0.4, 10.0);
    skirt.hem_amp = 0.25;
    skirt.vent = 0.0;
    skirt.yaw = -8.0;
    f.add(skirt, 0.25);
    f.add(Ellipsoid(v(pel[0], pel[1] + 0.1, zt - 0.35), v(3.5, 2.8, 0.95), rp), 0.3); // waistband: closes the robe to the body
    det.extend(hd);
    det.extend(dwarf_face_ops(cfg, &js));
    f.apply_ops(&det);

    // front panel hanging from the belt, with the sigil
    let (z_top, z_bot) = (pel[2] + 0.7, pel[2] - 4.6);
    let fr = pel + fwd_p * 3.15;
    let lean = |z: f64| 0.2 * (pel[2] - z);
    let l0 = z_top - z_bot;
    let zm = 0.5 * (z_top + z_bot);
    let pc = v(fr[0], fr[1], zm) + fwd_p * lean(zm);
    let tilt = (-UP + fwd_p * 0.2).unit();
    let nr = (fwd_p - tilt * fwd_p.dot(tilt)).unit();
    let mp = M3([tilt.cross(nr), tilt, nr]);
    let hw = 1.35;
    f.add(Cuboid(pc, v(hw, 0.5 * l0, cfg.pick(0.55, 0.9)), 0.15, mp), 0.08);
    let at = |x: f64, y: f64, z: f64| pc + mp * v(x, y, z);
    let zf = cfg.pick(0.58, 0.93);
    let rim = [
        at(-hw, -0.5 * l0, zf - 0.1),
        at(-hw, 0.5 * l0, zf - 0.1),
        at(hw, 0.5 * l0, zf - 0.1),
        at(hw, -0.5 * l0, zf - 0.1),
    ];
    for w in rim.windows(2) {
        f.add(Cone(w[0], w[1], cfg.pick(0.27, 0.4), cfg.pick(0.27, 0.4)), 0.05);
    }
    for (x, w) in [(-0.55, 0.9), (0.0, 1.7), (0.55, 1.1)] {
        // flame sigil
        f.add(
            Cone(at(x * 0.5, 1.4, zf), at(x * 1.35, 1.4 - w * 1.4, zf), cfg.pick(0.34, 0.42), cfg.pick(0.15, 0.32)),
            0.06,
        );
    }
    wide_belt(cfg, &mut f, &js);

    // mantle, arm bands, bracers, boot cuffs
    mantle(cfg, &mut f, &js);
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (js.sh[sx], js.elbow[sx], js.wrist[sx]);
        let ax = (el - sh).unit();
        let m = sh + (el - sh) * 0.62;
        let reference = if ax[1].abs() < 0.8 { v(0.0, -1.0, 0.0) } else { UP };
        let ring = pose::surface_ring(&f, m, ax, reference, 24, 0.02, 3.0, None);
        let mut closed = ring.clone();
        closed.push(ring[0]);
        f.add(Tube::new(&closed, &vec![cfg.pick(0.33, 0.45); closed.len()], false), 0.05);
        let ax = (wr - el).unit();
        let (a, b) = (el + (wr - el) * 0.38, wr - ax * 0.05);
        f.add(Cone(a, b, 1.12, 0.85), 0.06); // bracer
        for (q, r) in [(a, 1.12), (b, 0.88), ((a + b) * 0.5, 1.0)] {
            f.add(Ring(q, ax.unit(), r, cfg.pick(0.26, 0.38)), 0.05);
        }
        let (an, kn) = (js.ankle[sx], js.knee[sx]);
        let ax = (kn - an).unit();
        let tp = an + (kn - an) * 0.62;
        f.add(Cone(tp - ax * 0.7, tp + ax * 0.2, 1.2, 1.42), 0.05);
        f.add(Ring(tp + ax * 0.2, ax.unit(), 1.4, cfg.pick(0.28, 0.42)), 0.05);
        f.add(Ellipsoid(kn + js.toe[sx].unit() * 0.75, v(1.05, 0.6, 1.2), basis(ax, js.toe[sx])), 0.08); // knee plate
    }

    // head: brow band, hair and beard of flames
    let c = js.on_head(v(0.0, 0.2, 1.15));
    let ax = rh * v(0.0, 0.18, 1.0).unit();
    let ring = pose::surface_ring(&f, c, ax, rh * v(0.0, -1.0, 0.0), 40, 0.05, 4.5, None);
    let mut closed = ring.clone();
    closed.push(ring[0]);
    f.add(Tube::new(&closed, &vec![cfg.pick(0.36, 0.5); closed.len()], false), 0.05);
    f.add(Ellipsoid(ring[0] + rh * v(0.0, -0.15, 0.2), v(0.5, 0.4, 0.72), rh), 0.04);
    flame_hair(cfg, &mut f, &js, rh, hs, &mut rng);
    flame_beard(cfg, &mut f, &js, rh, hs, &mut rng);

    // hands, staff, serpent
    let (hl, hr) = (js.hand[1.0], js.hand[-1.0]);
    let sa = v(0.05, -0.06, 1.0).unit();
    staff(cfg, &mut f, hl, sa, hh - 0.3, &mut rng);
    let back = (hl - js.elbow[1.0]).unit() * 0.5 + v(0.8, 0.0, 0.0);
    let (mut fist_body, fist_detail) = pose::fist(cfg, hl, sa, back, 1.12);
    fist_body.extend(fist_detail);
    f.apply_ops(&fist_body);
    let t = (hr - js.wrist[-1.0]).unit();
    let fw = v(t[0], t[1], t[2] * 0.3).unit();
    f.add(Cone(js.wrist[-1.0], hr, 0.62, 0.62), 0.12);
    let palm = (UP - fw * UP.dot(fw)).unit();
    f.apply_ops(&open_hand_least(cfg, hr, fw, palm, 1.2, 0.5, 0.35, cfg.pick(0.3, 0.54)));
    serpent(cfg, &mut f, hh, v(-7.2, -3.4, hh + 27.4), &mut rng);

    // ground
    f.add(basalt(cfg, hh, r_top - 0.05, SEED), 0.0);
    for i in 0..7 {
        // splashes and flames round the vent
        let a = 2.0 * PI * i as f64 / 7.0 + 0.4;
        let o = v(a.cos(), a.sin(), 0.0);
        let q = v(VENT_X, VENT_Y, hh - 0.2) + o * 2.0;
        let edge = q + o;
        if edge[0].hypot(edge[1]) > r_top - 1.3 {
            continue;
        }
        let h = [2.4, 1.8, 2.8, 2.0, 2.6, 1.7, 2.2][i];
        tongue(
            cfg,
            &mut f,
            &[q, q + o * 0.5 + UP * h * 0.4, q + o * 0.25 + UP * h * 0.75, q + o * 0.7 + UP * h],
            cfg.pick(0.6, 0.72),
            0.2,
            None,
        );
    }

    // clip and join
    f.floor(hh - 0.6);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.05) - 0.8 * ((p[2] - hh - 1.0) / 3.0).clamp(0.0, 1.0)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let _voids_filled = f.fill_voids();
    let figure_solid = largest(f.to_solid()?);
    let base = bevel_base(DIAM, cfg);
    figure(Manifold::batch_union(&[base, figure_solid]), &[("crown", crown)])
}
