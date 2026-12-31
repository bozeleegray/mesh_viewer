//! Small clapboard grain store raised on four mushroom staddle stones on a packed-earth pad.
//! Two oak bearers rest on the stone caps and carry the floor. A ladder climbs to the single door
//! in the front wall (leaf swung open). Inside: a planked grain bin heaped with grain and a row of
//! tied sacks. Small vents under the eaves. Two pieces: the body (pad, staddles, granary) and the
//! removable 50-degree shingle roof, which carries a ridge finial at each end.
//!
//! Detail pass (#2785): a giant hamster got in for the grain, filled its cheeks and is stuck in the door, an ear of wheat still in
//! its mouth. The farmer pulls at its paw with both hands. With the roof off: its rump fills the front of the store, and the
//! cat, which is there to keep mice out, sleeps on it. Two mice eat what has dropped at the foot of the ladder.
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::folk::{Local, Mouth, face, grip, hoop, mouse, shoe, sleeping_cat, sleeved, two_bone};
use crate::kits::rustic_village::door;
use crate::kits::village::{FLOOR, Opening, T, arange, bevel_plate, bx, cone, cyl, cyl_y, diff, rod, solid, sphere, union};
use crate::kits::village_walls::{floorboards, gable_roof, planks, walls};
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Op, Tube, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Top of the earth pad.
const PAD: f64 = 1.6;
/// Middle of the door sill at the face of the front wall, seen from above.
const DOOR: [f64; 2] = [-8.0, -12.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 149;
    let mut rng = Rng::new(seed as u64);
    let (w, d) = (38.0, 31.0);
    // body pushed back so the ladder fits in front of it
    let yc = 3.5;
    let hw = 35.0;
    let pad_h = PAD;
    // earth pad half-size
    let p = 24.0;
    // packed-earth pad: bevelled plate with pebbles and a worn path to the ladder foot
    let pad = bevel_plate(-p, p, -p, p, pad_h, 0.6);
    let mut peb = Vec::new();
    for _ in 0..26 {
        let (px, py) = (rng.uniform(-p + 2.5, p - 2.5), rng.uniform(-p + 2.5, p - 2.5));
        let r = rng.uniform(0.7, 1.3);
        peb.push(
            sphere(1.0, cfg.seg(16))
                .scale(r * rng.uniform(1.0, 1.6), r, r * 0.55)
                .rotate(0.0, 0.0, rng.uniform(0.0, 180.0))
                .translate(px, py, pad_h - 0.15),
        );
    }
    // shallow ruts of a worn path (resin only: too fine for FDM)
    let mut path = Vec::new();
    if !cfg.fdm {
        for x in [-11.0, -5.0] {
            path.push(bx(x - 0.4, x + 0.4, -p + 1.0, yc - d / 2.0, pad_h - 0.3, pad_h + 1.0));
        }
    }
    let pad = diff(&union(&[vec![pad.clone()], peb].concat()), &path);
    // staddle stones and the two bearers on their caps
    let (sx, sy) = (w / 2.0 - 4.5, d / 2.0 - 3.5);
    // the bearers lie on the lowest cap; the others reach up to 0.4 mm into them
    let (mut stones, mut z_cap) = (Vec::new(), f64::INFINITY);
    for x in [-sx, sx] {
        for y in [-sy, sy] {
            let (st, top) = staddle(cfg, x, y + yc, pad_h, &mut rng);
            z_cap = z_cap.min(top);
            stones.push(st);
        }
    }
    let bh = 2.6;
    // underside of the granary floor slab
    let zf = z_cap + bh;
    let mut bearers = Vec::new();
    for y in [-sy, sy] {
        let mut b = bx(-w / 2.0 - 1.6, w / 2.0 + 1.6, y + yc - 1.7, y + yc + 1.7, z_cap - 0.1, zf + 0.1);
        // adze marks along the bearer faces
        if !cfg.fdm {
            b = diff(
                &b,
                &arange(-w / 2.0, w / 2.0, 4.3)
                    .into_iter()
                    .map(|x| bx(x, x + 0.4, y + yc - 2.5, y + yc + 2.5, z_cap + 0.8, zf - 0.8))
                    .collect::<Vec<_>>(),
            );
        }
        bearers.push(b);
    }
    // joist ends showing under the floor between the bearers, front and back
    let joists = [-w / 4.0, 0.0, w / 4.0]
        .into_iter()
        .map(|x| bx(x - 1.0, x + 1.0, -d / 2.0 + yc - 0.5, d / 2.0 + yc + 0.5, zf - 1.8, zf + 0.1))
        .collect::<Vec<_>>();
    // granary body: clapboard walls, door on the front, eave vents on every face
    let (du, dw) = (-8.0, 13.0);
    let vent = |u: f64| Opening { kind: "window", u, z0: 26.0, w: 6.0, h: 4.5, shutters: false, ..Default::default() };
    let faces = vec![
        ("front", vec![door(du, dw, 30.0, Some("right")), vent(11.0)]),
        ("back", vec![vent(-9.0), vent(9.0)]),
        ("left", vec![vent(0.0)]),
        ("right", vec![vent(0.0)]),
    ];
    let body = walls(cfg, w, d, hw, &faces, "plank", &mut rng, 0.0, 0.0, 2.4, 2.0);
    let body = &body - &floorboards(w, d, FLOOR, 2.4, 3.0);
    // grain bin in the back-left corner: plank partitions and a heap of grain
    let (xi, yi) = (-w / 2.0 + T, d / 2.0 - T);
    // bin's open corner
    let (bx_, by) = (-3.0, d / 2.0 - T - 12.0);
    let pt = cfg.fdm_min(1.0, 1.2);
    let hb = 11.0;
    // corner post
    let bin = vec![
        planks(xi - 0.1, bx_, FLOOR - 0.1, FLOOR + hb, -pt / 2.0, pt / 2.0, false, 2.6, 0.3).translate(0.0, by, 0.0),
        planks(by, yi + 0.1, FLOOR - 0.1, FLOOR + hb, -pt / 2.0, pt / 2.0, false, 2.6, 0.3)
            .rotate(0.0, 0.0, 90.0)
            .translate(bx_, 0.0, 0.0),
        bx(bx_ - 1.0, bx_ + 1.0, by - 1.0, by + 1.0, FLOOR - 0.1, FLOOR + hb + 1.5),
    ];
    let heap_c = [(xi + bx_) / 2.0, (by + yi) / 2.0];
    let heap = sphere(1.0, cfg.seg(48)).scale((bx_ - xi) / 2.0 + 0.4, (yi - by) / 2.0 + 0.4, hb - 1.5).translate(
        heap_c[0],
        heap_c[1],
        FLOOR + 2.0,
    );
    let mut heap = &heap ^ &bx(xi - 0.05, bx_ - 0.05, by + 0.05, yi + 0.05, FLOOR - 0.1, FLOOR + 30.0);
    // grain texture: tiny dimples on the heap
    if !cfg.fdm {
        let mut dims = Vec::new();
        for _ in 0..40 {
            let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 0.8));
            let (ex, ey) = ((bx_ - xi) / 2.0 * r * a.cos(), (yi - by) / 2.0 * r * a.sin());
            let ez = FLOOR + 2.0 + (hb - 1.5) * (1.0 - r * r).max(0.0).sqrt();
            dims.push(sphere(0.35, 12).translate(heap_c[0] + ex, heap_c[1] + ey, ez));
        }
        heap = diff(&heap, &dims);
    }
    // a scoop stuck in the heap
    let scoop = rod(
        v(heap_c[0] + 2.0, heap_c[1] - 2.0, FLOOR + hb - 2.0),
        v(heap_c[0] + 5.5, heap_c[1] - 5.5, FLOOR + hb + 4.0),
        cfg.r_haft(0.55),
        cfg.seg(24),
    );
    // sacks along the right wall and one by the door
    let mut rng_s = Rng::new((seed + 3) as u64);
    let mut sacks = [[w / 2.0 - T - 3.4, 8.0], [w / 2.0 - T - 3.4, 2.4], [w / 2.0 - T - 3.4, -3.2], [w / 2.0 - T - 8.8, 5.0]]
        .into_iter()
        .map(|[x, y]| grain_sack(cfg, x, y, FLOOR, &mut rng_s, 0.0))
        .collect::<Vec<_>>();
    sacks.push(grain_sack(cfg, w / 2.0 - T - 3.6, 5.2, FLOOR + 6.2, &mut rng_s, 8.0));
    let body = union(&[vec![body.clone(), heap, scoop], bin, sacks].concat()).translate(0.0, yc, zf);
    // ladder from the pad up to the door threshold
    let y_wall = yc - d / 2.0;
    let z_top = zf + FLOOR - 0.4;
    let yb0 = y_wall - 8.5;
    let rr = cfg.r_haft(0.65);
    let mut lad = Vec::new();
    for x in [du - 4.5, du + 4.5] {
        lad.push(rod(v(x, yb0, pad_h - 0.3), v(x, y_wall + 0.6, z_top), rr, cfg.seg(24)));
    }
    let nr = 5;
    for k in 1..nr + 1 {
        let f = k as f64 / (nr + 1) as f64;
        lad.push(rod(
            v(du - 4.5, yb0 + f * (y_wall - yb0), pad_h + f * (z_top - pad_h)),
            v(du + 4.5, yb0 + f * (y_wall - yb0), pad_h + f * (z_top - pad_h)),
            cfg.r_haft(0.5),
            cfg.seg(24),
        ));
    }
    // a sickle hung on a peg beside the door
    let (hx, hz) = (du - dw / 2.0 - 5.0, zf + 22.0);
    let peg = cyl_y(hx, hz, 0.6, y_wall - 2.2, y_wall + 0.3, 16);
    let blade = diff(
        &cyl_y(hx + 2.4, hz - 3.0, 3.0, y_wall - 1.5, y_wall - 0.5, cfg.seg(40)),
        &[
            cyl_y(hx + 3.2, hz - 3.6, 2.4, y_wall - 2.0, y_wall, cfg.seg(40)),
            bx(hx - 1.0, hx + 6.0, y_wall - 2.0, y_wall, hz - 7.0, hz - 3.0),
        ],
    );
    let handle = bx(hx - 0.7, hx + 0.7, y_wall - 1.6, y_wall - 0.2, hz - 7.5, hz - 0.5);
    let sickle = union(&[peg, blade, handle]);
    let walls_piece = union(&[vec![pad, body, sickle], stones, bearers, joists, lad, stuck(cfg, zf + FLOOR)].concat());
    // roof: shingles, plank gables, a carved finial at each gable apex
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, info) = gable_roof(cfg, w, d, hw, &mut rng_r, 50.0, "shingle", 2.6, 2.0, 2.4, "plank", None, None, 3.0, None);
    let mut fin = Vec::new();
    for s in [-1.0, 1.0] {
        let x = s * (w / 2.0 + 0.4);
        let z = info.ridge_top - 0.5;
        fin.push(&cyl(x, 0.0, z, 0.9, 4.0, 16) + &sphere(1.3, 16).translate(x, 0.0, z + 4.4));
    }
    let roof = union(&[vec![roof.clone()], fin].concat()).translate(0.0, yc, zf);
    Ok(Built { pieces: vec![("walls", walls_piece), ("roof", roof)], info: Vec::new() })
}

