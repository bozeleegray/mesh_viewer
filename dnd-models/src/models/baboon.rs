//! Baboon (#1086), Small, 25 mm base: a male baboon up on a rock with a traveler's coin purse in his fist, showing his
//! canines to whoever wants it back. Dog-like muzzle, brow ridge, cape of long hair, crooked tail with a tuft.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{union, Built, Cfg, Result};

const DIAM: f64 = 25.0;

/// Frame of the animal: its nose points toward -y of it, z counts from the base top.
fn body_frame() -> Local {
    Local(at(-0.6, 1.0, 0.0), rot(0.0, 0.0, 28.0), 1.0)
}

fn rocks() -> Vec<Op> {
    let b = body_frame();
    let mut o = Vec::new();
    for (i, (c, r, m)) in [
        ([0.2, -2.6, 0.6], [4.3, 3.9, 3.3], rot(6.0, 4.0, 20.0)),
        ([-1.6, 1.8, 0.0], [4.2, 3.8, 1.9], rot(-4.0, 0.0, 50.0)),
        ([2.6, 3.4, -0.1], [3.3, 3.0, 1.6], rot(0.0, 6.0, 10.0)),
        ([4.4, -1.0, 0.0], [2.2, 2.6, 1.7], rot(0.0, 12.0, -30.0)),
    ]
    .into_iter()
    .enumerate()
    {
        let e = b.p(c[0], c[1], c[2]);
        o.push(add(boulder(e, V3(r), b.1 * m, 20 + i as u64), if i == 0 { 0.0 } else { 0.12 }));
    }
    o
}

struct Pose {
    /// Shoulder, elbow, wrist and knuckles of the left (raised) and right (planted) arm.
    arms: [[V3; 3]; 2],
    legs: [[V3; 4]; 2],
}

fn pose(b: &Local) -> Pose {
    let arm = |s: f64, w: V3, pole: V3| {
        let sh = b.p(s * 1.75, -2.5, 8.7);
        let (e, w) = two_bone(sh, w, 3.3, 3.3, pole);
        [sh, e, w]
    };
    let leg = |s: f64, heel: V3, pole: V3| {
        let hip = b.p(s * 1.35, 3.0, 7.0);
        let (k, h) = two_bone(hip, heel, 3.2, 3.2, pole);
        [hip, k, h, heel]
    };
    Pose {
        arms: [arm(1.0, b.p(3.7, -4.7, 8.5), b.dir(0.8, 0.5, -0.8)), arm(-1.0, b.p(-2.0, -3.6, 4.1), b.dir(-0.5, 1.0, 0.0))],
        legs: [leg(1.0, b.p(2.7, 4.6, 2.5), b.dir(0.6, -1.0, 0.1)), leg(-1.0, b.p(-2.3, 3.2, 2.7), b.dir(-0.7, -1.0, 0.1))],
    }
}

fn head_frame(b: &Local) -> Local {
    Local(b.p(0.0, -4.9, 11.2), b.1 * rot(-4.0, 6.0, -20.0), 1.12)
}

/// Trunk and limbs without fur.
fn body(b: &Local, q: &Pose) -> Vec<Op> {
    let l = head_frame(b);
    let mut o = vec![add(
        union![1.2; b.ell_r([0.0, -1.7, 8.3], [2.15, 2.7, 2.5], rot(-14.0, 0.0, 0.0)), b.ell([0.0, 1.2, 7.5], [1.75, 2.4, 1.85]), b.ell([0.0, 3.2, 7.2], [1.95, 1.75, 1.8]),
            Cone(b.p(0.0, -2.6, 9.4), l.p(0.0, 0.7, -0.2), 1.75, 1.45)],
        0.3,
    )];
    for [s, e, w] in q.arms {
        let d = (w - e).unit();
        o.push(add(union![0.5; Sphere(s, 1.35), Cone(s, e, 1.15, 0.85), Ellipsoid(mix(e, w, 0.35), v(0.98, 0.98, 1.4), basis(d, v(0.3, 0.2, 1.0))), Cone(e, w, 0.8, 0.6)], 0.6));
    }
    for [h, k, a, _] in q.legs {
        o.push(add(union![0.5; Ellipsoid(mix(h, k, 0.35), v(1.15, 1.45, 2.0), basis(k - h, b.dir(0.0, 1.0, 0.3))), Cone(h, k, 1.35, 0.95), Cone(k, a, 0.9, 0.6), Ellipsoid(mix(k, a, 0.3), v(0.85, 0.95, 1.2), basis(a - k, b.dir(0.0, 1.0, 0.0)))], 0.6));
    }
    o
}

