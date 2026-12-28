//! Clan Longhouse (#128), 3x2. Pieces: base (plate, piles, ladders), house (plank platform, walls, four family
//! bays with hearths, front gallery), roof (with carved, upswept ridge ends).
use crate::geom::{v, V3};
use crate::kits::jungle::{
    bowl, broadleaf, door_cut, door_frame, fern, jar, jungle_plate, litter, metate, palm_thatch, pole_daub_wall, serpent_head,
    three_stone_hearth, vine, Surface,
};
use crate::kits::underdark::{ball, filled, Area, PH};
use crate::kits::village::{arange, at, bx, cone, cyl, cyl_x, cyl_y, diff, hull_points, make_room, rod, union};
use crate::kits::village_props::{plank_platform, round_pile, stilts_lashing};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 128;
    let mut rng = Rng::new(seed as u64);
    // platform underside
    let zp = PH + 12.0;
    let pc = [0.0, 1.0];
    let (xs, ys) = ([-27.0, -13.5, 0.0, 13.5, 27.0], v(-15.0, 1.0, 17.0));
    let rp = 1.8;
    let plate = jungle_plate(
        cfg,
        3.0,
        2.0,
        seed,
        &xs.into_iter()
            .flat_map(|x| ys.0.into_iter().map(move |y| Area::Rect([x - 3.0, x + 3.0, y - 3.0, y + 3.0])))
            .collect::<Vec<_>>(),
        Vec::new(),
        0.8,
        0.2,
        &[],
        0.3,
    );
    let mut piles = {
        let mut list = Vec::new();
        for x in xs {
            for y in ys.0 {
                list.push(round_pile(cfg, x, y, PH - 0.6, zp, rp, &mut rng));
            }
        }
        list
    };
    piles.extend(xs.into_iter().flat_map(|x| ys.0.into_iter().map(move |y| stilts_lashing(cfg, x, y, PH + 3.0, rp * 1.06, 2))));
    piles.extend(
        [[-27.0, -13.5], [27.0, 13.5]]
            .into_iter()
            .map(|[x0, x1]| rod(v(x0, ys[0], PH + 2.6), v(x1, ys[0], zp - 1.6), cfg.r_haft(0.65), cfg.seg(24))),
    );
    let ld = [-1.0, 1.0]
        .into_iter()
        .map(|q| notched_log(cfg, v(q * 21.0, -23.2, PH - 0.6), v(q * 21.0, -19.6, zp + 4.2), 1.7, 2.6))
        .collect::<Vec<_>>();
    let ground = vec![
        jar(cfg, -8.0, -21.6, PH, 2.0, 5.2),
        jar(cfg, -5.0, -22.4, PH, 1.8, 4.2),
        bowl(cfg, 6.0, -21.8, PH, 1.8, 1.6, "fruit"),
        metate(cfg, -20.0, 8.0, PH, 20.0, 7.0),
        union(
            &[[0.0, 8.0], [0.0, 9.8], [0.0, 11.6], [1.0, 8.9], [1.0, 10.7]]
                .into_iter()
                .map(|[k, y]| cyl_x(y, PH + 0.7 + 1.6 * k, 0.9, 8.0, 18.0, 12))
                .collect::<Vec<_>>(),
        ),
    ];
    let base = union(&[vec![plate], piles, ld, ground].concat());
    let sb = Surface::new(&base);
    let gr = vec![
        broadleaf(cfg, -34.0, -21.8, PH + 0.2, 3.4, &mut rng, 5, 52.0),
        fern(cfg, 34.0, -21.8, PH + 0.2, 3.4, &mut rng, 8),
        broadleaf(cfg, 34.0, 22.0, PH + 0.2, 3.0, &mut rng, 5, 52.0),
        fern(cfg, -34.0, 22.0, PH + 0.2, 3.0, &mut rng, 8),
        broadleaf(cfg, -20.0, -6.0, PH + 0.2, 3.2, &mut rng, 5, 52.0),
        fern(cfg, 20.0, 9.0, PH + 0.2, 3.2, &mut rng, 8),
        vine(cfg, &sb, &[[-28.0, PH + 1.0], [-26.6, PH + 6.0], [-27.4, zp - 1.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        vine(cfg, &sb, &[[13.5, PH + 1.0], [14.6, PH + 6.0], [13.2, zp - 1.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        litter(cfg, &sb, &[[-36.0, 36.0, -24.6, -19.0], [-36.0, -30.0, -18.0, 22.0]], 18, &mut rng, [2.6, 3.8]),
    ];
    let base = &union(&[vec![base.clone()], gr].concat()) ^ &bx(-38.0, 38.0, -25.3, 25.3, 0.0, 200.0);
    // house: plank platform on the piles
    let (deck, zt) = plank_platform(
        cfg,
        68.0,
        39.0,
        zp,
        &mut rng,
        &[ys[0] - pc[1], ys[1] - pc[1], ys[2] - pc[1]],
        &xs.into_iter().flat_map(|x| ys.0.into_iter().map(move |y| [x, y])).collect::<Vec<_>>(),
        3.0,
        pc[0],
        pc[1],
    );
    let (hx, hy, ax) = (0.0, 8.6, 18.0);
    let (ri, ro) = (8.0, 11.0);
    let zw = zt + 31.0;
    let yf = hy - ro;
    let (dw, dh) = (9.0, 30.0);
    let doors = [-6.8, 6.8];
    let wall = pole_daub_wall(
        cfg,
        hx,
        hy,
        ax,
        0.0,
        ri,
        ro,
        zt - 0.2,
        zw,
        &mut rng,
        6.0,
        Some(&|x: f64, y: f64| {
            !(y < hy && doors.into_iter().map(|d| (x - d).abs()).fold(f64::INFINITY, f64::min) < dw / 2.0 + 1.6)
        }),
    );
    let wall = diff(
        &wall,
        &doors.into_iter().map(|x| door_cut(x, yf, dw, dh, yf - 2.0, yf + 4.0).translate(0.0, 0.0, zt)).collect::<Vec<_>>(),
    );
    let (roof, kerb, zr) = palm_thatch(cfg, hx, hy, ax, 0.0, ri, zw, 24.0, &mut rng, 3.0, 3.0, 3.2, cfg.pick(2.4, 3.0));
    let mut house =
        [vec![deck, wall, kerb], doors.into_iter().map(|x| door_frame(cfg, x, yf, dw, dh, zt, 0.9)).collect::<Vec<_>>()].concat();
    // four family bays: pole screens, a hearth, a sleeping mat and a jar in each
    let bx_ = v(-13.5, 0.0, 13.5);
    for x in bx_.0 {
        let poles = arange(hy - ri + 0.6, hy + ri - 0.4, cfg.pick(1.45, 1.65))
            .into_iter()
            .map(|y| cyl(x, y, zt - 0.2, cfg.pick(0.75, 0.85), 12.0, 12))
            .collect::<Vec<_>>();
        house.extend(poles);
        house.extend([cyl_y(x, zt + 11.6, cfg.pick(0.7, 0.8), hy - ri - 0.2, hy + ri + 0.2, 12)]);
    }
    let cs = [-20.6, -6.75, 6.75, 20.6];
    for (i, x) in cs.into_iter().enumerate() {
        house.push(three_stone_hearth(cfg, x, hy - 1.6, zt, 2.6, &mut rng));
        house.push(bx(x - 3.6, x + 3.6, hy + 3.4, hy + 7.6, zt - 0.2, zt + 0.7));
        house.push(jar(cfg, x + (if i % 2 != 0 { 3.4 } else { -3.4 }), hy - 4.8, zt, 1.7, 4.2));
        // rolled blanket on the mat
        house.push(cyl_x(hy + 6.4, zt + 1.6, 1.1, x - 3.0, x + 3.0, 16));
    }
    // gallery: railing along the front edge, open at the ladder tops
    let yg = pc[1] - 39.0 / 2.0 + 1.2;
    let pr = cfg.r_haft(0.7);
    for [xa, xb] in [[-32.6, -23.4], [-18.6, 18.6], [23.4, 32.6]] {
        let n = (((xb - xa) / 6.0_f64).round_ties_even() as i64).max(1);
        for k in 0..n + 1 {
            house.push(cyl(xa + (xb - xa) * k as f64 / n as f64, yg, zt - 0.2, pr, 9.0, 12));
        }
        house.push(cyl_x(yg, zt + 8.4, pr, xa - 0.5, xb + 0.5, 12));
        house.push(cyl_x(yg, zt + 4.4, cfg.r_haft(0.55), xa, xb, 12));
    }
    house.extend([
        jar(cfg, -28.0, yg + 4.0, zt, 2.0, 5.0),
        bowl(cfg, 28.0, yg + 3.4, zt, 1.8, 1.6, "fruit"),
        union(&(0..3).map(|k| cyl_x(yg + 3.0 + 1.5 * k as f64, zt + 0.7, 0.9, -4.0, 4.0, 12)).collect::<Vec<_>>()),
    ]);
    let house = union(&house);
    let sh = Surface::new(&house);
    let house = union(&[
        house.clone(),
        vine(
            cfg,
            &sh,
            &[[-30.2, zt + 1.0], [-29.4, zt + 10.0], [-30.6, zt + 20.0], [-29.8, zw - 2.0]],
            &mut rng,
            Some(0.0),
            2,
            3.0,
            1.6,
        ),
        vine(cfg, &sh, &[[16.0, zt + 1.0], [15.0, zt + 12.0], [16.4, zt + 22.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        vine(cfg, &sh, &[[-12.0, zt + 1.0], [-14.0, zt + 12.0], [-11.0, zt + 24.0]], &mut rng, Some(180.0), 2, 3.0, 1.6),
    ]);
    // roof: ridge beam with upswept ends carved as serpent heads
    let rb = cfg.r_haft(1.1);
    let mut ridge = vec![cyl_x(hy, zr + 0.5, rb + 0.2, -ax - 1.0, ax + 1.0, 16)];
    for s in [-1.0, 1.0] {
        let (a, b) = (v(s * (ax + 0.6), hy, zr + 0.5), v(s * (ax + 4.0), hy, zr + 3.9));
        ridge.push(rod(a, b, rb + 0.2, cfg.seg(24)));
        ridge.push(serpent_head(cfg, 0.0, 0.0, 0.0, 0.55, 90.0 * s).translate(b[0] - s * 1.2, hy, b[2] - 0.6));
    }
    ridge.extend(arange(-ax + 2.0, ax - 1.0, 6.0).into_iter().map(|x| ball(cfg, x, hy, zr + 0.6, 1.7, [0.7, 1.0, 1.0], 12)));
    let roof = union(&[vec![roof.clone()], ridge].concat());
    let sr = Surface::new(&roof);
    let roof = union(&[
        roof.clone(),
        vine(cfg, &sr, &[[-24.0, zw + 4.0], [-22.0, zw + 9.0], [-24.0, zw + 14.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        vine(cfg, &sr, &[[20.0, zw + 4.0], [21.0, zw + 9.0]], &mut rng, Some(180.0), 2, 3.0, 1.6),
    ]);
    let mut pieces = vec![
        ("base", base),
        ("house", &house ^ &bx(-38.0, 38.0, -25.3, 25.3, zp, 200.0)),
        ("roof", &roof ^ &bx(-38.0, 38.0, -25.3, 25.3, zw, 200.0)),
    ];
    make_room(&mut pieces, "base", "house", 60.0, 80.0);
    filled(pieces)
}

/// Notched-log ladder from foot p0 to top p1: a log with a step notch cut into its front every `step` mm.
fn notched_log(_cfg: &Cfg, p0: V3, p1: V3, r: f64, step: f64) -> Manifold {
    let (p0, p1) = (p0, p1);
    let l = (p1 - p0).len();
    let log = cone(0.0, 0.0, 0.0, r * 1.06, r * 0.95, l, 18);
    let cuts = arange(step, l - 1.0, step)
        .into_iter()
        .map(|zk| {
            hull_points(
                &[-r - 1.0, r + 1.0]
                    .into_iter()
                    .flat_map(|x| {
                        [[-r - 1.0, zk - 1.1], [-r - 1.0, zk], [-r * 0.35, zk], [-r * 0.35, zk - 0.2]]
                            .into_iter()
                            .map(move |[y, z]| v(x, y, z))
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    let m = diff(&log, &cuts);
    let d = (p1 - p0) / l;
    let tilt = d[2].acos().to_degrees();
    // front of the log faces away from the lean
    let az = d[0].atan2(-d[1]).to_degrees();
    at(&m.rotate(tilt, 0.0, 0.0).rotate(0.0, 0.0, az), p0)
}
