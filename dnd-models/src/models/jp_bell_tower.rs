//! Japan-Inspired Village (#230): Temple Bell Tower (#243, `jp_bell_tower`, 1x1).
//!
//! An open bell pavilion: four splayed timber posts rise from a stone platform with a flight of stone
//! steps, braced by two levels of penetrating tie beams and capped by a tie-beam ring that seats a tiled
//! hip-and-gable roof (curved roof kit, village_hip::hip_roof, #136). A bronze bell hangs from a crossbeam
//! resting in notches in the ring, with a log striker slung on two ropes. Three pieces: the base (with
//! platform and posts), the bell with its crossbeam, and the roof. Detail pass: bell ribs and bosses, striker
//! bindings, platform coping, bracket blocks, an offering box, a water basin and a signboard.
//! Original design; not a copy of a specific building.
use crate::geom::{v, V3};
use crate::kits::japan::pits;
use crate::kits::village::{
    arange, bx, cone, cyl, cyl_x, diff, hull, minmax, on_face, prism, revolve, rod, section, sign, sphere, union, T,
};
use crate::kits::village_hip::{gable_outline, hip_roof};
use crate::kits::village_masonry::ashlar_texture;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// pavilion center y
const CY: f64 = 1.0;
/// platform top
const ZP: f64 = 4.5;
/// top of the tie-beam ring
const HW: f64 = 32.0;
/// ring inner / outer half-size
const RO: f64 = 7.2;
/// ring inner / outer half-size
const RI: f64 = 4.8;
/// roof footprint (square)
const RW: f64 = 14.4;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(243);
    Ok(Built { pieces: vec![("walls", walls(cfg, &mut rng)), ("bell", bell(cfg)), ("roof", roof(cfg))], info: Vec::new() })
}

/// Splayed post end points (bottom, top) for the four corners.
fn posts() -> Vec<[V3; 2]> {
    let mut list = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            list.push([v(sx * 7.8, CY + sy * 7.8, ZP - 0.3), v(sx * 6.0, CY + sy * 6.0, HW - 0.5)]);
        }
    }
    list
}

/// Detail pass: platform coping, bracket blocks under the ring, an offering box under the bell, a stone
/// water basin with a ladle and a signboard with raised abstract marks (not real characters).
fn grounds(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut parts: Vec<Manifold> = Vec::new();
    // coping band round the platform top, 0.35 mm proud, with the step flight left open
    let cp = &bx(-9.85, 9.85, CY - 9.85, CY + 9.85, ZP - cfg.fdm_min(0.7, 1.2), ZP)
        - &bx(-9.45, 9.45, CY - 9.45, CY + 9.45, ZP - 1.0, ZP + 1.0);
    parts.push(&cp - &bx(-4.0, 4.0, -12.0, CY - 9.3, ZP - 1.0, ZP + 1.0));
    // bracket blocks capping each post under the tie-beam ring
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (x, y) = (sx * 6.0, CY + sy * 6.0);
            parts.push(bx(x - 1.4, x + 1.4, y - 1.4, y + 1.4, HW - 5.4, HW - 3.95));
            parts.push(hull(&[
                bx(x - 0.9, x + 0.9, y - 0.9, y + 0.9, HW - 6.6, HW - 6.5),
                bx(x - 1.4, x + 1.4, y - 1.4, y + 1.4, HW - 5.45, HW - 5.4),
            ]));
        }
    }
    // offering box under the bell: a slatted top over a paneled chest on two runners
    let mut ob = bx(-2.2, 2.2, CY - 6.0, CY - 3.6, ZP + 0.6, ZP + 3.0);
    if !cfg.fdm {
        ob = diff(
            &ob,
            &[
                arange(-1.6, 1.7, 0.8)
                    .into_iter()
                    .map(|x| bx(x - 0.15, x + 0.15, CY - 5.8, CY - 3.8, ZP + 2.7, ZP + 3.2))
                    .collect::<Vec<_>>(),
                vec![bx(-2.3, 2.3, CY - 6.1, CY - 5.85, ZP + 1.0, ZP + 1.25)],
            ]
            .concat(),
        );
    }
    parts.extend([
        ob,
        bx(-2.1, -2.1 + cfg.fdm_min(0.8, 1.1), CY - 6.0, CY - 3.6, ZP - 0.1, ZP + 0.65),
        bx(2.1 - cfg.fdm_min(0.8, 1.1), 2.1, CY - 6.0, CY - 3.6, ZP - 0.1, ZP + 0.65),
    ]);
    // stone water basin with a ladle in the front-left corner of the plate
    let (bx_, by) = (-8.0, -10.6);
    let w = cfg.pick(0.8, 1.1);
    let basin = &bx(bx_ - 1.9, bx_ + 1.9, by - 1.5, by + 1.5, 0.9, 3.4)
        - &bx(bx_ - 1.9 + w, bx_ + 1.9 - w, by - 1.5 + w, by + 1.5 - w, 2.6, 4.0);
    parts.extend([basin, bx(bx_ - 1.9 + w - 0.05, bx_ + 1.9 - w + 0.05, by - 1.5 + w - 0.05, by + 1.5 - w + 0.05, 2.4, 2.75)]);
    let rl = cfg.r_haft(0.4);
    parts.push(rod(v(bx_ - 0.6, by, 3.2), v(bx_ + 2.6, by + 0.2, 3.55), rl, cfg.seg(24)));
    // ladle cup (solid in FDM)
    let mut cup = cyl(bx_ - 1.0, by, 2.75, 0.75, 1.0, cfg.seg(16));
    if !cfg.fdm {
        cup = &cup - &cyl(bx_ - 1.0, by, 3.2, 0.15, 1.0, cfg.seg(16));
    }
    parts.push(cup);
    // signboard on a post in the front-right corner, with raised abstract marks
    let (sx_, sy_) = (8.3, -10.8);
    parts.push(bx(sx_ - 0.5, sx_ + 0.5, sy_ - 0.5, sy_ + 0.5, 0.9, 9.0));
    let bt = cfg.pick(0.8, 1.1);
    parts.push(bx(sx_ - 1.8, sx_ + 1.8, sy_ - 0.5 - bt, sy_ - 0.5, 4.2, 8.4));
    // little gable cap
    parts.push(hull(&[
        bx(sx_ - 2.2, sx_ + 2.2, sy_ - 1.6, sy_ + 0.6, 8.4, 8.4 + cfg.fdm_min(0.6, 1.0)),
        bx(sx_ - 0.4, sx_ + 0.4, sy_ - 1.6, sy_ + 0.6, 9.4, 9.5),
    ]));
    let mk = cfg.pick(0.35, 0.6);
    for k in 0..if !cfg.fdm { 5 } else { 0 } {
        let z = 7.6 - k as f64 * 0.7;
        let l = rng.uniform(0.6, 1.4);
        let xo = rng.uniform(-0.6, 0.2);
        parts.push(bx(sx_ + xo, sx_ + xo + l, sy_ - 0.5 - bt - 0.25, sy_ - 0.5 - bt + 0.05, z - mk / 2.0, z + mk / 2.0));
    }
    parts
}

