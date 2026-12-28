//! Raven, Tiny, 25 mm base (#1090): a black bird perched on a dead log, head turned to one side with a stolen ring
//! held across its beak. Folded wings with a row of primaries along each flank, a short fan tail, feet gripping the bark.
//! Base: earth, the log and its broken stubs, a dead leaf and two pebbles.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::parts::Band;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Ring, Sphere, add};
use crate::{Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SEED: u64 = 1090;

/// Feathers of the folded wing and the tail: a half thickness that stays printable on FDM.
fn feather_half(cfg: &Cfg) -> f64 {
    cfg.pick(0.31, 0.5)
}

/// One folded wing on side sx: the arm of coverts, and six primaries shingled along the flank to the tip.
fn wing_ops(cfg: &Cfg, sx: f64, h: f64) -> Vec<Op> {
    let p = |x: f64, y: f64, z: f64| v(sx * x, y, h + z);
    let (root, wrist, tip) = (p(1.8, 0.4, 8.6), p(2.5, 2.4, 6.4), p(1.7, 7.6, 3.4));
    let hh = feather_half(cfg);
    let outward = v(sx, 0.15, 0.1);
    let mut ops = Vec::new();
    for row in 0..2 {
        // coverts over the arm, two rows
        let t = 0.5 + 0.22 * row as f64;
        let c = root.lerp(wrist, t) + outward * (0.35 - 0.3 * row as f64);
        let half = (wrist - root).len() * 0.55;
        ops.push(add(Band::new(c, outward, half, 0.95 - 0.2 * row as f64, hh + 0.05, Some(wrist - root)), 0.3));
    }
    for i in 0..6 {
        // primaries: each starts under the one before it and runs out past the last
        let t = i as f64 / 5.0;
        let start = wrist.lerp(tip, 0.1 + 0.2 * t);
        let dir = (tip - start + v(sx * 0.4 * t, 0.0, 0.0)).unit();
        let len = 3.4 - 0.25 * t;
        let c = start + dir * (len * 0.5);
        ops.push(add(Band::new(c, outward - v(0.0, 0.0, 0.05 * i as f64), len * 0.5, 0.52, hh, Some(dir)), 0.05));
    }
    ops
}

/// Raven feet on the log at y = 1.6, z = h + 2.9: a leg into three forward toes and a hind toe, each with a claw.
fn foot_ops(cfg: &Cfg, c: V3) -> Vec<Op> {
    let mut ops = vec![add(Cone(c + v(0.0, 0.0, 0.3), c + v(0.0, 0.0, -0.2), cfg.r_feature(0.42), cfg.r_feature(0.36)), 0.1)];
    for (dx, dy) in [(0.0, -1.5), (0.9, -1.1), (-0.9, -1.1), (0.0, 1.5f64)] {
        let k1 = c + v(dx * 0.5, dy * 0.6, 0.25);
        let k2 = c + v(dx, dy, 0.0);
        let tip = k2 + v(dx * 0.1, dy * 0.1, -0.35);
        ops.extend([
            add(Cone(c, k1, cfg.r_feature(0.3), cfg.r_feature(0.28)), 0.05),
            add(Cone(k1, k2, cfg.r_feature(0.28), cfg.r_feature(0.22)), 0.04),
            add(Cone(k2, tip, cfg.r_feature(0.22), cfg.r_feature(0.2)), 0.02),
        ]);
    }
    ops
}

/// The raven on its log, in the frame of the base top h.
fn raven(cfg: &Cfg, h: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    // dead log across the base, two broken stubs off it
    ops.push(add(Cone(v(-7.5, 1.6, h + 1.4), v(7.5, 1.6, h + 1.4), 1.5, 1.35), 0.0));
    ops.push(add(Cone(v(-7.2, 1.6, h + 1.6), v(-8.8, 1.1, h + 2.6), 0.6, cfg.r_feature(0.25)), 0.1));
    ops.push(add(Cone(v(6.8, 1.6, h + 1.4), v(8.2, 2.6, h + 2.1), 0.5, cfg.r_feature(0.25)), 0.1));
    // body, leaning forward: the long axis runs from the chest, high, down to the tail
    ops.push(add(Ellipsoid(v(0.0, 0.6, h + 7.4), v(2.3, 3.4, 2.7), rot(-35.0, 0.0, 0.0)), 0.0));
    ops.push(add(Ellipsoid(v(0.0, -1.2, h + 7.0), v(2.1, 2.2, 2.4), M3::ID), 0.8)); // breast
    ops.push(add(Ellipsoid(v(0.0, -0.4, h + 9.6), v(1.6, 1.5, 1.2), M3::ID), 0.4)); // shaggy ruff at the throat
    // neck and head, turned a little to the right
    ops.push(add(Cone(v(0.0, -1.4, h + 9.6), v(0.4, -2.2, h + 10.8), 1.5, 1.2), 0.4));
    ops.push(add(Ellipsoid(v(0.3, -2.5, h + 11.3), v(1.55, 1.7, 1.5), M3::ID), 0.0));
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(v(0.3 + sx * 1.35, -2.4, h + 11.6), 0.42), 0.12)); // eye
        ops.push(add(Ellipsoid(v(0.3 + sx * 1.2, -2.8, h + 12.25), v(0.75, 0.45, 0.32), M3::ID), 0.15)); // brow
    }
    // stout beak, hooked at the tip, with a ring stolen from someone's purse held across it
    ops.push(add(Cone(v(0.3, -3.6, h + 11.3), v(0.3, -5.9, h + 10.9), 1.05, 0.5), 0.2));
    ops.push(add(Cone(v(0.3, -5.9, h + 10.9), v(0.3, -6.5, h + 10.4), 0.5, cfg.r_feature(0.3)), 0.1));
    ops.push(add(Ring(v(0.3, -5.0, h + 11.0), v(0.0, 1.0, 0.0), 0.85, cfg.pick(0.32, 0.45)), 0.05));
    // legs and feet on the bark
    for sx in [-1.0, 1.0] {
        let ankle = v(sx * 0.9, 1.4, h + 3.2);
        ops.push(add(Cone(v(sx * 0.9, 0.6, h + 5.2), ankle, cfg.r_feature(0.42), cfg.r_feature(0.3)), 0.2));
        ops.extend(foot_ops(cfg, ankle));
    }
    // folded wings and the fan tail
    for sx in [-1.0, 1.0] {
        ops.extend(wing_ops(cfg, sx, h));
    }
    let hh = feather_half(cfg);
    let tail_dir = v(0.0, 0.8, -0.6).unit();
    let n = v(1.0, 0.0, 0.0).cross(tail_dir).unit();
    ops.push(add(Band::new(v(0.0, 5.4, h + 4.6), n, 1.5, 2.7, hh, Some(v(1.0, 0.0, 0.0))), 0.1));
    for t in linspace(0.0, 1.0, 3) {
        // tail feathers, shingled
        let c = v(-0.5 + t, 4.9 + 0.6 * t, h + 5.4 - 0.5 * t);
        ops.push(add(Band::new(c, n, 0.65, 1.1, hh, Some(tail_dir)), 0.05));
    }
    ops
}

/// Pebbles and a dead leaf on the earth beside the log.
fn litter(cfg: &Cfg, h: f64) -> Vec<Op> {
    let hh = feather_half(cfg);
    vec![
        add(Ellipsoid(v(-6.0, -5.0, h + 0.4), v(1.2, 1.0, 0.8), M3::ID), 0.2),
        add(Ellipsoid(v(4.5, -6.5, h + 0.35), v(0.9, 0.8, 0.6), M3::ID), 0.2),
        add(Band::new(v(3.0, -3.2, h + 0.2), v(0.0, 0.0, 1.0), 1.4, 0.7, hh.max(0.2), Some(v(1.0, 0.3, 0.0))), 0.1),
    ]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, _) = base_dims(DIAM);
    let mut ops = raven(cfg, h);
    ops.extend(litter(cfg, h));
    let mut f = Field::from_ops(&ops, cfg.vox(0.08), 0.8);
    f.map(|p, d| d.max(h - 0.6 - p[2]));
    let fig = f.to_solid()?;
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    Ok(base.union(&fig).into())
}
