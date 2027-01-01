//! Royal Capital (#209): Noble's Manor (`capital_manor`, #221).
//!
//! A manor house behind a walled formal garden, 3x3 squares (76.2 x 76.2 mm), three prints:
//!
//! ```text
//! ground - flagstone plate. At the back, the dressed-ashlar ground story of the manor (60 x 28 mm,
//!          39 mm, quoins) with a symmetrical front: a central arched doorway between engaged
//!          columns under a coved entablature, three entrance steps, and two tall windows each
//!          side. Inside: an entrance hall with a stair climbing the back wall, partition walls
//!          with doorways, a dining room (table, six chairs, sideboard, fireplace) on the left and a
//!          drawing room (settee, low table, fireplace, bookshelves) on the right. In front, the
//!          walled formal garden: a dressed-stone wall with chamfered coping round three sides,
//!          a gate between capped piers with ball finials under a wrought-iron arch, gravel walks
//!          in a cross, four box-hedged parterre beds with topiary cones and balls, and at the
//!          crossing a fountain: an octagonal basin with water ripples, a pedestal bowl and a
//!          spray finial. Two stone benches face the fountain.
//! upper  - the removable upper story: ashlar on a floor slab and locating lip, a string course
//!          and cornice, matching windows over the ground ones and a balconette under the center
//!          window. Inside: floorboards, a stairwell with a railing, the master bedchamber
//!          (four-poster bed, chest, wardrobe) and a second bedchamber (bed, chest, writing table).
//! roof   - removable 45-degree slate gable roof with stone gables, three gabled dormers on the
//!          front slope and two on the back, and a chimney stack with four flues at each end.
//! ```
//!
//! Frame: front = -Y, z up; everything inside 76.2 x 76.2 mm.
use crate::geom::{linspace, modulo, v, M3, V3};
use crate::kits::capital::{
    balconette, bed, chest, column_door, cornice, cove, faced_shell, hearth, pediment, plate, ripples, shelf, stool, table,
    FACES, ZG,
};
use crate::kits::mountain::face_xf;
use crate::kits::village::{
    arange, bx, cyl, cylinder, diff, face_ops, hull, make_room, minmax, prism, prism_on, rod, sphere, union, Opening, FLOOR, T,
};
use crate::kits::village_masonry::masonry_walls;
use crate::kits::village_walls::{floorboards, gable_roof, lip_frame};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const X0: f64 = -30.0;
const X1: f64 = 30.0;
const YF: f64 = 8.0;
const YB: f64 = 36.0;
/// #608: 34 + 25 mm stories (were 39 + 26): a lower house
const TZ1: f64 = 36.0;
const W: f64 = 60.0;
const DP: f64 = 28.0;
const HX: f64 = 38.1;
const HY: f64 = 38.1;
const XI0: f64 = -27.6;
const XI1: f64 = 27.6;
const YI0: f64 = 10.4;
const YI1: f64 = 33.6;
/// hall partitions at x = +/- XP
const XP: f64 = 9.0;
/// garden wall outer x
const GW_X: f64 = 36.4;
/// garden wall front face
const GW_Y0: f64 = -36.4;
const GW_H: f64 = 11.0;
/// fountain center
const FY: f64 = -14.0;
/// fountain center
const FX: f64 = 0.0;
/// #608: 34 + 25 mm stories (were 39 + 26): a lower house
const TZ2: f64 = 61.0;
const YC: f64 = 22.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(221);
    let mut pieces = vec![("ground", ground(cfg, &mut rng)), ("upper", upper(cfg, &mut rng)), ("roof", roof(cfg, &mut rng))];
    make_room(&mut pieces, "ground", "upper", 60.0, 80.0);
    make_room(&mut pieces, "upper", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn ground_ops() -> Vec<(&'static str, Vec<Opening>)> {
    vec![
        (
            "front",
            vec![
                Opening { kind: "arch_door", u: 0.0, z0: 2.0, w: 9.0, h: 27.0, shutters: true, leaf: "", carve: false },
                Opening { kind: "window", u: -23.5, z0: 11.0, w: 5.4, h: 16.0, shutters: true, leaf: "", carve: false },
                Opening { kind: "window", u: -12.0, z0: 11.0, w: 5.4, h: 16.0, shutters: true, leaf: "", carve: false },
                Opening { kind: "window", u: 12.0, z0: 11.0, w: 5.4, h: 16.0, shutters: true, leaf: "", carve: false },
                Opening { kind: "window", u: 23.5, z0: 11.0, w: 5.4, h: 16.0, shutters: true, leaf: "", carve: false },
            ],
        ),
        (
            "back",
            vec![
                Opening { kind: "window", u: -18.0, z0: 11.0, w: 5.4, h: 13.0, shutters: true, leaf: "", carve: false },
                Opening { kind: "window", u: 18.0, z0: 11.0, w: 5.4, h: 13.0, shutters: true, leaf: "", carve: false },
            ],
        ),
        ("left", vec![Opening { kind: "window", u: 0.0, z0: 11.0, w: 5.4, h: 13.0, shutters: true, leaf: "", carve: false }]),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 11.0, w: 5.4, h: 13.0, shutters: true, leaf: "", carve: false }]),
    ]
}

