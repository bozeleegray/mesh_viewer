//! Librarian (#1691), Medium NPC, 25 mm base: a thin old man with one foot on the library step and an armful of books up
//! to his chin, hushing the loudest thing in the room: a chained grimoire that strains at its chain and growls back.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, UP, V3};
use crate::kits::folk::*;
use crate::noise::Noise2;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Sphere, Tube};
use crate::{union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const STEP: V3 = v(3.7, -5.0, H);

fn floor(x: f64, y: f64) -> f64 {
    // square tiles laid diagonally, a small one set in at each crossing
    let (u, w) = ((x + y) * 0.7071 / 4.6, (x - y) * 0.7071 / 4.6);
    let (fu, fw) = ((u - u.round()).abs() * 4.6, (w - w.round()).abs() * 4.6);
    let (joint, inset) = (fu.min(fw), (fu + fw) - 1.15);
    let e = if inset < 0.0 { -inset } else { joint.min(inset) };
    0.42 * ((e - 0.08) / 0.2).clamp(0.0, 1.0) + 0.04 * (3.0 * u.round() + 5.0 * w.round()).sin()
}

/// Library step of two treads with turned side boards.
fn step(cfg: &Cfg) -> Vec<Op> {
    let l = Local(STEP, rot(0.0, 0.0, 14.0), 1.0);
    let mut o = Vec::new();
    let t = cfg.pick(0.35, 0.5);
    for (y, z, d) in [(0.9, 3.5, 1.55), (-1.2, 1.75, 1.3)] {
        o.push(add(l.cuboid([0.0, y, z], [2.55, d, cfg.pick(0.36, 0.52)], 0.12), 0.03));
        if !cfg.fdm {
            for k in [-0.5, 0.0, 0.5] {
                o.push(sub(l.cone([-2.4, y + k * d, z + 0.4], [2.4, y + k * d + 0.1, z + 0.4], 0.09, 0.09), 0.03)); // grain
            }
        }
    }
    for s in [-1.0, 1.0] {
        let x = s * 2.1;
        o.push(add(l.cuboid([x, 0.95, 1.7], [t, 1.3, 1.7], 0.08), 0.03));
        o.push(add(l.cuboid([x, -1.1, 0.8], [t, 1.0, 0.85], 0.08), 0.03));
        o.push(sub(Disc(l.p(x - 1.0, 0.3, 0.0), l.p(x + 1.0, 0.3, 0.0), 0.95, 0.05), 0.05)); // arch
        o.push(sub(Disc(l.p(x + s * t, 0.95, 2.35), l.p(x + s * (t + 1.0), 0.95, 2.35), 0.42, 0.05), 0.04));
    }
    o.push(add(l.cuboid([0.0, 1.7, 2.4], [2.1, cfg.pick(0.34, 0.5), 0.9], 0.08), 0.03));
    o
}

/// The armful: books of different sizes on the left forearm.
fn armful(cfg: &Cfg, base: V3) -> Vec<Op> {
    let mut o = Vec::new();
    let mut z = 0.0;
    for (ex, ey, ez, yaw, dx) in [(2.1, 1.75, 0.62, 8.0, 0.0), (1.85, 1.6, 0.46, -9.0, 0.12), (1.95, 1.65, 0.74, 15.0, -0.05), (1.6, 1.35, 0.42, -4.0, 0.15), (1.7, 1.45, 0.58, 21.0, 0.05), (1.4, 1.2, 0.4, -12.0, 0.15)] {
        let l = Local(base + v(dx, 0.0, z + ez), rot(0.0, 0.0, yaw + 90.0), 1.0);
        o.extend(book(cfg, &l, [ey, ex, ez]));
        z += 2.0 * ez - 0.05;
    }
    o
}

/// The grimoire: lying on a fallen folio, covers thrown open like jaws, teeth along both, held by a chain.
fn grimoire(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-5.9, -4.9, 2.2), rot(0.0, 0.0, 68.0) * rot(-12.0, 0.0, 0.0), 1.0); // snaps up at him
    let mut o = Vec::new();
    for (s, tilt) in [(1.0, 27.0), (-1.0, -20.0)] {
        // cover and its half of the pages, hinged at the spine (y = +2)
        let m = rot(-tilt, 0.0, 0.0);
        let j = Local(l.p(0.0, 2.0, s * 0.2), l.r * m, 1.0);
        o.push(add(j.cuboid([0.0, -2.3, s * 0.95], [2.1, 2.45, cfg.pick(0.29, 0.46)], 0.12), 0.04));
        o.push(add(j.cuboid([0.0, -2.15, s * 0.5], [1.95, 2.25, 0.5], 0.1), 0.04));
        if !cfg.fdm {
            for z in [0.3, 0.62] {
                for x in [-1.97, 1.97] {
                    o.push(sub(j.tube(&[[x, -4.2, s * z], [x, 0.0, s * z]], &[0.05]), 0.02));
                }
                o.push(sub(j.tube(&[[-1.8, -4.42, s * z], [1.8, -4.42, s * z]], &[0.05]), 0.02));
            }
        }
        // teeth
        let n = if cfg.fdm { 4 } else { 6 };
        for x in linspace(-1.5, 1.5, n) {
            let h = if x.abs() > 1.2 { 1.25 } else { 0.8 };
            o.push(add(j.cone([x, -3.95, s * 0.2], [x, -4.0, -s * h], cfg.pick(0.36, 0.45), cfg.pick(0.25, 0.5)), 0.06));
        }
        for x in [-1.62, 1.62] {
            for y in [-2.9, -2.0] {
                o.push(add(j.cone([x, y, s * 0.2], [x, y, -s * 0.45], cfg.pick(0.36, 0.45), cfg.pick(0.26, 0.5)), 0.06));
            }
        }
        // corner irons
        for x in [-1.7, 1.7] {
            o.push(add(j.sphere([x, -4.35, s * 1.05], 0.46), 0.05));
            o.push(add(j.sphere([x, -0.6, s * 1.05], 0.46), 0.05));
        }
        if s > 0.0 {
            // brows and eyes on the upper cover
            for q in [-1.0, 1.0] {
                o.push(add(j.sphere([q * 0.85, -3.0, 1.2], 0.62), 0.06));
                if !cfg.fdm {
                    o.push(sub(j.ell([q * 0.8, -3.58, 1.4], [0.1, 0.2, 0.3]), 0.02));
                }
                o.push(add(j.tube(&[[q * 0.2, -3.6, 1.5], [q * 0.9, -3.3, 1.95], [q * 1.6, -2.7, 1.9]], &[cfg.pick(0.32, 0.5)]), 0.06));
            }
        }
    }
    o.push(add(Disc(l.p(-2.1, 2.0, 0.0), l.p(2.1, 2.0, 0.0), 0.95, 0.15), 0.08)); // spine
    for x in [-1.2, 0.0, 1.2] {
        o.push(add(hoop(l.p(x, 2.0, 0.0), l.dir(1.0, 0.0, 0.0), 0.95, cfg.pick(0.24, 0.32)), 0.05));
    }
    // ribbon marker for a tongue
    o.push(add(l.tube(&[[0.0, 0.6, -0.2], [0.0, -1.0, -0.55], [0.1, -2.2, -0.75], [0.3, -3.1, -0.7], [0.4, -3.6, -1.5]], &[cfg.pick(0.5, 0.6), cfg.pick(0.5, 0.6), cfg.pick(0.45, 0.6), cfg.pick(0.45, 0.55), cfg.pick(0.36, 0.5)]), 0.05));
    // it stands on the edge of a fallen folio
    o.extend(book(cfg, &Local(at(-6.6, -4.7, 0.75), rot(0.0, 0.0, 62.0), 1.0), [2.1, 1.7, 0.5]));
    // chain: from the spine to a ring bolt in the floor
    let (a, b) = (l.p(0.0, 2.9, 0.2), at(-9.3, 1.1, 0.5));
    let p = spline(&[a, mix(a, b, 0.5) - UP * 0.35, b], 12);
    let total: f64 = p.windows(2).map(|w| (w[1] - w[0]).len()).sum();
    let pitch = cfg.pick(1.0, 1.4);
    let n = (total / pitch).round() as usize;
    for i in 0..=n {
        let k = (i * (p.len() - 2)) / n;
        let (c, d) = (p[k], (p[k + 1] - p[k]).unit());
        let m = basis(d, if i % 2 == 0 { UP } else { d.cross(UP) });
        let (r, w) = (cfg.pick(0.29, 0.47), cfg.pick(0.4, 0.46));
        let q: Vec<V3> = round(12, 0.0).chain([0.0]).map(|a| c + m.0[1] * (w * a.sin()) + d * (cfg.pick(0.64, 0.9) * a.cos())).collect();
        o.push(add(Tube::new(&q, &[r; 13], true), 0.03));
    }
    o.push(add(hoop(b, v(1.0, 0.6, 0.0), 0.75, cfg.pick(0.32, 0.4)), 0.05));
    o.push(add(Disc(at(-9.3, 1.1, -0.2), at(-9.3, 1.1, 0.6), 1.05, 0.12), 0.05));
    o
}

