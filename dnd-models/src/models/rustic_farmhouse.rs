//! Longhouse: the family end (half-timber, stone chimney stack, split front door) and the byre
//! (clapboard, wide double cart door in the end wall, manure-door slot) under one thatched roof.
use crate::geom::{V3, v};
use crate::kits::rustic_village::{door, win};
use crate::kits::village::{CLEAR, FLOOR, G, T, bx, cone, cyl, diff, hull, on_face, union};
use crate::kits::village_walls::{door_leaf, floor_flags, gable_roof, planks, stone_texture, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 147;
    let mut rng = Rng::new(seed as u64);
    // 62.2 x 42.8: room for the chimney stack inside the footprint
    let (w, d) = (3.0 * G - 14.0, 2.0 * G - 8.0);
    // house end; the byre takes the rest
    let wh = 34.0;
    let wb = w - wh;
    let (xh, xb) = (-w / 2.0 + wh / 2.0, w / 2.0 - wb / 2.0);
    // house / byre junction (outer faces of the two end walls)
    let xj = -w / 2.0 + wh;
    let hw = 36.0;
    let plinth = 6.0;
    // house end: split door at the front, windows at the back and in the end wall beside the stack
    let dw = 13.0;
    // door against the right-hand corner post; leaves swing left
    let du = wh / 2.0 - 2.3 - dw / 2.0;
    let house_faces = vec![
        ("front", vec![door(du, dw, 31.0, None)]),
        ("back", vec![win(-6.0, 14.0, 8.0, 10.0, true), win(9.0, 14.0, 7.0, 10.0, true)]),
        ("left", vec![win(13.5, 14.0, 7.0, 10.0, true)]),
    ];
    let house = walls(cfg, wh, d, hw, &house_faces, "timber", &mut rng, plinth, 0.0, 2.4, 2.0);
    let house = &house - &floor_flags(wh, d, FLOOR, &mut rng, 2.4, 5.0);
    let house = &house + &on_face(&split_door(cfg, du - dw / 2.0 - 1.9, dw, 31.0), "front", wh, d);
    let house = house.translate(xh, 0.0, 0.0);
    // byre end: cart door in the gable end wall, manure slot and a vent at the front, vent at the back
    let byre_faces = vec![
        ("right", vec![door(0.0, 18.0, 31.0, Some("both"))]),
        ("front", vec![win(6.0, 20.0, 6.0, 7.0, true)]),
        ("back", vec![win(0.0, 20.0, 6.0, 7.0, false)]),
    ];
    let byre = walls(cfg, wb, d, hw, &byre_faces, "plank", &mut rng, plinth, 0.0, 2.4, 2.0);
    // small cobbles
    let byre = &byre - &floor_flags(wb, d, FLOOR, &mut rng, 2.4, 3.4);
    // manure door: a low slot at floor level with its plank flap propped open above it
    let (mu, mw, mh) = (-6.0, 7.0, 5.0);
    let slot = bx(mu - mw / 2.0, mu + mw / 2.0, -3.0, T + 3.0, FLOOR + 0.4, FLOOR + 0.4 + mh);
    let flap = planks(
        mu - mw / 2.0 - 0.5,
        mu + mw / 2.0 + 0.5,
        FLOOR + mh + 1.6,
        FLOOR + 2.0 * mh + 2.4,
        cfg.pick(-1.0, -1.3),
        0.05,
        true,
        cfg.pick(1.8, 2.6),
        0.3,
    );
    let frame = diff(
        &bx(mu - mw / 2.0 - 1.4, mu + mw / 2.0 + 1.4, -0.7, 0.3, FLOOR - 0.2, FLOOR + mh + 1.6),
        &[bx(mu - mw / 2.0, mu + mw / 2.0, -1.0, 1.0, FLOOR + 0.4, FLOOR + 0.4 + mh)],
    );
    let byre = &diff(&byre, &[on_face(&slot, "front", wb, d)]) + &on_face(&union(&[flap, frame]), "front", wb, d);
    // manger trough along the back wall and a gutter channel down the middle of the floor
    let tw = cfg.fdm_min(0.9, 1.2);
    let yt1 = d / 2.0 - T;
    let trough = diff(
        &bx(-wb / 2.0 + T, wb / 2.0 - T, yt1 - 6.0, yt1, FLOOR, FLOOR + 7.0),
        &[bx(-wb / 2.0 + T + tw, wb / 2.0 - T - tw, yt1 - 6.0 + tw, yt1 - tw, FLOOR + 2.5, FLOOR + 8.0)],
    );
    let legs = [-wb / 2.0 + T + 0.8, wb / 2.0 - T - 0.8]
        .into_iter()
        .map(|x| bx(x - 0.8, x + 0.8, yt1 - 6.0, yt1 - 4.4, FLOOR, FLOOR + 2.5))
        .collect::<Vec<_>>();
    let gutter = bx(-wb / 2.0 + T, wb / 2.0 - T, -1.2, 1.2, FLOOR - 0.8, FLOOR + 0.5);
    let byre = diff(&(&byre + &union(&[vec![trough], legs].concat())), &[gutter]).translate(xb, 0.0, 0.0);
    let body = union(&[house, byre]);
    // cross-passage doorway through the double partition wall; the partition stops 4 mm below the
    // wall top so the roof's locating lip clears it
    let body = diff(
        &body,
        &[
            bx(xj - T - 1.0, xj + T + 1.0, -12.0, 1.0, FLOOR, FLOOR + 30.0),
            bx(xj - T, xj + T, -d / 2.0 + T, d / 2.0 - T, hw - 4.0, hw + 1.0),
        ],
    );
    let lintel = &bx(xj - T, xj + T, -12.8, 1.8, FLOOR + 30.0, FLOOR + 31.6)
        - &bx(xj - T - 1.0, xj + T + 1.0, -12.0, 1.0, 0.0, FLOOR + 30.0);
    let body = &body + &lintel;
    // chimney stack on the house end wall, with an open hearth breaking through the wall into it
    let (_, info) = gable_roof(cfg, w, d, hw, &mut rng, 50.0, "thatch", 2.6, 2.0, 2.4, "plank", None, None, 3.0, None);
    let top = info.ridge_top + 5.0;
    let body = &body + &stack(cfg, -w / 2.0, hw, top, &mut rng);
    let xi = -w / 2.0 + T;
    let body = diff(&body, &[bx(-w / 2.0 - 3.5, xi + 0.1, -4.0, 4.0, FLOOR, FLOOR + 9.0)]);
    let mantel = bx(xi - 0.1, xi + 1.0, -5.6, 5.6, FLOOR + 9.0, FLOOR + 10.8);
    let hearth = bx(xi, xi + 5.0, -6.0, 6.0, FLOOR - 0.2, FLOOR + 0.6);
    let pot = &cone(-w / 2.0 - 1.2, 0.0, FLOOR, 1.8, 2.1, 2.6, cfg.seg(32))
        - &cyl(-w / 2.0 - 1.2, 0.0, FLOOR + 1.0, cfg.pick(1.5, 1.0), 3.0, cfg.seg(32));
    let body = union(&[body.clone(), mantel, hearth, pot]);
    // thatched roof over both ends, notched round the chimney stack
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, _) = gable_roof(cfg, w, d, hw, &mut rng_r, 50.0, "thatch", 2.6, 2.0, 2.4, "plank", None, None, 3.0, None);
    let roof = &roof - &bx(-w / 2.0 - 20.0, -w / 2.0, -4.5 - CLEAR - 0.8, 4.5 + CLEAR + 0.8, 0.0, 300.0);
    Ok(Built { pieces: vec![("walls", body), ("roof", roof)], info: Vec::new() })
}

