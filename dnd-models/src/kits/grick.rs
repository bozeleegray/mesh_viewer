//! Parts of the Grick and the Grick Ancient: the wrinkled worm body and the gear of their victims.
use crate::geom::{M3, V3, rot, v};
use crate::kits::common::crust;
use crate::kits::place::Local;
use crate::noise::Noise3;
use crate::sdf::{Func, Op, Prim, Ring, Tube, add, sub};
use crate::Cfg;
use rayon::prelude::*;
use std::f64::consts::PI;

/// Seamless tube along a dense centreline. The nearest centreline point is found by power distance (d^2 - r^2), so
/// touching coils of different thickness meet cleanly.
pub struct Worm {
    pub q: Vec<V3>,
    pub r: Vec<f64>,
    pub dorsal: Vec<V3>,
    pub phase: Vec<f64>,
    relief: f64,
    warp: Noise3,
    skin: Box<dyn Fn(V3) -> f64 + Send + Sync>,
    lo: V3,
    size: [usize; 3],
    cells: Vec<Vec<u32>>, // the points that can be the nearest one anywhere in a cell of 1 mm
}

impl Worm {
    /// spacing: length of one annulus at each point; relief: depth of the grooves between them.
    pub fn new(q: &[V3], r: &[f64], dorsal: &[V3], spacing: &[f64], seed: u64, relief: f64) -> Worm {
        let mut phase = vec![0.0; q.len()];
        for i in 0..q.len() {
            phase[i] = if i > 0 { phase[i - 1] + (q[i] - q[i - 1]).len() / spacing[i] } else { 0.0 };
        }
        let ends = |s: f64| q.iter().zip(r).map(move |(q, r)| *q + V3::splat(s * (r + 0.3)));
        let (lo, hi) = (ends(-1.0).reduce(V3::min).unwrap(), ends(1.0).reduce(V3::max).unwrap());
        let size: [usize; 3] = std::array::from_fn(|i| (hi[i] - lo[i]) as usize + 1);
        let cells = (0..size[0] * size[1] * size[2])
            .into_par_iter()
            .map(|n| {
                let c = lo + v((n % size[0]) as f64, (n / size[0] % size[1]) as f64, (n / size[0] / size[1]) as f64) + V3::splat(0.5);
                let range = |i: usize| {
                    let d = c - q[i];
                    let (a, b) = (d.zip(d, |d, _| (d.abs() - 0.5).max(0.0)), d.zip(d, |d, _| d.abs() + 0.5));
                    (a.dot(a) - r[i] * r[i], b.dot(b) - r[i] * r[i])
                };
                let far = (0..q.len()).map(|i| range(i).1).fold(f64::INFINITY, f64::min);
                (0..q.len()).filter(|&i| range(i).0 <= far).map(|i| i as u32).collect()
            })
            .collect();
        let (warp, skin) = (Noise3::new(1.7, seed), Box::new(crust(seed + 1, 0.1, 0.07, 0.8)));
        Worm { q: q.to_vec(), r: r.to_vec(), dorsal: dorsal.to_vec(), phase, relief, warp, skin, lo, size, cells }
    }
}

impl Prim for Worm {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.q.iter().zip(&self.r).map(|(q, r)| *q + V3::splat(r + 0.3)).reduce(V3::max).unwrap())
    }
    fn at(&self, p: V3) -> f64 {
        let [x, y, z]: [usize; 3] = std::array::from_fn(|i| ((p[i] - self.lo[i]).max(0.0) as usize).min(self.size[i] - 1));
        let power = |i: usize| (p - self.q[i]).dot(p - self.q[i]) - self.r[i] * self.r[i];
        let near = self.cells[x + self.size[0] * (y + self.size[1] * z)].iter().map(|&i| (i as usize, power(i as usize)));
        let (i, _) = near.fold((0, f64::INFINITY), |a, b| if b.1 < a.1 { b } else { a });
        let (d, r) = (p - self.q[i], self.r[i]);
        let rad = d.len() + 1e-9;
        if (rad - r).abs() >= 0.6 {
            return rad - r;
        }
        let ph = self.phase[i] + 0.2 * self.warp.at(p);
        let x = (2.0 * (ph - ph.floor()) - 1.0).abs(); // 0 in the middle of an annulus, 1 in the groove
        let groove = ((x - 0.45) / 0.55).clamp(0.0, 1.0).powi(2);
        let sole = 1.0 - 0.75 * ((-d.dot(self.dorsal[i]) / rad - 0.45) / 0.4).clamp(0.0, 1.0);
        rad - r + self.relief * (r / 1.9).clamp(0.4, 1.0) * (0.32 * groove * sole - 0.08) + 0.7 * (self.skin)(p)
    }
}

