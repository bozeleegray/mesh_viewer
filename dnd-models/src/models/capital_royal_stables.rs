//! Royal Capital (#209): Royal Stables (`capital_royal_stables`, #227).
//!
//! The palace stables and carriage house, 3x2 squares (76.2 x 50.8 mm), two prints:
//!
//! ```text
//! stables - flagstone plate with a cobbled apron and a dressed-ashlar stable block (72 x 38 mm,
//!           34 mm to the wall top, quoins). On the right, arched carriage doors (16 x 30 mm, both
//!           plank leaves standing open) on a carriage bay holding a closed coach: a paneled body
//!           on a rounded belly with glazed-window recesses, a door panel and a roof rail, a
//!           raised driver's box with a footboard, coach lamps, four spoked wheels on axles and a
//!           draught pole resting on the floor. On the left, the stalls along the back wall: three
//!           loose boxes behind half-height plank partitions with round-topped posts, each with a
//!           manger on a 45-degree cove and a heap of hay, a saddle on a wall rack and feed sacks.
//!           A stable door and two barred windows on the left half of the front, windows on the
//!           sides and back. Outside on the apron: a stone water trough and a hitching post with
//!           a ring.
//! roof    - removable 45-degree slate gable roof with stone gables and, astride the ridge, a
//!           louvred cupola under a lead pyramid cap carrying a weathervane (an arrow over the
//!           four compass arms on a ball).
//! ```
//!
//! Frame: front = -Y, z up; everything inside 76.2 x 50.8 mm.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::capital::{ashlar_face, faced_shell, plate, FACES, ZG};
use crate::kits::village::{
    arange, bx, cone, cyl, cyl_x, cyl_y, diff, hull, make_room, minmax, prism, prism_on, rod, sphere, union, Opening, T,
};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const HW: f64 = 34.0;
const X0: f64 = -36.0;
const X1: f64 = 36.0;
const YF: f64 = -15.0;
const YB: f64 = 23.0;
const XI0: f64 = -33.6;
const XI1: f64 = 33.6;
const YI0: f64 = -12.6;
const YI1: f64 = 20.6;
const HX: f64 = 38.1;
const HY: f64 = 25.4;
/// carriage door / coach center
const CX: f64 = 16.0;
/// right end of the stall row
const XS: f64 = -3.0;
const W: f64 = 72.0;
const DP: f64 = 38.0;
const YC: f64 = 4.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(227);
    let mut pieces = vec![("stables", stables(cfg, &mut rng)), ("roof", roof(cfg, &mut rng))];
    make_room(&mut pieces, "stables", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn ops() -> Vec<(&'static str, Vec<Opening>)> {
    vec![
        (
            "front",
            vec![
                Opening { kind: "arch_door", u: 16.0, z0: 2.0, w: 16.0, h: 30.0, shutters: true, leaf: "both", carve: false },
                Opening { kind: "door", u: -20.0, z0: 2.0, w: 8.0, h: 30.0, shutters: true, leaf: "", carve: false },
                Opening { kind: "window", u: -30.0, z0: 18.0, w: 5.0, h: 7.0, shutters: true, leaf: "", carve: false },
                Opening { kind: "window", u: -9.0, z0: 18.0, w: 5.0, h: 7.0, shutters: true, leaf: "", carve: false },
            ],
        ),
        (
            "back",
            vec![
                Opening { kind: "window", u: -26.0, z0: 20.0, w: 5.0, h: 7.0, shutters: true, leaf: "", carve: false },
                Opening { kind: "window", u: -14.0, z0: 20.0, w: 5.0, h: 7.0, shutters: true, leaf: "", carve: false },
                Opening { kind: "window", u: 2.0, z0: 20.0, w: 5.0, h: 7.0, shutters: true, leaf: "", carve: false },
                Opening { kind: "window", u: 22.0, z0: 20.0, w: 5.0, h: 7.0, shutters: true, leaf: "", carve: false },
            ],
        ),
        ("left", vec![Opening { kind: "window", u: 0.0, z0: 18.0, w: 5.0, h: 7.0, shutters: true, leaf: "", carve: false }]),
        ("right", vec![Opening { kind: "window", u: 2.0, z0: 18.0, w: 5.0, h: 7.0, shutters: true, leaf: "", carve: false }]),
    ]
}

/// Spoked wheel in the YZ plane (axle along x) resting on the floor: tyre ring, hub and
/// eight spokes.
fn wheel(cfg: &Cfg, x: f64, y: f64, r: f64, th: f64) -> Manifold {
    // sunk 0.3 mm into the floor
    let zc = ZG + r - 0.3;
    let seg = cfg.seg(48);
    let rim_w = cfg.pick(0.8, 1.1);
    let ring = &cyl_x(y, zc, r, x - th / 2.0, x + th / 2.0, seg) - &cyl_x(y, zc, r - rim_w, x - th, x + th, seg);
    let hub = cyl_x(y, zc, 1.0, x - th / 2.0 - 0.4, x + th / 2.0 + 0.4, cfg.seg(24));
    let sw = cfg.pick(0.6, 1.0);
    let mut spokes: Vec<Manifold> = Vec::new();
    for k in 0..8 {
        let a = (22.5 * k as f64).to_radians();
        // #602: spokes taper from the hub (1.6x) to the rim
        let sp = hull(&[
            bx(x - th / 2.0 + 0.1, x + th / 2.0 - 0.1, -sw * 0.8, sw * 0.8, 0.0, 0.01),
            bx(x - th / 2.0 + 0.1, x + th / 2.0 - 0.1, -sw / 2.0, sw / 2.0, r - rim_w + 0.09, r - rim_w + 0.1),
        ]);
        spokes.push(sp.rotate(a.to_degrees(), 0.0, 0.0).translate(0.0, y, zc));
    }
    union(&[vec![ring, hub], spokes].concat())
}

/// Closed coach facing out of the carriage doors (front toward -y).
fn coach(cfg: &Cfg) -> Manifold {
    let xc = CX;
    // body half width
    let hw = 4.8;
    // body length
    let (yb0, yb1) = (-3.0, 9.0);
    // rear and front wheel radii
    let (rr, rf) = (5.0, 4.0);
    // axle positions
    let (yr, yfw) = (10.5, -6.0);
    let th = cfg.pick(1.0, 1.2);
    // wheel offset from the center line
    let xw = hw + 1.6;
    let (zb0, zb1) = (ZG + 6.5, ZG + 17.0);
    // body on a rounded belly: hull of a top box and a narrower bottom bar
    let body = hull(&[
        bx(xc - hw, xc + hw, yb0, yb1, zb0 + 3.5, zb1),
        bx(xc - hw + 1.6, xc + hw - 1.6, yb0 + 1.2, yb1 - 1.2, zb0, zb0 + 0.01),
    ]);
    // window recesses and door panel on both sides, a front window
    let mut cuts: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let xs = xc + s * hw;
        cuts.push(bx(xs - 0.5, xs + 0.5, 0.4, 5.6, zb1 - 6.0, zb1 - 1.6));
        cuts.push(bx(xs - 0.4, xs + 0.4, yb0 + 0.6, yb0 + 2.2, zb1 - 6.0, zb1 - 1.6));
    }
    cuts.push(bx(xc - 3.2, xc + 3.2, yb0 - 0.5, yb0 + 0.5, zb1 - 6.0, zb1 - 1.6));
    let body = diff(&body, &cuts);
    // door crest: see the shield below (#602)
    let panel: Vec<Manifold> = Vec::new();
    let roof = bx(xc - hw - 0.6, xc + hw + 0.6, yb0 - 0.6, yb1 + 0.6, zb1, zb1 + 0.9);
    let rail = &bx(xc - hw + 0.2, xc + hw - 0.2, yb0 + 0.4, yb1 - 0.4, zb1 + 0.9, zb1 + 2.0)
        - &bx(xc - hw + 0.2 + cfg.pick(0.6, 1.0), xc + hw - 0.2 - cfg.pick(0.6, 1.0), yb0 + 1.4, yb1 - 1.4, zb1 + 1.2, zb1 + 3.0);
    // driver's box in front of the body: a seat on a sloping riser and a footboard
    let seat = hull(&[
        bx(xc - hw + 0.6, xc + hw - 0.6, yb0 - 3.4, yb0 + 0.01, zb1 - 4.0, zb1 - 2.8),
        bx(xc - hw + 0.6, xc + hw - 0.6, yb0 - 0.8, yb0 + 0.01, zb0 + 2.0, zb0 + 2.01),
    ]);
    let foot = hull(&[
        bx(xc - hw + 0.6, xc + hw - 0.6, yb0 - 6.0, yb0 - 5.0, zb0 + 1.6, zb0 + 2.6),
        bx(xc - hw + 0.6, xc + hw - 0.6, yb0 - 1.4, yb0 + 0.01, zb0 + 2.0, zb0 + 3.0),
    ]);
    let mut lamps: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let lx = xc + s * (hw + 0.4);
        lamps.push(cyl(lx, yb0 - 0.4, zb1 - 5.2, 0.8, 2.2, cfg.seg(16)));
        lamps.push(cone(lx, yb0 - 0.4, zb1 - 3.0, 1.0, 0.4, 0.6, cfg.seg(16)));
        lamps.push(bx(lx - 0.4 * s - 0.4, lx - 0.4 * s + 0.4, yb0 - 0.8, yb0 + 0.01, zb1 - 5.0, zb1 - 3.4));
    }
    // running gear: axles, wheels, perch and springs
    let ar = cfg.pick(0.7, 0.8);
    let mut gear = vec![
        cyl_x(yr, ZG + rr, ar, xc - xw - 0.6, xc + xw + 0.6, cfg.seg(16)),
        cyl_x(yfw, ZG + rf, ar, xc - xw - 0.6, xc + xw + 0.6, cfg.seg(16)),
        bx(xc - 0.8, xc + 0.8, yfw, yr, ZG + rf - 0.8, ZG + rf + 0.8),
        rod(v(xc, yfw, ZG + rf), v(xc, yr, ZG + rr), 0.8, cfg.seg(16)),
    ];
    // #602: curved C-springs (a half ring opening away from the body end) from the perch up to the belly
    let cw = cfg.pick(0.9, 1.3);
    for [yy, sg] in [[yb0 + 2.0, -1.0], [yb1 - 2.0, 1.0]] {
        let rc = (zb0 + 1.0 - (ZG + rf)) / 2.0;
        let zc = ZG + rf + rc;
        for s in [-1.0, 1.0] {
            let xs_ = xc + s * 1.4;
            let ring = &cyl_x(yy, zc, rc + cw / 2.0, xs_ - cfg.pick(0.6, 0.7), xs_ + cfg.pick(0.6, 0.7), cfg.seg(24))
                - &cyl_x(yy, zc, rc - cw / 2.0, xs_ - 1.0, xs_ + 1.0, cfg.seg(24));
            let half = &ring
                ^ &bx(xs_ - 1.0, xs_ + 1.0, minmax(yy, yy + sg * 10.0)[0], minmax(yy, yy + sg * 10.0)[1], zc - 10.0, zc + 10.0);
            gear.push(half);
        }
        gear.push(bx(xc - 2.2, xc + 2.2, yy - 0.8, yy + 0.8, ZG + rf - 0.5, ZG + rf + 1.0));
        gear.push(bx(xc - 2.2, xc + 2.2, yy - 0.8, yy + 0.8, zb0 - 0.2, zb0 + 1.2));
    }
    // #602: crest panel on each door (raised shield with a crown of three points), footman's steps
    // under the doors, and a luggage rack at the back carrying a strapped trunk
    let mut crest: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let xo = xc + s * hw;
        let [x0, x1] = minmax(xo, xo + s * cfg.pick(0.5, 0.7));
        let shield = prism(&[[1.6, zb0 + 6.4], [4.4, zb0 + 6.4], [4.4, zb0 + 4.6], [3.0, zb0 + 3.2], [1.6, zb0 + 4.6]], x0, x1);
        let [x2, x3] = minmax(xo, xo + s * cfg.pick(0.8, 1.1));
        let crown = prism(
            &[
                [1.8, zb0 + 6.39],
                [4.2, zb0 + 6.39],
                [4.2, zb0 + 7.6],
                [3.6, zb0 + 6.9],
                [3.0, zb0 + 7.8],
                [2.4, zb0 + 6.9],
                [1.8, zb0 + 7.6],
            ],
            x2,
            x3,
        );
        // FDM: a round boss (the shield's edges read thin)
        if cfg.fdm {
            crest.push(cyl_x(
                3.0,
                zb0 + 5.0,
                1.3,
                minmax(xo - s * 0.3, xo + s * 0.5)[0],
                minmax(xo - s * 0.3, xo + s * 0.5)[1],
                cfg.seg(24),
            ));
        } else {
            crest.extend([shield, crown]);
        }
        let [xs0, xs1] = minmax(xo, xo + s * 2.2);
        // step tread
        crest.push(bx(xs0, xs1, 1.6, 4.4, zb0 - 2.6, zb0 - 2.6 + cfg.pick(0.8, 1.2)));
        let hh = cfg.pick(0.4, 0.6);
        // hanger into the body
        crest.push(bx(
            minmax(xo - s * 2.0, xo + s * 0.8)[0],
            minmax(xo - s * 2.0, xo + s * 0.8)[1],
            3.0 - hh,
            3.0 + hh,
            zb0 - 2.6,
            zb0 + 3.8,
        ));
    }
    let mut rack = vec![bx(xc - hw + 0.4, xc + hw - 0.4, yb1 - 0.01, yb1 + 3.0, zb0 + 4.8 - cfg.fdm_min(0.8, 1.0), zb0 + 4.8)];
    let rk = cfg.pick(0.4, 0.6);
    for s in [-1.0, 1.0] {
        rack.push(hull(&[
            bx(xc + s * (hw - 1.0) - rk, xc + s * (hw - 1.0) + rk, yb1 - 0.01, yb1, zb0 + 1.6, zb0 + 2.4),
            bx(xc + s * (hw - 1.0) - rk, xc + s * (hw - 1.0) + rk, yb1 + 2.6, yb1 + 3.0, zb0 + 4.0, zb0 + 4.8),
        ]));
    }
    let trunk = bx(xc - hw + 1.0, xc + hw - 1.0, yb1 + 0.3, yb1 + 2.8, zb0 + 4.79, zb0 + 7.6);
    let straps = [xc - 2.0, xc + 2.0]
        .into_iter()
        .map(|x| bx(x - 0.4, x + 0.4, yb1 + 0.1, yb1 + 3.0, zb0 + 4.79, zb0 + 7.8))
        .collect::<Vec<_>>();
    gear.extend(crest);
    gear.extend(rack);
    gear.push(trunk);
    if !cfg.fdm {
        gear.extend(straps);
    }
    let wheels = [
        [-1.0, 1.0].into_iter().map(|s| wheel(cfg, xc + s * xw, yr, rr, th)).collect::<Vec<_>>(),
        [-1.0, 1.0].into_iter().map(|s| wheel(cfg, xc + s * xw, yfw, rf, th)).collect::<Vec<_>>(),
    ]
    .concat();
    // draught pole from the front axle down to the floor, with a swingletree
    let pole = rod(v(xc, yfw, ZG + rf), v(xc, yfw - 12.0, ZG + 0.8), 0.8, cfg.seg(16));
    let foot_ = bx(xc - 1.0, xc + 1.0, yfw - 13.0, yfw - 11.0, ZG - 0.01, ZG + 1.2);
    let swing = bx(xc - 3.0, xc + 3.0, yfw - 4.0, yfw - 3.0, ZG + 2.8 - 0.5, ZG + 2.8 + 0.5);
    union(&[vec![body, roof, rail, seat, foot, pole, foot_, swing], panel, lamps, gear, wheels].concat())
}

