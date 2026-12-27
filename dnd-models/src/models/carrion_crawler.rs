//! Carrion Crawler (#1111), Large, 50 mm base: a giant, fat, many-legged grub that feeds on the dead, reared up beside
//! a burst sarcophagus.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::arthro::{Station, Sweep, jointed, spike};
use crate::kits::bones::bone;
use crate::kits::common::{nearest, tube_chunks};
use crate::kits::parts::small_skull;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Op, Sphere, add, sub};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const SEED: u64 = 1111;

/// Displace the skin near the sweep: plump segments, back plates, belly wrinkles and pores.
fn relief(cfg: &Cfg, f: &mut Field, sw: &Sweep, joints: &[f64], seed: u64) {
    let l = sw.length();
    let fine: Vec<f64> = linspace(0.0, l, (l / 0.1) as usize + 2).collect();
    let stations: Vec<Station> = fine.iter().map(|&s| sw.at(s)).collect();
    let line: Vec<V3> = stations.iter().map(|q| q.p).collect();
    let (n1, n2) = (Noise3::new(2.2, seed), Noise3::new(0.7, seed + 1));
    let hill = |x: f64| x.clamp(0.0, 1.0);
    let step = |x: f64| 1.0 / (1.0 + x.exp());
    f.map(|p, field| {
        if field.abs() >= 1.6 {
            return field;
        }
        let (i, _) = nearest(&line, p);
        let q = &stations[i];
        let w = p - q.p;
        let s = (fine[i] + w.dot(q.t)).clamp(0.0, l);
        let a = w.dot(q.s).atan2(w.dot(q.d)).abs(); // 0 on the spine, pi on the belly
        let j = (joints.partition_point(|x| *x <= s) - 1).min(joints.len() - 2);
        let ln = joints[j + 1] - joints[j];
        let u = hill((s - joints[j]) / ln);
        let arch = (PI * u).sin().max(0.0);
        let bulge = 0.95 * arch.powf(0.55) - 0.35;
        let plate = step((a - 0.95 - 0.12 * arch) / 0.05) * hill((u - 0.12) / 0.08) * hill((0.93 - u) / 0.06);
        let belly = step(-(a - 2.0) / 0.12);
        let mut disp = bulge + 0.36 * plate - 0.22 * belly * (3.0 * PI * u).sin().abs();
        // soft creases on the bare flank, pitted plates
        let (big, small) = (n1.at(p), n2.at(p));
        disp -= 0.16 * (1.0 - plate) * (1.0 - belly) * hill((4.0 * PI * u + 1.6 * big).sin()).powi(2);
        disp += 0.12 * big + cfg.pick(0.1, 0.04) * small;
        let pore = (q.r * (a - 1.42)).hypot((u - 0.5) * ln);
        disp += 0.34 * (-((pore - 0.72) / 0.22).powi(2)).exp() - 0.38 * (-(pore / 0.42).powi(2)).exp();
        field - (q.r / 5.0).clamp(0.4, 1.0) * disp
    });
}