/// Mushroom staddle stone: a tapered stone post with a round cap. The cap's underside flares at
/// 45 degrees (it prints without supports) and its rim overhangs the post so rats cannot climb past.
fn staddle(cfg: &Cfg, x: f64, y: f64, z0: f64, rng: &mut Rng) -> (Manifold, f64) {
    let hp = 7.4 + rng.uniform(-0.2, 0.2);
    let post = cone(x, y, z0 - 0.2, 2.7, 1.8, hp + 0.3, cfg.seg(20));
    let flare = cone(x, y, z0 + hp - 0.1, 1.8, 4.3, 2.5, cfg.seg(40));
    let cap = cyl(x, y, z0 + hp + 2.4, 4.3, 1.4, cfg.seg(40));
    let dome = cone(x, y, z0 + hp + 3.8, 4.3, 3.8, 0.5, cfg.seg(40));
    // chisel marks: shallow flats round the post
    let marks = if !cfg.fdm {
        rng.uniforms(0.0, 360.0, 3)
            .into_iter()
            .map(|a| bx(-0.3, 0.3, -3.0, 3.0, 0.6, hp - 0.6).translate(2.35, 0.0, 0.0).rotate(0.0, 0.0, a).translate(x, y, z0))
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    (diff(&union(&[post, flare, cap, dome]), &marks), z0 + hp + 4.3)
}

/// Tied grain sack: a squat body, a gathered neck with a cord and a tuft above it.
fn grain_sack(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, lean: f64) -> Manifold {
    let (sx, sy, sz) = (rng.uniform(2.6, 3.0), rng.uniform(2.2, 2.5), rng.uniform(3.4, 3.8));
    let body = sphere(1.0, cfg.seg(32)).scale(sx, sy, sz).translate(0.0, 0.0, sz - 0.6);
    let body = &body ^ &bx(-10.0, 10.0, -10.0, 10.0, 0.0, 20.0);
    let zt = 2.0 * sz - 1.2;
    let neck = cone(0.0, 0.0, zt - 0.5, 1.5, 1.0, 1.6, cfg.seg(24));
    let cord = cyl(0.0, 0.0, zt + 0.7, 1.25, cfg.fdm_min(0.6, 1.0), cfg.seg(24));
    let tuft = cone(0.0, 0.0, zt + 1.0, 1.0, 1.5, 1.0, cfg.seg(24));
    union(&[body, neck, cord, tuft]).rotate(lean, 0.0, rng.uniform(0.0, 360.0)).translate(x, y, z - 0.25)
}

// ---------------------------------------------------------------- stuck in the door

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.11), 0.6))
}

