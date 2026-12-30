//! Camp Kitchen (2x1, one piece): cauldron, spit, bread griddle, water skins, chopping log, firewood, bread table and
//! a leather bucket.
//!
//! Detail pass (#2589): the cook has stepped out and the marmots have moved in. One sits on the stack of flatbreads and
//! eats one, one stands lookout on the firewood and one is head first in the bucket.
use crate::geom::{linspace, v, V3};
use crate::kits::steppe::{grass_plate, GP};
use crate::kits::steppe_camp::{
    bowl, bucket, ell, hearth_ring, horses_clip, horses_lashing, horses_ring, horses_rope, low_table, post,
};
use crate::kits::village::{arange, bx, cone, cyl, cyl_x, hull, rod, sphere, union, G};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::JoinType;
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(186);
    let (hx, hy) = (G, G / 2.0);
    let z = GP;
    let mut items = vec![
        cauldron(cfg, -8.2, 1.6, z, &mut rng),
        spit(cfg, 4.2, 20.0, 4.6, z, &mut rng),
        griddle(cfg, -19.7, -6.8, z),
        skin_rack(cfg, -23.2, -13.6, 9.6, z, 14.6),
        chop_log(cfg, 3.4, -7.2, z, &mut rng),
        firewood(11.4, -7.6, z, 6.4, &mut rng, 4),
        // lookout on the woodpile, sunk a little between the two top logs
        lookout_marmot(cfg).rotate(0.0, 0.0, 20.0).translate(11.4, -7.6, z + 4.9),
    ];
    items.push(low_table(cfg, 20.2, -7.6, z, 6.6, 5.6, 3.2, 0.0));
    let zt = z + 3.2;
    let bt = cfg.pick(0.75, 1.0);
    // stacked flatbreads
    for k in 0..4 {
        items.push(cyl(
            18.9 + rng.uniform(-0.2, 0.2),
            -7.0 + rng.uniform(-0.2, 0.2),
            zt - 0.1 + k as f64 * bt,
            1.5 - 0.06 * k as f64,
            bt + 0.1,
            20,
        ));
    }
    items.extend([bowl(cfg, 22.0, -8.8, zt, 1.0, 0.8), bowl(cfg, 21.9, -6.4, zt, 0.9, 0.8)]);
    // the thief on the stack of flatbreads
    items.push(eating_marmot(cfg).rotate(0.0, 0.0, -15.0).translate(18.9, -7.0, zt + 4.0 * bt - 0.15));
    items.push(raided_bucket(cfg, -12.6, -9.0, z, 1.5, 2.8));
    let allm = union(&items);
    // keep the tufts and stones off everything standing on the grass
    let foot = Manifold::extrude(
        &(&allm.slice_to_cross_section(z + 0.3).offset(0.9, JoinType::Round, 2.0, 0)
            + &allm.slice_to_cross_section(z + 1.5).offset(0.6, JoinType::Round, 2.0, 0)),
        30.0,
    )
    .translate(0.0, 0.0, -1.0);
    let plate = grass_plate(cfg, hx, hy, &mut rng, &foot, 12, 1, &[[-6.6, -8.8, 4.6, 2.4]], &[]);
    Ok(Built { pieces: vec![("base", horses_clip(&union(&[plate, allm]), hx, hy))], info: Vec::new() })
}

