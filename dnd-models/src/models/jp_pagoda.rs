//! Japan-Inspired Village (#230): Three-Story Pagoda (#236, `jp_pagoda`, 2x2).
//!
//! A tiered timber-and-plaster pagoda on a dressed-stone platform in a raked-gravel square. Each story
//! is a square plaster-and-timber shell, smaller than the one below, under a wide round-tile hip roof
//! with lifted corners (curved roof kit, village_hip::hip_roof, #136). The pieces stack: each tier piece is
//! one roof plus the story that stands on it, with a railed balcony round the story's foot, and drops
//! onto the story below on the roof's locating lip. A central pillar runs up through every story; the
//! pillar top carries a peg that seats in a sleeve hanging under the roof above, so the tiers line up on
//! the pillar axis. The top roof carries a spire: a square plinth, an inverted bowl, seven rings on a
//! mast, a flame ornament and a jewel. Ground story: plank double doors standing open on the front,
//! lattice windows on the other faces, floorboards and an offering dais round the pillar. Upper stories:
//! lattice openings on all four faces and floorboards. Two stone lanterns flank the platform steps.
//! Four pieces: ground (plate, platform and ground story), tier1, tier2 and top.
//! Original design; not a copy of a specific building.
use crate::geom::v;
use crate::kits::japan::teahouse_lantern;
use crate::kits::village::{
    arange, bx, cone, cyl, cylinder, diff, hull, on_face, rod, sphere, union, Opening, CLEAR, DRESS, FLOOR, T,
};
use crate::kits::village_hip::{hip_roof, HipInfo};
use crate::kits::village_masonry::{ashlar_texture, lattice_screen, plaster_timber_texture};
use crate::kits::village_walls::{floorboards, opening_dress, shell};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// story shells (square)
const SIZES: [f64; 3] = [28.0, 22.0, 16.0];
/// story shell heights (floor slab included); 16 and 13 before #561
const HEIGHTS: [f64; 3] = [34.0, 18.0, 15.0];
/// pagoda axis y (steps to the front)
const CY: f64 = 2.0;
/// top of the stone platform
const ZP: f64 = 4.0;
/// hip_roof locating lip depth
const LIP: f64 = 3.0;
/// wide eaves on every tier
const OE: f64 = 6.0;
/// balcony rail height (3.6 before #561)
const RAIL: f64 = 2.8;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(236);
    let ground_ = ground(cfg, &mut rng);
    let z1 = ZP + HEIGHTS[0];
    let (tier1, z2) = tier(cfg, 0, z1);
    let (tier2, z3) = tier(cfg, 1, z2);
    let (roof_, info) = roof(cfg, SIZES[2], z3);
    let (_, _) = cavity(SIZES[2], z3);
    let top = union(&[roof_, sleeve(cfg, z3, z3 + SIZES[2] / 2.0 + 1.5), spire(cfg, info.ridge_top - 0.6)]);
    Ok(Built {
        pieces: vec![
            ("ground", ground_),
            ("tier1", tier1.translate(0.0, CY, 0.0)),
            ("tier2", tier2.translate(0.0, CY, 0.0)),
            ("top", top.translate(0.0, CY, 0.0)),
        ],
        info: Vec::new(),
    })
}

