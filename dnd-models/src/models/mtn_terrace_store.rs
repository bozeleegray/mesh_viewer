//! Mountain Stone Town Terrace Farm Storehouse (#180, set #167, `mtn_terrace_store`, 2x2).
//! Builder returns {piece_name: Manifold} in assembled position and is registered in buildings.BUILDINGS.
//!
//! Three farm terraces climb from front to back behind two dry-stone retaining walls (6 mm each).
//! The store hut stands on the top terrace; stone stairs connect the terraces, one rising to the hut
//! door. Planted rows: turnips on the bottom terrace, barley on the middle, cabbages on the top.
use crate::geom::{modulo, v, V3};
use crate::kits::mountain::{basket, drystone_texture, drystone_walls, rune_band, sack, slate_roof, stone};
use crate::kits::village::{arange, bx, cyl, diff, hull, on_face, prism, rod, sphere, union, Opening, FLOOR, T};
use crate::kits::village_walls::floor_flags;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// base plate half-size (49.2 mm plate)
const HALF: f64 = 24.6;
/// terrace levels: bottom (front), middle, top (back)
const ZA: f64 = 2.5;
/// terrace blocks: side faces at +-XS, back face at YB (texture stays in the footprint)
const XS: f64 = 23.8;
/// retaining wall faces: bottom/middle and middle/top
const Y1: f64 = -10.0;
/// terrace blocks: side faces at +-XS, back face at YB (texture stays in the footprint)
const YB: f64 = 23.6;
/// terrace levels: bottom (front), middle, top (back)
const ZB: f64 = 8.5;
/// retaining wall faces: bottom/middle and middle/top
const Y2: f64 = 2.0;
/// terrace levels: bottom (front), middle, top (back)
const ZC: f64 = 14.5;
/// middle-to-top stair center (rises to the hut door)
const S1X: f64 = -13.2;
/// bottom-to-middle stair center
const S2X: f64 = 15.5;
/// hut center on the top terrace
const HY: f64 = 14.0;
/// store hut: width, depth, wall height
const HD: f64 = 18.0;
/// hut center on the top terrace
const HX: f64 = -10.2;
/// store hut: width, depth, wall height
const HW: f64 = 26.0;
/// door offset along the hut front
const DOOR_U: f64 = -3.0;
/// store hut: width, depth, wall height
const HH: f64 = 37.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 180;
    let mut rng = Rng::new(seed as u64);
    let ground = terraces(&mut rng);
    let crops = crop_rows(cfg, &mut Rng::new((seed + 3) as u64));
    let hut = store_hut(cfg, seed, &mut Rng::new((seed + 5) as u64)).translate(HX, HY, ZC);
    let mut rng_p = Rng::new((seed + 7) as u64);
    let props = vec![
        hoe(cfg, [5.4, 22.0, ZC], [HX + HW / 2.0 + 0.5, 22.0, ZC + 17.0]),
        basket(
            cfg,
            20.0,
            -20.5,
            ZA,
            &mut rng_p,
            2.6,
            3.2,
            Some(&(|x: f64, y: f64, z: f64, r: &mut Rng| cabbage(cfg, x, y, z, r, 1.3))),
        ),
        sack(cfg, 9.0, -22.5, ZA - 0.1, 4.0, 3.4, 5.4),
    ];
    let zones = vec![
        [S2X - 5.0, S2X + 5.0, -HALF + 1.2, Y1 - 5.6, ZA],
        [10.2, 22.6, -HALF + 1.2, -15.6, ZA],
        [S1X - 5.0, S1X + 5.0, Y1 + 1.6, Y2 - 5.6, ZB],
        [HX - HW / 2.0 + 1.0, HX + HW / 2.0, Y2 + 2.0, HY - HD / 2.0 - 0.2, ZC],
    ];
    let grit = gravel(cfg, &zones, &mut Rng::new((seed + 9) as u64), if !cfg.draft { 130.0 } else { 50.0 });
    let keep = bx(-HALF, HALF, -HALF, HALF, 0.0, 200.0);
    let piece = &union(&[vec![ground, crops, hut, grit], props].concat()) ^ &keep;
    let roof = slate_roof(cfg, HW, HD, HH, seed, 45.0, None, 2.0, 1.6, Some(4.6), false, "slab").translate(HX, HY, ZC);
    Ok(Built { pieces: vec![("terraces", piece), ("roof", roof)], info: Vec::new() })
}

