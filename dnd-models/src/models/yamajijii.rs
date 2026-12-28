//! Yama-jijii, Medium, 25 mm base: the mountain old man of Japanese (Tosa) folklore, a shaggy hermit with one great eye and
//! one leg, who hops through the deep mountains, leaves a line of single footprints in the snow and has a voice that
//! shakes the forest.
use crate::bases::base_dims;
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::limbs::limb;
use crate::kits::monster::barlgura::{coat, lock};
use crate::kits::monster::yokai;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Field, Func, Local, Prim, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::LazyLock;

const ROCK: V3 = v(0.2, 0.9, 0.3);
const ROCK_TOP: f64 = 2.5;
const ANKLE: V3 = v(0.3, 3.4, 5.6);
const KNEE: V3 = v(0.9, -2.3, 9.0);
const PELVIS: V3 = v(0.1, 3.1, 11.3);
const CHEST: V3 = v(0.0, 0.7, 15.6);
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.1, -3.3, 19.6), r: rot(2.0, 5.0, 10.0), s: 1.06 });
const LOG: V3 = v(1.6, -7.7, 0.3);
const STAFF: [V3; 5] = [v(-6.3, -7.2, 0.2), v(-6.9, -5.6, 6.5), v(-6.7, -4.7, 13.4), v(-7.5, -3.7, 19.0), v(-7.0, -2.9, 23.4)];
const HAND_R: V3 = v(-6.7, -4.7, 13.4);
const STEPS: [V3; 2] = [v(-1.6, 8.4, 6.0), v(-6.0, 9.0, 60.0)];
/// Drifted snow, thrown into rings round the split log by the shout.
fn snow(cfg: &Cfg, rr: f64, seed: u64) -> impl Prim + 'static {
    let cfg = *cfg;
    let (n1, n2) = (Noise3::new(3.6, seed), Noise3::new(1.0, seed + 1));
    let amp = cfg.pick(0.2, 0.17);
    let fn_ = move |p: V3| {
        let h = 0.55 + 0.3 * n1.at(v(p[0], p[1], 0.0 * p[2])) + 0.05 * n2.at(v(p[0], p[1], 0.0 * p[2]));
        let r = ((p[0] - LOG[0]).powi(2) + (p[1] - LOG[1]).powi(2)).sqrt() + 0.25 * n2.at(v(p[0] * 0.6, p[1] * 0.6, 0.0 * p[2]));
        let w = ((r - 2.3) / 0.5).clamp(0.0, 1.0) * ((9.5 - r) / 5.0).clamp(0.0, 1.0);
        let h = h + amp * w * ((2.0 * PI * r / 1.45).cos() + 0.3);
        let q = ((rr - 0.2 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 1.3).clamp(0.0, 1.0);
        (p[2] - 0.05 - h * q.sqrt()) * 0.8
    };
    Func(fn_, v(-rr, -rr, -0.7), v(rr, rr, 1.9))
}

fn footprint(cfg: &Cfg, f: &mut Field, x: f64, y: f64, yaw: f64) {
    let ll = Local { c: v(x, y, 0.8), r: rot(0.0, 0.0, yaw), s: 1.0 };
    f.sub(ll.ell(v(0.0, 0.9, 0.0), v(0.85, 1.0, 0.6), M3::ID), 0.1);
    f.sub(ll.ell(v(0.0, -0.7, 0.0), v(1.05, 1.2, 0.6), M3::ID), 0.15);
    for i in 0..cfg.choose(5, 0) {
        f.sub(ll.sphere(v(-0.95 + 0.47 * i as f64, -2.15 - 0.3 * (i as f64 * 0.8 + 0.4).sin(), 0.0), 0.3), 0.05);
    }
}

/// Length of log along d from axis_pt, furrowed bark and ringed ends. cut: (normal, offset) of a split face, keeping the side it
/// points away from.
fn bark(cfg: &Cfg, axis_pt: V3, d: V3, r0: f64, ll: f64, seed: u64, cut: Option<(V3, f64)>) -> impl Prim + 'static {
    let cfg = *cfg;
    let d = d.unit();
    let e1 = d.cross(v(0.2, 1.0, 0.1)).unit();
    let e2 = d.cross(e1);
    let nz = Noise3::new(1.5, seed);
    let small = r0 < 1.2;
    let (amp, pitch) = (cfg.pick(0.2, 0.12) * (if small { 0.55 } else { 1.0 }), cfg.pick(0.6, 0.95));
    let m0 = if small { 3.0 } else { 8.0 };
    let fn_ = move |p: V3| {
        let q = v(p[0] - axis_pt[0], p[1] - axis_pt[1], p[2] - axis_pt[2]);
        let [a, x, y] = [d, e1, e2].map(|e| e[0] * q[0] + e[1] * q[1] + e[2] * q[2]);
        let (r, th) = ((x * x + y * y).sqrt(), y.atan2(x));
        let n = nz.at(p);
        let side = r - r0 - amp * ((m0 * th + 1.3 * n + 0.4 * (1.3 * a).sin()).sin().abs().sqrt() - 0.7) - 0.08 * n;
        let rings = if r < r0 - 0.4 { cfg.pick(0.09, 0.05) * (2.0 * PI * r / pitch).cos() } else { 0.0 };
        let mut g = smax(side * 0.75, ((-a).max(a - ll) - rings) * 0.85, 0.12);
        if let Some(cut) = cut {
            let (c, o) = cut;
            g = smax(
                g,
                (c[0] * q[0] + c[1] * q[1] + c[2] * q[2] - o
                    + 0.13 * (5.5 * (d.cross(c)[0] * q[0] + d.cross(c)[1] * q[1] + d.cross(c)[2] * q[2]) + 0.8 * n).sin())
                    * 0.8,
                0.08,
            );
        }
        g
    };
    let e = axis_pt + d * ll;
    let m = r0 + 0.6;
    Func(fn_, axis_pt.min(e) - V3::splat(m), axis_pt.max(e) + V3::splat(m))
}

