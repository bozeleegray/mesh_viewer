//! Broken Aqueduct, whole segment (#219), 3x1. Pieces: aqueduct, clip.
//! Bath day: an ogre lies in the channel with a duck on its belly, its back against a cover slab. Downstream a bucket stands
//! on the kerb, and in the camp under the arch a goblin cook has just tasted the soup. Suds drift from the one to the other.
use crate::geom::{M3, linspace, rot, v};
use crate::kits::goblin::{self, Mood};
use crate::kits::infernal::bone;
use crate::kits::limbs::FlatCone;
use crate::kits::ogre;
use crate::kits::place::{Local, two_bone};
use crate::kits::rampart::{
    AB, ABED, AE, AH, AL, AW, AX, AZC, AZS, RIM, an, aq_sockets, buttress, channel, face, ivy, mass, plate, rob, spill, stains,
    stones,
};
use crate::kits::ruin::{PH, SEWER_CLIP, crack, tuft};
use crate::kits::ruin_props::campfire;
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, cyl_y, diff, solid, union};
use crate::kits::village_join::dogbone_clip;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 219;
    let mut rng = Rng::new(seed);
    let n = an(cfg);
    let c = AH / n as f64;
    let e = AL / 2.0;
    let m = mass(cfg, AL, AB, PH, AH, n as f64, &mut rng, &[v(-AX, AW, AZS), v(AX, AW, AZS)], 2.6, &[], 0.0, 0.0);
    let m = rob(
        cfg,
        &m,
        if !cfg.fdm {
            &[
                [-2.0, 9.0, 5.0, -1.0],
                [3.0, 8.0, 4.0, -1.0],
                [-35.0, 8.0, 4.6, -1.0],
                [-35.2, 8.0, 4.4, 1.0],
                [34.6, 9.0, 5.0, 1.0],
            ]
        } else {
            &[[0.0, 7.0, 5.0, -1.0], [0.0, 6.0, 5.0, 1.0]]
        },
        AB,
        PH,
        c,
        &mut rng,
    );
    let m = diff(
        &m,
        &[
            face(&crack(cfg, &[[-22.0, 43.0], [-19.6, 41.5], [-20.6, 38.0]], 0.0, 0.7), -1.0, AB, 0.0),
            face(&crack(cfg, &[[27.0, 43.0], [29.5, 38.5], [28.2, 34.6], [31.5, 30.0]], 0.0, 0.7), -1.0, AB, 0.0),
            face(&crack(cfg, &[[-29.0, 43.0], [-31.4, 38.0], [-30.0, 33.5]], 0.0, 0.7), 1.0, AB, 0.0),
        ],
    );
    let m = union(&[
        m.clone(),
        plate(cfg, -e, e, &mut rng, 6.4, PH),
        buttress(cfg, -4.05, 4.05, &mut rng),
        buttress(cfg, -e, -e + 4.05, &mut rng),
        buttress(cfg, e - 4.05, e, &mut rng),
        channel(cfg, &mut rng, -AL / 2.0, AL / 2.0, &[[-15.6, 6.4], [-8.6, 6.6], [-1.4, 6.8], [19.0, 6.6]]),
    ]);
    let m = diff(
        &m,
        &[crack(cfg, &[[-1.4, -8.0], [-0.2, -3.0], [-2.4, 1.5], [-0.6, 8.0]], 0.0, 0.7)
            .rotate(-90.0, 0.0, 0.0)
            .scale(1.0, -1.0, 1.0)
            .translate(0.0, 0.0, RIM)],
    );
    // a cover slab has dropped into the channel
    let drop = bx(-3.2, 3.2, -5.4, 5.4, -0.9, 0.9).rotate(10.0, 14.0, 8.0).translate(9.4, 0.2, ABED + 2.2);
    let y = G / 2.0;
    // on the kerbs, x and y as in the model
    let top = Local::new(v(0.0, 0.0, RIM), M3::ID, 1.0);
    // on the paving by the fire, facing it
    let cook = Local::new(v(21.0, 2.2, PH), rot(0.0, 0.0, 80.0), 1.0);
    let scene = [
        bather(cfg, &top),
        tankard(cfg, &top),
        duck(cfg, &Local::new(top.p(-26.0, 0.0, 2.75), rot(0.0, 0.0, -50.0), 1.0)),
        // a duckling between the shins
        duck(cfg, &Local::new(top.p(-31.6, 0.0, WET - 0.15), rot(0.0, 0.0, 90.0), 0.62)),
        belongings(cfg, &top),
        bucket(cfg, &top),
        suds(&top),
        goblin_cook(cfg, &cook),
    ]
    .iter()
    .map(|ops| solid(Field::from_ops(ops, cfg.vox(0.1), 0.5)))
    .collect::<Vec<_>>();
    let m = union(
        &[
            vec![
                m.clone(),
                drop,
                stains(cfg, -1.0, 6.0, AZC + 0.4, 9.0, &mut rng, AB),
                stains(cfg, 1.0, -29.0, AZC + 0.4, 6.5, &mut rng, AB),
                campfire(cfg, 28.4, 7.6, PH, &mut rng),
                bone(cfg, v(22.6, 9.6, PH + 0.6), v(25.0, 6.6, PH + 0.6), 0.6),
                bedroll(cfg, 11.6, 8.6, PH),
                spill(cfg, -32.6, -10.0, 4.4, 3.8, 3.4, &mut rng, 9, &[], [-e, e], PH, [1.6, 2.4]),
                spill(cfg, 7.6, -8.4, 5.0, 4.4, 3.0, &mut rng, 7, &[], [-99.0, 99.0], PH, [1.8, 3.4]),
            ],
            stones(cfg, &[[-32.4, 10.8], [-6.0, -10.6], [14.4, -10.0], [30.8, -10.6]], &mut rng, PH, [1.8, 3.0], 15.0),
            vec![
                tuft(cfg, -30.6, 11.4, PH, &mut rng, 2.6, None),
                tuft(cfg, -6.4, 11.0, PH, &mut rng, 2.6, None),
                tuft(cfg, 33.0, -11.4, PH, &mut rng, 2.6, None),
                tuft(cfg, -36.6, 4.6, ABED + 1.7, &mut rng, 3.2, None),
                tuft(cfg, 29.0, -4.2, ABED + 1.7, &mut rng, 3.2, None),
                tuft(cfg, 2.4, 11.8, AZS + 1.0, &mut rng, 2.4, None),
                tuft(cfg, -36.6, -11.6, AZS + 0.6, &mut rng, 2.2, None),
                ivy(cfg, &[[-36.4, 28.0], [-35.0, 33.0], [-36.6, 38.5], [-34.6, 42.0]], -1.0, AB, &mut rng),
                ivy(cfg, &[[-2.6, PH], [-0.8, 8.0], [-2.6, 14.0], [-0.6, 20.0]], -1.0, AE, &mut rng),
                ivy(cfg, &[[1.8, 27.0], [0.0, 32.0], [2.0, 38.0], [0.6, 42.0]], 1.0, AB, &mut rng),
                ivy(cfg, &[[37.0, PH], [36.2, 9.0], [37.2, 16.0], [36.4, 21.0]], 1.0, AE - 0.1, &mut rng),
            ],
            scene,
        ]
        .concat(),
    );
    let m = diff(&(&m ^ &bx(-e, e, -y, y, 0.0, 99.0)), &[aq_sockets(cfg, &[[e, 0.0], [-e, 180.0]])]);
    filled(vec![
        ("aqueduct", m),
        ("clip", dogbone_clip(cfg, -8.0, 4.0, RIM + 0.01, 12.0, 3.0, SEWER_CLIP[0], SEWER_CLIP[1], SEWER_CLIP[2])),
    ])
}

