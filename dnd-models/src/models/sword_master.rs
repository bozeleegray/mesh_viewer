//! Sword Master (#1811), Medium NPC, 25 mm base: he blows on his soup, eyes shut, and with the other hand stops the sneak
//! attack of his smallest pupil with the soup ladle. The wooden sword cracks on it. A tub behind them holds the swords of
//! the pupils who tried before.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::person::open_hand;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Sphere, Tube};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;

fn master() -> Local {
    Local(at(3.5, 0.7, 0.0), rot(0.0, 0.0, -8.0), 1.0)
}
/// Trunk of the master from the pelvis up.
fn trunk() -> Local {
    let b = master();
    Local(b.p(0.0, 0.0, 12.9), b.r * rot(4.0, 0.0, 0.0), 1.04)
}
/// His head, bowed over the bowl.
fn head_frame() -> Local {
    let t = trunk();
    Local(t.p(0.0, -0.75, 11.6), t.r * rot(9.0, 3.0, 17.0), 1.02)
}

/// The pupil, in mid-lunge from behind the master's right side.
fn pupil() -> Local {
    Local(at(-7.4, 2.0, 0.0), rot(0.0, 0.0, 50.0), 1.0)
}
/// Scale of the pupil's body.
const BOY: f64 = 0.72;
fn boy_trunk() -> Local {
    let b = pupil();
    Local(b.p(0.0, 0.0, 7.3), b.r * rot(20.0, 0.0, 0.0), BOY)
}
fn boy_head() -> Local {
    let t = boy_trunk();
    Local(t.p(0.0, -0.1, 12.3), pupil().r * rot(-9.0, -6.0, -20.0), 0.9)
}

/// The master's hand on the ladle, and the direction from it to the cup.
fn ladle() -> (V3, V3) {
    (at(0.7, -4.7, 15.7), v(-0.7, -0.04, 0.71).unit())
}
fn haft(cfg: &Cfg) -> f64 {
    cfg.pick(0.42, 0.58)
}
fn blade(cfg: &Cfg) -> f64 {
    cfg.pick(0.5, 0.64)
}
/// The pupil's upper hand on the wooden sword, and the direction to its point; the sword lies on the ladle.
fn sword(cfg: &Cfg) -> (V3, V3) {
    let (q, d) = ladle();
    let c = q + d * 3.3;
    let p = at(-2.9, -2.1, 12.0);
    let n = (c - p).unit().cross(d).unit();
    let n = if n[2] > 0.0 { n } else { n * -1.0 };
    (p, (c + n * ((haft(cfg) + blade(cfg)) * 0.85) - p).unit())
}

/// Elbow, wrist and outward direction of the hand for an arm that holds a haft at c with the thumb toward `up`; `s` is 1 for
/// the left arm. The hand is part of the result.
fn hold(cfg: &Cfg, sh: V3, c: V3, up: V3, rh: f64, s: f64, k: f64, pole: V3) -> Vec<Op> {
    let axis = up * s;
    let mut f = (c - sh).unit();
    let (mut e, mut w, mut out) = (c, c, c);
    for _ in 0..5 {
        f = f.perp(axis).unit();
        out = axis.cross(f);
        (e, w) = two_bone(sh, c - f * (1.15 * k) + out * (rh + 0.25 * k), 4.7 * k, 4.3 * k, pole);
        f = (w - e).unit();
    }
    let mut o = sleeved(cfg, sh, e, w, k);
    o.push(add(Cone(w, c + out * (rh + 0.4 * k), 0.6 * k, 0.55 * k), 0.15));
    o.extend(grip(cfg, c, axis, out, rh, k, s));
    o
}

