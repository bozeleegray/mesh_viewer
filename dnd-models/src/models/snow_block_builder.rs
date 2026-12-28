//! Snow-Block Builder (#1787), Medium NPC, 25 mm base: he has cut the block that closes the wall of the snow house and
//! stands there with it in both arms, the snow knife between his teeth. The sled dog's pup sits in the gap.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Func, Op, Prim, Sphere, Tube};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;

// ---------------------------------------------------------------- frames

/// The builder on the ground, turned toward the gap.
fn man() -> Local {
    Local(at(-1.9, 1.7, 0.0), rot(0.0, 0.0, 20.0), 1.0)
}
/// Trunk from the pelvis up, leaning back under the load.
fn trunk() -> Local {
    let b = man();
    Local(b.p(0.0, 0.4, 10.0), b.1 * rot(-6.0, 0.0, 0.0), 1.0)
}
/// Head, bent toward the pup.
fn head_frame() -> Local {
    let t = trunk();
    Local(t.p(0.0, -0.8, 11.45), man().1 * rot(0.0, 0.0, 10.0) * rot(7.0, -5.0, 0.0), 1.04)
}
/// The block in his arms: half sizes and frame.
const BLOCK: V3 = v(3.2, 1.75, 2.1);
fn load() -> Local {
    let b = man();
    Local(b.p(0.1, -3.95, 14.0), b.1 * rot(-5.0, 5.0, 0.0), 1.0)
}
/// The pup in the gap, side-on to the viewer, its head turned up to him.
fn pup_frame() -> Local {
    let a = 55f64.to_radians();
    Local(at(RING.0 + RING.2 * a.sin(), RING.1 - RING.2 * a.cos(), COURSE - 0.1), rot(0.0, 0.0, -62.0), 1.12)
}

// ---------------------------------------------------------------- snow

/// Center and middle radius of the wall, height of a course.
const RING: (f64, f64, f64) = (0.0, 0.5, 9.45);
const COURSE: f64 = 3.4;

/// Depth inside a box with rounded edges; q from its middle.
fn boxed(q: V3, e: V3, r: f64) -> f64 {
    let d = v(q[0].abs() - e[0] + r, q[1].abs() - e[1] + r, q[2].abs() - e[2] + r);
    v(d[0].max(0.0), d[1].max(0.0), d[2].max(0.0)).len() + d[0].max(d[1]).max(d[2]).min(0.0) - r
}

/// Block of packed snow cut with a knife: slanting strokes of the blade on its long faces, grainy, edges worn.
fn cut_block(cfg: &Cfg, l: Local, e: V3, seed: u64) -> impl Prim {
    let (coarse, fine) = (Noise3::new(1.5, seed), Noise3::new(0.55, seed + 1));
    let (dent, grain) = (cfg.pick(0.12, 0.1), cfg.pick(0.06, 0.0));
    let ext = l.1.extent(e + V3::splat(0.3));
    let c = l.0;
    Func(move |p: V3| {
        let q = l.1.inv(p - c);
        let stroke = strokes(q[0] + 0.35 * q[2], q[2]) * (((q[1].abs() - e[1]) + 0.5) / 0.3).clamp(0.0, 1.0);
        (boxed(q, e, 0.42) + dent * coarse.at(p) + grain * fine.at(p) + stroke) * 0.85
    }, c - ext, c + ext)
}

/// Relief of the knife strokes at a place u along the block, w up.
fn strokes(u: f64, w: f64) -> f64 {
    let k = (u / 1.15 + 0.12 * (w * 1.3).sin()).rem_euclid(1.0);
    0.16 * (1.0 - (k - 0.5).abs() / 0.16).max(0.0)
}

