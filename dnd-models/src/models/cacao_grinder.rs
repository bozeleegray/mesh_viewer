//! Cacao Grinder (#1819), human, Medium NPC, 25 mm base: she pours the chocolate from cup to cup for the foam and does not
//! look at it once. The foam on her upper lip shows who tastes first; a mouse on the grinding stone comes second.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::rustic::{arm, Hold};
use crate::kits::temple_folk::*;
use crate::sdf::{add, rod, smax, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;

// ---------------------------------------------------------------- frames

/// As she stands: -Y ahead of her, x > 0 her left; z counts from the soles.
fn stand() -> Local {
    Local(at(1.2, 2.4, PAVE), rot(0.0, 0.0, -20.0), 1.0)
}
/// Trunk, the left shoulder brought forward to the lower cup.
fn trunk() -> Local {
    let b = stand();
    Local(b.c, b.r * rot(0.0, 0.0, -12.0), 1.0)
}
/// She looks at whoever stands before her.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.35, 19.4), stand().r * rot(-3.0, 5.0, 24.0), 0.95)
}
fn shoulder(s: f64) -> V3 {
    trunk().p(2.15 * s, 0.1, 15.2)
}

/// Half height of the cups.
const CUP: f64 = 1.5;
/// The upper cup: its center and the way its mouth points.
fn high_cup() -> (V3, V3) {
    let b = stand();
    (b.p(-4.3, -4.7, 21.6), b.dir(0.9, -0.2, -0.38))
}
/// Where the chocolate leaves the upper cup: inside it, on the lip, and where it begins to fall straight.
fn spout() -> [V3; 3] {
    let (c, d) = high_cup();
    let low = (UP * -1.0).perp(d);
    let lip = c + d * (CUP + 0.05) + low * 0.85;
    [c + d * 0.2 + low * 0.5, lip, lip + d * 0.4 - UP * 0.9]
}
/// The lower cup, plumb under the stream.
fn low_cup() -> V3 {
    let s = spout()[2];
    v(s[0], s[1], stand().p(0.0, 0.0, 9.8)[2])
}

// ---------------------------------------------------------------- base

/// Grinding stone on three legs, hollowed by use, with the roller and the paste; a mouse has the first bean.
fn grinding_stone(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(5.0, -5.4, PAVE - 0.1), rot(0.0, 0.0, 43.0), 1.0);
    // the slab falls away from her
    let slab = Local(l.p(0.0, 0.0, 2.0), l.r * rot(-6.0, 0.0, 0.0), 1.0);
    let plate = move |p: V3| {
        let q = slab.local(p);
        let (dx, dy) = (q[0].abs() - 2.9 + 0.4, q[1].abs() - 1.6 + 0.4);
        let side = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - 0.4;
        let top = 0.35 + 0.05 * q[0] * q[0];
        smax(side, (q[2] - top).max(-0.6 - q[2]), 0.15) * 0.9
    };
    let c = slab.c;
    let mut o = vec![add(Func(plate, c - V3::splat(3.6), c + V3::splat(3.6)), 0.05)];
    for (x, y) in [(-2.1, 0.0), (2.0, -0.85), (2.0, 0.85)] {
        o.push(add(Cone(l.p(1.12 * x, 1.12 * y, 0.0), slab.p(0.9 * x, 0.9 * y, -0.4), 0.5, 0.75), 0.15));
    }
    // roller across the slab, thicker in the middle
    let a = |y: f64| slab.p(0.5, y, 0.86);
    o.push(add(union![0.3; Cone(a(-2.3), a(0.0), 0.44, 0.6), Cone(a(0.0), a(2.3), 0.6, 0.44)], 0.05));
    // paste pushed ahead of it
    for (x, y, r) in [(-0.45, -0.6, 0.6), (-0.55, 0.45, 0.7), (-0.9, -0.05, 0.6)] {
        o.push(add(slab.ell([x, y, 0.45], [r, 0.9 * r, 0.42]), 0.2));
    }
    let m = Local(slab.p(-2.05, 0.0, 0.5), l.r * rot(0.0, 0.0, -30.0), 0.95);
    o.extend(mouse(cfg, &m, &[[0.1, 0.7, 0.35], [0.5, 1.2, 0.2], [1.1, 1.1, 0.1]]));
    // a bean that fell off
    o.push(add(Ellipsoid(l.p(0.6, -2.6, 0.35), v(0.55, 0.38, 0.34), l.r), 0.05));
    o
}

