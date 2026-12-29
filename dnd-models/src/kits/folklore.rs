//! What the figures of Philippine, Australian and African folklore share (#173, #174; no Python original): bare feet on any
//! slope, fish, a crab, scrolls, tilled ground and the coat of short fur.
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::folk::{pelt, Local};
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Field, Op, Tube};
use crate::Cfg;
use std::f64::consts::TAU;

/// Bare foot: the sole is 1.02 * s below the ankle `a`, against `up`; the toes point along `fwd`. side: +1 left, -1 right.
/// claw: length of the claws in units of s, 0 for none.
#[allow(clippy::too_many_arguments)]
pub fn bare_foot(cfg: &Cfg, o: &mut Vec<Op>, a: V3, fwd: V3, up: V3, side: f64, s: f64, claw: f64) {
    let u = up.unit();
    let f = fwd.perp(u);
    let l = Local(a, M3([f.cross(u), f, u]), s);
    o.push(add(l.ell([0.0, -0.25, -0.48], [0.72, 0.8, 0.55]), 0.2 * s));
    o.push(add(l.cone([0.0, 0.0, -0.1], [side * 0.08, 1.4, -0.56], 0.68, 0.45), 0.2 * s));
    o.push(add(l.ell([side * 0.05, 1.4, -0.62], [0.92, 0.75, 0.4]), 0.2 * s));
    let n = cfg.choose(5, 3);
    for (i, t) in linspace(0.0, 1.0, n).enumerate() {
        // the big toe is on the inner side
        let r = cfg.pick(0.33 - 0.08 * t, 0.42_f64.max(0.5 / s));
        let (x, y) = (side * (0.62 - 1.24 * t), 2.35 - 0.6 * t * t + if i == 0 { 0.05 } else { 0.0 });
        o.push(add(l.cone([0.95 * x, 1.55, -0.62], [1.12 * x, y, -0.68], r, r), 0.06));
        if claw > 0.0 {
            let tip = cfg.tip(0.12) / s;
            o.push(add(l.cone([1.12 * x, y + 0.1, -0.58], [1.18 * x, y + 0.2 + claw, -0.82], 0.8 * r, tip), 0.04));
        }
    }
}

/// Fish in the frame l: 6 units from the mouth at -y to the tail, its back up. bend: how far the tail swings to +x.
pub fn fish(cfg: &Cfg, l: &Local, bend: f64) -> Vec<Op> {
    let t = cfg.pick(0.28, 0.5) / l.s;
    let end = [bend, 2.2, 0.0];
    let mut o = vec![
        add(l.ell([0.0, -0.5, 0.0], [0.72, 2.1, 1.05]), 0.0),
        add(l.cone([0.0, 0.6, 0.0], end, 0.62, 0.36), 0.35 * l.s),
        add(l.ell([0.0, -0.4, 0.95], [t, 1.05, 0.5]), 0.08),
        add(l.ell([0.0, 0.1, -0.95], [t, 0.6, 0.35]), 0.08),
    ];
    for s in [-1.0, 1.0] {
        // tail fin, side fins, gills and round eyes
        o.push(add(l.cone(end, [1.35 * bend, 3.2, s * 0.95], 0.36, t), 0.12));
        o.push(add(l.cone([s * 0.6, -0.9, -0.25], [s * 0.95, 0.1, -0.5], t, t), 0.06));
        o.push(add(l.sphere([s * 0.48, -1.75, 0.3], 0.27), 0.03));
        if !cfg.fdm {
            o.push(sub(l.tube(&[[s * 0.55, -1.2, 0.75], [s * 0.76, -0.95, 0.1], [s * 0.55, -1.15, -0.65]], &[0.1]), 0.03));
        }
    }
    o.push(sub(l.cone([-0.5, -2.55, -0.12], [0.5, -2.55, -0.12], cfg.pick(0.12, 0.18) / l.s, cfg.pick(0.12, 0.18) / l.s), 0.03));
    o
}

