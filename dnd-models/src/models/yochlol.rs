//! Yochlol, Medium, 25 mm base: a handmaiden of the spider queen, a column of molten slime with one great eye, rearing out of
//! its puddle with its tentacles raised, the face of a drow sinking into its flank.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, modulo, rot, v};
use crate::kits::common::{arange, largest};
use crate::kits::human::Pchip;
use crate::kits::spined::trim;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// The column: height above the base top, axis x, axis y, radius.
const SPINE: [[f64; 4]; 11] = [
    [-0.5, 1.6, 1.4, 8.2],
    [0.8, 1.6, 1.4, 7.0],
    [2.5, 1.7, 1.5, 5.7],
    [6.0, 1.9, 1.6, 4.7],
    [11.0, 1.9, 1.6, 4.0],
    [15.0, 1.4, 1.2, 3.9],
    [19.0, 0.7, 0.5, 4.3],
    [22.5, 0.2, -0.2, 4.3],
    [25.5, 0.1, -0.5, 3.5],
    [27.6, 0.3, -0.4, 2.2],
    [28.8, 0.4, -0.3, 0.5],
];

struct Column([Pchip; 3]);

impl Column {
    fn new() -> Column {
        let col = |i: usize| SPINE.iter().map(|r| r[i]).collect::<Vec<_>>();
        Column([1, 2, 3].map(|i| Pchip::new(col(0), col(i))))
    }
    /// Axis x, axis y and radius at height z.
    fn at(&self, z: f64) -> [f64; 3] {
        let z = z.clamp(SPINE[0][0], SPINE[10][0]);
        [self.0[0].at(z), self.0[1].at(z), self.0[2].at(z)]
    }
    /// Point on the column at azimuth a (0 = front, + = its left) and height z, moved outward by `out`.
    fn skin(&self, a: f64, z: f64, out: f64) -> V3 {
        let [x, y, r] = self.at(z);
        v(x + (r + out) * a.sin(), y - (r + out) * a.cos(), z)
    }
}

/// Center of the shrine stone.
const STONE: (f64, f64) = (-6.7, 3.6);

