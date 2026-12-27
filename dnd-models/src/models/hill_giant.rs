//! Hill Giant, Huge, on the 50 mm Large base (#1138): a fat, dull-witted glutton lumbering through a farm he has just
//! flattened, an uprooted tree over his right shoulder and a stolen haunch, already bitten into, in his left fist.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, interp, linspace, rot, v};
use crate::kits::common::{grounded, smooth_loop};
use crate::kits::pose::{Pose, Sides};
use crate::kits::undead::spline;
use crate::kits::{ghoul, human, ogre, pose};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring, Sphere, Tube, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1138;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(diam);
    let fdm = cfg.fdm;
    let h = cfg.vox(0.165);
    let zz = |z: f64| hh + z;
    let gg = hh + 0.15;
    let mut rng = Rng::new(seed);
    let nz = Noise3::new(1.0, seed);
    let mut f = Field::new(v(-rr - 0.5, -rr - 0.5, hh - 0.7), v(rr + 0.5, rr + 0.5, zz(60.0)), h);
    let lump = |p: V3| 0.16 * nz.at(v(p[0] * 0.7, p[1] * 0.7, p[2] * 0.7)) + 0.06 * nz.at(v(p[0] * 2.2, p[1] * 2.2, p[2] * 2.2));
    // pose: a heavy step onto his left foot
    let club_c = v(-9.6, -10.2, zz(27.2)); // right grip
    let ham_c = v(10.6, -10.6, zz(23.2)); // left grip
    let pose = Pose {
        scale: 1.5,
        pelvis: v(0.4, 1.8, zz(19.2)),
        pelvis_rot: v(4.0, 0.0, 6.0),
        chest_rot: v(17.0, 3.0, -8.0),
        head_rot: v(-12.0, -3.0, 12.0),
        head_scale: 1.02,
        span_mul: 1.24,
        arm_mul: 1.17,
        leg_mul: 0.86,
        torso_mul: 1.08,
        ankle: Sides(v(-7.6, 6.2, zz(2.9)), v(7.0, -4.6, zz(3.5))),
        knee_pole: Sides(v(-0.7, -1.0, 0.0), v(0.6, -1.0, 0.1)),
        toe: Sides(v(-0.6, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        hand: Sides(club_c + v(-0.5, 0.55, -0.7).unit() * 2.6, ham_c + v(0.5, 0.75, -0.3).unit() * 1.9),
        elbow_pole: Sides(v(-1.0, 0.25, -0.75), v(1.0, 0.4, -0.7)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, hs, rc, rp, rhh) = (jt.s, jt.hs, jt.rc, jt.rp, jt.rh);
    let pcc = |q: V3| jt.chest + rc * (q * s);
    let pp = |q: V3| jt.pelvis + rp * (q * s);
    let ppp = |q: V3| jt.head + rhh * (q * hs);
    let ee = |q: V3, r: V3, mm: Option<M3>| Ellipsoid(ppp(q), r * hs, mm.map_or(rhh, |mm| rhh * mm));
    let ec = |q: V3, r: V3, mm: Option<M3>| Ellipsoid(pcc(q), r * s, mm.map_or(rc, |mm| rc * mm));
    let ep = |q: V3, r: V3, mm: Option<M3>| Ellipsoid(pp(q), r * s, mm.map_or(rp, |mm| rp * mm));
    // body, in its own field, so that creases and marks are placed on bare skin
    let mut b = f.like();
    let mut o = Vec::new();
    o.extend(pose::torso(&jt, 1.0, 1.2));
    for sx in [-1.0, 1.0] {
        o.extend(pose::leg(&jt, sx, 1.34));
    }
    o.push(add(ep(v(0.0, -2.35, 2.2), v(5.1, 4.6, 3.6), None), 1.4)); // belly
    o.push(add(ep(v(0.0, -3.2, 0.75), v(4.5, 3.6, 2.2), None), 1.0)); // its apron, hanging over the belt
    o.push(add(ep(v(0.0, 0.5, 0.3), v(4.1, 3.0, 2.2), None), 1.2)); // broad hips
    o.push(add(ec(v(0.0, -0.9, -1.6), v(4.6, 3.5, 1.6), None), 0.7)); // roll under the chest
    o.push(add(ec(v(0.0, 1.5, 1.7), v(3.9, 2.0, 2.4), None), 1.4)); // round back and hump
    for sx in [-1.0, 1.0] {
        o.push(add(ec(v(sx * 1.85, -2.2, 0.3), v(2.1, 1.45, 1.5), Some(rot(0.0, sx * 10.0, 0.0))), 0.4)); // sagging chest
        o.push(add(ep(v(sx * 3.0, 0.4, 2.0), v(2.3, 2.7, 1.3), None), 0.9)); // love handles
        o.push(add(ec(v(sx * 2.9, 0.5, -1.0), v(2.1, 2.5, 1.2), None), 0.9)); // upper flank roll
        o.push(add(ec(v(sx * 1.9, 2.0, -0.9), v(2.2, 1.0, 0.95), Some(rot(0.0, sx * 12.0, 0.0))), 0.8)); // back rolls
        o.push(add(ec(v(sx * 1.9, 1.9, -2.6), v(2.3, 1.0, 1.0), Some(rot(0.0, sx * 10.0, 0.0))), 0.8));
        o.push(add(ep(v(sx * 1.55, 1.75, -0.4), v(1.75, 1.45, 1.7), None), 0.5)); // rump
        o.push(add(ec(v(sx * 2.5, 0.6, 2.9), v(2.6, 1.7, 1.25), Some(rot(0.0, sx * 24.0, 0.0))), 1.0)); // trapezius
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        o.extend(pose::arm(&jt, sx, 1.5, false));
        let (ax, fa) = ((el - sh).unit(), (wr - el).unit());
        let fr = ax.cross(fa).cross(ax).unit();
        let mm = M3([fr.cross(ax), fr, ax]);
        o.push(add(Ellipsoid(sh + ax * 0.6 + UP * 0.3, v(2.8, 2.8, 3.8), mm), 1.0)); // deltoid
        o.push(add(Ellipsoid(sh + ax * 5.0 - fr * 0.9, v(1.9, 2.1, 3.0), mm), 0.5)); // slack of the upper arm
        o.push(add(Ellipsoid(sh + ax * 5.0 + fr * 0.9, v(1.6, 1.5, 2.6), mm), 0.4)); // biceps
        let mf = M3([fr.cross(fa).unit(), (fr - fa * fr.dot(fa)).unit(), fa]);
        o.push(add(Ellipsoid(el + fa * 2.6, v(2.2, 2.2, 3.4), mf), 0.5));
        o.push(add(Sphere(el - fr * 0.7, 1.25), 0.4));
        let (hp, kn, an) = (jt.hip[sx], jt.knee[sx], jt.ankle[sx]);
        let (tt, ccc) = ((kn - hp).unit(), (an - kn).unit());
        let kf = v(jt.toe[sx][0], jt.toe[sx][1], 0.0).unit();
        let k1 = (kf - tt * kf.dot(tt)).unit();
        let mt = M3([k1.cross(tt), k1, tt]);
        o.push(add(Ellipsoid(hp + tt * 4.2, v(3.1, 3.2, 4.4), mt), 0.6)); // thigh
        o.push(add(Ellipsoid(kn - tt * 0.9 + k1 * 1.0, v(2.1, 1.3, 1.0), mt), 0.3)); // fat over the knee
        o.push(add(Ellipsoid(kn + k1 * 1.35 + ccc * 0.5, v(1.2, 0.8, 1.2), mt), 0.25)); // kneecap
        let k2 = (kf - ccc * kf.dot(ccc)).unit();
        let ms = M3([k2.cross(ccc), k2, ccc]);
        for w in [-0.7, 0.7] {
            o.push(add(Ellipsoid(kn + ccc * 3.3 - k2 * 0.9 + ms.0[0] * w, v(1.75, 1.95, 3.0), ms), 0.4)); // calf
        }
        o.push(add(Ellipsoid(an - ccc * 1.6, v(2.05, 2.0, 1.5), ms), 0.5)); // roll over the ankle
    }
    b.apply_ops(&o);
    let mut feet = Vec::new();
    for [sx, g] in [[-1.0, gg - 0.1], [1.0, zz(0.75)]] {
        let (bf, bd) = human::bare_foot_ops(cfg, jt.ankle[sx], jt.toe[sx], g, 1.72 * s, 1.0);
        feet.extend(bf);
        feet.extend(bd);
    }
    b.apply_ops(&feet);
    // skin: creases between the rolls, navel, warts, scars
    let crease = |b: &mut Field, oo: V3, dirs: Vec<V3>, rrr: f64, k: f64| {
        let pts = dirs.into_iter().map(|d| b.surface_point(oo, d, 14.0)).collect::<Vec<_>>();
        let pts = pts.into_iter().flatten().collect::<Vec<_>>();
        if pts.len() > 2 {
            let nn = pts.len();
            b.sub(
                Tube::new(
                    &pts,
                    &linspace(0.12, PI - 0.12, nn).map(|tt| rrr * (0.35 + 0.65 * tt.sin())).collect::<Vec<_>>(),
                    false,
                ),
                k,
            );
        }
    };
    let fan = |mm: M3, a0: f64, a1: f64, el: f64, n: usize, dip: f64| {
        linspace(a0, a1, n).map(|a| mm * v(a.sin() * el.cos(), -a.cos() * el.cos(), el.sin() - dip * a.cos())).collect::<Vec<_>>()
    };
    crease(&mut b, pcc(v(0.0, 0.0, -0.6)), fan(rc, -0.9, 0.9, -0.05, 25, 0.1), 0.42, 0.4); // under the chest
    for sx in [-1.0, 1.0] {
        // folds running in from the flanks, not a line across the whole belly
        crease(&mut b, pp(v(0.0, 0.3, 3.3)), fan(rp, sx * 0.45, sx * 1.35, 0.1, 17, -0.05), 0.4, 0.4);
        crease(&mut b, pp(v(0.0, 0.3, 1.5)), fan(rp, sx * 0.62, sx * 1.4, -0.06, 17, 0.0), 0.36, 0.4);
    }
    for q in [-1.35, -2.6] {
        crease(&mut b, pcc(v(0.0, 0.4, q)), fan(rc, PI - 0.9, PI + 0.9, 0.0, 21, 0.0), 0.36, 0.4);
    }
    let p = b.surface_point(pp(v(0.0, 0.0, 2.5)), rp * v(0.02, -1.0, -0.03), 14.0).ok_or("no skin where p belongs")?;
    b.sub(Ellipsoid(p, v(0.62, 0.9, 0.42), M3::ID), 0.35); // navel
    for sx in [-1.0, 1.0] {
        let p = b
            .surface_point(pcc(v(sx * 1.9, -1.2, 0.1)), rc * v(sx * 0.16, -1.0, -0.12), 10.0)
            .ok_or("no skin where p belongs")?;
        b.add(Sphere(p - rc * v(0.0, -0.1, 0.0), 0.42), 0.2);
    }
    for (ccc, mm, dd, rrr) in [
        (pp(v(0.0, 0.0, 2.6)), rp, v(-0.55, -1.0, 0.4), 0.42),
        (pp(v(0.0, 0.0, 2.6)), rp, v(0.7, -1.0, -0.1), 0.36),
        (pcc(v(0.0, 0.0, 1.2)), rc, v(0.5, 1.0, 0.5), 0.45),
        (pcc(v(0.0, 0.0, 1.2)), rc, v(-0.6, 1.0, 0.1), 0.36),
        (pcc(v(0.0, 0.0, 0.6)), rc, v(-0.35, 1.0, -0.5), 0.4),
        (jt.sh[1.0], rc, v(1.0, -0.3, 0.5), 0.4),
    ] {
        if let Some(p) = b.surface_point(ccc, mm * dd.unit(), 14.0) {
            b.add(Sphere(p, rrr), 0.15);
        }
    }
    for (ccc, mm, d0, d1) in [
        (pp(v(0.0, 0.0, 2.7)), rp, v(0.3, -1.0, 0.42), v(0.85, -1.0, 0.12)),
        (pcc(v(0.0, 0.0, 1.0)), rc, v(0.05, 1.0, 0.45), v(0.6, 1.0, -0.2)),
        (jt.sh[-1.0], rc, v(-1.0, -0.75, -0.1), v(-1.0, 0.1, -0.35)),
    ] {
        let pts =
            linspace(0.0, 1.0, 9).map(|t| b.surface_point(ccc, mm * (d0 * (1.0 - t) + d1 * t).unit(), 14.0)).collect::<Vec<_>>();
        let pts = pts.into_iter().flatten().collect::<Vec<_>>();
        b.sub(Tube::new(&pts, &vec![0.2; pts.len()], false), 0.08); // scar, with its stitch marks
        if !fdm {
            for i in (1..pts.len() - 1).step_by(2) {
                let tt = (pts[i + 1] - pts[i - 1]).unit();
                let q = tt.cross(pts[i] - ccc).unit();
                b.sub(Cone(pts[i] - q * 0.55, pts[i] + q * 0.55, 0.11, 0.11), 0.04);
            }
        }
    }
    if !fdm {
        // stretch marks down the sides of the belly
        for sx in [-1.0, 1.0] {
            for i in 0..4 {
                let a = sx * (0.72 + 0.16 * i as f64);
                crease(
                    &mut b,
                    pp(v(0.0, 0.0, 2.2)),
                    linspace(-0.25, 0.3 - 0.05 * i as f64, 9)
                        .map(|e| rp * v((a + 0.05 * (6.0 * e).sin()).sin(), -a.cos(), e))
                        .collect::<Vec<_>>(),
                    0.13,
                    0.06,
                );
            }
        }
    }
    b.ripple(0.8, |p: V3| {
        0.045 * nz.at(v(p[0] * 1.2, p[1] * 1.2, p[2] * 1.2)) + cfg.pick(0.025, 0.0) * nz.at(v(p[0] * 3.4, p[1] * 3.4, p[2] * 3.4))
    });
    f.merge(&b);
    // the tree on his shoulder: thin end in the fist, root plate behind his head
    let rest = jt.sh[-1.0] + v(-0.4, 0.4, 5.1);
    let ca = (rest - club_c).unit();
    let (cu, cv, _) = frame(ca, UP);
    let ttt = |t: f64, a: f64, r: f64| club_c + ca * t + (cu * a.cos() + cv * a.sin()) * r;
    let lc = 27.0;
    let bark = |p: V3| {
        let (dx, dy, dz) = (p[0] - club_c[0], p[1] - club_c[1], p[2] - club_c[2]);
        let t = dx * ca[0] + dy * ca[1] + dz * ca[2];
        let a = (dx * cv[0] + dy * cv[1] + dz * cv[2]).atan2(dx * cu[0] + dy * cu[1] + dz * cu[2]);
        let ridge = (4.5 * a + 0.9 * nz.at(v(t * 0.16, a * 0.9, 0.0 * t)) * 3.0 + 0.12 * t).sin().abs();
        (0.24 * (1.0 - ridge).powi(2) + 0.05 * nz.at(v(p[0] * 1.8, p[1] * 1.8, p[2] * 1.8)) - 0.02)
            * ((t.abs() - 2.2) / 1.2).clamp(0.15, 1.0)
            * ((lc - 1.0 - t) / 2.0).clamp(0.0, 1.0)
    };
    let trunk = vec![[-6.6, 1.35], [-3.5, 1.42], [0.0, 1.5], [5.0, 1.85], [10.0, 2.15], [16.0, 2.5], [21.0, 3.0], [24.0, 3.9]];
    f.add(
        Displace(
            Tube::new(
                &trunk.iter().copied().map(|[t, _]| ttt(t, 0.4, 0.3 * (t * 0.28).sin())).collect::<Vec<_>>(),
                &trunk.iter().copied().map(|[_, rrr]| rrr).collect::<Vec<_>>(),
                false,
            ),
            bark,
            0.3,
        ),
        0.05,
    );
    f.sub(Tube::new(&[ttt(-7.9, 0.0, 0.0), ttt(-7.9, 0.0, 0.01)], &[1.25, 1.25], false), 0.1); // splintered thin end
    for i in 0..5 {
        let a = i as f64 * 1.26 + 0.3;
        f.add(
            Cone(ttt(-6.2, a, 0.75), ttt(-7.6 - 0.9 * (i % 2) as f64, a, 0.95), cfg.pick(0.42, 0.55), cfg.pick(0.32, 0.52)),
            0.1,
        );
    }
    for [t, a, ln, rrr] in [[6.0, 2.2, 2.2, 0.75], [13.5, 0.15, 2.4, 0.9], [20.0, 1.5, 2.6, 0.95], [17.5, 4.3, 1.8, 0.8]] {
        // lopped branches
        let (q0, q1) = (ttt(t, a, 1.2), ttt(t - 0.9, a, 2.3 + ln));
        f.add(Cone(q0, q1, rrr * 1.25, rrr), 0.4);
        f.sub(Ring(q1 + (q1 - q0).unit() * rrr * 0.95, (q1 - q0).unit(), rrr * 0.5, 0.11), 0.04);
    }
    // root plate
    f.add(Displace(Ellipsoid(ttt(lc + 0.2, 0.0, 0.0), v(5.0, 4.9, 2.5), M3([cu, cv, ca])), |p: V3| 2.6 * lump(p), 0.7), 0.7);
    for i in 0..8 {
        // clods of earth held between the roots
        let (a, rrr) = (0.79 * i as f64 + rng.uniform(-0.3, 0.3), rng.uniform(1.0, 3.9));
        f.add(
            Displace(
                Ellipsoid(ttt(lc + 1.7, a, rrr), V3(std::array::from_fn(|_| rng.uniform(1.1, 1.9))), {
                    let r = V3(std::array::from_fn(|_| rng.uniform(0.0, 90.0)));
                    rot(r[0], r[1], r[2])
                }),
                |p: V3| 1.8 * lump(p),
                0.5,
            ),
            0.4,
        );
    }
    for i in 0..13 {
        // roots, bent back and broken off short
        let a = 2.0 * PI * i as f64 / 13.0 + rng.uniform(-0.14, 0.14);
        let ln = rng.uniform(2.4, 4.0);
        let up = rng.uniform(-0.6, 1.0);
        let pts = vec![
            ttt(lc - 1.4 + 0.5 * (i % 3) as f64, a, 2.6),
            ttt(lc + 0.1 + up * 0.5, a, 4.7),
            ttt(lc + 0.6 + up, a + 0.12, 4.9 + 0.55 * ln),
            ttt(lc + 0.6 + up * 1.9 + rng.uniform(-0.8, 0.8), a + rng.uniform(-0.25, 0.3), 5.0 + ln),
        ];
        f.add(Tube::new(&spline(&pts, 4), &linspace(1.05, cfg.pick(0.42, 0.6), 13).collect::<Vec<_>>(), true), 0.35);
    }
    for i in 0..9 {
        // roots and stones out of the underside of the plate
        let (a, rrr) = (rng.uniform(0.0, 6.28), 3.6 * rng.uniform(0.05, 1.0).sqrt());
        if i % 3 == 0 {
            f.add(
                Ellipsoid(ttt(lc + 2.1, a, rrr), v(0.9, 0.75, 0.7), {
                    let r = V3(std::array::from_fn(|_| rng.uniform(0.0, 90.0)));
                    rot(r[0], r[1], r[2])
                }),
                0.15,
            );
        } else {
            f.add(
                Tube::new(
                    &spline(&[ttt(lc + 1.2, a, rrr), ttt(lc + 2.8, a + 0.1, rrr * 1.1), ttt(lc + 4.0, a - 0.2, rrr * 1.3)], 4),
                    &linspace(0.75, cfg.pick(0.42, 0.58), 9).collect::<Vec<_>>(),
                    true,
                ),
                0.3,
            );
        }
    }
    // folded pelt between tree and shoulder
    let pc = rest - UP * 2.0;
    for (_, V3([ww, l, zzz])) in [v(2.9, 3.4, -0.35), v(2.5, 3.0, 0.45)].into_iter().enumerate() {
        f.add(
            Displace(
                Ellipsoid(
                    pc + UP * zzz,
                    v(ww, l, 1.15),
                    M3([
                        ca.cross(UP).unit(),
                        v(ca[0], ca[1], 0.25).unit(),
                        ca.cross(UP).unit().cross(v(ca[0], ca[1], 0.25).unit()).unit(),
                    ]),
                ),
                |p: V3| 0.13 * nz.at(v(p[0] * 2.4, p[1] * 0.8, p[2] * 2.4)),
                0.2,
            ),
            0.25,
        );
    }
    // haunch of meat
    let ha = v(0.28, -0.3, 1.0).unit();
    let (hu, hv, _) = frame(ha, UP);
    let qq = |t: f64, x: f64, y: f64| ham_c + ha * t + hu * x + hv * y;
    // shank bone and its knuckle
    f.add(Tube::new(&[qq(-3.4, 0.0, 0.0), qq(0.0, 0.0, 0.0), qq(4.5, 0.0, 0.0)], &[0.9, 0.85, 1.0], false), 0.05);
    for x in [-0.6, 0.6] {
        f.add(Sphere(qq(-3.8, x, 0.0), 0.95), 0.2);
    }
    f.add(
        Displace(
            Tube::new(
                &spline(&[qq(2.9, 0.0, 0.0), qq(5.0, 0.2, 0.0), qq(7.6, 0.5, 0.0), qq(9.6, 0.3, 0.0)], 5),
                &linspace(0.0, 1.0, 16).map(|t| interp(t, &[0.0, 0.3, 0.65, 1.0], &[1.25, 2.3, 3.35, 2.5])).collect::<Vec<_>>(),
                true,
            ),
            |p: V3| 0.7 * lump(p),
            0.2,
        ),
        0.35,
    );
    f.add(Ring(qq(3.1, 0.0, 0.0), ha.unit(), 1.25, 0.38), 0.2); // skin rolled back at the shank
    let bite = qq(8.6, -2.9, -0.9);
    f.sub(Sphere(bite, 1.9), 0.12); // the bite, in three scallops with teeth marks
    for a in [-0.7_f64, 0.0, 0.7] {
        f.sub(Sphere(bite + ha * 1.6 * a.sin() + hu * 0.9 * a.cos(), 1.0), 0.08);
    }
    f.add(Cone(qq(7.6, 0.2, 0.0), qq(9.0, -2.1, -0.6), 0.75, 0.7), 0.1); // bone showing in it
    for (t, ww, a) in [(5.0, 2.35, 0.2), (6.6, 3.05, -0.15)] {
        // strings tied round the joint, biting into it
        f.sub(Ring(qq(t, 0.35, 0.0), (ha + hu * a).unit(), ww, 0.3), 0.25);
        f.add(Ring(qq(t, 0.35, 0.0), (ha + hu * a).unit(), ww, cfg.pick(0.32, 0.42)), 0.05);
    }
    // hands
    let mut ho = Vec::new();
    for (c, ax, rh, sx) in [(club_c, ca, 1.45, -1.0), (ham_c, ha, 0.9, 1.0)] {
        ho.extend(ogre::grip(cfg, c, ax, jt.wrist[sx] - c, rh, Some(jt.wrist[sx]), 1.0));
    }
    f.apply_ops(&ho);
    // head
    // brow underjaw double chin
    f.apply_ops(&vec![
        add(ee(v(0.0, 0.35, 0.15), v(2.0, 2.3, 2.0), None), 0.5),
        add(ee(v(0.0, -0.75, -1.35), v(2.05, 1.75, 1.5), None), 0.6),
        add(ee(v(0.0, -1.8, 0.55), v(1.65, 0.62, 0.45), None), 0.35),
        add(ee(v(0.0, -1.35, -2.35), v(1.75, 1.35, 1.0), None), 0.5),
        add(ee(v(0.0, -0.7, -3.05), v(2.0, 1.5, 0.95), None), 0.35),
    ]);
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 1.35, -1.55, -0.75), v(0.8, 0.75, 0.6), None), 0.35); // cheeks
        f.add(ee(v(sx * 1.75, -1.0, -1.95), v(0.75, 1.0, 0.95), None), 0.4); // jowls
        f.sub(ee(v(sx * 0.8, -2.32, -0.02), v(0.5, 0.5, 0.32), None), 0.12); // eye sockets
        f.add(Sphere(ppp(v(sx * 0.78, -1.86, -0.04)), 0.32 * hs), 0.03);
        f.add(ee(v(sx * 0.8, -2.03, 0.2), v(0.5, 0.26, 0.16), Some(rot(0.0, sx * 10.0, 0.0))), 0.07); // drooping lids
        f.add(ee(v(sx * 0.8, -2.0, -0.32), v(0.46, 0.24, 0.14), None), 0.08);
        // eyebrows
        f.add(
            Tube::new(
                &spline(&[ppp(v(sx * 0.2, -2.32, 0.42)), ppp(v(sx * 0.85, -2.34, 0.7)), ppp(v(sx * 1.6, -1.8, 0.55))], 4),
                &linspace(0.5, 0.36, 9).collect::<Vec<_>>(),
                false,
            ),
            0.25,
        );
        f.add(ee(v(sx * 2.2, 0.25, -0.35), v(0.36, 0.85, 1.15), Some(rot(-10.0, 0.0, -sx * 32.0))), 0.15); // ears
        f.sub(ee(v(sx * 2.55, 0.0, -0.3), v(0.3, 0.42, 0.62), Some(rot(-10.0, 0.0, -sx * 32.0))), 0.1);
        f.add(Sphere(ppp(v(sx * 2.3, 0.0, -1.35)), 0.36 * hs), 0.15);
        // folds from the nose
        f.add(
            Tube::new(
                &spline(&[ppp(v(sx * 0.62, -2.5, -0.85)), ppp(v(sx * 1.2, -2.2, -1.25)), ppp(v(sx * 1.4, -1.95, -1.9))], 3),
                &vec![0.26; 7],
                false,
            ),
            0.3,
        );
    }
    f.add(Cone(ppp(v(0.0, -2.15, 0.25)), ppp(v(0.05, -2.75, -0.55)), 0.4 * hs, 0.62 * hs), 0.18); // nose
    for sx in [-1.0, 1.0] {
        f.add(Sphere(ppp(v(sx * 0.55, -2.5, -0.72)), 0.4 * hs), 0.12);
        f.sub(Sphere(ppp(v(sx * 0.34, -2.85, -1.02)), 0.17 * hs), 0.05);
    }
    f.sub(ee(v(0.0, -2.5, -1.75), v(1.05, 0.75, 0.42), None), 0.1); // slack open mouth
    f.add(ee(v(0.0, -2.05, -2.0), v(0.62, 0.6, 0.2), None), 0.08); // tongue
    f.add(
        Tube::new(
            &[
                ppp(v(-1.15, -2.05, -1.75)),
                ppp(v(-0.6, -2.4, -1.3)),
                ppp(v(0.0, -2.52, -1.22)),
                ppp(v(0.6, -2.4, -1.3)),
                ppp(v(1.15, -2.05, -1.75)),
            ],
            &[0.34, 0.4, 0.42, 0.4, 0.34],
            false,
        ),
        0.1,
    );
    f.add(
        Tube::new(
            &[
                ppp(v(-1.15, -2.05, -1.8)),
                ppp(v(-0.65, -2.55, -2.2)),
                ppp(v(0.0, -2.72, -2.3)),
                ppp(v(0.65, -2.55, -2.2)),
                ppp(v(1.15, -2.05, -1.8)),
            ],
            &[0.36, 0.46, 0.5, 0.46, 0.36],
            false,
        ),
        0.12,
    );
    for [x, ln] in [[-0.72_f64, 0.62_f64], [-0.2, 0.32], [0.5, 0.42], [0.85, 0.55]] {
        // stub teeth in the underjaw
        f.add(
            Cone(
                ppp(v(x, -2.34 + 0.22 * x.abs(), -2.05)),
                ppp(v(x * 1.02, -2.42 + 0.22 * x.abs(), -2.05 + ln)),
                cfg.pick(0.3, 0.4),
                cfg.pick(0.24, 0.36),
            ),
            0.03,
        );
    }
    f.add(Sphere(ppp(v(0.95, -2.3, -2.75)), 0.24 * hs), 0.1); // warts
    f.add(Sphere(ppp(v(-0.42, -2.98, -0.35)), 0.19 * hs), 0.08);
    for z in [0.95_f64, 1.3] {
        // furrows
        f.sub(
            Tube::new(
                &linspace(-0.95, 0.95, 7)
                    .map(|x| {
                        ppp(v(
                            x,
                            -(1.0 - (x / 2.0).powi(2) - ((z - 0.15) / 2.0).powi(2)).max(0.1).sqrt() * 2.3 + 0.33,
                            z + 0.12 * x.abs(),
                        ))
                    })
                    .collect::<Vec<_>>(),
                &vec![0.14; 7],
                false,
            ),
            0.08,
        );
    }
    let head_top = ppp(v(0.0, 0.35, 2.15))[2] - hh;
    for i in 0..26 {
        // lank strands from the crown, bald in front, behind the ears
        let a = PI + (i as f64 - 12.5) * 0.15 + rng.uniform(-0.05, 0.05);
        let mut pts = Vec::new();
        for e in linspace(1.35, -0.35 - 0.25 * (i % 3) as f64, 6) {
            let d = rhh * v(a.sin() * e.cos(), -a.cos() * e.cos(), e.sin());
            let q = f.surface_point(ppp(v(0.0, 0.35, 0.0)), d, 4.3);
            pts.push(q.map_or(ppp(v(0.0, 0.35, 0.0)) + d * 2.15 * hs, |q| q) + d * 0.12);
        }
        let q = pts[pts.len() - 1];
        let out = (q - ppp(v(0.0, 0.35, 0.0))).unit();
        for j in [1.0, 2.0] {
            pts.push(q + out * 0.35 * j - UP * 0.95 * j);
        }
        f.add(
            Tube::new(
                &spline(&pts, 3),
                &linspace(0.0, 1.0, 22)
                    .map(|t| interp(t, &[0.0, 0.6, 1.0], &[0.42, 0.5, cfg.pick(0.36, 0.52)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.08,
        );
    }
    // kilt of hide lappets, hung under the belly
    let zb = pp(v(0.0, 0.2, -0.3));
    for k in 0..13 {
        let a = 2.0 * PI * (k as f64 + 0.5) / 13.0;
        let d = v(a.sin(), -a.cos(), 0.0);
        let Some(p) = f.surface_point(zb, d, 11.0) else { continue };
        let side = d.cross(UP);
        let mut lean: f64 = 0.12;
        for sx in [-1.0, 1.0] {
            // follow the slope of the thigh under it
            let tt = jt.knee[sx] - jt.hip[sx];
            let kd = v(tt[0], tt[1], 0.0);
            lean = lean.max(0.12 + 0.5 * kd.len() / tt[2].abs() * d.dot(kd.unit()).max(0.0).powf(1.5));
        }
        let ll = 6.6 + rng.uniform(-0.7, 0.9);
        f.add(
            ghoul::flap(
                p - d * 0.45,
                side,
                d,
                (ll, 2.4, 3.1),
                cfg.pick(1.15, 1.45) * 1.0_f64.hypot(lean),
                (0.25, 1.5),
                seed + k,
                ghoul::Hang { lean: lean, jag: cfg.pick(0.55, 0.25), ..Default::default() },
            ),
            0.2,
        );
        if !fdm && k % 2 == 0 {
            // crude stitches down the middle
            for j in 0..4 {
                if let Some(q) = f.surface_point(p - d * 1.5 - UP * (2.0 + 1.25 * j as f64), d + v(0.0, 0.0, -0.05), 6.0) {
                    f.add(Cone(q - side * 0.55 + UP * 0.12, q + side * 0.55 - UP * 0.12, 0.2, 0.2), 0.05);
                }
            }
        }
    }
    let bc = pp(v(0.0, 0.2, 0.0));
    let mut ring = Vec::new();
    for a in linspace(0.0, 2.0 * PI, 80 + 1).take(80) {
        let d = rp * v(a.sin(), -a.cos(), -0.16 * a.cos());
        let q = b.surface_point(bc, d, 11.0);
        ring.push(q.map_or(bc + d * 6.0, |q| q));
    }
    let ring = ring;
    let ring = smooth_loop(&ring, 2);
    let nn = ring.len();
    for ph in 0..2 {
        // two-strand rope belt
        let mut pts = Vec::new();
        for i in 0..nn + 1 {
            let q = ring[i % nn];
            let out = (q - bc).unit();
            let ww = 2.0 * PI * (13.0 * i as f64 / nn as f64 + ph as f64 / 2.0);
            pts.push(q + out * (0.35 + 0.42 * ww.cos()) + UP * 0.42 * ww.sin());
        }
        f.add(Tube::new(&pts, &vec![0.62; pts.len()], false), 0.05);
    }
    // cooking pot at his left hip, on a loop of the rope
    let pq = ring[19] + (ring[19] - bc).unit() * 2.5 - UP * 3.4;
    f.add(Cone(ring[19] + UP * 0.2, pq + UP * 2.1, 0.55, 0.55), 0.1);
    f.add(Ellipsoid(pq, v(2.35, 2.35, 2.05), M3::ID), 0.1);
    f.add(Ring(pq + UP * 1.55, UP.unit(), 1.75, 0.46), 0.08);
    f.add(Ring(pq + UP * 1.5, (ring[19] - bc).unit().cross(UP).unit(), 1.75, cfg.pick(0.36, 0.55)), 0.08);
    f.sub(Ellipsoid(pq + UP * 2.4, v(1.25, 1.25, 1.5), M3::ID), 0.1);
    // the fence he walked through: a standing post, a snapped one, rails (one under his front foot)
    let beam = |f: &mut Field, a: V3, c: V3, ww: f64, tt: f64, seedd: u64| {
        let (a, c) = (a, c);
        let ax = (c - a).unit();
        let (u, vv, _) = frame(ax, UP);
        let mm = M3([u, vv, ax]);
        let ll = (c - a).len();
        let n1 = Noise2::new(1.0, seedd);
        let grain = move |p: V3| {
            let (dx, dy, dz) = (p[0] - a[0], p[1] - a[1], p[2] - a[2]);
            let t = dx * ax[0] + dy * ax[1] + dz * ax[2];
            let q = dx * u[0] + dy * u[1] + dz * u[2] + 0.7 * (dx * vv[0] + dy * vv[1] + dz * vv[2]);
            0.09 * n1.at(q * 2.6, t * 0.25)
        };
        f.add(Displace(Cuboid((a + c) / 2.0, v(ww, tt, ll / 2.0), 0.22, mm), grain, 0.12), 0.08);
        ax
    };
    beam(&mut f, v(16.6, -13.6, gg - 1.2), v(17.2, -14.0, gg + 9.4), 1.05, 1.05, 11);
    f.add(Cone(v(17.2, -14.0, gg + 9.2), v(17.25, -14.05, gg + 10.6), 1.05, cfg.pick(0.3, 0.5)), 0.1);
    beam(&mut f, v(18.6, -13.8, gg + 6.6), v(10.6, -16.9, gg + 5.3), 0.85, cfg.pick(0.55, 0.65), 12); // upper rail, broken off
    for q in [[0.0, 0.35], [0.25, -0.35]] {
        f.add(
            Cone(
                v(10.9, -16.8, gg + 5.35 + q[1]),
                v(9.2 + q[0], -17.4, gg + 5.0 + q[1] * 1.6),
                cfg.pick(0.42, 0.55),
                cfg.pick(0.28, 0.5),
            ),
            0.1,
        );
    }
    beam(&mut f, v(19.4, -9.5, gg + 0.45), v(0.2, -11.6, gg + 0.35), 0.6, 1.0, 13); // rail trodden into the ground
    beam(&mut f, v(-3.6, -17.6, gg - 1.0), v(-3.9, -17.2, gg + 3.4), 1.05, 1.05, 14); // snapped post
    for i in 0..4 {
        let a = i as f64 * 1.57 + 0.5;
        f.add(
            Cone(
                v(-3.9 + 0.6 * a.cos(), -17.2 + 0.6 * a.sin(), gg + 3.0),
                v(-3.9 + 0.75 * a.cos(), -17.2 + 0.75 * a.sin(), gg + 4.2 + 0.9 * (i % 2) as f64),
                cfg.pick(0.45, 0.55),
                cfg.pick(0.26, 0.5),
            ),
            0.1,
        );
    }
    beam(&mut f, v(-5.2, -19.6, gg + 0.4), v(-15.6, -13.6, gg + 0.5), 0.6, 0.95, 15);
    // pumpkins, one squashed
    let pumpkin = |f: &mut Field, c: V3, rrr: f64, flat: f64, tilt: V3| {
        let c = c;
        let mm = {
            let r = tilt;
            rot(r[0], r[1], r[2])
        };
        let ribs = move |p: V3| {
            let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
            let a =
                (mm.0[1][0] * dx + mm.0[1][1] * dy + mm.0[1][2] * dz).atan2(mm.0[0][0] * dx + mm.0[0][1] * dy + mm.0[0][2] * dz);
            0.3 * (1.0 - (4.5 * a).sin().abs()).powi(2) - 0.03
        };
        f.add(Displace(Ellipsoid(c, v(rrr, rrr, rrr * flat), mm), ribs, 0.3), 0.1);
        f.sub(Ellipsoid(c + mm * v(0.0, 0.0, rrr * flat), v(0.8, 0.8, 0.35), mm), 0.25);
        f.add(
            Tube::new(
                &[
                    c + mm * v(0.0, 0.0, rrr * flat - 0.6),
                    c + mm * v(0.15, 0.0, rrr * flat + 0.5),
                    c + mm * v(0.7, 0.1, rrr * flat + 1.1),
                ],
                &[0.5, 0.45, cfg.pick(0.42, 0.55)],
                false,
            ),
            0.12,
        );
    };
    pumpkin(&mut f, v(-16.4, -5.6, gg + 1.7), 2.7, 0.78, v(8.0, -10.0, 0.0));
    pumpkin(&mut f, v(-18.6, -0.4, gg + 1.2), 2.0, 0.78, v(0.0, 18.0, 40.0));
    pumpkin(&mut f, v(-12.6, -8.6, gg + 1.0), 1.7, 0.78, v(-20.0, 0.0, 10.0));
    let sq = v(1.6, -20.2, gg + 0.3); // burst: shards of rind round a pulp
    f.add(Displace(Ellipsoid(sq, v(2.1, 1.5, 0.8), M3::ID), lump, 0.25), 0.3);
    for i in 0..5 {
        let a = i as f64 * 1.26 + 0.4;
        let d = v(a.cos(), a.sin() * 0.75, 0.0);
        f.add(Ellipsoid(sq + d * 2.2 + UP * 0.5, v(1.15, cfg.pick(0.5, 0.62), 1.0), rot(28.0, 0.0, a.to_degrees() + 90.0)), 0.15);
    }
    // cask on its side, staves and hoops, stove in at the top
    let (cc, cd) = (v(15.2, 8.6, gg + 3.0), v(0.75, 1.0, 0.03).unit());
    let (cx, cy, _) = frame(cd, UP);
    let r_at = |t: f64| 3.35 - 0.62 * (t / 5.0).powi(2);
    let cask = |p: V3| {
        let (dx, dy, dz) = (p[0] - cc[0], p[1] - cc[1], p[2] - cc[2]);
        let t = dx * cd[0] + dy * cd[1] + dz * cd[2];
        let (pppp, qqq) = (dx * cx[0] + dy * cx[1] + dz * cx[2], dx * cy[0] + dy * cy[1] + dz * cy[2]);
        let rad = (pppp * pppp + qqq * qqq).sqrt();
        let a = qqq.atan2(pppp);
        let stave = 0.2 * (1.0 - (7.0 * a).sin().abs() / 0.22).clamp(0.0, 1.0);
        let hoop = ((0.62 - (t.abs() - 1.7).abs().min((t.abs() - 4.1).abs())) / 0.24).clamp(0.0, 1.0);
        let side = rad - r_at(t) + (1.0 - hoop) * stave - 0.28 * hoop;
        let plank = 0.18 * (1.0 - (pppp * 2.0).sin().abs() / 0.25).clamp(0.0, 1.0);
        let recess = (rad - r_at(4.4) + 0.7).max(4.35 - plank - t.abs()); // the heads, sunk inside the chime
        side.max(t.abs() - 4.9).max(-recess) * 0.9
    };
    f.add(Func(cask, cc - V3::splat(6.5), cc + V3::splat(6.5)), 0.05);
    let hole = cc + UP * 3.2 - cd * 0.2;
    f.sub(Displace(Ellipsoid(hole, v(1.7, 2.0, 1.9), M3::ID), |p: V3| 3.0 * lump(p), 0.7), 0.05);
    f.add(Displace(Ellipsoid(cc + v(4.2, 1.6, -3.0), v(3.0, 2.8, 0.45), M3::ID), lump, 0.25), 0.3); // what ran out of it
    // gnawed ribs and a pitchfork
    let sp = vec![v(-15.8, 9.0, gg + 0.5), v(-13.6, 12.6, gg + 0.75), v(-10.6, 15.6, gg + 0.55)];
    f.add(Tube::new(&spline(&sp, 6), &vec![0.75; 13], false), 0.15);
    for q in spline(&sp, 6).into_iter().skip(1).step_by(2) {
        f.add(Sphere(q + UP * 0.45, 0.62), 0.12);
        for sg in [-1.0, 1.0] {
            let d = v(-0.75, 0.66, 0.0).unit() * sg;
            f.add(
                Tube::new(
                    &spline(&[q, q + d * 1.7 + UP * 1.5, q + d * 3.2 + UP * 0.9, q + d * 3.7 - UP * 0.6], 4),
                    &linspace(cfg.pick(0.46, 0.58), cfg.pick(0.4, 0.55), 13).collect::<Vec<_>>(),
                    false,
                ),
                0.12,
            );
        }
    }
    let (p0, p1) = (v(5.0, 19.9, gg + 0.45), v(-7.0, 19.4, gg + 0.75));
    f.add(Tube::new(&[p0, p1], &[0.55, 0.55], false), 0.1);
    let pd = (p1 - p0).unit();
    let ps = pd.cross(UP).unit();
    f.add(Cone(p1 - ps * 1.5, p1 + ps * 1.5, 0.52, 0.52), 0.12);
    for ww in [-1.5, 0.0, 1.5] {
        f.add(
            Tube::new(
                &[p1 + ps * ww, p1 + ps * ww * 1.05 + pd * 2.2 + UP * 0.1, p1 + ps * ww + pd * 4.0 - UP * 0.35],
                &[vec![cfg.pick(0.45, 0.55); 2], vec![cfg.pick(0.32, 0.5)]].concat(),
                false,
            ),
            0.08,
        );
    }
    // trampled ground: ruts and churned earth, deepest round the feet
    let (n2, n3) = (Noise2::new(5.0, seed + 5), Noise2::new(1.5, seed + 6));
    let ground = |p: V3| {
        let mut vv = 0.3 * n2.at(p[0], p[1]) + 0.13 * n3.at(p[0], p[1]);
        for sx in [-1.0, 1.0] {
            let an = jt.ankle[sx];
            let d = ((p[0] - an[0]).powi(2) + (p[1] - an[1] + 2.0).powi(2)).sqrt();
            vv = vv + 0.55 * (-((d - 5.4) / 1.1).powi(2)).exp();
        }
        let rrr = (p[0] * p[0] + p[1] * p[1]).sqrt();
        (p[2] - (gg + 0.18 + vv - 1.6 * ((rrr - r_top + 2.6) / 2.2).clamp(0.0, 1.0).powi(2))) * 0.75
    };
    f.add(Func(ground, v(-rr, -rr, hh - 0.6), v(rr, rr, hh + 2.2)), 0.22);
    for _ in 0..26 {
        // clods
        let (a, rrr) = (rng.uniform(0.0, 6.28), 22.5 * rng.uniform(0.03, 1.0).sqrt());
        let q = rng.uniform(0.45, 0.95);
        f.add(
            Displace(
                Ellipsoid(
                    v(rrr * a.cos(), rrr * a.sin(), gg + 0.35),
                    v(q * 1.3, q, q * 0.8),
                    rot(0.0, 0.0, rng.uniform(0.0, 180.0)),
                ),
                lump,
                0.25,
            ),
            0.15,
        );
    }
    // clip to the base
    f.floor(hh - 0.6);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.3) - 0.6 * ((p[2] - zz(6.0)) / 6.0).clamp(0.0, 1.0)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = grounded(f.to_solid()?, 0.5, hh);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}
