//! ruin_sewer_straight
use crate::geom::V3;
use crate::kits::ruin::{SEWER_CLIP, crack, creeper, grid_ends, tuft};
use crate::kits::sewer::{H, L, WALK, ZS, brick_wall, bricks, ground, rat, relieving, rib, rungs, side, slime, sockets, spill};
use crate::kits::underdark::filled;
use crate::kits::village::{T, bx, diff, union};
use crate::kits::village_join::dogbone_clip;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 225;
    let mut rng = Rng::new(seed);
    let ends = grid_ends("straight", L).into_iter().map(V3).collect::<Vec<_>>();
    let back = brick_wall(
        cfg,
        L,
        Some(&[[-25.0, 34.0], [-15.0, 36.0], [-8.0, 33.0], [2.0, 36.0], [12.0, 32.0], [19.0, 35.0], [25.0, 28.0]]),
        &mut rng,
        T,
        None,
        0.05,
    );
    let back = union(&[
        diff(
            &relieving(cfg, &back, 0.0, 24.0, 28.0, 2.2),
            &[crack(cfg, &[[16.0, 32.0], [18.0, 25.0], [15.5, 19.0], [18.5, 12.0]], 0.0, 0.7)],
        ),
        rib(cfg, -15.24, H, ZS, 36.0, 4.4, None),
        rib(cfg, 15.24, H, ZS, 36.0, 4.4, None),
        rungs(cfg, 0.0, WALK + 3.2, 33.0, 6.0),
        slime(8.0, 27.0, 7.0, 1.6),
        slime(-8.0, 22.0, 6.0, 1.6),
        slime(6.0, 24.0, 4.0, 1.6),
    ]);
    let front = union(&[
        brick_wall(
            cfg,
            L,
            Some(&[
                [-25.0, 30.0],
                [-15.0, 34.0],
                [-10.0, 24.0],
                [-3.0, 13.0],
                [6.0, 11.0],
                [12.0, 14.0],
                [17.0, 21.0],
                [25.0, 17.0],
            ]),
            &mut rng,
            T,
            None,
            0.05,
        ),
        rib(cfg, -15.24, H, ZS, 27.0, 4.4, None),
    ]);
    let m = union(&[
        ground(cfg, &ends, &mut rng, None, H),
        side(&back, 90.0, H),
        side(&front, 270.0, H),
        spill(cfg, 5.0, -18.5, 8.0, 5.6, 3.0, &mut rng, 16, H),
        bricks(cfg, &[[-4.0, -14.0], [12.5, -12.0], [-9.5, -20.0]], &mut rng, WALK),
        rat(cfg, -12.5, 12.0, WALK, 20.0, 1.0),
        tuft(cfg, -21.0, 20.5, WALK, &mut rng, 2.8, None),
        tuft(cfg, 20.5, 20.8, WALK, &mut rng, 2.4, None),
        tuft(cfg, 17.5, -20.5, WALK, &mut rng, 2.8, None),
        &side(
            &creeper(cfg, &[[-19.0, WALK], [-20.5, 11.0], [-17.6, 13.5]], &mut rng, None, None, 1.7)
                .rotate(0.0, 0.0, 180.0)
                .translate(0.0, T, 0.0),
            270.0,
            H,
        ) ^ &bx(-H, H, -H, H, 0.0, 50.0),
    ]);
    filled(vec![("tile", &m - &sockets(cfg, &ends)), ("clip", clip(cfg, 8.0, 14.2, 0.0))])
}

fn clip(cfg: &Cfg, x: f64, y: f64, ang: f64) -> Manifold {
    dogbone_clip(cfg, x, y, WALK + 0.01, ang, 3.0, SEWER_CLIP[0], SEWER_CLIP[1], SEWER_CLIP[2])
}