fn partitions() -> Manifold {
    let pw = 1.2;
    let mut parts: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let x = s * XP;
        let p = bx(x - pw / 2.0, x + pw / 2.0, YI0 - 0.01, YI1 + 0.01, ZG - 0.01, TZ1 - 0.6);
        let p = diff(&p, &[bx(x - 2.0, x + 2.0, YI0 + 3.0, YI0 + 10.0, ZG, ZG + 24.0)]);
        parts.push(p);
    }
    union(&parts)
}

/// Stair in the hall rising along the back wall toward +x into the upper stairwell.
fn stair_hall(cfg: &Cfg) -> Manifold {
    let (y0, y1) = (YI1 - 5.0, YI1 + 0.01);
    let (xs, xe) = (-XP + 1.0, XP + 0.01);
    let n = 11;
    let rise = (TZ1 - ZG) / n as f64;
    let run = (xe - xs) / n as f64;
    let mut parts =
        (0..n).map(|k| bx(xs + k as f64 * run, xe, y0, y1, ZG - 0.01, ZG + (k as f64 + 1.0) * rise)).collect::<Vec<_>>();
    let hr = cfg.pick(0.55, 0.6);
    parts.push(bx(xs - 1.0, xs + 0.4, y0 - 0.4, y0 + 1.0, ZG - 0.01, ZG + rise + 7.0));
    parts.push(sphere(1.0, cfg.seg(16)).translate(xs - 0.3, y0 + 0.3, ZG + rise + 7.6));
    parts.push(rod(v(xs - 0.3, y0 + 0.3, ZG + rise + 7.0), v(xe - 3.0, y0 + 0.3, TZ1 - 1.0), hr, cfg.seg(12)));
    for k in (2..n - 1).step_by(3) {
        parts.push(cyl(xs + (k as f64 + 0.5) * run, y0 + 0.3, ZG + (k as f64 + 1.0) * rise - 0.01, hr, 6.6, cfg.seg(12)));
    }
    union(&parts)
}

/// Dining chair: seat, four legs filled to a block, and a back on the side away from `face`
/// (+1: sitter faces +y).
fn chair(cfg: &Cfg, x: f64, y: f64, z: f64, face: f64) -> Manifold {
    let s = cfg.pick(1.0, 1.2);
    let seat = bx(x - 1.3, x + 1.3, y - 1.3, y + 1.3, z - 0.01, z + 3.0);
    let yb = y - face * 1.3;
    let back = bx(x - 1.3, x + 1.3, yb.min(yb - face * s), yb.max(yb - face * s), z + 2.99, z + 6.0);
    union(&[seat, back])
}

fn rooms(cfg: &Cfg) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    // dining room (left): table, six chairs, sideboard, fireplace on the end wall
    let xd = (XI0 + -XP) / 2.0;
    parts.push(table(cfg, xd, 22.0, ZG, 10.0, 5.0, 6.4));
    for dx in [-3.2, 0.0, 3.2] {
        parts.push(chair(cfg, xd + dx, 18.0, ZG, 1.0));
        parts.push(chair(cfg, xd + dx, 26.0, ZG, -1.0));
    }
    parts.push(bx(xd - 5.0, xd + 5.0, YI1 - 3.0, YI1 + 0.01, ZG - 0.01, ZG + 7.0));
    parts.push(bx(xd - 5.4, xd + 5.4, YI1 - 3.4, YI1 + 0.01, ZG + 7.0, ZG + 7.0 + cfg.fdm_min(0.8, 1.0)));
    parts.push(hearth(cfg, 0.0, 0.0, ZG, 1.0).rotate(0.0, 0.0, 90.0).translate(XI0, 18.0, 0.0));
    // drawing room (right): settee, low table, fireplace, bookshelves
    let xr = (XI1 + XP) / 2.0;
    let settee = union(&[
        bx(xr - 6.0, xr + 6.0, 24.0, 27.0, ZG - 0.01, ZG + 3.6),
        bx(xr - 6.0, xr + 6.0, 26.0, 27.6, ZG - 0.01, ZG + 7.0),
        bx(xr - 6.0, xr - 4.8, 24.0, 27.6, ZG - 0.01, ZG + 5.2),
        bx(xr + 4.8, xr + 6.0, 24.0, 27.6, ZG - 0.01, ZG + 5.2),
    ]);
    parts.push(settee);
    parts.push(table(cfg, xr, 19.0, ZG, 7.0, 4.0, 3.6));
    parts.push(hearth(cfg, 0.0, 0.0, ZG, 1.0).rotate(0.0, 0.0, -90.0).translate(XI1, 20.0, 0.0));
    for z in [ZG + 10.0, ZG + 16.0, ZG + 22.0] {
        parts.push(shelf(XP + 1.0, XI1 - 1.0, YI1, z, 2.0, 1.0));
        let bw = cfg.pick(1.0, 1.4);
        // books
        for x in arange(XP + 2.0, XI1 - 2.0, bw + 0.4) {
            parts.push(bx(x, x + bw, YI1 - 1.8, YI1, z + 0.99, z + 1.0 + 2.2 + 0.4 * modulo(x * 7.0, 1.0)));
        }
    }
    union(&parts)
}

