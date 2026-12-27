//! Mountain Stone Town (#167): Pass Gatehouse (`mtn_gatehouse`, #174).
//!
//! A fortified gate closing a mountain pass, 3x2 squares. The road runs along Y (front = -Y).
//! Four prints:
//!
//!     gate         - a gravel plate with a cobbled road running through. Two square ashlar towers
//!                    with battered plinths stand either side of a 26 mm wide arched passage, so a
//!                    25 mm base walks through. Each tower has blind cross-shaped arrow loops in
//!                    dressed frames on its front, outer and back faces and a plank guard-room door
//!                    with a stone arch in its back face. The gate block between the towers carries a
//!                    voussoir arch with a proud keystone on both faces, a string course carved with a
//!                    chevron band over the front arch, and a crenellated wall-walk. Six murder holes
//!                    go through the passage vault into the wall-walk floor. A slot crosses the
//!                    wall-walk and the vault behind the front arch for the portcullis. Two iron-strapped
//!                    gate leaves stand open, flush against the passage walls behind it.
//!     portcullis   - a separate grid of iron-shod bars with spiked feet, a heavy top beam and a
//!                    lifting ring. It drops into the slot from the wall-walk and rests on the road.
//!     top_left,    - removable battlemented tower tops on 45-degree corbelled undersides, with a
//!     top_right      flagstone floor 25.4 x 32.4 mm inside the parapet (a 25 mm base stands on it),
//!                    a plank hatch, merlons and crenels, and a chevron band on the front face. Each
//!                    locates on a plug that drops into a recess in its tower.
//!
//! Frame: x across the road, y along it, z up; everything stays inside 76.2 x 50.8 mm.
use crate::geom::linspace;
use crate::kits::mountain::{
    arrow_loop, crenel_cuts, crenellate, face_xf, flag_joints, plate_boulder, rune_band, stone, BREAST, MERLON,
};
use crate::kits::village::{arange, bx, cyl, cyl_y, diff, hull, make_room, prism, sphere, union, Opening, CLEAR, T};
use crate::kits::village_walls::{door_leaf, opening_dress, stone_texture};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// passage half-width (tower inner faces)
const PW: f64 = 13.0;
/// tower outer face, tower half-depth
const TX1: f64 = 36.6;
/// tower outer face, tower half-depth
const TY: f64 = 15.0;
/// tower body top (the tops sit on it)
const ZT: f64 = 58.0;
/// plinth batter
const BAT: f64 = 1.5;
/// plate top
const ZG: f64 = 2.0;
/// gate block half-depth
const BY: f64 = 12.0;
/// passage springing line; the semicircular head peaks at ZS + PW
const ZS: f64 = 24.0;
/// wall-walk floor
const ZW: f64 = 42.0;
/// footprint half-sizes
const HX: f64 = 38.1;
/// footprint half-sizes
const HY: f64 = 25.4;
/// voussoir ring depth
const VD: f64 = 3.6;
/// parapet thickness
const PT: f64 = 1.8;
/// portcullis slot center line
const SY: f64 = -7.5;
/// portcullis thickness (along y)
const PC_T: f64 = 1.6;
/// inner edge of a tower top: floor exactly 25.4 across
const TOP_X0: f64 = 9.1;
/// tower-top half-depth (3 mm overhang front and back)
const TOP_Y: f64 = 18.0;
/// tower-top floor
const ZF: f64 = 62.0;
/// portcullis half-width
const PC_HW: f64 = 12.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 174;
    let right = tower(cfg, &mut Rng::new((seed + 1) as u64));
    let left = tower(cfg, &mut Rng::new((seed + 2) as u64)).mirror([1.0, 0.0, 0.0]);
    let gate =
        union(&[plate(cfg, &mut Rng::new((seed + 3) as u64)), right, left, gate_block(cfg, &mut Rng::new((seed + 4) as u64))]);
    let slot = bx(-PW + 0.1, PW - 0.1, SY - PC_T / 2.0 - CLEAR, SY + PC_T / 2.0 + CLEAR, ZG, ZW + 1.0);
    let gate = diff(&gate, &[slot]);
    let top_r = tower_top(cfg, &mut Rng::new((seed + 5) as u64));
    let top_l = tower_top(cfg, &mut Rng::new((seed + 6) as u64)).mirror([1.0, 0.0, 0.0]);
    let box_all = bx(-HX, HX, -HY, HY, -1.0, 200.0);
    let mut pieces = vec![("gate", &gate ^ &box_all), ("portcullis", portcullis(cfg)), ("top_left", top_l), ("top_right", top_r)];
    make_room(&mut pieces, "portcullis", "gate", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn gap(cfg: &Cfg) -> f64 {
    cfg.pick(0.35, 0.7)
}

/// Closed plank door into the guard room, face-local at u = 0, in a stone arch. Returns
/// (adds, cuts, clear).
fn guard_door(cfg: &Cfg, z0: f64) -> [Manifold; 3] {
    let (w, h) = (8.0, 15.0);
    let top = z0 + h - w / 2.0;
    let recess = &bx(-w / 2.0, w / 2.0, -3.0, 1.0, z0, top) + &cyl_y(0.0, top, w / 2.0, -3.0, 1.0, cfg.seg(48));
    let leaf = &bx(-w / 2.0, w / 2.0, 0.4, 1.01, z0, top + w / 2.0)
        ^ &(&bx(-w / 2.0, w / 2.0, 0.0, 2.0, z0, top) + &cyl_y(0.0, top, w / 2.0, 0.0, 2.0, cfg.seg(48)));
    let grooves = [-2.0, 0.0, 2.0].into_iter().map(|x| bx(x - 0.17, x + 0.17, 0.39 - 0.01, 0.7, z0, z0 + h)).collect::<Vec<_>>();
    let leaf = diff(&leaf, &grooves);
    let straps = [z0 + 3.0, z0 + 9.5]
        .into_iter()
        .map(|z| bx(-w / 2.0 + 0.3, w / 2.0 - 0.3, 0.0, 0.45, z, z + cfg.fdm_min(0.9, 1.1)))
        .collect::<Vec<_>>();
    let ring = cyl_y(2.4, z0 + 6.6, 0.7, -0.2, 0.45, 16);
    let dress = opening_dress(cfg, &Opening { kind: "arch_door", u: 0.0, z0: z0, w: w, h: h, ..Opening::default() }, "stone", T);
    let step = stone(-w / 2.0 - 1.4, w / 2.0 + 1.4, ZG - 0.5, z0, 1.6 + BAT, 0.3);
    let clear = bx(-w / 2.0 - 2.8, w / 2.0 + 2.8, -2.0, 0.0, z0 - 0.5, top + w / 2.0 + 2.8);
    [union(&[vec![leaf], straps, vec![ring, dress, step]].concat()), recess, clear]
}

/// Open gate leaf lying flush against the right tower's passage face (x = PW), hung at the
/// back. Face-local on the 'left' face of the right tower; returns (leaf, clear).
fn gate_leaf_on_wall(cfg: &Cfg) -> [Manifold; 2] {
    // face-local u -> world y = -u
    let (u0, u1) = (-9.5, 3.8);
    let z1 = ZG + 22.0;
    let leaf = door_leaf(cfg, u0, u1, ZG + 0.3, z1);
    let hinges =
        [ZG + 5.0, z1 - 5.0].into_iter().map(|z| cyl(u0 + 0.6, -0.6, z - 1.2, cfg.pick(0.6, 0.7), 2.4, 16)).collect::<Vec<_>>();
    let clear = bx(u0 - 0.6, u1 + 0.6, -2.0, 0.0, ZG, z1 + 0.6);
    [union(&[vec![leaf], hinges].concat()), clear]
}

/// Right-hand tower body (x from PW to TX1), with the open gate leaf on its passage face.
fn tower(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x0, x1) = (PW, TX1);
    let body = bx(x0, x1, -TY, TY, 0.0, ZT);
    let plinth = hull(&[bx(x0, x1 + BAT, -TY - BAT, TY + BAT, 0.0, ZG + 0.6), bx(x0, x1, -TY, TY, ZG + 6.0, ZG + 6.01)]);
    let (mut adds, mut cuts, mut faces) = (Vec::new(), Vec::new(), Vec::new());
    for (i, f) in ["front", "right", "back", "left"].into_iter().enumerate() {
        let z0 = if f != "left" { ZG + 6.0 } else { ZG };
        faces.push(stone_texture(
            if matches!(f, "front" | "back") { x1 - x0 } else { 2.0 * TY },
            z0,
            ZT,
            rng,
            (i % 2) as i64,
            [3.0, 3.8],
            [4.0, 7.5],
            gap(cfg),
            cfg.choose([0.15, 0.4], [0.1, 0.25]),
            !cfg.fdm,
            0.0,
        ));
    }
    let (mut cf, mut cr, mut cb) = (Vec::new(), Vec::new(), Vec::new());
    // arrow loops: two up the front face, one on the outer and one on the back face
    for (f, u_, z) in [("front", -2.0, 18.0), ("front", 1.5, 38.0), ("right", 3.0, 28.0), ("back", 4.0, 34.0)] {
        let [fr, ct, cl] = arrow_loop(cfg, u_, z, 9.0);
        adds.push(face_xf(&fr, f, x0, x1, -TY, TY));
        cuts.push(face_xf(&ct, f, x0, x1, -TY, TY));
        if f == "front" {
            cf.push(cl.clone());
        } else if f == "right" {
            cr.push(cl.clone());
        } else {
            cb.push(cl);
        }
    }
    // guard-room door in the back face
    let [dr, rc, cl] = guard_door(cfg, ZG + 0.6);
    adds.push(face_xf(&dr, "back", x0, x1, -TY, TY));
    cuts.push(face_xf(&rc, "back", x0, x1, -TY, TY));
    cb.push(cl);
    // open gate leaf on the passage face
    let [lf, leaf_clear] = gate_leaf_on_wall(cfg);
    adds.push(face_xf(&lf, "left", x0, x1, -TY, TY));
    let mut tex = vec![
        face_xf(&diff(&faces[0], &cf), "front", x0, x1, -TY, TY),
        face_xf(&diff(&faces[1], &cr), "right", x0, x1, -TY, TY),
        face_xf(&diff(&faces[2], &cb), "back", x0, x1, -TY, TY),
        face_xf(&diff(&faces[3], &[leaf_clear]), "left", x0, x1, -TY, TY),
    ];
    // the passage face only shows below the vault and above the wall-walk
    let last = tex.len() - 1;
    tex[last] = diff(&tex[last], &[bx(x0 - 2.0, x0 + 0.01, -BY + 0.01, BY - 0.01, ZS + PW + 1.0, ZW)]);
    // recess for the tower-top plug
    let recess = bx(x0 + 2.4, x1 - 2.4, -TY + 2.4, TY - 2.4, ZT - 2.6, ZT + 1.0);
    diff(&union(&[vec![body, plinth], tex, adds].concat()), &[cuts, vec![recess]].concat())
}

