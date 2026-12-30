//! Salt works, 2x2. Six shallow clay-walled salt pans on a shingle plot, two holding brine, two
//! a crystal crust and two raked into conical salt heaps, with a salt rake left across one of
//! them. A wooden brine cistern on a stone footing feeds a trough to the pans. Behind them stands
//! the boiling shed: whitewashed rubble walls, a door to the pans and a side window; inside, a
//! stone firebox with its flue up the west wall carries a wide iron boiling pan crusted with salt,
//! with filled sacks and a shovel. Sacks of salt are stacked by the shed. Two pieces: works and a
//! removable 45-degree slate gable roof whose stone chimney rises over the flue.
//!
//! Detail pass (#2521): nobody works, because the salter is having a bath. He sits in the front left brine pan with a sack
//! behind his back, his feet on the rim and his hat over his face. His loaded donkey has walked out along the walls between
//! the pans and licks away a salt heap, and a snail on the edge of the crust has just noticed where it is.
use crate::geom::{M3, UP, V3, basis, rot, v};
use crate::kits::coast::{SH, rubble_walls, sack, shingle_plate};
use crate::kits::place::{Local, two_bone};
use crate::kits::village::{FLOOR, G, Opening, T, bx, cone, cyl, cyl_x, diff, hull, rod, solid, sphere, union};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};

const SW_CX: f64 = -9.0;
const SW_CY: f64 = 11.6;
/// Heights of the brine in a pan and of the top of its walls.
const BRINE: f64 = SH + 0.9;
const RIM: f64 = SH + 1.6;

/// Shallow clay-walled salt pan on the ground (top at SH): 1.4 mm walls 1.6 mm high. state is
/// 'brine' (a level brine surface), 'crust' (a crystal crust with crystals standing proud) or
/// 'heaps' (crust raked into conical salt heaps). Also returns the middle of each heap.
fn salt_pan(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, rng: &mut Rng, state: &'static str) -> (Manifold, Vec<[f64; 2]>) {
    let (wt, wh) = (1.4, 1.6);
    let outer = bx(x0, x1, y0, y1, SH - 0.1, SH + wh);
    let inner = bx(x0 + wt, x1 - wt, y0 + wt, y1 - wt, SH + 0.2, SH + wh + 1.0);
    let mut parts = vec![&outer - &inner];
    if state == "brine" {
        parts.push(bx(x0 + wt - 0.05, x1 - wt + 0.05, y0 + wt - 0.05, y1 - wt + 0.05, SH + 0.1, SH + 0.9));
    } else {
        parts.push(bx(x0 + wt - 0.05, x1 - wt + 0.05, y0 + wt - 0.05, y1 - wt + 0.05, SH + 0.1, SH + 0.5));
        if !cfg.fdm {
            for _ in 0..((x1 - x0) * (y1 - y0) / 6.0) as i64 {
                let r = rng.uniform(0.35, 0.5);
                parts.push(bx(-r, r, -r, r, -r, r).rotate(0.0, 0.0, rng.uniform(0.0, 90.0)).translate(
                    rng.uniform(x0 + wt + 0.6, x1 - wt - 0.6),
                    rng.uniform(y0 + wt + 0.6, y1 - wt - 0.6),
                    SH + 0.55,
                ));
            }
        }
    }
    let mut heaps = Vec::new();
    if state == "heaps" {
        for k in 0..2 {
            let cx = x0 + (x1 - x0) * (0.3 + 0.4 * k as f64) + rng.uniform(-0.6, 0.6);
            let cy = (y0 + y1) / 2.0 + rng.uniform(-0.8, 0.8);
            parts.push(cone(cx, cy, SH + 0.4, 2.3, 0.35, 2.2, cfg.seg(24)));
            heaps.push([cx, cy]);
        }
    }
    (union(&parts), heaps)
}

