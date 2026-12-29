//! Goblinoid War Camp (#189), batch 6: Bone Shaman's Hut (#205), 2x2. A round hut of hides stretched over the ribs of a giant
//! beast, its door between two tusks. Pieces: `base`, with the walls, a cauldron on the fire, shelves of potion gourds, charms
//! and hanging skulls, and a ritual circle painted on the ground at the door; `roof`, hides on ribs that cross over the
//! smoke hole, which lifts off.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{V3, linspace, v};
use crate::kits::infernal::{bone, horn, horned_skull};
use crate::kits::steppe_camp::rock;
use crate::kits::underdark::filled;
use crate::kits::village::{G, T, bx, ccw, chain, cyl, diff, hull, make_room, revolve, section, sphere, torus, union};
use crate::kits::village_props::skull;
use crate::kits::war::{DEEP, Mud, PH, bone_heap, clan_mark, log, mud, put, stake, tie, trophy_pole, tusk};
use crate::kits::war_ritual::{cauldron, fetish, gourd, on_round, turned};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half side of the plate.
const C: f64 = G;
/// Middle of the hut; the outside of its wall between the ribs, and the inside.
const MID: [f64; 2] = [0.0, 2.8];
const R: f64 = 18.6;
const RI: f64 = R - T;
/// Height of the wall, and of the door over the ground; half the width of the door.
const ZW: f64 = 37.0;
const DOOR: f64 = 31.0;
const HALF: f64 = 8.0;
/// Height at which things are set down.
const Z: f64 = PH - 0.3;
/// Ritual circle: distance from the middle of the plate to the front, and radius.
const CIRCLE: [f64; 2] = [-20.4, 4.2];
/// Slope of the roof (tangent of 47 degrees), room under it for the ribs of the wall, thickness of its core and radii of its
/// lower edge and of the smoke hole.
const TAN: f64 = 1.0724;
const DRESS: f64 = 1.9;
const CORE: f64 = 1.6;
const EDGE: f64 = 21.8;
const HOLE: f64 = 2.2;
/// Lip under the roof: length, thickness, room beside it. As in `kits::war::Roof`.
const LIP: [f64; 3] = [2.2, 1.6, 0.35];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(205);
    let base = base(cfg, &mut rng);
    let mut pieces = vec![("base", base), ("roof", roof(cfg, &mut rng))];
    make_room(&mut pieces, "roof", "base", 40.0, 60.0);
    filled(pieces)
}

/// 1 at a rib, 0 half way to the next one. There are twelve places, 30 degrees apart, one of them in the middle of the door.
fn at_rib(a: f64) -> f64 {
    (6.0 * (a + PI / 2.0)).cos().powi(2).powi(2)
}

/// Outside of the wall: the hides sag between the ribs.
fn wall(a: f64, z: f64) -> f64 {
    R + 0.85 * at_rib(a) + 0.14 * (5.0 * a + 0.42 * z).sin() * (0.31 * z).sin()
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let ground = Mud {
        level: &[[-17.0, 17.0, -14.0, 20.0], [-5.2, 5.2, -25.4, -12.0]],
        ruts: &[],
        prints: &[
            [-10.6, -20.6, 60.0, 4.2], [10.4, -22.0, 110.0, 4.2], [-3.0, -9.0, 84.0, 4.2], [3.2, -5.2, 96.0, 4.2], [-3.6, 0.4, 70.0, 4.2],
            [22.8, -2.0, 88.0, 4.0], [-22.8, -6.0, 94.0, 4.0],
        ],
        pits: &[],
    };
    let mut parts = vec![mud(cfg, C, C, rng, &ground)];
    parts.push(walls(cfg, rng).translate(MID[0], MID[1], 0.0));
    parts.extend(dressing(cfg));
    parts.extend(inside(cfg, rng));
    parts.extend(circle(cfg));
    parts.extend(yard(cfg, rng));
    &union(&parts) ^ &bx(-C, C, -C, C, 0.0, 90.0)
}

