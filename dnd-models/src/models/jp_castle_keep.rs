//! Japan-Inspired Village (#230): Castle Keep (#237, `jp_castle_keep`, 3x3).
//!
//! A three-story castle keep on a battered stone base in a raked-gravel square. The base is a
//! truncated pyramid of stepped stone courses with staggered vertical joints; a stair is cut into its
//! front up to the keep door. Each story is a white plaster shell with a dark board band at its foot,
//! square, round and triangular loopholes, and barred windows on the upper stories; the ground story
//! has projecting stone-drop bays at the front corners (45-degree undersides with a drop slot in the
//! floor of each). The pieces stack like the pagoda's: each tier is a round-tile hip roof with lifted
//! corners (curved roof kit, village_hip::hip_roof, #136) carrying a triangular front gable with board
//! grooves, plus the story standing on it, and drops onto the story below on the roof's locating lip.
//! The top roof is a round-tile hip-and-gable roof whose ridge ends carry curling scroll ornaments
//! (an original design: a rising wave-scroll on a block, ending in a bead). Inside: floorboards,
//! a stair block and weapon racks on the ground floor, chests and a table above. Four pieces: base
//! (plate, stone base and ground story), tier1, tier2 and top. Original design; not a copy of a
//! specific building.
//!
//! Detail pass (#575): concave battered base with V-cut irregular joints, side gables on tier1, a cusped
//! (bell) front gable on tier2, larger ridge ornaments with scales and a fin row, plank shutters on the
//! upper windows, an outer gallery round the top story, and a low outer wall with a gateway.
use crate::geom::{linspace, modulo, v, M3, V3};
use crate::kits::village::{
    arange, at, bounds, bx, cyl, cyl_x, cyl_y, diff, hull, make_room, minmax, nonzero, on_face, prism, prism_on, rod, sign,
    sphere, union, CLEAR, DRESS, FLOOR, T,
};
use crate::kits::village_hip::{gable_outline, hip_roof, HipInfo};
use crate::kits::village_walls::{floorboards, shell, vgroove};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const H3: f64 = 37.8;
/// base half sizes at the bottom and the top
const BX0: f64 = 30.0;
const CY: f64 = 2.0;
/// base half sizes at the bottom and the top
const BY0: f64 = 27.0;
const SIZES: [[f64; 2]; 3] = [[44.0, 42.0], [34.0, 30.0], [26.0, 22.0]];
const HEIGHTS: [f64; 3] = [34.0, 17.0, 14.0];
/// top of the battered stone base
const ZB: f64 = 9.6;
/// base half sizes at the bottom and the top
const BX1: f64 = 26.0;
/// base half sizes at the bottom and the top
const BY1: f64 = 23.0;
const OES: [f64; 3] = [5.0, 4.5, 4.0];
const LIP: f64 = 3.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(237);
    let za = cfg.pick(1.0, 1.6);
    let plate = bx(-H3, H3, -H3, H3, 0.0, za);
    let (rp, rw, rd) = (cfg.pick(1.6, 2.4), cfg.pick(0.6, 1.0), cfg.pick(0.4, 0.5));
    let rakes = arange(-H3 + 2.2, H3 - 1.8, rp)
        .into_iter()
        .map(|y| bx(-H3 - 0.1, H3 + 0.1, y - rw / 2.0, y + rw / 2.0, za - rd, za + 1.0))
        .collect::<Vec<_>>();
    let plate = diff(&plate, &[&union(&rakes) - &bx(-BX0 - 0.5, BX0 + 0.5, CY - BY0 - 0.5, CY + BY0 + 0.5, -1.0, 5.0)]);
    let st1 = storey(cfg, 0).translate(0.0, CY, ZB - 0.01);
    let base_ = union(&[plate, base(cfg, &mut rng), st1, outer_walls(cfg, za, &mut rng)]);
    let z1 = ZB - 0.01 + HEIGHTS[0];
    let (t1, z2) = tier(cfg, 0, z1);
    let (t2, z3) = tier(cfg, 1, z2);
    let top_ = top(cfg, z3);
    let mut pieces = vec![
        ("base", base_),
        ("tier1", t1.translate(0.0, CY, 0.0)),
        ("tier2", t2.translate(0.0, CY, 0.0)),
        ("top", top_.translate(0.0, CY, 0.0)),
    ];
    make_room(&mut pieces, "base", "tier1", 130.0, 80.0);
    make_room(&mut pieces, "tier1", "tier2", 130.0, 80.0);
    make_room(&mut pieces, "tier2", "top", 130.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Face-local loophole cutter: square, round or triangular, through the wall.
fn loophole(kind: &str, u: f64, z: f64, s: f64) -> Manifold {
    if kind == "sq" {
        return bx(u - s / 2.0, u + s / 2.0, -0.5, T + 0.5, z - s / 2.0, z + s / 2.0);
    }
    if kind == "rd" {
        return cyl_y(u, z, s / 2.0 + 0.1, -0.5, T + 0.5, 20);
    }
    let tri = vec![[u - s * 0.65, z - s * 0.5], [u + s * 0.65, z - s * 0.5], [u, z + s * 0.6]];
    prism_on(
        &tri.iter().copied().map(|[a, b]| [a, b]).collect::<Vec<_>>(),
        -0.5,
        T + 0.5,
        M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]),
        V3::splat(0.0),
    )
}