/// Wooden salt rake: a haft from a to b ending in a flat head board across it at b.
fn rake(cfg: &Cfg, a: V3, b: V3, head: f64) -> Manifold {
    let along = (b - a).with_z(0.0).unit();
    let across = v(-along[1], along[0], 0.0) * (head / 2.0);
    let hb = cfg.pick(0.8, 1.0);
    let end = |p: V3| bx(p[0] - hb / 2.0, p[0] + hb / 2.0, p[1] - hb / 2.0, p[1] + hb / 2.0, p[2] - 0.8, p[2] + 0.8);
    union(&[rod(a, b, cfg.r_haft(0.5), cfg.seg(12)), hull(&[end(b - across), end(b + across)])])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(262);
    let hy = G - 0.2;
    let hx = G - 0.2;
    let (w, d, hw) = (28.0, 21.0, 36.0);
    let (cx, cy) = (SW_CX, SW_CY);
    let faces = [
        ("front", vec![Opening { kind: "door", u: 5.0, z0: FLOOR, w: 11.0, h: 31.0, ..Opening::default() }]),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 15.0, w: 6.0, h: 8.0, shutters: false, ..Opening::default() }]),
    ];
    let body = rubble_walls(cfg, w, d, hw, &faces, &mut rng, T, FLOOR);
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let f = FLOOR;
    let mut inside = Vec::new();
    // firebox along the west wall with its flue up the wall, and the boiling pan on it
    let fx1 = -ix + 11.0;
    let fire = bx(-ix - 0.1, fx1, -5.5, 5.5, f - 0.1, f + 6.0);
    let mouth = union(&[
        bx(fx1 - 4.0, fx1 + 0.1, -2.0, 2.0, f - 0.2, f + 2.6),
        cyl_x(0.0, f + 2.6, 2.0, fx1 - 4.0, fx1 + 0.1, cfg.seg(24)),
    ]);
    let joints = [f + 2.0, f + 4.0]
        .into_iter()
        .map(|z| {
            &bx(-ix - 1.0, fx1 + 1.0, -6.0, 6.0, z - 0.17, z + 0.17) - &bx(-ix + 0.3, fx1 - 0.3, -5.2, 5.2, z - 1.0, z + 1.0)
        })
        .collect::<Vec<_>>();
    inside.push(diff(&fire, &[vec![mouth], joints].concat()));
    // flue stack
    inside.push(bx(-ix - 0.1, -ix + 4.6, -2.8, 2.8, f + 5.9, hw - 4.0));
    if !cfg.fdm {
        inside.extend(
            (0..4)
                .into_iter()
                .map(|_| {
                    sphere(1.0, cfg.seg(12)).scale(0.8, 0.6, 0.5).translate(
                        fx1 - 1.8 + rng.uniform(-1.0, 1.0),
                        rng.uniform(-1.2, 1.2),
                        f + 0.2,
                    )
                })
                .collect::<Vec<_>>(),
        );
    }
    let pan = &bx(-ix + 4.6, fx1 + 0.4, -5.8, 5.8, f + 6.0, f + 7.6) - &bx(-ix + 5.4, fx1 - 0.4, -5.0, 5.0, f + 6.6, f + 9.0);
    let mut crust = vec![bx(-ix + 5.35, fx1 - 0.35, -5.05, 5.05, f + 6.5, f + 7.0)];
    for _ in 0..cfg.choose(7, 3) {
        crust.push(cone(
            rng.uniform(-ix + 7.0, fx1 - 2.0),
            rng.uniform(-3.5, 3.5),
            f + 6.9,
            rng.uniform(0.9, 1.4),
            0.3,
            0.8,
            cfg.seg(16),
        ));
    }
    inside.extend([pan]);
    inside.extend(crust.iter().cloned());
    // filled sacks and a shovel in the east half
    inside.extend([
        sack(cfg, ix - 3.5, -iy + 3.0, f, 90.0, 5.2, 3.4, 2.6),
        sack(cfg, ix - 7.2, -iy + 3.0, f, 95.0, 5.2, 3.4, 2.6),
        sack(cfg, ix - 5.3, -iy + 3.1, f + 2.4, 88.0, 5.2, 3.4, 2.6),
        sack(cfg, ix - 3.6, iy - 3.0, f, -80.0, 5.2, 3.4, 2.6),
    ]);
    let rh = cfg.r_haft(0.5);
    inside.push(rod(v(ix - 0.3 - rh, iy - 8.5, f + 20.0), v(ix - 2.5, iy - 7.0, f + 3.0), rh, cfg.seg(12)));
    inside.push(hull(&[
        bx(ix - 4.3, ix - 1.5, iy - 8.0, iy - 6.0, f - 0.05, f + 0.75),
        bx(ix - 3.0, ix - 2.2, iy - 7.3, iy - 6.7, f + 3.0, f + 3.4),
    ]));
    let shed = union(&[vec![body], inside].concat()).translate(cx, cy, 0.0);
    // salt pans in front of the shed: 3 x 2
    let mut pans = Vec::new();
    let states = ["brine", "crust", "heaps", "heaps", "brine", "crust"];
    for (j, [y0, y1]) in [[-24.4, -14.6], [-13.6, -3.8]].into_iter().enumerate() {
        for (i, [x0, x1]) in [[-24.4, -9.1], [-8.1, 7.2], [8.2, 23.4]].into_iter().enumerate() {
            let (pan, heaps) = salt_pan(cfg, x0, x1, y0, y1, &mut rng, states[3 * j + i]);
            if (j, i) == (0, 2) {
                // the donkey is at the nearer heap of this pan
                let (hollow, donkey) = donkey(cfg, heaps[0]);
                pans.extend([diff(&pan, &[hollow]), donkey]);
            } else {
                pans.push(pan);
            }
        }
    }
    pans.push(rake(cfg, v(-5.9, -22.5, SH + 1.6), v(3.0, -18.5, SH + 1.5), 4.0));
    // rest block under the haft end
    pans.push(bx(-6.6, -5.2, -23.2, -21.8, SH - 0.1, SH + 1.65));
    pans.extend([bather(cfg), snail(cfg)]);
    // brine cistern on a stone footing and its trough down to the pans
    let (tx, ty) = (16.5, 15.0);
    let mut cis = vec![
        cyl(tx, ty, SH - 0.1, 5.4, 2.4, cfg.seg(40)),
        &cyl(tx, ty, SH + 2.2, 4.6, 7.6, cfg.seg(40)) - &cyl(tx, ty, SH + 3.4, 3.7, 9.0, cfg.seg(40)),
        cyl(tx, ty, SH + 3.3, 3.75, 6.0, cfg.seg(40)),
    ];
    for zh in [SH + 3.6, SH + 7.6] {
        cis.push(cyl(tx, ty, zh, 4.95, cfg.fdm_min(0.8, 1.0), cfg.seg(40)));
    }
    let tro =
        &bx(tx - 1.6, tx + 1.6, -2.6, ty - 4.4, SH - 0.1, SH + 2.6) - &bx(tx - 0.9, tx + 0.9, -3.0, ty - 4.0, SH + 1.6, SH + 4.0);
    // spout block at the cistern
    let tro = &tro + &bx(tx - 1.6, tx + 1.6, ty - 4.8, ty - 3.4, SH + 2.0, SH + 4.2);
    cis.push(tro);
    // sacks of salt stacked between the shed and the cistern
    let stack = vec![
        sack(cfg, 9.5, 21.0, SH, 0.0, 5.2, 3.4, 2.6),
        sack(cfg, 9.5, 17.4, SH, 5.0, 5.2, 3.4, 2.6),
        sack(cfg, 9.6, 19.2, SH + 2.4, -3.0, 5.2, 3.4, 2.6),
        sack(cfg, 22.5, 5.0, SH, 70.0, 5.2, 3.4, 2.6),
    ];
    let keep = union(&[
        bx(cx - w / 2.0 - 1.0, cx + w / 2.0 + 1.0, cy - d / 2.0 - 1.0, cy + d / 2.0 + 1.0, -1.0, 80.0),
        bx(-25.0, 25.0, -25.0, -3.0, -1.0, 20.0),
        bx(tx - 6.0, tx + 6.0, -3.5, ty + 6.0, -1.0, 30.0),
        bx(6.0, 13.0, 14.5, 24.0, -1.0, 30.0),
        bx(19.5, 25.5, 2.0, 8.0, -1.0, 30.0),
    ]);
    let ground = shingle_plate(cfg, hx, hy, &mut rng, &keep, Some(18));
    let works = union(&[vec![ground, shed], pans, cis, stack].concat());
    let (roof, _) = gable_roof(
        cfg,
        w,
        d,
        hw,
        &mut Rng::new(262 + 1),
        45.0,
        "slate",
        2.6,
        1.4,
        T,
        "stone",
        None,
        Some([-ix + 2.6, 0.0, 4.6]),
        3.0,
        None,
    );
    Ok(Built { pieces: vec![("works", works), ("roof", roof.translate(cx, cy, 0.0))], info: Vec::new() })
}