/// Ribbed pod, 2 * h long, along x of l; `open`: the upper half is gone and the beans lie bare.
fn pod(cfg: &Cfg, l: Local, r: f64, h: f64, open: bool) -> Vec<Op> {
    let (deep, ribs) = (cfg.pick(0.13, 0.1), cfg.pick(8.0, 6.0));
    let shell = move |p: V3| {
        let q = l.local(p);
        // blunt at the stalk (-x), drawn out at the tip
        let t = (q[0] / h).clamp(-1.0, 1.0);
        let w = r * (1.0 - t * t).max(0.0).powf(if t > 0.0 { 0.8 } else { 0.5 }) + 0.12;
        let a = q[1].atan2(q[2]);
        let side = q[1].hypot(q[2]) - w * (1.0 - deep * (0.5 * ribs * a).cos().powi(2));
        let d = smax(side * 0.65, q[0].abs() - h, 0.2);
        if open { smax(d, q[2] - 0.1, 0.08) } else { d }
    };
    let e = V3::splat(h + 0.3);
    let mut o = vec![add(Func(shell, l.c - e, l.c + e), 0.05)];
    o.push(add(l.cone([-h + 0.2, 0.0, if open { -0.4 } else { 0.0 }], [-h - 0.7, 0.0, 0.1], 0.36, cfg.pick(0.32, 0.45)), 0.1));
    if open {
        o.push(sub(l.ell([-0.1, 0.0, 0.25], [0.72 * h, 0.68 * r, 0.6]), 0.05));
        let n = cfg.choose(5, 3);
        for x in linspace(-0.5 * h, 0.42 * h, n) {
            for s in [-1.0, 1.0] {
                o.push(add(l.ell([x + 0.12 * s, 0.32 * s * r, 0.0], [cfg.pick(0.34, 0.5), 0.36, 0.36]), 0.04));
            }
        }
    }
    o
}

/// Jar with a sign on the belly, filled nearly to the rim.
fn jar(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-7.2, 3.6, PAVE - 0.1), M3::ID, 1.0);
    let profile = [(0.0, 1.35), (0.5, 1.6), (1.6, 2.25), (2.6, 2.4), (3.6, 1.95), (4.2, 1.35), (4.7, 1.3), (5.2, 1.6)];
    let turned = move |p: V3| {
        let q = p - l.c;
        smax((q[0].hypot(q[1]) - interp(q[2], &profile)) * 0.75, (q[2] - 5.2).max(-q[2]), 0.2)
    };
    let mut o = vec![add(Func(turned, l.p(-2.6, -2.6, -0.1), l.p(2.6, 2.6, 5.4)), 0.05)];
    o.push(add(hoop(l.p(0.0, 0.0, 5.1), UP, 1.45, cfg.pick(0.32, 0.42)), 0.08));
    o.push(sub(l.disc([0.0, 0.0, 4.5], [0.0, 0.0, 6.0], 1.05, 1.1, 0.1), 0.05));
    o.push(add(hoop(l.p(0.0, 0.0, 3.75), UP, 1.85, cfg.pick(0.24, 0.36)), 0.06));
    for a in [-22.0, 24.0f64] {
        // on the side seen from the front
        let m = rot(0.0, 0.0, a);
        o.extend(sign(cfg, &Local(l.c + m * v(0.0, -2.36, 2.4), m, 0.82), if a < 0.0 { Sign::Spiral } else { Sign::Number(3) }));
    }
    o
}

