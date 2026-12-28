//! Tiger, Large, 50 mm base: a tiger stalking down off a fallen temple column, belly low, one forepaw lifted in
//! mid-step, straight at whoever is looking. Base: jungle-temple paving broken open by roots, the fluted column,
//! creeper leaves, ferns, a crested helmet and a snapped spear. Described in `detailed/tiger.py`.
//! x > 0 is its left side; z = 0 is the base top until the figure is set on the base.
use crate::bases::{base_dims, bevel_base, Style};
use crate::geom::{basis, interp, linspace, modulo, rot, v, M3, V3, UP};
use crate::kits::beast::{cat_head_ops, paw_ops};
use crate::kits::figure::{ground, lay, lock, torus, Local};
use crate::kits::fur::{fur_pass, LockFur};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, Cone, Ellipsoid, Field, Func, Op, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
const HS: f64 = 2.05;
const COL_Y: f64 = 9.4;
const COL_Z: f64 = 1.5;
const COL_R: f64 = 3.3;
const SPINE: [V3; 7] = [v(0.0, 13.9, 14.6), v(0.0, 10.6, 15.0), v(0.0, 5.0, 13.9), v(0.0, -1.5, 13.4), v(0.0, -7.0, 14.0), v(0.3, -10.6, 13.6), v(0.8, -13.6, 13.0)];
const TAIL: [V3; 7] = [v(0.0, 13.6, 14.6), v(-0.4, 16.6, 13.6), v(-1.6, 19.4, 13.8), v(-3.2, 20.4, 17.0), v(-3.4, 19.4, 20.4), v(-2.0, 18.6, 23.2), v(0.2, 19.0, 24.6)];
// shoulder, elbow, wrist, paw; hip, stifle, hock, paw
const RF: [V3; 4] = [v(-2.9, -7.0, 12.2), v(-3.7, -4.6, 7.4), v(-3.4, -7.0, 3.0), v(-3.4, -7.8, 1.3)];
const LF: [V3; 4] = [v(2.9, -7.4, 12.2), v(3.9, -7.4, 7.2), v(4.2, -12.0, 5.2), v(4.3, -13.8, 3.9)];
const RH: [V3; 4] = [v(-2.5, 10.6, 13.4), v(-4.0, 5.9, 9.4), v(-4.0, 11.4, 8.2), v(-4.0, 9.9, 6.0)];
const LH: [V3; 4] = [v(2.5, 11.2, 13.2), v(4.1, 9.4, 7.8), v(4.3, 16.4, 4.8), v(4.4, 15.2, 1.3)];

fn head_frame() -> Local {
    Local::new(v(1.0, -15.4, 12.6), rot(-3.0, 4.0, 12.0), HS)
}

// ------------------------------------------------------------------ stripes
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Body,
    Leg,
    Tail,
}

struct Row {
    q: Vec<V3>,
    len: Vec<f64>,
    s0: Vec<f64>,
    q_axis: [Vec<f64>; 3],
    first_x: f64,
    rad: f64,
    pitch: f64,
    kind: Part,
}

