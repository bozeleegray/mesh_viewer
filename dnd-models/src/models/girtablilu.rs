//! Girtablilu (Scorpion-man), Large, 50 mm base: the scorpion-man of Mesopotamian myth, guardian of the
//! mountain gate of the sun. In the Epic of Gilgamesh the scorpion-men keep the gate of Mount Mashu, where the sun
//! goes in and out; on seals and boundary stones they are bearded archers with a scorpion's tail. Here the
//! guardian has climbed the rocks before its gate and draws on whoever is coming up the road, the sting poised
//! over its horned cap.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::frame;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::smoothstep;
use crate::geom::v;
use crate::kits::common;
use crate::kits::monster::human::fist_ops;
use crate::kits::monster::human::two_bone;
use crate::kits::monster::loft::Loft;
use crate::kits::monster::loft::cord as loft_cord;
use crate::kits::monster::loft::lock;
use crate::kits::monster::loft::muscle;
use crate::kits::parts::Drum;
use crate::kits::place;
use crate::mesh::no_specks;
use crate::noise::Noise2;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
/// height of the scorpion's body line above the base top
const ZB: f64 = 8.2;
const TAIL: [V3; 6] =
    [v(0.0, 13.4, 7.6), v(0.7, 17.0, 9.0), v(1.8, 19.3, 13.0), v(2.8, 19.6, 18.2), v(3.4, 17.6, 23.6), v(3.2, 13.0, 28.2)];
/// toward his left
const SHOULDER: V3 = v(0.9325680982740897, -0.3609941025577121, 0.0);
const FRONT: V3 = v(-0.3609941025577121, -0.9325680982740897, 0.0);
const AIM: V3 = v(0.8475035414138496, -0.5284433846462828, 0.04985314949493234);
const RIGHT: V3 = v(-0.5291012910595824, -0.8485586743408395, 0.0);
const WAIST: V3 = v(0.0, -5.4, 12.3);
const CHEST: V3 = v(0.1, -6.2, 19.2);
const HEAD: V3 = v(0.0, -7.1, 27.6);
/// `loft.cord`, never thinner than 1.1 mm on FDM.
fn cord(cfg: &Cfg, pts: &[V3], rs: &[f64]) -> Loft {
    loft_cord(pts, &rs.iter().copied().map(|r| cfg.pick(r, r.max(0.55))).collect::<Vec<_>>())
}

/// Terraced rock: height above the base top at (x, y).
struct Crag {
    a: Noise2,
    b: Noise2,
    c: Noise2,
}

impl Crag {
    fn new(seed: u64) -> Crag {
        let a_ = Noise2::new(7.0, seed);
        let b_ = Noise2::new(2.2, seed + 1);
        let c_ = Noise2::new(0.7, seed + 2);
        Crag { a: a_, b: b_, c: c_ }
    }
}

impl Crag {
    fn at(&self, x: f64, y: f64) -> f64 {
        let r = x.hypot(y);
        let h = 3.6 * (-((x / 13.0).powi(2) + ((y + 1.0) / 14.0).powi(2)).powf(1.5)).exp()
            + 0.9 * self.a.at(x, y)
            + 0.45 * self.b.at(x, y);
        let h = h.clamp(0.0, 5.0);
        let q = h / 1.15;
        let k = q.floor();
        let h = 1.15 * (k + smoothstep(0.72, 0.98, q - k)) + 0.18 * (q - k);
        let h = h + 0.1 * self.b.at(x * 1.7, y * 1.7) + 0.06 * self.c.at(x, y) + 0.12;
        if r > 21.5 { h * ((23.7 - r) / 2.2).clamp(0.0, 1.0) } else { h }
    }
}

/// Back of the body: a flattened tube along -Y..+Y whose upper half is cut into overlapping plates, each
/// rising to a beaded rear lip, with three beaded keels. rows: (y, z, half width, height, depth).
struct Plates {
    r: Vec<[f64; 5]>,
    e: Vec<f64>,
    cfg: Cfg,
}

impl Plates {
    fn new(cfg: &Cfg, rows: &[(f64, f64, f64, f64, f64)], edges: &[f64]) -> Plates {
        let r_ = rows.iter().map(|r| [r.0, r.1, r.2, r.3, r.4]).collect();
        let e_ = edges.to_vec();
        Plates { r: r_, e: e_, cfg: *cfg }
    }
}

impl Prim for Plates {
    fn bbox(&self) -> (V3, V3) {
        let r = &self.r;
        let w = r.iter().map(|r| r[2]).fold(f64::MIN, f64::max);
        let low = r.iter().map(|r| r[1] - r[4]).fold(f64::MAX, f64::min);
        let high = r.iter().map(|r| r[1] + r[3]).fold(f64::MIN, f64::max);
        (v(-w, r[0][0] - 1.5, low) - V3::splat(0.6), v(w, r[r.len() - 1][0] + 1.5, high) + V3::splat(0.6))
    }
    fn pad(&self) -> f64 {
        0.6
    }
    fn at(&self, p: V3) -> f64 {
        let r = &self.r;
        let yc = p[1].clamp(r[0][0], r[r.len() - 1][0]);
        let [zc, w, a, b] = [1, 2, 3, 4]
            .map(|k| interp(yc, &r.iter().map(|r| r[0]).collect::<Vec<_>>(), &r.iter().map(|r| r[k]).collect::<Vec<_>>()));
        let u = p[2] - zc;
        let vv = if u > 0.0 { a } else { b };
        let k0 = ((p[0] / w).powi(2) + (u / vv).powi(2) + ((p[1] - yc) / 1.3).powi(2)).sqrt();
        let k1 = ((p[0] / w.powi(2)).powi(2) + (u / vv.powi(2)).powi(2) + ((p[1] - yc) / 1.69).powi(2)).sqrt() + 1e-06;
        let d = if k0 < 0.25 { -0.75 * w.min(vv) } else { k0 * (k0 - 1.0) / k1 };
        let i = self.e.partition_point(|&e| e <= p[1]).saturating_sub(1).min(self.e.len() - 2);
        let l = self.e[i + 1] - self.e[i];
        let f = ((p[1] - self.e[i]) / l).clamp(0.0, 1.0);
        let th = (p[0] / w).atan2(u / vv);
        let back = smoothstep(-0.32, 0.02, u / vv);
        let rise = (0.1 + 0.36 * f.powf(1.6)) * (1.0 - smoothstep(0.9, 1.0, f));
        let fold = 0.12 * (2.0 * PI * f).cos(); // soft belly folds
        let mut rel = rise * back - fold * (1.0 - back);
        if !self.cfg.fdm {
            let bead = (th * 13.0).cos().abs().powf(0.8) * (-((f - 0.8) / 0.09).powi(2)).exp();
            rel = rel + 0.16 * bead * back;
            for t0 in [0.0, 0.42, -0.42] {
                rel = rel
                    + 0.22
                        * (-((th - t0) * w / 0.28).powi(2)).exp()
                        * (0.55 + 0.45 * (f * 6.0 * PI).cos())
                        * back
                        * (1.0 - smoothstep(0.84, 0.96, f));
            }
        }
        d - rel * smoothstep(r[0][0] - 0.2, r[0][0] + 2.2, p[1])
    }
}

/// Rounded-square segment from a to b: radii (base, middle, end), beaded keels along its four corners.
struct Keeled {
    a: V3,
    b: V3,
    r: V3,
    ll: f64,
    d: V3,
    u: V3,
    s: V3,
    flat: f64,
    keel: f64,
    beads: f64,
    q: f64,
    n: f64,
}

impl Keeled {
    fn new(a: V3, b: V3, r: V3, up: V3, flat: f64, keel: f64, beads: f64, q: f64, n: f64) -> Keeled {
        let a_ = a;
        let b_ = b;
        let r_ = r;
        let ll_ = (b_ - a_).len();
        let d_ = (b_ - a_) / ll_;
        let u_ = (up - d_ * up.dot(d_)).unit();
        let s_ = u_.cross(d_);
        let flat_ = flat;
        let keel_ = keel;
        let beads_ = beads;
        let q_ = q;
        let n_ = n;
        Keeled { a: a_, b: b_, r: r_, ll: ll_, d: d_, u: u_, s: s_, flat: flat_, keel: keel_, beads: beads_, q: q_, n: n_ }
    }
}

