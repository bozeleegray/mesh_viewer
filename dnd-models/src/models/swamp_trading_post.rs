//! Swamp Trading Post (3x2). Pieces: base, post, roof.
//!
//! Detail pass (#2783): a crocodile in a bowler hat has come by punt to do business. It offers the trader a wooden leg, price
//! tag included. It is his own: he stands on the jetty on the leg he has left, leans on a crutch and holds out a coin. The rest
//! of the stock, an odd boot, stands in the bow.
use crate::geom::{V3, linspace, rot, v};
use crate::kits::folk::{Local, Mouth, face, grip, shoe, two_bone};
use crate::kits::swamp::{
    WATER, basket, coil, footing, handrail, hanging_sign, jar, lily_pad, punt, reeds, ridge_bands, round_pile, sack, water_plate,
    wattle_house, wooden_crate,
};
use crate::kits::village::{G, T, arange, bx, cone, cyl, cyl_x, cyl_y, diff, make_room, on_face, prism, rod, solid, sphere, union};
use crate::kits::village_props::{cross_brace, ladder, plank_platform, stilts_lashing};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Op, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// The punt: center, underside, length, width, turn.
const PUNT: [f64; 6] = [32.6, -4.0, WATER - 0.9, 18.0, 6.4, 90.0];
/// Axis and radius of the logs of the jetty, and where they lie in x.
const LOG_Z: f64 = WATER + 0.3;
const LOG_R: f64 = 1.3;
const LOG_X: [f64; 4] = [19.6, 22.2, 24.8, 27.4];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 304;
    let mut rng = Rng::new(seed as u64);
    // platform: x -36 .. 16, y -18 .. 22
    let (pw, pd, pcx, pcy) = (52.0, 40.0, -10.0, 2.0);
    let z_p = 10.0;
    let pr = 2.0;
    let xs_p = [-32.0, -18.0, -2.0, 12.0];
    let ys_p = [-14.0, 2.0, 18.0];
    let pile_xy = ys_p.into_iter().flat_map(|y| xs_p.into_iter().map(move |x| [x, y])).collect::<Vec<_>>();
    let joists = ys_p.map(|y| y - pcy);
    // hut walls: x -32 .. 8, y 2 .. 22
    let (w, d, hcx, hcy) = (40.0, 20.0, -12.0, 12.0);
    let hw = 38.0;
    // base: water, piles, braces, floating jetty, mooring post, punt, ladder
    let plate = water_plate(
        cfg,
        3.0,
        2.0,
        &mut rng,
        &pile_xy.iter().map(|&[x, y]| [x, y, pr]).collect::<Vec<_>>(),
        Some([31.0, 19.5, 6.5, 4.5]),
        &[],
    );
    let piles = pile_xy.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, z_p, pr, &mut rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, pr, &mut rng, "mud")).collect::<Vec<_>>();
    let mut braces = Vec::new();
    for y in [ys_p[0], ys_p[2]] {
        for (xa, xb) in xs_p[..3].iter().copied().zip(xs_p[1..].iter().copied()) {
            braces.push(cross_brace(cfg, [xa, y], [xb, y], 4.6, z_p - 2.0, pr, true));
        }
    }
    for x in [xs_p[0], xs_p[3]] {
        for (ya, yb) in ys_p[..2].iter().copied().zip(ys_p[1..].iter().copied()) {
            braces.push(cross_brace(cfg, [x, ya], [x, yb], 4.6, z_p - 2.0, pr, false));
        }
    }
    // jetty: four logs floating half-sunk, lashed to three cross poles
    let (lr, zl, jx) = (LOG_R, LOG_Z, LOG_X);
    let (jy0, jy1) = (-21.5, 13.5);
    let mut jetty = jx
        .into_iter()
        .map(|x| cyl_y(x, zl, lr, jy0 + rng.uniform(-0.6, 0.6), jy1 + rng.uniform(-0.6, 0.6), cfg.seg(20)))
        .collect::<Vec<_>>();
    let cr = 0.9;
    let zc = zl + lr + cr - 0.4;
    for y in [-19.0, -3.0, 11.0] {
        jetty.push(cyl_x(y, zc, cr, jx[0] - 1.6, jx[3] + 1.6, cfg.seg(16)));
        for x in jx {
            // lashing bands
            jetty.push(cyl_y(x, zl, lr + 0.4, y - 0.6, y + 0.6, cfg.seg(20)));
        }
    }
    // walking surface (log tops)
    let z_j = zl + lr;
    let (mx, my) = (29.6, -16.0);
    let moor =
        union(&[cone(mx, my, WATER - 0.5, 1.1, 0.95, 10.5, cfg.seg(20)), stilts_lashing(cfg, mx, my, WATER + 7.0, 0.95, 2)]);
    let boat = moored(cfg);
    let rope = rod(v(mx, my, WATER + 7.4), v(32.6, -12.6, WATER + 2.4), cfg.r_haft(0.4), cfg.seg(24));
    let lad = ladder(cfg, [19.8, -8.0, z_j - 0.6], [17.2, -8.0, z_p + 4.6], 5.0, 4, 0.65, 0.5, 2.5);
    let jprops = vec![
        wooden_crate(cfg, 23.5, 6.5, z_j - 0.3, 4.6, 4.6, 4.2),
        sack(cfg, 20.6, 9.5, z_j - 0.3, 1.7),
        jar(cfg, 26.2, 9.8, z_j - 0.3, 1.4, 3.8),
        coil(cfg, 23.0, -16.5, z_j - 0.2, 2.6, 3),
        // the deal
        sculpted(cfg, &crocodile(cfg)),
        sculpted(cfg, &boot(cfg)),
        sculpted(cfg, &trader(cfg)),
    ];
    let deco = vec![
        reeds(cfg, 31.0, 19.0, 8, &mut rng, WATER + 1.4, 2.0, [7.0, 12.0]),
        reeds(cfg, 36.0, 12.0, 5, &mut rng, 2.4, 1.0, [6.0, 9.0]),
        reeds(cfg, -36.0, -21.0, 5, &mut rng, 2.4, 1.0, [6.0, 9.0]),
        reeds(cfg, -24.0, 22.5, 4, &mut rng, 2.4, 1.0, [6.0, 9.0]),
        lily_pad(cfg, -28.0, -22.0, 2.0, &mut rng),
        lily_pad(cfg, -6.0, -22.0, 2.2, &mut rng),
        lily_pad(cfg, 8.0, -21.5, 1.8, &mut rng),
        lily_pad(cfg, 34.5, -20.0, 1.8, &mut rng),
        lily_pad(cfg, -10.0, 9.0, 2.4, &mut rng),
    ];
    let (hx, hy) = (1.5 * G - 0.05, G - 0.05);
    let base = &union(&[vec![plate], piles, feet, braces, jetty, vec![moor, boat, rope, lad], jprops, deco].concat())
        ^ &bx(-hx, hx, -hy, hy, -1.0, 120.0);
    // post: platform, hut with serving hatch and counter, deck props, rails, sign post
    let (plat, z_top) = plank_platform(cfg, pw, pd, z_p, &mut rng, &joists, &pile_xy, 3.0, pcx, pcy);
    // serving hatch (hut-local u)
    let (hu, hwid, hz0, hz1) = (-8.0, 18.0, 9.0, 22.0);
    let walls = wattle_house(
        cfg,
        w,
        d,
        hw,
        &mut rng,
        [12.0, 14.0, 31.0],
        &[("left", 0.0, 15.0, 7.0, 8.0), ("right", 0.0, 15.0, 7.0, 8.0), ("back", -10.0, 15.0, 8.0, 8.0)],
        None,
        1.9,
        true,
    );
    let walls = diff(&walls, &[on_face(&bx(hu - hwid / 2.0, hu + hwid / 2.0, -3.0, T + 3.0, hz0, hz1), "front", w, d)]);
    // counter top (hut-local)
    let zc_top = hz0 + 0.8;
    let mut ct = Vec::new();
    // outside counter: plank top over a sloped front (underside steeper than 45 degrees)
    ct.push(prism(&[[0.4, 3.2], [-5.4, 9.0], [-5.4, zc_top], [0.4, zc_top]], hu - hwid / 2.0 - 1.5, hu + hwid / 2.0 + 1.5));
    ct.push(prism(
        &[[-6.0, zc_top - 0.01], [T + 0.2, zc_top - 0.01], [T + 0.2, zc_top + 0.9], [-6.0, zc_top + 0.9]],
        hu - hwid / 2.0 - 2.0,
        hu + hwid / 2.0 + 2.0,
    ));
    // inside shelf under the hatch
    ct.push(prism(
        &[[T - 0.2, 5.4], [T + 3.4, 9.2], [T + 3.4, zc_top + 0.9], [T - 0.2, zc_top + 0.9]],
        hu - hwid / 2.0,
        hu + hwid / 2.0,
    ));
    // jambs and a lintel log round the hatch
    for s in [-1.0, 1.0] {
        ct.push(cyl(hu + s * (hwid / 2.0 + 1.0), -0.5, zc_top, 1.1, hz1 - zc_top + 1.5, cfg.seg(20)));
    }
    ct.push(cyl_x(-0.6, hz1 + 1.1, 1.2, hu - hwid / 2.0 - 2.5, hu + hwid / 2.0 + 2.5, cfg.seg(20)));
    // reed shutter hinged at the lintel, propped open at 45 degrees on two poles
    let st = cfg.pick(1.2, 1.4);
    let k = st / 2.0_f64.sqrt();
    let (a0, b0) = (-0.9, hz1 + 2.2);
    let (a1, b1) = (a0 - 7.0, b0 + 7.0);
    let mut shut = prism(&[[a0, b0], [a1, b1], [a1 - k, b1 - k], [a0 - k, b0 - k]], hu - hwid / 2.0 - 0.5, hu + hwid / 2.0 + 0.5);
    // reed bundles: grooves across the outer face
    if !cfg.fdm {
        shut = diff(
            &shut,
            &arange(hu - hwid / 2.0 + 1.5, hu + hwid / 2.0, 1.8)
                .into_iter()
                .map(|u| {
                    prism(
                        &[[a0 + 1.0, b0 + 1.0], [a1 + 1.0, b1 + 1.0], [a1 - 0.3, b1 - 0.3], [a0 - 0.3, b0 - 0.3]],
                        u - 0.17,
                        u + 0.17,
                    )
                })
                .collect::<Vec<_>>(),
        );
    }
    ct.push(shut);
    for s in [-1.0, 1.0] {
        let u = hu + s * (hwid / 2.0 - 1.5);
        ct.push(rod(v(u, -5.0, zc_top + 0.8), v(u, a1 + 1.6, b1 - 2.4), cfg.r_haft(0.55), cfg.seg(24)));
    }
    let hut = union(&[walls, on_face(&union(&ct), "front", w, d)]);
    // goods on the counter (hut-local: counter runs u -19 .. 3, outer half y -6 .. 0)
    let zg = zc_top + 0.9;
    let yc = -d / 2.0 - 2.6;
    let goods = vec![
        jar(cfg, hu - 7.5, yc, zg - 0.1, 1.3, 3.6),
        jar(cfg, hu - 5.0, yc + 0.6, zg - 0.1, 1.1, 3.0),
        sack(cfg, hu - 1.8, yc, zg - 0.1, 1.5),
        pelts(cfg, hu + 2.6, yc + 0.4, zg - 0.1, 3, &mut rng),
        scales(cfg, hu + 7.4, yc, zg - 0.1),
        basket(cfg, hu - 7.0, -d / 2.0 + 3.6, zg - 0.1, 1.6, 2.0, 2.4, 3, Some(&mut rng)),
    ];
    // interior: two shelves of jars on the back wall, crates and sacks
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let mut inner = Vec::new();
    for zs in [13.0, 21.0] {
        inner.push(prism(&[[iy + 0.2, zs - 3.6], [iy - 3.2, zs], [iy - 3.2, zs + 1.0], [iy + 0.2, zs + 1.0]], -16.0, 2.0));
        for (kx, x) in arange(-14.5, 1.5, 3.4).into_iter().enumerate() {
            let r = if kx % 2 != 0 { 1.1 } else { 1.3 };
            inner.push(jar(cfg, x, iy - 1.6, zs + 0.9, r, 2.6 + 0.4 * (kx % 3) as f64));
        }
    }
    inner.extend([
        wooden_crate(cfg, ix - 3.0, iy - 3.0, -0.1, 5.0, 5.0, 5.0),
        wooden_crate(cfg, ix - 3.4, iy - 3.2, 4.8, 4.0, 4.0, 3.6),
        wooden_crate(cfg, ix - 3.0, iy - 8.6, -0.1, 4.6, 4.6, 4.4),
        sack(cfg, -ix + 2.4, iy - 2.4, -0.1, 1.9),
        sack(cfg, -ix + 2.4, iy - 6.4, -0.1, 1.8),
        sack(cfg, -ix + 2.3, iy - 4.4, 3.5, 1.6),
    ]);
    // FDM: seat the hut 0.15 mm into the deck; the bottom wattle rods otherwise touch the deck top along lines,
    // which leaves non-manifold edges in the mesh (#508)
    let hut = union(&[vec![hut], goods, inner].concat()).translate(hcx, hcy, z_top - cfg.pick(0.0, 0.15));
    // front deck: crates and a barrel-jar by the door, rails at the sides (FDM: the third crate sits 0.4 mm back,
    // as its 1.0 mm battens would touch the rail post at (-22, -17.1))
    let deck_props = vec![
        wooden_crate(cfg, -30.5, -12.0, z_top - 0.1, 5.0, 5.0, 4.6),
        wooden_crate(cfg, -30.0, -12.4, z_top + 4.4, 4.0, 4.0, 3.6),
        wooden_crate(cfg, -24.6, cfg.pick(-13.4, -13.0), z_top - 0.1, 4.6, 4.0, 4.0),
        sack(cfg, -31.0, -5.8, z_top - 0.1, 2.0),
        jar(cfg, 9.6, -2.6, z_top - 0.1, 1.9, 5.0),
        coil(cfg, 4.8, -1.4, z_top - 0.1, 2.6, 3),
    ];
    let (xl, xr, yf) = (pcx - pw / 2.0 + 0.9, pcx + pw / 2.0 - 0.9, pcy - pd / 2.0 + 0.9);
    let rails = vec![
        handrail(cfg, &[[xl, hcy - d / 2.0 + 0.5], [xl, yf], [-22.0, yf]], z_top, 8.0, 0.7, 0.55, 7.0, true),
        handrail(cfg, &[[xr, -11.0], [xr, yf], [7.0, yf]], z_top, 8.0, 0.7, 0.55, 7.0, true),
        handrail(cfg, &[[xr, hcy - d / 2.0 + 0.5], [xr, -5.0]], z_top, 8.0, 0.7, 0.55, 7.0, true),
    ];
    // sign post at the front-right corner with an arm over the jetty and a hanging sign
    let (sx, sy) = (xr - 0.4, yf + 2.6);
    let ztp = z_top + 30.0;
    let sp = union(&[
        cone(sx, sy, z_top - 0.2, 1.3, 1.1, 30.5, cfg.seg(20)),
        rod(v(sx, sy, ztp - 1.0), v(25.0, sy, ztp - 1.0), cfg.r_haft(0.8), cfg.seg(24)),
        rod(v(sx, sy, ztp - 8.0), v(sx + 5.4, sy, ztp - 1.0), cfg.r_haft(0.6), cfg.seg(24)),
        sphere(1.4, cfg.seg(20)).translate(sx, sy, ztp),
        cone(sx, sy, z_top - 0.1, 2.2, 1.4, 1.2, cfg.seg(20)),
    ]);
    let chains = [18.0, 23.0]
        .into_iter()
        .map(|x| rod(v(x, sy, ztp - 1.0), v(x, sy, ztp - 5.6), cfg.r_haft(0.35), cfg.seg(24)))
        .collect::<Vec<_>>();
    let sign = hanging_sign(cfg, 16.6, 24.4, sy, ztp - 12.6, ztp - 5.2);
    let post = union(&[vec![plat, hut, sp, sign], chains, rails, deck_props].concat());
    // roof
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, info) = gable_roof(cfg, w, d, hw, &mut rng_r, 50.0, "thatch", 3.0, 2.2, 2.4, "plank", None, None, 3.0, None);
    let roof = union(&[roof, ridge_bands(cfg, info.ridge_top, &[-17.0, -8.5, 0.0, 8.5, 17.0], 3.4)]).translate(hcx, hcy, z_top);
    let mut pieces = vec![("base", base), ("post", post), ("roof", roof)];
    make_room(&mut pieces, "post", "roof", 60.0, 80.0);
    make_room(&mut pieces, "base", "post", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Bale of n folded hides stacked at z, each a rounded slab offset a little from the one below, tied
/// with a cord band.
fn pelts(cfg: &Cfg, x: f64, y: f64, z: f64, n: i64, rng: &mut Rng) -> Manifold {
    let mut parts = Vec::new();
    let mut zz = z;
    for _ in 0..n {
        let (dx, dy) = (rng.uniform(-0.4, 0.4), rng.uniform(-0.4, 0.4));
        parts.push(
            &sphere(1.0, cfg.seg(24)).scale(3.0, 2.2, 0.8).translate(x + dx, y + dy, zz + 0.6)
                ^ &bx(x - 5.0, x + 5.0, y - 5.0, y + 5.0, zz, zz + 1.4),
        );
        zz += 1.1;
    }
    parts.push(
        &bx(x - 0.45, x + 0.45, y - 2.5, y + 2.5, z, zz + 0.3)
            ^ &sphere(1.0, cfg.seg(24)).scale(3.4, 2.6, zz - z + 1.0).translate(x, y, z + 0.2),
    );
    union(&parts)
}

/// Pair of trading scales on the counter: post, beam and two hanging pans.
fn scales(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let pr = cfg.r_haft(0.45);
    let h = 5.2;
    let mut parts = vec![
        cyl(x, y, z - 0.1, 1.2, 0.7, cfg.seg(20)),
        cyl(x, y, z, pr, h, cfg.seg(12)),
        rod(v(x - 2.6, y, z + h - 0.3), v(x + 2.6, y, z + h - 0.3), pr, cfg.seg(24)),
    ];
    for s in [-1.0, 1.0] {
        let px = x + s * 2.6;
        parts.push(rod(v(px, y, z + h - 0.3), v(px, y, z + 1.6), cfg.r_haft(0.35), cfg.seg(24)));
        parts.push(cone(px, y, z + 0.9, 1.25, 1.45, cfg.fdm_min(0.7, 1.0), cfg.seg(20)));
    }
    union(&parts)
}

// ---------------------------------------------------------------- the deal

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

fn moored(cfg: &Cfg) -> Manifold {
    let [x, y, z, l, w, turn] = PUNT;
    punt(cfg, x, y, z, l, w, turn)
}

/// The crocodile's frame, on the floor of the punt before its thwart. It faces the jetty; its left side is toward the front of
/// the tile, its tail lies over the thwart and the stern.
fn seller_place() -> Local {
    Local::new(v(32.4, -7.0, PUNT[2] + 0.9), rot(0.0, 0.0, -90.0), 1.0)
}

/// The trader's frame, a little below the top of the logs. He faces the punt; his right side is toward the front of the tile.
fn trader_place() -> Local {
    Local::new(v(22.8, -7.0, LOG_Z + LOG_R - 0.25), rot(0.0, 0.0, 90.0), 1.0)
}

/// Closed ring round the z axis at height z.
fn ring(rx: f64, ry: f64, z: f64) -> Vec<[f64; 3]> {
    linspace(0.0, 360.0, 25).map(|a| a.to_radians().sin_cos()).map(|(s, c)| [rx * s, ry * c, z]).collect()
}

/// Limb from a shoulder toward the wrist, bent toward `pole`: lengths and radii of its two parts.
fn arm(o: &mut Vec<Op>, shoulder: V3, wrist: V3, pole: V3, l: [f64; 2], r: [f64; 3]) {
    let (elbow, wrist) = two_bone(shoulder, wrist, l[0], l[1], pole);
    o.push(add(Cone(shoulder, elbow, r[0], r[1]), 0.2));
    o.push(add(Cone(elbow, wrist, r[1], r[2]), 0.1));
}

/// The crocodile with the wooden leg, one body, 14.6 high; it faces -Y in its frame.
fn crocodile(cfg: &Cfg) -> Vec<Op> {
    let k = seller_place();
    let mut o = vec![
        add(k.ell([0.0, 0.0, 5.0], [2.3, 2.0, 3.0]), 0.0),
        add(k.ell([0.0, 0.1, 8.0], [1.9, 1.6, 2.0]), 0.6),
        add(k.cone([0.0, 0.2, 9.0], [0.0, 0.0, 11.0], 1.4, 1.2), 0.4),
        // tail, over the thwart to the stern
        add(k.tube(&[[-0.4, 1.0, 3.4], [-3.5, 0.9, 2.95], [-7.0, 0.2, 2.5], [-10.5, 0.0, 2.35], [-13.2, 0.3, 3.0]], &[1.7, 1.4, 1.05, 0.75, cfg.pick(0.35, 0.5)]), 0.5),
    ];
    let toe = cfg.pick(0.3, 0.5);
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([1.3 * s, 0.1, 3.5], [1.45 * s, 0.1, 0.8], 1.15, 0.75), 0.3));
        o.push(add(k.ell([1.4 * s, -0.4, 0.45], [0.75, 1.2, 0.5]), 0.2));
        for d in [-0.5, 0.0, 0.5] {
            o.push(add(k.cone([1.4 * s + 0.8 * d, -1.1, 0.4], [1.4 * s + d, -1.85, 0.35], 0.36, toe), 0.08));
        }
    }
    // two rows of scutes down the back and one along the tail
    let (big, small) = (cfg.pick(0.45, 0.6), cfg.pick(0.3, 0.5));
    for (y, z) in [(1.65, 9.4), (1.75, 8.0), (1.9, 6.5), (2.05, 5.0)] {
        for s in [-1.0, 1.0] {
            o.push(add(k.cone([0.65 * s, y - 0.35, z], [0.75 * s, y + 0.2, z + 0.25], big, small), 0.08));
        }
    }
    for (x, y, z) in [(-2.4, 0.95, 4.4), (-4.4, 0.75, 4.1), (-6.3, 0.35, 3.65), (-8.1, 0.12, 3.25), (-9.8, 0.0, 3.0), (-11.3, 0.05, 3.0)] {
        o.push(add(k.cone([x, y, z - 0.35], [x - 0.3, y, z + 0.2], big, small), 0.08));
    }
    // plates of the belly
    if !cfg.fdm {
        for (z, y, w) in [(3.4, -1.7, 1.2), (4.3, -1.94, 1.5), (5.2, -2.0, 1.55), (6.1, -1.86, 1.4)] {
            o.push(sub(k.tube(&[[-w, y + 0.55, z + 0.1], [0.0, y, z], [w, y + 0.55, z + 0.1]], &[0.12]), 0.04));
        }
    }
    // a tie for the occasion
    o.push(add(k.sphere([0.0, -1.5, 8.9], cfg.pick(0.4, 0.55)), 0.05));
    o.push(add(k.cone([0.0, -1.6, 8.7], [0.0, -1.8, 6.5], cfg.pick(0.3, 0.5), 0.52), 0.05));

    // head: the long jaws, a grin full of teeth
    o.push(add(k.ell([0.0, 0.0, 11.5], [1.5, 1.7, 1.25]), 0.3));
    o.push(add(k.cone([0.0, -0.8, 11.6], [0.0, -4.6, 11.45], 1.05, 0.75), 0.3));
    o.push(add(k.cone([0.0, -0.8, 10.9], [0.0, -4.3, 10.95], 0.9, 0.55), 0.1));
    o.push(add(k.ell([0.0, -4.85, 12.0], [0.55, 0.45, 0.4]), 0.15)); // nostrils
    let lip = |y: f64| (1.05 - 0.3 * (-y - 0.8) / 3.8).powi(2);
    for s in [-1.0, 1.0] {
        let line = [-1.0, -2.2, -3.4, -4.6].map(|y: f64| [s * ((lip(y) - 0.2).sqrt() + 0.05), y, 11.12]);
        o.push(sub(k.tube(&[[1.3 * s, -0.5, 11.45], line[0], line[1], line[2], line[3]], &[cfg.pick(0.14, 0.2)]), 0.04));
        for y in cfg.choose(vec![-1.3, -2.0, -2.7, -3.4, -4.1, -4.7], vec![-1.6, -2.9, -4.2]) {
            let x = s * (lip(y) - 0.16).sqrt();
            o.push(add(k.cone([x, y, 11.3], [x, y, 10.95], cfg.pick(0.25, 0.42), cfg.pick(0.16, 0.4)), 0.03));
        }
        o.push(add(k.sphere([0.75 * s, -0.75, 12.45], cfg.pick(0.55, 0.6)), 0.12));
        if !cfg.fdm {
            o.push(sub(k.tube(&[[0.85 * s, -1.28, 12.25], [0.85 * s, -1.28, 12.7]], &[0.13]), 0.02)); // slit pupils
            o.push(sub(k.sphere([0.25 * s, -5.2, 12.2], 0.13), 0.03));
        }
    }
    // bowler hat, pushed back off the eyes
    let h = Local::new(k.p(0.0, 1.2, 12.55), k.r * rot(-14.0, 0.0, 0.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.75, 1.75, cfg.pick(0.38, 0.55)]), 0.05));
    o.push(add(h.ell([0.0, 0.0, 0.4], [1.25, 1.25, 1.5]), 0.08));
    if !cfg.fdm {
        o.push(add(h.tube(&ring(1.23, 1.23, 0.5), &[0.17]), 0.03));
    }

    // the wooden leg, its cup up, the straps still on it
    let (tip, cup) = ([0.0, -3.4, 3.4], [0.0, -3.9, 9.0]);
    let on = |t: f64| std::array::from_fn::<f64, 3, _>(|i| tip[i] + (cup[i] - tip[i]) * t);
    let rh = cfg.r_haft(0.48);
    o.push(add(k.cone(tip, on(0.65), rh, rh), 0.05));
    o.push(add(k.cone(tip, on(0.07), rh + 0.17, rh + 0.17), 0.05)); // ferrule
    o.push(add(k.disc(on(0.6), cup, 0.62, 1.2, 0.12), 0.1));
    if !cfg.fdm {
        o.push(sub(k.cone(on(0.97), on(1.2), 0.62, 0.95), 0.05));
        let c = on(0.9);
        o.push(add(k.tube(&ring(1.13, 1.13, 0.0).into_iter().map(|q| [q[0], q[1] + c[1], c[2]]).collect::<Vec<_>>(), &[0.17]), 0.03));
    }
    // price tag, toward the front of the tile
    o.push(add(k.cuboid([1.05, -3.85, 7.95], [cfg.pick(0.3, 0.45), 0.55, 0.72], 0.08), 0.03));
    if !cfg.fdm {
        for z in [7.75, 8.1] {
            o.push(sub(k.tube(&[[1.38, -4.15, z], [1.38, -3.55, z]], &[0.1]), 0.02));
        }
    }
    // left hand round the shaft, right hand behind the cup
    let (c, axis, out) = (k.at(V3(on(0.43))), (k.at(V3(cup)) - k.at(V3(tip))).unit(), k.dir(1.0, 0.25, 0.0));
    o.extend(grip(cfg, c, axis, out, rh - 0.05, 0.8, 1.0));
    arm(&mut o, k.p(1.6, -0.3, 8.4), c + out * 0.8 + k.dir(0.0, 1.0, 0.0) * 0.4, k.dir(1.0, 0.4, -0.8), [2.2, 2.1], [0.85, 0.65, 0.5]);
    let palm = k.p(-1.35, -3.45, 8.0);
    arm(&mut o, k.p(-1.6, -0.3, 8.4), palm, k.dir(-1.0, 0.3, -0.8), [2.2, 2.1], [0.85, 0.65, 0.5]);
    o.push(add(Sphere(palm, 0.62), 0.15));
    for z in cfg.choose(vec![7.6, 8.05, 8.5], vec![7.5, 8.4]) {
        o.push(add(k.tube(&[[-1.35, -3.6, z], [-1.05, -4.5, z + 0.1], [-0.4, -4.8, z + 0.1]], &[cfg.pick(0.32, 0.5), cfg.pick(0.27, 0.5)]), 0.04));
    }
    o
}