/// The chopping log: two halves falling apart, splinters bursting out of the cleft.
fn split_log(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for s in [-1.0_f64, 1.0] {
        let a = (21.0 * s).to_radians();
        let d = v(a.sin(), 0.06, a.cos());
        let c = v(0.0, 1.0, 0.0).cross(d).unit() * -s; // split face, toward the cleft
        f.add(bark(cfg, LOG + v(s * 0.25, 0.0, -0.3), d, 2.25, 5.0, (40.0 + s) as u64, Some((c, 0.0))), 0.05);
    }
    f.add(Ellipsoid(LOG + UP * 0.2, v(1.6, 2.0, 1.2), M3::ID), 0.2);
    for [x, y, z, ln] in [
        [-0.35, -0.9, 1.0, 4.4],
        [0.3, -0.2, 1.0, 6.2],
        [-0.15, 0.8, 1.0, 5.1],
        [0.55, -1.2, 1.0, 3.2],
        [-0.7, 0.2, 1.0, 3.6],
        [0.5, 0.9, 1.0, 4.0],
    ] {
        let d = v(x, y * 0.42, z).unit();
        let p = LOG + v(x * 0.6, y, 0.5);
        let t = d.cross(v(0.0, 1.0, 0.0)) * rng.uniform(-0.5, 0.5);
        f.add(limb(&[p, p + d * ln * 0.55 + t * 0.4, p + d * ln], &[0.62, 0.5, cfg.pick(0.3, 0.57)], 4), 0.06);
    }
    for (x, y, a) in [(5.6, -8.0, 30.0), (-2.3, -9.6, 140.0), (5.2, -4.6, 80.0)] {
        // chips on the snow
        if let Some(q) = f.surface_point(v(x, y, -0.4), UP, 4.0) {
            f.add(Ellipsoid(q + UP * 0.12, v(1.15, cfg.pick(0.42, 0.6), cfg.pick(0.34, 0.55)), rot(12.0, -14.0, a)), 0.05);
        }
    }
}

fn stump(cfg: &Cfg, f: &mut Field) {
    let c = v(-7.4, 3.7, 0.0);
    f.add(bark(cfg, c, v(0.05, 0.1, 1.0), 2.1, 3.4, 51, None), 0.12);
    for a in [150.0_f64, 215.0, 280.0, 20.0] {
        // roots
        let o = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        f.add(limb(&[c + o * 1.6 + UP * 1.5, c + o * 2.4 + UP * 0.8, c + o * 3.1 + UP * 0.2], &[0.7, 0.6, 0.45], 4), 0.3);
    }
    f.add(Func(cap(cfg, c + v(-0.7, 1.1, 3.55), v(2.1, 1.75, 0.95), 5), c + v(-3.2, -1.2, 2.4), c + v(2.0, 3.3, 5.0)), 0.25);
    // slipping over the edge
    f.add(limb(&[c + v(-1.9, 1.3, 3.5), c + v(-2.4, 1.5, 2.8), c + v(-2.4, 1.5, 2.0)], &[0.8, 0.62, 0.42], 5), 0.3);
}

/// Pillow of snow with a flat underside.
fn cap(cfg: &Cfg, c: V3, rad: V3, seed: u64) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
    let cfg = *cfg;
    let (e, nz) = (Ellipsoid(c, rad, M3::ID), Noise3::new(0.9, seed));
    move |p: V3| {
        smax(
            e.at(p) + 0.2 * nz.at(v(p[0] * 0.7, p[1] * 0.7, p[2] * 0.7)),
            c[2] - cfg.pick(0.3, 0.85) * rad[2] - 0.2 * nz.at(v(p[0], p[1], 0.0 * p[2])) - p[2],
            0.2,
        )
    }
}