/// Part of the ring wall between two angles (0 the front, 90 degrees his left) and two heights over the ground.
fn arc(cfg: &Cfg, a: (f64, f64), z: (f64, f64), half: f64, ease: f64, seed: u64) -> impl Prim {
    let (mid, ha) = (((a.0 + a.1) / 2.0).to_radians(), ((a.1 - a.0) / 2.0).to_radians());
    let (coarse, fine) = (Noise3::new(1.5, seed), Noise3::new(0.55, seed + 1));
    let grain = cfg.pick(0.06, 0.0);
    let e = v(ha * RING.2, half, (z.1 - z.0) / 2.0);
    let zc = (z.0 + z.1) / 2.0;
    let (mut lo, mut hi) = (V3::splat(1e9), V3::splat(-1e9));
    for t in linspace(-ha, ha, 9) {
        for r in [-1.0, 1.0] {
            let (s, c) = (mid + t).sin_cos();
            let q = RING.2 + r * half;
            lo = lo.min(at(RING.0 + q * s, RING.1 - q * c, z.0));
            hi = hi.max(at(RING.0 + q * s, RING.1 - q * c, z.1));
        }
    }
    Func(move |p: V3| {
        let (x, y) = (p[0] - RING.0, p[1] - RING.1);
        let da = (x.atan2(-y) - mid + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0;
        // the wall leans in: it will be a dome
        let q = v(da * RING.2, x.hypot(y) - (RING.2 - 0.07 * (p[2] - H)), p[2] - H - zc);
        let s = strokes(q[0] + 0.35 * q[2], q[2]) * ((q[1].abs() - half + 0.5) / 0.3).clamp(0.0, 1.0);
        (boxed(q, e, ease) + 0.12 * coarse.at(p) + grain * fine.at(p) + s) * 0.85
    }, lo - V3::splat(0.7), hi + V3::splat(0.4))
}

/// The wall: two courses of blocks with the joints showing, the gap in the upper one, and what he has cut besides.
fn wall(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let lower = [19.0, 45.0, 77.0, 109.0, 141.0, 173.0, 206.0];
    let upper = [[19.0, 33.0], [77.0, 93.0], [93.0, 125.0], [125.0, 157.0], [157.0, 187.0]];
    // snow packed into the joints
    o.push(add(arc(cfg, (20.5, 204.0), (-0.6, COURSE - 0.3), 1.0, 0.2, 40), 0.0));
    o.push(add(arc(cfg, (78.5, 185.0), (COURSE - 1.0, 2.0 * COURSE - 0.35), 0.95, 0.2, 42), 0.0));
    let j = cfg.pick(0.5, 0.75); // width of a joint, in degrees
    for (i, w) in lower.windows(2).enumerate() {
        o.push(add(arc(cfg, (w[0] + j, w[1] - j), (-0.6, COURSE - 0.05), 1.3, 0.4, 50 + 2 * i as u64), 0.03));
    }
    for (i, w) in upper.iter().enumerate() {
        o.push(add(arc(cfg, (w[0] + j, w[1] - j), (COURSE - 0.02, 2.0 * COURSE), 1.25, 0.4, 70 + 2 * i as u64), 0.03));
    }
    // the next blocks, one on the ground and one leaning on it
    let l = Local(at(-7.2, -6.0, 1.75), rot(0.0, 0.0, -33.0), 1.0);
    o.push(add(cut_block(cfg, l, v(2.7, 1.35, 1.75), 90), 0.12));
    let m = Local(at(-9.0, -1.9, 2.15), rot(0.0, 0.0, -80.0) * rot(-19.0, 0.0, 0.0), 1.0);
    o.push(add(cut_block(cfg, m, v(2.3, 1.05, 2.3), 92), 0.12));
    // crumbs
    let mut rng = Rng::new(17);
    for (x, y) in [(-3.6, -8.0), (-2.6, -9.6), (2.4, -9.6), (-10.0, -4.4), (5.0, -2.4), (4.4, 0.6), (-4.6, -9.6), (0.9, -6.2)] {
        let r = rng.uniform(0.38, 0.62) + cfg.pick(0.0, 0.1);
        o.push(add(Cuboid(at(x, y, 0.75 + 0.3 * r), v(r, r * 0.8, r * 0.75), 0.15, rot(20.0 * r, 14.0, rng.uniform(0.0, 90.0))), 0.1));
    }
    o
}

/// Trodden snow with the straight-sided pit the blocks came from, his tracks and the pup's.
fn snow(cfg: &Cfg) -> Op {
    let (big, small) = (Noise2::new(3.2, 1787), Noise2::new(0.8, 1788));
    let fine = cfg.pick(0.07, 0.03);
    let tracks: Vec<(f64, f64, f64, f64)> = vec![(-2.2, -5.0, 15.0, 1.0), (1.6, -3.9, 24.0, 1.0)];
    let paws = [(3.6, -5.6), (4.5, -4.5), (5.2, -5.6), (3.9, -7.0)];
    ground(base_dims(DIAM).2, 1.5, move |x, y| {
        let mut z = 0.72 + 0.2 * big.at(x, y) + fine * small.at(x, y);
        let (s, c) = (-7f64).to_radians().sin_cos();
        let (a, b) = (x + 0.9, y + 8.7);
        let (a, b) = (a * c + b * s, b * c - a * s);
        let pit = (a.abs() - 2.5).max(b.abs() - 1.25);
        z -= 0.62 * (0.5 - pit / 0.3).clamp(0.0, 1.0);
        for &(tx, ty, turn, k) in &tracks {
            let (s, c) = f64::to_radians(turn).sin_cos();
            let (a, b) = ((x - tx) * c + (y - ty) * s, (y - ty) * c - (x - tx) * s);
            let w = 1.0 - 0.18 * (b / 2.0);
            let d = (a / (0.95 * w * k)).hypot(b / (2.0 * k));
            z -= 0.42 * ((1.0 - d) / 0.25).clamp(0.0, 1.0);
        }
        for &(tx, ty) in &paws {
            z -= 0.35 * ((0.62 - (x - tx).hypot(y - ty)) / 0.25).clamp(0.0, 1.0);
        }
        z
    })
}

// ---------------------------------------------------------------- clothes

/// Fur trim: a roll through `p` (closed) with tufts that point along `out` and droop by `down`.
fn fur(cfg: &Cfg, p: &[V3], out: &[V3], r: f64, l: f64, down: V3, seed: u64) -> Vec<Op> {
    let r = r.max(cfg.pick(0.42, 0.58));
    let l = l * cfg.pick(1.0, 0.45);
    let mut o = vec![add(Tube::new(p, &vec![r; p.len()], true), 0.12)];
    let mut rng = Rng::new(seed);
    let len: f64 = p.windows(2).map(|w| (w[1] - w[0]).len()).sum();
    if cfg.fdm && len < 9.0 {
        // cuffs and boot tops: the few tufts that fit would read as fingers
        o[0] = add(Tube::new(p, &vec![0.72; p.len()], true), 0.12);
        return o;
    }
    let rows = if cfg.fdm { 1 } else { 3 };
    let n = (len / cfg.pick(0.72, 0.95)) as usize;
    for row in 0..rows {
        for i in 0..n {
            let t = (i as f64 + row as f64 / rows as f64 + rng.uniform(-0.12, 0.12)).rem_euclid(n as f64) / n as f64 * (p.len() - 1) as f64;
            let (j, u) = (t as usize, t.fract());
            let k = (j + 1).min(p.len() - 1);
            let (q, x) = (mix(p[j], p[k], u), mix(out[j], out[k], u).unit());
            let side = (p[k] - p[j]).unit();
            let lift = [0.75, 0.2, 1.3][row];
            let d = (x * lift + down + side * rng.uniform(-0.3, 0.3)).unit();
            let a = q + x * (r * 0.3);
            let m = a + d * (r + l * 0.4);
            let e = m + (d + down * 0.5 + side * rng.uniform(-0.3, 0.3)).unit() * (l * rng.uniform(0.35, 0.6));
            let w = cfg.choose([0.46, 0.44, 0.26], [0.62, 0.6, 0.52]);
            o.push(add(Tube::new(&[a, m, e], &w, true), cfg.pick(0.09, 0.25)));
        }
    }
    o
}

/// Closed circle round an axis, and the directions out of it.
fn circle(c: V3, m: M3, rx: f64, ry: f64) -> (Vec<V3>, Vec<V3>) {
    linspace(0.0, TAU, 33).map(|a| (c + m * v(rx * a.sin(), -ry * a.cos(), 0.0), m * v(a.sin(), -a.cos(), 0.0))).unzip()
}

fn legs(cfg: &Cfg) -> Vec<Op> {
    let b = man();
    let mut o = Vec::new();
    for (s, foot, turn) in [(-1.0, [-2.75, 0.9, 1.75], -24.0), (1.0, [2.5, -1.5, 1.75], 12.0)] {
        let fwd = b.1 * rot(0.0, 0.0, turn) * v(0.0, -1.0, 0.0);
        let (hip, a) = (b.p(1.45 * s, 0.5, 9.6), b.p(foot[0], foot[1], foot[2]));
        let (k, a) = two_bone(hip, a, 4.35, 4.2, fwd + b.dir(0.3 * s, 0.0, 0.0));
        o.push(add(union![0.4; Cone(hip, k, 1.75, 1.35), Cone(k, a, 1.3, 1.05)], 0.3));
        let d = (a - k).unit();
        o.extend(shoe(a, fwd, 1.08));
        let top = k + d * 1.5;
        o.push(add(union![0.4; Cone(top, a, 1.42, 1.22), Ellipsoid(a - UP * 0.1, v(1.25, 1.3, 1.1), M3::ID)], 0.12));
        let (p, x) = circle(top, basis(d * -1.0, fwd), 1.32, 1.32);
        o.extend(fur(cfg, &p, &x, 0.5, 0.85, d * 0.8, if s > 0.0 { 31 } else { 29 }));
        // crossed thongs
        for (t, tilt) in [(0.42, 0.35), (0.42, -0.35), (0.82, 0.35), (0.82, -0.35)] {
            o.push(add(hoop(mix(top, a, t), d + fwd.cross(UP) * tilt, 1.32, cfg.pick(0.24, 0.36)), 0.05));
        }
    }
    o
}

fn parka(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let g = Gown {
        rows: vec![
            [-3.4, 4.0, 3.5, 0.0, 0.1],
            [-1.4, 3.6, 3.1, 0.0, 0.1],
            [1.2, 3.0, 2.55, 0.0, 0.0],
            [3.4, 3.1, 2.5, 0.0, 0.0],
            [5.7, 3.2, 2.4, 0.0, 0.05],
            [7.4, 2.75, 2.0, 0.0, 0.15],
            [8.7, 1.65, 1.5, 0.0, 0.1],
        ],
        folds: |a: f64, z: f64| {
            0.2 * (6.0 * a + 0.7 * (2.0 * a).sin()).cos() * ((0.6 - z) / 3.0).clamp(0.0, 1.0)
                + 0.12 * (5.0 * a + 1.1 * z).cos() * ((z - 1.6) / 1.5).clamp(0.0, 1.0) * ((7.0 - z) / 2.0).clamp(0.0, 1.0)
        },
        frame: t,
    };
    let mut o = Vec::new();
    let mut trim = Vec::new();
    // hem
    let (p, x): (Vec<V3>, Vec<V3>) = linspace(0.0, 360.0, 41).map(|a| g.on(a, -3.15, -0.1)).unzip();
    trim.extend(fur(cfg, &p, &x, 0.55, 1.0, UP * -0.8, 3));
    // band of triangles
    if !cfg.fdm {
        for (z, r) in [(-0.35, 0.1), (-1.75, 0.1)] {
            trim.push(sub(g.band(0.0, 360.0, z, 0.0, r), 0.04));
        }
        let line: Vec<(f64, f64)> = (0..=48).map(|i| (i as f64 * 7.5, if i % 2 == 0 { -1.6 } else { -0.5 })).collect();
        trim.push(sub(Tube::new(&g.line(&line, 0.0), &[0.13; 49], true), 0.04));
    }
    // belt, its knot at his left side
    for z in [0.95, 1.5] {
        trim.push(add(g.band(0.0, 360.0, z, 0.1, cfg.pick(0.4, 0.5)), 0.12));
    }
    let k = g.on(48.0, 1.2, 0.45).0;
    trim.push(add(Sphere(k, 0.72), 0.08));
    for (a, z) in [(58.0, -2.3), (43.0, -1.5)] {
        let q = |f: f64| g.on(48.0 + (a - 48.0) * f, 1.2 + (z - 1.2) * f, 0.3).0;
        trim.push(add(curve(&[k, q(0.4), q(1.0)], &[cfg.pick(0.34, 0.52)]), 0.06));
    }
    // sheath of the snow knife on his right side, empty
    let (c, n) = g.on(-82.0, 0.9, 0.55);
    let e = g.on(-98.0, -3.6, 1.0).0;
    let d = (e - c).unit();
    let m = basis(d, n);
    trim.push(add(union![0.3; Cuboid(mix(c, e, 0.45), v(0.95, 0.5, 2.3), 0.3, m), Cone(mix(c, e, 0.8), e, 0.65, 0.5)], 0.08));
    trim.push(sub(Cuboid(c - d * 0.35, v(0.55, cfg.pick(0.2, 0.24), 0.9), 0.05, m), 0.04));
    for f in [0.12, 0.62] {
        trim.push(add(Cuboid(mix(c, e, f), v(1.05, 0.62, 0.2), 0.15, m), 0.05));
    }
    // neck, shoulders
    let l = head_frame();
    o.push(add(Cone(t.p(0.0, 0.3, 8.0), l.p(0.0, 0.3, -1.2), 1.4, 1.15), 0.3));
    o.push(add(t.cone([-2.5, 0.1, 7.0], [2.5, 0.1, 7.0], 1.45, 1.45), 0.5));
    // hood thrown back: a soft bag behind the neck, fur round its opening
    let m = t.1 * rot(-24.0, 0.0, 0.0);
    let c = t.p(0.0, 0.75, 8.95);
    trim.push(add(union![0.7; Ellipsoid(c + m * v(0.0, 1.15, -0.9), v(2.45, 1.75, 1.5), m), Ellipsoid(c + m * v(0.0, 2.3, -1.9), v(1.5, 1.2, 1.7), m)], 0.3));
    trim.push(sub(Ellipsoid(c + m * v(0.0, 0.5, 0.5), v(1.95, 1.75, 1.1), m), 0.2));
    let (p, x): (Vec<V3>, Vec<V3>) = linspace(52.0, 308.0, 25).map(|a: f64| {
        // open at the throat, where its ends run down to the chest
        let (s, k) = a.to_radians().sin_cos();
        let low = 1.5 * k.max(0.0).powi(2);
        (c + m * v(2.45 * s, -2.2 * k - 0.2 * low, -low), m * v(s, -k, -0.2))
    }).unzip();
    trim.extend(fur(cfg, &p, &x, 0.52, 1.0, m * v(0.0, 0.0, -0.3), 9));
    // the slit of the collar with its toggles, and the seam of the yoke
    let yoke: Vec<(f64, f64)> = vec![(-74.0, 5.7), (-45.0, 5.0), (0.0, 4.5), (45.0, 5.0), (74.0, 5.7)];
    trim.push(add(curve(&g.line(&yoke, 0.08), &[cfg.pick(0.26, 0.42)]), 0.08));
    let back: Vec<(f64, f64)> = vec![(112.0, 5.9), (145.0, 5.2), (180.0, 4.8), (215.0, 5.2), (248.0, 5.9)];
    trim.push(add(curve(&g.line(&back, 0.08), &[cfg.pick(0.26, 0.42)]), 0.08));
    trim.push(sub(curve(&g.line(&[(0.0, 8.6), (0.0, 7.0), (0.0, 5.1)], 0.06), &[cfg.pick(0.14, 0.2)]), 0.06));
    for z in [5.6, 6.7] {
        let (q, n) = g.on(0.0, z, 0.22);
        let w = n.cross(UP).unit() * 0.62;
        trim.push(add(Cone(q - w, q + w, cfg.pick(0.27, 0.48), cfg.pick(0.27, 0.48)), 0.05));
    }
    if !cfg.fdm {
        for (line, a0, a1) in [(&yoke, -62.0, 62.0), (&back, 122.0, 238.0)] {
            // stitched zigzag along the yoke
            let pts: Vec<(f64, f64)> = linspace(a0, a1, 25).enumerate().map(|(i, a)| (a, interp(a, line) - if i % 2 == 0 { 0.45 } else { 1.0 })).collect();
            trim.push(sub(Tube::new(&g.line(&pts, 0.02), &[0.11; 25], true), 0.04));
        }
    }
    o.push(add(g, 0.25));
    o.extend(trim);
    o
}

/// Sleeves, cuffs and mittens; the mittens hold the block by its ends.
fn arms(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), load());
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let x = BLOCK[0];
        let (y, z) = if s < 0.0 { (-0.1, -1.2) } else { (-0.1, -0.5) };
        let c = l.p(s * (x + 0.42), y, z);
        let w = l.p(s * (x + 0.85), y + 2.1, z - 0.75);
        let sh = t.p(s * 3.0, 0.1, 6.9);
        let (e, w) = two_bone(sh, w, 4.5, 4.2, man().1 * v(s * 0.9, 0.6, -0.7));
        let d = (w - e).unit();
        o.push(add(union![0.4; Sphere(sh, 1.7), Cone(sh, e, 1.6, 1.45), Cone(e, w - d * 0.4, 1.45, 1.2)], 0.4));
        // the sleeve creases at the elbow
        let u = (e - sh).unit();
        for (p, a, r) in [(mix(sh, e, 0.45), (u + d * 0.2).unit(), 1.74), (mix(sh, e, 0.75), (u + d * 0.5).unit(), 1.7), (mix(e, w, 0.2), (d + u * 0.5).unit(), 1.66), (mix(e, w, 0.45), (d + u * 0.2).unit(), 1.53)] {
            // deepest on the inner side, where the cloth is pushed together
            o.push(sub(hoop(p + (mix(sh, w, 0.5) - e).unit() * 0.13, a, r, 0.2), 0.26));
        }
        // stitched seam where the sleeve is set in
        o.push(sub(hoop(mix(sh, e, 0.1), u, 1.72, cfg.pick(0.12, 0.17)), 0.05));
        // mitten: palm on the end face, fingers round the front edge, thumb on top
        let q = |a: f64, b: f64, h: f64| l.p(s * (x + a), y + b, z + h);
        o.push(add(union![0.45;
            Cone(w, c, 0.95, 1.0),
            Ellipsoid(c, v(0.72, 1.35, 1.15), l.1),
            Ellipsoid(q(0.35, -1.45, 0.05), v(0.72, 1.0, 1.1), l.1),
            Ellipsoid(q(-0.75, -2.0, 0.1), v(1.55, 0.62, 1.05), l.1 * rot(0.0, 0.0, s * 8.0))], 0.08));
        o.push(add(curve(&[q(0.45, 0.3, 0.7), q(0.4, -0.5, 1.45), q(0.25, -1.15, 1.95)], &[0.6, 0.55, 0.52]), 0.12));
        if !cfg.fdm {
            // seam round the edge of the mitten
            o.push(sub(curve(&[q(0.6, 0.7, 1.15), q(1.0, -0.6, 0.85), q(0.85, -1.9, 0.8), q(-0.3, -2.6, 0.95), q(-1.6, -2.5, 0.75)], &[0.1]), 0.04));
        }
        let (p, x) = circle(w - d * 0.35, basis(d, UP), 1.18, 1.18);
        o.extend(fur(cfg, &p, &x, 0.5, 0.7, d * -0.35, 21 + (s > 0.0) as u64));
    }
    o.push(add(cut_block(cfg, l, BLOCK, 94), 0.02));
    // his chest carries part of the weight
    let b = man();
    o.push(add(Cuboid(mix(l.p(0.0, 1.0, 0.0), t.p(0.0, -1.5, 4.0), 0.5), v(1.9, 1.2, 1.2), 0.4, b.1), 0.2));
    o
}

