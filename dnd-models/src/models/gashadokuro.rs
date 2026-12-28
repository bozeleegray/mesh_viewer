//! Gashadokuro, Large, 50 mm base: the "starving skeleton" of Japanese folklore, a giant made from the
//! gathered bones of those who died unburied. It bursts waist-deep out of a mass grave, leaning over the
//! viewer: the left hand is planted with its fingers dug into the soil, the right swings down over its head,
//! and the jaw gapes. The human skulls on the mound are about a third of the width of its own.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, V3, basis, interp, linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::monster::num::{cumsum, interp3};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const PIT: [f64; 2] = [0.0, 9.5];
/// Height of the soil above the base top at (x, y).
struct Ground {
    r_out: f64,
    furrows: Vec<[[f64; 2]; 2]>,
    noise: [Noise2; 3],
    /// Broken plates of soil: center, closeness to the hole, lift and tilt.
    plates: Vec<([f64; 2], f64, f64, [f64; 2])>,
}

impl Ground {
    fn new(seed: u64, r_out: f64, furrows: Vec<[[f64; 2]; 2]>) -> Ground {
        let mut rng = Rng::new(seed);
        let noise = [Noise2::new(4.5, seed), Noise2::new(1.3, seed + 1), Noise2::new(0.55, seed + 2)];
        let g = arange(-26.0, 26.1, 4.6).collect::<Vec<_>>();
        let mut ps = Vec::new();
        for &x in &g {
            for &y in &g {
                ps.push([x + rng.uniform(-1.6, 1.6), y + rng.uniform(-1.6, 1.6)]);
            }
        }
        let near =
            ps.iter().map(|p| (1.0 - ((p[0] - PIT[0]).hypot(p[1] - PIT[1]) - 6.0) / 15.0).clamp(0.0, 1.0)).collect::<Vec<_>>();
        let lift = near.iter().map(|n| n * rng.uniform(0.2, 1.5)).collect::<Vec<_>>();
        // the inner edge of each plate is thrown up, so it slopes away from the hole
        let slope = near.iter().map(|n| n * rng.uniform(0.12, 0.42)).collect::<Vec<_>>();
        let plates = (0..ps.len())
            .map(|i| {
                let e = [ps[i][0] - PIT[0], ps[i][1] - PIT[1]];
                let d = e[0].hypot(e[1]).max(1e-6);
                let tilt = e.map(|e| -e / d * slope[i] + rng.normal(0.0, 0.07) * near[i]);
                (ps[i], near[i], lift[i], tilt)
            })
            .collect();
        Ground { r_out, furrows, noise, plates }
    }

    fn at(&self, x: f64, y: f64) -> f64 {
        let [n1, n2, n3] = &self.noise;
        let w = [x + 0.45 * n2.at(x, y), y + 0.45 * n2.at(y + 9.0, x)];
        let (mut a, mut b, mut i) = (f64::MAX, f64::MAX, 0);
        for (j, (p, ..)) in self.plates.iter().enumerate() {
            let d = (w[0] - p[0]).hypot(w[1] - p[1]);
            if d < a {
                (a, b, i) = (d, a, j);
            } else if d < b {
                b = d;
            }
        }
        let (p, near, lift, tilt) = self.plates[i];
        let mut h = lift + (x - p[0]) * tilt[0] + (y - p[1]) * tilt[1];
        h -= (0.25 + 1.1 * near) * (1.0 - (b - a) / (0.55 + 0.9 * near)).clamp(0.0, 1.0) * (near * 6.0 + 0.35).clamp(0.0, 1.0);
        h += 2.6 * (-((x - PIT[0]).hypot(y - PIT[1]) / 6.6).powi(4)).exp(); // the mound pushed up round the waist
        h += 0.3 + 0.2 * n1.at(x, y) + 0.12 * n2.at(x, y) + 0.05 * n3.at(x, y);
        for [p0, p1] in &self.furrows {
            // soil dragged up by the fingers
            let e = [p1[0] - p0[0], p1[1] - p0[1]];
            let t = (((x - p0[0]) * e[0] + (y - p0[1]) * e[1]) / (e[0] * e[0] + e[1] * e[1])).clamp(0.0, 1.0);
            let dd = (x - p0[0] - t * e[0]).hypot(y - p0[1] - t * e[1]);
            h += -0.75 * (-(dd / 0.5).powi(2)).exp() * t + 0.4 * (-((dd - 1.05) / 0.4).powi(2)).exp();
        }
        let fade = ((self.r_out - x.hypot(y)) / 1.4).clamp(0.0, 1.0);
        h.max(-0.35) * fade - 0.15 * (1.0 - fade)
    }
}

/// Shaft with a waist, slightly bowed, and a pair of condyles at each end.
fn long_bone(a: V3, b: V3, r: f64, bow: V3, ends: f64, k: f64) -> Vec<Op> {
    let (a, b, bow) = (a, b, bow);
    let t = linspace(0.0, 1.0, 13).collect::<Vec<_>>();
    let qq = t.iter().copied().map(|u| a + (b - a) * u + bow * (PI * u).sin()).collect::<Vec<_>>();
    let rs = t.iter().copied().map(|u| r * (1.0 + 0.55 * (2.0 * u - 1.0).abs().powi(5))).collect::<Vec<_>>();
    let mut ops = vec![add(Tube::new(&qq, &rs, false), k)];
    let mm = basis(b - a, v(0.3, 0.2, 1.0));
    for (c, sg) in [(a, 1.0), (b, -1.0)] {
        for sx in [-1.0, 1.0] {
            ops.push(add(Sphere(c + mm * v(sx * r * 0.75, 0.0, sg * r * 0.3), r * ends * 0.72), k));
        }
    }
    ops
}

/// Point on an ellipsoid: u = azimuth from the face (deg), v = elevation (deg).
fn ell_pt(c: V3, rad: V3, u: f64, vv: f64) -> V3 {
    let (u, vv) = (u.to_radians(), vv.to_radians());
    v(c[0] + rad[0] * u.sin() * vv.cos(), c[1] - rad[1] * u.cos() * vv.cos(), c[2] + rad[2] * vv.sin())
}

