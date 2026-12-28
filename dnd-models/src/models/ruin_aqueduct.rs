//! ruin_aqueduct
use crate::geom::v;
use crate::kits::infernal::bone;
use crate::kits::rampart::{
    AB, ABED, AE, AH, AL, AW, AX, AZC, AZS, RIM, an, aq_sockets, buttress, channel, face, ivy, mass, plate, rob, spill, stains,
    stones,
};
use crate::kits::ruin::{PH, SEWER_CLIP, crack, tuft};
use crate::kits::ruin_props::campfire;
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, cyl_y, diff, union};
use crate::kits::village_join::dogbone_clip;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 219;
    let mut rng = Rng::new(seed);
    let n = an(cfg);
    let c = AH / n as f64;
    let e = AL / 2.0;
    let m = mass(cfg, AL, AB, PH, AH, n as f64, &mut rng, &[v(-AX, AW, AZS), v(AX, AW, AZS)], 2.6, &[], 0.0, 0.0);
    let m = rob(
        cfg,
        &m,
        if !cfg.fdm {
            &[
                [-2.0, 9.0, 5.0, -1.0],
                [3.0, 8.0, 4.0, -1.0],
                [-35.0, 8.0, 4.6, -1.0],
                [-35.2, 8.0, 4.4, 1.0],
                [34.6, 9.0, 5.0, 1.0],
            ]
        } else {
            &[[0.0, 7.0, 5.0, -1.0], [0.0, 6.0, 5.0, 1.0]]
        },
        AB,
        PH,
        c,
        &mut rng,
    );
    let m = diff(
        &m,
        &[
            face(&crack(cfg, &[[-22.0, 43.0], [-19.6, 41.5], [-20.6, 38.0]], 0.0, 0.7), -1.0, AB, 0.0),
            face(&crack(cfg, &[[27.0, 43.0], [29.5, 38.5], [28.2, 34.6], [31.5, 30.0]], 0.0, 0.7), -1.0, AB, 0.0),
            face(&crack(cfg, &[[-29.0, 43.0], [-31.4, 38.0], [-30.0, 33.5]], 0.0, 0.7), 1.0, AB, 0.0),
        ],
    );
    let m = union(&[
        m.clone(),
        plate(cfg, -e, e, &mut rng, 6.4, PH),
        buttress(cfg, -4.05, 4.05, &mut rng),
        buttress(cfg, -e, -e + 4.05, &mut rng),
        buttress(cfg, e - 4.05, e, &mut rng),
        channel(cfg, &mut rng, -AL / 2.0, AL / 2.0, &[[-15.6, 6.4], [-8.6, 6.6], [-1.4, 6.8], [19.0, 6.6]]),
    ]);
    let m = diff(
        &m,
        &[crack(cfg, &[[-1.4, -8.0], [-0.2, -3.0], [-2.4, 1.5], [-0.6, 8.0]], 0.0, 0.7)
            .rotate(-90.0, 0.0, 0.0)
            .scale(1.0, -1.0, 1.0)
            .translate(0.0, 0.0, RIM)],
    );
    // a cover slab has dropped into the channel
    let drop = bx(-3.2, 3.2, -5.4, 5.4, -0.9, 0.9).rotate(10.0, 14.0, 8.0).translate(9.4, 0.2, ABED + 2.2);
    let y = G / 2.0;
    let m = union(
        &[
            vec![
                m.clone(),
                drop,
                stains(cfg, -1.0, 6.0, AZC + 0.4, 9.0, &mut rng, AB),
                stains(cfg, 1.0, -29.0, AZC + 0.4, 6.5, &mut rng, AB),
                campfire(cfg, 28.4, 7.6, PH, &mut rng),
                bone(cfg, v(22.6, 9.6, PH + 0.6), v(25.0, 6.6, PH + 0.6), 0.6),
                bedroll(cfg, 11.6, 8.6, PH),
                spill(cfg, -32.6, -10.0, 4.4, 3.8, 3.4, &mut rng, 9, &[], [-e, e], PH, [1.6, 2.4]),
                spill(cfg, 7.6, -8.4, 5.0, 4.4, 3.0, &mut rng, 7, &[], [-99.0, 99.0], PH, [1.8, 3.4]),
            ],
            stones(cfg, &[[-32.4, 10.8], [-6.0, -10.6], [14.4, -10.0], [30.8, -10.6]], &mut rng, PH, [1.8, 3.0], 15.0),
            vec![
                tuft(cfg, -30.6, 11.4, PH, &mut rng, 2.6, None),
                tuft(cfg, -6.4, 11.0, PH, &mut rng, 2.6, None),
                tuft(cfg, 33.0, -11.4, PH, &mut rng, 2.6, None),
                tuft(cfg, -30.0, 3.8, ABED + 1.7, &mut rng, 3.2, None),
                tuft(cfg, 29.0, -4.2, ABED + 1.7, &mut rng, 3.2, None),
                tuft(cfg, 2.4, 11.8, AZS + 1.0, &mut rng, 2.4, None),
                tuft(cfg, -36.6, -11.6, AZS + 0.6, &mut rng, 2.2, None),
                ivy(cfg, &[[-36.4, 28.0], [-35.0, 33.0], [-36.6, 38.5], [-34.6, 42.0]], -1.0, AB, &mut rng),
                ivy(cfg, &[[-2.6, PH], [-0.8, 8.0], [-2.6, 14.0], [-0.6, 20.0]], -1.0, AE, &mut rng),
                ivy(cfg, &[[1.8, 27.0], [0.0, 32.0], [2.0, 38.0], [0.6, 42.0]], 1.0, AB, &mut rng),
                ivy(cfg, &[[37.0, PH], [36.2, 9.0], [37.2, 16.0], [36.4, 21.0]], 1.0, AE - 0.1, &mut rng),
            ],
        ]
        .concat(),
    );
    let m = diff(&(&m ^ &bx(-e, e, -y, y, 0.0, 99.0)), &[aq_sockets(cfg, &[[e, 0.0], [-e, 180.0]])]);
    filled(vec![
        ("aqueduct", m),
        ("clip", dogbone_clip(cfg, -8.0, 4.0, RIM + 0.01, 12.0, 3.0, SEWER_CLIP[0], SEWER_CLIP[1], SEWER_CLIP[2])),
    ])
}

fn bedroll(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let s = cfg.seg(32);
    let r = 1.5;
    let mut roll = union(
        &[
            vec![cyl_y(0.0, r - 0.2, r, -3.2, 3.2, s)],
            [-1.8, 1.8].into_iter().map(|q| cyl_y(0.0, r - 0.2, r + 0.25, q - 0.5, q + 0.5, s)).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    if !cfg.fdm {
        roll = diff(
            &roll,
            &[-5.8, 2.8]
                .into_iter()
                .map(|q| &cyl_y(0.0, r - 0.2, 0.95, q, q + 3.0, s) - &cyl_y(0.0, r - 0.2, 0.6, q - 1.0, q + 4.0, s))
                .collect::<Vec<_>>(),
        );
    }
    roll.rotate(0.0, 0.0, 78.0).translate(x, y, z)
}
