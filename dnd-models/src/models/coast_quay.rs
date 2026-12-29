//! Modular stone harbor quay, 3x1 in two pieces: a 2-square straight with a flight of steps down to
//! the water and a 1-square outer corner. The deck stands 16 mm above the water base on a coursed
//! ashlar face with a proud coping, iron bollards on the deck and mooring rings on the face. Every
//! piece meets its neighbours at the same deck height and face line, so straights and corners chain
//! into any length of quay or a pier head.
//! Detail pass (#2507): the sea fishes for the land. At the straight a merman angles with a tankard, and a goblin is about
//! to bite. At the corner the last one who did has left his boots, and a gull wears his cap.
use crate::geom::{V3, rot, v};
use crate::kits::coast::{COPE, QZ, bollard, coping_joints, egg, gull, pot_stack, resin_float};
use crate::kits::goblin::{self, Mood};
use crate::kits::place::Local;
use crate::kits::swamp::{WATER, coil, water_plate};
use crate::kits::village::{G, arange, bx, cyl, cyl_y, diff, hull, rod, solid, union};
use crate::kits::village_walls::stone_texture;
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Op, Ring, Sphere, add, rod as bar, sub};
use crate::{Built, Cfg, Manifold, Result};

/// quay face line, tile-local: deck behind it (+Y), water in front (-Y)
const QF: f64 = -2.7;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 256;
    let mut rng = Rng::new(seed as u64);
    let straight = quay_straight(cfg, &mut rng, 2.0 * G).translate(-G / 2.0, 0.0, 0.0);
    let corner = quay_corner(cfg, &mut Rng::new((seed + 1) as u64)).translate(G, 0.0, 0.0);
    Ok(Built { pieces: vec![("straight", straight), ("corner", corner)], info: Vec::new() })
}

/// Solid ashlar quay block over the rectangle x0..x1, y0..y1 from the plate to QZ. The coping
/// course at the top stands 0.6 mm proud of the front face (y0) and, with grow_x1, of the side face
/// (x1), on a 45-degree weathering so it prints without support.
fn quay_block(x0: f64, x1: f64, y0: f64, y1: f64, grow_x1: bool) -> Manifold {
    let g = 0.6;
    let lo = bx(x0, x1, y0, y1, 0.0, QZ - COPE);
    let hi = bx(x0, x1 + (if grow_x1 { g } else { 0.0 }), y0 - g, y1, QZ - COPE + g, QZ);
    hull(&[lo, hi])
}

/// Coursed ashlar face texture in face-local coords (u along the face, y < 0 outward), from the
/// water line up to the coping.
fn ashlar(cfg: &Cfg, l: f64, rng: &mut Rng) -> Manifold {
    stone_texture(
        l,
        WATER - 0.4,
        QZ - COPE - 0.4,
        rng,
        0,
        [3.2, 3.6],
        [5.5, 8.5],
        0.4,
        cfg.choose([0.35, 0.6], [0.45, 0.7]),
        false,
        0.0,
    )
}

/// Flagstone joints on the deck top over x0..x1, y0..y1 (courses along X, staggered cross joints).
/// FDM: larger flags, so fewer shallow groove walls.
fn deck_flags(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, rng: &mut Rng) -> Vec<Manifold> {
    let size = cfg.pick(4.8, 7.0);
    let mut g = Vec::new();
    for y in arange(y0, y1 - 1.0, size) {
        if y > y0 {
            g.push(bx(x0, x1, y - 0.18, y + 0.18, QZ - 0.3, QZ + 1.0));
        }
        for x in arange(x0 + rng.uniform(1.0, size), x1 - 1.0, size * 1.3) {
            g.push(bx(x - 0.18, x + 0.18, y, (y + size).min(y1), QZ - 0.3, QZ + 1.0));
        }
    }
    g
}

