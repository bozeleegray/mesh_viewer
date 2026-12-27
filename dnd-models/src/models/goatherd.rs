//! Goatherd (#1771), Medium NPC, 25 mm base: a girl sits on a rock and plays her reed pipe with her eyes shut, lost in the
//! tune. The nanny goat behind her has lifted the straw hat off her head and is eating it, brim first. The kid at her feet
//! is the only one who listens, and it has fallen asleep.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Sphere};
use crate::{union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Height of her seat and of the ledge under the goat's forefeet.
const SEAT: f64 = 6.7;
const LEDGE: f64 = 5.4;

/// The girl, turned away from the goat.
fn girl() -> Local {
    Local(at(-2.9, 2.5, 0.0), rot(0.0, 0.0, -12.0), 1.0)
}
/// Trunk from the pelvis up, swaying with the tune.
fn trunk() -> Local {
    let b = girl();
    Local(b.p(0.0, 0.0, 8.0), b.1 * rot(3.0, -4.0, 0.0), 1.0)
}
fn head_frame() -> Local {
    let t = trunk();
    Local(t.p(0.0, -0.75, 11.5), t.1 * rot(4.0, -9.0, -5.0), 0.98)
}
/// Mouthpiece of the pipe and the direction to its bell.
fn pipe() -> (V3, V3) {
    let l = head_frame();
    (l.p(0.0, -2.0, -1.3), l.dir(0.0, -0.76, -0.65))
}

/// Tufts of fleece along a line on the vest.
fn fleece(cfg: &Cfg, p: &[V3], r: f64, rng: &mut Rng) -> Vec<Op> {
    let q = spline(p, 8);
    let step = r * cfg.pick(1.05, 1.4);
    let (mut o, mut run) = (Vec::new(), step);
    for i in 1..q.len() {
        run += (q[i] - q[i - 1]).len();
        if run >= step {
            run = 0.0;
            let d = v(rng.uniform(-0.16, 0.16), rng.uniform(-0.16, 0.16), rng.uniform(-0.16, 0.16));
            o.push(add(Sphere(q[i] + d, r * rng.uniform(0.85, 1.15)), cfg.pick(0.06, 0.15)));
        }
    }
    o
}

/// Plait along a line: two rows of lobes leaning together, a tie and a tuft.
fn plait(cfg: &Cfg, p: &[V3], out: V3, w: f64) -> Vec<Op> {
    let q = spline(p, 8);
    let n = q.len();
    let mut o = Vec::new();
    let step = w * 0.95;
    let mut run = step;
    for i in 1..n - 5 {
        run += (q[i] - q[i - 1]).len();
        if run < step {
            continue;
        }
        run = 0.0;
        let k = w * (1.0 - 0.22 * i as f64 / n as f64);
        let d = (q[i] - q[i - 1]).unit();
        let m = basis(d, out);
        for s in [-1.0, 1.0] {
            let lean = (d + m.0[0] * (s * 0.62)).unit();
            o.push(add(Ellipsoid(q[i] - m.0[0] * (s * k * 0.45), v(k * 0.62, k * 0.75, k * 0.95), basis(lean, out)), cfg.pick(0.04, 0.12)));
        }
    }
    let (a, e) = (q[n - 6], q[n - 1]);
    let d = (e - a).unit();
    o.push(add(hoop(a, d, w * 0.52, cfg.pick(0.27, 0.4)), 0.04));
    o.push(add(curve(&[a, mix(a, e, 0.5), e], &[w * 0.5, w * 0.68, cfg.pick(0.28, 0.5)]), 0.05));
    o
}

fn legs(cfg: &Cfg) -> Vec<Op> {
    let b = girl();
    let mut o = vec![add(b.ell([0.0, 0.3, 8.4], [2.7, 2.35, 1.9]), 0.1)];
    // knee, ankle and the turn of the foot; the right foot is a little in front
    for (s, knee, ankle, out) in [(1.0, [2.0, -5.3, 8.7], [1.7, -5.0, 1.5], 14.0), (-1.0, [-2.1, -5.4, 8.4], [-1.9, -6.7, 1.5], -10.0)] {
        let (h, k, a) = (b.p(s * 1.35, 0.0, 8.4), b.p(knee[0], knee[1], knee[2]), b.p(ankle[0], ankle[1], ankle[2]));
        o.push(add(union![0.4; Cone(h, k, 1.7, 1.22), Sphere(k, 1.24)], 0.4));
        let calf = mix(k, a, 0.38) + b.1 * v(0.0, 0.3, 0.0);
        o.push(add(union![0.5; Cone(k, a, 1.2, 0.85), Ellipsoid(calf, v(1.22, 1.3, 2.1), M3::ID)], 0.2));
        // leggings: a cloth cuff under the knee, thongs wound crosswise down the shin
        let d = (a - k).unit();
        o.push(add(hoop(mix(k, a, 0.17), d, 1.14, cfg.pick(0.34, 0.46)), 0.06));
        let m = basis(d, b.1 * v(0.0, -1.0, 0.0));
        for turn in [-1.0, 1.0] {
            let n = 40;
            let p: Vec<V3> = (0..=n)
                .map(|i| {
                    let t = f64::from(i) / f64::from(n);
                    let u = 0.2 + 0.68 * t;
                    let w = turn * (1.5 + 4.7 * cfg.pick(1.0, 0.68) * t * 2.0);
                    let c = mix(k, a, u) + b.1 * v(0.0, 0.3 * (1.0 - ((u - 0.38) / 0.45).powi(2)).max(0.0), 0.0);
                    let r = interp(u, &[(0.2, 1.2), (0.4, 1.28), (0.6, 1.17), (0.88, 0.95)]);
                    c + (m.0[1] * w.sin() + m.0[0] * w.cos()) * r
                })
                .collect();
            o.push(add(crate::sdf::Tube::new(&p, &vec![cfg.pick(0.2, 0.3); p.len()], true), 0.05));
        }
        let toe = b.1 * v(f64::to_radians(out).sin(), -f64::to_radians(out).cos(), 0.0);
        o.extend(shoe(a - UP * 0.1, toe, 0.92));
        o.push(add(hoop(a + UP * 0.75, UP, 0.88, cfg.pick(0.36, 0.45)), 0.06));
        if !cfg.fdm {
            for u in [0.75, 1.15] {
                let c = a + toe * u + UP * (0.55 - 0.42 * (u - 0.75));
                let x = toe.cross(UP) * 0.42;
                o.push(add(Cone(c - x, c + x, 0.13, 0.13), 0.03)); // laces
            }
        }
    }
    // tunic spread over her lap, its hem above the knees
    let (h, l, r) = (b.p(0.0, 0.0, 8.5), b.p(1.75, -2.5, 8.6), b.p(-1.8, -2.5, 8.5));
    o.push(add(union![1.5; Cone(h, l, 2.2, 1.78), Cone(h, r, 2.2, 1.78), Cone(l, r, 1.25, 1.25)], 0.12));
    let hem: Vec<V3> = [(3.45, -3.0, 7.4), (3.55, -3.5, 8.7), (2.9, -3.95, 9.95), (1.85, -4.15, 10.3), (0.8, -4.1, 9.6), (0.0, -4.0, 9.15), (-0.85, -4.1, 9.5), (-1.95, -4.15, 10.2), (-3.0, -3.95, 9.8), (-3.6, -3.5, 8.6), (-3.5, -3.0, 7.3)]
        .map(|q| b.p(q.0, q.1, q.2)).into();
    o.push(add(curve(&hem, &[cfg.pick(0.32, 0.54)]), 0.2));
    // folds that run from the waist to the knees
    for (x0, x1, z1) in [(-1.5, -3.0, 10.05), (-0.7, -1.5, 10.0), (0.1, -0.1, 9.55), (0.8, 1.4, 10.3), (1.6, 2.8, 10.35)] {
        o.push(sub(curve(&[b.p(x0, -1.9, 10.6), b.p((x0 + x1) * 0.5, -3.0, 10.45 + (z1 - 10.0) * 0.6), b.p(x1 * 0.9, -3.75, z1)], &[0.14, cfg.pick(0.24, 0.32), 0.16]), 0.2));
    }
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut rng = Rng::new(1771);
    let g = Gown {
        rows: vec![[0.6, 2.95, 2.45, 0.0, 0.1], [2.4, 2.45, 2.05, 0.0, 0.05], [4.6, 2.6, 2.1, 0.0, -0.05], [6.6, 2.85, 2.1, 0.0, 0.0], [8.3, 2.55, 1.75, 0.0, 0.15], [9.3, 1.5, 1.2, 0.0, 0.2]],
        folds: |a: f64, z: f64| 0.1 * ((3.6 - z) / 3.0).clamp(0.0, 1.0) * (6.0 * a).cos(),
        frame: t,
    };
    let mut o = vec![
        add(Cone(t.p(0.0, 0.2, 8.3), head_frame().p(0.0, 0.35, -1.0), 1.15, 0.95), 0.3),
        add(t.cone([-2.3, 0.1, 8.0], [2.3, 0.1, 8.0], 1.25, 1.25), 0.5),
    ];
    // vest of sheepskin: hide outside, the fleece shows at every edge
    let r = cfg.pick(0.44, 0.62);
    let hem: Vec<V3> = g.line(&linspace(12.0, 348.0, 13).map(|a| (a, 0.95)).collect::<Vec<_>>(), 0.05);
    let front = |s: f64| g.line(&[(s * 12.0, 0.95), (s * 10.0, 3.0), (s * 11.0, 5.2), (s * 20.0, 7.0), (s * 40.0, 8.5), (s * 80.0, 9.0)], 0.05);
    let collar: Vec<V3> = g.line(&linspace(80.0, 280.0, 7).map(|a| (a, 9.05)).collect::<Vec<_>>(), 0.1);
    let mut trim = fleece(cfg, &hem, r, &mut rng);
    for s in [-1.0, 1.0] {
        trim.extend(fleece(cfg, &front(s), r * 0.92, &mut rng));
    }
    trim.extend(fleece(cfg, &collar, r * 1.15, &mut rng));
    let mut cuts = Vec::new();
    // shirt in the opening: two folds, a drawstring at the neck
    cuts.push(sub(curve(&g.line(&[(0.0, 1.2), (1.0, 3.5), (0.0, 6.6)], 0.0), &[cfg.pick(0.3, 0.34)]), 0.12));
    if !cfg.fdm {
        // stitched panel seams and a small heart on the back of the vest
        for s in [-1.0, 1.0] {
            for i in 0..9 {
                let z = 2.0 + 0.62 * f64::from(i);
                let p = g.line(&[(180.0 + s * 38.0, z), (180.0 + s * 38.0, z + 0.36)], 0.0);
                cuts.push(sub(Cone(p[0], p[1], 0.11, 0.11), 0.03));
            }
        }
    }
    let k = cfg.pick(0.2, 0.3);
    for s in [-1.0, 1.0] {
        trim.push(add(curve(&g.line(&[(180.0, 4.4), (180.0 + s * 17.0, 6.3), (180.0 + s * 10.0, 7.0), (180.0, 6.35)], 0.04), &[k]), 0.04));
    }
    // toggle and loop that close it
    let (q, n) = g.on(0.0, 3.6, 0.25);
    let x = basis(n, UP).0[0];
    trim.push(add(Cone(q - x * 0.75, q + x * 0.75, cfg.pick(0.27, 0.42), cfg.pick(0.27, 0.42)), 0.04));
    o.push(add(g, 0.25));
    o.extend(cuts);
    o.extend(trim);
    for s in [-1.0, 1.0] {
        // armhole
        let a = arm(cfg, s);
        let d = (a.e - a.sh).unit();
        let m = basis(d, UP);
        let ring: Vec<V3> = linspace(0.0, 330.0, 10).map(|x: f64| a.sh + d * 0.45 + (m.0[0] * x.to_radians().cos() + m.0[1] * x.to_radians().sin()) * 1.38).collect();
        // full linen sleeve, gathered over the wrist
        let c = mix(a.e, a.w, 0.62);
        o.push(add(union![0.7; Cone(a.sh, a.e, 1.28, 1.22), Sphere(a.e, 1.28), Cone(a.e, c, 1.25, 1.22), Sphere(c, 1.24)], 0.15));
        o.push(add(Cone(c, a.w, 0.85, 0.62), 0.15));
        o.push(add(hoop(mix(a.e, a.w, 0.85), a.w - a.e, 0.68, cfg.pick(0.27, 0.36)), 0.06));
        let f = (a.w - a.e).unit();
        let inside = (a.w - a.e).perp(d).unit();
        // the cloth bags in rolls over both halves of the arm
        for (p, q, d, u, w) in [(a.sh, a.e, d, 0.45, 0.35), (a.sh, a.e, d, 0.78, -0.4), (a.e, a.w, f, 0.3, 0.4), (a.e, a.w, f, 0.62, -0.3)] {
            let m = basis(d, inside);
            let line: Vec<V3> = linspace(-120.0, 120.0, 7).map(|x: f64| {
                let (n, c) = x.to_radians().sin_cos();
                mix(p, q, u) + (m.0[0] * n - m.0[1] * c) * 1.17 + d * (w * n)
            }).collect();
            o.push(add(curve(&line, &[0.2, cfg.pick(0.36, 0.42), 0.2]), 0.22));
        }
        o.extend(fleece(cfg, &ring, r * 0.95, &mut rng));
        o.extend(a.hand);
    }
    o
}

/// Shoulder, elbow and wrist of an arm, and its hand on the pipe.
struct Arm {
    sh: V3,
    e: V3,
    w: V3,
    hand: Vec<Op>,
}

fn arm(cfg: &Cfg, s: f64) -> Arm {
    let (q, d) = pipe();
    let (c, rh) = (q + d * if s > 0.0 { 3.0 } else { 5.3 }, cfg.pick(0.44, 0.52));
    let sh = trunk().p(s * 2.85, 0.1, 7.9);
    let axis = d * -s;
    let pole = girl().1 * v(s * 0.75, 0.25, -0.8);
    let mut f = (c - sh).unit();
    let (mut e, mut w, mut out) = (c, c, c);
    for _ in 0..4 {
        f = f.perp(axis).unit();
        out = axis.cross(f);
        (e, w) = two_bone(sh, c - f * 1.15 + out * (rh + 0.25), 4.7, 4.3, pole);
        f = (w - e).unit();
    }
    Arm { sh, e, w, hand: grip(cfg, c, axis, out, rh, 0.92, s) }
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = vec![
        add(l.ell([0.0, 0.2, 0.35], [1.85, 2.0, 1.95]), 0.05),
        add(l.ell([0.0, -0.6, -0.65], [1.58, 1.35, 1.5]), 0.5),
        add(l.ell([0.0, -1.35, -1.85], [0.6, 0.5, 0.42]), 0.35),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 0.98, -1.3, -0.95], [0.78, 0.68, 0.66]), 0.2)); // cheek full of breath
        o.push(sub(l.ell([s * 0.74, -2.05, 0.15], [0.55, 0.3, 0.4]), 0.2));
        o.push(add(l.ell([s * 0.74, -1.58, 0.08], [0.52, 0.34, 0.44]), 0.05));
        // shut eye: the lashes make a wide curve; brows raised high
        let arc: Vec<[f64; 3]> = linspace(-1.0, 1.0, 7).map(|u: f64| [s * (0.76 + 0.5 * u), -1.9 + 0.2 * (u + 0.15).max(0.0).powi(2), -0.2 + 0.2 * u * u]).collect();
        if cfg.fdm {
            o.push(sub(l.tube(&arc, &[0.2]), 0.03));
        } else {
            o.push(add(l.tube(&arc, &[0.1, 0.13, 0.12]), 0.03));
            for (u, z) in [(1.0, 0.0), (0.6, -0.12)] {
                let x = 0.76 + 0.5 * u;
                o.push(add(l.tube(&[[s * x, -1.76, -0.2 + 0.2 * u * u], [s * (x + 0.22), -1.68, -0.24 + z]], &[0.1, 0.08]), 0.02));
            }
        }
        o.push(add(l.tube(&[[s * 0.38, -1.78, 0.98], [s * 0.82, -1.68, 1.03], [s * 1.3, -1.42, 0.72]], &[cfg.pick(0.13, 0.2), cfg.pick(0.17, 0.24), 0.12]), 0.05));
        o.push(add(l.ell_r([s * 1.84, 0.1, -0.2], [cfg.pick(0.28, 0.42), 0.42, 0.62], rot(-10.0, 0.0, s * 20.0)), 0.1));
        if !cfg.fdm {
            o.push(sub(l.ell([s * 2.1, -0.02, -0.14], [0.16, 0.2, 0.34]), 0.05));
        }
    }
    // button nose, lips round the mouthpiece
    o.push(add(l.cone([0.0, -1.85, 0.15], [0.0, -2.12, -0.42], 0.18, 0.24), 0.14));
    o.push(add(l.sphere([0.0, -2.18, -0.5], 0.31), 0.1));
    let (q, d) = pipe();
    o.push(add(Cone(q + d * 0.1, q - d * 0.7, 0.62, 0.72), 0.15));
    o.push(add(hoop(q + d * 0.12, d, 0.42, cfg.pick(0.2, 0.26)), 0.05));

    // hair: combed back from a middle parting, two plaits, and what stood up when the hat went
    let n = if cfg.fdm { 8 } else { 13 };
    for s in [-1.0, 1.0] {
        for a in linspace(-37.0, 168.0, n) {
            // combed from the parting over each half of the head to a point above the ear, like the ribs of a shell
            let (back, up) = a.to_radians().sin_cos();
            let p: Vec<[f64; 3]> = linspace(3.0, 86.0, 6).map(|t: f64| {
                let (n, c) = t.to_radians().sin_cos();
                let dip = 0.45 * (2.0 * t.to_radians()).sin() * (-back).max(0.0);
                [s * 1.98 * n, 0.3 + 2.02 * back * c - dip, 0.32 + 2.02 * up * c]
            }).collect();
            o.push(add(l.tube(&p, &[cfg.pick(0.34, 0.52), cfg.pick(0.35, 0.52), cfg.pick(0.31, 0.46), cfg.pick(0.27, 0.42)]), cfg.pick(0.03, 0.1)));
        }
        o.push(add(l.tube(&[[s * 1.9, 0.35, 0.3], [s * 2.0, 0.75, -0.1], [s * 1.95, 0.75, -0.8]], &[0.5, 0.6, 0.62]), 0.1));
        let t = trunk();
        let p = [l.p(s * 1.95, 0.75, -0.7), l.p(s * 2.35, 0.2, -1.9), t.p(s * 2.2, -1.3, 8.6), t.p(s * 1.95, -2.35, 7.0), t.p(s * 1.75, -2.6, 5.2), t.p(s * 1.85, -2.75, 3.4)];
        o.extend(plait(cfg, &p, t.dir(s * 0.35, -1.0, 0.0), cfg.pick(0.78, 0.88)));
    }
    // locks that the hat took along, still standing
    let part: Vec<[f64; 3]> = linspace(-50.0, 150.0, 12).map(|a: f64| { let (n, c) = a.to_radians().sin_cos(); [0.0, 0.3 + 2.36 * n, 0.32 + 2.36 * c] }).collect();
    o.push(sub(l.tube(&part, &[cfg.pick(0.27, 0.36)]), cfg.pick(0.12, 0.15)));
    for (x, y, h, e) in [(-0.75, 0.9, 0.1, -0.8), (-0.4, 1.35, 0.6, -0.55), (0.55, 1.1, 0.35, 0.85)] {
        if cfg.fdm && x == -0.4 {
            continue;
        }
        o.push(add(l.tube(&[[x - 0.1, y, 2.2], [x, y, 2.55 + h * 0.5], [x + e * 0.4, y + 0.1, 2.6 + h], [x + e, y + 0.2, 2.65 + h]], &[cfg.pick(0.4, 0.58), cfg.pick(0.36, 0.55), cfg.pick(0.29, 0.52)]), 0.08));
    }
    o
}

