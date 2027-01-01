//! Royal Capital (#209): Triumphal Arch (`capital_city_arch`, #226).
//!
//! A monumental city arch, 3x1 squares, one print. The road runs along Y through the central arch
//! (front = -Y). Dressed limestone throughout:
//!
//! ```text
//! - a 27 mm wide, 39.5 mm tall central arch and two 9 x 21.5 mm side arches, each with a proud
//!   voussoir ring, keystone and impost blocks; transverse ribs under the central vault;
//! - four engaged columns on each face (on pedestals, fluted shafts on resin, flared capitals
//!   with abaci) carrying an entablature: architrave, frieze with triglyph blocks and a cornice
//!   with a 45-degree bed mold;
//! - relief panels (original designs) over the side arches on both faces: a trophy (round shield
//!   with a boss over two crossed spears and a crested helm) and a laurel wreath with ribbon ends
//!   round a five-point star; the royal crest (capital_kit.crest) on the central keystone;
//! - an attic story with a molded tablet on each face carrying an incised inscription
//!   (front "PAX ET GLORIA", back "REX ET POPVLVS"), framed by pilaster blocks;
//! - a flat, paved roof 74 x 22 mm (the attic stands out over the cornice) with low corner plinths, so figures (25 mm bases) can stand
//!   on it;
//! - a flagstone plate with a cobbled road through the central arch.
//! ```
//!
//! Frame: x across the road, y along it; everything stays inside 76.2 x 25.4 mm.
use crate::geom::V3;
use crate::kits::capital::{ashlar, crest, relief};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::village::{arange, at, bx, cyl, cyl_y, cylinder, diff, hull, sphere, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// arch block half-sizes (body)
const BX: f64 = 37.5;
/// arch block half-sizes (body)
const BY: f64 = 8.4;
/// roof
const ZTOP: f64 = 65.0;
const ZG: f64 = 2.0;
/// pedestal top, capital base, entablature base
const ZENT: f64 = 44.6;
/// central arch half-width, springing
const CW: f64 = 13.5;
/// central arch half-width, springing
const CS: f64 = 26.0;
const VD: f64 = 3.0;
/// side arch center, half-width, springing
const SX: f64 = 27.0;
/// side arch center, half-width, springing
const SW: f64 = 4.5;
/// side arch center, half-width, springing
const SS: f64 = 17.0;
/// engaged column centers
const COLS: [f64; 4] = [-34.4, -18.0, 18.0, 34.4];
/// column radius
const CR: f64 = 2.0;
/// pedestal top, capital base, entablature base
const ZPED: f64 = 9.0;
/// pedestal top, capital base, entablature base
const ZCAP: f64 = 42.0;
/// frieze, cornice, attic base
const ZFR: f64 = 47.0;
/// frieze, cornice, attic base
const ZCOR: f64 = 49.6;
/// frieze, cornice, attic base
const ZATT: f64 = 51.8;
/// attic stands proud of the body faces, over the cornice
const AP: f64 = 2.6;
/// niche half-width, sill, springing of its round head
const NW: f64 = 3.6;
/// niche half-width, sill, springing of its round head
const NZ0: f64 = 10.0;
/// niche half-width, sill, springing of its round head
const NZS: f64 = 31.0;
const HX: f64 = 38.1;
const HY: f64 = 12.7;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(226);
    let blk = bx(-BX, BX, -BY, BY, 0.0, ZTOP);
    let [fr, fcut, flate] = facade(cfg, "PAX ET GLORIA", &mut rng, false);
    let [bk, bcut, blate] = facade(cfg, "REX ET POPVLVS", &mut rng, true);
    let mut m = union(&[blk, face_xf(&fr, "front", -BX, BX, -BY, BY), face_xf(&bk, "back", -BX, BX, -BY, BY)]);
    // end faces: plain ashlar with a pilaster strip
    for f in ["left", "right"] {
        let t = ashlar(cfg, 2.0 * BY, ZG + 0.01, ZENT - 0.2, &mut rng, 3.2, [5.6, 7.4], 0.0);
        m = union(&[m.clone(), face_xf(&t, f, -BX, BX, -BY, BY)]);
    }
    let mut cuts = vec![face_xf(&fcut, "front", -BX, BX, -BY, BY), face_xf(&bcut, "back", -BX, BX, -BY, BY)];
    cuts.extend([
        arch_void(cfg, 0.0, CW, CS, -BY - 5.0, BY + 5.0, 0.0).rotate(0.0, 0.0, 0.0),
        arch_void(cfg, -SX, SW, SS, -BY - 5.0, BY + 5.0, 0.0),
        arch_void(cfg, SX, SW, SS, -BY - 5.0, BY + 5.0, 0.0),
    ]);
    // end-face niches are resin only (see detail pass below)
    if !cfg.fdm {
        for f in ["left", "right"] {
            cuts.push(face_xf(&niche_shape(cfg, 0.0, -1.0, 2.8), f, -BX, BX, -BY, BY));
        }
    }
    let m = diff(&m, &cuts);
    // panel reliefs go in after the panel fields are sunk
    let mut m = union(&[m, face_xf(&flate, "front", -BX, BX, -BY, BY), face_xf(&blate, "back", -BX, BX, -BY, BY)]);
    // detail pass: framed niches with statues of original design on the two end faces. Resin only: the
    // FDM-sized figure sampled thin and main's FDM arch already sits at the 1% thin limit
    if !cfg.fdm {
        m = union(
            &[
                vec![m],
                [["left", "sword"], ["right", "scroll"]]
                    .into_iter()
                    .map(|[f, k]| face_xf(&union(&[niche_frame(cfg), niche_statue(cfg, k)]), f, -BX, BX, -BY, BY))
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        );
    }
    // transverse ribs under the central vault
    let seg = cfg.seg(128);
    let ribs = [-5.0, 0.0, 5.0]
        .into_iter()
        .map(|y| {
            &(&cyl_y(0.0, CS, CW + 0.01, y - 0.8, y + 0.8, seg) - &cyl_y(0.0, CS, CW - 0.7, y - 1.0, y + 1.0, seg))
                ^ &bx(-30.0, 30.0, -20.0, 20.0, CS, 100.0)
        })
        .collect::<Vec<_>>();
    let m = union(&[vec![m], ribs].concat());
    // roof: paving joints and four corner plinths for statues
    let rj = if cfg.fdm {
        Vec::new()
    } else {
        flag_joints(cfg, -BX + 1.6, BX - 1.6, -BY - AP + 1.6, BY + AP - 1.6, ZTOP, &mut rng, 5.0, &[])
    };
    let m = diff(&m, &rj);
    let mut plinths: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (cx, cy) = (sx * (BX - 2.2), sy * (BY + AP - 2.2));
            plinths.push(hull(&[
                bx(cx - 1.8, cx + 1.8, cy - 1.8, cy + 1.8, ZTOP - 0.01, ZTOP + 1.4),
                bx(cx - 1.4, cx + 1.4, cy - 1.4, cy + 1.4, ZTOP + 1.8, ZTOP + 1.81),
            ]));
        }
    }
    let m = union(&[vec![plate(cfg, &mut rng), m], plinths].concat());
    Ok(Built { pieces: vec![("arch", &m ^ &bx(-HX, HX, -HY, HY, -1.0, 200.0))], info: Vec::new() })
}

