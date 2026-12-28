//! ruin_sewer_corner
use crate::geom::V3;
use crate::kits::ruin::{crack, grid_ends, tuft};
use crate::kits::ruin_props::{campfire, wooden_crate};
use crate::kits::sewer::{
    H, L, SEAT, WALK, ZS, brick_wall, bricks, ground, pier, pipe, rat, relieving, rib, rungs, side, slime, sockets, spill,
};
use crate::kits::underdark::filled;
use crate::kits::village::{T, bx, cyl_y, diff, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2251;
    let mut rng = Rng::new(seed);
    let ends = grid_ends("corner", L).into_iter().map(V3).collect::<Vec<_>>();
    // u = -y
    let left = brick_wall(
        cfg,
        L,
        Some(&[[-25.0, 36.0], [-12.0, 33.0], [-4.0, 36.0], [6.0, 34.0], [14.0, 27.0], [20.0, 20.0], [25.0, 17.0]]),
        &mut rng,
        T,
        None,
        0.05,
    );
    let front = brick_wall(
        cfg,
        L,
        Some(&[[-25.0, 17.0], [-18.0, 15.0], [-10.0, 11.0], [0.0, 13.0], [8.0, 21.0], [14.0, 30.0], [25.0, 27.0]]),
        &mut rng,
        T,
        None,
        0.05,
    );
    let (p, bore, gr) = pipe(cfg, -1.0, 19.0, 4.6, 3.8, true);
    let left = diff(
        &relieving(cfg, &left, -2.0, 22.0, 28.0, 2.2),
        &[crack(cfg, &[[-17.0, 33.0], [-15.5, 26.0], [-18.0, 19.0], [-16.0, 10.0]], 0.0, 0.7)],
    );
    let left = union(
        &[
            vec![diff(&union(&[left.clone(), p]), &[bore])],
            gr,
            vec![rib(cfg, -15.24, H, ZS, 36.0, 4.4, None), rungs(cfg, 9.6, WALK + 3.2, 26.0, 5.0), slime(-1.0, 15.0, 5.0, 2.2)],
        ]
        .concat(),
    );
    let front = union(&[front.clone(), rib(cfg, 15.24, H, ZS, 27.0, 4.4, None), slime(20.5, 22.0, 5.0, 1.6)]);
    let fire = campfire(cfg, -12.0, -10.8, WALK, &mut rng);
    let bed = union(&[bx(-3.6, 3.6, -1.9, 1.9, -0.45, 1.1), cyl_y(-3.0, 1.3, 1.25, -1.9, 1.9, 20)]);
    let bed = diff(&bed, &[-0.6, 1.4].into_iter().map(|x| bx(x, x + 0.35, -3.0, 3.0, 0.75, 3.0)).collect::<Vec<_>>())
        .rotate(0.0, 0.0, 28.0)
        .translate(-14.5, -18.6, WALK);
    let m = union(&[
        ground(cfg, &ends, &mut rng, None, H),
        side(&left, 180.0, H),
        side(&front, 270.0, H),
        pier(cfg, 1.0, 1.0, &[[-1.0, 24.0], [1.0, 20.0]], &mut rng),
        fire,
        bed,
        wooden_crate(cfg, 4.6, -19.4, SEAT, 14.0, 4.0),
        bricks(cfg, &[[14.0, 14.0], [17.5, 17.2], [17.4, -13.0], [-5.0, -20.4]], &mut rng, WALK),
        spill(cfg, -19.4, 20.0, 3.6, 4.4, 2.0, &mut rng, 6, H),
        rat(cfg, 12.0, -16.6, WALK, 160.0, 1.0),
        tuft(cfg, 21.5, -20.8, WALK, &mut rng, 2.8, None),
        tuft(cfg, -20.8, 14.0, WALK, &mut rng, 2.4, None),
    ]);
    filled(vec![("tile", &m - &sockets(cfg, &ends))])
}
