//! Umbrella Maker (#1816), Medium NPC, 25 mm base: he has just painted an eye on his latest paper umbrella, and the
//! umbrella has woken up. It licks his face like a puppy; he pushes it away with one hand and holds the wet brush clear
//! with the other. The folded umbrella on the mat, painted earlier, looks on.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::person::open_hand;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere, Tube};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;

/// The man, kneeling, turned toward the umbrella; the origin is on the mat under his pelvis.
fn man() -> Local {
    Local(at(-4.9, 2.9, 0.0), rot(0.0, 0.0, 46.0), 1.0)
}
/// Trunk from the pelvis up, leaning back from the tongue.
fn trunk() -> Local {
    let b = man();
    Local(b.p(0.0, 0.3, 3.2), b.1 * rot(-9.0, -5.0, 0.0), 1.06)
}
fn head_frame() -> Local {
    let t = trunk();
    Local(t.p(0.0, -0.6, 11.5), man().1 * rot(-6.0, -13.0, -26.0), 1.02)
}

/// Radius of the open umbrella and the height of its cone.
const R: f64 = 7.4;
const RISE: f64 = 2.9;

/// Frame of the open umbrella: z out of the crown, y up, the origin in the middle of the rim.
fn open() -> Local {
    Local(at(6.0, 1.5, 7.15), basis(v(-0.56, -0.78, 0.22).unit(), UP), 1.0)
}
fn ribs(cfg: &Cfg) -> f64 {
    cfg.pick(14.0, 10.0)
}
/// Middle of the paper over a point of the rim plane: straight ribs, the paper sags between them.
fn paper(n: f64, x: f64, y: f64) -> f64 {
    let r = x.hypot(y);
    let u = r / R;
    let sag = 0.5 - 0.5 * (n * x.atan2(y)).cos();
    RISE * (1.0 - 0.85 * u - 0.15 * u * u) - 0.42 * u * sag
}
/// Point `out` mm above the paper.
fn on(cfg: &Cfg, x: f64, y: f64, out: f64) -> V3 {
    open().p(x, y, paper(ribs(cfg), x, y) + cfg.pick(0.48, 0.7) + out)
}

