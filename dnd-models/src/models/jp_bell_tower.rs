//! Japan-Inspired Village (#230): Temple Bell Tower (#243, `jp_bell_tower`, 1x1).
//!
//! An open bell pavilion: four splayed timber posts rise from a stone platform with a flight of stone
//! steps, braced by two levels of penetrating tie beams and capped by a tie-beam ring that seats a tiled
//! hip-and-gable roof (curved roof kit, village_hip::hip_roof, #136). A bronze bell hangs from a crossbeam
//! resting in notches in the ring, with a log striker slung on two ropes. Three pieces: the base (with
//! platform and posts), the bell with its crossbeam, and the roof. Detail pass: bell ribs and bosses, striker
//! bindings, platform coping, bracket blocks, an offering box, a water basin and a signboard.
//! Original design; not a copy of a specific building.
//!
//! Second detail pass (#2819), after the legend of Dojo-ji: Kiyohime, by now a serpent up to the neck, looks for the monk who ran
//! away from her. She has wound round a post and peers into the offering box. He is in the bell right behind her, and his legs
//! hang out of it. One of his clogs has dropped off, and the temple cat, a paw raised, beckons her over.
use crate::geom::{linspace, rot, v, UP, V3};
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::{spline, Local};
use crate::kits::japan::pits;
use crate::kits::lumberwoods::{cat_head, sitter};
use crate::kits::serpent::Serpent;
use crate::kits::village::{
    arange, bx, cone, cyl, cyl_x, diff, hull, minmax, on_face, prism, revolve, rod, section, sign, solid, sphere, union, T,
};
use crate::kits::village_hip::{gable_outline, hip_roof};
use crate::kits::village_masonry::ashlar_texture;
use crate::rng::Rng;
use crate::sdf::{add, sub, Field, Op, Ring, Sphere};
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
    let scene = [kiyohime(cfg), cat(cfg), lost_clog(cfg)].map(|o| sculpted(cfg, &o)).to_vec();
    union(&[vec![plate, platform], steps, posts_, bases, beams, vec![ring], grounds(cfg, rng), scene].concat())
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
    union(&[vec![beam, hanger, body, log, sculpted(cfg, &monk(cfg))], ropes].concat())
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

// ---------------------------------------------------------------- where is the monk?

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// Middle of the front left post at height z.
fn post_at(z: f64) -> V3 {
    let [b, t] = posts()[0];
    b + (t - b) * ((z - b[2]) / (t[2] - b[2]))
}

/// Kiyohime: the tail on the platform, one turn and a half round the front left post under the lower tie beams, then over to
/// the offering box, into which she looks from above. Two locks of her hair rest on its lid and carry the head.
fn kiyohime(cfg: &Cfg) -> Vec<Op> {
    let head = Local::new(v(0.0, CY - 4.4, 10.0), rot(25.0, 0.0, 6.0), 0.7);
    let mut way = vec![v(-6.6, 1.6, ZP + 0.15), v(-7.6, 0.2, ZP + 0.25), v(-7.9, -1.6, ZP + 0.45), v(-7.8, -3.6, ZP + 1.0)];
    // counterclockwise from the rear side of the post to its front
    for t in linspace(0.0, 1.0, 17) {
        let (sn, c) = (135.0 + 525.0 * t).to_radians().sin_cos();
        let z = 6.3 + 3.8 * t;
        way.push(post_at(z) + v(c, sn, 0.0) * (1.85 + 0.15 * t));
    }
    way.extend([v(-4.5, -6.5, 10.6), v(-3.1, -3.7, 10.7), v(-1.5, -2.6, 10.3), head.p(0.0, 0.4, -0.5)]);
    let line = spline(&way, 5);
    let n = line.len();
    let thin = cfg.pick(0.35, 0.5);
    let radii: Vec<f64> = linspace(0.0, 1.0, n).map(|u| thin + (0.88 - thin) * (u / 0.3).min(1.0).powf(0.8)).collect();
    // her back looks away from the post, and up at both ends
    let axis = post_at(8.0);
    let backs: Vec<V3> = line
        .iter()
        .map(|q| {
            let out = (*q - axis).with_z(0.0);
            let near = (1.0 - (out.len() - 2.2) / 1.2).clamp(0.0, 1.0);
            (out.unit() * near + UP * (1.0 - 0.7 * near)).unit()
        })
        .collect();
    let mut along = vec![0.0];
    for w in line.windows(2) {
        along.push(along[along.len() - 1] + (w[1] - w[0]).len());
    }
    let whole = along[n - 1];
    let up = move |u: f64| backs[along.partition_point(|x| *x < u * whole - 1e-6).min(n - 1)];
    let mut o = vec![add(Serpent::new(cfg, line, radii, 0.0, up), 0.0)];

    let face = Woman {
        look: (0.0, -0.17),
        brows: [0.05, 0.3],
        nose: (0.4, 0.26),
        broad: 0.95,
        mouth: [[-0.42, -2.02, -1.4], [-0.15, -2.1, -1.32], [0.15, -2.1, -1.32], [0.42, -2.02, -1.4]],
    };
    o.extend(woman(cfg, &head, &face));
    for s in [-1.0, 1.0] {
        // small horns of a jealous spirit
        o.push(add(head.vine(&[[0.8 * s, -0.7, 1.75], [1.15 * s, -1.0, 2.4], [1.0 * s, -1.0, 3.0]], &[0.52, 0.45, cfg.pick(0.32, 0.55)]), 0.08));
        // the lock on this side, down to the lid of the box
        let lid = v(1.6 * s, CY - 4.7, ZP + 2.85);
        let lock = [head.p(1.55 * s, 0.1, -0.6), v(1.75 * s, CY - 4.5, 8.7), lid];
        o.push(add(crate::kits::sculpt::vine(&lock, &[0.62, 0.55, 0.48]), 0.15));
        if !cfg.fdm {
            let comb = [lock[0] + v(0.45 * s, -0.4, 0.0), lock[1] + v(0.3 * s, -0.5, 0.0), lid + v(0.1 * s, -0.5, 0.3)];
            o.push(sub(crate::kits::sculpt::vine(&comb, &[0.1; 3]), 0.04));
        }
    }
    o
}

