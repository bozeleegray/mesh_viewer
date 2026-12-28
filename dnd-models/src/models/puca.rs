//! Puca, Large, 50 mm base: the shapeshifter of Irish folklore as the black horse it likes best, down on one knee
//! with its head turned and every tooth showing, offering the next traveller a ride home. The last one took it up on
//! that: his legs stick out of the boghole behind it.
use crate::Built;
use crate::Cfg;
use crate::Manifold;
use crate::Result;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::V3;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::smoothstep;
use crate::geom::v;
use crate::kits::common;
use crate::kits::monster::loft::Loft;
use crate::kits::monster::loft::cord;
use crate::kits::monster::loft::curve;
use crate::kits::monster::loft::curve3;
use crate::kits::monster::loft::lock;
use crate::kits::monster::loft::muscle;
use crate::kits::monster::loft::row;
use crate::kits::monster::num::arclen;
use crate::kits::monster::num::gradient;
use crate::kits::monster::num::interp3;
use crate::mesh::no_specks;
use crate::noise::Noise2;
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

const DIAM: f64 = 50.0;
/// boghole: center and radii
const POOL: (f64, f64, f64, f64) = (-13.6, -7.6, 6.3, 5.6);
/// bog level above the base top
const WATER: f64 = 0.55;

/// A point given above the base top.
type Above<'a> = &'a dyn Fn(f64, f64, f64) -> V3;

/// Pastern and hoof from the fetlock to the middle of the sole at `toe`. Returns the hoof axis.
fn hoof(cfg: &Cfg, f: &mut Field, fet: V3, toe: V3, r: f64, flat: bool) -> V3 {
    let ax = (toe - fet).unit();
    f.add(Cone(fet, fet + (toe - fet) * 0.62, 0.92, 0.95), 0.3);
    let c = fet + (toe - fet) * 0.55;
    let n = if flat { v(0.0, 0.0, 1.0) } else { -ax }; // normal of the flat sole
    let l = (toe - c).len();
    let hollow = cfg.pick(0.45, 0.2);
    let horn = move |p: V3| {
        let d = p - c;
        let t = d.dot(ax);
        let q = (d.dot(d) - t * t).max(0.0).sqrt();
        let ring = 0.05 * (t.clamp(0.0, l) * 2.0 * PI / 0.62).sin();
        let sole = -(p - toe).dot(n);
        let frog = hollow * (1.0 - q / (0.62 * r)).clamp(0.0, 1.0); // hollow under the foot
        ((q - r * (0.86 + 0.4 * t / l)) * 0.93 + ring).max(sole + frog).max(-t - 0.2)
    };
    let m = r * 1.6;
    f.add(Func(horn, c.min(toe) - V3::splat(m), c.max(toe) + V3::splat(m)), 0.08);
    f.add(Ellipsoid(c + ax * 0.05, V3::splat(r * 0.98), M3::ID), 0.12); // coronet
    ax
}

/// The bog as height fields above the base top. level: (x, y, radius) discs kept level for hooves and knee.
#[derive(Clone)]
struct Land {
    rr: f64,
    level: Vec<(f64, f64, f64)>,
    prints: Vec<(f64, f64)>,
    n1: Noise2,
    n2: Noise2,
    n3: Noise2,
}

impl Land {
    fn new(r_top: f64, seed: u64, level: Vec<(f64, f64, f64)>, prints: &[(f64, f64)]) -> Land {
        Land {
            rr: r_top - 0.25,
            level,
            prints: prints.to_vec(),
            n1: Noise2::new(4.6, seed),
            n2: Noise2::new(1.4, seed + 1),
            n3: Noise2::new(0.6, seed + 2),
        }
    }
    fn pool(&self, x: f64, y: f64) -> f64 {
        (((x - POOL.0) / POOL.2).powi(2) + ((y - POOL.1) / POOL.3).powi(2)).sqrt() + 0.1 * self.n1.at(1.3 * x, 1.3 * y)
    }
    fn top(&self, x: f64, y: f64) -> f64 {
        let (q, r) = (self.pool(x, y), x.hypot(y));
        let mut h = 1.05 + 0.35 * self.n1.at(x, y) + 0.2 * self.n2.at(x, y) + 0.07 * self.n3.at(x, y);
        h += 1.3 * (-((x + 12.5).powi(2) + (y - 12.0).powi(2)) / 40.0).exp(); // knoll under the stone
        for &(px, py, pr) in &self.level {
            let w = smoothstep(pr + 1.0, pr, (x - px).hypot(y - py));
            h = h * (1.0 - w) + 0.95 * w;
        }
        for &(px, py) in &self.prints {
            let e = (x - px).hypot(y - py);
            let gap = smoothstep(0.2, 0.7, (x - px).abs() + (py - y).max(0.0)); // open heel of the print
            h = h - 0.42 * (-((e - 1.05) / 0.42).powi(2)).exp() * gap + 0.18 * (-((e - 1.9) / 0.35).powi(2)).exp();
        }
        h += 0.75 * (-((q - 1.12) / 0.13).powi(2)).exp(); // squeezed-up lip
        let s = (x - POOL.0).hypot(y - POOL.1);
        let water = WATER + 0.15 * (2.0 * PI * (s - 2.2) / 1.45).cos() * (-s / 6.0).exp();
        let w = smoothstep(1.06, 0.92, q);
        h = h * (1.0 - w) + water * w;
        let w = smoothstep(self.rr + 0.1, self.rr - 1.6, r).powf(0.6);
        h * w - 0.15 * (1.0 - w) // just under the base top at the rim
    }
}

