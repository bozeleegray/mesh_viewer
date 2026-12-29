//! Níðhöggr, Large, 50 mm base: the dragon of Norse mythology that gnaws from beneath at a root of the world tree Yggdrasil, in Niflheim among the serpents of Náströnd. The Völuspá calls it a gleaming adder and a dragon flying, carrying corpses in its feathers. It crouches under the great arched root, jaws clamped on the wood, its feathered wings half raised, the bones and skulls of the dead strewn about it.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{frame, interp, linspace, rot, v, M3, UP, V3};
use crate::kits::common::arclen;
use crate::kits::dragon::{eyes, head_with, scale_pass, Marks, Trim};
use crate::kits::fiend::placed;
use crate::kits::griffon::feather_wing_ops;
use crate::kits::limbs::limb;
use crate::kits::parts::{bone_ops, small_skull};
use crate::kits::true_dragon::{claw, dorsal_spines, hind_leg, Spine};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, ops_bounds, Cone, Ellipsoid, Field, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};

const SEED: u64 = 2093;

/// Right-handed frame (columns) with the first axis along a and the second as near b as possible.
fn turn(a: V3, b: V3) -> M3 {
    let a = a.unit();
    let b = b.perp(a);
    M3([a, b, a.cross(b)])
}

/// The great root: tubes, bark furrows along each limb's axis, and the bitten hollow.
fn root_field(cfg: &Cfg, h: f64) -> Field {
    let rf = |r| cfg.r_feature(r);
    let zs = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let limbs: [(&[V3], &[f64]); 4] = [
        (
            &[
                zs(15.0, 11.4, -1.5),
                zs(11.6, 9.0, 9.6),
                zs(5.6, 4.6, 15.6),
                zs(0.0, 0.0, 17.0),
                zs(-5.6, -4.4, 16.2),
                zs(-11.4, -8.6, 10.6),
                zs(-14.8, -11.4, -1.5),
            ],
            &[4.5, 4.0, 3.7, 3.7, 3.7, 3.9, 4.5],
        ),
        (&[zs(8.4, 6.6, 13.2), zs(7.6, 11.8, 9.0), zs(5.0, 15.6, 4.0), zs(3.6, 18.6, -1.2)], &[1.8, 1.55, 1.5, 1.5]),
        (&[zs(-7.4, -5.6, 14.8), zs(-12.6, -2.0, 11.8), zs(-16.6, 1.0, 5.0), zs(-18.6, 3.0, -1.2)], &[1.8, 1.55, 1.5, 1.5]),
        (&[zs(12.0, 9.2, 6.5), zs(16.6, 7.0, 3.0), zs(19.8, 5.6, -1.0)], &[1.9, 1.55, 1.45]),
    ];
    let (mut ops, mut bits) = (Vec::new(), Vec::new());
    for (ctrl, radii) in limbs {
        let p = spline(ctrl, 10);
        let knots: Vec<f64> = linspace(0.0, 1.0, radii.len()).collect();
        let r: Vec<f64> = linspace(0.0, 1.0, p.len()).map(|u| interp(u, &knots, radii)).collect();
        ops.push(add(Tube::new(&p, &r, true), 0.9));
        let s = arclen(&p);
        bits.extend((1..p.len()).map(|i| {
            let e = (p[i] - p[i - 1]).unit();
            let (u, w, _) = frame(e, UP);
            (p[i - 1], [e, u, w], s[i] - s[i - 1], s[i - 1], r[i - 1])
        }));
    }
    // burls and knuckles
    for (c, rad) in [(zs(9.4, 6.4, 12.0), 2.6), (zs(-9.6, -8.8, 12.8), 2.3), (zs(-1.0, 0.4, 19.0), 2.2)] {
        ops.push(add(Ellipsoid(c, v(rad, rad, rad * 0.85), M3::ID), 1.6));
    }
    let mut f = Field::from_ops(&ops, cfg.vox(0.16), 1.4);
    let (n_b, n_f) = (Noise3::new(1.7, SEED + 3), Noise3::new(3.0, SEED + 4));
    f.ripple(1.2, |p| {
        // round and along the nearest limb
        let (mut best, mut ang, mut along) = (f64::INFINITY, 0.0, 0.0);
        for (a, [e, u, w], l, s, r) in &bits {
            let t = (p - *a).dot(*e).clamp(0.0, *l);
            let q = p - *a - *e * t;
            if q.len() - r < best {
                (best, ang, along) = (q.len() - r, q.dot(*w).atan2(q.dot(*u)), t + s);
            }
        }
        let furrow = (ang * 5.0 + along * 0.22 + 1.8 * n_b.at(p)).sin().abs();
        cfg.pick(0.45, 0.35) * (1.0 - furrow / 0.5).clamp(0.0, 1.0) - 0.14 + 0.32 * n_f.at(p)
    });
    // along the root, toward its front-right foot, and across it, toward the front left
    let along = v(-0.78, -0.62, 0.0).unit();
    let across = v(-along[1], along[0], 0.0);
    // the gnawed hollow in the underside, either side of the jaws
    let g = v(-4.0, -3.2, h + 16.6);
    let ru = M3([along, across, UP]);
    for (du, dn, dz, rad) in
        [(3.0, 1.0, -3.7, v(1.9, 3.0, 2.1)), (-2.9, 0.8, -3.6, v(1.8, 2.8, 2.2)), (4.2, 2.6, -2.2, v(1.3, 2.0, 1.5))]
    {
        f.sub(Ellipsoid(g + along * du + across * dn + UP * dz, rad, ru), 0.15);
    }
    let mut rng = Rng::new(SEED + 9);
    // splinters hanging round the bite
    for du in [-4.2, -3.2, 3.0, 4.2, 5.4, 6.4] {
        let a = g + along * du + across * rng.uniform(0.6, 2.4) + UP * -1.7;
        let b = a + v(rng.uniform(-0.4, 0.4), rng.uniform(-0.4, 0.4), -rng.uniform(2.0, 2.8));
        f.add(Cone(a, b, 0.65, rf(0.3)), 0.15);
    }

    f.floor(h - 0.6);
    f
}