/// Round wall on the origin: hides, the ribs that carry them, seams, and the tusks at the door.
fn walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zs: Vec<f64> = linspace(DEEP, ZW, cfg.choose(34, 24)).collect();
    let n = zs.len();
    let shell = turned(cfg.seg(240), 2 * n, |a, k| if k < n { [wall(a, zs[k]), zs[k]] } else { [RI, zs[2 * n - 1 - k]] });
    let polar = |deg: f64, r: f64, z: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        v(r * c, r * s, z)
    };
    let mut out = vec![shell];
    // stitched seams: one round the hut, and one upright between some of the ribs
    let around: Vec<V3> = linspace(-64.0, 244.0, 90)
        .map(|deg| {
            let z = 20.5 + 1.1 * (deg * 0.09).sin();
            polar(deg, wall(deg.to_radians(), z), z)
        })
        .collect();
    out.push(seam(cfg, &around, |_| v(0.0, 0.0, 1.0)));
    for deg in [-15.0, 45.0, 105.0, 165.0] {
        let line: Vec<V3> = linspace(3.6, 35.0, 13)
            .map(|z| {
                let deg = deg + 1.6 * (0.4 * z).sin();
                polar(deg, wall(deg.to_radians(), z), z)
            })
            .collect();
        out.push(seam(cfg, &line, |p| v(-p[1], p[0], 0.0).unit()));
    }
    // a hem of rope at the top and stones on the lower edge
    let hem: Vec<V3> = linspace(0.0, 360.0, 73).map(|deg| polar(deg, wall(deg.to_radians(), 35.6) + 0.1, 35.6)).collect();
    out.push(chain(&hem, &[cfg.pick(0.45, 0.6)], 8));
    for deg in (0..26).map(|i| -61.0 + 12.1 * i as f64) {
        let p = polar(deg, 20.0, PH - 0.1);
        out.push(rock(cfg, p[0], p[1], p[2], rng.uniform(1.0, 1.35), rng, 0.8, 0.12));
    }
    let mut out = vec![diff(&union(&out), &[bx(-HALF, HALF, -R - 6.0, -8.0, PH - 0.4, PH + DOOR)])];
    // ribs: one at each place but the door and its posts
    for k in 2..11 {
        let deg = -90.0 + 30.0 * k as f64 + rng.uniform(-0.8, 0.8);
        let (b, r) = (rng.uniform(-0.2, 0.2), rng.uniform(1.15, 1.35));
        let pts = [polar(deg, 19.9, DEEP), polar(deg + b, 20.1, 12.0), polar(deg - b, 20.0, 25.0), polar(deg, 19.5, 35.0)];
        out.push(horn(cfg, &pts, r, 0.85, 0, 16, 1.0));
        out.push(sphere(1.0, 14).scale(1.6, 1.6, 1.2).translate(pts[0][0], pts[0][1], PH + 0.2));
        for z in [8.5, 31.5] {
            // cord that holds the hide to the rib
            let d = 4.4;
            let p = |a: f64, r: f64| polar(deg + a * d, r, z);
            out.push(chain(&[p(-1.0, 18.95), p(-0.55, 20.6), p(0.0, 21.2), p(0.55, 20.6), p(1.0, 18.95)], &[cfg.pick(0.38, 0.52)], 8));
        }
    }
    // the door: two tusks whose points cross over it, lashed there, and a skull
    for q in [-1.0, 1.0] {
        let p = |x: f64, y: f64, z: f64| v(q * x, y, z);
        out.push(horn(cfg, &[p(9.6, -17.6, DEEP), p(10.0, -17.9, 13.0), p(8.8, -18.6, 26.0), p(4.0, -19.5, 33.8), p(-1.8, -20.0, 36.4)], 1.5, 0.6, 4, 18, 1.4));
        out.push(rock(cfg, q * 10.4, -18.8, PH + 0.2, 1.7, rng, 0.9, 0.12));
    }
    out.push(tie(cfg, v(0.0, -19.8, 35.4), v(1.0, 0.0, 0.0), 0.9));
    out.push(horned_skull(cfg, 0.0, -20.2, 33.1, 1.7, 0.0, false));
    out.push(bx(-1.0, 1.0, -20.4, -17.8, 33.8, 35.6));
    // hide of the door, tied back on the left
    let fold = |x: f64, y: f64, z: f64| sphere(1.0, 14).scale(0.9, 0.75, 0.9).translate(x, y, z);
    for (i, x) in [6.6, 7.4, 8.2].into_iter().enumerate() {
        let y = -16.6 + 0.55 * (i % 2) as f64;
        out.push(hull(&[fold(x - 0.8, y, PH + DOOR - 0.2), fold(x + 0.4, y, 15.0)]));
        out.push(hull(&[fold(x + 0.4, y, 15.0), fold(x - 0.4, y, PH + 0.4)]));
    }
    union(&out)
}