/// Head in the frame L (x its left, -y toward the muzzle, z the forehead side): lips drawn back off a grin.
fn head(cfg: &Cfg, f: &mut Field, l: Local) {
    let p = |q: V3| l.p(q);
    let up = l.r.0[2];
    let at = |y: f64, z: f64, w: f64, a: f64, b: f64| row(p(v(0.0, y, z)), w * l.s, a * l.s, b * l.s);
    f.add(
        Loft::new(
            &[
                at(0.9, -0.5, 1.25, 1.3, 1.5),
                at(-1.0, 0.0, 1.75, 1.5, 1.7),
                at(-2.8, 0.0, 1.78, 1.4, 1.8),
                at(-5.0, 0.0, 1.32, 1.12, 1.5),
                at(-7.4, -0.1, 1.12, 0.95, 1.35),
                at(-9.0, -0.2, 1.2, 1.0, 1.35),
                at(-10.1, -0.4, 1.0, 0.75, 1.1),
            ],
            Some(up),
            16,
        ),
        0.8,
    );
    for sx in [-1.0, 1.0] {
        f.add(l.ball(v(sx * 1.15, -1.3, -1.1), v(0.78, 1.85, 1.75)), 0.5); // round cheek
        f.add(l.cone(v(sx * 1.7, -2.4, -0.2), v(sx * 1.15, -5.4, -0.1), 0.34, 0.24), 0.25); // facial crest
        f.sub(l.ball(v(sx * 1.62, -4.9, 0.6), v(0.32, 1.4, 0.34)), 0.3); // hollow face above it
        f.sub(l.ball(v(sx * 1.3, -0.3, 1.45), v(0.42, 0.7, 0.45)), 0.3); // temple
        f.add(l.ball(v(sx * 0.45, -9.7, -1.65), v(0.62, 0.75, 0.42)), 0.3); // chin
        // nostril: raised rim round a deep comma
        f.add(l.ball(v(sx * 0.85, -9.3, 0.2), v(0.45, 0.85, 0.6)), 0.3);
        f.sub(l.ell(v(sx * 1.32, -9.4, 0.24), v(cfg.pick(0.55, 0.42), 0.44, 0.3), rot(-25.0, 0.0, 0.0)), 0.08);
    }
    // the grin: a trench along both lips and round the muzzle, corners pulled up, with square teeth standing in it
    let mut line = vec![
        v(1.5, -4.0, 0.3),
        v(1.42, -4.9, -0.42),
        v(1.24, -6.3, -0.82),
        v(1.17, -7.7, -0.9),
        v(1.2, -9.0, -0.9),
        v(0.92, -10.25, -0.88),
        v(0.0, -10.95, -0.88),
    ];
    for i in (0..line.len() - 1).rev() {
        let q = line[i];
        line.push(v(-q[0], q[1], q[2]));
    }
    let cc = curve3(&line, 61);
    let u = linspace(-1.0, 1.0, 61).collect::<Vec<_>>();
    let rad = u.iter().map(|t| 0.2 + 0.55 * smoothstep(0.0, 0.22, 1.0 - t.abs())).collect::<Vec<_>>();
    let lip = u.iter().map(|t| 0.14 + 0.16 * smoothstep(0.0, 0.2, 1.0 - t.abs())).collect::<Vec<_>>();
    let trench = (0..61).step_by(3).map(|i| row(p(cc[i]), 0.5, rad[i], rad[i])).collect::<Vec<_>>();
    f.sub(Loft::new(&trench, Some(up), 40).cap(1.0), 0.2);
    let inner = cc.iter().map(|q| v(q[0] * 0.8, q[1] + 0.28, q[2])).collect::<Vec<_>>();
    let teeth = (3..58).step_by(3).map(|i| row(p(inner[i]), 0.4, rad[i] * 0.95, rad[i] * 0.95)).collect::<Vec<_>>();
    f.add(Loft::new(&teeth, Some(up), 40).cap(1.0), 0.0); // the band of teeth
    // outward normal of the row
    let face = gradient(&inner)
        .iter()
        .zip(&inner)
        .map(|(t, &q)| {
            let o = v(t[1], -t[0], 0.0).unit();
            let side = o.dot(q - v(0.0, -7.0, 0.0));
            let sign = if side > 0.0 {
                1.0
            } else if side < 0.0 {
                -1.0
            } else {
                0.0
            };
            q + o * sign * 0.46
        })
        .collect::<Vec<_>>();
    let acc = arclen(&inner);
    for t in linspace(2.0, acc[acc.len() - 1] - 2.0, 13) {
        // gaps between the teeth
        let c = interp3(t, &acc, &face);
        let a = 0.8 * interp(t, &acc, &rad);
        f.sub(l.cone(c - v(0.0, 0.0, a), c + v(0.0, 0.0, a), 0.21, 0.21), 0.08);
    }
    let bite = (4..57).step_by(2).map(|i| p(face[i])).collect::<Vec<_>>();
    f.sub(cord(&bite, &vec![0.2; bite.len()]), 0.1); // the bite
    for sg in [-1.0, 1.0] {
        // lips
        let lips = (0..61)
            .step_by(3)
            .map(|i| row(p(v(cc[i][0], cc[i][1], cc[i][2] + sg * (rad[i] + 0.12))), lip[i], lip[i], lip[i]))
            .collect::<Vec<_>>();
        f.add(Loft::new(&lips, Some(up), 40), 0.2);
    }
    for sx in [-1.0, 1.0] {
        for j in 0..2 {
            // cheek creased by the grin
            let j = j as f64;
            let c = [0.5, 0.0, -0.75, -1.3].map(|z| p(v(sx * (1.86 - 0.1 * j), -3.5 + 0.62 * j - 0.55, z + 0.1 * j)));
            f.sub(cord(&c, &[0.1, 0.22, 0.22, 0.1]), 0.25);
        }
        // eye: big, wide open, with a goat's slot for a pupil
        let e = v(sx * 1.4, -2.55, 0.66);
        f.sub(l.ball(e + v(sx * 0.35, 0.0, 0.0), v(0.5, 1.2, 1.0)), 0.45);
        f.add(l.sphere(e, 0.86), 0.0);
        let a = v(sx * 0.95, -0.25, 0.2).unit();
        let vv = (v(0.0, 0.0, 1.0) - a * a[2]).unit();
        let w = a.cross(vv);
        for (a0, a1, b) in [(8.0, 172.0, 0.24), (188.0, 352.0, 0.2)] {
            let lid = linspace(a0, a1, 9)
                .map(f64::to_radians)
                .map(|q| p(e + a * 0.34 + (w * 1.08 * q.cos() + vv * 0.82 * q.sin()) * 0.86))
                .collect::<Vec<_>>();
            f.add(cord(&lid, &[b; 9]), 0.22);
        }
        f.sub(l.cone(e + a * 0.87 - w * 0.36, e + a * 0.87 + w * 0.36, 0.25, 0.25), 0.08);
        f.add(l.cone(v(sx * 1.2, -1.5, 1.62), v(sx * 0.95, -3.5, 1.05), 0.3, 0.2), 0.5); // raised brow
        // hare's ears, one cocked forward
        let (b, tip) = (v(sx * 1.05, 0.35, 1.1), if sx < 0.0 { v(sx * 2.5, 2.6, 6.4) } else { v(3.7, 0.4, 5.9) });
        let (ax, op) = ((tip - b).unit(), v(sx * 0.55, -1.0, 0.2).unit());
        let op = (op - ax * op.dot(ax)).unit();
        let (wd, ln) = (ax.cross(op), (tip - b).len());
        let th = cfg.pick(0.5, 0.62);
        let q = |t: f64, dz: f64| b + ax * ln * t - op * (0.5 * (PI * t).sin() - dz);
        let ww = [0.55, 0.9, 1.08, 1.0, 0.72, cfg.pick(0.32, 0.55)];
        let ear = linspace(0.0, 1.0, 6).zip(ww).map(|(t, w)| row(p(q(t, 0.0)), th, w, w)).collect::<Vec<_>>();
        f.add(Loft::new(&ear, Some(l.r * wd), 16).blade(0.0), 0.2);
        let cup = linspace(0.14, 0.86, 5)
            .zip([0.7, 1.0, 1.0, 0.9, 0.5])
            .map(|(t, w)| row(p(q(t, th + 0.22)), 0.38, w * 0.52, w * 0.52))
            .collect::<Vec<_>>();
        f.sub(Loft::new(&cup, Some(l.r * wd), 12).blade(0.0), 0.15);
        // ringed goat horns, sweeping up, back and out
        let h = curve(
            &[
                [sx * 0.6, -0.75, 1.1, 0.85],
                [sx * 0.85, -0.6, 3.0, 0.8],
                [sx * 1.35, 0.6, 5.0, 0.68],
                [sx * 2.1, 2.7, 6.2, 0.55],
                [sx * 3.1, 4.9, 6.0, 0.42],
                [sx * 3.9, 6.3, 5.0, cfg.pick(0.27, 0.5)],
            ],
            58,
        );
        let depth = cfg.pick(0.13, 0.1);
        let horn = h
            .iter()
            .zip(linspace(1.0, 0.2, 58))
            .enumerate()
            .map(|(i, (r, g))| {
                let k = 1.0 + depth * (i as f64 * 2.0 * PI / 4.0).sin() * g;
                row(p(v(r[0], r[1], r[2])), r[3] * k * 0.88, r[3] * k * 1.12, r[3] * k * 1.12)
            })
            .collect::<Vec<_>>();
        f.add(Loft::new(&horn, Some(up), 116), 0.12);
    }
    f.add(l.cone(v(0.0, -1.2, 1.4), v(0.0, -6.8, 0.78), 0.36, 0.28), 0.35); // nasal ridge
}

