//! Cloud Giant, Huge, on the 50 mm Large base (#1114): a noble of the high peaks coming down the broken marble stair of
//! a castle in the clouds, thunderous mace in the right hand, a small thundercloud gathering over the open left palm.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, UP, V3, basis, interp, linspace, modulo, rot, v};
use crate::kits::common::{Cloud, gradient};
use crate::kits::common::{arange, grain};
use crate::kits::pose::{Pose, Sides};
use crate::kits::prims::Blade;
use crate::kits::undead::spline;
use crate::kits::{bandit, figure};
use crate::kits::{human, pose};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const STEP1: f64 = 2.8;
const STEP2: f64 = 5.6;
type Tex = Arc<dyn Fn(V3) -> f64 + Send + Sync>;

/// A scroll on a billow: a spiral that lies on the sphere (c, r) round `axis`, tapering to its eye.
fn curl(c: V3, r: f64, axis: V3, up: V3, a0: f64, turns: f64, w: f64, spread: f64) -> impl Prim {
    let mm = basis(axis, up);
    let (mut qq, mut ww) = (Vec::new(), Vec::new());
    for t in linspace(0.0, 1.0, (16.0 * turns) as usize + 2) {
        let rho = spread * (1.0 - t).powf(0.85) + 0.12;
        let a = a0 + 2.0 * PI * turns * t;
        let d = mm.0[2] * rho.cos() + (mm.0[0] * a.cos() + mm.0[1] * a.sin()) * rho.sin();
        qq.push(c + d * (r + 0.05));
        ww.push(w * (0.75 + 0.35 * (PI * (t * 1.3).min(1.0)).sin()));
    }
    Tube::new(&qq, &ww, false)
}

/// Points of a ribbon of cloth along `path`, half width w0 -> w1 along `side`, with a lengthwise fold.
fn strip(path: &[V3], side: V3, w0: f64, w1: f64, wave: f64) -> Vec<V3> {
    let line = spline(path, 60 / (path.len() - 1));
    let along = gradient(&line);
    let mut out = Vec::new();
    for ((q, t), x) in line.iter().zip(along).zip(linspace(0.0, 1.0, line.len())) {
        let n = t.cross(side).unit();
        out.extend(linspace(-1.0, 1.0, 26).map(|u| *q + side * u * (w0 + (w1 - w0) * x) + n * wave * (2.6 * u + 5.0 * x).sin()));
    }
    out
}

