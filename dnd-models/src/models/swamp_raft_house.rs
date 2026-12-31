//! Floating Raft House (2x2): a wattle cabin on a raft of nine lashed logs floating in a water
//! base. Two cross logs bind the raft at the bow and stern with rope lashings; a split-plank deck
//! covers the middle. At the stern a steering oar rests in a forked crutch post, its blade in the
//! water; a punting pole lies along the deck on two pegs. A mooring stake stands in the water with
//! a rope to the bow. The open front deck holds a sand-box cook fire with a pot, a barrel, a crate
//! and a rope coil. The cabin has a doorway with a rolled reed mat, barred windows and, inside, a
//! small hearth, a sleeping mat, a jar and a sack. The reed-thatch roof lifts off. Pieces: base
//! (water plate, raft and cabin in one print), roof.
//!
//! Detail pass (#2774): a snapping turtle has bitten the blade of the steering oar and pulls it down. The oar lies on its crutch
//! like a seesaw, so the raftman, a halfling, hangs from the handle with his feet in the air. His dog holds on to his shirt, a
//! duck to the tail of the dog. His straw hat has fallen into the water, and a frog has made it its boat.
use crate::geom::{rot, v, V3};
use crate::kits::folk::{Local, grip, two_bone};
use crate::kits::forest_folk::frog;
use crate::kits::mounts::duck;
use crate::kits::swamp::{
    WATER, barrel, coil, crate_box, hearth, jar, lily_pad, reed_mat, reeds, ridge_bands, sack, water_plate, wattle_house,
};
use crate::kits::village::{G, T, arange, at, bx, cone, cyl, cyl_x, cyl_y, cylinder, diff, make_room, rod, solid, sphere, union};
use crate::kits::village_props::{stilts_lashing, walks_rope};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Op, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// axis of the stern cross log
const STERN: [f64; 2] = [-13.9, 6.0];
/// deck top
const DECK: f64 = 5.8;
/// the hat that floats beside the raft
const HAT: [f64; 2] = [-21.2, -11.3];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 307;
    let mut rng = Rng::new(seed as u64);
    let (hx, hy) = (G - 0.05, G - 0.05);
    let plate = water_plate(cfg, 2.0, 2.0, &mut rng, &[], None, &[]);
    // raft: nine logs along X
    // raft centre x
    let rcx = 2.5;
    let r_l = 38.0;
    let lr = 2.1;
    // log axis height
    let zl = WATER + 0.6;
    let log_top = zl + lr;
    let ys = (0..9).map(|k| (-4 + k) as f64 * (2.0 * lr - 0.15)).collect::<Vec<_>>();
    let mut logs = Vec::new();
    for y in ys.iter().copied() {
        let (e0, e1) = (rng.uniform(-1.2, 1.2), rng.uniform(-1.2, 1.2));
        logs.push(raft_log(cfg, rcx - r_l / 2.0 + e0, rcx + r_l / 2.0 + e1, y, zl, lr * rng.uniform(0.93, 1.03), &mut rng));
    }
    let (y_lo, y_hi) = (ys[0] - lr, ys[ys.len() - 1] + lr);
    // cross logs at bow (+X) and stern (-X), lashed to each log
    let cr = 1.5;
    let zc = log_top + cr - 0.6;
    let xs_c = [rcx - r_l / 2.0 + 2.6, rcx + r_l / 2.0 - 2.6];
    let mut cross = Vec::new();
    for xc in xs_c {
        cross.push(cyl_y(xc, zc, cr, y_lo + 0.6, y_hi - 0.6, cfg.seg(20)));
        for y in ys.iter().copied().step_by(2) {
            cross.push(cyl_y(xc, zc, cr + 0.45, y - 0.45, y + 0.45, cfg.seg(20)));
        }
    }
    // split-plank deck between the cross logs
    let (dx0, dx1) = (xs_c[0] + cr + 0.4, xs_c[1] - cr - 0.4);
    let (dy0, dy1) = (y_lo + 1.2, y_hi - 1.2);
    // deck top
    let z_d = log_top + 0.7;
    let mut deck = bx(dx0, dx1, dy0, dy1, log_top - 1.6, z_d);
    if !cfg.fdm {
        deck = diff(
            &deck,
            &[
                arange(dy0 + 2.8, dy1 - 0.5, 2.8)
                    .into_iter()
                    .map(|y| bx(dx0 - 1.0, dx1 + 1.0, y - 0.17, y + 0.17, z_d - 0.3, z_d + 1.0))
                    .collect::<Vec<_>>(),
                {
                    let mut list = Vec::new();
                    for y0 in arange(dy0 + 0.17, dy1 - 0.5, 2.8) {
                        for x in [rng.uniform(dx0 + 6.0, dx1 - 6.0)] {
                            list.push(bx(x - 0.17, x + 0.17, y0, y0 + 2.8 - 0.34, z_d - 0.3, z_d + 1.0));
                        }
                    }
                    list
                },
            ]
            .concat(),
        );
    }
    // cabin
    let (w, d) = (22.0, 18.0);
    // cabin centre: x -2.5 .. 19.5, y -3 .. 15
    let (ccx, ccy) = (rcx + 6.0, 6.0);
    let hw = 37.0;
    let door = [-3.0, 12.0, 30.0];
    let windows = vec![("left", 0.0, 14.0, 7.0, 7.0), ("right", 0.0, 14.0, 7.0, 7.0), ("back", 4.0, 14.0, 7.0, 7.0)];
    let walls = wattle_house(cfg, w, d, hw, &mut rng, door, &windows, None, 1.9, true);
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let inner = vec![
        hearth(cfg, ix - 4.0, iy - 4.0, 2.8, 8, true),
        reed_mat(cfg, -ix + 0.2, -ix + 6.0, -iy + 4.0, iy - 0.2),
        sphere(1.0, cfg.seg(24)).scale(2.2, 1.6, 1.0).translate(-ix + 3.1, iy - 2.2, 0.9),
        jar(cfg, ix - 2.0, -iy + 2.2, -0.1, 1.6, 4.5),
        sack(cfg, ix - 5.6, -iy + 2.4, -0.1, 1.7),
    ];
    let cabin = union(&[vec![walls], inner].concat()).translate(ccx, ccy, z_d);
    // stern: steering oar in a forked crutch post, blade in the water
    let (xs, ys_) = (xs_c[0], 0.0);
    // where the oar rests, blade tip, handle end
    let [b, c, h] = oar_line();
    let orr = cfg.r_haft(0.6);
    let mut oar = vec![rod(c, h, orr, cfg.seg(24)), at(&sphere(orr * 1.3, cfg.seg(16)), h)];
    let u = (b - c) / (b - c).len();
    let el = u[2].asin().to_degrees();
    let yaw = u[1].atan2(u[0]).to_degrees();
    let bt = cfg.pick(0.8, 1.2);
    // the turtle has twisted the blade flat
    let blade = at(&bx(0.0, 7.0, -1.7, 1.7, -bt / 2.0, bt / 2.0).rotate(0.0, -el, yaw), c);
    oar.push(blade);
    let post_r = cfg.r_haft(0.9);
    oar.push(cyl(xs, ys_, zc, post_r, b[2] - orr - zc + 0.3, cfg.seg(20)));
    for s in [-1.0, 1.0] {
        oar.push(cyl(xs, ys_ + s * (orr + 0.55), b[2] - orr - 0.4, cfg.pick(0.5, 0.55), orr * 2.0 + 1.6, cfg.seg(12)));
    }
    oar.push(stilts_lashing(cfg, xs, ys_, zc + 2.5, post_r, 2));
    // punting pole lying along the deck on two pegs (south edge)
    let py = dy0 + 1.6;
    let pz = z_d + 0.8;
    let mut pole = vec![rod(v(dx0 + 0.5, py, pz), v(dx1 - 0.5, py + 0.4, pz), cfg.r_haft(0.6), cfg.seg(24))];
    for x in [dx0 + 4.0, dx1 - 6.0] {
        pole.push(bx(x - 0.6, x + 0.6, py - 1.6, py - 0.4, z_d - 0.1, z_d + 2.0));
    }
    // mooring stake in the water, rope to the bow cross log
    let st = [22.5, -21.5];
    let stake = vec![
        cone(st[0], st[1], 0.6, 1.0, 0.85, 17.0, cfg.seg(20)),
        stilts_lashing(cfg, st[0], st[1], 9.5, 1.0, 1),
        walks_rope(cfg, [st[0], st[1], 10.2], [xs_c[1], y_lo + 2.0, zc + cr * 0.6], 1.2, cfg.r_haft(0.4), 2.5),
    ];
    // front deck dressing
    let (fire_x, fire_y) = (12.0, -11.5);
    let sand = &bx(fire_x - 3.8, fire_x + 3.8, fire_y - 3.8, fire_y + 3.8, z_d - 0.1, z_d + 1.4)
        - &bx(fire_x - 3.0, fire_x + 3.0, fire_y - 3.0, fire_y + 3.0, z_d + 0.8, z_d + 3.0);
    let fire = vec![sand, hearth(cfg, fire_x, fire_y, 2.6, 7, true).translate(0.0, 0.0, z_d + 0.8)];
    let props = [
        vec![
            barrel(cfg, -6.0, -13.5, z_d - 0.1, 2.3, 5.6),
            crate_box(cfg, -0.5, -14.0, z_d - 0.1, 4.6, 12.0),
            coil(cfg, 4.5, -8.5, z_d, 3.2, 3),
        ],
        fire,
    ]
    .concat();
    let deco = vec![
        reeds(cfg, -22.0, 21.0, 7, &mut rng, 2.4, 1.5, [6.0, 10.0]),
        reeds(cfg, 22.5, 21.5, 6, &mut rng, 2.4, 1.2, [6.0, 9.0]),
        reeds(cfg, -22.0, -21.0, 5, &mut rng, 2.4, 1.2, [5.0, 8.0]),
        lily_pad(cfg, -20.5, 11.0, 2.0, &mut rng),
        lily_pad(cfg, -20.0, -12.0, 1.8, &mut rng),
        lily_pad(cfg, 14.0, -22.0, 1.8, &mut rng),
    ];
    // wake ripples hugging the raft sides
    let rh = cfg.fdm_min(0.25, 0.45);
    let rw = cfg.fdm_min(0.7, 1.1);
    let mut wake = Vec::new();
    for y in [y_lo - 1.8, y_hi + 1.8] {
        wake.push(cylinder(30.0, rw / 2.0, rw / 2.0, 12).rotate(0.0, 90.0, 0.0).scale(1.0, 1.0, rh / (rw / 2.0)).translate(
            rcx - 15.0,
            y,
            WATER - 0.05,
        ));
    }
    // the seesaw; it draws no random numbers, so everything else stays as it was
    let crew = vec![sculpted(cfg, &tug_of_war(cfg)), turtle(cfg), hat(cfg), sculpted(cfg, &frog(cfg, &hat_seat()))];
    let base = &union(&[vec![plate], logs, cross, vec![deck, cabin], oar, pole, stake, props, deco, wake, crew].concat())
        ^ &bx(-hx, hx, -hy, hy, -1.0, 100.0);
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, info) = gable_roof(cfg, w, d, hw, &mut rng_r, 50.0, "thatch", 3.0, 2.2, 2.4, "plank", None, None, 3.0, None);
    let roof = union(&[roof.clone(), ridge_bands(cfg, info.ridge_top, &[-8.0, -3.0, 3.0, 8.0], 3.4)]).translate(ccx, ccy, z_d);
    let mut pieces = vec![("base", base), ("roof", roof)];
    make_room(&mut pieces, "base", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Raft log along X from x0 to x1, axis at height z, with sawn ends and (resin) ring cracks.
fn raft_log(cfg: &Cfg, x0: f64, x1: f64, y: f64, z: f64, r: f64, rng: &mut Rng) -> Manifold {
    let log = cyl_x(y, z, r, x0, x1, cfg.seg(24));
    if cfg.fdm {
        return log.clone();
    }
    let mut cuts = Vec::new();
    for _ in 0..2 {
        let xc = rng.uniform(x0 + 3.0, x1 - 3.0);
        cuts.push(
            &cyl_x(y, z, r + 1.0, xc - 0.17, xc + 0.17, cfg.seg(24)) - &cyl_x(y, z, r - 0.3, xc - 1.0, xc + 1.0, cfg.seg(24)),
        );
    }
    diff(&log, &cuts)
}

// ---------------------------------------------------------------- the seesaw

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The steering oar: where it rests in the crutch, the tip of its blade, the end of its handle.
fn oar_line() -> [V3; 3] {
    let (b, c) = (v(STERN[0], 0.0, STERN[1] + 8.5), v(-23.0, -1.8, WATER + 0.8));
    [b, c, b + (b - c) * 0.8]
}

/// Frame at the edge of the blade where the turtle bites: x up along the oar, -Y into the blade, Z off its flat side.
fn bite() -> Local {
    let [b, c, _] = oar_line();
    let u = (b - c).unit();
    let r = rot(0.0, -u[2].asin().to_degrees(), u[1].atan2(u[0]).to_degrees());
    Local::new(c + u * 3.2 + r * v(0.0, 1.7, 0.0), r, 1.0)
}

/// The snapping turtle, in the water beside the stern, its head askew because the blade is.
fn turtle(cfg: &Cfg) -> Manifold {
    let k = Local::new(v(-21.4, 9.8, 0.0), rot(0.0, 0.0, 0.0), 1.0);
    let thin = cfg.r_feature(0.3);
    let top = |x: f64, y: f64| [x, y, 2.9 + 3.0 * (1.0 - (x / 3.4).powi(2) - (y / 4.7).powi(2)).max(0.0).sqrt()];
    let mut o = vec![
        add(k.ell([0.0, 0.0, 2.9], [3.4, 4.7, 3.0]), 0.0),
        add(k.ell([0.0, 0.0, 3.0], [3.65, 5.0, 0.75]), 0.15), // margin of the shell
    ];
    // scutes
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            o.push(sub(k.tube(&[-3.6, -1.8, 0.0, 1.8, 3.6].map(|y| top(0.9 * s, y)), &[0.15; 5]), 0.04));
            for y in [-2.3, 0.1, 2.5] {
                o.push(sub(k.tube(&[0.9, 1.7, 2.5].map(|x| top(x * s, y)), &[0.15; 3]), 0.04));
            }
        }
        for y in [-2.3, 0.1, 2.5] {
            o.push(sub(k.tube(&[-0.9, 0.0, 0.9].map(|x| top(x, y)), &[0.15; 3]), 0.04));
        }
    }
    // three keels of knobs that point to the tail
    for (x, ys) in [(0.0, [-3.3, -1.1, 1.3, 3.6]), (-1.8, [-2.9, -1.0, 1.2, 3.1]), (1.8, [-2.9, -1.0, 1.2, 3.1])] {
        for y in ys {
            let p = top(x, y);
            o.push(add(k.cone([p[0], y - 0.5, p[2] - 0.3], [1.05 * x, y + 0.45, p[2] + 0.35], 0.62, thin), 0.12));
        }
    }
    // saw of a tail
    o.push(add(k.tube(&[[0.0, 4.3, 3.0], [0.3, 5.9, 2.9], [-0.3, 7.6, 2.6]], &[0.95, 0.75, 0.5]), 0.2));
    for (x, y, z) in [(0.2, 5.2, 3.6), (0.25, 6.2, 3.4), (0.0, 7.1, 3.1)] {
        o.push(add(k.cone([x, y, z - 0.3], [x, y + 0.35, z + 0.5], 0.42, thin), 0.06));
    }
    // legs: one forepaw braced on the log ends, the others paddle
    let legs = [
        ([2.1, -3.0, 3.2], [4.0, -4.0, 4.5], [5.1, -5.1, 5.2], [0.8, -0.5, -0.25]),
        ([-2.0, -3.2, 2.9], [-2.7, -5.0, 2.9], [-2.6, -6.6, 2.6], [-0.1, -1.0, -0.1]),
        ([2.0, 3.2, 2.8], [2.8, 4.6, 2.8], [3.0, 5.9, 2.6], [0.2, 1.0, 0.0]),
        ([-2.0, 3.2, 2.8], [-2.7, 4.6, 2.8], [-2.7, 5.9, 2.6], [-0.1, 1.0, 0.0]),
    ];
    for (hip, knee, paw, toward) in legs {
        o.push(add(k.cone(hip, knee, 1.25, 1.0), 0.25));
        o.push(add(k.cone(knee, paw, 1.0, 0.8), 0.2));
        let (f, side) = (V3(toward).unit(), V3(toward).cross(v(0.0, 0.0, 1.0)).unit());
        for d in [-0.5, 0.0, 0.5] {
            let root = V3(paw) + f * 0.45 + side * d;
            o.push(add(k.cone(root.0, (root + f * 0.95 + side * (0.3 * d)).0, 0.36, thin), 0.05)); // claws
        }
    }

    // neck, and the head with the blade in its beak
    let h = bite();
    let nape = h.p(0.0, 2.9, 0.0);
    o.push(add(Cone(k.p(0.0, -3.4, 3.7), nape.lerp(k.p(0.0, -4.3, 4.6), 0.4), 1.6, 1.45), 0.3));
    o.push(add(Cone(nape.lerp(k.p(0.0, -4.3, 4.6), 0.4), nape, 1.45, 1.35), 0.3));
    o.extend([
        add(h.ell([0.0, 2.2, 0.15], [1.75, 1.75, 1.45]), 0.3),
        add(h.ell([0.0, 0.7, 0.75], [1.25, 2.0, 0.85]), 0.25), // upper jaw
        add(h.cone([0.0, 1.8, -0.85], [0.0, -0.6, -0.9], 1.0, 0.6), 0.2),
        add(h.cone([0.0, -0.9, 0.7], [0.0, -1.35, 0.25], 0.5, 0.32), 0.12), // the hook of the beak
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.92 * s, 1.0, 1.15], 0.48), 0.05));
        // brow, drawn down to the nose
        o.push(add(h.cone([0.45 * s, 0.15, 1.5], [1.3 * s, 1.5, 1.65], 0.34, 0.36), 0.06));
        if !cfg.fdm {
            o.push(sub(h.sphere([1.33 * s, 0.75, 1.15], 0.14), 0.02));
            o.push(sub(h.sphere([0.28 * s, -1.05, 1.2], 0.13), 0.02));
            o.push(sub(h.cone([1.05 * s, 0.2, 0.05], [1.55 * s, 1.9, -0.25], 0.14, 0.12), 0.03)); // corner of the mouth
        }
    }
    &sculpted(cfg, &o) ^ &bx(0.1 - G, 0.0, -G, G, 1.4, 20.0)
}

