//! Japan-Inspired Village (#230): Warrior's Residence (#246, `jp_samurai_residence`, 3x3).
//!
//! A walled residence. The front of the plot is closed by a long gatehouse: a plaster-and-timber row
//! building on a stone footing with barred guard-room windows on the street, and a gate passage through
//! its middle whose two plank leaves stand open inward. Plastered perimeter walls on stone footings
//! with tile copings run from the gatehouse round the other three sides. Inside: the main house at the
//! back right, a timber-and-plaster hall on a footing with a plank veranda along its front and two wide
//! openings half closed by lattice screens, and a garden on the left with a rock-edged pond, a cloud-pruned pine
//! (`_res_pine`, placed for this plot), a stone lantern (`jp_teahouse._lantern`), rocks and stepping stones
//! leading from the gate to the veranda. Inside the house: tatami floor, a raised alcove with a scroll,
//! an armor stand with a helmet, a sword rack and a chest; the guard rooms hold a bench and a spear
//! rack. Three pieces: walls (plate, perimeter walls, gatehouse, house, garden) and two removable
//! roofs, round-tile hip-and-gable with lifted corners (curved roof kit, village_hip::hip_roof, #136).
//! Original design; not a copy of a specific building.
//!
//! Detail pass (#577): jointed stone footings and round-tile coping rows on the perimeter walls, a raised
//! cross gable over the gate passage, a second screen per house opening and two shoe stones, a pine
//! placed for this plot, raked gravel with rings round the pond, and moss by the pond.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::japan::{pad, pits, rock, teahouse_lantern};
use crate::kits::village::{
    arange, at, bx, cone, cyl, cyl_x, cyl_y, diff, face_ops, hull, make_room, minmax, on_face, prism, prism_on, rod, section,
    sign, sphere, union, DRESS, FLOOR, T,
};
use crate::kits::village_hip::{gable_outline, hip_roof, HipInfo};
use crate::kits::village_masonry::{lattice_screen, plaster_timber_texture, shoji_panel};
use crate::kits::village_walls::{floorboards, shell, vgroove};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const H3: f64 = 37.8;
/// plate top
const PH: f64 = 3.2;
const PCX: f64 = -19.0;
const PA: f64 = 9.5;
const PCY: f64 = 4.0;
const PB: f64 = 7.5;
/// pond water
const ZW: f64 = 1.6;
/// gatehouse center y
const GY: f64 = -30.2;
/// gatehouse shell
const GD: f64 = 10.0;
/// perimeter wall height above the plate
const WH: f64 = 14.0;
/// gatehouse shell
const GW: f64 = 52.0;
/// gatehouse shell
const GH: f64 = 34.0;
/// gate passage width
const PW: f64 = 12.0;
/// main house shell
const HW: f64 = 34.0;
/// main house shell
const HD: f64 = 22.0;
/// main house shell
const HH: f64 = 34.0;
/// main house center
const HX: f64 = 16.5;
/// main house center
const HY: f64 = 18.0;
const VER: f64 = 5.0;
const OE: f64 = 3.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(246);
    let walls = union(&[plate(cfg, &mut rng), perimeter(cfg, &mut rng), gatehouse(cfg), house(cfg), garden(cfg, &mut rng)]);
    let (groof, gi) =
        hip_roof(cfg, GW, GD, PH - FLOOR + GH, "tile", Some(4.0), 2.4, 0.5, 1.5, 1.6, 1.4, None, T, 3.0, Some(1.6), DRESS);
    let groof = cross_gable(cfg, &grooves(cfg, &groof, &gi), &gi).translate(0.0, GY, 0.0);
    let (hroof, hi) =
        hip_roof(cfg, HW, HD, PH + 1.6 + HH, "tile", Some(7.0), OE, 0.5, 1.5, 1.6, 1.8, None, T, 3.0, Some(2.0), DRESS);
    let hroof = grooves(cfg, &hroof, &hi).translate(HX, HY, 0.0);
    let mut pieces = vec![("walls", walls), ("gate_roof", groof), ("house_roof", hroof)];
    make_room(&mut pieces, "walls", "gate_roof", 130.0, 80.0);
    make_room(&mut pieces, "walls", "house_roof", 130.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn pond_pts(n: i64, grow: f64) -> Vec<[f64; 2]> {
    let mut pts: Vec<[f64; 2]> = Vec::new();
    for i in 0..n {
        let t = 2.0 * PI * i as f64 / n as f64;
        let r = 1.0 + 0.1 * (2.0 * t + 0.7).sin() + 0.06 * (3.0 * t + 2.0).sin();
        pts.push([PCX + (PA * r + grow) * t.cos(), PCY + (PB * r + grow) * t.sin()]);
    }
    pts
}

fn pond(z0: f64, z1: f64, grow: f64) -> Manifold {
    Manifold::extrude(&section(&pond_pts(60, grow)), z1 - z0).translate(0.0, 0.0, z0)
}

/// Raked gravel in the open yard on the left: straight furrows along X, and two rings following
/// the pond outline. V-cut furrows (45-degree flanks). Returns (cutters, raked zone).
fn raking(cfg: &Cfg) -> [Manifold; 2] {
    let dep = cfg.pick(0.3, 0.4);
    let pitch = cfg.pick(1.4, 1.8);
    let (x0, x1, y0, y1) = (-H3 + 1.0 + T + 1.0, -5.5, GY + GD / 2.0 + 1.6, 13.0);
    let zone = bx(x0, x1, y0, y1, -1.0, 10.0);
    let g0 = 4.6;
    let keep_out = union(&[
        pond(-1.0, 10.0, g0 + 2.0 * pitch + 0.4),
        cyl(-27.0, -10.0, -1.0, 4.2, 12.0, 24),
        cyl(-8.0, -12.0, -1.0, 4.0, 12.0, 24),
        cyl(-8.0, 14.0, -1.0, 3.6, 12.0, 24),
    ]);
    let lines = arange(y0 + 0.8, y1 - 0.5, pitch)
        .into_iter()
        .map(|y| vgroove(v(x0 - 1.0, y, PH), v(x1 + 1.0, y, PH), v(0.0, 0.0, 1.0), dep, 0.8))
        .collect::<Vec<_>>();
    let straight = &(&union(&lines) ^ &zone) - &keep_out;
    let mut rings: Vec<Manifold> = Vec::new();
    for g in [g0, g0 + pitch, g0 + 2.0 * pitch] {
        let pp = pond_pts(48, g);
        for (a, b) in pp.iter().copied().zip([pp[1..].to_vec(), pp[..1].to_vec()].concat()) {
            rings.push(vgroove(v(a[0], a[1], PH), v(b[0], b[1], PH), v(0.0, 0.0, 1.0), dep, 0.8));
        }
    }
    let ring =
        &(&union(&rings) ^ &zone) - &union(&[cyl(-27.0, -10.0, -1.0, 4.2, 12.0, 24), cyl(-8.0, 14.0, -1.0, 3.6, 12.0, 24)]);
    [union(&[straight, ring]), zone]
}

fn plate(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let plate = bx(-H3, H3, -H3, H3, 0.0, PH);
    let plate = &plate - &pond(ZW, PH + 1.0, 0.0);
    let [rake, zone] = raking(cfg);
    let plate = &plate - &(&pits(cfg, -H3 + 3.0, H3 - 3.0, GY + GD / 2.0 + 1.0, H3 - 3.0, PH, rng, 0.08) - &zone);
    let plate = &plate - &rake;
    let [rw, rh] = cfg.choose([0.75, 0.2], [1.1, 0.3]);
    let mut deco: Vec<Manifold> = Vec::new();
    for [cx, cy, r0] in [[PCX + 3.0, PCY + 1.0, 1.4], [PCX - 3.5, PCY - 1.5, 1.0]] {
        for k in 0..2 {
            let r = r0 + k as f64 * cfg.pick(1.5, 2.2);
            deco.push(&cyl(cx, cy, ZW - 0.1, r + rw / 2.0, rh + 0.1, 40) - &cyl(cx, cy, ZW - 0.2, r - rw / 2.0, rh + 0.4, 40));
        }
    }
    let pond_ = pond(ZW - 0.2, ZW + 1.0, 0.01);
    union(&[vec![plate], deco.iter().map(|x| x ^ &pond_).collect::<Vec<_>>()].concat())
}

/// Round-tile rows down both slopes of a coping: half-buried rods from the ridge to the drip edge
/// (a: along the wall, b: across it).
fn coping_tiles(cfg: &Cfg, a0: f64, a1: f64, b0: f64, b1: f64, z: f64, along_x: bool) -> Vec<Manifold> {
    let [r, pitch] = cfg.choose([0.45, 1.5], [0.6, 2.0]);
    let bc = (b0 + b1) / 2.0;
    let mut out: Vec<Manifold> = Vec::new();
    for a in arange(a0 - 0.4, a1 + 0.6, pitch) {
        for be in [b0 - 0.9, b1 + 0.9] {
            // fraction of the slope reached
            let f = (be - bc) / ((b1 - b0) / 2.0 + 1.0);
            let (mut p, mut q) = ([a, bc, z + 2.3], [a, be, z + 2.4 - 1.6 * f.abs()]);
            if !along_x {
                [p, q] = [[p[1], p[0], p[2]], [q[1], q[0], q[2]]];
            }
            out.push(rod(V3(p), V3(q), r, 10));
        }
    }
    out
}

/// Tile coping along a wall top: a capping slab with 45-degree undersides and a round ridge.
fn coping(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64) -> Manifold {
    let c: Manifold;
    let ridge: Manifold;
    let tiles: Vec<Manifold>;
    if x1 - x0 >= y1 - y0 {
        let prof = vec![[y0 - 1.0, z + 0.8], [y0 + (y1 - y0) / 2.0, z + 2.4], [y1 + 1.0, z + 0.8], [y1, z - 0.2], [y0, z - 0.2]];
        c = prism(&prof, x0 - 1.0, x1 + 1.0);
        ridge = cyl_x((y0 + y1) / 2.0, z + 2.2, cfg.pick(0.7, 0.8), x0 - 1.0, x1 + 1.0, 16);
        tiles = coping_tiles(cfg, x0, x1, y0, y1, z, true);
    } else {
        let prof = vec![[x0 - 1.0, z + 0.8], [x0 + (x1 - x0) / 2.0, z + 2.4], [x1 + 1.0, z + 0.8], [x1, z - 0.2], [x0, z - 0.2]];
        c = prism_on(&prof, y0 - 1.0, y1 + 1.0, M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]), V3::splat(0.0));
        ridge = cyl_y((x0 + x1) / 2.0, z + 2.2, cfg.pick(0.7, 0.8), y0 - 1.0, y1 + 1.0, 16);
        tiles = coping_tiles(cfg, y0, y1, x0, x1, z, false);
    }
    union(&[vec![c, ridge], tiles].concat())
}