/// Cord along `line` with stitches across it, in the direction `across` gives.
fn seam(cfg: &Cfg, line: &[V3], across: impl Fn(V3) -> V3) -> Manifold {
    let mut out = vec![chain(line, &[cfg.pick(0.36, 0.5)], 8)];
    let (r, l) = (cfg.pick(0.36, 0.52), cfg.pick(0.95, 1.2));
    for p in line.iter().skip(1).step_by(cfg.choose(1, 2)) {
        let d = across(*p) * l;
        out.push(chain(&[*p - d, *p + d], &[r], 8));
    }
    union(&out)
}

/// On the wall outside: clan marks, charms and skulls on pegs.
fn dressing(cfg: &Cfg) -> Vec<Manifold> {
    let mut out = Vec::new();
    let mut hang = |m: &Manifold, deg: f64, z: f64| out.push(on_round(&m.translate(0.0, 0.0, z), MID, R, deg, false));
    let peg = |s: f64| union(&[horned_skull(cfg, 0.0, -0.8, 0.0, s, 0.0, true), chain(&[v(0.0, 1.6, s), v(0.0, -0.8, s)], &[0.8], 12)]);
    for (deg, k) in [(-45.0, 1), (75.0, 0), (195.0, 2)] {
        hang(&clan_mark(cfg, k, 3.6), deg, 27.4);
    }
    for deg in [15.0, 135.0, 225.0] {
        hang(&fetish(cfg), deg, 32.4);
    }
    for (deg, z) in [(-45.0, 11.4), (15.0, 9.6), (75.0, 11.0), (135.0, 9.4), (195.0, 11.6), (225.0, 9.8)] {
        hang(&peg(1.7), deg, z);
    }
    out
}