// ---------------------------------------------------------------- nobody works
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The salter in the front left brine pan, facing +X: leaning on a sack, both arms along the rim, one foot on the wall of
/// this pan and one on the wall of the next. His boots stand on the shingle by the shed.
fn bather(cfg: &Cfg) -> Manifold {
    // x along the pan from the seat, z from the brine
    let k = Local::new(v(-16.6, -19.5, BRINE), M3::ID, 1.0);
    // the trunk leans back: x out of the chest, z up the spine
    let t = Local::new(k.p(0.0, 0.0, 0.9), rot(0.0, -31.0, 0.0), 1.0);
    let mut o = vec![
        add(t.ell([0.0, 0.0, 0.0], [1.9, 2.4, 1.9]), 0.0),
        add(t.cone([0.0, 0.0, 0.3], [0.0, 0.0, 5.0], 1.9, 2.0), 0.4),
        add(t.ell([0.0, 0.0, 6.2], [1.75, 2.9, 2.2]), 0.5),
        add(t.ell([0.9, 0.0, 3.0], [1.6, 1.9, 1.8]), 0.4),
        add(t.cone([0.0, 0.0, 7.6], [0.1, 0.0, 9.8], 1.1, 1.0), 0.4),
    ];
    let finger = cfg.r_feature(0.36);
    for s in [-1.0, 1.0] {
        o.push(add(t.ell([1.25, 1.2 * s, 6.7], [0.75, 1.15, 0.85]), 0.2));
        o.push(add(t.sphere([0.0, 2.8 * s, 7.2], 1.2), 0.4));
        // arm, the hand flat on the rim
        let (elbow, wrist, palm) = (k.p(-2.6, 4.5 * s, 3.2), k.p(0.4, 4.3 * s, 1.5), k.p(1.3, 4.2 * s, 1.05));
        o.push(add(Cone(t.p(0.0, 2.9 * s, 7.1), elbow, 1.0, 0.75), 0.25));
        o.push(add(Cone(elbow, wrist, 0.75, 0.6), 0.12));
        o.push(add(Cone(wrist, palm, 0.6, 0.7), 0.15));
        for dy in cfg.choose(vec![-0.75, -0.25, 0.25, 0.75], vec![-0.7, 0.0, 0.7]) {
            // over the edge at the outside and the inside, straight on in the middle
            let tip = palm + v(1.7 - 0.5 * f64::abs(dy), 1.15 * dy, -0.15);
            o.push(add(Cone(palm + v(0.3, 0.7 * dy, 0.0), tip, finger, finger), 0.06));
        }
        // leg: the near one reaches the wall of the next pan
        let heel = if s < 0.0 { k.p(9.1, -1.7, 1.25) } else { k.p(6.7, 1.7, 1.25) };
        let ankle = heel + v(-0.2, 0.0, 0.5);
        let hip = k.p(0.4, 1.2 * s, 0.9);
        let (knee, _) = two_bone(hip, ankle, 6.8, 6.3, UP + v(0.0, 0.15 * s, 0.0));
        let hem = hip.lerp(knee, 0.72);
        o.push(add(Cone(hip, knee, 1.55, 1.05), 0.3));
        // breeches, rolled up above the knee
        o.push(add(Cone(hip, hem, 1.75, 1.4), 0.1));
        o.push(add(Ring(hem, (knee - hip).unit(), 1.25, cfg.pick(0.4, 0.5)), 0.05));
        // calf and shin
        o.push(add(Cone(knee, ankle, 1.0, 0.65), 0.15));
        o.push(add(Sphere(knee.lerp(ankle, 0.35) - v(0.35, 0.0, 0.2), 1.0), 0.3));
        // foot, sole toward +X and toes up
        let f = Local::new(heel, rot(0.0, 14.0, 6.0 * s), 1.0);
        o.push(add(f.sphere([0.0, 0.0, 0.0], 0.8), 0.15));
        o.push(add(f.cone([0.0, 0.0, 0.1], [0.1, 0.0, 2.8], 0.72, 0.85), 0.15));
        o.push(add(f.ell([0.1, 0.0, 2.9], [0.5, 1.15, 0.75]), 0.15));
        let big = -s;
        for (y, z, r) in cfg.choose(
            vec![(0.85, 4.0, 0.5), (0.2, 4.0, 0.36), (-0.3, 3.85, 0.34), (-0.75, 3.65, 0.32), (-1.12, 3.4, 0.3)],
            vec![(0.75, 4.0, 0.6), (-0.2, 3.9, 0.5), (-1.0, 3.6, 0.5)],
        ) {
            o.push(add(f.cone([0.1, 0.8 * y * big, 3.1], [0.0, y * big, z], r, r), 0.05));
        }
    }
    if !cfg.fdm {
        o.push(sub(t.sphere([2.5, 0.0, 2.9], 0.24), 0.04)); // navel
    }
    // the head has sunk back; x out of the face
    let h = Local::new(t.p(0.2, 0.0, 11.2), rot(0.0, -45.0, 0.0), 1.0);
    o.extend([
        add(h.ell([0.0, 0.0, 0.0], [1.95, 1.7, 2.1]), 0.2),
        add(h.ell([0.7, 0.0, -1.2], [1.3, 1.25, 1.1]), 0.25),
        add(h.ell([-0.5, 0.0, 0.6], [1.75, 1.85, 1.9]), 0.05),
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([0.1, 1.75 * s, -0.2], [0.45, 0.4, 0.7]), 0.08));
    }
    // beard, all that shows below the hat
    for (y, l) in [(-0.8, 3.4), (0.0, 4.0), (0.8, 3.4)] {
        o.push(add(h.cone([1.1, 0.8 * y, -1.7], [1.7, y, -l], 0.75, finger), 0.12));
    }
    // straw hat on the face
    let half = cfg.pick(0.4, 0.6);
    let brim = 1.75;
    o.push(add(h.disc([brim - half, 0.0, 0.3], [brim + half, 0.0, 0.3], 3.2, 3.2, 0.15), 0.05));
    o.push(add(h.disc([brim, 0.0, 0.3], [brim + 2.1, 0.0, 0.3], 1.9, 1.55, 0.3), 0.1));
    let axis = h.dir(1.0, 0.0, 0.0);
    o.push(add(Ring(h.p(brim + half + 0.4, 0.0, 0.3), axis, 1.75, cfg.pick(0.32, 0.5)), 0.03));
    if !cfg.fdm {
        // plaits of straw
        for r in [2.45, 2.85] {
            o.push(sub(Ring(h.p(brim + half, 0.0, 0.3), axis, r, 0.13), 0.02));
        }
        o.push(sub(Ring(h.p(brim + 2.1, 0.0, 0.3), axis, 0.8, 0.13), 0.02));
    }
    let pillow = sack(cfg, -21.6, -19.5, SH + 0.7, 90.0, 7.0, 3.6, 5.0);
    let boots = [(-19.0, -8.0), (-15.9, 12.0)].map(|(x, turn)| sculpted(cfg, &boot(cfg, v(x, -0.7, SH), turn)));
    union(&[vec![sculpted(cfg, &o), pillow], boots.to_vec()].concat())
}

