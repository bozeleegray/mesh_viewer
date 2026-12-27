//! Mountain Stone Town (#167): Stone Guard Tower (`mtn_guard_tower`, #175, 2x2).
//!
//! A square ashlar tower in three stacked prints, so each level's floor lifts off with the story
//! above it and figures can be placed on every level:
//!
//!     ground   - a gravel plate with boulders and stepping flags up to the door. A 40 mm square tower
//!                on a battered plinth with 3.2 mm walls, corner quoins, an arched doorway 11 x 31 mm
//!                (stone jambs and arch ring, iron-strapped plank leaf standing open against the front
//!                wall) and through arrow slits (cross loops in dressed frames, splayed inside). Inside:
//!                a flagstone floor 33.6 mm square, a pole ladder up the back wall, barrels and a crate.
//!     level2   - the upper story with its own plank floor. An open hatch sits over the ground-floor
//!                ladder with its lid flipped back. A string course carved with a chevron band runs
//!                round the foot. Inside: arrow slits on all four walls, a second ladder to the roof
//!                hatch, a spear rack with three spears, a round shield on the wall, barrels and a
//!                crate. At the top a machicolation gallery: corbels on 45-degree undersides carry a
//!                crenellated parapet 4 mm out from the wall, with small pointed arches between them
//!                and open drop holes behind the parapet between every pair of corbels.
//!     roof     - the roof platform, a 3 mm flagstone slab 40 x 40 mm that drops in inside the parapet
//!                (a 25 mm base stands on it with room to spare), with an open hatch and its lid, a
//!                heap of drop-stones and a cauldron on a fire ring. The open hatches come from the flat-roof kit (`vkit_flat.roof_hatch`, #138).
//!
//! Each print locates on the one below with a lip on the wall tops (flush with the inner wall face,
//! 45-degree outer flank) and a matching groove in the underside of the next piece, so every piece prints flat on its floor without supports.
//! Frame: front = -Y, z up; everything stays inside 50.8 x 50.8 mm.
use crate::geom::{modulo, v};
use crate::kits::mountain::{arrow_loop, barrel, face_xf, flag_joints, plate_boulder, rune_band, stone};
use crate::kits::village::{arange, bx, cone, cyl, diff, face_ops, hull, rod, sphere, union, Opening, CLEAR};
use crate::kits::village_flat::roof_hatch;
use crate::kits::village_props::ladder;
use crate::kits::village_walls::{door_leaf, opening_cut, opening_dress, stone_texture};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// tower outer half-size
const S: f64 = 20.0;
/// ground walls top = level2 underside
const Z1: f64 = 40.0;
/// plinth batter
const BAT: f64 = 1.5;
/// plate top
const ZG: f64 = 2.0;
/// ground floor
const ZF0: f64 = 2.4;
/// wall thickness
const TW: f64 = 3.2;
const FACES: [&str; 4] = ["front", "right", "back", "left"];
/// interior half-size (33.6 mm across)
const IS: f64 = 16.8;
const LIP_W: f64 = 1.8;
const LIP_H: f64 = 0.7;
/// footprint half-size (2x2)
const H: f64 = 25.4;
/// floor slab thickness
const FL: f64 = 2.0;
/// level2 walls top = roof slab underside
const Z2: f64 = 76.0;
/// machicolation projection
const OV: f64 = 4.0;
/// parapet thickness
const PT: f64 = 1.8;
/// parapet breast (from Z2) and merlon height above it
const BREAST: f64 = 9.0;
/// parapet breast (from Z2) and merlon height above it
const MERLON: f64 = 5.5;
/// crenel width
const CW: f64 = 4.0;
/// roof slab thickness
const FR: f64 = 3.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 175;
    Ok(Built {
        pieces: vec![
            ("ground", ground_piece(cfg, &mut Rng::new(seed as u64))),
            ("level2", level2_piece(cfg, &mut Rng::new((seed + 1) as u64))),
            ("roof", roof_piece(cfg, &mut Rng::new((seed + 2) as u64))),
        ],
        info: Vec::new(),
    })
}

