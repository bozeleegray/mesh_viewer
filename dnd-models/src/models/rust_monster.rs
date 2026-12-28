//! Rust Monster, Medium, 25 mm base: an armoured, hump-backed scavenger with feathered antennae, one of them resting on
//! the iron shield it is about to eat, its propeller tail curled up behind.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, modulo, rot, v, M3, V3};
use crate::kits::monster::num::{arange, arclen, gradient, interp3, stretch, units, Cells};
use crate::kits::place::Union;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 25.0;
const G: f64 = 1.2;
const PATH: &[(V3, f64, f64)] = &[
    (v(3.4, 7.2, 5.2), 1.5, 1.3),
    (v(2.9, 5.6, 5.9), 2.6, 2.3),
    (v(2.0, 3.4, 6.5), 3.5, 3.2),
    (v(1.0, 1.0, 6.7), 3.8, 3.5),
    (v(0.1, -1.3, 6.5), 3.4, 3.1),
    (v(-0.6, -3.2, 6.3), 2.5, 2.3),
    (v(-1.1, -4.6, 6.4), 1.8, 1.6),
];
const PLATES: f64 = 7.0;

fn step(a: f64, b: f64, x: f64) -> f64 {
    let q = ((x - a) / (b - a)).clamp(0.0, 1.0);
    q * q * (3.0 - 2.0 * q)
}

fn limb(pts: &[V3], rs: &[f64], n: usize) -> Tube {
    let q = spline(pts, n);
    Tube::new(&q, &stretch(rs, q.len()), true)
}

/// The spine from the tail to the neck, a point every 0.1 mm: place, direction, up, side, half width and height of the body.
struct Back {
    len: f64,
    s: Vec<f64>,
    p: Vec<V3>,
    t: Vec<V3>,
    u: Vec<V3>,
    side: Vec<V3>,
    w: Vec<f64>,
    h: Vec<f64>,
}

impl Back {
    fn new(top: f64) -> Back {
        let pp = spline(&PATH.iter().map(|&(p, _, _)| p + v(0.0, 0.0, top)).collect::<Vec<_>>(), 24);
        let l = arclen(&pp);
        let len = l[l.len() - 1];
        let s = arange(0.0, len, 0.1).collect::<Vec<_>>();
        let p: Vec<V3> = s.iter().map(|&a| interp3(a, &l, &pp)).collect();
        let t = units(&gradient(&p));
        let u: Vec<V3> = t.iter().map(|&t| (v(0.0, 0.0, 1.0) - t * t[2]).unit()).collect();
        let side = t.iter().zip(&u).map(|(t, &u)| t.cross(u)).collect();
        // the sizes along the path, smoothed over 25 points
        let ker: Vec<f64> = (0..25).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / 24.0).cos()).collect();
        let total: f64 = ker.iter().sum();
        let smooth = |size: Vec<f64>| -> Vec<f64> {
            let rows = stretch(&size, l.len());
            let x: Vec<f64> = s.iter().map(|&a| interp(a, &l, &rows)).collect();
            let at = |i: usize, j: usize| x[(i + j).saturating_sub(12).min(x.len() - 1)];
            (0..x.len()).map(|i| (0..25).map(|j| ker[j] * at(i, j)).sum::<f64>() / total).collect()
        };
        let (w, h) = (smooth(PATH.iter().map(|q| q.1).collect()), smooth(PATH.iter().map(|q| q.2).collect()));
        Back { len, s, p, t, u, side, w, h }
    }
    fn at(&self, t: f64) -> usize {
        (t * (self.s.len() as f64 - 1.0)).clamp(0.0, self.s.len() as f64 - 1.0) as usize
    }
}

