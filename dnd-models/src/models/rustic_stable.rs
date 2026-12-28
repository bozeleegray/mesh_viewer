//! rustic_stable
use crate::geom::{V3, linspace, v};
use crate::kits::rustic_village::hay_bale;
use crate::kits::village::{
    CLEAR, FLOOR, G, Opening, T, arange, bevel_plate, bx, cone, cyl, cyl_x, cyl_y, diff, hull, on_face, rod, sphere, union,
};
use crate::kits::village_walls::{door_leaf, floor_flags, gable_roof, planks, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 156;
    let mut rng = Rng::new(seed as u64);
    // 62.2 x 34.0 stable block
    let (w, d) = (3.0 * G - 14.0, 2.0 * G - 16.8);
    // pushed west and back: yard for the trough and hitching rail
    let (xc, yc) = (-3.5, 4.0);
    let hw = 49.0;
    let plinth = 6.0;
    // hayloft floor top and slab thickness (body coords)
    let (lz, lt) = (36.0, 2.4);
    let pad_h = 1.6;
    // body sits 0.2 mm into the pad
    let zb = pad_h - 0.2;
    let (px, py) = (3.0 * G / 2.0 - 0.9, 2.0 * G / 2.0 - 0.8);
    // yard pad
    let pad = bevel_plate(-px, px, -py, py, pad_h, 0.6);
    let mut peb = Vec::new();
    for _ in 0..40 {
        let (px_, py_) = (rng.uniform(-px + 2.5, px - 2.5), rng.uniform(-py + 2.5, py - 2.5));
        if (px_ - xc).abs() < w / 2.0 + 1.0 && (py_ - yc).abs() < d / 2.0 + 1.0 {
            continue;
        }
        let r = rng.uniform(0.7, 1.3);
        peb.push(
            sphere(1.0, cfg.seg(16))
                .scale(r * rng.uniform(1.0, 1.6), r, r * 0.55)
                .rotate(0.0, 0.0, rng.uniform(0.0, 180.0))
                .translate(px_, py_, pad_h - 0.15),
        );
    }
    let mut marks = Vec::new();
    // hoof prints in the mud in front of the stalls
    if !cfg.fdm {
        for _ in 0..7 {
            let (hx, hy) = (rng.uniform(-26.0, 16.0), rng.uniform(-py + 3.0, -14.5));
            let a = rng.uniform(0.0, 360.0);
            let hoof = diff(
                &cyl(0.0, 0.0, pad_h - 0.3, 1.3, 1.0, 24),
                &[cyl(0.0, 0.0, pad_h - 0.5, 0.6, 2.0, 16), bx(-0.3, 0.3, 0.0, 2.0, pad_h - 1.0, pad_h + 1.0)],
            );
            marks.push(hoof.rotate(0.0, 0.0, a).translate(hx, hy, 0.0));
        }
    }
    let pad = diff(&union(&[vec![pad.clone()], peb].concat()), &marks);
    // stable block (body coords)
    // stall width
    let sw = (w - 2.0 * T) / 3.0;
    // stall door centres (front face: u = x)
    let us = vec![-sw, 0.0, sw];
    let (dw, dh) = (10.0, 31.0);
    let door = |u: f64| Opening { kind: "door", u, z0: FLOOR, w: dw, h: dh, leaf: "", ..Default::default() };
    let loft_door = Opening { kind: "door", u: 0.0, z0: lz + 0.5, w: 11.0, h: 9.0, leaf: "both", ..Default::default() };
    let vent = |u: f64| Opening { kind: "window", u, z0: 17.0, w: 6.0, h: 6.0, shutters: false, ..Default::default() };
    let faces = vec![
        ("front", [us.iter().copied().map(|u| door(u)).collect::<Vec<_>>(), vec![loft_door]].concat()),
        ("back", us.iter().copied().map(|u| vent(u)).collect::<Vec<_>>()),
        ("left", vec![Opening { kind: "window", u: 0.0, z0: 15.0, w: 7.0, h: 8.0, ..Default::default() }]),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 15.0, w: 7.0, h: 8.0, ..Default::default() }]),
    ];
    let body = walls(cfg, w, d, hw, &faces, "plank", &mut rng, plinth, 0.0, 2.4, 2.0);
    // cobbled stall floors
    let body = &body - &floor_flags(w, d, FLOOR, &mut rng, 2.4, 3.4);
    // split doors: left shut, middle and right with the upper leaf swung open
    let doors = vec![
        split_door_shut(cfg, us[0], dw, dh, None),
        split_door_shut(cfg, us[1], dw, dh, Some("left")),
        split_door_shut(cfg, us[2], dw, dh, Some("right")),
    ];
    let body = &body + &on_face(&union(&doors), "front", w, d);
    // lucky horseshoes over the outer stall doors
    let body = &body
        + &on_face(
            &union(&[horseshoe(cfg, us[0], FLOOR + dh + 5.0, 0.0), horseshoe(cfg, us[2], FLOOR + dh + 5.0, 0.0)]),
            "front",
            w,
            d,
        );
    // hay heaped on the hayloft door sill, with wisps hanging over the edge
    let zs = lz + 0.5;
    let hay = &lump(cfg, 0.0, T * 0.45, zs - 0.6, 5.3, 2.8, 3.0, 40) ^ &bx(-5.45, 5.45, -2.6, T - 0.05, zs - 0.05, zs + 6.0);
    let mut rng_h = Rng::new((seed + 5) as u64);
    let mut tufts = Vec::new();
    // lumpy top: small flattened tufts, a few pushed out over the sill
    for _ in 0..9 {
        let (tx, ty) = (rng_h.uniform(-4.2, 4.2), rng_h.uniform(-1.6, 1.4));
        let tz = zs + 2.0 * (1.0 - (tx / 5.3).powi(2)).max(0.0).sqrt() - 0.4;
        tufts.push(lump(cfg, tx, ty, tz, rng_h.uniform(1.0, 1.6), rng_h.uniform(0.9, 1.3), 0.8, 20));
    }
    // short straws drooping over the sill edge
    let mut wisps = Vec::new();
    for x in linspace(-4.4, 4.4, 9) {
        let dx = rng_h.uniform(-0.8, 0.8);
        wisps.push(rod(
            v(x, 0.2, zs + 0.3),
            v(x + dx, -1.4 - rng_h.uniform(0.0, 0.4), zs - rng_h.uniform(1.0, 1.9)),
            cfg.r_haft(0.45),
            cfg.seg(24),
        ));
    }
    let body = &body
        + &on_face(
            &(&union(&[vec![hay], tufts, wisps].concat()) ^ &bx(-6.0, 6.0, -4.0, T - 0.05, zs - 6.0, zs + 6.0)),
            "front",
            w,
            d,
        );
    // interior: stall partitions with front posts, a hay rack and manger per stall, straw bedding
    let (xi, yi) = (w / 2.0 - T, d / 2.0 - T);
    let pt = cfg.fdm_min(1.0, 1.5);
    let hp = 16.0;
    let mut inner = Vec::new();
    for xp in [-(sw / 2.0), sw / 2.0] {
        let part = planks(-yi - 0.1, yi + 0.1, FLOOR - 0.1, FLOOR + hp, -pt / 2.0, pt / 2.0, false, 2.6, 0.3);
        inner.push(part.rotate(0.0, 0.0, 90.0).translate(xp, 0.0, 0.0));
        // front post
        inner.push(bx(xp - 1.1, xp + 1.1, -yi + 6.0, -yi + 8.2, FLOOR - 0.1, FLOOR + hp + 3.0));
        // top rail
        inner.push(bx(xp - 0.9, xp + 0.9, -yi - 0.1, yi + 0.1, FLOOR + hp - 0.1, FLOOR + hp + 1.0));
    }
    let tw = cfg.fdm_min(0.9, 1.2);
    let mut rng_s = Rng::new((seed + 9) as u64);
    for u in us.iter().copied() {
        let (x0, x1) = (u - sw / 2.0 + pt / 2.0 + 1.2, u + sw / 2.0 - pt / 2.0 - 1.2);
        // manger: open box with a 45-degree underside against the back wall
        let manger = diff(
            &bx(x0, x1, yi - 4.5, yi + 0.1, FLOOR + 7.0, FLOOR + 11.0),
            &[bx(x0 + tw, x1 - tw, yi - 4.5 + tw, yi - tw, FLOOR + 8.4, FLOOR + 12.0)],
        );
        let mslope = hull(&[
            bx(x0, x1, yi - 0.1, yi + 0.1, FLOOR + 2.5, FLOOR + 7.0),
            bx(x0, x1, yi - 4.5, yi + 0.1, FLOOR + 6.99, FLOOR + 7.0),
        ]);
        let feed = &lump(cfg, (x0 + x1) / 2.0, yi - 2.3, FLOOR + 10.2, (x1 - x0) / 2.0 - tw - 0.3, 1.5, 1.4, 24)
            ^ &bx(x0 + tw - 0.05, x1 - tw + 0.05, yi - 4.5 + tw - 0.05, yi - tw + 0.05, FLOOR + 8.3, FLOOR + 13.0);
        // hay rack above the manger: slanted bars from a top rail down to the wall
        let mut rack = vec![bx(x0, x1, yi - 4.0, yi + 0.1, FLOOR + 20.5, FLOOR + 21.7)];
        for xb in linspace(x0 + 1.2, x1 - 1.2, 5) {
            rack.push(rod(v(xb, yi - 3.4, FLOOR + 21.0), v(xb, yi - 0.2, FLOOR + 13.5), cfg.r_haft(0.5), cfg.seg(24)));
        }
        rack.push(
            &hull(&[
                bx(x0, x1, yi - 0.1, yi + 0.1, FLOOR + 16.5, FLOOR + 20.6),
                bx(x0, x1, yi - 4.0, yi + 0.1, FLOOR + 20.5, FLOOR + 20.6),
            ]) ^ &bx(x0, x0 + 1.0, -50.0, 50.0, 0.0, 80.0),
        );
        rack.push(
            &hull(&[
                bx(x0, x1, yi - 0.1, yi + 0.1, FLOOR + 16.5, FLOOR + 20.6),
                bx(x0, x1, yi - 4.0, yi + 0.1, FLOOR + 20.5, FLOOR + 20.6),
            ]) ^ &bx(x1 - 1.0, x1, -50.0, 50.0, 0.0, 80.0),
        );
        let hay_r = &lump(cfg, (x0 + x1) / 2.0, yi - 1.0, FLOOR + 20.0, (x1 - x0) / 2.0 - 1.4, 1.4, 2.6, 24)
            ^ &bx(x0, x1, yi - 2.6, yi + 0.05, FLOOR + 15.0, FLOOR + 22.4);
        // straw bedding: flattened tufts on the cobbles
        let mut straw = Vec::new();
        for _ in 0..6 {
            let (sx, sy) = (rng_s.uniform(x0 + 2.0, x1 - 2.0), rng_s.uniform(-yi + 9.5, yi - 6.5));
            straw.push(
                lump(cfg, sx, sy, FLOOR - 0.2, rng_s.uniform(2.0, 3.2), rng_s.uniform(1.6, 2.6), 0.9, 24).rotate(0.0, 0.0, 0.0),
            );
        }
        inner.extend([manger, mslope, feed, hay_r]);
        inner.extend(rack);
        inner.extend(straw);
    }
    // a saddle on the left partition's top rail, a bridle on a peg
    let xs = -sw / 2.0;
    // top of the rail
    let zr = FLOOR + hp + 1.0;
    let seat = &lump(cfg, xs, -2.0, zr - 0.6, 2.8, 4.2, 1.8, 32) ^ &bx(xs - 4.0, xs + 4.0, -8.0, 4.0, zr - 0.1, 40.0);
    let flaps = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx((xs + s * 0.85).min(xs + s * 2.0), (xs + s * 0.85).max(xs + s * 2.0), -4.6, 0.6, zr - 5.5, zr + 0.2))
        .collect::<Vec<_>>();
    let stirrups = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            &rod(v(xs + s * 1.6, -2.0, zr - 5.4), v(xs + s * 1.6, -2.0, zr - 8.0), cfg.r_haft(0.45), cfg.seg(24))
                + &bx(xs + s * 1.6 - 0.5, xs + s * 1.6 + 0.5, -3.2, -0.8, zr - 8.9, zr - 7.9)
        })
        .collect::<Vec<_>>();
    let saddle = union(&[vec![seat], flaps, stirrups].concat());
    inner.push(saddle);
    // loft supports: 45-degree corbels round all four walls
    let zu = lz - lt;
    // blunt vertical nose: no knife edge along the corbel tip
    let nose = cfg.pick(0.8, 1.2);
    let cd = 1.8;
    let corbel = |x0: f64, x1: f64, y0: f64, y1: f64, zc: f64, nx: f64, ny: f64| {
        let lo = bx(x0, x1, y0, y1, zc - cd - nose, zc - nose);
        let ledge;
        let tip;
        if nx != 0.0 {
            let xa = if nx < 0.0 { x1 } else { x0 };
            ledge = bx(xa.min(xa + nx * cd), xa.max(xa + nx * cd), y0, y1, zc - nose, zc);
            tip = bx(xa.min(xa + nx * cd), xa.max(xa + nx * cd), y0, y1, zc - nose - 0.01, zc - nose);
        } else {
            let ya = if ny < 0.0 { y1 } else { y0 };
            ledge = bx(x0, x1, ya.min(ya + ny * cd), ya.max(ya + ny * cd), zc - nose, zc);
            tip = bx(x0, x1, ya.min(ya + ny * cd), ya.max(ya + ny * cd), zc - nose - 0.01, zc - nose);
        }
        return union(&[hull(&[lo, tip]), ledge]);
    };
    let sup = vec![
        corbel(-xi, xi, -yi - 0.1, -yi, zu, 0.0, 1.0),
        corbel(-xi, xi, yi, yi + 0.1, zu, 0.0, -1.0),
        corbel(-xi - 0.1, -xi, -yi, yi, zu, 1.0, 0.0),
        corbel(xi, xi + 0.1, -yi, yi, zu, -1.0, 0.0),
    ];
    let body = union(&[vec![body.clone()], inner, sup].concat()).translate(xc, yc, zb);
    // yard: hitching rail and trough
    let xr = 33.6;
    let mut yard = Vec::new();
    let rr = 1.0;
    for y in [-8.0, 16.0] {
        yard.push(bx(xr - rr, xr + rr, y - rr, y + rr, pad_h - 0.3, pad_h + 15.0));
        yard.push(bx(xr - rr - 0.3, xr + rr + 0.3, y - rr - 0.3, y + rr + 0.3, pad_h + 15.0, pad_h + 15.8));
    }
    let rail_z = pad_h + 13.4;
    yard.push(cyl_y(xr, rail_z, 1.0, -8.0 - rr, 16.0 + rr, cfg.seg(24)));
    // tie ring hanging from the rail
    let ring = diff(
        &cyl_x(4.0, rail_z - 2.1, 1.6, xr - 0.45, xr + 0.45, cfg.seg(32)),
        &[cyl_x(4.0, rail_z - 2.1, cfg.pick(0.95, 0.7), xr - 1.0, xr + 1.0, cfg.seg(32))],
    );
    yard.push(ring);
    // trough: plank-sided box on two cross-feet, filled with water to just below the rim
    let (tx0, tx1, ty0, ty1) = (23.6, 36.0, -py + 2.2, -py + 8.2);
    let th = 6.5;
    let tz = pad_h + 1.2;
    let tw2 = cfg.fdm_min(1.0, 1.2);
    let trough = diff(
        &bx(tx0, tx1, ty0, ty1, tz, tz + th),
        &[bx(tx0 + tw2, tx1 - tw2, ty0 + tw2, ty1 - tw2, tz + th - 1.0, tz + th + 1.0)],
    );
    let trough = diff(
        &trough,
        &if !cfg.fdm {
            [ty0, ty1]
                .into_iter()
                .flat_map(|y| {
                    [tz + th / 3.0, tz + 2.0 * th / 3.0]
                        .into_iter()
                        .map(move |z| bx(tx0 - 1.0, tx1 + 1.0, y - 0.15, y + 0.15, z - 0.15, z + 0.15))
                })
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        },
    );
    let feet = [tx0 + 2.0, tx1 - 2.0]
        .into_iter()
        .map(|x| bx(x - 0.9, x + 0.9, ty0 - 0.8, ty1 + 0.8, pad_h - 0.3, tz + 0.1))
        .collect::<Vec<_>>();
    let bands = [tx0 + 2.0, tx1 - 2.0]
        .into_iter()
        .map(|x| bx(x - 0.5, x + 0.5, ty0 - 0.3, ty1 + 0.3, tz, tz + th + 0.1))
        .collect::<Vec<_>>();
    yard.extend([trough]);
    yard.extend(feet);
    yard.extend(bands);
    // wooden bucket beside the trough
    let (bx_, by) = (31.0, -py + 11.6);
    let bucket = cone(bx_, by, pad_h - 0.2, 1.9, 2.3, 4.2, cfg.seg(32));
    let bucket = diff(&bucket, &[cyl(bx_, by, pad_h + 1.2, 2.3 - cfg.fdm_min(0.6, 1.0) - 0.15, 6.0, cfg.seg(32))]);
    let hoops = [0.6, 2.8]
        .into_iter()
        .map(|z| {
            &cyl(bx_, by, pad_h + z, 2.0 + 0.1 * z + 0.15, 0.6, cfg.seg(32))
                - &cyl(bx_, by, pad_h + z - 1.0, 1.7, 3.0, cfg.seg(32))
        })
        .collect::<Vec<_>>();
    let water = cyl(bx_, by, pad_h + 1.0, 2.0, 2.3, cfg.seg(32));
    yard.extend([bucket, water]);
    yard.extend(hoops);
    // detail pass: hay bales and a wheelbarrow of straw at the west end of the yard, a pitchfork leaning
    // between the first two stall doors, a horse blanket over the hitching rail
    let mut r2 = Rng::new((seed + 7) as u64);
    // outer face of the front wall
    let yf = yc - d / 2.0;
    yard.extend([
        yard_bale(cfg, -36.0, -29.6, -23.6, -19.8, pad_h - 0.2, pad_h + 3.2),
        yard_bale(cfg, -36.0, -29.6, -19.9, -16.1, pad_h - 0.2, pad_h + 3.2),
        yard_bale(cfg, -35.4, -30.2, -22.0, -17.6, pad_h + 3.15, pad_h + 6.4),
        wheelbarrow(cfg, -19.0, -20.0, pad_h, &mut r2),
        pitchfork(cfg, -13.0, yf, pad_h),
        rail_blanket(cfg, xr, 8.0, 13.5, rail_z, 1.0),
    ]);
    let walls_piece = union(&[vec![pad, body], yard].concat());
    // hayloft floor piece
    let (ix, iy) = (xi - CLEAR, yi - CLEAR);
    let loft = bx(-ix, ix, -iy, iy, zu, lz);
    let loft = diff(
        &loft,
        &arange(-ix + 3.0, ix - 1.5, 3.0)
            .into_iter()
            .map(|x| bx(x - 0.17, x + 0.17, -iy - 1.0, iy + 1.0, lz - 0.3, lz + 1.0))
            .collect::<Vec<_>>(),
    );
    let mut rng_l = Rng::new((seed + 7) as u64);
    let mut bales = Vec::new();
    let (bl, bwid, bh) = (8.0, 4.4, 3.6);
    for V3([x, y, z]) in [v(-17.0, 9.5, 0.0), v(-17.0, 5.0, 0.0), v(-8.5, 9.5, 0.0), v(-17.0, 7.25, 1.0), v(-8.5, 7.25, 1.0)] {
        bales.push(hay_bale(cfg, x, y, lz - 0.2 + z * (bh - 0.3), bl, bwid, bh, &mut rng_l, true));
    }
    for [x, y] in [[18.0, 7.0], [13.2, 7.0]] {
        bales.push(hay_bale(cfg, x, y, lz - 0.2, bwid, bl, bh, &mut rng_l, false));
    }
    let heap = &lump(cfg, 0.0, -iy + 6.0, lz - 0.6, 7.5, 5.5, 3.8, 48) ^ &bx(-ix, ix, -iy + 0.2, iy, lz - 0.2, 60.0);
    let mut lumps = Vec::new();
    for _ in 0..14 {
        let (a, r) = (rng_l.uniform(0.0, 2.0 * PI), rng_l.uniform(0.1, 0.75));
        let (cx, cy) = (7.5 * r * a.cos(), -iy + 6.0 + 5.5 * r * a.sin());
        let cz = lz - 0.6 + 3.8 * (1.0 - r * r).max(0.0).sqrt() - 0.6;
        lumps.push(lump(cfg, cx, cy, cz, rng_l.uniform(1.4, 2.2), rng_l.uniform(1.4, 2.2), 1.0, 24));
    }
    let heap = &union(&[vec![heap.clone()], lumps].concat()) ^ &bx(-ix, ix, -iy + 0.2, iy, lz - 0.2, 60.0);
    let loft = union(&[vec![loft.clone(), heap], bales].concat()).translate(xc, yc, zb);
    // roof
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, _) = gable_roof(cfg, w, d, hw, &mut rng_r, 50.0, "thatch", 2.6, 2.0, 2.4, "plank", None, None, 3.0, None);
    let roof = roof.translate(xc, yc, zb);
    Ok(Built { pieces: vec![("walls", walls_piece), ("loft", loft), ("roof", roof)], info: Vec::new() })
}