fn bedroll(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let s = cfg.seg(32);
    let r = 1.5;
    let mut roll = union(
        &[
            vec![cyl_y(0.0, r - 0.2, r, -3.2, 3.2, s)],
            [-1.8, 1.8].into_iter().map(|q| cyl_y(0.0, r - 0.2, r + 0.25, q - 0.5, q + 0.5, s)).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    if !cfg.fdm {
        roll = diff(
            &roll,
            &[-5.8, 2.8]
                .into_iter()
                .map(|q| &cyl_y(0.0, r - 0.2, 0.95, q, q + 3.0, s) - &cyl_y(0.0, r - 0.2, 0.6, q - 1.0, q + 4.0, s))
                .collect::<Vec<_>>(),
        );
    }
    roll.rotate(0.0, 0.0, 78.0).translate(x, y, z)
}

/// Height of the water below the kerbs.
const WET: f64 = ABED + 1.7 - RIM;

/// The ogre in the channel, feet toward -x, its head turned to the front. k: on the kerbs, in the middle of the segment.
fn bather(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = vec![
        add(k.ell([-25.2, 0.0, -0.6], [4.0, 5.0, 3.6]), 0.0), // belly
        add(k.ell([-21.9, 0.0, 1.6], [3.4, 5.6, 3.4]), 0.8),  // chest
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([-23.4, 2.3 * s, 3.1], [1.8, 2.3, 1.5]), 0.5));
        // legs under water, the knees and feet out of it
        let (hip, knee, ankle) = ([-26.0, 2.6 * s, -3.2], [-30.0, 3.1 * s, -2.4], [-33.0, 3.0 * s, -3.7]);
        o.push(add(k.cone(hip, knee, 2.6, 1.9), 0.6));
        o.push(add(k.cone(knee, ankle, 1.8, 1.4), 0.4));
        o.push(add(k.cone([-33.6, 3.0 * s, -3.9], [-34.2, 3.0 * s, -0.4], 1.35, 1.2), 0.5));
        o.push(add(k.ell([-34.2, 3.0 * s, -0.2], [0.95, 2.05, 1.2]), 0.4));
        // toes, the big one on the inside
        for (y, r, z) in [(1.35, 0.78, 1.75), (2.6, 0.56, 1.7), (3.5, 0.54, 1.45), (4.35, 0.52, 1.1), (5.1, 0.5, 0.7)] {
            o.push(add(k.cone([-34.3, y * s, 0.4], [-34.4, y * s, z], r, r), 0.1));
            if !cfg.fdm {
                o.push(add(k.ell([-34.4 + 0.85 * r, y * s, z + 0.2], [0.2, 0.62 * r, 0.62 * r]), 0.03));
            }
        }
        // arms along the kerbs
        let (shoulder, elbow, wrist) = ([-21.3, 5.3 * s, 2.8], [-22.8, 9.2 * s, 1.3], [-27.4, 8.9 * s, 0.95]);
        o.push(add(k.ell(shoulder, [2.2, 2.3, 2.1]), 0.7));
        o.push(add(k.cone(shoulder, elbow, 1.9, 1.45), 0.5));
        o.push(add(k.cone(elbow, wrist, 1.6, 1.1), 0.4));
        o.push(add(k.ell([-24.4, 9.2 * s, 1.3], [2.0, 1.6, 1.5]), 0.4));
    }
    // left hand, in front: flat on the kerb
    o.push(add(k.ell([-28.8, -8.9, 0.8], [1.6, 1.6, 0.85]), 0.3));
    for (y, l) in [(-10.3, 1.9), (-9.3, 2.4), (-8.3, 2.5), (-7.4, 2.1)] {
        let (root, tip) = ([-29.4, 0.9 * y - 0.89, 0.85], [-29.3 - l, y, 0.4]);
        o.push(add(k.cone(root, tip, 0.56, 0.5), 0.1));
        o.push(add(k.sphere(root, 0.66), 0.12));
    }
    o.push(add(k.cone([-28.2, -7.7, 0.8], [-30.0, -6.3, 0.45], 0.62, 0.52), 0.2));
    // right hand, round the tankard
    o.push(add(k.ell([-28.1, 8.9, 1.5], [0.8, 1.5, 1.6]), 0.3));
    let round = |a: f64, z: f64| {
        let (s, c) = a.to_radians().sin_cos();
        [MUG[0] + 1.95 * c, MUG[1] + 1.95 * s, z]
    };
    for z in cfg.choose(vec![0.45, 1.45, 2.4], vec![0.5, 2.1]) {
        o.push(add(k.vine(&[round(20.0, z), round(60.0, z), round(100.0, z), round(140.0, z)], &[0.56, 0.5]), 0.08));
    }
    o.push(add(k.vine(&[round(-25.0, 1.9), round(-65.0, 2.1), round(-105.0, 2.2)], &[0.62, 0.52]), 0.12));
    o.push(sub(k.sphere([-28.1, 0.0, 2.05], 0.4), 0.15)); // navel
    // neck and head
    o.push(add(k.cone([-20.6, 0.0, 3.6], [-19.9, 0.0, 6.4], 2.5, 2.2), 0.6));
    let h = Local::new(k.p(-19.6, 0.0, 8.2), rot(0.0, 0.0, -55.0) * rot(-12.0, 0.0, 0.0), 0.85);
    let (body, detail) = ogre::head_ops(cfg, h.c, h.r, h.s);
    o.extend(body);
    o.extend(detail);
    for s in [-1.0, 1.0] {
        // eyes closed: the upper lid down over the ball, and the line where it ends
        o.push(add(h.ell([1.3 * s, -2.95, 0.2], [0.62, 0.42, 0.45]), 0.06));
        let line = [[0.8 * s, -3.3, 0.02], [1.3 * s, -3.42, -0.12], [1.8 * s, -3.25, 0.02]];
        o.push(sub(h.vine(&line, &[0.1, 0.13, 0.1]), 0.03));
    }
    // folded washcloth on its head
    for (z, w) in [(3.45, 1.75), (4.05, 1.6)] {
        o.push(add(h.cuboid([0.0, 0.7, z], [w, 1.3, 0.4], 0.25), 0.03));
    }
    o
}

