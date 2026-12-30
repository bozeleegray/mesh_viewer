//! Island Fortress (#1540), the buildings behind the walls: paved yard, dormer, stepped buttress, trident, anchor, tentacle, winding
//! stair, toy ship and boots. The walls themselves are in `kits::isle`. (Rust only)
use crate::geom::{M3, V3, v};
use crate::kits::capital::{ashlar_face, xz_prism};
use crate::kits::isle::{YARD, wedge};
use crate::kits::mountain::flag_joints;
use crate::kits::place::Local;
use crate::kits::village::{at, bevel_plate, bx, chain, cyl, cyl_y, diff, field, hull, prism, rod, solid, sphere, torus, union};
use crate::rng::Rng;
use crate::sdf::{add, sub};
use crate::{Cfg, Manifold};
use std::f64::consts::SQRT_2;

/// Paved plate of half sizes hx, hy, its top at `YARD`. dry: the rectangle [x0, x1, y0, y1] under the building, without joints.
pub fn yard(cfg: &Cfg, [hx, hy]: [f64; 2], [x0, x1, y0, y1]: [f64; 4], rng: &mut Rng) -> Manifold {
    let dry = bx(x0, x1, y0, y1, YARD - 1.0, YARD + 2.0);
    diff(&bevel_plate(-hx, hx, -hy, hy, YARD, 0.6), &flag_joints(cfg, -hx, hx, -hy, hy, YARD, rng, 5.5, &[dry]))
}

/// Ashlar with quoins for the walls of `kits::capital::faced_shell`, between two heights.
pub fn ashlar(cfg: &Cfg, z0: f64, z1: f64) -> impl Fn(f64, i64, &mut Rng) -> Manifold + '_ {
    move |l, i, rng| ashlar_face(cfg, l, z0, z1, rng, i, true)
}

/// Dormer on the -Y slope of a `gable_roof` of 45 degrees and the thickness t that stands on walls of the height hw, 2 * half apart;
/// its middle lies at x = e. It is solid; its window is a recess.
pub fn dormer(cfg: &Cfg, e: f64, hw: f64, half: f64, t: f64) -> Manifold {
    let front = 1.0 - half;
    let (eave, band) = (hw + 10.4, cfg.pick(0.9, 1.3));
    let apex = eave + band + 4.0;
    // it ends where its ridge has gone into the slates
    let back = apex - hw + 1.0 - half - t * SQRT_2;
    let above = prism(&[[-half - 3.0, hw - 3.0], [0.0, hw + half], [0.0, hw + 80.0], [-half - 3.0, hw + 80.0]], e - 20.0, e + 20.0);
    let roof = [[e - 4.1, eave - 0.01], [e + 4.1, eave - 0.01], [e + 4.1, eave + band], [e, apex], [e - 4.1, eave + band]];
    let body = &bx(e - 3.3, e + 3.3, front, back, hw + 0.5, eave) + &xz_prism(&roof, front - 0.7, back);
    let (z0, z1) = (hw + 5.6, hw + 9.6);
    let bar = 0.5;
    union(&[
        &(&body ^ &above) - &bx(e - 2.0, e + 2.0, front - 1.0, front + 1.0, z0, z1),
        bx(e - bar, e + bar, front, front + 1.1, z0 - 0.1, z1 + 0.1),
        bx(e - 2.1, e + 2.1, front, front + 1.1, z0 + 2.0 - bar, z0 + 2.0 + bar),
        bx(e - 2.8, e + 2.8, front - 0.7, front + 0.2, z0 - 0.8, z0),
    ])
}

/// Buttress before a wall that looks to -Y: w wide, `out` deep at its foot, with a weathering at half height and one at its head h.
pub fn buttress(w: f64, out: f64, h: f64) -> Manifold {
    let (mid, thin) = (0.52 * h, 0.55 * out);
    let side = [[0.3, YARD - 0.3], [-out, YARD - 0.3], [-out, mid], [-thin, mid + out - thin], [-thin, h - thin], [0.3, h + 0.3]];
    prism(&side, -w / 2.0, w / 2.0)
}