/// Large cauldron hung on a chain hook from a three-legged pole tripod over a ring of hearth stones:
/// a round-bellied pot with a rolled rim, rivet band, two ears, a bail, stew with lumps and a ladle.
fn cauldron(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let mut parts = vec![hearth_ring(cfg, x, y, z, 4.2, rng, 11)];
    let lr = cfg.r_haft(cfg.pick(0.7, 0.8));
    let apex = v(x, y, z + 20.0);
    for a in [90.0_f64, 210.0, 330.0] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let foot = apex + d * 7.6 - v(0.0, 0.0, 20.4);
        parts.push(rod(foot, apex + (apex - foot) * 0.09, lr, 12));
    }
    parts.push(ell(cfg, apex, v(1.5, 1.5, 1.3), 16));
    // logs under the pot
    for a in [15.0_f64, 135.0, 255.0] {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        parts.push(rod(v(x + 3.6 * c, y + 3.6 * s, z + 0.7), v(x + 0.3 * c, y + 0.3 * s, z + 1.7), cfg.pick(0.7, 0.8), 10));
    }
    // flames licking the pot
    for k in 0..5 {
        let a = 2.0 * PI * k as f64 / 5.0 + 0.3;
        let (px, py) = (x + 1.5 * a.cos(), y + 1.5 * a.sin());
        parts.push(hull(&[
            ell(cfg, v(px, py, z + 0.8), v(1.0, 1.0, 0.7), 12),
            ell(cfg, v(px + 0.5 * a.cos(), py + 0.5 * a.sin(), z + 4.0), v(0.5, 0.5, 0.6), 10),
        ]));
    }
    let (zc, rp) = (z + 6.6, 3.9);
    let sg = cfg.seg(48);
    let pot = &sphere(rp, sg).scale(1.0, 1.0, 0.88).translate(x, y, zc) ^ &bx(x - 9.0, x + 9.0, y - 9.0, y + 9.0, 0.0, zc + 1.7);
    let zrim = zc + 1.7;
    let ro = rp * (1.0 - (1.7 / (rp * 0.88)).powi(2)).sqrt();
    let pot = &(&pot + &cone(x, y, zrim - 0.1, ro + 0.05, ro + 0.6, 0.9, sg)) + &cyl(x, y, zrim + 0.7, ro + 0.6, 0.6, sg);
    let w = cfg.pick(0.9, 1.2);
    let zs = zrim + 0.2;
    let pot = &pot - &cyl(x, y, zs, ro + 0.6 - w, 3.0, sg);
    parts.extend([pot, cyl(x, y, zc - 0.4, rp + 0.3, cfg.pick(0.8, 1.2), sg)]);
    for k in 0..8 {
        let a = 2.0 * PI * (k as f64 + 0.5) / 8.0;
        parts.push(sphere(cfg.pick(0.45, 0.6), 10).translate(x + (rp + 0.3) * a.cos(), y + (rp + 0.3) * a.sin(), zc));
    }
    // lumps in the stew
    for _ in 0..6 {
        let (a, f) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.2, 1.6));
        parts.push(ell(cfg, v(x + f * a.cos(), y + f * a.sin(), zs), v(0.65, 0.55, 0.5), 10));
    }
    let hr = cfg.r_haft(0.45);
    let top = zrim + 5.6;
    let bail = linspace(0.0, PI, 13)
        .map(|t| v(x + (ro + 0.4) * t.cos(), y, zrim + 0.8 + (top - zrim - 0.8) * t.sin()))
        .collect::<Vec<_>>();
    parts.push(horses_rope(&bail, hr, false));
    for sx in [-1.0, 1.0] {
        parts.push(ell(cfg, v(x + sx * (ro + 0.4), y, zrim + 0.8), v(0.9, 0.9, 0.9), 12));
    }
    // hook rod and its links
    parts.push(rod(v(x, y, top - 0.3), apex, hr, 10));
    for zz in arange(top + 0.8, apex[2] - 1.4, 1.9) {
        parts.push(ell(cfg, v(x, y, zz), v(0.8, 0.8, 0.95), 12));
    }
    // ladle handle
    parts.push(rod(v(x - 0.9, y - 0.8, zs - 0.3), v(x - 3.6, y - 3.0, zrim + 4.8), cfg.pick(0.45, 0.55), 10));
    parts.push(ell(cfg, v(x - 3.6, y - 3.0, zrim + 4.8), v(0.7, 0.7, 0.7), 10));
    union(&parts)
}

