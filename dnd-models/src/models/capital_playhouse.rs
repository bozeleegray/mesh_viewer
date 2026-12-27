//! Royal Capital (#209): Playhouse (`capital_playhouse`, #222).
//!
//! An open-air theatre on a ten-sided plan, 3x3 squares (76.2 x 76.2 mm), two prints:
//!
//!     theatre - square flagstone plate carrying the decagonal galleried house: a dressed-ashlar outer
//!               wall (36.6 mm circumradius, 40 mm to the wall top) with an arched entrance (10 x 30 mm) on
//!               the street face under a carved crest, framed playbills on the faces either side and small arched
//!               windows lighting the upper gallery. Inside the wall, two tiers of galleries round
//!               an open yard for the groundlings: ten timber posts on the inner ring carry a ring
//!               beam; the upper gallery floor is carried on a 45-degree raked soffit (no supports),
//!               has two stepped bench rows and a turned-baluster balustrade between the posts. The
//!               entrance passes under the upper gallery. Opposite, the stage thrusts into the yard:
//!               a paneled platform with a trapdoor and side steps, four columns carrying the
//!               canopy (the "heavens", a 45-degree gable roof with a sun disc in its pediment), and
//!               behind it the tiring-house screen with two arched doors and a curtained center
//!               opening. A throne and a property table under the heavens; two barrels, an orange-
//!               seller's handcart and two benches in the yard.
//!     roof    - the removable gallery roof ring: a ten-sided ring of slate roof pitched outward and
//!               into the yard over 45-degree undersides, coursed in slate rows with hip rolls at every
//!               angle and a ridge roll, a locating lip that
//!               drops inside the outer wall, and over the stage a small gabled hut with a flagpole
//!               and a swallow-tailed flag.
//!
//! Frame: front = -Y, z up; everything inside 76.2 x 76.2 mm. The plan is a regular decagon with
//! vertices at 0, 36, ... degrees, so the street (-Y) and stage (+Y) faces are flat. Radii below are
//! circumradii (to the vertices); a face's apothem is r * cos(18 degrees).
use crate::geom::{linspace, modulo, v, M3, V3};
use crate::kits::capital::{crest, plate, ZG};
use crate::kits::village::{
    arange, at, bx, cone, cyl, cyl_y, diff, hull, linspace_open, minmax, prism_on, revolve, rod, section, sphere, union, Opening,
    CLEAR, T,
};
use crate::kits::village_arch::column;
use crate::kits::village_walls::{opening_cut, opening_dress};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;
use std::f64::consts::PI;

const HX: f64 = 38.1;
const HY: f64 = 38.1;
const N: i64 = 10;
/// inner face of the outer wall
const R_WI: f64 = 34.076490661828;
/// outer wall
const R_OUT: f64 = 36.6;
/// wall top / ring beam top
const HG: f64 = 42.0;
const C18: f64 = 0.951056516295;
const FACE_DEG: [f64; 10] = [18.0, 54.0, 90.0, 126.0, 162.0, 198.0, 234.0, 270.0, 306.0, 342.0];
const FRONT: f64 = 270.0;
const BACK: f64 = 90.0;
/// upper gallery floor
const Z2: f64 = 24.0;
/// gallery post ring
const R_IN: f64 = 26.0;
const L_IN: f64 = 16.068883707497;
const SY0: f64 = 4.0;
const SY1: f64 = 32.418668496403;
/// stage top
const ZS: f64 = 7.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(222);
    Ok(Built { pieces: vec![("theatre", theatre(cfg, &mut rng)), ("roof", roof(cfg))], info: Vec::new() })
}

/// Revolve an (r, z) profile into a decagonal ring (vertices at 0, 36, ... degrees).
fn playhouse_ring(profile: &[[f64; 2]]) -> Manifold {
    revolve(&section(profile), N as usize)
}

fn playhouse_face_ops(theta: f64) -> Vec<Opening> {
    if (theta - FRONT).abs() < 1.0 {
        return vec![Opening { kind: "arch_door", u: 0.0, z0: ZG, w: 10.0, h: 30.0, leaf: "both", ..Opening::default() }];
    }
    if (theta - BACK).abs() < 1.0 {
        return Vec::new();
    }
    vec![Opening { kind: "arch", u: 0.0, z0: Z2 + 4.0, w: 4.0, h: 8.0, ..Opening::default() }]
}

/// Face-local part (x along the face, y = 0 on the surface, proud toward -y) -> the decagon
/// face whose outward normal is at angle theta, with its surface at apothem ap.
fn playhouse_on_face(m: &Manifold, theta: f64, ap: f64) -> Manifold {
    let t = theta.to_radians();
    m.rotate(0.0, 0.0, theta + 90.0).translate(ap * t.cos(), ap * t.sin(), 0.0)
}