/// Young pine: needled boughs weighed down by a ridge of snow along each.
fn pine(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let pp = [v(7.4, 5.6, 0.2), v(7.6, 6.2, 4.0), v(7.0, 6.6, 8.0), v(6.5, 6.6, 11.0), v(6.6, 6.4, 13.2)];
    f.add(limb(&pp, &[0.9, 0.75, 0.62, 0.52, cfg.pick(0.36, 0.57)], 6), 0.15);
    let at = |z: f64| {
        V3([0, 1, 2].map(|i| {
            interp(
                z,
                &pp.iter().copied().map(|q| q[2]).collect::<Vec<_>>(),
                &pp.iter().copied().map(|q| q[i]).collect::<Vec<_>>(),
            )
        }))
    };
    let nz = Noise3::new(0.9, 31);
    for (z, a, mut ll) in [
        (3.4_f64, 250.0_f64, 3.9_f64),
        (3.9, 130.0, 4.2),
        (4.6, 10.0, 2.6),
        (6.2, 200.0, 3.7),
        (6.8, 305.0, 3.4),
        (7.2, 85.0, 3.4),
        (9.0, 145.0, 2.9),
        (9.4, 255.0, 2.8),
        (9.7, 20.0, 2.5),
        (11.4, 200.0, 1.9),
        (11.6, 320.0, 1.8),
        (11.8, 85.0, 1.8),
    ] {
        let a = a.to_radians();
        let (o, q) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        let b = at(z);
        // keep clear of the rim
        while (b + o * (ll + 0.75))[0].hypot((b + o * (ll + 0.75))[1]) > 12.2 {
            ll -= 0.1;
        }
        let bb = vec![b, b + o * ll * 0.45 + UP * 0.35, b + o * ll * 0.8 - UP * 0.2, b + o * ll - UP * 0.75];
        f.add(limb(&bb, &[0.5, 0.48, 0.44, cfg.pick(0.34, 0.57)], 5), 0.1);
        let m = cfg.choose(((ll / 0.8) as usize).max(2), ((ll / 1.05) as usize).max(2));
        for i in 0..m {
            // needle sprays to both sides, pointing outward and down
            let t = 0.3 + 0.66 * i as f64 / (m as f64 - 1.0);
            let c = b + o * ll * t + UP * (0.35 * (PI * (t / 0.9).min(1.0)).sin() - 0.65 * (t - 0.5).max(0.0));
            let ln = (0.65 + 0.42 * ll * (1.0 - t).powf(0.7)) * rng.uniform(0.85, 1.1) + 0.35;
            for s in [-1.0, 1.0] {
                let d = (o * 0.75 + q * s - UP * rng.uniform(0.3, 0.55)).unit();
                f.add(
                    limb(
                        &[c, c + d * ln * 0.55 + UP * 0.1, c + d * ln],
                        &[cfg.pick(0.4, 0.57), cfg.pick(0.4, 0.57), cfg.pick(0.33, 0.57)],
                        3,
                    ),
                    0.05,
                );
            }
        }
        let ss = vec![b + o * ll * 0.18 + UP * 0.5, b + o * ll * 0.5 + UP * 0.7, b + o * ll * 0.82 + UP * 0.1];
        let snow = limb(&ss, &[0.5, 0.4 + 0.09 * ll, 0.42], 6);
        let (lo, hi) = snow.bbox();
        f.add(Func(|p: V3| snow.at(p) + 0.14 * nz.at(p), lo - V3::splat(0.2), hi + V3::splat(0.2)), 0.12);
    }
}

fn body(cfg: &Cfg, f: &mut Field) {
    f.add(Ellipsoid(PELVIS, v(2.35, 2.1, 1.9), M3::ID), 0.0);
    f.add(limb(&[PELVIS, PELVIS * 0.5 + CHEST * 0.5 + v(0.0, 0.35, 0.0), CHEST], &[2.1, 1.95, 2.2], 6), 0.6);
    f.add(Ellipsoid(CHEST, v(3.0, 2.1, 2.7), rot(30.0, 0.0, 0.0)), 0.7);
    f.add(limb(&[CHEST + v(-2.6, 0.6, 1.5), CHEST + v(0.0, 1.0, 2.0), CHEST + v(2.6, 0.8, 1.6)], &[1.35, 1.5, 1.35], 6), 0.6);
    f.add(limb(&[CHEST + v(0.0, 0.3, 1.8), HEAD.p(v(0.0, 1.2, -1.2)), HEAD.p(v(0.0, 0.4, 0.0))], &[1.7, 1.45, 1.5], 6), 0.5);
    for i in 0..cfg.choose(4, 0) {
        // ribs of the lean old chest
        for s in [-1.0, 1.0] {
            let c = CHEST + v(0.0, -0.55 * i as f64 * 0.0 + 0.35 * i as f64 - 0.3, 0.5 - 0.72 * i as f64);
            let pp = [0.35_f64, 0.8, 1.25]
                .into_iter()
                .map(|b| f.surface_point(c, v(s * b.sin(), -b.cos(), -0.25 - 0.1 * b).unit(), 5.0))
                .collect::<Option<Vec<_>>>();
            if let Some(pp) = pp {
                f.sub(limb(&pp, &[0.1, 0.17, 0.1], 6), 0.2);
            }
        }
    }
}

/// The one leg: heavy thigh, bony knee, knotted calf, and a great splayed foot gripping the boulder.
fn leg(cfg: &Cfg, f: &mut Field) {
    f.add(limb(&[PELVIS + v(0.1, -0.2, -0.3), PELVIS * 0.5 + KNEE * 0.5 + UP * 0.1, KNEE], &[2.15, 2.05, 1.45], 6), 0.6);
    f.add(limb(&[KNEE, KNEE * 0.55 + ANKLE * 0.45 + v(0.0, 0.35, -0.15), ANKLE], &[1.4, 1.5, 0.95], 6), 0.3);
    f.add(Ellipsoid(KNEE + v(0.0, -0.65, 0.05), v(1.1, 0.9, 1.15), M3::ID), 0.3);
    for i in 0..cfg.choose(2, 0) {
        // skin wrinkled over the kneecap
        f.sub(
            limb(
                &[
                    KNEE + v(-1.0, -0.95, 0.95 - 1.75 * i as f64),
                    KNEE + v(0.0, -1.62 + 0.1 * i as f64, 0.75 - 1.5 * i as f64),
                    KNEE + v(1.0, -0.95, 0.95 - 1.75 * i as f64),
                ],
                &[0.1, 0.17, 0.1],
                6,
            ),
            0.15,
        );
    }
    f.add(limb(&[KNEE * 0.35 + ANKLE * 0.65 + v(0.0, 0.9, 0.2), ANKLE + v(0.0, 0.75, -0.6)], &[0.6, 0.5], 6), 0.3); // tendon
    let z = ROCK_TOP;
    let (heel, ball) = (ANKLE + v(0.0, 0.85, -1.35), v(0.35, -1.1, z + 0.75));
    f.add(limb(&[ANKLE, heel], &[1.0, 1.1], 6), 0.3);
    f.add(limb(&[ANKLE + v(0.0, -0.3, -0.4), ANKLE * 0.5 + ball * 0.5 + UP * 0.1, ball], &[1.05, 1.05, 0.9], 6), 0.4);
    f.add(limb(&[heel, ball], &[1.0, 0.85], 6), 0.4);
    f.add(Ellipsoid(ball, v(1.95, 1.35, 0.85), rot(8.0, 0.0, 0.0)), 0.4);
    for s in [-1.0, 1.0] {
        f.add(Sphere(ANKLE + v(s * 0.85, 0.1, -0.1), 0.5), 0.2);
    }
    for i in 0..5 {
        // toes spread and curled over the edge, the big toe on his left
        let x = [-1.75, -0.95, -0.15, 0.7, 1.85][i];
        let (r, ln) = ([0.46, 0.5, 0.52, 0.55, 0.78][i], [1.5, 1.9, 2.15, 2.3, 2.2][i]);
        let r = f64::max(r, cfg.pick(0.0, 0.54));
        let b = v(0.35 + x * 0.85, -1.5, z + 0.75);
        let pp = vec![b, b + v(x * 0.16, -ln * 0.5, 0.25), b + v(x * 0.26, -ln, -0.2), b + v(x * 0.28, -ln - 0.15, -0.75)];
        f.add(limb(&pp, &[r, r * cfg.pick(0.95, 1.0), r, r * cfg.pick(0.8, 0.95)], 5), 0.08);
        if !cfg.fdm {
            // nail
            f.add(Ellipsoid(pp[2] + v(0.0, -r * 0.55, r * 0.55), v(r * 0.62, r * 0.55, r * 0.4), rot(40.0, 0.0, 0.0)), 0.02);
        }
    }
}

