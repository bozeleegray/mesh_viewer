//! Modron Tridrone (#1067), Medium, 25 mm base: the squad leader of the clockwork servants of Mechanus, a three-sided
//! pyramid standing on its point, with a face on every side, three arms and three legs. It can do three things at once,
//! and it is doing them: holding the squad's standard, timing the march with an hourglass and aiming a javelin.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, UP, V3, interp, linspace, modulo, rot, v};
use crate::kits::common::Cloud;
use crate::kits::modron::{GEAR_TOP, bolts, disc, floor_gear, foot, hand, tube_limb};
use crate::kits::monster::num::one_piece;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const HB: f64 = 9.8;
const A0: f64 = 1.5;
const A1: f64 = 4.25;
const C0: f64 = 2.3;
const C1: f64 = 6.2;
const FACES: V3 = v(0.0, 120.0, 240.0);
const CORNERS: V3 = v(60.0, 180.0, 300.0);
fn az(deg: f64) -> V3 {
    let t = deg.to_radians();
    v(t.sin(), -t.cos(), 0.0)
}

fn body_ops(cfg: &Cfg, o: &mut Vec<Op>, bb: &Local) {
    let (sa, sc) = ((A1 - A0) / HB, (C1 - C0) / HB);
    let (ka, kc) = (1.0 / 1.0_f64.hypot(sa), 1.0 / 1.0_f64.hypot(sc));
    let cfg2 = *cfg;
    let bb2 = *bb;
    let shell = move |p: V3| {
        let d = v(p[0] - bb2.c[0], p[1] - bb2.c[1], p[2] - bb2.c[2]);
        let V3([x, y, z]) = bb2.r.inv(d);
        let fa = FACES.0.into_iter().map(|a| x * az(a)[0] + y * az(a)[1]).fold(f64::MIN, f64::max) - A0 - sa * z;
        let co = CORNERS.0.into_iter().map(|a| x * az(a)[0] + y * az(a)[1]).fold(f64::MIN, f64::max) - C0 - sc * z;
        let (fa, co) = (fa * ka, co * kc);
        // panels are sunk between the corner posts, the rim band and the foot band
        let inset = (-co - 0.75).min(HB - 1.75 - z).min(z - 1.0);
        let fa = fa + cfg2.pick(0.32, 0.38) * (inset / 0.14).clamp(0.0, 1.0);
        let q = smax(fa, co, 0.25);
        smax(q, (z - HB).max(-z), 0.3) * 0.95
    };
    let e = C1 + 2.5;
    o.push(add(Func(shell, bb.c - V3::splat(e) - v(0.0, 0.0, 1.0), bb.c + v(e, e, HB + 2.5)), 0.0));
    let rv = cfg.pick(0.32, 0.58);
    for a in FACES.0 {
        let n = az(a);
        let s = UP.cross(n);
        for z in [HB - 0.9] {
            // rim rivets
            for t in linspace(-4.3, 4.3, (cfg.pick(8.0, 5.0)) as usize) {
                if a == 0.0 && t.abs() < 2.3 {
                    continue;
                }
                o.push(add(bb.sphere(n * (A0 + sa * z) + s * t + UP * z, rv), 0.03));
            }
        }
        for z in linspace(1.9, HB - 2.6, (cfg.pick(5.0, 3.0)) as usize) {
            // post rivets on either side of the panel
            let w = (C0 + sc * z - 0.5 * (A0 + sa * z)) / 30.0_f64.to_radians().cos();
            for sg in [-1.0, 1.0] {
                o.push(add(bb.sphere(n * (A0 + sa * z) + s * sg * (w - 0.42) + UP * z, rv), 0.03));
            }
        }
    }
    // lid: stepped plate, toothed wheel, knob
    let n = bb.r * UP;
    o.push(add(disc(bb.p(v(0.0, 0.0, HB)), n, 3.7, 0.4, 0.12), 0.05));
    bolts(o, bb.p(v(0.0, 0.0, HB + 0.4)), n, 3.1, cfg.pick(9.0, 6.0), cfg.pick(0.32, 0.58), 0.0, 0.03);
    o.push(add(disc(bb.p(v(0.0, 0.0, HB + 0.85)), n, 2.05, 0.5, 0.08), 0.03));
    let nt = cfg.pick(12.0, 7.0);
    for i in 0..nt as usize {
        let t = i as f64 * 360.0 / nt;
        o.push(add(
            bb.cuboid(az(t) * 2.15 + UP * (HB + 0.88), v(cfg.pick(0.36, 0.62), 0.42, 0.45), 0.05, rot(0.0, 0.0, t)),
            0.02,
        ));
    }
    o.push(add(bb.cone(v(0.0, 0.0, HB + 1.2), v(0.0, 0.0, HB + 1.75), 0.95, 0.7), 0.08));
    o.push(add(bb.sphere(v(0.0, 0.0, HB + 2.35), 0.72), 0.08));
    o.push(add(disc(bb.p(v(0.0, 0.0, 0.0)), n, 2.0, 0.5, 0.15), 0.08)); // cap on the point
    o.push(add(bb.sphere(v(0.0, 0.0, -0.5), 1.0), 0.1));
    // rank plate with three strokes
    let pp = bb.p(az(0.0) * (A0 + sa * (HB - 0.85)) + UP * (HB - 0.85));
    let mm = bb.r * rot(sa.atan().to_degrees(), 0.0, 0.0);
    let nn = -mm.0[1];
    o.push(add(Cuboid(pp + nn * 0.15, v(cfg.pick(1.6, 1.9), 0.42, 0.78), 0.1, mm), 0.04));
    for x in cfg.choose(v(-0.92, 0.0, 0.92), v(-1.25, 0.0, 1.25)).0 {
        o.push(sub(Cuboid(pp + mm.0[0] * x + nn * 0.58, v(cfg.pick(0.17, 0.24), 0.26, 0.48), 0.02, mm), 0.02));
    }
}