/// Cut the stripes into the band round the surface. For every point the nearest limb axis gives the distance s along
/// it and the angle from its upper side; a stripe is a wavy line of constant s whose width fades toward the belly.
fn stripes(cfg: &Cfg, f: &mut Field) {
    let (amp, half) = (cfg.pick(0.3, 0.36), cfg.pick(0.7, 0.78));
    let (n1, n2) = (Noise3::new(3.4, 301), Noise3::new(1.7, 302));
    let mut list: Vec<(&[V3], f64, f64, Part)> = vec![(&SPINE, 3.9, 2.7, Part::Body)];
    list.extend([&RF, &LF, &RH, &LH].into_iter().map(|l| (&l[..3], 1.9, 2.1, Part::Leg)));
    list.push((&TAIL, 1.0, 2.3, Part::Tail));
    let rows: Vec<Row> = list
        .into_iter()
        .map(|(pts, rad, pitch, kind)| {
            let q = spline(pts, 8);
            let len: Vec<f64> = q.windows(2).map(|w| (w[1] - w[0]).len()).collect();
            let mut s0 = vec![0.0];
            for l in &len {
                s0.push(s0[s0.len() - 1] + l);
            }
            let q_axis = std::array::from_fn(|k| q.iter().map(|p| p[k]).collect());
            Row { q, len, s0, q_axis, first_x: pts[0][0], rad, pitch, kind }
        })
        .collect();
    f.map(|p, dist| {
        if dist.abs() >= 0.55 {
            return dist;
        }
        let (w1, w2) = (n1.at(p), n2.at(p));
        let (mut best, mut cut) = (1e9, 0.0);
        for row in &rows {
            let (mut d2, mut s) = (1e9, 0.0);
            for i in 0..row.len.len() {
                let (a, seg, ln, s0) = (row.q[i], row.q[i + 1] - row.q[i], row.len[i], row.s0[i]);
                let t = ((p - a).dot(seg) / (ln * ln)).clamp(0.0, 1.0);
                let e = (p - a - seg * t).len();
                if e < d2 {
                    (d2, s) = (e, s0 + t * ln);
                }
            }
            let axis = V3(std::array::from_fn(|k| interp(s, &row.s0, &row.q_axis[k])));
            let up = ((p - axis)[2] / d2.max(0.3)).clamp(-1.0, 1.0);
            let side = ((p[0] - axis[0]) / 1.6).clamp(-1.0, 1.0);
            let phase = s / row.pitch + 0.42 * w1 + 0.14 * w2 + if row.kind == Part::Body { 0.27 * side } else { 0.0 };
            let line = (modulo(phase, 1.0) - 0.5).abs() * row.pitch;
            let end = row.s0[row.s0.len() - 1];
            let w = match row.kind {
                // full at the back, broken on the flank, gone under the belly
                Part::Body => half * (0.55 + 0.75 * up + 0.35 * w2).clamp(0.0, 1.15) * ((end - s) / 2.0).clamp(0.0, 1.0),
                // wrapped from the outer side, thinner toward the paw
                Part::Leg => {
                    let out = row.first_x.signum() * (p[0] - axis[0]) / d2.max(0.3);
                    half * (0.62 + 0.6 * out + 0.3 * w2).clamp(0.0, 1.0) * ((end - s) / 1.6 + 0.35).clamp(0.0, 1.0) * ((s - 1.5) / 1.5).clamp(0.0, 1.0)
                }
                Part::Tail => half * 1.05,
            };
            let c = amp * ((w - line) / 0.25).clamp(0.0, 1.0) * match row.kind {
                Part::Tail => 0.62,
                Part::Leg => 0.8,
                Part::Body => 1.0,
            };
            if d2 / row.rad < best {
                (best, cut) = (d2 / row.rad, c);
            }
        }
        dist + cut
    });
}

