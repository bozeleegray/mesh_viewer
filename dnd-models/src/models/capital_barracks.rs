//! Royal Capital (#209): City Barracks (`capital_barracks`, #220).
//!
//! A garrison barracks with its drill yard, 3x2 squares, two prints:
//!
//!     barracks - flagstone plate (76.2 x 50.8 mm). On the left, a dressed-ashlar barracks block
//!                (48 x 40 mm, 38 mm high) with an arched, iron-bound entrance (plank leaf standing
//!                open), a wall-mounted weapon rack of spears and round shields left of the door, a
//!                free-standing sword rack on the apron in front of the open leaf, and a crested banner
//!                over the rack. Barred windows on the back and sides; a side doorway opens onto the
//!                yard. Inside, the bunk room: three two-tier bunks along the back wall (mattresses,
//!                pillows, folded blankets, the upper berths carried on 45-degree back boards), a
//!                footlocker before each bunk, a stone hearth with a mantel on the left wall, and a
//!                mess table between two benches.
//!                On the right, the drill yard: a sanded yard behind an L-shaped run of dressed-stone
//!                drill-yard wall (back and right, chamfered coping, a capped gate pier at the open
//!                end), a straw practice dummy on a post with raised arms, a plain pell post, and an
//!                archery butt with target rings on a raking back leg.
//!     roof     - removable 40-degree slate gable roof with stone gables and a chimney over the hearth,
//!                on the kit's locating lip.
//!
//! Frame: front = -Y, z up; everything inside 76.2 x 50.8 mm.
use crate::geom::{linspace, v};
use crate::kits::capital::{ashlar, banner};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::village::{
    bounds, bx, cone, cyl, cyl_y, cylinder, diff, hull, on_face, rod, sphere, union, Opening, CLEAR, FLOOR, T,
};
use crate::kits::village_masonry::masonry_walls;
use crate::kits::village_walls::{floor_flags, gable_roof};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// barracks block center
const BX: f64 = -12.0;
/// barracks block center
const DY: f64 = 2.0;
const W: f64 = 48.0;
const DP: f64 = 40.0;
const HW: f64 = 38.0;
/// plate half extents (38.1 x 25.4)
const HX: f64 = 38.1;
/// plate half extents (38.1 x 25.4)
const HY: f64 = 25.4;
const ZG: f64 = 2.0;
/// -36 .. 12
const X1: f64 = 12.0;
/// right yard wall x range
const RW0: f64 = 34.7;
/// front end of the right yard wall
const RWY0: f64 = -12.0;
/// inner y -15.6 .. 19.6
const YI1: f64 = 19.6;
/// -36 .. 12
const X0: f64 = -36.0;
/// -18 .. 22
const YF: f64 = -18.0;
/// inner x -33.6 .. 9.6
const XI0: f64 = -33.6;
/// inner y -15.6 .. 19.6
const YI0: f64 = -15.6;
/// right yard wall x range
const RW1: f64 = 37.1;
/// -18 .. 22
const YB: f64 = 22.0;
/// yard wall top (under the coping)
const ZW: f64 = 16.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 220;
    let mut rng = Rng::new(seed as u64);
    let door = Opening { kind: "arch_door", u: 0.0, z0: FLOOR, w: 12.0, h: 30.0, leaf: "right", ..Opening::default() };
    let win_b = [-14.0, 0.0, 14.0]
        .into_iter()
        .map(|u_| Opening { kind: "window", u: u_, z0: 23.0, w: 4.6, h: 6.0, ..Opening::default() })
        .collect::<Vec<_>>();
    let win_l = vec![Opening { kind: "window", u: 9.0, z0: 18.0, w: 4.6, h: 7.0, ..Opening::default() }];
    let side_door = Opening { kind: "door", u: -6.0, z0: FLOOR, w: 10.0, h: 29.0, ..Opening::default() };
    let win_r = vec![Opening { kind: "window", u: 10.0, z0: 21.0, w: 4.6, h: 6.0, ..Opening::default() }];
    let faces = vec![("front", vec![door]), ("back", win_b), ("left", win_l), ("right", [vec![side_door], win_r].concat())];
    let body = barracks_place(&masonry_walls(cfg, W, DP, HW, &faces, &mut rng, T, FLOOR, 0.0));
    let plate = hull(&[bx(-HX, HX, -HY, HY, 0.0, ZG - 0.6), bx(-HX + 0.6, HX - 0.6, -HY + 0.6, HY - 0.6, ZG - 0.01, ZG)]);
    // sanded yard: no flag joints
    let yard = bx(X1, RW0, RWY0 - 4.0, YI1, -1.0, 10.0);
    let plate = diff(
        &plate,
        &flag_joints(
            cfg,
            -HX + 0.8,
            HX - 0.8,
            -HY + 0.8,
            HY - 0.8,
            ZG,
            &mut rng,
            5.0,
            &[bx(X0 - 0.3, X1 + 0.3, YF - 0.3, HY, -1.0, 10.0), yard],
        ),
    );
    let shell = diff(&union(&[plate, body]), &[barracks_place(&floor_flags(W, DP, FLOOR, &mut rng, T, 4.6))]);
    let mut parts = vec![shell];
    // sand stipple in the yard
    let sr = cfg.pick(0.45, 0.6);
    // sand stipple is resin-only
    let n = if cfg.fdm { 0 } else { 60 };
    for _ in 0..n {
        let (x, y) = (rng.uniform(X1 + 1.5, RW0 - 1.5), rng.uniform(RWY0 - 3.0, YI1 - 1.5));
        parts.push(sphere(sr, 10).translate(x, y, ZG - sr * 0.3));
    }
    // bunk room
    for [x0, x1] in [[-32.8, -19.8], [-18.5, -5.5], [-4.2, 8.8]] {
        parts.push(bunk(cfg, x0, x1));
    }
    parts.extend([
        hearth(cfg),
        mess_table(cfg),
        armour_stand(cfg, -29.0, -10.5),
        cloak_pegs(cfg, -32.8, -22.0, YI0, FLOOR + 20.0),
    ]);
    // weapon racks by the entrance, crested banner over the wall rack
    parts.push(barracks_place(&on_face(&wall_rack(cfg, -21.0, -9.0), "front", W, DP)));
    parts.push(barracks_place(&on_face(&banner(cfg, -15.0, 35.0, 6.0, 11.0, cfg.pick(0.3, 0.35)), "front", W, DP)));
    parts.push(sword_rack(cfg, -2.0, 8.0, YF - 6.0, YF - 3.0));
    // drill yard
    parts.extend([
        yard_walls(cfg, &mut rng),
        practice_dummy(cfg, 24.0, 2.0),
        pell(cfg, 19.0, -6.0, &mut rng),
        archery_butt(cfg, 28.0, YI1 - 6.5),
        water_trough(cfg, RW0 - 3.2, RW0 + 0.01, -8.5, -1.0),
        weapon_stand(cfg, 17.0, 15.0),
    ]);
    let m = union(&parts);
    // chimney over the hearth (roof-local)
    let hx = -W / 2.0 + T + CLEAR + 1.6 + 2.8;
    let (roof, _) = gable_roof(
        cfg,
        W,
        DP,
        HW,
        &mut Rng::new((seed + 1) as u64),
        40.0,
        "slate",
        2.6,
        2.0,
        T,
        "stone",
        None,
        Some([hx, 8.0 - DY, 5.0]),
        3.0,
        None,
    );
    // #1051: a garrison flag on a pole at the east gable apex, a swallow-tailed pennant
    let zr = bounds(&(&roof ^ &bx(-1.0, 1.0, -0.3, 0.3, 0.0, 200.0)))[5];
    let gx = W / 2.0 - 0.6;
    let ft = cfg.pick(0.7, 1.1);
    let flag = vec![
        cyl(gx, 0.0, zr - 1.5, 0.9, 1.5, 16),
        cyl(gx, 0.0, zr - 0.1, cfg.pick(0.5, 0.65), 12.0, 12),
        sphere(0.8, 12).translate(gx, 0.0, zr + 12.2),
        hull(&[
            bx(gx + 0.3, gx + 0.31, -ft / 2.0, ft / 2.0, zr + 7.4, zr + 11.4),
            bx(gx + 6.0, gx + 6.01, -ft / 2.0, ft / 2.0, zr + 8.6, zr + 10.2),
        ]),
    ];
    let roof = union(&[vec![roof], flag].concat());
    Ok(Built { pieces: vec![("barracks", m), ("roof", barracks_place(&roof))], info: Vec::new() })
}