fn walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let plate = &bx(-12.5, 12.5, -12.5, 12.5, 0.0, 1.0) - &pits(cfg, -12.0, 12.0, -12.0, 12.0, 1.0, rng, 0.2);
    let platform = bx(-9.5, 9.5, CY - 9.5, CY + 9.5, 0.0, ZP);
    let mut texs: Vec<Manifold> = Vec::new();
    for (i, face) in ["front", "right", "back", "left"].into_iter().enumerate() {
        let tex = ashlar_texture(cfg, 19.0, 0.0, ZP, rng, (i % 2) as i64, false, false, Some([2.1, 2.4]), [6.0, 8.5]);
        texs.push(on_face(&tex, face, 19.0, 19.0).translate(0.0, CY, 0.0));
    }
    let platform = union(&[vec![platform], texs].concat());
    let steps =
        vec![bx(-4.0, 4.0, -12.4, -8.5, 0.0, 1.5), bx(-4.0, 4.0, -11.1, -8.5, 0.0, 3.0), bx(-4.0, 4.0, -9.8, -8.5, 0.0, ZP)];
    let (mut posts_, mut bases) = (Vec::new(), Vec::new());
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let b = [sx * 7.8, CY + sy * 7.8, ZP - 0.3];
            let t = [sx * 6.0, CY + sy * 6.0, HW - 0.5];
            posts_.push(rod(V3(b), V3(t), 1.15, 8));
            bases.push(cone(sx * 7.8, CY + sy * 7.8, ZP - 0.2, 1.9, 1.5, 1.4, cfg.seg(48)));
        }
    }
    let pts = posts();
    let pairs = vec![[0, 2], [1, 3], [0, 1], [2, 3]];
    let mut beams: Vec<Manifold> = Vec::new();
    for z in [13.0, 22.0] {
        let mut at_: Vec<V3> = Vec::new();
        for [b, t] in pts.iter().copied() {
            let f = (z - b[2]) / (t[2] - b[2]);
            at_.push(b + (t - b) * f);
        }
        for [ka, kb] in pairs.iter().copied() {
            let (p1, p2) = (at_[ka as usize], at_[kb as usize]);
            let d = (p2 - p1) / (p2 - p1).len();
            beams.push(rod(p1 - d * 1.5, p2 + d * 1.5, 0.75, 8));
        }
    }
    let ring = &bx(-RO, RO, CY - RO, CY + RO, HW - 4.0, HW) - &bx(-RI, RI, CY - RI, CY + RI, HW - 5.0, HW + 1.0);
    let ring = &ring - &bx(-RO - 0.1, RO + 0.1, CY - 1.3, CY + 1.3, HW - 2.5, HW + 1.0);
    union(&[vec![plate, platform], steps, posts_, bases, beams, vec![ring], grounds(cfg, rng)].concat())
}

