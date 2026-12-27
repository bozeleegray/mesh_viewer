//! Royal Capital (#209): Royal Palace Keep (`capital_palace`, #210).
//!
//! The royal keep of the capital, 4x4 squares (101.6 x 101.6 mm). Front = -Y. Seven prints:
//!
//!     base           - a flagstone plate carrying a chamfered podium and the ground story: a 68 mm
//!                      square ashlar hall, open at the top, with four round corner towers on battered
//!                      feet with string courses and blind arched windows. A six-step grand stair with
//!                      sloping balustrades, newel posts and ball finials climbs to a round-arched
//!                      entrance with an eleven-piece voussoir ring and keystone, flanked by two
//!                      engaged columns; eight arched windows with sills pierce the walls; the royal
//!                      crest (heater shield with a tower and a diamond in relief, under a crown)
//!                      is carved proud above the door. Inside, the throne room: a flagstone floor,
//!                      a carpet runner, a three-step dais with a throne (pointed back, ball finial,
//!                      armrests) and six columns with flared capitals.
//!     upper          - the removable upper story: an ashlar shell on a flagstone floor slab with a
//!                      locating lip (cut back round the towers), four tower segments with blind
//!                      windows and slits, eight arched windows with sills, a balcony door opening on
//!                      a balcony with a balustrade on a 45-degree corbel wedge, and two hanging
//!                      banners (rod, bracket pins, swallowtail plate with a tower emblem). Inside, the
//!                      royal apartment: a canopy bed and chest, a fireplace, a wardrobe, a writing desk
//!                      and chair, a round table with two chairs and a bordered rug.
//!     roof           - the removable hip roof: 45-degree eave flare and fascia, slate courses with
//!                      45-degree steps, a lead top with roll seams, four gabled dormers with mullioned
//!                      windows, and a central octagonal spire with a ball and a swallowtail flag.
//!                      A lip drops into the upper story; the roof is cut back round the towers.
//!     tower_roof_fl, - four removable conical slate roofs (capital_kit.conical_roof) with finials that
//!     tower_roof_fr,   plug into the bores in the tops of the upper tower segments.
//!     tower_roof_bl,
//!     tower_roof_br
//!
//! Frame: x across, y deep (front -Y), z up; everything stays inside 101.6 x 101.6 mm.
use crate::geom::{v, M3, V3};
use crate::kits::capital::{ashlar_face, chest, conical_roof, hearth, round_ashlar, FACES, ZG};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::village::{
    arange, bx, cone, cyl, cyl_x, cyl_y, cylinder, diff, face_ops, hull, make_room, minmax, prism, prism_on, sphere, union,
    CLEAR, FLOOR, T,
};
use crate::kits::village_walls::lip_frame;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const HX: f64 = 50.8;
const BW: f64 = 34.0;
/// feet that sit on the plate go below its flagstone joints so no joint tunnels stay
const GZ: f64 = 1.6;
const Z1: f64 = 8.0;
const Z2: f64 = 54.0;
const CORNERS: [[f64; 2]; 4] = [[-1.0, -1.0], [-1.0, 1.0], [1.0, -1.0], [1.0, 1.0]];
const TC: f64 = 36.0;
const RT: f64 = 12.5;
const Z3: f64 = 90.0;
const ZTT: f64 = 104.0;
const RB: f64 = 10.1;
const ZE: f64 = 92.8;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(210);
    let mut out = vec![("base", make_base(cfg, &mut rng)), ("upper", make_upper(cfg, &mut rng)), ("roof", make_roof(cfg))];
    for (name, [sx, sy]) in [
        ("tower_roof_fl", [-1.0, -1.0]),
        ("tower_roof_fr", [1.0, -1.0]),
        ("tower_roof_bl", [-1.0, 1.0]),
        ("tower_roof_br", [1.0, 1.0]),
    ] {
        out.push((name, conical_roof(cfg, sx * TC, sy * TC, RT, ZTT, 26.0, RB, 1.6, 3.0, 2.6)));
    }
    let mut pieces = out;
    make_room(&mut pieces, "base", "upper", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Face-local round-arched opening: straight to zs, then a semicircular head of radius w/2.
fn arch_cut(cfg: &Cfg, u: f64, w: f64, z0: f64, zs: f64, y0: f64, y1: f64) -> Manifold {
    &bx(u - w / 2.0, u + w / 2.0, y0, y1, z0, zs) + &cyl_y(u, zs, w / 2.0, y0, y1, cfg.seg(48))
}

/// Ashlar textures for the four faces (placed), with the area round each opening cleared, plus the
/// through-wall cutters. openings: {face: [(u, w, z0, zs)]}; extra_clear: {face: [face-local boxes]}.
fn wall_faces(
    cfg: &Cfg,
    zb: f64,
    zt: f64,
    rng: &mut Rng,
    openings: &[(&str, Vec<[f64; 4]>)],
    extra_clear: &[(&str, Vec<Manifold>)],
) -> [Vec<Manifold>; 2] {
    let (mut tex, mut cuts) = (Vec::new(), Vec::new());
    for (i, f) in FACES.into_iter().enumerate() {
        let t = ashlar_face(cfg, 2.0 * BW, zb, zt, rng, (i % 2) as i64, false);
        let mut clears = face_ops(&extra_clear, f).to_vec();
        let mut local_cuts: Vec<Manifold> = Vec::new();
        for [u, w, z0, zs] in face_ops(&openings, f).iter().copied() {
            clears.push(arch_cut(cfg, u, w + 2.0, z0 - 2.6, zs, -2.0, 1.0));
            local_cuts.push(arch_cut(cfg, u, w, z0, zs, -3.0, T + 1.0));
        }
        let t = diff(&t, &clears);
        tex.push(face_xf(&t, f, -BW, BW, -BW, BW));
        for c in &local_cuts {
            cuts.push(face_xf(c, f, -BW, BW, -BW, BW));
        }
    }
    [tex, cuts]
}

/// Window sill, face-local: 0.8 proud, 45-degree underside.
fn sill(u: f64, w: f64, z0: f64) -> Manifold {
    let poly = vec![[0.3, z0 - 1.6], [0.3, z0], [-0.8, z0], [-0.8, z0 - 0.8], [0.0, z0 - 1.6]];
    prism(&poly, u - w / 2.0 - 0.8, u + w / 2.0 + 0.8)
}

/// Tower ashlar for the keep: larger blocks than the kit default (fewer joints, so the 0.25 mm
/// grooves stay clear of the FDM thickness check).
fn tower_ashlar(cfg: &Cfg, cx: f64, cy: f64, r: f64, z0: f64, z1: f64, rng: &mut Rng) -> Vec<Manifold> {
    round_ashlar(cfg, cx, cy, r, z0, z1, rng, cfg.pick(3.5, 4.0), cfg.pick(7.0, 10.0))
}

/// Blind arched window recesses (1.0 deep, 3.0 wide) at the tower's two outward axis directions.
fn ring_tower_cuts(cfg: &Cfg, sx: f64, sy: f64, z0: f64, z1: f64) -> Vec<Manifold> {
    let mut cuts: Vec<Manifold> = Vec::new();
    for ang in [if sx > 0.0 { 0 } else { 180 }, if sy > 0.0 { 90 } else { 270 }] {
        let c = &bx(RT - 1.0, RT + 1.0, -1.5, 1.5, z0, z1) + &cyl_x(0.0, z1, 1.5, RT - 1.0, RT + 1.0, cfg.seg(48));
        cuts.push(c.rotate(0.0, 0.0, ang as f64).translate(sx * TC, sy * TC, 0.0));
    }
    cuts
}

fn stair(cfg: &Cfg) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    for i in 0..6 {
        parts.push(bx(-14.0, 14.0, -BW - 2.0 - (6.0 - i as f64) * 2.4, -BW - 1.0, GZ, ZG + (i as f64 + 1.0) * 1.0));
    }
    let poly = vec![[-50.4, GZ], [-33.9, GZ], [-33.9, Z1 + 4.0], [-50.4, ZG + 4.0]];
    parts.extend([prism(&poly, 14.0, 15.6), prism(&poly, -15.6, -14.0)]);
    for sx in [-1.0, 1.0] {
        let x = sx * 14.8;
        parts.push(bx(x - 1.2, x + 1.2, -50.4, -48.0, GZ, ZG + 6.0));
        parts.push(sphere(1.3, cfg.seg(24)).translate(x, -49.2, ZG + 6.0 + 0.9));
    }
    union(&parts)
}