/// Everything about the hamster, for a door sill at height `sill`.
fn stuck(cfg: &Cfg, sill: f64) -> Vec<Manifold> {
    vec![
        sculpted(cfg, &hamster(cfg, sill)),
        sculpted(cfg, &farmer(cfg, sill)),
        sculpted(cfg, &sleeping_cat(cfg, &cat_place(sill))),
        spill(cfg),
        sculpted(cfg, &mouse(cfg, &diner(-12.6, 90.0), &[[0.0, 0.7, 0.1], [0.5, 1.4, 0.0], [1.3, 1.6, 0.0]])),
        sculpted(cfg, &mouse(cfg, &diner(-3.4, -75.0), &[[0.0, 0.7, 0.1], [-0.4, 1.5, 0.0], [-1.2, 1.7, 0.0]])),
    ]
}

/// The hamster's frame: the origin on the sill in the plane of the wall's face; it looks out along -Y.
fn hamster_place(sill: f64) -> Local {
    Local::new(v(DOOR[0], DOOR[1], sill), M3::ID, 1.0)
}

/// The cat's frame, sunk a little into the hamster's back.
fn cat_place(sill: f64) -> Local {
    Local::new(hamster_place(sill).p(0.3, 8.0, 14.6), M3::ID, 1.0)
}