/// Arms of the fortress on a face that looks to -Y, round the place (u, z): a trident in a ring of rope, 4.4 * s to every side.
pub fn trident(cfg: &Cfg, u: f64, z: f64, s: f64) -> Manifold {
    let r = cfg.pick(0.5, 0.6);
    let p = |a: f64, b: f64| v(u + s * a, 0.0, z + s * b);
    let ring = torus(3.7 * s, 0.65, 12, cfg.seg(64)).rotate(90.0, 0.0, 0.0).translate(u, 0.0, z);
    let fork = chain(&[p(-1.7, 2.3), p(-1.6, 0.6), p(-0.8, -0.2), p(0.8, -0.2), p(1.6, 0.6), p(1.7, 2.3)], &[r], cfg.seg(16));
    union(&[ring, fork, rod(p(0.0, -3.4), p(0.0, 2.7), r, cfg.seg(16))])
}

/// Anchor that stands on its crown at the origin in the plane y = 0, h high to its shackle and 0.72 * h wide.
pub fn anchor(cfg: &Cfg, h: f64) -> Manifold {
    let s = cfg.seg(20);
    let r = cfg.pick(0.65, 0.75);
    let mut out = vec![
        chain(&[v(0.0, 0.0, 0.5), v(0.0, 0.0, 0.86 * h)], &[r + 0.15, r], s),
        rod(v(-0.24 * h, 0.0, 0.74 * h), v(0.24 * h, 0.0, 0.74 * h), r, s),
        torus(0.08 * h + 0.2, 0.8 * r, 12, s).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, 0.93 * h),
    ];
    for q in [-1.0, 1.0] {
        let p = |a: f64, b: f64| v(q * a * h, 0.0, b * h);
        out.push(chain(&[v(0.0, 0.0, 0.5), p(0.17, 0.09), p(0.28, 0.2), p(0.33, 0.33)], &[r + 0.15, r + 0.1, r, r], s));
        out.push(at(&sphere(0.95, s), p(0.24, 0.74)));
        // fluke
        out.push(hull(&[at(&sphere(0.5, 12), p(0.36, 0.42)), at(&sphere(0.5, 12), p(0.22, 0.3)), at(&sphere(0.5, 12), p(0.36, 0.27))]));
    }
    union(&out)
}

/// Arm of a kraken along the points, `radii` thick, with two rows of suckers on the side `under`.
pub fn tentacle(cfg: &Cfg, pts: &[V3], radii: &[f64], under: V3) -> Manifold {
    let k = Local::new(V3::splat(0.0), M3::ID, 1.0);
    let line: Vec<[f64; 3]> = pts.iter().map(|p| p.0).collect();
    let mut o = vec![add(k.vine(&line, radii), 0.0)];
    for i in 0..pts.len() - 1 {
        let along = pts[i + 1] - pts[i];
        let n = (along.len() / 1.9).floor().max(1.0);
        let down = under.perp(along.unit()).unit();
        let side = along.unit().cross(down);
        for j in 0..n as usize {
            let t = (j as f64 + 0.5) / n;
            let r = radii[i] + (radii[i + 1] - radii[i]) * t;
            for q in [-0.45, 0.45] {
                let c = pts[i].lerp(pts[i + 1], t) + down * (0.86 * r) + side * (q * r);
                o.push(add(k.sphere(c.0, (0.36 * r).max(0.4)), 0.1));
                if !cfg.fdm && r > 1.1 {
                    o.push(sub(k.sphere((c + down * (0.36 * r)).0, 0.18 * r), 0.03));
                }
            }
        }
    }
    solid(field(cfg, &o, cfg.vox(0.12), 0.8))
}

