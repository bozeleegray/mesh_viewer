//! Amabie, Medium, 25 mm base: the sea spirit of Japanese folklore that rose glowing from the sea off Higo in 1846,
//! foretold six years of good harvests and an epidemic, and told people to draw its picture and show it to the sick.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{interp, linspace, modulo, rot, v, M3, V3};
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::monster::loft::Skin;
use crate::kits::monster::num::{arclen, interp3};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{smax, Cone, Field, Func, Local, Prim, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::LazyLock;

const WD: f64 = 38.0 * PI / 180.0;
/// Profile of the wave (distance from the center, height) and half its thickness along it.
static PRO: LazyLock<Vec<V3>> = LazyLock::new(|| {
    let line = [[8.6, -1.2], [9.2, 2.2], [9.5, 5.4], [9.0, 8.8], [7.5, 11.2], [5.6, 11.7], [4.3, 10.7], [4.0, 9.5]];
    spline(&line.map(|[x, y]| v(x, y, 0.0)), 40)
});
static PT: LazyLock<Vec<f64>> = LazyLock::new(|| {
    let t = Pchip::points(&[[0.0, 2.5], [0.25, 1.75], [0.5, 1.35], [0.72, 1.0], [0.9, 0.7], [1.0, 0.5]]);
    linspace(0.0, 1.0, PRO.len()).map(|u| t.at(u)).collect()
});
const P0: [f64; 2] = [9.0, 0.0];
const ROCK: [f64; 2] = [0.0, 0.2];
const PAPER: [f64; 2] = [-0.2, -7.75];
/// Relief of overlapping fish scales for a Skin that runs from the tail (s = 0) to the head: n scales round the tube,
/// rows spaced to the local girth, free edges toward the tail.
fn scales(rs: &[f64], length: f64, n: f64, amp: f64) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let s = linspace(0.0, length, 300).collect::<Vec<_>>();
    let girth = Pchip::new(linspace(0.0, 1.0, rs.len()).collect(), rs.to_vec());
    let r: Vec<f64> = s.iter().map(|q| girth.at(q / length)).collect();
    let mut rows = vec![0.0];
    for i in 1..s.len() {
        rows.push(rows[i - 1] + (s[i] - s[i - 1]) / (0.52 * 2.0 * PI * r[i] / n));
    }
    move |a: f64, q: f64| {
        let (row, u) = (interp(q, &s, &rows), a * n / (2.0 * PI));
        let mut out = 0.0;
        for j in [row.ceil() + 1.0, row.ceil()] {
            let du = u - 0.5 * modulo(j, 2.0);
            let du = (du - du.round_ties_even()).abs();
            let t = (j - row) / 1.42;
            let w = (du / 0.6).hypot(t);
            if w < 1.0 {
                let ridge = if t < 0.7 { 0.25 * amp * (-(du / 0.07).powi(2)).exp() } else { 0.0 };
                out = amp * (0.15 + 0.85 * t) * ((1.0 - w) / 0.16).clamp(0.0, 1.0) - ridge;
                break;
            }
        }
        (out - 0.3 * amp) * (interp(q, &s, &r) / 1.35).clamp(0.5, 1.0) // finer relief where the scales are small
    }
}

fn strands(m: f64, amp: f64, twist: f64, ph: f64) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    move |a: f64, s: f64| amp * (((0.5 * m * (a + twist * s) + ph).cos().powi(2) + 0.06).sqrt() - 0.65)
}

fn scaly(cfg: &Cfg, pts: &[V3], rx: &[f64], ry: &[f64], front: V3, n: f64) -> impl Prim + 'static {
    let length = arclen(&spline(pts, 24))[24 * (pts.len() - 1)];
    Skin::new(pts, rx, ry, front, scales(rx, length, n, cfg.pick(0.2, 0.21)))
}