/// Trunk and back plates, measured in the frame of the spine: s along it, a across, b up.
fn shell(cfg: &Cfg, f: &mut Field, sp: &Back, seed: u64) {
    let near = Cells::new(&sp.p, 0.5);
    let (n1, n2) = (Noise3::new(0.6, seed), Noise3::new(0.28, seed + 1));
    let last = sp.p.len() - 1;
    let lo = sp.p.iter().copied().reduce(V3::min).unwrap() - V3::splat(5.6);
    let hi = sp.p.iter().copied().reduce(V3::max).unwrap() + V3::splat(5.6);
    f.map(|p, old| {
        if (0..3).any(|i| p[i] < lo[i] || p[i] > hi[i]) {
            return old;
        }
        let j = near.nearest::<1>(p)[0].0;
        let q = p - sp.p[j];
        let (al, a, b, w, h) = (q.dot(sp.t[j]), q.dot(sp.side[j]), q.dot(sp.u[j]), sp.w[j], sp.h[j]);
        let s = sp.s[j] + al;
        let phi = (a / w).atan2(b / h); // 0 on top, +-pi/2 at the sides
        let ap = phi.abs();
        // plates: 0 at a hind lip, 1 at the front edge; the lip is scalloped into lobes
        let lobes = 0.1 * (3.5 * phi).cos().abs() - 0.05;
        let u = s / sp.len * PLATES + lobes * step(1.75, 1.2, ap);
        let ph = modulo(u, 1.0);
        let lip =
            0.44 * (w / 3.4).clamp(0.45, 1.0) * (1.0 - ph).powf(1.5) * step(0.0, 0.2, ph) + 0.1 * (-((ph - 0.24) / 0.1).powi(2)).exp();
        let on = step(2.0, 1.6, ap); // the plates stop a little below the widest point
        let grow = lip * on + 0.3 * on;
        let wave = (4.0 * PI * u).cos();
        let crease = 0.16 * wave * (1.0 - on) * step(3.0, 2.4, ap); // folds in the flank
        let rib = 0.1 * wave * step(2.3, 2.7, ap);
        let hl = h * if b < 0.0 { 0.72 } else { 1.0 };
        let e = (a / w).hypot(b / hl) + 1e-6;
        let g = (a / (w * w)).hypot(b / (hl * hl)) + 1e-6;
        let d = e * (e - 1.0) / g - grow - crease - rib;
        let d = d - 0.05 * n1.at(p) + 0.07 * (n2.at(p) - 0.45).clamp(0.0, 1.0) * on; // hide texture, pits of corrosion
        let cap = if j == 0 {
            -al
        } else if j == last {
            al
        } else {
            -9.0
        };
        let cap = cap - 0.5 * (1.0 - (a / w).powi(2) - (b / h).powi(2)).max(0.0).sqrt();
        old.min(smax(d, cap, 0.5) * 0.8)
    });
    // knobs in rows along every plate
    let mut ops = Vec::new();
    let q = cfg.pick(0.27, 0.46);
    for i in 0..PLATES as usize {
        let t = (i as f64 + 0.42) / PLATES;
        let j = sp.at(t);
        let (p0, uu, ss, ww, hh) = (sp.p[j], sp.u[j], sp.side[j], sp.w[j], sp.h[j]);
        for k in [-3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0] {
            if cfg.fdm && modulo(k, 2.0) != 0.0 {
                continue;
            }
            let an = k * 0.42;
            let dr = (ss * an.sin() * ww + uu * an.cos() * hh).unit();
            let hit = f.surface_point(p0, dr, 6.5);
            if let Some(hit) = hit {
                let r = q * (if k == 0.0 { 1.35 } else { 1.0 }) * (0.75 + 0.1 * ww);
                ops.push(add(Ellipsoid(hit + dr * 0.04, v(r, r, r), M3::ID), 0.1));
            }
        }
    }
    f.apply_ops(&ops);
}