fn arch_void(cfg: &Cfg, u: f64, hw: f64, zs: f64, y0: f64, y1: f64, grow: f64) -> Manifold {
    let head = &cyl_y(u, zs, hw + grow, y0, y1, cfg.seg(128)) ^ &bx(u - hw - grow - 1.0, u + hw + grow + 1.0, y0, y1, zs, 200.0);
    &head + &bx(u - hw - grow, u + hw + grow, y0, y1, -1.0, zs + 0.01)
}

/// Face-local voussoir ring with keystone and impost blocks; joints on resin.
fn arch_ring(cfg: &Cfg, u_: f64, hw: f64, zs: f64, vd: f64, n: i64) -> Manifold {
    let seg = cfg.seg(128);
    let r = &(&cyl_y(u_, zs, hw + vd, -0.6, 0.3, seg) - &cyl_y(u_, zs, hw, -1.0, 1.0, seg))
        ^ &bx(u_ - 40.0, u_ + 40.0, -1.0, 1.0, zs, 200.0);
    let key = hull(&[
        bx(u_ - 1.3, u_ + 1.3, -1.0, 0.3, zs + hw - 0.2, zs + hw + 0.01),
        bx(u_ - 2.0, u_ + 2.0, -1.0, 0.3, zs + hw + vd + 0.3, zs + hw + vd + 0.31),
    ]);
    let imp =
        vec![bx(u_ - hw - vd - 0.4, u_ - hw, -0.9, 0.3, zs - 1.8, zs), bx(u_ + hw, u_ + hw + vd + 0.4, -0.9, 0.3, zs - 1.8, zs)];
    let mut m = union(&[vec![r, key], imp].concat());
    if !cfg.fdm {
        let mut cuts: Vec<Manifold> = Vec::new();
        for i in 1..n {
            let a = PI * i as f64 / n as f64;
            if (a - PI / 2.0).abs() < 0.25 {
                continue;
            }
            let j = bx(-0.17, 0.17, -2.0, 2.0, hw - 1.0, hw + vd + 1.0).rotate(0.0, (PI / 2.0 - a).to_degrees(), 0.0);
            cuts.push(&j.translate(u_, 0.0, zs) ^ &bx(u_ - 40.0, u_ + 40.0, -2.0, 2.0, zs + 0.5, 200.0));
        }
        m = diff(&m, &cuts);
    }
    m
}

