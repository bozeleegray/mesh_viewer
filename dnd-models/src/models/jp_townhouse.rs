//! Japan-Inspired Village (#230): Merchant Townhouse (#232, `jp_townhouse`, 1x3).
//!
//! A narrow, deep town house filling a 1x3 strip, street to the front (-Y). Three parts in a row on one
//! packed-earth plate:
//!
//! * Shop block at the street (21 x 21 mm, two stories). Ground story: timber frame with white plaster
//!   panels on a stone plinth; the right of the street front is a full-height wooden lattice of close
//!   vertical slats on a plank sill, the left is the entrance with a two-panel split curtain and a
//!   lattice transom; a small tiled pent roof runs across the front between the stories and a sign
//!   board hangs beside the door. Inside: an earth-floor passage down the left side running from the
//!   street door to the back, and on the right a raised plank shop floor with a low counter, an abacus,
//!   a cash box, bolts of cloth and jars by the lattice, and a chest staircase (stepped drawers with
//!   pulls) climbing along the right wall. Upper story (removable, low): plaster with a slatted
//!   plaster window on the street, a lattice window to the courtyard, floorboards, a hatch over the
//!   stair and two bedding rolls. Roof (removable): round-tile hip-and-gable (`village_hip::hip_roof`).
//! * Inner courtyard (14 x 21 mm) between tall plastered garden walls with tile copings: raked gravel,
//!   a stepping-stone path from the passage to the back, a stone lantern, a water basin, a small
//!   cloud-pruned tree and a shoe stone at the veranda.
//! * Living block at the back (21 x 29.6 mm, one story): the earth passage continues down the left
//!   side to a kitchen stove, a water jar and a rear door; on the right, a raised tatami floor of two
//!   rooms divided by a partition with a lattice transom and a wide opening. The courtyard face opens
//!   across a plank veranda with two lattice screens slid aside. Front room: low table, cushions,
//!   brazier. Back room: alcove with a hanging scroll and vase, and a clothes chest. Roof (removable):
//!   round-tile hip-and-gable with the ridge running front to back.
//! * Rear yard: a well with a curb, posts, crossbeam, pulley and bucket, and a wash tub.
//!
//! Four pieces: walls (plate, both ground stories, courtyard and yard), upper, front_roof, back_roof.
//! Original design inspired by traditional town houses; not a copy of a specific building.
use crate::geom::{linspace, modulo, v, M3, V3};
use crate::kits::japan::{basin, curtain, pad, pent, pits, rock, stone, stove, teahouse_lantern};
use crate::kits::village::{
    arange, at, bx, cone, cyl, cyl_x, cylinder, diff, face_ops, make_room, minmax, on_face, prism, prism_on, rod, sign, sphere,
    union, DRESS, FLOOR, T,
};
use crate::kits::village_hip::{gable_outline, hip_roof};
use crate::kits::village_masonry::{lattice_screen, plaster_timber_texture, shoji_panel};
use crate::kits::village_walls::{floorboards, lip_frame, shell};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// plate half sizes
const PX: f64 = 12.6;
/// plate half sizes
const PY: f64 = 38.0;
/// center: walls from y -35.0 to -14.0
const YF: f64 = -24.5;
const DF: f64 = 21.0;
/// center: walls from y -1.0 to 28.6
const YB: f64 = 13.8;
const DB: f64 = 29.6;
/// width of both blocks (x); eaves add OE each side
const W: f64 = 21.0;
/// earth passage to the left of this x (block-local), raised floor right
const X_EARTH: f64 = -2.5;
/// ground story wall height
const H1: f64 = 39.0;
/// street doorway: center, width (front face u)
const DU: f64 = -4.0;
/// street doorway: center, width (front face u)
const DWD: f64 = 8.0;
/// street lattice: center, width
const KU: f64 = 4.9;
/// street lattice: center, width
const KW: f64 = 6.6;
/// raised plank / tatami floors
const Z_RAISED: f64 = 5.0;
const HB: f64 = 37.0;
/// low upper story
const H2: f64 = 14.0;
const OE: f64 = 2.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(232);
    let zf_ = zf(cfg);
    let walls_ = walls(cfg, &mut rng);
    let upper = shop_upper(cfg).translate(0.0, YF, zf_ + H1);
    let front_roof = hipgable_roof(cfg, W, DF, H2, 8.0, 1.0, 1.4).translate(0.0, YF, zf_ + H1);
    let back_roof = hipgable_roof(cfg, DB, W, HB, 6.0, 1.0, 1.4).rotate(0.0, 0.0, 90.0).translate(0.0, YB, zf_);
    let mut pieces = vec![("walls", walls_), ("upper", upper), ("front_roof", front_roof), ("back_roof", back_roof)];
    make_room(&mut pieces, "walls", "upper", 60.0, 80.0);
    make_room(&mut pieces, "walls", "back_roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn za(cfg: &Cfg) -> f64 {
    cfg.pick(1.2, 1.8)
}

/// Base of both houses: the house floor top sits on the stone plinth 1.6 mm above the plate.
fn zf(cfg: &Cfg) -> f64 {
    za(cfg) + 1.6 - FLOOR
}

/// Small tiled coping along the top of a garden wall running along y: a ridge prism with 45-degree
/// undersides overhanging 0.8 mm each side, with tile grooves across it.
fn coping(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64) -> Manifold {
    let (cx, hw) = ((x0 + x1) / 2.0, (x1 - x0) / 2.0 + 0.8);
    let e = cfg.pick(0.4, 1.0);
    let prof = vec![
        [cx - hw + 0.8, z - 0.8],
        [cx - hw, z],
        [cx - hw, z + e],
        [cx, z + e + 1.2],
        [cx + hw, z + e],
        [cx + hw, z],
        [cx + hw - 0.8, z - 0.8],
    ];
    // (a, b, e) -> (a, e, b): profile in (x, z), extruded along y
    let a = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]);
    let cop = prism_on(&prof, y0, y1, a, V3::splat(0.0));
    let g = cfg.pick(0.34, 0.6);
    let grooves = arange(y0 + 1.6, y1 - 0.8, 1.6)
        .into_iter()
        .map(|y| bx(cx - hw - 1.0, cx + hw + 1.0, y - g / 2.0, y + g / 2.0, z + e + 0.2, z + 4.0))
        .collect::<Vec<_>>();
    diff(&cop, &grooves)
}