/// Front doorway, face-local: arched opening 11 x 31 mm with stone jambs, arch ring and the
/// plank leaf standing open against the wall to the left; a threshold stone. (frame, cut, clear)
fn doorway(cfg: &Cfg) -> [Manifold; 3] {
    let o = Opening { kind: "arch_door", u: 0.0, z0: ZF0, w: 11.0, h: 31.0, ..Opening::default() };
    let cut = opening_cut(cfg, &o, TW);
    let dress = opening_dress(cfg, &o, "stone", TW);
    let step = stone(-7.4, 7.4, ZG - 0.6, ZF0, BAT + 1.6, 0.3);
    let clear = bx(-21.0, 8.2, -3.0, 0.0, ZG, ZF0 + 31.0 + 2.6);
    // stands open against the wall, clear of the jamb
    let leaf = door_leaf(cfg, -19.6, -8.9, ZF0, ZF0 + 31.0);
    [union(&[dress, step, leaf]), cut, clear]
}

/// Arrow slit through the wall: dressed frame and cross loop outside, splayed embrasure inside
/// whose head rises at 45 degrees. Face-local; returns (frame, cut, clear).
fn slit(cfg: &Cfg, u_: f64, z0: f64, h: f64) -> [Manifold; 3] {
    let [frame, _, clear] = arrow_loop(cfg, u_, z0, h);
    let w = cfg.pick(1.2, 1.5);
    let zc = z0 + h * 0.55;
    let cut = union(&[
        bx(u_ - w / 2.0, u_ + w / 2.0, -2.0, TW + 1.0, z0, z0 + h),
        bx(u_ - 1.9, u_ + 1.9, -2.0, TW + 1.0, zc - w / 2.0, zc + w / 2.0),
        bx(u_ - w, u_ + w, -2.0, TW + 1.0, z0, z0 + cfg.pick(1.2, 1.5)),
        hull(&[
            bx(u_ - w / 2.0, u_ + w / 2.0, TW * 0.45, TW * 0.45 + 0.01, z0, z0 + h),
            bx(u_ - 2.6, u_ + 2.6, TW + 0.5, TW + 0.51, z0 - 0.6, z0 + h + 1.7),
        ]),
    ]);
    [frame, cut, clear]
}

fn gap(cfg: &Cfg) -> f64 {
    cfg.pick(0.35, 0.7)
}

/// Ashlar on the four outer faces of the +-S box from z0 to z1. openings maps face -> list of
/// (frame, cut, clear) face-local tuples. Returns (adds, cuts).
fn textured_faces(cfg: &Cfg, z0: f64, z1: f64, rng: &mut Rng, openings: &[(&str, Vec<[Manifold; 3]>)]) -> [Vec<Manifold>; 2] {
    let (mut adds, mut cuts) = (Vec::new(), Vec::new());
    for (i, f) in FACES.into_iter().enumerate() {
        let t = stone_texture(
            2.0 * S,
            z0,
            z1,
            rng,
            (i % 2) as i64,
            [3.0, 3.8],
            [4.0, 7.5],
            gap(cfg),
            cfg.choose([0.15, 0.4], [0.1, 0.25]),
            !cfg.fdm,
            0.0,
        );
        let clears = face_ops(&openings, f).iter().map(|o| o[2].clone()).collect::<Vec<_>>();
        adds.push(face_xf(&(if !clears.is_empty() { diff(&t, &clears) } else { t }), f, -S, S, -S, S));
        for [fr, ct, _] in face_ops(&openings, f) {
            adds.push(face_xf(fr, f, -S, S, -S, S));
            cuts.push(face_xf(ct, f, -S, S, -S, S));
        }
    }
    [adds, cuts]
}