/// #561: face-local bracket clusters on a wall head under the 45-degree roof soffit (after the
/// temple hall's): three stacked blocks stepping out 1, 2 and 3 mm, each 0.3 mm clear of the soffit, a
/// bearing block below, a projecting arm across the middle tier with a bearing block on each end, and
/// rafter ends running down parallel to the soffit between the clusters (resin; FDM keeps the blocks
/// and arms, whose rafters and end blocks measured thin).
fn brackets(cfg: &Cfg, l: f64, hw: f64) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    let n = ((l / 7.0).round_ties_even() as i64).max(2);
    let us = (0..n + 1).map(|k| -l / 2.0 + 2.0 + (l - 4.0) * k as f64 / n as f64).collect::<Vec<_>>();
    let ah = cfg.pick(0.8, 1.2);
    for u_ in us.iter().copied() {
        for [dd, ww] in [[1.0, cfg.pick(1.4, 2.2)], [2.0, cfg.pick(2.2, 2.8)], [3.0, cfg.pick(3.0, 3.4)]] {
            let z1 = hw - dd - 0.3;
            parts.push(bx(u_ - ww / 2.0, u_ + ww / 2.0, -dd, 0.05, z1 - cfg.pick(1.3, 2.4), z1));
        }
        parts.push(bx(u_ - 0.9, u_ + 0.9, -1.4, 0.05, hw - 6.6, hw - 4.6));
        let aw = ((l - 4.0) / n as f64 / 2.0 - 0.4).min(3.4);
        parts.push(bx(u_ - aw, u_ + aw, -1.8, 0.05, hw - 2.3 - ah, hw - 2.3));
        if !cfg.fdm {
            for su in [-1.0, 1.0] {
                parts.push(bx(u_ + su * (aw - 0.4) - 0.7, u_ + su * (aw - 0.4) + 0.7, -1.0, 0.05, hw - 2.31, hw - 1.4));
            }
        }
    }
    if !cfg.fdm {
        for u_ in arange(-l / 2.0 + 1.2, l / 2.0 - 1.0, 1.8) {
            if us.iter().copied().map(|c| (u_ - c).abs()).fold(f64::INFINITY, f64::min) < 4.4 {
                continue;
            }
            parts.push(rod(v(u_, 0.05, hw - 1.0), v(u_, -2.2, hw - 3.25), 0.5, 8));
        }
    }
    union(&parts)
}

/// #561: pent skirt roof round the ground story (origin at the floor-slab bottom): a pyramidal ring
/// sloping from the wall at zt down `drop` over `out`, with a 45-degree underside back to the wall,
/// tile rolls down each slope and hip rolls at the corners.
fn pent_skirt(cfg: &Cfg, s: f64, zt: f64, out: f64, drop: f64) -> Manifold {
    let a = s / 2.0;
    let th = cfg.fdm_min(0.9, 1.2);
    let b = a + out;
    let ring = hull(&[
        bx(-a, a, -a, a, zt - 0.01, zt),
        bx(-b, b, -b, b, zt - drop - 0.01, zt - drop),
        bx(-b, b, -b, b, zt - drop - th, zt - drop - th + 0.01),
        bx(-a, a, -a, a, zt - drop - th - out, zt - drop - th - out + 0.01),
    ]);
    let ring = &ring - &bx(-a + 0.4, a - 0.4, -a + 0.4, a - 0.4, 0.0, zt + 1.0);
    let rr = cfg.pick(0.35, 0.5);
    let front = arange(-b + 1.6, b - 1.0, 1.6)
        .into_iter()
        .map(|u_| rod(v(u_, -a + 0.2, zt - 0.05), v(u_, -b + 0.3, zt - drop - 0.05), rr, 6))
        .collect::<Vec<_>>();
    // keep the front slope's rolls inside its own trapezoid (clipped at the hips), then turn to each side
    let wedge =
        hull(&[bx(-a, a, -a - 0.01, -a + 0.4, zt - drop - 1.0, zt + 1.0), bx(-b, b, -b - 0.01, -b, zt - drop - 1.0, zt + 1.0)]);
    let slope = &union(&front) ^ &wedge;
    let clipped = (0..4).map(|f| slope.rotate(0.0, 0.0, 90.0 * f as f64)).collect::<Vec<_>>();
    let hips = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(rod(v(sx * a, sy * a, zt), v(sx * b, sy * b, zt - drop), cfg.pick(0.5, 0.6), 8));
            }
        }
        list
    };
    union(&[vec![ring], clipped, hips].concat())
}

