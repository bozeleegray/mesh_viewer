//! Snow lying on a finished solid and icicles under its eaves (`detailkit/snow.py`). `snow_pass` finds the top surface as a
//! height map, shapes the snow by the distance to the edge of each patch and by noise, and joins it to the solid.
use crate::geom::{V3, v};
use crate::kits::edt::edt;
use crate::kits::village::{cone, solid, sphere, union};
use crate::mesh::largest;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::Field;
use crate::{Cfg, Manifold};

/// The highest surface over each node of a grid of pitch h, and the upward part of its normal there.
struct TopMap {
    x0: f64,
    y0: f64,
    nx: usize,
    ny: usize,
    /// Minus infinity where there is no surface.
    z: Vec<f64>,
    nz: Vec<f64>,
}

/// Random points on every face, as many as its area asks for, and the corners of the faces, sorted into the cells.
fn top_map(m: &Manifold, h: f64) -> TopMap {
    let density = 0.15;
    let (props, np, tris) = m.to_mesh_f32();
    let at = |i: u32| {
        let i = i as usize * np;
        v(props[i] as f64, props[i + 1] as f64, props[i + 2] as f64)
    };
    let faces: Vec<([V3; 3], f64, usize)> = tris
        .chunks_exact(3)
        .map(|t| {
            let p = [at(t[0]), at(t[1]), at(t[2])];
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            let l = n.len();
            (p, if l > 0.0 { n[2] / l } else { 0.0 }, ((l / 2.0 / (density * h * h)).ceil() as usize).max(1))
        })
        .collect();
    let mut rng = Rng::new(0);
    let n: usize = faces.iter().map(|f| f.2).sum();
    let us: Vec<f64> = (0..n).map(|_| rng.unit()).collect();
    let vs: Vec<f64> = (0..n).map(|_| rng.unit()).collect();
    let mut pts: Vec<(V3, f64)> = Vec::with_capacity(n + 3 * faces.len());
    for &(p, nz, k) in &faces {
        for _ in 0..k {
            let (mut a, mut b) = (us[pts.len()], vs[pts.len()]);
            if a + b > 1.0 {
                (a, b) = (1.0 - a, 1.0 - b);
            }
            pts.push((p[0] + (p[1] - p[0]) * a + (p[2] - p[0]) * b, nz));
        }
    }
    pts.extend(faces.iter().flat_map(|&(p, nz, _)| p.map(|q| (q, nz))));
    let lo = pts.iter().fold(V3::splat(f64::INFINITY), |a, p| a.min(p.0));
    let hi = pts.iter().fold(V3::splat(f64::NEG_INFINITY), |a, p| a.max(p.0));
    let (x0, y0) = (lo[0] - 2.0 * h, lo[1] - 2.0 * h);
    let nx = ((hi[0] - x0) / h).ceil() as usize + 3;
    let ny = ((hi[1] - y0) / h).ceil() as usize + 3;
    let cell = |p: V3| ((p[0] - x0) / h + 0.5).floor() as usize * ny + ((p[1] - y0) / h + 0.5).floor() as usize;
    let mut z = vec![f64::NEG_INFINITY; nx * ny];
    for (p, _) in &pts {
        let i = cell(*p);
        z[i] = z[i].max(p[2]);
    }
    let mut nz = vec![0.0; nx * ny];
    for (p, n) in &pts {
        let i = cell(*p);
        if p[2] >= z[i] - 1e-6 {
            nz[i] = *n;
        }
    }
    TopMap { x0, y0, nx, ny, z, nz }
}

/// f over the values of each window of 2 r + 1 cells along x, then along y; cells outside the grid count as `out`, if given.
fn window(a: &[f64], [nx, ny]: [usize; 2], r: usize, f: fn(f64, f64) -> f64, out: Option<f64>) -> Vec<f64> {
    let line = |src: &[f64], start: usize, stride: usize, n: usize, k: usize| {
        let (i0, i1) = (k.saturating_sub(r), (k + r).min(n - 1));
        let first = if k < r || k + r >= n { out } else { None };
        (i0..=i1).map(|i| src[start + i * stride]).chain(first).reduce(f).unwrap()
    };
    let b: Vec<f64> = (0..nx * ny).map(|i| line(a, i % ny, ny, nx, i / ny)).collect();
    (0..nx * ny).map(|i| line(&b, i - i % ny, 1, ny, i % ny)).collect()
}