/// Square frustum, half-size a0 at z0 to a1 at z1.
fn frustum(a0: f64, a1: f64, z0: f64, z1: f64) -> Manifold {
    hull(&[bx(-a0, a0, -a0, a0, z0, z0 + 0.001), bx(-a1, a1, -a1, a1, z1 - 0.001, z1)])
}

/// Square ring on the wall line: its inner face continues the interior wall face (half-size IS),
/// its outer flank slopes at 45 degrees from IS + w at z to IS + w - h at z + h. grow offsets it
/// outward all round; below extends it under z along the same flank.
fn guard_tower_ring(z: f64, w: f64, h: f64, grow: f64, below: f64) -> Manifold {
    let hh = h + grow;
    let outer = frustum(IS + w + grow + below, IS + w - h, z - below, z + hh);
    &outer - &bx(-(IS - grow), IS - grow, -(IS - grow), IS - grow, z - below - 1.0, z + hh + 1.0)
}

/// Locating lip on a wall top at z: flush with the inner wall face, 45-degree outer flank.
fn lip(z: f64) -> Manifold {
    guard_tower_ring(z, LIP_W, LIP_H, 0.0, 0.0)
}

fn crate_(s: f64) -> Manifold {
    let h = s / 2.0;
    let core = bx(-h, h, -h, h, 0.0, s);
    let mut g: Vec<Manifold> = Vec::new();
    for k in 1..4 {
        let z = s * k as f64 / 4.0;
        g.extend([
            bx(-h - 1.0, h + 1.0, -h - 0.2, -h + 0.25, z - 0.15, z + 0.15),
            bx(-h - 1.0, h + 1.0, h - 0.25, h + 0.2, z - 0.15, z + 0.15),
            bx(-h - 0.2, -h + 0.25, -h - 1.0, h + 1.0, z - 0.15, z + 0.15),
            bx(h - 0.25, h + 0.2, -h - 1.0, h + 1.0, z - 0.15, z + 0.15),
        ]);
        let x = -h + s * k as f64 / 4.0;
        g.push(bx(x - 0.15, x + 0.15, -h - 1.0, h + 1.0, s - 0.25, s + 0.2));
    }
    let core = diff(&core, &g);
    let (e, p) = (1.0, 0.4);
    let mut edges: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            edges.push(bx(
                (sx * (h - e + 0.1)).min(sx * (h + p)),
                (sx * (h - e + 0.1)).max(sx * (h + p)),
                (sy * (h - e + 0.1)).min(sy * (h + p)),
                (sy * (h - e + 0.1)).max(sy * (h + p)),
                0.0,
                s,
            ));
        }
    }
    for z0 in [0.0, s - e] {
        edges.push(&bx(-h - p, h + p, -h - p, h + p, z0, z0 + e) - &bx(-h + e, h - e, -h + e, h - e, z0 - 1.0, z0 + e + 1.0));
    }
    // diagonal braces on two faces
    for sy in [-1.0, 1.0] {
        let l = (s - 2.0 * e).hypot(s - 2.0 * e);
        let br = bx(-l / 2.0, l / 2.0, -0.5, 0.5, -0.5, 0.5).rotate(0.0, -45.0, 0.0).translate(0.0, sy * (h + p - 0.5), s / 2.0);
        edges.push(&br ^ &bx(-h, h, -h - p - 1.0, h + p + 1.0, e - 0.1, s - e + 0.1));
    }
    union(&[vec![core], edges].concat())
}

fn ground_interior(cfg: &Cfg) -> Manifold {
    let mut out = vec![ladder(cfg, [9.0, IS - 4.6, ZF0 - 0.3], [9.0, IS - 0.5, Z1 - 1.4], 6.0, 9, 0.65, 0.5, 0.0)];
    out.extend([barrel(cfg, -IS + 3.2, -IS + 3.2, ZF0 - 0.3, 2.7, 8.4), barrel(cfg, -IS + 3.0, -IS + 9.2, ZF0 - 0.3, 2.4, 7.6)]);
    out.push(crate_(6.0).rotate(0.0, 0.0, 8.0).translate(-IS + 4.8, IS - 4.8, ZF0 - 0.3));
    out.push(crate_(4.6).rotate(0.0, 0.0, -15.0).translate(-IS + 4.8, IS - 4.8, ZF0 + 5.7));
    out.push(barrel(cfg, IS - 3.2, -IS + 3.2, ZF0 - 0.3, 2.6, 8.0));
    union(&out)
}

