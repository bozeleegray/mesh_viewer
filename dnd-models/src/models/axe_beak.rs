//! Axe Beak, Large, 50 mm base: the tall, flightless, bad-tempered bird of the plains, come back to its nest.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::figure;
use crate::geom::M3;
use crate::geom::V3;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::common;
use crate::kits::human::Pchip;
use crate::kits::monster::loft::Loft;
use crate::kits::monster::loft::cord;
use crate::kits::monster::loft::muscle;
use crate::kits::monster::roc;
use crate::kits::monster::yokai::finish;
use crate::kits::monster::yokai::ground;
use crate::kits::monster::yokai::lay;
use crate::kits::monster::yokai::new_field;
use crate::kits::skirmisher::head_ops;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Prim;
use crate::sdf::Sphere;
use crate::sdf::smax;
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 50.0;
const NEST: V3 = v(12.6, 11.4, 0.0);
static SACK: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(vec![-4.6, -4.3, -3.6, -2.0, 0.5, 2.2, 3.0, 4.6], vec![0.3, 1.5, 2.6, 3.4, 3.3, 2.3, 1.6, 2.5]));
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
                let q = self.k.p(v(x, y, z));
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

/// Feather lying on the surface at q, running along d.
#[allow(clippy::too_many_arguments)]
fn vane(f: &Field, q: V3, d: V3, l: f64, w: f64, lift: f64, point: f64, t: f64, sink: f64) -> roc::Feather {
    let nr = roc::normal(f, q);
    let d = (d - nr * d.dot(nr)).unit();
    roc::Feather::new(q - nr * 0.05 - d * l * sink, d + nr * lift, nr, l, w, t, -0.02, 0.0, point, 0.0)
}

/// Stubby wing thrown up and back: the arm, seven quills and two rows of coverts on each face.
fn wing(cfg: &Cfg, f: &mut Field, sx: f64, sh: V3) {
    let s = v(sx * 0.8, 0.42, 0.5).unit();
    let c = v(sx * 0.1, 0.8, -0.55);
    let c = (c - s * c.dot(s)).unit();
    let n = s.cross(c) * sx;
    let w = |a: f64, b: f64, o: f64| sh + s * a + c * b + n * o;
    let d = |deg: f64| s * deg.to_radians().cos() + c * deg.to_radians().sin();
    f.add(Cone(w(-1.2, 0.5, 0.0), w(2.4, 0.8, 0.0), 1.5, 1.0), 0.9);
    f.add(Cone(w(2.4, 0.8, 0.0), w(5.6, 0.0, 0.0), 1.0, 0.65), 0.4);
    f.add(Ellipsoid(w(2.4, 1.2, 0.0), v(3.2, 1.5, 0.65), M3([s, c, n])), 0.5);
    for (a, b) in [(0.2, -0.3), (1.5, -0.5), (2.8, -0.35), (0.6, 0.8), (2.0, 0.8), (3.8, -0.2)] {
        // over the shoulder
        for face in [1.0, -1.0] {
            let q = f.surface_point(w(a, b, 0.0), n * face, 3.0);
            if let Some(q) = q {
                f.add(vane(f, q, c + s * 0.25, 2.3, 0.75, 0.14, 0.45, cfg.pick(0.33, 0.46), 0.2), 0.1);
            }
        }
    }
    let m = cfg.choose(8, 6);
    for i in 0..m {
        let u = i as f64 / (m as f64 - 1.0);
        f.add(
            roc::Feather::new(
                w(5.6 - 5.0 * u, 0.3, -0.1 + 0.2 * (i % 2) as f64),
                d(6.0 + 80.0 * u.powf(0.85)),
                n,
                6.4 - 1.2 * u,
                0.85 + 0.1 * u,
                cfg.pick(0.36, 0.52),
                -0.08,
                0.0,
                0.4,
                cfg.pick(0.06, 0.0),
            ),
            0.06,
        );
    }
    for face in [1.0, -1.0] {
        for (l, o, m, b0) in [(3.0, 0.45, 6, 0.3), (2.0, 0.75, 6, -0.2)] {
            for i in 0..m {
                let u = i as f64 / (m as f64 - 1.0);
                f.add(
                    roc::Feather::new(
                        w(5.4 - 5.2 * u, b0 + 0.4 * (PI * u).sin(), face * o),
                        d(22.0 + 66.0 * u),
                        n * face,
                        l,
                        0.75,
                        cfg.pick(0.34, 0.48),
                        -0.03,
                        0.0,
                        0.3,
                        0.0,
                    ),
                    0.08,
                );
            }
        }
    }
}

