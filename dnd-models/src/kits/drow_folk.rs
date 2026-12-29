//! What the people of the Underdark cavern city share, for Rust figures (Spider Priestess, Pit Warden, Silk Spinner, Drow Matron;
//! no Python original): silk bundles, small spiders, a cat-sized spider, mail and long white hair.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::folk::Local;
use crate::kits::place::facing;
use crate::sdf::{add, sub, Displace, Ellipsoid, Op, Prim, Tube};
use crate::Cfg;

/// Thread of width 2w at distance d: 1 on it, 0 beside it.
pub fn thread(d: f64, w: f64) -> f64 {
    (1.0 - (d / w).powi(2)).max(0.0)
}
/// Distance of x from the nearest multiple of `step`.
pub fn off(x: f64, step: f64) -> f64 {
    (x / step - (x / step).round()).abs() * step
}

/// Bundle spun in silk about an ellipsoid: threads wound round it in two directions.
pub fn spun(cfg: &Cfg, c: V3, r: V3, m: M3, seed: f64) -> impl Prim {
    let amp = cfg.pick(0.13, 0.16);
    let step = cfg.pick(0.62, 0.95);
    Displace(Ellipsoid(c, r, m), move |p: V3| {
        let q = m.inv(p - c);
        let a = q[2] + 0.45 * q[0] + 0.25 * (1.3 * q[1] + seed).sin();
        let b = q[2] - 0.7 * q[1] + 0.25 * (1.1 * q[0] - seed).sin();
        amp * thread(off(a, step), 0.24).max(thread(off(b, 1.7 * step), 0.24))
    }, amp)
}

/// Young spider on a surface at p with the outward direction n, walking along d.
pub fn young(cfg: &Cfg, p: V3, n: V3, d: V3, s: f64) -> Vec<Op> {
    let l = Local(p, facing(d.perp(n), n), s * cfg.pick(1.0, 1.2));
    let mut o = vec![add(l.ell([0.0, 0.55, 0.5], [0.62, 0.72, 0.58]), 0.05), add(l.ell([0.0, -0.4, 0.38], [0.45, 0.5, 0.4]), 0.05)];
    let r = cfg.pick(0.26, 0.38);
    for x in [-1.0, 1.0] {
        for (y, turn) in cfg.choose(vec![(-0.6, -0.95), (-0.4, -0.35), (-0.2, 0.35), (-0.05, 1.05)], vec![(-0.5, -0.9), (-0.1, 0.8)]) {
            let (e, f) = (turn * 0.75, turn * 1.25);
            o.push(add(Tube::new(&[l.p(x * 0.3, y, 0.35), l.p(x * 0.95, y + e, 0.5), l.p(x * 1.5, y + f, 0.0)], &[r; 3], true), 0.04));
        }
    }
    o
}

