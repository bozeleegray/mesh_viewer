//! The forged scimitar of the goblins and the Bandit Captain (`scimitar` of `goblin_scimitar.py`).
use crate::Cfg;
use crate::geom::{M3, V3, interp, linspace, v};
use crate::kits::biped::tube;
use crate::kits::insect::polygon;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Prim, Sphere};
use std::f64::consts::PI;

type P2 = [f64; 2];

/// Distance from p to the open line through `line`.
fn off_line(p: P2, line: &[P2]) -> f64 {
    let d2 = line.windows(2).map(|w| {
        let (e, q) = ([w[1][0] - w[0][0], w[1][1] - w[0][1]], [p[0] - w[0][0], p[1] - w[0][1]]);
        let t = ((q[0] * e[0] + q[1] * e[1]) / (e[0] * e[0] + e[1] * e[1] + 1e-12)).clamp(0.0, 1.0);
        (q[0] - e[0] * t).powi(2) + (q[1] - e[1] * t).powi(2)
    });
    d2.fold(f64::INFINITY, f64::min).sqrt()
}

/// Curved blade in the frame (o; along the blade, toward the cutting edge, through the faces) with the given outline.
///
/// Its half thickness is a lens: thin at the edges, rising convexly to the squared spine, which tapers from t.0 at the
/// guard to t.1 at the tip; a ground bevel along both edges leaves a crease where it meets the convex face.
struct Blade {
    outline: Vec<P2>,
    edges: [Vec<P2>; 2],
    /// Width of the blade at places along it.
    width: [Vec<f64>; 2],
    len: f64,
    t: (f64, f64),
    /// Thickness at the edges.
    edge: f64,
    /// The spine, along which a groove runs on resin.
    fuller: Option<Vec<P2>>,
}

impl Blade {
    fn prim(self, o: V3, m: M3) -> impl Prim {
        let (lo, hi) = self.outline.iter().fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(lo, hi), p| {
            ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])])
        });
        let mut corners = Vec::new();
        for a in [lo[0] - 0.2, hi[0] + 0.2] {
            for b in [lo[1] - 0.2, hi[1] + 0.2] {
                corners.extend([-self.t.0, self.t.0].map(|c| o + m * v(a, b, c)));
            }
        }
        let (lo, hi) = corners.iter().fold((corners[0], corners[0]), |(lo, hi), &p| (lo.min(p), hi.max(p)));
        let steel = move |p: V3| {
            let V3([a, b, n]) = m.inv(p - o);
            let s = self.edges.iter().map(|e| off_line([a, b], e)).fold(f64::INFINITY, f64::min);
            let thick = (self.t.0 + (self.t.1 - self.t.0) * (a / self.len).clamp(0.0, 1.0)) / 2.0;
            let x = (s / (0.8 * interp(a, &self.width[0], &self.width[1]))).clamp(0.0, 1.0);
            let lens = self.edge / 2.0 + (thick - self.edge / 2.0) * (1.0 - (1.0 - x).powi(2));
            let mut half = lens.min(self.edge / 2.0 + 0.5 * s);
            if let Some(spine) = &self.fuller {
                let ramp = (a / 0.6).clamp(0.0, 1.0) * ((0.6 * self.len - a) / 1.2).clamp(0.0, 1.0);
                half -= 0.09 * ramp * (-((off_line([a, b], spine) - 0.3) / 0.11).powi(2)).exp();
            }
            polygon([a, b], &self.outline).max((n.abs() - half) * 0.85)
        };
        Func(steel, lo, hi)
    }
}

