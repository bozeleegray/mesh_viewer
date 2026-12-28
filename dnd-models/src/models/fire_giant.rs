//! Fire Giant, Huge, on the 50 mm Large base (#1126): a smith-warlord striding off his forge floor, burning
//! greatsword raised in the right fist, a throwing hammer swinging low from the left.
use crate::bases::{Style, base_dims, one_body, textured_base};
use crate::geom::{M3, Pair, UP, V3, interp, linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::fiend::tongue;
use crate::kits::monster::num::{Cells, nearest};
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::prims::{Inter, Plane};
use crate::kits::undead::spline;
use crate::kits::{ghoul, monster, pose};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube, add, smin, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// A hanging defence of n overlapping lames: from `top` along d, s its width axis; each lame steps out over
/// the next, the last one ends in a shallow point. A raised keel runs down the middle.
fn lames(top: V3, s: V3, d: V3, w0: f64, w1: f64, ll: f64, n: f64, t: f64, cup: f64) -> impl Prim {
    let d = d.unit();
    let s = (s - d * s.dot(d)).unit();
    let nn = s.cross(d);
    let fn_ = move |p: V3| {
        let (px, py, pz) = (p[0] - top[0], p[1] - top[1], p[2] - top[2]);
        let [u, vv, w] = [s, d, nn].map(|e| px * e[0] + py * e[1] + pz * e[2]);
        let q = (vv / ll).clamp(0.0, 0.9999) * n;
        let fr = q - q.floor();
        let hw = w0 + (w1 - w0) * (vv / ll).clamp(0.0, 1.0);
        let rim = (1.0 - (u.abs() - hw + 0.42).abs() / 0.36).clamp(0.0, 1.0);
        let out = w + cup * u * u - 0.36 * fr - 0.22 * rim - 0.28 * (1.0 - u.abs() / 0.5).clamp(0.0, 1.0);
        let end = vv - ll + 0.09 * u * u;
        (out - t / 2.0).max(-w - cup * u * u - t / 2.0).max((u.abs() - hw).max((-vv).max(end))) * 0.8
    };
    let abs = |a: V3| V3(a.0.map(f64::abs));
    let ext = abs(s) * (w0.max(w1) + 0.2) + abs(d) * ll / 2.0 + abs(nn) * (t + 1.0 + cup * w0.max(w1).powi(2));
    let c = top + d * ll / 2.0;
    Func(fn_, c - ext, c + ext)
}

/// The giant's anvil: spread foot, waist, face with a hardie hole, horn; a half-forged blade lies across it.
fn anvil(cfg: &Cfg, ops: &mut Vec<Op>, c: V3, yaw: f64) {
    let mm = rot(0.0, 0.0, yaw);
    let q = |x: f64, y: f64, z: f64| c + mm * v(x, y, z);
    ops.push(add(Cuboid(q(0.0, 0.0, 0.9), v(3.6, 2.5, 1.1), 0.3, mm), 0.05));
    ops.push(add(Cuboid(q(0.0, 0.0, 2.6), v(2.0, 1.5, 1.9), 0.3, mm), 0.9));
    ops.push(add(Cuboid(q(-0.3, 0.0, 5.2), v(4.0, 1.9, 1.25), 0.25, mm), 0.7));
    ops.push(add(Cone(q(3.2, 0.0, 5.3), q(7.2, 0.0, 6.0), 1.35, cfg.pick(0.45, 0.6)), 0.3));
    ops.push(sub(Cuboid(q(-3.3, 0.5, 6.6), v(0.4, 0.4, 0.6), 0.05, mm), 0.03));
    let (u, vv) = (mm * v(0.25, 0.97, 0.0), mm * v(0.97, -0.25, 0.0));
    let t = cfg.pick(0.9, 1.2);
    ops.push(add(
        monster::arms::Plate::new(
            q(0.2, 0.0, 6.6),
            u,
            vv,
            &[[-4.6, -0.55], [3.2, -0.95], [4.9, 0.0], [3.2, 0.95], [-4.6, 0.55]],
            t,
            None,
            0.0,
            None,
            0.08,
        ),
        0.05,
    ));
}

/// Basalt floor: polygonal column tops at stepped heights with open joints, and a lava channel through them.
fn floor(cfg: &Cfg, hh: f64, r_top: f64, seed: u64, grid: &Field, feet: &[[f64; 4]], tall: &[V3]) -> Field {
    let mut rng = Rng::new(seed);
    let a = 4.3;
    let pts = (-8..9)
        .flat_map(|i| (-8..9).map(move |j| [(i as f64 + 0.5 * f64::from(i32::rem_euclid(j, 2))) * a, j as f64 * a * 0.866]))
        .collect::<Vec<_>>();
    let pts = pts
        .into_iter()
        .map(|q| V3([q[0] + rng.uniform(-0.16, 0.16) * a, q[1] + rng.uniform(-0.16, 0.16) * a, 0.0]))
        .collect::<Vec<_>>();
    let mut ht = pts.iter().map(|_| rng.choice(&[0.8, 1.15, 1.5, 1.85])).collect::<Vec<_>>();
    for &[x, y, r, z] in feet {
        for (q, t) in pts.iter().zip(&mut ht) {
            if (q[0] - x).hypot(q[1] - y) < r {
                *t = z;
            }
        }
    }
    for &V3([x, y, z]) in tall {
        ht[nearest(&pts, v(x, y, 0.0)).0] = z;
    }
    let tree = Cells::new(&pts, a);
    let (n1, n2) = (Noise2::new(1.4, seed + 1), Noise2::new(4.0, seed + 2));
    let joint = cfg.pick(0.42, 0.55);
    let chan = |xx: f64, yy: f64| {
        // signed distance to the lava's bank: a stream from the front left to the right rim
        let yc = -14.2 + 0.17 * xx + 1.6 * (0.26 * xx + 0.6).sin();
        [(yy - yc).abs() - (2.7 + 0.7 * n2.at(xx, yy)), yy - yc]
    };
    let fn_ = |p: V3| {
        let (xxx, yyy) = (p[0], p[1]);
        let near = tree.nearest::<2>(v(xxx, yyy, 0.0));
        let gap = (near[1].1.powi(2) - near[0].1.powi(2)) / (2.0 * (pts[near[1].0] - pts[near[0].0]).len());
        let top = ht[near[0].0] + 0.07 * n1.at(xxx, yyy) - 0.35 * (1.0 - gap / 0.45).clamp(0.0, 1.0);
        let r = xxx.hypot(yyy);
        let top = top.min(0.05 + 1.3 * (r_top - 0.5 - r).clamp(0.0, 40.0) + 30.0 * (r_top - 1.8 - r).clamp(0.0, 1.0));
        let [cd, vv] = chan(xxx, yyy);
        let rock = (p[2] - hh - top).max(joint * 0.5 - gap);
        let rock = rock.min(p[2] - hh - 0.05); // floor of the joints
        let rope =
            0.3 * (2.6 * xxx + 1.1 * vv * vv * 0.35 + 1.5 * n2.at(xxx * 0.8, yyy * 0.8)).sin() * (-cd / 0.8).clamp(0.0, 1.0);
        let lava = p[2] - hh - 0.35 - rope - 0.15 * n1.at(xxx * 0.6, yyy * 0.6);
        let out = if cd > 0.0 { rock } else { lava };
        let bank = (-cd - 0.45).max(p[2] - hh - 0.95 - 0.25 * n1.at(xxx, yyy)); // chilled crust along the bank
        let bank = bank.max(cd - cfg.pick(0.45, 0.7));
        let out = out.min(bank);
        (out.max(hh - 0.7 - p[2]) * 0.75).clamp(-1.5, 1.5)
    };
    let mut g = grid.like();
    g.map(|p, _| fn_(p));
    // round off arrises, and slivers left where the lava cuts a column
    g.blur(cfg.pick(0.1, 0.3) / grid.h);
    g
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1126;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(diam);
    let fdm = cfg.fdm;
    let h = cfg.vox(0.176);
    let at_z = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let gg = Pair([1.4, 1.4]);
    let pose = Pose {
        scale: 1.5,
        pelvis: v(0.0, 1.8, at_z(18.9)),
        pelvis_rot: v(3.0, 0.0, -7.0),
        chest_rot: v(7.0, 2.0, 14.0),
        head_rot: v(4.0, 0.0, -4.0),
        head_scale: 1.3,
        span_mul: 1.32,
        arm_mul: 1.12,
        leg_mul: 0.87,
        ankle: Sides(v(-7.4, -4.4, at_z(gg[-1.0] + 2.2)), v(7.6, 5.6, at_z(gg[1.0] + 2.2))),
        knee_pole: Sides(v(-0.35, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        toe: Sides(v(-0.25, -1.0, 0.0), v(0.6, -1.0, 0.0)),
        hand: Sides(v(-15.6, -6.6, at_z(27.0)), v(15.6, -4.6, at_z(17.4))),
        elbow_pole: Sides(v(-0.8, 0.5, -0.9), v(1.0, 0.8, 0.1)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, hs, rc, rp, rh) = (jt.s, jt.hs, jt.rc, jt.rp, jt.rh);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let pp = |q: V3| jt.pelvis + rp * (q * s);
    let ppp = |q: V3| jt.head + rh * (q * hs);
    let ee = |q: V3, r: V3, mm: Option<M3>| Ellipsoid(ppp(q), r * hs, mm.map_or(rh, |mm| rh * mm));
    let mut f = Field::new(v(-rr - 0.5, -rr - 0.5, hh - 0.7), v(rr + 0.5, rr + 0.5, at_z(58.0)), h);
    // torso: breastplate and back plate over waist hoops
    let mut ops = pose::torso(&jt, 1.0, 1.27);
    ops.push(add(Ellipsoid(pc(v(0.0, -0.5, 0.3)), v(3.7, 2.6, 2.7) * s, rc), 1.0));
    for sx in [-1.0, 1.0] {
        ops.extend(pose::leg(&jt, sx, 1.22));
    }
    f.apply_ops(&ops);
    f.ripple(1.4, |ww| {
        let q = rc.inv(ww - jt.chest) / s;
        let zp = rp.inv(ww - jt.pelvis)[2];
        let arch = -1.75 + 0.05 * q[0].powi(2); // lower edge of the breastplate, dipping to the middle
        let dz = q[2] - arch;
        let up = dz > 0.0;
        let keel = (1.0 - q[0].abs() / 0.42).clamp(0.0, 1.0);
        let hoop = (-dz / 0.95).clamp(0.0, 9.0);
        let mut rel = if up {
            // raised border and keel
            0.62 + 0.3 * (1.0 - (dz - 0.24).abs() / 0.2).clamp(0.0, 1.0) + 0.38 * keel
        } else {
            0.52 * (hoop - hoop.floor()) // each hoop flares out over the next
        };
        if !fdm && up {
            // an engraved line inside the border
            rel -= 0.22 * (1.0 - (dz - 0.68).abs() / 0.12).clamp(0.0, 1.0);
        }
        let m = ((zp + 0.2) / 0.6).clamp(0.0, 1.0)
            * ((9.4 - q[0].hypot(q[1]) * s) / 0.8).clamp(0.0, 1.0)
            * ((3.1 - q[2]) / 0.4).clamp(0.0, 1.0);
        -((rel - 0.1) * m * cfg.pick(1.0, 0.85))
    });
    // rivets along the border
    for a in linspace(0.0, 2.0 * PI, 26 + 1).take(26) {
        let d = rc * v(a.sin(), -a.cos(), 0.0);
        if let Some(p) = f.surface_point(pc(v(0.0, 0.0, -1.35 + 0.2 * a.sin().abs().powi(2))), d, 10.0) {
            f.add(Sphere(p, cfg.pick(0.32, 0.42)), 0.04);
        }
    }
    // arms
    let mut arms = pose::arm(&jt, -1.0, 1.25, false);
    arms.extend(pose::arm(&jt, 1.0, 1.25, false));
    f.apply_ops(&arms);
    for sx in [-1.0, 1.0] {
        let (sh, el) = (jt.sh[sx], jt.elbow[sx]);
        let ax = (el - sh).unit();
        let ln = (el - sh).len();
        let fr = ax.cross((jt.wrist[sx] - el).unit()).cross(ax).unit();
        let mm = M3([fr.cross(ax), fr, ax]);
        f.add(Ellipsoid(sh + ax * ln * 0.6 + fr * 0.7, v(1.6, 1.5, 2.5), mm), 0.3);
        f.add(Ellipsoid(sh + ax * ln * 0.55 - fr * 0.7, v(1.6, 1.4, 2.8), mm), 0.3);
    }
    // leather skirt and tassets
    let zb = pp(v(0.0, 0.0, 0.3));
    for k in 0..13 {
        let a = (-7.0 - 180.0 + 360.0 * (k as f64 + 0.5) / 13.0).to_radians();
        let d = v(a.sin(), -a.cos(), 0.0);
        if let Some(p) = f.surface_point(zb, d, 10.0) {
            f.add(
                ghoul::flap(
                    p - d * 0.4,
                    d.cross(UP),
                    d,
                    (7.4, 1.6, 2.05),
                    cfg.pick(1.15, 1.35),
                    (0.14, 1.2),
                    seed + k,
                    ghoul::Hang { lean: 0.22 + 0.2 * (-d[1]).max(0.0), jag: 0.12, ..Default::default() },
                ),
                0.25,
            );
        }
    }
    for (deg, ll, w) in [
        (-38.0_f64, 7.4, 2.35),
        (38.0, 7.4, 2.35),
        (-92.0, 6.8, 2.2),
        (92.0, 6.8, 2.2),
        (-146.0, 6.4, 2.2),
        (146.0, 6.4, 2.2),
        (0.0, 5.4, 1.35),
        (180.0, 5.4, 1.5),
    ] {
        let a = (deg - 7.0).to_radians();
        let d = v(a.sin(), -a.cos(), 0.0);
        let Some(p) = f.surface_point(pp(v(0.0, 0.0, 0.55)), d, 10.0) else { continue };
        // hang clear of whatever lies below: lean out until the lower end is on the surface
        let lo = f.surface_point(pp(v(0.0, 0.0, 0.55)) - UP * ll * 0.8, d, 14.0);
        let o = lo.map_or(0.2, |lo| (((lo - p).dot(d) + 0.3) / (ll * 0.8)).clamp(0.12, 0.85));
        f.add(
            lames(
                p + d * 0.1,
                d.cross(UP),
                d * o - UP,
                w,
                w * 1.12,
                ll,
                if ll > 6.0 { 4.0 } else { 3.0 },
                cfg.pick(1.1, 1.6),
                0.05,
            ),
            0.08,
        );
    }
    // belt
    let bc = pp(v(0.0, 0.0, 1.05));
    let ring = linspace(0.0, 2.0 * PI, 49).map(|a| f.surface_point(bc, rp * v(a.sin(), -a.cos(), 0.0), 8.5)).collect::<Vec<_>>();
    let ring = ring.into_iter().flatten().collect::<Vec<_>>();
    for dzz in [-0.55, 0.0, 0.55] {
        f.add(
            Tube::new(
                &ring.iter().copied().map(|p| p + UP * dzz).collect::<Vec<_>>(),
                &vec![if dzz == 0.0 { 0.78 } else { 0.62 }; ring.len()],
                false,
            ),
            0.08,
        );
    }
    let fw = (rp * v(0.0, -1.0, 0.0)).unit();
    let sd = fw.cross(UP);
    let bp = ring[0] + fw * 0.45;
    f.add(Cone(bp - fw * 0.6, bp + fw * 0.1, 2.0, 1.85), 0.06);
    f.add(Ring(bp + fw * 1.3, fw.unit(), 1.75, 0.4), 0.08);
    let fl =
        vec![[0.0, 1.35], [0.55, 0.35], [0.95, 0.55], [0.75, -0.55], [0.0, -1.1], [-0.75, -0.55], [-0.95, 0.55], [-0.55, 0.35]];
    // flame badge
    f.add(monster::arms::Plate::new(bp + fw * 1.75, sd, UP, &fl, cfg.pick(0.9, 1.1), None, 0.0, None, 0.08), 0.08);
    // greaves, knee cops, sabatons
    for sx in [-1.0, 1.0] {
        let (an, kn, toe) = (jt.ankle[sx], jt.knee[sx], jt.toe[sx].zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit());
        let (bo, _) = pose::boot_ops(&Joints { s: 1.3 * s, ..jt }, sx, false, 0.45, at_z(gg[sx]) - 0.05);
        f.apply_ops(&bo);
        let ax = (kn - an).unit();
        let ln = (kn - an).len();
        let fr = (toe - ax * toe.dot(ax)).unit();
        let side = ax.cross(fr);
        f.add(Cone(an + ax * 0.2, an + ax * ln * 0.45, 1.75, 2.35), 0.2);
        f.add(Cone(an + ax * ln * 0.45, an + ax * ln * 0.82, 2.35, 2.15), 0.2);
        f.add(Cone(an + ax * 0.6 + fr * 1.35, an + ax * ln * 0.8 + fr * 1.95, 0.55, 0.65), 0.35); // keel
        f.add(Ring(an + ax * 0.5, ax.unit(), 1.95, 0.42), 0.12);
        f.add(Ring(an + ax * ln * 0.78, ax.unit(), 2.3, 0.45), 0.12);
        for sg in [-1.0, 1.0] {
            // straps' rivets
            for t in [0.25, 0.5] {
                if let Some(p) = f.surface_point(an + ax * ln * t, (fr + side * sg * 1.3).unit(), 5.0) {
                    f.add(Sphere(p, cfg.pick(0.32, 0.42)), 0.04);
                }
            }
        }
        let kc = kn + fr * 0.8;
        let mk = M3([side, fr, ax]);
        f.add(Ellipsoid(kc, v(2.35, 2.05, 2.25), mk), 0.1);
        f.add(Cone(kc + fr * 1.5, kc + fr * 3.1 + ax * 0.35, 1.0, cfg.pick(0.35, 0.55)), 0.35);
        for [t, rrr] in [[-1.0, 2.05], [1.0, 2.05]] {
            f.add(Ring(kc + ax * t, ax.unit(), rrr - 0.12, 0.34), 0.08);
        }
        let o = side * (if side[0] * sx > 0.0 { 1.0 } else { -1.0 });
        let fan = vec![[0.0, -1.5], [1.6, -2.0], [2.1, -0.7], [1.75, 0.0], [2.1, 0.8], [1.6, 2.0], [0.0, 1.5]];
        f.add(
            monster::arms::Plate::new(
                kc + o * 1.5 - fr * 0.1,
                (o - fr * 0.35).unit(),
                ax,
                &fan,
                cfg.pick(0.95, 1.4),
                None,
                0.0,
                None,
                0.08,
            ),
            0.15,
        );
        // sabaton lames: stepped relief along the foot
        f.ripple(0.8, |ww| {
            let rel = ww - an;
            let (vv, u) = (rel.dot(toe), rel.dot(toe.cross(UP)));
            let z = ww[2] - at_z(gg[sx]);
            let w = if z < 4.2 {
                ((vv - 1.0) / 0.4).clamp(0.0, 1.0)
                    * ((6.6 - vv) / 0.3).clamp(0.0, 1.0)
                    * ((2.6 - u.abs()) / 0.3).clamp(0.0, 1.0)
                    * ((z - 0.35) / 0.3).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let c = (vv + 0.1 * u * u) / 1.15;
            -(w * cfg.pick(0.42, 0.34) * (c - c.floor() - 0.4))
        });
    }
    // pauldrons: lames of revolution about the shoulder axis, the lower ones tucked under the upper
    for sx in [-1.0, 1.0] {
        let (sh, el) = (jt.sh[sx], jt.elbow[sx]);
        let ax = ((el - sh).unit() + v(sx * 0.75, 0.0, 0.15)).unit();
        let e1 = ax.cross(v(0.0, 1.0, 0.1)).unit();
        let e2 = ax.cross(e1);
        let mm = M3([e1, e2, ax]);
        let c0 = sh + UP * 0.5 - ax * 0.4;
        for (j, [off, rrrr, ll, cut]) in
            [[2.5, 3.35, 3.4, 1.5], [1.3, 3.75, 3.4, 1.4], [0.0, 4.2, 3.7, 1.2]].into_iter().enumerate()
        {
            let c = c0 + ax * off;
            f.add(Inter(Ellipsoid(c, v(rrrr, rrrr, ll), mm), Plane(c + ax * cut, ax.unit()), 0.15), 0.05);
            let rrr = rrrr * (1.0 - (cut / ll).powi(2)).sqrt();
            f.add(Ring(c + ax * (cut - 0.1), ax.unit(), rrr - 0.05, cfg.pick(0.42, 0.52)), 0.1);
            let nr = 16;
            for i in 0..nr {
                let a = 2.0 * PI * (i as f64 + 0.5 * (j % 2) as f64) / nr as f64;
                let zz = cut - 1.0;
                f.add(
                    Sphere(
                        c + ax * zz + (e1 * a.cos() + e2 * a.sin()) * rrrr * (1.0 - (zz / ll).powi(2)).sqrt(),
                        cfg.pick(0.3, 0.42),
                    ),
                    0.04,
                );
            }
        }
        // three spikes along the crest
        for [a, ll] in [[-0.75_f64, 2.6_f64], [0.0, 3.4], [0.75, 2.6]] {
            let d =
                ((UP - ax * UP.dot(ax)).unit() * a.cos() + ax.cross((UP - ax * UP.dot(ax)).unit()) * a.sin() + ax * 0.25).unit();
            if let Some(p) = f.surface_point(c0, d, 8.0) {
                f.add(Ring(p + d * 0.05, d.unit(), 0.95, 0.35), 0.1);
                f.add(Cone(p - d * 0.4, p + d * ll, 0.95, cfg.pick(0.34, 0.55)), 0.1);
            }
        }
    }
    // gorget
    for [t, rrrr] in [[-0.5, 3.5], [0.35, 3.1], [1.1, 2.75]] {
        f.add(Ring(jt.neck + rc * v(0.0, -0.1, t) * 1.0, (rc * v(0.0, -0.25, 1.0)).unit(), rrrr, 0.6), 0.2);
    }
    // gauntlets
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let ax = (wr - el).unit();
        let ln = (wr - el).len();
        let (aa, bb) = (el + ax * ln * 0.36, el + ax * ln * 0.97);
        f.add(Cone(aa, bb, 2.25, 1.55), 0.05);
        for (t, rrrr, w) in [(-0.55, 2.35, 0.5), (0.3 * ln, 2.0, 0.34), (0.61 * ln, 1.6, 0.42)] {
            f.add(Ring(aa + ax * t, ax.unit(), rrrr, w), 0.1);
        }
        let e1 = ax.cross(v(0.2, 0.3, 1.0)).unit();
        let e2 = ax.cross(e1);
        for i in 0..10 {
            let a = 2.0 * PI * i as f64 / 10.0;
            f.add(Sphere(aa + ax * 0.7 + (e1 * a.cos() + e2 * a.sin()) * 2.12, cfg.pick(0.32, 0.42)), 0.04);
        }
        f.add(Ellipsoid(el - ax * 0.1, v(1.95, 1.95, 1.95), M3::ID), 0.15); // elbow cop
        let o = ((el - jt.sh[sx]).unit() - ax).unit();
        f.add(Cone(el + o * 1.3, el + o * 3.0, 0.9, cfg.pick(0.36, 0.55)), 0.3);
    }
    // greatsword in the right fist
    let hand = jt.hand[-1.0];
    let ax = v(-0.17, -0.06, 1.0).unit();
    let bd = (v(1.0, -0.42, 0.0) - ax * v(1.0, -0.42, 0.0).dot(ax)).unit();
    let nrm = ax.cross(bd);
    let rs = 0.85;
    f.add(Cone(hand - ax * 5.6, hand + ax * 3.0, rs, rs), 0.0);
    for zz in arange(-4.6, 2.6, cfg.pick(0.62, 1.1)).collect::<Vec<_>>() {
        f.add(Ring(hand + ax * zz, (ax + bd * 0.18).unit(), rs + 0.02, cfg.pick(0.25, 0.36)), 0.05);
    }
    f.add(Sphere(hand - ax * 6.3, 1.4), 0.1);
    f.add(Ring(hand - ax * 6.3, nrm.unit(), 1.25, 0.4), 0.08);
    let g = hand + ax * 3.4;
    f.add(
        monster::arms::Plate::new(
            g,
            bd,
            ax,
            &[
                [-4.6, 0.9],
                [-4.9, -0.2],
                [-3.6, -0.75],
                [3.6, -0.75],
                [4.9, -0.2],
                [4.6, 0.9],
                [3.4, 0.45],
                [1.6, 0.95],
                [-1.6, 0.95],
                [-3.4, 0.45],
            ],
            1.7,
            None,
            0.0,
            None,
            0.2,
        ),
        0.08,
    );
    f.add(Sphere(g + nrm * 0.6, 0.85), 0.1);
    f.add(Sphere(g - nrm * 0.6, 0.85), 0.1);
    let bl = 23.0;
    let blade = vec![[-1.75, 0.3], [1.75, 0.3], [1.95, 3.0], [2.15, bl - 5.0], [0.0, bl], [-2.15, bl - 5.0], [-1.95, 3.0]];
    f.add(
        monster::arms::Plate::new(
            g,
            bd,
            ax,
            &blade,
            cfg.pick(1.45, 1.8),
            Some(cfg.pick(0.5, 1.1)),
            1.3,
            Some(&[vec![false], vec![true; 6]].concat()),
            0.08,
        ),
        0.1,
    );
    for face in [-1.0, 1.0] {
        f.sub(
            Cone(
                g + ax * 2.5 + nrm * face * cfg.pick(0.95, 1.15),
                g + ax * (bl - 7.0) + nrm * face * cfg.pick(0.95, 1.15),
                0.5,
                0.5,
            ),
            0.05,
        );
    }
    let mut fo = Vec::new();
    for sg in [-1.0, 1.0] {
        for (j, t) in linspace(3.2, bl - 3.4, 7).enumerate() {
            let ll = [4.4, 5.4, 4.8, 5.8, 5.0, 5.6, 4.6][(j + if sg > 0.0 { 2 } else { 0 }) % 7];
            let wv = nrm * (if (j + usize::from(sg > 0.0)) % 2 != 0 { 0.35 } else { -0.35 });
            tongue(
                cfg,
                &mut fo,
                g + ax * t + bd * sg * (0.45 * (bl - t)).min(1.75),
                (bd * sg * 0.55 + ax + wv).unit(),
                ll,
                cfg.pick(0.78, 0.88),
                bd * sg,
                0.25,
            );
        }
    }
    tongue(cfg, &mut fo, g + ax * (bl - 1.6), (ax + bd * 0.1).unit(), 5.6, 0.95, bd, 0.25);
    f.apply_ops(&fo);
    f.add(Cone(jt.wrist[-1.0], hand, 0.9 * s, 0.78 * s), 0.4);
    let (mut fb, fd) = pose::fist(cfg, hand, ax, (hand - jt.elbow[-1.0]).unit() * 0.6 + v(-0.8, -0.35, 0.1), 1.72);
    fb.extend(fd);
    f.apply_ops(&fb);
    // throwing hammer in the left fist
    let hand = jt.hand[1.0];
    let ax = v(0.1, -0.52, -0.85).unit();
    let fww = (v(0.75, -0.6, 0.0) - ax * v(0.75, -0.6, 0.0).dot(ax)).unit();
    let sdd = ax.cross(fww);
    f.add(Cone(hand - ax * 4.6, hand + ax * 9.4, 0.85, 0.85), 0.0);
    f.add(Sphere(hand - ax * 4.8, 1.2), 0.1);
    for zz in arange(-3.6, 4.2, cfg.pick(0.62, 1.1)).collect::<Vec<_>>() {
        f.add(Ring(hand + ax * zz, (ax + fww * 0.18).unit(), 0.87, cfg.pick(0.25, 0.36)), 0.05);
    }
    let hc = hand + ax * 8.4;
    let mm = M3([fww, sdd, ax]);
    f.add(Cuboid(hc, v(3.0, 1.75, 1.75), 0.25, mm), 0.08);
    for sg in [-1.0, 1.0] {
        f.add(Cuboid(hc + fww * sg * 3.3, v(1.0, 2.25, 2.25), 0.35, mm), 0.15);
        f.add(Cuboid(hc + fww * sg * 4.1, v(0.6, 1.85, 1.85), 0.3, mm), 0.1);
        for a in [-1.0, 1.0] {
            // corner rivets on the bands
            for b in [-1.0, 1.0] {
                f.add(Sphere(hc + fww * sg * 3.3 + sdd * a * 2.25 + ax * b * 1.2, cfg.pick(0.34, 0.45)), 0.04);
            }
        }
    }
    f.add(Cuboid(hc, v(0.75, 2.05, 2.05), 0.25, mm), 0.08);
    f.add(Cone(hc + ax * 1.8, hc + ax * 2.9, 0.95, 0.6), 0.1);
    f.add(Cone(jt.wrist[1.0], hand, 0.9 * s, 0.78 * s), 0.4);
    let (mut fb, fd) = pose::fist(cfg, hand, ax, (hand - jt.elbow[1.0]).unit() * 0.6 + v(0.9, -0.2, 0.1), 1.72);
    fb.extend(fd);
    f.apply_ops(&fb);
    // head
    f.apply_ops(&vec![
        add(ee(v(0.0, 0.2, 0.1), v(2.0, 2.2, 2.2), None), 0.35),
        add(ee(v(0.0, -0.75, -1.15), v(1.85, 1.5, 1.6), None), 0.7),
        add(ee(v(0.0, -1.72, 0.52), v(1.55, 0.62, 0.42), None), 0.35),
    ]);
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 1.05, -1.72, -0.6), v(0.62, 0.6, 0.42), None), 0.3);
        f.sub(ee(v(sx * 0.74, -2.32, -0.02), v(0.5, 0.5, 0.32), None), 0.14);
        f.add(Sphere(ppp(v(sx * 0.72, -1.84, -0.04)), 0.34 * hs), 0.03);
        f.add(ee(v(sx * 0.72, -2.08, 0.22), v(0.52, 0.22, 0.14), Some(rot(0.0, sx * 18.0, 0.0))), 0.07);
        f.add(ee(v(sx * 0.72, -2.06, -0.32), v(0.46, 0.2, 0.12), None), 0.07);
        let mut bo = Vec::new();
        tongue(cfg, &mut bo, ppp(v(sx * 0.35, -2.3, 0.42)), rh * v(sx * 0.8, -0.1, 0.5), 2.9, 0.5, UP, 0.1); // burning eyebrows
        f.apply_ops(&bo);
        f.add(Sphere(ppp(v(sx * 0.48, -2.4, -0.75)), 0.36 * hs), 0.12);
    }
    f.add(Cone(ppp(v(0.0, -2.05, 0.25)), ppp(v(0.0, -2.72, -0.66)), 0.34 * hs, 0.5 * hs), 0.18);
    f.add(ee(v(0.0, -2.15, -1.78), v(0.75, 0.36, 0.24), None), 0.1);
    f.sub(ee(v(0.0, -2.45, -1.48), v(0.72, 0.4, 0.17), None), 0.08);
    // beard, back rows first: flames that fall from the jaw and lick outward at the tips
    let mut bo = Vec::new();
    for (nb, y0, z0, l0, r0, out) in
        [(11_usize, -0.9, -1.3, 5.2, 0.85, 0.35), (9, -1.5, -1.9, 7.4, 0.95, 0.42), (6, -2.0, -2.15, 8.6, 0.95, 0.5)]
    {
        for j in 0..nb {
            let u = -1.0 + 2.0 * j as f64 / (nb as f64 - 1.0);
            let p = ppp(v(1.8 * u * (1.0 - (if nb < 9 { 0.15 } else { 0.0 })), y0 + 0.9 * u * u, z0 + 0.95 * u * u));
            let d = (rh * v(0.55 * u, -out, -1.0)).unit();
            tongue(
                cfg,
                &mut bo,
                p,
                d,
                l0 * (1.0 - 0.38 * u.abs()) * rng.uniform(0.92, 1.1),
                r0,
                v(u + 0.3 * (-1.0_f64).powf(j as f64), -0.5, 0.0),
                0.12,
            );
        }
    }
    f.apply_ops(&bo);
    for sx in [-1.0, 1.0] {
        // moustache
        let qq = spline(
            &[
                ppp(v(sx * 0.08, -2.55, -1.1)),
                ppp(v(sx * 0.85, -2.6, -1.3)),
                ppp(v(sx * 1.6, -2.35, -1.9)),
                ppp(v(sx * 2.2, -2.3, -2.5)),
                ppp(v(sx * 2.7, -2.3, -2.2)),
            ],
            4,
        );
        f.add(
            Tube::new(
                &qq,
                &linspace(0.0, 1.0, qq.len())
                    .map(|t| interp(t, &[0.0, 0.45, 1.0], &[0.6, 0.85, cfg.pick(0.34, 0.54)]))
                    .collect::<Vec<_>>(),
                true,
            ),
            0.08,
        );
        // cheek guards
        let pl = [[-1.0, 0.9], [0.95, 0.9], [0.75, -0.6], [0.15, -1.9], [-0.7, -1.3]].map(|q: [f64; 2]| q.map(|x| x * hs));
        f.add(
            monster::arms::Plate::new(
                ppp(v(sx * 1.98, -0.75, -0.2)),
                rh * v(-sx * 0.28, -1.0, 0.0).unit(),
                rh * UP,
                &pl,
                cfg.pick(1.0, 1.2),
                None,
                0.0,
                None,
                0.15,
            ),
            0.1,
        );
        for zzz in [0.35, -0.7] {
            f.add(Sphere(ppp(v(sx * 2.25, -0.8, zzz - 0.2)), cfg.pick(0.34, 0.44)), 0.04);
        }
    }
    // burning hair down the back
    let mut bo = Vec::new();
    for (row, V3([nb, zz, l0])) in [v(9.0, -1.0, 8.6), v(8.0, 0.2, 7.4), v(7.0, 1.2, 5.6)].into_iter().enumerate() {
        for j in 0..nb as usize {
            let a = (-78.0 + 156.0 * j as f64 / (nb - 1.0)).to_radians();
            let (sn, c) = (a.sin(), a.cos());
            let p = ppp(v(2.0 * sn, 0.4 + 1.95 * c, zz));
            let d = v(0.5 * sn, 0.55 * c + 0.12 + 0.12 * row as f64, -1.0).unit();
            tongue(
                cfg,
                &mut bo,
                p,
                d,
                l0 * (0.72 + 0.28 * c) * rng.uniform(0.9, 1.12),
                1.0,
                v(0.5 * (-1.0_f64).powf(j as f64), 1.0, 0.2),
                0.12,
            );
        }
    }
    f.apply_ops(&bo);
    // crown of points, fire inside it
    let up_h = rh * UP;
    let (cy, rx, ry) = (0.15, 2.38, 2.62);
    let crown = |p: V3| {
        let (dx, dy, dzz) = (p[0] - jt.head[0], p[1] - jt.head[1], p[2] - jt.head[2]);
        let V3([aa, bb, cc]) = rh.inv(v(dx, dy, dzz));
        let (aa, bb, cc) = (aa / hs, bb / hs - cy, cc / hs - 0.62);
        let fll = 1.0 + cc * 0.07;
        let rrrr = ((aa / (fll * rx)).powi(2) + (bb / (fll * ry)).powi(2)).sqrt();
        let th = aa.atan2(-bb);
        let kk = th * 8.0 / (2.0 * PI);
        let tri = (kk - kk.round_ties_even()).abs() * 2.0;
        let big = if kk.round_ties_even() % 2.0 == 0.0 { 1.0 } else { 0.62 };
        let top = 1.0 + 1.75 * big * (1.0 - tri * 1.35).clamp(0.0, 1.0);
        let shh = (rrrr - 1.0).abs() * 2.45 - (0.55 + (top - cc) * 0.6).clamp(cfg.pick(0.6, 0.85), 1.0) * cfg.pick(0.25, 0.34);
        shh.max((-cc).max((cc - top) * 0.45)) * hs * 0.9
    };
    f.add(Func(crown, ppp(v(0.0, cy, 2.0)) - V3::splat(7.0), ppp(v(0.0, cy, 2.0)) + V3::splat(7.0)), 0.03);
    for [zzz, w] in [[0.68, 0.5], [1.5, 0.36]] {
        f.add(
            Tube::new(
                &linspace(0.0, 2.0 * PI, 49)
                    .map(|a| ppp(v(rx * 1.03 * a.sin(), cy - ry * 1.03 * a.cos(), zzz)))
                    .collect::<Vec<_>>(),
                &vec![w; 49],
                false,
            ),
            0.05,
        );
    }
    for j in 0..8 {
        let a = 2.0 * PI * j as f64 / 8.0;
        f.add(Sphere(ppp(v(rx * 1.09 * a.sin(), cy - ry * 1.09 * a.cos(), 1.1)), if j % 2 == 0 { 0.55 } else { 0.4 }), 0.05);
    }
    f.add(ee(v(0.0, 0.15, 1.2), v(2.1, 2.3, 1.2), None), 0.1);
    let mut bo = Vec::new();
    tongue(cfg, &mut bo, ppp(v(0.0, 0.2, 1.8)), (up_h + v(0.0, 0.25, 0.0)).unit(), 9.4, 1.7, v(0.6, 1.0, 0.0), 0.3);
    for j in 0..6 {
        let a = 2.0 * PI * (j as f64 + 0.25) / 6.0;
        let d = v(a.sin(), -a.cos(), 0.0);
        tongue(
            cfg,
            &mut bo,
            ppp(v(1.15 * d[0], 0.2 + 1.3 * d[1], 1.7)),
            (up_h + d * 0.28 + v(0.0, 0.25, 0.0)).unit(),
            rng.uniform(5.8, 7.6),
            1.15,
            d + v(0.0, 0.6, 0.0),
            0.3,
        );
    }
    f.apply_ops(&bo);
    let head_top = ppp(v(0.0, cy, 3.4))[2] - hh;
    // forge floor
    let ank = jt.ankle;
    let mut feet = Vec::new();
    for sx in [-1.0, 1.0] {
        let tt = jt.toe[sx].unit();
        feet.extend(
            [0.0, 3.5].into_iter().map(|vv| [ank[sx][0] + tt[0] * vv, ank[sx][1] + tt[1] * vv, 3.6, gg[sx]]).collect::<Vec<_>>(),
        );
    }
    let av = vec![12.6, 14.0];
    feet.push([av[0], av[1], 5.0, 1.4]);
    let tall = vec![
        v(-13.0, 14.6, 11.5),
        v(-9.0, 17.0, 8.2),
        v(-16.6, 11.0, 7.4),
        v(-9.6, 13.0, 4.6),
        v(-18.2, 7.0, 3.6),
        v(-4.8, 19.0, 4.2),
        v(-14.0, 9.0, 2.6),
        v(20.0, 3.4, 2.6),
    ];
    let ground = floor(cfg, hh, r_top, seed, &f, &feet, &tall);
    f.d.iter_mut().zip(&ground.d).for_each(|(a, b)| *a = smin(f64::from(*a), f64::from(*b), 0.12) as f32);
    let mut ao = Vec::new();
    anvil(cfg, &mut ao, v(av[0], av[1], at_z(1.35)), 155.0);
    // a knight's helm lying at the lava's edge
    let hc = v(-17.0, -5.0, at_z(2.7));
    let mh = rot(10.0, -24.0, -30.0);
    ao.push(add(Ellipsoid(hc, v(1.75, 2.0, 2.1), mh), 0.05));
    ao.push(add(Cone(hc - mh * UP * 0.4, hc - mh * UP * 1.9, 1.7, 1.75), 0.1));
    ao.push(add(
        Tube::new(
            &linspace(0.0, PI, 12).map(|a| hc + mh * v(0.0, 2.05 * a.cos(), 2.15 * a.sin())).collect::<Vec<_>>(),
            &vec![0.4; 12],
            false,
        ),
        0.08,
    ));
    ao.push(sub(Cuboid(hc + mh * v(0.0, -2.0, 0.35), v(1.35, 0.7, cfg.pick(0.24, 0.3)), 0.05, mh), 0.04));
    ao.push(add(Cone(hc + mh * v(0.0, -1.95, 0.9), hc + mh * v(0.0, -1.85, -1.8), 0.38, 0.38), 0.06));
    // loose flames where the lava breaks its skin
    for (x, y, ll) in [(-12.6, -15.6, 4.6), (-11.2, -16.6, 3.2), (14.4, -11.8, 5.0), (15.9, -12.6, 3.6), (13.0, -12.8, 3.0)] {
        tongue(cfg, &mut ao, v(x, y, at_z(0.4)), v(0.12, 0.2, 1.0), ll, 0.95, v(0.6, 0.4, 0.0), 0.4);
    }
    f.apply_ops(&ao);
    // clip to the base
    f.floor(hh - 0.6);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.3) - 1.1 * ((p[2] - at_z(6.0)) / 6.0).clamp(0.0, 1.0)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(one_body(&[base, f.to_solid()?])?, &[("head_top", head_top)])
}
