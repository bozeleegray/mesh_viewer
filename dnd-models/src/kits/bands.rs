//! Small parts of the household-object yokai: `_frames` and `sweep` of `detailed/chochin_obake.py`, `_CappedCone` of
//! `detailed/ittan_momen.py`.
use crate::geom::{UP, V3};
use crate::kits::prims::round_edge;
use crate::sdf::{Func, Prim};

/// Truncated cone with flat ends along ax through c: radius r0 at -hl, r1 at +hl, edge rounding e.
pub fn capped_cone(c: V3, ax: V3, r0: f64, r1: f64, hl: f64, e: f64) -> impl Prim + 'static {
    let ax = ax.unit();
    let k = (r1 - r0) / (2.0 * hl);
    let cs = 1.0 / (1.0 + k * k).sqrt();
    let m = V3::splat(r0.max(r1) + hl + 0.2);
    let at = move |p: V3| {
        let d = p - c;
        let h = d.dot(ax);
        let r = (d.dot(d) - h * h).max(0.0).sqrt();
        round_edge((r - (r0 + k * (h + hl) - e)) * cs, h.abs() - (hl - e), e)
    };
    Func(at, c - m, c + m)
}

/// Side and normal vectors along the line q: the side is the hint turned square to the tangent and kept from flipping, the
/// normal is side x tangent.
pub fn side_frames(q: &[V3], hint: V3) -> (Vec<V3>, Vec<V3>) {
    let (mut sides, mut normals) = (Vec::<V3>::new(), Vec::new());
    for i in 0..q.len() {
        let t = (q[(i + 1).min(q.len() - 1)] - q[i.saturating_sub(1)]).unit();
        let square = |a: V3| a - t * a.dot(t);
        let last = sides.last().copied();
        let mut side = square(hint);
        if side.len() < 1e-3 {
            side = square(last.unwrap_or(UP));
        }
        side = side.unit();
        if last.is_some_and(|l| side.dot(l) < 0.0) {
            side = -side;
        }
        sides.push(side);
        normals.push(side.cross(t).unit());
    }
    (sides, normals)
}

/// One place of a `FlatSweep`: point, side and normal vector, half width, half thickness.
#[derive(Clone, Copy)]
pub struct Section {
    pub at: V3,
    pub side: V3,
    pub normal: V3,
    pub w: f64,
    pub t: f64,
}

/// Smooth flat band with an elliptical section that changes evenly from place to place, so the joints are seamless; the ends
/// are rounded.
pub struct FlatSweep(Vec<Section>);

impl Prim for FlatSweep {
    fn bbox(&self) -> (V3, V3) {
        let top = |f: fn(&Section) -> f64| self.0.iter().map(f).fold(0.0, f64::max);
        let m = V3::splat(top(|s| s.w) + top(|s| s.t) + 0.3);
        let p = self.0[0].at;
        let (lo, hi) = self.0.iter().fold((p, p), |b, s| (b.0.min(s.at), b.1.max(s.at)));
        (lo - m, hi + m)
    }
    fn at(&self, p: V3) -> f64 {
        let part = |s: &[Section]| {
            let (a, b) = (s[0], s[1]);
            let (ba, d) = (b.at - a.at, p - a.at);
            let l2 = ba.dot(ba) + 1e-12;
            let raw = d.dot(ba) / l2;
            let u = raw.clamp(0.0, 1.0);
            let q = d - ba * u;
            let (w, t) = (a.w * (1.0 - u) + b.w * u, a.t * (1.0 - u) + b.t * u);
            let (x, y) = (q.dot(a.side.lerp(b.side, u)), q.dot(a.normal.lerp(b.normal, u)));
            let e = ((x / w).hypot(y / t) - 1.0) * w.min(t);
            let over = (raw - u).abs() * l2.sqrt(); // past the ends: a cap as deep as the section
            e.max(0.0).hypot(over) + e.min(0.0)
        };
        self.0.windows(2).map(part).fold(f64::INFINITY, f64::min)
    }
}

/// A flat band in pieces of n places, each evaluated only near itself.
pub fn sweep(line: &[Section], n: usize) -> Vec<FlatSweep> {
    (0..line.len() - 1).step_by(n - 1).map(|j| FlatSweep(line[j..(j + n).min(line.len())].to_vec())).collect()
}
