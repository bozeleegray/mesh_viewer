//! Crystal Garden (#119), 2x2. One piece of solid scenery; the main crystal is about 58 mm tall.
//! A goblin has licked one of the crystals and its tongue is stuck: hands and one foot against the stone, it pulls, and a friend
//! pulls at its waist. Two myconid sprouts watch from the bench.
use crate::geom::{rot, v, M3, V3};
use crate::kits::goblin::{self, Mood};
use crate::kits::limbs::FlatCone;
use crate::kits::place::{two_bone, Local};
use crate::kits::underdark::{
    ball, cave_plate, crescent, crystal, crystals, filled, fungi, lathe, puffball, spire, toadstool, trumpet, turn, Area, PH,
};
use crate::kits::village::{bx, cyl, cyl_y, diff, hull_points, solid, union};
use crate::kits::village_walls::pointed_shape;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Displace, Ellipsoid, Field, Op, Ring};
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 119;
    let mut rng = Rng::new(seed as u64);
    let n = Noise3::new(2.6, seed as u64);
    let disp = move |V3([gx, gy, gz]): V3| 0.6 * n.at(v(gx, gy, gz));
    let mut ops = vec![
        add(Displace(Ellipsoid(v(0.0, 0.0, 1.0), v(9.4, 9.0, 6.4), M3::ID), disp.clone(), 0.6), 0.8),
        add(Displace(Ellipsoid(v(3.0, 2.0, 5.0), v(5.4, 5.0, 4.4), M3::ID), disp.clone(), 0.6), 1.6),
    ];
    ops.extend(
        [
            [-23.4, 23.2, 24.0, 3.0],
            [-19.0, 23.8, 13.0, 2.0],
            [-23.8, 18.6, 11.0, 1.8],
            [23.6, -23.4, 15.0, 2.4],
            [19.8, -24.0, 7.0, 1.6],
        ]
        .into_iter()
        .enumerate()
        .map(|(i, [x, y, h, r])| {
            add(spire(x, y, &[[0.0, r * 1.5], [h * 0.3, r], [h, 0.7]], seed + i as i64, 6.0, 0.5, [0.0, 0.0]), 1.0)
        }),
    );
    let (r0, r1) = (11.0, 19.6);
    // level ground under the back foot of the goblin that pulls
    let plate = cave_plate(cfg, 2.0, 2.0, seed, &[Area::Disc([22.0, -8.2, 2.4])], &[], &[], ops, 0.7, 0.2);
    let lim = bx(-25.2, 25.2, -25.2, 25.2, 0.0, 200.0);
    let zf = PH + 1.5;
    let ring = &cyl(0.0, 0.0, 0.5, r1, zf - 0.5, cfg.seg(128)) - &cyl(0.0, 0.0, 0.0, r0, 9.0, 96);
    let curb = &lathe(
        cfg,
        &[[r1 - 0.6, 0.5], [r1 + 0.9, 0.5], [r1 + 0.9, zf + 0.3], [r1 + 0.4, zf + 0.8], [r1 - 0.6, zf + 0.8]],
        0.0,
        0.0,
        0.0,
        cfg.seg(128),
    ) + &lathe(
        cfg,
        &[[r0 - 1.2, 0.5], [r0 + 0.5, 0.5], [r0 + 0.5, zf + 0.8], [r0 - 0.7, zf + 0.8], [r0 - 1.2, zf + 0.3]],
        0.0,
        0.0,
        0.0,
        96,
    );
    let g = cfg.pick(0.5, 0.7);
    let n_ = 12;
    let joints = (0..n_)
        .map(|k| {
            turn(&bx(-g / 2.0, g / 2.0, -r1 - 2.0, -r0 + 1.0, zf - 0.6, zf + 3.0), 0.0, 0.0, 360.0 * (k as f64 + 0.5) / n_ as f64)
        })
        .collect::<Vec<_>>();
    let m = diff(&union(&[plate, ring, curb]), &joints);
    let mut carve = Vec::new();
    let rm = (r0 + r1) / 2.0 + 0.1;
    let t = cfg.pick(0.55, 0.75);
    // one sign per flagstone, cut 0.5 mm deep
    for k in 0..n_ {
        let a = (360 * k) as f64 / n_ as f64;
        let q;
        if k % 4 == 0 {
            q = crescent(cfg, 2.5, -0.5, 1.0, 90.0);
        } else if k % 4 == 1 {
            // eight-legged star
            q = union(
                &[
                    [0.0, 45.0, 90.0, 135.0]
                        .into_iter()
                        .map(|d| bx(-t / 2.0, t / 2.0, -0.5, 1.0, -2.7, 2.7).rotate(0.0, d, 0.0))
                        .collect::<Vec<_>>(),
                    vec![cyl_y(0.0, 0.0, 1.2, -0.5, 1.0, 16)],
                ]
                .concat(),
            );
        } else if k % 4 == 2 {
            // nested lozenge
            let lz = |p: f64| {
                hull_points(
                    &[-0.5, 1.0]
                        .into_iter()
                        .flat_map(|y| {
                            [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]]
                                .into_iter()
                                .map(move |[u, w]| v(p * u, y, p * 1.4 * w))
                        })
                        .collect::<Vec<_>>(),
                )
            };
            q = &(&lz(2.0 + t) - &lz(2.0 - 0.1).scale(1.0, 3.0, 1.0)) + &lz(0.8);
        } else {
            // ripple rings
            q = union(
                &[
                    [2.6]
                        .into_iter()
                        .map(|p| &cyl_y(0.0, 0.0, p, -0.5, 1.0, 32) - &cyl_y(0.0, 0.0, p - t, -3.0, 3.0, 32))
                        .collect::<Vec<_>>(),
                    vec![cyl_y(0.0, 0.0, 0.9, -0.5, 1.0, 16)],
                ]
                .concat(),
            );
        }
        carve.push(turn(&q.rotate(90.0, 0.0, 0.0).translate(0.0, -rm, zf), 0.0, 0.0, a));
    }
    let m = diff(&m, &carve);
    let mut x = Vec::new();
    // the giant crystal and its court
    x.extend([
        crystal(cfg, 0.6, 0.6, 3.0, 5.6, 55.0, 3.0, 200.0, 0.0),
        crystal(cfg, -3.6, 1.6, 2.6, 3.3, 36.0, 14.0, 285.0, 0.0),
        crystal(cfg, LICKED[0], LICKED[1], 2.6, 3.4, 32.0, 17.0, LICKED[2], 0.0),
        crystal(cfg, 1.4, 5.0, 3.0, 2.9, 29.0, 16.0, 170.0, 0.0),
        crystal(cfg, -1.6, -4.6, 2.2, 2.6, 24.0, 19.0, -25.0, 0.0),
        crystal(cfg, 5.0, 3.6, 3.0, 2.2, 21.0, 25.0, 120.0, 0.0),
        crystal(cfg, -5.2, -2.4, 2.0, 2.0, 16.0, 27.0, -70.0, 0.0),
        crystal(cfg, 3.0, -5.6, 1.6, 1.7, 12.0, 27.0, 25.0, 0.0),
        crystal(cfg, -4.4, 5.4, 2.0, 1.8, 14.0, 27.0, 222.0, 0.0),
        crystal(cfg, -6.6, 1.6, 1.6, 1.4, 9.0, 32.0, 280.0, 0.0),
    ]);
    let d = 23.0 / 2.0_f64.sqrt();
    x.extend([bench(cfg, -d - 0.2, -d - 0.2, PH - 0.1, 135.0, 14.0), bench(cfg, d + 0.2, d + 0.2, PH - 0.1, -45.0, 14.0)]);
    x.extend([
        crystals(cfg, -15.6, 21.8, PH - 0.1, 5, 12.0, &mut rng, 1.4, 2.4, 26.0),
        crystals(cfg, -22.2, 9.0, PH - 0.1, 5, 9.0, &mut rng, 1.2, 2.0, 26.0),
        crystals(cfg, 22.4, 6.6, PH - 0.1, 6, 13.0, &mut rng, 1.5, 2.4, 26.0),
        crystals(cfg, 11.4, -22.4, PH - 0.1, 5, 8.0, &mut rng, 1.2, 2.0, 26.0),
        crystals(cfg, 3.0, 23.0, PH - 0.1, 4, 7.0, &mut rng, 1.1, 1.8, 26.0),
    ]);
    x.extend([
        toadstool(cfg, 17.8, -18.4, PH - 0.1, 11.0, 4.6, Some(1.5), Some(&mut rng), 40),
        toadstool(cfg, 21.8, -17.6, PH - 0.1, 5.0, 2.4, None, None, 32),
        puffball(cfg, 14.6, -20.8, PH - 0.2, 1.7),
        toadstool(cfg, -18.6, 17.4, PH - 0.1, 13.0, 5.0, Some(1.6), Some(&mut rng), 40),
        toadstool(cfg, -22.0, 14.0, PH - 0.1, 5.4, 2.6, None, None, 32),
        puffball(cfg, -14.4, 17.0, PH - 0.2, 1.6),
        trumpet(cfg, -1.6, 23.0, PH - 0.1, 5.0, 2.0),
        trumpet(cfg, 0.6, -23.2, PH - 0.1, 4.6, 1.9),
        fungi(cfg, -3.6, -23.0, PH - 0.1, &mut rng, 3, 0.9, 2.8),
        fungi(cfg, 23.0, 2.0, PH - 0.1, &mut rng, 3, 0.9, 2.6),
        puffball(cfg, -23.0, 0.6, PH - 0.2, 1.5),
        toadstool(cfg, -23.0, -2.8, PH - 0.1, 3.6, 1.8, None, None, 32),
    ]);
    // on the flagstones, y away from the licked crystal, x toward the front of the garden
    let k = Local::new(v(LICKED[0], LICKED[1], zf), rot(0.0, 0.0, LICKED[2] - 180.0), 1.0);
    let seat = Local::new(v(d + 0.2, d + 0.2, PH - 0.1 + 7.4), rot(0.0, 0.0, -45.0), 1.0);
    let scene = [
        stuck(cfg, &k),
        stuck_head(cfg, &k),
        helper(cfg, &k),
        // turned toward the front, one cheek to its friend
        goblin::head(cfg, &Local::new(k.p(0.0, 16.9, 10.2), k.r * rot(0.0, 0.0, 32.0), 0.9), Mood::Wince, [2.4, 1.6, 2.4]),
        loot(cfg, &k),
        sprout(cfg, &Local::new(seat.p(-2.6, 0.0, 0.0), seat.r, 1.0), true),
        sprout(cfg, &Local::new(seat.p(2.5, -0.2, 0.0), seat.r, 0.8), false),
    ];
    x.extend(scene.iter().map(|ops| solid(Field::from_ops(ops, cfg.vox(0.1), 0.5))));
    filled(vec![("garden", &union(&[vec![m], x].concat()) ^ &lim)])
}

