//! Longgui, Large, 50 mm base: the dragon-headed turtle of Chinese folklore, a dragon's head on the body and shell of
//! a turtle. In Chinese tradition it is an auspicious beast; the scene here is this figure's own, a wild longgui
//! disturbed at sea: it surges up over a fishing boat, one webbed forefoot on the boat's stern, which goes under while
//! the bow lifts, with the neck reared back and the jaws open.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, linspace, modulo, rot, smoothstep, v};
use crate::kits::common::{arange, arclen};
use crate::kits::dragon::scale_pass;
use crate::kits::limbs::{FlatCone, limb_swell};
use crate::kits::monster::num::nearest;
use crate::kits::true_dragon::Spine;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Op, Prim, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const WATER: f64 = 2.0;
const SHELL: V3 = v(12.6, 14.2, 11.0);
/// A peak of the carapace: the ray to it, the normal there, and its place on the map of the dome.
struct Peak {
    dir: V3,
    normal: V3,
    at: [f64; 2],
}

/// Cut the carapace pattern into the bare dome: Voronoi cells round hand-placed centres in an azimuthal map of
/// the dome (the pole at the top), raised to low pyramids with growth rings. Returns the peaks.
fn scutes(cfg: &Cfg, f: &mut Field, kk: &Local) -> Vec<Peak> {
    let mut centres = [-0.78, -0.4, 0.0, 0.4, 0.78].map(|y| [0.0, y]).to_vec();
    for sx in [-1.0, 1.0] {
        centres.extend([[0.55, -0.56], [0.64, -0.19], [0.64, 0.19], [0.55, 0.56]].map(|[x, y]| [sx * x, y]));
    }
    let marg = (0..26).map(|i| 2.0 * PI * i as f64 / 26.0).map(|a| [1.12 * a.sin(), 1.12 * a.cos()]);
    let cells = centres.iter().copied().chain(marg).map(|g| v(g[0], g[1], 0.0) * 16.5).collect::<Vec<_>>();
    f.ripple(1.3, |p| {
        let x = kk.r.inv(p - kk.c).zip(SHELL, |a, b| a / b);
        let th = (x[2] / (x.len() + 1e-9)).clamp(-1.0, 1.0).acos() / (PI / 2.0);
        let u = v(x[0], x[1], 0.0) / (x[0].hypot(x[1]) + 1e-9) * th * 16.5;
        let (i, near) = nearest(&cells, u);
        let to_edge = |j: usize| ((u - cells[j]).dot(u - cells[j]) - near * near) / (2.0 * (cells[i] - cells[j]).len());
        let e = (0..cells.len()).filter(|&j| j != i).map(to_edge).fold(f64::MAX, f64::min); // distance to the cell's edge
        let w = smoothstep(1.12, 0.98, th);
        let mut lift = 0.75 * smoothstep(0.0, 0.55, e) + 0.16 * e.min(4.5);
        if !cfg.fdm {
            lift -= 0.13 * (2.0 * PI * e / 0.8).cos().clamp(0.0, 1.0).powi(2) * smoothstep(0.5, 1.0, e) * smoothstep(4.2, 3.0, e);
        }
        -(lift * w)
    });
    let peak = |g: [f64; 2]| {
        let t = g[0].hypot(g[1]);
        let a = if t > 0.0 { [g[0] / t, g[1] / t] } else { [0.0; 2] };
        let (s, c) = (t * PI / 2.0).sin_cos();
        let q = v(a[0] * s, a[1] * s, c);
        Peak { dir: kk.r * q.zip(SHELL, |a, b| a * b).unit(), normal: kk.r * q.zip(SHELL, |a, b| a / b).unit(), at: g }
    };
    centres.into_iter().map(peak).collect()
}