/// Perimeter walls on stone footings with tile copings: left, right, back and the two front runs
/// from the gatehouse ends to the corners.
fn perimeter(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let t = T;
    let zt = PH + WH;
    let yg = GY + GD / 2.0 - 0.5;
    let runs = vec![
        [-H3 + 1.0, -H3 + 1.0 + t, yg, H3 - 1.0],
        [H3 - 1.0 - t, H3 - 1.0, yg, H3 - 1.0],
        [-H3 + 1.0, H3 - 1.0, H3 - 1.0 - t, H3 - 1.0],
        [-H3 + 1.0, -GW / 2.0 + 0.5, GY - t / 2.0, GY + t / 2.0],
        [GW / 2.0 - 0.5, H3 - 1.0, GY - t / 2.0, GY + t / 2.0],
    ];
    let (mut parts, mut cuts) = (Vec::new(), Vec::new());
    for [x0, x1, y0, y1] in runs.iter().copied() {
        parts.push(bx(x0, x1, y0, y1, PH - 0.2, zt));
        let alx = x1 - x0 >= y1 - y0;
        let fo = 0.6;
        let [fx0, fx1, fy0, fy1] =
            if alx { [x0 - 0.5, x1 + 0.5, y0 - fo, y1 + fo] } else { [x0 - fo, x1 + fo, y0 - 0.5, y1 + 0.5] };
        // stone footing course
        parts.push(bx(fx0, fx1, fy0, fy1, PH - 0.2, PH + 3.4));
        parts.push(coping(cfg, x0, x1, y0, y1, zt));
        // stone joints on both long faces of the footing: a bed joint and staggered head joints (V-cut)
        let dep = cfg.pick(0.35, 0.45);
        let zj = PH + 1.7;
        for side in [-1.0, 1.0] {
            if alx {
                let yf = if side > 0.0 { fy1 } else { fy0 };
                let n = [0.0, side, 0.0];
                cuts.push(vgroove(v(fx0 - 1.0, yf, zj), v(fx1 + 1.0, yf, zj), V3(n), dep, 0.8));
                for (row, [za, zb]) in [[PH, zj], [zj, PH + 3.4]].into_iter().enumerate() {
                    for xx in arange(fx0 + 1.6 + 1.6 * row as f64 + rng.uniform(0.0, 0.6), fx1 - 0.8, 3.2) {
                        cuts.push(vgroove(v(xx, yf, za + 0.2), v(xx, yf, zb + 0.6), V3(n), dep, 0.8));
                    }
                }
            } else {
                let xf = if side > 0.0 { fx1 } else { fx0 };
                let n = [side, 0.0, 0.0];
                cuts.push(vgroove(v(xf, fy0 - 1.0, zj), v(xf, fy1 + 1.0, zj), V3(n), dep, 0.8));
                for (row, [za, zb]) in [[PH, zj], [zj, PH + 3.4]].into_iter().enumerate() {
                    for yy in arange(fy0 + 1.6 + 1.6 * row as f64 + rng.uniform(0.0, 0.6), fy1 - 0.8, 3.2) {
                        cuts.push(vgroove(v(xf, yy, za + 0.2), v(xf, yy, zb + 0.6), V3(n), dep, 0.8));
                    }
                }
            }
        }
    }
    let walls = &diff(&union(&parts), &cuts) ^ &bx(-H3, H3, -H3, H3, 0.0, 60.0);
    walls
}