/// Face-local building part -> world (the block is centerd at (BX, DY)).
fn barracks_place(m: &Manifold) -> Manifold {
    m.translate(BX, DY, 0.0)
}

/// Two-tier bunk against the back wall: a lower bed on a box frame, four corner posts, an upper
/// berth whose underside is a 45-degree back board into the wall, mattresses, pillows and a folded
/// blanket at each foot.
fn bunk(cfg: &Cfg, x0: f64, x1: f64) -> Manifold {
    let (y0, y1) = (YI1 - 6.0, YI1 + 0.01);
    let pr = cfg.pick(0.6, 0.6);
    // lower frame
    let mut parts = vec![bx(x0, x1, y0, y1, FLOOR - 0.01, FLOOR + 3.0)];
    // mattress
    parts.push(bx(x0 + 0.6, x1 - 0.6, y0 + 0.5, y1, FLOOR + 2.99, FLOOR + 4.2));
    let zu = FLOOR + 12.0;
    // upper frame
    parts.push(bx(x0, x1, y0, y1, zu, zu + 1.4));
    // 45-degree back board
    parts.push(hull(&[bx(x0, x1, y0, y1, zu, zu + 0.01), bx(x0, x1, y1 - 0.01, y1, zu - 6.0, zu - 5.99)]));
    // upper mattress
    parts.push(bx(x0 + 0.6, x1 - 0.6, y0 + 0.5, y1, zu + 1.39, zu + 2.6));
    // corner posts
    for xp in [x0, x1 - 2.0 * pr] {
        for yp in [y0, y1 - 2.0 * pr - 0.01] {
            parts.push(bx(xp, xp + 2.0 * pr, yp, yp + 2.0 * pr, FLOOR - 0.01, zu + 5.0));
        }
    }
    // end rails on the upper berth
    for xp in [x0, x1 - 2.0 * pr] {
        parts.push(bx(xp, xp + 2.0 * pr, y0, y1, zu + 3.6, zu + 3.6 + cfg.pick(0.8, 1.2)));
    }
    // pillow at the head (left end), blanket folded across the foot (right end)
    for z in [FLOOR + 4.2, zu + 2.6] {
        parts.push(hull(&[
            bx(x0 + 1.2, x0 + 3.8, y0 + 1.2, y1 - 0.8, z - 0.01, z),
            bx(x0 + 1.6, x0 + 3.4, y0 + 1.6, y1 - 1.2, z + 0.9, z + 1.0),
        ]));
        parts.push(bx(x1 - 4.2, x1 - 1.0, y0 + 0.3, y1 - 0.3, z - 0.01, z + cfg.pick(0.7, 1.1)));
    }
    // footlocker before the bunk: lid band and a hasp
    let lx = (x0 + x1) / 2.0;
    let lk = bx(lx - 3.2, lx + 3.2, y0 - 3.4, y0 - 0.4, FLOOR - 0.01, FLOOR + 3.0);
    let lk = union(&[
        lk,
        bx(lx - 3.4, lx + 3.4, y0 - 3.6, y0 - 0.2, FLOOR + 2.2, FLOOR + 3.0),
        bx(lx - 0.6, lx + 0.6, y0 - 3.4 - cfg.pick(0.5, 1.0), y0 - 3.3, FLOOR + 1.0, FLOOR + 2.6),
    ]);
    parts.push(lk);
    union(&parts)
}