/// Middle of the tankard on the kerb.
const MUG: [f64; 2] = [-30.0, 8.9];

fn tankard(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let [x, y] = MUG;
    let mut o = vec![add(k.disc([x, y, -0.2], [x, y, 3.7], 1.6, 1.4, 0.1), 0.0)];
    for z in [0.35, 3.0] {
        o.push(add(Ring(k.p(x, y, z), v(0.0, 0.0, 1.0), 1.5, cfg.pick(0.25, 0.4)), 0.03));
    }
    // foam over the brim
    for (dx, dy, z, r) in [(0.0, 0.0, 3.7, 1.0), (-0.7, -0.4, 3.75, 0.7), (0.6, -0.6, 3.7, 0.65), (0.2, 0.8, 3.7, 0.7), (-1.2, -0.7, 3.2, 0.5)] {
        o.push(add(k.sphere([x + dx, y + dy, z], r), 0.05));
    }
    o
}

/// A duck that sits at the origin of k and faces its -y.
fn duck(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let thin = |r: f64| cfg.r_feature(r * k.s) / k.s;
    let mut o = vec![
        add(k.ell([0.0, 0.0, 0.8], [1.25, 1.9, 1.05]), 0.0),
        add(k.cone([0.0, 1.3, 1.1], [0.0, 2.35, 1.95], 0.65, thin(0.3)), 0.35 * k.s),
        add(k.cone([0.0, -1.15, 1.2], [0.0, -1.35, 2.6], 0.72, 0.6), 0.35 * k.s),
        add(k.ell([0.0, -1.5, 2.9], [0.82, 0.95, 0.82]), 0.15 * k.s),
        // bill, wider than high
        add(FlatCone::new(k.p(0.0, -2.1, 2.8), k.p(0.0, -3.1, 2.65), 0.5 * k.s, 0.5 * k.s, thin(0.34) * k.s, k.dir(1.0, 0.0, 0.0)), 0.08 * k.s),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([1.05 * s, 0.35, 1.05], [0.4, 1.45, 0.72], rot(-10.0, 0.0, 0.0)), 0.06 * k.s));
        if !cfg.fdm && k.s == 1.0 {
            o.push(sub(k.sphere([0.78 * s, -1.85, 3.1], 0.17), 0.03));
            for z in [0.75, 1.15] {
                o.push(sub(k.cone([1.52 * s, 0.4, z], [1.3 * s, 1.6, z + 0.25], 0.11, 0.09), 0.03));
            }
        }
    }
    o
}

