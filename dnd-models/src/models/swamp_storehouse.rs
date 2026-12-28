//! Stilt Storehouse (1x1): a small wattle store raised on four tall log piles, each with an
//! inverted-cone rat guard under the platform. The platform (separate print) carries the store and a
//! narrow porch; a small hatch doorway gives onto stacked grain sacks and clay jars. On the left wall hang
//! onions, a gourd and a flail, on the back wall a winnowing tray and a coil of rope. The reed-thatch
//! roof lifts off. A pole ladder climbs from the water to the porch, and somebody left it standing: one rat
//! hangs baffled under a guard, the others swim to the ladder, climb it, eat from a torn sack on the porch
//! and get stuck in a jar inside. The cat sleeps on the ridge. Pieces: base, store, roof.
use crate::geom::{M3, V3, v};
use crate::kits::sewer::rat;
use crate::kits::swamp::{
    WATER, footing, handrail, jar, lily_pad, reeds, ridge_bands, round_pile, sack, water_plate, wattle_house,
};
use crate::kits::village::{
    Axis, G, T, at, bx, chain, cone, cyl, cyl_x, cyl_y, hull, make_room, on_face, place, ring, rod, sphere, union,
};
use crate::kits::village_props::{cross_brace, ladder, plank_platform};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Radius of the thatch roll on the ridge, centered 0.2 mm below the ridge top.
const ROLL: f64 = 3.4;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 301;
    let mut rng = Rng::new(seed as u64);
    let (pw, pd, pcy) = (18.0, 18.0, 0.0);
    let z_p = 22.0;
    let pr = 1.5;
    let pile_xy = [-5.5, 5.5].into_iter().flat_map(|y| [-5.5, 5.5].into_iter().map(move |x| [x, y])).collect::<Vec<_>>();
    // store walls y -3 .. 9: porch y -9 .. -3
    let (w, d, hcy) = (14.0, 12.0, 3.0);
    let hw = 14.0;
    let plate = water_plate(cfg, 1.0, 1.0, &mut rng, &pile_xy.iter().map(|&[x, y]| [x, y, pr]).collect::<Vec<_>>(), None, &[]);
    let piles = pile_xy.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, z_p, pr, &mut rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, pr, &mut rng, "mud")).collect::<Vec<_>>();
    let guards = pile_xy.iter().copied().map(|[x, y]| rat_guard(cfg, x, y, z_p - 3.0, pr)).collect::<Vec<_>>();
    let braces = vec![
        cross_brace(cfg, [-5.5, 5.5], [5.5, 5.5], 4.5, 14.0, pr, true),
        cross_brace(cfg, [-5.5, -5.5], [-5.5, 5.5], 4.5, 14.0, pr, false),
        cross_brace(cfg, [5.5, -5.5], [5.5, 5.5], 4.5, 14.0, pr, false),
    ];
    let y_front = pcy - pd / 2.0;
    let lad = ladder(cfg, [0.0, y_front - 3.0, WATER - 0.5], [0.0, y_front - 1.2, z_p + 4.6], 5.5, 8, 0.6, 0.45, 2.5);
    let deco = vec![
        reeds(cfg, 7.0, 8.0, 6, &mut rng, 2.4, 1.5, [6.0, 9.0]),
        reeds(cfg, -7.0, -1.0, 5, &mut rng, 2.4, 1.5, [6.0, 9.0]),
        lily_pad(cfg, 7.5, -9.0, 1.8, &mut rng),
        lily_pad(cfg, -10.2, -6.5, 1.6, &mut rng),
        lily_pad(cfg, 0.5, 9.0, 1.8, &mut rng),
        swimmer(cfg, -6.3, -9.8),
    ];
    // two rats on the ladder, their bellies between the rungs: in front of them they would leave the square
    let (foot, head) = (v(0.0, y_front - 3.0, WATER - 0.5), v(0.0, y_front - 1.2, z_p + 4.6));
    let up = (head - foot).unit();
    let out = v(0.0, -up[2], up[1]);
    let mut rats = [(-0.9, 12.5), (0.9, 19.5)]
        .map(|(x, z)| climber(cfg, foot + up * ((z - foot[2]) / up[2]) + v(x, 0.0, 0.0) - out, up, out))
        .to_vec();
    // and one on a pile, its nose against the guard
    let out = v(0.5, -0.87, 0.0).unit();
    rats.push(climber(cfg, v(5.5, -5.5, 14.3) + out * 1.4, v(0.0, 0.0, 1.0), out));
    let hx = G / 2.0 - 0.05;
    let base =
        &union(&[vec![plate], piles, feet, guards, braces, vec![lad], deco, rats].concat()) ^ &bx(-hx, hx, -hx, hx, -1.0, 100.0);
    let (plat, z_top) = plank_platform(cfg, pw, pd, z_p, &mut rng, &[-5.5, 5.5], &pile_xy, 2.6, 0.0, pcy);
    let walls = wattle_house(cfg, w, d, hw, &mut rng, [-1.5, 6.5, 10.0], &[("right", 0.0, 6.0, 4.0, 4.0)], None, 1.3, false);
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let inner = vec![
        sack(cfg, -ix + 2.0, iy - 2.0, -0.1, 1.8),
        sack(cfg, -ix + 2.2, iy - 5.6, -0.1, 1.7),
        sack(cfg, -ix + 2.0, iy - 2.2, 3.7, 1.5),
        jar(cfg, ix - 2.0, iy - 2.0, -0.1, 1.6, 4.6),
        jar(cfg, ix - 2.0, -iy + 2.2, -0.1, 1.5, 4.2),
        jar(cfg, ix - 5.2, iy - 1.9, -0.1, 1.4, 3.8),
        stuck_rat(cfg).translate(ix - 2.0, -iy + 2.2, 4.3),
    ];
    let hung = vec![on_face(&left_wall(cfg), "left", w, d), on_face(&back_wall(cfg), "back", w, d)];
    let store = union(&[vec![walls], inner, hung].concat()).translate(0.0, hcy, z_top);
    let yv = y_front + 0.8;
    let rail = handrail(
        cfg,
        &[[pw / 2.0 - 0.8, hcy - d / 2.0 + 0.5], [pw / 2.0 - 0.8, yv], [3.4, yv]],
        z_top,
        6.0,
        0.7,
        0.55,
        5.0,
        true,
    );
    let store =
        union(&[plat, store, rail, torn_sack(cfg, 5.6, -5.2, z_top), rat(cfg, 1.2, -6.7, z_top + 0.1, -5.0, rat_size(cfg))]);
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, info) = gable_roof(cfg, w, d, hw, &mut rng_r, 52.0, "thatch", 2.6, 1.8, 2.4, "plank", None, None, 3.0, None);
    let bands = ridge_bands(cfg, info.ridge_top, &[-7.6, -3.8, 0.0, 3.8, 7.6], ROLL);
    let roof =
        union(&[roof, bands, sleeping_cat(cfg).translate(0.6, 0.0, info.ridge_top - 0.2 + ROLL)]).translate(0.0, hcy, z_top);
    let mut pieces = vec![("base", base), ("store", store), ("roof", roof)];
    make_room(&mut pieces, "store", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Inverted cone collar on a pile (rat guard) with its rim at height z; the underside slopes at
/// about 50 degrees, so it prints without supports.
fn rat_guard(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let flare = 2.2;
    union(&[
        cone(x, y, z - 1.9, r, r + flare, 1.9, cfg.seg(32)),
        cyl(x, y, z - 0.01, r + flare, cfg.fdm_min(0.8, 1.1), cfg.seg(32)),
    ])
}

/// Ellipsoid with the half-axes r round c.
fn egg(cfg: &Cfg, c: [f64; 3], r: [f64; 3]) -> Manifold {
    at(&sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]), V3(c))
}

