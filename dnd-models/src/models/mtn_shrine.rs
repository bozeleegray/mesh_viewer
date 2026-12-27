//! Mountain Stone Town (#167): Mountain Shrine (#176), key `mtn_shrine`.
//!
//! A carved stone shrine on a 2x2 footprint. The cella stands at the back of the square with its
//! gable to the front; a paved forecourt in front holds two braziers on carved plinths either side of
//! the door. Two prints: `walls` (forecourt, cella walls, interior) and `roof` (45-degree stone-slab
//! roof with dry-stone gables, ridge stones and a carved sun disc in the front gable).
//!
//! Builders return {piece_name: Manifold} in assembled position (vkit conventions: mm, Z up, front -Y).
use crate::geom::V3;
use crate::kits::mountain::{band_cut, drystone_texture, post_carving, ridge_stones, statue, stone};
use crate::kits::village::{
    arange, at, bounds, bx, cone, cyl, cyl_x, cyl_y, diff, face_ops, hull, minmax, on_face, prism, sphere, union, Opening, FLOOR,
    G, T,
};
use crate::kits::village_walls::{floor_flags, gable_roof, opening_cut, shell};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// cella outer width (X), depth (Y), wall height
const W: f64 = 36.0;
/// cella outer width (X), depth (Y), wall height
const DP: f64 = 30.0;
/// cella outer width (X), depth (Y), wall height
const HW: f64 = 39.0;
const DOOR: Opening = Opening { kind: "door", u: 0.0, z0: 2.0, w: 13.0, h: 30.5, shutters: true, leaf: "", carve: false };
/// cella center: back of the square, forecourt in front
const YC: f64 = 6.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 176;
    let mut rng = Rng::new(seed as u64);
    let body = cella_walls(cfg, &mut rng, seed + 11).translate(0.0, YC, 0.0);
    let body = &body - &floor_flags(W, DP, FLOOR, &mut rng, T, 5.0).translate(0.0, YC, 0.0);
    let inner = interior(cfg);
    let court = forecourt(&mut Rng::new((seed + 4) as u64));
    let yb = -G + 0.4 + 7.0;
    let braz = [-1, 1]
        .into_iter()
        .map(|s| brazier(cfg, s as f64 * 16.2, yb + 1.0, &mut Rng::new((seed + 40 + s) as u64)))
        .collect::<Vec<_>>();
    let walls = union(&[vec![body, inner, court], braz].concat());
    Ok(Built { pieces: vec![("walls", walls), ("roof", roof(cfg, &mut Rng::new((seed + 1) as u64), seed))], info: Vec::new() })
}

/// Face-local door posts and lintel (proud of the face). Returns (parts, cutters_into_wall=[]).
fn carved_door_frame(cfg: &Cfg, o: &Opening, y_out: f64) -> Manifold {
    let (u_, w, z0, h) = (o.u, o.w, o.z0, o.h);
    // post width, proud
    let (pw, pp) = (3.6, 1.0);
    let zt = z0 + h;
    let mut parts: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let [xa, xb] = minmax(u_ + s * w / 2.0, u_ + s * (w / 2.0 + pw));
        let post = bx(xa, xb, y_out - pp, 0.3, 0.0, zt);
        // plinth block
        let base = bx(xa - 0.5, xb + 0.5, y_out - pp - 0.5, 0.3, 0.0, FLOOR + 2.0);
        // 45-degree capital
        let cap = hull(&[
            bx(xa, xb, y_out - pp, 0.3, zt - 1.6, zt - 1.59),
            bx(xa - 0.5, xb + 0.5, y_out - pp - 0.5, 0.3, zt - 0.6, zt),
        ]);
        let post = diff(&post, &post_carving(cfg, xa, xb, FLOOR + 2.0, zt - 1.6, y_out - pp));
        parts.extend([post, base, cap]);
    }
    // lintel: one big proud stone with a chevron band and a central carved roundel
    let (lx0, lx1) = (u_ - w / 2.0 - pw - 1.6, u_ + w / 2.0 + pw + 1.6);
    let lp = 1.5;
    let lint = stone(lx0, lx1, zt, zt + 4.0, lp, 0.3);
    let lint = diff(
        &lint,
        &[
            band_cut(cfg, lx0 + 0.6, u_ - 2.8, zt + 0.4, zt + 3.6, -lp, cfg.pick(3.0, 4.0)),
            band_cut(cfg, u_ + 2.8, lx1 - 0.6, zt + 0.4, zt + 3.6, -lp, cfg.pick(3.0, 4.0)),
        ],
    );
    let ring = &cyl_y(u_, zt + 2.0, 1.85, -lp - 0.45, -lp + 0.2, cfg.seg(40))
        - &cyl_y(u_, zt + 2.0, 1.85 - cfg.fdm_min(0.6, 1.0), -lp - 1.0, 0.0, cfg.seg(40));
    let boss = cyl_y(u_, zt + 2.0, cfg.pick(0.6, 0.7), -lp - 0.45, -lp + 0.2, 20);
    // stepped threshold
    let step = stone(u_ - w / 2.0 - pw, u_ + w / 2.0 + pw, 0.0, FLOOR, 2.4, T);
    parts.extend([lint, ring, boss, step]);
    union(&parts)
}

