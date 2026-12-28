//! Swamp Herbalist (2x2): a wattle hut on six braced log piles in a water base. The plank
//! platform (separate print) carries the hut and an open front porch with a pole drying rack hung
//! with herb bundles and strings of dried mushrooms, a shelf cabinet of corked bottles and jars
//! against the front wall, a large jar and a basket by the door and a side handrail. Inside: a
//! hearth with a cauldron, a worktable with a mortar and pestle and bottles, a shelf cabinet of
//! bottles and jars along the back wall, a pole of drying herbs across the room and a sleeping
//! mat. The reed-thatch roof lifts off. A pole ladder climbs from the water; a punt is moored at
//! the front; toadstools grow on the mud bank in the back corner. Pieces: base, hut, roof.
use crate::geom::v;
use crate::kits::swamp::{
    WATER, basket, bottle, cabinet, footing, handrail, hearth, herb_bundle, jar, lily_pad, mushroom_string, punt, reed_mat,
    reeds, ridge_bands, round_pile, shelf_load, table, toadstool, water_plate, wattle_house,
};
use crate::kits::village::{G, T, arange, bx, cone, cyl, cyl_x, make_room, rod, sphere, union};
use crate::kits::village_props::{cross_brace, ladder, plank_platform, stilts_lashing};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 306;
    let mut rng = Rng::new(seed as u64);
    let (pw, pd, pcy) = (40.0, 36.0, 2.0);
    let z_p = 14.0;
    let pr = 2.0;
    let pile_xy = [-13.0, 17.0].into_iter().flat_map(|y| [-16.0, 0.0, 16.0].into_iter().map(move |x| [x, y])).collect::<Vec<_>>();
    let joists = [-15.0, 0.0, 15.0];
    // hut walls y -3 .. 19; porch y -16 .. -3
    let (w, d, hcy) = (28.0, 22.0, 8.0);
    let hw = 40.0;
    // base
    let plate = water_plate(
        cfg,
        2.0,
        2.0,
        &mut rng,
        &pile_xy.iter().copied().map(|[x, y]| [x, y, pr]).collect::<Vec<_>>(),
        Some([17.0, 19.0, 10.0, 7.0]),
        &[],
    );
    let piles = pile_xy.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, z_p, pr, &mut rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, pr, &mut rng, "mud")).collect::<Vec<_>>();
    let mut braces = Vec::new();
    for y in [-13.0, 17.0] {
        braces.push(cross_brace(cfg, [-16.0, y], [0.0, y], 5.0, z_p - 3.5, pr, true));
        braces.push(cross_brace(cfg, [0.0, y], [16.0, y], 5.0, z_p - 3.5, pr, true));
    }
    for x in [-16.0, 16.0] {
        braces.push(cross_brace(cfg, [x, -13.0], [x, 17.0], 5.0, z_p - 3.5, pr, false));
    }
    let y_front = pcy - pd / 2.0;
    let lad_x = -10.0;
    let lad = ladder(cfg, [lad_x, y_front - 5.5, WATER - 0.5], [lad_x, y_front - 1.5, z_p + 4.6], 7.0, 5, 0.65, 0.5, 2.5);
    let boat = punt(cfg, 10.0, -21.0, WATER - 0.9, 18.0, 7.0, 3.0);
    // mud bank top (approx.)
    let zb = WATER + 2.0;
    let shrooms = vec![
        toadstool(cfg, 14.5, 19.5, zb, 2.6, 1.6),
        toadstool(cfg, 17.0, 21.0, zb - 0.2, 1.8, 1.1),
        toadstool(cfg, 20.5, 18.0, zb - 0.3, 2.2, 1.3),
        toadstool(cfg, 12.5, 21.5, zb - 0.6, 1.5, 0.9),
    ];
    let deco = vec![
        reeds(cfg, 21.5, 15.0, 7, &mut rng, WATER + 1.2, 1.5, [7.0, 12.0]),
        reeds(cfg, 8.0, 21.0, 5, &mut rng, WATER + 0.5, 1.5, [6.0, 9.0]),
        reeds(cfg, -21.0, -19.0, 7, &mut rng, 2.4, 1.5, [6.0, 9.0]),
        reeds(cfg, -21.0, 5.0, 5, &mut rng, 2.4, 1.5, [6.0, 9.0]),
        lily_pad(cfg, -16.0, -21.5, 2.2, &mut rng),
        lily_pad(cfg, -6.5, 8.0, 2.4, &mut rng),
        lily_pad(cfg, -8.0, 21.5, 2.0, &mut rng),
        lily_pad(cfg, 4.0, -21.0, 1.8, &mut rng),
    ];
    let (hx, hy) = (G - 0.05, G - 0.05);
    let base =
        &union(&[vec![plate], piles, feet, braces, vec![lad, boat], shrooms, deco].concat()) ^ &bx(-hx, hx, -hy, hy, -1.0, 100.0);
    // hut on the platform
    let (plat, z_top) = plank_platform(cfg, pw, pd, z_p, &mut rng, &joists, &pile_xy, 3.0, 0.0, pcy);
    let door = [-7.0, 13.0, 31.0];
    let windows = vec![("right", 0.0, 15.0, 8.0, 8.0), ("left", -2.0, 15.0, 8.0, 8.0), ("back", 6.0, 16.0, 8.0, 7.0)];
    let walls = wattle_house(cfg, w, d, hw, &mut rng, door, &windows, None, 1.9, true);
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let mut inner = vec![hearth(cfg, -4.0, 1.0, 3.2, 9, true)];
    // back-wall cabinet of bottles and jars (clear of the back window at x 2 .. 10)
    let (cx0, cx1) = (-ix + 0.3, 0.5);
    inner.push(cabinet(cfg, cx0, cx1, iy - 3.4, iy - 0.05, -0.1, 19.0, &[6.5, 12.5], "y1"));
    for zs in [0.0, 6.4, 12.4] {
        inner.push(shelf_load(cfg, &arange(cx0 + 2.0, cx1 - 1.2, 2.6), iy - 1.8, zs, &mut rng));
    }
    // worktable on the right with mortar, pestle and bottles
    let (tx0, tx1, ty0, ty1) = (ix - 6.5, ix - 0.3, -iy + 1.0, -iy + 10.0);
    inner.push(table(cfg, tx0, tx1, ty0, ty1, -0.1, 9.0));
    inner.extend([
        mortar(cfg, tx0 + 2.2, ty0 + 2.6, 8.9),
        bottle(cfg, tx1 - 1.6, ty0 + 2.0, 8.9, 1.0, 3.0),
        bottle(cfg, tx1 - 1.8, ty0 + 5.0, 8.9, 0.8, 2.6),
        jar(cfg, tx0 + 2.0, ty1 - 2.0, 8.8, 1.2, 2.8),
    ]);
    // sleeping mat along the left wall (in front of the cabinet), pillow
    inner.push(reed_mat(cfg, -ix + 0.2, -ix + 6.0, -iy + 0.4, -iy + 7.0 + 2.0));
    inner.push(sphere(1.0, cfg.seg(24)).scale(2.2, 1.6, 1.0).translate(-ix + 3.1, -iy + 7.4, 0.9));
    // pole of drying herbs across the room under the eaves
    let zp = hw - 6.5;
    inner.push(cyl_x(4.0, zp, cfg.r_haft(0.6), -w / 2.0 + 1.0, w / 2.0 - 1.0, cfg.seg(16)));
    for (k, x) in arange(-ix + 2.0, ix - 1.5, 3.0).into_iter().enumerate() {
        inner.push(if k % 2 == 0 {
            herb_bundle(cfg, x, 4.0, zp, 4.5, &mut rng)
        } else {
            mushroom_string(cfg, x, 4.0, zp, 2, 2.3)
        });
    }
    let hut = union(&[vec![walls], inner].concat()).translate(0.0, hcy, z_top);
    // porch dressing (absolute coordinates; deck at z_top)
    // front wall outer face (y = -3)
    let yw = hcy - d / 2.0;
    let mut porch = Vec::new();
    // drying rack: two posts and a cross pole, hung with herb bundles and mushroom strings
    let ry = -12.5;
    let (rx0, rx1) = (1.5, 17.0);
    let rh = 22.0;
    let pr_ = cfg.r_haft(0.8);
    for x in [rx0, rx1] {
        porch.push(cyl(x, ry, z_top - 0.3, pr_, rh + 1.5, cfg.seg(16)));
        porch.push(stilts_lashing(cfg, x, ry, z_top + rh - 1.2, pr_, 1));
    }
    porch.push(cyl_x(ry, z_top + rh, cfg.r_haft(0.65), rx0 - 1.5, rx1 + 1.5, cfg.seg(16)));
    for (k, x) in arange(rx0 + 2.2, rx1 - 1.0, 2.2).into_iter().enumerate() {
        if k % 2 == 0 {
            porch.push(herb_bundle(cfg, x, ry, z_top + rh, rng.uniform(4.5, 6.0), &mut rng));
        } else {
            porch.push(mushroom_string(cfg, x, ry, z_top + rh, 3, 2.3));
        }
    }
    // shelf cabinet of bottles and jars against the front wall, right of the door
    let (sx0, sx1) = (2.6, 11.2);
    porch.push(cabinet(cfg, sx0, sx1, yw - 3.6, yw - 0.05, z_top - 0.1, 15.0, &[5.5], "y1"));
    porch.push(shelf_load(cfg, &arange(sx0 + 1.6, sx1 - 0.8, 2.5), yw - 1.9, z_top + 0.7, &mut rng));
    porch.push(shelf_load(cfg, &arange(sx0 + 1.6, sx1 - 0.8, 2.5), yw - 1.9, z_top + 5.4, &mut rng));
    // by the door: a big jar and a basket of mushrooms
    porch.push(jar(cfg, -16.5, yw - 3.0, z_top - 0.1, 2.0, 5.0));
    let bk = basket(cfg, -16.0, -12.0, z_top - 0.1, 2.0, 2.6, 3.4, 0, None);
    let caps = [[-0.8, -0.5], [0.8, 0.2], [0.0, 0.9]]
        .into_iter()
        .map(|[dx, dy]| sphere(1.0, cfg.seg(16)).scale(1.0, 1.0, 0.65).translate(-16.0 + dx, -12.0 + dy, z_top + 1.4))
        .collect::<Vec<_>>();
    porch.extend([bk]);
    porch.extend(caps);
    // side handrail on the right
    porch.push(handrail(cfg, &[[pw / 2.0 - 0.9, yw - 0.5], [pw / 2.0 - 0.9, y_front + 0.9]], z_top, 8.0, 0.7, 0.55, 7.0, true));
    let hut = union(&[vec![plat, hut.clone()], porch].concat());
    // roof
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, info) = gable_roof(cfg, w, d, hw, &mut rng_r, 52.0, "thatch", 3.4, 2.4, 2.4, "plank", None, None, 3.0, None);
    let roof =
        union(&[roof.clone(), ridge_bands(cfg, info.ridge_top, &[-11.0, -4.0, 4.0, 11.0], 3.4)]).translate(0.0, hcy, z_top);
    let mut pieces = vec![("base", base), ("hut", hut), ("roof", roof)];
    make_room(&mut pieces, "base", "hut", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Stone mortar with a pestle leaning in it.
fn mortar(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let wt = cfg.pick(0.7, 1.0);
    let m = &cone(x, y, z, 1.4, 1.7, 1.8, cfg.seg(24)) - &cyl(x, y, z + 0.7, 1.7 - wt, 2.0, cfg.seg(24));
    let p = rod(v(x - 0.3, y, z + 0.9), v(x + 1.4, y + 0.4, z + 3.6), cfg.r_haft(0.45), cfg.seg(24));
    union(&[m, p])
}