/// Head capsule, eyes, mandibles, jaw plates and tentacles. C: head centre, a: facing, up: crown.
fn head(cfg: &Cfg, ops: &mut Vec<Op>, c: V3, a: V3, up_: V3) {
    let u = (up_ - a * up_.dot(a)).unit();
    let s = u.cross(-a);
    let r = M3([s, a, u]);
    let q = |x: f64, y: f64, z: f64| c + s * x + a * y + u * z;
    let fine = cfg.pick(0.3, 0.5);
    ops.push(add(Ellipsoid(q(0.0, 0.0, 0.3), v(5.6, 5.2, 4.9), r), 0.9));
    for sg in [-1.0, 1.0] {
        // cheek lobes and brow plates
        ops.push(add(Ellipsoid(q(sg * 3.3, 1.6, -0.8), v(2.5, 3.2, 2.9), r), 0.7));
        ops.push(add(Ellipsoid(q(sg * 2.3, 2.0, 3.3), v(2.2, 2.6, 1.5), r * rot(-20.0, sg * 22.0, 0.0)), 0.5));
    }
    // Y-shaped suture over the crown
    for (p, qq) in [(q(0.0, -4.2, 4.0), q(0.0, 0.6, 5.4)), (q(0.0, 0.6, 5.4), q(2.0, 4.6, 3.4)), (q(0.0, 0.6, 5.4), q(-2.0, 4.6, 3.4))] {
        ops.push(sub(Cone(p, qq, 0.3, 0.3), 0.2));
    }
    // mouth: a pit ringed by jaw plates
    ops.push(sub(Ellipsoid(q(0.0, 5.0, -1.2), v(2.5, 3.0, 2.2), r), 0.4));
    for i in 0..7 {
        let t = 2.0 * PI * i as f64 / 7.0 + PI / 2.0;
        let e = s * t.cos() + u * t.sin() * 0.88;
        let b = q(0.0, 4.2, -1.2) + e * 2.9;
        for cc in spike(b, a * 0.9 - e * 0.25, 2.5, 0.95, fine, -e * 0.35) {
            ops.push(add(cc, 0.25));
        }
    }
    // eyes on short, ringed stalks
    for sg in [-1.0, 1.0] {
        let (p0, p1) = (q(sg * 3.6, 1.6, 3.4), q(sg * 5.7, 2.9, 6.3));
        ops.push(add(Cone(p0, p1, 1.25, 0.95), 0.6));
        for t in [0.45, 0.7] {
            ops.push(add(Sphere(p0 + (p1 - p0) * t, 1.3 - 0.15 * t), 0.15));
        }
        let d = (p1 - p0 + a * 1.2).unit();
        let (cc, g) = (p1 + d * 0.5, (a + s * sg * 0.25 - u * 0.1).unit()); // gaze: forward and a little down
        ops.push(add(Sphere(cc, 1.6), 0.4)); // heavy lids, opened toward the gaze
        ops.push(sub(Ellipsoid(cc + g * 1.75, v(1.5, 1.5, 0.95), r), 0.15));
        ops.push(add(Sphere(cc + g * 0.3, 1.28), 0.0));
        ops.push(sub(Ellipsoid(cc + g * 1.65, v(0.28, 0.5, 0.75), r), 0.08)); // slit pupil
    }
    // mandibles: heavy sickles with teeth on the inner edge
    for sg in [-1.0, 1.0] {
        let m = spline(&[q(sg * 4.2, 2.4, -1.4), q(sg * 6.4, 5.6, -1.7), q(sg * 5.4, 9.2, -2.0), q(sg * 1.7, 11.0, -2.3)], 8);
        for cc in tube_chunks(
            &m,
            &linspace(0.0, 1.0, m.len()).map(|t| interp(t, &[0.0, 0.35, 1.0], &[1.7, 1.45, 0.42])).collect::<Vec<_>>(),
            8,
            true,
        ) {
            ops.push(add(cc, 0.4));
        }
        for t in [0.5, 0.65, 0.8] {
            let p = m[(t * (m.len() as f64 - 1.0)) as usize];
            for cc in spike(p, -s * sg - a * 0.35, 2.1 - t * 0.6, 0.75, fine, V3::splat(0.0)) {
                ops.push(add(cc, 0.2));
            }
        }
    }
    // eight tentacles from beneath the mouth: (sideways, forward, height) control points, right side mirrored
    let ways = [
        [v(1.0, 3.6, -3.6), v(1.7, 6.8, -6.2), v(2.7, 9.0, -9.2), v(3.3, 11.2, -10.6), v(3.0, 13.2, -9.2)],
        [v(2.2, 3.1, -3.5), v(4.8, 6.2, -5.9), v(7.4, 8.2, -7.4), v(9.3, 9.9, -6.0), v(9.4, 10.6, -3.2)],
        [v(3.2, 2.2, -3.2), v(6.8, 4.2, -5.0), v(10.6, 5.0, -4.6), v(12.8, 5.0, -1.6), v(12.4, 5.2, 1.6)],
        [v(3.8, 1.0, -2.8), v(7.6, 1.6, -4.2), v(11.2, 1.0, -2.6), v(13.2, -0.4, 1.0), v(12.4, -1.6, 4.6)],
    ];
    for sg in [-1.0f64, 1.0] {
        for (n, w) in ways.iter().copied().enumerate() {
            let jig = |i: usize| 0.5 * (i as f64 * 1.9 + n as f64 + sg).sin() * [0.0, 0.4, 1.0, 1.0, 1.0][i];
            let pts: Vec<V3> = w.iter().enumerate().map(|(i, p)| q(sg * p[0], p[1] + jig(i), p[2] - jig(i))).collect();
            let pp = spline(&pts, 14);
            // ringed like an earthworm
            let radius = |t: f64| {
                interp(t, &[0.0, 0.2, 1.0], &[1.25, 0.95, cfg.pick(0.48, 0.6)]) + 0.1 * (2.0 * PI * t * 13.0).sin() * (1.0 - 0.5 * t)
            };
            let rr: Vec<f64> = linspace(0.0, 1.0, pp.len()).map(radius).collect();
            for cc in tube_chunks(&pp, &rr, 10, true) {
                ops.push(add(cc, 0.12));
            }
            ops.push(add(Sphere(pp[pp.len() - 1], cfg.pick(0.72, 0.85)), 0.15)); // sticky club at the tip
        }
    }
}

