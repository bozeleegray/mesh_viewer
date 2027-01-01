//! Japan-Inspired Village (#230): Inn (#239, `jp_inn`, 3x2).
//!
//! A two-story timber-and-plaster travellers' inn on a stone footing over a packed-earth plate, under a
//! removable round-tile hip-and-gable roof with lifted corners (curved roof kit, village_hip::hip_roof,
//! #136). Ground story: a curtained entrance (three-panel split curtain, `jp_shop._curtain`) under a
//! heavy lintel, two paper lanterns hanging from bracket arms either side of it, a standing box lantern
//! on legs and a stepping stone in the street, lattice windows. Inside: an earth-floor entry with a shoe
//! stone, a raised plank floor with an edge beam, a reception counter with a ledger and a bell, a chest
//! staircase up the back wall, a low table with cushions and a floor lamp. Upper story (removable, lip):
//! the front opens across lattice screens slid aside onto a cantilevered balcony with a railing (posts,
//! three rails, capped end posts; 45-degree underside), lattice windows on the other faces, tatami floor
//! divided into two guest rooms by a partition, bedding rolls, low tables and a lamp. Detail pass (#566):
//! the counter, a shelf and the lamp moved to the back wall where the open view shows them; a nine-step
//! staircase rising to a railed hatch in the upper floor; balusters and 45-degree brackets on the balcony;
//! raised abstract marks on the lanterns and a vertical sign board beside the entrance; a pent roof on
//! brackets along the back over stacked firewood; a street bench with a bundle, a travel chest and a straw
//! hat. Three pieces:
//! walls, upper and roof. Original design; not a copy of a specific building.
use crate::geom::{linspace, v};
use crate::kits::japan::{curtain, pits};
use crate::kits::village::{
    arange, bounds, bx, cone, cyl, cyl_x, cyl_y, cylinder, diff, face_ops, hull, make_room, minmax, on_face, prism, rod, sign,
    sphere, union, DRESS, FLOOR, T,
};
use crate::kits::village_hip::{gable_outline, hip_roof};
use crate::kits::village_masonry::{lattice_screen, plaster_timber_texture, shoji_panel};
use crate::kits::village_walls::{floorboards, lip_frame, shell};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// ground and upper story wall heights
const H1: f64 = 38.0;
/// story footprint
const W: f64 = 54.0;
/// story footprint
const D: f64 = 30.0;
const HX: f64 = 37.8;
const HY: f64 = 25.1;
/// house center (street to the front, -Y)
const CX: f64 = 0.0;
/// house center (street to the front, -Y)
const CY: f64 = 4.0;
/// entrance: face-local center, width
const DU: f64 = -9.0;
/// entrance: face-local center, width
const DW: f64 = 12.0;
/// raised floor inside
const Z_R: f64 = 5.0;
/// ground and upper story wall heights
const H2: f64 = 19.0;
/// balcony depth
const BAL: f64 = 4.0;
const OE: f64 = 5.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(239);
    let z1 = za(cfg) + 2.0 - FLOOR + H1;
    let mut pieces = vec![
        ("walls", walls(cfg, &mut rng)),
        ("upper", upper(cfg).translate(CX, CY, z1)),
        ("roof", roof(cfg).translate(CX, CY, z1)),
    ];
    make_room(&mut pieces, "walls", "upper", 60.0, 80.0);
    make_room(&mut pieces, "upper", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn za(cfg: &Cfg) -> f64 {
    cfg.pick(1.2, 1.8)
}

/// Face-local raised abstract brush marks (not real characters) in a column of n cells on a
/// surface at depth y_face facing -y: each cell a short vertical stroke and two offset bars. The
/// strokes reach 1 mm into the surface behind them.
fn glyphs(cfg: &Cfg, u0: f64, u1: f64, z0: f64, z1: f64, y_face: f64, n: i64) -> Manifold {
    let sw = cfg.fdm_min(0.45, 1.0);
    let rel = cfg.pick(0.3, 0.5);
    let hc = (z1 - z0) / n as f64;
    let uc = (u0 + u1) / 2.0;
    let wu = u1 - u0;
    let mut out: Vec<Manifold> = Vec::new();
    for i in 0..n {
        let zc = z1 - (i as f64 + 0.5) * hc;
        let du = 0.12 * wu * (-1.0_f64).powi(i as i32);
        out.push(bx(uc + du - sw / 2.0, uc + du + sw / 2.0, y_face - rel, y_face + 1.0, zc - 0.38 * hc, zc + 0.38 * hc));
        out.push(bx(u0 + 0.15 * wu, u1 - 0.25 * wu, y_face - rel, y_face + 1.0, zc + 0.15 * hc, zc + 0.15 * hc + sw));
        out.push(bx(u0 + 0.3 * wu, u1 - 0.12 * wu, y_face - rel, y_face + 1.0, zc - 0.25 * hc, zc - 0.25 * hc + sw));
    }
    union(&out)
}

/// Face-local hanging paper lantern on a bracket arm: a barrel with rib rings and dark caps, the
/// bottom cap a 45-degree cone so it prints without support.
fn paper_lantern(cfg: &Cfg, x: f64, z_arm: f64) -> Manifold {
    let yl = -4.2;
    let arm = bx(x - 0.5, x + 0.5, yl - 0.6, 0.05, z_arm, z_arm + cfg.fdm_min(1.0, 1.2));
    let brace = rod(v(x, -0.2, z_arm - 3.0), v(x, yl + 1.0, z_arm + 0.3), cfg.r_haft(0.45), 10);
    let cord = cyl(x, yl, z_arm - 1.4, cfg.r_haft(0.4), 1.5, 10);
    let zt = z_arm - 1.3;
    let top = cyl(x, yl, zt - 0.9, 1.3, 0.9, cfg.seg(32));
    let body = &sphere(1.0, cfg.seg(40)).scale(2.0, 2.0, 3.0).translate(x, yl, zt - 3.8)
        ^ &bx(x - 3.0, x + 3.0, yl - 3.0, yl + 3.0, zt - 6.4, zt - 0.8);
    let ribs = [zt - 2.2, zt - 3.8, zt - 5.4]
        .into_iter()
        .map(|z| {
            cyl(
                x,
                yl,
                z,
                2.0 * (1.0 - ((z - (zt - 3.8)) / 3.0).powi(2)).max(0.0).sqrt() + cfg.pick(0.15, 0.35),
                cfg.fdm_min(0.4, 1.0),
                cfg.seg(40),
            )
        })
        .collect::<Vec<_>>();
    let bot = cone(x, yl, zt - 7.6, 0.3, 1.5, 1.3, cfg.seg(32));
    let marks = if cfg.fdm { Vec::new() } else { vec![glyphs(cfg, x - 0.9, x + 0.9, zt - 5.0, zt - 2.6, yl - 1.95, 2)] };
    union(&[vec![arm, brace, cord, top, body, bot], ribs, marks].concat())
}

fn interior(cfg: &Cfg) -> Manifold {
    let (w, d_) = (W, D);
    let (ix0, ix1, iy0, iy1) = (-w / 2.0 + T, w / 2.0 - T, -d_ / 2.0 + T, d_ / 2.0 - T);
    // edge of the earth-floor entry
    let ye = iy0 + 8.0;
    let raised = bx(ix0 - 0.1, ix1 + 0.1, ye, iy1 + 0.1, FLOOR - 0.2, Z_R);
    let g = cfg.pick(0.34, 0.6);
    let raised = diff(
        &raised,
        &arange(ix0 + 2.6, ix1, 2.6)
            .into_iter()
            .map(|x| bx(x - g / 2.0, x + g / 2.0, ye - 1.0, iy1 + 1.0, Z_R - 0.3, Z_R + 1.0))
            .collect::<Vec<_>>(),
    );
    let beam = bx(ix0 - 0.1, ix1 + 0.1, ye - 0.3, ye + cfg.fdm_min(1.0, 1.2), FLOOR, Z_R + 0.3);
    let shoe = bx(DU - 4.0, DU + 4.0, ye - 3.0, ye, FLOOR - 0.1, FLOOR + 1.6);
    let mut parts = vec![raised, beam, shoe];
    // chest staircase along the back wall rising to the left; the top tread stays 0.5 mm under the
    // upper story's locating lip
    let (sx1, n, sw) = (-2.0, 9, 2.4);
    let rise = (35.0 - Z_R) / n as f64;
    for k in 0..n {
        let x0 = sx1 - (k as f64 + 1.0) * sw;
        parts.push(bx(
            x0,
            if k == 0 { sx1 - k as f64 * sw } else { x0 + sw },
            iy1 - 6.0,
            iy1 + 0.1,
            Z_R - 0.1,
            Z_R + rise * (k as f64 + 1.0),
        ));
    }
    let pulls = (0..n)
        .map(|k| {
            cylinder(0.7, 0.55, 0.55, cfg.seg(16)).rotate(90.0, 0.0, 0.0).translate(
                sx1 - (k as f64 + 0.5) * sw,
                iy1 - 5.95,
                Z_R + rise * (k as f64 + 0.5),
            )
        })
        .collect::<Vec<_>>();
    parts.extend(pulls);
    // reception counter against the back wall right of the stairs, with a ledger, a hand bell and a
    // shelf above it
    let (cx0, cx1) = (4.0, 16.0);
    let (cy0, cy1) = (iy1 - 4.5, iy1 - 1.5);
    let counter = bx(cx0, cx1, cy0, cy1, Z_R - 0.1, Z_R + 6.0);
    let counter = diff(
        &counter,
        &arange(cx0 + 2.0, cx1 - 1.0, 2.0)
            .into_iter()
            .map(|x| bx(x - g / 2.0, x + g / 2.0, cy0 - 0.3, cy0 + 0.3, Z_R + 0.6, Z_R + 5.4))
            .collect::<Vec<_>>(),
    );
    let top = bx(cx0 - 0.5, cx1 + 0.5, cy0 - 0.5, cy1 + 0.5, Z_R + 6.0, Z_R + 6.0 + cfg.fdm_min(0.8, 1.2));
    let ledger = bx(cx0 + 2.0, cx0 + 5.0, cy0 + 0.4, cy0 + 2.6, Z_R + 6.7, Z_R + 7.4);
    let bell = &cone(cx1 - 2.0, cy0 + 1.5, Z_R + 6.7, 0.9, 0.5, 1.2, cfg.seg(24))
        + &sphere(0.45, 12).translate(cx1 - 2.0, cy0 + 1.5, Z_R + 8.0);
    let shelf = bx(cx0, cx1, iy1 - 1.2, iy1 + 0.01, Z_R + 13.0, Z_R + 13.0 + cfg.fdm_min(0.8, 1.2));
    let jars = [cx0 + 2.0, cx0 + 5.5, cx1 - 2.5]
        .into_iter()
        .map(|x| {
            bx(
                x - 0.8,
                x + 0.8,
                iy1 - 1.1,
                iy1 - 0.1,
                Z_R + 13.0 + cfg.fdm_min(0.8, 1.2) - 0.05,
                Z_R + 14.8 + cfg.fdm_min(0.8, 1.2),
            )
        })
        .collect::<Vec<_>>();
    parts.extend([counter, top, ledger, bell, shelf]);
    parts.extend(jars);
    // low table with a cushion, and a floor lamp in the back corner
    let (tx, ty) = (14.0, ye + 6.5);
    parts.push(bx(tx - 3.5, tx + 3.5, ty - 2.5, ty + 2.5, Z_R + 2.2, Z_R + 2.2 + cfg.fdm_min(0.8, 1.2)));
    for sx in [-1.0, 1.0] {
        parts.push(bx(tx + sx * 3.0 - 0.5, tx + sx * 3.0 + 0.5, ty - 2.0, ty + 2.0, Z_R - 0.1, Z_R + 2.3));
    }
    parts.push(bx(tx - 1.6, tx + 1.6, ty - 6.1, ty - 2.9, Z_R - 0.1, Z_R + 0.9));
    let (lx, ly) = (ix1 - 2.5, iy1 - 2.5);
    parts.push(
        &bx(lx - 1.4, lx + 1.4, ly - 1.4, ly + 1.4, Z_R - 0.1, Z_R + 6.0)
            + &bx(lx - 1.7, lx + 1.7, ly - 1.7, ly + 1.7, Z_R + 6.6 - cfg.fdm_min(0.6, 1.0), Z_R + 6.6),
    );
    union(&parts)
}

/// Standing box lantern on four legs: a paper box with a lattice face, a roof cap and a foot board.
fn box_lantern(cfg: &Cfg, x: f64, y: f64, za: f64) -> Manifold {
    let lr = cfg.fdm_min(0.45, 0.5);
    let legs = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(bx(x + sx * 1.6 - lr, x + sx * 1.6 + lr, y + sy * 1.6 - lr, y + sy * 1.6 + lr, 0.0, za + 4.0));
            }
        }
        list
    };
    let foot = bx(x - 2.1, x + 2.1, y - 2.1, y + 2.1, za + 1.2, za + 1.2 + cfg.fdm_min(0.8, 1.0));
    let body = bx(x - 2.0, x + 2.0, y - 2.0, y + 2.0, za + 3.9, za + 10.0);
    let dep = cfg.pick(0.35, 0.5);
    let mut panes: Vec<Manifold> = Vec::new();
    for z0 in [za + 4.6, za + 7.4] {
        panes.push(bx(x - 1.4, x - 0.15, y - 2.1, y - 2.0 + dep, z0, z0 + 2.3));
        panes.push(bx(x + 0.15, x + 1.4, y - 2.1, y - 2.0 + dep, z0, z0 + 2.3));
    }
    let cap = &bx(x - 2.5, x + 2.5, y - 2.5, y + 2.5, za + 10.0, za + 10.8)
        + &hull(&[
            bx(x - 2.5, x + 2.5, y - 2.5, y + 2.5, za + 10.8, za + 10.81),
            bx(x - 0.6, x + 0.6, y - 0.6, y + 0.6, za + 12.4, za + 12.6),
        ]);
    union(&[legs, vec![foot, diff(&body, &panes), cap]].concat())
}

