//! Royal Capital (#209): Cathedral (`capital_cathedral`, #213).
//!
//! A Gothic cathedral built in modules, 4x6 squares (101.6 x 152.4 mm). Front (west) = -Y. Five prints:
//!
//! ```text
//! west_front - the west module (plate y -76.2..-47): two 26 mm square ashlar towers 112 mm tall
//!              (hollow, open at the top for the spires) with string courses, lancets with
//!              tracery mullions, paired louvred belfry openings, a corbelled top cornice and four
//!              corner pinnacles each; between them the facade screen (8 mm thick) with the
//!              central portal (a 12 x 31 mm doorway through the screen into the nave under a
//!              three-order pointed arch with colonnettes, a lintel and a carved tympanum: a
//!              mandorla with a cross between two roundels, all under a steep gablet), a blind
//!              arcade gallery, a 18 mm rose window (twelve spokes, an inner ring and a hub,
//!              pierced through), and the west gable with an oculus and a cross finial. Each tower
//!              has a blind side portal of the same design with a closed plank door. Behind the
//!              screen, the first bay of the nave (flagstone floor) between the tower walls.
//! nave       - the nave module (plate y -47..76.2): a six-bay nave 40 mm wide, 72 mm tall, with
//!              pointed arcades into two lean-to aisles (lead roofs with roll seams at 45 degrees),
//!              clerestory lancets, ashlar faces and vaulting shafts inside; five stepped buttress
//!              piers with pinnacles on each side, each carrying a flying buttress (a 45-degree
//!              strut) over the aisle roof to the clerestory wall; a round apse with five tall
//!              lancets and four radial buttresses. Inside: flagstones, 26 pews either side of a
//!              central aisle, a pulpit on a column, and a three-step sanctuary with the altar
//!              (mensa, cross, two candlesticks).
//! nave_roof  - the removable steep (50-degree) slate roof over the nave and the first bay, a
//!              half-cone apse roof with stepped slate courses, and a small octagonal fleche on the
//!              ridge; a locating lip and a half-ring plug drop inside the walls. The roof spans
//!              both modules, so it also locks them in line.
//! spire_l,   - removable octagonal spires (stepped slate courses, 45-degree base chamfer, a ball
//! spire_r      and a cross) with square plugs into the tower tops.
//! ```
//!
//! Frame: x across, y along the nave (west -Y), z up, mm; everything stays inside 101.6 x 152.4 mm.
use crate::geom::{v, V3};
use crate::kits::capital::{ashlar_face, cove, drop, round_ashlar, xz_prism};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::village::{
    arange, at, bx, cyl, cyl_y, cylinder, diff, face_ops, hull, make_room, minmax, revolve, rod, section, sphere, union, Opening,
    CLEAR, T,
};
use crate::kits::village_walls::{gable_roof, opening_cut, opening_dress, planks, pointed_shape};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// right tower x range (the left one is mirrored)
const TX0: f64 = 20.0;
/// right tower x range (the left one is mirrored)
const TX1: f64 = 46.0;
/// facade screen
const YW0: f64 = -73.0;
/// module seam (west front / nave)
const YS: f64 = -47.0;
/// plate top
const ZG: f64 = 2.0;
/// tower top
const ZT: f64 = 112.0;
const HX: f64 = 50.8;
const HY: f64 = 76.2;
/// nave outer / inner half width
const NX: f64 = 20.0;
/// facade screen
const YW1: f64 = -65.0;
const PITCH: f64 = 50.0;
/// nave and aisle wall tops
const ZN: f64 = 72.0;
/// nave outer / inner half width
const NI: f64 = 17.6;
/// aisle outer face
const AX: f64 = 33.0;
/// nave and aisle wall tops
const ZA: f64 = 34.0;
/// east end of the nave, center of the apse
const YE: f64 = 50.0;
/// nave bays
const NB: i64 = 6;
const LB: f64 = 16.166666666667;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(213);
    let (cx, cy) = ((TX0 + TX1) / 2.0, (YW0 + YS) / 2.0);
    let mut pieces = vec![
        ("west_front", west_front(cfg, &mut rng)),
        ("nave", nave(cfg, &mut rng)),
        ("nave_roof", nave_roof(cfg, &mut rng)),
        ("spire_l", spire(cfg, -cx, cy)),
        ("spire_r", spire(cfg, cx, cy)),
    ];
    make_room(&mut pieces, "nave_roof", "west_front", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Pointed portal, face-local (u along the face, y = depth, proud toward -y). A frame block
/// `fr` proud with a 60-degree gablet; three stepped orders (1.0 mm deep each) with colonnettes;
/// a lintel at zl and a carved tympanum (mandorla, cross, roundels). through = wall depth to cut a
/// doorway through, else a closed plank door. Returns (body, cuts, adds, clear).
fn portal(
    cfg: &Cfg,
    u_: f64,
    w: f64,
    zl: f64,
    h: f64,
    fr: f64,
    through: Option<f64>,
) -> (Manifold, Vec<Manifold>, Vec<Manifold>, Manifold) {
    let z0 = ZG;
    let zs = z0 + h - w * 3.0_f64.sqrt() / 2.0;
    let hwf = w / 2.0 + 5.2;
    let za = zs + hwf * 1.75;
    let frame = union(&[
        bx(u_ - hwf, u_ + hwf, -fr, 0.3, z0 - 0.4, zs),
        xz_prism(&[[u_ - hwf, zs - 0.01], [u_ + hwf, zs - 0.01], [u_, za]], -fr, 0.3),
    ]);
    let mut cuts = vec![
        pointed_shape(cfg, u_, z0, w, h, -fr - 1.0, -fr + 1.0, 3.2, None),
        pointed_shape(cfg, u_, z0, w, h, -fr - 1.0, -fr + 2.0, 1.6, None),
        pointed_shape(cfg, u_, z0, w, h, -fr - 1.0, -fr + 3.0, 0.0, None),
    ];
    if let Some(through) = through {
        cuts.push(bx(u_ - w / 2.0, u_ + w / 2.0, -fr - 1.0, through + 1.0, z0, zl));
    }
    let mut adds: Vec<Manifold> = Vec::new();
    let cr = 0.7;
    for [g, d] in [[1.6, -fr + 1.0], [0.0, -fr + 2.0]] {
        for s in [-1.0, 1.0] {
            let x = u_ + s * (w / 2.0 + g);
            adds.push(cyl(x, d, z0 - 0.01, cr, zs - z0, cfg.seg(16)));
            adds.push(bx(x - 1.0, x + 1.0, d - 1.0, d + 0.3, zs - 1.0, zs));
        }
    }
    // tympanum back plane
    let db = -fr + 3.0;
    adds.push(bx(u_ - w / 2.0, u_ + w / 2.0, db - 1.0, db + 0.01, zl, zl + 1.6));
    let (zt0, zt1) = (zl + 1.6, z0 + h);
    let zc = (zt0 + zt1) / 2.0;
    let hm = (zt1 - zt0) / 2.0 - 1.0;
    let a = 2.4;
    let r = (hm * hm + a * a) / (2.0 * a);
    let mand = &cyl_y(u_ + (r - a), zc, r, db - 0.7, db + 0.01, cfg.seg(64))
        ^ &cyl_y(u_ - (r - a), zc, r, db - 0.7, db + 0.01, cfg.seg(64));
    let bw = cfg.pick(0.9, 1.0);
    let cross = vec![
        bx(u_ - bw / 2.0, u_ + bw / 2.0, db - 1.2, db - 0.6, zc - hm * 0.6, zc + hm * 0.6),
        bx(u_ - 1.5, u_ + 1.5, db - 1.2, db - 0.6, zc + hm * 0.15 - bw / 2.0, zc + hm * 0.15 + bw / 2.0),
    ];
    adds.push(mand);
    adds.extend(cross);
    for s in [-1.0, 1.0] {
        adds.push(cyl_y(u_ + s * (w / 2.0 - 1.6), zt0 + 1.6, 1.0, db - 0.5, db + 0.01, cfg.seg(24)));
    }
    if through.is_none() {
        let leaf = planks(u_ - w / 2.0 + 0.01, u_ + w / 2.0 - 0.01, z0, zl, db - 0.6, db + 0.01, true, 2.6, 0.3);
        let sw = cfg.pick(0.8, 1.0);
        let straps = [z0 + 4.0, zl - 5.0]
            .into_iter()
            .map(|z| bx(u_ - w / 2.0 + 0.3, u_ + w / 2.0 - 0.3, db - 1.0, db - 0.5, z, z + sw))
            .collect::<Vec<_>>();
        adds.push(leaf);
        adds.extend(straps);
    }
    let clear = bx(u_ - hwf - 0.6, u_ + hwf + 0.6, -2.0, 1.0, z0 - 1.0, za + 1.0);
    (frame, cuts, adds, clear)
}

/// Louvred belfry opening, face-local: (cut, adds, clear).
fn belfry(cfg: &Cfg, u_: f64, z0: f64, w: f64, h: f64) -> (Manifold, Vec<Manifold>, Manifold) {
    let cut = pointed_shape(cfg, u_, z0, w, h, -3.0, T + 3.0, 0.0, None);
    let lt = cfg.pick(0.8, 1.0);
    let louv = union(
        &arange(z0 + 1.6, z0 + h - 3.0, 2.4)
            .into_iter()
            .map(|z| bx(u_ - w / 2.0 - 0.1, u_ + w / 2.0 + 0.1, 0.5, 1.9, z, z + lt))
            .collect::<Vec<_>>(),
    );
    let louv = &louv ^ &pointed_shape(cfg, u_, z0, w, h, 0.0, 3.0, 0.0, None);
    let ring = &pointed_shape(cfg, u_, z0, w, h, -0.6, 0.3, 1.6, None)
        - &pointed_shape(cfg, u_, z0 - 1.0, w, h + 1.0, -1.0, 1.0, 0.0, None);
    (cut, vec![louv, ring], pointed_shape(cfg, u_, z0 - 1.6, w, h + 1.6, -2.0, 1.0, 2.4, None))
}

fn lancet(u: f64, z0: f64, w: f64, h: f64) -> Opening {
    Opening { kind: "pointed", u: u, z0: z0, w: w, h: h, ..Opening::default() }
}

/// String course round a box x0..x1, y0..y1: a band `out` proud from z - 1.2 to z over a
/// 45-degree cove.
fn band_ring(x0: f64, x1: f64, y0: f64, y1: f64, z: f64, out: f64) -> Manifold {
    let r = union(&[
        hull(&[
            bx(x0, x1, y0, y1, z - 1.2 - out, z - 1.2 - out + 0.01),
            bx(x0 - out, x1 + out, y0 - out, y1 + out, z - 1.21, z - 1.2),
        ]),
        bx(x0 - out, x1 + out, y0 - out, y1 + out, z - 1.2, z),
    ]);
    &r - &bx(x0 + T, x1 - T, y0 + T, y1 - T, -1.0, 400.0)
}

/// Right-hand tower (x 20..46, y -73..YS).
fn tower(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x0, x1, y0, y1) = (TX0, TX1, YW0, YS);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let body = &bx(x0, x1, y0, y1, ZG - 0.4, ZT) - &bx(x0 + T, x1 - T, y0 + T, y1 - T, ZG, ZT + 1.0);
    let (fr, fc, fa, fcl) = portal(cfg, 0.0, 8.0, ZG + 22.0, 30.0, 2.0, None);
    let bel = vec![belfry(cfg, -4.5, 82.0, 4.5, 17.0), belfry(cfg, 4.5, 82.0, 4.5, 17.0)];
    let ops = vec![
        ("front", vec![lancet(0.0, 47.0, 4.0, 16.0)]),
        ("right", vec![lancet(0.0, 48.0, 4.0, 16.0)]),
        ("back", vec![lancet(0.0, 56.0, 4.0, 16.0)]),
        ("left", Vec::new()),
    ];
    let (mut texs, mut cuts, mut adds) = (Vec::new(), Vec::new(), Vec::new());
    for (i, f) in ["front", "right", "back", "left"].into_iter().enumerate() {
        let l = 26.0;
        let t = ashlar_face(cfg, l, ZG, ZT - 3.0, rng, (i % 2) as i64, true);
        let mut clears = bel.iter().map(|b| b.2.clone()).collect::<Vec<_>>();
        for o in face_ops(&ops, f) {
            clears.push(pointed_shape(cfg, o.u, o.z0 - 1.6, o.w, o.h + 1.6, -2.0, 1.0, 2.6, None));
            cuts.push(face_xf(&opening_cut(cfg, o, T), f, x0, x1, y0, y1));
            adds.push(face_xf(&opening_dress(cfg, o, "stone", T), f, x0, x1, y0, y1));
        }
        if f == "front" {
            clears.push(fcl.clone());
        }
        texs.push(face_xf(&drop(&t, &clears), f, x0, x1, y0, y1));
        for &(ref c, ref a, _) in &bel {
            cuts.push(face_xf(c, f, x0, x1, y0, y1));
            for m in a {
                adds.push(face_xf(m, f, x0, x1, y0, y1));
            }
        }
    }
    let m = union(&[vec![body], texs, vec![face_xf(&fr, "front", x0, x1, y0, y1)]].concat());
    let m = diff(&m, &[cuts, fc.iter().map(|c| face_xf(c, "front", x0, x1, y0, y1)).collect::<Vec<_>>()].concat());
    let mut parts = [vec![m], adds, fa.iter().map(|a| face_xf(a, "front", x0, x1, y0, y1)).collect::<Vec<_>>()].concat();
    for z in [43.5, 76.0, 104.0] {
        parts.push(band_ring(x0, x1, y0, y1, z, 0.8));
    }
    let corn = &union(&[
        hull(&[bx(x0, x1, y0, y1, ZT - 3.2, ZT - 3.19), bx(x0 - 1.0, x1 + 1.0, y0 - 1.0, y1 + 1.0, ZT - 2.21, ZT - 2.2)]),
        bx(x0 - 1.0, x1 + 1.0, y0 - 1.0, y1 + 1.0, ZT - 2.2, ZT),
    ]) - &bx(x0 + T, x1 - T, y0 + T, y1 - T, -1.0, 400.0);
    parts.push(corn);
    let tip = cfg.pick(0.45, 0.55);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (px, py) = (cx + sx * 11.8, cy + sy * 11.8);
            parts.push(bx(px - 1.6, px + 1.6, py - 1.6, py + 1.6, ZT - 0.01, ZT + 6.0));
            parts.push(hull(&[
                bx(px - 1.6, px + 1.6, py - 1.6, py + 1.6, ZT + 6.0, ZT + 6.01),
                cyl(px, py, ZT + 12.0, tip, 0.5, cfg.seg(12)),
            ]));
            parts.push(bx(px - 2.0, px + 2.0, py - 2.0, py + 2.0, ZT + 5.2, ZT + 6.0));
        }
    }
    union(&parts)
}