/// Detail pass #605: the faces are a scored-stucco skin (V-scored courses 3.4 mm high, joints
/// staggered every 6.6 mm, cut 0.35 mm deep; FDM 0.6 mm wide, 0.4 mm deep) fitted to the whole face
/// round the openings, and the angle pilasters are the dressed stone: long and short blocks 0.4 mm
/// proud of the pilaster in alternate courses (resin; in FDM the overhanging block ends measured thin). The previous ashlar dropped every whole stone that
/// touched an opening's clear zone, which left several faces plain.
fn outer_wall(cfg: &Cfg) -> Manifold {
    let wall = playhouse_ring(&[[R_WI, ZG - 0.4], [R_OUT, ZG - 0.4], [R_OUT, HG], [R_WI, HG]]);
    let ap = R_OUT * C18;
    let l = 2.0 * R_OUT * 18.0_f64.to_radians().sin();
    let [gw, gd] = cfg.choose([0.3, 0.35], [0.6, 0.4]);
    let (course, blk) = (3.4, 6.6);
    let (mut cuts, mut dress, mut scores) = (Vec::new(), Vec::new(), Vec::new());
    for (i, th) in FACE_DEG.iter().copied().enumerate() {
        let ops = playhouse_face_ops(th);
        let mut g: Vec<Manifold> = Vec::new();
        let z0s = arange(ZG + 2.1 + course, HG - 2.2, course);
        for z in z0s.iter().copied() {
            g.push(bx(-l / 2.0, l / 2.0, -1.0, gd, z - gw / 2.0, z + gw / 2.0));
        }
        let zc = [vec![ZG + 2.1], z0s, vec![HG - 2.2]].concat();
        for k in 0..zc.len() - 1 {
            let off = blk / 2.0 * modulo(k as f64, 2.0) + modulo(i as f64, 2.0) * 1.7;
            for u_ in arange(-l / 2.0 + off, l / 2.0, blk) {
                // no joint within 1 mm of a pilaster
                if u_.abs() < l / 2.0 - 3.0 {
                    g.push(bx(u_ - gw / 2.0, u_ + gw / 2.0, -1.0, gd, zc[k], zc[k + 1]));
                }
            }
        }
        // keep the scoring 1.2 mm clear of each opening's dressing, so no sliver lands are left
        let mut clr = ops
            .iter()
            .map(|o| bx(o.u - o.w / 2.0 - 2.4, o.u + o.w / 2.0 + 2.4, -2.0, 2.0, o.z0 - 2.4, o.z0 + o.h + 2.4))
            .collect::<Vec<_>>();
        if (th - FRONT).abs() < 1.0 {
            // the crest
            clr.push(bx(-5.6, 5.6, -2.0, 2.0, ZG + 30.0, HG));
        }
        if (th - FRONT + 36.0).abs().min((th - FRONT - 36.0).abs()) < 1.0 {
            // the playbills
            clr.push(bx(-4.2, 4.2, -2.0, 2.0, ZG + 5.4, ZG + 20.6));
        }
        scores.push(playhouse_on_face(&diff(&union(&g), &clr), th, ap));
        for o in &ops {
            cuts.push(playhouse_on_face(&opening_cut(cfg, o, T), th, ap));
            dress.push(playhouse_on_face(&opening_dress(cfg, o, "stone", T), th, ap));
        }
    }
    // coping band at the wall top: a string course proud by 0.8 over a 45-degree chamfer
    let cop = playhouse_ring(&[
        [R_WI, HG - 2.2],
        [R_OUT - 0.1, HG - 2.2],
        [R_OUT + 0.8, HG - 1.3],
        [R_OUT + 0.8, HG - 0.4],
        [R_WI, HG - 0.4],
    ]);
    let base = playhouse_ring(&[
        [R_WI, ZG - 0.4],
        [R_OUT + 0.6, ZG - 0.4],
        [R_OUT + 0.6, ZG + 1.4],
        [R_OUT - 0.1, ZG + 2.1],
        [R_WI, ZG + 2.1],
    ]);
    // angle pilasters with block quoins in alternate long and short courses
    let mut pil: Vec<Manifold> = Vec::new();
    let bp = cfg.pick(0.4, 0.5);
    for k in 0..N {
        let mut pk = vec![bx(R_OUT - 1.5, R_OUT + 0.5, -2.0, 2.0, ZG - 0.4, HG - 2.1)];
        // FDM: plain pilasters
        for (j, z) in if cfg.fdm { Vec::new() } else { arange(ZG + 2.1, HG - 2.6, course) }.into_iter().enumerate() {
            let hwid = 2.0 + (if j % 2 != 0 { 0.9 } else { 0.3 });
            // rooted in the wall
            pk.push(bx(R_OUT - 1.5, R_OUT + 0.5 + bp, -hwid, hwid, z + gw / 2.0, z + course - gw / 2.0));
        }
        pil.push(union(&pk).rotate(0.0, 0.0, 36.0 * k as f64));
    }
    let shell = diff(&union(&[vec![diff(&wall, &scores), base], pil].concat()), &cuts);
    union(&[vec![shell, cop], dress].concat())
}