/// The straw hat, upside down in the water, its cord over the brim.
fn hat(cfg: &Cfg) -> Manifold {
    let ([x, y], seg) = (HAT, cfg.seg(48));
    let z = WATER - 0.2;
    let wall = cfg.pick(1.0, 1.4);
    let mut parts = vec![cone(x, y, z, 0.9, 3.2, 2.3, seg)];
    // rounds of plaited straw
    for i in 0..cfg.choose(4, 2) {
        let up = cfg.pick(0.55, 0.9) * (i as f64 + 1.0);
        parts.push(cyl(x, y, z + up - 0.12, 0.9 + up + 0.18, cfg.pick(0.24, 0.4), seg));
    }
    let bowl = &union(&parts) - &cone(x, y, z + 1.0, 1.9 - wall, 3.3 - wall, 1.4, seg);
    let r = cfg.r_haft(0.3);
    let cord = [v(x - 2.0, y - 1.9, z + 2.2), v(x - 1.7, y - 2.9, z + 1.7), v(x - 1.0, y - 4.0, WATER), v(x + 0.6, y - 4.6, WATER)];
    let mut all = vec![bowl];
    for w in cord.windows(2) {
        all.extend([rod(w[0], w[1], r, cfg.seg(12)), at(&sphere(r, cfg.seg(12)), w[1])]);
    }
    union(&all)
}