fn band(cfg: &Cfg, l: f64, h: f64) -> Manifold {
    let pr = cfg.pick(0.5, 0.6);
    let slab = bx(-l / 2.0, l / 2.0, -pr, 0.05, 0.0, h);
    let g = cfg.pick(0.34, 0.6);
    let grooves = arange(-l / 2.0 + 2.0, l / 2.0 - 0.5, 2.0)
        .into_iter()
        .map(|x| bx(x - g / 2.0, x + g / 2.0, -pr - 0.1, -pr + 0.3, -0.1, h + 0.1))
        .collect::<Vec<_>>();
    let cap = bx(-l / 2.0, l / 2.0, -pr - 0.5, 0.05, h - 0.1, h + cfg.fdm_min(1.0, 1.5));
    union(&[diff(&slab, &grooves), cap])
}

/// Outer gallery round the top story at its floor: a deck on a 45-degree underside (a ring, so the
/// stacking cavity under the story stays clear), plank grooves, posts and two rails.
fn gallery(cfg: &Cfg, w: f64, d_: f64, out: f64) -> Manifold {
    let deck = hull(&[
        bx(-w / 2.0 - out, w / 2.0 + out, -d_ / 2.0 - out, d_ / 2.0 + out, FLOOR - 1.0, FLOOR),
        bx(-w / 2.0, w / 2.0, -d_ / 2.0, d_ / 2.0, FLOOR - 1.0 - out - 0.01, FLOOR - 1.0 - out),
    ]);
    let deck = &deck - &bx(-w / 2.0 + T, w / 2.0 - T, -d_ / 2.0 + T, d_ / 2.0 - T, -10.0, FLOOR - 0.5);
    // V-cut plank joints
    let planks = arange(-w / 2.0 - out + 2.0, w / 2.0 + out - 1.0, 2.0)
        .into_iter()
        .map(|x| {
            vgroove(
                v(x, -d_ / 2.0 - out - 1.0, FLOOR),
                v(x, d_ / 2.0 + out + 1.0, FLOOR),
                v(0.0, 0.0, 1.0),
                cfg.pick(0.25, 0.35),
                0.8,
            )
        })
        .collect::<Vec<_>>();
    // grooves stop short of the walls
    let deck = diff(&deck, &[&union(&planks) - &bx(-w / 2.0 - 0.4, w / 2.0 + 0.4, -d_ / 2.0 - 0.4, d_ / 2.0 + 0.4, -10.0, 10.0)]);
    let po = out - 0.7;
    let pr = cfg.r_haft(0.5);
    let (hx, hy) = (w / 2.0 + po, d_ / 2.0 + po);
    let mut posts: Vec<Manifold> = Vec::new();
    for x in linspace(-hx, hx, ((2.0 * hx / 3.4).floor() as i64 + 1).max(2) as usize) {
        posts.extend([cyl(x, -hy, FLOOR - 0.1, pr, 3.8, 10), cyl(x, hy, FLOOR - 0.1, pr, 3.8, 10)]);
    }
    for y in linspace(-hy, hy, ((2.0 * hy / 3.4).floor() as i64 + 1).max(2) as usize).collect::<Vec<_>>()
        [1..linspace(-hy, hy, ((2.0 * hy / 3.4).floor() as i64 + 1).max(2) as usize).collect::<Vec<_>>().len() - 1]
        .iter()
        .copied()
    {
        posts.extend([cyl(-hx, y, FLOOR - 0.1, pr, 3.8, 10), cyl(hx, y, FLOOR - 0.1, pr, 3.8, 10)]);
    }
    let rw = cfg.fdm_min(0.8, 1.1);
    let mut rails: Vec<Manifold> = Vec::new();
    for zr in [FLOOR + 1.8, FLOOR + 3.4] {
        for sy in [-1.0, 1.0] {
            rails.push(bx(-hx - rw / 2.0, hx + rw / 2.0, sy * hy - rw / 2.0, sy * hy + rw / 2.0, zr, zr + rw));
        }
        for sx in [-1.0, 1.0] {
            rails.push(bx(sx * hx - rw / 2.0, sx * hx + rw / 2.0, -hy - rw / 2.0, hy + rw / 2.0, zr, zr + rw));
        }
    }
    union(&[vec![deck], posts, rails].concat())
}