/// Hand or foot flat on the rock: four toes and a thumb.
fn paw(cfg: &Cfg, w: V3, fwd: V3, len: f64, thumb: f64) -> Vec<Op> {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let s = f.cross(UP);
    let m = M3([s, f, UP]);
    let c = w + f * (len * 0.5) - UP * 0.35;
    let mut o = vec![add(union![0.3; Ellipsoid(c, v(0.85, len * 0.62, 0.45), m), Sphere(w - UP * 0.1, 0.62)], 0.15)];
    let r = cfg.pick(0.32, 0.5);
    let xs: &[f64] = if cfg.fdm { &[-0.85, 0.0, 0.85] } else { &[-0.84, -0.28, 0.28, 0.84] };
    for &x in xs {
        let k = c + f * (len * 0.5) + s * (x * 0.85) + UP * 0.12;
        let e = k + f * 1.05 + s * (x * 0.35) - UP * 0.5;
        o.push(add(curve(&[k - f * 0.4, mix(k, e, 0.5) + UP * 0.22, e], &[r, r, r * 0.95]), 0.06));
    }
    let k = c + s * (thumb * 0.7);
    o.push(add(curve(&[k, k + s * (thumb * 0.7) + f * 0.3, k + s * (thumb * 0.95) + f * 0.95 - UP * 0.25], &[r * 1.1, r, r]), 0.08));
    o
}

fn head(cfg: &Cfg, l: &Local) -> Vec<Op> {
    // muzzle axis -y; upper jaw lifted, lower jaw dropped
    let up = Local(l.p(0.0, -0.9, -0.1), l.1 * rot(-13.0, 0.0, 0.0), l.2);
    let lo = Local(l.p(0.0, -0.6, -0.85), l.1 * rot(33.0, 0.0, 0.0), l.2);
    let mut o = vec![
        add(l.ell([0.0, 0.15, 0.3], [1.4, 1.55, 1.35]), 0.3),
        add(union![0.4; up.ell([0.0, -0.6, 0.0], [1.0, 1.5, 0.8]), up.ell([0.0, -2.1, -0.02], [0.82, 1.35, 0.66]), up.ell([0.0, -3.0, 0.05], [0.72, 0.6, 0.6])], 0.2),
        add(union![0.3; lo.ell([0.0, -0.9, -0.1], [0.88, 1.4, 0.5]), lo.ell([0.0, -2.2, -0.05], [0.66, 0.8, 0.45])], 0.15),
        // mouth between the jaws
        sub(union![0.2; up.ell([0.0, -2.1, -0.75], [0.46, 1.5, 0.42]), lo.ell([0.0, -1.5, 0.45], [0.42, 1.4, 0.42])], 0.08),
        add(lo.ell([0.0, -1.25, 0.12], [0.36, 1.0, 0.26]), 0.05), // tongue
        // brow ridge
        add(l.tube(&[[-1.12, -0.85, 0.72], [-0.65, -1.2, 0.95], [0.0, -1.25, 0.82], [0.65, -1.2, 0.95], [1.12, -0.85, 0.72]], &[0.3, 0.36, 0.34, 0.36, 0.3]), 0.12),
        add(up.tube(&[[0.0, -0.6, 0.75], [0.0, -3.2, 0.62]], &[0.3]), 0.12),
        add(up.ell([0.0, -3.5, 0.12], [0.5, 0.32, 0.36]), 0.08),
    ];
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell([s * 0.62, -1.5, 0.35], [0.34, 0.4, 0.28]), 0.08));
        o.push(add(l.sphere([s * 0.6, -1.28, 0.35], cfg.pick(0.32, 0.38)), 0.03));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.6, -1.63, 0.35], 0.13), 0.02));
            // ridges along the muzzle
            for (x, z) in [(0.55, 0.55), (0.78, 0.3)] {
                o.push(sub(up.tube(&[[s * x, -0.9, z + 0.1], [s * x * 1.02, -1.8, z], [s * x * 0.85, -2.8, z]], &[0.1]), 0.06));
            }
            o.push(sub(up.sphere([s * 0.24, -3.8, 0.12], 0.14), 0.04));
        }
        // canines, and the small teeth between them
        o.push(add(up.cone([s * 0.48, -2.95, -0.35], [s * 0.5, -3.0, -1.6], cfg.pick(0.36, 0.46), cfg.pick(0.24, 0.5)), 0.05));
        o.push(add(lo.cone([s * 0.42, -2.45, 0.1], [s * 0.45, -2.5, 1.0], cfg.pick(0.34, 0.46), cfg.pick(0.24, 0.5)), 0.05));
        if !cfg.fdm {
            for y in [-2.4, -1.95, -1.5] {
                o.push(add(up.cone([s * 0.6, y, -0.4], [s * 0.58, y, -0.72], 0.3, 0.25), 0.03));
                o.push(add(lo.cone([s * 0.55, y + 0.4, 0.15], [s * 0.54, y + 0.4, 0.5], 0.3, 0.25), 0.03));
            }
            o.push(add(up.sphere([s * 0.17, -3.3, -0.5], 0.2), 0.03));
            o.push(add(lo.sphere([s * 0.15, -2.8, 0.3], 0.18), 0.03));
        }
        // ears
        o.push(add(l.ell_r([s * 1.42, 0.0, 0.3], [cfg.pick(0.3, 0.46), 0.5, 0.6], rot(0.0, 0.0, s * 25.0)), 0.08));
        o.push(sub(l.ell([s * 1.72, -0.2, 0.32], [0.2, 0.24, 0.34]), 0.05));
    }
    o
}

