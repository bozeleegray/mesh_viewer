//! Green Ooze (#72): viscous blob with pseudopods and drips, bubbles and craters,
//! a partially dissolved skull, ribs and femur, a sword sunk in it, and a puddle on a flagstone base.
//!
//! Realism pass: the mound slumps under its own weight, its lower flanks bulging out in sag lobes over a wide
//! meniscus skirt on the puddle; each pseudopod is one seamless tube that necks before its tip, where the slime
//! gathers into a heavy drooping drop; a strand hangs from the raised pseudopod into a drop; drips are rivulets
//! that follow the surface down the flanks and end in a drop; bubbles are low blisters still under a skin of
//! slime, and burst craters have a rolled rim.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::bones::{bezier_tube, bone, plain_skull, sword};
use crate::kits::common::arange;
use crate::kits::human::grad;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Displace, Ellipsoid, Field, Op, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;
use std::sync::Arc;

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).max(0.0).min(1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Columns: two tangents and the normal n.
fn tangents(n: V3) -> M3 {
    let mut t = if n[2].abs() < 0.9 { n.cross(UP) } else { n.cross(v(1.0, 0.0, 0.0)) };
    t = t / t.len();
    M3([t, n.cross(t), n])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 3;
    let mut rng = Rng::new(SEED);
    let dd = DIAM;
    let (rr0, hh, _) = base_dims(dd);
    let h = cfg.vox(0.095);
    let ripple = Arc::new(Noise3::new(2.4, SEED));
    let wob = {
        let ripple = ripple.clone();
        move |p: V3| 0.22 * ripple.at(p)
    };
    let mut f = Field::new(v(-rr0, -rr0, hh - 0.6), v(rr0, rr0, hh + 18.5), h);
    let mut rec = Vec::<Op>::new(); // body parts are recorded, then applied with blend-sized windows (#99)

    // puddle with lobed edge
    rec.push(add(Ellipsoid(v(0.0, 0.0, hh + 0.05), v(9.6, 9.0, 1.0), M3::ID), 0.0));
    for i in (0..9).map(f64::from) {
        let a = 2.0 * PI * i / 9.0 + rng.uniform(-0.25, 0.25);
        let rr = rng.uniform(7.0, 9.0);
        rec.push(add(
            Ellipsoid(
                v(rr * a.cos(), rr * a.sin(), hh + 0.02),
                v(rng.uniform(1.8, 2.6), rng.uniform(1.6, 2.4), 0.8),
                rot(0.0, 0.0, a.to_degrees()),
            ),
            0.9,
        ));
    }
    // body masses: a mound slumping under its own weight, its lower flanks bulging out over a wide
    // meniscus skirt where it spreads on the floor (realism pass: no stacked-snowman profile)
    // spreading skirt
    rec.push(add(Displace(Ellipsoid(v(0.0, 0.5, hh + 1.7), v(8.7, 8.1, 2.3), M3::ID), wob.clone(), 0.25), 2.0));
    rec.push(add(Displace(Ellipsoid(v(0.2, 0.6, hh + 4.6), v(7.4, 6.8, 5.4), M3::ID), wob.clone(), 0.25), 1.6));
    rec.push(add(Displace(Ellipsoid(v(0.6, 0.4, hh + 9.6), v(5.3, 5.0, 4.8), M3::ID), wob.clone(), 0.25), 2.0));
    rec.push(add(Displace(Ellipsoid(v(-0.6, 1.0, hh + 13.3), v(3.1, 2.9, 3.5), rot(8.0, -10.0, 0.0)), wob.clone(), 0.25), 1.8));
    // sag lobes: heavy slime pooling and bulging over the foot of the mound
    for i in (0..7).map(f64::from) {
        let a = 2.0 * PI * i / 7.0 + rng.uniform(-0.3, 0.3);
        let rr = rng.uniform(5.6, 6.4);
        rec.push(add(
            Displace(
                Ellipsoid(v(rr * a.cos(), 0.5 + rr * a.sin(), hh + 2.6), v(2.4, 2.4, 2.9), rot(0.0, 0.0, a.to_degrees())),
                wob.clone(),
                0.25,
            ),
            1.4,
        ));
    }
    // pseudopods: one seamless tube each, thick at the root, necking before the tip, where the slime
    // gathers into a heavy drop and droops under gravity (realism pass: no cone chain with a round cap)
    for (ctrl, r0, rt) in [
        (
            vec![
                v(-4.2, -1.6, hh + 8.2),
                v(-6.6, -3.4, hh + 11.0),
                v(-8.0, -4.9, hh + 13.6),
                v(-8.7, -5.7, hh + 14.4),
                v(-9.1, -6.1, hh + 13.9),
            ],
            2.5,
            0.9,
        ),
        (vec![v(4.2, -0.8, hh + 3.6), v(7.0, -2.6, hh + 2.9), v(8.8, -3.8, hh + 1.9), v(10.0, -4.6, hh + 1.1)], 2.5, 1.0),
        (
            vec![
                v(1.8, 3.2, hh + 10.2),
                v(3.2, 5.4, hh + 12.8),
                v(3.9, 6.6, hh + 14.6),
                v(4.3, 7.3, hh + 14.9),
                v(4.6, 7.6, hh + 14.3),
            ],
            2.0,
            0.8,
        ),
    ] {
        let qq = spline(&ctrl, 8);
        let m = qq.len() - 1;
        let mut rs = Vec::new();
        for j in (0..(m + 1)).map(|i| i as f64) {
            let u = j / m as f64;
            let mut r = r0 + (0.62 * rt - r0) * (u / 0.82).min(1.0).powf(0.8); // taper to a neck
            r += (rt - 0.62 * rt) * ss(0.8, 0.97, u); // gathering drop at the tip
            rs.push(cfg.r_feature(0.3).max(r));
        }
        let tube = Tube::new(&qq, &rs, true);
        rec.push(add(Displace(tube, wob.clone(), 0.25), 1.5));
        // drop sagging at the end
        rec.push(add(Ellipsoid(qq[qq.len() - 1] - v(0.0, 0.0, 0.25 * rt), v(rt, rt, 1.2 * rt), M3::ID), 0.35));
    }
    // a strand of slime hanging from the raised front-left pseudopod, drawn out into a drop
    let hang = spline(&[v(-8.4, -5.3, hh + 13.1), v(-8.55, -5.45, hh + 11.9), v(-8.6, -5.5, hh + 10.8)], 6);
    rec.push(add(Tube::new(&hang, &linspace(0.6, cfg.r_feature(0.36), hang.len()).collect::<Vec<_>>(), true), 0.45));
    rec.push(add(
        Ellipsoid(v(-8.6, -5.5, hh + 10.45), v(cfg.r_feature(0.56), cfg.r_feature(0.56), cfg.r_feature(0.72)), M3::ID),
        0.3,
    ));
    let ctr = v(0.2, 0.6, hh + 7.5);
    f.apply_ops(&rec);
    // drips: rivulets running down the flanks, following the surface, thickening into a drop at the end
    // (realism pass: replaces straight cones stuck out from the body)
    let mut rec = Vec::<Op>::new();
    let rv = cfg.pick(0.32, 0.5);
    for _ in 0..9 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let z0 = hh + rng.uniform(7.0, 11.5);
        let l = rng.uniform(2.6, 4.4);
        let (mut pts, mut nrms) = (Vec::new(), Vec::new());
        for z in arange(z0, z0 - l, -0.35) {
            let aa = a + 0.025 * (1.3 * z).sin();
            let Some(p) = f.surface_point(v(ctr[0], ctr[1], z), v(aa.cos(), aa.sin(), 0.0), 12.0) else { break };
            if p[2] < hh + 3.0 {
                break;
            }
            pts.push(p);
            nrms.push(grad(&f, p));
        }
        if pts.len() < 5 {
            continue;
        }
        let m = pts.len();
        // thin film at the top, swelling down
        let rs = (0..m).map(|i| i as f64).map(|j| rv + 0.22 * (j / (m as f64 - 1.0)).powf(1.5)).collect::<Vec<_>>();
        // half sunk: a run, not a worm
        let qq =
            pts.iter().zip(nrms.iter().copied()).zip(rs.iter().copied()).map(|((q, n), r)| *q - n * r * 0.5).collect::<Vec<_>>();
        rec.push(add(Tube::new(&qq, &rs, true), 0.4));
        let n_end = nrms[nrms.len() - 1];
        let re = rs[rs.len() - 1] + 0.15;
        rec.push(add(Ellipsoid(qq[qq.len() - 1] + n_end * 0.05 - v(0.0, 0.0, 0.3), v(re, re, re + 0.25), M3::ID), 0.3));
    }
    f.apply_ops(&rec);
    // blisters (bubbles risen to the surface, still under a skin of slime) and burst craters with a
    // rolled rim (realism pass: replaces beads stuck on the surface and plain spherical dents)
    let (mut rec, mut cut) = (Vec::<Op>::new(), Vec::<Op>::new());
    for i in 0..32 {
        let (a, el) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(-0.25, 1.3));
        let d = v(a.cos() * el.cos(), a.sin() * el.cos(), el.sin());
        let Some(p) = f.surface_point(ctr, d, 40.0) else { continue };
        if p[2] < hh + 2.0 {
            continue;
        }
        let n = grad(&f, p);
        let mm = tangents(n);
        if i % 3 == 2 {
            let r = rng.uniform(0.55, 0.95);
            cut.push(sub(Sphere(p + n * r * 0.35, r), 0.2));
            if !cfg.fdm {
                // low, uneven lip of slime pushed up round the burst (sunk, so it reads as a lip, not a ring)
                let ring = linspace(0.0, 2.0 * PI, 19)
                    .map(|q| p - n * 0.14 + (mm.0[0] * q.cos() + mm.0[1] * q.sin()) * (r * 0.95))
                    .collect::<Vec<_>>();
                let rr = linspace(0.0, 2.0 * PI, 19).map(|q| 0.26 + 0.07 * (3.0 * q + i as f64).sin()).collect::<Vec<_>>();
                rec.push(add(Tube::new(&ring, &rr, false), 0.25));
            }
        } else {
            let r = rng.uniform(0.35, 0.9);
            rec.push(add(
                Ellipsoid(p - n * r * 0.3, v(r, r * rng.uniform(0.85, 1.1), (r * 0.6).max(cfg.r_feature(0.3))), mm),
                0.18,
            ));
        }
    }
    f.apply_ops(&cut);
    f.apply_ops(&rec);
    let slime = f.to_solid()?;
    let head_top = slime.bounding_box().ok_or("empty slime")?.max()[2] - hh;
    // skeleton remains (crisp bone, hard union with the slime)
    let hb = cfg.vox(0.06);
    let mut bones = Vec::new();
    bones.push(Field::from_ops(&plain_skull(cfg, v(3.1, -5.4, hh + 6.3), rot(-14.0, 8.0, 28.0), 1.05, Some(7)), hb, 0.5));
    let mut ribs = Vec::new();
    // three ribs curling out of the left flank, roots inside the slime
    for i in (0..3).map(f64::from) {
        let y = 0.6 + 1.25 * i;
        ribs.extend(bezier_tube(
            v(-3.0, y, hh + 6.6 - 0.3 * i),
            v(-8.4, y + 0.4, hh + 9.4 - 0.3 * i),
            v(-8.6, y + 0.7, hh + 6.4 - 0.4 * i),
            cfg.r_feature(0.45),
            cfg.r_feature(0.32),
            12,
            0.05,
        ));
    }
    // spine stub
    ribs.extend(bezier_tube(v(-3.0, 0.0, hh + 6.0), v(-3.4, 1.6, hh + 6.3), v(-3.6, 3.6, hh + 5.6), 0.75, 0.7, 12, 0.05));
    bones.push(Field::from_ops(&ribs, hb, 0.5));
    bones.push(Field::from_ops(&bone(cfg, v(5.2, 2.8, hh + 2.0), v(10.0, 4.4, hh + 1.2), 0.45, 0.85), hb, 0.5));
    bones.push(Field::from_ops(&sword(cfg, v(-0.8, 2.2, hh + 8.0), v(-0.25, 0.3, 0.92), 10.5, 20.0), hb, 0.5));
    let mut all = vec![textured_base(dd, Style::Flagstone, SEED, cfg)?, slime];
    for b in bones {
        all.push(b.to_solid()?);
    }
    Ok(Built { info: vec![("head_top", head_top)], ..Manifold::batch_union(&all).into() })
}