/// Story k shell (origin at its floor-slab bottom) with board band, loopholes, windows, interior.
fn storey(cfg: &Cfg, k: i64) -> Manifold {
    let [w, d_] = SIZES[k as usize];
    let h = HEIGHTS[k as usize];
    let mut body = shell(w, d_, h, T, FLOOR, 0.0);
    let mut adds: Vec<Manifold> = Vec::new();
    let kinds = ["sq", "rd", "tri"];
    for (i, face) in ["front", "right", "back", "left"].into_iter().enumerate() {
        let l = if matches!(face, "front" | "back") { w } else { d_ };
        let mut cuts: Vec<Manifold> = Vec::new();
        if k == 0 && face == "front" {
            cuts.push(bx(-5.0, 5.0, -0.1, T + 0.1, FLOOR, FLOOR + 30.0));
        }
        let zl = FLOOR + (if k == 0 { 9.0 } else { 4.0 });
        let n = ((l / 8.0).floor() as i64).max(2);
        for j in 0..n {
            let u_ = -l / 2.0 + (j as f64 + 0.5) * l / n as f64;
            // door and stone-drop bays
            if k == 0 && face == "front" && (u_.abs() < 8.0 || u_.abs() > w / 2.0 - 9.0) {
                continue;
            }
            cuts.push(loophole(kinds[((i as i64 + j) % 3) as usize], u_, zl, cfg.pick(1.8, 2.2)));
        }
        if k > 0 || face != "front" {
            let [ww, hh] = if k == 0 { [8.0, 6.0] } else { [(l - 10.0).min(9.0), h - FLOOR - 8.0] };
            let wz = FLOOR + (if k == 0 { 20.0 } else { 7.0 });
            cuts.push(bx(-ww / 2.0, ww / 2.0, -0.1, T + 0.1, wz, wz + hh));
            let bw = cfg.fdm_min(0.7, 1.0);
            let bars = arange(-ww / 2.0 + 1.4, ww / 2.0 - 0.6, cfg.pick(1.6, 2.2))
                .into_iter()
                .map(|x| bx(x - bw / 2.0, x + bw / 2.0, 0.6, 0.6 + cfg.fdm_min(0.8, 1.1), wz - 0.1, wz + hh + 0.1))
                .collect::<Vec<_>>();
            let fr = &bx(-ww / 2.0 - 1.0, ww / 2.0 + 1.0, -cfg.fdm_min(0.8, 1.2), 0.05, wz - 1.0, wz + hh + 1.0)
                - &bx(-ww / 2.0, ww / 2.0, -2.0, 1.0, wz, wz + hh);
            adds.extend([on_face(&union(&bars), face, w, d_), on_face(&fr, face, w, d_)]);
            // two plank shutters hinged open flat against the wall either side of the frame
            if k > 0 {
                let st = cfg.fdm_min(0.8, 1.4);
                let sw_ = (ww / 2.0).min(l / 2.0 - ww / 2.0 - 1.6);
                let shut = vec![
                    bx(ww / 2.0 + 1.1, ww / 2.0 + 1.1 + sw_, -st, 0.05, wz - 0.6, wz + hh + 0.6),
                    bx(-ww / 2.0 - 1.1 - sw_, -ww / 2.0 - 1.1, -st, 0.05, wz - 0.6, wz + hh + 0.6),
                ];
                let gg = cfg.pick(0.34, 0.6);
                let sg2 = if !cfg.fdm {
                    {
                        let mut list = Vec::new();
                        for sgn in [-1.0, 1.0] {
                            for f in [1.0 / 3.0, 2.0 / 3.0] {
                                list.push(bx(
                                    sgn * (ww / 2.0 + 1.1 + f * sw_) - gg / 2.0,
                                    sgn * (ww / 2.0 + 1.1 + f * sw_) + gg / 2.0,
                                    -st - 0.1,
                                    -st + 0.3,
                                    wz - 0.7,
                                    wz + hh + 0.7,
                                ));
                            }
                        }
                        list
                    }
                } else {
                    Vec::new()
                };
                adds.push(on_face(&diff(&union(&shut), &sg2), face, w, d_));
            }
        }
        for c in &cuts {
            body = &body - &on_face(c, face, w, d_);
        }
        let hb = FLOOR + (if k == 0 { 6.0 } else { 2.5 });
        let band_ = band(cfg, l, hb);
        // notch the band round each opening; a notch whose foot falls inside the cap is taken down to
        // the slab top, so it leaves no thin strip of cap under the opening
        let bbs = cuts.iter().map(|c| bounds(c)).collect::<Vec<_>>();
        let band_ = diff(
            &band_,
            &bbs.iter()
                .copied()
                .map(|b| bx(b[0], b[3], -3.0, 1.0, if b[2] < hb + 1.6 { b[2].min(hb - 0.2) } else { b[2] }, b[5]))
                .collect::<Vec<_>>(),
        );
        adds.push(on_face(&band_, face, w, d_));
        // head beam
        adds.push(on_face(&bx(-l / 2.0, l / 2.0, -0.6, 0.05, h - cfg.fdm_min(1.0, 1.2), h), face, w, d_));
    }
    // plank door leaves standing open and a heavy lintel
    if k == 0 {
        let lint = bx(-6.4, 6.4, -0.9, T, FLOOR + 30.0, FLOOR + 32.4);
        let jambs = vec![bx(-6.6, -5.0, -0.9, T, FLOOR, FLOOR + 30.1), bx(5.0, 6.6, -0.9, T, FLOOR, FLOOR + 30.1)];
        let leaf = vec![
            bx(-6.4 - 5.0, -6.8, cfg.pick(-1.0, -1.3), 0.05, FLOOR + 0.2, FLOOR + 29.8),
            bx(6.8, 6.8 + 4.6, cfg.pick(-1.0, -1.3), 0.05, FLOOR + 0.2, FLOOR + 29.8),
        ];
        let studs = {
            let mut list = Vec::new();
            for x in [-9.0, 9.2] {
                for z in arange(FLOOR + 4.0, FLOOR + 28.0, 4.0) {
                    list.push(sphere(if !cfg.fdm { 0.45 } else { 0.6 }, 10).translate(x, cfg.pick(-1.0, -1.3), z));
                }
            }
            list
        };
        adds.push(on_face(&union(&[vec![lint], jambs, leaf, studs].concat()), "front", w, d_));
        // stone-drop bays at the front corners: 45-degree underside, drop slot in the bay floor
        for s in [-1.0, 1.0] {
            let u_ = s * (w / 2.0 - 4.5);
            let prof = vec![[0.05, FLOOR + 6.0], [-3.0, FLOOR + 6.0], [-3.0, FLOOR + 3.0], [0.05, FLOOR - 0.05]];
            let bay = prism(&prof, u_ - 3.5, u_ + 3.5);
            let bay = &bay + &bx(u_ - 3.5, u_ + 3.5, -3.0, 0.05, FLOOR + 6.0, FLOOR + 9.4);
            let bay = &bay + &bx(u_ - 3.8, u_ + 3.8, -3.3, 0.05, FLOOR + 9.4, FLOOR + 10.4);
            let slot = bx(u_ - 2.0, u_ + 2.0, -1.9, -0.9, FLOOR - 1.0, FLOOR + 8.0);
            let hole = bx(u_ - 2.0, u_ + 2.0, -0.2, T + 0.5, FLOOR + 1.0, FLOOR + 8.0);
            body = &body - &on_face(&hole, "front", w, d_);
            adds.push(on_face(
                &diff(&bay, &[slot, bx(u_ - 2.0, u_ + 2.0, -1.9, 0.06, FLOOR + 1.0, FLOOR + 8.0)]),
                "front",
                w,
                d_,
            ));
        }
    }
    let mut body = union(&[vec![body], adds].concat());
    // open the stone-drop bays through the band too
    if k == 0 {
        body = diff(
            &body,
            &[-1.0, 1.0]
                .into_iter()
                .map(|s| {
                    on_face(
                        &bx(s * (w / 2.0 - 4.5) - 2.0, s * (w / 2.0 - 4.5) + 2.0, -1.9, T + 0.5, FLOOR + 1.0, FLOOR + 8.0),
                        "front",
                        w,
                        d_,
                    )
                })
                .collect::<Vec<_>>(),
        );
    }
    let mut body = diff(&body, &[floorboards(w, d_, FLOOR, T, 2.6)]);
    if k == 2 {
        body = union(&[body, gallery(cfg, w, d_, 3.0)]);
    }
    let (ix0, ix1, iy0, iy1) = (-w / 2.0 + T, w / 2.0 - T, -d_ / 2.0 + T, d_ / 2.0 - T);
    let mut parts: Vec<Manifold> = Vec::new();
    if k == 0 {
        let (nst, sw) = (8, 3.0);
        for j in 0..nst {
            let x0 = ix1 - 6.0 - (j as f64 + 1.0) * sw;
            parts.push(bx(
                x0,
                if j != 0 { x0 + sw } else { ix1 - 6.0 },
                iy1 - 5.0,
                iy1 + 0.01,
                FLOOR - 0.1,
                FLOOR + 3.4 * (nst - j) as f64,
            ));
        }
        for y0 in [iy0 + 8.0] {
            parts.push(bx(ix0 - 0.01, ix0 + 1.4, y0, y0 + 12.0, FLOOR + 10.0, FLOOR + 11.2));
            parts.push(bx(ix0 - 0.01, ix0 + 3.0, y0, y0 + 12.0, FLOOR - 0.1, FLOOR + 1.2));
            for y in arange(y0 + 1.5, y0 + 11.0, 2.4) {
                parts.push(cyl(ix0 + 1.8, y, FLOOR + 1.0, cfg.r_haft(0.5), 18.0, 10));
            }
        }
        parts.push(bx(ix1 - 7.0, ix1 - 0.01, iy0 + 2.0, iy0 + 6.0, FLOOR - 0.1, FLOOR + 4.0));
    } else {
        parts.push(bx(ix0 + 1.0, ix0 + 6.0, iy1 - 4.0, iy1 - 0.01, FLOOR - 0.1, FLOOR + 3.5));
        parts.push(bx(-3.0, 3.0, -2.0, 2.0, FLOOR + 2.2, FLOOR + 2.2 + cfg.fdm_min(0.8, 1.2)));
        for s in [-1.0, 1.0] {
            parts.push(bx(s * 2.5 - 0.5, s * 2.5 + 0.5, -1.6, 1.6, FLOOR - 0.1, FLOOR + 2.3));
        }
    }
    union(&[vec![body], parts].concat())
}