/// The cape: long locks in layers from the cheeks and the nape over the shoulders.
fn cape(cfg: &Cfg, f: &crate::sdf::Field, b: &Local, l: &Local) -> Vec<Op> {
    let mut o = Vec::new();
    let mut rng = Rng::new(86);
    let axis = spline(&[b.p(0.0, 1.6, 8.0), b.p(0.0, -1.0, 8.7), b.p(0.0, -3.0, 9.8), l.p(0.0, 1.0, 0.1), l.p(0.0, 0.2, 0.3)], 4);
    let rows = if cfg.fdm { 6 } else { 9 };
    for i in 0..rows {
        let t = i as f64 / (rows - 1) as f64;
        let k = ((axis.len() - 2) as f64 * t) as usize;
        let (c, d) = (axis[k], (axis[k + 1] - axis[k]).unit());
        let m = basis(d, UP);
        let n = if cfg.fdm { 9 } else { 17 };
        for j in 0..n {
            let a = linspace(-1.0, 1.0, n).nth(j).unwrap() * 2.15 + if i % 2 == 0 { 0.09 } else { -0.09 } + rng.uniform(-0.05, 0.05);
            let out = m.0[1] * a.cos() + m.0[0] * a.sin();
            let Some(p) = f.surface_point(c, out, 6.0) else { continue };
            let len = (2.1 + 0.9 * (1.0 - t)) * rng.uniform(0.85, 1.15) * if t > 0.85 { 0.65 } else { 1.0 };
            let back = b.dir(0.0, 1.0, 0.0);
            let fall = (back * 0.95 + out * 0.25 - UP * (0.35 + 0.55 * a.sin().abs())).unit();
            let e = p + fall * len;
            let r = cfg.pick(0.36, 0.56);
            o.push(add(curve(&[p - out * 0.1, p + out * 0.5 + fall * (len * 0.4), e + out * 0.1 - UP * 0.15], &[r, r * 1.15, cfg.pick(0.31, 0.5)]), cfg.pick(0.08, 0.2)));
        }
    }
    o
}