/// Heap of hay: a flattened dome with a few loose tufts.
fn hay(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, r: f64) -> Manifold {
    let mut parts = vec![sphere(r, cfg.seg(24)).scale(1.0, 0.8, 0.55).translate(x, y, z)];
    for _ in 0..4 {
        let a = rng.uniform(0.0, 2.0 * PI);
        parts.push(sphere(r * 0.45, cfg.seg(16)).scale(1.0, 1.0, 0.7).translate(
            x + a.cos() * r * 0.6,
            y + a.sin() * r * 0.5,
            z + 0.6,
        ));
    }
    &union(&parts) ^ &bx(x - 2.0 * r, x + 2.0 * r, y - 2.0 * r, y + 2.0 * r, z - 0.01, z + 5.0)
}

/// #602: the floor between the stalls and the carriage bay: a tack wall on the back wall (a peg
/// board with two bridles and a coiled lead rein, a horse collar on a peg), a harness rack, two
/// hooped buckets on the floor, and a ladder up the back wall to a hay hatch.
fn tack_bay(cfg: &Cfg) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    let (x0, x1) = (XS + 1.0, 8.0);
    let yb = YI1;
    let st = cfg.pick(0.8, 1.0);
    // peg board
    parts.push(bx(x0, x1, yb - st, yb + 0.01, ZG + 14.0, ZG + 15.2));
    let rw = cfg.pick(0.5, 1.0);
    for xp in [x0 + 1.6, x0 + 4.6] {
        parts.push(cyl_y(xp, ZG + 14.6, cfg.r_haft(0.45), yb - st - 1.4, yb - st + 0.1, 10));
        // headstall, flat on the wall
        let loop_ = &cyl_y(xp, ZG + 12.2, 1.6, yb - rw, yb + 0.01, cfg.seg(24))
            - &cyl_y(xp, ZG + 12.2, 1.6 - rw, yb - 5.0, yb + 1.0, cfg.seg(24));
        // reins
        parts.extend([loop_, bx(xp - rw / 2.0, xp + rw / 2.0, yb - rw, yb + 0.01, ZG + 6.0, ZG + 10.8)]);
    }
    let xcol = x0 + 8.0;
    parts.push(cyl_y(xcol, ZG + 14.6, cfg.r_haft(0.5), yb - st - 1.6, yb - st + 0.1, 10));
    let collar = &cyl_y(xcol, ZG + 11.6, 2.6, yb - cfg.pick(1.0, 1.2), yb + 0.01, cfg.seg(32))
        - &cyl_y(xcol, ZG + 11.6, 1.4, yb - 6.0, yb + 1.0, cfg.seg(32));
    // hame knob
    parts.push(sphere(1.0, 10).scale(1.0, 0.6, 1.0).translate(xcol, yb - 0.9, ZG + 14.2));
    parts.push(collar);
    // harness rack: a saddle-horse trestle with folded harness
    let (hx, hy) = (x0 + 3.0, 2.0);
    let legs = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(rod(v(hx + sx * 2.4, hy + sy * 1.4, ZG - 0.01), v(hx + sx * 2.2, hy, ZG + 6.0), cfg.r_haft(0.5), 10));
            }
        }
        list
    };
    let beam = bx(hx - 3.0, hx + 3.0, hy - 0.6, hy + 0.6, ZG + 5.6, ZG + 6.6);
    let mut harness = hull(&[
        bx(hx - 2.4, hx + 2.4, hy - 1.8, hy + 1.8, ZG + 6.5, ZG + 7.2),
        bx(hx - 2.0, hx + 2.0, hy - 0.8, hy + 0.8, ZG + 7.6, ZG + 7.7),
    ]);
    // FDM: a plain folded pad (the wedge's rim read thin)
    if cfg.fdm {
        harness = bx(hx - 2.4, hx + 2.4, hy - 1.8, hy + 1.8, ZG + 6.5, ZG + 7.8);
    }
    parts.extend(legs);
    parts.extend([beam, harness]);
    // buckets
    for [bx_, by] in [[x0 + 1.4, -6.0], [x0 + 4.0, -7.4]] {
        // walls 0.6-0.65 mm (FDM 0.9-1.05 mm)
        let bi = cfg.choose([0.5, 0.75], [0.2, 0.35]);
        let b = &cone(bx_, by, ZG - 0.01, 1.1, 1.4, 2.8, cfg.seg(24)) - &cone(bx_, by, ZG + 0.8, bi[0], bi[1], 3.0, cfg.seg(24));
        let hoops = [0.6, 2.0]
            .into_iter()
            .map(|z| cyl(bx_, by, ZG + z, 1.2 + 0.1 * z + cfg.pick(0.2, 0.35), cfg.pick(0.5, 0.8), cfg.seg(24)))
            .collect::<Vec<_>>();
        parts.push(b);
        if !cfg.fdm {
            parts.extend(hoops);
        }
    }
    // ladder up the back wall to a hay hatch
    let lx = x1 - 1.6;
    let ry = cfg.pick(0.5, 0.6);
    for sx in [-1.0, 1.0] {
        parts.push(rod(v(lx + sx * 1.5, yb - 4.2, ZG - 0.01), v(lx + sx * 1.5, yb - 0.6, ZG + 27.0), ry, 10));
    }
    for k in 1..9 {
        let z = ZG + 3.0 * k as f64;
        let yy = yb - 4.2 + 3.6 * (z - ZG) / 27.0;
        parts.push(cyl_x(yy, z, ry, lx - 1.6, lx + 1.6, 10));
    }
    let hf = cfg.pick(0.8, 1.0);
    let fw = cfg.pick(0.8, 1.2);
    parts.push(
        &bx(lx - 2.2 - fw, lx + 2.2 + fw, yb - hf, yb + 0.01, ZG + 25.8 - fw, ZG + 30.2 + fw)
            - &bx(lx - 2.2, lx + 2.2, yb - 2.0, yb + 1.0, ZG + 25.8, ZG + 30.2),
    );
    // hatch boards
    parts.push(bx(lx - 2.2, lx + 2.2, yb - 0.4, yb + 0.01, ZG + 25.8, ZG + 30.2));
    union(&parts)
}

