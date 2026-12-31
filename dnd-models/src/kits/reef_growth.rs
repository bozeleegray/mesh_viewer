//! Sunken Reef Town (#1561): rippled seabed, corals, sponges, anemones, urchins, shells, kelp, bubbles, pearl lamps, and the living
//! reef wall with the joint that the gate shares. (Rust only)
//!
//! What grows on a wall is placed by a closure that gives the point and the outward normal for a place `u` along the wall and a
//! height. `u` is an angle on a round wall (`kits::fey::Round`: 0 = front, 90 = +X) and mm on a flat one; `du` is the change of
//! `u` per mm.
use crate::geom::{basis, linspace, smoothstep, v, M3, UP, V3};
use crate::kits::fey::Round;
use crate::kits::forest::lancet;
use crate::kits::jungle::leaf;
use crate::kits::underdark::{ball, lathe, polar};
use crate::kits::village::{at, bx, chain, cylinder, diff, hull, place, prism_on, relief_slab, sphere, union, warped_column};
use crate::kits::village_join::{dogbone_clip, dogbone_socket};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// Top of the seabed where it is level.
pub const GROUND: f64 = 2.0;
/// Half the clear gap between two neighboring pieces.
pub const EDGE: f64 = 0.2;

/// Point and outward normal at a place on a wall.
pub type Face<'a> = &'a dyn Fn(f64, f64) -> (V3, V3);

/// Axes of a thing that stands on a surface with the normal n: its z along n, its y upward (on a floor: to the rear).
pub fn facing(n: V3) -> M3 {
    basis(n, if n.unit()[2].abs() > 0.9 { v(0.0, 1.0, 0.0) } else { UP })
}

// ---------------------------------------------------------------- seabed

/// Seabed with the half sizes `half`: sand ripples that wander, level at `GROUND` on the discs `keep` [(x, y, r)] and beveled at
/// the edge.
pub fn seabed(cfg: &Cfg, half: [f64; 2], keep: &[[f64; 3]], seed: u64) -> Manifold {
    let drift = Noise2::new(13.0, seed);
    let grid = |h: f64| linspace(-h, h, (2.0 * h / cfg.vox(0.5)).ceil() as usize + 1).collect::<Vec<f64>>();
    relief_slab(&grid(half[0]), &grid(half[1]), 0.0, |x, y| {
        let edge = (half[0] - x.abs()).min(half[1] - y.abs());
        let free = keep.iter().fold(1.0f64, |f, k| f.min(smoothstep(0.3, 1.8, (x - k[0]).hypot(y - k[1]) - k[2])));
        let wave = (2.0 * PI * (y + 0.3 * x) / 3.6 + 5.0 * drift.at(x, y)).sin();
        GROUND + 0.36 * wave * free * smoothstep(0.6, 2.2, edge) - 0.6 * (1.0 - smoothstep(0.0, 0.8, edge))
    })
}

/// Tuft of n blades of sea grass, up to h high, that lean outward and wave.
pub fn sea_grass(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, n: usize, rng: &mut Rng) -> Manifold {
    let r = cfg.pick(0.48, 0.6);
    let a0 = rng.uniform(0.0, 360.0);
    let mut out = vec![ball(cfg, x, y, z, 1.3, [1.0, 1.0, 0.5], 16)];
    for k in 0..n {
        let a = a0 + 360.0 * k as f64 / n as f64;
        let l = h * rng.uniform(0.65, 1.0);
        let p = |off: f64, t: f64| {
            let [px, py] = polar(x, y, off, a + 25.0 * t);
            v(px, py, z - 0.3 + (l + 0.3 - r) * t)
        };
        let lean = l * rng.uniform(0.1, 0.24);
        out.push(chain(&[p(0.5, 0.0), p(0.5 + 0.2 * lean, 0.4), p(0.5 + 0.75 * lean, 0.75), p(0.5 + lean, 1.0)], &[1.3 * r, 1.15 * r, r, 0.85 * r], cfg.seg(10)));
    }
    union(&out)
}

/// Stem of kelp through the points with leaves l long to either side; its last point has to rest on something.
pub fn kelp(cfg: &Cfg, pts: &[V3], n: V3, l: f64) -> Manifold {
    let r = cfg.pick(0.6, 0.75);
    let mut out = vec![chain(pts, &[1.35 * r, r], cfg.seg(12)), at(&sphere(2.2 * r, cfg.seg(16)), pts[0])];
    for (i, w) in pts.windows(2).enumerate() {
        let d = (w[1] - w[0]).unit();
        for (j, t) in [0.25, 0.75].into_iter().enumerate() {
            let side = n.cross(d).unit() * if (i + j) % 2 == 0 { 1.0 } else { -1.0 };
            let away = (side + d * 1.3).unit();
            out.push(leaf(cfg, w[0].lerp(w[1], t) + away * (0.34 * l), n, away, l, 0.42 * l));
        }
    }
    union(&out)
}

/// Column of fused bubbles that rises h from p; it needs a wall or a stem at its side when it is tall.
pub fn bubbles(cfg: &Cfg, p: V3, h: f64, r: f64, rng: &mut Rng) -> Manifold {
    let (mut z, mut last) = (0.0, 1.15 * r);
    let mut out = vec![at(&sphere(last, cfg.seg(20)), p)];
    while z < h - 1.2 * r {
        let next = (r * rng.uniform(0.72, 1.12)).max(cfg.pick(0.6, 0.8));
        z += 0.68 * (last + next);
        last = next;
        let a = rng.uniform(0.0, 2.0 * PI);
        out.push(at(&sphere(next, cfg.seg(20)), p + v(0.3 * r * a.cos(), 0.3 * r * a.sin(), z)));
    }
    union(&out)
}

// ---------------------------------------------------------------- corals

/// Depth of the winding valleys of brain coral at a point, 0 on the ridges and 1 at the bottom.
pub fn valleys(n: &Noise3, p: V3) -> f64 {
    1.0 - smoothstep(0.02, 0.2, n.at(p).abs())
}

/// Body of brain coral with the outline of a `Round`, between two heights; valleys `dep` deep. Its axis is that of `body`.
pub fn brain_column(cfg: &Cfg, body: &Round, z0: f64, z1: f64, dep: f64, seed: u64) -> Manifold {
    column(cfg, body, z0, z1, |_, _| 0.0, dep, seed)
}

/// The same with a swelling `swell(angle, z)` added to the radius.
pub fn column(cfg: &Cfg, body: &Round, z0: f64, z1: f64, swell: impl Fn(f64, f64) -> f64, dep: f64, seed: u64) -> Manifold {
    let n = Noise3::new(cfg.pick(2.6, 3.4), seed);
    let step = cfg.vox(0.36);
    let wide = body.prof.iter().fold(0.0f64, |a, q| a.max(q[1]));
    let nt = (2.0 * PI * wide / step).ceil() as usize;
    let nz = ((z1 - z0) / step).ceil() as usize + 1;
    let r = |a: f64, z: f64| {
        let r = body.r(z) + swell(a + 90.0, z);
        let (s, c) = a.to_radians().sin_cos();
        r - dep * valleys(&n, v(r * c, r * s, z))
    };
    warped_column(r, z0, z1, nz, nt).translate(body.x, body.y, 0.0)
}

