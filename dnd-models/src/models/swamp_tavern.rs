//! Leaning Tavern (3x2): a ramshackle wattle tavern on twelve braced log piles, its walls leaning over
//! towards the back-left and its patched reed-thatch roof slumped further to the left. The plank
//! platform (separate print) carries the tavern and a front veranda: two lantern posts with hanging
//! lanterns, a signpost with a hanging tavern sign, a barrel table with tankards and stools, a crate, a
//! barrel, sacks and side handrails. Inside: a plank bar counter along the right end with tankards and
//! bottles on it, two barrels and a shelf cabinet of bottles and jars behind it, three tables with
//! tankards and log stools, and a beam under the eaves (leaning with the walls) hung with two lanterns
//! over the tables. The roof lifts off; plank and hide patches lie on both slopes. A pole ladder
//! climbs from the water and a punt is moored at the front. Detail pass: firewood stacked under the
//! right front window, a string of drying fish from the left lantern post, two wicker crab pots in the
//! water by the punt and a frog on a lily pad. Pieces: base, tavern, roof.
use crate::geom::{M3, V3, linspace, v};
use crate::kits::swamp::{
    WATER, barrel, bottle, cabinet, crate_box, dock_punt, footing, handrail, jar, lily_pad, reeds, ridge_bands, round_pile, sack,
    shelf_load, table, water_plate, wattle_house,
};
use crate::kits::village::{
    G, T, arange, at, bx, cone, cyl, cyl_x, cyl_y, diff, hull, make_room, minmax, place, rod, sign, sphere, union,
};
use crate::kits::village_props::{cross_brace, ladder, plank_platform, stilts_lashing};
use crate::kits::village_walls::{gable_roof, slope_xf};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// shear per mm of height: walls drift -X (left) and +Y (back)
const LEAN_X: f64 = -0.06;
/// shear per mm of height: walls drift -X (left) and +Y (back)
const LEAN_Y: f64 = 0.03;
/// extra roll of the roof towards -X, degrees
const SLUMP: f64 = -2.5;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 311;
    let mut rng = Rng::new(seed as u64);
    let (pw, pd, pcy) = (70.0, 45.0, 0.5);
    let z_p = 13.0;
    let pr = 2.1;
    let xs_p = [-29.5, -9.8, 9.8, 29.5];
    let ys_p = [-17.5, 1.0, 18.0];
    let pile_xy = ys_p.into_iter().flat_map(|y| xs_p.into_iter().map(move |x| [x, y])).collect::<Vec<_>>();
    let joists = ys_p.map(|y| y - pcy);
    let (w, d, hw) = (54.0, 26.0, 40.0);
    // tavern x -30 .. 24 and y -6 .. 20 at the floor (roof inside the footprint)
    let (hcx, hcy) = (-3.0, 7.0);
    // base
    let plate = water_plate(
        cfg,
        3.0,
        2.0,
        &mut rng,
        &pile_xy.iter().copied().map(|[x, y]| [x, y, pr]).collect::<Vec<_>>(),
        Some([30.0, 19.5, 8.0, 5.5]),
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
    let lad = ladder(cfg, [lad_x, y_front - 3.0, WATER - 0.5], [lad_x, y_front - 1.5, z_p + 4.6], 7.0, 5, 0.65, 0.5, 2.5);
    let boat = dock_punt(cfg, 0.5, -22.4, WATER - 0.9, 16.0, 6.2, 2.0);
    let mut deco = vec![
        reeds(cfg, 31.0, 18.0, 8, &mut rng, WATER + 1.5, 1.8, [7.0, 12.0]),
        reeds(cfg, -33.0, -19.0, 6, &mut rng, 2.4, 1.4, [6.0, 9.0]),
        reeds(cfg, -33.0, 12.0, 5, &mut rng, 2.4, 1.4, [6.0, 9.0]),
        reeds(cfg, 15.0, 22.0, 5, &mut rng, 2.4, 1.3, [6.0, 9.0]),
        lily_pad(cfg, -30.0, -23.0, 1.8, &mut rng),
        lily_pad(cfg, 19.0, -23.0, 2.0, &mut rng),
        lily_pad(cfg, -16.0, 10.0, 2.4, &mut rng),
        lily_pad(cfg, 20.0, 9.0, 2.0, &mut rng),
        lily_pad(cfg, -8.0, 22.5, 1.8, &mut rng),
    ];
    let (hx, hy) = (1.5 * G - 0.05, G - 0.05);
    // detail pass: crab pots by the punt, a frog on a lily pad
    deco.extend([
        crab_pot(cfg, 13.5, -22.6, WATER - 0.4, 2.2, 2.6),
        crab_pot(cfg, -11.5, -22.6, WATER - 0.6, 1.9, 2.3),
        frog(cfg, 19.0, -23.0, WATER + 0.25, -30.0),
    ]);
    let base = &union(&[vec![plate], piles, feet, braces, vec![lad, boat], deco].concat()) ^ &bx(-hx, hx, -hy, hy, -1.0, 120.0);
    // tavern walls (hut-local frame: floor at z = 0, centred on the tavern)
    let (plat, z_top) = plank_platform(cfg, pw, pd, z_p, &mut rng, &joists, &pile_xy, 3.0, 0.0, pcy);
    let door = [-8.0, 14.0, 31.0];
    let windows = vec![
        ("front", 13.0, 15.0, 8.0, 8.0),
        ("front", -21.0, 15.0, 7.0, 7.0),
        ("back", -12.0, 16.0, 8.0, 7.0),
        ("back", 10.0, 17.0, 7.0, 7.0),
        ("left", 0.0, 15.0, 7.0, 8.0),
        ("right", 3.0, 21.0, 7.0, 6.0),
    ];
    let walls = wattle_house(cfg, w, d, hw + 5.0, &mut rng, door, &windows, Some(hw - 4.0), 1.9, false);
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    // eaves beam with two lanterns, leaning with the walls
    let zb = hw - 6.5;
    let mut eaves = vec![walls, cyl_x(0.5, zb, cfg.r_haft(0.8), -w / 2.0 + 1.0, w / 2.0 - 1.0, cfg.seg(16))];
    for x in [-15.0, 0.5] {
        eaves.push(lantern(cfg, x, 0.5, zb - 0.6, 3.0));
    }
    let leaning = &shear(&union(&eaves)) ^ &seat(&bx(-100.0, 100.0, -100.0, 100.0, -100.0, 0.0), hw);
    // bar along the right end, stores behind it
    let mut inner = Vec::new();
    let (bx0, bx1) = (12.5, 15.0);
    inner.push(bar(cfg, bx0, bx1, -iy + 7.0, iy - 0.2, 0.0, 10.5));
    inner.extend([-1.5, 2.5, 7.0].into_iter().map(|y| mug(cfg, bx0 + 0.3, y, 10.5)));
    inner.extend([bottle(cfg, bx0 + 1.4, 0.4, 10.4, 0.85, 2.8), bottle(cfg, bx0 + 1.3, 4.8, 10.4, 0.8, 2.6)]);
    inner.extend([barrel(cfg, ix - 3.6, -iy + 3.6, -0.1, 2.6, 6.0), barrel(cfg, ix - 3.4, -iy + 9.4, -0.1, 2.4, 5.6)]);
    let (cx0, cx1) = (bx1 + 1.0, ix - 0.8);
    inner.push(cabinet(cfg, cx0, cx1, iy - 3.0, iy - 0.3, -0.1, 17.0, &[6.0, 11.5], "y1"));
    for zs in [0.0, 5.9, 11.4] {
        inner.push(shelf_load(cfg, &arange(cx0 + 1.8, cx1 - 0.8, 2.5), iy - 1.7, zs, &mut rng));
    }
    // tables with tankards and stools
    let tables = vec![[-17.0, -3.0, 7.5, 6.5], [-17.5, 6.5, 7.5, 6.5], [1.0, 5.0, 8.0, 6.5]];
    for (k, [tx, ty, tw, td]) in tables.iter().copied().enumerate() {
        inner.push(table(cfg, tx - tw / 2.0, tx + tw / 2.0, ty - td / 2.0, ty + td / 2.0, -0.1, 7.0));
        inner.extend([mug(cfg, tx - 1.6, ty - 0.8, 6.9), mug(cfg, tx + 1.8, ty + 1.0, 6.9)]);
        if k == 2 {
            inner.push(jar(cfg, tx - 0.2, ty + 1.6, 6.85, 1.1, 2.6));
        }
        for [sx, sy] in [[-1.0, 0.0], [1.0, 0.0]] {
            inner.push(stool(cfg, tx + sx * (tw / 2.0 + 2.2), ty + sy, 0.0, 1.5, 4.4));
        }
    }
    inner.push(sack(cfg, -ix + 2.6, iy - 2.6, -0.1, 1.9));
    let tavern = union(&[vec![leaning], inner].concat()).translate(hcx, hcy, z_top);
    // veranda (absolute coordinates; deck at z_top)
    let zt = z_top - 0.1;
    let yv = y_front + 0.9;
    let xr = pw / 2.0 - 0.9;
    let mut ver = vec![
        handrail(cfg, &[[xr, hcy - d / 2.0 + 0.5], [xr, yv], [24.0, yv]], z_top, 8.0, 0.7, 0.55, 7.0, true),
        handrail(cfg, &[[-xr, hcy - d / 2.0 + 0.5], [-xr, yv], [lad_x - 5.0, yv]], z_top, 8.0, 0.7, 0.55, 7.0, true),
    ];
    ver.push(lantern_post(cfg, -31.5, -17.5, zt, 24.0, 6.0));
    ver.push(lantern_post(cfg, 31.5, -17.5, zt, 24.0, -6.0));
    // signpost by the door with the tavern sign hanging from its arm
    let (spx, spy) = (4.5, -18.0);
    ver.push(cone(spx, spy, zt, cfg.r_haft(1.0), cfg.r_haft(0.9), 27.0, cfg.seg(16)));
    ver.push(rod(v(spx - 0.6, spy, zt + 26.0), v(spx + 13.5, spy, zt + 26.4), cfg.r_haft(0.75), cfg.seg(24)));
    ver.push(rod(v(spx, spy, zt + 20.0), v(spx + 5.5, spy, zt + 26.0), cfg.r_haft(0.6), cfg.seg(24)));
    ver.push(stilts_lashing(cfg, spx, spy, zt + 24.6, cfg.r_haft(1.0), 1));
    let (sx0, sx1) = (spx + 3.0, spx + 12.0);
    ver.push(hanging_sign(cfg, sx0, sx1, spy, zt + 16.0, zt + 22.5));
    for x in [sx0 + 1.0, sx1 - 1.0] {
        ver.push(rod(v(x, spy, zt + 26.6), v(x, spy, zt + 22.0), cfg.r_haft(0.4), cfg.seg(24)));
    }
    // barrel table with tankards, stools, stores
    let (btx, bty) = (-24.0, -13.0);
    ver.push(barrel(cfg, btx, bty, zt, 2.8, 7.0));
    ver.extend([mug(cfg, btx - 0.9, bty - 0.6, zt + 7.0), mug(cfg, btx + 1.1, bty + 0.7, zt + 7.0)]);
    ver.extend([stool(cfg, btx - 5.0, bty + 0.5, zt + 0.1, 1.5, 4.4), stool(cfg, btx + 4.8, bty - 1.0, zt + 0.1, 1.5, 4.4)]);
    ver.extend([
        crate_box(cfg, 27.5, -8.0, zt, 5.0, 10.0),
        barrel(cfg, 21.0, -8.0, zt, 2.4, 5.8),
        sack(cfg, -31.0, -7.5, zt, 1.9),
    ]);
    // detail pass: firewood stacked under the right front window, a string of drying fish hung from
    // the left lantern post's arm
    // outside face of the front wall at the floor
    let fyw = hcy - d / 2.0 - 0.2;
    ver.push(woodpile(cfg, 12.0, 18.0, fyw - 6.0, zt, 3, 0.95));
    for (k, xx) in [-29.0, -27.6, -26.2].into_iter().enumerate() {
        // cords
        ver.push(rod(v(xx, -17.5, zt + 23.8), v(xx, -17.5, zt + 20.6 - 0.4 * k as f64), cfg.r_haft(0.3), cfg.seg(24)));
        ver.push(fish(cfg, v(xx, -17.5, zt + 20.6 - 0.4 * k as f64), 0.9));
    }
    let tavern = union(&[vec![plat, tavern.clone()], ver].concat());
    // roof: patched gable thatch, tilted rigidly onto the slumped wall top
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (pitch, oe) = (50.0, 3.4);
    let (roof, info) = gable_roof(cfg, w, d, hw, &mut rng_r, pitch, "thatch", oe, 2.6, 2.4, "plank", None, None, 3.0, None);
    let r_top = info.ridge_top;
    let (fr, bk) = (slope_frame(d, hw, pitch, oe, -1.0), slope_frame(d, hw, pitch, oe, 1.0));
    let patches = vec![
        plank_patch(cfg, fr, 3.0, 8.5, -18.0, 7.5, 3),
        plank_patch(cfg, fr, 9.0, 7.0, 10.0, 6.0, 2),
        hide_patch(cfg, fr, 6.5, -3.0, 3.6, 2.8),
        plank_patch(cfg, bk, 4.0, 9.0, -6.0, 8.0, 3),
        hide_patch(cfg, bk, 11.0, 15.0, 3.0, 2.6),
    ];
    let roof = union(&[vec![roof.clone(), ridge_bands(cfg, r_top, &[-20.0, -8.0, 6.0, 18.0], 3.4)], patches].concat());
    let roof = seat(&roof.translate(0.0, 0.0, -hw), hw).translate(hcx, hcy, z_top);
    let mut pieces = vec![("base", base), ("tavern", tavern), ("roof", roof)];
    make_room(&mut pieces, "base", "tavern", 60.0, 80.0);
    make_room(&mut pieces, "tavern", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Shear about z = 0: (x, y, z) -> (x + LEAN_X z, y + LEAN_Y z, z).
fn shear(m: &Manifold) -> Manifold {
    place(m, M3([v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(LEAN_X, LEAN_Y, 1.0)]), v(0.0, 0.0, 0.0))
}

/// Place m, built with its seat plane at z = 0 about the origin, onto the sheared wall top of height
/// hw: local Z along the lean direction (LEAN_X, LEAN_Y, 1) with SLUMP degrees more roll about Y, moved
/// to the sheared wall-top center (as swamp_witch._seat).
fn seat(m: &Manifold, hw: f64) -> Manifold {
    let phi = LEAN_X.atan() + SLUMP.to_radians();
    let psi = (-LEAN_Y / (1.0 + LEAN_X.powi(2) + LEAN_Y.powi(2)).sqrt()).asin();
    let ry = M3([v(phi.cos(), 0.0, -phi.sin()), v(0.0, 1.0, 0.0), v(phi.sin(), 0.0, phi.cos())]);
    let rx = M3([v(1.0, 0.0, 0.0), v(0.0, psi.cos(), psi.sin()), v(0.0, -psi.sin(), psi.cos())]);
    let o = v(LEAN_X * hw, LEAN_Y * hw, hw);
    place(m, ry * rx, o)
}

/// Hanging lantern under z_top: a cord, a hook ring, a conical cap, a glass body with four bars,
/// and a base disc with a finial. About 8 mm tall below the cord.
fn lantern(cfg: &Cfg, x: f64, y: f64, z_top: f64, drop: f64) -> Manifold {
    let sg = cfg.seg(20);
    let zr = z_top - drop;
    let mut parts = vec![
        rod(v(x, y, z_top + 0.3), v(x, y, zr), cfg.r_haft(0.4), cfg.seg(24)),
        sphere(cfg.pick(0.6, 0.7), cfg.seg(16)).translate(x, y, zr),
    ];
    let zc = zr - 1.7;
    // cap
    parts.push(cone(x, y, zc, 1.8, 0.5, 1.6, sg));
    let zb = zc - 3.2;
    // glass
    parts.push(cyl(x, y, zb, 1.25, 3.25, sg));
    let br = cfg.r_haft(0.4);
    // FDM: no bars (0.5 mm proud ribs sample thin)
    for a in if cfg.fdm { Vec::new() } else { vec![45.0_f64, 135.0, 225.0, 315.0] } {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        parts.push(cyl(x + 1.2 * c, y + 1.2 * s, zb, br, 3.25, cfg.seg(12)));
    }
    // base
    parts.push(cone(x, y, zb - 0.75, 1.7, 1.6, 0.8, sg));
    // finial (cone, 45 degrees up)
    parts.push(cone(x, y, zb - 1.6, 0.4, 1.2, 0.9, cfg.seg(12)));
    union(&parts)
}

/// Post standing on z0, h tall, with an arm of length `arm` (signed, along X) at its top carrying a
/// hanging lantern, a knee brace under the arm and a lashing at the joint.
fn lantern_post(cfg: &Cfg, x: f64, y: f64, z0: f64, h: f64, arm: f64) -> Manifold {
    let pr = cfg.r_haft(0.95);
    let mut parts = vec![cone(x, y, z0 - 0.1, pr, pr * 0.9, h + 0.8, cfg.seg(16))];
    let xa = x + arm;
    parts.push(rod(v(x - 0.6 * sign(arm), y, z0 + h - 0.6), v(xa, y, z0 + h), cfg.r_haft(0.7), cfg.seg(24)));
    parts.push(rod(v(x, y, z0 + h - 5.5), v(x + arm * 0.5, y, z0 + h - 0.4), cfg.r_haft(0.6), cfg.seg(24)));
    parts.push(stilts_lashing(cfg, x, y, z0 + h - 1.6, pr, 1));
    parts.push(lantern(cfg, xa - 0.8 * sign(arm), y, z0 + h - 0.3, 1.6));
    union(&parts)
}

/// Tankard standing on z: a body and (resin) a handle.
fn mug(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let r = cfg.pick(0.8, 0.9);
    let mut parts = vec![cyl(x, y, z - 0.05, r, 1.9, cfg.seg(16))];
    if !cfg.fdm {
        parts.push(
            &bx(x + r - 0.2, x + r + 0.7, y - 0.3, y + 0.3, z + 0.3, z + 1.6)
                - &bx(x + r - 0.2, x + r + 0.2, y - 1.0, y + 1.0, z + 0.75, z + 1.15),
        );
    }
    union(&parts)
}

/// Log-round stool standing on z.
fn stool(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    cone(x, y, z - 0.1, r * 0.9, r, h + 0.1, cfg.seg(20))
}

/// Bar counter standing on z: a plank-fronted block along Y with an overhanging top board.
fn bar(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, h: f64) -> Manifold {
    let t = cfg.pick(0.9, 1.2);
    let mut body = bx(x0, x1, y0, y1, z - 0.1, z + h - t);
    // vertical plank seams on the customer (-X) face
    if !cfg.fdm {
        body = diff(
            &body,
            &arange(y0 + 2.4, y1 - 1.0, 2.4)
                .into_iter()
                .map(|y| bx(x0 - 1.0, x0 + 0.3, y - 0.17, y + 0.17, z + 0.4, z + h - t - 0.4))
                .collect::<Vec<_>>(),
        );
    }
    let top = bx(x0 - 0.8, x1 + 0.3, y0 - 0.8, y1, z + h - t, z + h);
    // kick rail
    let foot = bx(x0 - 0.5, x0 + 0.4, y0 - 0.5, y1, z - 0.1, z + 0.9);
    union(&[body, top, foot])
}

/// (O, X, Dir, N) slope frame of gable_roof's slope on side s (-1 front, +1 back).
fn slope_frame(d: f64, hw: f64, pitch: f64, oe: f64, s: f64) -> (V3, V3, V3, V3) {
    let p = pitch.to_radians();
    let tp = p.tan();
    let tv = T / p.cos();
    let ye = d / 2.0 + oe;
    let o = v(0.0, s * ye, hw + (d / 2.0 - ye) * tp + tv);
    let dir = v(0.0, -s * p.cos(), p.sin());
    let n = v(0.0, s * p.sin(), p.cos());
    (o, dir.cross(n), dir, n)
}

/// Plank patch on a thatch slope: n boards running up the slope (a), from a0 for la mm, across e0 ..
/// e0 + le, lying 0.9 mm proud of the thatch-row tips with board seams and nail heads (resin).
fn plank_patch(cfg: &Cfg, frame: (V3, V3, V3, V3), a0: f64, la: f64, e0: f64, le: f64, n: i64) -> Manifold {
    let (b0, b1) = (0.6, 1.45 + cfg.pick(0.9, 1.1));
    let p = bx(a0, a0 + la, b0, b1, e0, e0 + le);
    let mut cuts = Vec::new();
    let bw = le / n as f64;
    for k in 1..n {
        cuts.push(bx(a0 - 1.0, a0 + la + 1.0, b1 - 0.3, b1 + 1.0, e0 + k as f64 * bw - 0.17, e0 + k as f64 * bw + 0.17));
    }
    let p = diff(&p, &cuts);
    let mut adds = Vec::new();
    if !cfg.fdm {
        for k in 0..n {
            for aa in [a0 + 0.9, a0 + la - 0.9] {
                adds.push(sphere(0.35, 10).translate(aa, b1, e0 + (k as f64 + 0.5) * bw));
            }
        }
    }
    let (o, gx, dir, n_) = frame;
    slope_xf(&union(&[vec![p], adds].concat()), o, gx, dir, n_)
}

/// Oval hide patch lashed over a hole in the thatch, with (resin) stitch knots round its edge.
fn hide_patch(cfg: &Cfg, frame: (V3, V3, V3, V3), a: f64, e: f64, ra: f64, re: f64) -> Manifold {
    let th = cfg.pick(0.9, 1.2);
    let b0 = 0.9;
    let oval = cyl_y(0.0, 0.0, 1.0, b0, b0 + 0.6 + th, cfg.seg(32)).scale(ra, 1.0, re).translate(a, 0.0, e);
    let mut parts = vec![oval];
    if !cfg.fdm {
        for k in 0..10 {
            let t = 2.0 * PI * k as f64 / 10.0;
            parts.push(sphere(0.4, 10).translate(a + (ra - 0.4) * t.cos(), b0 + 0.6 + th, e + (re - 0.4) * t.sin()));
        }
    }
    let (o, gx, dir, n) = frame;
    slope_xf(&union(&parts), o, gx, dir, n)
}

/// Firewood stacked against a wall: rows of split logs lying along X on z, each row set back a
/// little, with log ends showing (staggered lengths).
fn woodpile(cfg: &Cfg, x0: f64, x1: f64, y0: f64, z: f64, rows: i64, r: f64) -> Manifold {
    let mut parts = Vec::new();
    for row in 0..rows {
        for k in 0..3 - i64::from(row > 1) {
            let yy = y0 + r * (1 + 2 * k) as f64 + 0.25 * row as f64;
            let zz = z + r + row as f64 * (2.0 * r - 0.25);
            parts.push(cyl_x(yy, zz, r, x0 + 0.3 * ((row + k) % 2) as f64, x1 - 0.3 * ((row + k + 1) % 2) as f64, cfg.seg(10)));
        }
    }
    union(&parts)
}

/// A fish hanging nose-down from c: a body, a forked tail fin and a cord.
fn fish(cfg: &Cfg, c: V3, s: f64) -> Manifold {
    let c = c;
    let body = at(&sphere(1.0, cfg.seg(16)).scale(cfg.pick(0.45, 0.6) * s, 0.8 * s, 1.9 * s), c + v(0.0, 0.0, -2.3 * s));
    let tail = [-1.0, 1.0]
        .into_iter()
        .map(|sd| rod(c + v(0.0, 0.0, -0.5 * s), c + v(0.0, sd * 0.7 * s, 0.3 * s), cfg.pick(0.25, 0.4) * s, cfg.seg(24)))
        .collect::<Vec<_>>();
    union(&[vec![body], tail].concat())
}

/// A wicker crab pot standing on z: a round cage of hoops and staves under a domed top with a funnel mouth.
fn crab_pot(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let hr = cfg.pick(0.3, 0.6);
    let mut parts = vec![cyl(x, y, z, r, 0.6, cfg.seg(32))];
    for zz in [0.9, 1.9] {
        parts.push(&cyl(x, y, z + zz, r, 0.5, cfg.seg(32)) - &cyl(x, y, z + zz - 1.0, r - 2.0 * hr, 3.0, cfg.seg(32)));
    }
    for a in
        linspace(0.0, 2.0 * PI, 9).collect::<Vec<_>>()[..linspace(0.0, 2.0 * PI, 9).collect::<Vec<_>>().len() - 1].iter().copied()
    {
        parts.push(rod(
            v(x + (r - hr) * a.cos(), y + (r - hr) * a.sin(), z),
            v(x + (r - hr) * a.cos(), y + (r - hr) * a.sin(), z + h),
            hr,
            cfg.seg(24),
        ));
    }
    parts.push(
        &sphere(1.0, cfg.seg(32)).scale(r, r, 1.1).translate(x, y, z + h) - &cyl(x, y, z + h - 2.0, r * 2.0, 2.0, cfg.seg(8)),
    );
    // funnel mouth collar
    parts.push(cyl(x, y, z + h + 0.6, 0.8, 0.8, cfg.seg(16)));
    union(&parts)
}

/// A frog squatting on z, facing -Y (rotated rot degrees): a squat body, a broad head with bulging eyes
/// and folded hind legs.
fn frog(cfg: &Cfg, x: f64, y: f64, z: f64, rot: f64) -> Manifold {
    let mut p = vec![
        sphere(1.0, cfg.seg(16)).scale(1.1, 1.3, 0.7).translate(0.0, 0.2, 0.7),
        sphere(1.0, cfg.seg(16)).scale(0.9, 0.7, 0.55).translate(0.0, -0.9, 0.95),
    ];
    for sx in [-1.0, 1.0] {
        // eyes
        p.push(sphere(cfg.pick(0.32, 0.45), cfg.seg(12)).translate(sx * 0.5, -1.1, 1.45));
        // hind legs
        p.push(sphere(1.0, cfg.seg(12)).scale(0.45, 0.9, 0.4).translate(sx * 1.0, 0.6, 0.4));
    }
    union(&p).rotate(0.0, 0.0, rot).translate(x, y, z)
}

/// Plank sign board in the XZ plane at y with a raised border and, on both faces, a carved coin and fish.
fn hanging_sign(cfg: &Cfg, x0: f64, x1: f64, y: f64, z_bot: f64, z_top: f64) -> Manifold {
    let th = cfg.pick(1.2, 1.4);
    let board = bx(x0, x1, y - th / 2.0, y + th / 2.0, z_bot, z_top);
    let pr = cfg.fdm_min(0.4, 0.6);
    let (xm, zm) = ((x0 + x1) / 2.0, (z_bot + z_top) / 2.0);
    let mut adds = Vec::new();
    for s in [-1.0, 1.0] {
        let yf = y + s * th / 2.0;
        let [y0, y1] = minmax(yf - s * 0.1, yf + s * pr);
        let rw = cfg.pick(0.8, 1.2);
        let rim = &bx(x0, x1, y0, y1, z_bot, z_top) - &bx(x0 + rw, x1 - rw, y0 - 1.0, y1 + 1.0, z_bot + rw, z_top - rw);
        let coin = cyl_y(xm - 1.9, zm, 1.3, y0, y1, cfg.seg(24));
        let fish =
            hull(&[bx(xm + 0.6, xm + 0.61, y0, y1, zm - 0.3, zm + 0.3), bx(xm + 1.8, xm + 2.6, y0, y1, zm - 0.9, zm + 0.9)]);
        let tail =
            hull(&[bx(xm + 2.5, xm + 2.6, y0, y1, zm - 0.3, zm + 0.3), bx(xm + 3.4, xm + 3.6, y0, y1, zm - 1.0, zm + 1.0)]);
        adds.extend([rim, coin, fish, tail]);
    }
    // plank seam across the board (on both faces, inside the border)
    if !cfg.fdm {
        adds = vec![diff(&union(&adds), &[bx(x0 - 1.0, x1 + 1.0, y - 3.0, y + 3.0, zm + 2.0 - 0.17, zm + 2.0 + 0.17)])];
    }
    union(&[vec![board], adds].concat())
}