fn plate(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let base = hull(&[bx(-HX, HX, -HY, HY, 0.0, ZG - 0.6), bx(-HX + 0.6, HX - 0.6, -HY + 0.6, HY - 0.6, ZG - 0.01, ZG)]);
    let mut parts = vec![base];
    // cobbled road (setts) through the passage and onto the aprons
    let (sw, sl, g) = (2.9, 2.2, 0.45);
    let xs = arange(-PW + 0.6, PW - sw * 0.5, sw + g);
    let xs = xs.iter().copied().map(|x| x + ((PW - (xs[xs.len() - 1] + sw)) / 2.0)).map(|x| x - 0.0).collect::<Vec<_>>();
    let mut row = 0;
    for y in arange(-HY + 0.9, HY - 0.9 - sl, sl + g) {
        let off = if i64::rem_euclid(row, 2) != 0 { (sw + g) / 2.0 } else { 0.0 };
        for x in xs.iter().copied() {
            let (xa, xb) = ((x + off - 0.3).max(-PW + 0.5), (x + off + sw - 0.3).min(PW - 0.5));
            if xb - xa > 1.2 {
                parts.push(hull(&[
                    bx(xa, xb, y, y + sl, ZG - 0.1, ZG + 0.15),
                    bx(xa + 0.2, xb - 0.2, y + 0.2, y + sl - 0.2, ZG + 0.38, ZG + 0.4),
                ]));
            }
        }
        row += 1;
    }
    // gravel and pebbles on the shoulders
    for _ in 0..140 {
        let (x, y) = (rng.uniform(-HX + 1.2, HX - 1.2), rng.uniform(-HY + 1.2, HY - 1.2));
        if x.abs() < PW + 0.5 || y.abs() < TY + BAT + 0.6 && x.abs() < TX1 + BAT + 0.6 {
            continue;
        }
        let r = rng.uniform(0.45, 0.85);
        parts.push(sphere(r, 12).scale(1.2, 1.0, 0.6).translate(x, y, ZG - 0.1));
    }
    let mut rb = Rng::new(rng.integers(0, 1 << 30) as u64);
    for [x, y, r] in
        [[33.5, 21.5, 2.2], [-34.0, 21.0, 1.9], [25.0, 22.6, 1.3], [-33.5, -21.8, 1.6], [34.6, -22.2, 1.3], [-24.0, 22.8, 1.1]]
    {
        parts.push(plate_boulder(cfg, x, y, r, ZG, &mut rb));
    }
    union(&parts)
}