/// Square plaster-and-timber story shell (origin at its floor-slab bottom), openings on all faces.
fn storey(cfg: &Cfg, s: f64, h: f64, front_door: bool) -> Manifold {
    let mut body = shell(s, s, h, T, FLOOR, 0.0);
    let mut adds: Vec<Manifold> = Vec::new();
    for (_, face) in ["front", "right", "back", "left"].into_iter().enumerate() {
        // #561: 19 mm (was 30) so it clears the pent skirt
        let o: Opening;
        if front_door && face == "front" {
            o = Opening { kind: "door", u: 0.0, z0: FLOOR, w: 11.0, h: 19.0, leaf: "both", ..Opening::default() };
        } else if front_door {
            o = Opening { kind: "window", u: 0.0, z0: 11.0, w: 9.0, h: 8.0, ..Opening::default() };
        } else {
            let ww = (s - 9.0).min(9.0);
            o = Opening { kind: "window", u: 0.0, z0: FLOOR + 3.0, w: ww, h: h - FLOOR - 6.5, ..Opening::default() };
        }
        let cut = bx(o.u - o.w / 2.0, o.u + o.w / 2.0, -0.1, T + 0.1, o.z0, o.z0 + o.h);
        body = &body - &on_face(&cut, face, s, s);
        let tex = plaster_timber_texture(cfg, s, 0.0, h, &[cut], s / 2.0 + 0.1, 0.6, true, if h < 20.0 { 0.35 } else { 0.62 });
        adds.push(on_face(&tex, face, s, s));
        if o.kind == "door" {
            adds.push(on_face(&opening_dress(cfg, &o, "timber", T), face, s, s));
        } else {
            let frame = &bx(-o.w / 2.0 - 1.0, o.w / 2.0 + 1.0, -cfg.fdm_min(0.8, 1.2), 0.05, o.z0 - 1.0, o.z0 + o.h + 1.0)
                - &bx(-o.w / 2.0, o.w / 2.0, -2.0, 1.0, o.z0, o.z0 + o.h);
            adds.extend([on_face(&lattice_screen(cfg, 0.0, o.z0, o.w, o.h, T), face, s, s), on_face(&frame, face, s, s)]);
        }
        // #561: bracket clusters and rafter ends under the eave
        adds.push(on_face(&brackets(cfg, s, h), face, s, s));
    }
    if front_door {
        // 7 mm under the main eave, so it shows
        adds.push(pent_skirt(cfg, s, 27.0, 3.0, 1.6));
    }
    let body = union(&[vec![body], adds].concat());
    diff(&body, &[floorboards(s, s, FLOOR, T, 2.8)])
}

fn peg_r(cfg: &Cfg) -> f64 {
    cfg.pick(0.9, 1.1)
}

/// Central pillar from the floor to just under the sleeve of the roof above, with the locating peg.
fn pillar(cfg: &Cfg, z0: f64, z_top_wall: f64) -> Manifold {
    let zt = z_top_wall - LIP - 0.3;
    let col = cyl(0.0, 0.0, z0 - 0.1, 1.8, zt - z0 + 0.1, cfg.seg(32));
    let cap = cyl(0.0, 0.0, zt - cfg.fdm_min(0.8, 1.2), 2.2, cfg.fdm_min(0.8, 1.2), cfg.seg(32));
    let peg = cyl(0.0, 0.0, zt - 0.05, peg_r(cfg), 2.45, cfg.seg(24));
    union(&[col, cap, peg])
}

fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (s, h) = (SIZES[0], HEIGHTS[0]);
    let za = cfg.pick(1.0, 1.6);
    let plate = bx(-25.3, 25.3, -25.3, 25.3, 0.0, za);
    let (rp, rw, rd) = (cfg.pick(1.6, 2.4), cfg.pick(0.6, 1.0), cfg.pick(0.4, 0.5));
    let rakes = arange(-23.6, 23.8, rp)
        .into_iter()
        .map(|y| bx(-25.4, 25.4, y - rw / 2.0, y + rw / 2.0, za - rd, za + 1.0))
        .collect::<Vec<_>>();
    // platform half-size
    let p = 17.0;
    let keep = bx(-p - 0.5, p + 0.5, CY - p - 6.0, CY + p + 0.5, -1.0, 5.0);
    let plate = diff(&plate, &[&union(&rakes) - &keep]);
    let platform = bx(-p, p, CY - p, CY + p, 0.0, ZP);
    let mut texs: Vec<Manifold> = Vec::new();
    for (i, face) in ["front", "right", "back", "left"].into_iter().enumerate() {
        let tex = ashlar_texture(cfg, 2.0 * p, 0.0, ZP, rng, (i % 2) as i64, false, false, Some([1.9, 2.1]), [6.0, 8.5]);
        texs.push(on_face(&tex, face, 2.0 * p, 2.0 * p).translate(0.0, CY, 0.0));
    }
    let coping = bx(-p - 0.4, p + 0.4, CY - p - 0.4, CY + p + 0.4, ZP - cfg.fdm_min(0.8, 1.4), ZP);
    let yf = CY - p;
    let steps = vec![
        bx(-6.0, 6.0, yf - 4.4, yf + 0.1, 0.0, 1.4),
        bx(-6.0, 6.0, yf - 2.9, yf + 0.1, 0.0, 2.7),
        bx(-6.0, 6.0, yf - 1.4, yf + 0.1, 0.0, ZP),
    ];
    let cheeks = [-1.0, 1.0]
        .into_iter()
        .map(|sx| bx(sx * 6.0 - 1.0, sx * 6.0 + 1.0, yf - 4.8, yf + 0.1, 0.0, ZP + 0.6))
        .collect::<Vec<_>>();
    let st = storey(cfg, s, h, true).translate(0.0, 0.0, ZP);
    let zf = ZP + FLOOR;
    let ix = s / 2.0 - T;
    // offering dais round the pillar: a low stepped block, two candle stands, two vases, a cushion
    let dais = &bx(-5.0, 5.0, -5.0, 5.0, zf - 0.1, zf + 1.6) + &bx(-3.6, 3.6, -3.6, 3.6, zf + 1.5, zf + 3.2);
    let mut stands: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        let (x, y) = (sx * 2.6, -2.6);
        stands.push(
            &(&(&cyl(x, y, zf + 3.1, 0.9, cfg.fdm_min(0.5, 1.0), cfg.seg(24))
                + &cyl(x, y, zf + 3.5, cfg.pick(0.35, 0.5), 2.2, 12))
                + &cyl(x, y, zf + 5.6, 0.7, cfg.fdm_min(0.5, 1.0), cfg.seg(24)))
                + &cyl(x, y, zf + 6.0, cfg.pick(0.45, 0.55), 1.4, 12),
        );
        stands.push(
            &cone(sx * 2.6, 2.6, zf + 3.1, 0.9, 0.6, 2.4, cfg.seg(24)) + &cyl(sx * 2.6, 2.6, zf + 5.4, 0.8, 0.6, cfg.seg(24)),
        );
    }
    let tray = &cyl(0.0, -3.0, zf + 3.1, 1.3, 0.6, cfg.seg(32)) + &sphere(0.9, cfg.seg(24)).translate(0.0, -3.0, zf + 4.0);
    let cushion = bx(-2.0, 2.0, -9.5, -6.5, zf - 0.1, zf + 0.9);
    let bell =
        &cone(4.0, -7.0, zf - 0.1, 1.3, 1.6, 1.5, cfg.seg(32)) - &cyl(4.0, -7.0, zf + 0.6, cfg.pick(1.0, 0.5), 2.0, cfg.seg(24));
    let chest = bx(ix - 4.0, ix - 0.01, ix - 7.0, ix - 0.01, zf - 0.1, zf + 4.0);
    let interior = union(&[vec![dais, tray, cushion, bell, chest], stands].concat()).translate(0.0, CY, 0.0);
    let house = union(&[st.translate(0.0, CY, 0.0), interior, pillar(cfg, zf + 3.2, ZP + h).translate(0.0, CY, 0.0)]);
    let lanterns = [-1.0, 1.0].into_iter().map(|sx| teahouse_lantern(cfg, sx * 11.5, CY - p - 4.5)).collect::<Vec<_>>();
    union(&[vec![plate, platform, coping, house], texs, steps, cheeks, lanterns].concat())
}