/// Inside: the cauldron at the back, shelves of gourds on both sides, a staff, charms, a drum.
fn inside(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = vec![put(&cauldron(cfg, rng), 0.0, 14.7, Z, 10.0)];
    let mut on_wall = |m: &Manifold, deg: f64, z: f64| out.push(on_round(&m.translate(0.0, 0.0, z), MID, RI, deg, true));
    for (deg, sizes) in [(4.0, [1.15, 0.9, 1.05]), (176.0, [0.95, 1.2, 0.9])] {
        for (z, k) in [(12.6, 0), (20.6, 1)] {
            // a plank on two brackets of bone
            let mut shelf = vec![bx(-4.7, 4.7, -2.5, 1.5, 0.0, 1.1)];
            for q in [-1.0, 1.0] {
                shelf.push(bone(cfg, v(q * 3.6, -1.9, 0.2), v(q * 3.6, 0.9, -2.8), 0.55));
            }
            for (i, x) in [-3.2, 0.0, 3.0].into_iter().enumerate() {
                let s = sizes[(i + k) % 3];
                shelf.push(if i == 1 && k == 1 {
                    skull(cfg, x, -1.0, 2.1, 2.6, 0.0)
                } else {
                    gourd(cfg, s).translate(x, -1.1, 0.9)
                });
            }
            on_wall(&union(&shelf), deg, z);
        }
    }
    // gourds and herbs that hang from pegs
    for (deg, z, s) in [(38.0, 27.0, 0.9), (52.0, 24.4, 1.05), (142.0, 26.6, 1.0), (128.0, 24.0, 0.9)] {
        let m = union(&[
            chain(&[v(0.0, 1.4, 4.6 * s), v(0.0, -0.8, 4.8 * s), v(0.0, -0.8, 3.2 * s)], &[cfg.pick(0.42, 0.55)], 10),
            gourd(cfg, s).translate(0.0, -0.8, 0.0),
        ]);
        on_wall(&m, deg, z);
    }
    for deg in [-28.0, 208.0] {
        on_wall(&fetish(cfg), deg, 31.0);
    }
    for deg in [-26.0, 206.0] {
        let bundle: Vec<Manifold> = (-1..2)
            .map(|k| hull(&[sphere(0.5, 12).translate(0.0, -0.3, 0.0), sphere(1.0, 12).scale(0.8, 0.7, 1.4).translate(1.1 * k as f64, -0.3, -4.0)]))
            .collect();
        on_wall(&union(&[union(&bundle), chain(&[v(0.0, 1.4, 0.0), v(0.0, -0.4, 0.2)], &[0.7], 10)]), deg, 17.0);
    }
    let head = union(&[horned_skull(cfg, 0.0, -1.0, 0.0, 2.0, 0.0, true), bx(-1.0, 1.0, -1.2, 1.4, 0.6, 2.4)]);
    on_wall(&head, 90.0, 23.0);
    // the staff leans on the wall beside the fire, a drum stands on the other side
    let (foot, top) = (v(6.6, 13.0, Z - 0.2), v(8.8, 17.0, 27.0));
    out.push(log(cfg, foot, top, 0.8, rng));
    out.push(skull(cfg, top[0], top[1] - 0.4, top[2] + 0.4, 2.8, 20.0));
    for q in [-1.0, 1.0] {
        let p = |x: f64, z: f64| top + v(q * x, -0.2, z);
        out.push(tusk(cfg, &[p(0.6, 0.6), p(2.0, 1.4), p(2.2, 3.2)], 0.55));
    }
    let drum = [-7.6, 13.0];
    out.push(cyl(drum[0], drum[1], Z - 0.2, 2.1, 5.2, cfg.seg(32)));
    for (z, r) in [(Z + 0.7, 2.0), (Z + 4.5, 2.05)] {
        out.push(torus(r, cfg.pick(0.45, 0.6), 8, cfg.seg(32)).translate(drum[0], drum[1], z));
    }
    out.push(bone(cfg, v(drum[0] - 1.2, drum[1] - 0.8, Z + 5.2), v(drum[0] + 1.4, drum[1] + 0.6, Z + 5.2), 0.5));
    out
}

/// The circle on the ground in thick paint: a ring, a star of five points and signs, with candles at the three points away from the door.
fn circle(cfg: &Cfg) -> Vec<Manifold> {
    let ([y, r], z) = (CIRCLE, PH + 0.05);
    let w = cfg.pick(0.42, 0.58);
    let p = |deg: f64, d: f64| v(d * r * deg.to_radians().cos(), y + d * r * deg.to_radians().sin(), z);
    let line = |a: V3, b: V3| hull(&[a, b].map(|p| cyl(p[0], p[1], DEEP, w, z + 0.45 - DEEP, 12)));
    let mut out = vec![diff(&cyl(0.0, y, DEEP, r + w, z + 0.45 - DEEP, cfg.seg(64)), &[cyl(0.0, y, 0.0, r - w, 9.0, cfg.seg(64))])];
    for k in 0..5 {
        let a = 270.0 + 72.0 * k as f64;
        out.push(line(p(a, 1.0), p(a + 144.0, 1.0)));
        if matches!(k, 0 | 1 | 4) {
            let c = p(a, 1.0);
            out.push(cyl(c[0], c[1], DEEP, 0.7, 2.6, 14));
            out.push(sphere(1.0, 12).scale(cfg.pick(0.4, 0.52), cfg.pick(0.4, 0.52), 0.8).translate(c[0], c[1], DEEP + 2.9));
        }
        // a sign between two points
        out.push(line(p(a + 30.0, 0.72), p(a + 42.0, 0.78)));
    }
    out
}