fn gatehouse(cfg: &Cfg) -> Manifold {
    let (w, d_, h) = (GW, GD, GH);
    let body = shell(w, d_, h, T, FLOOR, 0.0);
    let passage = bx(-PW / 2.0, PW / 2.0, -d_ / 2.0 - 1.0, d_ / 2.0 + 1.0, FLOOR - 0.01, FLOOR + 30.5);
    let mut body = &body - &passage;
    let mut adds: Vec<Manifold> = Vec::new();
    for face in ["front", "back"] {
        let cuts = [-17.0, 17.0].into_iter().map(|u_| bx(u_ - 4.0, u_ + 4.0, -0.1, T + 0.1, 17.0, 23.0)).collect::<Vec<_>>();
        for c in &cuts {
            body = &body - &on_face(c, face, w, d_);
        }
        let tex = plaster_timber_texture(
            cfg,
            w,
            FLOOR,
            h,
            &[cuts, vec![bx(-PW / 2.0, PW / 2.0, -1.0, 3.0, FLOOR, FLOOR + 30.5)]].concat(),
            8.6,
            0.6,
            true,
            0.45,
        );
        adds.push(on_face(&tex, face, w, d_));
        for u_ in [-17.0, 17.0] {
            let bw = cfg.fdm_min(0.8, 1.1);
            let bars = arange(u_ - 3.0, u_ + 3.5, cfg.pick(1.5, 2.0))
                .into_iter()
                .map(|x| bx(x - bw / 2.0, x + bw / 2.0, 0.5, 0.5 + cfg.fdm_min(0.9, 1.1), 16.9, 23.1))
                .collect::<Vec<_>>();
            let fr = &bx(u_ - 5.0, u_ + 5.0, -cfg.fdm_min(0.8, 1.2), 0.05, 16.0, 24.0)
                - &bx(u_ - 4.0, u_ + 4.0, -2.0, 1.0, 17.0, 23.0);
            adds.extend([on_face(&union(&bars), face, w, d_), on_face(&fr, face, w, d_)]);
        }
    }
    for face in ["left", "right"] {
        adds.push(on_face(&plaster_timber_texture(cfg, d_, FLOOR, h, &[], 6.0, 0.6, true, 0.45), face, w, d_));
    }
    // heavy gate frame: posts, a tie beam over the passage, two plank leaves open inward along the passage walls
    let frame = vec![
        bx(-PW / 2.0 - 0.2, -PW / 2.0 + 1.6, -d_ / 2.0 - 0.9, -d_ / 2.0 + T + 0.6, FLOOR - 0.01, FLOOR + 30.6),
        bx(PW / 2.0 - 1.6, PW / 2.0 + 0.2, -d_ / 2.0 - 0.9, -d_ / 2.0 + T + 0.6, FLOOR - 0.01, FLOOR + 30.6),
        bx(-PW / 2.0 - 1.5, PW / 2.0 + 1.5, -d_ / 2.0 - 0.9, -d_ / 2.0 + T + 0.6, FLOOR + 30.5, FLOOR + 33.0),
    ];
    let lt = cfg.pick(1.0, 1.3);
    let mut leaves: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let leaf = bx(
            s * (PW / 2.0 - 1.6) - (if s > 0.0 { lt } else { 0.0 }),
            s * (PW / 2.0 - 1.6) + (if s > 0.0 { 0.0 } else { lt }),
            -d_ / 2.0 + T + 0.4,
            d_ / 2.0 - T - 0.2,
            FLOOR - 0.01,
            FLOOR + 30.2,
        );
        let studs = {
            let mut list = Vec::new();
            for y in [-d_ / 2.0 + T + 2.0, d_ / 2.0 - T - 1.6] {
                for z in arange(FLOOR + 4.0, FLOOR + 28.0, 4.0) {
                    list.push(sphere(if !cfg.fdm { 0.45 } else { 0.6 }, 10).translate(
                        s * (PW / 2.0 - 1.6 - lt) + (if s > 0.0 { 0.0 } else { 0.0 }),
                        y,
                        z,
                    ));
                }
            }
            list
        };
        leaves.push(leaf);
        leaves.extend(studs);
    }
    // guard rooms: partitions beside the passage, a bench and a spear rack
    let ix = w / 2.0 - T;
    let mut parts = vec![
        bx(-PW / 2.0 - T, -PW / 2.0, -d_ / 2.0 + 0.1, d_ / 2.0 - 0.1, FLOOR - 0.1, h),
        bx(PW / 2.0, PW / 2.0 + T, -d_ / 2.0 + 0.1, d_ / 2.0 - 0.1, FLOOR - 0.1, h),
    ];
    parts.push(bx(-ix + 0.01, -PW / 2.0 - T - 2.0, d_ / 2.0 - T - 2.6, d_ / 2.0 - T + 0.01, FLOOR + 3.0, FLOOR + 4.2));
    for x in [-ix + 1.0, -PW / 2.0 - T - 3.0] {
        parts.push(bx(x - 0.5, x + 0.5, d_ / 2.0 - T - 2.4, d_ / 2.0 - T, FLOOR - 0.1, FLOOR + 3.1));
    }
    let sx0 = PW / 2.0 + T + 2.0;
    parts.push(bx(sx0, sx0 + 10.0, d_ / 2.0 - T - 2.2, d_ / 2.0 - T + 0.01, FLOOR - 0.1, FLOOR + 1.2));
    parts.push(bx(sx0, sx0 + 10.0, d_ / 2.0 - T - 1.0, d_ / 2.0 - T + 0.01, FLOOR + 16.0, FLOOR + 17.2));
    for x in arange(sx0 + 1.2, sx0 + 10.0, 2.2) {
        parts.push(cyl(x, d_ / 2.0 - T - 1.0, FLOOR + 1.0, cfg.r_haft(0.5), 20.0, 10));
    }
    let body = union(&[vec![body], adds, frame, leaves, parts].concat());
    let body = diff(&body, &[&floorboards(w, d_, FLOOR, T, 2.6) - &bx(-PW / 2.0 - T, PW / 2.0 + T, -d_, d_, -1.0, 10.0)]);
    let za = PH;
    body.translate(0.0, GY, za - FLOOR)
}