fn lump(cfg: &Cfg, x: f64, y: f64, z: f64, sx: f64, sy: f64, sz: f64, seg: i64) -> Manifold {
    sphere(1.0, cfg.seg(seg as usize)).scale(sx, sy, sz).translate(x, y, z)
}

/// Split stable door in face-local coords (outer face y = 0, wall inner face y = T).
/// The lower leaf is shut in the opening, set 0.6 mm back, with a half-door shelf along its top.
/// upper_open: None (upper leaf shut too), 'left' or 'right' (upper leaf swung out square to the
/// wall, hinged on that jamb).
fn split_door_shut(cfg: &Cfg, u: f64, w: f64, h: f64, upper_open: Option<&'static str>) -> Manifold {
    let (x0, x1) = (u - w / 2.0, u + w / 2.0);
    let zm = FLOOR + h * 0.5;
    let sp = cfg.pick(2.4, 2.8);
    let lower = planks(x0 - 0.05, x1 + 0.05, FLOOR - 0.05, zm, 0.6, T, true, sp, 0.3);
    let shelf = bx(x0 - 0.05, x1 + 0.05, -1.4, T, zm - cfg.fdm_min(1.0, 1.2), zm);
    let yb = cfg.pick(0.1, -0.2);
    let ledges = [FLOOR + 2.5, zm - 3.4]
        .into_iter()
        .map(|z| bx(x0 + 0.4, x1 - 0.4, yb, 0.7, z, z + cfg.fdm_min(1.0, 1.1)))
        .collect::<Vec<_>>();
    let bolt =
        &bx(x1 - 3.2, x1 - 0.4, yb - 0.4, 0.7, FLOOR + 7.5, FLOOR + 8.5) + &cyl_y(x1 - 2.4, FLOOR + 8.0, 0.7, yb - 1.0, 0.7, 16);
    let mut parts = [vec![lower, shelf, bolt], ledges].concat();
    let (zu0, zu1) = (zm + 0.5, FLOOR + h);
    if upper_open.is_none() {
        parts.push(planks(x0 - 0.05, x1 + 0.05, zu0, zu1, 0.6, T, true, sp, 0.3));
        parts.extend([zu0 + 2.0, zu1 - 3.0].into_iter().map(|z| bx(x0 + 0.4, x1 - 0.4, yb, 0.7, z, z + cfg.fdm_min(1.0, 1.1))));
        // knob
        parts.push(cyl_y(u, zu0 + (zu1 - zu0) * 0.5, 0.8, yb - 0.8, 0.7, 16));
    } else {
        // door_leaf lies along +X from the hinge; rotate so it stands out from the wall (-Y)
        let mut leaf = door_leaf(cfg, 0.0, w, zu0, zu1);
        if upper_open == Some("left") {
            leaf = leaf.rotate(0.0, 0.0, -90.0).translate(x0 + 0.85, 0.0, 0.0);
        } else {
            leaf = leaf.mirror([1.0, 0.0, 0.0]).rotate(0.0, 0.0, 90.0).translate(x1 - 0.85, 0.0, 0.0);
        }
        parts.push(leaf);
    }
    union(&parts)
}