/// Control points (height above the base top), root radius, tip radius. The sixth comes out of the back of the column, then
/// down round the shrine stone.
fn tentacles() -> Vec<(Vec<V3>, f64, f64)> {
    let five: [(&[[f64; 3]], f64, f64); 5] = [
        (
            &[
                [-1.5, 0.3, 18.5],
                [-5.2, -0.8, 19.0],
                [-9.0, -1.6, 22.0],
                [-10.1, -1.4, 26.6],
                [-8.0, -1.0, 30.4],
                [-5.4, -1.2, 30.2],
                [-5.2, -1.6, 27.8],
                [-6.7, -1.7, 27.3],
            ],
            1.6,
            0.6,
        ),
        (
            &[
                [2.0, 0.3, 19.0],
                [6.0, 0.0, 18.4],
                [9.8, -0.6, 21.0],
                [10.4, 0.2, 25.8],
                [8.2, 1.2, 30.0],
                [8.0, 1.6, 33.4],
                [10.0, 1.4, 35.0],
            ],
            1.6,
            0.55,
        ),
        (
            &[
                [0.8, -1.4, 15.5],
                [-2.4, -5.8, 14.0],
                [-5.6, -8.4, 14.0],
                [-7.8, -8.0, 17.0],
                [-7.0, -8.0, 20.4],
                [-4.9, -8.8, 20.6],
                [-4.8, -9.2, 18.7],
            ],
            1.45,
            0.55,
        ),
        (
            &[
                [1.2, 2.0, 18.0],
                [2.6, 6.4, 19.0],
                [4.8, 9.2, 22.4],
                [4.2, 9.6, 27.4],
                [1.0, 8.2, 31.0],
                [-1.6, 7.4, 30.2],
                [-1.6, 7.6, 28.0],
            ],
            1.55,
            0.6,
        ),
        (
            &[
                [2.4, 1.8, 14.5],
                [6.6, 3.8, 13.4],
                [9.8, 4.0, 9.6],
                [10.6, 1.8, 5.2],
                [10.3, -1.2, 1.7],
                [9.4, -4.0, 0.8],
                [7.4, -6.2, 0.7],
            ],
            1.5,
            0.6,
        ),
    ];
    let mut all: Vec<_> = five.into_iter().map(|(p, r0, r1)| (p.iter().map(|&q| V3(q)).collect(), r0, r1)).collect();
    let mut coil = vec![v(0.2, 2.6, 17.0), v(-2.2, 6.6, 15.6), v(-4.6, 7.8, 11.6)];
    coil.extend((0..11).map(f64::from).map(|i| {
        let a = (100.0 + 50.0 * i).to_radians();
        v(STONE.0 + 2.75 * a.cos(), STONE.1 + 2.3 * a.sin(), 8.0 - 0.6 * i)
    }));
    all.push((coil, 1.4, 0.55));
    all
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1173;
    let (r_b, h, r_top) = base_dims(DIAM);
    let up = v(0.0, 0.0, h);
    let rf = |r| cfg.r_feature(r);
    let mut rng = Rng::new(SEED);
    let mut f = Field::new(v(-r_b, -r_b, h - 0.7), v(r_b, r_b, h + 36.6), cfg.vox(0.129));
    let nz = Noise3::new(1.0, SEED);
    let col = Column::new();

    // column: soft vertical folds that deepen toward the floor
    let folds = |p: V3| {
        let z = p[2] - h;
        let [x, y, r] = col.at(z);
        let (dx, dy) = (p[0] - x, p[1] - y);
        let a = dx.atan2(-dy);
        let low = ((20.0 - z) / 20.0).clamp(0.0, 1.0);
        let fold = (7.0 * a + 0.22 * z).sin() * 0.32 + (12.0 * a - 0.15 * z + 1.3).sin() * 0.18;
        let d = (dx * dx + dy * dy).sqrt() - r - fold * (0.25 + 1.1 * low);
        (d * 0.8).max(z - 28.8)
    };
    f.add(Func(folds, v(-r_b, -r_b, h - 0.7), v(r_b, r_b, h + 28.8)), 0.0);

    // tentacles, each with drips hanging off it
    for (n, (pts, r0, r1)) in tentacles().into_iter().enumerate() {
        let p = spline(&pts.iter().map(|&q| q + up).collect::<Vec<_>>(), 9);
        let rs: Vec<f64> = linspace(0.0, 1.0, p.len())
            .map(|t| r1 + (r0 - r1) * (1.0 - t).powf(0.85) + 0.13 * (t * (30.0 + 3.0 * n as f64)).sin() * (1.0 - 0.6 * t))
            .collect();
        f.add(Tube::new(&p, &rs, true), 1.1);
        f.add(Sphere(p[p.len() - 1], r1 * 1.12), 0.3);
        for u in arange(0.16, 0.62, 0.09) {
            let i = ((u + rng.uniform(-0.02, 0.02)) * (p.len() - 1) as f64) as usize;
            let d = (p[i + 1] - p[i]).unit();
            if d[2].abs() > 0.8 || (n == 5 && u > 0.3) {
                continue;
            }
            let l = rng.uniform(0.7, 2.3);
            let a = p[i] - UP * rs[i] * 0.7;
            let b = a - UP * (0.4 + l);
            f.add(Cone(a, b, 0.62, rf(0.36)), 0.35);
            f.add(Sphere(b, rf(0.52)), 0.2);
        }
    }

    // shrine stone, snapped off at a slant, with a spider carved on it
    let s = Local { c: v(STONE.0, STONE.1, h), r: rot(0.0, 0.0, -14.0) * rot(3.0, -3.0, 0.0), s: 1.0 };
    let slab = Displace(s.cuboid(v(0.0, 0.0, 6.4), v(2.2, 1.45, 7.6), 0.2, M3::ID), |p: V3| 0.08 * nz.at(p * 1.1), 0.25);
    let (cut, q0) = (s.r * v(-0.5, -0.12, 1.0).unit(), s.p(v(0.0, 0.0, 13.4)));
    let (lo, hi) = slab.bbox();
    f.add(Func(|p: V3| slab.at(p).max((p - q0).dot(cut) + 0.35 * nz.at(p * 1.2)), lo, hi), 0.06);
    f.add(s.cuboid(v(0.0, 0.0, 0.5), v(2.7, 2.0, 0.75), 0.2, M3::ID), 0.05);

    // runnels down the column, each ending in a drop
    for j in 0..46 {
        let a = 2.39996 * f64::from(j) + rng.uniform(-0.15, 0.15);
        let front = (modulo(a + PI, 2.0 * PI) - PI).abs() < 0.75;
        let z0 = if front { rng.uniform(5.0, 17.5) } else { rng.uniform(6.0, 27.0) };
        let l = rng.uniform(3.0, 10.5);
        let z1 = (z0 - l).max(0.7);
        let w = rng.uniform(0.42, 0.72);
        let ph = rng.uniform(0.0, 6.28);
        let p: Vec<V3> = linspace(z0, z1, 10)
            .enumerate()
            .map(|(k, z)| col.skin(a + 0.07 * (0.6 * z + ph).sin(), z, 0.08 + 0.32 * k as f64 / 9.0) + up)
            .collect();
        f.add(Tube::new(&p, &linspace(w * 0.7, w, 10).collect::<Vec<_>>(), false), 0.28);
        if z1 > 0.8 {
            f.add(Ellipsoid(p[9], v(w * 1.45, w * 1.45, w * 1.9), M3::ID), 0.2);
        }
    }
    // wax-like collars where the slime has sagged and set
    for (z, r, tilt) in [(17.6, 4.0, 0.2), (12.6, 4.0, -0.25), (7.4, 4.55, 0.2)] {
        let [x, y, _] = col.at(z);
        let ring = |a: f64| up + v(x + r * a.sin(), y - r * a.cos(), z + tilt * 3.0 * a.sin() + 0.5 * (5.0 * a + z).sin());
        f.add(Tube::new(&linspace(0.0, 2.0 * PI, 41).map(ring).collect::<Vec<_>>(), &[0.55; 41], false), 0.7);
    }

    // the eye
    let e = Local { c: v(0.1, -3.0, 23.0 + h), r: rot(6.0, 0.0, 0.0), s: 1.0 };
    f.add(e.ball(v(0.0, 0.6, 0.0), v(3.5, 2.2, 3.1)), 0.9);
    f.sub(e.ball(v(0.0, -2.0, 0.0), v(2.65, 1.5, 1.9)), 0.25);
    f.add(e.sphere(V3::default(), 2.25), 0.04);
    f.sub(Ring(e.p(v(0.0, -1.85, 0.0)), e.r * v(0.0, -1.0, 0.0), 1.32, 0.22), 0.05); // iris
    f.sub(e.ball(v(0.0, -2.25, 0.0), v(if cfg.fdm { rf(0.3) } else { 0.3 }, 0.6, 1.0)), 0.05); // slit pupil
    for (g, z1, w) in [(1.0, 2.05, 0.85), (-1.0, -1.75, 0.6)] {
        // lids
        let pts = [
            v(-2.95, -0.7, -0.1 * g),
            v(-1.7, -1.85, z1 * 0.8),
            v(0.0, -2.2, z1),
            v(1.7, -1.85, z1 * 0.8),
            v(2.95, -0.7, -0.1 * g),
        ];
        let rs: Vec<f64> = linspace(0.0, PI, 25).map(|a| 0.4 + (w - 0.4) * a.sin()).collect();
        f.add(Tube::new(&spline(&pts.map(|q| e.p(q)), 6), &rs, false), 0.3);
    }
    for (x, l) in [(-2.3, 3.0), (-0.9, 1.6), (0.7, 2.5), (2.1, 3.6)] {
        // it weeps
        let a = e.p(v(x, -1.5 + 0.12 * x * x, -1.9 + 0.12 * x * x));
        let b = e.p(v(x * 0.95, -1.35 + 0.1 * x * x, -2.2 - l));
        f.add(Cone(a, b, 0.42, 0.5), 0.25);
        f.add(Sphere(b, 0.68), 0.15);
    }
    // bubbling crown
    for (q, r) in [
        (v(-1.5, -0.6, 27.2), 1.0),
        (v(1.3, 0.4, 27.9), 1.1),
        (v(0.0, 0.9, 27.9), 1.2),
        (v(2.6, -0.6, 26.0), 0.8),
        (v(-2.7, 0.6, 25.6), 0.9),
    ] {
        f.add(Sphere(q + up, r), 0.7);
    }

    // the drow's face sinking into the left flank (local -y is outward)
    let a: f64 = 0.86;
    let y = -v(a.sin(), -a.cos(), 0.12).unit();
    let z = (UP - y * UP.dot(y)).unit();
    let face = Local { c: col.skin(a, 10.4, 0.5) + up, r: M3([y.cross(z), y, z]) * rot(-6.0, 9.0, 0.0), s: 1.36 };
    f.add(face.ball(v(0.0, 0.4, 0.45), v(1.7, 1.8, 2.1)), 0.5);
    f.add(face.ball(v(0.0, -0.45, -1.35), v(1.05, 0.95, 1.35)), 0.45); // long, dropped jaw
    f.add(face.ball(v(0.0, -1.25, 0.95), v(1.05, 0.35, 0.4)), 0.3); // brow ridge
    for sx in [-1.0, 1.0] {
        f.add(face.ell(v(sx * 0.95, -0.95, -0.25), v(0.42, 0.45, 0.3), rot(0.0, -sx * 25.0, 0.0)), 0.25); // cheekbones
        f.sub(face.ell(v(sx * 0.62, -1.5, 0.42), v(0.48, 0.55, 0.36), rot(0.0, -sx * 12.0, 0.0)), 0.12); // hollow sockets
        f.add(face.sphere(v(sx * 0.62, -0.98, 0.4), 0.3), 0.04);
        f.add(face.cone(v(sx * 1.5, 0.0, 0.3), v(sx * 2.75, 0.5, 1.75), 0.45, rf(0.32) / 1.36), 0.15); // ears
        // hair parted in the middle, running into the slime
        for (u, w, l) in [(0.05, 0.36, 2.5), (0.5, 0.34, 4.6), (1.0, 0.34, 3.4)] {
            let pts = [
                v(sx * 0.08, -1.05 + 1.3 * u, 2.25 + 0.35 * u),
                v(sx * (0.95 + 0.2 * u), -0.85 + 1.3 * u, 1.95 + 0.3 * u),
                v(sx * (1.6 + 0.15 * u), -0.45 + 1.0 * u, 0.6),
                v(sx * (1.45 + 0.75 * u), -0.35 + 0.8 * u, -1.3),
                v(sx * (1.75 + 0.9 * u), 0.5 * u, -l),
            ];
            let rs: Vec<f64> = linspace(w * 1.1, w * 0.75, 21).map(|r| r * 1.36).collect();
            f.add(Tube::new(&spline(&pts.map(|q| face.p(q)), 5), &rs, false), 0.06);
        }
    }
    f.add(face.cone(v(0.0, -1.4, 0.7), v(0.0, -1.85, -0.2), 0.17, 0.27), 0.12); // nose
    f.sub(face.ball(v(0.0, -1.45, -1.3), v(0.46, 0.75, 0.72)), 0.12); // screaming mouth

    // her arm, still reaching out
    let arm = [v(0.2, -2.0, 7.6), v(-1.6, -5.4, 6.4), v(-3.6, -8.2, 8.6)].map(|q| q + up);
    f.add(Tube::new(&spline(&arm, 5), &linspace(1.35, 0.8, 11).collect::<Vec<_>>(), false), 0.5);
    let d = (arm[2] - arm[1]).unit();
    let sd = d.cross(v(0.5, -1.0, 0.2)).unit();
    let nm = sd.cross(d);
    let palm = arm[2] + d * 1.0;
    f.add(Ellipsoid(palm, v(1.1, 0.6, 1.25), M3([sd, nm, d])), 0.25);
    for (u, spread, l) in [(-0.8, -0.42, 2.0), (-0.28, -0.13, 2.4), (0.28, 0.14, 2.3), (0.8, 0.45, 1.9)] {
        let r = palm + d * 0.8 + sd * u;
        let k = r + (d + sd * spread).unit() * l * 0.55;
        let end = k + (d * 0.8 + sd * spread + nm * 0.55).unit() * l * 0.55;
        f.add(Tube::new(&[r, k, end], &[rf(0.42), rf(0.4), rf(0.34)], false), 0.12);
    }
    let r = palm - d * 0.3 + sd * 0.8;
    f.add(Tube::new(&[r, r + sd * 1.0 + d * 0.5, r + sd * 1.3 + d * 1.4], &[0.48, rf(0.42), rf(0.36)], false), 0.12);
    for (t, l) in [(0.35, 1.5), (0.7, 1.9)] {
        // slime sheeting off the sleeve
        let q = arm[0] + (arm[1] - arm[0]) * (t + 0.3);
        f.add(Cone(q, q - UP * (1.0 + l), 0.7, rf(0.42)), 0.4);
        f.add(Sphere(q - UP * (1.0 + l), 0.6), 0.2);
    }

    // spider carved on the stone, above the coils
    let c = v(0.0, -1.5, 10.6);
    f.add(s.ball(c + UP * 0.55, v(0.62, 0.5, 0.75)), 0.05);
    f.add(s.ball(c - UP * 0.45, v(0.42, 0.42, 0.45)), 0.05);
    for sx in [-1.0, 1.0] {
        for (z0, z1, z2) in [(-0.6, -1.0, -1.9), (-0.4, -0.2, -0.9), (-0.2, 0.6, 0.4), (0.0, 1.3, 1.9)] {
            let leg = [v(sx * 0.2, 0.0, z0), v(sx * 1.05, 0.0, z1), v(sx * 1.75, 0.0, z2)].map(|q| s.p(c + q));
            f.add(Tube::new(&leg, &[rf(0.26); 3], false), 0.04);
        }
    }

    // puddle lobes, bubbles and the live spider
    for (a, r, w) in [
        (-0.5_f64, 7.6, 2.3),
        (0.35, 8.2, 2.0),
        (1.1, 7.0, 2.4),
        (2.0, 7.2, 2.2),
        (2.9, 7.4, 2.2),
        (-2.4, 7.4, 2.0),
        (-1.3, 7.6, 2.0),
    ] {
        let (x, y) = (1.2 + r * a.sin(), 0.8 - r * a.cos());
        let q = ((r_top - w - 0.2) / f64::hypot(x, y)).min(1.0);
        f.add(Ellipsoid(v(x * q, y * q, h + 0.1), v(w, w * 0.85, 0.75), rot(0.0, 0.0, 40.0 * a)), 0.7);
    }
    for (x, y, r) in [(0.6, -7.2, 0.8), (2.0, -8.2, 0.55), (-1.2, 9.2, 0.8), (6.5, 7.4, 0.7), (4.6, -6.4, 0.6)] {
        f.add(Sphere(v(x, y, h + 0.65), r), 0.1);
    }
    let g = Local { c: v(-5.6, -6.1, h + 1.2), r: rot(0.0, 0.0, -35.0), s: 1.0 };
    f.add(g.ball(v(0.0, 1.3, 0.25), v(1.15, 1.4, 1.05)), 0.1);
    f.add(g.ball(v(0.0, -0.4, 0.0), v(0.75, 0.85, 0.65)), 0.1);
    for sx in [-1.0, 1.0] {
        f.add(g.cone(v(sx * 0.28, -1.0, -0.1), v(sx * 0.3, -1.5, -0.8), 0.32, 0.3), 0.05);
        for (y0, y1, y2) in [(-0.8, -1.8, -2.9), (-0.5, -0.8, -1.1), (-0.2, 0.6, 1.0), (0.1, 1.9, 2.9)] {
            let leg = [v(sx * 0.4, y0, 0.0), v(sx * 1.6, y1, 0.75), v(sx * 2.5, y2, -1.2)].map(|q| g.p(q));
            f.add(Tube::new(&leg, &[rf(0.36), rf(0.36), rf(0.34)], false), 0.06);
        }
    }

    if cfg.fdm {
        f.map(|_, d| d - 0.1);
    }
    trim(&mut f, h, r_b, r_top, 0.15);
    let base = textured_base(DIAM, Style::Flagstone, SEED, cfg)?;
    figure(largest(base.union(&f.to_solid()?)), &[])
}