/// Iron mooring ring hanging flat against a quay face from a staple plate. along: 'x' for a face
/// on the plane y = y_face (outward -Y), 'y' for a face on the plane x = y_face (outward +X).
fn mooring_ring(cfg: &Cfg, u: f64, zc: f64, y_face: f64, along: &'static str) -> Manifold {
    let t = cfg.fdm_min(0.7, 1.1);
    let (ro, rw) = (2.1, cfg.fdm_min(0.7, 1.1));
    let ring =
        &cyl_y(0.0, zc - ro + 0.3, ro, -t, 0.2, cfg.seg(32)) - &cyl_y(0.0, zc - ro + 0.3, ro - rw, -t - 1.0, 1.0, cfg.seg(32));
    let plate = bx(-1.3, 1.3, -cfg.fdm_min(0.6, 1.1), 0.2, zc - 0.4, zc + 2.0);
    let m = union(&[ring, plate]);
    if along == "x" {
        return m.translate(u, y_face, 0.0);
    }
    m.rotate(0.0, 0.0, 90.0).translate(y_face, u, 0.0)
}

/// Straight quay piece (L long, 1 square deep) centered on the origin: deck, coping, ashlar face,
/// a flight of steps down to the water along the face, two bollards and two mooring rings.
fn quay_straight(cfg: &Cfg, rng: &mut Rng, l: f64) -> Manifold {
    let (hx, hy) = (l / 2.0, G / 2.0 - 0.2);
    let plate = water_plate(cfg, l / G, 1.0, rng, &[], None, &[]);
    let block = quay_block(-hx, hx, QF, hy, false);
    let face = ashlar(cfg, l, rng).translate(0.0, QF, 0.0);
    // steps along the face, landing at the deck edge on the left and running down to the water
    let (n, tread, sw) = (6, 3.2, 6.2);
    let rise = (QZ - WATER - 0.6) / n as f64;
    let xs = -hx + 13.0;
    let mut steps = Vec::new();
    for k in 0..n {
        let zt = QZ - (k + 1) as f64 * rise;
        steps.push(bx(
            xs + k as f64 * tread,
            xs + (k + 1) as f64 * tread + (if k < n - 1 { 0.0 } else { 0.6 }),
            QF - sw,
            QF + 0.1,
            0.0,
            zt,
        ));
    }
    // a 45-degree weathered cheek along the outer edge of the flight keeps the steps from looking pasted on
    steps.push(bx(xs - 0.6, xs, QF - sw, QF + 0.1, 0.0, QZ - COPE + 0.6));
    let flight = union(&steps);
    // tread joints: a shallow groove at the nosing of each step
    let nose = (1..n)
        .map(|k| {
            bx(
                xs + k as f64 * tread - 0.17,
                xs + k as f64 * tread + 0.17,
                QF - sw - 1.0,
                QF,
                QZ - (k + 1) as f64 * rise - 0.3,
                QZ,
            )
        })
        .collect::<Vec<_>>();
    let flight = diff(&flight, &nose);
    let mut cuts = coping_joints(&arange(-hx + 5.5, hx - 1.0, 6.4), QF);
    cuts.extend(deck_flags(cfg, -hx, hx, QF + COPE, hy, rng));
    let body = diff(&union(&[block, face]), &cuts);
    let mut adds = vec![
        bollard(cfg, -hx + 6.5, QF + 3.8, QZ),
        bollard(cfg, hx - 9.0, QF + 3.8, QZ),
        mooring_ring(cfg, -hx + 4.0, QZ - COPE - 2.4, QF - 0.3, "x"),
        mooring_ring(cfg, hx - 6.0, QZ - COPE - 2.4, QF - 0.3, "x"),
    ];
    // cargo on the deck: lobster pots, a rope coil and a glass float
    adds.push(pot_stack(cfg, 4.0, 6.5, -6.0, QZ));
    adds.push(coil(cfg, 13.0, 6.0, QZ - 0.1, 3.2, 3));
    adds.push(resin_float(cfg, -4.0, 8.0, QZ));
    adds.push(sculpted(cfg, &angler(cfg, v(13.5, -8.0, WATER + 1.2))));
    adds.push(sculpted(cfg, &bait(cfg)));
    adds.push(sculpted(cfg, &thirsty_goblin(cfg, v(-11.0, 4.3, QZ))));
    union(&[vec![plate, body, flight], adds].concat())
}

