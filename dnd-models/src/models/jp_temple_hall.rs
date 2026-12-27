//! Japan-Inspired Village (#230): Temple Main Hall (#235, `jp_temple_hall`, 3x3).
//!
//! A large timber-and-plaster temple hall on a dressed-stone platform in a raked-gravel square. A plank
//! veranda with a railing runs round all four sides, reached by a broad flight of steps at the front
//! between two stone lanterns. Stepped bracket clusters stand on the wall heads under the eaves. The
//! two-tier roof is one removable piece: a wide round-tile hip roof with lifted corners over the hall
//! and veranda, a plaster-and-timber clerestory band standing on it, and an upper round-tile
//! hip-and-gable roof with raised ridge ends (curved roof kit, village_hip::hip_roof, #136). The front
//! opens across three bays whose lattice doors stand slid aside. Inside: floorboards, four round
//! interior columns, and at the back an altar dais with a canopy on posts, a lotus-shaped (stepped)
//! pedestal carrying a gilded orb, two candle stands, two vases of branches, an offering table, a
//! large incense burner, a drum on a stand and a row of cushions. Two pieces: walls and roof.
//! Original design; not a copy of a specific building.
use crate::geom::{linspace, v};
use crate::kits::japan::teahouse_lantern;
use crate::kits::village::{
    arange, bx, cone, cyl, cyl_y, diff, face_ops, hull, linspace_open, make_room, minmax, on_face, prism, rod, sign, sphere,
    union, CLEAR, DRESS, FLOOR, T,
};
use crate::kits::village_hip::{gable_outline, hip_roof, HipInfo};
use crate::kits::village_masonry::{ashlar_texture, lattice_screen, plaster_timber_texture, shoji_panel};
use crate::kits::village_walls::{floorboards, shell};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// plate half size
const H3: f64 = 37.8;
/// platform half sizes
const PX: f64 = 30.0;
const CY: f64 = 3.0;
/// platform half sizes
const PY: f64 = 25.0;
/// platform top
const ZP: f64 = 4.0;
/// hall shell
const W: f64 = 44.0;
/// hall shell
const D: f64 = 34.0;
/// veranda width
const VER: f64 = 5.0;
/// veranda deck top
const ZV: f64 = 5.6;
/// hall shell
const HW: f64 = 33.0;
/// lower and upper eaves
const OE1: f64 = 7.0;
const LIP: f64 = 3.0;
/// clerestory band (upper block) size and height (7.0 before #573)
const UW: f64 = 30.0;
/// clerestory band (upper block) size and height (7.0 before #573)
const UD: f64 = 22.0;
/// clerestory band (upper block) size and height (7.0 before #573)
const UH: f64 = 9.5;
/// lower and upper eaves
const OE2: f64 = 4.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(235);
    let mut pieces = vec![("walls", walls(cfg, &mut rng)), ("roof", roof(cfg))];
    make_room(&mut pieces, "walls", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Face-local stepped bracket clusters on the wall head under the 45-degree roof soffit: three
/// stacked blocks widening upward and stepping out, each 0.3 mm clear of the soffit.
fn brackets(cfg: &Cfg, l: f64, hw: f64) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    let n = ((l / 7.0).round_ties_even() as i64).max(2);
    for k in 0..n + 1 {
        let u_ = -l / 2.0 + 2.0 + (l - 4.0) * k as f64 / n as f64;
        for (_, [dd, ww]) in
            [[1.0, cfg.pick(1.4, 2.2)], [2.0, cfg.pick(2.2, 2.8)], [3.0, cfg.pick(3.0, 3.4)]].into_iter().enumerate()
        {
            let z1 = hw - dd - 0.3;
            let z0 = z1 - cfg.pick(1.3, 2.4);
            parts.push(bx(u_ - ww / 2.0, u_ + ww / 2.0, -dd, 0.05, z0, z1));
        }
        // bearing block
        parts.push(bx(u_ - 0.9, u_ + 0.9, -1.4, 0.05, hw - 6.6, hw - 4.6));
        // #573: a projecting arm across the middle tier with a bearing block on each end
        let ah = cfg.pick(0.8, 1.2);
        parts.push(bx(u_ - 3.4, u_ + 3.4, -1.8, 0.05, hw - 2.3 - ah, hw - 2.3));
        for su in [-1.0, 1.0] {
            parts.push(bx(u_ + su * 3.0 - 0.7, u_ + su * 3.0 + 0.7, -1.0, 0.05, hw - 2.31, hw - 1.4));
        }
    }
    // #573: rafter ends between the clusters, running down parallel to the 45-degree soffit
    let rr = cfg.pick(0.5, 0.6);
    let us = (0..n + 1).map(|k| -l / 2.0 + 2.0 + (l - 4.0) * k as f64 / n as f64).collect::<Vec<_>>();
    for u_ in arange(-l / 2.0 + 1.2, l / 2.0 - 1.0, 1.8) {
        if us.iter().copied().map(|c| (u_ - c).abs()).fold(f64::INFINITY, f64::min) < 4.4 {
            continue;
        }
        parts.push(rod(v(u_, 0.05, hw - 1.0), v(u_, -2.2, hw - 3.25), rr, 8));
    }
    union(&parts)
}