fn roof(cfg: &Cfg, s: f64, z_wall: f64) -> (Manifold, HipInfo) {
    let (roof, info) = hip_roof(cfg, s, s, z_wall, "tile", None, OE, 0.7, 1.4, 1.2, 2.2, None, T, LIP, Some(0.0), DRESS);
    (roof, info)
}

/// 45-degree pyramid standing on the inner edge of the locating lip (kept hollow under a tier).
fn cavity(s: f64, z_wall: f64) -> (Manifold, f64) {
    let h = s / 2.0 - T - CLEAR - 1.6;
    let z0 = z_wall - LIP - 0.01;
    (hull(&[bx(-h, h, -h, h, z0, z0 + 0.01), bx(-0.01, 0.01, -0.01, 0.01, z0 + h, z0 + h + 0.01)]), z0 + h)
}

/// Railed balcony round a story of half-size a, deck top at z_deck, 45-degree underside.
fn balcony(cfg: &Cfg, a: f64, z_deck: f64, out: f64) -> Manifold {
    let th = cfg.fdm_min(1.0, 1.2);
    let b = a + out;
    let deck = hull(&[bx(-b, b, -b, b, z_deck - th, z_deck), bx(-a, a, -a, a, z_deck - th - out, z_deck - th)]);
    let g = cfg.pick(0.34, 0.6);
    let mut grooves: Vec<Manifold> = Vec::new();
    for k in arange(a + 0.9, b - 0.3, if !cfg.fdm { 0.9 } else { 1.2 }) {
        let ring = &bx(-k - g / 2.0, k + g / 2.0, -k - g / 2.0, k + g / 2.0, z_deck - 0.3, z_deck + 1.0)
            - &bx(-k + g / 2.0, k - g / 2.0, -k + g / 2.0, k - g / 2.0, z_deck - 1.0, z_deck + 2.0);
        grooves.push(ring);
    }
    let deck = if !cfg.fdm { diff(&deck, &grooves) } else { deck };
    let pw = cfg.fdm_min(0.8, 1.0);
    let rr = b - 0.6;
    let mut posts: Vec<Manifold> = Vec::new();
    let n = ((2.0 * rr / 4.0).round_ties_even() as i64).max(2);
    for k in 0..n + 1 {
        let u_ = -rr + 2.0 * rr * k as f64 / n as f64;
        for [x, y] in [[u_, -rr], [u_, rr], [-rr, u_], [rr, u_]] {
            posts.push(bx(x - pw / 2.0, x + pw / 2.0, y - pw / 2.0, y + pw / 2.0, z_deck - 0.1, z_deck + RAIL));
        }
    }
    let mut rails: Vec<Manifold> = Vec::new();
    for [z, rh] in [[z_deck + RAIL, cfg.fdm_min(0.8, 1.1)], [z_deck + RAIL / 2.0, cfg.fdm_min(0.6, 1.0)]] {
        rails.push(
            &bx(-rr - pw / 2.0, rr + pw / 2.0, -rr - pw / 2.0, rr + pw / 2.0, z - rh, z)
                - &bx(-rr + pw / 2.0, rr - pw / 2.0, -rr + pw / 2.0, rr - pw / 2.0, z - 2.0, z + 1.0),
        );
    }
    let caps = {
        let mut list = Vec::new();
        for x in [-rr, rr] {
            for y in [-rr, rr] {
                list.push(sphere(if !cfg.fdm { 0.75 } else { 0.9 }, cfg.seg(16)).translate(x, y, z_deck + RAIL + 0.3));
            }
        }
        list
    };
    union(&[vec![deck], posts, rails, caps].concat())
}

/// Tube hanging under a roof on the pillar axis; its bore takes the peg of the pillar below.
fn sleeve(cfg: &Cfg, z_wall: f64, top: f64) -> Manifold {
    let z0 = z_wall - LIP;
    let tube = cyl(0.0, 0.0, z0, peg_r(cfg) + CLEAR + cfg.pick(0.9, 1.3), top - z0, cfg.seg(32));
    let bore = cyl(0.0, 0.0, z0 - 0.1, peg_r(cfg) + CLEAR, 2.9, cfg.seg(24));
    &tube - &bore
}