// ------------------------------------------------------------------ the cat
fn body(cfg: &Cfg, base: &Field, rng: &mut Rng, seed: u64) -> Field {
    let g = |x: f64, y: f64| lay(base, x, y, 14.0)[2] - 0.12;
    let mut f = Field::new(v(-10.0, -20.0, -0.4), v(10.0, 23.0, 27.5), cfg.vox(cfg.pick(0.11, 0.12)));
    let mut ops: Vec<Op> = vec![
        add(limb(&SPINE, &[2.7, 3.2, 2.75, 3.2, 3.2, 2.9, 2.5], 5), 0.0),
        add(Ellipsoid(v(0.0, -2.6, 11.9), v(3.5, 5.8, 3.9), rot(-3.0, 0.0, 0.0)), 1.4), // ribs
        add(Ellipsoid(v(0.1, -8.6, 11.8), v(2.8, 2.6, 3.4), M3::ID), 1.3),              // chest
        add(Ellipsoid(v(0.0, 5.0, 11.7), v(2.5, 4.0, 1.9), rot(6.0, 0.0, 0.0)), 1.3),   // belly skin
        add(Ellipsoid(v(0.5, -12.0, 12.4), v(2.6, 2.6, 2.7), M3::ID), 1.0),             // neck
    ];
    let mut paws = Vec::new();
    let mut limbs: Vec<(V3, V3, f64)> = Vec::new();
    for (lf, [sh, el, wr, pw]) in [(false, RF), (true, LF)] {
        let sx = if lf { 1.0 } else { -1.0 };
        let vv = (wr - el).unit();
        let fw = vv.cross(v(0.0, -1.0, 0.3)).cross(vv).unit();
        ops.extend([
            add(Ellipsoid(v(sx * 2.0, -5.6, 14.3), v(1.15, 2.4, 3.1), rot(-26.0, sx * 14.0, 0.0)), 0.8), // shoulder blade
            add(Ellipsoid(sh + v(sx * 0.15, 0.0, -0.6), v(1.6, 2.2, 2.9), rot(16.0, 0.0, 0.0)), 0.7),
            add(Ellipsoid(v(sx * 3.2, -4.3, 9.9), v(1.35, 1.6, 2.5), rot(-24.0, 0.0, 0.0)), 0.6), // triceps
            add(limb(&[sh, el], &[2.0, 1.55], 2), 0.6),
            add(Sphere(el + v(0.0, 0.7, 0.2), 0.95), 0.5),
            add(limb(&[el, el + (wr - el) * 0.4, wr], &[1.65, 1.6, 1.2], 3), 0.5),
            add(Ellipsoid(el + vv * 1.7 + fw * 0.4, v(1.2, 1.2, 2.1), basis(vv, fw)), 0.4),
            add(limb(&[wr, pw], &[1.3, 1.25], 2), 0.4),
        ]);
        limbs.extend([(sh, el, 2.1), (el, wr, 1.6)]);
    }
    for (lh, [hp, st, hk, pw]) in [(false, RH), (true, LH)] {
        let sx = if lh { 1.0 } else { -1.0 };
        let s_ = (hk - st).unit();
        ops.extend([
            add(Ellipsoid((hp + st) / 2.0 + v(sx * 0.1, 0.9, 0.5), v(1.8, 3.2, 3.7), rot(30.0, 0.0, 0.0)), 0.9),
            add(limb(&[hp, st], &[2.5, 1.65], 2), 0.7),
            add(Sphere(st + v(0.0, -0.3, 0.0), 1.2), 0.5),
            add(limb(&[st, st + (hk - st) * 0.35, hk], &[1.6, 1.45, 0.9], 3), 0.5),
            add(Ellipsoid(st + s_ * 1.7 + v(sx * 0.2, 0.2, 0.5), v(1.0, 1.05, 1.9), basis(s_, UP)), 0.4),
            add(Sphere(hk + v(0.0, 0.5, 0.1), 0.95), 0.35),
            add(limb(&[hk, pw], &[1.05, 1.1], 2), 0.4),
        ]);
        limbs.extend([(hp, st, 2.5), (st, hk, 1.5)]);
    }
    let mut det: Vec<Op> = Vec::new();
    // (paw, toe direction, dorsal, front, left, the lifted one, scale)
    for (leg, d, u, front, left, lifted, s) in [
        (RF, v(-0.12, -1.0, 0.0), v(0.0, 0.0, 1.0), true, false, false, 2.0),
        (RH, v(-0.1, -1.0, 0.0), v(0.0, 0.0, 1.0), false, false, false, 1.85),
        (LH, v(0.15, -1.0, 0.0), v(0.0, 0.0, 1.0), false, true, false, 1.85),
        (LF, v(0.05, -0.86, -0.5).unit(), v(0.0, -0.5, 0.86).unit(), true, true, true, 2.0),
    ] {
        let pw = leg[3];
        let c = if !lifted { v(pw[0], pw[1] - 0.3, g(pw[0], pw[1] - 1.2).max(g(pw[0], pw[1]))) } else { pw - u * 1.1 };
        let side = if left { 1.0 } else { -1.0 };
        let (b, e) = paw_ops(c, d.unit(), u, s, front && !lifted, side, lifted, 1.12);
        ops.extend(b);
        let m = M3([d.unit().cross(u), d.unit(), u]);
        let at = |x: f64, y: f64, z: f64| c + (m * v(x, y, z)) * s;
        for (x, y) in [(-0.6, 0.45), (-0.21, 0.66), (0.21, 0.66), (0.6, 0.45)] {
            // arched toes
            ops.push(add(Ellipsoid(at(x * 1.12, y, 0.62), v(0.23, 0.52, 0.35) * s, m * rot(-20.0, 0.0, 0.0)), 0.12 * s));
        }
        det.extend(e); // clefts and pads; its long claws read as fingers
        for (x, y) in [(-0.62, 0.72), (-0.21, 0.94), (0.21, 0.94), (0.62, 0.72)] {
            // thick round toe ends over the claw roots
            det.push(add(Ellipsoid(at(x * 1.12, y, 0.4), v(0.25, 0.42, 0.34) * s, m), 0.05 * s));
            det.push(add(Cone(at(x * 1.14, y + 0.3, 0.42), at(x * 1.16, y + 0.56, 0.12), cfg.pick(0.34, 0.5), cfg.pick(0.16, 0.5)), 0.05));
        }
        if front && !lifted {
            let q = at(0.78 * if left { 1.0 } else { -1.0 }, -0.3, 1.4);
            det.push(add(Cone(q, q + d * 0.6 - u * 0.6, cfg.pick(0.36, 0.5), cfg.pick(0.18, 0.5)), 0.05));
        }
        paws.push((c, d.unit(), u));
    }
    ops.push(add(limb(&TAIL, &[1.5, 1.2, 1.05, 1.0, 0.98, 0.95, 0.75], 8), 0.7));
    f.apply_ops(&ops);
    for sx in [-1.0, 1.0] {
        // hollow of the flank and the edge of the ribs
        let p = f.surface_point(v(0.0, 4.6, 12.0), v(sx, 0.0, -0.1), 7.0).expect("flank");
        f.sub(Ellipsoid(p + v(sx * 0.9, 0.0, 0.0), v(1.1, 2.2, 2.4), M3::ID), 1.1);
    }
    let quiet: Vec<_> = paws.iter().map(|&(c, d, u)| (c + u * 0.6, c + d * 2.4 + u * 0.4, 1.7)).collect();
    stripes(cfg, &mut f);
    let mut regs = vec![LockFur::new(cfg, vec![(SPINE[0], SPINE[4], 4.6)], v(0.0, 0.9, -0.4), 0.7, 2.0, 0.08, seed)];
    regs.extend(limbs.iter().enumerate().map(|(i, &(a, b, r))| LockFur::new(cfg, vec![(a, b, r)], (b - a).unit() + v(0.0, 0.2, 0.0), 0.6, 1.6, 0.07, seed + 3 + i as u64)));
    fur_pass(&mut f, &regs, &LockFur::new(cfg, vec![], v(0.0, 0.5, -0.8), 0.6, 1.7, 0.1, seed + 2), &quiet, 0.55);
    f.apply_ops(&det);
    let tip = cfg.pick(0.36, 0.56);
    for (i, y) in linspace(-9.8, -5.4, 5).enumerate() {
        // shaggy throat and chest
        for x in linspace(-1.7, 1.7, 4).map(|x| x + if i % 2 == 1 { 0.25 } else { -0.25 }) {
            let p = f.surface_point(v(0.2 + x, y, 12.0), v(0.12 * x, -0.45, -1.0), 6.0);
            if let Some(p) = p.filter(|p| p[2] > 7.5) {
                // not on the lifted leg
                let l = lock(p + v(0.0, 0.0, 0.35), v(0.1 * x, 0.35, -0.9), v(0.0, 0.45, 0.0), rng.uniform(1.4, 1.9), 0.62, tip);
                f.add(l, 0.22);
            }
        }
    }
    f
}

