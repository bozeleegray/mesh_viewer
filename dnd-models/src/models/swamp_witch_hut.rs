//! Crooked Witch's Hut (2x2): a wattle hut on six braced log piles in a water base, its walls
//! leaning over towards the front-right and its reed-thatch roof slumped further to the right on a
//! tilted wall top, with a crooked, elbowed stovepipe under a rain hat. The plank platform carries
//! the hut and an open front porch: a big three-legged cauldron of bubbling brew with a paddle over
//! a stone-ringed fire, two crooked poles crowned with candle-lit skull lanterns, a gallows post with
//! a skull lantern hanging from its arm, and a pole rack on the right hung with twig-and-bone charms
//! and herb bundles. Inside: a hearth with a pot, a shelf cabinet of bottles and jars with a skull
//! on top, a sleeping mat, and a pole under the eaves hung with charms, herbs and mushrooms. Two
//! more skull stakes stand in the water at the front; toadstools grow on a mud bank at the back.
//! Detail pass: a rickety table inside the door with an open spell book, a mortar and pestle and a
//! candle, and a stool; her broom leaning beside the door; a black cat on the porch; a crow on the ridge.
//! The roof lifts off. Pieces: base, hut, roof.
use crate::geom::{M3, V3, linspace, v};
use crate::kits::swamp::{
    WATER, bottle, cabinet, footing, handrail, hearth, herb_bundle, jar, lily_pad, mushroom_string, reed_mat, reeds, ridge_bands,
    round_pile, shelf_load, toadstool, water_plate, wattle_house,
};
use crate::kits::village::{G, T, arange, at, bx, cone, cyl, cyl_x, cyl_y, cylinder, diff, make_room, place, rod, sphere, union};
use crate::kits::village_props::{cross_brace, ladder, plank_platform, stilts_lashing};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// shear: walls drift +X and -Y (towards the front) per mm of height
const LEAN_X: f64 = 0.085;
/// shear: walls drift +X and -Y (towards the front) per mm of height
const LEAN_Y: f64 = -0.03;
/// extra roll of the roof (and wall top) towards +X, degrees
const SLUMP: f64 = 3.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 298;
    let mut rng = Rng::new(seed as u64);
    let (pw, pd, pcy) = (42.0, 40.0, 1.0);
    let z_p = 14.0;
    let pr = 2.0;
    let pile_ys = [-15.0, 17.0];
    let pile_xy = pile_ys.into_iter().flat_map(|y| [-17.0, 0.0, 17.0].into_iter().map(move |x| [x, y])).collect::<Vec<_>>();
    let joists = [pile_ys[0] - pcy, 0.0, pile_ys[1] - pcy];
    let (w, d, hw) = (24.0, 20.0, 40.0);
    // hut x -15 .. 9 and y -1 .. 19 at the floor
    let (hcx, hcy) = (-3.0, 9.0);
    // base
    let plate = water_plate(
        cfg,
        2.0,
        2.0,
        &mut rng,
        &pile_xy.iter().copied().map(|[x, y]| [x, y, pr]).collect::<Vec<_>>(),
        Some([-15.0, 20.5, 9.0, 6.0]),
        &[],
    );
    let piles = pile_xy.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, z_p, pr, &mut rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, pr, &mut rng, "mud")).collect::<Vec<_>>();
    let mut braces = Vec::new();
    for y in pile_ys {
        braces.push(cross_brace(cfg, [-17.0, y], [0.0, y], 5.0, z_p - 3.5, pr, true));
        braces.push(cross_brace(cfg, [0.0, y], [17.0, y], 5.0, z_p - 3.5, pr, true));
    }
    for x in [-17.0, 17.0] {
        braces.push(cross_brace(cfg, [x, pile_ys[0]], [x, pile_ys[1]], 5.0, z_p - 3.5, pr, false));
    }
    let y_front = pcy - pd / 2.0;
    let lad = ladder(cfg, [5.0, y_front - 5.0, WATER - 0.5], [5.0, y_front - 1.5, z_p + 4.6], 7.0, 5, 0.65, 0.5, 2.5);
    let zb = WATER + 2.0;
    let shrooms = vec![
        toadstool(cfg, -18.5, 20.0, zb, 2.4, 1.5),
        toadstool(cfg, -14.0, 22.0, zb - 0.4, 1.7, 1.1),
        toadstool(cfg, -10.5, 19.5, zb - 0.5, 2.0, 1.2),
        toadstool(cfg, -20.5, 23.0, zb - 0.8, 1.4, 0.9),
    ];
    let mut stakes = vec![
        skull_post(cfg, -21.5, -21.5, 0.6, 14.0, [-6.0, -5.0], 1.0, -15.0, true),
        skull_post(cfg, 21.5, -21.0, 0.6, 11.5, [5.0, 7.0], 1.0, 20.0, true),
    ];
    stakes.extend([
        footing(cfg, -21.5, -21.5, WATER, 0.9, &mut rng, "mud"),
        footing(cfg, 21.5, -21.0, WATER, 0.9, &mut rng, "mud"),
    ]);
    let deco = vec![
        reeds(cfg, 22.0, 12.0, 7, &mut rng, 2.4, 1.5, [7.0, 12.0]),
        reeds(cfg, -22.0, -6.0, 6, &mut rng, 2.4, 1.5, [6.0, 9.0]),
        reeds(cfg, -4.0, 22.5, 5, &mut rng, 2.4, 1.3, [6.0, 9.0]),
        reeds(cfg, 14.5, -22.5, 5, &mut rng, 2.4, 1.2, [5.0, 8.0]),
        lily_pad(cfg, -12.0, -22.0, 2.2, &mut rng),
        lily_pad(cfg, -6.5, 7.0, 2.4, &mut rng),
        lily_pad(cfg, 12.0, 22.5, 2.0, &mut rng),
        lily_pad(cfg, 22.0, -3.5, 1.8, &mut rng),
    ];
    let (hx, hy) = (G - 0.05, G - 0.05);
    let base = &union(&[vec![plate], piles, feet, braces, vec![lad], shrooms, stakes, deco].concat())
        ^ &bx(-hx, hx, -hy, hy, -1.0, 100.0);
    // hut on the platform (hut-local frame: floor at z = 0, centred on the hut)
    let (plat, z_top) = plank_platform(cfg, pw, pd, z_p, &mut rng, &joists, &pile_xy, 3.0, 0.0, pcy);
    let door = [1.0, 12.0, 31.0];
    let windows = vec![("left", 1.0, 15.0, 7.0, 7.0), ("right", -2.0, 16.0, 7.0, 7.0), ("back", -4.0, 17.0, 7.0, 6.0)];
    // built 5 mm tall and trimmed to the tilted top below; the texture stops under the eaves, and no
    // rolled door mat (it would hit the slumped front eave)
    let walls = wattle_house(cfg, w, d, hw + 5.0, &mut rng, door, &windows, Some(hw - 4.0), 1.9, false);
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    // pole under the eaves, hung with charms, herbs and mushrooms (leans with the walls)
    let zp = hw - 6.5;
    let mut eaves = vec![walls, cyl_x(1.5, zp, cfg.r_haft(0.6), -w / 2.0 + 1.0, w / 2.0 - 1.0, cfg.seg(16))];
    for (k, x) in arange(-ix + 2.5, ix - 1.5, 3.4).into_iter().enumerate() {
        if k % 3 == 0 {
            eaves.push(charm(cfg, x, 1.5, zp, &mut rng, 2.0));
        } else if k % 3 == 1 {
            eaves.push(herb_bundle(cfg, x, 1.5, zp, 4.5, &mut rng));
        } else {
            eaves.push(mushroom_string(cfg, x, 1.5, zp, 2, 2.3));
        }
    }
    let leaning = &shear(&union(&eaves), LEAN_X, LEAN_Y) ^ &seat(&bx(-100.0, 100.0, -100.0, 100.0, -100.0, 0.0), hw);
    let mut inner = vec![hearth(cfg, -5.0, -3.5, 2.8, 8, true)];
    let (cx0, cx1) = (-ix + 0.3, -1.5);
    inner.push(cabinet(cfg, cx0, cx1, iy - 3.4, iy - 0.05, -0.1, 17.0, &[6.0, 11.5], "y1"));
    for zs in [0.0, 5.9, 11.4] {
        inner.push(shelf_load(cfg, &arange(cx0 + 2.2, cx1 - 1.0, 2.6), iy - 1.8, zs, &mut rng));
    }
    let (sk, _) = skull(cfg, 0.8, true);
    inner.push(sk.translate((cx0 + cx1) / 2.0 + 1.0, iy - 1.8, 17.0 + cfg.pick(0.8, 1.1) - 0.1));
    inner.push(reed_mat(cfg, 1.0, ix - 0.2, -1.0, iy - 0.2));
    inner.push(sphere(1.0, cfg.seg(24)).scale(2.2, 1.6, 1.0).translate(5.2, iy - 2.0, 0.9));
    inner.push(jar(cfg, ix - 1.8, -iy + 1.8, -0.1, 1.4, 3.8));
    // a rickety round table inside the door, with an open spell book, a mortar and pestle and a candle stub,
    // and a three-legged stool
    let (tx, ty, tz) = (2.6, -3.6, 6.0);
    let ttop = cfg.pick(0.8, 1.1);
    inner.push(cyl(tx, ty, tz - ttop, 2.3, ttop, cfg.seg(32)));
    for a in [0.4_f64, 2.5, 4.6] {
        inner.push(rod(
            v(tx + 1.5 * a.cos(), ty + 1.5 * a.sin(), -0.1),
            v(tx + 1.2 * a.cos(), ty + 1.2 * a.sin(), tz - ttop + 0.1),
            cfg.r_haft(0.45),
            cfg.seg(24),
        ));
    }
    // the book, open, its pages bowed
    for sx in [-1.0, 1.0] {
        inner.push(bx(-0.95, 0.95, -0.7, 0.7, cfg.pick(0.0, -0.4), cfg.pick(0.45, 0.7)).rotate(0.0, sx * 8.0, 0.0).translate(
            tx - 0.6 + sx * 0.95,
            ty - 0.4,
            tz - 0.05,
        ));
    }
    // mortar (FDM: filled, its wall is under 0.5 mm)
    inner.push(
        &cone(tx + 1.0, ty + 1.0, tz - 0.05, 0.8, 0.95, 1.2, cfg.seg(20))
            - &(if !cfg.fdm { cyl(tx + 1.0, ty + 1.0, tz + 0.5, 0.5, 1.0, cfg.seg(20)) } else { Manifold::empty() }),
    );
    // pestle
    inner.push(rod(v(tx + 1.0, ty + 1.0, tz + 0.5), v(tx + 1.6, ty + 1.5, tz + 2.6), cfg.r_haft(0.4), cfg.seg(24)));
    // candle stub
    inner.push(cyl(tx - 1.4, ty + 1.2, tz - 0.05, cfg.pick(0.55, 0.65), 1.6, cfg.seg(16)));
    // flame
    inner.push(sphere(cfg.pick(0.5, 0.6), cfg.seg(12)).scale(1.0, 1.0, 1.6).translate(tx - 1.4, ty + 1.2, tz + 2.2));
    let (sx_, sy) = (tx - 2.6, ty - 2.4);
    inner.push(cyl(sx_, sy, 3.4, 1.4, cfg.pick(0.7, 1.0), cfg.seg(24)));
    for a in [0.3_f64, 2.4, 4.5] {
        inner.push(rod(
            v(sx_ + 1.3 * a.cos(), sy + 1.3 * a.sin(), -0.1),
            v(sx_ + 0.9 * a.cos(), sy + 0.9 * a.sin(), 3.5),
            cfg.r_haft(0.4),
            cfg.seg(24),
        ));
    }
    let hut = union(&[vec![leaning], inner].concat()).translate(hcx, hcy, z_top);
    // porch dressing (absolute coordinates; deck at z_top)
    let mut porch = Vec::new();
    let (fx, fy) = (-11.5, -11.0);
    porch.push(hearth(cfg, fx, fy, 5.0, 11, false).translate(0.0, 0.0, z_top));
    porch.push(cauldron(cfg, fx, fy, z_top + 0.5, 4.2, &mut rng));
    porch.push(skull_post(cfg, -19.0, -17.0, z_top - 0.1, 17.0, [-4.0, -7.0], 1.0, -10.0, true));
    porch.push(skull_post(cfg, 19.0, -17.0, z_top - 0.1, 14.0, [5.0, 4.0], 1.0, 15.0, true));
    // gallows post: a crooked post with an arm, a skull lantern hanging from it by a cord
    let (gx, gy) = (17.0, -6.0);
    let gr = cfg.r_haft(0.95);
    let gh = 27.0;
    porch.push(cone(gx, gy, z_top - 0.1, gr, gr * 0.9, gh + 0.1, cfg.seg(16)));
    let (ax0, ax1) = (gx + 1.0, gx - 8.5);
    porch.push(rod(v(ax0, gy, z_top + gh - 1.0), v(ax1, gy, z_top + gh - 0.2), cfg.r_haft(0.7), cfg.seg(24)));
    // knee brace
    porch.push(rod(v(gx, gy, z_top + gh - 6.0), v(gx - 4.0, gy, z_top + gh - 1.0), cfg.r_haft(0.6), cfg.seg(24)));
    porch.push(stilts_lashing(cfg, gx, gy, z_top + gh - 1.6, gr, 1));
    let (hsk, _) = skull(cfg, 0.9, false);
    let (hx_, hz) = (ax1 + 1.0, z_top + gh - 10.0);
    porch.push(rod(v(hx_, gy, z_top + gh - 0.4), v(hx_, gy, hz + 3.9), cfg.r_haft(0.4), cfg.seg(24)));
    porch.push(hsk.rotate(0.0, 0.0, -20.0).translate(hx_, gy + 0.3, hz));
    // charm rack on the right: two posts and a cross pole along Y
    let rx = 17.5;
    let (ry0, ry1) = (3.0, 19.0);
    let rh = 22.0;
    let prr = cfg.r_haft(0.8);
    for yy in [ry0, ry1] {
        porch.push(cyl(rx, yy, z_top - 0.3, prr, rh + 1.5, cfg.seg(16)));
        porch.push(stilts_lashing(cfg, rx, yy, z_top + rh - 1.2, prr, 1));
    }
    porch.push(cyl_y(rx, z_top + rh, cfg.r_haft(0.65), ry0 - 1.5, ry1 + 1.5, cfg.seg(16)));
    for (k, yy) in arange(ry0 + 2.4, ry1 - 1.0, 2.8).into_iter().enumerate() {
        porch.push(if k % 2 == 0 {
            let l = rng.uniform(2.5, 5.0);
            charm(cfg, rx, yy, z_top + rh, &mut rng, l)
        } else {
            herb_bundle(cfg, rx, yy, z_top + rh, rng.uniform(4.0, 5.5), &mut rng)
        });
    }
    // by the door: a jar, two bottles and a stool
    porch.push(jar(cfg, -18.5, -3.5, z_top - 0.1, 1.8, 4.6));
    porch.extend([bottle(cfg, -16.0, -3.0, z_top - 0.1, 1.0, 3.0), bottle(cfg, -15.6, -5.2, z_top - 0.1, 0.85, 2.6)]);
    porch.push(handrail(cfg, &[[-pw / 2.0 + 0.9, 18.0], [-pw / 2.0 + 0.9, -1.0]], z_top, 8.0, 0.7, 0.55, 7.0, true));
    // her broom leaning against the hut beside the door: a crooked handle and a bound bundle of twigs
    let (b0, b1) = (v(-12.6, -4.2, z_top + 3.4), v(-11.0, -1.6, z_top + 19.0));
    porch.push(rod(b0, b1, cfg.r_haft(0.55), cfg.seg(24)));
    // the twig bundle
    porch.push(cone(b0[0], b0[1], z_top - 0.1, 1.5, 0.75, 3.8, cfg.seg(20)));
    // its binding
    porch.push(cyl(b0[0], b0[1], z_top + 2.6, 0.9, 0.6, cfg.seg(20)));
    for a in
        linspace(0.0, 2.0 * PI, 7).collect::<Vec<_>>()[..linspace(0.0, 2.0 * PI, 7).collect::<Vec<_>>().len() - 1].iter().copied()
    {
        // splayed twigs
        porch.push(rod(
            v(b0[0] + 1.0 * a.cos(), b0[1] + 1.0 * a.sin(), z_top + 1.6),
            v(b0[0] + 1.75 * a.cos(), b0[1] + 1.75 * a.sin(), z_top - 0.05),
            cfg.r_haft(0.4),
            cfg.seg(24),
        ));
    }
    // a black cat sitting on the porch by the cauldron, watching the ladder
    porch.push(black_cat(cfg, -3.5, -15.5, z_top - 0.05, 25.0, 1.0));
    let hut = union(&[vec![plat, hut.clone()], porch].concat());
    // roof: gable thatch, tilted as one rigid piece onto the slumped wall top
    let mut rng_r = Rng::new((seed + 1) as u64);
    let pitch = 52.0;
    let (roof, info) = gable_roof(cfg, w, d, hw, &mut rng_r, pitch, "thatch", 3.4, 2.6, 2.4, "plank", None, None, 3.0, None);
    let r_top = info.ridge_top;
    let roof = union(&[roof.clone(), ridge_bands(cfg, r_top, &[-10.0, -3.5, 3.5, 10.0], 3.4)]);
    // crooked stovepipe on the back slope, its foot buried in the thatch slab
    let (py, px) = (4.0, 5.0);
    let foot = v(px, py, hw + (d / 2.0 - py) * pitch.to_radians().tan() + 1.5);
    let sr = cfg.pick(1.1, 1.3);
    let k1 = foot + v(0.6, 0.4, 6.5);
    let k2 = k1 + v(-2.2, -0.6, 3.5);
    // elbow band
    // rain hat: 45-degree
    // underside, band and
    // cone
    let pipe = vec![
        rod(foot, k1, sr, cfg.seg(24)),
        rod(k1, k2, sr, cfg.seg(24)),
        at(&sphere(sr, cfg.seg(20)), k1),
        cyl(k1[0], k1[1], k1[2] - 0.5, sr + 0.35, 1.0, cfg.seg(20)),
        cone(k2[0], k2[1], k2[2] - 0.2, sr, 2.4, 1.45, cfg.seg(24)),
        cyl(k2[0], k2[1], k2[2] + 1.2, 2.4, 0.7, cfg.seg(24)),
        cone(k2[0], k2[1], k2[2] + 1.85, 2.4, 0.6, 1.4, cfg.seg(24)),
    ];
    // a crow perched on the ridge roll
    let roof = union(
        &[vec![roof.clone()], pipe, vec![crow(cfg, cfg.pick(1.0, 1.4)).rotate(0.0, 0.0, 70.0).translate(-7.0, 0.0, r_top + 2.7)]]
            .concat(),
    );
    let roof = seat(&roof.translate(0.0, 0.0, -hw), hw).translate(hcx, hcy, z_top);
    let mut pieces = vec![("base", base), ("hut", hut), ("roof", roof)];
    make_room(&mut pieces, "base", "hut", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Shear about the plane z = 0: (x, y, z) -> (x + kx z, y + ky z, z).
fn shear(m: &Manifold, kx: f64, ky: f64) -> Manifold {
    place(m, M3([v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(kx, ky, 1.0)]), v(0.0, 0.0, 0.0))
}

/// Place m, built with its seat plane at z = 0 about the origin, onto the top of the sheared
/// walls of height hw: tilted so its local Z runs along the lean direction (kx, ky, 1), plus SLUMP
/// degrees more roll towards +X, and moved to the sheared wall-top center (kx hw, ky hw, hw). The
/// roof's lip stays parallel to the leaning walls within 3 degrees (0.16 mm over the 3 mm lip,
/// inside the 0.3 mm fit clearance).
fn seat(m: &Manifold, hw: f64) -> Manifold {
    let phi = LEAN_X.atan() + SLUMP.to_radians();
    let psi = (-LEAN_Y / (1.0 + LEAN_X.powi(2) + LEAN_Y.powi(2)).sqrt()).asin();
    let ry = M3([v(phi.cos(), 0.0, -phi.sin()), v(0.0, 1.0, 0.0), v(phi.sin(), 0.0, phi.cos())]);
    let rx = M3([v(1.0, 0.0, 0.0), v(0.0, psi.cos(), psi.sin()), v(0.0, -psi.sin(), psi.cos())]);
    let o = v(LEAN_X * hw, LEAN_Y * hw, hw);
    place(m, ry * rx, o)
}

/// Skull lantern resting on z = 0, facing -Y, about 4 s mm wide: a domed cranium, cheek and jaw
/// masses, two deep eye sockets, a nose hole and a mouth groove. candle=True: a stub candle with
/// a wax drip and a flame on the crown. Returns (skull, top_z).
fn skull(cfg: &Cfg, mut s: f64, candle: bool) -> (Manifold, f64) {
    let sg = cfg.seg(32);
    let cran = sphere(1.0, sg).scale(2.0, 2.3, 2.0).translate(0.0, 0.35, 2.7);
    let face = sphere(1.0, sg).scale(1.75, 1.4, 1.45).translate(0.0, -1.0, 1.9);
    let jaw = sphere(1.0, sg).scale(1.35, 1.25, 1.0).translate(0.0, -1.25, 1.0);
    let sk = &union(&[cran, face, jaw]) ^ &bx(-5.0, 5.0, -5.0, 5.0, 0.0, 10.0);
    // FDM: sockets further apart, a smaller nose hole and a lower, shallower mouth, so the bone between them is not a sliver
    let [er, ex] = cfg.choose([0.62, 0.78], [0.58, 0.98]);
    let mut cuts = [-1.0, 1.0]
        .into_iter()
        .map(|sx| sphere(er, cfg.seg(20)).scale(1.0, 1.1, 1.0).translate(sx * ex, -2.25, 2.55))
        .collect::<Vec<_>>();
    cuts.push(sphere(cfg.pick(0.36, 0.4), cfg.seg(16)).scale(1.0, 1.4, 1.2).translate(0.0, -2.35, 1.75));
    cuts.push(bx(-1.05, 1.05, -3.5, cfg.pick(-1.9, -2.1), cfg.pick(1.05, 0.5), cfg.pick(1.37, 0.9)));
    // tooth notches along the upper row
    if !cfg.fdm {
        cuts.extend([-0.55, 0.0, 0.55].into_iter().map(|x| bx(x - 0.15, x + 0.15, -3.5, -2.0, 1.3, 1.7)));
    }
    let sk = diff(&sk, &cuts);
    let mut top = 4.7;
    let mut parts = vec![sk];
    if candle {
        let cr = cfg.pick(0.7, 0.8);
        parts.push(cyl(0.0, 0.4, top - 0.3, cr, 2.0, cfg.seg(20)));
        parts.push(sphere(1.0, cfg.seg(16)).scale(cr + 0.15, cr + 0.15, 0.6).translate(0.0, 0.4, top - 0.1));
        parts.push(sphere(0.55, cfg.seg(16)).scale(0.7, 0.7, 1.0).translate(cr * 0.7, 0.0, top + 0.9));
        parts.push(sphere(cfg.pick(0.48, 0.55), cfg.seg(16)).scale(1.0, 1.0, 1.7).translate(0.0, 0.4, top + 2.2));
        top += 3.4;
    }
    // FDM: a larger skull keeps the socket rims at the 1 mm minimum
    s *= cfg.pick(1.0, 1.25);
    (union(&parts).scale(s, s, s), top * s)
}

/// Crooked pole from z0 rising h mm, a skull lantern (candle lit) on its top, tilted by
/// tilt = (about X, about Y) degrees about the foot. rot: skull yaw.
fn skull_post(cfg: &Cfg, x: f64, y: f64, z0: f64, h: f64, tilt: [f64; 2], s: f64, rot: f64, lash: bool) -> Manifold {
    let pr = cfg.r_haft(0.85);
    let pole = cone(0.0, 0.0, -0.4, pr, pr * 0.9, h + 0.9, cfg.seg(16));
    let (sk, _) = skull(cfg, s, true);
    let mut parts = vec![pole, sk.rotate(0.0, 0.0, rot).translate(0.0, 0.0, h)];
    if lash {
        parts.push(stilts_lashing(cfg, 0.0, 0.0, h - 3.0, pr, 1));
    }
    union(&parts).rotate(tilt[0], tilt[1], 0.0).translate(x, y, z0)
}

/// Hanging twig charm: a cord dropping L mm from z_top to a lashed cross of two sticks (one
/// long upright, one short crossbar, turned to a random yaw), with two bone beads hanging under
/// the crossbar ends.
fn charm(cfg: &Cfg, x: f64, y: f64, z_top: f64, rng: &mut Rng, l: f64) -> Manifold {
    let rs = cfg.r_haft(0.45);
    let cord = rod(v(0.0, 0.0, 0.3), v(0.0, 0.0, -l - 0.4), cfg.r_haft(0.35), cfg.seg(24));
    let zc = -l - 1.0;
    let up = rod(v(0.0, 0.0, zc + 1.2), v(0.0, 0.0, zc - 4.6), rs, cfg.seg(24));
    let bar = rod(v(-2.0, 0.0, zc - 0.6), v(2.0, 0.0, zc - 0.6), rs, cfg.seg(24));
    let knot = sphere(rs + 0.3, cfg.seg(16)).translate(0.0, 0.0, zc - 0.6);
    let mut parts = vec![cord, up, bar, knot];
    for sx in [-1.0, 1.0] {
        parts.push(rod(v(sx * 1.8, 0.0, zc - 0.6), v(sx * 1.8, 0.0, zc - 2.6), cfg.r_haft(0.35), cfg.seg(24)));
        parts.push(cyl(sx * 1.8, 0.0, zc - 4.0, cfg.pick(0.55, 0.65), 1.6, cfg.seg(16)));
    }
    parts.push(sphere(cfg.pick(0.6, 0.7), cfg.seg(16)).translate(0.0, 0.0, zc - 4.8));
    union(&parts).rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(x, y, z_top)
}

/// Three-legged iron cauldron standing at z: a round-bellied pot with a rolled rim and two lug
/// ears, filled to below the rim with brew carrying bubbles, and a paddle leaning in it.
fn cauldron(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, rng: &mut Rng) -> Manifold {
    let sg = cfg.seg(48);
    let wt = cfg.pick(0.8, 1.4);
    let legs_h = 2.2;
    // belly centre
    let zc = z + legs_h + r * 0.75;
    let z_rim = zc + r * 0.55;
    let z_brew = zc + r * 0.25;
    let outer = sphere(1.0, sg).scale(r, r, r * 0.88).translate(x, y, zc);
    let mut inner = sphere(1.0, sg).scale(r - wt, r - wt, r * 0.88 - wt).translate(x, y, zc);
    let rim_r = (r * r * (1.0 - ((z_rim - zc) / (r * 0.88)).powi(2))).max(1.0).sqrt();
    // the thicker wall ends the hollow just below the rim: carry the mouth through, or a skin closes the pot (#1308)
    if cfg.fdm {
        inner = &inner + &cyl(x, y, z_brew, rim_r - wt + 0.1, z_rim + 1.0 - z_brew, sg);
    }
    let pot = &(&outer ^ &bx(x - 2.0 * r, x + 2.0 * r, y - 2.0 * r, y + 2.0 * r, z, z_rim))
        - &(&inner ^ &bx(x - 2.0 * r, x + 2.0 * r, y - 2.0 * r, y + 2.0 * r, z_brew, z_rim + 5.0));
    let rim = &cyl(x, y, z_rim - 0.5, rim_r + 0.5, 1.0, sg) - &cyl(x, y, z_rim - 1.0, rim_r - wt + 0.1, 3.0, sg);
    let mut parts = vec![pot, rim];
    // legs
    for a in [90.0_f64, 210.0, 330.0] {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        parts.push(cone(x + r * 0.55 * c, y + r * 0.55 * s, z - 0.05, cfg.pick(0.7, 0.8), 0.95, legs_h + 1.6, cfg.seg(16)));
    }
    // lug ears
    for sx in [-1.0, 1.0] {
        parts.push(if sx > 0.0 {
            cyl_x(y, z_rim - 0.9, cfg.pick(0.7, 0.8), x + sx * (rim_r - 0.2), x + sx * (rim_r + 1.2), cfg.seg(16))
        } else {
            cyl_x(y, z_rim - 0.9, cfg.pick(0.7, 0.8), x - rim_r - 1.2, x - rim_r + 0.2, cfg.seg(16))
        });
    }
    // bubbles on the brew
    for _ in 0..4 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let dd = rng.uniform(0.0, (rim_r - wt) * 0.4);
        let br = rng.uniform(0.55, 0.85);
        parts.push(sphere(br, cfg.seg(16)).translate(x + dd * a.cos(), y + dd * a.sin(), z_brew - br * 0.3));
    }
    let (pa, pb) = (v(x - 0.6, y + 0.8, z_brew - 0.2), v(x + rim_r + 2.6, y - 1.5, z_rim + 6.5));
    parts.push(rod(pa, pb, cfg.r_haft(0.55), cfg.seg(24)));
    parts.push(at(&bx(-0.6, 0.6, -0.5, 0.5, -1.8, 0.3), pa));
    union(&parts)
}

