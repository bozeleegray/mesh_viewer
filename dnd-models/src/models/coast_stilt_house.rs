//! Stilt House, 2x2. A clapboard fisher's house on a plank platform carried by six log piles
//! standing in the harbor water. The platform runs out in front of the house as a veranda with a pole
//! handrail; a ladder drops from the veranda's west end to the water, where a rowing boat lies moored
//! to the ladder foot. On the veranda: lobster pots, a rope coil and a barrel; a net with cork floats
//! hangs on the house front. Inside: a bed, a table with a stool, a sea chest and a stove. Pieces:
//! base (water, piles, braces, ladder, boat), house (platform, veranda and walls; it seats on
//! locating pins on the pile tops) and a removable 45-degree tarred-shingle gable roof.
use crate::kits::coast::{lobster_pot, pot_stack, rowing_boat, wall_net};
use crate::kits::swamp::{WATER, barrel, coil, cross_brace, footing, handrail, plank_platform, round_pile, table, water_plate};
use crate::kits::village::{FLOOR, G, Opening, T, bx, cone, cyl, cyl_x, hull, on_face, sphere, union};
use crate::kits::village_props::{ladder, walks_rope};
use crate::kits::village_walls::{floorboards, gable_roof, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Small offering bowl at z; fill: 'coins' (a heap of discs) or 'fish' (a small fish across it).
fn bowl(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, fill: &'static str) -> Manifold {
    let wt = cfg.pick(0.6, 1.4);
    let mut b = cone(x, y, z - 0.05, r * 0.6, r, 1.4, cfg.seg(24));
    // FDM: a solid bowl, its contents heaped on top
    if !cfg.fdm {
        b = &b - &cone(x, y, z + 0.6, r * 0.6 - 0.2, r - wt, 2.0, cfg.seg(24));
    }
    let mut parts = vec![b];
    if fill == "coins" {
        parts.push(sphere(1.0, cfg.seg(16)).scale(r - wt, r - wt, 0.7).translate(x, y, z + 0.9));
        for k in 0..3 {
            let ang = 2.0 * PI * k as f64 / 3.0;
            parts.push(cyl(x + 0.6 * ang.cos(), y + 0.6 * ang.sin(), z + 1.2 + 0.25 * k as f64, 0.75, 0.4, cfg.seg(16)));
        }
    } else {
        if fill == "fish" {
            let s = sphere(1.0, cfg.seg(16));
            parts.push(hull(&[
                s.scale(1.6, 0.7, 0.7).translate(x, y, z + 1.4),
                s.scale(0.3, 0.3, 0.3).translate(x + 2.2, y, z + 1.4),
            ]));
            parts.push(hull(&[
                s.scale(0.3, 0.3, 0.3).translate(x + 2.2, y, z + 1.4),
                s.scale(0.3, cfg.pick(0.3, 0.5), 0.6).translate(x + 3.0, y, z + 1.9),
                s.scale(0.3, cfg.pick(0.3, 0.5), 0.6).translate(x + 3.0, y, z + 0.9),
            ]));
        }
    }
    union(&parts)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(268);
    let (pw, pd, pcy) = (44.0, 42.0, 1.5);
    let z_p = 18.0;
    let pr = 2.0;
    let pile_xy = {
        let mut o = Vec::new();
        for y in [-16.0, 19.0] {
            for x in [-18.0, 0.0, 18.0] {
                o.push([x, y]);
            }
        }
        o
    };
    let joists = [-17.5, 0.0, 17.5];
    let (w, d, hw) = (34.0, 22.0, 36.0);
    let hcy = pcy + pd / 2.0 - d / 2.0 - 1.0;
    let y_front = pcy - pd / 2.0;
    let plate =
        water_plate(cfg, 2.0, 2.0, &mut rng, &pile_xy.iter().copied().map(|[x, y]| [x, y, pr]).collect::<Vec<_>>(), None, &[]);
    let piles = pile_xy.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, z_p, pr, &mut rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, pr, &mut rng, "stone")).collect::<Vec<_>>();
    let mut braces = Vec::new();
    for y in [-16.0, 19.0] {
        braces.push(cross_brace(cfg, [-18.0, y], [0.0, y], 5.0, 14.0, pr, true));
        braces.push(cross_brace(cfg, [0.0, y], [18.0, y], 5.0, 14.0, pr, true));
    }
    for x in [-18.0, 18.0] {
        braces.push(cross_brace(cfg, [x, -16.0], [x, 19.0], 5.0, 14.0, pr, false));
    }
    let lad_x = -13.0;
    let plat_top = z_p + cfg.pick(2.4, 2.8) + 1.8;
    let lad = ladder(cfg, [lad_x, y_front - 3.6, WATER - 0.5], [lad_x, y_front - 1.4, plat_top - 0.2], 6.5, 7, 0.65, 0.5, 2.5);
    let boat = rowing_boat(cfg, 16.0, 6.4, 3.4, true).translate(2.0, -21.8, WATER - 0.9);
    let rope =
        walks_rope(cfg, [lad_x + 3.25, -22.6, WATER + 4.0], [-5.4, -21.8, WATER - 0.9 + 3.4 + 0.1], 0.6, cfg.r_haft(0.45), 2.5);
    let (hx_, hy_) = (G - 0.05, G - 0.05);
    let base = &union(&[vec![plate, lad, boat, rope], piles, feet, braces].concat()) ^ &bx(-hx_, hx_, -hy_, hy_, -1.0, 100.0);
    let (plat, z_top) = plank_platform(cfg, pw, pd, z_p, &mut rng, &joists, &pile_xy, 3.0, 0.0, pcy, 2.4, true);
    let faces = [
        (
            "front",
            vec![
                Opening { kind: "door", u: -7.0, z0: FLOOR, w: 12.0, h: 30.0, ..Opening::default() },
                Opening { kind: "window", u: 9.0, z0: 15.0, w: 8.0, h: 9.0, ..Opening::default() },
            ],
        ),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 15.0, w: 7.0, h: 8.0, ..Opening::default() }]),
        ("back", vec![Opening { kind: "window", u: -6.0, z0: 15.0, w: 8.0, h: 8.0, shutters: false, ..Opening::default() }]),
        ("left", vec![Opening { kind: "window", u: 0.0, z0: 15.0, w: 6.0, h: 8.0, shutters: false, ..Opening::default() }]),
    ];
    let body = &walls(cfg, w, d, hw, &faces, "plank", &mut rng, 0.0, 0.0, T, FLOOR) - &floorboards(w, d, FLOOR, T, 3.0);
    let body = &body + &on_face(&wall_net(cfg, 1.0, 14.5, 4.0, 13.0, &mut rng, true), "front", w, d);
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let f = FLOOR;
    let mut inner = Vec::new();
    // bed in the north-east corner
    let bx_ = ix - 10.0;
    inner.push(bx(bx_, ix, iy - 15.0, iy, f - 0.1, f + 4.0));
    inner.push(bx(ix - 1.4, ix, iy - 15.0, iy, f - 0.1, f + 8.0));
    inner.push(hull(&[
        bx(bx_ + 0.4, ix - 1.8, iy - 14.6, iy - 0.4, f + 3.9, f + 4.9),
        bx(bx_ + 0.8, ix - 2.2, iy - 14.2, iy - 0.8, f + 5.3, f + 5.4),
    ]));
    inner.push(table(cfg, -ix + 1.0, -ix + 10.0, iy - 7.0, iy - 0.6, f - 0.05, 8.0));
    // stool
    inner.push(cyl(-ix + 5.5, iy - 10.0, f - 0.1, 1.6, 5.0, cfg.seg(24)));
    inner.extend([bowl(cfg, -ix + 4.0, iy - 3.5, f + 7.95, 1.4, "fish")]);
    // sea chest
    let cx0 = -2.0;
    inner.push(bx(cx0, cx0 + 7.0, iy - 4.6, iy - 0.2, f - 0.1, f + 3.6));
    inner.push(
        &cyl_x(iy - 2.4, f + 3.6, 2.2, cx0, cx0 + 7.0, cfg.seg(24)) ^ &bx(cx0, cx0 + 7.0, iy - 4.6, iy - 0.2, f + 3.5, f + 7.0),
    );
    // iron stove with a flue
    let (sx0, sy0) = (ix - 4.5, -iy + 4.5);
    inner.push(bx(sx0 - 3.0, sx0 + 3.0, sy0 - 3.0, sy0 + 3.0, f - 0.1, f + 6.0));
    inner.push(bx(sx0 - 3.4, sx0 + 3.4, sy0 - 3.4, sy0 + 3.4, f + 6.0, f + 7.0));
    inner.push(cyl(sx0 + 1.0, sy0 + 1.0, f + 6.9, 1.1, hw - f - 7.0 - 1.0, cfg.seg(20)));
    inner.push(barrel(cfg, -ix + 3.0, -iy + 3.0, f - 0.05, 2.2, 4.8));
    let house = union(&[vec![body], inner].concat()).translate(0.0, hcy, z_top);
    // veranda gear and rail
    let yv = y_front + 0.9;
    let rail = handrail(
        cfg,
        &[
            [-w / 2.0 + 0.5, hcy - d / 2.0 - 0.5],
            [-pw / 2.0 + 1.0, hcy - d / 2.0 - 0.5],
            [-pw / 2.0 + 1.0, yv],
            [lad_x - 4.5, yv],
        ],
        z_top,
        8.0,
        0.7,
        0.55,
        7.0,
        true,
    );
    let rail2 = handrail(
        cfg,
        &[[lad_x + 4.5, yv], [pw / 2.0 - 1.0, yv], [pw / 2.0 - 1.0, hcy - d / 2.0 - 0.5], [w / 2.0 - 0.5, hcy - d / 2.0 - 0.5]],
        z_top,
        8.0,
        0.7,
        0.55,
        7.0,
        true,
    );
    let gear = vec![
        pot_stack(cfg, 12.0, -12.0, 90.0, z_top),
        coil(cfg, -2.0, -15.5, z_top - 0.1, 2.8, 3),
        barrel(cfg, -17.5, -6.0, z_top - 0.05, 2.4, 5.2),
        lobster_pot(cfg, 7.0, 5.0, 4.6).rotate(0.0, 0.0, 15.0).translate(-15.0, -12.5, z_top - 0.1),
    ];
    let house = union(&[vec![plat, house.clone(), rail, rail2], gear].concat());
    let (roof, _) =
        gable_roof(cfg, w, d, hw, &mut Rng::new(268 + 1), 45.0, "shingle", 2.6, 2.0, T, "plank", None, None, 3.0, None);
    let roof = roof.translate(0.0, hcy, z_top);
    Ok(Built { pieces: vec![("base", base), ("house", house), ("roof", roof)], info: Vec::new() })
}
