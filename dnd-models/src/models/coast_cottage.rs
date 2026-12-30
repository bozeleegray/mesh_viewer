//! Fisherman's cottage, 2x2. Low whitewashed rubble-stone walls with a stone-dressed door and two
//! small windows, set back on a shingle plot. A net with cork floats hangs on pegs on the east gable
//! wall; three lobster pots, a rope coil and a glass float lie by the door. Inside: flagged floor, a
//! hearth with a pot hanger on the west wall, a table with a bench and a box bed. Two pieces: cottage
//! and a removable 45-degree slate gable roof with a stone chimney stack.
//! Detail pass (#2682): a seal has gone to bed in the box bed, a herring under its flippers, and has eaten the fisherman's
//! supper first. He sits on his lobster pots in nightshirt and nightcap with his pillow; her pup has one of his slippers.
use crate::geom::{V3, rot, v};
use crate::kits::coast::{SH, glass_float, pot_stack, rubble_walls, shingle_plate, wall_net};
use crate::kits::place::{Disc, Local, facing, two_bone};
use crate::kits::swamp::coil;
use crate::kits::village::{FLOOR, Opening, T, arange, bx, cyl, diff, hull, on_face, rod, solid, union};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};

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
    inside.push(sculpted(cfg, &sleeping_seal(cfg, v(ix - 4.5, 0.0, f + 5.0))));
    inside.push(sculpted(cfg, &supper(cfg, v(0.5, 2.6, f + 8.5))));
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
    let fisherman = sculpted(cfg, &fisherman(cfg, POTS));
    let pup = sculpted(cfg, &pup(cfg, PUP));
    let cottage = diff(&union(&[plate, path, body, inside, pots, coil_, flt, fisherman, pup]), &[flags]);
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

// ---------------------------------------------------------------- the seal has the bed
/// Seat of the fisherman: the top of the upper lobster pot.
const POTS: V3 = V3([-5.8, -17.0, SH + 9.5]);
/// The pup on the path, 12 mm in front of the door.
const PUP: V3 = V3([8.2, -18.3, SH + 0.3]);

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// Head of a seal, muzzle toward -y, about 3.5 mm long at scale 1.
fn seal_head(cfg: &Cfg, h: &Local, asleep: bool) -> Vec<Op> {
    let thin = |r: f64| cfg.r_feature(r * h.s) / h.s;
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.35, 1.5, 1.25]), 0.3),
        // chin, nose
        add(h.ell([0.0, -1.15, -0.6], [0.6, 0.65, 0.45]), 0.12),
        add(h.sphere([0.0, -1.85, 0.12], thin(0.32)), 0.04),
    ];
    for s in [-1.0, 1.0] {
        // the pads that carry the whiskers
        o.push(add(h.ell([0.45 * s, -1.4, -0.2], [0.62, 0.65, 0.52]), 0.08));
        if asleep {
            // lids, closed in a downward curve
            o.push(add(h.sphere([0.72 * s, -0.95, 0.45], 0.42), 0.08));
            if !cfg.fdm {
                let lid = [[0.42 * s, -1.33, 0.5], [0.76 * s, -1.38, 0.28], [1.1 * s, -1.08, 0.42]];
                o.push(sub(h.vine(&lid, &[0.13; 3]), 0.03));
            }
        } else {
            o.push(add(h.sphere([0.72 * s, -1.0, 0.42], thin(0.45)), 0.03));
        }
        if !cfg.fdm {
            for (x, z) in [(0.55, -0.05), (0.85, -0.25), (0.55, -0.42)] {
                let y = -1.4 - 0.65 * (1.0 - f64::powi((x - 0.45) / 0.62, 2) - f64::powi((z + 0.2) / 0.52, 2)).max(0.0).sqrt();
                o.push(sub(h.sphere([x * s, y, z], 0.13), 0.02));
            }
        }
    }
    o
}

