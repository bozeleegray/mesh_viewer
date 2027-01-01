//! Mountain Stone Town set (#167). Shared dry-stone kit and the Stone Longhouse (#168).
//!
//! Builders return {piece_name: Manifold} in assembled position and are registered in
//! buildings.BUILDINGS through MOUNTAIN. Face-local frame as in vkit: x along the face (left to
//! right seen from outside), y into the wall (0 = outer surface, negative = proud), z up.
use crate::kits::mountain::{drystone_texture, drystone_walls, rune_band, slate_roof, stone};
use crate::kits::village::{
    arange, bx, cone, cyl, cyl_x, cyl_y, cylinder, diff, hull, make_room, on_face, prism, sphere, union, Opening, CLEAR, FLOOR,
    G, T,
};
use crate::kits::village_walls::floor_flags;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 168;
    let mut rng = Rng::new(seed as u64);
    // 70.0 x 40.8
    let (w, d_) = (3.0 * G - 6.2, 2.0 * G - 10.0);
    let hw = 36.0;
    let qseed = seed + 11;
    let door = Opening { kind: "door", u: 9.0, z0: FLOOR, w: 12.0, h: 30.5, leaf: "right", ..Opening::default() };
    let faces = vec![
        (
            "front",
            vec![
                Opening { kind: "window", u: -21.0, z0: 14.0, w: 6.5, h: 9.0, carve: true, ..Opening::default() },
                Opening { kind: "window", u: -6.0, z0: 14.0, w: 6.5, h: 9.0, carve: true, ..Opening::default() },
                door.clone(),
            ],
        ),
        (
            "back",
            vec![
                Opening { kind: "window", u: -14.0, z0: 15.0, w: 6.0, h: 8.0, ..Opening::default() },
                Opening { kind: "window", u: 16.0, z0: 15.0, w: 6.0, h: 8.0, ..Opening::default() },
            ],
        ),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 15.0, w: 6.0, h: 8.0, ..Opening::default() }]),
    ];
    let body = drystone_walls(cfg, w, d_, hw, &faces, &mut rng, qseed, T, FLOOR, "drystone");
    let body = &body - &floor_flags(w, d_, FLOOR, &mut rng, T, 5.0);
    // carved lintel stone over the door: proud, with an incised chevron band
    let (u_, dw, ztop) = (door.u, door.w, door.z0 + door.h);
    let lint = stone(u_ - dw / 2.0 - 4.0, u_ + dw / 2.0 + 4.0, ztop, ztop + 3.6, 1.2, 0.3);
    let lint = diff(&lint, &[rune_band(cfg, u_ - dw / 2.0 - 3.2, u_ + dw / 2.0 + 3.2, ztop + 0.2, ztop + 3.4, -1.2, 3.0)]);
    // threshold slab and a worn step outside the door
    let step = stone(u_ - dw / 2.0 - 2.5, u_ + dw / 2.0 + 2.5, 0.0, FLOOR, 3.0, T);
    let step = diff(&step, &[bx(u_ - dw / 2.0 - 3.0, u_ + dw / 2.0 + 3.0, -2.0 - 0.17, -2.0 + 0.17, FLOOR - 0.3, FLOOR + 1.0)]);
    let body = &body + &on_face(&union(&[lint, step]), "front", w, d_);
    // lean-to log store against the back wall, between the back windows (inside the 2-square depth)
    let body = &body + &lean_to_log_store(cfg, -6.5, 6.5, d_ / 2.0, &mut Rng::new((seed + 5) as u64), 1.15);
    // chimney breast in the west end wall with an arched fireplace facing east
    // inner face of the west wall
    let xi = -w / 2.0 + T;
    let bx1 = xi + 7.0;
    let by = 6.0;
    // clear of the roof's locating lip
    let ztb = hw - 3.0 - 0.5;
    let breast = bx(xi - 0.1, bx1, -by, by, FLOOR - 0.3, ztb);
    let (fw, fh) = (7.0, 9.0);
    let zf = FLOOR + 1.2;
    let fire = &bx(bx1 - 5.0, bx1 + 1.0, -fw / 2.0, fw / 2.0, zf, zf + fh - fw / 2.0)
        + &cylinder(6.0, fw / 2.0, fw / 2.0, cfg.seg(48)).rotate(0.0, 90.0, 0.0).translate(bx1 - 5.0, 0.0, zf + fh - fw / 2.0);
    // throat up the breast
    let flue = bx(bx1 - 4.6, bx1 - 1.6, -1.5, 1.5, zf + 2.0, ztb + 1.0);
    let breast = diff(&breast, &[fire, flue]);
    let mut brng = Rng::new((seed + 7) as u64);
    let btex =
        drystone_texture(2.0 * by, FLOOR, ztb, &mut brng, 0, true, seed + 3, 3.6, 2.4, 0.45, [0.2, 0.5], [2.0, 3.2], [2.4, 4.6]);
    let btex = btex.rotate(0.0, 0.0, 90.0).translate(bx1, 0.0, 0.0);
    let btex = diff(&btex, &[bx(bx1 - 1.0, bx1 + 2.0, -fw / 2.0 - 1.6, fw / 2.0 + 1.6, FLOOR, zf + fh + 1.6)]);
    let arch = &(&cyl_x(0.0, zf + fh - fw / 2.0, fw / 2.0 + 1.6, bx1 - 0.1, bx1 + 0.7, cfg.seg(48))
        - &cyl_x(0.0, zf + fh - fw / 2.0, fw / 2.0, bx1 - 1.0, bx1 + 2.0, cfg.seg(48)))
        - &bx(bx1 - 1.0, bx1 + 2.0, -10.0, 10.0, 0.0, zf + fh - fw / 2.0);
    let jambs = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            bx(
                bx1 - 0.1,
                bx1 + 0.7,
                (s * fw / 2.0).min(s * (fw / 2.0 + 1.6)),
                (s * fw / 2.0).max(s * (fw / 2.0 + 1.6)),
                FLOOR,
                zf + fh - fw / 2.0,
            )
        })
        .collect::<Vec<_>>();
    let mantel = bx(bx1 - 0.2, bx1 + 1.6, -by + 0.4, by - 0.4, zf + fh + 1.6, zf + fh + 2.8);
    let mantel = union(&[
        mantel,
        hull(&[
            bx(bx1 - 0.2, bx1, -by + 0.4, by - 0.4, zf + fh + 0.2, zf + fh + 0.21),
            bx(bx1 - 0.2, bx1 + 1.6, -by + 0.4, by - 0.4, zf + fh + 1.6, zf + fh + 1.61),
        ]),
    ]);
    let hearth = bx(bx1 - 0.2, bx1 + 4.5, -6.5, 6.5, FLOOR - 0.3, zf);
    let hearth = diff(
        &hearth,
        &[bx(bx1 + 2.2, bx1 + 2.55, -7.0, 7.0, zf - 0.3, zf + 1.0), bx(bx1 - 1.0, bx1 + 5.0, -0.17, 0.17, zf - 0.3, zf + 1.0)],
    );
    let logs = (0..3)
        .map(|k| {
            cyl_y(
                bx1 - 2.6 + 0.9 * k as f64,
                zf + 0.9 + 0.6 * (k == 1) as i64 as f64,
                0.85,
                -2.6 + 0.3 * k as f64,
                2.4 - 0.2 * k as f64,
                24,
            )
        })
        .collect::<Vec<_>>();
    // crane bar from the fireback
    let (hw, ht) = (cfg.pick(0.4, 0.55), cfg.pick(1.4, 1.7));
    let pot_hook = union(&[
        bx(bx1 - 2.4 - hw, bx1 - 2.4 + hw, -hw, hw, zf + fh - fw / 2.0 - 2.4, zf + fh - fw / 2.0 - 0.6),
        bx(bx1 - 5.3, bx1 - 2.0, -hw, hw, zf + fh - fw / 2.0 - ht, zf + fh - fw / 2.0 - 0.6),
    ]);
    let pot = cone(bx1 - 2.4, 0.0, zf + fh - fw / 2.0 - 5.8, 2.0, 2.3, 3.6, 32);
    let pot = diff(&pot, &[cyl(bx1 - 2.4, 0.0, zf + fh - fw / 2.0 - 3.6, cfg.pick(1.5, 1.2), 3.0, 32)]);
    let hearth_set = union(&[vec![breast, btex, arch, mantel, hearth, pot_hook, pot], jambs, logs].concat());
    // furniture: table with two benches, box bed in the north-east corner, barrel
    let tt = cfg.fdm_min(1.2, 1.4);
    let tz = FLOOR + 9.5;
    let (tx0, tx1, ty0, ty1) = (-10.0, 6.0, -3.0, 4.0);
    let mut furn = vec![bx(tx0, tx1, ty0, ty1, tz - tt, tz)];
    for x in [tx0 + 1.2, tx1 - 1.2] {
        for y in [ty0 + 1.0, ty1 - 1.0] {
            furn.push(bx(x - 0.7, x + 0.7, y - 0.7, y + 0.7, FLOOR - 0.3, tz - tt + 0.05));
        }
    }
    for [yb0, yb1] in [[ty0 - 4.2, ty0 - 1.8], [ty1 + 1.8, ty1 + 4.2]] {
        let bz = FLOOR + 5.5;
        furn.push(bx(tx0 + 1.0, tx1 - 1.0, yb0, yb1, bz - tt, bz));
        for x in [tx0 + 2.0, tx1 - 2.0] {
            furn.push(bx(x - 0.6, x + 0.6, yb0 + 0.3, yb1 - 0.3, FLOOR - 0.3, bz - tt + 0.05));
        }
    }
    // bowl
    furn.push(cone((tx0 + tx1) / 2.0 - 3.0, 0.5, tz - 0.05, 1.3, 1.5, 1.0, 24));
    // cup
    furn.push(cyl((tx0 + tx1) / 2.0 + 3.0, -0.5, tz - 0.05, 0.9, 2.6, 24));
    // box bed: plank frame, straw mattress, rolled blanket, against the back wall at the east end
    let (bx0, bx1b) = (w / 2.0 - T - 13.0, w / 2.0 - T);
    let (by0, by1) = (d_ / 2.0 - T - 8.5, d_ / 2.0 - T);
    let side = cfg.fdm_min(1.0, 1.2);
    let frame = diff(
        &bx(bx0, bx1b, by0, by1, FLOOR - 0.3, FLOOR + 6.0),
        &[bx(bx0 + side, bx1b - side, by0 + side, by1 - side, FLOOR + 3.0, FLOOR + 7.0)],
    );
    let mattress = hull(&[
        bx(bx0 + side, bx1b - side, by0 + side, by1 - side, FLOOR + 2.9, FLOOR + 3.0),
        bx(bx0 + side + 0.6, bx1b - side - 0.6, by0 + side + 0.6, by1 - side - 0.6, FLOOR + 4.8, FLOOR + 4.9),
    ]);
    let blanket = cyl_y(bx0 + side + 3.0, FLOOR + 5.5, 1.5, by0 + side + 0.3, by1 - side - 0.3, 32);
    furn.extend([frame, mattress, blanket]);
    // barrel beside the door inside, clear of the door opening
    let (bxr, byr) = (-1.0, -d_ / 2.0 + T + 3.4);
    let barrel = &cone(bxr, byr, FLOOR - 0.3, 2.6, 2.6, 8.3, 40) + &cyl(bxr, byr, FLOOR + 3.0, 2.85, 2.0, 40);
    let hoops =
        [FLOOR + 0.8, FLOOR + 6.4].into_iter().map(|z| cyl(bxr, byr, z, 2.75, cfg.fdm_min(0.6, 1.0), 40)).collect::<Vec<_>>();
    furn.push(barrel);
    furn.extend(hoops);
    furn.extend(longhouse_fittings(cfg, w, d_, &mut Rng::new((seed + 13) as u64)));
    let walls_piece = union(&[vec![body, hearth_set], furn].concat());
    // roof: 45-degree slate, dry-stone gables, joined ridge stones, squat chimney, loft opening
    let cx0 = -w / 2.0 + T + CLEAR;
    let roof = slate_roof(cfg, w, d_, hw, seed, 45.0, Some([cx0, cx0 + 7.0, -5.0, 5.0]), 2.6, 2.0, None, true, "slate");
    let roof = gable_loft_opening(&roof, w, d_, hw);
    let mut pieces = vec![("walls", walls_piece), ("roof", roof)];
    make_room(&mut pieces, "walls", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Lean-to log store against a back wall whose outer face is at y = yw (store toward +y,
/// 4.8 mm deep): a plank sill, a nested stack of logs (rows of two and one), two corner posts
/// with a beam, and a mono-pitch plank roof (about 34 degrees) let into the wall.
fn lean_to_log_store(cfg: &Cfg, x0: f64, x1: f64, yw: f64, rng: &mut Rng, r: f64) -> Manifold {
    let mut parts = vec![bx(x0, x1, yw - 0.3, yw + 4.9, 0.0, 0.6)];
    for row in 0..6 {
        // rows overlap a little so the stack is one body
        let zc = 0.45 + r + row as f64 * r * 1.6;
        let mut ys = vec![yw - 0.25 + 2.0 * r];
        if row % 2 == 0 {
            ys = vec![yw - 0.2 + r, yw - 0.3 + 3.0 * r];
        }
        for yc in ys.iter().copied() {
            let (xa, xb) = (x0 + 1.4 + rng.uniform(0.0, 0.6), x1 - 1.4 - rng.uniform(0.0, 0.6));
            let mut lg = cyl_x(yc, zc, r * rng.uniform(0.95, 1.0), xa, xb, cfg.seg(32));
            if !cfg.fdm {
                for xe in [xa, xb] {
                    lg = &lg
                        - &(&cyl_x(yc, zc, r * 0.55, xe - 0.25, xe + 0.25, 24)
                            - &cyl_x(yc, zc, r * 0.55 - 0.3, xe - 1.0, xe + 1.0, 24));
                }
            }
            parts.push(lg);
        }
    }
    // roof top at the wall and at the front edge
    let (zt0, zt1, rt) = (18.6, 14.8, cfg.fdm_min(1.2, 1.3));
    let (ya, yb) = (yw - 0.5, yw + 4.8);
    let zu = |y: f64| zt0 - rt + (y - ya) / (yb - ya) * (zt1 - zt0);
    let zf = zu(yw + 4.2);
    for xp in [x0 + 0.65, x1 - 0.65] {
        parts.push(bx(xp - 0.65, xp + 0.65, yw + 3.6, yw + 4.8, 0.0, zf + 0.2));
    }
    parts.push(bx(x0, x1, yw + 3.6, yw + 4.8, zf - 1.2, zf + 0.2));
    let slab = prism(&[[ya, zt0 - rt], [yb, zt1 - rt], [yb, zt1], [ya, zt0]], x0 - 0.6, x1 + 0.6);
    let grooves = arange(x0 + 1.8, x1 - 0.5, 2.4)
        .into_iter()
        .map(|x| {
            prism(
                &[
                    [yw + 1.4, zu(yw + 1.4) + rt - 0.3],
                    [yb + 1.0, zt1 - 0.3 - 0.67],
                    [yb + 1.0, zt1 + 1.0],
                    [yw + 1.4, zt0 + 1.0],
                ],
                x - 0.17,
                x + 0.17,
            )
        })
        .collect::<Vec<_>>();
    parts.push(diff(&slab, &grooves));
    union(&parts)
}

/// Longhouse interior extras: a plank partition fencing a byre stall off the east end (straw,
/// a stone manger, a tether ring), two shelves on brackets with jars and bowls on the back wall,
/// a peg rail with a hanging cloak, and a rotary quern by the hearth.
fn longhouse_fittings(cfg: &Cfg, w: f64, d_: f64, rng: &mut Rng) -> Vec<Manifold> {
    let mut out: Vec<Manifold> = Vec::new();
    // inner faces (32.6, 18.0)
    let (xi, yi) = (w / 2.0 - T, d_ / 2.0 - T);
    // FDM: 1.1 mm are left behind the joints of the planks
    let pt = cfg.fdm_min(1.0, 1.4);
    // partition across the east end, front wall to y = -1.7 (passage to the box bed behind it)
    let (px, ya, yb) = (18.0, -yi, -1.7);
    let panel = bx(px - pt / 2.0, px + pt / 2.0, ya, yb, FLOOR - 0.3, FLOOR + 11.0);
    let panel = diff(
        &panel,
        &arange(ya + 2.4, yb - 0.8, 2.4)
            .into_iter()
            .map(|y| bx(px - pt / 2.0 - 0.1, px - pt / 2.0 + 0.3, y - 0.17, y + 0.17, FLOOR, FLOOR + 11.1))
            .collect::<Vec<_>>(),
    );
    out.extend([
        panel,
        bx(px - 0.7, px + 0.7, ya, yb, FLOOR + 11.0, FLOOR + 12.2),
        bx(px - 0.7, px + 0.7, yb - 1.4, yb, FLOOR - 0.3, FLOOR + 13.0),
    ]);
    // byre stall: straw on the floor, stone manger against the east wall, tether ring
    let mut straw: Vec<Manifold> = Vec::new();
    for _ in 0..26 {
        let (x, y) = (rng.uniform(px + 2.0, xi - 1.5), rng.uniform(ya + 1.5, yb - 1.5));
        let rr = rng.uniform(1.2, 2.0);
        straw.push(
            sphere(1.0, cfg.seg(16)).scale(rr * 1.4, rr, 0.45).rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(x, y, FLOOR),
        );
    }
    out.push(&union(&straw) ^ &bx(px + pt / 2.0, xi, ya, yb, FLOOR - 0.3, FLOOR + 1.0));
    let mg = diff(
        &bx(xi - 4.2, xi + 0.1, -15.0, -7.0, FLOOR - 0.3, FLOOR + 4.5),
        &[bx(xi - 3.1, xi - 1.0, -14.0, -8.0, FLOOR + 1.5, FLOOR + 6.0)],
    );
    out.push(mg);
    out.push(&cyl_x(-4.0, FLOOR + 10.0, cfg.pick(1.0, 1.5), xi - 0.6, xi + 0.1, 24) - &cyl_x(-4.0, FLOOR + 10.0, 0.45, xi - 1.0, xi + 1.0, 16));
    // shelves on brackets against the back wall, with jars and bowls
    let st = cfg.fdm_min(1.0, 1.2);
    for zs in [FLOOR + 15.0, FLOOR + 20.0] {
        out.push(bx(-6.0, 4.0, yi - 3.0, yi + 0.05, zs - st, zs));
        for xb in [-5.0, 2.8] {
            out.push(prism(&[[yi + 0.05, zs - st], [yi - 2.6, zs - st], [yi + 0.05, zs - st - 2.65]], xb, xb + cfg.pick(0.9, 1.1)));
        }
        for (k, x) in arange(-4.6, 3.5, 2.4).into_iter().enumerate() {
            if (k as i64 + zs as i64).rem_euclid(2) == 0 {
                out.push(cone(x, yi - 1.5, zs - 0.05, 0.9, 0.7, rng.uniform(2.0, 2.8), 24));
            } else {
                out.push(cone(x, yi - 1.5, zs - 0.05, 1.0, 1.3, 0.9, 24));
            }
        }
    }
    // peg rail with three pegs and a hanging cloak
    out.push(bx(-13.0, -7.0, yi - 0.45, yi + 0.05, FLOOR + 11.0, FLOOR + 13.0));
    let rp = cfg.r_haft(0.5);
    for x in [-12.0, -10.0, -8.0] {
        out.push(cyl_y(x, FLOOR + 12.0, rp, yi - 2.0, yi - 0.3, 16));
    }
    out.push(hull(&[
        bx(-12.7, -11.3, yi - 1.6, yi - 0.45, FLOOR + 11.4, FLOOR + 12.4),
        bx(-13.2, -10.6, yi - 1.3, yi - 0.45, FLOOR + 3.8, FLOOR + 3.9),
    ]));
    // rotary quern by the hearth: bed stone, runner stone with an eye and an upright handle
    let (qx, qy) = (-20.0, 12.5);
    out.push(cyl(qx, qy, FLOOR - 0.3, 2.6, 2.3, cfg.seg(40)));
    out.push(diff(&cyl(qx, qy, FLOOR + 2.0, 2.4, 1.7, cfg.seg(40)), &[cyl(qx, qy, FLOOR + 2.7, 0.7, 2.0, 20)]));
    out.push(cyl(qx + 1.6, qy, FLOOR + 3.5, cfg.r_haft(0.5), 2.6, 16));
    out
}

/// Loft opening in the east gable of a slate_roof: cut through the gable wall, the rubble
/// cleared round it, with laid jamb stones, a sill stone and a through-lintel.
fn gable_loft_opening(roof: &Manifold, w: f64, d_: f64, hw: f64) -> Manifold {
    let clear = bx(-3.9, 3.9, -3.0, -0.01, hw + 2.4, hw + 12.6);
    let cut = bx(-2.0, 2.0, -3.0, T + 0.6, hw + 4.0, hw + 9.5);
    let mut dress = vec![stone(-2.9, 2.9, hw + 2.6, hw + 4.0, 1.0, 0.3), stone(-3.7, 3.7, hw + 9.5, hw + 12.4, 1.0, 0.3)];
    for s in [-1.0, 1.0] {
        dress.push(stone(f64::min(s * 2.0, s * 3.4), f64::max(s * 2.0, s * 3.4), hw + 4.2, hw + 6.7, 0.8, 0.3));
        dress.push(stone(f64::min(s * 2.0, s * 2.9), f64::max(s * 2.0, s * 2.9), hw + 6.9, hw + 9.3, 0.8, 0.3));
    }
    let roof = diff(roof, &[on_face(&clear, "right", w, d_), on_face(&cut, "right", w, d_)]);
    union(&[roof, on_face(&union(&dress), "right", w, d_)])
}
