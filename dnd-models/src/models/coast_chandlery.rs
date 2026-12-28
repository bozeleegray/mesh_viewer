//! Ship chandlery, 2x2. A tarred clapboard shop on a rubble plinth, set back on a shingle plot with a
//! plank walk to the door. Front: door, a wide shop window, a hanging sign with an anchor emblem on
//! both faces, and two bracket lanterns. Outside: two barrels (one with a rope coil on it), a stack of
//! rope coils, a crate with a glass float and a lobster pot. Inside: floorboards, a shop counter with a
//! lantern and an open ledger, stepped shelving stocked with kegs, coils and boxes behind it, and a
//! barrel, a big coil and an anchor on the customer side. Two pieces: shop and a removable 45-degree
//! tarred-shingle gable roof with a stone chimney.
use crate::geom::v;
use crate::kits::coast::{SH, glass_float, lobster_pot, shingle_plate};
use crate::kits::swamp::{coil, crate_box, lantern};
use crate::kits::village::{FLOOR, G, Opening, T, arange, bx, cyl, cyl_x, diff, hull, minmax, on_face, prism, rod, union};
use crate::kits::village_base::barrel;
use crate::kits::village_walls::{floorboards, gable_roof, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 264;
    let mut rng = Rng::new(seed as u64);
    let (w, d, hw) = (38.0, 26.0, 38.0);
    let dy = 7.0;
    // world y of the front wall face
    let yf = dy - d / 2.0;
    let faces = vec![
        (
            "front",
            vec![
                Opening { kind: "door", u: -9.0, z0: FLOOR, w: 11.0, h: 31.0, ..Default::default() },
                Opening { kind: "window", u: 9.0, z0: 12.0, w: 13.0, h: 13.0, shutters: false, ..Default::default() },
            ],
        ),
        ("left", vec![Opening { kind: "window", u: -5.0, z0: 15.0, w: 7.0, h: 9.0, shutters: true, ..Default::default() }]),
        ("right", vec![Opening { kind: "window", u: -2.0, z0: 15.0, w: 7.0, h: 9.0, shutters: true, ..Default::default() }]),
        ("back", vec![Opening { kind: "window", u: 8.0, z0: 17.0, w: 6.0, h: 8.0, shutters: false, ..Default::default() }]),
    ];
    let body = &walls(cfg, w, d, hw, &faces, "plank", &mut rng, 5.0, 0.0, 2.4, 2.0) - &floorboards(w, d, FLOOR, 2.4, 2.8);
    let front = vec![
        hanging_sign(cfg, 17.8, 32.0, &|xa, xb, yc, zc| anchor_relief(cfg, xa, xb, yc, zc)),
        wall_lantern(cfg, -0.5, 29.0),
        wall_lantern(cfg, -17.6, 29.0),
    ];
    let body = union(&[vec![body.clone()], front.iter().map(|f| on_face(f, "front", w, d)).collect::<Vec<_>>()].concat());
    let f_ = FLOOR;
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let tt = cfg.fdm_min(1.2, 1.4);
    let mut inside = Vec::new();
    // counter across the east half: solid front with plank grooves, an overhanging top on a 45-degree cove
    let (cx0, cx1, cy0, cy1) = (-2.5, ix, -1.0, 2.6);
    let ch = f_ + 10.0;
    let mut ctr = bx(cx0, cx1, cy0, cy1, f_ - 0.1, ch - 1.0);
    let cove = hull(&[bx(cx0, cx1, cy0, cy1, ch - 1.8, ch - 1.0), bx(cx0 - 0.8, cx1, cy0 - 0.8, cy1, ch - 1.0, ch - 0.99)]);
    let top = bx(cx0 - 0.8, cx1, cy0 - 0.8, cy1, ch - 1.0, ch - 1.0 + tt);
    if !cfg.fdm {
        ctr = diff(
            &ctr,
            &arange(cx0 + 2.4, cx1 - 1.0, 2.4)
                .into_iter()
                .map(|xg| bx(xg - 0.15, xg + 0.15, cy0 - 0.3, cy0 + 0.3, f_ + 0.5, ch - 2.2))
                .collect::<Vec<_>>(),
        );
    }
    inside.extend([ctr, cove, top]);
    let zt = ch - 1.0 + tt;
    // open ledger
    inside.push(bx(4.0, 8.4, -0.2, 2.2, zt - 0.1, zt + 0.6));
    // its spine ridge
    inside.push(bx(6.1, 6.3, -0.2, 2.2, zt + 0.4, zt + 0.8));
    inside.push(&lantern(cfg, 12.5, 0.8, zt + 7.0, 0.2) + &cyl(12.5, 0.8, zt - 0.1, 1.7, 0.4 + 0.1, cfg.seg(20)));
    // lantern on the counter: the hanging lantern's finial rests in a dish on the counter top
    // shelving along the back wall behind the counter
    inside.push(shelf_tiers(cfg, -2.0, ix, iy, f_));
    // customer side: barrel, a big coil, a small anchor leaning in the corner
    inside.push(barrel(cfg, -ix + 4.2, iy - 4.4, f_ - 0.1, 3.4, 9.0));
    inside.push(coil(cfg, -5.5, 7.2, f_ - 0.1, 3.0, 4));
    let ar = cfg.r_haft(0.6);
    let ya = -1.5;
    // shank
    inside.push(rod(v(-ix + 1.2, ya, f_ + 13.0), v(-ix + 2.4, ya, f_ + 0.6), ar, cfg.seg(12)));
    // stock
    inside.push(rod(v(-ix + 0.6, ya - 3.0, f_ + 11.5), v(-ix + 0.6, ya + 3.0, f_ + 11.5), ar, cfg.seg(12)));
    // crown and arms
    inside.push(hull(&[
        bx(-ix + 2.0, -ix + 3.4, ya - 4.0, ya + 4.0, f_ - 0.1, f_ + 0.9),
        bx(-ix + 2.0, -ix + 2.8, ya - 0.6, ya + 0.6, f_ + 3.4, f_ + 3.5),
    ]));
    // wall cleat
    inside.push(bx(-ix, -ix + 1.0, ya - 1.0, ya + 1.0, f_ + 10.0, f_ + 14.0));
    let shop = union(&[vec![body], inside].concat()).translate(0.0, dy, 0.0);
    // plot: plank walk to the door, barrels, coils, a crate with a float, a lobster pot
    let door_x = -9.0;
    let walk = bx(door_x - 5.5, door_x + 5.5, -G + 1.0, yf + 0.3, 0.0, SH + 0.4);
    let walk = diff(
        &walk,
        &[
            arange(door_x - 5.5 + 2.75, door_x + 5.5, 2.75)
                .into_iter()
                .map(|x| bx(x - 0.17, x + 0.17, -G, yf + 1.0, SH + 0.1, SH + 1.0))
                .collect::<Vec<_>>(),
            [-19.0, -11.5]
                .into_iter()
                .map(|y| bx(door_x - 6.0, door_x + 6.0, y - 0.17, y + 0.17, SH + 0.1, SH + 1.0))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let hb = 9.5;
    let mut yard = vec![
        barrel(cfg, 12.0, -11.0, SH - 0.1, 3.6, hb),
        barrel(cfg, 19.6, -14.0, SH - 0.1, 3.6, hb),
        coil(cfg, 12.0, -11.0, SH - 0.1 + hb - 0.3, 3.5, 2),
        coil(cfg, -19.6, -12.0, SH - 0.1, 3.8, 3),
        coil(cfg, -19.6, -12.0, SH - 0.1 + 2.6, 3.0, 2),
        coil(cfg, -19.0, -20.2, SH - 0.1, 3.2, 3),
        crate_box(cfg, 13.0, -20.8, SH - 0.1, 6.4, 8.0),
    ];
    yard.push(glass_float(cfg, 13.0, -20.8, SH - 0.1 + 6.4 * 0.85 - 0.2, 1.6));
    yard.push(lobster_pot(cfg, 8.0, 5.6, 5.0).rotate(0.0, 0.0, 90.0).translate(5.0, -19.8, SH - 0.1));
    let yard = union(&yard);
    let keep = union(&[
        bx(-w / 2.0 - 1.0, w / 2.0 + 1.0, yf - 1.0, 30.0, -1.0, 80.0),
        walk.clone(),
        yard.clone(),
        bx(8.0, 24.0, -25.0, -7.0, -1.0, 30.0),
        bx(-24.0, -14.5, -25.0, -7.0, -1.0, 30.0),
        bx(1.5, 8.0, -24.0, -15.0, -1.0, 30.0),
    ]);
    let plate = shingle_plate(cfg, G - 0.2, G - 0.2, &mut rng, &keep, None);
    let (roof, _) = gable_roof(
        cfg,
        w,
        d,
        hw,
        &mut Rng::new((seed + 1) as u64),
        45.0,
        "shingle",
        2.6,
        2.0,
        2.4,
        "plank",
        None,
        Some([-12.0, 4.0, 5.0]),
        3.0,
        None,
    );
    Ok(Built {
        pieces: vec![("shop", union(&[plate, walk, shop, yard])), ("roof", roof.translate(0.0, dy, 0.0))],
        info: Vec::new(),
    })
}

/// Wall bracket in face-local coords (u along the face, y < 0 outward) with a lantern hanging
/// from its arm: back plate, arm 4.4 mm out, a 45-degree brace under it.
fn wall_lantern(cfg: &Cfg, u: f64, z: f64) -> Manifold {
    let rh = cfg.r_haft(0.45);
    let aw = cfg.fdm_min(1.0, 1.1) / 2.0;
    let plate = bx(u - 0.8, u + 0.8, -0.6, 0.3, z - 3.6, z + 1.0);
    let arm = bx(u - aw, u + aw, -4.6, 0.3, z - 0.5, z + 0.5);
    let brace = rod(v(u, -0.2, z - 3.4), v(u, -3.2, z - 0.4), rh, cfg.seg(12));
    // FDM: 25% larger
    let lan = {
        let s = cfg.pick(1.0, 1.25);
        lantern(cfg, 0.0, 0.0, 0.0, 1.4).scale(s, s, s)
    }
    .translate(u, -3.9, z - 0.4);
    union(&[plate, arm, brace, lan])
}

/// Bracket arm off a wall (face-local, reaching 7.2 mm out) with a sign board hung perpendicular
/// to the wall; `emblem(xa, xb, yc, zc)` returns the relief for one board face between xa and xb.
fn hanging_sign(cfg: &Cfg, u: f64, z: f64, emblem: &dyn Fn(f64, f64, f64, f64) -> Manifold) -> Manifold {
    let rh = cfg.r_haft(0.5);
    let arm = bx(u - 0.6, u + 0.6, -7.2, 0.3, z - 0.6, z + 0.6);
    let brace = rod(v(u, -0.2, z - 4.5), v(u, -4.5, z - 0.3), rh, cfg.seg(24));
    let plate = bx(u - 1.6, u + 1.6, -0.6, 0.3, z - 5.5, z + 1.2);
    let hooks = [-6.2, -2.4].into_iter().map(|y| rod(v(u, y, z - 0.5), v(u, y, z - 2.4), rh, cfg.seg(24))).collect::<Vec<_>>();
    let board = bx(u - 0.6, u + 0.6, -6.9, -1.6, z - 8.6, z - 2.2);
    let rim = diff(&bx(u - 0.9, u + 0.9, -6.9, -1.6, z - 8.6, z - 2.2), &[bx(u - 2.0, u + 2.0, -6.3, -2.2, z - 8.0, z - 2.8)]);
    let mut rel = Vec::new();
    for s in [-1.0, 1.0] {
        let [xa, xb] = minmax(u + s * 0.6, u + s * 1.0);
        rel.push(emblem(xa, xb, -4.25, z - 5.4));
    }
    union(&[vec![arm, brace, plate, board, rim], hooks, rel].concat())
}

/// Stock anchor in relief on a sign face (plane YZ, relief between xa and xb): ring, stock,
/// shank, and curved arms with flukes. About 4.4 x 5.2 mm.
fn anchor_relief(cfg: &Cfg, xa: f64, xb: f64, yc: f64, zc: f64) -> Manifold {
    let sw = cfg.pick(0.7, 1.0);
    let shank = bx(xa, xb, yc - sw / 2.0, yc + sw / 2.0, zc - 2.2, zc + 1.9);
    let stock = bx(xa, xb, yc - 1.7, yc + 1.7, zc + 1.0, zc + 1.0 + sw);
    let ring = &cyl_x(yc, zc + 2.4, 0.75 + sw / 2.0, xa, xb, cfg.seg(16))
        - &cyl_x(yc, zc + 2.4, if !cfg.fdm { 0.45 } else { 0.3 }, xa - 1.0, xb + 1.0, cfg.seg(16));
    let ra = 1.9;
    let arms = &(&cyl_x(yc, zc - 0.3, ra, xa, xb, cfg.seg(32)) - &cyl_x(yc, zc - 0.3, ra - sw, xa - 1.0, xb + 1.0, cfg.seg(32)))
        ^ &bx(xa - 1.0, xb + 1.0, yc - 3.0, yc + 3.0, zc - 3.0, zc - 0.3);
    let fl = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            prism(
                &[[yc + s * (ra - sw - 0.2), zc - 0.5], [yc + s * (ra + 0.5), zc - 0.5], [yc + s * (ra - 0.2), zc + 0.7]],
                xa,
                xb,
            )
        })
        .collect::<Vec<_>>();
    union(&[vec![shank, stock, ring, arms], fl].concat())
}