fn passage_void(cfg: &Cfg, grow: f64, y: f64, x: f64) -> Manifold {
    let head = &cyl_y(0.0, ZS, x + grow, -y, y, cfg.seg(128)) ^ &bx(-60.0, 60.0, -y, y, ZS, 100.0);
    &head + &bx(-x - grow, x + grow, -y, y, -1.0, ZS + 0.01)
}

/// Arch ring of radial voussoirs proud of the gate block face at y_face (s = -1 front, +1
/// back), keystone taller and further out. Returns (ring, cuts).
fn voussoir_ring(cfg: &Cfg, y_face: f64, s: f64) -> (Manifold, Vec<Manifold>) {
    let p = 0.6;
    let [y0, y1] = if s < 0.0 { [y_face - p, y_face + 0.3] } else { [y_face - 0.3, y_face + p] };
    let ring = &(&cyl_y(0.0, ZS, PW + VD, y0, y1, cfg.seg(128)) - &cyl_y(0.0, ZS, PW, y0 - 1.0, y1 + 1.0, cfg.seg(128)))
        ^ &bx(-30.0, 30.0, y0 - 1.0, y1 + 1.0, ZS, 100.0);
    let kp = 1.1;
    let [ky0, ky1] = if s < 0.0 { [y_face - kp, y_face + 0.3] } else { [y_face - 0.3, y_face + kp] };
    let key = hull(&[
        bx(-1.6, 1.6, ky0, ky1, ZS + PW - 0.2, ZS + PW + 0.01),
        bx(-2.3, 2.3, ky0, ky1, ZS + PW + VD, ZS + PW + VD + 0.01),
    ]);
    let mut cuts: Vec<Manifold> = Vec::new();
    if !cfg.fdm {
        let gw = 0.35;
        let n = 11;
        for i in 1..n {
            let a = PI * i as f64 / n as f64;
            if (a - PI / 2.0).abs() < 0.2 {
                continue;
            }
            let j = bx(-gw / 2.0, gw / 2.0, -4.0, 4.0, PW - 1.0, PW + VD + 1.0).rotate(0.0, (PI / 2.0 - a).to_degrees(), 0.0);
            cuts.push(&j.translate(0.0, y_face, ZS) ^ &bx(-30.0, 30.0, y0.min(ky0) - 0.5, y1.max(ky1) + 0.5, ZS, 100.0));
        }
    }
    // springer stones each side
    let spr = vec![
        stone(-PW - VD - 0.4, -PW + 0.01, ZS - 3.2, ZS, p + 0.2, 0.3),
        stone(PW - 0.01, PW + VD + 0.4, ZS - 3.2, ZS, p + 0.2, 0.3),
    ];
    let spr = spr
        .iter()
        .map(|m| if s < 0.0 { m.translate(0.0, y_face, 0.0) } else { m.rotate(0.0, 0.0, 180.0).translate(0.0, y_face, 0.0) })
        .collect::<Vec<_>>();
    (union(&[vec![ring, key], spr].concat()), cuts)
}