/// Engaged column: pedestal with base and cap moldings, fluted half-shaft, capital, abacus.
fn column(cfg: &Cfg, u_: f64) -> Manifold {
    let parts = vec![
        bx(u_ - CR - 1.2, u_ + CR + 1.2, -2.0, 0.3, ZG - 0.01, ZPED - 1.0),
        hull(&[
            bx(u_ - CR - 1.2, u_ + CR + 1.2, -2.0, 0.3, ZPED - 1.01, ZPED - 1.0),
            bx(u_ - CR - 0.6, u_ + CR + 0.6, -1.4, 0.3, ZPED, ZPED + 0.01),
        ]),
    ];
    let seg = cfg.seg(64);
    let base = &cyl(u_, 0.0, ZPED - 0.01, CR + 0.6, 0.7, seg) + &cylinder(0.6, CR + 0.6, CR, seg).translate(u_, 0.0, ZPED + 0.68);
    let shaft = cyl(u_, 0.0, ZPED + 1.2, CR, ZCAP - ZPED - 1.2, seg);
    let cap = cylinder(1.2, CR, CR + 0.9, seg).translate(u_, 0.0, ZCAP - 0.01);
    let aba = bx(u_ - CR - 1.1, u_ + CR + 1.1, -CR - 1.1, 0.3, ZCAP + 1.19, ZENT);
    let mut col = &union(&[base, shaft, cap]) ^ &bx(u_ - 10.0, u_ + 10.0, -10.0, 0.3, 0.0, 200.0);
    if !cfg.fdm {
        let mut fl: Vec<Manifold> = Vec::new();
        // three broad flutes: the arrises stay ~1 mm wide
        for k in 1..4 {
            let a = PI * k as f64 / 4.0;
            let f = cyl(u_ + (CR + 0.05) * a.cos(), -(CR + 0.05) * a.sin(), ZPED + 2.0, 0.35, ZCAP - ZPED - 3.0, 16);
            fl.push(f);
        }
        col = diff(&col, &fl);
    }
    union(&[parts, vec![col, aba]].concat())
}

/// Raised molded frame round a recessed panel field. Returns (frame, field_cut).
fn panel_frame(cfg: &Cfg, u: f64, z0: f64, z1: f64, w: f64) -> [Manifold; 2] {
    let fw = cfg.pick(1.0, 1.2);
    let outer = bx(u - w / 2.0, u + w / 2.0, -0.7, 0.3, z0, z1);
    let inner = bx(u - w / 2.0 + fw, u + w / 2.0 - fw, -2.0, 0.31, z0 + fw, z1 - fw);
    // 0.35 recess into the wall
    let field = bx(u - w / 2.0 + fw, u + w / 2.0 - fw, -1.0, 0.35, z0 + fw, z1 - fw);
    [&outer - &inner, field]
}