fn walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (w, d_) = (W, D);
    let za_ = za(cfg);
    let plate = &bx(-HX, HX, -HY, HY, 0.0, za_) - &pits(cfg, -HX + 0.5, HX - 0.5, -HY + 0.5, HY - 0.5, za_, rng, 0.12);
    let zf0 = za_ + 2.0 - FLOOR;
    let footing = bx(-w / 2.0 - 0.7, w / 2.0 + 0.7, -d_ / 2.0 - 0.7, d_ / 2.0 + 0.7, 0.4, za_ + 2.0).translate(CX, CY, 0.0);
    let mut body = shell(w, d_, H1, T, FLOOR, 0.0);
    let door = bx(DU - DW / 2.0, DU + DW / 2.0, -0.1, T + 0.1, FLOOR, FLOOR + 30.5);
    let wins = vec![
        ("front", vec![[13.0, 14.0]]),
        ("back", vec![[-15.0, 8.0], [15.0, 8.0]]),
        ("left", vec![[0.0, 8.0]]),
        ("right", vec![[0.0, 8.0]]),
    ];
    let mut adds: Vec<Manifold> = Vec::new();
    for face in ["front", "right", "back", "left"] {
        let l = if matches!(face, "front" | "back") { w } else { d_ };
        let mut cuts = face_ops(&wins, face)
            .iter()
            .copied()
            .map(|[u_, ww]| bx(u_ - ww / 2.0, u_ + ww / 2.0, -0.1, T + 0.1, 16.0, 25.0))
            .collect::<Vec<_>>();
        if face == "front" {
            cuts.push(door.clone());
        }
        for c in &cuts {
            body = &body - &on_face(c, face, w, d_);
        }
        adds.push(on_face(&plaster_timber_texture(cfg, l, FLOOR, H1, &cuts, 9.0, 0.6, true, 0.62), face, w, d_));
        for [u_, ww] in face_ops(&wins, face).iter().copied() {
            let fr = &bx(u_ - ww / 2.0 - 1.0, u_ + ww / 2.0 + 1.0, -cfg.fdm_min(0.8, 1.2), 0.05, 15.0, 26.0)
                - &bx(u_ - ww / 2.0, u_ + ww / 2.0, -2.0, 1.0, 16.0, 25.0);
            adds.extend([on_face(&lattice_screen(cfg, u_, 16.0, ww, 9.0, T), face, w, d_), on_face(&fr, face, w, d_)]);
        }
    }
    let bw = cfg.pick(1.6, 1.8);
    let mut front = vec![bx(DU - DW / 2.0 - 1.2, DU + DW / 2.0 + 1.2, -0.9, T, FLOOR + 30.5, FLOOR + 33.0)];
    for s in [-1.0, 1.0] {
        front.push(bx(
            DU + s * (DW / 2.0 + bw / 2.0) - bw / 2.0 - 0.2,
            DU + s * (DW / 2.0 + bw / 2.0) + bw / 2.0 + 0.2,
            -0.9,
            T,
            FLOOR,
            FLOOR + 30.6,
        ));
    }
    front.push(curtain(cfg, DU - DW / 2.0 + 0.2, DU + DW / 2.0 - 0.2, FLOOR + 29.0, 12.0, 3));
    for s in [-1.0, 1.0] {
        front.push(paper_lantern(cfg, DU + s * (DW / 2.0 + 4.0), FLOOR + 30.0));
    }
    // vertical sign board left of the entrance (the balcony leaves no room over the lintel)
    let (su, sz0, sz1) = (-23.5, FLOOR + 12.0, FLOOR + 28.0);
    let bf = -cfg.pick(1.0, 1.4);
    let fr_w = cfg.fdm_min(0.6, 1.0);
    front.push(bx(su - 2.2, su + 2.2, bf, 0.05, sz0, sz1));
    front.push(
        &bx(su - 2.2, su + 2.2, bf - 0.4, bf + 0.05, sz0, sz1)
            - &bx(su - 2.2 + fr_w, su + 2.2 - fr_w, bf - 1.0, bf + 1.0, sz0 + fr_w, sz1 - fr_w),
    );
    front.push(bx(su - 2.8, su + 2.8, bf - 0.9, 0.05, sz1, sz1 + 0.8));
    front.push(glyphs(cfg, su - 1.3, su + 1.3, sz0 + 1.2, sz1 - 1.2, bf, cfg.choose(4, 3)));
    adds.push(on_face(&union(&front), "front", w, d_));
    // pent roof along the back of the ground story under the upper story, on three brackets
    let tk = cfg.pick(1.3, 1.7);
    let sl = 3.0 / 5.05;
    let zp = |y: f64| -> f64 { 37.6 + sl * (y - 0.05) };
    let pent = prism(&[[0.05, 37.6], [-5.0, 34.6], [-5.0, 34.6 - tk], [0.05, 37.6 - tk]], -w / 2.0 + 0.6, w / 2.0 - 0.6);
    let gg = cfg.pick(0.4, 0.7);
    let pent = diff(
        &pent,
        &arange(-w / 2.0 + 2.0, w / 2.0 - 1.0, 1.6)
            .into_iter()
            .map(|u_| {
                prism(
                    &[[0.3, zp(0.3) + 0.3], [-5.3, zp(-5.3) + 0.3], [-5.3, zp(-5.3) - 0.3], [0.3, zp(0.3) - 0.3]],
                    u_ - gg / 2.0,
                    u_ + gg / 2.0,
                )
            })
            .collect::<Vec<_>>(),
    );
    let brk = [-20.0, 0.0, 20.0]
        .into_iter()
        .map(|u_| rod(v(u_, -0.2, 29.6), v(u_, -4.4, 33.8), cfg.pick(0.55, 0.7), 10))
        .collect::<Vec<_>>();
    adds.push(on_face(&union(&[vec![pent], brk].concat()), "back", w, d_));
    let body = union(&[vec![body], adds].concat());
    let body = diff(&body, &[floorboards(w, d_, FLOOR, T, 3.0)]);
    let body = union(&[body, interior(cfg)]);
    let body = &body - &pits(cfg, -w / 2.0 + T, w / 2.0 - T, -d_ / 2.0 + T, -d_ / 2.0 + T + 7.6, FLOOR, rng, 0.3);
    let house = body.translate(CX, CY, zf0);
    let yf = CY - d_ / 2.0;
    let stone = bx(CX + DU - 4.5, CX + DU + 4.5, yf - 4.0, yf + 0.1, 0.0, za_ + 1.3);
    let lantern = box_lantern(cfg, CX + DU + DW / 2.0 + 9.5, yf - 5.5, za_);
    // firewood stacked on the plate behind the house, under the pent roof
    let (yb0, yb1) = (CY + d_ / 2.0 + 0.8, CY + d_ / 2.0 + 4.8);
    let logs = {
        let mut list = Vec::new();
        for (row, nlog) in [4, 3, 2].into_iter().enumerate() {
            for k in 0..nlog {
                list.push(cyl_y(
                    2.0 + 0.85 * row as f64 + 1.7 * k as f64,
                    za_ + 0.85 + 1.45 * row as f64,
                    0.9,
                    yb0,
                    yb1,
                    cfg.seg(20),
                ));
            }
        }
        list
    };
    // street bench under the front window with a cloth bundle, a travel chest and a straw hat
    let (bx0, bx1, by0, by1) = (14.0, 26.0, yf - 5.2, yf - 2.2);
    let st = cfg.fdm_min(1.0, 1.2);
    let zs = za_ + 3.0 + st;
    let ym = (by0 + by1) / 2.0;
    let mut bench = vec![bx(bx0, bx1, by0, by1, za_ + 3.0, zs)];
    for x in [bx0 + 1.0, bx1 - 1.0] {
        bench.push(bx(x - 0.5, x + 0.5, by0 + 0.2, by1 - 0.2, za_ - 0.1, za_ + 3.05));
    }
    let bundle = sphere(1.0, cfg.seg(32)).scale(2.2, 1.3, 1.1).translate(bx0 + 3.5, ym, zs + 0.6);
    let knot = sphere(0.7, 16).translate(bx0 + 3.5, ym, zs + 1.6);
    let chest = &bx(bx1 - 5.5, bx1 - 2.5, by0 + 0.5, by1 - 0.5, zs - 0.05, zs + 2.2)
        + &bx(bx1 - 5.7, bx1 - 2.3, by0 + 0.3, by1 - 0.3, zs + 2.2, zs + 2.2 + cfg.fdm_min(0.6, 1.0));
    let hr = cfg.fdm_min(0.6, 1.0);
    let hat = &cyl(bx0 + 7.8, ym, zs - 0.05, 1.3, hr + 0.05, cfg.seg(32))
        + &cone(bx0 + 7.8, ym, zs + hr - 0.05, 1.2, 0.3, 0.9, cfg.seg(32));
    union(&[vec![plate, footing, house, stone, lantern, bundle, knot, chest, hat], logs, bench].concat())
}

