//! Japan-Inspired Village (#230): Bathhouse (#240, `jp_bathhouse`, 3x2).
//!
//! A timber-and-plaster bathing hall with an outdoor hot-spring pool. The hall stands on the left of a
//! packed-earth plate under a removable round-tile hip-and-gable roof with lifted corners (curved roof
//! kit, village_hip::hip_roof, #136). Its front entrance is hung with a two-panel split curtain
//! (`jp_shop._curtain`); a plank door slid open on the right face leads out over a duckboard walk to
//! the pool. Inside: a plank floor with a drain channel, a large hooped wooden tub of steaming water
//! (plank grooves, two iron hoops, a rim board and a step), low stools, buckets, a water trough with a
//! bamboo spout, and a changing corner with a shelf of baskets and a bench. Outside: an irregular
//! hot-spring pool sunk into the plate, edged with weathered rocks, a water spout of stacked stones and
//! ripples, enclosed by a bamboo fence (close-set canes on posts with two binding rails) on the three
//! outer sides, with an opening at the front.
//! Detail pass (#568): node rings on the canes, a roofed lintel over the yard opening and a bamboo privacy
//! screen inside it; varied edging rocks with a few boulders and moss patches; steam wisps and more ripple
//! rings on the water; a bamboo pipe on a post at the spout; a pent roof on brackets over the side
//! door; a stone pedestal lantern in the yard. Two pieces: walls (plate, pool, fence, hall and interior)
//! and roof. Original design; not a copy of a specific building.
use crate::geom::{modulo, v, V3};
use crate::kits::japan::{curtain, lantern_pedestal, pits, rock, sliding_door};
use crate::kits::village::{
    arange, at, bx, cone, cyl, cyl_y, diff, face_ops, hull, minmax, on_face, prism, rod, section, sign, sphere, union, DRESS,
    FLOOR, T,
};
use crate::kits::village_hip::{gable_outline, hip_roof};
use crate::kits::village_masonry::{lattice_screen, plaster_timber_texture};
use crate::kits::village_walls::{floorboards, shell};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// plate half sizes
const HX: f64 = 37.8;
/// plate half sizes
const HY: f64 = 25.1;
/// plate top
const PH: f64 = 3.2;
/// pool center and half axes
const PCX: f64 = 19.0;
/// pool center and half axes
const PA: f64 = 12.0;
/// pool center and half axes
const PCY: f64 = 1.0;
/// pool center and half axes
const PB: f64 = 14.5;
/// pool water surface
const ZW: f64 = 1.4;
/// fence line on the hall side (x); the fence runs round the pool yard
const FX0: f64 = 0.5;
/// hall shell
const W: f64 = 32.0;
/// hall shell
const D: f64 = 30.0;
/// hall shell
const HW: f64 = 36.0;
/// hall center
const CX: f64 = -18.5;
/// hall center
const CY: f64 = 3.0;
const OE: f64 = 3.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(240);
    let walls_ = union(&[
        plate(cfg, &mut rng),
        edging(cfg, &mut rng),
        fence(cfg),
        walls(cfg),
        duckboard(cfg),
        lantern_pedestal(cfg, 30.5, -18.5),
    ]);
    Ok(Built { pieces: vec![("walls", walls_), ("roof", roof(cfg))], info: Vec::new() })
}

fn pool_pts(n: i64, grow: f64) -> Vec<[f64; 2]> {
    let mut pts: Vec<[f64; 2]> = Vec::new();
    for i in 0..n {
        let t = 2.0 * PI * i as f64 / n as f64;
        let r = 1.0 + 0.09 * (2.0 * t + 0.4).sin() + 0.07 * (3.0 * t + 1.9).sin();
        pts.push([PCX + (PA * r + grow) * t.cos(), PCY + (PB * r + grow) * t.sin()]);
    }
    pts
}

fn pool_solid(z0: f64, z1: f64, grow: f64) -> Manifold {
    Manifold::extrude(&section(&pool_pts(72, grow)), z1 - z0).translate(0.0, 0.0, z0)
}

