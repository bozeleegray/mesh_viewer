//! Desert Oasis Town (#272): Fortified Tower House (#284, `desert_kasbah_tower`, 2x2), built on the shared
//! desert kit (dnd-models/src/kits/desert.rs, #466).
//!
//! A tall mud-brick tower house whose walls lean inwards as they rise (34 mm square at the sand, 29.2 mm at
//! the 74 mm wall top), with an engaged square turret on each corner that tapers faster than the walls and
//! rises 12 mm above them. The upper story and the turret heads carry recessed brick patterns: a band of
//! lozenges with a saw-tooth course above it on each wall, columns of lozenges and blind pointed niches on
//! the turrets. Small windows with palm-log lintels, palm-trunk beam ends at the upper floor, patches of
//! bare brick, and a 31 mm pointed doorway at the front.
//!
//! Three prints: base (sand plate and ground story, open at the top), upper (the upper story with its own
//! floor, which locates on a lip round the ground-story wall top) and roof (flat walkable roof with a
//! stepped parapet, a hatch and the crenellated turret heads; it locates on a lip round the upper wall top).
//! Every lid prints flat on its underside; the lip grooves have 45-degree peaked roofs.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{v, M3, V3};
use crate::kits::desert::{
    basket, batter_xf, cushion, frustum_rr, hatch, heap, lip, lip_gap, low_table, open_sack, palm_lintel, pebbles, rbox, rug,
    rug_stack, shelf, vigas, wall_lamp, wall_rug, FR,
};
use crate::kits::village::{arange, bx, cyl, diff, hull, jar, prism_on, rod, sphere, union, Opening, G, T};
use crate::kits::village_masonry::brick_patches;
use crate::kits::village_props::ladder;
use crate::kits::village_terrain::sand_plate;
use crate::kits::village_walls::{opening_cut, opening_dress};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// sand plate top
const PH: f64 = 2.0;
/// outer half-size at the plate and at the wall top
const HB: f64 = 17.0;
/// wall batter, mm per mm
const K: f64 = 0.033333333333;
/// wall top (roof split)
const ZT: f64 = 74.0;
/// turret center sits this far inside the wall's outer corner line
const TOFF: f64 = 0.8;
/// turret half-size at the plate and at the turret top
const TT0: f64 = 5.4;
/// turret's own batter
const KT: f64 = 0.014285714286;
/// story split (base | upper)
const Z1: f64 = 40.0;
/// ground floor slab thickness
const FL: f64 = 1.6;
/// upper floor slab: thick enough to keep the lip groove in its underside closed
const FLU: f64 = 3.2;
/// prism (u, z) profile extruded along y
const AXZ: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]);
/// turret top
const ZTT: f64 = 86.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(284);
    Ok(Built {
        pieces: vec![("base", base(cfg, &mut rng)), ("upper", upper(cfg, &mut rng)), ("roof", roof(cfg))],
        info: Vec::new(),
    })
}

fn h(z: f64) -> f64 {
    HB - K * (z - PH)
}

/// Turret center offset from the axis (both x and y) at height z.
fn tc(z: f64) -> f64 {
    h(z) - TOFF
}

fn tt(z: f64) -> f64 {
    TT0 - KT * (z - PH)
}

/// Solid turret shaft at corner (sx, sy) between z0 and z1.
fn turret(cfg: &Cfg, sx: f64, sy: f64, z0: f64, z1: f64) -> Manifold {
    let sec = |z: f64| -> Manifold {
        let (c, t) = (tc(z), tt(z));
        rbox(cfg, sx * c - t, sx * c + t, sy * c - t, sy * c + t, z, z + 0.01, 1.0)
    };
    hull(&[sec(z0), sec(z1 - 0.01)])
}

/// Wall shell (main body and turrets) between z0 and z1, before the cavity is cut.
fn shell(cfg: &Cfg, z0: f64, z1: f64) -> Manifold {
    let body = frustum_rr(cfg, h(z0), h(z1), 1.6 - 0.6 * (z0 - PH) / (ZT - PH), 1.6 - 0.6 * (z1 - PH) / (ZT - PH), z0, z1);
    union(
        &[vec![body], {
            let mut list = Vec::new();
            for sx in [-1.0, 1.0] {
                for sy in [-1.0, 1.0] {
                    list.push(turret(cfg, sx, sy, z0, z1));
                }
            }
            list
        }]
        .concat(),
    )
}