/// Webbed fin: a fan of radius r round c, opening along d over +-half radians, with raised rays and a scalloped edge.
/// bend lifts the outer edge toward `up`.
fn fan(cfg: &Cfg, c: V3, d: V3, up: V3, r: f64, half: f64, rays: f64, t: f64, bend: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let d = d.unit();
    let up = (up - d * up.dot(d)).unit();
    let sd = d.cross(up);
    let fn_ = move |p: V3| {
        let [x, y, z] = [sd, d, up].map(|w| (p - c).dot(w));
        let q = (x * x + y * y).sqrt() + 1e-06;
        let a = x.atan2(y);
        let ray = (PI * (rays - 1.0) * (a / half + 1.0) / 2.0).cos().abs(); // 1 on a ray, 0 between two
        let z = z - bend * (q / r).powi(2) * r;
        let th = t * (1.12 - 0.2 * (q / r).clamp(0.0, 1.0)) + cfg.pick(0.15, 0.12) * ray.powi(6) - 0.03;
        let edge = r * (1.0 - cfg.pick(0.12, 0.07) * (1.0 - ray.powf(1.5))) * (1.0 - 0.1 * (a / half).powi(2));
        let side = q * (a.abs() - half).clamp(-PI / 2.0, PI / 2.0).sin() - 0.22;
        smax(smax(z.abs() - th, q - edge, 0.15), side, 0.15) * 0.8
    };
    let e = r * (1.1 + bend.abs()) + t;
    Func(fn_, c - V3::splat(e), c + V3::splat(e))
}

/// Combed hair on the skull, parted in the middle and open over the face.
fn cap(cfg: &Cfg, ll: &Local) -> impl Prim + 'static {
    let (cfg, ll) = (*cfg, *ll);
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = ll.r.inv(p - ll.c) / ll.s;
        let (px, py, pz) = (x / 1.95, (y - 0.42) / 2.1, (z - 0.35) / 2.0);
        let d = ((px * px + py * py + pz * pz).sqrt() - 1.0) * 1.95;
        let th = (py + 0.15 * px.abs()).atan2(pz + 0.75);
        let d = d - cfg.pick(0.1, 0.09) * (cfg.pick(22.0, 13.0) * th + 1.2 * px.abs()).sin() * (px.abs() * 4.0).clamp(0.0, 1.0);
        let d = d + 0.2 * (-(x / 0.17).powi(2)).exp() * ((z - 0.4) * 2.0).clamp(0.0, 1.0);
        let face = smax(z - (1.72 - 0.7 * x.abs().powf(1.4)), y + 0.55 + 0.25 * (-z).clamp(0.0, 2.0), 0.25);
        smax(d * 0.8, -face * 0.7, 0.2) * ll.s
    };
    Func(fn_, ll.c - V3::splat(2.7 * ll.s), ll.c + V3::splat(2.7 * ll.s))
}

/// Rhombic plate (half width a, half height b, half thickness t) facing the local -y of R.
fn diamond(ll: &Local, q: V3, rr: M3, a: f64, b: f64, t: f64, k: f64) -> impl Prim + 'static {
    let (c, mm, s) = (ll.p(q), ll.r * rr, ll.s);
    let n = a * b / a.hypot(b);
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = mm.inv(p - c) / s;
        smax((x.abs() / a + z.abs() / b - 1.0) * n, y.abs() - t, k) * s
    };
    let e = (a.max(b).max(t) + 0.1) * s * 1.2;
    Func(fn_, c - V3::splat(e), c + V3::splat(e))
}