fn purse(cfg: &Cfg, b: &Local, hand: V3, out: V3) -> Vec<Op> {
    // held by the neck, swinging; the drawstring hangs over the knuckles and coins fall out of a tear
    let mut o = grip(cfg, hand, UP, out, 0.5, 0.92, 1.0);
    let c = hand - UP * 2.3 + b.dir(0.3, -0.4, 0.0) * 0.25;
    o.push(add(union![0.5; Ellipsoid(c, v(1.4, 1.3, 1.15), rot(0.0, 12.0, 30.0)), Cone(c + UP * 0.6, hand + UP * 0.9, 0.7, 0.45)], 0.05));
    for a in round(if cfg.fdm { 5 } else { 8 }, 0.2) {
        let d = v(a.cos(), a.sin(), 0.0); // frilled mouth of the purse
        o.push(add(Cone(hand + d * 0.2 + UP * 0.8, hand + d * 1.0 + UP * 1.75, 0.35, cfg.pick(0.36, 0.52)), 0.08));
    }
    if !cfg.fdm {
        for a in round(9, 0.1) {
            let d = v(a.cos(), a.sin(), 0.0);
            o.push(sub(curve(&[c + d * 0.8 + UP * 1.0, c + d * 1.2 + UP * 0.6, c + d * 1.45], &[0.12, 0.12, 0.06]), 0.08)); // gathers
        }
        for a in round(7, 0.3) {
            let d = v(a.cos(), a.sin(), 0.0);
            o.push(sub(Cone(hand + d * 0.6 + UP * 1.0, hand + d * 1.0 + UP * 1.8, 0.12, 0.14), 0.06));
        }
    }
    o.push(add(hoop(c + UP * 1.05, UP, 0.8, cfg.pick(0.26, 0.34)), 0.05));
    o
}