/// What the ogre took off, on the cover slabs behind it: a nailed club, a folded hide and its belt.
fn belongings(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let (grip, end) = (v(-17.2, -4.4, 0.7), v(-7.4, -5.2, 1.3));
    let mut o = vec![
        add(Cone(k.at(grip), k.at(end), 0.8, 1.6), 0.0),
        add(Sphere(k.at(grip), 1.05), 0.2),
        add(Sphere(k.at(end), 1.75), 0.3),
    ];
    for (t, a) in [(0.66, 20.0), (0.72, 110.0), (0.8, -25.0), (0.86, 65.0), (0.93, 135.0), (1.0, 25.0)] {
        // nails, around the thick end
        let (s, c) = f64::to_radians(a).sin_cos();
        let (p, d) = (grip.lerp(end, t), v(0.0, c, s));
        let r = 0.8 + 0.8 * t;
        o.push(add(Cone(k.at(p + d * (r - 0.4)), k.at(p + d * (r + 0.75)), cfg.r_feature(0.36), cfg.tip(0.14)), 0.05));
    }
    for (z, w, a) in [(0.35, 1.9, 0.0), (1.1, 1.75, 5.0)] {
        o.push(add(k.cuboid_r([-16.0, 3.7, z], [w, 2.5, 0.5], 0.4, rot(0.0, 0.0, a)), 0.04));
    }
    o.push(add(Ring(k.p(-16.0, 3.7, 1.75), v(0.0, 0.0, 1.0), 1.0, cfg.pick(0.35, 0.5)), 0.05));
    o.push(add(k.cuboid([-16.0, 2.6, 1.85], [0.6, 0.45, 0.35], 0.1), 0.05));
    o
}