/// Face-local cantilevered balcony across the front of the upper story: plank deck at the floor
/// level with a 45-degree underside that ends on the lip plane 0.3 mm clear of the story below,
/// a railing of posts and three rails, capped end posts.
fn balcony(cfg: &Cfg, w: f64) -> Manifold {
    let th = cfg.pick(1.4, 1.8);
    let y_out = -BAL;
    // lip bottom (print plane)
    let zl = -2.5;
    let prof = vec![
        [0.05, FLOOR],
        [y_out, FLOOR],
        [y_out, FLOOR - th],
        [y_out + (FLOOR - th - zl), zl],
        [-0.3, zl],
        [-0.3, 0.0],
        [0.05, 0.0],
    ];
    let (x0, x1) = (-w / 2.0 + 0.5, w / 2.0 - 0.5);
    let mut deck = prism(&prof, x0, x1);
    let g = cfg.pick(0.34, 0.6);
    if !cfg.fdm {
        deck = diff(
            &deck,
            &[-1.3, -2.6]
                .into_iter()
                .map(|y| bx(x0 - 1.0, x1 + 1.0, y - g / 2.0, y + g / 2.0, FLOOR - 0.3, FLOOR + 1.0))
                .collect::<Vec<_>>(),
        );
    }
    let pw = cfg.fdm_min(0.9, 1.1);
    let yp = y_out + 0.7;
    let n = ((x1 - x0) / 4.4).round_ties_even() as i64 as usize;
    let posts = linspace(x0 + 0.6, x1 - 0.6, n + 1)
        .map(|x| bx(x - pw / 2.0, x + pw / 2.0, yp - pw / 2.0, yp + pw / 2.0, FLOOR - 0.1, FLOOR + 6.5))
        .collect::<Vec<_>>();
    let rails =
        [[FLOOR + 6.5, cfg.fdm_min(0.9, 1.1)], [FLOOR + 4.2, cfg.fdm_min(0.6, 1.0)], [FLOOR + 1.6, cfg.fdm_min(0.6, 1.0)]]
            .into_iter()
            .map(|[z, rh]| bx(x0, x1, yp - pw / 2.0, yp + pw / 2.0, z - rh, z))
            .collect::<Vec<_>>();
    let ends = [x0 + 0.6, x1 - 0.6]
        .into_iter()
        .map(|x| bx(x - pw / 2.0, x + pw / 2.0, yp, -0.05, FLOOR + 6.5 - cfg.fdm_min(0.9, 1.1), FLOOR + 6.5))
        .collect::<Vec<_>>();
    let caps = [x0 + 0.6, x1 - 0.6]
        .into_iter()
        .map(|x| bx(x - 0.8, x + 0.8, yp - 0.8, yp + 0.8, FLOOR + 6.5, FLOOR + 6.5 + cfg.fdm_min(0.8, 1.0)))
        .collect::<Vec<_>>();
    // balusters between the bottom and middle rails
    let bw = cfg.fdm_min(0.6, 1.0);
    let bp = cfg.pick(1.5, 2.4);
    let post_x = linspace(x0 + 0.6, x1 - 0.6, n + 1).collect::<Vec<_>>();
    let bal = arange(x0 + 0.6 + bp, x1 - 0.6, bp)
        .into_iter()
        .filter(|&x| post_x.iter().copied().map(|px| (x - px).abs()).fold(f64::INFINITY, f64::min) >= pw / 2.0 + bw / 2.0 + 0.4)
        .map(|x| {
            bx(x - bw / 2.0, x + bw / 2.0, yp - bw / 2.0, yp + bw / 2.0, FLOOR + 1.5, FLOOR + 4.2 - cfg.fdm_min(0.6, 1.0) + 0.1)
        })
        .collect::<Vec<_>>();
    // brackets: a 45-degree rib under the deck below each post
    let bk = cfg.pick(0.6, 0.9);
    let dz = FLOOR - th - zl;
    let brackets = post_x
        .iter()
        .copied()
        .map(|x| {
            prism(
                &[[y_out, FLOOR - th], [y_out - bk, FLOOR - th], [y_out - bk + dz, zl], [y_out + dz, zl]],
                x - pw / 2.0,
                x + pw / 2.0,
            )
        })
        .collect::<Vec<_>>();
    union(&[vec![deck], posts, rails, ends, caps, bal, brackets].concat())
}

