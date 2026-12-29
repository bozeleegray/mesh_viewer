//! Boardwalk, straight (1x3): a plank walkway running along Y on six log piles in a water base. The
//! deck (separate print) seats on locating pins on the pile tops; rope handrails on both sides. Pieces:
//! base, deck.
//!
//! A duck leads her brood along the deck and looks back to count them. The last in line hatched from the wrong egg: a
//! baby crocodile, still with a piece of shell on its head and a tired duckling on its back. Behind it stands the nest
//! they came from, and its own mother watches from the water. A frog has moved up onto a rail post.
use crate::geom::{M3, V3, rot, v};
use crate::kits::sculpt::vine;
use crate::kits::swamp::{WALK_W, WATER, Z_P, frog, lily_pad, reeds, rope_rail, walk_base};
use crate::kits::village::{G, bx, cone, cyl, diff, make_room, solid, sphere, torus, union};
use crate::kits::village_props::deck;
use crate::rng::Rng;
use crate::sdf::{Field, Local, Op, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// The ducklings on foot: x, y, and how far each turns its head (degrees). The last one looks back at the crocodile.
const DUCKLINGS: [[f64; 3]; 3] = [[-2.4, -19.0, 12.0], [-1.4, -13.2, -35.0], [-2.2, -7.4, 150.0]];
/// The baby crocodile, the nest and the mother crocodile.
const HATCHLING: [f64; 2] = [-2.0, 7.2];
const NEST: [f64; 2] = [3.2, 27.4];
const MOTHER: [f64; 2] = [-10.4, 17.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(296);
    let l = 3.0 * G / 2.0 - 0.15;
    let hw = WALK_W / 2.0;
    let pile_xy = {
        let mut o = Vec::new();
        for y in [-G, 0.0, G] {
            for x in [-7.0, 7.0] {
                o.push([x, y]);
            }
        }
        o
    };
    let deco = vec![
        reeds(cfg, -8.5, -14.0, 5, &mut rng, WATER, 1.2, [5.0, 8.0]),
        reeds(cfg, 8.0, 13.0, 4, &mut rng, WATER, 1.2, [5.0, 8.0]),
        lily_pad(cfg, -9.5, 5.5, 1.8, &mut rng),
        lily_pad(cfg, 9.6, -30.0, 1.6, &mut rng),
        lily_pad(cfg, -9.8, 30.5, 1.6, &mut rng),
        mother(cfg),
    ];
    let base = walk_base(
        cfg,
        1.0,
        3.0,
        &pile_xy,
        &mut rng,
        &[-G, 0.0, G].into_iter().map(|y| [[-7.0, y], [7.0, y]]).collect::<Vec<_>>(),
        &deco,
        None,
    );
    let (deck_, top) = deck(cfg, &[(-hw, hw, -l, l, "y", vec!["x0", "x1", "y0", "y1"])], &mut rng, Z_P, &pile_xy);
    // -31.75 ... 31.75
    let ys = (0..6).into_iter().map(|k| -1.25 * G + k as f64 * G / 2.0).collect::<Vec<_>>();
    let rails = [-1.0, 1.0]
        .into_iter()
        .map(|s| rope_rail(cfg, &ys.iter().copied().map(|y| [s * (hw - 1.2), y, top]).collect::<Vec<_>>(), 7.5, 1.0))
        .collect::<Vec<_>>();
    // on the ball of a post, turned to the crocodile
    let post_top = top + 9.2;
    let watcher = frog(cfg, hw - 1.2, ys[3], post_top, -90.0, 0.8);
    let story = vec![parade(cfg, top), nest(cfg, top), watcher];
    let mut pieces = vec![("base", base), ("deck", union(&[vec![deck_], rails, story].concat()))];
    make_room(&mut pieces, "deck", "base", 60.0, 1.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Frame of an animal that stands at (x, y, z) and faces `turn` degrees from -Y.
fn stand(x: f64, y: f64, z: f64, turn: f64) -> Local {
    Local { c: v(x, y, z), r: rot(0.0, 0.0, turn), s: 1.0 }
}

/// The solid of an animal, cut off just below the surface it stands on.
fn body(cfg: &Cfg, ops: &[Op], ground: f64) -> Manifold {
    &solid(Field::from_ops(ops, cfg.vox(0.1), 0.6)) ^ &bx(-30.0, 30.0, -60.0, 60.0, ground - 0.3, ground + 40.0)
}

/// The duck, three ducklings on foot, the baby crocodile and the duckling that rides on it.
fn parade(cfg: &Cfg, top: f64) -> Manifold {
    let mut all = vec![body(cfg, &duck(cfg, &stand(-1.6, -27.0, top, 0.0)), top)];
    for [x, y, look] in DUCKLINGS {
        all.push(body(cfg, &duckling(cfg, &stand(x, y, top, 0.0), look, true), top));
    }
    let [x, y] = HATCHLING;
    let mut ops = hatchling(cfg, &stand(x, y, top, 0.0));
    // sits on the back, sunk in a little
    ops.extend(duckling(cfg, &stand(x, y + 0.6, top + 1.9, 0.0), 20.0, false));
    all.push(body(cfg, &ops, top));
    // the piece of eggshell on its head, tipped back
    all.push(shell(cfg, 1.6, 7, false).rotate(-12.0, 6.0, 0.0).translate(x, y - 4.3, top + 2.75));
    union(&all)
}

/// The mother duck in mid-stride, looking back over her left shoulder at the line.
fn duck(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell(v(0.0, 0.4, 3.9), v(2.1, 3.5, 1.9), rot(-6.0, 0.0, 0.0)), 0.0),
        add(l.sphere(v(0.0, -1.7, 4.2), 1.7), 0.5),
        add(l.cone(v(0.0, 3.0, 4.5), v(0.0, 5.0, 5.9), 1.05, cfg.r_feature(0.45)), 0.3),
        add(vine(&[v(0.0, -2.1, 5.0), v(0.0, -2.9, 6.6), v(0.0, -2.6, 8.2)].map(|q| l.p(q)), &[1.35, 1.0, 1.0]), 0.4),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ball(v(1.75 * s, 0.7, 4.3), v(0.65, 2.6, 1.35)), 0.1));
        if !cfg.fdm {
            // the long feathers of the wing
            for z in [3.85, 4.65] {
                o.push(sub(l.cone(v(2.38 * s, 0.4, z), v(2.17 * s, 2.7, z + 0.2), 0.15, 0.15), 0.03));
            }
        }
        // the left foot is in front
        let y = -1.2 * s;
        o.push(add(l.cone(v(0.9 * s, 0.3, 2.6), v(1.0 * s, y + 0.5, 0.4), cfg.r_haft(0.6), cfg.r_haft(0.5)), 0.2));
        o.push(add(l.ball(v(1.0 * s, y, 0.15), v(0.9, 1.25, cfg.pick(0.4, 0.55))), 0.1));
    }
    // the head, in a frame of its own
    let h = Local { c: l.p(v(0.0, -2.6, 8.5)), r: l.r * rot(0.0, 0.0, 140.0), s: 1.0 };
    o.push(add(h.sphere(V3::default(), 1.45), 0.15));
    o.push(add(h.ball(v(0.0, -1.8, -0.35), v(0.8, 1.4, cfg.pick(0.42, 0.52))), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere(v(1.12 * s, -0.6, 0.45), cfg.pick(0.38, 0.5)), 0.02));
    }
    o
}