/// Small window: (cut, dressing) face-local - a palm-log lintel and a sill.
fn window(u_: f64, z0: f64, w: f64, h: f64) -> [Manifold; 2] {
    let cut = bx(u_ - w / 2.0, u_ + w / 2.0, -3.0, T + 3.0, z0, z0 + h);
    let sill = bx(u_ - w / 2.0 - 0.9, u_ + w / 2.0 + 0.9, -1.0, 0.6, z0 - 1.0, z0);
    let lint = palm_lintel(u_, z0 + h + 1.7, w - 3.0);
    [cut, union(&[sill, lint])]
}

fn depth(cfg: &Cfg) -> f64 {
    cfg.pick(0.7, 0.9)
}

/// Recessed horizontal line bounding a pattern band.
fn fillet(cfg: &Cfg, u0: f64, u1: f64, z: f64) -> Manifold {
    let hw = cfg.pick(0.35, 0.5);
    bx(u0, u1, -1.0, depth(cfg), z - hw, z + hw)
}

fn diamond(cfg: &Cfg, u: f64, zc: f64, a: f64) -> Manifold {
    let d = depth(cfg);
    prism_on(&[[u - a, zc], [u, zc - a], [u + a, zc], [u, zc + a]], -1.0, d, AXZ, V3::splat(0.0))
}

/// Saw-tooth course: upward triangles recessed between u0 and u1, base on z0.
fn teeth(cfg: &Cfg, u0: f64, u1: f64, z0: f64, hgt: f64, pitch: f64) -> Manifold {
    let d = depth(cfg);
    let mut out: Vec<Manifold> = Vec::new();
    let n = (((u1 - u0) / pitch).floor() as i64).max(1);
    let w = (u1 - u0) / n as f64;
    for k in 0..n {
        let a = u0 + k as f64 * w;
        out.push(prism_on(&[[a + 0.35, z0], [a + w - 0.35, z0], [a + w / 2.0, z0 + hgt]], -1.0, d, AXZ, V3::splat(0.0)));
    }
    union(&out)
}

/// Upper-story wall band between the turrets: fillets at 59 and 70.4, a row of lozenges and a
/// saw-tooth course above it.
fn wall_band(cfg: &Cfg, half_u: f64) -> Manifold {
    let [a, pitch] = cfg.choose([1.5, 3.8], [1.5, 4.2]);
    let n = (2.0 * half_u / pitch).floor() as i64;
    let us = (0..n).map(|k| (-(n as f64 - 1.0) / 2.0 + k as f64) * pitch).collect::<Vec<_>>();
    let mut cuts = vec![fillet(cfg, -half_u, half_u, 59.0), fillet(cfg, -half_u, half_u, 70.4)];
    for u_ in us.iter().copied() {
        cuts.push(diamond(cfg, u_, 62.0, a));
    }
    cuts.push(teeth(cfg, -half_u, half_u, 64.6, 2.6, pitch));
    for u_ in us[..us.len() - 1].iter().copied() {
        cuts.push(diamond(cfg, u_ + pitch / 2.0, 68.4, if !cfg.fdm { 0.9 } else { 1.1 }));
    }
    union(&cuts)
}

fn wall_xf(m: &Manifold, turn: f64) -> Manifold {
    batter_xf(m, HB, K, PH, turn)
}