impl Prim for Keeled {
    fn bbox(&self) -> (V3, V3) {
        let m = self.r[0].max(self.r[1]).max(self.r[2]) * 1.25 + self.keel;
        (self.a.min(self.b) - V3::splat(m), self.a.max(self.b) + V3::splat(m))
    }
    fn pad(&self) -> f64 {
        0.3
    }
    fn at(&self, p: V3) -> f64 {
        let p2 = vec![p[0] - self.a[0], p[1] - self.a[1], p[2] - self.a[2]];
        let [w, u, s] = [self.d, self.u, self.s].map(|vv| (0..3).map(|k| p2[k] * vv[k]).sum::<f64>());
        let t = (w / self.ll).clamp(0.0, 1.0);
        let V3([r0, rm, r1]) = self.r;
        let r = if t < 0.5 { r0 + (rm - r0) * (PI * t).sin() } else { r1 + (rm - r1) * (PI * t.min(1.0)).sin() };
        let r = r + 0.14 * (-((t - 0.95) / 0.05).powi(2)).exp() * f64::from(r0 > 0.9);
        let e = (s.abs().powf(self.q) + (u / self.flat).abs().powf(self.q)).powf(1.0 / self.q);
        let th = s.atan2(u / self.flat);
        let ph = if self.n != 4.0 { 0.0 } else { PI / 4.0 };
        let k =
            if self.n != 4.0 { (self.n * (th - ph)).cos().max(0.0).powi(5) } else { (4.0 * (th - ph)).cos().max(0.0).powi(7) };
        let win = smoothstep(0.04, 0.2, t) * (1.0 - smoothstep(0.82, 0.96, t));
        let k = k * win * (0.6 + 0.4 * (2.0 * PI * self.beads * t).cos()) * self.keel;
        let dr = (e - r - k) * 0.9;
        let ax = (-w).max(w - self.ll);
        dr.max(ax).min(0.0) + (dr.max(0.0).powi(2) + ax.max(0.0).powi(2)).sqrt()
    }
}

/// Eight jointed legs; each foot stands on the rock under it.
fn leg_ops(cfg: &Cfg, h: f64, crag: &Crag) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let kl = cfg.pick(0.12, 0.0);
    // yaw from sideways (+ back), reach of the foot, knee height, y of the hip
    for sx in [-1.0, 1.0] {
        for (i, (mut yaw, reach, knee, yh)) in
            [(-34.0_f64, 14.4, 13.4, -4.6), (-9.0, 14.8, 13.0, -2.6), (17.0, 15.2, 12.6, -0.6), (40.0, 16.4, 12.2, 1.4)]
                .into_iter()
                .enumerate()
        {
            yaw = yaw + (if sx > 0.0 { 3.0 } else { -3.0 }) * (if i % 2 != 0 { 1.0 } else { -1.0 });
            let o = v(sx * yaw.to_radians().cos(), yaw.to_radians().sin(), 0.0);
            let hip = v(sx * 3.6, yh, h + ZB - 0.9);
            let at = |r: f64, z: f64| hip.zip(v(1.0, 1.0, 0.0), |a, b| a * b) + o * r + v(0.0, 0.0, h + z);
            let mut foot = at(reach, 0.0);
            if foot[0].hypot(foot[1]) > 21.8 {
                let f = 21.8 / foot[0].hypot(foot[1]);
                foot = v(foot[0] * f, foot[1] * f, foot[2]);
            }
            let g = crag.at(foot[0], foot[1]);
            foot[2] = h + g + 0.45;
            let kn = at(reach * 0.4, knee);
            let pa = at(reach * 0.66, 0.58 * knee + 0.42 * g + 1.5);
            let ti = at(reach * 0.86, 0.22 * knee + 0.78 * g + 1.5);
            let pts = vec![hip, at(1.9, ZB - 0.1), kn, pa, ti, foot];
            let rr = vec![v(1.45, 1.4, 1.2), v(1.1, 1.5, 1.05), v(0.95, 1.2, 0.85), v(0.8, 0.95, 0.68), v(0.62, 0.68, 0.55)];
            for j in 0..5 {
                let (a, b) = (pts[j], pts[j + 1]);
                ops.push(add(
                    Keeled::new(
                        a,
                        b,
                        rr[j],
                        (b - a).cross(UP).cross(b - a),
                        if [1, 2].contains(&j) { 0.84 } else { 0.95 },
                        kl,
                        0.0,
                        2.4,
                        4.0,
                    ),
                    if j == 0 { 0.35 } else { 0.1 },
                ));
                if j != 0 {
                    ops.push(add(Sphere(a, rr[j][0] * 0.98), 0.12));
                }
            }
            if !cfg.fdm {
                // condyles at the knee, bristles under the shank
                for e in [-1.0, 1.0] {
                    ops.push(add(Sphere(kn + o.cross(UP) * e * 0.85, 0.42), 0.12));
                }
                for t in [0.3, 0.55, 0.8] {
                    let q = pa + (ti - pa) * t;
                    ops.push(add(Cone(q + o * 0.4, q + o * 1.25 - v(0.0, 0.0, 0.75), 0.36, 0.3), 0.08));
                }
            }
            let d = (foot - ti).unit();
            for e in [-1.0, 1.0] {
                // paired claws
                let c = (o * 0.9 + o.cross(UP) * e * 0.55).unit();
                ops.push(add(
                    cord(
                        cfg,
                        &[foot, foot + c * 0.75 + v(0.0, 0.0, 0.15), foot + c * 1.35 - v(0.0, 0.0, 0.35)],
                        &[0.45, 0.36, 0.3],
                    ),
                    0.08,
                ));
            }
            ops.push(add(Cone(foot - d * 1.0 - o * 0.3, foot - o * 0.9, 0.38, 0.3), 0.08));
        }
    }
    ops
}

/// Pedipalp and chela: keeled arm, swollen hand, a fixed finger and a hinged one with teeth.
fn pincer_ops(cfg: &Cfg, h: f64, sx: f64, pts: &[V3], aim: V3, gape: f64, k: f64) -> Vec<Op> {
    let pp = pts.iter().copied().map(|p| p + v(0.0, 0.0, h)).collect::<Vec<_>>();
    let kl = cfg.pick(0.2, 0.0);
    let mut ops: Vec<Op> = Vec::new();
    for (j, r) in [(1.2, 1.3, 1.1), (1.15, 1.5, 1.2), (1.1, 1.55, 1.15)].into_iter().enumerate() {
        ops.push(add(Keeled::new(pp[j], pp[j + 1], v(r.0, r.1, r.2), UP, 0.9, kl, 4.0, 2.6, 4.0), 0.2));
        ops.push(add(Sphere(pp[j + 1], 1.1), 0.15));
    }
    let w = aim.unit();
    let out = w.cross(UP).unit() * sx * -1.0;
    let out = if out[0] * sx > 0.0 { out } else { -out };
    let up = w.cross(out).unit();
    let up = if up[2] > 0.0 { up } else { -up };
    let m = |a: f64, b: f64, c: f64| pp[3] + (out * a + up * b + w * c) * k;
    let hand = Loft::new(
        &vec![
            {
                let q0 = m(0.0, 0.0, -0.2);
                [q0[0], q0[1], q0[2], 1.0, 0.95, 0.95]
            },
            {
                let q0 = m(0.15, 0.0, 1.3);
                [q0[0], q0[1], q0[2], 2.0, 1.55, 1.4]
            },
            {
                let q0 = m(0.1, 0.0, 3.2);
                [q0[0], q0[1], q0[2], 2.2, 1.7, 1.5]
            },
            {
                let q0 = m(-0.1, 0.0, 5.0);
                [q0[0], q0[1], q0[2], 1.75, 1.25, 1.15]
            },
            {
                let q0 = m(-0.2, 0.0, 6.0);
                [q0[0], q0[1], q0[2], 1.3, 0.95, 0.9]
            },
        ],
        Some(up),
        14,
    );
    let mut beads: Vec<V3> = Vec::new();
    for e in [-1.0_f64, 0.0, 1.0] {
        // beaded keels over the hand
        for c in linspace(0.9, 4.9, cfg.choose(8, 5)) {
            let t = ((c + 0.2) / 6.2).clamp(0.0, 1.0);
            beads.push(hand.surf(t, 38.0 * e.abs(), if e != 0.0 { e } else { 1.0 }, 0.0));
        }
    }
    ops.push(add(hand, 0.25));
    ops.extend(beads.into_iter().map(|q| add(Sphere(q, cfg.pick(0.3, 0.5)), 0.12)));
    let fix = vec![m(-1.0, 0.0, 5.0), m(-1.75, 0.05, 7.0), m(-1.65, 0.0, 9.0), m(-0.7, -0.1, 10.7)];
    let g = gape;
    let mov = vec![m(1.0, 0.0, 4.9), m(1.7 + 1.1 * g, 0.05, 6.8), m(1.7 + 2.2 * g, 0.0, 8.8), m(0.6 + 2.4 * g, -0.1, 10.5)];
    for (q, s) in [(fix, 1.0), (mov, -1.0)] {
        let c = cord(cfg, &q, &[0.95, 0.85, 0.68, 0.36]);
        ops.push(add(cord(cfg, &q, &[0.95, 0.85, 0.68, 0.36]), 0.15));
        for t in linspace(0.28, 0.85, cfg.choose(6, 4)) {
            let (p, r) = (c.at_t(t).0, c.at_t(t).4[0]);
            let i = out * s;
            ops.push(add(Cone(p + i * r * 0.7, p + i * (r + 0.42), cfg.pick(0.34, 0.5), cfg.pick(0.28, 0.45)), 0.05));
        }
    }
    ops.push(add(Sphere(m(1.25, 0.75, 4.9), 0.75), 0.2)); // hinge
    ops
}