/// A jointed pair on each segment; standing where the floor is in reach, else reaching forward.
fn legs(cfg: &Cfg, ops: &mut Vec<Op>, sw: &Sweep, joints: &[f64], h: f64) {
    for j in 1..(joints.len() - 2) {
        let s = 0.5 * (joints[j] + joints[j + 1]);
        if s > sw.length() - 1.0 {
            break;
        }
        let Station { p, t, d, s: sd, r } = sw.at(s);
        let g = p[2] - h;
        for sg in [-1.0f64, 1.0] {
            let e = sd * sg;
            let k = (r / 5.0).clamp(0.55, 1.0);
            let root = p + e * r * 0.8 - d * r * 0.48;
            let mut pts = if g < 9.5 {
                let out = v(e[0], e[1], 0.0).unit();
                let fw = -v(t[0], t[1], 0.0);
                let swing = 0.9 * (j as f64 * 1.7 + sg).sin();
                let mut foot = v(p[0], p[1], 0.0) + out * (r + 3.3 * k) + fw * swing;
                foot[2] = h + 0.35;
                let knee = root + out * 2.6 * k + v(0.0, 0.0, 0.9 * k) + fw * swing * 0.4;
                let ankle = (knee + foot) / 2.0 + out * 0.9 * k;
                [root, knee, ankle, foot]
            } else {
                let f = -t * 0.55 - d * 0.75 + v(0.0, 0.0, -0.1);
                let a = root + (e * 0.9 - d * 0.6).unit() * 2.7;
                let b = a + (f + e * 0.25).unit() * 2.6;
                let c = b + (f - t * 0.5 - e * 0.45).unit() * 2.5;
                [root, a, b, c]
            };
            let out = pts[3][0].hypot(pts[3][1]);
            if out > 23.0 {
                pts[3][0] *= 23.0 / out;
                pts[3][1] *= 23.0 / out;
            }
            jointed(
                cfg,
                ops,
                &pts,
                &[(1.25 * k, 1.3 * k, 1.05 * k, 0.5), (0.9 * k, 1.0 * k, 0.75 * k, 0.4), (0.72 * k, 0.66 * k, 0.45, 0.3)],
                0.4,
                0.08,
            );
        }
    }
}