fn umbrella(cfg: &Cfg) -> Vec<Op> {
    let u = open();
    let (n, t) = (ribs(cfg), cfg.pick(0.48, 0.7));
    let e = u.1.extent(v(R + 0.4, R + 0.4, RISE + 1.5));
    let sheet = move |p: V3| {
        let q = u.1.inv(p - u.0);
        let (x, y) = (q[0], q[1]);
        let rim = R - 0.38 * (0.5 - 0.5 * (n * x.atan2(y)).cos());
        crate::sdf::smax(((q[2] - paper(n, x, y)).abs() - t) * 0.92, x.hypot(y) - rim, 0.2)
    };
    let mut o = vec![add(Func(sheet, u.0 - e, u.0 + e), 0.0)];
    // the paper is folded over a thread at the rim
    let hem: Vec<V3> = linspace(0.0, TAU, 141).map(|a: f64| {
        let r = R - 0.28 - 0.38 * (0.5 - 0.5 * (n * a).cos());
        u.p(r * a.sin(), r * a.cos(), paper(n, r * a.sin(), r * a.cos()))
    }).collect();
    o.push(add(Tube::new(&hem, &[cfg.pick(0.56, 0.84); 141], true), 0.15));
    // shaft, runner and crown
    let w = cfg.pick(0.52, 0.72);
    o.push(add(u.cone([0.0, 0.0, 2.5], [0.0, 0.0, -7.2], w, w), 0.1));
    o.push(add(Disc(u.p(0.0, 0.0, -1.9), u.p(0.0, 0.0, -3.2), w + 0.5, 0.15), 0.08));
    for z in [-5.2, -5.7, -6.2] {
        o.push(add(hoop(u.p(0.0, 0.0, z), u.1 .0[2], w, cfg.pick(0.2, 0.28)), 0.05));
    }
    for i in 0..n as usize {
        let (s, c) = (TAU * i as f64 / n).sin_cos();
        let q = |r: f64, d: f64| [r * s, r * c, paper(n, r * s, r * c) + d];
        // rib under the paper, its line on top, the tip beyond the rim, the spreader to the runner
        o.push(add(u.cone(q(0.8, -t - 0.05), q(R - 0.2, -t - 0.05), cfg.pick(0.3, 0.45), cfg.pick(0.3, 0.45)), 0.08));
        o.push(add(u.cone(q(1.2, t), q(R - 0.1, t), cfg.pick(0.17, 0.26), cfg.pick(0.17, 0.26)), 0.12));
        o.push(add(u.sphere(q(R + 0.02, 0.0), cfg.pick(0.52, 0.74)), 0.12));
        if !cfg.fdm || i % 2 == 0 {
            let k = cfg.pick(0.32, 0.56);
            o.push(add(u.cone([0.7 * s, 0.7 * c, -2.5], q(R * 0.6, -t), k, k), 0.1));
        }
    }
    // paint: two lines round the paper
    if !cfg.fdm {
        for r in [0.8, 0.88] {
            let l: Vec<V3> = linspace(0.0, TAU, 113).map(|a: f64| on(cfg, R * r * a.sin(), R * r * a.cos(), 0.02)).collect();
            o.push(sub(Tube::new(&l, &[0.1; 113], true), 0.04));
        }
    }

    // the crown is its nose: a paper cap, tied, with a frill
    let top = RISE + t;
    o.push(add(u.cone([0.0, 0.0, top - 0.7], [0.0, 0.0, top + 0.75], 1.25, 0.72), 0.15));
    o.push(add(hoop(u.p(0.0, 0.0, top + 0.45), u.1 .0[2], 0.74, cfg.pick(0.2, 0.3)), 0.04));
    o.push(add(u.ell([0.0, 0.0, top + 1.2], [0.82, 0.82, 0.55]), 0.08));

    // eye, wide open, turned to his face
    let c = [-0.1, 3.75, paper(n, 0.0, 3.75) + 0.35];
    o.push(add(u.ell(c, [2.35, 2.1, 1.2]), 0.35));
    let ball = u.p(c[0], c[1], c[2] + 0.45);
    o.push(add(Sphere(ball, 1.62), 0.05));
    let look = (head_frame().0 - ball).unit();
    let look = (look + u.1 .0[2] * 0.75).unit();
    o.push(sub(hoop(ball + look * 1.33, look, 1.0, cfg.pick(0.13, 0.17)), 0.04));
    o.push(sub(Sphere(ball + look * 1.72, cfg.pick(0.62, 0.62)), 0.05));
    for (h, r) in [(1.0, cfg.pick(0.36, 0.46)), (-1.0, cfg.pick(0.28, 0.4))] {
        let lid: Vec<[f64; 3]> = linspace(-90.0, 90.0, 9).map(|a: f64| {
            let (s, co) = a.to_radians().sin_cos();
            [c[0] + 1.95 * s, c[1] + h * 1.45 * co, c[2] + 1.35 - 0.6 * s.abs()]
        }).collect();
        o.push(add(u.tube(&lid, &[r * 0.8, r, r, r * 0.8]), 0.08));
    }
    // painted lashes
    for a in if cfg.fdm { vec![-48.0, 0.0, 48.0] } else { vec![-60.0, -30.0, 0.0, 30.0, 60.0] } {
        let (s, co) = f64::to_radians(a).sin_cos();
        let q = |r: f64, d: f64| u.p(c[0] + (1.95 + r) * s, c[1] + (1.5 + r) * co, 0.0) + u.1 .0[2] * (paper(n, c[0] + (1.95 + r) * s, c[1] + (1.5 + r) * co) + t + d);
        o.push(add(Cone(q(-0.1, 0.4), q(1.15, 0.05), cfg.pick(0.27, 0.42), cfg.pick(0.2, 0.36)), 0.08));
    }

    // grin
    let lip = |s: f64, dy: f64, d: f64| {
        let (x, y) = (3.1 * s, -4.0 + 1.35 * s * s + dy * (1.0 - s * s));
        [x, y, paper(n, x, y) + t + d]
    };
    o.push(add(u.tube(&linspace(-0.95, 0.95, 9).map(|s| lip(s, -0.1, 0.0)).collect::<Vec<_>>(), &[0.5, 1.15, 1.15, 0.5]), 0.3));
    o.push(sub(u.tube(&linspace(-0.85, 0.85, 9).map(|s| lip(s, -0.1, 1.05)).collect::<Vec<_>>(), &[0.25, 0.72, 0.72, 0.25]), 0.08));
    for dy in [0.85, -1.05] {
        o.push(add(u.tube(&linspace(-1.0, 1.0, 9).map(|s| lip(s, dy, 0.55 - 0.3 * s * s)).collect::<Vec<_>>(), &[cfg.pick(0.32, 0.44)]), 0.1));
    }
    if !cfg.fdm {
        for s in [-0.62, 0.62] {
            let q = lip(s, 0.5, 0.45);
            o.push(add(u.cone(q, [q[0], q[1] - 0.62, q[2] + 0.1], 0.34, 0.27), 0.04));
        }
    }
    o
}

