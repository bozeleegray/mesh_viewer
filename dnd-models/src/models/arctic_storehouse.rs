//! Half-Buried Storehouse (2x2). Pieces: base, roof.
use crate::geom::{V3, v};
use crate::kits::arctic_shore::G;
use crate::kits::arctic_village::{bundle, drift, icicle, pot, snow_cap};
use crate::kits::desert::{lip, lip_gap, xprism};
use crate::kits::mountain::{barrel, sack};
use crate::kits::swamp::wooden_crate;
use crate::kits::village::{T, arange, at, bevel_plate, bx, cyl, cyl_x, diff, hull, section, sphere, union};
use crate::kits::village_terrain::SNOW;
use crate::kits::village_walls::door_leaf;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// room floor
const ZF: f64 = SNOW;
/// frozen ground top
const ZG: f64 = SNOW + 6.0;
/// eaves = berm crest
const ZE: f64 = ZF + 34.0;
/// room interior half-width
const IX: f64 = 13.0;
/// room interior y range
const IY0: f64 = -6.0;
/// room interior y range
const IY1: f64 = 13.0;
/// trench half-width
const TX: f64 = 5.6;
/// door half-width and height
const DX: f64 = 4.2;
/// door half-width and height
const DZ: f64 = 31.0;
/// front wall outer face (end of the trench)
const YW: f64 = IY0 - T;
/// berm foot (half-width, front, back)
const BX0: f64 = 24.4;
/// berm foot (half-width, front, back)
const BY0: f64 = -20.0;
/// berm foot (half-width, front, back)
const BY1: f64 = 24.2;
/// berm crest (half-width, front, back)
const KX: f64 = IX + T;
/// berm crest (half-width, front, back)
const KY0: f64 = IY0 - T;
/// berm crest (half-width, front, back)
const KY1: f64 = IY1 + T;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 206;
    let mut rng = Rng::new(seed as u64);
    Ok(Built {
        pieces: vec![("base", store_base(cfg, &mut rng)), ("roof", store_roof(cfg, &mut Rng::new((seed + 1) as u64)))],
        info: Vec::new(),
    })
}

/// n low snow drifts lying on a surface at z inside +/-hx, +/-hy, kept off keep.
fn ground_drifts(cfg: &Cfg, hx: f64, hy: f64, z: f64, rng: &mut Rng, keep: &Manifold, n: i64) -> Vec<Manifold> {
    let mut parts = Vec::new();
    for _ in 0..n {
        let (a, b, c) = (rng.uniform(3.5, 6.0), rng.uniform(2.0, 3.2), rng.uniform(0.8, 1.3));
        for _ in 0..100 {
            let x = rng.uniform(-hx + 1.0 + a, hx - 1.0 - a);
            let y = rng.uniform(-hy + 1.0 + a, hy - 1.0 - a);
            let m = drift(cfg, x, y, z - 0.1, a, b, c, rng.uniform(0.0, 180.0));
            if (&m ^ keep).is_empty() {
                parts.push(m);
                break;
            }
        }
    }
    parts
}

fn berm() -> Manifold {
    hull(&[bx(-BX0, BX0, BY0, BY1, ZG - 0.3, ZG), bx(-KX, KX, KY0, KY1, ZE - 0.01, ZE)])
}

/// Point on the berm surface: side 'l', 'r' or 'b', f in 0..1 from foot to crest, u in 0..1 along
/// the side. Returns (point, outward unit normal).
fn slope_point(side: &'static str, f: f64, u: f64) -> (V3, V3) {
    let z = ZG + (ZE - ZG) * f;
    if matches!(side, "l" | "r") {
        let s = if side == "l" { -1.0 } else { 1.0 };
        let x = s * (BX0 + (KX - BX0) * f);
        let (y0, y1) = (BY0 + (KY0 - BY0) * f, BY1 + (KY1 - BY1) * f);
        let n = v(s * (ZE - ZG), 0.0, BX0 - KX);
        return (v(x, y0 + (y1 - y0) * u, z), n / n.len());
    }
    let x0 = BX0 + (KX - BX0) * f;
    let y = BY1 + (KY1 - BY1) * f;
    let n = v(0.0, ZE - ZG, BY1 - KY1);
    (v(-x0 + 2.0 * x0 * u, y, z), n / n.len())
}