/// Frame of a mouse beside the spilled grain; at turn 0 it looks to -Y.
fn diner(x: f64, turn: f64) -> Local {
    Local::new(v(x, -22.2, PAD + 0.25), rot(0.0, 0.0, turn), 1.3)
}

/// The paw the farmer pulls at: its end and the direction from the shoulder to it.
fn paw(sill: f64) -> (V3, V3, V3) {
    let k = hamster_place(sill);
    let (shoulder, end) = (k.p(4.5, -2.5, 2.4), k.p(14.6, -6.6, 3.6));
    (shoulder, end, (end - shoulder).unit())
}

/// Where the farmer's hands close round the foreleg: the near one, then the far one.
fn holds(sill: f64) -> [V3; 2] {
    let (_, end, d) = paw(sill);
    [end - d * 2.0, end - d * 4.4]
}

/// Point on an ellipsoid: `a` degrees from the front (-Y) toward +X, `e` degrees up.
fn on_egg(c: [f64; 3], r: [f64; 3], a: f64, e: f64) -> [f64; 3] {
    let ((sa, ca), (se, ce)) = (a.to_radians().sin_cos(), e.to_radians().sin_cos());
    [c[0] + r[0] * ce * sa, c[1] - r[1] * ce * ca, c[2] + r[2] * se]
}