fn plate(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let base = hull(&[bx(-H, H, -H, H, 0.0, ZG - 0.6), bx(-H + 0.6, H - 0.6, -H + 0.6, H - 0.6, ZG - 0.01, ZG)]);
    let mut parts = vec![base];
    for _ in 0..110 {
        let (x, y) = (rng.uniform(-H + 1.2, H - 1.2), rng.uniform(-H + 1.2, H - 1.2));
        if x.abs().max(y.abs()) < S + BAT + 0.6 || x.abs() < 6.0 && y < -S {
            continue;
        }
        let r = rng.uniform(0.45, 0.85);
        parts.push(sphere(r, 12).scale(1.2, 1.0, 0.6).translate(x, y, ZG - 0.1));
    }
    let mut rb = Rng::new(rng.integers(0, 1 << 30) as u64);
    for [x, y, r] in [[22.6, 22.4, 1.8], [-22.8, 22.6, 1.5], [22.8, -22.6, 1.4], [-23.0, -22.9, 1.2], [12.0, 23.4, 1.0]] {
        parts.push(plate_boulder(cfg, x, y, r, ZG, &mut rb));
    }
    // stepping flags up to the door
    for [y, w, dx] in [[-24.2, 4.6, -0.6], [-23.0, 5.2, 0.7]] {
        if y < -S - BAT - 0.2 {
            parts.push(hull(&[
                bx(dx - w / 2.0, dx + w / 2.0, y - 0.2, y + 1.6, ZG - 0.2, ZG + 0.2),
                bx(dx - w / 2.0 + 0.3, dx + w / 2.0 - 0.3, y + 0.1, y + 1.3, ZG + 0.45, ZG + 0.5),
            ]));
        }
    }
    union(&parts)
}

fn ground_piece(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let body = bx(-S, S, -S, S, 0.0, Z1);
    let plinth = hull(&[bx(-S - BAT, S + BAT, -S - BAT, S + BAT, 0.0, ZG + 0.6), bx(-S, S, -S, S, ZG + 6.0, ZG + 6.01)]);
    let openings = vec![
        ("front", vec![doorway(cfg), slit(cfg, 13.0, 15.0, 10.0)]),
        ("right", vec![slit(cfg, -4.0, 16.0, 10.0)]),
        ("back", vec![slit(cfg, 5.0, 18.0, 10.0)]),
        ("left", vec![slit(cfg, 3.0, 14.0, 10.0)]),
    ];
    let [adds, cuts] = textured_faces(cfg, ZG + 6.0, Z1, rng, &openings);
    let interior = bx(-IS, IS, -IS, IS, ZF0, Z1 + 1.0);
    let floor = flag_joints(cfg, -IS - 0.3, IS + 0.3, -IS - 0.3, IS + 0.3, ZF0, rng, 5.2, &[]);
    let tower = diff(&union(&[vec![body, plinth], adds].concat()), &[cuts, vec![interior], floor].concat());
    let tower = union(&[tower, lip(Z1), ground_interior(cfg)]);
    union(&[plate(cfg, &mut Rng::new(rng.integers(0, 1 << 30) as u64)), tower])
}

/// Hollow square wall from half-size xb outside to xa inside.
fn wall_box(xa: f64, xb: f64, z0: f64, z1: f64) -> Manifold {
    &bx(-xb, xb, -xb, xb, z0, z1) - &bx(-xa, xa, -xa, xa, z0 - 1.0, z1 + 1.0)
}

