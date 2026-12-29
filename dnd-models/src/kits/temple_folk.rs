//! People of the Jungle Temple City, for Rust figures (Cacao Grinder, Ball Player, Star Reader; no Python original): worn
//! paving, bare arms, legs and feet, ear spools, feathers and carved signs.
use crate::bases::{base_dims, Stones};
use crate::geom::{basis, linspace, M3, UP, V3};
use crate::kits::folk::{curve, ground, hoop, mix, Disc, Local};
use crate::noise::Noise2;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{union, Cfg};
use std::f64::consts::TAU;

/// Height of the paving over the base top.
pub const PAVE: f64 = 0.5;

/// Relief of worn paving stones, `spacing` apart, about `PAVE` high.
pub fn paving(cfg: &Cfg, spacing: f64, seed: u64) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let (s, worn) = (Stones::new(spacing, seed, 0.5, PAVE), Noise2::new(0.8, seed + 1));
    let fine = cfg.pick(0.05, 0.0);
    move |x, y| s.at(x, y) + fine * worn.at(x, y)
}

/// The paving as the ground of a base.
pub fn paved(cfg: &Cfg, diam: f64, spacing: f64, seed: u64) -> Op {
    ground(base_dims(diam).2, 1.2, paving(cfg, spacing, seed))
}

/// Bare arm with a band at the wrist: shoulder, elbow, wrist, scale. `lean`: 0 muscular, 1 an old man's.
pub fn bare_arm(cfg: &Cfg, [sh, e, w]: [V3; 3], s: f64, lean: f64) -> Vec<Op> {
    let k = s * (1.0 - 0.17 * lean);
    let d = (w - e).unit();
    let swell = |a: V3, b: V3, t: f64, r: f64, l: f64| Ellipsoid(mix(a, b, t), V3([r * k, r * k, l * s]), basis(b - a, UP + V3([0.13, 0.21, 0.0])));
    vec![
        add(union![0.45 * s; Sphere(sh, 1.22 * k), Cone(sh, e, 1.0 * k, 0.78 * k), swell(sh, e, 0.52, 1.08, 1.5)], 0.35 * s),
        add(union![0.4 * s; Sphere(e, 0.84 * k), Cone(e, w, 0.8 * k, 0.58 * s), swell(e, w, 0.3, 0.96, 1.4)], 0.2 * s),
        add(hoop(mix(e, w, 0.84), d, 0.62 * s, cfg.pick(0.3, 0.42)), 0.05),
    ]
}

/// Bare leg: hip, knee, ankle, scale.
pub fn bare_leg([hip, k, a]: [V3; 3], back: V3, s: f64) -> Vec<Op> {
    let calf = mix(k, a, 0.34) + back.perp((a - k).unit()) * (0.28 * s);
    vec![
        add(union![0.5 * s; Cone(hip, k, 1.5 * s, 1.02 * s), Ellipsoid(mix(hip, k, 0.42), V3([1.48, 1.48, 1.9]) * s, basis(k - hip, back))], 0.4 * s),
        add(union![0.45 * s; Sphere(k, 1.08 * s), Cone(k, a, 0.92 * s, 0.62 * s), Ellipsoid(calf, V3([0.98, 0.98, 1.5]) * s, basis(a - k, back))], 0.2 * s),
    ]
}

/// Foot in a strapped sandal; the ground is 1.2 * s below the ankle, against `up`. side: +1 left, -1 right.
pub fn sandal(cfg: &Cfg, a: V3, fwd: V3, up: V3, side: f64, s: f64) -> Vec<Op> {
    let u = up.unit();
    let f = fwd.perp(u);
    // the first axis points to the inner side of the foot
    let x = f.cross(u) * side;
    let l = Local(a, M3([f.cross(u), f, u]), s);
    let q = |i: f64, y: f64, z: f64| a + (x * i + f * y + u * z) * s;
    let mut o = vec![
        add(union![0.4 * s; l.ell([0.0, -0.3, -0.5], [0.68, 0.75, 0.55]), l.cone([0.0, 0.0, -0.1], [0.0, 1.35, -0.6], 0.64, 0.42), l.ell([0.0, 1.3, -0.66], [0.84, 0.72, 0.36])], 0.15 * s),
        add(l.cuboid([0.0, 0.72, -1.02], [0.95, 1.95, 0.2], 0.17), 0.04),
        add(l.tube(&[[-0.92, 0.55, -0.85], [-0.5, 0.75, -0.12], [0.5, 0.75, -0.12], [0.92, 0.55, -0.85]], &[cfg.pick(0.26, 0.42)]), 0.05),
        add(hoop(q(0.0, -0.1, 0.12), u, 0.6 * s, cfg.pick(0.26, 0.4)), 0.05),
    ];
    let n = cfg.choose(5, 3);
    for (i, t) in linspace(0.0, 1.0, n).enumerate() {
        // from the big toe outward
        let r = (if i == 0 { 0.32 } else { 0.25 }) * s;
        let (y, r) = (2.15 - 0.55 * t * t, cfg.pick(r, r.max(0.36)));
        let i = 0.56 - 1.16 * t;
        o.push(add(Cone(q(i, 1.5, -0.62), q(1.04 * i, y, -0.68), r, r), 0.06));
    }
    o
}