/// Plated leg: a deep thigh with a shell cap over the knee, a shin with two rings, three clawed toes.
fn leg(cfg: &Cfg, ops: &mut Vec<Op>, hip: V3, knee: V3, ankle: V3, foot: V3, fwd: V3, r: f64) {
    ops.push(add(limb(&[hip, (hip + knee) / 2.0 + v(0.0, 0.0, 0.35), knee], &[1.15 * r, 1.05 * r, 0.78 * r], 5), 0.4));
    ops.push(add(limb(&[knee, knee * 0.6 + ankle * 0.4 + (knee - hip).unit() * 0.35, ankle], &[0.78 * r, 0.76 * r, 0.52 * r], 5), 0.06));
    let out = (knee - hip).zip(v(1.0, 1.0, 0.3), |a, b| a * b).unit();
    ops.push(add(Ellipsoid(knee + out * 0.22 + v(0.0, 0.0, 0.32), v(0.92 * r, 0.92 * r, 0.8 * r), M3::ID), 0.08)); // knee cap
    ops.push(add(
        limb(&[knee + out * 0.6 + v(0.0, 0.0, 0.75), knee + out * 1.05 + v(0.0, 0.0, 1.45)], &[0.42, cfg.pick(0.26, 0.5)], 2),
        0.1,
    ));
    let e = (ankle - knee).unit();
    for t in [0.42, 0.72] {
        // lapped rings down the shin
        let p = knee + (ankle - knee) * t + (knee - hip).unit() * 0.33 * (1.0 - (2.0 * t - 0.8).abs());
        ops.push(add(Ring(p, e.unit(), (0.62 - 0.12 * t) * r, 0.24), 0.08));
    }
    ops.push(add(limb(&[ankle, (ankle + foot) / 2.0, foot + v(0.0, 0.0, 0.25)], &[0.52 * r, 0.5 * r, 0.6 * r], 3), 0.06));
    let fw = fwd.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    for ang in [-46.0, 0.0, 46.0, 180.0] {
        let (c, s) = (f64::to_radians(ang).cos(), f64::to_radians(ang).sin());
        let d = v(fw[0] * c - fw[1] * s, fw[0] * s + fw[1] * c, 0.0);
        let ln = if ang != 180.0 { 1.55 } else { 0.95 };
        let rt = cfg.pick(0.24, 0.5);
        ops.push(add(
            limb(
                &[foot + v(0.0, 0.0, 0.3), foot + d * ln * 0.55 + v(0.0, 0.0, 0.55), foot + d * ln + v(0.0, 0.0, 0.02)],
                &[0.5, 0.45, rt],
                4,
            ),
            0.08,
        ));
    }
}

/// Stalk with two rows of barbs that lengthen and shrink again, set in the plane square to hint.
fn antenna(cfg: &Cfg, ops: &mut Vec<Op>, pts: &[V3], comb: f64, hint: V3) {
    let q = spline(pts, 16);
    let k = linspace(0.0, 1.0, q.len()).collect::<Vec<_>>();
    let r = k.iter().map(|&a| f64::max(0.52 - 0.2 * a, cfg.pick(0.31, 0.54))).collect::<Vec<_>>();
    ops.push(add(Tube::new(&q, &r, true), 0.12));
    let s = arclen(&q);
    let mut barbs: Vec<Box<dyn Prim>> = Vec::new();
    for d in arange(s[s.len() - 1] * 0.3, s[s.len() - 1] - 0.1, cfg.pick(0.62, 1.25)) {
        let i = s.partition_point(|&a| a < d);
        let i = i.max(1).min(q.len() - 2);
        let t = (q[i + 1] - q[i - 1]).unit();
        let side = t.cross(hint).unit();
        let x = d / s[s.len() - 1];
        let ln = comb * (PI * 1.0f64.min((x - 0.22) / 0.8)).sin().powf(0.6);
        for sg in [-1.0, 1.0] {
            let rr = cfg.pick(0.29, 0.54);
            barbs.push(Box::new(limb(
                &[q[i], q[i] + side * sg * ln * 0.6 + t * ln * 0.25, q[i] + side * sg * ln + t * ln * 0.75],
                &[rr * 1.15, rr * 1.05, rr],
                2,
            )));
        }
    }
    ops.push(add(Union(barbs, 0.0), 0.06));
}