/// Half sizes of the base at course boundary k of n: a concave batter (flared foot, near-vertical top).
fn hb(k: f64, n: f64) -> [f64; 2] {
    let f = (1.0 - k / n).powi(2);
    [BX1 + (BX0 - BX1) * f, BY1 + (BY0 - BY1) * f]
}

/// Battered base with a concave (curved) profile: six courses, each a frustum between the half
/// sizes at its boundaries, with V-cut bed joints and irregular, staggered V-cut head joints and
/// long-and-short corner stones.
fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let n = 6;
    let ch = ZB / n as f64;
    let (mut courses, mut joints) = (Vec::new(), Vec::new());
    let dep = cfg.pick(0.35, 0.45);
    for k in 0..n {
        let [[hx0, hy0], [hx1, hy1]] = [hb(k as f64, n as f64), hb(k as f64 + 1.0, n as f64)];
        let (z0, z1) = (k as f64 * ch, (k as f64 + 1.0) * ch);
        courses.push(hull(&[
            bx(-hx0, hx0, CY - hy0, CY + hy0, z0, z0 + 0.01),
            bx(-hx1, hx1, CY - hy1, CY + hy1, z1 - 0.01, z1 + 0.01),
        ]));
        // faces: (outward horizontal unit, half length along the face, run inward over the course)
        for (hdir, [l0, l1], [r0, r1]) in [
            ([0.0, -1.0, 0.0], [hx0, hx1], [hy0, hy1]),
            ([0.0, 1.0, 0.0], [hx0, hx1], [hy0, hy1]),
            ([-1.0, 0.0, 0.0], [hy0, hy1], [hx0, hx1]),
            ([1.0, 0.0, 0.0], [hy0, hy1], [hx0, hx1]),
        ] {
            let h = V3(hdir);
            // along the face
            let t = v(-h[1], h[0], 0.0);
            let mut nrm = h * ch + v(0.0, 0.0, 1.0) * (r0 - r1);
            nrm = nrm / nrm.len();
            let c0 = v(0.0, CY, z0) + h * r0;
            let c1 = v(0.0, CY, z1) + h * r1;
            if k > 0 {
                joints.push(vgroove(c0 - t * (l0 + 1.0), c0 + t * (l0 + 1.0), nrm, dep, 0.8));
            }
            // head joints: irregular lengths; the corner stones alternate long and short
            let mut u_ = -l0 + (if k % 2 != 0 { 4.2 } else { 2.4 });
            while u_ < l0 - 2.0 {
                joints.push(vgroove(c0 + t * u_ + v(0.0, 0.0, 0.15), c1 + t * u_ * (l1 / l0) + v(0.0, 0.0, 0.4), nrm, dep, 0.8));
                u_ += rng.uniform(3.4, 6.6);
            }
        }
    }
    let base = diff(&union(&courses), &joints);
    // stair cut into the front, with a stone cheek either side
    let yf = CY - BY0;
    let sw = 6.0;
    let notch = bx(-sw, sw, yf - 1.0, CY - BY1 + 1.8, 0.8, ZB + 1.0);
    let base = &base - &notch;
    let nst = 6;
    let run = (CY - BY1 + 1.8 - yf) / nst as f64;
    let steps = (0..nst)
        .map(|k| bx(-sw - 0.01, sw + 0.01, yf + k as f64 * run, CY - BY1 + 1.9, 0.0, ZB * (k as f64 + 1.0) / nst as f64))
        .collect::<Vec<_>>();
    union(&[vec![base], steps].concat())
}

