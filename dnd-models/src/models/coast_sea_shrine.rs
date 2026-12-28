//! Sea Shrine, 2x2. A rock outcrop rises from the sea with waves breaking against its foot; rock-cut
//! steps climb from the water on the west side. On the flat top stands a small whitewashed rubble
//! shrine with an arched doorway facing the sea, and in front of it, on a carved plinth, the statue of
//! a sea figure (original design: a hooded robed woman with a fish tail, holding a shell bowl).
//! Votive offerings lie round the plinth foot and on the altar inside: candles, bowls of coins and
//! fish, scallop and whelk shells and a glass float. Pieces: shrine (rock, shrine walls, statue) and
//! a removable 45-degree stone-slab gable roof.
use crate::geom::v;
use crate::kits::coast::{glass_float, rubble_walls};
use crate::kits::swamp::{WATER, water_plate};
use crate::kits::village::{FLOOR, G, Opening, T, at, bx, cone, cyl, cyl_y, diff, hull, make_room, rod, sphere, union};
use crate::kits::village_walls::{floor_flags, gable_roof};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// top of the rock outcrop
const SS_RZ: f64 = 10.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 267;
    let mut rng = Rng::new(seed as u64);
    let (hx, hy) = (G - 0.2, G - 0.2);
    let rz = SS_RZ;
    let plate = water_plate(cfg, 2.0, 2.0, &mut rng, &[], None, &[]);
    // outcrop: a sloping skirt under a flat top, with boulders round the edges
    let core = hull(&[bx(-21.0, 21.0, -7.0, 23.5, 0.0, rz), bx(-24.6, 24.6, -12.0, 24.8, 0.0, 2.0)]);
    let (w, d, hw) = (22.0, 16.0, 26.0);
    let (scx, scy) = (2.0, 13.5);
    // statue position
    let (sx, sy) = (-5.0, 0.0);
    let keep = union(&[
        bx(scx - w / 2.0 - 1.5, scx + w / 2.0 + 1.5, scy - d / 2.0 - 2.5, scy + d / 2.0 + 1.5, rz - 1.0, 60.0),
        bx(sx - 7.0, sx + 7.0, sy - 7.5, sy + 6.0, rz - 1.0, 60.0),
        bx(-25.0, -13.0, -25.0, 6.0, rz - 1.0, 60.0),
    ]);
    let mut rocks = Vec::new();
    let spots = vec![
        [-13.5, -6.0, -15.0, -7.0, 0.5, 7.0],
        [8.0, 24.6, -18.0, -6.0, 0.5, 9.0],
        [-4.0, 9.0, -15.0, -6.0, 0.5, 6.5],
        [16.0, 24.8, -8.0, 8.0, 0.5, 15.0],
        [17.0, 24.8, 8.0, 24.8, 0.5, 17.0],
        [-24.8, -15.0, 10.0, 24.8, 0.5, 14.0],
        [-16.0, -6.0, 19.5, 24.8, 0.5, 13.0],
        [12.5, 18.5, -3.0, 6.0, 6.0, 12.5],
    ];
    for [x0, x1, y0, y1, z0, z1] in spots.iter().copied() {
        let mut b = boulder(cfg, &mut rng, x0, x1, y0, y1, z0, z1, 7);
        if z1 > rz {
            b = &b - &keep;
        }
        rocks.push(b);
    }
    let mut rock = &union(&[vec![core], rocks].concat()) ^ &bx(-hx, hx, -hy, hy, 0.0, 40.0);
    // fissures across the rock top
    if !cfg.fdm {
        let mut fis = Vec::new();
        for [xa, ya, xb, yb] in [[-18.0_f64, 6.0, -11.0, 9.5], [6.5, -6.5, 14.0, 1.0], [-19.0, 20.0, -13.0, 15.0]] {
            let l = (xb - xa).hypot(yb - ya);
            fis.push(
                bx(0.0, l, -0.2, 0.2, rz - 0.4, rz + 1.0)
                    .rotate(0.0, 0.0, (yb - ya).atan2(xb - xa).to_degrees())
                    .translate(xa, ya, 0.0),
            );
        }
        rock = diff(&rock, &fis);
    }
    // rock-cut steps up the west side from the water to the top
    let rock = diff(
        &rock,
        &[
            bx(-26.0, -14.0, -26.0, -6.0, 8.0, 40.0),
            bx(-26.0, -14.0, -26.0, -11.0, 5.8, 40.0),
            bx(-26.0, -14.0, -26.0, -16.0, 3.6, 40.0),
        ],
    );
    let mut steps = union(&[
        bx(-23.0, -14.0, -21.0, -6.0, 0.0, 3.6),
        bx(-23.0, -14.0, -16.0, -6.0, 0.0, 5.8),
        bx(-23.0, -14.0, -11.0, -6.0, 0.0, 8.0),
    ]);
    if !cfg.fdm {
        steps = diff(
            &steps,
            &[[-16.0, 3.6], [-11.0, 5.8], [-6.0, 8.0]]
                .into_iter()
                .map(|[y, z]| bx(-23.5, -13.5, y - 0.15, y + 0.15, z - 0.3, z + 1.0))
                .collect::<Vec<_>>(),
        );
    }
    // waves: crests rolling in from the front and foam where they break on the rock
    let s = sphere(1.0, cfg.seg(16));
    let mut waves = Vec::new();
    for [x0, x1, y, hgt] in [[-20.0, 18.0, -22.5, 1.1], [-10.0, 6.0, -18.8, 0.9], [10.0, 22.0, -21.0, 1.0]] {
        waves.push(hull(&[
            s.scale(1.6, 1.6, hgt).translate(x0, y, WATER - 0.2),
            s.scale(1.6, 1.6, hgt).translate(x1, y, WATER - 0.2),
            s.scale(1.0, 0.8, hgt * 0.9).translate((x0 + x1) / 2.0, y - 1.0, WATER + hgt * 0.6),
        ]));
    }
    for [x, y] in [[-5.0, -15.6], [2.0, -16.2], [9.0, -18.8], [14.0, -19.2], [20.0, -18.6], [-12.0, -13.8], [23.0, -9.5]] {
        for _ in 0..3 {
            let r = rng.uniform(0.9, 1.5);
            waves.push(s.scale(r, r, r * 0.8).translate(x + rng.uniform(-1.5, 1.5), y + rng.uniform(-1.0, 1.0), WATER + 0.2));
        }
    }
    let waves = &union(&waves) ^ &bx(-hx + 0.8, hx - 0.8, -hy + 0.8, hy - 0.8, 0.0, 20.0);
    // the shrine: whitewashed rubble walls, arched doorway to the sea, altar with offerings
    let faces = vec![
        ("front", vec![Opening { kind: "arch_door", u: 0.0, z0: FLOOR, w: 12.0, h: 23.0, ..Default::default() }]),
        ("right", vec![Opening { kind: "round", u: 0.0, z0: 13.0, w: 5.0, h: 5.0, ..Default::default() }]),
        ("left", vec![Opening { kind: "round", u: 0.0, z0: 13.0, w: 5.0, h: 5.0, ..Default::default() }]),
    ];
    let shrine = &rubble_walls(cfg, w, d, hw, &faces, &mut rng, 2.4, 2.0) - &floor_flags(w, d, FLOOR, &mut rng, 2.4, 5.0);
    let iy = d / 2.0 - T;
    let f = FLOOR;
    let mut altar =
        vec![bx(-6.0, 6.0, iy - 4.5, iy + 0.1, f - 0.1, f + 7.0), bx(-6.8, 6.8, iy - 5.2, iy + 0.1, f + 7.0, f + 8.0)];
    let za = f + 8.0;
    altar.extend([
        candle(cfg, -5.4, iy - 3.8, za, 3.2),
        candle(cfg, 5.4, iy - 3.8, za, 2.6),
        candle(cfg, -4.4, iy - 1.6, za, 2.2),
        bowl(cfg, -1.8, iy - 2.4, za, 1.8, "coins"),
        bowl(cfg, 2.4, iy - 2.6, za, 1.8, "fish"),
        scallop(cfg, 4.6, iy - 1.0, za, 15.0, 1.5),
    ]);
    // carved wave relief on the back wall above the altar
    let mut relief = Vec::new();
    for u in [-4.0, 0.0, 4.0] {
        let ring = &cyl_y(u, f + 15.0, 2.0, iy - cfg.pick(0.6, 1.1), iy + 0.1, cfg.seg(32))
            - &cyl_y(u, f + 15.0, 2.0 - cfg.pick(0.8, 1.4), iy - 1.0, iy + 1.0, cfg.seg(32));
        relief.push(&ring ^ &bx(u - 2.1, u + 2.1, iy - 1.0, iy + 1.0, f + 15.0, f + 18.0));
    }
    let shrine = union(&[vec![shrine.clone()], altar, relief].concat()).translate(scx, scy, rz);
    let (statue, _) = sea_figure(cfg);
    let statue = statue.translate(sx, sy, rz - 0.1);
    // offerings round the plinth foot and by the steps
    let off = vec![
        candle(cfg, sx - 6.0, sy - 3.4, rz, 2.6),
        candle(cfg, sx - 6.6, sy + 0.8, rz, 1.8),
        candle(cfg, sx + 6.0, sy - 3.6, rz, 3.0),
        bowl(cfg, sx + 6.4, sy + 0.6, rz, 1.7, "coins"),
        bowl(cfg, sx + 1.4, sy - 5.6, rz, 1.5, "fish"),
        scallop(cfg, sx - 3.2, sy - 5.6, rz, -20.0, 1.9),
        scallop(cfg, sx + 5.6, sy - 5.4, rz, 25.0, 1.6),
        whelk(cfg, sx + 6.6, sy + 3.6, rz, 30.0, 3.4),
        whelk(cfg, sx - 7.0, sy + 3.8, rz, 160.0, 3.0),
        if !cfg.fdm {
            glass_float(cfg, sx + 10.5, sy - 3.0, rz - 0.1, 1.5)
        } else {
            whelk(cfg, sx + 10.5, sy - 3.0, rz, 70.0, 3.4)
        },
        scallop(cfg, -18.0, -13.4, 5.8, 40.0, 1.5),
        whelk(cfg, -20.0, -18.6, 3.6, -30.0, 2.8),
    ];
    let base = union(&[vec![plate, rock, steps, waves, shrine, statue], off].concat());
    let (roof, _) =
        gable_roof(cfg, w, d, hw, &mut Rng::new((seed + 1) as u64), 45.0, "slate", 2.6, 2.0, 2.4, "stone", None, None, 3.0, None);
    let mut pieces = vec![("shrine", base), ("roof", roof.translate(scx, scy, rz))];
    make_room(&mut pieces, "shrine", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Scallop shell lying flat on a surface at z, hinge toward -Y before the yaw a: a low fan with
/// radial ribs (resin) and two small ears at the hinge.
fn scallop(cfg: &Cfg, x: f64, y: f64, z: f64, a: f64, r: f64) -> Manifold {
    let h = cfg.pick(0.7, 1.0);
    let fan = &cone(0.0, 0.0, 0.0, r, r * 0.75, h, cfg.seg(32)) ^ &bx(-r, r, -0.4, r, -1.0, 2.0);
    let fan = hull(&[fan.clone(), bx(-0.5, 0.5, -0.9, -0.4, 0.0, h * 0.8)]);
    let mut parts = vec![fan.clone(), bx(-1.1, 1.1, -1.0, -0.3, 0.0, h * 0.7)];
    if !cfg.fdm {
        let ribs = (-60..61)
            .step_by(20)
            .map(|ang| bx(-0.12, 0.12, 0.2, r + 0.2, h - 0.25, h + 1.0).rotate(0.0, 0.0, ang as f64))
            .collect::<Vec<_>>();
        parts[0] = diff(&fan, &ribs);
    }
    union(&parts).rotate(0.0, 0.0, a).translate(x, y, z - 0.05)
}

/// Whelk shell lying on its side at z, spire toward +X before the yaw a: a swollen body whorl
/// tapering to a stepped spire.
fn whelk(cfg: &Cfg, x: f64, y: f64, z: f64, a: f64, l: f64) -> Manifold {
    let s = sphere(1.0, cfg.seg(16));
    let r = l * 0.32;
    let body = s.scale(r * 1.2, r, r * 0.9).translate(0.0, 0.0, r * 0.85);
    let spire = [0.75, 0.5]
        .into_iter()
        .map(|k| s.scale(r * k, r * k, r * k * 0.9).translate(l * 0.18 + (1.0 - k) * l * 0.6, 0.0, r * 0.85))
        .collect::<Vec<_>>();
    let tip = cone(0.0, 0.0, 0.0, cfg.pick(0.55, 0.65), cfg.pick(0.3, 0.5), l * 0.35, cfg.seg(12))
        .rotate(0.0, 90.0, 0.0)
        .translate(l * 0.45, 0.0, r * 0.85);
    union(&[vec![body, tip], spire].concat()).rotate(0.0, 0.0, a).translate(x, y, z - 0.1)
}

/// Votive candle on a drip of wax, with a flame bead.
fn candle(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64) -> Manifold {
    let r = cfg.pick(0.7, 0.8);
    union(&[
        cone(x, y, z - 0.1, r + 0.5, r, 0.5, cfg.seg(16)),
        cyl(x, y, z, r, h, cfg.seg(16)),
        sphere(1.0, cfg.seg(12)).scale(0.45 * cfg.pick(1.0, 1.2), 0.45 * cfg.pick(1.0, 1.2), 0.8).translate(x, y, z + h + 0.55),
    ])
}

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
    } else if fill == "fish" {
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
    union(&parts)
}