fn entrance(cfg: &Cfg) -> Manifold {
    let zs = Z1 + 23.0;
    let ring = &cyl_y(0.0, zs, 12.0, -BW - 0.6, -BW + 0.3, cfg.seg(48)) - &cyl_y(0.0, zs, 8.0, -BW - 1.0, -BW + 1.0, cfg.seg(48));
    let ring = &ring ^ &bx(-13.0, 13.0, -BW - 1.0, -BW + 1.0, zs, zs + 13.0);
    let g = cfg.pick(0.35, 0.6);
    let gaps = (1..11)
        .map(|k| {
            bx(7.5, 12.5, -BW - 1.0, -BW + 1.0, -g / 2.0, g / 2.0)
                .rotate(0.0, -180.0 * k as f64 / 11.0, 0.0)
                .translate(0.0, 0.0, zs)
        })
        .collect::<Vec<_>>();
    let ring = diff(&ring, &gaps);
    let key = bx(-1.8, 1.8, -BW - 1.0, -BW + 0.3, Z1 + 30.5, Z1 + 36.0);
    let mut parts = vec![ring, key];
    for sx in [-1.0, 1.0] {
        let x = sx * 11.5;
        parts.push(cyl(x, -BW, Z1 - 0.01, 1.8, 34.0 + 0.01, cfg.seg(32)));
        parts.push(bx(x - 2.3, x + 2.3, -BW - 2.3, -BW + 0.3, Z1 - 0.01, Z1 + 1.2));
        parts.push(bx(x - 2.3, x + 2.3, -BW - 2.3, -BW + 0.3, Z1 + 34.0, Z1 + 35.6));
    }
    union(&parts)
}