/// Round shield with a boss over two crossed spears, a crested helm above it.
fn trophy(cfg: &Cfg, u_: f64, zc: f64) -> Manifold {
    let sr = cfg.pick(0.45, 0.55);
    let mut parts: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let a = [u_ - s * 3.0, zc - 5.2];
        let b = [u_ + s * 3.0, zc + 5.2];
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let ang = (b[1] - a[1]).atan2(b[0] - a[0]).to_degrees();
        let shaft = bx(0.0, l, -0.35 - sr, 0.3, -sr, sr).rotate(0.0, -ang, 0.0).translate(a[0], 0.0, a[1]);
        let (dx, dz) = ((b[0] - a[0]) / l, (b[1] - a[1]) / l);
        let tip = relief(
            &[[b[0] - dz * 0.9, b[1] + dx * 0.9], [b[0] + dx * 2.2, b[1] + dz * 2.2], [b[0] + dz * 0.9, b[1] - dx * 0.9]],
            0.7,
            0.3,
        );
        parts.extend([shaft, tip]);
    }
    let shield = cyl_y(u_, zc - 0.5, 3.3, -0.9, 0.3, 48);
    let rim = &cyl_y(u_, zc - 0.5, 3.3, -1.25, -0.5, 48) - &cyl_y(u_, zc - 0.5, 3.3 - cfg.pick(0.6, 0.9), -2.0, 0.0, 48);
    let boss = sphere(1.1, 24).scale(1.0, 0.7, 1.0).translate(u_, -0.9, zc - 0.5);
    let helm = union(&[
        &cyl_y(u_, zc + 4.6, 1.6, -0.9, 0.3, 32) ^ &bx(u_ - 2.0, u_ + 2.0, -2.0, 1.0, zc + 4.6, zc + 7.0),
        bx(u_ - 1.6, u_ + 1.6, -0.9, 0.3, zc + 3.4, zc + 4.61),
    ]);
    let crest = relief(&[[u_ - 0.5, zc + 6.1], [u_ + 0.5, zc + 6.1], [u_ + 2.0, zc + 7.4], [u_ - 0.6, zc + 7.0]], 1.1, 0.3);
    union(&[parts, vec![shield, rim, boss, helm, crest]].concat())
}

/// Laurel wreath of paired leaves round a five-point star, with two ribbon ends.
fn wreath(cfg: &Cfg, u_: f64, zc: f64, r: f64) -> Manifold {
    let mut leaves: Vec<Manifold> = Vec::new();
    let n = 16;
    for i in 0..n {
        let a = PI * 2.0 * i as f64 / n as f64;
        // opening at the bottom where the ribbon ties
        if (a.cos() + 1.0).abs() < 0.15 {
            continue;
        }
        for side in [-1.0, 1.0] {
            let rr = r + side * 0.55;
            let (x, z) = (u_ + rr * a.cos(), zc + rr * a.sin());
            let lf = ({
                let q = cfg.choose([0.55, 0.45, 1.0], [0.7, 0.6, 1.1]);
                sphere(1.0, 16).scale(q[0], q[1], q[2])
            })
            .rotate(0.0, (-a).to_degrees() + side * 25.0, 0.0)
            .translate(x, -0.25, z);
            leaves.push(lf);
        }
    }
    let ribbon = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            relief(
                &(if s > 0.0 {
                    vec![
                        [u_ - 0.3, zc - r - 0.3],
                        [u_ + 0.3, zc - r - 0.3],
                        [u_ + s * 2.4, zc - r - 3.0],
                        [u_ + s * 1.4, zc - r - 3.2],
                    ]
                } else {
                    vec![
                        [u_ - 0.3, zc - r - 0.3],
                        [u_ + 0.3, zc - r - 0.3],
                        [u_ + s * 1.4, zc - r - 3.2],
                        [u_ + s * 2.4, zc - r - 3.0],
                    ]
                }),
                0.6,
                0.3,
            )
        })
        .collect::<Vec<_>>();
    let knot = sphere(0.8, 16).scale(1.0, 0.6, 1.0).translate(u_, -0.3, zc - r);
    let mut pts: Vec<[f64; 2]> = Vec::new();
    for i in 0..10 {
        let a = PI / 2.0 + i as f64 * PI / 5.0;
        let rr = if i % 2 == 0 { 2.0 } else { 0.85 };
        pts.push([u_ + rr * a.cos(), zc + rr * a.sin()]);
    }
    let star = relief(&pts, 0.8, 0.3);
    union(&[leaves, ribbon, vec![knot, star]].concat())
}

