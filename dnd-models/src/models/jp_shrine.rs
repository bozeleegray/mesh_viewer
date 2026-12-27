//! Japan-Inspired Village (#230): Shrine (#233, `jp_shrine`, 2x3).
//!
//! A small shrine compound on a raked-gravel plate. At the front stands the worship hall: a
//! timber-framed white-plaster hall on a dressed-stone plinth, wider than deep, under a removable
//! round-tile hip-and-gable roof with lifted corners (curved roof kit, village_hip::hip_roof, #136). A
//! plank veranda runs across its front under a board porch roof on two posts; on the veranda sits a
//! slatted offering box, and from the porch beam hangs a round bell with a thick twisted bell rope
//! that falls to the deck in front of the box. The wide front opening has two lattice screens slid
//! aside; inside are floorboards, an offering table with three stands of offerings and a drum on a
//! stand. Behind it, on a stone platform, the inner sanctuary stands on a raised floor carried on a
//! grid of posts, ringed by a railed veranda and reached by a straight stair. Its plank walls have
//! double doors standing open onto an altar dais with a small closed shrine cabinet, a round mirror
//! on a stand and two branch vases. The sanctuary's removable straight thatch gable roof carries
//! crossed ridge timbers rising past the ridge at both gables and five round billets laid across
//! the ridge. A pair of stone lanterns flanks the sanctuary platform. Three pieces: walls (plate,
//! both buildings, interiors), hall_roof and sanctuary_roof. Original design; not a copy of a
//! specific building.
use crate::geom::{linspace, modulo, v, V3};
use crate::kits::japan::{pits, teahouse_lantern};
use crate::kits::village::{
    arange, at, bx, cone, cyl, cyl_x, cyl_y, diff, face_ops, minmax, on_face, prism, rod, sign, sphere, union, Opening, DRESS,
    FLOOR, T,
};
use crate::kits::village_hip::{gable_outline, hip_roof};
use crate::kits::village_masonry::{ashlar_texture, lattice_screen, plaster_timber_texture, shoji_panel};
use crate::kits::village_walls::{floorboards, opening_cut, opening_dress, shell};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const W1: f64 = 38.0;
/// veranda depth in front of the hall
const VD: f64 = 8.5;
/// center y; walls y 13 .. 29
const Y2: f64 = 21.0;
/// center y; walls y -24 .. -2
const Y1: f64 = -13.0;
const D1: f64 = 22.0;
/// plinth top = hall floor top = veranda deck top
const ZP: f64 = 4.0;
const HW1: f64 = 40.0;
/// front opening width
const DW1: f64 = 18.0;
/// stone platform top
const ZS: f64 = 3.0;
const W2: f64 = 26.0;
const D2: f64 = 16.0;
/// raised floor top
const ZF: f64 = 10.0;
/// railed veranda width round the sanctuary
const RV: f64 = 3.5;
const DW2: f64 = 10.6;
/// local wall height (30 mm door plus head)
const HW2: f64 = 36.0;
const OE1: f64 = 4.0;
const OE2: f64 = 3.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(233);
    Ok(Built {
        pieces: vec![("walls", walls(cfg, &mut rng)), ("hall_roof", hall_roof(cfg)), ("sanctuary_roof", sanctuary_roof(cfg))],
        info: Vec::new(),
    })
}

fn za(cfg: &Cfg) -> f64 {
    cfg.pick(1.2, 1.8)
}