fn head(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let l = head_frame();
    let (mut ops, det) = cat_head_ops(cfg, l.c, l.r, HS, 32.0);
    for sx in [-1.0, 1.0] {
        // a tiger's deeper muzzle, heavier jaw and cheeks
        ops.push(add(l.ell(v(sx * 0.5, -1.95, -0.42), v(0.55, 0.62, 0.45)), 0.4));
        ops.push(add(l.ell(v(sx * 1.15, 0.25, -0.65), v(0.8, 1.05, 0.85)), 0.8));
    }
    ops.push(add(limb(&[l.p(v(0.0, 0.6, -0.1)), l.p(v(0.0, 2.0, -0.2))], &[2.7, 2.7], 2), 0.9));
    f.apply_ops(&ops);
    let quiet = [(l.p(v(0.0, -1.5, -0.2)), l.p(v(0.0, -3.0, -0.4)), 2.2)];
    fur_pass(f, &[] as &[LockFur], &LockFur::new(cfg, vec![], l.r * v(0.0, 1.0, -0.2), 0.5, 1.4, 0.09, 71), &quiet, 0.45);
    let r = cfg.pick(0.2, 0.3);

    // bars of the face, laid on the surface
    let groove = |f: &mut Field, pts: Vec<(f64, V3)>, rr: f64| {
        let q: Vec<V3> = pts.into_iter().filter_map(|(y0, d)| f.surface_point(l.p(v(0.0, y0, 0.0)), l.r * d.unit(), 6.0)).collect();
        if q.len() > 1 {
            f.sub(limb(&q, &[rr * 0.7, rr, rr * 0.6], 3), 0.12);
        }
    };
    for (y, w) in [(-0.75, 0.5), (-0.35, 0.75), (0.1, 0.62), (0.55, 0.8)] {
        // brow bars, the mark of the cat
        groove(f, linspace(-w, w, 7).map(|a: f64| (y - 0.18 * a.abs() / w, v(a, 0.0, 1.0))).collect(), r);
    }
    for sx in [-1.0, 1.0] {
        for (y, lo, hi) in [(-0.55, -0.7, 0.05), (0.0, -0.8, 0.35), (0.55, -0.85, 0.4)] {
            groove(f, linspace(lo, hi, 6).map(|q| (y + 0.25 * (q - lo), v(sx, -0.1, q))).collect(), r);
        }
        groove(f, linspace(0.75, 1.3, 4).map(|q| (-1.0, v(sx * 0.95, -0.55, q))).collect(), r * 0.9);
    }
    f.apply_ops(&det);
    for sx in [-1.0, 1.0] {
        // eyes brought forward under the brow, with a round pupil
        f.add(l.sphere(v(sx * 0.7, -1.42, 0.2), 0.3), 0.04);
        if !cfg.fdm {
            f.sub(l.sphere(v(sx * 0.72, -1.74, 0.21), 0.09), 0.03);
        }
    }
    f.add(l.ell(v(0.0, -2.5, -0.06), v(0.4, 0.22, 0.24)), 0.1);
    let t = cfg.pick(0.95, 1.2);
    for sx in [-1.0, 1.0] {
        // short round ears, half laid back
        let (p, q) = (l.p(v(sx * 0.98, 0.45, 0.85)), l.p(v(sx * 1.34, 0.72, 1.24)));
        let op = l.r * v(sx * 0.45, -0.8, 0.35).unit();
        let sd = op.cross(q - p);
        f.add(FlatCone::new(p, q, 1.3, 1.15, t, sd).rounded(0.4), 0.25);
        f.sub(FlatCone::new(p + (q - p) * 0.35 + op * t * 0.62, q + op * t * 0.62, 0.85, 0.72, 0.75, sd).rounded(0.3), 0.15);
    }
    let mut out = Vec::new();
    let tip = cfg.pick(0.36, 0.56);
    for i in 0..3 {
        // cheek ruff, swept back and down
        let n = 13;
        for j in 0..n {
            let a = -PI * (j as f64 + 0.5 * (i % 2) as f64) / (n - 1) as f64;
            let d = v(a.cos() * 1.0, 0.0, a.sin() + 0.28);
            if i == 0 && d[0].abs() < 0.6 {
                continue;
            }
            let p = f.surface_point(l.p(v(0.0, 0.35 + 0.42 * i as f64, -0.2)), l.r * d.unit(), 7.0);
            if let Some(p) = p {
                let vv = l.r * (v(0.0, 0.95, -0.25) + d * 0.35);
                out.push(lock(p - l.r * d.unit() * 0.35, vv, v(0.0, 0.15, -0.45), rng.uniform(1.9, 2.5), 0.68, tip));
            }
        }
    }
    for q in out.into_iter().rev() {
        f.add(q, 0.2);
    }
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            // pale spot on the back of the ear
            f.add(l.ell(v(sx * 1.3, 0.95, 1.3), v(0.24, 0.12, 0.2)), 0.08);
        }
    }
}