/// Scale of the sewer rat here: 5 mm long; its tail is at the print minimum.
fn rat_size(cfg: &Cfg) -> f64 {
    cfg.pick(0.8, 0.85)
}

/// Rat clinging to something at p, its nose towards `nose` and its back towards `back`.
fn climber(cfg: &Cfg, p: V3, nose: V3, back: V3) -> Manifold {
    place(&rat(cfg, 0.0, 0.0, 0.25, 0.0, rat_size(cfg)), M3([nose, back.cross(nose), back]), p)
}

/// Rat swimming along +X with its back and head out of the water, and its bow wave.
fn swimmer(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let (hw, hh) = (cfg.pick(0.4, 0.55), cfg.pick(0.35, 0.5));
    let drop = |dx: f64, dy: f64| egg(cfg, [x + dx, y + dy, WATER], [hw, hw, hh]);
    let wave = union(&[-1.0, 1.0].map(|s| hull(&[drop(2.2, s * 0.6), drop(-3.2, s * 1.8)])));
    // the bevel of the plate starts 0.8 mm inside the edge of the square
    let e = G / 2.0 - 0.9;
    &rat(cfg, x, y, WATER - 0.55, 0.0, rat_size(cfg)) + &(&wave ^ &bx(-e, e, -e, e, 0.0, 10.0))
}