fn hall_interior(cfg: &Cfg) -> Manifold {
    let (ix, iy) = (W1 / 2.0 - T, D1 / 2.0 - T);
    let zf = FLOOR;
    let mut parts: Vec<Manifold> = Vec::new();
    // offering table against the back wall with three footed stands of offerings
    let (tx0, tx1, ty0, ty1) = (-8.0, 8.0, iy - 5.0, iy - 0.01);
    let th = 4.6;
    let top = bx(tx0, tx1, ty0, ty1, zf + th - cfg.fdm_min(1.0, 1.2), zf + th);
    let mut legs = [tx0 + 0.3, tx1 - 1.7]
        .into_iter()
        .map(|x0| bx(x0, x0 + 1.4, ty0 + 0.3, ty0 + 1.7, zf - 0.01, zf + th))
        .collect::<Vec<_>>();
    legs.push(bx(tx0, tx1, ty1 - 1.4, ty1, zf - 0.01, zf + th));
    parts.push(top);
    parts.extend(legs);
    for (k, x) in [-5.0, 0.0, 5.0].into_iter().enumerate() {
        let y = (ty0 + ty1) / 2.0;
        let z = zf + th;
        let stand = &bx(x - 1.8, x + 1.8, y - 1.6, y + 1.6, z + 1.2, z + 1.2 + cfg.fdm_min(0.7, 1.1))
            + &bx(x - 1.3, x + 1.3, y - 1.1, y + 1.1, z - 0.01, z + 1.25);
        let z2 = z + 1.2 + cfg.fdm_min(0.7, 1.1);
        // stacked round rice cakes
        let mut off: Vec<Manifold>;
        if k == 1 {
            off = vec![
                cyl(x, y, z2 - 0.01, 1.4, 1.0, cfg.seg(48)),
                cyl(x, y, z2 + 0.95, 1.0, 0.9, cfg.seg(48)),
                cyl(x, y, z2 + 1.8, 0.6, cfg.fdm_min(0.5, 1.0), cfg.seg(48)),
            ];
        } else {
            // fruit pile
            off = [[-0.6, -0.4], [0.6, -0.4], [0.0, 0.6]]
                .into_iter()
                .map(|[dx, dy]| sphere(0.8, 16).translate(x + dx, y + dy, z2 + 0.7))
                .collect::<Vec<_>>();
            off.push(sphere(0.8, 16).translate(x, y, z2 + 1.8));
        }
        parts.push(stand);
        parts.extend(off);
    }
    // drum on a stand on the left, its axis along Y
    let (dx, dy) = (-ix + 6.0, iy - 9.0);
    let zc = zf + 7.5;
    let drum = cyl_y(dx, zc, 3.2, dy - 2.2, dy + 2.2, cfg.seg(48));
    let heads =
        [dy - 2.2, dy + 2.2].into_iter().map(|yy| cyl_y(dx, zc, 3.5, yy - 0.35, yy + 0.35, cfg.seg(48))).collect::<Vec<_>>();
    let mut stand_d = [dy - 1.2, dy + 1.2]
        .into_iter()
        .map(|yy| bx(dx - 3.6, dx + 3.6, yy - 0.7, yy + 0.7, zf - 0.01, zf + 1.2))
        .collect::<Vec<_>>();
    for s in [-1.0, 1.0] {
        stand_d.push(rod(v(dx + s * 2.8, dy, zf + 0.6), v(dx + s * 1.4, dy, zc - 2.5), cfg.r_haft(0.8), cfg.seg(24)));
    }
    stand_d.push(bx(dx - 2.2, dx + 2.2, dy - 0.9, dy + 0.9, zc - 3.6, zc - 2.4));
    let sticks =
        vec![rod(v(dx + 2.4, dy - 2.6, zc + 1.6), v(dx + 5.2, dy - 4.0, zf + 0.05 + 0.5), cfg.r_haft(0.45), cfg.seg(24))];
    parts.push(drum);
    parts.extend(heads);
    parts.extend(stand_d);
    parts.extend(sticks);
    // floor cushion before the table
    parts.push(bx(-2.6, 2.6, ty0 - 7.0, ty0 - 2.2, zf - 0.01, zf + 0.9));
    union(&parts)
}

/// Worship hall in local coordinates: shell from z = 0, floor top at FLOOR.
fn hall(cfg: &Cfg) -> Manifold {
    let (w, d_) = (W1, D1);
    let mut body = shell(w, d_, HW1, T, FLOOR, 0.0);
    let front_cut = bx(-DW1 / 2.0, DW1 / 2.0, -0.1, T + 0.1, FLOOR, FLOOR + 30.5);
    let win = bx(-5.0, 5.0, -0.1, T + 0.1, 15.0, 25.0);
    let back_win = bx(-4.0, 4.0, -0.1, T + 0.1, 17.0, 25.0);
    let cuts = vec![
        ("front", vec![front_cut]),
        ("left", vec![win.clone()]),
        ("right", vec![win]),
        ("back", vec![back_win.translate(-11.0, 0.0, 0.0), back_win.translate(11.0, 0.0, 0.0)]),
    ];
    let mut adds: Vec<Manifold> = Vec::new();
    for face in ["front", "right", "back", "left"] {
        let l = if matches!(face, "front" | "back") { w } else { d_ };
        adds.push(on_face(&plaster_timber_texture(cfg, l, FLOOR, HW1, face_ops(&cuts, face), 9.5, 0.6, true, 0.78), face, w, d_));
        for c in face_ops(&cuts, face) {
            body = &body - &on_face(c, face, w, d_);
        }
        if matches!(face, "left" | "right") {
            adds.push(on_face(&lattice_screen(cfg, 0.0, 15.0, 10.0, 10.0, T), face, w, d_));
        }
        if face == "back" {
            for u_ in [-11.0, 11.0] {
                adds.push(on_face(&lattice_screen(cfg, u_, 17.0, 8.0, 8.0, T), face, w, d_));
            }
        }
    }
    // front: heavy lintel and jamb posts, two lattice screens slid aside on their rails
    let bw = cfg.pick(1.6, 1.8);
    let mut front = vec![bx(-DW1 / 2.0 - 1.0, DW1 / 2.0 + 1.0, -0.8, T, FLOOR + 30.5, FLOOR + 33.0)];
    for s in [-1.0, 1.0] {
        front.push(bx(
            s * (DW1 / 2.0 + bw / 2.0) - bw / 2.0 - 0.2,
            s * (DW1 / 2.0 + bw / 2.0) + bw / 2.0 + 0.2,
            -0.8,
            T,
            FLOOR,
            FLOOR + 30.6,
        ));
    }
    let sp = shoji_panel(cfg, DW1 / 2.0 + 1.0, DW1 / 2.0 + 1.0 + 8.4, FLOOR + 0.2, FLOOR + 30.2, 10.0);
    front.extend([sp.clone(), sp.mirror([1.0, 0.0, 0.0])]);
    adds.push(on_face(&union(&front), "front", w, d_));
    let body = union(&[vec![body], adds].concat());
    let body = diff(&body, &[floorboards(w, d_, FLOOR, T, 3.0)]);
    union(&[body, hall_interior(cfg)])
}