/// The crystal with the tongue on it: foot (x, y) and the direction in which it leans, in degrees from the front.
const LICKED: [f64; 3] = [4.6, -1.6, 65.0];

/// A point `out` over the flat face of the licked crystal that leans over the goblin, x across it, at height z.
fn face(x: f64, z: f64, out: f64) -> V3 {
    v(x, 2.87 + 0.33 * z, z) + v(0.0, 0.95, -0.313) * out
}

/// Hips, belly, chest and neck of a goblin, with belt and loincloth. `flap`: how far back the rear flap swings.
fn trunk(cfg: &Cfg, k: &Local, hips: V3, chest: V3, head: V3, flap: f64) -> Vec<Op> {
    let side = v(1.0, 0.0, 0.0);
    let up = (chest - hips).unit();
    let m = M3([side, up, side.cross(up)]);
    let ell = |q: V3, r: [f64; 3]| k.ell_r(q.0, r, m);
    let top = chest + up * 0.9;
    let mut o = vec![
        add(ell(hips, [1.65, 1.35, 1.4]), 0.0),
        add(ell(hips.lerp(chest, 0.5), [1.7, 1.5, 1.5]), 0.5),
        add(ell(chest, [2.05, 1.6, 1.45]), 0.5),
        add(k.cone(top.0, (head - v(0.0, 0.0, 0.9)).0, 1.0, 0.95), 0.3),
    ];
    let t = cfg.pick(0.6, 1.0);
    let wide = k.dir(1.0, 0.0, 0.0);
    let at = |y: f64, z: f64| k.at(hips + v(0.0, y, z));
    o.push(add(FlatCone::new(at(1.1, 0.1), at(1.1 + flap, -2.3), 1.15, 0.9, t, wide), 0.12));
    o.push(add(FlatCone::new(at(-1.1, 0.0), at(-1.6, -2.3), 1.0, 0.8, t, wide), 0.12));
    o.push(add(Ring(k.at(hips.lerp(chest, 0.18)), k.dir(up[0], up[1], up[2]), 1.55, cfg.pick(0.34, 0.5)), 0.05));
    if !cfg.fdm {
        // spine and ribs under the skin of the back
        for i in 0..5 {
            let q = hips.lerp(chest, 0.45 + 0.17 * i as f64) - m.0[2] * 1.45;
            o.push(add(k.sphere(q.0, 0.24), 0.12));
        }
        for s in [-1.0, 1.0] {
            for i in 0..3 {
                let q = chest - up * (0.55 * i as f64);
                let rib = [q - m.0[2] * 1.35 + side * (0.5 * s), q - m.0[2] * 0.85 + side * (1.62 * s) - up * 0.25];
                o.push(sub(k.cone(rib[0].0, rib[1].0, 0.13, 0.1), 0.08));
            }
        }
    }
    o
}

