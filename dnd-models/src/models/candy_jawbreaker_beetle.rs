//! Jawbreaker Beetle, Large, 50 mm base: a horned beetle under a wing case of boiled sugar, laid down coat upon coat
//! for a hundred years. A lucky hammer blow has knocked a crater in the shell, and the layers show in it like the rings
//! of a tree; it did not get through.
use crate::bases::base_dims;
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::candy::{assemble, figure_field, frosting, sprinkles};
use crate::kits::limbs::limb_swell;
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 4818;
    let (_, h, r_top) = base_dims(DIAM);
    let zs = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let (c, rad, tilt) = (zs(0.0, 5.0, 9.4), v(10.6, 12.4, 10.0), rot(6.0, 0.0, 0.0));
    let dome = Ellipsoid(c, rad, tilt);
    let hit = c + tilt * rad.zip(v(0.62, -0.42, 0.66).unit(), |a, b| a * b);
    let ns = Noise3::new(1.5, SEED);
    // crater radius and depth of each coat
    let layers = [(5.2, 0.8), (4.0, 1.7), (2.9, 2.6), (1.8, 3.5)];
    let shell = move |p: V3| {
        let d = dome.at(p);
        let q = ((p[0] - hit[0]).powi(2) + (p[1] - hit[1]).powi(2) + (p[2] - hit[2]).powi(2)).sqrt() + 0.55 * ns.at(p);
        let mut out = d;
        for (r, dep) in layers.iter().copied() {
            out = smax(out, -(q - r).max(-(d + dep)), 0.12);
        }
        // the split between the wing cases
        let seam = (p[0] * p[0] + (d * 0.9).powi(2)).sqrt() - 0.36;
        let out = smax(out, -(if p[1] > -2.5 { seam } else { 9.0 }), 0.25);
        smax(out, h + 5.6 - 0.1 * (p[1] - 5.0) - p[2], 1.2)
    };

    let mut ops = vec![add(Func(shell, c - rad - V3::splat(0.6), c + rad + V3::splat(0.6)), 0.0)];
    let mut rng = Rng::new(SEED);
    let mut pts = Vec::new();
    // raised speckles on the outer coat
    for _ in 0..2000 {
        let vs = rng.normal3(0.0, 1.0).unit();
        let p = c + tilt * rad.zip(vs, |a, b| a * b);
        if vs[2] < -0.1 || (p - hit).len() < 6.2 || p[0].abs() < 1.0 || pts.iter().any(|&q: &V3| (p - q).len() < 1.9) {
            continue;
        }
        pts.push(p);
        let e = rng.uniform(0.35, 0.75);
        ops.push(add(Ellipsoid(p, v(e, e * rng.uniform(0.8, 1.3), e), M3::ID), 0.15));
        if pts.len() > 170 {
            break;
        }
    }
    // belly, thorax and head
    ops.extend([
        add(Ellipsoid(zs(0.0, 4.6, 5.6), v(8.8, 10.8, 3.6), M3::ID), 0.4),
        add(Ellipsoid(zs(0.0, -7.6, 8.2), v(7.4, 4.4, 5.4), M3::ID), 0.3),
        add(Ellipsoid(zs(0.0, -12.4, 6.6), v(4.4, 3.7, 3.4), M3::ID), 0.35),
        sub(Ring(zs(0.0, -9.6, 8.0), v(0.0, 1.0, 0.1).unit(), 6.6, 0.3), 0.15),
    ]);
    for sx in [-1.0, 1.0] {
        ops.extend([
            add(Cone(zs(sx * 4.6, -9.6, 11.0), zs(sx * 5.8, -12.6, 13.4), 1.2, 0.25), 0.5),
            add(Sphere(zs(sx * 3.4, -13.8, 7.8), 1.15), 0.08),
            add(Ring(zs(sx * 3.3, -13.6, 7.8), v(sx * 0.7, -0.6, 0.3).unit(), 1.15, 0.36), 0.1),
        ]);
        let jaw =
            spline(&[zs(sx * 2.2, -14.6, 5.4), zs(sx * 4.8, -17.0, 5.0), zs(sx * 4.6, -20.2, 4.8), zs(sx * 1.4, -22.2, 4.9)], 7);
        let rs: Vec<f64> = linspace(0.0, 1.0, jaw.len()).map(|u| interp(u, &[0.0, 0.4, 1.0], &[1.5, 1.35, 0.3])).collect();
        ops.push(add(Tube::new(&jaw, &rs, true), 0.3));
        for (u, l) in [(9, 1.7), (13, 1.5), (16, 1.1)] {
            ops.push(add(Cone(jaw[u], jaw[u] + v(-sx * l, -0.35, 0.0), 0.7, cfg.tip(0.18)), 0.15));
        }
        let an = spline(&[zs(sx * 2.4, -14.8, 9.0), zs(sx * 5.6, -17.4, 11.6), zs(sx * 9.4, -17.8, 11.0)], 6);
        ops.extend([add(even(&an, 0.52), 0.15)]);
        ops.extend((0..3).map(|j| {
            add(
                Cone(
                    an[an.len() - 1] + v(sx * 0.2, -0.2 * j as f64, 0.1),
                    an[an.len() - 1] + v(sx * 2.0, -1.5 + 1.1 * j as f64, 0.6 - 0.5 * j as f64),
                    0.5,
                    0.42,
                ),
                0.08,
            )
        }));
        // legs
        for (hy, kx, ky, kz, fx, fy) in
            [(-7.4, 11.8, -11.4, 9.4, 14.6, -15.2), (1.0, 14.6, 0.0, 9.0, 18.0, -1.6), (9.0, 12.6, 12.4, 8.8, 14.6, 15.4)]
        {
            let (hip, kn, ans) = (zs(sx * 6.6, hy, 5.0), zs(sx * kx, ky, kz), zs(sx * fx, fy, 1.7));
            ops.extend([
                add(limb_swell(&[hip, kn], &[1.8, 1.35], 6, &[(0.45, 0.35)]), 0.4),
                add(Sphere(kn, 1.5), 0.15),
                add(Tube::new(&[kn, ans], &[1.2, 0.72], true), 0.1),
                add(Sphere(ans, 0.95), 0.1),
            ]);
            let d = v(sx * 0.75, (fy - hy) * 0.06 - 0.35, 0.0).unit();
            for a in [-0.5, 0.5] {
                let e = (d + v(-d[1] * a, d[0] * a, 0.0)).unit();
                ops.push(add(
                    Tube::new(&[ans, ans + e * 1.8 + UP * 0.1, ans + e * 2.9 - UP * 0.9], &[0.72, 0.6, 0.3], false),
                    0.12,
                ));
            }
            // spurs
            for u in [0.3, 0.55, 0.8] {
                let q = kn + (ans - kn) * u;
                ops.push(add(Cone(q, q + v(sx * 0.9, 0.0, 0.7).unit() * 1.7, 0.55, cfg.tip(0.18)), 0.12));
            }
        }
    }
    let horn = spline(&[zs(0.0, -13.6, 9.0), zs(0.0, -16.6, 12.4), zs(0.0, -17.6, 16.6), zs(0.0, -15.6, 20.2)], 8);
    ops.push(add(Tube::new(&horn, &linspace(1.75, 0.3, horn.len()).collect::<Vec<_>>(), true), 0.7));
    let f = figure_field(cfg, &ops, h, 0.136);
    let mut ground = vec![frosting(h, r_top, SEED, 0.7, 1.0)];
    for (x, y, a, e) in [(15.8, 7.4, 20, 1.9), (9.4, -19.4, 70, 1.5), (-9.8, -19.2, 40, 1.7), (-19.6, 6.6, 100, 1.6)] {
        // splinters of shell, the coats still showing
        for j in 0..3 {
            ground.push(add(
                Cuboid(
                    zs(x, y, 0.9 + 0.62 * j as f64),
                    v(e * (1.25 - 0.22 * j as f64), e * (0.9 - 0.15 * j as f64), 0.42),
                    0.12,
                    rot(9.0, 8.0, a as f64 + 9.0 * j as f64),
                ),
                0.04,
            ));
        }
    }
    let mut clear = vec![(0.0, 4.0, 9.5), (15.8, 7.4, 3.0), (9.4, -19.4, 3.0), (-9.8, -19.2, 3.0), (-19.6, 6.6, 3.0)];
    clear.extend(
        [-1.0, 1.0].into_iter().flat_map(|sx| [(14.6, -15.2), (18.0, -1.6), (14.6, 15.4)].map(|(x, y)| (sx * x, y, 3.0))),
    );
    ground.extend(sprinkles(cfg, h, r_top, 70, SEED, &clear, 0.7));
    figure(assemble(cfg, DIAM, SEED, vec![f], &ground, 0.125)?, &[])
}
