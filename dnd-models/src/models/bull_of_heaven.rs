//! Bull of Heaven (Gugalanna), Large, 50 mm base: the bull that Ishtar led down against Uruk in the Epic of Gilgamesh.
//! At its snort the ground split open and a hundred men of the city fell in.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, V3, interp, linspace, modulo, rot, v};
use crate::kits::common::arange;
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::undead::spline;
use crate::kits::village::cylinder;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cuboid, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
/// size of the head
const HS: f64 = 1.22;
/// height of the paving above the base top
const LEDGE: f64 = 3.4;
/// z of the chasm floor, inside the base
const FLOOR: f64 = 1.7;
/// the bull stands this far back from the middle of the base
const BACK: f64 = 1.9;
/// The four hooves: fore or hind, side, sole centre.
const FEET: [(bool, f64, [f64; 3]); 4] = [
    (true, 1.0, [4.6, -9.6, 4.6]),
    (true, -1.0, [-4.3, -6.6, 0.0]),
    (false, 1.0, [4.7, 12.2, 0.0]),
    (false, -1.0, [-4.7, 8.2, 0.0]),
];
const RIFT: [V3; 10] = [
    v(-21.5, -10.5, 1.2),
    v(-14.5, -11.6, 1.9),
    v(-8.0, -14.8, 2.8),
    v(0.0, -16.0, 4.0),
    v(7.0, -14.6, 4.6),
    v(12.0, -8.8, 3.6),
    v(13.4, -1.6, 2.6),
    v(17.0, 4.6, 1.7),
    v(17.6, 10.5, 0.7),
    v(21.5, 15.0, 0.4),
];
const BY: [f64; 10] = [-10.5, -8.0, -5.0, -1.5, 2.5, 6.0, 9.5, 12.5, 14.8, 15.9];
const BT: [f64; 10] = [25.0, 27.2, 28.0, 25.6, 22.8, 21.9, 22.6, 22.4, 20.6, 18.2];
const BB: [f64; 10] = [10.6, 8.3, 7.6, 8.0, 8.9, 10.0, 11.3, 12.4, 14.2, 16.6];
const BW: [f64; 10] = [3.6, 5.0, 5.7, 6.0, 6.0, 5.5, 5.3, 4.9, 3.7, 1.4];
/// Distance to the lip of the chasm (negative inside).
fn rift(x: f64, y: f64) -> f64 {
    RIFT.windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let d = [b[0] - a[0], b[1] - a[1]];
            let t = (((x - a[0]) * d[0] + (y - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0.0, 1.0);
            (x - a[0] - d[0] * t).hypot(y - a[1] - d[1] * t) - (a[2] + (b[2] - a[2]) * t)
        })
        .fold(f64::INFINITY, f64::min)
}