/// Clears the patches of fewer than `least` cells that touch along edges.
fn drop_small(up: &mut [bool], [nx, ny]: [usize; 2], least: f64) {
    let mut seen = vec![false; up.len()];
    for start in 0..up.len() {
        if !up[start] || seen[start] {
            continue;
        }
        seen[start] = true;
        let mut patch = vec![start];
        let mut k = 0;
        while k < patch.len() {
            let (i, j) = (patch[k] / ny, patch[k] % ny);
            k += 1;
            let near = [(i > 0, -(ny as i64)), (i + 1 < nx, ny as i64), (j > 0, -1), (j + 1 < ny, 1)];
            for q in near.into_iter().filter(|n| n.0).map(|n| ((i * ny + j) as i64 + n.1) as usize) {
                if up[q] && !seen[q] {
                    seen[q] = true;
                    patch.push(q);
                }
            }
        }
        if (patch.len() as f64) < least {
            patch.iter().for_each(|&q| up[q] = false);
        }
    }
}

/// `m` with snow on every surface that faces up and is less steep than 50 degrees: rounded drifts on roofs, caps on ledges.
pub fn snow_pass(cfg: &Cfg, m: &Manifold, rng: &mut Rng) -> Manifold {
    let (max_slope, drift, min_patch, smooth, bridge) = (50.0_f64, 0.35, 4.0, 1.2, 4.5);
    let depth = cfg.pick(1.4, 1.6);
    let h = cfg.vox(0.3);
    let TopMap { x0, y0, nx, ny, z: zt, nz } = top_map(m, h);
    let (dim, len) = ([nx, ny], nx * ny);
    let slope = max_slope.to_radians();
    let fin: Vec<bool> = zt.iter().map(|z| z.is_finite()).collect();
    let z: Vec<f64> = zt.iter().map(|&z| if z.is_finite() { z } else { -1e3 }).collect();
    // steps under about 1 mm (shingle butts) are buried
    let lim = 1.5 * h * slope.tan() + 1.0;
    let step = |a: usize, b: usize| (z[a] - z[b]).abs() > lim;
    let level = |i: usize| {
        let (x, y) = (i / ny, i % ny);
        let edge =
            x > 0 && step(i, i - ny) || x + 1 < nx && step(i, i + ny) || y > 0 && step(i, i - 1) || y + 1 < ny && step(i, i + 1);
        fin[i] && nz[i] >= slope.cos() && !edge
    };
    let up: Vec<f64> = (0..len).map(|i| if level(i) { 1.0 } else { 0.0 }).collect();
    // Close gaps narrower than `bridge` (steep shingle butts, joints, the flanks of a ridge roll) so the snow is not cut into
    // strips with thin edges; cells without any surface stay open.
    let r = 3.max((bridge / h).round_ties_even() as usize | 1) / 2;
    let closed = window(&window(&up, dim, r, f64::max, Some(0.0)), dim, r, f64::min, Some(0.0));
    let mut up: Vec<bool> = (0..len).map(|i| closed[i] > 0.5 && fin[i]).collect();
    drop_small(&mut up, dim, min_patch / (h * h));
    if !up.contains(&true) {
        return m.clone();
    }
    // Blunt rounded edge: the layer starts at nearly the smallest feature at the edge of a patch and rises on a quarter
    // circle to the full depth.
    let e0 = cfg.min_feature() * 0.9;
    let noise = Noise2::new(6.0, rng.integers(0, 1 << 30) as u64);
    let far = edt(&up, [nx, ny, 1]);
    let thick: Vec<f64> = (0..len)
        .map(|i| {
            let q = (far[i] * h / depth).clamp(0.0, 1.0);
            let s = e0 + (depth - e0) * (1.0 - (1.0 - q).powi(2)).sqrt();
            let (x, y) = (x0 + h * (i / ny) as f64, y0 + h * (i % ny) as f64);
            if up[i] { s * (1.0 + drift * noise.at(x, y)) } else { 0.0 }
        })
        .collect();
    let sink = (1.3 * h * slope.tan()).max(0.4);
    // The top of the snow rides on the height map widened and blurred inside each patch, not on every shingle; its sunk
    // bottom reaches below every step near it.
    let where_up = |a: &[f64], other: f64| -> Vec<f64> { (0..len).map(|i| if up[i] { a[i] } else { other }).collect() };
    let r = 3.max((smooth / h).round_ties_even() as usize | 1) / 2;
    let wide = where_up(&window(&where_up(&zt, -1e3), dim, r, f64::max, None), 0.0);
    let blurred = |a: &[f64]| {
        let mut f = Field { lo: V3::splat(0.0), h, n: [nx, ny, 1], d: a.iter().map(|&a| a as f32).collect() };
        f.blur(0.5 * smooth / h);
        f.d
    };
    let (sum, share) = (blurred(&wide), blurred(&where_up(&vec![1.0; len], 0.0)));
    let top: Vec<f64> = (0..len).map(|i| (f64::from(sum[i]) / f64::from(share[i]).max(1e-6)).max(zt[i]) + thick[i]).collect();
    let low = window(&where_up(&zt, 1e3), dim, r, f64::min, None);
    let bottom: Vec<f64> = (0..len).map(|i| low[i].min(zt[i]) - sink).collect();
    let over = |a: &[f64], from: f64, f: fn(f64, f64) -> f64| (0..len).filter(|&i| up[i]).map(|i| a[i]).fold(from, f);
    let lo = v(x0, y0, over(&bottom, f64::INFINITY, f64::min) - 2.0 * h);
    let hi = v(x0 + h * (nx - 1) as f64, y0 + h * (ny - 1) as f64, over(&top, f64::NEG_INFINITY, f64::max) + 2.0 * h);
    let mut f = Field::new(lo, hi, h);
    f.map(|p, _| {
        let (i, j) = (((p[0] - x0) / h).round() as usize, ((p[1] - y0) / h).round() as usize);
        let i = if i < nx && j < ny && up[i * ny + j] { i * ny + j } else { return 1e3 };
        (bottom[i] - p[2]).max(p[2] - top[i]).max(0.12 - thick[i])
    });
    let snow = solid(f);
    if snow.is_empty() { m.clone() } else { largest(m + &snow) }
}

