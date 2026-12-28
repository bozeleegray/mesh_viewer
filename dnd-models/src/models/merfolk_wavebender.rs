//! Merfolk Wavebender, Medium, 25 mm base: a merfolk sea-mage risen out of the swell on her own tail, drawing one long
//! ribbon of water out of the sea. It climbs past her lowered left palm, sweeps round behind her shoulders and breaks over
//! her raised right hand in a crest of foam claws.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, V3, interp, linspace, modulo, rot, v};
use crate::kits::common::grain;
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::monster::imp::Panel;
use crate::kits::monster::membrane::polyline;
use crate::kits::monster::num::{Cells, arclen, gradient};
use crate::kits::robed;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, FAR, Field, Func, Local, Op, Prim, Ring, Sphere, add, smin, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const W: f64 = 0.75; // water level above the base top
const TAIL: [V3; 7] = [
    v(0.6, 1.35, 9.0),
    v(0.6, 1.55, 6.6),
    v(0.2, 1.5, 4.2),
    v(-1.6, 2.0, 2.2),
    v(-4.2, 3.9, 1.5),
    v(-6.2, 5.3, 3.0),
    v(-6.5, 5.5, 5.8),
];
const TAIL_R: [f64; 7] = [2.3, 2.3, 2.0, 1.75, 1.3, 0.95, 0.68];
/// Where tail and ribbon break the surface: x, y, ripple start.
const ENTRY: [V3; 3] = [v(0.0, 1.6, 3.6), v(-5.9, 5.1, 2.0), v(7.4, -4.6, 1.8)];
/// Height of overlapping scales at arc length s (growing toward the fluke) and angle a; n scales round.
fn scales(s: f64, a: f64, n: f64, pitch: f64, amp: f64) -> f64 {
    let q = s / pitch;
    let k = q.floor();
    let fr = q - k;
    let across = 2.0 * modulo(n * a / (2.0 * PI) + 0.5 * modulo(k - 1.0, 2.0), 1.0) - 1.0;
    let lip = 0.92 * (1.0 - across.powi(2)).clamp(0.0, 1.0).sqrt(); // rounded rim of the scale one row up
    amp * (if fr < lip { (1.0 + fr) / 1.95 } else { fr / 1.95 })
}

/// Torso sections by height: half width, half depth, center.
struct Torso {
    rx: Pchip,
    ry: Pchip,
    cx: Pchip,
    cy: Pchip,
}

impl Torso {
    fn new() -> Torso {
        let z = [6.5, 8.6, 9.8, 11.3, 12.8, 14.2, 15.2, 16.0, 16.8, 18.6];
        let axis = [6.5, 8.6, 11.3, 13.5, 16.0, 18.6];
        let curve = |z: &[f64], r: &[f64]| Pchip::new(z.to_vec(), r.to_vec());
        Torso {
            rx: curve(&z, &[2.35, 2.6, 2.35, 1.78, 2.0, 2.3, 2.15, 1.25, 0.84, 0.82]),
            ry: curve(&z, &[2.2, 2.1, 1.8, 1.38, 1.55, 1.6, 1.35, 1.0, 0.84, 0.82]),
            cx: curve(&axis, &[0.55, 0.6, 0.3, -0.1, -0.1, -0.2]),
            cy: curve(&axis, &[1.5, 1.35, 0.7, 0.75, 0.8, 0.35]),
        }
    }
    /// Point on the torso at angle a (0 = front, positive toward her left).
    fn surf(&self, a: f64, z: f64, lift: f64) -> V3 {
        v(self.cx.at(z) + (self.rx.at(z) + lift) * a.sin(), self.cy.at(z) - (self.ry.at(z) + lift) * a.cos(), z)
    }
}