/// The giant's skull, about 11 mm wide. Local frame: face towards -y, z up.
fn skull(cfg: &Cfg, c: V3, mm: M3, gape: f64) -> Vec<Op> {
    let c = c;
    let pp = |p: V3| c + mm * p;
    let ee = |p: V3, r: V3, rr: Option<M3>| Ellipsoid(pp(p), r, rr.map_or(mm, |rr| mm * rr));
    let tt = |pts: Vec<V3>, rs: Vec<f64>, n: usize| {
        Tube::new(
            &spline(&pts, n).into_iter().map(|q| pp(q)).collect::<Vec<_>>(),
            &linspace(0.0, 1.0, n * (pts.len() - 1) + 1)
                .map(|t| interp(t, &linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>(), &rs))
                .collect::<Vec<_>>(),
            false,
        )
    };
    let (cc, cr) = (v(0.0, 1.4, 1.6), v(5.3, 6.6, 5.2));
    let mut ops = vec![
        add(ee(cc, cr, None), 0.0),
        add(ee(v(0.0, 5.0, 0.4), v(3.8, 3.2, 3.4), None), 1.5),
        add(ee(v(0.0, -3.6, -2.6), v(3.2, 2.7, 3.4), None), 1.0),
    ];
    for s in [-1.0, 1.0] {
        ops.push(sub(ee(v(s * 6.7, -2.6, 0.4), v(2.0, 3.2, 2.7), None), 1.0)); // temple
    }
    // bone behind the sockets and the forehead down to the brows
    ops.push(add(ee(v(0.0, -1.7, -1.2), v(4.5, 2.6, 2.8), None), 0.6));
    ops.push(add(ee(v(0.0, -2.9, 1.6), v(4.3, 2.75, 1.9), None), 0.8));
    for s in [-1.0, 1.0] {
        ops.push(add(
            tt(
                vec![v(s * 0.5, -5.7, 0.7), v(s * 2.2, -5.9, 1.45), v(s * 4.0, -4.7, 1.1), v(s * 4.6, -3.5, -0.3)],
                vec![0.6, 0.75, 0.75, 0.65],
                5,
            ),
            0.9,
        ));
        ops.push(add(
            tt(vec![v(s * 4.6, -3.5, -0.3), v(s * 4.3, -4.3, -1.8), v(s * 2.9, -5.3, -2.7)], vec![0.65, 0.8, 0.9], 5),
            0.8,
        ));
        ops.push(add(
            tt(
                vec![v(s * 4.2, -4.3, -2.0), v(s * 5.3, -2.6, -2.2), v(s * 5.5, -0.6, -1.9), v(s * 4.9, 1.2, -1.4)],
                vec![0.8, 0.62, 0.6, 0.85],
                5,
            ),
            0.3,
        ));
        ops.push(add(ee(v(s * 4.1, 2.6, -2.6), v(1.1, 1.3, 1.8), None), 0.6));
    }
    ops.push(add(Cone(pp(v(0.0, -5.5, 0.3)), pp(v(0.0, -6.9, -1.5)), 0.62, 0.5), 0.4)); // nasal bones
    for s in [-1.0, 1.0] {
        ops.push(sub(ee(v(s * 2.25, -5.7, -0.75), v(1.5, 2.8, 1.3), Some(rot(0.0, s * 16.0, s * 12.0))), 0.25));
        ops.push(sub(ee(v(s * 0.42, -6.5, -2.75), v(0.6, 1.9, 1.05), Some(rot(0.0, s * 16.0, 0.0))), 0.15));
        ops.push(sub(ee(v(s * 2.9, -5.4, -4.1), v(0.9, 0.9, 0.7), None), 0.5)); // hollow cheek under the arch
    }
    // sutures and a hole broken in the crown, with cracks running from it
    let mut grooves = vec![
        (-100..101)
            .step_by(8)
            .enumerate()
            .map(|(i, u)| ell_pt(cc, cr, u as f64, 52.0 + 5.0 * (i % 2) as f64 - 0.012 * u as f64 * u as f64 * 0.4))
            .collect::<Vec<_>>(),
        (20..122)
            .step_by(5)
            .enumerate()
            .map(|(i, vv)| {
                ell_pt(cc, cr, if vv < 90 { 180.0 } else { 0.0 }, if vv < 90 { vv as f64 } else { 180.0 - vv as f64 })
                    + v(0.35 * (-1.0_f64).powf(i as f64), 0.0, 0.0)
            })
            .collect::<Vec<_>>(),
    ];
    let hc = ell_pt(cc, cr, -42.0, 48.0);
    for [du, dv] in [[-34.0, -20.0], [22.0, -24.0], [38.0, 14.0], [-20.0, 28.0]] {
        grooves.push(
            linspace(0.0, 1.0, 6)
                .enumerate()
                .map(|(i, t)| ell_pt(cc, cr, -42.0 + du * t + (if i % 2 == 1 { 4.0 } else { -4.0 }), 48.0 + dv * t))
                .collect::<Vec<_>>(),
        );
    }
    for g in grooves.iter() {
        ops.push(sub(
            Tube::new(
                &g.iter().copied().map(|q| pp(q)).collect::<Vec<_>>(),
                &[vec![0.2; g.len() - 1], vec![0.12]].concat(),
                false,
            ),
            0.05,
        ));
    }
    for [dx, dy, dz, r] in [[0.0, 0.0, 0.0, 1.25], [0.9, 0.5, -0.1, 0.85], [-0.7, -0.8, -0.2, 0.8], [0.1, 1.2, 0.2, 0.7]] {
        ops.push(sub(Sphere(pp(hc + v(dx, dy, dz)), r), 0.0));
    }
    // upper teeth on a gum arch (fewer, thicker teeth in FDM mode)
    let (nt, tr) = (cfg.choose(10, 8), cfg.pick(0.43, 0.56));
    let arch = |a: f64, w: f64, d: f64, y: f64| [w * a.sin(), y - d * a.cos()];
    ops.push(add(
        tt(
            linspace(-1.5, 1.5, 7)
                .map(|a| {
                    let [x, y] = arch(a, 2.6, 2.9, -3.3);
                    v(x, y, -4.6)
                })
                .collect::<Vec<_>>(),
            vec![0.7, 0.7],
            5,
        ),
        0.8,
    ));
    for i in 0..nt {
        let a = (i as f64 - (nt as f64 - 1.0) / 2.0) * (3.0 / nt as f64);
        let [x, y] = arch(a, 2.8, 3.15, -3.5);
        let ll = if [nt / 2 - 2, nt / 2 + 1].contains(&i) { 1.25 } else { 0.95 }; // the eye teeth are longer
        ops.push(add(Ellipsoid(pp(v(x, y, -5.7)), v(tr, tr, ll + 0.15), mm * rot(0.0, 0.0, a.to_degrees())), 0.08));
    }
    // lower jaw, hinged behind the cheek arch
    let piv = v(0.0, 0.9, -2.2);
    let rj = rot(gape, 0.0, 0.0);
    let jt = |p: V3| pp(piv + rj * (p - piv));
    let tj = |pts: Vec<V3>, rs: Vec<f64>, n: usize| {
        Tube::new(
            &spline(&pts, n).into_iter().map(|q| jt(q)).collect::<Vec<_>>(),
            &linspace(0.0, 1.0, n * (pts.len() - 1) + 1)
                .map(|t| interp(t, &linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>(), &rs))
                .collect::<Vec<_>>(),
            false,
        )
    };
    for s in [-1.0, 1.0] {
        ops.push(add(
            tj(vec![v(s * 4.6, 0.9, -2.0), v(s * 4.5, 0.6, -4.2), v(s * 4.2, -0.2, -6.4)], vec![0.8, 0.8, 1.0], 5),
            0.3,
        ));
        ops.push(add(
            tj(vec![v(s * 4.4, -0.9, -3.0), v(s * 4.3, -0.7, -5.0), v(s * 4.1, -0.8, -6.6)], vec![0.55, 0.75, 1.0], 5),
            0.4,
        ));
        ops.push(add(
            tj(
                vec![v(s * 4.2, -0.2, -6.5), v(s * 3.6, -3.0, -7.2), v(s * 2.2, -5.6, -7.6), v(0.0, -6.6, -7.7)],
                vec![1.0, 0.95, 0.95, 1.05],
                5,
            ),
            0.3,
        ));
        ops.push(add(tj(vec![v(s * 3.7, -1.8, -6.6), v(s * 2.9, -4.4, -6.7), v(0.0, -6.2, -6.7)], vec![0.65, 0.7, 0.7], 5), 0.4));
    }
    ops.push(add(Ellipsoid(jt(v(0.0, -6.9, -8.2)), v(1.5, 0.9, 0.9), mm * rj), 0.5));
    for i in 0..nt {
        let a = (i as f64 - (nt as f64 - 1.0) / 2.0) * (3.0 / nt as f64);
        let [x, y] = arch(a, 2.65, 3.0, -3.2);
        ops.push(add(
            Ellipsoid(
                jt(v(x, y, -5.8)),
                v(tr, tr, if [nt / 2 - 2, nt / 2 + 1].contains(&i) { 1.15 } else { 0.9 }),
                mm * rj * rot(0.0, 0.0, a.to_degrees()),
            ),
            0.08,
        ));
    }
    ops
}

