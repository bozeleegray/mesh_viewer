//! Citadel Wall, tower module (#231), 1x1. The walk runs through the upper story (20 mm wide, 30 mm arches at both
//! ends); the spire lifts off the open top. Pieces: tower, spire, clip.
use crate::geom::{v, V3};
use crate::kits::infernal::{
    basalt_face, basalt_plate, citadel_clip, claw_buttress, ends, horn, horned_merlon, horned_skull, horned_spire, jag, mark,
    niche, pave, rect, shield, spike, C8, DOG_BAR, DOG_D, DOG_L, DOG_R, PH, WALK,
};
use crate::kits::underdark::{lathe, polar, turn};
use crate::kits::village::{bx, diff, hull_points, make_room, union, CLEAR};
use crate::kits::village_join::dogbone_socket;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

/// half depth of a wall module
const HY: f64 = 12.5;
/// outer face of the wall body
const YW: f64 = -9.0;
/// the masonry stops this far below a paved walk, so that the paving joints show
const BED: f64 = 0.7;
/// sockets: offset of the joint from the module's center line, on the middle of the walk
const YS: f64 = 1.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(2313);
    let h = HY;
    let t = 2.5;
    // outer face of the story over the walk
    let yo = -h + 0.4;
    let zt = WALK + 34.0;
    let plate = {
        let cracks_a = vec![jag([-9.0, -11.0], [9.0, -11.0], &mut rng, 8, 0.5)];
        basalt_plate(cfg, 1.0, 1.0, &mut rng, &cracks_a, Some(&rect(-13.0, 13.0, YW, 13.0)), 5.5, 0.2, PH)
    };
    let low = vec![
        bx(-h, h, YW, h - 0.6, 0.0, WALK - BED),
        hull_points(&{
            let mut list = Vec::new();
            for x in [-h, h] {
                for [y, z] in
                    [[YW + 0.5, WALK - 8.0], [YW, WALK - 8.0], [yo, WALK - 4.6], [yo, WALK - BED], [YW + 0.5, WALK - BED]]
                {
                    list.push(v(x, y, z));
                }
            }
            list
        }),
    ];
    let y1 = h - 0.6;
    let up = diff(&bx(-h, h, yo, y1, WALK - BED - 0.1, zt), &[bx(-h + t, h - t, yo + t, y1 - t, WALK - BED, zt + 1.0)]);
    let yc = (yo + y1) / 2.0;
    // clear width of the passage
    let w = y1 - yo - 2.0 * t;
    let arch =
        turn(&pointed_shape(cfg, 0.0, WALK - BED, w, 30.0 + BED, -40.0, 40.0, 0.0, None), 0.0, 0.0, 90.0).translate(0.0, yc, 0.0);
    let f1 =
        basalt_face(cfg, 2.0 * h, PH, WALK - 9.0, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.15, 0.8], &[]).translate(0.0, YW, 0.0);
    let f2 = basalt_face(cfg, 2.0 * h, WALK - 3.0, zt - 1.4, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.05, 0.38], &[])
        .translate(0.0, yo, 0.0);
    let f3 = turn(
        &basalt_face(cfg, 2.0 * h, PH, zt - 1.4, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.05, 0.55], &[]).translate(0.0, -y1, 0.0),
        0.0,
        0.0,
        180.0,
    );
    // arrow loops with a stepped surround on the outer and inner faces
    let (mut fr, mut cu) = (Vec::new(), Vec::new());
    for [a, y] in [[0.0, yo], [180.0, -y1]] {
        fr.push(turn(
            &union(&[
                pointed_shape(cfg, 0.0, WALK + 8.0, 3.2, 14.0, y - 0.6, y + 1.0, 1.3, None),
                hull_points(&{
                    let mut list = Vec::new();
                    for s in [-1.0, 1.0] {
                        for [q, b, z] in
                            [[3.4, -0.6, WALK + 6.6], [3.4, -0.6, WALK + 8.0], [3.4, 1.0, WALK + 8.0], [2.6, 0.2, WALK + 5.0]]
                        {
                            list.push(v(s * q, y + b, z));
                        }
                    }
                    list
                }),
            ]),
            0.0,
            0.0,
            a,
        ));
        cu.push(turn(&pointed_shape(cfg, 0.0, WALK + 8.0, 3.2, 14.0, y - 5.0, y + t + 1.0, 0.0, None), 0.0, 0.0, a));
    }
    // guard alcove at the back of the foot
    let [f, c] = niche(cfg, 0.0, PH + 0.6, 13.0, 26.0, -y1 + 0.1, 9.0);
    fr.push(turn(&f, 0.0, 0.0, 180.0));
    cu.push(turn(&c, 0.0, 0.0, 180.0));
    let yb = y1 - 0.1 - 9.0;
    let inn = vec![turn(
        &union(&[
            shield(cfg, 0.0, -yb, PH + 19.5, 1, 3.2),
            hull_points(&{
                let mut list = Vec::new();
                for x in [-6.0, 6.0] {
                    for [b, z] in [[-0.5, PH], [3.6, PH], [3.6, PH + 4.6], [-0.5, PH + 4.6]] {
                        list.push(v(x, -yb - b, z));
                    }
                }
                list
            }),
            horned_skull(cfg, 3.2, -yb - 1.8, PH + 4.4, 1.6, 0.0, false),
            lathe(
                cfg,
                &[[0.0, -0.3], [1.1, -0.3], [1.3, 2.0], [0.7, 2.6], [0.9, 3.2], [0.0, 3.2]],
                -3.0,
                -yb - 1.8,
                PH + 4.6,
                20,
            ),
        ]),
        0.0,
        0.0,
        180.0,
    )];
    let rim = diff(&bx(-h, h, yo, y1, zt - 1.4, zt), &[bx(-h + t, h - t, yo + t, y1 - t, zt - 5.0, zt + 1.0)]);
    let m = diff(&union(&[vec![plate], low, vec![up, f1, f2, f3, rim], fr].concat()), &[vec![arch], cu].concat());
    let walk = pave(cfg, &rect(-h, h, yo + t, y1 - t), WALK - 0.25, &mut rng, 5.0, 0.25);
    let mut dress = [
        [-9.8, 9.8].into_iter().map(|x| claw_buttress(24.0, HY + YW - 0.1, 3.8).translate(x, YW, 0.0)).collect::<Vec<_>>(),
        [[-4.0, 12.5], [4.0, 12.5]]
            .into_iter()
            .map(|[x, z]| spike(cfg, v(x, YW + 0.3, z), v(x, YW - 2.4, z + 8.0), 1.0))
            .collect::<Vec<_>>(),
    ]
    .concat();
    dress.extend([
        mark(cfg, 1, 2.6, YW - 1.3, YW + 0.3, true, None).translate(0.0, 0.0, 9.4),
        horned_skull(cfg, -4.0, YW - 1.5, 16.0, 1.7, 0.0, false),
    ]);
    let m = union(&[vec![m, walk], inn, dress].concat());
    let m = diff(
        &m,
        &[
            dogbone_socket(cfg, [12.7, YS, 0.0], WALK, DOG_D, DOG_BAR, DOG_R, DOG_L),
            dogbone_socket(cfg, [-12.7, YS, 180.0], WALK, DOG_D, DOG_BAR, DOG_R, DOG_L),
            bx(-h - 1.0, h + 1.0, yo + t - 0.4, y1 - t + 0.4, zt, zt + 9.0),
            ends(cfg, h, YW, y1, WALK - 4.5, &mut rng, [-1.0, 1.0]),
        ],
    );
    // spire: a square foot turning into the octagon, on a plug that drops into the open top
    let c = CLEAR;
    let sq = |q: f64, z: f64| {
        let mut list = Vec::new();
        for a in [-1.0, 1.0] {
            for b in [-1.0, 1.0] {
                list.push([a * (h - 0.05 - q), yc + b * ((y1 - yo) / 2.0 - 0.05 - q), z]);
            }
        }
        list
    };
    let a8 = 9.0;
    let octp = |a: f64, z: f64| {
        (0..8)
            .map(|k| {
                let pt = polar(0.0, yc, a / C8, 45.0 * k as f64 + 22.5);
                [pt[0], pt[1], z]
            })
            .collect::<Vec<_>>()
    };
    let mut base = vec![
        hull_points(&[sq(0.0, zt), sq(0.0, zt + 1.6)].concat().into_iter().map(V3).collect::<Vec<_>>()),
        hull_points(&[sq(0.0, zt + 1.59), octp(a8, zt + 6.0)].concat().into_iter().map(V3).collect::<Vec<_>>()),
        horned_spire(cfg, 0.0, yc, zt + 5.99, a8, 24.0, 0.9, 8, 5),
    ];
    let plug = vec![bx(-h + t + c, h - t - c, yo + t + c, y1 - t - c, zt - 3.0, zt + 0.01)];
    base.extend([
        horned_merlon(cfg, 0.0, yo + 1.45, zt + 1.5, 6.4, 2.2, 3.4, 4.8, 0.0),
        turn(&horned_merlon(cfg, 0.0, -y1 + 1.45, zt + 1.5, 6.4, 2.2, 3.4, 4.8, 0.0), 0.0, 0.0, 180.0),
    ]);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            base.push(horn(
                cfg,
                &[
                    v(sx * (h - 2.0), yc + sy * ((y1 - yo) / 2.0 - 2.0), zt + 1.2),
                    v(sx * (h - 1.5), yc + sy * ((y1 - yo) / 2.0 - 1.5), zt + 5.0),
                    v(sx * (h - 2.0), yc + sy * ((y1 - yo) / 2.0 - 2.0), zt + 9.0),
                ],
                1.35,
                cfg.pick(0.45, 0.55),
                0,
                14,
                1.0,
            ));
        }
    }
    let hol = hull_points(
        &[
            {
                let mut list = Vec::new();
                for sx in [-1.0, 1.0] {
                    for sy in [-1.0, 1.0] {
                        list.push(v(sx * (h - t - c - 1.6), yc + sy * (w / 2.0 - c - 1.6), zt - 3.01));
                    }
                }
                list
            },
            vec![v(0.0, yc, zt - 3.0 + 7.0)],
        ]
        .concat(),
    );
    let spire = &diff(&union(&[base, plug].concat()), &[hol]) ^ &bx(-h, h, -h, h, 0.0, 200.0);
    let lim = bx(-h, h, -h, h, 0.0, 200.0);
    let mut pieces = vec![("tower", &m ^ &lim), ("spire", spire), ("clip", citadel_clip(cfg, 0.0, 2.0))];
    make_room(&mut pieces, "tower", "spire", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}