fn face_tex(l: f64, z0: f64, z1: f64, rng: &mut Rng) -> Manifold {
    drystone_texture(l, z0, z1, rng, 0, false, 0, 9.0, 5.5, 0.5, [0.3, 0.8], [1.8, 3.0], [3.0, 7.0])
}

/// Capstones along the top of a retaining wall whose face is at y = yw: flat slabs 0.8 mm
/// proud of the face on a 45-degree underside, laid with open joints.
fn coping(x0: f64, x1: f64, yw: f64, zt: f64, rng: &mut Rng, skip: &[[f64; 2]]) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    let mut x = x0;
    while x < x1 - 1.0 {
        let ln = rng.uniform(3.5, 6.5);
        let (xa, xb) = (x + 0.2, (x + ln).min(x1) - 0.2);
        x += ln;
        if xb - xa < 1.6 || skip.iter().copied().any(|[sa, sb]| xa < sb && xb > sa) {
            continue;
        }
        let h = rng.uniform(0.6, 0.9);
        let bev = 0.3;
        out.push(hull(&[
            bx(xa, xb, yw, yw + 2.2, zt - 0.8, zt - 0.79),
            bx(xa + bev, xb - bev, yw - 0.8, yw + 2.2 - bev, zt + h - 0.01, zt + h),
            bx(xa, xb, yw - 0.8, yw + 2.2, zt, zt + h - bev),
        ]));
    }
    union(&out)
}

/// Stone stair against a retaining wall face at y = yw: n steps of laid stone slabs (two per
/// tread, beveled top edges), the top tread one rise below the upper terrace.
fn stair(xc: f64, yw: f64, z_lo: f64, rng: &mut Rng, width: f64, rise: f64, tread: f64, n: i64) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    for k in 1..n + 1 {
        let zt = z_lo + rise * k as f64;
        let y0 = yw - tread * (n as f64 + 1.0 - k as f64);
        let split = xc + rng.uniform(-1.5, 1.5);
        for [xa, xb] in [[xc - width / 2.0, split - 0.2], [split + 0.2, xc + width / 2.0]] {
            out.push(hull(&[
                bx(xa, xb, y0, yw + 0.3, z_lo - 0.1, zt - 0.4),
                bx(xa + 0.3, xb - 0.3, y0 + 0.3, yw + 0.3, zt - 0.01, zt),
            ]));
        }
    }
    // cheek stones flanking the flight
    for s in [-1.0, 1.0] {
        let xe = xc + s * (width / 2.0 + 0.9);
        out.push(hull(&[
            bx(xe - 0.9, xe + 0.9, yw - tread * n as f64 - 0.2, yw + 0.3, z_lo - 0.1, z_lo + 1.0),
            bx(xe - 0.9, xe + 0.9, yw - 0.6, yw + 0.3, z_lo - 0.1, z_lo + rise * (n as f64 + 1.0) + 0.6),
        ]));
    }
    union(&out)
}

