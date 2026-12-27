//! Nothic, Medium, 25 mm base: an aberration of the Underdark, once a scholar, warped by a secret that was never
//! meant to be read. One huge lidded eye fills its face. It crouches over a grimoire left open on a broken stone
//! plinth, its left claws spread on the page, and has just looked up: the right hand is raised, talons open.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::claws::hand;
use crate::kits::common::largest;
use crate::kits::undead::{even, relief, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::TAU;
use std::sync::Arc;

/// Radii of a quill or claw: full for most of its length, drawn to a blunt point at the end.
fn quill(r0: f64, r1: f64) -> Vec<f64> {
    linspace(0.0, 1.0, 16).map(|t| r0 + (r1 - r0) * t.powf(1.7)).collect()
}

/// Stringy limb segment a-b: a bone line, two muscle bellies either side of it and a tendon to the far joint.
fn sinewy(a: V3, b: V3, ra: f64, rb: f64, side: V3, belly: f64) -> Vec<Op> {
    let ax = (b - a).unit();
    let s = (side - ax * side.dot(ax)).unit();
    let mut ops = vec![add(Cone(a, b, ra, rb), 0.45)];
    for (sg, w) in [(1.0, 1.0), (-1.0, 0.8)] {
        let q = [
            a + s * sg * ra * 0.3,
            a + (b - a) * 0.35 + s * sg * ra * (0.45 + belly * w),
            a + (b - a) * 0.72 + s * sg * rb * 0.55,
            b + s * sg * rb * 0.35,
        ];
        ops.push(add(
            Tube::new(
                &spline(&q, 6),
                &linspace(0.0, 1.0, 19)
                    .map(|u: f64| interp(u, &[0.0, 0.35, 0.75, 1.0], &[ra * 0.55, ra * 0.72, rb * 0.55, rb * 0.5]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.12,
        ));
    }
    ops
}

/// Long foot from the raised heel to the ball, with three knuckled, clawed toes.
fn foot(cfg: &Cfg, hock: V3, ball: V3, fwd: (f64, f64)) -> Vec<Op> {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let f = v(fwd.0, fwd.1, 0.0).unit();
    let sd = v(-f[1], f[0], 0.0);
    let mut ops = vec![
        add(Cone(hock, ball, 0.8, 0.85), 0.3),
        add(Sphere(hock - f * 0.35 + UP * 0.1, 0.72), 0.25),
        add(Ellipsoid(ball, v(1.35, 1.15, 0.8), M3([sd, f, UP])), 0.35),
    ];
    for a in [-1.0, 0.0, 1.0] {
        let d = (f + sd * a * 0.48).unit();
        let p0 = ball + sd * a * 0.7;
        let (k, e) = (p0 + d * 1.25 + UP * 0.35, p0 + d * 2.25 - UP * 0.1);
        ops.extend([
            add(Cone(hock * 0.35 + ball * 0.65 + UP * 0.5, k, fp(0.26, 0.45), fp(0.4, 0.5)), 0.12),
            add(Cone(p0, k, 0.62, 0.58), 0.12),
            add(Cone(k, e, 0.58, 0.5), 0.08),
        ]);
        let c = [e + UP * 0.05, e + d * 0.65 + UP * 0.15, e + d * 1.2 - UP * 0.1, e + d * 1.5 - UP * 0.45];
        ops.push(add(Tube::new(&spline(&c, 5), &quill(fp(0.48, 0.56), cfg.tip(0.25)), false), 0.05));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1147;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let (r_b, h, r_top) = base_dims(DIAM);
    let hs = cfg.vox(fp(0.1, 0.105));
    let ps = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut f = Field::new(v(-r_b - 1.0, -r_b - 1.5, h - 0.7), v(r_b + 0.5, r_b + 1.5, h + 29.0), hs);

    // trunk: pelvis, hollow belly, ribcage, hunched shoulders
    let (pel, chest) = (ps(0.0, 4.4, 8.6), ps(0.0, 1.2, 14.6));
    let mc = rot(38.0, 0.0, 0.0);
    let cs = Local { c: chest, r: mc, s: 1.0 };
    let mut ops = vec![
        add(Ellipsoid(pel, v(2.7, 2.1, 2.0), rot(25.0, 0.0, 0.0)), 0.0),
        add(Cone(pel + v(0.0, -0.2, 0.8), chest + v(0.0, 0.6, -1.5), 1.75, 2.0), 0.8),
        add(cs.ell(V3::splat(0.0), v(3.5, 2.75, 3.9), M3::ID), 0.8),
        add(cs.ell(v(0.0, 0.9, 2.5), v(3.9, 1.9, 1.8), M3::ID), 0.8),
    ];
    for sx in [-1.0, 1.0] {
        // shoulder blade
        ops.push(add(cs.ell(v(sx * 1.7, 2.0, 0.6), v(1.35, 0.75, 2.1), rot(0.0, sx * 14.0, 0.0)), 0.35));
        // collarbone
        ops.push(add(rod(cs.p(v(0.5 * sx, -2.0, 2.7)), cs.p(v(sx * 3.7, -0.2, 2.8)), 0.5), 0.2));
        // ribs
        for i in 0..5 {
            let z = 1.6 - 1.15 * i as f64;
            let w = (1.0 - (z / 4.1).powi(2)).max(0.05).sqrt();
            let q = linspace(0.3, 2.2, 10)
                .map(|a: f64| cs.p(v(sx * 3.5 * w * a.sin(), -2.7 * w * a.cos(), z - 0.35 * a.cos())))
                .collect::<Vec<_>>();
            ops.push(add(even(&q, fp(0.34, 0.45)), 0.12));
        }
    }

    // legs
    for (hip, knee, hock, ball, fwd) in [
        (ps(-1.9, 4.2, 8.2), ps(-5.6, -0.2, 8.4), ps(-5.2, 3.9, 3.7), ps(-5.5, 0.9, 0.95), (-0.25, -1.0)),
        (ps(1.9, 4.4, 8.2), ps(5.9, 1.4, 8.8), ps(5.5, 6.3, 4.1), ps(5.9, 3.7, 0.95), (0.35, -1.0)),
    ] {
        let side = v(0.0, -0.3, 1.0);
        ops.extend(sinewy(hip, knee, 1.75, 1.05, side, 0.05));
        ops.push(add(Sphere(knee + v(0.0, -0.15, 0.1), 1.02), 0.5));
        ops.extend(sinewy(knee, hock, 1.05, 0.7, v(0.0, 1.0, 0.6), 0.5));
        ops.extend(foot(cfg, hock, ball, fwd));
    }

    // arms: left down on the page, right raised
    let mut hn = Vec::<Op>::new();
    let book = ps(4.7, -6.6, 4.3);
    let (wl, wr) = (book + v(0.9, 2.2, 2.7), ps(-8.3, -5.0, 17.0));
    for (sx, el, wr) in [(1.0, ps(9.0, 0.5, 12.2), wl), (-1.0, ps(-9.4, 0.8, 12.6), wr)] {
        let sh = cs.p(v(3.9 * sx, 0.3, 2.7));
        ops.push(add(Sphere(sh, 1.55), 0.6));
        ops.extend(sinewy(sh, el, 1.2, 0.85, v(0.0, -0.5, 1.0), 0.35));
        ops.push(add(Sphere(el, 0.98), 0.2));
        ops.extend(sinewy(el, wr, 1.0, 0.66, v(sx, 0.0, 0.4), 0.5));
    }
    hand(cfg, &mut hn, wl, v(-0.25, -0.72, -0.72), v(0.0, 0.5, -1.0), 1.5, 17.0, 14.0, 1.0, 18.0);
    hand(cfg, &mut hn, wr, v(0.05, -0.45, 1.0), v(0.3, -1.0, -0.2), 1.55, 17.0, 20.0, 1.05, 18.0);

    // head
    let hc = ps(0.0, -4.0, 18.3);
    let mh = rot(4.0, 0.0, -9.0);
    let ks = Local { c: hc, r: mh, s: 1.0 };
    ops.extend([
        add(Cone(cs.p(v(0.0, 0.2, 3.0)), ks.p(v(0.0, 1.6, -0.3)), 2.2, 2.0), 0.8),
        add(ks.ell(v(0.0, 0.6, 0.7), v(3.9, 3.7, 3.7), M3::ID), 0.7),
        add(ks.ell(v(0.0, -0.9, -2.5), v(3.2, 2.5, 1.35), M3::ID), 0.7),
        add(ks.ell(v(0.0, -0.6, -3.9), v(2.85, 2.5, 0.95), M3::ID), 0.4),
    ]);
    f.apply_ops(&ops);
    f.apply_each(&hn);
    // mouth: a wide curved slot with fangs from both jaws
    f.sub(ks.ell(v(0.0, -2.4, -3.2), v(2.75, 1.9, 0.62), rot(0.0, 0.0, 0.0)), 0.15);
    let nt = cfg.choose(9, 6);
    for (row, z0, dz) in [(0, -2.45, -1.0), (1, -3.95, 1.0)] {
        for j in 0..(nt - row) {
            let a = (j as f64 - (nt as f64 - row as f64 - 1.0) / 2.0) / ((nt as f64 - 1.0) / 2.0) * 1.02;
            let ln = if (j + row) % 2 != 0 { 1.05 } else { 0.75 };
            let b = v(2.55 * a.sin(), -0.75 - 2.05 * a.cos(), z0);
            let lean = if j % 2 == 0 { 0.08 } else { -0.08 };
            f.add(ks.cone(b, b + v(lean, -0.12, dz * ln), fp(0.44, 0.54), cfg.tip(0.28)), 0.06);
        }
    }

    // hide: spine knobs, warts, skin noise
    let mut rng = Rng::new(SEED);
    for t in linspace(0.0, 1.0, 9) {
        let q = pel * (1.0 - t) + cs.p(v(0.0, 0.0, 3.2)) * t;
        if let Some(s) = f.surface_point(q, v(0.0, 1.0, 0.75), 6.0) {
            f.add(Ellipsoid(s - v(0.0, 1.0, 0.75).unit() * 0.2, v(0.8, 0.6, 0.5), rot(-35.0, 0.0, 0.0)), 0.4);
        }
    }
    for _ in 0..cfg.choose(60, 26) {
        let head = rng.unit() < 0.5;
        let d = (rng.normal3(0.0, 1.0) + if head { v(0.0, 0.5, 0.3) } else { v(0.0, 0.8, 0.0) }).unit();
        let s = f.surface_point(if head { hc } else { chest }, d, 5.0);
        if let Some(s) = s.filter(|_| !(head && mh.inv(d)[1] < -0.45)) {
            let q = rng.uniform(0.3, 0.55);
            f.add(Sphere(s - d * q * 0.45, q), 0.2);
        }
    }
    let (skin, fine) = (Noise3::new(1.3, SEED), Noise3::new(0.6, SEED + 1));

    f.ripple(0.4, |p| 0.08 * skin.at(p) + 0.05 * fine.at(p));

    // the eye, over the hide so that it stays smooth
    let (er, ec) = (2.75, ks.p(v(0.0, -2.05, 0.75)));
    let fw = (mh * v(0.0, -1.0, -0.04)).unit();
    let u = fw.cross(UP).unit();
    let vs = u.cross(fw);
    f.add(Sphere(ec, er), 0.03);
    // lids: a shell over the eyeball with an almond opening, a thick rim and wrinkles following it
    // opening half angles (radians): up, down, sideways
    let (top, bot, half) = (0.8, 0.66, 1.18);
    let arch = |p: f64| (1.0 - (p / half).powi(2)).max(0.0).powf(0.75);
    let lids = |p: V3| {
        let V3([a, b, c]) = M3([u, vs, fw]).inv(p - ec);
        let r = (a * a + b * b + c * c).sqrt() + 1e-6;
        let (phi, th) = (a.atan2(c), (b / r).clamp(-1.0, 1.0).asin());
        (r - (er + 0.42)).max(((if th > 0.0 { top } else { bot }) * arch(phi) - th.abs()) * er * 0.8)
    };
    f.add(Func(lids, ec - V3::splat(er) - V3::splat(0.6), ec + V3::splat(er) + V3::splat(0.6)), 0.12);
    for (sg, m0) in [(1.0, top), (-1.0, bot)] {
        for (off, rad, lift, w) in [(0.05, 0.42, 0.28, 1.0), (0.34, 0.3, 0.36, 0.95), (0.58, 0.26, 0.34, 0.8)] {
            let mut q = Vec::new();
            for ph in linspace(-half * w, half * w, 21) {
                let t = sg * (m0 * arch(ph) + off * (0.35 + 0.65 * arch(ph / w)));
                q.push(ec + (u * ph.sin() * t.cos() + vs * t.sin() + fw * ph.cos() * t.cos()) * (er + lift));
            }
            f.add(even(&q, rad), 0.16);
        }
    }
    let ir: f64 = 1.42;
    let dep = (er.powi(2) - ir.powi(2)).sqrt();
    f.add(Ring(ec + fw * dep, fw.unit(), ir, fp(0.2, 0.34)), 0.1);
    if !cfg.fdm {
        for j in 0..16 {
            let a = TAU * j as f64 / 16.0;
            let e = u * a.cos() + vs * a.sin();
            f.sub(rod(ec + fw * (er * 0.985) + e * 0.75, ec + fw * (dep + 0.18) + e * 1.12, 0.11), 0.04);
        }
    }
    f.sub(Ellipsoid(ec + fw * er, v(fp(0.5, 0.55), 0.95, 0.55), M3([u, vs, fw])), 0.06);

    // quill crest from the brow over the crown and down the back
    let mut crest = Vec::new();
    for (i, a) in [62.0_f64, 84.0, 106.0, 128.0].map(f64::to_radians).into_iter().enumerate() {
        for &x in if i % 2 == 0 { &[-0.45, 0.0, 0.45][..] } else { &[-0.24, 0.24] } {
            let d = mh * v(x * 1.35, -a.cos(), a.sin()).unit();
            crest.push((hc + mh * v(0.0, 0.6, 0.7), d, 3.5 - 0.25 * i as f64 - 1.5 * f64::abs(x)));
        }
    }
    for (t, ln) in [(3.0, 3.5), (1.6, 3.3), (0.1, 3.0), (-1.5, 2.5), (-3.2, 1.9)] {
        for x in [-0.3, 0.3] {
            crest.push((cs.p(v(0.0, 0.0, t)), mc * v(x, 1.0, 0.15).unit(), ln));
        }
    }
    for (o, d, ln) in crest.iter().copied() {
        let Some(s) = f.surface_point(o, d, 6.0) else {
            continue;
        };
        let bend = if d[2] > 0.5 { v(0.0, 0.45, -0.12) } else { v(0.0, 0.1, -0.35) };
        let q = vec![s - d * 0.4, s + d * ln * 0.4, s + d * ln * 0.75 + bend * ln * 0.25, s + d * ln + bend * ln * 0.62];
        f.add(Tube::new(&spline(&q, 5), &quill(fp(0.62, 0.74), cfg.tip(0.27)), false), 0.15);
    }

    // plinth, grimoire and litter
    let st = Arc::new(Noise3::new(1.5, SEED + 5));
    let mut g = Vec::new();
    let mb = rot(16.0, 0.0, 12.0);
    let bs = Local { c: book, r: mb, s: 1.0 };
    // the cover
    g.extend([
        add(
            Displace(
                Cuboid(ps(4.7, -6.3, 0.4), v(2.8, 2.3, 0.9), 0.2, rot(0.0, 0.0, 12.0)),
                relief(&st, 0.22, V3::splat(1.0)),
                0.25,
            ),
            0.0,
        ),
        add(
            Displace(
                Cuboid(ps(4.7, -6.2, 2.2), v(2.2, 1.8, 1.6), 0.2, rot(0.0, 0.0, 8.0)),
                relief(&st, 0.22, V3::splat(1.0)),
                0.25,
            ),
            0.1,
        ),
        add(bs.cuboid(v(0.0, 0.0, -0.55), v(3.1, 2.1, 0.36), 0.15, M3::ID), 0.1),
    ]);
    // two swelling blocks of pages
    for sx in [-1.0, 1.0] {
        g.push(add(bs.cuboid(v(sx * 1.42, 0.0, 0.0), v(1.42, 1.85, 0.42), 0.18, rot(0.0, sx * 7.0, 0.0)), 0.03));
        for j in 0..cfg.choose(6, 0) {
            let y = 1.35 - 0.54 * j as f64;
            let z = 0.42;
            let half = if j * 7 % 3 == 0 { 2.0 } else { 2.4 };
            g.push(sub(bs.cone(v(sx * 0.5, y, z + 0.1), v(sx * half, y, z - 0.14), 0.13, 0.13), 0.03));
        }
    }
    g.push(sub(bs.cone(v(0.0, -2.2, 0.55), v(0.0, 2.2, 0.55), 0.24, 0.24), 0.08));
    // rolled scroll with a loose end
    let (s0, s1) = (ps(-3.6, -8.6, 0.75), ps(0.2, -9.3, 0.75));
    g.extend([
        add(rod(s0, s1, 0.72), 0.0),
        add(Cuboid((s0 + s1) / 2.0 + v(0.25, 1.05, -0.45), v(1.6, 1.1, fp(0.4, 0.5)), 0.1, rot(0.0, 0.0, -10.0)), 0.15),
    ]);
    let ax = (s1 - s0).unit();
    for (e, sg) in [(s0, -1.0), (s1, 1.0)] {
        g.extend([
            sub(Cuboid(e + ax * sg * 1.0, V3::splat(1.0), 0.0, M3([ax, UP.cross(ax), UP])), 0.08),
            sub(Sphere(e, 0.28), 0.05),
        ]);
    }
    // closed book, candle stub in a puddle of wax
    let cb = ps(-4.7, 7.1, 0.7);
    let mk = rot(0.0, 0.0, 35.0);
    g.extend([
        add(Cuboid(cb, v(1.9, 1.45, 0.75), 0.12, mk), 0.0),
        sub(Cuboid(cb + mk * v(1.9, 0.0, 0.0), v(0.22, 1.7, 0.38), 0.05, mk), 0.05),
        add(Ellipsoid(cb + UP * 0.8, v(1.15, 1.0, 0.4), M3::ID), 0.15),
        add(Cone(cb + UP * 0.8, cb + UP * 3.2, 0.72, 0.68), 0.15),
    ]);
    for (a, dz) in [(0.3_f64, 1.2), (2.2, 1.9), (4.1, 1.5)] {
        let e = v(a.cos(), a.sin(), 0.0) * 0.66;
        g.push(add(Cone(cb + e + UP * 3.3, cb + e + UP * dz, fp(0.24, 0.36), fp(0.32, 0.42)), 0.08));
    }
    g.push(add(Cone(cb + UP * 3.4, cb + v(0.1, 0.0, 4.5), fp(0.3, 0.52), cfg.tip(0.2)), 0.08));
    for (x, y, q) in [(8.9, -1.6, 0.9), (9.6, -0.2, 0.6), (0.4, 9.2, 1.0), (2.2, 9.6, 0.6), (-9.7, -3.2, 0.8), (-0.4, -5.4, 0.55)]
    {
        g.push(add(
            Displace(
                Cuboid(ps(x, y, 0.25), v(q, q * 0.8, q * 0.7), 0.15, rot(12.0, 9.0, 47.0 * x)),
                relief(&st, 0.22, V3::splat(1.0)),
                0.25,
            ),
            0.08,
        ));
    }
    f.apply_ops(&g);

    f.map(|p, d| {
        let (d, rad) = (d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_b - 0.05)), p[0].hypot(p[1]));
        if p[2] < h + 0.4 {
            d.max(rad - (r_top - 0.2))
        } else {
            d
        }
    });

    let head_top = ks.p(v(0.0, 0.6, 4.4))[2] - h;
    let base = textured_base(DIAM, Style::Flagstone, SEED, cfg)?;

    figure(largest(Manifold::batch_union(&[base, f.to_solid()?])), &[("head_top", head_top)])
}