/// Openings, beam ends, brick patches and pattern cuts for one story: (adds, cuts), world coords.
fn faces(cfg: &Cfg, rng: &mut Rng, z1: f64, storey: f64) -> [Vec<Manifold>; 2] {
    let (mut adds, mut cuts) = (Vec::new(), Vec::new());
    for turn in [0.0, 90.0, 180.0, 270.0] {
        let (mut a, mut c) = (Vec::new(), Vec::new());
        let mut avoid: Vec<[f64; 4]> = Vec::new();
        if storey == 0.0 {
            if turn == 0.0 {
                let o = Opening { kind: "pointed_door", u: 0.0, z0: PH + FL, w: 10.0, h: 31.0, ..Opening::default() };
                c.push(opening_cut(cfg, &o, T));
                a.extend([opening_dress(cfg, &o, "adobe", T), bx(-6.4, 6.4, -1.8, 0.5, PH - 0.1, PH + FL)]);
                avoid.push([-7.5, 7.5, 0.0, PH + FL + 34.0]);
            } else {
                let [wc, wa] = window(if turn != 180.0 { -3.0 } else { 4.0 }, 22.0, 2.8, 4.6);
                c.push(wc.clone());
                a.push(wa.clone());
                avoid.push([-6.5, 7.5, 19.0, 30.0]);
            }
            a.push(brick_patches(cfg, 18.0, PH + 4.0, z1 - 4.0, rng, 2, &avoid));
        } else {
            for u in [-4.6, 4.6] {
                let [wc, wa] = window(u, 47.0, 2.8, 4.6);
                c.push(wc);
                a.push(wa);
            }
            a.push(vigas(cfg, &[-7.5, 0.0, 7.5], Z1 + FLU + 1.6, 1.8, T, 1.0));
            c.push(wall_band(cfg, 8.4));
        }
        for m in &a {
            adds.push(wall_xf(m, turn));
        }
        for m in &c {
            cuts.push(wall_xf(m, turn));
        }
    }
    [adds, cuts]
}

fn cavity(cfg: &Cfg, z0: f64, z1: f64) -> Manifold {
    frustum_rr(cfg, h(z0) - T, h(z1) - T, 0.4, 0.4, z0, z1)
}

fn hatch_xy() -> [f64; 2] {
    [6.0, 5.4]
}

/// Hand quern: a lower millstone on a low block, an upper stone with an eye and an upright
/// handle peg.
fn quern(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let sg = cfg.seg(32);
    let hr = cfg.pick(0.4, 0.55);
    union(&[
        cyl(x, y, z - 0.1, r + 0.4, 1.6, sg),
        cyl(x, y, z + 1.49, r, 1.2, sg),
        &cyl(x, y, z + 2.68, r, 1.2, sg) - &cyl(x, y, z + 3.2, 0.6, 1.0, cfg.seg(16)),
        cyl(x + r - 0.7, y, z + 3.87, hr, 2.2, cfg.seg(12)),
    ])
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let plate = sand_plate(
        cfg,
        -G + 0.2,
        G - 0.2,
        -G + 0.2,
        G - 0.2,
        rng,
        &[[0.0, 0.0, 23.5]],
        &[[-24.6, 24.6, -24.6, -20.6], [-24.6, 24.6, 20.6, 24.6], [-24.6, -20.6, -20.0, 20.0], [20.6, 24.6, -20.0, 20.0]],
        2.4,
    );
    let peb = pebbles(
        cfg,
        &[[-24.0, -12.0, -24.0, -21.0, PH], [12.0, 24.0, -24.0, -21.0, PH], [-24.0, 24.0, 21.0, 24.0, PH]],
        rng,
        10.0,
    );
    let shell_ = shell(cfg, PH - 0.3, Z1);
    let ih = h(Z1) - T;
    let lipm = lip(cfg, -ih, ih, -ih, ih, Z1, 0.0);
    let [adds, cuts] = faces(cfg, rng, Z1, 0.0);
    let tower = diff(&union(&[vec![shell_], adds].concat()), &[cuts, vec![cavity(cfg, PH + FL, Z1 + 1.0)]].concat());
    let tower = union(&[tower, lipm]);
    // ground-story stores: jars, sacks, a grain heap and a ladder up to the hatch in the upper floor
    let f = PH + FL;
    let ih0 = h(f) - T;
    let mut inside = vec![
        jar(cfg, -ih0 + 5.0, ih0 - 6.0, f, 2.4, 6.4, false),
        jar(cfg, -ih0 + 4.6, ih0 - 11.0, f, 2.0, 5.4, true),
        jar(cfg, -ih0 + 9.6, ih0 - 4.2, f, 2.2, 6.0, false),
        open_sack(cfg, ih0 - 5.6, -ih0 + 9.0, f, 1.9, 3.6),
        open_sack(cfg, ih0 - 5.0, -ih0 + 13.4, f, 1.7, 3.2),
        heap(cfg, -ih0 + 6.0, -ih0 + 10.0, f - 0.1, 3.2, 2.2),
    ];
    let [hx, hy] = hatch_xy();
    inside.push(ladder(cfg, [hx, hy - 6.0, f - 0.1], [hx, hy + 0.6, Z1 - 0.8], 4.6, 8, 0.65, 0.5, 0.0));
    // wall shelf of pots on the back wall (placed on the wall face at the cleat foot: the batter
    // carries the wall inward above it, so the shelf stays let in), a hand quern, a filled basket
    let zs = f + 14.0;
    let yb = h(zs - 3.0) - T;
    inside.push(shelf(-12.0, -2.0, yb, zs, -1.0, 2.8));
    for x in [-10.6, -8.0, -5.4, -3.2] {
        inside.push(jar(cfg, x, yb - 1.4, zs + 0.9, 0.9, 2.2, false));
    }
    inside.push(quern(cfg, 10.4, 10.2, f, 2.4));
    inside.push(basket(cfg, 1.6, 11.4, f - 0.1, 2.0, 2.0, true));
    // the door leaf, swung in against the left jamb
    let lt = cfg.pick(1.0, 1.3);
    let yi = -ih0;
    let leaf = bx(-5.5, -5.0 + lt, yi - 0.6, yi + 9.0, f - 0.1, f + 24.0);
    let leaf = diff(
        &leaf,
        &arange(yi + 1.9, yi + 8.5, 2.2)
            .into_iter()
            .map(|y| bx(-5.0 + lt - 0.01, -5.0 + lt + 0.5, y, y + cfg.pick(0.3, 0.45), f + 0.5, f + 23.5))
            .collect::<Vec<_>>(),
    );
    inside.push(leaf);
    union(&[vec![plate, peb, tower], inside].concat())
}