/// Reed pipe, and the crook across her knees.
fn gear(cfg: &Cfg) -> Vec<Op> {
    let (q, d) = pipe();
    let r = cfg.pick(0.42, 0.52);
    let mut o = vec![add(Cone(q - d * 0.3, q + d * 7.0, r * 0.92, r), 0.0), add(Cone(q + d * 6.7, q + d * 8.2, r, r + 0.5), 0.12)];
    o.push(sub(Disc(q + d * 8.25, q + d * 10.0, 2.0, 0.05), 0.03));
    o.push(sub(Cone(q + d * 7.9, q + d * 9.0, cfg.pick(0.3, 0.2), cfg.pick(0.55, 0.4)), 0.05));
    for u in [1.55, 4.15, 6.7] {
        o.push(add(hoop(q + d * u, d, r, cfg.pick(0.2, 0.28)), 0.05));
    }
    let b = girl();
    let r = cfg.pick(0.5, 0.62);
    let p = [[4.7, -2.7, 10.85], [2.0, -2.9, 10.95], [-2.0, -3.2, 10.8], [-5.6, -3.5, 11.0], [-7.3, -3.6, 11.4], [-8.2, -3.6, 12.6], [-7.6, -3.6, 14.0], [-6.2, -3.6, 14.2], [-5.6, -3.6, 13.3], [-5.0, -3.6, 13.1]];
    o.push(add(b.tube(&p, &[r * 1.08, r, r, r, r, r * 0.95, r * 0.9]), 0.06));
    o.push(add(b.sphere([-5.0, -3.6, 13.15], r * 1.15), 0.08));
    for x in [-4.7, -5.1] {
        o.push(add(hoop(b.p(x, -3.43, 10.95), b.dir(1.0, 0.0, 0.0), r, cfg.pick(0.2, 0.3)), 0.05));
    }
    o
}

