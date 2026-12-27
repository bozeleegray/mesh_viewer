//! The gray oozes, from `detailed/gray_ooze.py` and `psychic_gray_ooze.py`: one sculpt, the psychic one with lobes and rings.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::monster::undead::skull_ops;
use crate::kits::common::{crust, largest};
use crate::kits::limbs::limb;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use std::sync::Arc;

/// The sheet of slime: a height over the plate, falling to nothing at a lobed edge.
fn slick(h: f64, seed: u64) -> impl Prim {
    let nz = Arc::new(Noise3::new(2.4, seed + 7));
    let fn_ = {
        let nz = nz.clone();
        move |p: V3| {
            let (x, y) = (p[0] - 0.2, p[1] - 0.6);
            let (a, r) = (y.atan2(x), (x * x + y * y).sqrt());
            let edge = 9.3 + 0.75 * (3.0 * a + 0.7).sin() + 0.55 * (5.0 * a + 2.0).sin() + 0.35 * (8.0 * a).sin();
            let q = (1.0 - r / edge).clamp(0.0, 1.0);
            let top = h
                + 0.25
                + 1.15 * q.powf(0.42)
                + 0.16 * nz.at(v(p[0], p[1], p[2] * 0.0)) * (q * 5.0).min(1.0)
                + 0.1 * (2.6 * r + 2.0 * (2.0 * a).sin()).sin() * (q * 4.0).min(1.0);
            smax((p[2] - top) * 0.7, (r - edge) * 0.7, 0.4)
        }
    };
    Func(fn_, v(-11.6, -11.6, h - 0.8), v(11.6, 11.6, h + 2.2))
}

/// A corroded breastplate about c: M columns are left, out of the chest, up.
fn breastplate(cfg: &Cfg, c: V3, m: M3, seed: u64) -> impl Prim {
    let nz = Arc::new(Noise3::new(1.0, seed));
    let t = cfg.pick(0.38, 0.58);
    let fn_ = {
        let nz = nz.clone();
        move |p: V3| {
            let d = vec![p[0] - c[0], p[1] - c[1], p[2] - c[2]];
            let [u, v_, w] = m.inv(v(d[0], d[1], d[2])).0;
            let waist = 1.0 - 0.16 * (-((w + 1.7) / 0.9).powi(2)).exp() + 0.05 * (-w - 2.2).clamp(0.0, 1.0);
            let (rx, ry) = (2.55 * waist, 1.75 * waist + 0.22 * (-(u / 0.35).powi(2)).exp()); // keeled down the middle
            let wt = (w - 0.6).max(0.0);
            let k0 = ((u / rx).powi(2) + (v_ / ry).powi(2) + (wt / 3.1).powi(2)).sqrt() + 1e-06;
            let k1 = ((u / rx.powi(2)).powi(2) + (v_ / ry.powi(2)).powi(2) + (wt / 9.6).powi(2)).sqrt() + 1e-06;
            let shell = (k0 * (k0 - 1.0) / k1).abs(); // distance to the mid-surface
            let neck = (u * u + (w - 3.5).powi(2)).sqrt() - 1.2;
            let arms = ((u.abs() - 2.85).powi(2) + ((w - 1.9) / 1.35).powi(2)).sqrt() - 0.95;
            let made = (0.2 - v_).max(w.abs() - 3.0).max((-neck).max(-arms)); // the armourer's edges
            let mut eaten = 10.0f64;
            for (hu, hw, hr) in
                [(0.95f64, 0.3f64, 0.6), (-1.15, -0.7, 0.7), (0.25, -1.75, 0.4), (-0.45, 1.05, 0.34), (1.7, -2.5, 0.75)]
            {
                eaten = eaten.min(((u - hu).powi(2) + (w - hw).powi(2)).sqrt() - hr);
            }
            let edge = made.max(-(eaten + 0.3 * nz.at(p)));
            let r = t + 0.1 * (1.0 + (made + t) / 0.35).clamp(0.0, 1.0); // rolled rims

            // a slab with round edges, so no rim or hole ends in a wedge
            (((edge + t).max(0.0).powi(2) + shell.powi(2)).sqrt() - r) * 0.75 + 0.02 * nz.at(p * 2.0)
        }
    };
    Func(fn_, c - V3::splat(4.4), c + V3::splat(4.4))
}