/// The dragon, the height of its crown over the base top, and where its right forefoot stands on a skull.
fn dragon(cfg: &Cfg, h: f64) -> Result<(Manifold, f64, V3)> {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let zs = |x: f64, y: f64, z: f64| v(x, y, h + z);
    // the head in profile to the front, jaws raised and open into the underside of the root
    // size of the dragon over the Young Dragon parts it is built from
    let ks = 1.3;
    let fwd = v(-0.76, -0.12, 0.64).unit();
    let hz = (UP - fwd * UP.dot(fwd)).unit();
    let h_r = M3([(-fwd).cross(hz), -fwd, hz]);
    let bite = zs(-2.2, -5.9, 10.8);
    let hc = bite - h_r * v(0.0, -3.2, -2.5) * ks;

    // without the chin frill: its fins made the open lower jaw read as a second spiny tail
    let head = head_with(cfg, V3::splat(0.0), M3::ID, 33.0, Trim { fins: true, chin: false, rings: true, rays: true, shape: V3::splat(1.0) });
    let at = |q: V3| hc + h_r * q * ks;
    let marks = Marks {
        eyes: head.marks.eyes.map(|(o, d)| (at(o), h_r * d)),
        top: at(head.marks.top),
        mouth: (at(head.marks.mouth.0), at(head.marks.mouth.1)),
    };
    let mut skull = placed(head.body, ks, h_r, hc, 0.0);
    let mut det = placed(head.det, ks, h_r, hc, 0.0);
    // the corners of the gape, carrying the lower jaw clearly off the skull
    for sx in [-1.0, 1.0] {
        skull.push(add(Cone(at(v(sx * 1.2, 0.9, -0.6)), at(v(sx * 0.9, -0.5, -2.5)), 0.95, 0.75), 0.5));
    }
    let hinge = v(0.0, 1.0, -1.15);
    let chin = hinge + rot(33.0, 0.0, 0.0) * (v(0.0, -5.0, -1.95) - hinge);
    // a deep lower jaw that reads at a distance
    skull.push(add(Cone(at(v(0.0, 0.3, -2.0)), at(chin), 1.75, 1.05), 0.45));
    let neck = hc + h_r * v(0.0, 1.4, -0.4) * ks;
    let ctrl = [
        neck,
        neck - fwd * 2.6 + v(0.2, 0.0, -0.3),
        zs(5.4, -7.4, 7.4),
        zs(9.0, -8.6, 6.8),
        zs(11.8, -5.6, 7.0),
        zs(13.4, -1.4, 6.4),
        zs(16.6, 1.8, 4.4),
        zs(20.0, -1.8, 2.6),
        zs(18.8, -9.0, 2.0),
        zs(13.8, -15.2, 1.8),
        zs(6.0, -19.3, 1.5),
        zs(-1.8, -20.2, 1.4),
        zs(-7.4, -18.2, 1.6),
        zs(-9.0, -15.6, 3.0),
    ];
    let ps = spline(&ctrl, 8);

    let end = arclen(&ps)[ps.len() - 1];
    let knots = [0.0, 4.0, 8.0, 11.0, 15.0, 19.0, 23.0, 28.0, 36.0, 48.0, end];
    let radii = [1.9, 2.0, 2.6, 3.2, 3.6, 3.4, 2.9, 2.4, 1.75, 1.2, 0.65];
    let b = Spine::along(ps, &knots, &radii, 0.0, cfg.r_haft(0.5), |_, s| {
        let w = ((9.0 - s) / 6.0).clamp(0.0, 1.0);
        hz * w + UP * (1.0 - w)
    });
    // the way the body faces
    let f_dir = v(-0.55, -0.83, 0.0).unit();
    // its left
    let lat = v(-f_dir[1], f_dir[0], 0.0);
    let yaw = f_dir[0].atan2(-f_dir[1]).to_degrees();
    let ry = rot(0.0, 0.0, yaw);
    let (ss, hp) = (zs(9.8, -7.8, 7.0), zs(13.0, -2.2, 6.6));

    let mut ops = b.tubes(0.1);
    ops.extend([
        add(Ellipsoid(ss + f_dir * 0.2, v(2.7, 3.6, 2.7), ry), 1.4),
        add(Ellipsoid((ss + hp) / 2.0 + UP * -0.4, v(4.0, 5.2, 3.9), ry), 1.4),
        add(Ellipsoid(hp, v(3.9, 4.0, 3.6), ry), 1.4),
    ]);

    ops.extend(skull);
    ops.push(add(Cone(b.p[0], neck, b.r[0], 2.1), 0.7));
    // hind legs (the Young Dragon's, smaller and turned to the body's heading); the kit's minimum toe and claw widths shrink
    // with them, so on FDM they are grown
    for sx in [-1.0, 1.0] {
        let (mut leg, mut claws) = (Vec::new(), Vec::new());
        hind_leg(cfg, sx, 0.0, &mut leg, &mut claws);
        let c = v(hp[0], hp[1], h) - ry * v(0.0, 2.8 * 0.88, 0.0);
        ops.extend(placed(leg, 0.88, ry, c, fp(0.0, 0.1)));
        det.extend(placed(claws, 0.88, ry, c, fp(0.0, 0.1)));
    }
    // forelegs, the right forefoot planted on a skull
    let paws = [-1.0, 1.0].map(|sx| {
        let paw = ss + lat * sx * 6.2 + f_dir * 3.8;
        v(paw[0], paw[1], h + if sx < 0.0 { 3.7 } else { 0.9 })
    });
    for (sx, paw) in [-1.0, 1.0].into_iter().zip(paws) {
        let sh = ss + lat * sx * 3.3 + UP * 0.6;
        let el = ss + lat * sx * 6.8 - f_dir * 0.6;
        let wr = paw - f_dir * 1.1 + UP * 2.1;
        ops.extend([
            add(Ellipsoid(sh, v(2.6, 2.9, 3.1), ry), 1.1),
            add(limb(&[sh, el, wr, paw], &[2.2, 1.6, 1.25, 1.3], 8), 0.5),
            add(Ellipsoid(paw, v(1.75, 1.9, 0.9), ry), 0.4),
        ]);
        for a in [-34.0, 0.0, 34.0] {
            let d = rot(0.0, 0.0, a) * f_dir;
            let mut q = paw + d * 3.2;
            q[2] = if sx > 0.0 { h + 0.5 } else { paw[2] - 1.5 };
            ops.push(add(limb(&[paw + d * 0.8, (paw + q) / 2.0 + UP * 0.55, q], &[0.8, 0.72, 0.62], 6), 0.15));
            det.extend(claw(cfg, q, (q - paw).unit(), -UP, 1.9, 0.54));
        }
    }
    // feathered wings, half raised, the broad side to the front: from the wing's own span and feather directions to these
    let mut wings = Vec::new();
    for (sx, back, span, down) in
        [(-1.0, 3.4, v(-0.04, 0.6, 0.8), v(-0.92, 0.3, -0.25)), (1.0, 1.0, v(0.56, 0.3, 0.77), v(0.66, 0.12, -0.74))]
    {
        let root = ss - f_dir * back + lat * sx * 2.6 + UP * 2.8;
        let own = turn(v(sx * 6.1, 0.1, 7.0), v(0.0, 1.0, -0.3));
        let m = turn(span, down) * M3([v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), UP].map(|e| own.inv(e)));
        // grown until thick enough to print
        wings.extend(placed(feather_wing_ops(cfg, sx, V3::splat(0.0)), 1.3, m, root, fp(0.26, 0.38)));
        ops.push(add(Ellipsoid(root, v(2.2, 2.6, 1.9), ry), 1.0));
    }
    let ((lo, hi), (lo1, hi1)) = (ops_bounds(&ops), ops_bounds(&wings));
    let mut f = Field::new(lo.min(lo1) - V3::splat(2.0), hi.max(hi1) + V3::splat(2.0), cfg.vox(fp(0.14, 0.145)));
    f.apply_ops(&ops);
    scale_pass(&mut f, &b.trunk(), &[(marks.mouth.0, marks.mouth.1, 0.9)], 0.6, SEED);
    f.apply_each(&det);
    f.apply_each(&dorsal_spines(cfg, &b, fp(0.7, 1.1)));
    f.apply_each(&wings);
    eyes(&mut f, &marks);
    f.floor(h - 0.6);
    let top = f.surface_point(marks.top, UP, 4.0).ok_or("no crown")?;
    Ok((f.to_solid()?, top[2] - h, paws[0]))
}

