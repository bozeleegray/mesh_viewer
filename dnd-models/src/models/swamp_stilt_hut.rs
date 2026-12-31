//! Stilt Hut: a wattle-walled hut on a plank platform carried by six log piles standing in a
//! water base. Piles are cross-braced and lashed; the platform (with the hut walls) is a separate
//! print that seats on locating pins on the pile tops; the reed-thatch roof lifts off. A pole ladder
//! climbs from the water to the porch, a punt is moored by the piles, and a mud bank with reeds,
//! cattails and lily pads fills the back corner. Pieces: base, hut, roof.
//!
//! Detail pass (#2784): a goblin goes frogging disguised as a heron, on stilts, with a wooden beak tied over its nose and
//! feathers in its belt. The disguise is too good: a real heron has fallen for it and brings a fish, and has already built a nest
//! on the roof, with two eggs. The frogs are not fooled: one sits on the goblin's head, the other one laughs on a lily pad.
use crate::geom::{V3, linspace, rot, v};
use crate::kits::folk::{Local, grip, two_bone};
use crate::kits::forest_folk::frog;
use crate::kits::goblin::{self, Mood};
use crate::kits::limbs::FlatCone;
use crate::kits::swamp::{WATER, footing, handrail, lily_pad, log_x, punt, reeds, round_pile, water_plate, wattle_texture};
use crate::kits::village::{G, T, arange, bx, cone, cyl, cyl_x, diff, on_face, rod, solid, sphere, union};
use crate::kits::village_props::{cross_brace, ladder, plank_platform};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Ring, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Platform underside (pile tops) and front edge.
const Z_P: f64 = 16.0;
const Y_FRONT: f64 = -16.0;
/// Ridge roll of the thatch: its top above `ridge_top` (radius 3.4, centered 0.2 below it).
const ROLL: f64 = 3.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 294;
    let mut rng = Rng::new(seed as u64);
    // layout
    // platform size and centre y
    let (pw, pd, pcy) = (40.0, 36.0, 2.0);
    let z_p = Z_P;
    // pile radius
    let pr = 2.0;
    let pile_xy = [-13.0, 17.0].into_iter().flat_map(|y| [-16.0, 0.0, 16.0].into_iter().map(move |x| [x, y])).collect::<Vec<_>>();
    // relative to pcy: rows -13, 2, 17
    let joists = [-15.0, 0.0, 15.0];
    // hut walls (outer) and centre y
    let (w, d, hcy) = (32.0, 25.0, 6.5);
    // tall enough that the lintel and rolled mat clear the eaves
    let hw = 40.0;
    // base: water, bank, piles, braces, ladder, punt
    let plate = water_plate(
        cfg,
        2.0,
        2.0,
        &mut rng,
        &pile_xy.iter().map(|&[x, y]| [x, y, pr]).collect::<Vec<_>>(),
        Some([17.0, 19.0, 10.0, 7.0]),
        &[],
    );
    let piles = pile_xy.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, z_p, pr, &mut rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, pr, &mut rng, "mud")).collect::<Vec<_>>();
    let mut braces = Vec::new();
    for y in [-13.0, 17.0] {
        braces.push(cross_brace(cfg, [-16.0, y], [0.0, y], 5.0, 12.5, pr, true));
        braces.push(cross_brace(cfg, [0.0, y], [16.0, y], 5.0, 12.5, pr, true));
    }
    for x in [-16.0, 16.0] {
        braces.push(cross_brace(cfg, [x, -13.0], [x, 17.0], 5.0, 12.5, pr, false));
    }
    let y_front = Y_FRONT;
    let lad = climb(cfg);
    let boat = punt(cfg, 9.5, -21.0, WATER - 0.9, 18.0, 7.0, 4.0);
    let deco = vec![
        reeds(cfg, 18.0, 17.0, 9, &mut rng, WATER + 1.5, 3.0, [7.0, 12.0]),
        reeds(cfg, 8.0, 20.5, 6, &mut rng, WATER + 0.8, 3.0, [7.0, 12.0]),
        reeds(cfg, -20.0, -9.0, 7, &mut rng, 2.4, 3.0, [7.0, 12.0]),
        reeds(cfg, -20.0, 6.0, 5, &mut rng, 2.4, 3.0, [7.0, 12.0]),
        lily_pad(cfg, -12.0, -22.0, 2.4, &mut rng),
        lily_pad(cfg, -17.5, -6.5, 2.0, &mut rng),
        lily_pad(cfg, 4.0, 8.0, 2.6, &mut rng),
        lily_pad(cfg, -6.0, 21.5, 2.2, &mut rng),
    ];
    let (hx, hy) = (G - 0.05, G - 0.05);
    let scene = [suitor(cfg), impostor(cfg), frog(cfg, &on_the_pad(cfg))].map(|o| sculpted(cfg, &o)).to_vec();
    let base = &union(&[vec![plate], piles, feet, braces, vec![lad, boat], deco, scene].concat()) ^ &bx(-hx, hx, -hy, hy, -1.0, 100.0);
    // hut: platform, wattle walls, porch rail, interior
    let (plat, z_top) = plank_platform(cfg, pw, pd, z_p, &mut rng, &joists, &pile_xy, 3.0, 0.0, pcy);
    let frame = &bx(-w / 2.0, w / 2.0, -d / 2.0, d / 2.0, 0.0, hw)
        - &bx(-w / 2.0 + T, w / 2.0 - T, -d / 2.0 + T, d / 2.0 - T, -1.0, hw + 1.0);
    let (door_u, door_w, door_h) = (-6.0, 15.0, 31.0);
    // right face: u, z0, w, h
    let win = [0.0, 15.0, 8.0, 8.0];
    // keep texture and posts clear of the roof eaves
    let tex_top = hw - 2.0;
    let mut cuts = Vec::new();
    let mut adds = Vec::new();
    let door_cut = bx(door_u - door_w / 2.0, door_u + door_w / 2.0, -3.0, T + 3.0, -0.5, door_h);
    let win_cut = bx(win[0] - win[2] / 2.0, win[0] + win[2] / 2.0, -3.0, T + 3.0, win[1], win[1] + win[3]);
    for face in ["front", "right", "back", "left"] {
        let l = if matches!(face, "front" | "back") { w } else { d };
        let tex = wattle_texture(cfg, l - 0.2, 0.0, tex_top, &mut rng, 5.0);
        let mut fc = Vec::new();
        if face == "front" {
            fc.push(door_cut.clone());
            // door posts, lintel log and a rolled reed mat over the doorway
            for s in [-1.0, 1.0] {
                adds.push(on_face(
                    &cyl(door_u + s * (door_w / 2.0 + 1.0), -0.5, 0.0, 1.1, door_h + 2.5, cfg.seg(20)),
                    face,
                    w,
                    d,
                ));
            }
            adds.push(on_face(
                &log_x(cfg, door_u - door_w / 2.0 - 2.5, door_u + door_w / 2.0 + 2.5, -0.6, door_h + 1.2, 1.2),
                face,
                w,
                d,
            ));
            let mut mat = cyl_x(-1.7, door_h + 3.0, 1.4, door_u - door_w / 2.0 - 0.5, door_u + door_w / 2.0 + 0.5, cfg.seg(24));
            if !cfg.fdm {
                mat = diff(
                    &mat,
                    &arange(door_u - door_w / 2.0 + 1.5, door_u + door_w / 2.0, 2.2)
                        .into_iter()
                        .map(|x| {
                            &cyl_x(-1.7, door_h + 3.0, 1.9, x - 0.17, x + 0.17, cfg.seg(24))
                                - &cyl_x(-1.7, door_h + 3.0, 1.15, x - 1.0, x + 1.0, cfg.seg(24))
                        })
                        .collect::<Vec<_>>(),
                );
            }
            let ties = [door_u - 3.5, door_u + 3.5]
                .into_iter()
                .map(|x| bx(x - 0.5, x + 0.5, -3.3, -0.1, door_h + 1.0, door_h + 5.2))
                .collect::<Vec<_>>();
            adds.push(on_face(&union(&[vec![mat], ties].concat()), face, w, d));
        }
        if face == "right" {
            fc.push(win_cut.clone());
            let [u, z0, ww, wh] = win;
            adds.push(on_face(&log_x(cfg, u - ww / 2.0 - 2.0, u + ww / 2.0 + 2.0, -0.6, z0 - 0.9, 0.9), face, w, d));
            adds.push(on_face(&log_x(cfg, u - ww / 2.0 - 2.0, u + ww / 2.0 + 2.0, -0.6, z0 + wh + 0.9, 0.9), face, w, d));
            let bars = vec![
                rod(v(u, T / 2.0, z0 - 0.5), v(u, T / 2.0, z0 + wh + 0.5), cfg.r_haft(0.5), cfg.seg(24)),
                rod(
                    v(u - ww / 2.0 - 0.5, T / 2.0, z0 + wh / 2.0),
                    v(u + ww / 2.0 + 0.5, T / 2.0, z0 + wh / 2.0),
                    cfg.r_haft(0.5),
                    cfg.seg(24),
                ),
            ];
            adds.push(on_face(&union(&bars), face, w, d));
        }
        adds.push(on_face(&diff(&tex, &fc), face, w, d));
        cuts.extend(fc.iter().map(|c| on_face(c, face, w, d)));
    }
    // corner posts
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            adds.push(cyl(sx * (w / 2.0 - 0.6), sy * (d / 2.0 - 0.6), 0.0, 1.9, tex_top, cfg.seg(24)));
        }
    }
    let walls = diff(&frame, &cuts);
    // interior: clay hearth with a stone ring and a pot, sleeping mat, a fish basket
    let (hx_, hy_) = (-6.0, 3.0);
    let mut hearth = vec![cyl(hx_, hy_, -0.1, 4.0, 0.7, cfg.seg(40))];
    for k in 0..8 {
        let a = 2.0 * PI * k as f64 / 8.0;
        hearth.push(sphere(1.0, cfg.seg(16)).scale(1.2, 0.9, 0.9).rotate(0.0, 0.0, a.to_degrees()).translate(
            hx_ + 3.6 * a.cos(),
            hy_ + 3.6 * a.sin(),
            0.7,
        ));
    }
    let pot = &sphere(2.2, cfg.seg(32)).translate(hx_, hy_, 2.6) ^ &bx(-50.0, 50.0, -50.0, 50.0, 0.5, 4.2);
    let pot =
        &union(&[pot, cyl(hx_, hy_, 4.0, 1.6, 0.8, cfg.seg(32))]) - &cyl(hx_, hy_, 3.0, cfg.pick(1.0, 0.6), 3.0, cfg.seg(24));
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let mut mat = bx(ix - 9.0, ix - 0.2, iy - 15.0, iy - 0.2, -0.1, 0.8);
    if !cfg.fdm {
        mat = diff(
            &mat,
            &arange(iy - 14.0, iy - 0.5, 1.6)
                .into_iter()
                .map(|y| bx(ix - 9.1, ix - 0.1, y - 0.17, y + 0.17, 0.5, 1.0))
                .collect::<Vec<_>>(),
        );
    }
    let pillow = sphere(1.0, cfg.seg(24)).scale(3.4, 2.0, 1.2).translate(ix - 4.6, iy - 2.6, 0.9);
    // basket wall
    let bt = cfg.pick(0.9, 1.3);
    let basket = &cone(ix - 3.0, -iy + 3.2, -0.1, 2.0, 2.6, 5.0, cfg.seg(24))
        - &cone(ix - 3.0, -iy + 3.2, 1.0, 2.0 - bt, 2.6 - bt, 5.0, cfg.seg(24));
    let hut = union(&[vec![walls], adds, hearth, vec![pot, mat, pillow, basket]].concat()).translate(0.0, hcy, z_top);
    // porch handrail on the right side of the porch (the ladder lands on the left)
    let yw = hcy - d / 2.0;
    let rail = handrail(
        cfg,
        &[[w / 2.0 - 1.0, yw + 0.5], [w / 2.0 - 1.0, y_front + 0.9], [2.0, y_front + 0.9]],
        z_top,
        8.0,
        0.7,
        0.55,
        7.0,
        true,
    );
    let hut = union(&[plat, hut, rail]);
    // roof: reed thatch, plank gables, steep pitch, deep eaves
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, info) = gable_roof(cfg, w, d, hw, &mut rng_r, 52.0, "thatch", 3.4, 2.4, 2.4, "plank", None, None, 3.0, None);
    let home = sculpted(cfg, &nest(cfg)).translate(7.0, 0.0, info.ridge_top + ROLL);
    let roof = union(&[roof, home]).translate(0.0, hcy, z_top);
    Ok(Built { pieces: vec![("base", base), ("hut", hut), ("roof", roof)], info: Vec::new() })
}

