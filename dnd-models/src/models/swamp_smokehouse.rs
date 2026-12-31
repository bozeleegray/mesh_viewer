//! Swamp Smokehouse (1x1): a log-walled smoking hut on four braced log piles. The platform
//! (separate print) carries the hut and a porch whose rail is hung with drying fish and eels; inside,
//! a smouldering hearth under two smoking poles hung with fish and eels. The reed-thatch roof lifts
//! off and carries a raised plank smoke vent on the ridge. A pole ladder climbs from the water to the
//! porch. Pieces: base, hut, roof.
//!
//! Detail pass (#2806): why fish in the water when the fish over there are already smoked? A raccoon sits on the eave, its back
//! against the warm smoke vent, and has angled one from the porch rail, where its cord now hangs empty. It lowers the catch to
//! its kit, which waits on the porch with a pot. A live catfish waves goodbye from the water, glad to be there.
use crate::geom::{V3, linspace, rot, v};
use crate::kits::folk::{Local, grip, two_bone};
use crate::kits::limbs::FlatCone;
use crate::kits::sculpt::vine;
use crate::kits::swamp::{WATER, fish, footing, handrail, hearth, lily_pad, log_x, reeds, ridge_bands, round_pile, water_plate};
use crate::kits::village::{G, T, arange, at, bx, cyl, cyl_x, diff, make_room, on_face, prism, rod, solid, sphere, union};
use crate::kits::village_masonry::log_texture;
use crate::kits::village_props::{cross_brace, ladder, plank_platform};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Op, Tube, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Pile tops (underside of the platform) and front edge of the platform.
const Z_P: f64 = 12.0;
const Y_FRONT: f64 = -10.0;
/// Hut: outer size, height of its walls, middle in y.
const W: f64 = 14.0;
const D: f64 = 12.0;
const HW: f64 = 16.0;
const HCY: f64 = 3.5;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 302;
    let mut rng = Rng::new(seed as u64);
    let (pw, pd, pcy) = (20.0, 20.0, 0.0);
    let z_p = Z_P;
    let pr = 1.6;
    let pile_xy = [-5.5, 5.5].into_iter().flat_map(|y| [-5.5, 5.5].into_iter().map(move |x| [x, y])).collect::<Vec<_>>();
    // hut walls y -2.5 .. 9.5: porch y -10 .. -2.5
    let (w, d, hcy, hw) = (W, D, HCY, HW);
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
    let y_front = Y_FRONT;
    let lad = climb(cfg);
    let deco = vec![
        reeds(cfg, 8.0, 8.5, 6, &mut rng, WATER + 1.2, 1.5, [6.0, 9.0]),
        reeds(cfg, -7.5, 1.5, 4, &mut rng, 2.4, 1.5, [5.0, 8.0]),
        lily_pad(cfg, 6.0, -9.0, 1.6, &mut rng),
        lily_pad(cfg, -8.5, -8.5, 1.4, &mut rng),
    ];
    let hx = G / 2.0 - 0.05;
    let base = &union(&[vec![plate], piles, feet, braces, vec![lad], deco, vec![sculpted(cfg, &catfish(cfg))]].concat()) ^ &bx(-hx, hx, -hx, hx, -1.0, 100.0);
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
        hang.push(if k == 0 {
            // the raccoon has this fish; its cord is left, with the knot
            let end = v(x, yv, z_top + rail_h - 2.2);
            union(&[rod(v(x, yv, z_top + rail_h), end, cfg.r_haft(0.35), cfg.seg(24)), at(&sphere(0.65, cfg.seg(16)), end)])
        } else if k == 1 {
            eel(cfg, x, yv, z_top + rail_h, 6.0, 0.0, k as f64 * 1.3)
        } else {
            fish(cfg, x, yv, z_top + rail_h, 3.8, 0.0)
        });
    }
    let hut = union(&[vec![plat, hut, rail, sculpted(cfg, &kit(cfg, z_top))], hang].concat());
    let roof = union(&[roof(cfg, seed as u64 + 1), sculpted(cfg, &angler(cfg))]).translate(0.0, hcy, z_top);
    let mut pieces = vec![("base", base), ("hut", hut), ("roof", roof)];
    make_room(&mut pieces, "base", "hut", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// The ladder from the water to the porch.
fn climb(cfg: &Cfg) -> Manifold {
    ladder(cfg, [-4.0, Y_FRONT - 2.2, WATER - 0.5], [-4.0, Y_FRONT - 1.0, Z_P + 4.6], 5.0, 4, 0.6, 0.45, 2.5)
}

/// The thatched roof with its smoke vent, in the frame of the hut: z = 0 on the deck, y = 0 under the ridge.
fn roof(cfg: &Cfg, seed: u64) -> Manifold {
    let mut rng_r = Rng::new(seed);
    let (roof, info) = gable_roof(cfg, W, D, HW, &mut rng_r, 50.0, "thatch", 2.6, 1.8, 2.4, "plank", None, None, 3.0, None);
    let (cut, cap) = ridge_vent(cfg, 5.0, info.ridge_top, 11.0, 3.0, 50.0);
    union(&[diff(&roof, &[cut]), cap, ridge_bands(cfg, info.ridge_top, &[-7.6, -5.0, 5.0, 7.6], 3.4)])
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

// ---------------------------------------------------------------- fishing for smoked fish

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// Head of a raccoon, 3.8 wide at scale 1, its origin in the middle of the skull: cheeks, raised mask, eyes, muzzle, ears.
fn raccoon_head(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let mut o = vec![add(h.ell([0.0, 0.0, 0.0], [1.6, 1.4, 1.35]), 0.3)];
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([1.15 * s, -0.1, -0.4], [0.85, 0.65, 0.8]), 0.25));
        o.push(add(h.ell_r([1.05 * s, 0.1, 1.3], [0.62, cfg.pick(0.45, 0.65), 0.78], rot(0.0, 18.0 * s, 0.0)), 0.12));
        if !cfg.fdm {
            o.push(sub(h.ell_r([1.08 * s, -0.36, 1.45], [0.34, 0.2, 0.42], rot(0.0, 18.0 * s, 0.0)), 0.06));
        }
    }
    o.push(add(h.cone([0.0, -0.9, -0.3], [0.0, -2.2, -0.45], 0.78, 0.45), 0.15));
    o.push(add(h.sphere([0.0, -2.55, -0.36], 0.42), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(h.ell_r([0.8 * s, -1.0, 0.2], [0.75, 0.45, 0.45], rot(0.0, 20.0 * s, 0.0)), 0.05));
        o.push(add(h.sphere([0.62 * s, -1.4, 0.27], cfg.pick(0.3, 0.38)), 0.03));
    }
    o
}