/// Outside: a trophy pole on each side of the circle, stakes with skulls, bones and gourds behind the hut.
fn yard(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for (q, h) in [(-1.0, 28.0), (1.0, 25.0)] {
        out.push(put(&trophy_pole(cfg, h, rng), q * 19.4, -20.8, DEEP, q * 14.0));
        let (x, y) = (q * 12.4, -23.0);
        out.push(stake(cfg, v(x, y, DEEP), v(x, y, 12.6), 0.95));
        out.push(skull(cfg, x, y - 0.2, 10.8, 2.8, q * 12.0));
        out.push(tie(cfg, v(x, y, 8.4), v(0.0, 0.0, 1.0), 1.0));
    }
    out.push(put(&bone_heap(cfg, 3.2, rng), 20.8, 21.2, Z, 40.0));
    for (x, y, s) in [(-21.6, 22.0, 1.4), (-18.9, 23.2, 1.1), (-23.0, 19.2, 1.0)] {
        out.push(gourd(cfg, s).translate(x, y, Z));
    }
    for (x, y, a) in [(-15.6, -19.4, 30.0), (15.4, -18.6, -30.0), (23.4, -11.0, 80.0), (-23.6, -12.0, 100.0), (23.8, 14.0, 95.0)] {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.8;
        out.push(bone(cfg, v(x, y, PH + 0.2) - d, v(x, y, PH + 0.2) + d, 0.55));
    }
    out
}

/// Height of the inside of the roof at the distance r from the axis.
fn under(r: f64) -> f64 {
    ZW + (R + DRESS - r) * TAN
}

/// Outside of the roof: hides that rise over the ribs and sag between them.
fn cover(a: f64, r: f64) -> f64 {
    let cos = (1.0 + TAN * TAN).sqrt().recip();
    let folds = 0.16 * (7.0 * a + 0.5 * r).sin() * (0.45 * r).sin();
    under(r) + (CORE + 0.35 + (0.75 * at_rib(a) + folds) * (r / 9.0).min(1.0)) / cos
}

fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let rs: Vec<f64> = linspace(EDGE, HOLE, cfg.choose(34, 24)).collect();
    let n = rs.len();
    let torn = |a: f64| 0.3 * (9.0 * a).sin() + 0.2 * (17.0 * a + 1.0).sin();
    let shell = turned(cfg.seg(240), 2 * n, |a, k| {
        let r = rs[if k < n { k } else { 2 * n - 1 - k }];
        let r = r + torn(a) * ((r - 18.5) / (EDGE - 18.5)).max(0.0);
        [r, if k < n { cover(a, r) } else { under(r) }]
    });
    let mut out = vec![shell];
    // seat on the wall, and the lip inside it
    let y = RI - LIP[2] - LIP[1];
    let seat = [[y, ZW], [R, ZW], [R, under(R) + 0.6], [y, under(y) + 0.6]];
    out.push(revolve(&section(&ccw(&seat)), cfg.seg(120)));
    let lip = [[y, ZW - LIP[0]], [y + LIP[1], ZW - LIP[0]], [y + LIP[1], ZW + 0.5], [y, ZW + 0.5]];
    out.push(revolve(&section(&ccw(&lip)), cfg.seg(120)));
    let on = |deg: f64, r: f64, up: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        v(r * c, r * s, cover(deg.to_radians(), r) + up)
    };
    // ribs up the slope; every second one is a tusk that ends in a claw over the smoke hole
    for k in 0..12 {
        let deg = -90.0 + 30.0 * k as f64;
        if k % 2 == 0 {
            let (s, c) = (deg + 6.0).to_radians().sin_cos();
            let tip = |r: f64, z: f64| v(r * c, r * s, under(HOLE) + z);
            let pts = [on(deg, 20.8, 0.2), on(deg, 14.0, 0.5), on(deg, 7.4, 0.5), on(deg, 3.4, 0.7), tip(3.7, 7.6), tip(5.4, 11.4 + rng.uniform(-0.8, 0.8))];
            out.push(horn(cfg, &pts, 1.35, cfg.pick(0.4, 0.55), 0, 16, 1.6));
        } else {
            out.push(horn(cfg, &[on(deg, 20.8, 0.1), on(deg, 14.0, 0.3), on(deg, 7.0, 0.1)], 1.1, 0.7, 0, 14, 1.0));
        }
    }
    // rope round the neck, and round the slope
    for (r, up, c) in [(3.7, 0.6, 0.6), (4.4, 0.5, 0.6), (17.2, 0.1, 0.45)] {
        let ring: Vec<V3> = linspace(0.0, 360.0, 73).map(|deg| on(deg, r, up)).collect();
        out.push(chain(&ring, &[cfg.fdm_min(c, 0.6)], 8));
    }
    // seams between the ribs, patches, skulls
    for k in 0..6 {
        let deg = -75.0 + 60.0 * k as f64;
        let line: Vec<V3> = linspace(20.6, 7.0, 10).map(|r| on(deg + 40.0 / r * (0.9 * r).sin(), r, 0.0)).collect();
        out.push(seam(cfg, &line, |p| v(-p[1], p[0], 0.0).unit()));
    }
    for (deg, r, w) in [(-45.0, 13.6, 2.7), (75.0, 12.6, 2.6), (195.0, 14.0, 2.8), (135.0, 16.0, 2.0)] {
        out.push(patch(cfg, deg, r, w, on));
    }
    for deg in [-90.0, 30.0, 150.0] {
        let p = on(deg, 18.6, 0.0);
        out.push(horned_skull(cfg, 0.0, 0.0, 0.0, 1.8, 0.0, true).rotate(0.0, 0.0, deg + 90.0).translate(p[0], p[1], p[2] - 0.6));
    }
    let m = union(&out).translate(MID[0], MID[1], 0.0);
    &m ^ &bx(-C, C, -C, C, ZW - 3.4, 120.0)
}

/// Patch about 2 w wide sewn on the cover: a slab that follows the slope, with stitches over its edge.
fn patch(cfg: &Cfg, deg: f64, r: f64, w: f64, on: impl Fn(f64, f64, f64) -> V3) -> Manifold {
    let across = w / r * 180.0 / PI;
    let corners = [(-1.0, -0.8), (0.1, -1.0), (0.95, -0.7), (1.0, 0.6), (-0.1, 0.85), (-0.85, 0.7)];
    let at = |(a, b): (f64, f64), k: f64| on(deg + k * a * across, r + k * b * w * 0.75, 0.0);
    let ball = |p: V3, r: f64| sphere(r, 10).translate(p[0], p[1], p[2]);
    // the middle belongs to the hull, so that the slab lies on the sagging hide
    let mut out: Vec<Manifold> = (0..6)
        .map(|i| hull(&[ball(at(corners[i], 1.0), 0.55), ball(at(corners[(i + 1) % 6], 1.0), 0.55), ball(on(deg, r, 0.0), 0.6)]))
        .collect();
    for i in 0..6 {
        let (a, b) = (corners[i], corners[(i + 1) % 6]);
        for f in [0.25, 0.75] {
            let c = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
            let up = v(0.0, 0.0, 0.3);
            out.push(chain(&[at(c, 0.8) + up, at(c, 1.25) + up * 0.4], &[cfg.pick(0.36, 0.52)], 8));
        }
    }
    union(&out)
}