fn plate(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let plate = bx(-HX, HX, -HY, HY, 0.0, PH);
    let plate = &plate - &pool_solid(ZW, PH + 1.0, 0.0);
    let plate = &plate - &pits(cfg, -HX + 0.5, HX - 0.5, -HY + 0.5, HY - 0.5, PH, rng, 0.1);
    // ripples round the falling stream, the entry stones and the middle of the pool
    let [rw, rh] = cfg.choose([0.75, 0.2], [1.1, 0.3]);
    let mut deco: Vec<Manifold> = Vec::new();
    for (sx, sy, nk) in [(PCX + 5.5, PCY + 6.1, 3), (PCX - 5.5, PCY - 9.5, 2), (PCX - 2.0, PCY + 1.5, 2)] {
        for k in 0..nk {
            let r = 1.8 + k as f64 * cfg.pick(1.5, 2.2);
            deco.push(&cyl(sx, sy, ZW - 0.1, r + rw / 2.0, rh + 0.1, 48) - &cyl(sx, sy, ZW - 0.2, r - rw / 2.0, rh + 0.4, 48));
        }
    }
    let pool = pool_solid(ZW - 0.2, ZW + 1.0, 0.01);
    union(&[vec![plate], deco.iter().map(|d| d ^ &pool).collect::<Vec<_>>()].concat())
}

/// Moss patch on the plate: a low cluster of flattened domes.
fn moss(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let r = cfg.pick(0.7, 0.9);
    union(
        &(0..6)
            .map(|_| {
                sphere(1.0, 12).scale(r * rng.uniform(1.0, 1.6), r * rng.uniform(1.0, 1.6), r * 0.6).translate(
                    x + rng.uniform(-1.4, 1.4),
                    y + rng.uniform(-1.4, 1.4),
                    PH - 0.1,
                )
            })
            .collect::<Vec<_>>(),
    )
}

/// Rising steam wisp over the pool: a chain of hulled spheres drifting sideways and thinning upward.
fn steam(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let n = 5;
    let [r0, r1] = cfg.choose([0.75, 0.5], [1.05, 0.85]);
    let ph = rng.uniform(0.0, 2.0 * PI);
    let pts = (0..n + 1)
        .map(|i| [x + 0.6 * (ph + 1.1 * i as f64).sin(), y + 0.4 * (ph + 0.9 * i as f64).cos(), ZW - 0.1 + 2.3 * i as f64])
        .collect::<Vec<_>>();
    let mut segs: Vec<Manifold> = Vec::new();
    for i in 0..n {
        let ra = r0 + (r1 - r0) * i as f64 / n as f64;
        let rb = r0 + (r1 - r0) * (i as f64 + 1.0) / n as f64;
        segs.push(hull(&[at(&sphere(ra, 12), V3(pts[i as usize])), at(&sphere(rb, 12), V3(pts[(i + 1) as usize]))]));
    }
    union(&segs)
}