/// Eye, lid and mouth of the side at azimuth a. lid_drop: height of the lid's edge above the eye's middle.
fn face_ops(cfg: &Cfg, o: &mut Vec<Op>, bb: &Local, a: f64, lid_drop: f64, look: &[f64]) {
    let sa = (A1 - A0) / HB;
    let ff = bb.r * rot(0.0, 0.0, a) * rot(sa.atan().to_degrees(), 0.0, 0.0); // x across, -y out, z up the side
    let (nn, ss, uu) = (-ff.0[1], ff.0[0], ff.0[2]);
    let on = |x: f64, z: f64, y: f64| bb.p(az(a) * (A0 + sa * z) + UP * z) + ss * x + nn * y;
    let ee = on(0.0, 5.95, 0.0);
    o.push(add(disc(ee + nn * 0.1, nn, cfg.pick(2.62, 2.95), 0.72, 0.18), 0.08));
    if !cfg.fdm {
        bolts(o, ee + nn * 0.8, nn, 2.23, 10.0, 0.31, PI / 12.0, 0.03);
    }
    o.push(sub(Sphere(ee + nn * 0.85, cfg.pick(1.85, 1.8)), 0.03));
    let (er, ec) = (1.75, ee + nn * 0.05);
    o.push(add(Sphere(ec, er), 0.0));
    let gg = (nn + ss * look[0] + uu * look[1]).unit(); // line of sight
    if !cfg.fdm {
        o.push(sub(Ring(ec + gg * (er * er - 1.1_f64.powi(2)).sqrt(), gg.unit(), 1.1, 0.12), 0.03));
    }
    o.push(sub(Cone(ec + gg * (er + 0.3), ec + gg * (er - 0.3), 0.6, 0.48), 0.05));
    o.push(add(Sphere(ec + gg * (er - 0.38) - ss * 0.22 + uu * 0.25, cfg.pick(0.3, 0.42)), 0.05));
    let ln = (nn * 0.42 - uu).unit(); // normal of the lid's edge, out and down
    let p0 = ec + nn * 0.8 + uu * lid_drop;
    let cfg2 = *cfg;
    let lid = move |p: V3| {
        let q = ((p[0] - ec[0]).powi(2) + (p[1] - ec[1]).powi(2) + (p[2] - ec[2]).powi(2)).sqrt();
        let s = (p[0] - p0[0]) * ln[0] + (p[1] - p0[1]) * ln[1] + (p[2] - p0[2]) * ln[2];
        (q - er - cfg2.pick(0.42, 0.8) - cfg2.pick(0.15, 0.0) * ((s + 0.45) / 0.1).clamp(0.0, 1.0)).max(s)
    };
    o.push(add(Func(lid, ec - V3::splat(er) - V3::splat(0.7), ec + V3::splat(er) + V3::splat(0.7)), 0.05));
    // mouth
    let (zc, w) = (2.35, 1.2);
    o.push(sub(
        Tube::new(&linspace(-w + 0.3, w - 0.3, 7).map(|x| on(x, zc, 0.05)).collect::<Vec<_>>(), &vec![0.42; 7], false),
        0.04,
    ));
    let ring = linspace(0.0, 2.0 * PI, 37).map(|t| on(w * t.cos(), zc + 0.62 * t.sin(), -0.12)).collect::<Vec<_>>();
    o.push(add(Tube::new(&ring, &vec![cfg.pick(0.33, 0.58); 37], false), 0.05));
    for &x in cfg.choose(&[-0.5, 0.5][..], &[0.0][..]) {
        o.push(add(Cone(on(x, zc - 0.6, -0.25), on(x, zc + 0.6, -0.25), cfg.pick(0.32, 0.6), cfg.pick(0.32, 0.6)), 0.03));
    }
}