/// Board porch roof on two posts over the veranda (world coordinates, front = -Y). The roof
/// board slopes from the wall to a beam on the posts; its flat underside bridges about 7 mm.
fn porch(cfg: &Cfg, x0: f64, x1: f64, y_wall: f64, z_deck: f64) -> (Manifold, f64, f64) {
    // beam line
    let yb = y_wall - (VD - 1.0);
    // beam top
    let pz = z_deck + 33.0;
    let pr = cfg.pick(0.9, 1.0);
    let posts = [x0 + 1.4, x1 - 1.4]
        .into_iter()
        .map(|x| cyl(x, yb, z_deck - 0.2, pr * 1.05, pz - z_deck + 0.2, cfg.seg(16)))
        .collect::<Vec<_>>();
    let bases =
        [x0 + 1.4, x1 - 1.4].into_iter().map(|x| cyl(x, yb, z_deck - 0.01, pr + 0.6, 0.8, cfg.seg(16))).collect::<Vec<_>>();
    let beam = bx(x0, x1, yb - 0.9, yb + 0.9, pz - 1.8, pz);
    let th = cfg.fdm_min(1.4, 1.6);
    // board top at the wall
    let zw = pz + 3.0;
    let out = y_wall - (yb - 1.6);
    let k = 3.0 / (y_wall - yb);
    let prof = vec![[y_wall + 0.05, zw], [yb - 1.6, zw - k * out], [yb - 1.6, zw - k * out - th], [y_wall + 0.05, zw - th]];
    let board = prism(&prof, x0 - 1.0, x1 + 1.0);
    let g = cfg.pick(0.34, 0.6);
    let board = diff(
        &board,
        &arange(x0 + 1.0, x1, 2.0)
            .into_iter()
            .map(|x| rod(v(x, y_wall + 0.1, zw + 0.05), v(x, yb - 1.7, zw - k * (out + 0.1) + 0.05), g / 2.0, 8))
            .collect::<Vec<_>>(),
    );
    // rafter ends under the board, a short tie from each post into the wall
    let ties =
        [x0 + 1.4, x1 - 1.4].into_iter().map(|x| bx(x - 0.6, x + 0.6, yb, y_wall + 0.1, pz - 3.8, pz - 2.6)).collect::<Vec<_>>();
    (union(&[posts, bases, vec![beam, board], ties].concat()), yb, pz)
}

/// Slatted offering box: a plank chest with corner bindings and a slatted, gently sloped top.
fn offering_box(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let (bw, bd, bh) = (10.0, 4.6, 5.0);
    let body = bx(x - bw / 2.0, x + bw / 2.0, y - bd / 2.0, y + bd / 2.0, z, z + bh);
    let g = cfg.pick(0.34, 0.6);
    let body = diff(
        &body,
        &[z + 1.7, z + 3.4]
            .into_iter()
            .map(|zz| {
                bx(x - bw / 2.0 - 0.1, x + bw / 2.0 + 0.1, y - bd / 2.0 - 0.1, y - bd / 2.0 + 0.3, zz - g / 2.0, zz + g / 2.0)
            })
            .collect::<Vec<_>>(),
    );
    // top: a frame with slats (triangular ridges along X) between, the slots reading as dark lines
    let fr = cfg.fdm_min(0.8, 1.1);
    let top = bx(x - bw / 2.0 - 0.3, x + bw / 2.0 + 0.3, y - bd / 2.0 - 0.3, y + bd / 2.0 + 0.3, z + bh, z + bh + 0.6);
    let rim = &top.translate(0.0, 0.0, 0.6)
        - &bx(x - bw / 2.0 + fr, x + bw / 2.0 - fr, y - bd / 2.0 + fr, y + bd / 2.0 - fr, z, z + 10.0);
    let pitch = cfg.pick(0.9, 1.2);
    let mut slats: Vec<Manifold> = Vec::new();
    for yy in arange(y - bd / 2.0 + fr + pitch / 2.0, y + bd / 2.0 - fr, pitch) {
        slats.push(prism(
            &[[yy - pitch / 2.0, z + bh + 0.55], [yy + pitch / 2.0, z + bh + 0.55], [yy, z + bh + 1.0]],
            x - bw / 2.0 + fr - 0.05,
            x + bw / 2.0 - fr + 0.05,
        ));
    }
    let cb = cfg.pick(0.35, 0.5);
    let corners = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(bx(
                    x + sx * bw / 2.0 - (if sx > 0.0 { 1.0 } else { 0.0 }) - cb * (sx < 0.0) as i64 as f64,
                    x + sx * bw / 2.0 + (if sx > 0.0 { cb } else { 1.0 }),
                    y + sy * bd / 2.0 - (if sy > 0.0 { 1.0 } else { 0.0 }) - cb * (sy < 0.0) as i64 as f64,
                    y + sy * bd / 2.0 + (if sy > 0.0 { cb } else { 1.0 }),
                    z,
                    z + bh + 1.2,
                ));
            }
        }
        list
    };
    let feet = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            bx(
                x + s * (bw / 2.0 - 1.2) - 0.8,
                x + s * (bw / 2.0 - 1.2) + 0.8,
                y - bd / 2.0 - 0.2,
                y + bd / 2.0 + 0.2,
                z - 0.01,
                z + 0.8,
            )
        })
        .collect::<Vec<_>>();
    union(&[vec![body, top, rim], slats, corners, feet].concat())
}