fn edging(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    for (i, [x, y]) in pool_pts(30, 0.2).into_iter().enumerate() {
        if y < PCY - 10.0 && (x - (PCX - 6.0)).abs() < 4.0 {
            // entry steps stay clear
            continue;
        }
        let s: f64;
        let h: f64;
        if i % 7 == 3 {
            // a few large boulders
            s = 3.6;
            h = 6.0;
        } else {
            s = rng.uniform(1.2, 3.0);
            h = rng.uniform(2.6, 4.8);
        }
        out.push({
            let ry_a = s * rng.uniform(0.7, 1.0);
            let yaw_a = rng.uniform(0.0, 180.0);
            rock(cfg, x, y, ZW + 0.3, s, ry_a, h, rng, yaw_a)
        });
        if i % 3 == 0 {
            let (ox, oy) = (x - PCX, y - PCY);
            let on = ox.hypot(oy);
            out.push(moss(cfg, x + 2.2 * ox / on, y + 2.2 * oy / on, rng));
        }
    }
    // stacked-stone spout at the back; a bamboo pipe on a post runs out over the pool
    let (sx, sy) = (PCX + 5.5, PCY + 13.0);
    out.push(rock(cfg, sx - 0.5, sy + 1.5, PH, 3.2, 2.6, 4.5, rng, 20.0));
    out.push(rock(cfg, sx + 0.3, sy + 1.2, PH + 3.6, 2.2, 1.9, 3.2, rng, 70.0));
    let rp = cfg.r_haft(0.8);
    let z_at = |yy: f64| -> f64 { PH + 6.4 - 0.8 * (sy + 0.4 - yy) / 6.4 };
    let pipe = rod(v(sx, sy + 0.4, PH + 6.4), v(sx, sy - 6.0, PH + 5.6), rp, 16);
    let hw = cfg.pick(0.25, 0.5);
    let nodes = [sy - 1.6, sy - 4.2]
        .into_iter()
        .map(|yy| cyl_y(sx, z_at(yy), rp + cfg.pick(0.2, 0.3), yy - hw, yy + hw, cfg.seg(48)))
        .collect::<Vec<_>>();
    // a single post holds the pipe
    let legs = vec![cyl(sx, sy - 4.0, ZW - 0.1, cfg.pick(0.6, 0.75), z_at(sy - 4.0) - ZW, 12)];
    let stream = hull(&[
        cyl(sx, sy - 6.2, PH + 5.0, cfg.pick(0.5, 0.6), 0.6, 16),
        cyl(sx, sy - 6.9, ZW - 0.1, cfg.pick(0.8, 0.9), 0.5, 16),
    ]);
    // steam rising from the water
    let steam_ = vec![steam(cfg, PCX - 4.0, PCY - 2.0, rng), steam(cfg, PCX + 1.0, PCY - 6.0, rng)];
    // entry steps of flat stones into the pool
    let (ex, ey) = (PCX - 6.0, PCY - PB + 1.0);
    let steps = vec![
        rock(cfg, ex, ey - 1.5, PH - 0.6, 3.0, 2.0, 1.2, rng, 5.0),
        rock(cfg, ex + 0.5, ey + 1.5, ZW + 0.2, 2.6, 1.9, 1.4, rng, -10.0),
    ];
    union(&[out, vec![pipe, stream], nodes, legs, steam_, steps].concat())
}

/// One straight run of bamboo fence: close-set canes with node rings, two binding rails each side,
/// posts with capped tops.
fn fence_run(cfg: &Cfg, xa: f64, ya: f64, xb: f64, yb: f64, hgt: f64, rc: f64, pitch: f64) -> Vec<Manifold> {
    let mut parts: Vec<Manifold> = Vec::new();
    let l = (xb - xa).hypot(yb - ya);
    let (ux, uy) = ((xb - xa) / l, (yb - ya) / l);
    let (nx, ny) = (-uy, ux);
    let n = (l / pitch).floor() as i64;
    for k in 0..n + 1 {
        let (x, y) = (xa + ux * k as f64 * pitch, ya + uy * k as f64 * pitch);
        let h = hgt - 0.6 * (k % 3 == 1) as i64 as f64;
        parts.push(cyl(x, y, PH - 0.2, rc, h, 12));
        for mut zn in [PH + 2.2, PH + 7.6, PH + 12.6] {
            zn += 0.9 * modulo(k as f64, 2.0);
            if zn < PH + h - 0.8 {
                parts.push(cyl(x, y, zn, rc + cfg.pick(0.2, 0.25), cfg.fdm_min(0.6, 1.0), 12));
            }
        }
    }
    for s in [-1.0, 1.0] {
        for z in [PH + 0.27 * hgt, PH + 0.73 * hgt] {
            let off = s * (rc + cfg.pick(0.45, 0.55));
            parts.push(rod(v(xa + nx * off, ya + ny * off, z), v(xb + nx * off, yb + ny * off, z), cfg.pick(0.5, 0.6), 10));
        }
    }
    let npst = ((l / 9.0).round_ties_even() as i64).max(1);
    for k in 0..npst + 1 {
        let (x, y) = (xa + ux * l * k as f64 / npst as f64, ya + uy * l * k as f64 / npst as f64);
        parts.push(&cyl(x, y, PH - 0.2, 1.1, hgt + 0.8, 16) + &cone(x, y, PH + hgt + 0.5, 1.3, cfg.pick(0.6, 1.1), 0.8, 16));
    }
    parts
}