/// Three loose boxes along the back wall (x from XI0 to XS) behind plank partitions.
fn stalls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // front of the partitions
    let y0 = 6.0;
    let zp = ZG + 13.0;
    let pw = cfg.pick(1.0, 1.2);
    let xs = linspace(XI0, XS, 4).collect::<Vec<_>>();
    let mut parts: Vec<Manifold> = Vec::new();
    for (k, x) in xs.iter().copied().enumerate() {
        // partition (the first box uses the end wall)
        if k > 0 {
            let part = bx(x - pw / 2.0, x + pw / 2.0, y0, YI1 + 0.01, ZG - 0.01, zp);
            let gr = arange(ZG + 3.0, zp - 1.0, 3.0)
                .into_iter()
                .map(|z| bx(x - pw, x + pw, y0 - 0.1, YI1 - 0.2, z - 0.15, z + 0.15))
                .collect::<Vec<_>>();
            let part = diff(
                &part,
                &gr.iter()
                    .map(|g| g - &bx(x - pw / 2.0 + 0.3, x + pw / 2.0 - 0.3, -100.0, 100.0, -100.0, 100.0))
                    .collect::<Vec<_>>(),
            );
            let post = bx(x - 0.9, x + 0.9, y0 - 1.8, y0 + 0.01, ZG - 0.01, zp + 2.0);
            let ball = sphere(1.1, cfg.seg(24)).translate(x, y0 - 0.9, zp + 2.8);
            parts.extend([part, post, ball]);
        }
    }
    // #602: half-doors with iron grilles across each box front (the middle one stands ajar), and a
    // horse blanket draped over each partition
    let dt = cfg.pick(1.0, 1.2);
    let gb = cfg.pick(0.5, 1.0);
    let yd = y0 - 0.9;
    for k in 0..3 {
        let (xa, xb) = (xs[k as usize] + (if k != 0 { 0.9 } else { 0.0 }), xs[(k + 1) as usize] - 0.9);
        // hinge on the left post, swung 70 degrees out
        if k == 1 {
            let ld = xb - xa;
            let door = union(
                &[
                    vec![bx(0.0, ld, -dt / 2.0, dt / 2.0, ZG + 0.4, ZG + 8.0)],
                    arange(1.6, ld - 0.5, 1.6)
                        .into_iter()
                        .filter(|&_| !cfg.fdm)
                        .map(|x| bx(x - 0.15, x + 0.15, -dt / 2.0 - 0.2, -dt / 2.0 + 0.05, ZG + 0.6, ZG + 7.8))
                        .collect::<Vec<_>>(),
                ]
                .concat(),
            );
            parts.push(door.rotate(0.0, 0.0, -70.0).translate(xa + 0.3, yd, 0.0));
            continue;
        }
        let mut door = bx(xa, xb, yd - dt / 2.0, yd + dt / 2.0, ZG + 0.4, ZG + 8.0);
        // plank joints (resin)
        if !cfg.fdm {
            door = diff(
                &door,
                &arange(xa + 1.6, xb - 0.5, 1.6)
                    .into_iter()
                    .map(|x| bx(x - 0.15, x + 0.15, yd - dt / 2.0 - 1.0, yd - dt / 2.0 + 0.2, ZG + 0.6, ZG + 7.8))
                    .collect::<Vec<_>>(),
            );
        }
        let top = bx(xa, xb, yd - dt / 2.0, yd + dt / 2.0, zp - 0.9, zp + 0.2);
        let bars = arange(xa + 1.2, xb - 0.6, 1.5)
            .into_iter()
            .map(|x| bx(x - gb / 2.0, x + gb / 2.0, yd - gb / 2.0, yd + gb / 2.0, ZG + 7.9, zp - 0.8))
            .collect::<Vec<_>>();
        parts.extend([door, top]);
        parts.extend(bars);
    }
    let bt = cfg.pick(0.6, 1.3);
    for (k, x) in [(1, xs[1]), (2, xs[2])] {
        let (yb_0, yb_1) = (9.0 + 2.0 * k as f64, 16.0 + 1.5 * k as f64);
        let drape = vec![
            bx(x - pw / 2.0 - bt, x - pw / 2.0 + 0.01, yb_0, yb_1, zp - 6.0, zp + 0.3),
            bx(x + pw / 2.0 - 0.01, x + pw / 2.0 + bt, yb_0, yb_1, zp - 6.0, zp + 0.3),
            bx(x - pw / 2.0 - bt, x + pw / 2.0 + bt, yb_0, yb_1, zp - 0.01, zp + bt),
        ];
        let hem = [-1.0, 1.0]
            .into_iter()
            .map(|sx| bx(x + sx * (pw / 2.0 + bt) - 0.4, x + sx * (pw / 2.0 + bt) + 0.4, yb_0, yb_1, zp - 6.0, zp - 5.2))
            .collect::<Vec<_>>();
        // FDM: no hem bands
        parts.extend(drape);
        if !cfg.fdm {
            parts.extend(hem);
        }
    }
    // a front rail with a gap per box, closing the row toward the carriage bay
    parts.push(bx(XS - 0.6, XS + 0.6, y0 - 1.8, YI1 + 0.01, ZG - 0.01, zp));
    for k in 0..3 {
        let (xa, xb) = (xs[k as usize], xs[(k + 1) as usize]);
        let xm = (xa + xb) / 2.0;
        // manger on the back wall: a trough on a 45-degree cove
        let zm = ZG + 8.0;
        let mg = bx(xm - 3.0, xm + 3.0, YI1 - 3.0, YI1 + 0.01, zm - 2.0, zm);
        let mg = diff(&mg, &[bx(xm - 2.3, xm + 2.3, YI1 - 2.3, YI1 - 0.6, zm - 1.4, zm + 1.0)]);
        let cove = prism(&[[YI1 + 0.01, zm - 2.0 - 3.0], [YI1 + 0.01, zm - 1.99], [YI1 - 3.0, zm - 1.99]], xm - 3.0, xm + 3.0);
        parts.extend([mg, cove, hay(cfg, xm, YI1 - 1.4, zm - 1.4, rng, 1.8)]);
        // bedding on the floor
        parts.push(hay(cfg, xm + 1.0, 11.0, ZG - 0.3, rng, 2.6));
    }
    // saddle on a wall rack and feed sacks by the stable door
    let (sx, sy) = (-20.0, YI0);
    let rack =
        prism(&[[sy - 0.01, ZG + 16.0 - 3.0], [sy - 0.01, ZG + 16.01], [sy + 3.6, ZG + 16.01]], sx - 0.8 + 6.0, sx + 0.8 + 6.0);
    let saddle = hull(&[
        bx(sx + 3.6, sx + 8.4, sy + 0.4, sy + 3.6, ZG + 16.0, ZG + 17.4),
        bx(sx + 4.6, sx + 7.4, sy + 1.0, sy + 3.0, ZG + 18.4, ZG + 18.41),
    ]);
    let flaps =
        [3.8, 7.2].into_iter().map(|s| bx(sx + s, sx + s + 1.0, sy + 0.6, sy + 3.4, ZG + 12.5, ZG + 16.2)).collect::<Vec<_>>();
    parts.extend([rack, saddle]);
    parts.extend(flaps);
    for [x, y] in [[-30.0, -9.0], [-27.0, -10.0]] {
        parts.push(hull(&[
            bx(x - 1.6, x + 1.6, y - 1.2, y + 1.2, ZG - 0.01, ZG + 0.5),
            bx(x - 1.2, x + 1.2, y - 0.9, y + 0.9, ZG + 4.8, ZG + 5.0),
        ]));
        parts.push(cyl(x, y, ZG + 4.9, 0.6, 0.9, cfg.seg(12)));
    }
    parts.push(tack_bay(cfg));
    union(&parts)
}