fn tail_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let pp = TAIL.iter().copied().map(|p| p + v(0.0, 0.0, h)).collect::<Vec<_>>();
    let rr = vec![v(2.0, 2.3, 1.95), v(1.85, 2.15, 1.85), v(1.8, 2.05, 1.75), v(1.7, 1.95, 1.65), v(1.6, 1.85, 1.5)];
    let mut ops: Vec<Op> = Vec::new();
    let mid = v(1.5, 6.0, h + 14.0);
    for i in 0..5 {
        let (a, b) = (pp[i], pp[i + 1]);
        let g = (b - a).unit() * 0.22;
        let up = (a + b) / 2.0 - mid;
        ops.push(add(
            Keeled::new(a + g, b - g, rr[i], up, 0.92, cfg.pick(0.42, 0.25), cfg.choose(5, 0) as f64, 2.7, 4.0),
            if i == 0 { 0.4 } else { 0.06 },
        ));
        ops.push(add(Sphere(b, rr[i][2] * 0.93), 0.1));
        for k in (if !cfg.fdm { vec![-0.45, 0.45] } else { vec![] }).into_iter() {
            // spur at the rear end of each dorsal keel
            let (u, s) = ((up - (b - a).unit() * up.dot((b - a).unit())).unit(), (b - a).cross(up).unit());
            let q = b - (b - a).unit() * 0.75 + u * rr[i][2] * 0.82 + s * k * 2.4;
            ops.push(add(Cone(q, q + u * 0.65 + (b - a).unit() * 0.45, 0.42, 0.3), 0.12));
        }
    }
    // bulb and sting
    let e = pp[pp.len() - 1];
    let d = v(-0.25, -1.0, 0.28).unit();
    let c = e + d * 2.5;
    ops.push(add(
        Loft::new(
            &vec![
                {
                    let q0 = e - d * 0.1;
                    [q0[0], q0[1], q0[2], 1.25, 1.25, 1.25]
                },
                {
                    let q0 = e + d * 1.4;
                    [q0[0], q0[1], q0[2], 2.15, 2.0, 2.0]
                },
                {
                    let q0 = c + d * 0.6;
                    [q0[0], q0[1], q0[2], 2.35, 2.1, 2.3]
                },
                {
                    let q0 = c + d * 2.1 - v(0.0, 0.0, 0.35);
                    [q0[0], q0[1], q0[2], 1.6, 1.4, 1.6]
                },
            ],
            Some(UP),
            14,
        ),
        0.12,
    ));
    let mut rng = Rng::new(3);
    for _ in 0..cfg.choose(46, 0) {
        let vv = rng.normal3(0.0, 1.0).unit();
        ops.push(add(Sphere(c + vv.zip(v(2.25, 2.5, 2.05), |a, b| a * b), rng.uniform(0.3, 0.42)), 0.15));
    }
    let s0 = c + d * 1.9 - v(0.0, 0.0, 0.3);
    ops.push(add(
        cord(
            cfg,
            &[s0, s0 + d * 2.0 - v(0.0, 0.0, 0.35), s0 + d * 3.5 - v(0.0, 0.0, 1.7), s0 + d * 4.1 - v(0.0, 0.0, 3.9)],
            &[1.3, 0.95, 0.66, 0.32],
        ),
        0.3,
    ));
    ops.push(add(Cone(s0 - v(0.0, 0.0, 0.9), s0 + d * 0.7 - v(0.0, 0.0, 1.9), 0.6, 0.32), 0.2));
    ops
}

fn scorpion_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let z = h + ZB;
    let rows = vec![
        (-10.6, z - 0.3, 3.4, 1.5, 1.7),
        (-8.0, z - 0.1, 4.7, 2.0, 2.1),
        (-5.0, z, 5.0, 2.5, 2.4),
        (-1.0, z, 5.2, 2.6, 2.6),
        (3.0, z - 0.1, 5.5, 2.6, 2.7),
        (7.0, z - 0.2, 5.2, 2.5, 2.6),
        (10.5, z - 0.4, 4.1, 2.2, 2.3),
        (13.4, z - 0.6, 2.6, 1.9, 1.9),
    ];
    let mut ops = vec![add(Plates::new(cfg, &rows, &[-12.2, -0.8, 1.3, 3.4, 5.5, 7.6, 9.6, 11.6, 13.8]), 0.0)];
    for s in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(s * 1.4, -11.6, z - 1.0), v(1.1, 1.5, 0.95), M3::ID), 0.35)); // chelicerae
        ops.push(add(Cone(v(s * 1.4, -12.7, z - 1.2), v(s * 0.7, -13.8, z - 1.9), 0.5, 0.32), 0.12));
        ops.push(add(Ellipsoid(v(s * 3.4, -1.6, z - 1.5), v(1.9, 4.6, 1.5), M3::ID), 0.7));
    }
    ops
}

/// Raised rosette: petals round a boss.
fn rosette(cfg: &Cfg, c: V3, n: V3, r: f64, petals: usize, k: f64) -> Vec<Op> {
    let (u, vv, w) = frame(n, UP);
    let mut ops = vec![add(Ellipsoid(c, v(r, r, r * 0.42), M3([u, vv, w])), k)];
    if !cfg.fdm {
        for i in 0..petals {
            let a = 2.0 * PI * i as f64 / petals as f64;
            ops.push(add(Sphere(c + (u * a.cos() + vv * a.sin()) * r * 0.78 + w * r * 0.22, 0.24_f64.max(r * 0.27)), 0.04));
        }
    }
    ops.push(add(Sphere(c + w * r * 0.4, cfg.pick(r * 0.34, 0.5)), 0.04));
    ops
}

fn torso_point(c: V3, a: f64, b: f64, z: f64) -> V3 {
    c + SHOULDER * a + FRONT * b + UP * z
}