/// Stone hearth on the left wall with an arched firebox, a mantel on a 45-degree corbel and a
/// raised hearth stone.
fn hearth(cfg: &Cfg) -> Manifold {
    let (y0, y1) = (3.0, 13.0);
    let (xa, xb) = (XI0 - 0.01, XI0 + 3.2);
    let ch = bx(xa, xb, y0, y1, FLOOR - 0.01, 24.0);
    let fb = union(&[
        bx(xa + 1.0, xb + 1.0, y0 + 2.0, y1 - 2.0, FLOOR + 0.8, FLOOR + 6.0),
        cyl(0.0, 0.0, 0.0, 3.0, 4.0, cfg.seg(48)).rotate(0.0, 90.0, 0.0).translate(xa + 1.0, (y0 + y1) / 2.0, FLOOR + 6.0),
    ]);
    let ch = diff(&ch, &[fb]);
    let mant =
        hull(&[bx(xb - 0.01, xb + 1.4, y0 - 0.6, y1 + 0.6, 13.6, 14.6), bx(xb - 0.01, xb, y0 - 0.6, y1 + 0.6, 12.2, 12.21)]);
    let stone = bx(xb - 0.01, xb + 3.0, y0 + 1.0, y1 - 1.0, FLOOR - 0.01, FLOOR + 0.8);
    let logs = union(&[
        cyl(0.0, 0.0, 0.0, 0.9, 5.0, cfg.seg(48)).rotate(90.0, 0.0, 0.0).translate(xa + 2.4, (y0 + y1) / 2.0 + 2.5, FLOOR + 1.7),
        cyl(0.0, 0.0, 0.0, 0.9, 5.0, cfg.seg(48)).rotate(90.0, 0.0, 0.0).translate(xa + 3.6, (y0 + y1) / 2.0 + 2.5, FLOOR + 1.7),
    ]);
    union(&[ch, mant, stone, logs])
}