fn upper(cfg: &Cfg) -> Manifold {
    let (w, d_) = (W, D);
    let mut body = shell(w, d_, H2, T, FLOOR, 0.0);
    let fw = 30.0;
    let front_cut = bx(-fw / 2.0, fw / 2.0, -0.1, T + 0.1, FLOOR, FLOOR + 14.0);
    let side = |u_: f64, ww: f64| bx(u_ - ww / 2.0, u_ + ww / 2.0, -0.1, T + 0.1, FLOOR + 4.0, FLOOR + 11.0);
    let cuts = vec![
        ("front", vec![front_cut]),
        ("back", vec![side(-14.0, 8.0), side(14.0, 8.0)]),
        ("left", vec![side(0.0, 7.0)]),
        ("right", vec![side(0.0, 7.0)]),
    ];
    let mut adds: Vec<Manifold> = Vec::new();
    for &(face, ref cs) in &cuts {
        let l = if matches!(face, "front" | "back") { w } else { d_ };
        for c in cs {
            body = &body - &on_face(c, face, w, d_);
        }
        adds.push(on_face(&plaster_timber_texture(cfg, l, 0.0, H2, cs, 9.0, 0.6, true, 0.3), face, w, d_));
        if face != "front" {
            for c in cs {
                let [bx0, _, bz0, bx1, _, bz1] = bounds(c);
                let (u_, ww, hh) = ((bx0 + bx1) / 2.0, bx1 - bx0, bz1 - bz0);
                let fr = &bx(bx0 - 1.0, bx1 + 1.0, -cfg.fdm_min(0.8, 1.2), 0.05, bz0 - 1.0, bz1 + 1.0)
                    - &bx(bx0, bx1, -2.0, 1.0, bz0, bz1);
                adds.extend([on_face(&lattice_screen(cfg, u_, bz0, ww, hh, T), face, w, d_), on_face(&fr, face, w, d_)]);
            }
        }
    }
    let pr = shoji_panel(cfg, fw / 2.0 + 1.2, fw / 2.0 + 1.2 + 5.0, FLOOR + 0.2, FLOOR + 14.0, 7.0);
    let front = vec![
        pr.clone(),
        pr.mirror([1.0, 0.0, 0.0]),
        bx(-fw / 2.0 - 1.0, fw / 2.0 + 1.0, -0.8, T, FLOOR + 14.0, FLOOR + 15.6),
        balcony(cfg, w),
    ];
    adds.push(on_face(&union(&front), "front", w, d_));
    let up = union(&[vec![body], adds].concat());
    let (ix0, ix1, iy0, iy1) = (-w / 2.0 + T, w / 2.0 - T, -d_ / 2.0 + T, d_ / 2.0 - T);
    let g = cfg.pick(0.4, 0.6);
    let mut seams = arange(ix0 + 8.0, ix1, 8.0)
        .into_iter()
        .map(|x| bx(x - g / 2.0, x + g / 2.0, iy0 - 1.0, iy1 + 1.0, FLOOR - 0.3, FLOOR + 1.0))
        .collect::<Vec<_>>();
    for y in [iy0 + 8.0, iy0 + 16.0] {
        seams.push(bx(ix0 - 1.0, ix1 + 1.0, y - g / 2.0, y + g / 2.0, FLOOR - 0.3, FLOOR + 1.0));
    }
    // stair hatch over the top of the stairs
    let (gx0, gx1, gy0, gy1) = (-24.5, -15.0, iy1 - 6.0, iy1 - 2.2);
    let up = diff(&up, &[seams, vec![bx(gx0, gx1, gy0, gy1, -1.0, FLOOR + 1.0)]].concat());
    // partition between the two guest rooms, with a wide opening and a lattice transom
    let pt = cfg.fdm_min(1.4, 1.6);
    let part = bx(-pt / 2.0, pt / 2.0, iy0 - 0.1, iy1 + 0.1, FLOOR - 0.1, H2);
    let part = &part - &bx(-2.0, 2.0, iy0 + 6.0, iy1 - 4.0, FLOOR - 0.5, FLOOR + 12.0);
    let tran = bx(-pt / 2.0, pt / 2.0, iy0 + 6.0, iy1 - 4.0, FLOOR + 12.0, FLOOR + 15.0);
    let tcut = arange(iy0 + 6.8, iy1 - 5.0, 2.6)
        .into_iter()
        .map(|y| bx(-2.0, 2.0, y, y + 1.6, FLOOR + 12.6, FLOOR + 14.4))
        .collect::<Vec<_>>();
    let mut parts = vec![part, diff(&tran, &tcut)];
    for s in [-1.0, 1.0] {
        let cx = s * (w / 4.0);
        let [rx0, rx1] = if s < 0.0 { [-13.0, -3.0] } else { [cx - 6.0, cx + 4.0] };
        let tx = if s < 0.0 { [-10.5, -5.5] } else { [cx - 3.5, cx + 1.5] };
        let rolls =
            (0..2).map(|k| cyl_x(iy1 - 2.2 - 3.4 * k as f64, FLOOR + 1.6, 1.8, rx0, rx1, cfg.seg(40))).collect::<Vec<_>>();
        let ties = {
            let mut list = Vec::new();
            for k in 0..2 {
                for x in tx {
                    list.push(cyl_x(iy1 - 2.2 - 3.4 * k as f64, FLOOR + 1.6, 2.0, x - 0.4, x + 0.4, cfg.seg(40)));
                }
            }
            list
        };
        let table = bx(cx - 3.0, cx + 3.0, -2.0, 2.0, FLOOR + 2.2, FLOOR + 2.2 + cfg.fdm_min(0.8, 1.2));
        let tlegs = [-1.0, 1.0]
            .into_iter()
            .map(|sx| bx(cx + sx * 2.5 - 0.5, cx + sx * 2.5 + 0.5, -1.6, 1.6, FLOOR - 0.1, FLOOR + 2.3))
            .collect::<Vec<_>>();
        let cush = bx(cx - 1.6, cx + 1.6, -6.4, -3.2, FLOOR - 0.1, FLOOR + 0.9);
        parts.extend(rolls);
        parts.extend(ties);
        parts.extend(tlegs);
        parts.extend([table, cush]);
    }
    let (lx, ly) = (ix1 - 2.5, iy1 - 10.0);
    parts.push(
        &bx(lx - 1.4, lx + 1.4, ly - 1.4, ly + 1.4, FLOOR - 0.1, FLOOR + 6.0)
            + &bx(lx - 1.7, lx + 1.7, ly - 1.7, ly + 1.7, FLOOR + 6.6 - cfg.fdm_min(0.6, 1.0), FLOOR + 6.6),
    );
    // guard rail round the two open sides of the stair hatch
    let pw = cfg.fdm_min(0.9, 1.1);
    let rh = cfg.fdm_min(0.8, 1.1);
    parts.extend([
        bx(gx0, gx1 + pw, gy0 - pw, gy0, FLOOR + 5.0 - rh, FLOOR + 5.0),
        bx(gx1, gx1 + pw, gy0 - pw, iy1 + 0.01, FLOOR + 5.0 - rh, FLOOR + 5.0),
    ]);
    for x in [gx0 + 0.3, (gx0 + gx1) / 2.0 - pw / 2.0, gx1] {
        parts.push(bx(x, x + pw, gy0 - pw, gy0, FLOOR - 0.1, FLOOR + 5.0));
    }
    parts.push(bx(gx1, gx1 + pw, (gy0 + gy1) / 2.0 - pw / 2.0, (gy0 + gy1) / 2.0 + pw / 2.0, FLOOR - 0.1, FLOOR + 5.0));
    parts.push(bx(gx1 - 0.3, gx1 + pw + 0.3, gy0 - pw - 0.3, gy0 + 0.3, FLOOR + 5.6 - cfg.fdm_min(0.6, 1.0), FLOOR + 5.6));
    let lip = lip_frame(w, d_, 0.01, 2.5, T, 1.6, 0.0);
    union(&[vec![up, lip], parts].concat())
}

fn roof(cfg: &Cfg) -> Manifold {
    let (roof, info) = hip_roof(cfg, W, D, H2, "tile", Some(8.0), OE, 0.5, 1.5, 1.6, 1.8, None, T, 3.0, Some(2.0), DRESS);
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
    diff(&roof, &cuts)
}
