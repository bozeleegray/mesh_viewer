//! Pit Warden (#1839), drow, Medium NPC, 25 mm base: she lets the bucket down to where the fingers do not quite reach, and enjoys
//! it. She has not felt that one arm down there went for something else: her keys.
use crate::bases::{base_dims, Stones};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::hand;
use crate::kits::city::leg;
use crate::kits::drow_folk::mail;
use crate::kits::faces::{pointed_ears, woman, Woman};
use crate::kits::folk::*;
use crate::kits::marsh_folk::rod_arm;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Paving, and the curb of the pit: its middle, half its size and its height.
const STONE: f64 = 0.55;
const PIT: (f64, f64) = (0.8, -6.2);
const CURB: (f64, f64) = (4.7, 3.6);
const TOP: f64 = 2.5;

// ---------------------------------------------------------------- frames

/// Trunk from the pelvis up, bent over the grate; shoulders at z = 6.6.
fn trunk() -> Local {
    Local(at(-0.2, 2.7, 10.2), rot(24.0, -3.0, 0.0), 1.0)
}
/// Looking down along the hook, head tilted.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.75, 10.3), rot(0.0, 0.0, 8.0) * rot(24.0, -9.0, 0.0), 0.95)
}
/// The staff: butt, and the end with the hook.
fn staff() -> (V3, V3) {
    (at(-5.6, 5.4, 12.9), at(1.2, -7.7, 15.6))
}
/// Belt ring from which the keys hang, and the fist that has them.
fn keys() -> (V3, V3) {
    (trunk().p(-1.3, -2.15, 0.2), at(-2.3, -4.3, 6.3))
}

// ---------------------------------------------------------------- the pit

/// Damp flagstones with a puddle in the joint; the shaft inside the curb goes down to the base.
fn floor(cfg: &Cfg) -> Op {
    let (slab, damp) = (Stones::new(3.6, 1839, 0.5, STONE), Noise2::new(0.9, 1840));
    let fine = cfg.pick(0.06, 0.0);
    ground(base_dims(DIAM).2, 1.4, move |x, y| {
        let inside = ((x - PIT.0).abs() - CURB.0).max((y - PIT.1).abs() - CURB.1) < 0.0;
        if inside { 0.0 } else { slab.at(x, y) + fine * damp.at(x, y) }
    })
}

/// Curb of dressed stones, the iron grate let into it, a chain with its padlock.
fn grate(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(PIT.0, PIT.1, 0.0), M3::ID, 1.0);
    let (a, b) = CURB;
    let w = 0.95;
    let joint = cfg.pick(0.16, 0.22);
    let wear = Noise2::new(1.1, 1841);
    let ring = move |p: V3| {
        let q = p - l.c;
        let (x, y) = (q[0].abs() - a, q[1].abs() - b);
        // stones about 2.4 long, their joints across the curb
        let along = if x > y { q[1] } else { q[0] };
        let u = ((along + 1.2) / 2.4 - ((along + 1.2) / 2.4).round()).abs() * 2.4;
        let gap = joint * (1.0 - (u / 0.2).powi(2)).max(0.0);
        let side = x.max(y);
        smax(smax(side, -(side + w), 0.12), (q[2] - TOP - 0.12 * wear.at(p[0], p[1])).max(-0.5 - q[2]), 0.18) + gap
    };
    let (lo, hi) = (l.p(-a - 0.2, -b - 0.2, -0.6), l.p(a + 0.2, b + 0.2, TOP + 0.4));
    let mut o = vec![add(Func(ring, lo, hi), 0.03)];
    let r = cfg.pick(0.38, 0.5);
    let z = TOP - 0.35;
    for x in cfg.choose(vec![-2.7, -1.0, 0.8, 2.6], vec![-2.4, 0.0, 2.4]) {
        o.push(add(l.cone([x, -b + 0.4, z], [x, b - 0.4, z], r, r), 0.06));
        for y in [-b + 0.45, b - 0.45] {
            o.push(add(l.sphere([x, y, z + 0.3], cfg.pick(0.42, 0.5)), 0.05)); // rivets
        }
    }
    for y in cfg.choose(vec![-1.2, 1.0], vec![0.0]) {
        o.push(add(l.cuboid([0.0, y, z], [a - 0.4, 0.5, cfg.pick(0.27, 0.4)], 0.1), 0.05));
    }
    // chain over the right corner, and the lock
    let line = [at(5.3, -3.4, TOP + 0.1), at(6.2, -3.9, TOP + 0.1), at(6.7, -4.8, 1.2), at(7.2, -5.2, STONE + 0.3), at(8.4, -4.6, STONE + 0.3), at(9.1, -3.2, STONE + 0.3)];
    o.extend(chain(cfg, &line, 0.42));
    let k = Local(at(9.0, -2.4, STONE + 0.45), rot(0.0, 0.0, 24.0), 1.0);
    o.push(add(k.cuboid([0.0, 0.7, 0.05], [0.85, 0.75, 0.5], 0.2), 0.05));
    o.push(add(hoop(k.p(0.0, -0.1, 0.1), UP, 0.55, cfg.pick(0.3, 0.42)), 0.05));
    o.push(sub(k.cone([0.0, 0.7, 0.5], [0.0, 0.7, 0.9], 0.2, 0.2), 0.04));
    o
}