/// Blunt head on a short neck, turned to its right and a little down towards the iron.
fn head(cfg: &Cfg, f: &mut Field, sp: &Back, h: f64) {
    let p = sp.p[sp.p.len() - 1];
    let m = rot(12.0, 0.0, -14.0);
    let c = p + v(-0.35, -1.55, 0.1);
    let l = |x: f64, y: f64, z: f64| c + m * v(x, y, z) * G;
    let e = |x: f64, y: f64, z: f64, r: V3, qq: Option<M3>| Ellipsoid(l(x, y, z), r * G, qq.map_or(m, |qq| m * qq));
    let tube = |pts: &[V3], rs: &[f64], n: usize| limb(pts, &rs.iter().copied().map(|q| q * G).collect::<Vec<_>>(), n);
    let mut ops = Vec::new();
    ops.push(add(limb(&[p + v(0.4, 1.0, 0.0), p, c], &[1.7, 1.55, 1.4], 5), 0.4));
    ops.push(add(e(0.0, 0.0, 0.1, v(1.75, 1.85, 1.5), None), 0.35));
    ops.push(add(e(0.0, -1.6, -0.25, v(1.35, 1.35, 1.0), None), 0.4)); // muzzle
    ops.push(add(e(0.0, -2.35, 0.05, v(0.95, 0.65, 0.62), None), 0.25)); // nose pad
    ops.push(add(e(0.0, 0.75, 1.15, v(2.0, 1.0, 0.8), Some(rot(-22.0, 0.0, 0.0))), 0.12)); // shield over the neck
    for sx in [-1.0, 0.0, 1.0] {
        // its lobes
        ops.push(add(
            e(
                sx * 1.25,
                if sx != 0.0 { 0.95 } else { 1.0 },
                if sx != 0.0 { 1.35 } else { 1.7 },
                v(0.72, 0.75, 0.5),
                Some(rot(-25.0, 0.0, -sx * 25.0)),
            ),
            0.12,
        ));
    }
    f.apply_ops(&ops);
    let mut ops = Vec::new();
    // mouth: a wide slot, open, with a lower jaw and two hooked side jaws
    ops.push(sub(e(0.0, -2.1, -1.0, v(1.25, 1.35, 0.36), Some(rot(-6.0, 0.0, 0.0))), 0.12));
    ops.push(add(e(0.0, -1.25, -1.55, v(1.1, 1.35, 0.42), Some(rot(14.0, 0.0, 0.0))), 0.15));
    for x in [-0.75, -0.25, 0.25, 0.75] {
        ops.push(add(
            tube(&[l(x, -2.45 + 0.35 * x.abs(), -0.55), l(x, -2.5 + 0.35 * x.abs(), -1.05)], &[0.3, cfg.pick(0.2, 0.42)], 2),
            0.05,
        ));
    }
    for sx in [-1.0, 1.0] {
        let rt = cfg.pick(0.25, 0.52);
        ops.push(add(
            tube(
                &[l(sx * 1.35, -0.7, -0.8), l(sx * 1.85, -1.8, -1.0), l(sx * 1.6, -2.8, -1.15), l(sx * 0.75, -3.3, -1.2)],
                &[0.62, 0.55, 0.42, rt],
                5,
            ),
            0.12,
        ));
        ops.push(sub(Sphere(l(sx * 1.25, -1.05, 0.5), 0.52 * G), 0.08));
        ops.push(add(Sphere(l(sx * 1.2, -1.12, 0.5), 0.55 * G), 0.03)); // eye
        ops.push(add(tube(&[l(sx * 0.75, -1.45, 0.95), l(sx * 1.25, -0.95, 1.18), l(sx * 1.7, -0.25, 0.95)], &[0.3, 0.38, 0.32], 5), 0.08)); // brow
        ops.push(add(tube(&[l(sx * 1.0, -1.45, 0.1), l(sx * 1.45, -1.05, -0.08), l(sx * 1.65, -0.5, 0.15)], &[0.2, 0.24, 0.2], 5), 0.06)); // lower lid
        ops.push(sub(Sphere(l(sx * 0.42, -2.9, 0.2), 0.2 * G), 0.06)); // nostril
    }
    for (y, z) in [(-1.7, 0.72), (-1.2, 1.12)] {
        // wrinkles over the nose
        ops.push(sub(
            tube(&[l(-0.6, y + 0.1, z - 0.05), l(0.0, y - 0.1, z + 0.12), l(0.6, y + 0.1, z - 0.05)], &[0.1, 0.14, 0.1], 5),
            0.06,
        ));
    }
    // antennae: the right one reaches down to the shield, the left one is raised
    antenna(
        cfg,
        &mut ops,
        &[l(-0.7, -0.9, 1.2), l(-1.6, -1.8, 2.5), l(-3.6, -2.7, 2.4), l(-5.0, -3.0, 0.0), v(-6.0, -7.7, h + 2.05)],
        1.25,
        v(0.25, -0.9, 0.5),
    );
    antenna(
        cfg,
        &mut ops,
        &[l(0.7, -0.9, 1.2), l(1.2, -1.5, 3.1), l(2.4, -1.3, 5.0), l(4.3, -0.9, 5.8), l(5.9, -0.8, 4.7)],
        1.25,
        v(0.0, -0.9, 0.5),
    );
    f.apply_ops(&ops);
}

