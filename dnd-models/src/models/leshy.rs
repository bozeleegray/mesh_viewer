//! Leshy, Large, 50 mm base: the lord of the forest from Slavic folklore, a towering, gaunt shape of bark
//! and moss striding through his wood, leaning on a gnarled branch staff, a long beard of hanging moss on a
//! wooden face with deep, glowing knothole eyes, and branching antlers sprouting leaves from his brow, a
//! little owl perched on one shoulder.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::common::{crust, largest, leaf};
use crate::kits::pose::{arm, fist, leg, torso, Pose, Sides};
use crate::kits::talons::hand;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Displace, Ellipsoid, Field, Op, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::TAU;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 5151;
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(0.12);
    let zs = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let s = 1.5;
    let pose = Pose {
        scale: s,
        pelvis: v(0.0, 1.6, zs(22.0)),
        pelvis_rot: v(6.0, 0.0, 6.0),
        chest_rot: v(16.0, 0.0, 8.0),
        head_rot: v(-10.0, 0.0, -12.0),
        span_mul: 0.95,
        head_scale: 0.95,
        arm_mul: 1.25,
        leg_mul: 1.05,
        ankle: Sides(v(-4.0, 6.0, zs(2.6)), v(4.0, -4.6, zs(2.6))),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        knee_pole: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        hand: Sides(v(-9.0, -6.0, zs(24.0)), v(10.0, -1.0, zs(18.0))),
        elbow_pole: Sides(v(-1.0, 0.4, -0.6), v(1.0, 0.4, -0.4)),
        ..Pose::default()
    };
    let js = Pose::solve(&pose);
    let rc = js.rc;
    let mut ops = torso(&js, -0.6, 0.95);
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, 0.82, true));
        ops.extend(leg(&js, sx, 0.85));
        let (an, tf) = (js.ankle[sx], js.toe[sx]);
        // spreading root feet
        for a in [-60.0, -25.0, 5.0, 35.0, 160.0] {
            let d = rot(0.0, 0.0, a) * tf;
            let p1 = v(an[0], an[1], h + 0.6) + d * 3.0;
            ops.push(add(Cone(an, p1, 1.0, 0.65), 0.3));
            ops.push(add(Cone(p1, p1 + d * 2.0 + v(0.0, 0.0, -0.4), 0.65, 0.42), 0.15));
        }
    }
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(54.0)), h1);
    let bark = crust(SEED, 0.22, 0.1, 0.9);
    for o in &mut ops {
        let body = std::mem::replace(&mut o.prim, Box::new(Sphere(UP, 1.0)));
        o.prim = Box::new(Displace(body, bark.clone(), 0.3));
    }
    f.apply_ops(&ops);
    let (upc, fwd_c) = (rc * UP, rc * v(0.0, -1.0, 0.0));
    // hanging moss strands on the shoulders and forearms
    for _ in 0..26 {
        let sx = rng.choice(&[-1.0, 1.0]);
        let q = if rng.unit() < 0.5 {
            let q = js.sh[sx] + rng.normal3(0.0, 1.0) * 0.8;
            q
        } else {
            let (el, wr) = (js.elbow[sx], js.wrist[sx]);
            let q = el + (wr - el) * rng.uniform(0.1, 0.8);
            q
        };
        let tp = f.surface_point(q + v(0.0, 0.0, 3.0), v(0.0, 0.0, -1.0), 6.0);
        let Some(tp) = tp else {
            continue;
        };
        let ln = rng.uniform(2.0, 4.0);
        f.add(
            Tube::new(
                &[tp, tp + v(rng.uniform(-0.4, 0.4), rng.uniform(-0.4, 0.4), -ln * 0.5), tp + v(0.0, 0.0, -ln)],
                &[0.55, 0.45, rf(0.3)],
                false,
            ),
            0.2,
        );
    }
    // twig hands
    for sx in [-1.0, 1.0] {
        if sx == -1.0 {
            continue;
        }
        let mut ho = Vec::<Op>::new();
        ho.extend(hand(cfg, js.wrist[sx], (js.hand[sx] - js.elbow[sx]).unit(), v(0.0, -0.3, -1.0), 2.1, 22.0, 26.0, 1.0));
        f.apply_each(&ho);
    }
    // staff (right hand): a crooked branch planted on the ground, knotted head
    let hr = js.hand[-1.0];
    let (body, det) = fist(cfg, hr, v(0.1, 0.1, 1.0), v(-1.0, 0.0, 0.0), s);
    f.apply_each(&body);
    f.apply_each(&det);
    let st = [v(hr[0] - 1.0, hr[1] - 0.6, h + 0.4), v(hr[0] + 0.8, hr[1] - 0.2, h + 12.0), hr, hr + v(0.4, 0.2, 6.0)];
    f.add(Displace(Tube::new(&st, &[0.95, 0.9, 0.85, 0.8], false), bark.clone(), 0.2), 0.1);
    // knotted head
    f.add(Displace(Sphere(st[st.len() - 1] + v(0.0, 0.0, 0.6), 1.5), bark.clone(), 0.2), 0.3);
    for j in 0..3 {
        let a = TAU * j as f64 / 3.0;
        let d = v(a.cos(), a.sin(), 1.0);
        // twigs
        f.add(Cone(st[st.len() - 1] + v(0.0, 0.0, 0.8), st[st.len() - 1] + d * 2.2, 0.5, rf(0.3)), 0.1);
    }
    // wooden face, moss beard, antlers with leaves
    let (c, rh, hs) = (js.head, js.rh, js.hs);
    let ps = |q: V3| c + rh * (q * hs);
    // mask
    f.add(Displace(Ellipsoid(ps(v(0.0, -0.6, -0.2)), v(1.9, 1.4, 2.4) * hs, rh), bark.clone(), 0.2), 0.3);
    // branch-stub nose
    f.add(Cone(ps(v(0.0, -1.9, 0.6)), ps(v(0.0, -2.7, 0.2)), 0.5 * hs, 0.42 * hs), 0.1);
    for sx in [-1.0, 1.0] {
        // heavy brow
        f.add(Cone(ps(v(sx * 0.2, -1.8, 1.25)), ps(v(sx * 1.5, -1.3, 1.1)), 0.45, 0.4), 0.15);
        // knothole eyes
        f.sub(Sphere(ps(v(sx * 0.75, -1.85, 0.65)), 0.48 * hs), 0.08);
        // glowing points
        f.add(Sphere(ps(v(sx * 0.75, -1.6, 0.65)), 0.2 * hs), 0.02);
    }
    // moss beard
    for j in 0..11 {
        let x = -1.2 + 0.24 * j as f64;
        let root = ps(v(x, -1.6 + 0.2 * x.abs(), -1.0));
        let ln = 6.0 - x.abs() * 2.5 + rng.uniform(-0.6, 0.6);
        f.add(
            Tube::new(&[root, root + v(x * 0.2, -0.4, -ln * 0.5), root + v(x * 0.3, -0.2, -ln)], &[0.6, 0.5, rf(0.3)], false),
            0.2,
        );
    }
    let mut lops = Vec::new();
    for sx in [-1.0, 1.0] {
        let beam = [
            ps(v(sx * 1.0, 0.0, 1.6)),
            ps(v(sx * 2.4, 0.4, 3.4)),
            ps(v(sx * 3.8, 1.2, 4.8)),
            ps(v(sx * 4.6, 2.4, 6.6)),
            ps(v(sx * 4.4, 2.8, 8.4)),
        ];
        f.add(Tube::new(&beam, &[0.85, 0.75, 0.62, 0.5, rf(0.34)], false), 0.15);
        for (i, ln) in [(1, 2.8), (2, 3.2), (3, 2.2)] {
            let p = beam[i];
            let d = (beam[i + 1] - beam[i - 1]).unit();
            let tine = (UP - d * 0.3 + v(sx * 0.2, -0.2, 0.0)).unit();
            let tip = p + tine * ln;
            f.add(Tube::new(&[p, p + tine * ln * 0.55 + d * 0.2, tip], &[0.55, 0.45, rf(0.3)], false), 0.08);
            // leaf clusters on the tines
            for _ in 0..3 {
                let ns = (rng.normal3(0.0, 1.0) + v(0.0, 0.0, 0.5)).unit();
                lops.extend(leaf(cfg, tip - tine * rng.uniform(0.0, 0.8), ns, rng.normal3(0.0, 1.0).unit(), 1.1));
            }
        }
    }
    f.apply_each(&lops);
    // a little owl on the left shoulder
    let oc = js.sh[1.0] + upc * 2.0 + fwd_c * 0.3;
    f.add(Ellipsoid(oc, v(1.2, 1.1, 1.5), M3::ID), 0.3);
    let hc = oc + v(0.0, 0.0, 1.6);
    f.add(Sphere(hc, 1.0), 0.4);
    for sx in [-1.0, 1.0] {
        // ear tufts
        f.add(Cone(hc + v(sx * 0.55, 0.0, 0.6), hc + v(sx * 0.8, 0.1, 1.4), 0.35, rf(0.24)), 0.06);
        // facial discs
        f.sub(Sphere(hc + v(sx * 0.42, -0.85, 0.1), 0.32), 0.05);
        // eyes
        f.add(Sphere(hc + v(sx * 0.42, -0.7, 0.1), 0.2), 0.02);
    }
    // beak
    f.add(Cone(hc + v(0.0, -0.85, -0.1), hc + v(0.0, -1.2, -0.4), 0.22, rf(0.18)), 0.03);
    f.floor(h - 0.6);
    f.within(r_top - 0.3);
    let head_top = ps(v(0.0, 0.0, 2.2))[2] - h;
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // forest floor: mossy log, ferns, mushroom ring, leaf litter
    let mut gops = Vec::new();
    let lc = v(12.0, 12.0, h + 1.8);
    let ld = v(1.0, -0.6, 0.0).unit();
    // log
    gops.push(add(Displace(Cone(lc - ld * 7.0, lc + ld * 5.0, 2.0, 1.8), bark.clone(), 0.25), 0.2));
    // ferns
    for _ in 0..5 {
        let b = v(-15.0 + rng.uniform(-3.0, 3.0), -8.0 + rng.uniform(-6.0, 6.0), h);
        for ks in 0..5 {
            let a = TAU * ks as f64 / 5.0 + rng.uniform(-0.3, 0.3);
            let d = v(a.cos(), a.sin(), 0.9);
            gops.push(add(Tube::new(&[b, b + d * 1.6, b + d * 3.0 + v(0.0, 0.0, -1.0)], &[cfg.pick(0.4, 0.5), cfg.pick(0.35, 0.5), rf(0.3)], false), 0.05));
        }
    }
    // mushroom ring
    for j in 0..7 {
        let a = TAU * j as f64 / 7.0;
        let b = v(-12.0 + a.cos() * 4.0, 12.0 + a.sin() * 4.0, h);
        let hh = rng.uniform(1.0, 1.8);
        gops.push(add(Cone(b, b + v(0.0, 0.0, hh), 0.45, 0.4), 0.05));
        gops.push(add(Ellipsoid(b + v(0.0, 0.0, hh + 0.2), v(1.0, 1.0, 0.5), M3::ID), 0.08));
    }
    // leaf litter
    for _ in 0..14 {
        let b = v(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), h + 0.2);
        if b[0].hypot(b[1]) > 21.0 {
            continue;
        }
        gops.extend(leaf(cfg, b, UP, rng.normal3(0.0, 1.0).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit(), 1.3));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.11), 0.8);
    ground.floor(h - 0.6);
    ground.within(r_top - 0.4);
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    figure(Manifold::batch_union(&[base, ground.to_solid()?, m_fig]), &[("head_top", head_top)])
}
