//! Ore Crusher (#1838), duergar, Medium NPC, 25 mm base: the next boulder goes into the mill as gravel, like all of them. The vein
//! of gold in it, as thick as a finger, is on the side that she does not see.
use crate::bases::{base_dims, Stones};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::hand;
use crate::kits::city::leg;
use crate::kits::faces::{pointed_ears, woman, Woman};
use crate::kits::folk::*;
use crate::kits::rustic::apron;
use crate::kits::temple_folk::bare_arm;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Func, Op, Sphere, Tube};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
const ROCK: f64 = 0.55;
/// The boulder: its middle and radii.
const LOAD: [f64; 3] = [3.9, 3.1, 2.8];

// ---------------------------------------------------------------- frames

fn stand() -> Local {
    Local(at(-1.5, 2.2, ROCK), rot(0.0, 0.0, 18.0), 1.0)
}
/// Trunk from the pelvis up, bent a little back; shoulders at (3.2, 0.1, 6.2).
fn trunk() -> Local {
    Local(stand().p(0.0, 0.0, 6.7), stand().r * rot(-5.0, 0.0, 0.0), 1.0)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.75, 9.8), stand().r * rot(8.0, 4.0, 0.0), 1.03)
}
fn load() -> Local {
    Local(stand().p(0.0, 0.1, 22.9), stand().r * rot(0.0, 4.0, 0.0), 1.0)
}
/// The foot of the mill, its open sides toward her and away from her.
fn mill() -> Local {
    Local(at(5.7, -3.9, ROCK), rot(0.0, 0.0, 58.0), 1.0)
}

// ---------------------------------------------------------------- the works

fn rubble(cfg: &Cfg) -> Vec<Op> {
    let (slab, dust) = (Stones::new(4.2, 1838, 0.4, ROCK), Noise2::new(1.1, 1839));
    let fine = cfg.pick(0.09, 0.03);
    let mut o = vec![ground(base_dims(DIAM).2, 2.4, move |x, y| {
        // ground stone heaped up on both sides of the mill
        let heap = 1.35 * (-((x - 2.2) / 2.6).powi(2) - ((y + 7.4) / 2.2).powi(2)).exp() + 0.9 * (-((x - 8.6) / 1.9).powi(2) - ((y - 0.4) / 2.6).powi(2)).exp();
        slab.at(x, y).max(heap * 1.3 - 0.1) + fine * dust.at(x, y)
    })];
    let mut rng = Rng::new(1838);
    for (x, y, z, r) in [(2.0, -7.6, 1.6, 1.0), (0.3, -8.0, 0.9, 0.8), (3.4, -8.6, 1.2, 0.85), (1.4, -6.1, 1.1, 0.7), (-1.4, -7.3, 0.6, 0.75), (-2.7, -9.2, 0.55, 0.9), (0.9, -9.8, 0.6, 0.6), (8.8, 0.6, 1.4, 0.9), (9.7, 2.1, 0.7, 0.75), (8.3, 2.6, 0.7, 0.6), (-0.9, -5.4, 0.55, 0.5)] {
        let s = cfg.pick(1.0, 1.1) * r;
        let m = rot(rng.uniform(0.0, 90.0), rng.uniform(0.0, 90.0), rng.uniform(0.0, 90.0));
        o.push(add(boulder(at(x, y, z), v(s, 0.85 * s, 0.75 * s), m, rng.integers(1, 9999) as u64), 0.04));
    }
    o
}