/// Round spools in both ears of a head of `folk::face` or `faces::woman`, x: how far out they sit.
pub fn ear_spools(cfg: &Cfg, l: &Local, x: f64) -> Vec<Op> {
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let (a, b) = (l.p(s * (x - 0.7), -0.25, -0.75), l.p(s * (x + 0.28), -0.38, -0.8));
        let d = (b - a).unit();
        o.push(add(Disc(a, b, 0.72, 0.12), 0.05));
        o.push(add(hoop(b, d, 0.52, cfg.pick(0.24, 0.32)), 0.04));
        if !cfg.fdm {
            o.push(sub(Sphere(b + d * 0.2, 0.3), 0.04));
        }
    }
    o
}

/// Feather from its root a along `dir`, `face` the side with the shaft, bent by `droop` at the tip; w: half its width.
pub fn feather(cfg: &Cfg, a: V3, dir: V3, face: V3, len: f64, w: f64, droop: V3) -> Vec<Op> {
    let d = dir.unit();
    let n = face.perp(d);
    let p = |t: f64| a + d * (len * t) + droop * (t * t);
    let th = cfg.pick(0.34, 0.48);
    let blade = |t: f64, w: f64, l: f64| {
        let c = p(t);
        let e = (p(t + 0.1) - p(t - 0.1)).unit();
        let n = n.perp(e);
        Ellipsoid(c, V3([w, th, l * len]), M3([n.cross(e), n, e]))
    };
    let mut o = vec![
        add(union![0.4; blade(0.38, 0.86 * w, 0.32), blade(0.7, w, 0.32)], 0.06),
        add(curve(&[a - d * 0.3, p(0.35) + n * (0.7 * th), p(0.9) + n * (0.7 * th)], &[cfg.pick(0.34, 0.5), 0.28, cfg.pick(0.2, 0.36)]), 0.06),
    ];
    if !cfg.fdm {
        let x = n.cross(d);
        for t in [0.35, 0.52, 0.69, 0.86] {
            for s in [-1.0, 1.0] {
                let q = |u: f64, out: f64| p(t + 0.14 * u) + x * (s * w * (0.22 + u)) + n * out;
                o.push(sub(curve(&[q(0.0, th), q(0.9, 0.5 * th)], &[0.09]), 0.03));
            }
        }
    }
    o
}

/// Signs cut into a surface that looks along -y of the frame.
#[derive(Clone, Copy, PartialEq)]
pub enum Sign {
    /// Four rays between four dots.
    Star,
    /// A stepped spiral.
    Spiral,
    /// A bar with this many dots over it: 5 and n.
    Number(u8),
}

/// The sign as grooves, 2 units high; the origin of the frame lies on the surface.
pub fn sign(cfg: &Cfg, l: &Local, what: Sign) -> Vec<Op> {
    let r = cfg.pick(0.15, 0.24);
    let line = |p: &[[f64; 3]]| sub(l.tube(p, &[r]), 0.04);
    match what {
        Sign::Star => {
            let mut o = Vec::new();
            for i in 0..4 {
                let (s, c) = (TAU * i as f64 / 4.0).sin_cos();
                o.push(line(&[[0.3 * s, 0.0, 0.3 * c], [0.95 * s, 0.0, 0.95 * c]]));
                let (s, c) = (TAU * (i as f64 + 0.5) / 4.0).sin_cos();
                o.push(sub(l.sphere([0.78 * s, 0.0, 0.78 * c], cfg.pick(0.22, 0.3)), 0.04));
            }
            o
        }
        Sign::Spiral => [[-0.9, -0.9], [0.9, -0.9], [0.9, 0.9], [-0.55, 0.9], [-0.55, -0.35], [0.35, -0.35], [0.35, 0.35]]
            .windows(2)
            .map(|q| line(&[[q[0][0], 0.0, q[0][1]], [q[1][0], 0.0, q[1][1]]]))
            .collect(),
        Sign::Number(n) => {
            let mut o = vec![line(&[[-0.9, 0.0, -0.45], [0.9, 0.0, -0.45]])];
            for i in 0..n {
                let x = 0.62 * (i as f64 - 0.5 * (n as f64 - 1.0));
                o.push(sub(l.sphere([x, 0.0, 0.35], cfg.pick(0.22, 0.27)), 0.04));
            }
            o
        }
    }
}