fn plate(cfg: &Cfg, y0: f64, y1: f64, rng: &mut Rng) -> Manifold {
    let p = hull(&[bx(-HX, HX, y0, y1, 0.0, ZG - 0.6), bx(-HX + 0.6, HX - 0.6, y0 + 0.6, y1 - 0.6, ZG - 0.01, ZG)]);
    diff(&p, &flag_joints(cfg, -HX + 1.0, HX - 1.0, y0 + 1.0, y1 - 1.0, ZG, rng, 5.0, &[]))
}

/// Facade screen x -20..20, y YW0..YW1 with portal, arcade gallery, rose window and gable.
fn screen(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x0, x1, y0, y1) = (-NX, NX, YW0, YW1);
    let th = y1 - y0;
    let tp = PITCH.to_radians().tan();
    let zg = ZN + 6.0;
    let apex = zg + NX * tp;
    let outline = vec![[-NX, ZG - 0.4], [NX, ZG - 0.4], [NX, zg], [0.0, apex], [-NX, zg]];
    let body = xz_prism(&outline, y0, y1);
    let (fr, fc, fa, fcl) = portal(cfg, 0.0, 12.0, ZG + 31.0, 42.0, 2.0, Some(th));
    let (zr, r) = (68.0, 9.0);
    let (gal0, gal1) = (55.0, 60.5);
    let zo = apex - 13.0;
    let clears = vec![
        fcl,
        bx(-NX - 1.0, NX + 1.0, -2.0, 1.0, gal0 - 1.6, gal1 + 0.5),
        cyl_y(0.0, zr, r + 2.4, -2.0, 1.0, cfg.seg(48)),
        cyl_y(0.0, zo, 4.4, -2.0, 1.0, cfg.seg(48)),
    ];
    let tex = &ashlar_face(cfg, 2.0 * NX, ZG, apex, rng, 0, false) ^ &xz_prism(&outline, -2.0, 1.0);
    let tex = drop(&tex, &clears);
    let f = |m: _| face_xf(&m, "front", x0, x1, y0, y1);
    let cuts =
        [fc.iter().map(|c| f(c.clone())).collect::<Vec<_>>(), vec![f(cyl_y(0.0, zr, r, -3.0, th + 3.0, cfg.seg(96)))]].concat();
    // blind arcade gallery
    let gal = union(&[bx(-NX, NX, -0.8, 0.3, gal0, gal1), cove(-NX, NX, gal0, 0.8)]);
    let gal = diff(
        &gal,
        &arange(-17.1, 17.2, 3.8)
            .into_iter()
            .map(|u_| pointed_shape(cfg, u_, gal0 + 0.8, 2.4, 4.2, -1.0, -0.2, 0.0, None))
            .collect::<Vec<_>>(),
    );
    let m = union(&[body, f(tex), f(fr), f(gal)]);
    let m = diff(&m, &[cuts, vec![f(cyl_y(0.0, zo, 2.6, -1.0, 1.0, cfg.seg(48)))]].concat());
    // rose window: ring, tracery
    let sw = cfg.pick(0.8, 1.0);
    let ring = &cyl_y(0.0, zr, r + 1.8, -0.8, 0.3, cfg.seg(96)) - &cyl_y(0.0, zr, r, -1.0, 1.0, cfg.seg(96));
    let mut trac = vec![
        cyl_y(0.0, zr, 2.2, 2.0, 4.0, cfg.seg(32)),
        &cyl_y(0.0, zr, 6.3, 2.0, 4.0, cfg.seg(64)) - &cyl_y(0.0, zr, 6.3 - cfg.pick(0.9, 1.1), 1.0, 5.0, cfg.seg(64)),
    ];
    for k in 0..12 {
        let a = 360.0 * k as f64 / 12.0;
        trac.push(bx(0.0, r + 0.6, 2.0, 4.0, -sw / 2.0, sw / 2.0).rotate(0.0, -a, 0.0).translate(0.0, 0.0, zr));
    }
    let trac = &union(&trac) ^ &cyl_y(0.0, zr, r + 0.4, 1.0, 5.0, cfg.seg(96));
    let oring = &cyl_y(0.0, zo, 4.0, -0.6, 0.3, cfg.seg(48)) - &cyl_y(0.0, zo, 2.6, -1.0, 1.0, cfg.seg(48));
    // gable coping and cross finial
    let cop = [-1.0, 1.0]
        .into_iter()
        .map(|s| xz_prism(&[[0.0, apex - 0.4], [s * NX, zg - 0.4], [s * NX, zg + 1.0], [0.0, apex + 1.0]], -0.7, th))
        .collect::<Vec<_>>();
    let cw = cfg.pick(1.2, 1.2);
    let cross = vec![
        bx(-cw / 2.0, cw / 2.0, th / 2.0 - cw / 2.0, th / 2.0 + cw / 2.0, apex, apex + 8.0),
        bx(-2.4, 2.4, th / 2.0 - cw / 2.0, th / 2.0 + cw / 2.0, apex + 4.6, apex + 4.6 + cw),
    ];
    let adds = [vec![ring, trac, oring], cop, cross, fa].concat();
    union(&[vec![m], adds.iter().map(|a| f(a.clone())).collect::<Vec<_>>()].concat())
}