/// Spit on two forked posts over a long stone hearth: a trussed carcass with haunches, ribs and tied
/// legs, and a crank handle.
fn spit(cfg: &Cfg, x0: f64, x1: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let zs = z + 9.6;
    let pr = cfg.r_haft(cfg.pick(0.7, 0.8));
    let mut parts: Vec<Manifold> = Vec::new();
    for x in [x0, x1] {
        parts.extend([post(cfg, x, y, z, zs - z - 0.9, pr, false), horses_lashing(cfg, x, y, zs - 1.7, pr, 2)]);
        for sy in [-1.0, 1.0] {
            parts.push(rod(v(x, y, zs - 1.3), v(x, y + sy * 1.4, zs + 1.3), pr * 0.85, 10));
        }
    }
    let sr = cfg.pick(0.5, 0.6);
    parts.push(cyl_x(y, zs, sr, x0 - 1.6, x1 + 1.4, 12));
    parts.extend([
        rod(v(x1 + 1.4, y, zs), v(x1 + 1.4, y, zs - 2.6), sr, 10),
        rod(v(x1 + 1.4, y, zs - 2.6), v(x1 + 3.0, y, zs - 2.6), sr, 10),
    ]);
    for zz in [zs, zs - 2.6] {
        parts.push(sphere(sr, 10).translate(x1 + 1.4, y, zz));
    }
    let xc = (x0 + x1) / 2.0;
    let mut body = vec![
        ell(cfg, v(xc - 1.8, y, zs - 0.1), v(3.0, 2.0, 2.05), 32),
        ell(cfg, v(xc + 0.9, y, zs - 0.1), v(2.8, 1.7, 1.75), 32),
        ell(cfg, v(xc + 3.0, y, zs - 0.1), v(1.9, 2.0, 1.9), 28),
        ell(cfg, v(xc - 4.6, y, zs + 0.1), v(1.4, 1.0, 1.0), 20),
    ];
    // ribs
    for k in 0..4 {
        let xr = xc - 3.0 + 1.25 * k as f64;
        let rb = 2.02 * (1.0 - ((xr - xc + 1.8) / 3.0).powi(2)).max(0.1).sqrt();
        body.push(horses_ring(rb, cfg.pick(0.35, 0.5), "x").translate(xr, y, zs - 0.1));
    }
    // haunches and forelegs drawn along the spit
    for sy in [-1.0, 1.0] {
        body.extend([
            ell(cfg, v(xc + 3.0, y + sy * 1.2, zs - 0.5), v(1.7, 1.1, 1.5), 20),
            ell(cfg, v(xc - 3.0, y + sy * 1.3, zs - 0.6), v(1.3, 0.9, 1.3), 20),
        ]);
        body.push(hull(&[
            ell(cfg, v(xc + 4.0, y + sy * 1.2, zs - 0.6), v(0.8, 0.7, 0.8), 12),
            ell(cfg, v(xc + 6.0, y + sy * 0.55, zs - 0.3), v(0.55, 0.5, 0.5), 12),
        ]));
        body.push(hull(&[
            ell(cfg, v(xc - 3.6, y + sy * 1.3, zs - 1.0), v(0.7, 0.65, 0.7), 12),
            ell(cfg, v(xc - 5.6, y + sy * 0.55, zs - 0.6), v(0.52, 0.5, 0.5), 12),
        ]));
    }
    // trussing cords
    for xt in [xc + 5.5, xc - 5.1] {
        body.push(horses_ring(1.05, cfg.pick(0.4, 0.55), "x").translate(xt, y, zs - 0.3));
    }
    parts.extend(body);
    // hearth: stones round a long bed of embers and burning logs
    let (hl, hw) = ((x1 - x0) / 2.0 - 1.9, 2.7);
    parts.push(hull(
        &[-1.0, 1.0].into_iter().map(|sx| cyl(xc + sx * (hl - hw), y, z - 0.1, hw - 0.2, 0.6, 24)).collect::<Vec<_>>(),
    ));
    let n = 16;
    let per = 4.0 * (hl - hw) + 2.0 * PI * hw;
    for k in 0..n {
        let s = per * k as f64 / n as f64;
        let l = 2.0 * (hl - hw);
        let p: [f64; 2];
        if s < l {
            p = [xc - l / 2.0 + s, y - hw];
        } else if s < l + PI * hw {
            let a = -PI / 2.0 + (s - l) / hw;
            p = [xc + l / 2.0 + hw * a.cos(), y + hw * a.sin()];
        } else if s < 2.0 * l + PI * hw {
            p = [xc + l / 2.0 - (s - l - PI * hw), y + hw];
        } else {
            let a = PI / 2.0 + (s - 2.0 * l - PI * hw) / hw;
            p = [xc - l / 2.0 + hw * a.cos(), y + hw * a.sin()];
        }
        let r = rng.uniform(0.95, 1.2);
        parts.push(ell(cfg, v(p[0], p[1], z + 0.25), v(r, r * 0.9, r * 0.8), 12));
    }
    for k in 0..5 {
        let xx = xc - 4.4 + 2.2 * k as f64;
        parts.push(rod(v(xx - 1.4, y - 1.2, z + 0.7), v(xx + 1.2, y + 1.2, z + 1.1), cfg.pick(0.6, 0.7), 10));
    }
    for _ in 0..9 {
        parts.push(ell(cfg, v(xc + rng.uniform(-hl + 2.2, hl - 2.2), y + rng.uniform(-1.4, 1.4), z + 0.5), v(0.8, 0.7, 0.7), 10));
    }
    union(&parts)
}

