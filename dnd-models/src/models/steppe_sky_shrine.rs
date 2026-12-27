//!
use crate::geom::{v, V3};
use crate::kits::steppe::{grass_plate, GP};
use crate::kits::steppe_camp::{band, horse_skull, offering_bowl, pole_head, rock, spirit_clip};
use crate::kits::village::{at, bx, cone, cyl, hull, hull_points, rod, sphere, union, G};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(181);
    let hp = G / 2.0;
    let z = GP;
    let (cairn_, ztop) = cairn(cfg, &mut rng, GP);
    // central pole with a collar, a spear tip, a disc and a horsehair tassel at the head
    let (big_pr, h) = (0.9, 26.0);
    let pole = union(&[
        cyl(0.0, 0.0, z, big_pr, h, 16),
        cyl(0.0, 0.0, z + h - 3.2, big_pr + 0.35, cfg.pick(0.8, 1.2), 16),
        pole_head(cfg, 0.0, 0.0, z + h, &mut rng),
    ]);
    // scarf knot on the pole
    let zk = 19.0;
    let mut parts = vec![cairn_, pole, cyl(0.0, 0.0, zk - 0.6, big_pr + 0.4, cfg.pick(0.9, 1.2), 16)];
    // four scarves tied at the knot: they sag out clear of the stones, then hang steeply into the upper tiers
    let (bw, bt) = (cfg.pick(1.5, 1.7), cfg.pick(0.8, 1.25));
    let path = [[0.7, 19.0], [1.4, 16.0], [2.0, 13.4], [2.5, 11.6], [2.8, 10.6], [3.0, 9.4], [3.1, 8.0], [3.15, 7.0]];
    // clear of the flag lines and the skull at the back
    for adeg in [0.0_f64, 180.0, 250.0, 290.0] {
        let a = adeg.to_radians();
        let (c, s) = (a.cos(), a.sin());
        let pts = path.into_iter().map(|[r, zz]| [c * r, s * r, zz + z - GP]).collect::<Vec<_>>();
        for (p, q) in pts.windows(2).map(|w| (w[0], w[1])) {
            parts.push(band(V3(p), V3(q), bw, bt, v(c, s, 1.0), 0.15));
        }
    }
    // four lines of prayer flags from the pole to stakes in the corners
    for [sx, sy] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
        let d = vec![sx, sy].into_iter().map(|x| x / 2.0_f64.sqrt()).collect::<Vec<_>>();
        let p0 = [0.5 * d[0], 0.5 * d[1], 15.0];
        let p1 = [sx * 10.3, sy * 10.3, z + 6.2];
        parts.extend([flag_line(cfg, p0, p1, 0.8, 3, &mut rng, 2.3, 2.6), stake(cfg, sx * 10.3, sy * 10.3, &mut rng)]);
    }
    // offering slab in front: two bowls and a horse skull; a second skull on the cairn
    let sp = sphere(1.0, cfg.seg(16));
    let slab = hull(&{
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-6.5, -4.8] {
                list.push(sp.scale(1.0, 1.0, 0.75).translate(sx * 3.4, sy, z + 0.55));
            }
        }
        list
    });
    let zs = z + 1.3;
    parts.extend([
        slab,
        offering_bowl(-2.6, -5.9, zs - 0.05, 1.0, 0.8),
        offering_bowl(2.6, -5.9, zs - 0.05, 1.0, 0.8),
        horse_skull(cfg, 0.0, -4.2, zs - 0.05, 3.8, -90.0, 0.0),
        horse_skull(cfg, 0.0, 0.9, ztop - 1.0, 4.4, 90.0, 14.0),
    ]);
    // worn ring path: an annulus trodden 0.3 mm into the grass, with pebbles
    let (r0, r1) = (7.8, 10.4);
    let ring = &cyl(0.0, 0.0, z - 0.3, r1, 1.0, cfg.seg(64)) - &cyl(0.0, 0.0, z - 1.0, r0, 2.0, cfg.seg(64));
    let keep = union(
        &[
            vec![
                cyl(0.0, 0.0, -1.0, 6.4, 40.0, 32),
                bx(-4.4, 4.4, -7.8, -4.0, -1.0, 40.0),
                &cyl(0.0, 0.0, -1.0, r1 + 0.4, 40.0, 48) - &cyl(0.0, 0.0, -2.0, r0 - 0.4, 42.0, 48),
            ],
            {
                let mut list = Vec::new();
                for sx in [-1.0, 1.0] {
                    for sy in [-1.0, 1.0] {
                        list.push(cyl(sx * 10.3, sy * 10.3, -1.0, 2.6, 40.0, 16));
                    }
                }
                list
            },
        ]
        .concat(),
    );
    let plate = &grass_plate(cfg, hp, hp, &mut rng, &keep, 10, 1, &[], &[]) - &ring;
    let mut pebbles: Vec<Manifold> = Vec::new();
    for _ in 0..22 {
        let (a, rr) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(r0 + 0.5, r1 - 0.5));
        let pr = cfg.pick(0.42, 0.55) * rng.uniform(1.0, 1.4);
        pebbles.push(sphere(pr, 10).scale(1.0, 1.0, 0.7).translate(rr * a.cos(), rr * a.sin(), z - 0.3));
    }
    Ok(Built { pieces: vec![("base", spirit_clip(&union(&[vec![plate], pebbles, parts].concat()), hp))], info: Vec::new() })
}