fn turret_faces(sx: f64, sy: f64) -> Vec<f64> {
    [(0.0, sy < 0.0), (90.0, sx > 0.0), (180.0, sy > 0.0), (270.0, sx < 0.0)]
        .into_iter()
        .filter(|&(_, ok)| ok)
        .map(|(t, _)| t)
        .collect::<Vec<_>>()
}

/// Place a face-local part on the exposed face `turn` of the turret at corner (sx, sy); u = 0 is
/// the turret's center line at height zm.
fn turret_xf(m: &Manifold, sx: f64, sy: f64, turn: i64, zm: f64) -> Manifold {
    let du = (match turn {
        0 => sx,
        90 => sy,
        180 => -sx,
        270 => -sy,
        _ => unreachable!(),
    }) * tc(zm);
    batter_xf(&m.translate(du, 0.0, 0.0), tc(PH) + TT0, K + KT, PH, turn as f64)
}

/// Blind pointed niche: a rectangle under a 45-degree pointed head.
fn niche(cfg: &Cfg, u: f64, z0: f64, w: f64, h: f64) -> Manifold {
    let d = depth(cfg);
    prism_on(
        &[[u - w / 2.0, z0], [u + w / 2.0, z0], [u + w / 2.0, z0 + h - w / 2.0], [u, z0 + h], [u - w / 2.0, z0 + h - w / 2.0]],
        -1.0,
        d,
        AXZ,
        V3::splat(0.0),
    )
}

/// Turret face on the upper story: a column of three lozenges and a blind niche above.
fn turret_band_upper(cfg: &Cfg) -> Manifold {
    let a = 1.4;
    let mut cuts = [50.0, 54.0, 58.0].into_iter().map(|z| diamond(cfg, 0.0, z, a)).collect::<Vec<_>>();
    cuts.push(niche(cfg, 0.0, 61.5, 3.0, 8.4));
    cuts.extend([fillet(cfg, -3.2, 3.2, 47.4), fillet(cfg, -3.2, 3.2, 71.6)]);
    union(&cuts)
}