/// (masses, details, joints).
fn torso_ops(cfg: &Cfg, h: f64) -> (Vec<Op>, Vec<Op>, Vec<Op>, (V3, V3, V3, V3)) {
    let z = |q: V3| q + v(0.0, 0.0, h);
    let (ww, cc) = (z(WAIST), z(CHEST));
    let t = |a: f64, b: f64, c: f64| torso_point(cc, a, b, c);
    let mut b = vec![add(
        Loft::new(
            &vec![
                {
                    let q0 = ww - v(0.0, 0.0, 2.6);
                    [q0[0], q0[1], q0[2], 3.9, 3.0, 3.0]
                },
                [ww[0], ww[1], ww[2], 3.5, 2.6, 2.6],
                {
                    let q0 = ww * 0.55 + cc * 0.45;
                    [q0[0], q0[1], q0[2], 3.8, 2.7, 2.8]
                },
                [cc[0], cc[1], cc[2], 4.9, 3.0, 3.1],
                {
                    let q0 = cc + UP * 2.6;
                    [q0[0], q0[1], q0[2], 4.3, 2.4, 2.7]
                },
                {
                    let q0 = cc + UP * 4.3;
                    [q0[0], q0[1], q0[2], 2.3, 1.7, 1.9]
                },
            ],
            Some(FRONT),
            14,
        ),
        0.0,
    )];
    b.push(add(Cone(t(0.0, -0.3, 3.4), z(HEAD) - v(0.0, 0.0, 1.8), 1.75, 1.6), 0.7));
    let (sl, sr) = (t(5.3, 0.1, 2.3), t(-5.2, -0.5, 2.5));
    let hand = z(HEAD).zip(v(1.0, 1.0, 0.0), |a, b| a * b) + RIGHT * 3.9 + UP * (h + 22.9) - AIM * 0.4;
    let grip = hand + AIM * 14.0;
    let mut d: Vec<Op> = Vec::new();
    for s in [-1.0, 1.0] {
        // pectoral
        // trapezius
        // lat
        // shoulder blade
        b.push(add(muscle(t(s * 0.7, 2.2, 0.0), t(s * 4.2, 1.6, 1.7), 1.5, 1.05, 0.5), 0.35));
        b.push(add(muscle(t(s * 0.9, -0.6, 4.6), t(s * 4.6, -0.5, 2.9), 1.2, 1.1, 0.5), 0.5));
        b.push(add(Ellipsoid(t(s * 3.3, -1.2, -1.2), v(1.35, 1.7, 3.2), rot(0.0, s * 9.0, 0.0)), 0.7));
        b.push(add(Ellipsoid(t(s * 2.1, -2.3, 0.9), v(1.7, 0.95, 2.2), M3::ID), 0.4));
        for i in 0..3 {
            // abdominals and serratus
            d.push(add(
                Ellipsoid(t(s * 0.95, 2.35 - 0.12 * i as f64, -2.1 - 1.55 * i as f64), v(0.95, 0.62, 0.78), M3::ID),
                0.22,
            ));
            d.push(add(
                muscle(t(s * 3.0, 1.7, -2.6 - 0.95 * i as f64), t(s * 4.2, 0.5, -1.7 - 0.95 * i as f64), 0.42, 0.42, 0.55),
                0.2,
            ));
        }
    }
    d.push(sub(Cone(t(0.0, 3.1, 1.6), t(0.0, 2.95, -5.6), 0.2, 0.2), 0.3));
    d.push(sub(Cone(t(0.0, -3.3, 2.0), t(0.0, -2.9, -6.0), 0.32, 0.32), 0.45));
    // arms
    let [el, wl] = two_bone(sl, grip - (grip - sl).unit() * 0.9, 5.4, 5.0, v(0.7, 0.2, -0.8));
    let [er, wr] = two_bone(sr, hand - AIM * 0.9 + RIGHT * 0.3, 5.3, 5.0, v(-1.0, 0.1, 0.55));
    let mut arms: Vec<Op> = Vec::new();
    for (sh, e, w) in [(sl, el, wl), (sr, er, wr)] {
        let (f, g) = ((e - sh).unit(), (w - e).unit());
        let bend = if f.cross(g).len() > 0.05 { f.cross(g).cross(f).unit() } else { UP };
        arms.push(add(Ellipsoid(sh + f * 0.7, v(1.95, 1.95, 2.35), place::frame(f, UP)), 0.6));
        arms.push(add(cord(cfg, &[sh, (sh + e) / 2.0, e], &[1.6, 1.42, 1.15]), 0.4));
        arms.push(add(muscle(sh + f * 1.6 + bend * 0.55, e - f * 0.5 + bend * 0.45, 1.0, 1.05, 0.5), 0.3));
        arms.push(add(muscle(sh + f * 1.2 - bend * 0.55, e - f * 1.2 - bend * 0.5, 1.05, 1.0, 0.5), 0.3));
        arms.push(add(
            Loft::new(
                &vec![
                    [e[0], e[1], e[2], 1.12, 1.12, 1.12],
                    {
                        let q0 = e + g * 1.4;
                        [q0[0], q0[1], q0[2], 1.36, 1.3, 1.3]
                    },
                    {
                        let q0 = e + g * 3.3;
                        [q0[0], q0[1], q0[2], 1.0, 0.95, 0.95]
                    },
                    [w[0], w[1], w[2], 0.78, 0.72, 0.72],
                ],
                None,
                14,
            ),
            0.3,
        ));
        d.push(add(Ring(sh + f * 2.9, f.unit(), 1.62, cfg.pick(0.34, 0.5)), 0.05)); // arm ring with ram's-head ends
        d.push(add(Ring(sh + f * 3.45, f.unit(), 1.6, cfg.pick(0.26, 0.45)), 0.05));
        d.push(add(Drum::new(w - g * 1.1, w - g * 0.1, 1.08, 1.02), 0.05));
        let o = g.cross(v(0.2, -1.0, 0.3).cross(g)).unit();
        d.extend(rosette(cfg, w - g * 0.6 + o * 1.05, o, 0.72, 8, 0.05));
    }
    (b, arms, d, (cc, hand, grip, ww))
}

/// Straps, quiver, belt, kilt.
fn dress_ops(cfg: &Cfg, chest: V3, w: V3) -> Vec<Op> {
    let tt = |a: f64, b: f64, c: f64| torso_point(chest, a, b, c);
    let mut ops: Vec<Op> = Vec::new();
    for s in [-1.0, 1.0] {
        // crossed straps, front and back
        for q in [
            vec![v(s * 3.9, 0.9, 3.4), v(s * 2.6, 2.75, 1.7), v(0.0, 3.2, -0.4), v(-s * 2.3, 2.75, -2.8), v(-s * 3.6, 1.0, -5.0)],
            vec![
                v(s * 3.9, 0.9, 3.4),
                v(s * 3.2, -2.4, 3.0),
                v(0.6 * s, -3.15, 0.4),
                v(-s * 2.2, -2.9, -2.6),
                v(-s * 3.6, -0.8, -5.0),
            ],
        ] {
            ops.push(add(
                Loft::new(
                    &q.iter()
                        .copied()
                        .map(|p| {
                            let q0 = tt(p[0], p[1], p[2]);
                            [q0[0], q0[1], q0[2], cfg.pick(0.42, 0.55), 0.85, 0.85]
                        })
                        .collect::<Vec<_>>(),
                    Some(
                        (tt(q[4][0], q[4][1], q[4][2]) - tt(q[0][0], q[0][1], q[0][2]))
                            .cross(tt(0.0, q[2][1], 0.0) - tt(0.0, 0.0, 0.0)),
                    ),
                    18,
                )
                .blade(0.0),
                0.06,
            ));
        }
    }
    ops.extend(rosette(cfg, tt(0.0, 3.55, -0.4), FRONT, 1.15, 10, 0.05));
    // broad belt with rosettes between two mouldings
    ops.push(add(
        Loft::new(
            &[-1.6, -0.5, 0.6]
                .into_iter()
                .map(|z| {
                    let q0 = w + v(0.0, 0.0, z);
                    [q0[0], q0[1], q0[2], 3.95, 3.05, 3.05]
                })
                .collect::<Vec<_>>(),
            Some(FRONT),
            14,
        )
        .cap(0.2),
        0.05,
    ));
    for z in [-1.7, 0.75] {
        let n = 28;
        let ring = (0..n + 1)
            .map(|i| {
                w + v(0.0, 0.0, z)
                    + SHOULDER * 4.0 * (2.0 * PI * i as f64 / n as f64).sin()
                    + FRONT * 3.1 * (2.0 * PI * i as f64 / n as f64).cos()
            })
            .collect::<Vec<_>>();
        ops.extend(
            ring.iter()
                .copied()
                .zip(ring[1..].iter().copied())
                .map(|(a, b)| add(Cone(a, b, cfg.pick(0.34, 0.5), cfg.pick(0.34, 0.5)), 0.03)),
        );
    }
    for i in 0..cfg.choose(12, 9) {
        let a = 2.0 * PI * i as f64 / cfg.choose(12, 9) as f64;
        let o = SHOULDER * 4.0 * a.sin() + FRONT * 3.1 * a.cos();
        ops.extend(rosette(
            cfg,
            w + o + v(0.0, 0.0, -0.45),
            (SHOULDER * a.sin() / 4.0 + FRONT * a.cos() / 3.1).unit(),
            0.72,
            6,
            0.05,
        ));
    }
    // kilt: a flared cloth, two tiers of fringe that spill over the shell
    ops.push(add(
        Loft::new(
            &vec![
                {
                    let q0 = w - v(0.0, 0.0, 1.6);
                    [q0[0], q0[1], q0[2], 3.9, 3.0, 3.0]
                },
                {
                    let q0 = w - v(0.0, 0.0, 2.8);
                    [q0[0], q0[1], q0[2], 4.5, 3.6, 3.7]
                },
                {
                    let q0 = w - v(0.0, 0.0, 3.8);
                    [q0[0], q0[1], q0[2], 4.9, 4.0, 4.0]
                },
            ],
            Some(FRONT),
            14,
        )
        .cap(0.2),
        0.1,
    ));
    for (z, l, ra, rb, n) in [(-2.6, 1.9, 4.6, 3.7, cfg.choose(30, 20) as f64), (-1.8, 1.7, 4.1, 3.2, cfg.choose(26, 17) as f64)]
    {
        for i in 0..n as usize {
            let a = 2.0 * PI * (i as f64 + 0.5 * f64::from(z < -3.0)) / n;
            let o = SHOULDER * a.sin() + FRONT * a.cos();
            let t = SHOULDER * a.cos() - FRONT * a.sin();
            let p = w + SHOULDER * ra * a.sin() + FRONT * rb * a.cos() + v(0.0, 0.0, z);
            ops.push(add(
                lock(
                    cfg,
                    p,
                    (o * 0.45 - UP).unit(),
                    l,
                    cfg.pick(0.42, 0.55),
                    t,
                    o * 0.35 - UP,
                    0.4,
                    11,
                    0.05 * (-1.0_f64).powf(i as f64),
                ),
                0.05,
            ));
        }
    }
    // quiver on the back, arrows, tassel
    let (a, b) = (tt(1.6, -4.2, -5.6), tt(-2.6, -4.6, 3.8));
    let u = (b - a).unit();
    ops.push(add(Drum::new(a, b, 1.25, 1.6), 0.08));
    ops.push(add(Sphere(a, 1.25), 0.05));
    for t in [0.0, 0.33, 0.66, 1.0] {
        ops.push(add(Ring(a + (b - a) * t, u.unit(), 1.25 + 0.35 * t, cfg.pick(0.3, 0.45)), 0.05));
    }
    let (m, n, _) = frame(u, UP);
    for i in 0..cfg.choose(5, 3) {
        let q = b + (m * (i as f64 * 2.3).cos() + n * (i as f64 * 2.3).sin()) * 0.85;
        let e = q + (u + (m * (i as f64 * 2.3).cos() + n * (i as f64 * 2.3).sin()) * 0.14).unit() * (2.2 + 0.4 * (i % 3) as f64);
        ops.push(add(Cone(q - u, e, cfg.pick(0.42, 0.55), cfg.pick(0.42, 0.55)), 0.04));
        for k in 0..3 {
            let vv = u.cross(m * (k as f64 * 2.1 + i as f64).cos() + n * (k as f64 * 2.1 + i as f64).sin()).unit();
            ops.push(add(
                Cone(e - u * 1.0 + vv * 0.35, e - u * 0.2 + vv * 0.55, cfg.pick(0.32, 0.45), cfg.pick(0.32, 0.45)),
                0.04,
            ));
        }
    }
    ops.push(add(Sphere(a - u * 1.3, 0.62), 0.1));
    for k in 0..cfg.choose(5, 3) {
        let vv = m * (k as f64 * 1.3).cos() + n * (k as f64 * 1.3).sin();
        ops.push(add(
            lock(cfg, a - u * 1.5 + vv * 0.25, (vv * 0.3 - u).unit(), 2.4, 0.42, u.cross(vv), -UP - u * 0.4, 0.4, 11, 0.1),
            0.06,
        ));
    }
    ops
}