/// Tail curling up over the rump: lapped rings, then two broad paddle blades with veins.
fn tail(cfg: &Cfg, ops: &mut Vec<Op>, sp: &Back) {
    let (p, t) = (sp.p[0], -sp.t[0]);
    let pts = vec![
        p - t * 0.6,
        p + t * 1.4 + v(0.0, 0.0, 0.1),
        p + t * 2.6 + v(0.1, 0.0, 1.8),
        p + t * 2.3 + v(0.2, 0.0, 4.0),
        p + t * 1.2 + v(0.2, 0.0, 5.7),
    ];
    let qq = spline(&pts, 20);
    let s = arclen(&qq);
    let x = s.iter().map(|&a| a / s[s.len() - 1]).collect::<Vec<_>>();
    let r: Vec<f64> = s
        .iter()
        .zip(&x)
        .map(|(&s, &x)| {
            let ring = modulo(s / 0.95, 1.0);
            1.25 - 0.68 * x + 0.17 * (1.0 - ring) * step(0.0, 0.12, ring)
        })
        .collect();
    for i in (0..qq.len() - 1).step_by(8) {
        ops.push(add(Tube::new(&qq[i..i + 9], &r[i..i + 9], true), if i == 0 { 0.3 } else { 0.03 }));
    }
    let (e, d) = (qq[qq.len() - 1], (qq[qq.len() - 1] - qq[qq.len() - 4]).unit());
    let side = d.cross(v(0.25, 1.0, 0.0)).unit();
    let th = cfg.pick(0.4, 0.58);
    for sg in [-1.0, 1.0] {
        let ax = (side * sg + d * 0.55).unit();
        let nr = ax.cross(side.cross(d)).unit();
        let nn = side.cross(d);
        let tw = (nn + nr * sg * 0.35).unit();
        let tw = (tw - ax * tw.dot(ax)).unit();
        let m = M3([tw.cross(ax), tw, ax]);
        let c = e + ax * 1.95;
        ops.push(add(Ellipsoid(c, v(1.15, th, 2.05), m), 0.12));
        ops.push(add(limb(&[e - d * 0.1, c, c + ax * 1.75], &[0.6, 0.5, 0.36], 4), 0.1));
        for vv in [-0.6, 0.1, 0.8] {
            // veins
            for q in [-1.0, 1.0] {
                let a = c + ax * vv;
                let b = a + m.0[0] * q * 0.72 + ax * 0.55;
                ops.push(add(limb(&[a + tw * 0.2, b + tw * 0.12], &[0.3, 0.27], 2), 0.05));
                ops.push(add(limb(&[a - tw * 0.2, b - tw * 0.12], &[0.3, 0.27], 2), 0.05));
            }
        }
    }
    ops.push(add(Sphere(e, 0.72), 0.12));
}

