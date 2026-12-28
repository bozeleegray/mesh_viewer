//! Treant, Huge (on a 50 mm base), an ancient oak striding out of the forest: a massive gnarled trunk
//! leaning forward on two root-legs, the left stepping, its splayed roots gripping the forest floor; two
//! great branch arms, the right raised to strike with fingers of twigs, the left reaching down; a
//! weathered face sunk in the bark, deep knot-hole eyes under heavy brows of burl, a long split mouth
//! and a beard of hanging moss; a crown of boughs with clumps of leaves, and a bird's nest in a fork.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, frame, linspace, rot, v};
use crate::kits::bones;
use crate::kits::common::grain;
use crate::kits::infernal::bezier;
use crate::kits::parts::Band;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Op, Sphere, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// A tapered limb along a Bezier curve; returns its sample points.
fn limb(ops: &mut Vec<Op>, ctrl: &[V3], r0: f64, r1: f64, n: usize, k: f64) -> Vec<V3> {
    let cc = linspace(0.0, 1.0, n).map(|t| bezier(ctrl, t)).collect::<Vec<_>>();
    let rs = linspace(0.0, 1.0, n).map(|t| r0 + (r1 - r0) * t).collect::<Vec<_>>();
    for i in 0..n - 1 {
        ops.push(add(Cone(cc[i], cc[i + 1], rs[i], rs[i + 1]), if i == 0 { k } else { 0.12 }));
    }
    cc
}