/// Two broad entrance steps before the door.
fn steps() -> Manifold {
    union(&[bx(-7.5, 7.5, YF - 3.4, YF + 0.01, ZG - 0.4, ZG + 0.4), bx(-6.0, 6.0, YF - 1.7, YF + 0.01, ZG - 0.4, ZG + 0.8)])
}

/// #608: two paneled door leaves standing open inward against the hall, hinged at the reveal.
fn door_leaves(cfg: &Cfg) -> Manifold {
    let lt = cfg.pick(0.8, 1.1);
    let mut parts: Vec<Manifold> = Vec::new();
    let hw = 4.5;
    for s in [-1.0, 1.0] {
        let leaf = bx(0.0, hw - 0.2, 0.0, lt, ZG + 0.1, ZG + 24.0);
        let pan = [[ZG + 2.0, ZG + 11.0], [ZG + 13.0, ZG + 22.0]]
            .into_iter()
            .map(|[z0, z1]| bx(0.8, hw - 1.0, -0.3, 0.05, z0, z1))
            .collect::<Vec<_>>();
        let lf = union(&[vec![leaf], pan].concat());
        let lf = if s > 0.0 { lf.rotate(0.0, 0.0, 90.0) } else { lf.mirror([1.0, 0.0, 0.0]).rotate(0.0, 0.0, -90.0) };
        parts.push(lf.translate(s * (hw + lt + 0.05), YF + T - 0.2, 0.0));
    }
    union(&parts)
}

fn coping(x0: f64, x1: f64, y0: f64, y1: f64, z: f64) -> Manifold {
    let o = 0.5;
    union(&[
        hull(&[bx(x0, x1, y0, y1, z - 0.01, z), bx(x0 - o, x1 + o, y0 - o, y1 + o, z + o, z + o + 0.01)]),
        bx(x0 - o, x1 + o, y0 - o, y1 + o, z + o, z + 1.3),
    ])
}

fn garden_wall(cfg: &Cfg) -> Manifold {
    let t = 1.8;
    // gate half width
    let gx = 5.0;
    let runs = vec![
        [-GW_X, -gx, GW_Y0, GW_Y0 + t],
        [gx, GW_X, GW_Y0, GW_Y0 + t],
        [-GW_X, -GW_X + t, GW_Y0, YF + 0.5],
        [GW_X - t, GW_X, GW_Y0, YF + 0.5],
    ];
    let mut parts: Vec<Manifold> = Vec::new();
    for [x0, x1, y0, y1] in runs.iter().copied() {
        let w = bx(x0, x1, y0, y1, ZG - 0.4, GW_H);
        let jg = cfg.pick(0.3, 0.55);
        let mut cuts: Vec<Manifold> = Vec::new();
        // coursing lines on both faces
        for z in arange(ZG + 2.6, GW_H - 0.5, 2.6) {
            cuts.push(
                &bx(x0 - 1.0, x1 + 1.0, y0 - 1.0, y1 + 1.0, z - jg / 2.0, z + jg / 2.0)
                    - &bx(x0 + 0.3, x1 - 0.3, y0 + 0.3, y1 - 0.3, z - 1.0, z + 1.0),
            );
        }
        parts.extend([diff(&w, &cuts), coping(x0, x1, y0, y1, GW_H)]);
    }
    // gate piers, ball finials and a wrought-iron arch
    // the caps stand out over the piers
    let ct = cfg.fdm_min(0.6, 1.0);
    for s in [-1.0, 1.0] {
        let px = s * (gx + 1.8);
        parts.push(bx(px - 1.8, px + 1.8, GW_Y0 - 0.6, GW_Y0 + t + 0.6, ZG - 0.4, GW_H + 4.0));
        parts.push(hull(&[
            bx(px - 2.2, px + 2.2, GW_Y0 - 1.0, GW_Y0 + t + 1.0, GW_H + 4.6 - ct, GW_H + 4.6),
            bx(px - 1.0, px + 1.0, GW_Y0 + 0.1, GW_Y0 + t - 0.1, GW_H + 5.4, GW_H + 5.41),
        ]));
        parts.push(sphere(1.4, cfg.seg(24)).translate(px, GW_Y0 + t / 2.0, GW_H + 6.6));
    }
    let ar = cfg.pick(0.5, 0.6);
    let yc = GW_Y0 + t / 2.0;
    let za = GW_H + 6.0;
    let pts = linspace(0.0, PI, 9).map(|a| [gx * a.cos(), za + 6.0 * a.sin()]).collect::<Vec<_>>();
    for ([xa, za_], [xb, zb]) in pts.windows(2).map(|w| (w[0], w[1])) {
        parts.push(rod(v(xa, yc, za_), v(xb, yc, zb), ar, cfg.seg(12)));
    }
    for s in [-1.0, 1.0] {
        parts.push(rod(v(s * gx, yc, GW_H + 1.0), v(s * gx, yc, za + 0.1), ar, cfg.seg(12)));
    }
    parts.push(sphere(0.9, cfg.seg(16)).translate(0.0, yc, za + 6.6));
    // #608: piers along the runs with urns on their caps, and a wrought-iron gate standing open
    let urn = |x: f64, y: f64, z: f64| -> Manifold {
        let sg = cfg.seg(20);
        union(&[
            cyl(x, y, z - 0.01, 0.9, 0.6, sg),
            cyl(x, y, z + 0.55, cfg.pick(0.45, 0.65), 0.6, sg),
            sphere(1.1, sg).scale(1.0, 1.0, 0.9).translate(x, y, z + 1.9),
            cyl(x, y, z + 2.6, 1.0, 0.5, sg),
        ])
    };
    let pier_pts = [[-29.0, -18.0, 18.0, 29.0].into_iter().map(|x| [x, GW_Y0 + t / 2.0]).collect::<Vec<_>>(), {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for y in [-22.0, -6.0] {
                list.push([sx * (GW_X - t / 2.0), y]);
            }
        }
        list
    }]
    .concat();
    for [x, y] in pier_pts.iter().copied() {
        parts.push(bx(x - 1.4, x + 1.4, y - 1.4, y + 1.4, ZG - 0.4, GW_H + 1.6));
        parts.push(bx(x - 1.8, x + 1.8, y - 1.8, y + 1.8, GW_H + 2.2 - ct, GW_H + 2.2));
        parts.push(urn(x, y, GW_H + 2.2));
    }
    let gb = cfg.pick(0.5, 1.0);
    for s in [-1.0, 1.0] {
        let lw = gx - 0.3;
        let mut leaf =
            [ZG + 1.0, ZG + 4.5, GW_H + 1.4].into_iter().map(|z| bx(0.0, lw, -gb / 2.0, gb / 2.0, z, z + gb)).collect::<Vec<_>>();
        for x in arange(0.2 + gb / 2.0, lw, cfg.pick(1.2, 1.8)) {
            leaf.push(bx(x - gb / 2.0, x + gb / 2.0, -gb / 2.0, gb / 2.0, ZG + 1.0, GW_H + 2.4));
        }
        for x in arange(0.2 + gb / 2.0, lw, cfg.pick(1.2, 1.8)) {
            leaf.push(sphere(gb * 0.9, 10).translate(x, 0.0, GW_H + 2.6));
        }
        let lf = union(&leaf);
        let lf = if s < 0.0 { lf.rotate(0.0, 0.0, 70.0) } else { lf.mirror([1.0, 0.0, 0.0]).rotate(0.0, 0.0, -70.0) };
        parts.push(lf.translate(s * (gx + 0.05) * 1.0 - s * 0.0, yc, 0.0));
    }
    union(&parts)
}