/// The frog's place in the hat, facing the front.
fn hat_seat() -> Local {
    Local::new(v(HAT[0], HAT[1], WATER + 1.0), rot(0.0, 0.0, 15.0), 0.85)
}

/// The raftman's frame: he hangs above the deck and faces along the oar, toward the turtle.
fn hanging() -> Local {
    Local::new(v(-7.9, 1.19, DECK + 2.0), rot(0.0, 0.0, -78.8), 1.0)
}

/// The dog's frame: at the raftman's left, facing him.
fn dog_place() -> Local {
    Local::new(v(-5.4, -7.0, DECK - 0.05), rot(0.0, 0.0, 191.5), 1.0)
}

/// Between the dog's teeth, and the end of its tail.
const DOG_BITE: [f64; 3] = [0.0, -3.1, 5.0];
const DOG_TAIL: [f64; 3] = [2.4, 3.0, 2.6];

/// Raftman, dog and duck, one body.
fn tug_of_war(cfg: &Cfg) -> Vec<Op> {
    let mut o = raftman(cfg);
    o.extend(dog(cfg));
    // the duck has the end of the tail in its bill
    let r = rot(0.0, 0.0, 107.5);
    let at = dog_place().at(V3(DOG_TAIL)) + r * v(0.0, 2.3, 0.0);
    o.extend(duck(cfg, &Local::new(v(at[0], at[1], DECK - 0.05), r, 1.0), 0.0));
    o
}