// ---------------------------------------------------------------- head

/// The snow knife in his teeth: a flat blade of bone toward his left, the handle wound with cord.
fn knife(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let t = cfg.pick(0.27, 0.5);
    let k = Local(l.p(0.0, -2.38, -1.3), l.1 * rot(2.0, 4.0, -4.0), 0.92);
    let hw = cfg.pick(0.0, 0.06);
    let blade = Func(move |p: V3| {
        let q = k.1.inv(p - k.0);
        let x = q[0];
        // deepest near the end, one edge straight
        let up = 0.38 + hw + 0.02 * x;
        let dn = 0.36 + hw + 0.5 * (x / 4.6).clamp(0.0, 1.0).powf(1.3);
        let tip = (x - 5.3 + 0.9 * ((q[2] + dn) / (up + dn)).clamp(0.0, 1.0).powi(2) * 1.4).max(-1.2 - x);
        (q[2] - up).max(-dn - q[2]).max(q[1].abs() - t * (1.0 - 0.25 * ((-q[2]) / dn).clamp(0.0, 1.0))).max(tip) * 0.8
    }, k.0 - V3::splat(5.6), k.0 + V3::splat(5.6));
    let r = cfg.pick(0.4, 0.55);
    let mut o = vec![
        add(blade, 0.03),
        add(k.cone([-0.9, 0.0, 0.0], [-3.7, 0.05, -0.1], r, r * 1.05), 0.08),
        add(k.sphere([-3.85, 0.05, -0.1], r * 1.3), 0.1),
    ];
    for i in 0..cfg.choose(5, 3) {
        let x = -1.35 - i as f64 * cfg.pick(0.38, 0.75);
        o.push(add(hoop(k.p(x, 0.0, 0.0), k.dir(1.0, 0.0, 0.18), r * 0.98, cfg.pick(0.17, 0.28)), 0.03));
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Grit, (0.12, -0.12), (0.45, 0.5), 0.15);
    for s in [-1.0, 1.0] {
        // brows: one up, one down
        let h = if s > 0.0 { 0.28 } else { 0.0 };
        let r = cfg.pick(0.23, 0.4);
        o.push(add(l.tube(&[[s * 0.3, -2.1, 0.68 + 0.6 * h], [s * 0.85, -2.08, 0.92 + h], [s * 1.5, -1.65, 0.62 + h]], &[r, r * 1.15, r * 0.8]), 0.06));
        // thin moustache, drooping past the knife
        o.push(add(l.tube(&[[s * 0.2, -2.35, -0.86], [s * 0.8, -2.2, -0.98], [s * 1.2, -1.85, -1.6], [s * 1.2, -1.75, -2.15]], &[cfg.pick(0.24, 0.42), cfg.pick(0.27, 0.45), cfg.pick(0.18, 0.4)]), 0.06));
        if !cfg.fdm {
            for z in [0.2, -0.12, -0.42] {
                o.push(sub(l.cone([s * 1.4, -1.74, z * 0.5], [s * 1.75, -1.2, z], 0.08, 0.06), 0.04));
            }
        }
    }
    // beard on the chin
    for x in cfg.choose(vec![-0.45, -0.15, 0.15, 0.45], vec![-0.3, 0.3]) {
        o.push(add(l.tube(&[[x, -1.8, -1.85], [x * 1.1, -2.1, -2.5], [x * 0.45, -2.05, -3.2]], &[cfg.pick(0.32, 0.5), cfg.pick(0.32, 0.5), cfg.pick(0.22, 0.48)]), 0.1));
    }
    if !cfg.fdm {
        for z in [1.3, 1.62] {
            o.push(sub(l.tube(&[[-0.8, -1.72 + 0.3 * (z - 1.3), z], [0.0, -1.95 + 0.4 * (z - 1.3), z + 0.06], [0.8, -1.72 + 0.3 * (z - 1.3), z + 0.1]], &[0.08]), 0.05));
        }
    }
    // hair: thick black strands from the crown, a straight fringe, over the ears at the sides
    o.push(add(l.ell([0.0, 0.45, 0.75], [2.05, 1.95, 1.9]), 0.1));
    let mut rng = Rng::new(5);
    for (layer, n) in cfg.choose(vec![(0.0, 26), (1.0, 17)], vec![(0.0, 15)]) {
        for i in 0..n {
            let a = TAU * (i as f64 + 0.5 * layer) / n as f64 + rng.uniform(-0.06, 0.06);
            let (s, c) = a.sin_cos();
            // c = 1 in front
            let front = ((c - 0.3) / 0.3).clamp(0.0, 1.0);
            let end = (-1.35 + 0.5 * layer) * (1.0 - front) + (1.5 + 0.3 * layer) * front + rng.uniform(-0.2, 0.2);
            let ry = |z: f64| (1.0 - ((z - 0.35) / 2.25).powi(2)).max(0.12).sqrt();
            let q = |z: f64, k: f64, turn: f64| {
                let (s, c) = (a + turn).sin_cos();
                [(2.08 + k) * s * ry(z), 0.18 - (2.12 + k) * c * ry(z), z]
            };
            let k = 0.16 + 0.12 * layer;
            let mid = (2.05 + end) / 2.0;
            let w = cfg.pick(0.36, 0.54);
            let p = [[0.25 * s, 0.55 - 0.2 * c, 2.55], q(1.95, k, 0.12), q(mid, k, 0.05), q(end, k + 0.1, rng.uniform(-0.08, 0.08))];
            o.push(add(l.tube(&p, &[w * 0.9, w, w, cfg.pick(0.24, 0.5)]), cfg.pick(0.05, 0.14)));
        }
    }
    o.extend(knife(cfg, &l));
    o
}