/// Outer corner piece (1 square) centered on the origin: the deck turns the corner at (-QF, QF), so
/// a straight piece fits on its west side and a straight piece turned 90 degrees on its north side.
/// Ashlar on both faces with long quoins at the arris, a bollard on the corner and a ring on the east face.
fn quay_corner(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let h = G / 2.0 - 0.2;
    let xf = -QF;
    let plate = water_plate(cfg, 1.0, 1.0, rng, &[], None, &[]);
    let block = quay_block(-h, xf, QF, h, true);
    let front = ashlar(cfg, xf + h, rng).translate((xf - h) / 2.0, QF, 0.0);
    let side = ashlar(cfg, h - QF, rng).rotate(0.0, 0.0, 90.0).translate(xf, (h + QF) / 2.0, 0.0);
    // quoins: long and short dressed blocks alternating on the arris
    let mut quoins = Vec::new();
    let gap = 0.4;
    for (k, z) in arange(WATER - 0.4, QZ - COPE - 1.0, 3.4).into_iter().enumerate() {
        let zt = (z + 3.4).min(QZ - COPE - 0.4);
        let [lf, ls] = if k % 2 == 0 { [6.0, 3.0] } else { [3.0, 6.0] };
        quoins.push(bx(xf - lf, xf + 0.5, QF - 0.5, QF + 0.3, z + gap / 2.0, zt - gap / 2.0));
        quoins.push(bx(xf - 0.3, xf + 0.5, QF - 0.5, QF + ls, z + gap / 2.0, zt - gap / 2.0));
    }
    let mut cuts = coping_joints(&arange(-h + 4.0, xf - 2.0, 6.4), QF);
    cuts.extend(
        arange(QF + 6.0, h - 1.0, 6.4).into_iter().map(|y| bx(xf - 1.0, xf + 1.0 + 0.6, y - 0.17, y + 0.17, QZ - 0.35, QZ + 1.0)),
    );
    cuts.extend(
        arange(QF + 6.0, h - 1.0, 6.4).into_iter().map(|y| bx(xf + 0.25, xf + 1.6, y - 0.17, y + 0.17, QZ - COPE, QZ + 1.0)),
    );
    cuts.extend(deck_flags(cfg, -h, xf - COPE, QF + COPE, h, rng));
    cuts.extend(finger_marks(cfg));
    let body = diff(&union(&[vec![block, front, side], quoins].concat()), &cuts);
    let mut adds = vec![bollard(cfg, xf - 4.0, QF + 4.0, QZ), mooring_ring(cfg, -1.0, QZ - COPE - 2.4, xf + 0.3, "y")];
    adds.push(iron_ladder(cfg, xf + 0.3, 7.0, 5.0));
    adds.push(coil(cfg, -8.2, 8.8, QZ - 0.1, 3.2, 3));
    adds.push(resin_float(cfg, -1.5, 9.5, QZ));
    adds.extend(BOOTS.into_iter().zip([6.0, -14.0]).map(|(heel, turn)| sculpted(cfg, &boot(cfg, heel, turn))));
    adds.push(sculpted(cfg, &rings_on_water(cfg)));
    adds.push(gull_in_cap(cfg, v(xf - 4.0, QF + 4.0, QZ + 5.9)));
    union(&[vec![plate, body], adds].concat())
}

/// Iron ladder on an east-facing quay face (plane x = x_face) from the water to the deck: two
/// stiles stood off the face on stays and rungs every 2.6 mm, the stiles bent over the coping.
fn iron_ladder(cfg: &Cfg, x_face: f64, yc: f64, w: f64) -> Manifold {
    let (rs, rr) = (cfg.r_haft(0.5), cfg.r_haft(0.45));
    let xo = x_face + 1.4;
    let mut parts = Vec::new();
    for y in [yc - w / 2.0, yc + w / 2.0] {
        parts.push(rod(v(xo, y, WATER - 0.4), v(xo, y, QZ + 1.6), rs, cfg.seg(12)));
        parts.push(rod(v(xo, y, QZ + 1.6), v(x_face - 1.5, y, QZ + 1.6), rs, cfg.seg(12)));
        parts.push(rod(v(x_face - 1.5, y, QZ + 1.6), v(x_face - 1.5, y, QZ - 0.2), rs, cfg.seg(12)));
        for z in [WATER + 3.0, QZ - COPE - 1.5] {
            parts.push(rod(v(x_face - 0.2, y, z), v(xo, y, z), rr, cfg.seg(12)));
        }
    }
    for z in arange(WATER + 1.6, QZ, 2.6) {
        parts.push(rod(v(xo, yc - w / 2.0, z), v(xo, yc + w / 2.0, z), rr, cfg.seg(12)));
    }
    union(&parts)
}