/// Small cloud-pruned courtyard tree: a leaning trunk on a root flare with two branch pads and a crown.
fn tree(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let pts = linspace(0.0, 1.0, 7)
        .map(|f| v(x + 1.2 * (2.6 * f).sin() + 1.0 * f, y - 0.8 * f, z - 0.3 + 19.0 * f))
        .collect::<Vec<_>>();
    let rad = linspace(0.0, 1.0, 7).map(|f| 1.2 - 0.5 * f).collect::<Vec<_>>();
    let mut parts = vec![cone(x, y, z - 0.3, 2.0, 1.2, 0.9, 20)];
    for i in 0..6 {
        parts.push(rod(pts[i as usize], pts[(i + 1) as usize], rad[i as usize], 12));
        parts.push(at(&sphere(rad[(i + 1) as usize], 12), pts[(i + 1) as usize]));
    }
    for (i, [dx, dy, dz], [rx, ry, h]) in [(3, [-3.2, 1.0, 1.6], [3.0, 2.4, 1.5]), (4, [3.0, 1.2, 1.8], [2.8, 2.2, 1.4])] {
        let a = pts[i as usize];
        let b = a + v(dx, dy, dz);
        parts.push(rod(a, b, rad[i as usize] * 0.6, 10));
        parts.push(pad(cfg, b[0], b[1], b[2] - 0.2, rx, ry, h, rng));
    }
    let top = pts[pts.len() - 1];
    parts.push(pad(cfg, top[0], top[1], top[2] - 0.4, 3.4, 2.8, 1.8, rng));
    union(&parts)
}

/// Well: stone curb with a hollow and water, two posts, a crossbeam, a pulley wheel and a bucket
/// standing on the curb.
fn well(cfg: &Cfg, x: f64, y: f64, za: f64) -> Manifold {
    let curb = cyl(x, y, 0.0, 3.0, za + 5.0, cfg.seg(40));
    let curb = diff(&curb, &[cyl(x, y, za + 1.5, cfg.pick(2.0, 1.6), 6.0, cfg.seg(40))]);
    let g = cfg.pick(0.34, 0.6);
    let curb = diff(
        &curb,
        &[1.6, 3.3]
            .into_iter()
            .map(|z| &cyl(x, y, za + z, 3.4, g, cfg.seg(40)) - &cyl(x, y, za + z - 1.0, 2.8, 3.0, cfg.seg(40)))
            .collect::<Vec<_>>(),
    );
    let water = cyl(x, y, za + 1.4, cfg.pick(2.05, 1.65), 0.6, cfg.seg(40));
    let pw = cfg.fdm_min(1.0, 1.2);
    let posts = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(x + s * 3.0 - pw / 2.0, x + s * 3.0 + pw / 2.0, y - pw / 2.0, y + pw / 2.0, za - 0.2, za + 15.0))
        .collect::<Vec<_>>();
    let beam = bx(x - 3.8, x + 3.8, y - pw / 2.0, y + pw / 2.0, za + 14.0, za + 15.6);
    let wheel = cylinder(cfg.fdm_min(0.8, 1.0), 1.3, 1.3, cfg.seg(24)).rotate(0.0, 90.0, 0.0).translate(x - 0.4, y, za + 12.6);
    let groove = &cylinder(cfg.pick(0.3, 0.4), 1.6, 1.6, cfg.seg(24)).rotate(0.0, 90.0, 0.0)
        - &cylinder(1.0, 1.0, 1.0, cfg.seg(24)).rotate(0.0, 90.0, 0.0).translate(-0.3, 0.0, 0.0);
    let wheel = &wheel - &groove.translate(x - 0.15, y, za + 12.6);
    let hh = cfg.pick(0.3, 0.5);
    let hanger = bx(x - hh, x + hh, y - hh, y + hh, za + 13.4, za + 14.1);
    let rope = cyl(x + 1.0, y, za + 6.0, cfg.r_haft(0.3), 6.7, 8);
    let mut bucket = cone(x + 1.0, y + 1.1, za + 4.9, 0.9, 1.1, 1.8, 20);
    if !cfg.fdm {
        bucket = &bucket - &cyl(x + 1.0, y + 1.1, za + 5.6, 0.6, 2.0, 16);
    }
    let rope2 = rod(v(x + 1.0, y, za + 6.1), v(x + 1.0, y + 1.1, za + 6.6), cfg.r_haft(0.3), 8);
    union(&[vec![curb, water, beam, wheel, hanger, rope, bucket, rope2], posts].concat())
}

fn tub(cfg: &Cfg, x: f64, y: f64, za: f64) -> Manifold {
    let t = &cyl(x, y, za - 0.1, 2.2, 2.4, cfg.seg(32)) - &cyl(x, y, za + 0.8, cfg.pick(1.6, 1.1), 3.0, cfg.seg(32));
    let hoops = [0.4, 1.6]
        .into_iter()
        .map(|z| &cyl(x, y, za + z, 2.45, cfg.fdm_min(0.6, 1.0), cfg.seg(32)) - &cyl(x, y, za + z - 1.0, 2.1, 3.0, cfg.seg(32)))
        .collect::<Vec<_>>();
    let board = bx(x - 0.6, x + 0.6, y - 2.0, y + 2.6, za + 2.2, za + 2.2 + cfg.fdm_min(0.8, 1.0));
    union(&[vec![t, board], hoops].concat())
}