/// Wooden clog: the origin in the middle of the top of its board, toes toward -y, two teeth below.
fn clog(cfg: &Cfg, l: &Local, strap: bool) -> Vec<Op> {
    let (t, tooth) = (cfg.pick(0.26, 0.4), cfg.pick(0.27, 0.42));
    let mut o = vec![add(l.cuboid([0.0, 0.0, -t], [0.75, 1.5, t], 0.12), 0.0)];
    for y in [-0.65, 0.75] {
        o.push(add(l.cuboid([0.0, y, -t - 0.55], [0.7, tooth, 0.6], 0.06), 0.03));
    }
    if strap {
        for s in [-1.0, 1.0] {
            o.push(add(l.vine(&[[0.0, -0.95, 0.1], [0.35 * s, -0.35, 0.62], [0.62 * s, 0.35, 0.0]], &[cfg.r_haft(0.27); 3]), 0.04));
        }
    }
    o
}

/// The monk in the bell, or what can be seen of him: the hem of his robe in its mouth and two bare legs, knees together, one
/// foot without its clog.
fn monk(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(0.0, CY + 0.3, 0.0), rot(0.0, 0.0, 0.0), 1.0);
    // the robe is rooted in the metal above the hollow
    let mut o = vec![add(k.disc([0.0, -0.3, 20.8], [0.0, -0.3, 16.5], 1.0, 1.65, 0.15), 0.0)];
    if !cfg.fdm {
        for a in [-150.0, -120.0, -90.0, -60.0, -30.0, 30.0, 90.0, 150.0f64] {
            let (sn, c) = a.to_radians().sin_cos();
            o.push(sub(k.cone([1.5 * c, -0.3 + 1.5 * sn, 17.9], [1.72 * c, -0.3 + 1.72 * sn, 16.3], 0.08, 0.17), 0.05));
        }
    }
    for s in [-1.0, 1.0] {
        let (knee, ankle) = ([0.6 * s, -0.7, 15.6], [0.78 * s, 0.35, 13.0]);
        o.push(add(k.cone([0.65 * s, -0.2, 17.6], knee, 0.75, 0.62), 0.05));
        o.push(add(k.cone(knee, ankle, 0.6, cfg.r_haft(0.42)), 0.08));
        o.push(add(k.ell([0.72 * s, 0.25, 14.6], [0.5, 0.52, 0.85]), 0.2)); // calf
        // the bare foot points down, the other one is held level so as not to lose the clog
        let f = Local::new(k.at(V3(ankle)), rot(if s < 0.0 { 32.0 } else { 0.0 }, 0.0, 6.0 * s), 1.0);
        o.push(add(f.ell([0.0, 0.05, -0.3], [0.48, 0.55, 0.45]), 0.1));
        o.push(add(f.cone([0.0, 0.0, -0.32], [0.05 * s, -1.2, -0.42], 0.42, 0.4), 0.15));
        let toe = cfg.pick(0.2, 0.32);
        // the big toe is on the inner side
        for (x, y) in cfg.choose(vec![(-0.36, -1.65), (-0.06, -1.66), (0.2, -1.58), (0.42, -1.44)], vec![(-0.3, -1.6), (0.28, -1.5)]) {
            let r = if x < -0.2 { 1.3 * toe } else { toe };
            o.push(add(f.cone([0.8 * x * s, -1.1, -0.5], [x * s, y, -0.46], toe, r), 0.05));
        }
        if s > 0.0 {
            o.extend(clog(cfg, &Local::new(f.p(0.0, -0.55, -0.72), f.r, 1.0), true));
        }
    }
    o
}

/// The other clog on the platform, teeth up, as it fell.
fn lost_clog(cfg: &Cfg) -> Vec<Op> {
    clog(cfg, &Local::new(v(4.5, -5.4, ZP - 0.1), rot(0.0, 180.0, 0.0) * rot(0.0, 0.0, 38.0), 1.0), false)
}