/// Mortar trough between two posts, two stamps shod with iron in their guide: one down, one drawn up.
fn stamps(cfg: &Cfg) -> Vec<Op> {
    let l = mill();
    let mut o = Vec::new();
    let worn = Noise2::new(1.2, 1841);
    let trough = move |p: V3| {
        let q = l.local(p);
        let (x, y, z) = (q[0].abs(), q[1].abs(), q[2]);
        let out = smax(smax(x - 2.55, y - 1.75, 0.2), (z - 2.4 - 0.16 * worn.at(q[0], q[1])).max(-0.7 - z), 0.15);
        let hole = smax(smax(x - 1.95, y - 1.15, 0.3), 1.35 - z, 0.3);
        smax(out, -hole, 0.12)
    };
    let e = l.r.extent(v(2.7, 1.9, 1.7));
    let c = l.p(0.0, 0.0, 1.0);
    o.push(add(Func(trough, c - e, c + e), 0.05));
    for z in [0.55, 1.9] {
        // iron straps round the stone
        for y in SIDES {
            o.push(add(l.cuboid([0.0, 1.78 * y, z], [2.6, 0.2, cfg.pick(0.27, 0.36)], 0.06), 0.05));
        }
    }
    for s in SIDES {
        // posts with a foot and a brace, sawn off above the guide
        o.push(add(l.cuboid([3.05 * s, 0.0, 5.2], [0.62, 0.8, 5.6], 0.12), 0.05));
        o.push(add(l.cuboid([3.05 * s, 0.0, 0.1], [0.72, 2.3, 0.6], 0.12), 0.05));
        for y in SIDES {
            o.push(add(l.cone([3.05 * s, 2.0 * y, 0.6], [3.05 * s, 0.55 * y, 3.2], 0.42, 0.42), 0.08));
        }
        o.push(add(l.cuboid([0.0, 0.95 * s, 8.4], [3.6, 0.36, 0.72], 0.1), 0.05));
        for x in SIDES {
            o.push(add(Sphere(l.p(3.05 * x, 1.32 * s, 8.4), cfg.pick(0.42, 0.52)), 0.05));
        }
    }
    for (x, z) in [(-0.98, 1.3), (0.98, 4.6)] {
        o.push(add(l.disc([x, 0.0, z], [x, 0.0, z + 1.9], 0.82, 0.82, 0.12), 0.05));
        o.push(add(l.cuboid([x, 0.0, 0.5 * (z + 12.6)], [0.52, 0.64, 0.5 * (12.6 - z)], 0.1), 0.1));
        for h in [0.3, 1.6] {
            o.push(add(hoop(l.p(x, 0.0, z + h), UP, 0.82, cfg.pick(0.24, 0.32)), 0.05));
        }
        // tappet by which the cam lifts it
        o.push(add(l.cuboid([x, 0.0, z + 5.0], [0.72, 0.85, 0.42], 0.1), 0.05));
    }
    // what lies under the raised stamp
    for (i, (x, y, r)) in [(0.6, -0.5, 0.7), (1.35, 0.35, 0.65), (0.5, 0.6, 0.6)].into_iter().enumerate() {
        o.push(add(boulder(l.p(x, y, 1.75), v(r, r, 0.85 * r), rot(20.0 * i as f64, 15.0, 0.0), 60 + i as u64), 0.04));
    }
    o
}

/// Tub of staves, full of ore that has been picked over.
fn ore_tub(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-7.0, -4.7, ROCK - 0.05), rot(0.0, 0.0, 15.0), 1.0);
    let staves = cfg.pick(0.09, 0.06);
    let wall = move |p: V3| {
        let q = l.local(p);
        let (d, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let r = 1.85 + 0.12 * q[2] - staves * (0.5 + 0.5 * (13.0 * a).cos()).powi(6);
        smax(smax((d - r) * 0.95, -(d - r + 0.55).max(2.0 - q[2]), 0.08), (-0.2 - q[2]).max(q[2] - 3.0), 0.12)
    };
    let mut o = vec![add(Func(wall, l.p(0.0, 0.0, 0.0) - v(2.8, 2.8, 0.5), l.p(0.0, 0.0, 3.0) + v(2.8, 2.8, 0.4)), 0.05)];
    for (z, r) in [(0.6, 1.92), (2.3, 2.12)] {
        o.push(add(hoop(l.p(0.0, 0.0, z), UP, r, cfg.pick(0.25, 0.34)), 0.05));
    }
    for s in SIDES {
        o.push(add(l.tube(&[[2.1 * s, -0.55, 2.7], [2.55 * s, -0.4, 3.2], [2.55 * s, 0.4, 3.2], [2.1 * s, 0.55, 2.7]], &[cfg.pick(0.34, 0.46)]), 0.06));
    }
    for (i, (x, y, z, r)) in [(-0.85, -0.6, 2.5, 0.95), (0.75, -0.75, 2.6, 0.85), (0.1, 0.8, 2.6, 1.05), (-0.1, -0.2, 3.3, 0.85), (1.1, 0.5, 2.5, 0.7)].into_iter().enumerate() {
        o.push(add(boulder(l.p(x, y, z), v(r, 0.9 * r, 0.8 * r), rot(35.0 * i as f64, 20.0, 50.0 * i as f64), 80 + i as u64), 0.04));
    }
    o
}