/// The ladder from the water to the porch.
fn climb(cfg: &Cfg) -> Manifold {
    ladder(cfg, [-6.0, Y_FRONT - 6.5, WATER - 0.5], [-6.0, Y_FRONT - 2.0, Z_P + 4.6], 7.0, 6, 0.65, 0.5, 2.5)
}

// ---------------------------------------------------------------- the disguise

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The goblin's frame: the origin between its soles, on the footrests of the stilts.
fn on_stilts() -> Local {
    Local::new(v(-14.0, -19.8, 9.0), rot(0.0, 0.0, -25.0), 0.8)
}

/// Its head, turned from the heron as far as the eyes allow.
fn goblin_head() -> Local {
    let k = on_stilts();
    Local::new(k.p(0.0, -0.6, 12.0), k.r * rot(0.0, 0.0, -15.0), 0.72)
}

/// The heron's frame on the water; it looks at the goblin.
fn suitor_place() -> Local {
    Local::new(v(-21.7, -22.0, WATER), rot(0.0, 0.0, 95.0), 1.0)
}

/// The frog on the lily pad beside the left stilt.
fn on_the_pad(cfg: &Cfg) -> Local {
    let top = WATER + cfg.fdm_min(0.6, 1.1);
    Local::new(v(-12.4, -23.2, top - 0.2), rot(0.0, 0.0, -20.0), cfg.pick(0.75, 0.9))
}

