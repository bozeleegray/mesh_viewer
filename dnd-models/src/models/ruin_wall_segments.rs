//! ruin_wall_segments
use crate::geom::v;
use crate::kits::infernal::horned_skull;
use crate::kits::rampart::{
    JOINT_Y, WALK_Z, WALL_B, arch, face, ivy, mass, plate, rob, slit, spill, stones, wall_sockets, wall_top, wn,
};
use crate::kits::ruin::{PH, STOREY, block, crack, tuft};
use crate::kits::ruin_props::{barrel, wooden_crate};
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, diff, union};
use crate::kits::village_arch::voussoirs;
use crate::kits::village_join::dogbone_clip;
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 222;
    let mut rng = Rng::new(seed);
    let (l, n) = (2.0 * G, wn(cfg));
    let c = STOREY / n as f64;
    let m = mass(
        cfg,
        l,
        WALL_B,
        PH,
        STOREY,
        n as f64,
        &mut rng,
        &[],
        2.6,
        &[[-3.9, 3.9, 14.0, 28.6, -1.0], [-2.3 - 8.6, -2.3 + 8.6, 0.0, 27.0, 1.0]],
        0.0,
        1.4,
    );
    let (fr, sl) = slit(cfg, 0.0, 16.6);
    let m = rob(
        cfg,
        &m,
        &[
            [-17.5, 6.0, 6.4, -1.0],
            [-13.0, 5.0, 5.0, -1.0],
            [12.0, 2.0, 7.0, -1.0],
            [18.6, 3.0, 5.4, -1.0],
            [17.4, 5.0, 6.6, 1.0],
            [11.0, 3.0, 5.0, 1.0],
            [-18.0, 7.0, 6.0, 1.0],
        ],
        WALL_B,
        PH,
        c,
        &mut rng,
    );
    // a relieving arch at the back: a scavenger's store, 6.6 mm deep
    let (nu, nw, nh) = (-2.3, 6.6, 23.0);
    let ring = voussoirs(cfg, "round", nu, PH, 2.0 * nw, nh, 1.9, -0.55, 0.3, Some(9.0), true, false, None);
    let jamb = union(
        &[-1.0, 1.0]
            .into_iter()
            .map(|s| {
                bx(
                    nu + s * nw - (if s < 0.0 { 1.9 } else { 0.0 }),
                    nu + s * nw + (if s > 0.0 { 1.9 } else { 0.0 }),
                    -0.4,
                    0.3,
                    PH,
                    PH + nh - nw,
                )
            })
            .collect::<Vec<_>>(),
    );
    let niche = arch(cfg, nu, nw, PH + nh - nw, PH, -3.0, 6.6, 0.0);
    let m = diff(
        &union(&[m.clone(), face(&fr, -1.0, WALL_B, 0.0), face(&union(&[ring, jamb]), 1.0, WALL_B, 0.0)]),
        &[
            face(
                &union(&[
                    sl,
                    crack(cfg, &[[-9.0, 37.0], [-7.2, 31.0], [-9.6, 25.0], [-7.4, 19.0], [-8.8, 14.0]], 0.0, 0.7),
                    crack(cfg, &[[20.0, 30.0], [22.0, 24.0], [19.6, 18.0]], 0.0, 0.7),
                ]),
                -1.0,
                WALL_B,
                0.0,
            ),
            face(
                &union(&[
                    niche,
                    crack(cfg, &[[nu, PH + nh + 1.8], [nu + 1.6, 30.0], [nu - 0.6, 35.0]], 0.0, 0.7),
                    crack(cfg, &[[-21.0, 20.0], [-19.0, 13.0], [-21.6, 7.0]], 0.0, 0.7),
                ]),
                1.0,
                WALL_B,
                0.0,
            ),
        ],
    );
    let bx_ = -nu;
    let m = union(&[
        m.clone(),
        plate(cfg, -l / 2.0, l / 2.0, &mut rng, 6.4, PH),
        wall_top(cfg, -l / 2.0, l / 2.0, &mut rng, &[(-19.05, "whole"), (-6.35, "low"), (6.35, "out"), (19.05, "whole")]),
    ]);
    let m = union(
        &[
            vec![
                m.clone(),
                barrel(cfg, bx_ - 3.4, 8.2, PH, 2.3, 5.6, false),
                wooden_crate(cfg, bx_ + 3.0, 8.0, PH, 8.0, 4.4),
                horned_skull(cfg, bx_ + 3.0, 8.0, PH + 3.7, 1.5, 180.0, false),
                spill(cfg, 13.5, -9.6, 7.5, 3.6, 4.4, &mut rng, 9, &[], [-25.0, 25.0], PH, [1.6, 2.4]),
                spill(cfg, -18.4, 9.6, 6.4, 3.6, 4.2, &mut rng, 7, &[], [-25.2, 25.0], PH, [1.6, 2.4]),
            ],
            stones(cfg, &[[-0.6, 10.6], [1.2, -8.4], [24.0, -8.6]], &mut rng, WALK_Z, [1.6, 2.2], 15.0),
            vec![block(cfg, -1.6, -7.8, WALK_Z + 0.9, 3.0, &mut rng, 25.0)],
            vec![
                tuft(cfg, 1.6, 11.4, WALK_Z, &mut rng, 2.2, None),
                tuft(cfg, -3.0, -11.6, PH, &mut rng, 2.6, None),
                tuft(cfg, 17.8, 11.6, PH, &mut rng, 2.4, None),
                tuft(cfg, -20.0, -11.6, PH, &mut rng, 2.2, None),
                ivy(cfg, &[[-23.0, PH], [-21.5, 9.0], [-23.0, 16.0], [-20.4, 23.0], [-21.6, 30.0]], -1.0, WALL_B, &mut rng),
                ivy(cfg, &[[-21.5, 9.0], [-17.0, 14.0], [-15.8, 19.0]], -1.0, WALL_B, &mut rng),
                ivy(cfg, &[[8.0, 38.0], [7.0, 32.0], [8.6, 26.0], [7.0, 21.0]], -1.0, WALL_B + 0.3, &mut rng),
                ivy(cfg, &[[22.4, PH], [20.0, 9.0], [22.0, 17.0], [20.4, 25.0], [21.6, 33.0]], 1.0, WALL_B, &mut rng),
            ],
        ]
        .concat(),
    );
    let m = diff(
        &(&m ^ &bx(-l / 2.0, l / 2.0, -G / 2.0, G / 2.0, 0.0, 99.0)),
        &[wall_sockets(cfg, &[v(l / 2.0, JOINT_Y, 0.0), v(-l / 2.0, JOINT_Y, 180.0)])],
    );
    filled(vec![("wall", m), ("clip", dogbone_clip(cfg, -9.0, 4.0, WALK_Z + 0.01, 25.0, 3.0, 2.4, 2.2, 4.0))])
}