fn goat_head() -> Local {
    Local(at(5.3, -1.5, 17.3), rot(24.0, 7.0, -20.0), 1.0)
}
/// Frame of the hat: z out of the crown, y up along the brim to the mouth of the goat.
fn hat_frame() -> Local {
    let l = goat_head();
    let n = v(-0.42, -0.86, 0.3).unit();
    let y = UP.perp(n);
    let x = y.cross(n);
    Local(l.p(0.0, -2.75, -1.12) - y * 2.95, M3([x, y, n]), 1.0)
}

/// Straw hat with a ribbon; bites are gone from the brim beside the mouth.
fn hat(cfg: &Cfg) -> Vec<Op> {
    let h = hat_frame();
    let t = cfg.pick(0.4, 0.62);
    let mut o = vec![
        add(Disc(h.p(0.0, 0.0, -t), h.p(0.0, 0.0, t), 3.8, 0.2), 0.0),
        add(Disc(h.p(0.0, 0.0, -0.1), h.p(0.0, 0.0, 2.1), 1.95, 0.7), 0.2),
    ];
    // rows of plaited straw
    let w = cfg.pick(0.09, 0.15);
    for r in if cfg.fdm { vec![2.9] } else { vec![2.45, 2.9, 3.35] } {
        for s in [-1.0, 1.0] {
            o.push(sub(hoop(h.p(0.0, 0.0, s * (t + 0.02)), h.1 .0[2], r, w), 0.04));
        }
    }
    for r in if cfg.fdm { vec![0.8] } else { vec![0.45, 0.95] } {
        o.push(sub(hoop(h.p(0.0, 0.0, 2.12), h.1 .0[2], r, w), 0.04));
    }
    // ribbon, bow, a flower stuck in it
    for z in [0.55, 0.85] {
        o.push(add(hoop(h.p(0.0, 0.0, z), h.1 .0[2], 1.92, cfg.pick(0.24, 0.32)), 0.05));
    }
    for (x, y, e) in [(-2.0, -2.3, -0.3), (-0.95, -3.1, 0.25)] {
        o.push(add(h.tube(&[[-1.05, -1.4, 0.75], [(x - 1.05) * 0.55, (y - 1.4) * 0.55, 0.75], [x, y, t + 0.12], [x * 1.1 + e, y * 1.18, t + 0.02]], &[cfg.pick(0.27, 0.42)]), 0.06));
    }
    o.extend(flower(cfg, h.p(-1.15, -1.45, 0.95), h.dir(-0.6, -0.7, 0.75), 0.85));
    // bites: scalloped, down to the crown
    for (a, d, r) in [(30.0, 4.0, 0.95), (51.0, 3.45, 1.15), (78.0, 3.4, 1.15), (102.0, 3.9, 0.95)] {
        let (s, c) = f64::to_radians(a).sin_cos();
        o.push(sub(Cone(h.p(d * s, d * c, -2.0), h.p(d * s, d * c, 2.0), r, r), 0.05));
    }
    // straws sticking out of the edge
    if !cfg.fdm {
        for (a, r0, x, y) in [(40.0, 2.7, 0.55, 0.4), (64.0, 2.4, 0.75, 0.2), (91.0, 2.6, 0.7, -0.1)] {
            let (s, c) = f64::to_radians(a).sin_cos();
            o.push(add(h.cone([r0 * s, r0 * c, 0.0], [r0 * s + x, r0 * c + y, 0.12], 0.31, 0.29), 0.05));
        }
    }
    o
}

