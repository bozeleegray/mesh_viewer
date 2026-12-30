//! Steppe Nomad Camp (#162), batch 7: Stake Wall (#187), the straight module, 2x1. An earth bank carries twelve leaning
//! stakes lashed to two rails, with a horse hide and a scroll hide stretched over the outside; short stakes stick out of
//! the slope. Behind the stakes a trampled step, 7 mm up, on which a 25 mm base stands. A shield and a quiver hang on
//! the inside. Pieces: wall, and one clip for a joint.
//!
//! Detail pass (#2553): to a beaver family the wall is a stand of timber. In the middle of the outside one stake is gnawed to
//! an hourglass; the beaver still has its paws on it and looks back over its shoulder, its flat tail on the slope. The next
//! stake is down: a chewed stump, an empty lashing on the upper rail, the stake itself on the short ones. A kit sits on the
//! stump with its teeth in the lower rail, face to the step; another sits on the fallen stake and blunts a short one.
//!
//! Units mm, Z up, front = -Y (the outer side).
use crate::geom::{M3, V3, basis, rot, v};
use crate::kits::place::Local;
use crate::kits::steppe::{Frame, cloud_scroll, horse_relief};
use crate::kits::steppe_camp::quiver;
use crate::kits::steppe_stakes::{
    LOW_R, PITCH, RAILS, STAKE_JOINT_Y, STAKE_R, bank, bank_logs, bank_z, hide, hide_top, inside, low_lines, outside, pointed, rail,
    rail_lash, shield, sod, stake_clip, stake_sockets, stake_y, stakes_without, step_prints,
};
use crate::kits::underdark::filled;
use crate::kits::village::{G, at, bx, cone, cyl, diff, place, solid, union};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Op, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// The gnawed stake and the felled one: their numbers from the left. Between them and the hides the wall is bare.
const GNAWED: usize = 5;
const FELLED: usize = 6;
/// Middle of the hourglass, above the lower rail.
const WAIST_Z: f64 = 18.0;
/// The felled stake: its axis, between the short stakes and the bank, and its ends, the chewed one first.
const LOG: [f64; 2] = [-8.02, 10.75];
const LOG_X: [f64; 2] = [4.3, 24.7];

/// Place of a stake along the wall.
fn stake_x(i: usize) -> f64 {
    -G + (i as f64 + 0.5) * PITCH
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(187);
    let xs: Vec<f64> = (0..12).map(stake_x).collect();
    let low: Vec<f64> = (0..6).map(|i| -G + (2 * i + 1) as f64 * PITCH).collect();
    let mut parts = vec![
        bank(-G, G),
        bank_logs(cfg, -G, G, &[-19.05, -6.35, 6.35, 19.05]),
        stakes_without(cfg, &xs, &[GNAWED, FELLED], &mut rng),
    ];
    let low = low_lines(&low, &mut rng);
    parts.extend(low.iter().map(|&[a, b]| pointed(cfg, a, b, LOW_R)));
    parts.extend(RAILS.map(|h| rail(cfg, h, -G, G)));
    // hides: a horse on the left one, a cloud scroll on the right one
    let (a, b) = (outside(-12.7, 19.0), outside(12.2, 18.4));
    let raised = |f: &Frame| Frame { o: f.o + f.n * hide_top(cfg), ..*f };
    parts.extend([
        hide(cfg, &a, 15.0, 14.5),
        horse_relief(cfg, &raised(&a), 8.6, Some(0.45)),
        hide(cfg, &b, 13.0, 13.0),
        cloud_scroll(cfg, &raised(&b), 7.0, None),
    ]);
    // hung on the inside, clear of the step
    parts.extend([shield(cfg, &inside(9.0, 18.6), 4.0), quiver(cfg, -10.6, -3.45, 14.2, 8.0, [14.6, 0.0, 0.0], 0.0)]);
    parts.extend(timber(cfg));
    parts.push(beavers(cfg, low[5]));
    // the grass stays clear of the beaver and its tail
    parts.push(sod(
        cfg,
        &[
            [-22.6, -9.4], [-15.0, -10.6], [-10.2, -8.8], [-4.6, -10.4], [-8.4, -10.6], [8.6, -11.0], [10.8, -9.0], [15.6, -10.2],
            [21.0, -9.8], [-18.8, -8.2],
        ],
        &mut rng,
    ));
    let prints = [
        [-20.0, 1.2, 80.0], [-15.6, 3.6, 95.0], [-11.4, 0.8, 84.0], [-6.8, 3.2, 100.0], [-2.2, 1.0, 92.0], [2.4, 4.0, 86.0],
        [7.0, 1.4, 98.0], [11.6, 3.8, 90.0], [16.0, 1.0, 82.0], [-13.0, 8.0, 260.0], [-4.0, 7.4, 275.0], [5.0, 8.2, 268.0],
    ];
    let m = &union(&parts) ^ &bx(-G, G, -G / 2.0, G / 2.0, 0.0, 99.0);
    let ends = [[G, STAKE_JOINT_Y, 0.0], [-G, STAKE_JOINT_Y, 180.0]];
    let m = diff(&m, &[step_prints(&prints), stake_sockets(cfg, &ends)]);
    filled(vec![("wall", m), ("clip", stake_clip(cfg, -2.0, 4.6, 20.0))])
}