/// Hamster 27 mm long: head and cheeks outside, waist in the doorway (13 mm wide), rump inside.
fn hamster(cfg: &Cfg, sill: f64) -> Vec<Op> {
    const RUMP: [[f64; 3]; 2] = [[0.0, 7.2, 7.4], [7.7, 7.5, 7.9]];
    const POUCH: [f64; 3] = [4.6, 4.6, 4.9];
    let k = hamster_place(sill);
    let toe = cfg.pick(0.34, 0.5);
    let mut o = vec![
        add(k.ell(RUMP[0], RUMP[1]), 0.0),
        add(k.ell([0.0, 1.2, 6.6], [6.9, 5.0, 7.1]), 0.8), // squeezed by the jambs
        add(k.ell([0.0, -4.6, 8.6], [5.2, 5.0, 4.9]), 0.8), // head
        add(k.sphere([0.0, 14.7, 7.3], 0.8), 0.3),          // tail
    ];
    for s in [-1.0, 1.0] {
        // cheek pouch, full to bursting
        let c = [5.6 * s, -4.2, 6.3];
        o.push(add(k.ell(c, POUCH), 0.4));
        // haunch and hind foot
        o.push(add(k.ell([4.4 * s, 9.0, 4.2], [3.0, 4.0, 4.0]), 0.5));
        o.push(add(k.ell([4.5 * s, 12.5, 0.6], [1.4, 2.3, 0.8]), 0.2));
        // ear, turned out
        let r = rot(8.0, 0.0, 22.0 * s);
        o.push(add(k.ell_r([3.5 * s, -3.2, 13.0], [1.7, cfg.pick(0.65, 0.75), 1.7], r), 0.2));
        o.push(sub(k.ell_r([3.6 * s, -3.85, 13.3], [1.05, 0.45, 1.05], r), 0.1));
        // muzzle
        o.push(add(k.ell([0.9 * s, -9.4, 7.3], [1.3, 1.2, 1.1]), 0.15));
        // eyes popping out
        o.push(add(k.sphere([2.9 * s, -8.0, 10.4], 1.05), 0.06));
        if !cfg.fdm {
            o.push(sub(k.sphere([2.9 * s + 0.35, -8.95, 10.9], 0.24), 0.02)); // glint
            // the coat: short strokes back over cheeks and rump
            for (e, a0) in [(-20.0, 20.0), (2.0, 32.0), (24.0, 22.0), (46.0, 40.0)] {
                for a in linspace(a0, a0 + 66.0, 4) {
                    let line = [0.0, 8.0, 16.0].map(|d| on_egg(c, POUCH, s * (a + d), e + 0.25 * d));
                    o.push(sub(k.tube(&line, &[0.08, 0.17, 0.08]), 0.06));
                }
            }
            for (e, a0) in [(8.0, 124.0), (24.0, 116.0), (40.0, 124.0)] {
                for a in linspace(a0, a0 + 44.0, 4) {
                    let line = [0.0, 7.0, 14.0].map(|d| on_egg(RUMP[0], RUMP[1], s * a, e - d));
                    o.push(sub(k.tube(&line, &[0.08, 0.17, 0.08]), 0.06));
                }
            }
        }
        // tuft between the ears
        o.push(add(k.cone([0.55 * s, -4.3, 13.0], [1.0 * s, -4.9, 14.5], 0.6, cfg.pick(0.3, 0.5)), 0.2));
    }
    o.extend([
        add(k.ell([0.0, -8.8, 5.9], [1.2, 1.0, 0.9]), 0.15), // chin
        add(k.cuboid([0.0, -9.9, 6.0], [0.7, 0.32, 0.75], 0.12), 0.04),
        add(k.sphere([0.0, -10.35, 8.2], 0.6), 0.08), // nose
    ]);
    if !cfg.fdm {
        o.push(sub(k.cone([0.0, -10.3, 5.1], [0.0, -10.3, 6.5], 0.12, 0.12), 0.02)); // gap between the teeth
    }

    // ear of wheat in the corner of its mouth
    let stalk = [[0.6, -9.2, 6.4], [3.0, -10.8, 6.7], [5.0, -11.1, 7.6]];
    o.push(add(k.tube(&stalk, &[cfg.pick(0.4, 0.55)]), 0.05));
    let tilt = rot(0.0, 52.0, 0.0);
    if cfg.fdm {
        o.push(add(k.ell_r([6.3, -11.1, 8.6], [0.9, 0.8, 2.1], tilt), 0.1));
    } else {
        o.push(add(k.cone(stalk[2], [8.0, -11.1, 9.9], 0.45, 0.32), 0.05));
        for i in 0..4 {
            let t = 0.75 * i as f64;
            for s in [-1.0, 1.0] {
                // side by side across the axis (0.79, 0, 0.61)
                let q = [5.3 + 0.79 * t - 0.31 * s, -11.1, 7.85 + 0.61 * t + 0.4 * s];
                o.push(add(k.ell_r(q, [0.42, 0.45, 0.72], rot(0.0, 52.0 - 22.0 * s, 0.0)), 0.04));
            }
        }
    }

    // the foreleg that is being pulled, its toes spread
    let (shoulder, end, d) = paw(sill);
    let [near, far] = holds(sill);
    o.push(add(Tube::new(&[shoulder, far, near, end], &[1.8, 1.1, 1.0, 1.2], false), 0.25));
    let across = d.cross(V3([0.0, 0.0, 1.0])).unit();
    for a in cfg.choose(vec![-36.0, -12.0, 12.0, 36.0], vec![-32.0, 0.0, 32.0]) {
        let (s, c) = f64::to_radians(a).sin_cos();
        let to = d * c + across * s;
        o.push(add(Cone(end + to * 0.7, end + to * 2.0, 0.45, toe), 0.12));
    }
    // the other one hangs limp under its chin
    o.push(add(k.tube(&[[-4.2, -2.5, 2.6], [-3.6, -6.2, 1.7], [-3.0, -8.2, 0.3]], &[1.6, 1.15, 0.95]), 0.25));
    for x in cfg.choose(vec![-0.75, -0.25, 0.25, 0.75], vec![-0.8, 0.0, 0.8]) {
        o.push(add(k.cone([-3.0 + 0.8 * x, -8.4, 0.0], [-3.0 + 1.2 * x, -8.9, -1.3], 0.42, toe), 0.12));
    }
    o
}

