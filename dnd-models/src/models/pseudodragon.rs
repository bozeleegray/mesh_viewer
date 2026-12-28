//! Pseudodragon, Tiny, 25 mm base: a cat-sized little dragon perched with its forefeet up on a weathered
//! stone, neck raised in a curious S-curve and head cocked to its left, wings half raised behind it, its
//! long tail sweeping round the right side of the base to a scorpion-like stinger lifted at the front.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{v, V3};
use crate::kits::monster::imp;
use crate::kits::monster::small_dragon::{ground, perched, Perched};
use crate::kits::place::frame;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

/// Scorpion-like stinger: a curved tapering spike with two backswept side barbs (the Quasit's barb,
/// `quasit._barb_ops`, with sturdier FDM radii).
fn stinger_ops(cfg: &Cfg, p: V3, d: V3, up: V3) -> Vec<Op> {
    let (d, up) = (d.unit(), up.unit());
    let sd = d.cross(up).unit();
    let mut ops = Vec::new();
    let r0 = cfg.pick(0.45, 0.7);
    let pts = vec![p, p + d * 0.6 + up * 0.05, p + d * 1.15 + up * 0.25, p + d * 1.5 + up * 0.6];
    ops.push(add(Tube::new(&pts, &[r0, r0 * 0.88, cfg.pick(r0 * 0.55, 0.56), cfg.tip(0.08)], false), 0.08));
    ops.push(add(Ellipsoid(p + d * 0.15, cfg.choose(v(0.42, 0.5, 0.36), v(0.62, 0.62, 0.62)), frame(d, up)), 0.1));
    for sg in [-1.0, 1.0] {
        let a = p + d * 0.35 + sd * sg * 0.25;
        ops.push(add(Cone(a, a - d * 0.55 + sd * sg * 0.45 + up * 0.1, cfg.pick(0.38, 0.62), cfg.tip(0.14)), 0.08));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2027;
    let mut rng = Rng::new(seed);
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let tt = hh; // ground
    let up = v(0.0, 0.0, 1.0);
    let Perched { mut f, chest, pelvis, tail: (tail, dend), stone, n2 } = perched(cfg, seed);
    // wings: half raised behind
    for sx in [-1.0, 1.0] {
        let sh = chest + v(sx * 0.85, 0.55, 1.3);
        let (bones, mut mem) = imp::wing(cfg, sx, sh, pelvis + v(sx * 1.15, 0.2, 0.75));
        mem.extend(bones);
        f.apply_ops(&mem);
    }
    // stinger
    f.apply_ops(&stinger_ops(cfg, tail - dend * 0.1, dend, v(0.3, -0.2, 1.0).perp(dend)));
    // base dressing: stone, hoard, toadstools, pebbles
    f.apply_ops(&stone);
    let mut ops = Vec::new();
    let ct = cfg.pick(0.3, 0.5);
    for (c, a) in [
        ([4.6, -6.6], 0.0),
        ([5.7, -7.6], 1.0),
        ([6.5, -6.2], 0.0),
        ([5.2, -8.9], 0.0),
        ([7.4, -4.9], 1.0),
        ([3.6, -8.6], 0.0),
        ([6.8, -7.9], 0.0),
    ] {
        let cc = v(c[0], c[1], tt + ct + (if a != 0.0 { 0.28 } else { 0.0 }));
        let ax = if a != 0.0 { v(0.3, -0.2, 1.0).unit() } else { up };
        ops.push(add(imp::Cyl::new(cc, ax, 0.62, ct, 0.06), 0.03));
        if !cfg.fdm {
            ops.push(add(imp::Cyl::new(cc + ax * ct, ax, 0.42, 0.04, 0.03), 0.01));
            // raised face
        }
    }
    // cut gemstone: an octagonal crown over a pointed pavilion, tipped on its side
    let gc = v(6.6, -3.2, tt + 0.85);
    let ga = v(0.5, 0.25, 0.8).unit();
    ops.push(add(Cone(gc - ga * 0.05, gc + ga * 0.55, 0.95, 0.55), 0.03));
    ops.push(add(Cone(gc - ga * 0.05, gc - ga * 0.95, 0.95, cfg.pick(0.1, 0.3)), 0.03));
    f.apply_ops(&ops);
    if !cfg.fdm {
        // facets: planar cuts round the crown
        let mg = frame(ga, v(1.0, 0.0, 0.0));
        let mut facets = Vec::new();
        for k in 0..8 {
            let a = 2.0 * PI * k as f64 / 8.0;
            let nrm = (mg * v(a.cos(), a.sin(), 0.9)).unit();
            facets.push(sub(
                Cuboid(gc + ga * 0.25 + nrm * (0.6 + 0.5), v(1.0, 1.0, 0.5), 0.0, frame(nrm, v(0.0, 0.0, 1.0) - ga)),
                0.01,
            ));
        }
        f.apply_ops(&facets);
    }
    ground(cfg, &mut f, &[([7.6, 4.6], 2.0, 0.95), ([8.6, 3.2], 1.3, 0.7)], &n2, &mut rng);
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let fig = f.to_solid()?;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let out = base.union(&fig);
    let top = out.bounding_box().map_or(0.0, |b| b.max()[2]) - hh;
    figure(out, &[("fig_top", top)])
}