fn shell(cfg: &Cfg, ww: f64, h: f64, rng: &mut Rng) -> (Field, Local) {
    let kk = Local { c: v(0.6, 6.0, ww + 3.0), r: rot(-11.0, 4.0, 0.0), s: 1.0 };
    let mut f = Field::new(v(-17.5, -11.5, ww - 3.4), v(18.5, 23.6, ww + 21.5), h);
    f.add(
        Func(
            move |p: V3| Ellipsoid(kk.c, SHELL, kk.r).at(p).max(-kk.r.0[2].dot(p - kk.c) - 0.6),
            kk.c - V3::splat(15.5),
            kk.c + V3::splat(15.5),
        ),
        0.0,
    );
    f.add(kk.ell(v(0.0, 0.0, -0.4), v(11.4, 12.8, 5.0), M3::ID), 0.5); // plastron and bridge
    let peaks = scutes(cfg, &mut f, &kk);
    // marginal plates, each lapping the next toward the tail
    let nn = 26;
    for j in 0..nn {
        let a = 2.0 * PI * (j as f64 + 0.5) / nn as f64;
        let (ca, sa) = (a.cos(), a.sin());
        let o = v(sa / SHELL[0], -ca / SHELL[1], 0.0).unit();
        let t = v(-o[1], o[0], 0.0);
        let p = v(sa * SHELL[0], -ca * SHELL[1], 0.15);
        let back = v(0.0, 1.0, 0.0) * 0.55 * sa.abs();
        let tip = p + o * (2.0 + 0.4 * ca.max(0.0)) + back + v(0.0, 0.0, 0.5);
        f.add(FlatCone::new(kk.p(p - o * 1.2), kk.p(tip), 1.9, 1.35, cfg.pick(1.3, 1.45), kk.r * t).rounded(0.35), 0.15);
    }
    // three keels of hooked spines on the scute peaks
    let back = kk.r * v(0.0, 1.0, 0.0);
    for Peak { dir, normal: nr, at: g } in peaks {
        let Some(s) = f.surface_point(kk.c, dir, 18.0) else { continue };
        let ll = (if g[0] == 0.0 { 3.0 } else { 2.1 }) * (if g[1] > 0.7 { 0.38 } else { 1.0 - 0.25 * g[1].abs() });
        let q = vec![s - nr * 0.7, s + nr * ll * 0.45, s + nr * ll * 0.85 + back * ll * 0.22, s + nr * ll + back * ll * 0.6];
        f.add(
            Tube::new(
                &spline(&q, 5),
                &linspace(0.0, 1.0, 16).map(|t| interp(t, &[0.0, 0.35, 1.0], &[1.35, 0.95, cfg.tip(0.28)])).collect::<Vec<_>>(),
                true,
            ),
            0.5,
        );
    }
    // barnacles: truncated cones with a pit, in three clusters
    for (cx, cy, n) in [
        (0.75, 0.3, cfg.pick(8.0, 5.0)),
        (-0.8, -0.2, cfg.pick(7.0, 4.0)),
        (0.3, -0.62, cfg.pick(5.0, 3.0)),
        (-0.4, 0.72, cfg.pick(6.0, 4.0)),
    ] {
        for _ in 0..n as usize {
            let (x, y) = (cx + rng.normal(0.0, 0.09), cy + rng.normal(0.0, 0.09));
            let d = kk.r * v(x, y, (1.0 - x * x - y * y).max(0.06).sqrt()).zip(SHELL, |a, b| a * b).unit();
            let Some(s) = f.surface_point(kk.c, d, 18.0) else { continue };
            let q = rng.uniform(0.5, 0.8);
            f.add(Cone(s - d * 0.3, s + d * q * 0.7, q, q * 0.68), 0.08);
            f.sub(Sphere(s + d * (q * 1.4), q * 0.44), 0.05);
        }
    }
    (f, kk)
}

