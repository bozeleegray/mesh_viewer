//! Gulthias Blight (#1048), Gargantuan, on the 50 mm Large base like the other giants: a vampire was put to rest here with a stake through the
//! heart. The stake was green wood. It took root, and it is thirsty.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{frame, rot, v, M3, UP, V3};
use crate::kits::anatomy::pelvis_ops;
use crate::kits::blight::{bark, dead, maw, Limbs, Shape, LIMB};
use crate::kits::bones;
use crate::kits::courtly::block;
use crate::kits::folk::curve;
use crate::kits::monster::undead::skull_ops;
use crate::kits::sculpt::disc;
use crate::kits::skeleton::{ribcage_ops, shoulder, spine_ops, thorax_spine};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 50.0;
/// Middle of the coffin on the ground, its half length and half width, and how high its rim is.
const COFFIN: [f64; 2] = [0.4, -13.2];
const HALF: [f64; 2] = [11.6, 4.7];
const RIM: f64 = 5.6;
/// Size of the bones, and the height of the breastbone's axis.
const BONES: f64 = 0.92;
const LIES: f64 = 3.9;

/// The coffin of stone with its dead: on the back, head to the right (x < 0), the fangs still in place.
fn coffin(cfg: &Cfg, h: f64) -> (Vec<Op>, V3) {
    let c = v(COFFIN[0], COFFIN[1], h);
    let mut o = vec![
        add(Cuboid(c + UP * (0.5 * RIM - 0.3), v(HALF[0], HALF[1], 0.5 * RIM + 0.3), 0.25, M3::ID), 0.2),
        add(Cuboid(c + UP * 0.5, v(HALF[0] + 0.7, HALF[1] + 0.7, 0.8), 0.3, M3::ID), 0.1), // plinth
        add(Cuboid(c + UP * (RIM - 0.5), v(HALF[0] + 0.4, HALF[1] + 0.4, 0.5), 0.2, M3::ID), 0.1),
        sub(Cuboid(c + UP * (RIM + 1.2), v(HALF[0] - 1.5, HALF[1] - 1.5, RIM - 0.4), 0.5, M3::ID), 0.15),
    ];
    // arches along its front, a bat in the middle one
    for i in -3..=3 {
        let x = c[0] + 3.2 * f64::from(i);
        let (y, w) = (c[1] - HALF[1] - 0.05, cfg.pick(0.26, 0.36));
        let p = |a: f64, z: f64| v(x + a, y, h + z);
        o.push(sub(curve(&[p(-1.1, 1.7), p(-1.1, 3.0), p(-0.75, 3.9), p(0.0, 4.5), p(0.75, 3.9), p(1.1, 3.0), p(1.1, 1.7)], &[w]), 0.05));
        if i == 0 {
            o.push(add(Ellipsoid(p(0.0, 2.9), v(0.36, 0.4, 0.62), M3::ID), 0.05));
            for s in [-1.0, 1.0] {
                o.push(add(curve(&[p(0.0, 3.1), p(0.45 * s, 3.5), p(0.85 * s, 2.7)], &[0.38, 0.34, cfg.pick(0.26, 0.4)]), 0.05));
            }
        }
    }
    // up is the front of the body, -x its head
    let m = M3([v(0.0, 1.0, 0.0), v(0.0, 0.0, -1.0), v(-1.0, 0.0, 0.0)]);
    let vc = c + v(-2.0, 0.0, LIES);
    o.extend(ribcage_ops(cfg, vc, m, BONES, 0.34, 1.0));
    let thorax = thorax_spine(vc, m, BONES);
    let (pelvis, pi) = pelvis_ops(cfg, vc + v(6.0, 0.0, -0.6), m, 0.88);
    let (skull, si) = skull_ops(cfg, vc + v(-5.6, 0.0, 0.0), m * rot(8.0, 0.0, 26.0), 0.86, 30.0, true);
    o.extend(pelvis);
    o.extend(skull);
    let mut spine = vec![pi.sacrum_top];
    spine.extend(thorax);
    spine.push(si.base);
    o.extend(spine_ops(cfg, &spine, -UP, 0.66, 0.42, 0.6));
    // fangs, longer than they ought to be
    let l = crate::kits::folk::Local(vc + v(-5.6, 0.0, 0.0), m * rot(8.0, 0.0, 26.0), 0.86);
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 0.42, -2.4, -2.0], [s * 0.42, -2.5, -3.0], cfg.pick(0.32, 0.5), cfg.pick(0.2, 0.42)), 0.04));
    }
    // both hands reach for the stake
    let heart = vc + v(-0.6, 0.35, 0.0);
    for s in [-1.0, 1.0] {
        let sh = shoulder(vc, m, BONES, s);
        let el = v(sh[0] + 3.3, c[1] + 2.75 * s, h + LIES - 0.6);
        let wr = heart + v(1.0 + 0.4 * s, 0.75 * s, 2.7);
        o.extend(bones::bone(cfg, sh, el, 0.42, 0.72));
        o.extend(bones::bone(cfg, el, wr, 0.42, 0.66));
        for k in [-0.5, 0.2, 0.9] {
            let r = cfg.pick(0.34, 0.5);
            o.push(add(curve(&[wr, wr + v(-0.9, 0.2 * s, k), heart + v(-1.0, -0.4 * s, 2.7 + k)], &[r]), 0.08));
        }
        // one leg out straight, the other one bent
        let hip = pi.hips[s];
        let knee = hip + v(2.4, 0.35 * s, if s > 0.0 { 2.4 } else { -0.1 });
        let foot = v(c[0] + HALF[0] - 2.4, c[1] + 1.4 * s, h + 2.5);
        o.extend(bones::bone(cfg, hip, knee, 0.46, 0.76));
        o.extend(bones::bone(cfg, knee, foot, 0.42, 0.7));
    }
    // earth has blown in: it carries the bones
    let dirt = Noise3::new(1.7, 1049);
    o.push(add(Displace(Cuboid(c + UP * 1.9, v(HALF[0] - 1.2, HALF[1] - 1.2, 1.35), 0.3, M3::ID), move |p: V3| 0.3 * dirt.at(p), 0.3), 0.15));
    (o, heart)
}