/// Hind end of a rat that went into a jar head first: the rim is at the origin.
fn stuck_rat(cfg: &Cfg) -> Manifold {
    let (leg, toe, tail) = (cfg.pick(0.42, 0.55), cfg.pick(0.5, 0.6), cfg.pick(0.35, 0.5));
    let mut parts = vec![
        egg(cfg, [0.0, 0.0, 0.8], [1.15, 1.15, 1.1]),
        chain(
            &[v(0.0, 0.3, 1.6), v(0.4, 0.8, 2.6), v(0.1, 1.2, 3.4), v(-0.6, 1.0, 4.0)],
            &[cfg.pick(0.45, 0.55), tail],
            cfg.seg(12),
        ),
    ];
    for s in [-1.0, 1.0] {
        // one foot kicks higher than the other
        let up = 0.3 * s;
        parts.push(chain(
            &[v(s * 0.6, -0.3, 1.2), v(s * 1.2, -0.7, 1.9 + up), v(s * 1.2, -1.4, 2.3 + up)],
            &[leg, leg, toe],
            cfg.seg(12),
        ));
    }
    union(&parts)
}

/// Grain sack with a hole gnawed in its foot and the grain that ran out of it, towards -Y.
fn torn_sack(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let mut rng = Rng::new(3010);
    let (hx, hy) = (x - 0.6, y - 1.7);
    let mut parts = vec![sack(cfg, x, y, z - 0.1, 1.8), cone(hx, hy, z - 0.1, 1.6, 0.5, 1.2, cfg.seg(24))];
    // grains on the heap and round its foot
    let g = cfg.pick(0.35, 0.5);
    for k in 0..cfg.choose(16, 8) {
        let a = rng.uniform(0.0, 360.0_f64).to_radians();
        let far = k % 4 == 0;
        let d = if far { rng.uniform(1.4, 1.6) } else { rng.uniform(0.3, 1.4) };
        let h = ((1.6 - d) * 1.1 - 0.1).clamp(0.1, 1.0);
        parts.push(egg(cfg, [hx + d * a.cos(), hy + d * a.sin(), z + h], [g * 1.3, g, g]));
    }
    union(&parts)
}

/// Under the left gable (face-local): a pole with a string of onions, a gourd and a flail.
fn left_wall(cfg: &Cfg) -> Manifold {
    // the wattle stands 0.95 mm proud: everything here is let into it
    let (y, zp) = (-1.2, 10.6);
    let r = cfg.pick(0.5, 0.6);
    let mut parts = vec![cyl_x(y, zp, r, -4.2, 4.2, cfg.seg(16))];
    // onions, plaited two and two
    parts.push(rod(v(-2.7, y, zp), v(-2.7, y, 4.0), r, cfg.seg(12)));
    for k in 0..4 {
        let z = 9.0 - 1.3 * k as f64;
        parts.extend([(-0.6, 0.0), (0.6, -0.5)].map(|(dx, dz)| egg(cfg, [-2.7 + dx, y - 0.2, z + dz], [0.8, 0.8, 0.7])));
    }
    // bottle gourd on a cord
    parts.push(rod(v(0.0, y, zp), v(0.0, y, 8.0), cfg.r_haft(0.45), cfg.seg(12)));
    parts.push(egg(cfg, [0.0, y - 0.1, 8.1], [0.7, 0.7, 0.9]));
    parts.push(egg(cfg, [0.0, y - 0.2, 6.4], [1.15, 1.0, 1.25]));
    // flail: the staff, and the beater on its thong over the pole
    parts.push(rod(v(2.2, y, zp + 0.6), v(2.2, y, 1.2), r, cfg.seg(12)));
    parts.push(chain(&[v(2.2, y, zp + 0.6), v(2.9, y - 0.2, zp + 0.9), v(3.6, y, zp)], &[cfg.r_haft(0.45)], cfg.seg(12)));
    parts.push(rod(v(3.6, y, zp), v(3.6, y, 5.6), cfg.pick(0.65, 0.75), cfg.seg(16)));
    union(&parts)
}