/// Ellipsoid manifold at c with semi-axes r.
fn ell(cfg: &Cfg, c: V3, r: V3) -> Manifold {
    at(&sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]), c)
}

/// A cat sitting upright on z, facing -Y (rotated by rot degrees): haunches, a narrow chest, a round
/// head with two pointed ears, and its tail curled round its front paws.
fn black_cat(cfg: &Cfg, x: f64, y: f64, z: f64, rot: f64, s: f64) -> Manifold {
    // haunches
    // chest
    // head
    // muzzle
    let mut p = vec![
        ell(cfg, v(0.0, 0.4 * s, 1.3 * s), v(1.35 * s, 1.6 * s, 1.35 * s)),
        ell(cfg, v(0.0, -0.4 * s, 2.6 * s), v(0.95 * s, 0.95 * s, 1.5 * s)),
        ell(cfg, v(0.0, -0.7 * s, 4.25 * s), v(0.95 * s, 0.9 * s, 0.85 * s)),
        ell(cfg, v(0.0, -1.45 * s, 4.05 * s), v(0.42 * s, 0.4 * s, 0.32 * s)),
    ];
    let er = cfg.pick(0.32 * s, 0.5);
    for sx in [-1.0, 1.0] {
        // ears
        p.push(cylinder(1.0 * s, er * 1.3, cfg.pick(er * 0.3, 0.55), cfg.seg(12)).rotate(-10.0, sx * 18.0, 0.0).translate(
            sx * 0.55 * s,
            -0.6 * s,
            4.8 * s,
        ));
        // forelegs
        p.push(cyl(sx * 0.45 * s, -1.1 * s, 0.0, 0.38 * s, 2.0 * s, cfg.seg(12)));
    }
    let tr = cfg.pick(0.34, 0.5) * s;
    let pts = vec![
        v(1.2 * s, 1.2 * s, 0.4 * s),
        v(1.5 * s, -0.3 * s, 0.4 * s),
        v(0.8 * s, -1.6 * s, 0.45 * s),
        v(-0.6 * s, -1.8 * s, 0.45 * s),
    ];
    p.extend(pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()).map(|(a, b)| rod(a, b, tr, cfg.seg(24))));
    p.extend(pts.iter().copied().map(|q| at(&sphere(tr, cfg.seg(12)), q)));
    union(&p).rotate(0.0, 0.0, rot).translate(x, y, z)
}