/// Practice jacket: crossed collars, a sash, the cord that ties the sleeves back.
fn jacket(cfg: &Cfg, t: Local, neck: V3) -> Vec<Op> {
    let k = t.s;
    let g = Gown {
        rows: vec![[0.2, 2.75, 2.35, 0.0, 0.1], [2.2, 2.55, 2.15, 0.0, 0.0], [4.4, 2.75, 2.1, 0.0, 0.0], [6.6, 3.05, 2.1, 0.0, 0.0], [8.3, 2.7, 1.8, 0.0, 0.15], [9.3, 1.55, 1.25, 0.0, 0.2]],
        folds: |a: f64, z: f64| 0.05 * (5.0 * a + 0.8 * z).cos() * ((z - 3.0) / 2.0).clamp(0.0, 1.0) * ((8.5 - z) / 2.0).clamp(0.0, 1.0),
        frame: t,
    };
    let mut o = vec![add(Cone(t.p(0.0, 0.2, 8.0), neck, 1.2 * k, 1.02 * k), 0.3 * k), add(t.cone([-2.45, 0.1, 7.9], [2.45, 0.1, 7.9], 1.3, 1.3), 0.5 * k)];
    let mut trim = vec![sub(curve(&g.line(&[(0.0, 9.2), (0.0, 7.8), (-2.0, 6.4)], 0.25 * k), &[0.75 * k, 0.55 * k, 0.2]), 0.12)];
    let w = cfg.pick(0.4, 0.52) * k.max(0.85);
    for line in [[(-150.0, 9.35), (-62.0, 9.2), (-27.0, 7.6), (-6.0, 6.2), (10.0, 5.0)].as_slice(), [(150.0, 9.35), (62.0, 9.2), (27.0, 7.6), (0.0, 5.4), (-32.0, 3.4)].as_slice()] {
        trim.push(add(curve(&g.line(line, 0.12), &[w]), 0.05));
        let side = 13.0 * line[0].0.signum();
        let outer: Vec<(f64, f64)> = line.iter().map(|&(a, z)| (a + if z < 9.0 { side } else { 0.0 }, z - 0.25)).collect();
        trim.push(add(curve(&g.line(&outer, 0.08), &[w * 0.95]), 0.08));
    }
    for (a0, a1, z1) in [(-55.0, -38.0, 6.6), (-82.0, -70.0, 5.2), (48.0, 40.0, 6.4), (75.0, 66.0, 5.3), (128.0, 142.0, 5.6), (-128.0, -142.0, 5.6), (160.0, 168.0, 6.2), (-163.0, -170.0, 6.0)] {
        trim.push(sub(curve(&g.line(&[(a0, 3.1), (a0 * 0.4 + a1 * 0.6, 4.5), (a1, z1)], 0.06), &[cfg.pick(0.25, 0.32) * k, 0.2 * k, 0.1]), 0.2 * k));
    }
    for z in [1.35, 2.05, 2.75] {
        trim.push(add(g.band(0.0, 360.0, z, 0.08, 0.46 * k), 0.05));
    }
    for s in [-1.0, 1.0] {
        trim.push(add(curve(&g.line(&[(s * 40.0, 9.0), (s * 47.0, 7.6), (s * 62.0, 6.2), (s * 90.0, 5.4), (s * 130.0, 5.9), (180.0, 7.1), (180.0 + s * 38.0, 8.6), (180.0 + s * 55.0, 9.2)], 0.2 * k), &[cfg.pick(0.29, 0.44)]), 0.05));
    }
    // bow of the cord on the back
    let q = |x: f64, y: f64, z: f64| t.p(x, 2.35 + y, 7.0 + z);
    for s in [-1.0, 1.0] {
        let r = cfg.pick(0.28, 0.46);
        trim.push(add(curve(&[q(0.0, 0.0, 0.0), q(s * 1.0, 0.35, 0.65), q(s * 1.6, 0.2, 0.0), q(s * 0.8, 0.1, -0.35), q(0.0, 0.0, 0.0)], &[r]), 0.06));
        trim.push(add(curve(&[q(0.0, 0.0, 0.0), q(s * 0.45, 0.3, -1.0), q(s * 0.75, 0.1, -2.1)], &[r]), 0.08));
    }
    trim.push(add(Sphere(q(0.0, 0.15, 0.0), 0.5 * k.max(0.9)), 0.06));
    o.push(add(g, 0.25 * k));
    o.extend(trim);
    o
}