/// A stake end chewed to a point: from the full radius at the origin up to the height h, in facets as broad as the teeth.
fn chewed(cfg: &Cfg, r: f64, tip: f64, h: f64) -> Manifold {
    let n = cfg.choose(9, 7);
    union(&[
        cone(0.0, 0.0, 0.0, r, 0.62 * r + 0.38 * tip, 0.5 * h, n),
        cone(0.0, 0.0, 0.5 * h - 0.01, 0.7 * r + 0.3 * tip, tip, 0.5 * h, n).rotate(0.0, 0.0, 20.0),
    ])
}

/// What the beavers have done to the two stakes in the middle, and the chips.
fn timber(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(16);
    let (a, b) = (stake_x(GNAWED), stake_x(FELLED));
    let on = |x: f64, z: f64| v(x, stake_y(z), z);
    let up = (on(0.0, 1.0) - on(0.0, 0.0)).unit();
    let turn = basis(up, v(0.0, -1.0, 0.0));
    // the hourglass is cut out of a whole stake
    let half = 2.3;
    let neck = cfg.pick(0.6, 0.8);
    let glass = chewed(cfg, STAKE_R + 0.05, neck, half + 0.05);
    let glass = &glass.translate(0.0, 0.0, -half) + &glass.rotate(180.0, 0.0, 0.0).translate(0.0, 0.0, half);
    let bite = &cyl(0.0, 0.0, -half, 2.4, 2.0 * half, s) - &glass;
    let gnawed = diff(&pointed(cfg, on(a, 6.0), on(a, 29.8), STAKE_R), &[place(&bite, turn, on(a, WAIST_Z))]);
    // the stump, no higher than the crest needs it
    let stump = union(&[cyl(0.0, 0.0, 0.0, STAKE_R, 4.0, s), chewed(cfg, STAKE_R, 0.7, 1.6).translate(0.0, 0.0, 3.99)]);
    // the stake that stood on it, its point to the right
    let [y, z] = LOG;
    let [x0, x1] = LOG_X;
    let log = pointed(cfg, v(x0 + 2.6, y, z), v(x1, y, z), STAKE_R);
    let end = chewed(cfg, STAKE_R, cfg.pick(0.45, 0.6), 2.7).rotate(0.0, -90.0, 0.0).translate(x0 + 2.7, y, z);
    let mut out = vec![gnawed, place(&stump, turn, on(b, 6.0)), log, end, rail_lash(cfg, b, RAILS[1])];
    out.extend(RAILS.map(|h| rail_lash(cfg, a, h)));
    // chips, half sunk into the slope and the crest: x, y, turn
    let k = cfg.pick(1.0, 1.3);
    for &[x, y, t] in &[
        [-3.0, -7.8, 20.0], [-1.9, -11.4, 65.0], [-3.4, -10.9, -30.0], [-5.4, -8.2, 80.0], [-6.6, -9.4, 10.0], [3.4, -8.9, 40.0],
        [-0.6, -6.2, -20.0], [-3.9, -6.0, 50.0], [4.3, -6.3, -60.0],
    ] {
        // slope 57 degrees, crest level
        let tilt = if y < -7.0 { 56.0 } else { 0.0 };
        let chip = bx(-0.75 * k, 0.75 * k, -0.45 * k, 0.45 * k, -0.6, 0.42 * k).rotate(8.0, -10.0, t).rotate(tilt, 0.0, 0.0);
        out.push(at(&chip, v(x, y, bank_z(y))));
    }
    out
}