/// Clipped box hedge with a rounded top.
fn hedge(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, h: f64) -> Manifold {
    let w = (x1 - x0).min(y1 - y0);
    let r = w / 2.0;
    let body = bx(x0, x1, y0, y1, ZG - 0.2, ZG + h - r);
    let top: Manifold;
    if x1 - x0 > y1 - y0 {
        top = cylinder(x1 - x0, r, r, cfg.seg(16)).rotate(0.0, 90.0, 0.0).translate(x0, (y0 + y1) / 2.0, ZG + h - r);
    } else {
        top = cylinder(y1 - y0, r, r, cfg.seg(16)).rotate(-90.0, 0.0, 0.0).translate((x0 + x1) / 2.0, y0, ZG + h - r);
    }
    union(&[body, top])
}

/// Four box-hedged beds round the fountain crossing, a topiary cone at each bed's outer corner
/// and a clipped ball at the inner one; gravel walks are the plain plate between them.
fn parterre(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    // hedge width
    let hw = 1.6;
    // half width of the cross walks
    let walk = 4.0;
    let (xa, xb) = (walk, GW_X - 1.8 - 2.6);
    // back beds
    let (ya0, yb0) = (FY + walk, YF - 3.6);
    // front beds
    let (ya1, yb1) = (GW_Y0 + 1.8 + 2.6, FY - walk);
    for s in [-1.0, 1.0] {
        for [y0, y1] in [[ya0, yb0], [ya1, yb1]] {
            let [x0, x1] = minmax(s * xa, s * xb);
            // hedge frame, trimmed round the fountain basin at the inner corner
            let frame = vec![
                hedge(cfg, x0, x1, y0, y0 + hw, 2.6),
                hedge(cfg, x0, x1, y1 - hw, y1, 2.6),
                hedge(cfg, x0, x0 + hw, y0, y1, 2.6),
                hedge(cfg, x1 - hw, x1, y0, y1, 2.6),
            ];
            let fr = diff(&union(&frame), &[cyl(FX, FY, ZG - 1.0, 9.5, 10.0, cfg.seg(48))]);
            parts.push(fr);
            // bed soil, raised a touch, with planting dots
            let bz = cfg.pick(0.6, 1.1);
            let bed = bx(x0 + hw, x1 - hw, y0 + hw, y1 - hw, ZG - 0.2, ZG + bz);
            let bed = diff(&bed, &[cyl(FX, FY, ZG - 1.0, 9.5, 10.0, cfg.seg(48))]);
            parts.push(bed);
            // planting dots: resin only
            for _ in 0..if cfg.fdm { 0 } else { 10 } {
                let (x, y) = (rng.uniform(x0 + hw + 1.0, x1 - hw - 1.0), rng.uniform(y0 + hw + 1.0, y1 - hw - 1.0));
                if (x - FX).hypot(y - FY) > 10.5 {
                    parts.push(sphere(0.6, 10).scale(1.0, 1.0, 0.8).translate(x, y, ZG + bz));
                }
            }
            // #608: a knot pattern of low clipped box across the bed (a diamond and a cross), and gravel
            // stipple on the walks (resin)
            let kr = cfg.pick(0.55, 0.7);
            let (bx0, bx1, by0, by1) = (x0 + hw, x1 - hw, y0 + hw, y1 - hw);
            let (mx, my) = ((bx0 + bx1) / 2.0, (by0 + by1) / 2.0);
            let knot = vec![
                rod(v(mx, by0, ZG + bz), v(bx1, my, ZG + bz), kr, 8),
                rod(v(bx1, my, ZG + bz), v(mx, by1, ZG + bz), kr, 8),
                rod(v(mx, by1, ZG + bz), v(bx0, my, ZG + bz), kr, 8),
                rod(v(bx0, my, ZG + bz), v(mx, by0, ZG + bz), kr, 8),
                rod(v(mx, by0, ZG + bz), v(mx, by1, ZG + bz), kr, 8),
                rod(v(bx0, my, ZG + bz), v(bx1, my, ZG + bz), kr, 8),
            ];
            parts.push(diff(&union(&knot), &[cyl(FX, FY, ZG - 1.0, 9.5, 10.0, cfg.seg(48))]));
            // topiary cone at the outer corner, ball at the inner corner
            let (cx_o, cy_o) = (if s > 0.0 { x1 - 2.6 } else { x0 + 2.6 }, if y0 > FY { y1 - 2.6 } else { y0 + 2.6 });
            parts.push(cyl(cx_o, cy_o, ZG + 0.5, 0.8, 1.2, cfg.seg(16)));
            parts.push(cylinder(6.5, 2.0, 0.3, cfg.seg(24)).translate(cx_o, cy_o, ZG + 1.6));
            let (cx_i, cy_i) = (if s > 0.0 { x0 + 3.0 } else { x1 - 3.0 }, if y0 > FY { y0 + 3.0 } else { y1 - 3.0 });
            if (cx_i - FX).hypot(cy_i - FY) > 11.5 {
                parts.push(cyl(cx_i, cy_i, ZG + 0.5, 0.7, 1.4, cfg.seg(16)));
                parts.push(sphere(1.8, cfg.seg(24)).translate(cx_i, cy_i, ZG + 3.4));
            }
        }
    }
    if !cfg.fdm {
        // gravel stipple on the cross walks
        for _ in 0..160 {
            let x: f64;
            let y: f64;
            if rng.unit() < 0.5 {
                x = rng.uniform(-walk + 0.6, walk - 0.6);
                y = rng.uniform(GW_Y0 + 2.4, YF - 4.0);
            } else {
                x = rng.uniform(-GW_X + 2.4, GW_X - 2.4);
                y = rng.uniform(FY - walk + 0.6, FY + walk - 0.6);
            }
            if (x - FX).hypot(y - FY) > 8.6 {
                parts.push(sphere(0.3, 6).scale(1.0, 1.0, 0.6).translate(x, y, ZG));
            }
        }
    }
    union(&parts)
}