/// Skulls and long bones of the dead.
fn remains(cfg: &Cfg, h: f64, skull_paw: V3) -> Result<Manifold> {
    let mut g = small_skull(cfg, v(skull_paw[0], skull_paw[1], h + 1.4), -38.0, -6.0, 0.0, 1.0, false, None);
    for (x, y, yaw, pitch, roll, sc, jaw, z) in [
        (-4.2, -12.2, 4.0, -14.0, 0.0, 1.15, true, 2.9),
        (-10.8, -5.4, -20.0, -12.0, 8.0, 1.05, false, 2.2),
        (2.6, -15.0, -14.0, -14.0, -6.0, 1.05, false, 2.5),
    ] {
        g.extend(small_skull(cfg, v(x, y, h + z * sc), yaw, pitch, roll, sc, jaw, None));
    }
    for (a, b) in [
        ((-9.0, -15.4), (-3.6, -16.4)),
        ((-12.6, 1.6), (-7.2, -1.0)),
        ((-1.0, -7.4), (-7.8, -7.0)),
        ((0.4, -17.0), (-1.8, -12.6)),
        ((-8.6, 9.6), (-3.0, 11.0)),
        ((-6.4, 5.2), (-8.4, 10.8)),
    ] {
        g.extend(bone_ops(cfg, v(a.0, a.1, h + 0.55), v(b.0, b.1, h + 0.6), 0.55, 1.0));
    }

    let mut ground = Field::from_ops(&g, cfg.vox(0.11), 0.8);
    ground.floor(h - 0.6);
    ground.to_solid()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    let (_, h, _) = base_dims(DIAM);
    let (body, head_top, skull_paw) = dragon(cfg, h)?;
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    let parts = [base, root_field(cfg, h).to_solid()?, body, remains(cfg, h, skull_paw)?];
    figure(Manifold::batch_union(&parts), &[("head_top", head_top)])
}