/// Round bell hung under the porch beam, with a thick twisted rope and two cloth streamers
/// falling to the deck, where the rope ends in a flared tassel resting on the boards.
fn bell_rope(cfg: &Cfg, x: f64, y: f64, z_beam: f64, z_deck: f64) -> Manifold {
    let rb = 1.9;
    // bell center
    let zb = z_beam - 1.4 - rb;
    let hanger = cyl(x, y, zb + rb - 0.3, cfg.fdm_min(0.6, 0.7), z_beam - (zb + rb - 0.3) + 0.3, cfg.seg(48));
    let bell = sphere(rb, cfg.seg(32)).translate(x, y, zb);
    let g = cfg.pick(0.3, 0.45);
    let belt = &cyl(x, y, zb - g / 2.0, rb + 0.3, g, cfg.seg(48)) - &cyl(x, y, zb - 1.0, rb - 0.35, 2.0, cfg.seg(48));
    let slot = bx(x - rb - 1.0, x + rb + 1.0, y - cfg.pick(0.35, 0.5), y + cfg.pick(0.35, 0.5), zb - rb - 0.1, zb - rb * 0.45);
    let bell = diff(&(&bell + &belt), &[slot]);
    let rr = cfg.r_haft(0.8);
    let (z_top, z_bot) = (zb - rb + 0.6, z_deck + 2.4);
    let rope = cyl(x, y, z_bot, rr, z_top - z_bot, cfg.seg(14));
    let mut parts = vec![hanger, bell, rope];
    // twist: two helical strands of beads
    if !cfg.fdm {
        let n = ((z_top - z_bot) / 0.75) as i64;
        for k in 0..n {
            for ph0 in [0.0, PI] {
                let ph = ph0 + k as f64 * 0.9;
                let zz = z_bot + (k as f64 + 0.5) * (z_top - z_bot) / n as f64;
                parts.push(sphere(rr * 0.55, 10).translate(x + rr * 0.7 * ph.cos(), y + rr * 0.7 * ph.sin(), zz));
            }
        }
    }
    let tassel = cone(x, y, z_deck - 0.01, rr * 2.1, rr * 1.05, 2.5, cfg.seg(20));
    let knot = sphere(rr * 1.5, cfg.seg(16)).translate(x, y, z_bot + 0.6);
    parts.extend([tassel, knot]);
    // two cloth streamers hung from the bell's hanger, flat against the rope's sides
    let st = cfg.fdm_min(0.6, 1.0);
    let sw = cfg.pick(1.2, 1.5);
    for s in [-1.0, 1.0] {
        let x0 = x + s * (rr - 0.15);
        parts.push(bx(x0.min(x0 + s * st), x0.max(x0 + s * st), y - sw / 2.0, y + sw / 2.0, z_bot + 5.0, zb - rb + 1.5));
    }
    union(&parts)
}

/// Dressed-stone platform under the sanctuary, from y_c - 18.5 to y_c + 13.5.
fn platform(cfg: &Cfg, rng: &mut Rng, y_c: f64) -> Manifold {
    let (x0, x1, y0, y1) = (-18.5, 18.5, y_c - 18.5, y_c + 13.5);
    let plat = bx(x0, x1, y0, y1, 0.5, ZS);
    let (l1, l2) = (x1 - x0, y1 - y0);
    let mut texs: Vec<Manifold> = Vec::new();
    for (i, face) in ["front", "right", "back", "left"].into_iter().enumerate() {
        let l = if matches!(face, "front" | "back") { l1 } else { l2 };
        let tex = ashlar_texture(cfg, l, 0.5, ZS, rng, (i % 2) as i64, false, false, Some([2.4, 2.5]), [6.0, 8.5]);
        texs.push(on_face(&tex, face, l1, l2));
    }
    let plat = union(
        &[vec![plat], texs.iter().map(|t| t.translate((x0 + x1) / 2.0, (y0 + y1) / 2.0, 0.0)).collect::<Vec<_>>()].concat(),
    );
    // flagstone joints on the top
    let g = cfg.pick(0.3, 0.5);
    let mut joints = arange(x0 + 4.6, x1 - 1.0, 4.6)
        .into_iter()
        .map(|x| bx(x - g / 2.0, x + g / 2.0, y0 + 0.4, y1 - 0.4, ZS - 0.3, ZS + 1.0))
        .collect::<Vec<_>>();
    for y in arange(y0 + 5.0, y1 - 1.0, 5.0) {
        joints.push(bx(x0 + 0.4, x1 - 0.4, y - g / 2.0, y + g / 2.0, ZS - 0.3, ZS + 1.0));
    }
    diff(&plat, &joints)
}