/// Face-local wooden street lattice: close vertical slats (alternating long and short heads)
/// across the opening, two rails behind, and a plank sill.
fn street_lattice(cfg: &Cfg, u_: f64, z0: f64, w: f64, h: f64) -> Manifold {
    let bw = cfg.fdm_min(0.7, 1.0);
    let pitch = cfg.pick(1.5, 2.1);
    let mut slats: Vec<Manifold> = Vec::new();
    for (i, x) in arange(u_ - w / 2.0 + pitch / 2.0, u_ + w / 2.0, pitch).into_iter().enumerate() {
        let top = if i % 2 == 0 { z0 + h + 0.1 } else { z0 + h - 2.0 };
        slats.push(bx(x - bw / 2.0, x + bw / 2.0, -0.5, T * 0.3 + 0.05, z0 - 0.1, top));
    }
    let rails = [z0 + h * 0.3, z0 + h - 2.0 - bw / 2.0]
        .into_iter()
        .map(|z| bx(u_ - w / 2.0 - 0.1, u_ + w / 2.0 + 0.1, T * 0.3, T * 0.3 + cfg.fdm_min(0.8, 1.1), z - bw / 2.0, z + bw / 2.0))
        .collect::<Vec<_>>();
    let sill = bx(u_ - w / 2.0 - 0.8, u_ + w / 2.0 + 0.8, -1.2, T, z0 - 1.4, z0);
    union(&[slats, rails, vec![sill]].concat())
}

/// Face-local hanging sign board on a bracket arm, standing out from the wall face.
fn townhouse_sign(cfg: &Cfg, u_: f64, z: f64) -> Manifold {
    let st = cfg.fdm_min(1.0, 1.2);
    let arm = bx(u_ - 0.5, u_ + 0.5, -2.2, 0.05, z + 7.0, z + 7.0 + cfg.fdm_min(0.9, 1.1));
    let board = bx(u_ - st / 2.0, u_ + st / 2.0, -2.0, -0.3, z, z + 6.6);
    let face = board;
    let marks = (0..3)
        .map(|k| bx(u_ - st / 2.0 - 0.25, u_ + st / 2.0 + 0.25, -1.5, -0.8, z + 1.2 + 1.8 * k as f64, z + 2.2 + 1.8 * k as f64))
        .collect::<Vec<_>>();
    let hang = bx(u_ - 0.4, u_ + 0.4, -1.4, -0.9, z + 6.5, z + 7.1);
    union(&[vec![arm, face, hang], marks].concat())
}

/// Face-local plank door slid aside over the plastered wall (with its rail running back over the
/// opening), standing in front of the wall at the far left of the face.
fn plank_slid(cfg: &Cfg, x0: f64, x1: f64, z0: f64, z1: f64) -> Manifold {
    let y0 = cfg.pick(-1.0, -1.3);
    let panel = bx(x0, x1, y0, 0.05, z0, z1);
    let g = cfg.pick(0.34, 0.6);
    let grooves = arange(x0 + 2.2, x1 - 1.0, 2.2)
        .into_iter()
        .map(|x| bx(x - g / 2.0, x + g / 2.0, y0 - 0.1, y0 + 0.3, z0 - 0.1, z1 + 0.1))
        .collect::<Vec<_>>();
    let battens = [z0 + 5.0, z1 - 6.0]
        .into_iter()
        .map(|z| bx(x0 + 0.5, x1 - 0.5, y0 - 0.5, y0 + 0.1, z, z + cfg.fdm_min(1.0, 1.2)))
        .collect::<Vec<_>>();
    let rail = bx(x0, x1 + 9.0, y0 - 0.6, 0.05, z1 - 0.1, z1 + 1.6);
    union(&[vec![diff(&panel, &grooves)], battens, vec![rail]].concat())
}

/// Chest staircase: n stacked drawer boxes stepping up from y0 to y1 (toward +y) against a wall,
/// with drawer fronts (grooves) and round pulls on the -x side.
fn chest_stair(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z_top: f64, n: i64) -> Manifold {
    let run = (y1 - y0) / n as f64;
    let rise = (z_top - z0) / n as f64;
    let (mut parts, mut cuts) = (Vec::new(), Vec::new());
    let g = cfg.pick(0.34, 0.6);
    for k in 0..n {
        let ya = y0 + k as f64 * run;
        let zt = z0 + (k as f64 + 1.0) * rise;
        parts.push(bx(x0, x1, ya, y1, z0 - 0.1, zt));
        // one drawer per step on the -x face, a groove round it and a pull
        cuts.push(bx(x0 - 0.1, x0 + 0.3, ya + 0.4, ya + run - 0.4, zt - rise + 0.6, zt - rise + 0.6 + g));
        cuts.push(bx(x0 - 0.1, x0 + 0.3, ya + 0.4, ya + run - 0.4, zt - 0.6 - g, zt - 0.6));
        let pull = cylinder(0.6, cfg.pick(0.45, 0.6), cfg.pick(0.45, 0.6), cfg.seg(20)).rotate(0.0, -90.0, 0.0);
        parts.push(pull.translate(x0 + 0.05, ya + run / 2.0, zt - rise / 2.0));
    }
    &diff(&union(&parts[..n as usize]), &cuts) + &union(&parts[n as usize..])
}