/// The seal on her back in the bed, `at` on the bed boards in the middle of its width, her head on the bolster (+y) and her
/// tail over the foot board. Her belly lifts the blanket; her flippers hold a herring.
fn sleeping_seal(cfg: &Cfg, at: V3) -> Vec<Op> {
    let k = Local::new(at, rot(0.0, 0.0, 0.0), 1.0);
    let hem = cfg.pick(0.5, 0.6);
    let mut o = vec![
        // the blanket over her
        add(k.ell([0.0, 2.0, 1.6], [3.5, 5.6, 2.3]), 0.0),
        add(k.vine(&[[-3.6, 6.2, 1.2], [-2.6, 6.2, 3.0], [0.0, 6.2, 3.9], [2.6, 6.2, 3.0], [3.6, 6.2, 1.2]], &[hem; 5]), 0.12),
        // chest and neck
        add(k.cone([0.0, 4.8, 1.8], [0.0, 8.4, 2.6], 2.2, 1.6), 0.05),
        // tail
        add(k.vine(&[[0.0, -1.2, 2.0], [0.0, -2.9, 4.2], [0.0, -4.2, 4.9]], &[1.5, 1.05, 0.8]), 0.12),
    ];
    if !cfg.fdm {
        // folds of the blanket, from the belly to the sides
        for (y, s) in [(-0.6, 1.0), (1.4, -1.0), (3.2, 1.0), (4.4, -1.0)] {
            o.push(sub(k.vine(&[[0.9 * s, y, 4.0], [2.3 * s, y + 0.35, 3.3], [3.3 * s, y + 0.2, 2.1]], &[0.18; 3]), 0.08));
        }
    }
    for s in [-1.0, 1.0] {
        // hind flippers, spread; three toes each
        for (x, y, z) in [(0.55, -5.3, 7.3), (1.35, -5.5, 6.9), (2.0, -5.4, 6.2)] {
            o.push(add(k.cone([0.25 * s, -4.1, 4.9], [x * s, y, z], 0.65, 0.5), 0.12));
        }
    }
    // the herring, across her chest
    let fish = Local::new(k.p(0.0, 5.3, 4.5), rot(0.0, 0.0, 62.0), 1.0);
    o.push(add(fish.ell([0.0, 0.0, 0.0], [0.72, 2.2, 0.8]), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(fish.cone([0.0, 1.9, 0.0], [0.65 * s, 3.1, 0.0], 0.45, cfg.r_feature(0.38)), 0.06));
        if !cfg.fdm {
            o.push(sub(fish.sphere([0.45 * s, -1.5, 0.45], 0.2), 0.03));
        }
        // fore flippers, one over the head end of the fish and one over its tail end
        let palm = [0.95 * s, 5.3 - 0.45 * s, 5.1];
        o.push(add(k.cone([1.8 * s, 7.4, 2.8], palm, 0.85, 0.6), 0.15));
        for dx in [-0.5, 0.1] {
            o.push(add(k.cone(palm, [(0.95 + dx) * s, 4.3 - 0.45 * s, 4.9], 0.5, cfg.r_feature(0.4)), 0.08));
        }
    }
    // face up, a little toward the foot of the bed
    let h = Local::new(k.p(0.0, 9.4, 3.5), facing(v(0.0, -0.45, 0.89), v(0.0, 0.89, 0.45)), 1.2);
    o.extend(seal_head(cfg, &h, true));
    o
}

/// The supper on the table: a plate with the head, tail and bones of a fish.
fn supper(cfg: &Cfg, at: V3) -> Vec<Op> {
    let k = Local::new(at, rot(0.0, 0.0, 20.0), 1.0);
    let bone = cfg.r_feature(0.35);
    let mut o = vec![
        add(k.disc([0.0, 0.0, -0.3], [0.0, 0.0, 0.6], 2.3, 2.7, 0.15), 0.0),
        add(k.cone([-1.9, 0.0, 0.75], [1.8, 0.0, 0.75], bone, bone), 0.05),
        // head and tail
        add(k.ell([-1.8, 0.0, 0.8], [0.8, 0.6, 0.5]), 0.05),
        add(k.cone([1.6, 0.0, 0.75], [2.3, 0.6, 0.75], bone, bone), 0.05),
        add(k.cone([1.6, 0.0, 0.75], [2.3, -0.6, 0.75], bone, bone), 0.05),
    ];
    for x in cfg.choose(vec![-0.6, 0.3, 1.1], vec![-0.4, 0.9]) {
        o.push(add(k.cone([x, -0.9, 0.7], [x, 0.9, 0.7], bone, bone), 0.04));
    }
    o
}

