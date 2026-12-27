//! Stone Giant, Huge, on the 50 mm Large base (#1162): a gaunt, grey recluse of the deep mountains, braced in a wide
//! stance with a boulder heaved over his head, about to bring it down on whoever walked into his gallery.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, interp, linspace, rot, v};
use crate::kits::common::{arange, grounded, smooth_loop};
use crate::kits::place::two_bone;
use crate::kits::pose::{Pose, Sides};
use crate::kits::sculpt::Facets;
use crate::kits::undead::spline;
use crate::kits::{ghoul, human, pose};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring, Sphere, Tube, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Faceted boulder: random tangent planes of an ellipsoid with radii rad.
fn rock(c: V3, rad: V3, rng: &mut Rng, n: usize) -> Facets {
    let mut planes = Vec::new();
    for i in 0..n {
        // Fibonacci directions with jitter, so that the facets stay even
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / n as f64;
        let a = 2.39996 * i as f64;
        let d = (v((1.0 - z * z).sqrt() * a.cos(), (1.0 - z * z).sqrt() * a.sin(), z) + rng.normal3(0.0, 1.0) * 0.16).unit();
        planes.push((d, d.zip(rad, |a, b| a * b).len() * rng.uniform(0.86, 1.0)));
    }
    Facets(c, planes, rad[0].max(rad[1]).max(rad[2]) * 1.5)
}

/// Slightly domed round shield board with plank joints.
fn disc(p: V3, c: V3, mm: M3, r: f64, t: f64) -> f64 {
    let q = mm.inv(p - c);
    let rad = q[0].hypot(q[1]);
    let plank = (q[0] / 1.5 - (q[0] / 1.5).round_ties_even()).abs();
    ((q[2] + 0.02 * rad * rad).abs() - t + 0.24 * (1.6 - plank / 0.12).clamp(0.0, 1.0)).max(rad - r)
}

/// Net of cracks along the borders of the cells round points on a jittered grid.
struct Cells {
    lo: V3,
    n: [usize; 3],
    points: Vec<V3>,
}

const CELL: f64 = 4.3;

impl Cells {
    fn new(lo: V3, hi: V3, rng: &mut Rng) -> Cells {
        let n = std::array::from_fn(|k| ((hi[k] - lo[k]) / CELL).ceil() as usize);
        let node = |i: usize, j: usize, k: usize| lo + v(i as f64, j as f64, k as f64) * CELL;
        let mut points = Vec::new();
        for i in 0..n[0] {
            for j in 0..n[1] {
                for k in 0..n[2] {
                    points.push(node(i, j, k) + V3(std::array::from_fn(|_| rng.uniform(-0.45, 0.45))) * CELL);
                }
            }
        }
        Cells { lo, n, points }
    }

