//! Swamp Trading Post (3x2). Pieces: base, post, roof.
use crate::geom::v;
use crate::kits::swamp::{
    WATER, basket, coil, footing, handrail, hanging_sign, jar, lily_pad, punt, reeds, ridge_bands, round_pile, sack, water_plate,
    wattle_house, wooden_crate,
};
use crate::kits::village::{G, T, arange, bx, cone, cyl, cyl_x, cyl_y, diff, make_room, on_face, prism, rod, sphere, union};
use crate::kits::village_props::{cross_brace, ladder, plank_platform, stilts_lashing};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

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
    let lr = 1.3;
    // log axis
    let zl = WATER + 0.3;
    let jx = [19.6, 22.2, 24.8, 27.4];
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
    let boat = punt(cfg, 32.6, -4.0, WATER - 0.9, 18.0, 6.4, 90.0);
    let rope = rod(v(mx, my, WATER + 7.4), v(32.6, -12.6, WATER + 2.4), cfg.r_haft(0.4), cfg.seg(24));
    let lad = ladder(cfg, [19.8, -8.0, z_j - 0.6], [17.2, -8.0, z_p + 4.6], 5.0, 4, 0.65, 0.5, 2.5);
    let jprops = vec![
        wooden_crate(cfg, 23.5, 6.5, z_j - 0.3, 4.6, 4.6, 4.2),
        sack(cfg, 20.6, 9.5, z_j - 0.3, 1.7),
        jar(cfg, 26.2, 9.8, z_j - 0.3, 1.4, 3.8),
        coil(cfg, 23.0, -16.5, z_j - 0.2, 2.6, 3),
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