/// Bamboo fence round the pool yard, a roofed lintel over the front opening and a free-standing
/// bamboo screen inside it.
fn fence(cfg: &Cfg) -> Manifold {
    let rc = cfg.pick(0.6, 0.7);
    let hgt = 15.0;
    let pitch = 2.0 * rc + cfg.pick(0.25, 0.45);
    // back
    // right
    // front right of the opening
    // front left of the opening
    let runs = vec![
        [[FX0, HY - 1.5], [HX - 1.5, HY - 1.5]],
        [[HX - 1.5, HY - 1.5], [HX - 1.5, -HY + 1.5]],
        [[HX - 1.5, -HY + 1.5], [24.0, -HY + 1.5]],
        [[10.0, -HY + 1.5], [FX0, -HY + 1.5]],
    ];
    let mut parts: Vec<Manifold> = Vec::new();
    for [[xa, ya], [xb, yb]] in runs.iter().copied() {
        parts.extend(fence_run(cfg, xa, ya, xb, yb, hgt, rc, pitch));
    }
    // gateway: a lintel on the two end posts of the opening with a small ridged cap
    parts.push(bx(9.0, 25.0, -HY + 0.6, -HY + 2.4, PH + hgt + 1.3, PH + hgt + 2.5));
    parts.push(hull(&[
        bx(8.4, 25.6, -HY + 0.1, -HY + 2.9, PH + hgt + 2.5, PH + hgt + 2.5 + cfg.pick(0.4, 1.0)),
        bx(8.8, 25.2, -HY + 1.4, -HY + 1.6, PH + hgt + 4.0, PH + hgt + 4.1),
    ]));
    // free-standing privacy screen inside the opening
    parts.extend(fence_run(cfg, 17.0, -19.5, 25.0, -19.5, 11.0, rc, pitch));
    union(&parts)
}

/// Large hooped wooden tub: plank walls, rim board, two iron hoops, hot water and a step.
fn tub(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, h: f64) -> Manifold {
    let tw = cfg.fdm_min(1.2, 1.4);
    let outer = bx(x0, x1, y0, y1, z0 - 0.1, z0 + h);
    let inner = bx(x0 + tw, x1 - tw, y0 + tw, y1 - tw, z0 + 1.4, z0 + h + 1.0);
    let tub = &outer - &inner;
    let g = cfg.pick(0.3, 0.6);
    let mut grooves: Vec<Manifold> = Vec::new();
    for x in arange(x0 + 2.2, x1 - 1.0, 2.2) {
        for yy in [y0, y1] {
            grooves.push(bx(x - g / 2.0, x + g / 2.0, yy - 0.3, yy + 0.3, z0 + 0.3, z0 + h - 0.3));
        }
    }
    for y in arange(y0 + 2.2, y1 - 1.0, 2.2) {
        for xx in [x0, x1] {
            grooves.push(bx(xx - 0.3, xx + 0.3, y - g / 2.0, y + g / 2.0, z0 + 0.3, z0 + h - 0.3));
        }
    }
    let tub = diff(&tub, &grooves);
    let hp = cfg.pick(0.3, 0.4);
    let hoops = [z0 + 1.2, z0 + h - 2.0]
        .into_iter()
        .map(|z| {
            &bx(x0 - hp, x1 + hp, y0 - hp, y1 + hp, z, z + cfg.fdm_min(0.7, 1.0))
                - &bx(
                    x0 + cfg.pick(0.1, 0.7),
                    x1 - cfg.pick(0.1, 0.7),
                    y0 + cfg.pick(0.1, 0.7),
                    y1 - cfg.pick(0.1, 0.7),
                    z - 1.0,
                    z + 2.0,
                )
        })
        .collect::<Vec<_>>();
    let rim = &bx(x0 - 0.4, x1 + 0.4, y0 - 0.4, y1 + 0.4, z0 + h, z0 + h + cfg.fdm_min(0.8, 1.2))
        - &bx(x0 + tw, x1 - tw, y0 + tw, y1 - tw, z0 + h - 1.0, z0 + h + 2.0);
    let water = bx(x0 + tw - 0.05, x1 - tw + 0.05, y0 + tw - 0.05, y1 - tw + 0.05, z0 + 1.3, z0 + h - 1.0);
    let step = bx((x0 + x1) / 2.0 - 3.0, (x0 + x1) / 2.0 + 3.0, y0 - 2.6, y0 + 0.1, z0 - 0.1, z0 + h / 2.0);
    union(&[vec![tub, rim, water, step], hoops].concat())
}