fn raftman(cfg: &Cfg) -> Vec<Op> {
    let k = hanging();
    let mut o = vec![
        add(k.ell([0.0, 0.8, 6.0], [2.0, 1.75, 2.2]), 0.0),
        add(k.ell([0.0, 0.9, 8.0], [2.0, 1.4, 1.4]), 0.5),
        add(k.cone([0.0, 0.9, 8.6], [0.0, 1.2, 9.8], 0.95, 0.85), 0.15),
    ];
    // legs: the left one kicks forward, the right one looks for the deck. Breeches, bare calves, big bare feet
    for (s, knee, ankle, tilt) in [(1.0, [1.3, -1.5, 4.7], [1.5, -2.6, 2.9], -50.0), (-1.0, [-1.2, -0.7, 3.3], [-1.2, -0.3, 1.3], 40.0)] {
        o.push(add(k.cone([0.85 * s, 0.7, 4.9], knee, 1.35, 1.05), 0.3));
        o.push(add(k.cone(knee, ankle, 0.8, 0.58), 0.08));
        let f = Local::new(k.at(V3(ankle)), k.r * rot(tilt, 0.0, 8.0 * s), 1.0);
        o.push(add(f.cone([0.0, 0.35, -0.2], [0.0, -1.3, -0.3], 0.6, 0.62), 0.15));
        let (toes, r) = cfg.choose((4, 0.3), (2, 0.5));
        for i in 0..toes {
            let a = (i as f64 / (toes - 1) as f64 - 0.5) * 2.0;
            o.push(add(f.sphere([0.66 * a, -1.95 + 0.2 * a * a, -0.35], r), 0.04));
        }
        let fur = cfg.r_feature(0.3);
        o.push(add(f.cone([0.0, -0.3, 0.3], [0.0, -1.15, 0.4], 0.4, fur), 0.06));
    }
    if !cfg.fdm {
        // belt line, buttons
        o.push(sub(k.tube(&[[-2.0, 0.5, 5.3], [-1.3, -0.65, 5.2], [0.0, -1.0, 5.15], [1.3, -0.65, 5.2], [2.0, 0.5, 5.3]], &[0.15; 5]), 0.04));
        o.extend([6.0, 6.9].map(|z| add(k.sphere([0.0, 0.8 - 1.75 * (1.0 - ((z - 6.0) / 2.2f64).powi(2)).sqrt(), z], 0.3), 0.02)));
    }
    // the shirt, pulled out of the breeches to the dog's teeth
    let teeth = k.local(dog_place().at(V3(DOG_BITE))).0;
    for from in [[1.3, -0.1, 5.7], [1.4, 0.9, 5.2], [1.2, 1.7, 5.9]] {
        o.push(add(k.cone(from, teeth, 0.62, 0.45), 0.15));
    }

    // hands on the oar, the left one higher; the palms face each other and the fingers lie over the top
    let [b, _, h] = oar_line();
    let up = (h - b).unit();
    let rh = cfg.r_haft(0.6) - 0.08;
    for (s, t) in [(1.0, 0.91), (-1.0, 0.71)] {
        let c = b.lerp(h, t);
        o.extend(grip(cfg, c, up * s, k.dir(s, 0.0, 0.0), rh, 0.9, s));
        let shoulder = k.p(2.0 * s, 0.8, 8.5);
        let (elbow, wrist) = two_bone(shoulder, c + k.r * v(0.95 * s, 0.3, -0.75), 3.2, 3.1, k.dir(s, 0.25, 0.0));
        o.push(add(Sphere(shoulder, 1.05), 0.3));
        o.push(add(Cone(shoulder, elbow, 1.0, 0.85), 0.2));
        // the sleeve has slipped down to the elbow
        o.push(add(Cone(elbow.lerp(wrist, 0.05), elbow.lerp(wrist, 0.22), 1.0, 0.95), 0.08));
        o.push(add(Cone(elbow, wrist, 0.72, 0.52), 0.1));
        o.push(add(Cone(wrist, c + k.r * v(0.9 * s, 0.05, -0.2), 0.52, 0.5), 0.15));
    }

    // head turned to the viewer, screaming
    let h = Local::new(k.p(0.0, 1.3, 10.4), k.r * rot(4.0, 0.0, 38.0), 1.0);
    o.extend([
        add(h.ell([0.0, 0.4, 0.1], [1.8, 1.5, 1.7]), 0.1),
        add(h.ell([0.0, 0.0, 0.0], [1.5, 1.6, 1.65]), 0.03),
        add(h.ell([0.0, -0.95, -1.15], [0.9, 0.7, 0.75]), 0.2),
        add(h.sphere([0.0, -1.72, -0.05], 0.4), 0.08),
        sub(h.ell([0.0, -1.7, -1.05], [0.5, 0.65, 0.52]), 0.05),
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.85 * s, -0.95, -0.4], 0.58), 0.12));
        o.push(add(h.sphere([0.58 * s, -1.28, 0.4], cfg.pick(0.4, 0.46)), 0.02));
        // pointed ear
        o.push(add(h.cone([1.45 * s, 0.1, -0.1], [2.2 * s, 0.45, 0.6], 0.5, cfg.r_feature(0.3)), 0.06));
        // brows, high at the nose
        let brow = cfg.r_feature(0.26);
        o.push(add(h.tube(&[[0.2 * s, -1.42, 1.1], [0.65 * s, -1.3, 1.02], [1.1 * s, -1.02, 0.72]], &[brow; 3]), 0.04));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.6 * s, -1.68, 0.38], 0.14), 0.02));
        }
    }
    // curls
    for (x, y, z) in [
        (0.0, -0.9, 1.5),
        (-0.8, -0.75, 1.35),
        (0.8, -0.75, 1.35),
        (-1.4, -0.35, 0.8),
        (1.4, -0.35, 0.8),
        (-0.45, 0.1, 1.75),
        (0.5, 0.2, 1.75),
        (-1.2, 0.6, 1.25),
        (1.2, 0.6, 1.25),
        (0.0, 1.1, 1.4),
        (-1.4, 1.1, 0.2),
        (1.4, 1.1, 0.2),
        (-0.7, 1.75, 0.5),
        (0.7, 1.75, 0.5),
        (0.0, 1.8, -0.5),
        (-1.1, 1.4, -0.8),
        (1.1, 1.4, -0.8),
    ] {
        o.push(add(h.sphere([x, y, z], 0.5), cfg.pick(0.05, 0.15)));
    }
    o
}