/// Point on the stilt on side s at height z of the goblin's frame. The right one slides away.
fn stilt(s: f64, z: f64) -> V3 {
    let (foot, top) = if s < 0.0 { (v(-3.3, -0.9, -9.0), v(-2.7, -0.35, 8.4)) } else { (v(2.9, -0.1, -9.0), v(2.7, -0.35, 8.4)) };
    foot.lerp(top, (z + 9.0) / 17.4)
}

/// The goblin on its stilts, with the frog it does not know of on its head. It faces -Y in its frame, 14 high at scale 1.
fn impostor(cfg: &Cfg) -> Vec<Op> {
    let k = on_stilts();
    // radius in the frame of a part that must not get too thin
    let haft = |r: f64| cfg.r_haft(r) / k.s;
    let mut o = vec![
        add(k.ell([0.0, 0.4, 4.5], [1.7, 1.45, 1.3]), 0.0),
        add(k.ell([0.0, -0.15, 5.9], [1.8, 1.75, 1.5]), 0.4),
        add(k.ell_r([0.0, -0.05, 7.8], [2.0, 1.45, 1.7], rot(9.0, 0.0, 0.0)), 0.4),
        add(k.cone([0.0, -0.1, 9.0], [0.0, -0.5, 11.0], 0.95, 0.9), 0.2),
    ];
    let pole = cfg.r_haft(0.55);
    let mut toes = Vec::new();
    for s in [-1.0, 1.0] {
        // the stilt; its footrest on a strut
        o.push(add(Cone(k.at(stilt(s, -9.0)), k.at(stilt(s, 8.4)), pole, pole), 0.03));
        let at = stilt(s, 0.0);
        let half = cfg.pick(0.42, 0.65);
        let x = at[0] - 0.95 * s;
        o.push(add(k.cuboid([x, at[1], 0.1 - half], [1.05, 1.3, half], 0.12), 0.03));
        o.push(add(k.cone([x - 0.5 * s, at[1], -0.5], stilt(s, -2.3).0, haft(0.45), haft(0.45)), 0.05));

        // leg, knees knocking
        let (hip, ankle) = (v(0.9 * s, 0.3, 4.3), v(x, at[1] + 0.75, 0.95));
        let (knee, end) = two_bone(hip, ankle, 2.0, 2.0, v(-0.35 * s, -1.0, 0.0));
        o.push(add(k.cone(hip.0, knee.0, 1.0, 0.72), 0.25));
        o.push(add(k.cone(knee.0, end.0, 0.72, haft(0.45)), 0.1));
        let shin = knee - end;
        // side +1 puts the big toe to the left of the foot: that is the right one
        let fwd = k.dir(0.1 * s, -1.0, 0.0);
        let (body, det) = goblin::foot_ops(cfg, k.at(end), fwd, k.c[2], -s, 0.0, 0.68, k.dir(shin[0], shin[1], shin[2]));
        o.extend(body);
        toes.extend(det);

        // arm, the hand closed round the stilt
        let c = k.at(stilt(s, 6.9));
        let axis = (k.at(stilt(s, 8.0)) - c).unit();
        let out = k.dir(s, 0.35, -0.15);
        o.extend(grip(cfg, c, axis, out, pole - 0.05, 0.8, 1.0));
        let wrist = k.local(c + out * (pole + 0.2) + k.dir(0.0, 1.0, 0.0) * 0.4);
        let shoulder = v(1.75 * s, 0.0, 8.5);
        let (elbow, end) = two_bone(shoulder, wrist, 1.8, 1.7, v(0.3 * s, 1.0, -0.3));
        o.push(add(k.cone(shoulder.0, elbow.0, 0.85, 0.62), 0.25));
        o.push(add(k.cone(elbow.0, end.0, 0.62, haft(0.45)), 0.1));
    }
    o.extend(toes);

    // belt, loincloth, and a heron's tail stuck in the belt behind
    let t = cfg.pick(0.65, 1.0);
    let wide = k.dir(1.0, 0.0, 0.0);
    o.push(add(Ring(k.p(0.0, 0.2, 5.0), k.dir(0.0, 0.0, 1.0), 1.7 * k.s, cfg.pick(0.32, 0.5)), 0.05));
    o.push(add(FlatCone::new(k.p(0.0, -1.3, 4.7), k.p(0.0, -1.7, 2.6), 0.8, 0.6, t, wide), 0.1));
    for (x, y, z) in [(-1.5, 2.9, 2.7), (1.5, 2.9, 2.7), (0.0, 3.3, 3.1)] {
        o.push(add(FlatCone::new(k.p(0.3 * x, 1.2, 4.9), k.p(x, y, z), 0.45, 0.65, t, wide), 0.08));
    }

    let h = goblin_head();
    o.extend(goblin::head_ears(cfg, &h, Mood::Stare, [[3.1, 1.5, 0.7], [3.3, 1.2, 1.7]]));
    o.extend(false_beak(cfg, &h));
    o.extend(frog(cfg, &Local::new(h.p(0.0, 0.35, 2.05), rot(0.0, 0.0, -12.0), cfg.pick(0.8, 0.9))));
    o
}