/// Polygon (x, z) extruded along y over [y0, y1].
fn xz_prism(poly: &[[f64; 2]], y0: f64, y1: f64) -> Manifold {
    let a = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]);
    prism_on(poly, -y1, -y0, a, V3::splat(0.0))
}

/// The small three-merlon tower emblem (crest, banners): x-centerd on cx, 2.6 tall, in the xz plane.
fn mini_tower(cfg: &Cfg, cx: f64, zc: f64, y0: f64, y1: f64) -> Manifold {
    let m = cfg.pick(0.7, 1.0);
    let n = cfg.pick(0.8, 1.0);
    let w = 3.0 * m + 2.0 * n;
    let body = bx(cx - w / 2.0, cx + w / 2.0, y0, y1, zc - 1.3, zc + 1.3);
    let cuts = (0..2)
        .map(|k| {
            bx(
                cx - w / 2.0 + m + k as f64 * (m + n),
                cx - w / 2.0 + m + k as f64 * (m + n) + n,
                y0 - 1.0,
                y1 + 1.0,
                zc + 0.5,
                zc + 1.4,
            )
        })
        .collect::<Vec<_>>();
    diff(&body, &cuts)
}

fn crest(cfg: &Cfg) -> Manifold {
    let p = 0.8;
    let (ya, yb) = (-BW - p, -BW + 0.3);
    let zb = Z1 + 37.0;
    let mut right = vec![[4.5, Z2 - 3.4], [4.5, Z2 - 7.0]];
    for k in 1..8 {
        let s = k as f64 / 8.0;
        right.push([4.5 * (1.0 - s.powf(1.5)), Z2 - 7.0 - (Z2 - 7.0 - zb) * s]);
    }
    let pts = [right.clone(), vec![[0.0, zb]], right.iter().copied().rev().map(|[x, z]| [-x, z]).collect::<Vec<_>>()].concat();
    let shield = xz_prism(&pts, ya, yb);
    let (rel0, rel1) = (ya - 0.3, ya + 0.01);
    let relief = vec![
        mini_tower(cfg, 0.0, 47.3, rel0, rel1),
        xz_prism(&[[0.0, 48.9], [1.0, 49.9], [0.0, 50.9], [-1.0, 49.9]], rel0, rel1),
    ];
    let mut crown = vec![bx(-3.5, 3.5, ya, yb, Z2 - 3.8, Z2 - 2.0)];
    for cx in [-2.2, 0.0, 2.2] {
        crown.push(xz_prism(&[[cx - 0.8, Z2 - 2.1], [cx + 0.8, Z2 - 2.1], [cx, Z2 - 0.8]], ya, yb));
    }
    union(&[vec![shield], relief, crown].concat())
}

fn throne(cfg: &Cfg) -> Manifold {
    let z0 = Z1 - 0.4;
    let mut parts = vec![bx(-5.0, 5.0, -BW + T - 0.5, 19.5, z0, Z1 + 0.3)];
    for i in 0..3 {
        parts.push(bx(-12.0, 12.0, 19.0 + 2.4 * i as f64, BW - T + 0.3, z0, Z1 + 1.0 * (i as f64 + 1.0)));
    }
    parts.extend([bx(-4.0, 4.0, 25.0, 30.0, Z1 + 2.9, Z1 + 8.0), bx(-4.0, 4.0, 29.0, 31.0, Z1 + 7.9, Z1 + 22.1)]);
    for cx in [-2.7, 0.0, 2.7] {
        parts.push(xz_prism(&[[cx - 1.2, Z1 + 22.0], [cx + 1.2, Z1 + 22.0], [cx, Z1 + 24.0]], 29.0, 31.0));
    }
    parts.push(sphere(0.9, cfg.seg(24)).translate(0.0, 30.0, Z1 + 24.4));
    for sx in [-1.0, 1.0] {
        let [a, b] = minmax(sx * 3.9, sx * 4.9);
        parts.push(bx(a, b, 25.0, 30.0, Z1 + 7.9, Z1 + 11.0));
    }
    for sx in [-1.0, 1.0] {
        for y in [-16.0, 0.0, 16.0] {
            let x = sx * 16.0;
            parts.push(cyl(x, y, Z1 - 0.01, 2.0, Z2 - 2.0 - Z1 + 0.01, cfg.seg(32)));
            parts.push(bx(x - 2.5, x + 2.5, y - 2.5, y + 2.5, z0, Z1 + 1.0));
            parts.push(hull(&[
                bx(x - 2.0, x + 2.0, y - 2.0, y + 2.0, Z2 - 3.0, Z2 - 2.99),
                bx(x - 2.5, x + 2.5, y - 2.5, y + 2.5, Z2 - 2.01, Z2 - 2.0),
            ]));
        }
    }
    union(&parts)
}