/// Raised floor understructure, railed veranda and front stair (world coordinates).
fn sanctuary_base(cfg: &Cfg, y_c: f64) -> Manifold {
    let (w, d_) = (W2, D2);
    // underside of the sanctuary floor slab
    let zb = ZF - FLOOR;
    let (x0, x1, y0, y1) = (-w / 2.0 - RV, w / 2.0 + RV, y_c - d_ / 2.0 - RV, y_c + d_ / 2.0 + RV);
    let mut parts: Vec<Manifold> = Vec::new();
    // posts on a grid under the floor and the veranda (bridges stay well under 15 mm)
    let pr = cfg.pick(0.9, 1.0);
    let xs = linspace(x0 + 1.0, x1 - 1.0, 6).collect::<Vec<_>>();
    let ys = linspace(y0 + 1.0, y1 - 1.0, 4).collect::<Vec<_>>();
    for x in xs.iter().copied() {
        for y in ys.iter().copied() {
            parts.push(cyl(x, y, ZS - 0.2, pr, zb - ZS + 0.4, cfg.seg(16)));
        }
    }
    // ground sills between the posts along X
    for y in ys.iter().copied() {
        parts.push(bx(x0 + 1.0, x1 - 1.0, y - 0.7, y + 0.7, ZS - 0.01, ZS + 1.0));
    }
    // veranda deck ring at floor level (boards with grooves), the sanctuary floor slab sits in its middle
    let th = cfg.fdm_min(1.6, 1.8);
    let deck = bx(x0, x1, y0, y1, ZF - th, ZF);
    let g = cfg.pick(0.34, 0.6);
    let deck = diff(
        &deck,
        &arange(x0 + 1.2, x1, 2.4)
            .into_iter()
            .map(|x| bx(x - g / 2.0, x + g / 2.0, y0 - 1.0, y1 + 1.0, ZF - 0.3, ZF + 1.0))
            .collect::<Vec<_>>(),
    );
    let beam = &bx(x0, x1, y0, y1, zb - 1.2, zb + 0.01) - &bx(x0 + 1.6, x1 - 1.6, y0 + 1.6, y1 - 1.6, zb - 2.0, zb + 1.0);
    parts.extend([deck, beam]);
    // railing: posts and two rails round the veranda, open at the stair
    let rp = cfg.fdm_min(0.9, 1.1);
    let rh = 5.5;
    let sx = DW2 / 2.0 + 1.5;
    let (rx0, rx1, ry0, ry1) = (x0 + rp / 2.0 + 0.2, x1 - rp / 2.0 - 0.2, y0 + rp / 2.0 + 0.2, y1 - rp / 2.0 - 0.2);
    let mut rails: Vec<Manifold> = Vec::new();
    for [[ax, ay], [bx_, by]] in [
        [[rx0, ry0], [-sx, ry0]],
        [[sx, ry0], [rx1, ry0]],
        [[rx1, ry0], [rx1, ry1]],
        [[rx1, ry1], [rx0, ry1]],
        [[rx0, ry1], [rx0, ry0]],
    ] {
        let l = (bx_ - ax).hypot(by - ay);
        let n = ((l / 5.5).round_ties_even() as i64).max(1);
        for i in 0..n + 1 {
            let (px, py) = (ax + (bx_ - ax) * i as f64 / n as f64, ay + (by - ay) * i as f64 / n as f64);
            rails.push(bx(px - rp / 2.0, px + rp / 2.0, py - rp / 2.0, py + rp / 2.0, ZF - 0.1, ZF + rh + 0.4));
        }
        for [zr, hh] in [[ZF + rh, cfg.fdm_min(0.9, 1.1)], [ZF + rh * 0.45, cfg.fdm_min(0.7, 1.0)]] {
            rails.push(bx(
                ax.min(bx_) - rp / 2.0,
                ax.max(bx_) + rp / 2.0,
                ay.min(by) - rp / 2.0,
                ay.max(by) + rp / 2.0,
                zr,
                zr + hh,
            ));
        }
    }
    // caps on the four stair-side posts
    let caps = [-1.0, 1.0]
        .into_iter()
        .map(|s| sphere(0.9, 14).scale(1.0, 1.0, 1.3).translate(s * sx, ry0, ZF + rh + 0.9))
        .collect::<Vec<_>>();
    parts.extend(rails);
    parts.extend(caps);
    // straight stair from the veranda down to the platform, with string boards
    let (run, nst) = (6.0, 5);
    let sw = DW2 / 2.0 + 0.6;
    let rise = (ZF - ZS) / nst as f64;
    for i in 0..nst {
        let ya = y0 - run + i as f64 * run / nst as f64;
        parts.push(bx(-sw, sw, ya, y0 + 0.01, ZS - 0.01, ZS + rise * (i as f64 + 1.0)));
    }
    let strings = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            prism(
                &[[y0 - run - 0.3, ZS - 0.01], [y0 + 0.01, ZS - 0.01], [y0 + 0.01, ZF + 0.6], [y0 - run - 0.3, ZS + rise + 0.6]],
                s * sw - (if s > 0.0 { cfg.fdm_min(0.8, 1.0) } else { 0.0 }),
                s * sw + (if s < 0.0 { cfg.fdm_min(0.8, 1.0) } else { 0.0 }),
            )
        })
        .collect::<Vec<_>>();
    parts.extend(strings);
    union(&parts)
}

