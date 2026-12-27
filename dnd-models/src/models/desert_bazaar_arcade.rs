//! Covered Bazaar (3x2). Pieces: base (sand plate, walls, arcades with six shops, paved street,
//! entrances, goods) and roof (flat terraces with parapets and domes, pointed vault with light openings).
use crate::geom::v;
use crate::kits::desert::{
    arch, basket, dome, hatch, lattice, lid_slab, lip, open_sack, parapet, rbox, rug_roll, rug_stack, shelf, spout, vigas,
    wall_lamp, wall_rug, xprism, FR,
};
use crate::kits::forest::sack;
use crate::kits::mountain::face_xf;
use crate::kits::village::{arange, bevel_plate, bx, cyl, cyl_x, cyl_y, diff, jar, make_room, minmax, rod, section, union, T};
use crate::kits::village_masonry::brick_patches;
use crate::kits::village_walls::{opening_cut, opening_dress};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::{CrossSection, JoinType};

/// sand plate top
const PH: f64 = 2.0;
/// outer wall half-sizes
const AX: f64 = 37.3;
/// outer wall half-sizes
const AY: f64 = 23.6;
const ZW_A: f64 = 44.0;
/// rounded wall-corner radius
const RC: f64 = 1.5;
const AT: f64 = 2.4;
/// street half-width (inner face of the arcade walls)
const SW: f64 = 13.4;
/// shop center x, width
const SHOPS: [[f64; 2]; 3] = [[-24.4, 21.0], [0.0, 23.0], [24.4, 21.0]];
/// parapet height above the slab
const PAR: f64 = 3.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(276);
    let mut pieces = vec![("base", arcade_base(cfg, &mut rng)), ("roof", arcade_roof(cfg))];
    make_room(&mut pieces, "base", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn arcade_goods(cfg: &Cfg) -> Manifold {
    let mut g: Vec<Manifold> = Vec::new();
    // back wall inner face (|y|)
    let yb = AY - AT;
    for s in [-1, 1] {
        for (i, [cx, w]) in SHOPS.into_iter().enumerate() {
            let yf = s as f64 * yb;
            g.push(shelf(cx - w / 2.0 + 1.5, cx + w / 2.0 - 1.5, yf, PH + 16.0, -s as f64, 2.4));
            let ymid = s as f64 * (SW + AT + (yb - SW - AT) / 2.0);
            let kind = (i as i64 + i64::from(s > 0)).rem_euclid(3);
            // pottery
            if kind == 0 {
                for [dx, r, h] in [[-6.0, 0.9, 2.8], [-2.0, 1.0, 3.2], [2.0, 0.8, 2.6], [6.0, 1.0, 3.0]] {
                    g.push(jar(cfg, cx + dx, yf - s as f64 * 1.3, PH + 16.8, r, h, false));
                }
                for [dx, r, h] in [[-6.5, 1.6, 5.0], [6.0, 1.7, 5.5]] {
                    g.push(jar(cfg, cx + dx, ymid, PH - 0.1, r, h, dx > 0.0));
                }
            } else {
                // carpets
                if kind == 1 {
                    g.push(wall_rug(cfg, cx, yf, PH + 18.6, 10.0, 12.0, -s as f64));
                    g.push(rug_stack(cfg, cx - 5.5, ymid, PH - 0.1, 5.0, 2.8, 3));
                    g.push(rug_roll(cfg, cx + 6.0, ymid, PH - 0.1, 1.2, 12.0));
                    g.push(rug_roll(cfg, cx + 3.6, ymid + 0.3 * s as f64, PH - 0.1, 1.2, 10.0));
                } else {
                    // spices and copper
                    for dx in [-6.0, -2.0, 2.0, 6.0] {
                        g.push(basket(cfg, cx + dx, yf - s as f64 * 1.4, PH + 16.8, 1.0, 1.0, true));
                    }
                    g.extend([
                        open_sack(cfg, cx - 5.5, ymid, PH - 0.1, 1.6, 3.2),
                        open_sack(cfg, cx - 1.5, ymid, PH - 0.1, 1.5, 3.0),
                        jar(cfg, cx + 5.0, ymid, PH - 0.1, 1.8, 4.5, true),
                    ]);
                }
            }
        }
    }
    // street traffic: a hand cart of sacks and a pile of baskets
    g.push(bx(-6.0, 2.0, -3.5, 3.5, PH + 2.4, PH + 3.4));
    for x in [-4.6, 0.6] {
        g.push(&cyl_y(x, PH + 2.2, 2.0, -4.6, -3.6, cfg.seg(32)) + &cyl_y(x, PH + 2.2, 2.0, 3.6, 4.6, cfg.seg(32)));
    }
    g.push(&cyl_y(-4.6, PH + 2.2, 0.6, -4.6, 4.6, cfg.seg(48)) + &cyl_y(0.6, PH + 2.2, 0.6, -4.6, 4.6, cfg.seg(48)));
    g.push(
        &rod(v(2.0, -2.5, PH + 3.0), v(8.0, -2.5, PH + 0.5), 0.6, cfg.seg(24))
            + &rod(v(2.0, 2.5, PH + 3.0), v(8.0, 2.5, PH + 0.5), 0.6, cfg.seg(24)),
    );
    g.extend([sack(cfg, -3.5, -1.5, PH + 3.3), sack(cfg, -1.0, 1.4, PH + 3.3)]);
    g.extend([
        basket(cfg, 18.0, 6.0, PH + 0.3, 2.0, 1.8, true),
        basket(cfg, 21.0, 7.5, PH + 0.3, 1.8, 1.6, true),
        basket(cfg, 19.5, 9.5, PH + 2.0, 1.6, 1.4, true),
    ]);
    g.push(bx(17.5, 22.5, 5.5, 10.5, PH + 0.3, PH + 2.1));
    union(&g)
}

fn arcade_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let plate = bevel_plate(-38.05, 38.05, -25.35, 25.35, PH, 0.6);
    let bx_ = [-AX, AX, -AY, AY];
    let sh = &rbox(cfg, -AX, AX, -AY, AY, PH - 0.3, ZW_A, RC) - &bx(-AX + AT, AX - AT, -AY + AT, AY - AT, PH - 0.1, ZW_A + 1.0);
    let inner = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            if s > 0.0 {
                bx(-AX + 1.0, AX - 1.0, s * SW, s * (SW + AT), PH - 0.3, ZW_A)
            } else {
                bx(-AX + 1.0, AX - 1.0, -SW - AT, -SW, PH - 0.3, ZW_A)
            }
        })
        .collect::<Vec<_>>();
    let mut parts_x: Vec<Manifold> = Vec::new();
    for px in [-12.7, 12.7] {
        for s in [-1.0, 1.0] {
            let [y0, y1] = minmax(s * (SW + 1.0), s * (AY - 1.0));
            parts_x.push(bx(px - 1.2, px + 1.2, y0, y1, PH - 0.3, ZW_A));
        }
    }
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    // entrances: pointed arches through both end walls, rectangular raised frame (alfiz) round each
    for face in ["left", "right"] {
        let a = arch(0.0, PH, 24.0, 34.0);
        cuts.push(face_xf(&opening_cut(cfg, &a, T), face, bx_[0], bx_[1], bx_[2], bx_[3]));
        adds.push(face_xf(&opening_dress(cfg, &a, "adobe", T), face, bx_[0], bx_[1], bx_[2], bx_[3]));
        let fr = &bx(-15.6, 15.6, -0.6, 0.3, PH, PH + 39.4) - &bx(-14.2, 14.2, -1.0, 1.0, PH - 1.0, PH + 38.0);
        adds.push(face_xf(&(&fr - &opening_cut(cfg, &arch(0.0, PH, 24.0, 34.0), T)), face, bx_[0], bx_[1], bx_[2], bx_[3]));
        // inscription band above the frame
        let band = bx(-13.0, 13.0, -0.4, 0.3, PH + 40.2, PH + 41.4);
        let notches = arange(-12.0, 12.1, 1.5)
            .into_iter()
            .map(|u_| bx(u_ - 0.3, u_ + 0.3, -1.0, 1.0, PH + 40.5, PH + 41.1))
            .collect::<Vec<_>>();
        adds.push(face_xf(&diff(&band, &notches), face, bx_[0], bx_[1], bx_[2], bx_[3]));
        adds.push(face_xf(
            &brick_patches(cfg, 2.0 * AY - 4.0, PH + 2.0, ZW_A - 2.0, rng, 2, &[[-16.5, 16.5, 0.0, 50.0]]),
            face,
            bx_[0],
            bx_[1],
            bx_[2],
            bx_[3],
        ));
    }
    for face in ["front", "back"] {
        let l = 2.0 * AX;
        let us = SHOPS.into_iter().map(|[cx, _]| if face == "back" { -cx } else { cx }).collect::<Vec<_>>();
        for u_ in us.iter().copied() {
            let [c, a] = lattice(cfg, u_, PH + 20.0, 6.0, 8.0, T);
            cuts.push(face_xf(&c, face, bx_[0], bx_[1], bx_[2], bx_[3]));
            adds.push(face_xf(&a, face, bx_[0], bx_[1], bx_[2], bx_[3]));
        }
        let avoid = us.iter().copied().map(|u_| [u_ - 6.0, u_ + 6.0, PH + 16.0, PH + 32.0]).collect::<Vec<_>>();
        adds.push(face_xf(
            &brick_patches(cfg, l - 4.0, PH + 2.0, ZW_A - 4.0, rng, 4, &avoid),
            face,
            bx_[0],
            bx_[1],
            bx_[2],
            bx_[3],
        ));
        adds.push(face_xf(&vigas(cfg, &arange(-33.0, 33.1, 6.0), ZW_A - 2.5, 1.5, T, 1.0), face, bx_[0], bx_[1], bx_[2], bx_[3]));
    }
    // shop arches in the arcade walls, facing the street
    let (mut arc_cuts, mut arc_adds) = (Vec::new(), Vec::new());
    for (s, face) in [(-1.0, "back"), (1.0, "front")] {
        let wb = if s < 0.0 { [-AX, AX, -SW - AT, -SW] } else { [-AX, AX, SW, SW + AT] };
        for [cx, _] in SHOPS {
            let u_ = if face == "back" { -cx } else { cx };
            let a = arch(u_, PH, 15.0, 30.0);
            arc_cuts.push(face_xf(&opening_cut(cfg, &a, T), face, wb[0], wb[1], wb[2], wb[3]));
            arc_adds.push(face_xf(&opening_dress(cfg, &a, "adobe", T), face, wb[0], wb[1], wb[2], wb[3]));
        }
        // wall lamps between the shops
        for x in [-12.7, 12.7] {
            arc_adds.push(wall_lamp(cfg, x, s * SW, PH + 32.0, -s, 3.4));
        }
    }
    let body = diff(&union(&[vec![sh], inner, parts_x].concat()), &[cuts, arc_cuts].concat());
    // street paving with flag joints, entering through both arches
    let pav = bx(-AX - 0.6, AX + 0.6, -SW + 0.01, SW - 0.01, PH - 0.2, PH + 0.4);
    let mut joints = arange(-SW + 4.4, SW - 1.0, 4.4)
        .into_iter()
        .map(|y| bx(-AX - 1.0, AX + 1.0, y - 0.2, y + 0.2, PH + 0.1, PH + 1.0))
        .collect::<Vec<_>>();
    for (k, y) in arange(-SW, SW, 4.4).into_iter().enumerate() {
        let off = if k % 2 != 0 { 2.6 } else { 0.0 };
        for x in arange(-AX + off, AX, 5.2) {
            joints.push(bx(x - 0.2, x + 0.2, y, y + 4.4, PH + 0.1, PH + 1.0));
        }
    }
    let pav = diff(&pav, &joints);
    let goods = arcade_goods(cfg);
    let base = union(
        &[vec![plate, body], adds, arc_adds, vec![pav, goods, lip(cfg, -AX + AT, AX - AT, -AY + AT, AY - AT, ZW_A, 0.0)]]
            .concat(),
    );
    &base ^ &bx(-38.05, 38.05, -25.35, 25.35, -1.0, 200.0)
}