// ------------------------------------------------------------------ base
/// Fallen column along X, a capital at its right end, snapped off at its left one.
fn column(cfg: &Cfg, f: &mut Field, seed: u64) {
    let c = v(0.0, COL_Y, COL_Z);
    let (nz, nb) = (Noise3::new(1.6, seed + 1), Noise3::new(4.0, seed + 2));
    let (x0, x1) = (-17.6, 14.6);
    let cfg = *cfg;

    let func = move |p: V3| {
        let (x, y, z) = (p[0], p[1] - c[1], p[2] - c[2]);
        let (r, a) = (y.hypot(z), z.atan2(y));
        let flute = cfg.pick(0.32, 0.3) * (a * cfg.pick(9.0, 6.0)).sin().abs().powf(0.7);
        let worn = 0.22 * nb.at(p).clamp(0.0, 1.0);
        let mut d = r - (COL_R - 0.32 + flute - worn + 0.03 * nz.at(p));
        for xj in [-7.2, 5.0] {
            // joints between the drums
            d = d.max(0.3 - (x - xj).hypot((COL_R - 0.1 - r).max(0.0)));
        }
        let end = x - x1 - 0.9 * nz.at(v(0.0, p[1] * 1.3, p[2] * 1.3)) - 0.45 * z;
        smax(d, end.max(x0 - x), 0.15) * 0.8
    };
    f.add(Func(func, v(x0 - 0.2, c[1] - 4.0, -0.7), v(x1 + 3.4, c[1] + 4.0, c[2] + 4.0)), 0.1);
    let l = Local::new(v(x0 - 0.4, COL_Y, COL_Z), rot(12.0, 0.0, 0.0), 1.0);
    f.add(Cone(v(x0 + 1.6, COL_Y, COL_Z), v(x0 + 1.3, COL_Y, COL_Z), 3.55, 3.55), 0.15);
    f.add(l.cuboid(v(-0.6, 0.0, 0.1), v(1.0, 4.0, 4.0), 0.25), 0.1); // abacus
    for sy in [-1.0, 1.0] {
        // corner scrolls and a flower on the abacus
        f.add(torus(l.p(v(0.5, sy * 3.2, 3.0)), l.r * v(1.0, 0.0, 0.0), 0.75, cfg.pick(0.34, 0.5)), 0.08);
        f.add(l.ell(v(0.5, sy * 3.2, 3.0), v(0.5, 0.42, 0.42)), 0.05);
    }
    f.add(l.ell(v(-1.6, 0.0, 1.6), v(0.45, 0.8, 0.8)), 0.05);
    for j in 0..6 {
        let a = 2.0 * PI * j as f64 / 6.0;
        f.add(l.ell(v(-1.6, 1.15 * a.cos(), 1.6 + 1.15 * a.sin()), v(0.4, 0.6, 0.6)), 0.06);
    }
}