/// Posts on the inner ring, a ring beam, the upper gallery floor on a 45-degree soffit with two
/// bench rows, and a balustrade between the posts.
fn galleries(cfg: &Cfg) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    let pw = cfg.pick(1.6, 1.8);
    for k in 0..N {
        let a = (36.0 * k as f64).to_radians();
        let (x, y) = (R_IN * a.cos(), R_IN * a.sin());
        parts.push(
            bx(-pw / 2.0, pw / 2.0, -pw / 2.0, pw / 2.0, ZG - 0.4, HG).rotate(0.0, 0.0, 36.0 * k as f64).translate(x, y, 0.0),
        );
    }
    parts.push(playhouse_ring(&[[R_IN - 0.9, HG - 2.0], [R_IN + 1.2, HG - 2.0], [R_IN + 1.2, HG], [R_IN - 0.9, HG]]));
    // upper gallery floor: raked soffit from the wall to the front edge
    parts.push(playhouse_ring(&[
        [R_WI + 0.1, ZG + 12.0],
        [R_IN + 1.0, Z2 - 1.6],
        [R_IN - 0.6, Z2 - 1.6],
        [R_IN - 0.6, Z2],
        [R_WI + 0.1, Z2],
    ]));
    parts.push(playhouse_ring(&[
        [R_IN + 3.2, Z2 - 0.01],
        [R_WI + 0.1, Z2 - 0.01],
        [R_WI + 0.1, Z2 + 2.4],
        [R_IN + 5.8, Z2 + 2.4],
        [R_IN + 5.8, Z2 + 1.2],
        [R_IN + 3.2, Z2 + 1.2],
    ]));
    // #605: a carved frieze under the ring beam on the yard side (a band with lozenges between
    // rosettes), and a standing rail with intermediate posts at the yard edge of the ground tier
    let api = (R_IN - 0.9) * C18;
    let li = 2.0 * (R_IN - 0.9) * 18.0_f64.to_radians().sin();
    let fp = cfg.pick(0.5, 0.7);
    for th in FACE_DEG.iter().copied() {
        let mut fr = vec![bx(-li / 2.0 + 1.0, li / 2.0 - 1.0, -fp, 0.3, HG - 4.6, HG - 1.99)];
        for (k, u_) in arange(-li / 2.0 + 2.6, li / 2.0 - 2.0, 2.6).into_iter().enumerate() {
            let zc = HG - 3.3;
            // FDM: rosettes only
            if k % 2 != 0 && !cfg.fdm {
                fr.push(prism_on(
                    &[[u_ - 0.9, zc], [u_, zc + 0.9], [u_ + 0.9, zc], [u_, zc - 0.9]],
                    -0.3,
                    fp + cfg.pick(0.35, 0.45),
                    M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]),
                    V3::splat(0.0),
                ));
            } else if k % 2 == 0 {
                fr.push(cyl_y(u_, zc, cfg.pick(0.6, 0.85), -fp - cfg.pick(0.35, 0.45), 0.0, cfg.seg(16)));
            }
        }
        parts.push(playhouse_on_face(&union(&fr), th + 180.0, -api));
    }
    let rt = cfg.pick(0.8, 1.0);
    for th in FACE_DEG.iter().copied() {
        if (th - FRONT).abs() < 1.0 || (th - BACK).abs() < 1.0 {
            continue;
        }
        let mut rl = vec![
            bx(-L_IN / 2.0, L_IN / 2.0, -rt / 2.0, rt / 2.0, ZG + 5.4, ZG + 5.4 + rt),
            bx(-L_IN / 2.0, L_IN / 2.0, -rt / 2.0, rt / 2.0, ZG + 2.6, ZG + 2.6 + rt),
        ];
        for u_ in [-L_IN / 6.0, L_IN / 6.0] {
            rl.push(bx(u_ - 0.6, u_ + 0.6, -0.6, 0.6, ZG - 0.4, ZG + 6.4));
        }
        parts.push(playhouse_on_face(&union(&rl), th, R_IN * C18));
    }
    // balustrade between the posts, on every face but the street face
    let ap = (R_IN - 0.2) * C18;
    let l = 2.0 * (R_IN - 0.2) * 18.0_f64.to_radians().sin();
    let br = cfg.pick(0.45, 0.55);
    let rail = cfg.pick(0.9, 1.1);
    for th in FACE_DEG.iter().copied() {
        if (th - FRONT).abs() < 1.0 {
            continue;
        }
        let mut seg = vec![
            bx(-l / 2.0, l / 2.0, -0.6, 0.6, Z2 + 5.0 - rail, Z2 + 5.0),
            bx(-l / 2.0, l / 2.0, -0.6, 0.6, Z2 - 0.01, Z2 + cfg.pick(0.8, 1.1)),
        ];
        for x in linspace(-l / 2.0 + 1.6, l / 2.0 - 1.6, 8) {
            seg.push(cyl(x, 0.0, Z2 + 0.79, br, 5.0 - rail - 0.78, cfg.seg(12)));
            seg.push(sphere(br + 0.25, cfg.seg(12)).translate(x, 0.0, Z2 + 2.4));
        }
        parts.push(playhouse_on_face(&union(&seg), th, ap));
    }
    union(&parts)
}