/// Stone water trough on the apron, with a water surface below the rim.
fn trough(x: f64, y: f64) -> Manifold {
    let t = bx(x - 6.0, x + 6.0, y - 2.2, y + 2.2, ZG - 0.4, ZG + 4.2);
    let t = diff(&t, &[bx(x - 5.0, x + 5.0, y - 1.2, y + 1.2, ZG + 3.2, ZG + 5.0)]);
    union(&[t, bx(x - 6.3, x + 6.3, y - 2.5, y + 2.5, ZG - 0.4, ZG + 0.6)])
}

fn hitching_post(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let pr = 0.9;
    let post = cyl(x, y, ZG - 0.4, pr, 10.0, cfg.seg(24));
    let cap = sphere(1.3, cfg.seg(24)).translate(x, y, ZG + 9.8);
    let rw = cfg.pick(0.5, 0.6);
    let ring = &cyl_y(x, ZG + 7.0, 1.6, y - pr - 0.2 - rw, y - pr - 0.2 + rw, cfg.seg(32))
        - &cyl_y(x, ZG + 7.0, 1.6 - 2.0 * rw, y - 3.0, y + 1.0, cfg.seg(32));
    let staple = bx(x - 0.5, x + 0.5, y - pr - 0.4, y, ZG + 8.3, ZG + 9.0);
    union(&[post, cap, ring, staple])
}