/// The head in its local frame (faces -Y). Returns (body ops, detail ops, eye frames).
fn head(cfg: &Cfg, kk: &Local, jaw: f64) -> (Vec<Op>, Vec<Op>, Vec<[V3; 2]>) {
    let (mut body, mut det) = (Vec::new(), Vec::new());
    let hinge = v(0.0, 0.9, -1.0);
    let rj = rot(jaw, 0.0, 0.0);
    let jt = Local { c: kk.p(hinge - rj * hinge), r: kk.r * rj, s: kk.s };
    // broad blunt muzzle hooked beak
    body.push(add(kk.ell(v(0.0, 0.7, 0.5), v(2.6, 2.7, 2.1), M3::ID), 0.0));
    body.push(add(kk.ell(v(0.0, -2.6, 0.25), v(1.95, 2.8, 1.35), M3::ID), 0.9));
    body.push(add(kk.cone(v(0.0, -4.7, 0.5), v(0.0, -5.5, -0.75), 0.85, 0.42), 0.5));
    body.push(add(kk.cone(v(0.0, -4.4, 1.05), v(0.0, -0.6, 2.0), 0.5, 0.7), 0.5));
    body.push(add(kk.ell(v(0.0, 1.8, -1.2), v(1.8, 1.7, 1.4), M3::ID), 0.8));
    body.push(add(jt.ell(v(0.0, -2.0, -1.75), v(1.7, 3.1, 0.75), M3::ID), 0.35));
    body.push(add(jt.cone(v(0.0, -4.4, -1.7), v(0.0, -4.9, -1.1), 0.75, 0.4), 0.3));
    body.push(add(jt.ell(v(0.0, -1.6, -1.1), v(0.85, 2.3, 0.4), rot(-7.0, 0.0, 0.0)), 0.15));
    for sx in [-1.0, 1.0] {
        // brow
        body.push(add(kk.ell(v(sx * 1.55, -1.35, 1.35), v(0.85, 1.75, 0.6), rot(0.0, sx * 14.0, sx * 12.0)), 0.35));
        body.push(add(kk.ell(v(sx * 1.9, -0.3, -0.5), v(0.95, 1.6, 1.15), M3::ID), 0.5));
        body.push(add(kk.ell(v(sx * 0.8, -4.35, 0.95), v(0.5, 0.6, 0.42), M3::ID), 0.3));
        det.push(sub(kk.ell(v(sx * 0.95, -4.85, 1.05), v(0.27, 0.32, 0.24), M3::ID), 0.06));
        // tomia: a saw edge of blunt teeth along both beaks
        for i in 0..cfg.choose(6, 4) {
            let u = i as f64 / (cfg.pick(6.0, 4.0) - 1.0);
            let x = sx * (0.75 + 0.75 * u.sqrt());
            det.push(add(
                kk.cone(v(x, -4.6 + 3.5 * u, -0.6), v(x, -4.65 + 3.5 * u, -1.55 + 0.25 * u), cfg.pick(0.34, 0.42), cfg.tip(0.17)),
                0.06,
            ));
            det.push(add(
                jt.cone(
                    v(x * 0.9, -4.0 + 3.0 * u, -1.35),
                    v(x * 0.9, -4.05 + 3.0 * u, -0.5 - 0.2 * u),
                    cfg.pick(0.32, 0.42),
                    cfg.tip(0.17),
                ),
                0.06,
            ));
        }
        // forked antler: a ringed beam with two tines
        let q = vec![v(sx * 1.3, 1.2, 1.9), v(sx * 2.2, 2.6, 3.8), v(sx * 3.2, 4.6, 5.2), v(sx * 3.3, 6.9, 6.1)];
        let qq = spline(&q.iter().copied().map(|vv| kk.p(vv)).collect::<Vec<_>>(), 7);
        let rs =
            linspace(0.0, 1.0, qq.len()).map(|t| interp(t, &[0.0, 0.6, 1.0], &[0.95, 0.68, cfg.tip(0.32)])).collect::<Vec<_>>();
        det.push(add(Tube::new(&qq, &rs, true), 0.3));
        for (i, d, ll) in [(8, v(sx * 0.5, -0.75, 1.0), 2.3), (14, v(sx * 0.5, -0.1, 1.0), 2.2)] {
            let (a, d) = (qq[i], kk.r * d.unit());
            det.push(add(
                Tube::new(
                    &spline(&[a, a + d * ll * 0.6, a + d * ll + kk.r * v(0.0, 0.45, 0.1)], 5),
                    &linspace(0.62, cfg.tip(0.32), 11).collect::<Vec<_>>(),
                    true,
                ),
                0.25,
            ));
        }
        // cheek spikes, swept back
        for (j, V3([y, z, ll])) in [v(1.0, 0.7, 2.0), v(1.2, -0.4, 2.4), v(1.0, -1.4, 1.9)].into_iter().enumerate() {
            det.push(add(
                kk.cone(v(sx * 1.9, y, z), v(sx * (2.5 + 0.35 * ll), y + ll, z + 0.25 - 0.3 * j as f64), 0.62, cfg.tip(0.28)),
                0.25,
            ));
        }
        // barbels from the snout and a beard from the chin
        let q = vec![
            v(sx * 1.2, -4.0, 0.2),
            v(sx * 2.5, -4.6, 0.1),
            v(sx * 3.7, -3.6, -0.9),
            v(sx * 4.2, -1.8, -1.0),
            v(sx * 4.9, -0.4, 0.1),
        ];
        let qq = spline(&q.iter().copied().map(|vv| kk.p(vv)).collect::<Vec<_>>(), 6);
        det.push(add(
            Tube::new(&qq, &linspace(cfg.pick(0.48, 0.62), cfg.pick(0.36, 0.55), qq.len()).collect::<Vec<_>>(), true),
            0.15,
        ));
    }
    for V3([x, y, ll]) in [v(0.0, -3.9, 2.6), v(-0.7, -3.0, 2.2), v(0.7, -3.0, 2.2), v(-0.55, -1.8, 1.8), v(0.55, -1.8, 1.8)] {
        let a = v(x, y, -2.0);
        let qq = spline(&[jt.p(a), jt.p(a + v(x * 0.2, 0.2, -ll * 0.5)), jt.p(a + v(x * 0.3, 0.9, -ll))], 5);
        det.push(add(Tube::new(&qq, &linspace(0.72, cfg.tip(0.3), qq.len()).collect::<Vec<_>>(), true), 0.2));
    }
    let eyes = [-1.0, 1.0]
        .into_iter()
        .map(|sx| [kk.p(v(sx * 0.6, -1.7, 0.6)), kk.r * v(sx * 0.9, -0.4, 0.12).unit()])
        .collect::<Vec<_>>();
    (body, det, eyes)
}