/// The meal: a round shield with rim, boss, rivets and planks, bitten at the edge and holed; half a sword.
fn iron(cfg: &Cfg, h: f64, seed: u64) -> Vec<Op> {
    let c = v(-5.5, -5.9, h + 0.95);
    let mm = rot(16.0, -14.0, 25.0);
    let (n1, n2) = (Arc::new(Noise3::new(0.8, seed + 4)), Arc::new(Noise3::new(0.35, seed + 5)));
    let thick = cfg.pick(0.85, 1.1);
    let func_ = move |p: V3| {
        let [x, y, z] = (mm.inv(p - c)).0;
        let (r, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let (n, m) = (n1.at(p), n2.at(p));
        let dome = 0.32 * (1.0 - (r / 3.6).powi(2));
        let plank = 0.13 * (1.0 - (modulo((x + 0.45) / 0.9, 1.0) - 0.5).abs() / 0.09).clamp(0.0, 1.0) * f64::from(r > 1.2);
        let rim = 0.24 * (-((r - 3.25) / 0.24).powi(4)).exp();
        let boss = (1.15f64.powi(2) - r * r).max(0.0).sqrt() * 0.95;
        let flange = 0.16 * f64::from(r < 1.5);
        let rivet = 0.2 * (1.0 - ((r - 3.22).powi(2) + (r * (modulo(a * 6.0 / PI, 1.0) - 0.5) * PI / 6.0).powi(2)) / 0.06).clamp(0.0, 1.0);
        let top = dome + 0.25 - plank * 0.8 + rim * 1.2 + boss.max(flange) + rivet + 0.025 * m;
        let mut d = smax((z - (top - thick) / 2.0).abs() - (top + thick) / 2.0, r - 3.55 - 0.05 * n, 0.12);
        // bites out of the edge, and holes rusted through
        for (bx, by, br) in [(-1.4, -3.5, 1.25), (0.5, -3.75, 0.95), (3.3, 1.5, 0.95), (1.75, -1.6, 0.42), (-2.15, 0.9, 0.38)] {
            d = smax(d, br + 0.05 * m + 0.08 * n - ((x - bx).powi(2) + (y - by).powi(2)).sqrt(), 0.08);
        }
        d * 0.8
    };
    let mut ops = vec![add(Func(func_, c - V3::splat(4.2), c + V3::splat(4.2)), 0.0)];
    // sword: hilt whole, blade eaten to a ragged stump
    let (a, e) = (v(4.0, -7.9, h + 0.62), v(0.93, 0.32, 0.02).unit());
    let sd = v(-e[1], e[0], 0.0);
    let rm = M3([e, sd, e.cross(sd)]);
    let w = |x: f64, y: f64, z: f64| a + rm * v(x, y, z);
    ops.push(add(Cuboid(w(-2.0, 0.0, 0.0), v(2.1, 0.62, cfg.pick(0.32, 0.5)), 0.14, rm), 0.05));
    ops.push(sub(Cone(w(-4.0, 0.0, 0.42), w(-0.2, 0.0, 0.42), 0.18, 0.18), 0.06));
    ops.push(add(limb(&[w(0.0, -1.65, 0.1), w(0.05, 0.0, 0.12), w(0.0, 1.65, 0.1)], &[0.4, 0.36, 0.4], 4), 0.05));
    ops.push(add(limb(&[w(0.0, 0.0, 0.1), w(2.1, 0.0, 0.1)], &[0.36, 0.36], 3), 0.05));
    ops.push(add(Ellipsoid(w(2.5, 0.0, 0.12), v(0.56, 0.56, 0.45), rm), 0.05));
    for x in [0.6, 1.0, 1.4, 1.8] {
        ops.push(add(Ring(w(x, 0.0, 0.1), e.unit(), 0.34, 0.12), 0.03));
    }
    for (x, y, r) in [(-4.1, 0.35, 0.55), (-3.3, -0.75, 0.42), (-2.3, 0.75, 0.36), (-1.3, -0.72, 0.3), (-3.0, 0.15, 0.24)] {
        ops.push(sub(Cone(w(x, y, -0.6), w(x, y, 0.9), r, r), 0.05));
    }
    // flakes of rust
    let mut rng = Rng::new(seed);
    for (bx, by, n) in [(-1.6, -8.9, 9), (0.8, -7.2, 7), (-9.2, -1.6, 5)] {
        for _ in 0..n {
            let q = v(bx + rng.normal(0.0, 0.75), by + rng.normal(0.0, 0.55), h + 0.42);
            if q[0].hypot(q[1]) < 10.8 {
                let z = rng.uniform(0.28, 0.5);
                ops.push(add(
                    Cuboid(q, v(z, z * 0.75, 0.24), 0.08, rot(rng.uniform(-25.0, 25.0), rng.uniform(-25.0, 25.0), rng.uniform(0.0, 180.0))),
                    0.04,
                ));
            }
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 53;
    let d = DIAM;
    let (rm, top, r_top) = base_dims(d);
    let mut f = Field::new(v(-rm - 0.3, -rm - 0.3, top - 0.7), v(rm + 0.3, rm + 0.3, top + 17.0), cfg.vox(0.09));
    let sp = Back::new(top);
    shell(cfg, &mut f, &sp, seed);
    let mut ops = Vec::new();
    for (t, sx, k, a, ft, fw, r) in [
        (0.74, -1.0, v(-5.6, -2.0, 6.6), v(-6.4, -1.6, 2.6), v(-6.9, -1.2, 0.5), v(-0.6, -1.0, 0.0), 1.0),
        (0.76, 1.0, v(4.8, -4.2, 6.5), v(5.5, -5.0, 2.6), v(5.9, -5.0, 0.5), v(0.45, -1.0, 0.0), 1.0),
        (0.26, -1.0, v(-3.0, 5.4, 6.8), v(-4.8, 7.0, 2.7), v(-5.2, 7.2, 0.5), v(-1.0, -0.2, 0.0), 1.08),
        (0.26, 1.0, v(7.4, 3.0, 6.6), v(8.6, 4.0, 2.7), v(8.8, 3.9, 0.5), v(1.0, -0.6, 0.0), 1.08),
    ] {
        let j = sp.at(t);
        let (p0, u, s, ww) = (sp.p[j], sp.u[j], sp.side[j], sp.w[j]);
        let out = if s[0] * sx > 0.0 { s } else { -s };
        leg(
            cfg,
            &mut ops,
            p0 + out * ww * 0.72 - u * 0.75,
            k + v(0.0, 0.0, top - 0.6),
            a + v(0.0, 0.0, top),
            ft + v(0.0, 0.0, top - 0.2),
            fw,
            r,
        );
    }
    tail(cfg, &mut ops, &sp);
    f.apply_ops(&ops);
    head(cfg, &mut f, &sp, top);
    f.apply_ops(&iron(cfg, top, seed));
    let grow = cfg.pick(0.035, 0.08);
    f.map(|_, d| d - grow); // grow thin edges over the minimum feature
    f.map(|p, d| d.max(top - 0.5 - p[2]));
    f.map(|p, d| if p[2] < top + 0.8 { d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.2)) } else { d });
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (rm - 0.1)));
    let base = textured_base(d, Style::Flagstone, seed, cfg)?;
    let out = base.union(&f.to_solid()?);
    let fig_top = out.bounding_box().map_or(0.0, |b| b.max()[2]) - top; // -> info
    let solid = out;
    Ok(Built { pieces: vec![("", solid)], info: vec![("fig_top", fig_top)] })
}