/// A chain link: a stadium of wire, long along `along`, lying in the plane of along and side.
fn link(cfg: &Cfg, c: V3, along: V3, side: V3) -> impl Prim + 'static {
    let (a, b, r) = (1.25, 0.72, 0.34);
    let along = along.unit();
    let side = (side - along * side.dot(along)).unit();
    let r = cfg.pick(r, 0.52);
    let mut pts = linspace(0.0, 2.0 * PI, 17)
        .map(|q| q + 0.1)
        .map(|q| c + along * (f64::copysign(a - b, q.cos()) + b * q.cos()) + side * b * q.sin())
        .collect::<Vec<_>>();
    pts[16] = pts[0];
    let segs = pts.windows(2).map(|w| Cone(w[0], w[1], r, r)).collect::<Vec<_>>();
    let (lo, hi) = segs.iter().map(|s| s.bbox()).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).expect("segments of the link");
    Func(move |p: V3| segs.iter().map(|s| s.at(p)).fold(f64::INFINITY, f64::min), lo, hi)
}

/// Links along the polyline pts [(point, outward normal)], lying flat and on edge by turns.
fn chain(cfg: &Cfg, f: &mut Field, pts: &[(V3, V3)]) {
    let (q, nn): (Vec<V3>, Vec<V3>) = pts.iter().copied().unzip();
    let s = arclen(&q);
    for (i, t) in common::arange(0.9, s[s.len() - 1] - 0.6, 1.72).enumerate() {
        let (along, nr) = (interp3(t + 0.3, &s, &q) - interp3(t - 0.3, &s, &q), interp3(t, &s, &nn));
        f.add(link(cfg, interp3(t, &s, &q), along, if i % 2 == 0 { along.cross(nr) } else { nr }), 0.04);
    }
}