/// Radius of a rounded rectangle with the half sizes `half` in the direction `ang` (0 = front, 90 = +X); n: how square it is.
pub fn squarish(half: [f64; 2], n: f64, ang: f64) -> f64 {
    let (s, c) = ang.to_radians().sin_cos();
    ((s / half[0]).abs().powf(n) + (c / half[1]).abs().powf(n)).powf(-1.0 / n)
}

/// Point and outward normal on an upright wall round `mid` with that outline.
pub fn on_squarish(mid: [f64; 2], half: [f64; 2], n: f64, ang: f64, z: f64) -> (V3, V3) {
    let [x, y] = polar(0.0, 0.0, squarish(half, n, ang), ang);
    let slope = |q: f64, h: f64| (q / h).abs().powf(n - 1.0) * q.signum() / h;
    (v(mid[0] + x, mid[1] + y, z), v(slope(x, half[0]), slope(y, half[1]), 0.0).unit())
}

/// Body of brain coral with that outline between two heights; lumps up to `amp` deep.
pub fn squarish_column(cfg: &Cfg, mid: [f64; 2], half: [f64; 2], n: f64, z: [f64; 2], amp: f64, seed: u64) -> Manifold {
    let r = half[0].max(half[1]);
    let lumps = Noise3::new(7.0, seed + 5);
    let swell = |a: f64, z: f64| {
        let q = squarish(half, n, a);
        let [x, y] = polar(0.0, 0.0, q, a);
        q - r - amp * (0.5 + lumps.at(v(x, y, z)).clamp(-0.5, 0.5))
    };
    column(cfg, &Round { x: mid[0], y: mid[1], prof: vec![[z[0], r], [z[1], r]] }, z[0], z[1], swell, 0.4, seed)
}

/// Head of brain coral of radius r round p.
pub fn brain_ball(cfg: &Cfg, p: V3, r: f64, seed: u64) -> Manifold {
    let prof = linspace(-0.98, 0.98, 25).map(|t| [r * t, r * (1.0 - t * t).sqrt()]).collect();
    at(&brain_column(cfg, &Round { x: 0.0, y: 0.0, prof }, -0.98 * r, 0.98 * r, cfg.pick(0.35, 0.45), seed), p)
}

fn sprout(cfg: &Cfg, p: V3, d: V3, l: f64, r: f64, depth: usize, rng: &mut Rng, out: &mut Vec<Manifold>) {
    let tip = cfg.pick(0.5, 0.65);
    let (r, thin) = (r.max(tip), (0.74 * r).max(tip));
    let last = depth == 0 || l < 5.0 * tip;
    let q = p + d * (l * if last { 1.0 } else { 0.42 });
    out.push(chain(&[p, q], &[r, thin], cfg.seg(14)));
    if last {
        out.push(at(&sphere(1.25 * thin, cfg.seg(14)), q));
        return;
    }
    let (u, w) = { let m = facing(d); (m.0[0], m.0[1]) };
    let (s, c) = rng.uniform(0.0, PI).sin_cos();
    let side = u * c + w * s;
    for k in [-1.0, 1.0] {
        let mut e = (d + side * (k * rng.uniform(0.42, 0.62)) + UP * 0.2).unit();
        // no branch flatter than 45 degrees
        let flat = e[0].hypot(e[1]);
        if e[2] < flat {
            e = v(e[0], e[1], flat).unit();
        }
        sprout(cfg, q, e, 0.58 * l * rng.uniform(0.82, 1.0), thin, depth - 1, rng, out);
    }
}

/// Branching coral of the length l from p along d, forked three times; its tips are knobs.
pub fn branch_coral(cfg: &Cfg, p: V3, d: V3, l: f64, r: f64, rng: &mut Rng) -> Manifold {
    let mut out = Vec::new();
    sprout(cfg, p, d.unit(), l, r, 3, rng, &mut out);
    union(&out)
}

/// Points about 1.3 mm apart on a wall along a line through [[u, z], ...], `off` in front of it.
fn on_line(on: Face, pts: &[[f64; 2]], off: f64) -> Vec<V3> {
    let p = |a: [f64; 2]| {
        let (p, n) = on(a[0], a[1]);
        p + n * off
    };
    let mut out = vec![p(pts[0])];
    for w in pts.windows(2) {
        let n = ((p(w[1]) - p(w[0])).len() / 1.3).ceil().max(1.0) as usize;
        out.extend((1..=n).map(|i| i as f64 / n as f64).map(|t| p([w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t])));
    }
    out
}

/// Bead of radius r on a wall along [[u, z], ...], half sunk.
pub fn bead(cfg: &Cfg, on: Face, pts: &[[f64; 2]], r: f64) -> Manifold {
    chain(&on_line(on, pts, 0.15 * r), &[r], cfg.seg(12))
}

/// Branching coral that climbs a wall from (u, z[0]) up to z[1], lying on it.
pub fn climbing(cfg: &Cfg, on: Face, u: f64, z: [f64; 2], du: f64, r: f64, rng: &mut Rng) -> Manifold {
    let tip = cfg.pick(0.5, 0.65);
    let mut out = Vec::new();
    let mut todo = vec![([u, z[0]], 0.0, r, 3)];
    while let Some((a, lean, r, depth)) = todo.pop() {
        let left = z[1] - a[1];
        let h = if depth == 0 { left * rng.uniform(0.75, 1.0) } else { left * 0.38 };
        let b = [a[0] + du * lean * h, a[1] + h];
        let line = on_line(on, &[a, b], 0.2 * r);
        let thin = (0.76 * r).max(tip);
        let n = line.len() - 1;
        let rs: Vec<f64> = (0..=n).map(|i| r + (thin - r) * i as f64 / n as f64).collect();
        out.push(chain(&line, &rs, cfg.seg(12)));
        if depth == 0 {
            out.push(at(&sphere(1.3 * thin, cfg.seg(14)), line[n]));
        } else {
            let s = rng.uniform(0.3, 0.5);
            todo.extend([(b, lean - s, thin, depth - 1), (b, lean + s, thin, depth - 1)]);
        }
    }
    union(&out)
}