/// The tongue: out of the grin, down, and up over his cheek to the temple.
fn tongue_ops(cfg: &Cfg) -> Vec<Op> {
    let (u, l) = (open(), head_frame());
    let p = [u.p(0.0, -3.6, 1.2), u.p(-0.1, -4.0, 3.2), at(2.3, -3.7, 3.9), at(0.7, -3.6, 6.3), at(-0.6, -1.9, 9.6), l.p(2.7, -1.75, -2.6), l.p(1.95, -1.5, -0.75), l.p(2.12, -0.95, 0.75), l.p(2.0, -0.6, 1.75)];
    let q = spline(&p, 7);
    let m = q.len();
    let (s0, s1) = (u.1 .0[0], l.dir(-0.25, -1.0, 0.0));
    let mut o = Vec::new();
    for k in [-1.0, 0.0, 1.0] {
        let line: Vec<V3> = q.iter().enumerate().map(|(i, &c)| {
            let t = i as f64 / (m - 1) as f64;
            let w = 0.98 * interp(t, &[(0.0, 1.0), (0.55, 1.0), (0.8, 1.15), (0.93, 0.9), (1.0, 0.45)]);
            c + mix(s0, s1, (t * 1.15).min(1.0)).unit() * (k * w)
        }).collect();
        let r: Vec<f64> = linspace(0.0, 1.0, m).map(|t| interp(t, &[(0.0, 0.68), (0.6, 0.62), (0.9, 0.6), (1.0, 0.5)]) * if k == 0.0 { 0.84 } else { 1.0 }).collect();
        o.push(add(Tube::new(&line, &r, true), if k == -1.0 { 0.08 } else { 0.25 }));
    }
    // drops of spit
    o.push(add(Cone(q[m / 3] - UP * 0.3, q[m / 3] - UP * 1.5, cfg.pick(0.32, 0.5), cfg.pick(0.42, 0.56)), 0.12));
    o
}