fn plank_grooves(cfg: &Cfg, z: f64, skip: &[Manifold]) -> Vec<Manifold> {
    let gw = cfg.pick(0.34, 0.55);
    let mut g = arange(-IS + 3.0, IS - 1.0, 3.0)
        .into_iter()
        .map(|x| bx(x - gw / 2.0, x + gw / 2.0, -IS + 0.01, IS - 0.01, z - 0.3, z + 1.0))
        .collect::<Vec<_>>();
    // staggered butt joints
    for (k, x) in arange(-IS, IS - 1.0, 3.0).into_iter().enumerate() {
        let y = -6.0 + 9.0 * modulo(k as f64 * 7.0, 3.0) - 4.0;
        g.push(bx(x, x + 3.0, y - gw / 2.0, y + gw / 2.0, z - 0.3, z + 1.0));
    }
    g.iter().map(|c| diff(c, skip)).collect::<Vec<_>>()
}

/// Corbels under the parapet: seven per side on 45-degree undersides, plus corner blocks.
/// Returns (corbels, arch notches for the parapet underside).
fn corbels() -> (Manifold, Vec<Manifold>) {
    let cw = 2.2;
    let n = 7;
    let span = 2.0 * (S - 2.0);
    let g = (span - n as f64 * cw) / (n as f64 + 1.0);
    let (mut parts, mut notches) = (Vec::new(), Vec::new());
    for f in FACES {
        for k in 0..n {
            let u_ = -S + 2.0 + g + cw / 2.0 + k as f64 * (cw + g);
            let c = hull(&[
                bx(u_ - cw / 2.0, u_ + cw / 2.0, -0.01, 0.3, Z2 - OV - 1.0, Z2 - OV - 0.99),
                bx(u_ - cw / 2.0, u_ + cw / 2.0, -OV, 0.3, Z2 - 1.0, Z2),
            ]);
            parts.push(face_xf(&c, f, -S, S, -S, S));
        }
        for k in 0..n + 1 {
            let u_ = -S + 2.0 + g / 2.0 + k as f64 * (cw + g);
            let a = hull(&[
                bx(u_ - g / 2.0, u_ + g / 2.0, -OV - 1.0, -OV + PT + 0.5, Z2 - 0.5, Z2),
                bx(u_ - 0.01, u_ + 0.01, -OV - 1.0, -OV + PT + 0.5, Z2 + g / 2.0, Z2 + g / 2.0 + 0.01),
            ]);
            notches.push(face_xf(&a, f, -S, S, -S, S));
        }
    }
    let blk =
        hull(&[bx(S - 2.0, S, S - 2.0, S, Z2 - OV - 1.0, Z2 - OV - 0.99), bx(S - 2.0, S + OV, S - 2.0, S + OV, Z2 - 1.0, Z2)]);
    for k in 0..4 {
        parts.push(blk.rotate(0.0, 0.0, 90.0 * k as f64));
    }
    (union(&parts), notches)
}

/// Crenels: five per side, evenly spaced so each side ends in half-merlons that meet at the
/// corners as solid corner merlons; a blind loop in the middle of each merlon.
fn crenel_cuts() -> Vec<Manifold> {
    let a = S + OV;
    let (zm, zt) = (Z2 + BREAST, Z2 + BREAST + MERLON);
    let mut cuts: Vec<Manifold> = Vec::new();
    let k = 5;
    for i in 0..k {
        let c = -a + (i as f64 + 0.5) * 2.0 * a / k as f64;
        cuts.push(bx(c - CW / 2.0, c + CW / 2.0, -a - 1.0, a + 1.0, zm, zt + 1.0));
        cuts.push(bx(-a - 1.0, a + 1.0, c - CW / 2.0, c + CW / 2.0, zm, zt + 1.0));
    }
    cuts
}