/// Crab with raised claws, standing on the origin of l and looking along -y; its shell is 2.6 units wide. The right claw
/// (at -x) ends at (-1.1, -1.9, 2.6), the left one at (1.7, -1.6, 2.4).
pub fn crab(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = |x: f64| cfg.r_haft(x * l.s) / l.s;
    let mut o = vec![add(l.ell([0.0, 0.0, 0.95], [1.3, 1.0, 0.6]), 0.0)];
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 0.38, -0.75, 1.2], [s * 0.42, -0.9, 1.75], r(0.2), r(0.24)), 0.05));
        for (y, fy) in [(-0.35, -0.9), (0.15, 0.2), (0.6, 1.3)] {
            let leg = [[s * 1.0, y, 0.9], [s * 1.75, 0.5 * (y + fy), 1.25], [s * 2.15, fy, -0.1]];
            let q: Vec<V3> = leg.iter().map(|q| l.p(q[0], q[1], q[2])).collect();
            let w = r(0.24) * l.s;
            o.push(add(Tube::new(&q, &[w; 3], true), 0.05));
        }
        let hand = if s < 0.0 { [-1.1, -1.5, 2.1] } else { [1.7, -1.2, 1.9] };
        o.push(add(l.cone([s * 0.95, -0.6, 1.0], [s * 1.75, -1.15, 1.3], r(0.28), r(0.3)), 0.06));
        o.push(add(l.cone([s * 1.75, -1.15, 1.3], hand, r(0.3), 0.42), 0.08));
        // two fingers
        for (dx, dz) in [(0.28, 0.6), (-0.22, 0.5)] {
            o.push(add(l.cone(hand, [hand[0] + s * dx, hand[1] - 0.45, hand[2] + dz], 0.36, r(0.17)), 0.05));
        }
    }
    o
}

/// Scroll in the plane of the first two axes of m: it starts at c + r along the first axis and winds inward. hand: +1 or -1,
/// the sense of the turn; t: radius of the ridge at its start.
pub fn scroll(cfg: &Cfg, c: V3, m: M3, r: f64, turns: f64, hand: f64, t: f64) -> Op {
    let n = 28;
    let p: Vec<V3> = linspace(0.0, 1.0, n)
        .map(|k| {
            let (s, x) = (hand * TAU * turns * k).sin_cos();
            let q = r * (1.0 - 0.82 * k);
            c + m.0[0] * (q * x) + m.0[1] * (q * s)
        })
        .collect();
    let radii: Vec<f64> = linspace(1.0, 0.75, n).map(|k| cfg.r_feature(t * k)).collect();
    add(Tube::new(&p, &radii, true), 0.06)
}

/// Height of trodden earth over (x, y): lumps with grit on them. At most 0.75 mm.
pub fn earth(cfg: &Cfg, seed: u64) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let (big, grit) = (Noise3::new(2.6, seed), Noise3::new(0.6, seed + 1));
    let fine = cfg.pick(0.08, 0.04);
    move |x, y| (0.4 + 0.25 * big.at(v(x, y, 0.0)) + fine * grit.at(v(x, y, 3.0))).clamp(0.1, 0.75)
}

/// Short tufts over the limbs, given as (from, to), of the finished body in the field. They lie down along the limb and
/// hang a little. `keep` leaves out places. size: (radius, length).
pub fn coat(cfg: &Cfg, f: &mut Field, limbs: &[(V3, V3)], step: f64, size: (f64, f64), seed: u64, keep: impl Fn(V3) -> bool) {
    let mut o = Vec::new();
    for (i, &(a, b)) in limbs.iter().enumerate() {
        let d = (b - a).unit();
        let line = [a, a.lerp(b, 0.5), b];
        o.extend(pelt(cfg, f, &line, step, size, seed + i as u64, |_, _| d - UP * 0.5, &keep));
    }
    f.apply_ops(&o);
}

/// Table fork in the frame l, 8 units long: its handle ends at the origin, the prongs point along +z and are spread along x.
pub fn fork(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = cfg.pick(0.3, 0.5) / l.s;
    let mut o = vec![
        add(l.cone([0.0, 0.0, 0.0], [0.0, 0.0, 5.0], r * 1.25, r), 0.0),
        add(l.tube(&[[-0.95, 0.0, 6.0], [-0.6, 0.0, 5.25], [0.0, 0.0, 5.0], [0.6, 0.0, 5.25], [0.95, 0.0, 6.0]], &[r * l.s]), 0.05),
    ];
    for x in cfg.choose(vec![-0.95, 0.0, 0.95], vec![-0.95, 0.95]) {
        o.push(add(l.cone([x, 0.0, if x == 0.0 { 5.0 } else { 5.9 }], [x, 0.0, 7.8], r, cfg.pick(0.22, 0.5) / l.s), 0.03));
    }
    o
}

/// Rod with rounded ends that is never too thin to print.
pub fn bar(cfg: &Cfg, a: V3, b: V3, r: f64) -> Cone {
    let r = cfg.r_haft(r);
    Cone(a, b, r, r)
}
