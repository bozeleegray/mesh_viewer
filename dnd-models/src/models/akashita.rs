//! Akashita, Medium, 25 mm base: the red tongue of Japanese folklore (Toriyama Sekien), a hairy, clawed beast that
//! looms out of a black cloud over the sluice gate of a rice field. The tale tells of a quarrel over irrigation water, and
//! of the akashita that came to guard the gate.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, UP, V3, interp, linspace, rot, v};

use crate::kits::limbs::limb;
use crate::kits::monster::yokai::Cloth;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.2, -1.4, 17.6), r: rot(10.0, 5.0, -9.0), s: 1.12 });
const GATE_Y: f64 = -2.4;
const BEAM_Z: f64 = 8.3;
const POST_X: f64 = 3.5;
const WATER: f64 = 0.75;
const CHANNEL: f64 = 0.45;
const HAND_R: V3 = v(-7.9, -3.7, 18.8);
const HAND_L: V3 = v(4.9, GATE_Y, BEAM_Z);
const STRIKE: V3 = v(-8.2, -3.4, WATER);
/// Two paddies of still water inside rounded earth banks, and the channel between them.
fn fields(f: &mut Field, r_top: f64, seed: u64) {
    let nz = Noise3::new(1.3, seed);
    // distance outside the plan of a paddy, corners rounded
    let side = move |p: V3| smax(p[0].hypot(p[1]) - (r_top - 0.75), 3.75 - p[0].abs(), 1.6);
    let water = move |p: V3| smax(side(p), p[2] - WATER, 0.1);
    let lim = r_top + 0.2;
    f.add(Func(water, v(-lim, -lim, -0.7), v(lim, lim, WATER)), 0.0);
    let bank = move |p: V3| {
        let g = ((side(p) + 0.55).powi(2) + (1.05 * (p[2] - WATER + 0.15)).powi(2)).sqrt() - 0.85;
        (g + 0.13 * nz.at(p)) * 0.85
    };
    f.add(Func(bank, v(-lim, -lim, -0.7), v(lim, lim, WATER + 0.9)), 0.15);
    let channel = move |p: V3| {
        // the current: long ridges that part round the tongue
        let w = (3.6 * p[0] + 0.7 * (0.9 * p[1]).sin() + 0.25 * p[0] * p[1] * 0.3).sin() * 0.13;
        smax(smax(p[0].abs() - 3.3, (p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.3), 0.3), (p[2] - CHANNEL - w) * 0.85, 0.15)
    };
    f.add(Func(channel, v(-3.4, -lim, -0.7), v(3.4, lim, CHANNEL + 0.2)), 0.05);
    let mut rng = Rng::new(seed);
    for s in [-1.0, 1.0] {
        // stones along the channel
        let mut y = -9.7;
        while y < 2.5 {
            let ln = rng.uniform(0.8, 1.15);
            f.add(
                Cuboid(
                    v(s * 3.05 + rng.uniform(-0.1, 0.1), y + ln, 0.5),
                    v(0.62, ln, rng.uniform(0.75, 0.95)),
                    0.32,
                    rot(rng.uniform(-6.0, 6.0), rng.uniform(-8.0, 8.0), rng.uniform(-6.0, 6.0)),
                ),
                0.04,
            );
            y += 2.0 * ln + 0.02;
        }
    }
}

fn rings(f: &mut Field, c: V3, radii: &[f64]) {
    for (i, r) in radii.iter().copied().enumerate() {
        f.add(Ring(v(c[0], c[1], WATER - 0.02), UP, r, 0.16 - 0.02 * i as f64), 0.08);
    }
}

/// A clump of rice: arching, pointed blades from one root.
fn rice(cfg: &Cfg, f: &mut Field, x: f64, y: f64, rng: &mut Rng) {
    let n = cfg.choose(6, 4);
    let a0 = rng.uniform(0.0, 6.28);
    f.add(Ellipsoid(v(x, y, WATER), v(0.62, 0.62, 0.5), M3::ID), 0.1);
    for i in 0..n {
        let a = a0 + 2.0 * PI * i as f64 / n as f64 + rng.uniform(-0.2, 0.2);
        let o = v(a.cos(), a.sin(), 0.0);
        let h = rng.uniform(2.5, 3.3);
        let b = v(x, y, WATER);
        let pp = [
            b + o * 0.15,
            b + o * 0.42 + v(0.0, 0.0, h * 0.6),
            b + o * 0.9 + v(0.0, 0.0, h * 0.95),
            b + o * 1.5 + v(0.0, 0.0, h * 1.08),
        ];
        f.add(limb(&pp, &[cfg.pick(0.36, 0.52), cfg.pick(0.36, 0.54), cfg.pick(0.34, 0.52), cfg.pick(0.3, 0.5)], 4), 0.04);
    }
    f.add(limb(&[v(x, y, WATER), v(x + 0.1, y, WATER + 3.7)], &[cfg.pick(0.38, 0.54), cfg.pick(0.31, 0.5)], 3), 0.05);
}