fn stage(cfg: &Cfg) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    let hw = 13.0;
    let plat = bx(-hw, hw, SY0, SY1, ZG - 0.4, ZS);
    let pg = arange(-hw + 3.2, hw - 1.0, 3.2)
        .into_iter()
        .map(|x| bx(x - 0.2, x + 0.2, SY0 - 0.4, SY0 + 0.3, ZG + 0.8, ZS - 0.8))
        .collect::<Vec<_>>();
    let trap = &bx(-2.5, 2.5, 11.0, 15.0, ZS - 0.3, ZS + 1.0) - &bx(-2.1, 2.1, 11.4, 14.6, ZS - 1.0, ZS + 2.0);
    let plat = diff(&plat, &[pg, vec![trap]].concat());
    parts.push(plat);
    // nosing round the stage edge
    let rim = cfg.pick(0.6, 1.0);
    parts.push(
        &bx(-hw - 0.4, hw + 0.4, SY0 - 0.4, SY1, ZS - 0.01, ZS + rim)
            - &bx(-hw - 0.4 + rim, hw + 0.4 - rim, SY0 - 0.4 + rim, SY1 + 1.0, ZS - 1.0, ZS + 2.0),
    );
    // side steps
    for s in [-1.0, 1.0] {
        let x0 = s * hw;
        let [xa, xb] = minmax(x0, x0 + s * 3.6);
        parts.push(bx(xa, xb, SY0 + 1.0, SY0 + 5.0, ZG - 0.4, ZG + 1.7));
        let [xa, xb] = minmax(x0, x0 + s * 1.8);
        parts.push(bx(xa, xb, SY0 + 1.0, SY0 + 5.0, ZG - 0.4, ZG + 3.4));
    }
    // four columns and the heavens
    let zc = ZG + 28.0;
    let cx = 8.0;
    let ys = [SY0 + 2.0, 22.4];
    for x in [-cx, cx] {
        for y in ys {
            parts.push(column(cfg, x, y, ZS - 0.01, zc + 0.01, 1.1, 0.5));
        }
    }
    let hw_c = 9.4;
    let (y0, y1) = (SY0 + 0.4, 23.6);
    let xz = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]);
    let under = vec![[-hw_c - 0.5, zc - 0.5], [hw_c + 0.5, zc - 0.5], [0.0, zc + hw_c]];
    let top = vec![
        [-hw_c - 0.8, zc - 0.01],
        [hw_c + 0.8, zc - 0.01],
        [hw_c + 0.8, zc + 1.2],
        [0.0, zc + hw_c + 2.0],
        [-hw_c - 0.8, zc + 1.2],
    ];
    let canopy = &prism_on(&top, -y1, -y0, xz, V3::splat(0.0)) - &prism_on(&under, -y1 + 1.2, -y0 - 1.2, xz, V3::splat(0.0));
    let bh = cfg.pick(0.8, 1.3);
    let mut beams = ys.into_iter().map(|y| bx(-hw_c - 0.4, hw_c + 0.4, y - 1.0, y + 1.0, zc - bh, zc + 0.01)).collect::<Vec<_>>();
    for s in [-1.0, 1.0] {
        beams.push(bx(s * cx - 1.0, s * cx + 1.0, ys[0], ys[1], zc - bh, zc + 0.01));
    }
    let sun = cyl_y(0.0, zc + 3.6, 2.0, y0 - 0.5, y0 + 1.21, cfg.seg(32));
    let rays = (0..4)
        .map(|k| bx(-0.4, 0.4, 0.0, 1.0, -2.8, 2.8).rotate(0.0, 45.0 * k as f64, 0.0).translate(0.0, y0 - 0.4, zc + 3.6))
        .collect::<Vec<_>>();
    // #605: painted-star reliefs on the canopy's 45-degree undersides, a ball cresting along its ridge
    // and triglyph grooves in the front beam
    let st = cfg.pick(0.5, 1.0);
    let star_r = cfg.pick(1.0, 1.2);
    let star = (0..10)
        .map(|k| {
            [
                star_r * (if k % 2 == 0 { 1.0 } else { 0.45 }) * (PI / 2.0 + k as f64 * PI / 5.0).cos(),
                star_r * (if k % 2 == 0 { 1.0 } else { 0.45 }) * (PI / 2.0 + k as f64 * PI / 5.0).sin(),
            ]
        })
        .collect::<Vec<_>>();
    let mut stars: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        for [xs, ys_] in [[3.0, 9.0], [5.6, 13.6], [3.4, 18.0], [6.0, 20.6], if !cfg.fdm { [2.6, 14.2] } else { [6.2, 9.4] }] {
            // FDM: roundels (star points read thin)
            let prof = if cfg.fdm { CrossSection::circle(1.1, 20 as i32) } else { section(&star) };
            let sm = Manifold::extrude(&prof, st + 0.1).translate(0.0, 0.0, -st);
            let sm = sm.rotate(0.0, 45.0 * sx, 0.0).translate(sx * xs, ys_, zc + hw_c - xs - 0.05);
            stars.push(sm);
        }
    }
    let crest = arange(y0 + 1.6, y1 - 1.0, 2.0)
        .into_iter()
        .map(|y| sphere(cfg.pick(0.6, 0.75), cfg.seg(16)).translate(0.0, y, zc + hw_c + 2.3))
        .collect::<Vec<_>>();
    let cutg = if cfg.fdm {
        Vec::new()
    } else {
        arange(-hw_c + 1.0, hw_c, 1.4)
            .into_iter()
            .map(|x| bx(x - 0.15, x + 0.15, ys[0] - 1.2, ys[0] - 0.8, zc - bh + 0.1, zc - 0.1))
            .collect::<Vec<_>>()
    };
    beams[0] = diff(&beams[0], &cutg);
    parts.extend([canopy, sun]);
    parts.extend(beams);
    parts.extend(rays);
    parts.extend(stars);
    parts.extend(crest);
    // tiring-house screen on the post line, from the stage to the gallery soffit
    let yf = R_IN * C18 - 0.6;
    let zt = Z2 - 1.6;
    let scr = bx(-12.0, 12.0, yf, yf + 1.6, ZS - 0.01, zt + 0.01);
    let ops = vec![
        Opening { kind: "arch", u: -7.0, z0: ZS, w: 4.6, h: 11.0, ..Opening::default() },
        Opening { kind: "arch", u: 7.0, z0: ZS, w: 4.6, h: 11.0, ..Opening::default() },
        Opening { kind: "door", u: 0.0, z0: ZS, w: 6.0, h: 9.0, ..Opening::default() },
    ];
    let cuts = ops.iter().map(|o| opening_cut(cfg, o, 1.6).translate(0.0, yf, 0.0)).collect::<Vec<_>>();
    let scr = diff(&scr, &cuts);
    // curtain in the center opening: folds hanging from a rod
    let folds = arange(-3.0, 3.0, 1.0)
        .into_iter()
        .enumerate()
        .map(|(k, x)| bx(x, x + cfg.pick(1.0, 1.3), yf - (if k % 2 != 0 { 0.2 } else { -0.2 }), yf + 1.6, ZS - 0.01, ZS + 9.0))
        .collect::<Vec<_>>();
    let pil = [-12.0, 12.0].into_iter().map(|x| bx(x - 1.0, x + 1.0, yf - 0.8, yf + 1.6, ZS - 0.01, zt)).collect::<Vec<_>>();
    // #605: engaged columns flank the center opening, and a musicians' balcony over it on a 45-degree
    // cove with a turned-baluster front
    let cols = [-3.8, 3.8].into_iter().map(|x| column(cfg, x, yf - 0.2, ZS - 0.01, ZS + 10.6, 0.9, 0.4)).collect::<Vec<_>>();
    let zb = ZS + 10.6;
    let mut bal = vec![
        bx(-4.8, 4.8, yf - 2.6, yf + 0.5, zb, zb + 1.0),
        hull(&[bx(-4.8, 4.8, yf - 2.6, yf + 0.5, zb - 0.01, zb), bx(-4.8, 4.8, yf - 0.01, yf + 0.5, zb - 3.1, zb - 3.09)]),
    ];
    let rr = cfg.pick(0.8, 1.0);
    bal.push(bx(-4.8, 4.8, yf - 2.6, yf - 2.6 + rr, zb + 3.6, zb + 3.6 + rr));
    for x in linspace(-4.2, 4.2, 7) {
        bal.push(cyl(x, yf - 2.6 + rr / 2.0, zb + 0.99, cfg.pick(0.4, 0.5), 2.65, cfg.seg(12)));
    }
    for x in [-4.8 + rr / 2.0, 4.8 - rr / 2.0] {
        bal.push(bx(x - rr / 2.0, x + rr / 2.0, yf - 2.6, yf + 0.01, zb + 0.99, zb + 3.6 + rr));
    }
    parts.push(scr);
    parts.extend(folds);
    parts.extend(pil);
    parts.extend(cols);
    parts.extend(bal);
    union(&parts)
}