/// Base plate and the two stepped terrace blocks with dry-stone faces, coping and stairs.
fn terraces(rng: &mut Rng) -> Manifold {
    let h = HALF;
    let plate = hull(&[bx(-h, h, -h, h, 0.0, ZA - 0.8), bx(-h + 0.8, h - 0.8, -h + 0.8, h - 0.8, 0.0, ZA)]);
    let blk_b = bx(-XS, XS, Y1, YB, ZA - 0.1, ZB);
    let blk_c = bx(-XS, XS, Y2, YB, ZB - 0.1, ZC);
    let s1 = [S1X - 6.0, S1X + 6.0];
    let s2 = [S2X - 6.0, S2X + 6.0];
    let mut tex: Vec<Manifold> = Vec::new();
    // retaining wall faces (front), cut back where the stairs stand
    for (yw, z0, z1, sk) in [(Y1, ZA, ZB, s2), (Y2, ZB, ZC, s1)] {
        let t = face_tex(2.0 * XS, z0, z1, rng).translate(0.0, yw, 0.0);
        tex.push(diff(&t, &[bx(sk[0] + 0.1, sk[1] - 0.1, yw - 3.0, yw + 1.0, z0 - 1.0, z1 + 1.0)]));
    }
    // side faces of each block, and the shared back face
    for [ya, yb, z0, z1] in [[Y1, Y2, ZA, ZB], [Y2, YB, ZA, ZC]] {
        let (l, yc) = (yb - ya, (ya + yb) / 2.0);
        tex.push(face_tex(l, z0, z1, rng).rotate(0.0, 0.0, 90.0).translate(XS, yc, 0.0));
        tex.push(face_tex(l, z0, z1, rng).rotate(0.0, 0.0, -90.0).translate(-XS, yc, 0.0));
    }
    tex.push(face_tex(2.0 * XS, ZA, ZC, rng).rotate(0.0, 0.0, 180.0).translate(0.0, YB, 0.0));
    let tex = tex.iter().map(|t| t ^ &bx(-XS - 2.0, XS + 2.0, -HALF, YB + 2.0, ZA - 0.5, ZC)).collect::<Vec<_>>();
    let hut_front = HY - HD / 2.0;
    let coping_ = vec![
        coping(-XS, XS, Y1, ZB, rng, &[s2]),
        &coping(-XS, XS, Y2, ZC, rng, &[s1]) - &bx(HX - HW / 2.0 - 0.5, HX + HW / 2.0 + 0.5, hut_front - 0.4, YB, 0.0, 60.0),
    ];
    let stairs = vec![stair(S2X, Y1, ZA, rng, 10.0, 2.0, 2.6, 2), stair(S1X, Y2, ZB, rng, 10.0, 2.0, 2.6, 2)];
    union(&[vec![plate, blk_b, blk_c], tex, coping_, stairs].concat())
}

/// Hoed ridge along X: a low rounded mound with sloped ends.
fn soil_ridge(x0: f64, x1: f64, y: f64, z: f64) -> Manifold {
    let prof = vec![
        [y - 1.9, z - 0.2],
        [y + 1.9, z - 0.2],
        [y + 1.3, z + 0.7],
        [y + 0.5, z + 1.0],
        [y - 0.5, z + 1.0],
        [y - 1.3, z + 0.7],
    ];
    let m = prism(&prof, x0, x1);
    &m ^ &hull(&[bx(x0, x1, y - 2.0, y + 2.0, z - 0.2, z - 0.19), bx(x0 + 1.2, x1 - 1.2, y - 2.0, y + 2.0, z + 1.0, z + 1.01)])
}

/// Flattened ellipsoid leaf, its base at (x, y, z), leaning out along azimuth az by tilt
/// degrees from vertical.
fn leaf(cfg: &Cfg, x: f64, y: f64, z: f64, az: f64, tilt: f64, ln: f64, wd: f64, th: f64) -> Manifold {
    let e = sphere(1.0, cfg.seg(16)).scale(wd / 2.0, th / 2.0, ln / 2.0).translate(0.0, 0.0, ln / 2.0);
    e.rotate(0.0, tilt, 0.0).rotate(0.0, 0.0, az).translate(x, y, z)
}

/// Turnip: a shoulder of root showing above the soil and a rosette of four upright leaves.
fn turnip(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let th = cfg.pick(1.2, 1.7);
    let mut parts = vec![sphere(0.95, cfg.seg(16)).scale(1.0, 1.0, 0.8).translate(x, y, z + 0.3)];
    let a0 = rng.uniform(0.0, 90.0);
    for k in 0..4 {
        parts.push(leaf(
            cfg,
            x,
            y,
            z + 0.6,
            a0 + 90.0 * k as f64 + rng.uniform(-15.0, 15.0),
            rng.uniform(22.0, 35.0),
            rng.uniform(3.4, 4.2),
            1.6,
            th,
        ));
    }
    union(&parts)
}

/// Barley clump: six to eight splayed stalks, each with a bearded ear at the tip.
fn barley(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let rs = cfg.r_haft(0.45);
    let mut parts = vec![cyl(x, y, z - 0.3, 1.0, 1.0, 16)];
    for _ in 0..rng.integers(6, 9) {
        let az = rng.uniform(0.0, 2.0 * PI);
        let lean = rng.uniform(0.05, 0.3);
        let ln = rng.uniform(5.0, 7.0);
        let top = v(x + az.cos() * ln * lean, y + az.sin() * ln * lean, z + ln);
        parts.push(rod(v(x, y, z + 0.3), top, rs, 10));
        let dv = (top - v(x, y, z)) / (top - v(x, y, z)).len();
        parts.push(rod(top - dv * 0.3, top + dv * 1.8, cfg.pick(0.6, 0.75), 10));
    }
    union(&parts)
}