/// Face-local vertical plank grooves (cut) for the sanctuary's plain board walls.
fn plank_texture(cfg: &Cfg, l: f64, z0: f64, z1: f64) -> Vec<Manifold> {
    let g = cfg.pick(0.3, 0.5);
    arange(-l / 2.0 + 2.4, l / 2.0 - 1.0, 2.4)
        .into_iter()
        .map(|u| bx(u - g / 2.0, u + g / 2.0, -0.1, 0.3, z0, z1))
        .collect::<Vec<_>>()
}

fn sanctuary_interior(cfg: &Cfg) -> Manifold {
    let (ix, iy) = (W2 / 2.0 - T, D2 / 2.0 - T);
    let zf = FLOOR;
    let mut parts: Vec<Manifold> = Vec::new();
    // altar dais along the back wall with a nosing
    let dy0 = iy - 6.0;
    let dais = bx(-ix + 0.01, ix - 0.01, dy0, iy + 0.01, zf - 0.01, zf + 3.0);
    let nose = bx(-ix + 0.01, ix - 0.01, dy0 - 0.4, dy0 + cfg.fdm_min(1.0, 1.2), zf + 2.0, zf + 3.0);
    parts.extend([dais, nose]);
    let z = zf + 3.0;
    // small closed shrine cabinet: plinth, body with two closed doors, tiny gabled cap
    let (cx, cy) = (0.0, iy - 3.0);
    let cab = &bx(cx - 3.0, cx + 3.0, cy - 2.4, cy + 2.4, z - 0.01, z + 1.0)
        + &bx(cx - 2.4, cx + 2.4, cy - 1.9, cy + 1.9, z + 0.99, z + 7.5);
    let g = cfg.pick(0.3, 0.45);
    let cab = diff(&cab, &[bx(cx - g / 2.0, cx + g / 2.0, cy - 2.0, cy - 1.6, z + 1.6, z + 6.8)]);
    let frame = bx(cx - 2.6, cx + 2.6, cy - 2.1, cy - 1.8, z + 6.6, z + 7.4);
    let handles = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(cx + s * 0.9 - 0.3, cx + s * 0.9 + 0.3, cy - 2.4, cy - 1.85, z + 3.8, z + 4.8))
        .collect::<Vec<_>>();
    let fa = cfg.fdm_min(0.6, 1.0);
    let cap = prism(
        &[[cy - 3.0, z + 7.4], [cy + 3.0, z + 7.4], [cy + 3.0, z + 7.4 + fa], [cy, z + 9.6 + fa * 0.5], [cy - 3.0, z + 7.4 + fa]],
        cx - 3.2,
        cx + 3.2,
    );
    let ridge = cyl_x(cy, z + 9.5, 0.45, cx - 3.4, cx + 3.4, 12);
    parts.extend([cab, frame, cap, ridge]);
    parts.extend(handles);
    // round mirror on a stand to the left of the cabinet, facing the doors
    let (mx, my) = (-6.5, iy - 3.2);
    parts.push(bx(mx - 1.8, mx + 1.8, my - 1.4, my + 1.4, z - 0.01, z + 0.8));
    parts.push(bx(mx - 0.5, mx + 0.5, my - 0.5, my + 0.5, z + 0.7, z + 3.0));
    let mt = cfg.fdm_min(0.8, 1.4);
    let mirror = cyl_y(mx, z + 5.0, 2.4, my - mt / 2.0, my + mt / 2.0, cfg.seg(48));
    let rim = &cyl_y(mx, z + 5.0, 2.4, my - mt / 2.0 - 0.3, my - mt / 2.0 + 0.01, cfg.seg(48))
        - &cyl_y(mx, z + 5.0, 1.6, my - 2.0, my, cfg.seg(48));
    parts.extend([mirror, rim]);
    // two vases of evergreen branches, right side and before the mirror
    for [vx, vy] in [[6.5, iy - 3.0], [4.0, iy - 3.2]] {
        parts.push(&cone(vx, vy, z - 0.01, 1.0, 0.75, 3.2, 20) + &cone(vx, vy, z + 3.1, 0.75, 1.0, 0.6, 20));
        for ang in [-25.0_f64, 10.0, 35.0] {
            let a = ang.to_radians();
            let tip = [vx + 2.6 * a.sin(), vy - 0.6, z + 3.6 + 3.0];
            parts.push(rod(v(vx, vy, z + 3.4), V3(tip), cfg.r_haft(0.4), 10));
            parts.push(at(&sphere(1.0, 14).scale(1.0, 0.6, 1.3), V3(tip)));
        }
    }
    // straw mat before the dais
    parts.push(bx(-4.0, 4.0, dy0 - 5.5, dy0 - 0.8, zf - 0.01, zf + 0.6));
    union(&parts)
}