/// Cloth: a dense grid of points thickened to t with a round rim (`assassin.Sheet`).
fn sheet(pts: Vec<V3>, t: f64) -> Cloud {
    Cloud::new(pts, 0.5 * t, 0.5 * t + 1.2)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1114;
    let diam = 50.0;
    let (rrr, hh, r_top) = base_dims(50.0);
    let h = cfg.vox(0.18);
    let at_z = move |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let nz = Noise3::new(1.0, seed);
    let sole = 0.5;
    let pose = Pose {
        scale: 1.56,
        pelvis: v(0.2, 0.2, at_z(27.7)),
        pelvis_rot: v(-2.0, 0.0, 8.0),
        chest_rot: v(-3.0, 3.0, -14.0),
        head_rot: v(9.0, 0.0, 14.0),
        head_scale: 1.06,
        span_mul: 1.1,
        arm_mul: 1.08,
        leg_mul: 1.02,
        ankle: Sides(v(-3.7, 5.4, at_z(STEP2 + sole + 1.9)), v(4.4, -4.8, at_z(STEP1 + sole + 1.9))),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.25, -1.0, 0.1)),
        toe: Sides(v(-0.55, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        hand: Sides(v(-13.4, -6.0, at_z(28.6)), v(12.2, -9.6, at_z(34.4))),
        elbow_pole: Sides(v(-0.8, 0.6, -0.7), v(0.9, 0.3, -1.0)),
        ..Pose::default()
    };
    let jtt = pose.solve();
    let (s, hs, rc, rp, rh) = (jtt.s, jtt.hs, jtt.rc, jtt.rp, jtt.rh);
    let head_top = jtt.crown[2] - hh;
    let pc = |q: V3| jtt.chest + rc * (q * s);
    let pp = |q: V3| jtt.pelvis + rp * (q * s);
    let (fwd_c, up_c) = (rc * v(0.0, -1.0, 0.0), rc * UP);
    let mut f = Field::new(v(-rrr - 0.5, -rrr - 0.5, hh - 0.7), v(rrr + 0.5, rrr + 0.5, at_z(57.0)), h);
    // torso in a pleated tunic, legs
    let mut ops = pose::torso(&jtt, 0.0, 1.08);
    ops.push(add(Ellipsoid(pc(v(0.0, -0.3, -0.4)), v(3.1, 2.4, 3.0) * s, rc), 1.2)); // cloth over the hollows
    for sx in [-1.0, 1.0] {
        ops.extend(pose::leg(&jtt, sx, 1.04));
    }
    f.apply_ops(&ops);
    let throat = jtt.neck - up_c * 0.35 * s;
    f.ripple(0.9, |p| {
        let q = rc.inv(p - jtt.chest) / s;
        let waist = rp.inv(p - jtt.pelvis)[2] / s;
        let (nk, a) = ((p - throat).len() / s, q[0].atan2(-q[1]));
        // pleats from the collar to the sash
        let ph = a * 17.0 + 0.5 * (1.3 * q[2]).sin();
        let pleat = 0.34 * ((0.5 * ph).sin().abs().powf(0.7) - 0.6);
        let m = ((waist - 1.2) / 0.5).clamp(0.0, 1.0)
            * ((nk - 3.4) / 0.2).clamp(0.0, 1.0)
            * ((4.6 - q[0].abs()) / 0.4).clamp(0.0, 1.0);
        // broad collar: three raised bands
        let collar = ((3.35 - nk) / 0.1).clamp(0.0, 1.0) * ((nk - 1.55) / 0.1).clamp(0.0, 1.0);
        let band = [1.75, 2.45, 3.2].map(|c| (1.6 - (nk - c).abs() / 0.13).clamp(0.0, 1.0)).into_iter().fold(0.0, f64::max);
        let ray = (1.4 - (modulo(a * 11.0 / PI, 1.0) - 0.5).abs() * 6.0).clamp(0.0, 1.0);
        -pleat * m * cfg.pick(1.0, 0.8) - collar * (0.45 + 0.35 * band.max(cfg.pick(0.75, 0.0) * ray))
    });
    // bare arms, armbands, bracers
    let mut ao = Vec::new();
    for sx in [-1.0, 1.0] {
        ao.extend(pose::arm(&jtt, sx, 1.05, false));
        let (sh, el, wr) = (jtt.sh[sx], jtt.elbow[sx], jtt.wrist[sx]);
        let ax = (el - sh).unit();
        let fr = ax.cross((wr - el).unit()).cross(ax).unit();
        let mm = M3([fr.cross(ax), fr, ax]);
        let ln = (el - sh).len();
        ao.push(add(Ellipsoid(sh + ax * ln * 0.56 + fr * 0.75, v(1.25, 1.2, 2.7), mm), 0.3));
        ao.push(add(Ellipsoid(sh + ax * ln * 0.5 - fr * 0.8, v(1.35, 1.0, 2.9), mm), 0.3));
        ao.push(add(Sphere(el - fr * 0.5 + ax * 0.2, 1.0), 0.3));
    }
    f.apply_ops(&ao);
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jtt.sh[sx], jtt.elbow[sx], jtt.wrist[sx]);
        let ax = (el - sh).unit();
        let out = (UP + v(sx * 0.5, 0.0, 0.0) - ax * (UP + v(sx * 0.5, 0.0, 0.0)).dot(ax)).unit();
        let ms = basis(ax, out);
        let cap = |p: V3| {
            // short pleated sleeve over the shoulder
            let [aa, bb, ccc] =
                [0, 1, 2].map(|i| (p[0] - sh[0]) * ms.0[i][0] + (p[1] - sh[1]) * ms.0[i][1] + (p[2] - sh[2]) * ms.0[i][2]);
            let th = aa.atan2(bb);
            let w = (ccc / 3.4).clamp(0.0, 1.0);
            let e = (aa * aa + bb * bb + ccc.min(0.0).powi(2)).sqrt() - (2.42 + 0.42 * w + 0.2 * w * (11.0 * th).sin());
            e.max(ccc - 3.5 - 0.25 * (5.0 * th).sin()) * 0.92
        };
        f.add(Func(cap, sh - V3::splat(4.6), sh + V3::splat(4.6)), 0.35);
        f.add(
            Tube::new(
                &linspace(0.0, 2.0 * PI, 67)
                    .map(|a| {
                        sh + ax * (3.3 + 0.25 * (5.0 * a).sin())
                            + (ms.0[0] * a.sin() + ms.0[1] * a.cos()) * (2.8 + 0.2 * (11.0 * a).sin())
                    })
                    .collect::<Vec<_>>(),
                &vec![0.42; 67],
                false,
            ),
            0.06,
        );
        for [t, rrrr] in [[0.64, 0.42], [0.72, 0.36], [0.8, 0.42]] {
            // armband
            let ring = pose::surface_ring(&f, sh + (el - sh) * t, ax, UP, 26, 0.0, 3.6, None);
            f.add(Tube::new(&[&ring[..], &ring[..1]].concat(), &vec![rrrr; ring.len() + 1], false), 0.12);
        }
        let ax = (wr - el).unit();
        let ln = (wr - el).len();
        let (aa, bb) = (el + ax * ln * 0.32, el + ax * ln * 0.98);
        f.add(Cone(aa, bb, 1.72, 1.32), 0.0);
        f.add(Ring(aa, ax.unit(), 1.72, 0.42), 0.1);
        f.add(Ring(bb, ax.unit(), 1.36, 0.42), 0.1);
        let bbb = basis(ax, UP);
        for j in 0..cfg.choose(5, 4) {
            // chased scrolls round the bracer
            let a = 2.0 * PI * j as f64 / cfg.pick(5.0, 4.0) + 0.4;
            let d = bbb.0[0] * a.cos() + bbb.0[1] * a.sin();
            let sd = ax.cross(d);
            let mut qq = Vec::new();
            for t in linspace(0.0, 1.0, 15) {
                let (rr, th) = (0.85 * (1.0 - t) + 0.12, 0.4 + 2.0 * PI * 1.25 * t);
                let (x, y) = (rr * th.cos(), rr * th.sin());
                let rad = 1.72 - 0.4 * (0.5 + x / (ln * 0.66)) + 0.05;
                qq.push(aa + (bb - aa) * 0.5 + ax * x + (d * (y / rad).cos() + sd * (y / rad).sin()) * rad);
            }
            f.add(Tube::new(&qq, &vec![cfg.pick(0.24, 0.36); qq.len()], false), 0.05);
        }
    }
    // sandals and crossed thongs
    for sx in [-1.0, 1.0] {
        let g = at_z((if sx < 0.0 { STEP2 } else { STEP1 }) + sole);
        let ttt = jtt.toe[sx];
        let (aaa, kn) = (jtt.ankle[sx], jtt.knee[sx]);
        let (mut b, d) = human::bare_foot_ops(cfg, aaa, ttt, g - 0.1, 1.5, 1.0);
        b.extend(d);
        f.apply_ops(&b);
        let c = v(aaa[0], aaa[1], g - 0.22);
        f.add(
            Blade::new(&[c - ttt * 1.55, c + ttt * 1.6, c + ttt * 3.6, c + ttt * 5.2], &[1.25, 1.35, 1.75, 1.2], 0.75, UP),
            0.05,
        );
        let sd = ttt.cross(UP);
        for [x0, x1] in [[3.9, 2.3], [2.2, 0.8]] {
            // straps over the instep
            let qq = linspace(-1.0, 1.0, 13)
                .map(|u| {
                    f.surface_point(
                        c + ttt * (x0 + (x1 - x0) * u.abs()) * 0.95 + UP * 0.6,
                        UP * (u * 1.25).cos() + sd * (u * 1.25).sin(),
                        4.0,
                    )
                })
                .collect::<Vec<_>>();
            let qq = qq.into_iter().flatten().collect::<Vec<_>>();
            f.add(Tube::new(&qq, &vec![cfg.pick(0.34, 0.5); qq.len()], false), 0.06);
        }
        let ax = (kn - aaa).unit();
        for phh in [0.0, PI] {
            let mut qq = Vec::new();
            for t in linspace(0.02, 0.55, 40) {
                let a = phh + t * 2.0 * PI * 2.6;
                let e = v(a.cos(), a.sin(), 0.0);
                if let Some(p) = f.surface_point(aaa + (kn - aaa) * t, e - ax * ax.dot(e), 3.4) {
                    qq.push(p);
                }
            }
            f.add(Tube::new(&qq, &vec![cfg.pick(0.34, 0.5); qq.len()], false), 0.06);
        }
    }
    // robe: a sheet round the hips, open over the left leg, blown a little back and to the right
    let wz = pp(v(0.0, 0.0, 1.45))[2];
    let hem = at_z(STEP2 - 0.1);
    let op = 0.52; // middle of the opening
    let robe = |u: f64, vvv: f64| {
        // u 0..1 round the body from one edge of the opening to the other, v 0..1 down
        let half = 0.04 + 0.5 * vvv.powf(0.8);
        let th = op + half + u * (2.0 * PI - 2.0 * half);
        let hip = 1.0 - (-7.0 * vvv).exp();
        let (rx, ry) = (4.25 + 1.0 * hip + 4.0 * vvv, 3.35 + 1.15 * hip + 4.6 * vvv);
        let r0 = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let amp = 0.95 * vvv.powf(0.75);
        let fold = 0.62 * (11.0 * th + 0.8 * vvv).sin() + 0.38 * (17.0 * th - 1.1 * vvv + 1.0).sin();
        let r = r0 + amp * fold + 0.25;
        let x = jtt.pelvis[0] + r * th.sin() - 1.3 * vvv.powf(1.6);
        let y = jtt.pelvis[1] - r * th.cos() + 1.2 * vvv.powf(1.6);
        let z = wz + (hem - wz) * vvv + 0.35 * vvv * (5.0 * th + 0.5).sin();
        v(x, y, z)
    };
    let tr = cfg.pick(1.05, 1.35);
    f.add(
        sheet(
            linspace(0.0, 1.0, 460).flat_map(|u| linspace(0.0, 1.0, 160).map(move |x| (u, x))).map(|(u, x)| robe(u, x)).collect(),
            tr,
        ),
        0.35,
    );
    for [v0, rrrr] in [[0.985, 0.62], [0.8, 0.42]] {
        // cords along the hem and above the border
        f.add(Tube::new(&linspace(0.0, 1.0, 170).map(|u| robe(u, v0)).collect::<Vec<_>>(), &vec![rrrr + 0.12; 170], false), 0.05);
    }
    for u0 in [0.0, 1.0] {
        // facings
        f.add(Tube::new(&linspace(0.04, 1.0, 50).map(|x| robe(u0, x)).collect::<Vec<_>>(), &vec![0.66; 50], false), 0.05);
    }
    let nw = cfg.pick(17.0, 13.0);
    for i in 0..nw as usize {
        // running wave between them
        let uc = (i as f64 + 0.5) / nw;
        let mut qq = Vec::new();
        for t in linspace(0.0, 1.0, 20) {
            let (rr, a) = (1.0 - 0.86 * t, -0.2 + 2.0 * PI * 1.2 * t);
            let (du, dv) = (rr * a.cos() * 0.4 / nw, rr * a.sin() * 0.055);
            let (p, pu) = (robe(uc + du, 0.89 + dv), robe(uc + du + 0.001, 0.89 + dv));
            let nnn = (pu - p).cross(UP).unit();
            let ccc = p - v(jtt.pelvis[0], jtt.pelvis[1], p[2]);
            qq.push(p + (if nnn.dot(ccc) > 0.0 { nnn } else { -nnn }) * (0.5 * tr + 0.02));
        }
        f.add(Tube::new(&qq, &vec![cfg.pick(0.26, 0.42); qq.len()], false), 0.05);
    }
    // sash, buckle, flying tails
    let wc = pp(v(0.0, 0.0, 1.55));
    let up_p = rp * UP;
    let fw = (rp * v(0.0, -1.0, 0.0)).unit();
    let belt = |f: &Field, dz: f64| pose::surface_ring(f, wc + up_p * dz, up_p, fw, 48, 0.15, 7.0, None);
    let rings = [-1.2, -0.4, 0.4, 1.2].map(|dz| belt(&f, dz));
    let ring = belt(&f, 0.0);
    for (q, rrrr) in rings.iter().zip([0.62, 0.72, 0.72, 0.6]) {
        f.add(Tube::new(&[&q[..], &q[..1]].concat(), &vec![rrrr; q.len() + 1], false), 0.2);
    }
    let bp = ring[0] + fw * 0.35;
    let mb = M3([fw.cross(up_p), fw, up_p]);
    f.add(Ellipsoid(bp, v(2.3, 0.95, 1.75), mb), 0.08);
    f.add(
        Tube::new(
            &linspace(0.0, 2.0 * PI, 33)
                .map(|a| bp + fw * 0.35 + mb.0[0] * 2.05 * a.cos() + up_p * 1.55 * a.sin())
                .collect::<Vec<_>>(),
            &vec![0.38; 33],
            false,
        ),
        0.06,
    );
    for sg in [-1.0, 1.0] {
        // a pair of scrolls on the buckle
        let qq = linspace(0.0, 1.0, 18)
            .zip(linspace(-0.5, 7.5, 18))
            .map(|(t, a)| {
                bp + fw * (0.92 - 0.16 * (sg * 0.92 + 0.75 * (1.0 - 0.85 * t) * a.cos()).abs())
                    + mb.0[0] * (sg * 0.92 + sg * 0.75 * (1.0 - 0.85 * t) * a.cos())
                    + up_p * 0.8 * (1.0 - 0.85 * t) * a.sin()
            })
            .collect::<Vec<_>>();
        f.add(Tube::new(&qq, &vec![cfg.pick(0.24, 0.36); 18], false), 0.05);
    }
    let kq = ring[(ring.len() as f64 * 0.8) as usize]; // knot on the right hip
    let kd = (kq - wc).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    f.add(Ellipsoid(kq + kd * 0.5, v(1.1, 1.1, 1.25), M3::ID), 0.2);
    f.add(Ring(kq + kd * 0.6, (UP + kd * 0.4).unit(), 0.95, 0.4), 0.08);
    let sd = kd.cross(UP).unit();
    for (o, ll, dv) in [(-0.8, 13.5, 0.0), (0.9, 11.0, 1.3)] {
        let p0 = kq + kd * 0.4 + sd * o * 0.4;
        let path = vec![
            p0,
            p0 + kd * 1.5 + sd * o - UP * ll * 0.3,
            p0 + kd * (1.9 + 0.3 * dv) + sd * (o * 1.6 + 0.6) - UP * ll * 0.65,
            p0 + kd * (3.0 + 0.4 * dv) + sd * (o * 2.0 + 1.6) - UP * ll,
        ];
        f.add(sheet(strip(&path, sd, 0.6, 1.35, 0.28), cfg.pick(0.95, 1.25)), 0.1);
        for x in [-1.0, 0.0, 1.0] {
            // tassels
            let e = path[path.len() - 1] + sd * x;
            f.add(Cone(e + UP * 0.2, e - UP * 1.2, cfg.pick(0.42, 0.55), cfg.pick(0.32, 0.5)), 0.08);
        }
    }
    // cape
    let (nu, nv) = (330, 270);
    let e = v(-2.6, 15.8, at_z(3.4));
    let wide = v(1.0, 0.1, 0.0).unit();
    let mut ss = Vec::new();
    for u in linspace(-1.0, 1.0, nu) {
        let top = jtt.chest + rc * (v(4.75 * u, 1.7 - 3.1 * u.abs().powf(2.4), 3.15 + 0.55 * u.powi(2)) * s);
        let low = e + wide * (u * 14.5) - v(0.0, 1.0, 0.0) * (5.2 * u.powi(2));
        let mid = (top + low) * 0.5 + v(-0.9, 0.6, -2.5) - wide * (u * 2.4);
        for x in linspace(0.0, 1.0, nv) {
            let fold = x.powf(0.8) * (1.35 * (10.5 * u + 0.9 * x + 0.3).sin() + 0.45 * (18.0 * u - 1.4 * x + 1.0).sin());
            let q = top * (1.0 - x).powi(2) + mid * (2.0 * x * (1.0 - x)) + low * x.powi(2);
            ss.push(q + v(-0.15, 1.0, 0.25).unit() * fold);
        }
    }
    f.add(sheet(ss.clone(), cfg.pick(1.1, 1.4)), 0.25);
    for side in [0, nu - 1] {
        let edge: Vec<V3> = ss[side * nv..(side + 1) * nv].iter().step_by(8).copied().collect();
        f.add(Tube::new(&edge, &vec![cfg.pick(0.66, 0.78); edge.len()], false), 0.08);
    }
    let cape = |a: f64, b: f64| {
        // point on the cape, bilinear on the grid
        let (x, y) = ((a.clamp(-1.0, 1.0) + 1.0) / 2.0 * (nu as f64 - 1.001), b.clamp(0.0, 1.0) * (nv as f64 - 1.001));
        let (i0, j0) = (x as usize, y as usize);
        let (fx, fy) = (x - i0 as f64, y - j0 as f64);
        let g = |i: usize, j: usize| ss[i * nv + j];
        (g(i0, j0) * (1.0 - fx) + g(i0 + 1, j0) * fx) * (1.0 - fy) + (g(i0, j0 + 1) * (1.0 - fx) + g(i0 + 1, j0 + 1) * fx) * fy
    };
    let embroider = |f: &mut Field, pts: &[[f64; 2]], rad: &[f64]| {
        let mut qq = Vec::new();
        for &[x, y] in pts {
            let p = cape(x, y);
            let nnn = (cape(x + 0.03, y) - cape(x - 0.03, y)).cross(cape(x, y + 0.02) - cape(x, y - 0.02)).unit();
            qq.push(p + (if nnn[1] > 0.0 { nnn } else { -nnn }) * (cfg.pick(0.55, 0.7) + 0.12));
        }
        f.add(Tube::new(&qq, rad, false), 0.08);
    };
    for sg in [-1.0, 1.0] {
        // device on the back: a cloud of two scrolls with a bolt under it
        embroider(
            &mut f,
            &linspace(0.0, 1.0, 64)
                .map(|t| {
                    [
                        sg * (0.33 + 0.33 * (1.0 - 0.88 * t) * (-0.8 * PI + 3.4 * PI * t).cos()),
                        0.45 + 0.105 * (1.0 - 0.88 * t) * (-0.8 * PI + 3.4 * PI * t).sin(),
                    ]
                })
                .collect::<Vec<_>>(),
            &[cfg.pick(0.45, 0.52); 64],
        );
    }
    let zz = [[0.0, 0.42], [0.1, 0.52], [-0.09, 0.565], [0.08, 0.65], [-0.07, 0.69], [0.02, 0.8]];
    let knots: Vec<f64> = (0..6).map(f64::from).collect();
    let line: Vec<[f64; 2]> = linspace(0.0, 5.0, 46).map(|t| [0, 1].map(|k| interp(t, &knots, &zz.map(|q| q[k])))).collect();
    embroider(&mut f, &line, &linspace(0.68, cfg.pick(0.36, 0.52), 46).collect::<Vec<_>>());
    // rolled neck edge
    let neck: Vec<V3> = (0..nu).step_by(9).map(|i| ss[i * nv + 1] + up_c * 0.1).collect();
    f.add(Tube::new(&neck, &vec![0.85; neck.len()], false), 0.4);
    for (sx, i) in [(-1.0, 14), (1.0, nu - 15)] {
        // brooches
        let c = ss[i * nv] + fwd_c * 0.3 - up_c * 0.3;
        let d = (fwd_c + rc * v(sx * 0.35, 0.0, 0.35)).unit();
        f.add(Ellipsoid(c, v(1.75, 1.75, 0.95), basis(d, UP)), 0.1);
        f.add(Ring(c + d * 0.35, d.unit(), 1.5, 0.36), 0.06);
        f.add(curl(c - d * 0.55, 1.55, d, UP, 0.0, 1.4, cfg.pick(0.24, 0.36), 0.75), 0.05);
    }
    // jewels along the edge of the collar, and a pendant
    let skin: Vec<(V3, f64)> = f
        .near_surface(h * 0.8)
        .into_iter()
        .filter_map(|p| {
            let q = rc.inv(p - jtt.chest) / s;
            (((p - throat).len() / s - 3.3).abs() < 0.08 && q[1] < 0.0).then(|| (p, q[0].atan2(-q[1])))
        })
        .collect();
    for (j, a) in linspace(-1.05, 1.05, 9).enumerate() {
        let spot: Vec<V3> = skin.iter().filter(|(_, b)| (b - a).abs() < 0.05).map(|(p, _)| *p).collect();
        if !spot.is_empty() {
            let p = spot.iter().fold(V3::default(), |a, b| a + *b) / spot.len() as f64;
            let rrrr = if j % 2 == 0 { 0.62 } else { 0.48 };
            f.add(Sphere(p + fwd_c * 0.15, rrrr), 0.06);
            if j == 4 {
                f.add(Ellipsoid(p + fwd_c * 0.3 - up_c * 1.3, v(0.72, 0.6, 1.05), rc), 0.08);
            }
        }
    }
    // head: face, hair in the wind, circlet, earrings
    let (mut hb, hd) = bandit::head_ops(cfg, &jtt, false, false, 1.08, 0.0, true);
    // the kit's blends are for a head of scale 1
    hb.iter_mut().for_each(|o| o.k *= 2.0);
    hb.push(add(Ellipsoid(jtt.on_head(v(0.0, 0.45, 0.5)), v(2.12, 2.5, 2.28) * hs, rh), 0.3));
    hb.push(add(Ellipsoid(jtt.on_head(v(0.0, 1.0, -1.7)), v(1.75, 1.6, 1.7) * hs, rh), 0.5));
    hb.extend(hd);
    f.apply_ops(&hb);
    for sx in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &[
                    jtt.on_head(v(sx * 0.22, -2.3, 0.24)),
                    jtt.on_head(v(sx * 0.65, -2.26, 0.44)),
                    jtt.on_head(v(sx * 1.2, -1.92, 0.6)),
                ],
                &[cfg.pick(0.3, 0.42), cfg.pick(0.34, 0.45), cfg.pick(0.26, 0.4)],
                false,
            ),
            0.1,
        );
    }
    let (n1, n2) = (nz.clone(), nz.clone());
    let strand: Tex =
        Arc::new(move |p: V3| 0.07 * n1.at(v(2.2 * (0.92 * p[0] - 0.39 * p[1]), 0.35 * (0.39 * p[0] + 0.92 * p[1]), 2.2 * p[2])));
    let hang: Tex = Arc::new(move |p: V3| 0.07 * n2.at(v(p[0] * 2.2, p[1] * 2.2, p[2] * 0.35)));
    let wind = v(0.42, 1.0, -0.12).unit();
    let lock = |qq: &[V3], r0: f64, r1: f64, r2: f64, tex: &Tex| {
        let w = linspace(0.0, 1.0, qq.len())
            .map(|t| interp(t, &[0.0, 0.35, 1.0], &[r0, r1, cfg.pick(r2, r2.max(0.52))]))
            .collect::<Vec<_>>();
        let tex = tex.clone();
        Displace(Tube::new(qq, &w, true), move |p: V3| tex(p), 0.12)
    };
    let mut hr = Vec::new();
    let skull = |a: f64, t: f64, o: f64| {
        jtt.on_head(v((2.02 + o) * a.sin() * t.cos(), 0.45 - (2.38 + o) * a.cos() * t.cos(), 0.5 + (2.2 + o) * t.sin()))
    };
    for j in 0..21 {
        // combed back from the hairline over the crown
        let a = -1.9 + 3.8 * j as f64 / 20.0;
        let qq = vec![
            skull(a, 0.42 + 0.3 * a.cos(), 0.02),
            skull(a, 0.95 + 0.1 * a.cos(), 0.1),
            skull(PI - a * 0.55, 1.05, 0.12),
            skull(PI - a * 0.62, 0.45, 0.16),
            skull(PI - a * 0.62, -0.15, 0.3),
        ];
        hr.push(add(lock(&spline(&qq, 4), 0.42, 0.62, 0.5, &strand), 0.1));
    }
    for (lay, (nn, t0, ll, dz)) in [(11, -0.1, 11.0, 1.5), (10, -0.45, 9.0, 3.6), (8, -0.75, 6.5, 5.2)].into_iter().enumerate() {
        // and out behind
        for j in 0..nn {
            let www = -1.0 + 2.0 * j as f64 / (nn as f64 - 1.0);
            let a = PI + www * (1.75 - 0.25 * lay as f64);
            let r1 = skull(a, t0 + 0.25, 0.05);
            let o = (r1 - jtt.head).unit();
            let ln = ll * rng.uniform(0.85, 1.1) * (1.0 - 0.18 * www.abs());
            let sw = rng.uniform(-0.6, 0.6);
            let r2 = r1 + o * 1.0 - UP * (1.2 + 0.4 * lay as f64);
            let r3 = r2 + wind * ln * 0.45 - UP * dz * 0.6 + wind.cross(UP) * (sw - www * 0.5);
            let r4 = r3 + wind * ln * 0.55 - UP * (dz * 0.4 - 0.9) + wind.cross(UP) * (-0.8 * sw - www * 0.6);
            hr.push(add(lock(&spline(&[r1 - o * 0.4, r2, r3, r4], 5), 0.85, 1.12, 0.3, &strand), 0.22));
        }
    }
    for sx in [-1.0, 1.0] {
        // locks beside the face, over the shoulders
        for [y0, ln] in [[-0.55, 6.6], [-0.05, 7.6]] {
            let r1 = jtt.on_head(v(sx * 1.85, y0, 0.45));
            let qq = vec![
                r1,
                jtt.on_head(v(sx * 2.12, y0 + 0.15, -0.9)),
                jtt.on_head(v(sx * 2.2, y0 + 0.5, -2.1)) + wind * 0.4,
                jtt.on_head(v(sx * 2.3, y0 + 0.8, -2.2)) + wind * 1.3 - UP * ln * 0.38,
            ];
            hr.push(add(lock(&spline(&qq, 5), 0.6, 0.78, 0.4, &hang), 0.1));
        }
    }
    f.apply_ops(&hr);
    let circ = |a: f64, z: f64, o: f64| jtt.on_head(v((2.12 + o) * a.sin(), 0.42 - (2.5 + o) * a.cos(), z + 0.16 * a.cos()));
    for z in [0.92, 1.2] {
        f.add(Tube::new(&linspace(0.0, 2.0 * PI, 41).map(|a| circ(a, z, 0.0)).collect::<Vec<_>>(), &vec![0.42; 41], false), 0.05);
    }
    for j in -4..5 {
        // rays, tallest over the brow
        let a = j as f64 * 0.3;
        let hgt = 1.55 - 0.23 * (j as f64).abs();
        f.add(Cone(circ(a, 1.2, 0.0), circ(a, 1.2 + hgt, 0.12), cfg.pick(0.46, 0.55), cfg.pick(0.28, 0.5)), 0.06);
        f.add(Sphere(circ(a, 1.2 + hgt, 0.12), cfg.pick(0.36, 0.52)), 0.04);
    }
    f.add(Ellipsoid(circ(0.0, 1.02, 0.12), v(0.5, 0.36, 0.62) * hs, rh), 0.05);
    for sx in [-1.0, 1.0] {
        let c = jtt.on_head(v(sx * 1.98, 0.32, -1.35));
        f.add(Sphere(c, 0.46), 0.06);
        f.add(Ellipsoid(c - UP * 0.95, v(0.48, 0.48, 0.85), M3::ID), 0.08);
    }
    // thunderous mace
    let hand = jtt.hand[-1.0];
    let ax = v(-0.2, -0.06, 1.0).unit();
    let rs = 0.85;
    let (butt, hc) = (hand - ax * 8.6, hand + ax * 14.6);
    f.add(Cone(butt, hc, rs, rs), 0.0);
    f.add(Sphere(butt - ax * 0.6, 1.45), 0.12);
    f.add(Ring(butt + ax * 0.9, ax.unit(), rs + 0.12, 0.4), 0.06);
    f.add(Cone(butt - ax * 1.6, butt - ax * 2.7, 0.75, 0.5), 0.12);
    for [z0, z1] in [[-6.6, -2.4], [2.5, 5.0]] {
        for zz in arange(z0, z1, cfg.pick(0.64, 1.1)).collect::<Vec<_>>() {
            f.add(Ring(hand + ax * zz, (ax + v(1.0, 0.0, 0.0) * 0.18).unit(), rs + 0.02, cfg.pick(0.27, 0.36)), 0.05);
        }
    }
    for zz in [6.4, 7.0] {
        f.add(Ring(hand + ax * zz, ax.unit(), rs + 0.15, 0.42), 0.06);
    }
    let mmm = basis(ax, v(0.0, -1.0, 0.0));
    let nf = 7;
    let flanges = |p: V3| {
        let (dx, dy, dz) = (p[0] - hc[0], p[1] - hc[1], p[2] - hc[2]);
        let [aa, bb, ccc] = [0, 1, 2].map(|i| dx * mmm.0[i][0] + dy * mmm.0[i][1] + dz * mmm.0[i][2]);
        let rrrr = (aa * aa + bb * bb).sqrt() + 1e-09;
        let ang = aa.atan2(bb) * nf as f64 / (2.0 * PI);
        let dl = (ang - ang.round_ties_even()) * 2.0 * PI / nf as f64;
        // waisted, one great point
        let prof = interp(ccc, &[-4.9, -3.6, -1.6, 0.2, 1.8, 3.4, 5.0], &[1.5, 2.5, 3.1, 4.6, 3.3, 3.5, 1.4]);
        let ttt = cfg.pick(0.62, 0.72) - cfg.pick(0.2, 0.1) * ((rrrr - prof + 1.3) / 1.3).clamp(0.0, 1.0);
        let side = if dl.abs() < 1.2 { rrrr * dl.sin().abs() } else { rrrr };
        (side - ttt).max((rrrr - prof) * 0.72).max(ccc.abs() - 4.9)
    };
    f.add(Func(flanges, hc - V3::splat(7.2), hc + V3::splat(7.2)), 0.12);
    f.add(Cone(hc - ax * 4.8, hc + ax * 4.8, 1.65, 1.55), 0.12);
    f.add(Ellipsoid(hc + ax * 0.1, v(2.35, 2.35, 3.0), mmm), 0.15);
    for [zz, rrrr] in [[-5.0, 1.55], [4.9, 1.5]] {
        f.add(Ring(hc + ax * zz, ax.unit(), rrrr, 0.5), 0.08);
    }
    f.add(Cone(hc + ax * 5.0, hc + ax * 7.9, 1.25, cfg.pick(0.32, 0.52)), 0.12);
    f.add(Cone(jtt.wrist[-1.0], hand, 0.8 * s, 0.7 * s), 0.4);
    let (mut fb, fd) = pose::fist(cfg, hand, ax, (hand - jtt.elbow[-1.0]).unit() * 0.6 + v(-0.8, -0.35, 0.1), 1.62);
    fb.extend(fd);
    f.apply_ops(&fb);
    // open left hand and the thundercloud over it
    let (hl, wl) = (jtt.hand[1.0], jtt.wrist[1.0]);
    let fa = (hl - jtt.elbow[1.0]).zip(v(1.0, 1.0, 0.35), |a, b| a * b).unit();
    f.add(Cone(wl, hl - fa * 0.4, 0.78 * s, 0.7 * s), 0.4);
    f.apply_ops(&figure::open_hand_ops(cfg, hl + fa * 0.7, fa, UP, 1.72, 0.42, 0.3));
    let cc = hl + fa * 1.2 + UP * 4.6;
    let side = fa.cross(UP).unit();
    let puffs = vec![
        [0.0, 0.0, -0.6, 2.7],
        [2.6, 0.5, -0.3, 2.1],
        [-2.7, 0.2, -0.2, 2.2],
        [0.6, 2.2, -0.2, 2.0],
        [-0.4, -2.2, -0.1, 2.0],
        [1.5, -0.4, 1.7, 2.1],
        [-1.4, 0.5, 1.8, 2.2],
        [0.2, 0.2, 3.3, 1.7],
        [4.3, 0.2, -0.7, 1.25],
        [-4.5, -0.3, -0.7, 1.3],
        [2.3, 2.1, 0.6, 1.4],
        [-2.4, -1.8, 0.9, 1.35],
        [2.2, -1.9, 0.5, 1.4],
        [-2.2, 2.0, 0.7, 1.4],
    ];
    let pq = |x: f64, y: f64, z: f64| cc + side * x + fa * y + UP * z;
    for [x, y, z, r] in puffs.iter().copied() {
        f.add(Ellipsoid(pq(x, y, z), v(r, r, r * 0.92), M3::ID), 0.22);
    }
    f.add(Cone(hl + fa * 0.9 + UP * 0.3, cc - UP * 1.5, 1.5, 2.1), 0.4); // it wells up out of the palm
    for ([x, y, z, r], d, a0) in [
        (puffs[4], fa * -1.0 + UP * 0.2, 0.0),
        (puffs[3], fa + UP * 0.3, 0.5),
        (puffs[1], side + UP * 0.3 - fa * 0.3, 1.0),
        (puffs[2], -side + UP * 0.25, 2.0),
        (puffs[5], side + UP * 0.8 + fa * 0.3, 0.3),
        (puffs[6], -side + UP * 0.6 + fa * 0.5, 3.0),
    ] {
        f.add(curl(pq(x, y, z), r, d.unit(), UP, a0, 1.35, cfg.pick(0.32, 0.5), 0.85), 0.06);
    }
    let tb = cfg.pick(0.95, 1.3);
    let bolt = |f: &mut Field, p00: V3, p1: V3, zig: f64, nrm: V3, w0: f64, w1: f64, n: usize| {
        let nrm = (nrm - (p1 - p00).unit() * (p1 - p00).unit().dot(nrm)).unit();
        let ccc = (p1 - p00).cross(nrm).unit();
        let t = linspace(0.0, 1.0, n + 1);
        let qq = t
            .enumerate()
            .map(|(i, a)| p00 + (p1 - p00) * a + ccc * zig * (if 0 < i && i < n { (-1.0_f64).powi(i as i32) } else { 0.0 }))
            .collect::<Vec<_>>();
        f.add(Blade::new(&qq, &linspace(w0, w1, n + 1).collect::<Vec<_>>(), tb, nrm), 0.05);
    };
    let el = jtt.elbow[1.0];
    let bx = (wl - el).unit();
    bolt(&mut f, pq(-2.6, -1.0, -1.2), el + bx * 3.3 + UP * 1.2, 0.75, side, 0.8, cfg.pick(0.45, 0.62), 5);
    bolt(&mut f, pq(2.9, 0.2, -1.4), hl + fa * 0.3 + side * 2.4 - UP * 5.6, 0.95, fa, 0.85, cfg.pick(0.34, 0.56), 6);
    bolt(&mut f, pq(0.6, 2.6, -1.0), hl + fa * 6.0 - UP * 5.0, 0.95, side, 0.85, cfg.pick(0.34, 0.56), 6);
    bolt(&mut f, pq(-3.4, 1.0, -0.9), hl + fa * 2.2 - side * 4.6 - UP * 3.4, 0.8, fa, 0.75, cfg.pick(0.34, 0.56), 5);
    // marble steps
    let chip = Arc::new(Noise3::new(1.7, seed + 1));
    let steps = |p: V3| {
        let [xx, yy, zzz] = p.0;
        let mut d = f64::INFINITY;
        let z = zzz - hh;
        for [cx, cy, rad, z0, z1, n, phh] in
            [[0.4, 0.2, 15.6, -1.0, STEP1, 13.0, 0.1], [-0.6, 3.6, 10.8, STEP1 - 0.6, STEP2, 9.0, 0.35]]
        {
            let (x, y) = (xx - cx, yy - cy);
            let rrrr = (x * x + y * y).sqrt();
            let th = x.atan2(-y);
            let nose = 0.45 * ((z - z1 + 1.0) / 0.12).clamp(0.0, 1.0); // the tread stands out over the riser
            let qqq = th * n / (2.0 * PI) + phh;
            let jt = (qqq - qqq.round_ties_even()).abs() * 2.0 * PI / n * rrrr;
            let rj = (rrrr - rad * 0.62).abs();
            let jt = if rrrr > rad * 0.62 { jt.min(rj) } else { rj };
            let gr = (1.0 - jt / cfg.pick(0.24, 0.32)).clamp(0.0, 1.0) * cfg.pick(0.3, 0.26);
            let wear = 0.35 * (chip.at(v(x * 0.7, y * 0.7, z * 0.7)) - 0.35).clamp(0.0, 1.0) + 0.03 * nz.at(v(x, y, z));
            let side = rrrr - rad + 0.45 - nose + gr + wear * 1.5;
            let topp = z - z1 + gr + wear;
            let e = (side + 0.25).max(0.0).powi(2) + (topp + 0.25).max(0.0).powi(2); // softened arris
            let vvvv = (e.sqrt() - 0.25 + (side.max(topp) + 0.25).min(0.0)).max(z0 - z);
            d = d.min(vvvv);
        }
        d * 0.85
    };
    f.add(Func(steps, v(-rrr, -rrr, hh - 0.8), v(rrr, rrr, at_z(STEP2 + 0.4))), 0.08);
    for [x, y, z, r] in [[-9.6, -12.0, STEP1, 2.3], [8.6, -3.4, STEP2, 1.9], [13.0, -8.8, STEP1, 1.6]] {
        // broken edges
        f.sub(Displace(Ellipsoid(v(x, y, at_z(z + 0.3)), v(r, r, r * 0.8), M3::ID), grain([(0.55, &chip)]), 0.6), 0.05);
    }
    for qq in [vec![[-3.0, -15.4], [-2.0, -12.6], [-3.6, -10.6], [-2.4, -8.0]], vec![[6.4, -13.6], [7.6, -11.6], [6.9, -9.2]]] {
        // cracks
        f.sub(
            Tube::new(
                &qq.iter().map(|&[x, y]| v(x, y, at_z(STEP1 + 0.05))).collect::<Vec<_>>(),
                &vec![cfg.pick(0.26, 0.4); qq.len()],
                false,
            ),
            0.04,
        );
    }
    // broken column
    let co = v(16.0, -9.6, at_z(0.0));
    let mc = rot(4.0, 5.0, 0.0);
    let n2 = v(-0.22, -0.28, 1.0);
    let column = |p: V3| {
        let [xx, yy, zzz] = p.0;
        let (dx, dy, dz) = (xx - co[0], yy - co[1], zzz - co[2]);
        let [aa, bb, ccc] = [0, 1, 2].map(|i| dx * mc.0[i][0] + dy * mc.0[i][1] + dz * mc.0[i][2]);
        let (rrrr, th) = ((aa * aa + bb * bb).sqrt(), aa.atan2(bb));
        let fl = cfg.pick(0.55, 0.42) * (6.0 * th).cos().abs().sqrt();
        let shaft = rrrr - 3.3 + fl;
        let plinth = (aa.abs().max(bb.abs()) - 4.1).max(ccc - 1.5);
        let torus = ((rrrr - 3.1).powi(2) + (ccc - 2.2).powi(2)).sqrt() - 0.85;
        let brk = (aa * n2[0] + bb * n2[1] + (ccc - 9.6) * n2[2]) / n2.len()
            + 0.75 * chip.at(v(aa * 0.9, bb * 0.9, ccc * 0.4))
            + 0.12 * nz.at(v(aa * 1.6, bb * 1.6, ccc * 1.6));
        shaft.max(brk).min(plinth.min(torus)) * 0.85
    };
    f.add(Func(column, co + v(-6.2, -6.2, -0.6), co + v(6.2, 6.2, 13.0)), 0.1);
    // cloud bank: billows round the steps, low in front, heaped behind where the cape comes down
    let mut cl = Vec::new();
    let mut big = Vec::new();
    let lim = r_top - 0.35;
    for _ in 0..170 {
        let a = rng.uniform(-PI, PI); // 0 at the back
        let b = 0.5 + 0.5 * a.cos();
        let r = rng.uniform(1.3, 2.3) + 1.9 * b * rng.uniform(0.1, 1.0);
        let rho = rng.uniform(16.4 - 4.0 * b, (lim - r).max(16.6 - 4.0 * b));
        let z = rng.uniform(-1.0, 0.1) + b * rng.uniform(0.0, 1.6) + b.powi(3) * rng.uniform(0.0, 3.4);
        let c = v(rho.min(lim - r) * a.sin(), rho.min(lim - r) * a.cos(), at_z(z));
        if (c[0] - co[0]).hypot(c[1] - co[1]) < r + 2.2 || (c[0] - 4.8).hypot(c[1] + 9.0) < r + 3.6 {
            continue;
        }
        cl.push(add(Ellipsoid(c, v(r, r, r * 0.9), M3::ID), 0.16));
        big.push((c, r));
    }
    for i in 0..40 {
        // an unbroken row along the rim
        let a = 2.0 * PI * i as f64 / 40.0;
        let r = rng.uniform(1.6, 2.3);
        let c = v((lim - r) * a.sin(), (lim - r) * a.cos(), at_z(rng.uniform(-0.5, 0.2)));
        cl.push(add(Ellipsoid(c, v(r, r, r * 0.9), M3::ID), 0.16));
    }
    let floor = move |p: V3| {
        // cloud between the billows, falling away inside the rim so that no flat edge shows
        let rrrrr = (p[0] * p[0] + p[1] * p[1]).sqrt();
        (p[2] - at_z(0.8) - 0.25 * nz.at(v(p[0] * 0.5, p[1] * 0.5, 0.0 * p[0]))
            + 1.6 * ((rrrrr - lim + 2.4) / 1.6).clamp(0.0, 1.0))
            * 0.75
    };
    cl.push(add(Func(floor, v(-rrr, -rrr, hh - 0.7), v(rrr, rrr, at_z(1.5))), 0.3));
    f.apply_ops(&cl);
    big.sort_by(|a, b| {
        let key = |t: &(V3, f64)| -t.1 - 0.15 * (t.0[2] - hh);
        key(a).total_cmp(&key(b))
    });
    let mut used: Vec<V3> = Vec::new();
    for (c, r) in big.iter().copied() {
        // scrolls on the largest billows that stand clear
        let o = (v(c[0], c[1], 0.0) / 22.0 + UP * 0.75).unit();
        if used.len() >= 13 || used.iter().copied().any(|qqq| (c - qqq).len() < 6.0) || f.sample(c + o * (r + 0.7)) < 0.35 {
            continue;
        }
        used.push(c);
        f.add(curl(c, r, o, UP, rng.uniform(0.0, 6.28), 1.7, cfg.pick(0.36, 0.56), 0.9), cfg.pick(0.06, 0.12));
    }
    // clip to the base
    f.floor(hh - 0.6);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.15) - 0.6 * ((p[2] - at_z(6.0)) / 6.0).clamp(0.0, 1.0)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    // large smooth folds and billows: merges triangles, moves the surface under 0.01 mm
    figure(bevel_base(diam, cfg).union(&largest(f.to_solid()?).simplify(0.006)), &[("head_top", head_top)])
}