fn head(cfg: &Cfg, f: &mut Field, ll: &Local) {
    f.add(ll.ell(v(0.0, 0.2, 0.3), v(1.62, 1.85, 1.75), M3::ID), 0.3);
    f.add(ll.ell(v(0.0, -0.5, -0.75), v(1.25, 1.2, 1.1), M3::ID), 0.5); // face below the eyes
    for s in [-1.0, 1.0] {
        f.add(ll.ell(v(s * 0.9, -0.95, -0.55), v(0.5, 0.5, 0.45), M3::ID), 0.35);
        // cheeks
    }
    // beak: high-ridged upper half with a hooked tip, dropped lower half, tongue between them
    f.add(
        Skin::new(
            &[v(0.0, -0.7, -0.2), v(0.0, -1.7, -0.25), v(0.0, -2.7, -0.42), v(0.0, -3.45, -0.85), v(0.0, -3.72, -1.5)]
                .map(|q| ll.p(q)),
            &[0.95, 0.8, 0.56, 0.42, cfg.pick(0.29, 0.44)].map(|r| ll.s * r),
            &[0.75, 0.66, 0.54, 0.44, cfg.pick(0.29, 0.44)].map(|r| ll.s * r),
            ll.r * v(0.0, 0.0, 1.0),
            |a: f64, _: f64| 0.12 * (-(a / 0.3).powi(2)).exp(),
        ),
        0.18,
    );
    f.sub(ll.ell(v(0.0, -2.1, -1.22), v(1.5, 1.35, 0.42), rot(14.0, 0.0, 0.0)), 0.1); // open gape
    f.add(
        Skin::new(
            &[v(0.0, -0.7, -1.35), v(0.0, -1.6, -1.72), v(0.0, -2.4, -2.02), v(0.0, -2.95, -2.12)].map(|q| ll.p(q)),
            &[0.85, 0.72, 0.5, cfg.pick(0.3, 0.45)].map(|r| ll.s * r),
            &[0.5, 0.42, 0.36, cfg.pick(0.29, 0.42)].map(|r| ll.s * r),
            ll.r * v(0.0, 0.0, 1.0),
            |_: f64, _: f64| 0.0,
        ),
        0.18,
    );
    f.add(
        limb(
            &[ll.p(v(0.0, -0.9, -1.2)), ll.p(v(0.0, -1.7, -1.36)), ll.p(v(0.0, -2.25, -1.42))],
            &[0.42, cfg.pick(0.36, 0.5), cfg.pick(0.31, 0.45)],
            4,
        ),
        0.12,
    );
    for s in [-1.0, 1.0] {
        f.sub(ll.ell(v(s * 0.55, -1.75, 0.1), v(0.13, 0.26, 0.12), rot(-12.0, 0.0, s * 12.0)), 0.04); // nostril
                                                                                                      // diamond eye: a raised
                                                                                                      // lid, a hollow, the ball
                                                                                                      // and a slit pupil
        let rr = rot(-6.0, s * 8.0, s * 33.0);
        let q = v(s * 0.93, -1.33, 0.42);
        let o = rr * v(0.0, -1.0, 0.0);
        f.add(diamond(ll, q, rr, 0.95, 0.74, 0.2, 0.12), 0.22);
        f.sub(diamond(ll, q + o * 0.3, rr, 0.72, 0.54, 0.24, 0.03), 0.05);
        f.add(ll.ell(q - o * 0.02, v(0.5, 0.26, 0.38), rr), 0.02);
        f.sub(ll.ell(q + o * 0.3, v(cfg.pick(0.13, 0.16), 0.2, 0.27), rr), 0.02);
    }
}

/// Size of the wave at the angle p from WD: 1 in the middle, dying into the swell at both ends.
fn env(p: f64) -> f64 {
    0.03 + 0.95 * (-(p.abs() / 0.62).powf(2.6)).exp()
}