fn house(cfg: &Cfg) -> Manifold {
    let (w, d_, h) = (HW, HD, HH);
    let mut body = shell(w, d_, h, T, FLOOR, 0.0);
    let ops = vec![[-7.0, 12.0], [8.0, 12.0]];
    let fcuts = ops
        .iter()
        .copied()
        .map(|[u_, ww]| bx(u_ - ww / 2.0, u_ + ww / 2.0, -0.1, T + 0.1, FLOOR, FLOOR + 30.0))
        .collect::<Vec<_>>();
    let wins = vec![("back", vec![[-8.0, 8.0], [8.0, 8.0]]), ("left", vec![[0.0, 8.0]]), ("right", vec![[0.0, 8.0]])];
    let mut adds: Vec<Manifold> = Vec::new();
    for face in ["front", "right", "back", "left"] {
        let l = if matches!(face, "front" | "back") { w } else { d_ };
        let cuts = if face == "front" {
            fcuts.clone()
        } else {
            face_ops(&wins, face)
                .iter()
                .copied()
                .map(|[u_, ww]| bx(u_ - ww / 2.0, u_ + ww / 2.0, -0.1, T + 0.1, 16.0, 24.0))
                .collect::<Vec<_>>()
        };
        for c in &cuts {
            body = &body - &on_face(c, face, w, d_);
        }
        adds.push(on_face(&plaster_timber_texture(cfg, l, FLOOR, h, &cuts, l / 4.0 + 0.1, 0.6, true, 0.62), face, w, d_));
        if face != "front" {
            for [u_, ww] in face_ops(&wins, face).iter().copied() {
                let fr = &bx(u_ - ww / 2.0 - 1.0, u_ + ww / 2.0 + 1.0, -cfg.fdm_min(0.8, 1.2), 0.05, 15.0, 25.0)
                    - &bx(u_ - ww / 2.0, u_ + ww / 2.0, -2.0, 1.0, 16.0, 24.0);
                adds.extend([on_face(&lattice_screen(cfg, u_, 16.0, ww, 8.0, T), face, w, d_), on_face(&fr, face, w, d_)]);
            }
        }
    }
    let mut front = vec![bx(-w / 2.0, w / 2.0, -0.9, T, FLOOR + 30.0, FLOOR + 32.0)];
    for u_ in [-14.0, -1.0, 1.0 - 0.0, 14.0] {
        front.push(bx(u_ - 0.9, u_ + 0.9, -0.9, T, FLOOR, FLOOR + 30.1));
    }
    front.extend([
        shoji_panel(cfg, -13.5, -7.5, FLOOR + 0.2, FLOOR + 29.8, 0.0),
        shoji_panel(cfg, 8.0, 13.9, FLOOR + 0.2, FLOOR + 29.8, 0.0),
    ]);
    adds.push(on_face(&union(&front), "front", w, d_));
    // second screen per opening on an inner track, set back in the opening and overlapping the first
    let sy = T * 0.5;
    let inner = vec![
        shoji_panel(cfg, -9.6, -4.0, FLOOR + 0.2, FLOOR + 29.8, 0.0).translate(0.0, sy + cfg.pick(1.2, 1.5), 0.0),
        shoji_panel(cfg, 4.4, 10.0, FLOOR + 0.2, FLOOR + 29.8, 0.0).translate(0.0, sy + cfg.pick(1.2, 1.5), 0.0),
    ];
    let track = ops
        .iter()
        .copied()
        .map(|[u_, ww]| bx(u_ - ww / 2.0 - 0.1, u_ + ww / 2.0 + 0.1, sy - 0.2, sy + cfg.pick(1.4, 1.7), FLOOR - 0.1, FLOOR + 0.3))
        .collect::<Vec<_>>();
    adds.push(on_face(&union(&[inner, track].concat()), "front", w, d_));
    let body = union(&[vec![body], adds].concat());
    let (ix0, ix1, iy0, iy1) = (-w / 2.0 + T, w / 2.0 - T, -d_ / 2.0 + T, d_ / 2.0 - T);
    let g = cfg.pick(0.4, 0.6);
    let mut seams = arange(ix0 + 7.0, ix1, 7.0)
        .into_iter()
        .map(|x| bx(x - g / 2.0, x + g / 2.0, iy0 - 1.0, iy1 + 1.0, FLOOR - 0.3, FLOOR + 1.0))
        .collect::<Vec<_>>();
    seams.push(bx(ix0 - 1.0, ix1 + 1.0, iy0 + 8.5 - g / 2.0, iy0 + 8.5 + g / 2.0, FLOOR - 0.3, FLOOR + 1.0));
    let body = diff(&body, &seams);
    let mut parts: Vec<Manifold> = Vec::new();
    // alcove at the back left: dais, post, scroll
    let ax1 = ix0 + 10.0;
    parts.extend([
        bx(ix0 - 0.01, ax1, iy1 - 4.5, iy1 + 0.01, FLOOR - 0.1, FLOOR + 1.6),
        bx(ax1 - 1.4, ax1, iy1 - 4.8, iy1 + 0.01, FLOOR - 0.1, h),
        bx(ix0 + 2.5, ax1 - 3.0, iy1 - cfg.fdm_min(0.6, 1.0), iy1 + 0.01, FLOOR + 6.0, FLOOR + 22.0),
    ]);
    for z in [FLOOR + 6.0, FLOOR + 22.0] {
        parts.push(cyl_x(iy1 - cfg.fdm_min(0.6, 0.8), z, cfg.fdm_min(0.6, 0.8), ix0 + 1.9, ax1 - 2.4, cfg.seg(48)));
    }
    // armor stand: a box seat, a cuirass block, a helmet with side flaps and a crest plate
    let (axx, ayy) = (ix1 - 5.0, iy1 - 4.0);
    parts.extend([
        bx(axx - 3.0, axx + 3.0, ayy - 2.5, ayy + 2.5, FLOOR - 0.1, FLOOR + 4.0),
        hull(&[
            bx(axx - 2.2, axx + 2.2, ayy - 1.6, ayy + 1.6, FLOOR + 4.0, FLOOR + 4.1),
            bx(axx - 2.8, axx + 2.8, ayy - 2.0, ayy + 2.0, FLOOR + 9.0, FLOOR + 9.6),
        ]),
        bx(axx - 3.4, axx + 3.4, ayy - 1.0, ayy + 1.0, FLOOR + 8.6, FLOOR + 10.0),
        &sphere(2.0, 32).translate(axx, ayy, FLOOR + 11.4)
            ^ &bx(axx - 3.0, axx + 3.0, ayy - 3.0, ayy + 3.0, FLOOR + 10.0, FLOOR + 14.0),
        cone(axx, ayy, FLOOR + 9.6, 2.9, 2.2, 1.0, 32),
        bx(axx - 1.8, axx + 1.8, ayy - 1.8 - cfg.fdm_min(0.6, 1.0), ayy - 1.2, FLOOR + 12.0, FLOOR + 15.0),
    ]);
    // sword rack on a low stand, a chest
    parts.extend([
        bx(-2.0, 6.0, iy1 - 3.0, iy1 + 0.01, FLOOR - 0.1, FLOOR + 1.2),
        bx(-2.0, -1.0, iy1 - 3.0, iy1 - 1.0, FLOOR, FLOOR + 6.0),
        bx(5.0, 6.0, iy1 - 3.0, iy1 - 1.0, FLOOR, FLOOR + 6.0),
    ]);
    for z in [FLOOR + 3.6, FLOOR + 5.6] {
        parts.push(cyl_x(iy1 - 2.0, z, cfg.r_haft(0.55), -3.0, 7.0, 12));
    }
    parts.push(bx(ix1 - 6.0, ix1 - 0.01, iy0 + 1.0, iy0 + 5.0, FLOOR - 0.1, FLOOR + 4.0));
    let body = union(&[vec![body], parts].concat());
    let house = body.translate(HX, HY, PH + 1.6 - FLOOR + FLOOR);
    // footing and veranda (world)
    let zf0 = PH + 1.6;
    let foot = bx(HX - w / 2.0 - 0.7, HX + w / 2.0 + 0.7, HY - d_ / 2.0 - 0.7, HY + d_ / 2.0 + 0.7, PH - 0.2, zf0);
    let yv0 = HY - d_ / 2.0 - VER;
    let deck = bx(HX - w / 2.0, HX + w / 2.0, yv0, HY - d_ / 2.0 + 0.1, PH - 0.2, zf0 + FLOOR);
    let gg = cfg.pick(0.34, 0.6);
    let deck = diff(
        &deck,
        &arange(HX - w / 2.0 + 2.7, HX + w / 2.0 - 0.5, 2.4)
            .into_iter()
            .map(|x| bx(x - gg / 2.0, x + gg / 2.0, yv0 - 1.0, HY - d_ / 2.0, zf0 + FLOOR - 0.3, zf0 + FLOOR + 1.0))
            .collect::<Vec<_>>(),
    );
    let step = bx(HX - 7.0 - 4.0, HX - 7.0 + 4.0, yv0 - 3.2, yv0 + 0.1, PH - 0.2, PH + 1.8);
    // flat shoe stones: one before the step, one under the second opening
    let mut srng = Rng::new(2461);
    let shoes = vec![
        rock(cfg, HX - 7.0, yv0 - 5.4, PH, 3.0, 2.0, 1.4, &mut srng, 5.0),
        rock(cfg, HX + 8.0, yv0 - 1.9, PH, 3.2, 1.8, 1.6, &mut srng, -4.0),
    ];
    union(&[vec![foot, house.translate(0.0, 0.0, zf0 - (PH + 1.6)), deck, step], shoes].concat())
}

