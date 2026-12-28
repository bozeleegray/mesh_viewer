//! ruin_wall_segments_breach
use crate::geom::v;
use crate::kits::rampart::{JOINT_Y, WALK_Z, WALL_B, broken, ivy, mass, no_crumbs, plate, rob, wall_sockets, wall_top, wn};
use crate::kits::ruin::{PH, STOREY, block, rubble, tuft};
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, cyl, diff, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2222;
    let mut rng = Rng::new(seed);
    let (l, n) = (2.0 * G, wn(cfg));
    let c = STOREY / n as f64;
    let m = mass(cfg, l, WALL_B, PH, STOREY, n as f64, &mut rng, &[], 2.6, &[], 0.0, 1.4);
    let m = rob(
        cfg,
        &m,
        &[[-20.0, 5.0, 6.0, -1.0], [22.2, 4.0, 4.8, -1.0], [20.0, 7.0, 5.6, -1.0], [-20.6, 4.0, 5.4, 1.0], [20.0, 6.0, 5.6, 1.0]],
        WALL_B,
        PH,
        c,
        &mut rng,
    );
    let m = union(&[
        m.clone(),
        wall_top(cfg, -l / 2.0, l / 2.0, &mut rng, &[(-19.05, "low"), (-6.35, "gone"), (6.35, "gone"), (19.05, "whole")]),
    ]);
    let zs = [(0..n).map(|k| PH + k as f64 * c).collect::<Vec<_>>(), vec![WALK_Z - 1.7, WALK_Z + 20.0]].concat();
    let (cl, sl) = broken(cfg, &[[PH, -12.4], [8.0, -14.4], [24.0, -14.6], [38.0, -15.4]], 0.2, 1.0, &zs, WALL_B, &mut rng, 1.3);
    let (cr, sr) = broken(cfg, &[[PH, 12.4], [8.0, 14.4], [26.0, 14.4], [38.0, 15.2]], -0.2, -1.0, &zs, WALL_B, &mut rng, 1.3);
    let m = no_crumbs(&diff(&m, &[cl, cr]));
    let y = G / 2.0 - 0.15;
    let heap = rubble(
        cfg,
        &|x: f64, yy: f64| {
            9.0 * (1.0 - (yy / 13.0).powi(2)) * (0.62 + 0.38 * (x.abs() / 14.0).powi(2))
                - (if yy.abs() > WALL_B - 0.8 { (x.abs() - 11.0).max(0.0) * 0.8 } else { 0.0 })
        },
        [-16.4, 16.4, -y, y],
        &mut rng,
        cfg.choose(46, 30) as usize,
        [2.0, 4.0],
        2.0,
        &[[0.0, 0.0, 10.2, 4.4]],
        0.35,
        &[],
    );
    let big = vec![
        block(cfg, -10.4, -9.0, PH + 2.6, 4.4, &mut rng, 18.0),
        block(cfg, 10.6, -8.8, PH + 2.8, 4.6, &mut rng, 18.0),
        block(cfg, 10.0, 9.2, PH + 2.6, 4.2, &mut rng, 18.0),
    ];
    // room for a 25 mm base
    let m = union(
        &[
            vec![
                m.clone(),
                plate(cfg, -l / 2.0, l / 2.0, &mut rng, 6.4, PH),
                diff(&union(&[vec![sl, sr, heap], big].concat()), &[cyl(0.0, 0.0, PH + 4.42, 12.8, 9.0, cfg.seg(96))]),
            ],
            vec![
                tuft(cfg, -21.0, -11.6, PH, &mut rng, 2.4, None),
                tuft(cfg, 21.0, 11.6, PH, &mut rng, 2.4, None),
                tuft(cfg, -19.4, 9.8, WALK_Z, &mut rng, 2.2, None),
                tuft(cfg, -11.4, 10.6, PH + 1.4, &mut rng, 2.8, None),
                tuft(cfg, 5.0, -11.9, PH + 0.6, &mut rng, 2.2, None),
                ivy(cfg, &[[-22.4, PH], [-20.6, 10.0], [-22.6, 18.0], [-20.0, 27.0], [-21.4, 33.0]], -1.0, WALL_B, &mut rng),
                ivy(cfg, &[[17.0, PH + 3.0], [18.4, 13.0], [16.6, 21.0], [18.2, 28.0]], -1.0, WALL_B, &mut rng),
                ivy(cfg, &[[-18.0, PH], [-19.6, 11.0], [-17.6, 19.0], [-19.0, 28.0]], 1.0, WALL_B, &mut rng),
                ivy(cfg, &[[22.0, PH], [20.4, 10.0], [22.2, 19.0], [20.4, 26.0]], 1.0, WALL_B, &mut rng),
            ],
        ]
        .concat(),
    );
    let m = diff(
        &(&m ^ &bx(-l / 2.0, l / 2.0, -G / 2.0, G / 2.0, 0.0, 99.0)),
        &[wall_sockets(cfg, &[v(l / 2.0, JOINT_Y, 0.0), v(-l / 2.0, JOINT_Y, 180.0)])],
    );
    filled(vec![("wall", m)])
}