/// #561: one feature per upper story. Tier 1: a sutra chest (lid, iron corner plates, lock) on
/// the back wall and a low lectern with an open scroll. Tier 2: a small altar shelf with a seated
/// figure (stacked rounded forms), a halo disc and two candle stands.
fn upper_room(cfg: &Cfg, k: f64, i: f64, zf: f64) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    if k == 0.0 {
        let (x0, x1, y0, y1) = (1.0, i - 0.01, i - 3.6, i - 0.01);
        parts.push(bx(x0, x1, y0, y1, zf - 0.1, zf + 3.2));
        // lid
        parts.push(bx(x0 - 0.3, x1, y0 - 0.3, y1, zf + 3.1, zf + 3.9));
        let fo = cfg.pick(0.25, 0.4);
        for x in [x0 + 0.5, x1 - 0.8] {
            parts.push(bx(x - 0.6, x + 0.6, y0 - fo, y0 + 0.5, zf + 0.2, zf + 3.0));
        }
        parts.push(bx((x0 + x1) / 2.0 - 0.6, (x0 + x1) / 2.0 + 0.6, y0 - fo - 0.3, y0 + 0.5, zf + 1.8, zf + 3.0));
        let (lx, ly) = (-4.5, 2.0);
        let dt = cfg.pick(0.7, 1.2);
        // slanted desk
        parts.extend([
            bx(lx - 0.5, lx + 0.5, ly - 0.5, ly + 0.5, zf - 0.1, zf + 3.0),
            hull(&[
                bx(lx - 1.8, lx + 1.8, ly - 1.0, ly - 0.9, zf + 3.3 - dt, zf + 3.3),
                bx(lx - 1.8, lx + 1.8, ly + 0.9, ly + 1.0, zf + 2.6 - dt, zf + 2.6),
            ]),
        ]);
        // base board
        parts.push(bx(lx - 2.6, lx + 2.6, ly - 1.6, ly + 1.6, zf - 0.1, zf + 0.5));
    } else {
        let sh = bx(-3.6, 3.6, i - 2.6, i - 0.01, zf + 3.2 - cfg.pick(0.8, 1.2), zf + 3.2);
        let bh = cfg.pick(0.4, 0.6);
        let brk = [-3.0, 3.0].into_iter().map(|x| bx(x - bh, x + bh, i - 2.6, i - 0.01, zf - 0.1, zf + 2.5)).collect::<Vec<_>>();
        let fig = vec![
            sphere(1.0, 16).scale(1.3, 1.0, 0.7).translate(0.0, i - 1.4, zf + 3.7),
            sphere(1.0, 16).scale(0.8, 0.7, 1.0).translate(0.0, i - 1.4, zf + 4.9),
            sphere(0.55, 16).translate(0.0, i - 1.4, zf + 6.3),
        ];
        // halo on a back board standing on the shelf (the back wall has a window behind it)
        let halo = union(&[
            cylinder(cfg.pick(0.5, 1.0), 1.6, 1.6, cfg.seg(32)).rotate(-90.0, 0.0, 0.0).translate(0.0, i - 0.9, zf + 6.0),
            bx(-0.6, 0.6, i - 0.9, i - 0.9 + cfg.pick(0.5, 1.0), zf + 3.1, zf + 6.0),
        ]);
        let stands = [-2.6, 2.6]
            .into_iter()
            .map(|x| {
                &cyl(x, i - 1.3, zf + 3.15, cfg.pick(0.35, 0.5), 1.6, 12)
                    + &cyl(x, i - 1.3, zf + 4.7, 0.6, cfg.fdm_min(0.4, 1.0), 16)
            })
            .collect::<Vec<_>>();
        parts.extend([sh, halo]);
        parts.extend(brk);
        parts.extend(fig);
        parts.extend(stands);
    }
    union(&parts)
}