/// Cloud-pruned pine placed for this plot: the trunk leans to the right-front, away from the left
/// wall, and the branch pads are kept inside the perimeter walls (the shared jp_lantern_garden._pine
/// clamps its pads to the 2x2 lantern-garden plate).
fn res_pine(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let (xlo, xhi) = (-H3 + 1.0 + T + 0.6, H3 - 1.0 - T - 0.6);
    let (ylo, yhi) = (GY + GD / 2.0 + 0.6, H3 - 1.0 - T - 0.6);
    let mut pts: Vec<V3> = Vec::new();
    let n = 9;
    for i in 0..n + 1 {
        let f = i as f64 / n as f64;
        pts.push(v(x + 4.0 * f + 1.0 * (3.2 * f).sin(), y - 1.5 * f + 0.8 * (2.5 * f + 1.0).sin(), PH - 0.4 + 28.0 * f));
    }
    let rad = (0..n + 1).map(|i| 2.1 - 1.0 * (i as f64 / n as f64)).collect::<Vec<_>>();
    let mut parts = vec![cone(x, y, PH - 0.4, 3.0, 2.0, 1.0, 20)];
    for i in 0..n {
        parts.push(rod(pts[i as usize], pts[(i + 1) as usize], rad[i as usize], 14));
        parts.push(at(&sphere(rad[(i + 1) as usize], 14), pts[(i + 1) as usize]));
    }
    if !cfg.fdm {
        for i in 1..n - 1 {
            for k in 0..3 {
                let a = 2.1 * i as f64 + 2.1 * k as f64;
                let p = pts[i as usize] + (pts[(i + 1) as usize] - pts[i as usize]) * 0.5;
                let r = rad[i as usize] * 0.95;
                parts.push(sphere(0.55, 8).scale(1.0, 1.0, 1.8).translate(p[0] + r * a.cos(), p[1] + r * a.sin(), p[2]));
            }
        }
    }
    let branches = vec![
        (3.0, [5.5, 3.5, 2.0], [5.0, 3.6, 1.8]),
        (5.0, [-1.5, -5.5, 2.5], [5.2, 3.8, 1.8]),
        (7.0, [4.5, -2.5, 2.0], [4.6, 3.4, 1.7]),
    ];
    for (i, [dx, dy, dz], [rx, ry, h]) in branches.iter().copied() {
        let a = pts[i as usize];
        let mut b = a + v(dx, dy, dz);
        b[0] = b[0].max(xlo + rx).min(xhi - rx);
        b[1] = b[1].max(ylo + ry).min(yhi - ry);
        parts.push(rod(a, b, rad[i as usize] * 0.6, 10));
        parts.push(pad(cfg, b[0], b[1], b[2] - 0.2, rx, ry, h, rng));
    }
    let top = pts[pts.len() - 1];
    parts.push(pad(cfg, top[0], top[1], top[2] - 0.5, 4.4, 3.6, 2.0, rng));
    union(&parts)
}