/// The cook's bucket on the front kerb above the camp, and the rope it is let down on.
fn bucket(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let (x, y) = (24.6, -9.2);
    let mut o = vec![
        add(k.disc([x, y, -0.2], [x, y, 4.2], 1.8, 2.25, 0.1), 0.0),
        sub(k.disc([x, y, 3.2], [x, y, 5.0], cfg.pick(1.55, 1.3), cfg.pick(1.65, 1.35), 0.1), 0.05),
    ];
    if !cfg.fdm {
        // joints of the staves
        for a in linspace(0.0, std::f64::consts::TAU, 13).skip(1) {
            let (s, c) = a.sin_cos();
            o.push(sub(k.cone([x + 1.85 * c, y + 1.85 * s, -0.3], [x + 2.3 * c, y + 2.3 * s, 4.3], 0.12, 0.12), 0.03));
        }
    }
    for (z, r) in [(0.8, 1.88), (3.2, 2.14)] {
        o.push(add(Ring(k.p(x, y, z), v(0.0, 0.0, 1.0), r, cfg.pick(0.26, 0.4)), 0.03));
    }
    let r = cfg.r_haft(0.45);
    // the bail lies on the rim
    o.push(add(k.tube(&[[x, y - 2.1, 4.0], [x + 1.6, y - 1.6, 4.4], [x + 2.4, y, 4.4], [x + 1.6, y + 1.6, 4.4], [x, y + 2.1, 4.0]], &[r]), 0.05));
    // rope: from the bail down to its coil
    o.push(add(k.tube(&[[x + 2.4, y, 4.3], [x + 2.7, y + 0.2, 2.2], [x + 3.2, y + 0.3, 0.6], [x + 4.4, y + 0.6, 0.4]], &[r]), 0.05));
    for (z, w) in [(0.35, 1.65), (1.05, 1.5)] {
        o.push(add(Ring(k.p(x + 5.6, y, z), v(0.0, 0.0, 1.0), w, cfg.pick(0.48, 0.55)), 0.03));
    }
    // wet stone under it, and suds in the water
    o.push(add(k.ell([x - 0.4, y + 0.2, 0.0], [2.9, 2.5, 0.35]), 0.1));
    for (dx, dy, r) in [(0.0, 0.0, 0.85), (-0.8, 0.4, 0.6), (0.7, -0.5, 0.65), (0.2, 0.9, 0.55)] {
        o.push(add(k.sphere([x + dx, y + dy, 3.3], r), 0.05));
    }
    o
}