/// The boulder, the vein across the side away from her.
fn stone(cfg: &Cfg) -> Vec<Op> {
    let l = load();
    let r = v(LOAD[0], LOAD[1], LOAD[2]);
    let mut o = vec![add(boulder(l.c, r, l.r, 1838), 0.05)];
    // points of the surface by the angle from the front and the height
    let on = |a: f64, h: f64, k: f64| {
        let (s, c) = a.to_radians().sin_cos();
        let w = (1.0 - h * h).sqrt();
        l.p(k * LOAD[0] * s * w, -k * LOAD[1] * c * w, k * LOAD[2] * h)
    };
    let vein: Vec<V3> = [(-58.0, 0.55), (-38.0, 0.2), (-20.0, 0.25), (-4.0, -0.15), (14.0, -0.1), (30.0, -0.5)].map(|(a, h)| on(a, h, 0.93)).to_vec();
    o.push(add(curve(&vein, &[0.3, 0.5, 0.62, 0.58, 0.6, 0.34]), 0.06));
    o.push(add(curve(&[vein[2], on(-14.0, 0.55, 0.94), on(4.0, 0.75, 0.92)], &[0.5, 0.42, 0.32]), 0.06));
    for (a, h, r) in [(-26.0, 0.12, 0.72), (6.0, -0.22, 0.8), (-46.0, 0.42, 0.55), (22.0, -0.2, 0.5)] {
        o.push(add(Sphere(on(a, h, 0.94), r), 0.05));
    }
    if !cfg.fdm {
        for (a, h0, h1) in [(48.0, 0.6, -0.3), (150.0, 0.5, -0.5), (-110.0, 0.4, -0.4)] {
            o.push(sub(curve(&[on(a, h0, 1.0), on(a + 9.0, 0.5 * (h0 + h1), 0.99), on(a - 3.0, h1, 1.0)], &[0.13]), 0.06));
        }
    }
    o
}

// ---------------------------------------------------------------- the crusher

type Cloth = Gown<fn(f64, f64) -> f64>;

fn shirt() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.18 * (7.0 * a).cos() * ((1.0 - z) / 3.0).clamp(0.0, 1.0)
    }
    let rows = vec![[-3.0, 3.85, 3.45, 0.0, 0.0], [-0.8, 3.6, 3.15, 0.0, 0.0], [1.4, 3.25, 2.75, 0.0, 0.0], [3.6, 3.45, 2.7, 0.0, 0.0], [5.7, 3.5, 2.45, 0.0, 0.05], [6.8, 2.6, 1.95, 0.0, 0.1], [7.7, 1.75, 1.6, 0.0, 0.1]];
    Gown { rows, folds, frame: trunk() }
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l, g) = (stand(), trunk(), head_frame(), shirt());
    let mut o = Vec::new();
    for (s, x, y) in [(-1.0, -2.7, 0.9), (1.0, 2.7, -1.2)] {
        o.extend(leg(cfg, t.p(1.6 * s, 0.0, -0.4), b.p(x, y, 1.2), b.dir(0.5 * s, -1.0, 0.0), b.dir(0.55 * s, -1.0, 0.0), (3.3, 3.2), 1.05, true).0);
    }
    for s in SIDES {
        o.push(add(t.ell([1.3 * s, -1.75, 4.5], [1.45, 1.1, 1.3]), 0.6));
    }
    let r = cfg.pick(0.34, 0.48);
    o.push(add(g.band(0.0, 360.0, -2.75, 0.0, r), 0.08));
    o.push(add(g, 0.25));
    // apron of hide with a bib, scorched along the edge
    const HALF: &[(f64, f64)] = &[(-2.6, 2.7), (1.4, 2.5), (2.6, 1.9), (5.3, 1.5)];
    let mut sheet = shirt();
    sheet.rows = vec![[-2.6, 4.1, 3.75, 0.0, 0.0], [-0.6, 3.85, 3.45, 0.0, 0.0], [1.4, 3.55, 3.1, 0.0, 0.0], [3.6, 3.7, 3.25, 0.0, -0.15], [5.4, 3.7, 2.95, 0.0, -0.05]];
    o.extend(apron(cfg, sheet, HALF));
    let g = shirt();
    for s in SIDES {
        o.push(add(curve(&g.line(&[(28.0 * s, 5.2), (38.0 * s, 6.3), (90.0 * s, 7.1), (150.0 * s, 6.6), (180.0 * s, 5.4)], 0.2), &[r]), 0.07));
    }
    // belt
    o.push(add(g.band(0.0, 360.0, 0.9, 0.35, cfg.pick(0.5, 0.58)), 0.08));
    let (p, n) = g.on(6.0, 0.9, 0.85);
    o.push(add(hoop(p, n, 0.68, cfg.pick(0.3, 0.42)), 0.05));
    o.push(add(Cone(t.p(0.0, 0.1, 6.6), l.p(0.0, 0.4, -1.2), 1.65, 1.5), 0.4));
    o
}

