//! Feathers of large birds: one part for flight feathers, coverts and the small feathers of the body.
use crate::geom::{M3, V3};
use crate::sdf::{smax, Prim};
use std::f64::consts::TAU;

/// One feather: a cupped, bowed vane with a rounded end, a raised shaft and slanting barbs on both faces.
#[derive(Clone, Copy)]
pub struct Plume {
    root: V3,
    /// Across, along, normal.
    frame: M3,
    len: f64,
    /// Half width.
    wide: f64,
    /// Half thickness.
    th: f64,
    /// How far the middle bows along the normal.
    pub sag: f64,
    /// How far the edges bend back from the normal.
    pub cup: f64,
    /// Length of the narrowing end, in half widths.
    pub taper: f64,
    /// Depth of the barbs.
    pub barbs: f64,
    /// Height and half width of the shaft.
    pub shaft: (f64, f64),
    /// Depth and length of the cross bars; no bars at depth 0.
    pub bars: (f64, f64),
}

impl Plume {
    /// Feather from `root` along `dir`, its upper face toward `normal`: `len` long, `wide` and `th` half its width and
    /// thickness.
    pub fn new(root: V3, dir: V3, normal: V3, len: f64, wide: f64, th: f64) -> Plume {
        let y = dir.unit();
        let n = normal.perp(y);
        let (shaft, bars) = ((0.16, 0.26), (0.0, 1.0));
        Plume {
            root,
            frame: M3([y.cross(n), y, n]),
            len,
            wide,
            th,
            sag: 0.0,
            cup: 0.1 * wide,
            taper: 1.5,
            barbs: 0.0,
            shaft,
            bars,
        }
    }
    /// Turned about its shaft by `a` radians, so that neighbors overlap like shingles.
    pub fn rolled(mut self, a: f64) -> Plume {
        let [x, y, n] = self.frame.0;
        let n = n * a.cos() + x * a.sin();
        self.frame = M3([y.cross(n), y, n]);
        self
    }
}

impl Prim for Plume {
    fn bbox(&self) -> (V3, V3) {
        let reach = self.th + self.shaft.0 + self.sag.abs() + self.cup;
        let c = self.root + self.frame.0[1] * (self.len / 2.0);
        let e = self.frame.extent(V3([self.wide + 0.1, self.len / 2.0 + 0.1, reach + 0.1]));
        (c - e, c + e)
    }
    fn at(&self, p: V3) -> f64 {
        let [x, y, z] = self.frame.inv(p - self.root).0;
        let (u, side) = ((y / self.len).clamp(0.0, 1.0), x.abs());
        let half = self.wide * (0.55 + 0.45 * (u / 0.3).min(1.0));
        let z = z - self.sag * 4.0 * u * (1.0 - u) + self.cup * (side / self.wide).min(1.3).powi(2);
        let tip = (self.taper * self.wide).min(0.8 * self.len);
        let edge = ((x / half).hypot((y - self.len + tip).max(0.0) / tip) - 1.0) * half;
        let inner = (-edge / 0.3).clamp(0.0, 1.0);
        let mut relief = self.shaft.0 * (1.0 - side / self.shaft.1).max(0.0) * (1.0 - 0.5 * u);
        if self.barbs > 0.0 {
            relief += self.barbs * (TAU * (y - 0.9 * side) / 0.62).sin() * (side / 0.3).min(1.0) * inner;
        }
        if self.bars.0 > 0.0 {
            let wave = (TAU * (y - self.len + 0.35 * side) / self.bars.1).sin();
            relief += self.bars.0 * (3.0 * wave).clamp(-1.0, 1.0) * inner;
        }
        smax(edge.max(-y), z.abs() - self.th - relief, 0.12) * 0.85
    }
}