/// Pole with a spoked cogwheel, facing the viewer, and three strips of cloth below it.
fn standard(cfg: &Cfg, o: &mut Vec<Op>, p: V3, ax: V3, ll: f64) {
    let top = p + ax * ll;
    o.push(add(Cone(p, top, cfg.pick(0.5, 0.58), cfg.pick(0.5, 0.58)), 0.03));
    let n = (v(0.22, -1.0, 0.0) - ax * v(0.22, -1.0, 0.0).dot(ax)).unit();
    let s = ax.cross(n);
    let (c, r, nt) = (top + ax * 2.5, 2.3, cfg.pick(12.0, 7.0));
    let cfg2 = *cfg;
    let wheel = move |p: V3| {
        let d = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [x, y, z] = [s, ax, n].map(|e| d[0] * e[0] + d[1] * e[1] + d[2] * e[2]);
        let (q, a) = (x.hypot(y), x.atan2(y));
        let ring = ((q - r - 0.38 * (1.7 * (nt * a).cos() + 0.35).clamp(-1.0, 1.0)) * 0.75).max(r - cfg2.pick(0.9, 1.1) - q);
        let da = (modulo(a + PI / 3.0, 2.0 * PI / 3.0) - PI / 3.0).abs() * q;
        let spoke = ((if (a - (a / (2.0 * PI / 3.0)).round_ties_even() * 2.0 * PI / 3.0).cos() > 0.0 { da } else { 9.0 })
            - cfg2.pick(0.4, 0.62))
        .max(q - r);
        ring.min(spoke).min(q - 0.75).max(z.abs() - cfg2.pick(0.5, 0.68))
    };
    o.push(add(Func(wheel, c - V3::splat(3.0), c + V3::splat(3.0)), 0.03));
    o.push(add(Sphere(c, 0.78), 0.05));
    o.push(add(Cone(top - ax * 0.6, top + ax * 0.3, 0.78, 0.7), 0.06));
    let bar = top - ax * 1.0;
    o.push(add(Cone(bar - s * 2.6, bar + s * 2.6, cfg.pick(0.45, 0.6), cfg.pick(0.45, 0.6)), 0.05));
    for sg in [-1.0, 1.0] {
        o.push(add(Sphere(bar + s * sg * 2.8, 0.62), 0.05));
    }
    for (i, [x, ln]) in [[-1.85, 5.4], [0.0, 6.4], [1.85, 5.0]].into_iter().enumerate() {
        // strips hang in front of the pole
        let w = 0.42;
        let mut pts = Vec::new();
        for u in linspace(-1.0, 1.0, 24) {
            for vv in linspace(0.0, 1.0, 90) {
                let tip = cfg.pick(0.8, 0.35) * u.abs() * ((vv - 0.8) / 0.2).clamp(0.0, 1.0); // swallow tail
                let wave = n * ((0.16 + 0.32 * (6.5 * vv + 1.3 * i as f64).sin()) * vv);
                pts.push(bar + n * 0.35 + s * (x + u * w) - ax * (vv * ln - 0.7 + tip) + wave);
            }
        }
        let half = 0.5 * cfg.pick(0.78, 1.25);
        o.push(add(Cloud::new(pts, half, half + 1.2), 0.08));
        // loop over the bar
        o.push(add(Cone(bar + s * (x - 0.4), bar + s * (x + 0.4), cfg.pick(0.58, 0.68), cfg.pick(0.58, 0.68)), 0.05));
    }
}