/// The beak over the goblin's nose and the cord that holds it, knotted at the back. h: the head.
fn false_beak(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let tip = cfg.r_feature(0.3) / h.s;
    let mut o = vec![add(h.cone([0.0, -2.2, 0.0], [0.0, -5.3, -0.35], 0.85, tip), 0.04)];
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            o.push(sub(h.cone([0.82 * s, -2.4, -0.05], [0.42 * s, -5.0, -0.34], 0.13, 0.1), 0.03)); // where the two halves meet
        }
    }
    let cord = cfg.pick(0.3, 0.5);
    for s in [-1.0, 1.0] {
        let line = [[0.7 * s, -2.35, -0.3], [1.6 * s, -1.65, -0.5], [2.0 * s, -0.3, -0.45], [1.7 * s, 1.4, -0.2], [0.0, 2.3, 0.0]];
        o.push(add(h.tube(&line, &[cord]), 0.04));
        o.push(add(h.tube(&[[0.0, 2.35, 0.0], [0.6 * s, 2.75, -0.5], [0.8 * s, 2.7, -1.3]], &[cord]), 0.04)); // ends of the bow
    }
    o
}

/// The heron, its crest up, with a fish for the beloved; 17 high, from y = -5.6 to 3.4.
fn suitor(cfg: &Cfg) -> Vec<Op> {
    let k = suitor_place();
    let thin = cfg.r_haft(0.45);
    let tilt = rot(-48.0, 0.0, 0.0);
    let mut o = vec![
        add(k.ell_r([0.0, 0.2, 7.6], [1.5, 2.7, 1.6], tilt), 0.0),
        add(k.cone([0.0, 1.4, 6.3], [0.0, 2.9, 4.5], 0.95, 0.5), 0.35),
        add(k.vine(&[[0.0, -1.1, 9.0], [0.0, -2.2, 10.8], [0.0, -1.5, 12.4], [0.0, -0.6, 13.7], [0.0, -1.1, 14.9]], &[1.2, 0.8, 0.65, 0.65, 0.7]), 0.35),
        add(k.ell([0.0, -1.6, 15.2], [0.75, 1.2, 0.75]), 0.2),
        add(k.cone([0.0, -2.3, 15.2], [0.0, -5.3, 14.6], 0.52, thin), 0.1),
        // the fish, held by the root of its tail
        add(k.ell([0.0, -4.2, 12.8], [cfg.pick(0.62, 0.75), 0.9, 1.9]), 0.05),
        add(k.cone([0.0, -4.2, 14.0], [0.0, -4.2, 15.1], thin, thin), 0.15),
        add(k.cone([0.0, -4.2, 15.1], [0.0, -4.8, 16.0], thin, thin), 0.1),
        add(k.cone([0.0, -4.2, 15.1], [0.0, -3.5, 16.0], thin, thin), 0.1),
    ];
    // crest
    for (y, z) in [(0.3, 17.1), (1.0, 16.2)] {
        o.push(add(k.cone([0.0, -1.3, 15.6], [0.0, y, z], cfg.r_feature(0.4), cfg.r_feature(0.3)), 0.1));
    }
    let leg = cfg.pick(0.45, 0.6);
    for s in [-1.0, 1.0] {
        let knee = [0.75 * s, 0.6, 3.3];
        o.push(add(k.cone([0.65 * s, 0.2, 6.3], knee, leg + 0.1, leg), 0.12));
        o.push(add(k.sphere(knee, leg + 0.12), 0.08));
        o.push(add(k.cone(knee, [0.75 * s, 0.1, -0.6], leg, leg), 0.05));
        // folded wing, plumes on the breast
        o.push(add(k.ell_r([1.25 * s, 0.6, 7.6], [0.6, 2.7, 1.25], tilt), 0.08));
        o.push(add(k.cone([0.45 * s, -1.75, 9.3], [0.6 * s, -2.1, 7.2], 0.42, cfg.r_feature(0.3)), 0.12));
        o.push(add(k.sphere([0.6 * s, -2.05, 15.45], cfg.pick(0.28, 0.36)), 0.02));
        if !cfg.fdm {
            // edges of the wing feathers, along the wing
            for u in [-0.35, 0.35] {
                let on = |t: f64| (v(1.25 * s, 0.6, 7.6) + tilt * v(0.55 * s, t, u - 0.12 * t)).0;
                o.push(sub(k.cone(on(-0.6), on(2.0), 0.12, 0.12), 0.04));
            }
        }
    }
    o
}