/// Octagonal basin with rippled water, a pedestal bowl and a spray finial.
fn fountain(cfg: &Cfg) -> Manifold {
    let r = 7.5;
    let seg8 = 8;
    let zb = ZG + 3.0;
    let basin = cylinder(zb - ZG + 0.4, r, r, seg8).rotate(0.0, 0.0, 22.5).translate(FX, FY, ZG - 0.4);
    let inner = cylinder(5.0, r - 1.4, r - 1.4, seg8).rotate(0.0, 0.0, 22.5).translate(FX, FY, zb - 1.0);
    let cap = cylinder(0.8, r + 0.4, r + 0.4, seg8).rotate(0.0, 0.0, 22.5).translate(FX, FY, zb - 0.01);
    let cap = &cap - &cylinder(5.0, r - 1.4, r - 1.4, seg8).rotate(0.0, 0.0, 22.5).translate(FX, FY, zb - 1.0);
    let water_z = zb - 1.0;
    let basin = diff(&basin, &[inner, ripples(cfg, FX, FY, water_z, 2.2, r - 1.6, None, &[])]);
    let seg = cfg.seg(48);
    let ped = union(&[cyl(FX, FY, water_z - 0.01, 1.4, 6.0, seg), cyl(FX, FY, water_z - 0.01, 2.0, 1.0, seg)]);
    let zl = water_z + 8.4;
    let depth = 2.6;
    let bowl = cylinder(depth, 1.4, 4.0, seg).translate(FX, FY, zl - 1.0 - depth);
    let rim = cyl(FX, FY, zl - 1.0, 4.4, 1.0, seg);
    let bowl = &union(&[bowl, rim]) - &cyl(FX, FY, zl - 0.8, cfg.pick(3.2, 2.8), 5.0, seg);
    let jet = union(&[
        cyl(FX, FY, zl - 1.5, 0.9, 3.0, cfg.seg(24)),
        sphere(1.3, cfg.seg(24)).translate(FX, FY, zl + 2.2),
        cylinder(1.6, 0.4, 1.6, cfg.seg(24)).translate(FX, FY, zl + 2.8),
    ]);
    union(&[basin, cap, ped, bowl, jet])
}

