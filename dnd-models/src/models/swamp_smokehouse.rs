//! Swamp Smokehouse (1x1): a log-walled smoking hut on four braced log piles. The platform
//! (separate print) carries the hut and a porch whose rail is hung with drying fish and eels; inside,
//! a smouldering hearth under two smoking poles hung with fish and eels. The reed-thatch roof lifts
//! off and carries a raised plank smoke vent on the ridge. A pole ladder climbs from the water to the
//! porch. Pieces: base, hut, roof.
use crate::geom::v;
use crate::kits::swamp::{WATER, fish, footing, handrail, hearth, lily_pad, log_x, reeds, ridge_bands, round_pile, water_plate};
use crate::kits::village::{G, T, arange, at, bx, cyl, cyl_x, diff, make_room, on_face, prism, rod, sphere, union};
use crate::kits::village_masonry::log_texture;
use crate::kits::village_props::{cross_brace, ladder, plank_platform};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 302;
    let mut rng = Rng::new(seed as u64);
    let (pw, pd, pcy) = (20.0, 20.0, 0.0);
    let z_p = 12.0;
    let pr = 1.6;
    let pile_xy = [-5.5, 5.5].into_iter().flat_map(|y| [-5.5, 5.5].into_iter().map(move |x| [x, y])).collect::<Vec<_>>();
    // hut walls y -2.5 .. 9.5: porch y -10 .. -2.5
    let (w, d, hcy) = (14.0, 12.0, 3.5);
    let hw = 16.0;
    let plate = water_plate(
        cfg,
        1.0,
        1.0,
        &mut rng,
        &pile_xy.iter().map(|&[x, y]| [x, y, pr]).collect::<Vec<_>>(),
        Some([8.5, 9.0, 5.0, 4.0]),
        &[],
    );
    let piles = pile_xy.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, z_p, pr, &mut rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, pr, &mut rng, "mud")).collect::<Vec<_>>();
    let braces = vec![
        cross_brace(cfg, [-5.5, 5.5], [5.5, 5.5], 4.5, z_p - 3.0, pr, true),
        cross_brace(cfg, [-5.5, -5.5], [-5.5, 5.5], 4.5, z_p - 3.0, pr, false),
    ];
    let y_front = pcy - pd / 2.0;
    let lad = ladder(cfg, [-4.0, y_front - 2.2, WATER - 0.5], [-4.0, y_front - 1.0, z_p + 4.6], 5.0, 4, 0.6, 0.45, 2.5);
    let deco = vec![
        reeds(cfg, 8.0, 8.5, 6, &mut rng, WATER + 1.2, 1.5, [6.0, 9.0]),
        reeds(cfg, -7.5, 1.5, 4, &mut rng, 2.4, 1.5, [5.0, 8.0]),
        lily_pad(cfg, 6.0, -9.0, 1.6, &mut rng),
        lily_pad(cfg, -8.5, -8.5, 1.4, &mut rng),
    ];
    let hx = G / 2.0 - 0.05;
    let base = &union(&[vec![plate], piles, feet, braces, vec![lad], deco].concat()) ^ &bx(-hx, hx, -hx, hx, -1.0, 100.0);
    let (plat, z_top) = plank_platform(cfg, pw, pd, z_p, &mut rng, &[-5.5, 5.5], &pile_xy, 2.6, 0.0, pcy);
    // log walls: frame plus horizontal log courses with interleaved corner ends
    let frame = &bx(-w / 2.0, w / 2.0, -d / 2.0, d / 2.0, 0.0, hw)
        - &bx(-w / 2.0 + T, w / 2.0 - T, -d / 2.0 + T, d / 2.0 - T, -1.0, hw + 1.0);
    let (du, dw, dh) = (-2.5, 6.0, 11.0);
    let door_cut = on_face(&bx(du - dw / 2.0, du + dw / 2.0, -3.0, T + 3.0, -0.5, dh), "front", w, d);
    // one whole log course
    let vent_cut = on_face(&bx(-2.0, 2.0, -3.0, T + 3.0, 10.0, 12.6), "back", w, d);
    let mut logs = Vec::new();
    for face in ["front", "right", "back", "left"] {
        let l = if matches!(face, "front" | "back") { w } else { d };
        let off = if matches!(face, "front" | "back") { 0.0 } else { 1.25 };
        logs.push(on_face(&log_texture(cfg, l, 0.0, hw - 1.0, 1.6, off, 1.3, 2.5), face, w, d));
    }
    let lintel = on_face(&log_x(cfg, du - dw / 2.0 - 1.5, du + dw / 2.0 + 1.5, -0.9, dh + 0.9, 1.0), "front", w, d);
    let jambs = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            on_face(&bx(du + s * (dw / 2.0 + 0.5) - 0.6, du + s * (dw / 2.0 + 0.5) + 0.6, -1.3, 0.5, 0.0, dh), "front", w, d)
        })
        .collect::<Vec<_>>();
    let walls = diff(&union(&[vec![frame], logs, vec![lintel], jambs].concat()), &[door_cut, vent_cut]);
    // inside: smouldering hearth under two smoking poles hung with fish and eels
    let ix = w / 2.0 - T;
    let mut inner = vec![hearth(cfg, 0.0, 0.0, 2.6, 7, false)];
    // under the locating lip of the roof (3 mm deep; #1649)
    let zr = hw - 4.4;
    for py in [-1.9, 1.9] {
        inner.push(cyl_x(py, zr, cfg.r_haft(0.5), -w / 2.0 + 0.8, w / 2.0 - 0.8, cfg.seg(16)));
    }
    for (k, x) in arange(-ix + 1.3, ix - 0.6, 2.3).into_iter().enumerate() {
        for (j, py) in [-1.9, 1.9].into_iter().enumerate() {
            if (k + j) % 3 == 2 {
                inner.push(eel(cfg, x, py, zr, 6.0, 90.0, k as f64));
            } else {
                inner.push(fish(cfg, x, py, zr, 3.6, 0.0));
            }
        }
    }
    let hut = union(&[vec![walls], inner].concat()).translate(0.0, hcy, z_top);
    // porch rail hung with fish and eels
    let yv = y_front + 0.8;
    let rail_h = 9.0;
    let rail = handrail(
        cfg,
        &[[pw / 2.0 - 0.8, hcy - d / 2.0 + 0.5], [pw / 2.0 - 0.8, yv], [2.0, yv]],
        z_top,
        rail_h,
        0.7,
        0.55,
        5.5,
        false,
    );
    let mut hang = Vec::new();
    for (k, x) in [3.6, 5.8, 8.0].into_iter().enumerate() {
        hang.push(if k == 1 {
            eel(cfg, x, yv, z_top + rail_h, 6.0, 0.0, k as f64 * 1.3)
        } else {
            fish(cfg, x, yv, z_top + rail_h, 3.8, 0.0)
        });
    }
    let hut = union(&[vec![plat, hut, rail], hang].concat());
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, info) = gable_roof(cfg, w, d, hw, &mut rng_r, 50.0, "thatch", 2.6, 1.8, 2.4, "plank", None, None, 3.0, None);
    let (cut, cap) = ridge_vent(cfg, 5.0, info.ridge_top, 11.0, 3.0, 50.0);
    let roof = union(&[diff(&roof, &[cut]), cap, ridge_bands(cfg, info.ridge_top, &[-7.6, -5.0, 5.0, 7.6], 3.4)])
        .translate(0.0, hcy, z_top);
    let mut pieces = vec![("base", base), ("hut", hut), ("roof", roof)];
    make_room(&mut pieces, "base", "hut", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Smoked eel hanging from z_top: a slim body in a gentle S-curve.
fn eel(cfg: &Cfg, x: f64, y: f64, z_top: f64, l: f64, rot: f64, phase: f64) -> Manifold {
    let r = cfg.r_haft(0.5);
    let n = 6;
    let mut pts = Vec::new();
    for k in 0..n + 1 {
        let t = k as f64 / n as f64;
        pts.push(v(
            x + 0.9 * (phase + t * 2.0 * PI).sin() * rot.to_radians().cos(),
            y + 0.9 * (phase + t * 2.0 * PI).sin() * rot.to_radians().sin(),
            z_top - t * l,
        ));
    }
    let r_min = cfg.pick(0.45, 0.55);
    let segs = pts[..pts.len() - 1]
        .iter()
        .copied()
        .zip(pts[1..].iter().copied())
        .enumerate()
        .map(|(k, (a, b))| rod(a, b, r_min.max(r * (1.0 - 0.3 * k as f64 / n as f64)), cfg.seg(24)))
        .collect::<Vec<_>>();
    union(&[segs, vec![at(&sphere(r * 1.1, cfg.seg(16)), pts[0])]].concat())
}

/// Raised smoke vent on a gable ridge (ridge along X, centered, roof slopes at `pitch` degrees):
/// returns (cut, add). The cut opens the whole thatch ridge roll (radius 3.4) for length L. A plank
/// curb 1.4 mm thick frames the opening and covers the cut ends of the thatch rows (a bare cut leaves
/// slivers of the row lips); four posts on the curb corners carry a small plank gable cap.
fn ridge_vent(cfg: &Cfg, l: f64, r_top: f64, w_cap: f64, h: f64, pitch: f64) -> (Manifold, Manifold) {
    // half-width of the opening
    let oy = 3.7;
    // curb wall
    let cw = 1.4;
    let cut = bx(-l / 2.0, l / 2.0, -oy, oy, r_top - 7.0, r_top + 6.0);
    // curb foot, inside the slab
    let z_in = r_top - (oy + cw) * pitch.to_radians().tan() - 0.6;
    let curb = &bx(-l / 2.0 - cw, l / 2.0 + cw, -oy - cw, oy + cw, z_in, r_top + 0.6)
        - &bx(-l / 2.0, l / 2.0, -oy, oy, z_in - 1.0, r_top + 2.0);
    let zc = r_top + h;
    // cap edge thickness
    let et = cfg.pick(0.9, 1.4);
    let pr = cfg.r_haft(0.6);
    let posts = [-1.0, 1.0]
        .into_iter()
        .flat_map(|sx| {
            [-1.0, 1.0]
                .into_iter()
                .map(move |sy| cyl(sx * (l / 2.0 + cw / 2.0), sy * (oy + cw / 2.0), r_top, pr, zc - r_top + 0.5, cfg.seg(16)))
        })
        .collect::<Vec<_>>();
    let mut cap = prism(
        &[
            [-w_cap / 2.0, zc],
            [w_cap / 2.0, zc],
            [w_cap / 2.0, zc + et],
            [0.0, zc + et + w_cap / 2.0 * 0.9],
            [-w_cap / 2.0, zc + et],
        ],
        -l / 2.0 - 1.8,
        l / 2.0 + 1.8,
    );
    let planks = arange(-l / 2.0 - 1.2, l / 2.0 + 1.3, 2.0)
        .into_iter()
        .map(|x| bx(x - 0.15, x + 0.15, -w_cap, w_cap, zc + 1.0, zc + 6.0))
        .collect::<Vec<_>>();
    if !cfg.fdm {
        cap = diff(
            &cap,
            &planks
                .iter()
                .map(|p| {
                    p ^ &(&prism(
                        &[
                            [-w_cap / 2.0 - 1.0, zc + et + 0.3 - 1.0],
                            [w_cap / 2.0 + 1.0, zc + et + 0.3 - 1.0],
                            [0.0, zc + et + w_cap / 2.0 * 0.9 + 1.0],
                        ],
                        -l,
                        l,
                    ) - &prism(
                        &[
                            [-w_cap / 2.0 - 1.0, zc + et - 0.3],
                            [w_cap / 2.0 + 1.0, zc + et - 0.3],
                            [0.0, zc + et - 0.3 + (w_cap / 2.0 + 1.0) * 0.9],
                        ],
                        -l,
                        l,
                    ))
                })
                .collect::<Vec<_>>(),
        );
    }
    (cut, union(&[vec![curb], posts, vec![cap]].concat()))
}