/// Back wall (face-local): a winnowing tray and a coil of rope on their pegs.
fn back_wall(cfg: &Cfg) -> Manifold {
    let (u, z, r) = (-1.5, 6.2, 3.3);
    let ri = r - cfg.pick(0.7, 1.0);
    let tray = &cyl_y(u, z, r, -2.0, 0.0, cfg.seg(48)) - &cyl_y(u, z, ri, -3.0, -1.4, cfg.seg(48));
    // splints of the weave, raised on the bottom of the tray
    let (n, pitch, b) = cfg.choose((2, 1.1, 0.3), (1, 1.7, 0.5));
    let mut splints = Vec::new();
    for k in -n..=n {
        let o = k as f64 * pitch;
        splints.push(bx(o - b, o + b, -1.65, -1.2, -r, r));
        splints.push(bx(-r, r, -1.65, -1.2, o - b, o + b));
    }
    let weave = &union(&splints).rotate(0.0, 45.0, 0.0).translate(u, 0.0, z) ^ &cyl_y(u, z, ri + 0.1, -2.0, 0.0, cfg.seg(48));
    let peg = cfg.pick(0.5, 0.6);
    let mut parts = vec![tray, weave, cyl_y(u, z + r + 0.3, peg, -2.4, 0.3, cfg.seg(16))];
    // rope: two turns side by side, tied at the peg
    let (uc, zc, rr) = (4.0, 6.6, cfg.pick(0.45, 0.6));
    for (dy, dr) in [(-1.1, 0.0), (-1.7, -0.15)] {
        parts.push(ring(1.4 + dr, rr, Axis::Y).translate(uc, dy, zc));
    }
    parts.push(cyl_y(uc, zc + 1.4, peg, -2.6, 0.3, cfg.seg(16)));
    parts.push(bx(uc - 0.55, uc + 0.55, -2.35, -0.6, zc - 2.05, zc - 0.7));
    union(&parts)
}

/// Cat asleep on the ridge roll, facing +X, its legs and tail hanging down both sides; the top of the roll is at the origin.
fn sleeping_cat(cfg: &Cfg) -> Manifold {
    // point on the roll, `deg` down its side s, at the distance h from its surface
    let on = |x: f64, s: f64, deg: f64, h: f64| {
        let a = f64::to_radians(deg);
        v(x, s * (ROLL + h) * a.sin(), (ROLL + h) * a.cos() - ROLL)
    };
    let (leg, paw) = (cfg.pick(0.55, 0.65), cfg.pick(0.7, 0.8));
    let mut parts = vec![hull(&[egg(cfg, [-1.6, 0.0, 0.95], [1.7, 1.5, 1.35]), egg(cfg, [1.3, 0.0, 0.8], [1.4, 1.25, 1.1])])];
    // the head lies on its chin, turned to the front
    let mut head = vec![egg(cfg, [0.0, 0.0, 0.0], [1.15, 1.2, 1.05]), egg(cfg, [0.95, 0.0, -0.3], [0.65, 0.75, 0.5])];
    for s in [-1.0, 1.0] {
        head.push(cone(-0.15, s * 0.72, 0.6, cfg.pick(0.55, 0.65), cfg.pick(0.3, 0.5), 1.15, cfg.seg(12)));
    }
    parts.push(union(&head).rotate(0.0, 0.0, -40.0).translate(3.2, -0.2, 0.9));
    for s in [-1.0, 1.0] {
        // one side hangs lower than the other
        let low = if s < 0.0 { 8.0 } else { 0.0 };
        parts.push(chain(
            &[on(1.7, s, 14.0, 0.5), on(2.0, s, 36.0, 0.4), on(2.1, s, 58.0 + low, 0.4)],
            &[leg, leg, paw],
            cfg.seg(16),
        ));
        parts.push(at(&egg(cfg, [0.0; 3], [1.3, 0.8, 1.1]), on(-1.9, s, 20.0, 0.5)));
        parts.push(chain(&[on(-1.7, s, 28.0, 0.4), on(-1.3, s, 58.0 + low, 0.4)], &[leg, paw], cfg.seg(16)));
    }
    let tail = [on(-3.0, -1.0, 0.0, 0.6), on(-3.6, -1.0, 18.0, 0.4), on(-3.7, -1.0, 45.0, 0.35), on(-3.3, -1.0, 72.0, 0.35)];
    parts.push(chain(&tail, &[cfg.pick(0.5, 0.6)], cfg.seg(16)));
    union(&parts)
}
