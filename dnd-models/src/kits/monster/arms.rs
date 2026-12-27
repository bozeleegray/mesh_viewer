//! Parts of `detailed/arms.py` that other figures use.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::monster::{biped, human};
use crate::sdf::{Cone, Cuboid, Field, Prim, Ring, Sphere};
use crate::Cfg;

/// Polygon (pts, in local u/v coordinates) in the plane through c spanned by u and v (unit,
/// orthogonal). Half thickness t/2 in the interior; with `bevel` > 0 it thins to te/2 at the edge over
/// the distance `bevel` (a cutting edge). `edge_mask`: per-edge flags, True where the edge is bevelled
/// (default all).
pub struct Plate {
    c: V3,
    u: V3,
    v: V3,
    n: V3,
    p: Vec<[f64; 2]>,
    t: f64,
    te: f64,
    bevel: f64,
    rr: f64,
    mask: Vec<bool>,
}

impl Plate {
    pub fn new(c: V3, u: V3, vv: V3, pts: &[[f64; 2]], t: f64, te: Option<f64>, bevel: f64, edge_mask: Option<&[bool]>, rr: f64) -> Plate {
        let u = u.unit();
        let v = vv.unit();
        let n = u.cross(v);
        let p = pts.to_vec();
        let te = te.map_or(t, |te| te);
        let m = p.len();
        let mask = edge_mask.map_or(vec![true; m], |e| e.to_vec());
        Plate { c, u, v, n, p, t, te, bevel, rr, mask }
    }
}

impl Prim for Plate {
    fn bbox(&self) -> (V3, V3) {
        let corners = self.p.iter().copied().map(|[a, b]| self.c + self.u * a + self.v * b).collect::<Vec<_>>();
        let (lo, hi) = (corners.iter().copied().reduce(V3::min).unwrap(), corners.iter().copied().reduce(V3::max).unwrap());
        let e = 0.5 * self.t + 0.1;
        (lo - V3::splat(e), hi + V3::splat(e))
    }
    fn at(&self, p: V3) -> f64 {
        let d = p - self.c;
        let (pu, pv, pw) = (d.dot(self.u), d.dot(self.v), d.dot(self.n));
        let mut d2: f64 = 1000.0;
        let mut dbev: f64 = 1000.0; // distance to the nearest bevelled edge
        let mut inside = false;
        let p0 = &self.p;
        for i in 0..p0.len() {
            let (a, b) = (p0[i], p0[(i + 1) % p0.len()]);
            let e = [b[0] - a[0], b[1] - a[1]];
            let (wx, wy) = (pu - a[0], pv - a[1]);
            let tt = ((wx * e[0] + wy * e[1]) / (e[0] * e[0] + e[1] * e[1])).clamp(0.0, 1.0);
            let (qx, qy) = (wx - e[0] * tt, wy - e[1] * tt);
            let di = (qx * qx + qy * qy).sqrt();
            d2 = d2.min(di);
            if self.mask[i] {
                dbev = dbev.min(di);
            }
            let c1 = pv >= a[1];
            let c2 = pv < b[1];
            let c3 = e[0] * wy - e[1] * wx > 0.0;
            let flip = c1 && c2 && c3 || !c1 && !c2 && !c3;
            inside ^= flip;
        }
        let d2 = if inside { -d2 } else { d2 };
        let mut half = 0.5 * self.t;
        if self.bevel > 0.0 {
            half = half.min(0.5 * self.te + (0.5 * self.t - 0.5 * self.te) * (dbev / self.bevel).clamp(0.0, 1.0));
        }
        let dw = pw.abs() - half;
        let rr = self.rr;
        let (q0, q1) = (d2 + rr, dw + rr);
        (q0.max(0.0).powi(2) + q1.max(0.0).powi(2)).sqrt() + q0.max(q1).min(0.0) - rr
    }
}

/// Longsword with its point at `tip`, the blade running from the point back along +ax to the guard.
/// t, te: optional blade and edge thickness (default: the print target's). Returns (guard centre,
/// grip centre, pommel centre).
pub fn longsword(cfg: &Cfg, f: &mut Field, tip: V3, ax: V3, flat: V3, blade: f64, grip: f64, t: Option<f64>, te: Option<f64>) -> [V3; 3] {
    let ax = ax.unit();
    let nn = (flat - ax * flat.dot(ax)).unit();
    let wd = nn.cross(ax);
    let g = tip + ax * blade;
    let hw = cfg.pick(0.68, 0.75);
    let t = t.map_or(cfg.pick(0.66, 1.15), |t| t);
    let te = te.map_or(cfg.pick(0.22, 0.75), |te| te);
    let poly = vec![
        [0.0, 0.0],
        [2.6, -hw * 0.75],
        [blade * 0.5, -hw * 0.88],
        [blade, -hw],
        [blade, hw],
        [blade * 0.5, hw * 0.88],
        [2.6, hw * 0.75],
    ];
    f.add(Plate::new(tip, ax, wd, &poly, t, Some(te), 0.55, Some(&[true, true, true, false, true, true, true]), 0.04), 0.0);
    if !cfg.fdm {
        // fuller down both faces
        for sg in [-1.0, 1.0] {
            f.sub(Cone(g - ax * 0.5 + nn * sg * (t * 0.5 + 0.06), g - ax * blade * 0.62 + nn * sg * (t * 0.5 + 0.06), 0.15, 0.1), 0.04);
        }
    }
    f.add(Cuboid(g + ax * 0.25, v(0.8, 0.45, 0.32), 0.14, M3([wd, nn, ax])), 0.05); // ricasso block

    // cross-guard: a bar with quillons flaring and dipping toward the blade
    let rq = cfg.r_feature(0.33);
    let q = linspace(-2.8, 2.8, 9).map(|x| g + ax * 0.55 + wd * x - ax * 0.08 * x * x).collect::<Vec<_>>();
    biped::tube(f, &q, &[&[rq * 1.25][..], &[rq; 7], &[rq * 1.25]].concat(), 0.05, false);
    for e in [q[0], q[q.len() - 1]] {
        f.add(Sphere(e, rq * 1.35), 0.05);
    }
    f.add(Cuboid(g + ax * 0.6, v(0.55, 0.42, 0.35), 0.15, M3([wd, nn, ax])), 0.06); // écusson
    let gc = g + ax * (0.9 + grip / 2.0);
    let rg = cfg.r_haft(0.45);
    f.add(Cone(g + ax * 0.8, g + ax * (0.9 + grip), rg * 1.05, rg * 0.95), 0.04);
    if !cfg.fdm {
        human::grip_wrap(f, gc, ax, grip * 0.9, rg, 5.0, 1.0);
    }
    let pc = g + ax * (1.6 + grip);
    // wheel pommel: a disc with a raised boss on each face
    f.add(Cone(pc - nn * 0.45, pc + nn * 0.45, 0.85, 0.85), 0.1);
    f.add(Ring(pc, nn.unit(), 0.82, cfg.r_feature(0.3)), 0.05);
    for sg in [-1.0, 1.0] {
        f.add(Sphere(pc + nn * sg * 0.35, 0.42), 0.08);
    }
    f.add(Cone(g + ax * (0.9 + grip), pc, rg * 0.9, rg * 0.8), 0.05);
    f.add(Sphere(pc + ax * 0.9, cfg.r_feature(0.3)), 0.06); // peen
    [g, gc, pc]
}
