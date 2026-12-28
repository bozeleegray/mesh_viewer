//! Relief of the baseline figures: heights that `Node::relief` adds to a surface (`dnd-minis/src/surface.py`). Folds, wood
//! grain and leather wraps are in `node.rs`.
//!
//! A pattern round a body part takes a point and an axis; `big` is the radius at which its cells have their nominal size.
use super::node::{fractal, round_axis, value_noise};
use crate::geom::{V3, v};

pub const FRONT: V3 = v(0.0, -1.0, 0.0);

/// Locks of fur that lie along `flow`.
pub fn fur(flow: V3, amp: f64, size: f64, seed: i64) -> impl Fn(V3) -> f64 + Send + Sync + Copy + 'static {
    let a = flow.unit();
    let e1 = if flow[0].abs() < 0.9 { v(1.0, 0.0, 0.0) } else { v(0.0, 1.0, 0.0) }.perp(a);
    let e2 = a.cross(e1);
    move |p| {
        let q = v(p.dot(a) / (size * 2.8), p.dot(e1) / size, p.dot(e2) / size);
        amp * (1.0 - (2.0 * fractal(q, 2, seed) - 1.0).abs()).powf(1.6)
    }
}

/// Spots of a coat, raised a little so that they show under paint.
pub fn spots(size: f64, amp: f64, seed: i64, least: f64) -> impl Fn(V3) -> f64 + Send + Sync + Copy + 'static {
    move |p| {
        let q = p / size;
        amp * ((value_noise(v(q[0], q[1], q[2] * 0.55), seed) - least) * 12.0).clamp(0.0, 1.0)
    }
}

/// Overlapping rounded scales in staggered rows that point down the axis.
pub fn scales(o: V3, axis: V3, front: V3, big: f64, size: f64, amp: f64) -> impl Fn(V3) -> f64 + Send + Sync + Copy + 'static {
    let uv = round_axis(o, axis, front);
    let h = size * 0.72;
    move |p| {
        let (th, down) = uv(p);
        let row = (down / h).floor();
        let u = th * big / size + 0.5 * row.rem_euclid(2.0);
        let across = (u - u.floor() - 0.5) * 2.0;
        let along = down / h - row;
        let edge = 1.0 - 0.38 * across * across;
        let t = if along > edge { 0.0 } else { (along / edge).clamp(0.0, 1.0) };
        let ridge = 0.25 * (1.0 - across.abs() * 3.0).clamp(0.0, 1.0) * t;
        amp * (t.powf(0.7) * 0.8 + ridge)
    }
}

/// Chain mail: staggered rows of rings. A nozzle of 0.4 mm cannot print them, so FDM gets larger studs.
pub fn mail(fdm: bool, o: V3, axis: V3, big: f64, pitch: f64, amp: f64) -> impl Fn(V3) -> f64 + Send + Sync + Copy + 'static {
    let uv = round_axis(o, axis, FRONT);
    let pitch = if fdm { pitch.max(1.8) } else { pitch };
    let (r0, w) = (pitch * 0.33, pitch * 0.14);
    let ring = move |du: f64, dv: f64| {
        let rho = du.hypot(dv);
        let x = if fdm { rho / (r0 + w) } else { (rho - r0) / w };
        (1.0 - x * x).clamp(0.0, 1.0).sqrt()
    };
    move |p| {
        let (th, down) = uv(p);
        let u = th * big;
        let step = pitch * 0.5;
        let mut best: f64 = 0.0;
        for row in [0.0, 1.0].map(|d| (down / step).floor() + d) {
            let odd = 0.5 * row.rem_euclid(2.0);
            let c = ((u / pitch - odd).floor() + 0.5 + odd) * pitch;
            for d in [-pitch, 0.0, pitch] {
                best = best.max(ring(u - (c + d), down - row * step));
            }
        }
        amp * best
    }
}

/// Quilted cloth: pillows on their points between sunken seams.
pub fn quilt(o: V3, axis: V3, big: f64, cell: f64, amp: f64) -> impl Fn(V3) -> f64 + Send + Sync + Copy + 'static {
    let uv = round_axis(o, axis, FRONT);
    move |p| {
        let (th, down) = uv(p);
        let u = th * big;
        let wave = |a: f64| 1.0 - (2.0 * (a - a.floor() - 0.5).abs()).powi(4);
        amp * (wave((u + down) / cell) * wave((u - down) / cell)).clamp(0.0, 1.0).sqrt()
    }
}

/// `f` where the mask is above 0.
pub fn masked(
    f: impl Fn(V3) -> f64 + Send + Sync + 'static,
    mask: impl Fn(V3) -> f64 + Send + Sync + 'static,
) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
    move |p| {
        let w = mask(p);
        if w > 0.0 { f(p) * w } else { 0.0 }
    }
}