/// Wide pleated trousers of the master, his sandals, the wooden sword in his sash.
fn stand(cfg: &Cfg) -> Vec<Op> {
    let b = master();
    let pleats = cfg.pick(16.0, 11.0);
    let depth = cfg.pick(0.24, 0.3);
    let g = Gown {
        rows: vec![[0.75, 4.35, 3.3, 0.0, 0.0], [3.5, 4.05, 3.05, 0.0, 0.0], [7.5, 3.5, 2.75, 0.0, 0.0], [11.0, 3.05, 2.45, 0.0, 0.05], [14.0, 2.7, 2.25, 0.0, 0.1]],
        folds: move |a: f64, z: f64| {
            // sharp ridges, softer toward the sash
            let w = (pleats * a + 0.25 * (z * 0.5).sin()).cos();
            depth * (w.abs().powf(0.7) * w.signum()) * ((14.5 - z) / 8.0).clamp(0.25, 1.0)
        },
        frame: b,
    };
    let mut o = Vec::new();
    let mut trim = Vec::new();
    // the two legs part in front and behind
    for (a, z1) in [(0.0, 8.5), (180.0, 7.0)] {
        trim.push(sub(curve(&g.line(&[(a, 1.55), (a, 3.4), (a, z1)], 0.15), &[cfg.pick(0.75, 0.85), 0.55, 0.15]), 0.25));
    }
    trim.push(add(g.band(0.0, 360.0, 0.95, -0.12, cfg.pick(0.3, 0.45)), 0.12));
    // tapes that tie the trousers, ends hanging from a knot in front
    let k = g.on(30.0, 13.5, 0.5).0;
    trim.push(add(Ellipsoid(k, v(0.75, 0.55, 0.6), b.r), 0.08));
    for (x, z) in [(-0.75, -4.6), (0.45, -3.8)] {
        let p = |t: f64| g.on(30.0 + 14.0 * x * t, 13.5 + z * t, 0.25).0;
        trim.push(add(curve(&[k, p(0.4), p(1.0)], &[cfg.pick(0.36, 0.52)]), 0.06));
    }
    for s in [-1.0, 1.0] {
        let p = |a: f64, z: f64, out: f64| g.on(30.0 + s * a, 13.5 + z, out).0;
        trim.push(add(curve(&[k, p(17.0, 0.55, 0.75), p(30.0, 0.1, 0.5), p(18.0, -0.55, 0.5), k], &[cfg.pick(0.32, 0.5)]), 0.06));
    }
    // body under the hem: the cloth stands on it
    for s in [-1.0, 1.0] {
        o.push(add(b.cone([s * 2.0, 0.0, 0.0], [s * 1.9, 0.0, 3.0], 1.5, 1.7), 0.3));
        let fwd = b.r * rot(0.0, 0.0, s * 14.0) * v(0.0, -1.0, 0.0);
        let a = b.p(s * 1.95, -2.0, 1.22);
        o.extend(shoe(a, fwd, 0.98));
        // straps of the sandal
        let x = fwd.cross(UP);
        let toe = a + fwd * 1.85 + UP * 0.12;
        for w in [-1.0, 1.0] {
            o.push(add(curve(&[toe, a + fwd * 1.15 + x * (w * 0.68) - UP * 0.05, a + fwd * 0.45 + x * (w * 0.92) - UP * 0.55], &[cfg.pick(0.23, 0.36)]), 0.05));
        }
    }
    o.push(add(g, 0.1));
    o.extend(trim);
    o
}

/// Wooden sword from the end of the grip along a slight curve; `to` is the direction in which it bends.
fn bokken(cfg: &Cfg, a: V3, d: V3, to: V3, len: f64, r: f64) -> Vec<Op> {
    let p = |u: f64| a + d * (len * u) + to * (0.045 * len * (2.0 * u - 1.0).powi(2));
    let line: Vec<V3> = linspace(0.0, 1.0, 9).map(p).collect();
    let end = (p(1.0) - p(0.9)).unit();
    vec![
        add(curve(&line, &[r * 1.05, r, r * 0.97, r * 0.93]), 0.05),
        // the point is cut at a slant
        sub(Cuboid(p(1.0) + end * (r + 0.55) - to * (r * 0.2), v(2.0, 2.0, 0.8), 0.05, basis((end - to * 0.75).unit(), to)), 0.04),
        add(hoop(p(0.27), d, r, cfg.pick(0.27, 0.36)), 0.05),
    ]
}

/// Broken sword: from the grip a to the break b, long splinters there.
fn snapped(cfg: &Cfg, a: V3, b: V3, r: f64, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let d = (b - a).unit();
    let m = basis(d, v(0.1, 0.2, 1.0));
    let mut o = vec![add(Cone(a, b, r, r), 0.08)];
    let n = if cfg.fdm { 2 } else { 4 };
    for x in round(n, rng.uniform(0.0, 3.0)) {
        let q = b - d * 0.2 + (m.0[0] * x.cos() + m.0[1] * x.sin()) * (r * 0.35);
        o.push(add(Cone(q, q + d * rng.uniform(0.7, 1.7) + (q - b) * 0.2, cfg.pick(0.32, 0.52), cfg.pick(0.27, 0.48)), 0.06));
    }
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let mut o = jacket(cfg, t, l.p(0.0, 0.35, -1.0));
    // the sword he does not need
    let (a, e) = (t.p(2.75, -4.4, 3.6), t.p(3.5, 7.4, -0.4));
    o.extend(bokken(cfg, a, (e - a).unit(), t.dir(0.0, 0.3, 1.0), (e - a).len(), cfg.pick(0.52, 0.66)));

    // right arm: the ladle
    let (q, d) = ladle();
    let r = haft(cfg);
    o.extend(hold(cfg, t.p(-3.0, 0.1, 7.8), q, d, r, -1.0, 1.0, v(-0.45, 0.35, -1.0)));
    o.push(add(Cone(q - d * 2.3, q + d * 7.2, r, r * 0.95), 0.03));
    o.push(add(Sphere(q - d * 2.3, r * 1.35), 0.06));
    // cup, open side up and a little toward the viewer, a drip on its lip
    let n = v(0.3, -0.42, 0.85).unit();
    let c = q + d * 8.4;
    o.push(add(Ellipsoid(c, v(1.8, 1.8, 1.7), basis(n, d)), 0.12));
    o.push(sub(Disc(c + n * 0.35, c + n * 3.0, 2.6, 0.05), 0.03));
    o.push(sub(Ellipsoid(c + n * 0.35, v(cfg.pick(1.12, 0.85), cfg.pick(1.12, 0.85), cfg.pick(1.05, 0.75)), basis(n, d)), 0.08));
    o.push(add(hoop(c + n * 0.3, n, 1.5, cfg.pick(0.27, 0.36)), 0.06));

    // left arm: the bowl of soup, not a drop spilled
    let c = bowl();
    let sh = t.p(3.0, 0.1, 7.8);
    let hand = c + v(0.35, 0.35, -1.55);
    let fwd = master().dir(-0.62, -0.75, 0.05);
    let w = hand - fwd * 1.35 - UP * 0.15;
    let (e, w) = two_bone(sh, w, 4.7, 4.3, v(0.8, 0.5, -1.0));
    o.extend(sleeved(cfg, sh, e, w, 1.0));
    o.push(add(Cone(w, hand - fwd * 0.3, 0.6, 0.5), 0.15));
    o.extend(open_hand(cfg, hand, fwd, UP, 1.05, 0.45, 0.4, true));
    o.push(add(Disc(c - UP * 1.45, c - UP * 0.8, 0.85, 0.12), 0.05));
    o.push(add(Clip(Ellipsoid(c + UP * 0.45, v(2.0, 2.0, 1.75), M3::ID), Disc(c - UP * 3.0, c + UP * 0.6, 4.0, 0.05), 0.1), 0.05));
    o.push(sub(Disc(c + UP * 0.22, c + UP * 2.0, cfg.pick(1.38, 1.08), 0.08), 0.04));
    o.push(add(hoop(c + UP * 0.56, UP, cfg.pick(1.72, 1.6), cfg.pick(0.32, 0.46)), 0.05));
    // dumplings
    for (x, y) in [(-0.55, 0.3), (0.5, 0.45), (0.05, -0.6)] {
        o.push(add(Ellipsoid(c + v(x, y, 0.2), v(0.58, 0.58, 0.45), M3::ID), 0.05));
    }
    o
}