fn garden(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    for (_, [x, y]) in pond_pts(24, 0.3).into_iter().enumerate() {
        if rng.unit() < 0.15 {
            continue;
        }
        let s = rng.uniform(1.3, 2.1);
        parts.push({
            let ry_a = s * rng.uniform(0.7, 1.0);
            let h_a = rng.uniform(2.8, 3.8);
            let yaw_a = rng.uniform(0.0, 180.0);
            rock(cfg, x, y, ZW + 0.3, s, ry_a, h_a, rng, yaw_a)
        });
    }
    parts.extend([
        rock(cfg, -28.0, 18.0, PH, 3.6, 2.8, 5.0, rng, 30.0),
        rock(cfg, -24.0, 22.0, PH, 2.4, 2.0, 3.4, rng, 80.0),
        rock(cfg, -8.0, 14.0, PH, 2.6, 2.0, 3.2, rng, 10.0),
    ]);
    let stones = vec![[0.0, -24.0], [1.0, -19.0], [-0.5, -14.0], [1.0, -9.0], [3.0, -4.0]];
    for [x, y] in stones.iter().copied() {
        parts.push({
            let yaw_a = rng.uniform(0.0, 180.0);
            rock(cfg, x, y, PH, 2.2, 1.8, 1.4, rng, yaw_a)
        });
    }
    // _lantern stands on z = 0
    parts.push(teahouse_lantern(cfg, -8.0, -12.0).translate(0.0, 0.0, PH - 0.4));
    parts.push(res_pine(cfg, -27.0, -10.0, rng));
    // moss patches round the pond, between its edging rocks
    let mut mrng = Rng::new(2462);
    for [x, y] in pond_pts(11, 2.4) {
        parts.push(sphere(1.0, 12).scale(mrng.uniform(1.2, 1.8), mrng.uniform(1.0, 1.6), 0.6).translate(x, y, PH + 0.05));
    }
    union(&parts)
}