/// A duckling: all head and down. `look` turns the head; the one that is carried has no legs to be seen.
fn duckling(cfg: &Cfg, l: &Local, look: f64, walks: bool) -> Vec<Op> {
    let mut o = vec![
        add(l.ball(v(0.0, 0.0, 1.75), v(1.35, 1.7, 1.25)), if walks { 0.0 } else { 0.1 }),
        add(l.cone(v(0.0, 1.2, 2.0), v(0.0, 2.1, 2.7), 0.6, cfg.r_feature(0.4)), 0.2),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell(v(1.25 * s, 0.25, 1.9), v(0.4, 0.95, 0.6), rot(12.0, 0.0, 0.0)), 0.06));
        if walks {
            let y = -0.45 * s;
            o.push(add(l.cone(v(0.6 * s, 0.0, 1.1), v(0.65 * s, y + 0.2, 0.3), cfg.r_haft(0.5), cfg.r_haft(0.45)), 0.12));
            o.push(add(l.ball(v(0.65 * s, y - 0.1, 0.15), v(0.58, 0.85, cfg.pick(0.35, 0.5))), 0.08));
        }
    }
    let h = Local { c: l.p(v(0.0, -0.9, 3.5)), r: l.r * rot(0.0, 0.0, look), s: 1.0 };
    o.push(add(h.sphere(V3::default(), 1.15), 0.2));
    o.push(add(h.ball(v(0.0, -1.15, -0.2), v(0.58, 0.8, cfg.pick(0.35, 0.5))), 0.08));
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere(v(0.88 * s, -0.55, 0.35), cfg.pick(0.32, 0.5)), 0.02));
    }
    o
}