fn mess_table(cfg: &Cfg) -> Manifold {
    let (x0, x1, y0, y1) = (-29.0, -17.0, -5.0, -1.0);
    let top = bx(x0, x1, y0, y1, FLOOR + 6.2, FLOOR + 6.2 + cfg.pick(0.8, 1.2));
    let legs = [x0 + 1.4, x1 - 1.4]
        .into_iter()
        .map(|x| {
            hull(&[
                bx(x - 0.6, x + 0.6, y0 + 0.6, y1 - 0.6, FLOOR - 0.01, FLOOR),
                bx(x - 0.6, x + 0.6, y0 + 0.2, y1 - 0.2, FLOOR + 6.2, FLOOR + 6.21),
            ])
        })
        .collect::<Vec<_>>();
    let benches = [y0 - 2.4, y1 + 2.4]
        .into_iter()
        .map(|y| bx(x0 + 0.5, x1 - 0.5, y - 0.9, y + 0.9, FLOOR - 0.01, FLOOR + 3.8))
        .collect::<Vec<_>>();
    let mugs = [[-26.0, -0.8], [-22.5, 0.9], [-19.5, -0.6]]
        .into_iter()
        .map(|[x, dy]| cyl(x, (y0 + y1) / 2.0 + dy, FLOOR + 6.99, 0.7, 1.4, 16))
        .collect::<Vec<_>>();
    union(&[vec![top], legs, benches, mugs].concat())
}

/// #1051: an armor stand: a post on a cross foot with a shoulder bar carrying a breastplate, a
/// helmet on top and a sword belt hung from one end.
fn armour_stand(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let mut parts = vec![cyl(x, y, FLOOR - 0.01, 0.6, 16.6, 16)];
    for a in [0.0, 90.0] {
        let fw = cfg.pick(0.5, 0.65);
        parts.push(bx(-2.2, 2.2, -fw, fw, FLOOR - 0.01, FLOOR + cfg.pick(0.7, 1.2)).rotate(0.0, 0.0, a).translate(x, y, 0.0));
    }
    parts.push(bx(x - 3.2, x + 3.2, y - 0.5, y + 0.5, FLOOR + 14.0, FLOOR + 15.0));
    let plate = hull(&[
        sphere(1.0, 20).scale(2.8, 1.6, 1.2).translate(x, y, FLOOR + 13.4),
        sphere(1.0, 20).scale(2.2, 1.4, 1.0).translate(x, y, FLOOR + 9.0),
    ]);
    let helm = union(&[
        &sphere(1.8, 24).translate(x, y, FLOOR + 17.4) ^ &bx(x - 3.0, x + 3.0, y - 3.0, y + 3.0, FLOOR + 16.0, FLOOR + 20.0),
        cyl(x, y, FLOOR + 16.0, 2.2, cfg.pick(0.5, 1.0), 24),
    ]);
    let bw = cfg.pick(0.3, 0.55);
    let belt = bx(x + 2.9 - bw, x + 2.9 + bw, y - bw - 0.1, y + bw + 0.1, FLOOR + 6.0, FLOOR + 14.1);
    union(&[parts, vec![plate, helm, belt]].concat())
}

/// #1051: a peg rail on the inside of the front wall with two cloaks hanging flat against it.
fn cloak_pegs(cfg: &Cfg, x0: f64, x1: f64, y: f64, z: f64) -> Manifold {
    let st = cfg.pick(1.0, 1.2);
    let mut parts = vec![bx(x0, x1, y - 0.01, y + st, z, z + 1.2)];
    for xp in [x0 + 2.0, x1 - 2.0] {
        parts.push(cyl_y(xp, z + 0.6, 0.5, y + st - 0.1, y + st + 1.4, 10));
        parts.push(hull(&[
            bx(xp - 1.0, xp + 1.0, y - 0.01, y + 1.0, z - 0.6, z + 0.6),
            bx(xp - 2.0, xp + 2.0, y - 0.01, y + cfg.pick(0.9, 1.2), z - 12.0, z - 11.0),
        ]));
    }
    union(&parts)
}