fn legs(cfg: &Cfg) -> Vec<Op> {
    let b = man();
    let mut o = vec![add(b.ell([0.0, 0.5, 3.3], [3.0, 2.5, 2.1]), 0.1)];
    for s in [-1.0, 1.0] {
        o.push(add(union![0.7; b.cone([s * 1.4, 0.2, 3.2], [s * 2.15, -5.0, 2.0], 1.95, 1.55), b.cone([s * 2.15, -4.9, 1.2], [s * 1.6, 1.0, 0.9], 1.35, 1.15)], 0.5));
        // bare foot, sole up
        o.push(add(b.cone([s * 1.5, 1.2, 0.95], [s * 1.25, 3.3, 0.85], 0.88, 0.95), 0.2));
        o.push(add(b.cone([s * 1.2, 3.2, 0.7], [s * 1.0, 4.4, 0.5], 0.8, 0.72), 0.3));
        for i in 0..cfg.pick(5.0, 3.0) as usize {
            let x = s * 1.0 + s * cfg.pick(0.36, 0.62) * (i as f64 - cfg.pick(2.0, 1.0));
            o.push(add(b.sphere([x, 5.05 - 0.05 * (i as f64), 0.42], cfg.pick(0.3, 0.46) + if i == 0 { 0.08 } else { 0.0 }), 0.06));
        }
    }
    // kimono drawn over the lap, open between the knees
    o.push(add(union![1.2; b.cone([-1.6, -3.8, 2.6], [1.6, -3.8, 2.6], 1.15, 1.15), b.ell([0.0, -1.8, 3.0], [2.6, 2.6, 1.8])], 0.6));
    let r = cfg.pick(0.3, 0.46);
    o.push(add(b.tube(&[[0.35, -2.4, 4.85], [0.6, -4.2, 4.1], [0.7, -5.35, 2.7], [0.9, -5.5, 1.0], [1.3, -5.7, 0.2]], &[r]), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(b.tube(&[[s * 0.9, -6.2, 0.2], [s * 2.4, -6.35, 0.2], [s * 3.5, -5.2, 0.2], [s * 3.4, -2.0, 0.2], [s * 3.0, 0.8, 0.2], [s * 2.2, 2.0, 0.6]], &[r * 1.3]), 0.35));
        // folds from the hip to the knee
        for (x0, z0, x1, z1) in [(2.2, 5.0, 2.4, 3.5), (2.9, 4.1, 3.5, 2.5), (3.1, 2.9, 3.6, 1.5)] {
            o.push(sub(b.tube(&[[s * x0, -0.6, z0], [s * (x0 + x1) * 0.52, -2.4, (z0 + z1) * 0.5 - 0.05], [s * x1, -4.4, z1]], &[0.12, cfg.pick(0.23, 0.3), 0.12]), 0.2));
        }
    }
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let g = Gown {
        rows: vec![[0.2, 2.75, 2.35, 0.0, 0.1], [2.2, 2.6, 2.2, 0.0, -0.1], [4.4, 2.75, 2.15, 0.0, -0.05], [6.6, 3.05, 2.15, 0.0, 0.0], [8.3, 2.7, 1.8, 0.0, 0.15], [9.3, 1.55, 1.25, 0.0, 0.2]],
        folds: |a: f64, z: f64| 0.05 * (5.0 * a + 0.8 * z).cos() * ((z - 3.0) / 2.0).clamp(0.0, 1.0) * ((8.5 - z) / 2.0).clamp(0.0, 1.0),
        frame: t,
    };
    let mut o = vec![
        add(Cone(t.p(0.0, 0.2, 8.0), l.p(0.0, 0.35, -1.0), 1.25, 1.08), 0.3),
        add(t.cone([-2.45, 0.1, 7.9], [2.45, 0.1, 7.9], 1.3, 1.3), 0.5),
    ];
    let mut trim = Vec::new();
    // bare chest between the collars, the left one on top
    trim.push(sub(curve(&g.line(&[(0.0, 9.2), (0.0, 7.8), (-2.0, 6.4)], 0.25), &[0.75, 0.55, 0.2]), 0.12));
    let w = cfg.pick(0.4, 0.52);
    for line in [[(-150.0, 9.35), (-62.0, 9.2), (-27.0, 7.6), (-6.0, 6.2), (10.0, 5.0)].as_slice(), [(150.0, 9.35), (62.0, 9.2), (27.0, 7.6), (0.0, 5.4), (-32.0, 3.4)].as_slice()] {
        trim.push(add(curve(&g.line(line, 0.12), &[w]), 0.05));
        let outer: Vec<(f64, f64)> = line.iter().map(|&(a, z)| (a + if line[0].0 < 0.0 { -13.0 } else { 13.0 } * f64::from(u8::from(z < 9.0)), z - 0.25)).collect();
        trim.push(add(curve(&g.line(&outer, 0.08), &[w * 0.95]), 0.08));
    }
    // the cloth pulls from the sash up to the cord
    for (a0, a1, z1) in [(-55.0, -38.0, 6.6), (-82.0, -70.0, 5.2), (48.0, 40.0, 6.4), (75.0, 66.0, 5.3), (128.0, 142.0, 5.6), (-128.0, -142.0, 5.6), (160.0, 168.0, 6.2), (-163.0, -170.0, 6.0)] {
        trim.push(sub(curve(&g.line(&[(a0, 3.1), (a0 * 0.4 + a1 * 0.6, 4.5), (a1, z1)], 0.06), &[cfg.pick(0.27, 0.34), 0.22, 0.1]), 0.22));
    }
    // sash of three turns, knotted behind
    for z in [1.35, 2.05, 2.75] {
        trim.push(add(g.band(0.0, 360.0, z, 0.08, 0.46), 0.05));
    }
    let k = g.on(180.0, 2.1, 0.5).0;
    trim.push(add(Ellipsoid(k, v(0.8, 0.65, 0.7), t.1), 0.1));
    for s in [-1.0, 1.0] {
        let q = |x: f64, y: f64, z: f64| k + t.1 * v(s * x, y, z);
        trim.push(add(curve(&[q(0.2, 0.0, 0.1), q(1.3, 0.25, 0.75), q(1.9, 0.1, 0.1), q(1.1, 0.0, -0.2), q(0.2, 0.0, 0.0)], &[cfg.pick(0.36, 0.5)]), 0.08));
        trim.push(add(curve(&[q(0.2, 0.0, -0.2), q(0.7, 0.2, -1.2), q(0.9, 0.15, -2.1)], &[cfg.pick(0.4, 0.52)]), 0.1));
        // the cord that ties the sleeves back: round each shoulder, crossed behind
        trim.push(add(curve(&g.line(&[(s * 40.0, 9.0), (s * 47.0, 7.6), (s * 62.0, 6.2), (s * 90.0, 5.4), (s * 130.0, 5.9), (180.0, 7.1), (180.0 + s * 38.0, 8.6), (180.0 + s * 55.0, 9.2)], 0.2), &[cfg.pick(0.3, 0.44)]), 0.05));
    }
    o.push(add(g, 0.25));
    o.extend(trim);

    // right arm: the brush held clear
    let c = at(-10.1, -2.0, 14.0);
    let tip = v(-0.25, -0.35, 1.0).unit();
    let sh = t.p(-3.0, 0.1, 7.8);
    let rh = cfg.pick(0.42, 0.55);
    let axis = tip * -1.0;
    let mut f = (c - sh).unit();
    let (mut e, mut wr, mut out) = (c, c, c);
    for _ in 0..4 {
        f = f.perp(axis).unit();
        out = axis.cross(f);
        (e, wr) = two_bone(sh, c - f * 1.2 + out * (rh + 0.25), 4.7, 4.3, v(-0.12, -0.5, -1.0));
        f = (wr - e).unit();
    }
    o.extend(sleeved(cfg, sh, e, wr));
    o.extend(grip(cfg, c, axis, out, rh, 1.0, -1.0));
    o.push(add(Cone(c - tip * 3.0, c + tip * 3.6, rh * 0.9, rh), 0.03));
    o.push(add(hoop(c + tip * 3.5, tip, rh, cfg.pick(0.2, 0.28)), 0.04));
    o.push(add(curve(&[c + tip * 3.4, c + tip * 4.4, c + tip * 5.5, c + tip * 6.3 + v(0.25, 0.0, -0.1)], &[rh * 1.05, rh * 1.6, rh * 1.15, cfg.pick(0.28, 0.5)]), 0.05));

    // left arm: palm against the brow of the umbrella
    let u = open();
    let palm = u.1 .0[2] * -1.0;
    let sh = t.p(3.0, 0.1, 7.8);
    let c = on(cfg, -3.3, 4.6, cfg.pick(0.45, 0.4));
    let fwd = u.dir(0.12, 1.0, -0.25);
    let (e, wr) = two_bone(sh, c - fwd * 1.35 + palm * -0.35, 4.7, 4.3, v(0.0, 0.5, -1.0));
    o.extend(sleeved(cfg, sh, e, wr));
    o.push(add(Cone(wr, c - fwd * 0.3, 0.6, 0.5), 0.15));
    o.extend(open_hand(cfg, c, fwd, palm, 1.0, 0.25, 0.32, true));
    o
}

