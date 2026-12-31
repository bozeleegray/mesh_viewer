//! `Noise3` and `Noise2` of `detailkit/sdf.py`: smooth value noise on a periodic random lattice, same values for the
//! same seed (cubic B-spline through the lattice, as `scipy.ndimage.map_coordinates(order=3, mode="grid-wrap")`).
use crate::rng::Rng;

/// B-spline coefficients along one axis of a periodic lattice.
fn prefilter(c: &mut [f64], n: usize, stride: usize) {
    let z = 3f64.sqrt() - 2.0;
    let norm = 1.0 - z.powi(n as i32);
    let mut line = vec![0.0; n];
    for start in (0..c.len()).filter(|i| i / stride % n == 0) {
        for (k, x) in line.iter_mut().enumerate() {
            *x = 6.0 * c[start + k * stride];
        }
        line[0] = (0..n).map(|k| z.powi(k as i32) * line[(n - k) % n]).sum::<f64>() / norm;
        for i in 1..n {
            line[i] += z * line[i - 1];
        }
        line[n - 1] = -z * (0..n).map(|k| z.powi(k as i32) * line[(n - 1 + k) % n]).sum::<f64>() / norm;
        for i in (0..n - 1).rev() {
            line[i] = z * (line[i + 1] - line[i]);
        }
        for (k, x) in line.iter().enumerate() {
            c[start + k * stride] = *x;
        }
    }
}

/// The four lattice indices round x and their weights.
fn weights(x: f64, n: usize) -> ([usize; 4], [f64; 4]) {
    let i = x.floor();
    let (t, i) = (x - i, i as i64);
    let u = 1.0 - t;
    let w = [u * u * u / 6.0, (4.0 - 3.0 * t * t * (2.0 - t)) / 6.0, (4.0 - 3.0 * u * u * (2.0 - u)) / 6.0, t * t * t / 6.0];
    (std::array::from_fn(|k| (i - 1 + k as i64).rem_euclid(n as i64) as usize), w)
}

fn lattice(seed: u64, n: usize, dims: u32) -> Vec<f64> {
    let mut c: Vec<f64> = Rng::new(seed).uniforms(-1.0, 1.0, n.pow(dims)).iter().map(|&x| f64::from(x as f32)).collect();
    for a in 0..dims {
        prefilter(&mut c, n, n.pow(a));
    }
    c
}

/// A copy shares the lattice.
#[derive(Clone)]
pub struct Noise3 {
    cell: f64,
    n: usize,
    c: std::sync::Arc<Vec<f64>>,
}

impl Noise3 {
    const N: usize = 48;
    pub fn new(cell: f64, seed: u64) -> Self {
        Self::with_size(cell, seed, Self::N)
    }
    /// Lattice of n points a side (the `n=` of the Python class).
    pub fn with_size(cell: f64, seed: u64, n: usize) -> Self {
        Noise3 { cell, n, c: std::sync::Arc::new(lattice(seed, n, 3)) }
    }
    pub fn at(&self, p: crate::geom::V3) -> f64 {
        let n = self.n;
        let [(ix, wx), (iy, wy), (iz, wz)] = p.0.map(|a| weights(a / self.cell, n));
        let mut s = 0.0;
        for a in 0..4 {
            for b in 0..4 {
                let row = (ix[a] * n + iy[b]) * n;
                s += wx[a] * wy[b] * (0..4).map(|k| wz[k] * self.c[row + iz[k]]).sum::<f64>();
            }
        }
        s
    }
}

#[derive(Clone)]
pub struct Noise2 {
    cell: f64,
    c: Vec<f64>,
}

impl Noise2 {
    const N: usize = 64;
    pub fn new(cell: f64, seed: u64) -> Self {
        Noise2 { cell, c: lattice(seed, Self::N, 2) }
    }
    pub fn at(&self, x: f64, y: f64) -> f64 {
        let n = Self::N;
        let [(ix, wx), (iy, wy)] = [x, y].map(|a| weights(a / self.cell, n));
        (0..4).map(|a| wx[a] * (0..4).map(|b| wy[b] * self.c[ix[a] * n + iy[b]]).sum::<f64>()).sum()
    }
}

