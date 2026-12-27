//! Spined Devil (spinagon), Small, 25 mm base: a gargoyle-like scout of the Hells perched on a crag, about to loose
//! the spines of its tail.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::monster::imp::Panel;
use crate::kits::monster::undead::ik;
use crate::kits::parts::polyline;
use crate::kits::spined::{GROW, claw, flame, horn, limb, slab, taper, tip};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Local, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Spine rooted under the skin at base, ln long along d, its point bent toward `bend`.
fn quill(cfg: &Cfg, f: &mut Field, base: V3, d: V3, ln: f64, r: f64, bend: V3) {
    let (d, b) = (d.unit(), bend);
    let r = cfg.pick(r * 1.18, r * 1.4);
    f.add(Sphere(base, r * 1.35), 0.25);
    horn(cfg, f, &[base - d * 0.4, base + d * ln * 0.5 + b * 0.25 * ln, base + d * ln + b * ln * 0.75], r, 0.3, 0.12, 2.3, 6);
}

/// Hand closed round a haft (radius r) at p: a palm on the wrist's side, three fingers and an opposed thumb.
fn grip(cfg: &Cfg, f: &mut Field, p: V3, axis: V3, wrist: V3, r: f64) {
    let a = axis.unit();
    let w = wrist - p;
    let w = (w - a * w.dot(a)).unit();
    let s = a.cross(w);
    let fr = cfg.pick(0.4, 0.52);
    let rr = r + fr * 0.75;
    f.add(Ellipsoid(p + w * (r + 0.55), v(0.8, 0.7, 1.25), M3([s, w, a])), 0.3);
    for (dz, sg, a1) in [(0.92, 1.0, 235.0), (0.0, 1.0, 245.0), (-0.92, 1.0, 235.0), (0.45, -1.0, 120.0)] {
        let q = linspace(20.0, a1, 14)
            .map(f64::to_radians)
            .map(|t| p + a * dz + (w * t.cos() + s * sg * t.sin()) * rr)
            .collect::<Vec<_>>();
        f.add(Tube::new(&q, &taper(fr * 1.12, fr * 0.8, q.len(), 1.8), false), 0.06);
        let t = 80.0_f64.to_radians();
        f.add(Sphere(p + a * dz + (w * t.cos() + s * sg * t.sin()) * (rr + 0.08), fr * 1.25), 0.08);
    }
}

/// Infernal fork from butt a to collar b, its three tines spread along x.
fn fork(cfg: &Cfg, f: &mut Field, a: V3, b: V3) {
    let d = (b - a).unit();
    let s = (v(1.0, 0.1, 0.0) - d * v(1.0, 0.1, 0.0).dot(d)).unit();
    let r = cfg.pick(0.5, 0.6);
    f.add(Cone(a - d * 0.6, b, r, r), 0.0);
    for z in [0.0, 0.7, 1.4] {
        f.add(Ring(b - d * (1.7 - z), d.unit(), r + 0.1, 0.3), 0.05);
    }
    f.add(Ellipsoid(b + d * 0.1, v(1.0, 0.72, 0.85), M3([s, d.cross(s), d])), 0.2);
    horn(cfg, f, &[b, b + d * 2.6, b + d * 5.6], 0.62, 0.22, 0.12, 2.6, 6);
    for g in [-1.0, 1.0] {
        horn(
            cfg,
            f,
            &[b, b + s * g * 1.3 + d * 0.2, b + s * g * 2.0 + d * 1.5, b + s * g * 1.75 + d * 3.2, b + s * g * 1.95 + d * 4.7],
            0.62,
            0.27,
            0.12,
            2.6,
            6,
        );
        if !cfg.fdm {
            // no room for a printable barb
            let m = b + s * g * 1.8 + d * 3.1;
            horn(cfg, f, &[m, m + s * g * 0.45 - d * 0.3, m + s * g * 0.85 - d * 0.95], 0.45, 0.25, 0.1, 1.8, 4);
        }
    }
}

