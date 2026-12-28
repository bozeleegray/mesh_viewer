//! Fisherman's cottage, 2x2. Low whitewashed rubble-stone walls with a stone-dressed door and two
//! small windows, set back on a shingle plot. A net with cork floats hangs on pegs on the east gable
//! wall; three lobster pots, a rope coil and a glass float lie by the door. Inside: flagged floor, a
//! hearth with a pot hanger on the west wall, a table with a bench and a box bed. Two pieces: cottage
//! and a removable 45-degree slate gable roof with a stone chimney stack.
use crate::geom::v;
use crate::kits::coast::{SH, glass_float, pot_stack, rubble_walls, shingle_plate, wall_net};
use crate::kits::swamp::coil;
use crate::kits::village::{FLOOR, Opening, T, arange, bx, cyl, diff, hull, on_face, rod, union};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(252);
    let (w, d, hw) = (40.0, 28.0, 37.0);
    // body set back so the plot lies in front of it
    let dy = 8.0;
    let faces = [
        (
            "front",
            vec![
                Opening { kind: "door", u: 6.0, z0: FLOOR, w: 11.0, h: 31.0, ..Opening::default() },
                Opening { kind: "window", u: -10.0, z0: 15.0, w: 7.0, h: 9.0, shutters: false, ..Opening::default() },
            ],
        ),
        ("back", vec![Opening { kind: "window", u: 4.0, z0: 15.0, w: 7.0, h: 9.0, shutters: false, ..Opening::default() }]),
    ];
    let body = rubble_walls(cfg, w, d, hw, &faces, &mut rng, T, FLOOR);
    // net on the east end wall (face "right": u = +local runs toward +Y)
    let net = on_face(&wall_net(cfg, -10.0, 9.0, 10.0, 26.0, &mut rng, true), "right", w, d);
    let body = union(&[body.clone(), net]).translate(0.0, dy, 0.0);
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let f = FLOOR;
    let mut inside = Vec::new();
    // hearth on the west wall: raised stone hearth, back, hood and a pot on a crane
    let hx0 = -ix;
    // hearth stone
    inside.push(bx(hx0, hx0 + 4.0, -5.0, 5.0, f - 0.1, f + 1.6));
    // fire back
    inside.push(bx(hx0, hx0 + 2.0, -5.0, 5.0, f - 0.1, f + 14.0));
    // hood
    inside.push(hull(&[bx(hx0, hx0 + 4.5, -5.5, 5.5, f + 14.0, f + 15.0), bx(hx0, hx0 + 0.1, -3.0, 3.0, f + 19.0, f + 19.1)]));
    // pot
    inside.push(cyl(hx0 + 3.0, 0.0, f + 1.5, 1.5, 1.8, cfg.seg(24)));
    inside.push(rod(v(hx0 + 0.5, -1.0, f + 12.5), v(hx0 + 3.0, 0.0, f + 3.3), cfg.r_haft(0.45), cfg.seg(12)));
    if !cfg.fdm {
        // logs on the fire
        for k in 0..3 {
            inside.push(rod(
                v(hx0 + 2.2, -2.5 + k as f64 * 1.2, f + 1.9),
                v(hx0 + 3.6, -2.0 + k as f64 * 1.2, f + 2.1),
                0.5,
                cfg.seg(10),
            ));
        }
    }
    // table and bench
    let tt = cfg.fdm_min(1.2, 1.4);
    inside.push(bx(-6.0, 6.0, -1.0, 6.0, f + 8.5 - tt, f + 8.5));
    for x in [-5.4, 4.2] {
        for y in [-0.4, 4.2] {
            inside.push(bx(x, x + 1.2, y, y + 1.2, f - 0.1, f + 8.5 - tt + 0.05));
        }
    }
    inside.push(bx(-5.5, 5.5, -4.6, -2.6, f + 4.8, f + 4.8 + tt));
    for x in [-5.0, 3.8] {
        inside.push(bx(x, x + 1.2, -4.4, -2.8, f - 0.1, f + 4.9));
    }
    // box bed in the north-east corner, with a blanket
    inside.push(bx(ix - 9.0, ix, iy - 16.0, iy, f - 0.1, f + 5.0));
    // foot board
    inside.push(bx(ix - 9.0, ix, iy - 16.0, iy - 15.0, f - 0.1, f + 9.0));
    // blanket
    inside.push(hull(&[
        bx(ix - 8.6, ix - 0.4, iy - 14.6, iy - 4.5, f + 4.9, f + 5.9),
        bx(ix - 8.2, ix - 0.8, iy - 14.2, iy - 5.0, f + 6.3, f + 6.4),
    ]));
    // bolster
    inside.push(hull(&[
        bx(ix - 7.5, ix - 1.5, iy - 3.8, iy - 0.6, f + 4.9, f + 5.5),
        bx(ix - 7.0, ix - 2.0, iy - 3.3, iy - 1.1, f + 6.8, f + 6.9),
    ]));
    let inside = union(&inside).translate(0.0, dy, 0.0);
    // floor joints (flagstones)
    let mut flags = Vec::new();
    for y in arange(-iy + 4.5, iy - 1.0, 4.5) {
        flags.push(bx(-ix, ix, y - 0.17, y + 0.17, f - 0.3, f + 0.1));
    }
    for (k, y) in arange(-iy, iy, 4.5).into_iter().enumerate() {
        for x in arange(-ix + 3.0 + (k as i64).rem_euclid(2) as f64 * 2.5, ix - 1.0, 5.5) {
            flags.push(bx(x - 0.17, x + 0.17, y, y + 4.5, f - 0.3, f + 0.1));
        }
    }
    let flags = union(&flags).translate(0.0, dy, 0.0);
    // plot: shingle with a flagged path to the door, pots, rope and float
    let door_x = 6.0;
    let path = union(&[bx(door_x - 5.0, door_x + 5.0, -24.4 + 0.8, -d / 2.0 + dy + 0.2, 0.0, SH + 0.35)]);
    let pots = pot_stack(cfg, -6.0, -17.0, 8.0, SH);
    let coil_ = coil(cfg, 17.5, -18.0, SH - 0.1, 3.4, 3);
    let flt = glass_float(cfg, 14.0, -12.0, SH, 1.6);
    let keep = union(&[
        bx(-w / 2.0 - 1.0, w / 2.0 + 1.0, -d / 2.0 + dy - 1.0, 30.0, -1.0, 50.0),
        path.clone(),
        pots.clone(),
        coil_.clone(),
        flt.clone(),
        bx(-12.5, 1.0, -23.0, -11.0, -1.0, 50.0),
    ]);
    let plate = shingle_plate(cfg, 24.4, 24.4, &mut rng, &keep, None);
    let path_joints = [
        arange(-21.0, -6.0, 3.6)
            .into_iter()
            .map(|y| bx(door_x - 5.2, door_x + 5.2, y - 0.17, y + 0.17, SH - 0.2, SH + 1.0))
            .collect::<Vec<_>>(),
        vec![bx(door_x - 0.17, door_x + 0.17, -24.0, -6.0, SH - 0.2, SH + 1.0)],
    ]
    .concat();
    let path = diff(&path, &path_joints);
    let cottage = diff(&union(&[plate, path, body, inside, pots, coil_, flt]), &[flags]);
    let (roof, _) = gable_roof(
        cfg,
        w,
        d,
        hw,
        &mut Rng::new(252 + 1),
        45.0,
        "slate",
        2.6,
        2.0,
        T,
        "stone",
        None,
        Some([-w / 2.0 + T + 6.0, 0.0, 6.0]),
        3.0,
        None,
    );
    Ok(Built { pieces: vec![("cottage", cottage), ("roof", roof.translate(0.0, dy, 0.0))], info: Vec::new() })
}
