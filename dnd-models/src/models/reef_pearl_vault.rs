//! Pearl Vault (#1567), 2x2. Pieces: vault, shell.
//!
//! The treasury of the town is a giant clam that stands on the seabed. Its folds end in a row of teeth along the edge, and the teeth
//! of the upper shell drop between them: that is the lock. Two alcoves for guards flank the door.
use crate::geom::{interp, v, M3, UP, V3};
use crate::kits::fey::Round;
use crate::kits::forest::lancet_prism;
use crate::kits::reef_growth::*;
use crate::kits::underdark::{ball, filled, lathe, polar, urn};
use crate::kits::village::{at, bx, cone, cyl, diff, hull_points, prism_on, torus, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const LIM: f64 = 25.2;
/// Axis of the clam and its floor.
const CY: f64 = 0.4;
const FZ: f64 = 2.6;
/// Edge between the shells: middle height and half the height of the teeth; number of folds round the clam.
const EDGE_Z: [f64; 2] = [38.5, 2.5];
const FOLDS: f64 = 12.0;
const TOP: f64 = 62.0;
const DOOR: [f64; 2] = [14.6, 30.5];
/// Thickness of the shells, measured level.
const WALL: f64 = 2.8;
/// Ledges with treasure: height, inner radius, and half the angle that stays free at the door.
const LEDGES: [[f64; 3]; 2] = [[15.0, 11.6, 52.0], [27.0, 14.8, 100.0]];
/// Alcoves: place of the right one.
const ALCOVE: [f64; 2] = [19.2, -19.0];

fn outer() -> Round {
    let prof = vec![[1.0, 17.6], [6.0, 18.8], [14.0, 20.2], [24.0, 21.6], [34.0, 21.9], [39.0, 22.0], [44.0, 20.5], [50.0, 16.9], [56.0, 11.4], [60.0, 7.2], [TOP, 4.8]];
    Round { x: 0.0, y: CY, prof }
}

/// The angle from the front, from -180 to 180.
fn from_front(a: f64) -> f64 {
    (a + 180.0).rem_euclid(360.0) - 180.0
}

/// Folds of the shell: they grow toward the edge and fade at the door.
fn fold(a: f64, z: f64) -> f64 {
    let deep = interp(z, &[1.0, 14.0, 36.0, 42.0, 56.0, TOP], &[0.5, 1.0, 1.6, 1.6, 0.8, 0.3]);
    let clear = ((from_front(a).abs() - 27.0) / 12.0).clamp(0.0, 1.0).max(((z - 34.0) / 2.5).clamp(0.0, 1.0));
    deep * clear * (FOLDS * a).to_radians().cos()
}

/// How far the wall of a round of radius r moves outward when its middle moves to the rear, as the hinge of the upper shell lies there.
fn lean(a: f64, z: f64, r: f64) -> f64 {
    let c = interp(z, &[41.5, 50.0, 56.0, 60.0, TOP], &[0.0, 2.4, 3.8, 3.8, 3.2]).min(0.8 * r);
    let (s, co) = (a - 180.0).to_radians().sin_cos();
    c * co + (r * r - (c * s).powi(2)).sqrt() - r
}

/// Point and normal on the outside.
fn on(body: &Round, a: f64, z: f64) -> (V3, V3) {
    let (p, n) = body.on(a, z);
    (p + n.with_z(0.0).unit() * (fold(a, z) + lean(a, z, body.r(z))), n)
}

/// Everything over the edge between the shells: a wedge for each flank of a tooth.
fn above(cfg: &Cfg) -> Manifold {
    let n = 2 * FOLDS as usize;
    let step = 360.0 / n as f64;
    let ray = |k: usize| {
        let z = EDGE_Z[0] + if k % 2 == 0 { EDGE_Z[1] } else { -EDGE_Z[1] };
        [8.0, 40.0].map(|r| {
            let [x, y] = polar(0.0, CY, r, step * k as f64);
            v(x, y, z)
        })
    };
    let mut out: Vec<Manifold> = (0..n)
        .map(|k| {
            let low = [ray(k), ray(k + 1)].concat();
            let high: Vec<V3> = low.iter().map(|p| p.with_z(90.0)).collect();
            hull_points(&[low, high].concat())
        })
        .collect();
    out.push(cyl(0.0, CY, EDGE_Z[0] + EDGE_Z[1] + 1.0, 9.0, 90.0 - EDGE_Z[0] - EDGE_Z[1] - 1.0, cfg.seg(48)));
    union(&out)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1567);
    let rng = &mut rng;
    let body = outer();
    // both shells in one, with rings of growth outside
    let skin = |a: f64, z: f64| fold(a, z) + lean(a, z, body.r(z)) + 0.22 * (2.0 * std::f64::consts::PI * z / 2.4).sin();
    let mass = column(cfg, &body, 1.0, TOP, skin, 0.0, 1);
    let inner = Round { x: 0.0, y: CY, prof: body.prof.iter().map(|q| [q[0], q[1] - WALL - interp(q[0], &[40.0, 50.0], &[0.0, 0.8])]).collect() };
    let roof = 57.0;
    let room = column(cfg, &inner, FZ, roof, |a, z| fold(a, z) + lean(a, z, inner.r(z)), 0.0, 1);
    // the ceiling closes at 45 degrees
    let tip = cone(0.0, CY + 3.8, roof - 0.01, inner.r(roof) - 0.3, inner.r(roof) - 4.0, 3.7, cfg.seg(48));
    let clam = diff(&mass, &[room, tip]);
    let above = above(cfg);
    let vault = vault(cfg, &body, &(&clam - &above), &above, rng);
    filled(vec![("vault", vault), ("shell", shell(cfg, &body, &(&clam ^ &above), &above, rng))])
}

