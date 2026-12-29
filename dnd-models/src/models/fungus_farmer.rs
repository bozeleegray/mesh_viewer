//! Fungus Farmer (#1707), deep gnome, Small NPC, 25 mm base: the mushroom is taller than she is, and it has begun to fall before
//! she was through with the sickle. The beetle on the cap goes on eating.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::arctic::{hand, woman, Eyes};
use crate::kits::city::leg;
use crate::kits::faces::pointed_ears;
use crate::kits::folk::*;
use crate::kits::fungus::{bracket, cap, toadstool};
use crate::kits::rustic::{apron, arm, basket_in, Hold};
use crate::noise::{Noise2, Noise3};
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Op, Sphere, Tube};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Scale of her clothes, and of her arms.
const S: f64 = 0.74;
const REACH: f64 = 0.82;
/// Cave floor and the two steps of the bed.
const ROCK: f64 = 0.45;
const BED: [f64; 2] = [1.3, 2.3];
/// Height of the cut.
const CUT: f64 = 7.0;
const CAP_R: f64 = 5.2;

// ---------------------------------------------------------------- frames

/// Where she stands, turned to the stalk.
fn stand() -> Local {
    Local(at(-4.7, 0.7, ROCK), rot(0.0, 0.0, 60.0), 1.0)
}
/// Trunk from the pelvis up; shoulders at (2.3, 0, 5.9).
fn trunk() -> Local {
    Local(stand().p(0.0, 0.0, 4.5), stand().r * rot(9.0, -3.0, 0.0), S)
}
/// Face up to what is coming down.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.4, 10.0), rot(0.0, 0.0, 78.0) * rot(-14.0, 6.0, 0.0), 0.94)
}
/// Middle line of the stalk.
fn stalk() -> [V3; 5] {
    [at(5.4, -2.9, 1.2), at(4.7, -2.8, 4.0), at(4.3, -2.6, CUT), at(3.7, -2.5, 11.4), at(2.8, -2.4, 15.6)]
}
fn cap_frame() -> Local {
    Local(at(2.7, -2.4, 16.0), basis(v(-0.27, 0.02, 1.0), v(0.2, 1.0, 0.0)), 1.0)
}
/// Under the rim of the cap: her left hand.
fn prop() -> V3 {
    at(0.6, 1.9, 14.0)
}
/// The handle of the sickle: her right fist, and its direction toward the blade.
fn sickle_hand() -> (V3, V3) {
    (at(0.2, -4.7, CUT - 0.5), v(1.0, -0.28, 0.16).unit())
}

// ---------------------------------------------------------------- base

/// Rock, and the compost bed in two steps with a board before each.
fn bed(cfg: &Cfg) -> Vec<Op> {
    let (big, small) = (Noise2::new(2.2, 1707), Noise2::new(0.7, 1708));
    let fine = cfg.pick(0.13, 0.05);
    // distance over the edge of a step that runs across the base
    let step = |x: f64, y: f64, d: f64| 0.86 * x - 0.5 * y - d;
    let mut o = vec![ground(base_dims(DIAM).2, 3.4, move |x, y| {
        let (a, b) = (smoothstep(-0.12, 0.12, step(x, y, 0.7)), smoothstep(-0.12, 0.12, step(x, y, 4.3)));
        let h = ROCK + (BED[0] - ROCK) * a + (BED[1] - BED[0]) * b;
        h + 0.13 * big.at(x, y) + fine * small.at(x, y) * (0.4 + a)
    })];
    let along = v(0.5, 0.86, 0.0);
    for (d, z, l0, l1) in [(0.7, BED[0], -9.8, 9.6), (4.3, BED[1], -9.0, 8.6)] {
        let c = at(0.86 * d, -0.5 * d, 0.0);
        let (a, b) = (c + along * l0, c + along * l1);
        let mid = (a + b) * 0.5 + UP * (0.5 * z + 0.05);
        let m = M3([along.cross(UP), along, UP]);
        o.push(add(Cuboid(mid, v(0.32, 0.5 * (b - a).len(), 0.5 * z + 0.12), 0.12, m), 0.05));
        for t in [0.12, 0.42, 0.7, 0.92] {
            // pegs that hold the board
            let p = mix(a, b, t) + m.0[0] * 0.5;
            o.push(add(Cone(p, p + UP * (z + 0.45), 0.4, 0.36), 0.05));
        }
    }
    // what is still small
    for (x, y, r, len, seed) in [(8.7, 1.4, 1.25, 2.2, 1), (7.4, 3.6, 0.95, 1.5, 2), (9.6, -1.2, 0.8, 1.3, 3), (5.6, 4.6, 1.1, 1.7, 4), (6.6, 6.9, 0.75, 1.2, 5), (0.6, -8.7, 0.85, 1.3, 6), (3.0, -8.4, 1.15, 1.9, 7)] {
        let z = if 0.86 * x - 0.5 * y > 4.3 { BED[1] } else { BED[0] };
        toadstool(cfg, at(x, y, z - 0.1), UP, r, len, seed, &mut o);
    }
    o
}