/// The nest for two on the ridge: a bowl of sticks with two eggs, 4 mm in radius; z = 0 is the top of the ridge roll.
fn nest(cfg: &Cfg) -> Vec<Op> {
    let up = v(0.0, 0.0, 1.0);
    let mut o = vec![
        add(Ellipsoid(v(0.0, 0.0, -0.5), v(2.9, 2.9, 1.2), rot(0.0, 0.0, 0.0)), 0.0),
        add(Ring(v(0.0, 0.0, 0.3), up, 2.4, 0.75), 0.15),
        add(Ring(v(0.0, 0.0, 1.1), up, 2.65, 0.6), 0.1),
    ];
    // sticks along the rim, every other one dips outward
    let r = cfg.r_haft(0.45);
    let n = cfg.choose(13, 9);
    for (i, a) in linspace(0.0, 360.0 * (1.0 - 1.0 / n as f64), n).enumerate() {
        let (s, c) = a.to_radians().sin_cos();
        let (out, along) = (v(c, s, 0.0), v(-s, c, 0.0));
        let z = if i % 2 == 0 { 1.35 } else { 0.5 };
        let mid = out * (2.75 + 0.15 * (2.1 * i as f64).sin()) + up * z;
        let rise = up * (0.35 * (1.7 * i as f64).cos());
        o.push(add(Cone(mid - along * 1.5 - rise, mid + along * 1.9 + rise + out * 0.2, r, r), 0.04));
    }
    for (x, y, turn) in [(-0.85, 0.2, 25.0), (0.85, -0.2, -30.0)] {
        o.push(add(Ellipsoid(v(x, y, 1.15), v(0.8, 0.8, 1.1), rot(turn, 0.0, 0.0)), 0.03));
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

    /// Goblin and heron are one body each and stand in the plate, clear of each other, of the ladder and of the platform, which
    /// lifts off upward. The nest is one body that sits on the ridge.
    #[test]
    fn the_heron_is_in_love() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let [gob, bird, small, home] =
                [impostor(cfg), suitor(cfg), frog(cfg, &on_the_pad(cfg)), nest(cfg)].map(|o| sculpted(cfg, &o));
            for (name, m) in [("goblin", &gob), ("heron", &bird), ("frog", &small), ("nest", &home)] {
                assert!(whole(m), "{name}, fdm {fdm}");
            }
            for (name, m) in [("goblin", &gob), ("heron", &bird), ("frog", &small)] {
                let e = bounds(m);
                assert!(e[0] > 0.05 - G && e[1] > 0.05 - G && e[4] < Y_FRONT - 0.2, "{name} {e:?}, fdm {fdm}");
                assert!(e[2] > 0.8 && e[2] < WATER + 1.0, "{name} stands at {}, fdm {fdm}", e[2]);
            }
            for (name, a, b) in [("beaks", &gob, &bird), ("ladder", &gob, &climb(cfg)), ("frog", &small, &bird)] {
                assert!((a ^ b).volume() < 1e-6, "{name}, fdm {fdm}");
            }
            let e = bounds(&home);
            assert!(e[2] < -1.0 && e[5] < 3.0 && e[3] - e[0] < 9.0, "nest {e:?}, fdm {fdm}");
        }
    }
}
