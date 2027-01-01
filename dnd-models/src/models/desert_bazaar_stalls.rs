//! Bazaar Stall Row (3x1). Pieces: three interchangeable stall segments (rugs, pots, spices), each on
//! its own 1x1 sand plate with identical plain party walls so they butt together in any order (or repeat),
//! and a flat roof lid for each.
use crate::kits::desert::{
    arch, basket, dome, hatch, lid_slab, lip, open_sack, parapet, prism_yz, rbox, rug_roll, rug_stack, shelf, spout, vigas,
    wall_rug, FR,
};
use crate::kits::forest::{lantern, sack};
use crate::kits::mountain::face_xf;
use crate::kits::village::{arange, bx, cyl, cyl_x, cyl_y, diff, jar, sphere, union, G, T};
use crate::kits::village_masonry::brick_patches;
use crate::kits::village_props::walks_rope;
use crate::kits::village_terrain::sand_plate;
use crate::kits::village_walls::{opening_cut, opening_dress};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// stall wall block half-width and y range
const SY1: f64 = 12.0;
/// sand plate top
const PH: f64 = 2.0;
/// stall wall block half-width and y range
const SY0: f64 = -4.5;
/// stall wall block half-width and y range
const SX: f64 = 12.3;
const ZW_S: f64 = 42.0;
/// rounded wall-corner radius
const RC: f64 = 1.5;
/// parapet height above the slab
const PAR: f64 = 3.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(275);
    let mut out = vec![];
    for (k, (kind, stall, roof, cx)) in [
        ("rugs", "stall_rugs", "roof_rugs", -G),
        ("pots", "stall_pots", "roof_pots", 0.0),
        ("spices", "stall_spices", "roof_spices", G),
    ]
    .into_iter()
    .enumerate()
    {
        out.push((stall, stall_segment(cfg, kind, &mut rng).translate(cx, 0.0, 0.0)));
        out.push((roof, stall_roof(cfg, k as f64).translate(cx, 0.0, 0.0)));
    }
    Ok(Built { pieces: out, info: Vec::new() })
}

fn stall_goods(cfg: &Cfg, kind: &str) -> (Manifold, Vec<[f64; 3]>) {
    // back wall inner face
    let yi1 = SY1 - T;
    let mut g: Vec<Manifold> = Vec::new();
    let mut keep = vec![[-10.6, -9.6, 1.6], [10.6, -9.6, 1.6]];
    if kind == "rugs" {
        g.push(wall_rug(cfg, 0.0, yi1, PH + 9.0, 12.0, 16.0, -1.0));
        for [x, y, h] in [[-8.0, 7.8, 15.0], [-8.2, 4.6, 12.0], [-5.0, 8.0, 13.0]] {
            g.push(rug_roll(cfg, x, y, PH - 0.1, 1.4, h));
        }
        g.push(rug_stack(cfg, 5.5, 5.8, PH - 0.1, 6.5, 4.4, 4));
        let rug = bx(-7.0, 5.0, -11.8, -6.0, PH - 0.2, PH + 0.5);
        let brd = &bx(-7.0, 5.0, -11.8, -6.0, PH + 0.4, PH + 0.8) - &bx(-5.8, 3.8, -10.6, -7.2, PH, PH + 2.0);
        g.extend([rug, brd, rug_stack(cfg, 8.0, -8.0, PH - 0.1, 4.0, 3.0, 2)]);
        keep.extend([[-1.0, -8.9, 7.2], [8.0, -8.0, 3.2]]);
    } else if kind == "pots" {
        g.push(shelf(-8.0, 8.0, yi1, PH + 15.0, -1.0, 3.0));
        for [x, r, h] in [[-6.0, 1.2, 3.6], [-2.2, 1.0, 3.0], [1.6, 1.3, 4.0], [5.6, 1.1, 3.2]] {
            g.push(jar(cfg, x, yi1 - 1.6, PH + 15.8, r, h, false));
        }
        for (x, y, r, h, hd) in
            [(-6.5, 3.6, 2.2, 7.0, false), (-2.4, 6.8, 1.8, 6.0, false), (5.0, 5.0, 2.4, 8.0, true), (6.6, 0.0, 1.5, 4.5, false)]
        {
            g.push(jar(cfg, x, y, PH - 0.1, r, h, hd));
        }
        let out = [
            (-6.5, -8.6, 1.7, 5.0, false),
            (-2.6, -9.4, 2.0, 6.5, false),
            (1.4, -8.0, 1.5, 4.5, true),
            (6.0, -9.0, 1.8, 5.5, false),
        ];
        for (x, y, r, h, hd) in out {
            g.push(jar(cfg, x, y, PH - 0.1, r, h, hd));
            keep.push([x, y, r + 0.8]);
        }
    } else {
        // spices
        g.push(bx(-8.5, 8.5, 5.6, yi1 + 0.3, PH - 0.1, PH + 9.0));
        g.push(bx(-8.9, 8.9, 5.2, yi1 + 0.3, PH + 9.8 - cfg.fdm_min(0.8, 1.0), PH + 9.8));
        for x in [-6.0, -2.0, 2.0, 6.0] {
            g.push(basket(cfg, x, 7.6, PH + 9.7, 1.7, 1.4, true));
        }
        g.push(bx(-8.0, 4.0, -10.6, -6.4, PH - 0.1, PH + 3.4));
        // FDM baskets grow to r 1.9: keep 0.2 mm apart
        for x in cfg.choose([-5.8, -2.0, 1.8], [-6.0, -2.0, 2.0]) {
            g.push(basket(cfg, x, -8.5, PH + 3.3, 1.6, 1.4, true));
        }
        g.extend([
            open_sack(cfg, 7.0, -7.4, PH - 0.1, 1.9, 3.6),
            open_sack(cfg, -6.0, 2.0, PH - 0.1, 1.8, 3.4),
            open_sack(cfg, -2.0, 3.2, PH - 0.1, 1.6, 3.0),
            sack(cfg, 5.5, 2.5, PH - 0.1),
        ]);
        // string of dried peppers hung across the arch head
        g.push(walks_rope(cfg, [-6.5, SY0 + 1.2, PH + 24.0], [6.5, SY0 + 1.2, PH + 24.0], 2.0, cfg.r_haft(0.45), 2.5));
        for k in 1..6 {
            let tt = k as f64 / 6.0;
            let xx = -6.5 + 13.0 * tt;
            let zz = PH + 24.0 - 2.0 * 4.0 * tt * (1.0 - tt);
            g.push(sphere(1.0, cfg.seg(12)).scale(0.7, 0.7, 1.4).translate(xx, SY0 + 1.2, zz - 1.3));
        }
        keep.extend([[-2.0, -8.5, 7.0], [7.0, -7.4, 2.6]]);
    }
    (union(&g), keep)
}