/// Incised capitals (a simple stroke alphabet) centerd at (uc, zc), face-local. Returns the
/// cutter. Stroke width 0.55 mm resin, 0.75 mm FDM.
fn inscription(cfg: &Cfg, text: &str, uc: f64, zc: f64, h: f64, depth: f64) -> Manifold {
    let s = h / 4.0;
    let (cw, gap) = (2.0 * s, 0.9 * s);
    let sw = cfg.pick(0.55, 0.75);
    let n = text.len() as f64;
    /// The strokes of a letter on a grid 2 wide and 4 high.
    fn strokes(c: char) -> Vec<Vec<[f64; 2]>> {
        match c {
            'A' => vec![vec![[0.0, 0.0], [1.0, 4.0], [2.0, 0.0]], vec![[0.5, 2.0], [1.5, 2.0]]],
            'E' => vec![vec![[2.0, 0.0], [0.0, 0.0], [0.0, 4.0], [2.0, 4.0]], vec![[0.0, 2.0], [1.5, 2.0]]],
            'G' => vec![vec![[2.0, 3.4], [2.0, 4.0], [0.0, 4.0], [0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [1.1, 2.0]]],
            'I' => vec![vec![[1.0, 0.0], [1.0, 4.0]]],
            'L' => vec![vec![[0.0, 4.0], [0.0, 0.0], [2.0, 0.0]]],
            'O' => vec![vec![[0.0, 0.0], [2.0, 0.0], [2.0, 4.0], [0.0, 4.0], [0.0, 0.0]]],
            'P' => vec![vec![[0.0, 0.0], [0.0, 4.0], [2.0, 4.0], [2.0, 2.0], [0.0, 2.0]]],
            'R' => vec![vec![[0.0, 0.0], [0.0, 4.0], [2.0, 4.0], [2.0, 2.0], [0.0, 2.0]], vec![[0.8, 2.0], [2.0, 0.0]]],
            'S' => vec![vec![[2.0, 4.0], [0.0, 4.0], [0.0, 2.0], [2.0, 2.0], [2.0, 0.0], [0.0, 0.0]]],
            'T' => vec![vec![[0.0, 4.0], [2.0, 4.0]], vec![[1.0, 4.0], [1.0, 0.0]]],
            'V' => vec![vec![[0.0, 4.0], [1.0, 0.0], [2.0, 4.0]]],
            'X' => vec![vec![[0.0, 0.0], [2.0, 4.0]], vec![[0.0, 4.0], [2.0, 0.0]]],
            _ => Vec::new(),
        }
    }
    let mut x = uc - (n * cw + (n - 1.0) * gap) / 2.0;
    let mut cuts = Vec::new();
    for c in text.chars() {
        for line in strokes(c) {
            for w in line.windows(2) {
                cuts.push(hull(&[w[0], w[1]].map(|[a, b]| {
                    let (px, pz) = (x + a * s, zc - h / 2.0 + b * s);
                    bx(px - sw / 2.0, px + sw / 2.0, -1.0, depth, pz - sw / 2.0, pz + sw / 2.0)
                })));
            }
        }
        x += cw + gap;
    }
    union(&cuts)
}

/// All the relief on one long face, face-local (u along the face, 0 at the center).
fn facade(cfg: &Cfg, text: &str, rng: &mut Rng, mirror_panels: bool) -> [Manifold; 3] {
    let l = 2.0 * BX;
    // wall ashlar between the columns, the arches cleared
    let t = ashlar(cfg, l, ZG + 0.01, ZENT - 0.2, rng, 3.2, [5.6, 7.4], 0.0);
    let mut clear = vec![
        arch_void(cfg, 0.0, CW, CS, -3.0, 3.0, VD + 0.5),
        arch_void(cfg, -SX, SW, SS, -3.0, 3.0, VD + 0.5),
        arch_void(cfg, SX, SW, SS, -3.0, 3.0, VD + 0.5),
    ];
    for u_ in COLS {
        clear.push(bx(u_ - CR - 1.4, u_ + CR + 1.4, -3.0, 3.0, 0.0, 200.0));
    }
    for s in [-1.0, 1.0] {
        clear.push(bx(s * SX - 4.6, s * SX + 4.6, -3.0, 3.0, 24.6, 41.4));
    }
    clear.push(bx(-6.0, 6.0, -3.0, 3.0, CS + CW - 1.0, ZENT));
    let t = diff(&t, &clear);
    let mut parts =
        vec![t, arch_ring(cfg, 0.0, CW, CS, VD, 15), arch_ring(cfg, -SX, SW, SS, 2.4, 7), arch_ring(cfg, SX, SW, SS, 2.4, 7)];
    for u_ in COLS {
        parts.push(column(cfg, u_));
    }
    // relief panels over the side arches
    let mut cuts: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let [fr, field] = panel_frame(cfg, s * SX, 25.0, 41.0, 9.0);
        parts.push(fr);
        cuts.push(field);
    }
    let side = if mirror_panels { SX } else { -SX };
    let late = vec![trophy(cfg, side, 33.0).translate(0.0, 0.35, 0.0), wreath(cfg, -side, 33.0, 3.6).translate(0.0, 0.35, 0.0)];
    // crest above the keystone
    // too small to hold a 1 mm minimum feature
    if !cfg.fdm {
        parts.push(crest(cfg, 0.0, CS + CW + VD + 4.0, 0.55, 0.6));
    }
    // entablature: architrave (two fasciae), frieze with triglyph blocks, cornice with bed mold
    let mut ent = vec![
        bx(-l / 2.0, l / 2.0, -2.7, 0.3, ZENT, ZENT + 1.2),
        bx(-l / 2.0, l / 2.0, -3.0, 0.3, ZENT + 1.2, ZFR),
        bx(-l / 2.0, l / 2.0, -2.6, 0.3, ZFR, ZCOR),
    ];
    for u_ in arange(-l / 2.0 + 2.0, l / 2.0 - 1.0, 4.2) {
        ent.push(bx(u_ - 0.8, u_ + 0.8, -3.0, 0.3, ZFR + 0.3, ZCOR - 0.3));
    }
    ent.push(hull(&[
        bx(-l / 2.0, l / 2.0, -2.6, 0.3, ZCOR, ZCOR + 0.01),
        bx(-l / 2.0, l / 2.0, -4.0, 0.3, ZCOR + 1.4, ZCOR + 1.41),
    ]));
    ent.push(bx(-l / 2.0, l / 2.0, -4.0, 0.3, ZCOR + 1.4, ZATT));
    parts.extend(ent);
    // attic (its face AP proud of the body): pilaster blocks over the columns, tablet with a
    // molded border and the inscription, crowned by a 45-degree molding
    let mut att = vec![bx(-l / 2.0, l / 2.0, -AP, 0.3, ZATT - 0.01, ZTOP)];
    for u_ in COLS {
        att.push(bx(u_ - 2.6, u_ + 2.6, -0.8, 0.3, ZATT, ZTOP - 1.6).translate(0.0, -AP, 0.0));
    }
    att.push(bx(-26.0, 26.0, -0.9, 0.3, ZATT + 2.2, ZTOP - 3.6).translate(0.0, -AP, 0.0));
    att.push(bx(-27.0, 27.0, -0.5, 0.3, ZATT + 1.2, ZTOP - 2.6).translate(0.0, -AP, 0.0));
    att.push(hull(&[
        bx(-l / 2.0, l / 2.0, -AP - 0.01, 0.3, ZTOP - 2.4, ZTOP - 2.39),
        bx(-l / 2.0, l / 2.0, -AP - 1.4, 0.3, ZTOP - 1.0, ZTOP - 0.99),
    ]));
    att.push(bx(-l / 2.0, l / 2.0, -AP - 1.4, 0.3, ZTOP - 1.0, ZTOP));
    parts.extend(att);
    let zc = (ZATT + 2.2 + ZTOP - 3.6) / 2.0;
    cuts.push(inscription(cfg, text, 0.0, zc, 4.4, 0.35).translate(0.0, -0.9 - AP, 0.0));
    [union(&parts), union(&cuts), union(&late)]
}