/// Sea fan that stands at p in the plane of `across` (level) and the vertical: w wide, h high, with veins. h should not be less
/// than w, so that its lower edges rise at 45 degrees.
pub fn fan_coral(cfg: &Cfg, p: V3, across: V3, w: f64, h: f64, rng: &mut Rng) -> Manifold {
    let a = across.with_z(0.0).unit();
    let t = cfg.pick(0.8, 1.1);
    let r = cfg.pick(0.55, 0.7);
    let n = 15;
    let mut rim: Vec<[f64; 2]> = linspace(-70.0, 70.0, n)
        .map(|d: f64| {
            let (s, c) = d.to_radians().sin_cos();
            let k = rng.uniform(0.92, 1.0);
            [k * 0.5 * w * s / 0.94, k * h * (0.25 + 0.75 * c)]
        })
        .collect();
    let q = |b: [f64; 2]| p + a * b[0] + UP * b[1];
    let mut out = vec![at(&lathe(cfg, &[[0.0, -0.4], [2.0, -0.4], [1.3, 0.7], [0.9, 2.0], [0.0, 2.0]], 0.0, 0.0, 0.0, 20), p)];
    for (i, b) in rim.iter().enumerate().step_by(2) {
        let bend = [0.42 * b[0] * 0.8, 0.5 * b[1]];
        out.push(chain(&[q([0.0, 0.08 * h]), q(bend), q(*b)], &[1.25 * r, 1.1 * r, r], cfg.seg(12)));
        if let Some(c) = rim.get(i + 2) {
            // cross veins
            for k in [0.55, 0.8] {
                out.push(chain(&[q(b.map(|x| k * x)), q(c.map(|x| k * x))], &[0.9 * r], cfg.seg(10)));
            }
        }
    }
    rim.push([0.0, 0.0]);
    let m = M3([a, UP, a.cross(UP)]);
    out.push(prism_on(&rim, -0.5 * t, 0.5 * t, m, p));
    union(&out)
}

/// Tube sponge: a chimney h high with an open mouth of radius r.
pub fn sponge(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let wall = cfg.pick(0.65, 0.9).min(0.6 * r);
    let i = r - wall;
    lathe(
        cfg,
        &[[0.0, -0.4], [0.8 * r, -0.4], [0.72 * r, 0.25 * h], [0.95 * r, 0.6 * h], [0.85 * r, 0.75 * h], [r, h - 0.3], [r - 0.3 * wall, h], [i, h], [0.8 * i, h - 1.2], [0.0, h - 1.2]],
        x,
        y,
        z,
        24,
    )
}

/// Three to five tube sponges in a group, the tallest h high.
pub fn sponges(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, n: usize, rng: &mut Rng) -> Manifold {
    let a0 = rng.uniform(0.0, 360.0);
    let mut out = vec![sponge(cfg, x, y, z, r, h)];
    for k in 1..n {
        let q = r * rng.uniform(0.75, 0.92);
        let [a, b] = polar(x, y, 0.82 * (r + q), a0 + 360.0 * k as f64 / (n - 1) as f64);
        out.push(sponge(cfg, a, b, z, q, h * rng.uniform(0.45, 0.8)));
    }
    union(&out)
}

/// How far the stones of a rubble wall stand out from a `Round` of radius about r, for the `swell` of `column`: courses 4.6 high,
/// each stone a little farther in or out than the next, joints 0.5 deep.
pub fn rubble(r: f64, seed: u64) -> impl Fn(f64, f64) -> f64 {
    let rise = 4.6;
    let long = 2.0 * PI * r / 13.0;
    move |a, z| {
        let row = (z / rise).floor();
        let n = 13.0 + row.rem_euclid(2.0);
        let u = a.rem_euclid(360.0) / 360.0 * n + 0.37 * row;
        let stone = u.floor().rem_euclid(n);
        let edge = |t: f64| t.min(1.0 - t);
        let d = (edge(u - u.floor()) * long).min(edge(z / rise - row) * rise);
        let own = ((12.9898 * row + 78.233 * stone + seed as f64).sin() * 43758.5).rem_euclid(1.0);
        let face = smoothstep(0.1, 0.9, d);
        face * (0.5 * own - 0.25) - 0.5 * (1.0 - face)
    }
}

/// Bed of sponge, 13 long along X with its bolster at -X, round (x, y) on z.
pub fn sponge_bed(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let pad = union(&[ball(cfg, x, y, z + 1.2, 6.4, [1.0, 0.78, 0.42], 40), ball(cfg, x - 3.4, y + 1.2, z + 3.7, 2.4, [0.8, 1.3, 0.7], 24)]);
    let holes: Vec<Manifold> = (0..cfg.choose(12, 6))
        .map(|i| {
            let (s, c) = (2.39996 * i as f64).sin_cos();
            let q = 1.25 * (i as f64 + 1.0).sqrt();
            ball(cfg, x + 1.6 + q * c * 0.8, y - 0.6 + q * s * 0.7, z + 3.9, 0.55, [1.0; 3], 12)
        })
        .collect();
    diff(&pad, &holes)
}

/// Sea anemone of radius r on the ground: a stout foot and a crown of tentacles that curl upward.
pub fn anemone(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, rng: &mut Rng) -> Manifold {
    let t = cfg.pick(0.5, 0.62);
    let h = 0.9 * r;
    let mut out = vec![
        lathe(cfg, &[[0.0, -0.4], [0.75 * r, -0.4], [0.52 * r, 0.35 * h], [0.62 * r, h], [0.0, h]], x, y, z, 28),
        ball(cfg, x, y, z + h, 0.42 * r, [1.0, 1.0, 0.7], 20),
    ];
    for (k, i) in [(0.55, 0), (0.28, 1)].into_iter().flat_map(|(k, ring)| (0..9 - 4 * ring).map(move |i| (k, i as f64 / (9 - 4 * ring) as f64))) {
        let a = 360.0 * i + 40.0 * k + rng.uniform(-8.0, 8.0);
        let p = |q: f64, up: f64| {
            let [px, py] = polar(x, y, q * r, a);
            v(px, py, z + h + up * r)
        };
        out.push(chain(&[p(k * 0.8, -0.1), p(k * 1.35, 0.35), p(k * 1.6, 0.75 + 0.3 * (1.0 - k))], &[1.25 * t, 1.1 * t, t], cfg.seg(10)));
    }
    union(&out)
}

/// Sea urchin of radius r on a surface at p with the normal n.
pub fn urchin(cfg: &Cfg, p: V3, n: V3, r: f64) -> Manifold {
    let t = cfg.pick(0.38, 0.52);
    let c = v(0.0, 0.0, 0.45 * r);
    let mut out = vec![at(&sphere(0.62 * r, cfg.seg(20)), c)];
    let k = cfg.choose(26, 16);
    for i in 0..k {
        let z = 1.0 - 1.25 * (i as f64 + 0.5) / k as f64;
        let (s, cs) = (2.39996 * i as f64).sin_cos();
        let q = (1.0 - z * z).sqrt();
        out.push(chain(&[c, c + v(q * cs, q * s, z) * r], &[1.3 * t, t], 8));
    }
    place(&union(&out), facing(n), p)
}