/// Bat wing: arm, thumb claw, three fingers and four scalloped panels.
fn wing(cfg: &Cfg, f: &mut Field, sx: f64, hh: f64) {
    let tm = cfg.pick(0.7, 0.95);
    let q = |x: f64, y: f64, z: f64| v(sx * x, y, hh + z);
    let (sh, el, wr) = (q(1.5, 2.0, 17.4), q(5.6, 5.2, 19.6), q(7.6, 5.0, 25.2));
    let fing = [
        [wr, q(8.7, 4.7, 27.8), q(9.6, 3.9, 30.6)],
        [wr, q(9.7, 5.4, 25.6), q(11.2, 4.6, 23.6)],
        [wr, q(9.1, 6.6, 22.2), q(9.8, 7.0, 17.6)],
    ];
    let low = [sh, q(1.9, 3.4, 14.6), q(1.7, 3.6, 11.6)];
    let hint = v(0.0, 1.0, 0.0);
    let r = cfg.pick(0.0, 0.06);
    let trail = q(6.3, 7.0, 15.4);
    let mut panel = |a: &[V3], b: &[V3], grid: (usize, usize), scallop: f64, sag: f64| {
        f.apply_each(&Panel::new(polyline(a), polyline(b), tm, scallop, sag, hint, false).ops(cfg, grid));
    };
    panel(&fing[0], &fing[1], (9, 5), 0.26, 0.35);
    panel(&fing[1], &fing[2], (9, 5), 0.24, 0.4);
    panel(&[el, wr, fing[2][1], fing[2][2]], &[el, trail], (12, 6), 0.1, 0.35);
    panel(&[sh, el, trail], &low, (12, 6), 0.2, 0.5);
    f.add(Tube::new(&[sh, (sh + el) / 2.0, el], &[1.25, 1.0, 0.72], false), 0.4);
    f.add(
        Tube::new(
            &spline(&[el, (el + wr) / 2.0 + v(sx * 0.5, 0.0, 0.0), wr], 6),
            &linspace(0.72, 0.62, 13).collect::<Vec<_>>(),
            false,
        ),
        0.15,
    );
    f.add(Sphere(el, 0.85), 0.15);
    f.add(Sphere(wr, 0.85), 0.15);
    for g in [&fing[0][..], &fing[1], &fing[2], &[el, trail]] {
        // fingers, each running on into a claw
        let e = (g[g.len() - 1] - g[g.len() - 2]).unit();
        let qq = spline(&[g, &[g[g.len() - 1] + e * 0.7]].concat(), 6);
        f.add(Tube::new(&qq, &taper(0.56 + r, 0.4, qq.len(), 1.5), false), 0.12);
        if g.len() == 3 {
            f.add(Sphere(g[1], 0.62 + r), 0.1);
        }
    }
    horn(cfg, f, &[wr, wr + v(-sx * 0.4, -1.3, 0.8), wr + v(-sx * 0.5, -2.3, 0.3)], 0.62, 0.22, 0.12, 1.8, 6); // thumb
    quill(cfg, f, el, v(sx * 0.5, 0.6, 0.1), 2.0, 0.48, v(0.0, 0.0, 0.3));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1161;
    let diam = 25.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let mut f =
        Field::new(v(-r_b - 0.4, -r_b - 0.4, hh - 0.7), v(r_b + 0.4, r_b + 0.4, hh + 34.0), cfg.vox(cfg.pick(0.128, 0.138)));
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let up = v(0.0, 0.0, 1.0);
    let (n3, n1) = (Noise3::new(2.6, seed + 1), Noise3::new(0.8, seed + 2));
    let stone = |p: V3| 0.2 * n3.at(p) + 0.1 * n1.at(p);
    // trunk, hunched forward
    let (pelvis, chest) = (pp(0.0, 2.2, 10.9), pp(0.0, 0.4, 15.6));
    let mc = rot(24.0, 0.0, 0.0);
    let cc = Local { c: chest, r: mc, s: 1.0 };
    f.add(Ellipsoid(pelvis, v(2.4, 2.1, 2.0), M3::ID), 0.0);
    f.add(Ellipsoid(pp(0.0, 0.7, 12.4), v(2.55, 2.5, 2.6), M3::ID), 0.8); // pot belly
    f.add(cc.ell(v(0.0, 0.0, 0.2), v(2.9, 2.2, 2.7), M3::ID), 0.8);
    for sx in [-1.0, 1.0] {
        f.add(cc.ell(v(sx * 1.2, -1.75, 0.8), v(1.35, 0.75, 1.0), rot(0.0, sx * 15.0, 0.0)), 0.2);
        f.add(cc.ell(v(sx * 1.7, 1.5, 1.0), v(1.3, 0.9, 1.7), rot(0.0, sx * -14.0, 0.0)), 0.3);
        for j in 0..3 {
            // ribs
            let z = -0.7 - 0.75 * j as f64;
            f.add(
                Tube::new(
                    &spline(
                        &[cc.p(v(sx * 2.85, 0.4, z + 0.5)), cc.p(v(sx * 2.4, -1.35, z)), cc.p(v(sx * 1.2, -2.1, z + 0.35))],
                        5,
                    ),
                    &vec![0.3; 11],
                    false,
                ),
                0.15,
            );
        }
    }
    // legs, feet hooked over the front of the ledge
    for (sx, foot, yaw) in [(-1.0, pp(-3.5, -2.1, 7.75), -14.0), (1.0, pp(3.6, -2.0, 7.6), 16.0)] {
        let (hip, knee, hock) = (pp(sx * 1.8, 1.9, 10.8), pp(sx * 4.7, -1.9, 12.2), pp(sx * 4.3, 1.6, 9.2));
        limb(&mut f, hip, knee, &[(0.0, 1.7), (0.4, 1.6), (0.85, 1.0), (1.0, 1.0)], 0.6);
        limb(&mut f, knee, hock, &[(0.0, 0.95), (0.35, 1.1), (0.8, 0.65), (1.0, 0.7)], 0.2);
        limb(&mut f, hock, foot, &[(0.0, 0.7), (0.5, 0.62), (1.0, 0.8)], 0.2);
        f.add(Sphere(knee + v(0.0, -0.2, 0.1), 1.02), 0.15);
        quill(cfg, &mut f, knee + v(sx * 0.2, -0.3, 0.6), v(sx * 0.35, -0.5, 1.0), 1.9, 0.5, v(0.0, 0.3, 0.0));
        quill(cfg, &mut f, hock, v(sx * 0.1, 1.0, 0.25), 1.6, 0.48, v(0.0, 0.0, 0.0));
        let ff = Local { c: foot, r: rot(0.0, 0.0, yaw), s: 1.0 };
        f.add(ff.ell(v(0.0, -0.1, -0.2), v(1.25, 1.2, 0.75), M3::ID), 0.3);
        for t in [-1.0, 0.0, 1.0] {
            horn(
                cfg,
                &mut f,
                &[
                    ff.p(v(t * 0.6, -0.5, 0.0)),
                    ff.p(v(t * 1.15, -1.6, 0.5)),
                    ff.p(v(t * 1.35, -2.6, 0.1)),
                    ff.p(v(t * 1.35, -3.1, -1.0)),
                ],
                0.66,
                0.3,
                0.12,
                2.3,
                6,
            );
        }
        horn(cfg, &mut f, &[ff.p(v(0.0, 0.6, -0.1)), ff.p(v(0.0, 1.6, 0.1)), ff.p(v(0.0, 2.3, -0.7))], 0.55, 0.26, 0.15, 1.8, 6);
    }
    // fork and arms
    let (ta, tb) = (pp(-7.4, -6.2, 0.3), pp(-8.0, -4.5, 20.6));
    let td = (tb - ta).unit();
    let hr = cfg.pick(0.5, 0.6);
    let g1 = ta + td * 14.4;
    if !cfg.fdm {
        {
            let (z0, z1) = (9.6, 12.4);
            // binding below the hand
            let a = linspace(0.0, 2.0 * PI * 5.0, 80).collect::<Vec<_>>();
            f.add(
                Tube::new(
                    &a.iter()
                        .copied()
                        .enumerate()
                        .map(|(i, t)| ta + td * (z0 + (z1 - z0) * i as f64 / 79.0) + v(t.cos(), t.sin(), 0.0) * hr)
                        .collect::<Vec<_>>(),
                    &vec![0.18; 80],
                    false,
                ),
                0.05,
            );
        }
    }
    for (sx, wr, pole) in
        [(-1.0, g1 + v(0.6, 1.0, 0.0).unit() * 1.7, v(-1.0, 0.9, -0.6)), (1.0, pp(7.0, -4.8, 15.6), v(0.9, 0.9, -1.0))]
    {
        let sh = cc.p(v(sx * 3.0, -0.2, 1.6));
        let el = ik(sh, wr, 4.3, 4.2, pole);
        f.add(Sphere(sh, 1.4), 0.4);
        limb(&mut f, sh, el, &[(0.0, 1.15), (0.45, 1.05), (0.9, 0.68), (1.0, 0.75)], 0.3);
        limb(&mut f, el, wr, &[(0.0, 0.75), (0.3, 0.98), (0.85, 0.58), (1.0, 0.62)], 0.2);
        let o = (el - (sh + wr) / 2.0).unit();
        quill(cfg, &mut f, el, o, 2.0, 0.5, up * 0.3);
        for t in [0.3, 0.6] {
            let m = el * (1.0 - t) + wr * t;
            quill(cfg, &mut f, m + o * 0.5, o + (el - wr).unit() * 0.5, 1.5, 0.45, v(0.0, 0.0, 0.0));
        }
        for [a, l] in [[-0.45, 2.2], [0.15, 2.8], [0.75, 2.3]] {
            // shoulder spines
            quill(cfg, &mut f, sh + v(sx * 0.5, a, 0.8), v(sx * 0.8, a * 0.8 + 0.2, 1.0), l, 0.52, v(0.0, 0.25, 0.0));
        }
    }
    grip(cfg, &mut f, g1, td, g1 + v(0.6, 1.0, 0.0), hr);
    claw(cfg, &mut f, pp(7.0, -4.8, 15.6), v(0.1, -0.75, 0.75), v(-0.5, -0.5, -0.8), 2.9);
    // wings
    for sx in [-1.0, 1.0] {
        wing(cfg, &mut f, sx, hh);
    }
    // tail: arched over the head, ending in a club of spines
    let tail = spline(
        &[
            pelvis + v(0.0, 0.8, -0.2),
            pp(0.0, 5.4, 9.8),
            pp(0.2, 7.8, 11.8),
            pp(0.5, 8.7, 16.0),
            pp(0.4, 8.1, 21.4),
            pp(0.2, 5.8, 25.8),
            pp(0.0, 2.4, 27.8),
            pp(0.0, -0.4, 27.4),
        ],
        8,
    );
    let m = tail.len();
    let rad =
        linspace(0.0, 1.0, m).map(|t| interp(t, &[0.0, 0.12, 0.5, 0.82, 1.0], &[1.7, 1.35, 0.95, 0.8, 1.15])).collect::<Vec<_>>();
    f.add(Tube::new(&tail, &rad, false), 0.5);
    for i in (9..m - 5).step_by(5) {
        let t = (tail[i + 1] - tail[i - 1]).unit();
        let o = t.cross(v(1.0, 0.0, 0.0)).unit();
        let o = if o.dot(tail[i] - pp(0.0, 2.0, 18.0)) > 0.0 { o } else { -o };
        let s = t.cross(o);
        let g = 0.75 + 0.35 * i as f64 / m as f64;
        for &a in if i % 2 == 1 { &[-0.75_f64, 0.0, 0.75][..] } else { &[-0.4, 0.4] } {
            let e = o * a.cos() + s * a.sin();
            quill(cfg, &mut f, tail[i] + e * rad[i] * 0.75, e + t * 0.55, 2.3 * g, 0.48, v(0.0, 0.0, 0.0));
        }
    }
    let (club, td2) = (tail[tail.len() - 1], (tail[tail.len() - 1] - tail[tail.len() - 4]).unit());
    f.add(Ellipsoid(club, v(1.35, 1.6, 1.25), M3::ID), 0.3);
    let u = v(1.0, 0.0, 0.0);
    let vv = td2.cross(u);
    quill(cfg, &mut f, club + td2 * 0.9, td2, 4.2, 0.6, v(0.0, 0.0, 0.0));
    for (ring, cnt, l) in [(0.62_f64, 6, 3.9), (1.25, 8, 3.2)] {
        for j in 0..cnt {
            let a = 2.0 * PI * (j as f64 + (if ring > 1.0 { 0.5 } else { 0.0 })) / cnt as f64;
            let e = td2 * ring.cos() + (u * a.cos() + vv * a.sin()) * ring.sin();
            quill(cfg, &mut f, club + e * 0.85, e, l, 0.55, td2 * 0.2);
        }
    }
    // back: three rows of quills
    for (i, [y, z]) in [[1.7, 2.6], [2.2, 1.2], [2.3, -0.3], [2.1, -1.9], [1.7, -3.4]].into_iter().enumerate() {
        quill(cfg, &mut f, cc.p(v(0.0, y, z)), mc * v(0.0, 1.0, 0.55), 3.0 - 0.25 * i as f64, 0.55, -up * 0.12);
    }
    // head
    let hc = pp(0.2, -3.3, 19.3);
    let mh = rot(4.0, 0.0, 8.0);
    let kk = Local { c: hc, r: mh, s: 1.0 };
    f.add(Cone(cc.p(v(0.0, -0.2, 2.2)), kk.p(v(0.0, 0.9, -0.2)), 1.75, 1.6), 0.5);
    f.add(kk.ell(v(0.0, 0.1, 0.5), v(2.35, 2.3, 1.85), M3::ID), 0.35);
    f.add(kk.ell(v(0.0, -1.5, -0.15), v(1.7, 1.45, 0.95), M3::ID), 0.35); // upper jaw
    let jaw = rot(24.0, 0.0, 0.0);
    f.add(kk.ell(v(0.0, -1.15, -1.95), v(1.75, 1.95, 0.72), jaw), 0.25); // dropped lower jaw
    for sx in [-1.0, 1.0] {
        f.add(kk.cone(v(sx * 1.75, 0.3, -0.3), v(sx * 1.45, -0.7, -1.7), 0.7, 0.6), 0.25); // jaw hinge
    }
    f.sub(kk.ell(v(0.0, -2.1, -1.12), v(1.3, 1.9, 0.5), rot(12.0, 0.0, 0.0)), 0.12); // mouth
    f.add(kk.ell(v(0.0, -1.6, -1.5), v(0.6, 1.3, 0.3), jaw), 0.1); // tongue
    for sx in [-1.0, 1.0] {
        f.add(kk.ell(v(sx * 0.42, -2.75, 0.3), v(0.42, 0.4, 0.36), M3::ID), 0.12); // nostrils
        f.sub(kk.sphere(v(sx * 0.45, -3.12, 0.22), 0.18), 0.05);
        f.sub(kk.ell(v(sx * 1.12, -1.95, 0.95), v(0.72, 0.62, 0.48), rot(0.0, sx * -18.0, 0.0)), 0.1);
        f.add(kk.ell(v(sx * 1.1, -1.72, 0.9), v(0.52, 0.45, 0.42), M3::ID), 0.03);
        f.add(kk.cone(v(sx * 0.35, -2.3, 1.05), v(sx * 1.95, -1.55, 1.8), 0.42, 0.45), 0.12); // scowling brow
        f.add(kk.ell(v(sx * 1.6, -1.35, 0.1), v(0.6, 0.8, 0.45), M3::ID), 0.2); // cheek
        for [x, l] in [[0.95, 1.0], [0.4, 0.6]] {
            f.add(kk.cone(v(sx * x, -2.55 + 0.35 * x, -0.6), v(sx * x, -2.7 + 0.35 * x, -0.65 - l), 0.33, tip(cfg, 0.24)), 0.05);
        }
        for [x, l] in [[1.2, 1.15], [0.6, 0.65]] {
            f.add(
                kk.cone(v(sx * x, -2.75 + 0.4 * x, -2.2), v(sx * x * 1.05, -2.95 + 0.4 * x, -2.15 + l), 0.36, tip(cfg, 0.24)),
                0.05,
            );
        }
        for [a, l] in [[0.0, 2.7], [0.9, 2.3]] {
            // brow and temple spines
            quill(
                cfg,
                &mut f,
                kk.p(v(sx * (1.55 + 0.35 * a), -1.1 + 1.1 * a, 1.6 - 0.3 * a)),
                mh * v(sx * (0.6 + 0.4 * a), 0.45, 1.0 - 0.3 * a),
                l,
                0.55,
                v(0.0, 0.35, 0.0),
            );
        }
        for [y, l] in [[-0.6, 1.4], [0.35, 1.7]] {
            // jaw spines
            quill(cfg, &mut f, kk.p(v(sx * 1.6, y - 0.3, -1.6 + 0.4 * y)), mh * v(sx, 0.5, -0.5), l, 0.46, v(0.0, 0.0, 0.0));
        }
        // ragged ear: a blade with a hollow
        let (e0, e1) = (v(sx * 2.1, 0.1, 0.4), v(sx * 4.7, 1.5, 1.5));
        let ax = (e1 - e0).unit();
        let nn = (v(sx * 0.3, -1.0, 0.1) - ax * v(sx * 0.3, -1.0, 0.1).dot(ax)).unit();
        let ee = M3([ax, nn, ax.cross(nn)]);
        f.add(kk.ell((e0 + e1) / 2.0 - ax * 0.2, v(1.7, 0.42, 0.95), ee), 0.15);
        f.add(kk.cone(e0 + ax * 1.2, e1, 0.52, tip(cfg, 0.24)), 0.2);
        f.sub(kk.ell((e0 + e1) / 2.0 - ax * 0.35 + nn * 0.52, v(1.1, 0.3, 0.5), ee), 0.08);
    }
    for (y, z, l) in [(-0.9, 2.1, 2.4), (0.3, 2.25, 3.0), (1.4, 1.75, 2.8)] {
        // crest
        quill(cfg, &mut f, kk.p(v(0.0, y, z)), mh * v(0.0, 0.25 + 0.4 * (y + 0.9), 1.0), l, 0.55, v(0.0, 0.3, 0.0));
    }
    // hide
    let (coarse, fine) = (Noise3::new(1.0, seed + 3), Noise3::new(0.42, seed + 4));
    f.map(|p, d| if d.abs() < 0.4 { d + 0.05 * coarse.at(p) + 0.04 * fine.at(p) } else { d });
    fork(cfg, &mut f, ta, tb);
    // crag: three broken slabs
    let lo = hh - 0.6;
    f.add(slab((0.3, 1.8), 7.9, lo, hh + 2.6, (0.05, 0.03), seed + 5, &stone), 0.05);
    f.add(slab((-0.3, 0.7), 6.8, hh + 2.1, hh + 4.9, (-0.05, 0.02), seed + 6, &stone), 0.05);
    f.add(slab((0.0, -0.2), 6.3, hh + 4.4, hh + 7.1, (-0.01, 0.0), seed + 7, &stone), 0.05);
    // rubble and lava crust
    for (x, y, r) in [(-9.9, 1.2, 1.0), (9.8, 1.6, 0.9), (-9.6, -3.2, 0.75), (9.9, -2.6, 0.8), (-6.8, 7.8, 1.0), (6.6, 8.4, 0.9)]
    {
        f.add(Displace(Ellipsoid(pp(x, y, 0.15), v(r * 1.2, r, r * 0.8), rot(8.0, 11.0, 53.0 * x)), &stone, 0.3), 0.2);
    }
    let lava = spline(&[pp(-0.4, -6.2, 0.3), pp(-0.9, -7.4, 0.3), pp(-2.4, -8.3, 0.3), pp(-4.4, -8.3, 0.2)], 7);
    for (i, p) in lava.iter().copied().enumerate() {
        let w = 1.5 + 0.2 * (i as f64 * 1.9).sin();
        f.add(Displace(Ellipsoid(p - up * 0.2, v(w, w, 1.0), M3::ID), &stone, 0.3), 0.3);
    }
    let zig =
        lava.iter().copied().enumerate().map(|(i, p)| p + v(0.12 * (-1.0_f64).powf(i as f64), 0.0, 0.95)).collect::<Vec<_>>();
    f.sub(Tube::new(&zig, &(0..zig.len()).map(|i| 0.55 + 0.1 * (i as f64 * 1.3).sin()).collect::<Vec<_>>(), false), 0.05);
    for i in (3..lava.len() - 1).step_by(5) {
        f.add(Sphere(zig[i] - up * 0.3, 0.45), 0.08);
    }
    // shield leaning on the crag, with two burning spines in it
    let ss = Local { c: pp(4.0, -7.0, 2.2), r: rot(38.0, 0.0, 24.0), s: 1.0 };
    let amp = cfg.pick(0.16, 0.0);
    let disc = |p: V3| {
        let [x, y, z] = ss.r.inv(p - ss.c).0;
        let q = (x * x + y * y).sqrt();
        // seams between the boards
        let seam =
            if q < 2.75 { amp * (1.0 - (x / 1.15 - (x / 1.15).round_ties_even()).abs() / 0.12).clamp(0.0, 1.0) } else { 0.0 };
        (q - 3.05).max((z + 0.03 * q * q).abs() - 0.5 + if z > 0.0 { seam } else { 0.0 })
    };
    f.add(Func(disc, ss.c - V3::splat(3.4), ss.c + V3::splat(3.4)), 0.03);
    f.add(
        Tube::new(
            &linspace(0.0, 2.0 * PI, 49).map(|a| ss.p(v(3.0 * a.cos(), 3.0 * a.sin(), -0.2))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.52, 0.6); 49],
            false,
        ),
        0.05,
    );
    f.add(ss.ell(v(0.0, 0.0, 0.35), v(1.0, 1.0, 0.75), M3::ID), 0.05);
    for [x, y, dx, dy, l, fl] in [[-1.6, 1.0, -0.25, 0.2, 3.0, 3.9], [1.7, -0.2, 0.3, 0.1, 2.5, 3.2]] {
        let (b, d) = (ss.p(v(x, y, 0.2)), (ss.r * v(dx, dy, 1.0) + up * 0.4).unit());
        f.add(Cone(b - d * 0.2, b + d * l, cfg.pick(0.42, 0.52), cfg.pick(0.36, 0.5)), 0.08);
        flame(cfg, &mut f, b + d * (l * 0.85), fl, 0.8, x);
    }
    if cfg.fdm {
        f.map(|_, d| d - GROW);
    }
    // trim to the base
    f.floor(hh - 0.6);
    f.map(|p, d| if p[2] < hh + 0.4 { d.max(p[0].hypot(p[1]) - (r_top - 0.2)) } else { d });
    f.within(r_b - 0.05);
    let head_top = kk.p(v(0.0, 0.0, 2.35))[2] - hh;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(largest(base.union(&f.to_solid()?)), &[("head_top", head_top)])
}