/// Flat spiral curl on a surface with normal n.
fn spiral(c: V3, n: V3, r: f64, s: f64, turns: f64, t: f64) -> impl Prim + 'static {
    let (u, vv, w) = frame(n, UP);
    let pts = linspace(0.0, 1.0, 12)
        .map(|q| {
            c + (u * (s * 2.0 * PI * turns * q).cos() + vv * (s * 2.0 * PI * turns * q).sin()) * r * (0.1 + 0.9 * q)
                + w * 0.1 * (1.0 - q)
        })
        .collect::<Vec<_>>();
    loft_cord(&pts, &[t; 12])
}

/// Bearded head and horned cap; local frame faces -Y.
fn head_ops(cfg: &Cfg, h: f64) -> (Vec<Op>, Vec<Op>) {
    let cc = HEAD + v(0.0, 0.0, h);
    let rr = M3([v(0.83, 0.56, 0.0).unit(), -v(0.56, -0.83, 0.0).unit(), UP]);
    let pp = |q: V3| cc + rr * q;
    let e = |q: V3, rad: V3, rr2: Option<M3>| {
        Ellipsoid(
            pp(q),
            rad,
            match rr2 {
                Some(rr2) => rr * rr2,
                None => rr,
            },
        )
    };
    let nn = |q: V3| rr * q.unit();
    let kk = |pts: &[V3], rs: &[f64], k: f64| add(cord(cfg, &pts.iter().copied().map(|p| pp(p)).collect::<Vec<_>>(), rs), k);
    let mut ops =
        vec![add(e(v(0.0, 0.3, 0.8), v(2.35, 2.75, 2.6), None), 0.0), add(e(v(0.0, -0.7, -0.9), v(2.0, 2.0, 2.2), None), 0.6)];
    let mut det: Vec<Op> = Vec::new();
    for s in [-1.0, 1.0] {
        ops.push(add(e(v(s * 1.25, -1.75, -0.35), v(0.85, 0.75, 0.7), None), 0.4)); // cheekbone
        det.push(sub(e(v(s * 1.02, -2.75, 0.62), v(0.78, 0.55, 0.46), None), 0.15));
        det.push(add(e(v(s * 1.02, -2.12, 0.6), v(0.66, 0.5, 0.48), None), 0.03));
        det.push(kk(&[v(s * 0.3, -2.55, 0.5), v(s * 1.0, -2.72, 1.02), v(s * 1.95, -2.05, 0.55)], &[0.2, 0.25, 0.2], 0.06));
        det.push(kk(&[v(s * 0.3, -2.55, 0.5), v(s * 1.0, -2.68, 0.12), v(s * 1.95, -2.05, 0.55)], &[0.2, 0.23, 0.2], 0.06));
        det.push(kk(
            &[v(0.0, -2.85, 1.45), v(s * 0.9, -2.8, 1.85), v(s * 1.9, -2.15, 1.6), v(s * 2.3, -1.4, 1.0)],
            &[0.38, 0.42, 0.36, 0.26],
            0.12,
        ));
        det.push(add(e(v(s * 0.5, -3.05, -0.72), v(0.36, 0.42, 0.34), None), 0.12));
        if !cfg.fdm {
            det.push(sub(Sphere(pp(v(s * 0.98, -2.66, 0.58)), 0.2), 0.03));
        }
        // moustache, curling out over the beard
        det.push(kk(
            &[
                v(s * 0.1, -3.15, -1.2),
                v(s * 0.95, -3.0, -1.35),
                v(s * 1.8, -2.45, -1.75),
                v(s * 2.3, -2.0, -1.45),
                v(s * 2.1, -2.2, -1.0),
            ],
            &[0.36, 0.46, 0.4, 0.32, 0.28],
            0.08,
        ));
        // ear and ring
        det.push(add(e(v(s * 2.5, 0.2, 0.3), v(0.4, 0.62, 0.95), Some(rot(10.0, 0.0, s * -20.0))), 0.15));
        det.push(sub(e(v(s * 2.85, -0.05, 0.4), v(0.25, 0.32, 0.5), None), 0.08));
        det.push(add(Ring(pp(v(s * 2.75, 0.1, -1.25)), nn(v(0.15 * s, 1.0, 0.0)).unit(), 0.5, cfg.pick(0.26, 0.42)), 0.08));
        det.push(add(Sphere(pp(v(s * 2.75, 0.05, -2.0)), cfg.pick(0.42, 0.55)), 0.08));
    }
    det.push(kk(&[v(0.0, -2.65, 1.3), v(0.0, -3.15, 0.3), v(0.0, -3.6, -0.55)], &[0.42, 0.44, 0.52], 0.12));
    det.push(kk(&[v(-0.55, -3.0, -1.75), v(0.0, -3.2, -1.85), v(0.55, -3.0, -1.75)], &[0.26, 0.34, 0.26], 0.05));
    // beard: a squared slab, rows of ringlets between bands of waves
    let slab = Loft::new(
        &vec![
            {
                let q0 = pp(v(0.0, -1.2, -1.6));
                [q0[0], q0[1], q0[2], 2.4, 1.6, 1.6]
            },
            {
                let q0 = pp(v(0.0, -2.0, -3.4));
                [q0[0], q0[1], q0[2], 2.3, 1.25, 1.4]
            },
            {
                let q0 = pp(v(0.0, -2.5, -5.6));
                [q0[0], q0[1], q0[2], 2.1, 1.0, 1.3]
            },
            {
                let q0 = pp(v(0.0, -2.7, -7.7));
                [q0[0], q0[1], q0[2], 1.95, 0.85, 1.1]
            },
        ],
        Some(rr * v(0.0, -1.0, 0.0)),
        14,
    )
    .cap(0.25);
    ops.push(add(slab, 0.2));
    let rad = cfg.pick(0.46, 0.62);
    for (z, kind) in [(-2.5, 1.0), (-3.4, 1.0), (-4.75, 0.0), (-6.05, 1.0), (-7.45, 1.0)] {
        let yf = interp(-z, &[1.6, 3.4, 5.6, 7.7], &[2.8, 3.25, 3.5, 3.55]);
        let w = interp(-z, &[1.6, 3.4, 5.6, 7.7], &[2.4, 2.3, 2.1, 1.95]);
        let n = cfg.choose(6, 4);
        for i in 0..n {
            let x = (2.0 * (i as f64 + 0.5) / n as f64 - 1.0) * 0.94;
            let y = -yf + (yf - 2.0) * (1.0 - 0.0_f64.max(1.0 - x * x).sqrt());
            if kind != 0.0 {
                let (c, nn2) = (pp(v(x * w, y - 0.02, z)), nn(v(x * 0.8, -1.0, 0.0)));
                det.push(add(Ellipsoid(c, v(rad, rad, 0.32), place::frame(nn2, UP)), 0.03));
                if !cfg.fdm {
                    det.push(add(spiral(c + nn2 * 0.26, nn2, 0.36, if x > 0.0 { 1.0 } else { -1.0 }, 1.3, 0.17), 0.02));
                }
            } else {
                det.push(kk(
                    &[
                        v(x * w, y + 0.05, z + 0.75),
                        v(x * w + 0.14, y - 0.12, z + 0.25),
                        v(x * w - 0.14, y - 0.12, z - 0.25),
                        v(x * w, y + 0.02, z - 0.75),
                    ],
                    &[0.28, 0.33, 0.33, 0.28],
                    0.04,
                ));
            }
        }
    }
    for s in [-1.0, 1.0] {
        // side whiskers up to the ear
        for (z, y) in [(-1.7, -1.5), (-0.8, -0.95), (0.0, -0.75)] {
            let c = pp(v(s * (2.2 + 0.05 * z), y, z));
            det.push(add(Ellipsoid(c, v(0.45, 0.45, 0.38), place::frame(nn(v(s, -0.6, 0.0)), UP)), 0.05));
        }
    }
    // long hair: waves down the nape to a roll of curls on the shoulders
    ops.push(add(
        Loft::new(
            &vec![
                {
                    let q0 = pp(v(0.0, 1.0, 1.0));
                    [q0[0], q0[1], q0[2], 2.55, 1.9, 1.5]
                },
                {
                    let q0 = pp(v(0.0, 1.6, -1.6));
                    [q0[0], q0[1], q0[2], 2.8, 1.7, 1.2]
                },
                {
                    let q0 = pp(v(0.0, 2.1, -4.2));
                    [q0[0], q0[1], q0[2], 3.3, 1.5, 0.9]
                },
            ],
            Some(rr * v(0.0, 1.0, 0.0)),
            14,
        )
        .cap(0.3),
        0.15,
    ));
    let n = cfg.choose(11, 7);
    for i in 0..n {
        let a = (2.0 * i as f64 / (n as f64 - 1.0) - 1.0) * 1.45;
        let (sx, cy) = (a.sin(), a.cos());
        let pt = |r: V3, z: f64, w: f64| pp(v(sx * r[0] + w * cy, 1.0 + r[2] + cy * r[1] - w * sx, z));
        det.push(add(
            cord(
                cfg,
                &[
                    pt(v(2.5, 1.9, 0.0), 1.6, 0.0),
                    pt(v(2.75, 1.9, 0.2), 0.2, 0.15),
                    pt(v(2.85, 1.85, 0.5), -1.4, -0.15),
                    pt(v(3.05, 1.7, 0.8), -3.0, 0.15),
                    pt(v(3.3, 1.65, 1.0), -4.0, 0.0),
                ],
                &[0.36, 0.42, 0.42, 0.42, 0.42],
            ),
            0.06,
        ));
        det.push(add(Sphere(pt(v(3.45, 1.7, 1.05), -4.5, 0.0), cfg.pick(0.66, 0.72)), 0.05));
        if !cfg.fdm {
            det.push(add(
                spiral(pt(v(3.45, 1.7, 1.05), -4.5, 0.0) + nn(v(sx, cy, 0.0)) * 0.55, nn(v(sx, cy, 0.0)), 0.42, 1.0, 1.6, 0.18),
                0.03,
            ));
        }
    }
    // cap of divinity: domed cylinder, brim, three pairs of horns meeting over the brow, a rosette and a knob
    let prof = vec![v(1.9, 2.65, 2.95), v(3.2, 2.6, 2.85), v(4.4, 2.3, 2.5), v(5.3, 1.7, 1.85), v(5.8, 0.9, 1.0)];
    det.push(add(
        Loft::new(
            &prof
                .iter()
                .copied()
                .map(|V3([z, a, b])| {
                    let q0 = pp(v(0.0, 0.25 + 0.05 * z, z));
                    [q0[0], q0[1], q0[2], a, b, b]
                })
                .collect::<Vec<_>>(),
            Some(rr * v(0.0, -1.0, 0.0)),
            14,
        )
        .cap(0.25),
        0.08,
    ));
    let n = 28;
    let ring = (0..n + 1)
        .map(|i| pp(v(2.72 * (2.0 * PI * i as f64 / n as f64).sin(), 0.35 - 3.02 * (2.0 * PI * i as f64 / n as f64).cos(), 1.95)))
        .collect::<Vec<_>>();
    det.extend(
        ring.iter()
            .copied()
            .zip(ring[1..].iter().copied())
            .map(|(a, b)| add(Cone(a, b, cfg.pick(0.38, 0.5), cfg.pick(0.38, 0.5)), 0.04)),
    );
    for (z, a, b) in [(2.65, 2.75, 3.0), (3.7, 2.66, 2.85), (4.7, 2.3, 2.45)] {
        for s in [-1.0, 1.0] {
            let mut pts: Vec<V3> = Vec::new();
            for (q, dz) in [165.0_f64, 125.0, 85.0, 48.0, 20.0, 8.0].into_iter().zip([0.0, -0.05, -0.05, 0.1, 0.55, 1.25]) {
                let t = q.to_radians();
                pts.push(v(
                    s * (a * t.sin() + (if q < 25.0 { 0.12 } else { 0.0 })),
                    0.45 - b * t.cos() - (if q < 50.0 { 0.2 } else { 0.0 }),
                    z + dz,
                ));
            }
            det.push(kk(&pts, &[0.4, 0.48, 0.5, 0.46, 0.4, 0.32], 0.05));
        }
    }
    det.push(add(Sphere(pp(v(0.0, 0.6, 6.3)), 0.8), 0.12));
    det.push(add(Ring(pp(v(0.0, 0.6, 5.85)), UP, 0.85, cfg.pick(0.28, 0.45)), 0.05));
    (ops, det)
}

