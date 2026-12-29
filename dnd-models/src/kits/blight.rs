//! Dead, hungry trees (moved here from `tree_blight.rs` for the Gulthias Blight): limbs with bark that follows them, bare branches that
//! end in hooks, a rotten maw.
use crate::geom::{frame, v, M3, UP, V3};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Tube};
use crate::Cfg;
use std::f64::consts::PI;

/// Limbs of the tree: tapered tubes, with their axes kept for the bark.
pub struct Limbs(pub Vec<(Vec<V3>, Vec<f64>)>);

/// How a limb is drawn: blend, points per knot, the course of the taper, the swelling of its joints, and whether it has bark.
#[derive(Clone, Copy)]
pub struct Shape {
    pub k: f64,
    pub n: usize,
    pub ease: f64,
    pub knots: f64,
    pub bark: bool,
}
pub const LIMB: Shape = Shape { k: 0.6, n: 7, ease: 1.0, knots: 0.0, bark: true };

impl Limbs {
    pub fn add(&mut self, f: &mut Field, pts: &[V3], r0: f64, r1: f64, shape: Shape) -> Vec<V3> {
        let q = spline(pts, shape.n);
        let (m, x) = ((q.len() - 1) as f64, pts[pts.len() - 1][0]);
        let radius = |i: usize| {
            let i = i as f64;
            (r1 + (r0 - r1) * (1.0 - i / m).powf(shape.ease)) * (1.0 + shape.knots * (0.75 * i + 5.0 * x).sin())
        };
        let rs: Vec<f64> = (0..q.len()).map(radius).collect();
        f.add(Tube::new(&q, &rs, false), shape.k);
        if shape.bark {
            self.0.push((q.clone(), rs));
        }
        q
    }
}

/// One segment of a limb, with the frame that is carried along the axis so the grain does not jump at a bend.
struct Seg {
    a: V3,
    mid: V3,
    e: V3,
    u: V3,
    w: V3,
    len: f64,
    r: [f64; 2],
    /// One wrap scale per limb, so the grain runs through the joints.
    mean: f64,
    /// Length of the limbs before it.
    start: f64,
}

/// Cut furrows along the limbs: noise stretched along the axis of the nearest limb and wrapped round it.
pub fn bark(cfg: &Cfg, f: &mut Field, axes: &[(Vec<V3>, Vec<f64>)], amp: f64, seed: u64) {
    let (mut segs, mut start) = (Vec::new(), 0.0);
    for (q, rs) in axes {
        let mut u = frame(q[1] - q[0], UP).0;
        let mean = rs.iter().sum::<f64>() / rs.len() as f64;
        for i in 0..q.len() - 1 {
            let e = q[i + 1] - q[i];
            let len = e.len();
            let e = e / len;
            u = (u - e * u.dot(e)).unit();
            segs.push(Seg {
                a: q[i],
                mid: (q[i] + q[i + 1]) / 2.0,
                e,
                u,
                w: e.cross(u),
                len,
                r: [rs[i], rs[i + 1]],
                mean,
                start,
            });
            start += len;
        }
        start += 7.0;
    }
    let (n1, n2) = (Noise3::new(1.0, seed), Noise3::new(0.55, seed + 1));
    let mut relief = Field { d: f.d.clone(), ..*f };
    relief.map(|p, d| {
        if d.abs() >= 0.9 {
            return 0.0;
        }
        let (mut best, mut c, mut weight) = (1e9, V3::default(), 0.0);
        for s in &segs {
            let reach = s.len / 2.0 + s.r[0] * 1.6 + 1.5;
            if (0..3).any(|k| (p[k] - s.mid[k]).abs() >= reach) {
                continue;
            }
            let w = p - s.a;
            let t = w.dot(s.e).clamp(0.0, s.len);
            let q = w - s.e * t;
            let r = q.len();
            let gap = r - (s.r[0] + (s.r[1] - s.r[0]) * t / s.len);
            if gap < best {
                best = gap;
                c = v(q.dot(s.u) / r.max(1e-3) * s.mean, q.dot(s.w) / r.max(1e-3) * s.mean, s.start + t);
                weight = (s.r[0] / 1.5).min(1.0);
            }
        }
        let (sn, cs) = (0.1 * c[2]).sin_cos(); // the grain spirals up the limbs
        let (x, y) = (c[0] * cs - c[1] * sn, c[0] * sn + c[1] * cs);
        let a = n1.at(v(x * 0.95, y * 0.95, c[2] * 0.12));
        let b = n2.at(v(x * 0.8, y * 0.8, c[2] * 0.25));
        let cut = (1.0 - a.abs() / 0.3).clamp(0.0, 1.0) * 0.95 + 0.3 * (1.0 - b.abs() / 0.2).clamp(0.0, 1.0) - 0.25;
        amp * weight * cut * ((3.0 - best) / 0.6).clamp(0.0, 1.0)
    });
    relief.blur(cfg.pick(0.16, 0.2) / f.h); // no shreds where two limbs meet
    f.d.iter_mut().zip(&relief.d).for_each(|(d, g)| *d += g);
}