/// The farmer, 27 mm high without his hat, leans back with his heels in the ground. In his frame he faces -Y, the hamster.
fn farmer(cfg: &Cfg, sill: f64) -> Vec<Op> {
    let k = Local::new(v(7.9, -18.8, PAD), rot(0.0, 0.0, -90.0), 1.0);
    let mut o = vec![
        // smock
        add(k.cone([0.0, 2.2, 11.2], [0.0, 4.0, 18.0], 2.6, 2.6), 0.0),
        add(k.cone([0.0, 1.9, 9.4], [0.0, 2.2, 11.4], 2.9, 2.55), 0.2),
        add(k.ell([0.0, 4.1, 18.2], [3.5, 2.4, 2.8]), 0.5),
        add(k.ell([0.0, 1.8, 14.0], [2.6, 2.4, 2.4]), 0.5),
        add(hoop(k.p(0.0, 2.15, 11.2), k.dir(0.0, 0.15, 1.0), 2.62, cfg.pick(0.4, 0.55)), 0.05),
        add(k.cuboid([0.0, -0.75, 10.8], [0.65, 0.4, 0.6], 0.12), 0.04), // buckle
        add(k.cone([0.0, 4.3, 19.8], [0.0, 4.5, 22.4], 1.3, 1.25), 0.2),
        add(hoop(k.p(0.0, 4.3, 20.9), k.dir(0.0, 0.1, 1.0), 1.35, 0.55), 0.1), // neckerchief
    ];
    // legs: one far forward, the other bent
    for (s, y) in [(1.0, -3.0), (-1.0, 0.4)] {
        let (hip, ankle) = (k.p(1.5 * s, 2.0, 11.2), k.p(1.9 * s, y, 0.95));
        let (knee, ankle) = two_bone(hip, ankle, 6.0, 5.8, k.dir(0.15 * s, -1.0, 0.0));
        o.push(add(Cone(hip, knee, 1.6, 1.3), 0.2));
        o.push(add(Cone(knee, ankle, 1.3, 1.05), 0.15));
        o.push(add(hoop(ankle.lerp(knee, 0.22), knee - ankle, 1.05, cfg.pick(0.35, 0.5)), 0.1)); // turned-up trousers
        o.extend(shoe(ankle, k.dir(0.25 * s, -1.0, 0.0), 0.95));
    }
    // both hands round the foreleg
    let (_, _, axis) = paw(sill);
    let [near, far] = holds(sill);
    // the far elbow stays close to his side, clear of the open door leaf
    for (s, c, spread) in [(1.0, near, 0.7), (-1.0, far, 0.1)] {
        let out = k.dir(s, 0.2, 0.0);
        o.extend(grip(cfg, c, axis, out, 0.9, 0.9, -1.0));
        let (sh, wrist) = (k.p(3.0 * s, 3.9, 19.8), c + out * 1.3 + k.dir(0.0, 1.0, 0.0) * 0.8);
        let (elbow, wrist) = two_bone(sh, wrist, 4.9, 4.7, k.dir(spread * s, 0.2, -1.0));
        o.extend(sleeved(cfg, sh, elbow, wrist, 0.85));
        o.push(add(Cone(wrist, c + out * 1.2, 0.6, 0.65), 0.15));
    }

    // head: teeth clenched, brows drawn together
    let h = Local::new(k.p(0.0, 4.4, 24.3), k.r * rot(-8.0, 0.0, 0.0), 1.0);
    o.extend(face(cfg, &h, Mouth::Grit, (0.0, 0.08), (0.6, 0.45), 0.0));
    o.push(add(h.ell([0.0, 0.75, 0.2], [2.05, 1.85, 2.05]), 0.1)); // hair
    for s in [-1.0, 1.0] {
        o.push(add(h.tube(&[[0.3 * s, -2.15, 0.52], [0.8 * s, -2.12, 0.72], [1.3 * s, -1.75, 0.82]], &[cfg.pick(0.3, 0.45)]), 0.08));
    }
    // straw hat on the back of his head
    let t = Local::new(h.p(0.0, 0.4, 1.4), h.r * rot(-12.0, 0.0, 0.0), 1.0);
    o.push(add(t.ell([0.0, 0.0, 0.0], [3.9, 3.9, cfg.pick(0.45, 0.6)]), 0.08));
    o.push(add(t.cone([0.0, 0.0, 0.2], [0.0, 0.0, 1.2], 2.0, 1.75), 0.15));
    o.push(add(hoop(t.p(0.0, 0.0, 0.75), t.dir(0.0, 0.0, 1.0), 1.95, cfg.pick(0.32, 0.5)), 0.04));
    if !cfg.fdm {
        for a in linspace(0.0, 337.5, 16) {
            let (s, c) = f64::to_radians(a).sin_cos();
            o.push(sub(t.cone([2.5 * s, 2.5 * c, 0.42], [3.7 * s, 3.7 * c, 0.2], 0.12, 0.12), 0.03)); // straw
        }
    }
    o
}