/// Knuckly old hand. d: finger direction, n: palm side, side: +1 if the thumb lies toward cross(d, n).
fn hand(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, n: V3, side: f64, curls: &[f64], spread: f64, thumb: &[f64; 2]) {
    let d = d.unit();
    let n = (n - d * n.dot(d)).unit();
    let w = d.cross(n) * side;
    f.add(Ellipsoid(wr + d * 0.95, v(1.15, 0.6, 1.3), M3([n.cross(d), n, d])), 0.3);
    let r = cfg.pick(0.38, 0.57);
    for (i, c) in curls.iter().copied().enumerate() {
        let e = (d + w * spread * (1.5 - i as f64)).unit();
        let mut p = wr + d * (1.85 - 0.12 * (i as f64 - 1.0).abs()) + w * (1.5 - i as f64) * cfg.pick(0.62, 0.7);
        let (mut pp, mut a) = (vec![p - e * 0.5, p], 0.0);
        for (q, ln) in [1.2, 0.95, 0.8].into_iter().enumerate() {
            a += c * v(0.6, 1.1, 0.9)[q];
            p = p + (e * a.cos() + n * a.sin()) * ln * [1.05, 1.12, 1.05, 0.88][i];
            pp.push(p);
        }
        f.add(limb(&pp, &[r, r * 1.05, r, r * 0.95, cfg.pick(0.33, 0.57)], 4), 0.04);
        for q in [1, 2, 3] {
            f.add(Sphere(pp[q] - n * 0.08, r * 1.2), 0.06);
        }
    }
    let &[a, b] = thumb;
    let p = wr + d * 0.4 + w * 0.7;
    let u = (d * a.cos() + w * a.sin() + n * 0.3).unit();
    let vv = (u + n * b + d * 0.4).unit();
    f.add(limb(&[p, p + u * 1.1, p + u * 1.1 + vv * 1.05], &[0.55, cfg.pick(0.46, 0.55), cfg.pick(0.35, 0.57)], 5), 0.08);
}

fn arm(cfg: &Cfg, f: &mut Field, sh: V3, el: V3, wr: V3) {
    f.add(Sphere(sh, 1.25), 0.6);
    f.add(limb(&[sh, sh * 0.5 + el * 0.5, el], &[1.15, 1.05, 0.8], 6), 0.4);
    f.add(limb(&[el, el * 0.62 + wr * 0.38, wr], &[0.85, 0.95, 0.58], 6), 0.25);
    f.add(Sphere(el + (el * 2.0 - sh - wr).unit() * 0.35, 0.65), 0.2); // bony elbow
    if !cfg.fdm {
        // sinews
        let d = (wr - el).unit();
        let e = d.cross(v(0.3, 0.2, 1.0)).unit();
        for b in [0.3_f64, 1.4, 2.5] {
            let o = e * b.cos() + d.cross(e) * b.sin();
            f.add(
                limb(&[el * 0.7 + wr * 0.3 + o * 0.72, el * 0.4 + wr * 0.6 + o * 0.6, wr + o * 0.42], &[0.2, 0.24, 0.2], 4),
                0.15,
            );
        }
    }
}

/// A gnarled branch: burls, a twist of bark, stubs of twigs and a forked head.
fn staff(cfg: &Cfg, f: &mut Field) {
    let nz = Noise3::new(0.8, 77);
    let t = limb(&STAFF, &[0.55, 0.6, 0.56, 0.62, 0.55], 8);
    let (lo, hi) = t.bbox();
    let amp = cfg.pick(0.12, 0.05);
    f.add(
        Func(|p: V3| t.at(p) + amp * nz.at(v(p[0] * 1.5, p[1] * 1.5, p[2] * 0.4)), lo - V3::splat(0.2), hi + V3::splat(0.2)),
        0.03,
    );
    for (q, r) in [(STAFF[1], 0.85), (STAFF[3], 0.9), (STAFF[1] * 0.5 + STAFF[2] * 0.5 + v(0.1, 0.0, 0.0), 0.72)] {
        f.add(Sphere(q + v(0.15, -0.1, 0.0), r), 0.25);
    }
    let e = STAFF[4];
    f.add(limb(&[e - UP * 0.4, e + v(0.9, 0.2, 1.3), e + v(0.8, 0.5, 2.8)], &[0.55, 0.48, cfg.pick(0.34, 0.57)], 5), 0.12);
    f.add(limb(&[e - UP * 0.4, e + v(-1.1, -0.1, 0.9), e + v(-1.5, -0.5, 2.1)], &[0.52, 0.46, cfg.pick(0.34, 0.57)], 5), 0.12);
    for [q, d] in [[STAFF[1], v(-0.8, -0.3, 0.7)], [STAFF[3], v(0.7, -0.6, 0.6)]] {
        f.add(Cone(q, q + d.unit() * 1.7, 0.5, cfg.pick(0.38, 0.57)), 0.12);
    }
}

