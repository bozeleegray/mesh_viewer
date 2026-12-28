//! ruin_sewer_tee
use crate::geom::{V3, linspace, v};
use crate::kits::infernal::bone;
use crate::kits::ruin::{gap, grid_ends, tuft};
use crate::kits::ruin_props::barrel;
use crate::kits::sewer::{H, HW, L, SEAT, WALK, ZS, brick_wall, bricks, ground, pier, rat, rib, side, slime, sockets, spill};
use crate::kits::underdark::filled;
use crate::kits::village::{T, arange, bx, cyl_y, diff, rod, sphere, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 226;
    let mut rng = Rng::new(seed);
    let ends = grid_ends("tee", L).into_iter().map(V3).collect::<Vec<_>>();
    let (cut, cul) = culvert(cfg, 0.0, 11.0, 15.0);
    let front = brick_wall(
        cfg,
        L,
        Some(&[[-25.0, 28.0], [-17.0, 34.0], [-9.0, 30.0], [0.0, 28.0], [9.0, 29.0], [14.0, 24.0], [20.0, 18.0], [25.0, 16.0]]),
        &mut rng,
        T,
        None,
        0.05,
    );
    let front = union(&[
        diff(&front, &[cut]),
        cul,
        rib(cfg, -15.24, H, ZS, 30.0, 4.4, None),
        slime(9.6, 20.0, 6.0, 1.6),
        slime(-9.4, 24.0, 5.0, 1.6),
    ]);
    // walk-on iron grate over the branch channel: a frame sunk in the kerbs, bars across
    let (y0, y1, e) = (10.4, 21.0, 1.3);
    let br = cfg.pick(0.9, 1.2);
    let fx = HW + 1.3;
    let fr = &bx(-fx, fx, y0, y1, WALK - 1.3, WALK + 0.35) - &bx(-fx + e, fx - e, y0 + e, y1 - e, 0.0, 20.0);
    let ys =
        linspace(y0 + e, y1 - e, 5).collect::<Vec<_>>()[1..linspace(y0 + e, y1 - e, 5).collect::<Vec<_>>().len() - 1].to_vec();
    let grate = union(
        &[
            vec![fr],
            ys.iter()
                .copied()
                .map(|y| bx(-fx + 0.5, fx - 0.5, y - br / 2.0, y + br / 2.0, WALK - 1.2, WALK + 0.15))
                .collect::<Vec<_>>(),
            [-3.3, 0.0, 3.3]
                .into_iter()
                .map(|x| bx(x - br / 2.0, x + br / 2.0, y0 + 0.5, y1 - 0.5, WALK - 1.2, WALK + 0.15))
                .collect::<Vec<_>>(),
            [-1.0, 1.0]
                .into_iter()
                .flat_map(|sx| {
                    [y0 + e / 2.0, y1 - e / 2.0]
                        .into_iter()
                        .map(move |y| sphere(0.6, 12).translate(sx * (fx - e / 2.0), y, WALK + 0.35))
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let m = union(&[
        ground(cfg, &ends, &mut rng, None, H),
        side(&front, 270.0, H),
        pier(cfg, -1.0, 1.0, &[[-1.0, 30.0], [1.0, 28.0]], &mut rng),
        pier(cfg, 1.0, 1.0, &[[-1.0, 14.0], [1.0, 18.0]], &mut rng),
        grate,
        barrel(cfg, -20.0, -19.4, SEAT, 2.3, 5.6, true),
        bricks(cfg, &[[15.5, 14.0], [16.4, 17.6], [17.0, 10.6], [-18.6, -10.0], [20.5, -19.0]], &mut rng, WALK),
        spill(cfg, 14.5, -18.6, 6.4, 5.0, 2.6, &mut rng, 12, H),
        rat(cfg, -14.0, 13.5, WALK, -50.0, 1.0),
        rat(cfg, 15.0, -10.2, WALK, 175.0, 0.95),
        bone(cfg, v(-17.5, 11.5, WALK + 0.25), v(-13.8, 9.8, WALK + 0.25), 0.6),
        tuft(cfg, -12.0, -21.4, WALK, &mut rng, 2.8, None),
        tuft(cfg, 18.2, 18.0, WALK, &mut rng, 2.4, None),
    ]);
    filled(vec![("tile", &m - &sockets(cfg, &ends))])
}

/// Barred culvert in a wall (face-local): (cutter, ring and bars).
fn culvert(cfg: &Cfg, u: f64, w: f64, h: f64) -> (Manifold, Manifold) {
    let s = cfg.seg(64);
    let zs = WALK + h - w / 2.0;
    let arch = |grow: f64, y0: f64, y1: f64, z0: f64| {
        union(&[bx(u - w / 2.0 - grow, u + w / 2.0 + grow, y0, y1, z0, zs), cyl_y(u, zs, w / 2.0 + grow, y0, y1, s)])
    };
    let ring = &arch(2.0, 0.0, T + 0.5, WALK) - &arch(0.0, -1.0, T + 2.0, 0.0);
    let g = gap(cfg);
    let mut js = arange(0.0, 181.0, 22.5)
        .into_iter()
        .map(|a| bx(w / 2.0 - 1.0, w / 2.0 + 3.0, -1.0, 0.4, -g / 2.0, g / 2.0).rotate(0.0, -a, 0.0).translate(u, 0.0, zs))
        .collect::<Vec<_>>();
    js.extend(arange(0.0, 181.0, 22.5).into_iter().map(|a| {
        bx(w / 2.0 - 1.0, w / 2.0 + 3.0, T + 0.1, T + 1.0, -g / 2.0, g / 2.0).rotate(0.0, -a, 0.0).translate(u, 0.0, zs)
    }));
    let b = cfg.pick(0.55, 0.7);
    let mut bars = [-3.3, 0.0, 3.3]
        .into_iter()
        .map(|o| rod(v(u + o, T / 2.0, WALK - 0.3), v(u + o, T / 2.0, WALK + h + 0.6 - o.abs() * 0.35), b, 12))
        .collect::<Vec<_>>();
    bars.extend([WALK + 4.6].into_iter().map(|z| rod(v(u - w / 2.0 - 0.5, T / 2.0, z), v(u + w / 2.0 + 0.5, T / 2.0, z), b, 12)));
    (arch(2.0, -1.0, T + 1.0, WALK), union(&[vec![diff(&ring, &js)], bars].concat()))
}