/// Suds on the water: thick round the ogre, fewer downstream, and a crown of them on the soup.
fn suds(k: &Local) -> Vec<Op> {
    let spots = [
        [-29.4, 5.4, 0.9],
        [-28.2, 5.5, 0.7],
        [-30.6, 5.6, 0.65],
        [-29.0, -5.4, 0.85],
        [-30.2, -5.6, 0.7],
        [-27.9, -5.6, 0.6],
        [-31.5, -5.3, 0.55],
        [-28.9, 0.3, 0.8],
        [-29.7, -0.5, 0.6],
        [3.0, -3.6, 0.8],
        [4.0, -4.2, 0.6],
        [3.4, 2.4, 0.65],
        [14.4, 3.2, 0.7],
        [14.9, 2.2, 0.5],
        [23.6, -5.2, 0.8],
        [24.7, -4.6, 0.6],
        [26.5, 1.4, 0.6],
        [31.6, -2.2, 0.55],
    ];
    let mut o: Vec<Op> = spots.iter().map(|&[x, y, r]| add(k.sphere([x, y, WET + 0.1], r), 0.05)).collect();
    // the pot of the campfire: the first ball fills its mouth
    let pot = v(28.4, 7.6, PH + 4.4);
    for (dx, dy, z, r) in [(0.0, 0.0, 0.0, 0.95), (0.0, 0.0, 0.8, 0.8), (0.8, 0.3, 0.6, 0.65), (-0.6, 0.7, 0.65, 0.6), (-0.4, -0.8, 0.6, 0.7), (1.2, -0.5, 0.1, 0.5)] {
        o.push(add(Sphere(pot + v(dx, dy, z), r), 0.05));
    }
    o
}