fn stall_walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let bx_ = [-SX, SX, SY0, SY1];
    let sh = &rbox(cfg, -SX, SX, SY0, SY1, PH - 0.3, ZW_S, RC) - &bx(-SX + T, SX - T, SY0 + T, SY1 - T, PH - 0.1, ZW_S + 1.0);
    let a = arch(0.0, PH, 17.0, 30.0);
    let cuts = vec![face_xf(&opening_cut(cfg, &a, T), "front", bx_[0], bx_[1], bx_[2], bx_[3])];
    let adds = vec![
        face_xf(&opening_dress(cfg, &a, "adobe", T), "front", bx_[0], bx_[1], bx_[2], bx_[3]),
        face_xf(&vigas(cfg, &[-7.0, 0.0, 7.0], 40.5, 2.0, T, 1.0), "front", bx_[0], bx_[1], bx_[2], bx_[3]),
        face_xf(&brick_patches(cfg, 2.0 * SX - 4.0, PH + 2.0, ZW_S - 2.0, rng, 3, &[]), "back", bx_[0], bx_[1], bx_[2], bx_[3]),
        face_xf(&vigas(cfg, &[-7.0, 0.0, 7.0], 40.5, 0.5, T, 1.0), "back", bx_[0], bx_[1], bx_[2], bx_[3]),
    ];
    let walls = diff(&union(&[vec![sh], adds].concat()), &cuts);
    let walls = &walls + &lip(cfg, -SX + T, SX - T, SY0 + T, SY1 - T, ZW_S, 0.0);
    let lamp = lantern(cfg, 0.0, SY0 + 1.2, PH + 30.3, 1.3, 3.4, 3.0);
    union(&[walls, lamp])
}