/// Spider the size of a cat, standing on level ground at the origin of l and looking along -y; its spinnerets are at
/// (0, 3.5, 2.6). lift: how far its first pair of legs is raised.
pub fn tame_spider(cfg: &Cfg, l: &Local, lift: f64) -> Vec<Op> {
    let (l, amp) = (*l, cfg.pick(0.14, 0.16));
    let c = l.p(0.0, 1.55, 2.5);
    // chevrons down the back of the abdomen
    let mark = move |p: V3| {
        let q = l.local(p) - v(0.0, 1.55, 2.5);
        let edge = ((q[2] - 0.2) / 0.4).clamp(0.0, 1.0) * ((1.05 - q[0].abs()) / 0.3).clamp(0.0, 1.0);
        amp * edge * thread(off(q[1] - 0.7 * q[0].abs(), 0.85), 0.3)
    };
    let mut o = vec![
        add(l.ell([0.0, -1.1, 1.9], [1.05, 1.25, 0.8]), 0.05),
        add(l.ell([0.0, -1.95, 2.1], [0.72, 0.58, 0.58]), 0.2),
        add(l.cone([0.0, -0.3, 2.0], [0.0, 0.4, 2.2], 0.48, 0.48), 0.12),
        add(Displace(Ellipsoid(c, v(1.5, 1.85, 1.4) * l.s, l.r), mark, amp), 0.1),
        add(l.cone([0.0, 3.1, 2.55], [0.0, 3.6, 2.6], 0.5, cfg.pick(0.3, 0.42)), 0.12),
    ];
    let r = [0.42, 0.4, 0.36, 0.32].map(|r| cfg.pick(r, r.max(0.46)));
    for x in [-1.0, 1.0] {
        o.push(add(l.tube(&[[x * 0.33, -2.3, 1.85], [x * 0.38, -2.65, 1.45], [x * 0.25, -2.6, 1.0]], &[0.36, 0.34, cfg.pick(0.24, 0.4)]), 0.05));
        o.push(add(l.tube(&[[x * 0.7, -1.95, 1.8], [x * 0.95, -2.65, 2.05], [x * 0.8, -3.1, 1.3]], &[cfg.pick(0.28, 0.42)]), 0.05));
        // two big round eyes, small ones beside them
        o.push(add(l.sphere([x * 0.27, -2.42, 2.32], cfg.pick(0.27, 0.33)), 0.02));
        if !cfg.fdm {
            for (ex, ey, ez, r) in [(0.66, -2.2, 2.35, 0.17), (0.24, -2.18, 2.68, 0.16), (0.56, -1.95, 2.62, 0.14)] {
                o.push(add(l.sphere([x * ex, ey, ez], r), 0.01));
            }
        }
        for (i, (y, fx, fy)) in [(-1.75, 1.9, -4.0), (-1.3, 3.1, -2.4), (-0.85, 3.2, 0.2), (-0.4, 2.6, 2.6)].into_iter().enumerate() {
            let up = if i == 0 { lift } else { 0.0 };
            let (hip, foot) = ([x * 0.75, y, 1.9], [x * fx, fy, 0.1 + up]);
            let knee = [0.55 * hip[0] + 0.45 * foot[0] + x * 0.2, 0.55 * hip[1] + 0.45 * foot[1], 3.7 + 0.5 * up];
            let ankle = [0.25 * knee[0] + 0.75 * foot[0] + x * 0.35, 0.25 * knee[1] + 0.75 * foot[1], 1.5 + up];
            let p = [hip, knee, ankle, foot].map(|q| l.p(q[0], q[1], q[2]));
            o.push(add(Tube::new(&p, &r, true), 0.06));
            o.push(add(l.sphere(knee, r[1] + 0.09), 0.05));
            o.push(add(l.sphere(ankle, r[2] + 0.07), 0.05));
        }
    }
    o
}

/// Folds of a garment of mail: rows of rings, every second one shifted by half a ring.
pub fn mail(a: f64, z: f64) -> f64 {
    let row = (z / 0.62).floor();
    let t = (z / 0.62 - row - 0.5) * 2.0;
    0.13 * (22.0 * a + std::f64::consts::PI * row).cos() * (1.0 - t * t)
}

/// Mantle of straight hair from the crown to the shoulder blades, on a head of `faces::woman` or `folk::face`: strands from the
/// crown over the points (0 to 1 from her right to her left) of the line `ends`, at the height `z` of the frame of the head.
pub fn long_hair(cfg: &Cfg, l: &Local, half: f64, z: f64) -> Vec<Op> {
    let mut o = vec![add(l.ell([0.0, 0.4, 0.45], [1.98, 2.05, 2.08]), 0.12)];
    let n = cfg.choose(13, 7);
    let r = cfg.pick(0.36, 0.56);
    for (i, a) in linspace(-half, half, n).enumerate() {
        let (s, c) = a.to_radians().sin_cos();
        let q = |k: f64, z: f64| [k * s, 0.35 + k * c, z];
        let w = 0.18 * (2.1 * i as f64).sin();
        let end = z + 0.35 * (1.7 * i as f64).sin();
        o.push(add(l.tube(&[q(0.5, 2.5), q(1.75, 1.45), q(2.1, 0.0), q(2.05 + w, 0.45 * z), q(1.95 - w, end)], &[r, r, r, r, cfg.pick(0.27, 0.5)]), cfg.pick(0.09, 0.2)));
    }
    if !cfg.fdm {
        // parting
        o.push(sub(l.tube(&[[0.0, -1.55, 1.75], [0.0, -0.6, 2.5], [0.0, 0.6, 2.55]], &[0.12]), 0.05));
    }
    o
}