/// Low stone outer wall round the plate with a coped top, V-cut joints and a front gateway of two
/// posts and two crossbeams in line with the stair.
fn outer_walls(cfg: &Cfg, za: f64, rng: &mut Rng) -> Manifold {
    let (t, hw, gw2) = (2.4, 5.5, 7.5);
    let e = H3;
    let runs = vec![[-e, e, e - t, e], [-e, -e + t, -e, e], [e - t, e, -e, e], [-e, -gw2, -e, -e + t], [gw2, e, -e, -e + t]];
    let (mut parts, mut cuts) = (Vec::new(), Vec::new());
    let dep = cfg.pick(0.35, 0.45);
    // thickness of the coping, which stands out 0.4 mm on both sides
    let ch = cfg.fdm_min(0.8, 1.0);
    for [x0, x1, y0, y1] in runs.iter().copied() {
        parts.push(bx(x0, x1, y0, y1, za - 0.2, za + hw));
        if x1 - x0 >= y1 - y0 {
            parts.push(&bx(x0, x1, y0 - 0.4, y1 + 0.4, za + hw, za + hw + ch) ^ &bx(-e, e, -e, e, 0.0, 50.0));
            parts.push(cyl_x((y0 + y1) / 2.0, za + hw + ch, cfg.pick(0.8, 0.9), x0, x1, 16));
            for [yf, sgn] in [[y0, -1.0], [y1, 1.0]] {
                if yf.abs() > e - 0.01 {
                    // outer face is the plate edge
                    continue;
                }
                for (_, zz) in [za + 1.9, za + 3.7].into_iter().enumerate() {
                    cuts.push(vgroove(v(x0, yf, zz), v(x1, yf, zz), v(0.0, sgn, 0.0), dep, 0.8));
                }
                for (row, [zl, zh]) in [[za, za + 1.9], [za + 1.9, za + 3.7], [za + 3.7, za + hw]].into_iter().enumerate() {
                    for xx in arange(x0 + 1.5 + 1.7 * modulo(row as f64, 2.0) + rng.uniform(0.0, 0.8), x1 - 1.0, 3.4) {
                        cuts.push(vgroove(v(xx, yf, zl + 0.2), v(xx, yf, zh), v(0.0, sgn, 0.0), dep, 0.8));
                    }
                }
            }
        } else {
            parts.push(&bx(x0 - 0.4, x1 + 0.4, y0, y1, za + hw, za + hw + ch) ^ &bx(-e, e, -e, e, 0.0, 50.0));
            parts.push(cyl_y((x0 + x1) / 2.0, za + hw + ch, cfg.pick(0.8, 0.9), y0, y1, 16));
            for [xf, sgn] in [[x0, -1.0], [x1, 1.0]] {
                if xf.abs() > e - 0.01 {
                    continue;
                }
                for zz in [za + 1.9, za + 3.7] {
                    cuts.push(vgroove(v(xf, y0, zz), v(xf, y1, zz), v(sgn, 0.0, 0.0), dep, 0.8));
                }
                for (row, [zl, zh]) in [[za, za + 1.9], [za + 1.9, za + 3.7], [za + 3.7, za + hw]].into_iter().enumerate() {
                    for yy in arange(y0 + 1.5 + 1.7 * modulo(row as f64, 2.0) + rng.uniform(0.0, 0.8), y1 - 1.0, 3.4) {
                        cuts.push(vgroove(v(xf, yy, zl + 0.2), v(xf, yy, zh), v(sgn, 0.0, 0.0), dep, 0.8));
                    }
                }
            }
        }
    }
    let walls = diff(&union(&parts), &cuts);
    // gateway: posts at the opening, a tie beam and a longer top beam with tilted ends
    let pw = 1.8;
    let mut gate = vec![
        bx(-gw2, -gw2 + pw, -e, -e + pw + 0.4, za - 0.2, za + 15.0),
        bx(gw2 - pw, gw2, -e, -e + pw + 0.4, za - 0.2, za + 15.0),
    ];
    gate.push(bx(-gw2 - 0.6, gw2 + 0.6, -e + 0.2, -e + pw + 0.2, za + 11.5, za + 12.7));
    gate.push(bx(-gw2 - 2.4, gw2 + 2.4, -e + 0.1, -e + pw + 0.3, za + 15.0, za + 16.4));
    for sx in [-1.0, 1.0] {
        gate.push(hull(&[
            bx(sx * (gw2 + 2.4) - 0.01, sx * (gw2 + 2.4) + 0.01, -e + 0.1, -e + pw + 0.3, za + 15.0, za + 16.4),
            bx(sx * (gw2 + 3.4) - 0.01, sx * (gw2 + 3.4) + 0.01, -e + 0.1, -e + pw + 0.3, za + 15.8, za + 17.0),
        ]));
    }
    // strut between the beams
    gate.push(bx(-1.2, 1.2, -e + 0.1, -e + pw + 0.3, za + 12.7, za + 15.0));
    union(&[vec![walls], gate].concat())
}

