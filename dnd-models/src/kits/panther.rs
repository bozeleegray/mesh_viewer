//! The stalking panther (`detailed/panther.py`), which other lithe cats with their own heads and coats are built on.
use crate::bases::base_dims;
use crate::geom::{UP, V3, rot, v};
use crate::kits::common::gradient;
use crate::kits::fur::catmull;
use crate::kits::lion;
use crate::kits::quadruped::Stance;
use crate::kits::spinefur::{Hair, Spines, spine_noise};
use crate::sdf::{Cone, Ellipsoid, Field, Op, Sphere, add, sub};
use crate::{Cfg, Manifold, Result};

/// Center line of the long tail over the ground.
pub const TAIL: [V3; 9] = [
    v(0.0, 7.4, 8.4),
    v(0.2, 9.0, 6.6),
    v(0.8, 10.0, 3.4),
    v(2.6, 10.0, 1.0),
    v(5.2, 8.8, 0.85),
    v(7.4, 6.6, 0.95),
    v(8.6, 4.0, 1.5),
    v(8.7, 2.0, 2.8),
    v(8.0, 1.0, 3.8),
];

/// Panther stalking over a rocky ledge on the top of a 25 mm base (without the base), and the height of its shoulder blades. `s`: its stance and how its head is
/// held; `head`: the ops of the head's body and those laid over the coat; `markings`: relief laid on the skin under the
/// hair.
pub fn stalking(
    cfg: &Cfg,
    seed: u64,
    s: &Stance,
    head: (Vec<Op>, Vec<Op>),
    markings: impl FnOnce(&mut Field),
) -> Result<(Manifold, f64)> {
    let (_, h, _) = base_dims(25.0);
    let g = h + 0.15;
    // the loose belly skin that swings under a big cat's loin
    let pouch = add(Ellipsoid(v(0.0, 3.6, g + 7.25), v(1.25, 2.1, 0.75), rot(-6.0, 0.0, 0.0)), 0.9);
    let (mut ops, mut det) = lion::body(cfg, s, g, Some(pouch));
    // tail: long and thick, tapering from a heavy root to a rounded tip
    let (tail, tu) = catmull(&TAIL.map(|q| q + UP * g), 200);
    let r = |i: usize| cfg.r_haft(0.98 - 0.25 * tu[i] - 0.25 * (tu[i] - 0.7).max(0.0) / 0.3);
    ops.extend((1..tail.len()).map(|i| add(Cone(tail[i - 1], tail[i], r(i - 1), r(i)), if i > 1 { 0.15 } else { 0.6 })));
    ops.push(add(Sphere(tail[199], r(199)), 0.1));
    ops.extend(head.0);
    det.extend(head.1);
    let mut f = Field::from_ops(&ops, cfg.vox(cfg.pick(0.08, 0.09)), 1.4);
    spine_noise(&mut f, cfg.pick(0.035, 0.03), 1.6, seed, 0.5);
    markings(&mut f);
    if !cfg.fdm {
        let back = [v(0.15, -5.2, 9.0), v(0.0, -2.9, 10.1), v(0.0, 1.0, 9.5), v(0.0, 4.0, 9.6), v(0.0, 6.6, 9.0), v(0.0, 7.4, 8.4)];
        let mut line = vec![s.head + s.head_r * v(0.0, 0.6, 0.4)];
        line.extend(back.map(|q| q + UP * g));
        let mut spines = Spines::default();
        spines.chain(&line, UP);
        let nape = spines.p.len() / 4; // finer on the head and neck
        for leg in [&s.rf, &s.lf, &s.lh, &s.rh] {
            spines.chain(leg, v(0.0, -1.0, 0.0));
        }
        tail.iter().zip(gradient(&tail)).for_each(|(p, t)| spines.push(*p, t, UP));
        let hair = Hair { pitch: 0.3, amp: 0.013, band: 0.45, slant: 0.5, clump: 0.9, seed: seed + 1 };
        spines.hair(&mut f, hair, |j, _| if j < nape { 0.5 } else { 1.0 });
    }
    det.iter().for_each(|op| f.apply_op(op));
    f.map(|p, d| d.max(h - 0.6 - p[2]));
    let top = f.surface_point(v(-1.25, -2.85, g + 10.0), UP, 4.0).ok_or("no shoulder")?;
    // weathered boulder with a fractured face and a crack
    let mut rock = vec![
        add(Ellipsoid(v(-6.6, 6.2, h + 0.4), v(3.0, 2.2, 1.6), rot(0.0, 8.0, 30.0)), 0.2),
        add(Ellipsoid(v(-8.2, 3.6, h + 0.2), v(1.6, 1.3, 1.1), rot(0.0, -10.0, 60.0)), 0.4),
        add(Ellipsoid(v(-5.0, 8.8, h + 0.1), v(1.3, 1.1, 0.8), rot(0.0, 0.0, 10.0)), 0.35),
        sub(Ellipsoid(v(-4.6, 4.8, h + 2.4), v(2.0, 2.0, 0.9), rot(0.0, 30.0, 30.0)), 0.2),
        sub(Cone(v(-9.4, 5.0, h + 2.2), v(-5.0, 8.6, h + 1.6), 0.16, 0.16), 0.05),
    ];
    rock.extend(lion::litter(cfg, h, seed));
    let mut ledge = Field::from_ops(&rock, cfg.vox(0.08), 0.6);
    ledge.map(|p, d| d.max(h - 0.6 - p[2]));
    Ok((ledge.to_solid()?.union(&f.to_solid()?), top[2] - h))
}