/// Sanctuary walls in local coordinates: shell from z = 0, floor top at FLOOR.
fn sanctuary(cfg: &Cfg) -> Manifold {
    let (w, d_) = (W2, D2);
    let body = shell(w, d_, HW2, T, FLOOR, 0.0);
    let door = Opening { kind: "door", u: 0.0, z0: FLOOR, w: DW2, h: 30.0, leaf: "both", ..Opening::default() };
    let mut cuts: Vec<Manifold> = Vec::new();
    let mut grooves: Vec<Manifold> = Vec::new();
    let mut adds: Vec<Manifold> = Vec::new();
    for face in ["front", "right", "back", "left"] {
        let l = if matches!(face, "front" | "back") { w } else { d_ };
        let mut gs = plank_texture(cfg, l, FLOOR + 0.5, HW2 - 3.0);
        if face == "front" {
            let dc = opening_cut(cfg, &door, T);
            gs = gs.iter().map(|g| g - &bx(-DW2 / 2.0 - 4.0, DW2 / 2.0 + 4.0, -2.0, 2.0, -1.0, HW2)).collect::<Vec<_>>();
            cuts.push(on_face(&dc, face, w, d_));
            adds.push(on_face(&opening_dress(cfg, &door, "plank", T), face, w, d_));
        }
        for g in &gs {
            grooves.push(on_face(g, face, w, d_));
        }
        // corner posts and a head beam
        let bw = cfg.pick(1.6, 1.8);
        // narrower front posts clear the open door leaves
        let pw = if face == "front" { 1.4 } else { 2.4 };
        let frame = vec![
            bx(-l / 2.0 - 0.4, -l / 2.0 - 0.4 + pw, -0.7, 0.3, 0.0, HW2),
            bx(l / 2.0 + 0.4 - pw, l / 2.0 + 0.4, -0.7, 0.3, 0.0, HW2),
            bx(-l / 2.0, l / 2.0, -0.7, 0.3, HW2 - 3.0, HW2 - 3.0 + bw),
        ];
        adds.push(on_face(&union(&frame), face, w, d_));
    }
    let body = diff(&body, &[cuts, grooves].concat());
    let body = union(&[vec![body], adds].concat());
    let body = diff(&body, &[floorboards(w, d_, FLOOR, T, 3.0)]);
    union(&[body, sanctuary_interior(cfg)])
}

fn walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let za_ = za(cfg);
    let (hx, hy) = (25.3, 38.0);
    let plate = bx(-hx, hx, -hy, hy, 0.0, za_);
    let (rp, rw, rd) = (cfg.pick(1.6, 2.4), cfg.pick(0.6, 1.0), cfg.pick(0.4, 0.5));
    let rakes = arange(-hy + 1.8, hy - 1.2, rp)
        .into_iter()
        .map(|y| bx(-hx - 0.1, hx + 0.1, y - rw / 2.0, y + rw / 2.0, za_ - rd, za_ + 1.0))
        .collect::<Vec<_>>();
    // path and veranda
    let keep = vec![
        bx(-12.0, 12.0, -hy - 1.0, -24.0, -1.0, 5.0),
        bx(-W1 / 2.0 - 1.0, W1 / 2.0 + 1.0, -24.0 - VD - 1.0, -1.0, -1.0, 5.0),
        bx(-19.0, 19.0, Y2 - 19.0, Y2 + 14.0, -1.0, 5.0),
    ];
    let plate = diff(&plate, &[diff(&union(&rakes), &keep)]);
    // packed earth between the halls
    let plate = diff(&plate, &[pits(cfg, -22.0, 22.0, -2.0, Y2 - 18.6, za_, rng, 0.3)]);
    // flagstone path from the front edge to the veranda step
    let mut path: Vec<Manifold> = Vec::new();
    // veranda front edge
    let yv = Y1 - D1 / 2.0 - VD;
    for (k, ya) in arange(-hy + 0.4, yv - 3.0, 3.4).into_iter().enumerate() {
        let off = 0.7 * modulo(k as f64, 2.0);
        path.push(bx(-4.6 + off, 4.6 - off * 0.5, ya, ya + 3.0, 0.0, za_ + 0.4));
    }
    // worship hall on its plinth, veranda in front
    let plinth = bx(-W1 / 2.0 - 0.8, W1 / 2.0 + 0.8, Y1 - D1 / 2.0 - 0.8, Y1 + D1 / 2.0 + 0.8, 0.4, ZP);
    let mut texs: Vec<Manifold> = Vec::new();
    for (i, face) in ["right", "back", "left"].into_iter().enumerate() {
        let l = if face == "back" { W1 + 1.6 } else { D1 + 1.6 };
        let tex = ashlar_texture(cfg, l, 0.4, ZP, rng, (i % 2) as i64, false, false, Some([1.8, 1.9]), [6.0, 8.5]);
        texs.push(on_face(&tex, face, W1 + 1.6, D1 + 1.6).translate(0.0, Y1, 0.0));
    }
    let hall_ = hall(cfg).translate(0.0, Y1, ZP - FLOOR);
    let yw = Y1 - D1 / 2.0;
    let deck = bx(-W1 / 2.0, W1 / 2.0, yv, yw + 0.1, 0.4, ZP);
    let g = cfg.pick(0.34, 0.6);
    let deck = diff(
        &deck,
        &arange(-W1 / 2.0 + 2.4, W1 / 2.0 - 0.5, 2.4)
            .into_iter()
            .map(|x| bx(x - g / 2.0, x + g / 2.0, yv - 1.0, yw, ZP - 0.3, ZP + 1.0))
            .collect::<Vec<_>>(),
    );
    let nosing = bx(-W1 / 2.0, W1 / 2.0, yv - 0.5, yv + 1.2, ZP - 1.4, ZP);
    let step = bx(-7.0, 7.0, yv - 3.0, yv + 0.1, 0.0, ZP * 0.5);
    let (porch_, yb, pz) = porch(cfg, -W1 / 2.0 + 0.5, W1 / 2.0 - 0.5, yw, ZP);
    let obox = offering_box(cfg, 0.0, yw - 2.4, ZP);
    let rope = bell_rope(cfg, 0.0, yb + 0.6, pz - 1.8, ZP);
    // inner sanctuary on its platform
    let platform_ = platform(cfg, rng, Y2);
    let under = sanctuary_base(cfg, Y2);
    let sanct = sanctuary(cfg).translate(0.0, Y2, ZF - FLOOR);
    let lanterns = [-1.0, 1.0].into_iter().map(|s| teahouse_lantern(cfg, s * 22.0, Y2 - 14.0)).collect::<Vec<_>>();
    union(
        &[
            vec![plate],
            path,
            vec![plinth],
            texs,
            vec![hall_, deck, nosing, step, porch_, obox, rope, platform_, under, sanct],
            lanterns.iter().map(|ln| ln.translate(0.0, 0.0, za_ - 0.2)).collect::<Vec<_>>(),
        ]
        .concat(),
    )
}