/// Blunt icicles hanging under the straight line p0 -> p1, normally level: one in each `pitch` mm with the chance `keep`, `embed`
/// deep in the eave, none below z_min.
#[allow(clippy::too_many_arguments)]
pub fn icicles(
    cfg: &Cfg,
    p0: V3,
    p1: V3,
    rng: &mut Rng,
    pitch: f64,
    length: [f64; 2],
    z_min: Option<f64>,
    embed: f64,
    keep: f64,
) -> Manifold {
    let (r0, r1) = (cfg.pick(0.75, 0.8), cfg.pick(0.35, 0.55));
    let n = (((p1 - p0).len() / pitch).floor() as usize).max(1);
    let mut out = Vec::new();
    for i in 0..n {
        let t = (i as f64 + 0.5) / n as f64 + rng.uniform(-0.25, 0.25) / n as f64;
        if rng.unit() > keep {
            continue;
        }
        let p = p0 + (p1 - p0) * t;
        let l = rng.uniform(length[0], length[1]);
        let l = z_min.map_or(l, |z| l.min(p[2] - z));
        if l < 2.0 * r1 + 0.3 {
            continue;
        }
        out.push(cone(p[0], p[1], p[2] - l, r1, r0, l + embed, cfg.seg(12)));
        out.push(sphere(r1, cfg.seg(10)).translate(p[0], p[1], p[2] - l));
    }
    union(&out)
}