fn cavity(w: f64, d: f64, z_wall: f64, cap: [f64; 2]) -> (Manifold, f64) {
    let (hx, hy) = (w / 2.0 - T - CLEAR - 1.6, d / 2.0 - T - CLEAR - 1.6);
    let (hx, hy) = (hx.min(cap[0]), hy.min(cap[1]));
    let z0 = z_wall - LIP - 0.01;
    let top = bx(-(hx - hy) - 0.01, hx - hy + 0.01, -0.01, 0.01, z0 + hy, z0 + hy + 0.01);
    (hull(&[bx(-hx, hx, -hy, hy, z0, z0 + 0.01), top]), z0 + hy)
}

/// Gable standing on the front slope of a hip roof, its face at the eave line, with board grooves,
/// bargeboards and a ridge cap; it runs back into the roof. half: the roof's half extent on that side
/// (info["B"] for the front; info["A"] for a side gable, which the caller rotates into place).
/// curved: a cusped (bell) gable, rounded at the apex and flaring to the eaves.
fn front_gable(cfg: &Cfg, info: &HipInfo, wg: f64, hg: f64, depth: f64, half: Option<f64>, curved: bool) -> Manifold {
    let b = match half {
        Some(half) => half,
        None => info.b,
    };
    let z0 = info.h(0.0) - 0.2;
    let xs: Vec<f64>;
    let zf: Vec<f64>;
    let mut tri: Vec<[f64; 2]>;
    if curved {
        xs = linspace(-wg / 2.0, wg / 2.0, 25).collect::<Vec<_>>();
        // edge height: the flare does not run out to a sliver
        let e0 = 0.9;
        zf = xs.iter().copied().map(|x| z0 + e0 + (hg - e0) * (1.0 - (2.0 * x / wg).powi(2)).powi(2)).collect::<Vec<_>>();
        tri = [
            xs.iter().copied().zip(zf.iter().copied()).map(|(x, z)| [x, z]).collect::<Vec<_>>(),
            vec![[wg / 2.0, z0 - 1.0], [-wg / 2.0, z0 - 1.0]],
        ]
        .concat();
        tri = tri.iter().rev().cloned().collect::<Vec<_>>();
    } else {
        xs = vec![-wg / 2.0, 0.0, wg / 2.0];
        zf = vec![z0, z0 + hg, z0];
        tri = vec![[-wg / 2.0, z0], [wg / 2.0, z0], [0.0, z0 + hg]];
    }
    // (a, b, e) -> (a, e, b)
    let big_a = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]);
    let yb = -b + 0.6;
    let g = prism_on(&tri, yb, yb + depth, big_a, V3::splat(0.0));
    let gw = cfg.pick(0.34, 0.6);
    let grooves = arange(-wg / 2.0 + 2.0, wg / 2.0 - 1.0, 2.0)
        .into_iter()
        .map(|x| bx(x - gw / 2.0, x + gw / 2.0, yb - 0.1, yb + 0.3, z0 - 1.0, z0 + hg + 1.0))
        .collect::<Vec<_>>();
    let g = &diff(&g, &grooves) ^ &prism_on(&tri, yb - 1.0, yb + depth + 1.0, big_a, V3::splat(0.0));
    let th = cfg.fdm_min(1.0, 1.2);
    let mut barge: Vec<Manifold> = Vec::new();
    let lift = xs.iter().copied().map(|x| 0.2 + 0.4 * (1.0 - (2.0 * x / wg).abs())).collect::<Vec<_>>();
    let xo = xs.iter().copied().map(|x| x + (if x.abs() > wg / 2.0 - 1e-06 { sign(x) * 0.4 } else { 0.0 })).collect::<Vec<_>>();
    for a in 0..xs.len() - 1 {
        barge.push(rod(v(xo[a], yb - 0.3, zf[a] + lift[a]), v(xo[a + 1], yb - 0.3, zf[a + 1] + lift[a + 1]), th * 0.7, 10));
    }
    let ridge = rod(v(0.0, yb - 0.3, z0 + hg + 0.6), v(0.0, yb + depth, z0 + hg + 0.6), th, 12);
    let crest = &cyl_y(0.0, z0 + hg * 0.45, cfg.pick(1.6, 1.8), yb - 0.6, yb + 0.1, 24)
        - &cyl_y(0.0, z0 + hg * 0.45, cfg.pick(0.8, 0.6), yb - 1.0, yb + 0.2, 20);
    union(&[vec![g, ridge, crest], barge].concat())
}

