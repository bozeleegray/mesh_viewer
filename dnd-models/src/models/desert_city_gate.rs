//! Desert Oasis Town (#272): City Gate (#285, `desert_city_gate`, 3x1), built on the shared desert kit
//! (dnd-models/src/kits/desert.rs).
//!
//! A mud-brick gate wall between two battered towers on a 76 x 25.2 mm sand plate. The gate wall is
//! 16 mm deep and carries a 45-degree corbel out to the full 25.2 mm depth, topped by a walkway deck with
//! a crenellated parapet on the outer (front) side only, so a 25 mm base fits on the deck. Its passage
//! is a pointed horseshoe arch (16 mm between the jambs, 36 mm clear), framed by a raised alfiz on the
//! front, with flagstones through the passage. Two wooden gate leaves stand open against the town-side
//! (back) face. Each tower is 20.4 mm square at the plate, battering to 16.8 mm at 60 mm, with arrow
//! slits, putlog holes, brick patches and palm-trunk beam ends; its top corbels out at 45 degrees to a
//! 25.2 mm platform with four stepped corner merlons outside a 25.2 mm clear circle.
//!
//! One piece (solid scenery), printed plate down. Units mm, Z up, front = -Y.
use crate::geom::v;
use crate::kits::desert::{batter_xf, brazier, flagstones, frustum_rr, rbox, vigas};
use crate::kits::village::{arange, bx, cone, cyl, diff, hull, jar, minmax, rod, section, sphere, union, Opening, G, T};
use crate::kits::village_masonry::brick_patches;
use crate::kits::village_terrain::sand_plate;
use crate::kits::village_walls::{opening_cut, pointed_shape};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;

/// tower outer half-size at the plate and at the tower top
const TB: f64 = 10.2;
/// tower outer half-size at the plate and at the tower top
const TT: f64 = 8.4;
/// tower corner radius at the plate and at the top
const TRB: f64 = 1.6;
/// tower corner radius at the plate and at the top
const TRT: f64 = 1.0;
/// sand plate top
const PH: f64 = 2.0;
/// tower top (start of the platform corbel)
const ZT: f64 = 60.0;
/// 45-degree platform corbel height
const TCB: f64 = 4.2;
/// tower platform half-size
const TP: f64 = 12.6;
/// tower platform deck top
const TZD: f64 = 65.8;
/// clear circle on a tower platform for a 25 mm base
const RIN: f64 = 12.6;
/// walkway deck top
const ZD: f64 = 50.2;
/// batter: inward lean per mm of height
const TK: f64 = 0.031034482759;
/// tower axis distance from the center line
const XT: f64 = 25.4;
/// gate wall half-depth
const WY: f64 = 8.0;
/// gate wall half-length (runs into the towers)
const WX: f64 = 18.0;
/// gate wall top = start of the walkway corbel
const ZW: f64 = 44.0;
/// walkway deck half-depth (12.6)
const DY: f64 = 12.6;
/// arch width between the jambs and clear height
const AW: f64 = 16.0;
/// arch width between the jambs and clear height
const AH: f64 = 36.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(285);
    let (hp_x, hp_y) = (1.5 * G - 0.1, G / 2.0 - 0.1);
    let plate =
        sand_plate(cfg, -hp_x, hp_x, -hp_y, hp_y, &mut rng, &[], &[[-14.4, -9.4, -12.0, -8.8], [9.4, 14.4, -12.0, -8.8]], 2.4);
    let towers = [-1.0, 1.0].into_iter().map(|sx| tower(cfg, sx, &mut rng).translate(sx * XT, 0.0, 0.0)).collect::<Vec<_>>();
    // detail pass: hanging lanterns either side of the arch, water jars and a guard's brazier at the wall foot
    let mut extras = [-1.0, 1.0].into_iter().map(|sx| gate_lantern(cfg, sx * 13.9, -WY, PH + 30.0)).collect::<Vec<_>>();
    extras.extend([
        jar(cfg, -12.4, -10.4, PH - 0.1, 1.5, 4.0, true),
        jar(cfg, -10.4, -11.3, PH - 0.1, 1.2, 3.2, false),
        brazier(cfg, 12.2, -10.6, PH),
    ]);
    let base = union(&[vec![plate, gate(cfg, &mut rng)], towers, extras].concat());
    Ok(Built { pieces: vec![("base", &base ^ &bx(-hp_x, hp_x, -hp_y, hp_y, -1.0, 200.0))], info: Vec::new() })
}