/// Stacked-stone cairn: five rings of rough stones narrowing upward round a cone core; returns
/// (cairn, top z).
fn cairn(cfg: &Cfg, rng: &mut Rng, z0: f64) -> (Manifold, f64) {
    let tiers = [[4.0, 9.0, 1.6, 0.5], [3.2, 8.0, 1.5, 2.5], [2.4, 7.0, 1.35, 4.4], [1.6, 6.0, 1.2, 6.3], [0.9, 4.0, 1.05, 8.0]];
    let mut parts = vec![cone(0.0, 0.0, z0 - 0.2, 4.4, 0.9, 9.4, cfg.seg(24))];
    for [rr, n, s, dz] in tiers {
        let ph = rng.uniform(0.0, 360.0);
        for i in 0..n as i64 {
            let a = (ph + 360.0 * i as f64 / n).to_radians();
            parts.push({
                let r_a = s * rng.uniform(0.9, 1.1);
                rock(cfg, rr * a.cos(), rr * a.sin(), z0 + dz, r_a, rng, 0.7, 0.3)
            });
        }
    }
    (union(&parts), z0 + 8.8)
}

/// Rope from p0 to p1 sagging sag mm at mid-span with n_flags cloth flags hung along it: each flag a
/// rectangular panel square to the rope (no acute corners), tipped alternately 15 degrees either way
/// about the rope as if blown.
fn flag_line(cfg: &Cfg, p0: [f64; 3], p1: [f64; 3], sag: f64, n_flags: i64, rng: &mut Rng, fw: f64, fh: f64) -> Manifold {
    let (p0, p1) = (V3(p0), V3(p1));
    // rope clearly thicker than the flags, so no face runs tangent to it
    let rr = cfg.pick(0.65, 0.8);
    let ft = cfg.pick(1.0, 1.3);
    let ez = v(0.0, 0.0, 1.0);
    let on_line = |t: f64| -> V3 { p0 + (p1 - p0) * t - ez * sag * 4.0 * t * (1.0 - t) };
    let pts = (0..13).map(|i| on_line(i as f64 / 12.0)).collect::<Vec<_>>();
    let mut parts = [
        pts.windows(2).map(|w| (w[0], w[1])).map(|(a, b)| rod(a, b, rr, 8)).collect::<Vec<_>>(),
        pts[1..pts.len() - 1].iter().copied().map(|p| at(&sphere(rr, 8), p)).collect::<Vec<_>>(),
    ]
    .concat();
    for j in 0..n_flags {
        let t = (j as f64 + 1.0) / (n_flags as f64 + 1.0);
        let c = on_line(t);
        let mut tan = p1 - p0 - ez * sag * 4.0 * (1.0 - 2.0 * t);
        tan = tan / tan.len();
        let mut down = -ez + tan * ez.dot(tan);
        down = down / down.len();
        let sw = f64::to_radians(if j % 2 != 0 { 15.0 } else { -15.0 });
        let down = down * sw.cos() + tan.cross(down) * sw.sin();
        let nrm = tan.cross(down);
        let h = fh * rng.uniform(0.9, 1.1);
        let corners = {
            let mut list = Vec::new();
            for a_ in [-fw / 2.0, fw / 2.0] {
                for b_ in [-rr * 0.5, h] {
                    for d in [-ft / 2.0, ft / 2.0] {
                        list.push(c + tan * a_ + down * b_ + nrm * d);
                    }
                }
            }
            list
        };
        parts.push(hull_points(&corners));
    }
    union(&parts)
}

fn stake(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let pr = cfg.pick(0.7, 0.8);
    let mut parts = vec![cyl(x, y, GP - 0.2, pr, 6.8, 12), sphere(pr * 1.25, 12).translate(x, y, GP + 6.6)];
    for k in 0..3 {
        let a = (120.0 * k as f64 + rng.uniform(0.0, 60.0)).to_radians();
        parts.push(rock(cfg, x + 1.3 * a.cos(), y + 1.3 * a.sin(), GP + 0.2, 1.1, rng, 0.7, 0.3));
    }
    union(&parts)
}