/// Displacement of a cracked crust: slabby lumps `amp` high and fissures `crack` deep along the zero set of a noise field.
pub fn crust(seed: u64, amp: f64, crack: f64, cell: f64) -> impl Fn(crate::geom::V3) -> f64 + Clone + Send + Sync + 'static {
    let n = std::sync::Arc::new([Noise3::new(cell, seed), Noise3::new(cell * 0.55, seed + 1), Noise3::new(0.3, seed + 2)]);
    move |p| {
        let lump = amp * (n[0].at(p) * 1.6).clamp(-1.0, 1.0) * 0.5 + 0.02 * n[2].at(p);
        lump + crack * (1.0 - n[1].at(p).abs() / 0.09).clamp(0.0, 1.0)
    }
}

/// Random number in 0..1 that belongs to the cell (i, j, k) of a grid.
fn cell_hash(i: i64, j: i64, k: i64, seed: u64) -> f64 {
    let mut x = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (j as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    x ^= (k as u64).wrapping_mul(0x1656_67B1_9E37_79F9) ^ seed.wrapping_mul(0x27D4_EB2F_1656_67C5);
    x = (x ^ (x >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 29)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((x ^ (x >> 32)) >> 11) as f64 / (1u64 << 53) as f64
}

/// Scattered bubbles: 1 in the middle of each, 0 at its rim and between them. `cell` is the edge of the grid that holds
/// at most one bubble per cell, `share` the part of the cells with one, `r` their least and greatest radius (at most
/// half a cell).
pub fn bubbles(cell: f64, share: f64, r: (f64, f64), seed: u64) -> impl Fn(crate::geom::V3) -> f64 + Clone + Send + Sync + 'static {
    move |p| {
        let q = p * (1.0 / cell);
        let b = q.0.map(|x| (x - 0.5).floor() as i64);
        let mut top = 0.0f64;
        for n in 0..8 {
            let [i, j, k] = [b[0] + (n & 1), b[1] + (n >> 1 & 1), b[2] + (n >> 2)];
            let at = |c: u64| cell_hash(i, j, k, seed + 101 * c);
            if at(3) > share {
                continue;
            }
            let size = (r.0 + (r.1 - r.0) * at(4)) / cell;
            let mid = |a: i64, c: u64| a as f64 + size + (1.0 - 2.0 * size) * at(c);
            let d = (q - crate::geom::v(mid(i, 0), mid(j, 1), mid(k, 2))).len() / size;
            top = top.max(1.0 - d * d);
        }
        top
    }
}

/// Pebbled hide: a low dome round each of a set of scattered points, with furrows between them.
pub fn hide(cell: f64, seed: u64) -> impl Fn(crate::geom::V3) -> f64 + Send + Sync {
    let hash = move |i: i64, j: i64, k: i64, c: u64| cell_hash(i, j, k, seed + 101 * c);
    move |p| {
        let q = p * (1.0 / cell);
        let b = [q[0].floor() as i64, q[1].floor() as i64, q[2].floor() as i64];
        let (mut d1, mut d2) = (9.0f64, 9.0f64);
        for i in b[0] - 1..=b[0] + 1 {
            for j in b[1] - 1..=b[1] + 1 {
                for k in b[2] - 1..=b[2] + 1 {
                    let at = |a: i64, c: u64| a as f64 + 0.15 + 0.7 * hash(i, j, k, c);
                    let d = (q - crate::geom::v(at(i, 0), at(j, 1), at(k, 2))).len();
                    if d < d1 {
                        (d1, d2) = (d, d1);
                    } else {
                        d2 = d2.min(d);
                    }
                }
            }
        }
        // -1 on a dome, up to +1 in a furrow
        1.0 - 1.5 * crate::geom::smoothstep(-0.12, 0.5, d2 - d1) - 0.9 * (0.55 - d1).max(0.0)
    }
}
