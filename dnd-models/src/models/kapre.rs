//! Kapre, Large, 50 mm base: the cigar-smoking tree giant of Philippine folklore, a huge, dark, hairy man who
//! lives in balete (strangler fig), acacia and mango trees. He sits up there in the evening with an enormous cigar,
//! and people passing below see its glow and smell the smoke; he plays tricks on travellers and makes them lose
//! their way in the woods, but may also befriend someone or follow a woman he loves for all her life. Here he sits
//! at his ease on a root of his balete with his back against the trunk, one foot drawn up, one hand on his knee,
//! drawing on the cigar, while the traveller he has just scared off has left a hat and a knife at his feet.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::common::grounded;
use crate::kits::fur::{LockFur, fur_pass};
use crate::kits::pose::{Pose, Sides};
use crate::kits::undead::spline;
use crate::kits::{claws, ghoul, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const TRUNK: [f64; 2] = [-1.0, 14.0];
/// Broad bare foot: heel, arched instep, ball and five toes. ground: Z of the sole.
fn bare_foot(ops: &mut Vec<Op>, ankle: V3, fwd: V3, ground: f64, s: f64) {
    let fw = v(fwd[0], fwd[1], 0.0).unit();
    let sd = v(-fw[1], fw[0], 0.0);
    let mm = M3([sd, fw, v(0.0, 0.0, 1.0)]);
    let c = v(ankle[0], ankle[1], ground);
    let up = v(0.0, 0.0, 1.0);
    ops.push(add(Ellipsoid(c - fw * 0.5 * s + up * 0.65 * s, v(0.9, 1.0, 0.85) * s, mm), 0.5));
    ops.push(add(Cone(ankle, c + fw * 2.2 * s + up * 0.6 * s, 0.85 * s, 0.6 * s), 0.5));
    ops.push(add(Ellipsoid(c + fw * 2.2 * s + up * 0.5 * s, v(1.25, 1.1, 0.55) * s, mm), 0.4));
    let inner = -1.0_f64.copysign(ankle[0]) * 1.0_f64.copysign(sd[0]); // big toe on the inner side
    for (i, [w, l]) in [[0.42, 1.0], [0.33, 1.02], [0.31, 0.92], [0.29, 0.78], [0.27, 0.6]].into_iter().enumerate() {
        let x = inner * (0.92 - 0.47 * i as f64) * s;
        let a = c + fw * 2.8 * s + sd * x + up * 0.45 * s;
        let b = a + fw * l * s + sd * x * 0.12 - up * (0.45 - w) * s;
        ops.push(add(Cone(a, b, w * s, w * s * 1.05), 0.12));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1731;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.172);
    let zz = |z: f64| hh + z;
    let gg = hh + 0.15;
    let mut rng = Rng::new(seed);
    let nz = Noise3::new(1.0, seed);
    let up = v(0.0, 0.0, 1.0);
    let mut pose = Pose {
        scale: 1.72,
        pelvis: v(0.0, 3.6, zz(10.6)),
        pelvis_rot: v(-12.0, 0.0, 0.0),
        chest_rot: v(14.0, 0.0, -3.0),
        head_rot: v(8.0, 0.0, -8.0),
        head_scale: 1.12,
        span_mul: 1.1,
        arm_mul: 1.12,
        leg_mul: 0.92,
        ankle: Sides(v(-7.4, -6.2, zz(4.9)), v(6.0, -9.4, zz(2.0))),
        knee_pole: Sides(v(-0.42, -0.6, 1.0), v(0.35, -0.8, 1.0)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        hand: Sides(v(-4.6, -6.4, zz(27.4)), v(8.6, -6.0, zz(17.5))),
        elbow_pole: Sides(v(-1.0, -0.2, -0.8), v(1.0, 0.5, -0.3)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let kn = jt.knee[1.0]; // the left hand lies on the left knee
    pose.hand.1 = kn + v(0.5, 0.6, 2.7);
    let jt = pose.solve();
    let (s, hs, rc, rp, rh) = (jt.s, jt.hs, jt.rc, jt.rp, jt.rh);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let pp = |q: V3| jt.pelvis + rp * (q * s);
    let ppp = |q: V3| jt.head + rh * (q * hs);
    let ee = |q: V3, r: V3, mm: Option<M3>| Ellipsoid(ppp(q), r * hs, mm.map_or(rh, |mm| rh * mm));
    let mut f = Field::new(v(-rr - 0.5, -rr - 0.5, hh - 0.7), v(rr + 0.5, rr + 0.5, zz(45.0)), h);
    let mut ops = pose::torso(&jt, 1.3, 1.2);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.3, false));
        ops.extend(pose::leg(&jt, sx, 1.24));
    }
    // skull, jaw, bull neck
    ops.push(add(ee(v(0.0, 0.2, 0.1), v(1.95, 2.2, 2.2), None), 0.6));
    ops.push(add(ee(v(0.0, -0.75, -1.15), v(1.7, 1.5, 1.6), None), 0.8));
    ops.push(add(Ellipsoid(pc(v(0.0, 1.0, 2.7)), v(2.6, 1.6, 1.6) * s, rc), 1.0));
    f.apply_ops(&ops);
    // the coat: locks lying down the trunk and along each limb
    let mut regs = vec![LockFur::new(
        cfg,
        vec![(pp(v(0.0, 0.0, 0.0)), pc(v(0.0, 0.0, 1.5)), 5.6 * s)],
        v(0.0, 0.0, -1.0),
        1.35,
        3.2,
        0.5,
        seed,
    )];
    for (i, sx) in [-1.0, 1.0].into_iter().enumerate() {
        for (j, (aa, bb, r)) in [
            (jt.sh[sx], jt.elbow[sx], 1.9),
            (jt.elbow[sx], jt.wrist[sx], 1.6),
            (jt.hip[sx], jt.knee[sx], 2.4),
            (jt.knee[sx], jt.ankle[sx], 1.9),
        ]
        .into_iter()
        .enumerate()
        {
            regs.push(LockFur::new(
                cfg,
                vec![(aa, bb, r * s)],
                ((bb - aa).unit() - up * 0.35).unit(),
                1.2,
                2.9,
                0.48,
                seed + (7 + 4 * i + j) as u64,
            ));
        }
    }
    let mut quiet = vec![(ppp(v(0.0, -1.6, 0.6)), ppp(v(0.0, -1.8, -1.6)), 2.0 * hs)];
    quiet.extend([-1.0, 1.0].into_iter().map(|sx| (jt.wrist[sx], jt.hand[sx], 0.9 * s)).collect::<Vec<_>>());
    fur_pass(&mut f, &regs, &regs[0], &quiet, 1.0);
    let strand = |p: V3| 0.1 * nz.at(v(p[0] * 2.0, p[1] * 2.0, p[2] * 0.45));
    let lock = |f: &mut Field, p: V3, out: V3, fall: V3, ln: f64, r: f64, k: f64| {
        let q = p + out * 0.2 + fall * ln * 0.45;
        let qq = spline(&[p - out * 0.5, p + out * 0.3, q, p - out * 0.05 + fall * ln], 3);
        f.add(
            Displace(
                Tube::new(
                    &qq,
                    &linspace(0.0, 1.0, qq.len())
                        .map(|t| interp(t, &[0.0, 0.4, 1.0], &[r * 0.8, r, cfg.pick(0.26, 0.5)]))
                        .collect::<Vec<_>>(),
                    false,
                ),
                strand,
                0.12,
            ),
            k,
        );
    };
    let hair = Arc::new(Noise3::new(1.0, seed)); // the same strands for the lists of locks
    let mut limb_locks = |f: &mut Field, aa: V3, bb: V3, n: usize, ln: f64, r: f64, lo: f64, hi: f64| {
        let ax = (bb - aa).unit();
        let mut roots = Vec::new(); // all found before any lock is added, so that no lock grows on another
        for i in 0..n {
            let mut d = rng.normal3(0.0, 1.0);
            d[2] = -d[2].abs() * 0.6;
            let d = (d - ax * d.dot(ax)).unit();
            if let Some(p) =
                f.surface_point(aa + (bb - aa) * (lo + (hi - lo) * (i as f64 + rng.uniform(0.0, 0.8)) / n as f64), d, 6.0)
            {
                roots.push((p, d));
            }
        }
        let mut locks = Vec::new(); // applied together: every blend gets its full window
        for (p, d) in roots {
            let under = (-d[2]).max(0.0);
            let fall = (ax - up * 0.75 * under * (1.0 - ax[2].abs()) + d * 0.12).unit();
            let ll = ln * rng.uniform(0.8, 1.25);
            let qq = spline(
                &[
                    p - d * r * 0.9 - fall * 0.4,
                    p - d * r * 0.45 + fall * ll * 0.35,
                    p - d * r * 0.1 + fall * ll * 0.7,
                    p + fall * ll,
                ],
                3,
            );
            let w = linspace(0.0, 1.0, qq.len())
                .map(|t| interp(t, &[0.0, 0.45, 1.0], &[r * 0.9, r, cfg.pick(0.2, 0.5)]))
                .collect::<Vec<_>>();
            let nz = hair.clone();
            let strand = move |p: V3| 0.1 * nz.at(v(p[0] * 2.0, p[1] * 2.0, p[2] * 0.45));
            locks.push(add(Displace(Tube::new(&qq, &w, true), strand, 0.12), 0.3));
        }
        f.apply_ops(&locks);
    };
    for sx in [-1.0, 1.0] {
        limb_locks(&mut f, jt.sh[sx], jt.elbow[sx], 16, 3.0, 0.7, 0.05, 0.95);
        limb_locks(&mut f, jt.elbow[sx], jt.wrist[sx], 16, 2.6, 0.62, 0.05, 0.68);
        limb_locks(&mut f, jt.hip[sx] * 0.6 + jt.knee[sx] * 0.4, jt.knee[sx], 8, 2.8, 0.7, 0.05, 0.8);
        limb_locks(&mut f, jt.knee[sx], jt.ankle[sx], 18, 2.8, 0.65, 0.1, 0.7);
    }
    for _ in 0..16 {
        // chest hair
        if let Some(p) = f.surface_point(pc(v(rng.uniform(-2.0, 2.0), 0.0, rng.uniform(-1.6, 1.8))), rc * v(0.0, -1.0, 0.0), 9.0)
        {
            lock(&mut f, p, v(0.0, -1.0, 0.0), v(rng.uniform(-0.3, 0.3), -0.12, -1.0).unit(), rng.uniform(1.8, 2.8), 0.5, 0.18);
        }
    }
    // face
    f.add(ee(v(0.0, -1.75, 0.62), v(1.5, 0.55, 0.42), None), 0.35); // heavy brow
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 1.0, -1.75, -0.55), v(0.62, 0.55, 0.42), None), 0.3); // cheekbones
        f.sub(ee(v(sx * 0.72, -2.3, 0.08), v(0.46, 0.5, 0.33), None), 0.15); // sockets
        f.add(Sphere(ppp(v(sx * 0.7, -1.85, 0.06)), 0.33 * hs), 0.03); // eyes
        for [dz, tilt] in [[0.27, 14.0], [-0.25, -6.0]] {
            // lids, the upper one slanting to the nose
            f.add(ee(v(sx * 0.7, -2.08, 0.06 + dz), v(0.48, 0.2, 0.13), Some(rot(0.0, -sx * tilt, 0.0))), 0.07);
        }
        f.add(ee(v(sx * 0.68, -2.22, 0.66), v(0.72, 0.26, 0.22), Some(rot(0.0, -sx * 16.0, 0.0))), 0.12); // bushy eyebrows
        // ears
        f.add(
            Ellipsoid(
                ppp(v(sx * 2.05, 0.15, -0.2)),
                v(cfg.pick(0.34, 0.42), 0.62, 0.95) * hs,
                rh * rot(0.0, sx * 12.0, -sx * 25.0),
            ),
            0.15,
        );
        f.sub(ee(v(sx * 2.4, -0.05, -0.15), v(0.26, 0.32, 0.55), None), 0.08);
    }
    f.add(Cone(ppp(v(0.0, -2.05, 0.25)), ppp(v(0.0, -2.6, -0.6)), 0.3 * hs, 0.46 * hs), 0.2); // broad flat nose
    for sx in [-1.0, 1.0] {
        f.add(Sphere(ppp(v(sx * 0.5, -2.35, -0.72)), 0.36 * hs), 0.14);
        f.sub(Sphere(ppp(v(sx * 0.3, -2.72, -0.95)), 0.17 * hs), 0.06);
    }
    f.add(ee(v(0.0, -2.1, -1.35), v(0.95, 0.42, 0.24), None), 0.12); // thick lips
    f.add(ee(v(0.0, -2.05, -1.82), v(0.85, 0.42, 0.26), None), 0.12);
    f.sub(
        Tube::new(
            &linspace(-0.9, 0.9, 7).map(|x| ppp(v(x, -2.55 + 0.25 * x * x, -1.58 - 0.1 * x * x))).collect::<Vec<_>>(),
            &vec![0.12 * hs; 7],
            false,
        ),
        0.06,
    );
    // the cigar, from the mouth through the right fist
    let (mouth, hand) = (ppp(v(-0.42, -2.0, -1.58)), jt.hand[-1.0]);
    let ca = (hand - mouth).unit();
    let end = hand + ca * 3.9;
    f.add(Tube::new(&[mouth, mouth + (hand - mouth) * 0.6, end], &[0.85, 1.1, 1.35], true), 0.03);
    let e1 = ca.cross(up).unit();
    let e2 = e1.cross(ca);
    let lll = (end - mouth).len();
    if !cfg.fdm {
        // the wrapper's spiral seam
        let mut qq = Vec::new();
        for t in linspace(0.05, 0.93, 90) {
            let a = 2.0 * PI * t * 5.0;
            qq.push(mouth + ca * t * lll + (e1 * a.cos() + e2 * a.sin()) * (0.86 + 0.48 * t));
        }
        f.sub(Tube::new(&qq, &vec![0.1; qq.len()], false), 0.04);
    }
    f.add(Ring(hand + ca * 2.2, ca.unit(), 1.18, 0.24), 0.05); // leaf band
    f.sub(Ring(end + ca * 0.25, ca.unit(), 1.36, 0.17), 0.05); // char line behind the ember
    for i in 0..9 {
        // crumbling ember
        let a = 2.0 * PI * i as f64 / 9.0;
        f.add(Sphere(end + ca * rng.uniform(0.6, 1.0) + (e1 * a.cos() + e2 * a.sin()) * 0.78, rng.uniform(0.42, 0.58)), 0.08);
    }
    let (mut fb, fd) = pose::fist(cfg, hand, ca, (hand - jt.elbow[-1.0]).unit() * 0.6 + v(-0.7, -0.5, 0.2), 1.72);
    fb.extend(fd);
    f.apply_ops(&fb);
    f.add(Cone(jt.wrist[-1.0], hand, 0.8 * s, 0.7 * s), 0.4);
    // mane and beard
    f.add(Displace(ee(v(0.0, 0.65, 0.65), v(2.08, 2.1, 2.1), None), strand, 0.12), 0.25);
    for layer in 0..3 {
        let n = 15;
        for j in 0..n {
            let a = (-118.0 + 236.0 * (j as f64 + 0.5 * (layer % 2) as f64) / (n as f64 - 1.0)).to_radians();
            if a.abs() > 122.0_f64.to_radians() {
                continue;
            }
            let (c, sn) = (a.cos(), a.sin());
            let zt = [2.4, 1.6, 0.6][layer];
            let wd = [0.9, 1.75, 2.15][layer];
            let (r1, r2) = (ppp(v(wd * sn, 0.5 + wd * c, zt)), ppp(v(2.25 * sn, 0.55 + 2.3 * c, zt - 1.7)));
            let out = v(r2[0] - jt.head[0], r2[1] - jt.head[1], 0.0).unit();
            let ln = rng.uniform(2.6, 4.4) + 1.0 * c.max(0.0);
            let r3 = r2 + out * rng.uniform(0.5, 1.3) - up * ln * 0.6 + V3(std::array::from_fn(|_| rng.uniform(-0.4, 0.4)));
            let r4 = r3 + out * rng.uniform(0.0, 1.1) - up * ln * 0.5 + V3(std::array::from_fn(|_| rng.uniform(-0.5, 0.5)));
            let qq = spline(&[ppp(v(0.5 * wd * sn, 0.4 + 0.5 * wd * c, zt + 0.25)), r1, r2, r3, r4], 4);
            f.add(
                Displace(
                    Tube::new(
                        &qq,
                        &linspace(0.0, 1.0, qq.len())
                            .map(|t| interp(t, &[0.0, 0.5, 1.0], &[0.5, 0.72, cfg.pick(0.28, 0.5)]))
                            .collect::<Vec<_>>(),
                        false,
                    ),
                    strand,
                    0.12,
                ),
                0.08,
            );
        }
    }
    for sx in [-1.0, 1.0] {
        // forelocks from a ragged parting, swept aside over the forehead
        for j in 0..6 {
            let x = 0.08 + 0.17 * j as f64;
            let qq = spline(
                &[
                    ppp(v(sx * 0.1, 0.7 - 0.25 * j as f64, 2.75 - 0.03 * j as f64)),
                    ppp(v(sx * (0.35 + x), -0.95 - 0.12 * (5.0 - j as f64), 2.05)),
                    ppp(v(sx * (0.75 + 1.05 * x), -1.55 + 0.6 * x, 1.45 - 0.1 * j as f64)),
                    ppp(v(sx * (1.35 + 0.75 * x), -1.35 + 0.8 * x, 0.55 - 0.18 * j as f64 + rng.uniform(-0.15, 0.15))),
                ],
                4,
            );
            f.add(
                Displace(
                    Tube::new(
                        &qq,
                        &linspace(0.0, 1.0, qq.len())
                            .map(|t| interp(t, &[0.0, 0.5, 1.0], &[0.55, 0.66, cfg.pick(0.28, 0.5)]))
                            .collect::<Vec<_>>(),
                        false,
                    ),
                    strand,
                    0.12,
                ),
                0.08,
            );
        }
    }
    for (row, (n, y0, z0, ln0)) in [(11, -1.25, -1.7, 2.2), (9, -1.75, -2.25, 3.4)].into_iter().enumerate() {
        // beard
        for j in 0..n {
            let u = -1.0 + 2.0 * j as f64 / (n as f64 - 1.0);
            let p = ppp(v(1.75 * u * (1.0 - 0.25 * row as f64), y0 + 0.95 * u * u, z0 + 0.75 * u * u));
            let d = rh * v(0.6 * u, -0.75 + 0.5 * u * u, -0.2).unit();
            let tip = p + d * 1.2 * hs * 0.6 - up * (ln0 * (1.1 - 0.5 * u.abs()) + rng.uniform(-0.3, 0.6))
                + v(rng.uniform(-0.3, 0.3), 0.0, 0.0);
            let qq = spline(&[p, p + d * 1.0, (p + d * 1.4 + tip) * 0.5, tip], 3);
            f.add(
                Displace(
                    Tube::new(
                        &qq,
                        &linspace(0.0, 1.0, qq.len())
                            .map(|t| interp(t, &[0.0, 0.4, 1.0], &[0.6, 0.72, cfg.pick(0.28, 0.5)]))
                            .collect::<Vec<_>>(),
                        false,
                    ),
                    strand,
                    0.12,
                ),
                0.08,
            );
        }
    }
    for sx in [-1.0, 1.0] {
        // moustache over the upper lip
        let qq = spline(
            &[
                ppp(v(sx * 0.12, -2.4, -1.12)),
                ppp(v(sx * 0.7, -2.4, -1.25)),
                ppp(v(sx * 1.25, -2.1, -1.75)),
                ppp(v(sx * 1.45, -1.95, -2.5)),
            ],
            3,
        );
        f.add(
            Displace(Tube::new(&qq, &linspace(0.42, cfg.pick(0.3, 0.5), qq.len()).collect::<Vec<_>>(), false), strand, 0.12),
            0.08,
        );
    }
    let head_top = ppp(v(0.0, 0.6, 2.75))[2] - hh;
    // left hand on the knee, bare feet
    let mut ho = Vec::new();
    let wr = jt.wrist[1.0];
    let fw = (kn + v(-0.3, -3.2, 1.0) - wr).unit();
    claws::hand(cfg, &mut ho, wr, fw, v(0.0, -0.25, -1.0), 1.95, 13.0, 20.0, 0.4, 12.0);
    bare_foot(&mut ho, jt.ankle[1.0], jt.toe[1.0], zz(0.35), 1.72);
    bare_foot(&mut ho, jt.ankle[-1.0], jt.toe[-1.0], zz(3.35), 1.72);
    f.apply_ops(&ho);
    // bahag and belt
    let bc = pp(v(0.0, -0.25, 1.35));
    let mut ring = Vec::new();
    for a in linspace(0.0, 2.0 * PI, 41) {
        let d = rp * v(a.sin(), -a.cos(), 0.12 * -a.cos());
        if let Some(q) = f.surface_point(bc, d, 8.5) {
            ring.push(q);
        }
    }
    f.add(Tube::new(&ring, &vec![0.62; ring.len()], false), 0.12);
    f.add(Tube::new(&ring.iter().copied().map(|q| q - up * 0.95).collect::<Vec<_>>(), &vec![0.5; ring.len()], false), 0.12);
    let kf = f.surface_point(bc, rp * v(0.0, -1.0, 0.0), 9.0).ok_or("no belly to tie the belt on")?;
    f.add(Cuboid(kf + v(0.0, -0.3, -0.45), v(1.0, 0.45, 0.95), 0.3, M3::ID), 0.1); // knot plate of the belt
    f.sub(Ring(kf + v(0.0, -0.75, -0.45), v(0.0, -1.0, 0.0).unit(), 0.5, 0.13), 0.04);
    f.add(
        ghoul::flap(
            kf + v(0.0, 0.1, -0.7),
            v(1.0, 0.0, 0.0),
            v(0.0, -1.0, 0.0),
            (6.6, 1.7, 2.2),
            cfg.pick(0.95, 1.2),
            (0.3, 3.0),
            seed,
            ghoul::Hang { lean: 0.0, jag: 0.7, ..Default::default() },
        ),
        0.15,
    );
    // the balete: a trunk of fused roots
    let bark = |p: V3| 0.2 * nz.at(v(p[0] * 1.3, p[1] * 1.3, p[2] * 0.28)) + 0.08 * nz.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 0.8));
    let root = |f: &mut Field, pts: &[V3], n: usize, (r0, r1): (f64, f64), k: f64| {
        let line = spline(pts, n);
        f.add(Displace(Tube::new(&line, &linspace(r0, r1, line.len()).collect::<Vec<_>>(), false), bark, 0.3), k);
    };
    let tc = v(TRUNK[0], TRUNK[1], 0.0);
    f.add(Displace(Cone(tc + up * (gg - 1.0), tc + up * zz(35.0), 5.6, 4.3), bark, 0.3), 0.1);
    let n = 13;
    for j in 0..n {
        // roots winding down the trunk and running out as buttresses
        let a = 2.0 * PI * j as f64 / n as f64 + rng.uniform(-0.12, 0.12);
        let tw = rng.choice(&[-1.0, 1.0]) * rng.uniform(0.25, 0.7);
        let c = |t: f64, r: f64| tc + v((a + tw * t).cos(), (a + tw * t).sin(), 0.0) * r;
        let foot = c(0.0, 5.6);
        let mut lim = 9.0;
        while lim > 6.0 && c(0.0, lim)[0].hypot(c(0.0, lim)[1]) > r_top - 1.3 {
            lim -= 0.3;
        }
        root(
            &mut f,
            &[
                c(1.0, 3.7) + up * zz(36.5 + rng.uniform(-1.5, 2.5)),
                c(0.75, 4.5) + up * zz(27.0),
                c(0.4, 5.1) + up * zz(16.0),
                foot + up * zz(6.5),
                c(0.0, 0.5 * (5.8 + lim)) + up * zz(2.2),
                c(0.0, lim) + up * (gg - 0.2),
            ],
            4,
            (rng.uniform(0.8, 1.2), rng.uniform(1.1, 1.5)),
            0.35,
        );
    }
    for j in 0..7 {
        // splintered top
        let a = 2.0 * PI * j as f64 / 7.0 + 0.3;
        let b = tc + v(a.cos() * 2.9, a.sin() * 2.9, zz(34.5));
        f.add(
            Displace(Cone(b, b + v(a.cos() * 0.5, a.sin() * 0.5, rng.uniform(3.0, 6.5)), 1.6, cfg.pick(0.45, 0.6)), bark, 0.3),
            0.3,
        );
    }
    // the seat: a great root rising from the trunk, over the ground, and a lower one under the drawn-up foot
    root(
        &mut f,
        &[tc + up * zz(6.0), v(-0.4, 7.5, zz(5.6)), v(0.2, 2.6, zz(4.3)), v(1.6, -2.8, zz(1.8)), v(2.4, -6.4, gg - 0.6)],
        4,
        (4.6, 2.0),
        0.5,
    );
    root(
        &mut f,
        &[
            tc + v(-3.0, -2.0, zz(7.0)),
            v(-8.0, 6.5, zz(5.0)),
            v(-9.0, 0.5, zz(2.6)),
            v(-8.6, -6.5, zz(1.5)),
            v(-9.6, -12.2, zz(0.9)),
            v(-12.0, -17.0, gg - 0.5),
        ],
        4,
        (2.2, 1.5),
        0.5,
    );
    f.add(Displace(Ellipsoid(v(-8.3, -8.0, zz(1.4)), v(2.5, 4.2, 2.1), M3::ID), bark, 0.3), 0.5); // knot in it, under the foot
    // the limb over his left shoulder, and its aerial roots
    let lb = [
        tc + v(2.0, 0.0, zz(29.0)),
        v(6.5, 13.0, zz(34.0)),
        v(12.0, 11.0, zz(36.5)),
        v(17.0, 7.5, zz(36.0)),
        v(19.0, 5.4, zz(37.5)),
    ];
    root(&mut f, &lb, 4, (3.0, 1.15), 0.8);
    root(&mut f, &[lb[2], v(13.6, 13.0, zz(39.0)), v(14.2, 14.6, zz(42.0))], 4, (1.5, 0.8), 0.4); // broken side branch
    for [x0, y0, z0, x1, y1, r] in [
        [10.0, 11.9, 35.5, 11.6, 14.6, 0.95],
        [13.4, 10.0, 36.0, 14.6, 10.4, 0.85],
        [16.8, 7.6, 35.6, 18.6, 7.4, 0.95],
        [14.9, 9.0, 36.0, 17.6, 9.6, 0.75],
    ] {
        let mut w = || v(rng.uniform(-0.5, 0.5), rng.uniform(-0.5, 0.5), 0.0 * rng.uniform(-0.5, 0.5));
        let (aa, bb) = (v(x0, y0, zz(z0)), v(x1, y1, gg - 0.3));
        root(
            &mut f,
            &[aa, aa + (bb - aa) * 0.3 + w(), aa + (bb - aa) * 0.62 + w(), aa + (bb - aa) * 0.88 + w(), bb],
            4,
            (r, r * 1.35),
            0.35,
        );
        for a in [0.5_f64, 2.6, 4.6] {
            // splayed foot
            let d = v((a + x1).cos(), (a + x1).sin(), 0.0);
            root(&mut f, &[bb + up * 2.4, bb + d * 1.2 + up * 0.9, bb + d * 2.4], 4, (r * 0.8, 0.5), 0.3);
        }
    }
    // the traveller's salakot, lying tilted, and his bolo
    let (hc, h_m) = (v(13.2, -11.6, gg + 0.1), rot(-14.0, 16.0, 0.0));
    let ax = h_m * up;
    let (rb, ht, th) = (4.4, 3.0, cfg.pick(0.0, 0.3));
    let hat = |p: V3| {
        let (dx, dy, dz) = (p[0] - hc[0], p[1] - hc[1], p[2] - hc[2]);
        let t = dx * ax[0] + dy * ax[1] + dz * ax[2];
        let r = (dx * dx + dy * dy + dz * dz - t * t).max(0.0).sqrt();
        let u = h_m.0[0][0] * dx + h_m.0[0][1] * dy + h_m.0[0][2] * dz;
        let vv = h_m.0[1][0] * dx + h_m.0[1][1] * dy + h_m.0[1][2] * dz;
        let prof = 0.7 + ht * (1.0 - r / rb) + 0.35 * ((r / rb).clamp(0.0, 1.0) * PI).cos(); // a cone with a soft flare
        let ribs = 0.09 * (16.0 * vv.atan2(u)).cos() * (r / 1.2).clamp(0.0, 1.0) + 0.05 * (r * 2.0 * PI / 0.9).cos();
        ((t - prof - ribs - th) * 0.8).max(-t - 1.6).max(r - rb)
    };
    f.add(Func(hat, hc - V3::splat(6.0), hc + V3::splat(6.0)), 0.05);
    f.add(Sphere(hc + ax * (ht + 1.2 + th), 0.6), 0.12); // finial
    f.add(Ring(hc + ax * 0.45, ax.unit(), rb - 0.1, cfg.pick(0.3, 0.45)), 0.06); // bound brim
    let kb = v(1.2, -17.0, gg - 0.3); // the bolo, stuck in the ground
    let kd = v(0.32, 0.1, 1.0).unit();
    let kf2 = (v(0.25, -1.0, 0.0) - kd * v(0.25, -1.0, 0.0).dot(kd)).unit();
    let kw = kd.cross(kf2);
    let mk = M3([kw, kf2, kd]);
    f.add(Cuboid(kb + kd * 2.3, v(0.95, cfg.pick(0.38, 0.55), 2.4), 0.12, mk), 0.02);
    f.add(Cuboid(kb + kd * 4.0 + kw * 0.1, v(0.72, cfg.pick(0.38, 0.55), 1.2), 0.12, mk), 0.2);
    f.add(Ring(kb + kd * 5.3, kd.unit(), 0.5, 0.26), 0.1);
    f.add(
        Tube::new(
            &spline(&[kb + kd * 5.0, kb + kd * 6.6, kb + kd * 7.9 + kw * 0.35], 3),
            &[0.55, 0.5, 0.5, 0.52, 0.56, 0.6, 0.68],
            false,
        ),
        0.08,
    );
    // cigar stubs and stones
    for (x, y, yaw) in [(-2.6, -13.6, 35.0), (-4.2, -18.2, -50.0)] {
        let d = rot(0.0, 0.0, yaw) * v(1.3, 0.0, 0.0);
        let c = v(x, y, gg + 0.55);
        f.add(Cone(c - d, c + d + up * 0.15, 0.78, 0.92), 0.03);
        f.sub(Ring(c + d * 0.4, d.unit(), 0.98, 0.14), 0.03);
        f.sub(Sphere(c + d * 1.85 + up * 0.15, 0.55), 0.1);
    }
    let crag = |p: V3| 0.25 * nz.at(v(p[0] * 0.9, p[1] * 0.9, p[2] * 0.9));
    for (x, y, r) in
        [(7.0, -18.6, 1.4), (19.6, -5.0, 1.8), (17.4, -2.6, 1.1), (-17.6, -8.0, 1.9), (-19.6, -4.4, 1.2), (-17.0, 11.0, 1.5)]
    {
        f.add(Displace(Ellipsoid(v(x, y, gg), v(r, r * 0.8, r * 0.75), M3::ID), crag, 0.3), 0.2);
    }
    // clip to the base
    f.floor(hh - 0.6);
    f.map(|p, d| {
        let low = ((p[2] - zz(6.0)) / 6.0).clamp(0.0, 1.0); // the crown may use the full footprint
        d.max(p[0].hypot(p[1]) - (r_top - 0.3) - 0.6 * low)
    });
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = grounded(f.to_solid()?, 0.5, hh);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}