/// Flattened ellipsoid (a, b in the surface, c along the normal n) centered at p.
fn tilted(cfg: &Cfg, p: V3, n: V3, a: f64, b: f64, c: f64) -> Manifold {
    let e = sphere(1.0, cfg.seg(20)).scale(a, b, c);
    let tilt = n[0].hypot(n[1]).atan2(n[2]).to_degrees();
    let yaw = n[1].atan2(n[0]).to_degrees();
    at(&e.rotate(0.0, tilt, 0.0).rotate(0.0, 0.0, yaw), p)
}

fn store_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let ground = bevel_plate(-G, G, -G, G, ZG, 0.6);
    let berm_ = berm();
    let solid = union(&[ground, berm_]);
    let mut adds = Vec::new();
    let mut cuts = Vec::new();
    // stones and snow patches on the slopes
    for (side, n_st, n_sn) in [("l", 4, 3), ("r", 4, 3), ("b", 5, 3)] {
        // turf tussocks
        for _ in 0..n_st + 3 {
            let (p, nn) = slope_point(side, rng.uniform(0.05, 0.9), rng.uniform(0.1, 0.9));
            let r = rng.uniform(0.9, 1.4);
            adds.push(tilted(cfg, p - nn * 0.15, nn, r, r, 0.55 * r));
        }
        for _ in 0..n_st {
            let (p, nn) = slope_point(side, rng.uniform(0.1, 0.8), rng.uniform(0.15, 0.85));
            let r = rng.uniform(1.0, 1.6);
            adds.push(tilted(cfg, p, nn, r, r * 0.8, 0.7 * r));
        }
        for _ in 0..n_sn {
            let (p, nn) = slope_point(side, rng.uniform(0.25, 0.9), rng.uniform(0.15, 0.85));
            adds.push(tilted(cfg, p - nn * 0.2, nn, rng.uniform(1.6, 2.6), rng.uniform(2.6, 4.2), cfg.pick(0.7, 1.0)));
        }
    }
    // the room, dug in to the floor
    cuts.push(bx(-IX, IX, IY0, IY1, ZF, ZE + 10.0));
    // the trench through the front of the berm and the door
    cuts.push(bx(-TX, TX, BY0 - 0.5, YW, ZF, ZE + 10.0));
    cuts.push(bx(-DX, DX, YW - 1.0, IY0 + 0.1, ZF, ZF + DZ));
    let mut m = diff(&solid, &cuts);
    // floor (resin: floorboard grooves)
    if !cfg.fdm {
        m = diff(
            &m,
            &arange(-IX + 3.0, IX - 0.5, 3.0)
                .into_iter()
                .map(|x| bx(x - 0.17, x + 0.17, IY0 - 0.1, IY1 + 0.1, ZF - 0.3, ZF + 0.1))
                .collect::<Vec<_>>(),
        );
    }
    // steps down to the landing in front of the door
    for (k, [y0, y1]) in [[BY0 - 0.5, BY0 + 2.5], [BY0 + 2.5, BY0 + 5.5]].into_iter().enumerate() {
        let zt = ZG - 2.0 * (k + 1) as f64;
        adds.push(bx(-TX - 0.1, TX + 0.1, y0, y1, ZF - 0.3, zt));
    }
    adds.push(snow_cap(cfg, -TX + 1.6, BY0 + 1.0, ZG - 2.0, 1.4, 1.1, 0.6));
    adds.push(snow_cap(cfg, TX - 1.8, BY0 + 4.2, ZG - 4.0, 1.5, 1.0, 0.6));
    // stake revetment along both trench walls, each standing 1.0 mm above the berm front face
    let sr = 0.9;
    let mut stakes = Vec::new();
    for sx in [-1.0, 1.0] {
        for y in arange(BY0 + 1.3, YW - 0.6, 2.0) {
            let zs = ZG + (ZE - ZG) * ((y - BY0) / (KY0 - BY0)).min(1.0);
            stakes.push(cyl(sx * (TX + 0.3), y, ZF - 0.3, sr, zs + 1.0 - ZF, cfg.seg(16)));
        }
    }
    adds.push(union(&stakes));
    // door: jamb posts, log lintel with blunt icicles, plank leaf standing open inside
    for s in [-1.0, 1.0] {
        adds.push(bx(s * (DX + 0.2) - 0.8, s * (DX + 0.2) + 0.8, YW - 1.0, YW + 0.4, ZF - 0.1, ZF + DZ + 0.2));
    }
    let zl = ZF + DZ + 1.1;
    adds.push(cyl_x(YW - 0.9, zl, 1.1, -TX - 0.3, TX + 0.3, cfg.seg(24)));
    for [x, l] in [[-DX - 0.2, 2.0], [0.6, 1.4], [DX + 0.2, 1.8]] {
        adds.push(icicle(cfg, x, YW - 0.9, zl - 0.8, l));
    }
    let leaf = door_leaf(cfg, -(DX + 0.3 + 8.4), -(DX + 0.3), ZF, ZF + DZ - 0.4).rotate(0.0, 0.0, 180.0).translate(0.0, IY0, 0.0);
    adds.push(leaf);
    // corner posts
    let ps = 1.8;
    for sx in [-1.0, 1.0] {
        for y in [IY0, IY1] {
            adds.push(bx(
                sx * IX - ps * f64::from(sx > 0.0),
                sx * IX + ps * f64::from(sx < 0.0),
                y - ps * f64::from(y > 0.0),
                y + ps * f64::from(y < 0.0),
                ZF - 0.1,
                ZE,
            ));
        }
    }
    // shelf on the back wall, corbelled at 45 degrees, with pots
    let sz = ZF + 14.0;
    let sd = 3.4;
    adds.push(hull(&[
        bx(-IX + 2.0, IX - 2.0, IY1 - 0.1, IY1 + 0.1, sz - sd - 0.01, sz - sd),
        bx(-IX + 2.0, IX - 2.0, IY1 - sd, IY1 + 0.1, sz - 1.2, sz),
    ]));
    for x in [-8.0, -4.2, 3.0, 7.0] {
        adds.push(pot(cfg, x, IY1 - 1.8, sz, 1.4, 2.4));
    }
    // stores on the floor
    adds.extend([
        barrel(cfg, -9.6, 9.6, ZF - 0.1, 2.4, 7.6),
        barrel(cfg, -9.6, 4.4, ZF - 0.1, 2.4, 7.6),
        barrel(cfg, -4.6, 10.0, ZF - 0.1, 2.4, 7.6),
    ]);
    adds.extend([sack(cfg, 9.2, 9.8, ZF - 0.1, 4.6, 3.8, 6.5), sack(cfg, 9.6, 4.6, ZF - 0.1, 4.2, 3.6, 5.8)]);
    adds.extend([
        bundle(cfg, 1.0, 9.6, ZF, 3.6, 1.8, 1.6, 8.0, &[-0.5, 0.0, 0.5]),
        bundle(cfg, 9.0, -1.0, ZF, 3.0, 1.6, 1.5, 85.0, &[-0.4, 0.4]),
    ]);
    adds.push(wooden_crate(cfg, -9.0, -2.4, ZF - 0.1, 5.0, 4.6, 4.6));
    // locating lip for the roof
    adds.push(lip(cfg, -IX, IX, IY0, IY1, ZE, 0.0));
    // drifts at the berm foot and on the ground
    let keep = union(&[berm().translate(0.0, 0.0, -0.2), bx(-TX - 1.5, TX + 1.5, -G, YW, 0.0, 60.0)]);
    adds.extend([
        drift(cfg, -BX0 + 1.0, 4.0, ZG - 0.1, 2.0, 6.0, 1.4, 0.0),
        drift(cfg, BX0 - 1.0, -6.0, ZG - 0.1, 2.0, 5.0, 1.3, 0.0),
        drift(cfg, -12.0, BY1 - 0.4, ZG - 0.1, 6.0, 1.2, 1.2, 0.0),
    ]);
    adds.extend(ground_drifts(cfg, G - 1.0, G - 1.0, ZG, rng, &keep, 2));
    &union(&[vec![m], adds].concat()) ^ &bx(-G, G, -G, G, 0.0, 200.0)
}

