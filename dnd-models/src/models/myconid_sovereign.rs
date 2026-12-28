//! Myconid Sovereign, Large, 50 mm base (#1068): the towering elder of a mushroom circle, wading out of the dark with
//! a puffball smoking spores in its raised right hand and a root staff in its left, two sprouts at its feet.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{frame, interp, linspace, rot, v, Pair, M3, UP, V3};
use crate::kits::fungi::{bracket, gills, local, scaled, shell, toadstool, veil};
use crate::kits::monster::num::FieldExt;
use crate::kits::monster::undead::skull_ops;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::crust;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

/// A myconid child: pot belly, stub legs and arms, dot eyes, a cap too big for it. look: heading in degrees.
fn sprout(x: f64, y: f64, hh: f64, s: f64, look: f64) -> Vec<Op> {
    let mm = rot(0.0, 0.0, look);
    let o = v(x, y, hh);
    let pp = |x: f64, y: f64, z: f64| o + mm * v(x, y, z) * s;
    let mut ops = vec![
        add(Ellipsoid(pp(0.0, 0.0, 2.6), v(1.75, 1.6, 2.1) * s, mm), 0.0),
        add(Cone(pp(0.0, 0.0, 3.4), pp(0.0, 0.15, 6.3), 1.45 * s, 1.15 * s), 0.6 * s),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(Cone(pp(sx * 0.95, 0.0, 1.6), pp(sx * 1.15, -0.25, 0.2), 0.8 * s, 0.85 * s), 0.3));
        ops.push(add(Ellipsoid(pp(sx * 1.2, -0.85, 0.25), v(0.8, 1.15, 0.55) * s, mm), 0.25));
        let hand = if sx > 0.0 { pp(sx * 2.0, -1.9, 3.3) } else { pp(-2.75, -1.1, 5.2) };
        ops.push(add(
            Tube::new(&[pp(sx * 1.1, 0.0, 4.1), pp(sx * 2.25, -0.55, 3.5), hand], &[0.62 * s, 0.55 * s, 0.68 * s], false),
            0.25,
        ));
    }
    let mc = mm * rot(-20.0, 6.0, 0.0);
    let c = pp(0.0, 0.25, 6.5);
    let cs = 0.44 * s;
    ops.push(add(local(c, mc, 9.2 * cs, scaled(shell(7.6, 6.2, 1.2, 0.35), cs)), 0.25));
    for [a, t] in [[0.3_f64, 0.5_f64], [1.9, 0.75], [3.4, 0.55], [4.6, 0.9], [5.5, 0.45], [2.6, 0.2]] {
        let d = v(7.6 * t.sin() * a.cos(), 7.6 * t.sin() * a.sin(), 6.2 * t.cos()) * cs;
        ops.push(add(Sphere(c + mc * d, 0.5 * s), 0.12));
    }
    for sx in [-1.0, 1.0] {
        // eyes
        let e = pp(sx * 0.55, -1.12, 5.0);
        ops.push(sub(Sphere(e, 0.42 * s), 0.1));
        ops.push(add(Sphere(e + mm * v(0.0, 0.12 * s, 0.0), 0.3 * s), 0.0));
    }
    ops.push(sub(Ellipsoid(pp(0.0, -1.42, 4.0), v(0.42, 0.4, 0.24) * s, mm), 0.1));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1068;
    let diam = 50.0;
    let (rrr, hhh, _) = base_dims(diam);
    let h = cfg.vox(0.2);
    let mut rng = Rng::new(seed);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hhh + z);
    let lumpy = crust(seed, 0.22, 0.0, 2.2);
    let fibres = |axis: &[V3], n: f64, amp: f64, lo: f64, hi: f64| {
        let [zs, xs, ys] = {
            let mut q = axis.to_vec();
            q.sort_by(|a, b| a[2].total_cmp(&b[2]));
            [2, 0, 1].map(|i| q.iter().map(|p| p[i]).collect::<Vec<_>>())
        };
        let lumpy = lumpy.clone();
        move |p: V3| {
            let (cx, cy) = (interp(p[2], &zs, &xs), interp(p[2], &zs, &ys));
            let a = (p[1] - cy).atan2(p[0] - cx);
            let q = (n * a + 0.9 * (0.33 * p[2]).sin() + 1.2 * (3.0 * a + 0.12 * p[2]).sin()).sin();
            amp * q.abs() * ((p[2] - hhh - lo) / 1.5).clamp(0.0, 1.0) * ((hhh + hi - p[2]) / 2.5).clamp(0.0, 1.0) + lumpy(p)
        }
    };
    let mut f = Field::new(v(-rrr + 0.2, -rrr + 0.2, hhh - 0.7), v(rrr - 0.2, rrr - 0.2, hhh + 56.0), h);
    // stalk body and trunk legs
    let spine = vec![vv(0.0, 2.0, 11.0), vv(0.0, 2.0, 16.0), vv(0.0, 1.3, 22.0), vv(0.0, 0.6, 27.5), vv(0.0, 0.8, 33.5)];
    let mut ops = vec![add(
        Displace(Tube::new(&spine, &[7.0, 7.5, 6.3, 5.3, 4.9], false), fibres(&spine, 21.0, 0.34, 10.0, 60.0), 0.7),
        0.0,
    )];
    let legs = Pair([
        vec![vv(-4.0, 2.6, 12.5), vv(-6.8, 3.4, 7.2), vv(-7.2, 5.4, 2.0)],
        vec![vv(4.0, 1.2, 12.5), vv(6.8, -3.2, 7.6), vv(6.6, -4.6, 2.0)],
    ]);
    for sx in [-1.0, 1.0] {
        let ft = legs[sx][2];
        ops.push(add(
            Displace(Tube::new(&legs[sx], &[4.9, 4.1, 3.9], false), fibres(&legs[sx], 13.0, 0.36, 1.0, 12.0), 0.6),
            2.0,
        ));
        ops.push(add(Displace(Ellipsoid(ft - UP * 0.6, v(4.7, 5.0, 2.3), M3::ID), lumpy.clone(), 0.3), 1.2));
        let n = 9;
        for j in 0..n {
            // root toes
            let a = 2.0 * PI * (j as f64 + rng.uniform(-0.2, 0.2)) / n as f64;
            let d = v(a.cos(), a.sin(), 0.0);
            let e = v(-d[1], d[0], 0.0) * rng.uniform(-0.8, 0.8);
            let ln = rng.uniform(1.4, 2.6) + (if d[1] < -0.5 { 0.8 } else { 0.0 });
            let g = v(ft[0], ft[1], hhh);
            ops.push(add(
                Tube::new(
                    &[g + d * 3.4 + UP * 1.7, g + d * 5.2 + UP * 0.9, g + d * (5.2 + ln) + e + UP * 0.1],
                    &[1.25, 0.95, cfg.r_feature(0.45)],
                    false,
                ),
                0.6,
            ));
        }
    }
    // arms
    let arms = Pair([
        vec![vv(-4.8, 0.8, 24.8), vv(-9.0, 0.6, 23.4), vv(-13.6, -1.6, 21.6), vv(-16.4, -5.4, 25.0), vv(-17.8, -8.2, 28.6)],
        vec![vv(4.8, 0.8, 24.8), vv(8.8, 1.2, 22.6), vv(12.6, 0.2, 18.2), vv(14.6, -4.0, 18.6), vv(15.6, -7.4, 19.9)],
    ]);
    for sx in [-1.0, 1.0] {
        ops.push(add(
            Displace(
                Tube::new(
                    &spline(&arms[sx], 5),
                    &linspace(0.0, 1.0, spline(&arms[sx], 5).len())
                        .map(|t| interp(t, &[0.0, 0.25, 0.5, 0.75, 1.0], &[3.1, 2.5, 2.25, 2.15, 1.75]))
                        .collect::<Vec<_>>(),
                    false,
                ),
                lumpy.clone(),
                0.3,
            ),
            1.0,
        ));
        let el = arms[sx][2];
        let sp = spline(&arms[sx], 5);
        for j in 0..8 {
            // cords of flesh running down the arm, winding slowly round it
            let mut pts = Vec::new();
            for i in 2..sp.len() - 1 {
                let (u, vvv, _) = frame(sp[i + 1] - sp[i - 1], v(0.15, 1.0, 0.1));
                let a = 2.0 * PI * j as f64 / 8.0 + 0.05 * i as f64 + 0.25 * (0.55 * i as f64 + 2.0 * j as f64).sin();
                let rr = interp(i as f64 / (sp.len() as f64 - 1.0), &[0.0, 0.25, 0.5, 0.75, 1.0], &[3.1, 2.5, 2.25, 2.15, 1.75])
                    - 0.02;
                pts.push(sp[i] + (u * a.cos() + vvv * a.sin()) * rr);
            }
            ops.push(add(
                Tube::new(
                    &pts,
                    &linspace(0.0, 1.0, pts.len())
                        .map(|t| interp(t, &[0.0, 0.3, 0.8, 1.0], &[0.3, 0.45, 0.42, 0.3]))
                        .collect::<Vec<_>>(),
                    false,
                ),
                0.25,
            ));
        }
        for (q, r) in [(v(0.9 * sx, 1.0, -0.5), 1.5), (v(0.4 * sx, 1.5, 0.9), 0.9), (v(-0.6 * sx, 0.6, -1.5), 0.85)] {
            ops.push(add(Sphere(el + q, r), 0.5));
        }
    }
    f.apply_ops(&ops);
    // face, on the stalk under the rim
    let fz = hhh + 27.6;
    let front = |x: f64, z: f64| f.surface_point(v(x, 1.0, z), v(0.0, -1.0, 0.0), 8.0).expect("no stalk under the face");
    let eyes = Pair([-1.0, 1.0].map(|sx: f64| front(sx * 1.95, fz)));
    let brow =
        Pair([-1.0, 1.0].map(|sx: f64| [(0.35, 0.75), (1.4, 1.45), (2.7, 1.55), (3.9, 0.5)].map(|(x, z)| front(sx * x, fz + z))));
    let bag = Pair(
        [-1.0, 1.0].map(|sx: f64| [(0.8, -0.7), (1.8, -1.35), (2.9, -1.1), (3.6, -0.2)].map(|(x, z)| front(sx * x, fz + z))),
    );
    let mouth = linspace(-2.5, 2.5, 9).map(|x| front(x, fz - 3.7 - 0.09 * x * x + 0.12 * (3.0 * x).sin())).collect::<Vec<_>>();
    for sx in [-1.0, 1.0] {
        f.sub(Ellipsoid(eyes[sx], v(1.25, 1.15, 0.95), rot(0.0, sx * 14.0, 0.0)), 0.4);
        f.add(Sphere(eyes[sx] + v(0.0, 0.45, -0.05), 0.85), 0.0);
        f.add(
            Tube::new(
                &brow[sx].iter().copied().map(|p| p + v(0.0, -0.15, 0.0)).collect::<Vec<_>>(),
                &[0.6, 0.85, 0.8, 0.5],
                false,
            ),
            0.35,
        );
        f.add(
            Tube::new(
                &bag[sx].iter().copied().map(|p| p + v(0.0, 0.1, 0.0)).collect::<Vec<_>>(),
                &[0.35, 0.5, 0.45, 0.35],
                false,
            ),
            0.3,
        );
    }
    f.sub(Tube::new(&mouth, &[0.15, 0.4, 0.55, 0.6, 0.62, 0.6, 0.55, 0.4, 0.15], false), 0.2);
    f.add(
        Tube::new(
            &mouth[1..mouth.len() - 1].iter().copied().map(|p| p + v(0.0, 0.1, -0.95)).collect::<Vec<_>>(),
            &[0.35, 0.5, 0.6, 0.65, 0.6, 0.5, 0.35],
            false,
        ),
        0.35,
    );
    // veils and shoulder brackets
    let th = cfg.pick(0.8, 1.25);
    f.add(veil(vv(0.0, 1.1, 23.0), 5.7, 2.6, 5.6, th, seed + 1, 0.0), 0.45);
    f.add(veil(vv(0.0, 1.9, 14.8), 7.2, 1.9, 6.4, th, seed + 2, 0.25), 0.45);
    let mut bops = Vec::new();
    for sx in [-1.0, 1.0] {
        for (x, y, z, w, o) in [
            (6.2, 1.0, 26.6, 3.0, v(1.0, 0.1, 0.12)),
            (8.6, 1.3, 25.0, 2.5, v(1.0, 0.5, 0.0)),
            (5.2, 3.6, 25.0, 2.5, v(0.7, 1.0, 0.1)),
            (6.6, -1.5, 24.7, 1.9, v(0.9, -0.8, 0.05)),
        ] {
            bops.extend(bracket(vv(sx * x, y, z), v(sx * o[0], o[1], o[2]), w, cfg.pick(0.62, 0.8)));
        }
    }
    for [x, y, z, w] in [[-3.5, 9.0, 18.4, 2.3], [-1.2, 8.6, 20.6, 1.8], [2.6, 9.0, 17.0, 2.0]] {
        // up the back
        bops.extend(bracket(vv(x, y - 0.6, z), v(x * 0.15, 1.0, 0.1), w, cfg.pick(0.6, 0.8)));
    }
    f.apply_ops(&bops);
    // cap: thrown back off the face
    let cc = vv(0.0, 0.9, 33.6);
    let mm = rot(-15.0, -4.0, 0.0);
    let s = 1.86;
    let (rc, hc, zu) = (7.6, 4.9, 1.7);
    f.add(Displace(local(cc, mm, 9.0 * s, scaled(shell(rc, hc, zu, 0.45), s)), lumpy.clone(), 0.3), 0.4);
    f.add(local(cc, mm, 9.0 * s, scaled(gills(rc, zu, cfg.pick(34.0, 20.0), cfg.pick(0.42, 0.72)), s)), 0.06);
    f.add(Cone(spine[spine.len() - 1] - UP * 2.0, cc + mm * v(0.0, 0.0, 3.8), 4.8, 5.2), 0.8);
    let on_cap = |t: f64, a: f64| {
        let d = mm * v(t.sin() * a.cos(), t.sin() * a.sin(), t.cos() * hc / rc);
        let tp = f.surface_point(cc + mm * v(0.0, 0.0, 4.4), d, 17.0).expect("no cap where a scab belongs");
        let nrm = f.grad(tp, 0.8).unit();
        (tp, nrm)
    };
    let seats = [
        vec![[0.0, 0.0, 6.0, 2.7]],
        (0..6)
            .map(|j| [0.62, 2.0 * PI * j as f64 / 6.0 + 0.35, 3.3 + 0.8 * (j % 2) as f64, 1.65 + 0.25 * (j % 2) as f64])
            .collect::<Vec<_>>(),
    ]
    .concat();
    let seats = seats.iter().map(|&[t, a, ln, r]| (on_cap(t, a), ln, r)).collect::<Vec<_>>();
    let mut scabs = Vec::new();
    for (ring, V3([t, n, sz])) in
        [v(0.33, 7.0, 0.95), v(0.85, 13.0, 1.15), v(1.08, 17.0, 1.0), v(1.28, 20.0, 0.8)].into_iter().enumerate()
    {
        for j in 0..n as usize {
            let a = 2.0 * PI * (j as f64 + rng.uniform(-0.28, 0.28)) / n + ring as f64 * 0.7;
            let (tp, nrm) = on_cap(t + rng.uniform(-0.07, 0.07), a);
            scabs.push((tp, nrm, sz * rng.uniform(0.75, 1.25)));
        }
    }
    for (tp, nrm, r) in scabs.iter().copied() {
        let (u, vvv, _) = frame(nrm, UP);
        let sp = rng.uniform(0.0, PI);
        let (u, vvv) = (u * sp.cos() + vvv * sp.sin(), vvv * sp.cos() - u * sp.sin());
        f.add(Ellipsoid(tp + nrm * 0.05, v(r, r * rng.uniform(0.6, 0.9), 0.4 * r + 0.12), M3([u, vvv, nrm])), 0.1);
    }
    let mut crown = Vec::new();
    for &((tp, nrm), ln, r) in &seats {
        // young pointed caps
        let ax = (nrm + UP * 0.9).unit();
        let top = tp + ax * ln * 0.55;
        crown.push(add(
            Tube::new(&[tp - nrm * 0.6, tp + ax * ln * 0.25, top + ax * 0.5], &[r * 0.6, r * 0.42, r * 0.42], false),
            0.4,
        ));
        crown.push(add(Cone(top, top + ax * ln * 0.62, r, cfg.r_feature(r * 0.22)), 0.12));
        let (a, b, c) = frame(ax, UP);
        crown.push(add(Ellipsoid(top - ax * 0.1, v(r * 1.12, r * 1.12, r * 0.55), M3([a, b, c])), 0.25));
    }
    f.apply_ops(&crown);
    let head_top =
        seats.iter().map(|&((tp, nrm), ln, r)| (tp + (nrm + UP * 0.9).unit() * ln * 1.17)[2] + r * 0.3).fold(f64::MIN, f64::max)
            - hhh;
    // right hand: palm up under a smoking puffball
    let mut hr = Vec::new();
    let ww = arms[-1.0][arms[-1.0].len() - 1];
    let pc = ww + v(-0.4, -0.7, 1.7);
    let (ball, br) = (pc + v(0.0, -0.2, 3.5), 3.0);
    hr.push(add(Ellipsoid(pc, v(2.5, 2.4, 1.3), M3::ID), 0.7));
    for a in [200.0_f64, 262.0, 322.0, 80.0] {
        // three fingers and a thumb cupping the ball
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let k = if a != 80.0 { 0.95 } else { 1.1 };
        let fr = cfg.pick(0.78, 0.85) * k;
        let pts = vec![
            pc + d * 1.4,
            ball + (d - UP * 0.75).unit() * (br + 0.45),
            ball + (d - UP * 0.1).unit() * (br + 0.5),
            ball + (d + UP * 0.42).unit() * (br + 0.25),
        ];
        hr.push(add(
            Tube::new(&spline(&pts, 4), &linspace(fr * 1.25, fr * 0.85, spline(&pts, 4).len()).collect::<Vec<_>>(), false),
            0.3,
        ));
        hr.push(add(Sphere(pts[2], fr * 1.15), 0.25));
    }
    hr.push(add(Displace(Sphere(ball, br), lumpy.clone(), 0.3), 0.12));
    let pore = ball + UP * br;
    hr.push(add(Cone(pore - UP * 0.4, pore + UP * 0.6, 1.35, 1.0), 0.4));
    let plume = [
        v(0.0, 0.0, -0.3),
        v(-0.2, -0.3, 1.8),
        v(0.9, 0.5, 3.8),
        v(0.5, 1.4, 6.0),
        v(-1.1, 0.7, 7.8),
        v(-1.2, -0.8, 9.5),
        v(0.2, -0.9, 10.9),
    ]
    .into_iter()
    .map(|q| pore + q)
    .collect::<Vec<_>>();
    let pp = spline(&plume, 6);
    hr.push(add(
        Tube::new(
            &pp,
            &linspace(0.0, 1.0, pp.len()).map(|t| interp(t, &[0.0, 0.3, 0.6, 1.0], &[0.8, 1.1, 1.5, 1.5])).collect::<Vec<_>>(),
            false,
        ),
        0.2,
    ));
    for _ in 0..44 {
        // billows along it
        let t = rng.uniform(0.1, 1.0);
        let p = pp[(t * (pp.len() as f64 - 1.0)) as usize];
        let d = rng.normal3(0.0, 1.0).unit();
        let r = rng.uniform(0.7, 1.05) * (0.75 + 0.75 * t);
        hr.push(add(Sphere(p + d * (0.6 + 1.5 * t), r), 0.22));
    }
    f.apply_ops(&hr);
    // left hand and staff
    let mut st = Vec::new();
    let gg = arms[1.0][arms[1.0].len() - 1] + v(1.1, -0.9, 0.2);
    let (foot, tip) = (vv(17.0, -9.6, 0.0), vv(17.2, -9.2, 36.0));
    let shaft = linspace(0.0, 1.0, 9).map(|t| foot + (tip - foot) * t).collect::<Vec<_>>();
    let shift = gg - (foot + (tip - foot) * ((gg - foot)[2] / (tip - foot)[2]));
    let shaft = shaft
        .iter()
        .copied()
        .enumerate()
        .map(|(i, p)| p + shift * vec![0.55, 0.8, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0][i])
        .collect::<Vec<_>>();
    let top = shaft[shaft.len() - 1];
    let crook = vec![top, top + v(0.3, -0.4, 3.0), top + v(-0.4, -1.9, 5.2), top + v(-1.6, -4.0, 5.6), top + v(-2.4, -5.4, 3.9)];
    let line = spline(&[shaft.clone(), (&crook[1..]).to_vec()].concat(), 5);
    for ph in [0.0, 2.1, 4.2] {
        // three roots twisted together
        let mut pts = Vec::new();
        for (i, p) in line.iter().copied().enumerate() {
            let a = ph + i as f64 * 0.34;
            pts.push(p + v(a.cos(), a.sin(), 0.35 * a.sin()) * 0.5);
        }
        st.push(add(Tube::new(&pts, &linspace(0.8, cfg.pick(0.52, 0.62), pts.len()).collect::<Vec<_>>(), false), 0.12));
    }
    for a in [0.4_f64, 2.3, 3.9, 5.3] {
        // staff roots on the rock
        let d = v(a.cos(), a.sin(), 0.0);
        st.push(add(
            Tube::new(
                &[shaft[0] + UP * 1.8, shaft[0] + d * 1.3 + UP * 0.6, shaft[0] + d * 2.6 + UP * 0.1],
                &[0.8, 0.65, cfg.r_feature(0.4)],
                false,
            ),
            0.3,
        ));
    }
    for (i, (o, w)) in [(5, (v(1.0, -0.3, 0.1), 1.7)), (6, (v(0.2, 1.0, 0.1), 1.4)), (2, (v(0.6, -1.0, 0.1), 1.5))] {
        st.extend(bracket(shaft[i], o, w, cfg.pick(0.55, 0.75)));
    }
    let e = crook[crook.len() - 1]; // bell-cap lantern on the crook
    st.push(add(Cone(e, e - UP * 1.5, cfg.r_feature(0.5), cfg.r_feature(0.5)), 0.2));
    let bell = e - UP * 1.3;
    let bellfn = move |p: V3| {
        let r = ((p[0] - bell[0]).powi(2) + (p[1] - bell[1]).powi(2)).sqrt();
        let z = bell[2] - p[2];
        let a = (p[1] - bell[1]).atan2(p[0] - bell[0]);
        let prof = 2.05 * (z / 1.4).clamp(0.0001, 1.0).powf(0.6)
            + 0.45 * ((z - 2.6) / 1.2).clamp(0.0, 1.0).powi(2)
            + 0.07 * (9.0 * a).cos();
        smax(smax((r - prof) * 0.75, z - 3.9, 0.3), -z, 0.2)
    };
    st.push(add(Func(bellfn, bell - v(2.9, 2.9, 4.2), bell + v(2.9, 2.9, 0.4)), 0.2));
    st.push(add(Displace(Sphere(bell - UP * 4.0, 1.45), lumpy.clone(), 0.2), 0.12));
    f.apply_ops(&st);
    let mut hl = vec![add(
        Ellipsoid((arms[1.0][arms[1.0].len() - 1] + gg) / 2.0 + v(-0.5, 0.3, 0.0), v(1.7, 1.9, 2.3), rot(0.0, 0.0, 30.0)),
        0.6,
    )];
    let ax = (tip - foot).unit();
    let e1 = v(-0.75, 0.75, 0.0).unit(); // from the staff toward the palm
    let e2 = ax.cross(e1);
    for (_, z) in [1.75, 0.0, -1.75].into_iter().enumerate() {
        let o = gg + ax * z;
        let pts = linspace(0.3, 3.7, 7)
            .enumerate()
            .map(|(k, b)| o + (e1 * b.cos() + e2 * b.sin()) * 1.75 - UP * 0.25 * k as f64)
            .collect::<Vec<_>>();
        hl.push(add(Tube::new(&pts, &linspace(cfg.pick(0.9, 0.95), cfg.pick(0.72, 0.8), 7).collect::<Vec<_>>(), false), 0.12));
    }
    let pts = linspace(0.2, 2.5, 5)
        .enumerate()
        .map(|(k, b)| gg + ax * (2.6 + 0.15 * k as f64) + (e1 * b.cos() - e2 * b.sin()) * 1.7)
        .collect::<Vec<_>>();
    hl.push(add(Tube::new(&pts, &linspace(0.95, 0.75, 5).collect::<Vec<_>>(), false), 0.15));
    f.apply_ops(&hl);
    f.floor(hhh - 0.6);
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // cave floor
    let mut gops =
        [sprout(-5.2, -14.6, hhh, 1.12, 22.0), sprout(-13.6, -11.6, hhh, 0.84, -14.0)].into_iter().flatten().collect::<Vec<_>>();
    for (x, y, hh, rrrr, lean) in [
        (-17.0, 9.0, 6.2, 2.5, [-0.8, 0.4]),
        (-14.0, 13.6, 4.6, 2.0, [-0.3, 0.8]),
        (-19.4, 4.6, 3.4, 1.6, [-0.6, -0.4]),
        (13.4, 12.8, 5.6, 2.3, [0.6, 0.6]),
        (17.4, 8.6, 4.0, 1.8, [0.8, 0.2]),
        (9.0, 17.6, 3.2, 1.5, [0.2, 0.7]),
        (-9.4, 18.0, 3.0, 1.4, [0.0, 0.6]),
        (0.4, 19.0, 2.4, 1.25, [0.1, 0.4]),
    ] {
        gops.extend(toadstool(cfg, x, y, hhh, hh, rrrr, lean.into()));
    }
    for (x, y, r) in [(19.6, 1.6, 1.7), (17.6, 4.2, 1.15), (3.0, 14.8, 1.3), (-20.6, 0.2, 1.1)] {
        let c = v(x, y, hhh + r * 0.6);
        gops.push(add(Displace(Sphere(c, r), lumpy.clone(), 0.2), 0.25));
        gops.push(add(Sphere(c + UP * r * 0.95, r * 0.34), 0.25));
        gops.push(sub(Sphere(c + UP * r * 1.35, r * 0.24), 0.08));
    }
    let (sb, _) = skull_ops(cfg, v(6.4, -17.2, hhh + 1.9), rot(-12.0, 12.0, 24.0), 1.05, 0.0, !cfg.fdm);
    gops.extend(sb);
    for (x, y, r) in [
        (1.0, -20.0, 0.8),
        (11.6, -13.8, 1.1),
        (-19.4, -7.6, 0.9),
        (-3.0, 12.4, 1.2),
        (6.0, 11.0, 0.9),
        (-21.0, 7.6, 0.8),
        (0.4, -8.6, 0.9),
    ] {
        gops.push(add(Ellipsoid(v(x, y, hhh + 0.1), v(r * 1.2, r, r * 0.7), rot(0.0, 0.0, 40.0 * x)), 0.15));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.145), 0.6);
    ground.floor(hhh - 0.6);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