/// Her body in a bodice of scales.
fn torso(cfg: &Cfg, body: Torso) -> impl Prim + 'static {
    let cfg = *cfg;
    let (amp, n, pitch) = (cfg.pick(0.2, 0.24), cfg.pick(16.0, 11.0), cfg.pick(0.88, 1.3));
    let fn_ = move |p: V3| {
        let z = p[2].clamp(6.5, 18.6);
        let (rx, ry) = (body.rx.at(z), body.ry.at(z));
        let (x, y) = (p[0] - body.cx.at(z), p[1] - body.cy.at(z));
        let k0 = ((x / rx).powi(2) + (y / ry).powi(2)).sqrt() + 1e-06;
        let k1 = ((x / rx.powi(2)).powi(2) + (y / ry.powi(2)).powi(2)).sqrt() + 1e-06;
        let d = k0 * (k0 - 1.0) / k1;
        let a = (x / rx).atan2(-y / ry);
        let neck = 14.15 + 0.5 * (1.5 * a).sin().abs() - 0.5 * (-(a / 0.35).powi(2)).exp();
        let clad = ((neck - p[2]) / 0.12).clamp(0.0, 1.0);
        let d = d - clad * (0.12 + scales(20.0 - p[2], a, n, pitch, amp));
        // spine
        let d = d + (if y > 0.0 { 0.1 * (-(x / 0.35).powi(2)).exp() } else { 0.0 }) * ((p[2] - 14.2) / 0.5).clamp(0.0, 1.0);
        (d * 0.8).max(6.6 - p[2]).max(p[2] - 17.6)
    };
    Func(fn_, v(-3.4, -2.4, 6.6), v(4.0, 4.6, 17.6))
}

/// Tail: a tube with overlapping scales, by the nearest point of its axis.
fn scaled_tube(pts: &[V3], rs: &[f64], amp: f64, n: f64, pitch: f64) -> (impl Prim + 'static, Vec<V3>) {
    let line = spline(pts, 40);
    let q = line.clone();
    let l = arclen(&q);
    let knots = linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>();
    let r = linspace(0.0, 1.0, q.len()).map(|t| interp(t, &knots, rs)).collect::<Vec<_>>();
    let mut u = v(0.0, -1.0, 0.0);
    let frames = gradient(&q).into_iter().map(|t| {
        // parallel transport, so the rows do not twist
        let t = t.unit();
        u = (u - t * u.dot(t)).unit();
        M3([t, u, t.cross(u)])
    });
    let frames = frames.collect::<Vec<_>>();
    let near = Cells::new(&q, 0.5);
    let m = V3::splat(rs.iter().copied().fold(0.0, f64::max) + amp + 0.1);
    let (lo, hi) = q.iter().fold((q[0], q[0]), |(a, b), &p| (a.min(p), b.max(p)));
    let fn_ = move |p: V3| {
        let [(i, dist)] = near.nearest_within::<1>(p, 4.0);
        if !dist.is_finite() {
            return f64::from(FAR);
        }
        let V3([t, u, w]) = frames[i].inv(p - q[i]);
        let end = if i == 0 || i == q.len() - 1 { t.abs() } else { 0.0 };
        (v(u, w, end).len() - r[i] - scales(l[i] + t, w.atan2(u), n, pitch, amp * (r[i] / 1.4).clamp(0.55, 1.0))) * 0.85
    };
    (Func(fn_, lo - m, hi + m), line)
}

/// Fin: panels between rays from the roots to the tips, each ray a tapering spine.
fn fan(cfg: &Cfg, roots: &[V3], tips: &[V3], t: f64, hint: V3, scallop: f64, ray: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    for i in 0..tips.len() - 1 {
        let edge = |i: usize| polyline(&[roots[i], tips[i]]);
        ops.extend(Panel::new(edge(i), edge(i + 1), t, scallop, 0.0, hint, false).ops(cfg, (7, 4)));
    }
    for (r, q) in roots.iter().copied().zip(tips.iter().copied()) {
        ops.push(add(Cone(r, q + (q - r).unit() * 0.25, cfg.pick(ray + 0.06, 0.62), cfg.pick(0.34, 0.54)), 0.12));
    }
    ops
}