/// Creeper leaf: a pointed oval with a midrib.
fn leaf(cfg: &Cfg, f: &mut Field, c: V3, d: V3, up: V3, ln: f64, w: f64) {
    let m = basis(d, up);
    let t = cfg.pick(0.36, 0.56);
    f.add(Ellipsoid(c, v(w, t, ln * 0.6), m), 0.08);
    f.add(limb(&[c - m.0[2] * ln * 0.5, c + m.0[2] * ln * 0.75], &[t * 0.95, t * 0.75], 2), 0.12);
}

fn creeper(cfg: &Cfg, f: &mut Field, pts: &[(f64, f64)], rng: &mut Rng) {
    let q: Vec<V3> = pts.iter().map(|&(x, y)| lay(f, x, y, 9.0) + v(0.0, 0.0, 0.15)).collect();
    f.add(limb(&q, &[0.52, 0.48, cfg.pick(0.36, 0.52)], 5), 0.12);
    for i in 1..q.len() {
        let t = (q[i] - q[i - 1]).unit();
        for s in [-1.0, 1.0] {
            let o = t.cross(v(0.0, 0.0, 1.0)).unit() * s;
            let a = q[i] - t * 0.6 * if s > 0.0 { 1.0 } else { 0.0 } + o * 1.05;
            let b = lay(f, a[0], a[1], 9.0) + v(0.0, 0.0, 0.28);
            let ln = rng.uniform(1.0, 1.3);
            let w = rng.uniform(0.7, 0.85);
            leaf(cfg, f, b, (o + t * 0.5 + v(0.0, 0.0, 0.15)).unit(), v(0.0, 0.0, 1.0), ln, w);
        }
    }
}