fn wedges(span: f64, z0: f64, z1: f64) -> Manifold {
    let r = 20.0;
    let (a0, a1) = ((45.0 - span).to_radians(), (45.0 + span).to_radians());
    let cs = section(&[[0.0, 0.0], [r * a0.cos(), r * a0.sin()], [r * a1.cos(), r * a1.sin()]]);
    let w = Manifold::extrude(&cs, z1 - z0).translate(0.0, 0.0, z0);
    union(&(0..4).map(|k| w.rotate(0.0, 0.0, 90.0 * k as f64)).collect::<Vec<_>>())
}

/// Tower centerd on the origin; the caller translates it to x = sx * XT.
fn tower(cfg: &Cfg, sx: f64, rng: &mut Rng) -> Manifold {
    let (mut parts, mut cuts) = (Vec::new(), Vec::new());
    let body = frustum_rr(cfg, TB, TT, TRB, TRT, PH - 0.3, ZT + 0.01);
    let rp = TRT + TCB;
    let corb =
        hull(&[rbox(cfg, -TT, TT, -TT, TT, ZT, ZT + 0.01, TRT), rbox(cfg, -TP, TP, -TP, TP, ZT + TCB - 0.01, ZT + TCB, rp)]);
    let slab = rbox(cfg, -TP, TP, -TP, TP, ZT + TCB - 0.01, TZD, rp);
    let band = &rbox(cfg, -TP, TP, -TP, TP, TZD - 0.1, TZD + 8.0, rp) - &cyl(0.0, 0.0, TZD - 1.0, RIN, 10.0, cfg.seg(192));
    let merl = union(&[
        &band ^ &wedges(18.0, TZD - 0.1, TZD + 4.0),
        &band ^ &wedges(11.0, TZD - 0.1, TZD + 5.4),
        &band ^ &wedges(5.0, TZD - 0.1, TZD + 6.8),
    ]);
    parts.extend([corb, slab, merl]);
    let inner = if sx == -1.0 { 90 } else { 270 };
    for turn in [0.0, 90.0, 180.0, 270.0] {
        let (mut a, mut c) = (Vec::new(), Vec::new());
        if turn == inner as f64 {
            a.push(vigas(cfg, &[-4.6, 4.6], ZT - 2.6, 2.0, T, 1.0));
            c.push(pointed_shape(cfg, 0.0, ZD, 7.0, 13.0, -1.0, 1.2, 0.0, None));
        } else {
            let zs = 40.0;
            let o = Opening { kind: "slit", u: 0.0, z0: zs, w: cfg.pick(1.4, 1.6), h: 7.0, ..Opening::default() };
            c.push(opening_cut(cfg, &o, T));
            a.push(bx(-1.8, 1.8, -1.0, 0.5, zs - 1.0, zs));
            a.push(brick_patches(cfg, 14.0, PH + 5.0, ZT - 7.0, rng, 2, &[[-2.5, 2.5, zs - 2.5, zs + 9.0]]));
            a.push(vigas(cfg, &[-4.6, 0.0, 4.6], ZT - 2.6, 2.0, T, 1.0));
            let pl = cfg.pick(1.0, 1.3);
            for (i, z) in [13.0, 25.0, 49.0].into_iter().enumerate() {
                for u_ in if i % 2 == 0 { vec![-4.0, 4.0] } else { vec![-1.6, 1.6] } {
                    c.push(bx(u_ - pl / 2.0, u_ + pl / 2.0, -1.0, 0.9, z, z + pl));
                }
            }
        }
        for m in &a {
            parts.push(batter_xf(m, TB, TK, PH, turn));
        }
        for m in &c {
            cuts.push(batter_xf(m, TB, TK, PH, turn));
        }
    }
    diff(&union(&[vec![body], parts].concat()), &cuts)
}

