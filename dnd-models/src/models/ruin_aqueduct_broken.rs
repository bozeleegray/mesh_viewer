//! ruin_aqueduct_broken
use crate::geom::{linspace, v};
use crate::kits::rampart::{
    AB, ABED, AE, AH, AL, AW, AX, AZC, AZS, CHW, RIM, an, aq_sockets, broken, buttress, channel, face, flow, ivy, mass,
    no_crumbs, plate, rob, spill, stains, stones, tri, voussoir,
};
use crate::kits::ruin::{PH, crack, gap, rubble, tuft};
use crate::kits::ruin_props::fracture;
use crate::kits::underdark::filled;
use crate::kits::village::{G, arange, bx, diff, relief_slab, sphere, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2191;
    let mut rng = Rng::new(seed);
    let n = an(cfg);
    let c = AH / n as f64;
    let (e, y) = (AL / 2.0, G / 2.0);
    let m = mass(cfg, AL, AB, PH, AH, n as f64, &mut rng, &[v(-AX, AW, AZS), v(AX, AW, AZS)], 2.6, &[], 0.0, 0.0);
    let m = rob(
        cfg,
        &m,
        if !cfg.fdm {
            &[[-1.0, 9.0, 5.0, -1.0], [-34.8, 9.0, 5.0, -1.0], [1.0, 8.0, 5.0, 1.0], [35.0, 8.0, 4.4, 1.0]]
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
            face(&crack(cfg, &[[-13.0, 43.0], [-14.6, 39.4], [-12.4, 36.0]], 0.0, 0.7), -1.0, AB, 0.0),
            face(&crack(cfg, &[[-28.0, 43.0], [-30.4, 38.0], [-29.4, 34.0]], 0.0, 0.7), -1.0, AB, 0.0),
            face(&crack(cfg, &[[8.0, 43.0], [10.4, 38.0], [9.0, 34.0]], 0.0, 0.7), 1.0, AB, 0.0),
        ],
    );
    let m = union(&[
        m.clone(),
        buttress(cfg, -4.05, 4.05, &mut rng),
        buttress(cfg, -e, -e + 4.05, &mut rng),
        buttress(cfg, e - 4.05, e, &mut rng),
        channel(cfg, &mut rng, -AL / 2.0, AL / 2.0, &[[-27.0, 6.6], [-20.0, 6.4]]),
    ]);
    // the second arch: a springer of about 50 degrees stands, stepped back above it; the far half pier is a stump
    let a = 50.0_f64.to_radians();
    let w = 40.0;
    let wedge = Manifold::extrude(
        &tri(&[[0.0, 0.0], [w * (PI - a).cos(), w * (PI - a).sin()], [0.0, 60.0], [60.0, 60.0], [60.0, 0.0]]),
        80.0,
    )
    .rotate(90.0, 0.0, 0.0)
    .translate(AX, 40.0, AZS);
    let ringout = AW + 2.6;
    let zq = AZS + ringout * a.sin();
    let low = &wedge ^ &bx(0.0, 99.0, -40.0, 40.0, AZS - 0.01, zq);
    let zs = [
        vec![zq],
        {
            let mut list = Vec::new();
            for z in arange(PH, AZC + 0.1, c) {
                if z > zq + 1.0 {
                    list.push(z);
                }
            }
            list
        },
        vec![AZC + 2.4, RIM - 2.4, RIM + 5.0],
    ]
    .concat();
    let (cut, core) = broken(
        cfg,
        &[[zq, AX - ringout * a.cos() + 0.6], [AZC, 7.6], [ABED, 6.6], [RIM, 3.6]],
        e + 1.0,
        1.0,
        &zs,
        AB + 0.8,
        &mut rng,
        1.0,
    );
    // stump
    let zt = vec![PH + 3.0 * c, PH + 4.0 * c, PH + 5.0 * c];
    let st = [[-20.0, -4.6], [3.6, 20.0], [-4.61, 3.61]]
        .into_iter()
        .enumerate()
        .map(|(k, [ya, yb])| bx(e - 9.0, e + 1.0, ya, yb, zt[k], 99.0))
        .collect::<Vec<_>>();
    let m = diff(&m, &[vec![low, bx(AX + 2.0, e + 1.0, -40.0, 40.0, AZS - 2.0, 99.0), cut], st].concat());
    let m = no_crumbs(&m);
    let heap = rubble(
        cfg,
        &|x: f64, yy: f64| 8.6 * (1.0 - ((x - 26.5) / 12.5).powi(2) - (yy / 15.5).powi(2)),
        [12.6, e - 0.1, -y + 0.2, y - 0.2],
        &mut rng,
        cfg.choose(40, 26) as usize,
        [2.0, 4.0],
        2.0,
        &[[21.2, 0.2, 5.6, 4.6]],
        0.35,
        &[],
    );
    // a length of the channel lies on the rubble: bed and both kerbs
    let piece = union(
        &[
            vec![bx(-4.6, 4.6, -11.2, 11.2, 0.0, 3.0)],
            [-1, 1]
                .into_iter()
                .map(|k| bx(-4.6, 4.6, (k as f64 * CHW).min(k as f64 * 11.2), (k as f64 * CHW).max(k as f64 * 11.2), 2.9, 8.2))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let g = gap(cfg) / 2.0;
    let piece = diff(
        &piece,
        &[
            [-1, 1]
                .into_iter()
                .map(|k| bx(-9.0, 9.0, k as f64 * 11.2 - 0.35, k as f64 * 11.2 + 0.35, 4.9 - g, 4.9 + g))
                .collect::<Vec<_>>(),
            vec![bx(-1.4 - g, -1.4 + g, -20.0, 20.0, 7.8, 9.0)],
            fracture(v(4.4, -9.0, 5.0), v(1.0, -0.3, 0.3), &mut rng, 2, 0.25, 0.8),
            fracture(v(-4.4, 8.0, 5.0), v(-1.0, 0.2, 0.3), &mut rng, 2, 0.25, 0.8),
        ]
        .concat(),
    );
    let piece = piece.rotate(3.0, -24.0, 7.0).translate(29.6, 0.2, PH + 4.4);
    let vous = vec![
        voussoir(&mut rng, 1.0).rotate(78.0, 0.0, 25.0).translate(15.8, -8.6, PH + 1.4),
        voussoir(&mut rng, 1.0).rotate(95.0, 10.0, -40.0).translate(33.6, -9.0, PH + 2.4),
        voussoir(&mut rng, 1.0).rotate(84.0, 0.0, 70.0).translate(16.8, 9.2, PH + 1.6),
    ];
    // the channel spills over the break: a ragged sheet of strands that thins out and parts on the way down
    let d = cfg.pick(0.8, 0.95);
    let (xs, mut strands) = (9.4, Vec::new());
    for [yy, w, drop, dx] in [
        [-2.6, 1.0, 0.45, 0.0],
        [-1.5, 1.2, 1.0, 0.5],
        [-0.2, 1.2, 1.0, 0.1],
        [1.1, 1.1, 1.0, 0.6],
        [2.3, 1.0, 0.62, 0.2],
        [3.3, 0.9, 0.3, 0.4],
    ] {
        let zl = AZS + 13.0 - drop * (AZS + 13.0 - PH - 0.4);
        let zm = (AZS + 11.0 + zl) / 2.0;
        strands.push(flow(&[
            [2.4, yy * 1.5, ABED + 1.3, 1.6, 1.0],
            [6.6, yy * 1.35, ABED + 0.9, w * 1.2, 1.0],
            [xs - 0.6 + dx * 0.5, yy * 1.2, ABED - 4.0, d, w],
            [xs + 0.5 + dx, yy, AZS + 11.0, d, w * 0.95],
            [xs + 1.1 + dx, yy * 0.85, zm, d, w * 0.9],
            [xs + 1.5 + dx, yy * 0.75, zl, d, w * (if drop == 1.0 { 1.2 } else { 0.75 })],
        ]));
    }
    let foam = [[0.2, 1.0], [1.2, 1.2], [2.4, 0.9], [3.3, 1.2], [4.3, 1.0], [5.4, 1.1]]
        .into_iter()
        .map(|[t, q]| sphere(1.0, 14).scale(q, q, 0.7 * q).translate(xs + 1.8 + 2.3 * t.cos(), 2.4 * t.sin(), PH + 0.7))
        .collect::<Vec<_>>();
    let water = union(&[strands, foam].concat());
    let pool_ = pool(cfg, xs + 1.6, 0.2, 5.6, 6.4);
    let m = union(
        &[
            vec![m.clone(), plate(cfg, -e, e, &mut rng, 6.4, PH), core, heap, piece, water, pool_],
            vous,
            vec![
                spill(cfg, -32.6, 10.0, 4.4, 3.8, 3.2, &mut rng, 8, &[], [-e, e], PH, [1.6, 2.4]),
                tuft(cfg, -31.4, -11.2, PH, &mut rng, 2.6, None),
                tuft(cfg, -6.4, 11.2, PH, &mut rng, 2.6, None),
                tuft(cfg, -6.2, -11.4, PH, &mut rng, 2.4, None),
                tuft(cfg, 12.6, 11.4, PH, &mut rng, 3.0, None),
                tuft(cfg, 9.0, -11.2, PH, &mut rng, 3.0, None),
                tuft(cfg, -33.0, 4.0, ABED + 1.7, &mut rng, 3.2, None),
                tuft(cfg, -9.4, -4.2, ABED + 1.7, &mut rng, 3.2, None),
                tuft(cfg, 36.4, -8.4, zt[0], &mut rng, 2.2, None),
                ivy(cfg, &[[-36.4, PH], [-35.2, 9.0], [-36.6, 15.0], [-35.4, 21.0]], -1.0, AE - 0.1, &mut rng),
                ivy(cfg, &[[2.4, 27.0], [0.4, 32.0], [2.4, 38.0], [0.6, 42.0]], -1.0, AB, &mut rng),
                ivy(cfg, &[[-2.4, PH], [-0.6, 8.0], [-2.4, 14.0], [-0.8, 20.0]], 1.0, AE - 0.1, &mut rng),
                ivy(cfg, &[[35.0, 28.0], [36.6, 33.0], [34.8, 39.0]], 1.0, AB, &mut rng),
                stains(cfg, 1.0, 5.4, AZC + 0.4, 9.0, &mut rng, AB),
            ],
            stones(cfg, &[[-33.0, -9.4], [-7.6, -10.4], [-7.0, 9.4]], &mut rng, PH, [1.8, 3.0], 15.0),
        ]
        .concat(),
    );
    let m = diff(&(&m ^ &bx(-e, e, -y, y, 0.0, 99.0)), &[aq_sockets(cfg, &[[-e, 180.0]])]);
    filled(vec![("aqueduct", m)])
}

/// Puddle with rings on the paving.
fn pool(cfg: &Cfg, cx: f64, cy: f64, rx: f64, ry: f64) -> Manifold {
    let st = if cfg.draft { 1.2 } else { 0.45 };
    let (xs, ys) = (
        linspace(cx - rx, cx + rx, ((2.0 * rx / st) as i64 + 1) as usize).collect::<Vec<_>>(),
        linspace(cy - ry, cy + ry, ((2.0 * ry / st) as i64 + 1) as usize).collect::<Vec<_>>(),
    );
    let water = relief_slab(&xs, &ys, PH - 0.8, |x, y| {
        let r = (x - cx).hypot(y - cy);
        PH + 0.55 + 0.3 * (r * 1.9).cos() * (-r / 6.0).exp()
    });
    let an = linspace(0.0, 2.0 * PI, 64).collect::<Vec<_>>();
    let out = Manifold::extrude(
        &tri(&an
            .iter()
            .copied()
            .map(|a| [cx + rx * a.cos() * (0.93 + 0.06 * (3.0 * a).sin()), cy + ry * a.sin() * (0.93 + 0.06 * (2.0 * a).cos())])
            .collect::<Vec<_>>()),
        9.0,
    );
    &water ^ &out
}