fn stables(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let tex = |l: f64, i: i64, rng: &mut Rng| ashlar_face(cfg, l, ZG, HW - 0.2, rng, i.rem_euclid(2), true);
    let shell = faced_shell(cfg, X0, X1, YF, YB, ZG - 0.4, HW, ZG, &ops(), Some(&tex), rng, &FACES, "stone");
    let floor = bx(XI0, XI1, YI0, YI1, ZG - 0.4, ZG);
    let mut parts = vec![
        plate(cfg, HX, HY, rng, 3.2),
        shell,
        floor,
        coach(cfg),
        stalls(cfg, rng),
        trough(-26.0, YF - 5.6),
        hitching_post(cfg, -9.0, YF - 5.0),
    ];
    // string course over the doors
    parts.push(bx(X0, X1, YF - 0.8, YF + 0.01, HW - 2.6, HW - 1.4));
    // #602: carved keystone at the carriage arch's crown, a horse-head roundel between the stable door
    // and the right window, and a three-step mounting block on the apron
    let ka = ZG + 30.0;
    parts.push(prism_on(
        &[[CX - 1.2, ka - 3.4], [CX + 1.2, ka - 3.4], [CX + 1.8, HW - 1.4], [CX - 1.8, HW - 1.4]],
        -(YF + 0.01),
        -(YF - 1.2),
        M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]),
        V3::splat(0.0),
    ));
    parts.push(prism_on(
        &[[CX - 0.4, ka - 2.6], [CX + 0.4, ka - 2.6], [CX + 0.6, ka - 0.4], [CX - 0.6, ka - 0.4]],
        -(YF - 1.1),
        -(YF - 1.2 - cfg.pick(0.4, 0.6)),
        M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]),
        V3::splat(0.0),
    ));
    let (rx, rz) = (-13.5, ZG + 22.0);
    parts.push(
        &cyl_y(rx, rz, 3.0, YF - 0.8, YF + 0.01, cfg.seg(40))
            - &cyl_y(rx, rz, cfg.pick(2.3, 1.9), YF - 1.0, YF - 0.4, cfg.seg(40)),
    );
    let head = vec![
        [-1.6, -2.0],
        [-0.4, -2.0],
        [-0.2, -0.6],
        [1.4, 0.2],
        [1.8, 0.8],
        [1.2, 1.2],
        [0.2, 1.0],
        [-0.4, 2.0],
        [-0.9, 1.3],
        [-1.4, 0.4],
    ];
    parts.push(prism_on(
        &head.iter().copied().map(|[u_, v_]| [rx + u_, rz + v_]).collect::<Vec<_>>(),
        -(YF - 0.4),
        -(YF - 0.4 - cfg.pick(0.6, 0.8)),
        M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]),
        V3::splat(0.0),
    ));
    let (mx, my) = (-13.0, YF - 3.0);
    for k in 0..3 {
        parts.push(bx(mx - 2.4, mx + 2.4, my - 1.8 + 1.2 * k as f64, my + 1.8, ZG - 0.4, ZG + 1.4 * (k as f64 + 1.0)));
    }
    union(&parts)
}