fn upper(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let shell_ = shell(cfg, Z1, ZT);
    let ihb = h(Z1) - T;
    let iht = h(ZT) - T;
    let groove = lip(cfg, -ihb, ihb, -ihb, ihb, Z1, lip_gap(cfg));
    let [hx, hy] = hatch_xy();
    let hole = bx(hx - 3.0, hx + 3.0, hy - 3.6, hy + 3.6, Z1 - 1.0, Z1 + FLU + 1.0);
    let [adds, cuts] = faces(cfg, rng, ZT, 1.0);
    let mut tcuts: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            for turn in turret_faces(sx, sy) {
                tcuts.push(turret_xf(&turret_band_upper(cfg), sx, sy, turn as i64, 60.0));
            }
        }
    }
    let tower = diff(
        &union(&[vec![shell_], adds].concat()),
        &[cuts, tcuts, vec![cavity(cfg, Z1 + FLU, ZT + 1.0), groove, hole]].concat(),
    );
    let lipm = lip(cfg, -iht, iht, -iht, iht, ZT, 0.0);
    // hatch rim on the upper floor round the ladder hole
    let f = Z1 + FLU;
    let rim = &bx(hx - 4.0, hx + 4.0, hy - 4.6, hy + 4.6, f - 0.1, f + 0.6)
        - &bx(hx - 3.0, hx + 3.0, hy - 3.6, hy + 3.6, f - 1.0, f + 2.0);
    let ih = h(f) - T;
    let mut inside = vec![
        rim,
        rug(cfg, -ih + 2.0, 2.0, -ih + 3.0, ih - 9.0, f),
        cushion(cfg, -ih + 4.6, -2.0, f + 0.6, 6.0, 3.6, 1.8, 0.0),
        cushion(cfg, -6.0, -ih + 5.4, f + 0.6, 3.6, 5.0, 1.8, 90.0),
        low_table(cfg, -5.0, -2.0, f + 0.6, 2.8, 3.0),
        jar(cfg, ih - 4.0, -ih + 4.6, f, 1.8, 5.0, true),
    ];
    // tea tray on the low table: tray, pot with a lid knob and spout, three cups
    let zt = f + 3.6;
    let (cr, ch) = (cfg.pick(0.45, 0.6), cfg.pick(0.7, 0.9));
    inside.extend([
        cyl(-5.0, -2.0, zt - 0.01, 2.1, 0.4, cfg.seg(32)),
        sphere(0.9, cfg.seg(16)).scale(1.0, 1.0, 0.85).translate(-5.4, -2.3, zt + 1.1),
        cyl(-5.4, -2.3, zt + 1.7, if !cfg.fdm { 0.35 } else { 0.5 }, 0.6, cfg.seg(12)),
        rod(v(-4.7, -2.3, zt + 0.9), v(-3.9, -2.3, zt + 1.6), cfg.pick(0.3, 0.45), cfg.seg(12)),
    ]);
    for [dx, dy] in [[0.9, 0.9], [-0.6, 1.1], [1.1, -0.8]] {
        inside.push(cyl(-5.0 + dx, -2.0 + dy, zt + 0.39, cr, ch, cfg.seg(12)));
    }
    // a wall rug on the back wall and a lamp on the front wall, both between the windows
    let yb = h(f + 4.0) - T;
    inside.push(wall_rug(cfg, 0.0, yb, f + 4.0, 5.4, 9.0, -1.0));
    let yf = -(h(f + 6.0) - T);
    inside.push(wall_lamp(cfg, 0.0, yf, f + 9.0, 1.0, 3.0));
    // folded rugs stacked against the right wall, clear of the hatch rim
    inside.push(rug_stack(cfg, ih - 2.4, -2.2, f - 0.1, 4.0, 5.6, 3));
    union(&[vec![tower, lipm], inside].concat())
}

/// Turret head (roof piece): saw-tooth course and an arrow slit.
fn turret_band_head(cfg: &Cfg) -> Manifold {
    let mut cuts = vec![teeth(cfg, -3.0, 3.0, 76.6, 2.2, 3.0)];
    let sw = cfg.pick(0.9, 1.2);
    cuts.push(bx(-sw / 2.0, sw / 2.0, -1.0, 2.0, 79.6, 84.0));
    union(&cuts)
}