/// Ringed tail along these points; r: its radius at the thickest place.
fn ringed_tail(points: &[V3], r: f64) -> Op {
    let path = crate::kits::undead::spline(points, 12);
    let radii: Vec<f64> = linspace(0.0, 1.0, path.len())
        .map(|u| {
            let taper = if u < 0.6 { 0.75 + 0.42 * u } else { 1.0 - 1.1 * (u - 0.6) };
            r * (taper + 0.13 * (3.0 * (2.0 * PI * 4.5 * u).sin()).clamp(-1.0, 1.0))
        })
        .collect();
    add(Tube::new(&path, &radii, false), 0.2)
}

/// Upper end of the line, on the tip of the rod, and the mouth of the fish on it (frame of the roof).
const TIP: V3 = v(-6.0, -12.0, 23.9);
const CATCH: V3 = v(-6.0, -12.0, 18.6);

/// The raccoon on the eave with its rod, the line and the fish, in the frame of the roof. It leans on the curb of the vent
/// (front face y = -5.1); its shins lie against the edge of the thatch (y = -8.6, z = 13.8 to 18.8).
fn angler(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(0.6, -6.9, 19.2), rot(0.0, 0.0, 0.0), 1.0);
    let h = Local::new(k.p(-0.1, -0.55, 6.3), rot(10.0, 0.0, -32.0), 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 2.0], [1.95, 1.9, 2.2]), 0.0),
        add(k.cone([0.0, 0.3, 3.0], [0.0, 0.0, 4.9], 1.55, 1.15), 0.5),
    ];
    // tail along the thatch and over its edge
    o.push(ringed_tail(&[[0.8, 0.6, 1.4], [2.8, 0.1, 1.5], [4.7, 0.2, 1.6], [6.1, -0.9, 0.4], [6.4, -1.8, -1.4]].map(|q| k.at(V3(q))), 0.95));
    o.extend(raccoon_head(cfg, &h));

    let toe = cfg.pick(0.3, 0.5);
    let rod_at = [v(2.6, -8.7, 21.7), v(1.3, -9.3, 22.0), v(-0.6, -10.15, 22.6), v(-3.4, -11.2, 23.7), TIP];
    let pole = cfg.pick(0.55, 0.65);
    for (s, c) in [(1.0, rod_at[1]), (-1.0, rod_at[2])] {
        // leg over the edge
        let (hip, knee, ankle) = ([1.0 * s, -0.4, 1.3], [1.35 * s, -2.4, 0.7], [1.4 * s, -2.0, -2.0]);
        o.push(add(k.cone(hip, knee, 1.2, 0.8), 0.25));
        o.push(add(k.cone(knee, ankle, 0.78, 0.55), 0.12));
        o.push(add(k.ell([1.5 * s, -2.8, -2.15], [0.62, 1.15, 0.5]), 0.15));
        for x in cfg.choose(vec![-0.42, 0.0, 0.42], vec![-0.35, 0.35]) {
            o.push(add(k.cone([1.5 * s + 0.7 * x, -3.2, -2.1], [1.55 * s + x, -4.1, -2.05], toe, toe), 0.06));
        }
        // arm, the paw closed round the rod
        let axis = (rod_at[2] - rod_at[1]).unit();
        let shoulder = k.p(1.15 * s, -0.2, 4.5);
        let out = (shoulder - c).perp(axis).unit();
        o.extend(grip(cfg, c, axis, out, pole - 0.05, 0.8, 1.0));
        let (elbow, wrist) = two_bone(shoulder, c + out * (pole + 0.3), 1.7, 1.6, k.dir(s, 0.4, -0.7));
        o.push(add(Cone(shoulder, elbow, 0.8, 0.62), 0.25));
        o.push(add(Cone(elbow, wrist, 0.62, cfg.r_haft(0.5)), 0.1));
    }
    // the rod bends under the catch
    let line = cfg.r_haft(0.45);
    o.push(add(vine(&rod_at, &[pole, pole, pole, 0.95 * pole, cfg.r_haft(0.5)]), 0.03));
    o.push(add(crate::sdf::Sphere(TIP, line + 0.2), 0.05));
    o.push(add(Cone(TIP, CATCH - v(0.0, 0.0, 0.4), line, line), 0.05));
    o.extend(smoked(cfg));
    o
}