/// Middle of the soup bowl, in front of the pursed lips.
fn bowl() -> V3 {
    let l = head_frame();
    let q = l.p(0.0, -4.7, -1.4);
    v(q[0], q[1], q[2] - 1.9)
}

/// Hair drawn back in strands from the hairline to a knot. `bald`: none over the forehead and the crown.
fn drawn_back(cfg: &Cfg, l: &Local, knot: [f64; 3], bald: bool) -> Vec<Op> {
    let mut o = Vec::new();
    let n = if cfg.fdm { 13 } else { 21 };
    for i in 0..n {
        let a = TAU * (i as f64 + 0.5) / n as f64;
        let (s, c) = a.sin_cos();
        if bald && c > 0.25 {
            continue;
        }
        let z = -0.75 + 2.05 * (0.5 + 0.5 * c).powf(1.5);
        let k = (1.0 - ((z - 0.35) / 2.1).powi(2)).max(0.1).sqrt();
        let h = [1.95 * s * k, (0.15 - 2.0 * c) * k, z];
        let mid: Vec<[f64; 3]> = [0.35, 0.7].iter().map(|&t: &f64| {
            let q = v(h[0] + (knot[0] - h[0]) * t, h[1] + (knot[1] - 0.2 - h[1]) * t - 0.15, h[2] + (knot[2] - h[2]) * t - 0.35).unit() * 2.18;
            [q[0], q[1] + 0.12, q[2] + 0.3]
        }).collect();
        let w = cfg.pick(0.34, 0.5);
        o.push(add(l.tube(&[h, mid[0], mid[1], [knot[0], knot[1], knot[2] - 0.2]], &[w * 0.85, w, w, w]), cfg.pick(0.05, 0.12)));
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Purse, (0.0, 0.0), (0.4, 0.42), 0.7);
    for s in [-1.0, 1.0] {
        // shut eye, crow's feet
        o.push(add(l.ell([s * 0.76, -1.8, 0.04], [0.6, 0.42, 0.48]), 0.1));
        o.push(sub(l.tube(&[[s * 0.28, -2.3, 0.0], [s * 0.76, -2.32, -0.2], [s * 1.3, -1.95, 0.0]], &[cfg.pick(0.13, 0.18)]), 0.05));
        if !cfg.fdm {
            for z in [0.25, -0.1, -0.42] {
                o.push(sub(l.cone([s * 1.42, -1.72, z * 0.5], [s * 1.78, -1.15, z], 0.08, 0.06), 0.04));
            }
        }
        // bushy brow, raised, its hairs hanging over the temple
        for (j, h) in (if cfg.fdm { vec![0.0] } else { vec![0.0, 0.26, -0.22] }).into_iter().enumerate() {
            let j = j as f64;
            o.push(add(l.tube(&[[s * 0.42, -2.1, 1.02 + h * 0.6], [s * 0.95, -2.12, 1.16 + h * 0.8], [s * 1.55, -1.8, 0.8 + h], [s * (1.98 + 0.08 * j), -1.55, -0.05 + h * 1.4]], &[cfg.pick(0.24, 0.42), cfg.pick(0.29, 0.5), cfg.pick(0.29, 0.5), cfg.pick(0.27, 0.48)]), 0.05));
        }
        // moustache: from under the nose past the corners of the mouth
        let p = [[s * cfg.pick(0.25, 0.42), -2.32, -0.88], [s * 0.85, -2.2, -1.15], [s * 1.2, -1.95, -2.1], [s * 1.25, -2.0, -3.6]];
        if cfg.fdm {
            o.push(add(l.tube(&p, &[0.4, 0.46, 0.48, 0.46]), 0.06));
        } else {
            o.extend(lock(cfg, &l, &p, [0.5, 0.0, 0.5], 0.3, 3, (0.27, 0.2), 0.05));
        }
        // whiskers down the jaw
        o.extend(lock(cfg, &l, &[[s * 1.78, -0.35, -0.75], [s * 1.6, -0.75, -1.7], [s * 1.1, -1.35, -2.8], [s * 0.75, -1.7, -4.0]], [0.3, -0.8, 0.0], 0.42, 3, (0.36, 0.25), 0.08));
    }
    // wrinkles of the forehead
    for z in if cfg.fdm { vec![] } else { vec![1.42, 1.78] } {
        o.push(sub(l.tube(&[[-0.8, -1.62 + 0.18 * (z - 1.4), z], [0.0, -1.86 + 0.6 * (1.42 - z), z + 0.08], [0.8, -1.62 + 0.18 * (z - 1.4), z]], &[0.09]), 0.05));
    }
    // beard, down to the sash and swept to his right
    o.push(add(l.tube(&[[0.0, -1.2, -2.2], [-0.1, -1.55, -3.6], [-0.3, -1.45, -5.2], [-0.8, -1.2, -7.2]], &[0.85, 1.0, 0.85, 0.5]), 0.2));
    for (x, y, e, z) in [(-0.62, -1.5, -1.5, -8.0), (0.0, -1.75, -0.95, -9.4), (0.62, -1.5, -0.3, -7.6)] {
        o.extend(lock(cfg, &l, &[[x, y, -1.95], [x * 1.25, y - 0.35, -3.6], [x * 0.9 - 0.3, y - 0.1, -5.6], [e, y + 0.45, z]], [1.0, 0.0, 0.0], 0.62, 4, (0.42, 0.27), 0.08));
    }
    // white hair at the sides, a thin knot
    let knot = [0.0, 1.9, 1.55];
    o.extend(drawn_back(cfg, &l, knot, true));
    o.push(add(l.cone(knot, [0.0, 2.6, 2.1], 0.6, 0.45), 0.1));
    o.push(add(hoop(l.p(0.0, 2.45, 1.98), l.dir(0.0, 0.8, 0.6), 0.46, cfg.pick(0.22, 0.32)), 0.04));
    for x in if cfg.fdm { vec![0.0] } else { vec![-0.28, 0.28] } {
        o.push(add(l.tube(&[[x * 0.6, 2.45, 2.0], [x, 2.75, 2.7], [x * 1.3, 2.1, 3.1], [x * 1.7, 1.1, 2.95]], &[0.4, 0.46, cfg.pick(0.4, 0.55), cfg.pick(0.27, 0.48)]), 0.06));
    }
    o
}