fn spear(cfg: &Cfg, x: f64, y: f64, z0: f64, z1: f64) -> Manifold {
    let r = cfg.pick(0.45, 0.55);
    let head = cylinder(2.4, r + 0.5, 0.0, 12).translate(x, y, z1);
    union(&[cyl(x, y, z0, r, z1 - z0 + 0.01, 12), head])
}

/// Wall-mounted weapon rack, face-local on the front face: two posts, two rails, four spears
/// standing on a foot rail and two round shields hung on the wall between them.
fn wall_rack(cfg: &Cfg, u0: f64, u1: f64) -> Manifold {
    let yo = -2.6;
    let mut parts = [u0, u1 - 1.2].into_iter().map(|u_| bx(u_, u_ + 1.2, yo - 0.6, 0.3, ZG - 0.01, 21.0)).collect::<Vec<_>>();
    for z in [7.0, 18.0] {
        parts.push(bx(u0, u1, yo - 0.6, 0.3, z, z + 1.2));
    }
    // foot rail
    parts.push(bx(u0, u1, yo - 0.9, 0.3, ZG - 0.01, ZG + 1.4));
    for u_ in linspace(u0 + 2.4, u1 - 2.4, 4) {
        parts.push(spear(cfg, u_, yo + 0.2, ZG + 1.3, 22.0));
    }
    // round shields hung above the foot rail, behind the spears (bosses toward the viewer)
    for uc in [(u0 + u1) / 2.0 - 3.0, (u0 + u1) / 2.0 + 3.0] {
        let sh = cyl_y(uc, 11.5, 2.8, -1.0, 0.3, 32);
        let sh = union(&[sh, cyl_y(uc, 11.5, 0.9, -1.6, -0.9, 16)]);
        parts.push(sh);
    }
    union(&parts)
}

/// Free-standing sword rack: a sill on two trestle feet, a notched top rail on two posts and
/// four swords standing point-down in the sill.
fn sword_rack(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64) -> Manifold {
    let yc = (y0 + y1) / 2.0;
    let mut parts = vec![bx(x0, x1, yc - 1.0, yc + 1.0, ZG - 0.01, ZG + 1.6)];
    for x in [x0, x1 - 1.2] {
        parts.push(hull(&[bx(x, x + 1.2, y0, y1, ZG - 0.01, ZG + 0.4), bx(x, x + 1.2, yc - 0.6, yc + 0.6, ZG + 2.0, ZG + 2.01)]));
        parts.push(bx(x, x + 1.2, yc - 0.6, yc + 0.6, ZG - 0.01, ZG + 13.0));
    }
    let rail = bx(x0, x1, yc - 0.7, yc + 0.7, ZG + 11.0, ZG + 12.2);
    parts.push(rail);
    let bt = cfg.pick(0.6, 1.0);
    let g2 = cfg.pick(0.45, 0.6);
    for x in linspace(x0 + 2.4, x1 - 2.4, 4) {
        // blade
        // cross guard
        // grip
        // pommel
        parts.extend([
            bx(x - 0.6, x + 0.6, yc - bt / 2.0, yc + bt / 2.0, ZG + 1.5, ZG + 12.0),
            bx(x - 1.6, x + 1.6, yc - 0.5, yc + 0.5, ZG + 12.0, ZG + 12.8),
            bx(x - g2, x + g2, yc - g2, yc + g2, ZG + 12.7, ZG + 15.0),
            sphere(0.75, 16).translate(x, yc, ZG + 15.4),
        ]);
    }
    union(&parts)
}