// ---------------------------------------------------------------- the sea fishes for the land
// Each being is modeled in its own frame and faces -Y there.

/// Where the bait stands on the deck, and the tip of the rod straight above it.
const BAIT: V3 = V3([-2.57, 0.27, QZ]);
const ROD_TIP: V3 = V3([-2.4, 0.3, QZ + 12.5]);
/// Heels of the empty boots on the corner; the toes point to the water.
const BOOTS: [V3; 2] = [V3([-8.4, 4.0, QZ]), V3([-5.5, 3.7, QZ])];

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The merman in a straw hat, up to the hips in the water: one hand on the edge of the quay, the rod in the other. His
/// tail comes out of the water behind him. `hips`: the middle of the hips, just over the water.
fn angler(cfg: &Cfg, hips: V3) -> Vec<Op> {
    let k = Local::new(hips, rot(0.0, 0.0, -100.0), 0.92);
    let fin = cfg.r_feature(0.4);
    let mut o = vec![
        add(k.ell([0.0, 0.3, 0.0], [2.6, 2.2, 1.9]), 0.0),
        add(k.cone([0.0, 0.3, 0.5], [0.0, 0.2, 6.5], 1.9, 2.1), 0.4),
        add(k.ell([0.0, 0.1, 8.0], [2.9, 1.9, 2.3]), 0.5),
        // chest and paunch
        add(k.ell([1.1, -1.2, 8.4], [1.2, 0.8, 0.9]), 0.2),
        add(k.ell([-1.1, -1.2, 8.4], [1.2, 0.8, 0.9]), 0.2),
        add(k.ell([0.0, -0.8, 4.6], [1.8, 1.7, 1.9]), 0.4),
        add(k.cone([0.0, 0.0, 9.6], [0.0, -0.3, 12.2], 1.05, 0.95), 0.4),
        // tail, through the water and up again
        add(
            k.vine(&[[0.0, 1.0, -0.3], [0.0, 4.0, -0.9], [0.2, 6.5, 0.4], [0.3, 7.9, 3.0]], &[2.0, 1.5, 1.15, 0.75]),
            0.4,
        ),
        // belt of weed round the hips
        add(Ring(k.p(0.0, 0.25, 1.7), k.dir(0.0, 0.0, 1.0), 1.95 * k.s, cfg.r_haft(0.45)), 0.1),
    ];
    for s in [-1.0, 1.0] {
        // tail fin, three rays on each side
        for tip in [[1.2, 8.9, 6.7], [2.6, 8.8, 6.2], [3.3, 8.4, 4.8]] {
            o.push(add(k.cone([0.3 + 0.2 * s, 7.9, 3.0], [0.3 + tip[0] * s, tip[1], tip[2]], 0.75, fin), 0.35));
        }
        o.push(add(k.sphere([3.0 * s, 0.2, 9.4], 1.25), 0.4));
    }
    // left arm and rod
    let grip = k.p(2.2, -4.2, 7.2);
    let elbow = k.p(3.0, -0.3, 5.6);
    let up = (ROD_TIP - grip).unit();
    let wrist = grip.lerp(elbow, 0.2);
    o.push(add(Cone(k.p(3.0, 0.2, 9.4), elbow, 1.0, 0.8), 0.2));
    o.push(add(Cone(elbow, wrist, 0.8, 0.6), 0.15));
    o.push(add(Cone(grip - up * 0.45, grip + up * 0.45, 0.95, 0.95), 0.15));
    o.push(add(Cone(grip - up * 3.5, grip, 0.62, 0.62), 0.05));
    o.push(add(Cone(grip, ROD_TIP, 0.6, cfg.r_haft(0.45)), 0.05));
    // right arm over the coping, the hand flat on the deck
    let elbow = k.p(-3.0, -3.4, 10.2);
    let (wrist, palm) = (v(10.8, -3.75, QZ + 0.6), v(10.4, -2.7, QZ + 0.35));
    o.push(add(Cone(k.p(-3.0, 0.2, 9.4), elbow, 1.0, 0.8), 0.2));
    o.push(add(Cone(elbow, wrist, 0.8, 0.65), 0.15));
    o.push(add(Cone(wrist, palm, 0.65, 0.8), 0.2));
    for (dx, dy) in cfg.choose(vec![(-1.2, 1.5), (-0.45, 1.9), (0.3, 1.9), (1.0, 1.4)], vec![(-1.3, 1.4), (0.0, 1.9), (1.3, 1.4)]) {
        o.push(add(bar(palm + v(0.4 * dx, 0.3, 0.0), palm + v(dx, dy, -0.1), cfg.r_feature(0.36)), 0.08));
    }
    o.extend(merman_head(cfg, &Local::new(k.p(0.0, -0.5, 13.8), k.r, k.s)));
    if !cfg.fdm {
        // scales: rows of small arcs where the tail leaves the water
        for (y, z, r) in [(6.0, 0.05, 1.27), (6.8, 0.75, 1.1), (7.4, 1.8, 0.95)] {
            o.push(sub(Ring(k.p(0.2, y, z), k.dir(0.0, 0.55, 0.8), r * k.s, 0.13), 0.04));
        }
        o.push(sub(k.sphere([0.0, -2.5, 4.3], 0.22), 0.04)); // navel
    }
    o
}