/// Leg from the body to the hoof through knee or hock and fetlock, with a cloven hoof on the ground at `g`.
fn leg(cfg: &Cfg, p: [V3; 4], r: [f64; 3], fwd: V3) -> Vec<Op> {
    let rr = |x: f64| cfg.pick(x, x.max(0.62));
    let g = p[3];
    let side = fwd.cross(UP);
    let fet = g + UP * 1.2 - fwd * 0.15;
    let mut o = vec![
        add(Cone(p[0], p[1], r[0], rr(r[1])), 0.7),
        add(Sphere(p[2], rr(r[2] * 1.18)), 0.1),
        add(Cone(p[1], p[2], rr(r[1]), rr(r[2])), 0.3),
        add(Cone(p[2], fet, rr(r[2]), rr(r[2] * 0.92)), 0.2),
        add(Sphere(fet, rr(r[2] * 1.12)), 0.15),
    ];
    for s in [-1.0, 1.0] {
        let c = g + side * (s * 0.36);
        o.push(add(Cone(c + UP * 0.75, c + fwd * 0.35 + UP * 0.22, 0.4, cfg.pick(0.5, 0.56)), 0.06));
    }
    o.push(sub(Cone(g + fwd * 1.1 + UP * 0.9, g + fwd * 0.95 - UP * 0.3, cfg.pick(0.13, 0.2), cfg.pick(0.13, 0.2)), 0.06));
    o
}