/// The last rider: legs kicking out of the bog from the thighs up, coat-tails afloat, a hand on the bank.
fn rider(cfg: &Cfg, f: &mut Field, vv: Above, land: &Land) {
    let (cx, cy) = (POOL.0, POOL.1);
    let legs = [
        (v(-1.1, 0.4, 0.2), v(-2.6, 0.7, 6.0), v(-4.0, 1.0, 11.6), v(-0.8, -0.5, 0.45)),
        (v(1.2, -0.3, 0.2), v(2.3, -1.7, 5.8), v(2.6, 2.6, 9.6), v(0.35, 0.3, 0.9)),
    ];
    for (j, (hip, kn, an, toe)) in legs.into_iter().enumerate() {
        let [hip, kn, an] = [hip, kn, an].map(|p| vv(cx + p[0], cy + p[1], p[2]));
        let toe = toe.unit();
        f.add(Cone(hip, kn, 1.75, 1.3), 0.5);
        f.add(Cone(kn, an, 1.25, 0.95), 0.4);
        let w = (an - kn).unit();
        f.add(muscle(kn + w * 0.3 - toe * 0.35, an - w * 1.4 - toe * 0.35, 1.15, 1.15, 0.6), 0.4); // calf
        for (t, r) in [(0.45, 1.6), (0.7, 1.5), (0.9, 1.4)] {
            // trousers slipping and creasing toward the knee
            let (c, d) = (hip + (kn - hip) * t, (kn - hip).unit());
            let u = d.cross(v(0.3, 1.0, 0.2)).unit();
            let o = d.cross(u);
            let q0 = 2.0 * j as f64 + 5.0 * t;
            let crease = linspace(q0, q0 + 4.0, 9)
                .map(|q| c + (u * q.cos() + o * q.sin()) * r * 0.93 + d * 0.35 * q.sin())
                .collect::<Vec<_>>();
            f.add(cord(&crease, &[0.1, 0.2, 0.28, 0.3, 0.3, 0.3, 0.26, 0.2, 0.1]), 0.25);
        }
        // boot: turned-down top, ankle, foot with welt, heel and hobnails; w points out of the sole
        let toe = (toe - w * toe.dot(w)).unit();
        let m = M3([toe.cross(w).unit(), toe, w]);
        let c = an + w * 0.7;
        f.add(Cone(an - w * 2.6, an + w * 0.3, 1.32, 1.08), 0.12);
        let cuff =
            linspace(0.0, 2.0 * PI, 13).map(|q| an - w * 2.6 + (m.0[0] * q.cos() + m.0[1] * q.sin()) * 1.32).collect::<Vec<_>>();
        f.add(cord(&cuff, &[0.34; 13]), 0.1);
        f.add(Ellipsoid(c + toe * 0.9 + w * 0.05, v(1.02, 2.3, 0.95), m), 0.35);
        f.add(Ellipsoid(c + toe * 2.2 + w * 0.15, v(1.0, 1.15, 0.78), m), 0.3);
        let at = c + toe * 1.0 + w * 0.85;
        let sole = move |p: V3| {
            let q = m.inv(p - at);
            let (a, b, e) = (q[0], q[1], q[2]);
            let wd = 0.98 + 0.22 * b.clamp(-2.0, 2.0) / 2.0 - 0.12 * (-((b + 0.4) / 0.6).powi(2)).exp();
            let heel = 0.5 * smoothstep(-0.95, -1.15, b);
            smax(
                ((a / wd).powi(2) + ((b.abs() - 1.35).max(0.0) / 1.05).powi(2)).sqrt() - 1.0,
                (e - 0.32 - heel).max(-e - 0.32),
                0.1,
            ) * 0.8
        };
        f.add(Func(sole, at - V3::splat(4.2), at + V3::splat(4.2)), 0.04);
        if !cfg.fdm {
            for (a, b) in
                [(-0.45, 0.6), (0.45, 0.6), (-0.55, 1.5), (0.55, 1.5), (0.0, 2.1), (0.0, 1.0), (-0.4, -1.1), (0.4, -1.1)]
            {
                f.add(Sphere(c + m.0[0] * a + toe * (1.0 + b) + w * (if b > -1.0 { 1.2 } else { 1.68 }), 0.2), 0.05);
            }
        }
    }
    for (a, l) in [(2.5_f64, 4.0), (3.5, 3.4), (0.4, 3.2)] {
        // coat-tails spread on the water
        let d = v(a.cos(), a.sin(), 0.0);
        let side = d.cross(v(0.0, 0.0, 1.0));
        let tail = lock(cfg, vv(cx, cy, WATER + 0.25) + d * 0.8, d, l, 1.5, side, d + v(0.0, 0.0, 0.04), 0.42, 11, 0.04);
        f.add(tail, 0.25);
    }
    // splash collar round the thighs
    let collar = linspace(0.0, 2.0 * PI, 25)
        .map(|q| vv(cx + 2.9 * q.cos(), cy + 2.4 * q.sin(), WATER + 0.15 + 0.12 * (3.0 * q).sin()))
        .collect::<Vec<_>>();
    f.add(cord(&collar, &[0.42; 25]), 0.4);
    // hand clutching the bank, sleeve awash
    let (hx, hy) = (POOL.0 + 6.0, POOL.1 - 2.6);
    let g = v(0.9, -0.42, 0.0);
    let z = land.top(hx, hy);
    let h = vv(hx, hy, z + 0.6);
    f.add(Cone(vv(hx - 3.2, hy + 1.6, WATER), h - g * 0.6 + v(0.0, 0.0, 0.1), 1.05, 0.72), 0.3);
    f.add(Ellipsoid(h, v(1.0, 0.85, 0.5), rot(0.0, 0.0, -25.0)), 0.25);
    let s = v(-g[1], g[0], 0.0) / 0.99;
    for i in 0..4 {
        let fi = i as f64;
        let p = h + g * 0.7 + s * (fi - 1.5) * cfg.pick(0.56, 0.62);
        let mut e = p + g * (1.5 - 0.15 * (fi - 1.3).abs()) + s * (fi - 1.5) * 0.12;
        e = v(e[0], e[1], vv(0.0, 0.0, land.top(e[0], e[1]))[2] + 0.12);
        f.add(cord(&[p, (p + e) / 2.0 + v(0.0, 0.0, 0.42), e], &[0.32, 0.32, 0.29]), 0.05);
    }
    f.add(cord(&[h - s * 0.7, h - s * 1.3 + g * 0.6, h - s * 1.5 + g * 1.2 - v(0.0, 0.0, 0.35)], &[0.36, 0.33, 0.3]), 0.08);
}

/// Leaning ogham stone: strokes in groups across a scored stem line, lichen, a hollow of weather in the top.
fn stone(cfg: &Cfg, f: &mut Field, vv: Above, land: &Land) {
    let (x, y) = (-13.6, 11.6);
    let (m, c) = (rot(-7.0, 6.0, -14.0), vv(x, y, land.top(x, y) + 7.2));
    let (n1, n2) = (Noise3::new(2.4, 5), Noise3::new(0.7, 6));
    let (mut strokes, mut z) = (vec![], -4.6);
    for (cnt, side) in [(3, 1), (1, 0), (5, 1), (2, -1), (4, 0), (2, 1), (3, -1)] {
        for _ in 0..cnt {
            strokes.push((z, side));
            z += cfg.pick(0.5, 0.56);
        }
        z += 0.42;
    }
    let face = move |p: V3| {
        let d = m.inv(p - c);
        let (a, b, w) = (d[0], d[1], d[2]);
        let t = ((w + 8.5) / 17.0).clamp(0.0, 1.0);
        let (ha, hb) = (2.7 - 0.8 * t.powi(2), 1.75 - 0.45 * t);
        let q = smax(smax(a.abs() - ha, b.abs() - hb, 0.7), w - 8.3 + 0.5 * (a + 0.6).abs() + 0.25 * b, 0.6);
        let q = q + 0.3 * n1.at(p) + 0.08 * n2.at(p);
        // carved on the face turned to the front (b = -hb)
        let front = smoothstep(0.7, 0.2, (b + hb).abs());
        let mut cut = (-(a / 0.17).powi(2)).exp() * f64::from((w - 0.2).abs() < 6.2);
        for &(zs, sd) in &strokes {
            let (lo, hi) = [(-1.25, 0.05), (-0.6, 0.6), (-0.05, 1.25)][(sd + 1) as usize];
            cut = cut.max((-((w - zs - 0.12 * a) / 0.15).powi(2)).exp() * f64::from(a > lo) * f64::from(a < hi));
        }
        (q + 0.36 * cut * front) * 0.8
    };
    f.add(Func(face, c - V3::splat(10.2), c + V3::splat(10.2)), 0.3);
    for (a, b, s) in [(3.2, -1.6, 1.3), (-3.0, -1.2, 1.0), (1.0, 2.6, 1.2)] {
        // packing stones round its foot
        let p = vv(x + a, y + b, 0.0);
        let at = p + v(0.0, 0.0, land.top(p[0], p[1]));
        f.add(Cuboid(at, v(s, s * 0.8, s * 0.6), 0.25, rot(20.0 * a, 12.0 * b, 40.0 * a)), 0.15);
    }
}