/// Recurved composite bow at full draw, its string, and an arrow nocked.
fn bow_ops(cfg: &Cfg, hand: V3, grip: V3) -> Vec<Op> {
    let b = |a: f64, z: f64| grip + AIM * a + UP * z;
    let mut ops: Vec<Op> = Vec::new();
    for s in [-1.0, 1.0] {
        ops.push(add(
            cord(
                cfg,
                &[
                    b(0.0, 0.0),
                    b(-0.1, s * 1.6),
                    b(-0.9, s * 4.2),
                    b(-2.9, s * 6.7),
                    b(-4.1, s * 8.0),
                    b(-3.9, s * 9.3),
                    b(-2.9, s * 10.2),
                ],
                &[0.62, 0.66, 0.72, 0.64, 0.52, 0.5, 0.55],
            ),
            0.0,
        ));
        for q in [(-0.45, 3.0), (-0.9, 4.2), (-1.7, 5.4)] {
            ops.push(add(Ring(b(q.0, s * q.1), (AIM * -0.35 + UP * s).unit(), 0.66, cfg.pick(0.22, 0.32)), 0.04));
        }
        ops.push(add(Sphere(b(-2.7, s * 10.3), 0.72), 0.1)); // duck's-head tips
        ops.push(add(Cone(b(-2.7, s * 10.35), b(-1.7, s * 10.2), 0.45, 0.32), 0.1));
        ops.push(add(Cone(b(-3.95, s * 9.0), hand + UP * s * 0.3, cfg.pick(0.36, 0.5), cfg.pick(0.36, 0.5)), 0.0));
    }
    let a = hand - AIM * 0.5;
    let tip = grip + AIM * 1.8;
    let up = UP * 0.0;
    ops.push(add(Cone(a + up, tip, cfg.pick(0.42, 0.52), cfg.pick(0.42, 0.52)), 0.0));
    let m = M3([UP.cross(AIM), AIM.cross(UP.cross(AIM)), AIM]);
    ops.push(add(
        Loft::new(
            &vec![
                {
                    let q0 = tip - AIM * 0.3;
                    [q0[0], q0[1], q0[2], 0.3, 0.45, 0.45]
                },
                {
                    let q0 = tip + AIM * 0.5;
                    [q0[0], q0[1], q0[2], 0.4, 1.0, 1.0]
                },
                {
                    let q0 = tip + AIM * 1.5;
                    [q0[0], q0[1], q0[2], 0.36, 0.62, 0.62]
                },
                {
                    let q0 = tip + AIM * 2.5;
                    [q0[0], q0[1], q0[2], 0.28, 0.3, 0.3]
                },
            ],
            Some(m.0[1]),
            14,
        )
        .blade(0.0),
        0.06,
    ));
    for i in 0..3 {
        // fletching
        let vv = m.0[0] * (i as f64 * 2.094 + 0.5).cos() + m.0[1] * (i as f64 * 2.094 + 0.5).sin();
        ops.push(add(
            Loft::new(
                &vec![
                    {
                        let q0 = a - AIM * 0.9 + vv * 0.45;
                        [q0[0], q0[1], q0[2], cfg.pick(0.26, 0.42), 0.5, 0.5]
                    },
                    {
                        let q0 = a - AIM * 1.6 + vv * 0.55;
                        [q0[0], q0[1], q0[2], cfg.pick(0.26, 0.42), 0.55, 0.55]
                    },
                    {
                        let q0 = a - AIM * 2.6 + vv * 0.45;
                        [q0[0], q0[1], q0[2], cfg.pick(0.26, 0.42), 0.35, 0.35]
                    },
                ],
                Some(vv),
                14,
            )
            .blade(0.0),
            0.06,
        ));
    }
    ops.push(add(Cone(a, a - AIM * 2.6, cfg.pick(0.42, 0.52), cfg.pick(0.42, 0.52)), 0.03));
    ops
}

