//! Fanged Gatehouse (#230), 3x2. The notes are in `dnd-minis/src/village/hell_citadel.py`.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::infernal::{
    arch_point, basalt_face, basalt_joints, basalt_plate, brazier, citadel_clip, claw_buttress, crack, ends, fang, flame, horn,
    horned_merlon, horned_parapet, horned_skull, horned_spire, iron_chain, jag, mark, niche, oct_faces, octagon, pave, rack,
    rect, shield, spike,
};
use crate::kits::underdark::{ball, rock, turn};
use crate::kits::village::{bx, cyl_x, diff, hull_points, make_room, minmax, rod, union, CLEAR};
use crate::kits::village_join::dogbone_socket;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid};
use crate::{Built, Cfg, Manifold, Result};

/// towers: center and apothem
const TX: f64 = 26.4;
/// towers: center and apothem
const TY: f64 = -13.6;
/// towers: center and apothem
const TA: f64 = 9.7;
/// gate passage
const W: f64 = 26.0;
/// ground plate top
const PH: f64 = 2.0;
/// wall-walk height of the gatehouse and every wall module
const WALK: f64 = 36.0;
/// the masonry stops this far below a paved walk, so that the paving joints show
const BED: f64 = 0.7;
/// front plane of the face
const YF: f64 = -17.5;
/// deck over the passage
const ZD: f64 = 48.0;
/// tower top
const ZTW: f64 = 60.0;
/// gate passage
const HP: f64 = 40.0;
/// sockets: offset of the joint from the module's center line, on the middle of the walk
const YS: f64 = 1.6;
/// socket depth below the top
const DOG_D: f64 = 3.0;
/// dog-bone bar width (clip, before clearance)
const DOG_BAR: f64 = 2.4;
/// dog-bone end radius
const DOG_R: f64 = 2.2;
/// end face to the center of the round end
const DOG_L: f64 = 4.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(230);
    let (big_x, big_y) = (37.9, 25.2);
    // wings: the back half
    let (y0, y1) = (0.6, big_y - 0.6);
    // half width of the gate block
    let xc = 15.6;
    // ground
    let tw = [-1.0, 1.0]
        .into_iter()
        .map(|s| octagon(s * TX, TY, 0.0, 9.0, TA + 0.4, None).slice_to_cross_section(1.0))
        .collect::<Vec<_>>();
    let skip = &(&(&tw[0] + &tw[1]) + &rect(-big_x - 1.0, -13.4, y0, 30.0)) + &rect(13.4, big_x + 1.0, y0, 30.0);
    let cracks = vec![
        jag([-3.5, -24.4], [2.5, 24.4], &mut rng, 13, 2.4),
        jag([2.0, -12.0], [10.5, -23.8], &mut rng, 6, 1.0),
        jag([-1.6, 6.0], [-10.4, 18.0], &mut rng, 6, 1.0),
    ];
    let plate =
        basalt_plate(cfg, 3.0, 2.0, &mut rng, &cracks, Some(&(&skip + &rect(-W / 2.0, W / 2.0, -24.4, 24.4))), 5.5, 0.2, PH);
    // masonry
    let mut body = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            bx(
                s * (xc + big_x) / 2.0 - (big_x - xc) / 2.0 - 0.3,
                s * (xc + big_x) / 2.0 + (big_x - xc) / 2.0 + 0.3,
                y0,
                y1,
                0.0,
                WALK - BED,
            )
        })
        .collect::<Vec<_>>();
    body.extend([bx(-xc, xc, YF, y1, 0.0, ZD - BED), bx(-xc + 0.6, xc - 0.6, YF, YF + 4.6, ZD - 1.0, 62.5)]);
    let body = vec![&union(&body) ^ &bx(-big_x, big_x, -big_y, big_y, 0.0, 200.0)];
    let mut faces = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            turn(
                &basalt_face(cfg, big_x - xc - 0.2, PH, WALK - 0.8, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.1, 0.55], &[])
                    .translate(s * (big_x + xc) / 2.0, -y1, 0.0),
                0.0,
                0.0,
                180.0,
            )
        })
        .collect::<Vec<_>>();
    faces.push(turn(
        &basalt_face(cfg, 2.0 * xc - 0.4, PH, ZD - 0.8, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.1, 0.55], &[])
            .translate(0.0, -y1, 0.0),
        0.0,
        0.0,
        180.0,
    ));
    for s in [-1.0, 1.0] {
        faces.push(basalt_face(cfg, 8.0, PH, WALK - 5.4, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.1, 0.5], &[]).translate(
            s * 33.8,
            y0,
            0.0,
        ));
    }
    for s in [-1.0, 1.0] {
        faces.push(turn(
            &basalt_face(cfg, y1 - y0 - 0.4, WALK + 0.4, ZD - 0.4, &mut rng, [2.8, 4.4], [4.0, 7.0], [0.1, 0.45], &[]).translate(
                s * (y0 + y1) / 2.0,
                -xc,
                0.0,
            ),
            0.0,
            0.0,
            s * 90.0,
        ));
    }
    let mut tow: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let x = s * TX;
        tow.extend([
            octagon(x, TY, 0.0, 5.0, TA + 0.9, None),
            octagon(x, TY, 4.99, 6.6, TA + 0.9, Some(TA)),
            octagon(x, TY, 5.0, ZTW - 5.4, TA, None),
            octagon(x, TY, ZTW - 5.41, ZTW - 4.5, TA, Some(TA + 0.9)),
            octagon(x, TY, ZTW - 4.51, ZTW, TA + 0.9, None),
        ]);
        tow.push(oct_faces(cfg, x, TY, TA, 7.0, ZTW - 6.0, &mut rng, &[], [2.6, 4.0], [6.0, 13.0], [0.1, 0.5]));
        // teeth under the corbel ring
        for i in 0..8 {
            tow.push(turn(
                &hull_points(
                    &[
                        {
                            let mut list = Vec::new();
                            for q in [-0.8, 0.8] {
                                for [yy, zz] in [[-0.85, 0.4], [0.4, 0.4]] {
                                    list.push(v(q, -TA + yy, ZTW - 5.0 + zz));
                                }
                            }
                            list
                        },
                        {
                            let mut list = Vec::new();
                            for q in [-0.45, 0.45] {
                                for yy in [-0.35, 0.4] {
                                    list.push(v(q, -TA + yy, ZTW - 9.2));
                                }
                            }
                            list
                        },
                    ]
                    .concat(),
                ),
                x,
                TY,
                45.0 * i as f64,
            ));
        }
        // talons at the foot
        for a in [-45.0 * s, 0.0, 45.0 * s, 90.0 * s] {
            tow.push(turn(&claw_buttress(17.0, 1.35, 4.0).translate(0.0, -TA, 0.0), x, TY, a));
        }
        for [a, z] in [[0.0, 24.0], [45.0 * s, 40.0], [0.0, 42.0], [90.0 * s, 27.0], [-45.0 * s, 47.0]] {
            tow.push(turn(
                &union(&[
                    pointed_shape(cfg, 0.0, z, 2.4, 9.0, -TA - 1.0, -TA + 1.0, 1.2, None),
                    hull_points(&{
                        let mut list = Vec::new();
                        for q in [-1.0, 1.0] {
                            for [g, yy, zz] in
                                [[3.1, -1.2, z - 1.0], [3.1, -1.2, z + 0.1], [3.1, 1.0, z + 0.1], [2.2, 0.1, z - 2.8]]
                            {
                                list.push(v(q * g, -TA + yy, zz));
                            }
                        }
                        list
                    }),
                ]),
                x,
                TY,
                a,
            ));
        }
    }
    let gate = union(&[vec![plate], body, faces, tow].concat());
    let mut cut: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let x = s * TX;
        // tower chamber under the spire
        cut.push(octagon(x, TY, ZTW - 12.0, ZTW + 1.0, TA - 2.4, None));
        for [a, z] in [[0.0, 24.0], [45.0 * s, 40.0], [0.0, 42.0], [90.0 * s, 27.0], [-45.0 * s, 47.0]] {
            // loops at chamber height go through
            let deep = if z + 9.0 > ZTW - 12.0 { 3.2 } else { 2.0 };
            cut.push(turn(&pointed_shape(cfg, 0.0, z, 2.4, 9.0, -TA - 5.0, -TA + deep, 0.0, None), x, TY, a));
        }
    }
    cut.push(pointed_shape(cfg, 0.0, PH - 0.45, W, HP + 0.45, -40.0, 40.0, 0.0, None));
    cut.push(ends(cfg, big_x, y0, y1, WALK - 4.5, &mut rng, [-1.0, 1.0]));
    // joints in the straight sides of the passage
    let zs = PH + HP - W * 3.0_f64.sqrt() / 2.0;
    // none beside the portcullis slot
    for s in [-1.0, 1.0] {
        cut.push(
            &turn(
                &basalt_joints(cfg, y1 - YF - 4.0, PH, zs + 2.0, &mut rng, 0.4).translate(-s * (y1 + YF) / 2.0, -W / 2.0, 0.0),
                0.0,
                0.0,
                -90.0 * s,
            )
            .mirror([1.0, 0.0, 0.0])
                - &bx(-20.0, 20.0, -11.8, -6.2, 0.0, 60.0),
        );
    }
    // guard alcoves at the back of the wings
    let (mut fr, mut inn) = (Vec::new(), Vec::new());
    let yb = y1 - 0.1 - 13.0;
    for s in [-1.0, 1.0] {
        let [f, c] = niche(cfg, s * 26.0, PH + 0.6, 15.0, 29.0, -y1 + 0.1, 13.0);
        fr.push(turn(&f, 0.0, 0.0, 180.0));
        cut.push(turn(&c, 0.0, 0.0, 180.0));
    }
    inn.push(turn(&rack(cfg, 26.0, -yb, PH + 0.5, 11.0, 4, 23.0), 0.0, 0.0, 180.0));
    inn.push(turn(
        &union(&[
            shield(cfg, -26.0, -yb, PH + 21.0, 1, 3.6),
            hull_points(&{
                let mut list = Vec::new();
                for x in [-7.0, 7.0] {
                    for [b, z] in [[-0.5, PH], [4.0, PH], [4.0, PH + 5.0], [-0.5, PH + 5.0]] {
                        list.push(v(-26.0 + x, -yb - b, z));
                    }
                }
                list
            }),
            horned_skull(cfg, -29.0, -yb - 2.0, PH + 4.8, 1.8, 0.0, true),
            brazier(cfg, -23.6, -yb - 8.0, PH + 0.5, &mut rng, 6.0, 2.4, 5.5),
        ]),
        0.0,
        0.0,
        180.0,
    ));
    // rear arch: stepped ring with a horned skull on the keystone
    let ring = [[big_y - 0.05, 1.3], [big_y - 0.45, 2.5]]
        .into_iter()
        .map(|[y, g]| turn(&pointed_shape(cfg, 0.0, PH - 0.3, W, HP + 0.3, -y, -y1 + 2.0, g, None), 0.0, 0.0, 180.0))
        .collect::<Vec<_>>();
    // portcullis slot between the passage and the deck
    let c = cfg.pick(0.35, 0.45);
    let (pw, pt, yp) = (28.6, 2.6, -9.0);
    let slot = bx(-pw / 2.0 - c, pw / 2.0 + c, yp - pt / 2.0 - c, yp + pt / 2.0 + c, PH - 0.4, 90.0);
    let holes = [[-7.0, 2.0], [0.0, 2.0], [7.0, 2.0], [-3.5, 9.0], [3.5, 9.0], [-7.0, 16.0], [0.0, 16.0], [7.0, 16.0]]
        .into_iter()
        .map(|[x, y]| {
            hull_points(&{
                let mut list = Vec::new();
                for q in [-1.0, 1.0] {
                    for t in [-1.0, 1.0] {
                        for [a, z] in [[1.0, PH + 25.0], [1.0, ZD - 1.5], [1.5, ZD + 1.0]] {
                            list.push(v(x + q * a, y + t * a, z));
                        }
                    }
                }
                list
            })
        })
        .collect::<Vec<_>>();
    let gate = diff(&union(&[vec![gate], fr, ring].concat()), &[cut, vec![slot.clone()], holes.clone()].concat());
    let gate = diff(
        &(&gate + &pave(cfg, &rect(-W / 2.0, W / 2.0, -24.4, 24.4), PH, &mut rng, 5.5, 0.25)),
        &[vec![slot.clone()], cracks.iter().map(|q| crack(q, PH + 0.1, 1.3, 0.9)).collect::<Vec<_>>()].concat(),
    );
    // floors of the walks and the deck
    let walk = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            diff(
                &pave(
                    cfg,
                    &rect(
                        minmax(s * (xc + 0.4), s * (big_x - 0.05))[0],
                        minmax(s * (xc + 0.4), s * (big_x - 0.05))[1],
                        y0 + 0.4,
                        y1 - 0.3,
                    ),
                    WALK - 0.25,
                    &mut rng,
                    5.0,
                    0.25,
                ),
                &[],
            )
        })
        .collect::<Vec<_>>();
    let deck = diff(
        &pave(cfg, &rect(-xc + 0.3, xc - 0.3, YF + 5.0, y1 - 0.3), ZD - 0.25, &mut rng, 5.0, 0.25),
        &[vec![slot.clone()], holes].concat(),
    );
    // steps from the wall walk up to the deck, along the back edge
    let mut st: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        for i in 0..4 {
            st.push(bx(
                minmax(s * (xc - 0.4), s * (xc + 11.6 - 2.9 * i as f64))[0],
                minmax(s * (xc - 0.4), s * (xc + 11.6 - 2.9 * i as f64))[1],
                y1 - 9.0,
                y1 - 0.2,
                WALK - 0.3,
                WALK + 2.4 * (i as f64 + 1.0),
            ));
        }
        st.push(horn(
            cfg,
            &[
                v(s * (xc + 12.0), y1 - 9.4, WALK - 0.4),
                v(s * (xc + 12.2), y1 - 9.6, WALK + 4.0),
                v(s * (xc + 11.4), y1 - 9.4, WALK + 8.0),
            ],
            1.2,
            0.5,
            0,
            14,
            1.0,
        ));
    }
    // battlements: wings between tower and end, rear corners of the deck
    let mut par: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let [a, b] = minmax(s * 17.6, s * big_x);
        par.push(horned_parapet(cfg, a, b, y0 + 0.2, WALK, 3, 2.4, 3.2, 1.6, 0.0, 5.0, 4.0));
        par.push(bx(
            minmax(s * (xc - 2.2), s * (xc - 0.1))[0],
            minmax(s * (xc - 2.2), s * (xc - 0.1))[1],
            -5.5,
            y1 - 9.4,
            ZD - 0.3,
            ZD + 3.0,
        ));
        for yy in [-1.0, 8.5] {
            par.push(horned_merlon(cfg, s * (xc - 1.15), yy, ZD + 2.9, 6.4, 2.1, 3.6, 4.6, 90.0));
        }
    }
    par.push(bx(-xc + 0.4, xc - 0.4, y1 - 2.3, y1 - 0.2, ZD - 0.3, ZD + 3.0));
    for xx in [-10.4, 0.0, 10.4] {
        par.push(horned_merlon(cfg, xx, y1 - 1.25, ZD + 2.9, 6.6, 2.1, 3.6, 4.6, 0.0));
    }
    // windlass: two horned posts, a drum and chains down to the portcullis
    let mut wl: Vec<Manifold> = Vec::new();
    let yd = yp + 6.6;
    for s in [-1.0, 1.0] {
        wl.extend([
            hull_points(&{
                let mut list = Vec::new();
                for x in [10.4, 12.6] {
                    for [y, z] in [[yd - 2.6, ZD - 0.3], [yd + 2.6, ZD - 0.3], [yd - 1.2, ZD + 9.0], [yd + 1.2, ZD + 9.0]] {
                        list.push(v(s * x, y, z));
                    }
                }
                list
            }),
            horn(
                cfg,
                &[v(s * 11.5, yd, ZD + 8.4), v(s * 12.4, yd, ZD + 11.4), v(s * 11.6, yd, ZD + 14.6)],
                1.15,
                0.5,
                0,
                14,
                1.0,
            ),
        ]);
    }
    let zd = ZD + 6.6;
    wl.push(cyl_x(yd, zd, 1.6, -10.8, 10.8, cfg.seg(24)));
    for q in [-7.6, -4.6, 4.6, 7.6] {
        wl.push(cyl_x(yd, zd, 2.5, q - 0.6, q + 0.6, cfg.seg(24)));
    }
    // capstan spokes on the middle of the drum
    for a in [0.0_f64, 60.0, 120.0] {
        wl.push(rod(
            v(0.0, yd - 4.0 * a.to_radians().cos(), zd - 4.0 * a.to_radians().sin()),
            v(0.0, yd + 4.0 * a.to_radians().cos(), zd + 4.0 * a.to_radians().sin()),
            cfg.pick(0.6, 0.7),
            12,
        ));
    }
    // the face, chains from its horns to rings on the towers, fires in the tower chambers
    let face = diff(&devil_face(cfg), &[pointed_shape(cfg, 0.0, PH - 1.0, W - 0.02, HP + 1.0, YF + 2.6, 40.0, 0.0, None), slot]);
    let mut deco: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        deco.extend([
            iron_chain(cfg, v(s * 14.0, YF - 3.2, 66.5), v(s * 21.6, TY - 9.6, 55.6), 2.4, Some(1.35)),
            ball(cfg, s * 21.7, TY - 9.6, 55.4, 1.3, [1.0, 1.0, 1.0], 14),
        ]);
        for (k, a, z) in [(3, 0.0, 36.6), (0, 45.0 * s, 33.0), (2, -45.0 * s, 36.0)] {
            deco.push(turn(&mark(cfg, k, 2.6, -TA - 1.0, -TA + 0.6, true, None).translate(0.0, 0.0, z), s * TX, TY, a));
        }
        deco.push(flame(cfg, s * TX, TY, ZTW - 12.2, 7.5, 2.4, &mut rng, 5));
        deco.extend([
            spike(cfg, v(s * 34.0, y0 + 0.2, 17.0), v(s * 34.0, y0 - 3.0, 26.0), 1.0),
            horned_skull(cfg, s * 34.0, y0 - 1.9, 21.2, 1.8, 0.0, false),
        ]);
    }
    deco.push(
        &turn(&horned_skull(cfg, 0.0, -y1 - 0.0, 42.9, 2.5, 0.0, true), 0.0, 0.0, 180.0) ^ &bx(-9.0, 9.0, 0.0, big_y, 0.0, 90.0),
    );
    let lim = bx(-big_x, big_x, -big_y, big_y, 0.0, 200.0);
    let gate = &diff(
        &union(&[vec![gate], walk, vec![deck], st, par, wl, vec![face], deco, inn].concat()),
        &[
            dogbone_socket(cfg, [38.1, 12.7 + YS, 0.0], WALK, DOG_D, DOG_BAR, DOG_R, DOG_L),
            dogbone_socket(cfg, [-38.1, 12.7 + YS, 180.0], WALK, DOG_D, DOG_BAR, DOG_R, DOG_L),
        ],
    ) ^ &lim;
    let sp = spire(cfg);
    let mut out = vec![("gate", gate), ("portcullis", portcullis(cfg, pw, pt, yp, 13.0))];
    out.push(("spire_left", &sp.translate(-TX, TY, ZTW) ^ &lim));
    out.push(("spire_right", &sp.translate(TX, TY, ZTW) ^ &lim));
    out.push(("clip", citadel_clip(cfg, 31.6, 12.7 - 3.6)));
    let mut pieces = out;
    make_room(&mut pieces, "gate", "spire_left", 60.0, 80.0);
    make_room(&mut pieces, "gate", "spire_right", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Devil's face over the maw: lips along the arch, cheeks, flared nose, slit eyes under heavy brows, brow horns.
fn devil_face(cfg: &Cfg) -> Manifold {
    let e = |c: [f64; 3], r: [f64; 3], k: f64| add(Ellipsoid(V3(c), V3(r), M3::ID), k);
    let k = |a: [f64; 3], b: [f64; 3], ra: f64, rb: f64, q: f64| add(Cone(V3(a), V3(b), ra, rb), q);
    let y = YF;
    let mut ops = vec![add(Cuboid(v(0.0, y + 1.6, 52.5), v(14.4, 2.4, 11.0), 1.0, M3::ID), 0.0)];
    let pts = [0.0, 12.0, 24.0, 36.0, 48.0, 59.5].into_iter().map(|t| arch_point(W, PH, HP, t)).collect::<Vec<_>>();
    for s in [-1.0, 1.0] {
        let big_p = [
            vec![[s * (W / 2.0 + 1.5), y - 0.3, 10.0]],
            pts.iter()
                .copied()
                .zip([0.0, 12.0, 24.0, 36.0, 48.0, 59.5])
                .enumerate()
                .map(|(i, ([x, z], t))| {
                    [s * (x + 1.5 * f64::to_radians(t).cos()), y - 0.6 - 0.25 * i as f64, z + 1.5 * f64::to_radians(t).sin()]
                })
                .collect::<Vec<_>>(),
        ]
        .concat();
        // lips
        for (i, (p, q)) in big_p.windows(2).map(|w| (w[0], w[1])).enumerate() {
            ops.push(k(p, q, 1.5 + 0.1 * i as f64, 1.6 + 0.1 * i as f64, 0.5));
        }
        // cheeks
        ops.extend([e([s * 9.4, y - 0.6, 46.4], [4.6, 3.0, 4.2], 0.9), e([s * 11.0, y, 40.5], [3.4, 2.4, 5.0], 0.9)]);
        // fold beside the snarl
        ops.push(k([s * 4.6, y - 2.0, 43.4], [s * 10.6, y - 1.6, 37.5], 1.0, 0.8, 0.5));
        // nose wings
        ops.push(e([s * 2.7, y - 3.6, 47.0], [2.1, 2.0, 1.8], 0.6));
        // brows
        ops.extend([
            k([s * 1.6, y - 3.8, 53.4], [s * 6.6, y - 3.4, 56.4], 1.7, 1.9, 0.7),
            k([s * 6.6, y - 3.4, 56.4], [s * 12.4, y - 1.8, 61.2], 1.9, 1.2, 0.7),
        ]);
        // lower lids
        ops.push(e([s * 6.8, y - 1.4, 49.8], [3.6, 1.6, 1.1], 0.4));
        // temples
        ops.push(k([s * 13.2, y - 0.6, 44.0], [s * 13.6, y - 0.4, 57.0], 1.6, 1.2, 0.6));
    }
    // nose bridge and crest
    ops.extend([
        k([0.0, y - 2.0, 54.0], [0.0, y - 4.6, 47.4], 1.4, 2.0, 0.7),
        k([0.0, y - 1.8, 55.0], [0.0, y - 0.6, 63.0], 1.3, 1.0, 0.6),
    ]);
    // frown
    for q in [-1.0, 1.0] {
        ops.push(k([q * 1.2, y - 2.6, 57.2 + 0.3 * q.abs()], [q * 4.6, y - 1.7, 60.4], 0.6, 0.5, 0.4));
    }
    // nostrils
    for s in [-1.0, 1.0] {
        ops.push(sub(Ellipsoid(v(s * 2.4, y - 5.6, 46.2), v(0.95, 1.6, 0.8), M3::ID), 0.3));
    }
    // sockets
    for s in [-1.0, 1.0] {
        ops.push(sub(Ellipsoid(v(s * 6.6, y - 3.4, 52.2), v(3.1, 2.3, 1.55), M3::ID), 0.4));
    }
    let m = rock(cfg, &ops, cfg.pick(0.25, 0.3));
    let mut out = vec![m];
    for s in [-1.0, 1.0] {
        let eye = ball(cfg, s * 6.4, y - 0.8, 52.2, 1.95, [1.25, 0.9, 0.85], 24);
        let slit = hull_points(&{
            let mut list = Vec::new();
            for q in [2.0, 4.0] {
                for [a, z] in [[-0.35, 0.0], [0.35, 0.0], [0.0, 1.3], [0.0, -1.3]] {
                    list.push(v(s * 6.4 + a, y - q, 52.2 + z));
                }
            }
            list
        });
        out.push(diff(&eye, &[slit]));
        out.push(horn(
            cfg,
            &[
                v(s * 9.4, y - 0.6, 60.0),
                v(s * 12.6, y - 2.6, 64.5),
                v(s * 14.0, y - 3.4, 71.0),
                v(s * 11.6, y - 2.6, 77.5),
                v(s * 8.4, y - 1.6, 81.5),
            ],
            3.0,
            0.6,
            8,
            22,
            1.0,
        ));
        out.push(horn(
            cfg,
            &[v(s * 4.6, y + 0.4, 62.0), v(s * 5.4, y - 0.8, 65.4), v(s * 5.0, y - 1.0, 69.0), v(s * 3.8, y - 0.6, 72.0)],
            1.7,
            0.55,
            3,
            16,
            1.0,
        ));
        // fangs of the upper jaw, the second pair as canines
        for [t, l] in [[20.0, 4.6], [31.0, 9.0], [41.0, 5.0], [50.0, 3.6]] {
            let [x, z] = arch_point(W, PH, HP, t);
            out.push(fang(cfg, s * (x + 0.5), y + 0.6, z + 0.8, l, 1.25 + 0.06 * l, [-s * 0.6, -0.5], false));
        }
        // tusks of the lower jaw
        out.push(horn(
            cfg,
            &[
                v(s * 15.3, y + 0.2, PH - 0.3),
                v(s * 16.1, y - 2.2, PH + 4.0),
                v(s * 15.7, y - 3.0, PH + 9.5),
                v(s * 14.4, y - 2.2, PH + 14.5),
            ],
            2.0,
            0.5,
            3,
            18,
            1.0,
        ));
    }
    union(&out)
}

/// Removable spire of a gate tower with its octagonal plug, at the origin with its seat at z = 0.
fn spire(cfg: &Cfg) -> Manifold {
    let p = octagon(0.0, 0.0, -3.0, 0.01, TA - 2.4 - CLEAR, None);
    union(&[
        horned_spire(cfg, 0.0, 0.0, 0.0, TA + 0.9, 30.0, 0.6, 8, 5),
        diff(&p, &[octagon(0.0, 0.0, -3.01, 1.8, 5.2, Some(0.4))]),
    ])
}

fn portcullis(cfg: &Cfg, pw: f64, pt: f64, yp: f64, up: f64) -> Manifold {
    let b = cfg.pick(1.6, 1.8);
    let (z0, h) = (PH + up, 44.0);
    let mut out: Vec<Manifold> = Vec::new();
    let xs = linspace(-pw / 2.0 + b / 2.0, pw / 2.0 - b / 2.0, 7).collect::<Vec<_>>();
    for x in xs.iter().copied() {
        out.extend([
            bx(x - b / 2.0, x + b / 2.0, yp - pt / 2.0, yp + pt / 2.0, z0 + 3.4, z0 + h),
            hull_points(&{
                let mut list = Vec::new();
                for s in [-1.0, 1.0] {
                    for t in [-1.0, 1.0] {
                        for [q, w, z] in [[b / 2.0, pt / 2.0, z0 + 3.41], [b / 2.0 + 0.4, pt / 2.0, z0 + 2.6], [0.4, 0.45, z0]] {
                            list.push(v(x + s * q, yp + t * w, z));
                        }
                    }
                }
                list
            }),
        ]);
    }
    for z in linspace(z0 + 5.4, z0 + h - 1.0, 8) {
        out.push(bx(-pw / 2.0, pw / 2.0, yp - pt / 2.0 + 0.6, yp + pt / 2.0 - 0.6, z - b / 2.0, z + b / 2.0));
        for x in (0..xs.len() - 1).map(|i| (xs[i] + xs[i + 1]) / 2.0) {
            for q in [-1.0, 1.0] {
                out.push(ball(cfg, x, yp + q * (pt / 2.0 - 0.55), z, 0.75, [1.0, 0.9, 1.0], 14));
            }
        }
    }
    out.push(bx(-pw / 2.0, pw / 2.0, yp - pt / 2.0, yp + pt / 2.0, z0 + h - 2.0, z0 + h + 0.8));
    let out = vec![&union(&out) ^ &bx(-pw / 2.0, pw / 2.0, yp - pt / 2.0, yp + pt / 2.0, 0.0, 200.0)];
    union(&out)
}