/// A branch that forks `depth` times into smaller twigs; collects its tip points.
fn branch(
    cfg: &Cfg,
    ops: &mut Vec<Op>,
    base: V3,
    d: V3,
    length: f64,
    r0: f64,
    rng: &mut Rng,
    depth: f64,
    up: V3,
    tips: &mut Option<Vec<V3>>,
) {
    let d = d.unit();
    let side = if d.cross(up).len() > 0.001 { d.cross(up).unit() } else { v(1.0, 0.0, 0.0) };
    let r1 = (r0 * 0.6).max(cfg.r_feature(0.3)); // the last twigs would else taper below the printable width
    let bend = (d + up * 0.3 + side * rng.uniform(-0.3, 0.3)).unit();
    let end = base + bend * length;
    limb(ops, &[base, base + d * length * 0.5, end], r0.max(r1), r1, 10, 0.3);
    if depth == 0.0 {
        if let Some(tips) = tips {
            tips.push(end);
        }
        return;
    }
    for sgn in [-1.0, 1.0] {
        let nd = (bend + side * sgn * rng.uniform(0.5, 0.9) + up * rng.uniform(-0.1, 0.4)).unit();
        branch(cfg, ops, end, nd, length * rng.uniform(0.55, 0.7), r0 * 0.6, rng, depth - 1.0, up, tips);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 138;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.18, 0.19));
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let (mut ops, mut axes) = (Vec::new(), Vec::new());
    // trunk, leaning forward
    let trunk = vec![v(0.0, 2.0, zz(14.0)), v(0.0, 0.6, zz(24.0)), v(0.3, -1.4, zz(34.0)), v(0.5, -2.8, zz(41.0))];
    let cc = limb(&mut ops, &trunk, 5.8, 4.2, 20, 0.0);
    axes.push(cc.clone());
    ops.push(add(Ellipsoid(v(0.0, 1.6, zz(14.5)), v(6.6, 5.6, 3.6), M3::ID), 1.6)); // the hip burl where the legs part
    // root-legs: thigh boles down to splayed root feet
    let feet = Pair([v(-5.4, 6.4, zz(0.6)), v(5.6, -5.2, zz(0.6))]);
    for sx in [1.0, -1.0] {
        let foot = feet[sx];
        let hip = v(sx * 3.4, 1.8, zz(13.0));
        let knee = (hip + foot) / 2.0 + v(sx * 1.0, if sx > 0.0 { -0.6 } else { 0.6 }, 0.6);
        let cl = limb(&mut ops, &[hip, knee, foot + v(0.0, 0.0, 2.5)], 3.6, 2.8, 14, 1.2);
        axes.push(cl.clone());
        for j in 0..5 {
            // splayed roots gripping the floor
            let a = (-70.0 + 35.0 * j as f64).to_radians() + (if sx > 0.0 { 0.0 } else { PI });
            let d = v(a.sin() * sx, -a.cos(), 0.0);
            let r0 = foot + v(0.0, 0.0, 2.0);
            let r2 = foot + d * rng.uniform(5.0, 7.0) + v(0.0, 0.0, -0.4);
            let cr = limb(&mut ops, &[r0, r0 + d * 2.4 + v(0.0, 0.0, 0.2), r2], 1.6, 0.55, 10, 0.5);
            axes.push(cr.clone());
        }
    }
    // arms: great boughs from the shoulders
    let (sh_r, sh_l) = (v(-5.0, -1.0, zz(34.0)), v(5.0, -1.2, zz(33.0)));
    // each arm is a jointed bough: upper arm to a knotted elbow, a crooked forearm to the wrist
    let arm_r = vec![sh_r, v(-10.5, -1.6, zz(36.0)), v(-12.6, -4.0, zz(41.0)), v(-11.0, -8.5, zz(48.0))];
    let arm_l = vec![sh_l, v(10.5, -0.8, zz(30.5)), v(12.6, -3.8, zz(23.5)), v(11.5, -8.5, zz(16.5))];
    for arm in [&arm_r, &arm_l] {
        let ca = limb(&mut ops, &[arm[0], (arm[0] + arm[1]) / 2.0 + v(0.0, 0.0, 0.6), arm[1]], 2.9, 2.2, 9, 1.0);
        axes.push(ca.clone());
        let cb =
            limb(&mut ops, &[arm[1], (arm[1] + arm[2]) / 2.0 + v(0.4 * arm[1][0].signum(), -0.8, 0.0), arm[2]], 2.1, 1.7, 8, 0.3);
        axes.push(cb.clone());
        let ccc =
            limb(&mut ops, &[arm[2], (arm[2] + arm[3]) / 2.0 + v(-0.5 * arm[1][0].signum(), 0.3, 0.0), arm[3]], 1.7, 1.4, 8, 0.3);
        axes.push(ccc.clone());
        // knotted elbow
        ops.push(add(Ellipsoid(arm[1] + v(arm[1][0].signum() * 0.6, 0.6, 0.0), v(2.6, 2.4, 2.5), M3::ID), 0.6));
        ops.push(add(Ellipsoid(arm[2] + v(0.0, 0.4, 0.0), v(2.0, 1.9, 2.0), M3::ID), 0.5)); // gnarled wrist joint
        for (tt, cs, sgn) in [(0.55, &ca, 1.0), (0.5, &cb, -1.0), (0.4, &ccc, 1.0)] {
            // side twigs sprouting from the bough
            let q = cs[(tt * (cs.len() as f64 - 1.0)) as usize];
            let dd = (cs[cs.len() - 1] - cs[0]).unit();
            let (u, vv, _) = frame(dd, UP);
            let td = (dd * 0.6 + (u * sgn + vv * 0.5) * 0.9).unit();
            branch(
                cfg,
                &mut ops,
                q,
                td,
                cfg.pick(3.6, 3.0),
                cfg.pick(0.72, 1.1),
                &mut rng,
                cfg.pick(1.0, 0.0),
                v(0.0, 0.0, 1.0),
                &mut None,
            );
        }
    }
    let mut tips = Some(Vec::new());
    for (arm, up) in [(&arm_r, v(0.0, -0.3, 1.0)), (&arm_l, v(0.0, -0.6, -0.6))] {
        // a forked hand: three long twig fingers and a thumb
        let hand = arm[arm.len() - 1];
        let d = (arm[arm.len() - 1] - arm[arm.len() - 2]).unit();
        let (u, vv, _) = frame(d, UP);
        ops.push(add(Ellipsoid(hand, v(1.7, 1.7, 1.7), M3::ID), 0.4)); // the knuckle knot
        for (j, V3([a, ln, r0])) in
            [v(-0.55_f64, 3.8_f64, 0.85_f64), v(0.0, 4.4, 0.9), v(0.55, 3.8, 0.85), v(2.4, 2.6, 0.8)].into_iter().enumerate()
        {
            let r0 = cfg.pick(r0, r0 * 1.3);
            let fd = (d + (u * a.cos() + vv * a.sin()) * (if j < 3 { 0.55 } else { 1.1 })).unit();
            let k0 = hand + fd * ln * 0.55; // a knuckle part-way along each finger
            limb(&mut ops, &[hand, hand + fd * ln * 0.3 + vv * 0.3, k0], r0, r0 * 0.8, 6, 0.3);
            ops.push(add(Sphere(k0, r0 * 0.95), 0.2));
            branch(cfg, &mut ops, k0, (fd + vv * 0.25).unit(), ln * 0.55, r0 * 0.75, &mut rng, 1.0, up, &mut None);
        }
    }
    // crown: boughs from the top of the trunk, forking, with leaf clumps at their tips
    let top = trunk[trunk.len() - 1];
    for j in 0..7 {
        let a = 2.0 * PI * j as f64 / 7.0 + 0.3;
        let d = v(a.cos(), a.sin() * 0.8 + 0.2, 0.9).unit();
        branch(cfg, &mut ops, top - v(0.0, 0.0, 1.5), d, 7.5, 1.6, &mut rng, 2.0, v(0.0, 0.0, 1.0), &mut tips);
    }
    let tips = tips.unwrap_or_default();
    let mut f = Field::from_ops(&ops, h, 5.5); // room above the crown for the lifted leaf clumps
    // bark: deep furrows along each limb's axis, twisting round the trunk
    let n_b = Arc::new(Noise3::new(1.2, seed + 3));
    let furrow_depth = cfg.pick(0.24, 0.2);
    f.ripple(1.0, |p| {
        // nearest limb axis: arc round it and length along it
        let (mut best, mut ang, mut along) = (1e9, 0.0, 0.0);
        for axis in &axes {
            for (i, s) in axis.windows(2).enumerate() {
                let len = (s[1] - s[0]).len();
                let e = (s[1] - s[0]) / len;
                let w = p - s[0];
                let t = w.dot(e).clamp(0.0, len);
                let q = w - e * t;
                let dist = q.len();
                if dist < best {
                    let (u, vv, _) = frame(e, UP);
                    best = dist;
                    ang = q.dot(vv).atan2(q.dot(u));
                    along = t + i as f64 * len;
                }
            }
        }
        let furrow = (ang * 9.0 + along * 0.12 + 1.6 * n_b.at(p)).sin().abs();
        furrow_depth * (1.0 - furrow / 0.42).clamp(0.0, 1.0) - 0.05 * n_b.at(p * 2.0)
    });
    // the face in the bark: knot-hole eyes under burl brows, a long split mouth, a moss beard
    let fc = f.surface_point(v(0.4, -1.4, zz(35.0)), v(0.0, -1.0, 0.0), 12.0).ok_or("no bark at the face")? + v(0.0, 0.5, 0.0); // on the bark
    let ss = v(1.4, 1.0, 1.4); // the face is scaled up (across and down) so it holds its own against the trunk
    for sx in [-1.0, 1.0] {
        let e = fc + v(sx * 1.9, 0.2, 1.6).zip(ss, |a, b| a * b);
        // burl brow
        f.add(Ellipsoid(e + v(0.0, -0.6, 1.0).zip(ss, |a, b| a * b), v(1.9, 1.2, 0.9) * 1.4, rot(0.0, sx * 12.0, 0.0)), 0.7);
        // deep knot-hole eye
        f.sub(Ellipsoid(e + v(0.0, -0.9, 0.0).zip(ss, |a, b| a * b), v(0.95, 1.0, 0.7) * 1.4, M3::ID), 0.3);
        f.add(Sphere(e + v(0.0, 0.3, -0.05), cfg.r_feature(0.5)), 0.15); // a glint deep inside, set in the back of the socket
        for j in 0..3 {
            // wrinkle furrows fanning from the eye corner
            let a0 = e + v(sx * 1.2, -0.5, 0.2 - 0.45 * j as f64).zip(ss, |a, b| a * b);
            f.sub(Cone(a0, a0 + v(sx * 1.3, 0.5, 0.25 - 0.4 * j as f64), 0.22, 0.12), 0.08);
        }
    }
    f.add(Ellipsoid(fc + v(0.0, -1.4, 0.5).zip(ss, |a, b| a * b), v(0.9, 1.2, 1.7) * 1.3, M3::ID), 0.7); // nose: a knob of bark
    // the split mouth
    f.sub(Ellipsoid(fc + v(0.0, -1.6, -1.8).zip(ss, |a, b| a * b), v(2.4 * 1.2, 1.0, 0.45 * 1.4), rot(0.0, 6.0, 0.0)), 0.3);
    if let Some(lip) = f.surface_point(fc + v(0.0, 3.0, -3.6), v(0.0, -1.0, 0.0), 8.0) {
        f.add(Ellipsoid(lip + v(0.0, 0.1, 0.0), v(2.6, 0.75, 0.6), M3::ID), 0.4); // heavy lower lip of bark
    }
    for j in 0..7 {
        // moss beard: separate strands hanging from the chin
        let x = (-2.0 + 0.8 * j as f64 * 6.0 / 7.0) * 1.4;
        let p0 = f.surface_point(fc + v(x, 3.0, -4.4), v(0.0, -1.0, 0.0), 8.0); // rooted in the bark under the mouth
        let p0 = p0.map_or(fc + v(x, -0.6, -4.4), |p0| p0 + v(0.0, 0.35, 0.0));
        let p2 = p0 + v(x * 0.15, -0.4 - 0.2 * rng.unit(), -rng.uniform(3.0, 5.5));
        f.apply_ops(&bones::bezier_tube(
            p0,
            (p0 + p2) / 2.0 + v(0.2 * ((j % 2) as f64 - 0.5), -0.5, 0.0),
            p2,
            cfg.r_feature(0.55),
            cfg.pick(0.34, cfg.tip(0.2)),
            6,
            0.08,
        ));
    }
    // burls and a knot hole on the trunk, a scar
    // burls: broad, low swellings of the bark, ringed round a sunken knot, not round bumps
    for (q, r) in [(v(3.2, -4.2, zz(24.0)), 1.6), (v(-4.6, 0.2, zz(28.0)), 1.3), (v(2.0, 5.0, zz(20.0)), 1.4)] {
        let q = q;
        let ax = v(q[0], q[1] - 0.8, 0.0).unit(); // outward from the trunk
        let sp = f.surface_point(q - ax * 4.0, ax, 8.0);
        let sp = sp.map_or(q, |sp| sp);
        let mm = M3([ax.cross(v(0.0, 0.0, 1.0)).unit(), v(0.0, 0.0, 1.0), ax]);
        f.add(Ellipsoid(sp - ax * 0.3, v(r * 1.6, r * 2.0, r * 0.6), mm), 0.9);
        for rg in cfg.choose(&[0.55, 0.95, 1.35][..], &[][..]).iter().copied() {
            // growth rings swirling round it (resin only), traced on the bark: a flat ring would run under the domed
            // surface and leave a hidden tunnel
            let ring = linspace(0.0, 2.0 * PI, 33)
                .map(|a| f.surface_point(sp + (mm.0[0] * a.cos() + mm.0[1] * a.sin()) * rg * r - ax * 2.0, ax, 5.0))
                .collect::<Vec<_>>();
            for w in ring.windows(2) {
                if let (Some(a), Some(b)) = (w[0], w[1]) {
                    if (b - a).len() < 1.0 {
                        f.sub(Cone(a, b, 0.12, 0.12), 0.06);
                    }
                }
            }
        }
        f.sub(Ellipsoid(sp + ax * 0.2, v(r * 0.35, r * 0.45, r * 0.4), mm), 0.15); // the sunken knot
    }
    f.sub(Ellipsoid(v(-3.4, -4.4, zz(22.0)), v(0.9, 0.9, 1.3), M3::ID), 0.2);
    // leaf clumps on the crown and the raised hand's twigs
    let lt = cfg.pick(0.42, 0.7);
    for (_, tp) in tips.iter().copied().enumerate() {
        let big = 1.0 + 0.45 * rng.unit(); // clumps of varied size, for a ragged silhouette
        let spread = 1.5 * big;
        let lift = rng.uniform(-1.8, 2.6); // clumps at varied heights, so the crown is not a flat cap
        for _ in 0..5 {
            let c = tp + rng.normal3(0.0, spread).zip(v(1.0, 1.0, 0.7), |a, b| a * b) + v(0.0, 0.0, 0.4 * big + lift);
            f.add(Cone(tp, c, cfg.r_feature(0.4), cfg.r_feature(0.35)), 0.1); // its twig, so no leaf floats free
            let nrm = (rng.normal3(0.0, 1.0) + v(0.0, 0.0, 0.9)).unit();
            let (u, vv, _) = frame(nrm, UP);
            let sc = rng.uniform(0.9, 1.25);
            f.add(Band::new(c, nrm, 0.75 * sc, 1.9 * sc, lt, Some(u)).rounded(0.2), 0.15); // oak leaf blade along its midrib
            for e in [-1.0, 1.0] {
                // round lobes down each side, wider toward the tip
                for [lo, w] in [[-0.75, 0.6], [0.7, 0.66]] {
                    f.add(
                        Band::new(c + (vv * lo + u * e * 0.72) * sc, nrm, 0.5 * w / 0.55 * sc, 0.45 * sc, lt, Some(u))
                            .rounded(0.2),
                        0.12,
                    );
                }
            }
        }
    }
    // a bird's nest in a fork of the crown
    let nc = top + v(1.6, 1.2, 2.6);
    f.add(Ellipsoid(nc, v(1.5, 1.5, 0.8), M3::ID), 0.3);
    f.sub(Ellipsoid(nc + v(0.0, 0.0, 0.6), v(1.0, 1.0, 0.5), M3::ID), 0.1);
    for k in 0..3 {
        // eggs
        f.add(
            Ellipsoid(nc + v(0.4 * (2.0 * k as f64).cos(), 0.4 * (2.0 * k as f64).sin(), 0.45), v(0.32, 0.3, 0.4), M3::ID),
            0.05,
        );
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    f.fill_voids();
    let m_fig = f.to_solid()?; // the deep furrow displacement seals pin-hole voids under the bark
    let head_top = m_fig.bounding_box().map_or(0.0, |b| b.max()[2]) - hh; // top of the crown
    // forest floor: a mossy stone under the left foot's roots, ferns, a toadstool ring, fallen leaves
    let mut gops = Vec::new();
    gops.push(add(Displace(Ellipsoid(v(8.0, -10.0, zz(0.4)), v(3.6, 2.8, 1.8), M3::ID), grain([(0.3, &n_b)]), 0.4), 0.0));
    for [cx, cy] in [[-14.0, -10.0], [14.0, 10.0], [-6.0, 17.0]] {
        // ferns: arching fronds with leaflet bumps
        for j in 0..6 {
            let a = 2.0 * PI * j as f64 / 6.0 + rng.uniform(-0.2, 0.2);
            let d = v(a.cos(), a.sin(), 0.0);
            let p0 = v(cx, cy, zz(0.0));
            let p2 = p0 + d * 5.0 + v(0.0, 0.0, 0.6);
            gops.extend(bones::bezier_tube(
                p0,
                p0 + d * 2.0 + v(0.0, 0.0, 3.0),
                p2,
                cfg.r_feature(0.4),
                cfg.r_feature(0.3),
                8,
                0.05,
            ));
            for t in linspace(0.3, 0.9, 5) {
                let q = bezier(&[p0, p0 + d * 2.0 + v(0.0, 0.0, 3.0), p2], t);
                for e in [-1.0, 1.0] {
                    gops.push(add(
                        Ellipsoid(
                            q + v(-d[1], d[0], 0.0) * e * 0.6,
                            cfg.choose(v(0.7, 0.35, 0.3), v(0.8, 0.55, 0.55)),
                            rot(0.0, 0.0, a.to_degrees() + 90.0),
                        ),
                        0.1,
                    ));
                }
            }
        }
    }
    for j in 0..6 {
        // toadstool ring
        let a = 2.0 * PI * j as f64 / 6.0;
        let c = v(-12.0 + 3.0 * a.cos(), 4.0 + 3.0 * a.sin(), zz(0.0));
        let hgt = rng.uniform(1.2, 2.0);
        gops.push(add(Cone(c, c + v(0.0, 0.0, hgt), cfg.r_feature(0.45), cfg.r_feature(0.4)), 0.1));
        gops.push(add(Ellipsoid(c + v(0.0, 0.0, hgt + 0.2), v(1.1, 1.1, 0.6), M3::ID), 0.15));
    }
    for _ in 0..14 {
        // fallen leaves
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(6.0, 22.0));
        let c = v(r * a.cos(), r * a.sin(), zz(0.1));
        if c[0].hypot(c[1]) < r_top - 1.5 {
            gops.push(add(
                Ellipsoid(c, v(1.1, 0.7, cfg.pick(0.32, 0.55)), rot(rng.uniform(-15.0, 15.0), 0.0, rng.uniform(0.0, 180.0))),
                0.05,
            ));
        }
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.4);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    ground.fill_voids();
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