/// Chain along a line: links turned by a quarter from one to the next; on FDM a cord with knots.
fn chain(cfg: &Cfg, p: &[V3], r: f64) -> Vec<Op> {
    let q = spline(p, 8);
    let core = cfg.pick(0.22, 0.42);
    let mut o = vec![add(curve(p, &[core]), 0.04)];
    let (mut run, mut n) = (0.0, 0);
    let step = cfg.pick(0.72, 1.25);
    for w in q.windows(2) {
        run += (w[1] - w[0]).len();
        if run < step {
            continue;
        }
        run = 0.0;
        n += 1;
        let d = (w[1] - w[0]).unit();
        if cfg.fdm {
            o.push(add(Sphere(w[0], 0.6), 0.05));
        } else {
            let m = basis(d, v(0.1, 0.3, 1.0));
            o.push(add(hoop(w[0], if n % 2 == 0 { m.0[0] } else { m.0[1] }, r, 0.2), 0.03));
        }
    }
    o
}

/// Bare thin arm out of the grate from a to the hand at c, whose fingers point along fwd.
#[allow(clippy::too_many_arguments)]
fn prisoner(cfg: &Cfg, a: V3, c: V3, fwd: V3, palm: V3, left: bool, bend: [f64; 4], thumb: f64) -> Vec<Op> {
    let w = c - fwd.unit() * 1.0;
    let m = mix(a, w, 0.45);
    let mut o = vec![add(curve(&[a, m, w], &[0.66, 0.72, 0.5]), 0.06), add(Cone(w, c, 0.5, 0.5), 0.15)];
    o.extend(hand(cfg, c, fwd, palm, 1.05, left, bend.map(|b| (b, 1.0)), thumb));
    // what is left of a cuff
    o.push(add(hoop(mix(m, w, 0.45), w - m, 0.64, cfg.pick(0.3, 0.42)), 0.05));
    o
}