/// Chamfered coping on a wall top: 45-degree flare 0.6 mm each side, then a ridged cap.
fn coping(x0: f64, x1: f64, y0: f64, y1: f64, z: f64) -> Manifold {
    let o = 0.6;
    union(&[
        hull(&[bx(x0, x1, y0, y1, z - 0.01, z), bx(x0 - o, x1 + o, y0 - o, y1 + o, z + o, z + o + 0.01)]),
        bx(x0 - o, x1 + o, y0 - o, y1 + o, z + o, z + 1.4),
        hull(
            &(if x1 - x0 > y1 - y0 {
                vec![
                    bx(x0 - o, x1 + o, y0 - o, y1 + o, z + 1.39, z + 1.4),
                    bx(x0, x1, (y0 + y1) / 2.0 - 0.3, (y0 + y1) / 2.0 + 0.3, z + 2.2, z + 2.21),
                ]
            } else {
                vec![
                    bx(x0 - o, x1 + o, y0 - o, y1 + o, z + 1.39, z + 1.4),
                    bx((x0 + x1) / 2.0 - 0.3, (x0 + x1) / 2.0 + 0.3, y0, y1, z + 2.2, z + 2.21),
                ]
            }),
        ),
    ])
}

/// L-shaped drill-yard wall: a back run from the barracks to the plate corner and a right run
/// to a capped gate pier, dressed ashlar on both faces.
fn yard_walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // back run
    let (bx0, bx1, by0, by1) = (X1 - 0.5, RW1, YI1, YB);
    // right run
    let (rx0, rx1, ry0, ry1) = (RW0, RW1, RWY0, YB);
    let mut parts = vec![bx(bx0, bx1, by0, by1, ZG - 0.01, ZG + ZW), bx(rx0, rx1, ry0, ry1, ZG - 0.01, ZG + ZW)];
    // ashlar on the faces (the back run's yard face, its outer face, both faces of the right run)
    parts.push(face_xf(
        &ashlar(cfg, bx1 - X1, ZG + 0.2, ZG + ZW - 0.2, rng, 3.4, [5.6, 7.4], 0.0),
        "front",
        X1,
        bx1 - T,
        by0,
        by1,
    ));
    parts.push(face_xf(&ashlar(cfg, bx1 - X1, ZG + 0.2, ZG + ZW - 0.2, rng, 3.4, [5.6, 7.4], 0.0), "back", X1, bx1, by0, by1));
    parts.push(face_xf(
        &ashlar(cfg, ry1 - ry0 - T, ZG + 0.2, ZG + ZW - 0.2, rng, 3.4, [5.6, 7.4], 0.0),
        "left",
        rx0,
        rx1,
        ry0,
        ry1 - T,
    ));
    parts.push(face_xf(&ashlar(cfg, ry1 - ry0, ZG + 0.2, ZG + ZW - 0.2, rng, 3.4, [5.6, 7.4], 0.0), "right", rx0, rx1, ry0, ry1));
    let zc = ZG + ZW;
    parts.extend([coping(bx0 + 0.6, bx1 - 0.6, by0, by1, zc), coping(rx0, rx1, ry0 + 0.6, ry1 - 0.6, zc)]);
    // gate pier at the open end: a square shaft, a 45-degree cap and a ball finial
    let (px0, px1, py0, py1) = (rx0 - 0.8, rx1, ry0 - 3.6, ry0 + 0.4);
    let pier = bx(px0, px1, py0, py1, ZG - 0.01, zc + 3.0);
    let pc = hull(&[
        bx(px0 - 0.5, px1 + 0.5 - 0.5, py0 - 0.5, py1 + 0.5, zc + 3.0, zc + 3.8),
        bx(
            (px0 + px1) / 2.0 - 0.2,
            (px0 + px1) / 2.0 + 0.2,
            (py0 + py1) / 2.0 - 0.2,
            (py0 + py1) / 2.0 + 0.2,
            zc + 6.0,
            zc + 6.01,
        ),
    ]);
    let ball = sphere(1.3, 24).translate((px0 + px1) / 2.0, (py0 + py1) / 2.0, zc + 6.8);
    parts.extend([pier, bx(px0 - 0.5, px1, py0 - 0.5, py1 + 0.5, zc + 2.2, zc + 3.01), pc, ball]);
    union(&parts)
}