fn wares(cfg: &Cfg) -> Vec<Op> {
    let mut o = grinding_stone(cfg);
    o.extend(jar(cfg));
    for (x, y, z, turn, open) in [(-6.3, -5.1, 1.05, 65.0, false), (-3.5, -8.1, 1.0, 12.0, false), (0.6, -8.7, 0.95, -14.0, true)] {
        o.extend(pod(cfg, Local(at(x, y, PAVE + z), rot(if open { 12.0 } else { 0.0 }, 0.0, turn), 1.0), 1.15, if open { 1.9 } else { 2.2 }, open));
    }
    o
}

// ---------------------------------------------------------------- the woman

type Cloth = Gown<fn(f64, f64) -> f64>;

fn skirt() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.15 * ((6.0 - z) / 5.0).clamp(0.0, 1.0) * (9.0 * a + 0.5 * (2.0 * a).sin()).cos()
    }
    Gown { rows: vec![[0.75, 2.75, 2.45, 0.0, 0.1], [4.0, 2.5, 2.2, 0.0, 0.1], [9.0, 2.2, 1.85, 0.0, 0.1]], folds, frame: stand() }
}

/// The wide tunic, to above the knee.
fn tunic() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.17 * ((10.5 - z) / 5.0).clamp(0.0, 1.0) * (6.0 * a + 0.8).cos()
    }
    let rows = vec![
        [5.2, 3.05, 2.6, 0.0, 0.1],
        [8.6, 2.65, 2.15, 0.0, 0.1],
        [11.2, 2.25, 1.8, 0.0, 0.0],
        [13.4, 2.35, 1.9, 0.0, -0.1],
        [15.0, 2.4, 1.55, 0.0, 0.1],
        [16.2, 1.7, 1.2, 0.0, 0.2],
        [17.0, 1.05, 1.0, 0.0, 0.1],
    ];
    Gown { rows, folds, frame: trunk() }
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (stand(), trunk(), head_frame());
    let (s, g) = (skirt(), tunic());
    let mut o = Vec::new();
    for x in [-1.0, 1.0] {
        o.extend(sandal(cfg, b.p(1.25 * x, -1.3, 1.15), b.dir(0.22 * x, -1.0, 0.0), UP, x, 1.0));
        o.push(add(Cone(b.p(1.25 * x, -1.3, 1.1), b.p(1.1 * x, -0.2, 4.0), 0.62, 1.0), 0.15));
    }
    o.push(add(s.band(0.0, 360.0, 1.35, 0.0, cfg.pick(0.3, 0.42)), 0.08));
    o.push(add(s, 0.1));
    o.push(add(Cone(t.p(0.0, 0.15, 16.2), l.p(0.0, 0.4, -1.2), 1.02, 0.95), 0.25));
    // embroidery: a stepped line between two cords over the hem, a square of diamonds on the breast
    let cord = cfg.pick(0.24, 0.42);
    for z in cfg.choose(vec![5.55, 7.55], vec![5.6]) {
        o.push(add(g.band(0.0, 360.0, z, 0.0, cord), 0.06));
    }
    let n = cfg.choose(28, 18);
    let zigzag: Vec<V3> = (0..=n).map(|i| g.on(360.0 * i as f64 / n as f64, if i % 2 == 0 { 6.05 } else { cfg.pick(7.05, 7.3) }, 0.0).0).collect();
    for q in zigzag.windows(2) {
        o.push(add(rod(q[0], q[1], cfg.pick(0.22, 0.4)), 0.04));
    }
    if !cfg.fdm {
        for z in [11.6, 12.9] {
            for a in [-26.0, 0.0, 26.0] {
                let q = g.line(&[(a - 11.0, z), (a, z + 0.6), (a + 11.0, z), (a, z - 0.6), (a - 11.0, z)], 0.0);
                for q in q.windows(2) {
                    o.push(add(rod(q[0], q[1], 0.19), 0.03));
                }
                o.push(add(Sphere(g.on(a, z, 0.05).0, 0.26), 0.04));
            }
        }
    }
    // neck opening, bead collar
    for a in linspace(-105.0, 105.0, cfg.choose(17, 9)) {
        o.push(add(Sphere(g.on(a, 16.35 - 0.7 * a.to_radians().cos().max(0.0), 0.12).0, cfg.pick(0.31, 0.46)), 0.04));
    }
    let pendant = g.on(0.0, 15.0, 0.15).0;
    o.push(add(Ellipsoid(pendant, v(0.5, 0.36, 0.55), t.r), 0.05));
    // plaits over the shoulders, bound with ribbon; they lie on the cloth
    for x in [-1.0, 1.0] {
        let line = [
            l.p(x * 1.65, 0.3, -1.3),
            t.p(x * 1.75, -0.2, 17.2),
            g.on(x * 52.0, 15.7, 0.35).0,
            g.on(x * 40.0, 14.0, 0.3).0,
            g.on(x * 36.0, 12.0, 0.3).0,
            g.on(x * 34.0, 10.0, 0.3).0,
        ];
        o.push(add(curve(&line[..5], &[0.5]), 0.08));
        o.extend(plait(cfg, &line, t.dir(0.3 * x, -1.0, 0.0), 0.85));
        for i in [2, 3, 4] {
            o.push(add(hoop(line[i], line[i + 1] - line[i - 1], 0.72, cfg.pick(0.3, 0.42)), 0.05));
        }
        // ends of the ribbon
        for (da, dz) in [(-7.0, -1.6), (8.0, -1.9)] {
            o.push(add(curve(&[line[4], g.on(x * 36.0 + 0.6 * da, 11.2, 0.55).0, g.on(x * 36.0 + da, 12.0 + dz, 0.25).0], &[cfg.pick(0.32, 0.45)]), 0.05));
        }
    }
    o.push(add(g, 0.12));
    o
}

