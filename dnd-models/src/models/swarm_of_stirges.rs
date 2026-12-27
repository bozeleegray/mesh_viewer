//! Swarm of Stirges, Medium, 25 mm base: nine stirges that have found a wine cask in a cellar and drink it like a
//! cow. Four cling to the staves with their beaks through the wood, two crowd the lid, and a third
//! stands on them and robs the fuller one. One drinks from the pool under the tap, one lies drunk on its back by a goblet.
//! Base: cellar flagstones with a pool of wine.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::limbs::limb;
use crate::noise::Noise3;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

/// Skin through a grid of points, t thick on either side.
struct Skin {
    tris: Vec<[V3; 3]>,
    t: f64,
    lo: V3,
    hi: V3,
}

impl Skin {
    /// Panel between the straight bones o-a and o-b, its free edge cut in a scallop, billowed by `sag`.
    fn new(o: [V3; 2], a: V3, b: V3, t: f64, scallop: f64, sag: V3) -> Skin {
        const N: usize = 5;
        let at = |i: usize, j: usize| {
            let w = j as f64 / N as f64;
            let arch = (PI * w).sin();
            let u = i as f64 / N as f64 * (1.0 - scallop * arch.powf(0.8));
            (o[0] * (1.0 - u) + a * u) * (1.0 - w) + (o[1] * (1.0 - u) + b * u) * w + sag * (arch * (PI * u * 0.7).sin())
        };
        let mut tris = Vec::new();
        for i in 0..N {
            for j in 0..N {
                let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                tris.extend([[q[0], q[1], q[2]], [q[0], q[2], q[3]]]);
            }
        }
        tris.retain(|t| (t[1] - t[0]).cross(t[2] - t[0]).len() > 1e-6);
        let all = || tris.iter().flatten().copied();
        let (lo, hi) = (all().reduce(V3::min).unwrap() - V3::splat(t), all().reduce(V3::max).unwrap() + V3::splat(t));
        Skin { tris, t, lo, hi }
    }
}

/// Squared distance from a point to a triangle.
fn triangle(p: V3, [a, b, c]: [V3; 3]) -> f64 {
    let n = (b - a).cross(c - a);
    let edges = [(a, b), (b, c), (c, a)];
    if edges.iter().all(|&(s, e)| (e - s).cross(p - s).dot(n) >= 0.0) {
        return (p - a).dot(n).powi(2) / n.dot(n);
    }
    let side = |(s, e): (V3, V3)| {
        let (d, q) = (e - s, p - s);
        let r = q - d * (q.dot(d) / d.dot(d)).clamp(0.0, 1.0);
        r.dot(r)
    };
    edges.into_iter().map(side).fold(f64::INFINITY, f64::min)
}

impl Prim for Skin {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        self.tris.iter().map(|&t| triangle(p, t)).fold(f64::INFINITY, f64::min).sqrt() - self.t
    }
}

/// One stirge. Its own axes: x left, y backward, z up; its feet stand at z = -FEET.
struct Stirge {
    at: V3,
    fwd: V3,
    up: V3,
    s: f64,
    /// Swelling of the abdomen: 1 is well fed.
    full: f64,
    /// Angle of the wings over the horizontal, right and left.
    lift: [f64; 2],
    /// End of the beak in its own axes.
    beak: V3,
}

const FEET: f64 = 2.0;
const DRINK: V3 = v(0.0, -3.9, -2.7);