fn shop_interior(cfg: &Cfg) -> Manifold {
    let (ix, iy) = (W / 2.0 - T, DF / 2.0 - T);
    let raised = bx(X_EARTH, ix + 0.01, -iy - 0.01, iy + 0.01, FLOOR - 0.1, Z_RAISED);
    let g = cfg.pick(0.34, 0.6);
    let raised = diff(
        &raised,
        &arange(-iy + 2.6, iy, 2.6)
            .into_iter()
            .map(|y| bx(X_EARTH - 1.0, ix + 1.0, y - g / 2.0, y + g / 2.0, Z_RAISED - 0.3, Z_RAISED + 1.0))
            .collect::<Vec<_>>(),
    );
    // edge beam
    let edge = bx(X_EARTH - 0.6, X_EARTH + 0.8, -iy - 0.01, iy + 0.01, FLOOR - 0.1, Z_RAISED + 0.2);
    // shoe stone
    let step = bx(X_EARTH - 2.4, X_EARTH, -3.0, 2.0, FLOOR - 0.1, FLOOR + 1.6);
    // counter and goods facing the lattice
    let counter = bx(X_EARTH + 1.5, X_EARTH + 3.5, -iy + 3.0, -iy + 9.0, Z_RAISED - 0.1, Z_RAISED + 5.5);
    let abacus = bx(X_EARTH + 1.8, X_EARTH + 3.2, -iy + 4.0, -iy + 7.5, Z_RAISED + 5.4, Z_RAISED + 6.0);
    let beads = if !cfg.fdm {
        (0..4)
            .map(|k| {
                bx(
                    X_EARTH + 1.9 + 0.35 * k as f64,
                    X_EARTH + 2.1 + 0.35 * k as f64,
                    -iy + 4.2,
                    -iy + 7.3,
                    Z_RAISED + 5.9,
                    Z_RAISED + 6.35,
                )
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let cash = bx(X_EARTH + 4.5, X_EARTH + 7.5, -iy + 6.0, -iy + 8.5, Z_RAISED - 0.1, Z_RAISED + 2.4);
    let lid = bx(X_EARTH + 4.3, X_EARTH + 7.7, -iy + 5.8, -iy + 8.7, Z_RAISED + 2.3, Z_RAISED + 2.9);
    let mut goods: Vec<Manifold> = Vec::new();
    for (_, x) in linspace(X_EARTH + 5.0, ix - 1.4, 3).enumerate() {
        goods.push(&cone(x, -iy + 1.6, Z_RAISED - 0.05, 1.1, 0.8, 2.6, 18) + &cyl(x, -iy + 1.6, Z_RAISED + 2.5, 0.9, 0.5, 14));
    }
    let bolts = (0..2)
        .map(|k| {
            cylinder(4.0, 1.1, 1.1, 18).rotate(-90.0, 0.0, 0.0).translate(ix - 1.2 - 2.3 * k as f64, -iy + 3.0, Z_RAISED + 1.0)
        })
        .collect::<Vec<_>>();
    // chest staircase along the right wall, climbing toward the back
    let stair = chest_stair(cfg, ix - 4.6, ix + 0.01, -1.0, iy + 0.01, Z_RAISED, H1 - 1.0, 6);
    union(&[vec![raised, edge, step, counter, abacus, cash, lid, stair], beads, goods, bolts].concat())
}

fn shop_ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (w, d_) = (W, DF);
    let mut body = shell(w, d_, H1, T, FLOOR, 0.0);
    let door = bx(DU - DWD / 2.0, DU + DWD / 2.0, -0.1, T + 0.1, FLOOR, FLOOR + 30.5);
    let lat = bx(KU - KW / 2.0, KU + KW / 2.0, -0.1, T + 0.1, FLOOR + 3.0, FLOOR + 27.0);
    let transom = bx(DU - DWD / 2.0 + 0.6, DU + DWD / 2.0 - 0.6, -0.1, T + 0.1, FLOOR + 32.0, H1 - 1.2);
    // back face u: world x -8.0 .. -0.2
    let back_door = bx(0.2, 8.0, -0.1, T + 0.1, FLOOR, FLOOR + 30.5);
    let back_win = bx(-7.4, -2.2, -0.1, T + 0.1, Z_RAISED + 12.0, Z_RAISED + 20.0);
    let cuts = vec![
        ("front", vec![door, lat, transom]),
        ("back", vec![back_door, back_win]),
        ("left", Vec::new()),
        ("right", Vec::new()),
    ];
    let mut adds: Vec<Manifold> = Vec::new();
    for face in ["front", "right", "back", "left"] {
        let l = if matches!(face, "front" | "back") { w } else { d_ };
        let texcuts = if face == "front" { face_ops(&cuts, face)[..2].to_vec() } else { face_ops(&cuts, face).to_vec() };
        adds.push(on_face(&plaster_timber_texture(cfg, l, FLOOR, H1, &texcuts, 7.0, 0.6, true, 0.62), face, w, d_));
        for c in face_ops(&cuts, face) {
            body = &body - &on_face(c, face, w, d_);
        }
    }
    // street front: lattice, lintel and posts, transom lattice, split curtain, sign, pent roof
    let bw = cfg.pick(1.6, 1.8);
    let mut front = vec![
        street_lattice(cfg, KU, FLOOR + 3.0, KW, 24.0),
        bx(DU - DWD / 2.0 - 0.8, DU + DWD / 2.0 + 0.8, -0.8, T, FLOOR + 30.5, FLOOR + 32.0),
        lattice_screen(cfg, DU, FLOOR + 32.0, DWD - 1.2, H1 - 1.2 - FLOOR - 32.0, T),
    ];
    for u_ in [DU - DWD / 2.0 - bw / 2.0, DU + DWD / 2.0 + bw / 2.0] {
        front.push(bx(u_ - bw / 2.0, u_ + bw / 2.0, -0.8, T, FLOOR, FLOOR + 30.6));
    }
    front.push(curtain(cfg, DU - DWD / 2.0 + 0.3, DU + DWD / 2.0 - 0.3, FLOOR + 29.0, 9.0, 2));
    front.push(townhouse_sign(cfg, DU + DWD / 2.0 + bw + 0.6, FLOOR + 17.0));
    front.push(pent(cfg, -w / 2.0 + 0.4, w / 2.0 - 0.4, H1 - 0.3, 2.0, 1.2));
    adds.push(on_face(&union(&front), "front", w, d_));
    // courtyard face: lattice window into the shop room; a plank door slid open on the passage
    adds.push(on_face(&lattice_screen(cfg, -4.8, Z_RAISED + 12.0, 5.2, 8.0, T), "back", w, d_));
    adds.push(on_face(&plank_slid(cfg, -8.8, -1.0, FLOOR + 0.2, FLOOR + 30.4), "back", w, d_));
    let body = union(&[vec![body], adds].concat());
    let body = diff(&body, &[bx(X_EARTH, w / 2.0 - T, -d_ / 2.0 + T, d_ / 2.0 - T, FLOOR - 0.3, FLOOR + 0.1)]);
    let body = &body - &pits(cfg, -w / 2.0 + T, X_EARTH - 0.6, -d_ / 2.0 + T, d_ / 2.0 - T, FLOOR, rng, 0.3);
    union(&[body, shop_interior(cfg)])
}

/// Groove cutters for tatami seams over a raised floor top at z: rows of mats `mat` mm long across
/// y, every other row split along x so the seams stagger.
fn tatami(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, mat: f64) -> Vec<Manifold> {
    let g = cfg.pick(0.4, 0.6);
    let mut cuts: Vec<Manifold> = Vec::new();
    let ys = arange(y0 + mat, y1 - 1.0, mat);
    for y in ys.iter().copied() {
        cuts.push(bx(x0 - 0.1, x1 + 0.1, y - g / 2.0, y + g / 2.0, z - 0.3, z + 1.0));
    }
    let edges = [vec![y0], ys, vec![y1]].concat();
    for k in 0..edges.len() - 1 {
        let xm = (x0 + x1) / 2.0 + (if k % 2 != 0 { 1.5 } else { -1.5 });
        cuts.push(bx(xm - g / 2.0, xm + g / 2.0, edges[k], edges[k + 1], z - 0.3, z + 1.0));
    }
    cuts
}

fn cushion(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let c = bx(x - 2.0, x + 2.0, y - 2.0, y + 2.0, z - 0.1, z + 0.9);
    let tuft = cyl(x, y, z + 0.8, 0.5, 0.4, cfg.seg(48));
    &c + &tuft
}

fn living_interior(cfg: &Cfg) -> Manifold {
    let (ix, iy) = (W / 2.0 - T, DB / 2.0 - T);
    let xr0 = X_EARTH;
    let raised = bx(xr0, ix + 0.01, -iy - 0.01, iy + 0.01, FLOOR - 0.1, Z_RAISED);
    let raised = diff(&raised, &tatami(cfg, xr0 + 0.8, ix, -iy, iy, Z_RAISED, 9.0));
    let edge = bx(xr0 - 0.6, xr0 + 0.8, -iy - 0.01, iy + 0.01, FLOOR - 0.1, Z_RAISED + 0.2);
    let steps =
        [-iy + 4.0, 3.5].into_iter().map(|y| bx(xr0 - 2.4, xr0, y - 2.5, y + 2.5, FLOOR - 0.1, FLOOR + 1.6)).collect::<Vec<_>>();
    // partition between the two rooms: posts, a wide opening, a lattice transom and a head beam
    let yp = 1.0;
    let pt = cfg.fdm_min(1.2, 1.4);
    let part = bx(xr0 + 0.8, ix + 0.01, yp - pt / 2.0, yp + pt / 2.0, Z_RAISED - 0.1, HB);
    let op = bx(xr0 + 2.4, ix - 1.6, yp - 2.0, yp + 2.0, Z_RAISED, Z_RAISED + 25.0);
    let tr = bx(xr0 + 2.4, ix - 1.6, yp - 2.0, yp + 2.0, Z_RAISED + 27.0, HB - 2.2);
    let part = diff(&part, &[op, tr]);
    let bw = cfg.fdm_min(0.6, 1.0);
    let tt = cfg.pick(0.3, 0.5);
    let mut trl = arange(xr0 + 3.6, ix - 2.0, 1.8)
        .into_iter()
        .map(|x| bx(x - bw / 2.0, x + bw / 2.0, yp - tt, yp + tt, Z_RAISED + 26.9, HB - 2.1))
        .collect::<Vec<_>>();
    trl.push(bx(
        xr0 + 2.3,
        ix - 1.5,
        yp - tt,
        yp + tt,
        (Z_RAISED + 27.0 + HB - 2.2) / 2.0 - bw / 2.0,
        (Z_RAISED + 27.0 + HB - 2.2) / 2.0 + bw / 2.0,
    ));
    // front room: low table, two cushions, a brazier
    let (tx, ty) = ((xr0 + ix) / 2.0 + 0.5, -iy + 7.0);
    let table = bx(tx - 3.0, tx + 3.0, ty - 2.2, ty + 2.2, Z_RAISED + 2.6, Z_RAISED + 2.6 + cfg.pick(1.0, 1.3));
    let lg = cfg.pick(0.5, 0.65);
    let legs = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(bx(
                    tx + sx * 2.4 - lg,
                    tx + sx * 2.4 + lg,
                    ty + sy * 1.6 - lg,
                    ty + sy * 1.6 + lg,
                    Z_RAISED - 0.1,
                    Z_RAISED + 2.7,
                ));
            }
        }
        list
    };
    let cushions = vec![cushion(cfg, tx, ty - 4.6, Z_RAISED), cushion(cfg, tx, ty + 4.6, Z_RAISED)];
    let (bx_, by) = (ix - 2.2, -2.6);
    let bi = cfg.pick(1.4, 1.0);
    let brazier =
        &cone(bx_, by, Z_RAISED - 0.1, 1.8, 2.0, 3.2, cfg.seg(32)) - &cyl(bx_, by, Z_RAISED + 2.2, bi, 2.0, cfg.seg(32));
    let ash = cyl(bx_, by, Z_RAISED + 2.0, bi + 0.05, 0.5, cfg.seg(32));
    let kettle = sphere(1.0, cfg.seg(24)).scale(1.1, 1.1, 0.9).translate(bx_, by, Z_RAISED + 3.0);
    // back room: alcove (dais, post, scroll, vase) and a clothes chest
    let ay0 = iy - 4.6;
    let ax0 = xr0 + 6.0;
    let dais = bx(ax0, ix + 0.01, ay0, iy + 0.01, Z_RAISED - 0.1, Z_RAISED + 1.6);
    let dbeam = bx(ax0 - 0.3, ix + 0.01, ay0 - 0.3, ay0 + cfg.fdm_min(1.0, 1.2), Z_RAISED, Z_RAISED + 1.9);
    let apost = bx(ax0 - 0.4, ax0 + 1.2, ay0 - 0.4, iy + 0.01, Z_RAISED - 0.1, HB);
    let st = cfg.fdm_min(0.6, 1.0);
    let scx = (ax0 + 1.2 + ix) / 2.0;
    let scroll = bx(scx - 1.8, scx + 1.8, iy - st, iy + 0.01, Z_RAISED + 6.0, Z_RAISED + 21.0);
    let rr = cfg.fdm_min(0.6, 0.8);
    let rollers = [Z_RAISED + 6.0, Z_RAISED + 21.0]
        .into_iter()
        .map(|z| cyl_x(iy - rr, z, rr, scx - 2.3, scx + 2.3, cfg.seg(48)))
        .collect::<Vec<_>>();
    let vase = &cone(scx, ay0 + 2.0, Z_RAISED + 1.5, 1.0, 0.6, 2.8, 20) + &cyl(scx, ay0 + 2.0, Z_RAISED + 4.2, 0.7, 0.7, 16);
    let stem = rod(v(scx, ay0 + 2.0, Z_RAISED + 4.6), v(scx - 0.6, ay0 + 1.6, Z_RAISED + 7.6), cfg.r_haft(0.45), cfg.seg(24));
    let chest = bx(xr0 + 0.9, xr0 + 5.0, iy - 6.5, iy + 0.01, Z_RAISED - 0.1, Z_RAISED + 7.0);
    let pulls = {
        let mut list = Vec::new();
        for y in [iy - 4.8, iy - 1.8] {
            for z in [Z_RAISED + 2.0, Z_RAISED + 5.0] {
                list.push(cylinder(0.6, 0.55, 0.55, cfg.seg(20)).rotate(0.0, 90.0, 0.0).translate(xr0 + 5.0 - 0.05, y, z));
            }
        }
        list
    };
    // earth passage: stove, water jar, shelf with pots on the left wall
    let stove_ = stove(cfg, -ix - 0.01, -ix + 4.6, 5.0, 11.5, FLOOR, 5.0);
    let jar = cone(-ix + 2.4, -2.0, FLOOR - 0.1, 2.0, 1.6, 5.0, cfg.seg(32));
    // wooden lid
    let jar = &jar + &cyl(-ix + 2.4, -2.0, FLOOR + 4.9, 1.8, cfg.fdm_min(0.6, 1.0), cfg.seg(32));
    // lid handle
    let jar = &jar + &bx(-ix + 2.0, -ix + 2.8, -3.0, -1.0, FLOOR + 4.8, FLOOR + 5.6 + cfg.pick(0.3, 0.6));
    let pt2 = cfg.fdm_min(1.0, 1.2);
    let shelf = bx(-ix - 0.01, -ix + 2.4, -8.0, 3.0, FLOOR + 15.0 - pt2, FLOOR + 15.0);
    let brk = [-7.2, 2.2]
        .into_iter()
        .map(|y| bx(-ix - 0.01, -ix + 2.0, y - 0.5, y + 0.5, FLOOR + 12.6, FLOOR + 15.0 - pt2 + 0.05))
        .collect::<Vec<_>>();
    let pots =
        [-6.0, -3.4, -0.8, 1.6].into_iter().map(|y| cone(-ix + 1.2, y, FLOOR + 14.95, 0.9, 0.7, 1.6, 16)).collect::<Vec<_>>();
    union(
        &[
            vec![
                raised, edge, part, table, brazier, ash, kettle, dais, dbeam, apost, scroll, vase, stem, chest, stove_, jar,
                shelf,
            ],
            steps,
            trl,
            legs,
            cushions,
            rollers,
            pulls,
            brk,
            pots,
        ]
        .concat(),
    )
}