/// The head of the merman: straw hat pushed back, fins for ears, a beard of weed. k in the middle of the head.
fn merman_head(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let thin = cfg.r_feature(0.36);
    let hat = Local::new(k.c, k.r * rot(-14.0, 0.0, 0.0), k.s);
    let half = cfg.pick(0.4, 0.6);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 0.0], [1.85, 2.05, 2.2]), 0.0),
        add(k.ell([0.0, -0.8, -1.2], [1.4, 1.25, 1.1]), 0.3),
        add(k.cone([0.0, -1.8, 0.2], [0.0, -2.75, -0.35], 0.4, 0.5), 0.12),
        add(hat.disc([0.0, 0.2, 1.55 - half], [0.0, 0.2, 1.55 + half], 3.1, 3.1, 0.15), 0.05),
        add(hat.disc([0.0, 0.2, 1.4], [0.0, 0.2, 3.4], 1.95, 1.6, 0.3), 0.1),
        // hatband
        add(Ring(hat.p(0.0, 0.2, 2.3), hat.dir(0.0, 0.0, 1.0), 1.75 * k.s, cfg.pick(0.32, 0.5)), 0.03),
    ];
    // beard, in five strands down to the chest
    for (x, l) in [(-1.1, 3.4), (-0.55, 4.3), (0.0, 4.9), (0.55, 4.2), (1.1, 3.3)] {
        let sway = if l > 4.25 { 0.3 } else { -0.3 };
        let pts = [[x, -1.35, -1.5], [1.1 * x + sway, -2.1, -0.6 * l], [1.15 * x, -1.75, -l]];
        o.push(add(k.vine(&pts, &[0.6, 0.55, thin]), 0.08));
    }
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere([0.78 * s, -1.72, 0.45], 0.45), 0.03));
        o.push(add(k.vine(&[[0.2 * s, -2.1, -0.75], [1.0 * s, -2.05, -0.8], [1.9 * s, -1.6, -0.4]], &[0.42, 0.4, thin]), 0.06));
        for tip in [[3.0, 0.9, 0.5], [3.2, 1.0, -0.4], [2.7, 0.8, -1.3]] {
            o.push(add(k.cone([1.6 * s, 0.2, 0.0], [tip[0] * s, tip[1], tip[2]], 0.6, thin), 0.2));
        }
        if !cfg.fdm {
            // pupils, on the bait
            o.push(sub(k.sphere([0.72 * s, -2.2, 0.5], 0.17), 0.02));
        }
    }
    o
}