/// The baby crocodile, belly on the planks, in step with the ducklings and very pleased.
fn hatchling(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let tail = [v(0.0, 3.0, 1.3), v(0.6, 6.0, 1.0), v(1.6, 8.6, 0.75), v(1.2, 11.2, 0.55), v(-0.4, 13.0, 0.45)];
    let mut o = vec![
        add(l.ball(v(0.0, 0.0, 1.3), v(1.9, 4.0, 1.35)), 0.0),
        add(l.cone(v(0.0, -3.0, 1.5), v(0.0, -5.2, 2.0), 1.5, 1.35), 0.3),
        add(l.ball(v(0.0, -5.8, 2.3), v(1.5, 1.7, 1.15)), 0.2),
        add(l.ball(v(0.0, -8.2, 2.0), v(1.0, 2.3, 0.7)), 0.25),
        add(vine(&tail.map(|q| l.p(q)), &[1.5, 1.15, 0.85, 0.65, 0.5]), 0.3),
    ];
    for s in [-1.0, 1.0] {
        // left foot and right hind foot in front
        let d = -0.5 * s;
        for (y0, y1, dy) in [(-2.2, -2.7, d), (2.2, 2.6, -d)] {
            o.push(add(l.cone(v(1.4 * s, y0, 1.3), v(2.8 * s, y1 + dy, 0.8), 0.8, 0.6), 0.15));
            o.push(add(l.ball(v(3.0 * s, y1 + dy - 0.5, 0.25), v(0.7, 1.05, 0.45)), 0.1));
        }
        o.push(add(l.sphere(v(0.8 * s, -6.4, 3.2), 0.5), 0.04));
        o.push(add(l.sphere(v(0.38 * s, -9.7, 2.5), cfg.pick(0.32, 0.5)), 0.08));
    }
    // ridges down the back, behind the rider, and along the tail
    for [x, y, z] in [[0.05, 3.6, 2.7], [0.4, 5.2, 2.3], [0.9, 6.8, 1.9], [1.5, 8.4, 1.6], [1.5, 10.0, 1.3]] {
        o.push(add(l.cone(v(x, y + 0.1, z - 0.4), v(x, y, z + 0.3), 0.55, cfg.pick(0.3, 0.5)), 0.05));
    }
    // the smile, one line round the snout and up both cheeks
    let half = [v(1.46, -5.9, 2.5), v(1.2, -6.9, 1.95), v(1.0, -8.2, 1.85), v(0.75, -9.7, 1.85)];
    let front = v(0.0, -10.5, 1.9);
    let left = half.map(|q| l.p(v(-q[0], q[1], q[2])));
    let line: Vec<V3> = half.map(|q| l.p(q)).into_iter().chain([l.p(front)]).chain(left.into_iter().rev()).collect();
    let r = cfg.pick(0.16, 0.25);
    o.push(sub(vine(&line, &[r; 9]), 0.03));
    o
}