/// A human skull, about 3.6 mm wide.
fn small_skull(c: V3, mm: M3, s: f64) -> Vec<Op> {
    let c = c;
    let pp = |p: V3| c + mm * (p * s);
    let ee = |p: V3, r: V3| Ellipsoid(pp(p), r * s, mm);
    let mut ops =
        vec![add(ee(v(0.0, 0.4, 0.4), v(1.75, 2.15, 1.7)), 0.15), add(ee(v(0.0, -1.2, -0.9), v(1.15, 0.95, 1.15)), 0.35)];
    for sx in [-1.0, 1.0] {
        ops.push(add(Cone(pp(v(sx * 1.0, -1.65, -0.75)), pp(v(sx * 1.55, -0.3, -0.65)), 0.42 * s, 0.42 * s), 0.2));
    }
    for sx in [-1.0, 1.0] {
        ops.push(sub(ee(v(sx * 0.72, -1.75, -0.15), v(0.52, 1.0, 0.48)), 0.08));
    }
    ops.push(sub(ee(v(0.0, -2.1, -0.95), v(0.28, 0.6, 0.4)), 0.05));
    for x in [-0.6, -0.2, 0.2, 0.6] {
        // gaps between the teeth
        ops.push(sub(Cone(pp(v(x, -2.15, -1.45)), pp(v(x, -2.0, -2.2)), 0.1 * s, 0.1 * s), 0.0));
    }
    ops
}

/// Humerus, radius and ulna. fold: direction the point of the elbow faces.
fn arm(sh: V3, el: V3, wr: V3, fold: V3) -> Vec<Op> {
    let fold = fold.unit();
    let mut ops = vec![add(Sphere(sh, 1.75), 0.3)];
    ops.extend(long_bone(sh, el, 1.0, fold * 0.5, 1.75, 0.25));
    let mm = basis(wr - el, fold);
    let side = mm.0[0] * 1.05;
    ops.push(add(Cone(el + fold * 0.6, el + fold * 1.5 - (wr - el).unit() * 0.7, 1.1, 0.85), 0.3)); // point of the elbow
    ops.extend(long_bone(el + side * 0.8, wr + side * 0.75, 0.68, side * 0.75, 1.55, 0.25));
    ops.extend(long_bone(el - side * 0.8, wr - side * 0.75, 0.68, -side * 0.5, 1.55, 0.25));
    ops
}