fn merlon_loops(cfg: &Cfg) -> Vec<Manifold> {
    let a = S + OV;
    let w = cfg.pick(0.9, 1.0);
    let zm = Z2 + BREAST;
    let mut cuts: Vec<Manifold> = Vec::new();
    for i in 1..5 {
        let u = -a + i as f64 * 2.0 * a / 5.0;
        let lp = bx(u - w / 2.0, u + w / 2.0, -1.0, 0.8, zm + 1.0, zm + MERLON - 1.0);
        for f in FACES {
            cuts.push(face_xf(&lp, f, -a, a, -a, a));
        }
    }
    cuts
}

fn parapet(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let a = S + OV;
    let zt = Z2 + BREAST + MERLON;
    let ring = wall_box(a - PT, a, Z2, zt);
    let cr = crenel_cuts();
    let mut tex: Vec<Manifold> = Vec::new();
    for (i, f) in FACES.into_iter().enumerate() {
        let t = stone_texture(
            2.0 * a,
            Z2 + 3.6,
            if cfg.fdm { Z2 + BREAST - 0.4 } else { zt - 0.3 },
            rng,
            (i % 2) as i64,
            [3.0, 3.8],
            [4.0, 7.5],
            gap(cfg),
            [0.15, 0.35],
            false,
            0.0,
        );
        tex.push(face_xf(&t, f, -a, a, -a, a));
    }
    let tex = diff(&union(&tex), &cr);
    // carved chevron band round the foot of the parapet (resin only), with a bead course under it
    let bands = if cfg.fdm {
        Vec::new()
    } else {
        FACES
            .into_iter()
            .map(|f| face_xf(&rune_band(cfg, -a + 0.6, a - 0.6, Z2 + 0.2, Z2 + 3.4, 0.0, 2.6), f, -a, a, -a, a))
            .collect::<Vec<_>>()
    };
    diff(&union(&[ring, tex]), &[cr, if cfg.fdm { Vec::new() } else { merlon_loops(cfg) }, bands].concat())
}

/// Matching groove in the underside of the next piece (the lip plus CLEAR all round). Its
/// 45-degree flank and 1.5 mm ceiling print without supports with the piece on its floor, and it
/// leaves a 1.1 mm solid rim outside it.
fn groove(z: f64) -> Manifold {
    guard_tower_ring(z, LIP_W, LIP_H, CLEAR, 0.6)
}

/// Spear rack on the back wall: a peg board with three spears standing against it.
fn spear_rack(cfg: &Cfg, z: f64, rng: &mut Rng) -> Manifold {
    let y = IS;
    let board = bx(-13.0, -3.0, y - 1.4, y + 0.1, z + 15.0, z + 17.2);
    let pegs =
        [-12.0, -8.0, -4.0].into_iter().map(|x| bx(x - 0.5, x + 0.5, y - 2.6, y - 1.3, z + 15.4, z + 16.6)).collect::<Vec<_>>();
    let rs = cfg.r_haft(0.5);
    let mut spears: Vec<Manifold> = Vec::new();
    for x in [-10.5, -8.0, -5.5] {
        let top = z + 25.0 + rng.uniform(-0.8, 0.8);
        spears.push(rod(v(x, y - 2.0, z - 0.2), v(x, y - 1.4, top), rs, 12));
        spears.push(cone(x, y - 1.4, top - 0.1, cfg.pick(0.8, 0.9), cfg.pick(0.3, 0.65), 2.8, 12));
        // binding
        spears.push(cyl(x, y - 1.95, z + 13.6, rs + 0.25, 1.0, 12));
    }
    // a bottom rail keeps the butts in line
    let rail = bx(-12.0, -4.0, y - 2.8, y + 0.1, z - 0.2, z + 1.4);
    union(&[vec![board, rail], pegs, spears].concat())
}