/// Domed iron bread griddle on three stones over a small fire, with flatbreads baking on it.
fn griddle(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let mut parts = vec![cyl(x, y, z - 0.1, 2.6, 0.5, 24)];
    for a in [30.0_f64, 150.0, 270.0] {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        parts.push(ell(cfg, v(x + 2.5 * c, y + 2.5 * s, z + 1.0), v(1.25, 1.1, 1.7), 14));
    }
    for a in [90.0_f64, 210.0, 330.0] {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        parts.push(rod(v(x + 3.6 * c, y + 3.6 * s, z + 0.45), v(x, y, z + 0.9), cfg.pick(0.6, 0.7), 10));
    }
    let zg = z + 2.3;
    let sg = cfg.seg(40);
    parts.push(cyl(x, y, zg, 3.7, cfg.pick(0.7, 1.0), sg));
    let dome = &ell(cfg, v(x, y, zg + 0.5), v(3.4, 3.4, 1.5), 40) ^ &bx(x - 5.0, x + 5.0, y - 5.0, y + 5.0, zg + 0.3, zg + 5.0);
    parts.push(dome);
    // three flatbreads on the dome
    for [a, f] in [[40.0_f64, 1.5], [165.0, 1.55], [285.0, 1.5]] {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        parts.push(cyl(0.0, 0.0, 0.0, 1.3, cfg.pick(0.7, 1.0), 20).rotate(0.0, 14.0, a).translate(
            x + f * c,
            y + f * s,
            zg + 1.5,
        ));
    }
    for sx in [-1.0, 1.0] {
        parts.push(horses_ring(0.8, cfg.pick(0.4, 0.55), "z").translate(x + sx * 4.2, y, zg + 0.5));
    }
    union(&parts)
}

