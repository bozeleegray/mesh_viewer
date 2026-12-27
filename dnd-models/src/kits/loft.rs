//! Lofted bodies, cords and muscles (`detailed/loft.py`): so far what the Bulette Pup uses.
use crate::geom::{linspace, v, M3, V3};
use crate::sdf::{Ellipsoid, Prim};

/// Catmull-Rom curve through the rows, n samples in even steps of the row number.
fn curve<const N: usize>(rows: &[[f64; N]], n: usize) -> Vec<[f64; N]> {
    let m = rows.len();
    let beyond = |a: [f64; N], b: [f64; N]| std::array::from_fn(|k| 2.0 * a[k] - b[k]);
    let mut p = vec![beyond(rows[0], rows[1])];
    p.extend(rows);
    p.push(beyond(rows[m - 1], rows[m - 2]));
    linspace(0.0, m as f64 - 1.0 - 1e-9, n)
        .map(|u| {
            let i = u as usize;
            let t = u - i as f64;
            std::array::from_fn(|k| {
                let (a, b, c, d) = (p[i][k], p[i + 1][k], p[i + 2][k], p[i + 3][k]);
                0.5 * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                    + (3.0 * b - a - 3.0 * c + d) * t.powi(3))
            })
        })
        .collect()
}

/// A place on the center line of a `Loft`: center, tangent, up, side, and the radii (half width, above, below).
#[derive(Clone, Copy)]
pub struct Station {
    pub c: V3,
    pub t: V3,
    pub u: V3,
    pub s: V3,
    pub r: V3,
}

/// Tube round a center line with an egg-shaped section, closed by round caps.
pub struct Loft {
    line: Vec<Station>,
    cap: f64,
}

impl Loft {
    /// rows: point, and [half width, height above the line, depth below it]; n samples along the curve through them.
    /// `up` fixes which way "above" points; without it a frame is carried along the line (round tubes).
    pub fn new(rows: &[(V3, [f64; 3])], up: Option<V3>, n: usize, cap: f64) -> Loft {
        let rows: Vec<[f64; 6]> = rows.iter().map(|(p, r)| [p[0], p[1], p[2], r[0], r[1], r[2]]).collect();
        let q = curve(&rows, n);
        let c: Vec<V3> = q.iter().map(|q| v(q[0], q[1], q[2])).collect();
        let mut carried = v(0.31, 0.2, 0.9);
        let line = super::common::gradient(&c)
            .into_iter()
            .zip(&q)
            .zip(&c)
            .map(|((t, q), &c)| {
                let t = t.unit();
                carried = (carried - t * carried.dot(t)).unit();
                let u = up.unwrap_or(carried);
                let u = (u - t * u.dot(t)).unit();
                Station { c, t, u, s: t.cross(u), r: v(q[3], q[4], q[5]).max(V3::splat(0.05)) }
            })
            .collect();
        Loft { line, cap }
    }

    /// Between the samples i and i + 1, at w of the way.
    fn mix(&self, i: usize, w: f64) -> Station {
        let (a, b) = (&self.line[i], &self.line[i + 1]);
        let mix = |a: V3, b: V3| a * (1.0 - w) + b * w;
        Station { c: mix(a.c, b.c), t: mix(a.t, b.t), u: mix(a.u, b.u), s: mix(a.s, b.s), r: mix(a.r, b.r) }
    }

    /// The station at t in 0..1.
    pub fn station(&self, t: f64) -> Station {
        let q = t.clamp(0.0, 1.0) * (self.line.len() - 1) as f64;
        let i = (q as usize).min(self.line.len() - 2);
        self.mix(i, q - i as f64)
    }

    /// Point `out` beyond the surface at t, `ang` degrees round from the top on the side whose x has the sign of sx.
    pub fn surf(&self, t: f64, ang: f64, sx: f64, out: f64) -> V3 {
        let q = self.station(t);
        let (sin, cos) = ang.to_radians().sin_cos();
        let s = if q.s[0] * sx < 0.0 { -q.s } else { q.s };
        let h = if ang <= 90.0 { q.r[1] } else { q.r[2] };
        let n = (s * (sin / q.r[0]) + q.u * (cos / h)).unit();
        q.c + s * (sin * q.r[0]) + q.u * (cos * h) + n * out
    }
}

impl Prim for Loft {
    fn bbox(&self) -> (V3, V3) {
        self.line.iter().fold((V3::splat(f64::INFINITY), V3::splat(f64::NEG_INFINITY)), |(lo, hi), q| {
            let m = V3::splat(q.r[0].max(q.r[1]).max(q.r[2]));
            (lo.min(q.c - m), hi.max(q.c + m))
        })
    }
    fn at(&self, p: V3) -> f64 {
        let (mut best, mut near) = (f64::INFINITY, (0, 0.0));
        for (i, w) in self.line.windows(2).enumerate() {
            let (d, b) = (p - w[0].c, w[1].c - w[0].c);
            let t = (d.dot(b) / (b.dot(b) + 1e-12)).clamp(0.0, 1.0);
            let e = d - b * t;
            if e.dot(e) < best {
                (best, near) = (e.dot(e), (i, t));
            }
        }
        let q = self.mix(near.0, near.1);
        let d = p - q.c;
        let (u, s, t) = (d.dot(q.u), d.dot(q.s), d.dot(q.t));
        let (ra, rb) = (q.r[0], if u > 0.0 { q.r[1] } else { q.r[2] });
        let rc = (self.cap * ra.min(rb)).max(0.05);
        let k0 = v(s / ra, u / rb, t / rc).len();
        // on the axis k0 (k0 - 1) / k1 tends to 0: use the smaller radius there
        if k0 < 0.25 {
            return -0.75 * ra.min(rb);
        }
        k0 * (k0 - 1.0) / (v(s / ra.powi(2), u / rb.powi(2), t / rc.powi(2)).len() + 1e-6)
    }
}

/// One smooth round tube through the points (no beads at the joints).
pub fn cord(pts: &[V3], rs: &[f64]) -> Loft {
    let rows: Vec<_> = pts.iter().zip(rs).map(|(&p, &r)| (p, [r; 3])).collect();
    Loft::new(&rows, None, 2 * pts.len(), 1.0)
}

/// Muscle belly between two points: an ellipsoid along a-b, ra wide and rb deep, k0 of the distance its half length.
pub fn muscle(a: V3, b: V3, ra: f64, rb: f64, k0: f64) -> Ellipsoid {
    let w = (b - a).unit();
    let s = (v(1.0, 0.0, 0.0) - w * w[0]).unit();
    Ellipsoid((a + b) / 2.0, v(ra, rb, (b - a).len() * k0), M3([s, w.cross(s), w]))
}