// ---------------------------------------------------------------- shells and small animals

/// Barnacle of radius r on a surface; its mouth is closed on FDM.
pub fn barnacle(cfg: &Cfg, p: V3, n: V3, r: f64) -> Manifold {
    let mut prof = vec![[0.0, -0.4], [r, -0.4], [r, 0.0], [0.62 * r, 0.8 * r]];
    prof.extend(if cfg.fdm { vec![[0.0, 0.8 * r]] } else { vec![[0.32 * r, 0.8 * r], [0.25 * r, 0.4 * r], [0.0, 0.4 * r]] });
    place(&lathe(cfg, &prof, 0.0, 0.0, 0.0, 18), facing(n), p)
}

/// n barnacles in a group round (u, z) on a wall.
pub fn barnacles(cfg: &Cfg, on: Face, u: f64, z: f64, du: f64, n: usize, rng: &mut Rng) -> Manifold {
    let k = cfg.pick(1.0, 1.25);
    let one = |i: usize, rng: &mut Rng| {
        let (s, c) = (2.39996 * i as f64).sin_cos();
        let q = 1.25 * k * (i as f64).sqrt();
        let (p, d) = on(u + du * q * c, z + q * s);
        barnacle(cfg, p, d, k * rng.uniform(0.7, 1.1))
    };
    union(&(0..n).map(|i| one(i, rng)).collect::<Vec<_>>())
}

/// Starfish of radius r on a surface, turned by `spin` degrees.
pub fn starfish(cfg: &Cfg, p: V3, n: V3, r: f64, spin: f64) -> Manifold {
    let s = cfg.seg(16);
    let core = sphere(0.36 * r, s);
    let arm = hull(&[core.clone(), sphere(cfg.pick(0.45, 0.6), s).translate(0.86 * r, 0.0, 0.0)]);
    let arms: Vec<Manifold> = (0..5).map(|k| arm.rotate(0.0, 0.0, spin + 72.0 * k as f64)).collect();
    place(&union(&arms).scale(1.0, 1.0, 0.8), facing(n), p)
}

/// Scallop shell of radius r lying on a surface, its hinge down (on a floor: to the front) and turned by `spin` degrees.
pub fn scallop(cfg: &Cfg, p: V3, n: V3, r: f64, spin: f64) -> Manifold {
    let s = cfg.seg(14);
    let hinge = v(0.0, -0.75 * r, 0.0);
    let ribs = linspace(-58.0, 58.0, 7).map(|a: f64| {
        let (sn, c) = a.to_radians().sin_cos();
        let l = r * (1.62 - 0.2 * (a / 58.0).powi(2));
        let mid = hinge + v(sn, c, 0.0) * (0.6 * l) + v(0.0, 0.0, 0.24 * r);
        chain(&[hinge, mid, hinge + v(sn, c, 0.0) * l], &[0.12 * r + 0.25, 0.15 * r + 0.25, 0.11 * r + 0.3], s)
    });
    let mut out: Vec<Manifold> = ribs.collect();
    out.push(ball(cfg, 0.0, 0.1 * r, 0.0, 0.8 * r, [1.0, 1.0, 0.32], 32));
    out.push(bx(-0.42 * r, 0.42 * r, -0.95 * r, -0.6 * r, -0.4, 0.16 * r + 0.3));
    place(&union(&out).rotate(0.0, 0.0, spin), facing(n), p)
}

/// Valve of a clam, r wide to either side: half a ribbed cushion with a flat side on z = 0 and its hinge at y = r.
fn valve(cfg: &Cfg, r: f64, h: f64) -> Manifold {
    let n = 9;
    let mut out = vec![ball(cfg, 0.0, 0.0, 0.0, r, [0.97, 0.97, h / r], 48)];
    for k in 0..n {
        let a = (-80.0 + 160.0 * k as f64 / (n - 1) as f64).to_radians();
        let line = linspace(0.0, 1.0, 9).map(|t| {
            let (st, ct) = (PI * t).sin_cos();
            // from the rim opposite the hinge over the back to the hinge
            v(r * a.sin() * 0.5 * (1.0 + ct).sqrt() * 1.3, -r * ct * (0.75 + 0.25 * a.cos()), h * st)
        });
        out.push(chain(&line.collect::<Vec<_>>(), &[(0.13 * r).max(cfg.pick(0.5, 0.65))], cfg.seg(12)));
    }
    &union(&out) ^ &bx(-2.0 * r, 2.0 * r, -2.0 * r, 2.0 * r, 0.0, 2.0 * h + 2.0)
}