fn make_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let seg = cfg.seg(96);
    let plate = hull(&[bx(-HX, HX, -HX, HX, 0.0, ZG - 0.6), bx(-HX + 0.6, HX - 0.6, -HX + 0.6, HX - 0.6, ZG - 0.01, ZG)]);
    let plate = diff(&plate, &flag_joints(cfg, -HX + 1.0, HX - 1.0, -HX + 1.0, HX - 1.0, ZG, rng, 5.0, &[]));
    let pod = hull(&[
        bx(-BW - 2.0, BW + 2.0, -BW - 2.0, BW + 2.0, GZ, Z1 - 1.0),
        bx(-BW - 1.0, BW + 1.0, -BW - 1.0, BW + 1.0, Z1 - 0.01, Z1),
    ]);
    let pod = diff(&pod, &flag_joints(cfg, -BW + T, BW - T, -BW + T, BW - T, Z1, rng, 5.0, &[]));
    let walls = &bx(-BW, BW, -BW, BW, Z1, Z2) - &bx(-BW + T, BW - T, -BW + T, BW - T, Z1, Z2 + 1.0);
    let win = |u_: f64, w: f64| [u_, w, Z1 + 14.0, Z1 + 28.0];
    let openings = vec![
        ("front", vec![win(-18.0, 7.0), win(18.0, 7.0), [0.0, 16.0, Z1, Z1 + 23.0]]),
        ("right", vec![win(-12.0, 7.0), win(12.0, 7.0)]),
        ("left", vec![win(-12.0, 7.0), win(12.0, 7.0)]),
        ("back", vec![win(-12.0, 7.0), win(12.0, 7.0)]),
    ];
    let clear_front = vec![bx(-14.5, 14.5, -2.0, 1.0, Z1 - 1.0, Z1 + 37.0), bx(-5.5, 5.5, -2.0, 1.0, Z1 + 36.0, Z2 + 1.0)];
    // the front door is cut by its own opening above; its clear box is the larger one
    let [tex, cuts] = wall_faces(cfg, Z1, Z2, rng, &openings, &vec![("front", clear_front)]);
    let walls = union(&[vec![walls], tex].concat());
    let walls = diff(&walls, &cuts);
    // the door's semicircular head: crown at Z1 + 31
    let mut parts = vec![plate, pod, walls];
    for f in FACES {
        for [u_, w, z0, _] in face_ops(&openings, f).iter().copied() {
            if w == 7.0 {
                parts.push(face_xf(&sill(u_, w + 0.8, z0), f, -BW, BW, -BW, BW));
            }
        }
    }
    for [sx, sy] in CORNERS.iter().copied() {
        let (cx, cy) = (sx * TC, sy * TC);
        let tw = cyl(cx, cy, GZ, RT, Z2 - GZ, seg);
        let tw = diff(&tw, &tower_ashlar(cfg, cx, cy, RT, Z1, Z2, rng));
        let tw = diff(&tw, &ring_tower_cuts(cfg, sx, sy, Z1 + 14.0, Z1 + 22.0));
        let foot = cyl(cx, cy, GZ, RT + 1.0, Z1 - 1.0 - GZ, seg);
        let fr = cylinder(1.0, RT + 1.0, RT, seg).translate(cx, cy, Z1 - 1.0);
        let sc = &cylinder(0.8, RT, RT + 0.8, seg).translate(cx, cy, Z2 - 2.0) + &cyl(cx, cy, Z2 - 1.2, RT + 0.8, 1.2, seg);
        parts.extend([tw, foot, fr, sc]);
    }
    parts.extend([stair(cfg), entrance(cfg), crest(cfg), throne(cfg)]);
    // door opening is cut from the wall already; stair/entrance/podium added after
    union(&parts)
}