/// Rack of two forked posts and a pole with two water skins hung by their legs and a drinking gourd.
fn skin_rack(cfg: &Cfg, x0: f64, x1: f64, y: f64, z: f64, h: f64) -> Manifold {
    let pr = cfg.r_haft(cfg.pick(0.65, 0.75));
    let zp = z + h;
    let mut parts: Vec<Manifold> = Vec::new();
    for x in [x0, x1] {
        parts.extend([post(cfg, x, y, z, h - 0.6, pr, false), horses_lashing(cfg, x, y, zp - 1.5, pr, 2)]);
        for sy in [-1.0, 1.0] {
            parts.push(rod(v(x, y, zp - 1.1), v(x, y + sy * 1.2, zp + 1.3), pr * 0.85, 10));
        }
    }
    parts.push(cyl_x(y, zp, pr, x0 - 1.4, x1 + 1.4, 12));
    let cr = cfg.pick(0.42, 0.55);
    let l = x1 - x0;
    for [f, s] in [[0.29, 1.0], [0.72, 0.9]] {
        let x = x0 + f * l;
        let zb = zp - 5.6 * s;
        // belly
        parts.push(ell(cfg, v(x, y, zb), v(2.1 * s, 1.35 * s, 2.7 * s), 28));
        // neck, tied off
        parts.push(hull(&[
            ell(cfg, v(x, y, zb - 2.0 * s), v(1.0, 0.9, 0.8), 14),
            ell(cfg, v(x + 0.3, y, zb - 3.9 * s), v(0.6, 0.6, 0.5), 12),
        ]));
        parts.push(horses_ring(0.75, cr, "z").translate(x + 0.2, y, zb - 3.2 * s));
        // leg stumps and cords
        for sx in [-1.0, 1.0] {
            let q = [x + sx * 1.35 * s, y, zb + 2.3 * s];
            parts.push(hull(&[
                ell(cfg, v(x + sx * 0.9 * s, y, zb + 1.3 * s), v(0.8, 0.8, 0.8), 12),
                ell(cfg, V3(q), v(0.55, 0.55, 0.55), 12),
            ]));
            parts.extend([rod(V3(q), v(q[0], y, zp), cr, 8), horses_ring(pr + cr * 0.5, cr, "x").translate(q[0], y, zp)]);
        }
        // belly seam
        if !cfg.fdm {
            for sy in [-1.0, 1.0] {
                parts.push(horses_rope(
                    &linspace(-1.1, 1.1, 9)
                        .map(|t| v(x, y + sy * 1.35 * s * t.cos(), zb + 2.7 * s * t.sin()))
                        .collect::<Vec<_>>(),
                    0.36,
                    false,
                ));
            }
        }
    }
    union(&parts)
}

/// Chopping log: a barked stump section with growth rings, an axe sunk in it, a joint of meat, and chips.
fn chop_log(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let sg = cfg.seg(32);
    let (r, h) = (2.9, 4.4);
    let mut parts = vec![cyl(x, y, z - 0.3, r, h + 0.3, sg)];
    // bark ribs
    for k in 0..14 {
        let a = 2.0 * PI * k as f64 / 14.0 + rng.uniform(-0.1, 0.1);
        parts.push(cyl(
            x + (r - 0.15) * a.cos(),
            y + (r - 0.15) * a.sin(),
            z - 0.3,
            cfg.pick(0.55, 0.65),
            h - rng.uniform(0.0, 0.5),
            8,
        ));
    }
    let zt = z + h;
    let m = union(&parts);
    let gw = cfg.pick(0.3, 0.6);
    let m = &m
        - &union(
            &cfg.choose(vec![0.9, 1.7], vec![1.4])
                .into_iter()
                .map(|rr| &cyl(x, y, zt - 0.25, rr + gw / 2.0, 2.0, sg) - &cyl(x, y, zt - 1.0, rr - gw / 2.0, 4.0, sg))
                .collect::<Vec<_>>(),
        );
    let mut parts = vec![m];
    // axe: blade edge in the wood, haft rising toward -X
    let e = v(x + 0.7, y + 0.5, zt);
    let bt = cfg.pick(0.35, 0.5);
    let blade = hull(&[
        bx(e[0] - 1.3, e[0] + 1.3, e[1] - bt, e[1] + bt, zt - 0.5, zt - 0.3),
        bx(e[0] - 0.6, e[0] + 0.6, e[1] - bt - 0.2, e[1] + bt + 0.2, zt + 2.0, zt + 2.8),
    ]);
    parts.extend([blade, bx(e[0] - 0.8, e[0] + 0.8, e[1] - 0.85, e[1] + 0.85, zt + 2.0, zt + 3.4)]);
    parts.push(rod(v(e[0] + 0.2, e[1] + 1.1, zt + 2.6), v(e[0] - 0.2, e[1] - 6.6, zt + 4.6), cfg.r_haft(0.5), 12));
    parts.extend([
        ell(cfg, v(x - 1.3, y + 0.9, zt + 0.55), v(1.2, 0.95, 0.9), 16),
        rod(v(x - 1.3, y + 0.9, zt + 0.6), v(x - 2.9, y + 1.9, zt + 1.0), cfg.pick(0.4, 0.55), 8),
        ell(cfg, v(x - 2.9, y + 1.9, zt + 1.0), v(0.65, 0.65, 0.6), 10),
    ]);
    for k in 0..6 {
        let a = 2.0 * PI * (k as f64 + rng.uniform(0.0, 0.6)) / 6.0;
        let f = rng.uniform(3.9, 4.6);
        parts.push(bx(-0.8, 0.8, -0.5, 0.5, 0.0, cfg.pick(0.6, 0.9)).rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(
            x + f * a.cos(),
            y + f * a.sin(),
            z - 0.1,
        ));
    }
    union(&parts)
}