fn hall_roof(cfg: &Cfg) -> Manifold {
    let (roof, info) = hip_roof(cfg, W1, D1, HW1, "tile", Some(7.5), OE1, 0.5, 1.45, 1.6, 1.6, None, T, 3.0, Some(2.2), DRESS);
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
    diff(&roof, &cuts).translate(0.0, Y1, ZP - FLOOR)
}

/// Straight steep thatch gable roof with crossed ridge timbers at both gables and round
/// billets laid across the ridge.
fn sanctuary_roof(cfg: &Cfg) -> Manifold {
    let (roof, info) =
        hip_roof(cfg, W2, D2, HW2, "thatch", Some(0.0), OE2, 1.05, 1.25, 1.0, 0.0, Some(2.6), T, 3.0, Some(0.0), DRESS);
    let (xg, b) = (info.gable_x, info.b);
    let outline = gable_outline(&info, 32);
    let zr = info.ridge_top;
    // lower corner of the gable triangle (+y side)
    let [yg, zg] = outline[0];
    let ztop = outline.iter().copied().map(|[_, z]| z).fold(f64::NEG_INFINITY, f64::max);
    let mut parts = vec![roof];
    // crossed timbers: on each gable, two boards along the roof edges crossing above the ridge
    // thickness (along X)
    let bt = cfg.fdm_min(1.0, 1.2);
    // depth, perpendicular to the slope
    let bh = cfg.pick(1.4, 1.6);
    // rise past the ridge line
    let ext = 7.0;
    let sl = (ztop - zg) / yg;
    for sx in [-1.0, 1.0] {
        let xin = sx * xg;
        let [xa, xb] = minmax(xin - sx * 0.6, xin + sx * bt);
        // board from the eave corner of the gable up across the ridge line to the far side
        for sy in [-1.0, 1.0] {
            let (y_lo, z_lo) = (sy * (yg + 0.3), zg - 0.6);
            let dy = ext / 1.0_f64.hypot(sl);
            let (y_hi, z_hi) = (-sy * dy, ztop + sl * dy);
            // outward normal of the slope (y, z)
            let n = v(0.0, sy * sl, 1.0) / 1.0_f64.hypot(sl);
            let p0 = [y_lo, z_lo];
            let p1 = [y_hi, z_hi];
            let off = [n[1] * bh, n[2] * bh];
            let poly = vec![p0, p1, [p1[0] + off[0], p1[1] + off[1]], [p0[0] + off[0], p0[1] + off[1]]];
            let board = prism(&poly, xa, xb);
            // vertical cut at the top end (a flat-topped fork tip) so no knife edge remains
            let board = &board ^ &bx(xa - 1.0, xb + 1.0, -b - 5.0, b + 5.0, 0.0, z_hi + bh * 0.6);
            parts.push(board);
        }
    }
    // billets across the ridge
    let rb = cfg.pick(1.15, 1.3);
    for x in linspace(-xg + 3.6, xg - 3.6, 5) {
        parts.push(cyl_y(x, zr + rb - 0.5, rb, -3.0, 3.0, cfg.seg(20)));
        let bl = cfg.fdm_min(0.6, 1.1);
        // bound ends
        for yy in [-3.0, 3.0] {
            parts.push(cyl_y(
                x,
                zr + rb - 0.5,
                rb + 0.25,
                if yy > 0.0 { yy - bl } else { yy },
                if yy > 0.0 { yy } else { yy + bl },
                cfg.seg(20),
            ));
        }
    }
    union(&parts).translate(0.0, Y2, ZF - FLOOR)
}