/// The bird. Returns its legs (side, joints) and the height of its casque.
fn bird(cfg: &Cfg, f: &mut Field, rng: &mut Rng, seed: u64) -> ([(f64, [V3; 4]); 2], f64) {
    let t = cfg.pick(0.34, 0.5);
    // trunk and neck: back pitched forward, neck thrown out and down
    let up = v(0.0, -0.2, 1.0);
    f.add(
        Loft::new(
            &vec![
                {
                    let q0 = v(0.0, 14.6, 25.6);
                    [q0[0], q0[1], q0[2], 1.4, 1.3, 1.3]
                },
                {
                    let q0 = v(0.0, 11.6, 24.4);
                    [q0[0], q0[1], q0[2], 3.2, 2.8, 3.0]
                },
                {
                    let q0 = v(0.0, 7.4, 22.8);
                    [q0[0], q0[1], q0[2], 4.6, 4.2, 4.5]
                },
                {
                    let q0 = v(0.0, 3.0, 22.0);
                    [q0[0], q0[1], q0[2], 4.8, 4.5, 4.9]
                },
                {
                    let q0 = v(0.0, -0.8, 22.8);
                    [q0[0], q0[1], q0[2], 3.8, 3.7, 4.2]
                },
                {
                    let q0 = v(0.0, -3.4, 24.6);
                    [q0[0], q0[1], q0[2], 2.9, 2.9, 3.2]
                },
            ],
            Some(up),
            30,
        ),
        0.0,
    );
    let nk = vec![v(0.0, -0.8, 23.4), v(0.0, -4.2, 26.6), v(0.0, -6.6, 30.0), v(0.1, -9.8, 31.8), v(0.9, -12.8, 30.4)];
    f.add(
        Loft::new(
            &nk.iter().copied().zip([3.4, 2.75, 2.2, 1.95, 1.95]).map(|(q, r)| [q[0], q[1], q[2], r, r, r]).collect::<Vec<_>>(),
            None,
            28,
        )
        .cap(1.0),
        1.4,
    );
    let k = Local { c: v(1.4, -13.9, 28.9), r: rot(0.0, 0.0, 36.0) * rot(38.0, 0.0, 0.0), s: 0.98 };
    f.add(k.ball(v(0.0, 0.1, 0.2), v(2.15, 2.9, 2.2)), 0.8);
    // plumage
    let axis =
        spline(&[nk[4], nk[3], nk[2], nk[1], v(0.0, -0.4, 23.0), v(0.0, 3.4, 22.2), v(0.0, 8.0, 22.9), v(0.0, 14.0, 25.2)], 5);
    let rows = (0..10).map(|i| [0.03 + 0.046 * i as f64, 10.0 + (i / 2) as f64, 2.4, 0.75, 0.75, 0.16]).collect::<Vec<_>>();
    roc::plumage(cfg, f, &axis, &rows, seed + 3, 9.0);
    // body: long plumes that hang down the flanks and stream back, shaggier towards the rump
    let mut vanes = Vec::new();
    for (j, y) in common::arange(-4.0, 13.6, 1.35).enumerate() {
        for a in common::arange(-168.0, 169.0, cfg.pick(24.0, 28.0)).map(|w| (w + 12.0 * (j % 2) as f64).to_radians()) {
            let c = v(0.0, y, 22.4 + 0.02 * (y - 3.0).powi(2));
            let Some(q) = f.surface_point(c, v(a.sin(), -0.05, a.cos()), 9.0) else { continue };
            if q[1] < -7.0 {
                continue;
            }
            let side = a.sin().abs();
            let l = 4.4 * rng.uniform(0.85, 1.2) * if a.cos() > -0.6 { 1.0 } else { 0.8 };
            vanes.push(vane(f, q, v(0.1 * a.sin(), 1.0, -0.15 - 0.75 * side), l, 0.85, 0.12, 0.6, t, 0.2));
        }
    }
    for z in [23.6, 22.2, 20.8, 19.4] {
        // the breast, between the neck and the rows above
        let turn = if z == 22.2 || z == 19.4 { 8.0 } else { 0.0 };
        for a in common::arange(-64.0, 65.0, 16.0).map(|w| (w + turn).to_radians()) {
            if let Some(q) = f.surface_point(v(0.0, -0.6, z), v(a.sin(), -a.cos(), 0.0), 7.0) {
                vanes.push(vane(f, q, v(0.3 * a.sin(), 0.35, -1.0), 3.2 * rng.uniform(0.9, 1.15), 0.85, 0.13, 0.6, t, 0.2));
            }
        }
    }
    for vv in &vanes {
        f.add(vv, 0.1);
    }
    // legs: hip, knee, heel, ankle. The left stands, the right is stamped on the goblin
    let legs = [
        (1.0, [v(2.8, 5.0, 20.6), v(4.3, 0.6, 15.8), v(4.6, 7.6, 10.2), v(4.6, 2.6, 2.5)]),
        (-1.0, [v(-2.8, 3.6, 21.0), v(-4.4, -4.2, 18.4), v(-4.4, -0.6, 12.6), v(-3.2, -8.8, 6.9)]),
    ];
    for (sx, [hp, kn, hk, _]) in legs {
        f.add(muscle(hp + v(0.0, 0.8, 1.0), kn, 2.4, 3.1, 0.72), 1.0);
        f.add(Cone(kn, hk, 2.0, 1.05), 0.7);
        f.add(muscle(kn, kn + (hk - kn) * 0.75, 1.75, 2.0, 0.6), 0.5);
        let off = v(sx * 0.3, 0.0, 0.0);
        let rows = [[0.35, 9.0, 2.8, 0.85, 0.5, 0.13], [0.62, 9.0, 2.8, 0.8, 0.5, 0.13]];
        roc::plumage(cfg, f, &[hp + off, (hp + kn) / 2.0 + off, kn], &rows, (seed as i64 + 9 + sx as i64) as u64, 3.6);
        let rows = [[0.12, 10.0, 2.7, 0.8, 0.6, 0.12], [0.4, 9.0, 2.6, 0.75, 0.6, 0.12], [0.66, 8.0, 2.5, 0.65, 0.8, 0.14]];
        roc::plumage(cfg, f, &[kn, (kn + hk) / 2.0, hk], &rows, (seed as i64 + 19 + sx as i64) as u64, 2.9);
        let fwd = ((kn - hp) * 0.5 + (kn - hk) * 0.9).unit(); // the front of the knee, where the rows miss
        let sd = fwd.cross(hk - kn).unit();
        let dn = sd.cross(fwd).unit();
        let dn = if dn.dot(hk - kn) > 0.0 { dn } else { -dn };
        for j in 0..4 {
            for i in 0..5 {
                let (a, b) = ((i as f64 - 2.0 + 0.5 * (j % 2) as f64) * 0.42, 0.75 - 0.5 * j as f64);
                let q = f.surface_point(kn, (fwd * b.cos() * a.cos() + sd * a.sin() - dn * b.sin() * a.cos()).unit(), 3.8);
                if let Some(q) = q {
                    f.add(vane(f, q, dn, 2.5 * rng.uniform(0.9, 1.1), 0.8, 0.13, 0.5, t, 0.28), 0.1);
                }
            }
        }
    }
    for sx in [-1.0, 1.0] {
        wing(cfg, f, sx, v(sx * 3.7, 0.0, 24.6));
    }
    // tail cocked up, coverts closing the rump under it
    let tail = v(0.0, 13.4, 25.6);
    for (row, (n, l, w, el)) in [(9, 8.0, 1.05, 0.75), (8, 5.6, 1.0, 1.0)].into_iter().enumerate() {
        for i in 0..n {
            let a = ((i as f64 - (n as f64 - 1.0) / 2.0) * 12.5).to_radians();
            let off = i as f64 - (n as f64 - 1.0) / 2.0;
            f.add(
                roc::Feather::new(
                    tail + v(0.26 * off, -1.0 - 0.5 * row as f64, 0.16 * (i % 2) as f64 + 0.3 * row as f64),
                    v(a.sin(), a.cos() * 0.85, el).unit(),
                    v(0.0, -0.8, 1.0),
                    l,
                    w,
                    cfg.pick(0.38, 0.54),
                    -0.08,
                    0.0,
                    0.35,
                    cfg.pick(0.06, 0.0),
                ),
                0.08,
            );
        }
    }
    for (row, (n, z, l)) in [(7, -2.0, 4.0), (6, -1.0, 4.6), (5, 0.0, 5.0)].into_iter().enumerate() {
        for i in 0..n {
            let a = ((i as f64 - (n as f64 - 1.0) / 2.0) * 17.0).to_radians();
            f.add(
                roc::Feather::new(
                    tail + v(2.1 * a.sin(), -2.0, z + 0.4 * a.cos()),
                    v(0.8 * a.sin(), 0.9, 0.1 + 0.25 * row as f64).unit(),
                    v(0.6 * a.sin(), 0.3, -1.0),
                    l,
                    1.0,
                    cfg.pick(0.36, 0.5),
                    -0.04,
                    0.0,
                    0.45,
                    0.0,
                ),
                0.12,
            );
        }
    }
    let head_top = head(cfg, f, k);
    (legs, head_top)
}