/// Leaning pile of folios behind him, with a candle that has run over the top one.
fn pile(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let mut c = at(5.4, 5.4, 0.25);
    for (ex, ey, ez, yaw, dx, dy) in [(2.7, 2.2, 0.8, 20.0, 0.0, 0.0), (2.5, 2.0, 0.62, 5.0, 0.15, -0.1), (2.55, 2.1, 0.9, 32.0, 0.25, 0.1), (2.2, 1.8, 0.55, 12.0, 0.3, -0.1), (2.3, 1.8, 0.75, 44.0, 0.2, 0.1)] {
        c += v(dx, dy, ez);
        let l = Local(c, rot(0.0, 0.0, yaw + 90.0) * rot(3.0, 0.0, 0.0), 1.0);
        o.extend(book(cfg, &l, [ey, ex, ez]));
        c += UP * (ez - 0.06);
    }
    o.push(add(Disc(c - UP * 0.2, c + UP * 0.3, 1.25, 0.12), 0.05));
    o.push(add(Disc(c, c + UP * 2.2, 0.68, 0.15), 0.12));
    for (a, h) in [(0.3f64, 1.4), (1.7, 0.7), (3.0, 1.1), (4.4, 1.7), (5.4, 0.5)] {
        let d = v(a.cos(), a.sin(), 0.0) * 0.66;
        o.push(add(Cone(c + d + UP * 2.0, c + d * 1.1 + UP * h, cfg.r_feature(0.24), cfg.pick(0.32, 0.5)), 0.08));
    }
    o.push(add(union![0.2; Sphere(c + UP * 2.75, cfg.pick(0.42, 0.52)), Cone(c + UP * 2.2, c + UP * 3.9, cfg.pick(0.38, 0.5), cfg.pick(0.26, 0.5))], 0.05));
    // a sheet that slid off and lies on the floor
    let l = Local(at(7.9, 0.6, 0.55), rot(0.0, 0.0, 28.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.0], [1.4, 1.9, cfg.pick(0.32, 0.5)], 0.05), 0.03));
    o.push(add(l.cone([-1.4, -1.8, 0.2], [1.4, -1.8, 0.2], 0.4, 0.4), 0.05));
    if !cfg.fdm {
        for y in [-0.9, -0.4, 0.1, 0.6, 1.1] {
            o.push(sub(l.cone([-1.0, y, 0.24], [if y > 1.0 { 0.2 } else { 1.0 }, y, 0.24], 0.1, 0.1), 0.02));
        }
    }
    o
}

