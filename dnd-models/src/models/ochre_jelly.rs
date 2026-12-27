//! Ochre Jelly, Large, 50 mm base: a yellow-brown amoeboid jelly pouring down a flight of worn dungeon stairs and
//! splitting in two as it comes, the way a blow divides it: two rearing masses, still joined by a waist of
//! stretched jelly and a few strings that have not yet snapped.
//!
//! Detail pass:
//! - Body: two smooth, heavy lobes with sagging folds that run downhill and a thick rounded lip where the jelly
//!   meets the stone (it was a lumpy crust). Fingers of jelly spill over the step edges.
//! - Division: the lobes pull apart over a narrow waist, with strings of slime slung across the gap.
//! - Pseudopods: each lobe rears one, thick at the root and swollen at the tip, with slime hanging from it.
//! - Victims: a skull and rib cage sinking into the lower lobe with one arm still reaching out, a round shield
//!   half swallowed by the upper lobe, and a sword standing in the waist.
//! - Stairs: laid stone blocks with joints, rounded, chipped nosings and hollowed treads (they were plain slabs).
//!
//! Base (flagstone): the landing at the foot of the stairs, with a dropped lantern and slime trailing from it.
//!
//! Engraved HP 45 (SRD 5.1 Ochre Jelly).
//!
//! Conventions: millimetres, Z up, the stairs descend toward -Y, x > 0 is its left side.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::bones::bone;
use crate::kits::monster::undead::skull_ops;
use crate::kits::common::largest;
use crate::kits::limbs::limb;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

/// (y of the riser edge, top z) of each step, highest first.
const STEPS: [(f64, f64); 3] = [(12.0, 5.4), (3.0, 3.6), (-6.0, 1.8)];

/// Height of the stairs above the base top at depth y.
fn floor(y: f64) -> f64 {
    for (ye, z) in STEPS.into_iter() {
        if y >= ye {
            return z;
        }
    }
    0.0
}

/// Three steps of laid blocks: joints, rounded and chipped nosings, treads hollowed by feet.
fn stairs(h: f64, r_top: f64, seed: u64) -> impl Prim {
    let (rough, chip) = (Arc::new(Noise3::new(1.3, seed)), Arc::new(Noise3::new(2.2, seed + 1)));
    let fn_ = {
        let rough = rough.clone();
        let chip = chip.clone();
        move |p: V3| {
            let z = p[2] - h;
            let mut d = 50.0f64;
            for (i, (ye, zt)) in STEPS.into_iter().enumerate() {
                let worn = 0.45 * (-((p[0] - 1.5 + 2.0 * i as f64) / 6.5).powi(2)).exp() * (-((p[1] - ye) / 3.2).powi(2)).exp();
                let ch = 0.55 * (chip.at(v(p[0], p[1] * 0.6, p[2] * 0.6 + 9.0 * i as f64)) - 0.25).clamp(0.0, 1.0);
                let sd = smax(ye + ch - p[1], z - (zt - worn), 0.7);
                let jx = (p[0] + (if i % 2 != 0 { 3.6 } else { 0.4 })) / 8.0; // joints between the blocks of this step
                let j = (jx - jx.round_ties_even()).abs() * 8.0;
                let sd = smax(sd, 0.34 - (j.powi(2) + (sd + 0.42).min(0.0).powi(2)).sqrt(), 0.12);
                d = d.min(sd);
            }
            d * 0.85 + 0.05 * rough.at(p)
        }
    };
    Func(fn_, v(-r_top, -8.0, h - 0.7), v(r_top, r_top, h + 6.2))
}