fn roof(cfg: &Cfg) -> Manifold {
    let z0 = ZT;
    let zs = z0 + FR;
    let hs = h(zs);
    let slab =
        hull(&[rbox(cfg, -h(z0), h(z0), -h(z0), h(z0), z0, z0 + 0.01, 1.0), rbox(cfg, -hs, hs, -hs, hs, zs - 0.01, zs, 1.0)]);
    let zp = zs + 3.4;
    let hp = h(zp);
    let pt = cfg.pick(1.6, 2.0);
    let outer = hull(&[rbox(cfg, -hs, hs, -hs, hs, zs - 0.1, zs - 0.09, 1.0), rbox(cfg, -hp, hp, -hp, hp, zp - 0.01, zp, 1.0)]);
    let par = &outer - &rbox(cfg, -hs + pt, hs - pt, -hs + pt, hs - pt, zs - 1.0, zp + 1.0, 0.6);
    // stepped merlons: two-step notches along each parapet run between the turrets
    let mut notch: Vec<Manifold> = Vec::new();
    for turn in [0, 90, 180, 270] {
        for u_ in [-4.2, 0.0, 4.2] {
            let n = union(&[
                bx(u_ - 1.1, u_ + 1.1, -30.0, 30.0, zp - 1.0, zp + 1.0),
                bx(u_ - 0.5, u_ + 0.5, -30.0, 30.0, zp - 2.0, zp + 1.0),
            ]);
            notch.push(n.rotate(0.0, 0.0, turn as f64));
        }
    }
    let par = diff(
        &par,
        &[
            notch[0..3].iter().map(|m| m ^ &bx(-30.0, 30.0, -30.0, -hs + pt + 0.2, zs, zp + 2.0)).collect::<Vec<_>>(),
            notch[3..6].iter().map(|m| m ^ &bx(hs - pt - 0.2, 30.0, -30.0, 30.0, zs, zp + 2.0)).collect::<Vec<_>>(),
            notch[6..9].iter().map(|m| m ^ &bx(-30.0, 30.0, hs - pt - 0.2, 30.0, zs, zp + 2.0)).collect::<Vec<_>>(),
            notch[9..12].iter().map(|m| m ^ &bx(-30.0, -hs + pt + 0.2, -30.0, 30.0, zs, zp + 2.0)).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let mut heads: Vec<Manifold> = Vec::new();
    let mut hcuts: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let sh = turret(cfg, sx, sy, z0, ZTT);
            let (c, t) = (tc(ZTT), tt(ZTT));
            let (cx, cy) = (sx * c, sy * c);
            // crown: corner merlons, two steps high, round a sunken top
            let crown = rbox(cfg, cx - t, cx + t, cy - t, cy + t, ZTT - 0.1, ZTT + 2.6, 0.8);
            let crown = diff(
                &crown,
                &[
                    bx(cx - t + 1.4, cx + t - 1.4, cy - t + 1.4, cy + t - 1.4, ZTT - 0.8, ZTT + 3.0),
                    bx(cx - 1.0, cx + 1.0, cy - 10.0, cy + 10.0, ZTT + 1.0, ZTT + 3.0),
                    bx(cx - 10.0, cx + 10.0, cy - 1.0, cy + 1.0, ZTT + 1.0, ZTT + 3.0),
                ],
            );
            heads.extend([sh, crown]);
            for turn in turret_faces(sx, sy) {
                hcuts.push(turret_xf(&turret_band_head(cfg), sx, sy, turn as i64, 80.0));
            }
        }
    }
    let iht = h(ZT) - T;
    let groove = lip(cfg, -iht, iht, -iht, iht, ZT, lip_gap(cfg));
    let roof = diff(&union(&[vec![slab, par], heads].concat()), &[hcuts, vec![groove]].concat());
    // roof furniture: a hatch, two water jars and a drying mat of dates
    let extras = vec![
        hatch(cfg, 4.0, 3.0, zs, 6.0, 6.0),
        jar(cfg, -7.0, 7.0, zs, 1.8, 4.6, false),
        jar(cfg, -4.2, 8.2, zs, 1.5, 3.8, true),
    ];
    union(&[vec![roof], extras].concat())
}