/// Cut keep-out zones from a stone texture and drop the slivers left behind: a stone survives
/// only if its two larger dimensions are still at least min_w, so no thin edge is left beside an
/// opening, a carved band or a roof line.
fn clip_texture(tex: &Manifold, keepouts: &[Manifold], min_w: f64) -> Manifold {
    let rest = if !keepouts.is_empty() { diff(tex, keepouts) } else { tex.clone() };
    let mut keep: Vec<Manifold> = Vec::new();
    for c in rest.decompose() {
        let b = bounds(&c);
        let (a, bb, cc) = (b[3] - b[0], b[4] - b[1], b[5] - b[2]);
        let middle = a.min(bb).max(a.max(bb).min(cc));
        if middle >= min_w && c.volume() > 0.3 {
            keep.push(c);
        }
    }
    union(&keep)
}

/// Dry-stone cella: thick rubble walls with quoins, the carved door, two side slit windows and a
/// carved chevron course across the front.
fn cella_walls(cfg: &Cfg, rng: &mut Rng, qseed: i64) -> Manifold {
    let s = shell(W, DP, HW, T, FLOOR, 0.0);
    let faces = vec![
        ("front", vec![DOOR.clone()]),
        ("left", vec![Opening { kind: "slit", u: 3.0, z0: 17.0, w: 1.8, h: 11.0, ..Opening::default() }]),
        ("right", vec![Opening { kind: "slit", u: -3.0, z0: 17.0, w: 1.8, h: 11.0, ..Opening::default() }]),
    ];
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    for (i, face) in ["front", "right", "back", "left"].into_iter().enumerate() {
        let ops = face_ops(&faces, face);
        let l = if matches!(face, "front" | "back") { W } else { DP };
        let tex =
            drystone_texture(l, 0.0, HW, rng, (i % 2) as i64, true, qseed, 9.0, 5.5, 0.5, [0.3, 0.8], [2.2, 4.4], [3.5, 9.0]);
        let mut grow: Vec<Manifold> = Vec::new();
        for o in ops {
            if face == "front" {
                grow.push(bx(o.u - o.w / 2.0 - 5.4, o.u + o.w / 2.0 + 5.4, -3.0, 1.0, 0.0, o.z0 + o.h + 4.6));
            } else {
                grow.push(bx(o.u - 3.4, o.u + 3.4, -3.0, 1.0, o.z0 - 2.0, o.z0 + o.h + 2.0));
                adds.push(on_face(&stone(o.u - 3.2, o.u + 3.2, o.z0 - 1.9, o.z0 - 0.1, 0.9, 0.3), face, W, DP));
                adds.push(on_face(&stone(o.u - 3.2, o.u + 3.2, o.z0 + o.h + 0.1, o.z0 + o.h + 1.9, 0.9, 0.3), face, W, DP));
                for sx in [-1.0, 1.0] {
                    let [xa, xb] = minmax(o.u + sx * o.w / 2.0, o.u + sx * 3.2);
                    adds.push(on_face(&stone(xa, xb, o.z0, o.z0 + o.h, 0.7, 0.3), face, W, DP));
                }
            }
        }
        // keep the top course clear of the roof's eave soffit (side walls, and the quoins that wrap
        // round onto the sides at the gable-end corners), so the roof seats flat
        if matches!(face, "left" | "right") {
            grow.push(bx(-l, l, -3.0, 1.0, HW - 1.6, HW + 1.0));
        } else {
            for sx in [-1.0, 1.0] {
                grow.push(bx(sx * l / 2.0 - 10.5, sx * l / 2.0 + 10.5, -3.0, 1.0, HW - 1.6, HW + 1.0));
            }
        }
        // dressed band course near the wall head, carved with chevrons, either side of the lintel
        if face == "front" {
            let (zb0, zb1) = (HW - 5.6, HW - 1.4);
            for [xa, xb] in [[-W / 2.0 + 0.2, -DOOR.w / 2.0 - 5.6], [DOOR.w / 2.0 + 5.6, W / 2.0 - 0.2]] {
                let band = bx(xa, xb, -0.9, 0.3, zb0, zb1);
                let band = diff(&band, &[band_cut(cfg, xa, xb, zb0, zb1, -0.9, cfg.pick(3.2, 4.2))]);
                adds.push(on_face(&band, face, W, DP));
            }
            grow.push(bx(-W / 2.0 - 3.0, W / 2.0 + 3.0, -3.0, 1.0, zb0 - 0.3, zb1 + 0.3));
            adds.push(on_face(&carved_door_frame(cfg, &DOOR, 0.0), face, W, DP));
        }
        adds.push(on_face(&clip_texture(&tex, &grow, 1.6), face, W, DP));
        for o in ops {
            cuts.push(on_face(&opening_cut(cfg, o, T), face, W, DP));
        }
    }
    diff(&union(&[vec![s], adds].concat()), &cuts)
}