/// Frill of a fold: a lip across its crest.
fn frill(cfg: &Cfg, body: &Round, a: f64, z: f64) -> Manifold {
    let half = (4.0 / body.r(z)).to_degrees() * 0.5;
    bead(cfg, &|a, z| on(body, a, z), &[[a - half, z + 0.5], [a, z - 0.5], [a + half, z + 0.5]], cfg.pick(0.65, 0.8))
}

/// The lower shell with door, ledges, treasure and alcoves on the seabed.
fn vault(cfg: &Cfg, body: &Round, low: &Manifold, above: &Manifold, rng: &mut Rng) -> Manifold {
    let [frame, door] = door(cfg, body, DOOR[0], DOOR[1], FZ);
    let mut grown = vec![low.clone(), frame];
    for k in 0..FOLDS as usize {
        let a = 30.0 * k as f64;
        for z in [9.0, 18.0, 27.0] {
            if from_front(a).abs() > 40.0 {
                grown.push(frill(cfg, body, a, z + rng.uniform(-1.0, 1.0)));
            }
        }
    }
    let wall = |a: f64, z: f64| on(body, a, z);
    let du = (1.0 / 20.5f64).to_degrees();
    for (a, z, n) in [(74.0, 6.0, 7), (-105.0, 13.0, 6), (135.0, 22.0, 6), (-164.0, 6.0, 7), (-76.0, 31.0, 5)] {
        grown.push(barnacles(cfg, &wall, a, z, du, n, rng));
    }
    for (a, z, r) in [(104.0, 14.0, 2.6), (-134.0, 23.0, 2.6), (165.0, 14.0, 2.4)] {
        let (p, n) = wall(a, z);
        grown.push(starfish(cfg, p, n, r, 24.0));
    }
    let shell = diff(&union(&grown), &[door, above.clone()]);
    // the middle of the wall, to which the furniture reaches
    let within = Round { x: 0.0, y: CY, prof: body.prof.iter().map(|q| [q[0], q[1] - 1.5]).collect() };
    let fit = &union(&treasure(cfg, body, rng)) ^ &column(cfg, &within, FZ - 0.4, EDGE_Z[0] - EDGE_Z[1] - 1.0, fold, 0.0, 1);
    let mut out = vec![
        seabed(cfg, [LIM, LIM], &[[0.0, CY, 19.6], [0.0, -22.0, 7.0], [ALCOVE[0], ALCOVE[1], 5.0], [-ALCOVE[0], ALCOVE[1], 5.0]], 1567),
        cyl(0.0, CY, 0.5, 16.4, FZ - 0.5, cfg.seg(96)),
        shell,
        fit,
    ];
    let alcove = alcove(cfg, rng);
    out.push(alcove.mirror([1.0, 0.0, 0.0]));
    out.push(alcove);
    // plants behind the clam
    let g = GROUND;
    out.push(branch_coral(cfg, v(21.6, 21.4, g - 0.2), UP, 12.0, 1.5, rng));
    out.push(sponges(cfg, -21.0, 21.0, g, 1.8, 7.5, 4, rng));
    for [x, y] in [[-23.2, 15.4], [23.2, 15.6], [15.6, 23.2], [-14.8, 23.4]] {
        out.push(sea_grass(cfg, x, y, g, rng.uniform(4.5, 6.5), 6, rng));
    }
    out.push(starfish(cfg, v(-7.4, -23.0, g + 0.2), UP, 1.8, 20.0));
    &union(&out) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 60.0)
}