/// Stone bench along x: two end blocks and a seat slab with a 0.5 mm nosing.
fn bench(cx: f64, cy: f64) -> Manifold {
    let mut parts = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(cx + s * 3.0 - 0.8, cx + s * 3.0 + 0.8, cy - 1.0, cy + 1.0, ZG - 0.2, ZG + 3.0))
        .collect::<Vec<_>>();
    parts.push(bx(cx - 4.2, cx + 4.2, cy - 1.5, cy + 1.5, ZG + 3.0, ZG + 4.0));
    union(&parts)
}

fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // drafted ashlar without quoins: the stones stop 1.2 mm short of each angle, and plain
    // rusticated angle strips cover the corners (overlapping quoins left slivers in FDM)
    // #608: a rusticated ground story (deep horizontal V-bands every 3.2 mm, stopped 1.2 mm clear of
    // each opening's dressing) separates it from the ashlar upper story; it replaces the drafted ashlar
    let shell = faced_shell(cfg, X0, X1, YF, YB, ZG - 0.4, TZ1, ZG, &ground_ops(), None, rng, &FACES, "stone");
    let vb = cfg.pick(0.7, 0.9);
    let mut bands: Vec<Manifold> = Vec::new();
    for (f, l) in [("front", W), ("back", W), ("left", DP), ("right", DP)] {
        let mut g: Vec<Manifold> = Vec::new();
        for z in arange(ZG + 3.2, TZ1 - 1.0, 3.2) {
            // V groove
            g.push(hull(&[
                bx(-l / 2.0 - 1.0, l / 2.0 + 1.0, -1.0, -0.99, z - vb, z + vb),
                bx(-l / 2.0 - 1.0, l / 2.0 + 1.0, 0.0, cfg.pick(0.45, 0.5), z - 0.05, z + 0.05),
            ]));
        }
        let mut clr = face_ops(&ground_ops(), f)
            .to_vec()
            .into_iter()
            .map(|o| bx(o.u - o.w / 2.0 - 2.8, o.u + o.w / 2.0 + 2.8, -3.0, 3.0, o.z0 - 2.4, o.z0 + o.h + 2.8))
            .collect::<Vec<_>>();
        if f == "front" {
            // the column door surround
            clr.push(bx(-10.2, 10.2, -3.0, 3.0, ZG - 1.0, TZ1 + 1.0));
        }
        bands.push(face_xf(&diff(&union(&g), &clr), f, X0, X1, YF, YB));
    }
    let shell = diff(&shell, &bands);
    let angles = {
        let mut list = Vec::new();
        for x in [X0 + 1.2, X1 - 1.2] {
            for y in [YF + 1.2, YB - 1.2] {
                list.push(bx(x - 1.6, x + 1.6, y - 1.6, y + 1.6, ZG - 0.4, TZ1));
            }
        }
        list
    };
    let shell = union(&[vec![shell], angles].concat());
    let parts = vec![
        plate(cfg, HX, HY, rng, 4.0),
        shell,
        bx(XI0, XI1, YI0, YI1, ZG - 0.4, ZG),
        partitions(),
        stair_hall(cfg),
        rooms(cfg),
        steps(),
        face_xf(&column_door(cfg, 0.0, ZG, 30.5), "front", X0, X1, YF, YB),
        door_leaves(cfg),
        garden_wall(cfg),
        parterre(cfg, rng),
        fountain(cfg),
        bench(-14.0, FY - 0.5),
        bench(14.0, FY - 0.5),
    ];
    union(&parts)
}

fn four_poster(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64) -> Manifold {
    let pr = cfg.pick(0.6, 0.7);
    let mut parts = vec![bed(x0, x1, y0, y1, z)];
    for x in [x0 + pr, x1 - pr] {
        for y in [y0 + pr, y1 - pr] {
            parts.push(bx(x - pr, x + pr, y - pr, y + pr, z - 0.4, z + 13.0));
        }
    }
    parts.push(&bx(x0, x1, y0, y1, z + 12.6, z + 13.8) - &bx(x0 + 1.2, x1 - 1.2, y0 + 1.2, y1 - 1.2, z, z + 20.0));
    union(&parts)
}