/// #1051: straw practice dummy: a post on a cross foot; a straw-sack torso (a hull of a waist, a
/// chest and shoulders) bound with two cords; a shoulder bar carrying a stuffed straw arm on each side,
/// the left one strapped to a round wooden shield with a boss; a sacking head tied off at the neck.
fn practice_dummy(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let pr = 0.9;
    let mut parts = vec![cyl(x, y, ZG - 0.01, pr, 21.0, 24)];
    for a in [0.0, 90.0] {
        parts.push(
            hull(&[bx(-3.5, 3.5, -0.7, 0.7, ZG - 0.01, ZG + 0.6), bx(-1.0, 1.0, -0.6, 0.6, ZG + 2.0, ZG + 2.01)])
                .rotate(0.0, 0.0, a)
                .translate(x, y, 0.0),
        );
    }
    let torso = hull(&[
        sphere(1.0, 24).scale(1.8, 1.5, 1.0).translate(x, y, ZG + 9.6),
        sphere(1.0, 24).scale(2.6, 1.9, 1.6).translate(x, y, ZG + 13.6),
        sphere(1.0, 24).scale(3.0, 1.7, 1.0).translate(x, y, ZG + 16.2),
    ]);
    let cords = [ZG + 11.2, ZG + 14.6]
        .into_iter()
        .enumerate()
        .map(|(k, z)| sphere(1.0, 24).scale(2.5 + 0.3 * k as f64, 2.1, cfg.pick(0.35, 0.55)).translate(x, y, z))
        .collect::<Vec<_>>();
    let zs = ZG + 16.4;
    let bar = bx(x - 4.2, x + 4.2, y - 0.6, y + 0.6, zs - 0.6, zs + 0.6);
    let arms = [-1.0, 1.0]
        .into_iter()
        .map(|sx| {
            hull(&[sphere(1.0, 16).translate(x + sx * 3.9, y, zs), sphere(0.8, 16).translate(x + sx * 5.6, y - 0.6, zs - 4.6)])
        })
        .collect::<Vec<_>>();
    let sh = cyl_y(x - 5.8, zs - 3.6, 2.6, y - 1.9, y - 1.9 + cfg.pick(0.7, 1.1), 32);
    let boss = sphere(0.8, 16).scale(1.0, 0.6, 1.0).translate(x - 5.8, y - 1.9, zs - 3.6);
    let strap = bx(x - 6.4, x - 5.2, y - 1.3, y - 0.2, zs - 4.4, zs - 2.8);
    let neck = cyl(x, y, zs + 0.5, 0.9, 1.0, 16);
    let tie = cyl(x, y, zs + 1.3, 1.2, cfg.pick(0.5, 0.8), 16);
    let head = sphere(1.0, 32).scale(1.9, 1.7, 2.1).translate(x, y, zs + 3.6);
    let tuft = cone(x, y, zs + 5.5, 0.5, 0.9, 1.2, 12);
    union(
        &[parts, vec![torso, bar, sh, boss, strap, neck, tie, head], if cfg.fdm { Vec::new() } else { vec![tuft] }, cords, arms]
            .concat(),
    )
}

/// Plain pell: a squared post with sword notches, set in a square footing stone.
fn pell(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let parts = vec![
        bx(x - 2.4, x + 2.4, y - 2.4, y + 2.4, ZG - 0.01, ZG + 1.2),
        bx(x - 1.3, x + 1.3, y - 1.3, y + 1.3, ZG - 0.01, ZG + 15.0),
    ];
    let post = union(&parts);
    let gw = cfg.pick(0.35, 0.6);
    let mut nicks = [
        rng.uniform(ZG + 5.0, ZG + 13.0),
        rng.uniform(ZG + 5.0, ZG + 13.0),
        rng.uniform(ZG + 5.0, ZG + 13.0),
        rng.uniform(ZG + 5.0, ZG + 13.0),
    ]
    .into_iter()
    .map(|z| bx(x - 2.0, x + 2.0, y - 2.0, y - 1.0, z, z + gw).rotate(0.0, 0.0, 0.0))
    .collect::<Vec<_>>();
    for z in [rng.uniform(ZG + 5.0, ZG + 13.0), rng.uniform(ZG + 5.0, ZG + 13.0), rng.uniform(ZG + 5.0, ZG + 13.0)] {
        nicks.push(bx(x - 2.0, x - 1.0, y - 2.0, y + 2.0, z, z + gw));
    }
    let cap = hull(&[
        bx(x - 1.3, x + 1.3, y - 1.3, y + 1.3, ZG + 14.99, ZG + 15.0),
        bx(x - 0.2, x + 0.2, y - 0.2, y + 0.2, ZG + 16.2, ZG + 16.21),
    ]);
    union(&[diff(&post, &nicks), cap])
}