fn sea(seed: u64) -> impl Prim {
    let (n1, n2) = (Noise2::new(3.4, seed), Noise2::new(1.1, seed + 1));
    let fn_ = move |p: V3| {
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let mut h = W + 0.16 * n1.at(p[0], p[1]) + 0.05 * n2.at(p[0], p[1]);
        for V3([x, y, r0]) in ENTRY.iter().copied() {
            let q = ((p[0] - x).powi(2) + (p[1] - y).powi(2)).sqrt() + 0.3 * n1.at(p[0] + 9.0, p[1]);
            h = h + 0.2 * (2.0 * PI * (q - r0) / 1.7).cos() * (-(q - r0).max(0.0) / 2.4).exp() * (q / r0).clamp(0.0, 1.0);
            h = h + 0.75 * (-((q - 0.62 * r0).max(0.0) / 0.8).powi(2)).exp(); // the water heaped up round it
        }
        let fade = ((11.5 - r) / 1.3).clamp(0.0, 1.0);
        (p[2] - ((h + 0.25) * fade * fade * (3.0 - 2.0 * fade) - 0.25)) * 0.6
    };
    Func(fn_, v(-11.6, -11.6, -0.7), v(11.6, 11.6, 2.6))
}

/// Branching coral twig.
fn coral(cfg: &Cfg, base: V3, d: V3, ln: f64, rng: &mut Rng, r: f64, depth: usize) -> Vec<Op> {
    let (base, d) = (base, d.unit());
    let tip = base + d * ln;
    let r1 = (r * 0.85).max(cfg.pick(0.36, 0.55));
    let mut ops = vec![add(Cone(base, tip, r, r1), 0.12), add(Sphere(tip, r1 * 1.12), 0.08)];
    if depth > 0 {
        let sd = d.cross(rng.normal3(0.0, 1.0)).unit();
        for [g, u] in [[-1.0, 0.5], [1.0, 0.72]] {
            ops.extend(coral(cfg, base + d * ln * u, d * 0.75 + sd * g * 0.8, ln * 0.55, rng, r1, depth - 1));
        }
    }
    ops
}