fn fern(cfg: &Cfg, f: &mut Field, x: f64, y: f64, s: f64, rng: &mut Rng) {
    let n = 5;
    let b = lay(f, x, y, 5.0);
    for j in 0..n {
        let a = 2.0 * PI * j as f64 / n as f64 + rng.uniform(-0.25, 0.25);
        let (o, h) = (v(a.cos(), a.sin(), 0.0), rng.uniform(0.85, 1.1) * s);
        let p = [b + o * 0.2, b + o * 1.0 * h + v(0.0, 0.0, 1.9 * h), b + o * 2.3 * h + v(0.0, 0.0, 2.5 * h), b + o * 3.4 * h + v(0.0, 0.0, 1.7 * h)];
        let r = cfg.pick(0.36, 0.55);
        f.add(limb(&p, &[0.5, r, r], 4), 0.1);
        let w = o.cross(v(0.0, 0.0, 1.0));
        for q in linspace(0.3, 0.92, cfg.pick(5.0, 3.0) as usize) {
            // leaflets
            let k = q * 3.0;
            let i = (k as usize).min(2);
            let c = p[i] + (p[i + 1] - p[i]) * (k - i as f64);
            let ln = 0.8 * h * (PI * (q + 0.12).min(0.93)).sin() + 0.3;
            let drop = v(0.0, 0.0, 0.2);
            f.add(limb(&[c - w * ln + o * 0.3 - drop, c, c + w * ln + o * 0.3 - drop], &[r * 0.85, r * 1.15, r * 0.85], 2), 0.1);
        }
    }
}

fn relics(cfg: &Cfg, f: &mut Field) {
    // helmet on its side: a dome with a brim, a comb and a dent
    let l = Local::new(lay(f, -14.6, -8.2, 4.0) + v(0.0, 0.0, 1.75), rot(118.0, 0.0, 28.0), 1.0);
    let t = cfg.pick(0.45, 0.62);

    let dome = move |p: V3| {
        let q = l.r.inv(p - l.c);
        let r = (q[0].powi(2) + q[1].powi(2) + (q[2] * 0.92).powi(2)).sqrt();
        smax((r - 2.6).max(2.6 - 2.0 * t - r), -q[2] - 0.4, 0.1) * 0.95
    };
    f.add(Func(dome, l.c - V3::splat(3.4), l.c + V3::splat(3.4)), 0.05);
    f.add(torus(l.p(v(0.0, 0.0, -0.4)), l.r.0[2], 2.65, cfg.pick(0.42, 0.55)), 0.08);
    let comb: Vec<V3> = linspace(0.1, PI - 0.1, 7).map(|a| l.p(v(0.0, 2.55 * a.cos(), 2.75 * a.sin()))).collect();
    f.add(limb(&comb, &[0.4, 0.55, 0.4], 3), 0.1);
    f.add(limb(&[l.p(v(0.0, -2.6, -0.3)), l.p(v(0.0, -2.5, -2.0))], &[cfg.pick(0.42, 0.55); 2], 2), 0.1); // nasal
    // spear, snapped: head end on the paving, butt end against the column
    let r = cfg.r_haft(0.5);
    let a = lay(f, 10.6, -14.6, 4.0) + v(0.0, 0.0, 0.4);
    let b = lay(f, 16.6, -6.6, 4.0) + v(0.0, 0.0, 0.45);
    let d = (a - b).unit();
    f.add(limb(&[b, a], &[r, r], 2), 0.08);
    f.add(FlatCone::new(a + d * 0.6, a + d * 3.0, 0.95, 0.32, cfg.pick(0.75, 1.1), d.cross(v(0.0, 0.0, 1.0))).rounded(0.25), 0.1);
    f.add(torus(a + d * 0.1, d, r + 0.1, cfg.pick(0.25, 0.35)), 0.05);
    f.add(limb(&[b, b - d * 1.0 + v(0.3, 0.0, 0.35)], &[r * 0.9, cfg.pick(0.32, 0.5)], 2), 0.05);
    let p = lay(f, 19.6, 0.4, 4.0) + v(0.0, 0.0, 0.35);
    let q = v(14.4, 7.4, 6.3);
    f.add(limb(&[p, q], &[r, r], 2), 0.12);
}

