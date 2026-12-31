//! Swamp Herbalist (2x2): a wattle hut on six braced log piles in a water base. The plank
//! platform (separate print) carries the hut and an open front porch with a pole drying rack hung
//! with herb bundles and strings of dried mushrooms, a shelf cabinet of corked bottles and jars
//! against the front wall, a large jar and a basket by the door and a side handrail. Inside: a
//! hearth with a cauldron, a worktable with a mortar and pestle and bottles, a shelf cabinet of
//! bottles and jars along the back wall, a pole of drying herbs across the room and a sleeping
//! mat. The reed-thatch roof lifts off. A pole ladder climbs from the water; a punt is moored at
//! the front; toadstools grow on the mud bank in the back corner. Pieces: base, hut, roof.
//!
//! Detail pass (#2780): a patient has come by punt, a giant toad that says "aah". The herbalist, an old gnome, holds out a
//! spoonful of medicine, but the tongue has shot past the spoon and has her by the hat. It was after the dragonfly, which sits
//! on the toad's own head. A small frog on the edge of the porch, the next patient, has seen it all.
use crate::geom::{V3, linspace, rot, v};
use crate::kits::folk::{Local, curve, grip, kerchief_head, two_bone};
use crate::kits::forest_folk::frog;
use crate::kits::swamp::{
    WATER, basket, bottle, cabinet, footing, handrail, hearth, herb_bundle, jar, lily_pad, mushroom_string, punt, reed_mat,
    reeds, ridge_bands, round_pile, shelf_load, table, toadstool, water_plate, wattle_house,
};
use crate::kits::village::{G, T, arange, bx, cone, cyl, cyl_x, make_room, rod, solid, sphere, union};
use crate::kits::village_props::{cross_brace, ladder, plank_platform, stilts_lashing};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Op, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// The punt: center, underside, length, width, turn.
const PUNT: [f64; 6] = [10.0, -21.0, WATER - 0.9, 18.0, 7.0, 3.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 306;
    let mut rng = Rng::new(seed as u64);
    let (pw, pd, pcy) = (40.0, 36.0, 2.0);
    let z_p = 14.0;
    let pr = 2.0;
    let pile_xy = [-13.0, 17.0].into_iter().flat_map(|y| [-16.0, 0.0, 16.0].into_iter().map(move |x| [x, y])).collect::<Vec<_>>();
    let joists = [-15.0, 0.0, 15.0];
    // hut walls y -3 .. 19; porch y -16 .. -3
    let (w, d, hcy) = (28.0, 22.0, 8.0);
    let hw = 40.0;
    // base
    let plate = water_plate(
        cfg,
        2.0,
        2.0,
        &mut rng,
        &pile_xy.iter().copied().map(|[x, y]| [x, y, pr]).collect::<Vec<_>>(),
        Some([17.0, 19.0, 10.0, 7.0]),
        &[],
    );
    let piles = pile_xy.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, z_p, pr, &mut rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, pr, &mut rng, "mud")).collect::<Vec<_>>();
    let mut braces = Vec::new();
    for y in [-13.0, 17.0] {
        braces.push(cross_brace(cfg, [-16.0, y], [0.0, y], 5.0, z_p - 3.5, pr, true));
        braces.push(cross_brace(cfg, [0.0, y], [16.0, y], 5.0, z_p - 3.5, pr, true));
    }
    for x in [-16.0, 16.0] {
        braces.push(cross_brace(cfg, [x, -13.0], [x, 17.0], 5.0, z_p - 3.5, pr, false));
    }
    let y_front = pcy - pd / 2.0;
    let lad_x = -10.0;
    let lad = ladder(cfg, [lad_x, y_front - 5.5, WATER - 0.5], [lad_x, y_front - 1.5, z_p + 4.6], 7.0, 5, 0.65, 0.5, 2.5);
    let boat = moored(cfg);
    // mud bank top (approx.)
    let zb = WATER + 2.0;
    let shrooms = vec![
        toadstool(cfg, 14.5, 19.5, zb, 2.6, 1.6),
        toadstool(cfg, 17.0, 21.0, zb - 0.2, 1.8, 1.1),
        toadstool(cfg, 20.5, 18.0, zb - 0.3, 2.2, 1.3),
        toadstool(cfg, 12.5, 21.5, zb - 0.6, 1.5, 0.9),
    ];
    let deco = vec![
        reeds(cfg, 21.5, 15.0, 7, &mut rng, WATER + 1.2, 1.5, [7.0, 12.0]),
        reeds(cfg, 8.0, 21.0, 5, &mut rng, WATER + 0.5, 1.5, [6.0, 9.0]),
        reeds(cfg, -21.0, -19.0, 7, &mut rng, 2.4, 1.5, [6.0, 9.0]),
        reeds(cfg, -21.0, 5.0, 5, &mut rng, 2.4, 1.5, [6.0, 9.0]),
        lily_pad(cfg, -16.0, -21.5, 2.2, &mut rng),
        lily_pad(cfg, -6.5, 8.0, 2.4, &mut rng),
        lily_pad(cfg, -8.0, 21.5, 2.0, &mut rng),
        lily_pad(cfg, 4.0, -21.0, 1.8, &mut rng),
    ];
    let (hx, hy) = (G - 0.05, G - 0.05);
    let base =
        &union(&[vec![plate], piles, feet, braces, vec![lad, boat, sculpted(cfg, &consultation(cfg))], shrooms, deco].concat()) ^ &bx(-hx, hx, -hy, hy, -1.0, 100.0);
    // hut on the platform
    let (plat, z_top) = plank_platform(cfg, pw, pd, z_p, &mut rng, &joists, &pile_xy, 3.0, 0.0, pcy);
    let door = [-7.0, 13.0, 31.0];
    let windows = vec![("right", 0.0, 15.0, 8.0, 8.0), ("left", -2.0, 15.0, 8.0, 8.0), ("back", 6.0, 16.0, 8.0, 7.0)];
    let walls = wattle_house(cfg, w, d, hw, &mut rng, door, &windows, None, 1.9, true);
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let mut inner = vec![hearth(cfg, -4.0, 1.0, 3.2, 9, true)];
    // back-wall cabinet of bottles and jars (clear of the back window at x 2 .. 10)
    let (cx0, cx1) = (-ix + 0.3, 0.5);
    inner.push(cabinet(cfg, cx0, cx1, iy - 3.4, iy - 0.05, -0.1, 19.0, &[6.5, 12.5], "y1"));
    for zs in [0.0, 6.4, 12.4] {
        inner.push(shelf_load(cfg, &arange(cx0 + 2.0, cx1 - 1.2, 2.6), iy - 1.8, zs, &mut rng));
    }
    // worktable on the right with mortar, pestle and bottles
    let (tx0, tx1, ty0, ty1) = (ix - 6.5, ix - 0.3, -iy + 1.0, -iy + 10.0);
    inner.push(table(cfg, tx0, tx1, ty0, ty1, -0.1, 9.0));
    inner.extend([
        mortar(cfg, tx0 + 2.2, ty0 + 2.6, 8.9),
        bottle(cfg, tx1 - 1.6, ty0 + 2.0, 8.9, 1.0, 3.0),
        bottle(cfg, tx1 - 1.8, ty0 + 5.0, 8.9, 0.8, 2.6),
        jar(cfg, tx0 + 2.0, ty1 - 2.0, 8.8, 1.2, 2.8),
    ]);
    // sleeping mat along the left wall (in front of the cabinet), pillow
    inner.push(reed_mat(cfg, -ix + 0.2, -ix + 6.0, -iy + 0.4, -iy + 7.0 + 2.0));
    inner.push(sphere(1.0, cfg.seg(24)).scale(2.2, 1.6, 1.0).translate(-ix + 3.1, -iy + 7.4, 0.9));
    // pole of drying herbs across the room under the eaves
    let zp = hw - 6.5;
    inner.push(cyl_x(4.0, zp, cfg.r_haft(0.6), -w / 2.0 + 1.0, w / 2.0 - 1.0, cfg.seg(16)));
    for (k, x) in arange(-ix + 2.0, ix - 1.5, 3.0).into_iter().enumerate() {
        inner.push(if k % 2 == 0 {
            herb_bundle(cfg, x, 4.0, zp, 4.5, &mut rng)
        } else {
            mushroom_string(cfg, x, 4.0, zp, 2, 2.3)
        });
    }
    let hut = union(&[vec![walls], inner].concat()).translate(0.0, hcy, z_top);
    // porch dressing (absolute coordinates; deck at z_top)
    // front wall outer face (y = -3)
    let yw = hcy - d / 2.0;
    let mut porch = Vec::new();
    // drying rack: two posts and a cross pole, hung with herb bundles and mushroom strings
    let ry = -12.5;
    let (rx0, rx1) = (1.5, 17.0);
    let rh = 22.0;
    let pr_ = cfg.r_haft(0.8);
    for x in [rx0, rx1] {
        porch.push(cyl(x, ry, z_top - 0.3, pr_, rh + 1.5, cfg.seg(16)));
        porch.push(stilts_lashing(cfg, x, ry, z_top + rh - 1.2, pr_, 1));
    }
    porch.push(cyl_x(ry, z_top + rh, cfg.r_haft(0.65), rx0 - 1.5, rx1 + 1.5, cfg.seg(16)));
    for (k, x) in arange(rx0 + 2.2, rx1 - 1.0, 2.2).into_iter().enumerate() {
        if k % 2 == 0 {
            porch.push(herb_bundle(cfg, x, ry, z_top + rh, rng.uniform(4.5, 6.0), &mut rng));
        } else {
            porch.push(mushroom_string(cfg, x, ry, z_top + rh, 3, 2.3));
        }
    }
    // shelf cabinet of bottles and jars against the front wall, right of the door
    let (sx0, sx1) = (2.6, 11.2);
    porch.push(cabinet(cfg, sx0, sx1, yw - 3.6, yw - 0.05, z_top - 0.1, 15.0, &[5.5], "y1"));
    porch.push(shelf_load(cfg, &arange(sx0 + 1.6, sx1 - 0.8, 2.5), yw - 1.9, z_top + 0.7, &mut rng));
    porch.push(shelf_load(cfg, &arange(sx0 + 1.6, sx1 - 0.8, 2.5), yw - 1.9, z_top + 5.4, &mut rng));
    // by the door: a big jar and a basket of mushrooms
    porch.push(jar(cfg, -16.5, yw - 3.0, z_top - 0.1, 2.0, 5.0));
    let bk = basket(cfg, -16.0, -12.0, z_top - 0.1, 2.0, 2.6, 3.4, 0, None);
    let caps = [[-0.8, -0.5], [0.8, 0.2], [0.0, 0.9]]
        .into_iter()
        .map(|[dx, dy]| sphere(1.0, cfg.seg(16)).scale(1.0, 1.0, 0.65).translate(-16.0 + dx, -12.0 + dy, z_top + 1.4))
        .collect::<Vec<_>>();
    porch.extend([bk]);
    porch.extend(caps);
    // the next patient looks down from the edge
    porch.push(sculpted(cfg, &frog(cfg, &waiting(z_top))));
    // side handrail on the right
    porch.push(handrail(cfg, &[[pw / 2.0 - 0.9, yw - 0.5], [pw / 2.0 - 0.9, y_front + 0.9]], z_top, 8.0, 0.7, 0.55, 7.0, true));
    let hut = union(&[vec![plat, hut.clone()], porch].concat());
    // roof
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, info) = gable_roof(cfg, w, d, hw, &mut rng_r, 52.0, "thatch", 3.4, 2.4, 2.4, "plank", None, None, 3.0, None);
    let roof =
        union(&[roof.clone(), ridge_bands(cfg, info.ridge_top, &[-11.0, -4.0, 4.0, 11.0], 3.4)]).translate(0.0, hcy, z_top);
    let mut pieces = vec![("base", base), ("hut", hut), ("roof", roof)];
    make_room(&mut pieces, "base", "hut", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Stone mortar with a pestle leaning in it.
fn mortar(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let wt = cfg.pick(0.7, 1.0);
    let m = &cone(x, y, z, 1.4, 1.7, 1.8, cfg.seg(24)) - &cyl(x, y, z + 0.7, 1.7 - wt, 2.0, cfg.seg(24));
    let p = rod(v(x - 0.3, y, z + 0.9), v(x + 1.4, y + 0.4, z + 3.6), cfg.r_haft(0.45), cfg.seg(24));
    union(&[m, p])
}

// ---------------------------------------------------------------- the consultation

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

fn moored(cfg: &Cfg) -> Manifold {
    let [x, y, z, l, w, turn] = PUNT;
    punt(cfg, x, y, z, l, w, turn)
}

/// Place in the punt, `x` along it from its middle and `z` over its underside; faces the right end or the left one.
fn aboard(x: f64, z: f64, right: bool) -> Local {
    let [px, py, pz, .., turn] = PUNT;
    let yaw = if right { 90.0 } else { -90.0 };
    Local::new(v(px, py, pz + z) + rot(0.0, 0.0, turn) * v(x, 0.0, 0.0), rot(0.0, 0.0, turn + yaw), 1.0)
}

/// The herbalist's frame: her feet are where the floor rises to the left end.
fn healer_place() -> Local {
    aboard(-6.0, 1.4, true)
}

/// The toad's frame, on the floor in the right half.
fn toad_place() -> Local {
    aboard(5.0, 1.0, false)
}

/// The small frog's frame on the edge of the porch, between the ladder and the drying rack.
fn waiting(z_top: f64) -> Local {
    Local::new(v(-2.6, -13.3, z_top - 0.05), rot(0.0, 0.0, 14.0), 1.25)
}

/// Frame of the hat, pulled over the herbalist's forehead: the origin in the middle of its brim.
fn hat_place() -> Local {
    let k = healer_place();
    Local::new(k.p(0.0, -0.3, 11.6), k.r * rot(12.0, 0.0, 0.0), 1.0)
}

/// Toad, herbalist, spoon and tongue, one body.
fn consultation(cfg: &Cfg) -> Vec<Op> {
    let mut o = toad(cfg);
    o.extend(healer(cfg));
    o.extend(hat(cfg));
    o.extend(tongue(cfg));
    o
}

/// The tongue: over the lower lip, up over the edge of the brim, which carries it, and once round the hat.
fn tongue(cfg: &Cfg) -> Vec<Op> {
    let (t, h) = (toad_place(), hat_place());
    let r = cfg.pick(0.5, 0.6);
    let mut line = vec![t.p(0.0, -1.2, 6.7), t.p(0.0, -3.8, 6.9), t.p(0.0, -5.7, 7.3)];
    // round the hat from its front, rising a little so that the end lies over the beginning
    let lap: Vec<V3> = linspace(0.0, 380.0, 20)
        .map(|a| {
            let (s, c) = a.to_radians().sin_cos();
            h.p(1.5 * s, -0.4 - 1.5 * c, 1.5 + 1.1 * a / 380.0)
        })
        .collect();
    line.push(line[2].lerp(lap[0], 0.45) + v(0.35, 0.0, 0.0));
    let mut o = vec![add(Tube::new(&line, &[0.95, 0.85, 0.7, r], false), 0.12), add(Cone(line[3], lap[0], r, r), 0.1)];
    o.push(add(curve(&lap, &[r]), 0.05));
    o.push(add(Sphere(lap[lap.len() - 1], r * 1.4), 0.1)); // sticky end
    o
}

/// The giant toad sits up like a good patient, its mouth as wide as it goes; it faces -Y in its frame, 12 high.
fn toad(cfg: &Cfg) -> Vec<Op> {
    let k = toad_place();
    // upper jaw with the eyes, thrown back
    let j = Local::new(k.p(0.0, -2.9, 9.2), k.r * rot(-20.0, 0.0, 0.0), 1.0);
    let mut o = vec![
        add(k.ell_r([0.0, 0.8, 4.2], [3.6, 4.0, 3.8], rot(-25.0, 0.0, 0.0)), 0.0),
        add(k.ell([0.0, -0.6, 7.7], [3.3, 2.2, 2.6]), 0.6),
        add(k.ell([0.0, -2.4, 5.2], [2.8, 2.2, 1.5]), 0.5), // throat
        add(j.ell([0.0, 0.0, 0.0], [3.5, 2.9, 1.5]), 0.4),
        add(k.ell_r([0.0, -2.9, 6.1], [3.4, 2.9, 1.1], rot(12.0, 0.0, 0.0)), 0.3),
        sub(k.ell([0.0, -4.2, 7.65], [2.9, 2.8, 1.15]), 0.15),
    ];
    let toe = cfg.pick(0.32, 0.5);
    for s in [-1.0, 1.0] {
        // eyes, rolled up to what tickles there
        o.push(add(j.sphere([2.1 * s, 1.3, 1.2], 1.1), 0.12));
        if !cfg.fdm {
            o.push(sub(j.tube(&[[1.6 * s, 0.45, 1.9], [2.1 * s, 0.3, 1.95], [2.6 * s, 0.45, 1.9]], &[0.17]), 0.03));
            o.push(sub(j.sphere([0.55 * s, -2.55, 0.65], 0.15), 0.03)); // nostrils
        }
        o.push(add(k.ell([2.7 * s, 0.9, 7.9], [0.75, 1.5, 0.7]), 0.2)); // gland behind the eye
        // haunch, foot over the edge of the punt
        o.push(add(k.ell([2.85 * s, 2.1, 2.7], [1.3, 2.5, 2.2]), 0.25));
        o.push(add(k.ell([3.1 * s, -0.4, 2.0], [0.8, 1.3, 0.5]), 0.15));
        for d in [-0.6, 0.0, 0.6] {
            o.push(add(k.cone([3.1 * s + 0.5 * d, -1.0, 2.0], [3.15 * s + d, -2.1, 1.95], 0.42, toe), 0.12));
        }
        // foreleg, turned in, its hand on the edge
        let (elbow, hand) = ([3.3 * s, -1.9, 4.0], [2.9 * s, -3.5, 2.3]);
        o.push(add(k.cone([2.5 * s, -1.0, 5.3], elbow, 0.95, 0.72), 0.25));
        o.push(add(k.cone(elbow, hand, 0.68, 0.55), 0.12));
        for d in [-0.55, 0.0, 0.55] {
            o.push(add(k.cone(hand, [2.9 * s + d, -4.5, 2.0], 0.42, toe), 0.08));
        }
    }
    // warts on the back and the flanks: angle from the back, height, size
    for (a, z, r) in [
        (0.0f64, 6.6, 0.5),
        (32.0, 7.0, 0.42),
        (-35.0, 6.8, 0.48),
        (14.0, 5.3, 0.4),
        (-17.0, 5.1, 0.52),
        (46.0, 5.7, 0.5),
        (-52.0, 5.5, 0.4),
        (2.0, 3.8, 0.42),
        (68.0, 6.5, 0.4),
        (-72.0, 6.4, 0.44),
    ] {
        // on the surface of the body
        let (s, c) = a.to_radians().sin_cos();
        let q = rot(-25.0, 0.0, 0.0).inv(v(0.0, 0.0, z - 4.2));
        let d = rot(-25.0, 0.0, 0.0).inv(v(s, c, 0.0));
        let e = [3.6, 4.0, 3.8];
        let (aa, bb, cc) = (0..3).fold((0.0, 0.0, -1.0), |(x, y, w), i| {
            let (q, d) = (q[i] / e[i], d[i] / e[i]);
            (x + d * d, y + q * d, w + q * q)
        });
        let t = (-bb + (bb * bb - aa * cc).max(0.0).sqrt()) / aa;
        o.push(add(k.sphere([t * s, 0.8 + t * c, z], cfg.fdm_min(r, 0.5)), 0.12));
    }
    o.extend(dragonfly(cfg, &j));
    o
}

/// The dragonfly on the toad's head, its tail between the eyes. `j`: the upper jaw.
fn dragonfly(cfg: &Cfg, j: &Local) -> Vec<Op> {
    let on = |x: f64, y: f64, up: f64| [x, y, 1.5 * (1.0 - (x / 3.5).powi(2) - (y / 2.9).powi(2)).max(0.0).sqrt() + up];
    let r = cfg.pick(0.32, 0.5);
    let mut o = vec![
        add(j.tube(&[on(0.0, -0.8, 0.35), on(0.0, 0.3, 0.3), on(0.0, 1.2, 0.35), on(0.0, 2.0, 0.6)], &[r + 0.05, r]), 0.04),
        add(j.sphere(on(0.0, -0.7, 0.4), r + 0.15), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(j.sphere(on(0.27 * s, -1.45, 0.4), cfg.pick(0.34, 0.5)), 0.03)); // eyes
        for (y0, y1) in [(-0.9, -1.35), (-0.45, -0.1)] {
            let wing = [on(0.2 * s, y0, 0.25), on(1.2 * s, 0.5 * (y0 + y1), 0.2), on(2.4 * s, y1, 0.15)];
            o.push(add(j.tube(&wing, &[cfg.pick(0.26, 0.4), cfg.pick(0.36, 0.45), cfg.pick(0.34, 0.45)]), 0.03));
        }
    }
    o
}

/// The spoon: from the end of its handle to its bowl, on the toad's lower lip beside the tongue.
fn spoon() -> [V3; 2] {
    [healer_place().p(-1.75, -1.4, 7.9), toad_place().p(2.0, -4.9, 6.72)]
}

/// The herbalist, a gnome 12 high without her hat; she faces -Y in her frame.
fn healer(cfg: &Cfg) -> Vec<Op> {
    let k = healer_place();
    let mut o = vec![
        add(k.cone([0.0, 0.0, 1.6], [0.0, 0.1, 5.2], 2.35, 1.45), 0.0),
        add(k.cone([0.0, 0.0, 0.4], [0.0, 0.0, 1.7], 2.1, 2.3), 0.2),
        // its hem ends in the floor and in the raked end of the punt, not below them
        sub(k.cuboid([0.0, 0.0, -3.45], [4.0, 6.0, 3.0], 0.0), 0.0),
        sub(k.cuboid_r([0.0, 3.25, -1.8], [4.0, 4.0, 3.0], 0.0, rot(43.0, 0.0, 0.0)), 0.0),
        add(k.ell([0.0, 0.1, 6.6], [1.7, 1.45, 1.9]), 0.4),
        add(k.cone([0.0, 0.0, 7.9], [0.0, -0.2, 9.4], 0.95, 0.85), 0.2),
        // shawl
        add(k.tube(&[[-1.6, 0.0, 7.7], [-0.9, -1.1, 7.0], [0.0, -1.5, 6.2]], &[0.55, 0.5]), 0.12),
        add(k.tube(&[[1.6, 0.0, 7.7], [0.9, -1.1, 7.0], [0.0, -1.5, 6.2]], &[0.55, 0.5]), 0.12),
        // belt, bag of herbs on her left hip
        add(k.tube(&ring(1.6, 1.5, 5.1), &[cfg.pick(0.3, 0.5)]), 0.05),
        add(k.ell([1.8, -0.5, 4.2], [0.65, 0.9, 0.95]), 0.08),
    ];
    if !cfg.fdm {
        // folds of the skirt
        for a in [-75.0f64, -45.0, -15.0, 15.0, 45.0, 75.0, 105.0, 140.0, 180.0, 220.0, 255.0] {
            let (s, c) = a.to_radians().sin_cos();
            o.push(sub(k.cone([1.62 * s, 0.1 - 1.62 * c, 4.4], [2.5 * s, -2.5 * c, 1.0], 0.1, 0.28), 0.12));
        }
        o.push(sub(k.tube(&[[1.3, -1.3, 4.6], [2.0, -1.35, 4.35], [2.45, -0.6, 4.5]], &[0.12]), 0.03)); // flap of the bag
    }

    // right hand with the spoon
    let [end, bowl] = spoon();
    let (axis, rs) = ((bowl - end).unit(), cfg.r_haft(0.4));
    let lip = bowl - axis * 0.7;
    o.push(add(Cone(end, lip, rs, rs), 0.05));
    let b = Local::new(bowl, k.r, 1.0);
    o.push(add(b.ell([0.0, 0.0, 0.0], [0.95, 1.2, 0.6]), 0.1));
    if !cfg.fdm {
        o.push(sub(b.ell([0.0, 0.0, 0.6], [0.66, 0.9, 0.5]), 0.04));
    }
    let c = end.lerp(bowl, 0.3);
    let out = k.dir(-1.0, 0.3, -0.2).unit();
    o.extend(grip(cfg, c, axis, out, rs - 0.05, 0.8, 1.0));
    arm(&mut o, &k, -1.0, c + out * 0.65 + k.dir(0.0, 0.55, -0.1), k.dir(-1.0, 0.6, -0.8));
    // left hand on the brim
    let h = hat_place();
    let hold = h.p(2.45, -0.1, -0.35);
    arm(&mut o, &k, 1.0, hold + k.dir(0.1, 0.1, -0.7), k.dir(1.0, 0.4, -0.2));
    o.push(add(Sphere(hold, 0.62), 0.15));
    for y in cfg.choose(vec![-0.75, -0.25, 0.25, 0.7], vec![-0.7, 0.1, 0.8]) {
        let f = cfg.pick(0.3, 0.5);
        o.push(add(h.tube(&[[2.7, 0.6 * y - 0.1, -0.35], [3.1, y - 0.1, 0.15], [2.3, y - 0.1, 0.5]], &[f]), 0.05));
    }

    // head: brows up, eyes on the tongue, mouth open
    let f = Local::new(k.p(0.0, -0.2, 10.3), k.r, 0.8);
    o.extend(kerchief_head(cfg, &f, (0.0, 0.14), [(0.75, 0.3), (0.75, 0.3)], &[[-0.3, -2.1, -1.35], [0.35, -2.1, -1.35]]));
    o.push(add(f.sphere([0.0, -2.55, -0.5], 0.52), 0.15)); // gnome's nose
    o.push(sub(f.ell([0.0, -2.1, -1.5], [0.36, 0.5, 0.38]), 0.05));
    o
}

/// Her hat with its bent point.
fn hat(cfg: &Cfg) -> Vec<Op> {
    let h = hat_place();
    let mut o = vec![add(h.ell([0.0, 0.0, 0.0], [2.9, 2.9, cfg.pick(0.38, 0.55)]), 0.1)];
    o.push(add(h.tube(&[[0.0, 0.0, 0.0], [0.0, -0.3, 1.8], [0.0, -0.7, 3.4], [0.0, -1.8, 4.7]], &[1.75, 1.3, 0.85, 0.45]), 0.2));
    o.push(add(h.tube(&ring(1.65, 1.65, 0.55), &[cfg.pick(0.32, 0.5)]), 0.04));
    o
}

/// Closed ring round the z axis at height z.
fn ring(rx: f64, ry: f64, z: f64) -> Vec<[f64; 3]> {
    linspace(0.0, 360.0, 25).map(|a| a.to_radians().sin_cos()).map(|(s, c)| [rx * s, ry * c, z]).collect()
}

/// Sleeve and forearm from the shoulder on side s to the wrist.
fn arm(o: &mut Vec<Op>, k: &Local, s: f64, wrist: V3, pole: V3) {
    let shoulder = k.p(1.35 * s, 0.1, 7.7);
    let (elbow, wrist) = two_bone(shoulder, wrist, 2.0, 1.9, pole);
    o.push(add(Cone(shoulder, elbow, 0.85, 0.75), 0.2));
    o.push(add(Cone(elbow, elbow.lerp(wrist, 0.6), 0.75, 0.85), 0.1));
    o.push(add(Cone(elbow, wrist, 0.5, 0.48), 0.1));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn whole(m: &Manifold) -> bool {
        m.decompose().iter().filter(|b| b.volume() > 0.01).count() == 1
    }

    /// Toad and herbalist are one body, each also without the other; tongue and spoon join them. They sit in the punt, within
    /// the tile and in front of the porch, which lifts off upward. The small frog sits on the deck.
    #[test]
    fn the_toad_has_the_hat() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let boat = moored(cfg);
            let (beast, bare, lick) = (sculpted(cfg, &toad(cfg)), sculpted(cfg, &healer(cfg)), sculpted(cfg, &tongue(cfg)));
            let mut dressed = healer(cfg);
            dressed.extend(hat(cfg));
            let gnome = sculpted(cfg, &dressed);
            for (name, m) in [("toad", &beast), ("gnome", &gnome), ("tongue", &lick)] {
                assert!(whole(m), "{name}, fdm {fdm}");
            }
            assert!((&beast ^ &boat).volume() > 1.0 && (&gnome ^ &boat).volume() > 0.5, "punt, fdm {fdm}");
            assert!((&lick ^ &beast).volume() > 0.5 && (&lick ^ &gnome).volume() > 0.2, "tongue, fdm {fdm}");
            // the spoon is all that touches the lip
            let touch = &gnome ^ &beast;
            assert!(touch.volume() > 0.01 && touch.volume() < 3.0, "spoon {}, fdm {fdm}", touch.volume());
            // the tongue touches her hat, its brim too, but not her face or hands
            let slap = &lick ^ &bare;
            assert!(slap.volume() < 0.01, "face {:?}, fdm {fdm}", bounds(&slap));

            let all = sculpted(cfg, &consultation(cfg));
            assert!(whole(&all), "all, fdm {fdm}");
            let e = bounds(&all);
            assert!(e[1] > 0.05 - G && e[4] < -16.1 && e[0] > -5.0 && e[3] < G - 0.05, "{e:?}, fdm {fdm}");
            assert!(e[2] > PUNT[2], "through the floor: {e:?}, fdm {fdm}");

            let (z, small) = (18.2, sculpted(cfg, &frog(cfg, &waiting(18.2))));
            let e = bounds(&small);
            assert!(whole(&small) && e[1] > -16.0 && e[3] < 0.6 && e[2] < z, "frog {e:?}, fdm {fdm}");
        }
    }
}