/// The head in the frame k. Returns the top of the casque.
fn head(cfg: &Cfg, f: &mut Field, k: Local) -> f64 {
    let lo = [[1.0, -0.9], [-2.2, -2.6], [-4.6, -5.2], [-6.2, -7.4], [-5.2, -7.9], [-2.6, -6.0], [-0.4, -3.9], [1.4, -2.2]];
    f.add(Axe::new(&k, &outline(&lo, 8, &[3]), [16, 25], 1.1, cfg.pick(0.36, 0.6), 0.35), 0.35);
    for (a, b, r) in [(v(0.0, -0.5, -1.4), v(0.0, -2.8, -2.9), 0.55), (v(0.0, -2.8, -2.9), v(0.0, -4.6, -3.9), 0.42)] {
        f.add(k.cone(a, b, r, r * 0.85), 0.1); // tongue
    }
    let pts = [
        [0.8, 2.2],
        [-2.6, 2.7],
        [-5.4, 2.4],
        [-8.0, 3.2],
        [-9.8, 0.8],
        [-10.4, -2.2],
        [-9.8, -6.2],
        [-8.0, -3.2],
        [-5.4, -1.2],
        [-2.6, -0.6],
        [0.8, -0.6],
    ];
    let edge = outline(&pts, 8, &[3, 6]);
    f.add(Axe::new(&k, &edge, [24, 48], 1.4, cfg.pick(0.32, 0.58), 0.3), 0.35);
    for (t, r) in [(0.36, 0.4), (0.62, 0.5)] {
        // nicks in the edge
        let [y, z] = edge[24 + (24.0 * t) as usize];
        f.sub(k.cone(v(-1.0, y - 0.1, z), v(1.0, y - 0.1, z), r, r), 0.05);
    }
    // casque: a low horn ridge from the beak over the crown
    f.add(
        Loft::new(
            &[(v(0.0, -4.2, 2.2), 0.7), (v(0.0, -1.8, 2.9), 1.0), (v(0.0, 0.6, 3.0), 1.15), (v(0.0, 2.6, 2.6), 0.8)]
                .into_iter()
                .map(|(q, a)| {
                    let q0 = k.p(q);
                    [q0[0], q0[1], q0[2], 0.6 * a, a, a]
                })
                .collect::<Vec<_>>(),
            Some(k.r * v(0.0, 0.0, 1.0)),
            16,
        ),
        0.3,
    );
    for sx in [-1.0, 1.0] {
        f.sub(k.ball(v(sx * 1.95, -0.9, 0.6), v(0.65, 0.95, 0.8)), 0.15);
        f.add(k.sphere(v(sx * 1.58, -0.95, 0.55), 0.78), 0.02);
        f.sub(k.sphere(v(sx * 2.38, -1.2, 0.5), 0.25), 0.03);
        f.add(
            cord(
                &[(sx * 0.9, -3.2, 1.0), (sx * 1.8, -1.7, 1.45), (sx * 2.1, 0.4, 1.8), (sx * 1.7, 1.9, 2.1)]
                    .into_iter()
                    .map(|q| k.p(v(q.0, q.1, q.2)))
                    .collect::<Vec<_>>(),
                &[0.4, 0.52, 0.5, 0.4],
            ),
            0.15,
        );
        f.sub(k.ell(v(sx * 1.25, -3.6, 1.2), v(0.5, 0.7, 0.26), rot(20.0, 0.0, 0.0)), 0.05);
        for i in 0..4 {
            let i = i as f64;
            f.add(
                roc::Feather::new(
                    k.p(v(sx * 1.55, 0.3 + 0.35 * i, -0.2 - 0.55 * i)),
                    k.r * v(sx * 0.25, 0.95, -0.4).unit(),
                    k.r * v(sx, 0.0, 0.1).unit(),
                    3.0,
                    0.65,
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
    // mane: feathers standing up along the nape
    for i in 0..7 {
        let sides: &[f64] = if i % 2 != 0 { &[-1.0, 1.0] } else { &[0.0] };
        for &s in sides {
            let mut o = k.p(v(s * 0.8, 1.6, 0.9)) * (1.0 - i as f64 / 6.0) + v(0.2 + s * 0.6, -5.6, 30.6) * (i as f64 / 6.0);
            o[2] += 1.4 * (PI * i as f64 / 6.0).sin();
            if let Some(q) = f.surface_point(o, v(s * 0.3, 0.45, 1.0).unit(), 5.0) {
                f.add(
                    roc::Feather::new(
                        q - v(0.0, 0.2, 0.7),
                        v(s * 0.25, 1.0, 0.62 - 0.05 * i as f64).unit(),
                        v(s * 0.4, -0.6, 1.0),
                        4.6 - 0.25 * i as f64,
                        0.8,
                        cfg.pick(0.38, 0.52),
                        -0.12,
                        0.0,
                        0.6,
                        0.0,
                    ),
                    0.15,
                );
            }
        }
    }
    k.p(v(0.0, 0.6, 4.1))[2]
}

/// Clawed hand laid on the ground, fingers dug in.
fn hand(cfg: &Cfg, f: &mut Field, w: V3, fwd: V3, spread: f64) {
    let fwd = v(fwd[0], fwd[1], 0.0).unit();
    let s = v(0.0, 0.0, 1.0).cross(fwd);
    f.add(Ellipsoid(w + fwd * 0.6, v(0.8, 0.8, 0.5), M3::ID), 0.3);
    for &a in cfg.choose(&[-38.0_f64, -12.0, 14.0, 62.0][..], &[-36.0, 4.0, 58.0][..]) {
        let a = a.to_radians();
        let d = fwd * a.cos() + s * a.sin() * spread;
        let (k1, k2) = (w + d * 1.35 + v(0.0, 0.0, 0.35), w + d * 2.3 + v(0.0, 0.0, 0.05));
        f.add(Cone(w + d * 0.6, k1, cfg.pick(0.4, 0.54), cfg.pick(0.38, 0.52)), 0.1);
        f.add(Cone(k1, k2, cfg.pick(0.38, 0.52), cfg.pick(0.34, 0.5)), 0.06);
        f.add(Cone(k2, k2 + d * 0.65 + v(0.0, 0.0, -0.55), cfg.pick(0.3, 0.5), cfg.pick(0.2, 0.45)), 0.04);
    }
}

/// Flat on his belly under the foot, reaching after the egg.
fn goblin(cfg: &Cfg, f: &mut Field, seed: u64) -> Result<()> {
    let up = v(0.0, 0.0, 1.0);
    f.add(
        Loft::new(
            &vec![
                {
                    let q0 = v(-9.4, -9.2, 1.7);
                    [q0[0], q0[1], q0[2], 1.9, 1.5, 1.6]
                },
                {
                    let q0 = v(-7.0, -9.6, 2.0);
                    [q0[0], q0[1], q0[2], 2.3, 1.7, 1.9]
                },
                {
                    let q0 = v(-4.0, -10.6, 1.9);
                    [q0[0], q0[1], q0[2], 1.95, 1.3, 1.9]
                },
                {
                    let q0 = v(-1.0, -11.8, 2.4);
                    [q0[0], q0[1], q0[2], 2.6, 1.7, 2.2]
                },
                {
                    let q0 = v(1.6, -12.8, 3.0);
                    [q0[0], q0[1], q0[2], 2.3, 1.5, 1.8]
                },
                {
                    let q0 = v(3.0, -13.4, 3.6);
                    [q0[0], q0[1], q0[2], 1.2, 1.1, 1.1]
                },
            ],
            Some(up),
            26,
        ),
        0.0,
    );
    let c = v(5.2, -14.4, 4.7);
    f.add(cord(&[v(1.8, -12.8, 3.4), v(3.4, -13.5, 4.2), c], &[1.25, 1.1, 1.1]), 0.4);
    // jerkin: hem over the hips, belt, stitched seam down the spine
    let n1 = Noise3::new(1.1, seed);
    let c_ = *cfg;
    f.add(Func(move |p: V3| tunic(&c_, p) + 0.12 * n1.at(p), v(-9.6, -14.6, -0.3), v(3.0, -6.6, 5.0)), 0.06);
    let ax = v(8.0, -3.2, 0.0).unit();
    let sd = v(-ax[1], ax[0], 0.0);
    let belt = common::arange(-20.0, 201.0, 20.0)
        .map(|t| t.to_radians())
        .map(|a| v(-5.4, -10.1, 1.8) + sd * 2.6 * a.cos() + v(0.0, 0.0, 1.0) * 2.0 * a.sin())
        .collect::<Vec<_>>();
    f.add(cord(&belt, &vec![cfg.pick(0.38, 0.55); belt.len()]), 0.05);
    if !cfg.fdm {
        for u in linspace(0.0, 1.0, 5) {
            if let Some(q) = f.surface_point(v(0.2, -12.2, 2.0) * (1.0 - u) + v(2.0, -12.9, 2.6) * u, up, 5.0) {
                f.add(Cone(q - sd * 0.5, q + sd * 0.5 + ax * 0.25, 0.2, 0.2), 0.04);
            }
        }
    }
    // a pouch on the belt, its flap tied down, and a patch sewn over the hip
    let q = v(-5.6, -12.9, 1.7);
    f.add(Ellipsoid(q, v(1.15, 0.8, 1.15), rot(0.0, 0.0, -20.0)), 0.12);
    f.add(Ellipsoid(q + v(0.0, -0.12, 0.65), v(1.2, 0.9, 0.6), rot(0.0, 0.0, -20.0)), 0.04);
    f.add(Sphere(q + v(-0.25, -0.85, 0.25), cfg.pick(0.32, 0.5)), 0.05);
    if let Some(q) = f.surface_point(v(-7.4, -10.0, 2.0), v(0.0, -0.35, 1.0).unit(), 5.0) {
        f.add(Cuboid(q, v(0.95, 0.8, 0.28), 0.1, rot(18.0, 0.0, 12.0)), 0.06);
    }
    // arms: the left stretched after the egg, the right bent, clawing the ground
    for (sh, el, wr, fw) in [
        (v(1.2, -10.7, 2.8), v(5.8, -8.9, 1.9), v(10.0, -9.6, 0.95), v(1.0, -0.25, 0.0)),
        (v(0.4, -14.4, 2.6), v(0.6, -18.2, 1.9), v(4.0, -19.4, 0.95), v(1.0, -0.1, 0.0)),
    ] {
        f.add(Sphere(sh, 1.15), 0.5);
        f.add(cord(&[sh, (sh + el) / 2.0 + v(0.0, 0.0, 0.2), el], &[0.95, 0.9, 0.7]), 0.3);
        f.add(Sphere(el, 0.74), 0.15);
        f.add(cord(&[el, el * 0.6 + wr * 0.4, wr], &[0.72, 0.85, 0.52]), 0.15);
        hand(cfg, f, wr, fw, 1.0);
        let (a, b) = (el * 0.35 + wr * 0.65, wr);
        for u in linspace(0.0, 1.0, cfg.choose(4, 3)) {
            // rag wound round the forearm
            let q = a + (b - a) * u;
            let (d, e) = ((b - a).unit(), (b - a).cross(up).unit());
            let g = d.cross(e);
            f.add(
                cord(
                    &linspace(0.0, 2.0 * PI, 9)
                        .map(|t| q + (e * t.cos() + g * t.sin()) * (0.68 - 0.08 * u) + d * 0.1 * t)
                        .collect::<Vec<_>>(),
                    &vec![cfg.pick(0.24, 0.3); 9],
                ),
                0.06,
            );
        }
    }
    // legs: one flat, one kicking up from the knee
    for (hp, kn, an, mut toe) in [
        (v(-9.0, -10.6, 1.7), v(-13.2, -12.8, 1.3), v(-16.0, -10.6, 4.4), v(-0.35, 0.35, 0.87)),
        (v(-9.2, -8.2, 1.6), v(-13.8, -6.6, 1.2), v(-18.4, -5.6, 1.1), v(-1.0, 0.1, -0.12)),
    ] {
        f.add(cord(&[hp, (hp + kn) / 2.0 + v(0.0, 0.0, 0.25), kn], &[1.45, 1.25, 0.88]), 0.4);
        f.add(Sphere(kn, 0.92), 0.2);
        f.add(cord(&[kn, kn * 0.62 + an * 0.38 + v(0.0, 0.0, 0.15), an], &[0.85, 1.0, 0.58]), 0.2);
        toe = toe.unit();
        let sd2 = toe.cross(v(0.2, 0.9, 0.35)).unit();
        f.add(Sphere(an, 0.72), 0.2);
        f.add(Cone(an, an + toe * 1.7, 0.66, 0.78), 0.25);
        for j in [-1.0, 0.0, 1.0] {
            let r = an + toe * 1.8 + sd2 * 0.55 * j;
            f.add(Cone(r, r + toe * 1.05 + sd2 * 0.18 * j, cfg.pick(0.38, 0.52), cfg.pick(0.3, 0.48)), 0.08);
        }
    }
    let h = rot(0.0, 0.0, 52.0) * rot(-14.0, 0.0, 0.0) * rot(0.0, -8.0, 0.0);
    let (body, det, ears) = head_ops(cfg, c, h);
    f.apply_ops(&body);
    f.apply_ops(&det);
    f.apply_ops(&ears);
    Ok(())
}

/// Jerkin: a sleeve of hide round the trunk with a torn hem.
fn tunic(cfg: &Cfg, p: V3) -> f64 {
    let (a, b) = (v(-9.0, -9.2, 1.9), v(1.6, -12.8, 2.9));
    let ax = b - a;
    let l = ax.len();
    let ax = ax / l;
    let q = vec![p[0] - a[0], p[1] - a[1], p[2] - a[2]];
    let t = (0..3).map(|i| ax[i] * q[i]).sum::<f64>();
    let s = -ax[1] * q[0] + ax[0] * q[1];
    let u = q[2] - ax[2] * t;
    let ang = u.atan2(s);
    let k = vec![0.0, 2.2, 4.0, 5.4, 8.4, l];
    let rx = interp(t, &k, &[3.15, 2.95, 2.55, 2.6, 3.1, 2.7]);
    let rz = interp(t, &k, &[2.4, 2.3, 1.95, 1.9, 2.25, 1.9]);
    let d = ((s / rx).hypot(u / rz) - 1.0) * 1.8 + cfg.pick(0.2, 0.07) * (6.0 * ang + 0.9 * t + (0.8 * t).sin()).sin();
    let hem = 0.55 * (4.0 * ang + 1.0).sin() + 0.3 * (9.0 * ang).sin();
    smax(smax(d, hem - t, 0.2), t - l - 0.4, 0.4) * 0.75
}

/// Egg with its narrow end toward d, 2.3 x 3.1 mm radii at s = 1, freckled.
fn egg(f: &mut Field, c: V3, d: V3, s: f64) {
    let d = d.unit();
    let mut m = M3([d.cross(v(0.3, 0.2, 0.93)).unit(), V3::default(), d]);
    m.0[1] = m.0[2].cross(m.0[0]);
    f.add(Ellipsoid(c, v(2.1 * s, 2.1 * s, 2.3 * s), m), 0.05);
    f.add(Ellipsoid(c + d * 0.5 * s, v(1.75 * s, 1.75 * s, 2.5 * s), m), 0.6);
}

/// Broken bowl of eggshell: open towards M's third column, ragged edge at height keep.
fn shell(cfg: &Cfg, f: &mut Field, c: V3, m: M3, s: f64, keep: f64, seed: f64) {
    let w = cfg.pick(0.42, 0.62);
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let q = vec![p[0] - c[0], p[1] - c[1], p[2] - c[2]];
            let [x, y, z]: [f64; 3] = std::array::from_fn(|j| (0..3).map(|i| m.0[j][i] * q[i]).sum::<f64>());
            let a = y.atan2(x);
            let r = (x * x + y * y + (z * 0.84).powi(2)).sqrt();
            let saw = (modulo(a / (2.0 * PI) * cfg.choose(9, 6) as f64 + seed, 1.0) - 0.5).abs() * 2.0;
            smax((r - 2.1 * s).abs() - w, z - keep - 0.9 * saw, 0.06) * 0.8
        }
    };
    f.add(Func(fnfn, c - V3::splat(3.2 * s), c + V3::splat(3.2 * s)), 0.04);
}

fn nest(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let c = NEST;
    f.add(
        Func(
            move |p: V3| (((p[0] - c[0]).hypot(p[1] - c[1]) - 5.0).hypot(p[2] - 0.9) - 1.45) * 0.95,
            c - v(7.0, 7.0, 1.0),
            c + v(7.0, 7.0, 3.0),
        ),
        0.3,
    );
    f.add(Ellipsoid(c + v(0.0, 0.0, 0.1), v(5.0, 5.0, 0.8), M3::ID), 0.3);
    let m = cfg.choose(64, 34);
    for i in 0..m {
        // twigs wound round the rim, each slanting across its neighbours, some ends sticking out
        let (a, b) = (2.39996 * i as f64, rng.uniform(-25.0, 185.0).to_radians());
        let (span, tw, w) = (rng.uniform(0.28, 0.5), rng.uniform(-0.7, 0.7), rng.uniform(0.0, 0.55));
        let mut q: Vec<V3> = Vec::new();
        for vv in [-1.0_f64, -0.4, 0.3, 1.0] {
            let e = 1.5 + (if vv > 0.0 { w * vv.powi(4) } else { 0.1 * vv * vv });
            let r = 5.0 + e * (b + tw * vv).cos();
            q.push(c + v(r * (a + vv * span).cos(), r * (a + vv * span).sin(), 0.2_f64.max(0.9 + e * (b + tw * vv).sin())));
        }
        f.add(cord(&q, &vec![cfg.pick(0.32, 0.5); 4]), 0.04);
    }
    egg(f, c + v(-1.9, 1.7, 2.3), v(-0.3, 0.5, 0.8), 0.92);
    egg(f, c + v(2.0, 1.5, 2.3), v(0.6, 0.1, 0.8), 0.92);
    // the third egg hatching: a bowl of shell with the chick's head and one stub wing out of it
    let e = c + v(0.4, -2.0, 2.3);
    shell(cfg, f, e, rot(12.0, 0.0, 0.0), 1.0, 0.0, 0.3);
    f.add(Ellipsoid(e + v(0.0, 0.0, 0.2), v(1.75, 1.75, 1.9), M3::ID), 0.1);
    let hd = e + v(0.1, -0.5, 3.0);
    f.add(Cone(e + v(0.0, 0.0, 1.2), hd, 1.15, 1.0), 0.3);
    f.add(Sphere(hd + v(0.0, 0.0, 0.2), 1.45), 0.3);
    let cc = Local { c: hd + v(0.0, 0.0, 0.2), r: rot(0.0, 0.0, 30.0) * rot(-22.0, 0.0, 0.0), s: 1.0 };
    for (z0, z1, y1, r) in [(0.35, 0.75, -3.0, 0.5), (-0.5, -1.05, -2.5, 0.42)] {
        // gape, begging
        f.add(cc.cone(v(0.0, -0.9, z0), v(0.0, y1, z1), r * 1.15, cfg.pick(0.34, 0.5)), 0.1);
    }
    f.add(cc.cone(v(0.0, -2.6, 0.75), v(0.0, -3.0, 0.15), cfg.pick(0.4, 0.5), cfg.pick(0.28, 0.48)), 0.08);
    for sx in [-1.0, 1.0] {
        f.add(cc.sphere(v(sx * 1.05, -0.75, 0.45), 0.45), 0.02);
        f.add(cc.cone(v(sx * 1.3, 1.2, -2.0), v(sx * 2.6, 0.8, -1.2), 0.6, cfg.pick(0.36, 0.5)), 0.15);
    }
    for (x, y) in [(0.0, 0.2), (-0.5, 0.6), (0.5, 0.6)] {
        // down on the crown
        f.add(cc.cone(v(x, y, 1.1), v(x * 2.0, y + 0.7, 2.3), cfg.pick(0.38, 0.5), cfg.pick(0.26, 0.46)), 0.1);
    }
}

fn props(cfg: &Cfg, f: &mut Field, rng: &mut Rng, seed: u64) {
    let q = lay(f, 15.4, -11.0, 0.0, 9.0) + v(0.0, 0.0, 1.85);
    egg(f, q, v(0.85, -0.45, 0.18), 1.0);
    // knife dropped by the right hand
    let a = lay(f, 9.6, -18.8, 0.0, 9.0) + v(0.0, 0.0, 0.35);
    let d = v(0.86, 0.5, 0.0).unit();
    let rr = M3([d, v(0.0, 0.0, 1.0).cross(d), v(0.0, 0.0, 1.0)]);
    f.add(Cuboid(a + d * 2.1, v(2.1, 0.62, cfg.pick(0.36, 0.5)), 0.1, rr), 0.05);
    f.add(Cone(a + d * 4.0, a + d * 5.2 + rr.0[1] * 0.3, 0.45, cfg.pick(0.3, 0.5)), 0.1);
    f.add(Cuboid(a, v(0.35, 1.1, 0.5), 0.1, rr), 0.05);
    f.add(Cone(a, a - d * 1.9, 0.48, 0.55), 0.05);
    // sack on its side, mouth toward the viewer, and a smashed egg
    let s = v(-13.6, 4.2, 2.4);
    let n1 = Noise3::new(1.6, seed + 5);
    let md = v(-0.45, -0.85, -0.05).unit();
    let c_ = *cfg;
    f.add(Func(move |p: V3| sack(&c_, p, s, md) + 0.18 * n1.at(p), s - V3::splat(6.4), s + V3::splat(6.4)), 0.12);
    let e1 = md.cross(v(0.0, 0.0, 1.0)).unit();
    let ring = linspace(0.0, 2.0 * PI, 14)
        .map(|t| s + md * 3.0 + (e1 * t.cos() + v(0.0, 0.0, 1.0) * t.sin()) * 1.75)
        .collect::<Vec<_>>();
    f.add(cord(&ring, &vec![cfg.pick(0.34, 0.5); 14]), 0.05);
    let g = lay(f, -19.0, -2.2, 0.0, 9.0);
    f.add(Ellipsoid(g + v(0.0, 0.0, 0.05), v(2.9, 2.2, 0.4), M3::ID), 0.3); // the white, and the yolk in it
    f.add(Ellipsoid(g + v(0.6, -0.4, 0.45), v(0.95, 0.95, 0.6), M3::ID), 0.08);
    shell(cfg, f, g + v(-0.9, 1.5, 1.5), rot(48.0, -12.0, 0.0), 0.85, -0.2, 0.1);
    // stones and long grass
    for (x, y, r) in
        [(-6.0, 18.4, 1.9), (-8.8, 19.8, 1.2), (20.6, -4.2, 1.3), (-1.2, 21.0, 1.0), (-20.6, -9.6, 1.1), (6.4, 21.4, 1.1)]
    {
        f.add(Ellipsoid(v(x, y, 0.4), v(r * 1.2, r, r * 0.8), rot(6.0, 8.0, 31.0 * x)), 0.2);
    }
    for (x, y, n, l) in [
        (-16.6, 12.6, 9, 6.0),
        (-8.0, 15.6, 7, 4.6),
        (18.6, 2.0, 7, 4.8),
        (20.2, -10.0, 5, 3.6),
        (-3.0, -21.0, 6, 3.6),
        (-12.4, -18.6, 6, 4.0),
        (1.0, 15.0, 6, 4.0),
        (-20.6, 6.0, 6, 4.4),
    ] {
        let n = cfg.choose(n, n - 2);
        for i in 0..n {
            let a = 2.0 * PI * i as f64 / n as f64 + rng.uniform(-0.3, 0.3);
            let o = v(x + 0.7 * a.cos(), y + 0.7 * a.sin(), -0.2);
            let u = v(a.cos(), a.sin(), 0.0);
            let ll = l * rng.uniform(0.7, 1.1);
            let tilt = rng.uniform(0.25, 0.6);
            f.add(
                roc::Feather::new(
                    o,
                    (u * tilt + v(0.0, 0.0, 1.0)).unit(),
                    -u,
                    ll,
                    cfg.pick(0.58, 0.72),
                    cfg.pick(0.4, 0.58),
                    -0.18,
                    0.0,
                    cfg.pick(0.6, 0.4),
                    0.0,
                ),
                0.2,
            );
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2212;
    let (_, _, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(seed);
    let mut f = new_field(cfg, DIAM, 40.0, cfg.pick(0.118, 0.13));
    let (legs, head_top) = bird(cfg, &mut f, &mut rng, seed);
    f.add(ground(r_top, Style::Earth, seed, 0.0, 1.0), 0.1);
    nest(cfg, &mut f, &mut rng);
    goblin(cfg, &mut f, seed)?;
    props(cfg, &mut f, &mut rng, seed);
    for (sx, [_, _, hk, an]) in legs {
        f.add(Sphere(hk, 1.2), 0.35);
        f.add(Cone(hk, an, 1.12, 0.98), 0.35);
        let fr = (an - hk).cross(v(0.0, -1.0, 0.0)).cross(an - hk).unit();
        let m = cfg.choose(9, 6);
        for j in 0..m {
            let q = hk + (an - hk) * (0.12 + 0.8 * j as f64 / (m as f64 - 1.0));
            f.add(Ellipsoid(q + fr * 0.55, v(0.85, 0.68, 0.45), M3::ID), 0.08);
        }
        let toes = roc::foot(cfg, &mut f, an, if sx > 0.0 { 14.0 } else { 6.0 }, 4.6, an[2] + 0.2);
        f.apply_ops(&toes);
    }
    let shrink = cfg.pick(0.025, 0.06) as f32;
    f.d.iter_mut().for_each(|d| *d -= shrink);
    figure(finish(cfg, &mut f, DIAM, 0.004)?, &[("head_top", head_top)])
}

/// Slack sack lying on its side, gathered at a hollow mouth toward md.
fn sack(cfg: &Cfg, p: V3, s: V3, md: V3) -> f64 {
    let q = vec![p[0] - s[0], p[1] - s[1], p[2] - s[2]];
    let t = (0..3).map(|i| md[i] * q[i]).sum::<f64>();
    let e = md.cross(v(0.0, 0.0, 1.0)).unit();
    let u = e.cross(md);
    let [x, z] = [e, u].map(|vv| (0..3).map(|i| vv[i] * q[i]).sum::<f64>());
    let r = SACK.at(t.clamp(-4.6, 4.6));
    let a = z.atan2(x);
    let rr = x.hypot(z * (if z > 0.0 { 1.2 } else { 1.0 }));
    let d = rr - r - cfg.pick(0.2, 0.1) * (9.0 * a).sin() * (t / 3.0).clamp(0.2, 1.0);
    let mouth = (rr - (r - cfg.pick(1.0, 1.45))).max(2.7 - t);
    let d = smax(d, -4.3 - t, 0.5);
    smax(smax(d, t - 4.4 - 0.25 * (4.0 * a).sin(), 0.2), -mouth, 0.1) * 0.7
}