fn balcony(cfg: &Cfg) -> Manifold {
    let zb = Z2 + FLOOR;
    let mut parts = vec![
        bx(-10.0, 10.0, -40.5, -BW + 0.5, Z2, zb),
        prism(&[[-35.2, Z2 + 0.01], [-40.5, Z2 + 0.01], [-35.2, Z2 - 5.3]], -10.0, 10.0),
    ];
    let rail = 1.2;
    let rh = cfg.pick(0.5, 0.55);
    let ztop = zb + 7.0;
    let runs = vec![[-10.0, 10.0, -40.5, -39.3], [-10.0, -8.8, -40.5, -BW + 0.5], [8.8, 10.0, -40.5, -BW + 0.5]];
    for [x0, x1, y0, y1] in runs.iter().copied() {
        parts.push(bx(x0, x1, y0, y1, zb - 0.01, zb + rail));
        parts.push(bx(x0, x1, y0, y1, ztop, ztop + rail));
        let (xc, yc) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let pts: Vec<[f64; 2]>;
        if x1 - x0 > y1 - y0 {
            let ts = arange(x0 + 1.4, x1 - 0.9, 2.0);
            pts = ts.iter().copied().map(|t| [t, yc]).collect::<Vec<_>>();
        } else {
            let ts = arange(y0 + 1.4, y1 - 0.9, 2.0);
            pts = ts.iter().copied().map(|t| [xc, t]).collect::<Vec<_>>();
        }
        for [px, py] in pts.iter().copied() {
            parts.push(cyl(px, py, zb + rail - 0.01, rh, ztop - zb - rail + 0.02, cfg.seg(16)));
        }
    }
    for sx in [-1.0, 1.0] {
        parts.push(bx(sx * 9.4 - 0.8, sx * 9.4 + 0.8, -40.5, -38.9, zb - 0.01, ztop + rail));
    }
    union(&parts)
}

fn banner(cfg: &Cfg, u_: f64) -> Manifold {
    let rr = cfg.pick(0.6, 0.6);
    let yr = -BW - 1.2;
    let zr = Z3 - 3.0;
    let bt = cfg.pick(1.0, 1.0);
    let mut parts = vec![cyl_x(yr, zr, rr, u_ - 4.0, u_ + 4.0, cfg.seg(16))];
    let bw = cfg.pick(1.2, 1.2);
    for du in [-3.0, 3.0] {
        parts.push(bx(u_ + du - bw / 2.0, u_ + du + bw / 2.0, yr - 0.6, -BW + 0.4, zr - 0.6, zr + 0.6));
    }
    let plate = bx(u_ - 3.0, u_ + 3.0, -BW - 0.6 - bt, -BW - 0.6, Z3 - 21.0, zr);
    let notch = xz_prism(&[[u_ - 1.5, Z3 - 21.1], [u_ + 1.5, Z3 - 21.1], [u_, Z3 - 18.0]], -BW - 3.0, -BW);
    let plate = &plate - &notch;
    parts.push(plate);
    parts.push(mini_tower(cfg, u_, Z3 - 12.0, -BW - 0.6 - bt - 0.4, -BW - 0.6 - bt + 0.01));
    union(&parts)
}

/// Four-poster bed against the wall y = y1: base, mattress, coverlet, pillows, headboard, turned
/// posts and a canopy frame with a valance round it.
fn canopy_bed(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, hp: f64) -> Manifold {
    let pr = cfg.pick(0.7, 0.9);
    let vt = cfg.pick(0.8, 1.2);
    // headboard
    let mut parts = vec![
        bx(x0, x1, y0, y1, z - 0.4, z + 3.0),
        bx(x0 + 0.4, x1 - 0.4, y0 + 0.4, y1 - 0.6, z + 2.99, z + 4.4),
        bx(x0, x1, y1 - 1.2, y1 + 0.01, z - 0.4, z + 9.0),
    ];
    let xm = (x0 + x1) / 2.0;
    for dx in [-2.6, 2.6] {
        parts.push(sphere(1.0, cfg.seg(16)).scale(2.2, 1.3, 0.7).translate(xm + dx, y1 - 3.0, z + 4.6));
    }
    // coverlet
    parts.push(bx(x0 + 0.2, x1 - 0.2, y0 + 0.2, y1 - 5.6, z + 4.39, z + 5.0));
    // coverlet fall at the foot
    parts.push(bx(x0 - 0.01, x1 + 0.01, y0 + 0.2, y0 + 0.2 + vt, z + 0.6, z + 4.2));
    for x in [x0 + pr, x1 - pr] {
        // back posts let 0.4 mm into the wall (a tangent post is a line contact)
        for y in [y0 + pr, y1 - pr + 0.4] {
            parts.push(cyl(x, y, z - 0.4, pr, hp + 0.4, cfg.seg(16)));
            parts.push(sphere(pr + 0.5, cfg.seg(16)).translate(x, y, z + 3.6));
        }
    }
    let zt = z + hp;
    // valance
    parts.extend([
        bx(x0, x1, y0, y0 + vt, zt - 2.6, zt),
        bx(x0, x1, y1 - vt, y1, zt - 2.6, zt),
        bx(x0, x0 + vt, y0, y1, zt - 2.6, zt),
        bx(x1 - vt, x1, y0, y1, zt - 2.6, zt),
    ]);
    let sw = cfg.pick(0.9, 1.3);
    // canopy slats
    for y in arange(y0 + 3.0, y1 - 2.0, 3.6) {
        parts.push(bx(x0 + 0.5, x1 - 0.5, y, y + sw, zt - sw, zt));
    }
    union(&parts)
}