/// Face-local round-headed niche (x along the face, -y proud), grown by `grow`.
fn niche_shape(cfg: &Cfg, grow: f64, y0: f64, y1: f64) -> Manifold {
    let hw = NW + grow;
    union(&[bx(-hw, hw, y0, y1, NZ0 - grow, NZS), cyl_y(0.0, NZS, hw, y0, y1, cfg.seg(48))])
}

/// Raised molded frame round the niche and a projecting sill block, face-local.
fn niche_frame(cfg: &Cfg) -> Manifold {
    let frame = &niche_shape(cfg, 0.9, -0.45, 0.2) - &niche_shape(cfg, 0.0, -2.0, 2.0);
    let sill = bx(-NW - 1.2, NW + 1.2, -0.55, 0.2, NZ0 - 1.4, NZ0);
    union(&[frame, sill])
}

fn arch_rod(cfg: &Cfg, a: [f64; 3], b: [f64; 3], r: f64) -> Manifold {
    let (a, b) = (V3(a), V3(b));
    let d = b - a;
    let l = d.len();
    let c = cylinder(l, r, r, cfg.seg(12));
    let tilt = (d[2] / l).min(1.0).max(-1.0).acos().to_degrees();
    let az = d[1].atan2(d[0]).to_degrees();
    at(&c.rotate(0.0, tilt, 0.0).rotate(0.0, 0.0, az), a)
}