/// Grain dropped at the foot of the ladder.
fn spill(cfg: &Cfg) -> Manifold {
    let heap = sphere(1.0, cfg.seg(32)).scale(3.1, 1.5, 1.5).translate(DOOR[0], -21.9, PAD);
    let r = cfg.pick(0.42, 0.6);
    // grains on the heap and around it
    let mut grains = Vec::new();
    for (x, y) in [(-2.0f64, -0.5f64), (-1.2, 0.5), (-0.5, -0.7), (0.3, 0.2), (1.0, -0.6), (1.8, 0.4), (2.4, -0.3), (-3.9, 0.7), (3.7, 0.8), (0.6, 2.2), (-1.4, 2.5)] {
        let z = 1.5 * (1.0 - (x / 3.1).powi(2) - (y / 1.5).powi(2)).max(0.0).sqrt();
        grains.push(sphere(r, 12).scale(1.5, 1.0, 0.9).rotate(0.0, 0.0, 47.0 * x).translate(DOOR[0] + x, -21.9 + y, PAD + z + 0.1));
    }
    union(&[vec![heap], grains].concat())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::{G, bounds};

    const SILL: f64 = 17.9;

    fn whole(m: &Manifold) -> bool {
        m.decompose().iter().filter(|b| b.volume() > 0.01).count() == 1
    }

    /// The bearers lie on the caps of the staddle stones, clear of the ground: the port had left the store at height 0.
    #[test]
    fn a_staddle_stone_carries_the_store() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let (stone, top) = staddle(cfg, 0.0, 0.0, PAD, &mut Rng::new(149));
            assert!((bounds(&stone)[5] - top).abs() < 1e-6 && (top - 13.3).abs() < 0.21, "top {top}, fdm {fdm}");
        }
    }

    /// The farmer has the hamster by the paw and stands on the pad; the hamster is wider than the door on both sides of it,
    /// and clear of the bin and of the side wall inside; the cat lies on its back.
    #[test]
    fn the_hamster_is_stuck() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let (beast, man) = (sculpted(cfg, &hamster(cfg, SILL)), sculpted(cfg, &farmer(cfg, SILL)));
            let cat = sculpted(cfg, &sleeping_cat(cfg, &cat_place(SILL)));
            for (name, m) in [("hamster", &beast), ("farmer", &man), ("cat", &cat), ("both", &(&beast + &man)), ("bed", &(&beast + &cat))] {
                assert!(whole(m), "{name}, fdm {fdm}");
            }
            // only the hands touch the hamster
            let e = bounds(&(&beast ^ &man));
            assert!(e[0] > 0.5 && e[2] > SILL + 0.5, "hands {e:?}, fdm {fdm}");

            let e = bounds(&man);
            assert!(e[1] > 0.05 - G && e[4] < DOOR[1] - 1.5 && e[2] < PAD && e[2] > 0.5, "farmer {e:?}, fdm {fdm}");
            let e = bounds(&beast);
            assert!(e[1] > 0.05 - G && e[4] < 4.0, "hamster {e:?}, fdm {fdm}");
            let inside = bounds(&(&beast ^ &bx(-40.0, 40.0, DOOR[1] + T + 0.1, 40.0, 0.0, 60.0)));
            assert!(inside[0] > -16.4 && inside[2] > SILL - FLOOR, "inside {inside:?}, fdm {fdm}");
            let outside = bounds(&(&beast ^ &bx(-40.0, 40.0, -40.0, DOOR[1] - 0.5, 0.0, 60.0)));
            for e in [inside, outside] {
                assert!(e[0] < DOOR[0] - 6.9 && e[3] > DOOR[0] + 6.9, "slips out: {e:?}, fdm {fdm}");
            }

            let pad = bevel_plate(-24.0, 24.0, -24.0, 24.0, PAD, 0.6);
            for m in &stuck(cfg, SILL)[3..] {
                let e = bounds(m);
                assert!(e[1] > -24.0 && e[2] > 0.0 && whole(&(m + &pad)), "on the ground: {e:?}, fdm {fdm}");
            }
        }
    }
}