fn ccw_xy(pts: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut a = 0.0;
    for ([x0, y0], [x1, y1]) in pts.iter().copied().zip([pts[1..].to_vec(), pts[..1].to_vec()].concat()) {
        a += x0 * y1 - x1 * y0;
    }
    if a > 0.0 {
        pts.to_vec()
    } else {
        pts.iter().rev().cloned().collect::<Vec<_>>()
    }
}

/// Raised cross gable over the gate passage on the front slope of the gatehouse roof (roof-local
/// frame, ridge along X at y = 0): a concave-sided gable whose ridge stands 0.6 mm above the main
/// ridge, with a recessed gable face, bargeboards following its edges, a hanging ornament under the
/// apex, a ridge cap and round-tile rows down both slopes.
fn cross_gable(cfg: &Cfg, roof: &Manifold, info: &HipInfo) -> Manifold {
    let (b, h) = (info.b, |x: f64| info.h(x));
    let bw = PW / 2.0 + 1.0;
    // gable face, 1 mm in from the eave edge
    let yf = -b + 1.0;
    // base, buried in the main slope
    let zb = h(1.0) - 0.6;
    let zap = info.ridge_top + 0.6;
    let k = 1.6;
    let zc = |x: f64| -> f64 { zb + (zap - zb) * (1.0 - (x.abs() / bw).min(1.0)).powf(k) };
    let xs = linspace(-bw, bw, 25).collect::<Vec<_>>();
    let prof = [xs.iter().copied().map(|x| [x, zc(x)]).collect::<Vec<_>>(), vec![[bw, zb - 1.0], [-bw, zb - 1.0]]].concat();
    // profile (x, z), extruded along y
    let a = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]);
    let body = prism_on(&ccw_xy(&prof), yf, 0.2, a, V3::splat(0.0));
    // recessed gable face: the same outline shrunk, cut 0.6 mm deep
    let sh = xs.iter().copied().map(|x| [x * 0.78, zb + 0.9 + (zc(x) - zb) * 0.72]).collect::<Vec<_>>();
    let body = &body
        - &prism_on(
            &ccw_xy(&[sh, vec![[0.78 * bw, zb + 0.9], [-0.78 * bw, zb + 0.9]]].concat()),
            yf - 1.0,
            yf + 0.6,
            a,
            V3::splat(0.0),
        );
    let r = cfg.pick(0.6, 0.7);
    let mut adds: Vec<Manifold> = Vec::new();
    let yb = yf - 0.3;
    for (x_a, x_b) in xs.windows(2).map(|w| (w[0], w[1])) {
        adds.push(rod(v(x_a, yb, zc(x_a) + 0.1), v(x_b, yb, zc(x_b) + 0.1), r, 10));
    }
    adds.push(cyl_y(0.0, zap + 0.2, cfg.pick(0.9, 1.0), yf - 0.2, -0.2, 16));
    // reaches the recess back
    adds.push(bx(-1.0, 1.0, yb - cfg.pick(0.4, 0.55), yf + 0.9, zap - 3.0, zap - 0.2));
    adds.push(cyl_y(0.0, zap - 3.0, 1.0, yb - cfg.pick(0.4, 0.55), yb + cfg.pick(0.4, 0.55), 20));
    let [rt, pitch] = cfg.choose([0.45, 1.6], [0.6, 2.0]);
    for y in arange(yf + 1.0, -0.5, pitch) {
        for sgn in [-1.0, 1.0] {
            let xx = linspace(0.6, bw * 0.92, 7).map(|x| x * sgn).collect::<Vec<_>>();
            for (x_a, x_b) in xx.windows(2).map(|w| (w[0], w[1])) {
                adds.push(rod(v(x_a, y, zc(x_a)), v(x_b, y, zc(x_b)), rt, 10));
            }
        }
    }
    union(&[vec![roof.clone(), body], adds].concat())
}

fn grooves(cfg: &Cfg, roof: &Manifold, info: &HipInfo) -> Manifold {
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
    diff(roof, &cuts)
}