/// Rough rock: convex hull of n jittered flattened spheres inside the given box.
fn boulder(cfg: &Cfg, rng: &mut Rng, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64, n: i64) -> Manifold {
    let s = sphere(1.0, cfg.seg(16));
    let mut pts = Vec::new();
    for _ in 0..n {
        let (rx, ry) = (rng.uniform(2.0, 4.0), rng.uniform(2.0, 4.0));
        let rz = rng.uniform(1.6, 3.0);
        let (cx, cy) = (rng.uniform(x0 + rx, (x0 + rx).max(x1 - rx)), rng.uniform(y0 + ry, (y0 + ry).max(y1 - ry)));
        let cz = rng.uniform(z0 + rz, (z0 + rz).max(z1 - rz));
        pts.push(s.scale(rx, ry, rz).translate(cx, cy, cz));
    }
    hull(&pts)
}

/// Original statue of a sea figure, standing at z = 0 on its plinth (top at 5 mm), facing -Y: a
/// hooded, robed woman whose robe hem breaks into three wave crests and whose fish tail coils from
/// behind the robe round the plinth top to a forked fluke at her feet. She holds a scallop-shell bowl
/// at her breast in both hands; a fan crest of five fin rays rises behind her hood. Returns
/// (statue, top_z).
fn sea_figure(cfg: &Cfg) -> (Manifold, f64) {
    let s = sphere(1.0, cfg.seg(32));
    let pl = bx(-4.4, 4.4, -4.4, 4.4, 0.0, 4.2);
    let mut pl = union(&[pl.clone(), bx(-4.9, 4.9, -4.9, 4.9, 4.0, 5.0), bx(-4.9, 4.9, -4.9, 4.9, 0.0, 1.0)]);
    // carved wave band on the plinth front
    if !cfg.fdm {
        pl = diff(&pl, &[-2.6, 0.0, 2.6].into_iter().map(|u| cyl_y(u, 1.9, 1.0, -6.0, -4.1, cfg.seg(16))).collect::<Vec<_>>());
    }
    let z0 = 5.0;
    let hem = cyl(0.0, 0.3, z0 - 0.1, 1.0, 0.1, cfg.seg(40)).scale(3.0, 2.4, 1.0);
    let waist = cyl(0.0, 0.3, z0 + 8.0, 1.0, 0.1, cfg.seg(40)).scale(1.9, 1.5, 1.0);
    let shoulders = cyl(0.0, 0.3, z0 + 13.0, 1.0, 0.1, cfg.seg(40)).scale(2.4, 1.6, 1.0);
    let robe = union(&[hull(&[hem, waist.clone()]), hull(&[waist, shoulders])]);
    let mut crests = Vec::new();
    // wave crests breaking at the hem
    for ang in [-50.0_f64, 0.0, 50.0] {
        let a = (ang - 90.0).to_radians();
        let (cx, cy) = (2.9 * a.cos(), 0.3 + 2.3 * a.sin());
        crests.push(hull(&[
            s.scale(1.3, 1.0, 1.2).translate(cx, cy, z0 + 1.0),
            s.scale(0.8, 0.7, 0.7).translate(cx * 1.15, cy * 1.15 - 0.2, z0 + 2.6),
        ]));
    }
    // fish tail: from behind the robe round the plinth top to a forked fluke at the front right
    let mut tail = Vec::new();
    let pts = vec![
        [0.0, 2.2, z0 + 3.0, 1.9],
        [2.4, 2.6, z0 + 1.4, 1.6],
        [3.6, 1.0, z0 + 0.8, 1.3],
        [3.7, -1.4, z0 + 0.7, 1.05],
        [2.9, -3.0, z0 + 0.6, cfg.pick(0.85, 0.95)],
    ];
    for ([xa, ya, za, ra], [xb, yb, zb, rb]) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
        tail.push(hull(&[s.scale(ra, ra, ra * 0.7).translate(xa, ya, za), s.scale(rb, rb, rb * 0.7).translate(xb, yb, zb)]));
    }
    let tf = cfg.pick(0.7, 1.0);
    let [xe, ye, ze, _] = pts[pts.len() - 1];
    for sx in [-1.0, 1.0] {
        tail.push(hull(&[
            s.scale(0.6, 0.6, tf / 2.0).translate(xe, ye, ze),
            s.scale(0.9, 0.5, tf / 2.0).translate(xe - 1.4 + sx * 1.6, ye - 1.6 - sx * 0.4, ze + 0.2),
        ]));
    }
    let head = s.scale(1.8, 1.8, 2.0).translate(0.0, 0.0, z0 + 15.4);
    let neck = cyl(0.0, 0.2, z0 + 12.6, 1.0, 1.5, cfg.seg(24));
    let hood = &(&s.scale(2.3, 2.2, 2.4).translate(0.0, 0.5, z0 + 15.6)
        - &s.scale(2.0, 2.2, 2.1).translate(0.0, -0.9, z0 + 15.3))
        ^ &bx(-4.0, 4.0, -1.1, 4.0, z0 + 12.4, z0 + 19.0);
    // brow line
    let face = if !cfg.fdm { Some(bx(-1.0, 1.0, -2.5, -1.6, z0 + 15.1, z0 + 15.5)) } else { None };
    let mut fins = Vec::new();
    // fan crest of fin rays behind the hood
    for k in 0..5 {
        let ang = (-56.0 + (28 * k) as f64).to_radians();
        let a = v(0.0, 1.6, z0 + 16.0);
        let b = v(3.6 * ang.sin(), 2.2, z0 + 16.0 + 3.8 * ang.cos());
        fins.push(rod(a, b, cfg.pick(0.55, 0.6), cfg.seg(12)));
    }
    let web = hull(
        &[
            vec![v(0.0, 1.9, z0 + 16.0)],
            (0..5)
                .map(|k| {
                    v(
                        2.8 * (-56.0 + (28 * k) as f64).to_radians().sin(),
                        2.1,
                        z0 + 16.0 + 3.0 * (-56.0 + (28 * k) as f64).to_radians().cos(),
                    )
                })
                .collect::<Vec<_>>(),
        ]
        .concat()
        .into_iter()
        .map(|p| at(&sphere(1.0, cfg.seg(12)).scale(0.4, cfg.pick(0.35, 0.5), 0.4), p))
        .collect::<Vec<_>>(),
    );
    let ar = cfg.pick(0.75, 0.85);
    let mut arms = Vec::new();
    for sx in [-1.0, 1.0] {
        let (sh, el, hd) = (v(sx * 2.3, 0.3, z0 + 12.4), v(sx * 2.7, -0.9, z0 + 9.4), v(sx * 0.9, -2.0, z0 + 10.6));
        arms.extend([rod(sh, el, ar, cfg.seg(16)), rod(el, hd, ar, cfg.seg(16)), at(&sphere(ar, cfg.seg(16)), el)]);
    }
    let bw = cfg.pick(0.6, 0.9);
    let mut bowl = &(&s.scale(2.0, 1.6, 1.3).translate(0.0, -2.4, z0 + 11.4)
        - &s.scale(2.0 - bw, 1.6 - bw, 1.3).translate(0.0, -2.4, z0 + 11.9))
        ^ &bx(-3.0, 3.0, -5.0, 0.0, z0 + 10.0, z0 + 11.6);
    if !cfg.fdm {
        bowl = diff(
            &bowl,
            &[-50.0, -25.0, 0.0, 25.0, 50.0]
                .into_iter()
                .map(|ang| bx(-0.1, 0.1, -5.0, -2.2, z0 + 10.0, z0 + 11.0).rotate(0.0, 0.0, ang).translate(0.0, -2.4, 0.0))
                .collect::<Vec<_>>(),
        );
    }
    let parts = [vec![pl, robe, head, neck, hood, bowl, web], crests, tail, fins, arms].concat();
    let mut statue = union(&parts);
    if let Some(face) = &face {
        statue = &statue - face;
    }
    (statue, z0 + 20.0)
}