/// Arching canes, rooted at both ends, with leaves in threes, thorns and blackberries.
fn bramble(cfg: &Cfg, f: &mut Field, vv: Above, land: &Land, x: f64, y: f64, canes: &[(f64, f64, f64)]) {
    let r0 = cfg.pick(0.42, 0.58);
    let root = vv(x, y, land.top(x, y));
    f.add(Ellipsoid(root, v(1.5, 1.5, 0.8), M3::ID), 0.5);
    for (i, &(a, l, h)) in canes.iter().enumerate() {
        let d = v(a.cos(), a.sin(), 0.0);
        let e = root + d * l;
        let e = v(e[0], e[1], vv(0.0, 0.0, land.top(e[0], e[1]))[2] - 0.2);
        let cc = curve3(
            &[
                root + d * 0.3,
                root + d * l * 0.22 + v(0.0, 0.0, h * 0.8),
                root + d * l * 0.55 + v(0.0, 0.0, h),
                root + d * l * 0.86 + v(0.0, 0.0, h * 0.5),
                e,
            ],
            15,
        );
        f.add(cord(&cc, &linspace(r0 * 1.15, r0 * 0.9, 15).collect::<Vec<_>>()), 0.1);
        let side = d.cross(v(0.0, 0.0, 1.0));
        for j in (2..14).step_by(3) {
            // leaves in threes, by turns to each side
            let s = side * (if (j + i) % 2 != 0 { 1.0 } else { -1.0 });
            for (t, l) in [(0.0, 2.5), (1.25, 1.8), (-1.25, 1.8)] {
                let q = (s + d * t * 0.9 + v(0.0, 0.0, 0.25)).unit();
                let (across, bend) = (q.cross(v(0.0, 0.0, 1.0)), q - v(0.0, 0.0, 0.6));
                f.add(lock(cfg, cc[j] + s * 0.25, q, l, 0.78, across, bend, 0.26, 6, 0.0), 0.06);
            }
        }
        for j in [4, 7, 10] {
            // berries: drupelets round a core
            let c = cc[j] + v(0.0, 0.0, 0.75) - side * 0.35 * (if (j + i) % 2 != 0 { 1.0 } else { -1.0 });
            f.add(Sphere(c, 0.72), 0.1);
            for k in 0..11 {
                let z = 1.0 - 2.0 * (k as f64 + 0.5) / 11.0;
                let q = 2.4 * k as f64 + j as f64;
                let o = v((1.0 - z * z).sqrt() * q.cos(), (1.0 - z * z).sqrt() * q.sin(), z);
                f.add(Sphere(c + o * 0.64, 0.34), 0.02);
            }
        }
    }
}

/// The rider's felt hat, blown off, crown up on the grass.
fn hat(cfg: &Cfg, f: &mut Field, vv: Above, land: &Land, x: f64, y: f64) {
    let (c, m) = (vv(x, y, land.top(x, y) + 0.15), rot(9.0, -7.0, 35.0));
    let t = cfg.pick(0.34, 0.52);
    let felt = move |p: V3| {
        let q = m.inv(p - c);
        let (u, o, w) = (q[0], q[1], q[2]);
        let r = ((u / 1.12).powi(2) + o * o).sqrt();
        let brim = 0.4 + 0.1 * (3.0 * o.atan2(u)).sin() + 0.035 * r * r;
        let disc = smax(r - 3.0, (w - brim).abs() - t, 0.25);
        let band = 0.16 * f64::from((w - 1.1).abs() < 0.35);
        let crown = smax(r - 1.75 + 0.12 * w - band, w - 2.9 + 0.7 * (-(o / 0.55).powi(2)).exp() * f64::from(u.abs() < 2.4), 0.4);
        disc.min(crown.max(-w - 0.6)) * 0.72
    };
    f.add(Func(felt, c - V3::splat(4.2), c + V3::splat(4.2)), 0.12);
}