/// Stone chimney stack against the end wall whose outer face is at x = xw (stack on the -X side).
/// A wide firebox base, a sloped shoulder, then a narrower flue rising past the ridge. Below the
/// wall top the stack is keyed 0.3 mm into the wall; above it the stack stands CLEAR off the roof's
/// gable so the roof lifts straight off.
fn stack(cfg: &Cfg, xw: f64, hw: f64, top: f64, rng: &mut Rng) -> Manifold {
    // outer face of the firebox
    let xo = xw - 6.0;
    // outer face of the flue
    let xo2 = xo + 0.5;
    // half-widths: firebox, flue
    let (yb, ys) = (7.0, 4.5);
    // shoulder
    let (z_sh0, z_sh1) = (22.0, 28.0);
    let base = bx(xo, xw + 0.3, -yb, yb, 0.0, z_sh0);
    let shoulder = hull(&[bx(xo, xw + 0.3, -yb, yb, z_sh0 - 0.01, z_sh0), bx(xo2, xw + 0.3, -ys, ys, z_sh1, z_sh1 + 0.01)]);
    let flue_lo = bx(xo2, xw + 0.3, -ys, ys, z_sh1, hw);
    let flue_hi = bx(xo2, xw - CLEAR, -ys, ys, hw - 0.01, top);
    let mut tex = Vec::new();
    // firebox faces: outer (-X), front (-Y), back (+Y)
    tex.push(
        stone_texture(2.0 * yb, 0.0, z_sh0, rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.2, 0.45], false, 0.0)
            .rotate(0.0, 0.0, -90.0)
            .translate(xo, 0.0, 0.0),
    );
    tex.push(stone_texture(xw - xo, 0.0, z_sh0, rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.2, 0.45], false, 0.0).translate(
        (xo + xw) / 2.0,
        -yb,
        0.0,
    ));
    tex.push(
        stone_texture(xw - xo, 0.0, z_sh0, rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.2, 0.45], false, 0.0)
            .rotate(0.0, 0.0, 180.0)
            .translate((xo + xw) / 2.0, yb, 0.0),
    );
    // flue faces
    tex.push(
        stone_texture(2.0 * ys, z_sh1, top, rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.2, 0.45], false, 0.0)
            .rotate(0.0, 0.0, -90.0)
            .translate(xo2, 0.0, 0.0),
    );
    for V3([zz0, zz1, xi]) in [v(z_sh1, hw, xw), v(hw, top, xw - CLEAR)] {
        tex.push(stone_texture(xi - xo2, zz0, zz1, rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.2, 0.45], false, 0.0).translate(
            (xo2 + xi) / 2.0,
            -ys,
            0.0,
        ));
        tex.push(
            stone_texture(xi - xo2, zz0, zz1, rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.2, 0.45], false, 0.0)
                .rotate(0.0, 0.0, 180.0)
                .translate((xo2 + xi) / 2.0, ys, 0.0),
        );
    }
    // keep the flue texture off the roof's gable
    let tex = &union(&tex) - &bx(xw - CLEAR, xw + 5.0, -20.0, 20.0, hw, top + 5.0);
    // weathering course on the shoulder and a drip course under the cap
    let drip = bx(xo2 - 0.6, xw - CLEAR, -ys - 0.6, ys + 0.6, top - 3.0, top - 2.0);
    let cap = bx(xo2 - 0.8, xw - CLEAR, -ys - 0.8, ys + 0.8, top, top + 1.4);
    let cx = (xo2 + xw - CLEAR) / 2.0;
    let flue = bx(cx - 1.4, cx + 1.4, -ys + 1.4, ys - 1.4, top - 6.0, top + 2.0);
    let mut pots = Vec::new();
    // two chimney pots on the cap
    for y in [-2.0, 2.0] {
        let pr = 1.35;
        let mut pot =
            &cone(cx, y, top + 1.4, pr, pr - 0.25, 2.8, cfg.seg(32)) + &cyl(cx, y, top + 3.6, pr + 0.1, 0.6, cfg.seg(32));
        if !cfg.fdm {
            pot = &pot - &cyl(cx, y, top + 2.2, 0.6, 3.0, 16);
        }
        pots.push(pot);
    }
    diff(&union(&[vec![base, shoulder, flue_lo, flue_hi, tex, drip, cap], pots].concat()), &[flue])
}

/// Stable (split) door: lower and upper leaves, both swung open flat against the wall, hinged at x1
/// (face-local), with a 2 mm gap between them so the split reads clearly.
fn split_door(cfg: &Cfg, x1: f64, w: f64, h: f64) -> Manifold {
    let zm = FLOOR + h * 0.48;
    let lower = door_leaf(cfg, x1 - w, x1, FLOOR, zm);
    let upper = door_leaf(cfg, x1 - w, x1, zm + 2.0, FLOOR + h);
    // the lower leaf's top rail: a flat ledge (the "half-door shelf") a little proud of the planks
    let ledge = bx(x1 - w, x1, cfg.pick(-1.8, -2.1), 0.05, zm - cfg.fdm_min(0.9, 1.2), zm);
    let hinges = [FLOOR + 3.0, zm - 3.0, zm + 4.8, FLOOR + h - 4.0]
        .into_iter()
        .map(|z| bx(x1 - 4.0, x1 + 1.6, -1.4, 0.05, z, z + cfg.fdm_min(0.8, 1.1)))
        .collect::<Vec<_>>();
    union(&[vec![lower, upper, ledge], hinges].concat())
}