fn upper(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let h = TZ2 - TZ1;
    let faces = vec![
        (
            "front",
            [-23.5, -12.0, 12.0, 23.5, 0.0]
                .into_iter()
                .map(|u_| Opening { kind: "window", u: u_, z0: 7.0, w: 5.4, h: 12.0, ..Opening::default() })
                .collect::<Vec<_>>(),
        ),
        (
            "back",
            [-18.0, 18.0]
                .into_iter()
                .map(|u_| Opening { kind: "window", u: u_, z0: 7.0, w: 5.4, h: 12.0, ..Opening::default() })
                .collect::<Vec<_>>(),
        ),
        ("left", vec![Opening { kind: "window", u: 0.0, z0: 7.0, w: 5.4, h: 12.0, ..Opening::default() }]),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 7.0, w: 5.4, h: 12.0, ..Opening::default() }]),
    ];
    let w = masonry_walls(cfg, W, DP, h, &faces, rng, T, FLOOR, 0.0).translate(0.0, YC, TZ1);
    let zf = TZ1 + FLOOR;
    let well = bx(XP - 8.0, XP + 0.3, YI1 - 5.3, YI1 + 0.01, TZ1 - 1.0, zf + 0.01);
    let w = diff(&w, &[floorboards(W, DP, FLOOR, T, 3.0).translate(0.0, YC, TZ1), well]);
    let lip = lip_frame(W, DP, TZ1 + 0.01, 3.01, T, 1.6, 0.0).translate(0.0, YC, 0.0);
    let lip = diff(&lip, &[bx(XP - 8.5, XP + 3.0, YI1 - 6.0, YI1 + 3.0, TZ1 - 5.0, TZ1 + 1.0)]);
    let mut parts = vec![w, lip];
    let pr = cfg.pick(0.6, 0.7);
    let yr = YI1 - 5.8;
    for x in linspace(XP - 8.0, XP, 4) {
        parts.push(bx(x - pr, x + pr, yr - pr, yr + pr, zf - 0.01, zf + 6.0));
    }
    parts.push(bx(XP - 8.6, XP + 0.6, yr - 0.7, yr + 0.7, zf + 5.0, zf + 6.2));
    for (f, l) in [("front", W), ("back", W), ("left", DP), ("right", DP)] {
        parts.push(face_xf(&cornice(-l / 2.0, l / 2.0, TZ2, 1.2, 1.4), f, X0, X1, YF, YB));
        let sc = &bx(-l / 2.0, l / 2.0, -0.8, 0.3, TZ1 + 1.6, TZ1 + 2.8) + &cove(-l / 2.0, l / 2.0, TZ1 + 1.6, 0.8);
        parts.push(face_xf(&sc, f, X0, X1, YF, YB));
    }
    parts.push(face_xf(&balconette(cfg, 0.0, TZ1 + 6.0), "front", X0, X1, YF, YB));
    // #608: architraves and pediments over the upper windows
    let af = cfg.pick(0.9, 1.2);
    for &(f, ref ops) in &faces {
        for o in ops {
            let (u_, z0, ww, hh) = (o.u, TZ1 + o.z0, o.w, o.h);
            let arch = &bx(u_ - ww / 2.0 - af, u_ + ww / 2.0 + af, -0.6, 0.3, z0 - 0.2, z0 + hh + af)
                - &bx(u_ - ww / 2.0, u_ + ww / 2.0, -1.0, 1.0, z0 - 1.0, z0 + hh);
            parts.push(face_xf(&union(&[arch, pediment(u_, z0 + hh + af, ww + 2.0 * af + 1.2)]), f, X0, X1, YF, YB));
        }
    }
    // partitions: hall/landing in the middle
    for s in [-1.0, 1.0] {
        let x = s * (XP + 2.0);
        let p = bx(x - 0.6, x + 0.6, YI0 - 0.01, YI1 + 0.01, zf - 0.01, TZ2 - 0.6);
        parts.push(diff(&p, &[bx(x - 2.0, x + 2.0, YI0 + 3.0, YI0 + 10.0, zf, zf + 20.0)]));
    }
    parts.push(four_poster(cfg, -24.0, -14.0, 22.0, YI1, zf));
    parts.push(chest(cfg, -24.0, -18.0, 17.0, 20.0, zf, 3.2));
    // wardrobe
    parts.push(bx(XI0, XI0 + 3.4, YI0 + 1.0, YI0 + 8.0, zf - 0.01, zf + 13.0));
    parts.push(bed(16.0, 24.0, 24.0, YI1, zf));
    parts.push(chest(cfg, 16.0, 21.0, 20.0, 23.0, zf, 3.2));
    parts.push(table(cfg, 23.0, 13.5, zf, 6.0, 3.6, 6.4));
    parts.push(stool(cfg, 19.0, 13.5, zf, 4.5));
    union(&parts)
}

/// Small gabled dormer on the front (-y) slope of the 45-degree roof (ridge along x, shell depth
/// DP): cheeks clipped to the slope, a gable under the ridge, a recessed window with one mullion
/// and a sill. Roof-local, centerd on x = e.
fn dormer(cfg: &Cfg, e: f64, hw: f64) -> Manifold {
    let half = DP / 2.0;
    let yf = -(half - 1.2);
    let keep = prism(&[[-half - 3.0, hw - 3.0], [0.0, hw + half], [0.0, hw + 80.0], [-half - 3.0, hw + 80.0]], -60.0, 60.0);
    let zt = hw + 10.0;
    let body = &bx(e - 3.2, e + 3.2, yf, -2.0, hw + 1.0, zt) ^ &keep;
    let xz = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]);
    // blunt eaves on the dormer roof
    let ev = cfg.pick(0.8, 1.2);
    let gable = prism_on(
        &[[e - 3.8, zt - 0.01], [e + 3.8, zt - 0.01], [e + 3.8, zt + ev], [e, zt + ev + 3.8], [e - 3.8, zt + ev]],
        2.0,
        -yf + 0.6,
        xz,
        V3::splat(0.0),
    );
    let rec = bx(e - 1.9, e + 1.9, yf - 1.0, yf + 1.0, hw + 5.6, zt - 1.0);
    let m = cfg.pick(0.5, 0.5);
    let bar = bx(e - m, e + m, yf - 0.2, yf + 1.1, hw + 5.6, zt - 1.0);
    let sill = bx(e - 2.6, e + 2.6, yf - 0.8, yf + 0.01, hw + 5.0, hw + 5.7);
    union(&[diff(&union(&[body, gable]), &[rec]), bar, sill])
}