/// Two hands stretched up for the bucket, one closed on a bar, one on the keys.
fn prisoners(cfg: &Cfg) -> Vec<Op> {
    let mut o = prisoner(cfg, at(1.7, -6.1, 0.0), at(1.5, -7.0, 4.3), v(-0.1, -0.35, 1.0), v(0.1, -1.0, -0.2), false, [6.0, 3.0, 8.0, 14.0], 0.0);
    o.extend(prisoner(cfg, at(3.9, -8.3, 0.0), at(3.5, -8.3, 3.9), v(-0.35, 0.05, 1.0), v(-1.0, 0.1, -0.2), true, [14.0, 9.0, 12.0, 20.0], 0.0));
    // knuckles over the edge of a bar
    let r = cfg.pick(0.38, 0.5);
    let b = at(PIT.0 - 2.7 + cfg.pick(0.0, 0.3), -8.0, TOP - 0.35);
    o.extend(grip(cfg, b, v(0.0, 1.0, 0.0), v(-0.5, 0.0, -0.9), r, 0.95, 1.0));
    o.push(add(Cone(b + v(-0.4, 0.0, -0.8), b + v(-0.3, 0.6, -3.2), 0.6, 0.7), 0.15));
    // the thief
    let (_, k) = keys();
    o.extend(prisoner(cfg, at(-1.1, -4.9, 0.0), k - v(0.25, 0.0, 0.75), v(0.35, 0.0, 1.0), v(1.0, -0.2, 0.0), false, [58.0, 62.0, 66.0, 70.0], 0.8));
    o
}

/// Her keys on their ring, the chain to the belt already taut.
fn ring_of_keys(cfg: &Cfg) -> Vec<Op> {
    let (a, k) = keys();
    let r = cfg.pick(0.27, 0.42);
    let mut o = chain(cfg, &[a, mix(a, k, 0.5), k + UP * 0.9], 0.4);
    o.push(add(hoop(k + UP * 0.2, v(0.3, 1.0, 0.0), 0.85, r), 0.05));
    for (i, x) in cfg.choose(vec![-0.55, 0.6], vec![0.5]).into_iter().enumerate() {
        let p = k + v(x, 0.1, -0.35);
        let e = p + v(0.35 * x, -0.25, -1.9 - 0.3 * i as f64);
        o.push(add(Cone(p, e, r + 0.03, r + 0.03), 0.05));
        for t in cfg.choose(vec![0.75, 1.0], vec![0.95]) {
            let q = mix(p, e, t);
            o.push(add(Cone(q, q + v(0.75 * x.signum(), 0.0, 0.0), r, r), 0.04));
        }
    }
    o
}

/// The staff with its iron hook, and the bucket on it: half a loaf, a bone, a fish with nothing left on it but the head.
fn bait(cfg: &Cfg) -> Vec<Op> {
    let (a, b) = staff();
    let d = (b - a).unit();
    let r = cfg.r_haft(0.45);
    let mut o = vec![add(Cone(a, b, r + 0.03, r), 0.05), add(Sphere(a, r + 0.2), 0.05)];
    for t in cfg.choose(vec![0.86, 0.9, 0.94], vec![0.9]) {
        o.push(add(hoop(mix(a, b, t), d, r + 0.05, cfg.pick(0.24, 0.34)), 0.05)); // socket
    }
    let h = b - UP * 1.7;
    let t = cfg.pick(0.38, 0.5);
    o.push(add(curve(&[b, b + d * 0.9 - UP * 0.4, h + d * 1.0, h - UP * 0.35, h - d * 0.9 + UP * 0.1, h - d * 1.1 + UP * 0.8], &[t, t, t, t, t, cfg.pick(0.26, 0.44)]), 0.05));
    // bail and bucket; it swings a little
    let l = Local(h - UP * 6.2, rot(3.0, -5.0, 20.0), 1.0);
    let t = cfg.pick(0.3, 0.44);
    let bail: Vec<[f64; 3]> = linspace(-90.0, 90.0, 11).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [1.55 * s, 0.0, 3.1 + 2.95 * c] }).collect();
    o.push(add(l.tube(&bail, &[t]), 0.05));
    let staves = cfg.pick(0.09, 0.06);
    let pail = move |p: V3| {
        let q = l.local(p);
        let (d, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let r = 1.25 + 0.13 * q[2] - staves * (0.5 + 0.5 * (12.0 * a).cos()).powi(6);
        smax(smax((d - r) * 0.95, -(d - r + 0.5).max(1.9 - q[2]), 0.08), (-q[2]).max(q[2] - 3.4), 0.12)
    };
    o.push(add(Func(pail, l.p(-2.2, -2.2, -0.3) - V3::splat(0.4), l.p(2.2, 2.2, 3.7) + V3::splat(0.4)), 0.0));
    for (z, r) in [(0.6, 1.34), (2.7, 1.62)] {
        o.push(add(hoop(l.p(0.0, 0.0, z), l.dir(0.0, 0.0, 1.0), r, cfg.pick(0.24, 0.34)), 0.05));
    }
    for s in SIDES {
        o.push(add(l.sphere([1.6 * s, 0.0, 3.05], cfg.pick(0.42, 0.52)), 0.05));
    }
    o.push(add(l.ell_r([-0.35, 0.35, 3.0], [0.95, 0.6, 0.65], rot(0.0, -24.0, 30.0)), 0.06));
    // fish: head up, a comb of bones
    let f = l.p(0.55, -0.35, 2.3);
    let u = l.dir(0.45, -0.25, 1.0);
    o.push(add(Cone(f, f + u * 2.0, t, t), 0.05));
    o.push(add(Ellipsoid(f + u * 2.5, v(0.52, 0.4, 0.75), basis(u, UP)), 0.06));
    if !cfg.fdm {
        for k in 0..3 {
            let c = f + u * (0.75 + 0.42 * k as f64);
            let x = l.dir(1.0, 0.4, 0.0) * 0.6;
            o.push(add(Cone(c - x, c + x, 0.2, 0.2), 0.04));
        }
    }
    o
}