impl Stirge {
    fn ops(&self, cfg: &Cfg, fur: &Arc<Noise3>) -> Vec<Op> {
        let (m, s, o) = (basis(self.up, -self.fwd), self.s, self.at);
        let p = move |x: f64, y: f64, z: f64| o + m * (v(x, y, z) * s);
        let thin = cfg.pick(0.32, 0.53); // points of ears, fingers and claws
        let mut ops = Vec::new();

        // abdomen: bands that overlap like tiles, stretched apart when it is full
        let g = self.full;
        let (c, r) = (p(0.0, 2.35 + 0.35 * g, -0.1 - 0.15 * g), v(1.45 * g, 2.1 * (0.6 + 0.4 * g), 1.4 * g) * s);
        let tilt = m * rot(16.0, 0.0, 0.0);
        let bands = move |q: V3| {
            let u = (tilt.inv(q - c)[1] / r[1] + 1.0) * 2.6;
            let t = u.rem_euclid(1.0);
            0.1 - 0.2 * if t < 0.8 { t / 0.8 } else { (1.0 - t) / 0.2 }
        };
        ops.push(add(Displace(Ellipsoid(c, r, tilt), bands, 0.25), 0.0));
        ops.push(add(Cone(c + tilt * v(0.0, r[1] * 0.8, 0.0), c + tilt * v(0.0, r[1] + 0.45 * s, 0.0), 0.5 * s, thin), 0.15));
        // shaggy thorax with a ruff of tufts
        let nz = Arc::clone(fur);
        let hair = move |q: V3| {
            let l = m.inv(q - o);
            let a = l[0].atan2(l[2]);
            let n = nz.at(q);
            0.13 * (a * 7.0 + 2.5 * n).sin() * (l[1] * 4.2 + 1.5 * n + 2.0 * (a * 3.5).sin()).sin() - 0.05
        };
        ops.push(add(Displace(Ellipsoid(o, v(1.3, 1.6, 1.25) * s, m), hair, 0.2), 0.12));
        for a in linspace(-2.1, 2.1, 8) {
            let (x, z) = (a.sin(), a.cos());
            ops.push(add(Cone(p(x * 0.8, -0.9, z * 0.8), p(x * 1.4, -0.55, z * 1.4 + 0.1), 0.42 * s, thin), 0.08));
        }
        // head: bulging eyes, swept ears, the beak in its sheath
        ops.push(add(Ellipsoid(p(0.0, -1.95, 0.2), v(0.95, 1.05, 0.85) * s, m), 0.12));
        let b = self.beak;
        let root = v(0.0, -2.6, 0.0);
        let mid = (root + b) * 0.5 + v(0.0, -0.45, 0.45);
        let r1 = cfg.pick(0.32, 0.53);
        ops.push(add(limb(&[p(0.0, -2.2, 0.1), p(0.0, root[1], root[2]), p(mid[0], mid[1], mid[2]), p(b[0], b[1], b[2])], &[0.55 * s, 0.55 * s, r1 + 0.06, r1], 6), 0.12));
        for sx in [-1.0, 1.0] {
            ops.push(add(Sphere(p(sx * 0.82, -2.3, 0.5), 0.68 * s), 0.02));
            ops.push(sub(Ring(p(sx * 0.82, -2.3, 0.5), (m * v(sx * 0.8, -0.5, 0.35)).unit(), 0.68 * s, 0.09), 0.03));
            ops.push(add(Cone(p(sx * 0.5, -1.6, 0.8), p(sx * 0.95, -0.95, 1.95), 0.42 * s, thin), 0.08));
        }
        self.wings(cfg, &p, m, &mut ops);
        // six legs: up to the knee, down to a foot that grips
        let r = cfg.pick(0.33, 0.52);
        for sx in [-1.0, 1.0] {
            for (y, ky, fy) in [(-0.8, -1.7, -1.9), (0.0, 0.0, 0.1), (0.7, 1.7, 2.2)] {
                let knee = p(sx * 2.0, ky, -0.15);
                ops.push(add(limb(&[p(sx * 0.8, y, -0.5), knee], &[0.5 * s, r + 0.04], 3), 0.1));
                ops.push(add(Cone(knee, p(sx * 1.7, fy, -FEET - 0.25), r + 0.04, r), 0.05));
                ops.push(add(Cone(p(sx * 1.7, fy, -FEET + 0.1), p(sx * 2.2, fy * 1.15, -FEET - 0.15), r, r), 0.05));
            }
        }
        ops
    }

