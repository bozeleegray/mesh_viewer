//! Brewhouse, 2x2. Half-timber hall (29 x 34 mm) with wide open front doors, a fieldstone malt kiln with a
//! fixed pyramidal roof and louvred cowl on its east side, and barrels and an ale-stake sign in the yard.
//! Two pieces: house and removable thatch roof.
use crate::geom::{M3, interp, v};
use crate::kits::rustic_village::{BASE, barrel, earth, ell, ring, wall};
use crate::kits::village::{
    Opening, arange, bx, cone, cyl, cyl_x, cyl_y, cylinder, diff, hull, make_room, on_face, prism_on, revolve, rod, section,
    union,
};
use crate::kits::village_walls::{gable_roof, stone_texture};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const A_XZY: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 165;
    let mut rng = Rng::new(seed as u64);
    let z0 = BASE;
    let (w, d) = (29.0, 34.0);
    let (cx, cy) = (-9.5, 6.0);
    let hw = z0 + 35.0;
    let zp = z0 + 6.0;
    let rh = |r: f64| cfg.r_haft(r);
    // base slab, yard earth, cobbles before the doors
    let holes = vec![[-24.4, 4.6, -10.4, 23.6], [4.0, 20.0, 7.0, 23.0]];
    let (cuts, _) = earth(cfg, -23.4, 23.4, -23.4, 23.4, z0, &mut rng, &holes);
    // pebble adds dropped: they read as thin features
    let mut parts = vec![diff(&bx(-24.4, 24.4, -24.4, 24.4, 0.0, z0), &cuts)];
    // cobble patch dropped: flattened stones read as thin features
    // hall walls
    let door = Opening { kind: "door", u: 2.0, z0, w: 14.0, h: 29.5, leaf: "both", ..Default::default() };
    let kdoor = Opening { kind: "door", u: 14.0 - cy, z0, w: 8.0, h: 24.0, ..Default::default() };
    let walls = vec![
        ("front", w, vec![door]),
        ("back", w, vec![Opening { kind: "window", u: -4.0, z0: z0 + 16.0, w: 8.0, h: 9.0, ..Default::default() }]),
        ("left", d, vec![Opening { kind: "window", u: -6.0, z0: z0 + 16.0, w: 8.0, h: 9.0, ..Default::default() }]),
        ("right", d, vec![kdoor]),
    ];
    for (face, l, ops) in walls.iter().cloned() {
        parts.push(on_face(&wall(cfg, face, l, hw, zp, &ops, &mut rng), face, w, d).translate(cx, cy, 0.0));
    }
    // malt kiln
    let (kx0, kx1, ky0, ky1) = (4.0, 20.0, 7.0, 23.0);
    let kz = z0 + 30.0;
    let (kcx, kcy) = ((kx0 + kx1) / 2.0, (ky0 + ky1) / 2.0);
    let kiln = bx(kx0, kx1, ky0, ky1, 0.0, kz);
    let arch_cut = union(&[
        bx(kcx - 3.0, kcx + 3.0, ky0 - 1.0, ky0 + 2.8, z0, z0 + 5.0),
        cyl_y(kcx, z0 + 5.0, 3.0, ky0 - 1.0, ky0 + 2.8, cfg.seg(48)),
    ]);
    let kiln = diff(
        &kiln,
        &[
            bx(6.4, 17.6, 9.4, 20.6, z0 + 1.0, kz + 0.1),
            arch_cut.clone(),
            bx(kx0 - 0.1, 6.6, 14.0 - 4.0, 14.0 + 4.0, z0, z0 + 24.0),
        ],
    );
    let mut ktex = Vec::new();
    for face in ["front", "right", "back"] {
        let tx = stone_texture(16.0, 0.0, kz, &mut rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.15, 0.4], false, 0.0);
        ktex.push(on_face(&tx, face, 16.0, 16.0).translate(kcx, kcy, 0.0));
    }
    let ktex = diff(&union(&ktex), &[arch_cut, bx(kx0 - 0.1, 6.6, 10.0, 18.0, z0, z0 + 24.0)]);
    let ring_ = &(&cyl_y(kcx, z0 + 5.0, 4.6, ky0 - 0.6, ky0 + 0.4, cfg.seg(48))
        - &cyl_y(kcx, z0 + 5.0, 3.0, ky0 - 2.0, ky0 + 2.0, cfg.seg(48)))
        - &bx(kcx - 6.0, kcx + 6.0, ky0 - 2.0, ky0 + 2.0, z0 - 1.0, z0 + 5.0);
    let jambs = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            bx(
                if s > 0.0 { kcx + s * 3.0 } else { kcx - 4.6 },
                if s > 0.0 { kcx + 4.6 } else { kcx - 3.0 },
                ky0 - 0.6,
                ky0 + 0.4,
                z0,
                z0 + 5.2,
            )
        })
        .collect::<Vec<_>>();
    parts.extend([kiln, ktex, ring_]);
    parts.extend(jambs);
    // drying floor
    let mut deck = bx(6.2, 17.8, 9.2, 20.8, z0 + 15.0, z0 + 16.4);
    if !cfg.fdm {
        deck = diff(
            &deck,
            &arange(8.0, 16.1, 2.5)
                .into_iter()
                .flat_map(|x| arange(11.0, 19.1, 2.5).into_iter().map(move |y| cyl(x, y, z0 + 14.0, 0.5, 3.0, 12)))
                .collect::<Vec<_>>(),
        );
    }
    parts.push(deck);
    let (roof_k, ztop, [rcx, rcy]) = kiln_roof(kz);
    parts.push(roof_k);
    let (cowl, _) = louvred_cowl(cfg);
    parts.push(cowl.translate(rcx, rcy, ztop - 0.2));
    // hall interior: furnace and copper
    let fz = z0 + 8.0;
    let furnace = bx(-20.0, -10.0, 10.0, 20.0, z0 - 0.1, fz);
    let furnace =
        diff(&furnace, &[cyl_y(-15.0, z0 + 2.2, 2.2, 9.0, 12.0, cfg.seg(48)), bx(-17.2, -12.8, 9.0, 12.0, z0, z0 + 2.2)]);
    let coals = [[-1.2, 0.0], [0.2, 0.3], [1.3, -0.1], [0.0, 0.9]]
        .into_iter()
        .map(|[dx, dy]| ell(cfg, -15.0 + dx, 11.0 + dy, z0 + 0.3, 0.9, 0.8, 0.5, 12))
        .collect::<Vec<_>>();
    let kprof = vec![[0.0, 0.0], [4.6, 0.0], [4.85, 2.0], [5.0, 3.5], [4.85, 5.5], [4.6, 7.0], [0.0, 7.0]];
    let kettle = revolve(&section(&kprof), cfg.seg(48)).translate(-15.0, 15.0, fz - 0.1);
    let zk = fz - 0.1;
    let hb = cfg.fdm_min(0.8, 1.0);
    let mut bands = Vec::new();
    for zb in [0.6, 2.2, 4.0, 5.8] {
        let r = interp(
            zb + 0.4,
            &kprof.iter().copied().map(|p| p[1]).collect::<Vec<_>>(),
            &kprof.iter().copied().map(|p| p[0]).collect::<Vec<_>>(),
        );
        bands.push(ring(cfg, -15.0, 15.0, zk + zb, r + 0.3, r - 0.5, hb, 48));
    }
    let lid = ell(cfg, -15.0, 15.0, zk + 6.9, 4.6, 4.6, 2.2, 24);
    let flue = &rod(v(-15.0, 15.0, zk + 8.0), v(-15.0, 21.0, z0 + 28.0), 1.0, cfg.seg(24))
        + &bx(-16.0, -14.0, 20.5, 22.5, z0 + 27.0, z0 + 29.0);
    parts.extend([furnace]);
    parts.extend(coals);
    parts.extend([kettle, lid, flue]);
    parts.extend(bands);
    // mash tun and paddle
    let tun = barrel(cfg, 10.0, 5.6, 6.0, &mut rng, false, 18).translate(-3.5, 5.5, z0 - 0.3);
    let paddle = &rod(v(-6.0, 4.5, z0 + 1.5), v(-10.5, 4.5, z0 + 17.0), rh(0.6), cfg.seg(24))
        + &bx(-7.0, -5.0, 4.1, 4.9, z0 + 1.0, z0 + 5.0);
    parts.extend([tun, paddle]);
    // cooling tray on legs
    let (tcx, tcy, tw, td) = (-9.5, -4.2, 11.0, 7.0);
    let wl = cfg.fdm_min(1.2, 1.4);
    let tray = bx(tcx - tw / 2.0, tcx + tw / 2.0, tcy - td / 2.0, tcy + td / 2.0, z0 + 9.0, z0 + 11.0);
    let tray = diff(
        &tray,
        &[bx(tcx - tw / 2.0 + wl, tcx + tw / 2.0 - wl, tcy - td / 2.0 + wl, tcy + td / 2.0 - wl, z0 + 10.0, z0 + 11.5)],
    );
    let mut legs = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (x, y) = (tcx + sx * (tw / 2.0 - 1.1), tcy + sy * (td / 2.0 - 1.1));
            legs.push(rod(v(x, y, z0 - 0.3), v(x, y, z0 + 9.3), rh(0.9), cfg.seg(24)));
        }
    }
    parts.extend([tray]);
    parts.extend(legs);
    parts.push(barrel(cfg, 11.0, 3.6, 4.2, &mut rng, true, 18).translate(-20.0, -5.5, z0 - 0.3));
    // yard barrels
    let (lh, lr) = (11.0, 4.2);
    let zl = z0 + lr - 0.25;
    for xb in [10.0, 18.0] {
        parts.push(barrel(cfg, lh, 3.6, lr, &mut rng, true, 18).rotate(90.0, 0.0, 0.0).translate(xb, 3.0, zl));
    }
    parts.push(barrel(cfg, lh, 3.6, lr, &mut rng, true, 18).rotate(90.0, 0.0, 0.0).translate(
        14.0,
        3.0,
        zl + (8.2_f64.powi(2) - 4.0_f64.powi(2)).sqrt() - 0.0,
    ));
    for xb in [10.0, 18.0] {
        for s in [-1.0, 1.0] {
            for y in [-5.5, 0.5] {
                parts.push(prism_on(
                    &[[xb + s * 3.0, z0 - 0.05], [xb + s * 5.4, z0 - 0.05], [xb + s * 3.6, z0 + 2.2]],
                    y,
                    y + 1.6,
                    A_XZY,
                    v(0.0, 0.0, 0.0),
                ));
            }
        }
    }
    parts.push(barrel(cfg, 11.0, 3.6, 4.2, &mut rng, true, 18).translate(10.0, -16.0, z0 - 0.3));
    parts.push(barrel(cfg, 11.0, 3.6, 4.2, &mut rng, true, 18).translate(19.0, -15.0, z0 - 0.3));
    // ale-stake sign
    let (px, zpole) = (3.5, z0 + 32.4);
    let pole = rod(v(px, -10.0, zpole), v(px, -21.0, zpole), 0.9, cfg.seg(24));
    let brace = rod(v(px, -10.0, z0 + 30.7), v(px, -14.5, zpole), 0.8, cfg.seg(24));
    let bush = union(
        &[
            [0.0, 0.0, 0.0, 1.5],
            [1.0, 0.0, 0.6, 1.2],
            [-1.0, -0.3, 0.6, 1.2],
            [0.0, -1.0, 0.4, 1.3],
            [0.0, 0.8, -0.8, 1.1],
            [0.5, -0.6, -1.0, 1.1],
            [-0.5, 0.2, 1.3, 1.1],
        ]
        .into_iter()
        .map(|[dx, dy, dz, rr]| ell(cfg, px + dx, -21.0 + dy, zpole + dz, rr, rr, rr, 16))
        .collect::<Vec<_>>(),
    );
    let (bz0, bz1) = (z0 + 26.0, z0 + 30.8);
    let board = bx(px - 0.6, px + 0.6, -18.6, -14.4, bz0, bz1);
    let chains = [-15.2, -17.8].map(|y| rod(v(px, y, bz1 - 0.2), v(px, y, zpole), rh(0.5), cfg.seg(24)));
    let pr = cfg.pick(0.5, 1.0);
    let mut emb = Vec::new();
    for s in [-1.0, 1.0] {
        let [xa, xb_] = if s > 0.0 { [px + 0.5, px + 0.5 + pr] } else { [px - 0.5 - pr, px - 0.5] };
        let zc = (bz0 + bz1) / 2.0;
        emb.push(bx(xa - 0.1 * f64::from(s < 0.0), xb_ + 0.1 * f64::from(s > 0.0), -17.7, -15.5, zc - 1.5, zc + 1.5));
        let mut handle = cylinder(pr, 1.1, 1.1, 24).rotate(0.0, 90.0, 0.0).translate(xa, -15.1, zc);
        if !cfg.fdm {
            handle = &handle - &cylinder(pr + 1.0, 0.4, 0.4, 24).rotate(0.0, 90.0, 0.0).translate(xa - 0.5, -15.1, zc);
        }
        emb.push(handle);
    }
    parts.extend([pole, brace, bush, board]);
    parts.extend(chains);
    parts.extend(emb);
    // detail pass (#1737): stores, tools and drink in the hall, fire in the kiln, a drinking bench in the yard
    // separate stream: the walls' textures keep their sequence
    let mut drng = Rng::new((seed + 7) as u64);
    // grain sacks in the back-right corner, clear of the kiln doorway
    parts.extend([
        sack(cfg, -7.0, 18.2, z0, 2.2, 1.8, 5.6, 8.0),
        sack(cfg, -2.8, 18.4, z0, 2.0, 1.7, 5.0, -12.0),
        lying_sack(cfg, -4.9, 18.3, z0 + 4.4, 6.2, 1.7, 4.0),
    ]);
    // split-log firewood between the corner barrel and the furnace (logs along Y)
    for [xc, zc, ya, yb] in [
        [-20.3, 1.0, 0.5, 8.6],
        [-18.3, 1.0, 0.5, 8.6],
        [-16.3, 1.0, 0.5, 8.6],
        [-19.3, 2.7, 0.9, 8.2],
        [-17.3, 2.7, 0.9, 8.2],
        [-18.3, 4.4, 1.3, 7.8],
    ] {
        // logs overlap: tangent logs leave slivers
        // split logs: plain faceted billets (bark grooves leave slivers where the logs overlap)
        parts.push(cylinder(yb - ya, 1.15, 1.15, 7).rotate(0.0, 0.0, drng.uniform(0.0, 51.0)).rotate(-90.0, 0.0, 0.0).translate(
            xc,
            ya,
            z0 + zc,
        ));
    }
    // wall shelf on the left wall with two tankards and a jug, on two brackets
    // inner face of the left wall
    let xw = cx - w / 2.0 + 2.4;
    let st = cfg.fdm_min(0.9, 1.2);
    let zs = z0 + 13.0;
    parts.push(bx(xw - 0.1, xw + 2.6, -1.0, 7.0, zs - st, zs));
    parts.extend([-0.3, 5.6].into_iter().map(|yb_| {
        prism_on(
            &[[xw - 0.05, zs - st + 0.05], [xw + 2.2, zs - st + 0.05], [xw - 0.05, zs - 3.0]],
            yb_,
            yb_ + cfg.fdm_min(0.8, 1.0),
            A_XZY,
            v(0.0, 0.0, 0.0),
        )
    }));
    parts.extend([
        tankard(cfg, xw + 1.2, 0.4, zs, 0.9, 2.0),
        tankard(cfg, xw + 1.2, 2.6, zs, 0.9, 2.0),
        jug(cfg, xw + 1.3, 5.0, zs, 1.1, 3.0),
    ]);
    // hop pole on two pegs along the back wall, with hop bunches hung up to dry
    // inner face of the back wall
    let yw = cy + d / 2.0 - 2.4;
    let zh = z0 + 31.0;
    parts.extend([-12.0, 1.2].into_iter().map(|x| bx(x - 0.5, x + 0.5, yw - 2.0, yw + 0.1, zh - 0.6, zh)));
    parts.push(rod(v(-12.8, yw - 1.2, zh + 0.55), v(2.0, yw - 1.2, zh + 0.55), 0.6, cfg.seg(24)));
    parts.extend([-10.4, -6.9, -3.4, 0.0].into_iter().map(|x| hop_bunch(cfg, x, yw - 1.2, zh + 0.2, &mut drng)));
    // malt shovel and mash rake leaning on the right wall beside the doors
    parts.extend([
        leaning_tool(cfg, 0.36, -6.4, z0, 20.0, 5.0, [3.0, 4.0], false),
        leaning_tool(cfg, 0.53, -2.6, z0, 18.0, 5.0, [2.6, 3.6], true),
    ]);
    // wort standing in the cooling tray
    parts.push(bx(
        tcx - tw / 2.0 + wl - 0.05,
        tcx + tw / 2.0 - wl + 0.05,
        tcy - td / 2.0 + wl - 0.05,
        tcy + td / 2.0 - wl + 0.05,
        z0 + 9.95,
        z0 + 10.45,
    ));
    // fire laid in the kiln's fire arch: two logs, one across them, and embers
    parts.extend([7.6, 8.9].into_iter().map(|y| cyl_x(y, z0 + 0.75, 0.8, 10.0, 14.0, 20)));
    parts.push(cyl_x(8.25, z0 + 2.1, 0.75, 10.4, 13.6, 20));
    parts.extend(
        [[-1.6, -0.6], [-0.3, 0.7], [1.2, -0.4], [2.0, 0.6]]
            .into_iter()
            .map(|[dx, dy]| ell(cfg, 12.0 + dx, 8.2 + dy, z0, 0.9, 0.7, 0.45, 12)),
    );
    // yard west of the doors: a plank bench with tankards and a jug, a tub of spent grain and a sack
    let bt = cfg.fdm_min(1.0, 1.2);
    let zb = z0 + 5.8;
    parts.push(bx(-22.6, -15.8, -15.6, -13.4, zb - bt, zb));
    parts.extend([-21.4, -17.0].into_iter().map(|x| bx(x - 0.45, x + 0.45, -15.3, -13.7, z0 - 0.3, zb - bt + 0.05)));
    parts.extend([
        tankard(cfg, -21.3, -14.5, zb, 0.9, 2.0),
        tankard(cfg, -19.4, -14.3, zb, 0.9, 2.0),
        jug(cfg, -17.2, -14.7, zb, 1.1, 3.0),
    ]);
    parts.push(grain_tub(cfg, -19.6, -20.4, z0, &mut drng, 3.3, 4.4));
    parts.push(sack(cfg, -13.4, -19.2, z0, 1.9, 1.6, 4.6, 20.0));
    let house = union(&parts);
    // trim the wall-top timber that stands proud of the front and back faces so the roof's eaves clear it
    let (yf, yb_) = (cy - d / 2.0, cy + d / 2.0);
    let house = diff(
        &house,
        &[bx(-30.0, 12.0, yf - 3.0, yf - 0.05, hw - 2.5, hw + 2.0), bx(-30.0, 12.0, yb_ + 0.05, yb_ + 3.0, hw - 2.5, hw + 2.0)],
    );
    // hall roof (removable thatch gable roof)
    let (roof, _) = gable_roof(
        cfg,
        w,
        d,
        hw,
        &mut Rng::new((seed + 1) as u64),
        50.0,
        "thatch",
        1.4,
        1.0,
        2.4,
        "timber",
        None,
        None,
        3.0,
        None,
    );
    let mut pieces = vec![("house", house), ("roof", roof.translate(cx, cy, 0.0))];
    make_room(&mut pieces, "house", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Cowl of 5 x 5 mm at the origin (z = 0 up): four corner posts, a core, three louvre slats per side and
/// a pyramidal hat. Returns (manifold, height).
fn louvred_cowl(cfg: &Cfg) -> (Manifold, f64) {
    let pw = cfg.fdm_min(1.0, 1.2);
    // vertical thickness of a slat (tilted 45 degrees)
    let v_ = cfg.pick(2.4, 2.8);
    let pitch = v_ + 0.9;
    let zt0 = 2.0 + v_;
    let h = zt0 + 2.0 * pitch + 0.4;
    let mut parts = vec![bx(-2.0, 2.0, -2.0, 2.0, -0.2, h)];
    for sx in [-1.0_f64, 1.0] {
        for sy in [-1.0_f64, 1.0] {
            parts.push(bx(
                (sx * 2.5).min(sx * (2.5 - pw)),
                (sx * 2.5).max(sx * (2.5 - pw)),
                (sy * 2.5).min(sy * (2.5 - pw)),
                (sy * 2.5).max(sy * (2.5 - pw)),
                -0.2,
                h,
            ));
        }
    }
    for k in 0..4 {
        for i in 0..3 {
            let zt = zt0 + i as f64 * pitch;
            // lower outer edge cut square, not a 45-degree knife edge (#1410)
            let slat = prism_on(
                &[[-1.8, zt], [-3.6, zt - 1.8], [-3.6, zt - 1.0 - v_], [-3.2, zt - 1.4 - v_], [-1.8, zt - v_]],
                -2.4,
                2.4,
                A_XZY,
                v(0.0, 0.0, 0.0),
            );
            parts.push(slat.rotate(0.0, 0.0, 90.0 * k as f64));
        }
    }
    parts.push(hull(&[bx(-3.3, 3.3, -3.3, 3.3, h - 0.2, h + 0.6), bx(-0.6, 0.6, -0.6, 0.6, h + 1.6, h + 2.0)]));
    (union(&parts), h + 2.0)
}

/// Pyramidal shingle roof of the kiln (solid), with horizontal shingle-course grooves on resin.
fn kiln_roof(z_e: f64) -> (Manifold, f64, [f64; 2]) {
    let (ex0, ex1, ey0, ey1) = (4.0, 21.0, 6.0, 24.0);
    let (cx, cy) = ((ex0 + ex1) / 2.0, (ey0 + ey1) / 2.0);
    let top = 7.2;
    let hullof = |i: f64| {
        return hull(&[
            bx(ex0 + i, ex1 - i, ey0 + i, ey1 - i, z_e - 0.2, z_e + 0.8),
            bx(cx - 2.5 + i, cx + 2.5 - i, cy - 2.5 + i, cy + 2.5 - i, z_e + top - 0.8, z_e + top),
        ]);
    };
    let roof = hullof(0.0);
    // shingle-course grooves proved too thin for validation
    (roof, z_e + top, [cx, cy])
}

/// Grain sack standing on its base at (x, y, z): a hull of a broad flattened bottom and a narrower
/// shoulder, a gathered neck tied with a cord and a short flared ear of cloth above the tie.
fn sack(cfg: &Cfg, x: f64, y: f64, z: f64, a: f64, b: f64, h: f64, yaw: f64) -> Manifold {
    let body = &hull(&[ell(cfg, 0.0, 0.0, 0.9, a, b, 0.9, 24), ell(cfg, 0.0, 0.0, h - 1.6, a * 0.8, b * 0.8, 1.1, 24)])
        ^ &bx(-9.0, 9.0, -9.0, 9.0, 0.0, 20.0);
    let neck = cyl(0.0, 0.0, h - 1.0, 0.9, 1.2, 20);
    let tie = cyl(0.0, 0.0, h - 0.6, 1.15, cfg.fdm_min(0.6, 1.0), 20);
    let ear = ell(cfg, 0.0, 0.0, h + 0.5, 1.2, 0.9, 0.7, 16);
    union(&[body, neck, tie, ear]).rotate(0.0, 0.0, yaw).translate(x, y, z - 0.25)
}

/// Grain sack lying on its side along local X, its tied neck at +X.
fn lying_sack(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, r: f64, yaw: f64) -> Manifold {
    let body = hull(&[
        ell(cfg, -l / 2.0 + r * 0.8, 0.0, r * 0.75, r * 0.8, r, r * 0.75, 24),
        ell(cfg, l / 2.0 - r - 0.6, 0.0, r * 0.7, r * 0.8, r * 0.9, r * 0.7, 24),
    ]);
    let neck = cyl_x(0.0, r * 0.7, 0.85, l / 2.0 - r - 0.8, l / 2.0 - 0.4, 20);
    let tie = cyl_x(0.0, r * 0.7, 1.1, l / 2.0 - 1.2, l / 2.0 - 1.2 + cfg.fdm_min(0.6, 1.0), 20);
    let ear = ell(cfg, l / 2.0 - 0.1, 0.0, r * 0.7, 0.7, 1.1, 0.9, 16);
    union(&[body, neck, tie, ear]).rotate(0.0, 0.0, yaw).translate(x, y, z - 0.2)
}

/// Wooden tankard: a straight body with a raised hoop and a solid lug handle.
fn tankard(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let body = cone(x, y, z - 0.05, r, r * 0.92, h, 20);
    let hoop = cyl(x, y, z + h * 0.25, r + 0.2, cfg.fdm_min(0.7, 1.0), 20);
    let mut handle = bx(x + r - 0.3, x + r + 1.1, y - cfg.fdm_min(0.35, 0.5), y + cfg.fdm_min(0.35, 0.5), z + 0.2, z + h - 0.1);
    // a 0.4 mm finger hole leaves 0.65 mm bars round it
    if !cfg.fdm {
        handle = &handle - &bx(x + r + 0.0, x + r + 0.45, y - 1.0, y + 1.0, z + 0.85, z + h - 0.75);
    }
    union(&[body, hoop, handle])
}

/// Earthenware jug: a bellied body of revolution, a narrow neck with a lip and a strap handle.
fn jug(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let prof = vec![
        [0.0, 0.0],
        [r * 0.75, 0.0],
        [r, h * 0.3],
        [r * 0.9, h * 0.6],
        [r * 0.5, h * 0.8],
        [r * 0.5, h - 0.4],
        [r * 0.62, h - 0.2],
        [r * 0.62, h],
        [0.0, h],
    ];
    let body = revolve(&section(&prof), cfg.seg(32)).translate(x, y, z - 0.05);
    let mut strap = bx(x - 0.45, x + 0.45, y + r * 0.5, y + r + 1.0, z + h * 0.35, z + h - 0.2);
    // finger hole with 0.8 mm of strap round it
    if !cfg.fdm {
        strap = &strap - &bx(x - 1.0, x + 1.0, y + r * 0.9, y + r + 0.2, z + h * 0.35 + 0.8, z + h - 1.0);
    }
    union(&[body, strap])
}

/// Bunch of hop cones hanging from a cord: small overlapping ellipsoids gathered into a cone.
fn hop_bunch(cfg: &Cfg, x: f64, y: f64, zt: f64, rng: &mut Rng) -> Manifold {
    let mut cones = Vec::new();
    for (k, (n, dz, rad)) in [(4, 0.9, 1.1), (3, 2.2, 0.85), (1, 3.3, 0.0)].into_iter().enumerate() {
        for i in 0..n {
            let a = 2.0 * PI * i as f64 / n as f64 + rng.uniform(-0.3, 0.3) + k as f64;
            cones.push(ell(cfg, x + rad * a.cos(), y + rad * a.sin() * 0.7, zt - 1.4 - dz, 0.75, 0.7, 1.0, 12));
        }
    }
    let cord = rod(v(x, y, zt), v(x, y, zt - 1.8), cfg.r_haft(0.4), cfg.seg(24));
    union(&[cones, vec![cord]].concat())
}

/// Low coopered tub heaped with spent grain: a flared body, two iron hoops, stave joints open at the
/// rim (resin only; a joint that stops short of the rim leaves a thin bridge) and a domed heap.
fn grain_tub(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, r: f64, h: f64) -> Manifold {
    let mut body = cone(x, y, z - 0.3, r, r + 0.3, h + 0.3, cfg.seg(40));
    if !cfg.fdm {
        body = diff(
            &body,
            &(0..16)
                .map(|k| {
                    &bx(-0.12, 0.12, -r - 1.0, 0.0, 0.4, h + 1.0)
                        .rotate(0.0, 0.0, 360.0 * k as f64 / 16.0 + rng.uniform(-4.0, 4.0))
                        .translate(x, y, z)
                        ^ &(&cyl(x, y, z, r + 1.0, h + 1.0, 40) - &cyl(x, y, z - 1.0, r - 0.3, h + 3.0, 40))
                })
                .collect::<Vec<_>>(),
        );
    }
    let hb = cfg.fdm_min(0.7, 1.0);
    let hoops =
        [0.6, h - 1.7].into_iter().map(|zc| ring(cfg, x, y, z + zc, r + 0.3 * zc / h + 0.3, r - 0.5, hb, 48)).collect::<Vec<_>>();
    let heap = ell(cfg, x, y, z + h - 0.2, r - 0.2, r - 0.2, 1.4, 24);
    union(&[vec![body, heap], hoops].concat())
}

/// Long-handled brewer's tool standing on its blade and leaning toward +X onto a wall: a haft with a
/// cross grip and a flat blade (width x height) in the YZ plane; holes=True pierces the blade (mash rake).
fn leaning_tool(cfg: &Cfg, x: f64, y: f64, z0: f64, length: f64, lean: f64, blade: [f64; 2], holes: bool) -> Manifold {
    let [bw, bh] = blade;
    let bt = cfg.pick(0.8, 1.1);
    let rh = cfg.r_haft(0.5);
    let mut b = bx(-bt / 2.0, bt / 2.0, -bw / 2.0, bw / 2.0, 0.0, bh);
    if holes && !cfg.fdm {
        b = diff(&b, &[1.0, 2.5].into_iter().map(|zz| cyl_x(0.0, zz, 0.4, -1.0, 1.0, 12)).collect::<Vec<_>>());
    }
    let haft = rod(v(0.0, 0.0, bh - 0.6), v(0.0, 0.0, length), rh, cfg.seg(24));
    let grip = rod(v(0.0, -1.3, length), v(0.0, 1.3, length), rh, cfg.seg(24));
    union(&[b, haft, grip]).rotate(0.0, lean, 0.0).translate(x, y, z0 - 0.2)
}
