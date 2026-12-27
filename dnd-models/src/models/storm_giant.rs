//! Storm Giant, Huge, on the 50 mm Large base (#1163): a sea-king standing on a rock in the surf, calling down the
//! lightning he is about to throw, his greatsword planted beside him and a fishing boat tossed at his feet.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, UP, V3, basis, interp, linspace, modulo, rot, v};
use crate::kits::common::{arange, grounded};
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::prims::Plate;
use crate::kits::sculpt::Facets;
use crate::kits::undead::spline;
use crate::kits::{ghoul, pose, props, sea};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube, add, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Cape hanging from `top`, blown toward +x: the sheet shifts sideways with depth, its lee edge rides up, and
/// the pipe folds run down along the direction it streams in.
fn cape(top: V3, w0: f64, w1: f64, ll: f64, t: f64, amp: f64, sweep: f64, lift: f64, lean: f64) -> impl Prim {
    let fn_ = move |p: V3| {
        let vvv = top[2] - p[2];
        let vv = (vvv / ll).clamp(0.0, 1.1);
        let u = p[0] - top[0] - sweep * vv.powf(1.6);
        let hw = w0 + (w1 - w0) * vv;
        let q = u / hw;
        let a = amp * (0.15 + 0.85 * vv);
        let ph = 7.6 * q + 1.4 * (1.7 * vv + 0.6).sin() + 0.4;
        let surf = lean * vvv + 3.0 * vv.powi(2) * (q + 0.3).clamp(0.0, 2.0) + a * (ph.sin() + 0.3 * (2.3 * ph + 1.0).sin())
            - 0.02 * u * u * (1.0 - vv);
        let slope =
            (1.0 + (a * 7.6 / hw * ph.cos()).powi(2) + (1.6 * sweep / ll * vv.powf(0.6) * a * 7.6 / hw * ph.cos()).powi(2) + 0.1)
                .sqrt();
        let slab = (p[1] - top[1] - surf).abs() / slope - t * 0.5;
        let hem = ll - lift * (q * 0.5 + 0.5).clamp(0.0, 1.0).powf(1.5) + 0.5 * (5.0 * q + 1.0).sin();
        let side = (u.abs() - hw) / (1.0 + (1.6 * sweep / ll).powi(2)).sqrt();
        let r = t * 0.45;
        let (q1, q2) = (slab + r, side.max((-vvv).max((vvv - hem) * 0.9)) + r);
        let d = (q1.max(0.0).powi(2) + q2.max(0.0).powi(2)).sqrt() + q1.max(q2).min(0.0) - r;
        d * 0.85
    };
    let lo = v(top[0] - w1 - 1.0, top[1] - 4.0, top[2] - ll - 2.0);
    let hi = v(top[0] + w1 + sweep + 2.0, top[1] + lean * ll + 9.0, top[2] + 1.0);
    Func(fn_, lo, hi)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1163;
    let diam = 50.0;
    let (rr, hhh, r_top) = base_dims(diam);
    let fdm = cfg.fdm;
    let h = cfg.vox(0.165);
    let zz = |z: f64| hhh + z;
    let wind = v(1.0, 0.32, 0.0).unit();
    let mut rng = Rng::new(seed);
    let nz = Noise3::new(1.0, seed);
    let (g_r, g_l) = (4.2, 6.0); // rock under the right and left foot
    let pose = Pose {
        scale: 1.5,
        pelvis: v(0.0, 1.8, zz(25.2)),
        pelvis_rot: v(2.0, 0.0, 4.0),
        chest_rot: v(-3.0, 5.0, -8.0),
        head_rot: v(8.0, -3.0, 0.0),
        head_scale: 1.08,
        span_mul: 1.2,
        arm_mul: 1.1,
        leg_mul: 1.02,
        ankle: Sides(v(-6.2, 4.4, zz(g_r + 2.1)), v(5.6, -3.4, zz(g_l + 2.1))),
        knee_pole: Sides(v(-0.4, -1.0, 0.0), v(0.3, -1.0, 0.1)),
        toe: Sides(v(-0.55, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        hand: Sides(v(-15.6, -3.0, zz(47.0)), v(14.6, -8.4, zz(27.0))),
        elbow_pole: Sides(v(-1.0, 0.2, -0.7), v(1.0, 0.7, -0.2)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, hs, rc, rp, rh) = (jt.s, jt.hs, jt.rc, jt.rp, jt.rh);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let pp = |q: V3| jt.pelvis + rp * (q * s);
    let ppp = |q: V3| jt.head + rh * (q * hs);
    let ee = |q: V3, r: V3, mm: Option<M3>| Ellipsoid(ppp(q), r * hs, mm.map_or(rh, |mm| rh * mm));
    let ec = |q: V3, r: V3, mm: Option<M3>| Ellipsoid(pc(q), r * s, mm.map_or(rc, |mm| rc * mm));
    let mut f = Field::new(v(-rr - 0.5, -rr - 0.5, hhh - 0.7), v(rr + 0.5, rr + 0.5, zz(68.0)), h);
    // torso, bare-chested
    let mut ops = pose::torso(&jt, 0.1, 1.2);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::leg(&jt, sx, 1.12));
    }
    ops.push(add(ec(v(0.0, 0.9, 2.6), v(2.6, 1.6, 1.6), None), 1.0));
    for sx in [-1.0, 1.0] {
        ops.push(add(ec(v(sx * 1.6, -1.62, 0.95), v(1.75, 0.85, 1.25), Some(rot(0.0, sx * 12.0, 0.0))), 0.6));
        ops.push(add(ec(v(sx * 3.1, -0.2, -0.6), v(0.9, 1.6, 2.2), None), 0.6));
        for (i, [z, rz]) in [[-0.95, 0.62], [-2.05, 0.6], [-3.1, 0.6]].into_iter().enumerate() {
            ops.push(add(ec(v(sx * 0.8, -1.88 + 0.05 * i as f64, z), v(0.8, 0.55, rz), None), 0.35));
        }
        for i in 0..3 {
            // serratus
            ops.push(add(
                ec(
                    v(sx * (2.55 - 0.1 * i as f64), -1.45, -0.6 - 0.85 * i as f64),
                    v(0.75, 0.45, 0.36),
                    Some(rot(0.0, sx * 28.0, 0.0)),
                ),
                0.4,
            ));
        }
    }
    f.apply_ops(&ops);
    f.sub(Tube::new(&[pc(v(0.0, -3.2, 2.1)), pc(v(0.0, -3.05, -0.1)), pc(v(0.0, -2.75, -3.6))], &[0.45, 0.55, 0.35], false), 0.4);
    // bare arms
    let mut ao = Vec::new();
    ao.extend(pose::arm(&jt, -1.0, 1.16, false));
    ao.extend(pose::arm(&jt, 1.0, 1.16, false));
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        let ax = (el - sh).unit();
        let fr = ax.cross((wr - el).unit()).cross(ax).unit();
        let mm = M3([fr.cross(ax), fr, ax]);
        let ln = (el - sh).len();
        ao.push(add(Ellipsoid(sh + ax * ln * 0.56 + fr * 0.95, v(1.4, 1.4, 2.7), mm), 0.22));
        ao.push(add(Ellipsoid(sh + ax * ln * 0.5 - fr * 0.95 + mm.0[0] * 0.55, v(1.1, 1.1, 2.9), mm), 0.22));
        ao.push(add(Ellipsoid(sh + ax * ln * 0.5 - fr * 0.95 - mm.0[0] * 0.6, v(1.1, 1.1, 2.6), mm), 0.22));
        ao.push(add(Sphere(el - fr * 0.55 + ax * 0.2, 1.05), 0.3));
        let fa = (wr - el).unit();
        let mf = M3([fr.cross(fa).unit(), (fr - fa * fr.dot(fa)).unit(), fa]);
        for o in [-0.75, 0.75] {
            ao.push(add(Ellipsoid(el + fa * 2.6 + mf.0[0] * o, v(1.05, 1.35, 2.5), mf), 0.25));
        }
    }
    f.apply_ops(&ao);
    // shoulder plates: three lames stepping down the arm
    for sx in [-1.0, 1.0] {
        let (sh, el) = (jt.sh[sx], jt.elbow[sx]);
        let ax = (el - sh).unit();
        let out = v(sx * 0.8, 0.0, 1.0).unit();
        let cx = (ax * 0.55 + v(sx * 0.5, 0.0, -0.25)).unit();
        let mm = basis(cx, out);
        for i in 0..3 {
            let c = sh + out * 0.3 + cx * (2.5 - 1.55 * i as f64);
            f.add(Ellipsoid(c, v(2.7 + 0.42 * i as f64, 2.45 + 0.5 * i as f64, 1.7 + 0.25 * i as f64), mm), 0.03);
            let rim = linspace(-0.35, PI + 0.35, 24)
                .map(|a| c + mm * v((2.68 + 0.42 * i as f64) * a.cos(), (2.43 + 0.5 * i as f64) * a.sin(), 0.3))
                .collect::<Vec<_>>();
            f.add(Tube::new(&rim, &vec![cfg.pick(0.24, 0.4); 24], false), 0.05);
        }
    }
    // kilt and two rows of straps
    let zb = pp(v(0.0, 0.0, 0.6));
    for (row, (n, ll, w, off, th)) in
        [(13, 9.6, 1.7, -0.35, 1.2), (15, 6.6, 0.98, 0.35, 1.05), (15, 3.6, 0.98, 0.85, 1.0)].into_iter().enumerate()
    {
        for k in 0..n {
            let a = 2.0 * PI * (k as f64 + (if row != 1 { 0.5 } else { 0.0 })) / n as f64 + 4.0_f64.to_radians();
            let d = v(a.sin(), -a.cos(), 0.0);
            let p = if row == 0 { f.surface_point(zb, d, 6.0) } else { None };
            if row == 0 {
                let Some(p) = p else { continue };
                f.add(
                    ghoul::flap(
                        p + d * off,
                        d.cross(UP),
                        d,
                        (ll, w, 2.35),
                        cfg.pick(th, 1.35),
                        (0.28, 2.0),
                        seed + k,
                        ghoul::Hang { lean: 0.2 + 0.16 * (-d[1]).max(0.0), jag: 0.15, ..Default::default() },
                    ),
                    0.2,
                );
                continue;
            }
            let r0 = 1.0 / (a.sin() / 4.75).hypot(a.cos() / 3.75) + off;
            let lean = 0.27 + 0.16 * (-d[1]).max(0.0);
            let dn = (-UP + d * lean).unit();
            let top = v(zb[0], zb[1], zb[2] + 0.6) + d * r0;
            let mm = basis(dn, d);
            f.add(Cuboid(top + dn * ll * 0.5, v(w, cfg.pick(0.55, 0.7), ll * 0.5), 0.25, mm), 0.03);
            for q in if row == 1 { vec![[ll - 0.95, 0.5], [ll * 0.5, 0.36]] } else { vec![[ll - 0.9, 0.46]] } {
                f.add(Sphere(top + dn * q[0] + d * cfg.pick(0.55, 0.7), q[1]), 0.05);
            }
        }
    }
    // greaves over boots
    for [sx, g] in [[-1.0, g_r], [1.0, g_l]] {
        let bigger = Joints { s: 1.2 * s, ..jt };
        let (bo, mut bd) = pose::boot_ops(&bigger, sx, false, 0.8, zz(g - 0.05));
        f.apply_ops(&bo);
        if !fdm {
            bd.truncate(1);
            f.apply_ops(&bd);
        }
        let (an, kn) = (jt.ankle[sx], jt.knee[sx]);
        let ax = (kn - an).unit();
        let t = jt.toe[sx].unit();
        let t = (t - ax * t.dot(ax)).unit();
        let ln = (kn - an).len();
        f.add(Cone(an + ax * 1.2, an + ax * ln * 0.74, 1.62, 2.12), 0.1);
        f.add(Cone(an + ax * 1.0 + t * 1.2, an + ax * ln * 0.78 + t * 1.45, 0.75, 1.0), 0.35); // shin ridge
        f.add(Ring(an + ax * 0.9, ax.unit(), 1.62, 0.42), 0.08);
        f.add(Ring(an + ax * ln * 0.78, ax.unit(), 2.15, 0.45), 0.08);
        f.add(Ellipsoid(kn + t * 0.75, v(1.85, 1.35, 1.95), basis(ax, t)), 0.08);
        f.add(Cone(kn + t * 1.75 - ax * 1.3, kn + t * 1.75 + ax * 1.3, 0.5, 0.5), 0.3);
        let hp = jt.hip[sx]; // thigh muscles
        let tx = (hp - kn).unit();
        let tf = (t - tx * t.dot(tx)).unit();
        let ts = tx.cross(tf);
        for [a, b, z, l] in [[0.75, 1.15, 0.3, 3.0], [0.85, -1.1, 0.26, 2.6], [1.35, 0.0, 0.5, 4.2]] {
            f.add(Ellipsoid(kn + (hp - kn) * z + tf * a + ts * b, v(1.05, 1.0, l), basis(tx, tf)), 0.35);
        }
    }
    // belt and clasp
    let bc = pp(v(0.0, 0.0, 1.15));
    let ring = linspace(0.0, 2.0 * PI, 49).map(|a| bc + rp * v(4.55 * a.sin(), -3.7 * a.cos(), 0.0)).collect::<Vec<_>>();
    for [dz, rrr] in [[-0.7, 0.62], [0.0, 0.8], [0.7, 0.62]] {
        f.add(Tube::new(&ring.iter().copied().map(|p| p + UP * dz).collect::<Vec<_>>(), &vec![rrr; 49], false), 0.08);
    }
    f.add(Ellipsoid(bc, v(4.7, 3.85, 1.5), rp), 0.3);
    let fw = (rp * v(0.0, -1.0, 0.0)).unit();
    let bp = ring[0];
    f.add(Cone(bp - fw * 0.3, bp + fw * 0.35, 1.6, 1.6), 0.05);
    f.add(Ring(bp + fw * 1.7, fw.unit(), 1.55, 0.4), 0.08);
    let sd = fw.cross(UP);
    let qq =
        linspace(0.0, 7.5, 30).map(|a| bp + fw * 1.95 + (sd * a.cos() + UP * a.sin()) * (0.95 - 0.12 * a)).collect::<Vec<_>>();
    f.add(Tube::new(&qq, &vec![0.33; 30], false), 0.05);
    // bracers
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let ax = (wr - el).unit();
        let ln = (wr - el).len();
        let (aa, bb) = (el + ax * ln * 0.4, el + ax * ln * 0.92);
        f.add(Cone(aa, bb, 1.85, 1.45), 0.0);
        for [t, rrr] in [[0.0, 1.95], [0.5, 1.72], [1.0, 1.52]] {
            f.add(Ring(aa + (bb - aa) * t, ax.unit(), rrr, 0.4), 0.08);
        }
        let e1 = ax.cross(v(0.2, 0.3, 1.0)).unit();
        let e2 = ax.cross(e1);
        for [t, rrr] in [[0.25, 1.85], [0.75, 1.62]] {
            for i in 0..8 {
                let a = 2.0 * PI * i as f64 / 8.0;
                f.add(Sphere(aa + (bb - aa) * t + (e1 * a.cos() + e2 * a.sin()) * rrr, 0.34), 0.04);
            }
        }
    }
    // cape and brooches
    let ct = pc(v(0.0, 2.0, 2.7));
    f.add(cape(ct, 5.4, 7.6, 25.5, cfg.pick(1.4, 2.1), 0.85, 6.5, 6.5, 0.16), 0.35);
    for sx in [-1.0, 1.0] {
        let (a, b) = (pc(v(sx * 2.6, -1.0, 2.75)), ct + v(sx * 3.8, 0.1, -0.7));
        f.add(Tube::new(&spline(&[a, pc(v(sx * 2.9, 0.4, 3.45)), b], 6), &vec![0.95; 13], false), 0.4);
        let d = (rc * v(sx * 0.25, -1.0, 0.35)).unit();
        f.add(Cone(a, a + d * 0.6, 1.25, 1.15), 0.06);
        f.add(Ring(a + d * 1.45, d.unit(), 0.95, 0.32), 0.06);
        f.add(Sphere(a + d * 1.35, 0.6), 0.06);
    }
    // greatsword, point in the rock, the left hand round its grip
    let hl = jt.hand[1.0];
    let tip = v(12.4, -11.2, zz(2.0));
    let ax = (hl - tip).unit();
    let lg = (hl - tip).len();
    let nn = (v(-0.25, -1.0, 0.0) - ax * v(-0.25, -1.0, 0.0).dot(ax)).unit();
    let wd = nn.cross(ax);
    let lb = lg - 3.4;
    let poly = [(0.0, 0.0), (3.0, -1.35), (lb * 0.6, -1.5), (lb, -1.75), (lb, 1.75), (lb * 0.6, 1.5), (3.0, 1.35)];
    f.add(
        Plate::new(tip, ax, wd, &poly, cfg.pick(1.2, 1.6))
            .beveled(cfg.pick(0.4, 1.1), 1.0, &[true, true, true, false, true, true, true])
            .rounded(0.06),
        0.0,
    );
    let g = tip + ax * lb;
    if !fdm {
        for sg in [-1.0, 1.0] {
            let o = nn * sg * 0.72;
            f.sub(Cone(g + o - ax * 1.2, tip + o + ax * 9.0, 0.3, 0.2), 0.05);
        }
    }
    let q = linspace(-3.9, 3.9, 13).map(|x| g + ax * 0.5 + wd * x - ax * 0.05 * x * x).collect::<Vec<_>>();
    f.add(Tube::new(&q, &[[vec![0.72], vec![0.6; 11]].concat(), vec![0.72]].concat(), false), 0.06);
    for e in [q[0], q[q.len() - 1]] {
        f.add(Sphere(e, 0.95), 0.08);
    }
    f.add(Ellipsoid(g + ax * 0.45, v(1.5, 1.05, 1.05), M3([wd, nn, ax])), 0.1);
    let pm = hl + ax * 3.4;
    f.add(Cone(g, pm, 0.75, 0.75), 0.05);
    f.add(Sphere(pm + ax * 0.4, 1.25), 0.12);
    f.add(Ring(pm - ax * 0.7, ax.unit(), 0.85, 0.35), 0.06);
    f.add(Cone(pm + ax * 1.3, pm + ax * 1.9, 0.6, 0.45), 0.1);
    f.add(Cone(jt.wrist[1.0], hl + (jt.wrist[1.0] - hl).unit() * 0.8, 0.85 * s, 0.72 * s), 0.4);
    let (mut fb, fd) = pose::fist(cfg, hl, ax, (jt.elbow[1.0] - hl).unit() * -0.4 + v(1.0, 0.1, 0.2), 1.62);
    fb.extend(fd);
    f.apply_ops(&fb);
    // thunderbolt in the raised right hand
    let hr = jt.hand[-1.0];
    let bx = v(0.16, -0.12, 1.0).unit();
    let sdw = v(1.0, 0.0, -0.16).unit();
    let flat = sdw.cross(bx).unit();
    let bbb = |a: f64, b: f64| hr + bx * a + sdw * b;
    let up = vec![bbb(-1.5, 0.0), bbb(3.6, 0.2), bbb(7.0, 2.6), bbb(8.6, -0.9), bbb(13.0, 2.0), bbb(14.4, -0.6), bbb(19.0, 1.4)];
    let dnn = vec![
        bbb(1.5, 0.0),
        bbb(-3.4, -0.2),
        bbb(-6.2, -2.3),
        bbb(-7.6, 0.7),
        bbb(-11.0, -1.4),
        bbb(-12.2, 0.6),
        bbb(-16.0, -0.8),
    ];
    let wmin = cfg.pick(0.36, 0.62);
    f.add(props::bolt(cfg, &up, &[1.0, 1.35, 1.35, 1.25, 1.05, 0.9, wmin], flat, 0.62, [1.1, 0.9]), 0.04);
    f.add(props::bolt(cfg, &dnn, &[1.0, 1.3, 1.3, 1.15, 0.95, 0.8, wmin], flat, 0.62, [1.1, 0.9]), 0.04);
    for (a, b, w) in [
        (bbb(6.8, 2.3), vec![bbb(9.2, 4.6), bbb(9.6, 3.5), bbb(12.4, 5.8)], 0.85),
        (bbb(9.0, -0.6), vec![bbb(11.0, -3.0), bbb(11.6, -1.9), bbb(14.6, -4.0)], 0.8),
        (bbb(-6.0, -2.1), vec![bbb(-8.4, -4.2), bbb(-8.8, -3.1), bbb(-11.0, -4.8)], 0.8),
    ] {
        f.add(props::bolt(cfg, &[vec![a], b].concat(), &[w, w * 0.95, w * 0.8, wmin], flat, 0.62, [1.1, 0.9]), 0.04);
    }
    f.add(Cone(bbb(-1.6, 0.0), bbb(1.6, 0.0), 0.85, 0.85), 0.1);
    f.add(Cone(jt.wrist[-1.0], hr + (jt.wrist[-1.0] - hr).unit() * 0.8, 0.85 * s, 0.72 * s), 0.4);
    let (mut fb, fd) = pose::fist(cfg, hr, bx, (hr - jt.elbow[-1.0]).unit() * 0.3 + v(-1.0, 0.25, 0.1), 1.62);
    fb.extend(fd);
    f.apply_ops(&fb);
    // head
    f.apply_ops(&vec![
        add(ee(v(0.0, 0.2, 0.1), v(1.95, 2.2, 2.2), None), 0.35),
        add(ee(v(0.0, -0.75, -1.15), v(1.62, 1.5, 1.6), None), 0.7),
        add(ee(v(0.0, -1.75, 0.5), v(1.45, 0.6, 0.4), None), 0.35),
    ]);
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 1.05, -1.72, -0.55), v(0.6, 0.6, 0.4), None), 0.3);
        f.sub(ee(v(sx * 0.74, -2.34, 0.0), v(0.5, 0.5, 0.34), None), 0.14);
        f.add(Sphere(ppp(v(sx * 0.72, -1.84, -0.02)), 0.34 * hs), 0.03);
        f.add(ee(v(sx * 0.72, -2.08, 0.26), v(0.52, 0.22, 0.14), Some(rot(0.0, sx * 14.0, 0.0))), 0.07);
        f.add(ee(v(sx * 0.72, -2.06, -0.3), v(0.46, 0.2, 0.12), None), 0.07);
        f.add(
            Tube::new(
                &spline(&[ppp(v(sx * 0.28, -2.42, 0.42)), ppp(v(sx * 0.85, -2.4, 0.72)), ppp(v(sx * 1.6, -1.85, 0.66))], 4),
                &linspace(0.46, 0.32, 9).collect::<Vec<_>>(),
                false,
            ),
            0.1,
        );
    }
    f.add(Cone(ppp(v(0.0, -2.1, 0.25)), ppp(v(0.0, -2.78, -0.65)), 0.3 * hs, 0.4 * hs), 0.16);
    for sx in [-1.0, 1.0] {
        f.add(Sphere(ppp(v(sx * 0.4, -2.42, -0.75)), 0.3 * hs), 0.12);
    }
    f.add(ee(v(0.0, -2.15, -1.72), v(0.66, 0.35, 0.22), None), 0.1);
    f.sub(Cone(ppp(v(-0.55, -2.5, -1.47)), ppp(v(0.55, -2.5, -1.47)), 0.15 * hs, 0.15 * hs), 0.08);
    let strand = |p: V3| 0.1 * nz.at(v(p[0] * 0.7, p[1] * 2.0, p[2] * 2.0));
    let lock = |f: &mut Field, pts: &[V3], r0: f64, r1: f64, r2: f64, k: f64| {
        let qq = spline(pts, 5);
        let w = linspace(0.0, 1.0, qq.len())
            .map(|t| interp(t, &[0.0, 0.35, 1.0], &[r0, r1, cfg.pick(r2, r2.max(0.52))]))
            .collect::<Vec<_>>();
        f.add(Displace(Tube::new(&qq, &w, true), strand, 0.12), k);
    };
    // hair: a cap combed back from the crown, then locks streaming downwind
    f.add(
        Displace(ee(v(0.0, 0.5, 0.45), v(2.15, 2.25, 2.15), None), |p: V3| 0.12 * (4.2 * (p[0] - jt.head[0])).sin(), 0.15),
        0.1,
    );
    for j in 0..24 {
        let a = (-118.0 + 236.0 * ((j % 12) as f64 + 0.5 * (j / 12) as f64) / 11.5).to_radians();
        let (c, sn) = (a.cos(), a.sin());
        let z0 = 0.5 - 1.3 * (j / 12) as f64;
        let r1 = ppp(v(2.05 * sn, 0.4 + 2.15 * c, z0));
        let o = v(sn, c, 0.0).unit();
        let ln = rng.uniform(6.0, 8.5) + 1.5 * sn.max(0.0);
        let w = (wind * (0.75 + 0.25 * sn) + o * 0.35 + v(0.0, 0.25, 0.0)).unit();
        let wav = rng.uniform(-0.6, 0.6);
        lock(
            &mut f,
            &[
                r1,
                r1 + o * 0.75 + w * ln * 0.18 - UP * ln * 0.2,
                r1 + o * 0.7 + w * ln * 0.48 - UP * (ln * 0.46 + wav),
                r1 + o * 0.6 + w * ln * 0.78 - UP * (ln * 0.5 - wav),
                r1 + o * 0.6 + w * ln * 1.05 - UP * (ln * 0.62 - 1.2),
            ],
            0.72,
            0.85,
            0.32,
            0.08,
        );
    }
    // beard in three layers, blown the same way and curling at the ends
    for (row, (nb, y0, z0, ln0)) in
        [(11, -1.15, -1.35, 6.0), (9, -1.6, -1.95, 8.2), (6, -1.85, -2.4, 9.4)].into_iter().enumerate()
    {
        let mut locks = Vec::new();
        for j in 0..nb {
            let u = -1.0 + 2.0 * j as f64 / (nb as f64 - 1.0);
            let p = ppp(v(1.7 * u * (1.0 - 0.22 * row as f64), y0 + 0.95 * u * u, z0 + 0.85 * u * u));
            let o = (rh * v(u * 0.7, -1.0, -0.2)).unit();
            let ln = ln0 * rng.uniform(0.85, 1.12);
            let bow = rng.uniform(-0.3, 0.3);
            let mut pts = vec![
                p,
                p + o * 0.8 - UP * ln * 0.25 + wind * 0.1,
                p + o * 1.0 - UP * ln * 0.55 + wind * (ln * 0.12 + bow),
                p + o * 0.9 - UP * ln * 0.82 + wind * ln * 0.34,
                p + o * 1.0 - UP * ln * 0.9 + wind * ln * 0.6,
            ];
            for i in 1..5 {
                // lies on whatever is under it: the chest, or the layer before
                if let Some(q) = f.surface_point(v(pts[i][0], jt.chest[1], pts[i][2]), v(0.0, -1.0, 0.0), 12.0) {
                    pts[i][1] = pts[i][1].min(q[1] - (if i < 4 { 0.3 } else { 0.7 }));
                }
            }
            locks.push(pts);
        }
        for pts in locks {
            lock(&mut f, &pts, 0.7, 0.92, 0.32, 0.04);
            if !fdm {
                // strand grooves down the front of each lock
                let qq = spline(&pts[1..], 6);
                for x in [-0.38, 0.32] {
                    let gg = qq[..qq.len() - 3].iter().copied().map(|q| q + v(x, 0.0, 0.0)).collect::<Vec<_>>();
                    let gg = gg
                        .iter()
                        .copied()
                        .filter_map(|g| f.surface_point(g + v(0.0, 0.4, 0.0), v(0.0, -1.0, 0.0), 2.5))
                        .collect::<Vec<_>>();
                    if gg.len() > 4 {
                        // even depth
                        let y = |i: usize| (0..5).map(|k| gg[(i + k).clamp(2, gg.len() + 1) - 2][1]).sum::<f64>() / 5.0;
                        let gg = gg.iter().enumerate().map(|(i, q)| v(q[0], y(i), q[2])).collect::<Vec<_>>();
                        f.sub(Tube::new(&gg, &vec![0.17; gg.len()], false), 0.08);
                    }
                }
            }
        }
    }
    for sx in [-1.0, 1.0] {
        // moustache
        lock(
            &mut f,
            &[
                ppp(v(sx * 0.12, -2.5, -1.12)),
                ppp(v(sx * 0.85, -2.45, -1.4)),
                ppp(v(sx * 1.4, -2.2, -2.1)),
                ppp(v(sx * 1.5 + 0.35, -2.25, -3.0)),
            ],
            0.42,
            0.56,
            0.3,
            0.06,
        );
    }
    // crown: a band and nine points that curl like wave crests
    let cn = rh * v(0.0, 0.12, 1.0).unit();
    let (e1, e2) = (rh * v(1.0, 0.0, 0.0), cn.cross(rh * v(1.0, 0.0, 0.0)));
    let cc = ppp(v(0.0, 0.3, 1.15));
    let rrrr = |a: f64, kk: f64| (e1 * 2.2 * a.sin() - e2 * 2.42 * a.cos()) * hs * kk;
    let band = linspace(0.0, 2.0 * PI, 41).map(|a| cc + rrrr(a, 1.0)).collect::<Vec<_>>();
    for [dz, rrr] in [[-0.45, 0.36], [0.0, 0.5], [0.45, 0.36]] {
        f.add(Tube::new(&band.iter().copied().map(|p| p + cn * dz).collect::<Vec<_>>(), &vec![rrr; 41], false), 0.06);
    }
    for i in 0..9 {
        let a = 2.0 * PI * i as f64 / 9.0;
        let d = rrrr(a, 1.0).unit();
        let tn = cn.cross(d).unit();
        let ll = if i == 0 { 4.3 } else { 3.2 + 0.4 * (i % 2) as f64 };
        let b = cc + rrrr(a, 1.0) + cn * 0.3;
        f.add(
            Tube::new(
                &spline(&[b, b + cn * ll * 0.5 + d * 0.35, b + cn * ll + d * 0.55 + tn * 0.45], 4),
                &linspace(0.85, cfg.pick(0.32, 0.52), 9).collect::<Vec<_>>(),
                true,
            ),
            0.12,
        );
        f.add(Sphere(b + d * 0.42, if i > 0 { 0.42 } else { 0.62 }), 0.04);
    }
    let head_top = (cc + cn * 4.6)[2] - hhh;
    // rock
    let crag = |p: V3| 0.2 * nz.at(v(p[0] * 0.7, p[1] * 0.7, p[2] * 0.9)) + 0.07 * nz.at(v(p[0] * 2.2, p[1] * 2.2, p[2] * 2.2));
    for (x, y, rx, ry, zt, n) in [
        (-6.8_f64, 2.2_f64, 6.0_f64, 8.2_f64, g_r, 11),
        (6.6, -5.8, 6.2, 8.4, g_l, 12),
        (12.8, -10.6, 4.4, 4.6, 4.0, 9),
        (1.0, 5.0, 8.0, 7.0, 3.0, 10),
        (15.6, 2.5, 4.2, 5.0, 3.4, 9),
        (9.5, 11.5, 4.5, 3.8, 2.8, 8),
        (18.6, -3.8, 2.3, 2.6, 2.3, 8),
    ] {
        let (mut ns, mut ds) = (vec![UP, v(0.12, -0.3, 1.0), v(-0.25, 0.15, 1.0)], vec![zt, zt * 1.0 + 0.7, zt + 0.8]);
        for i in 0..n {
            let a = 2.0 * PI * i as f64 / n as f64 + rng.uniform(-0.2, 0.2);
            ns.push(v(a.cos(), a.sin(), rng.uniform(0.1, 0.6)));
            ds.push(1.0 / (a.cos() / rx).hypot(a.sin() / ry) * rng.uniform(0.92, 1.08));
        }
        f.add(
            Displace(
                Facets(v(x, y, zz(0.0)), ns.into_iter().zip(ds).map(|(n, d)| (n.unit(), d)).collect(), rx.max(ry) + 4.0),
                crag,
                0.3,
            ),
            0.15,
        );
    }
    // boat, heeling on the swell
    let uu = v(0.8, -0.42, 0.2).unit();
    let ww = (v(-0.2, 0.28, 1.0) - uu * v(-0.2, 0.28, 1.0).dot(uu)).unit();
    let mm = M3([uu, ww.cross(uu), ww]);
    f.apply_ops(&sea::boat(cfg, v(-7.2, -14.4, zz(3.3)), mm, 7.4));
    // sea
    let (n1, n2) = (Noise2::new(7.0, seed + 1), Noise2::new(2.2, seed + 2));
    let sea_z = |x: f64, y: f64| {
        let w = 2.6 * n1.at(x, y);
        let c1 = 1.0 - (0.36 * x + 0.2 * y + w).sin().abs();
        let c2 = 1.0 - (-0.24 * x + 0.47 * y + 0.8 * w + 1.0).sin().abs();
        let rim = (((x * x + y * y).sqrt() - 20.0) / 4.0).clamp(0.0, 1.0);
        zz(0.7)
            + cfg.pick(1.0, 0.7)
                * (1.0 * c1.powf(cfg.pick(2.0, 1.0)) + 0.65 * c2.powf(cfg.pick(2.0, 1.0)) + 0.16 * n2.at(x, y))
                * (1.0 - 0.45 * rim)
            - 1.0 * rim
    };
    f.add(Func(|p: V3| (p[2] - sea_z(p[0], p[1])) * 0.72, v(-rr, -rr, hhh - 0.6), v(rr, rr, zz(3.2))), 0.3);
    // breaking wave round the back right of the rock: a sheet that leans in and curls over at the crest
    let (th0, half) = (158.0_f64.to_radians(), 58.0_f64.to_radians());
    let (r00, hw) = (19.6, 12.5);
    let prof = |th: f64| {
        // peak toward the front, a long shoulder falling away behind him
        let q = (modulo(th - th0 + PI, 2.0 * PI) - PI) / half;
        let q = if q > 0.25 { (q - 0.25) / 0.75 } else { (q - 0.25) / 1.25 };
        (1.0 - q.abs().powf(1.7)).clamp(0.0, 1.0) * (1.0 + 0.07 * (11.0 * th).sin() + 0.05 * (23.0 * th + 1.0).sin())
    };
    let curl = |hh: f64| (hh / 10.0).clamp(0.12, 1.0);
    let cen = |q: f64, hh: f64| -5.4 * curl(hh) * q.powf(2.6) + 0.4;
    let nb = Noise2::new(1.6, seed + 9);
    let wave = |p: V3| {
        let (th, r) = (p[1].atan2(p[0]), (p[0] * p[0] + p[1] * p[1]).sqrt());
        let hh = 0.5 + hw * prof(th);
        let b = p[2] - zz(0.5);
        let q = (b / hh).clamp(0.0, 1.0);
        let t = 2.9 * (1.0 - q).powf(0.8) + cfg.pick(0.8, 1.15);
        let sk = 21.0 * th + 5.0 * q + 2.2 * nb.at(th * 9.0, q * 2.0);
        let rib = (0.26 * sk.sin() + 0.16 * (2.3 * sk + 2.0).sin()) * (hh / 4.0).clamp(0.0, 1.0) * (0.35 + 0.65 * q);
        let sl = (1.0 + (14.0 * curl(hh) * q.powf(1.6) / hh.max(1.0)).powi(2)).sqrt();
        let d = ((r - r00 - cen(q, hh)).abs() - t - rib) / sl;
        smax(d, b - hh, 0.8) * 0.75
    };
    f.add(Func(wave, v(-rr, -rr, hhh - 0.6), v(rr, rr, zz(hw + 2.0))), 0.6);
    let mut foam = Vec::new(); // the lip breaks into forked claws of foam of uneven length
    for th in linspace(th0 - half * 0.9, th0 + half * 0.9, 27) {
        let th = th + rng.uniform(-0.02, 0.02);
        let pr = prof(th);
        let eee = v(th.cos(), th.sin(), 0.0);
        if pr < cfg.pick(0.18, 0.62) {
            continue;
        }
        let sc = 0.4 + 0.6 * pr;
        let c = eee * (r00 + cen(1.0, 0.5 + hw * pr) + 0.7) + UP * zz(0.1 + hw * pr);
        let tn = v(-eee[1], eee[0], 0.0);
        let ln = rng.uniform(1.4, 4.4) * sc;
        for &sg in cfg.choose(&[-1.0, 1.0][..], &[1.0]) {
            let tt = tn * (sg * rng.uniform(0.2, 0.75) * ln * 0.5);
            let kk = ln * (if sg > 0.0 { 1.0 } else { rng.uniform(0.5, 0.85) });
            let qq = spline(
                &[
                    c + eee * 1.0 - UP * 0.4,
                    c - eee * kk * 0.35 + UP * 0.25 + tt * 0.3,
                    c - eee * kk * 0.8 - UP * kk * 0.15 + tt * 0.7,
                    c - eee * kk * 0.95 - UP * kk * 0.55 + tt,
                    c - eee * kk * 0.7 - UP * kk * 0.85 + tt * 1.1,
                ],
                4,
            );
            foam.push(add(
                Tube::new(
                    &qq,
                    &linspace(0.0, 1.0, qq.len())
                        .map(|t| interp(t, &[0.0, 0.4, 1.0], &[0.95 * sc, 0.8 * sc + 0.05, cfg.pick(0.32, 0.62)]))
                        .collect::<Vec<_>>(),
                    true,
                ),
                0.3,
            ));
        }
    }
    f.apply_ops(&foam);
    // foam where the sea meets rock
    for [x, y, rx, ry] in [[-6.8, 2.2, 6.6, 8.8], [6.6, -5.8, 6.6, 8.8], [12.8, -10.6, 5.0, 5.2], [15.6, 2.5, 4.8, 5.6]] {
        for a in arange(0.0, 2.0 * PI, 0.2) {
            let mut c = v(x + rx * a.cos(), y + ry * a.sin(), 0.0);
            if c[0].hypot(c[1]) < r_top - 1.5 {
                c[2] = sea_z(c[0], c[1]) - 0.05;
                f.add(Sphere(c + V3(std::array::from_fn(|_| rng.uniform(-0.3, 0.3))), rng.uniform(0.6, 0.95)), 0.45);
            }
        }
    }
    if fdm {
        // every surface a little fuller, as the catalog's FDM builds do (humanoid.FDM_GROW)
        f.map(|_, d| d - 0.12);
    }
    // clip to the base
    f.floor(hhh - 0.6);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.3) - 0.6 * ((p[2] - zz(6.0)) / 6.0).clamp(0.0, 1.0)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = grounded(f.to_solid()?, 0.5, hhh);
    figure(bevel_base(diam, cfg).union(&m), &[("head_top", head_top)])
}