fn barrel(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let (r, h) = (2.2, 5.0);
    let body = cyl(x, y, ZG - 0.4, r, h + 0.4, cfg.seg(32));
    let belly = cyl(x, y, ZG + 1.5, r + 0.3, 1.4, cfg.seg(32));
    let hoops =
        [ZG + 0.4, ZG + h - 1.2].into_iter().map(|z| cyl(x, y, z, r + 0.2, cfg.pick(0.5, 0.8), cfg.seg(32))).collect::<Vec<_>>();
    union(&[vec![body, belly], hoops].concat())
}

/// #605: groundling bench: a plank seat on two trestle legs.
fn bench(cfg: &Cfg, x: f64, y: f64, yaw: f64) -> Manifold {
    let lw = cfg.pick(0.5, 0.65);
    let b = union(
        &[
            vec![bx(-4.0, 4.0, -0.9, 0.9, ZG + 2.4, ZG + 2.4 + cfg.pick(1.0, 1.3))],
            [-3.0, 3.0].into_iter().map(|u_| bx(u_ - lw, u_ + lw, -0.8, 0.8, ZG - 0.4, ZG + 2.41)).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    b.rotate(0.0, 0.0, yaw).translate(x, y, 0.0)
}

/// Stage throne facing the yard (-y): a stepped dais, a seat block, arms, a tall back with a
/// pointed crest and two ball finials.
fn throne(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    // dais
    let mut parts = vec![bx(x - 3.0, x + 3.0, y - 2.6, y + 2.6, z - 0.4, z + 0.8)];
    // seat
    parts.push(bx(x - 2.0, x + 2.0, y - 1.6, y + 1.8, z + 0.79, z + 4.0));
    let bt = cfg.pick(1.0, 1.2);
    // back
    parts.push(bx(x - 2.0, x + 2.0, y + 1.8 - bt, y + 1.8, z + 3.99, z + 10.0));
    // crest
    parts.push(hull(&[
        bx(x - 1.2, x + 1.2, y + 1.8 - bt, y + 1.8, z + 9.99, z + 10.0),
        bx(x - 0.2, x + 0.2, y + 1.8 - bt, y + 1.8, z + 11.6, z + 11.61),
    ]));
    // arms
    for xa in [x - 2.0, x + 2.0 - bt] {
        parts.push(bx(xa, xa + bt, y - 1.6, y + 1.8, z + 3.99, z + 6.0));
    }
    for xa in [x - 1.8, x + 1.8] {
        parts.push(sphere(0.7, cfg.seg(16)).translate(xa, y + 1.8 - bt / 2.0, z + 10.4));
    }
    union(&parts)
}

/// Property table: a top on four legs carrying a crown, a goblet and a property chest.
fn prop_table(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let lg = cfg.pick(0.9, 1.1);
    let (w, d, h) = (5.0, 3.0, 5.0);
    let mut parts = vec![bx(x - w / 2.0, x + w / 2.0, y - d / 2.0, y + d / 2.0, z + h - 1.0, z + h)];
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            parts.push(bx(
                x + sx * (w / 2.0 - 0.7) - lg / 2.0,
                x + sx * (w / 2.0 - 0.7) + lg / 2.0,
                y + sy * (d / 2.0 - 0.7) - lg / 2.0,
                y + sy * (d / 2.0 - 0.7) + lg / 2.0,
                z - 0.4,
                z + h - 0.99,
            ));
        }
    }
    let zt = z + h;
    let cw = cfg.pick(0.5, 0.9);
    let mut crown = &cyl(x - 1.2, y, zt - 0.05, 1.1, 1.0, cfg.seg(24)) - &cyl(x - 1.2, y, zt + 0.3, 1.1 - cw, 1.0, cfg.seg(24));
    // five points round the band
    if !cfg.fdm {
        crown = &crown
            + &union(
                &(0..5)
                    .map(|k| {
                        hull(&[bx(-0.3, 0.3, -0.25, 0.25, 0.0, 0.01), bx(-0.05, 0.05, -0.25, 0.25, 0.8, 0.81)])
                            .translate(1.1 - 0.25, 0.0, zt + 0.94)
                            .rotate(0.0, 0.0, 72.0 * k as f64)
                            .translate(x - 1.2, y, 0.0)
                    })
                    .collect::<Vec<_>>(),
            );
    }
    let goblet = union(&[
        cyl(x + 1.4, y - 0.5, zt - 0.05, 0.6, 0.4, cfg.seg(16)),
        cyl(x + 1.4, y - 0.5, zt, cfg.pick(0.25, 0.45), 1.0, cfg.seg(12)),
        cone(x + 1.4, y - 0.5, zt + 0.95, 0.4, 0.65, 0.9, cfg.seg(16)),
    ]);
    union(&[parts, vec![crown, goblet]].concat())
}