/// Nanny goat, her forefeet on the ledge behind the girl's shoulder.
fn goat(cfg: &Cfg) -> Vec<Op> {
    let spine = [at(6.6, 7.4, 8.4), at(6.5, 6.0, 9.2), at(6.2, 3.8, 10.0), at(5.9, 1.4, 11.4)];
    let l = goat_head();
    let mut coat = vec![
        add(Ellipsoid(spine[1], v(1.95, 2.0, 2.15), rot(-22.0, 0.0, 4.0)), 0.1),
        add(Ellipsoid(spine[2] - UP * 0.35, v(2.35, 3.1, 2.35), rot(-26.0, 0.0, 5.0)), 0.9),
        add(Ellipsoid(spine[3], v(1.85, 2.0, 2.4), rot(-24.0, 0.0, 6.0)), 0.9),
        // withers and hip bones
        add(Ellipsoid(at(5.95, 2.2, 13.0), v(0.8, 1.6, 0.8), rot(-26.0, 0.0, 5.0)), 0.7),
        add(Cone(at(5.8, 1.0, 12.4), l.p(0.0, 0.75, -0.5), 1.75, 1.15), 0.7),
    ];
    // legs: hind on the ground, fore on the rock
    let f = v(-0.12, -1.0, 0.0).unit();
    let mut limbs = Vec::new();
    for s in [-1.0, 1.0] {
        let x = 6.35 + s * 1.25;
        limbs.extend(leg(cfg, [at(6.5 + s * 1.05, 6.3, 8.6), at(x + s * 0.1, 5.3, 5.6), at(x, 7.3, 3.7), at(x, 6.9 - 0.4 * s, 0.35)], [1.75, 0.92, 0.6], f));
        let x = 5.7 + s * 1.15;
        let y = 0.1 - 0.55 * s;
        limbs.extend(leg(cfg, [at(5.9 + s * 0.95, 1.1, 11.0), at(x, 1.3, 9.2), at(x, y + 0.2, 7.4), at(x, y, LEDGE + 0.05)], [1.35, 0.82, 0.6], f));
    }
    let body = {
        let f = field(cfg, &coat, 0.2);
        let axis = [spine[0], spine[1], spine[2], spine[3], at(5.8, 0.7, 13.2), at(5.6, 0.1, 15.0), at(5.45, -0.4, 16.2)];
        // long hair parts along the back and hangs down
        pelt(cfg, &f, &axis, 0.82, (0.36, 1.3), 1771, |_, out| v(out[0] * 0.25, 0.35, -1.0), |q| q[1] > -1.2 || q[2] < 18.5)
    };
    coat.extend(limbs);
    coat.extend(body);
    // tail up
    coat.push(add(curve(&[at(6.65, 7.6, 9.6), at(6.75, 8.6, 10.7), at(6.9, 8.7, 12.0)], &[0.7, 0.75, cfg.pick(0.35, 0.5)]), 0.25));

    // head: straight nose, narrow muzzle, jaw working on the straw
    let mut o = vec![
        add(l.ell([0.0, 0.05, 0.1], [1.22, 1.45, 1.3]), 0.3),
        add(l.cone([0.0, -0.6, 0.1], [0.0, -2.5, -0.25], 1.05, 0.72), 0.3),
        add(l.ell([0.0, -2.75, -0.3], [0.78, 0.7, 0.62]), 0.2),
        add(l.cone([0.1, -0.5, -0.8], [0.3, -2.3, -1.6], 0.68, 0.5), 0.2),
        add(l.ell([0.32, -2.45, -1.65], [0.58, 0.6, 0.36]), 0.12),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 0.98, -0.75, 0.55], [0.42, 0.55, 0.46], rot(0.0, 0.0, s * -20.0)), 0.12)); // brow
        o.push(add(l.sphere([s * 1.08, -0.92, 0.4], cfg.pick(0.38, 0.42)), 0.03));
        if !cfg.fdm {
            // level slit of the pupil, lids round it
            o.push(sub(l.cone([s * 1.38, -1.25, 0.36], [s * 1.5, -0.7, 0.5], 0.11, 0.11), 0.02));
            o.push(add(l.tube(&[[s * 0.92, -1.42, 0.45], [s * 1.3, -1.1, 0.78], [s * 1.38, -0.5, 0.62]], &[0.13]), 0.04));
            o.push(sub(l.cone([s * 0.32, -3.35, 0.0], [s * 0.62, -3.2, -0.28], 0.13, 0.11), 0.04));
        }
        // ears out to the sides, a little lower at the tips
        o.push(add(l.ell_r([s * 2.15, 0.35, 0.35], [1.35, cfg.pick(0.36, 0.52), 0.62], rot(0.0, s * 14.0, s * 14.0)), 0.15));
        if !cfg.fdm {
            o.push(sub(l.ell_r([s * 2.25, -0.02, 0.32], [0.95, 0.2, 0.32], rot(0.0, s * 14.0, s * 14.0)), 0.06));
        }
        // horns: up from the brow and back in a bow, ringed
        let p: Vec<V3> = [[0.5, -0.25, 1.05], [0.68, -0.1, 2.2], [0.98, 0.55, 3.25], [1.4, 1.65, 3.75], [1.75, 2.7, 3.45]].iter().map(|q| l.p(s * q[0], q[1], q[2])).collect();
        o.push(add(curve(&p, &[0.6, 0.56, 0.5, cfg.pick(0.42, 0.5), cfg.pick(0.27, 0.48)]), 0.1));
        let q = spline(&p, 8);
        let n = if cfg.fdm { 4 } else { 8 };
        for i in 1..n {
            let j = i * (q.len() - 6) / n;
            let u = j as f64 / q.len() as f64;
            o.push(add(hoop(q[j], q[j + 1] - q[j], 0.58 - 0.2 * u, cfg.pick(0.13, 0.2)), 0.06));
        }
    }
    // forelock and beard
    for x in [-0.4, 0.0, 0.4] {
        o.push(add(l.tube(&[[x * 0.6, 0.1, 1.35], [x, -0.7, 1.4], [x * 1.4, -1.5, 0.75]], &[cfg.pick(0.32, 0.45), cfg.pick(0.32, 0.45), cfg.pick(0.24, 0.45)]), 0.08));
    }
    for (x, y, z) in [(-0.35, 0.15, 2.0), (0.0, 0.0, 2.6), (0.35, 0.2, 2.1)] {
        o.push(add(l.tube(&[[0.2 + x * 0.6, -1.55 + y, -1.7], [0.15 + x, -1.25 + y, -1.9 - z * 0.5], [0.1 + x * 1.1, -0.6 + y, -1.8 - z]], &[cfg.pick(0.4, 0.5), cfg.pick(0.36, 0.5), cfg.pick(0.25, 0.48)]), 0.08));
    }
    // collar with a bell
    let (a, b) = (at(5.62, -0.1, 14.7), at(5.45, -0.7, 16.2));
    let d = (b - a).unit();
    o.push(add(hoop(a, d, 1.62, cfg.pick(0.4, 0.5)), 0.06));
    let c = a + v(-0.35, -1.0, 0.0).perp(d).unit() * 1.95 - UP * 0.35;
    o.push(add(Cone(c, c - UP * 1.25, 0.6, 0.9), 0.06));
    o.push(add(hoop(c - UP * 1.45, UP, 0.88, cfg.pick(0.24, 0.32)), 0.04));
    coat.extend(o);
    coat
}