/// Pointed vault section (y, z from the springing line): equilateral arcs up to their 45-degree points,
/// then straight 45-degree lines to the apex, so every ceiling face is at least 45 degrees.
fn vault_cs(s: f64, grow: f64) -> CrossSection {
    let n = 24;
    let mut pts = vec![[-s, -6.0], [s, -6.0]];
    for k in 0..n + 1 {
        let a = (45.0 * k as f64 / n as f64).to_radians();
        pts.push([-s + 2.0 * s * a.cos(), 2.0 * s * a.sin()]);
    }
    pts.push([0.0, s * (2.0_f64.sqrt() - 1.0) + s * 2.0_f64.sqrt()]);
    for k in (-1 + 1..=n).rev() {
        let a = (45.0 * k as f64 / n as f64).to_radians();
        pts.push([s - 2.0 * s * a.cos(), 2.0 * s * a.sin()]);
    }
    let cs = section(&pts);
    if grow != 0.0 {
        cs.offset(grow, JoinType::Miter, 2.0, 0)
    } else {
        cs
    }
}

fn arcade_roof(cfg: &Cfg) -> Manifold {
    let inner = [-AX + AT, AX - AT, -AY + AT, AY - AT];
    let slab = lid_slab(cfg, -AX, AX, -AY, AY, ZW_A, inner, RC);
    let vi = vault_cs(SW, 0.0);
    let vo = vault_cs(SW, AT);
    let inner_v = xprism(&vi, -AX + AT, AX - AT).translate(0.0, 0.0, ZW_A);
    let outer_v = xprism(&vo, -AX, AX).translate(0.0, 0.0, ZW_A);
    let bands = [-24.4, -12.7, 0.0, 12.7, 24.4]
        .into_iter()
        .map(|x| xprism(&vault_cs(SW, AT + 0.6), x - 1.0, x + 1.0).translate(0.0, 0.0, ZW_A))
        .collect::<Vec<_>>();
    let vault = &union(&[vec![outer_v.clone()], bands].concat()) ^ &bx(-AX, AX, -AY, AY, ZW_A, 200.0);
    let apex_o = ZW_A + SW * (2.0 * 2.0_f64.sqrt() - 1.0) + AT * 2.0_f64.sqrt();
    let zt = ZW_A + FR;
    // light openings along the crown, each with a raised collar
    let (mut lights, mut collars) = (Vec::new(), Vec::new());
    for x in [-30.0, -18.0, -6.0, 6.0, 18.0, 30.0] {
        lights.push(cyl(x, 0.0, ZW_A + 10.0, 2.0, 40.0, cfg.seg(32)));
        collars.push(cyl(x, 0.0, apex_o - 3.0, 3.4, 4.2, cfg.seg(32)));
    }
    // small round windows in both end tympana
    let tymp = [-1.0, 1.0]
        .into_iter()
        .map(|s| cyl_x(0.0, ZW_A + 11.0, 2.6, s * AX - 4.0, s * AX + 4.0, cfg.seg(32)))
        .collect::<Vec<_>>();
    let tymp_bars = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            bx(
                (s * AX).min(s * (AX - AT)),
                (s * AX).max(s * (AX - AT)),
                -cfg.pick(0.4, 0.55),
                cfg.pick(0.4, 0.55),
                ZW_A + 8.4,
                ZW_A + 13.6,
            )
        })
        .collect::<Vec<_>>();
    let roof = union(&[vec![slab, vault], collars].concat());
    let roof = diff(&roof, &[vec![inner_v], lights, tymp].concat());
    let roof = union(
        &[
            vec![roof],
            tymp_bars.iter().map(|b| b ^ &cyl_x(0.0, ZW_A + 11.0, 2.7, -AX - 1.0, AX + 1.0, cfg.seg(32))).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let par = parapet(cfg, -AX, AX, -AY, AY, zt, &["front", "right", "back", "left"], PAR, RC);
    let par = diff(&par, &[outer_v.translate(0.0, 0.0, 0.0)]);
    let domes = [-1.0, 1.0].into_iter().map(|s| dome(cfg, 0.0, s * 18.9, zt - 0.1, 3.8, 1.6)).collect::<Vec<_>>();
    let spouts = {
        let mut list = Vec::new();
        for x in [-30.0, 30.0] {
            for s in [-1.0, 1.0] {
                list.push(spout(cfg, x, s * (AY - 0.4), zt + 0.3, 90.0 * s, 1.6));
            }
        }
        list
    };
    union(&[vec![roof, par, hatch(cfg, 26.0, -18.6, zt, 5.0, 5.0)], domes, spouts].concat())
}
