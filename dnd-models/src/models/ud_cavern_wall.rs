//! Cavern Wall, straight module (#112), 2x1. Pieces: wall, clip. Walk 21.5 mm wide.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::cavern::{clip, flags, fused, merlons, niche, HY, WALK};
use crate::kits::underdark::{bracket, cave_plate, crystals, filled, spire, toadstool, turn, PH};
use crate::kits::village::{bx, diff, hull_points, union};
use crate::kits::village_join::dogbone_socket;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cuboid, Displace};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 112;
    let mut rng = Rng::new(seed as u64);
    let n = Noise3::new(3.0, seed as u64);
    let disp = move |V3([gx, gy, gz]): V3| 0.6 * n.at(v(gx, gy, gz * 0.5));
    let mut ops = fused(&linspace(-21.4, 21.4, 6).collect::<Vec<_>>(), -8.4, seed, WALK, 4.4, 0.8);
    ops.push(add(Displace(Cuboid(v(0.0, 2.6, WALK / 2.0), v(26.0, 9.4, WALK / 2.0 + 1.0), 0.5, M3::ID), disp.clone(), 0.7), 1.6));
    ops.extend([v(-22.5, 20.0, 2.6), v(22.8, 24.0, 2.7), v(-0.4, 27.0, 2.6)].into_iter().enumerate().map(
        |(i, V3([x, h, r]))| {
            add(spire(x, 9.6, &[[0.0, r * 1.5], [h * 0.3, r], [h, 0.7]], seed + 90 + i as i64, 6.0, 0.6, [0.0, 0.0]), 1.2)
        },
    ));
    let plate = cave_plate(cfg, 2.0, 1.0, seed, &[], &[], &[], ops, 0.7, 0.2);
    let lim = bx(-25.2, 25.2, -HY, HY, 0.0, 200.0);
    let body = &plate ^ &lim;
    let mut fr = Vec::new();
    let mut cu = Vec::new();
    let mut inn = Vec::new();
    // casemates at the back
    for (u, m) in [(-11.4, "web"), (11.4, "crystal")] {
        let (f, c, i) = niche(cfg, u, PH + 1.2, 13.0, 25.0, -HY + 1.0, 9.0, m, &mut rng);
        fr.push(turn(&f, 0.0, 0.0, 180.0));
        cu.push(turn(&c, 0.0, 0.0, 180.0));
        inn.extend(i.iter().map(|q| turn(q, 0.0, 0.0, 180.0)));
    }
    // shallow carved niches between the front spires
    for (u, m) in [(-12.8, "spider"), (4.3, "crescent")] {
        let (f, c, i) = niche(cfg, u, 11.0, 4.6, 15.0, -10.8, 2.6, m, &mut rng);
        fr.push(f);
        cu.push(c);
        inn.extend(i);
    }
    let deck = bx(-60.0, 60.0, -60.0, 60.0, WALK, 100.0);
    let m = diff(&union(&[vec![body], fr].concat()), &[vec![deck, flags(cfg, -25.2, 25.2, -9.0, HY, WALK, seed)], cu].concat());
    let m = diff(
        &m,
        &[
            dogbone_socket(cfg, [25.4, 1.6, 0.0], WALK, 3.0, 2.4, 2.2, 4.0),
            dogbone_socket(cfg, [-25.4, 1.6, 180.0], WALK, 3.0, 2.4, 2.2, 4.0),
        ],
    );
    let mut curb = vec![hull_points(
        &[-25.2, 25.2]
            .into_iter()
            .flat_map(|x| {
                [[-10.6, WALK - 0.3], [-8.9, WALK - 0.3], [-10.6, WALK + 3.2], [-9.4, WALK + 3.2]]
                    .into_iter()
                    .map(move |[y, z]| v(x, y, z))
            })
            .collect::<Vec<_>>(),
    )];
    let grow = vec![
        bracket(cfg, -4.4, -11.6, 17.5, 2.0, 0.0),
        bracket(cfg, -3.6, -11.4, 13.4, 1.6, 0.0),
        bracket(cfg, 12.9, -11.7, 21.5, 2.0, 0.0),
        bracket(cfg, 13.6, -11.6, 17.0, 1.7, 0.0),
        bracket(cfg, 12.4, -11.8, 12.8, 1.5, 0.0),
        crystals(cfg, 22.0, -10.4, PH, 4, 7.0, &mut rng, 1.0, 1.7, 26.0),
        toadstool(cfg, 0.6, 11.0, PH, 3.4, 1.9, None, None, 32),
    ];
    curb.extend(merlons(
        cfg,
        &linspace(-21.4, 21.4, 6).map(|x| v(x, -10.0, 8.0 + rng.uniform(0.0, 4.5))).collect::<Vec<_>>(),
        seed,
    ));
    let wall = &union(&[vec![m], curb, inn, grow].concat()) ^ &lim;
    filled(vec![("wall", wall), ("clip", clip(cfg, 0.0, 1.6))])
}