fn interior(cfg: &Cfg) -> Manifold {
    let (w, d) = (W, D);
    let (_, _, iy0, iy1) = (-w / 2.0 + T, w / 2.0 - T, -d / 2.0 + T, d / 2.0 - T);
    let zf = FLOOR;
    let mut parts: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            parts.push(cyl(sx * 10.0, sy * 6.0 + 1.0, zf - 0.1, 1.5, HW - zf + 0.05, cfg.seg(32)));
            parts.push(cyl(sx * 10.0, sy * 6.0 + 1.0, zf - 0.1, 2.2, 0.9, cfg.seg(32)));
        }
    }
    // altar dais at the back with a canopy on four posts
    let ay0 = iy1 - 9.0;
    let dais = &bx(-12.0, 12.0, ay0, iy1 + 0.01, zf - 0.1, zf + 2.4) + &bx(-9.0, 9.0, ay0 + 1.5, iy1 + 0.01, zf + 2.3, zf + 4.0);
    let step = bx(-4.0, 4.0, ay0 - 2.0, ay0 + 0.1, zf - 0.1, zf + 1.2);
    let za = zf + 4.0;
    let posts = {
        let mut list = Vec::new();
        for x in [-7.5, 7.5] {
            for y in [ay0 + 2.5, iy1 - 0.7] {
                list.push(bx(x - 0.6, x + 0.6, y - 0.6, y + 0.6, za - 0.1, za + 18.0));
            }
        }
        list
    };
    let canopy = bx(-8.4, 8.4, ay0 + 1.6, iy1 + 0.01, za + 18.0, za + 19.2);
    let valance = bx(-8.4, 8.4, ay0 + 1.6, ay0 + 1.6 + cfg.fdm_min(0.8, 1.2), za + 16.6, za + 18.05);
    // stepped lotus pedestal with an orb
    let ped = vec![
        cyl(0.0, iy1 - 4.0, za - 0.1, 3.2, 1.2, cfg.seg(40)),
        cyl(0.0, iy1 - 4.0, za + 1.0, 2.4, 1.2, cfg.seg(40)),
        cone(0.0, iy1 - 4.0, za + 2.1, 2.4, 3.2, 1.4, cfg.seg(40)),
    ];
    let petals = linspace_open(0.0, 2.0 * PI, 10)
        .map(|a| sphere(1.0, 16).scale(0.9, 0.9, 1.3).translate(2.6 * a.cos(), iy1 - 4.0 + 2.6 * a.sin(), za + 3.6))
        .collect::<Vec<_>>();
    let orb =
        &sphere(2.4, cfg.seg(40)).translate(0.0, iy1 - 4.0, za + 6.2) + &cyl(0.0, iy1 - 4.0, za + 3.3, 1.4, 2.0, cfg.seg(24));
    let halo = &cyl_y(0.0, za + 7.0, 4.2, iy1 - 1.2, iy1 - 0.4, cfg.seg(48))
        - &cyl_y(0.0, za + 7.0, 3.2, iy1 - 2.0, iy1 + 1.0, cfg.seg(48));
    let halo = &halo + &bx(-0.6, 0.6, iy1 - 1.2, iy1 + 0.01, za - 0.1, za + 3.2);
    parts.extend([dais, step, canopy, valance, orb, halo]);
    parts.extend(posts);
    parts.extend(ped);
    parts.extend(petals);
    // candle stands and vases on the dais, offering table and incense burner in front
    for sx in [-1.0, 1.0] {
        let x = sx * 5.0;
        parts.push(
            &(&(&cyl(x, ay0 + 3.4, za - 0.1, 1.0, cfg.fdm_min(0.6, 1.0), cfg.seg(24))
                + &cyl(x, ay0 + 3.4, za, cfg.pick(0.4, 0.55), 4.6, 12))
                + &cyl(x, ay0 + 3.4, za + 4.5, 0.8, cfg.fdm_min(0.5, 1.0), cfg.seg(24)))
                + &cyl(x, ay0 + 3.4, za + 5.0, cfg.pick(0.45, 0.55), 1.4, 12),
        );
        let vx = sx * 9.5;
        parts.push(
            &cone(vx, ay0 + 1.2, zf + 2.3, 1.1, 0.6, 3.0, cfg.seg(24)) + &cyl(vx, ay0 + 1.2, zf + 5.2, 0.8, 0.8, cfg.seg(24)),
        );
        parts.push(rod(v(vx, ay0 + 1.2, zf + 5.8), v(vx + sx * 0.8, ay0 + 0.6, zf + 9.4), cfg.r_haft(0.45), 8));
    }
    let tbl = bx(-5.0, 5.0, ay0 - 6.0, ay0 - 3.0, zf + 3.0, zf + 3.0 + cfg.fdm_min(0.8, 1.2));
    let tlegs =
        [-4.4, 4.4].into_iter().map(|x| bx(x - 0.5, x + 0.5, ay0 - 5.6, ay0 - 3.4, zf - 0.1, zf + 3.1)).collect::<Vec<_>>();
    let fruit = [-2.5, -1.2, 2.0].into_iter().map(|x| sphere(0.8, 16).translate(x, ay0 - 4.5, zf + 4.4)).collect::<Vec<_>>();
    let burner = &(&cyl(0.0, ay0 - 10.0, zf - 0.1, 1.6, 1.2, cfg.seg(32))
        + &cone(0.0, ay0 - 10.0, zf + 1.0, 1.2, 2.6, 1.0, cfg.seg(32)))
        + &cyl(0.0, ay0 - 10.0, zf + 2.0, 2.6, 1.6, cfg.seg(40));
    let burner = &burner - &cyl(0.0, ay0 - 10.0, zf + 2.8, cfg.pick(1.9, 1.5), 2.0, cfg.seg(32));
    let ears = [-1.0, 1.0]
        .into_iter()
        .map(|sx| {
            bx(sx * 2.4 - cfg.fdm_min(0.4, 0.55), sx * 2.4 + cfg.fdm_min(0.4, 0.55), ay0 - 10.5, ay0 - 9.5, zf + 3.4, zf + 4.8)
        })
        .collect::<Vec<_>>();
    parts.extend([tbl, burner]);
    parts.extend(tlegs);
    parts.extend(fruit);
    parts.extend(ears);
    // drum on a stand to the right, cushions in a row
    let (dx, dy) = (16.0, iy0 + 9.0);
    parts.extend([
        &bx(dx - 2.6, dx + 2.6, dy - 0.6, dy + 0.6, zf - 0.1, zf + 7.0)
            - &bx(dx - 1.8, dx + 1.8, dy - 1.0, dy + 1.0, zf + 1.2, zf + 6.3),
        cyl_y(dx, zf + 4.0, 2.6, dy - 1.4, dy + 1.4, cfg.seg(40)),
    ]);
    for x in [-6.0, -2.0, 2.0, 6.0] {
        parts.push(bx(x - 1.6, x + 1.6, ay0 - 15.0, ay0 - 12.0, zf - 0.1, zf + 0.9));
    }
    union(&parts)
}

