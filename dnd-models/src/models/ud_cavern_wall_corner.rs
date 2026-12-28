//! Cavern Wall, corner module (#112), 1x1. Pieces: corner, clip. Ends at +X and at the back (+Y).
use crate::geom::{v, M3, V3};
use crate::kits::cavern::{clip, flags, fused, merlons, niche, HY, WALK};
use crate::kits::underdark::{bracket, cave_plate, crystals, filled, spire, turn, PH};
use crate::kits::village::{bx, diff, hull_points, union};
use crate::kits::village_join::dogbone_socket;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cuboid, Displace};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 212;
    let mut rng = Rng::new(seed as u64);
    let n = Noise3::new(3.0, seed as u64);
    let disp = move |V3([gx, gy, gz]): V3| 0.6 * n.at(v(gx, gy, gz * 0.5));
    let mut ops = [
        fused(&[-2.6, 6.0], -8.4, seed, WALK, 4.3, 0.8),
        [[-8.6, 15.0], [0.2, 9.0], [8.4, 10.5]]
            .into_iter()
            .enumerate()
            .map(|(i, [y, h])| {
                add(
                    spire(
                        -8.6,
                        y,
                        &[[0.0, 4.8], [4.0, 4.3], [WALK - 3.0, 3.2], [WALK + 2.5, 2.7], [WALK + h - 3.0, 1.5], [WALK + h, 0.7]],
                        seed + 5 + i as i64,
                        7.0,
                        0.8,
                        [0.0, 0.0],
                    ),
                    1.4,
                )
            })
            .collect::<Vec<_>>(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    ops.push(add(
        Displace(Cuboid(v(2.6, 2.6, WALK / 2.0), v(10.4, 10.4, WALK / 2.0 + 1.0), 0.5, M3::ID), disp.clone(), 0.7),
        1.6,
    ));
    let body = cave_plate(cfg, 1.0, 1.0, seed, &[], &[], &[], ops, 0.7, 0.2);
    let mut fr = Vec::new();
    let mut cu = Vec::new();
    let mut inn = Vec::new();
    for (a, u, m) in [(0.0, 1.8, "spider"), (-90.0, -4.2, "crescent")] {
        let (f, c, i) = niche(cfg, u, 11.0, 4.2, 15.0, -10.8, 2.6, m, &mut rng);
        fr.push(turn(&f, 0.0, 0.0, a));
        cu.push(turn(&c, 0.0, 0.0, a));
        inn.extend(i.iter().map(|q| turn(q, 0.0, 0.0, a)));
    }
    let deck = bx(-60.0, 60.0, -60.0, 60.0, WALK, 100.0);
    let m = diff(
        &union(&[vec![body], fr].concat()),
        &[
            vec![deck, flags(cfg, -9.0, HY, -9.0, HY, WALK, seed)],
            cu,
            vec![
                dogbone_socket(cfg, [12.7, 1.6, 0.0], WALK, 3.0, 2.4, 2.2, 4.0),
                dogbone_socket(cfg, [-1.6 + 3.2, 12.7, 90.0], WALK, 3.0, 2.4, 2.2, 4.0),
            ],
        ]
        .concat(),
    );
    let mut curb = vec![
        hull_points(
            &[-10.6, HY]
                .into_iter()
                .flat_map(|x| {
                    [[-10.6, WALK - 0.3], [-8.9, WALK - 0.3], [-10.6, WALK + 3.2], [-9.4, WALK + 3.2]]
                        .into_iter()
                        .map(move |[y, z]| v(x, y, z))
                })
                .collect::<Vec<_>>(),
        ),
        hull_points(
            &[-10.6, HY]
                .into_iter()
                .flat_map(|y| {
                    [[-10.6, WALK - 0.3], [-8.9, WALK - 0.3], [-10.6, WALK + 3.2], [-9.4, WALK + 3.2]]
                        .into_iter()
                        .map(move |[x, z]| v(x, y, z))
                })
                .collect::<Vec<_>>(),
        ),
    ];
    let grow = vec![bracket(cfg, -11.4, 5.0, 14.0, 1.8, -90.0), crystals(cfg, 9.4, -10.6, PH, 4, 6.0, &mut rng, 0.9, 1.4, 26.0)];
    curb.extend(merlons(
        cfg,
        &[v(-9.9, -9.9, 14.5), v(-1.6, -10.0, 9.0), v(7.0, -10.0, 10.5), v(-10.0, -0.6, 9.6), v(-10.0, 7.8, 11.0)],
        seed,
    ));
    filled(vec![
        ("corner", &union(&[vec![m], curb, inn, grow].concat()) ^ &bx(-HY, HY, -HY, HY, 0.0, 200.0)),
        ("clip", clip(cfg, 3.0, 3.0)),
    ])
}