/// Load of branches roped across his back.
fn firewood(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let c = v(0.1, 5.1, 16.9);
    let d = v(1.0, 0.06, 0.1).unit();
    let vv = v(0.0, 0.35, 1.0).unit();
    let s = vv.cross(d);
    let r = 0.88;
    let mut k = 0;
    for (i, xs) in [(-1.0, &[-0.5, 0.5][..]), (0.0, &[-1.0, 0.0, 1.0]), (1.0, &[-0.5, 0.5])] {
        for &x in xs {
            let q = c + vv * i * r * 1.62 + s * x * r * 1.88;
            let [l0, l1] = [(); 2].map(|_| rng.uniform(4.3, 5.4));
            let w = s * rng.uniform(-0.3, 0.3) + vv * rng.uniform(-0.3, 0.3);
            f.add(bark(cfg, q - d * l0, (d + w * 0.1).unit(), r, l0 + l1, 60 + k, None), 0.03);
            if [1, 4, 6].contains(&k) {
                let e = q + d * (if k != 4 { l1 - 1.6 } else { -l0 + 1.7 });
                f.add(
                    Cone(
                        e,
                        e + (vv * (if i >= 0.0 { 1.0 } else { -0.6 }) + s * 0.4 + d * 0.5).unit() * 1.7,
                        0.5,
                        cfg.pick(0.4, 0.57),
                    ),
                    0.08,
                );
            }
            k += 1;
        }
    }
    for t in [-2.3, 2.3] {
        // ropes round the load, then over the shoulders
        let mut pp = Vec::new();
        for a in linspace(0.0, 2.0 * PI, 25).take(24) {
            let o = s * a.cos() + vv * a.sin();
            let p = f.surface_point(c + d * t, o, 3.6);
            pp.push(p.map_or(c + d * t + o * 2.4, |p| p) + o * 0.02);
        }
        f.add(limb(&[pp.clone(), (&pp[..1]).to_vec()].concat(), &vec![cfg.pick(0.33, 0.57); 25], 3), 0.04);
    }
    for ss in [-1.0, 1.0] {
        let o = CHEST;
        let mut pp = vec![c + v(ss * 2.0, -0.6, 1.6)];
        for b in linspace(0.15, 1.0, 6) {
            let a = PI * b;
            if let Some(q) = f.surface_point(o + v(ss * 1.95, 0.4, 0.4), v(0.0, a.cos(), a.sin() + 0.05), 4.5) {
                pp.push(q);
            }
        }
        f.add(limb(&pp, &vec![cfg.pick(0.4, 0.57); pp.len()], 4), 0.05);
    }
}

fn belt(cfg: &Cfg, f: &mut Field) {
    let c = PELVIS + v(0.0, -0.1, 1.3);
    for z in [-0.3, 0.35] {
        let mut pp = Vec::new();
        for a in linspace(0.0, 2.0 * PI, 29).take(28) {
            let o = v(a.sin(), -a.cos(), 0.0);
            let q = f.surface_point(c + UP * z, (o + v(0.0, 0.0, 0.15 * o[1])).unit(), 4.0);
            pp.push(q.map_or(c + o * 2.3, |q| q));
        }
        f.add(limb(&[pp.clone(), (&pp[..1]).to_vec()].concat(), &vec![cfg.pick(0.4, 0.5); 29], 3), 0.05);
    }
    let g = PELVIS + v(3.1, -1.4, 0.0); // gourd on his left hip
    f.add(Ellipsoid(g - UP * 0.9, v(1.1, 1.05, 1.15), M3::ID), 0.05);
    f.add(Sphere(g + UP * 0.55, 0.72), 0.25);
    f.add(Cone(g + UP * 1.1, g + UP * 1.7, 0.42, 0.42), 0.05);
    f.add(
        limb(
            &[g + UP * 0.05 + v(0.45, -0.3, 0.0), g + v(0.0, -0.6, 0.9), PELVIS + v(1.9, -1.4, 1.4)],
            &vec![cfg.pick(0.32, 0.5); 3],
            5,
        ),
        0.06,
    );
}