/// The big one: stalk, half cut through, two shelf fungi, the cap.
fn mushroom(cfg: &Cfg) -> Vec<Op> {
    let p = stalk();
    let grain = Noise3::new(1.2, 1709);
    let q = spline(&p, 6);
    let n = q.len();
    let table = [(0.0, 2.35), (0.2, 1.75), (0.45, 1.5), (0.8, 1.3), (1.0, 1.55)];
    let r: Vec<f64> = (0..n).map(|i| interp(i as f64 / (n - 1) as f64, &table)).collect();
    let foot = p[2];
    let amp = cfg.pick(0.11, 0.08);
    let fibers = move |x: V3| {
        // fibers that run up the stalk
        let a = (x[1] - foot[1]).atan2(x[0] - foot[0] + 0.14 * (x[2] - foot[2]));
        amp * (11.0 * a + 1.5 * grain.at(x)).sin() + 0.12 * grain.at(x)
    };
    let mut o = vec![add(Displace(Tube::new(&q, &r, true), fibers, 0.25), 0.25)];
    o.push(add(Disc(at(3.82, -2.5, 10.9), at(3.72, -2.5, 11.4), 1.95, 0.25), 0.12)); // ring
    // the cut gapes on the side away from her
    let k = p[2] + v(1.3, -0.35, 0.05);
    o.push(sub(union![0.05; Ellipsoid(k, v(1.55, 2.2, cfg.pick(0.36, 0.42)), rot(0.0, 9.0, 0.0)), Ellipsoid(k + UP * 0.25, v(1.35, 2.1, 0.34), rot(0.0, -6.0, 0.0))], 0.05));
    bracket(cfg, at(5.7, -3.9, 4.3), v(0.4, -1.0, 0.0), 1.35, &mut o);
    bracket(cfg, at(5.0, -1.6, 9.7), v(0.75, 0.6, 0.0), 1.2, &mut o);
    cap(cfg, crate::kits::sculpt::Local::new(cap_frame().c, cap_frame().r, 1.0), CAP_R, 2.9, 17, &mut o);
    o
}