fn wave(cfg: &Cfg) -> impl Prim + 'static {
    let cfg = *cfg;
    let u = linspace(0.0, 1.0, PRO.len()).collect::<Vec<_>>();
    let fn_ = move |at: V3| {
        let p = at[1].atan2(at[0]) - WD;
        let p = p.sin().atan2(p.cos());
        let e = env(p);
        let (x, y) = ((at[0].hypot(at[1]) - P0[0]) / e + P0[0], (at[2] - P0[1]) / e);
        let near = |(i, q): (usize, &V3)| ((q[0] - x).powi(2) + (q[1] - y).powi(2), i);
        let (d, i) = PRO.iter().enumerate().map(near).fold((f64::MAX, 0), |a, b| if b.0 < a.0 { b } else { a });
        let d = d.sqrt();
        // streaks of water drawn up the face, fanning toward the lip
        let g = p * (1.0 + 0.25 * u[i]);
        let streak = 0.65 * ((cfg.pick(12.0, 9.0) * g + 1.6 * u[i] + 0.4 * (6.0 * u[i]).sin()).cos().powi(2) + 0.02).sqrt() - 0.5;
        let streak = streak
            + cfg.pick(0.45, 0.2) * ((cfg.pick(31.0, 17.0) * g - 1.1 * u[i] + 0.8 * (5.0 * p).sin()).sin().powi(2) + 0.03).sqrt();
        let th = (PT[i] * e.powf(0.6)).max(cfg.pick(0.64, 1.1) * (e / 0.22).clamp(0.0, 1.0))
            + cfg.pick(0.2, 0.2) * streak * (3.0 * u[i]).clamp(0.0, 1.0) * (e * 2.0 - 0.3).clamp(0.0, 1.0);
        (d * e - th) * 0.7
    };
    Func(fn_, v(-11.6, -11.6, -0.7), v(11.6, 11.6, 13.5))
}

/// World point of the profile's middle line at angle p from WD and fraction k of its length; and the inward direction.
fn on_wave(p: f64, k: f64) -> (V3, V3, f64) {
    let q = PRO[(k * (PRO.len() as f64 - 1.0)) as usize];
    let e = env(p);
    let (r, z) = (P0[0] + (q[0] - P0[0]) * e, q[1] * e);
    let a = p + WD;
    (v(r * a.cos(), r * a.sin(), z), v(-a.cos(), -a.sin(), 0.0), e)
}

fn foam(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let pp = linspace(-0.6, 0.62, cfg.choose(15, 9)).collect::<Vec<_>>();
    for (n, p) in pp.iter().copied().enumerate() {
        // the claws of the breaking crest
        let (c, w, e) = on_wave(p, 0.97);
        let tn = v(-(p + WD).sin(), (p + WD).cos(), 0.0) * rng.uniform(-0.35, 0.35);
        let ln = (if n % 2 == 1 { 1.5 } else { 1.0 }) * (0.45 + 0.6 * e);
        let r = cfg.pick(0.46, 0.68);
        f.add(
            limb(
                &[
                    c,
                    c + (w * 0.55 + tn * 0.4) * ln + v(0.0, 0.0, -0.25 * ln),
                    c + (w * 0.75 + tn) * ln + v(0.0, 0.0, -0.95 * ln),
                    c + (w * 0.42 + tn * 1.3) * ln + v(0.0, 0.0, -1.35 * ln),
                ],
                &[r * 1.35, r * 1.15, r * 1.0, cfg.pick(0.4, 0.68)],
                4,
            ),
            0.2,
        );
    }
    for _ in 0..cfg.choose(70, 30) {
        // froth rolling over the top of it
        let (p, k) = (rng.uniform(-0.72, 0.74), rng.uniform(0.74, 0.98));
        let (c, w, e) = on_wave(p, k);
        let th = interp(k, &linspace(0.0, 1.0, PT.len()).collect::<Vec<_>>(), &PT) * e;
        f.add(
            Sphere(c + v(0.0, 0.0, th * 0.85) + w * rng.uniform(0.0, 0.4) * th, rng.uniform(0.32, 0.55) + cfg.pick(0.0, 0.12)),
            0.1,
        );
    }
}

