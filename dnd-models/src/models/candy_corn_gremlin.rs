//! Candy Corn Gremlin, Small, 25 mm base: a knee-high pest of the candy realm, a living kernel of candy corn with a
//! grin too wide for it, all elbows and long fingers. It comes bounding over a spill of its own kind, brandishing a
//! two-tined pastry fork.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::candy;
use crate::kits::limbs::{limb_swell, FlatCone};
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Func, Sphere, Tube};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 4813;
    let (_, h, r_top) = base_dims(DIAM);
    let rb = rot(10.0, -6.0, 8.0);
    let c = v(0.0, 0.6, h + 5.6);
    let p = |x: f64, y: f64, z: f64| c + rb * v(x, y, z);
    let ell = |at: V3, r: V3| Ellipsoid(at, r, rb);
    let mut ops = vec![
        add(ell(p(0.0, 0.0, 1.2), v(4.7, 3.8, 2.9)), 0.0),
        add(ell(p(0.0, 0.0, 4.0), v(4.1, 3.4, 3.4)), 1.2),
        add(ell(p(0.0, 0.0, 7.4), v(3.0, 2.6, 3.2)), 1.4),
        add(ell(p(0.0, 0.0, 10.6), v(1.9, 1.75, 2.7)), 1.2),
        add(ell(p(0.0, 0.1, 12.6), v(1.05, 1.0, 1.5)), 0.8),
    ];
    for z in [5.35, 9.3] {
        // grooves between the three colors
        let groove = move |q: V3| ((q - c).dot(rb.0[2]) - z).abs() - 0.14;
        ops.push(sub(Func(groove, c - V3::splat(7.0), c + v(7.0, 7.0, 14.0)), 0.12));
        ops.push(add(ell(p(0.0, 0.0, z), if z < 7.0 { v(3.55, 3.0, 1.2) } else { v(2.15, 1.95, 1.2) }), 0.05));
    }

    // the grin, across the two lower bands
    let lip: Vec<f64> = linspace(-3.3, 3.3, 9).collect();
    for x in lip.windows(2) {
        let at = |x: f64| p(x, -3.75 + 0.075 * x * x, 2.7 + 0.13 * x * x);
        let r = |x: f64| 1.02 - 0.2 * x.abs() / 3.3;
        ops.push(sub(Cone(at(x[0]), at(x[1]), r(x[0]), r(x[1])), 0.1));
    }
    let tip = cfg.tip(0.24);
    for x in linspace(-2.75, 2.75, 8) {
        let (y, z) = (-3.2 + 0.085 * x * x, 2.7 + 0.13 * x * x);
        ops.push(add(Cone(p(x, y, z + 1.25), p(x + 0.1, y - 0.15, z - 0.05), 0.58, tip), 0.04));
        ops.push(add(Cone(p(x + 0.35, y + 0.1, z - 1.2), p(x + 0.35, y - 0.1, z), 0.55, tip), 0.04));
    }
    for sx in [-1.0, 1.0] {
        // eyes, brows, ears
        ops.push(add(Sphere(p(sx * 1.45, -2.5, 6.9), 1.12), 0.06));
        ops.push(sub(Sphere(p(sx * 1.3, -3.72, 6.85), 0.42), 0.05));
        let brow = [p(sx * 0.35, -3.15, 7.25), p(sx * 1.4, -3.35, 8.05), p(sx * 2.7, -2.4, 8.7)];
        ops.push(add(Tube::new(&brow, &[0.5, 0.5, 0.36], false), 0.1));
        let side = rb * v(-sx * 0.5, 0.0, 0.85);
        let ear = FlatCone::new(p(sx * 2.7, 0.2, 7.2), p(sx * 7.6, 1.8, 10.2), 1.35, 0.3, 0.9, side);
        ops.push(add(ear.rounded(0.3), 0.3));
        let hollow = FlatCone::new(p(sx * 3.6, -0.35, 7.7), p(sx * 6.4, 0.65, 9.4), 0.65, 0.2, 0.55, side);
        ops.push(sub(hollow.rounded(0.15), 0.1));
    }
    ops.push(add(Cone(p(0.0, -3.0, 5.6), p(0.0, -4.6, 5.2), 0.55, 0.4), 0.15));

    // legs: the right one planted ahead, the left one kicking off behind
    for (sx, leg) in [
        (-1.0, [p(-2.4, -0.4, 0.4), v(-4.6, -4.0, h + 4.6), v(-3.6, -2.8, h + 1.9), v(-3.8, -5.4, h + 0.95)]),
        (1.0, [p(2.4, 0.6, 0.2), v(4.9, 1.8, h + 3.6), v(3.6, 5.2, h + 2.6), v(4.0, 4.6, h + 0.9)]),
    ] {
        ops.push(add(limb_swell(&leg, &[1.15, 0.85, 0.62, 0.75], 8, &[(0.34, 0.15)]), 0.35));
        let fw = v(sx * 0.15, -1.0, 0.0).unit();
        for a in [-0.55, 0.0, 0.55] {
            let d = (fw + v(a, 0.0, 0.0)).unit();
            let mut t = leg[3] + d * 1.9;
            t[2] = h + 0.95;
            ops.push(add(Cone(leg[3], t, 0.55, 0.42), 0.15));
            ops.push(add(Cone(t, t + d * 0.9 - UP * 0.3, 0.38, cfg.tip(0.12)), 0.05));
        }
    }

    // arms: fork overhead in the right hand, the left clawing forward
    let (hr, hl) = (v(-7.4, -1.6, h + 14.0), v(7.0, -5.0, h + 9.6));
    for arm in [[p(-3.6, -0.3, 4.4), v(-7.6, 0.6, h + 9.6), hr], [p(3.6, -0.4, 4.2), v(7.2, -0.6, h + 8.2), hl]] {
        ops.push(add(limb_swell(&arm, &[0.95, 0.68, 0.62], 10, &[(0.5, 0.12)]), 0.3));
    }
    ops.push(add(Sphere(hr, 1.05), 0.2));
    ops.push(add(Ellipsoid(hl, v(0.95, 0.75, 0.95), M3::ID), 0.2));
    for a in linspace(-0.8, 0.8, 4) {
        let (d1, d2) = (v(a, -1.0, 0.55).unit(), v(a * 0.7, -1.0, -0.5).unit());
        let knuckle = hl + d1 * 1.6;
        ops.push(add(Tube::new(&[hl, knuckle, knuckle + d2 * 1.2], &[0.48, 0.44, 0.4], false), 0.08));
        ops.push(add(Cone(knuckle + d2 * 1.1, knuckle + d2 * 2.1 - UP * 0.2, 0.4, cfg.tip(0.2)), 0.04));
    }
    let fd = v(0.5, -0.45, 0.75).unit();
    let sd = fd.cross(v(0.2, 1.0, 0.1)).unit();
    ops.push(add(rod(hr - fd * 4.8, hr + fd * 3.6, cfg.r_haft(0.5)), 0.08));
    for i in 0..4 {
        let q = hr + fd * (-0.6 + 0.42 * i as f64) - sd * 0.1;
        ops.push(add(rod(q + v(-0.55, -0.55, 0.0), q + v(0.5, -0.65, 0.0), 0.33), 0.06));
    }
    let y0 = hr + fd * 3.6;
    for sg in [-1.0, 1.0] {
        let tine = [y0, y0 + sd * (sg * 0.95) + fd * 0.5, y0 + sd * sg + fd * 3.4];
        ops.push(add(Tube::new(&tine, &[0.5, 0.48, 0.2], false), 0.06));
    }

    candy::stout_ops(cfg, &mut ops);
    let f = candy::figure_field(cfg, &ops, h, 0.085);
    let mut ground = vec![candy::frosting(h, r_top, SEED, 0.6, 1.0)];
    let mut clear = Vec::new();
    for (x, y, a) in
        [(-7.0, 2.6, 0.4_f64), (-5.2, 5.8, 2.2), (0.2, 7.8, 4.0), (7.8, -1.4, 5.4), (4.6, -7.6, 1.0), (-0.6, -8.4, 3.0)]
    {
        ground.extend(candy::corn(cfg, v(x, y, h + 1.2), v(a.cos(), a.sin(), 0.1), 2.9, 1.05));
        clear.push((x, y, 2.4));
    }
    clear.extend([(-3.8, -6.0, 2.6), (4.0, 4.0, 2.4)]);
    ground.extend(candy::sprinkles(cfg, h, r_top, 16, SEED, &clear, 0.6));
    Ok(candy::assemble(cfg, DIAM, SEED, vec![f], &ground, 0.09)?.into())
}