/// The bait: a full tankard on the deck, tied to the line, with a cork float above it.
fn bait(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(BAIT, rot(0.0, 0.0, 70.0), 1.0);
    let line = cfg.r_haft(0.45);
    let mut o = vec![
        add(k.disc([0.0, 0.0, -0.2], [0.0, 0.0, 4.2], 1.6, 1.4, 0.1), 0.0),
        // handle, toward the goblin
        add(Ring(k.p(0.0, 1.5, 2.2), k.dir(1.0, 0.0, 0.0), 1.2, line), 0.08),
        // froth, running over on one side
        add(k.ell([0.0, 0.0, 4.4], [1.45, 1.45, 0.8]), 0.1),
        add(k.sphere([-0.7, -0.5, 4.8], 0.7), 0.1),
        add(k.sphere([0.6, 0.4, 4.9], 0.65), 0.1),
        add(k.cone([-1.35, -0.4, 4.2], [-1.45, -0.4, 2.7], 0.5, 0.4), 0.1),
        add(Cone(k.p(0.0, 0.0, 4.6), ROD_TIP, line, line), 0.05),
        add(k.ell([0.0, 0.0, 9.6], [0.95, 0.95, 1.35]), 0.05),
    ];
    for (z, r) in [(0.7, 1.55), (3.4, 1.42)] {
        o.push(add(Ring(k.p(0.0, 0.0, z), V3([0.0, 0.0, 1.0]), r, cfg.pick(0.3, 0.45)), 0.03));
    }
    if !cfg.fdm {
        o.push(sub(Ring(k.p(0.0, 0.0, 9.6), V3([0.0, 0.0, 1.0]), 0.98, 0.14), 0.03));
    }
    o
}

/// The goblin on its knees and one hand; a finger of the other is already on the handle. `at`: the deck under its belly.
fn thirsty_goblin(cfg: &Cfg, at: V3) -> Vec<Op> {
    let k = Local::new(at, rot(0.0, 0.0, 70.0), 1.0);
    let finger = cfg.r_feature(0.36);
    let mut o = vec![
        add(k.ell([0.0, 3.4, 4.5], [1.8, 1.7, 1.6]), 0.0),
        add(k.cone([0.0, 3.0, 4.6], [0.0, -0.4, 5.4], 1.5, 1.6), 0.4),
        add(k.ell([0.0, -0.6, 5.5], [2.1, 1.9, 1.7]), 0.5),
        add(k.cone([0.0, -1.6, 6.0], [0.0, -3.2, 7.0], 1.0, 1.0), 0.3),
        // belt, and the tail of the shirt over the breeches
        add(Ring(k.p(0.0, 2.1, 4.8), k.dir(0.0, 1.0, -0.2), 1.5, cfg.pick(0.35, 0.5)), 0.06),
        add(k.ell([0.0, 3.6, 5.7], [1.35, 1.3, 0.7]), 0.08),
    ];
    for s in [-1.0, 1.0] {
        // thigh, shin and a bare foot on its toes
        o.push(add(k.cone([0.9 * s, 3.4, 4.0], [1.5 * s, 2.5, 0.95], 1.25, 0.95), 0.3));
        o.push(add(k.cone([1.5 * s, 2.5, 0.9], [1.6 * s, 6.2, 1.0], 0.9, 0.6), 0.15));
        o.push(add(k.cone([1.6 * s, 6.2, 1.1], [1.65 * s, 7.3, 0.6], 0.65, 0.65), 0.15));
        for dx in [-0.5, 0.0, 0.5] {
            o.push(add(k.cone([1.65 * s + 0.6 * dx, 7.2, 0.6], [1.65 * s + 1.3 * dx, 7.0, -0.05], 0.4, finger), 0.06));
        }
    }
    // left arm, on the deck
    o.push(add(k.cone([1.8, -1.2, 5.4], [2.9, -0.9, 2.9], 0.9, 0.65), 0.25));
    o.push(add(k.cone([2.9, -0.9, 2.9], [2.7, -2.6, 0.7], 0.65, 0.55), 0.12));
    o.push(add(k.ell([2.7, -2.9, 0.45], [0.85, 0.85, 0.5]), 0.12));
    for dx in [-0.8, 0.0, 0.8] {
        o.push(add(k.cone([2.7 + 0.6 * dx, -3.3, 0.45], [2.7 + 1.3 * dx, -4.6, 0.25], finger, finger), 0.06));
    }
    // right arm, to the tankard
    o.push(add(k.cone([-1.8, -1.4, 5.5], [-2.6, -3.0, 3.9], 0.9, 0.65), 0.25));
    o.push(add(k.cone([-2.6, -3.0, 3.9], [-1.7, -4.7, 3.6], 0.65, 0.55), 0.12));
    o.push(add(k.ell([-1.55, -5.1, 3.6], [0.75, 0.85, 0.6]), 0.12));
    for (from, tip) in [
        ([-1.2, -5.6, 3.6], [-0.9, -6.85, 3.1]),
        ([-1.7, -5.7, 3.6], [-2.1, -7.1, 3.7]),
        ([-2.0, -5.4, 3.6], [-3.0, -6.4, 3.8]),
        ([-1.0, -5.0, 3.7], [-0.2, -5.7, 4.1]),
    ] {
        o.push(add(k.cone(from, tip, finger, finger), 0.06));
    }
    let head = Local::new(k.p(0.0, -3.7, 7.5), k.r * rot(10.0, 0.0, 0.0), 0.95);
    o.extend(goblin::head(cfg, &head, Mood::Grin, [4.7, 1.3, 1.5]));
    o
}