/// Child's face, eyes squeezed shut, the mouth wide open.
fn cry(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.2, 0.35], [1.85, 2.0, 1.95]), 0.05),
        add(l.ell([0.0, -0.6, -0.85], [1.62, 1.4, 1.6]), 0.5),
        add(l.ell([0.0, -1.35, -2.2], [0.75, 0.6, 0.5]), 0.4),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.12, -1.35, -0.8], [0.72, 0.68, 0.6]), 0.2)); // cheek pushed up
        o.push(sub(l.ell([s * 0.74, -2.1, 0.22], [0.5, 0.3, 0.32]), 0.18));
        o.push(add(l.ell([s * 0.76, -1.6, 0.18], [0.55, 0.38, 0.42]), 0.06));
        // the lids meet in a crease that points to the nose
        let t = cfg.pick(0.12, 0.17);
        for z in if cfg.fdm { vec![0.0] } else { vec![0.3, -0.26] } {
            o.push(sub(l.tube(&[[s * 1.3, -1.72, 0.2 + z], [s * 0.85, -1.98, 0.2 + z * 0.5], [s * 0.4, -1.98, 0.14]], &[t]), 0.04));
        }
        let z = cfg.pick(0.26, 0.4);
        o.push(add(l.tube(&[[s * 0.32, -1.95, 0.62], [s * 0.8, -1.92, 0.88], [s * 1.35, -1.55, 1.12]], &[z, z, z * 0.8]), 0.05)); // brow, drawn down
        o.push(add(l.ell_r([s * 1.86, 0.1, -0.2], [cfg.pick(0.3, 0.44), 0.45, 0.65], rot(-10.0, 0.0, s * 20.0)), 0.1));
    }
    o.push(add(l.sphere([0.0, -2.12, -0.38], 0.34), 0.12));
    o.push(add(l.ell([0.0, -1.62, -1.42], [0.95, 0.5, 0.85]), 0.2));
    o.push(sub(l.ell([0.0, -2.05, -1.45], [0.7, 0.75, 0.62]), 0.08));
    if !cfg.fdm {
        o.push(add(l.cuboid([0.0, -1.72, -0.98], [0.46, 0.16, 0.15], 0.06), 0.03)); // teeth
        o.push(add(l.ell([0.0, -1.55, -1.85], [0.45, 0.42, 0.24]), 0.05)); // tongue
    }
    o
}