/// High-backed chair with arms; the back on the side away from `facing` (+1 faces +y).
fn chair(cfg: &Cfg, x: f64, y: f64, z: f64, facing: f64) -> Manifold {
    let lg = cfg.pick(1.0, 1.2);
    let mut parts = vec![bx(x - 2.0, x + 2.0, y - 2.0, y + 2.0, z + 3.6, z + 4.6)];
    for dx in [-1.4, 1.4] {
        for dy in [-1.4, 1.4] {
            parts.push(bx(x + dx - lg / 2.0, x + dx + lg / 2.0, y + dy - lg / 2.0, y + dy + lg / 2.0, z - 0.4, z + 3.61));
        }
    }
    let [yb0, yb1] = minmax(y - facing * 2.0, y - facing * (2.0 - cfg.pick(1.0, 1.4)));
    parts.push(bx(x - 2.0, x + 2.0, yb0, yb1, z + 4.59, z + 11.0));
    for dx in [-1.4, 1.4] {
        parts.push(sphere(0.8, cfg.seg(16)).translate(x + dx, (yb0 + yb1) / 2.0, z + 11.4));
    }
    union(&parts)
}

/// Royal apartment on the upper floor: canopy bed and chest, fireplace, wardrobe, writing desk
/// and chair, a round table with two chairs, a bordered rug. Kept clear of the tower bores (the
/// interior corners within 12.5 mm of each tower axis) and of the balcony door.
fn apartment(cfg: &Cfg, zf: f64) -> Vec<Manifold> {
    let (yb, xi) = (BW - T, BW - T);
    let mut out = vec![canopy_bed(cfg, -6.5, 6.5, yb - 16.0, yb, zf, 20.0)];
    out.push(chest(cfg, -4.5, 4.5, yb - 19.6, yb - 16.4, zf, 3.4));
    out.push(hearth(cfg, 19.5, yb, zf, 1.0));
    // wardrobe on the west wall between the windows
    let wd = bx(-xi - 0.01, -xi + 3.6, -6.0, 6.0, zf - 0.4, zf + 18.0);
    let wd = diff(
        &wd,
        &[-6.0, 0.0].into_iter().map(|y0| bx(-xi + 3.3, -xi + 4.0, y0 + 0.8, y0 + 5.2, zf + 1.2, zf + 16.0)).collect::<Vec<_>>(),
    );
    out.extend([wd, bx(-xi - 0.01, -xi + 4.2, -6.6, 6.6, zf + 17.99, zf + 19.0)]);
    // writing desk and chair on the east wall
    let dt = cfg.pick(1.0, 1.2);
    let lg = cfg.pick(1.0, 1.2);
    let mut desk = vec![bx(xi - 5.0, xi + 0.01, -5.0, 5.0, zf + 7.0 - dt, zf + 7.0)];
    for x in [xi - 4.6, xi - 0.6 - lg + 0.6] {
        for y in [-4.6, 4.6 - lg] {
            desk.push(bx(x, x + lg, y, y + lg, zf - 0.4, zf + 7.0 - dt + 0.01));
        }
    }
    desk.extend([bx(xi - 3.6, xi - 1.0, -2.6, 0.4, zf + 6.99, zf + 7.6), cyl(xi - 2.0, 2.6, zf + 6.99, 0.6, 1.2, cfg.seg(12))]);
    out.extend(desk);
    out.push(chair(cfg, xi - 8.0, 0.0, zf, 1.0).rotate(0.0, 0.0, 0.0));
    // round table with two chairs, front-west quarter
    let (tx, ty) = (-15.0, -13.0);
    out.extend([
        cyl(tx, ty, zf - 0.4, cfg.pick(0.9, 1.1), 7.0, cfg.seg(16)),
        cyl(tx, ty, zf - 0.4, 2.4, 0.9, cfg.seg(24)),
        cyl(tx, ty, zf + 6.0, 4.2, 1.0, cfg.seg(40)),
        cone(tx, ty, zf + 3.4, 1.0, 4.2, 2.7, cfg.seg(24)),
    ]);
    out.extend([
        cyl(tx - 1.2, ty + 1.0, zf + 6.99, 0.6, 1.8, cfg.seg(12)),
        cyl(tx + 1.4, ty - 0.6, zf + 6.99, 1.3, 0.5, cfg.seg(20)),
    ]);
    out.extend([chair(cfg, tx, ty - 7.0, zf, 1.0), chair(cfg, tx, ty + 7.0, zf, -1.0)]);
    // bordered rug in the middle of the floor
    let rt = cfg.pick(0.5, 1.1);
    // sunk below the flagstone joints (no closed tunnels)
    let mut rug = bx(-11.0, 11.0, -12.0, 8.0, zf - 0.9, zf + rt);
    if !cfg.fdm {
        rug = diff(&rug, &[&bx(-10.0, 10.0, -11.0, 7.0, zf + rt - 0.25, zf + 1.0) - &bx(-9.2, 9.2, -10.2, 6.2, zf, zf + 2.0)]);
    }
    out.push(rug);
    out
}