fn west_front(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let t = tower(cfg, rng);
    let mut parts = vec![plate(cfg, -HY, YS, rng), screen(cfg, rng), t.clone(), t.mirror([1.0, 0.0, 0.0])];
    for s in [-1.0, 1.0] {
        let [a, b] = minmax(s * NI, s * NX);
        parts.push(bx(a, b, YW1 - 0.01, YS, ZG - 0.4, ZN));
    }
    // the towers' ashlar stands proud of the seam: flush where the nave butts against it (#1649)
    // aisle roof and its rolls
    let top = T / 45.0_f64.to_radians().cos() + 1.2;
    let nave_end = vec![[-NX - 1.0, -1.0], [NX + 1.0, -1.0], [NX + 1.0, ZN + 0.01], [-NX - 1.0, ZN + 0.01]];
    let aisle_end =
        vec![[0.0, -1.0], [AX + 2.0, -1.0], [AX + 2.0, ZA - 2.0 + top], [NX - 0.01, ZA + 13.0 + top], [0.0, ZA + 13.0 + top]];
    let butt = [nave_end, aisle_end].into_iter().map(|q| xz_prism(&q, YS, YS + 3.0)).collect::<Vec<_>>();
    diff(&union(&parts), &[butt.clone(), vec![butt[1].mirror([1.0, 0.0, 0.0])]].concat())
}

