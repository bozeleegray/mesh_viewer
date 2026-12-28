//! Stilt Longhouse (3x2): a large communal wattle house on twelve braced log piles. The plank
//! platform (separate print) carries the house at the back and a wide open veranda at the front with
//! a handrail, baskets and jars; inside, a communal fire pit (stone ring, firewood, a cooking pot
//! hung from a pole tripod) with sitting mats round it and sleeping mats along the end walls. The
//! long reed-thatch roof lifts off. A pole ladder climbs from the water to the veranda; a punt is
//! moored at the front and a mud bank with reeds fills the back corner. Pieces: base, house, roof.
use crate::geom::v;
use crate::kits::swamp::{
    WATER, footing, handrail, hearth, jar, lily_pad, punt, reed_mat, reeds, round_pile, sack, water_plate, wattle_house,
};
use crate::kits::village::{G, T, bx, cone, cyl, diff, make_room, minmax, rod, sphere, union};
use crate::kits::village_props::{cross_brace, ladder, plank_platform};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 295;
    let mut rng = Rng::new(seed as u64);
    let (pw, pd, pcy) = (66.0, 42.0, 1.0);
    let z_p = 13.0;
    let pr = 2.1;
    let xs_p = [-28.0, -9.3, 9.3, 28.0];
    let ys_p = [-16.0, 1.0, 17.5];
    let pile_xy = ys_p.into_iter().flat_map(|y| xs_p.into_iter().map(move |x| [x, y])).collect::<Vec<_>>();
    let joists = ys_p.map(|y| y - pcy);
    // house walls (outer), centre y: walls y -7 .. 21
    let (w, d, hcy) = (60.0, 28.0, 7.0);
    let hw = 40.0;
    // base
    let plate = water_plate(
        cfg,
        3.0,
        2.0,
        &mut rng,
        &pile_xy.iter().map(|&[x, y]| [x, y, pr]).collect::<Vec<_>>(),
        Some([30.0, 19.0, 9.0, 6.0]),
        &[],
    );
    let piles = pile_xy.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, z_p, pr, &mut rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, pr, &mut rng, "mud")).collect::<Vec<_>>();
    let mut braces = Vec::new();
    for y in [ys_p[0], ys_p[2]] {
        for (xa, xb) in xs_p[..3].iter().copied().zip(xs_p[1..].iter().copied()) {
            braces.push(cross_brace(cfg, [xa, y], [xb, y], 5.0, z_p - 3.5, pr, true));
        }
    }
    for x in [xs_p[0], xs_p[3]] {
        for (ya, yb) in ys_p[..2].iter().copied().zip(ys_p[1..].iter().copied()) {
            braces.push(cross_brace(cfg, [x, ya], [x, yb], 5.0, z_p - 3.5, pr, false));
        }
    }
    let y_front = pcy - pd / 2.0;
    let lad_x = -20.0;
    let lad = ladder(cfg, [lad_x, y_front - 4.0, WATER - 0.5], [lad_x, y_front - 1.5, z_p + 4.6], 7.0, 5, 0.65, 0.5, 2.5);
    let boat = punt(cfg, 16.0, -21.3, WATER - 0.9, 20.0, 7.0, -3.0);
    // clumps and pads stay at least 1 mm inside the plate edge (the crop would leave slivers)
    let deco = vec![
        reeds(cfg, 30.0, 17.5, 9, &mut rng, WATER + 1.5, 2.0, [7.0, 12.0]),
        reeds(cfg, 22.0, 19.5, 6, &mut rng, WATER + 0.5, 1.5, [6.0, 9.0]),
        reeds(cfg, -32.0, -19.0, 7, &mut rng, 2.4, 1.5, [6.0, 9.0]),
        reeds(cfg, -32.0, 8.0, 6, &mut rng, 2.4, 1.5, [6.0, 9.0]),
        reeds(cfg, 0.0, 20.0, 5, &mut rng, 2.4, 1.5, [6.0, 9.0]),
        lily_pad(cfg, -30.0, -21.5, 2.0, &mut rng),
        lily_pad(cfg, -2.0, -21.0, 2.0, &mut rng),
        lily_pad(cfg, -18.0, 9.0, 2.6, &mut rng),
        lily_pad(cfg, 19.0, 9.5, 2.0, &mut rng),
        lily_pad(cfg, -14.0, 21.5, 2.0, &mut rng),
    ];
    let (hx, hy) = (1.5 * G - 0.05, G - 0.05);
    let base = &union(&[vec![plate], piles, feet, braces, vec![lad, boat], deco].concat()) ^ &bx(-hx, hx, -hy, hy, -1.0, 120.0);
    // house: platform, walls, veranda, interior
    let (plat, z_top) = plank_platform(cfg, pw, pd, z_p, &mut rng, &joists, &pile_xy, 3.0, 0.0, pcy);
    let door = [0.0, 15.0, 31.0];
    let windows = vec![
        ("front", -19.0, 15.0, 8.0, 8.0),
        ("front", 19.0, 15.0, 8.0, 8.0),
        ("back", -15.0, 15.0, 9.0, 8.0),
        ("back", 15.0, 15.0, 9.0, 8.0),
        ("left", 0.0, 15.0, 8.0, 8.0),
        ("right", 0.0, 15.0, 8.0, 8.0),
    ];
    let walls = wattle_house(cfg, w, d, hw, &mut rng, door, &windows, None, 1.9, true);
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    // communal fire pit with a pole tripod and hanging pot, sitting mats round it
    let (fx, fy) = (0.0, 1.0);
    let mut inner = vec![hearth(cfg, fx, fy, 5.5, 11, false)];
    let apex = v(fx, fy, 17.0);
    let tr = cfg.r_haft(0.6);
    for a in [90.0_f64, 210.0, 330.0] {
        let foot = v(fx + 7.5 * a.to_radians().cos(), fy + 7.0 * a.to_radians().sin(), 0.0);
        inner.push(rod(
            foot,
            v(apex[0] + (apex[0] - foot[0]) * 0.12, apex[1] + (apex[1] - foot[1]) * 0.12, apex[2] + 1.6),
            tr,
            cfg.seg(24),
        ));
    }
    inner.push(rod(v(fx, fy, apex[2]), v(fx, fy, 8.6), cfg.r_haft(0.4), cfg.seg(24)));
    let pot = &sphere(2.6, cfg.seg(32)).translate(fx, fy, 6.0) ^ &bx(-500.0, 500.0, -500.0, 500.0, 3.6, 7.8);
    let pot = diff(
        &union(&[pot, cyl(fx, fy, 7.6, 2.0, 1.0, cfg.seg(32)), cyl(fx, fy, 8.4, 0.9, 0.5, cfg.seg(16))]),
        &[cyl(fx, fy, 5.6, 1.4, 2.2, cfg.seg(24))],
    );
    inner.push(pot);
    for [mx, my, mw, md] in [[-12.0, 1.0, 5.0, 9.0], [12.0, 1.0, 5.0, 9.0], [0.0, -8.0, 9.0, 4.0]] {
        inner.push(reed_mat(cfg, mx - mw / 2.0, mx + mw / 2.0, my - md / 2.0, my + md / 2.0));
    }
    // sleeping mats along both end walls, with pillows
    for s in [-1.0, 1.0] {
        let x_in = s * ix;
        for y0 in [-iy + 1.0, 1.5] {
            let [xa, xb] = minmax(x_in - s * 0.2, x_in - s * 9.0);
            inner.push(reed_mat(cfg, xa, xb, y0, y0 + 9.0));
            inner.push(sphere(1.0, cfg.seg(24)).scale(1.8, 3.0, 1.1).translate(x_in - s * 2.4, y0 + 4.5, 0.9));
        }
    }
    // storage at the back wall: jars and sacks
    inner.extend([
        jar(cfg, -5.0, iy - 2.6, -0.1, 2.0, 5.5),
        jar(cfg, -1.0, iy - 2.4, -0.1, 1.7, 4.8),
        sack(cfg, 4.0, iy - 2.8, -0.1, 2.0),
        sack(cfg, 8.0, iy - 2.6, -0.1, 1.8),
    ]);
    let house = union(&[vec![walls], inner].concat()).translate(0.0, hcy, z_top);
    // veranda: handrail on the front (open at the ladder head and the steps to the door) and the right side
    let yv = y_front + 0.9;
    let xr = pw / 2.0 - 0.9;
    let rail = vec![
        handrail(cfg, &[[xr, hcy - d / 2.0 + 0.5], [xr, yv], [9.0, yv]], z_top, 8.0, 0.7, 0.55, 7.0, true),
        handrail(cfg, &[[-xr, hcy - d / 2.0 + 0.5], [-xr, yv], [lad_x - 5.0, yv]], z_top, 8.0, 0.7, 0.55, 7.0, true),
        handrail(cfg, &[[lad_x + 5.0, yv], [-9.0, yv]], z_top, 8.0, 0.7, 0.55, 7.0, true),
    ];
    let mut vprops = vec![
        jar(cfg, 24.0, -14.5, z_top - 0.1, 1.9, 5.0),
        jar(cfg, 27.5, -12.0, z_top - 0.1, 1.6, 4.4),
        sack(cfg, -28.5, -12.0, z_top - 0.1, 1.9),
    ];
    let bt = cfg.pick(0.9, 1.3);
    vprops.push(
        &cone(-25.0, -9.8, z_top - 0.1, 2.0, 2.6, 4.0, cfg.seg(24))
            - &cone(-25.0, -9.8, z_top + 1.0, 2.0 - bt, 2.6 - bt, 4.0, cfg.seg(24)),
    );
    let house = union(&[vec![plat, house], rail, vprops].concat());
    // roof
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, _) = gable_roof(cfg, w, d, hw, &mut rng_r, 50.0, "thatch", 3.4, 2.6, 2.4, "plank", None, None, 3.0, None);
    let roof = roof.translate(0.0, hcy, z_top);
    let mut pieces = vec![("base", base), ("house", house), ("roof", roof)];
    make_room(&mut pieces, "base", "house", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}