fn bell(cfg: &Cfg) -> Manifold {
    let beam = bx(-RO, RO, CY - 1.0, CY + 1.0, HW - 2.5, HW);
    let hanger = cyl(0.0, CY, HW - 3.7, 0.9, 1.4, cfg.seg(48));
    let zt = HW - 3.5;
    let prof = vec![
        [0.0, zt],
        [2.4, zt],
        [2.9, zt - 1.2],
        [3.0, zt - 7.5],
        [3.4, zt - 10.2],
        [3.6, zt - 10.6],
        [3.0, zt - 11.0],
        [0.0, zt - 11.0],
    ];
    let body = revolve(&section(&prof.iter().copied().rev().map(|p| p).collect::<Vec<_>>()), cfg.seg(48)).translate(0.0, CY, 0.0);
    let bh = cfg.fdm_min(0.6, 1.0);
    let bands = vec![cyl(0.0, CY, zt - 3.2, 3.15, bh, cfg.seg(48)), cyl(0.0, CY, zt - 8.2, 3.25, bh, cfg.seg(48))];
    let boss = sphere(1.0, cfg.seg(24)).scale(1.0, 0.6, 1.0).translate(0.0, CY - 3.1, zt - 8.8);
    // detail pass: four vertical ribs and two rows of small bosses in each panel of the upper zone
    let rw = cfg.fdm_min(0.8, 1.0);
    let ribs = [0.0, 90.0, 180.0, 270.0]
        .into_iter()
        .map(|a| bx(-rw / 2.0, rw / 2.0, 2.6, 3.25, zt - 8.0, zt - 1.0).rotate(0.0, 0.0, a).translate(0.0, CY, 0.0))
        .collect::<Vec<_>>();
    let br = cfg.pick(0.4, 0.5);
    let mut knobs: Vec<Manifold> = Vec::new();
    for a0 in [0.0, 90.0, 180.0, 270.0] {
        for da in [-27.0_f64, -9.0, 9.0, 27.0] {
            let ar = (a0 + 45.0 + da).to_radians();
            for [z, rr] in [[zt - 1.9, 2.85], [zt - 2.7, 2.95]] {
                knobs.push(sphere(br, cfg.seg(10)).translate(rr * ar.cos(), CY + rr * ar.sin(), z));
            }
        }
    }
    let body = &union(&[vec![body], bands, vec![boss], ribs, knobs].concat())
        - &cone(0.0, CY, zt - 11.1, cfg.pick(2.0, 1.4), 0.1, 4.0, cfg.seg(48));
    let log = cyl_x(CY + 5.8, HW - 12.5, 1.0, -4.0, 4.0, cfg.seg(48));
    let log = union(
        &[
            vec![log],
            [-1.0, 1.0]
                .into_iter()
                .map(|sx| {
                    cyl_x(
                        CY + 5.8,
                        HW - 12.5,
                        1.2,
                        sx * 3.0 - cfg.fdm_min(0.4, 0.6),
                        sx * 3.0 + cfg.fdm_min(0.4, 0.6),
                        cfg.seg(48),
                    )
                })
                .collect::<Vec<_>>(),
            [-1.0, 1.0]
                .into_iter()
                .map(|sx| {
                    cyl_x(
                        CY + 5.8,
                        HW - 12.5,
                        1.15,
                        sx * 4.0 - (if sx > 0.0 { cfg.fdm_min(0.6, 1.1) } else { 0.0 }),
                        sx * 4.0 + (if sx < 0.0 { cfg.fdm_min(0.6, 1.1) } else { 0.0 }),
                        cfg.seg(48),
                    )
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let ropes = [-1.0, 1.0]
        .into_iter()
        .map(|sx| rod(v(sx * 3.0, CY + 0.4, HW - 2.6), v(sx * 3.0, CY + 5.8, HW - 12.0), cfg.r_haft(0.45), cfg.seg(24)))
        .collect::<Vec<_>>();
    union(&[vec![beam, hanger, body, log], ropes].concat())
}

fn roof(cfg: &Cfg) -> Manifold {
    let (roof, info) = hip_roof(cfg, RW, RW, HW, "tile", Some(7.5), 3.8, 0.5, 1.5, 1.6, 1.4, None, T, 3.0, Some(1.6), 0.0);
    let roof = &roof - &bx(-RO - 1.0, RO + 1.0, -1.3, 1.3, HW - 4.0, HW + 0.05);
    let (xg, b) = (info.gable_x, info.b);
    let outline = gable_outline(&info, 32);
    let zg = outline[0][1];
    let tri = outline.iter().copied().map(|[y, z]| [sign(y) * (y.abs() - 1.0).max(0.0), z - 1.0]).collect::<Vec<_>>();
    let gw = cfg.pick(0.34, 0.6);
    let mut cuts: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let xo = s * xg;
        let gp = prism(&tri, xo - 1.0, xo + 1.0);
        for y in arange(-b + 2.4, b - 1.0, 2.4) {
            let [gx0, gx1] = minmax(xo, xo - s * 0.3);
            cuts.push(&bx(gx0 - 0.01, gx1 + 0.01, y - gw / 2.0, y + gw / 2.0, zg - 1.0, zg + 40.0) ^ &gp);
        }
    }
    diff(&roof, &cuts).translate(0.0, CY, 0.0)
}