/// Seed pod on its stalk: a drop with a seam, a thing with twigs for claws curled up inside pushes against the skin of one side.
fn pod(cfg: &Cfg, p: V3, r: f64) -> Vec<Op> {
    let k = cfg.pick(0.38, 0.55);
    let c = p - UP * (2.0 * r);
    let mut o = vec![
        add(curve(&[p + UP * 0.5, p - UP * 0.5, c + UP * (0.8 * r)], &[k, k, 0.5 * r]), 0.15),
        add(Ellipsoid(c, v(r, r, 1.35 * r), M3::ID), 0.25),
        add(Cone(c - UP * r, c - UP * (1.9 * r), 0.42 * r, cfg.pick(0.24, 0.5)), 0.15),
    ];
    for i in 0..5 {
        let (s, q) = (1.2566 * f64::from(i)).sin_cos();
        let d = v(s, q, 0.0);
        o.push(sub(curve(&[c + d * (0.55 * r) + UP * (1.2 * r), c + d * (1.05 * r), c + d * (0.55 * r) - UP * (1.2 * r)], &[0.14]), 0.05));
    }
    o
}

/// Twig blight fresh out of its pod, 9 mm high: a bundle of sticks that stretches.
fn sapling(cfg: &Cfg, c: V3) -> Vec<Op> {
    let p = |x: f64, y: f64, z: f64| c + v(x, y, z);
    let t = cfg.pick(0.34, 0.52);
    let mut o = vec![add(curve(&[p(0.0, 0.0, 2.6), p(0.2, 0.3, 4.4), p(0.0, -0.2, 6.4)], &[0.95, 0.75, 0.95]), 0.2)];
    for s in [-1.0, 1.0] {
        o.push(add(curve(&[p(0.2 * s, 0.0, 3.0), p(1.3 * s, -0.4, 2.0), p(1.1 * s, 0.2, 0.0)], &[0.62, 0.5, 0.5]), 0.2));
        for d in [-0.8, 0.8] {
            o.push(add(Cone(p(1.1 * s, 0.1, 0.35), p(1.1 * s + d, -1.2, 0.2), cfg.tip(0.42), t), 0.1));
        }
        o.push(add(curve(&[p(0.2 * s, 0.0, 5.2), p(1.7 * s, -0.3, 5.8), p(2.4 * s, -0.8, 7.8)], &[0.5, cfg.tip(0.42), cfg.tip(0.4)]), 0.2));
        for d in [-0.7, 0.0, 0.7] {
            o.push(add(Cone(p(2.4 * s, -0.8, 7.7), p(2.5 * s + d, -1.2, 9.4 - 0.4 * d.abs()), cfg.tip(0.36), t), 0.08));
        }
        o.push(add(Cone(p(0.2 * s, 0.0, 6.6), p(0.9 * s, 0.2, 8.6), 0.45, t), 0.12));
        o.push(sub(Sphere(p(0.36 * s, -1.05, 6.6), 0.27), 0.04));
    }
    o.push(sub(Ellipsoid(p(0.0, -1.1, 5.75), v(0.42, 0.4, 0.2), M3::ID), 0.04));
    // halves of the pod it came out of
    for (x, y, a) in [(2.6, 1.4, 20.0), (-2.4, 1.6, -30.0)] {
        o.push(add(Ellipsoid(p(x, y, 0.5), v(1.7, 1.2, 0.8), rot(0.0, 0.0, a)), 0.15));
        o.push(sub(Ellipsoid(p(x, y, 1.25), v(1.25, 0.8, 0.72), rot(0.0, 0.0, a)), 0.1));
    }
    o
}