/// The rest of the stock: an odd boot in the bow, in the crocodile's frame.
fn boot(cfg: &Cfg) -> Vec<Op> {
    let (k, ankle) = (seller_place(), [3.9, 0.7, 2.0]);
    let mut o = shoe(k.at(V3(ankle)), k.dir(0.0, -1.0, 0.0), 0.62);
    o.push(add(k.disc([ankle[0], ankle[1], ankle[2] - 0.2], [ankle[0], ankle[1] + 0.1, 4.7], 0.72, 0.95, 0.1), 0.12));
    if !cfg.fdm {
        o.push(sub(k.cone([ankle[0], ankle[1] + 0.1, 4.6], [ankle[0], ankle[1] + 0.1, 5.5], 0.6, 0.6), 0.04));
    }
    o
}

/// The trader, a gnome 15.5 high with his cap, on his left leg and a crutch; he faces -Y in his frame.
fn trader(cfg: &Cfg) -> Vec<Op> {
    let k = trader_place();
    let mut o = vec![
        add(k.disc([0.0, 0.1, 3.9], [0.0, 0.0, 6.4], 1.95, 1.5, 0.25), 0.0),
        add(k.ell([0.0, 0.0, 6.8], [1.75, 1.45, 1.8]), 0.4),
        add(k.cone([0.0, 0.0, 8.0], [0.0, -0.2, 9.4], 0.95, 0.85), 0.2),
        add(k.tube(&ring(1.8, 1.75, 5.1), &[cfg.pick(0.3, 0.5)]), 0.05), // belt
        // the leg he has
        add(k.cone([0.8, 0.0, 4.2], [0.55, 0.0, 0.8], 0.95, 0.68), 0.2),
        // the other trouser leg, knotted
        add(k.cone([-0.9, 0.0, 4.2], [-1.15, -0.5, 2.4], 0.95, 0.7), 0.2),
        add(k.sphere([-1.2, -0.6, 1.65], cfg.pick(0.42, 0.55)), 0.05),
        add(k.cone([-1.2, -0.6, 1.6], [-1.25, -0.75, 0.95], cfg.pick(0.3, 0.5), 0.52), 0.05),
    ];
    o.extend(shoe(k.p(0.55, 0.0, 0.75), k.dir(0.0, -1.0, 0.0), 0.62));
    if !cfg.fdm {
        o.push(sub(k.tube(&[[0.0, -1.75, 4.4], [0.0, -1.5, 6.0], [0.0, -1.5, 7.6]], &[0.12]), 0.04)); // front of the coat
        o.push(add(k.cuboid([0.0, -2.0, 5.1], [0.42, 0.2, 0.4], 0.08), 0.03)); // buckle
    }

    // crutch under his right arm
    let (foot, top) = (k.p(-2.5, 0.3, -0.3), k.p(-2.0, 0.1, 6.3));
    let rh = cfg.r_haft(0.42);
    o.push(add(Cone(foot, top, rh, rh), 0.05));
    o.push(add(k.tube(&[[-2.0, -1.0, 6.5], [-2.0, 0.1, 6.3], [-2.0, 1.2, 6.5]], &[cfg.pick(0.45, 0.55)]), 0.08));
    let (c, axis, out) = (foot.lerp(top, 0.68), (top - foot).unit(), k.dir(-1.0, -0.2, 0.0));
    o.extend(grip(cfg, c, axis, out, rh - 0.05, 0.8, 1.0));
    arm(&mut o, k.p(-1.35, 0.1, 7.7), c + out * 0.65 + k.dir(0.0, 0.2, 1.0) * 0.3, k.dir(-1.0, 0.8, 0.0), [2.1, 2.0], [0.85, 0.75, 0.5]);

    // left hand with the coin
    let palm = k.p(1.7, -2.4, 6.8);
    arm(&mut o, k.p(1.35, 0.1, 7.7), palm, k.dir(1.0, 0.4, -1.0), [2.0, 1.9], [0.85, 0.75, 0.5]);
    o.push(add(Sphere(palm, 0.6), 0.15));
    let half = cfg.pick(0.3, 0.5);
    o.push(add(k.disc([1.7 - half, -2.75, 7.85], [1.7 + half, -2.75, 7.85], 0.85, 0.85, 0.08), 0.03));
    for s in [-1.0, 1.0] {
        // finger and thumb on its two faces
        let x = s * (half + 0.12);
        o.push(add(k.cone([1.7 + 0.7 * x, -2.45, 6.9], [1.7 + x, -2.65, 7.75], cfg.pick(0.32, 0.5), cfg.pick(0.27, 0.5)), 0.06));
    }

    // head: he knows that leg
    let f = Local::new(k.p(0.0, -0.2, 10.1), k.r, 0.8);
    o.extend(face(cfg, &f, Mouth::Grit, (0.0, 0.0), (0.4, 0.4), 0.0));
    o.push(add(f.sphere([0.0, -2.5, -0.5], 0.52), 0.15)); // gnome's nose
    o.push(add(f.ell([0.0, -1.45, -3.0], [1.25, 0.8, 1.3]), 0.25)); // beard
    for s in [-1.0, 1.0] {
        o.push(add(f.tube(&[[1.7 * s, -0.6, -0.7], [1.45 * s, -1.0, -1.7], [0.8 * s, -1.4, -2.6]], &[cfg.pick(0.36, 0.5), 0.5]), 0.12));
        if !cfg.fdm {
            // brows, pushed together
            o.push(add(f.tube(&[[0.2 * s, -2.05, 0.5], [0.7 * s, -2.0, 0.72], [1.25 * s, -1.65, 0.75]], &[0.14, 0.17, 0.12]), 0.05));
            o.push(sub(f.tube(&[[0.35 * s, -2.2, -2.3], [0.42 * s, -2.28, -3.0], [0.2 * s, -2.05, -3.9]], &[0.13]), 0.06));
        }
    }
    // cap
    o.push(add(k.ell([0.0, 0.0, 11.35], [1.95, 1.95, cfg.pick(0.42, 0.55)]), 0.1));
    o.push(add(k.tube(&[[0.0, 0.0, 11.4], [0.0, 0.2, 12.9], [0.0, 0.8, 14.1], [0.0, 1.6, 14.7]], &[1.65, 1.25, 0.8, 0.5]), 0.15));
    o.push(add(k.sphere([0.0, 1.8, 14.75], 0.65), 0.05));
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn whole(m: &Manifold) -> bool {
        m.decompose().iter().filter(|b| b.volume() > 0.01).count() == 1
    }

    /// Crocodile, trader and boot are one body each. It stands in the punt, he on the logs of the jetty, and they do not touch; both
    /// keep within the tile, off the platform and its ladder and below the sign.
    #[test]
    fn a_deal_on_the_jetty() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let (croc, man) = (sculpted(cfg, &crocodile(cfg)), sculpted(cfg, &trader(cfg)));
            let shod = sculpted(cfg, &boot(cfg));
            let logs = union(&LOG_X.map(|x| cyl_y(x, LOG_Z, LOG_R, -21.0, 13.0, 20)));
            for (name, m) in [("crocodile", &croc), ("trader", &man), ("boot", &shod)] {
                assert!(whole(m), "{name}, fdm {fdm}");
            }
            assert!((&croc ^ &moored(cfg)).volume() > 2.0, "punt, fdm {fdm}");
            assert!((&shod ^ &moored(cfg)).volume() > 0.3 && bounds(&shod)[2] > PUNT[2], "boot, fdm {fdm}");
            // foot and crutch
            let stand = &man ^ &logs;
            assert!(stand.volume() > 0.2, "logs {}, fdm {fdm}", stand.volume());
            assert!(bounds(&stand)[1] < -9.0 && bounds(&stand)[4] > -7.0, "foot or crutch in the air, fdm {fdm}");
            assert!((&croc ^ &man).volume() < 1e-6, "they touch, fdm {fdm}");
            assert!((&croc ^ &logs).volume() < 1e-6, "crocodile on the jetty, fdm {fdm}");

            let e = bounds(&croc);
            assert!(e[3] < 1.5 * G - 0.05 && e[2] > PUNT[2] && e[5] < 20.0, "crocodile {e:?}, fdm {fdm}");
            let e = bounds(&man);
            assert!(e[0] > 20.0 && e[1] > -13.0 && e[5] < 21.0, "trader {e:?}, fdm {fdm}");
            let lad = ladder(cfg, [19.8, -8.0, LOG_Z + LOG_R - 0.6], [17.2, -8.0, 14.6], 5.0, 4, 0.65, 0.5, 2.5);
            assert!((&man ^ &lad).volume() < 1e-6, "ladder, fdm {fdm}");
        }
    }
}