    /// Distance to the second nearest point less that to the nearest: 0 on the border between two cells.
    fn gap(&self, p: V3) -> f64 {
        let near: [_; 3] = std::array::from_fn(|k| {
            let i = ((p[k] - self.lo[k]) / CELL).round() as isize;
            let last = self.n[k] as isize - 1;
            (i - 2).clamp(0, last) as usize..=(i + 2).clamp(0, last) as usize
        });
        let (mut first, mut second) = (f64::MAX, f64::MAX);
        for i in near[0].clone() {
            for j in near[1].clone() {
                for k in near[2].clone() {
                    let r = (self.points[(i * self.n[1] + j) * self.n[2] + k] - p).len();
                    if r < first {
                        (first, second) = (r, first);
                    } else if r < second {
                        second = r;
                    }
                }
            }
        }
        second - first
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1162;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(diam);
    let fdm = cfg.fdm;
    let h = cfg.vox(0.165);
    let zz = |z: f64| hh + z;
    let gg = hh + 0.15;
    let mut rng = Rng::new(seed);
    let nz = Noise3::new(1.0, seed);
    let mut f = Field::new(v(-rr - 0.5, -rr - 0.5, hh - 0.7), v(rr + 0.5, rr + 0.5, zz(66.0)), h);
    let crag = |p: V3| 0.17 * nz.at(v(p[0] * 0.7, p[1] * 0.7, p[2] * 0.7)) + 0.06 * nz.at(v(p[0] * 2.2, p[1] * 2.2, p[2] * 2.2));
    // the boulder first: the hands are fitted to its surface
    let bcc = v(0.4, -0.6, zz(54.6));
    f.add(Displace(rock(bcc, v(9.2, 7.4, 6.6), &mut rng, 20), crag, 0.25), 0.0);
    for _ in 0..3 {
        // cracks running over it
        let a0 = rng.uniform(0.0, 6.28);
        let u = rng.normal3(0.0, 1.0).unit();
        let vv = u.cross(v(0.3, 0.2, 1.0)).unit();
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.7, 9) {
            let d = u * (a0 + t).cos() + vv * (a0 + t).sin() + rng.normal3(0.0, 1.0) * 0.13;
            if let Some(p) = f.surface_point(bcc, d, 14.0) {
                pts.push(p);
            }
        }
        f.sub(
            Tube::new(
                &pts,
                &linspace(0.0, 1.0, pts.len()).map(|t| interp(t, &[0.0, 0.5, 1.0], &[0.12, 0.34, 0.12])).collect::<Vec<_>>(),
                false,
            ),
            0.08,
        );
    }
    let mut grip = Pair([(); 2].map(|_| (V3::default(), V3::default(), Vec::new())));
    for sx in [-1.0, 1.0] {
        let d0 = v(sx * 0.86, -0.06, -0.5).unit();
        let p = f.surface_point(bcc, d0, 14.0).ok_or("no skin where p belongs")?;
        grip[sx] = (d0, p, Vec::new());
        for j in 0..4 {
            // finger paths: up over the side of the stone, fanned front to back
            let yy = -0.33 + 0.2 * j as f64;
            let mut path = Vec::new();
            for t in [0.12, 0.3, 0.48, 0.66 - 0.05 * (j as f64 - 1.4).abs()] {
                let q =
                    f.surface_point(bcc, d0 + v(0.0, yy * (0.8 + 0.5 * t), 1.25 * t), 14.0).ok_or("no skin under a finger")?;
                path.push(q + (q - bcc).unit() * 0.42);
            }
            grip[sx].2.push(path);
        }
        let mut path = Vec::new();
        for t in [0.0, 0.5, 1.0] {
            // thumb: forward under the front
            let q = f
                .surface_point(bcc, d0 + v(-sx * 0.22 * t, -0.3 - 0.34 * t, 0.02 + 0.05 * t), 14.0)
                .ok_or("no skin where q belongs")?;
            path.push(q + (q - bcc).unit() * 0.42);
        }
        grip[sx].2.push(path);
    }
    let pose = Pose {
        scale: 1.5,
        pelvis: v(0.0, 1.6, zz(22.0)),
        pelvis_rot: v(3.0, 0.0, -8.0),
        chest_rot: v(-7.0, 0.0, 6.0),
        head_rot: v(14.0, 0.0, 4.0),
        head_scale: 1.06,
        span_mul: 1.12,
        arm_mul: 1.17,
        leg_mul: 1.04,
        torso_mul: 1.03,
        ankle: Sides(v(-9.2, 6.6, zz(2.5)), v(8.0, -6.4, zz(2.5))),
        knee_pole: Sides(v(-0.55, -1.0, 0.0), v(0.45, -1.0, 0.2)),
        toe: Sides(v(-0.6, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(grip[-1.0].1 + grip[-1.0].0, grip[1.0].1 + grip[1.0].0),
        elbow_pole: Sides(v(-1.0, -0.35, 0.0), v(1.0, -0.35, 0.0)),
        ..Pose::default()
    };
    let mut jt = pose.solve();
    let (s, hs, rc, rp, rh) = (jt.s, jt.hs, jt.rc, jt.rp, jt.rh);
    for sx in [-1.0, 1.0] {
        // the shoulders ride up and in with the raised arms
        let sh = jt.sh[sx] + rc * (v(-sx * 0.1, 0.0, 0.75) * s);
        let (el, hand) = two_bone(sh, pose.hand[sx], 5.4 * s * 1.13, 5.4 * s * 1.13, pose.elbow_pole[sx]);
        let side = usize::from(sx > 0.0);
        for (joint, at) in
            [(&mut jt.sh, sh), (&mut jt.elbow, el), (&mut jt.wrist, el + (hand - el) * (4.6 / 5.4)), (&mut jt.hand, hand)]
        {
            *[&mut joint.0, &mut joint.1][side] = at;
        }
    }
    let pc = |q: V3| jt.chest + rc * (q * s);
    let pp = |q: V3| jt.pelvis + rp * (q * s);
    let ppp = |q: V3| jt.head + rh * (q * hs);
    let ee = |q: V3, r: V3, mm: Option<M3>| Ellipsoid(ppp(q), r * hs, mm.map_or(rh, |mm| rh * mm));
    let ec = |q: V3, r: V3, mm: Option<M3>| Ellipsoid(pc(q), r * s, mm.map_or(rc, |mm| rc * mm));
    // body, in its own field so that relief and blends never touch the boulder
    let mut b = f.like();
    let mut o = Vec::new();
    o.extend(pose::torso(&jt, 0.1, 1.16));
    for sx in [-1.0, 1.0] {
        o.extend(pose::leg(&jt, sx, 1.1));
    }
    for sx in [-1.0, 1.0] {
        o.push(add(ec(v(sx * 1.55, -1.75, 1.15), v(1.6, 0.85, 1.15), Some(rot(0.0, sx * 14.0, 0.0))), 0.35)); // pectorals
        o.push(add(ec(v(sx * 2.75, 0.35, 0.3), v(1.2, 1.6, 2.7), Some(rot(0.0, sx * 12.0, 0.0))), 0.45)); // lats
        o.push(add(ec(v(sx * 1.9, 1.75, 1.35), v(1.35, 0.7, 1.4), Some(rot(0.0, -sx * 18.0, 0.0))), 0.35)); // shoulder blades
        o.push(add(
            Tube::new(
                &[pc(v(sx * 0.6, 1.95, 1.8)), pc(v(sx * 0.62, 2.05, -0.6)), pp(v(sx * 0.7, 1.9, 2.8)), pp(v(sx * 0.8, 1.9, 0.8))],
                &[0.85, 0.95, 0.9, 0.7],
                false,
            ),
            0.35,
        ));
        // collar bones
        o.push(add(Cone(pc(v(sx * 0.35, -1.6, 2.65)), jt.sh[sx] + rc * v(-sx * 0.8, -1.2, -0.4), 0.36 * s, 0.42 * s), 0.4));
        for (i, [z, w]) in [[-1.0, 0.72], [-2.0, 0.7], [-3.0, 0.66]].into_iter().enumerate() {
            // stomach
            o.push(add(ec(v(sx * 0.72, -1.95 + 0.17 * i as f64, z - 0.15), v(w, 0.55, 0.52), None), 0.2));
        }
        for i in 0..4 {
            // ribs and serratus
            o.push(add(
                Tube::new(
                    &[
                        pc(v(sx * (2.75 - 0.12 * i as f64), -0.5, -0.2 - 0.75 * i as f64)),
                        pc(v(sx * (2.3 - 0.14 * i as f64), -1.5, -0.65 - 0.75 * i as f64)),
                    ],
                    &[0.42, 0.3],
                    false,
                ),
                0.25,
            ));
        }
        o.push(add(Ellipsoid(pp(v(sx * 2.3, -0.7, 1.9)), v(0.7, 1.1, 1.2) * s, rp), 0.4));
        // neck cords
        o.push(add(Cone(ppp(v(sx * 1.35, 0.1, -1.6)), pc(v(sx * 0.35, -1.45, 2.7)), 0.5, 0.45), 0.3));
    }
    for sx in [-1.0, 1.0] {
        o.extend(pose::arm(&jt, sx, 1.16, false));
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        let ax = (el - sh).unit();
        let fr = ax.cross((wr - el).unit()).cross(ax).unit();
        let mm = M3([fr.cross(ax), fr, ax]);
        let ln = (el - sh).len();
        o.push(add(Ellipsoid(sh + ax * ln * 0.54 + fr * 0.75, v(1.55, 1.45, 2.8), mm), 0.2)); // biceps
        for w in [-0.6, 0.6] {
            o.push(add(Ellipsoid(sh + ax * ln * 0.5 - fr * 0.85 + mm.0[0] * w, v(1.2, 1.2, 2.9), mm), 0.2));
        }
        for w in [-1.0_f64, 0.0, 1.0] {
            // deltoid in three heads
            o.push(add(Ellipsoid(sh + ax * 1.0 + mm.0[0] * w * 0.9 - fr * 0.15 * (1.0 - w.abs()), v(1.15, 1.9, 2.7), mm), 0.18));
        }
        o.push(add(Sphere(el - fr * 0.45, 1.0), 0.3));
        let fa = (wr - el).unit();
        let mf = M3([fr.cross(fa).unit(), (fr - fa * fr.dot(fa)).unit(), fa]);
        for w in [-0.7, 0.7] {
            o.push(add(Ellipsoid(el + fa * 2.7 + mf.0[0] * w, v(1.15, 1.5, 2.7), mf), 0.22));
        }
        // legs: quadriceps, kneecap, shin
        let (hp, kn, an) = (jt.hip[sx], jt.knee[sx], jt.ankle[sx]);
        let tt = (kn - hp).unit();
        let kf = v(jt.toe[sx][0], jt.toe[sx][1], 0.0).unit();
        let kf = (kf - tt * kf.dot(tt)).unit();
        let mt = M3([kf.cross(tt), kf, tt]);
        let tl = (kn - hp).len();
        for w in [-1.0, 1.0] {
            o.push(add(Ellipsoid(kn - tt * 3.0 + mt.0[0] * w * 0.95 + kf * 0.65, v(0.95, 0.95, 2.3), mt), 0.25));
        }
        o.push(add(Ellipsoid(hp + tt * tl * 0.55 + kf * 1.25, v(1.0, 0.9, 3.4), mt), 0.25));
        o.push(add(Ellipsoid(kn + kf * 1.05, v(0.95, 0.6, 1.1), mt), 0.2));
        let cc = (an - kn).unit();
        let kf = (kf - cc * kf.dot(cc)).unit();
        let ms = M3([kf.cross(cc), kf, cc]);
        for w in [-0.6, 0.6] {
            o.push(add(Ellipsoid(kn + cc * 3.4 - kf * 0.75 + ms.0[0] * w, v(0.95, 1.05, 2.8), ms), 0.22));
        }
        o.push(add(Cone(kn + cc * 1.2 + kf * 0.85, an + kf * 0.55, 0.55, 0.45), 0.3));
        let (bf, bd) = human::bare_foot_ops(cfg, an, jt.toe[sx], gg - 0.1, 1.28 * s, 1.0);
        o.extend(bf);
        o.extend(bd);
    }
    b.apply_ops(&o);
    // hands: palm, then fingers along the stone
    let mut ho = Vec::new();
    for sx in [-1.0, 1.0] {
        let (d0, p, paths) = grip[sx].clone();
        let c = p + d0 * 0.75;
        let wr = jt.wrist[sx];
        ho.push(add(Cone(wr, c - UP * 0.2, 1.05, 1.0), 0.4));
        ho.push(add(
            Ellipsoid(
                c + UP * 0.35,
                v(0.8, 1.75, 1.6),
                M3([d0, d0.cross(v(0.0, 1.0, 0.0)).unit().cross(d0), d0.cross(v(0.0, 1.0, 0.0)).unit()]),
            ),
            0.35,
        ));
        for (j, path) in paths.into_iter().enumerate() {
            let base = c + v(0.0, if j < 4 { -1.15 + 0.78 * j as f64 } else { -1.1 }, if j < 4 { 0.8 } else { -0.3 });
            let rrr = if j < 4 { 0.6 } else { 0.68 };
            let n = 3 * path.len();
            ho.push(add(
                Tube::new(
                    &spline(&[&[base], &path[..]].concat(), 3),
                    &linspace(rrr + 0.05, rrr - 0.08, n + 1).collect::<Vec<_>>(),
                    false,
                ),
                0.12,
            ));
            if j < 4 {
                ho.push(add(Sphere(path[1], rrr + 0.08), 0.08)); // knuckle
            }
        }
    }
    b.apply_ops(&ho);
    // fissured skin: shallow grooves along the borders of 3D cells, broken up by noise
    let cells = Cells::new(v(-26.0, -26.0, hh - 4.0), v(27.0, 27.0, hh + 66.0), &mut rng);
    b.map(|p, d| {
        if d.abs() >= 0.8 {
            return d;
        }
        let q = p * 0.7;
        let gap = cells.gap(p + v(nz.at(q), nz.at(q + v(9.0, 0.0, 0.0)), nz.at(q + v(18.0, 0.0, 0.0))) * 0.5);
        let keep = ((nz.at(p * 0.28) + 0.18) / 0.25).clamp(0.0, 1.0)
            * (((p - jt.head).len() - 5.4) / 1.5).clamp(0.0, 1.0) // face kept clear
            * (p[2] - zz(3.4)).clamp(0.0, 1.0)
            * (zz(47.0) - p[2]).clamp(0.0, 1.0);
        let groove = (1.0 - gap / cfg.pick(0.42, 0.6)).clamp(0.0, 1.0);
        d + 0.3 * groove * keep + 0.05 * nz.at(p * 1.3)
    });
    for sx in [-1.0, 1.0] {
        // carved rings round the upper arms and shins
        for (aa, e, ts, rrr) in [(jt.sh[sx], jt.elbow[sx], [0.66, 0.76], 0.2), (jt.knee[sx], jt.ankle[sx], [0.5, 0.6], 0.2)] {
            let ax = (e - aa).unit();
            let e1 = ax.cross(v(0.2, 1.0, 0.1)).unit();
            let e2 = ax.cross(e1);
            for t in ts.iter().copied() {
                let pts = linspace(0.0, 2.0 * PI, 25)
                    .map(|q| b.surface_point(aa + (e - aa) * t, e1 * q.cos() + e2 * q.sin(), 3.2))
                    .collect::<Vec<_>>();
                let pts = pts.into_iter().flatten().collect::<Vec<_>>();
                b.sub(Tube::new(&pts, &vec![rrr; pts.len()], false), 0.08);
            }
        }
    }
    f.merge(&b);
    // head: long, bald, heavy-browed
    f.apply_ops(&vec![
        add(ee(v(0.0, 0.25, 0.35), v(1.8, 2.2, 2.35), None), 0.3),
        add(ee(v(0.0, -0.75, -1.35), v(1.5, 1.4, 1.75), None), 0.6),
        add(ee(v(0.0, -1.75, 0.62), v(1.62, 0.6, 0.42), None), 0.25),
        add(Cuboid(ppp(v(0.0, -1.75, -2.75)), v(0.92, 0.6, 0.62) * hs, 0.4 * hs, rh), 0.35),
    ]);
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 1.18, -1.5, -0.5), v(0.55, 0.6, 0.34), Some(rot(0.0, sx * 18.0, 0.0))), 0.4); // cheekbones
        f.sub(ee(v(sx * 1.42, -1.35, -1.55), v(0.42, 0.7, 0.62), None), 0.35); // hollow cheeks
        f.add(ee(v(sx * 1.2, -0.45, -2.1), v(0.36, 0.85, 0.5), None), 0.5); // jaw angle
        f.sub(ee(v(sx * 0.74, -2.28, 0.05), v(0.5, 0.5, 0.33), None), 0.12);
        f.add(Sphere(ppp(v(sx * 0.72, -1.8, 0.0)), 0.34 * hs), 0.03);
        f.add(ee(v(sx * 0.72, -2.0, -0.28), v(0.46, 0.2, 0.12), None), 0.07);
        f.add(
            Tube::new(
                &spline(&[ppp(v(sx * 0.22, -2.25, 0.52)), ppp(v(sx * 0.85, -2.22, 0.76)), ppp(v(sx * 1.5, -1.68, 0.8))], 4),
                &linspace(0.48, 0.34, 9).collect::<Vec<_>>(),
                false,
            ),
            0.3,
        );
        f.add(ee(v(sx * 1.95, 0.3, -0.35), v(0.34, 0.62, 0.95), Some(rot(-12.0, 0.0, -sx * 20.0))), 0.12); // ears
        f.sub(Sphere(ppp(v(sx * 2.3, 0.12, -0.3)), 0.32 * hs), 0.08);
        // folds from the nose
        f.add(
            Tube::new(
                &spline(&[ppp(v(sx * 0.5, -2.32, -0.72)), ppp(v(sx * 0.98, -2.05, -1.2)), ppp(v(sx * 1.1, -1.75, -1.95))], 3),
                &vec![0.22; 7],
                false,
            ),
            0.3,
        );
    }
    f.add(Cone(ppp(v(0.0, -2.0, 0.35)), ppp(v(0.06, -2.62, -0.62)), 0.34 * hs, 0.46 * hs), 0.15);
    for sx in [-1.0, 1.0] {
        f.add(Sphere(ppp(v(sx * 0.46, -2.28, -0.72)), 0.32 * hs), 0.1);
    }
    f.sub(ee(v(0.0, -2.3, -1.62), v(0.82, 0.55, 0.36), None), 0.08); // bared teeth in an open grimace
    f.add(ee(v(0.0, -1.75, -1.62), v(0.78, 0.42, 0.5), None), 0.03);
    if !fdm {
        for i in -2..3 {
            f.sub(Cone(ppp(v(0.27 * i as f64, -2.2, -1.25)), ppp(v(0.27 * i as f64, -2.2, -2.0)), 0.09, 0.09), 0.03);
        }
        f.sub(Cone(ppp(v(-0.75, -2.2, -1.62)), ppp(v(0.75, -2.2, -1.62)), 0.1, 0.1), 0.03);
    }
    f.add(
        Tube::new(
            &[ppp(v(-0.85, -1.95, -1.5)), ppp(v(-0.4, -2.2, -1.22)), ppp(v(0.4, -2.2, -1.22)), ppp(v(0.85, -1.95, -1.5))],
            &vec![0.28; 4],
            false,
        ),
        0.08,
    );
    f.add(
        Tube::new(
            &[ppp(v(-0.85, -1.95, -1.75)), ppp(v(-0.4, -2.18, -2.06)), ppp(v(0.4, -2.18, -2.06)), ppp(v(0.85, -1.95, -1.75))],
            &vec![0.32; 4],
            false,
        ),
        0.08,
    );
    for z in [1.15_f64, 1.55] {
        // furrows in the forehead
        f.sub(
            Tube::new(
                &linspace(-0.9, 0.9, 7)
                    .map(|x| {
                        ppp(v(
                            x,
                            -(1.0 - (x / 1.8).powi(2) - ((z - 0.35) / 2.35).powi(2)).max(0.1).sqrt() * 2.2 + 0.2,
                            z + 0.1 * x.abs(),
                        ))
                    })
                    .collect::<Vec<_>>(),
                &vec![0.13; 7],
                false,
            ),
            0.08,
        );
    }
    let head_top = ppp(v(0.0, 0.25, 2.7))[2] - hh;
    // kilt: hide lappets under a rope belt
    let zb = pp(v(0.0, 0.0, 0.9));
    for k in 0..12 {
        let a = (-8.0 - 180.0 + 360.0 * (k as f64 + 0.5) / 12.0).to_radians();
        let d = v(a.sin(), -a.cos(), 0.0);
        let Some(p) = f.surface_point(zb, d, 8.0) else { continue };
        let side = d.cross(UP);
        let mut lean: f64 = 0.3;
        for sx in [-1.0, 1.0] {
            // follow the slope of the thigh under it
            let tt = jt.knee[sx] - jt.hip[sx];
            let kd = v(tt[0], tt[1], 0.0);
            lean = lean.max(0.3 + 0.72 * kd.len() / tt[2].abs() * d.dot(kd.unit()).max(0.0).powf(1.5));
        }
        f.add(
            ghoul::flap(
                p - d * 0.35,
                side,
                d,
                (7.4 + rng.uniform(-0.7, 0.9), 1.6, 2.35),
                cfg.pick(1.15, 1.45) * 1.0_f64.hypot(lean),
                (0.25, 1.5),
                seed + k,
                ghoul::Hang { lean: lean, jag: cfg.pick(0.5, 0.25), ..Default::default() },
            ),
            0.22,
        );
    }
    let bc = pp(v(0.0, 0.0, 1.0));
    let mut ring = Vec::new();
    for a in linspace(0.0, 2.0 * PI, 72 + 1).take(72) {
        let d = rp * v(a.sin(), -a.cos(), 0.0);
        let ts = arange(0.0, 8.0, h * 0.5).collect::<Vec<_>>();
        let out = ts.windows(2).find(|t| f.sample(bc + d * t[0]) < 0.0 && f.sample(bc + d * t[1]) >= 0.0);
        ring.push(bc + d * (out.map_or(5.0, |t| t[0].min(5.6))));
    }
    let ring = smooth_loop(&ring, 2); // even out the run over the hips
    let nn = ring.len();
    for ph in 0..3 {
        // three-strand rope
        let mut pts = Vec::new();
        for i in 0..nn + 1 {
            let q = ring[i % nn];
            let out = (q - bc).unit();
            let www = 2.0 * PI * (14.0 * i as f64 / nn as f64 + ph as f64 / 3.0);
            pts.push(q + out * (0.2 + 0.46 * www.cos()) + UP * 0.46 * www.sin());
        }
        f.add(Tube::new(&pts, &vec![0.52; pts.len()], false), 0.04);
    }
    let fw = (rp * v(0.0, -1.0, 0.0)).unit();
    let bp = ring[0] + fw * 0.8;
    f.add(Displace(Cuboid(bp, v(1.7, 0.95, 1.2), 0.5, rp), crag, 0.25), 0.06); // toggle stone
    f.sub(Ring(bp + fw * 0.95, fw.unit(), 0.62, 0.17), 0.05);
    for [sg, ln] in [[-1.0, 5.4], [1.0, 4.4]] {
        // rope ends, lying on the kilt
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 7) {
            let q = bp + v(sg * (0.7 + 0.5 * t), 3.0, -0.6 - ln * t);
            let hit = f.surface_point(q, v(0.0, -1.0, 0.0), 8.0);
            pts.push(hit.map_or(q, |hit| hit) + v(0.0, -0.1, 0.0));
        }
        f.add(Tube::new(&pts, &[vec![0.5; 6], vec![0.55]].concat(), false), 0.06);
        f.add(Sphere(pts[pts.len() - 1], 0.85), 0.08);
    }
    // pebble necklace, lying on the chest
    for j in 0..13 {
        let u = -1.0 + 2.0 * j as f64 / 12.0;
        let d = rc * v(1.25 * u, -1.0 + 0.55 * u * u, 0.28 + 0.75 * u * u - 0.55).unit();
        let Some(p) = f.surface_point(pc(v(0.9 * u, -0.2, 2.3)), d, 7.0) else { continue };
        let big = 1.0 - 0.45 * u.abs();
        let mm = M3([UP.cross(d).unit(), d, d.cross(UP.cross(d).unit())]);
        f.add(Ellipsoid(p + d * 0.12, v(0.62 + 0.1 * big, 0.6, 0.62 + (if j % 2 == 0 { 0.75 * big } else { 0.0 })), mm), 0.05);
    }
    // standing stone at his right rear, carved
    let sc = v(-14.2, 13.2, zz(0.0));
    let ms = rot(-4.0, -5.0, 22.0);
    let ns = vec![
        v(1.0, 0.0, 0.09),
        v(-1.0, 0.0, 0.12),
        v(0.0, 1.0, 0.08),
        v(0.0, -1.0, 0.05),
        v(0.75, 0.0, 1.0),
        v(-0.45, 0.1, 1.0),
        v(0.1, -0.7, 0.9),
        v(0.9, 0.9, 0.2),
        v(-0.9, 0.9, 0.15),
    ];
    let ds = vec![4.0, 3.7, 2.3, 2.2, 15.6, 17.0, 14.8, 4.5, 4.4];
    f.add(
        Displace(
            Facets(
                sc,
                ns.iter().copied().map(|n| ms * n).collect::<Vec<_>>().into_iter().zip(ds).map(|(n, d)| (n.unit(), d)).collect(),
                19.0,
            ),
            crag,
            0.25,
        ),
        0.1,
    );
    let fd = ms * v(0.0, -1.0, 0.0);
    let carve = |f: &mut Field, uv: &[[f64; 2]], rrr: f64| {
        let mut pts = Vec::new();
        for &[uu, vvv] in uv {
            if let Some(q) = f.surface_point(sc + ms * v(uu, 0.6, vvv), fd, 4.0) {
                pts.push(q);
            }
        }
        if pts.len() > 1 {
            f.sub(Tube::new(&pts, &vec![rrr; pts.len()], false), 0.06);
        }
    };
    for [cu, cv, rm, sg] in [[-0.2, 11.6, 2.1, 1.0], [0.1, 6.9, 1.8, -1.0]] {
        carve(
            &mut f,
            &linspace(0.08, 1.0, 40)
                .map(|t| [cu + sg * rm * t * (2.0 * PI * 2.1 * t).cos(), cv + rm * t * (2.0 * PI * 2.1 * t).sin()])
                .collect::<Vec<_>>(),
            0.26,
        );
    }
    for v0 in [2.6, 3.7] {
        carve(
            &mut f,
            &(0..13).map(|i| [-2.4 + 0.4 * i as f64, v0 + 0.7 * ((i % 4) as f64 - 2.0).abs() / 2.0]).collect::<Vec<_>>(),
            0.24,
        );
    }
    // stalagmites, cairn, shards of the first throw
    for [x, y, rrr, zt] in [
        [16.8, 9.2, 2.5, 13.0],
        [19.6, 5.4, 1.9, 7.6],
        [13.4, 12.6, 2.0, 8.4],
        [17.0, 13.0, 1.6, 5.2],
        [-20.6, 3.6, 1.7, 5.4],
        [4.0, 19.8, 1.8, 5.0],
    ] {
        let nn = 14;
        let t = linspace(0.0, 1.0, nn).collect::<Vec<_>>();
        let rrrr = t
            .iter()
            .map(|&t| rrr * (1.0 - t).powf(0.8) * (1.0 + 0.1 * (t * 17.0 + x).sin()) + cfg.pick(0.45, 0.6))
            .collect::<Vec<_>>();
        let lean = rng.uniforms(-0.5, 0.5, 2);
        let pts = t.iter().copied().map(|q| v(x + lean[0] * q, y + lean[1] * q, gg - 0.4 + zt * q)).collect::<Vec<_>>();
        f.add(Displace(Tube::new(&pts, &rrrr, true), crag, 0.25), 0.35);
        f.add(Ellipsoid(v(x, y, gg - 0.2), v(rrr * 1.7, rrr * 1.6, 0.9), M3::ID), 0.8);
    }
    let mut zc = gg - 0.2;
    for (i, [rx, rz]) in [[3.1, 1.35], [2.4, 1.1], [1.8, 0.95], [1.15, 0.8]].into_iter().enumerate() {
        let off = rng.uniforms(-0.3, 0.3, 2);
        f.add(
            Displace(
                Ellipsoid(
                    v(-15.6 + off[0], -8.6 + off[1], zc + rz * 0.85),
                    v(rx, rx * 0.85, rz),
                    rot(rng.uniform(-6.0, 6.0), rng.uniform(-6.0, 6.0), 50.0 * i as f64),
                ),
                crag,
                0.25,
            ),
            0.12,
        );
        zc += rz * 1.62;
    }
    for (x, y, rrr) in [
        (15.4, -11.4, 2.9),
        (18.6, -7.2, 1.7),
        (4.6, -19.6, 1.5),
        (-7.5, 17.6, 1.9),
        (18.8, -1.4, 1.5),
        (-19.8, -3.4, 1.5),
        (-8.6, -12.6, 2.0),
    ] {
        f.add(Displace(rock(v(x, y, gg + rrr * 0.35), v(rrr * 1.15, rrr, rrr * 0.85), &mut rng, 12), crag, 0.25), 0.12);
    }
    // for scale: a dented helmet and a round shield, half under the shards
    let hc = v(-0.8, -18.0, gg + 1.3);
    let mh = rot(24.0, 14.0, 30.0);
    f.add(Ellipsoid(hc, v(1.95, 2.2, 2.15), mh), 0.08);
    f.add(
        Tube::new(
            &linspace(0.0, 2.0 * PI, 25).map(|a| hc + mh * v(2.15 * a.sin(), -2.4 * a.cos(), -0.35)).collect::<Vec<_>>(),
            &vec![0.42; 25],
            false,
        ),
        0.05,
    );
    f.add(
        Tube::new(
            &linspace(-0.1, PI + 0.1, 15).map(|a| hc + mh * v(0.0, -2.25 * a.cos(), 2.2 * a.sin())).collect::<Vec<_>>(),
            &vec![0.42; 15],
            false,
        ),
        0.06,
    );
    f.sub(Sphere(hc + mh * v(-1.7, -1.2, 1.6), 0.9), 0.25);
    let sc2 = v(-9.0, -15.2, gg + 2.0);
    let m2 = rot(32.0, -16.0, 0.0);
    f.add(Func(|p: V3| disc(p, sc2, m2, 4.0, cfg.pick(0.5, 0.62)), sc2 - V3::splat(5.0), sc2 + V3::splat(5.0)), 0.0);
    let sn = m2 * UP;
    f.add(
        Tube::new(
            &linspace(0.0, 2.0 * PI, 33).map(|a| sc2 + m2 * v(4.0 * a.sin(), 4.0 * a.cos(), -0.3)).collect::<Vec<_>>(),
            &vec![0.58; 33],
            false,
        ),
        0.05,
    );
    f.add(Ellipsoid(sc2 + sn * 0.35, v(1.2, 1.2, 0.95), m2), 0.06);
    // cave floor: low ledges, thickest under the feet and the stones
    let n2 = Noise2::new(6.0, seed + 5);
    let floor = |p: V3| {
        let vv = n2.at(p[0], p[1])
            + 0.7 * (-((p[0] + 14.0).powi(2) + (p[1] - 12.0).powi(2)) / 50.0).exp()
            + 0.6 * (-((p[0] - 16.0).powi(2) + (p[1] - 9.0).powi(2)) / 50.0).exp();
        let st = 0.55 * ((vv - 0.1) / 0.09).clamp(0.0, 1.0) + 0.55 * ((vv - 0.6) / 0.09).clamp(0.0, 1.0);
        let rrr = (p[0] * p[0] + p[1] * p[1]).sqrt();
        (p[2] - (gg - 0.35 + st - 2.0 * ((rrr - r_top + 2.6) / 2.2).clamp(0.0, 1.0).powi(2))) * 0.6
    };
    f.add(Displace(Func(floor, v(-rr, -rr, hh - 0.6), v(rr, rr, hh + 2.0)), |p: V3| 0.7 * crag(p), 0.2), 0.25);
    // clip to the base
    f.floor(hh - 0.6);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.3) - 0.6 * ((p[2] - zz(6.0)) / 6.0).clamp(0.0, 1.0)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = grounded(f.to_solid()?, 0.5, hh);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}