/// The smoked fish on the line, head up, 5.1 long.
fn smoked(cfg: &Cfg) -> Vec<Op> {
    let f = Local::new(CATCH, rot(0.0, 0.0, -20.0), 1.0);
    let thick = cfg.pick(0.7, 1.0);
    let wide = f.dir(1.0, 0.0, 0.0);
    let mut o = vec![
        add(f.ell([0.0, 0.0, -2.1], [1.05, cfg.pick(0.6, 0.7), 2.1]), 0.05),
        // back fin
        add(FlatCone::new(f.p(0.7, 0.0, -1.7), f.p(1.45, 0.0, -2.5), 0.5, 0.35, thick, f.dir(0.0, 0.0, 1.0)), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(FlatCone::new(f.p(0.0, 0.0, -3.7), f.p(0.6 * s, 0.0, -4.6), 0.45, 0.5, thick, wide), 0.12)); // tail
        o.push(add(f.sphere([-0.15, 0.42 * s, -0.95], cfg.pick(0.3, 0.38)), 0.03));
        if !cfg.fdm {
            // edge of the gill
            o.push(sub(f.vine(&[[-0.75, 0.42 * s, -1.55], [0.0, 0.62 * s, -1.75], [0.7, 0.42 * s, -1.5]], &[0.13; 3]), 0.03));
        }
    }
    o
}

/// The young one on the porch at height z: on its hind legs, a pot in both paws, its eyes on the fish.
fn kit(cfg: &Cfg, z: f64) -> Vec<Op> {
    let k = Local::new(v(-6.5, -7.1, z), rot(0.0, 0.0, 24.0), 0.78);
    let h = Local::new(k.p(0.0, -0.35, 5.7), k.r * rot(-28.0, 0.0, 0.0), 0.8);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 1.9], [1.55, 1.45, 1.95]), 0.0),
        add(k.cone([0.0, 0.0, 2.6], [0.0, -0.15, 4.6], 1.35, 1.05), 0.35),
        ringed_tail(&[[0.0, 1.0, 0.8], [-1.4, 1.9, 0.75], [-2.8, 1.4, 0.75], [-3.2, 0.1, 0.8]].map(|q| k.at(V3(q))), 0.78 * 0.95),
    ];
    o.extend(raccoon_head(cfg, &h));
    // the pot: a rim, and hollow as far as its wall allows
    let (r, wall) = (1.6, cfg.pick(1.0, 1.45));
    o.push(add(k.disc([0.0, -2.6, 2.1], [0.0, -2.6, 3.9], 1.4, r, 0.12), 0.05));
    o.push(add(k.disc([0.0, -2.6, 3.4], [0.0, -2.6, 3.9], r + 0.2, r + 0.2, 0.12), 0.05));
    o.push(sub(k.disc([0.0, -2.6, 3.1], [0.0, -2.6, 4.6], r + 0.2 - wall, r + 0.2 - wall, 0.1), 0.05));
    let arm = cfg.r_haft(0.45);
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.85 * s, -0.95, 0.3], [0.7, 1.35, 0.5]), 0.12));
        let (shoulder, paw) = (k.p(1.0 * s, -0.2, 4.1), k.p(1.55 * s, -2.3, 2.9));
        let (elbow, wrist) = two_bone(shoulder, paw, 1.05, 1.0, k.dir(s, 0.2, -0.6));
        o.push(add(Cone(shoulder, elbow, 0.62, 0.52), 0.2));
        o.push(add(Cone(elbow, wrist, 0.52, arm), 0.1));
        o.push(add(crate::sdf::Sphere(paw, 0.55), 0.1));
    }
    o
}