/// Flying buttress strut: 45-degree underside from the pier (x 37, z 41.5) to the nave wall.
fn prism_flyer(y0: f64, y1: f64) -> Manifold {
    xz_prism(&[[37.0, 41.5], [37.0, 47.0], [NX - 1.0, 65.0], [NX - 1.0, 59.5]], y0, y1)
}

/// Stepped buttress pier with pinnacle on the right aisle wall at y, plus its flying buttress.
fn buttress(cfg: &Cfg, y: f64) -> Manifold {
    let w = 2.5;
    let yl = |a: f64, _: f64, z0: f64, z1: f64, x0: f64| bx(x0, a, y - w, y + w, z0, z1);
    let mut parts = vec![
        yl(41.0, 0.0, ZG - 0.4, 20.0, AX - 0.5),
        hull(&[yl(41.0, 0.0, 20.0, 20.01, AX - 0.5), yl(39.0, 0.0, 22.0, 22.01, AX - 0.5)]),
        yl(39.0, 0.0, 22.0, 40.0, AX - 0.5),
        hull(&[yl(39.0, 0.0, 40.0, 40.01, AX - 0.5), yl(37.0, 0.0, 42.0, 42.01, AX - 0.5)]),
        yl(37.0, 0.0, 42.0, 54.0, AX - 0.5),
    ];
    parts.push(hull(&[
        bx(AX - 0.5, 37.0, y - w, y + w, 54.0, 54.01),
        cyl((AX - 0.5 + 37.0) / 2.0, y, 63.5, cfg.pick(0.45, 0.55), 0.5, cfg.seg(12)),
    ]));
    let fw = 1.2;
    parts.push(prism_flyer(y - fw, y + fw));
    union(&parts)
}