/// Bony hand. palm: direction the palm faces; side = +-1 puts the thumb on +-(fwd x palm).
/// curls: per finger, bend (deg) towards the palm at the knuckle and the two finger joints.
/// Returns the ops and the finger tips.
fn hand(
    cfg: &Cfg,
    wr: V3,
    fwd: V3,
    palm: V3,
    side: f64,
    curls: &[V3],
    spread: f64,
    thumb: [f64; 2],
    s: f64,
) -> (Vec<Op>, Vec<V3>) {
    let mm = basis(fwd, palm); // columns: across, palm, forward
    let aa = mm.0[0] * side;
    let (nn, ff) = (mm.0[1], mm.0[2]);
    let (mut ops, mut tips) = (Vec::new(), Vec::new());
    for (_, [u, vv]) in
        [[-1.35, 0.5], [0.0, 0.4], [1.35, 0.5], [-1.7, 1.75], [-0.6, 1.7], [0.6, 1.7], [1.7, 1.75]].into_iter().enumerate()
    {
        ops.push(add(Ellipsoid(wr + (aa * u + ff * vv) * s, v(0.95, 0.9, 0.85) * s, mm), 0.12));
    }
    let k = 0.12;
    let r0 = cfg.r_feature(0.6 * s);
    for i in 0..4 {
        let x = 1.5 - i as f64; // index finger first, beside the thumb
        let ang = (spread * x / 1.5).to_radians();
        let d = ff * ang.cos() + aa * ang.sin();
        let ll = [4.9, 3.7, 2.6, 2.2].map(|l| l * s * [0.95, 1.05, 0.98, 0.8][i]);
        let mut p = wr + (aa * x * 1.15 + ff * 2.2 - nn * 0.25) * s;
        let mut bend = 0.0;
        for j in 0..4 {
            if j > 0 {
                bend += curls[i][j - 1].to_radians();
            }
            let q = p + (d * bend.cos() + nn * bend.sin()) * ll[j];
            if j < 3 {
                let r = r0 * v(1.0, 0.98, 0.92)[j];
                let t = linspace(0.0, 1.0, 7).collect::<Vec<_>>();
                ops.push(add(
                    Tube::new(
                        &t.iter().copied().map(|z| p + (q - p) * z).collect::<Vec<_>>(),
                        &t.iter().copied().map(|z| r * (0.98 + 0.35 * (2.0 * z - 1.0).abs().powi(3))).collect::<Vec<_>>(),
                        false,
                    ),
                    k,
                ));
                ops.push(add(Sphere(q, r * 1.36), k));
            } else {
                ops.push(add(Cone(p, q, r0 * 1.05, cfg.tip(0.2)), k)); // claw
                tips.push(q);
            }
            p = q;
        }
    }
    let [ta, tb] = thumb;
    let mut d = (ff * ta.cos() + aa * ta.sin() + nn * 0.35).unit();
    let mut p = wr + (aa * 1.9 + ff * 1.2) * s;
    for (j, ll) in [3.6, 3.0, 2.4].into_iter().enumerate() {
        let q = p + d * ll * s;
        if j < 2 {
            ops.push(add(Cone(p, q, r0 * 1.1, r0), k));
            ops.push(add(Sphere(q, r0 * 1.4), k));
        } else {
            ops.push(add(Cone(p, q, r0 * 1.05, cfg.tip(0.2)), k));
        }
        p = q;
        d = (d + nn * tb * 0.6 + ff * 0.35).unit();
    }
    tips.push(p);
    (ops, tips)
}