/// Straw archery butt standing on its rim: a disc with three target rings and a bull, a binding
/// band round the rim and a raking back leg.
fn archery_butt(cfg: &Cfg, x: f64, y_face: f64) -> Manifold {
    let (r, th) = (5.4, 2.4);
    let zc = ZG + r - 0.4;
    let disc = cyl_y(x, zc, r, y_face, y_face + th, 48);
    let gw = cfg.pick(0.35, 0.6);
    let rings = [1.4, 2.8, 4.1]
        .into_iter()
        .map(|rr| {
            &cyl_y(x, zc, rr + gw / 2.0, y_face - 1.0, y_face + 0.3, 48)
                - &cyl_y(x, zc, rr - gw / 2.0, y_face - 2.0, y_face + 1.0, 48)
        })
        .collect::<Vec<_>>();
    let disc = diff(&disc, &rings);
    let bull = cyl_y(x, zc, 0.8, y_face - 0.3, y_face + 0.1, 24);
    let bh = cfg.pick(0.4, 0.6);
    let band = &cyl_y(x, zc, r + 0.3, y_face + th / 2.0 - bh, y_face + th / 2.0 + bh, 48)
        - &cyl_y(x, zc, r - 0.1, y_face, y_face + th, 48);
    let leg = rod(v(x, y_face + th - 0.4, zc + 2.0), v(x, y_face + th + 5.0, ZG + 0.3), cfg.pick(0.7, 0.8), 16);
    let foot = bx(x - 1.2, x + 1.2, y_face + th + 3.8, y_face + th + 6.2, ZG - 0.01, ZG + 0.8);
    union(&[disc, bull, band, leg, foot])
}

/// #1051: a plank water trough on two trestles against the yard wall, water a little below the rim.
fn water_trough(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64) -> Manifold {
    let wt = cfg.pick(0.8, 1.2);
    let t = &bx(x0, x1, y0, y1, ZG + 2.6, ZG + 6.0) - &bx(x0 + wt, x1 - wt, y0 + wt, y1 - wt, ZG + 2.6 + wt, ZG + 7.0);
    let water = bx(x0 + wt - 0.01, x1 - wt + 0.01, y0 + wt - 0.01, y1 - wt + 0.01, ZG + 2.6 + wt - 0.01, ZG + 5.2);
    let legs = [y0 + 1.2, y1 - 1.2]
        .into_iter()
        .map(|y| bx(x0 + 0.2, x1 - 0.2, y - 0.6, y + 0.6, ZG - 0.01, ZG + 2.61))
        .collect::<Vec<_>>();
    let bucket =
        &cone(x0 - 2.2, y0 + 2.0, ZG - 0.01, 1.3, 1.6, 2.8, 20) - &cyl(x0 - 2.2, y0 + 2.0, ZG + 1.0, cfg.pick(1.1, 0.8), 3.0, 20);
    union(&[vec![t, water, bucket], legs].concat())
}

/// #1051: a stand of practice weapons: a base board with a rail on two posts, two wooden swords and
/// two quarterstaves upright in it.
fn weapon_stand(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let mut parts = vec![bx(x - 3.6, x + 3.6, y - 1.2, y + 1.2, ZG - 0.01, ZG + 1.0)];
    for xx in [x - 3.0, x + 3.0] {
        parts.push(bx(xx - 0.6, xx + 0.6, y - 0.6, y + 0.6, ZG + 0.9, ZG + 9.0));
    }
    parts.push(bx(x - 3.6, x + 3.6, y - 0.6, y + 0.6, ZG + 8.0, ZG + 8.0 + cfg.pick(0.8, 1.2)));
    let rs = cfg.pick(0.45, 0.6);
    // quarterstaves
    for xx in [x - 1.6, x + 1.6] {
        parts.push(cyl(xx, y, ZG + 0.9, rs, 14.0, 12));
    }
    // wooden swords, hilt up, with a guard (one in FDM)
    for xx in if !cfg.fdm { vec![x - 0.5, x + 0.5] } else { vec![x] } {
        parts.push(bx(xx - cfg.pick(0.35, 0.5), xx + cfg.pick(0.35, 0.5), y - 0.6, y + 0.6, ZG + 0.9, ZG + 10.5));
        parts.push(bx(
            xx - cfg.pick(0.2, 0.5),
            xx + cfg.pick(0.2, 0.5),
            y - 1.3,
            y + 1.3,
            ZG + 10.4,
            ZG + 10.4 + cfg.pick(0.6, 1.0),
        ));
        parts.push(cyl(xx, y, ZG + 10.9, cfg.pick(0.4, 0.55), 2.2, 12));
    }
    union(&parts)
}