/// Robed statue of original design standing in the niche on a round pedestal, face-local (its back
/// in the niche wall at y = 2.8). kind 'sword': both hands on the pommel of a sword held point down;
/// kind 'scroll': an unrolled scroll held across the chest.
fn niche_statue(cfg: &Cfg, kind: &str) -> Manifold {
    let yb = 2.8;
    // set back so nothing stands > 0.6 mm proud (footprint)
    let yc = 2.0;
    let seg = cfg.seg(32);
    let mut parts: Vec<Manifold> = Vec::new();
    let ped = cylinder(1.4, 2.3, 2.0, seg).translate(0.0, yc, NZ0 - 0.01);
    let zf = NZ0 + 1.4;
    let robe = cylinder(11.0, 2.2, 1.35, seg).translate(0.0, yc, zf - 0.01);
    let folds = [200.0_f64, 240.0, 270.0, 300.0, 340.0]
        .map(f64::to_radians)
        .into_iter()
        .map(|a| cylinder(11.0, cfg.pick(0.4, 0.55), cfg.pick(0.3, 0.5), 12).translate(1.9 * a.cos(), yc + 1.9 * a.sin(), zf))
        .collect::<Vec<_>>();
    let torso = sphere(1.0, seg).scale(1.45, 1.05, 2.1).translate(0.0, yc, zf + 12.0);
    let head = sphere(1.15, seg).translate(0.0, yc - 0.1, zf + 15.3);
    let hair = &sphere(1.2, seg).translate(0.0, yc + 0.25, zf + 15.5) - &bx(-3.0, 3.0, -3.0, yc - 0.15, zf + 13.0, zf + 18.0);
    let neck = cyl(0.0, yc, zf + 13.6, 0.55, 1.0, 16);
    let back = &bx(-2.0, 2.0, yc, yb + 0.1, zf, zf + 14.0) ^ &cylinder(15.0, 2.2, 1.5, seg).translate(0.0, yc, zf);
    parts.extend([ped, robe, torso, head, hair, neck, back]);
    parts.extend(folds);
    let ra = cfg.pick(0.5, 0.6);
    let sh = vec![[-1.3, yc - 0.1, zf + 12.6], [1.3, yc - 0.1, zf + 12.6]];
    if kind == "sword" {
        let hand = [0.0, yc - 1.6, zf + 9.0];
        for p in sh.iter().copied() {
            let el = [p[0] * 1.15, yc - 1.0, zf + 10.4];
            parts.extend([arch_rod(cfg, p, el, ra), arch_rod(cfg, el, hand, ra), at(&sphere(ra + 0.1, 12), V3(el))]);
        }
        parts.push(at(&sphere(0.75, 16), V3(hand)));
        let bw = cfg.pick(0.45, 0.6);
        // blade
        parts.push(bx(-bw, bw, yc - 1.6 - bw, yc - 1.6 + bw, NZ0 + 1.0, hand[2] - 1.0));
        // guard
        let (gy, gz) = (cfg.fdm_min(0.8, 1.0) / 2.0, cfg.fdm_min(0.7, 1.0));
        parts.push(bx(-1.5, 1.5, yc - 1.6 - gy, yc - 1.6 + gy, hand[2] - 0.6 - gz, hand[2] - 0.6));
        // pommel
        parts.push(sphere(0.5, 12).translate(0.0, yc - 1.6, hand[2] + 0.8));
    } else {
        let zs = zf + 10.2;
        for (p, s) in sh.iter().copied().zip([-1.0, 1.0]) {
            let hand = [s * 1.7, yc - 1.5, zs];
            let el = [s * 1.9, yc - 0.6, zf + 10.0];
            parts.extend([arch_rod(cfg, p, el, ra), arch_rod(cfg, el, hand, ra), at(&sphere(ra + 0.1, 12), V3(el))]);
        }
        let st = cfg.pick(0.6, 0.9);
        // sheet
        parts.push(bx(-1.7, 1.7, yc - 1.9, yc - 1.9 + st, zs - 1.6, zs + 1.4));
        for s in [-1.0, 1.0] {
            // rollers
            parts.push(cyl(s * 1.9, yc - 1.6, zs - 1.9, 0.55, 3.8, 16));
        }
    }
    union(&parts)
}