/// The beaver and its two kits. low: foot and point of the short stake that the second kit is chewing.
fn beavers(cfg: &Cfg, low: [V3; 2]) -> Manifold {
    union(&[parent(cfg), peeping_kit(cfg), chewing_kit(cfg, low[1])].map(|o| solid(Field::from_ops(&o, cfg.vox(0.1), 0.6))))
}

/// Head of a beaver in the frame h: origin in the skull, muzzle to -y, about 5 long. The incisors end at (0, -2.15, -1.6).
fn beaver_head(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let least = |r: f64| r.max(cfg.min_feature() / 2.0 / h.s);
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.55, 1.7, 1.4]), 0.2 * h.s),
        add(h.ell([0.0, -1.5, -0.25], [1.1, 0.95, 0.85]), 0.3 * h.s),
        add(h.ell([0.0, -1.2, -1.05], [0.75, 0.75, 0.45]), 0.2 * h.s),
        add(h.ell([0.0, -2.35, 0.2], [0.5, 0.32, 0.36]), 0.06 * h.s),
        // the two incisors, one block with a groove
        add(h.cuboid([0.0, -2.1, -1.0], [least(0.46), least(0.28), 0.6], 0.08), 0.03),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([0.85 * s, -0.95, -0.45], [0.75, 0.8, 0.7]), 0.2 * h.s));
        o.push(add(h.ell([1.2 * s, 0.45, 1.05], [least(0.5), least(0.36), 0.55]), 0.08));
        o.push(add(h.sphere([0.92 * s, -1.2, 0.6], least(0.3)), 0.03));
        if !cfg.fdm && h.s == 1.0 {
            o.push(sub(h.ell([1.22 * s, 0.1, 1.15], [0.26, 0.2, 0.32]), 0.05));
            o.push(sub(h.sphere([0.22 * s, -2.66, 0.2], 0.12), 0.03));
        }
    }
    if !cfg.fdm {
        o.push(sub(h.cone([0.0, -2.4, -0.75], [0.0, -2.4, -1.7], 0.1, 0.1), 0.02));
    }
    o
}

/// Flat tail with its middle at c: l and w are its half length and half width, `along` runs to its tip, n out of its upper side.
fn paddle(cfg: &Cfg, c: V3, along: V3, n: V3, l: f64, w: f64) -> Vec<Op> {
    let m = basis(n, along);
    let (across, along) = (m * v(1.0, 0.0, 0.0), m * v(0.0, 1.0, 0.0));
    let thick = cfg.pick(0.5, 0.65);
    let mut o = vec![add(Ellipsoid(c, v(w, l, thick), m), 0.15)];
    if l > 2.0 {
        // scales: two sets of grooves that cross, on the upper side
        let (step, r) = cfg.choose((0.8, 0.1), (1.5, 0.22));
        let up = |x: f64, y: f64| 1.0 - (x / w).powi(2) - (y / l).powi(2);
        let on = |x: f64, y: f64| c + across * x + along * y + n * (thick * up(x, y).sqrt());
        let reach = (l / step) as i32;
        for i in -reach..=reach {
            let y = f64::from(i) * step;
            for (sx, sy) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                let (x1, y1) = (0.65 * w * sx, y + 0.65 * w * sy);
                if up(0.0, y) > 0.05 && up(x1, y1) > 0.05 {
                    o.push(sub(Cone(on(0.0, y), on(x1, y1), r, r), 0.03));
                }
            }
        }
    }
    o
}