/// Niche block on the inside of the back wall with an arched statue niche, a carved altar in
/// front with an offering bowl and two candles, and a stone bench along each side wall.
fn interior(cfg: &Cfg) -> Manifold {
    // inner face of the back wall
    let yi = YC + DP / 2.0 - T;
    // niche block depth
    let nb = 5.4;
    // clear of the roof's locating lip
    let ztop = HW - 3.6;
    let blk = bx(-9.5, 9.5, yi - nb, yi + 0.1, FLOOR - 0.3, ztop);
    let (nw, nz0, nh) = (9.4, FLOOR + 7.0, 20.0);
    let niche = &bx(-nw / 2.0, nw / 2.0, yi - nb - 1.0, yi - 1.6, nz0, nz0 + nh - nw / 2.0)
        + &cyl_y(0.0, nz0 + nh - nw / 2.0, nw / 2.0, yi - nb - 1.0, yi - 1.6, cfg.seg(64));
    let blk = diff(&blk, &[niche]);
    // niche surround: an arch of dressed voussoirs proud of the block face
    let yf = yi - nb;
    let zs = nz0 + nh - nw / 2.0;
    let arch = &(&cyl_y(0.0, zs, nw / 2.0 + 1.8, yf - 0.7, yf + 0.2, cfg.seg(48))
        - &cyl_y(0.0, zs, nw / 2.0, yf - 1.0, yf + 1.0, cfg.seg(48)))
        - &bx(-20.0, 20.0, yf - 1.0, yf + 1.0, zs - 20.0, zs);
    let joints = [-60.0, -30.0, 0.0, 30.0, 60.0]
        .into_iter()
        .map(|a| bx(-0.2, 0.2, yf - 1.0, yf + 0.25, -nw / 2.0 - 2.0, nw / 2.0 + 2.0).rotate(0.0, a, 0.0).translate(0.0, 0.0, zs))
        .collect::<Vec<_>>();
    let joints = joints.iter().map(|j| j - &cyl_y(0.0, zs, nw / 2.0 + 0.01, yf - 2.0, yf + 2.0, cfg.seg(48))).collect::<Vec<_>>();
    let arch = diff(&arch, &joints);
    let jambs = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            bx((s * nw / 2.0).min(s * (nw / 2.0 + 1.8)), (s * nw / 2.0).max(s * (nw / 2.0 + 1.8)), yf - 0.7, yf + 0.2, nz0, zs)
        })
        .collect::<Vec<_>>();
    let sill = hull(&[
        bx(-nw / 2.0 - 1.8, nw / 2.0 + 1.8, yf - 0.2, yf + 0.2, nz0 - 1.4, nz0 - 1.39),
        bx(-nw / 2.0 - 1.8, nw / 2.0 + 1.8, yf - 1.4, yf + 0.2, nz0 - 0.01, nz0),
    ]);
    let band = diff(
        &bx(-9.5, 9.5, yf - 0.8, yf + 0.2, ztop - 4.4, ztop - 0.4),
        &[band_cut(cfg, -9.5, 9.5, ztop - 4.4, ztop - 0.4, yf - 0.8, cfg.pick(3.2, 4.2))],
    );
    let fig = statue(cfg, 0.0, yi - 1.6, nz0);
    // altar: a block with a projecting top slab and a carved front
    let (ay0, ay1) = (yf - 7.0, yf - 0.6);
    let mut altar = bx(-6.0, 6.0, ay0, ay1, FLOOR - 0.3, FLOOR + 7.0);
    // sunk panel instead of the chevron band
    if cfg.fdm {
        altar = diff(&altar, &[bx(-4.6, 4.6, ay0 - 1.0, ay0 + 0.5, FLOOR + 1.6, FLOOR + 5.4)]);
    } else {
        altar = diff(&altar, &[band_cut(cfg, -6.0, 6.0, FLOOR + 1.6, FLOOR + 5.6, ay0, 3.0)]);
    }
    let atop =
        hull(&[bx(-6.0, 6.0, ay0, ay1, FLOOR + 6.2, FLOOR + 6.21), bx(-7.0, 7.0, ay0 - 1.0, ay1, FLOOR + 7.2, FLOOR + 8.4)]);
    let zt = FLOOR + 8.4;
    let bowl = cone(0.0, (ay0 + ay1) / 2.0 - 0.5, zt - 0.05, 1.7, 2.6, 1.8, 32);
    let bowl = diff(&bowl, &[cyl(0.0, (ay0 + ay1) / 2.0 - 0.5, zt + cfg.pick(0.7, 1.1), 2.6 - cfg.fdm_min(0.8, 1.3), 2.0, 32)]);
    let rc = cfg.r_feature(0.65);
    let mut candles: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let (cx, cy) = (s * 4.4, (ay0 + ay1) / 2.0);
        candles.extend([
            cyl(cx, cy, zt - 0.05, 1.2, 0.6, 24),
            cyl(cx, cy, zt, rc + 0.2, 3.0, 24),
            hull(&[
                sphere(rc, 16).translate(cx, cy, zt + 3.3),
                sphere((cfg.min_feature() / 2.0).max(0.3), 12).translate(cx, cy, zt + 4.6),
            ]),
        ]);
    }
    // benches along the side walls
    let mut benches: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let xw = s * (W / 2.0 - T);
        let [xa, xb] = minmax(xw, xw - s * 3.6);
        let bz = FLOOR + 5.0;
        benches.push(bx(xa, xb, YC - 8.0, YC + 6.0, bz - 1.2, bz));
        for y in [YC - 6.5, YC + 4.5] {
            benches.push(bx(xa, xb, y - 0.9, y + 0.9, FLOOR - 0.3, bz - 1.1));
        }
    }
    union(&[vec![blk, arch, sill, band, fig, altar, atop, bowl], jambs, candles, benches].concat())
}