/// Arm with the sleeve tied up above the elbow, the forearm bare.
fn sleeved(cfg: &Cfg, sh: V3, e: V3, w: V3) -> Vec<Op> {
    let d = (e - sh).unit();
    let c = mix(sh, e, 0.72);
    let mut o = vec![
        add(union![0.6; Sphere(sh, 1.42), Cone(sh, c, 1.4, 1.55)], 0.3),
        add(Cone(c, e, 0.95, 0.88), 0.1),
        add(union![0.4; Cone(e, w, 0.86, 0.62), Ellipsoid(mix(e, w, 0.3), v(0.95, 0.95, 1.5), basis(w - e, UP))], 0.2),
        add(hoop(c + d * 0.12, d, 1.32, cfg.pick(0.34, 0.45)), 0.08),
    ];
    // the bunched cloth hangs a little and falls in rolls
    let m = basis(d, UP * -1.0);
    o.push(add(Ellipsoid(c + m.0[1] * 0.75 - d * 0.5, v(1.0, 1.1, 1.1), m), 0.4));
    for (t, tilt) in [(0.18, 0.35), (0.42, -0.35)] {
        let line: Vec<V3> = linspace(-130.0, 130.0, 8).map(|x: f64| {
            let (n, c) = x.to_radians().sin_cos();
            mix(sh, e, t) + (m.0[0] * n - m.0[1] * c) * 1.4 + d * (tilt * n)
        }).collect();
        o.push(add(curve(&line, &[0.2, cfg.pick(0.34, 0.42), 0.2]), 0.22));
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Grit, (0.08, 0.0), (0.35, 0.42), 0.0);
    // the left eye squeezed shut under the tongue
    o.push(add(l.ell([0.76, -1.82, 0.05], [0.62, 0.42, 0.52]), 0.1));
    o.push(sub(l.tube(&[[0.3, -2.3, -0.02], [0.75, -2.32, -0.16], [1.25, -2.0, 0.06]], &[cfg.pick(0.12, 0.17)]), 0.05));
    // brows: one up, one down
    let r = cfg.pick(0.23, 0.32);
    o.push(add(l.tube(&[[-0.3, -2.05, 0.72], [-0.8, -2.0, 1.08], [-1.4, -1.6, 0.85]], &[r, r, r * 0.8]), 0.05));
    o.push(add(l.tube(&[[0.28, -2.12, 0.5], [0.8, -2.08, 0.58], [1.4, -1.65, 0.7]], &[r, r, r * 0.8]), 0.05));
    // hair drawn back over the ears into a topknot
    let knot = [0.0, 1.35, 2.35];
    let n = if cfg.fdm { 13 } else { 21 };
    for i in 0..n {
        let a = TAU * (i as f64 + 0.5) / n as f64;
        let (s, c) = a.sin_cos();
        // hairline: above the brow in front, at the neck behind
        let front = (0.5 + 0.5 * c).powf(1.5);
        let z = -0.75 + 2.05 * front;
        let (x, y) = (1.95 * s, 0.15 - 2.0 * c);
        let k = (1.0 - ((z - 0.35) / 2.1).powi(2)).max(0.1).sqrt();
        let h = [x * k, y * k, z];
        let mid: Vec<[f64; 3]> = [0.35, 0.7].iter().map(|&t: &f64| {
            let q = v(h[0] + (knot[0] - h[0]) * t, h[1] + (knot[1] - 0.2 - h[1]) * t - 0.15, h[2] + (knot[2] - h[2]) * t - 0.35);
            let q = q.unit() * 2.18;
            [q[0], q[1] + 0.12, q[2] + 0.3]
        }).collect();
        let w = cfg.pick(0.34, 0.5);
        o.push(add(l.tube(&[h, mid[0], mid[1], [knot[0], knot[1], knot[2] - 0.2]], &[w * 0.85, w, w, w]), cfg.pick(0.05, 0.12)));
    }
    o.push(add(l.cone([0.0, 1.2, 2.2], [0.0, 1.6, 3.0], 0.6, 0.5), 0.1));
    o.push(add(hoop(l.p(0.0, 1.55, 2.85), l.dir(0.0, 0.45, 0.9), 0.52, cfg.pick(0.22, 0.32)), 0.04));
    for x in if cfg.fdm { vec![-0.3, 0.3] } else { vec![-0.42, 0.0, 0.42] } {
        // folded forward over the crown
        o.push(add(l.tube(&[[x * 0.6, 1.62, 2.9], [x, 1.55, 3.55], [x * 1.25, 0.75, 3.7], [x * 1.45, -0.25, 3.15]], &[0.42, 0.5, 0.52, cfg.pick(0.36, 0.5)]), 0.06));
    }
    // twisted headband, knotted over the right temple
    let q = |a: f64, r: f64, d: f64| { let (s, c) = a.sin_cos(); l.p((2.0 + r) * s, 0.12 - (2.13 + r) * c, 1.32 + 0.3 * c + d) };
    let turns = cfg.pick(11.0, 7.0);
    for h in [0.0, TAU / 2.0] {
        let line: Vec<V3> = linspace(0.0, TAU, 121).map(|a: f64| q(a, 0.12 + 0.2 * (turns * a + h).cos(), 0.24 * (turns * a + h).sin())).collect();
        o.push(add(Tube::new(&line, &[cfg.pick(0.27, 0.38); 121], true), 0.04));
    }
    let a = -0.55;
    o.push(add(Sphere(q(a, 0.42, 0.0), 0.52), 0.06));
    for (da, dz) in [(-0.4, 0.45), (-0.3, -0.75)] {
        o.push(add(curve(&[q(a, 0.4, 0.0), q(a + da * 0.6, 0.62, dz * 0.7), q(a + da, 0.5, dz * 1.1)], &[0.36, 0.42, cfg.pick(0.34, 0.48)]), 0.06));
    }
    // spare brush behind the right ear
    let r = cfg.pick(0.27, 0.42);
    o.push(add(l.cone([-2.08, 1.6, 0.62], [-2.1, -2.0, 0.42], r, r * 0.95), 0.06));
    o.push(add(l.tube(&[[-2.08, 1.5, 0.62], [-2.06, 2.2, 0.66], [-2.0, 3.1, 0.62]], &[r, r * 1.5, cfg.pick(0.24, 0.45)]), 0.05));
    o
}