/// Winding stair round the origin from z0 to z1 in a round room of radius r: n steps of 25 degrees that rise counterclockwise from the
/// angle a0 (see `kits::underdark::polar`), on a newel. They reach 0.2 mm into the wall.
pub fn winding_stair(cfg: &Cfg, r: f64, [z0, z1]: [f64; 2], a0: f64, n: usize) -> Manifold {
    let rise = (z1 - z0) / n as f64;
    let mut out = vec![cyl(0.0, 0.0, z0 - 0.2, 1.3, z1 - z0 + 0.2, cfg.seg(24))];
    for k in 0..n {
        let (a, z) = (a0 + 25.0 * k as f64, z0 + rise * k as f64);
        // the first ones stand on the floor, the others on the step before
        out.push(wedge(r + 0.2, a, a + 31.0, if k == 0 { z - 0.2 } else { z - 0.9 }, z + rise));
    }
    union(&out)
}

/// Toy ship on z = 0, its bow to +X, 6 long and 6.4 high at s = 1: hull, mast and a square sail with the wind in it.
pub fn toy_ship(cfg: &Cfg, s: f64) -> Manifold {
    let deck = |x: f64, y: f64, z: f64| sphere(0.35, 12).translate(x * s, y * s, z * s);
    let ship = hull(&[
        deck(-1.9, -0.5, 0.35), deck(-1.9, 0.5, 0.35), deck(1.5, 0.0, 0.35),
        deck(-2.6, -0.9, 2.0), deck(-2.6, 0.9, 2.0), deck(1.2, -1.0, 1.6), deck(1.2, 1.0, 1.6), deck(2.9, 0.0, 2.1),
    ]);
    let r = cfg.pick(0.4, 0.55);
    let t = cfg.pick(0.35, 0.5);
    let bulge = |y: f64, z: f64, x: f64| sphere(t, 12).translate(x * s, y * s, z * s);
    let left = hull(&[bulge(-1.7, 5.6, 0.2), bulge(-1.8, 2.9, 0.2), bulge(0.0, 5.6, 0.7), bulge(0.0, 2.9, 0.8)]);
    union(&[ship, rod(v(0.0, 0.0, 1.0), v(0.0, 0.0, 6.4 * s), r, 16), left.mirror([0.0, 1.0, 0.0]), left])
}

/// Pair of sea boots at the origin with their toes to -Y, 3.4 high.
pub fn boots(cfg: &Cfg) -> Manifold {
    let one = |x: f64, y: f64| {
        let s = cfg.seg(20);
        let leg = &cyl(x, y, 0.0, 0.85, 3.4, s) + &cyl(x, y, 2.7, 1.0, 0.7, s);
        let foot = hull(&[cyl(x, y, -0.2, 0.85, 1.2, s), sphere(0.7, s).scale(1.0, 1.0, 0.8).translate(x, y - 1.4, 0.4)]);
        &union(&[leg, foot]) - &cyl(x, y, 2.6, cfg.pick(0.5, 0.0).max(0.01), 2.0, s)
    };
    union(&[one(-0.95, 0.0), one(0.95, 0.35)])
}