/// Paved forecourt in front of the cella: a flagstone slab level with the cella floor, edged
/// with kerb stones, with a worn step down at the front edge.
fn forecourt(rng: &mut Rng) -> Manifold {
    let (y0, y1) = (-G + 0.4, YC - DP / 2.0 + 0.01);
    let (x0, x1) = (-G + 0.4, G - 0.4);
    let slab = bx(x0, x1, y0, y1, 0.0, FLOOR);
    let mut g: Vec<Manifold> = Vec::new();
    for y in arange(y1 - 4.6, y0 + 2.0, -4.6) {
        g.push(bx(x0 - 1.0, x1 + 1.0, y - 0.2, y + 0.2, FLOOR - 0.3, FLOOR + 0.1));
    }
    let ys = [arange(y1, y0, -4.6), vec![y0]].concat();
    for (ya, yb) in ys[1..].iter().copied().zip(ys[..ys.len() - 1].iter().copied()) {
        let mut x = x0 + rng.uniform(2.0, 5.0);
        while x < x1 - 2.0 {
            g.push(bx(x - 0.2, x + 0.2, ya, yb, FLOOR - 0.3, FLOOR + 0.1));
            x += rng.uniform(4.0, 7.0);
        }
    }
    let slab = diff(&slab, &g);
    // front step: chamfered top edge
    let step = hull(&[bx(-10.0, 10.0, y0 - 0.0, y0 + 0.01, 0.0, FLOOR - 0.6), bx(-10.0, 10.0, y0 + 0.6, y0 + 0.61, 0.0, FLOOR)]);
    &slab + &step
}

