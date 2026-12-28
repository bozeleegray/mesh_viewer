//! Caramel Dragon, Large, 50 mm base: the oldest hunger in the candy realm, a dragon of slow, golden caramel that never
//! quite sets. It rears over a cluster of chocolate-dipped nuts with its wings half spread and its hide running off it in
//! ropes. Candy corn stands in a crest from its skull to its tail, and its horns are twisted barley sugar.
use crate::bases::base_dims;
use crate::geom::{interp, rot, v, M3, UP, V3};
use crate::kits::dragon::skull;
use crate::kits::candy::{assemble, corn_in, frosting, sprinkles, TwistTube};
use crate::kits::dragon::eyes;
use crate::kits::limbs::limb;
use crate::kits::true_dragon::{fore_leg, hind_leg, spine, wing, ROCK};
use crate::kits::undead::relief;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, ops_bounds, Displace, Ellipsoid, Field, Op, Prim, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 4826;
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let b = spine(cfg, h);
    let mut ops = b.tubes(0.1);
    for (y, z, rad, pitch, k) in [
        (-2.0, 19.6, v(4.5, 3.8, 4.4), 22.0, 1.5),
        (0.2, 15.2, v(4.3, 4.0, 4.3), 32.0, 1.5),
        (3.7, 11.6, v(3.9, 3.6, 3.4), 40.0, 1.2),
        (-3.6, 24.0, v(2.3, 2.3, 2.8), -5.0, 1.2),
    ] {
        ops.push(add(Ellipsoid(v(0.0, y, h + z), rad, rot(pitch, 0.0, 0.0)), k));
    }
    let (hc, h_r) = (v(0.0, -7.1, h + 33.6), rot(10.0, 0.0, 0.0));
    let hp = |x: f64, y: f64, z: f64| hc + h_r * v(x, y, z);
    // the bare head: horns, frills and crest are of candy. The last teeth, at the corners of the gape, are left out
    let head = skull(cfg, hc, h_r, 32.0);
    let in_front = |o: &Op| {
        let (lo, hi) = o.prim.bbox();
        o.cut || h_r.inv((lo + hi) / 2.0 - hc)[1] < -1.2
    };
    let mut det: Vec<Op> = head.det.into_iter().filter(in_front).collect();
    ops.extend(head.body);
    ops.push(add(limb(&[b.p[0], hp(0.0, 1.4, -0.4)], &[b.r[0], 1.75], 4), 0.7));
    for sx in [-1.0, 1.0] {
        hind_leg(cfg, sx, h, &mut ops, &mut det);
        fore_leg(cfg, sx, h, &mut ops, &mut det);
        let horn = [
            hp(sx * 1.15, 1.2, 1.4),
            hp(sx * 2.4, 3.0, 3.8),
            hp(sx * 3.4, 5.6, 4.2),
            hp(sx * 3.4, 7.8, 2.8),
            hp(sx * 4.2, 9.2, 3.8),
        ];
        det.push(add(TwistTube::tapered(&horn, &[1.15, 1.0, 0.8, 0.6, 0.36], 3, 0.24, 4.2), 0.25));
        // cheek horns of candy corn
        for (y, z, l) in [(0.6, -0.9, 1.9), (1.7, -0.3, 2.2)] {
            det.extend(corn_in(cfg, hp(sx * 1.7, y, z), h_r * v(sx * 0.7, 0.9, -0.1), l + 0.9, 0.72, 0.12, 0.08));
        }
    }
    // crest of candy corn down the spine
    let last = b.p.len() - 1;
    let end = b.s[last];
    let mut at = 0.6;
    while at < end - 0.8 {
        let i = b.s.partition_point(|&s| s < at);
        let l = interp(at, &[0.0, 6.0, 14.0, 22.0, 30.0, 45.0, end], &[1.9, 2.5, 3.7, 3.5, 2.9, 1.9, 1.3]);
        let root = b.p[i] + b.back[i] * (b.r[i] - 0.45);
        det.extend(corn_in(cfg, root, b.back[i] + b.t[i] * 0.45, l + 0.45, 0.36 * l, 0.15, 0.1));
        at += 0.8 * l;
    }
    // tail tip
    det.extend(corn_in(cfg, b.p[last] - b.t[last] * 0.6, b.t[last], 5.2, 1.7, 0.35, 0.09));
    let wings: Vec<Op> = [-1.0, 1.0].into_iter().flat_map(|sx| wing(cfg, sx, h)).collect();
    let mut drips = Vec::new();
    let drip = |p: V3, l: f64, r0: f64, k: f64| {
        let e = p - UP * l;
        [
            add(Tube::new(&[p + UP * 0.3, p - UP * 0.35 * l, e], &[r0, 0.55 * r0 + 0.12, rf(0.4 * r0)], false), k),
            add(Sphere(e, 0.72 * r0 + 0.06), 0.2),
        ]
    };
    for sx in [-1.0, 1.0] {
        for (x, y, z, l) in [
            (13.0, 4.2, 28.6, 2.6),
            (9.4, 4.2, 25.0, 3.4),
            (6.4, 4.2, 23.4, 2.4),
            (17.0, 11.4, 19.6, 3.6),
            (20.5, 7.6, 27.8, 2.8),
            (19.3, 3.2, 35.4, 2.2),
        ] {
            drips.extend(drip(v(sx * x, y, h + z), l * (if sx > 0.0 { 1.0 } else { 0.8 }), 0.85, 0.45));
        }
        drips.extend(drip(v(sx * 5.4, -2.9, h + 15.4), 2.6, 1.0, 0.45));
        drips.extend(drip(v(sx * 2.2, -4.2, h + 13.8), 2.4, 1.0, 0.45));
    }
    for (x, y, l) in [(0.0, -5.2, 3.4), (0.7, -3.6, 2.0), (-0.8, -4.0, 2.6)] {
        let hinge = v(0.0, 1.0, -1.15);
        drips.extend(drip(hc + h_r * (hinge + rot(32.0, 0.0, 0.0) * (v(x, y, -2.1) - hinge)), l, 0.7, 0.25));
    }

    // chocolate-dipped nut cluster in place of the boulder
    let (c0, rad) = (ROCK.0 + UP * h, ROCK.1);
    let n1 = Arc::new(Noise3::new(2.4, SEED));
    let mut rng = Rng::new(SEED);
    let mut rock = vec![add(Ellipsoid(c0, rad - V3::splat(0.5), M3::ID), 0.0)];
    let gold = PI * (3.0 - 5.0_f64.sqrt());
    for i in 0..46 {
        let z = 1.0 - (i as f64 + 0.5) / 34.0;
        if z < -0.4 {
            break;
        }
        let q = (1.0 - z * z).sqrt();
        let a = i as f64 * gold;
        let u = v(q * a.cos(), q * a.sin(), z);
        let c = c0 + u.zip(rad - V3::splat(1.75), |a, b| a * b);
        rock.push(add(
            Displace(
                Ellipsoid(
                    c,
                    v(2.0, 1.55, 1.75),
                    rot(rng.uniform(-40.0, 40.0), rng.uniform(-40.0, 40.0), rng.uniform(0.0, 180.0)),
                ),
                relief(&n1, 0.1, v(3.0, 3.0, 1.0)),
                0.12,
            ),
            0.22,
        ));
    }

    let bounds = [&ops, &rock, &wings, &det, &drips].map(|o| ops_bounds(o));
    let (lo, hi) = bounds.into_iter().reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap();
    let mut f = Field::new(v(lo[0] - 1.0, lo[1] - 1.0, (lo[2] - 1.0).max(h - 0.8)), hi + V3::splat(1.0), cfg.vox(0.146));
    f.apply_ops(&ops);
    // slow folds of caramel instead of scales
    let muzzle = hp(0.0, -2.6, 0.0);
    f.ripple(0.8, |p| {
        let w = n1.at(v(p[0], p[1], p[2] * 0.45));
        let sag = (2.1 * (p[2] - h) + 2.6 * w + 0.5 * p[1]).sin();
        let quiet = (((p - muzzle).len() - 4.6) / 2.0).clamp(0.0, 1.0);
        -quiet * (0.13 * sag + 0.16 * w)
    });
    f.apply_ops(&rock);
    f.apply_each(&det);
    f.apply_each(&wings);
    f.apply_ops(&drips);
    eyes(&mut f, &head.marks);
    let top = f.surface_point(head.marks.top, UP, 4.0).ok_or("no crown")?;

    let mut ground = vec![frosting(h, r_top, SEED, 0.7, 1.0)];
    ground.extend(
        [(0.0, 1.0, 9.6, 8.2), (0.6, -11.4, 11.4, 8.4), (8.6, 14.6, 7.4, 4.2), (-9.4, 6.6, 4.4, 3.6), (14.4, 3.6, 3.2, 3.6)]
            .map(|(x, y, a, b)| add(Ellipsoid(v(x, y, h + 0.6), v(a, b, 0.85), M3::ID), 0.5)),
    );
    let nuts = [(-14.4, -8.6, 30.0), (-16.6, -4.6, 80.0), (15.0, -9.6, 120.0), (-12.6, 13.6, 10.0), (-15.4, 11.4, 60.0)];
    for (x, y, a) in nuts.iter().copied() {
        ground.push(add(
            Displace(
                Ellipsoid(v(x, y, h + 1.5), v(2.3, 1.45, 1.35), rot(0.0, 8.0, a)),
                relief(&n1, 0.12, v(3.0, 3.0, 1.0)),
                0.14,
            ),
            0.12,
        ));
    }
    ground.extend(sprinkles(
        cfg,
        h,
        r_top,
        50,
        SEED,
        &[
            &[(0.0, 1.0, 9.4), (0.6, -11.4, 10.6), (8.6, 14.6, 6.4), (14.4, 3.6, 4.0)][..],
            &nuts.iter().copied().map(|(x, y, _)| (x, y, 3.2)).collect::<Vec<_>>(),
        ]
        .concat(),
        0.7,
    ));

    figure(assemble(cfg, DIAM, SEED, vec![f], &ground, 0.134)?, &[("top", top[2] - h)])
}