/// Adds p with the relief `by`, at most amp deep.
fn add_(ops: &mut Vec<Op>, p: impl Prim + 'static, k: f64, by: &(impl Fn(V3) -> f64 + Send + Sync + Clone + 'static), amp: f64) {
    ops.push(add(Displace(p, by.clone(), amp), k));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 1721;
    let dd = DIAM;
    let (_, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.12);
    let (rf, pick) = (|r| cfg.r_feature(r), |a, b| cfg.pick(a, b));
    let (fold, sagn) = (Arc::new(Noise3::new(5.0, SEED)), Arc::new(Noise3::new(3.0, SEED + 4)));
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let skin = {
        let sagn = sagn.clone();
        let fold = fold.clone();
        move |p: V3| {
            let z = p[2] - hh;
            let w = 1.05 * z + 0.42 * p[1] + 2.6 * fold.at(p) + 0.6 * (0.33 * p[0]).sin();
            0.3 * w.sin() * (w * 0.5 + 0.6).sin().abs() + 0.22 * sagn.at(p)
        }
    };
    let lip = {
        let sagn = sagn.clone();
        move |p: V3| 0.16 * sagn.at(p)
    };
    let mut ops: Vec<Op> = Vec::new();
    // upper lobe, on the top step and spilling over its edge
    add_(&mut ops, Ellipsoid(pp(-9.0, 14.0, 6.2), v(9.2, 6.8, 3.6), M3::ID), 0.0, &skin, 0.55);
    add_(&mut ops, Ellipsoid(pp(-10.0, 14.6, 9.2), v(5.8, 5.0, 4.4), M3::ID), 2.6, &skin, 0.55);
    add_(&mut ops, Ellipsoid(pp(-10.0, 8.6, 4.8), v(7.6, 4.4, 2.6), M3::ID), 2.2, &skin, 0.55);
    // lower lobe, over the two lower steps and the landing
    add_(&mut ops, Ellipsoid(pp(6.5, -4.0, 3.0), v(10.4, 8.6, 3.7), M3::ID), 1.2, &skin, 0.55);
    add_(&mut ops, Ellipsoid(pp(7.5, -2.6, 6.2), v(6.6, 5.8, 4.4), M3::ID), 2.6, &skin, 0.55);
    add_(&mut ops, Ellipsoid(pp(5.0, -11.2, 1.1), v(9.0, 5.0, 2.0), M3::ID), 2.2, &skin, 0.55);
    // the waist between them
    add_(
        &mut ops,
        limb(&[pp(-6.0, 9.0, 6.0), pp(-2.0, 5.4, 5.6), pp(1.6, 2.2, 5.0), pp(5.0, -1.0, 4.6)], &[3.4, 1.9, 1.75, 3.2], 8),
        1.6,
        &lip,
        0.2,
    );
    // fingers creeping over the steps, each with a swollen end
    for (pts, r) in [
        (vec![v(-14.0, 9.0, 4.4), v(-16.0, 5.0, 4.5), v(-16.4, 2.4, 3.6), v(-16.4, 0.4, 2.8)], 1.9),
        (vec![v(-9.0, 8.0, 4.4), v(-9.6, 4.4, 4.5), v(-9.8, 2.0, 3.2), v(-9.6, -0.6, 2.7)], 2.0),
        (vec![v(-1.0, -9.0, 1.6), v(-5.6, -11.6, 1.3), v(-9.6, -12.4, 1.0), v(-12.4, -11.2, 1.1)], 2.1),
        (vec![v(2.0, -13.0, 1.2), v(-0.6, -16.4, 1.0), v(-3.4, -18.6, 1.0)], 1.9),
        (vec![v(8.0, -13.0, 1.2), v(9.4, -16.6, 1.0), v(8.8, -19.0, 1.0)], 2.0),
        (vec![v(14.0, -5.0, 2.4), v(17.4, -7.4, 1.8), v(18.6, -10.0, 1.1)], 2.0),
        (vec![v(-3.0, 15.0, 6.0), v(1.4, 16.4, 6.2), v(5.0, 15.4, 6.1)], 2.1),
    ] {
        let q = pts.iter().copied().map(|p| pp(p[0], p[1], p[2])).collect::<Vec<_>>();
        add_(
            &mut ops,
            limb(&q, &if q.len() == 4 { vec![r * 1.25, r, r * 0.8, r * 0.85] } else { vec![r * 1.25, r * 0.95, r * 0.85] }, 6),
            1.4,
            &lip,
            0.2,
        );
        add_(&mut ops, Ellipsoid(q[q.len() - 1], v(r * 1.15, r * 1.15, r * 0.95), M3::ID), 0.9, &lip, 0.2);
    }
    // a rearing pseudopod on each lobe
    let pods = [
        (
            vec![v(8.0, -2.6, 8.6), v(9.6, -2.2, 13.0), v(8.6, -4.4, 17.0), v(5.2, -8.4, 18.4), v(2.2, -11.2, 16.6)],
            vec![4.0, 2.7, 2.1, 1.75, 1.7],
            2.35,
        ),
        (
            vec![v(-10.6, 15.0, 12.0), v(-12.6, 15.0, 16.0), v(-15.6, 12.6, 18.2), v(-18.0, 9.0, 17.0)],
            vec![3.4, 2.2, 1.7, 1.6],
            2.1,
        ),
    ];
    for (pts, rs, rt) in &pods {
        let q = pts.iter().map(|p| pp(p[0], p[1], p[2])).collect::<Vec<_>>();
        add_(&mut ops, limb(&q, &rs, 8), 1.8, &lip, 0.2);
        add_(
            &mut ops,
            Ellipsoid(q[q.len() - 1] + (q[q.len() - 1] - q[q.len() - 2]).unit() * 0.5, V3::splat(*rt), M3::ID),
            1.0,
            &lip,
            0.2,
        );
        let d = (q[q.len() - 1] - q[q.len() - 2]).unit();
        for (off, ln, r) in [(v(0.8, 0.2, -1.2), 3.4, 0.75), (v(-0.9, 0.3, -1.2), 2.2, 0.7), (v(0.1, -0.7, -1.4), 1.5, 0.65)] {
            let a = q[q.len() - 1] + d * 0.4 + off;
            ops.push(add(
                limb(&[a, a - v(0.0, 0.0, ln * 0.55), a - v(0.0, 0.0, ln)], &[r * 1.3, rf(pick(0.42, 0.55)), r], 6),
                0.6,
            ));
        }
        let (a, b) = (q[q.len() - 3], q[1]); // slime slung under the bend
        ops.push(add(
            limb(
                &[a - UP, (a + b) / 2.0 + v(0.0, -0.6, -4.2), pp(b[0], b[1] - 2.6, 0.0) + v(0.0, 0.0, b[2] - hh - 5.0)],
                &[1.0, pick(0.5, 0.6), 1.3],
                6,
            ),
            0.8,
        ));
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 21.5), h);
    f.apply_ops(&ops);
    // strings slung across the gap
    for (a, b, sag, r) in [
        (v(-6.0, 13.0, 9.6), v(4.4, 0.6, 8.8), 2.0, 0.55),
        (v(-3.6, 14.4, 7.6), v(9.0, 2.0, 7.6), 1.2, 0.6),
        (v(-10.6, 8.0, 7.2), v(0.0, -3.2, 5.4), 0.7, 0.5),
    ] {
        let (a, b) = (pp(a[0], a[1], a[2]), pp(b[0], b[1], b[2]));
        let m = (a + b) / 2.0 - v(0.0, 0.0, sag);
        f.add(
            limb(
                &[a, (a + m) / 2.0 - v(0.0, 0.0, sag * 0.25), m, (b + m) / 2.0 - v(0.0, 0.0, sag * 0.25), b],
                &[1.6, 0.75, rf(pick(r * 0.85, 0.58)), 0.75, 1.6],
                6,
            ),
            0.9,
        );
    }
    // drips running down the risers
    let mut rng = Rng::new(SEED);
    for (ye, xs) in [(12.0, [-16.6, -13.2, -6.0, -3.4]), (3.0, [-13.2, -6.6, -2.4, 13.6]), (-6.0, [-3.6, 0.2, 14.0, 16.6])] {
        for x in xs {
            let z = floor(ye + 0.1);
            let a = pp(x + rng.uniform(-0.4, 0.4), ye + 0.5, z + 0.5);
            let ln = rng.uniform(1.0, 1.6);
            f.add(
                limb(&[a + v(0.0, 1.6, 0.1), a, a + v(0.0, -0.75, -0.5), a + v(0.0, -0.8, -ln)], &[1.1, 0.95, 0.75, 0.85], 6),
                0.5,
            );
        }
    }
    // blisters and burst craters
    let (c1, c2) = (pp(-10.0, 14.0, 7.0), pp(7.0, -3.4, 4.6));
    for (c, az, el, r, burst) in [
        (c2, -30f64, 28f64, 1.3, 0),
        (c2, 14.0, 40.0, 1.0, 0),
        (c2, 52.0, 30.0, 1.35, 1),
        (c2, 95.0, 35.0, 1.2, 0),
        (c2, 140.0, 30.0, 0.9, 0),
        (c2, 172.0, 45.0, 1.3, 1),
        (c2, -75.0, 24.0, 0.95, 0),
        (c2, 38.0, 12.0, 0.9, 0),
        (c1, -20.0, 30.0, 1.2, 0),
        (c1, 35.0, 42.0, 0.95, 0),
        (c1, 110.0, 25.0, 1.3, 1),
        (c1, 165.0, 32.0, 1.2, 0),
        (c1, -140.0, 35.0, 0.9, 0),
        (c1, -95.0, 15.0, 1.15, 0),
    ] {
        let (a, e) = (az.to_radians(), el.to_radians());
        let d = v(a.sin() * e.cos(), -a.cos() * e.cos(), e.sin());
        let Some(tp) = f.surface_point(c, d, 13.0) else { continue };
        if burst != 0 {
            f.add(Ring(tp - d * 0.1, d.unit(), r, pick(0.5, 0.65)), 0.4);
            f.sub(Ellipsoid(tp + d * 0.2, v(r * 0.75, r * 0.75, r * 0.85), M3::ID), 0.2);
        } else {
            f.add(Sphere(tp - d * r * 0.25, r), 0.4);
        }
    }
    // the victim: skull, ribs, a reaching arm
    let s = pick(1.0, 1.1);
    let sk = pp(-1.4, -9.4, 5.0);
    f.apply_ops(&skull_ops(cfg, sk, rot(-14.0, 10.0, -16.0), s, 14.0, !cfg.fdm).0);
    f.add(Displace(Ellipsoid(sk + v(1.2, 2.5, -0.9), v(3.4, 2.4, 2.7), M3::ID), lip.clone(), 0.2), 0.8);
    let spine = vec![pp(2.0, -10.2, 4.6), pp(4.6, -11.6, 4.3), pp(7.4, -12.2, 3.5)];
    f.add(limb(&spine, &[0.8, 0.8, 0.8], 6), 0.2);
    let rr = rf(pick(0.42, 0.55));
    for i in (0..5).map(f64::from) {
        let c = spine[0] + (spine[2] - spine[0]) * (0.1 + 0.2 * i) + v(0.0, -0.2 - 0.9 * (PI * (0.1 + 0.2 * i)).sin(), 0.3);
        for sy in [-1.0, 1.0] {
            let l = 2.5 - 0.25 * (i - 1.5).abs();
            f.add(
                limb(
                    &[c, c + v(0.2, sy * l * 0.6, 0.95), c + v(0.45, sy * l * 1.15, 0.1), c + v(0.7, sy * l * 1.25, -1.6)],
                    &[rr * 1.05, rr, rr, rr],
                    6,
                ),
                0.08,
            );
        }
    }
    let sh = pp(-2.4, -12.6, 2.8);
    let (el, wr) = (sh + v(-3.2, -2.4, 2.8), sh + v(-6.0, -3.4, 0.6));
    f.apply_ops(&bone(cfg, sh, el, pick(0.62, 0.7), 1.0));
    f.apply_ops(&bone(cfg, el, wr, pick(0.52, 0.62), 0.85));
    f.add(Ellipsoid(wr + v(-0.5, -0.2, -0.2), v(0.95, 0.85, 0.6), M3::ID), 0.15);
    for ang in [150f64, 178.0, 206.0, 236.0] {
        let d = v(ang.to_radians().cos(), ang.to_radians().sin(), 0.0);
        let a0 = wr + v(-0.4, -0.1, -0.2) + d * 0.5;
        f.add(
            limb(
                &[a0, a0 + d * 1.1 + v(0.0, 0.0, 0.45), a0 + d * 2.0 + v(0.0, 0.0, -0.5)],
                &[pick(0.42, 0.55), pick(0.36, 0.52), pick(0.32, 0.5)],
                6,
            ),
            0.08,
        );
    }
    // a round shield half swallowed by the upper lobe
    let n = v(0.42, -0.72, 0.55).unit();
    let sc = pp(-5.0, 8.4, 8.6);
    let u = UP.cross(n).unit();
    let mm = M3([u, n.cross(u), n]);
    let tk = pick(0.42, 0.58);
    let shield = move |p: V3| {
        let d = vec![p[0] - sc[0], p[1] - sc[1], p[2] - sc[2]];
        let [a, b, w] = mm.inv(v(d[0], d[1], d[2])).0;
        let r = (a * a + b * b).sqrt();
        let plank = (a / 1.45 - (a / 1.45).round_ties_even()).abs() * 1.45;
        let dish = w - 0.5 * (1.0 - (r / 4.4).powi(2));
        let face = dish.abs() - tk + pick(0.14, 0.0) * (1.0 - plank / 0.16).clamp(0.0, 1.0) * f64::from(w > 0.0);
        smax(r - 4.4, face, 0.15) * 0.9
    };
    f.add(Func(shield, sc - V3::splat(5.0), sc + V3::splat(5.0)), 0.3);
    f.add(Ring(sc, n.unit(), 4.25, pick(0.5, 0.62)), 0.1);
    f.add(Ellipsoid(sc + n * 0.7, v(1.35, 1.35, 0.95), mm), 0.12);
    for i in (0..8).map(f64::from) {
        let a = 2.0 * PI * i / 8.0;
        f.add(Sphere(sc + mm * v(4.2 * a.cos(), 4.2 * a.sin(), 0.45), pick(0.4, 0.5)), 0.05);
    }
    f.add(Displace(Ellipsoid(sc + v(-3.4, 2.4, -1.6), v(3.0, 3.0, 2.8), M3::ID), lip.clone(), 0.2), 0.8);
    // a sword standing in the waist
    let (sb, sd) = (pp(1.0, 3.4, 5.6), v(0.22, 0.12, 1.0).unit());
    f.add(
        Cuboid(
            sb + sd * 3.6,
            v(1.0, pick(0.36, 0.55), 4.0),
            0.12,
            M3([v(0.0, 1.0, 0.0).cross(sd).unit(), sd.cross(v(0.0, 1.0, 0.0).cross(sd).unit()), sd]),
        ),
        0.35,
    );
    let (g0, gx) = (sb + sd * 7.6, v(0.0, 1.0, 0.0).cross(sd).unit());
    f.add(limb(&[g0 - gx * 2.4 - sd * 0.3, g0, g0 + gx * 2.4 - sd * 0.3], &[0.62, 0.62, 0.62], 6), 0.08);
    f.add(Cone(g0, g0 + sd * 3.0, 0.55, 0.5), 0.05);
    for j in (0..4).map(f64::from) {
        f.add(Ring(g0 + sd * (0.8 + 0.6 * j), sd.unit(), 0.45, rf(0.22)), 0.04);
    }
    f.add(Sphere(g0 + sd * 3.5, 0.85), 0.06);
    f.map(|p, d| d.max(hh - 0.6 - p[2]));
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.4)));
    // stairs and the lantern
    let mut st = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 6.6), h);
    st.add(stairs(hh, r_top, SEED), 0.0);
    let lc = pp(16.6, -13.6, 1.35);
    let ax = v(0.8, 0.6, 0.0).unit();
    st.add(Cone(lc - ax * 1.3, lc + ax * 1.3, 0.85, 0.85), 0.0);
    for t in [-1.7, 1.7] {
        st.add(Ring(lc + ax * t, ax.unit(), 0.85, pick(0.42, 0.55)), 0.1);
        st.add(Ellipsoid(lc + ax * t, v(0.95, 0.95, 0.95), M3::ID), 0.1);
    }
    for i in (0..6).map(f64::from) {
        let a = 2.0 * PI * i / 6.0;
        let o = UP.cross(ax).unit() * a.cos() * 1.15 + v(0.0, 0.0, 1.15 * a.sin());
        st.add(Cone(lc - ax * 1.7 + o, lc + ax * 1.7 + o, rf(pick(0.32, 0.5)), rf(pick(0.32, 0.5))), 0.05);
    }
    st.add(Ring(lc + ax * 2.9, UP.cross(ax).unit(), 0.85, rf(pick(0.34, 0.5))), 0.06);
    st.map(|p, d| d.max(hh - 0.6 - p[2]));
    st.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.4)));
    let base = textured_base(dd, Style::Flagstone, SEED, cfg)?;
    let m = base.union(&f.to_solid()?.union(&st.to_solid()?));
    Ok(Built { info: vec![("head_top", 10.6)], ..largest(m).into() })
}