/// Roof over story k plus story k+1 standing on it. Returns (piece, top of the new story).
fn tier(cfg: &Cfg, k: i64, z_wall: f64) -> (Manifold, f64) {
    let (sl, su, hu) = (SIZES[k as usize], SIZES[(k + 1) as usize], HEIGHTS[(k + 1) as usize]);
    let (roof_, info) = roof(cfg, sl, z_wall);
    let a = su / 2.0;
    let (cav, apex) = cavity(sl, z_wall);
    let (h, b) = (|x: f64| info.h(x), info.b);
    let z_roof_at_wall = h(b - a);
    let z_f = (apex + 2.4).max(z_roof_at_wall + 2.2);
    let fill = &bx(-a, a, -a, a, z_wall - LIP, z_f - FLOOR + 0.1) - &cav;
    let st = storey(cfg, su, hu, false).translate(0.0, 0.0, z_f - FLOOR);
    let bal = balcony(cfg, a, z_f, 2.6);
    let z_top = z_f - FLOOR + hu;
    let i = a - T;
    // roof clear of the room
    let base = &union(&[roof_, fill, sleeve(cfg, z_wall, apex + 1.0)]) - &bx(-i, i, -i, i, z_f - 0.3, z_top + 60.0);
    let piece = union(&[base, st, bal, pillar(cfg, z_f, z_top), upper_room(cfg, k as f64, a - T, z_f)]);
    (piece, z_top)
}

/// Spire on the top roof: plinth, inverted bowl, mast with seven rings, flame ornament and jewel.
fn spire(cfg: &Cfg, z0: f64) -> Manifold {
    let sg = cfg.seg(40);
    let plinth = bx(-2.4, 2.4, -2.4, 2.4, z0 - 2.0, z0 + 1.6);
    let plinth = &plinth + &hull(&[bx(-2.4, 2.4, -2.4, 2.4, z0 + 1.6, z0 + 1.61), bx(-2.9, 2.9, -2.9, 2.9, z0 + 2.1, z0 + 2.6)]);
    let bowl =
        &sphere(2.6, sg).scale(1.0, 1.0, 0.85).translate(0.0, 0.0, z0 + 2.6) ^ &bx(-3.0, 3.0, -3.0, 3.0, z0 + 2.6, z0 + 6.0);
    let rm = cfg.pick(0.8, 1.0);
    let z = z0 + 4.8;
    let mast = cyl(0.0, 0.0, z0 + 4.0, rm, 21.0, cfg.seg(24));
    let base_ring = &cone(0.0, 0.0, z, rm, 2.2, 1.0, sg) + &cyl(0.0, 0.0, z + 1.0, 2.2, 0.8, sg);
    let mut rings = vec![base_ring];
    let mut zr = z + 3.0;
    for i in 0..7 {
        let r = 2.1 - 0.08 * i as f64;
        let th = cfg.fdm_min(0.6, 1.0);
        rings.push(&cone(0.0, 0.0, zr, rm, r, r - rm, sg) + &cyl(0.0, 0.0, zr + r - rm, r, th, sg));
        zr += 2.2;
    }
    let zf = zr + 0.6;
    let flame = &sphere(1.0, sg).scale(1.9, 0.9, 2.0).translate(0.0, 0.0, zf + 1.6)
        + &cone(0.0, 0.0, zf + 2.6, 1.7, 0.4, 2.6, sg).scale(1.0, 0.5, 1.0);
    let flame =
        if cfg.fdm { flame.clone() } else { &flame - &sphere(1.0, sg).scale(0.9, 2.0, 1.2).translate(0.0, 0.0, zf + 1.7) };
    let jewel = &(&cyl(0.0, 0.0, zf + 4.8, rm, 0.8, sg) + &sphere(1.1, sg).translate(0.0, 0.0, zf + 6.3))
        + &cone(0.0, 0.0, zf + 7.0, 0.9, 0.2, 1.2, sg);
    union(&[vec![plinth, bowl, mast], rings, vec![flame, jewel]].concat())
}