/// Right half of the nave module (aisle, buttresses, flyers, nave wall); mirrored for the left.
fn nave_half(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let yc = (YS + YE) / 2.0;
    let bays = (0..NB).map(|i| YS + (i as f64 + 0.5) * LB).collect::<Vec<_>>();
    let piers = (1..NB).map(|i| YS + i as f64 * LB).collect::<Vec<_>>();
    // nave wall: arcades below, clerestory above the aisle roof
    let nw = bx(NI, NX, YS, YE, ZG - 0.4, ZN);
    let fo = |m: &Manifold| face_xf(m, "right", -NX, NX, YS, YE);
    let fi = |m: &Manifold| face_xf(m, "left", NI, NX, YS, YE);
    let clere = bays.iter().copied().map(|y| lancet(y - yc, ZA + 19.0, 6.0, 15.0)).collect::<Vec<_>>();
    let tex = ashlar_face(cfg, YE - YS, ZA + 15.5, ZN, rng, 0, false);
    let tex = drop(
        &tex,
        &clere.iter().map(|o| pointed_shape(cfg, o.u, o.z0 - 1.6, o.w, o.h + 1.6, -2.0, 1.0, 2.6, None)).collect::<Vec<_>>(),
    );
    let arc =
        bays.iter().copied().map(|y| pointed_shape(cfg, y - yc, ZG, 10.0, 28.0, -3.0, T + 3.0, 0.0, None)).collect::<Vec<_>>();
    let nw = diff(
        &union(&[nw, fo(&tex)]),
        &[clere.iter().map(|o| fo(&opening_cut(cfg, o, T))).collect::<Vec<_>>(), arc.iter().map(|a| fo(a)).collect::<Vec<_>>()]
            .concat(),
    );
    let mut parts = [vec![nw], clere.iter().map(|o| fo(&opening_dress(cfg, o, "stone", T))).collect::<Vec<_>>()].concat();
    for y in bays.iter().copied() {
        let u_ = -(y - yc);
        let hood = &pointed_shape(cfg, u_, ZG, 10.0, 28.0, -0.5, 0.3, 1.4, None)
            - &pointed_shape(cfg, u_, ZG - 1.0, 10.0, 29.0, -1.0, 1.0, 0.0, None);
        parts.push(fi(&hood));
    }
    for y in piers.iter().copied() {
        parts.push(cyl(NI - 0.5, y, ZG - 0.4, 1.2, ZN - 4.0 - ZG, cfg.seg(24)));
        parts.push(bx(NI - 2.0, NI + 0.01, y - 1.6, y + 1.6, ZG - 0.4, ZG + 1.4));
        parts.push(hull(&[
            bx(NI - 1.7, NI, y - 1.2, y + 1.2, ZN - 5.6, ZN - 5.59),
            bx(NI - 2.2, NI, y - 1.8, y + 1.8, ZN - 4.01, ZN - 4.0),
        ]));
    }
    // aisle: outer wall with lancets, sloped end walls, lean-to lead roof
    let aw = bx(AX - T, AX, YS, YE, ZG - 0.4, ZA + 3.0);
    let fa = |m: &Manifold| face_xf(m, "right", -AX, AX, YS, YE);
    let lan = bays.iter().copied().map(|y| lancet(y - yc, ZG + 8.0, 5.5, 18.0)).collect::<Vec<_>>();
    let atex = ashlar_face(cfg, YE - YS, ZG, ZA, rng, 0, false);
    let atex = drop(
        &atex,
        &lan.iter().map(|o| pointed_shape(cfg, o.u, o.z0 - 1.6, o.w, o.h + 1.6, -2.0, 1.0, 2.6, None)).collect::<Vec<_>>(),
    );
    let aw = diff(&union(&[aw, fa(&atex)]), &lan.iter().map(|o| fa(&opening_cut(cfg, o, T))).collect::<Vec<_>>());
    parts.push(aw);
    for o in &lan {
        parts.push(fa(&opening_dress(cfg, o, "stone", T)));
    }
    let endp = vec![[NX - 0.01, ZG - 0.4], [AX, ZG - 0.4], [AX, ZA + 0.5], [NX - 0.01, ZA + 13.5]];
    parts.extend([xz_prism(&endp, YS, YS + T), xz_prism(&endp, YE - T, YE)]);
    let tv = T / 45.0_f64.to_radians().cos();
    let roof =
        xz_prism(&[[NX - 0.01, ZA + 13.0], [AX + 1.0, ZA - 1.0], [AX + 1.0, ZA - 1.0 + tv], [NX - 0.01, ZA + 13.0 + tv]], YS, YE);
    let rr = cfg.pick(0.45, 0.55);
    let rolls = arange(YS + 2.6, YE - 1.5, 4.0)
        .into_iter()
        .map(|y| rod(v(AX + 1.0, y, ZA - 1.0 + tv), v(NX + 0.1, y, ZA + 13.0 + tv), rr, cfg.seg(12)))
        .collect::<Vec<_>>();
    parts.push(roof);
    parts.extend(rolls);
    for y in piers.iter().copied() {
        parts.push(buttress(cfg, y));
    }
    union(&parts)
}