fn sod_top(y: f64) -> f64 {
    let yc = (KY0 + KY1) / 2.0;
    let hy = (KY1 - KY0) / 2.0 + 1.6;
    ZE + 2.4 + 6.0 * (1.0 - (y - yc).abs() / hy)
}

fn store_roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let yc = (KY0 + KY1) / 2.0;
    let (y0, y1) = (KY0 - 1.6, KY1 + 1.6);
    let (x0, x1) = (-KX - 1.4, KX + 1.4);
    let (e, rise) = (2.4, 6.0);
    let roof = xprism(&section(&[[y0, ZE], [y1, ZE], [y1, ZE + e], [yc, ZE + e + rise], [y0, ZE + e]]), x0, x1);
    let beta = rise.atan2(yc - y0).to_degrees();
    let mut cuts = vec![lip(cfg, -IX, IX, IY0, IY1, ZE, lip_gap(cfg))];
    // sod strips along both slopes
    if !cfg.fdm {
        for y in arange(y0 + 2.6, y1 - 1.0, 2.6) {
            if (y - yc).abs() < 1.2 {
                continue;
            }
            cuts.push(cyl_x(y, sod_top(y), 0.25, x0 - 1.0, x1 + 1.0, cfg.seg(8)));
        }
    }
    let roof = diff(&roof, &cuts);
    let mut parts = vec![roof];
    // eave retaining logs
    let lr = 1.0;
    for ye in [y0 + 0.9, y1 - 0.9] {
        parts.push(cyl_x(ye, sod_top(ye) + 0.3, lr, x0 + 0.2, x1 - 0.2, cfg.seg(20)));
    }
    // tussocks and snow patches on the slopes, tilted to the slope
    let sph = sphere(1.0, cfg.seg(20));
    for _ in 0..14 {
        let y = rng.uniform(y0 + 2.4, y1 - 2.4);
        let x = rng.uniform(x0 + 1.5, x1 - 1.5);
        let r = rng.uniform(0.8, 1.3);
        let tilt = if y < yc { -beta } else { beta };
        parts.push(sph.scale(r, r, 0.6 * r).rotate(tilt, 0.0, 0.0).translate(x, y, sod_top(y) - 0.1));
    }
    for [x, y, a, b] in [
        [-10.0, yc - 4.0, 3.4, 2.0],
        [-2.0, yc + 5.0, 4.0, 2.2],
        [7.0, yc - 6.5, 3.0, 1.8],
        [11.0, yc + 3.0, 3.2, 2.0],
        [2.5, yc - 2.0, 2.6, 1.6],
        [-11.5, yc + 6.5, 2.8, 1.6],
    ] {
        let tilt = if y < yc { -beta } else { beta };
        parts.push(sph.scale(a, b, cfg.pick(0.8, 1.0)).rotate(tilt, 0.0, 0.0).translate(x, y, sod_top(y) - 0.1));
    }
    // ridge drift
    parts.push(cyl_x(yc, ZE + e + rise - 0.4, 1.6, x0 + 0.6, x1 - 0.6, cfg.seg(24)));
    union(&parts)
}
