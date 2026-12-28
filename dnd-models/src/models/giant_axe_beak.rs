//! Giant Axe Beak, Huge, on the 50 mm Large base like the other Huge figures: the axe beak grown to the height of a
//! house, one foot up on the tree trunk it has just chopped through, head high and turned over the next target.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{modulo, rot, v, M3, V3};
use crate::kits::loft::muscle;
use crate::kits::monster::loft::{cord, Loft};
use crate::kits::monster::num::{arange, largest, FieldExt};
use crate::kits::monster::roc;
use crate::kits::place::Local;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{smax, Cone, Cuboid, Ellipsoid, Field, Func, Prim, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const CUT: f64 = 0.66;
const LOG: [V3; 2] = [v(-20.0, -8.4, 2.7), v(16.0, -13.4, 2.5)];

/// Closed smooth outline through pts; the corners listed in `sharp` stay corners.
fn outline(p: &[[f64; 2]], n: usize, sharp: &[usize]) -> Vec<[f64; 2]> {
    let v2 = |q: [f64; 2]| v(q[0], q[1], 0.0);
    let (m, mut out) = (p.len(), Vec::new());
    for i in 0..m {
        let (a, b, c, d) = (v2(p[(i + m - 1) % m]), v2(p[i]), v2(p[(i + 1) % m]), v2(p[(i + 2) % m]));
        let ta = if sharp.contains(&i) { c - b } else { (c - a) / 2.0 };
        let tb = if sharp.contains(&((i + 1) % m)) { c - b } else { (d - b) / 2.0 };
        for t in (0..n).map(|a| a as f64 / n as f64) {
            let q = b * (2.0 * t.powi(3) - 3.0 * t.powi(2) + 1.0)
                + ta * (t.powi(3) - 2.0 * t.powi(2) + t)
                + c * (3.0 * t.powi(2) - 2.0 * t.powi(3))
                + tb * (t.powi(3) - t.powi(2));
            out.push([q[0], q[1]]);
        }
    }
    out
}

/// A plate in the head's (y, z) plane. poly: its outline; edge: (first, last) outline points of the cutting edge;
/// root: half thickness at the root; the plate thins toward the edge.
struct Axe {
    k: Local,
    p: Vec<[f64; 2]>,
    root: f64,
    thin: f64,
    slope: f64,
    e: Vec<[f64; 2]>,
}

impl Axe {
    pub fn new(k: &Local, poly: &[[f64; 2]], edge: [usize; 2], root: f64, thin: f64, slope: f64) -> Axe {
        let p = poly.to_vec();
        let e = poly[edge[0]..edge[1] + 1].to_vec();
        Axe { k: *k, p, root, thin, slope, e }
    }
    /// Distance from (y, z) to a polyline, and whether it lies inside when the line is closed.
    fn dist(y: f64, z: f64, p: &[[f64; 2]], closed: bool) -> (f64, bool) {
        let (mut d, mut inside) = (1e9f64, false);
        for i in 0..p.len() - usize::from(!closed) {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            let e = [b[0] - a[0], b[1] - a[1]];
            let t = (((y - a[0]) * e[0] + (z - a[1]) * e[1]) / (e[0] * e[0] + e[1] * e[1] + 1e-12)).clamp(0.0, 1.0);
            d = d.min((y - a[0] - e[0] * t).powi(2) + (z - a[1] - e[1] * t).powi(2));
            if closed && (a[1] > z) != (b[1] > z) && y < e[0] * (z - a[1]) / (e[1] + 1e-12) + a[0] {
                inside = !inside;
            }
        }
        (d.sqrt(), inside)
    }
}

impl Prim for Axe {
    fn bbox(&self) -> (V3, V3) {
        let (mut lo, mut hi) = (V3::splat(1e9), V3::splat(-1e9));
        for x in [-self.root, self.root] {
            for [y, z] in self.p.iter().copied() {
                let q = self.k.p(x, y, z);
                (lo, hi) = (lo.min(q), hi.max(q));
            }
        }
        (lo - V3::splat(0.3), hi + V3::splat(0.3))
    }
    fn at(&self, p: V3) -> f64 {
        let k = self.k;
        let w = [p[0], p[1], p[2]].into_iter().enumerate().map(|(i, a)| (a - k.c[i]) / k.s).collect::<Vec<_>>();
        let x = (0..3).map(|i| k.r.0[0][i] * w[i]).sum::<f64>();
        let y = (0..3).map(|i| k.r.0[1][i] * w[i]).sum::<f64>();
        let z = (0..3).map(|i| k.r.0[2][i] * w[i]).sum::<f64>();
        let (d, ins) = Axe::dist(y, z, &self.p, true);
        let d = if ins { -d } else { d };
        let (c, _) = Axe::dist(y, z, &self.e, false);
        let bevel = 0.13 * (-((c - 2.1) / 0.16).powi(2)).exp(); // the line where the edge was honed
        let th = self.root.min(self.thin + self.slope * c) - bevel;
        smax(d, x.abs() - th, 0.35) * k.s * 0.95
    }
}

/// Felled trunk with ridged bark, rings on its ends and a wedge chopped out of it.
fn trunk(cfg: &Cfg, h: f64, seed: u64) -> (impl Prim + use<'_>, V3, V3, V3, V3, f64) {
    let [a, b] = LOG.map(|q| q + v(0.0, 0.0, h));
    let ax = (b - a).unit();
    let l = (b - a).len();
    let sd = v(0.0, 0.0, 1.0).cross(ax).unit();
    let up = ax.cross(sd);
    let (n1, n2) = (Arc::new(Noise3::with_size(1.0, seed, 64)), Arc::new(Noise3::new(3.0, seed + 1)));
    let func_ = {
        let n1 = n1.clone();
        let n2 = n2.clone();
        move |p: V3| {
            let d = v(p[0] - a[0], p[1] - a[1], p[2] - a[2]);
            let t = (0..3).map(|i| ax[i] * d[i]).sum::<f64>();
            let s = (0..3).map(|i| sd[i] * d[i]).sum::<f64>();
            let u = (0..3).map(|i| up[i] * d[i]).sum::<f64>();
            let r = s.hypot(u);
            let bark = n1.at(v(t / 4.2, s / 0.8, u / 0.8)).abs();
            let body = r - 3.15 + 0.012 * t + 0.3 * n2.at(p) + cfg.pick(0.42, 0.26) * (1.0 - bark / cfg.pick(0.3, 0.42)).clamp(0.0, 1.0);
            let ring = cfg.pick(0.13, 0.07) * (2.0 * PI * r / 0.8).cos() + 0.12 * n1.at(v(s, u, t * 0.1));
            let ends = (-t).max(t - l) + ring;
            let c = t - CUT * l;
            let q = ((u + 1.9) * 0.66 - c.abs() * 0.7).max(-9.0); // V-shaped cut, open at the top
            let chop = -(q + cfg.pick(0.2, 0.08) * n1.at(v(p[0] * 1.6, p[1] * 1.6, p[2] * 1.6)));
            smax(smax(body, ends, 0.2), -chop, cfg.pick(0.1, 0.4)) * 0.8
        }
    };
    let m = 3.9;
    (Box::new(Func(func_, a.min(b) - V3::splat(m), a.max(b) + V3::splat(m))), a, ax, sd, up, l)
}

/// Short wing, half raised: the arm, a row of quills and two rows of coverts on each face.
fn wing(cfg: &Cfg, f: &mut Field, sx: f64, sh: V3) {
    let s = v(sx * 0.9, 0.12, 0.42).unit();
    let c = v(sx * 0.12, 0.8, -0.6);
    let c = (c - s * c.dot(s)).unit();
    let n = s.cross(c) * sx;
    let w = |a: f64, b: f64, o: f64| sh + s * a + c * b + n * o;
    let d = |deg: f64| s * deg.to_radians().cos() + c * deg.to_radians().sin();
    f.add(Cone(w(-1.5, 0.6, 0.0), w(3.4, 1.2, 0.0), 1.9, 1.25), 1.0);
    f.add(Cone(w(3.4, 1.2, 0.0), w(8.2, 0.0, 0.0), 1.25, 0.75), 0.5);
    f.add(Ellipsoid(w(3.6, 1.7, 0.0), v(4.4, 1.9, 0.7), M3([s, c, n])), 0.6);
    let bar = cfg.pick(0.06, 0.0);
    for i in 0..10 {
        let u = i as f64 / 9.0;
        f.add(
            roc::Feather::new(
                w(8.2 - 7.4 * u, 0.4, -0.1 + 0.2 * (i % 2) as f64),
                d(8.0 + 84.0 * u.powf(0.85)),
                n,
                8.8 - 1.6 * u,
                0.95 + 0.1 * u,
                cfg.pick(0.36, 0.52),
                -0.07,
                0.0,
                0.35,
                bar,
            ),
            0.06,
        );
    }
    for face in [1.0, -1.0] {
        for (l, o, m, b0) in [(4.0, 0.5, 9, 0.4), (2.5, 0.85, 9, -0.3)] {
            for i in 0..m {
                let u = i as f64 / (m as f64 - 1.0);
                f.add(
                    roc::Feather::new(
                        w(8.0 - 7.6 * u, b0 + 0.5 * (PI * u).sin(), face * o),
                        d(24.0 + 68.0 * u),
                        n * face,
                        l,
                        0.85,
                        cfg.pick(0.34, 0.48),
                        -0.03,
                        0.0,
                        0.2,
                        bar,
                    ),
                    0.08,
                );
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 8415;
    let dd = DIAM;
    let (r_b, top, r_top) = base_dims(dd);
    let h = cfg.vox(0.16);
    let mut rng = Rng::new(seed);
    let pt = |x: f64, y: f64, z: f64| v(x, y, top + z);
    // ---- the bird, trunk of the body and neck first so the plumage probes meet nothing else
    let mut f = Field::new(v(-r_b, -r_b, top - 0.7), v(r_b, r_b, top + 57.0), h);
    let up = v(0.0, -0.3, 1.0);
    let body = Loft::new(
        &[
            [pt(0.0, 13.0, 25.4)[0], pt(0.0, 13.0, 25.4)[1], pt(0.0, 13.0, 25.4)[2], 1.7, 1.5, 1.5],
            [pt(0.0, 9.6, 25.0)[0], pt(0.0, 9.6, 25.0)[1], pt(0.0, 9.6, 25.0)[2], 3.9, 3.2, 3.6],
            [pt(0.0, 5.0, 24.8)[0], pt(0.0, 5.0, 24.8)[1], pt(0.0, 5.0, 24.8)[2], 5.6, 4.8, 5.2],
            [pt(0.0, 0.4, 25.8)[0], pt(0.0, 0.4, 25.8)[1], pt(0.0, 0.4, 25.8)[2], 5.9, 5.2, 5.6],
            [pt(0.0, -3.6, 28.0)[0], pt(0.0, -3.6, 28.0)[1], pt(0.0, -3.6, 28.0)[2], 4.6, 4.2, 4.6],
            [pt(0.0, -6.0, 31.0)[0], pt(0.0, -6.0, 31.0)[1], pt(0.0, -6.0, 31.0)[2], 3.3, 3.2, 3.4],
        ],
        Some(up),
        30,
    );
    f.add(body, 0.0);
    let nk = vec![pt(0.0, -2.6, 28.4), pt(0.0, -6.4, 32.4), pt(0.1, -7.0, 37.0), pt(0.5, -5.6, 41.4), pt(1.2, -6.2, 45.4)];
    f.add(
        Loft::new(
            &nk.iter().copied().zip([4.0, 3.35, 2.7, 2.35, 2.3]).map(|(q, r)| [q[0], q[1], q[2], r, r, r]).collect::<Vec<_>>(),
            None,
            26,
        )
        .cap(1.0),
        1.6,
    );
    let k = Local::new(pt(1.6, -7.8, 47.2), rot(0.0, 0.0, 20.0) * rot(16.0, 0.0, 0.0), 1.12);
    f.add(k.ell([0.0, 0.1, 0.2], [2.35, 3.0, 2.35]), 0.9);
    let axis = spline(
        &[pt(1.0, -5.9, 44.6), nk[3], nk[2], nk[1], pt(0.0, -2.2, 28.6), pt(0.0, 1.6, 25.8), pt(0.0, 6.0, 24.9), pt(0.0, 12.4, 25.2)],
        5,
    );
    let mut rows = (0..11).map(|i| [0.02 + 0.045 * i as f64, 11.0 + i as f64, 2.7, 0.8, 0.75, 0.16]).collect::<Vec<_>>();
    for i in 0..10 {
        rows.push([0.515 + 0.05 * i as f64, 23.0 - 2.0 * 0.0f64.max(i as f64 - 5.0), 3.6, 1.15, 0.35, 0.17]);
    }
    roc::plumage(cfg, &mut f, &axis, &rows, seed + 3, 12.0);
    // mantle: the rows above fan out over the bend of the neck and leave the nape and the back bare
    let mut spots = arange(43.0, 31.0, -1.5)
        .enumerate()
        .flat_map(|(i, z)| {
            arange(-70.0, 71.0, 28.0)
                .map(move |a| a + (14.0 * (i % 2) as f64))
                .map(|a| a.to_radians())
                .map(move |a| (pt(0.0, -6.2 + 0.5 * (z - 37.0).abs() / 5.0, z), v(0.75 * a.sin(), 0.9 * a.cos(), 0.25), v(0.0, 0.25, -1.0)))
        })
        .collect::<Vec<_>>();
    for (i, y) in arange(-2.4, 12.0, 1.55).enumerate() {
        for x in arange(-7.0, 7.1, 2.0).map(|a| a + (i % 2) as f64) {
            spots.push((pt(0.5 * x, y, 24.0), v(0.5 * x / 6.0, 0.0, 1.0), v(0.0, 1.0, -0.2)));
        }
    }
    let mut vanes = Vec::new();
    for (o, d, fl) in spots {
        let q = f.surface_point(o, d, 16.0);
        if let Some(q) = q {
            let nr = f.grad(q, 0.3).unit();
            let d = (fl - nr * fl.dot(nr)).unit();
            vanes.push(roc::Feather::new(
                q - nr * 0.05 - d * 0.7,
                d + nr * 0.17,
                nr,
                3.5 * rng.uniform(0.9, 1.1),
                1.1,
                cfg.pick(0.34, 0.45),
                -0.02,
                0.0,
                0.4,
                0.0,
            ));
        }
    }
    for vv in &vanes {
        f.add(vv, 0.1);
    }
    // legs: hip, knee, heel, ankle; the right foot is up on the trunk
    let legs = [
        (pt(3.4, 3.4, 22.6), pt(5.0, -1.0, 17.8), pt(5.2, 6.2, 11.4), pt(5.4, 2.6, 2.7)),
        (pt(-3.4, 2.4, 23.0), pt(-5.2, -5.2, 19.6), pt(-5.8, -1.6, 13.2), pt(-6.6, -9.8, 7.9)),
    ];
    for (sx, (hp, kn, hk, _)) in [1.0, -1.0].into_iter().zip(legs) {
        f.add(muscle(hp + v(0.0, 1.0, 1.2), kn, 3.0, 3.7, 0.72), 1.1);
        f.add(Cone(kn, hk, 2.5, 1.35), 0.8);
        f.add(muscle(kn, kn + (hk - kn) * 0.75, 2.2, 2.5, 0.6), 0.6);
        roc::plumage(
            cfg,
            &mut f,
            &[(hp + v(sx * 0.4, 0.0, 0.0)), ((hp + kn) / 2.0 + v(sx * 0.4, 0.0, 0.0)), kn],
            &[[0.35, 10.0, 3.0, 1.0, 0.4, 0.13], [0.62, 10.0, 3.0, 0.95, 0.4, 0.13]],
            (seed as f64 + 9.0 + sx) as u64,
            4.2,
        );
        roc::plumage(
            cfg,
            &mut f,
            &[kn, (kn + hk) / 2.0, hk],
            &[[0.12, 11.0, 3.0, 0.95, 0.5, 0.12], [0.4, 10.0, 2.9, 0.85, 0.6, 0.12], [0.66, 9.0, 2.9, 0.75, 0.8, 0.14]],
            (seed as f64 + 19.0 + sx) as u64,
            3.4,
        );
        let fwd = (((kn - hp) * 0.5 + (kn - hk) * 0.9) + v(0.0, -1.0, 0.0)).unit(); // the front of the knee, where the rows above miss
        let sd = fwd.cross(hk - kn).unit();
        let dn = sd.cross(fwd).unit();
        let dn = if dn.dot(hk - kn) > 0.0 { dn } else { -dn };
        for j in 0..4 {
            for i in 0..5 {
                let (a, b) = ((i as f64 - 2.0 + 0.5 * (j % 2) as f64) * 0.4, 0.75 - 0.5 * j as f64);
                let nr = (fwd * b.cos() * a.cos() + sd * a.sin() - dn * b.sin() * a.cos()).unit();
                let q = f.surface_point(kn, nr, 4.6);
                if let Some(q) = q {
                    let d = (dn - nr * dn.dot(nr)).unit();
                    f.add(
                        roc::Feather::new(
                            q - nr * 0.05 - d * 0.7,
                            d + nr * 0.13,
                            nr,
                            2.9 * rng.uniform(0.9, 1.1),
                            0.95,
                            cfg.pick(0.34, 0.45),
                            -0.03,
                            0.0,
                            0.45,
                            0.0,
                        ),
                        0.1,
                    );
                }
            }
        }
    }
    for sx in [-1.0, 1.0] {
        wing(cfg, &mut f, sx, pt(sx * 4.6, -0.6, 29.0));
    }
    let tail = pt(0.0, 12.0, 25.6);
    for (row, (n, l, w, el)) in [(9, 8.6, 1.2, 0.42), (8, 6.0, 1.1, 0.62)].into_iter().enumerate() {
        for i in 0..n {
            let a = ((i as f64 - (n as f64 - 1.0) / 2.0) * 11.5).to_radians();
            f.add(
                roc::Feather::new(
                    tail + v(0.3 * (i as f64 - (n as f64 - 1.0) / 2.0), -1.4, 0.18 * (i % 2) as f64 + 0.55 * row as f64),
                    v(a.sin(), a.cos(), el).unit(),
                    v(0.0, -0.45, 1.0),
                    l,
                    w,
                    cfg.pick(0.38, 0.54),
                    -0.05,
                    0.0,
                    0.3,
                    cfg.pick(0.06, 0.0),
                ),
                0.08,
            );
        }
    }
    for (row, (n, z, l)) in [(7, -2.2, 4.6), (6, -1.1, 5.2), (5, -0.1, 5.6)].into_iter().enumerate() {
        // coverts under the tail, closing the end of the rump
        for i in 0..n {
            let a = ((i as f64 - (n as f64 - 1.0) / 2.0) * 17.0).to_radians();
            f.add(
                roc::Feather::new(
                    tail + v(2.6 * a.sin(), -2.2, z + 0.5 * a.cos()),
                    v(0.8 * a.sin(), 1.0, 0.05 + 0.1 * row as f64).unit(),
                    v(0.6 * a.sin(), 0.1, -1.0),
                    l,
                    1.15,
                    cfg.pick(0.36, 0.5),
                    -0.04,
                    0.0,
                    0.35,
                    0.0,
                ),
                0.12,
            );
        }
    }
    // ---- the head: brow, eye, nostril and the axe
    let lo_ =
        outline(&[[1.0, -0.9], [-2.4, -2.0], [-5.4, -4.2], [-7.4, -6.2], [-6.4, -6.9], [-3.4, -5.6], [-0.6, -3.6], [1.4, -2.2]], 8, &[3]);
    f.add(Axe::new(&k, &lo_, [16, 25], 1.2, cfg.pick(0.34, 0.5), 0.35), 0.35);
    for (a, b, r) in [(v(0.0, -0.6, -1.3), v(0.0, -3.2, -2.3), 0.6), (v(0.0, -3.2, -2.3), v(0.0, -5.2, -3.4), 0.45)] {
        f.add(k.cone(a.0, b.0, r, r * 0.85), 0.1); // tongue
    }
    let pts = vec![
        [0.8, 2.3],
        [-2.6, 3.0],
        [-5.6, 3.0],
        [-8.6, 4.4],
        [-10.4, 1.4],
        [-11.0, -2.0],
        [-10.0, -6.6],
        [-8.4, -3.4],
        [-5.6, -1.2],
        [-2.6, -0.7],
        [0.8, -0.6],
    ];
    let ax_ = outline(&pts, 8, &[3, 6]);
    f.add(Axe::new(&k, &ax_, [24, 48], 1.55, cfg.pick(0.3, 0.5), 0.3), 0.35);
    for (t, r) in [(0.3, 0.42), (0.52, 0.55), (0.8, 0.36)] {
        // nicks in the edge
        let [y, z] = ax_[24 + (24.0 * t) as usize];
        f.sub(k.cone([-1.0, y - 0.1, z], [1.0, y - 0.1, z], r, r), 0.05);
    }
    f.add(k.ell([0.0, -1.6, 1.7], [1.35, 2.2, 1.25]), 0.5); // the horny shield where the beak meets the skull
    for sx in [-1.0, 1.0] {
        f.sub(k.ell([sx * 2.1, -0.9, 0.7], [0.7, 1.0, 0.85]), 0.15);
        f.add(k.sphere([sx * 1.72, -0.95, 0.65], 0.82), 0.02);
        f.sub(k.sphere([sx * 2.55, -1.2, 0.65], 0.26), 0.03);
        f.add(
            cord(
                &[v(sx * 1.0, -3.2, 1.25), v(sx * 1.9, -1.7, 1.75), v(sx * 2.2, 0.4, 1.95), v(sx * 1.9, 1.8, 2.3)]
                    .into_iter()
                    .map(|q| k.at(q))
                    .collect::<Vec<_>>(),
                &[0.4, 0.55, 0.55, 0.4],
            ),
            0.15,
        );
        f.sub(k.ell_r([sx * 1.35, -3.5, 1.3], [0.5, 0.7, 0.28], rot(20.0, 0.0, 0.0)), 0.05);
        for i in 0..4 {
            // whiskers of feathers behind the gape
            f.add(
                roc::Feather::new(
                    k.p(sx * 1.7, 0.2 + 0.3 * i as f64, -0.2 - 0.6 * i as f64),
                    k.r * v(sx * 0.3, 0.9, -0.55).unit(),
                    k.r * v(sx * 1.0, 0.0, 0.1).unit(),
                    3.2,
                    0.7,
                    cfg.pick(0.34, 0.5),
                    0.0,
                    0.0,
                    0.8,
                    0.0,
                ),
                0.12,
            );
        }
    }
    for (z, n) in [(1.4, 4), (0.4, 5), (-0.7, 6), (-1.8, 6)] {
        // the back of the skull, running into the hackles
        for i in 0..n {
            let a = ((i as f64 - (n as f64 - 1.0) / 2.0) * 34.0).to_radians();
            let nr = v(a.sin(), 0.9 * a.cos(), 0.25 + 0.2 * z).unit();
            let q = f.surface_point(k.p(0.0, 0.3, z * 0.8), k.r * nr, 4.5);
            if let Some(q) = q {
                let nr = k.r * nr;
                let d = (v(0.0, 0.0, -1.0) + nr * nr[2]).unit();
                f.add(
                    roc::Feather::new(q - nr * 0.05 - d * 0.6, d + nr * 0.2, nr, 3.0, 0.95, cfg.pick(0.34, 0.45), 0.0, 0.0, 0.6, 0.0),
                    0.1,
                );
            }
        }
    }
    for (i, (x, z, l, el)) in [
        (0.0, 2.2, 7.6, 48.0),
        (-0.8, 2.1, 6.8, 38.0),
        (0.8, 2.1, 6.8, 38.0),
        (-1.4, 1.6, 5.8, 24.0),
        (1.4, 1.6, 5.8, 24.0),
        (0.0, 1.9, 6.4, 22.0),
        (-1.9, 0.8, 4.8, 8.0),
        (1.9, 0.8, 4.8, 8.0),
    ]
    .into_iter()
    .enumerate()
    {
        let d = k.r * v(x * 0.32, f64::to_radians(el).cos(), f64::to_radians(el).sin()).unit();
        f.add(
            roc::Feather::new(
                k.p(x, 0.4 + 0.8 * f64::from(i == 5), z - 0.5),
                d,
                k.r * v(x * 0.6, -0.6, 1.0).unit(),
                l,
                0.9,
                cfg.pick(0.38, 0.52),
                -0.12,
                0.0,
                0.6,
                0.0,
            ),
            0.15,
        );
    }
    let head_top = k.p(0.0, 0.2, 2.55)[2] - top; // -> info

    // ---- the trunk, chips, a cut sapling and a split shield
    let (log, a0, lax, lsd, lup, l) = trunk(cfg, top, seed);
    f.add(log, 0.12);
    let cut = a0 + lax * CUT * l;
    for _ in 0..6 {
        // splinters standing in the cut
        let s_ = rng.choice(&[-1.0, 1.0]);
        let o = cut + lax * s_ * rng.uniform(0.9, 2.4) + lsd * rng.uniform(-2.0, 2.0);
        let o = o + lup * (0.5 * (o - cut).dot(lax).abs() - 1.7);
        f.add(
            Cone(
                o - lup * 0.6,
                o + (lup + lax * s_ * -0.35 + lsd * rng.uniform(-0.4, 0.4)).unit() * rng.uniform(1.0, 2.0),
                cfg.pick(0.45, 0.6),
                cfg.pick(0.24, 0.55),
            ),
            0.08,
        );
    }
    for (x, y, yaw) in
        [(8.6, -19.0, 20.0), (3.0, -18.6, 70.0), (12.0, -6.4, -30.0), (6.4, -5.6, 10.0), (16.6, -4.4, 60.0), (-1.0, -17.4, -45.0)]
    {
        // chips
        f.add(Cuboid(pt(x, y, 0.6), v(1.6, 0.85, 0.5), 0.12, rot(rng.uniform(-12.0, 12.0), rng.uniform(-10.0, 10.0), yaw)), 0.15);
    }
    f.add(Cone(pt(-15.0, -1.0, 6.4), pt(-15.6, -2.4, 0.4), 0.9, 1.25), 0.1); // sapling, sliced at a slant
    f.sub(Cuboid(pt(-14.6, -0.8, 7.4), v(3.0, 3.0, 1.5), 0.0, rot(28.0, 24.0, 0.0)), 0.04);
    for t in 0..4 {
        let a = 1.4 * t as f64 + 0.4;
        f.add(Cone(pt(-15.6, -2.4, 0.9), pt(-15.6 + 2.6 * a.cos(), -2.4 + 2.6 * a.sin(), 0.2), 0.75, 0.45), 0.3);
    }
    f.add(Cone(pt(-15.2, -1.6, 4.0), pt(-17.8, -0.6, 6.4), 0.55, cfg.pick(0.36, 0.5)), 0.15);
    for (s_, c, rm) in [(-1.0, pt(12.6, 13.0, 1.4), rot(9.0, -10.0, 24.0)), (1.0, pt(16.6, 10.0, 1.2), rot(-6.0, 12.0, 40.0))] {
        // split shield
        let qq = Local::new(c, rm, 1.0);
        let half = |p: V3| shield(cfg, p, &qq, s_);
        f.add(Func(half, c - V3::splat(5.2), c + V3::splat(5.2)), 0.06);
    }
    for (x, y, r) in [(-12.0, 14.6, 1.5), (-9.2, 17.2, 1.0), (1.0, 19.6, 1.2), (20.4, -1.0, 1.0), (-19.6, 6.4, 1.2), (-1.0, 11.6, 0.9)] {
        f.add(Ellipsoid(pt(x, y, 0.5), v(r * 1.2, r, r * 0.75), rot(0.0, 8.0, 31.0 * x)), 0.15);
    }
    // ---- shanks and feet, on whatever lies below them
    for (sx, (_, _, hk, an)) in [1.0, -1.0].into_iter().zip(legs) {
        f.add(Sphere(hk, 1.55), 0.4);
        f.add(Cone(hk, an, 1.45, 1.2), 0.4);
        let fr = (an - hk).cross(v(0.0, -1.0, 0.0)).cross(an - hk).unit();
        let m = if cfg.fdm { 6 } else { 9 };
        for j in 0..m {
            let q = hk + (an - hk) * (0.12 + 0.8 * j as f64 / (m as f64 - 1.0));
            f.add(Ellipsoid(q + fr * 0.72, v(1.0, 0.8, 0.5), M3::ID), 0.08);
        }
        let ops = roc::foot(cfg, &mut f, an, if sx < 0.0 { -8.0 } else { 10.0 }, 5.0, an[2] - 0.3);
        f.apply_ops(&ops);
    }
    // ---- keep to the base
    f.map(|p, d| d.max(top - 0.6 - p[2]));
    f.map(|p, d| {
        let rad = (p[0] * p[0] + p[1] * p[1]).sqrt();
        d.max(if p[2] < top + 0.4 { rad - (r_top - 0.2) } else { rad - (r_b - 0.1) })
    });
    f.map(|_, d| d - cfg.pick(0.02, 0.05));
    f.fill_voids();
    let base = textured_base(dd, Style::Earth, seed, cfg)?;
    let all = base.union(&f.to_solid()?);
    let solid = largest(all);
    Ok(Built { pieces: vec![("", solid)], info: vec![("head_top", head_top)] })
}

/// One half of a round plank shield with an iron rim, split along a ragged line.
fn shield(cfg: &Cfg, p: V3, q: &Local, side: f64) -> f64 {
    let d = v(p[0] - q.c[0], p[1] - q.c[1], p[2] - q.c[2]);
    let x = (0..3).map(|i| q.r.0[0][i] * d[i]).sum::<f64>();
    let y = (0..3).map(|i| q.r.0[1][i] * d[i]).sum::<f64>();
    let z = (0..3).map(|i| q.r.0[2][i] * d[i]).sum::<f64>();
    let r = x.hypot(y);
    let face = (r - 4.6).max(z.abs() - cfg.pick(0.42, 0.55) + 0.14 * (1.0 - (modulo(x, 1.5) - 0.75).abs() / 0.14).clamp(0.0, 1.0));
    let rim = ((r - 4.3).abs() - 0.42).max(z.abs() - 0.68);
    let boss = (x * x + y * y + (z * 1.4).powi(2)).sqrt() - 1.35;
    let d = face.min(rim).min(boss);
    d.max(-side * (x + 0.35 * (2.3 * y).sin() + 0.2 * (5.9 * y).sin()) + 0.25) * 0.8
}
