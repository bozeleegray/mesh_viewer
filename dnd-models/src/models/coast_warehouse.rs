//! Harbor Warehouse, 2x3. A tall warehouse with its loading gable facing the quay (front): a
//! whitewashed rubble ground story with wide double loading doors, a tarred clapboard upper story
//! with its own loading doors stacked above, and a third loading door in the gable under a hoist beam
//! with a block and tackle. Crates and sacks stand on the shingle in front of the doors and fill both
//! floors inside. Pieces: ground story, removable upper story (seats on a locating lip) and a
//! removable 45-degree slate gable roof carrying the hoist.
use crate::geom::v;
use crate::kits::coast::{SH, rubble_walls, sack, shingle_plate};
use crate::kits::swamp::{barrel, coil, crate_box};
use crate::kits::village::{FLOOR, G, Opening, T, bx, cone, cyl_y, rod, union};
use crate::kits::village_props::ladder;
use crate::kits::village_walls::{floor_flags, floorboards, gable_roof, lip_frame, opening_cut, opening_dress, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const WH_W: f64 = 58.0;
const WH_D: f64 = 40.0;
const WH_H1: f64 = 36.0;
const WH_H2: f64 = 32.0;
const WH_CX: f64 = 3.0;

/// Two plank crates side by side and a third on top.
fn crate_stack(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, a: f64) -> Manifold {
    let parts = vec![
        crate_box(cfg, -3.0, 0.0, 0.0, 5.6, rng.uniform(-4.0, 4.0)),
        crate_box(cfg, 3.0, 0.3, 0.0, 5.6, rng.uniform(-4.0, 4.0)),
        crate_box(cfg, 0.2, 0.0, 5.6 * 0.85 - 0.05, 5.0, rng.uniform(-8.0, 8.0)),
    ];
    union(&parts).rotate(0.0, 0.0, a).translate(x, y, z)
}

/// Sacks lying in a heap: n on the ground, one across them on top.
fn sack_stack(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, n: f64, a: f64) -> Manifold {
    let mut parts = (0..n as i64)
        .into_iter()
        .map(|k| sack(cfg, -0.0, (k as f64 - (n - 1.0) / 2.0) * 3.5, 0.0, rng.uniform(-8.0, 8.0), 5.2, 3.4, 2.6))
        .collect::<Vec<_>>();
    parts.push(sack(cfg, 0.4, 0.0, 2.4, 90.0 + rng.uniform(-10.0, 10.0), 5.2, 3.4, 2.6));
    union(&parts).rotate(0.0, 0.0, a).translate(x, y, z)
}

/// Hoist beam out of the loading gable at local x = xg (wall face), top at zb: a squared beam
/// with a cheek brace, a block on a strop at its end and the fall rope down to a hook with a
/// sling of two sacks. Local frame (gable face at -X).
fn hoist(cfg: &Cfg, xg: f64, zb: f64) -> Manifold {
    let bh = cfg.pick(2.2, 2.6);
    let beam = bx(xg - 9.0, xg + 4.0, -bh / 2.0, bh / 2.0, zb - bh, zb);
    let brace = rod(v(xg - 0.2, 0.0, zb - 9.0), v(xg - 5.5, 0.0, zb - bh + 0.2), cfg.pick(0.8, 0.9), cfg.seg(12));
    let xs = xg - 7.5;
    let strop = bx(xs - 0.7, xs + 0.7, -0.8, 0.8, zb - bh - 1.6, zb - bh + 0.1);
    let block = cyl_y(xs, zb - bh - 2.9, 1.5, -0.8, 0.8, cfg.seg(24));
    let rr = cfg.r_haft(0.45);
    let fall = rod(v(xs - 1.0, 0.0, zb - bh - 2.9), v(xs - 1.0, 0.0, zb - bh - 10.5), rr, cfg.seg(12));
    let hook = cone(xs - 1.0, 0.0, zb - bh - 12.0, 0.45, cfg.pick(0.9, 1.0), 1.7, cfg.seg(12));
    // hauling part into the loft door
    let haul = rod(v(xs + 1.0, 0.0, zb - bh - 2.9), v(xg - 0.3, 0.0, zb - bh - 6.0), rr, cfg.seg(12));
    union(&[beam, brace, strop, block, fall, hook, haul])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(269);
    let (w, d) = (WH_W, WH_D);
    let (h1, h2) = (WH_H1, WH_H2);
    let f = FLOOR;
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let faces1 = [
        ("left", vec![Opening { kind: "door", u: 0.0, z0: f, w: 16.0, h: 30.0, leaf: "both", ..Opening::default() }]),
        (
            "front",
            vec![
                Opening { kind: "window", u: -12.0, z0: 16.0, w: 7.0, h: 8.0, shutters: false, ..Opening::default() },
                Opening { kind: "window", u: 14.0, z0: 16.0, w: 7.0, h: 8.0, shutters: false, ..Opening::default() },
            ],
        ),
        (
            "back",
            vec![
                Opening { kind: "door", u: 12.0, z0: f, w: 11.0, h: 30.0, ..Opening::default() },
                Opening { kind: "window", u: -14.0, z0: 16.0, w: 7.0, h: 8.0, shutters: false, ..Opening::default() },
            ],
        ),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 16.0, w: 7.0, h: 8.0, shutters: false, ..Opening::default() }]),
    ];
    let ground = &rubble_walls(cfg, w, d, h1, &faces1, &mut rng, T, FLOOR) - &floor_flags(w, d, f, &mut rng, T, 5.0);
    let inner = vec![
        crate_stack(cfg, ix - 6.0, -iy + 5.0, f - 0.05, &mut rng, 0.0),
        crate_stack(cfg, ix - 6.0, iy - 5.0, f - 0.05, &mut rng, 180.0),
        sack_stack(cfg, ix - 17.0, iy - 4.0, f, &mut rng, 3.0, 90.0),
        sack_stack(cfg, 2.0, -iy + 4.5, f, &mut rng, 2.0, 90.0),
        barrel(cfg, -ix + 15.0, iy - 3.2, f - 0.05, 2.4, 5.4),
        barrel(cfg, -ix + 20.5, iy - 3.2, f - 0.05, 2.4, 5.4),
        crate_box(cfg, 6.0, 4.0, f - 0.05, 6.0, 12.0),
    ];
    // a ladder to the upper floor along the back wall (it stops under the upper story's floor)
    let lad = ladder(cfg, [-ix + 30.0, iy - 3.0, f], [-ix + 30.0, iy - 2.2, h1 - 4.0], 5.0, 8, 0.65, 0.5, 0.0);
    let ground = union(&[vec![ground.clone()], inner, vec![lad]].concat()).translate(WH_CX, 0.0, 0.0);
    let faces2 = [
        ("left", vec![Opening { kind: "door", u: 0.0, z0: f, w: 11.0, h: 24.0, leaf: "both", ..Opening::default() }]),
        (
            "front",
            vec![
                Opening { kind: "window", u: -14.0, z0: 12.0, w: 7.0, h: 9.0, ..Opening::default() },
                Opening { kind: "window", u: 12.0, z0: 12.0, w: 7.0, h: 9.0, ..Opening::default() },
            ],
        ),
        (
            "back",
            vec![
                Opening { kind: "window", u: -12.0, z0: 12.0, w: 7.0, h: 9.0, ..Opening::default() },
                Opening { kind: "window", u: 14.0, z0: 12.0, w: 7.0, h: 9.0, ..Opening::default() },
            ],
        ),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 12.0, w: 7.0, h: 9.0, ..Opening::default() }]),
    ];
    let upper = &walls(cfg, w, d, h2, &faces2, "plank", &mut rng, 0.0, 0.0, T, FLOOR) - &floorboards(w, d, f, T, 3.0);
    // trap hatch over the ground-floor ladder
    let hx0 = -ix + 30.0;
    let hatch = bx(hx0 - 4.0, hx0 + 4.0, iy - 6.0, iy + 0.1, -1.0, f + 1.0);
    let upper = &upper - &hatch;
    let up = vec![
        upper.clone(),
        &lip_frame(w, d, 0.0, 3.0, T, 1.6, 0.0) - &hatch,
        crate_stack(cfg, ix - 6.0, -iy + 5.0, f - 0.05, &mut rng, 0.0),
        sack_stack(cfg, ix - 6.0, iy - 6.0, f, &mut rng, 3.0, 0.0),
        sack_stack(cfg, -4.0, -iy + 4.5, f, &mut rng, 2.0, 90.0),
        crate_box(cfg, 8.0, 5.0, f - 0.05, 5.6, -8.0),
        barrel(cfg, -ix + 6.0, iy - 3.2, f - 0.05, 2.3, 5.0),
    ];
    let upper = union(&up).translate(WH_CX, 0.0, h1);
    let ht = h1 + h2;
    let gdoor = Opening { kind: "door", u: 0.0, z0: ht + 2.0, w: 9.0, h: 11.0, ..Opening::default() };
    let (roof, _) =
        gable_roof(cfg, w, d, ht, &mut Rng::new(269 + 1), 45.0, "slate", 2.6, 2.0, T, "plank", None, None, 3.0, None);
    // loft loading door in the -X gable, cut and dressed after the gable's plank grooves
    let place = |m: &Manifold| m.rotate(0.0, 0.0, -90.0).translate(-w / 2.0, 0.0, 0.0);
    let roof = union(&[&roof - &place(&opening_cut(cfg, &gdoor, T)), place(&opening_dress(cfg, &gdoor, "plank", T))]);
    let hoist_ = hoist(cfg, -w / 2.0, ht + 16.5);
    let roof = union(&[roof.clone(), hoist_]).translate(WH_CX, 0.0, 0.0);
    let rot = |m: &Manifold| m.rotate(0.0, 0.0, 90.0);
    let (ground, upper, roof) = (rot(&ground), rot(&upper), rot(&roof));
    let (hx, hy) = (G - 0.2, 1.5 * G - 0.2);
    // world y of the loading face
    let yf = -w / 2.0 + WH_CX;
    let yard = vec![
        crate_stack(cfg, -14.0, yf - 6.0, SH - 0.05, &mut rng, 8.0),
        sack_stack(cfg, 14.0, yf - 6.0, SH, &mut rng, 3.0, -6.0),
        crate_box(cfg, 2.0, yf - 7.6, SH - 0.05, 5.4, 20.0),
        coil(cfg, 17.0, yf - 9.0, SH - 0.1, 2.4, 2),
        barrel(cfg, -20.5, yf + 4.0 - 0.0 - 9.0, SH - 0.05, 2.2, 4.8),
    ];
    let keep = union(&[
        bx(-d / 2.0 - 2.5, d / 2.0 + 2.5, yf - 1.5, yf + w + 1.0, -1.0, 80.0),
        bx(-21.0, -7.0, yf - 10.5, yf, -1.0, 80.0),
        bx(7.0, 21.0, yf - 10.5, yf, -1.0, 80.0),
        bx(-2.0, 6.0, yf - 11.5, yf - 3.5, -1.0, 80.0),
        bx(14.0, 20.0, yf - 12.0, yf - 6.0, -1.0, 80.0),
        bx(-23.5, -17.5, yf - 8.5, yf - 2.0, -1.0, 80.0),
        bx(-10.0, 10.0, yf - 4.0, yf, -1.0, 80.0),
    ]);
    let plate = shingle_plate(cfg, hx, hy, &mut rng, &keep, Some(36));
    let ground = union(&[vec![plate, ground.clone()], yard].concat());
    Ok(Built { pieces: vec![("ground", ground), ("upper", upper), ("roof", roof)], info: Vec::new() })
}