/// Leg from the hip to the ankle, `l` the length of each half; returns the shin, from the ankle to the knee.
fn leg(cfg: &Cfg, k: &Local, o: &mut Vec<Op>, hip: V3, ankle: V3, l: f64, pole: V3) -> V3 {
    let (knee, end) = two_bone(hip, ankle, l, l, pole);
    let calf = knee.lerp(end, 0.4);
    o.push(add(k.cone(hip.0, knee.0, 1.05, 0.68), 0.3));
    o.push(add(k.cone(knee.0, calf.0, 0.66, 0.62), 0.12));
    o.push(add(k.cone(calf.0, end.0, 0.62, cfg.r_haft(0.42)), 0.12));
    knee - end
}

fn arm(cfg: &Cfg, k: &Local, o: &mut Vec<Op>, shoulder: V3, wrist: V3, l: f64, pole: V3) {
    let (elbow, end) = two_bone(shoulder, wrist, l, l, pole);
    o.push(add(k.cone(shoulder.0, elbow.0, 0.85, 0.56), 0.3));
    o.push(add(k.cone(elbow.0, end.0, 0.58, cfg.r_haft(0.42)), 0.12));
}

/// The goblin whose tongue is stuck, without its head: it stands on its right foot and pushes with everything else.
fn stuck(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = trunk(cfg, k, v(0.0, 11.5, 5.4), v(0.0, 10.9, 8.3), v(0.0, 10.7, 11.4), 1.0);
    let ankle = v(-1.0, 12.2, 0.95);
    let shin = leg(cfg, k, &mut o, v(-0.9, 11.6, 5.2), ankle, 3.5, v(-0.2, -1.0, 0.2));
    let (body, det) = goblin::foot_ops(cfg, k.at(ankle), k.dir(0.0, -1.0, 0.0), k.c[2], 1.0, 0.0, 0.85, k.dir(shin[0], shin[1], shin[2]));
    o.extend(body);
    o.extend(det);
    // the left foot flat against the crystal, toes up
    leg(cfg, k, &mut o, v(0.9, 11.3, 5.2), face(0.8, 3.4, 1.05), 3.5, v(0.4, 0.0, 1.0));
    let thin = cfg.pick(0.3, 0.5);
    let on = |x: f64, z: f64| face(x, z, 0.3).0;
    o.push(add(k.cone(face(0.8, 3.4, 1.05).0, on(0.8, 3.1), 0.45, 0.5), 0.15));
    o.push(add(k.cone(on(0.8, 3.1), on(0.8, 4.4), 0.5, 0.6), 0.2));
    for (x, l) in cfg.choose(vec![(-0.5, 1.4), (-0.17, 1.35), (0.17, 1.2), (0.5, 1.0)], vec![(-0.55, 1.4), (0.55, 1.1)]) {
        o.push(add(k.cone(on(0.8 + 0.8 * x, 4.4), on(0.8 + 1.25 * x, 4.4 + l), thin, thin), 0.06));
        if !cfg.fdm {
            o.push(add(k.sphere(on(0.8 + 1.05 * x, 4.4 + 0.5 * l), 0.35), 0.05)); // knuckle
        }
    }
    for (s, z) in [(1.0, 7.3), (-1.0, 6.9)] {
        // arm, then the flat hand with its fingers up the crystal
        let palm = face(1.05 * s, z, 0.3);
        let wrist = face(1.1 * s, z - 0.4, 0.75);
        arm(cfg, k, &mut o, v(1.9 * s, 10.6, 8.7), wrist, 2.75, v(s, 0.0, -0.5));
        o.push(add(k.cone(wrist.0, palm.0, 0.45, 0.45), 0.1));
        o.push(add(k.ell(palm.0, [0.7, 0.42, 0.75]), 0.15));
        for (x, l) in cfg.choose(vec![(-0.5, 1.3), (-0.17, 1.55), (0.17, 1.5), (0.5, 1.2)], vec![(-0.5, 1.4), (0.5, 1.4)]) {
            let at = |t: f64| face(1.05 * s + x * (0.9 + 0.15 * t), z + 0.2 + t * l, 0.2).0;
            o.push(add(k.cone(at(0.0), at(1.0), thin, thin), 0.06));
            if !cfg.fdm {
                o.push(add(k.sphere(at(0.55), 0.35), 0.05)); // knuckle
            }
        }
        // thumb, toward the other hand
        o.push(add(k.cone(face(0.7 * s, z, 0.25).0, face(0.12 * s, z + 0.45, 0.2).0, thin + 0.04, thin), 0.08));
    }
    o
}