fn gate_block(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let blk = bx(-PW - 0.5, PW + 0.5, -BY, BY, 0.0, ZW);
    let mut tex: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let t = stone_texture(
            2.0 * PW,
            ZG,
            ZW - 0.6,
            rng,
            i64::from(s > 0.0),
            [3.0, 3.8],
            [4.0, 7.5],
            gap(cfg),
            cfg.choose([0.15, 0.4], [0.1, 0.25]),
            false,
            0.0,
        );
        let t = diff(&t, &[passage_void(cfg, VD + 0.3, 3.0, PW)]);
        tex.push(if s < 0.0 { t.translate(0.0, -BY, 0.0) } else { t.rotate(0.0, 0.0, 180.0).translate(0.0, BY, 0.0) });
    }
    let (mut rings, mut rcuts) = (Vec::new(), Vec::new());
    for s in [-1.0, 1.0] {
        let (r, c) = voussoir_ring(cfg, s * BY, s);
        rings.push(r);
        rcuts.extend(c);
    }
    // string course over the front arch (carved) and the back arch (plain)
    let scp = cfg.pick(0.6, 1.3);
    let sc = vec![
        bx(-PW - 0.2, PW + 0.2, -BY - scp, -BY + 0.3, ZS + PW + VD - 0.01, ZW + 3.4),
        bx(-PW - 0.2, PW + 0.2, BY - 0.3, BY + 0.6, ZW - 0.6, ZW + 1.4),
    ];
    let sc_cut = rune_band(cfg, -PW + 0.2, PW - 0.2, ZW - 0.5, ZW + 3.3, -BY - scp, 2.6);
    let par = vec![
        crenellate(-PW - 0.2, PW + 0.2, -BY, -BY + PT, ZW - 0.01, 3, "x"),
        crenellate(-PW - 0.2, PW + 0.2, BY - PT, BY, ZW - 0.01, 3, "x"),
    ];
    let m = union(&[vec![blk], tex, rings, sc, par].concat());
    let mut cuts = [vec![passage_void(cfg, 0.0, 40.0, PW)], if cfg.fdm { Vec::new() } else { vec![sc_cut] }, rcuts].concat();
    // murder holes through the vault into the wall-walk
    let mh = cfg.pick(2.6, 3.0);
    let holes = {
        let mut list = Vec::new();
        for x in [-7.0, 0.0, 7.0] {
            for y in [-1.5, 4.5] {
                list.push(bx(x - mh / 2.0, x + mh / 2.0, y - mh / 2.0, y + mh / 2.0, ZS, ZW + 1.0));
            }
        }
        list
    };
    cuts.extend(holes);
    // wall-walk flagstones, kept clear of the holes and slot
    let mut skip = {
        let mut list = Vec::new();
        for x in [-7.0, 0.0, 7.0] {
            for y in [-1.5, 4.5] {
                list.push(bx(x - mh / 2.0 - 0.8, x + mh / 2.0 + 0.8, y - mh / 2.0 - 0.8, y + mh / 2.0 + 0.8, 0.0, 200.0));
            }
        }
        list
    };
    skip.push(bx(-PW - 1.0, PW + 1.0, SY - PC_T / 2.0 - 1.2, SY + PC_T / 2.0 + 1.2, 0.0, 200.0));
    cuts.extend(flag_joints(cfg, -PW - 0.3, PW + 0.3, -BY + PT + 1.0, BY - PT - 1.0, ZW, rng, 4.6, &skip));
    diff(&m, &cuts)
}