fn tower_slits(sx: f64, sy: f64, z0: f64, z1: f64) -> Vec<Manifold> {
    let mut cuts: Vec<Manifold> = Vec::new();
    for ang in [0.0, 90.0, 180.0, 270.0] {
        cuts.push(bx(RT - 1.0, RT + 1.0, -1.0, 1.0, z0, z1).rotate(0.0, 0.0, ang).translate(sx * TC, sy * TC, 0.0));
    }
    cuts
}

fn make_upper(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let seg = cfg.seg(96);
    let shell = &bx(-BW, BW, -BW, BW, Z2, Z3) - &bx(-BW + T, BW - T, -BW + T, BW - T, Z2 + FLOOR, Z3 + 1.0);
    let zf = Z2 + FLOOR;
    let win = |u_: f64| [u_, 6.0, Z2 + 12.0, Z2 + 24.0];
    let openings = vec![
        ("front", vec![win(-19.5), win(19.5), [0.0, 14.0, zf, zf + 23.0]]),
        ("right", vec![win(-12.0), win(12.0)]),
        ("left", vec![win(-12.0), win(12.0)]),
        ("back", vec![win(-12.0), win(12.0)]),
    ];
    let extra = vec![("front", vec![bx(-11.5, 11.5, -2.0, 1.0, Z2 - 1.0, Z2 + 12.0)])];
    let [tex, cuts] = wall_faces(cfg, Z2, Z3, rng, &openings, &extra);
    let mut shell = diff(&union(&[vec![shell], tex].concat()), &cuts);
    // always drawn: keeps the rng sequence
    let joints = flag_joints(cfg, -BW + T, BW - T, -BW + T, BW - T, zf, rng, 5.0, &[]);
    // FDM: the joints are below one extrusion line and leave slivers beside the rug
    if !cfg.fdm {
        shell = diff(&shell, &joints);
    }
    let lip = lip_frame(2.0 * BW, 2.0 * BW, Z2 + 0.01, 3.01, T, 1.6, 0.0);
    let lip = diff(
        &lip,
        &CORNERS.iter().copied().map(|[sx, sy]| cyl(sx * TC, sy * TC, Z2 - 5.0, RT + CLEAR, 10.0, seg)).collect::<Vec<_>>(),
    );
    let mut parts = [vec![shell, lip, balcony(cfg), banner(cfg, -11.5), banner(cfg, 11.5)], apartment(cfg, zf)].concat();
    for f in FACES {
        for [u_, w, z0, _] in face_ops(&openings, f).iter().copied() {
            if w == 6.0 {
                parts.push(face_xf(&sill(u_, w + 0.8, z0), f, -BW, BW, -BW, BW));
            }
        }
    }
    for [sx, sy] in CORNERS.iter().copied() {
        let (cx, cy) = (sx * TC, sy * TC);
        let tw = cyl(cx, cy, Z2, RT, ZTT - Z2, seg);
        let tw = diff(&tw, &tower_ashlar(cfg, cx, cy, RT, Z2, ZTT - 4.0, rng));
        let tw = diff(&tw, &ring_tower_cuts(cfg, sx, sy, Z2 + 12.0, Z2 + 20.0));
        let tw = diff(&tw, &tower_slits(sx, sy, ZTT - 10.0, ZTT - 5.0));
        let tw = diff(&tw, &[cyl(cx, cy, ZTT - 4.0, RB, 5.0, seg)]);
        parts.push(tw);
    }
    union(&parts)
}

