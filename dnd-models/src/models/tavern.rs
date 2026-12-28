//! `tavern` (3x2): two-story timber-framed inn with a hanging sign. The taproom, the upper floor and the shingled roof are
//! separate pieces.
use crate::geom::v;
use crate::kits::capital::{bed, chest, hearth, stool, table};
use crate::kits::village::{FLOOR, G, T, arange, bx, cone, cyl, diff, minmax, on_face, rod, union};
use crate::kits::village_base::{door, wide, win};
use crate::kits::village_walls::{floor_flags, floorboards, gable_roof, lip_frame, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Bracket arm off the front wall with a sign board hung perpendicular to the wall
/// (stays inside the footprint: the arm reaches 7 mm out).
fn hanging_sign(cfg: &Cfg, x: f64, z: f64) -> Manifold {
    let rh = cfg.r_haft(0.5);
    let arm = bx(x - 0.6, x + 0.6, -7.2, 0.3, z - 0.6, z + 0.6);
    let brace = rod(v(x, -0.2, z - 4.5), v(x, -4.5, z - 0.3), rh, cfg.seg(24));
    let plate = bx(x - 1.6, x + 1.6, -0.6, 0.3, z - 5.5, z + 1.2);
    let hooks = [-6.2, -2.4].into_iter().map(|y| rod(v(x, y, z - 0.5), v(x, y, z - 2.4), rh, cfg.seg(24))).collect::<Vec<_>>();
    let board = bx(x - 0.6, x + 0.6, -6.9, -1.6, z - 8.6, z - 2.2);
    let rim = diff(&bx(x - 0.9, x + 0.9, -6.9, -1.6, z - 8.6, z - 2.2), &[bx(x - 2.0, x + 2.0, -6.3, -2.2, z - 8.0, z - 2.8)]);
    let mut mug = Vec::new();
    // tankard emblem in relief on both faces
    for s in [-1.0, 1.0] {
        let [xa, xb] = minmax(x + s * 0.6, x + s * 1.0);
        let body = bx(xa, xb, -5.2, -3.4, z - 7.2, z - 3.8);
        let handle = &bx(xa, xb, -3.4, -2.6, z - 6.6, z - 4.4) - &bx(xa - 0.1, xb + 0.1, -3.2, -2.9, z - 6.0, z - 5.0);
        let foam = bx(xa, xb, -5.5, -3.1, z - 3.8, z - 3.2);
        mug.extend([body, handle, foam]);
    }
    union(&[vec![arm, brace, plate, board, rim], hooks, mug].concat())
}

/// Taproom: a bar counter with tankards and barrels behind it, a fireplace on the back wall west
/// of the back door, two tables with stools.
fn taproom(cfg: &Cfg, d: f64) -> Vec<Manifold> {
    // local: avoids an import cycle
    let iy = d / 2.0 - T;
    let z = FLOOR;
    let mut parts = vec![bx(8.0, 26.0, 3.0, 5.6, z - 0.1, z + 9.0), bx(7.6, 26.4, 2.6, 6.0, z + 8.99, z + 10.0)];
    let mr = cfg.pick(0.8, 0.9);
    parts.extend([11.0, 17.0, 23.0].into_iter().map(|x| cyl(x, 4.3, z + 9.99, mr, 1.9, 16)).collect::<Vec<_>>());
    for x in arange(12.0, 29.0, 4.4) {
        if 10.0 < x && x < 20.0 {
            // leave the back window bay clear
            continue;
        }
        parts.push(union(&[cone(x, iy - 2.2, z - 0.1, 1.8, 2.1, 3.0, 24), cone(x, iy - 2.2, z + 2.89, 2.1, 1.8, 3.0, 24)]));
    }
    parts.push(hearth(cfg, -24.0, iy, z, -1.0));
    for [tx, ty] in [[-18.0, -4.0], [-2.0, -6.0]] {
        parts.extend([
            table(cfg, tx, ty, z, 8.0, 5.0, 6.5),
            stool(cfg, tx - 2.4, ty - 4.6, z, 4.5),
            stool(cfg, tx + 2.4, ty - 4.6, z, 4.5),
            stool(cfg, tx - 2.4, ty + 4.6, z, 4.5),
            stool(cfg, tx + 2.4, ty + 4.6, z, 4.5),
        ]);
        parts.extend([-1.6, 1.8].into_iter().map(|dx| cyl(tx + dx, ty, z + 6.49, mr, 1.9, 16)).collect::<Vec<_>>());
    }
    parts
}

/// Upper floor (piece-local z, floor top at FLOOR): three beds along the back wall with a chest
/// at each foot, and a washstand with a basin and jug on the east wall.
fn lodging(cfg: &Cfg, w: f64, d: f64) -> Vec<Manifold> {
    // local: avoids an import cycle
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let z = FLOOR;
    let mut parts = Vec::new();
    for x0 in [-ix + 1.0, -4.0, 22.0] {
        parts.push(bed(x0, x0 + 8.0, iy - 14.0, iy, z));
        parts.push(chest(cfg, x0 + 1.0, x0 + 7.0, iy - 17.6, iy - 14.4, z, 3.0));
    }
    parts.extend([
        bx(ix - 3.6, ix + 0.01, -8.0, -3.0, z - 0.1, z + 6.0),
        &cyl(ix - 1.8, -6.0, z + 5.99, 1.2, 0.8, 24) - &cyl(ix - 1.8, -6.0, z + 6.4, cfg.pick(0.55, 0.01), 1.0, 24),
        cyl(ix - 1.7, -4.0, z + 5.99, 0.6, 1.8, 16),
        cyl(ix - 1.7, -4.0, z + 7.0, 0.75, 0.9, 16),
    ]);
    parts
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(2);
    // extra front inset leaves room for the hanging sign
    let (w, d) = (wide(3.0), 2.0 * G - 15.0);
    let (h1, h2) = (36.0, 30.0);
    let ch = 1.4;
    let faces1 = [
        ("front", vec![door(-14.0, 16.0, 31.0, "right", "door"), win(24.0, 14.0, 9.0, 11.0, "window", true)]),
        ("right", vec![win(0.0, 14.0, 9.0, 11.0, "window", true)]),
        ("left", vec![win(0.0, 14.0, 9.0, 11.0, "window", true)]),
        (
            "back",
            vec![
                win(-15.0, 14.0, 9.0, 11.0, "window", true),
                win(15.0, 14.0, 9.0, 11.0, "window", true),
                door(4.0, 15.0, 31.0, "", "door"),
            ],
        ),
    ];
    let ground = walls(cfg, w, d, h1, &faces1, "timber", &mut rng, 8.0, ch, T, FLOOR);
    let ground = &ground - &floor_flags(w, d, FLOOR, &mut rng, T, 5.0);
    let ground = &ground + &on_face(&hanging_sign(cfg, -27.0, 31.0), "front", w, d);
    let ground = union(&[vec![ground.clone()], taproom(cfg, d)].concat());
    let faces2 = [
        (
            "front",
            vec![
                win(-20.0, 9.0, 9.0, 11.0, "window", true),
                win(0.0, 9.0, 9.0, 11.0, "window", true),
                win(20.0, 9.0, 9.0, 11.0, "window", true),
            ],
        ),
        ("back", vec![win(-15.0, 9.0, 9.0, 11.0, "window", true), win(15.0, 9.0, 9.0, 11.0, "window", true)]),
        ("right", vec![win(0.0, 9.0, 9.0, 11.0, "window", true)]),
        ("left", vec![win(0.0, 9.0, 9.0, 11.0, "window", true)]),
    ];
    let upper = walls(cfg, w, d, h2, &faces2, "timber", &mut rng, 0.0, 0.0, T, FLOOR);
    let upper = &upper - &floorboards(w, d, FLOOR, T, 3.0);
    let upper =
        union(&[vec![&upper + &lip_frame(w, d, 0.0, 3.0, T, 1.6, ch)], lodging(cfg, w, d)].concat()).translate(0.0, 0.0, h1);
    let (roof, _) = gable_roof(
        cfg,
        w,
        d,
        h1 + h2,
        &mut rng,
        45.0,
        "shingle",
        2.6,
        2.0,
        T,
        "timber",
        None,
        Some([-20.0, 6.0, 6.5]),
        3.0,
        None,
    );
    Ok(Built { pieces: vec![("ground", ground), ("upper", upper), ("roof", roof)], info: Vec::new() })
}