/// Arm from the shoulder a to the paw at b, the elbow hanging, with fingers toward `to`.
fn arm(cfg: &Cfg, a: V3, b: V3, to: V3, s: f64) -> Vec<Op> {
    let elbow = a.lerp(b, 0.45) - v(0.0, 0.0, 0.7 * s);
    let r = cfg.r_haft(0.55 * s);
    let mut o = vec![
        add(Cone(a, elbow, r.max(0.95 * s), r.max(0.7 * s)), 0.3 * s),
        add(Cone(elbow, b, r.max(0.7 * s), r), 0.15 * s),
        add(Ellipsoid(b, v(r * 1.15, r * 1.15, r * 1.15), M3::ID), 0.1 * s),
    ];
    if s > 0.9 {
        let side = to.cross(v(0.0, 0.0, 1.0)).unit();
        let f = cfg.pick(0.3, 0.5);
        for d in cfg.choose(vec![-0.55, 0.0, 0.55], vec![-0.45, 0.45]) {
            o.push(add(Cone(b + side * d, b + side * (1.3 * d) + to.unit() * 0.95 + v(0.0, 0.0, 0.25), f, f), 0.06));
        }
    }
    o
}

/// The old beaver, 12 mm tall, stands on the slope between the two stakes and looks back over its shoulder.
fn parent(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(0.1, -9.4, 6.3), rot(0.0, 0.0, 195.0), 1.0);
    let fur = {
        let n = Noise3::new(0.7, 2553);
        let amp = cfg.pick(0.2, 0.08);
        move |p: V3| amp * n.at(v(p[0], p[1], 0.35 * p[2]))
    };
    let mut o = vec![
        add(Displace(k.ell([0.0, 0.2, 2.3], [2.3, 2.3, 2.5]), fur.clone(), 0.25), 0.2),
        add(Displace(k.ell([0.0, 0.0, 5.2], [2.15, 2.0, 2.6]), fur.clone(), 0.25), 0.6),
        add(Displace(k.ell([0.0, -0.3, 7.6], [1.75, 1.65, 1.7]), fur, 0.25), 0.5),
        add(k.cone([0.0, -0.2, 8.4], [0.0, 0.0, 9.8], 1.35, 1.25), 0.4),
    ];
    // hind feet on the slope, webbed, toes uphill
    let on = |x: f64, y: f64, up: f64| v(x, y, bank_z(y) + up);
    for x in [-1.75, 1.95] {
        o.push(add(Ellipsoid(v(x, -9.2, 8.1), v(0.95, 1.4, 1.5), M3::ID), 0.3));
        let (heel, ball) = (on(x, -9.7, 0.3), on(1.1 * x, -8.5, 0.35));
        o.push(add(Cone(heel, ball, 0.6, 0.65), 0.15));
        for d in cfg.choose(vec![-0.55, 0.0, 0.55], vec![-0.4, 0.4]) {
            let r = cfg.pick(0.32, 0.5);
            o.push(add(Cone(ball + v(d, 0.0, 0.0), on(1.1 * x + 1.5 * d, -7.8, 0.25), r, r), 0.12));
        }
    }
    // paws on the stake, below the hourglass
    let x = stake_x(GNAWED);
    let front = |z: f64| stake_y(z) - STAKE_R;
    o.extend(arm(cfg, k.p(1.3, -1.0, 7.6), v(x + 0.1, front(14.2) - 0.2, 14.2), v(-1.0, 0.5, 0.0), 1.0));
    o.extend(arm(cfg, k.p(-1.3, -1.0, 7.6), v(x + STAKE_R + 0.25, stake_y(15.0) - 0.3, 15.0), v(-0.4, -1.0, 0.0), 1.0));
    // the tail lies along the foot of the slope, its upper side to the front
    let n = v(0.0, -0.836, 0.549);
    let y = -10.95;
    let mid = v(4.3, y, bank_z(y)) + n * 0.25;
    o.push(add(Cone(v(0.6, -10.5, 7.0), mid + v(-2.6, 0.0, 0.1), 1.2, 0.75), 0.4));
    o.extend(paddle(cfg, mid, v(1.0, 0.0, -0.05), n, 3.1, 1.5));
    o.extend(beaver_head(cfg, &Local::new(v(0.55, -9.5, 16.5), rot(-4.0, 0.0, 50.0), 1.0)));
    o
}