/// Folded umbrella on the mat, one eye open. Frame: z from the crown to the rim.
fn folded(cfg: &Cfg) -> Vec<Op> {
    let (a, b) = (at(-6.6, -8.1, 1.25), at(3.4, -9.3, 1.75));
    let ax = (b - a).unit();
    let len = (b - a).len();
    let u = Local(a, basis(ax, v(0.0, -1.0, 0.75)), 1.0);
    let n = cfg.pick(12.0, 8.0);
    let rad = move |z: f64| interp(z, &[(0.0, 0.85), (1.5, 1.25), (len, 1.8)]);
    let amp = cfg.pick(0.13, 0.2);
    let e = u.1.extent(v(2.3, 2.3, len / 2.0 + 0.3));
    let m = mix(a, b, 0.5);
    let shape = move |p: V3| {
        let q = u.1.inv(p - u.0);
        let r = q[0].hypot(q[1]);
        let d = r - rad(q[2].clamp(0.0, len)) - amp * (n * q[0].atan2(q[1])).cos();
        crate::sdf::smax(d * 0.85, (q[2] - len).max(-q[2]), 0.25)
    };
    let mut o = vec![add(Func(shape, m - e, m + e), 0.08)];
    let w = cfg.pick(0.5, 0.7);
    // handle, crown and the paper ring that keeps it shut
    o.push(add(u.cone([0.0, 0.0, len - 1.0], [0.0, -0.5, len + 2.7], w, w), 0.08));
    o.push(add(u.cone([0.0, 0.0, 0.3], [0.0, 0.0, -0.55], 0.95, 0.6), 0.08));
    o.push(add(hoop(u.p(0.0, 0.0, 7.7), ax, rad(7.7) + 0.05, cfg.pick(0.32, 0.42)), 0.06));
    // eye: peeping under a half-shut lid
    let c = u.p(0.0, rad(4.4) - 0.35, 4.4);
    let f = u.1 .0[1];
    let (s, up) = (ax, ax.cross(f) * if ax.cross(f)[2] > 0.0 { 1.0 } else { -1.0 });
    o.push(add(Ellipsoid(c, v(0.95, 0.85, 1.35), M3([up.cross(s) * -1.0, up, s])), 0.12));
    o.push(add(Sphere(c + f * 0.2, 0.92), 0.04));
    o.push(sub(Sphere(c + f * 1.12 - up * 0.12, cfg.pick(0.26, 0.32)), 0.03));
    if !cfg.fdm {
        o.push(sub(hoop(c + f * 0.95 - up * 0.1, f, 0.52, 0.09), 0.03));
    }
    let arc = |h: f64, d: f64| -> Vec<V3> { linspace(-1.0, 1.0, 7).map(|t: f64| c + s * (1.15 * t) + up * (h * (1.0 - t * t)) + f * (d - 0.55 * t * t)).collect() };
    o.push(add(curve(&arc(0.6, 0.98), &[cfg.pick(0.25, 0.42)]), 0.06));
    o.push(add(curve(&arc(-0.72, 0.8), &[cfg.pick(0.2, 0.36)]), 0.06));
    o
}