fn sea(cfg: &Cfg, seed: u64) -> impl Prim + 'static {
    let cfg = *cfg;
    let (n1, n2, n3) = (Noise2::new(1.1, seed), Noise2::new(3.4, seed + 1), Noise2::new(0.55, seed + 2));
    let fn_ = move |p: V3| {
        let rrr = p[0].hypot(p[1]);
        let rr = (p[0] - ROCK[0]).hypot((p[1] - ROCK[1]) * 1.05);
        let ph = 1.25 * (p[0] * WD.cos() + p[1] * WD.sin()) + 1.1 * n2.at(p[0], p[1]);
        let h = 0.45 + 0.3 * (1.0 - ((0.5 * ph).sin().powi(2) + 0.03).sqrt() * 2.0 + 0.5) * 0.8 + 0.07 * n1.at(p[0], p[1]);
        let ring = (-((rr - 5.9 - 0.5 * n2.at(p[0], p[1])) / 0.5).powi(2)).exp(); // wash round the rock
        let h = h + ring * (0.28 + cfg.pick(0.16, 0.08) * n3.at(p[0], p[1]));
        let fade = ((11.55 - rrr) / 1.1).clamp(0.0, 1.0);
        let h = (h + 0.25) * fade * fade * (3.0 - 2.0 * fade) - 0.25;
        (p[2] - h) * 0.6
    };
    Func(fn_, v(-11.6, -11.6, -0.7), v(11.6, 11.6, 2.4))
}

fn rock(seed: u64) -> impl Prim {
    let (nz, nf) = (Noise3::new(2.0, seed + 5), Noise3::new(0.7, seed + 6));
    let mut rng = Rng::new(seed);
    let mut planes = Vec::new();
    for i in 0..11 {
        // facets
        let a = 2.0 * PI * i as f64 / 11.0 + rng.uniform(-0.2, 0.2);
        planes.push((v(a.cos(), a.sin(), rng.uniform(0.35, 1.0)).unit(), rng.uniform(4.3, 5.0)));
    }
    let fn_ = move |p: V3| {
        let (x, y) = (p[0] - ROCK[0], p[1] - ROCK[1]);
        let mut d = p[2] - 2.35 - 0.06 * x + 0.05 * y;
        for (n, r) in planes.iter().copied() {
            d = smax(d, x * n[0] + y * n[1] + p[2] * n[2] - r, 0.25);
        }
        (d + 0.28 * nz.at(p) + 0.15 * nf.at(p) + 0.18 * (2.6 * p[2] + 0.5 * x).sin().abs().powi(6)) * 0.8
    };
    Func(fn_, v(-6.4, -6.4, -0.7), v(6.4, 6.6, 3.0))
}