/// The whole figure on its base of 25 mm.
pub fn gray_ooze(cfg: &Cfg, seed: u64, psychic: bool) -> Result<Built> {
    let dd = 25.0;
    let (_, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.085);
    let rf = |r| cfg.r_feature(r);
    let (hide, patch, sag, fold) = (
        crust(seed, 0.2, 0.09, 1.2),
        Arc::new(Noise3::new(3.2, seed + 3)),
        Arc::new(Noise3::new(1.7, seed + 4)),
        Arc::new(Noise3::new(2.6, seed + 5)),
    );
    let skin = {
        let hide = hide.clone();
        let patch = patch.clone();
        let sag = sag.clone();
        let fold = fold.clone();
        move |p: V3| {
            let z = p[2] - hh;
            let a = p[0].atan2(p[1] - 2.0);
            let top = (patch.at(p) * 1.6 + (z - 4.2) * 0.3).clamp(0.0, 1.0);
            let run = 0.2
                * (1.75 * z + 2.3 * fold.at(v(p[0], p[1], p[2] * 0.5)) + 0.9 * (3.0 * a).sin()).sin()
                * ((6.5 - z) / 3.0).clamp(0.0, 1.0);
            let rope = 0.12 * (11.0 * a + 3.0 * sag.at(v(p[0], p[1], p[2] * 0.35))).sin();
            hide(p) * top + (run + rope) * (1.0 - top)
        }
    };
    let pod = {
        let sag = sag.clone();
        let hide = hide.clone();
        let patch = patch.clone();
        move |p: V3| 0.7 * hide(p) * (patch.at(p) + 0.35).clamp(0.0, 1.0) + 0.09 * sag.at(p)
    };
    let mut ops = vec![
        add(slick(hh, seed), 0.0),
        add(Displace(Ellipsoid(v(0.0, 2.2, hh + 1.8), v(6.5, 5.7, 3.4), M3::ID), skin.clone(), 0.5), 1.8),
        add(Displace(Ellipsoid(v(-0.8, 2.8, hh + 4.4), v(4.0, 3.7, 3.0), M3::ID), skin.clone(), 0.5), 1.8),
    ];
    // pseudopods
    let main = vec![
        v(-0.6, 2.4, hh + 4.6),
        v(-1.2, 2.2, hh + 8.6),
        v(-1.5, 0.6, hh + 12.2),
        v(-1.2, -2.8, hh + 14.0),
        v(-0.7, -5.9, hh + 12.6),
        v(-0.5, -7.0, hh + 10.2),
    ];
    ops.push(add(Displace(limb(&main, &[3.1, 2.3, 1.75, 1.45, 1.35, 1.75], 6), pod.clone(), 0.35), 1.5));
    let tip = main[main.len() - 1];
    ops.push(add(Displace(Ellipsoid(tip + v(0.0, -0.1, -0.2), v(1.95, 1.9, 2.05), M3::ID), pod.clone(), 0.35), 0.8));
    // brain-like lobes on the tip: two swollen lobes either side of a groove
    for dx in if psychic { &[-0.95, 0.95][..] } else { &[] } {
        ops.push(add(Displace(Ellipsoid(tip + v(*dx, -0.25, 1.25), v(1.2, 1.25, 1.05), M3::ID), pod.clone(), 0.3), 0.5));
    }
    ops.push(add(
        Displace(
            limb(
                &[v(3.0, 4.6, hh + 3.0), v(4.4, 5.2, hh + 6.0), v(4.5, 5.0, hh + 8.4), v(3.4, 4.2, hh + 9.4)],
                &[1.7, 1.15, 0.85, 0.95],
                6,
            ),
            pod.clone(),
            0.35,
        ),
        1.2,
    ));
    // ropes of slime: off the tip, and slung from the bend back to the mound
    for (x, y, z, ln, r0) in [(-1.3, -7.2, 9.0, 2.4, 0.75), (0.4, -7.6, 8.9, 1.5, 0.62), (0.2, -6.2, 8.9, 1.9, 0.6)] {
        let q = v(x, y, hh + z);
        ops.push(add(
            limb(
                &[q + v(0.0, 0.0, 0.8), q, q - v(0.0, 0.0, ln * 0.6), q - v(0.0, 0.0, ln)],
                &[r0 * 1.2, r0, rf(0.36), rf(0.46)],
                6,
            ),
            0.5,
        ));
    }
    for (a_, m, b) in [
        (v(-1.6, -1.4, 12.7), v(-2.0, -1.5, 8.4), v(-2.4, -1.2, 5.6)),
        (v(-0.6, -0.4, 11.6), v(0.2, -0.4, 8.6), v(0.9, -0.5, 6.0)),
    ] {
        let [p0, p1, p2] = [a_, m, b].map(|q| v(q[0], q[1], hh + q[2]));
        ops.push(add(
            limb(&[p0, (p0 + p1) / 2.0, p1, (p1 + p2) / 2.0, p2], &[0.95, 0.5, cfg.pick(0.4, 0.58), 0.55, 1.0], 6),
            0.6,
        ));
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 17.0), h);
    f.apply_ops(&ops);
    // blisters and burst craters
    for (az, el, r) in [
        (-62f64, 30f64, 0.85),
        (-40.0, 12.0, 0.6),
        (30.0, 52.0, 0.7),
        (75.0, 18.0, 0.9),
        (150.0, 40.0, 0.8),
        (172.0, 22.0, 0.6),
        (-140.0, 35.0, 0.9),
        (-110.0, 15.0, 0.6),
    ] {
        let (a, e) = (az.to_radians(), el.to_radians());
        let d = v(a.sin() * e.cos(), -a.cos() * e.cos(), e.sin());
        if let Some(tp) = f.surface_point(v(0.0, 2.2, hh + 2.2), d, 6.8) {
            f.add(Sphere(tp - d * r * 0.3, r), 0.35);
        }
    }
    for (az, el, r) in [(52f64, 38f64, 1.0), (-160.0, 48.0, 0.8)] {
        let (a, e) = (az.to_radians(), el.to_radians());
        let d = v(a.sin() * e.cos(), -a.cos() * e.cos(), e.sin());
        if let Some(cp) = f.surface_point(v(0.0, 2.2, hh + 2.2), d, 6.8) {
            f.add(Ring(cp - d * 0.1, d.unit(), r, cfg.pick(0.44, 0.62)), 0.35);
            f.sub(Ellipsoid(cp + d * 0.2, v(r * 0.72, r * 0.72, r * 0.8), M3::ID), 0.2);
        }
    }
    // victims
    let out = v(0.62, -0.62, 0.48).unit();
    let left = UP.cross(out).unit();
    let mm = M3([left, out, out.cross(left)]);
    f.add(breastplate(cfg, v(5.0, -3.9, hh + 3.1), mm, seed + 9), 0.12);
    // psionic rings: flat rings clamped round the pseudopod, their inner edge sunk into the column
    for &(z, cx, cy, r) in if psychic { &[(9.6, -1.25, 1.8, 2.2), (12.6, -1.5, 0.4, 1.6)][..] } else { &[] } {
        f.add(Ring(v(cx, cy, hh + z), UP, r, cfg.pick(0.34, 0.62)), 0.3);
    }
    let sk = v(-1.0, -5.6, hh + 1.75);
    f.apply_ops(&skull_ops(cfg, sk, rot(-16.0, 14.0, -14.0), cfg.pick(0.82, 0.95), 0.0, !cfg.fdm).0);
    f.add(Ellipsoid(sk + v(-0.5, 1.6, 0.2), v(2.3, 1.7, 1.5), M3::ID), 0.6); // slime closing over the back of the skull
    let sd = v(-0.13, -0.14, 1.0).unit();
    let sb = v(-7.0, -2.4, hh + 0.6); // sword, point down in the slick
    let sf = sd.cross(v(0.35, 1.0, 0.0)).unit();
    let sm = M3([sf, sd.cross(sf), sd]);
    let th = cfg.pick(0.34, 0.54);
    let nb = Arc::new(Noise3::new(0.8, seed + 12));
    let blade = {
        let nb = nb.clone();
        move |p: V3| {
            let d = vec![p[0] - sb[0], p[1] - sb[1], p[2] - sb[2]];
            let [u, v_, w] = sm.inv(v(d[0], d[1], d[2])).0;
            let e = (nb.at(p) * 1.3 - 0.1).clamp(0.0, 1.0) * ((6.6 - w) / 3.0).clamp(0.0, 1.0);
            smax(u.abs() - 0.92 + 0.5 * e, (v_.abs() - th * (1.0 - 0.3 * u.abs())).max((-w - 0.8).max(w - 7.4)), 0.1) * 0.8
        }
    };
    f.add(Func(blade, sb - v(4.0, 4.0, 1.2), sb + v(4.0, 4.0, 8.4)), 0.25);
    let g0 = sb + sd * 7.4;
    f.add(limb(&[g0 - sm.0[0] * 1.75 - sd * 0.3, g0, g0 + sm.0[0] * 1.75 - sd * 0.3], &[0.5, 0.52, 0.5], 6), 0.06);
    f.add(Cone(g0, g0 + sd * 2.4, 0.46, 0.42), 0.05);
    for j in (0..4).map(f64::from) {
        f.add(Ring(g0 + sd * (0.6 + 0.5 * j), sd.unit(), 0.36, rf(0.2)), 0.04);
    }
    f.add(Ellipsoid(g0 + sd * 2.9, v(0.68, 0.68, 0.62), M3::ID), 0.05);
    // slime hanging on the blade
    for (w_, ln) in [(3.4, 1.5), (5.4, 1.1)] {
        let q = sb + sd * w_;
        f.add(
            limb(
                &[q + sm.0[0] * 0.6, q + sm.0[0] * 0.75 - v(0.0, 0.0, ln * 0.5), q + sm.0[0] * 0.7 - v(0.0, 0.0, ln)],
                &[0.55, 0.45, rf(0.4)],
                3,
            ),
            0.25,
        );
    }
    f.add(Ellipsoid(sb + v(0.0, 0.0, 0.1), v(1.7, 1.5, 0.9), M3::ID), 0.5);
    f.map(|p, d| d.max(hh - 0.6 - p[2]));
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.25)));
    let tp = f.surface_point(v(1.6, 4.4, hh + 3.0), UP, 5.0);
    let head_top = tp.map_or(7.2, |tp| tp[2] - hh);
    let m_fig = largest(f.to_solid()?);
    // split cobbles: a crack rim and pitted stones
    let mut rng = Rng::new(seed);
    let stone = crust(seed, 0.22, 0.07, 1.1);
    let mut gops = Vec::new();
    for j in (0..5).map(f64::from) {
        let a = (200.0 + 30.0 * j).to_radians();
        let q = v(0.0, 2.0, hh) + v(a.cos(), a.sin(), 0.0) * 9.9;
        // heaved cobbles
        gops.push(add(
            Displace(
                Cuboid(
                    q + v(0.0, 0.0, 0.35),
                    v(1.1, 0.9, 0.5),
                    0.3,
                    rot(rng.uniform(-8.0, 8.0), rng.uniform(-8.0, 8.0), a.to_degrees()),
                ),
                stone.clone(),
                0.2,
            ),
            0.1,
        ));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.085), 0.6);
    ground.map(|p, d| d.max(hh - 0.6 - p[2]));
    ground.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.3)));
    let base = textured_base(dd, Style::Cobblestone, seed, cfg)?;
    Ok(Built { info: vec![("head_top", head_top)], ..Manifold::batch_union(&[base, ground.to_solid()?, m_fig]).into() })
}
