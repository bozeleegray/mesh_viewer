//! Japan-Inspired Village (#230): Rice-Wine Brewery (#242, `jp_brewery`, 3x2).
//!
//! A long brewery hall: white plaster walls over a dark board-clad lower band on a stone footing, under
//! a removable round-tile hip-and-gable roof with lifted corners (curved roof kit, village_hip::hip_roof,
//! #136). A cedar-ball sign (a shaggy sphere of clipped needles, dimpled all over) hangs from a bracket
//! arm by the entrance, where a wide plank door stands slid open under a heavy lintel. Inside, on a
//! packed-earth floor: three large hooped wooden vats with lids along the back wall, a plank walkway on
//! posts behind them with a ladder up to it, a pressing box with a long lever beam weighted by stones,
//! a row of small casks on a rack and a ladle on a vat lid. Outside: a pyramid of stacked barrels lying
//! on chocks, two upright barrels and a handcart. Two pieces: walls (plate, yard, hall and interior)
//! and roof. Original design; not a copy of a specific building.
use crate::geom::v;
use crate::kits::japan::{pits, sliding_door};
use crate::kits::village::{
    arange, at, bx, cone, cyl, cyl_x, cyl_y, cylinder, diff, face_ops, hull, linspace_open, make_room, minmax, on_face, prism,
    rod, sign, sphere, union, DRESS, FLOOR, T,
};
use crate::kits::village_hip::{gable_outline, hip_roof};
use crate::kits::village_masonry::{lattice_screen, plaster_timber_texture};
use crate::kits::village_walls::shell;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const W: f64 = 58.0;
const D: f64 = 30.0;
const HX: f64 = 37.8;
const HY: f64 = 25.1;
const CX: f64 = 0.0;
const CY: f64 = 4.5;
const HW: f64 = 40.0;
/// entrance (front face): center, width
const DU: f64 = -10.0;
/// entrance (front face): center, width
const DW: f64 = 14.0;
/// top of the board-clad lower band
const ZB: f64 = 12.0;
const OE: f64 = 4.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(242);
    let mut pieces = vec![("walls", walls(cfg, &mut rng)), ("roof", roof(cfg))];
    make_room(&mut pieces, "walls", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn za(cfg: &Cfg) -> f64 {
    cfg.pick(1.2, 1.8)
}

/// Face-local dark board cladding: vertical boards with grooves and a capping batten.
fn board_band(cfg: &Cfg, l: f64, z0: f64, z1: f64) -> Manifold {
    let pr = cfg.pick(0.5, 0.6);
    let slab = bx(-l / 2.0, l / 2.0, -pr, 0.05, z0, z1);
    let g = cfg.pick(0.34, 0.6);
    let grooves = arange(-l / 2.0 + 2.0, l / 2.0 - 0.5, 2.0)
        .into_iter()
        .map(|x| bx(x - g / 2.0, x + g / 2.0, -pr - 0.1, -pr + 0.3, z0 - 0.1, z1 + 0.1))
        .collect::<Vec<_>>();
    let cap = bx(-l / 2.0, l / 2.0, -pr - 0.5, 0.05, z1 - 0.1, z1 + cfg.fdm_min(1.0, 1.2));
    union(&[diff(&slab, &grooves), cap])
}

/// Face-local raised abstract brush marks (not real characters) in a column of n cells on a surface
/// at depth y_face facing -y: each cell a short vertical stroke and two offset bars, reaching 1 mm
/// into the surface behind them.
fn glyphs(cfg: &Cfg, u0: f64, u1: f64, z0: f64, z1: f64, y_face: f64, n: i64) -> Manifold {
    let sw = cfg.fdm_min(0.45, 1.0);
    let rel = cfg.pick(0.3, 0.5);
    let hc = (z1 - z0) / n as f64;
    let (uc, wu) = ((u0 + u1) / 2.0, u1 - u0);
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

/// Shaggy ball of clipped cedar needles: a core sphere bristling with tapered needle tufts
/// (rounded bumps in `--fdm`), its underside a 45-degree cone so it prints hanging without support.
fn cedar_ball(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, rng: &mut Rng) -> Manifold {
    let sg = cfg.seg(48);
    let core = sphere(r * 0.88, sg);
    let tip = sphere(0.4, 12).translate(0.0, 0.0, -r * 1.36);
    let core = hull(&[core, tip]);
    let mut tufts: Vec<Manifold> = Vec::new();
    let n = if !cfg.fdm { 150 } else { 46 };
    let mut k = 0.0;
    while (tufts.len() as i64) < n && k < 4000.0 {
        k += 1.0;
        let mut v_ = v(rng.normal(0.0, 1.0), rng.normal(0.0, 1.0), rng.normal(0.0, 1.0));
        v_ = v_ / v_.len();
        if v_[2] < -0.55 {
            // the cone underside stays smooth
            continue;
        }
        if cfg.fdm {
            tufts.push(at(&sphere(0.9, 12), v_ * (r * 0.9)));
            continue;
        }
        let h = rng.uniform(0.9, 1.4);
        let th = v_[2].clamp(-1.0, 1.0).acos().to_degrees();
        let ph = v_[1].atan2(v_[0]).to_degrees();
        let cone_ = cylinder(h + 0.4, 0.65, 0.3, 8).translate(0.0, 0.0, r * 0.88 - 0.4).rotate(0.0, th, ph);
        tufts.push(cone_);
    }
    union(&[vec![core], tufts].concat()).translate(x, y, z)
}

/// Large hooped wooden vat with stave grooves, three hoops and a plank lid with a ladle.
fn vat(cfg: &Cfg, x: f64, y: f64, z0: f64, r: f64, h: f64) -> Manifold {
    let sg = cfg.seg(64);
    let body = cone(x, y, z0 - 0.1, r, r * 0.94, h + 0.1, sg);
    let g = cfg.pick(0.34, 0.6);
    let n = (if !cfg.fdm { 28 } else { 20 }) as usize;
    let staves = linspace_open(0.0, 2.0 * PI, n)
        .map(|a| {
            rod(
                v(x + (r + 0.05) * a.cos(), y + (r + 0.05) * a.sin(), z0 + 0.3),
                v(x + (r * 0.94 + 0.05) * a.cos(), y + (r * 0.94 + 0.05) * a.sin(), z0 + h - 0.3),
                g / 2.0,
                6,
            )
        })
        .collect::<Vec<_>>();
    let body = if cfg.fdm { body.clone() } else { diff(&body, &staves) };
    let hp = cfg.pick(0.3, 0.4);
    let mut hoops: Vec<Manifold> = Vec::new();
    for f in [0.12, 0.5, 0.86] {
        let rr = r + (r * 0.94 - r) * f;
        hoops.push(cyl(x, y, z0 + h * f, rr + hp, cfg.fdm_min(0.8, 1.0), sg));
    }
    let lid = cyl(x, y, z0 + h - 0.05, r * 0.94 + 0.3, cfg.fdm_min(0.8, 1.2), sg);
    let lg = arange(y - r + 2.0, y + r - 1.0, 2.0)
        .into_iter()
        .map(|yy| bx(x - r, x + r, yy - g / 2.0, yy + g / 2.0, z0 + h + 0.3, z0 + h + 2.0))
        .collect::<Vec<_>>();
    let lid = &(if cfg.fdm { lid.clone() } else { diff(&lid, &lg) }) ^ &cyl(x, y, z0 + h - 0.1, r * 0.94 + 0.3, 3.0, sg);
    let batten = bx(x - 0.6, x + 0.6, y - r * 0.8, y + r * 0.8, z0 + h + 0.7, z0 + h + 1.5);
    // wooden spigot near the foot on the front, with a tap handle
    let sr = cfg.pick(0.6, 0.75);
    let spigot =
        &cyl_y(x, z0 + 2.4, sr, y - r - 1.8, y - r + 1.0, 16) + &cyl_y(x, z0 + 2.4, sr + 0.35, y - r - 2.4, y - r - 1.8, 16);
    let tap = bx(
        x - cfg.fdm_min(0.4, 0.6),
        x + cfg.fdm_min(0.4, 0.6),
        y - r - 1.3 - cfg.fdm_min(0.4, 0.6),
        y - r - 1.3 + cfg.fdm_min(0.4, 0.6),
        z0 + 2.4,
        z0 + 4.2,
    );
    union(&[vec![body, lid, batten, spigot, tap], hoops].concat())
}

/// Brick stove with a fire mouth, a cauldron rim and a two-tier round wooden rice steamer with a lid.
fn steamer(cfg: &Cfg, x: f64, y: f64, zf: f64) -> Manifold {
    let sg = cfg.seg(40);
    let stove = bx(x - 4.0, x + 4.0, y - 2.75, y + 2.75, zf - 0.1, zf + 5.0);
    let g = cfg.pick(0.3, 0.6);
    let stove = diff(
        &stove,
        &[
            (if cfg.fdm { Vec::new() } else { vec![zf + 1.6, zf + 3.3] })
                .into_iter()
                .map(|z| {
                    &bx(x - 5.0, x + 5.0, y - 3.0, y + 3.0, z - g / 2.0, z + g / 2.0)
                        - &bx(x - 3.7, x + 3.7, y - 2.45, y + 2.45, z - 1.0, z + 1.0)
                })
                .collect::<Vec<_>>(),
            vec![bx(x - 1.5, x + 1.5, y + 2.2, y + 3.0, zf + 0.5, zf + 2.8)],
        ]
        .concat(),
    );
    let mut parts = vec![stove, cyl(x, y, zf + 5.0 - 0.05, 2.9, 0.8, sg)];
    let mut z = zf + 5.7;
    for _ in 0..2 {
        parts.push(cyl(x, y, z, 2.6, 2.4, sg));
        parts.push(cyl(x, y, z + 0.4, 2.6 + cfg.pick(0.25, 0.35), cfg.fdm_min(0.6, 1.0), sg));
        z += 2.4;
    }
    parts.extend([cyl(x, y, z - 0.05, 2.8, 0.8, sg), cyl(x, y, z + 0.7, 0.6, 0.8, 16)]);
    union(&parts)
}

/// Rack of shallow koji trays on four corner posts.
fn koji_rack(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, zf: f64) -> Manifold {
    let pw = cfg.fdm_min(0.8, 1.0);
    let posts = {
        let mut list = Vec::new();
        for x in [x0 + pw / 2.0, x1 - pw / 2.0] {
            for yy in [y0 + pw / 2.0, y1 - pw / 2.0] {
                list.push(bx(x - pw / 2.0, x + pw / 2.0, yy - pw / 2.0, yy + pw / 2.0, zf - 0.1, zf + 12.6));
            }
        }
        list
    };
    let tw = cfg.fdm_min(0.6, 1.0);
    let tb = cfg.fdm_min(0.6, 1.0);
    let trays = [zf + 2.0, zf + 5.0, zf + 8.0, zf + 11.0]
        .into_iter()
        .map(|z| {
            &bx(x0 + 0.2, x1 - 0.2, y0 + 0.2, y1 - 0.2, z, z + tb + 0.6)
                - &bx(x0 + 0.2 + tw, x1 - 0.2 - tw, y0 + 0.2 + tw, y1 - 0.2 - tw, z + tb, z + 2.0)
        })
        .collect::<Vec<_>>();
    union(&[posts, trays].concat())
}

/// Straw rice bale lying with its axis along y: a rounded bundle with flattened ends and three rope bands.
fn rice_bale(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, l: f64) -> Manifold {
    let sg = cfg.seg(32);
    let bale = &sphere(1.0, sg).scale(r, l / 2.0 * 1.1, r) ^ &bx(-r - 1.0, r + 1.0, -l / 2.0, l / 2.0, -r - 1.0, r + 1.0);
    let bale = &bale ^ &cyl_y(0.0, 0.0, r, -l / 2.0, l / 2.0, sg);
    let bands = [-l / 3.0, 0.0, l / 3.0]
        .into_iter()
        .map(|yy| {
            &cyl_y(0.0, 0.0, r * 0.95 + cfg.pick(0.25, 0.35), yy - cfg.fdm_min(0.25, 0.5), yy + cfg.fdm_min(0.25, 0.5), sg)
                ^ &sphere(1.0, sg).scale(r + 0.5, l / 2.0 * 1.1 + 0.5, r + 0.5)
        })
        .collect::<Vec<_>>();
    union(&[vec![bale], bands].concat()).translate(x, y, z)
}

/// Pressing box with a long lever beam pivoted on a post, weighted by a hanging bundle of stones.
fn press(cfg: &Cfg, x0: f64, y0: f64, zf: f64) -> Manifold {
    let bx_ = bx(x0, x0 + 7.0, y0, y0 + 6.0, zf - 0.1, zf + 5.0);
    let g = cfg.pick(0.34, 0.6);
    let bx_ = diff(
        &bx_,
        &[zf + 1.6, zf + 3.3]
            .into_iter()
            .map(|z| bx(x0 - 0.1, x0 + 7.1, y0 - 0.2, y0 + 0.3, z - g / 2.0, z + g / 2.0))
            .collect::<Vec<_>>(),
    );
    let spout = bx(x0 + 3.0, x0 + 4.0, y0 - 1.6, y0 + 0.1, zf + 0.8, zf + 1.6);
    let tub = &cyl(x0 + 3.5, y0 - 2.8, zf - 0.1, 1.5, 1.8, cfg.seg(32))
        - &cyl(x0 + 3.5, y0 - 2.8, zf + 0.7, cfg.pick(1.0, 0.6), 2.0, cfg.seg(24));
    let post = bx(x0 - 3.0, x0 - 1.6, y0 + 2.3, y0 + 3.7, zf - 0.1, zf + 10.0);
    let beam = rod(v(x0 - 2.6, y0 + 3.0, zf + 9.2), v(x0 + 16.0, y0 + 3.0, zf + 7.0), 0.8, 12);
    let block = bx(x0 + 1.5, x0 + 5.5, y0 + 1.5, y0 + 4.5, zf + 5.0, zf + 7.6);
    let rope = cyl(x0 + 14.5, y0 + 3.0, zf + 3.6, cfg.r_haft(0.45), 3.8, 10);
    let stones = union(
        &[[0.0, 0.0, 0.0], [0.9, 0.5, 1.4], [-0.8, -0.4, 1.2], [0.2, 0.2, 2.6]]
            .into_iter()
            .map(|[dx, dy, dz]| sphere(1.0, 16).scale(1.4, 1.2, 1.1).translate(x0 + 14.5 + dx, y0 + 3.0 + dy, zf + 1.3 + dz))
            .collect::<Vec<_>>(),
    );
    let stones = &stones + &cyl(x0 + 14.5, y0 + 3.0, zf - 0.1, 1.4, 1.0, 16);
    union(&[bx_, spout, tub, post, beam, block, rope, stones])
}

/// Barrel lying on its side (bulged staves, two hoops, flat heads) with its axis along x or y.
fn barrel_lying(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, l: f64, along: &str) -> Manifold {
    let sg = cfg.seg(40);
    let body =
        &sphere(1.0, sg).scale(l / 2.0 * 1.25, r * 1.1, r * 1.1) ^ &bx(-l / 2.0, l / 2.0, -r * 1.3, r * 1.3, -r * 1.3, r * 1.3);
    let body = &body ^ &cylinder(l, r, r, sg).rotate(0.0, 90.0, 0.0).translate(-l / 2.0, 0.0, 0.0);
    let hp = cfg.pick(0.25, 0.35);
    let hoops = [-l / 2.0 + 0.8, l / 2.0 - 0.8 - cfg.fdm_min(0.6, 1.0)]
        .into_iter()
        .map(|xx| cylinder(cfg.fdm_min(0.6, 1.0), r - 0.2 + hp, r - 0.2 + hp, sg).rotate(0.0, 90.0, 0.0).translate(xx, 0.0, 0.0))
        .collect::<Vec<_>>();
    let mut b = union(&[vec![body], hoops].concat());
    if along == "y" {
        b = b.rotate(0.0, 0.0, 90.0);
    }
    b.translate(x, y, z)
}

fn interior(cfg: &Cfg) -> Manifold {
    let (w, d_) = (W, D);
    let (ix0, ix1, iy0, iy1) = (-w / 2.0 + T, w / 2.0 - T, -d_ / 2.0 + T, d_ / 2.0 - T);
    let zf = FLOOR;
    let mut parts: Vec<Manifold> = Vec::new();
    let (r, h) = (5.6, 17.0);
    let vy = iy1 - 1.2 - r - 3.6;
    for vx in [-14.0, 0.0, 14.0] {
        parts.push(vat(cfg, vx, vy, zf, r, h));
    }
    // walkway on posts behind the vats with a ladder up to it
    let zw = zf + h - 2.0;
    let walk = bx(ix0 + 4.0, ix1 - 4.0, iy1 - 3.6, iy1 + 0.01, zw, zw + cfg.fdm_min(1.0, 1.2));
    let g = cfg.pick(0.34, 0.6);
    let walk = if cfg.fdm {
        walk.clone()
    } else {
        diff(
            &walk,
            &arange(ix0 + 6.0, ix1 - 4.0, 2.4)
                .into_iter()
                .map(|x| bx(x - g / 2.0, x + g / 2.0, iy1 - 4.0, iy1 + 1.0, zw + cfg.fdm_min(1.0, 1.2) - 0.3, zw + 2.0))
                .collect::<Vec<_>>(),
        )
    };
    let posts = arange(ix0 + 4.6, ix1 - 3.9, 7.0)
        .into_iter()
        .map(|x| bx(x - 0.6, x + 0.6, iy1 - 3.4, iy1 - 2.2, zf - 0.1, zw + 0.05))
        .collect::<Vec<_>>();
    let rail = bx(ix0 + 4.0, ix1 - 4.0, iy1 - 3.6, iy1 - 3.6 + cfg.fdm_min(0.8, 1.2), zw + 5.6 - cfg.fdm_min(0.8, 1.2), zw + 5.6);
    let rposts = arange(ix0 + 4.4, ix1 - 3.9, 5.0)
        .into_iter()
        .map(|x| {
            bx(x - cfg.fdm_min(0.4, 0.6), x + cfg.fdm_min(0.4, 0.6), iy1 - 3.6, iy1 - 3.6 + cfg.fdm_min(0.8, 1.2), zw, zw + 5.0)
        })
        .collect::<Vec<_>>();
    parts.extend([walk, rail]);
    parts.extend(posts);
    parts.extend(rposts);
    let lx = ix1 - 3.0;
    let rails = [-1.0, 1.0]
        .into_iter()
        .map(|s| rod(v(lx + s * 1.4, iy1 - 10.0, zf - 0.1), v(lx + s * 1.4, iy1 - 4.0, zw + 1.0), 0.5, 8))
        .collect::<Vec<_>>();
    let mut rungs: Vec<Manifold> = Vec::new();
    for k in 1..6 {
        let f = k as f64 / 6.0;
        let (yy, zz) = (iy1 - 10.0 + 6.0 * f, zf + (zw + 1.0 - zf) * f);
        rungs.push(cyl_x(yy, zz, if !cfg.fdm { 0.45 } else { 0.55 }, lx - 1.6, lx + 1.6, 10));
    }
    parts.extend(rails);
    parts.extend(rungs);
    // second ladder at the left end of the walkway
    let lx2 = ix0 + 4.6;
    for s in [-1.0, 1.0] {
        parts.push(rod(v(lx2 + s * 1.4, iy1 - 10.0, zf - 0.1), v(lx2 + s * 1.4, iy1 - 4.0, zw + 1.0), 0.5, 8));
    }
    for k in 1..6 {
        let f = k as f64 / 6.0;
        parts.push(cyl_x(
            iy1 - 10.0 + 6.0 * f,
            zf + (zw + 1.0 - zf) * f,
            if !cfg.fdm { 0.45 } else { 0.55 },
            lx2 - 1.6,
            lx2 + 1.6,
            10,
        ));
    }
    // rice steaming: brick stove with a steamer, a koji tray rack and straw rice bales by the stove
    parts.push(steamer(cfg, 7.0, iy0 + 3.75, zf));
    parts.push(koji_rack(cfg, 13.0, 19.0, iy0 + 1.0, iy0 + 6.0, zf));
    parts
        .extend([rice_bale(cfg, 1.2, iy0 + 3.75, zf + 1.4, 1.5, 4.5), rice_bale(cfg, 1.2, iy0 + 3.75, zf + 1.4 + 2.8, 1.5, 4.5)]);
    // pressing box near the front left, cask rack along the right wall, ladle on the middle vat
    parts.push(press(cfg, ix0 + 4.0, iy0 + 3.0, zf));
    let rk = bx(ix1 - 3.6, ix1 + 0.01, iy0 + 1.0, iy0 + 12.0, zf - 0.1, zf + 1.4);
    let chocks = [iy0 + 2.0, iy0 + 11.0]
        .into_iter()
        .map(|y| bx(ix1 - 3.4, ix1 - 0.2, y - 0.5, y + 0.5, zf + 1.3, zf + 2.0))
        .collect::<Vec<_>>();
    let casks = (0..2)
        .map(|k| barrel_lying(cfg, ix1 - 1.8, iy0 + 6.5, zf + 1.4 + 1.5 + k as f64 * 2.6, 1.5, 10.0, "y"))
        .collect::<Vec<_>>();
    parts.push(rk);
    parts.extend(chocks);
    parts.extend(casks);
    parts.push(rod(v(-3.0, vy - 1.0, zf + h + 1.4), v(3.5, vy + 1.0, zf + h + 1.0), cfg.r_haft(0.5), 10));
    parts.push(cyl(-3.4, vy - 1.1, zf + h + 0.8, 1.0, 1.2, cfg.seg(24)));
    union(&parts)
}

/// Straw-wrapped cask standing upright: straw grooves, two rope rings and six rope ties up the side,
/// a lid, and a lettered label panel on the front (-y).
fn straw_cask(cfg: &Cfg, x: f64, y: f64, z0: f64, r: f64, h: f64) -> Manifold {
    let sg = cfg.seg(40);
    let body = &cone(x, y, z0 - 0.1, r * 0.92, r, h / 2.0 + 0.1, sg) + &cone(x, y, z0 + h / 2.0, r, r * 0.92, h / 2.0, sg);
    let g = cfg.pick(0.3, 0.6);
    let ng = (if !cfg.fdm { 28 } else { 14 }) as usize;
    let body = diff(
        &body,
        &[
            linspace_open(0.0, 2.0 * PI, ng)
                .map(|a| {
                    rod(
                        v(x + (r * 0.92 + 0.1) * a.cos(), y + (r * 0.92 + 0.1) * a.sin(), z0 + 0.4),
                        v(x + (r + 0.1) * a.cos(), y + (r + 0.1) * a.sin(), z0 + h / 2.0),
                        g / 2.0,
                        6,
                    )
                })
                .collect::<Vec<_>>(),
            linspace_open(0.0, 2.0 * PI, ng)
                .map(|a| {
                    rod(
                        v(x + (r + 0.1) * a.cos(), y + (r + 0.1) * a.sin(), z0 + h / 2.0),
                        v(x + (r * 0.92 + 0.1) * a.cos(), y + (r * 0.92 + 0.1) * a.sin(), z0 + h - 0.4),
                        g / 2.0,
                        6,
                    )
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let rr = cfg.pick(0.3, 0.45);
    let rings =
        [z0 + 0.7, z0 + h - 1.5].into_iter().map(|z| cyl(x, y, z, r * 0.94 + rr, cfg.fdm_min(0.6, 1.0), sg)).collect::<Vec<_>>();
    let mut ties: Vec<Manifold> = Vec::new();
    for a in linspace_open(0.0, 2.0 * PI, 6).map(|x| x + (PI / 6.0)) {
        let (c, s) = (a.cos(), a.sin());
        ties.extend([
            rod(v(x + r * 0.94 * c, y + r * 0.94 * s, z0 + 1.0), v(x + r * c, y + r * s, z0 + h / 2.0), rr, 8),
            rod(v(x + r * c, y + r * s, z0 + h / 2.0), v(x + r * 0.94 * c, y + r * 0.94 * s, z0 + h - 1.2), rr, 8),
        ]);
    }
    let lid = cyl(x, y, z0 + h - 0.05, r * 0.85, cfg.fdm_min(0.6, 1.0), sg);
    let label = &cyl(x, y, z0 + 2.0, r + 0.25, h - 4.0, sg) ^ &bx(x - 1.5, x + 1.5, y - r - 1.0, y, z0 + 2.0, z0 + h - 2.0);
    let marks = glyphs(cfg, x - 1.1, x + 1.1, z0 + 2.4, z0 + h - 2.4, y - r - 0.25, cfg.choose(2, 1));
    union(&[vec![body, lid, label, marks], rings, ties].concat())
}

fn walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (w, d) = (W, D);
    let za_ = za(cfg);
    let plate = &bx(-HX, HX, -HY, HY, 0.0, za_) - &pits(cfg, -HX + 0.5, HX - 0.5, -HY + 0.5, HY - 0.5, za_, rng, 0.12);
    let zf0 = za_ + 2.0 - FLOOR;
    let footing = bx(-w / 2.0 - 0.7, w / 2.0 + 0.7, -d / 2.0 - 0.7, d / 2.0 + 0.7, 0.4, za_ + 2.0).translate(CX, CY, 0.0);
    let mut body = shell(w, d, HW, T, FLOOR, 0.0);
    let door = bx(DU - DW / 2.0, DU + DW / 2.0, -0.1, T + 0.1, FLOOR, FLOOR + 31.0);
    let wins = vec![
        ("front", vec![[12.0, 10.0]]),
        ("back", vec![[-16.0, 8.0], [16.0, 8.0]]),
        ("left", vec![[0.0, 8.0]]),
        ("right", vec![[0.0, 8.0]]),
    ];
    let mut adds: Vec<Manifold> = Vec::new();
    for face in ["front", "right", "back", "left"] {
        let l = if matches!(face, "front" | "back") { w } else { d };
        let mut cuts = face_ops(&wins, face)
            .iter()
            .copied()
            .map(|[u_, ww]| bx(u_ - ww / 2.0, u_ + ww / 2.0, -0.1, T + 0.1, 26.0, 33.0))
            .collect::<Vec<_>>();
        if face == "front" {
            cuts.push(door.clone());
        }
        for c in &cuts {
            body = &body - &on_face(c, face, w, d);
        }
        let mut band = board_band(cfg, l, FLOOR, ZB);
        if face == "front" {
            band = &band - &bx(DU - DW / 2.0 - 1.3, DU + DW / 2.0 + 1.3, -5.0, 5.0, 0.0, ZB + 3.0);
        }
        adds.push(on_face(&band, face, w, d));
        adds.push(on_face(
            &plaster_timber_texture(cfg, l, ZB + cfg.fdm_min(1.0, 1.2), HW, &cuts, 9.7, 0.6, true, 0.45),
            face,
            w,
            d,
        ));
        // framed sign board under the side window, with raised abstract marks and a small cap
        if matches!(face, "left" | "right") {
            let bf = -cfg.pick(1.0, 1.4);
            let fw = cfg.fdm_min(0.6, 1.0);
            let mut sign = vec![
                bx(-6.0, 6.0, bf, 0.05, 15.0, 22.0),
                &bx(-6.0, 6.0, bf - 0.4, bf + 0.05, 15.0, 22.0)
                    - &bx(-6.0 + fw, 6.0 - fw, bf - 1.0, bf + 1.0, 15.0 + fw, 22.0 - fw),
                bx(-6.6, 6.6, bf - 0.9, 0.05, 22.0, 22.0 + cfg.fdm_min(0.8, 1.2)),
            ];
            for u_ in [-3.6, 0.0, 3.6] {
                sign.push(glyphs(cfg, u_ - 1.2, u_ + 1.2, 16.0, 21.0, bf, cfg.choose(2, 1)));
            }
            adds.push(on_face(&union(&sign), face, w, d));
        }
        for [u_, ww] in face_ops(&wins, face).iter().copied() {
            let fr = &bx(u_ - ww / 2.0 - 1.0, u_ + ww / 2.0 + 1.0, -cfg.fdm_min(0.8, 1.2), 0.05, 25.0, 34.0)
                - &bx(u_ - ww / 2.0, u_ + ww / 2.0, -2.0, 1.0, 26.0, 33.0);
            adds.extend([on_face(&lattice_screen(cfg, u_, 26.0, ww, 7.0, T), face, w, d), on_face(&fr, face, w, d)]);
        }
    }
    let bw = cfg.pick(1.6, 1.8);
    let mut front = vec![bx(DU - DW / 2.0 - 1.4, DU + DW / 2.0 + 1.4, -0.9, T, FLOOR + 31.0, FLOOR + 33.6)];
    for s in [-1.0, 1.0] {
        front.push(bx(
            DU + s * (DW / 2.0 + bw / 2.0) - bw / 2.0 - 0.2,
            DU + s * (DW / 2.0 + bw / 2.0) + bw / 2.0 + 0.2,
            -0.9,
            T,
            FLOOR,
            FLOOR + 31.1,
        ));
    }
    front.push(sliding_door(cfg, DU + DW / 2.0 + 2.0, DU + DW / 2.0 + 2.0 + DW, FLOOR + 0.2, FLOOR + 30.8));
    // cedar ball on a bracket arm to the left of the entrance
    let bx_ = DU - DW / 2.0 - 6.0;
    let arm = bx(bx_ - 0.6, bx_ + 0.6, -7.0, 0.05, FLOOR + 34.0, FLOOR + 35.2);
    let brace = rod(v(bx_, -0.2, FLOOR + 30.0), v(bx_, -5.0, FLOOR + 34.2), cfg.r_haft(0.5), 10);
    let cord = cyl(bx_, -6.0, FLOOR + 30.6, cfg.r_haft(0.45), 3.6, 10);
    let ball = cedar_ball(cfg, bx_, -6.0, FLOOR + 26.8, 4.0, rng);
    front.extend([arm, brace, cord, ball]);
    adds.push(on_face(&union(&front), "front", w, d));
    let body = union(&[vec![body], adds].concat());
    let body = &body - &pits(cfg, -w / 2.0 + T + 13.0, w / 2.0 - T - 4.0, -d / 2.0 + T, -d / 2.0 + T + 6.0, FLOOR, rng, 0.15);
    let body = union(&[body, interior(cfg)]);
    let hall = body.translate(CX, CY, zf0);
    let yf = CY - d / 2.0;
    // stacked barrels on chocks in the yard, right of the entrance
    let (sx, sy, r, l) = (13.0, yf - 7.0, 2.4, 9.0);
    let mut yard = vec![
        bx(sx - 2.0 * r - 1.0, sx + 2.0 * r + 1.0, sy - l / 2.0 + 1.0, sy - l / 2.0 + 2.2, 0.0, za_ + 0.9),
        bx(sx - 2.0 * r - 1.0, sx + 2.0 * r + 1.0, sy + l / 2.0 - 2.2, sy + l / 2.0 - 1.0, 0.0, za_ + 0.9),
    ];
    let zc = za_ + 0.5 + r;
    for i in 0..3 {
        yard.push(barrel_lying(cfg, sx + (i as f64 - 1.0) * (2.0 * r - 0.4), sy, zc, r, l, "y"));
    }
    for i in 0..2 {
        yard.push(barrel_lying(cfg, sx + (i as f64 - 0.5) * (2.0 * r - 0.4), sy, zc + r * 1.6, r, l, "y"));
    }
    yard.push(barrel_lying(cfg, sx, sy, zc + 2.0 * r * 1.6, r, l, "y"));
    yard.extend([
        straw_cask(cfg, 27.0, yf - 4.0, za_, 2.6, 7.0),
        straw_cask(cfg, 31.5, yf - 6.5, za_, 2.6, 7.0),
        straw_cask(cfg, 34.2, yf - 1.9, za_, 2.3, 6.2),
    ]);
    // handcart on the left: bed, two wheels, handles
    let (cx0, cy0) = (-30.0, yf - 6.5);
    let bed = bx(cx0 - 4.0, cx0 + 4.0, cy0 - 3.0, cy0 + 3.0, 4.0, 5.2);
    let sides = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(cx0 - 4.0, cx0 + 4.0, cy0 + s * 3.0 - 0.6, cy0 + s * 3.0 + 0.6, 4.0, 6.4))
        .collect::<Vec<_>>();
    let wheels = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            &(&cyl_y(cx0, 3.4, 3.4, cy0 + s * 3.6 - 0.7, cy0 + s * 3.6 + 0.7, cfg.seg(48))
                - &cyl_y(cx0, 3.4, 2.4, cy0 + s * 3.6 - 1.0, cy0 + s * 3.6 + 1.0, cfg.seg(48)))
                + &cyl_y(cx0, 3.4, 0.9, cy0 + s * 3.6 - 0.7, cy0 + s * 3.6 + 0.7, cfg.seg(48))
        })
        .collect::<Vec<_>>();
    let spokes = {
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for a in [0.3, 0.3 + PI / 2.0] {
                list.push(rod(
                    v(cx0 + 2.9 * a.cos(), cy0 + s * 3.6, 3.4 + 2.9 * a.sin()),
                    v(cx0 - 2.9 * a.cos(), cy0 + s * 3.6, 3.4 - 2.9 * a.sin()),
                    0.5,
                    8,
                ));
            }
        }
        list
    };
    let axle = cyl_y(cx0, 3.4, 0.8, cy0 - 3.0, cy0 + 3.0, cfg.seg(48));
    let handles = [-1.0, 1.0]
        .into_iter()
        .map(|s| rod(v(cx0 + 4.0, cy0 + s * 2.4, 4.6), v(cx0 + 9.0, cy0 + s * 2.4, 0.9), 0.6, 8))
        .collect::<Vec<_>>();
    let foot = bx(cx0 + 8.2, cx0 + 9.4, cy0 - 3.0, cy0 + 3.0, 0.0, 1.2);
    let sack = sphere(1.0, 24).scale(3.0, 2.2, 1.6).translate(cx0, cy0, 5.8);
    let cart = union(&[vec![bed, axle, foot, sack], sides, wheels, spokes, handles].concat());
    union(&[vec![plate, footing, hall, cart], yard].concat())
}

fn roof(cfg: &Cfg) -> Manifold {
    let zt = za(cfg) + 2.0 - FLOOR + HW;
    let (roof, info) = hip_roof(cfg, W, D, zt, "tile", Some(8.0), OE, 0.5, 1.5, 1.6, 1.8, None, T, 3.0, Some(2.0), DRESS);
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