fn tier(cfg: &Cfg, k: i64, z_wall: f64) -> (Manifold, f64) {
    let [[wl, dl], [wu, du]] = [SIZES[k as usize], SIZES[(k + 1) as usize]];
    let (roof, info) =
        hip_roof(cfg, wl, dl, z_wall, "tile", None, OES[k as usize], 0.7, 1.4, 1.2, 2.0, None, T, LIP, Some(0.0), DRESS);
    let (ax, ay) = (wu / 2.0, du / 2.0);
    let (h, a, b) = (|x: f64| info.h(x), info.a, info.b);
    let z_f = h(a - ax).max(h(b - ay)) + 1.0;
    let (cav, ridge) = cavity(wl, dl, z_wall, [ax - 1.5, ay - 1.5]);
    let z_f = z_f.max(ridge + 2.4);
    let core = &bx(-ax, ax, -ay, ay, z_wall - LIP, z_f - FLOOR + 0.1) - &cav;
    let mut gable = front_gable(cfg, &info, (wu * 0.6).min(16.0), if k == 0 { 6.0 } else { 5.5 }, b - ay + 1.0, None, k == 1);
    // side gables on the first tier
    if k == 0 {
        let sg = [-1.0, 1.0]
            .into_iter()
            .map(|s| front_gable(cfg, &info, (du * 0.55).min(14.0), 5.0, a - ax + 1.0, Some(a), false).rotate(0.0, 0.0, s * 90.0))
            .collect::<Vec<_>>();
        gable = union(&[vec![gable], sg].concat());
    }
    let st = storey(cfg, k + 1).translate(0.0, 0.0, z_f - FLOOR);
    let i = ax - T;
    let j = ay - T;
    // roof clear of the room
    let low = &union(&[roof, core, gable]) - &bx(-i, i, -j, j, z_f - 0.3, z_f + 80.0);
    (union(&[low, st]), z_f - FLOOR + HEIGHTS[(k + 1) as usize])
}