/// The news sheet: a limp sheet on the water, solid beneath, with the picture and the writing in relief.
fn paper(cfg: &Cfg) -> impl Prim + 'static {
    let cfg = *cfg;
    let (c, s) = (7.0_f64.to_radians().cos(), 7.0_f64.to_radians().sin());
    let (hw, hh) = (2.75, 2.0);
    let ink = cfg.pick(0.17, 0.18);
    let w = cfg.pick(0.17, 0.27);
    let seg = move |u: f64, vv: f64, a: &[f64], b: &[f64], r: f64| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let t = (((u - a[0]) * dx + (vv - a[1]) * dy) / (dx * dx + dy * dy + 1e-09)).clamp(0.0, 1.0);
        (u - a[0] - dx * t).hypot(vv - a[1] - dy * t) - r
    };
    let art = move |u: f64, vv: f64| {
        let d = (u + 1.1).hypot(vv - 0.95) - 0.47; // head
        let d = d.min(seg(u, vv, &[-1.4, 0.9], &[-2.1, 0.66], w * 0.9)); // beak
        let mut d = d.min(seg(u, vv, &[-1.1, 0.15], &[-1.1, -0.4], 0.3)); // body
        for x in [-1.85, -1.1, -0.35] {
            // three tails
            d = d.min(seg(u, vv, &[-1.1, -0.4], &[x, -1.35], w));
        }
        let d = d.min(seg(u, vv, &[-0.62, 0.95], &[-0.25, -1.0], w)); // hair
        let mut d = d.max(0.13 - (u + 1.27).hypot(vv - 1.0)); // eye
        for (x, ends) in [(0.75, [1.5, -1.45]), (1.75, [1.5, -0.9])] {
            // columns of characters
            let mut y = ends[0];
            let mut k = 0;
            let step = cfg.pick(0.85, 1.1);
            while y > ends[1] + 0.3 {
                d = d.min(seg(u, vv, &[x - 0.28, y], &[x + 0.28, y - 0.05], w * 0.65));
                d = d.min(seg(
                    u,
                    vv,
                    &[x + (if k % 2 == 1 { -0.12 } else { 0.1 }), y + 0.12],
                    &[x + (if k % 2 == 1 { 0.16 } else { -0.16 }), y - 0.32],
                    w * 0.65,
                ));
                y -= step;
                k += 1;
            }
        }
        d
    };
    let fn_ = move |p: V3| {
        let (x, y) = (p[0] - PAPER[0], p[1] - PAPER[1]);
        let (u, vv) = (c * x + s * y, -s * x + c * y);
        let curl =
            if u * vv > 0.0 { cfg.pick(0.5, 0.25) * ((u.abs() + vv.abs() - 3.5) / 1.2).clamp(0.0, 1.0).powi(2) } else { 0.0 };
        let top = 1.42 + 0.13 * (1.3 * u + 0.6).sin() + 0.1 * (1.7 * vv + u).sin() + 0.12 * vv + curl;
        let top = top + ink * (0.5 - art(u, vv) / 0.12).clamp(0.0, 1.0);
        let e = smax(u.abs() - hw - 0.05 * (5.0 * vv).sin(), vv.abs() - hh - 0.05 * (4.0 * u).sin(), 0.05);
        smax((p[2] - top) * 0.75, e + 0.35 * (top - 0.55 - p[2]).clamp(0.0, 1.0), 0.06)
    };
    Func(fn_, v(PAPER[0] - 3.2, PAPER[1] - 2.7, 0.0), v(PAPER[0] + 3.2, PAPER[1] + 2.7, 2.7))
}