/// Cabbage: a round head wrapped by five flared outer leaves (thick enough that their
/// rounded edges stay above the minimum feature).
fn cabbage(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, r: f64) -> Manifold {
    let th = cfg.pick(1.2, 1.7);
    let mut parts = vec![sphere(r * 0.72, cfg.seg(24)).scale(1.0, 1.0, 0.85).translate(x, y, z + r * 0.75)];
    let a0 = rng.uniform(0.0, 72.0);
    for k in 0..5 {
        let az = a0 + 72.0 * k as f64 + rng.uniform(-10.0, 10.0);
        parts.push(leaf(cfg, x, y, z + 0.2, az, rng.uniform(50.0, 62.0), r * 1.6, r * 1.3, th));
    }
    union(&parts)
}

/// Planted rows on all three terraces: a hoed ridge per row with its plants.
fn crop_rows(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    // bottom terrace: turnips, three rows left of the lower stair
    for y in [-21.0, -17.2, -13.4] {
        let (x0, x1) = (-22.5, 8.0);
        parts.push(soil_ridge(x0, x1, y, ZA));
        for x in arange(x0 + 1.8, x1 - 1.0, 3.3) {
            parts.push({
                let x_a = x + rng.uniform(-0.3, 0.3);
                let y_a = y + rng.uniform(-0.3, 0.3);
                turnip(cfg, x_a, y_a, ZA + 0.8, rng)
            });
        }
    }
    // middle terrace: barley, either side of the upper stair
    for y in [-7.2, -3.4, -0.2] {
        for [x0, x1] in [[-22.5, S1X - 7.2], [S1X + 7.2, 22.5]] {
            // leave the stair foot clear
            if x1 - x0 > 6.0 && (y < -4.0 || x0 > S1X) {
                parts.push(soil_ridge(x0, x1, y, ZB));
                for x in arange(x0 + 1.6, x1 - 1.0, 2.9) {
                    parts.push({
                        let x_a = x + rng.uniform(-0.3, 0.3);
                        let y_a = y + rng.uniform(-0.2, 0.2);
                        barley(cfg, x_a, y_a, ZB + 0.8, rng)
                    });
                }
            }
        }
    }
    // top terrace: cabbages beside the hut
    for y in [8.0, 13.0, 18.0] {
        let (x0, x1) = (6.0, 22.5);
        parts.push(soil_ridge(x0, x1, y, ZC));
        for x in arange(x0 + 2.3, x1 - 1.5, 4.0) {
            parts.push({
                let x_a = x + rng.uniform(-0.3, 0.3);
                let y_a = y + rng.uniform(-0.3, 0.3);
                cabbage(cfg, x_a, y_a, ZC + 0.7, rng, 1.9)
            });
        }
    }
    union(&parts)
}

/// Clay storage jar: swelling body, rolled rim, open mouth.
fn terrace_jar(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let seg = cfg.seg(32);
    let body = hull(&[
        cyl(x, y, z, r * 0.7, 0.5, seg),
        sphere(r, seg).scale(1.0, 1.0, 0.9).translate(x, y, z + h * 0.45),
        cyl(x, y, z + h - 1.0, r * 0.6, 0.5, seg),
    ]);
    let rim = cyl(x, y, z + h - 0.9, r * 0.72, 1.0, seg);
    let mouth = cyl(x, y, z + h - 2.6, r * 0.72 - cfg.fdm_min(0.7, 1.0), 4.0, seg);
    diff(&union(&[body, rim]), &[mouth])
}

/// Pulled turnip lying in a basket: a round root with a tuft of cut stalks.
fn turnip_head(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let r = 1.1;
    let root = sphere(r, cfg.seg(16)).scale(1.0, 1.0, 0.9).translate(x, y, z + r * 0.8);
    let tuft = rod(
        v(x, y, z + r * 1.4),
        v(x + rng.uniform(-0.6, 0.6), y + rng.uniform(-0.6, 0.6), z + r * 1.4 + 1.4),
        cfg.r_haft(0.5),
        10,
    );
    union(&[root, tuft])
}