/// Blind cave beetle: feelers longer than its body, no eyes, its jaws in the edge of the cap.
fn beetle(cfg: &Cfg) -> Vec<Op> {
    let c = cap_frame();
    let up = c.dir(0.25, -0.35, 1.0);
    let m = basis(up, v(-0.5, 0.86, 0.0));
    let l = Local(c.p(1.7, -1.7, 2.35), m, 1.0);
    let mut o = vec![
        add(l.ell([0.0, 0.8, 0.75], [1.15, 1.65, 0.95]), 0.06),
        add(l.ell([0.0, -0.95, 0.65], [0.85, 0.65, 0.65]), 0.08),
        add(l.ell([0.0, -1.7, 0.5], [0.55, 0.5, 0.45]), 0.08),
        sub(l.tube(&[[0.0, -0.4, 1.4], [0.0, 0.8, 1.78], [0.0, 2.4, 1.0]], &[cfg.pick(0.12, 0.18)]), 0.04),
    ];
    let t = cfg.pick(0.27, 0.42);
    for s in SIDES {
        o.push(add(l.tube(&[[0.3 * s, -2.0, 0.6], [1.0 * s, -2.7, 1.3], [2.1 * s, -2.2, 1.9], [2.9 * s, -0.8, 1.7]], &[t]), 0.05));
        o.push(add(l.tube(&[[0.3 * s, -2.05, 0.4], [0.42 * s, -2.5, 0.25], [0.1 * s, -2.7, 0.1]], &[t]), 0.05));
        for (y, dx, dy) in [(-1.0, 1.7, -1.6), (0.0, 2.1, 0.2), (1.0, 1.9, 1.9)] {
            o.push(add(l.tube(&[[0.7 * s, y, 0.5], [1.35 * s, 0.5 * (y + dy), 0.95], [dx * s, dy, -0.25]], &[t]), 0.05));
        }
        if !cfg.fdm {
            for x in [0.35, 0.7] {
                o.push(sub(l.tube(&[[x * s, -0.4, 1.5 - 0.4 * x], [1.05 * x * s, 0.8, 1.75 - 0.5 * x * x], [0.7 * x * s, 2.2, 1.1]], &[0.09]), 0.04));
            }
        }
    }
    // crumbs beside it
    for (x, y) in [(0.9, -3.0), (-0.7, -2.9)] {
        o.push(add(l.sphere([x, y, 0.0], cfg.pick(0.34, 0.45)), 0.05));
    }
    o
}

// ---------------------------------------------------------------- the farmer

type Cloth = Gown<fn(f64, f64) -> f64>;

/// Quilted smock to the knees.
fn smock() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.2 * (8.0 * a).cos() * ((1.5 - z) / 3.0).clamp(0.0, 1.0)
    }
    let rows = vec![[-2.6, 3.7, 3.4, 0.0, 0.0], [-0.6, 3.4, 3.1, 0.0, -0.05], [1.4, 3.2, 2.9, 0.0, -0.1], [3.4, 3.1, 2.55, 0.0, -0.05], [5.4, 3.0, 2.2, 0.0, 0.05], [6.8, 2.3, 1.8, 0.0, 0.1], [7.9, 1.5, 1.4, 0.0, 0.1]];
    Gown { rows, folds, frame: trunk() }
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l, g) = (stand(), trunk(), head_frame(), smock());
    let mut o = Vec::new();
    // feet wide apart, the front one against the board
    for (s, x, y) in [(-1.0, -1.7, -1.3), (1.0, 1.75, 1.2)] {
        o.extend(leg(cfg, t.p(1.3 * s, 0.0, -0.2), b.p(x, y, 0.92), b.dir(0.4 * s, -1.0, 0.0), b.dir(0.4 * s, -1.0, 0.0), (2.1, 2.1), 0.82, true).0);
    }
    o.push(add(g.band(0.0, 360.0, -2.35, 0.0, cfg.pick(0.32, 0.46)), 0.07));
    // apron, its strings tied behind, pocket
    const HALF: &[(f64, f64)] = &[(-2.0, 2.5), (1.2, 2.3), (2.4, 1.7), (5.2, 1.3)];
    let mut sheet = smock();
    sheet.rows = vec![[-2.0, 3.95, 3.7, 0.0, -0.05], [0.0, 3.65, 3.4, 0.0, -0.1], [1.4, 3.5, 3.2, 0.0, -0.1], [3.4, 3.4, 2.9, 0.0, -0.05], [5.2, 3.3, 2.6, 0.0, 0.05]];
    o.push(add(g, 0.2));
    o.extend(apron(cfg, sheet, HALF));
    let g = smock();
    let r = cfg.pick(0.3, 0.44);
    o.push(add(g.band(30.0, 330.0, 1.5, 0.05, r), 0.06));
    for s in SIDES {
        o.push(add(curve(&g.line(&[(24.0 * s, 5.0), (34.0 * s, 6.4), (70.0 * s, 7.2), (120.0 * s, 7.4)], 0.2), &[r]), 0.06));
    }
    o.push(add(curve(&g.line(&[(-22.0, 1.1), (-20.0, -0.4), (0.0, -0.7), (20.0, -0.4), (22.0, 1.1)], 0.45), &[r]), 0.07));
    // cloth mask pulled down round the neck, with a knot behind
    o.push(add(Cone(t.p(0.0, 0.1, 6.8), l.p(0.0, 0.4, -1.3), 1.1, 1.05), 0.3));
    for (z, k) in [(8.0, 0.5), (8.55, 0.44)] {
        let ring: Vec<[f64; 3]> = linspace(0.0, 360.0, 15).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [1.85 * s, 0.05 - 1.85 * c, z - 0.5 * c] }).collect();
        o.push(add(t.tube(&ring, &[k]), 0.1));
    }
    o.push(add(t.ell([0.0, -2.15, 7.0], [1.2, 0.6, 0.85]), 0.2));
    o
}