/// An empty boot on the ground, its toes toward -Y before the turn; the leg has sagged a little.
fn boot(cfg: &Cfg, at: V3, turn: f64) -> Vec<Op> {
    let k = Local::new(at, rot(0.0, 0.0, turn), 1.0);
    vec![
        add(k.disc([0.0, 0.0, 0.2], [0.3, 0.2, 4.6], 1.1, 1.35, 0.12), 0.0),
        add(k.ell([0.0, -1.4, 0.8], [1.05, 1.6, 0.9]), 0.3),
        add(k.cuboid([0.0, -1.0, 0.05], [1.1, 2.1, 0.4], 0.2), 0.05),
        // the opening
        sub(k.disc([0.2, 0.15, 2.4], [0.35, 0.25, 6.0], 0.6, cfg.pick(0.85, 0.7), 0.1), 0.05),
    ]
}

/// The donkey on the two walls between the rows of pans, facing +X, two sacks of salt on its back and its head down at the
/// `heap`. Returns the hollow it has licked into the heap, and the donkey.
fn donkey(cfg: &Cfg, heap: [f64; 2]) -> (Manifold, Manifold) {
    // the middles of the walls are 1.2 mm to each side
    let k = Local::new(v(-1.0, -14.1, RIM), M3::ID, 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 12.2], [6.2, 2.9, 3.1]), 0.0),
        add(k.ell([4.5, 0.0, 12.1], [2.6, 2.5, 3.0]), 0.5),
        add(k.ell([-4.8, 0.0, 12.7], [2.8, 2.7, 2.9]), 0.5),
        // tail
        add(k.vine(&[[-7.2, 0.0, 14.0], [-8.5, 0.0, 12.0], [-8.6, 0.2, 8.6]], &[0.75, 0.5, 0.5]), 0.2),
        add(k.ell([-8.6, 0.25, 7.6], [0.75, 0.75, 1.7]), 0.15),
    ];
    for s in [-1.0, 1.0] {
        let fore = [[4.8, 1.6 * s, 11.0], [5.2, 1.4 * s, 5.8], [5.2, 1.2 * s, 1.7]];
        let hind = [[-4.9, 1.5 * s, 11.6], [-4.1, 1.6 * s, 8.4], [-6.3, 1.35 * s, 5.4], [-5.6, 1.2 * s, 1.7]];
        o.push(add(k.cone(fore[0], fore[1], 1.6, 0.9), 0.4));
        o.push(add(k.cone(fore[1], fore[2], 0.9, 0.65), 0.12));
        o.push(add(k.cone(hind[0], hind[1], 2.0, 1.45), 0.4));
        o.push(add(k.cone(hind[1], hind[2], 1.4, 0.85), 0.2));
        o.push(add(k.cone(hind[2], hind[3], 0.85, 0.65), 0.12));
        for [x, y, _] in [fore[2], hind[3]] {
            o.push(add(k.disc([x + 0.15, y, -0.2], [x, y, 1.4], 0.98, 0.75, 0.1), 0.05));
        }
    }
    // neck, to the near side and down
    let poll = k.p(10.6, -2.2, 10.0);
    let q = k.local(poll);
    o.push(add(k.vine(&[[4.6, 0.0, 12.9], [7.7, -0.7, 12.9], [q[0], q[1], q[2]]], &[2.4, 1.85, 1.4]), 0.5));
    // mane, along the top of it
    o.push(add(k.vine(&[[4.6, 0.0, 15.2], [7.9, -0.75, 14.7], [11.3, -2.5, 11.4]], &[0.4, 0.75, 0.6]), 0.1));

    // the salt: `to` points from the middle of the heap to the donkey
    let to = v(-0.7, 0.71, 0.0);
    let top = v(heap[0], heap[1], SH);
    let hollow = sphere(1.4, cfg.seg(40)).translate(top[0] + 1.7 * to[0], top[1] + 1.7 * to[1], SH + 2.6);
    let lips = top + to * 1.7 + v(0.0, 0.0, 3.2);
    // the head: x to the side, y out of the forehead, z from the poll to the lips
    let h = Local::new(poll, basis(lips - poll, v(1.0, -0.9, 0.2)), 1.0);
    let end = (lips - poll).len();
    o.extend([
        add(h.ell([0.0, 0.0, 0.9], [1.5, 1.6, 2.0]), 0.3),
        add(h.cone([0.0, 0.1, 1.0], [0.0, 0.1, end - 1.5], 1.35, 0.95), 0.3),
        add(h.ell([0.0, -0.8, 2.3], [1.1, 1.2, 1.8]), 0.3),
        add(h.ell([0.0, 0.0, end - 1.2], [1.15, 1.2, 1.25]), 0.2),
        // tuft between the ears
        add(h.cone([0.0, 0.9, -0.7], [0.0, 1.75, 1.2], 0.7, cfg.r_feature(0.4)), 0.1),
        // halter
        add(Ring(h.p(0.0, 0.05, end - 3.4), h.dir(0.0, 0.0, 1.0), 1.12, cfg.pick(0.35, 0.5)), 0.03),
        // tongue, down in the hollow
        add(Cone(h.p(0.0, -0.4, end - 0.9), top + to * 1.3 + v(0.0, 0.0, 1.1), 0.6, 0.55), 0.05),
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([1.2 * s, 0.65, 2.3], cfg.pick(0.45, 0.55)), 0.03));
        // the near ear up, the far ear out to the side
        let tip = if s * h.dir(1.0, 0.0, 0.0)[1] < 0.0 { [1.5 * s, -0.4, -5.0] } else { [4.2 * s, -0.4, -3.4] };
        let root = V3([0.85 * s, -0.1, -0.4]);
        let mid = root.lerp(V3(tip), 0.5);
        o.push(add(h.vine(&[root.0, mid.0, tip], &[0.65, 0.95, cfg.r_feature(0.4)]), 0.1));
        if !cfg.fdm {
            let front = v(0.0, 0.95, 0.0);
            o.push(sub(h.cone((root.lerp(V3(tip), 0.3) + front).0, (root.lerp(V3(tip), 0.75) + front).0, 0.35, 0.25), 0.05));
            o.push(sub(h.sphere([0.55 * s, 1.0, end - 0.9], 0.24), 0.04)); // nostril
        }
    }

    // blanket, two sacks and the ropes that hold them
    o.push(add(k.disc([-2.7, 0.0, 12.2], [2.7, 0.0, 12.2], 3.35, 3.35, 0.15), 0.03));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.0, 4.4 * s, 12.2], [3.1, 1.9, 2.6]), 0.05));
        // tied mouth, to the front
        o.push(add(k.cone([2.6, 4.4 * s, 12.5], [3.7, 4.4 * s, 12.9], 0.7, 0.65), 0.1));
        o.push(add(k.ell([4.1, 4.4 * s, 13.1], [0.6, 0.95, 0.95]), 0.05));
    }
    for x in [-1.3, 1.3] {
        let half = [[x, 5.9, 10.9], [x, 6.05, 12.4], [x, 5.2, 14.4], [x, 2.6, 15.3]];
        let line: Vec<[f64; 3]> =
            half.into_iter().chain([[x, 0.0, 15.6]]).chain(half.into_iter().rev().map(|[x, y, z]| [x, -y, z])).collect();
        o.push(add(k.vine(&line, &[cfg.pick(0.45, 0.55); 9]), 0.03));
    }
    (hollow, sculpted(cfg, &o))
}