/// Sluice gate: pegged posts, a heavy top beam, and the board pulled up on its handle; water bursts out below.
fn gate(cfg: &Cfg, f: &mut Field) {
    let grain = Arc::new(Noise3::new(0.55, 91));
    let amp = cfg.pick(0.07, 0.0);
    // planed timber, its grain along the axis ax
    let wood = |c: V3, e: V3, ax: usize, rr: M3| {
        let (b, grain) = (Cuboid(c, e, 0.12, rr), grain.clone());
        let (lo, hi) = b.bbox();
        let fn_ = move |p: V3| {
            let mut q = p;
            q[ax] *= 0.14;
            b.at(p) + if amp > 0.0 { amp * grain.at(q) } else { 0.0 }
        };
        Func(fn_, lo - V3::splat(amp), hi + V3::splat(amp))
    };
    for s in [-1.0, 1.0] {
        f.add(wood(v(s * POST_X, GATE_Y, 4.3), v(0.68, 0.68, 4.9), 2, M3::ID), 0.03);
        f.add(Cone(v(s * POST_X, GATE_Y - 0.7, BEAM_Z), v(s * POST_X, GATE_Y - 1.0, BEAM_Z), 0.34, 0.3), 0.03); // peg
        f.add(wood(v(s * (POST_X + 1.2), GATE_Y + 0.2, 1.9), v(0.42, 0.42, 1.9), 2, rot(0.0, -s * 28.0, 0.0)), 0.05); // brace
    }
    f.add(wood(v(0.0, GATE_Y, BEAM_Z), v(5.9, 0.78, 0.66), 0, rot(0.0, 1.5, 0.0)), 0.03);
    for i in 0..3 {
        // boards
        f.add(wood(v(0.0, GATE_Y + 0.05, 2.75 + 1.32 * i as f64), v(3.2, 0.46, 0.63), 0, M3::ID), 0.02);
    }
    for x in [-1.9, 1.9] {
        f.add(wood(v(x, GATE_Y - 0.4, 4.6), v(0.42, 0.36, 2.6), 2, M3::ID), 0.03);
    }
    // the rush of water: a rounded lip under the board, breaking into foam
    f.add(Ellipsoid(v(0.0, GATE_Y - 0.4, 0.7), v(2.6, 1.5, 1.5), M3::ID), 0.2);
    let mut rng = Rng::new(5);
    for _ in 0..cfg.choose(20, 11) {
        let x = rng.uniform(-2.4, 2.4);
        let y = GATE_Y - 1.3 - 1.6 * rng.unit().powf(1.3);
        let r = rng.uniform(0.32, 0.62);
        f.add(Sphere(v(x, y, 0.55 + 0.32 * (1.0 - (GATE_Y - 1.3 - y) / 1.6)), cfg.pick(r, r.max(0.5))), 0.06);
    }
}

/// What the water thief left: a conical straw hat on the bank and a hoe against the brace of the gate.
fn hat_and_hoe(cfg: &Cfg, f: &mut Field) {
    let ll = Local { c: v(7.4, -6.6, 1.35), r: rot(-16.0, 14.0, 0.0), s: 1.0 };
    let (weave, straw) = (cfg.pick(0.07, 0.0), cfg.pick(0.05, 0.0));
    let hat = move |p: V3| {
        let q = ll.r.inv(p - ll.c);
        let r = q[0].hypot(q[1]);
        let a = q[1].atan2(q[0]);
        let rel = weave * (2.0 * PI * r / 0.62).sin() + straw * (26.0 * a).sin() * (r - 0.8).clamp(0.0, 1.0);
        let g = (q[2] - 1.75 + 0.66 * (r * r + 0.05).sqrt()) * 0.83 - rel;
        smax(smax(g, r - 2.45, 0.15), -q[2] - 0.35, 0.1)
    };
    f.add(Func(hat, ll.c - V3::splat(2.9), ll.c + V3::splat(2.9)), 0.03);
    f.add(Ring(ll.p(v(0.0, 0.0, 0.05)), ll.r.0[2].unit(), 2.32, cfg.pick(0.27, 0.45)), 0.05);
    f.add(ll.sphere(v(0.0, 0.0, 1.62), cfg.pick(0.36, 0.5)), 0.05);
    // hoe: blade bitten into the bank, haft leaning on the post
    let (a, b) = (v(8.9, -1.6, 1.35), v(4.45, -3.5, 7.0));
    let d = (b - a).unit();
    let r = cfg.r_haft(0.42);
    f.add(Cone(a - d * 0.4, b + d * 1.0, r, r), 0.03);
    let rb = M3([d.cross(UP).unit(), d.cross(UP).unit().cross(d), -d]);
    f.add(Cuboid(a + v(0.35, 0.1, -0.45), v(0.95, cfg.pick(0.36, 0.52), 1.3), 0.15, rb * rot(38.0, 0.0, 0.0)), 0.05);
    f.add(Ring(a + d * 0.15, d.unit(), r + 0.05, 0.26), 0.04);
}