/// Horseshoe nailed above a door, open end up (for luck). Plate on the face at y = y_face (outer).
fn horseshoe(cfg: &Cfg, x: f64, z: f64, y_face: f64) -> Manifold {
    let t = cfg.fdm_min(0.7, 1.0);
    let (ro, ri) = (2.2, cfg.pick(1.3, 1.1));
    let shoe = diff(
        &cyl_y(x, z, ro, y_face - t, y_face + 0.2, cfg.seg(32)),
        &[cyl_y(x, z, ri, y_face - 2.0, y_face + 1.0, cfg.seg(32)), bx(x - 1.0, x + 1.0, y_face - 2.0, y_face + 1.0, z, z + 3.0)],
    );
    let heels = [x - ro + 0.45, x + ro - 0.45]
        .into_iter()
        .map(|xx| bx(xx - 0.6, xx + 0.6, y_face - t, y_face + 0.2, z, z + 1.4))
        .collect::<Vec<_>>();
    union(&[vec![shoe], heels].concat())
}

/// Rectangular hay bale with two twine bands and (resin) straw-end grooves.
fn yard_bale(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64) -> Manifold {
    let mut b = bx(x0, x1, y0, y1, z0, z1);
    if !cfg.fdm {
        b = diff(
            &b,
            &[
                arange(y0 + 0.6, y1 - 0.6, 0.9)
                    .into_iter()
                    .map(|y| bx(x0 - 0.1, x0 + 0.25, y, y + 0.3, z0 + 0.4, z1 - 0.4))
                    .collect::<Vec<_>>(),
                arange(y0 + 0.6, y1 - 0.6, 0.9)
                    .into_iter()
                    .map(|y| bx(x1 - 0.25, x1 + 0.1, y, y + 0.3, z0 + 0.4, z1 - 0.4))
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        );
    }
    let l = x1 - x0;
    let bands = [0.3, 0.7]
        .into_iter()
        .map(|f| bx(x0 + f * l - 0.35, x0 + f * l + 0.35, y0 - 0.25, y1 + 0.25, z0 + 0.05, z1 + 0.25))
        .collect::<Vec<_>>();
    union(&[vec![b], bands].concat())
}

/// Wooden wheelbarrow facing +X: a splayed tray heaped with straw, a front wheel on an axle between the
/// handle shafts, two legs and the handles running back.
fn wheelbarrow(cfg: &Cfg, x: f64, y: f64, z0: f64, rng: &mut Rng) -> Manifold {
    let w = cfg.pick(0.8, 1.1);
    let zt = z0 + 3.2;
    let tray = hull(&[
        bx(x - 3.0, x + 2.2, y - 1.8, y + 1.8, zt, zt + 0.01),
        bx(x - 3.6, x + 3.4, y - 2.6, y + 2.6, zt + 2.6, zt + 2.61),
    ]);
    let inner = hull(&[
        bx(x - 3.0 + w, x + 2.2 - w, y - 1.8 + w, y + 1.8 - w, zt + w, zt + w + 0.01),
        bx(x - 3.6 + w, x + 3.4 - w, y - 2.6 + w, y + 2.6 - w, zt + 2.7, zt + 2.71),
    ]);
    let mut parts = vec![&tray - &inner];
    for _ in 0..8 {
        parts.push(sphere(1.0, 12).scale(rng.uniform(1.0, 1.6), rng.uniform(0.8, 1.2), 0.7).translate(
            x + rng.uniform(-2.4, 2.0),
            y + rng.uniform(-1.4, 1.4),
            zt + 2.3,
        ));
    }
    let rh = cfg.r_haft(0.5);
    for sy in [-1.0, 1.0] {
        // shafts/handles
        parts.push(rod(v(x + 4.6, y + sy * 0.9, z0 + 1.8), v(x - 7.0, y + sy * 1.9, zt + 1.4), rh, 10));
        // legs
        parts.push(rod(v(x - 2.6, y + sy * 1.6, zt + 0.2), v(x - 2.9, y + sy * 1.8, z0 - 0.2), rh, 10));
    }
    let r = 1.9;
    let wt = cfg.pick(0.8, 1.1);
    let wheel = cyl_y(x + 4.6, z0 + r - 0.15, r, y - wt / 2.0, y + wt / 2.0, cfg.seg(32));
    parts.extend([wheel, cyl_y(x + 4.6, z0 + r - 0.15, cfg.r_haft(0.45), y - 1.0, y + 1.0, 12)]);
    union(&parts)
}

/// Pitchfork leaning on the front wall, tines up: haft from the yard to the wall, a cross piece and
/// three tines.
fn pitchfork(cfg: &Cfg, x: f64, y_wall: f64, z0: f64) -> Manifold {
    let rh = cfg.r_haft(0.45);
    let top = v(x - 0.8, y_wall - 0.9, z0 + 20.0);
    let mut parts = vec![rod(v(x, y_wall - 3.4, z0 - 0.2), top, rh, 10)];
    parts.push(rod(v(top[0] - 1.1, top[1], top[2]), v(top[0] + 1.1, top[1], top[2]), rh, 10));
    for dx in [-1.0, 0.0, 1.0] {
        parts.push(rod(v(top[0] + dx, top[1], top[2]), v(top[0] + dx * 1.1, top[1] + 0.3, top[2] + 4.0), cfg.r_haft(0.4), 8));
    }
    union(&parts)
}

/// Horse blanket folded over the hitching rail, hanging down both sides.
fn rail_blanket(cfg: &Cfg, xr: f64, y0: f64, y1: f64, zr: f64, rr: f64) -> Manifold {
    let t = cfg.pick(0.8, 1.1);
    let mut parts = Vec::new();
    for s in [-1.0, 1.0] {
        parts.push(hull(&[
            bx(xr + s * (rr + t / 2.0) - t / 2.0, xr + s * (rr + t / 2.0) + t / 2.0, y0, y1, zr, zr + 0.01),
            bx(xr + s * (rr + 0.9) - t / 2.0, xr + s * (rr + 0.9) + t / 2.0, y0 + 0.3, y1 - 0.3, zr - 5.2, zr - 5.19),
        ]));
    }
    parts.push(&cyl_y(xr, zr, rr + t, y0, y1, 24) ^ &bx(xr - 5.0, xr + 5.0, y0 - 1.0, y1 + 1.0, zr, zr + 5.0));
    union(&parts)
}