fn walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let za = cfg.pick(1.0, 1.6);
    let plate = bx(-H3, H3, -H3, H3, 0.0, za);
    let (rp, rw, rd) = (cfg.pick(1.6, 2.4), cfg.pick(0.6, 1.0), cfg.pick(0.4, 0.5));
    let rakes = arange(-H3 + 2.2, H3 - 1.8, rp)
        .into_iter()
        .map(|y| bx(-H3 - 0.1, H3 + 0.1, y - rw / 2.0, y + rw / 2.0, za - rd, za + 1.0))
        .collect::<Vec<_>>();
    let keep = bx(-PX - 0.5, PX + 0.5, CY - PY - 9.0, CY + PY + 0.5, -1.0, 5.0);
    let plate = diff(&plate, &[&union(&rakes) - &keep]);
    let platform = bx(-PX, PX, CY - PY, CY + PY, 0.0, ZP);
    let mut texs: Vec<Manifold> = Vec::new();
    for (i, face) in ["front", "right", "back", "left"].into_iter().enumerate() {
        let l = if matches!(face, "front" | "back") { 2.0 * PX } else { 2.0 * PY };
        let tex = ashlar_texture(cfg, l, 0.0, ZP, rng, (i % 2) as i64, false, false, Some([1.9, 2.1]), [6.0, 8.5]);
        texs.push(on_face(&tex, face, 2.0 * PX, 2.0 * PY).translate(0.0, CY, 0.0));
    }
    let coping = bx(-PX - 0.4, PX + 0.4, CY - PY - 0.4, CY + PY + 0.4, ZP - cfg.fdm_min(0.8, 1.4), ZP);
    let yf = CY - PY;
    let steps =
        (0..4).map(|k| bx(-9.0, 9.0, yf - 7.2 + 1.8 * k as f64, yf + 0.1, 0.0, ZP * (k as f64 + 1.0) / 4.0)).collect::<Vec<_>>();
    let cheeks = [-1.0, 1.0]
        .into_iter()
        .map(|sx| bx(sx * 9.0 - 1.2, sx * 9.0 + 1.2, yf - 7.6, yf + 0.1, 0.0, ZP + 0.6))
        .collect::<Vec<_>>();
    let lanterns = [-1.0, 1.0].into_iter().map(|sx| teahouse_lantern(cfg, sx * 16.0, yf - 6.0)).collect::<Vec<_>>();
    // veranda deck round the hall with a railing; open at the front stair
    let (w, d_) = (W, D);
    let (vx, vy) = (w / 2.0 + VER, d_ / 2.0 + VER);
    let mut deck = &bx(-vx, vx, -vy, vy, ZP - 0.1, ZV)
        - &bx(-w / 2.0 + 0.5, w / 2.0 - 0.5, -d_ / 2.0 + 0.5, d_ / 2.0 - 0.5, ZP - 1.0, ZV + 1.0);
    let g = cfg.pick(0.34, 0.6);
    if !cfg.fdm {
        let mut rings: Vec<Manifold> = Vec::new();
        for k in arange(w / 2.0 + 1.2, vx - 0.3, 1.2) {
            let kk = k - w / 2.0 + d_ / 2.0;
            rings.push(
                &bx(-k - g / 2.0, k + g / 2.0, -kk - g / 2.0, kk + g / 2.0, ZV - 0.3, ZV + 1.0)
                    - &bx(-k + g / 2.0, k - g / 2.0, -kk + g / 2.0, kk - g / 2.0, ZV - 1.0, ZV + 2.0),
            );
        }
        deck = diff(&deck, &rings);
    }
    let vstep = bx(-7.0, 7.0, -vy - 0.1, -vy + 1.4, ZP - 0.1, ZV);
    let pw = cfg.fdm_min(0.9, 1.1);
    let (rx, ry) = (vx - 0.7, vy - 0.7);
    let (mut posts, mut rails) = (Vec::new(), Vec::new());
    // half-width of the front opening
    let gap = 7.5;
    for x in linspace(-rx, rx, 13) {
        if x.abs() < gap {
            continue;
        }
        posts.push(bx(x - pw / 2.0, x + pw / 2.0, -ry - pw / 2.0, -ry + pw / 2.0, ZV - 0.1, ZV + 6.0));
    }
    for x in linspace(-rx, rx, 13) {
        posts.push(bx(x - pw / 2.0, x + pw / 2.0, ry - pw / 2.0, ry + pw / 2.0, ZV - 0.1, ZV + 6.0));
    }
    for y in linspace(-ry, ry, 9) {
        for sx in [-1.0, 1.0] {
            posts.push(bx(sx * rx - pw / 2.0, sx * rx + pw / 2.0, y - pw / 2.0, y + pw / 2.0, ZV - 0.1, ZV + 6.0));
        }
    }
    for [z, rh] in [[ZV + 6.0, cfg.fdm_min(0.9, 1.1)], [ZV + 3.4, cfg.fdm_min(0.7, 1.0)]] {
        let ring = &bx(-rx - pw / 2.0, rx + pw / 2.0, -ry - pw / 2.0, ry + pw / 2.0, z - rh, z)
            - &bx(-rx + pw / 2.0, rx - pw / 2.0, -ry + pw / 2.0, ry - pw / 2.0, z - 2.0, z + 1.0);
        let ring = &ring - &bx(-gap + 0.6, gap - 0.6, -ry - 2.0, -ry + 2.0, z - 2.0, z + 1.0);
        rails.push(ring);
    }
    let mut caps = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for x in [rx, if rx * 5.0 / 6.0 > gap { rx * 5.0 / 6.0 } else { rx }] {
                list.push(sphere(if !cfg.fdm { 0.8 } else { 1.0 }, 16).translate(sx * x, -ry, ZV + 6.3));
            }
        }
        list
    };
    // #573: balusters under the lower rail, and heavier corner posts with onion-shaped metal caps
    let [bb, bpit] = cfg.choose([0.55, 1.3], [1.0, 2.0]);
    let zb_top = ZV + 3.4 - cfg.fdm_min(0.7, 1.0) + 0.05;
    for x in arange(-rx + bpit, rx - bpit / 2.0, bpit) {
        if x.abs() >= gap {
            posts.push(bx(x - bb / 2.0, x + bb / 2.0, -ry - bb / 2.0, -ry + bb / 2.0, ZV - 0.1, zb_top));
        }
        posts.push(bx(x - bb / 2.0, x + bb / 2.0, ry - bb / 2.0, ry + bb / 2.0, ZV - 0.1, zb_top));
    }
    for y in arange(-ry + bpit, ry - bpit / 2.0, bpit) {
        for sx in [-1.0, 1.0] {
            posts.push(bx(sx * rx - bb / 2.0, sx * rx + bb / 2.0, y - bb / 2.0, y + bb / 2.0, ZV - 0.1, zb_top));
        }
    }
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (cx, cy) = (sx * rx, sy * ry);
            posts.push(bx(cx - 0.9, cx + 0.9, cy - 0.9, cy + 0.9, ZV - 0.1, ZV + 6.6));
            caps.extend([
                cyl(cx, cy, ZV + 6.55, 0.6, 0.4, 12),
                sphere(0.95, 16).scale(1.0, 1.0, 0.9).translate(cx, cy, ZV + 7.6),
                cone(cx, cy, ZV + 8.3, 0.6, cfg.pick(0.1, 0.35), 1.0, 12),
            ]);
        }
    }
    let ver = union(&[vec![deck, vstep], posts, rails, caps].concat()).translate(0.0, CY, 0.0);
    // hall shell
    let mut body = shell(w, d_, HW, T, FLOOR, 0.0);
    let bays = vec![[-13.0, 10.0], [0.0, 12.0], [13.0, 10.0]];
    let door_cuts = bays
        .iter()
        .copied()
        .map(|[u_, bw]| bx(u_ - bw / 2.0, u_ + bw / 2.0, -0.1, T + 0.1, FLOOR, FLOOR + 27.0))
        .collect::<Vec<_>>();
    let wins = vec![
        ("front", Vec::new()),
        ("back", vec![[-12.0, 9.0], [12.0, 9.0]]),
        ("left", vec![[-6.0, 8.0], [6.0, 8.0]]),
        ("right", vec![[-6.0, 8.0], [6.0, 8.0]]),
    ];
    let mut adds: Vec<Manifold> = Vec::new();
    for face in ["front", "right", "back", "left"] {
        let l = if matches!(face, "front" | "back") { w } else { d_ };
        let mut cuts = face_ops(&wins, face)
            .iter()
            .copied()
            .map(|[u_, ww]| bx(u_ - ww / 2.0, u_ + ww / 2.0, -0.1, T + 0.1, 14.0, 24.0))
            .collect::<Vec<_>>();
        if face == "front" {
            cuts.extend(door_cuts.iter().cloned());
        }
        for c in &cuts {
            body = &body - &on_face(c, face, w, d_);
        }
        adds.push(on_face(&plaster_timber_texture(cfg, l, FLOOR, HW - 6.8, &cuts, l / 4.0 + 0.1, 0.6, true, 0.5), face, w, d_));
        // head tie beam
        let mut tie = bx(-l / 2.0, l / 2.0, -0.7, 0.05, HW - 6.6 - cfg.fdm_min(0.8, 1.2), HW - 6.6);
        // #573: stop the tie beam at the door bays. Added after the door cuts, it spanned all three
        // open bays as a free 0.75 x 1.2 mm bar: the FDM audit's fragile cluster
        if face == "front" {
            tie = diff(
                &tie,
                &bays
                    .iter()
                    .copied()
                    .map(|[u_, bw]| bx(u_ - bw / 2.0 - 1.0, u_ + bw / 2.0 + 1.0, -2.0, 2.0, 0.0, 100.0))
                    .collect::<Vec<_>>(),
            );
        }
        adds.push(on_face(&tie, face, w, d_));
        adds.push(on_face(&brackets(cfg, l, HW), face, w, d_));
        for [u_, ww] in face_ops(&wins, face).iter().copied() {
            let fr = &bx(u_ - ww / 2.0 - 1.0, u_ + ww / 2.0 + 1.0, -cfg.fdm_min(0.8, 1.2), 0.05, 13.0, 25.0)
                - &bx(u_ - ww / 2.0, u_ + ww / 2.0, -2.0, 1.0, 14.0, 24.0);
            adds.extend([on_face(&lattice_screen(cfg, u_, 14.0, ww, 10.0, T), face, w, d_), on_face(&fr, face, w, d_)]);
        }
    }
    let mut front: Vec<Manifold> = Vec::new();
    for [u_, bw] in bays.iter().copied() {
        front.push(bx(u_ - bw / 2.0 - 1.0, u_ + bw / 2.0 + 1.0, -0.9, T, FLOOR + 27.0, FLOOR + 29.0));
    }
    // lattice doors slid aside behind the posts between the bays (outer bays slide outward)
    front.push(shoji_panel(cfg, -21.8, -16.8, FLOOR + 0.2, FLOOR + 26.8, 0.0));
    front.push(shoji_panel(cfg, 16.8, 21.8, FLOOR + 0.2, FLOOR + 26.8, 0.0));
    adds.push(on_face(&union(&front), "front", w, d_));
    let body = union(&[vec![body], adds].concat());
    let body = diff(&body, &[floorboards(w, d_, FLOOR, T, 2.6)]);
    let body = union(&[body, interior(cfg)]);
    let hall = body.translate(0.0, CY, ZP);
    union(&[vec![plate, platform, coping, hall, ver], texs, steps, cheeks, lanterns].concat())
}