fn fish(cfg: &Cfg, c: V3, rz: f64, tilt: f64, s: f64) -> Vec<Op> {
    let mm = Local { c: c, r: rot(0.0, 0.0, rz) * rot(0.0, tilt, 0.0), s: s }; // swims along local +x
    let t = cfg.pick(0.34, 0.52) / s;
    let mut ops = vec![
        add(mm.ell(v(0.0, 0.0, 0.0), v(1.55, 0.62, 0.8), M3::ID), 0.0),
        add(mm.cone(v(-1.2, 0.0, 0.0), v(-1.9, 0.0, 0.0), 0.42, 0.36), 0.2),
    ];
    for g in [-1.0, 1.0] {
        ops.push(add(mm.ell(v(-2.4, 0.0, g * 0.52), v(0.85, t, 0.42), rot(0.0, g * 42.0, 0.0)), 0.1));
        ops.push(sub(mm.sphere(v(0.95, g * 0.56, 0.18), 0.17), 0.03));
        ops.push(sub(mm.cone(v(0.5, g * 0.72, 0.45), v(0.5, g * 0.72, -0.4), 0.1, 0.1), 0.04));
    }
    ops.push(add(mm.ell(v(-0.1, 0.0, 0.8), v(0.75, t, 0.5), rot(0.0, -14.0, 0.0)), 0.12));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1143;
    let (_, hh, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let body = Torso::new();
    let surf = |a: f64, z: f64, lift: f64| body.surf(a, z, lift);
    let mut f = Field::new(v(-r_top, -r_top, -0.7), v(r_top, r_top, 28.5), cfg.vox(0.088));
    let ft = cfg.pick(0.62, 1.0); // fin thickness
    // tail and torso
    let (tail, qq) = scaled_tube(&TAIL, &TAIL_R, cfg.pick(0.22, 0.26), cfg.pick(15.0, 11.0), cfg.pick(0.95, 1.35));
    f.add(tail, 0.0);
    f.add(torso(cfg, Torso::new()), 0.12);
    for s in [-1.0, 1.0] {
        f.add(Ellipsoid(surf(s * 0.52, 13.15, -0.42), v(0.92, 0.8, 0.9), M3::ID), 0.45); // bust under the scales
        // collarbone
        f.add(
            limb(&[surf(s * 0.18, 15.75, -0.1), surf(s * 0.9, 15.6, 0.0), v(s * 2.2 - 0.1, 0.75, 15.35)], &[0.3, 0.32, 0.36], 4),
            0.3,
        );
    }
    // fluke: two rayed lobes in the plane across the radius
    let (e, td) = (qq[qq.len() - 1], (qq[qq.len() - 1] - qq[qq.len() - 12]).unit());
    let sd = v(0.62, 0.78, 0.0).unit();
    let nr = td.cross(sd);
    for g in [-1.0, 1.0] {
        let tips = [v(0.35, 2.3, 0.0), v(1.7, 4.8, 0.2), v(3.2, 4.5, 0.4), v(3.9, 2.6, 0.6)]
            .into_iter()
            .map(|V3([x, z, b])| e + sd * g * x + td * z + nr * b)
            .collect::<Vec<_>>();
        f.apply_ops(&fan(
            cfg,
            &[e + sd * g * 0.12, e + sd * g * 0.2, e + sd * g * 0.25, e + sd * g * 0.2 - td * 0.35],
            &tips,
            ft,
            nr,
            0.12,
            0.4,
        ));
    }
    f.add(Sphere(e, 0.82), 0.3);
    // hip fins, swept back
    for s in [-1.0, 1.0] {
        let b = vec![surf(s * 1.6, 9.2, -0.2), surf(s * 1.65, 8.3, -0.2), surf(s * 1.7, 7.4, -0.2)];
        let tp = vec![b[0] + v(s * 1.7, 1.6, 0.3), b[1] + v(s * 2.3, 1.8, -1.2), b[2] + v(s * 1.6, 1.3, -2.0)];
        f.apply_ops(&fan(cfg, &b, &tp, ft, v(0.0, -1.0, 0.0), 0.14, 0.4));
    }
    // dorsal fin down the back of the tail
    let bk = vec![v(0.6, 3.5, 8.3), v(0.6, 3.7, 7.0), v(0.45, 3.6, 5.6), v(0.2, 3.4, 4.4)];
    f.apply_ops(&fan(
        cfg,
        &bk,
        &bk.iter()
            .copied()
            .zip([v(0.0, 1.1, 0.0), v(0.0, 2.0, -0.7), v(0.0, 1.8, -1.0), v(0.0, 1.0, -0.9)].into_iter())
            .map(|(p, o)| p + o)
            .collect::<Vec<_>>(),
        ft,
        v(1.0, 0.0, 0.0),
        0.12,
        0.4,
    ));
    // arms
    let sh = Pair([v(-2.35, 0.95, 14.95), v(2.2, 0.95, 14.8)]);
    let el = Pair([v(-5.3, 0.6, 16.6), v(4.6, -0.3, 12.0)]);
    let wr = Pair([v(-5.6, -1.4, 20.0), v(5.6, -4.0, 11.9)]);
    for s in [-1.0, 1.0] {
        f.add(limb(&[sh[s], (sh[s] + el[s]) / 2.0, el[s]], &[1.05, 0.88, 0.72], 6), 0.5);
        f.add(limb(&[el[s], el[s] * 0.65 + wr[s] * 0.35, wr[s]], &[0.72, 0.78, 0.5], 6), 0.25);
        let d = (wr[s] - el[s]).unit();
        let o = if s < 0.0 { v(0.75 * s, 0.6, 0.3) } else { v(0.55, 0.15, -0.9) };
        let o = (o - d * o.dot(d)).unit();
        let at = |u: f64, r: f64| el[s] + (wr[s] - el[s]) * u + o * r;
        f.apply_ops(&fan(
            cfg,
            &[at(0.05, 0.4), at(0.3, 0.4), at(0.62, 0.3)],
            &[at(-0.35, 1.9), at(0.05, 2.2), at(0.5, 1.4)],
            ft,
            d.cross(o),
            0.14,
            0.4,
        ));
        f.add(Ring(at(0.84, 0.0), d.unit(), 0.56, cfg.pick(0.3, 0.42)), 0.08); // bracelet
        let mid = sh[s] + (el[s] - sh[s]) * 0.5;
        f.add(Ring(mid, (el[s] - sh[s]).unit(), 0.86, cfg.pick(0.3, 0.42)), 0.08);
    }
    // head
    let head = Local { c: v(-0.25, -0.05, 19.0), r: rot(0.0, 0.0, 10.0) * rot(4.0, -7.0, 0.0), s: 1.0 };
    f.add(Cone(surf(0.0, 15.6, -0.9), head.p(v(0.0, 0.45, -0.8)), 0.84, 0.8), 0.3);
    for s in [-1.0, 1.0] {
        // neck cords
        f.add(Cone(surf(s * 0.2, 15.7, -0.15), head.p(v(s * 1.0, 0.2, -1.2)), 0.27, 0.3), 0.25);
    }
    let mut hf = Field::new(head.c - V3::splat(3.2), head.c + V3::splat(3.2), f.h);
    hf.apply_ops(&robed::head_ops(cfg, &head));
    let reach = V3::splat(2.9);
    f.add(Func(|p: V3| hf.sample(p), head.c - reach, head.c + reach), 0.15);
    f.add(robed::hair_cap(cfg, &head), 0.03);
    // hair: streaming back and toward her left, as if under water
    let n = cfg.choose(13, 8);
    for i in 0..4 {
        let b = -0.75 + 0.5 * i as f64;
        f.add(
            limb(
                &[
                    head.p(v(1.3 * b.sin(), 0.6 + 1.3 * b.cos(), 0.6)),
                    head.p(v(1.5 * b.sin(), 0.8 + 1.4 * b.cos(), -1.2)),
                    v(1.5 * b, 3.3, 15.4),
                    v(1.4 * b + 0.5, 3.9, 13.4),
                    v(1.1 * b + 1.3, 4.4, 11.6),
                ],
                &[0.9, 0.95, 0.9, 0.8, 0.55],
                6,
            ),
            0.4,
        );
    }
    for i in 0..n {
        let b = -1.25 + 2.5 * i as f64 / (n as f64 - 1.0);
        let (ph, dp) = (rng.uniform(0.0, 6.28), 0.45 * (i % 2) as f64);
        let mut pp =
            vec![head.p(v(1.65 * b.sin(), 0.45 + 1.8 * b.cos(), 1.0)), head.p(v(2.0 * b.sin(), 0.6 + 1.95 * b.cos(), -0.8))];
        for (j, z) in [16.2, 14.4, 12.6, 10.9, 9.7].into_iter().enumerate() {
            pp.push(v(
                1.75 * b * (1.0 - 0.06 * j as f64) + 0.12 * j as f64 * j as f64 + 0.22 * (1.5 * j as f64 + ph).sin(),
                3.75 + 0.45 * j as f64 * (1.0 + 0.1 * j as f64) + dp - 0.35 * b * b,
                z + 0.8 * (i % 3) as f64 * j as f64 / 4.0,
            ));
        }
        pp.push(pp[pp.len() - 1] + v(0.3 + 0.2 * b, 0.45, -1.1 - 0.35 * (i % 2) as f64));
        let r = cfg.pick(rng.uniform(0.4, 0.5), 0.62);
        f.add(limb(&pp, &[vec![r; 6], vec![cfg.pick(0.4, 0.58), cfg.pick(0.33, 0.52)]].concat(), 5), 0.08);
    }
    for s in [-1.0, 1.0] {
        // a lock before each ear, lying on the collarbone
        f.add(
            limb(
                &[
                    head.p(v(s * 1.35, -0.35, 1.2)),
                    head.p(v(s * 1.75, -0.35, -0.2)),
                    head.p(v(s * 1.75, -0.2, -1.9)),
                    surf(s * 1.0, 15.3, 0.3),
                    surf(s * 0.85, 13.9, 0.5),
                    surf(s * 1.0, 12.6, 0.55),
                ],
                &[vec![cfg.pick(0.42, 0.58); 4], vec![cfg.pick(0.4, 0.56), cfg.pick(0.33, 0.52)]].concat(),
                5,
            ),
            0.12,
        );
        let r0 = head.p(v(s * 1.6, 0.1, -0.3)); // fin ears
        f.apply_ops(&fan(
            cfg,
            &[r0; 3],
            &[head.p(v(s * 3.1, 1.3, 1.5)), head.p(v(s * 3.5, 1.3, 0.2)), head.p(v(s * 2.8, 0.9, -1.0))],
            ft,
            v(0.0, -1.0, 0.0),
            0.2,
            0.4,
        ));
    }
    // crown of coral
    let ring = |a: f64, up: f64| head.p(v(1.86 * a.sin(), 0.42 - 1.98 * a.cos(), 1.35 + 0.25 * a.cos() + up));
    f.add(limb(&linspace(0.0, 2.0 * PI, 33).map(|a| ring(a, 0.0)).collect::<Vec<_>>(), &vec![cfg.pick(0.33, 0.48); 33], 2), 0.06);
    let up = head.r * v(0.0, 0.0, 1.0);
    for [a, ln] in [[0.55_f64, 1.7_f64], [-0.55, 1.7], [1.35, 1.9], [-1.35, 1.9], [2.3, 1.6], [-2.3, 1.6]] {
        let out = head.r * v(a.sin(), -a.cos(), 0.0);
        f.apply_ops(&coral(cfg, ring(a, 0.0), up + out * 0.35, ln, &mut rng, cfg.pick(0.42, 0.56), cfg.choose(1, 0)));
    }
    f.add(Cone(ring(0.0, 0.0), ring(0.0, 1.9), cfg.pick(0.5, 0.6), cfg.pick(0.36, 0.54)), 0.12);
    f.add(Sphere(ring(0.0, 0.1) + head.r * v(0.0, -0.2, 0.0), 0.52), 0.03);
    // necklace of pearls with a shell, belt of pearls with a shell clasp
    let m = cfg.choose(13, 9);
    for i in 0..m {
        let a = -1.25 + 2.5 * i as f64 / (m as f64 - 1.0);
        f.add(Sphere(surf(a, 15.45 - 0.75 * (a * 1.2).cos(), 0.05), cfg.pick(0.31, 0.44)), 0.04);
    }
    let m = cfg.choose(26, 17);
    for i in 0..m {
        let a = 2.0 * PI * i as f64 / m as f64;
        f.add(Sphere(surf(a, 9.6 - 0.75 * a.cos(), 0.22), cfg.pick(0.4, 0.5)), 0.06);
    }
    for [z0, r] in [[14.35_f64, 0.85_f64], [8.75, 1.15]] {
        // scallop shells
        let c = surf(0.0, z0, 0.2);
        for j in 0..5 {
            let a = (-60.0 + 30.0 * j as f64).to_radians();
            f.add(
                Cone(
                    c + v(0.0, 0.0, 0.35 * r),
                    c + v(r * a.sin(), -0.12, 0.35 * r - r * 1.15 * a.cos()),
                    0.26 * r + 0.04,
                    cfg.pick(0.3, 0.42) * r.max(1.0),
                ),
                0.06,
            );
        }
    }
    // the ribbon of water: strands twisting round one another along the sweep
    let path = vec![
        v(7.3, -4.8, 0.2),
        v(7.7, -4.7, 4.0),
        v(7.9, -4.0, 8.0),
        v(9.0, -0.8, 11.6),
        v(7.2, 4.6, 14.2),
        v(1.8, 7.4, 16.4),
        v(-4.4, 6.6, 18.8),
        v(-8.6, 2.6, 21.6),
        v(-8.4, -2.2, 24.4),
        v(-5.4, -4.6, 25.4),
        v(-3.2, -5.2, 24.0),
    ];
    let cc = spline(&path.iter().copied().map(|p| p).collect::<Vec<_>>(), 6);
    let tt = gradient(&cc).into_iter().map(V3::unit).collect::<Vec<_>>();
    let (mut uu, mut fr) = (v(0.0, 1.0, 0.0), Vec::new());
    for t in tt.iter().copied() {
        uu = (uu - t * uu.dot(t)).unit();
        fr.push([uu, t.cross(uu)]);
    }
    let w = linspace(0.0, 1.0, cc.len()).collect::<Vec<_>>();
    let size = w.iter().map(|&w| interp(w, &[0.0, 0.1, 0.3, 0.75, 1.0], &[1.6, 1.05, 0.9, 1.0, 0.62])).collect::<Vec<_>>();
    f.add(limb(&cc, &size.iter().map(|r| r * 0.72).collect::<Vec<_>>(), 2), 0.5);
    let ns = cfg.choose(5, 4);
    for j in 0..ns {
        let ph = 2.0 * PI * j as f64 / ns as f64;
        let pp = (0..cc.len())
            .map(|i| cc[i] + (fr[i][0] * (ph + 7.5 * w[i]).cos() + fr[i][1] * (ph + 7.5 * w[i]).sin()) * size[i] * 0.72)
            .collect::<Vec<_>>();
        f.add(limb(&pp, &size.iter().map(|r| f64::max(r * 0.46, cfg.pick(0.32, 0.5))).collect::<Vec<_>>(), 2), 0.12);
    }
    for i in (16..cc.len() - 6).step_by(5) {
        // spray leaping off the outer side
        let mut o = (cc[i].zip(v(1.0, 1.0, 0.0), |a, b| a * b) + v(0.0, 0.0, 4.0)).unit();
        if cc[i][0].hypot(cc[i][1]) > 9.0 {
            o = (v(-0.2 * cc[i][0] / 9.0, -0.2 * cc[i][1] / 9.0, 1.0) + tt[i] * 0.8).unit();
        }
        let a = cc[i] + o * size[i] * 0.8;
        let b = a + (o + tt[i] * 0.9).unit() * 1.3;
        f.add(limb(&[a - o * 0.4, a + o * 0.5, b], &[0.6, cfg.pick(0.42, 0.55), cfg.pick(0.36, 0.52)], 3), 0.25);
        f.add(Sphere(b, cfg.pick(0.46, 0.58)), 0.08);
    }
    for (i0, sp, ln) in [(15, -1.0, 2.4), (11, 1.0, 2.6), (8, -0.8, 2.5), (5, 0.9, 2.3), (3, -0.2, 2.2), (1, 0.5, 1.7)] {
        // foam claws on the crest
        let (p, t) = (cc[cc.len() - i0], tt[cc.len() - i0]);
        let o = (v(0.0, 0.0, 1.0) - t * t[2]).unit() * 0.55 + t.cross(v(0.0, 0.0, 1.0)) * sp * 0.8;
        let q = p + (o + t * 0.6).unit() * ln * 0.7;
        f.add(
            limb(
                &[
                    p,
                    q,
                    q + (t + o * 0.1 - v(0.0, 0.0, 0.35)).unit() * ln * 0.55,
                    q + (t * 0.7 - v(0.0, 0.0, 1.1)).unit() * ln * 0.75,
                ],
                &[0.75, 0.6, cfg.pick(0.45, 0.56), cfg.pick(0.34, 0.52)],
                4,
            ),
            0.25,
        );
    }
    // hands: the right raised under the crest, the left palm down over the rising ribbon
    f.apply_ops(&robed::hand(cfg, wr[-1.0], v(-0.1, -0.35, 1.0), v(0.25, -1.0, 0.1), [28.0, 20.0, 26.0, 40.0], 0.22, 1.0, 1.0));
    f.apply_ops(&robed::hand(cfg, wr[1.0], v(0.45, -1.0, 0.12), v(0.45, -0.1, -1.0), [30.0, 24.0, 28.0, 38.0], 0.2, 1.0, -1.0));
    // the sea
    let mut g = Field::new(v(-r_top, -r_top, -0.7), v(r_top, r_top, 8.0), f.h);
    g.add(sea(seed), 0.0);
    for (V3([x, y, r0]), m) in ENTRY.iter().copied().zip([9, 7, 7]) {
        // splash crowns
        for j in 0..m {
            let a = 2.0 * PI * (j as f64 + rng.uniform(-0.2, 0.2)) / m as f64;
            let o = v(a.cos(), a.sin(), 0.0);
            let p = v(x, y, W + 0.2) + o * r0 * 0.82;
            let foot = p + o * 1.6;
            if foot[0].hypot(foot[1]) > 10.6 {
                continue;
            }
            let z = rng.uniform(1.1, 1.9);
            g.add(
                limb(
                    &[p, p + o * 0.55 + v(0.0, 0.0, z * 0.7), p + o * 1.3 + v(0.0, 0.0, z)],
                    &[0.75, 0.5, cfg.pick(0.36, 0.54)],
                    4,
                ),
                0.35,
            );
        }
    }
    let (rk, nz) = (v(-4.6, -6.6, 0.7), Arc::new(Noise3::new(1.2, seed)));
    for (c, ee, rz) in [
        (v(0.0, 0.0, 0.4), v(2.3, 1.7, 1.7), 25.0),
        (v(1.7, -0.7, -0.1), v(1.4, 1.2, 1.1), 0.0),
        (v(-1.9, 1.1, 0.0), v(1.3, 1.2, 1.2), 50.0),
    ] {
        g.add(Displace(Ellipsoid(rk + c, ee, rot(10.0, -8.0, rz)), grain([(0.22, &nz)]), 0.24), 0.2);
    }
    for (x, y, d, ln) in
        [(-0.9, 0.5, v(-0.35, 0.1, 1.0), 2.3), (0.3, 0.8, v(0.3, 0.2, 1.0), 1.9), (-2.2, 1.2, v(-0.5, 0.1, 1.0), 1.5)]
    {
        g.apply_ops(&coral(cfg, rk + v(x, y, 1.5), d, ln, &mut rng, cfg.pick(0.5, 0.62), cfg.choose(2, 1)));
    }
    let sc = rk + v(0.75, -1.1, 1.5); // starfish on the rock
    let tn = v(0.3, -0.75, 1.0).unit();
    let t1 = tn.cross(v(0.0, 1.0, 0.0)).unit();
    let t2 = tn.cross(t1);
    for j in 0..5 {
        let a = 2.0 * PI * j as f64 / 5.0 + 0.3;
        g.add(Cone(sc, sc + (t1 * a.cos() + t2 * a.sin()) * 1.35 - tn * 0.25, 0.46, cfg.pick(0.31, 0.5)), 0.12);
    }
    let sh_c = v(2.4, -9.0, W + 0.25); // scallop washed up on the swell
    for j in 0..7 {
        let a = (-66.0 + 22.0 * j as f64).to_radians();
        g.add(
            Cone(sh_c + v(0.0, 0.8, 0.05), sh_c + v(1.35 * a.sin(), 0.8 - 1.7 * a.cos(), 0.3), 0.3, cfg.pick(0.33, 0.46)),
            0.08,
        );
    }
    let fc = v(5.3, 6.6, 4.9); // leaping fish on a spout
    g.add(limb(&[v(4.0, 8.4, 0.4), v(4.0, 8.4, 1.7), v(4.4, 7.8, 3.7)], &[1.15, 0.65, 0.5], 6), 0.4);
    g.apply_ops(&fish(cfg, fc, -52.0, -35.0, 1.2));
    let top = g.lo[2] + g.h * (g.n[2] as f64 - 0.5);
    f.map(|p, d| if p[2] < top { smin(d, g.sample(p), 0.15) } else { d });
    f.floor(-0.55);
    f.within(r_top - 0.12);
    f.fill_voids();
    let head_top = head.p(v(0.0, 0.3, 2.35))[2];
    let m = bevel_base(25.0, cfg).union(&f.to_solid()?.translate(0.0, 0.0, hh));
    let m = largest(m);
    figure(m.simplify(cfg.vox(0.004)), &[("head_top", head_top)])
}