fn man(cfg: &Cfg) -> Vec<Op> {
    let b = Local(at(-0.6, 2.2, 0.0), rot(0.0, 0.0, -4.0), 1.0);
    let mut o = Vec::new();
    // raised left leg on the step, the other under the gown
    let foot = STEP + v(-0.9, 0.4, 5.0);
    let (knee, ankle) = two_bone(b.p(1.3, 0.0, 9.6), foot, 5.2, 4.9, v(0.25, -1.0, 0.3));
    o.extend(shoe(ankle, v(0.15, -1.0, 0.0), 0.95));
    o.push(add(Cone(knee, ankle, 0.95, 0.72), 0.1));
    o.extend(shoe(b.p(-1.7, -1.7, 1.45), b.dir(-0.35, -1.0, 0.0), 1.0));
    // gown
    let folds = |a: f64, z: f64| {
        let t = ((11.5 - z) / 8.0).clamp(0.0, 1.0);
        t * (0.3 * (8.0 * a + 0.9 * (2.0 * a).sin()).cos() + 0.14 * (5.0 * a + 1.0).cos())
    };
    let rows = vec![[0.75, 3.75, 3.6, 0.0, 0.35], [4.0, 3.2, 3.0, 0.0, 0.3], [8.0, 2.55, 2.25, 0.0, 0.2], [10.6, 2.15, 1.75, 0.0, 0.1], [13.4, 2.45, 1.8, 0.0, 0.1], [15.6, 2.7, 1.7, 0.0, 0.25], [16.9, 1.9, 1.35, 0.0, 0.3], [17.7, 1.1, 1.05, 0.0, 0.2]];
    let gown = Gown { rows: rows.clone(), folds, frame: b };
    let hem = gown.band(-180.0, 180.0, 1.05, 0.0, cfg.pick(0.34, 0.48));
    let trims: Vec<Tube> = [-1.0, 1.0].map(|s| curve(&gown.line(&[(s * 24.0, 1.2), (s * 22.0, 5.0), (s * 20.0, 9.0), (s * 22.0, 12.0), (s * 38.0, 15.0), (s * 62.0, 16.8)], 0.12), &[cfg.pick(0.42, 0.52)])).into();
    let belt = gown.band(-180.0, 180.0, 10.7, 0.12, cfg.pick(0.36, 0.5));
    let hang = gown.on(-32.0, 10.6, 0.45).0;
    let keys = gown.on(-52.0, 10.2, 0.5).0;
    let buttons: Vec<V3> = [11.8, 12.9, 14.0, 15.1].map(|z| gown.on(-2.0, z, 0.08).0).into();
    o.push(add(gown, 0.12));
    o.push(add(hem, 0.12));
    for t in trims {
        o.push(add(t, 0.1));
    }
    // the cloth over the raised thigh, falling from the knee
    let hip = b.p(1.0, 0.2, 10.0);
    o.push(add(union![0.5; Cone(hip, knee + UP * 0.1, 1.75, 1.3), Cone(knee, mix(knee, ankle, 0.55) + v(0.0, 0.5, 0.0), 1.3, 1.55), Cone(mix(hip, knee, 0.45), b.p(1.5, -1.0, 2.6), 1.5, 1.7)], 0.7));
    for (i, x) in [-1.0, -0.35, 0.35, 1.0].into_iter().enumerate() {
        // folds that hang from the knee
        let a = knee + v(x * 0.8, -0.95 + 0.3 * f64::abs(x), 0.2);
        let e = mix(knee, ankle, 0.62) + v(x * 1.4, -0.85 + 0.8 * f64::abs(x), -0.1 - 0.25 * (i % 2) as f64);
        o.push(add(curve(&[a, mix(a, e, 0.5) - v(0.0, 0.15, 0.0), e], &[0.3, 0.42, 0.48]), 0.25));
    }
    o.push(add(belt, 0.08));
    for p in buttons {
        o.push(add(Sphere(p, cfg.pick(0.3, 0.4)), 0.05));
    }
    for (x, z) in [(-0.35, -4.6), (0.45, -3.8)] {
        o.push(add(curve(&[hang, hang + v(x * 0.5, -0.25, z * 0.5), hang + v(x, -0.45, z)], &[cfg.pick(0.36, 0.5)]), 0.08)); // cord ends
        o.push(add(Cone(hang + v(x, -0.45, z), hang + v(x, -0.5, z - 0.9), 0.4, 0.55), 0.06));
    }
    // ring of keys
    let r = cfg.pick(0.3, 0.48);
    let n = v(-0.8, -0.6, 0.0);
    o.push(add(hoop(keys - UP * 0.7, n, 0.8, r), 0.05));
    let t = n.unit().cross(UP);
    for (x, len) in [(-0.6, 2.3), (0.5, 2.8)] {
        let (p, q) = (keys - UP * 1.4 + t * x * 0.7, keys - UP * (1.4 + len) + t * x * 1.5);
        o.push(add(Cone(p, q, r, r), 0.05));
        o.push(add(Cuboid(q + UP * 0.3 + t * 0.45, v(0.5, cfg.pick(0.3, 0.48), 0.45), 0.06, basis(UP, n)), 0.04));
    }

    // left arm: a shelf for the books
    let shelf = b.p(1.9, -3.7, 11.5);
    let books = armful(cfg, shelf);
    o.extend(books);
    let sh = b.p(2.5, 0.35, 15.8);
    let hand = shelf + v(-0.1, -1.2, -0.45);
    let elbow = b.p(4.3, -0.5, 11.9);
    o.push(add(union![0.5; Sphere(sh, 1.35), Cone(sh, elbow, 1.2, 1.25), Cone(elbow, mix(elbow, hand, 0.6), 1.2, 1.35)], 0.35));
    o.push(add(curve(&[mix(elbow, hand, 0.55) + v(0.1, 0.1, -0.6), mix(elbow, hand, 0.35) - UP * 2.2, elbow - UP * 1.6], &[0.95, 0.75, 0.7]), 0.5)); // sleeve hanging open
    let w = mix(elbow, hand, 0.75);
    let d = (hand - elbow).unit();
    o.push(add(hoop(mix(elbow, hand, 0.62), d, 1.05, cfg.pick(0.36, 0.45)), 0.08));
    o.push(add(Cone(mix(elbow, hand, 0.5), w, 0.72, 0.62), 0.05));
    o.push(add(Ellipsoid(hand, v(0.95, 1.1, 0.42), rot(0.0, 0.0, 40.0)), 0.2));
    for i in 0..(if cfg.fdm { 3 } else { 4 }) {
        // fingers come up round the front of the lowest book
        let x = -1.0 + cfg.pick(0.62, 0.95) * i as f64;
        let k = shelf + v(x, -1.0, -0.35);
        o.push(add(curve(&[hand + v(x * 0.4, 0.0, 0.0), k + v(0.0, -0.8, 0.0), k + v(0.0, -1.1, 0.75), k + v(0.05, -1.0, 1.25)], &[cfg.pick(0.32, 0.5)]), 0.05));
    }

    // head: chin just over the top book, turned toward the grimoire, eyes down
    let l = Local(b.p(-0.55, -1.05, 20.0), rot(17.0, -5.0, -24.0), 1.0);
    o.push(add(Cone(b.p(0.0, 0.2, 16.8), l.p(0.0, 0.5, -1.2), 1.0, 0.95), 0.3));
    o.push(add(hoop(b.p(-0.05, 0.05, 17.5), v(-0.1, -0.35, 1.0), 1.15, cfg.pick(0.36, 0.48)), 0.12)); // collar
    o.extend(face(cfg, &l, Mouth::Purse, (0.0, -0.12), (1.15, 0.42), 1.0));
    for s in [-1.0, 1.0] {
        // spectacles low on the nose
        let c = [s * 0.82, -2.42, -0.12];
        o.push(add(hoop(l.p(c[0], c[1], c[2]), l.dir(s * 0.12, -1.0, 0.1), cfg.pick(0.6, 0.64), cfg.pick(0.27, 0.45)), 0.03));
        o.push(add(l.tube(&[[s * 1.4, -2.3, -0.05], [s * 1.95, -1.3, 0.1], [s * 2.02, 0.1, 0.35]], &[cfg.pick(0.28, 0.46)]), 0.05));
        o.extend(lock(cfg, &l, &[[s * 0.25, -2.1, 0.62], [s * 0.8, -2.3, 0.95], [s * 1.3, -1.85, 0.9], [s * 1.65, -1.5, 1.0]], [0.0, 0.0, 1.0], 0.15, 2, (0.25, 0.18), 0.07));
        // wild fringe over the ears
        for (i, a) in linspace(62.0, 172.0, if cfg.fdm { 5 } else { 10 }).enumerate() {
            let a: f64 = a;
            let (sn, cs) = a.to_radians().sin_cos();
            let q = |r: f64, z: f64| [s * sn * r, 0.1 - cs * r * 1.05, z];
            let j = 0.25 * ((i * 7) % 3) as f64;
            o.push(add(l.tube(&[q(1.75, 1.0), q(2.1, 0.45), q(2.35, -0.45 - j), q(2.75 + 0.3 * j, -1.05 - j)], &[cfg.pick(0.4, 0.55), cfg.pick(0.42, 0.55), cfg.pick(0.38, 0.54), cfg.pick(0.3, 0.52)]), 0.08));
        }
        if !cfg.fdm {
            o.push(sub(l.tube(&[[s * 0.1, -1.7, 1.35], [s * 0.6, -1.62, 1.42], [s * 1.1, -1.35, 1.35]], &[0.08]), 0.05)); // furrowed brow
        }
    }
    o.push(add(l.tube(&[[-0.3, -2.62, 0.0], [0.0, -2.62, 0.12], [0.3, -2.62, 0.0]], &[cfg.pick(0.27, 0.45)]), 0.04));
    for x in [-0.5, 0.05, 0.55] {
        // three hairs left on top
        o.push(add(l.tube(&[[x, -0.9, 2.2], [x + 0.1, 0.1, 2.42], [x * 1.3, 1.2, 2.05]], &[cfg.pick(0.3, 0.46)]), 0.08));
    }
    // quill behind the right ear
    let (a, e) = (l.p(-2.1, -1.5, 0.25), l.p(-2.9, 2.6, 2.9));
    let qd = (e - a).unit();
    o.push(add(Cone(a, e, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05));
    let qm = basis(qd, l.dir(-1.0, 0.0, 0.0));
    o.push(add(Ellipsoid(mix(a, e, 0.68), v(0.95, cfg.pick(0.42, 0.56), 1.75), qm), 0.06));
    if !cfg.fdm {
        for t in [0.45, 0.57, 0.69, 0.81] {
            for s in [-1.0, 1.0] {
                for f in [-0.38, 0.38] {
                    let c = mix(a, e, t) + qm.0[1] * f;
                    o.push(sub(Cone(c + qm.0[0] * (0.2 * s), c + qm.0[0] * (0.95 * s) + qd * 0.55, 0.07, 0.07), 0.03));
                }
            }
        }
    }

    // right arm: the forefinger at his lips
    let lips = l.p(-0.1, -2.72, -1.3);
    let up = l.dir(0.1, -0.12, 1.0);
    let palm = lips - up * 1.75 + l.dir(-0.45, -0.35, 0.0) * 0.45;
    let sh = b.p(-2.5, 0.35, 15.8);
    let back = l.dir(-0.8, -0.35, -0.6);
    let wrist = palm + back * 1.35;
    let (elbow, wrist) = two_bone(sh, wrist, 4.3, 4.2, v(-0.9, -0.35, -1.0));
    let d = (wrist - elbow).unit();
    o.push(add(union![0.5; Sphere(sh, 1.35), Cone(sh, elbow, 1.2, 1.15), Cone(elbow, mix(elbow, wrist, 0.7), 1.1, 1.3)], 0.35));
    o.push(add(curve(&[mix(elbow, wrist, 0.68) - UP * 0.5, mix(elbow, wrist, 0.45) - UP * 2.0, elbow - UP * 1.2], &[0.95, 0.7, 0.7]), 0.5));
    o.push(add(hoop(mix(elbow, wrist, 0.72), d, 1.02, cfg.pick(0.36, 0.45)), 0.08));
    o.push(add(Cone(mix(elbow, wrist, 0.6), palm + back * 0.5, 0.7, 0.55), 0.06));
    let m = basis(up, l.dir(0.0, -1.0, 0.0));
    o.push(add(Ellipsoid(palm, v(0.85, 0.5, 0.85), m), 0.15));
    let f = cfg.pick(0.3, 0.5);
    o.push(add(curve(&[palm + up * 0.5, lips - up * 0.4, lips + up * 0.95], &[f * 1.1, f, f]), 0.05));
    for i in 0..(if cfg.fdm { 2 } else { 3 }) {
        // the other fingers folded into the palm
        let c = palm + m.0[0] * (0.62 * (i as f64 + 0.9) * cfg.pick(0.75, 1.1) * -1.0) + up * (0.45 - 0.2 * i as f64);
        o.push(add(curve(&[c, c + m.0[1] * 0.75 + up * 0.25, c + m.0[1] * 0.85 - up * 0.45], &[f]), 0.05));
    }
    o.push(add(curve(&[palm - up * 0.4 + m.0[0] * 0.6, palm + m.0[1] * 0.75 + m.0[0] * 0.2, palm + m.0[1] * 0.85 - m.0[0] * 0.5 + up * 0.05], &[f]), 0.05));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let wear = Noise2::new(2.2, 1691);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| 0.1 + floor(x, y) + 0.05 * wear.at(x, y))];
    ops.extend(step(cfg));
    ops.extend(pile(cfg));
    ops.extend(grimoire(cfg));
    ops.extend(man(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}