/// Forged scimitar gripped at c, a blade of length `len` along `axis` curving back toward the spine, its cutting edge toward
/// `edge`.
pub fn scimitar(cfg: &Cfg, f: &mut Field, c: V3, axis: V3, edge: V3, len: f64) {
    let ax = axis.unit();
    let eb = edge.perp(ax);
    let nn = ax.cross(eb);
    let m = M3([ax, eb, nn]);
    let o = c + ax * 1.5; // blade root, just above the guard
    let at = |a: f64, b: f64| o + ax * a + eb * b;
    // outline: spine, clipped false edge, point, convex cutting edge
    let (bend, power) = (cfg.pick(1.75, 1.3), cfg.pick(1.8, 1.9)); // FDM keeps the earlier, gentler outline
    let middle = |a: f64| -bend * (a.max(0.0) / len).powf(power); // bends back toward the spine
    let (w0, w1, wp) = (cfg.pick(0.5, 0.52), cfg.pick(0.58, 0.45), cfg.pick(1.7, 1.3));
    let wide = |u: f64| w0 + w1 * ((u - 0.05) / 0.75).clamp(0.0, 1.0).powf(wp); // narrow at the guard, flaring to the yelman
    let ac = 0.7 * len;
    let tip = [len, middle(len) - 0.28];
    let spine = linspace(-0.1, ac, 12).map(|a| [a, middle(a) - 0.4]).collect::<Vec<_>>();
    let last = spine[11];
    let clip = vec![last, [0.5 * (ac + len), 0.5 * (last[1] + tip[1]) + 0.07], tip];
    let mut cutting = linspace(-0.1, len, 34)
        .map(|a| {
            let u = a / len;
            let q = ((u - 0.8) / 0.2).min(1.0);
            let b = if u <= 0.8 { wide(u) } else { (wide(0.8) + 0.28) * (1.0 - q.powf(1.7)).max(0.0).sqrt() - 0.28 };
            [a, middle(a) + b]
        })
        .collect::<Vec<_>>();
    cutting[33] = tip;
    let mut outline = spine.clone();
    outline.push(clip[1]);
    outline.extend(cutting.iter().rev());
    let along = linspace(0.0, len, 30).collect::<Vec<_>>();
    let widths = along.iter().map(|a| (wide((a / len).min(0.8)) + 0.4).max(0.3)).collect();
    let t0 = cfg.pick(1.0, 1.35);
    let blade = Blade {
        outline,
        edges: [cutting[2..].to_vec(), clip],
        width: [along, widths],
        len,
        t: (t0, cfg.pick(0.82, 1.15)),
        edge: cfg.pick(0.72, 1.02),
        fuller: (!cfg.fdm).then_some(spine),
    };
    f.add(blade.prim(o, m), 0.0);
    let rt = cfg.pick(0.3, 0.52); // a slightly rounded point (FDM: well rounded), not a knife tip
    f.add(Sphere(at(len - rt * 0.85, middle(len) - 0.15), rt), 0.15);
    let nicks: &[[f64; 2]] = if cfg.fdm { &[[0.45, 0.38]] } else { &[[0.33, 0.22], [0.58, 0.2]] };
    for &[u, r] in nicks {
        // cut through the full thickness of the edge
        let a = u * len;
        f.sub(Ellipsoid(at(a, middle(a) + wide(u) + r * 0.35), v(r * 1.3, r, 1.2), m), 0.02);
    }
    // crossguard: a bar across the blade root, knobbed quillons curling toward the blade (edge side) and toward the
    // pommel (spine side), and a langet over the blade
    let gt = cfg.pick(0.45, 0.6);
    f.add(Cuboid(at(-0.28, 0.1), v(0.26, 0.85, gt), 0.12, m), 0.06);
    let rq = cfg.r_feature(0.36);
    let knob = v(0.32, 0.3, gt.max(rq));
    f.add(Cone(at(-0.28, 0.85), at(-0.05, 1.2), rq, rq * 0.95), 0.06);
    f.add(Ellipsoid(at(0.02, 1.28), knob, m), 0.06);
    f.add(Cone(at(-0.28, -0.65), at(-0.5, -0.95), rq, rq * 0.95), 0.06);
    f.add(Ellipsoid(at(-0.55, -1.02), knob, m), 0.06);
    f.add(Cuboid(at(0.18, 0.1), v(0.32, 0.4, t0 / 2.0 + 0.1), 0.1, m), 0.05);
    // grip: curving toward the edge at the pommel, spiral leather wrap, beaked pommel, peened tang
    let rg = cfg.r_haft(0.42);
    let grip = |t: f64| at(-0.45 - 2.6 * t, 0.12 + 0.35 * t * t);
    tube(f, &linspace(0.0, 1.0, 6).map(grip).collect::<Vec<_>>(), &[rg * 0.95, rg, rg, rg, rg * 0.95, rg * 0.9], 0.04, false);
    let wrap = linspace(0.02, 0.98, 60).map(|t| {
        let a = 2.0 * PI * 6.0 * t;
        grip(t) + (eb * a.cos() + nn * a.sin()) * (rg + 0.02)
    });
    tube(f, &wrap.collect::<Vec<_>>(), &[cfg.r_feature(0.16)], 0.03, false);
    let pc = at(-3.25, 0.55);
    f.add(Ellipsoid(pc, v(0.42, 0.5, cfg.pick(0.42, 0.55)), m), 0.1);
    f.add(Cone(pc + eb * 0.3, pc + eb * 0.85 + ax * 0.25, cfg.r_feature(0.3), cfg.r_feature(0.2)), 0.08); // beak toward the edge
    f.add(Sphere(pc - ax * 0.4 + eb * 0.05, cfg.r_feature(0.22)), 0.04); // peened tang
}