/// The snail on the two walls between the crust and the heaps. It has come to the edge of the crust and rears back.
fn snail(cfg: &Cfg) -> Manifold {
    let k = Local::new(v(7.7, -21.8, RIM), rot(0.0, 0.0, 180.0), 1.0);
    let thin = cfg.r_feature(0.36);
    let mut o = vec![
        add(
            k.vine(
                &[[-2.3, 0.0, 0.2], [-0.4, 0.0, 0.5], [1.5, 0.0, 0.55], [2.4, 0.0, 1.5], [1.9, 0.0, 2.9]],
                &[0.4, 0.8, 0.85, 0.75, 0.75],
            ),
            0.0,
        ),
        add(k.ell([-0.6, 0.0, 2.4], [1.85, 1.25, 1.85]), 0.05),
        // open mouth
        sub(k.sphere([2.65, 0.0, 2.7], cfg.pick(0.3, 0.35)), 0.04),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([1.9, 0.35 * s, 3.2], [1.6, 0.85 * s, 4.9], thin, thin), 0.08));
        o.push(add(k.sphere([1.6, 0.85 * s, 5.1], cfg.pick(0.5, 0.6)), 0.03));
        if !cfg.fdm {
            // the coil of the shell
            o.push(sub(Ring(k.p(-0.6, 1.05 * s, 2.4), k.dir(0.0, 1.0, 0.0), 0.95, 0.17), 0.04));
            o.push(sub(k.sphere([-0.6, 1.3 * s, 2.4], 0.25), 0.04));
        }
    }
    sculpted(cfg, &o)
}