/// The pup on the path, facing the fisherman (-X), his slipper crosswise in its mouth. 6 mm high.
fn pup(cfg: &Cfg, at: V3) -> Vec<Op> {
    let k = Local::new(at, rot(0.0, 0.0, -84.0), 1.0);
    let mut o = vec![add(
        k.vine(
            &[[0.0, 3.3, 0.6], [0.0, 1.6, 1.1], [0.0, 0.0, 1.45], [0.0, -1.3, 2.2], [0.0, -1.8, 3.7]],
            &[0.6, 1.2, 1.55, 1.35, 1.05],
        ),
        0.0,
    )];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([1.0 * s, -1.0, 1.4], [2.2 * s, -1.6, 0.4], 0.65, 0.5), 0.15));
        o.push(add(k.cone([2.2 * s, -1.6, 0.4], [2.7 * s, -0.7, 0.35], 0.5, 0.45), 0.08));
        // hind flippers
        o.push(add(k.cone([0.15 * s, 3.2, 0.6], [0.8 * s, 4.6, 0.45], 0.55, 0.45), 0.1));
    }
    // it looks up
    let h = Local::new(k.p(0.0, -2.1, 4.7), rot(-14.0, 0.0, -84.0), 0.9);
    o.extend(seal_head(cfg, &h, false));
    o.extend(slipper(cfg, &Local::new(h.p(0.0, -1.95, -0.65), rot(0.0, 0.0, 6.0), 1.0)));
    o
}

/// A slipper, 3.8 mm long, its toe toward -y, with the middle of its sole near the origin.
fn slipper(cfg: &Cfg, k: &Local) -> Vec<Op> {
    vec![
        add(k.ell([0.0, 0.0, -0.1], [0.85, 1.9, 0.55]), 0.05),
        add(k.ell([0.0, -0.75, 0.15], [0.85, 1.1, 0.7]), 0.1),
        // the opening
        sub(k.ell([0.0, 0.85, 0.75], [cfg.pick(0.5, 0.42), 0.75, 0.6]), 0.05),
    ]
}