/// Louvred cupola astride the ridge: a base clipped to the slopes, louvred sides, a cornice,
/// a 45-degree lead pyramid and a weathervane.
fn cupola(cfg: &Cfg, hw: f64, d_: f64) -> Manifold {
    // 45-degree roof
    let tp = 1.0;
    let z_u = |y: f64| hw + (d_ / 2.0 - y.abs()) * tp;
    let r_und = z_u(0.0);
    // half width
    let a = 5.0;
    // top of the base (above the ridge roll)
    let zb = r_und + 4.0;
    let ye = d_ / 2.0 + 2.0;
    let keep = prism(&[[-ye, z_u(ye) + 0.6], [0.0, r_und + 0.6], [ye, z_u(ye) + 0.6], [ye, 500.0], [-ye, 500.0]], -60.0, 60.0);
    let base = &bx(-a, a, -a, a, z_u(a) - 1.0, zb) ^ &keep;
    let (zl0, zl1) = (zb, zb + 7.0);
    let body = bx(-a + 0.6, a - 0.6, -a + 0.6, a - 0.6, zl0 - 0.01, zl1);
    let mut louv: Vec<Manifold> = Vec::new();
    let sl = cfg.pick(0.5, 0.8);
    for z in arange(zl0 + 1.2, zl1 - 1.0, 1.4) {
        for f in 0..4 {
            let c = bx(-a + 2.0, a - 2.0, -a - 1.0, -a + 0.6 + 0.6, z, z + sl).rotate(0.0, 0.0, 90.0 * f as f64);
            louv.push(c);
        }
    }
    let body = diff(&body, &louv);
    let corner = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(bx(
                    sx * (a - 0.6) - 0.8,
                    sx * (a - 0.6) + 0.8,
                    sy * (a - 0.6) - 0.8,
                    sy * (a - 0.6) + 0.8,
                    zl0 - 0.01,
                    zl1,
                ));
            }
        }
        list
    };
    let cornice = hull(&[
        bx(-a + 0.6, a - 0.6, -a + 0.6, a - 0.6, zl1 - 0.01, zl1),
        bx(-a - 0.4, a + 0.4, -a - 0.4, a + 0.4, zl1 + 1.0, zl1 + 1.01),
    ]);
    let band = bx(-a - 0.4, a + 0.4, -a - 0.4, a + 0.4, zl1 + 1.0, zl1 + 1.8);
    let cap = hull(&[
        bx(-a - 0.4, a + 0.4, -a - 0.4, a + 0.4, zl1 + 1.79, zl1 + 1.8),
        bx(-0.4, 0.4, -0.4, 0.4, zl1 + 1.8 + a, zl1 + 1.8 + a + 0.01),
    ]);
    let zt = zl1 + 1.8 + a;
    // weathervane: spindle, ball, compass arms with ball ends, arrow
    let vr = cfg.pick(0.5, 0.6);
    let vt = cfg.pick(0.7, 1.0);
    let mut vane = vec![cyl(0.0, 0.0, zt - 1.0, vr, 10.0, cfg.seg(16)), sphere(1.1, cfg.seg(24)).translate(0.0, 0.0, zt + 0.6)];
    let za = zt + 3.6;
    vane.push(bx(-3.0, 3.0, -vr, vr, za - vr, za + vr));
    vane.push(bx(-vr, vr, -3.0, 3.0, za - vr, za + vr));
    for [x, y] in [[3.0, 0.0], [-3.0, 0.0], [0.0, 3.0], [0.0, -3.0]] {
        vane.push(sphere(0.7, cfg.seg(12)).translate(x, y, za));
    }
    let zv = zt + 7.4;
    let arrow = union(&[
        bx(-4.0, 3.0, -vt / 2.0, vt / 2.0, zv - cfg.pick(0.45, 0.55), zv + cfg.pick(0.45, 0.55)),
        hull(&[bx(3.0, 3.01, -vt / 2.0, vt / 2.0, zv - 1.6, zv + 1.6), bx(5.6, 5.61, -vt / 2.0, vt / 2.0, zv - 0.2, zv + 0.2)]),
        &hull(&[
            bx(-4.0, -3.99, -vt / 2.0, vt / 2.0, zv - 0.4, zv + 0.4),
            bx(-6.0, -5.99, -vt / 2.0, vt / 2.0, zv - 2.2, zv + 2.2),
        ]) - &hull(&[bx(-6.5, -6.49, -1.0, 1.0, zv - 1.0, zv + 1.0), bx(-5.0, -4.99, -1.0, 1.0, zv - 0.01, zv + 0.01)]),
    ]);
    vane.push(arrow);
    union(&[vec![base, body, cornice, band, cap], corner, vane].concat())
}

fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (r, _) = gable_roof(cfg, W, DP, HW, rng, 45.0, "slate", 1.8, 2.0, T, "stone", None, None, 3.0, None);
    union(&[r, cupola(cfg, HW, DP)]).translate(0.0, YC, 0.0)
}
