//! People of the Desert Oasis Town, for Rust figures (Spice Merchant, Dyer, Caravanserai Keeper; no Python original): a
//! headcloth fitted to any skull, a wide sash with hanging ends, an arm in a wide sleeve round something, stacked bracelets.
use crate::geom::{linspace, UP, V3};
use crate::kits::folk::{curve, grip, hoop, mix, two_bone, wide_sleeve_on, Gown, Local};
use crate::kits::rustic::Hold;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Prim, Sphere};
use crate::Cfg;
use std::f64::consts::TAU;

/// Cloth bound round the head l: an ellipsoid (center, radii) a little larger than the skull, of which the part over a tilted
/// plane is kept, the edge from the forehead down to the nape.
#[derive(Clone, Copy)]
pub struct Headcloth {
    pub l: Local,
    pub c: [f64; 3],
    pub r: [f64; 3],
    /// Height of the edge at y = -`r[1]`, and how much it falls for each unit toward the nape.
    pub edge: (f64, f64),
}

impl Headcloth {
    /// For the heads of `faces::woman`: over the hair, the front wave of which stays free.
    pub fn woman(l: Local) -> Headcloth {
        Headcloth { l, c: [0.0, 0.5, 0.25], r: [2.2, 2.3, 2.4], edge: (1.45, 0.66) }
    }
    fn edge_at(&self, y: f64) -> f64 {
        self.edge.0 - self.edge.1 * (y - self.c[1] + self.r[1])
    }
    /// Point on the cloth: angle from the front toward her left, and height, both in degrees; `out` units above it.
    pub fn on(&self, az: f64, el: f64, out: f64) -> V3 {
        let ((sa, ca), (se, ce)) = (az.to_radians().sin_cos(), el.to_radians().sin_cos());
        let [a, b, c] = self.r.map(|r| r + out);
        self.l.p(self.c[0] + a * ce * sa, self.c[1] - b * ce * ca, self.c[2] + c * se)
    }
    /// Point on the edge at an angle from the front.
    pub fn rim(&self, az: f64, out: f64) -> V3 {
        let (s, c) = az.to_radians().sin_cos();
        let (mut y, mut z, mut k) = (self.c[1], 0.0, 1.0);
        for _ in 0..12 {
            z = self.edge_at(y);
            k = (1.0 - ((z - self.c[2]) / self.r[2]).powi(2)).max(0.05).sqrt();
            y = self.c[1] - self.r[1] * k * c;
        }
        self.l.p(self.c[0] + (self.r[0] * k + out) * s, y - out * c, z)
    }
    /// The cloth, its rolled edge, folds that run back over the head, and the knot at the nape.
    pub fn ops(&self, cfg: &Cfg) -> Vec<Op> {
        let h = *self;
        let cap = Ellipsoid(h.l.p(h.c[0], h.c[1], h.c[2]), V3(h.r) * h.l.s, h.l.r);
        let (lo, hi) = cap.bbox();
        let cloth = move |p: V3| {
            let q = h.l.local(p);
            smax(cap.at(p), (h.edge_at(q[1]) - q[2]) * h.l.s * 0.8, 0.15)
        };
        let mut o = vec![add(Func(cloth, lo, hi), 0.06)];
        for u in cfg.choose(vec![-62.0, -28.0, 28.0, 62.0], vec![-40.0, 40.0]) {
            let line = [h.on(0.8 * u, 36.0, 0.0), h.on(1.5 * u, 66.0, 0.0), h.on(180.0 - 0.6 * u, 40.0, 0.0), h.on(180.0 - 0.3 * u, 2.0, 0.0)];
            o.push(sub(curve(&line, &[0.1, cfg.pick(0.16, 0.22), 0.1]), 0.12));
        }
        let ring: Vec<V3> = linspace(0.0, 360.0, 17).map(|a| h.rim(a, 0.02)).collect();
        o.push(add(curve(&ring, &[cfg.pick(0.34, 0.46)]), 0.07));
        o.push(add(Sphere(h.rim(180.0, 0.25), 0.62 * h.l.s), 0.12));
        o
    }
}