/// Orange-seller's handcart in the yard: a plank bed with low sides on two spoked wheels, two
/// shafts resting on the ground, heaped with oranges.
fn handcart(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let (l, wd) = (7.0, 4.4);
    let zb = z + 2.6;
    let wt = cfg.pick(0.7, 1.0);
    let bed = &bx(x - l / 2.0, x + l / 2.0, y - wd / 2.0, y + wd / 2.0, zb, zb + 1.8)
        - &bx(x - l / 2.0 + wt, x + l / 2.0 - wt, y - wd / 2.0 + wt, y + wd / 2.0 - wt, zb + 0.8, zb + 3.0);
    let (r, ww) = (2.6, cfg.pick(0.7, 1.0));
    let mut wheels: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let ya = y + s * (wd / 2.0 + 0.1);
        let mut rim = cyl_y(x + 0.8, z + r - 0.4, r, ya - ww / 2.0 * (1.0 - s), ya + ww / 2.0 * (1.0 + s), cfg.seg(32));
        let hub = cyl_y(x + 0.8, z + r - 0.4, 0.8, ya - ww * (1.0 - s) / 2.0 - 0.3, ya + ww * (1.0 + s) / 2.0 + 0.3, cfg.seg(16));
        // spokes: cut the wheel disc into a rim and six spokes
        if !cfg.fdm {
            let disc_cut = cyl_y(x + 0.8, z + r - 0.4, r - 0.7, ya - 2.0, ya + 2.0, cfg.seg(32));
            let spokes = union(
                &(0..6)
                    .map(|k| {
                        bx(-0.25, 0.25, -2.0, 2.0, -r, r).rotate(0.0, 30.0 * k as f64, 0.0).translate(x + 0.8, ya, z + r - 0.4)
                    })
                    .collect::<Vec<_>>(),
            );
            rim = &rim - &(&disc_cut - &spokes);
        }
        wheels.extend([rim, hub]);
    }
    let axle = cyl_y(x + 0.8, z + r - 0.4, cfg.pick(0.45, 0.6), y - wd / 2.0 - 0.2, y + wd / 2.0 + 0.2, cfg.seg(12));
    let rs = cfg.r_haft(0.5);
    let shafts = [-1.6, 1.6]
        .into_iter()
        .map(|sy| rod(v(x - l / 2.0 + 0.6, y + sy, zb + 0.4), v(x - l / 2.0 - 4.6, y + sy * 1.2, z + 0.1), rs, cfg.seg(24)))
        .collect::<Vec<_>>();
    let legs = [-1.6, 1.6]
        .into_iter()
        .map(|sy| bx(x - l / 2.0 + 0.4, x - l / 2.0 + 1.4, y + sy - 0.5, y + sy + 0.5, z - 0.4, zb + 0.01))
        .collect::<Vec<_>>();
    let oranges = [
        [-2.0, -0.8, 0.0],
        [-0.6, -0.9, 0.0],
        [0.8, -0.8, 0.0],
        [2.0, -0.8, 0.0],
        [-2.0, 0.7, 0.0],
        [-0.6, 0.8, 0.0],
        [0.8, 0.7, 0.0],
        [2.0, 0.8, 0.0],
        [-1.3, 0.0, 0.9],
        [0.1, -0.1, 0.9],
        [1.4, 0.0, 0.9],
        [-0.6, 0.0, 1.7],
        [0.8, 0.0, 1.7],
    ]
    .into_iter()
    .map(|[dx, dy, dz]| sphere(0.75, cfg.seg(16)).translate(x + dx, y + dy, zb + 1.2 + dz))
    .collect::<Vec<_>>();
    union(&[vec![bed, axle], wheels, shafts, legs, oranges].concat())
}