/// Pierced brass lantern hung from an iron bracket on the gate-wall front (face at y = y_wall): a
/// plate, a scrolled arm, a short chain rod and a lantern body (panels recessed on resin) with a domed
/// cap, a finial and a cone foot.
fn gate_lantern(cfg: &Cfg, x: f64, y_wall: f64, z: f64) -> Manifold {
    let yl = y_wall - 2.6;
    let mut parts = vec![
        bx(x - 0.7, x + 0.7, y_wall - 0.4, y_wall + 0.6, z - 1.6, z + 1.0),
        rod(v(x, y_wall - 0.2, z), v(x, yl, z + 0.6), cfg.r_haft(0.5), cfg.seg(10)),
        rod(v(x, y_wall - 0.2, z - 1.4), v(x, yl + 1.0, z + 0.5), cfg.pick(0.45, 0.6), cfg.seg(12)),
        rod(v(x, yl, z + 0.6), v(x, yl, z - 1.0), cfg.pick(0.45, 0.6), cfg.seg(12)),
    ];
    let zt = z - 1.0;
    let zb = zt - 3.0;
    let mut body = cyl(x, yl, zb, 1.15, 3.0, cfg.seg(8));
    if !cfg.fdm {
        body = diff(
            &body,
            &(0..360)
                .step_by(45)
                .map(|a| bx(-0.35, 0.35, 0.85, 1.4, zb + 0.5, zt - 0.5).rotate(0.0, 0.0, a as f64).translate(x, yl, 0.0))
                .collect::<Vec<_>>(),
        );
    }
    let cap = &sphere(1.0, cfg.seg(16)).scale(1.3, 1.3, 1.0).translate(x, yl, zt)
        ^ &bx(x - 2.0, x + 2.0, yl - 2.0, yl + 2.0, zt, zt + 2.0);
    parts.extend([
        body,
        cap,
        sphere(cfg.pick(0.4, 0.55), 10).translate(x, yl, zt + 1.3),
        cone(x, yl, zb - 0.9, cfg.pick(0.35, 0.55), 1.15, 0.95, cfg.seg(12)),
    ]);
    union(&parts)
}

/// Pointed horseshoe arch solid (for cutting), axis along Y from y0 to y1. Jambs w apart from z0;
/// above them a circle of radius R = 1.1547 * w / 2 (meeting the jambs 30 degrees below its center, so
/// the arch bulges past the jambs) hulled with an apex sqrt(2) * R above its center, so every
/// downward-facing surface is at least 45 degrees. grow offsets the outline outward.
fn horseshoe(cfg: &Cfg, w: f64, z0: f64, h: f64, y0: f64, y1: f64, grow: f64) -> Manifold {
    let a = w / 2.0;
    let r = 1.1547 * a;
    let zc = z0 + h - 2.0_f64.sqrt() * r;
    let sg = cfg.seg(64);
    let circ = CrossSection::circle(r + grow, sg as i32).translate(0.0, zc);
    let apex = CrossSection::square(0.02, 0.02, true).translate(0.0, zc + 2f64.sqrt() * r + grow);
    let jamb = CrossSection::square(2.0 * (a + grow), zc - z0 + grow, false).translate(-(a + grow), z0 - grow);
    let outline = &CrossSection::batch_hull(&[circ, apex]) + &jamb;
    outline.extrude(y1 - y0).rotate(90.0, 0.0, 0.0).translate(0.0, y1, 0.0)
}