/// Shortsword lying from pommel p to tip q.
pub fn sword_ops(cfg: &Cfg, p: V3, q: V3) -> Vec<Op> {
    let y = (q - p).unit();
    let x = y.cross(v(0.0, 0.0, 1.0)).unit();
    let l = Local::new(p, M3([x, y, x.cross(y)]), 1.0);
    let n = (q - p).len();
    let mut ops = vec![
        add(l.sphere([0.0, 0.0, 0.0], 0.52), 0.0),
        add(l.cone([0.0, 0.3, 0.0], [0.0, 2.0, 0.0], cfg.r_feature(0.33), cfg.r_feature(0.33)), 0.03),
    ];
    for y0 in [0.65, 1.05, 1.45, 1.85] {
        ops.push(add(Ring(l.p(0.0, y0, 0.0), y.unit(), 0.27, 0.13), 0.02));
    } // wrap
    ops.push(add(l.cuboid([0.0, 2.2, 0.0], [1.35, 0.32, 0.38], 0.12), 0.03));
    let (slope, width, half) = (cfg.pick(1.1, 0.7), cfg.pick(0.72, 0.95), cfg.pick(0.45, 0.6));
    let blade = move |x: V3| {
        let V3([a, b, c]) = l.r.inv(x - p);
        let edge = (a.abs() + slope * c.abs() - f64::min(width, (n - b) * 0.55)) * 0.67;
        edge.max(c.abs() - half).max(2.2 - b)
    };
    let m = l.p(0.0, 2.0, 0.0).min(q) - V3::splat(1.0);
    ops.push(add(Func(blade, m, l.p(0.0, 2.0, 0.0).max(q) + V3::splat(1.0)), 0.02));
    if !cfg.fdm {
        ops.push(sub(l.cone([0.0, 2.9, 0.5], [0.0, n - 2.0, 0.5], 0.14, 0.14), 0.04)); // fuller
    }
    ops
}

/// Dented open helm lying on its side: bowl, rim band, crest, nasal and rivets. It faces local -Y.
pub fn helm_ops(cfg: &Cfg, c: V3, yaw: f64, pitch: f64, roll: f64) -> Vec<Op> {
    let l = Local::new(c, rot(pitch, roll, yaw), 1.0);
    let mut ops = vec![
        add(l.ell([0.0, 0.0, 0.3], [1.65, 1.85, 1.95]), 0.0),
        sub(l.cuboid([0.0, 0.0, -2.3], [3.0, 3.0, 1.6], 0.0), 0.05),
        add(Ring(l.p(0.0, 0.0, -0.55), l.r.0[2].unit(), 1.55, 0.36), 0.05),
        sub(l.ell([0.0, -0.1, -0.75], (if cfg.fdm { v(0.7, 0.85, 0.7) } else { v(1.1, 1.3, 1.45) }).0), 0.05),
        add(
            Tube::new(
                &[l.p(0.0, -1.75, 0.2), l.p(0.0, -1.35, 1.7), l.p(0.0, 0.0, 2.3), l.p(0.0, 1.4, 1.7), l.p(0.0, 1.8, 0.2)],
                &[cfg.r_feature(0.3); 5],
                false,
            ),
            0.08,
        ),
        add(l.cone([0.0, -1.75, -0.2], [0.0, -1.75, -1.75], 0.42, cfg.r_feature(0.34)), 0.08),
    ]; // nasal
    ops.push(sub(l.sphere([1.95, -0.7, 1.45], 0.75), 0.15)); // dent
    for j in 0..8 {
        let a = 2.0 * PI * (j as f64 + 0.5) / 8.0;
        ops.push(add(l.sphere([1.86 * a.cos(), 1.86 * a.sin(), -0.5], 0.2), 0.03));
    }
    ops
}