/// A lobe of cloud facing n, with a scroll carved into it.
fn billow(cfg: &Cfg, f: &mut Field, c: V3, n: V3, r: f64, spin: f64, turns: f64, hand: f64) {
    let (n, flat) = (n.unit(), 0.72);
    let u = v(0.05, 0.1, 1.0).cross(n).unit();
    let vv = n.cross(u);
    f.add(Ellipsoid(c, v(r, r, r * flat), M3([u, vv, n])), 0.14);
    let (mut pp, mut w) = (Vec::new(), Vec::new());
    for q in linspace(0.0, 1.0, 34) {
        let b = spin + hand * 2.0 * PI * turns * q;
        let rr = r * (0.97 - 0.77 * q.powf(0.85));
        pp.push(c + (u * b.cos() + vv * b.sin()) * rr + n * r * flat * (1.0 - (rr / r).powi(2)).max(0.0).sqrt());
        w.push(cfg.pick(0.2, 0.26) * (0.75 + 0.25 * (PI * q).sin()));
    }
    f.sub(limb(&pp, &w, 2), 0.1);
}

/// Streams of cloud that sweep over the surface already in f and wind up into scrolls, as in the old prints.
/// L: (x, z, r, spin, hand) with x the distance round the cloud from the middle of its back.
fn streams(cfg: &Cfg, f: &mut Field, ll: &[[f64; 5]]) {
    let mut out = Vec::new();
    for &[x0, z0, r, spin, hand] in ll {
        let (mut pp, mut w) = (Vec::new(), Vec::new());
        for q in linspace(-0.42, 1.0, 58) {
            let b = spin + hand * 2.0 * PI * 1.45 * q;
            // scroll, and the tail that feeds it
            let rr = if q > 0.0 { r * (1.0 - 0.8 * q.powf(0.9)) } else { r * (1.0 + 9.0 * q * q) };
            let (x, z) = (x0 + rr * b.cos(), z0 + rr * b.sin());
            let a = PI / 2.0 - x / 6.6;
            if z <= 0.7 || z >= 24.0 {
                continue;
            }
            let o = v(0.0, 4.0, z);
            let Some(p) = f.surface_point(o, v(a.cos(), a.sin(), 0.0), 9.5) else { continue };
            let t = r / 2.9 * (if q > 0.0 { 0.78 - 0.22 * q } else { 0.78 * (1.0 + q / 0.42).powf(0.7) + 0.1 });
            pp.push(p - (p - o).unit() * (if q > -0.2 { 0.12 } else { 0.12 + 3.2 * (-0.2 - q) }));
            w.push(t.max(cfg.pick(0.34, 0.5)));
        }
        if pp.len() > 6 {
            let raw = pp.clone();
            for i in 1..raw.len() - 1 {
                pp[i] = (raw[i - 1] + raw[i] * 2.0 + raw[i + 1]) / 4.0;
            }
            out.push(limb(&pp, &w, 2));
        }
    }
    for t in out {
        f.add(t, 0.1);
    }
}

/// A thunderhead that rises behind the gate, spreads over it, and curls forward round the beast.
fn cloud(cfg: &Cfg, f: &mut Field, seed: u64) {
    for [c, rad] in [
        [v(0.0, 5.2, 2.0), v(6.6, 4.8, 4.0)],
        [v(0.6, 4.8, 7.0), v(5.4, 4.2, 5.0)],
        [v(0.0, 4.2, 13.5), v(7.2, 5.0, 5.2)],
        [v(-0.4, 3.6, 18.6), v(5.6, 4.4, 4.6)],
        [v(-5.0, 3.0, 12.6), v(3.0, 2.8, 2.8)],
        [v(5.0, 3.0, 12.6), v(3.0, 2.8, 2.8)],
        [v(-3.6, 6.6, 1.8), v(4.0, 3.4, 3.0)],
        [v(4.6, 6.6, 1.2), v(3.6, 3.0, 2.2)],
        [v(2.8, 7.2, 5.2), v(3.0, 2.4, 2.4)],
        [v(-3.0, 6.6, 7.2), v(3.2, 2.8, 2.4)],
        [v(-4.6, 5.6, 14.6), v(4.2, 3.8, 3.6)],
        [v(3.8, 6.0, 12.0), v(4.0, 3.4, 3.2)],
        [v(3.4, 5.2, 18.0), v(3.6, 3.6, 3.0)],
        [v(-1.2, 5.0, 21.2), v(3.4, 3.0, 2.8)],
    ] {
        // billows of the back, uneven in size
        f.add(Ellipsoid(c, rad, M3::ID), 0.45);
    }
    streams(
        cfg,
        f,
        &[
            [-1.8, 16.6, 3.1, 2.2, 1.0],
            [5.6, 11.0, 2.7, 0.4, -1.0],
            [-7.4, 11.2, 2.3, 5.2, 1.0],
            [0.8, 5.4, 2.6, 3.6, -1.0],
            [-3.6, 11.6, 1.9, 0.2, -1.0],
            [3.4, 14.9, 1.8, 3.4, 1.0],
            [-7.6, 17.4, 2.0, 3.6, 1.0],
            [0.6, 21.0, 1.9, 3.0, -1.0],
            [-7.0, 3.4, 2.1, 0.6, -1.0],
            [8.0, 3.6, 2.2, 2.4, 1.0],
            [5.4, 18.6, 2.1, 4.2, 1.0],
        ],
    );
    let mut rng = Rng::new(seed);
    let mut ll = Vec::new();
    for s in [-1.0, 1.0] {
        // scroll-carved lobes of the front, bottom to top
        ll.push((v(s * 6.2, 3.6, 1.6), v(s * 0.7, -0.6, 0.35), 2.2));
        ll.push((v(s * 5.0, 3.6, 5.4), v(s * 0.85, -0.5, 0.2), 2.2));
        ll.push((v(s * 4.4, 1.9, 9.0), v(s * 0.55, -0.85, -0.05), 1.8));
        ll.push((v(s * 8.0, 1.7, 13.4), v(s * 0.7, -0.7, 0.1), 2.5));
        ll.push((v(s * 6.2, 1.4, 17.4), v(s * 0.7, -0.6, 0.4), 2.4));
    }
    ll.push((v(-3.6, 3.2, 21.2), v(-0.45, -0.3, 0.8), 2.3));
    ll.push((v(3.5, 3.2, 21.0), v(0.45, -0.3, 0.8), 2.1));
    ll.push((v(-0.4, 3.2, 23.2), v(0.0, -0.75, 0.65), 2.8));
    for (c, n, r) in ll.iter().copied() {
        billow(
            cfg,
            f,
            c,
            n,
            r * rng.uniform(0.9, 1.1),
            rng.uniform(0.0, 6.28),
            rng.uniform(1.4, 1.75),
            if c[0] >= 0.0 { 1.0 } else { -1.0 },
        );
    }
    // wisps that end in a curl
    for (s, z, y) in [(-1.0, 0.75, 1.6), (1.0, 0.75, 1.3)] {
        let mut pp = vec![v(s * 5.4, y + 2.4, z), v(s * 7.2, y + 0.2, z), v(s * 8.9, y - 0.4, z + 0.1)];
        let e = pp[pp.len() - 1];
        for q in linspace(0.1, 1.0, 12) {
            let b = 2.0 * PI * 1.15 * q;
            pp.push(e + v(s * b.sin() * 1.15 * (1.0 - 0.6 * q), 0.0, 1.15 - b.cos() * 1.15 * (1.0 - 0.6 * q)));
        }
        f.add(limb(&pp, &[0.95, 0.75, 0.6, 0.55, 0.52, 0.5], 5), 0.25);
    }
}