/// Its head: eyes wide open, and the tongue stretched to the crystal.
fn stuck_head(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = goblin::head_ears(cfg, &Local::new(k.p(0.0, 10.7, 11.4), k.r, 0.9), Mood::Stare, [[2.7, 0.8, 2.2], [2.9, 0.4, 1.4]]);
    let z = 10.0;
    let end = face(0.0, z, 0.0);
    // the mouth pulled open, above and beside the tongue
    o.push(sub(k.ell([0.0, 8.85, z + 0.12], [0.85, 0.8, 0.5]), 0.08));
    let r = |r: f64| cfg.r_haft(r);
    o.push(add(k.vine(&[[0.0, 10.0, z], [0.0, 8.8, z - 0.02], [0.0, 7.4, z + 0.03], end.0], &[r(0.52), r(0.5), r(0.4), r(0.5)]), 0.05));
    // the tip spread flat on the stone
    o.push(add(k.ell_r(face(0.0, z, 0.08).0, [0.95, 0.32, 0.75], rot(-18.2, 0.0, 0.0)), 0.25));
    if !cfg.fdm {
        o.push(sub(k.cone([0.0, 8.6, z + 0.56], [0.0, 6.9, z + 0.5], 0.12, 0.1), 0.05)); // furrow
    }
    o
}