/// Broad webbed foot: four fingers with a web between them and stout claws.
fn webfoot(cfg: &Cfg, wrist: V3, fwd: V3, up: V3, s: f64, spread: f64) -> (Vec<Op>, Vec<Op>) {
    let f = fwd.unit();
    let up = up.perp(f);
    let sd = f.cross(up);
    let (mut ops, mut claws, mut tips) =
        (vec![add(Ellipsoid(wrist + f * 0.8 * s, v(2.0, 2.1, 1.1) * s, M3([sd, f, up])), 0.7)], Vec::new(), Vec::new());
    for j in 0..4 {
        let a = (spread * (j as f64 - 1.5)).to_radians();
        let d = f * a.cos() + sd * a.sin();
        let ll = (4.4 - 0.35 * (j as f64 - 1.5).abs()) * s;
        let (b, k, e) = (wrist + d * 0.8 * s, wrist + d * ll * 0.62 + up * 0.55 * s, wrist + d * ll - up * 0.15 * s);
        ops.push(add(
            Tube::new(&spline(&[b, k, e], 5), &linspace(0.95, 0.68, 11).map(|t| t * s).collect::<Vec<_>>(), true),
            0.25,
        ));
        let q = vec![e - d * 0.2 * s, e + d * 0.9 * s + up * 0.2 * s, e + d * 1.7 * s - up * 0.6 * s];
        claws.push(add(Tube::new(&spline(&q, 5), &linspace(0.6 * s, cfg.tip(0.28), 11).collect::<Vec<_>>(), true), 0.08));
        tips.push([k, e]);
    }
    for ([k0, e0], [k1, e1]) in tips.windows(2).map(|w| (w[0], w[1])) {
        // web: a membrane plate sagging between neighbours
        let (m0, m1) = (wrist + f * 1.0 * s, (k0 + e0 + k1 + e1) / 4.0 - up * 0.25 * s);
        ops.push(add(
            FlatCone::new(m0, m1 - (m1 - m0).unit() * 0.5, 0.9 * s, 1.15 * s, cfg.pick(0.8, 1.1), sd).rounded(0.3),
            0.3,
        ));
    }
    (ops, claws)
}