/// Sledge through a loop of the belt, head up.
fn sledge(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let (p, n) = shirt().on(-97.0, 0.9, 1.15);
    let d = (t.dir(-0.06, 0.16, -1.0)).unit();
    let r = cfg.r_haft(0.5);
    let (a, b) = (p - d * 1.9, p + d * 5.5);
    let m = M3([n.perp(d).unit(), n.perp(d).unit().cross(d) * -1.0, d]);
    vec![
        add(Cone(a, b, r, r + 0.06), 0.05),
        add(Sphere(b, r + 0.2), 0.08),
        add(Cuboid(p - d * 1.7, v(0.85, 1.75, 0.95), 0.22, m), 0.05),
        add(hoop(p - d * 0.05, d, r + 0.2, cfg.pick(0.32, 0.44)), 0.12),
        add(Cone(p, p - n * 1.0, 0.45, 0.6), 0.1),
    ]
}

/// Thick bare arms, straight up under the load.
fn arms(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), load());
    let mut o = Vec::new();
    for s in SIDES {
        let sh = t.p(3.0 * s, 0.1, 6.0);
        // palm on the slope of the boulder's underside
        let h = v(0.72 * s, -0.05, 0.0);
        let w = -(1.0 - h[0] * h[0] - h[1] * h[1]).sqrt();
        let p = l.p(LOAD[0] * h[0], LOAD[1] * h[1], LOAD[2] * w);
        let n = l.dir(h[0] / LOAD[0], h[1] / LOAD[1], w / LOAD[2]).unit();
        let c = p + n * 0.3;
        let up = (l.dir(0.75 * s, -0.25, 1.0)).perp(n).unit();
        let (e, wr) = two_bone(sh, c - up * 1.1 + n * 0.15, 3.9, 3.7, t.dir(s, -0.5, 0.0));
        o.extend(bare_arm(cfg, [sh, e, wr], 1.22, 0.0));
        o.push(add(Cone(wr, c, 0.72, 0.62), 0.2));
        o.extend(hand(cfg, c, up, n * -1.0, 1.2, s > 0.0, [(6.0, 1.0), (4.0, 1.05), (6.0, 1.0), (10.0, 0.95)], 0.0));
        // rolled sleeve, wrapped wrist
        let u = (e - sh).unit();
        o.push(add(union![0.4; Sphere(sh, 1.65), Cone(sh, sh + u * 1.3, 1.65, 1.5)], 0.3));
        o.push(add(hoop(sh + u * 1.4, u, 1.38, cfg.pick(0.42, 0.52)), 0.08));
        for k in cfg.choose(vec![0.62, 0.72, 0.82], vec![0.68, 0.84]) {
            o.push(add(hoop(mix(e, wr, k), wr - e, 0.92 - 0.12 * k, cfg.pick(0.32, 0.42)), 0.07));
        }
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let (l, t) = (head_frame(), trunk());
    let who = Woman {
        look: (0.1, -0.05),
        brows: [0.0, 0.04],
        nose: (0.62, 0.4),
        broad: 1.18,
        mouth: [[-0.6, -1.85, -1.4], [-0.2, -2.05, -1.38], [0.2, -2.05, -1.38], [0.6, -1.85, -1.4]],
    };
    let mut o = woman(cfg, &l, &who);
    o.extend(pointed_ears(cfg, &l, [1.0, 0.6, 0.7]));
    // cloth over nose and mouth, its corner down on the breast, knotted at the nape
    o.push(add(union![0.4; l.ell([0.0, -0.95, -1.35], [1.8, 1.55, 1.25]), l.ell([0.0, -1.9, -0.75], [0.62, 0.75, 0.55]), l.cone([0.0, -1.45, -2.0], [0.0, -1.75, -3.5], 1.0, cfg.pick(0.4, 0.5))], 0.05));
    let edge: Vec<[f64; 3]> = linspace(-172.0, 172.0, 21).map(|a: f64| {
        let (s, c) = a.to_radians().sin_cos();
        [2.0 * s, 0.2 - (if c > 0.0 { 2.5 } else { 2.3 }) * c - 0.4 * (3.0 * a.to_radians()).cos().max(0.0) * c.max(0.0), -0.75 + 0.35 * c]
    }).collect();
    o.push(add(l.tube(&edge, &[cfg.pick(0.32, 0.44)]), 0.08));
    for s in SIDES {
        o.push(sub(l.tube(&[[1.5 * s, -1.6, -0.9], [0.8 * s, -2.35, -1.5], [0.3 * s, -2.3, -2.3]], &[cfg.pick(0.13, 0.18)]), 0.12));
    }
    o.push(add(l.sphere([0.0, 2.55, -1.05], 0.6), 0.1));
    for s in SIDES {
        o.push(add(l.tube(&[[0.0, 2.55, -1.05], [0.7 * s, 2.95, -1.7], [0.9 * s, 2.9, -2.7]], &[0.4, 0.42, cfg.pick(0.32, 0.46)]), 0.08));
    }
    // two braids in front of the shoulders, gray with dust
    let mut rng = Rng::new(1842);
    for s in SIDES {
        let line = [l.p(1.55 * s, 0.2, -1.1), l.p(1.9 * s, -0.5, -2.1), t.p(1.85 * s, -2.3, 6.6), t.p(2.15 * s, -3.35, 5.0), t.p(2.1 * s, -3.5, 3.3)];
        o.push(add(curve(&line[..4], &[0.55]), 0.06));
        o.extend(plait(cfg, &line, v(0.25 * s, -1.0, 0.1), 0.86));
        let q = spline(&line, 8);
        for _ in 0..cfg.choose(9, 0) {
            let i = rng.integers(5, q.len() as i64 - 2) as usize;
            let d = v(rng.uniform(-0.6, 0.6) + 0.3 * s, -0.75, rng.uniform(-0.3, 0.5)).unit();
            o.push(add(Sphere(q[i] + d * 0.72, 0.26), 0.05));
        }
    }
    o
}

/// Stone dust that trickles from the boulder onto her shoulder.
fn dust(cfg: &Cfg) -> Tube {
    let l = load();
    let a = l.p(-1.7, 0.9, -2.2);
    let b = trunk().p(-1.7, 1.2, 6.4);
    curve(&[a, mix(a, b, 0.4) + v(0.15, 0.1, 0.0), b], &[cfg.pick(0.42, 0.55), cfg.pick(0.3, 0.46), cfg.pick(0.4, 0.55)])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = rubble(cfg);
    ops.extend(stamps(cfg));
    ops.extend(ore_tub(cfg));
    ops.extend(body(cfg));
    ops.extend(sledge(cfg));
    ops.extend(head(cfg));
    ops.push(add(dust(cfg), 0.1));
    ops.extend(stone(cfg));
    ops.extend(arms(cfg));
    let crown = head_frame().p(0.0, 0.3, 2.5)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