fn stool(cfg: &Cfg, x: f64, y: f64, z0: f64) -> Manifold {
    let seat = bx(x - 1.8, x + 1.8, y - 1.3, y + 1.3, z0 + 2.2, z0 + 2.2 + cfg.fdm_min(0.8, 1.2));
    let legs = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(x + s * 1.4 - 0.4, x + s * 1.4 + 0.4, y - 1.3, y + 1.3, z0 - 0.1, z0 + 2.3))
        .collect::<Vec<_>>();
    union(&[vec![seat], legs].concat())
}

fn bucket(cfg: &Cfg, x: f64, y: f64, z0: f64) -> Manifold {
    // FDM: 1.0 mm of wall round the hollow
    let r = cfg.pick(1.3, 1.6);
    let b = &cone(x, y, z0 - 0.1, r, r + 0.2, 2.4, cfg.seg(32)) - &cyl(x, y, z0 + 0.8, cfg.pick(0.9, 0.6), 3.0, cfg.seg(24));
    let hoop = cyl(x, y, z0 + 1.6 - cfg.pick(0.0, 0.3), r + 0.35, cfg.fdm_min(0.5, 1.0), cfg.seg(32));
    &b + &hoop
}

fn interior(cfg: &Cfg) -> Manifold {
    let (w, d) = (W, D);
    let (ix0, ix1, iy0, iy1) = (-w / 2.0 + T, w / 2.0 - T, -d / 2.0 + T, d / 2.0 - T);
    let zf = FLOOR;
    let mut parts = vec![tub(cfg, ix0 + 9.0, ix1 - 0.01, iy1 - 12.0, iy1 - 0.01, zf, 7.0)];
    parts.extend([stool(cfg, ix0 + 12.0, iy0 + 9.0, zf), stool(cfg, ix0 + 18.0, iy0 + 9.5, zf)]);
    parts.extend([
        bucket(cfg, ix0 + 12.0, iy0 + 12.5, zf),
        bucket(cfg, ix0 + 15.0, iy0 + 9.0, zf),
        bucket(cfg, ix1 - 2.0, iy0 + 9.0, zf),
    ]);
    // trough along the right wall with a bamboo spout from the wall
    let tx = ix1 - 2.0;
    let trough = &bx(tx - 1.8, ix1 + 0.01, iy0 + 11.0, iy0 + 15.0, zf - 0.1, zf + 3.0)
        - &bx(tx - 1.0, ix1 - cfg.fdm_min(0.6, 1.1), iy0 + 11.8, iy0 + 14.2, zf + 1.6, zf + 4.0);
    let spout = rod(v(ix1 + 0.1, iy0 + 13.0, zf + 7.0), v(tx - 0.2, iy0 + 13.0, zf + 5.2), cfg.r_haft(0.6), 12);
    parts.extend([trough, spout]);
    // changing corner: shelf of baskets on the back-left wall and a bench
    let (sx0, sx1) = (ix0, ix0 + 8.0);
    let shelf = [zf + 8.0, zf + 15.0]
        .into_iter()
        .map(|z| bx(sx0 - 0.01, sx1, iy1 - 3.2, iy1 + 0.01, z, z + cfg.fdm_min(0.8, 1.2)))
        .collect::<Vec<_>>();
    let sides = [sx0 + 0.5, sx1 - 0.5]
        .into_iter()
        .map(|x| bx(x - 0.5, x + 0.5, iy1 - 3.2, iy1 + 0.01, zf - 0.1, zf + 22.0))
        .collect::<Vec<_>>();
    let baskets = {
        let mut list = Vec::new();
        for k in 0..2 {
            for z in [zf + 8.0, zf + 15.0] {
                list.push(
                    &cone(sx0 + 2.2 + 3.4 * k as f64, iy1 - 1.6, z + cfg.fdm_min(0.8, 1.2) - 0.05, 1.4, 1.6, 2.6, cfg.seg(32))
                        - &cyl(sx0 + 2.2 + 3.4 * k as f64, iy1 - 1.6, z + 1.6, cfg.pick(1.0, 0.6), 3.0, cfg.seg(24)),
                );
            }
        }
        list
    };
    let bench = bx(ix0 - 0.01, ix0 + 3.0, iy0 + 4.0, iy1 - 5.0, zf + 3.4, zf + 4.6);
    let blegs = [iy0 + 5.0, iy1 - 6.0]
        .into_iter()
        .map(|y| bx(ix0 - 0.01, ix0 + 2.6, y - 0.5, y + 0.5, zf - 0.1, zf + 3.5))
        .collect::<Vec<_>>();
    let towel = bx(ix0 + 0.3, ix0 + 2.6, iy0 + 8.0, iy0 + 11.0, zf + 4.5, zf + 5.3);
    parts.extend(shelf);
    parts.extend(sides);
    parts.extend(baskets);
    parts.extend(blegs);
    parts.extend([bench, towel]);
    union(&parts)
}