fn hair(cfg: &Cfg, f: &mut Field, rng: &mut Rng, ll: &Local) {
    // the mantle under the locks
    let mm =
        vec![v(0.1, 0.9, 18.2), v(-0.1, 1.9, 15.2), v(-0.35, 2.5, 11.5), v(-0.9, 3.1, 7.5), v(-1.7, 3.8, 3.8), v(-2.4, 4.3, 0.9)];
    f.add(
        Skin::new(
            &mm,
            &[1.5, 2.2, 2.6, 2.8, 3.1, 3.4],
            &[1.0, 1.05, 1.0, 0.95, 0.9, 0.7],
            v(0.0, 1.0, 0.0),
            strands(cfg.pick(26.0, 14.0), 0.2, 0.03, 0.0),
        ),
        0.3,
    );
    f.add(cap(cfg, ll), 0.12);
    let rising: Vec<V3> = mm.iter().rev().copied().collect();
    let heights: Vec<f64> = rising.iter().map(|p| p[2]).collect();
    let n = cfg.choose(15, 10);
    for j in 0..n {
        // locks over the mantle, from the parting round the back
        let t = 2.0 * j as f64 / (n as f64 - 1.0) - 1.0; // 1 on its right, +1 on its left
        let a = t * 1.75;
        let out = 1.0 + 0.25 * (j % 2) as f64;
        let sweep = 2.6 + 1.2 * (1.0 - t) / 2.0 + rng.uniform(-0.5, 0.5);
        let ends = if j % 3 > 0 { 0.8 } else { rng.uniform(1.4, 2.4) };
        let mut pts = vec![ll.p(v(1.0 * a.sin(), 0.5 + 0.9 * a.cos(), 1.75))];
        for (z, rx, ry) in
            [(17.0, 2.35, 2.1), (14.0, 2.75, 1.5), (10.5, 3.1, 1.25), (6.8, 3.3, 1.2), (3.4, 3.9, 1.3), (ends, 4.7, 1.6)]
        {
            let q = (18.2 - z) / 17.4;
            let V3([cx, cy, _]) = interp3(z, &heights, &rising);
            let wob = 0.45 * (6.5 * q + 1.7 * j as f64).sin() * q;
            pts.push(v(cx - (sweep - 2.4) * q * q + rx * a.sin() + wob, cy + ry * a.cos() * out - 0.2 + 0.5 * q * q, z));
        }
        let r = cfg.pick(0.64, 0.84) * rng.uniform(0.92, 1.12);
        f.add(
            Skin::new(
                &pts,
                &[r * 0.8, r * 1.1, r * 1.2, r * 1.2, r * 1.1, r * 0.9, cfg.pick(0.44, 0.64)],
                &[r * 0.6, r * 0.8, r * 0.85, r * 0.85, r * 0.8, r * 0.7, cfg.pick(0.42, 0.62)],
                v(a.sin(), a.cos(), 0.0),
                strands(cfg.pick(8.0, 5.0), cfg.pick(0.15, 0.13), 0.12, j as f64),
            ),
            0.1,
        );
    }
    // side locks falling in front of the shoulders
    for (s, pts) in [
        (
            -1.0,
            vec![
                v(-1.5, -0.4, 18.6),
                v(-2.35, -0.9, 16.6),
                v(-2.6, -1.5, 14.0),
                v(-2.75, -1.6, 11.0),
                v(-3.4, -1.2, 7.6),
                v(-4.7, -0.9, 5.2),
                v(-5.6, -1.3, 4.0),
            ],
        ),
        (
            -1.0,
            vec![
                v(-1.7, 0.1, 18.4),
                v(-2.6, 0.0, 16.0),
                v(-3.0, -0.4, 13.0),
                v(-3.3, -0.2, 9.5),
                v(-4.3, 0.5, 6.0),
                v(-5.6, 0.9, 3.2),
                v(-6.4, 0.7, 1.2),
            ],
        ),
        (
            1.0,
            vec![
                v(1.5, -0.5, 18.6),
                v(2.4, -1.0, 16.6),
                v(2.55, -1.6, 14.0),
                v(2.5, -1.75, 11.2),
                v(2.45, -1.6, 8.6),
                v(2.9, -1.7, 6.6),
                v(2.6, -2.3, 5.5),
            ],
        ),
        (
            1.0,
            vec![
                v(1.7, 0.1, 18.4),
                v(2.65, 0.0, 16.0),
                v(2.95, -0.3, 13.0),
                v(2.95, 0.0, 9.5),
                v(3.1, 0.7, 6.0),
                v(3.4, 1.4, 3.6),
                v(3.2, 2.0, 1.6),
            ],
        ),
    ] {
        let r = cfg.pick(0.62, 0.8);
        f.add(
            Skin::new(
                &pts,
                &[r * 0.8, r * 1.1, r * 1.15, r * 1.1, r, r * 0.8, cfg.pick(0.44, 0.64)],
                &[r * 0.7, r * 0.8, r * 0.8, r * 0.8, r * 0.75, r * 0.7, cfg.pick(0.42, 0.62)],
                v(s * 0.8, -0.6, 0.0),
                strands(cfg.pick(8.0, 5.0), cfg.pick(0.15, 0.13), 0.15, 0.4),
            ),
            0.1,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1846;
    let (_, hh, r_top) = base_dims(25.0);
    let mut f = Field::new(v(-r_top, -r_top, -0.7), v(r_top, r_top, 22.5), cfg.vox(0.085));
    let mut rng = Rng::new(seed);
    f.add(sea(cfg, seed), 0.0);
    f.add(rock(seed), 0.12);
    f.add(wave(cfg), 0.6);
    foam(cfg, &mut f, &mut rng);
    f.add(paper(cfg), 0.05);
    for [a, r] in [[-1.55_f64, 4.3_f64], [-1.2, 4.7], [-1.9, 4.75], [2.75, 4.5], [3.05, 4.9], [-0.15, 4.4], [0.15, 4.8]] {
        // limpets
        let c = v(ROCK[0] + r * a.cos(), ROCK[1] + r * a.sin(), 1.0);
        if let Some(s) = f.surface_point(c - v(0.0, 0.0, 0.8), v(0.0, 0.0, 1.0), 4.0) {
            let o = v(a.cos(), a.sin(), 1.0).unit();
            f.add(Cone(s - o * 0.1, s + o * 0.42, cfg.pick(0.52, 0.72), cfg.pick(0.16, 0.45)), 0.03);
        }
    }
    // tails, from the tip up into the hips
    let hip = v(0.0, 0.8, 5.6);
    for pts in [
        vec![v(-4.5, -4.0, 2.55), v(-3.7, -3.1, 2.5), v(-2.7, -1.9, 2.9), v(-1.4, -0.5, 4.1), hip],
        vec![v(4.6, -3.8, 2.55), v(3.8, -2.9, 2.5), v(2.8, -1.8, 2.9), v(1.4, -0.5, 4.1), hip],
        vec![v(-0.1, 6.4, 3.2), v(-0.1, 5.2, 2.6), v(0.0, 3.6, 2.8), v(0.0, 2.0, 4.0), hip],
    ] {
        let d = pts[0] - pts[1];
        let rr = vec![cfg.pick(0.55, 0.65), 0.8, 1.15, 1.6, 1.8];
        f.add(scaly(cfg, &pts, &rr, &rr, v(0.0, 0.0, 1.0), cfg.pick(11.0, 8.0)), 0.15);
        f.add(
            fan(
                cfg,
                pts[0] - d.unit() * 0.35,
                d + v(0.0, 0.0, 0.1),
                v(0.0, 0.0, 1.0),
                cfg.pick(2.7, 2.7),
                1.0,
                cfg.pick(7.0, 5.0),
                cfg.pick(0.43, 0.62),
                0.12,
            ),
            0.15,
        );
    }
    // body
    let pp = vec![
        v(0.0, 0.9, 4.4),
        v(0.25, 0.6, 6.6),
        v(0.4, 0.45, 9.2),
        v(0.1, 0.1, 11.8),
        v(-0.1, 0.1, 13.8),
        v(0.0, -0.1, 15.4),
        v(0.0, -0.2, 16.6),
    ];
    f.add(
        scaly(
            cfg,
            &pp,
            &[1.7, 2.45, 2.15, 2.4, 2.05, 1.35, 1.3],
            &[1.5, 2.05, 1.8, 2.0, 1.75, 1.3, 1.3],
            v(0.0, -1.0, 0.0),
            cfg.pick(17.0, 12.0),
        ),
        0.2,
    );
    // head
    let ll = Local { c: v(0.05, -0.6, 17.9), r: rot(-4.0, 3.0, 10.0), s: 1.25 };
    hair(cfg, &mut f, &mut rng, &ll);
    head(cfg, &mut f, &ll);
    for s in [-1.0, 1.0] {
        // ear fins through the hair
        f.add(
            fan(
                cfg,
                ll.p(v(s * 1.75, -0.15, 0.1)),
                ll.r * v(s * 1.0, 0.45, 0.45),
                ll.r * v(s * 0.3, -1.0, 0.2),
                2.0,
                0.75,
                cfg.pick(5.0, 4.0),
                cfg.pick(0.43, 0.62),
                0.1,
            ),
            0.12,
        );
    }
    let head_top = ll.p(v(0.0, 0.4, 2.35))[2];
    // keep it on the plate, then seat it
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.15)));
    f.floor(-0.6);
    f.fill_voids();
    f.map(|_, d| if d.abs() < 1e-4 { 1e-4 } else { d });
    let m = f.to_solid()?;
    // simplifying merges the flat facets of the water
    let m = largest(m).simplify(0.005).translate(0.0, 0.0, hh);
    figure(bevel_base(25.0, cfg).union(&m), &[("head_top", head_top)])
}