fn living(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (w, d) = (W, DB);
    let mut body = shell(w, d, HB, T, FLOOR, 0.0);
    let zt = Z_RAISED + 30.5;
    // passage and room both open to the courtyard
    let front_op = bx(-7.0, 8.1, -0.1, T + 0.1, FLOOR, zt);
    // back face u: world x -8.0 .. -1.4
    let rear_door = bx(1.4, 8.0, -0.1, T + 0.1, FLOOR, FLOOR + 30.5);
    let rear_win = bx(-7.0, -2.0, -0.1, T + 0.1, Z_RAISED + 13.0, Z_RAISED + 20.0);
    // right face, high, between two posts
    let side_win = bx(-5.3, -2.1, -0.1, T + 0.1, Z_RAISED + 19.0, Z_RAISED + 26.0);
    let cuts =
        vec![("front", vec![front_op]), ("back", vec![rear_door, rear_win]), ("right", vec![side_win]), ("left", Vec::new())];
    let mut adds: Vec<Manifold> = Vec::new();
    for face in ["front", "right", "back", "left"] {
        let l = if matches!(face, "front" | "back") { w } else { d };
        adds.push(on_face(&plaster_timber_texture(cfg, l, FLOOR, HB, face_ops(&cuts, face), 7.5, 0.6, true, 0.64), face, w, d));
        for c in face_ops(&cuts, face) {
            body = &body - &on_face(c, face, w, d);
        }
    }
    let bw = cfg.pick(1.6, 1.8);
    // courtyard face: lintel, a post between passage and room, two lattice screens slid to the sides
    let front = vec![
        bx(-7.8, 8.9, -0.8, T, zt, zt + 1.6),
        bx(X_EARTH - bw / 2.0, X_EARTH + bw / 2.0, -0.8, T, FLOOR, zt + 0.1),
        shoji_panel(cfg, 3.0, 8.6, Z_RAISED + 0.2, zt - 0.2, 0.5),
        shoji_panel(cfg, X_EARTH + bw / 2.0 + 0.1, X_EARTH + bw / 2.0 + 5.0, Z_RAISED + 0.2, zt - 0.2, 0.5),
    ];
    adds.push(on_face(&union(&front), "front", w, d));
    adds.push(on_face(&lattice_screen(cfg, -4.5, Z_RAISED + 13.0, 5.0, 7.0, T), "back", w, d));
    adds.push(on_face(&lattice_screen(cfg, -3.7, Z_RAISED + 19.0, 3.2, 7.0, T), "right", w, d));
    adds.push(on_face(&plank_slid(cfg, -8.8, -1.6, FLOOR + 0.2, FLOOR + 30.4), "back", w, d));
    let body = union(&[vec![body], adds].concat());
    let body = &body - &pits(cfg, -w / 2.0 + T, X_EARTH - 0.6, -d / 2.0 + T, d / 2.0 - T, FLOOR, rng, 0.3);
    union(&[body, living_interior(cfg)])
}