/// Removable battlemented top for the right tower (mirrored for the left).
fn tower_top(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (xa, xb) = (TOP_X0, TX1 + BAT);
    let corbel = hull(&[bx(PW, TX1, -TY, TY, ZT, ZT + 0.01), bx(xa, xb, -TOP_Y, TOP_Y, ZF - 0.1, ZF)]);
    let plug = bx(PW + 2.4 + CLEAR, TX1 - 2.4 - CLEAR, -TY + 2.4 + CLEAR, TY - 2.4 - CLEAR, ZT - 2.4, ZT + 0.01);
    let par = vec![
        crenellate(xa, xb, -TOP_Y, -TOP_Y + PT, ZF - 0.01, 3, "x"),
        crenellate(xa, xb, TOP_Y - PT, TOP_Y, ZF - 0.01, 3, "x"),
        crenellate(xa, xa + PT, -TOP_Y, TOP_Y, ZF - 0.01, 4, "y"),
        crenellate(xb - PT, xb, -TOP_Y, TOP_Y, ZF - 0.01, 4, "y"),
    ];
    let top = union(&[vec![corbel, plug], par].concat());
    let mut cuts: Vec<Manifold> = Vec::new();
    // string-course joint and a chevron band on the front face; joint lines on the other faces
    cuts.push(rune_band(cfg, xa + 0.4, xb - 0.4, ZF + 0.3, ZF + 3.6, -TOP_Y, 2.6));
    // ashlar on the back and inner parapet faces (the outer face is the footprint edge and the
    // front carries the chevron band)
    let zt = ZF + BREAST + MERLON - cfg.pick(0.3, 1.2);
    let t = stone_texture(xb - xa, ZF + 0.2, zt, rng, 0, [3.0, 3.8], [4.0, 7.5], gap(cfg), [0.15, 0.35], false, 0.0);
    let t = diff(&face_xf(&t, "back", xa, xb, -TOP_Y, TOP_Y), &crenel_cuts(xa, xb, TOP_Y - PT, TOP_Y + 1.0, ZF - 0.01, 3, "x"));
    let t2 = stone_texture(2.0 * TOP_Y, ZF + 0.2, zt, rng, 0, [3.0, 3.8], [4.0, 7.5], gap(cfg), [0.15, 0.35], false, 0.0);
    let t2 =
        diff(&face_xf(&t2, "left", xa, xb, -TOP_Y, TOP_Y), &crenel_cuts(xa - 1.0, xa + PT, -TOP_Y, TOP_Y, ZF - 0.01, 4, "y"));
    // individual corbel stones set into the 45-degree underside on the front, back and inner sides
    let mut cs: Vec<Manifold> = Vec::new();
    for (f, l) in [("front", TX1 - PW), ("back", TX1 - PW), ("left", 2.0 * TY)] {
        let dep = if f != "left" { 3.0 } else { 3.9 };
        // a prism lying along the slope: its ends are square to the slope, so neither end
        // leaves a thin wedge where it meets the underside
        for u_ in arange(-l / 2.0 + 2.4, l / 2.0 - 1.5, 3.4) {
            let h = ZF - 0.1 - ZT;
            let ln = f64::hypot(dep, h);
            // outward normal of the underside (v, z)
            let (nv, nz) = (-h / ln, -dep / ln);
            let p = |t: f64, o: f64| [-dep * t + nv * o, ZT + h * t + nz * o];
            let st = prism(&[p(0.12, -0.4), p(0.8, -0.4), p(0.8, 0.6), p(0.12, 0.6)], u_ - 0.8, u_ + 0.8);
            cs.push(face_xf(&st, f, PW, TX1, -TY, TY));
        }
    }
    let top = union(&[vec![top, t, t2], cs].concat());
    let (fx0, fx1, fy) = (xa + PT, xb - PT, TOP_Y - PT);
    let hatch_xy = [fx1 - 6.5, fy - 6.5];
    let hatch = bx(hatch_xy[0] - 3.0, hatch_xy[0] + 3.0, hatch_xy[1] - 3.0, hatch_xy[1] + 3.0, ZF - 0.01, ZF + 0.45);
    cuts.extend(flag_joints(
        cfg,
        fx0 - 0.3,
        fx1 + 0.3,
        -fy - 0.3,
        fy + 0.3,
        ZF,
        rng,
        5.4,
        &[bx(hatch_xy[0] - 3.4, hatch_xy[0] + 3.4, hatch_xy[1] - 3.4, hatch_xy[1] + 3.4, 0.0, 200.0)],
    ));
    let planks = [hatch_xy[0] - 1.0, hatch_xy[0] + 1.0]
        .into_iter()
        .map(|x| bx(x - 0.17, x + 0.17, hatch_xy[1] - 3.0, hatch_xy[1] + 3.0, ZF + 0.15, ZF + 1.0))
        .collect::<Vec<_>>();
    let ring = hull(&[
        cyl(hatch_xy[0], hatch_xy[1] - 1.8, ZF + 0.44, 0.9, 0.01, 16),
        cyl(hatch_xy[0], hatch_xy[1] - 1.8, ZF + 0.85, 0.6, 0.01, 16),
    ]);
    let top = diff(&top, &cuts);
    union(&[top, diff(&hatch, &planks), ring])
}