fn walls(cfg: &Cfg) -> Manifold {
    let (w, d_) = (W, D);
    let mut body = shell(w, d_, HW, T, FLOOR, 0.0);
    let (du, dw) = (-4.0, 11.0);
    let door = bx(du - dw / 2.0, du + dw / 2.0, -0.1, T + 0.1, FLOOR, FLOOR + 30.5);
    // side door to the pool (right face, local u)
    let (su, sw) = (-5.0, 10.0);
    let sdoor = bx(su - sw / 2.0, su + sw / 2.0, -0.1, T + 0.1, FLOOR, FLOOR + 30.5);
    let wins = vec![
        ("front", vec![[9.0, 7.0]]),
        ("back", vec![[-7.0, 8.0], [7.0, 8.0]]),
        ("left", vec![[0.0, 9.0]]),
        ("right", vec![[8.0, 6.0]]),
    ];
    let mut adds: Vec<Manifold> = Vec::new();
    for face in ["front", "right", "back", "left"] {
        let l = if matches!(face, "front" | "back") { w } else { d_ };
        let mut cuts = face_ops(&wins, face)
            .iter()
            .copied()
            .map(|[u_, ww]| bx(u_ - ww / 2.0, u_ + ww / 2.0, -0.1, T + 0.1, 22.0, 29.0))
            .collect::<Vec<_>>();
        if face == "front" {
            cuts.push(door.clone());
        }
        if face == "right" {
            cuts.push(sdoor.clone());
        }
        for c in &cuts {
            body = &body - &on_face(c, face, w, d_);
        }
        adds.push(on_face(&plaster_timber_texture(cfg, l, FLOOR, HW, &cuts, 8.0, 0.6, true, 0.62), face, w, d_));
        for [u_, ww] in face_ops(&wins, face).iter().copied() {
            let fr = &bx(u_ - ww / 2.0 - 1.0, u_ + ww / 2.0 + 1.0, -cfg.fdm_min(0.8, 1.2), 0.05, 21.0, 30.0)
                - &bx(u_ - ww / 2.0, u_ + ww / 2.0, -2.0, 1.0, 22.0, 29.0);
            adds.extend([on_face(&lattice_screen(cfg, u_, 22.0, ww, 7.0, T), face, w, d_), on_face(&fr, face, w, d_)]);
        }
    }
    let bw = cfg.pick(1.6, 1.8);
    let mut front = vec![bx(du - dw / 2.0 - 1.2, du + dw / 2.0 + 1.2, -0.9, T, FLOOR + 30.5, FLOOR + 33.0)];
    for s in [-1.0, 1.0] {
        front.push(bx(
            du + s * (dw / 2.0 + bw / 2.0) - bw / 2.0 - 0.2,
            du + s * (dw / 2.0 + bw / 2.0) + bw / 2.0 + 0.2,
            -0.9,
            T,
            FLOOR,
            FLOOR + 30.6,
        ));
    }
    front.push(curtain(cfg, du - dw / 2.0 + 0.2, du + dw / 2.0 - 0.2, FLOOR + 29.0, 13.0, 2));
    adds.push(on_face(&union(&front), "front", w, d_));
    let mut right = vec![
        bx(su - sw / 2.0 - 1.2, su + sw / 2.0 + 1.2, -0.9, T, FLOOR + 30.5, FLOOR + 32.6),
        sliding_door(cfg, su + sw / 2.0 + 1.5, su + sw / 2.0 + 1.5 + sw, FLOOR + 0.2, FLOOR + 30.4),
    ];
    // pent roof over the side door on two 45-degree brackets, with tile grooves down the slope
    let tk = cfg.pick(1.3, 1.5);
    let (pu0, pu1) = (su - sw / 2.0 - 3.0, su + sw / 2.0 + 3.0);
    let pent = prism(&[[0.05, 34.6], [-6.0, 32.4], [-6.0, 32.4 - tk], [0.05, 34.6 - tk]], pu0, pu1);
    let g = cfg.pick(0.4, 0.7);
    let pent = diff(
        &pent,
        &arange(pu0 + 1.0, pu1 - 0.5, 1.6)
            .into_iter()
            .map(|u_| prism(&[[0.3, 34.99], [-6.3, 32.59], [-6.3, 31.99], [0.3, 34.39]], u_ - g / 2.0, u_ + g / 2.0))
            .collect::<Vec<_>>(),
    );
    right.push(pent);
    for u_ in [pu0 + 0.6, pu1 - 0.6] {
        right.push(rod(v(u_, -0.2, 27.0), v(u_, -5.2, 32.2), cfg.pick(0.55, 0.7), 10));
    }
    adds.push(on_face(&union(&right), "right", w, d_));
    let body = union(&[vec![body], adds].concat());
    let mut body = diff(&body, &[floorboards(w, d_, FLOOR, T, 2.4)]);
    let (ix0, iy0) = (-w / 2.0 + T, -d_ / 2.0 + T);
    let drain = bx(ix0 + 8.0, w / 2.0 - T + 0.1, iy0 + 5.6, iy0 + 6.6, FLOOR - 0.6, FLOOR + 1.0);
    if !cfg.fdm {
        body = diff(&body, &[drain]);
    }
    let body = union(&[body, interior(cfg)]);
    body.translate(CX, CY, PH)
}