/// Open fishing boat, bow to the front right and lifted. Returns (field, frame).
fn boat_field(cfg: &Cfg, ww: f64, h: f64, hh: f64) -> (Field, Local) {
    // local -Y: bow
    let bb = Local { c: v(-9.6, -15.0, ww + 2.3), r: rot(0.0, 0.0, -48.0) * rot(-14.0, -10.0, 0.0), s: 1.0 };
    let mut f = Field::new(v(-24.0, -24.0, hh - 0.4), v(2.0, -4.0, ww + 15.0), h);
    let (hl, hw, hd, t) = (7.0_f64, 2.9, 2.5, cfg.pick(0.75, 1.1));
    let planks = cfg.pick(0.16, 0.12);
    let hull = move |p: V3, off: f64| {
        let V3([x, y, z]) = bb.r.inv(p - bb.c);
        let z = z - 0.9 * (y / hl).powi(2); // sheer
        let w = hw * (1.0 - (y / (hl - off)).abs().powf(2.4)).clamp(0.0, 1.0).sqrt() - off;
        let prof = x.abs() - w * (1.0 - (-z / (hd - off)).clamp(0.0, 1.0).powf(2.6)).clamp(0.0, 1.0).sqrt();
        let d = (prof * 0.8).max(-z - (hd - off)).max((y.abs() - (hl - off)) * 0.7);
        if off == 0.0 {
            (d + planks * (modulo(z / 0.8, 1.0) - 0.5)).max(z) // lapped planks
        } else {
            d.max(z - 5.0)
        }
    };
    let e = V3::splat(8.5);
    f.add(Func(move |p: V3| hull(p, 0.0), bb.c - e, bb.c + e), 0.0);
    f.sub(Func(move |p: V3| hull(p, t), bb.c - e, bb.c + e), 0.08);
    for sx in [-1.0, 1.0] {
        // gunwales
        let q = linspace(-hl * 0.98, hl * 0.98, 21)
            .map(|y| bb.p(v(sx * (hw * (1.0 - (y / hl).abs().powf(2.4)).max(0.0).sqrt() - 0.3), y, 0.9 * (y / hl).powi(2))))
            .collect::<Vec<_>>();
        f.add(Tube::new(&q, &vec![cfg.pick(0.42, 0.56); 21], true), 0.08);
    }
    for y in [-4.2_f64, -1.9, 0.6] {
        // ribs and benches
        let w = hw * (1.0 - (y / hl).abs().powf(2.4)).sqrt() - 0.5;
        f.add(
            Tube::new(
                &linspace(-1.35, 1.35, 11).map(|a| bb.p(v(w * a.sin(), y + 0.9, -(hd - 0.55) * a.cos()))).collect::<Vec<_>>(),
                &vec![cfg.pick(0.34, 0.5); 11],
                false,
            ),
            0.08,
        );
    }
    for y in [-3.4_f64, 0.0] {
        let w = hw * (1.0 - (y / hl).abs().powf(2.4)).sqrt() - 0.3;
        f.add(bb.cuboid(v(0.0, y, -0.55), v(w, 0.62, cfg.pick(0.36, 0.5)), 0.1, M3::ID), 0.08);
    }
    f.add(bb.cone(v(0.0, -hl * 0.93, -0.8), v(0.0, -hl - 0.5, 1.9), 0.55, 0.5), 0.15); // stem post
    let m1 = bb.p(v(0.1, -1.9, 4.6)); // snapped mast: a splintered stump
    f.add(Cone(bb.p(v(0.0, -1.9, -2.1)), m1, 0.72, 0.62), 0.12);
    for [a, ll] in [[0.4_f64, 1.3_f64], [2.3, 0.8], [4.3, 1.7]] {
        let e = bb.r * v(a.cos(), a.sin(), 0.0) * 0.3;
        f.add(Cone(m1 + e - v(0.0, 0.0, 0.4), m1 + e * 1.4 + bb.r * v(0.0, 0.0, ll), 0.42, cfg.tip(0.27)), 0.06);
    }
    (f, bb)
}