/// Kid curled up asleep, its chin on its forelegs.
fn kid(cfg: &Cfg) -> Vec<Op> {
    let k = Local(at(4.5, -7.0, 0.35), rot(0.0, 0.0, 28.0), 1.0);
    let mut o = vec![
        add(k.ell([0.4, 0.15, 1.05], [2.1, 1.25, 1.2]), 0.1),
        add(k.ell([1.6, -0.1, 0.95], [1.15, 1.25, 1.1]), 0.4),
        add(k.cone([-1.0, 0.0, 1.35], [-1.95, -0.55, 1.7], 0.95, 0.68), 0.35),
        // legs folded under
        add(k.tube(&[[1.8, -1.0, 0.6], [0.8, -1.6, 0.35], [-0.2, -1.5, 0.3]], &[0.6, 0.42, cfg.pick(0.4, 0.5)]), 0.12),
        add(k.tube(&[[-1.0, -0.9, 0.6], [-1.9, -1.6, 0.35], [-3.0, -1.7, 0.3]], &[0.55, 0.42, cfg.pick(0.42, 0.5)]), 0.12),
        add(k.tube(&[[2.6, 0.5, 1.2], [3.1, 0.6, 1.6], [3.3, 0.5, 2.1]], &[0.45, cfg.pick(0.42, 0.5), cfg.pick(0.28, 0.48)]), 0.12),
    ];
    let l = Local(k.p(-2.2, -0.85, 1.6), k.1 * rot(20.0, 6.0, -38.0), 0.86);
    o.push(add(l.ell([0.0, 0.0, 0.1], [0.98, 1.1, 0.95]), 0.15));
    o.push(add(l.cone([0.0, -0.7, -0.15], [0.0, -1.75, -0.45], 0.68, 0.5), 0.2));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 1.45, 0.35, -0.05], [0.95, cfg.pick(0.36, 0.66), cfg.pick(0.5, 0.62)], rot(0.0, s * 32.0, s * 14.0)), 0.12));
        o.push(add(l.cone([s * 0.4, 0.15, 0.8], [s * 0.5, 0.4, 1.45], cfg.pick(0.35, 0.64), cfg.pick(0.33, 0.62)), 0.06));
        if !cfg.fdm {
            o.push(sub(l.tube(&[[s * 0.5, -1.0, 0.22], [s * 0.82, -0.75, 0.02], [s * 0.98, -0.35, 0.22]], &[0.11]), 0.03));
            o.push(sub(l.sphere([s * 0.25, -2.3, -0.38], 0.11), 0.03));
        }
    }
    o
}