/// Chest made of a giant clam, open, with pearls in it. It looks to -Y turned by `ang`; r: half its width.
pub fn clam_chest(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, ang: f64) -> Manifold {
    let h = 0.62 * r;
    let low = valve(cfg, r, h).mirror([0.0, 0.0, 1.0]).translate(0.0, 0.0, h);
    // cut flat, so that it stands
    let low = &low ^ &bx(-2.0 * r, 2.0 * r, -2.0 * r, 2.0 * r, 0.2 * h, 2.0 * h);
    let lid = valve(cfg, r, h).translate(0.0, -0.9 * r, 0.0).rotate(-52.0, 0.0, 0.0).translate(0.0, 0.9 * r, h - 0.3);
    let mut out = vec![low, lid, ball(cfg, 0.0, 0.62 * r, h, 0.42 * r, [1.3, 0.8, 0.8], 20)];
    let q = 0.24 * r;
    for [a, b, k] in [[0.0, -0.3, 1.3], [0.42, -0.12, 1.0], [-0.42, -0.15, 1.05], [0.25, -0.62, 0.9], [-0.28, -0.6, 0.9], [0.05, 0.15, 1.1]] {
        out.push(ball(cfg, a * r, b * r, h + 0.35 * q, k * q, [1.0; 3], 20));
    }
    union(&out).translate(0.0, 0.0, -0.2 * h - 0.2).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Oyster r wide to either side, lying on z; it looks to -Y turned by `ang`. An open one shows its pearl.
pub fn oyster(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, ang: f64, open: bool) -> Manifold {
    let h = 0.45 * r;
    let low = valve(cfg, r, h).mirror([0.0, 0.0, 1.0]).translate(0.0, 0.0, h);
    // cut flat, so that it lies still
    let mut out = vec![&low ^ &bx(-2.0 * r, 2.0 * r, -2.0 * r, 2.0 * r, 0.3 * h, 2.0 * h)];
    let lid = valve(cfg, 0.96 * r, h);
    if open {
        out.push(lid.translate(0.0, -0.9 * r, 0.0).rotate(-52.0, 0.0, 0.0).translate(0.0, 0.9 * r, h - 0.2));
        out.push(ball(cfg, 0.0, 0.6 * r, h, 0.42 * r, [1.3, 0.8, 0.8], 16));
        out.push(ball(cfg, 0.0, -0.15 * r, h + 0.12 * r, (0.3 * r).max(cfg.pick(0.5, 0.65)), [1.0; 3], 20));
    } else {
        out.push(lid.translate(0.0, 0.0, h - 0.1));
    }
    union(&out).translate(0.0, 0.0, -0.3 * h - 0.15).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Eel of radius r along the points, from the tip of its tail to its open mouth.
pub fn eel(cfg: &Cfg, pts: &[V3], r: f64) -> Manifold {
    let s = cfg.seg(18);
    let n = pts.len() - 1;
    let tip = cfg.pick(0.45, 0.6);
    let rs: Vec<f64> = (0..=n).map(|i| (r * (0.35 + 1.3 * i as f64 / n as f64).min(1.0)).max(tip)).collect();
    let end = pts[n];
    let d = (end - pts[n - 1]).unit();
    let m = facing(d);
    let (side, up) = (m.0[0], m.0[1]);
    let mut out = vec![chain(pts, &rs, s), at(&sphere(1.15 * r, s), end)];
    // jaws
    for (k, l) in [(0.55, 1.9), (-0.6, 1.6)] {
        out.push(chain(&[end + up * (0.3 * k * r), end + (d * l + up * k) * r], &[0.8 * r, (0.42 * r).max(tip)], s));
    }
    for k in [-1.0, 1.0] {
        out.push(at(&sphere((0.28 * r).max(cfg.pick(0.35, 0.5)), 12), end + side * (0.85 * k * r) + (up * 0.6 + d * 0.5) * r));
    }
    union(&out)
}

/// Conch of the length l, its point toward -X and its mouth toward +X and up; the origin is its middle.
pub fn conch(cfg: &Cfg, l: f64) -> Manifold {
    let s = cfg.seg(24);
    let mut out = Vec::new();
    // whorls grow toward the mouth
    let (mut x, mut r) = (-0.5 * l + 0.05 * l, 0.05 * l);
    while x < 0.2 * l {
        out.push(at(&sphere(r.max(cfg.pick(0.45, 0.6)), s).scale(0.72, 1.0, 1.0), v(x, 0.0, 0.0)));
        x += 0.95 * r;
        r *= 1.24;
    }
    out.push(chain(&[v(-0.42 * l, 0.0, 0.0), v(0.05 * l, 0.0, 0.0), v(0.44 * l, 0.0, -0.05 * l)], &[0.04 * l + 0.2, 0.15 * l, 0.07 * l + 0.2], s));
    // flaring lip
    out.push(ball(cfg, 0.2 * l, 0.0, 0.12 * l, 0.2 * l, [1.15, 0.85, 0.8], 24));
    let hollow = ball(cfg, 0.24 * l, 0.0, 0.27 * l, 0.13 * l, [1.3, 0.8, 0.9], 20);
    diff(&union(&out), &[hollow])
}

/// Pearl lamp on a coral bracket that grows out of a wall at p with the normal n. It reaches 4.4 mm forward and 7 mm up.
pub fn pearl_lamp(cfg: &Cfg, p: V3, n: V3) -> Manifold {
    let n = n.with_z(0.0).unit();
    let r = cfg.pick(0.65, 0.8);
    let c = p + n * 2.7 + UP * 3.0;
    let cup = lathe(cfg, &[[0.0, -1.3], [r, -1.3], [1.6, 0.0], [1.6, 0.5], [0.0, 0.5]], c[0], c[1], c[2], 24);
    union(&[
        chain(&[p - n * 0.5, p + n * 1.5 + UP * 0.8, p + n * 2.7 + UP * 2.2], &[1.3 * r, 1.1 * r, r], cfg.seg(14)),
        cup,
        at(&sphere(1.65, cfg.seg(28)), c + UP * 1.6),
    ])
}

/// Net in the plane y between two posts, with a head rope and a foot rope of driftwood; the posts stand at the ends of `x`.
pub fn net_panel(cfg: &Cfg, x: [f64; 2], y: f64, z: [f64; 2], foot: f64) -> Manifold {
    let s = cfg.seg(20);
    let r = cfg.pick(0.5, 0.65);
    let mut out = Vec::new();
    for q in x {
        out.push(chain(&[v(q, y, foot), v(q + 0.25, y, 0.5 * z[1]), v(q, y, z[1] + 1.6)], &[1.4, 1.25, 1.1], s));
        out.push(at(&sphere(1.5, s), v(q, y, z[1] + 2.0)));
    }
    for q in z {
        out.push(chain(&[v(x[0] - 0.8, y, q), v(0.5 * (x[0] + x[1]), y, q + 0.25), v(x[1] + 0.8, y, q)], &[1.0], s));
    }
    // two sets of strands at 50 degrees
    let (sn, c) = 50f64.to_radians().sin_cos();
    let (mx, mz) = (0.5 * (x[0] + x[1]), 0.5 * (z[0] + z[1]));
    let half = (x[1] - x[0]) + (z[1] - z[0]);
    let n = (half / 4.0).ceil() as i32;
    let mut strands = Vec::new();
    for k in -n..=n {
        for d in [v(c, 0.0, sn), v(-c, 0.0, sn)] {
            let m = v(mx + 4.0 * f64::from(k), y, mz);
            strands.push(chain(&[m - d * half, m + d * half], &[r], 12));
        }
    }
    out.push(&union(&strands) ^ &bx(x[0], x[1], y - 2.0, y + 2.0, z[0], z[1]));
    union(&out)
}

/// Trident from its butt a to the point of its middle tine b; `side`: direction in which the three tines lie side by side.
pub fn trident(cfg: &Cfg, a: V3, b: V3, side: V3) -> Manifold {
    let d = (b - a).unit();
    let side = (side - d * side.dot(d)).unit();
    let s = cfg.seg(14);
    let (r, tip) = (cfg.pick(0.8, 1.0), cfg.pick(0.5, 0.65));
    let c = b - d * 7.6;
    let mut out = vec![
        chain(&[a, c], &[r], s),
        at(&sphere(1.35 * r, s), a),
        at(&sphere(1.6 * r, s), c),
        chain(&[c, b - d * 1.6, b], &[r, r, tip], s),
    ];
    for k in [-1.0, 1.0] {
        let e = side * (2.3 * k);
        let end = c + e + d * 6.6;
        out.push(chain(&[c, c + e * 0.75 + d * 1.5, c + e + d * 3.0, end - d * 1.5, end], &[r, r, 0.95 * r, 0.9 * r, tip], s));
    }
    union(&out)
}

/// Chimney of a hot vent with the outline of `body` up to z1: flutes that wind upward, a crust of lumps, and a mouth
/// `bore` = [radius, depth] with knobs round it.
pub fn vent(cfg: &Cfg, body: &Round, z1: f64, bore: [f64; 2], seed: u64, rng: &mut Rng) -> Manifold {
    let lumps = Noise3::new(4.2, seed);
    let swell = |a: f64, z: f64| {
        let [x, y] = polar(0.0, 0.0, body.r(z), a);
        0.4 * (6.0 * (a + 2.5 * z)).to_radians().cos() + 0.9 * lumps.at(v(x, y, 0.6 * z)).clamp(-0.7, 0.7)
    };
    let mut out = vec![column(cfg, body, 1.0, z1, swell, 0.4, seed + 1)];
    let r = body.r(z1);
    let n = (1.9 * r).round() as usize;
    for k in 0..n {
        let a = 360.0 * k as f64 / n as f64;
        let q = rng.uniform(1.0, 1.45);
        let [x, y] = polar(body.x, body.y, r - 0.5, a);
        out.push(ball(cfg, x, y, z1 - 0.2, q, [1.0, 1.0, rng.uniform(0.9, 1.3)], 16));
        if k % 2 == 0 {
            // crust that ran down
            let drop = rng.uniform(3.0, 7.0);
            let line = linspace(0.0, 1.0, 5).map(|t| {
                let (p, n) = body.on(a + 4.0 * (3.0 * t).sin(), z1 - drop * t);
                p + n * 0.3
            });
            out.push(chain(&line.collect::<Vec<_>>(), &[1.1, 1.05, 0.95, 0.85, 1.0], cfg.seg(12)));
        }
    }
    let mouth = cylinder(bore[1] + 6.0, bore[0], bore[0], cfg.seg(40)).translate(body.x, body.y, z1 - bore[1]);
    diff(&union(&out), &[mouth])
}

/// Shelf for a swimmer to rest on: a disc of radius r round p on a cone that rises at 45 degrees; the wall takes its rear half.
pub fn perch(cfg: &Cfg, p: V3, r: f64) -> Manifold {
    lathe(cfg, &[[0.0, -r - 0.8], [0.3, -r - 0.8], [r, -1.1], [r, -0.3], [r - 0.3, 0.0], [0.0, 0.0]], p[0], p[1], p[2], 48)
}

// ---------------------------------------------------------------- openings in round walls

/// Door in a `Round` at the front: [frame of coral, cutter]. w wide on the inner face of a wall 3 mm thick and h high from z,
/// pointed. The cut widens outward, so that its jambs meet the round wall squarely.
pub fn door(cfg: &Cfg, body: &Round, w: f64, h: f64, z: f64) -> [Manifold; 2] {
    let r = body.r(z + 0.8 * h);
    let du = (1.0 / r).to_degrees();
    let r1 = cfg.pick(1.15, 1.3);
    let near = r - 3.0;
    // the frame follows the edge of the cut on the outer face
    let edge = |p: &[f64; 2]| {
        let q = 2.0 * p[0] / w;
        [(p[0] * r / near + 0.65 * r1 * q) * du, p[1] + 0.7 * r1 * (1.0 - q.abs())]
    };
    let mut line: Vec<[f64; 2]> = lancet(w, h, z, 9)[1..].iter().map(edge).collect();
    line.push(edge(&[-0.5 * w, z]));
    let frame = bead(cfg, &|a, z| body.on(a, z), &line, r1);
    let slice = |d: f64| {
        let pts: Vec<[f64; 2]> = lancet(w, h, z, 9).iter().map(|p| [p[0] * d / near, p[1]]).collect();
        prism_on(&pts, 0.0, 0.01, M3([v(1.0, 0.0, 0.0), UP, v(0.0, -1.0, 0.0)]), v(body.x, body.y - d, 0.0))
    };
    [frame, hull(&[slice(0.3 * r), slice(1.45 * r)])]
}

/// Swimmers' opening in a `Round` at an angle, r wide to either side of the height z: [ring of coral with a ledge below, cutter].
pub fn porthole(cfg: &Cfg, body: &Round, ang: f64, z: f64, r: f64) -> [Manifold; 2] {
    let wall = body.r(z);
    let du = (1.0 / wall).to_degrees();
    let r1 = cfg.pick(0.85, 1.0);
    let ring: Vec<[f64; 2]> = linspace(0.0, 2.0 * PI, 25).map(|t| [ang + (r + 0.6 * r1) * t.cos() * du, z + (r + 0.6 * r1) * t.sin()]).collect();
    let on = |a: f64, z: f64| body.on(a, z);
    let ledge = perch(cfg, body.on(ang, z - r - 0.5).0.with_z(z - r - 0.5), 2.5);
    let far = 1.5 * wall;
    let cut = cylinder(far, 0.05, r * far / wall, cfg.seg(40)).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, z);
    [union(&[bead(cfg, &on, &ring, r1), ledge]), cut.rotate(0.0, 0.0, ang).translate(body.x, body.y, 0.0)]
}

// ---------------------------------------------------------------- the reef wall

/// Top of the wall and of the ledge behind it.
pub const WALL_TOP: f64 = 28.0;
pub const LEDGE: f64 = 12.0;
/// Rear edge of the ledge.
pub const REAR: f64 = 12.0;
/// Inner face of the wall over the ledge.
const INNER: f64 = -4.0;
/// Middle of the joint in the ledge.
const JOINT_Y: f64 = 4.0;
/// Joint: depth, width of the bar, radius and distance of the round end.
const JOINT: [f64; 4] = [3.0, 2.4, 2.0, 3.6];

/// Stretch of the living reef along X, with its outer face to -Y; the middle of its square lies on y = 0. All stretches have the
/// same section at their ends.
pub struct Reef {
    pub x0: f64,
    pub x1: f64,
    lumps: Noise3,
    brain: Noise3,
}

impl Reef {
    pub fn new(cfg: &Cfg, x0: f64, x1: f64, seed: u64) -> Reef {
        Reef { x0, x1, lumps: Noise3::new(7.0, seed), brain: Noise3::new(cfg.pick(2.6, 3.4), seed + 1) }
    }

    /// Relief outward at a point of a face: lumps and valleys that fade toward the ends.
    fn relief(&self, x: f64, y: f64, z: f64, amp: f64) -> f64 {
        let end = smoothstep(0.0, 2.5, (x - self.x0).min(self.x1 - x));
        let p = v(x, y, z);
        end * (amp * self.lumps.at(p).clamp(-0.8, 0.8) - 0.4 * valleys(&self.brain, p))
    }

    /// How far the outer face lies in front of y = 0.
    fn front(&self, x: f64, z: f64) -> f64 {
        9.4 - 1.4 * (z - GROUND) / (WALL_TOP - GROUND) + self.relief(x, 0.0, z, 1.4)
    }

    /// Point and outward normal of the outer face, x along the wall.
    pub fn on(&self, x: f64, z: f64) -> (V3, V3) {
        let g = |f: &dyn Fn(f64) -> f64| (f(0.8) - f(-0.8)) / 1.6;
        let (sx, sz) = (g(&|d| self.front(x + d, z)), g(&|d| self.front(x, z + d)));
        (v(x, -self.front(x, z), z), v(-sx, -1.0, -sz).unit())
    }

    /// The wall and the ledge behind it, with firing ports at the places `ports`.
    pub fn solid(&self, cfg: &Cfg, ports: &[f64]) -> Manifold {
        let step = cfg.vox(0.36);
        let grid = |a: f64, b: f64| linspace(a, b, ((b - a) / step).ceil() as usize + 1).collect::<Vec<f64>>();
        let (x, y) = (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0));
        let low = GROUND - 0.4;
        let front = relief_slab(&grid(self.x0, self.x1), &grid(low, WALL_TOP), 5.6, |a, z| self.front(a, z));
        let back = relief_slab(&grid(-self.x1, -self.x0), &grid(LEDGE - 0.5, WALL_TOP), -6.0, |a, z| INNER + self.relief(-a, 20.0, z, 0.8));
        let rear = relief_slab(&grid(-self.x1, -self.x0), &grid(low, LEDGE), 8.0, |a, z| REAR - 0.8 + self.relief(-a, 40.0, z, 1.0));
        let from_front = M3([x, UP, -y]);
        let from_rear = M3([-x, UP, y]);
        let mass = union(&[
            place(&front, from_front, V3::splat(0.0)),
            place(&back, from_rear, V3::splat(0.0)),
            place(&rear, from_rear, V3::splat(0.0)),
            bx(self.x0, self.x1, -6.0, 8.5, low, LEDGE),
        ]);
        let cut = |&x: &f64| cylinder(12.0, 1.7, 4.2, cfg.seg(32)).rotate(-90.0, 0.0, 0.0).translate(x, -12.5, PORT);
        diff(&mass, &ports.iter().map(cut).collect::<Vec<_>>())
    }

    /// Rings of coral round the firing ports, outside.
    pub fn port_rings(&self, cfg: &Cfg, ports: &[f64]) -> Manifold {
        let r1 = cfg.pick(0.8, 0.95);
        let ring = |&x: &f64| {
            let r = 2.35 + 0.6 * r1;
            let pts: Vec<[f64; 2]> = linspace(0.0, 2.0 * PI, 21).map(|t| [x + r * t.cos(), PORT + r * t.sin()]).collect();
            bead(cfg, &|x, z| self.on(x, z), &pts, r1)
        };
        union(&ports.iter().map(ring).collect::<Vec<_>>())
    }

    /// Crest: heads of brain coral with urchins and fire coral between them.
    pub fn crest(&self, cfg: &Cfg, rng: &mut Rng) -> Manifold {
        let n = ((self.x1 - self.x0 - 6.4) / 4.6).round().max(1.0) as usize;
        let mut out = Vec::new();
        for i in 0..=n {
            let x = self.x0 + 3.2 + (self.x1 - self.x0 - 6.4) * i as f64 / n as f64;
            let y = -6.2 + rng.uniform(-0.3, 0.3);
            let top = v(x, y, WALL_TOP);
            match i % 3 {
                0 => out.push(brain_ball(cfg, top - UP * 0.5, rng.uniform(2.1, 2.6), 90 + i as u64)),
                1 => out.push(urchin(cfg, top - UP * 0.2, UP, rng.uniform(2.3, 2.7))),
                _ => out.extend([-1.1, 0.0, 1.1].map(|d| branch_coral(cfg, top + v(d, 0.0, -0.4), v(0.35 * d, 0.0, 1.0), rng.uniform(4.6, 6.0), 0.95, rng))),
            }
        }
        union(&out)
    }

    /// Foot of rocks along the outer face with sea grass between them, kept off the stretch `free`.
    pub fn foot(&self, cfg: &Cfg, free: [f64; 2], rng: &mut Rng) -> Manifold {
        let mut out = Vec::new();
        let mut x = self.x0 + 1.9;
        let mut i = 0;
        while x < self.x1 - 1.7 {
            if x < free[0] || x > free[1] {
                let y = -self.front(x, 3.0);
                if i % 3 == 2 {
                    out.push(sea_grass(cfg, x, y - 0.9, GROUND, rng.uniform(5.0, 7.5), 5, rng));
                } else {
                    let r = rng.uniform(1.5, 1.9);
                    out.push(ball(cfg, x, y + 0.1, GROUND + 0.3, r, [1.0, 0.95, rng.uniform(0.9, 1.5)], 14));
                }
            }
            x += rng.uniform(2.2, 2.9);
            i += 1;
        }
        union(&out)
    }
}