fn boy(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (pupil(), boy_trunk(), boy_head());
    let k = BOY;
    // legs: a long step forward, the hind foot on its toes
    let mut o = vec![add(b.ell([0.0, 0.1, 7.3], [2.1, 1.8, 1.6]), 0.1)];
    for (s, ankle, lift) in [(-1.0, [-1.25, -3.3, 0.95], 0.0), (1.0, [1.2, 3.1, 1.75], 1.0)] {
        let (h, a) = (b.p(s * 0.95, 0.0, 7.1), b.p(ankle[0], ankle[1], ankle[2]));
        let (kn, _) = two_bone(h, a, 3.65, 3.6, b.dir(s * 0.25, -1.0, 0.1));
        let m = mix(kn, a, if lift > 0.0 { 0.3 } else { 0.5 });
        let d = (a - kn).unit();
        // wide trouser leg, bare shin
        o.push(add(union![0.8; Cone(h, kn, 1.55, 1.6), Cone(kn, m, 1.55, 1.75)], 0.4));
        o.push(sub(Cone(m + d * cfg.pick(1.6, 1.9), m + d * 4.0, cfg.pick(1.05, 0.7), cfg.pick(1.7, 1.2)), 0.1));
        o.push(add(Cone(kn, a, 0.8, 0.62), 0.12));
        for (x, w) in [(-0.95, 0.5), (0.1, 0.0), (1.0, -0.5)] {
            let u = (b.r * v(x, -0.75, 0.75)).perp((kn - h).unit()).unit();
            o.push(sub(curve(&[mix(h, kn, 0.3) + u * 1.65, mix(h, kn, 0.65) + u * 1.68 + b.r * v(0.15 * w, 0.0, 0.0), kn + u * 1.72], &[0.12, 0.24, 0.14]), 0.2));
        }
        // pleats
        let q = basis(d, b.r * v(0.0, -1.0, 0.0));
        for x in linspace(0.0, 360.0, if cfg.fdm { 6 } else { 9 }).skip(1) {
            let (n, c) = x.to_radians().sin_cos();
            let u = q.0[0] * n + q.0[1] * c;
            o.push(sub(curve(&[kn + u * 1.72 - d * 0.6, mix(kn, m, 0.5) + u * 1.8, m + d * 0.9 + u * 1.95], &[0.12, cfg.pick(0.24, 0.3), cfg.pick(0.3, 0.36)]), 0.12));
        }
        let fwd = b.r * v(0.0, -1.0, 0.0);
        if lift == 0.0 {
            o.extend(shoe(a, fwd, 0.78));
        } else {
            // heel up
            let toe = a + fwd * 1.25 - UP * 1.2;
            o.push(add(union![0.3; Sphere(a - UP * 0.1, 0.72), Cone(a - UP * 0.2 - fwd * 0.1, toe, 0.68, 0.58), Cone(toe, toe + fwd * 0.7 - UP * 0.05, 0.56, 0.5)], 0.1));
        }
    }
    o.extend(jacket(cfg, t, l.p(0.0, 0.35, -1.0)));
    // skirt of the jacket below the sash, open in front
    let g = Gown {
        rows: vec![[-2.7, 3.7, 3.2, 0.0, 0.1], [-1.0, 3.2, 2.75, 0.0, 0.1], [1.0, 2.7, 2.3, 0.0, 0.1]],
        folds: |a: f64, z: f64| 0.16 * (7.0 * a).cos() * ((1.0 - z) / 3.0).clamp(0.0, 1.0),
        frame: t,
    };
    let edge = g.line(&[(18.0, 0.8), (4.0, -1.0), (-14.0, -2.6)], 0.05);
    let hem = g.band(-14.0, 342.0, -2.55, -0.05, cfg.pick(0.27, 0.42));
    o.push(add(g, 0.12));
    o.push(add(hem, 0.08));
    o.push(add(curve(&edge, &[cfg.pick(0.3, 0.42)]), 0.05));

    // both hands on the wooden sword
    let (p, d) = sword(cfg);
    let r = blade(cfg);
    for (s, back) in [(-1.0, 0.0), (1.0, 1.75)] {
        o.extend(hold(cfg, t.p(s * 2.9, -0.2, 7.8), p - d * back, d, r, s, k, b.r * v(s * 0.9, 0.0, -0.8)));
    }
    let a = p - d * 3.0;
    o.extend(bokken(cfg, a, d, UP.perp(d).unit(), 10.6, r));
    // it cracks where it hits the ladle
    let (q, h) = ladle();
    let c = q + h * 3.3 + UP * (r + haft(cfg)) * 0.8;
    let u = UP.perp(d).unit();
    let x = d.cross(u);
    o.push(sub(Cuboid(c + u * (r * 0.9), v(0.9, r * 0.75, 0.16), 0.03, M3([x, u, d])), 0.03));
    for (w, z, e) in if cfg.fdm { vec![(0.0, 0.3, 1.0)] } else { vec![(-0.28, 0.35, 0.9), (0.05, 0.45, 1.25), (0.3, -0.3, -0.8)] } {
        let q = c + x * w + d * z + u * (r * 0.45);
        o.push(add(Cone(q, q + u * 1.05 - d * (e * 0.75) + x * (w * 1.2), cfg.pick(0.32, 0.52), cfg.pick(0.27, 0.48)), 0.06));
    }

    // head: a war cry
    o.extend(cry(cfg, &l));
    let mut hair = drawn_back(cfg, &l, [0.0, 1.0, 2.55], false);
    for s in [-1.0, 1.0] {
        hair.push(add(l.tube(&[[s * 1.85, -0.35, 0.6], [s * 1.98, -0.55, -0.4], [s * 1.8, -0.75, -1.1]], &[0.3, 0.32, cfg.pick(0.22, 0.4)]), 0.06));
    }
    // tuft on top, like a brush
    for (x, y) in if cfg.fdm { vec![(-0.4, 0.2), (0.4, 0.4)] } else { vec![(-0.75, 0.0), (-0.3, 0.5), (0.2, -0.1), (0.7, 0.35)] } {
        hair.push(add(l.tube(&[[0.0, 1.0, 2.4], [x * 0.45, 1.1 + y * 0.4, 3.1], [x * 1.35, 1.35 + y, 4.1]], &[0.42, 0.45, cfg.pick(0.25, 0.46)]), 0.06));
    }
    hair.push(add(hoop(l.p(0.0, 1.02, 2.72), l.dir(0.0, 0.1, 1.0), 0.45, cfg.pick(0.24, 0.34)), 0.04));
    o.extend(hair);
    // headband, its ends flying behind
    let q = |a: f64, r: f64, d: f64| { let (s, c) = a.sin_cos(); l.p((2.0 + r) * s, 0.12 - (2.13 + r) * c, 1.3 + 0.3 * c + d) };
    for h in [-0.2, 0.2] {
        o.push(add(Tube::new(&linspace(0.0, TAU, 73).map(|a| q(a, 0.12, h)).collect::<Vec<_>>(), &[cfg.pick(0.3, 0.42); 73], true), 0.06));
    }
    o.push(add(l.sphere([0.0, 2.4, 1.0], 0.52), 0.08));
    for (x, z) in [(0.7, 1.5), (-0.5, 0.5)] {
        o.push(add(l.tube(&[[0.0, 2.4, 1.0], [x * 0.6, 3.4, 0.9 + z * 0.8], [x * 1.4, 4.4, 0.5 + z * 0.7], [x * 1.8, 5.4, 0.9 + z]], &[cfg.pick(0.32, 0.5), cfg.pick(0.42, 0.55), cfg.pick(0.42, 0.55), cfg.pick(0.34, 0.5)]), 0.08));
    }
    o
}