/// Plank bench for the groundlings, along x.
fn yard_bench(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64) -> Manifold {
    let st = cfg.pick(0.9, 1.1);
    let et = cfg.pick(0.9, 1.2);
    union(
        &[
            vec![bx(x - l / 2.0, x + l / 2.0, y - 1.2, y + 1.2, z + 3.6 - st, z + 3.6)],
            [x - l / 2.0 + 0.6, x + l / 2.0 - 0.6 - et]
                .into_iter()
                .map(|xa| bx(xa, xa + et, y - 0.9, y + 0.9, z - 0.4, z + 3.6 - st + 0.01))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    )
}

/// Cut through the upper gallery over the entrance, so the door opens into the yard.
fn entrance_passage() -> Manifold {
    bx(-5.0, 5.0, -(R_WI * C18 + 0.3), -(R_IN - 2.0) * C18, ZG + 0.01, ZG + 31.0)
}

/// Face-local framed playbill: a board in a molded frame with three raised text lines and a
/// mask roundel.
fn playbill(cfg: &Cfg, u_: f64, zc: f64) -> Manifold {
    let t = cfg.pick(0.6, 1.0);
    let fw = cfg.pick(0.8, 1.1);
    let frame = &bx(u_ - 3.0, u_ + 3.0, -1.0, 0.3, zc - 6.0, zc + 6.0)
        - &bx(u_ - 3.0 + fw, u_ + 3.0 - fw, -2.0, -0.4, zc - 6.0 + fw, zc + 6.0 - fw);
    let lines = [zc - 4.2, zc - 2.6, zc - 1.0]
        .into_iter()
        .map(|z| bx(u_ - 1.6, u_ + 1.6, -0.7, -0.3, z, z + t * 0.8))
        .collect::<Vec<_>>();
    let mask = cyl_y(u_, zc + 2.6, 1.5, -1.0, -0.3, cfg.seg(24));
    let eyes = [-1.0, 1.0].into_iter().map(|s| cyl_y(u_ + s * 0.6, zc + 2.9, 0.3, -1.2, -0.8, cfg.seg(12))).collect::<Vec<_>>();
    union(&[vec![diff(&(&frame + &mask), &eyes)], lines].concat())
}

fn theatre(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // #605, moved clear of the handcart
    // stage; throne clear of the balcony
    let parts = vec![
        plate(cfg, HX, HY, rng, 4.2),
        outer_wall(cfg),
        galleries(cfg),
        stage(cfg),
        barrel(cfg, -12.0, -12.0),
        barrel(cfg, -8.4, -14.6),
        bench(cfg, -15.0, -3.0, -75.0),
        bench(cfg, 16.0, -1.0, 75.0),
        throne(cfg, 0.0, 18.4, ZS),
        prop_table(cfg, -6.0, 16.0, ZS),
        handcart(cfg, 11.0, -10.0, ZG),
        yard_bench(cfg, 0.0, -4.0, ZG, 8.0),
        yard_bench(cfg, -3.0, 0.4, ZG, 6.0),
    ];
    let m = diff(&union(&parts), &[entrance_passage()]);
    let ap = R_OUT * C18;
    let extra = vec![
        playhouse_on_face(&playbill(cfg, 0.0, ZG + 13.0), FRONT - 36.0, ap),
        playhouse_on_face(&playbill(cfg, 0.0, ZG + 13.0), FRONT + 36.0, ap),
        playhouse_on_face(&crest(cfg, 0.0, ZG + 35.0, 0.42, 0.6), FRONT, ap),
    ];
    union(&[vec![m], extra].concat())
}

/// Removable decagonal roof ring: 45-degree undersides between flat bearings on the wall top
/// and the ring beam, slate courses on the top, a locating lip, and the hut with its flag.
fn roof(cfg: &Cfg) -> Manifold {
    let (r_o, r_i) = (R_OUT + 1.3, R_IN - 2.0);
    // outer bearing (wall top) inner edge
    let r_wb = R_WI - 0.2;
    // inner bearing (ring beam) outer edge
    let r_bb = R_IN + 1.2;
    let r_a = (r_wb + r_bb) / 2.0;
    // underside apex
    let za = HG + (r_wb - r_bb) / 2.0;
    // vertical thickness at the eaves
    let th = 2.4;
    // top apex (45 degrees from the outer eave)
    let zt_a = HG + th + (r_o - r_a);
    // top surface coursed in slate rows: a 0.35 mm step every 2.4 mm along each slope
    let mut top: Vec<[f64; 2]> = Vec::new();
    let row = 2.4 / 2.0_f64.sqrt();
    let rr = arange(r_o, r_a, -row);
    // outer slope, eave -> apex
    for r in rr.iter().copied() {
        let z = HG + th + (r_o - r);
        if r != r_o {
            top.extend([[r, z - 0.35], [r, z]]);
        } else {
            top.push([r, z]);
        }
    }
    top.push([r_a, zt_a]);
    let rr = arange(r_a - row, r_i, -row);
    // inner slope, apex -> eave
    for r in rr.iter().copied() {
        let z = zt_a - (r_a - r);
        top.extend([[r, z + 0.35 * 0.0], [r, z - 0.35]]);
    }
    let z_ie = zt_a - (r_a - r_i);
    top.push([r_i, z_ie]);
    let prof = [vec![[r_i, HG], [r_bb, HG], [r_a, za], [r_wb, HG], [r_o, HG]], top].concat();
    // profile must be counter-clockwise in (r, z): underside left->right, then the top right->left
    let roof = playhouse_ring(&prof);
    // locating lip inside the outer wall
    // rises into the sloped underside
    let lip = playhouse_ring(&[
        [R_WI - CLEAR - 1.6, HG - 3.0],
        [R_WI - CLEAR, HG - 3.0],
        [R_WI - CLEAR, HG + 3.0],
        [R_WI - CLEAR - 1.6, HG + 3.0],
    ]);
    // hut over the stage with a flagpole and a swallow-tailed flag
    let (hx0, hx1) = (-4.0, 4.0);
    let (hy0, hy1) = (25.0, 32.0);
    let zb = HG + 3.6;
    let zh = HG + 12.0;
    let hut = bx(hx0, hx1, hy0, hy1, zb, zh);
    let xz = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]);
    let hroof =
        prism_on(&[[hx0 - 0.8, zh - 0.01], [hx1 + 0.8, zh - 0.01], [0.0, zh + 4.8]], -hy1 - 0.8, -hy0 + 0.8, xz, V3::splat(0.0));
    let door = bx(-1.4, 1.4, hy0 - 1.0, hy0 + 0.6, zb + 2.0, zb + 7.0);
    let pole = cyl(0.0, (hy0 + hy1) / 2.0, zh, cfg.pick(0.5, 0.6), 16.0, cfg.seg(16));
    let knob = sphere(0.9, cfg.seg(16)).translate(0.0, (hy0 + hy1) / 2.0, zh + 16.2);
    let ft = cfg.pick(0.7, 1.0);
    let yc = (hy0 + hy1) / 2.0;
    let flag = prism_on(
        &[[0.4, zh + 15.4], [8.0, zh + 15.4], [6.0, zh + 13.2], [8.0, zh + 11.0], [0.4, zh + 11.0]],
        -yc - ft / 2.0,
        -yc + ft / 2.0,
        xz,
        V3::splat(0.0),
    );
    // hip rolls along every vertex line and ridge rolls round the apex
    let hr = cfg.pick(0.7, 0.8);
    let mut rolls: Vec<Manifold> = Vec::new();
    for k in 0..N {
        let a = (36.0 * k as f64).to_radians();
        let p = |r: f64, z: f64| [r * a.cos(), r * a.sin(), z];
        rolls.push(rod(V3(p(r_o - 0.4, HG + th - 0.1)), V3(p(r_a, zt_a)), hr, cfg.seg(12)));
        rolls.push(rod(V3(p(r_a, zt_a)), V3(p(r_i + 0.4, z_ie - 0.1)), hr, cfg.seg(12)));
        rolls.push(at(&sphere(hr * 1.4, cfg.seg(16)), V3(p(r_a, zt_a))));
    }
    let ridge = playhouse_ring(
        &linspace_open(0.0, 2.0 * PI, 16).map(|t| [r_a + 0.9 * t.cos(), zt_a - 0.2 + 0.9 * t.sin()]).collect::<Vec<_>>(),
    );
    union(&[vec![roof, lip, diff(&hut, &[door]), hroof, pole, knob, flag, ridge], rolls].concat())
}