/// Box with mortar joints cut into it, the courses in running bond.
fn bricks(cfg: &Cfg, b: Cuboid, n3: Noise3, h: f64) -> impl Prim + 'static {
    let r = rot(0.0, 0.0, -38.0);
    let c = v(-12.6, 15.2, h);
    let (course, brick, gw) = (1.3, 2.4, cfg.pick(0.13, 0.22));
    let (lo, hi) = b.bbox();
    let joints = move |w: V3| {
        let d = b.at(w) + 0.14 * n3.at(w);
        let (dx, dy, z) = (w[0] - c[0], w[1] - c[1], w[2] - h - 2.6);
        let (u, vv) = (dx * r.0[0][0] + dy * r.0[0][1], dx * r.0[1][0] + dy * r.0[1][1]);
        let row = (z / course).floor();
        let off = 0.5 * brick * modulo(row, 2.0);
        let near = |q: f64, p: f64| (q / p - (q / p).round_ties_even()).abs() * p;
        let face = (u.abs() / 3.1).abs() > (vv.abs() / 2.3).abs(); // end walls run along v
        let j = near(z, course).min(if face { near(vv + off, brick) } else { near(u + off, brick) });
        d + 0.26 * (1.0 - smoothstep(gw, gw + 0.16, j))
    };
    Func(joints, lo - V3::splat(0.2), hi + V3::splat(0.2))
}

/// Broken pier of the gate of the sun: brick courses, stepped battlement, niche.
fn gate_ops(cfg: &Cfg, h: f64, g: &Crag) -> Vec<Op> {
    let r = rot(0.0, 0.0, -38.0);
    let c = v(-12.6, 15.2, h);
    let pp = |q: V3| c + r * q;
    let mut ops = vec![add(Cuboid(pp(v(0.0, 0.0, 0.6)), v(4.1, 3.2, 2.2), 0.2, r), 0.0)];
    let mut rng = Rng::new(8);
    let n3 = Noise3::new(1.6, 12);
    ops.push(add(bricks(cfg, Cuboid(pp(v(0.0, 0.0, 7.6)), v(3.1, 2.3, 5.6), 0.12, r), n3.clone(), h), 0.0));
    // stepped battlement, its right half fallen
    for (x, w, zt) in [(-0.9, 2.2, 14.5), (-1.45, 1.65, 15.8), (-1.45, 0.85, 17.1)] {
        let step = Cuboid(pp(v(x, 0.0, (zt + 12.6) / 2.0)), v(w, 2.3, (zt - 12.6) / 2.0), 0.12, r);
        ops.push(add(bricks(cfg, step, n3.clone(), h), 0.0));
    }
    ops.push(add(Cuboid(pp(v(1.9, 0.5, 13.4)), v(1.0, 0.8, 0.6), 0.14, r * rot(8.0, 12.0, 25.0)), 0.05));
    // niche of three steps with a standing sun standard in it
    for (k, (w, zt)) in [(1.75, 11.4), (1.25, 10.8)].into_iter().enumerate() {
        ops.push(sub(Cuboid(pp(v(0.0, -3.1 + 0.42 * k as f64, (zt + 3.0) / 2.0)), v(w, 0.62, (zt - 3.0) / 2.0), 0.05, r), 0.03));
    }
    ops.push(add(Cone(pp(v(0.0, -2.0, 3.2)), pp(v(0.0, -2.0, 7.6)), cfg.pick(0.4, 0.5), cfg.pick(0.4, 0.5)), 0.1));
    ops.push(add(Ring(pp(v(0.0, -2.05, 8.7)), (r * v(0.0, 1.0, 0.0)).unit(), 0.85, cfg.pick(0.32, 0.45)), 0.06));
    ops.push(add(Sphere(pp(v(0.0, -2.05, 8.7)), 0.55), 0.05));
    // moulding above the foot
    ops.push(add(Cuboid(pp(v(0.0, 0.0, 2.55)), v(3.75, 2.95, 0.4), 0.2, r), 0.05));
    // fallen bricks
    for (x, y, a) in [(-18.6, 8.4, 20.0), (-16.6, 9.6, 65.0), (-6.6, 20.4, -15.0), (-9.0, 21.2, 40.0), (-19.6, 10.2, -40.0)] {
        let zz = h + g.at(x, y) + 0.35;
        ops.push(add(
            Cuboid(v(x, y, zz), v(1.0, 0.75, 0.6), 0.14, rot(rng.uniform(-14.0, 14.0), rng.uniform(-14.0, 14.0), a)),
            0.05,
        ));
    }
    ops
}

/// Disc of the sun god leaning on the rocks: rim, four-pointed star, wavy rays between the points.
fn sun_ops(cfg: &Cfg, hh: f64, g: &Crag) -> Vec<Op> {
    let n = v(0.34, 0.72, 0.62).unit();
    let c = v(8.2, 15.4, hh + g.at(8.2, 15.4) + 3.7);
    let (u, vv, w) = frame(n, UP);
    let d = |a: f64, r: f64, h: f64| c + (u * a.cos() + vv * a.sin()) * r + w * h;
    let mut ops = vec![
        add(Drum::new(c - w * 0.75, c + w * 0.35, 4.9, 4.9), 0.0),
        add(Ring(c + w * 0.35, w.unit(), 4.6, cfg.pick(0.42, 0.55)), 0.05),
    ];
    for i in 0..4 {
        let a = PI / 2.0 * i as f64 + 0.25;
        let pts = vec![d(a, 0.4, 0.4), d(a, 1.6, 0.45), d(a, 4.0, 0.35)];
        ops.push(add(
            Loft::new(
                &vec![
                    {
                        let q0 = pts[0];
                        [q0[0], q0[1], q0[2], 0.35, 0.8, 0.8]
                    },
                    {
                        let q0 = pts[1];
                        [q0[0], q0[1], q0[2], 0.4, 0.75, 0.75]
                    },
                    {
                        let q0 = pts[2];
                        [q0[0], q0[1], q0[2], 0.3, cfg.pick(0.2, 0.4), cfg.pick(0.2, 0.4)]
                    },
                ],
                Some(w.cross(d(a, 1.0, 0.0) - c)),
                14,
            )
            .blade(0.0),
            0.04,
        ));
        for k in (if !cfg.fdm { vec![-0.28, 0.0, 0.28] } else { vec![0.0] }).into_iter() {
            let b = a + PI / 4.0 + k;
            let q = [1.5, 2.2, 2.9, 3.5, 4.1]
                .into_iter()
                .enumerate()
                .into_iter()
                .map(|(j, r)| d(b + 0.12 * (-1.0_f64).powf(j as f64) / (0.6 + 0.4 * r), r, 0.35))
                .collect::<Vec<_>>();
            ops.push(add(loft_cord(&q, &[cfg.pick(0.23, 0.42); 5]), 0.03));
        }
    }
    ops.push(add(Sphere(c + w * 0.3, 1.05), 0.05));
    ops.push(add(Ring(c + w * 0.5, w.unit(), 1.35, cfg.pick(0.24, 0.4)), 0.03));
    // the rock it leans on
    let n3 = Noise3::new(2.2, 77);
    for (q, r) in [
        (v(6.4, 11.4, 0.6), v(3.0, 2.0, 4.2)),
        (v(10.6, 12.6, 0.0), v(1.8, 1.7, 3.0)),
        (v(13.6, 16.0, 0.0), v(1.7, 1.4, 1.7)),
        (v(2.6, 15.6, 0.0), v(1.6, 1.3, 1.6)),
    ] {
        let b = Cuboid(q + v(0.0, 0.0, hh), r, 0.9, rot(10.0, -8.0, q[0] * 40.0));
        let (lo, hi) = b.bbox();
        let n3 = n3.clone();
        let rough = move |p: V3| b.at(p) + 0.8 * n3.at(p) + 0.25 * n3.at(p * 2.3).abs();
        ops.push(add(Func(rough, lo - V3::splat(0.8), hi + V3::splat(0.8)), 0.15));
    }
    ops
}