fn stall_awning(cfg: &Cfg) -> Manifold {
    let t = cfg.pick(1.0, 1.2);
    let tv = t * 2.0_f64.sqrt();
    let (ya, za, yb) = (SY0 + 0.1, 38.6, -11.0);
    let zb = za - (ya - yb);
    let body = prism_yz(&[[ya, za], [yb, zb], [yb, zb - tv], [ya, za - tv]], -11.6, 11.6);
    let n = vec![-1.0, 1.0].into_iter().map(|x| x / 2.0_f64.sqrt()).collect::<Vec<_>>();
    let mut ribs: Vec<Manifold> = Vec::new();
    for x in arange(-10.2, 10.3, 3.4) {
        let p = 0.3;
        ribs.push(prism_yz(
            &[[ya, za - 0.1], [yb, zb - 0.1], [yb + n[0] * p, zb + n[1] * p], [ya + n[0] * p, za + n[1] * p]],
            x - 0.8,
            x + 0.8,
        ));
    }
    let val = bx(-11.6, 11.6, yb, yb + t, 29.6, zb);
    let sc = arange(-10.1, 10.2, 3.37)
        .into_iter()
        .map(|x| cyl_y(x, 29.4, 1.2, yb - 1.0, yb + t + 1.0, cfg.seg(24)))
        .collect::<Vec<_>>();
    let val = diff(&val, &sc);
    let mut poles: Vec<Manifold> = Vec::new();
    for x in [-10.6, 10.6] {
        let yp = -9.6;
        let ztop = za - tv - (ya - yp) + 0.6;
        poles.push(cyl(x, yp, PH - 0.2, 0.75, ztop - PH + 0.2, cfg.seg(20)));
        poles.push(sphere(0.95, cfg.seg(16)).translate(x, yp, za - (ya - yp) + 0.5));
    }
    let lamp_z = za - tv - (ya - -7.5) + 0.2;
    let lamp = lantern(cfg, 0.0, -7.5, lamp_z, 1.2, 3.2, 2.0);
    union(&[vec![body], ribs, vec![val], poles, vec![lamp]].concat())
}

fn stall_segment(cfg: &Cfg, kind: &str, rng: &mut Rng) -> Manifold {
    let (goods, keep) = stall_goods(cfg, kind);
    let plate = sand_plate(cfg, -12.65, 12.65, -12.65, 12.65, rng, &keep, &[[-11.6, 11.6, -11.6, SY0 - 0.6]], 2.4);
    let seg = union(&[plate, stall_walls(cfg, rng), stall_awning(cfg), goods]);
    &seg ^ &bx(-12.65, 12.65, -12.65, 12.65, -1.0, 200.0)
}

fn stall_roof(cfg: &Cfg, k: f64) -> Manifold {
    let inner = [-SX + T, SX - T, SY0 + T, SY1 - T];
    let slab = lid_slab(cfg, -SX, SX, SY0, SY1, ZW_S, inner, RC);
    let zt = ZW_S + FR;
    let par = parapet(cfg, -SX, SX, SY0, SY1, zt, &["front", "right", "back", "left"], PAR, RC);
    let mut parts = vec![slab, par, spout(cfg, 4.0, SY0 + 0.4, zt + 0.3, -90.0, 2.6)];
    if k == 1.0 {
        parts.push(dome(cfg, 0.0, 4.0, zt - 0.1, 5.0, 1.6));
        // potter's stock set out on the roof beside the dome
        parts.extend([
            jar(cfg, -7.5, 0.0, zt - 0.1, 1.6, 4.6, false),
            jar(cfg, -7.5, 6.0, zt - 0.1, 1.4, 4.0, true),
            jar(cfg, 7.5, 1.0, zt - 0.1, 1.5, 4.4, false),
            sack(cfg, 7.5, 7.0, zt - 0.1),
        ]);
    } else if k == 0.0 {
        parts.push(hatch(cfg, -3.5, 4.0, zt, 7.0, 7.0));
        // rolled carpet, water jars and a sack stored on the roof
        parts.push(cyl_x(8.0, zt + 1.3, 1.3, 2.5, 8.5, cfg.seg(24)));
        // first jar at y -0.3: at y 0 its handle (FDM r 0.5) was tangent to the open hatch leaf (y 0.5) (#511)
        parts.extend([
            jar(cfg, 4.0, -0.3, zt - 0.1, 1.5, 4.2, true),
            jar(cfg, 7.6, 0.4, zt - 0.1, 1.3, 3.6, false),
            sack(cfg, -7.0, -0.6, zt - 0.1),
        ]);
    } else {
        parts.push(hatch(cfg, -3.5, 4.0, zt, 7.0, 7.0));
        // spices drying on a mat in the sun
        parts.push(bx(1.5, 10.0, -1.6, 9.6, zt - 0.1, zt + 0.5));
        for [x, y] in [[3.8, 0.6], [7.8, 0.6], [3.8, 4.6], [7.8, 4.6], [5.8, 8.0]] {
            parts.push(basket(cfg, x, y, zt + 0.4, 1.9, 1.2, true));
        }
    }
    union(&parts)
}