/// Slatted walk from the side door over the yard to the pool's entry steps.
fn duckboard(cfg: &Cfg) -> Manifold {
    let (x0, x1) = (CX + W / 2.0 - 0.1, PCX - PA - 2.0);
    let yc = CY - 5.0;
    let sw = cfg.fdm_min(1.0, 1.2);
    let slats = arange(x0, x1 - 1.0, sw + cfg.pick(0.7, 0.8))
        .into_iter()
        .map(|x| bx(x, x + sw, yc - 4.0, yc + 4.0, PH - 0.1, PH + 1.6))
        .collect::<Vec<_>>();
    let runners =
        [yc - 3.0, yc + 3.0].into_iter().map(|y| bx(x0, x1 - 1.5, y - 0.6, y + 0.6, PH - 0.1, PH + 0.9)).collect::<Vec<_>>();
    union(&[slats, runners].concat())
}

fn roof(cfg: &Cfg) -> Manifold {
    let (roof, info) = hip_roof(cfg, W, D, PH + HW, "tile", Some(7.0), OE, 0.5, 1.5, 1.6, 1.6, None, T, 3.0, Some(1.8), DRESS);
    let (xg, b) = (info.gable_x, info.b);
    let outline = gable_outline(&info, 32);
    let zg = outline[0][1];
    let tri = outline.iter().copied().map(|[y, z]| [sign(y) * (y.abs() - 1.0).max(0.0), z - 1.0]).collect::<Vec<_>>();
    let gw = cfg.pick(0.34, 0.6);
    let mut cuts: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let xo = s * xg;
        let gp = prism(&tri, xo - 1.0, xo + 1.0);
        for y in arange(-b + 2.4, b - 1.0, 2.4) {
            let [gx0, gx1] = minmax(xo, xo - s * 0.3);
            cuts.push(&bx(gx0 - 0.01, gx1 + 0.01, y - gw / 2.0, y + gw / 2.0, zg - 1.0, zg + 40.0) ^ &gp);
        }
    }
    diff(&roof, &cuts).translate(CX, CY, 0.0)
}