fn make_roof(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(96);
    let sq = |h: f64, z: f64| bx(-h, h, -h, h, z, z + 0.01);
    let flare =
        hull(&[bx(-BW, BW, -BW, BW, Z3, Z3 + 0.01), bx(-BW - 1.6, BW + 1.6, -BW - 1.6, BW + 1.6, Z3 + 1.6 - 0.01, Z3 + 1.6)]);
    let fascia = bx(-BW - 1.6, BW + 1.6, -BW - 1.6, BW + 1.6, Z3 + 1.6 - 0.01, ZE);
    let s = |z: f64| BW + 1.6 - (z - ZE);
    let dz = 2.6;
    let stepv = cfg.pick(0.4, 0.5);
    let mut parts = vec![flare, fascia];
    let mut z = ZE;
    let mut first = true;
    while s(z) > 10.0 + dz {
        let st = if first { 0.0 } else { stepv };
        first = false;
        if st > 0.0 {
            parts.push(hull(&[
                sq(s(z), z),
                sq(s(z) + st, z + st),
                sq(s(z + dz) + 2.0 * st, z + dz - 0.01),
                sq(s(z + dz), z + dz - 0.01),
            ]));
        }
        z += dz;
    }
    let zl = z;
    let sl = s(zl);
    parts.push(
        &hull(&[sq(s(ZE), ZE - 0.01), sq(sl, zl - 0.01)]).translate(0.0, 0.0, 0.0) + &bx(-sl, sl, -sl, sl, zl - 0.01, zl + 0.6),
    );
    // first course without a step is the core itself; seams across the lead top
    let sw = cfg.pick(0.8, 1.0);
    for x in [-5.0, 0.0, 5.0] {
        parts.push(bx(x - sw / 2.0, x + sw / 2.0, -sl + 0.5, sl - 0.5, zl + 0.5, zl + 1.2));
    }
    // spire
    let z0 = zl + 0.6;
    let pr = cfg.pick(0.5, 0.55);
    let zt = z0 + 20.0;
    parts.push(cylinder(20.0, 6.0, 0.8, 8).translate(0.0, 0.0, z0));
    parts.push(cylinder(1.6, 1.6, 1.0, cfg.seg(16)).translate(0.0, 0.0, zt - 1.0));
    parts.push(sphere(1.2, cfg.seg(24)).translate(0.0, 0.0, zt + 1.6));
    let ztip = zt + 1.6 + 10.0;
    parts.push(cyl(0.0, 0.0, zt + 1.6, pr, 10.0, cfg.seg(16)));
    let ft = cfg.pick(0.8, 1.0);
    let flag = bx(-0.3, 7.0, -ft / 2.0, ft / 2.0, ztip - 4.5, ztip);
    let flag = &flag - &xz_prism(&[[7.1, ztip - 2.25 - 1.5], [7.1, ztip - 2.25 + 1.5], [5.0, ztip - 2.25]], -ft, ft);
    parts.push(flag);
    let roof = union(&parts);
    // dormers
    let zd = ZE + 6.0;
    let m = cfg.pick(0.3, 0.5);
    let body = bx(-4.5, 4.5, -29.6, -16.0, zd - 1.0, zd + 8.0);
    let gable = xz_prism(&[[-5.2, zd + 7.9], [5.2, zd + 7.9], [0.0, zd + 13.2]], -30.2, -16.0);
    let dorm = &body + &gable;
    let dorm = &dorm - &bx(-2.2, 2.2, -29.7, -28.6, zd + 1.5, zd + 7.0);
    let dorm =
        union(&[dorm, bx(-m, m, -29.1, -28.5, zd + 1.5, zd + 7.0), bx(-2.2, 2.2, -29.1, -28.5, zd + 4.0 - m, zd + 4.0 + m)]);
    let roof = union(&[vec![roof], (0..4).map(|k| dorm.rotate(0.0, 0.0, 90.0 * k as f64)).collect::<Vec<_>>()].concat());
    let roof = diff(
        &roof,
        &CORNERS.iter().copied().map(|[sx, sy]| cyl(sx * TC, sy * TC, Z3 - 5.0, RT + CLEAR, 80.0, seg)).collect::<Vec<_>>(),
    );
    let lip = lip_frame(2.0 * BW, 2.0 * BW, Z3 + 0.01, 3.01, T, 1.6, 0.0);
    let lip = diff(
        &lip,
        &CORNERS.iter().copied().map(|[sx, sy]| cyl(sx * TC, sy * TC, Z3 - 5.0, RT + CLEAR, 10.0, seg)).collect::<Vec<_>>(),
    );
    &roof + &lip
}