fn paving(f: &mut Field, seed: u64) {
    f.add(ground(base_dims(DIAM).0, Style::Flagstone, seed, 1.25, 0.0), 0.0);
    for (c, r, a) in [
        (v(-6.0, 17.6, -0.8), v(9.0, 4.4, 1.7), 8.0),
        (v(12.0, 17.0, -0.8), v(6.0, 4.0, 1.6), -30.0),
        (v(-17.0, 2.0, -0.7), v(4.6, 5.0, 1.5), 0.0),
        (v(19.0, -2.0, -0.8), v(3.6, 5.0, 1.5), 10.0),
    ] {
        f.add(Ellipsoid(c, r, rot(0.0, 0.0, a)), 1.0); // earth banked over the paving
    }
    let roots: [&[(f64, f64)]; 3] = [
        &[(-21.0, -3.0), (-15.0, -2.4), (-9.6, 0.6), (-4.0, 0.0), (1.0, 2.0)],
        &[(-12.0, -1.0), (-8.4, -5.0), (-9.0, -10.4), (-6.2, -14.6)],
        &[(6.5, 2.0), (10.0, -2.6), (9.0, -7.0)],
    ];
    for pts in roots {
        let p: Vec<V3> = pts.iter().map(|&(x, y)| lay(f, x, y, 4.0) + v(0.0, 0.0, 0.05)).collect(); // roots heaving the slabs
        f.add(limb(&p, &[0.95, 0.8, 0.65, 0.42], 6), 0.35);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const SEED: u64 = 1089;
    let (r, h_base, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(SEED);
    let mut b = Field::new(v(-r, -r, -0.7), v(r, r, 10.0), cfg.vox(cfg.pick(0.12, 0.13)));
    paving(&mut b, SEED);
    column(cfg, &mut b, SEED);
    let mut f = body(cfg, &b, &mut rng, SEED);
    creeper(cfg, &mut b, &[(-14.5, 4.4), (-12.6, 7.4), (-10.4, 9.8), (-8.6, 12.4), (-8.0, 15.6)], &mut rng);
    creeper(cfg, &mut b, &[(8.0, 4.2), (9.4, 7.4), (11.6, 9.6), (12.4, 12.6), (10.6, 16.0)], &mut rng);
    for (x, y, s) in [(-17.6, 14.4, 1.0), (17.4, 14.6, 0.95), (18.8, -10.4, 0.85), (-7.4, -19.0, 0.8), (-20.0, -3.6, 0.8)] {
        fern(cfg, &mut b, x, y, s, &mut rng);
    }
    relics(cfg, &mut b);
    let hc = head_frame().c;
    let mut h = Field::new(hc - V3::splat(8.5), hc + V3::splat(8.5), cfg.vox(cfg.pick(0.08, 0.095)));
    head(cfg, &mut h, &mut rng);
    if cfg.fdm {
        b.map(|_, d| d - 0.05);
        f.map(|_, d| d - 0.05);
        h.map(|_, d| d - 0.04);
    }
    let top = f.surface_point(v(1.9, -5.4, 14.0), v(0.0, 0.0, 1.0), 8.0).ok_or("no back under the measuring point")?[2];
    b.map(|p, d| smax(d, (p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.2), 0.5).max(-0.55 - p[2]));
    b.fill_voids();
    let figure = b.to_solid()?.union(&f.to_solid()?).union(&h.to_solid()?);
    let mut m: Manifold = bevel_base(DIAM, cfg).union(&figure.translate(0.0, 0.0, h_base));
    let parts = m.decompose();
    if parts.len() > 1 {
        m = parts.into_iter().max_by(|a, b| a.volume().total_cmp(&b.volume())).expect("parts");
    }
    let mut built = Built::from(m.simplify(cfg.vox(0.006)));
    built.info.push(("height", top)); // top of the shoulder blades above the base top
    Ok(built)
}