/// Stone chimney stack of four flues: a shaft with banded courses, an oversailing cap and four
/// pots.
fn chimney_stack(cfg: &Cfg, cx: f64, cy: f64, z0: f64, z1: f64) -> Manifold {
    let (hx, hy) = (3.6, 2.6);
    let shaft = bx(cx - hx, cx + hx, cy - hy, cy + hy, z0, z1);
    let g = cfg.pick(0.3, 0.5);
    let bands = arange(z0 + 4.0, z1 - 1.5, 2.4)
        .into_iter()
        .map(|z| {
            &bx(cx - hx - 1.0, cx + hx + 1.0, cy - hy - 1.0, cy + hy + 1.0, z, z + g)
                - &bx(cx - hx + 0.3, cx + hx - 0.3, cy - hy + 0.3, cy + hy - 0.3, z - 1.0, z + 1.0)
        })
        .collect::<Vec<_>>();
    let shaft = diff(&shaft, &bands);
    let cap = hull(&[
        bx(cx - hx, cx + hx, cy - hy, cy + hy, z1 - 0.01, z1),
        bx(cx - hx - 0.6, cx + hx + 0.6, cy - hy - 0.6, cy + hy + 0.6, z1 + 0.6, z1 + 0.61),
    ]);
    let cap = union(&[cap, bx(cx - hx - 0.6, cx + hx + 0.6, cy - hy - 0.6, cy + hy + 0.6, z1 + 0.6, z1 + 1.4)]);
    let mut pots: Vec<Manifold> = Vec::new();
    for dx in [-2.0, 2.0] {
        for dy in [-1.2, 1.2] {
            let p = cyl(cx + dx, cy + dy, z1 + 1.39, 0.95, 2.4, cfg.seg(16));
            pots.push(if cfg.fdm { p.clone() } else { &p - &cyl(cx + dx, cy + dy, z1 + 2.4, 0.45, 2.0, cfg.seg(12)) });
        }
    }
    union(&[vec![shaft, cap], pots].concat())
}

fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (r, info) = gable_roof(cfg, W, DP, TZ2, rng, 45.0, "slate", 1.6, 2.0, T, "stone", None, None, 3.0, None);
    let mut dorm = [-18.0, 18.0].into_iter().map(|e| dormer(cfg, e, TZ2)).collect::<Vec<_>>();
    for e in [-10.0, 10.0] {
        dorm.push(dormer(cfg, e, TZ2).mirror([0.0, 1.0, 0.0]));
    }
    let top = info.ridge_top + 5.0;
    let stacks =
        [-1.0, 1.0].into_iter().map(|s| chimney_stack(cfg, s * (W / 2.0 - T - 4.4), 0.0, TZ2 - 3.0, top)).collect::<Vec<_>>();
    // #608: a pedimented center gable on the front slope over the center bay: a triangular front
    // with a raking cornice and an oculus, running back into the slope (the center dormer moves aside)
    let xz = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]);
    let (yf, pw, ph) = (-DP / 2.0 - 1.6, 10.5, 9.0);
    // blunt ends
    let ped = prism_on(
        &[[-pw, TZ2], [pw, TZ2], [pw, TZ2 + 1.4], [0.0, TZ2 + ph], [-pw, TZ2 + 1.4]],
        -(yf + 9.0),
        -yf,
        xz,
        V3::splat(0.0),
    );
    let rake = &prism_on(
        &[[-pw - 0.8, TZ2 - 0.01], [pw + 0.8, TZ2 - 0.01], [pw + 0.8, TZ2 + 1.6], [0.0, TZ2 + ph + 0.9], [-pw - 0.8, TZ2 + 1.6]],
        -(yf + 1.0),
        -(yf - 0.8),
        xz,
        V3::splat(0.0),
    ) - &prism_on(
        &[[-pw + 1.0, TZ2 + 1.0], [pw - 1.0, TZ2 + 1.0], [0.0, TZ2 + ph - 1.2]],
        -(yf + 2.0),
        -(yf - 1.0),
        xz,
        V3::splat(0.0),
    );
    let [ro, ri] = cfg.choose([1.9, 1.2], [2.1, 1.1]);
    let ocu = &cylinder(1.2, ro, ro, cfg.seg(32)).rotate(90.0, 0.0, 0.0).translate(0.0, yf + 0.2, TZ2 + 4.0)
        - &cylinder(2.0, ri, ri, cfg.seg(32)).rotate(90.0, 0.0, 0.0).translate(0.0, yf + 0.4, TZ2 + 4.0);
    union(&[vec![r, ped, rake, ocu], dorm, stacks].concat()).translate(0.0, YC, 0.0)
}