/// The dog sits back on its haunches with stiff forelegs and pulls down.
fn dog(cfg: &Cfg) -> Vec<Op> {
    let k = dog_place();
    let shank = cfg.r_haft(0.48);
    let mut o = vec![
        add(k.ell([0.0, 1.5, 1.4], [1.35, 1.5, 1.4]), 0.0),
        add(k.cone([0.0, 1.0, 1.9], [0.0, -0.5, 3.0], 1.25, 1.15), 0.4),
        add(k.cone([0.0, -0.6, 3.3], [0.0, -1.3, 4.5], 0.95, 0.75), 0.3),
        add(k.tube(&[[0.0, 2.5, 1.5], [0.8, 3.0, 2.0], DOG_TAIL], &[0.55, 0.5, shank]), 0.15),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.65 * s, -0.6, 2.7], [0.75 * s, -1.9, 0.4], 0.62, shank), 0.15));
        o.push(add(k.ell([0.75 * s, -2.15, 0.3], [0.5, 0.65, 0.38]), 0.1));
        o.push(add(k.ell([1.1 * s, 1.1, 1.2], [0.65, 1.15, 1.0]), 0.2)); // thigh
        o.push(add(k.ell([1.25 * s, -0.1, 0.32], [0.48, 0.9, 0.4]), 0.12));
    }
    let h = Local::new(k.p(0.0, -1.6, 4.9), k.r * rot(-8.0, 0.0, 0.0), 1.0);
    o.extend([
        add(h.ell([0.0, 0.0, 0.1], [0.95, 1.0, 0.9]), 0.15),
        add(h.cone([0.0, -0.6, 0.0], [0.0, -1.7, 0.0], 0.62, 0.5), 0.12),
        add(h.sphere([0.0, -2.05, 0.32], cfg.pick(0.3, 0.38)), 0.04),
    ]);
    for s in [-1.0, 1.0] {
        // ears laid back, eyes squeezed shut
        o.push(add(h.cone([0.65 * s, 0.2, 0.65], [1.05 * s, 1.35, 0.55], 0.45, cfg.r_feature(0.32)), 0.08));
        if !cfg.fdm {
            o.push(sub(h.cone([0.35 * s, -0.98, 0.5], [0.78 * s, -0.55, 0.42], 0.13, 0.13), 0.02));
        }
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

    /// Raftman, dog and duck are one body that stands on the deck and holds the oar; his feet are in the air. The turtle holds
    /// the blade. Turtle, hat and frog are in the water within the tile, and nobody touches the cabin or the barrel.
    #[test]
    fn the_oar_is_a_seesaw() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let [b, c, h] = oar_line();
            let handle = rod(b, h, cfg.r_haft(0.6), 24);
            let deck = bx(-12.0, 17.0, -17.1, 17.1, 3.5, DECK);

            let crew = sculpted(cfg, &tug_of_war(cfg));
            assert!(whole(&crew), "crew, fdm {fdm}");
            assert!((&crew ^ &handle).volume() > 0.2, "hands, fdm {fdm}");
            assert!((&crew ^ &deck).volume() > 0.05, "deck, fdm {fdm}");
            let e = bounds(&crew);
            assert!(e[0] > -12.8 && e[3] < -3.2 && e[2] > DECK - 0.6, "{e:?}, fdm {fdm}");
            assert!((&crew ^ &barrel(cfg, -6.0, -13.5, DECK - 0.1, 2.3, 5.6)).is_empty(), "barrel, fdm {fdm}");
            let man = sculpted(cfg, &raftman(cfg));
            assert!(whole(&man) && bounds(&man)[2] > DECK + 0.8, "feet {:?}, fdm {fdm}", bounds(&man));
            // the head keeps clear of the oar, only the hands touch it
            let touch = bounds(&(&man ^ &handle));
            assert!(touch[2] > 18.0, "oar {touch:?}, fdm {fdm}");

            let beast = turtle(cfg);
            assert!(whole(&beast), "turtle, fdm {fdm}");
            assert!((&beast ^ &rod(c, b, 1.0, 24)).volume() > 0.05, "bite, fdm {fdm}");
            let boat = &hat(cfg) + &sculpted(cfg, &frog(cfg, &hat_seat()));
            assert!(whole(&boat), "hat and frog, fdm {fdm}");
            for m in [&beast, &boat] {
                let e = bounds(m);
                assert!(e[0] > 0.05 - G && e[1] > -G && e[4] < G, "over the edge: {e:?}, fdm {fdm}");
                assert!(e[2] > 0.8 && e[2] < WATER, "water: {e:?}, fdm {fdm}");
            }
        }
    }
}