/// Small dry-stone store with a plank door (leaf open), a carved lintel, a dressed window on
/// the east side and a slit on the west. Inside: flagged floor, grain sacks along the back wall,
/// storage jars and a basket of turnips. Built in hut-local coords (floor at z = 0).
fn store_hut(cfg: &Cfg, seed: i64, rng: &mut Rng) -> Manifold {
    let door = Opening { kind: "door", u: DOOR_U, z0: FLOOR, w: 12.0, h: 30.0, leaf: "right", ..Opening::default() };
    let faces = vec![
        ("front", vec![door.clone()]),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 17.0, w: 5.0, h: 6.5, ..Opening::default() }]),
        ("left", vec![Opening { kind: "slit", u: 1.5, z0: 17.0, w: 1.6, h: 8.0, ..Opening::default() }]),
    ];
    let body = drystone_walls(cfg, HW, HD, HH, &faces, rng, seed + 11, T, FLOOR, "kit");
    let body = &body - &floor_flags(HW, HD, FLOOR, rng, T, 5.0);
    let u_ = DOOR_U;
    let zl = FLOOR + door.h + 1.4;
    let lint = stone(u_ - 8.5, u_ + 8.5, zl, zl + 3.2, 1.1, 0.3);
    let lint = diff(&lint, &[rune_band(cfg, u_ - 7.8, u_ + 7.8, zl + 0.2, zl + 3.0, -1.1, 3.0)]);
    let sill = stone(u_ - 7.0, u_ + 7.0, 0.0, FLOOR, 2.0, T);
    let body = &body + &on_face(&union(&[lint, sill]), "front", HW, HD);
    let (ix, iy) = (HW / 2.0 - T, HD / 2.0 - T);
    let mut inner: Vec<Manifold> = Vec::new();
    for (k, sx) in arange(-ix + 3.0, ix - 6.0, 4.4).into_iter().enumerate() {
        inner.push(sack(cfg, sx, iy - 2.2 - modulo(k as f64, 2.0) * 0.4, FLOOR - 0.2, 4.6, 3.8, rng.uniform(6.0, 7.0)));
    }
    inner.push(sack(cfg, ix - 3.0, iy - 6.6, FLOOR - 0.2, 4.6, 3.8, 6.2));
    inner.extend([
        terrace_jar(cfg, -ix + 2.3, -iy + 2.3, FLOOR - 0.2, 1.8, 5.6),
        terrace_jar(cfg, -ix + 2.3, -iy + 6.4, FLOOR - 0.2, 1.5, 4.6),
        terrace_jar(cfg, -ix + 5.9, -iy + 2.2, FLOOR - 0.2, 1.4, 4.4),
    ]);
    inner.push(basket(
        cfg,
        ix - 3.4,
        -iy + 3.4,
        FLOOR - 0.2,
        rng,
        2.8,
        3.2,
        Some(&(|x, y, z, rng| turnip_head(cfg, x, y, z, rng))),
    ));
    union(&[vec![body], inner].concat())
}

/// Field hoe leaning on a wall: a haft from foot to top and an iron blade at the foot.
fn hoe(cfg: &Cfg, foot: [f64; 3], top: [f64; 3]) -> Manifold {
    let (foot, top) = (V3(foot), V3(top));
    let rh = cfg.r_haft(0.5);
    let dv = (top - foot) / (top - foot).len();
    let haft = rod(foot + dv * 1.2, top, rh, 12);
    let blade = bx(-1.6, 1.6, -0.5, -0.5 + cfg.fdm_min(0.6, 1.0), 0.0, 3.2).translate(foot[0], foot[1], foot[2]);
    let socket = rod(foot + dv * 0.6, foot + dv * 2.0, rh + 0.35, 12);
    union(&[haft, blade, socket])
}

fn gravel(cfg: &Cfg, zones: &[[f64; 5]], rng: &mut Rng, n: f64) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    let zt = zones.iter().copied().map(|z| (z[1] - z[0]) * (z[3] - z[2])).sum::<f64>();
    for [x0, x1, y0, y1, zg] in zones.iter().copied() {
        let k = (n * (x1 - x0) * (y1 - y0) / zt) as i64;
        for _ in 0..k {
            let (gx, gy) = (rng.uniform(x0, x1), rng.uniform(y0, y1));
            let r = rng.uniform(cfg.pick(0.5, 0.8), cfg.pick(1.0, 1.3));
            let st = sphere(1.0, 10).scale(r * rng.uniform(0.8, 1.3), r, r * rng.uniform(0.4, 0.6));
            out.push(st.rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(gx, gy, zg - 0.15));
        }
    }
    union(&out)
}