    fn wings(&self, cfg: &Cfg, p: &impl Fn(f64, f64, f64) -> V3, m: M3, ops: &mut Vec<Op>) {
        let t = cfg.pick(0.36, 0.57);
        let bone = cfg.pick(0.38, 0.58);
        for (sx, lift) in [(-1.0, self.lift[0]), (1.0, self.lift[1])] {
            let (sin, cos) = lift.to_radians().sin_cos();
            let w = |x: f64, y: f64| {
                let z = 0.35 * (x * 0.55).sin(); // cupped
                p(sx * (0.6 + x * cos - z * sin), y, 0.7 + x * sin + z * cos)
            };
            let (shoulder, elbow, wrist) = (w(0.0, -0.1), w(1.4, 0.55), w(2.9, -0.9));
            let tips = [w(5.5, 0.1), w(4.9, 2.4), w(2.9, 3.5)];
            let flank = p(sx * 0.7, 1.7, 0.55);
            let sag = m * v(-sx * sin, 0.0, cos) * 0.4;
            ops.push(add(limb(&[shoulder, elbow, wrist], &[0.62 * self.s, bone + 0.05, bone], 5), 0.1));
            ops.push(add(Cone(wrist, wrist + m * v(0.0, -0.95, 0.25) * self.s, bone, cfg.pick(0.32, 0.53)), 0.05)); // thumb
            for (q, bow) in tips.into_iter().zip([-0.35, 0.0, 0.2]) {
                ops.push(add(limb(&[wrist, (wrist + q) * 0.5 + m * v(0.0, bow, 0.0) + sag * 0.4, q], &[bone, bone, cfg.pick(0.34, 0.54)], 5), 0.04));
            }
            ops.push(add(Skin::new([wrist; 2], tips[0], tips[1], t, 0.24, sag), 0.06));
            ops.push(add(Skin::new([wrist; 2], tips[1], tips[2], t, 0.24, sag), 0.06));
            ops.push(add(Skin::new([elbow, elbow], tips[2], flank, t, 0.2, sag), 0.06));
            ops.push(add(Skin::new([elbow, elbow], wrist, tips[2], t, 0.0, sag * 0.3), 0.06));
            ops.push(add(Skin::new([elbow, elbow], shoulder, flank, t, 0.0, sag * 0.0), 0.06));
        }
    }
}

const CASK: V3 = v(0.0, 1.3, 0.0);
const TALL: f64 = 10.6;

/// Radius of the cask at a height over the floor.
fn belly(z: f64) -> f64 {
    let u = (z / TALL * 2.0 - 1.0).clamp(-1.0, 1.0);
    4.55 - 0.85 * u * u
}

/// Staves, four hoops, and a lid sunk below the rim with one board stove in.
fn cask(g: f64) -> Vec<Op> {
    let grain = Noise3::new(0.7, 51);
    let f = move |p: V3| {
        let q = p - CASK - UP * g;
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let stave = a / TAU * 16.0;
        let joint = 0.2 * (1.0 - ((stave - stave.round()).abs() * belly(q[2]) * TAU / 16.0 / 0.2)).clamp(0.0, 1.0);
        let wood = 0.07 * (5.0 * (stave * 2.6 + 0.4 * grain.at(v(q[0], q[1], q[2] * 0.25)))).sin();
        let hoop = [1.1, 3.3, 7.3, 9.5].iter().any(|z| (q[2] - z).abs() < 0.42);
        let side = r - belly(q[2]) + if hoop { -0.24 } else { joint + wood * 0.6 };
        let lid = smax(TALL - 0.75 - q[2], r - belly(q[2]) + 1.0, 0.08);
        smax(smax(side, q[2] - TALL, 0.15), -lid, 0.08) * 0.8
    };
    let mut ops = vec![add(Func(f, CASK + v(-5.2, -5.2, g - 0.5), CASK + v(5.2, 5.2, g + TALL + 0.2)), 0.05)];
    for x in [-1.8, 0.0, 1.8] {
        ops.push(sub(Cuboid(CASK + v(x, 0.0, g + TALL - 0.75), v(0.12, 3.0, 0.16), 0.05, M3::ID), 0.03));
    }
    ops
}