fn walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let za_ = za(cfg);
    let zf_ = zf(cfg);
    // plinth top = house floor top
    let zt = za_ + 1.6;
    let plate = bx(-PX, PX, -PY, PY, 0.0, za_);
    // street gutter: a stone kerb strip with a drain channel along the front edge
    let kerb = bx(-PX, PX, -PY, -35.3, 0.0, za_ + 0.8);
    let chan = bx(-PX - 1.0, PX + 1.0, -36.9, -36.1, za_ - 0.2, za_ + 1.0);
    let joints = arange(-PX + 4.2, PX, 4.2)
        .into_iter()
        .map(|x| bx(x - 0.2, x + 0.2, -PY - 1.0, -35.5, za_ + 0.5, za_ + 1.0))
        .collect::<Vec<_>>();
    let kerb = diff(&kerb, &[vec![chan], joints].concat());
    // courtyard and yard ground: raked gravel between the blocks, packed earth behind
    let (yc0, yc1) = (YF + DF / 2.0, YB - DB / 2.0);
    let (rp, rw, rd) = (cfg.pick(1.6, 2.4), cfg.pick(0.6, 1.0), cfg.pick(0.4, 0.5));
    let rakes = union(
        &arange(yc0 + 1.6, yc1 - 0.8, rp)
            .into_iter()
            .map(|y| bx(-W / 2.0 + T, W / 2.0 - T, y - rw / 2.0, y + rw / 2.0, za_ - rd, za_ + 1.0))
            .collect::<Vec<_>>(),
    );
    let path_keep = bx(-W / 2.0 + T - 0.1, -1.8, yc0 - 1.0, yc1 + 1.0, -1.0, 5.0);
    let plate = diff(&plate, &[&rakes - &path_keep]);
    let yard0 = YB + DB / 2.0;
    let plate = &plate - &pits(cfg, -PX + 0.5, PX - 0.5, yard0 + 0.5, PY - 0.5, za_, rng, 0.25);
    let plate = &plate - &pits(cfg, -W / 2.0 + T, -2.0, yc0 + 0.5, yc1 - 0.5, za_, rng, 0.25);
    let plinths = [[YF, DF], [YB, DB]]
        .into_iter()
        .map(|[y, dd]| bx(-W / 2.0 - 0.5, W / 2.0 + 0.5, y - dd / 2.0 - 0.5, y + dd / 2.0 + 0.5, 0.4, zt))
        .collect::<Vec<_>>();
    // tall plastered garden walls along both sides of the courtyard, with tile copings
    let hwall = za_ + 12.0;
    let mut gwalls: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let [x0, x1] = if s > 0.0 { [W / 2.0 - T, W / 2.0] } else { [-W / 2.0, -W / 2.0 + T] };
        let gw = bx(x0, x1, yc0 - 0.5, yc1 + 0.5, 0.0, hwall);
        let l = yc1 - yc0;
        let tex = plaster_timber_texture(cfg, l, za_, hwall - 0.4, &[], 7.0, 0.6, false, 0.5);
        let tex = tex.rotate(0.0, 0.0, if s < 0.0 { -90.0 } else { 90.0 }).translate(s * W / 2.0, (yc0 + yc1) / 2.0, 0.0);
        let cop = coping(cfg, x0, x1, yc0 - 0.5, yc1 + 0.5, hwall);
        gwalls.extend([gw, cop, tex]);
    }
    // courtyard: stepping stones from the passage door to the back block, lantern, basin, tree, shoe stone
    let stones = (0..5)
        .map(|k| {
            stone(cfg, -5.2 + 0.6 * (modulo(k as f64, 2.0) * 2.0 - 1.0), yc0 + 1.8 + 2.6 * k as f64, 1.8, 1.5, za_ + 0.9, rng)
        })
        .collect::<Vec<_>>();
    let lantern_ = teahouse_lantern(cfg, 5.6, yc0 + 3.6).translate(0.0, 0.0, za_ - 0.2);
    let basin_ = basin(cfg, 0.0, 0.0).scale(0.8, 0.8, 0.8).translate(-0.6, yc1 - 6.2, za_ - 0.2);
    let tree_ = tree(cfg, 4.2, yc0 + 8.4, za_, rng);
    let moss =
        vec![rock(cfg, 7.2, yc0 + 7.0, za_, 1.4, 1.1, 1.4, rng, 0.0), rock(cfg, 1.2, yc0 + 3.0, za_, 1.2, 1.0, 1.1, rng, 0.0)];
    let veranda_y0 = yc1 - 3.2;
    let xv0 = X_EARTH + 1.0;
    let deck = bx(xv0, W / 2.0 - T, veranda_y0, yc1 + 0.1, 0.0, zt + 3.0);
    let g = cfg.pick(0.34, 0.6);
    let deck = diff(
        &deck,
        &arange(xv0 + 2.2, W / 2.0 - T, 2.2)
            .into_iter()
            .map(|x| bx(x - g / 2.0, x + g / 2.0, veranda_y0 - 1.0, yc1 - 0.2, zt + 2.7, zt + 4.0))
            .collect::<Vec<_>>(),
    );
    let nosing = bx(xv0, W / 2.0 - T, veranda_y0 - 0.4, veranda_y0 + 1.0, zt + 1.6, zt + 3.0);
    let shoe = bx(1.2, 5.6, veranda_y0 - 2.6, veranda_y0 + 0.1, 0.0, zt + 1.0);
    // rear yard: well and wash tub
    let well_ = well(cfg, -5.0, yard0 + 5.0, za_);
    let tub_ = tub(cfg, 5.6, yard0 + 4.6, za_);
    let yard_stone = bx(-7.0, -1.8, yard0 - 0.1, yard0 + 1.6, 0.0, za_ + 1.2);
    let shop = shop_ground(cfg, rng).translate(0.0, YF, zf_);
    let living_ = living(cfg, rng).translate(0.0, YB, zf_);
    union(
        &[
            vec![plate, kerb, shop, living_, lantern_, basin_, tree_, deck, nosing, shoe, well_, tub_, yard_stone],
            plinths,
            gwalls,
            stones,
            moss,
        ]
        .concat(),
    )
}