/// A dead branch: crooked, forking, ending in hooks. Collects the forks and tips.
#[allow(clippy::too_many_arguments)]
pub fn dead(
    cfg: &Cfg,
    f: &mut Field,
    tt: &mut Limbs,
    p: V3,
    d: V3,
    ll: f64,
    r: f64,
    rng: &mut Rng,
    depth: usize,
    tips: &mut Vec<(V3, V3, f64)>,
) {
    let d = d.unit();
    let s = d.cross(rng.normal3(0.0, 1.0)).unit();
    let end = p + d * ll;
    let qq = tt.add(
        f,
        &[p, p + d * ll * 0.35 + s * 0.13 * ll, p + d * ll * 0.7 - s * 0.09 * ll, end],
        r,
        r * 0.62,
        Shape { k: 0.35, n: 4, bark: r > 0.9, ..LIMB },
    );
    tips.push((end, d, r * 0.62));
    if depth == 0 {
        let e = (d + s * 0.9 - UP * 0.5).unit(); // a hooked end
        tt.add(
            f,
            &[end - d * 0.2, end + d * 0.8 + e * 0.3, end + d * 1.2 + e * 1.3],
            (r * 0.62).max(cfg.pick(0.3, 0.68)),
            cfg.pick(0.34, 0.68),
            Shape { k: 0.12, n: 4, bark: false, ..LIMB },
        );
        return;
    }
    let a = rng.uniform(0.0, 6.28);
    let (u, vv, _) = frame(d, UP);
    for i in 0..2 {
        let o = u * (a + PI * i as f64).cos() + vv * (a + PI * i as f64).sin();
        dead(
            cfg,
            f,
            tt,
            qq[qq.len() - 1 - i * 4],
            (d + o * rng.uniform(0.6, 0.95) + UP * 0.15).unit(),
            ll * rng.uniform(0.6, 0.78),
            (r * 0.62).max(cfg.pick(0.42, 0.7)),
            rng,
            depth - 1,
            tips,
        );
    }
}

/// A rotten split in the trunk at c, facing ax: a swollen rim, a deep hollow and splinters pointing in.
pub fn maw(cfg: &Cfg, f: &mut Field, c: V3, ax: V3, w: f64, t: f64, rng: &mut Rng) {
    let s = UP.cross(ax).unit();
    let vv = ax.cross(s);
    let mm = M3([s, vv, ax]);
    f.add(Ellipsoid(c - ax * 0.9, v(w + 1.5, t + 1.5, 1.9), mm), 1.2);
    let splinters = Noise3::new(1.6, 77);
    f.sub(Displace(Ellipsoid(c + ax * 0.4, v(w, t, 6.6), mm), move |p: V3| 0.35 * splinters.at(p), 0.4), 0.3);
    for i in 0..15 {
        let a = 2.0 * PI * i as f64 / 15.0 + rng.uniform(-0.09, 0.09);
        let rim = c + s * a.cos() * w * 1.02 + vv * a.sin() * t * 1.02;
        let q = f.surface_point(rim - ax * 6.0, ax, 11.0);
        let q = q.map_or(rim, |q| q - ax * 0.7);
        let inn = ((c - rim) + ax * rng.uniform(-0.6, 1.6)).unit();
        let ll = rng.uniform(1.5, 2.6) * (0.6 + 0.4 * a.sin().abs());
        f.add(Cone(q, q + inn * ll * 0.5 + ax * 0.25, 0.75, 0.55), 0.2);
        f.add(Cone(q + inn * ll * 0.5 + ax * 0.25, q + inn * ll, 0.6, cfg.pick(0.26, 0.55)), 0.05);
    }
}