fn apse(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let seg = cfg.seg(128);
    let half = bx(-30.0, 30.0, YE, YE + 40.0, -1.0, 200.0);
    let ring = &(&cyl(0.0, YE, ZG - 0.4, NX, ZN - ZG + 0.4, seg) - &cyl(0.0, YE, ZG, NI, ZN, seg)) ^ &half;
    let ring = diff(
        &ring,
        &[&union(&round_ashlar(cfg, 0.0, YE, NX, ZG, ZN, rng, 3.6, 7.5)) ^ &bx(-30.0, 30.0, YE + 0.4, YE + 40.0, -1.0, 200.0)],
    );
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    let (w, h, z0) = (4.4, 36.0, ZG + 24.0);
    for a in [18.0_f64, 54.0, 90.0, 126.0, 162.0] {
        let xf =
            |m: &Manifold| m.rotate(0.0, 0.0, a + 90.0).translate(NX * a.to_radians().cos(), YE + NX * a.to_radians().sin(), 0.0);
        cuts.push(xf(&pointed_shape(cfg, 0.0, z0, w, h, -3.0, T + 3.0, 0.0, None)));
        let rg = &pointed_shape(cfg, 0.0, z0, w, h, -0.6, 1.2, 1.8, None)
            - &pointed_shape(cfg, 0.0, z0 - 1.0, w, h + 1.0, -1.0, 2.0, 0.0, None);
        let mull = &bx(-0.5, 0.5, 0.7, 1.7, z0, z0 + h) ^ &pointed_shape(cfg, 0.0, z0, w, h, 0.0, 3.0, 0.0, None);
        let sill = bx(-w / 2.0 - 1.0, w / 2.0 + 1.0, -1.2, 1.2, z0 - 1.0, z0);
        adds.extend([xf(&rg), xf(&mull), xf(&sill)]);
    }
    let ring = diff(&ring, &cuts);
    for a in [36.0, 72.0, 108.0, 144.0] {
        let b = union(&[
            bx(NX - 0.6, 25.0, -2.0, 2.0, ZG - 0.4, 44.0),
            hull(&[bx(NX - 0.6, 25.0, -2.0, 2.0, 44.0, 44.01), bx(NX - 0.6, 23.0, -2.0, 2.0, 46.0, 46.01)]),
            bx(NX - 0.6, 23.0, -2.0, 2.0, 46.0, 58.0),
            hull(&[bx(NX - 0.6, 23.0, -2.0, 2.0, 58.0, 58.01), cyl(21.6, 0.0, 65.0, cfg.pick(0.45, 0.55), 0.5, cfg.seg(12))]),
        ]);
        adds.push(b.rotate(0.0, 0.0, a).translate(0.0, YE, 0.0));
    }
    union(&[vec![ring], adds].concat())
}