/// Stove with the soup pot, the tub of broken swords, the pieces of the last one.
fn hall(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let p = at(-5.7, -6.6, 0.0);
    o.push(add(union![0.15; Disc(p - UP * 0.2, p + UP * 1.9, 2.05, 0.25), Disc(p - UP * 0.2, p + UP * 0.35, 2.3, 0.12)], 0.05));
    // fire hole with embers
    let f = v(0.25, -1.0, 0.0).unit();
    o.push(sub(Ellipsoid(p + f * 2.1 + UP * 0.95, v(0.85, 1.1, 0.62), basis(UP, f)), 0.08));
    for (x, z) in [(-0.38, 0.62), (0.3, 0.6), (0.0, 0.85)] {
        o.push(add(Sphere(p + f * 1.45 + f.cross(UP) * x + UP * z, cfg.pick(0.34, 0.4)), 0.05));
    }
    let c = p + UP * 3.1;
    o.push(add(Clip(Ellipsoid(c, v(2.35, 2.35, 1.75), M3::ID), Disc(c - UP * 3.0, c + UP * 0.95, 4.0, 0.05), 0.1), 0.08));
    o.push(sub(Disc(c + UP * 0.55, c + UP * 3.0, cfg.pick(1.6, 1.4), 0.1), 0.05));
    o.push(add(hoop(c + UP * 0.95, UP, 1.82, cfg.pick(0.32, 0.42)), 0.06));
    o.push(add(hoop(c - UP * 0.1, UP, 2.3, cfg.pick(0.22, 0.32)), 0.05));
    for s in [-1.0, 1.0] {
        let q = |x: f64, y: f64, z: f64| c + v(s * x, y, z);
        o.push(add(curve(&[q(2.05, -0.65, 0.35), q(2.75, -0.6, 0.75), q(2.75, 0.6, 0.75), q(2.05, 0.65, 0.35)], &[cfg.pick(0.3, 0.46)]), 0.08));
    }
    for (x, y) in [(-0.7, 0.3), (0.55, 0.55), (0.1, -0.7)] {
        o.push(add(Ellipsoid(c + v(x, y, 0.52), v(0.62, 0.62, 0.45), M3::ID), 0.06));
    }

    // tub of staves, broken swords standing in it
    let p = at(-1.4, 8.3, 0.0);
    let tub = Cone(p - UP * 0.2, p + UP * 3.4, 1.75, 2.05);
    o.push(add(Clip(tub, Disc(p - UP * 0.5, p + UP * 3.6, 4.0, 0.05), 0.08), 0.05));
    o.push(sub(Disc(p + UP * 2.7, p + UP * 5.0, cfg.pick(1.32, 0.95), 0.08), 0.05));
    let n = if cfg.fdm { 9 } else { 14 };
    for a in round(n, 0.1) {
        let d = v(a.cos(), a.sin(), 0.0);
        o.push(sub(Cone(p + d * 1.82, p + d * 2.12 + UP * 3.7, cfg.pick(0.13, 0.2), cfg.pick(0.13, 0.2)), 0.05));
    }
    for (z, r) in [(0.75, 1.83), (2.75, 2.0)] {
        o.push(add(hoop(p + UP * z, UP, r, cfg.pick(0.3, 0.4)), 0.05));
    }
    for (i, (x, y, dx, dy, h)) in [(-0.7, 0.1, -0.22, -0.05, 8.6), (0.55, -0.35, 0.12, -0.05, 9.6), (0.1, 0.75, 0.02, 0.18, 7.0), (0.85, 0.6, 0.35, 0.12, 6.0)].into_iter().enumerate() {
        if cfg.fdm && i == 2 {
            continue;
        }
        let a = p + v(x, y, 1.5);
        o.extend(snapped(cfg, a, a + v(dx, dy, 1.0).unit() * (h - 1.5), cfg.pick(0.46, 0.62), 60 + i as u64));
    }

    // the two halves of another on the floor
    let r = cfg.pick(0.5, 0.64);
    let z = r + 0.05;
    let (a, b) = (at(1.6, -9.6, z), at(6.0, -8.1, z));
    o.extend(snapped(cfg, a, b, r, 81));
    o.push(add(hoop(mix(a, b, 0.72), b - a, r, cfg.pick(0.25, 0.34)), 0.05));
    o.extend(snapped(cfg, at(10.2, -3.6, z), at(8.4, -6.4, z), r, 82));
    for (x, y, t) in if cfg.fdm { vec![] } else { vec![(7.0, -6.8, 40.0), (8.2, -7.6, -30.0), (4.6, -7.0, 100.0)] } {
        let d = rot(0.0, 0.0, t) * v(0.55, 0.0, 0.0);
        o.push(add(Cone(at(x, y, 0.2) - d, at(x, y, 0.25) + d, 0.33, 0.3), 0.08));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let grain = Noise2::new(1.0, 1811);
    let w = cfg.pick(0.13, 0.22);
    let resin = !cfg.fdm;
    let mut ops = vec![ground(base_dims(DIAM).2, 0.8, move |x, y| {
        // polished boards, laid across, the joints staggered
        let row = ((y + 20.0) / 3.1).floor();
        let u = y + 20.0 - 3.1 * row;
        let k = x + 40.0 + 5.3 * (row * 0.618).fract() * 2.0;
        let e = k - 10.6 * (k / 10.6).floor();
        let gap = (u.min(3.1 - u)).min(e.min(10.6 - e));
        0.4 * (gap / w - 0.4).clamp(0.0, 1.0) + if resin { 0.05 * grain.at(x * 0.35, y * 4.0 + row) } else { 0.0 }
    })];
    ops.extend(hall(cfg));
    ops.extend(boy(cfg));
    ops.extend(stand(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}