/// A crow perched on z = 0, facing -Y: a plump body, a head with a heavy beak, folded wings and a
/// fanned tail, on two short legs.
fn crow(cfg: &Cfg, s: f64) -> Manifold {
    // beak
    // tail
    let mut p = vec![
        ell(cfg, v(0.0, 0.3 * s, 1.6 * s), v(0.9 * s, 1.6 * s, 0.95 * s)),
        ell(cfg, v(0.0, -1.2 * s, 2.4 * s), v(0.65 * s, 0.65 * s, 0.62 * s)),
        cylinder(1.0 * s, 0.32 * s, cfg.pick(0.08, 0.3) * s, cfg.seg(12)).rotate(90.0, 0.0, 0.0).translate(
            0.0,
            -1.7 * s,
            2.3 * s,
        ),
        ell(cfg, v(0.0, 2.0 * s, 1.5 * s), v(0.75 * s, 1.1 * s, cfg.pick(0.22, 0.45) * s)),
    ];
    for sx in [-1.0, 1.0] {
        // folded wing
        p.push(ell(cfg, v(sx * 0.75 * s, 0.6 * s, 1.75 * s), v(0.3 * s, 1.5 * s, 0.6 * s)));
        // leg
        p.push(cyl(sx * 0.3 * s, -0.1 * s, -0.2 * s, cfg.pick(0.22, 0.4) * s, 1.2 * s, cfg.seg(10)));
    }
    union(&p)
}