fn plate(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let base = hull(&[bx(-HX, HX, -HY, HY, 0.0, ZG - 0.6), bx(-HX + 0.6, HX - 0.6, -HY + 0.6, HY - 0.6, ZG - 0.01, ZG)]);
    let mut parts = vec![base];
    let (sw, sl, g) = (2.9, 2.2, 0.45);
    let xs = arange(-CW + 0.6, CW - sw * 0.5, sw + g);
    let mut row = 0;
    for y in arange(-HY + 0.9, HY - 0.9 - sl, sl + g) {
        let off = if i64::rem_euclid(row, 2) != 0 { (sw + g) / 2.0 } else { 0.0 };
        for x in xs.iter().copied() {
            let (xa, xb) = ((x + off - 0.3).max(-CW + 0.5), (x + off + sw - 0.3).min(CW - 0.5));
            if xb - xa > 1.2 {
                parts.push(hull(&[
                    bx(xa, xb, y, y + sl, ZG - 0.1, ZG + 0.15),
                    bx(xa + 0.2, xb - 0.2, y + 0.2, y + sl - 0.2, ZG + 0.38, ZG + 0.4),
                ]));
            }
        }
        row += 1;
    }
    let m = union(&parts);
    diff(
        &m,
        &flag_joints(
            cfg,
            -HX + 0.8,
            HX - 0.8,
            -HY + 0.8,
            HY - 0.8,
            ZG,
            rng,
            5.4,
            &[bx(-CW - 0.6, CW + 0.6, -HY, HY, -1.0, 10.0), bx(-BX, BX, -BY, BY, -1.0, 10.0)],
        ),
    )
}