fn sea(cfg: &Cfg, ww: f64, hh: f64, r_top: f64, h: f64, seed: u64, kk: &Local, bb: &Local, feet: &[(V3, f64, f64)]) -> Field {
    let mut f = Field::new(v(-r_top - 0.3, -r_top - 0.3, hh - 0.9), v(r_top + 0.3, r_top + 0.3, ww + 6.5), h);
    let (big, small) = (Noise3::new(5.0, seed + 3), Noise3::new(1.5, seed + 4));
    let ax = bb.r * v(0.0, 1.0, 0.0);
    let height = |x: f64, y: f64| {
        let z = 0.38 * (0.62 * y + 0.25 * x + 0.8 * big.at(v(x, y, 0.0))).sin()
            + 0.35 * big.at(v(x, y, 2.0))
            + 0.1 * small.at(v(x, y, 0.0));
        // bow wave along the front of the shell, falling away to the sides, with a rippled wake
        let (ex, ey) = ((x - kk.c[0]) / (SHELL[0] + 1.2), (y - kk.c[1]) / (SHELL[1] + 1.2));
        let rr: f64 = (ex.powi(2) + ey.powi(2)).sqrt() + 1e-6;
        let q = (rr - 1.0) * 14.0;
        let front = (0.35 - ey / rr).clamp(0.0, 1.2);
        let mut z =
            z + (0.7 + 1.5 * front) * (-((q - 0.4) / 1.5).powi(2)).exp() + 0.28 * (q * 1.9).cos() * (-q.max(0.0) / 4.0).exp();
        for &(p, r, a) in feet {
            let dd = (x - p[0]).hypot(y - p[1]) - r;
            z += a * (-dd.powi(2)).exp();
        }
        let (dx, dy) = (x - bb.c[0], y - bb.c[1]);
        let (u, w) = (dx * ax[0] + dy * ax[1], -dx * ax[1] + dy * ax[0]);
        let db = ((u / 7.4).hypot(w / 3.5) - 1.0) * 4.0;
        let z = z + (0.45 + 0.4 * (u / 7.0).clamp(-1.0, 1.0)) * (-(db / 0.9).powi(2)).exp();
        let rim = x.hypot(y);
        z * smoothstep(r_top + 0.4, r_top - 3.5, rim) - smoothstep(r_top - 2.2, r_top, rim)
    };
    f.map(|p, _d| ((p[2] - ww - height(p[0], p[1])) * 0.8).max(hh - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.15)));
    // foam: beads heaped along the crest of the bow wave
    let mut rng = Rng::new(seed + 9);
    for _ in 0..cfg.choose(260, 170) {
        let a = rng.uniform(-1.9, 1.9);
        let q = 1.0 + (0.4 + rng.normal(0.0, 0.9).abs()) / 14.0;
        let (x, y) = (kk.c[0] + (SHELL[0] + 1.2) * q * a.sin(), kk.c[1] - (SHELL[1] + 1.2) * q * a.cos());
        let z = ww + height(x, y);
        let r = rng.uniform(0.4, 0.95);
        if x.hypot(y) < r_top - 1.5 {
            f.add(Ellipsoid(v(x, y, z - 0.05), v(r * 1.25, r, r * 0.6), rot(0.0, 0.0, a.to_degrees())), 0.4);
        }
    }
    // an oar and a cask adrift
    let (a, b) = (v(6.5, -20.8, ww + 0.55), v(13.0, -17.6, ww + 0.75));
    f.add(Cone(a, b, cfg.pick(0.46, 0.56), cfg.pick(0.46, 0.56)), 0.12);
    f.add(FlatCone::new(a - (b - a) * 0.28, a, 0.95, 0.6, cfg.pick(0.7, 1.1), v(0.4, -0.9, 0.0)).rounded(0.25), 0.12);
    let cc = Local { c: v(19.0, 3.0, ww + 0.9), r: rot(0.0, 74.0, -20.0), s: 1.0 };
    let cask = move |p: V3| {
        let V3([x, y, z]) = cc.r.inv(p - cc.c);
        let q = x.hypot(y);
        // heads sunk below the rim of the staves
        let end = z.abs() - 1.9 + (0.3 * smoothstep(0.95, 0.8, q));
        ((q - 1.4 + 0.1 * z * z) * 0.9).max(end)
    };
    f.add(Func(cask, cc.c - V3::splat(2.6), cc.c + V3::splat(2.6)), 0.0);
    for sg in [-1.0, 1.0] {
        let q = linspace(0.0, 2.0 * PI, 25).map(|t| cc.p(v(1.3 * t.cos(), 1.3 * t.sin(), sg * 0.75))).collect::<Vec<_>>();
        f.add(Tube::new(&q, &vec![cfg.pick(0.26, 0.4); 25], false), 0.05);
    }
    f
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1124;
    let diam = 50.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let ww = hh + WATER;
    let h = cfg.vox(cfg.pick(0.14, 0.14));
    let mut rng = Rng::new(seed);
    let pp = |x: f64, y: f64, z: f64| v(x, y, ww + z);
    let (fs, kk) = shell(cfg, ww, h, &mut rng);
    let (fb, bb) = boat_field(cfg, ww, h, hh);
    // neck, head, tail
    let mut f = Field::new(v(-r_b, -r_b, hh - 0.4), v(r_b, r_b, ww + 33.0), h);
    let hk = Local { c: pp(0.4, -13.6, 19.6), r: rot(20.0, -5.0, -24.0), s: 1.22 };
    let (mut hb, hd, eyes) = head(cfg, &hk, 30.0);
    let nk = vec![
        hk.p(v(0.0, 0.6, -0.1)),
        hk.p(v(0.0, 2.6, -0.5)),
        pp(2.6, -7.6, 16.6),
        pp(3.0, -8.4, 12.2),
        pp(1.8, -9.0, 8.2),
        pp(0.9, -6.0, 4.6),
        pp(0.6, 0.0, 3.0),
    ];
    let line = |ctrl: &[V3], knots: &[f64], radii: &[f64], up: V3| {
        let p = spline(ctrl, 8);
        let end = arclen(&p)[p.len() - 1];
        Spine::along(p, &knots.iter().map(|k| k * end).collect::<Vec<_>>(), radii, 0.0, 0.0, |_, _| up)
    };
    let neck = line(&nk, &[0.0, 0.12, 0.45, 0.75, 1.0], &[2.3, 2.35, 2.75, 3.5, 4.2], v(0.15, 0.85, 0.5).unit());
    let tl = vec![
        pp(0.6, 16.0, 0.2),
        pp(-4.0, 20.0, -0.2),
        pp(-9.5, 19.4, 1.6),
        pp(-14.6, 15.6, 4.2),
        pp(-18.0, 10.4, 6.6),
        pp(-19.2, 5.4, 9.6),
        pp(-17.8, 2.2, 13.0),
    ];
    let tail = line(&tl, &[0.0, 0.4, 0.8, 1.0], &[3.0, 2.1, 1.15, 0.7], v(-0.5, 0.25, 0.9).unit());
    hb.extend(neck.tubes(0.5));
    hb.extend(tail.tubes(0.2));
    f.apply_ops(&hb);
    // limbs
    let stern = bb.p(v(0.2, 2.9, 0.75));
    let limbs = vec![
        (
            vec![pp(-7.5, -3.0, 2.6), pp(-13.0, -5.6, 5.4), stern + v(-0.3, 2.6, 2.6), stern + v(0.0, 0.6, 1.1)],
            vec![3.0, 2.3, 1.75, 1.5],
            bb.r * v(-0.05, -1.0, -0.05),
            bb.r * v(0.0, 0.0, 1.0),
            1.0,
        ),
        (
            vec![pp(8.5, -3.0, 2.6), pp(14.4, -5.2, 5.2), pp(16.0, -8.8, 3.4), pp(16.4, -10.8, 1.9)],
            vec![3.0, 2.3, 1.75, 1.5],
            v(0.18, -1.0, -0.22),
            v(0.0, -0.1, 1.0),
            1.02,
        ),
        (
            vec![pp(8.0, 11.5, 0.8), pp(14.0, 11.6, 2.6), pp(16.2, 12.2, 1.3)],
            vec![2.6, 2.0, 1.4],
            v(0.75, 0.45, -0.22),
            v(0.0, 0.0, 1.0),
            0.66,
        ),
    ];
    let mut claws = Vec::new();
    for (jt, rs, fw, up, s) in limbs {
        f.add(limb_swell(&jt, &rs, 6, &[]), 0.6);
        let (o, c) = webfoot(cfg, jt[jt.len() - 1], fw, up, s, 26.0);
        f.apply_ops(&o);
        claws.extend(c);
    }
    scale_pass(&mut f, &neck.trunk(), &[(hk.p(v(0.0, -0.8, -1.2)), hk.p(v(0.0, -4.6, -1.6)), 1.3)], 0.6, seed);
    f.apply_each(&hd);
    f.apply_each(&claws);
    for [o, d] in eyes {
        let Some(p) = f.surface_point(o, d, 6.0) else { continue };
        let u = d.cross(v(0.0, 0.0, 1.0)).unit();
        let mm = M3([d, u, u.cross(d)]);
        f.sub(Ellipsoid(p, v(0.55, 0.85, 0.62), mm), 0.12);
        f.add(Ellipsoid(p - d * 0.3, v(0.62, 0.74, 0.55), mm), 0.03);
        f.sub(Ellipsoid(p + d * 0.32, v(0.25, 0.16, 0.44), mm), 0.04);
    }
    let (Spine { p: pn, r: rn, s: sn, t: tn, back: dn }, Spine { p: pt, r: rt, s: st, t: tt, back: dt }) = (neck, tail);
    // crest down the neck, spines and a fin on the tail
    let tf = cfg.pick(0.75, 1.15);
    for sv in arange(3.6, sn[sn.len() - 1] * 0.74, 1.5).collect::<Vec<_>>() {
        let i = sn.partition_point(|&x| x < sv);
        let ll = 2.3 - 0.7 * (sv / sn[sn.len() - 1] - 0.3).abs();
        let a = pn[i] + dn[i] * (rn[i] - 0.5);
        f.add(FlatCone::new(a, a + dn[i] * ll + tn[i] * ll * 0.75, 1.0, cfg.tip(0.32), tf, tn[i]).rounded(0.3), 0.2);
    }
    for sv in arange(7.0, st[st.len() - 1] - 4.5, 1.7).collect::<Vec<_>>() {
        let i = st.partition_point(|&x| x < sv);
        let ll = 1.7 - 0.6 * sv / st[st.len() - 1];
        let a = pt[i] + dt[i] * (rt[i] - 0.4);
        f.add(FlatCone::new(a, a + dt[i] * ll + tt[i] * ll * 0.7, 0.85, cfg.tip(0.32), tf, tt[i]).rounded(0.3), 0.2);
    }
    let (e, t) = (pt[pt.len() - 1], tt[tt.len() - 1]);
    let vv = v(0.2, -1.0, 0.2).perp(t);
    for [a, ll] in [[-62.0_f64, 3.2_f64], [-32.0, 4.2], [0.0, 4.8], [32.0, 4.2], [62.0, 3.2]] {
        // fan of fin rays with a web
        let d = t * a.to_radians().cos() + vv * a.to_radians().sin();
        f.add(Cone(e - t * 0.6, e + d * ll, cfg.pick(0.55, 0.62), cfg.pick(0.36, 0.52)), 0.1);
        f.add(FlatCone::new(e - t * 0.4, e + d * ll * 0.68, 0.5, 1.15, cfg.pick(0.7, 1.05), vv).rounded(0.25), 0.12);
    }
    // the sea, and trimming everything to the base
    let fw = sea(
        cfg,
        ww,
        hh,
        r_top,
        h,
        seed,
        &kk,
        &bb,
        &[(v(16.6, -12.6, 0.0), 3.2, 0.5), (v(17.4, 12.8, 0.0), 2.4, 0.5), (pt[(pt.len() as f64 * 0.33) as usize], 2.4, 0.5)],
    );
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let mut out = base;
    for mut q in [fw, fs, fb, f] {
        q.map(|p, d| {
            let lim = if p[2] < ww + 1.0 { r_top - 0.2 } else { r_b - 0.05 };
            d.max(p[0].hypot(p[1]) - lim).max(hh - 0.5 - p[2])
        });
        q.map(|_, d| if d == 0.0 { 0.0001 } else { d });
        out = out.union(&q.to_solid()?);
    }
    let head_top = hk.p(v(0.0, 0.6, 2.6))[2] - hh;
    figure(largest(out), &[("head_top", head_top)])
}