/// Stepped shelving against a back wall (no overhangs): three tiers stepping back toward the wall,
/// stocked with kegs, rope coils, lanterns and boxes. y_wall is the inner face of the wall (+Y side).
fn shelf_tiers(cfg: &Cfg, x0: f64, x1: f64, y_wall: f64, z: f64) -> Manifold {
    // (depth from the wall, top height)
    let tiers = vec![[5.2, 6.0], [3.6, 12.0], [2.0, 18.0]];
    let mut parts = Vec::new();
    for [dep, ht] in tiers.iter().copied() {
        parts.push(bx(x0, x1, y_wall - dep, y_wall + 0.1, z - 0.1, z + ht));
    }
    // goods on each step
    let step_y = vec![[y_wall - 5.2, y_wall - 3.6], [y_wall - 3.6, y_wall - 2.0], [y_wall - 2.0, y_wall]];
    for (k, ([ya, yb], [_, ht])) in step_y.iter().copied().zip(tiers.iter().copied()).enumerate() {
        let yc = (ya + yb) / 2.0;
        let zt = z + ht;
        let mut xx = x0 + 1.6;
        while xx < x1 - 1.6 {
            let pick = (k as i64 + xx as i64) % 3;
            if pick == 0 {
                // keg
                parts.push(cyl(xx, yc, zt - 0.1, 0.75 * cfg.pick(1.0, 1.2), 2.4, cfg.seg(16)));
                xx += 2.6;
            } else if pick == 1 {
                // rope hank
                let mut hank = cyl(xx + 0.4, yc, zt - 0.1, 0.8, 1.4, cfg.seg(20));
                if !cfg.fdm {
                    hank = &hank - &cyl(xx + 0.4, yc, zt + 0.8, 0.3, 1.0, cfg.seg(12));
                }
                parts.push(hank);
                xx += 3.0;
            } else {
                // box
                parts.push(bx(xx - 0.7, xx + 0.7, yc - 0.7, yc + 0.7, zt - 0.1, zt + 1.6));
                xx += 2.2;
            }
        }
    }
    union(&parts)
}