/// Basket on her back with two straps, the harvest in it; the sieve hangs on it.
fn harvest(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let l = Local(t.p(0.0, 4.4, 0.4), t.r * rot(-7.0, 0.0, 0.0), 1.0);
    let mut o = basket_in(cfg, &l, 1.75, 4.6, 0.12);
    for (i, (x, y, r, a)) in [(-0.8, -0.5, 1.15, v(-0.5, -0.3, 1.0)), (0.9, 0.2, 1.05, v(0.5, 0.2, 1.0)), (-0.2, 1.1, 0.95, v(-0.2, 0.7, 1.0))].into_iter().enumerate() {
        toadstool(cfg, l.p(x, y, 3.7), l.r * a.unit(), r, 1.1, 20 + i as i64, &mut o);
    }
    let r = cfg.pick(0.34, 0.46);
    let g = smock();
    for s in SIDES {
        let mut line = g.line(&[(150.0 * s, 6.6), (80.0 * s, 7.0), (44.0 * s, 5.8), (58.0 * s, 3.8), (105.0 * s, 2.4)], 0.15);
        line.insert(0, l.p(1.0 * s, -1.9, 4.2));
        line.push(l.p(1.2 * s, -1.4, 0.8));
        o.push(add(curve(&line, &[r]), 0.07));
    }
    // sieve: a hoop with a net
    let n = l.dir(-1.0, 0.25, 0.1);
    let c = l.p(-2.45, 0.2, 2.2);
    let m = basis(n, UP);
    o.push(add(Disc(c - n * 0.45, c + n * 0.4, 1.65, 0.12), 0.06));
    o.push(sub(Disc(c + n * 0.05, c + n * 1.0, 1.25, 0.05), 0.04));
    for u in cfg.choose(vec![-0.8, -0.4, 0.0, 0.4, 0.8], vec![-0.5, 0.5]) {
        let w = (1.4f64 * 1.4 - u * u).sqrt();
        for (a, b) in [(m.0[0], m.0[1]), (m.0[1], m.0[0])] {
            let p = c + n * 0.05 + a * u;
            o.push(add(Cone(p - b * w, p + b * w, cfg.pick(0.15, 0.27), cfg.pick(0.15, 0.27)), 0.03));
        }
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    // left hand flat against the underside of the rim
    let sh = t.p(2.4, 0.0, 5.7);
    let c = prop();
    let f = v(0.62, -0.55, 0.5).unit();
    let up = v(-0.27, 0.02, 1.0);
    let (e, w) = two_bone(sh, c - f * 1.0, 4.1 * REACH, 3.9 * REACH, v(-0.3, 1.0, -0.3));
    let mut o = sleeved(cfg, sh, e, w, REACH);
    o.push(add(Cone(w, c, 0.52, 0.5), 0.2));
    o.extend(hand(cfg, c, f, up, 1.0, true, [(4.0, 1.0), (2.0, 1.05), (4.0, 1.0), (8.0, 0.95)], 0.1));
    // right hand on the sickle
    let (h, d) = sickle_hand();
    let r = cfg.r_haft(0.45);
    let hold = Hold { c: h, axis: d, rh: r, out: v(-0.5, -0.1, 0.9), thumb: 1.0 };
    o.extend(arm(cfg, t.p(-2.4, 0.0, 5.7), hold, v(-0.6, -0.9, -0.3), REACH, 0.95).0);
    o.push(add(Cone(h - d * 1.5, h + d * 1.5, r + 0.05, r), 0.05));
    o.push(add(Sphere(h - d * 1.55, r + 0.18), 0.05));
    // blade round the back of the stalk, sharp inside
    let k = h + d * 1.5;
    let c = stalk()[2];
    let line = [k, k + d * 1.4 - UP * 0.05, at(4.3, -5.4, CUT), at(6.5, -4.2, CUT + 0.05), at(6.9, -2.0, CUT + 0.1), at(5.7, -0.4, CUT + 0.1)];
    let q = spline(&line, 6);
    let n = q.len();
    let th = cfg.pick(0.27, 0.4);
    for i in 1..n {
        let t = i as f64 / (n - 1) as f64;
        let wide = 0.72 * (1.0 - t * t) + 0.3;
        let (a, b) = (q[i - 1], q[i]);
        let inward = (c - b).perp(UP).perp((b - a).unit()).unit();
        for x in [0.0, 0.5, 1.0] {
            let y = inward * (wide * x);
            o.push(add(Cone(a + y, b + y, th * (1.0 - 0.25 * x), th * (1.0 - 0.25 * x)), 0.06));
        }
    }
    o.push(add(hoop(k, d, r + 0.12, cfg.pick(0.3, 0.4)), 0.05));
    o
}

/// Bald, goggles on, the mouth an O.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mouth = [[-0.2, -1.95, -1.36], [0.0, -2.0, -1.36], [0.2, -1.95, -1.36]];
    let mut o = woman(cfg, &l, Eyes::Open(0.0, 0.0), [(1.25, 0.2), (1.2, 0.3)], &mouth);
    o.push(add(l.ell([0.0, 0.35, 0.75], [2.15, 2.4, 2.2]), 0.25)); // a high skull
    o.push(add(l.ell([0.0, -2.5, -0.6], [0.5, 0.5, 0.46]), 0.12)); // and a big nose
    o.push(add(l.ell([0.0, -1.7, -1.5], [0.66, 0.48, 0.62]), 0.12));
    o.push(sub(l.ell([0.0, -2.2, -1.5], [0.33, 0.45, 0.38]), 0.06));
    o.extend(pointed_ears(cfg, &l, [1.3, 0.7, 0.4]));
    // goggles: two short tubes with panes, the strap round the head
    for s in SIDES {
        let (c, n) = (l.p(0.86 * s, -2.05, 0.12), l.dir(0.3 * s, -1.0, 0.05));
        o.push(add(Disc(c - n * 0.6, c + n * 0.45, 0.86, 0.12), 0.05));
        o.push(add(hoop(c + n * 0.42, n, 0.7, cfg.pick(0.25, 0.32)), 0.04));
        o.push(sub(Disc(c + n * 0.3, c + n * 1.0, 0.52, 0.05), 0.03));
        o.push(add(Ellipsoid(c + n * 0.2, v(0.55, 0.55, 0.25), basis(n, UP)), 0.02));
    }
    o.push(add(l.cone([-0.35, -2.25, 0.15], [0.35, -2.25, 0.15], cfg.pick(0.3, 0.42), cfg.pick(0.3, 0.42)), 0.05));
    let strap: Vec<[f64; 3]> = linspace(42.0, 318.0, 17).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [2.14 * s, 0.35 - 2.4 * c, 0.25 + 0.3 * (1.0 - c)] }).collect();
    o.push(add(l.tube(&strap, &[cfg.pick(0.36, 0.46)]), 0.06));
    if !cfg.fdm {
        for (z, w) in [(1.75, 0.7), (2.1, 0.6)] {
            // wrinkles of the brow
            o.push(sub(l.tube(&[[-w, -1.72, z], [0.0, -1.85, z + 0.1], [w, -1.72, z]], &[0.09]), 0.05));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = bed(cfg);
    ops.extend(mushroom(cfg));
    ops.extend(beetle(cfg));
    ops.extend(body(cfg));
    ops.extend(harvest(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    let crown = head_frame().p(0.0, 0.3, 2.95)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