/// Gate wall, arch, corbel, walkway, parapet, gate leaves, passage paving.
fn gate(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let wall = bx(-WX, WX, -WY, WY, PH - 0.3, ZW + 0.01);
    let corb = hull(&[bx(-WX, WX, -WY, WY, ZW, ZW + 0.01), bx(-WX, WX, -DY, DY, ZW + (DY - WY) - 0.01, ZW + (DY - WY))]);
    let deck = bx(-WX, WX, -DY, DY, ZW + (DY - WY) - 0.01, ZD);
    let pt = cfg.pick(1.6, 2.0);
    let par = bx(-WX, WX, -DY, -DY + pt, ZD - 0.1, ZD + 5.0);
    let par = diff(
        &par,
        &arange(-13.0, 13.1, 5.2)
            .into_iter()
            .map(|x| bx(x - 1.3, x + 1.3, -DY - 1.0, -DY + pt + 1.0, ZD + 3.0, ZD + 6.0))
            .collect::<Vec<_>>(),
    );
    let arch_cut = horseshoe(cfg, AW, PH, AH, -WY - 3.0, WY + 3.0, 0.0);
    let pr = cfg.pick(0.8, 1.1);
    let band = &horseshoe(cfg, AW, PH, AH, -WY - pr, -WY + 0.2, 1.4)
        - &horseshoe(cfg, AW, PH - 1.0, AH + 1.0, -WY - 3.0, -WY + 3.0, 0.0);
    let r = 1.1547 * AW / 2.0;
    let xa = r + 3.4;
    let ztop = PH + AH + 2.6;
    let alfiz =
        &bx(-xa, xa, -WY - pr, -WY + 0.2, PH - 0.1, ztop + 1.4) - &bx(-xa + 1.4, xa - 1.4, -WY - 3.0, -WY + 1.0, PH - 1.0, ztop);
    let vf = vigas(cfg, &[-14.0, 14.0], ZW - 2.4, 2.0, T, 1.0);
    let vf_front = vf.translate(0.0, -WY, 0.0);
    let vf_back = vf.rotate(0.0, 0.0, 180.0).translate(0.0, WY, 0.0);
    let lt = cfg.pick(1.6, 2.0);
    let mut leaves: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let [x0, x1] = minmax(s * 9.2, s * 16.8);
        let mut leaf = bx(x0, x1, WY - 0.1, WY + lt, PH - 0.1, PH + 30.0);
        if !cfg.fdm {
            leaf = diff(
                &leaf,
                &arange(x0 + 1.9, x1 - 0.5, 1.9)
                    .into_iter()
                    .map(|x| bx(x - 0.2, x + 0.2, WY + lt - 0.3, WY + lt + 1.0, PH, PH + 30.5))
                    .collect::<Vec<_>>(),
            );
        }
        leaves.push(leaf);
        for z in [PH + 6.0, PH + 23.0] {
            leaves.push(bx(x0, x1, WY + lt - 0.1, WY + lt + 0.5, z, z + 1.2));
            if !cfg.fdm {
                for x in arange(x0 + 1.0, x1 - 0.5, 1.9) {
                    leaves.push(sphere(0.45, cfg.seg(12)).translate(x, WY + lt + 0.5, z + 0.6));
                }
            }
        }
        leaves.push(sphere(cfg.pick(0.8, 1.0), cfg.seg(16)).translate(s * 15.6, WY + lt + 0.4, PH + 15.0));
        leaves.push(cyl(s * 9.0, WY + 0.6, PH - 0.1, cfg.pick(0.6, 0.8), 30.4, cfg.seg(16)));
    }
    let pave = flagstones(-AW / 2.0 + 0.2, AW / 2.0 - 0.2, -12.2, 12.2, PH, rng, 4.2);
    union(&[vec![diff(&union(&[wall, corb, deck, par, band, alfiz]), &[arch_cut]), vf_front, vf_back, pave], leaves].concat())
}