/// The friend without its head: one foot on the curb, the other behind it on the cave floor, both arms round the waist.
fn helper(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = trunk(cfg, k, v(0.0, 17.6, 4.2), v(0.0, 17.3, 7.1), v(0.0, 16.9, 10.2), 0.5);
    for (s, hip, ankle, ground, pole) in [
        (1.0, v(0.9, 17.4, 4.0), v(1.2, 15.7, 1.75), 0.8, v(0.7, -0.7, 0.7)),
        (-1.0, v(-0.9, 17.7, 4.0), v(-1.4, 19.8, -0.55), PH - k.c[2], v(-0.3, -1.0, 0.2)),
    ] {
        let shin = leg(cfg, k, &mut o, hip, ankle, 3.2, pole);
        let (body, det) =
            goblin::foot_ops(cfg, k.at(ankle), k.dir(0.0, -1.0, 0.0), k.c[2] + ground, -s, 0.0, 0.85, k.dir(shin[0], shin[1], shin[2]));
        o.extend(body);
        o.extend(det);
    }
    let r = cfg.pick(0.3, 0.5);
    for s in [-1.0, 1.0] {
        let z = 6.9;
        let wrist = v(1.65 * s, 12.95, z);
        arm(cfg, k, &mut o, v(1.95 * s, 16.9, 7.6), wrist, 2.4, v(s, 0.0, 0.2));
        o.push(add(k.cone(wrist.0, [1.55 * s, 12.2, z], 0.45, 0.5), 0.1));
        o.push(add(k.ell([1.55 * s, 12.1, z], [0.45, 0.8, 0.8]), 0.15));
        // fingers round the friend's flank
        for dz in cfg.choose(vec![-0.6, -0.2, 0.2, 0.6], vec![-0.6, 0.6]) {
            let path = [[1.6 * s, 11.9, z + 0.8 * dz], [1.8 * s, 11.1, z + dz], [1.5 * s, 10.35, z + dz], [1.0 * s, 9.95, z + dz]];
            o.push(add(k.vine(&path, &[r]), 0.06));
        }
    }
    o
}