/// Positive on the outer side of the chasm (front and left), negative on the bull's side.
fn side(x: f64, y: f64) -> f64 {
    let (mut best, mut side) = (f64::INFINITY, 0.0);
    for w in RIFT.windows(2) {
        let (a, b) = (w[0], w[1]);
        let d = [b[0] - a[0], b[1] - a[1]];
        let t = (((x - a[0]) * d[0] + (y - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0.0, 1.0);
        let vv = (x - a[0] - d[0] * t).hypot(y - a[1] - d[1] * t);
        let c = (d[1] * (x - a[0]) - d[0] * (y - a[1])) / d[0].hypot(d[1]);
        if vv < best {
            (best, side) = (vv, c);
        }
    }
    side
}

/// What the ground needs to know of one column of the grid.
struct Column {
    top: f64,
    lip: f64,
    rim: f64,
    r: f64,
    wave: f64,
    bedding: f64,
}

fn ground(cfg: &Cfg, f: &mut Field, h: f64, r_top: f64, seed: u64) {
    let mut rng = Rng::new(seed);
    let g = h + LEDGE;
    let (lo, step) = (f.lo, f.h);
    let [nx, ny, nz] = f.n;
    let top_node = (((g + 3.0 - lo[2]) / step) as usize).min(nz);
    let xy: Vec<(f64, f64)> = (0..nx * ny).map(|i| (lo[0] + step * (i / ny) as f64, lo[1] + step * (i % ny) as f64)).collect();
    let (n1, n2) = (Noise2::new(1.7, seed), Noise2::new(0.7, seed + 1));
    // blocks of paving, heaved and tilted near the chasm
    let c = arange(-27.0, 28.0, 6.4).collect::<Vec<_>>();
    let mut pts = Vec::new();
    for &a in &c {
        for &b in &c {
            pts.push([a, b]);
        }
    }
    for p in pts.iter_mut() {
        p[0] += rng.uniform(-2.3, 2.3);
        p[1] += rng.uniform(-2.3, 2.3);
    }
    let tilt: Vec<[f64; 2]> = (0..pts.len()).map(|_| std::array::from_fn(|_| rng.uniform(-0.2, 0.2))).collect();
    let off = rng.uniforms(-0.2, 0.75, pts.len());
    // bricks in running bond
    let a = 24.0_f64.to_radians();
    let lot = Rng::new(seed + 3).uniforms(0.0, 1.0, 64 * 64);
    let n4 = Noise2::new(0.6, seed + 4);
    let mut top: Vec<f64> = xy
        .iter()
        .map(|&(x, y)| {
            let (mut first, mut second) = ((f64::INFINITY, 0), f64::INFINITY);
            for (i, p) in pts.iter().enumerate() {
                let d = (x - p[0]).hypot(y - p[1]);
                if d < first.0 {
                    second = first.0;
                    first = (d, i);
                } else if d < second {
                    second = d;
                }
            }
            let (cell, gap) = (first.1, second - first.0);
            let foot = FEET
                .iter()
                .filter(|(_, _, p)| p[2] == 0.0)
                .map(|(_, _, p)| (x - p[0]).hypot(y - BACK - p[1]))
                .fold(f64::INFINITY, f64::min);
            let calm = ((foot - 1.9) / 1.6).clamp(0.0, 1.0);
            let heave = (1.0 - rift(x, y) / 9.0).clamp(0.0, 1.0) * calm;
            let top = heave * (off[cell] + tilt[cell][0] * (x - pts[cell][0]) + tilt[cell][1] * (y - pts[cell][1]));
            let crack = (1.0 - gap / 0.55).clamp(0.0, 1.0) * (1.25 - rift(x, y) / 12.0).clamp(0.0, 1.0) * calm;
            let (u, vv) = (x * a.cos() + y * a.sin(), -x * a.sin() + y * a.cos());
            let row = (vv / 1.75).floor();
            let uu = u / 3.3 + 0.5 * row.rem_euclid(2.0);
            let col = uu.floor();
            let (ju, jv) = ((uu - col - 0.5).abs() * 3.3, (vv / 1.75 - row - 0.5).abs() * 1.75);
            let edge = (1.65 - ju).min(0.875 - jv);
            let lot = lot[(row as i64).rem_euclid(64) as usize * 64 + (col as i64).rem_euclid(64) as usize];
            let top = top + 0.13 * (lot - 0.5) - 0.3 * (1.0 - edge / 0.24).clamp(0.0, 1.0) - 0.9 * crack;
            let top = top - if lot > 0.88 && calm > 0.99 { 0.45 } else { 0.0 }; // bricks missing
            top + 0.05 * n4.at(x, y)
        })
        .collect();
    // no saw teeth at the brick edges
    let sigma: f64 = if !cfg.draft { 0.35 } else { 0.3 };
    let radius = (4.0 * sigma + 0.5) as i64;
    let mut w: Vec<f64> = (-radius..=radius).map(|i| (-0.5 * (i as f64 / sigma).powi(2)).exp()).collect();
    let total: f64 = w.iter().sum();
    w.iter_mut().for_each(|x| *x /= total);
    for (len, stride) in [(nx, ny), (ny, 1)] {
        let src = top.clone();
        for (i, out) in top.iter_mut().enumerate() {
            let k = i / stride % len;
            let start = i - k * stride;
            *out = w
                .iter()
                .enumerate()
                .map(|(j, w)| {
                    let m = (k as i64 + j as i64 - radius).rem_euclid(2 * len as i64) as usize;
                    w * src[start + m.min(2 * len - 1 - m) * stride]
                })
                .sum();
        }
    }
    let (n5, n6) = (Noise2::new(3.0, seed + 5), Noise2::new(1.0, seed + 6));
    // chasm walls and the broken outer edge, stepped along the courses of the fill
    let n3 = Noise3::new(1.5, seed + 7);
    let (n8, n9) = (Noise2::new(4.0, seed + 8), Noise2::new(3.0, seed + 9));
    let columns: Vec<Column> = xy
        .iter()
        .zip(&top)
        .map(|(&(x, y), &top)| {
            let lip = rift(x, y) + 0.45 * n1.at(x, y) + 0.25 * n2.at(x, y);
            let outer = ((side(x, y) + 0.5) / 1.0).clamp(0.0, 1.0); // the city side has dropped, and leans away from the bull
            let top = top - outer * (1.7 + 0.10 * rift(x, y).clamp(0.0, 6.0));
            let r = x.hypot(y);
            let rim = r - 22.3 + 0.6 * n5.at(x, y) + 0.3 * n6.at(x, y);
            Column { top, lip, rim, r, wave: 0.35 * n8.at(x, y), bedding: (0.55 + n9.at(x, y)).clamp(0.0, 1.0) }
        })
        .collect();
    f.map(|p, old| {
        let [i, j, k] = [0, 1, 2].map(|a| ((p[a] - lo[a]) / step).round() as usize);
        if k >= top_node {
            return old;
        }
        let c = &columns[i * ny + j];
        let z = p[2];
        let bed = ((z + c.wave) * 2.0 * PI / 1.25).sin();
        let rough = 0.2 * bed * c.bedding + 0.4 * n3.at(p);
        let depth = ((g - z) / (g - FLOOR)).clamp(0.0, 1.0);
        let hole = (c.lip + 0.9 * depth.powf(1.5) + rough).max(FLOOR + 0.3 + 0.4 * n3.at(v(p[0], p[1], 0.0)) - z);
        let d = (z - (g + c.top)).max(c.rim - 0.9 * depth + rough);
        let d = d.min((z - (h - 0.12)).max(c.r - (r_top - 0.15)));
        let d = smax(d, -hole, 0.12);
        let d = d.min((z - (h - 0.12)).max(c.r - (r_top - 0.15)).max((r_top - 1.3) - c.r)); // the rim stays whole
        old.min(d * 0.85)
    });
}

/// Bricks thrown out along the lip, and slabs wedged in the chasm.
fn rubble(f: &mut Field, h: f64, seed: u64) {
    let mut rng = Rng::new(seed + 20);
    let g = h + LEDGE;
    for (x, y, z) in [
        (-9.5, -11.6, 0.4),
        (-13.6, -12.0, 0.3),
        (-1.6, -11.6, 0.3),
        (9.4, -3.0, 0.5),
        (18.0, -3.4, 0.4),
        (17.4, -5.8, 0.3),
        (10.6, 4.6, 0.3),
        (16.8, 9.8, 0.3),
        (-15.5, 2.4, 0.4),
        (-12.2, 4.8, 0.35),
        (-14.4, 5.6, 0.9),
        (13.8, -13.4, 0.4),
        (-8.4, 16.6, 0.4),
        (-10.6, 14.9, 0.4),
        (6.0, 17.6, 0.3),
    ] {
        let p = f.surface_point(v(x, y, 1.6), v(0.0, 0.0, 1.0), 8.0);
        let turn: [f64; 2] = std::array::from_fn(|_| rng.uniform(-24.0, 24.0));
        let at = v(x, y, p.map_or(g, |p| p[2]) + z - 0.1);
        f.add(Cuboid(at, v(1.45, 0.78, 0.55), 0.14, rot(turn[0], turn[1], rng.uniform(0.0, 180.0))), 0.06);
    }
    for (x, y, z, s) in [
        (-6.0, -16.4, -3.0, 1.5),
        (7.4, -15.2, -3.6, 1.7),
        (12.2, -7.4, -3.2, 1.5),
        (-11.0, -15.6, -2.6, 1.2),
        (13.4, -0.6, -3.6, 1.3),
    ] {
        f.add(
            Cuboid(
                v(x, y, g + z),
                v(s, s * 0.8, 0.7),
                0.12,
                rot(rng.uniform(20.0, 45.0), rng.uniform(-30.0, 30.0), rng.uniform(0.0, 180.0)),
            ),
            0.1,
        );
    }
}

/// A broken length of the wall of Uruk: buttressed, with stepped merlons and bands of cone mosaic.
fn wall(cfg: &Cfg, f: &mut Field, h: f64, seed: u64) {
    let g = h + LEDGE;
    let (c, r) = (v(-15.3, 6.6, g), rot(0.0, 0.0, -56.0));
    let n = Noise2::new(1.9, seed + 30);
    let n3 = Noise3::new(0.8, seed + 31);
    let func = move |p: V3| {
        let q = r.inv(v(p[0] - c[0], p[1] - c[1], 0.0));
        let (u, vv, z) = (q[0], q[1], p[2] - c[2]);
        // niches between the buttresses
        let bay = ((u + 20.0) / 4.2 - ((u + 20.0) / 4.2).floor() - 0.5).abs() * 4.2;
        let half = 1.75 - 0.5 * ((bay - 1.05) / 0.2).clamp(0.0, 1.0) * ((7.0 - z) / 0.15).clamp(0.0, 1.0) - 0.028 * z;
        // courses of brick
        let cz = z / 0.95;
        let row = cz.floor();
        let s = u / 2.1 + 0.5 * row.rem_euclid(2.0);
        let j = ((0.5 - (cz - row - 0.5).abs()) * 0.95).min((0.5 - (s - s.floor() - 0.5).abs()) * 2.1);
        let plain = z < 4.9;
        let half = half - 0.16 * (1.0 - j / 0.2).clamp(0.0, 1.0) * if plain { 1.0 } else { 0.0 };
        // cone mosaic: studs in a staggered grid
        let (a, b) = (u / 0.95, (z - 4.95) / 0.95);
        let rb = b.floor();
        let a = a + 0.5 * rb.rem_euclid(2.0);
        let stud = ((a - a.floor() - 0.5) * 0.95).hypot((b - rb - 0.5) * 0.95);
        let studs = if (4.95..6.85).contains(&z) { 1.0 } else { 0.0 };
        let half = half + (0.24 * (1.0 - (stud / 0.42).powi(2)).clamp(0.0, 1.0).sqrt() - 0.08) * studs;
        let half = half + 0.3 * ((z - 6.8).min(7.8 - z) / 0.2).clamp(0.0, 1.0); // string course
        // stepped merlons
        let m = bay;
        let step = |limit: f64| if m < limit { 1.0 } else { 0.0 };
        let crown = 8.7 + 1.1 * step(1.55) + 1.1 * step(1.0) + 1.0 * step(0.5);
        let broken = interp(u, &[-6.2, -4.4, -2.6, 0.4, 2.2, 3.6, 5.2, 6.4], &[13.0, 13.0, 13.0, 12.4, 8.6, 6.4, 3.4, 1.2])
            + 0.7 * (2.0 * n.at(u, 0.0)).floor() * 0.5;
        let jag = (z - broken - 0.35 * n3.at(v(u, vv, z))).max(0.6 * (z - crown));
        let d = (vv.abs() - half).max((z - crown).max(jag));
        d.max(u.abs() - 6.4).max(-z - 1.4) * 0.8 + 0.03 * n3.at(p)
    };
    f.add(Func(func, c - v(7.2, 7.2, 1.4), c + v(7.2, 7.2, 12.8)), cfg.pick(0.06, 0.06));
}

/// Cloven hoof: two claws side by side, sole centre `so`, ax up the pastern, front to the toe.
fn claws(f: &mut Field, so: V3, ax: V3, front: V3, r: f64) {
    let ax = ax.unit();
    let front = (front - ax * front.dot(ax)).unit();
    let m = M3([front.cross(ax), front, ax]);
    let h = 1.9 * r;
    let fnfn = move |p: V3| {
        let (dx, dy, dz) = (p[0] - so[0], p[1] - so[1], p[2] - so[2]);
        let [x, y, z] = m.inv(v(dx, dy, dz)).0;
        let q = (z / h).clamp(0.0, 1.0);
        let y = y + 0.5 * r * q;
        let axax = x.abs();
        let lobe = (((axax - 0.56 * r - 0.1 * r * (y / r).clamp(0.0, 1.0)) / 0.62).powi(2) + (y / 1.3).powi(2)).sqrt();
        let d = (lobe - r * (1.0 - 0.18 * q)) * 0.62 - 0.07 * r * (1.0 - (q - 0.9).abs() / 0.12).clamp(0.0, 1.0);
        let d = d + 0.03 * (1.0 - (q * 4.0 - (q * 4.0).round_ties_even()).abs() / 0.16).clamp(0.0, 1.0) * f64::from(q < 0.8); // growth rings
        smax(d, (-z).max(z - h), 0.18) * 0.9
    };
    f.add(Func(fnfn, so - V3::splat(2.6 * r), so + V3::splat(2.6 * r)), 0.12);
    for sx in [-1.0, 1.0] {
        let a = so + m * v(sx * 0.62 * r, -1.2 * r, 2.05 * r);
        f.add(limb(&[a, a + m * v(0.0, -0.32 * r, -0.5 * r)], &[0.48, 0.42], 2), 0.12); // dewclaws
    }
}

fn bend(y: f64) -> f64 {
    0.011 * (y - 2.0).powi(2)
}

/// What the later parts need to know of the bull's head.
struct Head {
    poll: V3,
    fwd: V3,
    side: V3,
    up: V3,
    hr: M3,
    g: f64,
}

impl Head {
    fn p(&self, t: f64, x: f64, z: f64) -> V3 {
        self.poll + self.fwd * (10.4 * HS) * t + (self.side * x + self.up * z) * HS
    }
    fn j(&self, t: f64, x: f64, z: f64) -> V3 {
        let jaw = rot(11.0, 0.0, 0.0);
        self.p(0.22, 0.0, -1.8) + self.hr * (jaw * v(x * HS, -(t - 0.22) * (10.4 * HS), (z + 1.8) * HS))
    }
    fn s(&self, x: f64, y: f64, z: f64) -> V3 {
        v(x + bend(y), y, self.g + z)
    }
}

fn bull(cfg: &Cfg, f: &mut Field, g: f64) -> Head {
    let s = |x: f64, y: f64, z: f64| v(x + bend(y), y, g + z);
    let mut ops: Vec<Op> = Vec::new();
    let aa = |ops: &mut Vec<Op>, pts: &[V3], rs: &[f64], k: f64, n: usize| ops.push(add(limb(pts, rs, n), k));
    let e = |ops: &mut Vec<Op>, c: V3, r: V3, rr: M3, k: f64| ops.push(add(Ellipsoid(c, r, rr), k));
    let ys = linspace(BY[0], BY[BY.len() - 1], 160).collect::<Vec<_>>();
    let [tt, bb, ww] = [BT, BB, BW].map(|a| {
        let curve = Pchip::new(BY.to_vec(), a.to_vec());
        ys.iter().map(|&y| curve.at(y)).collect::<Vec<_>>()
    });
    let trunk = move |p: V3| {
        let [t, b, w] = [&tt, &bb, &ww].map(|a| interp(p[1], &ys, a));
        let zc = g + b + (t - b) * 0.46;
        let (x, z) = ((p[0] - bend(p[1])).abs(), p[2] - zc);
        let h = if z > 0.0 { g + t - zc } else { zc - g - b };
        let w = w * (if z > 0.0 { 1.0 - 0.16 * (z / h).clamp(0.0, 1.0) } else { 1.0 });
        let k0 = ((x / w).powi(2) + (z / h).powi(2)).sqrt();
        let k1 = ((x / w.powi(2)).powi(2) + (z / h.powi(2)).powi(2)).sqrt() + 1e-06;
        smax(k0 * (k0 - 1.0) / k1, (p[1] - BY[BY.len() - 1]).max(BY[0] - p[1]), 1.2) * 0.75
    };
    ops.push(add(Func(trunk, v(-6.5, BY[0], g + 6.5), v(9.0, BY[BY.len() - 1], g + 28.5)), 0.0));
    // shoulder, chest and haunch
    for sx in [-1.0, 1.0] {
        aa(&mut ops, &[s(sx * 2.2, -4.4, 25.4), s(sx * 4.6, -5.4, 20.6), s(sx * 5.0, -7.6, 15.4)], &[1.7, 2.3, 2.0], 0.8, 6); // shoulder blade
        aa(&mut ops, &[s(sx * 5.0, -7.6, 15.2), s(sx * 5.4, -4.4, 12.8)], &[2.0, 1.8], 0.6, 6); // upper arm
        e(&mut ops, s(sx * 5.0, -3.2, 15.4), v(1.8, 2.6, 3.2), rot(-28.0, 0.0, 0.0), 0.6); // triceps
        e(&mut ops, s(sx * 2.1, -9.2, 13.0), v(2.4, 2.2, 3.8), rot(14.0, 0.0, 0.0), 0.7); // breast
        aa(&mut ops, &[s(sx * 3.2, 7.6, 21.2), s(sx * 4.8, 7.2, 18.4)], &[1.2, 1.3], 1.4, 6); // hook bone
        e(&mut ops, s(sx * 4.0, 10.4, 17.6), v(2.2, 4.4, 4.8), rot(18.0, 0.0, 0.0), 1.5); // haunch
        aa(&mut ops, &[s(sx * 1.7, 13.4, 21.0), s(sx * 1.9, 15.2, 19.6)], &[1.2, 1.0], 1.2, 6); // pin bone
        for a in 0..5 {
            // a trace of ribs
            let y = -0.4 + 1.55 * a as f64;
            ops.push(sub(
                limb(&[s(sx * 6.4, y, 18.0), s(sx * 6.75, y + 0.6, 15.0), s(sx * 6.0, y + 0.3, 11.6)], &[0.25, 0.42, 0.25], 6),
                0.7,
            ));
        }
    }
    aa(
        &mut ops,
        &[s(0.0, -11.4, 14.6), s(0.0, -10.2, 10.0), s(0.0, -7.0, 7.0), s(0.0, -3.5, 7.2)],
        &[0.9, 1.2, 1.3, 0.8],
        0.9,
        6,
    ); // dewlap and brisket
    // legs
    let mut hooves: Vec<(V3, V3, V3)> = Vec::new();
    for (fore, sx, [x, y, z]) in FEET {
        let so = v(x, y, g + z);
        let lifted = z != 0.0;
        let (fl, up);
        if fore {
            let el = s(sx * 4.9, -4.4, 12.2);
            let kn;
            (kn, fl) = if lifted {
                (s(5.2, -9.8, 11.0), v(4.9, -8.2, g + 6.5))
            } else {
                (v(x - 0.3, y - 0.3, g + 6.9), v(x, y + 0.5, g + 2.7))
            };
            up = if !lifted { fl - so } else { v(0.1, 0.62, 0.9) };
            aa(&mut ops, &[el + v(0.0, 0.0, 1.4), el * 0.6 + kn * 0.4, kn], &[2.5, 1.95, 1.35], 0.8, 6); // forearm
            let mid = el * 0.5 + kn * 0.5 + v(sx * 0.6, 0.0, 0.1);
            aa(&mut ops, &[el + v(sx * 0.7, -0.4, 0.0), mid], &[1.3, 0.8], 0.4, 6);
            e(&mut ops, kn, v(1.4, 1.42, 1.6), M3::ID, 0.6);
            aa(&mut ops, &[kn, fl], &[1.25, 1.08], 0.5, 6);
            let bk = if !lifted { v(0.0, 1.0, 0.0) } else { v(0.0, 0.75, -0.6) };
            aa(&mut ops, &[kn + bk * 0.8 + (fl - kn) * 0.15, fl + bk * 0.85], &[0.6, 0.62], 0.2, 6); // tendon
        } else {
            let hip = s(sx * 3.7, 9.6, 17.6);
            let st = v(sx * 5.5 + 1.0 * if sx > 0.0 { 1.0 } else { 0.0 } * 0.3, y * 0.45 + 2.4, g + 12.6);
            let hk = v(x, y + 1.7, g + 7.7);
            fl = v(x, y + 0.7, g + 2.7);
            up = fl - so;
            aa(&mut ops, &[hip, (hip + st) / 2.0 + v(sx * 0.5, 0.8, 0.0), st], &[3.4, 3.0, 2.0], 1.5, 6); // thigh
            let ham = [hip + v(0.0, 3.0, -0.6), v(x, y * 0.6 + 5.6, g + 13.0), hk + v(0.0, 0.2, 2.2)];
            aa(&mut ops, &ham, &[2.2, 1.9, 0.9], 0.7, 6); // hamstrings
            aa(&mut ops, &[st, st * 0.55 + hk * 0.45, hk], &[1.95, 1.85, 1.2], 0.6, 6); // gaskin
            aa(&mut ops, &[hk + v(0.0, 0.7, 3.0), hk + v(0.0, 1.2, 0.5)], &[0.7, 0.75], 0.25, 6); // hamstring tendon
            let flank = [st + v(0.0, 0.0, 0.4), s(sx * 4.4, 4.2, 12.6), s(sx * 3.4, 2.0, 11.0)];
            aa(&mut ops, &flank, &[1.4, 1.3, 1.0], 1.1, 6); // fold of the flank
            e(&mut ops, st + v(sx * 0.2, -0.6, 0.1), v(1.2, 1.1, 1.5), M3::ID, 0.6);
            e(&mut ops, hk + v(0.0, 0.2, 0.0), v(1.35, 1.65, 1.5), M3::ID, 0.35);
            aa(&mut ops, &[hk, fl], &[1.2, 1.05], 0.3, 6);
            aa(&mut ops, &[hk + v(0.0, 1.0, -0.8), fl + v(0.0, 0.8, 0.3)], &[0.6, 0.62], 0.2, 6);
        }
        e(&mut ops, fl, v(1.32, 1.35, 1.3), M3::ID, 0.25);
        aa(&mut ops, &[fl, so + up.unit() * 1.7], &[1.1, 1.2], 0.2, 3);
        hooves.push((so, up, if !lifted { v(0.0, -1.0, 0.0) } else { v(0.05, -0.9, 0.62) }));
    }
    // neck
    let poll = v(2.6, -12.6, g + 21.6);
    let fwd = v(0.34, -0.6, -0.72).unit();
    let crest = vec![s(0.0, -4.0, 26.6), s(0.0, -8.4, 26.6), poll + v(-0.3, 1.8, 0.9), poll + v(0.1, 0.2, 0.7)];
    let under = vec![s(0.0, -7.0, 10.0), s(0.0, -10.8, 12.0), poll + v(-0.3, 0.2, -8.0), poll + fwd * 3.6 + v(0.0, 1.2, -3.2)];
    let (cc, u) = (spline(&crest, 6), spline(&under, 6));
    for i in (0..cc.len()).step_by(2) {
        let t = i as f64 / (cc.len() as f64 - 1.0);
        let (c, a) = ((cc[i] + u[i]) / 2.0, cc[i] - u[i]);
        let r = a.len() / 2.0;
        let a = a.unit();
        let sd = v(1.0, 0.42 * t, 0.0).unit();
        let w = sd.cross(a).unit();
        e(&mut ops, c, v(5.0 - 2.1 * t, r, 2.6), M3([a.cross(w), a, w]), 1.2);
    }
    // head
    let side = v(0.0, 0.0, 1.0).cross(fwd).unit();
    let side = if side[0] > 0.0 { side } else { -side };
    let side = (side + v(0.0, 0.0, 0.1)).unit();
    let up = side.cross(-fwd);
    let up = if up[2] > 0.0 { up } else { -up };
    let hr = M3([side, -fwd, up]);
    let head = Head { poll, fwd, side, up, hr, g };
    let p = |t: f64, x: f64, z: f64| head.p(t, x, z);
    let jaw = rot(11.0, 0.0, 0.0);
    let j = |t: f64, x: f64, z: f64| head.j(t, x, z);
    // head parts are drawn at unit size and scaled by HS
    let eh = |ops: &mut Vec<Op>, c: V3, r: V3, rr: M3, k: f64| e(ops, c, r * HS, rr, k);
    let ah =
        |ops: &mut Vec<Op>, pts: &[V3], rs: &[f64], k: f64| aa(ops, pts, &rs.iter().map(|q| q * HS).collect::<Vec<_>>(), k, 6);
    let ellh = |c: V3, r: V3, rr: M3| Ellipsoid(c, r * HS, rr);
    let limh = |pts: &[V3], rs: &[f64]| limb(pts, &rs.iter().map(|q| q * HS).collect::<Vec<_>>(), 6);
    eh(&mut ops, p(0.1, 0.0, 0.0), v(2.75, 2.5, 2.3), hr, 0.8);
    eh(&mut ops, p(0.2, 0.0, 0.5), v(2.35, 3.0, 1.75), hr, 0.6); // broad forehead
    ah(&mut ops, &[p(0.25, 0.0, 0.35), p(0.55, 0.0, 0.35), p(0.82, 0.0, 0.0)], &[1.95, 1.6, 1.55], 0.5);
    eh(&mut ops, p(0.9, 0.0, -0.3), v(2.05, 1.35, 1.35), hr, 0.45); // muzzle
    ah(&mut ops, &[j(0.26, 0.0, -2.5), j(0.6, 0.0, -2.2), j(0.88, 0.0, -2.0)], &[1.5, 1.05, 0.95], 0.4);
    eh(&mut ops, j(0.92, 0.0, -2.0), v(1.4, 1.0, 0.8), hr * jaw, 0.3); // chin
    for sx in [-1.0, 1.0] {
        eh(&mut ops, p(0.27, sx * 1.35, -1.5), v(1.15, 2.4, 2.2), hr, 0.4); // cheek
        ah(&mut ops, &[p(0.14, sx * 1.9, 1.15), p(0.27, sx * 2.05, 1.6), p(0.4, sx * 1.7, 1.1)], &[0.45, 0.5, 0.3], 0.4); // brow
        ah(&mut ops, &[p(0.36, sx * 1.95, -0.2), p(0.62, sx * 1.35, -0.35)], &[0.5, 0.2], 0.5); // cheekbone
        ah(&mut ops, &[p(0.83, sx * 0.75, 0.85), p(0.93, sx * 1.25, 0.75), p(0.975, sx * 1.55, 0.1)], &[0.5, 0.62, 0.5], 0.15); // flared nostril
        ops.push(sub(ellh(p(0.965, sx * 1.02, 0.25), v(0.5, 0.75, 0.52), hr * rot(20.0, 0.0, 0.0)), 0.1));
    }
    for sx in [-1.0, 1.0] {
        // eyes, last: a socket, the ball in it, and heavy lids
        ops.push(sub(ellh(p(0.31, sx * 3.0, 0.3), v(0.75, 1.3, 1.0), hr), 0.25));
        e(&mut ops, p(0.31, sx * 2.25, 0.3), v(0.72, 0.95, 0.8) * HS, hr, 0.03);
        ah(&mut ops, &[p(0.2, sx * 2.35, 0.6), p(0.29, sx * 2.55, 1.15), p(0.4, sx * 2.2, 0.75)], &[0.2, 0.27, 0.2], 0.08);
        ah(&mut ops, &[p(0.2, sx * 2.3, -0.1), p(0.31, sx * 2.45, -0.62), p(0.4, sx * 2.15, -0.1)], &[0.18, 0.22, 0.18], 0.08);
    }
    ops.push(sub(limh(&[p(0.52, 0.0, -1.55), p(0.75, 0.0, -1.8), p(1.0, 0.0, -2.1)], &[0.35, 0.72, 0.95]), 0.2)); // mouth
    ah(&mut ops, &[p(0.36, 0.0, -1.2), p(0.45, 0.0, -1.6), j(0.5, 0.0, -2.0)], &[1.6, 1.4, 1.2], 0.4); // corner of the mouth
    ah(&mut ops, &[j(0.5, 0.0, -1.6), j(0.72, 0.0, -1.25), j(0.87, 0.0, -1.2)], &[0.7, 0.62, 0.5], 0.05); // tongue
    // ears
    for sx in [-1.0, 1.0] {
        let (ea, eb) = (p(0.1, sx * 2.5, 0.0), p(0.12, sx * 6.0, -0.9));
        let d = (eb - ea).unit();
        let face = (fwd * 0.75 + up * 0.35 - d * 0.2).unit();
        let face = (face - d * face.dot(d)).unit();
        let er = M3([d.cross(face), face, d]);
        let t = cfg.pick(0.5, 0.66);
        ops.push(add(ellh((ea + eb) / 2.0, v(1.15, t, 2.1), er), 0.3));
        ops.push(sub(ellh((ea + eb) / 2.0 + face * (t * HS + 0.12) + d * 0.2, v(0.62, 0.4, 1.35), er), 0.1));
    }
    f.apply_ops(&ops);
    for h in hooves.iter().copied() {
        claws(f, h.0, h.1, h.2, 1.42);
    }
    head
}

/// Combed hair over the hindquarters and legs (engraved into the surface of the body).
fn hide(f: &mut Field, g: f64, info: &Head, seed: u64) {
    let (n1, n2) = (Noise3::new(1.0, seed + 40), Noise3::new(1.0, seed + 41));
    let n3 = Noise3::new(5.0, seed + 42);
    let (poll, fwd) = (info.poll, info.fwd);
    f.ripple(0.4, |p| {
        let (x, y, z) = (p[0], p[1], p[2]);
        let zz = z - g;
        let leg = ((12.0 - zz) / 3.0).clamp(0.0, 1.0);
        let warp = 0.7 * n3.at(p);
        let a = n1.at(v(x / 0.34, y / 2.4 + warp, (zz + 0.35 * y) / 0.46)); // along the flank
        let b = n2.at(v(x / 0.4, y / 0.42, zz / 2.2)); // down the legs
        let on = ((zz - 2.6) / 0.6).clamp(0.0, 1.0);
        let hd = (p - poll).dot(fwd);
        let on = on * (1.0 - 0.7 * (hd / 2.0).clamp(0.0, 1.0)); // short hair on the face
        0.075 * on * ((1.0 - leg) * a + leg * b)
    });
}

/// A flattened lock wound into a spiral, lying on the surface at p.
fn curl(p: V3, n: V3, up: V3, r: f64, hand: f64, h: f64) -> impl Prim + 'static {
    let n = n.unit();
    let vv = (up - n * up.dot(n)).unit();
    let u = vv.cross(n) * hand;
    let fnfn = move |q: V3| {
        let (dx, dy, dz) = (q[0] - p[0], q[1] - p[1], q[2] - p[2]);
        let [a, b, c] = [u, vv, n].map(|e| dx * e[0] + dy * e[1] + dz * e[2]);
        let rho = (a * a + b * b).sqrt();
        let th = b.atan2(a);
        let s = rho / 0.74 - th / (2.0 * PI);
        let groove = (s - s.round_ties_even()).abs() * 2.0; // 1 in the furrow
        let top =
            h * (1.0 - (rho / r).powi(2) * 0.8).clamp(0.0, 1.0).sqrt() + 0.16 - 0.3 * ((groove - 0.42) / 0.58).clamp(0.0, 1.0);
        let top = top + 0.2 * (1.0 - rho / 0.42).clamp(0.0, 1.0);
        smax(rho - r, (c - top).max(-c - 0.7), 0.14) * 0.72
    };
    let m = r + h + 0.4;
    Func(fnfn, p - V3::splat(m), p + V3::splat(m))
}

/// Rows of curls from the brow over the neck, hump and chest, thinning out behind the shoulder.
fn curls(f: &mut Field, g: f64, info: &Head, rng: &mut Rng) -> Result<()> {
    let m = f.to_solid()?;
    let (props, np, tris) = m.to_mesh_f32();
    let verts: Vec<V3> = props.chunks(np).map(|p| V3([0, 1, 2].map(|a| f64::from(p[a])))).collect();
    let (ja, jb) = (info.j(0.1, 0.0, -2.3), info.j(1.0, 0.0, -2.0));
    let (mut c, mut n, mut ar, mut t, mut keep) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (i, tri) in tris.chunks(3).enumerate() {
        let [a, b, d] = [0, 1, 2].map(|k| verts[tri[k] as usize]);
        let centre = (a + b + d) / 3.0;
        let normal = (b - a).cross(d - a);
        let area = normal.len() + 1e-12;
        let hl = info.hr.inv(centre - info.poll); // head coordinates: side, back, up
        let z = centre[2] - g;
        let along = -hl[1] / (10.4 * HS);
        let s = ((centre - ja).dot(jb - ja) / (jb - ja).dot(jb - ja)).clamp(0.0, 1.0);
        let off_jaw = (centre - ja - (jb - ja) * s).len();
        let lateral = (centre[0] - bend(centre[1])).abs();
        let neck =
            centre[1] < -1.2 - 0.2 * (24.0 - z) && z > 7.2 && (along < 0.0 || hl[2] < -5.2) && off_jaw > 3.3 && lateral < 8.0;
        // keep the forearms and elbows bare
        let neck = neck && !(z < 13.6 && lateral > 3.6);
        let brow = (0.0..0.2).contains(&along) && hl[2] > 0.7 && hl[0].abs() < 2.2;
        if neck || brow {
            keep.push(i);
        }
        c.push(centre);
        n.push(normal / area);
        ar.push(area);
        t.push(along);
    }
    let total: f64 = keep.iter().map(|&i| ar[i]).sum();
    let mut sum = 0.0;
    let mut cdf: Vec<f64> = keep
        .iter()
        .map(|&i| {
            sum += ar[i] / total;
            sum
        })
        .collect();
    let last = *cdf.last().ok_or("no place for curls")?;
    cdf.iter_mut().for_each(|x| *x /= last);
    let mut got: Vec<(V3, f64)> = Vec::new();
    for (big, small, tries) in [(1.16, 0.86, 14000), (0.95, 0.72, 9000), (0.72, 0.66, 9000)] {
        // large curls first, small ones in the gaps
        let picks: Vec<usize> = (0..tries)
            .map(|_| {
                let u = rng.unit();
                keep[cdf.partition_point(|&x| x <= u).min(keep.len() - 1)]
            })
            .collect();
        for i in picks {
            let r = if t[i] > -0.05 { small } else { big };
            if got.iter().any(|&(p, rad)| (p - c[i]).len() - (rad + r) * 0.9 < 0.0) {
                continue;
            }
            got.push((c[i], r));
        }
    }
    for (p, r) in got {
        let mut sum = v(0.0, 0.0, 0.0);
        for i in 0..c.len() {
            if (c[i] - p).len() <= 0.9 {
                sum = sum + n[i] * ar[i];
            }
        }
        let hand = if p[0] > bend(p[1]) { 1.0 } else { -1.0 };
        f.add(curl(p, sum.unit(), v(0.0, 0.5, 1.0), r, hand, 0.34), 0.05);
    }
    Ok(())
}

fn horns(cfg: &Cfg, f: &mut Field, info: &Head) {
    for sx in [-1.0, 1.0] {
        let a = info.p(0.06, sx * 1.9, 1.5);
        let (s, u, w) = (info.side * sx, v(0.0, 0.0, 1.0), v(0.1, -0.99, 0.0));
        let pts = [
            a,
            a + s * 3.4 - u * 0.2 + w * 0.3,
            a + s * 7.0 + u * 0.6 + w * 1.6,
            a + s * 9.4 + u * 3.6 + w * 3.4,
            a + s * 9.2 + u * 7.8 + w * 4.8,
        ];
        let q = spline(&pts, 14);
        let thin = cfg.pick(0.34, 0.52);
        let r: Vec<f64> = linspace(0.0, 1.0, q.len())
            .map(|t| {
                let r = 1.7 * (1.0 - t.powf(1.7)).powf(0.9) + thin * t;
                if t < 0.55 { r + 0.13 * (t * 2.0 * PI / 0.062).sin() * ((0.55 - t) / 0.12).clamp(0.0, 1.0) } else { r }
            })
            .collect();
        f.add(Tube::new(&q, &r, true), 0.12);
        f.add(limb(&[a - s * 0.3, a + s * 0.9 + u * 0.15], &[2.0, 1.95], 3), 0.2); // skin at the root
    }
}

/// The eight-pointed star of Ishtar on the forehead.
fn star(f: &mut Field, info: &Head) -> Result<()> {
    let o0 = info.p(0.33, 0.0, 0.0);
    let o = f.surface_point(o0, info.up, 6.0).ok_or("no forehead for the star")?;
    let n = (info.up + info.fwd * 0.12).unit();
    let vv = (info.fwd - n * info.fwd.dot(n)).unit();
    let u = vv.cross(n);
    let func = move |p: V3| {
        let d = p - o;
        let (a, b, c) = (d.dot(u), d.dot(vv), d.dot(n));
        let (rho, th) = ((a * a + b * b).sqrt(), b.atan2(a));
        let fold = (modulo(th / (PI / 4.0) + 0.5, 1.0) - 0.5).abs() * PI / 4.0;
        let ray = rho * fold.sin() - 0.56 * (1.0 - rho * fold.cos() / 2.0);
        let star = ray.max(c - 0.62).min((rho - 2.05).max(c - 0.2)); // rays in relief on a disc
        let boss = (a * a + b * b + (c - 0.5).powi(2)).sqrt() - 0.5;
        star.min(boss).max(-c - 0.8) * 0.8
    };
    f.add(Func(func, o - V3::splat(2.2), o + V3::splat(2.2)), 0.04);
    Ok(())
}

fn tail(cfg: &Cfg, f: &mut Field, info: &Head, rng: &mut Rng) {
    let s = |x: f64, y: f64, z: f64| info.s(x, y, z);
    let pts = [
        s(0.0, 14.2, 21.0),
        s(0.0, 16.6, 22.4),
        s(-0.8, 18.4, 20.4),
        s(-1.8, 18.6, 16.6),
        s(-0.6, 18.0, 13.0),
        s(2.0, 18.0, 11.4),
        s(4.0, 18.0, 13.2),
    ];
    f.add(limb(&pts, &[1.5, 1.15, 0.95, 0.85, 0.8, 0.8, 0.85], 8), 0.4);
    let (e, d) = (pts[6], v(0.35, -0.05, 1.0).unit());
    let thin = cfg.pick(0.3, 0.5);
    for j in 0..16 {
        let a = 2.4 * j as f64;
        let q = ((j as f64 + 0.5) / 16.0).sqrt();
        let o = v(a.cos(), a.sin() * 0.8, 0.0) * q;
        let l = 5.4 * (1.05 - 0.35 * q) * rng.uniform(0.9, 1.1);
        let line = spline(
            &[
                e - d * 0.9 + o * 0.3,
                e + d * l * 0.35 + o * 1.35,
                e + d * l * 0.72 + o * 1.25 + v(0.5, 0.0, 0.0),
                e + d * l + o * 0.6 + v(1.7, -0.2, 0.0),
            ],
            6,
        );
        let rs: Vec<f64> = linspace(0.0, 1.0, line.len()).map(|t| (0.62 * (1.0 - t.powi(3))).max(thin)).collect();
        f.add(Tube::new(&line, &rs, true), 0.12);
    }
    f.add(limb(&[e, e + d * 2.0, e + d * 3.6 + v(0.5, 0.0, 0.0)], &[0.9, 1.2, 0.7], 6), 0.2);
}

/// Two blasts of steam from the nostrils, streaming down into the chasm and rolling up in scrolls from its floor.
fn breath(f: &mut Field, muzzle: &[V3], seed: u64) {
    let mut rng = Rng::new(seed + 60);
    for (sx, a) in [-1.0, 1.0].into_iter().zip(muzzle.iter().copied()) {
        let b = v(a[0] + sx * 2.2 - 0.6, -16.4 + 0.4 * sx, FLOOR + 0.4);
        let w = b - a;
        let fnfn = move |p: V3| {
            let t = ((p[2] - a[2]) / w[2]).clamp(0.0, 1.0);
            let bow = (PI * t).sin();
            let (x, y) = (p[0] - a[0] - w[0] * t.powf(1.5) - 0.35 * (5.5 * t + sx).sin(), p[1] - a[1] - w[1] * t + 0.7 * bow);
            let (r, an) = (x.hypot(y), y.atan2(x));
            let rad = 0.78 + 1.25 * t.powf(1.2) + 0.9 * ((t - 0.72) / 0.28).clamp(0.0, 1.0).powi(2);
            let ph = an + sx * 2.6 * t;
            let soft = 0.19 * (4.0 * ph + 1.2 * (3.0 * t * PI).sin()).cos() + 0.07 * (7.0 * ph - 5.0 * t).cos();
            smax(r - rad * (1.0 + soft * (t * 4.0).clamp(0.0, 1.0)), (b[2] - p[2]).max(p[2] - a[2] - 0.3), 0.3) * 0.75
        };
        f.add(Func(fnfn, a.min(b) - v(3.6, 3.6, 0.0), a.max(b) + v(3.6, 3.6, 0.4)), 0.15);
        let mut scrolls: Vec<(V3, V3, f64, f64)> = Vec::new();
        for j in 0..9 {
            // scrolls rolling up from the floor of the chasm, over its lip
            let an = 2.0 * PI * j as f64 / 9.0 + 0.3 * sx;
            scrolls.push((
                b + v(0.0, 0.0, 1.3 + rng.uniform(0.0, 1.3)),
                v(an.cos(), 0.85 * an.sin(), 0.0),
                2.9,
                rng.uniform(1.2, 1.65),
            ));
        }
        for (c, o, out, rad) in scrolls.iter().copied() {
            let q = c + o * out;
            f.add(Sphere(q, rad), 0.35);
            let nn = (o * 0.75 + v(0.0, -0.55, 0.45)).unit(); // the scrolls face the viewer
            f.add(curl(q + nn * (rad - 0.4), nn, v(0.0, 0.0, 1.0), rad * 0.95, if o[0] > 0.0 { 1.0 } else { -1.0 }, 0.34), 0.1);
        }
    }
}

/// A small man. Points are local (x his left, y behind him, z up), pelvis at the origin.
fn man(cfg: &Cfg, f: &mut Field, o: V3, rr: M3, s: f64, head: V3, hands: &[V3], feet: &[V3]) {
    let w = |q: V3| o + rr * (q * s);
    let r = |vv: f64| (vv * s).max(cfg.pick(0.38, 0.55));
    f.add(limb(&[w(v(0.0, 0.0, 0.0)), w(v(0.0, -0.05, 1.5)), w(v(0.0, 0.0, 2.7))], &[r(0.72), r(0.66), r(0.85)], 6), 0.1);
    f.add(limb(&[w(v(-0.85, 0.0, 2.95)), w(v(0.85, 0.0, 2.95))], &[r(0.48); 2], 2), 0.2);
    let h = w(head);
    f.add(limb(&[w(v(0.0, 0.0, 3.1)), h], &[r(0.36), r(0.36)], 2), 0.12);
    f.add(Ellipsoid(h, v(0.62, 0.72, 0.82) * s, rr), 0.08);
    f.add(Ellipsoid(h + rr * v(0.0, -0.45, -0.6) * s, v(0.42, 0.36, 0.65) * s, rr), 0.08); // beard
    f.add(Ellipsoid(h + rr * v(0.0, 0.1, 0.32) * s, v(0.8, 0.85, 0.42) * s, rr), 0.04); // cap
    for (sx, hand) in [-1.0, 1.0].into_iter().zip(hands.iter().copied()) {
        let (sh, ha) = (v(sx * 0.95, 0.0, 2.95), hand);
        let el = (sh + ha) / 2.0 + v(sx * 0.35, 0.15, -0.1);
        f.add(limb(&[w(sh), w(el), w(ha)], &[r(0.42), r(0.36), r(0.32)], 4), 0.08);
        f.add(Sphere(w(ha), (0.42 * s).max(cfg.pick(0.42, 0.58))), 0.06);
    }
    for (sx, ft) in [-1.0, 1.0].into_iter().zip(feet.iter().copied()) {
        let hp = v(sx * 0.42, 0.0, -0.2);
        let kn = (hp + ft) / 2.0 + v(sx * 0.15, -0.55, 0.1);
        f.add(limb(&[w(hp), w(kn), w(ft)], &[r(0.55), r(0.45), r(0.36)], 4), 0.08);
        f.add(limb(&[w(ft), w(ft + v(0.0, -0.65, -0.05))], &[r(0.36), r(0.3)], 2), 0.05);
    }
    let kilt = move |p: V3| {
        let (dx, dy, dz) = (p[0] - o[0], p[1] - o[1], p[2] - o[2]);
        let [x, y, z] = (rr.inv(v(dx, dy, dz)) / s).0;
        let q = -(z - 0.5) / 2.0;
        let k = q * 3.0;
        let rad = 0.78 + 0.35 * q.clamp(0.0, 1.0) + 0.16 * (k - k.floor()) + 0.05 * (9.0 * y.atan2(x) + 3.0 * k.floor()).sin();
        smax((x * x + (y * 1.1).powi(2)).sqrt() - rad, (-q).max(q - 1.0) * 2.0, 0.1) * s * 0.75
    };
    f.add(Func(kilt, o - V3::splat(2.6 * s), o + V3::splat(2.6 * s)), 0.05);
}

/// A man hanging from the bull's side of the chasm: from c, out over the drop, find the wall along d.
fn hang(cfg: &Cfg, f: &mut Field, g: f64, c: [f64; 2], d: [f64; 2], s: f64, hands: &[V3], feet: &[V3], drop: f64, head: V3) {
    let d = v(d[0], d[1], 0.0).unit();
    let ts = arange(0.0, 8.0, 0.1).collect::<Vec<_>>();
    let first = ts.iter().position(|&t| f.sample(v(c[0], c[1], g - 1.6) + d * t) < 0.0).unwrap_or(0);
    let o = v(c[0], c[1], g - drop) + d * (ts[first] - 0.75);
    man(cfg, f, o, rot(0.0, 0.0, d[0].atan2(-d[1]).to_degrees()) * rot(-6.0, 0.0, 0.0), s, head, hands, feet);
}

fn men(cfg: &Cfg, f: &mut Field, h: f64) {
    let g = h + LEDGE;
    hang(
        cfg,
        f,
        g,
        [12.8, -5.0],
        [-1.0, 0.35],
        1.15,
        &[v(-1.5, -2.3, 3.6), v(1.4, -2.0, 3.8)],
        &[v(-0.8, -0.5, -2.0), v(0.9, 0.5, -1.7)],
        3.5,
        v(0.1, 0.05, 4.2),
    );
    hang(
        cfg,
        f,
        g,
        [-7.6, -14.6],
        [0.3, 1.0],
        1.15,
        &[v(-1.4, -2.1, 3.7), v(2.3, 0.3, 4.6)],
        &[v(-0.7, 0.5, -1.9), v(0.8, -0.4, -2.2)],
        3.5,
        v(0.35, 0.25, 4.15),
    );
    // falling headlong, legs in the air
    man(
        cfg,
        f,
        v(9.8, -14.4, g - 0.1),
        rot(152.0, 16.0, 40.0),
        1.15,
        v(0.1, -0.3, 4.1),
        &[v(-2.1, -0.8, 4.2), v(2.0, -0.6, 4.6)],
        &[v(-1.5, 0.4, -3.3), v(1.2, -1.6, -2.7)],
    );
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2626;
    let (r, h, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(seed);
    let g = h + LEDGE;
    let mut f = Field::new(v(-24.8, -24.8, 1.0), v(24.8, 24.8, g + 36.0), cfg.vox(0.155));
    f.lo = f.lo - v(0.0, BACK, 0.0); // model the bull about its own origin, then move the field with it
    let info = bull(cfg, &mut f, g);
    hide(&mut f, g, &info, seed);
    curls(&mut f, g, &info, &mut rng)?;
    star(&mut f, &info)?;
    horns(cfg, &mut f, &info);
    tail(cfg, &mut f, &info, &mut rng);
    f.lo = f.lo + v(0.0, BACK, 0.0);
    let muzzle = [-1.0, 1.0].map(|sx| info.p(0.95, sx * 1.02, 0.1) + v(0.0, BACK, 0.0));
    ground(cfg, &mut f, h, r_top, seed);
    rubble(&mut f, h, seed);
    wall(cfg, &mut f, h, seed);
    breath(&mut f, &muzzle, seed);
    men(cfg, &mut f, h);
    f.floor(1.2);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (if p[2] < h + 0.4 { r_top - 0.15 } else { r - 0.35 })));
    f.map(|_, d| d.clamp(-0.9, 0.9));
    f.blur(if !cfg.draft { 0.6 } else { 0.3 }); // takes the saw teeth off hard edges
    f.fill_voids(); // fill hollows sealed inside the figure: they would trap resin
    // the field carries the ground from z = 1.2 up; the bevelled base keeps its rim and its underside
    let under = cylinder(h, r_top - 0.8, r_top - 0.8, cfg.seg(256)).translate(0.0, 0.0, 1.5);
    let m = bevel_base(DIAM, cfg).difference(&under).union(&f.to_solid()?);
    figure(largest(m), &[("head_top", 28.0 + LEDGE)])
}