// ---------------------------------------------------------------- the pup

fn pup(cfg: &Cfg) -> Vec<Op> {
    let l = pup_frame();
    let fd = cfg.fdm;
    let thin = |r: f64| r.max(cfg.pick(0.24, 0.5) / l.2);
    let mut o = vec![
        add(l.ell([0.0, 1.05, 1.15], [1.35, 1.45, 1.25]), 0.0),
        add(l.ell_r([0.0, 0.1, 2.15], [1.2, 1.2, 1.75], rot(-24.0, 0.0, 0.0)), 0.5),
        add(l.cone([0.0, -0.35, 2.9], [0.0, -0.6, 4.1], 1.1, 0.95), 0.35),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 0.62, -0.7, 2.1], [s * 0.66, -0.95, 0.35], thin(0.52), thin(0.44)), 0.2));
        o.push(add(l.ell([s * 0.68, -1.25, 0.3], [thin(0.5), 0.72, 0.36]), 0.12));
        o.push(add(l.ell([s * 1.1, 0.75, 1.0], [0.62, 1.05, 0.95]), 0.2));
        o.push(add(l.ell([s * 1.3, -0.3, 0.3], [thin(0.48), 0.95, 0.36]), 0.12));
        if !fd {
            for x in [-0.16, 0.16] {
                o.push(sub(l.cone([s * 0.68 + x, -1.75, 0.55], [s * 0.68 + x, -2.05, 0.1], 0.07, 0.07), 0.03));
                o.push(sub(l.cone([s * 1.3 + x, -1.05, 0.55], [s * 1.3 + x, -1.3, 0.1], 0.07, 0.07), 0.03));
            }
        }
    }
    // bushy tail, curled over the back
    o.push(add(l.tube(&[[0.0, 2.2, 0.9], [0.0, 3.0, 1.9], [0.0, 2.85, 3.1], [0.1, 1.95, 3.5], [0.2, 1.3, 3.0]], &[0.5, 0.68, 0.74, 0.66, 0.4]), 0.15));
    // head, too big for it, looking up at him and a little at you
    let h = Local(l.p(0.0, -0.75, 4.75), l.1 * rot(-24.0, 12.0, 14.0), l.2 * 1.12);
    o.push(add(h.ell([0.0, 0.05, 0.1], [1.25, 1.2, 1.08]), 0.25));
    o.push(add(h.cone([0.0, -0.7, -0.25], [0.0, -1.4, -0.32], 0.68, 0.5), 0.2));
    o.push(add(h.ell([0.0, -1.78, -0.08], [0.34, 0.27, 0.25]), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([s * 0.8, -0.45, -0.35], [0.55, 0.6, 0.5]), 0.2));
        // ears: broad at the root, one up, the tip of the other folded
        let ear = |a: [f64; 3], b: [f64; 3], ra: f64, rb: f64| h.cone(a, b, thin(ra), thin(rb));
        for x in [-0.3, 0.0, 0.3] {
            o.push(add(ear([s * 0.72 + x, 0.15, 0.65], [s * 0.92 + 0.3 * x, 0.12, 1.45], 0.36, 0.27), 0.12));
        }
        if s < 0.0 {
            o.push(add(ear([s * 0.92, 0.12, 1.4], [s * 0.97, 0.14, 1.8], 0.32, 0.18), 0.08));
        } else {
            o.push(add(ear([s * 0.92, 0.1, 1.45], [s * 1.1, -0.4, 1.3], 0.34, 0.24), 0.08));
        }
        if !fd {
            o.push(sub(h.ell([s * 0.8, -0.28, 1.05], [0.24, 0.26, 0.42]), 0.08));
        }
        // eyes, wide open, with a light brow
        o.push(sub(h.ell([s * 0.52, -1.1, 0.24], [0.4, 0.26, 0.34]), 0.12));
        o.push(add(h.sphere([s * 0.5, -0.86, 0.24], 0.32), 0.02));
        if !fd {
            o.push(sub(h.sphere([s * 0.46, -1.2, 0.27], 0.12), 0.02));
        }
    }
    // smile and tongue
    if !fd {
        o.push(sub(h.tube(&[[-0.6, -1.1, -0.42], [-0.35, -1.7, -0.52], [0.0, -1.85, -0.45], [0.35, -1.7, -0.52], [0.6, -1.1, -0.42]], &[0.1]), 0.04));
        o.push(sub(h.cone([0.0, -1.1, 0.5], [0.0, -1.0, 0.95], 0.1, 0.06), 0.1));
    }
    o.push(add(h.tube(&[[0.1, -1.4, -0.62], [0.14, -1.72, -0.8], [0.16, -1.76, -1.12]], &[cfg.pick(0.27, 0.5), cfg.pick(0.28, 0.5), cfg.pick(0.25, 0.48)]), 0.04));
    // puppy fur: every lock lies on the body, only its tip lifts
    let w = cfg.pick(0.3, 0.46);
    let mut tuft = |fr: &Local, a: [f64; 3], b: [f64; 3]| o.push(add(fr.tube(&[a, [(a[0] + b[0]) * 0.52, (a[1] + b[1]) * 0.5, (a[2] + b[2]) * 0.5], b], &[w, w * 0.95, cfg.pick(0.2, 0.44)]), cfg.pick(0.07, 0.25)));
    for (i, x) in linspace(-1.0, 1.0, if fd { 3 } else { 6 }).enumerate() {
        let z = 3.2 + 0.25 * (i % 2) as f64;
        tuft(&l, [x * 0.8, -1.15 + 0.5 * x * x, z], [x * 0.65, -1.4 + 0.5 * x * x, z - 0.95]);
        if !fd {
            tuft(&l, [x * 0.6, -1.05 + 0.4 * x * x, z - 0.8], [x * 0.45, -1.15 + 0.4 * x * x, z - 1.65]);
        }
        tuft(&l, [x * 0.95, 0.35 - 0.3 * x * x, z + 0.2], [x * 1.05, 0.85 - 0.4 * x * x, z - 0.6]);
    }
    if !fd {
        for s in [-1.0, 1.0] {
            // cheeks
            for (x, y, z) in [(0.95, -0.25, 0.0), (1.05, -0.2, -0.35)] {
                tuft(&h, [s * x, y, z], [s * (x + 0.2), y + 0.4, z - 0.4]);
            }
            // flanks
            for (x, y, z) in [(0.95, 0.3, 2.75), (0.98, 0.75, 2.3), (1.02, -0.1, 2.25), (1.1, 1.3, 1.9), (0.85, 1.7, 2.1), (1.02, 0.35, 2.0)] {
                tuft(&l, [s * x, y, z], [s * (x + 0.05), y + 0.4, z - 0.65]);
            }
            // tail, the locks follow its curl
            for (a, b) in [([0.32, 2.7, 1.3], [0.42, 3.4, 2.1]), ([0.35, 3.05, 2.1], [0.42, 3.35, 3.0]), ([0.4, 2.95, 2.9], [0.4, 2.65, 3.75]), ([0.35, 2.4, 3.5], [0.4, 1.6, 3.85]), ([0.35, 1.8, 3.4], [0.35, 1.0, 3.1])] {
                tuft(&l, [s * a[0], a[1], a[2]], [s * b[0] + 0.05, b[1], b[2]]);
            }
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![snow(cfg)];
    ops.extend(wall(cfg));
    ops.extend(legs(cfg));
    ops.extend(parka(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    ops.extend(pup(cfg));
    let crown = head_frame().p(0.0, 0.4, 2.9)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