/// Thorns on a limb: hooked, all round, one every `step` mm.
fn thorns(cfg: &Cfg, f: &mut Field, q: &[V3], r: &dyn Fn(f64) -> f64, step: f64, rng: &mut Rng) {
    let n = q.len();
    let mut run = 0.0;
    for i in 2..n - 1 {
        run += (q[i] - q[i - 1]).len();
        if run < step {
            continue;
        }
        run = 0.0;
        let d = (q[i] - q[i - 1]).unit();
        let (u, w, _) = frame(d, UP);
        let a = rng.uniform(0.0, 6.28);
        let e = u * a.cos() + w * a.sin();
        let p = q[i] + e * (0.7 * r(i as f64 / (n - 1) as f64));
        f.add(curve(&[p, p + e * 1.5, p + e * 2.3 + d * 0.9], &[0.72, 0.5, cfg.pick(0.24, 0.52)]), 0.2);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1050;
    let (r_b, hh, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(seed);
    let zz = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_b, -r_b, hh - 0.8), v(r_b, r_b, hh + 66.0), cfg.vox(cfg.pick(0.17, 0.175)));
    let mut tt = Limbs(Vec::new());
    // trunk: three stems wound round one another
    for (k, r0) in [(0.0f64, 5.0), (2.1, 4.4), (4.2, 4.4)] {
        let p: Vec<V3> = (0..6)
            .map(|i| {
                let t = f64::from(i) / 5.0;
                let (s, c) = (k + 2.4 * t).sin_cos();
                let r = 3.6 * (1.0 - 0.45 * t);
                zz(r * c + 1.2 * (3.0 * t).sin(), 5.6 + r * s - 1.4 * t, 4.0 + 28.0 * t)
            })
            .collect();
        tt.add(&mut f, &p, r0, 2.9, Shape { k: 1.1, knots: 0.05, ..LIMB });
    }
    let burl = Noise3::new(2.5, seed);
    f.add(Displace(Ellipsoid(zz(0.4, 6.4, 5.0), v(7.6, 6.6, 4.4), M3::ID), move |p: V3| 0.5 * burl.at(p), 0.6), 1.5);
    // four roots carry it, clear of the coffin
    for [a, r, zt, r0] in [[-12.0_f64, 16.5_f64, 7.6_f64, 2.7_f64], [58.0, 13.6, 7.0, 2.6], [122.0, 13.6, 7.4, 2.6], [190.0, 16.5, 8.0, 2.7]] {
        let t = a.to_radians();
        let (o, s) = (v(t.cos(), t.sin(), 0.0), v(-t.sin(), t.cos(), 0.0));
        let c = zz(0.3, 5.4, 0.0);
        let w = rng.uniform(-1.6, 1.6);
        let q = tt.add(
            &mut f,
            &[c + o * 2.0 + UP * 6.5, c + o * 6.0 + UP * zt + s * (w * 0.4), c + o * 10.0 + UP * (zt * 0.66) + s * w, c + o * (r - 1.6) + UP * 2.2 + s * (w * 0.6), c + o * r + UP * 0.9],
            r0,
            1.2,
            Shape { k: 1.2, knots: 0.06, ..LIMB },
        );
        for (b, ll) in [(-0.75_f64, 3.6), (0.0, 4.4), (0.8, 3.4)] {
            let d = o * b.cos() + s * b.sin();
            let e = q[q.len() - 1];
            tt.add(&mut f, &[e + UP * 0.8 - d * 0.5, e + d * (0.4 * ll) + UP * 0.35, e + d * (0.75 * ll) - UP * 0.5, e + d * ll - UP * 1.2], 1.1, cfg.pick(0.5, 0.7), Shape { k: 0.4, n: 4, ..LIMB });
        }
        thorns(cfg, &mut f, &q, &|t| r0 + (1.2 - r0) * t, 3.6, &mut rng);
    }
    // the coffin
    let (ops, heart) = coffin(cfg, hh);
    f.apply_ops(&ops);
    // the stake in the heart, its head split from the hammer; out of the split grows the stem that became the tree
    let d = v(0.06, 0.16, 1.0).unit();
    let head = heart + d * 6.4;
    let r = cfg.pick(0.85, 0.95);
    f.add(Cone(heart - UP * 2.2, heart + d * 1.0, 0.5, r), 0.05);
    f.add(disc(heart + d * 0.6, head, r, 1.35 * r, 0.12), 0.05);
    f.add(disc(head - d * 0.5, head + d * 0.25, 1.6 * r, 1.75 * r, 0.2), 0.06);
    let stem = tt.add(&mut f, &[head - d * 0.6, head + v(-0.3, 0.6, 2.4), zz(-0.8, -6.6, 14.6), zz(0.2, -2.6, 13.6), zz(0.6, 2.6, 9.6)], 1.15, 3.2, Shape { k: 0.5, knots: 0.05, ..LIMB });
    thorns(cfg, &mut f, &stem, &|t| 1.15 + 2.05 * t, 4.2, &mut rng);
    // a leaf at the head of the stake: it is still green
    f.apply_ops(&crate::kits::common::leaf(cfg, head + v(1.3, -0.8, 0.7), v(0.3, -0.6, 0.8), v(0.8, -0.6, 0.2), 1.7));
    // two roots come over the sides of the coffin and drink
    for (s, ribs) in [(-1.0, -3.6), (1.0, 1.0)] {
        let p = [
            zz(4.6 * s, 3.6, 6.0),
            zz(9.4 * s, -2.6, 8.8),
            zz(8.2 * s + 0.4, -7.4, 8.0),
            zz(5.6 * s, -10.2, RIM + 1.4),
            v(heart[0] + ribs + 1.2 * s, COFFIN[1] + 0.9, hh + LIES + 2.6),
            v(heart[0] + ribs, COFFIN[1] - 0.6, hh + LIES + 0.6),
        ];
        let q = tt.add(&mut f, &p, 2.4, cfg.pick(0.62, 0.75), Shape { k: 0.7, knots: 0.05, ..LIMB });
        thorns(cfg, &mut f, &q[..q.len() - 8], &|t| 2.4 - 1.5 * t, 3.4, &mut rng);
        for i in [q.len() - 12, q.len() - 8] {
            // rootlets between the ribs
            let e = q[i] + v(1.4 * s, -1.6, 0.0);
            tt.add(&mut f, &[q[i], q[i].lerp(e, 0.6) + UP * 0.3, e.with_z(hh + LIES - 0.4)], 0.62, cfg.pick(0.36, 0.55), Shape { k: 0.3, n: 4, bark: false, ..LIMB });
        }
    }
    // boughs like arms: the right one raised to strike, the left one over the coffin
    let r1 = tt.add(&mut f, &[zz(-1.6, 3.6, 28.0), zz(-8.0, 2.0, 31.6), zz(-14.0, -1.0, 34.4), zz(-15.6, -5.6, 40.0), zz(-12.6, -9.0, 44.0)], 3.2, 1.5, Shape { k: 1.2, knots: 0.08, ..LIMB });
    let l1 = tt.add(&mut f, &[zz(1.8, 3.4, 27.0), zz(8.0, 1.6, 30.2), zz(14.4, -1.8, 29.2), zz(16.4, -7.6, 25.0), zz(13.6, -12.6, 21.0)], 3.2, 1.5, Shape { k: 1.2, knots: 0.08, ..LIMB });
    for q in [&r1, &l1] {
        let (e, d) = (q[q.len() - 1], (q[q.len() - 1] - q[q.len() - 5]).unit());
        let (u, w, _) = frame(d, UP);
        f.add(Sphere(e, 1.8), 0.6);
        for (a, ll) in [(0.4_f64, 6.0), (1.7, 6.6), (2.9, 6.0), (4.6, 4.6)] {
            let o = u * a.cos() + w * a.sin();
            tt.add(&mut f, &[e, e + d * (0.35 * ll) + o * 2.1, e + d * (0.75 * ll) + o * 2.3, e + d * ll + o * 0.8 - UP * 0.8], 1.05, cfg.pick(0.34, 0.6), Shape { k: 0.45, n: 5, ..LIMB });
        }
        thorns(cfg, &mut f, q, &|t| 3.2 - 1.7 * t, 3.2, &mut rng);
    }
    // the bare crown
    let mut tips = Vec::new();
    for (d, ll, r, z) in [
        (v(-0.4, 0.2, 1.0), 9.0, 2.2, 31.0),
        (v(0.6, 0.3, 0.9), 9.0, 2.1, 30.5),
        (v(-0.9, 0.6, 0.6), 7.6, 1.8, 30.0),
        (v(0.95, 0.5, 0.45), 7.2, 1.8, 29.5),
        (v(0.1, 1.0, 0.6), 7.6, 1.8, 30.0),
        (v(0.15, -0.35, 1.0), 8.0, 1.8, 31.0),
    ] {
        dead(cfg, &mut f, &mut tt, zz(if d[0] < 0.0 { -1.0 } else { 0.8 }, 4.4, z - 1.5), d, ll, r, &mut rng, 3, &mut tips);
    }
    let top = tips.iter().map(|t| t.0[2]).fold(f64::MIN, f64::max) - hh;
    // face: the maw, and two slanted eyes over it
    let q = f.surface_point(zz(0.4, 5.0, 19.6), v(0.0, -1.0, 0.0), 16.0).ok_or("no trunk at the maw")?;
    bark(cfg, &mut f, &tt.0, cfg.pick(0.85, 0.75), seed + 3);
    maw(cfg, &mut f, q + v(0.0, 0.3, 0.0), v(0.05, -1.0, -0.06).unit(), 3.4, 3.9, &mut rng);
    for (x, a, b) in [(-2.3, 1.45, 0.8), (2.5, 1.45, 0.8)] {
        let p = f.surface_point(zz(x, 4.2, 26.0), v(0.1 * f64::signum(x), -1.0, 0.0), 14.0).ok_or("no trunk at an eye")?;
        let m = rot(0.0, -26.0 * f64::signum(x), 0.0);
        f.add(Ellipsoid(p + v(0.0, 0.5, 0.0), v(a + 0.9, 1.3, b + 0.85), m), 0.7);
        f.sub(Ellipsoid(p - v(0.0, 0.6, 0.0), v(a, 2.4, b), m), 0.25);
    }
    // pods on the boughs: the next generation
    let mut hung: Vec<V3> = Vec::new();
    for q in [r1[r1.len() / 2], l1[l1.len() / 2], l1[l1.len() * 3 / 4]] {
        hung.push(q);
    }
    let mut out: Vec<V3> = tips.iter().filter(|t| t.2 > cfg.pick(0.5, 0.65)).map(|t| t.0).filter(|e| e[0].hypot(e[1]) < 20.5).collect();
    out.sort_by(|a, b| a[2].total_cmp(&b[2]));
    for e in out {
        if hung.len() < 7 && hung.iter().all(|&g| (e - g).len() > 7.0) {
            hung.push(e);
        }
    }
    for (i, p) in hung.into_iter().enumerate() {
        f.apply_ops(&pod(cfg, p - UP * 0.3, 1.5 + 0.2 * f64::from(i as u32 % 3)));
    }
    f.apply_ops(&sapling(cfg, zz(-17.4, -9.6, 0.4)));
    // the lid of the coffin, broken in two, against its left end
    block(&mut f, zz(16.6, -11.4, 2.7), v(3.9, 3.6, 0.72), rot(0.0, 52.0, 14.0), seed + 11);
    block(&mut f, zz(16.6, -4.2, 0.9), v(3.0, 3.4, 0.7), rot(4.0, 6.0, -28.0), seed + 12);
    // heaved soil
    let lumps = Noise3::new(1.7, seed + 8);
    let lumps = std::sync::Arc::new(lumps);
    for i in 0..14 {
        let a = 0.22 + std::f64::consts::PI * f64::from(i) / 13.5;
        let s = rng.uniform(1.4, 2.3);
        let n = lumps.clone();
        f.add(Displace(Ellipsoid(zz(0.4 + 9.0 * a.cos(), 6.0 + 8.4 * a.sin(), 0.1), v(1.2 * s, s, 0.62 * s), rot(0.0, 0.0, a.to_degrees())), move |p: V3| 0.45 * n.at(p), 0.5), 0.6);
    }
    let mut ops = bones::bone(cfg, zz(-12.0, -18.6, 0.7), zz(-7.6, -20.8, 0.7), 0.5, 0.85);
    ops.extend(skull_ops(cfg, zz(6.6, -20.6, 1.5), rot(-10.0, 12.0, 24.0), 0.95, 0.0, true).0);
    f.apply_ops(&ops);
    f.map(|p, d| {
        let r = p[0].hypot(p[1]);
        d.max(if p[2] < hh + 2.0 { (hh - 0.6 - p[2]).max(r - (r_top - 0.2)) } else { r - (r_b - 0.1) })
    });
    let base = textured_base(DIAM, Style::Earth, seed, cfg)?;
    f.fill_voids();
    figure(base.union(&f.to_solid()?), &[("head_top", top)])
}
