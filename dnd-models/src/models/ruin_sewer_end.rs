//! ruin_sewer_end
use crate::geom::{V3, linspace, v};
use crate::kits::infernal::{bone, horned_skull};
use crate::kits::ruin::{crack, grid_ends, tuft};
use crate::kits::ruin_props::{barrel, wooden_crate};
use crate::kits::sewer::{
    H, L, SEAT, WALK, WATER, ZS, brick_wall, bricks, ground, pipe, rat, relieving, rib, side, slime, sockets, spill, stream,
};
use crate::kits::underdark::filled;
use crate::kits::village::{T, cyl, diff, rod, sphere, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2262;
    let mut rng = Rng::new(seed);
    let ends = grid_ends("end", L).into_iter().map(V3).collect::<Vec<_>>();
    let head = -11.4;
    let left = brick_wall(
        cfg,
        L,
        Some(&[[-25.0, 32.0], [-12.0, 36.0], [12.0, 36.0], [18.0, 30.0], [25.0, 22.0]]),
        &mut rng,
        T,
        None,
        0.05,
    );
    let (p, bore, _) = pipe(cfg, 0.0, 18.0, 7.4, 5.2, false);
    let left = relieving(cfg, &left, 0.0, 24.0, 29.0, 2.2);
    let left = union(&[
        diff(&union(&[left.clone(), p]), &[bore]),
        rib(cfg, -15.24, H, ZS, 30.0, 4.4, None),
        rib(cfg, 15.24, H, ZS, 22.0, 4.4, None),
        slime(8.6, 26.0, 8.0, 1.6),
        slime(-8.8, 22.0, 5.0, 1.6),
    ]);
    let back = relieving(
        cfg,
        &brick_wall(
            cfg,
            L,
            Some(&[[-25.0, 24.0], [-14.0, 31.0], [-4.0, 33.0], [8.0, 30.0], [16.0, 34.0], [25.0, 33.0]]),
            &mut rng,
            T,
            None,
            0.05,
        ),
        1.0,
        22.0,
        25.0,
        2.2,
    );
    let back = union(&[
        diff(&back, &[crack(cfg, &[[17.0, 33.0], [15.5, 25.0], [18.0, 17.0], [16.5, 8.0]], 0.0, 0.7)]),
        rib(cfg, -15.24, H, ZS, 30.0, 4.4, None),
        slime(4.0, 24.0, 7.0, 1.6),
        slime(1.6, 21.0, 4.0, 1.6),
    ]);
    let front = brick_wall(
        cfg,
        L,
        Some(&[[-25.0, 24.0], [-18.0, 17.0], [-8.0, 11.0], [3.0, 12.0], [12.0, 16.0], [18.0, 22.0], [25.0, 25.0]]),
        &mut rng,
        T,
        None,
        0.05,
    );
    let x0 = -H + T;
    let z0 = 18.0 - 4.0 + 0.9;
    let w = 5.4;
    let fall = vec![
        (v(x0 + 0.9, 0.0, z0), 0.9),
        (v(x0 + 5.5, 0.0, z0), 0.95),
        (v(x0 + 7.8, 0.0, z0 - 0.4), 1.0),
        (v(x0 + 9.6, 0.0, z0 - 2.4), 0.98),
        (v(x0 + 11.0, 0.0, z0 - 5.4), 0.95),
        (v(x0 + 12.0, 0.0, z0 - 8.6), 1.05),
        (v(x0 + 12.4, 0.0, WATER - 0.6), 1.3),
    ];
    let ripple = linspace(-1.9, 1.9, 6)
        .map(|a| sphere(1.0, 20).scale(1.5, 1.3, 0.6).translate(x0 + 12.5 + 2.4 * a.cos(), 3.0 * a.sin(), WATER))
        .collect::<Vec<_>>();
    // iron grate leaning on the wall, torn off the pipe
    let b = cfg.pick(0.55, 0.7);
    let gr = union(
        &[
            vec![&cyl(0.0, 0.0, 0.0, 5.0, 1.2, 40) - &cyl(0.0, 0.0, -1.0, 3.9, 4.0, 40)],
            [-1.9, 0.0, 1.9].into_iter().map(|o| rod(v(o, -4.4, 0.6), v(o, 4.4, 0.6), b, 12)).collect::<Vec<_>>(),
            vec![rod(v(-4.4, 0.0, 0.6), v(4.4, 0.0, 0.6), b, 12)],
        ]
        .concat(),
    );
    let gr = gr.rotate(68.0, 0.0, 0.0).translate(-10.4, 20.6, WALK + 4.6);
    let m = union(
        &[
            vec![
                ground(cfg, &ends, &mut rng, Some(head), H),
                side(&left, 180.0, H),
                side(&back, 90.0, H),
                side(&front, 270.0, H),
                stream(&fall, w, 1.0),
            ],
            ripple,
            vec![
                gr,
                barrel(cfg, -19.0, 14.4, SEAT, 2.3, 5.6, false),
                wooden_crate(cfg, -17.6, -14.0, SEAT, 22.0, 4.0),
                wooden_crate(cfg, -12.6, -19.0, SEAT, -12.0, 3.6),
                horned_skull(cfg, 19.6, 17.9, SEAT, 1.7, 20.0, false),
                bone(cfg, v(10.6, -11.6, WALK + 0.25), v(13.6, -9.4, WALK + 0.25), 0.6),
                bone(cfg, v(-4.0, -11.4, WALK + 0.25), v(-0.6, -9.6, WALK + 0.25), 0.6),
                spill(cfg, 4.0, -18.4, 7.4, 5.4, 2.8, &mut rng, 14, H),
                bricks(cfg, &[[13.5, -13.2], [-6.4, -13.6], [17.6, -19.6]], &mut rng, WALK),
                rat(cfg, -12.4, 11.4, WALK, -8.0, 1.0),
                rat(cfg, 11.5, -17.8, WALK, 170.0, 0.95),
                tuft(cfg, 21.4, 20.8, WALK, &mut rng, 2.8, None),
                tuft(cfg, -20.8, -20.6, WALK, &mut rng, 2.6, None),
            ],
        ]
        .concat(),
    );
    filled(vec![("tile", &m - &sockets(cfg, &ends))])
}