/// The kit on the stump, seen from the step: its head is over the lower rail, its teeth are in it.
fn peeping_kit(cfg: &Cfg) -> Vec<Op> {
    let x = stake_x(FELLED);
    let mut o = vec![
        add(Ellipsoid(v(x, -5.9, 12.1), v(1.35, 1.25, 1.75), M3::ID), 0.1),
        add(Cone(v(x, -5.8, 13.0), v(x, -5.0, 14.6), 1.0, 0.85), 0.3),
    ];
    for s in [-1.0, 1.0] {
        o.extend(arm(cfg, v(x + 0.9 * s, -5.4, 13.0), v(x + 1.35 * s, -3.9, 13.95), v(0.0, 1.0, 0.0), 0.6));
        // feet on the crest, beside the stump
        o.push(add(Ellipsoid(v(x + 1.2 * s, -5.9, 10.3), v(0.55, 1.0, 0.5), M3::ID), 0.15));
    }
    o.extend(paddle(cfg, v(x + 0.9, -7.15, 10.2), v(0.45, -1.0, -0.4), v(0.0, -0.4, 1.0), 1.3, 0.85));
    o.extend(beaver_head(cfg, &Local::new(v(x, -4.95, 14.7), rot(0.0, 0.0, 180.0), 0.7)));
    o
}

/// The kit on the fallen stake: it leans out and has the point of a short stake between its teeth.
fn chewing_kit(cfg: &Cfg, tip: V3) -> Vec<Op> {
    let [y, z] = LOG;
    let x = tip[0];
    let head = v(x, tip[1] + 1.3, tip[2] + 1.3);
    let mut o = vec![
        add(Ellipsoid(v(x, y - 0.75, z + 2.0), v(1.35, 1.3, 1.6), rot(18.0, 0.0, 0.0)), 0.1),
        add(Cone(v(x, y - 1.0, z + 3.0), head + v(0.0, 0.6, -0.1), 1.05, 0.85), 0.3),
    ];
    for s in [-1.0, 1.0] {
        // the paws hold the stake a little below its point
        o.extend(arm(cfg, v(x + 0.9 * s, y - 1.5, z + 2.5), v(x + 0.7 * s, tip[1] + 0.85, tip[2] - 1.5), v(0.0, -1.0, 0.0), 0.6));
        o.push(add(Ellipsoid(v(x + 1.05 * s, y - 0.8, z + 0.9), v(0.55, 0.95, 0.5), rot(20.0, 0.0, 0.0)), 0.15));
    }
    // the tail lies along the log
    o.extend(paddle(cfg, v(x - 1.9, y - 0.1, z + 1.4), v(-1.0, 0.0, 0.0), v(0.0, -0.3, 1.0), 1.4, 0.85));
    o.extend(beaver_head(cfg, &Local::new(head, rot(25.0, 0.0, 0.0), 0.7)));
    o
}