/// Edelweiss: pointed woolly petals round a cluster of heads. c: the middle, n: where it looks.
fn flower(cfg: &Cfg, c: V3, n: V3, s: f64) -> Vec<Op> {
    let m = basis(n, v(0.1, 0.3, 1.0));
    let mut o = Vec::new();
    for (i, a) in round(if cfg.fdm { 5 } else { 6 }, 0.2).enumerate() {
        let d = m.0[0] * a.cos() + m.0[1] * a.sin();
        let e = s * cfg.pick(1.15, 1.3) * if i % 2 == 0 { 1.05 } else { 0.9 };
        o.push(add(Ellipsoid(c + d * (0.6 * e), v(cfg.pick(0.38, 0.64), cfg.pick(0.36, 0.62), 0.66 * e), basis(d, n)), 0.04));
    }
    o.push(add(Ellipsoid(c + m.0[2] * 0.16, v(0.42 * s, 0.42 * s, 0.34), m), 0.04));
    if !cfg.fdm {
        for a in round(5, 0.0) {
            o.push(add(Sphere(c + m.0[2] * 0.32 + (m.0[0] * a.cos() + m.0[1] * a.sin()) * (0.32 * s), 0.17), 0.02));
        }
    }
    o
}

/// The rocks, a bag with a cheese that has been started, edelweiss and grass.
fn ledge(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (x, y, h, r, a, seed) in [
        (-3.1, 3.2, SEAT, [4.7, 4.3], -12.0, 11),
        (5.6, 0.5, LEDGE, [3.9, 3.7], 10.0, 12),
        (0.9, 5.4, 4.6, [3.4, 3.3], 40.0, 13),
        (-7.6, 5.2, 3.1, [2.6, 2.4], 20.0, 14),
        (1.0, -1.1, 2.8, [2.2, 2.0], 65.0, 15),
        (-2.2, 9.0, 2.0, [2.1, 1.5], 5.0, 16),
        (9.3, -3.6, 1.4, [1.4, 1.2], 30.0, 18),
        (-0.4, -9.2, 0.9, [1.3, 1.0], 80.0, 19),
    ] {
        // cut level: a seat and a foothold need a flat top
        let c = at(x, y, -0.2);
        let block = Cuboid(c, v(6.0, 6.0, h + 0.2), 0.1, rot(1.5, -1.5, 0.0));
        o.push(add(Clip(boulder(c, v(r[0], r[1], 1.45 * h), rot(0.0, 0.0, a), seed), block, 0.25), 0.1));
    }
    // satchel leaning on the seat, its flap thrown back; the cheese looks out
    let k = Local(at(-9.0, -2.2, 0.3), rot(-9.0, 4.0, -38.0), 1.0);
    let cheese = |z: f64| k.p(0.0, z, 3.0);
    o.push(add(k.cuboid([0.0, 0.0, 1.35], [1.85, 0.95, 1.35], 0.55), 0.1));
    o.push(add(k.ell([0.0, -0.3, 0.9], [1.8, 1.0, 0.95]), 0.3));
    o.push(add(union![0.02; Disc(cheese(-0.55), cheese(cfg.pick(0.55, 0.9)), 1.45, 0.2)], 0.03));
    let w = cfg.pick(0.24, 0.36);
    o.push(add(k.tube(&[[-1.75, -0.85, 2.45], [0.0, -1.0, 2.3], [1.75, -0.85, 2.45]], &[w]), 0.06));
    o.push(add(k.tube(&[[-1.75, 0.85, 2.6], [0.0, 1.05, 2.75], [1.75, 0.85, 2.6]], &[w * 1.6]), 0.12));
    // the slice that is gone, seen from the front
    let (c, y) = (cheese(-0.9), k.1 .0[1]);
    for a in if cfg.fdm { vec![34.0] } else { vec![24.0, 44.0] } {
        let (s, co) = f64::to_radians(a).sin_cos();
        let d = k.1 * v(s, 0.0, co);
        o.push(sub(Cuboid(c + d * 1.45 + y * 0.9, v(cfg.pick(0.24, 0.3), 1.6, 1.15), 0.05, M3([d.cross(y) * -1.0, y, d])), 0.02));
    }
    if !cfg.fdm {
        for (x, z, r) in [(-0.75, 3.4, 0.2), (-0.25, 3.9, 0.15), (-0.1, 3.15, 0.14)] {
            o.push(sub(k.sphere([x, -0.62, z], r), 0.03));
        }
        for i in 0..7 {
            let x = -1.35 + 0.42 * f64::from(i);
            o.push(sub(k.cone([x, -1.18, 1.95], [x + 0.2, -1.2, 1.95], 0.1, 0.1), 0.02));
        }
    }
    // strap over the ground
    o.push(add(curve(&[k.p(1.75, 0.0, 2.3), k.p(2.5, -0.8, 1.2), k.p(2.3, -1.9, 0.15), k.p(0.8, -2.5, 0.05), k.p(-0.9, -2.2, 0.1), k.p(-1.9, -0.6, 0.6)], &[cfg.pick(0.36, 0.58)]), 0.15));

    // edelweiss
    for (x, y, z, n, s) in [(0.9, -8.3, 0.9, v(-0.1, -0.7, 0.8), 1.1), (0.3, -6.6, 1.35, v(-0.3, -0.6, 0.8), 1.0), (-1.6, -7.2, 0.9, v(0.2, -0.7, 0.9), 0.95), (8.6, -5.4, 1.1, v(0.3, -0.6, 0.8), 1.0), (-9.6, 2.8, 1.2, v(-0.7, -0.4, 0.7), 1.05), (2.5, 9.4, 1.2, v(0.2, 0.7, 0.8), 1.1), (0.7, -1.9, 3.1, v(0.0, -0.7, 0.7), 0.95)] {
        let c = at(x, y, z);
        let foot = c - n.unit() * 0.4 - UP * (z.min(1.4) + 0.2);
        o.push(add(Cone(foot, c, cfg.pick(0.42, 0.62), cfg.pick(0.32, 0.52)), 0.12));
        o.extend(flower(cfg, c, n.unit(), s));
    }
    // grass at the foot of the rocks
    let mut rng = Rng::new(41);
    for (x, y) in [(-6.6, -7.0), (-10.4, 1.0), (-5.2, 8.6), (9.9, 2.2)] {
        for i in 0..if cfg.fdm { 2 } else { 3 } {
            let a = 2.1 * f64::from(i) + rng.uniform(-0.3, 0.3);
            let d = v(a.cos(), a.sin(), 0.0);
            let (p, h) = (at(x, y, 0.1) + d * 0.3, rng.uniform(1.5, 2.4));
            o.push(add(curve(&[p, p + UP * (h * 0.6) + d * 0.15, p + UP * h + d * 0.65], &[cfg.pick(0.5, 0.68), cfg.pick(0.44, 0.62), cfg.pick(0.29, 0.5)]), 0.15));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (big, small) = (Noise2::new(3.6, 1771), Noise2::new(1.0, 71));
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| {
        let h = 1.4 + 1.1 * big.at(x, y);
        0.22 * (h.floor() + ((h - h.floor()) / 0.2).min(1.0)) + 0.1 * small.at(x, y)
    })];
    ops.extend(ledge(cfg));
    ops.extend(kid(cfg));
    // the hat first: its bites and grooves must not cut the goat
    ops.extend(hat(cfg));
    ops.extend(goat(cfg));
    ops.extend(legs(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(gear(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}