/// Heap of pearls and coins of radius r on z.
fn hoard(cfg: &Cfg, p: V3, r: f64, rng: &mut Rng) -> Manifold {
    let h = 0.6 * r;
    let mut out = vec![cone(p[0], p[1], p[2] - 0.3, r, 0.3 * r, h + 0.3, cfg.seg(28))];
    let n = (3.6 * r) as usize;
    for i in 0..n {
        let (s, c) = (2.39996 * i as f64).sin_cos();
        let q = r * 0.86 * ((i as f64 + 0.3) / n as f64).sqrt();
        let z = p[2] + h * (1.0 - q / r).min(0.8) + 0.25;
        let o = v(p[0] + q * c, p[1] + q * s, z);
        if i % 3 == 1 {
            let tilt = rng.uniform(-24.0, 24.0);
            let t = cfg.pick(0.7, 0.9);
            out.push(at(&cyl(0.0, 0.0, -0.5 * t, 1.15, t, cfg.seg(20)).rotate(tilt, 0.6 * tilt, 0.0), o));
        } else {
            out.push(ball(cfg, o[0], o[1], o[2], rng.uniform(0.75, 1.05), [1.0; 3], 20));
        }
    }
    union(&out)
}

/// Ledges round the wall with heaps, stacks of coins, urns and great pearls; a clam chest between two heaps at the rear.
fn treasure(cfg: &Cfg, body: &Round, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for (i, [z, r, free]) in LEDGES.into_iter().enumerate() {
        let far = body.r(z) + 0.4;
        let edge = cfg.pick(1.2, 1.4);
        let ring = union(&[
            lathe(cfg, &[[far, z - edge - (far - r)], [far, z], [r, z], [r, z - edge]], 0.0, CY, 0.0, 96),
            at(&torus(r + 0.5, cfg.pick(0.55, 0.65), 14, cfg.seg(96)), v(0.0, CY, z)),
        ]);
        // open toward the door
        let mut fan = vec![[0.0, 0.0]];
        fan.extend((0..=12).map(|k| polar(0.0, 0.0, 60.0, -free + 2.0 * free * f64::from(k) / 12.0)));
        let gap = prism_on(&fan, 0.0, 60.0, M3::ID, v(0.0, CY, -5.0));
        out.push(diff(&ring, &[gap]));
        let n = [8, 6][i];
        for k in 0..n {
            let a = free + 9.0 + (360.0 - 2.0 * free - 18.0) * f64::from(k) / f64::from(n - 1);
            let [x, y] = polar(0.0, CY, r + 2.7, a);
            let p = v(x, y, z);
            match (k + 2 * i as i32) % 4 {
                0 => out.push(hoard(cfg, p, 2.3, rng)),
                1 => {
                    for (d, h) in [(-4.6, 4), (0.8, 6), (6.0, 3)] {
                        let [x, y] = polar(0.0, CY, r + 2.4 + 0.12 * d, a + d);
                        out.push(coins(cfg, v(x, y, z), h));
                    }
                }
                2 => {
                    // a great pearl on an open shell
                    out.push(scallop(cfg, p, UP, 1.7, a));
                    out.push(ball(cfg, x, y, z + 2.2, 1.8, [1.0; 3], 28));
                }
                _ => {
                    out.push(urn(cfg, x, y, z, 1.6, 4.4));
                    let [x, y] = polar(0.0, CY, r + 2.2, a + 11.0);
                    out.push(ball(cfg, x, y, z + 0.7, 1.0, [1.0; 3], 20));
                }
            }
        }
    }
    out.push(clam_chest(cfg, 0.0, CY + 7.4, FZ, 4.6, 0.0));
    out.push(hoard(cfg, v(8.8, CY + 6.4, FZ), 3.8, rng));
    out.push(hoard(cfg, v(-8.8, CY + 6.2, FZ), 3.6, rng));
    out.push(hoard(cfg, v(11.4, CY - 1.4, FZ), 2.8, rng));
    out.push(coins(cfg, v(-11.6, CY - 0.6, FZ), 5));
    out.push(coins(cfg, v(-9.4, CY - 1.8, FZ), 3));
    out
}

/// Stack of n coins.
fn coins(cfg: &Cfg, p: V3, n: usize) -> Manifold {
    let t = cfg.pick(0.7, 0.9);
    let s = cfg.seg(22);
    let one = |i: usize| {
        let (sn, c) = (2.4 * i as f64).sin_cos();
        let z = p[2] - 0.1 + t * i as f64;
        &cyl(p[0] + 0.12 * c, p[1] + 0.12 * sn, z, 1.25, 0.72 * t, s) + &cyl(p[0], p[1], z, 1.0, t + 0.05, s)
    };
    union(&(0..n).map(one).collect::<Vec<_>>())
}