// ---------------------------------------------------------------- the warden

type Cloth = Gown<fn(f64, f64) -> f64>;

fn hauberk() -> Cloth {
    let rows = vec![[-3.4, 2.95, 2.75, 0.0, 0.2], [-1.4, 2.6, 2.35, 0.0, 0.15], [0.6, 2.15, 1.85, 0.0, 0.05], [2.4, 1.95, 1.65, 0.0, 0.0], [4.6, 2.3, 1.85, 0.0, -0.1], [6.2, 2.35, 1.6, 0.0, 0.05], [7.4, 1.6, 1.3, 0.0, 0.15], [8.3, 1.15, 1.1, 0.0, 0.05]];
    Gown { rows, folds: mail, frame: trunk() }
}

/// Cloak over the left shoulder and the back, to the hips.
fn cloak(cfg: &Cfg) -> Vec<Op> {
    fn folds(a: f64, z: f64) -> f64 {
        0.3 * (7.0 * a + 0.5).cos() * ((5.5 - z) / 6.0).clamp(0.0, 1.0)
    }
    let g = move || Gown {
        rows: vec![[-3.6, 4.3, 4.2, 0.4, 0.9], [-0.5, 3.7, 3.4, 0.3, 0.6], [3.0, 3.35, 2.75, 0.2, 0.3], [5.9, 3.3, 2.3, 0.1, 0.1], [7.3, 2.3, 1.85, 0.0, 0.1], [8.5, 1.55, 1.5, 0.0, 0.05]],
        folds: folds as fn(f64, f64) -> f64,
        frame: trunk(),
    };
    // from the front of the left shoulder round the back to the right shoulder blade
    let (a0, a1) = (42.0f64, 222.0f64);
    let mid = 0.5 * (a0 + a1).to_radians();
    let half = 0.5 * (a1 - a0).to_radians();
    let part = shell(g(), cfg.pick(0.6, 0.8), move |q| {
        let a = (q[0] - 0.2).atan2(-(q[1] - 0.3));
        let d = (a - mid + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
        ((d.abs() - half) * (q[0] - 0.2).hypot(q[1] - 0.3)).clamp(-2.0, 2.0) * 0.8
    });
    let mut o = vec![add(part, 0.08)];
    let r = cfg.pick(0.32, 0.46);
    let c = g();
    for a in [a0, a1] {
        o.push(add(curve(&c.line(&[(a, 7.6), (a, 5.0), (a, 2.0), (a, -1.0), (a, -3.3)], -0.25), &[r]), 0.08));
    }
    o.push(add(c.band(a0, a1, -3.3, -0.2, r), 0.08));
    // cord across the breast to a clasp on the right
    let (p, q) = (c.on(a0, 7.3, 0.1).0, hauberk().on(-38.0, 6.9, 0.25).0);
    o.push(add(curve(&[p, trunk().p(0.4, -1.95, 6.9), q], &[r]), 0.06));
    o.push(add(Sphere(q, 0.62), 0.05));
    o.push(add(c.band(a0 - 10.0, a1 + 10.0, 8.0, 0.0, cfg.pick(0.5, 0.58)), 0.12)); // collar
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let mut o = Vec::new();
    // the left boot up on the curb
    for (s, a, f, p) in [(-1.0, at(-1.9, 3.9, STONE + 1.1), v(-0.4, -1.0, 0.0), v(-0.3, -1.0, 0.0)), (1.0, at(3.1, -1.2, TOP + 1.12), v(0.25, -1.0, 0.0), v(0.45, -1.0, 0.4))] {
        o.extend(leg(cfg, t.p(1.1 * s, 0.1, -0.7), a, f, p, (4.3, 4.3), 0.95, true).0);
    }
    let g = hauberk();
    let r = cfg.pick(0.34, 0.48);
    let mut trim = vec![
        add(g.band(0.0, 360.0, -3.2, 0.0, r), 0.06),
        add(g.band(0.0, 360.0, 0.5, 0.15, cfg.pick(0.44, 0.54)), 0.08),
        add(g.band(0.0, 360.0, 7.9, 0.0, cfg.pick(0.46, 0.54)), 0.1),
    ];
    let (b, n) = g.on(4.0, 0.5, 0.5);
    trim.push(add(hoop(b, n, 0.62, cfg.pick(0.27, 0.4)), 0.05));
    trim.push(add(hoop(keys().0, v(1.0, 0.2, 0.0), 0.45, cfg.pick(0.27, 0.42)), 0.08));
    for s in SIDES {
        o.push(add(t.ell([0.95 * s, -1.1, 4.7], [1.05, 0.95, 1.0]), 0.5));
    }
    o.push(add(g, 0.25));
    o.push(add(Cone(t.p(0.0, 0.1, 7.4), l.p(0.0, 0.5, -1.2), 0.95, 0.9), 0.3));
    o.extend(trim);
    // arms: the right hand far back on the staff, the left one steers
    let (a, b) = staff();
    let h = cfg.r_haft(0.45);
    for (s, u, pole) in [(-1.0, 0.2, v(-1.0, 0.6, 0.6)), (1.0, 0.71, v(1.0, 0.1, -0.5))] {
        let (p, e, w) = rod_arm(cfg, s, t.p(2.25 * s, 0.1, 6.5), mix(a, b, u), (b - a) * s, h, pole, (4.1, 3.9));
        o.extend(p);
        // bracer
        let d = w - e;
        o.push(add(Cone(mix(e, w, 0.35), mix(e, w, 0.88), 0.98, 0.76), 0.05));
        for t in [0.38, 0.86] {
            o.push(add(hoop(mix(e, w, t), d, 1.12 - 0.5 * t, cfg.pick(0.26, 0.38)), 0.05));
        }
    }
    o.extend(cloak(cfg));
    o.extend(crossbow(cfg));
    o
}

/// Hand crossbow at the right hip, muzzle down.
fn crossbow(cfg: &Cfg) -> Vec<Op> {
    let (p, n) = hauberk().on(-104.0, -0.9, 0.6);
    let up = trunk().dir(0.05, -0.35, 1.0).perp(n).unit();
    let l = Local(p, M3([up.cross(n) * -1.0, up * -1.0, n]), 1.0);
    let t = cfg.pick(0.32, 0.46);
    let mut o = vec![
        add(l.cuboid([0.0, 0.2, 0.0], [0.42, 2.1, 0.45], 0.15), 0.05),
        add(l.tube(&[[0.0, -1.9, 0.0], [0.2, -2.5, 0.1], [0.75, -2.9, 0.1]], &[0.46, 0.44, 0.42]), 0.1), // butt, turned up
        add(l.tube(&[[-2.0, 1.1, 0.2], [-1.2, 1.75, 0.2], [0.0, 1.95, 0.2], [1.2, 1.75, 0.2], [2.0, 1.1, 0.2]], &[cfg.pick(0.28, 0.42), 0.42, 0.48, 0.42, cfg.pick(0.28, 0.42)]), 0.05),
        add(hoop(l.p(0.0, 2.5, 0.0), l.dir(0.0, 0.0, 1.0), 0.45, cfg.pick(0.26, 0.4)), 0.05),
    ];
    for s in SIDES {
        o.push(add(l.cone([2.0 * s, 1.1, 0.2], [0.0, -0.2, 0.42], cfg.pick(0.25, 0.4), cfg.pick(0.25, 0.4)), 0.04));
    }
    o.push(add(l.cone([0.0, -0.3, 0.5], [0.0, 2.3, 0.5], t, cfg.pick(0.26, 0.42)), 0.05));
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let (l, t) = (head_frame(), trunk());
    let who = Woman {
        look: (0.0, -0.14),
        brows: [0.02, 0.26],
        nose: (0.5, 0.25),
        broad: 0.94,
        // one corner drawn up
        mouth: [[-0.6, -1.86, -1.32], [-0.2, -2.09, -1.36], [0.25, -2.09, -1.3], [0.68, -1.8, -1.05]],
    };
    let mut o = woman(cfg, &l, &who);
    o.extend(pointed_ears(cfg, &l, [1.7, 1.0, 1.0]));
    // hair drawn up into a tail that falls over the right shoulder
    o.extend(crate::kits::city::combed(cfg, &l, [0.0, 1.9, 1.7], 118.0));
    let k = l.p(0.0, 2.1, 1.85);
    let d = l.dir(0.0, 1.0, 0.55);
    o.push(add(hoop(k + d * 0.2, d, 0.75, cfg.pick(0.38, 0.5)), 0.06));
    let r = cfg.pick(0.34, 0.54);
    for i in 0..cfg.choose(7, 4) {
        let a = i as f64 * 2.4;
        let w = v(a.cos(), a.sin(), 0.3 * (1.7 * a).sin()) * 0.5;
        let line = [k, k + d * 1.4 + w * 0.5, l.p(-1.5, 3.4, 0.8) + w, t.p(-2.2, 1.9, 8.4) + w * 1.3, t.p(-2.9, 0.9, 6.9) + w * 1.3, t.p(-3.1, -0.9 + 0.4 * w[0], 5.6) + w * 0.9 - UP * (0.6 + w[1])];
        o.push(add(curve(&line, &[r, r, r + 0.06, r + 0.06, r, cfg.pick(0.27, 0.5)]), cfg.pick(0.1, 0.22)));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor(cfg)];
    ops.extend(grate(cfg));
    ops.extend(prisoners(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(ring_of_keys(cfg));
    ops.extend(bait(cfg));
    // bowl that someone has pushed out through the bars
    let b = at(-7.4, -4.2, STONE - 0.05);
    ops.push(add(Disc(b, b + UP * 0.5, 0.8, 0.1), 0.05));
    ops.push(add(Ellipsoid(b + UP * 1.1, v(1.5, 1.5, 1.0), M3::ID), 0.1));
    ops.push(sub(Cuboid(b + UP * 2.6, v(2.0, 2.0, 1.2), 0.05, M3::ID), 0.05));
    ops.push(sub(Ellipsoid(b + UP * 1.5, v(1.15, 1.15, 0.85), M3::ID), 0.06));
    ops.push(add(hoop(b + UP * 1.35, UP, 1.33, cfg.pick(0.26, 0.38)), 0.05));
    let crown = head_frame().p(0.0, 0.3, 2.45)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