/// Spine, ribcage and shoulder girdle. Returns ops and the shoulder joints.
fn torso(cfg: &Cfg, hh: f64) -> (Vec<Op>, Pair<V3>) {
    let mut ops = Vec::new();
    let dense = spline(
        &[
            v(0.0, 9.5, hh - 0.5),
            v(0.0, 10.9, hh + 5.0),
            v(0.0, 10.8, hh + 10.5),
            v(0.0, 9.0, hh + 16.0),
            v(0.0, 5.2, hh + 20.6),
            v(0.0, 0.6, hh + 22.6),
            v(0.0, -2.6, hh + 23.6),
        ],
        24,
    );
    let dense = dense;
    let s = [vec![0.0], cumsum(&dense.windows(2).map(|w| (w[1] - w[0]).len()).collect::<Vec<_>>())].concat();
    let at = |u: f64| interp3(u, &s, &dense);
    let pitch = 1.75;
    let n = (s[s.len() - 1] / pitch) as usize;
    let mut vert = Vec::new();
    for i in 0..n + 1 {
        let q = at(i as f64 * pitch);
        let t = (at(i as f64 * pitch + 0.4) - at(i as f64 * pitch - 0.4)).unit();
        let mut fwd = v(1.0, 0.0, 0.0).cross(t).unit();
        if fwd[1] > 0.0 {
            fwd = -fwd;
        }
        vert.push((q, t, fwd));
    }
    ops.push(add(
        Tube::new(&dense.iter().copied().step_by(3).collect::<Vec<_>>(), &vec![0.95; dense.len().div_ceil(3)], false),
        0.1,
    ));
    let top = n - 4; // last vertebra that carries ribs; the rest are the neck
    for (i, (q, t, fwd)) in vert.iter().copied().enumerate() {
        let mm = M3([v(1.0, 0.0, 0.0), t.cross(v(1.0, 0.0, 0.0)), t]);
        let r = 1.75 - 0.6 * i as f64 / n as f64;
        ops.push(add(Ellipsoid(q + fwd * 0.3, v(r, r * 0.9, 0.78), mm), 0.08));
        let ll = if i <= top { 2.5 } else { 1.7 };
        ops.push(add(Cone(q - fwd * 0.7, q - fwd * (0.8 + ll) - t * 0.9, 0.62, cfg.r_feature(0.42)), 0.15));
        for sx in [-1.0, 1.0] {
            ops.push(add(Cone(q, q + v(sx * (r + 0.9), 0.0, 0.0) - fwd * 0.6, 0.6, cfg.r_feature(0.48)), 0.15));
        }
    }
    // sternum
    let (s0, s1) = (v(0.0, -2.6, hh + 17.4), v(0.0, -0.9, hh + 9.0));
    let st = linspace(0.0, 1.0, 9).map(|u| s0 + (s1 - s0) * u - v(0.0, 0.8 * (PI * u).sin(), 0.0)).collect::<Vec<_>>();
    for dx in [-0.55, 0.55] {
        ops.push(add(
            Tube::new(
                &st.iter().copied().map(|p| p + v(dx, 0.0, 0.0)).collect::<Vec<_>>(),
                &[0.95, 0.85, 0.65, 0.7, 0.75, 0.75, 0.7, 0.6, 0.5],
                false,
            ),
            0.25,
        ));
    }
    ops.push(add(Cone(st[st.len() - 1], st[st.len() - 1] + v(0.0, 0.4, -1.5), 0.6, cfg.r_feature(0.4)), 0.2));
    let ww = [4.6, 6.3, 7.5, 8.3, 8.7, 8.8, 8.5, 7.9, 7.0];
    for sx in [-1.0, 1.0] {
        for (j, w) in ww.iter().copied().enumerate() {
            let (q, _t, fwd) = vert[top - j];
            let fwd = (fwd * 0.3 + v(0.0, -0.94, -0.34) * 0.7).unit(); // near-parallel, so the ribs stay apart in front
            let t = fwd.cross(v(1.0, 0.0, 0.0));
            let loc = |x: f64, f: f64, u: f64| q + v(sx * x, 0.0, 0.0) + fwd * f + t * u;
            let free = j > 4; // the lower ribs end short of the breastbone
            let mut e = st[((0.4 + j as f64 * 1.85).round_ties_even() as usize).min(8)] + v(sx * 0.9, 0.0, 0.0);
            let diam = if !free { (e - q).dot(fwd) } else { 9.6 - 0.9 * (j as f64 - 5.0) };
            if free {
                e = loc(w * (0.42 + 0.08 * (j as f64 - 5.0)), diam * 0.98, -1.6);
            }
            let a = loc(w * 0.99, diam * 0.5, -1.0);
            let mut b = loc(w * 0.8, diam * 0.84, -1.7);
            if !free {
                b[2] = 0.45 * b[2] + 0.55 * (e[2] - 0.5);
            }
            let mut qq = spline(&[loc(0.5, -0.3, 0.0), loc(w * 0.48, -1.35, 0.1), loc(w * 0.88, diam * 0.12, -0.45), a, b, e], 7);
            let f = match (sx < 0.0, j) {
                (true, 3) => Some(0.66),
                (false, 6) => Some(0.6),
                _ => None,
            };
            if let Some(f) = f {
                qq.truncate((qq.len() as f64 * f) as usize);
            }
            let r = cfg.r_feature(0.5);
            let mut rs = vec![r; qq.len()];
            if f.is_some() {
                let n = rs.len();
                rs[n - 1] = cfg.tip(0.25);
            }
            let up = linspace(0.0, 1.0, qq.len()).map(|u| t * 0.24 * (1.0 - 0.7 * u.powi(2))).collect::<Vec<_>>();
            ops.push(add(
                Tube::new(&qq.iter().copied().zip(up.iter().copied()).map(|(p, d)| p + d).collect::<Vec<_>>(), &rs, false),
                0.1,
            ));
            ops.push(add(
                Tube::new(&qq.iter().copied().zip(up.iter().copied()).map(|(p, d)| p - d).collect::<Vec<_>>(), &rs, false),
                0.1,
            ));
            ops.push(add(Sphere(qq[8], r * 1.35), 0.2)); // angle of the rib
        }
    }
    // shoulder blades and collarbones
    let sh = Pair([v(-10.2, 3.2, hh + 21.6), v(10.2, 2.4, hh + 19.2)]);
    for sx in [-1.0, 1.0] {
        let g = sh[sx] + v(-sx * 1.3, 0.8, 0.2);
        let p1 = v(sx * 3.4, 9.2, hh + 19.8 + (if sx < 0.0 { 0.8 } else { 0.0 }));
        let p2 = v(sx * 5.4, 12.9, hh + 11.8 + (if sx < 0.0 { 0.8 } else { 0.0 }));
        let rr = cfg.r_feature(0.5);
        for [a, b, c] in [[g, p1, p2]] {
            for u in linspace(0.0, 1.0, 11) {
                // plate: a fan of overlapping rods
                ops.push(add(Cone(a, b + (c - b) * u, rr * 1.2, rr), 0.25));
            }
            ops.push(add(Tube::new(&[a, b, c, a], &[rr * 1.5, rr * 1.35, rr * 1.35, rr * 1.5], false), 0.2));
        }
        let out = v(0.0, 1.1, 0.7);
        let acr = sh[sx] + v(sx * 0.3, 0.4, 1.9);
        ops.push(add(
            Tube::new(
                &spline(&[p1 + (p2 - p1) * 0.22, (g + p1) / 2.0 + out, acr], 6),
                &linspace(0.6, 0.85, 13).collect::<Vec<_>>(),
                false,
            ),
            0.3,
        ));
        ops.push(add(
            Tube::new(
                &spline(
                    &[s0 + v(sx * 1.0, 0.0, 0.5), s0 + v(sx * 4.2, -0.9, 1.8), (s0 + acr) / 2.0 + v(sx * 2.2, 0.6, 1.4), acr],
                    7,
                ),
                &[[vec![0.95; 4], vec![0.75; 13]].concat(), vec![0.9; 5]].concat(),
                false,
            ),
            0.3,
        ));
        ops.push(add(Sphere(g, 1.3), 0.4));
    }
    // hip bones breaking through the mound
    for sx in [-1.0, 1.0] {
        ops.push(add(
            Tube::new(
                &spline(
                    &[
                        v(sx * 1.6, 11.6, hh + 3.0),
                        v(sx * 4.4, 12.4, hh + 5.6),
                        v(sx * 6.9, 9.8, hh + 5.9),
                        v(sx * 7.3, 6.6, hh + 4.6),
                        v(sx * 6.3, 5.0, hh + 2.4),
                    ],
                    7,
                ),
                &[[vec![0.8; 5], vec![0.95; 20]].concat(), vec![0.8; 4]].concat(),
                false,
            ),
            0.3,
        ));
        for u in linspace(0.0, 1.0, 9) {
            let p =
                v(sx * 4.4, 12.4, hh + 5.6) * (1.0 - u) + v(sx * 7.3, 6.6, hh + 4.9) * u + v(sx * 1.2, 0.3, 0.0) * (PI * u).sin();
            ops.push(add(Cone(p, v(sx * 3.2, 9.4, hh + 0.8), 0.65, 0.8), 0.4));
        }
    }
    (ops, sh)
}