fn interior(cfg: &Cfg) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    for y in arange(YS + 5.0, YE - 15.0, 5.6) {
        for s in [-1.0, 1.0] {
            let [xa, xb] = minmax(s * 3.6, s * 15.8);
            parts.extend([bx(xa, xb, y, y + 2.4, ZG + 5.0, ZG + 6.0), bx(xa, xb, y + 2.4, y + 3.4, ZG + 5.0, ZG + 10.0)]);
            parts.extend([
                bx(xa, xa + 1.0, y - 0.2, y + 3.4, ZG - 0.4, ZG + 8.0),
                bx(xb - 1.0, xb, y - 0.2, y + 3.4, ZG - 0.4, ZG + 8.0),
            ]);
        }
    }
    // sanctuary steps, altar, cross, candlesticks
    let seg = cfg.seg(96);
    let clipc = &cyl(0.0, YE, -1.0, NI - 0.1, 100.0, seg) + &bx(-NI + 0.1, NI - 0.1, YE - 8.0, YE, -1.0, 100.0);
    for (k, [hw, yy]) in [[13.0, YE - 7.0], [11.0, YE - 5.0], [9.0, YE - 3.0]].into_iter().enumerate() {
        parts.push(&bx(-hw, hw, yy, YE + 18.0, ZG - 0.4, ZG + 1.0 + k as f64) ^ &clipc);
    }
    let za = ZG + 3.0;
    parts.push(bx(-6.0, 6.0, YE + 3.0, YE + 8.0, za - 0.01, za + 8.0));
    parts.push(
        &hull(&[bx(-6.0, 6.0, YE + 3.0, YE + 8.0, za + 8.0, za + 8.01), bx(-6.6, 6.6, YE + 2.4, YE + 8.6, za + 8.59, za + 8.6)])
            + &bx(-6.6, 6.6, YE + 2.4, YE + 8.6, za + 8.6, za + 9.2),
    );
    let cw = cfg.pick(1.0, 1.2);
    let zt = za + 9.2;
    parts.extend([
        bx(-cw / 2.0, cw / 2.0, YE + 6.0, YE + 6.0 + cw, zt - 0.01, zt + 7.0),
        bx(-2.4, 2.4, YE + 6.0, YE + 6.0 + cw, zt + 4.0, zt + 4.0 + cw),
    ]);
    let cr = cfg.pick(0.6, 0.6);
    for x in [-4.2, 4.2] {
        parts.extend([
            cyl(x, YE + 5.0, zt - 0.01, 1.1, 0.6, cfg.seg(24)),
            cyl(x, YE + 5.0, zt + 0.5, cr, 3.6, cfg.seg(16)),
            cyl(x, YE + 5.0, zt + 4.0, 0.8, 0.5, cfg.seg(16)),
        ]);
    }
    // pulpit on a column
    let (px, py) = (12.5, YE - 12.0);
    parts.extend([
        cyl(px, py, ZG - 0.4, 2.0, 1.4, cfg.seg(24)),
        cyl(px, py, ZG - 0.4, 1.2, 9.4, cfg.seg(24)),
        cylinder(3.0, 1.2, 3.0, 6).translate(px, py, ZG + 6.0),
        &cylinder(4.0, 3.0, 3.0, 6).translate(px, py, ZG + 9.0) - &cylinder(5.0, 2.0, 2.0, 6).translate(px, py, ZG + 10.0),
    ]);
    union(&parts)
}

fn nave(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let h = nave_half(cfg, rng);
    union(&[plate(cfg, YS, HY, rng), h.clone(), h.mirror([1.0, 0.0, 0.0]), apse(cfg, rng), interior(cfg)])
}

fn apse_roof(cfg: &Cfg) -> Manifold {
    let tp = PITCH.to_radians().tan();
    let tv = T / PITCH.to_radians().cos();
    let oe = 1.6;
    let r = NX + oe;
    let ze = ZN - oe * tp + tv;
    let zap = ZN + NX * tp + tv;
    let r_t = 1.2;
    let rs = |z: f64| r - (z - ze) / tp;
    let dz = cfg.pick(2.6, 4.0);
    let step = cfg.pick(0.4, 0.5);
    // blunt eave, level with that of the gable roof: a short horizontal soffit instead of a knife edge
    let zs = ZN - oe * tp + cfg.pick(0.9, 1.4);
    let mut prof = vec![[0.0, ZN + NX * tp], [NX + (ZN - zs) / tp, zs], [r, zs], [r, ze]];
    let mut z = ze + dz;
    while rs(z + dz) > r_t + 2.0 {
        prof.extend([[rs(z), z], [rs(z) + step, z + step]]);
        z += dz;
    }
    prof.extend([[r_t, zap - r_t * tp], [0.0, zap - r_t * tp]]);
    let cone_ = revolve(&section(&prof), cfg.seg(128)).translate(0.0, YE, 0.0);
    let cone_ = &cone_ ^ &bx(-40.0, 40.0, YE - 0.5, YE + 40.0, 0.0, 300.0);
    let lip = &(&cyl(0.0, YE, ZN - 3.0, NI - CLEAR, 3.01, cfg.seg(48))
        - &cyl(0.0, YE, ZN - 4.0, NI - CLEAR - 1.6, 5.0, cfg.seg(48)))
        ^ &bx(-40.0, 40.0, YE, YE + 40.0, 0.0, 300.0);
    union(&[cone_, lip])
}