/// Stack of split logs along Y: rows of n, n - 1, ... logs, each a round, half or quarter section.
fn firewood(x: f64, y: f64, z: f64, big_l: f64, rng: &mut Rng, n: i64) -> Manifold {
    let r = 1.05;
    let mut parts: Vec<Manifold> = Vec::new();
    for row in 0..n - 1 {
        for k in 0..n - row {
            let cx = x + (k as f64 - ((n - row) as f64 - 1.0) / 2.0) * r * 1.9;
            let cz = z + r * 0.85 + row as f64 * r * 1.62;
            let l = big_l * rng.uniform(0.9, 1.0);
            let dy = rng.uniform(-0.3, 0.3);
            let m = cyl(0.0, 0.0, -l / 2.0, r, l, rng.choice(&[7.0, 9.0, 16.0]) as i64 as usize)
                .rotate(0.0, 0.0, rng.uniform(0.0, 90.0))
                .rotate(90.0, 0.0, 0.0)
                .translate(cx, y + dy, cz);
            parts.push(m);
        }
    }
    // heart of the stack, hidden between the logs
    parts.push(bx(x - 1.6, x + 1.6, y - big_l * 0.36, y + big_l * 0.36, z - 0.1, z + 2.4 * r));
    union(&parts)
}

/// Sitting marmot about 6 mm tall, facing -Y, without forelegs and tail. Origin under its haunches.
fn marmot(cfg: &Cfg) -> Vec<Manifold> {
    let mut parts = vec![
        ell(cfg, v(0.0, 0.3, 1.4), v(1.6, 1.7, 1.5), 28),
        hull(&[ell(cfg, v(0.0, 0.2, 1.8), v(1.45, 1.4, 1.4), 24), ell(cfg, v(0.0, -0.15, 3.6), v(1.1, 1.0, 1.0), 24)]),
        ell(cfg, v(0.0, -0.4, 4.7), v(1.15, 1.2, 1.0), 24),
        ell(cfg, v(0.0, -1.35, 4.5), v(0.7, 0.7, 0.6), 16),
        sphere(cfg.pick(0.3, 0.45), 10).translate(0.0, -2.0, 4.65),
    ];
    for sx in [-1.0, 1.0] {
        parts.extend([
            sphere(cfg.pick(0.28, 0.4), 10).translate(sx * 0.55, -1.35, 5.05),
            ell(cfg, v(sx * 0.8, -0.1, 5.5), v(0.45, 0.4, 0.5), 12),
            ell(cfg, v(sx * 0.9, -1.2, 0.35), v(0.65, 1.0, 0.45), 14),
        ]);
    }
    parts
}