/// Lightning: a flat, bevelled zigzag from the cloud into the paddy, with a splash where it strikes.
fn bolt(cfg: &Cfg, f: &mut Field) {
    let (a, b) = (v(-7.3, 2.6, 13.0), STRIKE - v(0.0, 0.0, 0.5));
    let d = b - a;
    let ln = d.len();
    let d = d / ln;
    let s = (v(1.0, 0.25, 0.0) - d * d.dot(v(1.0, 0.25, 0.0))).unit();
    let m = s.cross(d);
    let (wide, half) = (cfg.pick(1.0, 1.1), cfg.pick(0.5, 0.6));
    let outline = [
        [-0.9, 0.0],
        [1.1, 0.0],
        [0.55, 3.9],
        [1.8, 3.65],
        [0.6, 7.8],
        [1.6, 7.6],
        [0.45, 13.6],
        [-0.45, 13.6],
        [-0.6, 9.0],
        [-1.6, 9.2],
        [-0.65, 5.0],
        [-1.85, 5.2],
    ]
    .map(|[x, y]| [x * wide, y * ln / 13.6]);
    let fn_ = move |p: V3| {
        let q = p - a;
        let [u, w, t] = [s, d, m].map(|e| e.dot(q));
        let (mut g, mut inside) = (f64::INFINITY, false);
        for (i, &[x0, y0]) in outline.iter().enumerate() {
            // signed distance to the outline
            let [x1, y1] = outline[(i + 1) % outline.len()];
            let (ex, ey) = (x1 - x0, y1 - y0);
            let k = (((u - x0) * ex + (w - y0) * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
            g = g.min((u - x0 - k * ex).hypot(w - y0 - k * ey));
            if (y0 > w) != (y1 > w) && u < x0 + (w - y0) * ex / ey {
                inside = !inside;
            }
        }
        let g = if inside { -g } else { g };
        g.max(t.abs() - half).max((g + 0.8 * t.abs()) * 0.78 - 0.1) // bevelled edges
    };
    f.add(Func(fn_, a.min(b) - V3::splat(2.2), a.max(b) + V3::splat(2.2)), 0.03);
    for i in 0..cfg.choose(8, 6) {
        let a = 2.0 * PI * i as f64 / cfg.pick(8.0, 6.0);
        let o = v(a.cos(), a.sin(), 0.0);
        let b = STRIKE + o * 0.7;
        f.add(
            limb(
                &[b - v(0.0, 0.0, 0.3), b + o * 0.3 + v(0.0, 0.0, 0.6), b + o * 0.7 + UP],
                &[0.42, cfg.pick(0.34, 0.5), cfg.pick(0.3, 0.5)],
                3,
            ),
            0.1,
        );
    }
    rings(f, STRIKE, &[1.9]);
}

/// Pointed lock of fur from p along d, its tip pulled by sag (down) and s.
fn lock(cfg: &Cfg, f: &mut Field, p: V3, d: V3, ln: f64, r: f64, sag: f64, s: V3) {
    let d = d.unit();
    let g = v(0.0, 0.0, -1.0) * sag;
    f.add(
        limb(
            &[p - d * 0.3, p + d * ln * 0.4 + s * 0.15, p + d * ln * 0.75 + g * 0.45 + s * 0.6, p + d * ln * 0.95 + g + s * 1.1],
            &[r * 0.95, cfg.pick(r, r.max(0.6)), cfg.pick(r * 0.72, (r * 0.72).max(0.54)), cfg.pick(0.27, 0.5)],
            4,
        ),
        0.06,
    );
}

/// Four-fingered clawed hand; local frame: fingers along +Z, palm facing -Y. curl: bend per joint (degrees).
fn hand(cfg: &Cfg, f: &mut Field, c: V3, rr: M3, curl: [f64; 3], spread: f64) {
    let ll = Local { c, r: rr, s: 1.0 };
    f.add(ll.ell(v(0.0, 0.0, 0.0), v(1.35, 0.8, 1.3), M3::ID), 0.25);
    f.add(ll.ell(v(0.0, -0.35, -0.6), v(1.0, 0.7, 0.7), M3::ID), 0.2);
    for (x, z, a, s) in
        [(-0.95, 0.95, -20.0 * spread, 1.0), (0.0, 0.95, 0.0, 1.0), (0.95, 0.95, 20.0 * spread, 1.0), (-1.25, -0.5, -62.0, 0.85)]
    {
        let mut p = v(x, if z > 0.0 { -0.05 } else { -0.45 }, z);
        let t = f64::to_radians(a);
        let mut b = 0.0_f64;
        let mut pp = vec![p];
        for [ln, cr] in [[1.35 * s, curl[0]], [1.15 * s, curl[1]]] {
            b += cr.to_radians();
            p = p + v(t.sin() * b.cos(), -b.sin(), t.cos() * b.cos()) * ln;
            pp.push(p);
        }
        f.add(
            limb(
                &pp.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(),
                &[cfg.pick(0.52, 0.6), cfg.pick(0.48, 0.58), cfg.pick(0.46, 0.57)],
                4,
            ),
            0.12,
        );
        for q in pp[..2].iter().copied() {
            f.add(ll.sphere(q + v(0.0, 0.14, 0.05), 0.55), 0.12); // knuckles
        }
        let mut cc = vec![p];
        for [ln, cr] in [[0.75_f64, curl[2]], [0.8, curl[2]]] {
            b += cr.to_radians();
            cc.push(cc[cc.len() - 1] + v(t.sin() * b.cos(), -b.sin(), t.cos() * b.cos()) * ln);
        }
        f.add(
            limb(
                &cc.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(),
                &[cfg.pick(0.44, 0.56), cfg.pick(0.38, 0.54), cfg.pick(0.27, 0.5)],
                5,
            ),
            0.03,
        );
    }
}

fn arms(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for (sh, el, wr) in [
        (v(-4.4, 0.6, 15.0), v(-8.6, -0.9, 13.6), HAND_R - v(0.0, -0.75, 1.5)),
        (v(4.4, 0.4, 14.2), v(7.7, -1.8, 11.6), HAND_L + v(0.75, 0.1, 1.75)),
    ] {
        f.add(limb(&[sh, sh * 0.5 + el * 0.5 + v(0.0, 0.0, 0.35), el], &[2.0, 1.65, 1.3], 6), 0.4);
        f.add(limb(&[el, el * 0.5 + wr * 0.5 + (el - sh).unit() * 0.3, wr], &[1.3, 1.3, 0.9], 6), 0.3);
        let qq = spline(
            &[sh, sh * 0.5 + el * 0.5 + v(0.0, 0.0, 0.35), el, el * 0.5 + wr * 0.5 + (el - sh).unit() * 0.3, wr],
            cfg.choose(9, 6),
        );
        let rs = linspace(0.0, 1.0, qq.len())
            .map(|t| interp(t, &[0.0, 0.25, 0.5, 0.75, 1.0], &[1.7, 1.45, 1.15, 1.1, 0.75]))
            .collect::<Vec<_>>();
        for i in 1..qq.len() {
            // shaggy coat, hanging from the arm
            let d = (qq[i] - qq[i - 1]).unit();
            let u = d.cross(v(0.1, 1.0, 0.2)).unit();
            let vv = d.cross(u);
            let m = cfg.choose(7, 5);
            for j in 0..m {
                let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / m as f64 + rng.uniform(-0.15, 0.15);
                let o = u * a.cos() + vv * a.sin();
                // the coat runs from the hand to the elbow, and from the elbow to the shoulder, as gravity takes it
                let fl = d * (if (i as f64) < qq.len() as f64 / 2.0 { 0.6 } else { -0.6 }) + o * 0.42 + v(0.0, 0.0, -0.55);
                lock(
                    cfg,
                    f,
                    qq[i] * 0.6 + qq[i - 1] * 0.4 + o * rs[i] * 0.85,
                    fl,
                    rng.uniform(1.4, 2.0),
                    cfg.pick(0.44, 0.56),
                    0.35,
                    v(0.0, 0.0, 0.0),
                );
            }
        }
    }
    f.add(limb(&[HAND_R - v(0.0, -0.75, 1.5), HAND_R], &[0.9, 0.9], 6), 0.2);
    hand(cfg, f, HAND_R, rot(16.0, -8.0, 12.0), [22.0, 34.0, 24.0], 1.15);
    // the other hand: palm on the beam, fingers over the front edge
    f.add(limb(&[HAND_L + v(0.75, 0.1, 1.75), HAND_L + v(0.1, 0.0, 1.2)], &[0.9, 0.85], 6), 0.2);
    hand(cfg, f, HAND_L + v(0.0, 0.05, 1.05), rot(72.0, 0.0, 0.0), [28.0, 62.0, 14.0], 0.5);
}

fn head(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let ll = *HEAD;
    f.add(limb(&[v(0.0, 3.5, 16.0), ll.p(v(0.0, 1.0, 0.0))], &[4.2, 3.3], 6), 0.6);
    // muzzle lower jaw gape
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.4, 0.5), v(3.2, 3.2, 2.9), M3::ID), 0.5),
        add(ll.ell(v(0.0, -2.3, 0.05), v(2.25, 1.9, 1.35), M3::ID), 0.45),
        add(
            limb(
                &[v(-2.6, 0.3, -1.5), v(-1.9, -1.7, -3.35), v(0.0, -2.9, -3.85), v(1.9, -1.7, -3.35), v(2.6, 0.3, -1.5)]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &[1.0, 0.9, 0.95, 0.9, 1.0],
                6,
            ),
            0.3,
        ),
        add(ll.ell(v(0.0, -0.5, -3.2), v(2.0, 2.0, 0.9), M3::ID), 0.4),
        sub(ll.ell(v(0.0, -2.3, -1.95), v(1.85, 2.6, 1.15), M3::ID), 0.2),
    ];
    ops.push(add(ll.ell(v(0.0, -4.0, 0.75), v(1.15, 0.7, 0.68), M3::ID), 0.15)); // nose
    for s in [-1.0, 1.0] {
        // lip socket bulging eye lower lid
        ops.push(add(ll.ell(v(s * 0.85, -3.8, 0.55), v(0.62, 0.62, 0.55), M3::ID), 0.12));
        ops.push(sub(ll.ell(v(s * 0.62, -4.45, 0.42), v(0.3, 0.45, 0.24), M3::ID), 0.06));
        ops.push(add(
            limb(
                &[v(s * 0.4, -3.7, -0.75), v(s * 1.6, -3.1, -0.45), v(s * 2.35, -1.6, -0.75), v(s * 2.5, -0.4, -1.6)]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &[0.5, 0.55, 0.5, 0.4],
                6,
            ),
            0.12,
        ));
        ops.push(sub(ll.ell(v(s * 1.42, -2.35, 1.35), v(1.05, 0.9, 0.85), M3::ID), 0.15));
        ops.push(add(ll.sphere(v(s * 1.4, -2.3, 1.38), 0.84), 0.03));
        ops.push(sub(ll.sphere(v(s * 1.3, -3.2, 1.25), cfg.pick(0.28, 0.33)), 0.04));
        ops.push(add(
            limb(
                &[v(s * 0.3, -3.0, 1.75), v(s * 1.1, -2.85, 2.35), v(s * 2.2, -2.0, 2.95), v(s * 2.9, -0.8, 2.9)]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &[0.5, 0.52, 0.5, 0.45],
                6,
            ),
            0.12,
        ));
        ops.push(add(
            limb(
                &[v(s * 0.7, -3.1, 0.75), v(s * 1.5, -2.95, 0.42), v(s * 2.35, -2.0, 0.7)]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &[0.33, 0.36, 0.33],
                6,
            ),
            0.1,
        ));
        ops.push(add(ll.ell(v(s * 2.3, -1.1, 0.2), v(0.85, 0.9, 0.7), M3::ID), 0.3));
        for i in 0..cfg.choose(3, 0) {
            // snarl
            ops.push(sub(
                limb(
                    &[
                        v(s * 0.15, -3.35 + 0.35 * i as f64, 1.35 + 0.12 * i as f64),
                        v(s * 0.75, -3.4 + 0.3 * i as f64, 1.0),
                        v(s * (1.25 + 0.3 * i as f64), -3.55 + 0.5 * i as f64, 0.3),
                    ]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                    &[0.07, 0.12, 0.07],
                    6,
                ),
                0.08,
            ));
        }
    }
    f.apply_ops(&ops);
    // teeth: long fangs at the corners of the upper jaw, tusks below, small ones between
    let mut tooth = |p: V3, d: V3, ln: f64, r: f64| {
        let d = d.unit();
        f.add(
            limb(
                &[ll.p(p - d * 0.3), ll.p(p + d * ln * 0.5 + v(0.0, -0.08, 0.0)), ll.p(p + d * ln)],
                &[r, r * 0.85, cfg.pick(0.24, 0.45)],
                4,
            ),
            0.03,
        );
    };
    for s in [-1.0, 1.0] {
        tooth(v(s * 1.65, -3.0, -0.8), v(s * 0.05, -0.1, -1.0), 1.75, cfg.pick(0.5, 0.58));
        tooth(v(s * 1.85, -2.3, -3.1), v(s * 0.15, -0.15, 1.0), 1.55, cfg.pick(0.48, 0.58));
        for [x, y] in [[0.45, -3.6], [1.05, -3.4]][..cfg.choose(2, 1)].iter().copied() {
            tooth(v(s * x, y, -0.85), v(0.0, 0.0, -1.0), 0.65, cfg.pick(0.33, 0.48));
        }
        for y in [-2.15, -1.4][..cfg.choose(2, 0)].iter().copied() {
            tooth(v(s * 2.1, y, -0.95), v(0.0, 0.0, -1.0), 0.7, 0.36);
        }
    }
    // pointed, tattered ears
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[ll.p(v(s * 2.4, 0.2, 2.2)), ll.p(v(s * 3.7, 0.2, 3.5)), ll.p(v(s * 4.5, 0.5, 5.0))],
                &[1.0, 0.8, cfg.pick(0.34, 0.5)],
                5,
            ),
            0.2,
        );
        f.sub(
            limb(
                &[ll.p(v(s * 2.75, -0.75, 2.6)), ll.p(v(s * 3.65, -0.6, 3.55)), ll.p(v(s * 4.2, -0.15, 4.4))],
                &[0.3, 0.42, 0.15],
                5,
            ),
            0.1,
        );
    }
    // mane: rows of locks that stream from the face, up over the crown and down past the jaw
    for (row, (n, y, rr, ln, fw)) in [
        (cfg.choose(26, 15), 1.7, 3.0, 3.2, 0.55),
        (cfg.choose(26, 15), 0.6, 3.05, 3.0, 0.35),
        (cfg.choose(23, 14), -0.55, 2.85, 2.5, 0.15),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..n {
            let a =
                (-168.0 + 336.0 * (i as f64 + 0.5 * (row % 2) as f64) / (n as f64 - 0.5)).to_radians() + rng.uniform(-0.05, 0.05);
            let (sa, ca) = (a.sin(), a.cos());
            if row == 2 && ca < -0.35 && sa.abs() < 0.55 {
                continue;
            }
            if (a.to_degrees().abs() - 47.0).abs() < 11.0 && row > 0 {
                continue; // ears
            }
            let z = ca * 0.95 + 0.1;
            let p = ll.p(v(sa * rr * (if ca > -0.3 { 1.0 } else { 0.92 }), y, z * rr - (if ca < -0.2 { 0.9 } else { 0.0 })));
            let d = ll.r * v(sa * 0.9, fw, ca * 0.8 + 0.1).unit();
            let q = rng.uniform(0.85, 1.2);
            lock(cfg, f, p, d, ln * q, cfg.pick(0.52, 0.64), 0.9 + 0.5 * sa.abs(), v(0.4 * rng.uniform(-1.0, 1.0), 0.3, 0.0));
        }
    }
    // forelock between the brows, bushy brows, whiskers on the lip and a beard under the jaw
    for i in 0..cfg.choose(7, 5) {
        let x = -1.5 + 3.0 * i as f64 / (cfg.pick(7.0, 5.0) - 1.0);
        lock(
            cfg,
            f,
            ll.p(v(x, -1.7, 2.75)),
            ll.r * v(x * 0.35, -0.35, 0.9),
            rng.uniform(1.4, 2.0),
            cfg.pick(0.44, 0.56),
            0.3,
            v(0.3 * x, 0.6, 0.0),
        );
    }
    for s in [-1.0, 1.0] {
        for i in 0..cfg.choose(5, 3) {
            let t = i as f64 / (cfg.pick(5.0, 3.0) - 1.0);
            lock(
                cfg,
                f,
                ll.p(v(s * (0.9 + 1.7 * t), -2.8 + 1.4 * t, 2.4 + 0.5 * t)),
                ll.r * v(s * (0.45 + 0.8 * t), -0.1 + 0.2 * t, 1.0 - 0.45 * t),
                rng.uniform(1.3, 1.7) + 0.9 * t,
                cfg.pick(0.42, 0.54),
                0.1 + 0.3 * t,
                v(0.0, 0.0, 0.0),
            );
        }
        for i in 0..cfg.choose(5, 3) {
            let t = i as f64 / (cfg.pick(5.0, 3.0) - 1.0);
            lock(
                cfg,
                f,
                ll.p(v(s * (2.1 + 0.5 * t), -2.4 + 1.7 * t, -0.2 - 0.6 * t)),
                ll.r * v(s * 1.0, 0.1 + 0.5 * t, 0.45 - 0.9 * t),
                rng.uniform(1.5, 2.5),
                cfg.pick(0.42, 0.54),
                0.7,
                v(0.0, 0.0, 0.0),
            );
        }
        for i in 0..cfg.choose(5, 3) {
            let t = i as f64 / (cfg.pick(5.0, 3.0) - 1.0);
            lock(
                cfg,
                f,
                ll.p(v(s * (1.35 + 1.1 * t), -2.6 + 2.3 * t, -4.0 + 0.8 * t)),
                ll.r * v(s * 0.35, -0.15, -1.0),
                rng.uniform(1.7, 2.3),
                cfg.pick(0.46, 0.56),
                0.2,
                v(0.0, 0.0, 0.0),
            );
        }
    }
}