fn head(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let kk = *HEAD;
    let tube = |pp: &[V3], r: &[f64], k: f64| add(limb(&pp.iter().copied().map(|q| kk.p(q)).collect::<Vec<_>>(), &r, 6), k);
    let ee = v(0.0, -1.75, 0.85); // the eye
    let mm = v(0.0, -2.3, -2.55); // the mouth
    let mut ops = vec![
        add(kk.ell(v(0.0, 0.4, 0.8), v(2.45, 2.6, 2.5), M3::ID), 0.3),
        add(kk.ell(v(0.0, -0.9, 0.3), v(2.3, 1.5, 2.2), M3::ID), 0.4),
        add(kk.ell(v(0.0, -1.1, -2.2), v(1.9, 1.75, 2.0), M3::ID), 0.5),
    ];
    for s in [-1.0, 1.0] {
        // cheekbones ears
        ops.push(add(kk.ell(v(s * 1.6, -1.65, -0.85), v(0.85, 0.9, 0.65), rot(0.0, s * 25.0, 0.0)), 0.3));
        ops.push(add(kk.ell(v(s * 2.5, 0.2, 0.2), v(0.45, 0.75, 1.05), rot(0.0, 0.0, s * 25.0)), 0.12));
        ops.push(sub(kk.ell(v(s * 2.95, -0.1, 0.3), v(0.3, 0.42, 0.65), rot(0.0, 0.0, s * 25.0)), 0.1));
    }
    // one great eye: ball, raised iris, pupil, heavy lids
    ops.push(sub(kk.ell(ee + v(0.0, -0.9, 0.0), v(1.8, 1.05, 1.5), M3::ID), 0.2));
    ops.push(add(kk.sphere(ee + v(0.0, 0.05, 0.0), 1.6), 0.02));
    ops.push(add(kk.ell(ee + v(0.0, -1.2, -0.05), v(0.92, 0.5, 0.92), M3::ID), 0.02));
    ops.push(sub(kk.sphere(ee + v(0.0, -1.8, -0.05), cfg.pick(0.48, 0.5)), 0.03));
    if !cfg.fdm {
        ops.push(add(kk.sphere(ee + v(0.26, -1.52, 0.24), 0.24), 0.02)); // glint
    }
    let lid = |up: f64, x: f64, y: f64| {
        vec![
            v(-x, ee[1] - 0.2, ee[2] - 0.05),
            v(-x * 0.62, ee[1] - 1.1 - y, ee[2] + up * 0.72),
            v(0.0, ee[1] - 1.42 - y, ee[2] + up),
            v(x * 0.62, ee[1] - 1.1 - y, ee[2] + up * 0.72),
            v(x, ee[1] - 0.2, ee[2] - 0.05),
        ]
    };
    ops.push(tube(&lid(1.38, 1.8, -0.05), &[0.34, 0.42, 0.46, 0.42, 0.34], 0.1));
    ops.push(tube(
        &lid(-1.25, 1.8, -0.05),
        &[cfg.pick(0.28, 0.42), cfg.pick(0.33, 0.44), cfg.pick(0.35, 0.46), cfg.pick(0.33, 0.44), cfg.pick(0.28, 0.42)],
        0.08,
    ));
    if !cfg.fdm {
        // bags under it
        ops.push(tube(&lid(-1.72, 1.9, -0.1), &[0.18, 0.26, 0.28, 0.26, 0.18], 0.12));
    }
    // hooked nose with flaring nostrils
    ops.push(tube(&[v(0.0, -2.85, -0.45), v(0.0, -3.45, -0.8), v(0.0, -3.65, -1.2)], &[0.42, 0.55, 0.52], 0.2));
    for s in [-1.0, 1.0] {
        ops.push(add(kk.ell(v(s * 0.58, -3.0, -0.95), v(0.42, 0.5, 0.36), M3::ID), 0.12));
        ops.push(sub(kk.sphere(v(s * 0.42, -3.3, -1.27), cfg.pick(0.19, 0.2)), 0.05));
    }
    // the bellow
    ops.push(sub(
        kk.ell(mm + v(0.0, -0.4, 0.0), v(cfg.pick(1.45, 1.25), cfg.pick(1.6, 1.15), cfg.pick(1.32, 1.15)), M3::ID),
        0.12,
    ));
    let ring = linspace(0.0, 2.0 * PI, 21)
        .map(|a| mm + v(1.55 * a.sin(), -0.72 + 0.42 * a.sin().powi(2) + 0.12 * a.cos(), 1.4 * a.cos()))
        .collect::<Vec<_>>();
    ops.push(tube(&ring, &[cfg.pick(0.32, 0.5); 21], 0.12));
    ops.push(tube(
        &[mm + v(0.0, 0.9, -0.9), mm + v(0.0, 0.1, -0.8), mm + v(0.1, -0.65, -0.85), mm + v(0.2, -1.1, -1.25)],
        &[0.65, 0.6, 0.56, 0.46],
        0.08,
    ));
    for [x, up, ln, r] in [
        [-0.75_f64, 1.0, 0.75, 0.3],
        [0.2, 1.0, 0.62, 0.32],
        [0.85, 1.0, 0.55, 0.28],
        [-0.62, -1.0, 0.7, 0.3],
        [0.78, -1.0, 0.8, 0.3],
    ] {
        if cfg.fdm && up < 0.0 {
            continue;
        }
        let z = 1.25 * (1.0 - (x / 1.5).powi(2)).sqrt();
        let p = mm + v(x, -0.5 + 0.3 * x * x, up * z);
        ops.push(add(kk.cone(p, p + v(-0.1 * x, 0.0, -up * ln), cfg.pick(r, 0.42), cfg.pick(r * 0.85, 0.4)), 0.03));
    }
    for s in [-1.0, 1.0] {
        for i in 0..cfg.choose(2, 0) {
            // folds pulled round the mouth
            ops.push(tube(
                &[
                    v(s * (0.95 + 0.38 * i as f64), -2.75 + 0.35 * i as f64, -0.75),
                    v(s * (1.75 + 0.3 * i as f64), -2.2 + 0.45 * i as f64, -1.7),
                    v(s * (1.75 + 0.3 * i as f64), -2.0 + 0.45 * i as f64, -2.8),
                ],
                &[0.18, 0.26, 0.18],
                0.12,
            ));
        }
    }
    f.apply_ops(&ops);
    if !cfg.fdm {
        // furrowed forehead
        for i in 0..2 {
            f.sub(
                limb(
                    &[
                        kk.p(v(-1.3, -1.75, 2.45 + 0.42 * i as f64)),
                        kk.p(v(0.0, -2.15 + 0.3 * i as f64, 2.62 + 0.42 * i as f64)),
                        kk.p(v(1.3, -1.75, 2.45 + 0.42 * i as f64)),
                    ],
                    &[0.08, 0.15, 0.08],
                    6,
                ),
                0.12,
            );
        }
    }
    let w = cfg.pick(0.5, 0.74);
    let mut hair = |p: V3, t: V3, ln: f64, bend: V3, wd: f64, k: f64, wob: f64, rng: &mut Rng| {
        let t = t.unit();
        let x = bend.cross(t);
        let x = if x.len() > 0.05 { x } else { t.cross(v(0.3, 0.2, 1.0)) };
        f.add(
            lock(
                cfg,
                kk.p(p),
                kk.r * t,
                ln,
                w * wd * rng.uniform(0.9, 1.15),
                kk.r * x.unit(),
                kk.r * bend.unit(),
                0.45,
                11,
                rng.uniform(-wob, wob),
            ),
            k,
        );
    };
    // shaggy brow, bristling up clear of the eye
    let n = cfg.choose(10, 6);
    for i in 0..n {
        let x = (i as f64 / (n as f64 - 1.0) - 0.5) * 3.6;
        hair(
            v(x, -2.1 + 0.16 * x * x, 2.55 - 0.2 * x * x),
            v(0.5 * x, -0.5, 0.9),
            rng.uniform(1.3, 1.8),
            v(0.9 * x.signum(), 0.5, 0.1),
            0.9,
            0.06,
            0.1,
            rng,
        );
    }
    // hair streaming back from the shout, wilder toward the ends
    let (c0, rad) = (v(0.0, 0.4, 0.8), v(2.45, 2.6, 2.5));
    let rows =
        cfg.choose(&[42.0, 58.0, 76.0, 96.0, 118.0, 142.0, 166.0][..], &[48.0, 74.0, 102.0, 132.0, 162.0][..]).iter().copied();
    for (i, el) in rows.enumerate() {
        let n = cfg.choose(10, 6);
        for j in 0..n {
            let b = ((j as f64 / (n as f64 - 1.0) - 0.5) * 165.0 + 7.0 * (-1.0_f64).powf(i as f64)).to_radians();
            let e = f64::to_radians(el);
            let q = v(b.sin(), -e.cos() * b.cos(), e.sin() * b.cos());
            if q[2] < 0.42 && q[1] < 0.1 {
                continue;
            }
            let nr = q.unit();
            let t = v(0.7 * q[0], e.sin() + 0.35, e.cos() * 0.8 + 0.1);
            let t = (t - nr * t.dot(nr)).unit();
            hair(
                c0 + rad.zip(nr, |a, b| a * b) * 0.93,
                t + nr * rng.uniform(0.35, 0.8),
                rng.uniform(2.6, 3.8),
                v(0.5 * q[0], 0.8, rng.uniform(-0.7, 0.3)),
                1.0,
                0.06,
                0.2,
                rng,
            );
        }
    }
    for s in [-1.0, 1.0] {
        // side whiskers from the ears to the jaw
        let n = cfg.choose(7, 5);
        for i in 0..n {
            let t = i as f64 / (n as f64 - 1.0);
            for b in 0..2 {
                hair(
                    v(s * (2.1 - 0.35 * t), -0.75 - 0.35 * t + 0.75 * b as f64, -0.6 - 2.9 * t),
                    v(s * 0.8, 0.35 + 0.3 * b as f64, -0.7),
                    rng.uniform(2.3, 3.1),
                    v(0.35, 0.5, -0.8),
                    1.0,
                    0.08,
                    0.1,
                    rng,
                );
            }
        }
    }
    // moustache, blown out to both sides
    for s in [-1.0, 1.0] {
        for i in 0..cfg.choose(3, 2) {
            f.add(
                limb(
                    &[
                        v(s * 0.35, -3.05, -1.35 + 0.05 * i as f64),
                        v(s * (1.35 + 0.1 * i as f64), -2.95 + 0.1 * i as f64, -1.35 - 0.28 * i as f64),
                        v(s * (2.3 + 0.1 * i as f64), -2.55, -2.0 - 0.45 * i as f64),
                        v(s * (3.0 - 0.1 * i as f64), -2.75, -2.7 - 0.6 * i as f64),
                    ]
                    .into_iter()
                    .map(|q| kk.p(q))
                    .collect::<Vec<_>>(),
                    &[0.36, cfg.pick(0.42, 0.56), cfg.pick(0.38, 0.57), cfg.pick(0.32, 0.57)],
                    5,
                ),
                0.05,
            );
        }
    }
    // beard: tiers from the chin, blown to his left
    for (row, [m, ln]) in
        [[cfg.pick(8.0, 5.0), 4.8], [cfg.pick(9.0, 6.0), 3.8], [cfg.pick(8.0, 5.0), 2.7]].into_iter().enumerate()
    {
        for i in 0..m as usize {
            let x = (i as f64 / (m - 1.0) - 0.5) * (2.6 + 0.2 * row as f64);
            let p = v(x, -1.9 - 0.42 * row as f64 + 0.16 * x * x, -4.0 + 0.12 * row as f64 + 0.12 * x * x);
            let l1 = ln * rng.uniform(0.85, 1.12) * (1.0 - 0.1 * x.abs());
            let sw = rng.uniform(-0.25, 0.25);
            let pp = vec![
                p,
                p + v(0.12 * x + 0.1, -0.35, -0.33 * l1),
                p + v(0.3 * x + 0.5 + sw, -0.35, -0.68 * l1),
                p + v(0.32 * x + 1.5 + sw, -0.9 - 0.2 * row as f64, -0.98 * l1),
            ];
            f.add(
                limb(
                    &pp.iter().copied().map(|q| kk.p(q)).collect::<Vec<_>>(),
                    &[0.46, cfg.pick(0.52, 0.62), cfg.pick(0.46, 0.58), cfg.pick(0.32, 0.57)],
                    6,
                ),
                0.05,
            );
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 7575;
    let (rr, _, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let h = cfg.vox(0.1);
    let mut f = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 28.0), h);
    let mut g = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 15.5), h);
    // the clearing
    g.add(snow(cfg, r_top, seed), 0.0);
    g.add(yokai::rock(ROCK, v(3.9, 4.7, ROCK_TOP - ROCK[2]), seed + 1, 15), 0.25);
    // ledge under the foot
    g.add(yokai::rock(v(0.6, -0.7, 0.3), v(4.4, cfg.pick(3.1, 3.7), ROCK_TOP + 0.05 - 0.3), seed + 6, 16), 0.12);
    g.add(yokai::rock(v(3.6, 3.2, 0.2), v(2.4, 2.2, 1.5), seed + 2, 12), 0.2);
    g.add(yokai::rock(v(-9.0, -2.6, 0.2), v(1.5, 1.9, 1.3), seed + 3, 11), 0.15);
    for [c, r] in [
        [ROCK + v(-1.9, 2.4, 2.05), v(1.5, 1.7, 0.6)],
        [v(4.3, 3.4, 1.75), v(1.5, 1.3, 0.6)],
        [v(-9.0, -2.6, 1.55), v(1.1, 1.5, 0.55)],
    ] {
        g.add(Func(cap(cfg, c, r, 9), c - r - V3::splat(0.3), c + r + V3::splat(0.3)), 0.15);
    }
    for V3([x, y, a]) in STEPS.iter().copied() {
        footprint(cfg, &mut g, x, y, a);
    }
    split_log(cfg, &mut g, &mut rng);
    stump(cfg, &mut g);
    pine(cfg, &mut g, &mut rng);
    // the old man
    body(cfg, &mut f);
    leg(cfg, &mut f);
    let (sr, er, wr) = (CHEST + v(-2.7, 0.3, 1.4), v(-6.6, 0.2, 14.0), HAND_R + v(0.35, 1.25, 0.1));
    let (sl, el, wl) = (CHEST + v(2.7, 0.4, 1.5), v(6.5, 1.3, 15.6), v(8.5, -1.2, 18.6));
    arm(cfg, &mut f, sr, er, wr);
    arm(cfg, &mut f, sl, el, wl);
    let snap = Field { d: f.d.clone(), ..f };
    let mut straw = |a: V3,
                     b: V3,
                     rows: f64,
                     n: f64,
                     flow: V3,
                     ll: f64,
                     rmax: f64,
                     w: f64,
                     hang: [f64; 2],
                     skip: &dyn Fn(f64, V3) -> bool| {
        let rows = cfg.pick(rows, (rows * 0.7).round_ties_even().max(2.0)) as usize;
        let n = cfg.pick(n, (n * 0.62).round_ties_even()) as usize;
        coat(cfg, &mut f, &snap, &mut rng, a, b, rows, n, flow, ll, cfg.pick(w, 0.74), rmax, skip, hang[0], hang[1]);
    };
    // straw skirt, then the cape in tiers from the hem up
    straw(
        PELVIS + v(0.0, 0.0, -0.6),
        PELVIS + v(0.0, 0.0, 1.2),
        3.0,
        22.0,
        v(0.0, 0.05, -1.0),
        3.4,
        5.0,
        0.46,
        [0.5, 0.45],
        &|_, _| false,
    );
    straw(
        PELVIS + v(0.0, 0.2, 1.6),
        CHEST + v(0.0, 0.6, 0.6),
        4.0,
        24.0,
        v(0.0, 0.25, -1.0),
        3.6,
        5.0,
        0.46,
        [0.6, 0.4],
        &|_, d| d[1] < 0.15,
    );
    for (s, a, b) in [(-1.0, sr, er), (1.0, sl, el)] {
        straw(
            CHEST + v(s * 0.8, 0.6, 1.7),
            a + (b - a) * 0.55,
            5.0,
            14.0,
            (b - a).unit() * 0.6 - UP * 0.8,
            3.3,
            4.0,
            0.46,
            [0.7, 0.35],
            &|_, d| d[2] < -0.35 || d[1] < -0.75,
        );
    }
    straw(
        HEAD.p(v(0.0, 1.6, -1.0)),
        CHEST + v(0.0, 0.9, 1.6),
        2.0,
        16.0,
        v(0.0, 0.8, -0.8),
        3.0,
        5.0,
        0.46,
        [0.5, 0.4],
        &|_, d| d[1] < 0.0,
    );
    // hair on the shin and forearms
    straw(KNEE * 0.8 + ANKLE * 0.2, KNEE * 0.25 + ANKLE * 0.75, 4.0, 11.0, ANKLE - KNEE, 1.7, 3.0, 0.4, [0.4, 0.2], &|_, _| {
        false
    });
    belt(cfg, &mut f);
    firewood(cfg, &mut f, &mut rng);
    hand(cfg, &mut f, wl, v(0.35, -0.45, 1.0), v(-0.2, -1.0, -0.2), 1.0, &[0.22, 0.12, 0.2, 0.38], 0.3, &[0.9, 0.5]);
    staff(cfg, &mut f);
    yokai::fist(cfg, &mut f, HAND_R, STAFF[3] - STAFF[1], v(0.35, 1.0, 0.0), 0.56, 1.0);
    head(cfg, &mut f, &mut rng);
    yokai::merge(&mut f, &g, 0.08);
    let head_top = HEAD.p(v(0.0, 0.4, 3.4))[2];
    figure(yokai::finish(cfg, &mut f, 25.0, 0.0)?, &[("head_top", head_top)])
}