/// Face-local slatted plaster window: thick vertical plaster bars set in the wall opening.
fn plaster_slats(cfg: &Cfg, u_: f64, z0: f64, w: f64, h: f64) -> Manifold {
    let bw = cfg.fdm_min(1.0, 1.2);
    let pitch = cfg.pick(2.0, 2.4);
    let bars = arange(u_ - w / 2.0 + pitch / 2.0 + 0.3, u_ + w / 2.0 - 0.3, pitch)
        .into_iter()
        .map(|x| bx(x - bw / 2.0, x + bw / 2.0, 0.3, T - 0.3, z0 - 0.1, z0 + h + 0.1))
        .collect::<Vec<_>>();
    let fr = cfg.fdm_min(0.8, 1.2);
    let frame = &bx(u_ - w / 2.0 - fr, u_ + w / 2.0 + fr, -cfg.fdm_min(0.6, 1.0), 0.05, z0 - fr, z0 + h + fr)
        - &bx(u_ - w / 2.0, u_ + w / 2.0, -1.0, 1.0, z0, z0 + h);
    union(&[bars, vec![frame]].concat())
}

fn shop_upper(cfg: &Cfg) -> Manifold {
    let (w, d_) = (W, DF);
    let mut up = shell(w, d_, H2, T, FLOOR, 0.0);
    let fw = bx(-6.0, 6.0, -0.1, T + 0.1, FLOOR + 3.0, FLOOR + 9.5);
    let bwin = bx(-3.5, 3.5, -0.1, T + 0.1, FLOOR + 3.5, FLOOR + 9.5);
    let mut adds: Vec<Manifold> = Vec::new();
    for (face, cs) in [("front", vec![fw]), ("back", vec![bwin]), ("left", Vec::new()), ("right", Vec::new())] {
        let l = if matches!(face, "front" | "back") { w } else { d_ };
        adds.push(on_face(&plaster_timber_texture(cfg, l, 0.0, H2, &cs, 10.5, 0.6, true, 0.85), face, w, d_));
        for c in &cs {
            up = &up - &on_face(c, face, w, d_);
        }
    }
    adds.push(on_face(&plaster_slats(cfg, 0.0, FLOOR + 3.0, 12.0, 6.5), "front", w, d_));
    adds.push(on_face(&lattice_screen(cfg, 0.0, FLOOR + 3.5, 7.0, 6.0, T), "back", w, d_));
    let up = union(&[vec![up], adds].concat());
    let up = diff(&up, &[floorboards(w, d_, FLOOR, T, 3.0)]);
    let (ix, iy) = (w / 2.0 - T, d_ / 2.0 - T);
    // hatch over the chest staircase, kept clear of the locating lip
    let (hx0, hx1, hy0, hy1) = (ix - 6.0, ix - 2.3, iy - 6.0, iy - 2.3);
    let up = &up - &bx(hx0, hx1, hy0, hy1, -1.0, FLOOR + 0.5);
    let fr = cfg.fdm_min(0.8, 1.0);
    let hatch_rim = &bx(hx0 - fr, hx1 + fr, hy0 - fr, hy1 + fr, FLOOR - 0.1, FLOOR + 0.6) - &bx(hx0, hx1, hy0, hy1, -1.0, 5.0);
    let rolls = (0..2)
        .map(|k| cyl_x(-iy + 2.2 + 3.4 * k as f64, FLOOR + 1.6, 1.8, -ix + 0.5, -ix + 10.0, cfg.seg(40)))
        .collect::<Vec<_>>();
    let ties = {
        let mut list = Vec::new();
        for k in 0..2 {
            for x in [-ix + 2.6, -ix + 7.8] {
                list.push(cyl_x(-iy + 2.2 + 3.4 * k as f64, FLOOR + 1.6, 2.0, x - 0.4, x + 0.4, cfg.seg(40)));
            }
        }
        list
    };
    // paper floor lamp: a square frame with recessed paper panes, on a base, and a lid
    let lamp = bx(-2.5, 0.5, iy - 3.5, iy - 0.5, FLOOR - 0.1, FLOOR + 4.5);
    let (dep, pw) = (cfg.pick(0.4, 0.5), cfg.pick(0.8, 0.5));
    let lamp = diff(
        &lamp,
        &[
            bx(-1.0 - pw, -1.0 + pw, iy - 3.6, iy - 3.5 + dep, FLOOR + 1.0, FLOOR + 4.0),
            bx(-2.6, -2.5 + dep, iy - 2.0 - pw, iy - 2.0 + pw, FLOOR + 1.0, FLOOR + 4.0),
            bx(0.5 - dep, 0.6, iy - 2.0 - pw, iy - 2.0 + pw, FLOOR + 1.0, FLOOR + 4.0),
        ],
    );
    let lamp = &lamp + &bx(-2.8, 0.8, iy - 3.8, iy - 0.3, FLOOR + 4.4, FLOOR + 4.4 + cfg.fdm_min(0.6, 1.0));
    let lip = lip_frame(w, d_, 0.01, 2.5, T, 1.6, 0.0);
    union(&[vec![up, hatch_rim, lamp, lip], rolls, ties].concat())
}

fn hipgable_roof(cfg: &Cfg, w: f64, d_: f64, hw: f64, gable: f64, lift: f64, ridge_rise: f64) -> Manifold {
    let (roof, info) =
        hip_roof(cfg, w, d_, hw, "tile", Some(gable), OE, 0.5, 1.4, 1.6, lift, None, T, 3.0, Some(ridge_rise), DRESS);
    let (xg, b) = (info.gable_x, info.b);
    let outline = gable_outline(&info, 32);
    let zg = outline[0][1];
    let tri = outline.iter().copied().map(|[y, z]| [sign(y) * (y.abs() - 1.0).max(0.0), z - 1.0]).collect::<Vec<_>>();
    let gw = cfg.pick(0.34, 0.6);
    let mut cuts: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let xo = s * xg;
        let gp = prism(&tri, xo - 1.0, xo + 1.0);
        for y in arange(-b + 2.2, b - 1.0, 2.2) {
            let [gx0, gx1] = minmax(xo, xo - s * 0.3);
            cuts.push(&bx(gx0 - 0.01, gx1 + 0.01, y - gw / 2.0, y + gw / 2.0, zg - 1.0, zg + 40.0) ^ &gp);
        }
    }
    diff(&roof, &cuts)
}