/// What is left of the last one who came up the road.
fn traveller_ops(cfg: &Cfg, hh: f64, g: &Crag) -> Vec<Op> {
    let z = |x: f64, y: f64, dz: f64| v(x, y, hh + g.at(x, y) + dz);
    // skull
    let (cc, rr) = (z(-3.8, -18.6, 1.25), rot(-8.0, 14.0, -24.0));
    let pp = |q: V3| cc + rr * q;
    let mut ops = vec![
        add(Ellipsoid(pp(v(0.0, 0.35, 0.3)), v(1.45, 1.75, 1.45), rr), 0.0),
        add(Ellipsoid(pp(v(0.0, -1.0, -0.75)), v(0.95, 0.85, 0.75), rr), 0.3),
    ];
    for s in [-1.0, 1.0] {
        ops.push(sub(Ellipsoid(pp(v(s * 0.58, -1.45, 0.0)), v(0.42, 0.7, 0.42), rr), 0.06));
        ops.push(add(
            cord(
                cfg,
                &[pp(v(s * 0.5, -1.35, -0.55)), pp(v(s * 1.25, -0.75, -0.5)), pp(v(s * 1.4, 0.1, -0.35))],
                &[0.28, 0.32, 0.28],
            ),
            0.08,
        ));
    }
    ops.push(sub(Ellipsoid(pp(v(0.0, -1.75, -0.5)), v(0.2, 0.4, 0.32), rr), 0.05));
    for x in (if !cfg.fdm { vec![-0.6, -0.2, 0.2, 0.6] } else { vec![] }).into_iter() {
        ops.push(add(Cone(pp(v(x, -1.62, -1.2)), pp(v(x, -1.62, -1.6)), 0.22, 0.22), 0.03));
    }
    // round wicker-and-boss shield, an arrow through it
    let (c, n) = (z(4.0, -20.0, 0.75), v(0.1, -0.35, 0.95).unit());
    let (u, vv, w) = frame(n, UP);
    let m = M3([u, vv, w]);
    ops.push(add(Ellipsoid(c, v(2.9, 2.9, cfg.pick(0.75, 0.9)), m), 0.0));
    ops.push(add(Ring(c, w.unit(), 2.75, cfg.pick(0.36, 0.52)), 0.05));
    ops.push(add(Sphere(c + w * 0.45, 0.8), 0.08));
    if !cfg.fdm {
        ops.extend([(1.35, 0.62), (2.05, 0.45)].into_iter().map(|(r, h)| add(Ring(c + w * h, w.unit(), r, 0.24), 0.04)));
    }
    let d = v(0.35, 0.25, 0.9).unit();
    let a = c + u * 1.5;
    ops.push(add(Cone(a, a + d * 4.4, cfg.pick(0.42, 0.52), cfg.pick(0.42, 0.52)), 0.05));
    for i in 0..3 {
        let k = d.cross(frame(d, UP).0 * (i as f64 * 2.09).cos() + frame(d, UP).1 * (i as f64 * 2.09).sin()).unit();
        ops.push(add(Cone(a + d * 3.1 + k * 0.42, a + d * 4.4 + k * 0.6, cfg.pick(0.32, 0.45), cfg.pick(0.32, 0.45)), 0.05));
    }
    // broken spear
    let r = cfg.r_haft(0.48);
    let (p, q) = (z(-14.8, -13.8, 0.55), z(-8.2, -17.6, 0.5));
    let e = (p - q).unit();
    ops.push(add(Cone(q, p, r, r), 0.0));
    ops.push(add(
        Loft::new(
            &vec![
                {
                    let q0 = p - e * 0.2;
                    [q0[0], q0[1], q0[2], 0.42, 0.5, 0.5]
                },
                {
                    let q0 = p + e * 1.0;
                    [q0[0], q0[1], q0[2], 0.48, 0.95, 0.95]
                },
                {
                    let q0 = p + e * 3.4;
                    [q0[0], q0[1], q0[2], 0.3, cfg.r_feature(0.25), cfg.r_feature(0.25)]
                },
            ],
            Some(UP.cross(e)),
            14,
        )
        .blade(0.0),
        0.08,
    ));
    ops.push(add(Ring(p - e * 0.4, e.unit(), r, 0.24), 0.05));
    ops.push(add(Cone(q, q - e * 0.7 + v(0.2, 0.3, 0.1), r * 0.8, cfg.r_feature(0.3)), 0.05));
    let (p, q) = (z(-9.4, -20.0, 0.5), z(-6.6, -21.0, 0.5));
    ops.push(add(Cone(p, q, r, r), 0.05));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 5353;
    let dd = DIAM;
    let (_, hh, r_top) = base_dims(dd);
    let h = cfg.vox(cfg.pick(0.12, 0.128));
    let crag = Crag::new(seed);
    let (lo, hi) = (v(-24.4, -24.4, hh - 0.9), v(24.4, 24.4, hh + 38.0));
    let mut f = Field::new(lo, hi, h);
    f.map(|p, _| (p[2] - hh - crag.at(p[0], p[1])) * 0.72);
    f.apply_ops(&{
        let mut all: Vec<Op> = gate_ops(cfg, hh, &crag);
        all.extend(sun_ops(cfg, hh, &crag));
        all.extend(traveller_ops(cfg, hh, &crag));
        all
    });
    let mut fig = Field::new(lo, hi, h);
    let mut pinch = pincer_ops(
        cfg,
        hh,
        1.0,
        &[v(2.8, -7.4, 7.2), v(5.6, -9.2, 7.8), v(9.6, -6.9, 9.0), v(12.4, -9.6, 7.4)],
        v(-0.02, -1.0, -0.2),
        0.7,
        0.8,
    );
    pinch.extend(pincer_ops(
        cfg,
        hh,
        -1.0,
        &[v(-2.8, -7.4, 7.2), v(-5.6, -9.6, 8.0), v(-9.8, -8.0, 10.2), v(-11.6, -10.8, 10.4)],
        v(0.16, -1.0, 0.32),
        1.0,
        0.8,
    ));
    fig.apply_ops(&{
        let mut all: Vec<Op> = scorpion_ops(cfg, hh);
        all.extend(leg_ops(cfg, hh, &crag));
        all.extend(pinch);
        all.extend(tail_ops(cfg, hh));
        all
    });
    if !cfg.fdm {
        // granular carapace
        let mut rng = Rng::new(21);
        for _ in 0..70 {
            let (x, y) = (rng.uniform(-4.2, 4.2), rng.uniform(-11.0, -1.4));
            if let Some(q) = fig.surface_point(v(x, y, hh + ZB), UP, 4.0) {
                fig.add(Sphere(q - v(0.0, 0.0, 0.08), rng.uniform(0.26, 0.42)), 0.12);
            }
        }
    }
    for s in [-1.0, 1.0] {
        // median eyes on their ridge, three small ones at each front corner
        if let Some(q) = fig.surface_point(v(s * 0.62, -10.2, hh + ZB), UP, 4.0) {
            fig.add(Ellipsoid(q, v(0.62, 0.85, 0.45), M3::ID), 0.25);
            fig.add(Sphere(q + v(s * 0.12, -0.15, 0.4), cfg.pick(0.42, 0.55)), 0.04);
        }
        for k in 0..cfg.choose(3, 0) {
            let k = k as f64;
            if let Some(q) = fig.surface_point(v(s * (2.2 + 0.42 * k), -11.0 + 0.55 * k, hh + ZB), UP, 4.0) {
                fig.add(Sphere(q, 0.33), 0.04);
            }
        }
    }
    let (mass, arms, det, (chest, hand, grip, waist)) = torso_ops(cfg, hh);
    let mut man = Field::new(lo, hi, h);
    man.apply_ops(&{
        let mut all: Vec<Op> = mass;
        all.extend(arms);
        all.extend(det);
        all
    });
    man.apply_ops(&dress_ops(cfg, chest, waist));
    let (hm, hd) = head_ops(cfg, hh);
    let mut head = Field::new(lo, hi, h);
    head.apply_ops(&hm);
    head.apply_ops(&hd);
    man.d.iter_mut().zip(&head.d).for_each(|(a, &b)| *a = a.min(b));
    let fists = [
        fist_ops(cfg, grip, UP, -AIM * 0.7 + SHOULDER * 0.5, 1.15, 0.6),
        fist_ops(cfg, hand, UP, RIGHT * 0.8 - AIM * 0.7, 1.12, 0.4),
    ];
    let mut bow = bow_ops(cfg, hand, grip);
    for [b, d] in fists {
        bow.extend(b);
        bow.extend(d);
    }
    man.apply_ops(&bow);
    for ((a, &b), &c) in f.d.iter_mut().zip(&fig.d).zip(&man.d) {
        *a = a.min(b).min(c);
    }
    f.map(|_, dist| dist - cfg.pick(0.0, 0.06)); // carry fringe, fingers and claw tips over the minimum wall
    f.map(|p, dist| dist.max(hh - 0.6 - p[2]));
    f.map(|p, dist| dist.max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.25)));
    f.fill_voids();
    let mut m = f.to_solid()?;
    if !cfg.draft {
        // merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.01);
    }
    let out = no_specks(&bevel_base(dd, cfg).union(&m), 400)?;
    let parts = common::largest(out);
    figure(parts, &[("top", HEAD[2] + 3.4)])
}