/// Round shield hung on the right wall (inner face x = IS).
fn shield(cfg: &Cfg, x: f64, z: f64) -> Manifold {
    let disc = cyl(0.0, 0.0, 0.0, 3.4, 0.8, cfg.seg(40)).rotate(0.0, -90.0, 0.0).translate(IS + 0.05, 0.0, 0.0);
    let rim = (&cyl(0.0, 0.0, 0.0, 3.4, 1.2, cfg.seg(40)) - &cyl(0.0, 0.0, -1.0, 2.8, 4.0, cfg.seg(40)))
        .rotate(0.0, -90.0, 0.0)
        .translate(IS + 0.05, 0.0, 0.0);
    let boss = sphere(1.1, cfg.seg(24)).translate(IS - 0.8, 0.0, 0.0);
    union(&[disc, rim, boss]).translate(0.0, x, z)
}

fn level2_interior(cfg: &Cfg, z: f64, rng: &mut Rng) -> Manifold {
    let mut out = vec![ladder(cfg, [-IS + 4.6, -6.0, z - 0.3], [-IS + 0.5, -6.0, Z2 - 1.4], 6.0, 9, 0.65, 0.5, 0.0)];
    out.push(spear_rack(cfg, z, rng));
    out.push(shield(cfg, -1.0, z + 18.0));
    out.extend([barrel(cfg, IS - 3.2, -IS + 3.2, z - 0.3, 2.6, 8.0), barrel(cfg, IS - 8.8, -IS + 3.0, z - 0.3, 2.4, 7.6)]);
    out.push(crate_(5.4).rotate(0.0, 0.0, -6.0).translate(IS - 3.6, -4.5, z - 0.3));
    union(&out)
}

fn level2_piece(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zf = Z1 + FL;
    let slab = bx(-S, S, -S, S, Z1, zf);
    let walls = wall_box(IS, S, zf - 0.01, Z2);
    let sc_p = cfg.pick(0.8, 1.2);
    let course = wall_box(S - 0.1, S + sc_p, Z1, Z1 + 3.2);
    let openings = vec![
        ("front", vec![slit(cfg, -8.0, 51.0, 10.0), slit(cfg, 8.0, 51.0, 10.0)]),
        ("right", vec![slit(cfg, 9.0, 53.0, 10.0)]),
        ("back", vec![slit(cfg, -4.0, 52.0, 10.0), slit(cfg, -12.0, 58.0, 10.0)]),
        ("left", vec![slit(cfg, -7.0, 54.0, 10.0)]),
    ];
    let [adds, cuts] = textured_faces(cfg, Z1 + 3.2, Z2, rng, &openings);
    let bands = if cfg.fdm {
        Vec::new()
    } else {
        FACES
            .into_iter()
            .map(|f| face_xf(&rune_band(cfg, -S - 0.5, S + 0.5, Z1 + 0.1, Z1 + 3.1, -sc_p, 2.6), f, -S, S, -S, S))
            .collect::<Vec<_>>()
    };
    let [hole, lid] = roof_hatch(cfg, 5.0, 13.0, IS - 8.0, IS - 1.6, zf, "-y", 2.0);
    let hole_ext = bx(5.0 - 0.8, 13.0 + 0.8, IS - 8.0 - 0.8, IS - 1.6 + 0.8, 0.0, 200.0);
    let floor = plank_grooves(cfg, zf, &[hole_ext, bx(5.0, 13.0, IS - 16.0, IS - 7.0, 0.0, 200.0)]);
    let (cb, notches) = corbels();
    let par = parapet(cfg, rng);
    let m = diff(&union(&[vec![slab, walls, course], adds].concat()), &[cuts, bands, vec![hole, groove(Z1)], floor].concat());
    let m = union(&[m, lid, lip(Z2), level2_interior(cfg, zf, rng), cb, diff(&par, &notches)]);
    m
}