fn props(cfg: &Cfg, gg: &Ground, hh: f64, rng: &mut Rng) -> Vec<Op> {
    let mut ops = Vec::new();
    let zz = |x: f64, y: f64| hh + gg.at(x, y);
    // human skulls: on the mound, and rolled down from it
    for [x, y, yaw, pit, rol, s] in [
        [-4.6, 3.6, -20.0, 10.0, 14.0, 1.05],
        [4.4, 3.2, 28.0, -6.0, -12.0, 1.0],
        [-0.2, 1.2, 4.0, 14.0, 8.0, 1.1],
        [-9.4, 6.4, -58.0, 0.0, 20.0, 1.0],
        [9.6, 7.4, 64.0, 8.0, -10.0, 1.05],
        [-7.4, 15.2, 215.0, 6.0, 0.0, 1.0],
        [2.4, 17.2, 172.0, 10.0, 12.0, 1.05],
        [8.4, 14.6, 130.0, 0.0, -14.0, 1.0],
        [-8.6, -2.6, -36.0, -12.0, 34.0, 1.0],
        [5.0, -4.6, 18.0, -4.0, -24.0, 1.05],
        [19.0, 4.2, 40.0, 0.0, 26.0, 1.0],
    ] {
        ops.extend(small_skull(v(x, y, zz(x, y) + 1.25), rot(pit, rol, yaw), s));
    }
    // long bones, half sunk
    let r = cfg.r_feature(0.44);
    for [x, y, a, ll, lift] in [
        [-2.6_f64, 4.8_f64, 60.0_f64, 5.4_f64, 1.5_f64],
        [2.4, 4.4, -50.0, 5.6, 1.4],
        [-7.0, 9.0, 100.0, 5.0, 1.0],
        [7.2, 10.4, 75.0, 5.2, 0.9],
        [0.4, 14.4, 10.0, 6.0, 1.0],
        [-4.6, 13.8, -40.0, 5.2, 0.8],
        [5.0, 15.8, 35.0, 5.0, 0.4],
        [-12.6, 2.2, 28.0, 5.4, 0.2],
        [0.8, -2.8, 15.0, 5.6, 0.2],
        [13.6, 11.6, -28.0, 5.4, 0.2],
        [-3.8, -7.6, -32.0, 5.4, 0.1],
        [-1.8, 19.2, 8.0, 5.2, 0.1],
        [17.6, -1.0, 80.0, 4.8, 0.1],
    ] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0) * ll / 2.0;
        let (mut p, mut q) = (v(x, y, 0.0) - d, v(x, y, 0.0) + d);
        p[2] = zz(p[0], p[1]) + 0.25 + lift * 0.3;
        q[2] = zz(q[0], q[1]) + 0.25;
        ops.extend(long_bone(p, q, r, v(0.0, 0.0, 0.0), 1.65, 0.1));
    }
    // rib bones standing in the mound
    for (x, y, a) in [(-6.0_f64, 5.6_f64, 200.0_f64), (6.4, 5.2, -20.0), (-6.8, 12.6, 150.0)] {
        let c = v(x, y, zz(x, y) - 0.4);
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        ops.push(add(
            Tube::new(
                &linspace(0.0, 1.5, 9).map(|u| c + d * 1.8 * u.sin() * 0.8 + v(0.0, 0.0, 3.0 * u / 1.2)).collect::<Vec<_>>(),
                &linspace(0.62, r, 9).collect::<Vec<_>>(),
                false,
            ),
            0.1,
        ));
    }
    // five-ring gravestone, toppled at the front right
    let (gx, gy) = (-14.6, -11.6);
    let z0 = zz(gx, gy);
    let bb = |c: V3, e: V3, rrr: M3, rr: f64| add(Cuboid(c, e, rr, rrr), 0.05);
    let r0 = rot(5.0, -7.0, 24.0);
    let c0 = v(gx, gy, z0 + 0.9);
    ops.push(bb(c0 + r0 * v(0.0, 0.0, -0.6), v(3.0, 3.0, 1.0), r0, 0.18));
    ops.push(bb(c0 + r0 * v(0.0, 0.0, 1.7), v(2.2, 2.2, 1.6), r0, 0.18));
    for k in 0..4 {
        // a character cut in each face of the cube (decorative)
        let rk = r0 * rot(0.0, 0.0, 90.0 * k as f64);
        for [a, b] in [
            [[-0.7, 2.5], [0.7, 2.5]],
            [[0.0, 2.8], [0.0, 0.8]],
            [[-0.8, 1.7], [0.8, 1.7]],
            [[-0.15, 1.6], [-0.8, 0.8]],
            [[0.15, 1.6], [0.8, 0.8]],
        ] {
            ops.push(sub(Cone(c0 + rk * v(a[0], -2.25, a[1]), c0 + rk * v(b[0], -2.25, b[1]), 0.2, 0.2), 0.0));
        }
    }
    ops.push(add(Ellipsoid(c0 + r0 * v(0.2, 0.1, 4.6), v(2.05, 2.05, 1.7), r0), 0.05));
    // its fallen roof and finial
    let (rx, ry) = (-19.0, -4.8);
    let r1 = rot(28.0, 14.0, 70.0);
    let c1 = v(rx, ry, zz(rx, ry) + 0.9);
    for u in linspace(0.0, 1.0, 24) {
        let e = 2.5 - 1.5 * u.powf(0.6);
        ops.push(bb(c1 + r1 * v(0.0, 0.0, -0.5 + 1.9 * u), v(e, e, 0.42), r1, 0.12));
    }
    for a in [45.0_f64, 135.0, 225.0, 315.0] {
        // upturned corners
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        ops.push(add(Cone(c1 + r1 * (d * 2.2 + v(0.0, 0.0, -0.4)), c1 + r1 * (d * 3.1 + v(0.0, 0.0, 0.35)), 0.6, 0.5), 0.3));
    }
    let (fx, fy) = (-10.0, -17.6);
    let zf = zz(fx, fy);
    ops.push(add(Ellipsoid(v(fx, fy, zf + 0.7), v(1.35, 1.35, 1.1), rot(70.0, 0.0, 40.0)), 0.1));
    ops.push(add(Cone(v(fx - 0.6, fy - 0.5, zf + 0.8), v(fx - 1.7, fy - 1.3, zf + 0.9), 0.95, 0.35), 0.2));
    // wooden grave slats behind, notched like a small pagoda
    for [x, y, hgt, rxx, ryy, rz, brk] in [
        [-15.4, 12.6, 13.0, -6.0, -9.0, 26.0, 0.0],
        [-11.8, 16.2, 10.6, 7.0, 6.0, 14.0, 0.0],
        [15.6, 14.4, 9.0, -9.0, 12.0, -34.0, 1.0],
    ] {
        let mm = rot(rxx, ryy, rz);
        let o = v(x, y, hh - 0.8);
        let th = cfg.pick(0.5, 0.62);
        ops.push(add(Cuboid(o + mm * v(0.0, 0.0, hgt / 2.0), v(1.25, th, hgt / 2.0), 0.12, mm), 0.05));
        if brk != 0.0 {
            for [dx, ll] in [[-0.8, 1.7], [0.0, 0.7], [0.75, 1.2]] {
                ops.push(add(Cone(o + mm * v(dx, 0.0, hgt - 0.4), o + mm * v(dx, 0.0, hgt + ll), th * 0.95, cfg.tip(0.25)), 0.1));
            }
        } else {
            ops.push(add(Cone(o + mm * v(0.0, 0.0, hgt - 0.3), o + mm * v(0.0, 0.0, hgt + 1.0), th * 1.3, th * 0.9), 0.3));
            for q in [0.9, 2.0, 3.1] {
                for sx in [-1.0, 1.0] {
                    ops.push(sub(
                        Cuboid(o + mm * v(sx * 1.4, 0.0, hgt - q), v(0.42, 1.0, 0.2), 0.0, mm * rot(0.0, sx * 18.0, 0.0)),
                        0.0,
                    ));
                }
            }
        }
        for q in arange(4.6, hgt - 1.6, 1.5).collect::<Vec<_>>() {
            // brushed characters (decorative)
            for [a, b] in [[[-0.5, 0.35], [0.5, 0.35]], [[0.0, 0.6], [0.0, -0.45]], [[-0.45, -0.25], [0.45, -0.1]]] {
                for sy in [-1.0, 1.0] {
                    ops.push(sub(
                        Cone(
                            o + mm * v(a[0], sy * (th + 0.05), hgt - q + a[1]),
                            o + mm * v(b[0], sy * (th + 0.05), hgt - q + b[1]),
                            0.15,
                            0.15,
                        ),
                        0.0,
                    ));
                }
            }
        }
        for dx in [-0.45, 0.4] {
            ops.push(add(Cone(o + mm * v(dx, 0.0, 0.6), o + v(dx * 2.6, 0.0, 0.6), 0.9, 1.1), 0.5));
        }
    }
    // samurai helmet lying at the front
    let (hx, hy) = (-2.6, -17.0);
    let mm = rot(-14.0, 10.0, -8.0);
    let c = v(hx, hy, zz(hx, hy) + 0.95);
    ops.push(add(Ellipsoid(c + mm * v(0.0, 0.0, 0.3), v(2.1, 2.4, 2.1), mm), 0.0));
    for a in (0..180).step_by(30) {
        // ribs of the bowl
        let d = v((a as f64).to_radians().cos(), (a as f64).to_radians().sin(), 0.0);
        ops.push(add(
            Tube::new(
                &linspace(0.2, PI - 0.2, 13)
                    .map(|t| {
                        c + mm * (v(0.0, 0.0, 0.3) + v(2.1, 2.4, 0.0).zip(d, |a, b| a * b) * t.cos() + v(0.0, 0.0, 2.1 * t.sin()))
                    })
                    .collect::<Vec<_>>(),
                &vec![0.2; 13],
                false,
            ),
            0.08,
        ));
    }
    ops.push(add(Sphere(c + mm * v(0.0, 0.0, 2.45), 0.5), 0.15));
    for j in 0..3 {
        // neck guard: three flaring lames, open at the face
        let rr = 2.3 + 0.42 * j as f64;
        ops.push(add(
            Tube::new(
                &linspace(-2.15, 2.15, 19)
                    .map(|t| c + mm * v(rr * t.sin(), rr * 1.1 * t.cos(), 0.2 - 0.55 * j as f64))
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.42, 0.52); 19],
                false,
            ),
            0.04,
        ));
    }
    // peak
    ops.push(add(
        Tube::new(
            &linspace(-0.9, 0.9, 9).map(|t| c + mm * v(2.2 * t.sin(), -2.75 * t.cos(), 0.35)).collect::<Vec<_>>(),
            &vec![0.42; 9],
            false,
        ),
        0.1,
    ));
    let rh = cfg.r_feature(0.36);
    for sx in [-1.0, 1.0] {
        // crescent crest
        ops.push(add(
            Tube::new(
                &spline(
                    &[
                        c + mm * v(0.0, -2.5, 0.9),
                        c + mm * v(sx * 1.6, -2.7, 1.5),
                        c + mm * v(sx * 2.7, -2.6, 2.9),
                        c + mm * v(sx * 3.0, -2.4, 4.8),
                    ],
                    5,
                ),
                &linspace(0.55, rh, 16).collect::<Vec<_>>(),
                false,
            ),
            0.1,
        ));
    }
    // sword stuck in the ground
    let (sxx, syy) = (-9.6, -7.8);
    let d = v(-0.22, 0.1, 1.0).unit();
    let o = v(sxx, syy, zz(sxx, syy) - 0.7);
    let mb = basis(d, v(1.0, 0.45, 0.0));
    let w = cfg.pick(0.36, 0.55);
    let pts = linspace(0.0, 8.4, 10).map(|u| o + d * u + mb.0[1] * 0.012 * (u - 4.0).powi(2)).collect::<Vec<_>>();
    for e in [-0.35, 0.0, 0.35] {
        ops.push(add(
            Tube::new(
                &pts.iter().copied().map(|p| p + mb.0[1] * e).collect::<Vec<_>>(),
                &vec![w * (if e != 0.0 { 0.85 } else { 1.0 }); 10],
                false,
            ),
            0.05,
        ));
    }
    let g = pts[pts.len() - 1];
    ops.push(add(Ellipsoid(g, v(1.25, 1.25, 0.42), mb), 0.1));
    ops.push(add(Cone(g, g + d * 4.4 + mb.0[1] * 0.35, 0.62, 0.58), 0.1));
    for u in linspace(0.8, 4.0, 6) {
        // cord wrapping
        ops.push(add(Ellipsoid(g + d * u + mb.0[1] * 0.08 * u, v(0.74, 0.74, 0.26), mb), 0.08));
    }
    // broken stones
    for (x, y, e) in [
        (-20.6, 3.0, 1.2),
        (20.2, -4.2, 1.3),
        (6.0, 20.4, 1.2),
        (19.6, 9.2, 1.1),
        (-18.6, 8.0, 0.9),
        (18.6, -6.4, 0.8),
        (3.4, 21.2, 0.8),
        (-5.8, -12.2, 0.8),
    ] {
        let rs = {
            let r = rng.uniforms(-35.0, 35.0, 2);
            rot(r[0], r[1], rng.uniform(0.0, 180.0))
        };
        let c = v(x, y, zz(x, y) + 0.25 * e);
        ops.push(add(Cuboid(c, V3(std::array::from_fn(|_| rng.uniform(0.6, 1.0))) * e, 0.15, rs), 0.05));
        ops.push(add(
            Cuboid(
                c + rs * v(0.5 * e, 0.2 * e, -0.2 * e),
                V3(std::array::from_fn(|_| rng.uniform(0.5, 0.75))) * e,
                0.15,
                rs * rot(25.0, 20.0, 35.0),
            ),
            0.05,
        ));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1810;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let r_out = r_top - 0.2;
    let (mut ops, sh) = torso(cfg, hh);
    // left arm: weight on the planted hand; right arm: swinging down over the head
    let (el, wr) = (v(17.6, 0.4, hh + 11.8), v(13.2, -7.8, hh + 4.2));
    ops.extend(arm(sh[1.0], el, wr, v(0.75, 0.5, 0.0)));
    let (h1, tips) = hand(
        cfg,
        wr,
        v(-0.5, -0.86, 0.1),
        v(0.0, 0.0, -1.0),
        1.0,
        &[v(28.0, 32.0, 26.0), v(24.0, 32.0, 28.0), v(26.0, 32.0, 26.0), v(32.0, 32.0, 22.0)],
        22.0,
        [0.6, 0.75],
        1.0,
    );
    ops.extend(h1);
    let (el2, wr2) = (v(-18.0, 0.0, hh + 27.2), v(-13.4, -7.4, hh + 33.6));
    ops.extend(arm(sh[-1.0], el2, wr2, v(-0.45, 0.5, 0.75)));
    let (h2, _) = hand(
        cfg,
        wr2,
        v(0.12, -0.8, 0.45),
        v(0.1, -0.35, -1.0),
        -1.0,
        &[v(30.0, 38.0, 30.0), v(24.0, 36.0, 32.0), v(28.0, 38.0, 30.0), v(36.0, 40.0, 30.0)],
        32.0,
        [1.05, 0.7],
        1.0,
    );
    ops.extend(h2);
    let sc = v(0.0, -5.4, hh + 26.4);
    let ms = rot(0.0, 0.0, 10.0) * rot(0.0, -9.0, 0.0) * rot(-5.0, 0.0, 0.0);
    ops.extend(skull(cfg, sc, ms, 30.0));
    let gg = Ground::new(
        seed,
        r_out,
        tips[..4].iter().map(|t| [[t[0] + 0.25 * (wr[0] - t[0]), t[1] + 0.25 * (wr[1] - t[1])], [t[0], t[1]]]).collect(),
    );
    ops.extend(props(cfg, &gg, hh, &mut rng));
    let h = cfg.vox(0.115);
    let mut f = Field::new(v(-rr, -rr, hh - 0.7), v(rr, rr, hh + 41.0), h);
    f.apply_ops(&ops);
    // weathered bone: fine pitting, only evaluated near the surface
    let (n1, n2) = (Noise3::new(0.75, seed + 7), Noise3::new(2.2, seed + 8));
    f.map(|p, d| if d.abs() < 0.35 { d + 0.055 * n1.at(p) + 0.05 * n2.at(p) } else { d });
    f.floor(hh - 0.6);
    f.map(|p, d| d.max(if p[2] < hh + 3.0 { (p[0].powi(2) + p[1].powi(2)).sqrt() - r_out } else { -1000.0 }));
    // flat stretches of bone need far fewer triangles than the voxel grid gives them
    let fig = f.to_solid()?.simplify(cfg.vox(0.008));
    let mut g = Field::new(v(-r_out - 0.4, -r_out - 0.4, hh - 0.6), v(r_out + 0.4, r_out + 0.4, hh + 6.5), cfg.vox(0.16));
    g.map(|p, _| ((p[2] - (hh + gg.at(p[0], p[1]))) * 0.8).max(hh - 0.5 - p[2]).max(p[0].hypot(p[1]) - r_out));
    let m = bevel_base(diam, cfg).union(&g.to_solid()?.simplify(cfg.vox(0.008))).union(&fig);
    let head_top = sc[2] + 6.8 - hh;
    let m = largest(m);
    figure(m, &[("head_top", head_top)])
}