/// The big crocodile: what shows above the water beside the deck, in line with her young one.
fn mother(cfg: &Cfg) -> Manifold {
    let l = stand(MOTHER[0], MOTHER[1], WATER, 0.0);
    let mut o = vec![
        add(l.ball(v(0.0, 0.6, 0.6), v(2.1, 2.4, 1.5)), 0.0),
        add(l.ball(v(0.0, -4.2, 0.3), v(1.7, 4.2, 1.1)), 0.4),
        add(l.ball(v(0.0, 6.6, -0.2), v(2.0, 4.6, 1.4)), 0.5),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere(v(1.15 * s, -0.4, 2.0), 0.75), 0.1));
        // heavy lids
        o.push(add(l.ell(v(1.15 * s, 0.0, 2.6), v(0.75, 0.8, 0.35), M3::ID), 0.05));
        if !cfg.fdm {
            // slit pupils, on the outside and in front
            let p = v(1.15 * s + 0.45 * s, -1.0, 2.0);
            o.push(sub(l.cone(p - v(0.0, 0.0, 0.3), p + v(0.0, 0.0, 0.3), 0.15, 0.15), 0.02));
        }
        o.push(add(l.sphere(v(0.55 * s, -7.3, 0.95), cfg.pick(0.42, 0.5)), 0.12));
        for k in 0..4 {
            let y = 3.8 + 1.7 * k as f64;
            // the back sinks away towards the tail
            let z = -0.2 + 1.4 * (1.0 - ((y - 6.6) / 4.6).powi(2) - 0.13).max(0.0).sqrt();
            o.push(add(l.cone(v(0.75 * s, y + 0.2, z - 0.4), v(0.75 * s, y, z + 0.4), 0.6, cfg.pick(0.32, 0.5)), 0.06));
        }
    }
    body(cfg, &o, WATER)
}

/// Half an eggshell of radius r with a ragged edge, the edge at z = 0: a dome with its points down, or an open cup with
/// its points up.
fn shell(cfg: &Cfg, r: f64, points: usize, cup: bool) -> Manifold {
    let wall = cfg.pick(0.65, 1.0);
    let ball = sphere(1.0, cfg.seg(40)).scale(r, r, 1.15 * r);
    let mut dome = &ball ^ &bx(-r, r, -r, r, 0.0, 2.0 * r);
    if cup {
        let q = r - wall;
        dome = diff(&dome, &[sphere(1.0, cfg.seg(32)).scale(q, q, 1.15 * r - wall)]);
    }
    let mut parts = vec![dome];
    for k in 0..points {
        let (s, c) = (k as f64 * std::f64::consts::TAU / points as f64).sin_cos();
        // every other point is shorter
        let h = if k % 2 == 0 { 0.75 } else { 0.5 };
        let at = r - wall / 2.0;
        parts.push(cone(at * c, at * s, -h, cfg.pick(0.2, 0.4), wall / 2.0, h + 0.15, 12));
    }
    let m = union(&parts);
    if cup { m.rotate(180.0, 0.0, 0.0) } else { m }
}

/// The nest at the far end of the deck: a ring of twisted reeds with two empty shells, the larger one the crocodile's,
/// and an egg that is not done yet. One more shell has rolled away.
fn nest(cfg: &Cfg, top: f64) -> Manifold {
    let [x, y] = NEST;
    let r = cfg.pick(0.62, 0.8);
    let mut parts = vec![cyl(0.0, 0.0, -0.2, 2.8, 0.9, cfg.seg(40))];
    for (k, (radius, z)) in [(2.9, 0.4), (2.7, 1.0), (2.95, 1.15), (2.8, 1.6)].into_iter().enumerate() {
        // each coil leans its own way
        parts.push(torus(radius, r, 12, cfg.seg(48)).rotate(6.0, 0.0, 100.0 * k as f64).translate(0.0, 0.0, z));
    }
    // round ends down, sunk into the floor of the nest
    parts.push(shell(cfg, 1.5, 7, true).rotate(14.0, -10.0, 0.0).translate(-0.9, -0.3, 2.2));
    parts.push(shell(cfg, 1.1, 6, true).rotate(-16.0, 14.0, 30.0).translate(1.2, 1.1, 1.75));
    parts.push(sphere(1.0, cfg.seg(32)).scale(0.95, 0.95, 1.25).rotate(0.0, 24.0, -50.0).translate(1.15, -1.2, 1.7));
    let nest = &union(&parts).translate(x, y, top) ^ &bx(-20.0, 20.0, -60.0, 60.0, top - 0.3, top + 20.0);
    let stray = shell(cfg, 1.1, 6, true).rotate(20.0, 12.0, 0.0).translate(-3.4, y + 1.2, top + 1.0);
    union(&[nest, stray])
}
