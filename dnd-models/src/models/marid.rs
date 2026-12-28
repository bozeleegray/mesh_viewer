//! Marid, Large, 50 mm base: a proud genie of the elemental plane of water, standing in a twisting waterspout
//! in front of a great breaking wave, the right fist planting a trident and the left palm holding up a globe of water.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::elemental::{CurlSheet, Vortex, catmull, tube_ops};
use crate::kits::membrane::polyline;
use crate::kits::monster::imp::Panel;
use crate::kits::monster::num::arclen;
use crate::kits::pose;
use crate::kits::pose::{Pose, Sides};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Ring, Sphere, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1142;
    let diam = 50.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-r_b, -r_b, hh - 0.7), v(r_b, r_b, zz(64.0)), cfg.vox(0.15));
    let pose = Pose {
        scale: 1.75,
        pelvis: v(0.0, -1.0, zz(19.0)),
        pelvis_rot: v(0.0, 0.0, 6.0),
        chest_rot: v(-6.0, 0.0, 5.0),
        head_rot: v(0.0, 0.0, -12.0),
        span_mul: 1.1,
        head_scale: 1.08,
        ankle: Sides(v(-2.0, 0.0, zz(6.0)), v(2.0, 0.0, zz(6.0))),
        hand: Sides(v(-13.0, -6.0, zz(29.0)), v(13.5, -5.5, zz(34.0))),
        elbow_pole: Sides(v(-1.0, 0.5, -0.6), v(0.8, 0.4, -1.0)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, hs, rh, rc) = (jt.s, jt.hs, jt.rh, jt.rc);
    let pp = |q: V3| jt.pelvis + jt.rp * (q * s);
    let pc = |q: V3| jt.chest + rc * (q * s);
    // the sea: a disc with ripple rings
    let (sea_r, sea_z) = (r_top - 0.3, zz(0.9));
    let sea = move |p: V3| {
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let a = p[1].atan2(p[0]);
        let top = sea_z + 0.3 * (r * 1.3 + 1.2 * (3.0 * a).sin()).sin() * (1.2 - r / sea_r).clamp(0.0, 1.0);
        (p[2] - top).max(r - sea_r).max(hh - 0.6 - p[2])
    };
    f.add(Func(sea, v(-sea_r, -sea_r, hh - 0.6), v(sea_r, sea_r, zz(1.5))), 0.0);
    // waterspout from the sea up into the hips
    let top = pp(v(0.0, 0.0, -0.3));
    let (z0, z1) = (zz(0.4), top[2]);
    let radius = move |z: f64| {
        let t = ((z - z0) / (z1 - z0)).clamp(0.0, 1.0);
        2.6 * s * t.powf(1.5) + 2.7 * (1.0 - t) + 4.8 * (-t * 9.0).exp()
    };
    let axis = move |z: f64| {
        let t = ((z - z0) / (z1 - z0)).clamp(0.0, 1.0);
        (top[0] * t + 1.6 * (t * PI).sin(), top[1] * t)
    };
    let noise = Noise3::new(2.2, seed);
    let spout = Vortex {
        z: (z0, z1 + 0.5),
        radius,
        axis,
        lobes: 5.0,
        amp: |_, _| 0.17,
        twist: 0.3,
        noise: move |p| noise.at(p),
        namp: 0.18,
        rmax: 13.0,
        lip: 0.6,
    };
    f.add(spout, 1.0);
    for i in 0..12 {
        // spray thrown up round the foot
        let a = 2.0 * PI * i as f64 / 12.0 + rng.uniform(-0.15, 0.15);
        let b = v(6.2 * a.cos(), -1.0 + 6.2 * a.sin(), zz(0.7));
        let d = v((a + 0.7).cos(), (a + 0.7).sin(), 0.9).unit();
        let m = b + d * rng.uniform(1.8, 3.2);
        let t = m + (d + v(a.cos() * 0.8, a.sin() * 0.8, -0.5)).unit() * 1.3;
        f.add(Cone(b, m, 1.0, 0.6), 0.6);
        f.add(Cone(m, t, 0.6, cfg.r_feature(0.45)), 0.2);
    }
    // the great wave behind: up the back of the base and curling forward
    let prof = [
        v(0.0, 13.5, zz(0.0)),
        v(0.0, 16.5, zz(10.0)),
        v(0.0, 16.4, zz(23.0)),
        v(0.0, 14.4, zz(34.0)),
        v(0.0, 11.2, zz(40.0)),
        v(0.0, 7.8, zz(40.6)),
        v(0.0, 6.0, zz(37.6)),
        v(0.0, 7.2, zz(35.2)),
    ];
    let th = [3.6, 2.4, 1.8, 1.5, 1.25, 1.0, 0.8, 0.7];
    let sm = catmull(&prof, 6);
    let knots: Vec<f64> = linspace(0.0, 1.0, th.len()).collect();
    let line = sm.iter().zip(linspace(0.0, 1.0, sm.len())).map(|(q, t)| [q[1], q[2], interp(t, &knots, &th)]).collect();
    let halfw = |u: f64| 12.6 - 3.6 * u - 2.0 * u.powi(4) + 0.65 * (u * 24.0).sin(); // ragged, surging edges
    let sag = 0.04;
    f.add(CurlSheet::new(line, halfw, sag, 0.0, 1.0), 1.2);
    let wave = catmull(&prof[..7], 7);
    let at = arclen(&sm);
    let lower = sm.len() * 2 / 3;
    let part: Vec<f64> = at[..lower].iter().map(|l| l / at[at.len() - 1]).collect();
    let height: Vec<f64> = sm[..lower].iter().map(|q| q[2]).collect();
    // point on the wave at x, sample i of its profile, lifted along its front/back normal
    let on_wave = |x: f64, i: usize, lift: f64| {
        let tg = (wave[(i + 1).min(wave.len() - 1)] - wave[i.saturating_sub(1)]).unit();
        let nout = v(0.0, tg[2], -tg[1]);
        wave[i] + v(x, 0.0, -sag * x * x) + nout * lift
    };
    for (xo, i0, drift) in [(-8.0, 2, 1.2), (-5.0, 9, -0.8), (-2.0, 3, 1.0), (1.2, 8, -1.1), (4.4, 2, 0.9), (7.6, 7, -1.2)] {
        for face in [-1.0, 1.0] {
            // flow lines, grooved into both faces
            let mut gp = Vec::new();
            for i in (i0..wave.len() - 3).step_by(2) {
                if let Some(q) = f.surface_point(
                    on_wave(xo + drift * (5.0 * i as f64 / wave.len() as f64).sin(), i, 0.0),
                    on_wave(0.0, i, face) - on_wave(0.0, i, 0.0),
                    6.0,
                ) {
                    gp.push(q);
                }
            }
            if gp.len() >= 3 {
                f.apply_ops(
                    &tube_ops(&gp, 0.55, 0.45, 5, 0.25, 1.0).into_iter().map(|o| Op { cut: true, ..o }).collect::<Vec<_>>(),
                );
            }
        }
    }
    for sx in [-1.0, 1.0] {
        // foam hooks curling off both edges
        for i in (9..wave.len() - 8).step_by(6) {
            let u = interp(wave[i][2], &height, &part);
            let x = sx * (halfw(u) - 0.9);
            let a = on_wave(x, i, 0.0);
            let b = a + v(sx * 2.0, -0.4, 1.1);
            let c = b + v(sx * 0.8, -0.6, -1.1);
            let dd = c + v(-sx * 0.7, -0.3, -0.6);
            for (r0, r1, q0, q1) in [(1.1, 0.75, a, b), (0.75, 0.6, b, c), (0.6, cfg.r_feature(0.45), c, dd)] {
                f.add(Cone(q0, q1, r0, r1), 0.3);
            }
        }
    }
    for _ in 0..26 {
        // flecks of foam riding the upper curl
        let i = rng.integers(wave.len() as i64 / 2, wave.len() as i64 - 2) as usize;
        let x = rng.uniform(-6.5, 6.5);
        if let Some(q) = f.surface_point(on_wave(x, i, 0.0), on_wave(0.0, i, 1.0) - on_wave(0.0, i, 0.0), 6.0) {
            f.add(Sphere(q, rng.uniform(0.5, 0.95)), 0.3);
        }
    }
    let [_, ly, lz] = prof[prof.len() - 2].0;
    for (i, x) in linspace(-7.0, 7.0, 9).enumerate() {
        // foam claws along the lip
        let q = v(x, ly + 0.2, lz - sag * x * x);
        let ln = 2.2 + 0.9 * (i % 2) as f64;
        let m = q + v(x * 0.05, -0.8, -0.35).unit() * ln;
        f.add(Cone(q, m, 0.9, 0.65), 0.3);
        f.add(Cone(m, m + v(x * 0.05, -0.1, -1.0).unit() * ln * 0.7, 0.65, cfg.r_feature(0.45)), 0.12);
    }
    // body
    let mut ops = pose::torso(&jt, -0.15, 1.16);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.1, false));
        ops.push(add(Ellipsoid(pc(v(sx * 1.5, -1.5, 0.75)), v(1.45, 0.75, 1.0) * s, rc * rot(0.0, sx * 8.0, 0.0)), 0.4));
        for rr in 0..2 {
            ops.push(add(Ellipsoid(pc(v(sx * 0.62, -1.7, -1.2 - 0.9 * rr as f64)), v(0.55, 0.35, 0.4) * s, rc), 0.25));
        }
    }
    let (hb, hd) = pose::head(cfg, &jt, false, false, 1.08, false);
    let ph = |q: V3| jt.on_head(q);
    ops.extend(hb);
    f.apply_ops(&ops);
    f.apply_each(&hd);
    // scales over the hips: four overlapping rows, each a scallop standing proud
    for row in 0..4 {
        let z = 1.3 - 0.85 * row as f64;
        let n = 17;
        for j in 0..n {
            let a = 2.0 * PI * (j as f64 + 0.5 * (row % 2) as f64) / n as f64;
            let d = jt.rp * v(a.cos(), a.sin(), 0.0);
            if let Some(q) = f.surface_point(pp(v(0.0, 0.0, z)), d, 12.0) {
                let side = v(0.0, 0.0, 1.0).cross(d);
                f.add(Ellipsoid(q + d * 0.05, v(1.05, 0.5, 1.1), M3([side, d, v(0.0, 0.0, 1.0)])), 0.05);
            }
        }
    }
    f.add(Ring(pp(v(0.0, 0.0, 1.75)), (jt.rp * v(0.0, 0.0, 1.0)).unit(), 2.75 * s, cfg.r_feature(0.6)), 0.15);
    // trident in the right fist, butt planted in the sea
    let h_r = jt.hand[-1.0];
    let butt = v(-12.0, -8.5, zz(0.6));
    let ax = (h_r - butt).unit();
    let neck = h_r + ax * 19.0;
    let (fb, fd) = pose::fist(cfg, h_r, ax, (h_r - jt.elbow[-1.0]).unit(), 1.6);
    f.apply_ops(&fb);
    f.apply_each(&fd);
    f.add(Cone(butt - ax * 0.5, neck, 0.75, 0.75), 0.1);
    for dd in [6.0, 8.0, 17.0] {
        f.add(Ring(if dd < 10.0 { butt + ax * dd } else { h_r + ax * dd }, ax.unit(), 0.8, 0.32), 0.08);
    }
    let side = (v(1.0, 0.0, 0.0) - ax * ax[0]).unit();
    f.add(Cone(neck - side * 2.9, neck + side * 2.9, 0.8, 0.8), 0.4);
    for [g, ln] in [[-1.0, 6.0], [0.0, 8.0], [1.0, 6.0]] {
        let b = neck + side * g * 2.9;
        let e = b + ax * ln;
        f.add(Cone(b, e, 0.75, cfg.r_feature(0.4)), 0.2);
        for h in [-1.0, 1.0].into_iter().filter(|h| *h != g) {
            // barbs
            f.add(Cone(e - ax * 0.3, e - ax * 2.2 + side * h * 1.1, cfg.r_feature(0.45), cfg.r_feature(0.35)), 0.1);
        }
    }
    // left palm holding up a globe of water with two bands of current
    let h_l = jt.hand[1.0];
    f.apply_ops(&pose::open_hand(cfg, h_l, v(0.5, -0.8, 0.1).unit(), v(0.0, 0.0, 1.0), 1.6, 1.5));
    f.add(Cone(jt.wrist[1.0], h_l, 1.2, 1.0), 0.3);
    let oc = h_l + v(0.2, -0.2, 3.6);
    f.add(Sphere(oc, 2.7), 0.35);
    f.add(Cone(h_l, oc, 0.9, 1.2), 0.5);
    for rot_ in [rot(28.0, 12.0, 0.0), rot(-35.0, -25.0, 0.0)] {
        f.add(Ring(oc, (rot_ * v(0.0, 0.0, 1.0)).unit(), 2.85, cfg.r_feature(0.35)), 0.15);
    }
    for (a, z, r) in [(0.3_f64, 3.4_f64, 0.6_f64), (2.4, 2.2, 0.55), (4.3, 3.0, 0.5)] {
        // drops leaping off it, on stems
        let e = oc + v(2.4 * a.cos(), 2.4 * a.sin(), z);
        f.add(Cone(oc + (e - oc) * 0.4, e, 0.55, cfg.r_feature(0.4)), 0.2);
        f.add(Sphere(e, r + 0.1), 0.1);
    }
    // fins on the forearms
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let d = (wr - el).unit();
        let o = v(sx * 0.5, 0.8, -0.3);
        let o = (o - d * o.dot(d)).unit();
        let (a0, a1) = (el + d * 0.5 + o * 0.8, el + (wr - el) * 0.75 + o * 0.5);
        let rays = vec![a0 + (o - d * 0.9).unit() * 4.2, el + (wr - el) * 0.45 + o * 3.3, a1 + o * 0.9];
        for i in 0..2 {
            let pan = Panel::new(
                polyline(&[a0, rays[i]]),
                polyline(&[a0, rays[i + 1]]),
                cfg.pick(0.7, 1.0),
                0.18,
                0.0,
                d.cross(o),
                false,
            );
            f.apply_ops(&pan.ops(cfg, (6, 4)));
        }
        f.add(Cone(a0, a1, 0.6, 0.5), 0.3);
        for t in rays[..2].iter().copied() {
            f.add(Cone(a0, t, 0.55, cfg.r_feature(0.4)), 0.15);
        }
        f.add(Ring(el + (wr - el) * 0.8, d.unit(), 1.45, cfg.r_feature(0.4)), 0.08); // wrist cuff
        let sh = jt.sh[sx];
        f.add(Ring(sh + (el - sh) * 0.55, (el - sh).unit(), 1.95, cfg.r_feature(0.4)), 0.08); // arm band
    }
    // necklace of pearls with a scallop shell
    for i in 0..19 {
        let t = -1.0 + 2.0 * i as f64 / 18.0;
        let o = pc(v(t * 2.3, 0.0, 2.45 - 1.9 * (1.0 - t * t)));
        if let Some(q) = f.surface_point(o, rc * v(0.0, -1.0, 0.0), 10.0) {
            f.add(Sphere(q + rc * v(0.0, -0.15, 0.0), 0.52), 0.04);
        }
    }
    let q = f.surface_point(pc(v(0.0, 0.0, 0.0)), rc * v(0.0, -1.0, 0.0), 10.0).ok_or("no skin where q belongs")?;
    for j in 0..7 {
        let a = (-66.0 + 22.0 * j as f64).to_radians();
        let e = q + rc * v(2.1 * a.sin(), -0.35, -2.1 * a.cos() + 0.6);
        f.add(Cone(q + rc * v(0.0, -0.1, 0.6), e, 0.4, 0.55), 0.15);
    }
    // face: heavy brows, barbels, a beard of curling water locks
    let ee = |q: V3, r: V3| Ellipsoid(ph(q), r * hs, rh);
    for sx in [-1.0, 1.0] {
        f.add(
            Cone(ph(v(sx * 0.15, -2.15, 0.45)), ph(v(sx * 1.45, -1.75, 0.95)), cfg.r_feature(0.3 * hs), cfg.r_feature(0.2 * hs)),
            0.15,
        );
        let bl = vec![
            ph(v(sx * 0.3, -2.4, -1.3)),
            ph(v(sx * 1.3, -2.45, -1.6)),
            ph(v(sx * 2.3, -2.1, -1.65)),
            ph(v(sx * 2.9, -1.7, -1.1)),
            ph(v(sx * 3.1, -1.6, -1.65)),
        ];
        f.apply_ops(&tube_ops(&bl, 0.55, cfg.r_feature(0.4), 6, 0.15, 1.0));
    }
    f.add(ee(v(0.0, -1.25, -2.0), v(1.4, 1.0, 1.0)), 0.5);
    for (x, ln, curl) in [(-1.1, 2.6, -1.0), (-0.55, 3.6, -1.0), (0.0, 4.3, 1.0), (0.55, 3.6, 1.0), (1.1, 2.6, 1.0)] {
        let pts = vec![
            ph(v(x, -1.6, -2.1)),
            ph(v(x * 1.15, -2.0, -2.1 - ln * 0.5)),
            ph(v(x * 1.2, -1.8, -2.1 - ln * 0.85)),
            ph(v(x * 1.2 + curl * 0.45, -1.9, -2.1 - ln)),
            ph(v(x * 1.2 + curl * 0.75, -2.1, -1.6 - ln)),
        ];
        f.apply_ops(&tube_ops(&pts, 0.85, cfg.r_feature(0.42), 5, 0.12, 1.0));
    }
    f.sub(Cone(ph(v(-0.65, -2.35, -1.55)), ph(v(0.65, -2.35, -1.55)), 0.22, 0.22), 0.08); // mouth
    // fin ears
    for sx in [-1.0, 1.0] {
        let r0 = ph(v(sx * 1.75, -0.1, -0.2));
        let tips = vec![ph(v(sx * 3.7, 0.5, 1.6)), ph(v(sx * 3.8, 0.9, 0.1)), ph(v(sx * 3.0, 0.8, -1.3))];
        for i in 0..2 {
            let pan = Panel::new(
                polyline(&[r0, tips[i]]),
                polyline(&[r0, tips[i + 1]]),
                cfg.pick(0.7, 1.0),
                0.2,
                0.0,
                v(0.0, -1.0, 0.0),
                false,
            );
            f.apply_ops(&pan.ops(cfg, (6, 4)));
        }
        for t in tips.iter().copied() {
            f.add(Cone(r0, t, 0.55, cfg.r_feature(0.4)), 0.15);
        }
    }
    // spined fin crest from brow to nape
    let root =
        vec![ph(v(0.0, -1.55, 1.9)), ph(v(0.0, -0.4, 2.3)), ph(v(0.0, 0.9, 2.1)), ph(v(0.0, 2.0, 1.1)), ph(v(0.0, 2.3, -0.4))];
    let tips =
        vec![ph(v(0.0, -1.6, 3.8)), ph(v(0.0, 0.1, 4.8)), ph(v(0.0, 2.0, 4.3)), ph(v(0.0, 3.6, 2.5)), ph(v(0.0, 3.7, 0.3))];
    for i in 0..4 {
        let pan = Panel::new(
            polyline(&[root[i], tips[i]]),
            polyline(&[root[i + 1], tips[i + 1]]),
            cfg.pick(0.75, 1.05),
            0.0,
            0.0,
            v(1.0, 0.0, 0.0),
            false,
        );
        let mut ops = pan.ops(cfg, (5, 4));
        ops.pop(); // no thicker free edge
        f.apply_ops(&ops);
    }
    for (a, b) in root.iter().copied().zip(tips.iter().copied()) {
        f.add(Cone(a, b + (b - a).unit() * 0.7, 0.62, cfg.r_feature(0.4)), 0.2);
    }
    // coral circlet with a pearl over the brow
    let cn = rh * v(0.0, -0.22, 1.0).unit();
    f.add(Ring(ph(v(0.0, 0.0, 1.15)), cn.unit(), 2.05 * hs, cfg.r_feature(0.45)), 0.1);
    for sx in [-1.0, 1.0] {
        let b = ph(v(sx * 1.35, -1.55, 1.45));
        let m = b + rh * v(sx * 0.9, -0.4, 1.7);
        f.add(Cone(b, m, 0.62, 0.55), 0.15);
        f.add(Cone(m, m + rh * v(sx * 1.4, 0.0, 1.0), 0.55, cfg.r_feature(0.42)), 0.12);
        f.add(Cone(m, m + rh * v(-sx * 0.1, 0.0, 1.6), 0.55, cfg.r_feature(0.42)), 0.12);
    }
    f.add(Sphere(ph(v(0.0, -2.2, 1.35)), 0.85), 0.05);
    // wreckage in the sea: a ship's wheel, two starfish, a chest
    let (wc, wn) = (v(11.5, -10.0, zz(2.0)), v(0.25, -0.35, 1.0).unit());
    let u = wn.cross(v(0.0, 1.0, 0.0)).unit();
    let vv = wn.cross(u);
    f.add(Ring(wc, wn.unit(), 4.2, 0.65), 0.1);
    f.add(Sphere(wc, 1.3), 0.1);
    for j in 0..8 {
        let a = 2.0 * PI * j as f64 / 8.0 + 0.2;
        let d = u * a.cos() + vv * a.sin();
        f.add(Cone(wc, wc + d * 5.8, 0.55, 0.5), 0.1);
        f.add(Sphere(wc + d * 5.8, 0.65), 0.05);
    }
    for [cx, cy, a0, ln] in [[-3.5, -17.5, 0.3, 3.4], [-18.0, 4.0, 1.0, 2.8]] {
        let c = v(cx, cy, zz(1.25));
        f.add(Sphere(c, 0.9), 0.2);
        for j in 0..5 {
            let a = a0 + 2.0 * PI * j as f64 / 5.0;
            let e = c + v(ln * a.cos(), ln * a.sin(), -0.15);
            f.add(Cone(c, e, 0.95, cfg.r_feature(0.42)), 0.35);
        }
    }
    let rk = rot(14.0, -18.0, -35.0);
    let kc = v(17.0, 4.5, zz(1.9));
    f.add(Cuboid(kc, v(2.9, 2.0, 1.6), 0.3, rk), 0.1);
    let lid = kc + rk * v(0.0, 0.0, 1.6);
    let barrel = move |p: V3| {
        // the lid: a half drum with flat ends
        let d = v(p[0] - lid[0], p[1] - lid[1], p[2] - lid[2]);
        let [x, y, z] = rk.inv(d).0;
        ((y * y + z * z).sqrt() - 1.95).max(x.abs() - 2.85)
    };
    f.add(Func(barrel, lid - V3::splat(4.0), lid + V3::splat(4.0)), 0.1);
    for x in [-1.9, 1.9] {
        f.add(Ring(lid + rk * v(x, 0.0, 0.0), (rk * v(1.0, 0.0, 0.0)).unit(), 1.95, 0.35), 0.05);
        f.add(Cuboid(kc + rk * v(x, 0.0, 0.0), v(0.45, 2.25, 1.6), 0.15, rk), 0.05);
    }
    f.add(Cuboid(kc + rk * v(0.0, -2.1, 0.9), v(0.7, 0.35, 0.8), 0.15, rk), 0.05);
    // trim to the base
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let head_top = ph(v(0.0, 0.0, 2.3))[2] - hh;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(largest(base.union(&f.to_solid()?)), &[("head_top", head_top)])
}