/// Tablet for the drowned on a face that looks to -Y, its foot at z, 5.6 wide and 9.8 high: a round head with a sign over lines of
/// writing. `struck`: a bar runs across it, because the man came back.
pub fn tablet(cfg: &Cfg, u: f64, z: f64, sign: usize, struck: bool) -> Manifold {
    let s = cfg.seg(40);
    let slab = |g: f64, y0: f64| &bx(u - g, u + g, y0, 0.3, z + 2.8 - g, z + 7.0) + &cyl_y(u, z + 7.0, g, y0, 0.3, s);
    let g = cfg.pick(0.16, 0.25);
    let mut cuts = vec![&slab(2.5, -0.9) - &slab(2.5 - 2.0 * g, -1.0)];
    cuts[0] = &cuts[0] ^ &bx(u - 3.0, u + 3.0, -2.0, -0.45, z, z + 12.0);
    for k in 0..cfg.choose(4, 3) {
        let (w, h) = ([1.7, 1.4, 1.7, 1.0][k], z + 5.6 - cfg.pick(1.05, 1.4) * k as f64);
        cuts.push(bx(u - w, u + w, -1.0, -0.4, h - g, h + g));
    }
    let r = cfg.pick(0.32, 0.5);
    let p = |a: f64, b: f64| v(u + a, -0.75, z + 7.7 + b);
    let mark = match sign {
        // anchor, fish, waves
        0 => vec![rod(p(0.0, -0.8), p(0.0, 1.0), r, 12), rod(p(-0.7, 0.6), p(0.7, 0.6), r, 12), chain(&[p(-1.0, 0.0), p(0.0, -0.8), p(1.0, 0.0)], &[r], 12)],
        1 => vec![hull(&[at(&sphere(0.6, 16), p(-0.3, 0.0)), at(&sphere(r, 12), p(-1.2, 0.0)), at(&sphere(r, 12), p(0.8, 0.0))]), hull(&[at(&sphere(r, 12), p(0.7, 0.0)), at(&sphere(r, 12), p(1.3, 0.6)), at(&sphere(r, 12), p(1.3, -0.6))])],
        _ => vec![-0.4, 0.7].into_iter().map(|b| chain(&[p(-1.4, b), p(-0.7, b + 0.45), p(0.0, b), p(0.7, b + 0.45), p(1.4, b)], &[r], 12)).collect(),
    };
    let mut out = vec![diff(&slab(2.8, -0.8), &cuts), union(&mark)];
    if struck {
        out.push(rod(v(u - 2.2, -0.8, z + 1.8), v(u + 2.2, -0.8, z + 6.2), cfg.pick(0.4, 0.55), 12));
    }
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn whole(name: &str, m: &Manifold, fdm: bool) {
        let bodies: Vec<_> = m.decompose().into_iter().filter(|b| b.volume() > 0.01).map(|b| bounds(&b)).collect();
        assert_eq!(bodies.len(), 1, "{name}, fdm {fdm}: {bodies:.2?}");
    }

    /// Every part is one body and stays within the room its description gives.
    #[test]
    fn parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let arm = tentacle(
                cfg,
                &[v(0.0, 0.0, 0.0), v(0.5, 0.0, 6.0), v(3.0, 0.0, 11.0), v(7.0, 0.0, 11.0), v(9.0, 0.0, 8.0)],
                &[2.1, 1.8, 1.4, 1.0, 0.7],
                v(1.0, 0.0, -0.2),
            );
            for (name, m, size) in [
                ("dormer", dormer(cfg, 5.0, 60.0, 16.5, 2.4), [8.3, 14.0, 16.0]),
                ("buttress", buttress(3.4, 4.2, 30.0), [3.5, 4.6, 28.0]),
                ("trident", trident(cfg, 0.0, 20.0, 1.0), [8.8, 1.4, 8.8]),
                ("anchor", anchor(cfg, 12.0), [9.8, 2.0, 13.4]),
                ("tentacle", arm, [13.0, 5.0, 16.0]),
                ("stair", winding_stair(cfg, 6.4, [16.0, 48.0], 80.0, 13), [13.3, 13.3, 32.3]),
                ("ship", toy_ship(cfg, 1.0), [6.8, 4.7, 6.8]),
                ("boots", boots(cfg), [4.0, 3.6, 3.7]),
                ("tablet", tablet(cfg, 0.0, 12.0, 0, true), [5.7, 1.8, 9.9]),
                ("fish tablet", tablet(cfg, 0.0, 12.0, 1, false), [5.7, 1.8, 9.9]),
                ("wave tablet", tablet(cfg, 0.0, 12.0, 2, false), [5.7, 1.8, 9.9]),
            ] {
                whole(name, &m, fdm);
                let b = bounds(&m);
                for (i, limit) in size.into_iter().enumerate() {
                    assert!(b[i + 3] - b[i] < limit, "{name}, fdm {fdm}: {b:.2?}");
                }
            }
        }
    }

    /// The paving stays one body and level.
    #[test]
    fn yard_is_level() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let m = yard(cfg, [25.2, 37.9], [-18.0, 18.0, -30.0, 33.0], &mut Rng::new(1));
            whole("yard", &m, fdm);
            assert!((bounds(&m)[5] - YARD).abs() < 1e-6);
        }
    }
}