/// 45-degree hip-shaped cavity under the clerestory core, on the lip plane (at most `cap` half sizes).
fn cavity(w: f64, d: f64, z_wall: f64, cap: [f64; 2]) -> (Manifold, f64) {
    let (hx, hy) = (w / 2.0 - T - CLEAR - 1.6, d / 2.0 - T - CLEAR - 1.6);
    let (hx, hy) = (hx.min(cap[0]), hy.min(cap[1]));
    let z0 = z_wall - LIP - 0.01;
    let top = bx(-(hx - hy) - 0.01, hx - hy + 0.01, -0.01, 0.01, z0 + hy, z0 + hy + 0.01);
    (hull(&[bx(-hx, hx, -hy, hy, z0, z0 + 0.01), top]), z0 + hy)
}

fn gable_grooves(cfg: &Cfg, roof: &Manifold, info: &HipInfo) -> Manifold {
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

fn roof(cfg: &Cfg) -> Manifold {
    let zw = ZP + HW;
    let (lower, info) = hip_roof(cfg, W, D, zw, "tile", None, OE1, 0.7, 1.4, 1.2, 2.2, None, T, LIP, Some(0.0), DRESS);
    let (h, a, b) = (|x: f64| info.h(x), info.a, info.b);
    let (ax, ay) = (UW / 2.0, UD / 2.0);
    let z_f = h(a - ax).max(h(b - ay)) + 0.6;
    let (cav, ridge) = cavity(W, D, zw, [ax - 1.5, ay - 1.5]);
    let z_f = z_f.max(ridge + 2.4);
    let core = &bx(-ax, ax, -ay, ay, zw - LIP, z_f) - &cav;
    let band = bx(-ax, ax, -ay, ay, z_f - 0.1, z_f + UH);
    let mut texs: Vec<Manifold> = Vec::new();
    for face in ["front", "right", "back", "left"] {
        let l = if matches!(face, "front" | "back") { UW } else { UD };
        let cuts = linspace(-l / 2.0 + 4.0, l / 2.0 - 4.0, (l / 6.0).floor() as i64 as usize)
            .map(|u_| bx(u_ - 2.2, u_ + 2.2, -0.1, 0.4, 1.6, UH - 1.6))
            .collect::<Vec<_>>();
        let t = plaster_timber_texture(cfg, l, 0.0, UH, &[], l / 4.0 + 0.1, 0.6, true, 0.5);
        let mut vents = linspace(-l / 2.0 + 4.0, l / 2.0 - 4.0, (l / 6.0).floor() as i64 as usize)
            .map(|u_| &bx(u_ - 2.2, u_ + 2.2, -0.9, 0.05, 1.6, UH - 1.6) - &bx(u_ - 1.6, u_ + 1.6, -1.0, -0.3, 2.2, UH - 2.2))
            .collect::<Vec<_>>();
        // #573: vertical lattice bars in each vent
        let [bw, bp] = cfg.choose([0.5, 1.0], [1.0, 1.6]);
        for u_ in linspace(-l / 2.0 + 4.0, l / 2.0 - 4.0, (l / 6.0).floor() as i64 as usize) {
            for x in arange(u_ - 1.6 + bp / 2.0, u_ + 1.6, bp) {
                vents.push(bx(x - bw / 2.0, x + bw / 2.0, -0.8, -0.25, 2.15, UH - 2.15));
            }
        }
        texs.push(on_face(&diff(&t, &cuts), face, UW, UD).translate(0.0, 0.0, z_f));
        for v_ in &vents {
            texs.push(on_face(v_, face, UW, UD).translate(0.0, 0.0, z_f));
        }
        texs.push(on_face(&brackets(cfg, l, UH + 0.0), face, UW, UD).translate(0.0, 0.0, z_f));
    }
    let (upper, info2) =
        hip_roof(cfg, UW, UD, z_f + UH, "tile", Some(6.0), OE2, 0.5, 1.5, 1.6, 1.8, None, T, LIP, Some(2.2), DRESS);
    let upper = gable_grooves(cfg, &upper, &info2);
    let roof = union(&[vec![lower, core, band, upper], texs].concat());
    roof.translate(0.0, CY, 0.0)
}