/// Wide sash round a garment from z0 to z1, knotted at `deg`; the two ends hang `len` down the cloth.
pub fn sash<F: Fn(f64, f64) -> f64 + Send + Sync>(cfg: &Cfg, g: &Gown<F>, z0: f64, z1: f64, deg: f64, len: f64) -> Vec<Op> {
    let mut o = Vec::new();
    let r = cfg.pick(0.36, 0.52);
    let n = ((z1 - z0) / (1.45 * r)).round().max(1.0) as usize;
    for (i, z) in linspace(z0, z1, n + 1).enumerate() {
        // the turns do not lie quite level
        let tilt = 0.12 * if i % 2 == 0 { 1.0 } else { -1.0 };
        let turn: Vec<V3> = linspace(0.0, 360.0, 25).map(|a: f64| g.on(a, z + tilt * a.to_radians().sin(), 0.12).0).collect();
        o.push(add(curve(&turn, &[r]), 0.06));
    }
    let zm = 0.5 * (z0 + z1);
    let (k, n) = g.on(deg, zm, 0.5);
    let side = UP.cross(n).unit();
    o.push(add(Ellipsoid(k, V3([0.85, 0.62, 0.72]), crate::geom::M3([side, n, side.cross(n)])), 0.1));
    for (da, l) in [(-9.0, len), (8.0, 0.78 * len)] {
        let line = [k, g.on(deg + 0.6 * da, zm - 0.35 * l, 0.42).0, g.on(deg + da, zm - 0.7 * l, 0.36).0, g.on(deg + 1.2 * da, zm - l, 0.32).0];
        o.push(add(curve(&line, &[0.5, 0.58, 0.68, 0.74]), 0.08));
        // fringe
        for u in cfg.choose(vec![-0.5, 0.0, 0.5], vec![-0.35, 0.35]) {
            let t = cfg.pick(0.27, 0.42);
            o.push(add(Cone(line[3] + side * u, line[3] + side * (1.2 * u) - UP * 1.25, t, t), 0.05));
        }
    }
    o
}

/// Arm in a wide sleeve, open at `cut` of the forearm with radius `mouth`, the hand closed round `hold`. s: scale of the hand,
/// `pole`: where the elbow points. Returns the parts, the elbow and the wrist.
#[allow(clippy::too_many_arguments)]
pub fn wide_arm(cfg: &Cfg, sh: V3, hold: Hold, pole: V3, s: f64, cut: f64, mouth: f64) -> (Vec<Op>, V3, V3) {
    let axis = hold.axis.unit();
    let out = hold.out.perp(axis);
    let (e, w) = two_bone(sh, hold.c + out * (hold.rh + 0.95 * s), 4.1, 3.9, pole);
    let mut o = wide_sleeve_on(cfg, [sh, e, w], cut, hold.c + out * (hold.rh + 0.45 * s), mouth, cfg.pick(0.55, 0.75));
    o.extend(grip(cfg, hold.c, axis, out, hold.rh, s, hold.thumb));
    (o, e, w)
}

/// n heavy bracelets on a forearm (elbow e, wrist w), the last at `t` of its length, every second one set with beads.
pub fn bracelets(cfg: &Cfg, e: V3, w: V3, t: f64, n: usize, r: f64) -> Vec<Op> {
    let (d, len) = ((w - e).unit(), (w - e).len());
    let th = cfg.pick(0.3, 0.44);
    let m = crate::geom::basis(d, UP);
    let mut o = Vec::new();
    for i in 0..n {
        let c = mix(e, w, t - i as f64 * 1.75 * th / len);
        let r = r + 0.05 * i as f64;
        o.push(add(hoop(c, d, r, th), 0.04));
        if !cfg.fdm && i % 2 == 0 {
            for k in 0..9 {
                let (s, c1) = (TAU * k as f64 / 9.0).sin_cos();
                o.push(add(Sphere(c + (m.0[0] * s + m.0[1] * c1) * (r + 0.22), 0.2), 0.03));
            }
        }
    }
    o
}