/// Paste pot, paint dishes, the holder of the shaft, a bundle of split bamboo.
fn shop(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    // pot with a broad paste brush standing in it
    let p = at(-9.1, -4.2, 0.0);
    o.push(add(Ellipsoid(p + UP * 1.0, v(1.75, 1.75, 1.35), M3::ID), 0.1));
    o.push(add(Disc(p - UP * 0.1, p + UP * 2.5, 1.35, 0.15), 0.2));
    o.push(add(hoop(p + UP * 2.4, UP, 1.32, cfg.pick(0.34, 0.55)), 0.06));
    o.push(sub(Disc(p + UP * 2.05, p + UP * 3.5, cfg.pick(1.04, 0.85), 0.1), 0.05));
    let d = v(-0.35, 0.1, 1.0).unit();
    let r = cfg.pick(0.42, 0.6);
    o.push(add(Cone(p + UP * 1.6 + v(0.35, 0.0, 0.0), p + v(0.35, 0.0, 1.6) + d * 4.2, r, r), 0.08));
    o.push(add(Cone(p + v(-0.6, -1.4, 2.3), p + v(-0.62, -1.62, 1.1), cfg.pick(0.3, 0.45), cfg.pick(0.4, 0.5)), 0.12)); // run of paste
    // dishes of paint, one tipped over with a puddle
    let dish = |c: V3, n: V3, r: f64, o: &mut Vec<Op>| {
        o.push(add(union![0.1; Disc(c, c + n * 0.75, r, 0.2)], 0.05));
        o.push(sub(Ellipsoid(c + n * 1.0, v(r * 0.76, r * 0.76, 0.55), basis(n, v(0.1, 1.0, 0.1))), 0.05));
    };
    dish(at(-5.3, -5.2, -0.05), UP, 1.25, &mut o);
    o.push(add(Ellipsoid(at(-2.0, -5.1, 0.05), v(1.6, 0.95, 0.3), rot(0.0, 0.0, -15.0)), 0.1));
    o.push(add(Ellipsoid(at(-0.6, -5.7, 0.05), v(0.85, 0.55, 0.28), M3::ID), 0.15));
    // holder: a heavy foot and a forked post
    let u = open();
    let q = u.p(0.0, 0.0, -5.7);
    let foot = v(q[0] - 0.1, q[1] - 0.1, H);
    let yaw = rot(0.0, 0.0, -36.0);
    o.push(add(Cuboid(foot + UP * 0.45, v(1.9, 1.3, 0.75), 0.15, yaw), 0.05));
    o.push(add(Cuboid(mix(foot, q, 0.5), v(0.85, 0.75, (q[2] - H) / 2.0 + 0.2), 0.15, yaw), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(Cuboid(q + yaw * v(s * 1.05, 0.0, 0.05), v(0.42, 0.72, 1.0), 0.15, yaw), 0.08));
    }
    // split bamboo, tied twice
    let (a, b) = (at(-7.6, 8.1, 0.55), at(3.9, 10.1, 0.55));
    let m = basis((b - a).unit(), UP);
    let mut rng = Rng::new(1816);
    let r = cfg.pick(0.42, 0.6);
    let rows: &[(f64, f64)] = if cfg.fdm { &[(-1.0, 0.0), (0.0, 0.0), (1.0, 0.0), (-0.5, 0.9), (0.5, 0.9)] } else { &[(-1.5, 0.0), (-0.5, 0.0), (0.5, 0.0), (1.5, 0.0), (-1.0, 0.85), (0.0, 0.85), (1.0, 0.85), (0.45, 1.65), (-0.5, 1.65)] };
    for &(x, z) in rows {
        let c = m.0[0] * (x * r * 1.75) + UP * (z * r * 1.75 - 0.2);
        let (e0, e1) = (rng.uniform(-0.9, 0.7), rng.uniform(-0.7, 0.9));
        o.push(add(Disc(a + c + m.0[2] * e0, b + c + m.0[2] * e1, r * 1.06, 0.1), 0.04));
    }
    for t in [0.24, 0.76] {
        let c = mix(a, b, t) + UP * 0.35;
        let line: Vec<V3> = linspace(0.0, TAU, 17).map(|a: f64| c + m.0[0] * (a.sin() * r * cfg.pick(3.4, 2.8)) + UP * (a.cos() * cfg.pick(1.3, 1.35) - 0.1)).collect();
        o.push(add(Tube::new(&line, &[cfg.pick(0.3, 0.42); 17], true), 0.06));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    // straw mats with cloth borders
    let fdm = cfg.fdm;
    let mut ops = vec![ground(base_dims(DIAM).2, 0.8, move |x, y| {
        let (s, c) = f64::to_radians(-12.0).sin_cos();
        let (a, b) = (x * c - y * s, x * s + y * c);
        let b = b + 5.4;
        if b.abs() < 0.9 {
            return 0.42 - if b.abs() < 0.1 { 0.25 } else { 0.0 };
        }
        let (p, h) = if fdm { (1.7, 0.12) } else { (0.8, 0.08) };
        0.24 + h * (TAU * b / p).cos() + if fdm { 0.0 } else { 0.04 * (TAU * a / 1.6 + (b / p).round() * TAU / 2.0).cos() }
    })];
    ops.extend(shop(cfg));
    ops.extend(folded(cfg));
    ops.extend(umbrella(cfg));
    ops.extend(legs(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(tongue_ops(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}