/// The catfish in front of the platform: upright in the water, grinning up at its smoked cousin, one fin raised.
fn catfish(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(2.1, -10.4, WATER), rot(0.0, 0.0, -14.0), 1.0);
    let h = Local::new(k.p(0.0, -0.15, 2.9), k.r * rot(-24.0, 0.0, 0.0), 1.0);
    let mut o = vec![
        add(k.cone([0.0, 0.2, -0.1], [0.0, 0.05, 2.2], 1.2, 1.1), 0.0),
        add(h.ell([0.0, -0.1, 0.0], [1.45, 1.3, 0.95]), 0.3),
        add(h.ell([0.0, -0.55, -0.35], [1.15, 0.85, 0.55]), 0.15),
    ];
    let t = cfg.pick(0.65, 1.0);
    // one fin on the water, the other one waves
    o.push(add(FlatCone::new(k.p(-0.8, 0.0, 0.5), k.p(-1.6, -0.2, 0.3), 0.5, 0.6, t, k.dir(0.0, 1.0, 0.0)), 0.12));
    o.push(add(FlatCone::new(k.p(0.8, 0.0, 1.0), k.p(2.3, -0.2, 2.6), 0.5, 0.85, t, k.dir(-0.7, 0.0, 0.65)), 0.12));
    let feeler = cfg.r_haft(0.45);
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.85 * s, -0.55, 0.65], cfg.pick(0.36, 0.42)), 0.04));
        // whisker from the corner of the mouth down to the belly
        o.push(add(vine(&[h.p(1.0 * s, -0.75, -0.1), h.p(1.55 * s, -1.0, -0.6), k.p(1.15 * s, -0.75, 1.3)], &[feeler; 3]), 0.06));
    }
    if !cfg.fdm {
        let grin = [[-1.0, -0.9, 0.12], [-0.55, -1.25, -0.12], [0.0, -1.4, -0.18], [0.55, -1.25, -0.12], [1.0, -0.9, 0.12]];
        o.push(sub(h.vine(&grin, &[0.14; 5]), 0.03));
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn whole(m: &Manifold) -> bool {
        m.decompose().iter().filter(|b| b.volume() > 0.01).count() == 1
    }

    /// Each animal is one body and is rooted in its own piece: the angler in the roof, with nothing below the lip the roof stands
    /// on; its kit on the porch, under the fish and clear of the hut; the catfish in the plate, clear of the ladder.
    #[test]
    fn the_smoked_ones_bite_better() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let (deck, half) = (Z_P + cfg.pick(4.2, 4.6), G / 2.0 - 0.05);
            let [big, small, live] = [angler(cfg), kit(cfg, deck), catfish(cfg)].map(|o| sculpted(cfg, &o));
            for (name, m) in [("angler", &big), ("kit", &small), ("catfish", &live)] {
                assert!(whole(m), "{name}, fdm {fdm}");
            }
            let top = roof(cfg, 303);
            assert!((&big ^ &top).volume() > 5.0 && whole(&(&big + &top)), "seat on the roof, fdm {fdm}");
            assert!((&sculpted(cfg, &smoked(cfg)) ^ &top).is_empty(), "fish at the roof, fdm {fdm}");
            let e = bounds(&big);
            assert!(e[2] > HW - 3.0 && e[1] + HCY > -half && e[5] < 29.5, "angler {e:?}, fdm {fdm}");

            let e = bounds(&small);
            assert!(e[2] < deck - 0.05 && e[2] > deck - 0.6 && e[5] < deck + HW - 4.0, "kit {e:?}, fdm {fdm}");
            assert!(e[0] > -half && e[1] > Y_FRONT - 0.5 && e[4] < HCY - D / 2.0 - 1.7, "kit {e:?}, fdm {fdm}");

            let e = bounds(&live);
            assert!(e[1] > -half && e[2] > 0.8 && e[2] < WATER - 0.3 && e[5] < Z_P - 1.0, "catfish {e:?}, fdm {fdm}");
            assert!((&live ^ &climb(cfg)).is_empty(), "catfish at the ladder, fdm {fdm}");
        }
    }
}