/// Iron-shod timber grid: vertical bars with pyramid spikes, horizontal bars laced through,
/// a heavy top beam with a lifting ring. Stands in the slot (y = SY) resting on the road.
fn portcullis(cfg: &Cfg) -> Manifold {
    let bw = cfg.pick(1.2, 1.3);
    let (z0, zt) = (ZG + 0.05, ZW + 3.2);
    let (y0, y1) = (SY - PC_T / 2.0, SY + PC_T / 2.0);
    let xs = linspace(-PC_HW + bw / 2.0, PC_HW - bw / 2.0, 8).collect::<Vec<_>>();
    // spikes below this
    let zb = z0 + 2.4;
    let tip = cfg.pick(0.35, 0.5);
    let mut parts: Vec<Manifold> = Vec::new();
    for x in xs.iter().copied() {
        parts.push(bx(x - bw / 2.0, x + bw / 2.0, y0, y1, zb, zt - 1.0));
        parts.push(hull(&[
            bx(x - bw / 2.0, x + bw / 2.0, y0, y1, zb, zb + 0.01),
            bx(x - tip, x + tip, SY - tip, SY + tip, z0, z0 + 0.01),
        ]));
    }
    for z in arange(zb + 1.6, zt - 3.0, 4.2) {
        parts.push(bx(-PC_HW, PC_HW, y0 + 0.2, y1 - 0.2, z, z + bw));
    }
    let beam = bx(-PC_HW, PC_HW, y0 - 0.2, y1 + 0.2, zt - 3.0, zt);
    let rings = [-6.0, 6.0]
        .into_iter()
        .map(|x| {
            &cyl_y(x, zt + 1.0, 1.4, SY - 0.45, SY + 0.45, cfg.seg(32))
                - &cyl_y(x, zt + 1.0, 1.4 - cfg.pick(0.7, 1.0), SY - 1.0, SY + 1.0, cfg.seg(32))
        })
        .collect::<Vec<_>>();
    // iron straps where the beam meets the bars
    let straps = xs
        .iter()
        .step_by(7)
        .copied()
        .map(|x| bx(x - bw / 2.0 - 0.2, x + bw / 2.0 + 0.2, y0 - 0.35, y1 + 0.35, zt - 2.6, zt - 1.4))
        .collect::<Vec<_>>();
    union(&[parts, vec![beam], rings, straps].concat())
}