/// Heap of rounded stones kept on the roof for dropping through the machicolations.
fn drop_stones(cfg: &Cfg, cx: f64, cy: f64, z: f64, rng: &mut Rng) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    for k in 0..16 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), if k > 3 { rng.uniform(0.0, 3.6) } else { rng.uniform(0.0, 1.2) });
        let rs = rng.uniform(1.0, 1.5);
        let mut zc = z + rs * 0.6 + (if k < 4 { 1.4 } else { 0.0 }) + (if k < 1 { 1.0 } else { 0.0 });
        if k >= 4 {
            zc = z + rs * 0.55;
        }
        out.push(sphere(rs, cfg.seg(20)).scale(1.15, 1.0, 0.8).rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(
            cx + r * a.cos(),
            cy + r * a.sin(),
            zc,
        ));
    }
    // core of the heap
    out.push(cone(cx, cy, z - 0.05, 1.6, 1.0, 2.2, cfg.seg(20)));
    union(&out)
}

/// Iron cauldron (for boiling water or pitch) standing on a stone fire ring.
fn cauldron(cfg: &Cfg, cx: f64, cy: f64, z: f64) -> Manifold {
    let ring = &cyl(cx, cy, z - 0.05, 4.2, 1.4, cfg.seg(40)) - &cyl(cx, cy, z - 1.0, 3.0, 4.0, cfg.seg(40));
    let joints = if cfg.fdm {
        Vec::new()
    } else {
        vec![
            bx(cx - 0.17, cx + 0.17, cy - 5.0, cy + 5.0, z + 0.5, z + 2.0),
            bx(cx - 5.0, cx + 5.0, cy - 0.17, cy + 0.17, z + 0.5, z + 2.0),
        ]
    };
    let ring = diff(&ring, &joints);
    let logs = [20.0_f64, 140.0, 260.0]
        .into_iter()
        .map(|a| {
            cyl(0.0, 0.0, 0.0, 0.6, 5.0, 16).rotate(0.0, 90.0, a).translate(
                cx - 2.5 * a.to_radians().cos(),
                cy - 2.5 * a.to_radians().sin(),
                z + 0.6,
            )
        })
        .collect::<Vec<_>>();
    let pot = sphere(3.0, cfg.seg(40)).scale(1.0, 1.0, 0.85).translate(cx, cy, z + 3.6);
    let pot = &pot ^ &bx(cx - 5.0, cx + 5.0, cy - 5.0, cy + 5.0, z + 0.8, z + 5.4);
    let rim = cyl(cx, cy, z + 5.0, 2.7, 0.8, cfg.seg(40));
    let pot = diff(&union(&[pot, rim]), &[cyl(cx, cy, z + 4.6, cfg.pick(2.1, 1.8), 3.0, cfg.seg(40))]);
    let legs = [90.0_f64, 210.0, 330.0]
        .into_iter()
        .map(|a| cyl(cx + 1.8 * a.to_radians().cos(), cy + 1.8 * a.to_radians().sin(), z - 0.05, cfg.pick(0.6, 0.7), 1.6, 12))
        .collect::<Vec<_>>();
    let ears = vec![
        bx(cx + 2.4, cx + 3.4, cy - 0.5, cy + 0.5, z + 4.4, z + 5.6),
        bx(cx - 3.4, cx - 2.4, cy - 0.5, cy + 0.5, z + 4.4, z + 5.6),
    ];
    union(&[vec![ring, pot], logs, legs, ears].concat())
}

fn roof_piece(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zt = Z2 + FR;
    let slab = bx(-S, S, -S, S, Z2, zt);
    let [hole, lid] = roof_hatch(cfg, -IS + 1.6, -IS + 8.0, -9.5, -2.5, zt, "+x", FR);
    let skip = bx(-IS + 0.4, -IS + 8.4 + 7.2, -10.3, -1.7, 0.0, 200.0);
    let flags = flag_joints(cfg, -S + 0.6, S - 0.6, -S + 0.6, S - 0.6, zt, rng, 5.6, &[skip]);
    let m = diff(&slab, &[vec![hole, groove(Z2)], flags].concat());
    union(&[m, lid, drop_stones(cfg, 10.5, 11.0, zt, rng), cauldron(cfg, 11.0, -10.5, zt)])
}