/// The goblin cook on a stone by the fire: it faces -y of k, its soles at the origin's height. The head turns to its right,
/// toward the front of the aqueduct; one hand holds the ladle away, the other the belly.
fn goblin_cook(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = vec![
        add(k.ell([0.0, 0.7, 4.2], [1.75, 1.5, 1.35]), 0.0),
        add(k.ell([0.0, 0.2, 5.7], [1.8, 1.6, 1.5]), 0.5),
        add(k.ell([0.0, -0.1, 7.4], [2.05, 1.45, 1.6]), 0.5),
        add(k.cone([0.0, -0.2, 8.5], [0.0, -0.6, 9.9], 0.95, 0.9), 0.3),
    ];
    let mut toes = Vec::new();
    for s in [-1.0, 1.0] {
        let (hip, ankle) = (v(0.9 * s, 0.2, 4.0), v(1.5 * s, -2.9, 0.95));
        let (knee, end) = two_bone(hip, ankle, 3.1, 3.1, v(0.25 * s, -0.5, 1.0));
        o.push(add(Cone(k.at(hip), k.at(knee), 1.05, 0.7), 0.3));
        o.push(add(Cone(k.at(knee), k.at(end), 0.7, cfg.r_haft(0.45)), 0.12));
        // side +1 puts the big toe to the left of the foot: that is the right one
        let shin = k.at(knee) - k.at(end);
        let (body, det) = goblin::foot_ops(cfg, k.at(end), k.dir(0.0, -1.0, 0.0), k.c[2], -s, 0.0, 0.85, shin);
        o.extend(body);
        toes.extend(det);
    }
    o.extend(toes);
    // the stone it sits on
    o.push(add(Cuboid(k.p(0.0, 1.2, 1.45), v(2.2, 1.9, 1.65), 0.4, k.r * rot(0.0, 0.0, 8.0)), 0.05));
    // right arm with the ladle
    let (hand, along) = (v(-2.7, -3.3, 7.5), v(0.0, -0.93, -0.37));
    let shoulder = v(-1.95, -0.1, 7.9);
    let (elbow, wrist) = two_bone(shoulder, hand + v(-0.3, 1.0, 0.1), 2.3, 2.3, v(-0.7, 0.3, -1.0));
    o.push(add(Cone(k.at(shoulder), k.at(elbow), 0.85, 0.56), 0.3));
    o.push(add(Cone(k.at(elbow), k.at(wrist), 0.58, cfg.r_haft(0.42)), 0.12));
    o.push(add(Cone(k.at(wrist), k.at(hand + v(-0.5, 0.2, 0.0)), 0.45, 0.5), 0.1));
    let r = cfg.r_haft(0.45);
    let bowl = hand + along * 3.6;
    o.push(add(Cone(k.at(hand - along * 1.5), k.at(bowl), r, r), 0.03));
    o.extend(goblin::grip_hand_ops(cfg, k.at(hand), k.r * along, k.dir(-1.0, 0.0, 0.0), r, 1.0, 215.0));
    let b = [bowl[0], bowl[1] - 0.8, bowl[2] - 0.1];
    o.push(add(k.sphere(b, 1.35), 0.05));
    o.push(sub(k.cuboid([b[0], b[1] - 0.2, b[2] + 1.5], [1.6, 1.4, 1.1], 0.05), 0.03));
    o.push(sub(k.sphere([b[0], b[1], b[2] + 0.45], cfg.pick(0.85, 0.6)), 0.03));
    // left arm, the hand on the belly
    let (shoulder, palm) = (v(1.95, -0.1, 7.9), v(0.7, -1.65, 5.7));
    let (elbow, wrist) = two_bone(shoulder, palm + v(0.75, 0.1, 0.1), 2.0, 2.0, v(1.0, 0.2, -0.5));
    o.push(add(Cone(k.at(shoulder), k.at(elbow), 0.85, 0.56), 0.3));
    o.push(add(Cone(k.at(elbow), k.at(wrist), 0.58, cfg.r_haft(0.42)), 0.12));
    o.push(add(k.ell([palm[0], palm[1], palm[2]], [0.95, 0.5, 0.8]), 0.15));
    let f = cfg.pick(0.3, 0.5);
    for z in cfg.choose(vec![-0.55, 0.0, 0.55], vec![-0.5, 0.5]) {
        o.push(add(k.cone([palm[0] - 0.3, palm[1] - 0.1, palm[2] + z], [palm[0] - 1.9, palm[1] + 0.5, palm[2] + 1.3 * z], f, f), 0.06));
    }
    // belt and loincloth, over the lap and down between the knees
    let t = cfg.pick(0.6, 1.0);
    let wide = k.dir(1.0, 0.0, 0.0);
    o.push(add(Ring(k.p(0.0, 0.5, 4.8), k.dir(0.0, 0.0, 1.0), 1.65, cfg.pick(0.34, 0.5)), 0.05));
    o.push(add(FlatCone::new(k.p(0.0, -0.9, 4.6), k.p(0.0, -2.3, 2.4), 1.05, 0.85, t, wide), 0.12));
    // the head: eyes squeezed shut, the tongue out, a cook's cap between the ears
    let h = Local::new(k.p(0.0, -0.9, 10.9), rot(0.0, 0.0, 25.0), 0.9);
    o.extend(goblin::head_ears(cfg, &h, Mood::Wince, [[3.3, 1.2, 0.6], [3.3, 1.2, 0.6]]));
    let across = h.dir(1.0, 0.0, 0.0);
    o.push(add(FlatCone::new(h.p(0.0, -1.5, -1.6), h.p(0.0, -2.55, -1.9), 0.5, 0.5, cfg.pick(0.5, 0.9), across), 0.05));
    o.push(add(FlatCone::new(h.p(0.0, -2.5, -1.85), h.p(0.0, -2.75, -2.9), 0.5, 0.42, cfg.pick(0.5, 0.9), across), 0.1));
    o.push(add(h.disc([0.0, 0.45, 1.5], [0.0, 0.6, 3.0], 1.65, 1.6, 0.1), 0.05));
    for (x, y, z, r) in [(0.0, 0.7, 3.6, 1.6), (-0.9, 0.1, 3.5, 1.15), (0.9, 0.1, 3.5, 1.15), (0.8, 1.4, 3.5, 1.1), (-0.8, 1.4, 3.5, 1.1)] {
        o.push(add(h.ell([x, y, z], [r, r, 0.8 * r]), 0.12));
    }
    o
}