/// Original ridge-end ornament: a block carrying rows of round scales, a wave-scroll rising and
/// curling back toward the roof center with a row of cone fins along its outer edge, ending in a
/// bead. s = +1 at the right ridge end, -1 at the left.
fn ornament(cfg: &Cfg, x: f64, s: f64, z0: f64) -> Manifold {
    // scale over the first build
    let sc = 1.3;
    let blk = bx(x - 1.4 * sc, x + 1.4 * sc, -1.3 * sc, 1.3 * sc, z0 - 0.6, z0 + 1.8 * sc);
    let sr = cfg.pick(0.5, 0.6);
    let mut scales: Vec<Manifold> = Vec::new();
    for (row, zz) in arange(z0 + 0.4, z0 + 1.8 * sc - 0.3, 1.0).into_iter().enumerate() {
        for xx in arange(x - 1.4 * sc + 0.6 + 0.5 * modulo(row as f64, 2.0), x + 1.4 * sc - 0.4, 1.0) {
            for yy in [-1.3 * sc, 1.3 * sc] {
                scales.push(sphere(sr, 10).translate(xx, yy, zz));
            }
        }
    }
    let mut pts: Vec<[f64; 2]> = Vec::new();
    let r0 = 2.6 * sc;
    let zb = z0 + 1.8 * sc;
    for t in linspace(0.0, 1.0, 11) {
        let a = PI * 1.5 * t;
        let r = r0 * (1.0 - 0.55 * t);
        pts.push([x - s * (r * a.sin()), zb + r0 + r * -a.cos() + r0 * t]);
    }
    let rr = (0..pts.len()).map(|i| cfg.pick(1.1, 1.2) * (1.0 - 0.35 * i as f64 / 10.0)).collect::<Vec<_>>();
    let mut curl = (0..pts.len() - 1)
        .map(|i| rod(v(pts[i][0], 0.0, pts[i][1]), v(pts[i + 1][0], 0.0, pts[i + 1][1]), rr[i], 12))
        .collect::<Vec<_>>();
    for i in 1..pts.len() - 1 {
        curl.push(sphere(rr[i], 12).translate(pts[i][0], 0.0, pts[i][1]));
    }
    let stem = rod(v(x, 0.0, zb - 0.2), v(pts[0][0], 0.0, pts[0][1]), cfg.pick(1.2, 1.3), 12);
    // fin row: cones standing out from the curl, pointing away from its center
    let (cx, cz) = (x, zb + r0);
    let mut fins: Vec<Manifold> = Vec::new();
    let [fr, fh] = cfg.choose([0.6, 1.3], [0.7, 1.4]);
    for i in 1..pts.len() - 2 {
        let [px, pz] = pts[i];
        let (vx, vz) = (px - cx, pz - cz);
        let l = nonzero(vx.hypot(vz), 1.0);
        let (vx, vz) = (vx / l, vz / l);
        let base = [px + vx * (rr[i] - 0.3), 0.0, pz + vz * (rr[i] - 0.3)];
        let tip = [base[0] + vx * fh, 0.0, base[2] + vz * fh];
        fins.push(hull(&[at(&sphere(fr, 10), V3(base)), at(&sphere(if !cfg.fdm { 0.3 } else { 0.45 }, 8), V3(tip))]));
    }
    let ball = sphere(cfg.pick(1.2, 1.3), 16).translate(pts[pts.len() - 1][0], 0.0, pts[pts.len() - 1][1]);
    union(&[vec![blk, stem, ball], curl, fins, scales].concat())
}

fn top(cfg: &Cfg, z_wall: f64) -> Manifold {
    let [w, d_] = SIZES[2];
    let (roof, info) =
        hip_roof(cfg, w, d_, z_wall, "tile", Some(6.0), OES[2], 0.5, 1.5, 1.6, 1.8, None, T, LIP, Some(1.0), DRESS);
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
    let roof = diff(&roof, &cuts);
    let zr = info.ridge_top;
    let orn = [-1.0, 1.0].into_iter().map(|s| ornament(cfg, s * (xg - 2.0), s, zr - 0.4)).collect::<Vec<_>>();
    union(&[vec![roof], orn].concat())
}
