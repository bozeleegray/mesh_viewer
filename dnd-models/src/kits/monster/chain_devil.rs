//! Parts of `detailed/chain_devil.py` that other figures use.
use crate::geom::{v, V3};
use crate::kits::monster::num::arclen;
use crate::sdf::{Field, Prim};
use crate::Cfg;

/// Oval chain link: a stadium-shaped ring (straight sides 2*hl long, round ends of centreline radius r)
/// of round wire, its long axis along `ax`, lying in the plane with normal `nrm`.
pub struct Link {
    c: V3,
    x: V3,
    z: V3,
    y: V3,
    pub r: f64,
    pub hl: f64,
    w: f64,
}

impl Link {
    pub fn new(c: V3, ax: V3, nrm: V3, r: f64, hl: f64, wire: f64) -> Link {
        let x = ax.unit();
        let z = (nrm - x * nrm.dot(x)).unit();
        let y = z.cross(x);
        let w = wire;
        Link { c, x, z, y, r, hl, w }
    }
}

impl Prim for Link {
    fn bbox(&self) -> (V3, V3) {
        let e = self.hl + self.r + self.w + 0.1;
        (self.c - V3::splat(e), self.c + V3::splat(e))
    }
    fn at(&self, p: V3) -> f64 {
        let (dx, dy, dz) = (p[0] - self.c[0], p[1] - self.c[1], p[2] - self.c[2]);
        let lx = dx * self.x[0] + dy * self.x[1] + dz * self.x[2];
        let ly = dx * self.y[0] + dy * self.y[1] + dz * self.y[2];
        let lz = dx * self.z[0] + dy * self.z[1] + dz * self.z[2];
        let qx = (lx.abs() - self.hl).max(0.0);
        let din = (qx * qx + ly * ly).sqrt() - self.r;
        (din * din + lz * lz).sqrt() - self.w
    }
}

/// Lay interlocked oval links along a polyline, each turned at right angles to the last.
pub fn chain(cfg: &Cfg, f: &mut Field, pts: &[V3], size: f64, k: f64) -> Option<V3> {
    let wire = cfg.r_feature(0.2);
    let r = (wire + cfg.pick(0.22, 0.26)) * size;
    let hl = cfg.pick(0.42, 0.5) * size;
    let pitch = 2.0 * (hl + r - wire) * 0.92;
    let l = arclen(pts);
    let n = 2usize.max((l[l.len() - 1] / pitch) as usize);
    let mut prev = None;
    for i in 0..n + 1 {
        let u = l[l.len() - 1] * i as f64 / n as f64;
        let j = (l.partition_point(|&a| a <= u) - 1).min(pts.len() - 2);
        let t = (u - l[j]) / (l[j + 1] - l[j]).max(1e-9);
        let c = pts[j] + (pts[j + 1] - pts[j]) * t;
        let tg = (pts[j + 1] - pts[j]).unit();
        let mut side = if tg[2].abs() < 0.95 { tg.cross(v(0.0, 0.0, 1.0)).unit() } else { v(1.0, 0.0, 0.0) };
        if i % 2 != 0 {
            side = tg.cross(side);
        }
        f.add(Link::new(c, tg, side, r, hl, wire), k);
        prev = Some(c);
    }
    prev
}