/// What they came for: a sack of broken crystals and a pick, on the flagstones.
fn loot(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = vec![
        add(k.ell([3.6, 9.0, 0.7], [1.6, 1.5, 1.4]), 0.0),
        add(k.cone([3.6, 9.0, 1.5], [3.7, 9.0, 2.5], 0.9, 1.15), 0.3),
        sub(k.ell([3.7, 9.0, 2.95], [0.85, 0.85, 0.6]), 0.08),
    ];
    for (x, y, h, dx, dy) in [(3.4, 8.8, 4.1, -0.5, -0.4), (4.0, 9.1, 3.7, 0.7, 0.1), (3.6, 9.4, 3.5, -0.1, 0.7)] {
        o.push(add(k.cone([x, y, 1.8], [x + dx, y + dy, h], 0.5, cfg.tip(0.16)), 0.03));
    }
    o.push(add(Ring(k.p(3.65, 9.0, 1.75), k.dir(0.1, 0.0, 1.0), 0.98, cfg.pick(0.22, 0.4)), 0.04));
    // a shard that fell out
    o.push(add(k.cone([4.9, 7.4, 0.15], [6.0, 6.8, 0.2], 0.45, cfg.tip(0.18)), 0.0));
    // pick
    o.push(add(k.cone([3.0, 12.7, 0.25], [6.4, 11.85, 0.3], cfg.r_haft(0.4), cfg.r_haft(0.4)), 0.0));
    let r = cfg.pick(0.24, 0.5);
    o.push(add(k.vine(&[[5.75, 10.6, 0.15], [6.05, 11.95, 0.4], [5.95, 13.2, 0.15]], &[r, 0.6, r]), 0.08));
    o
}

/// A myconid sprout that sits on the edge of the bench, k on the seat and -y away from the backrest. The `big` one holds its
/// belly with laughter, the other points at the goblins and covers its mouth.
fn sprout(cfg: &Cfg, k: &Local, big: bool) -> Vec<Op> {
    let thin = |r: f64| cfg.r_haft(r * k.s) / k.s;
    let y0 = -0.8;
    // a point on the stalk, `a` degrees to its left of straight ahead
    let on = |a: f64, r: f64, z: f64| {
        let (s, c) = a.to_radians().sin_cos();
        [r * s, y0 - r * c, z]
    };
    let mut o = vec![
        add(k.ell([0.0, y0, 4.8], [2.5, 2.5, 1.9]), 0.0),
        sub(k.cuboid([0.0, y0, 2.8], [3.0, 3.0, 2.0], 0.05), 0.1),
        // the underside widens toward the edge, so the cap needs little support
        add(k.cone([0.0, y0, 3.9], [0.0, y0, 5.0], 1.0, 1.6), 0.3),
        add(k.cone([0.0, y0, 0.9], [0.0, y0, 4.6], 1.5, 1.1), 0.2),
        add(k.ell([0.0, y0, 0.6], [1.65, 1.6, 1.0]), 0.3),
    ];
    // warts on the cap
    for (a, r, z) in [(20.0, 1.35, 6.35), (95.0, 1.7, 6.1), (165.0, 1.2, 6.42), (240.0, 1.75, 6.05), (310.0, 1.5, 6.25)] {
        o.push(add(k.ell(on(a, r, z), [0.42, 0.42, 0.26]), 0.08));
    }
    // the face, turned to the goblins
    let look = 40.0;
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere(on(look + 24.0 * s, 1.08, 3.2), 0.42), 0.05));
        o.push(sub(k.sphere(on(look + 21.0 * s, 1.52, 3.2), cfg.pick(0.2, 0.3)), 0.03));
    }
    if big {
        o.push(sub(k.ell_r(on(look, 1.4, 2.25), [0.62, 0.5, 0.5], rot(0.0, 0.0, look)), 0.06));
    }
    for s in [-1.0, 1.0] {
        // legs over the edge of the seat
        o.push(add(k.vine(&[[0.7 * s, -1.4, 0.35], [0.8 * s, -2.7, 0.4], [0.85 * s, -3.0, -0.4], [0.85 * s, -2.95, -1.6]], &[thin(0.55)]), 0.15));
        o.push(add(k.ell([0.85 * s, -3.4, -1.75], [0.6, 0.85, 0.42]), 0.12));
    }
    let r = [thin(0.42), thin(0.38)];
    if big {
        for s in [-1.0, 1.0] {
            o.push(add(k.vine(&[[1.1 * s, -0.9, 2.1], [2.0 * s, -1.5, 1.5], [0.75 * s, -2.2, 1.0]], &r), 0.12));
            o.push(add(k.ell([0.7 * s, -2.2, 1.0], [0.6, 0.42, 0.45]), 0.1));
        }
    } else {
        o.push(add(k.vine(&[[1.0, -1.0, 1.9], [1.8, -2.0, 1.8], [2.8, -3.3, 2.3]], &r), 0.12));
        o.push(add(k.sphere([2.8, -3.3, 2.3], 0.52), 0.1));
        o.push(add(k.cone([2.8, -3.3, 2.3], [3.35, -4.0, 2.55], thin(0.3), thin(0.3)), 0.06));
        let mouth = on(look - 5.0, 1.4, 2.3);
        o.push(add(k.vine(&[[-1.1, -1.0, 1.9], [-1.0, -2.4, 1.5], mouth], &r), 0.12));
        o.push(add(k.sphere(mouth, 0.55), 0.1));
    }
    o
}