/// Alcove for a guard on the right: a hollow column of brain coral, with a trident ready in it and a pearl on top.
fn alcove(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x, y] = ALCOVE;
    let body = Round { x, y, prof: vec![[1.0, 5.8], [20.0, 5.6], [27.0, 4.4], [31.0, 2.4], [32.0, 1.4]] };
    let g = GROUND;
    let s = cfg.seg(40);
    let hollow = union(&[cyl(x, y, g + 0.4, 3.8, 18.6, s), cone(x, y, g + 18.99, 3.8, 0.3, 3.5, s)]);
    let mouth = lancet_prism(6.4, 21.0, g + 0.4, -9.0, 0.0).translate(x, y, 0.0);
    let mut out = vec![diff(&brain_column(cfg, &body, 1.0, 32.0, 0.4, 91), &[hollow, mouth])];
    // the floor of the alcove
    out.push(cyl(x, y, 0.5, 4.6, g - 0.1, s));
    out.push(trident(cfg, v(x + 0.6, y + 2.2, g + 0.8), v(x + 0.3, y + 2.6, g + 17.5), v(1.0, 0.0, 0.0)));
    let on = |a: f64, z: f64| body.on(a, z);
    let du = (1.0 / 5.6f64).to_degrees();
    out.push(climbing(cfg, &on, 62.0, [1.6, 27.0], du, cfg.pick(1.0, 1.15), rng));
    out.push(climbing(cfg, &on, -62.0, [1.6, 25.0], du, cfg.pick(1.0, 1.15), rng));
    out.push(barnacles(cfg, &on, 0.0, 26.4, du, 5, rng));
    out.push(ball(cfg, x, y, 33.0, 1.9, [1.0; 3], 28));
    union(&out)
}

/// The upper shell: folds with frills that run from the hinge to the teeth, and a colony of corals round the hinge.
fn shell(cfg: &Cfg, body: &Round, high: &Manifold, above: &Manifold, rng: &mut Rng) -> Manifold {
    let mut out = vec![high.clone()];
    for k in 0..FOLDS as usize {
        let a = 30.0 * k as f64;
        for z in [44.5, 49.0, 53.0] {
            out.push(frill(cfg, body, a, z + rng.uniform(-0.6, 0.6)));
        }
    }
    let wall = |a: f64, z: f64| on(body, a, z);
    let du = (1.0 / 16.0f64).to_degrees();
    for (a, z, n) in [(-48.0, 47.0, 6), (76.0, 50.0, 6), (-138.0, 46.5, 7), (134.0, 47.0, 5)] {
        out.push(barnacles(cfg, &wall, a, z, du, n, rng));
    }
    // the hinge
    out.push(ball(cfg, 0.0, CY + 3.4, TOP - 1.0, 5.2, [1.15, 1.0, 0.55], 36));
    for (x, y, h) in [(-2.6, 3.0, 8.0), (2.4, 4.4, 9.5), (0.2, 6.0, 7.0)] {
        out.push(branch_coral(cfg, v(x, CY + y, TOP + 0.6), v(0.12 * x, 0.02, 1.0), h, cfg.pick(1.15, 1.3), rng));
    }
    let (p, n) = wall(15.0, 52.0);
    out.push(starfish(cfg, p, n, 2.8, 12.0));
    let (p, n) = wall(-90.0, 54.5);
    out.push(urchin(cfg, p - n * 0.2, n, 2.4));
    let (p, n) = wall(105.0, 55.0);
    out.push(anemone(cfg, p[0], p[1], p[2], 2.2, rng));
    out.push(ball(cfg, p[0] - n[0], p[1] - n[1], p[2] - 0.6, 1.7, [1.0; 3], 18));
    &(&union(&out) ^ above) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each piece is one body, and none cuts into another.
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        for fdm in [false, true] {
            let built = build(&Cfg { draft: true, fdm, ..Cfg::default() }).unwrap();
            for (name, m) in &built.pieces {
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                assert_eq!(bodies, 1, "{name}, fdm {fdm}: loose parts");
            }
            let pieces: Vec<_> = built.pieces.iter().map(|(name, m)| (*name, m)).collect();
            let shared = crate::check::overlaps(&pieces);
            assert!(shared.is_empty(), "fdm {fdm}: {shared:?}");
        }
    }
}