/// Clinging to the staves: a, degrees round the cask from the front, to its left; heading, degrees from straight down.
fn on_stave(a: f64, z: f64, heading: f64, s: f64, full: f64, lift: [f64; 2], g: f64) -> Stirge {
    let a = a.to_radians() - PI / 2.0;
    let (out, side) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
    let (sin, cos) = heading.to_radians().sin_cos();
    Stirge { at: CASK + out * (belly(z) + FEET * s) + UP * (g + z), fwd: side * sin - UP * cos, up: out, s, full, lift, beak: DRINK }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1167;
    let (r0, h, r_top) = base_dims(DIAM);
    let g = h + 0.25;
    let top = g + TALL - 0.75;
    let fur = Arc::new(Noise3::new(0.5, SEED));

    let mut ops = cask(g);
    // the tap, and the wine that runs from it
    let tap = v(0.0, CASK[1] - belly(3.6), g + 4.3);
    let rt = cfg.pick(0.5, 0.6);
    ops.push(add(Cone(tap + v(0.0, 0.5, 0.0), tap + v(0.0, -1.7, 0.0), 0.7, 0.6), 0.08));
    ops.push(add(Cone(tap + v(0.0, -1.5, 0.0), tap + v(0.0, -1.6, 1.3), rt, rt), 0.05));
    ops.push(add(Cone(tap + v(-0.8, -1.6, 1.4), tap + v(0.8, -1.6, 1.4), rt, rt), 0.05));
    ops.push(add(Cone(tap + v(0.0, -1.6, 0.0), v(0.0, tap[1] - 1.7, g - 0.2), rt, rt + 0.1), 0.1));
    let pool = Noise3::new(2.4, 9);
    let wine = move |p: V3| {
        let q = ((p[0] + 0.4) / 5.6).hypot((p[1] + 6.2) / 3.6) + 0.22 * pool.at(v(p[0], p[1], 0.0));
        let rings = 0.05 * (4.0 * p[0].hypot(p[1] - tap[1] + 1.7)).cos();
        smax((q - 1.0) * 2.5, p[2] - g - 0.32 - rings, 0.3) * 0.7
    };
    ops.push(add(Func(wine, v(-9.0, -11.0, h - 0.5), v(8.0, -1.0, g + 0.5)), 0.05));

    let swarm = [
        on_stave(60.0, 6.4, 20.0, 0.95, 1.05, [50.0, 40.0], g),
        on_stave(-58.0, 7.0, -25.0, 0.95, 0.95, [40.0, 52.0], g),
        on_stave(142.0, 5.6, -20.0, 0.9, 1.15, [34.0, 28.0], g),
        on_stave(-138.0, 7.0, 20.0, 0.9, 1.0, [28.0, 34.0], g),
        // on the lid
        Stirge { at: v(-1.5, -0.5, top + 1.85), fwd: v(-0.35, -1.0, 0.0), up: v(-0.1, 0.0, 1.0), s: 0.95, full: 1.25, lift: [22.0, 30.0], beak: DRINK },
        Stirge { at: v(1.9, 2.6, top + 1.8), fwd: v(1.0, 0.5, 0.0), up: v(0.1, 0.1, 1.0), s: 0.9, full: 1.0, lift: [30.0, 20.0], beak: DRINK },
        // the thief on their backs
        Stirge { at: v(0.4, 2.6, top + 6.3), fwd: v(-0.3, -1.0, -0.1), up: v(0.0, -0.1, 1.0), s: 1.05, full: 0.85, lift: [36.0, 44.0], beak: v(0.0, -3.7, -3.4) },
        // at the pool
        Stirge { at: v(6.0, -5.4, g + 1.85), fwd: v(-1.0, -0.3, 0.0), up: UP, s: 0.9, full: 1.0, lift: [46.0, 58.0], beak: DRINK },
        // drunk, on its back
        Stirge { at: v(-6.0, -4.3, g + 1.25), fwd: v(1.0, -0.35, 0.1), up: v(0.1, 0.05, -1.0), s: 0.9, full: 1.3, lift: [-14.0, -38.0], beak: v(0.0, -4.8, 0.3) },
    ];
    for x in &swarm {
        ops.extend(x.ops(cfg, &fur));
    }

    // the goblet it emptied
    let c = v(-1.8, -9.0, g + 1.1);
    let d = v(1.0, 0.25, 0.1).unit();
    let m = basis(d, UP);
    ops.push(add(Ellipsoid(c + d * 1.2, v(1.3, 1.3, 1.5), m), 0.05));
    ops.push(sub(Cuboid(c + d * 2.8, v(1.6, 1.6, 1.0), 0.1, m), 0.1));
    ops.push(sub(Ellipsoid(c + d * 1.8, v(0.72, 0.72, 0.9), m), 0.08));
    ops.push(add(Cone(c - d * 1.2, c + d * 0.4, 0.45, 0.45), 0.15));
    ops.push(add(Ellipsoid(c - d * 1.3, v(0.95, 0.95, 0.38), m), 0.08));

    let mut f = Field::new(v(-r0, -r0, h - 0.7), v(r0, r0, top + 15.0), cfg.vox(cfg.pick(0.122, 0.126)));
    f.apply_ops(&ops);
    f.map(|p, d| {
        let edge = if p[2] < h + 1.0 { r_top - 0.2 } else { r0 - 0.05 };
        d.max(h - 0.5 - p[2]).max(p[0].hypot(p[1]) - edge)
    });
    f.fill_voids();
    let all = Manifold::batch_union(&[f.to_solid()?, textured_base(DIAM, Style::Flagstone, SEED, cfg)?]);
    let mut parts = all.decompose();
    parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    let loose: f64 = parts.iter().skip(1).map(Manifold::volume).sum();
    if loose > 0.5 {
        return Err(format!("{} loose parts, {loose:.1} mm3", parts.len() - 1).into());
    }
    Ok(parts.swap_remove(0).into())
}