fn hourglass(cfg: &Cfg, o: &mut Vec<Op>, c: V3, ax: V3) {
    let ax = ax.unit();
    let u = ax.cross(v(0.0, 1.0, 0.0)).unit();
    let vv = ax.cross(u);
    for sg in [-1.0, 1.0] {
        o.push(add(disc(c + ax * sg * 2.45, ax, 1.75, cfg.pick(0.38, 0.58), 0.1), 0.04));
        o.push(add(disc(c + ax * sg * 2.9, ax, 1.1, 0.25, 0.08), 0.04));
        o.push(add(Ellipsoid(c + ax * sg * 1.3, v(1.12, 1.12, 1.15), M3([u, vv, ax])), 0.12));
    }
    o.push(add(Cone(c - ax * 0.6, c + ax * 0.6, 0.55, 0.55), 0.25));
    for i in 0..3 {
        let t = 2.0 * PI * i as f64 / 3.0 + 0.5;
        let q = (u * t.cos() + vv * t.sin()) * 1.42;
        o.push(add(Cone(c + q - ax * 2.4, c + q + ax * 2.4, cfg.pick(0.34, 0.58), cfg.pick(0.34, 0.58)), 0.03));
        o.push(add(Sphere(c + q, cfg.pick(0.42, 0.64)), 0.04));
    }
}

fn javelin(cfg: &Cfg, o: &mut Vec<Op>, tail: V3, top: V3, g: V3) {
    let jx = (top - tail).unit();
    o.push(add(Cone(tail, top, cfg.pick(0.46, 0.56), cfg.pick(0.46, 0.56)), 0.03));
    o.push(add(Cone(top - jx * 1.0, top + jx * 0.2, 0.72, 0.66), 0.05));
    o.push(add(disc(top - jx * 1.2, jx, 0.88, 0.24, 0.08), 0.03));
    o.push(add(Sphere(tail, 0.66), 0.05));
    o.push(add(Cone(g - jx * 1.9, g + jx * 1.9, 0.6, 0.6), 0.05));
    let s = jx.cross(UP).unit();
    let n = jx.cross(s);
    let cfg2 = *cfg;
    let head = move |p: V3| {
        let d = v(p[0] - top[0], p[1] - top[1], p[2] - top[2]);
        let [a, b, c] = [jx, s, n].map(|e| d[0] * e[0] + d[1] * e[1] + d[2] * e[2]);
        let w = interp(a, &[0.0, 0.9, 4.3], &[0.5, 1.15, cfg2.pick(0.4, 0.65)]);
        let vv = interp(a, &[0.0, 0.9, 4.3], &[0.5, cfg2.pick(0.85, 1.1), cfg2.pick(0.4, 0.65)]);
        let d1 = b.abs() / w + c.abs() / vv;
        let d2 = c.abs() / w + b.abs() / vv;
        ((d1.min(d2) - 1.0) * 0.42).max(-a).max(a - 4.0)
    };
    let (lo, hi) = (top.min(top + jx * 4.3) - V3::splat(1.2), top.max(top + jx * 4.3) + V3::splat(1.2));
    o.push(add(Func(head, lo, hi), 0.06));
}

/// Open-ended spanner lying on the floor plate, and a hexagon nut beside it.
fn spanner(cfg: &Cfg, o: &mut Vec<Op>, p: V3, yaw: f64) {
    let tt = Local { c: p, r: rot(0.0, 0.0, yaw), s: 1.0 };
    o.push(add(tt.cuboid(v(0.0, 0.0, 0.35), v(1.6, cfg.pick(0.45, 0.58), 0.42), 0.12, M3::ID), 0.04));
    for [sg, r] in [[-1.0, cfg.pick(1.1, 1.0)], [1.0, cfg.pick(1.2, 1.55)]] {
        o.push(add(disc(tt.p(v(sg * 1.8, 0.0, 0.38)), UP, r, 0.45, 0.08), 0.06));
    }
    o.push(sub(tt.cuboid(v(2.6, 0.0, 0.6), v(0.8, cfg.pick(0.4, 0.3), 0.9), 0.05, M3::ID), 0.02));
    if !cfg.fdm {
        // hanging hole
        o.push(sub(Cone(tt.p(v(-1.85, 0.0, 0.55)), tt.p(v(-1.85, 0.0, 1.5)), 0.36, 0.36), 0.02));
    }
}