/// The red tongue: broad and thick, hollowed along the middle, rolling out over the jaw and down to the channel.
fn tongue(cfg: &Cfg, f: &mut Field) {
    let ll = *HEAD;
    let qq = spline(
        &[
            ll.p(v(0.0, -0.2, -2.2)),
            ll.p(v(0.0, -2.3, -2.35)),
            ll.p(v(0.05, -4.3, -2.55)),
            v(-0.2, -7.3, 11.9),
            v(0.35, -7.0, 8.9),
            v(0.9, -5.6, 6.2),
            v(0.5, -5.2, 3.8),
            v(-0.4, -6.4, 1.7),
            v(-0.8, -8.3, 1.0),
            v(-0.6, -9.9, 1.7),
            v(-0.3, -10.0, 3.0),
            v(-0.2, -9.1, 3.4),
        ],
        160,
    );
    let last = qq.len() - 1;
    let tt = |i: usize| i as f64 / last as f64;
    // the way the tongue runs, and across it
    let along: Vec<V3> = (0..=last).map(|i| (qq[(i + 1).min(last)] - qq[i.saturating_sub(1)]).unit()).collect();
    let across = |(i, t): (usize, &V3)| {
        let ang = 0.28 * (2.0 * PI * tt(i) * 1.3).sin();
        let s = v(ang.cos(), 0.0, ang.sin() * 0.6);
        (s - *t * s.dot(*t)).unit()
    };
    let ss: Vec<V3> = along.iter().enumerate().map(across).collect();
    let mut nn: Vec<V3> = ss.iter().zip(&along).map(|(s, t)| s.cross(*t)).collect();
    if nn[60][1] > 0.0 {
        nn.iter_mut().for_each(|n| *n = -*n);
    }
    let wide = |t: f64| interp(t, &[0.0, 0.2, 0.4, 0.62, 0.8, 0.92, 1.0], &[1.25, 1.35, 1.45, 1.5, 1.3, 0.9, 0.25]);
    let ww: Vec<f64> = (0..=last).map(|i| wide(tt(i))).collect();
    let sheet = |u: f64, w: f64| {
        let x = (w - 0.5) * 2.0;
        let h = 0.42 * x * x - 0.1 + 0.07 * (60.0 * u).sin() * (1.0 - x * x);
        let i = ((u * last as f64) as usize).min(last - 1);
        let t = u * last as f64 - i as f64;
        let at = |a: &[V3]| a[i] + (a[i + 1] - a[i]) * t;
        at(&qq) + at(&ss) * x * (ww[i] + (ww[i + 1] - ww[i]) * t) + at(&nn) * h
    };
    f.add(Cloth::new(sheet, cfg.pick(0.62, 0.7), 19.0), 0.08);
    // the furrow down the middle
    let furrow: Vec<V3> = (18..146).step_by(4).map(|i| qq[i] + nn[i] * cfg.pick(0.52, 0.62)).collect();
    let mut rs = vec![cfg.pick(0.27, 0.28); furrow.len()];
    (rs[0], rs[furrow.len() - 1]) = (0.1, 0.1);
    f.sub(limb(&furrow, &rs, 2), 0.12);
    if !cfg.fdm {
        // taste buds and drips
        let mut rng = Rng::new(12);
        for _ in 0..60 {
            let j = rng.uniform(25.0, 135.0) as usize;
            let x = rng.uniform(0.35, 0.85) * rng.choice(&[-1.0, 1.0]);
            f.add(Sphere(qq[j] + ss[j] * x * ww[j] + nn[j] * (0.5 + 0.42 * x * x), 0.17), 0.06);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 7979;
    let (rr, hh, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 28.0), cfg.vox(cfg.pick(0.092, 0.1)));
    fields(&mut f, r_top, seed);
    gate(cfg, &mut f);
    for [x, y] in [[-5.3_f64, -6.9], [-7.5, -6.0], [-5.6, -3.9], [5.3, -8.0], [6.2, -3.9], [9.0, -3.9]] {
        rice(cfg, &mut f, x, y, &mut rng);
        if x.hypot(y) < 8.7 {
            rings(&mut f, v(x, y, 0.0), &[1.15]);
        }
    }
    hat_and_hoe(cfg, &mut f);
    cloud(cfg, &mut f, seed);
    bolt(cfg, &mut f);
    head(cfg, &mut f, &mut rng);
    arms(cfg, &mut f, &mut rng);
    tongue(cfg, &mut f);
    // trim to the base
    f.floor(-0.55);
    f.map(|p, d| smax(d, p[0].hypot(p[1]) - (r_top - 0.12 + (rr - r_top) * ((p[2] - 0.4) / 2.0).clamp(0.0, 1.0)), 0.12));
    f.fill_voids();
    let s = f.to_solid()?;
    let m = bevel_base(25.0, cfg).union(&s.simplify(cfg.vox(0.007)).translate(0.0, 0.0, hh));
    let head_top = m.bounding_box().map_or(0.0, |b| b.max()[2]) - hh;
    figure(m, &[("head_top", head_top)])
}