/// Foreleg from the marmot's shoulder to a paw at (sx * px, py, pz).
fn foreleg(cfg: &Cfg, sx: f64, px: f64, py: f64, pz: f64) -> [Manifold; 2] {
    let r = cfg.pick(0.45, 0.55);
    let paw = v(sx * px, py, pz);
    [rod(v(sx * 0.95, -0.3, 3.2), paw, r, 10), sphere(r * 1.15, 12).translate(sx * px, py, pz)]
}

/// Marmot holding a flatbread to its mouth, its tail curled to one side.
fn eating_marmot(cfg: &Cfg) -> Manifold {
    let mut parts = marmot(cfg);
    for sx in [-1.0, 1.0] {
        parts.extend(foreleg(cfg, sx, 0.9, -1.75, 3.2));
    }
    let t = cfg.pick(0.7, 1.0);
    parts.push(cyl(0.0, 0.0, -t / 2.0, 1.2, t, 20).rotate(90.0, 0.0, 0.0).translate(0.0, -1.9, 3.3));
    parts.push(hull(&[
        ell(cfg, v(0.8, 1.2, 0.7), v(0.8, 0.8, 0.65), 12),
        ell(cfg, v(2.3, 0.2, 0.5), v(0.55, 0.55, 0.5), 12),
    ]));
    union(&parts)
}

/// Marmot bolt upright on watch, paws on its chest, tail lying out behind.
fn lookout_marmot(cfg: &Cfg) -> Manifold {
    let mut parts = marmot(cfg);
    for sx in [-1.0, 1.0] {
        parts.extend(foreleg(cfg, sx, 0.4, -1.25, 2.7));
    }
    parts.push(hull(&[
        ell(cfg, v(0.0, 1.5, 0.7), v(0.8, 0.8, 0.65), 12),
        ell(cfg, v(0.0, 3.2, 0.55), v(0.55, 0.55, 0.5), 12),
    ]));
    union(&parts)
}

/// The leather bucket with its handle let fall and a marmot head first in it: rump, kicking hind feet and tail.
fn raided_bucket(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    // the kit bucket, cut off above its rim to lose the standing handle
    let pail = &bucket(cfg, x, y, z, r, h) ^ &bx(x - 4.0, x + 4.0, y - 4.0, y + 4.0, z - 1.0, z + h + 0.5);
    let handle = linspace(0.0, PI, 11)
        .map(|t| v(x - r * t.cos(), y - (r + 0.45) * t.sin(), z + h - 0.2 - (h - 0.7) * t.sin()))
        .collect::<Vec<_>>();
    let c = |dx: f64, dy: f64, dz: f64| v(x + dx, y + dy, z + h + dz);
    let mut parts = vec![
        pail,
        horses_rope(&handle, cfg.r_haft(0.4), false),
        // rump, wedged in the mouth of the bucket
        hull(&[ell(cfg, c(0.0, 0.0, -0.8), v(0.85, 0.85, 0.8), 16), ell(cfg, c(0.0, 0.15, 1.0), v(1.55, 1.5, 1.35), 28)]),
        // tail straight up
        hull(&[ell(cfg, c(0.0, 0.8, 1.8), v(0.7, 0.7, 0.6), 12), ell(cfg, c(0.3, 1.4, 3.8), v(0.5, 0.5, 0.55), 12)]),
    ];
    for sx in [-1.0, 1.0] {
        parts.extend([
            rod(c(sx * 0.8, 0.0, 1.5), c(sx * 1.55, -0.5, 3.0), cfg.pick(0.55, 0.65), 10),
            ell(cfg, c(sx * 1.6, -0.6, 3.2), v(0.55, 0.8, 0.45), 14),
        ]);
    }
    union(&parts)
}