fn nave_roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let l = YE - YW1;
    let (r, info) = gable_roof(cfg, l, 2.0 * NX, ZN, rng, PITCH, "slate", 1.6, 0.0, T, "none", None, None, 3.0, None);
    let yc = (YW1 + YE) / 2.0;
    let r = r.rotate(0.0, 0.0, 90.0).translate(0.0, yc, 0.0);
    let rt = info.ridge_top;
    let fl = vec![
        bx(-2.6, 2.6, -2.6, 2.6, rt - 3.6, rt + 4.0),
        bx(-3.0, 3.0, -3.0, 3.0, rt + 3.2, rt + 4.0),
        cylinder(13.0, 3.0, 0.5, 8).rotate(0.0, 0.0, 22.5).translate(0.0, 0.0, rt + 4.0),
        sphere(0.9, cfg.seg(16)).translate(0.0, 0.0, rt + 17.3),
    ];
    let fl = union(&fl).translate(0.0, 4.0, 0.0);
    let r = union(&[r, apse_roof(cfg), fl]);
    diff(&r, &[bx(NI - 0.2, 60.0, -80.0, YS + 0.3, 0.0, 300.0), bx(-60.0, -NI + 0.2, -80.0, YS + 0.3, 0.0, 300.0)])
}

fn spire(cfg: &Cfg, cx: f64, cy: f64) -> Manifold {
    let c8 = 22.5_f64.to_radians().cos();
    let rv = |a: f64| a / c8;
    let h = 44.0;
    let z0 = ZT + 3.0;
    let r = rv(11.6);
    let r_t = 0.9;
    let rs = |z: f64| r * (1.0 - (z - z0) / h);
    let dz = 3.0;
    let step = cfg.pick(0.4, 0.5);
    let mut prof = vec![[0.0, ZT], [rv(10.3), ZT], [r, ZT + 1.3], [r, z0]];
    let mut z = z0 + dz;
    while rs(z + dz) > r_t + 1.5 {
        prof.extend([[rs(z), z], [rs(z) + step, z + step]]);
        z += dz;
    }
    let zc = z0 + h * (1.0 - r_t / r);
    prof.extend([[r_t, zc], [0.0, zc]]);
    let sp = revolve(&section(&prof), 8).rotate(0.0, 0.0, 22.5).translate(cx, cy, 0.0);
    let plug = bx(cx - 10.6 + CLEAR, cx + 10.6 - CLEAR, cy - 10.6 + CLEAR, cy + 10.6 - CLEAR, ZT - 3.0, ZT + 0.01);
    let cw = cfg.pick(0.9, 1.0);
    let fin = vec![
        sphere(1.3, cfg.seg(24)).translate(cx, cy, zc + 0.9),
        bx(cx - cw / 2.0, cx + cw / 2.0, cy - cw / 2.0, cy + cw / 2.0, zc + 1.8, zc + 7.5),
        bx(cx - 1.9, cx + 1.9, cy - cw / 2.0, cy + cw / 2.0, zc + 4.6, zc + 4.6 + cw),
    ];
    // four gabled lucarnes on the cardinal faces (45-degree underside), crockets up the eight edges
    let mut luc: Vec<Manifold> = Vec::new();
    let m = cfg.pick(0.45, 0.5);
    for k in 0..4 {
        let body = hull(&[bx(-2.2, 2.2, 7.0, 11.4, z0 + 3.0, z0 + 9.0), bx(-2.2, 2.2, 7.0, 8.4, z0, z0 + 0.01)]);
        let gab = xz_prism(&[[-2.6, z0 + 8.99], [2.6, z0 + 8.99], [0.0, z0 + 11.6]], 7.0, 11.8);
        let rec = bx(-1.1, 1.1, 10.7, 12.5, z0 + 4.2, z0 + 8.0);
        let bar = bx(-m, m, 10.6, 11.2, z0 + 4.2, z0 + 8.0);
        luc.push(union(&[diff(&union(&[body, gab]), &[rec]), bar]).rotate(0.0, 0.0, 90.0 * k as f64).translate(cx, cy, 0.0));
    }
    for k in 0..8 {
        let ph = (22.5 + 45.0 * k as f64).to_radians();
        for z in arange(z0 + 14.0, zc - 4.0, 5.0) {
            let re = rs(z) - 0.3;
            let a = [cx + re * ph.cos(), cy + re * ph.sin(), z];
            let b = [cx + (re + 1.0) * ph.cos(), cy + (re + 1.0) * ph.sin(), z + 1.4];
            luc.push(hull(&[at(&sphere(0.6, cfg.seg(12)), V3(a)), at(&sphere(0.55, cfg.seg(12)), V3(b))]));
        }
    }
    union(&[vec![sp, plug], fin, luc].concat())
}