/// Brazier on a carved plinth: stepped base, shaft carved with a chevron band on its front and a
/// lozenge on each side, a cap on 45-degree undersides; a footed iron bowl with a rolled rim,
/// heaped coals and four flame tongues.
fn brazier(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let seg = cfg.seg(48);
    let pw = 6.0;
    let base = hull(&[
        bx(x - 4.2, x + 4.2, y - 4.2, y + 4.2, FLOOR - 0.3, FLOOR + 1.0),
        bx(x - 3.6, x + 3.6, y - 3.6, y + 3.6, FLOOR + 1.6, FLOOR + 1.61),
    ]);
    let shaft = bx(x - pw / 2.0, x + pw / 2.0, y - pw / 2.0, y + pw / 2.0, FLOOR + 1.0, FLOOR + 10.0);
    let band = band_cut(cfg, x - pw / 2.0 + 0.6, x + pw / 2.0 - 0.6, FLOOR + 3.0, FLOOR + 8.0, y - pw / 2.0, cfg.pick(2.6, 3.6));
    let mut sides: Vec<Manifold> = Vec::new();
    // lozenge sunk into each side face
    for s in [-1.0, 1.0] {
        let xf = x + s * pw / 2.0;
        let loz = Manifold::cube(1.6, 1.6, 1.6, true).rotate(0.0, 45.0, 0.0).scale(1.0, 1.0, 1.6);
        sides.push(loz.translate(xf, y, FLOOR + 5.5));
    }
    let shaft = diff(&shaft, &[vec![band], sides].concat());
    let cap = hull(&[
        bx(x - pw / 2.0, x + pw / 2.0, y - pw / 2.0, y + pw / 2.0, FLOOR + 9.0, FLOOR + 9.01),
        bx(x - 4.0, x + 4.0, y - 4.0, y + 4.0, FLOOR + 10.0, FLOOR + 11.2),
    ]);
    let z = FLOOR + 11.2;
    let foot = &cone(x, y, z - 0.05, 2.2, 1.4, 0.8, seg) + &cyl(x, y, z + 0.7, 1.0, 1.4, seg);
    let zb = z + 2.0;
    let rim_t = cfg.fdm_min(0.9, 1.2);
    let bowl = cone(x, y, zb, 1.4, 3.5, 3.0, seg);
    let bowl = diff(&bowl, &[cone(x, y, zb + 1.0, 1.0, 3.5 - rim_t, 3.0, seg)]);
    let rh = cfg.fdm_min(0.8, 1.2);
    let rim = &cyl(x, y, zb + 3.4 - rh, 3.6, rh, seg) - &cyl(x, y, zb + 2.0, 3.5 - rim_t, 2.0, seg);
    let coals = (0..7)
        .map(|_| {
            sphere(rng.uniform(0.8, 1.1), 20).translate(
                x + rng.uniform(-1.4, 1.4),
                y + rng.uniform(-1.4, 1.4),
                zb + 2.4 + rng.uniform(0.0, 0.4),
            )
        })
        .collect::<Vec<_>>();
    // coal bed fills the bowl
    let fill = cone(x, y, zb + 0.9, 1.5, 3.5 - rim_t + 0.05, 1.8, seg);
    let rt = (cfg.min_feature() / 2.0 + 0.05).max(0.35);
    let mut flames: Vec<Manifold> = Vec::new();
    for k in 0..4 {
        let a = k as f64 * PI / 2.0 + rng.uniform(-0.4, 0.4);
        let r0 = 1.2;
        let (bx_, by) = (x + r0 * a.cos(), y + r0 * a.sin());
        let h = rng.uniform(3.2, 4.6);
        let lean = rng.uniform(0.3, 0.8);
        let tip = [bx_ + lean * (a + 1.2).cos(), by + lean * (a + 1.2).sin(), zb + 3.0 + h];
        let mid = [bx_ + 0.4 * lean * (a - 0.6).cos(), by + 0.4 * lean * (a - 0.6).sin(), zb + 3.0 + h * 0.5];
        flames.push(hull(&[sphere(1.05, 20).translate(bx_, by, zb + 3.0), at(&sphere(0.7, 16), V3(mid))]));
        flames.push(hull(&[at(&sphere(0.7, 16), V3(mid)), at(&sphere(rt, 12), V3(tip))]));
    }
    let core = hull(&[sphere(1.3, 24).translate(x, y, zb + 3.0), sphere(rt + 0.1, 12).translate(x, y, zb + 9.0)]);
    union(&[vec![base, shaft, cap, foot, bowl, rim, fill, core], coals, flames].concat())
}