fn coin(cfg: &Cfg, c: V3, n: V3) -> Vec<Op> {
    let n = n.unit();
    let t = cfg.pick(0.32, 0.5);
    let mut o = vec![add(Disc(c - n * t, c + n * t, 0.85, 0.08), 0.04)];
    if !cfg.fdm {
        o.push(sub(hoop(c + n * t, n, 0.56, 0.1), 0.02));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let b = body_frame();
    let q = pose(&b);
    let l = head_frame(&b);
    let bare = field(cfg, &body(&b, &q), 0.16);

    let relief = heightfield(Style::Earth, 1086);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.4, move |x, y| relief(x, y))];
    ops.extend(rocks());
    ops.extend(body(&b, &q));
    // short coat on the back, rump and limbs
    let back = b.dir(0.0, 1.0, -0.25);
    let trunk = [b.p(0.0, 0.3, 7.7), b.p(0.0, 2.2, 7.3), b.p(0.0, 4.6, 7.1)];
    let seat = b.p(0.0, 5.2, 6.3);
    let clear = move |p: V3| (p - seat).len() > 1.5;
    ops.extend(pelt(cfg, &bare, &trunk, 0.62, (0.35, 1.0), 3, |_, o| back + o * 0.05 - UP * 0.25, clear));
    for [s, e, w] in q.arms {
        let d = (w - e).unit();
        ops.extend(pelt(cfg, &bare, &[mix(s, e, 0.3), e, mix(e, w, 0.88)], 0.62, (0.34, 0.9), 5, |_, _| d + (e - s).unit() * 0.3, |_| true));
    }
    for [h, k, a, _] in q.legs {
        let d = (a - k).unit();
        ops.extend(pelt(cfg, &bare, &[mix(h, k, 0.35), k, mix(k, a, 0.88)], 0.65, (0.34, 0.95), 7, |_, _| d + back * 0.3, clear));
    }
    // the chest, which the cape leaves open
    let mid = b.p(0.0, -1.6, 8.4);
    let chest = [b.p(0.0, 0.8, 7.7), b.p(0.0, -1.2, 8.3), b.p(0.0, -2.6, 9.0), b.p(0.0, -3.5, 10.0)];
    ops.extend(pelt(cfg, &bare, &chest, 0.7, (0.36, 1.1), 9, |_, o| back * 0.3 - UP + o * 0.15, move |p| b.1.inv(p - mid)[2] < 0.6));
    ops.extend(cape(cfg, &bare, &b, &l));
    ops.extend(head(cfg, &l));
    // whiskers swept back from the cheeks, and the crest
    for s in [-1.0, 1.0] {
        for (i, z) in linspace(-1.0, 1.15, if cfg.fdm { 4 } else { 7 }).enumerate() {
            let r = cfg.pick(0.33, 0.52);
            let x = 1.2 - 0.28 * z * z;
            ops.push(add(l.tube(&[[s * x * 0.8, -0.65, z * 0.85], [s * (x + 0.42), 0.35, z * 1.1], [s * (x + 0.75), 1.5 + 0.2 * (i % 2) as f64, z * 1.25 - 0.35]], &[r, r * 1.1, cfg.pick(0.31, 0.5)]), cfg.pick(0.07, 0.15)));
        }
    }
    for x in linspace(-0.75, 0.75, if cfg.fdm { 3 } else { 5 }) {
        ops.push(add(l.tube(&[[x * 0.8, -1.0, 1.2], [x * 1.15, 0.1, 1.65], [x * 1.5, 1.5, 1.25]], &[0.36, cfg.pick(0.4, 0.52), cfg.pick(0.31, 0.5)]), 0.08));
    }
    // sitting pads
    for s in [-1.0, 1.0] {
        ops.push(add(b.ell_r([s * 0.72, 4.85, 6.3], [0.72, 0.42, 0.95], rot(-22.0, 0.0, 0.0)), 0.06));
    }
    // tail: up from the root, then broken over and down, with a tuft
    let r = cfg.pick(0.52, 0.6);
    let tail = [b.p(0.0, 4.5, 7.7), b.p(0.0, 5.7, 9.4), b.p(-0.2, 6.6, 11.2), b.p(-0.5, 7.7, 11.4), b.p(-0.9, 8.4, 10.0), b.p(-1.1, 8.6, 8.2)];
    ops.push(add(curve(&tail, &[r * 1.35, r * 1.1, r, r, r, r]), 0.25));
    let (te, td) = (tail[5], (tail[5] - tail[4]).unit());
    let tb = basis(td, v(1.0, 0.0, 0.0));
    for a in round(if cfg.fdm { 4 } else { 8 }, 0.0) {
        let d = tb.0[0] * a.cos() + tb.0[1] * a.sin();
        ops.push(add(curve(&[te - td * 0.5, te + d * 0.72 + td * 0.7, te + d * 0.6 + td * 2.3], &[0.4, cfg.pick(0.38, 0.52), cfg.pick(0.31, 0.5)]), 0.08));
    }
    // hands and feet
    ops.extend(paw(cfg, q.arms[1][2], b.dir(-0.25, -1.0, 0.0), 1.3, 1.0));
    ops.extend(paw(cfg, q.legs[0][2], b.dir(0.35, -1.0, 0.0), 2.0, -1.0));
    ops.extend(paw(cfg, q.legs[1][2], b.dir(-0.35, -1.0, 0.0), 2.0, 1.0));
    let [_, e, w] = q.arms[0];
    let d = (w - e).unit();
    let hand = w + d * 1.35;
    let out = v(-d[0], -d[1], 0.0).unit();
    ops.push(add(Cone(w, hand + out * 0.9, 0.62, 0.6), 0.15));
    ops.extend(purse(cfg, &b, hand, out));
    // coins on the rock and the ground, one still on edge
    for (x, y, z, n) in [(1.8, -8.6, 0.55, v(0.1, 0.1, 1.0)), (3.0, -9.4, 0.6, v(-0.2, 0.0, 1.0)), (2.5, -8.8, 1.1, v(0.3, -0.2, 1.0)), (-2.6, -8.8, 0.9, v(0.8, -1.0, 0.1)), (7.9, -5.6, 0.55, v(0.1, 0.2, 1.0)), (-7.3, -5.3, 0.55, v(0.1, 0.0, 1.0))] {
        ops.extend(coin(cfg, at(x, y, z), n));
    }
    // dry grass
    let mut rng = Rng::new(12);
    for (x, y) in [(-8.3, 1.3), (-6.6, -7.2), (8.8, 2.6), (6.4, -7.8), (-5.2, 8.4)] {
        for a in round(if cfg.fdm { 4 } else { 7 }, rng.uniform(0.0, 1.0)) {
            let d = v(a.cos(), a.sin(), 0.0);
            let h = rng.uniform(1.6, 2.9);
            ops.push(add(curve(&[at(x, y, -0.1) + d * 0.35, at(x, y, h * 0.6) + d * 0.65, at(x, y, h) + d * 1.35], &[cfg.pick(0.36, 0.52), cfg.pick(0.33, 0.52), cfg.pick(0.31, 0.5)]), 0.08));
        }
    }
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}