/// An empty boot, upright, its toes toward -Y before the turn.
fn boot(cfg: &Cfg, heel: V3, turn: f64) -> Vec<Op> {
    let k = Local::new(heel, rot(0.0, 0.0, turn), 1.0);
    vec![
        add(k.disc([0.0, 0.0, 0.3], [0.0, 0.1, 5.0], 1.2, 1.5, 0.12), 0.0),
        add(k.ell([0.0, -1.6, 0.9], [1.15, 1.75, 0.95]), 0.3),
        add(k.cuboid([0.0, -1.1, 0.2], [1.2, 2.3, 0.4], 0.2), 0.05),
        // cuff, and the opening
        add(Ring(k.p(0.0, 0.1, 4.6), V3([0.0, 0.0, 1.0]), 1.42, cfg.pick(0.35, 0.5)), 0.05),
        sub(k.disc([0.0, 0.1, 2.4], [0.0, 0.1, 6.5], cfg.pick(0.75, 0.6), cfg.pick(0.9, 0.7), 0.1), 0.05),
    ]
}

/// Grooves of eight fingers (six on FDM) in the deck, from the toes of the boots over the edge.
fn finger_marks(cfg: &Cfg) -> Vec<Manifold> {
    let (w, n) = (cfg.pick(0.22, 0.32), cfg.choose(4, 3));
    let mut out = Vec::new();
    for hand in [-8.5, -5.4] {
        for i in 0..n {
            let x = hand + (i as f64 - (n - 1) as f64 / 2.0) * cfg.pick(0.75, 1.3);
            let long = 0.35 * (i % 2) as f64;
            let end = |x: f64, y: f64| bx(x - w, x + w, y - 0.1, y + 0.1, QZ - 0.4, QZ + 1.0);
            out.push(hull(&[end(x, 0.1 + long), end(x + 0.4, QF - 1.0)]));
        }
    }
    out
}

/// Rings on the water where he went in, and the last bubbles.
fn rings_on_water(cfg: &Cfg) -> Vec<Op> {
    let c = v(-7.0, -7.9, WATER);
    let up = V3([0.0, 0.0, 1.0]);
    let mut o: Vec<Op> = [2.0, 3.7].map(|r| add(Ring(c, up, r, cfg.pick(0.4, 0.55)), 0.05)).into();
    let r = cfg.pick(0.6, 0.75);
    o.extend([[0.0, 0.0], [0.75, 0.55], [-0.35, 0.85]].map(|[x, y]| add(Sphere(c + v(x, y, 0.1), r), 0.05)));
    o
}

/// The gull on the bollard, looking at the boots; it wears the cap of their owner. `top`: the top of the bollard.
fn gull_in_cap(cfg: &Cfg, top: V3) -> Manifold {
    let half = cfg.pick(0.3, 0.5);
    let cap = [
        cyl(-1.8, 0.0, 3.3 - half, 1.25, 2.0 * half, cfg.seg(24)),
        egg(cfg, v(-1.75, 0.0, 3.4), v(1.1, 1.1, 1.0)),
        egg(cfg, v(-1.65, 0.0, 4.55), v(0.55, 0.55, 0.55)),
    ];
    union(&[vec![gull(cfg)], cap.to_vec()].concat()).translate(-0.8, 0.0, 0.0).rotate(0.0, 0.0, 19.0).translate(top[0], top[1], top[2])
}