/// High-backed stone bench facing local -Y: pointed blind arches in the back, scroll ends.
fn bench(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, w: f64) -> Manifold {
    let mut b = vec![bx(-w / 2.0, w / 2.0, -2.6, 2.2, 5.4, 7.4)];
    b.extend([-1.0, 1.0].into_iter().map(|s| {
        hull_points(
            &[-1.1, 1.1]
                .into_iter()
                .flat_map(|a| {
                    [[-2.0, -0.3], [2.6, -0.3], [-2.6, 5.5], [2.6, 5.5]]
                        .into_iter()
                        .map(move |[y0, zz]| v(s * (w / 2.0 - 1.0) + a, y0, zz))
                })
                .collect::<Vec<_>>(),
        )
    }));
    b.extend([bx(-1.0, 1.0, -1.4, 2.2, -0.3, 5.5)]);
    let bk = &bx(-w / 2.0, w / 2.0, 1.6, 4.0, -0.3, 13.0)
        + &hull_points(
            &[1.6, 4.0]
                .into_iter()
                .flat_map(|y0| {
                    [[-w / 2.0, 12.9], [w / 2.0, 12.9], [-w * 0.28, 14.6], [w * 0.28, 14.6], [0.0, 17.2]]
                        .into_iter()
                        .map(move |[q, zz]| v(q, y0, zz))
                })
                .collect::<Vec<_>>(),
        );
    let cu = [
        [-4.4, 0.0, 4.4]
            .into_iter()
            .map(|q| pointed_shape(cfg, q, 7.4 + 0.7, 3.0, 5.0, -5.0, 1.6 + 0.6, 0.0, None))
            .collect::<Vec<_>>(),
        [-4.4, 0.0, 4.4].into_iter().map(|q| pointed_shape(cfg, q, 2.0, 3.0, 8.0, 3.4, 9.0, 0.0, None)).collect::<Vec<_>>(),
    ]
    .concat();
    b.push(diff(&bk, &cu));
    b.extend([-1.0, 1.0].into_iter().map(|s| cyl_y(s * (w / 2.0 - 0.6), 9.6, 1.5, -2.6, 2.4, 20)));
    b.extend([-1.0, 1.0].into_iter().map(|s| bx(s * (w / 2.0 - 0.6) - 0.9, s * (w / 2.0 - 0.6) + 0.9, -2.2, 2.4, 7.0, 9.6)));
    b.push(ball(cfg, 0.0, 2.8, 17.0, 1.3, [1.0, 1.0, 1.0], 16));
    turn(&union(&b).translate(0.0, 0.0, z), x, y, ang)
}
