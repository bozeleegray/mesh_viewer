//! Stone Span (#115), 3x1. Pieces: span, clip. Crown 6 mm above the end decks; underside a rough pointed arch.
use crate::geom::{v, V3};
use crate::kits::cavern::{flags, niche, HY, WALK};
use crate::kits::underdark::{bracket, cave_plate, crystals, filled, fungi, rock, spire, toadstool, turn, PH};
use crate::kits::village::{bx, diff, hull_points, minmax, union};
use crate::kits::village_join::{dogbone_clip, dogbone_socket};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Func};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 115;
    let mut rng = Rng::new(seed as u64);
    let cr = WALK + 6.0;
    let (n1, n2) = (Noise3::new(5.0, seed as u64), Noise3::new(1.7, (seed + 1) as u64));
    let zu = move |ax: f64| if ax < 26.0 { cr - 6.2 - 1.08 * ax } else { cr - 6.2 - 1.08 * 26.0 - (ax - 26.0) * 7.0 };
    let fn_ = move |V3([gx, gy, gz]): V3| {
        let b = 1.3 * n1.at(v(gx, gy, gz * 0.7)) + 0.4 * n2.at(v(gx, gy, gz));
        let hy = 10.6 + 0.6 * (gx / 9.0).cos() + 0.05 * (20.0 - gz).max(0.0);
        let d = (gy.abs() - hy + 0.9 * b).max((zu(gx.abs()) - gz) * 0.68 + 1.2 * b);
        return d.max(gz - cr - 2.0) * 0.8;
    };
    let mut ops = vec![add(Func(fn_, v(-39.0, -13.5, -1.0), v(39.0, 13.5, cr + 2.0)), 1.0)];
    ops.extend(
        [(24.4, -8.6, 15.0, 2.4), (-23.4, 8.4, 18.0, 2.6), (-19.4, -9.2, 8.0, 1.8), (18.6, 9.0, 9.0, 1.8)]
            .into_iter()
            .enumerate()
            .map(|(i, (x, y, h, r))| {
                add(spire(x, y, &[[0.0, r * 1.5], [h * 0.3, r], [h, 0.7]], seed + i as i64, 6.0, 0.6, [0.0, 0.0]), 1.2)
            }),
    );
    let plate = cave_plate(cfg, 3.0, 1.0, seed, &[], &[[-2.0, 0.5, 9.0, 5.4]], &[], ops, 0.7, 0.2);
    let lim = bx(-37.9, 37.9, -HY, HY, 0.0, 200.0);
    let mut cut = Vec::new();
    let n = 4;
    // carved steps
    for s in [-1.0, 1.0] {
        cut.push({
            let p = minmax(s * 27.6, s * 60.0);
            bx(p[0], p[1], -30.0, 30.0, WALK, 100.0)
        });
        for k in 0..n - 1 {
            let (a, b) = (27.6 - 4.4 * k as f64, 27.6 - 4.4 * (k + 1) as f64);
            let z = WALK + 1.5 * (k + 1) as f64;
            cut.push({
                let p = minmax(s * (b - 0.01), s * a);
                bx(p[0], p[1], -30.0, 30.0, z, 100.0)
            });
        }
    }
    cut.push(bx(-14.5, 14.5, -30.0, 30.0, cr, 100.0));
    let mut fr = Vec::new();
    let mut cu = Vec::new();
    let mut inn = Vec::new();
    for (u, a, mot) in [(-32.0, 0.0, "web"), (32.0, 0.0, "spider"), (-32.0, 180.0, "crescent"), (32.0, 180.0, "web")] {
        let (f, k, i) = niche(cfg, u, 13.0, 6.0, 15.0, -11.0, 2.4, mot, &mut rng);
        fr.push(turn(&f, 0.0, 0.0, a));
        cu.push(turn(&k, 0.0, 0.0, a));
        inn.extend(i.iter().map(|q| turn(q, 0.0, 0.0, a)));
    }
    let m = diff(&union(&[vec![&plate ^ &lim], fr].concat()), &[cut, cu].concat());
    let wear = vec![
        flags(cfg, -14.4, 14.4, -8.6, 8.6, cr, 3),
        flags(cfg, -37.9, -27.8, -8.6, 8.6, WALK, 4),
        flags(cfg, 27.8, 37.9, -8.6, 8.6, WALK, 5),
    ];
    let mut nose = Vec::new();
    for s in [-1.0, 1.0] {
        // worn nosing groove on every tread, a crescent on the risers' ends
        for k in 0..n {
            let (x, z) = (s * (27.6 - 4.4 * k as f64), WALK + 1.5 * (k + 1) as f64);
            nose.push(bx(x - s * 1.6 - 0.2, x - s * 1.6 + 0.2, -8.4, 8.4, z - 0.3, z + 1.0));
        }
    }
    let m = diff(&m, &[wear, nose].concat());
    // low broken parapet: rough set stones, some missing or snapped
    let zdeck = |ax: f64| if ax > 27.6 { WALK } else { WALK + 1.5 * (1 + ((27.6 - ax) / 4.4) as i64).min(4) as f64 };
    let mut par = Vec::new();
    for s in [-1.0, 1.0] {
        let mut x = -36.6;
        while x < 35.0 {
            let l = rng.uniform(4.4, 6.6);
            let x1 = (x + l).min(37.4);
            let h = [4.6, 5.2, 5.6, 3.0, 1.6, 0.0][rng.weighted(&[0.25, 0.2, 0.15, 0.15, 0.13, 0.12])];
            if h > 0.0 && x1 - x > 2.5 {
                let zb = zdeck(x.abs()).min(zdeck(x1.abs()));
                let (h0, h1) = (h + rng.uniform(-0.6, 0.5), h + rng.uniform(-0.9, 0.5));
                let za = zdeck(x.abs()).max(zdeck(x1.abs())).max(zdeck(((x + x1) / 2.0).abs()));
                let end = |q: f64, dz: f64| {
                    [[8.4, zb - 1.0], [10.8, zb - 1.0], [8.5, za + dz], [10.7, za + dz - 0.3]].map(|[y, z]| v(q, s * y, z))
                };
                par.push(hull_points(&[end(x + 0.2, h0), end(x1 - 0.2, h1)].concat()));
            }
            x = x1;
        }
        // end posts
        for x in [-36.2_f64, 36.2, -14.2, 14.2] {
            let z = zdeck(x.abs());
            par.push(
                &rock(
                    cfg,
                    &[add(
                        spire(
                            x,
                            s * 10.0,
                            &[[z - 2.0, 1.9], [z + 3.0, 1.6], [z + 8.6, 0.65]],
                            seed + x as i64 + 40,
                            5.0,
                            0.35,
                            [0.0, 0.0],
                        ),
                        0.0,
                    )],
                    0.25,
                ) ^ &lim,
            );
        }
    }
    let grow = vec![
        bracket(cfg, -26.0, -11.2, 27.0, 2.0, 0.0),
        bracket(cfg, -24.8, -11.0, 31.0, 1.7, 0.0),
        bracket(cfg, 25.6, 11.2, 28.0, 2.0, 180.0),
        crystals(cfg, -15.6, 5.0, PH, 5, 9.0, &mut rng, 1.2, 1.8, 26.0),
        fungi(cfg, 14.0, -6.0, PH, &mut rng, 3, 0.95, 3.2),
        toadstool(cfg, -13.6, -7.6, PH, 4.0, 2.2, None, None, 32),
    ];
    let span = &union(&[vec![m], par, inn, grow].concat()) ^ &lim;
    let span = diff(
        &span,
        &[
            dogbone_socket(cfg, [38.1, 1.6, 0.0], WALK, 3.0, 2.4, 2.2, 4.0),
            dogbone_socket(cfg, [-38.1, 1.6, 180.0], WALK, 3.0, 2.4, 2.2, 4.0),
        ],
    );
    filled(vec![("span", span), ("clip", dogbone_clip(cfg, 0.0, 0.0, cr + 0.01, 0.0, 3.0, 2.4, 2.2, 4.0))])
}