/// The broken sarcophagus on its left, its occupant, the lid and scattered bones.
fn crypt(cfg: &Cfg, ops: &mut Vec<Op>, h: f64, rng: &mut Rng) {
    let nz = Arc::new(Noise3::new(1.3, 31));
    let o = v(13.2, -2.0, h);
    let r = rot(0.0, 0.0, -4.0);
    let q = |x: f64, y: f64, z: f64| o + r * v(x, y, z);
    let rough = |amp: f64| {
        let nz = nz.clone();
        move |p: V3| amp * nz.at(p)
    };
    let (hx, hy) = (4.7, 11.0);
    ops.push(add(Displace(Cuboid(q(0.0, 0.0, 0.6), v(hx + 0.7, hy + 0.7, 0.9), 0.2, r), rough(0.14), 0.2), 0.05));
    for sg in [-1.0, 1.0] {
        ops.push(add(Displace(Cuboid(q(sg * (hx - 0.8), 0.0, 3.4), v(0.85, hy, 3.4), 0.15, r), rough(0.14), 0.2), 0.05));
        ops.push(add(Displace(Cuboid(q(0.0, sg * (hy - 0.8), 3.4), v(hx, 0.85, 3.4), 0.15, r), rough(0.14), 0.2), 0.05));
        ops.push(add(Cuboid(q(sg * (hx - 0.6), 0.0, 6.3), v(1.05, hy + 0.3, 0.55), 0.15, r), 0.05)); // rim moulding
        ops.push(add(Cuboid(q(0.0, sg * (hy - 0.6), 6.3), v(hx + 0.35, 1.05, 0.55), 0.15, r), 0.05));
        for y in [-7.2, -2.4, 2.4, 7.2] {
            // sunken side panels
            ops.push(sub(Cuboid(q(sg * (hx + 0.1), y, 3.4), v(0.35, 1.8, 1.7), 0.15, r), 0.1));
        }
    }
    ops.push(sub(Cuboid(q(0.0, -hy, 3.4), v(2.9, 0.35, 1.7), 0.15, r), 0.1));
    // the near long wall broken down toward the crawler
    for (y, z, e, w) in [(-4.5, 6.6, 2.6, 24.0), (-1.2, 5.6, 2.9, -18.0), (2.2, 6.9, 2.4, 33.0)] {
        ops.push(sub(Displace(Cuboid(q(-hx, y, z), v(2.0, e, e * 0.8), 0.1, r * rot(w, 0.0, 0.0)), rough(0.14), 0.2), 0.1));
    }
    // dust and occupant: rib cage lying on its back, skull at the front end, an arm over the broken wall
    ops.push(add(Displace(Ellipsoid(q(0.0, 0.0, 1.4), v(4.0, 9.8, 1.7), r), rough(0.3), 0.3), 0.3));
    let r_b = cfg.pick(0.42, 0.6);
    ops.extend(small_skull(cfg, q(0.3, -7.2, 4.0), 12.0, -35.0, 0.0, 1.05, true, None));
    for (i, y) in [-3.4, -2.0, -0.6, 0.8, 2.2].into_iter().enumerate() {
        let w = 2.5 - 0.12 * (i as f64 - 1.5).abs();
        for sg in [-1.0, 1.0] {
            let c = spline(&[q(0.0, y, 2.6), q(sg * w, y - 0.2, 3.1), q(sg * w * 0.95, y - 0.5, 4.7), q(sg * 0.5, y - 0.9, 5.4)], 5);
            for qq in tube_chunks(&c, &vec![r_b; c.len()], 8, true) {
                ops.push(add(qq, 0.08));
            }
        }
    }
    ops.push(add(Cone(q(0.0, -4.6, 5.3), q(0.0, 1.6, 5.3), 0.75, 0.6), 0.15));
    ops.extend(bone(cfg, q(-1.4, 5.0, 3.5), q(-1.6, 9.0, 3.4), 0.6, 0.85));
    ops.extend(bone(cfg, q(1.4, 4.6, 3.5), q(1.8, 9.0, 3.4), 0.6, 0.85));
    // broken lid: two slabs, one leaning on the outer foot of the coffin, one on the floor in front
    let l1 = rot(0.0, 0.0, 24.0) * rot(-6.0, 5.0, 0.0);
    let c1 = v(1.2, -19.3, h + 0.9);
    ops.push(add(Displace(Cuboid(c1, v(4.6, 2.7, 0.75), 0.15, l1), rough(0.14), 0.2), 0.05));
    ops.push(add(Cuboid(c1 + l1 * v(0.0, 0.0, 0.75), v(3.8, 0.55, 0.4), 0.15, l1), 0.1));
    ops.push(add(Cuboid(c1 + l1 * v(0.6, 0.0, 0.75), v(0.55, 1.9, 0.4), 0.15, l1), 0.1));
    for _ in 0..26 {
        // rubble along the broken wall and round the lid
        let near = rng.unit() < 0.6;
        let (x, y) =
            if near { (rng.uniform(4.0, 7.6), rng.uniform(-9.0, 0.0)) } else { (rng.uniform(-7.0, 7.0), rng.uniform(-21.5, -15.0)) };
        let g = rng.uniform(0.6, 1.2);
        let turn = rot(rng.uniform(0.0, 90.0), rng.uniform(0.0, 90.0), rng.uniform(0.0, 90.0));
        ops.push(add(Cuboid(v(x, y, h + 0.45 * g), v(g, 0.8 * g, 0.75 * g), 0.15, turn), 0.08));
    }
    for ((x0, y0), (x1, y1)) in [((-10.5, -16.5), (-6.0, -19.0)), ((-9.5, -12.0), (-5.0, -10.2)), ((9.0, 17.0), (14.0, 15.6))] {
        ops.extend(bone(cfg, v(x0, y0, h + 0.8), v(x1, y1, h + 0.9), 0.6, 0.85));
    }
    ops.extend(small_skull(cfg, v(-6.0, -14.6, h + 1.9), -35.0, -8.0, 0.0, 0.95, false, None));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let d = DIAM;
    let (_, h, r_top) = base_dims(d);
    let mut rng = Rng::new(SEED);
    let hh = cfg.vox(cfg.pick(0.16, 0.165));
    let vv = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let aim = v(-0.1, -0.97, -0.2).unit();
    let hc = vv(-2.6, -6.6, 20.0);
    let sw = Sweep::new(
        &[
            hc - aim * 1.5,
            hc - aim * 5.0,
            vv(-1.6, 3.2, 18.2),
            vv(-0.6, 7.4, 13.0),
            vv(-0.2, 10.6, 7.6),
            vv(-3.0, 14.0, 5.4),
            vv(-8.6, 14.2, 5.0),
            vv(-13.0, 10.4, 4.7),
            vv(-14.8, 4.8, 4.2),
            vv(-14.8, -1.0, 3.5),
            vv(-13.6, -6.2, 2.7),
        ],
        &[4.2, 4.5, 4.9, 5.1, 5.1, 5.0, 4.8, 4.5, 4.0, 3.2, 2.2],
        &[
            &[v(0.0, 0.0, 1.0), v(0.0, 0.2, 1.0), v(0.0, 0.7, 1.0), v(0.0, 1.0, 0.6), v(0.0, 0.8, 0.8), v(0.0, 0.2, 1.0)][..],
            &[v(0.0, 0.0, 1.0); 5][..],
        ]
        .concat(),
    );
    let mut f = Field::new(v(-r_top, -r_top, h - 0.8), v(r_top, r_top, h + 33.0), hh);
    f.apply_ops(&tube_chunks(&sw.p, &sw.r, 12, true).into_iter().map(|tb| add(tb, 0.2)).collect::<Vec<_>>());
    let joints = sw.rings(0.78);
    relief(cfg, &mut f, &sw, &joints, SEED);
    let mut ops = Vec::new();
    for q in joints[1..joints.len() - 1].windows(2) {
        // two rows of warts on the back plates
        let Station { p, t, d, s, r } = sw.at(0.5 * (q[0] + q[1]));
        for sg in [-1.0, 1.0] {
            let e = d * 0.5f64.cos() + s * sg * 0.5f64.sin();
            ops.push(add(Cone(p + e * r, p + e * (r + 1.5) + t * 0.5, 0.9, 0.5), 0.35));
        }
    }
    legs(cfg, &mut ops, &sw, &joints, h);
    let Station { p, t, d, s, .. } = sw.at(sw.length()); // two short tail prongs
    for sg in [-1.0, 1.0] {
        for c in spike(p + s * sg * 0.9, t + s * sg * 0.35 + d * 0.35, 4.6, 1.0, cfg.pick(0.35, 0.55), d * 0.3) {
            ops.push(add(c, 0.4));
        }
    }
    head(cfg, &mut ops, hc, aim, sw.d[0]);
    crypt(cfg, &mut ops, h, &mut rng);
    f.apply_ops(&ops);
    f.map(|p, d| d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.2)));
    f.map(|_, d| if d == 0.0 { 1e-4 } else { d });
    let top = f.surface_point(hc, v(0.0, 0.0, 1.0), 9.0);
    let head_top = top.expect("a head")[2] - h;
    let m = f.to_solid()?;
    let base = textured_base(DIAM, Style::Flagstone, SEED, cfg)?;
    let mut parts = base.union(&m).decompose();
    parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    if let Some(q) = parts[1..].iter().find(|q| q.volume() > 0.5) {
        // only sub-millimetre crumbs cut off by the rim may be dropped
        return Err(format!("detached piece of {:.2} mm3", q.volume()).into());
    }
    Ok(Built { info: vec![("head_top", head_top)], ..parts.swap_remove(0).into() })
}