/// The head with its forelock and the goat's beard.
fn face(cfg: &Cfg, g: &mut Field, hl: Local) {
    head(cfg, g, hl);
    for (x, l) in [(-0.75, 3.6), (-0.25, 4.6), (0.3, 4.2), (0.8, 3.4)] {
        // forelock, falling between the eyes
        let (side, bend) = (hl.r * v(1.0, 0.0, 0.0), hl.r * v(x * 0.45, -1.0, -0.12));
        let o = hl.p(v(x * 0.6, 0.1, 1.5));
        g.add(lock(cfg, o, hl.r * v(x * 0.4, -0.5, 0.75), l, 0.6, side, bend, 0.34, 11, 0.1), 0.15);
    }
    for i in 0..9 {
        // goat's beard
        let a = (i - 4) as f64;
        let o = hl.p(v(0.16 * a, -9.0 + 0.28 * a.abs(), -1.75));
        let l = 4.9 - 0.62 * a.abs() - 0.5 * (i % 2) as f64;
        let d = v(0.12 * a * 0.8, 0.12 * a * -0.3, -1.0);
        g.add(lock(cfg, o, d, l, 0.55, hl.r.0[0], v(0.1 + 0.07 * a, 0.45, -1.0), 0.34, 11, 0.1), 0.1);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1031;
    let dd = DIAM;
    let (rr, hh, r_top) = base_dims(dd);
    let h = cfg.vox(cfg.pick(0.161, 0.165));
    let mut rng = Rng::new(seed);
    let vv = move |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_top, -24.6, hh - 0.6), v(r_top, 24.6, hh + 36.5), h);
    // barrel pitched down into the bow; neck lifted, arched and turned to its left
    let dors = v(0.0, -0.36, 1.0).unit();
    let at = |x: f64, y: f64, z: f64, w: f64, a: f64, b: f64| row(vv(x, y, z), w, a, b);
    let barrel = Loft::new(
        &[
            at(0.0, 14.4, 17.6, 2.2, 2.3, 2.6),
            at(0.0, 11.4, 18.0, 3.8, 3.4, 3.6),
            at(0.0, 7.2, 17.2, 4.2, 2.9, 4.0),
            at(0.0, 2.8, 15.9, 4.8, 2.9, 4.7),
            at(0.0, -1.8, 14.3, 4.7, 3.2, 4.9),
            at(0.0, -5.8, 13.0, 3.9, 3.9, 4.7),
            at(0.0, -9.0, 12.6, 2.7, 3.3, 3.6),
        ],
        Some(dors),
        34,
    );
    f.add(&barrel, 0.0);
    let neck = Loft::new(
        &[
            at(0.0, -4.6, 14.6, 2.7, 3.7, 4.4),
            at(0.1, -8.4, 17.6, 2.3, 3.3, 3.9),
            at(0.9, -11.6, 21.2, 1.85, 2.8, 2.9),
            at(1.9, -12.8, 24.6, 1.6, 2.3, 2.1),
            at(2.6, -13.7, 26.4, 1.45, 1.8, 1.6),
        ],
        Some(v(-0.25, 1.0, 0.8).unit()),
        34,
    );
    f.add(&neck, 1.6);
    // legs. Joints: (x, y, z) above the base top; the ground is at 0.95 under each foot
    let q = |sx: f64, a: [(f64, f64, f64); 5]| a.map(|(x, y, z)| vv(sx * x, y, z));
    let hind = Pair([
        q(-1.0, [(2.8, 11.6, 18.0), (3.9, 7.8, 12.8), (3.5, 15.6, 9.2), (3.6, 15.4, 3.8), (3.7, 13.7, 1.0)]),
        q(1.0, [(2.8, 11.2, 18.0), (3.9, 6.2, 13.0), (3.3, 13.0, 8.8), (3.3, 11.4, 3.7), (3.4, 9.6, 1.0)]),
    ]);
    let fore = Pair([
        q(-1.0, [(2.8, -9.2, 11.6), (3.2, -7.0, 8.9), (3.3, -14.2, 6.1), (3.3, -18.0, 3.4), (3.4, -19.4, 1.0)]),
        q(1.0, [(2.8, -8.8, 11.4), (3.3, -5.6, 8.4), (3.4, -11.3, 2.0), (3.4, -5.7, 2.0), (3.5, -3.1, 1.8)]),
    ]);
    let mut feet: Vec<(V3, V3, V3)> = Vec::new(); // fetlock, hoof axis, how the feather falls
    for sx in [-1.0, 1.0] {
        let [hip, st, ho, fe, to] = hind[sx];
        f.add(muscle(hip + v(0.0, 1.4, 1.8), st + v(0.0, 0.6, 0.4), 2.4, 3.5, 0.62), 0.9); // thigh
        f.add(muscle(hip + v(0.0, 2.8, 0.4), ho + (st - ho) * 0.55 + v(0.0, 1.2, 0.0), 1.7, 1.9, 0.6), 0.7); // hamstring
        f.add(Sphere(st, 1.5), 0.7);
        f.add(muscle(barrel.surf(0.42, 118.0, sx, -1.0), st + v(-sx * 0.9, 0.2, 0.4), 1.1, 1.7, 0.6), 1.1); // flank fold
        f.add(Ellipsoid(vv(sx * 3.4, 5.6, 15.2), v(1.3, 1.9, 2.6), M3::ID), 1.4);
        f.add(Cone(st, ho, 1.55, 0.95), 0.5);
        f.add(muscle(st + v(sx * 0.25, 0.3, 0.2), st + (ho - st) * 0.62, 1.4, 1.7, 0.6), 0.5); // gaskin
        f.add(Cone(ho + (st - ho) * 0.55 + v(0.0, 1.7, 0.6), ho + v(0.0, 0.95, 0.75), 0.5, 0.55), 0.3); // Achilles tendon
        f.add(Ellipsoid(ho, v(0.98, 1.18, 1.22), M3::ID), 0.25);
        f.add(Sphere(ho + v(0.0, 0.95, 0.65), 0.62), 0.2); // point of the hock
        f.add(Cone(ho, fe, 0.9, 0.8), 0.3);
        let bk = v(0.0, 0.64, -0.05);
        f.add(Cone(ho + bk, fe + bk * 0.8, 0.45, 0.45), 0.12);
        f.add(Sphere(fe, 1.05), 0.25);
        feet.push((fe, hoof(cfg, &mut f, fe, to, 1.35, true), v(0.0, 0.45, -0.9)));
        let [sh, el, kn, fe, to] = fore[sx];
        f.add(muscle(barrel.surf(0.76, 26.0, sx, -0.9), sh, 1.25, 2.2, 0.58), 0.7); // shoulder blade
        f.add(muscle(sh + v(0.0, -0.4, 0.6), el, 1.6, 1.9, 0.75), 0.6); // upper arm
        f.add(Ellipsoid(vv(sx * 1.3, -9.8, 11.4), v(1.5, 1.35, 2.8), rot(12.0, 0.0, 0.0)), 0.9); // breast
        f.add(Sphere(el + v(0.0, 0.5, 0.3), 1.0), 0.5);
        f.add(Cone(el, kn, 1.3, 0.92), 0.5);
        f.add(muscle(el, el + (kn - el) * 0.62, 1.4, 1.65, 0.6), 0.5);
        f.add(Ellipsoid(kn, v(1.08, 1.15, 1.15), M3::ID), 0.25);
        f.add(Cone(kn, fe, 0.88, 0.8), 0.25);
        let w = (fe - kn).unit();
        let mut bk = if sx > 0.0 { v(0.0, 0.25, 0.6) } else { v(-1.0, 0.0, 0.0).cross(w).unit() * -0.6 };
        if sx < 0.0 && bk[2] > 0.0 {
            bk = -bk;
        }
        f.add(Cone(kn + bk, fe + bk * 0.8, 0.45, 0.45), 0.12);
        f.add(Sphere(fe, 1.05), 0.25);
        let fall = if sx > 0.0 { v(0.0, 0.45, -0.7) } else { v(0.0, 0.7, -0.7) };
        feet.push((fe, hoof(cfg, &mut f, fe, to, 1.35, sx < 0.0), fall));
    }
    // modelling on the lofts: a trace of ribs, hip bones, muscle edges and veins
    for sx in [-1.0, 1.0] {
        for j in 0..3 {
            let t0 = 0.42 + 0.06 * j as f64;
            let pts = (55..135)
                .step_by(13)
                .map(|a| barrel.surf(t0 + 0.028 - 0.045 * (a as f64).to_radians().sin(), a as f64, sx, 0.3))
                .collect::<Vec<_>>();
            let rs =
                (0..pts.len()).map(|i| 0.1 + 0.25 * (PI * (i as f64 + 1.0) / (pts.len() as f64 + 1.0)).sin()).collect::<Vec<_>>();
            f.sub(cord(&pts, &rs), 0.9);
        }
        let p = barrel.surf(0.27, 48.0, sx, -0.35);
        f.add(muscle(p + v(0.0, -1.3, 0.1), p + v(0.0, 1.7, -0.1), 0.8, 0.9, 0.5), 0.6);
        let vein = linspace(0.12, 0.88, 8).map(|t| neck.surf(t, 118.0 - 25.0 * t, sx, 0.0)).collect::<Vec<_>>();
        f.add(cord(&vein, &[0.45; 8]), 0.5);
        let vein = linspace(0.2, 0.85, 7).map(|t| neck.surf(t, 150.0 - 10.0 * t, sx, -0.02)).collect::<Vec<_>>();
        f.add(cord(&vein, &[0.28; 7]), 0.2);
        let el = fore[sx][1];
        let a = barrel.surf(0.72, 45.0, sx, 0.15);
        let x1 = |p: V3, x: f64| v(sx * x, p[1], p[2]);
        f.sub(cord(&[a, x1((a + el) / 2.0 + v(0.0, 1.0, 0.0), 5.2), x1(el + v(0.0, 1.6, 1.6), 4.9)], &[0.25, 0.4, 0.25]), 1.0);
    }
    let rump = linspace(0.06, 0.3, 6).map(|t| barrel.surf(t, 0.0, 1.0, 0.2)).collect::<Vec<_>>();
    f.sub(cord(&rump, &[0.2, 0.4, 0.45, 0.45, 0.35, 0.15]), 0.6); // double rump
    // head
    let hl = Local { c: vv(3.0, -14.2, 27.0), r: rot(0.0, 0.0, 40.0) * rot(34.0, 0.0, 0.0) * rot(0.0, 8.0, 0.0), s: 1.12 };
    let (n1, n2) = (Noise3::new(0.6, seed), Noise3::new(1.7, seed + 5));
    f.ripple(0.4, |p| 0.02 * n1.at(p) + 0.03 * n2.at(p));

    // chain: round the base of the neck, a loose end hanging down the breast to the ground
    let mut ring: Vec<(V3, V3)> = Vec::new();
    for a in linspace(-0.93 * PI, 0.93 * PI, 41) {
        let p = neck.surf(0.3, a.to_degrees().abs(), if a > 0.0 { 1.0 } else { -1.0 }, 0.22);
        let c = neck.at_t(0.3).0;
        ring.push((p, (p - c).unit()));
    }
    chain(cfg, &mut f, &ring);
    let e = ring[ring.len() - 1].0;
    let drop = [
        e,
        e + v(0.7, -1.4, -2.0),
        vv(1.2, -12.6, 6.5),
        vv(1.0, -13.4, 2.6),
        vv(1.6, -15.0, 1.45),
        vv(4.0, -16.6, 1.4),
        vv(7.2, -16.0, 1.4),
        vv(9.0, -17.4, 1.4),
    ];
    let loose = curve3(&drop, 40)
        .into_iter()
        .map(|p| (p, if p[2] < hh + 2.0 { v(0.0, 0.0, 1.0) } else { v(0.0, -1.0, 0.01) }))
        .collect::<Vec<_>>();
    chain(cfg, &mut f, &loose);

    // mane
    let wind = v(0.0, 1.0, 0.1);
    for (k, (off, n, sp)) in
        [(0.75, 13, 0.75), (-0.75, 13, -0.75), (0.35, 12, 0.4), (-0.3, 12, -0.35), (0.0, 12, 0.08)].into_iter().enumerate()
    {
        for (i, t) in linspace(0.02, 0.97, n).enumerate() {
            let (c, tt, u, ss, r) = neck.at_t(t);
            let ss = if ss[0] > 0.0 { ss } else { -ss };
            let o = c + u * (r[1] - 0.45) + ss * off;
            let l = (if k < 2 { 8.2 } else { 7.0 }) * (0.72 + 0.4 * (PI * 1.0_f64.min(t + 0.1)).sin()) * rng.uniform(0.85, 1.15);
            let jitter = V3(std::array::from_fn(|_| rng.uniform(-0.12, 0.12)));
            let d = (u * (0.55 + 0.12 * k as f64) + ss * sp + wind * 0.55 + jitter).unit();
            let b = (ss * sp * 0.9 + wind * 0.75 + v(0.0, 0.0, -0.95 + 0.28 * k as f64 + rng.uniform(-0.15, 0.15))).unit();
            let w = rng.uniform(0.75, 1.05);
            let wob = rng.uniform(0.05, 0.1) * (if (i + k) % 2 != 0 { 1.0 } else { -1.0 });
            f.add(lock(cfg, o, d, l, w, tt, b, 0.34, 11, wob), 0.16);
        }
    }
    // tail: carried high, then falling in long locks
    let dock = vv(0.0, 15.0, 17.6);
    f.add(Cone(vv(0.0, 13.2, 17.8), dock, 1.5, 1.15), 0.7);
    let tl = Loft::new(
        &[
            row(dock, 1.0, 1.0, 1.0),
            at(0.1, 17.0, 19.0, 1.0, 1.1, 1.1),
            at(0.5, 19.0, 18.4, 1.1, 1.2, 1.2),
            at(0.9, 20.2, 15.2, 1.2, 1.2, 1.2),
            at(1.1, 20.5, 10.6, 1.0, 1.1, 1.1),
            at(1.0, 20.3, 6.6, 0.7, 0.8, 0.8),
        ],
        Some(v(1.0, 0.0, 0.0)),
        16,
    );
    f.add(&tl, 0.4);
    for i in 0..34 {
        let t = 0.1 + 0.86 * (i as f64 / 33.0).powf(1.05);
        let (c, tt, u, ss, r) = tl.at_t(t);
        let a = 2.4 * i as f64;
        let e = u * a.cos() + ss * a.sin();
        let l = (8.4 - 3.4 * t) * rng.uniform(0.85, 1.12);
        let d = (tt + e * 0.55).unit();
        let b = v(0.3 * e[0] + rng.uniform(-0.12, 0.12), 0.12 * e[1] - 0.1 * t, -1.0).unit();
        let w = rng.uniform(0.8, 1.1);
        let wob = 0.08 * (if i % 2 != 0 { 1.0 } else { -1.0 });
        f.add(lock(cfg, c + e * r[0] * 0.55, d, l, w, d.cross(e), b, 0.34, 11, wob), 0.16);
    }
    // feathered fetlocks
    for &(fe, ax, fall) in &feet {
        let s1 = v(1.0, 0.0, 0.0);
        let fwd = s1.cross(ax).unit();
        let rear = if fwd[1] + fwd[2] > 0.0 { fwd } else { -fwd }; // the palmar side: behind, or on top where the foot is folded
        for ring in 0..2 {
            for i in 0..9 {
                let a = (-128.0 + 32.0 * i as f64 + 16.0 * ring as f64).to_radians();
                let e = rear * a.cos() + s1 * a.sin();
                let l = (if ring != 0 { 2.4 } else { 1.7 }) * (0.8 + 0.3 * 0.0_f64.max(a.cos()));
                let d = (e * 0.6 + ax * 0.85).unit();
                let o = fe + ax * (0.45 - 0.75 * ring as f64) + e * 0.65;
                let bend = (ax * 0.8 + fall * 0.4 + e * 0.3).unit();
                f.add(lock(cfg, o, d, l, 0.75, d.cross(e), bend, 0.28, 7, 0.05), 0.12);
            }
        }
    }

    // the hill
    let mut level = Vec::new();
    for legs in [hind, fore] {
        for sx in [1.0, -1.0] {
            let toe = legs[sx][4];
            level.push((sx * toe[0].abs(), toe[1], 1.9));
        }
    }
    level.extend([(3.4, -11.3, 1.6), (3.4, -6.5, 1.8)]);
    let land = Land::new(r_top, seed, level, &[(9.6, 10.6), (12.6, 15.6), (-9.2, 3.0), (8.6, -9.4)]);
    let bog = land.clone();
    let ground = move |p: V3| (p[2] - hh - bog.top(p[0], p[1])) * 0.8;
    f.add(Func(ground, v(-r_top, -r_top, hh - 0.6), v(r_top, r_top, hh + 3.6)), 0.12);
    rider(cfg, &mut f, &vv, &land);
    stone(cfg, &mut f, &vv, &land);
    bramble(cfg, &mut f, &vv, &land, 15.6, 2.0, &[(1.8, 7.6, 5.4), (2.9, 6.0, 4.2), (4.5, 7.2, 5.0), (0.2, 5.4, 4.0)]);
    bramble(cfg, &mut f, &vv, &land, -6.6, 18.4, &[(0.1, 6.0, 4.4), (2.7, 6.0, 4.6), (4.6, 5.0, 3.4)]);
    hat(cfg, &mut f, &vv, &land, 13.4, -12.4);
    for (x, y, s) in [
        (-7.2_f64, -17.6_f64, 1.1),
        (-19.6, 1.8, 1.0),
        (-16.0, -15.6, 0.9),
        (18.8, -7.4, 1.1),
        (19.6, 9.2, 1.0),
        (11.0, 19.0, 1.0),
        (-8.8, 7.2, 0.9),
        (-18.4, 7.8, 0.9),
        (6.6, 4.6, 0.8),
        (-6.6, -3.4, 0.7),
    ] {
        // grass
        let c = vv(x, y, land.top(x, y) - 0.25);
        for j in 0..cfg.choose(10, 6) {
            let (q0, w) = (2.4 * j as f64 + x, ((j as f64 + 0.3) / cfg.choose(10, 6) as f64).sqrt());
            let mut d = v(q0.cos(), q0.sin(), 0.0) * w;
            if x.hypot(y) > 19.5 {
                // near the rim: lean in, not over the edge
                let o = v(x, y, 0.0) / x.hypot(y);
                d = d - o * (0.85 * 0.0_f64.max(d.dot(o)));
            }
            let l = s * rng.uniform(3.8, 5.4) * (1.1 - 0.3 * w);
            let (side, bend) = (v(-q0.sin(), q0.cos(), 0.0), d * 1.3 + v(0.0, 0.0, 0.45));
            f.add(lock(cfg, c + d * 0.8 * s, d * 0.3 + v(0.0, 0.0, 1.0), l, 0.5, side, bend, 0.28, 7, 0.0), 0.06);
        }
    }
    for _ in 0..14 {
        // stones
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(8.0, 22.0));
        let (x, y) = (r * a.cos(), r * a.sin());
        if land.pool(x, y) > 1.2 {
            let s = rng.uniform(0.5, 1.0);
            let at = vv(x, y, land.top(x, y) + 0.1);
            let turn = rot(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), rng.uniform(0.0, 180.0));
            f.add(Ellipsoid(at, v(s, s * 0.75, s * 0.6), turn), 0.1);
        }
    }
    // the face, on this grid and once more on a finer one
    let (lo, hi) = (v(-3.4, -12.6, -7.6), v(3.4, -1.5, 3.2)); // the box (head frame) taken from the fine grid
    let mut cor = Vec::new();
    for x in [lo[0], hi[0]] {
        for y in [lo[1], hi[1]] {
            for z in [lo[2], hi[2]] {
                cor.push(hl.p(v(x, y, z)));
            }
        }
    }
    let (a, b) = cor.iter().fold((cor[0], cor[0]), |(a, b), &p| (a.min(p), b.max(p)));
    let mut g = f.refined(a - V3::splat(0.4), b + V3::splat(0.4), cfg.vox(0.1));
    face(cfg, &mut f, hl);
    face(cfg, &mut g, hl);

    if cfg.fdm {
        f.map(|_, dist| dist - 0.04);
        g.map(|_, dist| dist - 0.04);
    }
    f.map(|pt, dist| dist.max((hh - 0.55 - pt[2]).max(if pt[2] < hh + 1.5 { pt[0].hypot(pt[1]) - (r_top - 0.2) } else { -9.0 })));
    f.map(|pt, dist| dist.max(pt[0].hypot(pt[1]) - (rr - 0.25)));
    // fill the air pockets left where locks and muscles overlap: air not joined to the outside
    f.fill_voids();
    g.fill_voids();
    let head_top = hl.p(v(0.0, -1.0, 1.5))[2] - hh;
    let cube = |e: f64| {
        let size = (hi - lo) * hl.s + V3::splat(2.0 * e);
        let (m, c) = (hl.r, hl.p((lo + hi) / 2.0));
        Manifold::cube(size[0], size[1], size[2], true)
            .transform(&std::array::from_fn(|i| if i < 9 { m.0[i / 3][i % 3] } else { c[i - 9] }))
    };
    let m = f.to_solid()?.difference(&cube(-0.03)).union(&g.to_solid()?.intersection(&cube(0.0)));
    let m = common::largest(no_specks(&m, 60)?);
    figure(bevel_base(dd, cfg).union(&m), &[("head_top", head_top)])
}