/// The temple cat under the bell: it sits up like a lucky cat, the paw beside the monk's legs raised, its eyes on Kiyohime.
fn cat(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(4.3, CY + 0.2, ZP - 0.1), rot(0.0, 0.0, -30.0), 0.5);
    let h = Local::new(k.p(0.0, -1.0, 9.1), k.r * rot(-6.0, 0.0, -8.0), 0.5);
    let mut o = sitter(&k);
    o.extend(cat_head(cfg, &h, 1.5));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([2.3 * s, -2.7, 0.65], [0.95, 1.5, 0.8]), 0.15)); // hind paws
        o.push(add(h.sphere([0.85 * s, -1.68, 0.25], cfg.pick(0.44, 0.6)), 0.04));
        if !cfg.fdm {
            o.push(sub(h.cone([0.85 * s, -2.12, 0.02], [0.85 * s, -2.12, 0.48], 0.13, 0.13), 0.03)); // slit pupils
        }
    }
    // forelegs: one stands, one beckons
    o.push(add(k.cone([1.1, -1.5, 6.0], [1.1, -2.6, 0.9], 1.15, 0.95), 0.2));
    o.push(add(k.ell([1.1, -3.0, 0.65], [0.95, 1.15, 0.75]), 0.1));
    o.push(add(k.cone([-1.3, -1.2, 6.0], [-3.6, -1.9, 7.0], 1.15, 0.95), 0.2));
    o.push(add(k.cone([-3.6, -1.9, 7.0], [-4.2, -2.1, 10.0], 0.95, 0.9), 0.1));
    o.push(add(k.ell([-4.2, -2.6, 10.6], [1.05, 1.35, 0.95]), 0.15));
    // collar with a bell, and the tail round the haunch
    let ring = k.dir(0.0, -0.25, 1.0);
    o.push(add(Ring(k.p(0.0, -0.75, 7.2), ring, 0.86, cfg.pick(0.24, 0.32)), 0.05));
    o.push(add(Sphere(k.p(0.0, -2.75, 6.6), cfg.pick(0.4, 0.5)), 0.04));
    let tail = [[1.0, 2.9, 0.9], [3.2, 2.2, 0.85], [4.3, 0.0, 0.85], [3.9, -2.2, 0.85]];
    o.push(add(k.vine(&tail, &[1.0, 0.95, 0.95, 0.85]), 0.12));
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn whole(m: &Manifold) -> bool {
        m.decompose().iter().filter(|b| b.volume() > 0.01).count() == 1
    }

    /// Everyone is one body and rooted in their own piece: the monk in the bell, with room between him and the other two;
    /// Kiyohime on post, platform and box, under the tie beams; cat and clog on the platform.
    #[test]
    fn he_is_in_the_bell() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let [she, puss, shoe, he] = [kiyohime(cfg), cat(cfg), lost_clog(cfg), monk(cfg)].map(|o| sculpted(cfg, &o));
            for (name, m) in [("Kiyohime", &she), ("cat", &puss), ("clog", &shoe), ("monk", &he)] {
                assert!(whole(m), "{name}, fdm {fdm}");
            }
            let (tower, bell) = (walls(cfg, &mut Rng::new(243)), bell(cfg));
            assert!(whole(&tower) && whole(&bell), "pieces, fdm {fdm}");

            let e = bounds(&he);
            assert!(e[5] < HW - 10.5 && e[2] > 10.5, "monk {e:?}, fdm {fdm}");
            // 0.3 mm of air round him, whichever way the bell sits in its notches
            for d in [v(0.3, 0.0, 0.0), v(-0.3, 0.0, 0.0), v(0.0, 0.3, 0.0), v(0.0, -0.3, 0.0), v(0.0, 0.0, -0.3)] {
                assert!((&he.translate(d[0], d[1], d[2]) ^ &tower).is_empty(), "monk at the others, fdm {fdm}");
            }

            // she is clear of the plate in front and of the lower tie beams (underside z = 12.25)
            let e = bounds(&she);
            assert!(e[0] > -12.0 && e[1] > -12.0 && e[2] > ZP - 0.7 && e[5] < 12.1, "Kiyohime {e:?}, fdm {fdm}");
            let lid = bx(-2.2, 2.2, CY - 6.0, CY - 3.6, ZP + 1.0, ZP + 3.0);
            assert!((&she ^ &lid).volume() > 0.1, "locks on the box, fdm {fdm}");
            assert!((&she ^ &bx(-9.5, 9.5, CY - 9.5, CY + 9.5, 0.0, ZP)).volume() > 0.05, "tail on the platform, fdm {fdm}");

            assert!((&puss ^ &she).is_empty() && (&puss ^ &shoe).is_empty() && (&puss ^ &lid).is_empty(), "cat, fdm {fdm}");
            for m in [&puss, &shoe] {
                let e = bounds(m);
                assert!(e[2] > ZP - 0.6 && e[2] < ZP - 0.05 && e[3] < 9.5 && e[1] > CY - 9.5, "{e:?}, fdm {fdm}");
            }
        }
    }
}