/// Beaker along `d` round c, painted with a band of signs.
fn beaker(cfg: &Cfg, c: V3, d: V3) -> Vec<Op> {
    let r = cfg.pick(1.2, 1.35);
    vec![
        add(Disc(c - d * CUP, c + d * CUP, r, 0.1), 0.02),
        add(hoop(c + d * (CUP - 0.25), d, r - 0.05, cfg.pick(0.25, 0.32)), 0.04),
        add(hoop(c - d * (CUP - 0.3), d, r - 0.05, cfg.pick(0.25, 0.32)), 0.04),
    ]
}

fn pouring(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let r = cfg.pick(1.2, 1.35);
    let (c, d) = high_cup();
    let s = spout();
    let low = low_cup();
    let mut o = beaker(cfg, c, d);
    o.push(sub(Disc(c - d * 0.9, c + d * (CUP + 1.0), 0.82, 0.1), 0.05));
    o.extend(beaker(cfg, low, UP));
    // the foam stands over the rim and runs down on one side
    let top = low + UP * CUP;
    for (x, y, r) in [(0.0, 0.0, 0.85), (0.6, -0.25, 0.55), (-0.55, -0.4, 0.6), (-0.3, 0.6, 0.55), (0.5, 0.5, 0.5), (0.1, -0.85, 0.5)] {
        o.push(add(Sphere(top + v(x, y, 0.05), r), 0.08));
    }
    o.push(add(curve(&[top + v(0.1, -0.95, 0.1), low + v(0.15, -r - 0.05, 0.9), low + v(0.12, -r - 0.05, 0.1)], &[0.42, cfg.pick(0.32, 0.45), 0.42]), 0.08));
    // the hands
    let ha = c - d * 0.4;
    let hold = Hold { c: ha, axis: d, rh: r, out: shoulder(-1.0) - ha, thumb: 1.0 };
    o.extend(arm(cfg, shoulder(-1.0), hold, b.dir(-1.0, 0.3, -0.5), 1.05, 1.0).0);
    let hb = low - UP * 0.25;
    let hold = Hold { c: hb, axis: UP, rh: r, out: (shoulder(1.0) - hb).perp(UP), thumb: 1.0 };
    o.extend(arm(cfg, shoulder(1.0), hold, b.dir(0.9, 0.1, -0.9), 1.05, 1.0).0);
    // the stream, a little uneven
    let w = cfg.pick(0.44, 0.55);
    o.push(add(curve(&[s[0], s[1], s[2]], &[0.55, 0.6, w]), 0.08));
    o.push(add(Cone(s[2], top, w, w + 0.06), 0.05));
    o.push(add(Ellipsoid(mix(s[2], top, 0.42), v(w + 0.12, w + 0.12, 0.8), M3::ID), 0.2));
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let who = Woman {
        look: (0.04, 0.02),
        brows: [0.22, 0.05],
        nose: (0.55, 0.3),
        broad: 1.04,
        mouth: [[-0.55, -1.98, -1.2], [-0.2, -2.12, -1.36], [0.25, -2.12, -1.35], [0.62, -1.95, -1.12]],
    };
    let mut o = woman(cfg, &l, &who);
    // the moustache of foam
    for (x, r) in [(-0.62, 0.22), (-0.34, 0.27), (0.0, 0.26), (0.34, 0.27), (0.64, 0.22)] {
        let r = cfg.pick(r, r + 0.1);
        o.push(add(l.sphere([x, -2.06 + 0.35 * x * x, -1.0 - 0.18 * x * x], r), 0.05));
    }
    o.extend(ear_spools(cfg, &l, 1.95));
    // plait laid over the head from ear to ear, the ribbon wound through it
    let crown: Vec<V3> = linspace(-84.0, 84.0, 9).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); l.p(2.05 * s, 0.05, 0.45 + 1.95 * c) }).collect();
    o.push(add(curve(&crown, &[0.6]), 0.08));
    o.extend(plait(cfg, &crown, l.dir(0.0, -1.0, 0.0), 1.1));
    for i in cfg.choose(vec![1, 2, 3, 4, 5, 6, 7], vec![2, 4, 6]) {
        let d = crown[i + 1] - crown[i - 1];
        o.push(add(hoop(crown[i], d.unit() + l.dir(0.0, -0.5, 0.0), 0.86, cfg.pick(0.25, 0.4)), 0.05));
    }
    // bow over the right ear
    let k = l.p(-1.95, -0.65, 1.25);
    o.push(add(Sphere(k, 0.5), 0.08));
    for (x, z) in [(-0.95, 0.75), (-0.9, -0.55)] {
        let e = k + l.r * v(x, -0.15, z);
        o.push(add(Ellipsoid(mix(k, e, 0.75), v(0.42, 0.72, cfg.pick(0.36, 0.48)), crate::geom::basis(l.dir(0.0, -1.0, 0.0), e - k)), 0.08));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![paved(cfg, DIAM, 4.6, 1819)];
    ops.extend(wares(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(pouring(cfg));
    // a splash that missed
    for (i, a) in linspace(0.3 * TAU, 0.8 * TAU, 4).enumerate() {
        let c = low_cup().with_z(H + PAVE) + v(a.cos(), a.sin(), 0.0) * (0.5 + 0.35 * i as f64);
        let r = 0.7 - 0.09 * i as f64;
        ops.push(add(Ellipsoid(c, v(r, 0.9 * r, cfg.pick(0.22, 0.32)), M3::ID), 0.15));
    }
    let l = head_frame();
    let crown = l.p(0.0, 0.05, 2.4)[2] + 0.85 - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