/// The fisherman on his lobster pots, facing the path (+X), about 15 mm from the seat `at` to the top of his cap: chin on his
/// fist, elbow on the pillow in his lap. One foot is bare.
fn fisherman(cfg: &Cfg, at: V3) -> Vec<Op> {
    let k = Local::new(at, rot(0.0, 0.0, 0.0), 1.0);
    // the trunk leans forward: x out of the chest, z up the spine
    let t = Local::new(k.p(0.0, 0.0, 1.5), rot(0.0, 12.0, 0.0), 1.0);
    let finger = cfg.r_feature(0.36);
    let mut o = vec![
        add(t.ell([0.0, 0.0, 0.0], [2.0, 2.6, 1.9]), 0.0),
        add(t.cone([0.0, 0.0, 0.3], [0.0, 0.0, 5.0], 2.0, 2.0), 0.4),
        add(t.ell([0.0, 0.0, 6.0], [1.8, 2.8, 2.2]), 0.5),
        add(t.cone([0.0, 0.0, 7.4], [0.7, 0.0, 9.4], 1.1, 1.0), 0.3),
    ];
    for s in [-1.0, 1.0] {
        // leg: his feet stand on the ground
        let hip = k.p(0.5, 1.2 * s, 1.3);
        let ankle = k.p(6.2, 1.4 * s, -8.5);
        let (knee, _) = two_bone(hip, ankle, 6.8, 6.3, v(1.0, 0.15 * s, 0.6));
        o.push(add(Cone(hip, knee, 1.75, 1.35), 0.3));
        o.push(add(Cone(knee, ankle, 1.0, 0.65), 0.1));
        // the foot, toes toward +X
        let f = Local::new(k.p(6.2, 1.4 * s, -9.0), rot(0.0, 0.0, 90.0 + 7.0 * s), 1.0);
        if s > 0.0 {
            o.push(add(f.ell([0.0, -1.0, 0.0], [0.95, 2.1, 0.65]), 0.15));
            o.push(add(f.ell([0.0, -1.7, 0.25], [0.95, 1.3, 0.75]), 0.1));
        } else {
            // bare, on the side of the viewer; the big toe is on the inside
            o.push(add(f.cone([0.0, 0.2, 0.0], [0.0, -1.8, -0.05], 0.7, 0.7), 0.15));
            o.push(add(f.ell([0.0, -1.9, -0.05], [1.0, 0.8, 0.5]), 0.12));
            for (x, y, r) in
                cfg.choose(vec![(0.75, -2.9, 0.42), (0.1, -2.95, 0.33), (-0.4, -2.8, 0.31), (-0.85, -2.55, 0.3)], vec![
                    (0.65, -2.8, 0.55),
                    (-0.5, -2.7, 0.5),
                ])
            {
                o.push(add(f.cone([0.8 * x, -2.0, 0.0], [x, y, 0.0], r, r), 0.05));
            }
        }
        // the nightshirt falls from the knee in folds to the middle of the shin
        let hem = knee.lerp(ankle, 0.5);
        for (i, dy) in [(0.0, 0.55), (1.0, -0.55)] {
            let side = v(0.15 * i, dy, 0.0);
            o.push(add(Disc::new(knee + side * 0.6, hem + side, 1.3, 1.45 + 0.1 * i), 0.15));
        }
    }
    // the shirt between his knees
    let (a, _) = two_bone(k.p(0.5, 0.0, 1.3), k.p(6.2, 0.0, -8.5), 6.8, 6.3, v(1.0, 0.0, 0.6));
    o.push(add(Cone(k.p(1.0, 0.0, 1.3), a, 1.4, 1.1), 0.4));
    o.push(add(Cone(a, a.lerp(k.p(6.2, 0.0, -8.5), 0.42), 1.1, 1.0), 0.3));

    // the pillow, with its four corners
    let pillow = Local::new(k.p(3.7, 0.0, 2.3), rot(0.0, 18.0, 0.0), 1.0);
    o.push(add(pillow.ell([0.0, 0.0, 0.0], [2.2, 3.7, 1.6]), 0.06));
    for (x, y) in [(-1.4, -3.1), (-1.4, 3.1), (1.4, -3.1), (1.4, 3.1)] {
        o.push(add(pillow.cone([0.5 * x, 0.6 * y, 0.0], [x, y, 0.0], 1.1, 0.5), 0.25));
    }

    let shoulder = |s: f64| t.p(0.0, 2.7 * s, 7.0);
    // left arm: elbow on the pillow, fist under the chin
    let (elbow, fist) = (k.p(4.9, 1.7, 4.1), k.p(4.0, 0.5, 9.0));
    o.push(add(Cone(shoulder(1.0), elbow, 1.25, 1.0), 0.25));
    o.push(add(Cone(elbow, elbow.lerp(fist, 0.6), 1.0, 0.95), 0.12));
    o.push(add(Cone(elbow, fist, 0.6, 0.6), 0.1));
    o.push(add(Sphere(fist, 0.95), 0.12));
    // right arm: along the pillow, holding it
    let (elbow, wrist, palm) = (k.p(1.7, -4.2, 4.1), k.p(4.2, -2.8, 4.0), k.p(5.0, -2.2, 3.6));
    o.push(add(Cone(shoulder(-1.0), elbow, 1.25, 1.0), 0.25));
    o.push(add(Cone(elbow, elbow.lerp(wrist, 0.7), 1.0, 0.95), 0.12));
    o.push(add(Cone(elbow, wrist, 0.6, 0.55), 0.1));
    o.push(add(Cone(wrist, palm, 0.6, 0.7), 0.1));
    for d in cfg.choose(vec![-0.75, -0.25, 0.25, 0.75], vec![-0.7, 0.0, 0.7]) {
        let root = palm + v(-0.3 * d, 0.6 * d, 0.0);
        o.push(add(Cone(root, root + v(1.2, 0.5 + 0.4 * d, -0.75), finger, finger), 0.05));
    }

    // head: x out of the face, turned a little to the front and down to the pup
    let h = Local::new(k.p(2.6, 0.0, 11.6), rot(0.0, 12.0, -18.0), 1.0);
    o.extend([
        add(h.ell([0.0, 0.0, 0.0], [1.95, 1.7, 2.1]), 0.2),
        add(h.ell([0.7, 0.0, -1.2], [1.3, 1.25, 1.1]), 0.25),
        add(h.cone([1.7, 0.0, 0.35], [2.15, 0.0, -0.25], 0.4, 0.55), 0.1),
        // nightcap with its rolled edge; the tip hangs down over the shoulder on the side of the viewer
        add(h.ell([-0.3, 0.0, 1.0], [1.85, 1.85, 1.6]), 0.05),
        add(Ring(h.p(-0.2, 0.0, 0.95), h.dir(-0.15, 0.0, 1.0), 1.75, cfg.pick(0.38, 0.5)), 0.05),
        add(
            h.vine(
                &[[-0.5, 0.0, 1.9], [-1.4, -0.9, 2.5], [-2.1, -2.1, 1.7], [-2.1, -2.7, 0.0], [-2.0, -2.8, -1.4]],
                &[1.3, 1.05, 0.8, 0.6, 0.5],
            ),
            0.2,
        ),
        add(h.sphere([-2.0, -2.8, -2.1], 0.85), 0.05),
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([0.0, 1.7 * s, -0.35], [0.45, 0.4, 0.65]), 0.08));
        // tired eyes, the brows high in the middle
        o.push(add(h.sphere([1.62, 0.72 * s, 0.15], cfg.pick(0.35, 0.5)), 0.05));
        o.push(add(h.cone([1.75, 0.4 * s, 0.85], [1.5, 1.15 * s, 0.5], finger, finger), 0.05));
        // moustache
        o.push(add(h.cone([1.85, 0.25 * s, -0.9], [1.45, 1.15 * s, -1.45], 0.42, finger), 0.06));
    }
    // beard, over the fist
    for (y, l) in [(-1.0, 2.7), (-0.35, 3.3), (0.35, 3.3), (1.0, 2.7)] {
        o.push(add(h.cone([1.0, 0.85 * y, -1.5], [1.5, y, -l], 0.75, finger), 0.12));
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn bodies(m: &Manifold) -> usize {
        m.status().unwrap();
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// Each of the four parts is one body; the fisherman and the pup stand on the ground, stay on the plot and apart, and the
    /// seal stays between the walls and below the roof.
    #[test]
    fn the_seal_has_the_bed() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let man = sculpted(cfg, &fisherman(cfg, POTS));
            let pup = sculpted(cfg, &pup(cfg, PUP));
            let seal = sculpted(cfg, &sleeping_seal(cfg, v(13.1, 0.0, FLOOR + 5.0)));
            let supper = sculpted(cfg, &supper(cfg, v(0.5, 2.6, FLOOR + 8.5)));
            for (name, m) in [("fisherman", &man), ("pup", &pup), ("seal", &seal), ("supper", &supper)] {
                assert_eq!(bodies(m), 1, "{name}, fdm {fdm}");
            }
            assert!((&man ^ &pup).is_empty(), "fdm {fdm}");
            for m in [&man, &pup] {
                let b = bounds(m);
                assert!(b[2] < SH + 0.35 && b[2] > 0.5, "{b:?}, fdm {fdm}");
                assert!(b[1] > -24.0 && b[4] < -7.0, "{b:?}, fdm {fdm}");
            }
            let b = bounds(&seal);
            assert!(b[0] > 8.6 && b[3] < 17.6 && b[4] < 11.6 && b[5] < 30.0, "{b:?}, fdm {fdm}");
        }
    }
}