fn nut(cfg: &Cfg, o: &mut Vec<Op>, c: V3, r: f64) {
    let cfg2 = *cfg;
    let fn_ = move |p: V3| {
        let (x, y) = (p[0] - c[0], p[1] - c[1]);
        let q = [0.2_f64, 0.2 + PI / 3.0, 0.2 + 2.0 * PI / 3.0]
            .into_iter()
            .map(|t| (x * t.cos() + y * t.sin()).abs())
            .fold(f64::MIN, f64::max)
            - r;
        q.max(cfg2.pick(0.36, 0.3) - x.hypot(y)).max((p[2] - c[2]).abs() - 0.5)
    };
    o.push(add(Func(fn_, c - V3::splat(1.2 * r) - V3::splat(0.2), c + V3::splat(1.2 * r) + V3::splat(0.2)), 0.03));
}

/// Three floor plates with seams between the planet gears.
fn floor_plates(cfg: &Cfg, hh: f64, rr: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let fn_ = move |p: V3| {
        let (q, a) = (p[0].hypot(p[1]), p[0].atan2(-p[1]));
        let s = (modulo(a / (2.0 * PI) * 3.0 + 0.5, 1.0) - 0.5).abs() / 3.0 * 2.0 * PI * q;
        let top = hh + 0.4 - 0.3 * ((cfg.pick(0.2, 0.3) - s) / 0.1).clamp(0.0, 1.0);
        ((p[2] - top) * 0.8).max((q - rr).max(hh - 0.6 - p[2]))
    };
    Func(fn_, v(-rr, -rr, hh - 0.6), v(rr, rr, hh + 0.4))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let _seed = 1067;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let ww = r_top + 0.7;
    let mut f = Field::new(v(-ww, -ww, hh - 0.7), v(ww, ww, hh + 32.5), cfg.vox(0.0965));
    let mut o = Vec::new();
    let yaw = -10.0;
    let bb = Local { c: vv(0.0, 0.2, 8.9), r: rot(-8.0, 0.0, 0.0) * rot(0.0, 3.0, yaw), s: 1.0 };
    body_ops(cfg, &mut o, &bb);
    for (a, drop, look) in [(0.0, 0.62, [0.12, -0.1]), (120.0, 0.1, [-0.2, -0.1]), (240.0, 1.0, [0.2, 0.05])] {
        face_ops(cfg, &mut o, &bb, a, drop, &look);
    }
    // legs
    let mut feet = Vec::new();
    let gy = 0.0; // azimuth offset of the gear train
    for (a, kr, kz) in [(60.0, 7.0, 8.5), (180.0, 6.9, 8.2), (300.0, 6.7, 8.9)] {
        let c = az(a + gy) * 7.1;
        feet.push(c);
        let hip = bb.p(az(a) * 2.7 + UP * 1.0);
        let kn = az(a + 0.5 * yaw) * kr + vv(0.0, 0.0, kz);
        let an = vv(c[0], c[1], GEAR_TOP + 1.75);
        o.push(add(Sphere(hip, 1.3), 0.12));
        o.push(add(disc(hip - bb.r * az(a) * 0.45, bb.r * az(a), 1.55, 0.3, 0.1), 0.05));
        tube_limb(cfg, &mut o, hip, kn, 0.9, 1.0);
        tube_limb(cfg, &mut o, kn, an, 0.8, 1.2);
        o.push(add(Sphere(kn, 1.15), 0.06));
        o.push(add(disc(kn, (kn - hip).cross(an - kn), 0.7, 1.28, 0.12), 0.04));
        foot(&mut o, an, a + gy, 0.0, 1.75);
    }
    // arms: standard, hourglass, javelin
    let sx = v(0.05, 0.0, 1.0).unit();
    let sp = vv(-10.0, -2.4, 0.0);
    let g1 = sp + sx * 14.6;
    let hc = vv(9.0, -5.0, 21.4);
    let ha = v(0.1, 0.08, 1.0).unit();
    let g3 = vv(0.6, 5.6, 25.4);
    let jd = v(0.42, -1.0, 0.1).unit();
    let arms = [
        (300.0, vv(-9.0, 2.0, 13.0), g1 + v(0.35, 1.5, -0.3)),
        (60.0, vv(10.2, -1.6, 13.6), hc - ha * 5.0 + v(0.1, 0.4, 0.0)),
        (180.0, vv(-1.6, 10.3, 20.3), g3 + v(-0.6, 1.0, -1.35)),
    ];
    for (a, el, wr) in arms.iter().copied() {
        let z = HB - 1.9;
        let cr = C0 + (C1 - C0) * z / HB;
        let sh = bb.p(az(a) * (cr + 0.7) + UP * z);
        o.push(add(disc(bb.p(az(a) * (cr + 0.1) + UP * z), bb.r * az(a), 1.4, 0.42, 0.12), 0.06));
        o.push(add(Sphere(sh, 1.15), 0.08));
        tube_limb(cfg, &mut o, sh, el, 0.74, 1.0);
        tube_limb(cfg, &mut o, el, wr, 0.68, 1.12);
        o.push(add(Sphere(el, 1.0), 0.05));
        o.push(add(disc(el, (el - sh).cross(wr - el), 0.6, 1.12, 0.1), 0.04));
        if a == 300.0 {
            hand(cfg, &mut o, wr, g1 - wr, v(1.0, 0.0, 0.0), Some((g1, sx)));
        } else if a == 180.0 {
            hand(cfg, &mut o, wr, g3 - wr, v(1.0, 0.0, 0.0), Some((g3, jd)));
        } else {
            // flat hand under the hourglass, fingers up round its foot
            let pp = hc - ha * 3.7;
            o.push(add(Sphere(wr, 0.74), 0.05));
            o.push(add(Cone(wr, pp, 0.7, 0.8), 0.1));
            o.push(add(disc(pp, ha, 1.15, 0.45, 0.2), 0.12));
            for t in [-100.0, 20.0, 140.0] {
                let q = (az(t) - ha * az(t).dot(ha)).unit();
                o.push(add(
                    Tube::new(
                        &[pp + q * 0.8, pp + q * 2.0 + ha * 0.2, pp + q * 2.15 + ha * 1.7],
                        &vec![cfg.pick(0.42, 0.62); 3],
                        false,
                    ),
                    0.05,
                ));
                o.push(add(Sphere(pp + q * 2.05 + ha * 0.25, cfg.pick(0.5, 0.58)), 0.03));
            }
        }
    }
    standard(cfg, &mut o, sp, sx, 24.6);
    hourglass(cfg, &mut o, hc, ha);
    javelin(cfg, &mut o, g3 - jd * 5.6, g3 + jd * 9.6, g3);
    // ground: planetary gears
    o.push(add(floor_plates(cfg, hh, r_top - 0.5), 0.0));
    let (n1, n2) = (cfg.pick(12.0, 8.0), cfg.pick(12.0, 8.0));
    let r1 = 3.49;
    let ph1 = 0.1;
    let rc = r_top + 1.0;
    o.push(add(floor_gear(cfg, [0.0, 0.0], r1, n1, ph1, hh - 0.6, hh + GEAR_TOP, 3.0, rc), 0.0));
    o.push(add(Ellipsoid(v(0.0, 0.0, hh + GEAR_TOP), v(1.1, 1.1, 0.5), M3::ID), 0.05));
    for c in feet.iter().copied() {
        let th = c[1].atan2(c[0]);
        let ph2 = th + PI - (n1 * (ph1 - th) + PI) / n2;
        o.push(add(floor_gear(cfg, [c[0], c[1]], r1, n2, ph2, hh - 0.6, hh + GEAR_TOP, 5.0, rc), 0.0));
    }
    o.push(add(Cone(sp, sp + UP * 1.0, 1.05, 0.85), 0.1)); // socket of the standard
    spanner(cfg, &mut o, vv(0.1, -9.6, 0.35), 4.0);
    nut(cfg, &mut o, vv(8.6, 4.4, 0.75), cfg.pick(1.05, 1.4));
    for t in [24.0, -42.0, 78.0, 142.0, 218.0, 262.0] {
        let q = az(t) * 10.7;
        if feet.iter().all(|c| (q - *c)[0].hypot((q - *c)[1]) > 4.6) {
            o.push(add(Sphere(vv(q[0], q[1], 0.35), cfg.pick(0.4, 0.55)), 0.03));
        }
    }
    f.apply_ops(&o);
    f.floor(hh - 0.6);
    f.map(|p, d| d.max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.2) - 0.8 * ((p[2] - hh - 1.0) / 3.0).clamp(0.0, 1.0)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    figure(one_piece(bevel_base(diam, cfg).union(&f.to_solid()?))?, &[])
}