/// 45-degree stone-slab roof with the gable to the front. Built with the ridge along X (vkit
/// convention) for a d x w shell, then turned so the ridge runs front to back.
fn roof(cfg: &Cfg, rng: &mut Rng, seed: i64) -> Manifold {
    // local: length along the ridge, span
    let (wl, dl) = (DP, W);
    let (r, info) = gable_roof(cfg, wl, dl, HW, rng, 45.0, "slab", 2.4, 2.2, T, "none", None, None, 3.0, None);
    let (r_und, r_top) = (info.ridge_under, info.ridge_top);
    let tri = vec![[-dl / 2.0, HW], [dl / 2.0, HW], [0.0, r_und + 0.2]];
    // sun disc center on the front gable
    let zd = HW + 8.0;
    let disc_keep = bx(-wl / 2.0 - 3.0, -wl / 2.0 + 1.0, -6.2, 6.2, zd - 6.2, zd + 6.2);
    let mut gst: Vec<Manifold> = Vec::new();
    for s in [-1, 1] {
        let xo = s as f64 * wl / 2.0;
        let st = drystone_texture(
            dl,
            HW,
            r_und,
            &mut Rng::new((seed + 20 + s) as u64),
            0,
            false,
            0,
            9.0,
            5.5,
            0.5,
            [0.3, 0.7],
            [2.2, 4.4],
            [3.5, 9.0],
        );
        let st = st.rotate(0.0, 0.0, if s < 0 { -90.0 } else { 90.0 }).translate(xo, 0.0, 0.0);
        let outside = &bx(xo - 3.0, xo + 3.0, -dl, dl, HW - 5.0, r_und + 10.0) - &prism(&tri, xo - 3.0, xo + 3.0);
        gst.push(clip_texture(&st, &[vec![outside], if s < 0 { vec![disc_keep.clone()] } else { Vec::new() }].concat(), 1.6));
    }
    // carved sun disc on the front (-X local) gable: raised roundel, ring groove, boss and twelve rays
    let xf = -wl / 2.0;
    let seg = cfg.seg(64);
    let rd = 5.6;
    let disc = cyl_x(0.0, zd, rd, xf - 1.2, xf + 0.3, seg);
    let mut cut = vec![
        &cyl_x(0.0, zd, rd - 1.2, xf - 2.0, xf - 0.8, seg) - &cyl_x(0.0, zd, rd - 1.2 - cfg.pick(0.4, 0.55), xf - 3.0, xf, seg),
    ];
    let nr = cfg.choose(10, 8);
    for k in 0..nr {
        let ray = bx(xf - 2.0, xf - 0.8, -cfg.pick(0.2, 0.28), cfg.pick(0.2, 0.28), 2.4, rd - 2.6).rotate(
            360.0 / nr as f64 * k as f64,
            0.0,
            0.0,
        );
        cut.push(ray.translate(0.0, 0.0, zd));
    }
    let disc = diff(&disc, &cut);
    let boss = hull(&[cyl_x(0.0, zd, 1.4, xf - 1.2, xf - 1.19, 32), cyl_x(0.0, zd, 0.8, xf - 1.9, xf - 1.89, 32)]);
    // a small finial stone over the front gable apex
    let ridge = ridge_stones(cfg, -wl / 2.0 - 2.2, wl / 2.0 + 2.2, r_top + 0.6, 5.6, 0.35, false, 0);
    let fin_x = -wl / 2.0 - 0.6;
    let finial = hull(&[
        bx(fin_x - 1.6, fin_x + 1.6, -1.6, 1.6, r_top + 2.0, r_top + 2.6),
        bx(fin_x - 0.9, fin_x + 0.9, -0.9, 0.9, r_top + 5.2, r_top + 5.3),
    ]);
    let finial = &finial
        + &hull(&[
            bx(fin_x - 0.9, fin_x + 0.9, -0.9, 0.9, r_top + 5.2, r_top + 5.3),
            sphere((cfg.min_feature() / 2.0 + 0.1).max(0.5), 16).translate(fin_x, 0.0, r_top + 7.2),
        ]);
    let out = union(&[vec![r, ridge, disc, boss, finial], gst].concat());
    out.rotate(0.0, 0.0, 90.0).translate(0.0, YC, 0.0)
}