/// Height of the firing ports.
pub const PORT: f64 = LEDGE + 8.0;

/// Cutter for the joint at the end x of a `Reef` that runs along X; `ang` 0 for an end that looks to +X, 180 for -X.
pub fn joint(cfg: &Cfg, x: f64, ang: f64) -> Manifold {
    let [depth, bar, r, reach] = JOINT;
    dogbone_socket(cfg, [x, JOINT_Y, ang], LEDGE, depth, bar, r, reach)
}

/// Clip for the joint between two pieces that meet at x.
pub fn clip(cfg: &Cfg, x: f64) -> Manifold {
    let [depth, bar, r, reach] = JOINT;
    dogbone_clip(cfg, x, JOINT_Y, LEDGE - depth + 0.01, 0.0, depth, bar, r, reach)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::{bounds, cyl_y};

    fn cfgs() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { draft: true, fdm, ..Cfg::default() })
    }

    fn bodies(m: &Manifold) -> usize {
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// Each part is one closed body within the box its description gives.
    #[test]
    fn parts_are_one_body() {
        for cfg in &cfgs() {
            let rng = &mut Rng::new(1561);
            let o = V3::splat(0.0);
            let front = v(0.0, -1.0, 0.0);
            let parts = [
                ("seabed", seabed(cfg, [25.2, 12.5], &[[0.0, 0.0, 8.0]], 1), [-25.21, -12.51, 0.0], [25.21, 12.51, 2.4]),
                ("grass", sea_grass(cfg, 0.0, 0.0, 0.0, 7.0, 6, rng), [-3.2, -3.2, -1.2], [3.2, 3.2, 7.1]),
                ("kelp", kelp(cfg, &[o, v(1.0, 0.0, 6.0), v(-0.5, 0.0, 12.0)], front, 4.0), [-4.5, -2.0, -1.7], [5.0, 2.0, 15.5]),
                ("bubbles", bubbles(cfg, o, 12.0, 1.2, rng), [-2.0, -2.0, -1.4], [2.0, 2.0, 14.5]),
                ("brain", brain_ball(cfg, o, 3.0, 5), [-3.01, -3.01, -3.0], [3.01, 3.01, 3.0]),
                ("branch", branch_coral(cfg, o, UP, 10.0, 1.2, rng), [-7.0, -7.0, -1.3], [7.0, 7.0, 11.0]),
                ("fan", fan_coral(cfg, o, v(1.0, 0.0, 0.0), 10.0, 11.0, rng), [-5.8, -2.1, -0.5], [5.8, 2.1, 11.8]),
                ("sponges", sponges(cfg, 0.0, 0.0, 0.0, 1.8, 7.0, 4, rng), [-5.0, -5.0, -0.5], [5.0, 5.0, 7.01]),
                ("rubble", column(cfg, &Round { x: 0.0, y: 0.0, prof: vec![[1.0, 18.0], [20.0, 19.0]] }, 1.0, 20.0, rubble(18.5, 7), 0.0, 1), [-19.3, -19.3, 1.0], [19.3, 19.3, 20.0]),
                ("sponge bed", sponge_bed(cfg, 0.0, 0.0, 0.0), [-6.41, -5.0, -1.5], [6.41, 5.0, 5.4]),
                ("anemone", anemone(cfg, 0.0, 0.0, 0.0, 2.6, rng), [-3.2, -3.2, -0.5], [3.2, 3.2, 5.6]),
                ("urchin", urchin(cfg, o, front, 2.4), [-3.0, -4.2, -3.0], [3.0, 0.7, 3.0]),
                ("starfish", starfish(cfg, o, UP, 2.6, 10.0), [-2.9, -2.9, -1.0], [2.9, 2.9, 1.0]),
                ("scallop", scallop(cfg, o, UP, 2.5, 0.0), [-3.7, -3.2, -1.0], [3.7, 3.2, 1.8]),
                ("clam", clam_chest(cfg, 0.0, 0.0, 0.0, 4.0, 0.0), [-5.2, -5.2, -0.4], [5.2, 8.5, 9.0]),
                ("oyster", oyster(cfg, 0.0, 0.0, 0.0, 2.0, 0.0, false), [-2.7, -2.7, -0.4], [2.7, 2.7, 2.4]),
                ("open oyster", oyster(cfg, 0.0, 0.0, 0.0, 2.0, 0.0, true), [-2.7, -2.7, -0.4], [2.7, 4.4, 4.8]),
                ("trident", trident(cfg, o, v(0.0, 0.0, 30.0), v(1.0, 0.0, 0.0)), [-3.5, -1.7, -1.5], [3.5, 1.7, 30.7]),
                ("vent", vent(cfg, &Round { x: 0.0, y: 0.0, prof: vec![[1.0, 7.0], [20.0, 4.0]] }, 20.0, [1.8, 6.0], 3, rng), [-8.2, -8.2, 0.99], [8.2, 8.2, 21.8]),
                ("eel", eel(cfg, &[o, v(1.5, 0.0, 4.0), v(-1.0, 0.0, 8.0), v(0.0, -2.0, 12.0)], 1.0), [-2.6, -5.0, -0.7], [2.9, 1.7, 14.8]),
                ("net", net_panel(cfg, [-7.0, 7.0], 0.0, [6.0, 28.0], 0.0), [-9.0, -1.6, -1.5], [9.0, 1.6, 31.6]),
                ("squarish", squarish_column(cfg, [0.0, 0.0], [20.0, 12.0], 5.0, [1.0, 12.0], 1.0, 4), [-20.01, -12.01, 0.99], [20.01, 12.01, 12.01]),
                ("conch", conch(cfg, 9.0), [-4.8, -2.5, -2.5], [5.0, 2.5, 3.2]),
                ("lamp", pearl_lamp(cfg, o, front), [-1.8, -4.5, -1.2], [1.8, 1.6, 6.3]),
            ];
            for (name, m, low, high) in parts {
                m.status().unwrap();
                assert_eq!(bodies(&m), 1, "{name}, fdm {}: loose parts", cfg.fdm);
                let b = bounds(&m);
                assert!((0..3).all(|i| b[i] > low[i] - 0.02 && b[i + 3] < high[i] + 0.02), "{name}, fdm {}: {b:?}", cfg.fdm);
            }
        }
    }

    /// A round house of coral stays whole, and door and porthole go through its wall.
    #[test]
    fn openings_go_through() {
        for cfg in &cfgs() {
            let rng = &mut Rng::new(1563);
            let body = Round { x: 0.0, y: 3.0, prof: vec![[1.0, 18.0], [14.0, 20.0], [38.0, 17.0]] };
            let [frame, door] = door(cfg, &body, 12.0, 30.5, 3.0);
            let [ring, hole] = porthole(cfg, &body, 90.0, 20.0, 3.5);
            let on = |a: f64, z: f64| body.on(a, z);
            let mass = union(&[
                brain_column(cfg, &body, 1.0, 38.0, 0.5, 2),
                frame,
                ring,
                climbing(cfg, &on, 45.0, [3.0, 30.0], 3.0, 1.2, rng),
                barnacles(cfg, &on, 150.0, 10.0, 3.0, 6, rng),
            ]);
            let m = diff(&mass, &[body.solid(cfg, -2.9, 3.0, 40.0), door, hole]);
            assert_eq!(bodies(&m), 1, "fdm {}", cfg.fdm);
            let probe = cyl_y(0.0, 20.0, 5.6, -30.0, 0.0, 24);
            assert!((&m ^ &probe).is_empty(), "door, fdm {}", cfg.fdm);
            let probe = cyl_y(0.0, 20.0, 2.6, -30.0, 0.0, 24).rotate(0.0, 0.0, 90.0).translate(0.0, 3.0, 0.0);
            assert!((&m ^ &probe).is_empty(), "porthole, fdm {}", cfg.fdm);
        }
    }

    /// Two stretches of wall have the same section where they meet, and the clip fits.
    #[test]
    fn walls_join() {
        for cfg in &cfgs() {
            let rng = &mut Rng::new(1575);
            let (a, b) = (Reef::new(cfg, -25.2, -0.2, 1), Reef::new(cfg, 0.2, 25.2, 9));
            for i in 0..12 {
                let z = 3.0 + 2.0 * f64::from(i);
                assert!((a.front(-0.2, z) - b.front(0.2, z)).abs() < 1e-9);
            }
            let ports = [-12.7];
            let m = union(&[a.solid(cfg, &ports), a.port_rings(cfg, &ports), a.crest(cfg, rng), a.foot(cfg, [0.0, 0.0], rng)]);
            let m = &m - &joint(cfg, -0.2, 0.0);
            assert_eq!(bodies(&m), 1, "fdm {}", cfg.fdm);
            assert!((&m ^ &cyl_y(-12.7, PORT, 1.6, -20.0, 0.0, 24)).is_empty(), "port, fdm {}", cfg.fdm);
            assert!((&m ^ &clip(cfg, 0.0)).is_empty());
            let y = bounds(&m);
            assert!(y[1] > -12.5 && y[4] < 12.5, "{y:?}");
        }
    }
}
