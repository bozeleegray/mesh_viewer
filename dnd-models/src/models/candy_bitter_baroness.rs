//! Baroness Bittersweet, Medium, 25 mm base: the villain of the candy realm, who tasted sugar once and swore that no
//! one else would. She stands in a gown of pleated wrapper with dark chocolate poured over it, splinters of the same
//! chocolate for a collar and crown, a whisk for a scepter, and on her palm a truffle that she would like you to try.
//!
//! Her tasters have rebelled. One mouse sits slumped against her hem, felled by a single bite. While she looks down her
//! nose at it, a second mouse on her forearm empties a paper cone of sugar over the truffle.
use crate::bases::base_dims;
use crate::geom::{basis, interp, linspace, rot, v, M3, UP, V3};
use crate::kits::candy::{self, TwistTube};
use crate::kits::fur::{fur_pass, Bald, LockFur};
use crate::kits::garb::Dress;
use crate::kits::place::{Disc, Local};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::prims::Blade;
use crate::kits::undead::{even, spline, taper};
use crate::noise::Noise3;
use crate::sdf::{add, rod, ops_bounds, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{FRAC_PI_3, FRAC_PI_4, PI, TAU};

/// Cocoa bean: flat on one side, a crease along the other, its thin shell veined and cracked at one end.
fn cocoa_bean(cfg: &Cfg, c: V3, turn: f64) -> Vec<Op> {
    let m = rot(9.0, -7.0, turn);
    let at = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    let vein = move |p: V3| {
        let q = m.inv(p - c);
        let a = q[2].atan2(q[1]);
        0.07 * (7.0 * a + 0.9 * (2.1 * q[0]).sin()).sin() + 0.05 * (3.0 * q[0] + 2.0 * a).sin()
    };
    let mut ops = vec![
        add(Displace(Ellipsoid(c, v(1.3, 0.78, 0.68), m), vein, 0.13), 0.08),
        add(Ellipsoid(at(-0.45, 0.05, 0.0), v(0.85, 0.84, 0.68), m), 0.25), // fuller at one end
    ];
    if !cfg.fdm {
        ops.push(sub(even(&[at(-1.1, 0.0, 0.6), at(0.0, 0.08, 0.76), at(1.2, 0.0, 0.42)], 0.16), 0.08));
        ops.push(sub(even(&[at(1.25, -0.4, 0.3), at(0.8, -0.1, 0.62), at(0.85, 0.35, 0.55), at(0.6, 0.6, 0.4)], 0.09), 0.04));
    }
    ops
}

/// Two squares of a chocolate bar in their frames, snapped off the rest: molded slopes, a ragged break on the -x side.
fn chocolate(cfg: &Cfg, c: V3, m: M3, seed: u64) -> Vec<Op> {
    let l = Local::new(c, m, 1.0);
    let n = Noise3::with_size(0.7, seed, 24);
    let snapped = move |p: V3| {
        let q = m.inv(p - c);
        0.32 * n.at(p) * ((-q[0] - 0.9) / 0.4).clamp(0.0, 1.0)
    };
    let mut ops = vec![add(Displace(Cuboid(c, v(1.45, 1.35, 0.42), 0.12, m), snapped, 0.3), 0.05)];
    for y in [-0.66, 0.66] {
        // a frustum with a sunken panel and the maker's bean on it
        ops.push(add(l.cuboid([0.05, y, 0.45], [1.18, 0.54, 0.26], 0.2), 0.05));
        ops.push(sub(l.cuboid([0.05, y, 0.78], [0.86, 0.28, 0.13], 0.06), 0.05));
        ops.push(add(l.ell([0.05, y, 0.68], [0.42, 0.18, 0.13]), 0.03));
    }
    if !cfg.fdm {
        ops.push(sub(even(&[l.p(-1.5, 0.3, 0.5), l.p(-0.8, 0.1, 0.72), l.p(-0.5, -0.4, 0.5), l.p(0.2, -0.3, 0.55)], 0.08), 0.03)); // the crack ran on
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (diam, seed) = (25.0, 4825);
    let (_, h, r_top) = base_dims(diam);
    let s = 0.96;
    let g = h + 0.3;
    let pz = g + 15.8 * s;
    let jt = Pose {
        scale: s,
        pelvis: v(0.0, 0.8, pz),
        pelvis_rot: v(-3.0, 0.0, 4.0),
        chest_rot: v(-5.0, 0.0, 6.0),
        head_rot: v(22.0, -4.0, -26.0), // down her nose, at the mouse by her hem
        head_scale: 1.0,
        span_mul: 0.84,
        ankle: Sides(v(-1.6, 0.4, g + 1.3), v(1.6, 1.0, g + 1.3)),
        hand: Sides(v(-7.0, -3.2, h + 17.4), v(6.8, -5.6, h + 18.4)),
        elbow_pole: Sides(v(-1.0, 0.5, -0.6), v(0.8, 0.4, -1.0)),
        ..Pose::default()
    }.solve();
    let rc = jt.rc;
    let chest = |x: f64, y: f64, z: f64| jt.chest + rc * (v(x, y, z) * s);
    let mut ops = pose::torso(&jt, -0.55, 0.84);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.82, true));
        let q = jt.sh[sx] + UP * 0.1;
        ops.push(add(Ellipsoid(q + v(sx * 0.3, 0.0, 0.0), v(1.9, 1.8, 1.75), M3::ID), 0.3)); // puffed sleeve
        if !cfg.fdm {
            // pleats that run over the puff; the lands are too thin for FDM
            for a in (0..10).map(|i| f64::from(i) * TAU / 10.0) {
                let o = v(0.0, a.cos(), a.sin());
                let line: Vec<V3> = linspace(0.35, 2.0, 12).map(|t| q + v(sx * (0.3 + 1.9 * t.cos()), 0.0, 0.0) + o * (1.8 * t.sin())).collect();
                det.push(sub(even(&line, 0.17), 0.08));
            }
        }
        // the band that gathers the puff
        let down = (jt.elbow[sx] - jt.sh[sx]).unit();
        ops.push(add(Ring(jt.sh[sx] + down * 1.95, down, 0.95, cfg.r_feature(0.3)), 0.1));
    }
    ops.push(add(Ellipsoid(chest(0.0, -1.3, 0.7), v(2.35, 1.35, 1.25), rc), 0.5));
    // gown: pleated wrapper, then the poured chocolate
    let gown = Dress {
        c: v(0.0, 0.6, 0.0),
        rx: 2.75,
        ry: 2.35,
        z_top: pz + 1.9,
        z_bot: h + 0.45,
        flare: 0.4,
        folds: (0.36, 22.0),
        hem_amp: 0.18,
        bead: 0.36,
        back_bulge: 0.4,
    };
    let over = Dress { rx: 2.8, ry: 2.4, z_top: pz + 2.0, z_bot: h + 3.0, folds: (0.12, 10.0), hem_amp: 0.0, bead: 0.0, ..gown };
    ops.push(add(gown, 0.5));
    ops.push(add(candy::coat(over.clone(), 0.42, h + 9.0, 5.4, 13, seed, (0.0, 0.6)), 0.12));
    ops.push(add(Ring(jt.pelvis + v(0.0, -0.1, 2.0), jt.rp * UP, 2.55, 0.42), 0.12));
    ops.extend(bow(cfg, &over, jt.pelvis + jt.rp * v(0.0, 2.6, 2.05)));
    // collar of chocolate splinters
    let collar = ops.len();
    let neck = jt.neck + rc * v(0.0, 0.7, -0.7);
    for (i, a) in linspace(-1.75, 1.75, 9).enumerate() {
        let o = rc * v(a.sin(), 0.95 * a.cos() + 0.18, 0.0).unit();
        let d = (o * 0.62 + rc * v(0.0, 0.05, 1.0)).unit();
        let l = if i % 2 == 0 { 6.6 } else { 5.0 } - 1.4 * a.abs() / 1.75;
        let b = neck + o * 1.25;
        let n = (o - d * o.dot(d)).unit();
        ops.push(add(Blade::new(&[b - d * 0.8, b + d * (0.55 * l), b + d * l], &[0.95, 1.05, 0.32], 1.1, n), 0.12));
        if !cfg.fdm {
            // broken off a bar: the grooves between its squares
            for (t, face) in [(0.42, 0.6), (0.42, -0.6), (0.68, 0.6), (0.68, -0.6)] {
                let (c, side) = (b + d * (t * l) + n * face, d.cross(n) * 1.2);
                ops.push(sub(rod(c - side, c + side, 0.16), 0.06));
            }
        }
    }
    let arc =
        |x: f64, y: f64, z: f64, end: f64, n: usize| linspace(-end, end, n).map(|a| neck + rc * v(x * a.sin(), y * a.cos(), z)).collect::<Vec<_>>();
    ops.push(add(even(&arc(1.75, 1.2, -0.1, 1.9, 13), cfg.pick(0.62, 0.95)), 0.25));
    candy::stout_ops(cfg, &mut ops[collar..]);
    if cfg.fdm {
        ops.push(add(even(&arc(1.5, 1.05, 0.9, 1.5, 9), 0.8), 0.3)); // fill the gaps between the roots of the splinters
    }
    // head: sharp cheeks, thin arched brows, piled hair
    let (hb, hd) = pose::head(cfg, &jt, true, false, 0.86, false);
    let p = |x: f64, y: f64, z: f64| jt.on_head(v(x, y, z));
    let (r, hs) = (jt.rh, jt.hs);
    ops.extend(hb);
    det.extend(hd);
    for sx in [-1.0, 1.0] {
        // one brow raised, the other one drawn down
        let lift = if sx > 0.0 { 0.3 } else { 0.0 };
        let brow = [p(sx * 0.25, -2.25, 0.32 + 0.4 * lift), p(sx * 0.75, -2.12, 0.72 + lift), p(sx * 1.4, -1.75, 0.8 + 0.5 * lift)];
        det.push(add(even(&brow, cfg.r_feature(0.3)), 0.06));
        det.push(add(Sphere(p(sx, -1.65, -0.6), 0.42 * hs), 0.3));
        det.push(add(Ellipsoid(p(sx * 0.6, -2.08, 0.08), v(0.4, 0.24, 0.17) * hs, r), 0.05)); // heavy lid
        // corner of the mouth, pulled down
        det.push(sub(even(&[p(sx * 0.42, -2.33, -1.5), p(sx * 0.68, -2.2, -1.62), p(sx * 0.82, -2.08, -1.86)], 0.1), 0.05));
        let curl = [p(sx * 1.9, -0.5, 0.6), p(sx * 2.15, -0.7, -0.8), p(sx * 1.95, -0.9, -2.0), p(sx * 2.3, -1.2, -2.6)];
        det.push(add(taper(&spline(&curl, 5), 0.45, 0.32), 0.1));
    }
    det.push(add(Cone(p(0.0, -1.85, -1.85), p(0.0, -2.2, -2.2), 0.55 * hs, 0.36 * hs), 0.2)); // pointed chin
    det.push(add(Sphere(p(0.92, -1.98, -1.12), cfg.r_feature(0.24 * hs)), 0.03)); // beauty spot
    ops.push(add(Ellipsoid(p(0.0, 0.55, 0.65), v(2.15, 2.3, 1.95) * hs, r), 0.12));
    let up = (r * v(0.1, 0.42, 1.0)).unit();
    let b = basis(up, r * v(0.0, -1.0, 0.0));
    let q0 = p(0.0, 0.6, 1.2);
    let hair = ops.len();
    let coil: Vec<(V3, f64)> = linspace(0.0, 1.0, 90)
        .map(|t| {
            let a = TAU * 3.4 * t;
            let out = (b.0[0] * a.cos() + b.0[1] * a.sin()) * (1.75 * (1.0 - t).powf(0.8));
            (q0 + out + up * (0.3 + 6.0 * t), interp(t, &[0.0, 0.6, 1.0], &[1.0, 0.85, 0.36]))
        })
        .collect();
    let (line, radii): (Vec<V3>, Vec<f64>) = coil.into_iter().unzip();
    for i in (0..89).step_by(14) {
        let j = (i + 14).min(89);
        ops.push(add(Tube::new(&line[i..=j], &radii[i..=j], true), 0.08)); // in pieces, each with a small box
    }
    ops.push(add(Cone(q0, q0 + up * 4.6, 1.6, 0.4), 0.2));
    // crown of splinters
    for (x, l) in linspace(-1.0, 1.0, 5).zip([2.4, 2.7, 3.4, 2.7, 2.4]) {
        let b = p(1.95 * x.sin(), 0.35 - 2.0 * x.cos(), 1.35);
        let d = (r * v(0.45 * x.sin(), -0.25, 1.0)).unit();
        let n = r * v(x.sin(), -x.cos(), 0.2).unit();
        ops.push(add(Blade::new(&[b - d * 0.4, b + d * 1.2, b + d * l], &[0.66, 0.66, 0.3], 0.95, n - d * n.dot(d)), 0.1));
    }
    let band: Vec<V3> = linspace(-1.5, 1.5, 11).map(|a| p(2.05 * a.sin(), 0.35 - 2.15 * a.cos(), 1.2)).collect();
    ops.push(add(even(&band, 0.42), 0.1));
    candy::stout_ops(cfg, &mut ops[hair..]);
    // whisk scepter
    let n0 = det.len();
    let hr = jt.hand[-1.0];
    let ax = v(-0.05, -0.05, 1.0).unit();
    let (fb, fd) = pose::fist(cfg, hr, ax, v(-1.0, 0.3, 0.0), 0.86);
    det.extend(fb);
    det.extend(fd);
    let top = hr + ax * 5.4;
    let low = hr - ax * ((hr[2] - h - 0.4) / ax[2]);
    det.push(add(rod(low, top, cfg.r_haft(0.52)), 0.05));
    det.push(add(TwistTube::new(&[top - ax * 2.6, top - ax, top + ax * 0.6], 0.85, 4, 0.16, 3.0), 0.05));
    det.push(add(Sphere(low + ax * 0.8, 0.85), 0.05));
    for k in 0..3 {
        let a = f64::from(k) * FRAC_PI_3 + 0.2;
        let o = v(a.cos(), a.sin(), 0.0);
        let wire = [(0.4, 0.2), (2.8, 1.7), (5.4, 1.9), (7.3, 0.0), (5.4, -1.9), (2.8, -1.7), (0.4, -0.2)].map(|(z, x)| top + ax * z + o * x);
        det.push(add(even(&spline(&wire, 6), cfg.r_feature(0.36)), 0.06));
    }
    let pod = top + ax * 4.0;
    det.push(add(Ellipsoid(pod, v(1.15, 1.15, 2.2), M3::ID), 0.05));
    det.push(add(rod(top + ax * 0.3, pod, 0.42), 0.1));
    for a in (0..cfg.choose(8, 0)).map(|i| f64::from(i) * FRAC_PI_4) {
        let rib: Vec<V3> = linspace(-1.2, 1.2, 7).map(|t| pod + v(1.1 * a.cos() * t.cos(), 1.1 * a.sin() * t.cos(), 2.15 * t.sin())).collect();
        det.push(sub(even(&rib, 0.14), 0.05));
    }
    candy::stout_ops(cfg, &mut det[n0..]);
    // the truffle
    let hl = jt.hand[1.0];
    det.extend(offering_hand(cfg, hl, v(0.2, -1.0, 0.0).unit()));
    let tr = hl + v(0.15, -0.5, 1.35);
    // rolled in the hand, not cast: not quite round
    let lumpy = Displace(Sphere(tr, 1.3), move |p: V3| 0.07 * (1.9 * p[0] + 1.3 * (1.7 * p[2]).sin()).sin(), 0.08);
    det.push(add(candy::sugar(lumpy, 3, 0.09), 0.1));
    det.push(add(candy::coat(Sphere(tr, 1.32), 0.2, tr[2] + 0.35, 0.8, 6, 2, (tr[0], tr[1])), 0.03));
    ops.extend(det);
    let mut body = candy::figure_field(cfg, &ops, h, 0.107);
    let trim = bodice(cfg, &body, &jt);
    body.apply_ops(&trim);
    let mut ground = vec![candy::frosting(h, r_top, seed, 0.6, 1.0)];
    let u = cfg.pick(1.0, 0.88); // FDM: the puddles end inside the base top, without a thin lip
    for (x, y, a, b) in [(0.0, 0.5, 9.4, 9.0), (-6.4, -5.4, 3.6, 2.6), (6.8, 5.4, 3.0, 3.0), (3.0, -8.4, 2.4, 1.8)] {
        ground.push(add(Ellipsoid(v(x * u, y * u, h + 0.55), v(a * u, b * u, 0.62), M3::ID), 0.5));
    }
    // it is still dripping off the hem: rings run out in the puddles, with the drop standing in the middle
    for (x, y, r) in [(-6.7, -5.3, 1.7), (6.9, 5.6, 1.6), (-7.6, 0.2, 1.3), (3.0, 8.2, 1.3), (7.4, 0.9, 1.2)] {
        let c = v(x * u, y * u, h + 0.98);
        for k in [1.0, 0.55] {
            ground.push(add(Ring(c, UP, r * k, cfg.r_feature(0.24)), 0.18));
        }
        ground.push(add(Cone(c - UP * 0.2, c + UP * 0.55, 0.42, cfg.r_feature(0.3)), 0.2));
    }
    // chocolates and cocoa beans
    for (x, y, a) in [(8.4, -3.8, 15.0), (-8.8, 3.6, 50.0)] {
        ground.extend(chocolate(cfg, v(x, y, h + 1.2), rot(6.0, 5.0, a), a as u64));
    }
    for (x, y, a) in [(3.2, -10.0, 0.4f64), (6.0, -7.4, 2.0), (-6.4, 7.6, 1.1)] {
        ground.extend(cocoa_bean(cfg, v(x, y, h + 1.2), a.to_degrees()));
    }
    figure(candy::assemble(cfg, diam, seed, vec![body, sweetener(cfg, h, tr), taster(cfg, h)], &ground, 0.113)?, &[("crown", jt.crown[2] - h)])
}

/// Bow of wrapper paper on the back of the belt, at c: two pleated fans like the ends of a wrapped sweet, and two tails
/// that lie on the gown.
fn bow(cfg: &Cfg, gown: &Dress, c: V3) -> Vec<Op> {
    let mut ops = Vec::new();
    let half = cfg.pick(0.42, 0.6);
    let depth = cfg.pick(0.24, 0.16);
    for sx in [-1.0, 1.0] {
        let along = v(sx, 0.2, 0.22).unit();
        let m = basis(along, UP); // columns: across the paper, up, outward
        let fan = move |p: V3| {
            let q = m.inv(p - c);
            let (r, a) = (q[2].hypot(q[1]), q[1].atan2(q[2]));
            let fold = (11.0 * a).cos();
            let sheet = (q[0] - depth * fold * (r / 2.2).min(1.2)).abs() - half;
            let edge = (r - 3.5 - 0.2 * fold).max(r * (a.abs() - 0.62).clamp(-1.5, 1.5));
            smax(sheet, edge, 0.2) * 0.75
        };
        let e = c + along * 1.9;
        ops.push(add(Func(fan, e - v(2.6, 1.6, 2.9), e + v(2.6, 1.6, 2.9)), 0.1));
        let on_gown = |x: f64, z: f64| {
            let deep = gown.z_top - z;
            let a = PI - x / gown.rc(PI, deep);
            let r = gown.rc(a, deep) + 0.45;
            gown.c.with_z(z) + v(r * a.sin(), -r * a.cos(), 0.0)
        };
        let tail = [(0.3, c[2] - 0.2), (0.9, c[2] - 3.4), (1.5, c[2] - 6.8)].map(|(x, z)| on_gown(sx * x, z));
        let normal = v(sx * 0.25, 1.0, 0.4);
        ops.push(add(Blade::new(&tail, &[0.6, 0.85, 1.1], cfg.pick(0.9, 1.2), normal), 0.08));
    }
    ops.push(add(Ellipsoid(c + v(0.0, 0.1, 0.0), v(0.8, 0.75, 0.95), M3::ID), 0.12));
    ops
}

/// Her left hand, palm up, the fingers curled round the front of what lies on it; the thumb is on the outside.
fn offering_hand(cfg: &Cfg, c: V3, fwd: V3) -> Vec<Op> {
    let out = fwd.cross(UP) * -1.0;
    let thin = cfg.r_feature(0.28);
    let mut ops = vec![add(Ellipsoid(c, v(1.0, 0.42, 0.95), M3([out, UP, out.cross(UP)])), 0.2)];
    for i in 0..4 {
        let x = -0.75 + 0.5 * f64::from(i);
        let len = [0.85, 1.0, 1.05, 0.95][i as usize];
        let a = c + out * x + fwd * 0.6;
        let line = [a, a + fwd * (0.95 * len) + UP * 0.12, a + fwd * (1.4 * len) + UP * 0.95];
        ops.push(add(Tube::new(&line, &[0.3, thin, thin], false), 0.06));
    }
    ops.push(add(Tube::new(&[c + out * 0.7 - fwd * 0.2, c + out * 1.4 + fwd * 0.35 + UP * 0.35, c + out * 1.5 + fwd * 0.7 + UP * 1.1], &[0.36, 0.3, thin], false), 0.12));
    ops
}

/// Lacing, choker and a drop of chocolate on a chain, laid on the finished bodice.
fn bodice(cfg: &Cfg, f: &Field, jt: &Joints) -> Vec<Op> {
    let (rc, thin) = (jt.rc, cfg.r_feature(0.3));
    let on = |x: f64, z: f64| f.surface_point(jt.chest + rc * v(0.5 * x, 0.0, z), rc * v(0.5 * x, -2.4, 0.0), 4.5);
    let mut ops = Vec::new();
    let mut line = |pts: &[(f64, f64)], r: f64| {
        let q: Vec<V3> = pts.iter().filter_map(|&(x, z)| on(x, z)).collect();
        if q.len() == pts.len() {
            ops.push(add(even(&q, r), 0.05));
        }
    };
    for z in [-2.7, -1.6] {
        for sg in [-1.0, 1.0] {
            line(&[(-0.65 * sg, z), (0.0, z + 0.5), (0.65 * sg, z + 1.0)], thin);
        }
    }
    line(&[(-1.5, 2.7), (-0.9, 2.1), (0.0, 1.75), (0.9, 2.1), (1.5, 2.7)], thin);
    if let Some(q) = on(0.0, 1.45) {
        ops.push(add(Ellipsoid(q, v(0.5, 0.42, 0.65), rc), 0.05));
    }
    ops.push(add(Ring(jt.neck - rc * v(0.0, 0.0, 0.15), rc * UP, 1.0, cfg.r_feature(0.32)), 0.06));
    ops
}

/// Joints of a mouse that sits or stands like a person; `Sides`: its right, then its left.
struct Mouse {
    hips: V3,
    chest: V3,
    head: V3,
    /// Where the nose points, and the top of the head.
    gaze: V3,
    top: V3,
    knee: Sides,
    heel: Sides,
    toe: Sides,
    elbow: Sides,
    hand: Sides,
    tail: Vec<V3>,
    /// Knocked out: crossed eyes, the tongue hanging from an open mouth.
    out_cold: bool,
}

impl Mouse {
    /// The furred mouse with `things` that it holds.
    fn field(&self, cfg: &Cfg, h: f64, seed: u64, things: Vec<Op>) -> Field {
        let (hips, chest) = (self.hips, self.chest);
        let trunk = chest - hips;
        let front = self.gaze.perp(trunk.unit());
        let left = trunk.cross(front).unit();
        let m = basis(trunk, front);
        let limb = cfg.r_feature(0.36);
        let mut ops = vec![
            add(Ellipsoid(hips, v(1.25, 1.15, 1.2), m), 0.0),
            add(Cone(hips, chest, 1.05, 0.9), 0.3),
            add(Ellipsoid(chest, v(1.1, 0.92, 1.0), m), 0.35),
            add(Cone(chest, self.head, 0.85, 0.8), 0.3),
            add(taper(&spline(&self.tail, 7), 0.5, cfg.r_haft(0.4)), 0.2),
        ];
        for (sx, heel) in self.heel.both() {
            let (knee, toe) = (self.knee[sx], self.toe[sx]);
            ops.push(add(Tube::new(&[hips + left * (0.7 * sx), knee], &[0.85, 0.6], false), 0.25));
            ops.push(add(Tube::new(&[knee, heel], &[0.55, 0.42], false), 0.15));
            ops.push(add(Cone(heel, toe, 0.44, 0.46), 0.1));
            let d = (toe - heel).unit();
            for k in [-1.0, 0.0, 1.0] {
                let b = toe + left * (0.32 * k);
                ops.push(add(Cone(b, b + d * 0.55 + left * (0.25 * k), limb * 0.85, cfg.r_feature(0.3)), 0.05));
            }
            let (elbow, hand) = (self.elbow[sx], self.hand[sx]);
            ops.push(add(Tube::new(&[chest + left * (0.75 * sx) + trunk.unit() * 0.2, elbow, hand], &[0.62, 0.45, limb], false), 0.2));
            ops.push(add(Sphere(hand, 0.48), 0.1));
        }
        ops.extend(self.skull(cfg));
        candy::stout_ops(cfg, &mut ops);
        let mut all = self.features();
        all.extend(things);
        candy::stout_ops(cfg, &mut all);
        let (lo, hi) = ops_bounds(&all);
        let (a, b) = ops_bounds(&ops);
        let (lo, hi) = (lo.min(a) - V3::splat(0.6), hi.max(b) + V3::splat(0.6));
        let mut f = Field::new(v(lo[0], lo[1], lo[2].max(h - 0.8)), hi, cfg.vox(0.1));
        f.apply_ops(&ops);
        // a short coat, combed down the body and back over the head
        let nose = self.head + self.gaze.unit() * 1.7;
        let coat = [
            LockFur::new(cfg, vec![(hips, chest, 1.4)], hips - chest, 0.3, 0.8, 0.09, seed),
            LockFur::new(cfg, vec![(self.head, nose, 0.9)], self.head - nose, 0.24, 0.5, 0.05, seed + 1),
        ];
        fur_pass(&mut f, &coat, &Bald, &[(nose, nose, 0.5)], 0.5);
        f.apply_ops(&all);
        f
    }

    /// Axes of the head: to its left, up, forward; and a point in them.
    fn head_axes(&self) -> (M3, impl Fn(f64, f64, f64) -> V3 + Copy + use<>) {
        let (m, c) = (basis(self.gaze, self.top), self.head);
        (m, move |x: f64, y: f64, z: f64| c + m * v(x, y, z))
    }

    fn skull(&self, cfg: &Cfg) -> Vec<Op> {
        let (m, p) = self.head_axes();
        let mut ops = vec![
            add(Ellipsoid(self.head, v(1.05, 1.0, 1.1), m), 0.25),
            add(Cone(p(0.0, -0.05, 0.6), p(0.0, -0.05, 1.65), 0.72, 0.42), 0.25),
        ];
        if self.out_cold {
            ops.push(add(Cone(p(0.0, -0.6, 0.4), p(0.0, -1.15, 1.1), 0.55, 0.38), 0.15)); // jaw, dropped
            ops.push(sub(Cone(p(0.0, -0.55, 0.95), p(0.0, -0.72, 1.9), 0.24, 0.32), 0.08));
        }
        for sx in [-1.0, 1.0] {
            // round ears, cupped to the front
            let (e, d) = (p(1.0 * sx, 1.1, -0.25), m * v(0.35 * sx, 0.1, 0.9).unit());
            let em = basis(d, m * v(0.35 * sx, 1.0, 0.0));
            ops.push(add(Ellipsoid(e, v(1.0, 1.05, cfg.pick(0.44, 0.66)), em), 0.12));
            if !cfg.fdm {
                ops.push(sub(Ellipsoid(e + d * 0.5, v(0.7, 0.75, 0.4), em), 0.08));
            }
        }
        ops
    }

    fn features(&self) -> Vec<Op> {
        let (m, p) = self.head_axes();
        let mut ops = vec![add(Sphere(p(0.0, 0.08, 1.98), 0.34), 0.06)];
        for sx in [-1.0, 1.0] {
            ops.push(add(Ellipsoid(p(0.3 * sx, -0.25, 1.5), v(0.36, 0.32, 0.42), m), 0.12)); // whisker pads
            let c = p(0.62 * sx, 0.42, 0.74);
            let n = m * v(0.55 * sx, 0.42, 0.72).unit();
            let e = basis(n, m * v(0.0, 1.0, 0.0));
            if self.out_cold {
                ops.push(add(Ellipsoid(c, v(0.6, 0.6, 0.34), e), 0.06));
                for k in [-1.0, 1.0] {
                    let bar = e * v(0.33, 0.33 * k, 0.0);
                    ops.push(sub(rod(c + n * 0.36 - bar, c + n * 0.36 + bar, 0.14), 0.03));
                }
            } else {
                ops.push(add(Sphere(c, 0.42), 0.04));
                ops.push(add(Cone(p(0.3 * sx, 0.95, 0.85), p(0.95 * sx, 1.08, 0.5), 0.22, 0.2), 0.1)); // raised brow
            }
        }
        if self.out_cold {
            let tongue = [p(0.0, -0.75, 0.9), p(0.2, -0.85, 1.6), p(0.5, -1.25, 1.85), p(0.65, -1.8, 1.7)];
            ops.push(add(Tube::new(&tongue, &[0.3, 0.34, 0.38, 0.36], false), 0.05));
        } else {
            ops.push(add(Cone(p(0.0, -0.3, 1.62), p(0.0, -0.72, 1.55), 0.3, 0.3), 0.04)); // front teeth
        }
        ops
    }
}

/// The mouse on her left forearm, which pours sugar over the truffle at t.
fn sweetener(cfg: &Cfg, h: f64, t: V3) -> Field {
    let at = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mouse = Mouse {
        hips: at(6.0, -1.9, 21.0),
        chest: at(6.1, -2.7, 22.7),
        head: at(5.75, -3.35, 24.35),
        gaze: v(-0.3, -0.95, 0.05),
        top: v(-0.12, 0.0, 1.0),
        knee: Sides(at(5.1, -3.0, 20.8), at(7.1, -2.9, 20.8)),
        heel: Sides(at(5.6, -2.1, 19.8), at(6.6, -2.0, 19.8)),
        toe: Sides(at(5.8, -3.2, 19.5), at(6.8, -3.1, 19.5)),
        elbow: Sides(at(5.6, -4.1, 22.2), at(7.6, -3.0, 22.2)),
        hand: Sides(at(6.6, -5.0, 22.8), at(7.9, -4.1, 22.85)),
        tail: vec![at(6.0, -1.2, 20.6), at(6.9, -0.6, 20.0), at(7.0, -1.0, 18.9), at(6.0, -1.5, 18.6), at(4.9, -2.1, 19.0), at(4.3, -2.9, 18.3)],
        out_cold: false,
    };
    // paper cone, held level by the mouth and the point
    let (point, mouth) = (at(8.4, -3.4, 24.0), at(7.1, -5.6, 22.9));
    let ax = (mouth - point).unit();
    let mut things = vec![
        add(Disc::new(point, mouth, 0.4, 1.15), 0.05),
        add(Sphere(point, 0.42), 0.05),
        add(Ring(mouth, ax, 1.12, cfg.r_feature(0.3)), 0.05),
    ];
    if !cfg.fdm {
        // the edge of the rolled paper winds round the cone
        let m = basis(ax, UP);
        let seam: Vec<V3> = linspace(0.0, 1.0, 14)
            .map(|u| {
                let (a, r) = (0.6 + 2.6 * u, 0.44 + 0.75 * u);
                point.lerp(mouth, u) + (m.0[0] * a.cos() + m.0[1] * a.sin()) * r
            })
            .collect();
        things.push(sub(even(&seam, 0.12), 0.05));
    }
    // the sugar: out of the cone, down onto the truffle and in a heap over it
    let crown = t + UP * 1.3;
    let fall = [mouth, mouth + ax * 0.75, mouth.lerp(crown, 0.5) - v(0.0, 0.55, 0.0), crown + UP * 0.2];
    things.push(add(candy::sugar(Ellipsoid(mouth + ax * 0.1, v(0.95, 0.95, 0.6), basis(ax, UP)), 5, 0.07), 0.05));
    things.push(add(candy::sugar(Tube::new(&spline(&fall, 6), &[0.75; 19], false), 6, 0.07), 0.1));
    things.push(add(candy::sugar(Ellipsoid(crown - UP * 0.1, v(1.15, 1.15, 0.55), M3::ID), 7, 0.07), 0.25));
    mouse.field(cfg, h, 4831, things)
}

/// The mouse that tried one: slumped against the gown, the bitten truffle under its hand.
fn taster(cfg: &Cfg, h: f64) -> Field {
    // out from the axis of the gown, to the mouse's left, up from the base top
    let (d, t) = (v(-0.371, -0.929, 0.0), v(0.929, -0.371, 0.0));
    let at = move |x: f64, y: f64, z: f64| v(0.0, 0.6, h) + d * x + t * y + UP * z;
    let mouse = Mouse {
        hips: at(9.4, 0.0, 2.0),
        chest: at(8.65, 0.0, 3.75),
        head: at(8.15, 0.15, 5.45),
        gaze: d * 0.85 + UP * 0.32 + t * 0.12,
        top: UP - d * 0.35 + t * 0.35,
        knee: Sides(at(10.3, -1.3, 2.4), at(10.3, 1.2, 2.4)),
        heel: Sides(at(11.1, -1.5, 1.5), at(11.1, 1.2, 1.5)),
        toe: Sides(at(11.3, -1.8, 2.7), at(11.3, 1.35, 2.7)),
        elbow: Sides(at(9.2, -1.7, 2.6), at(9.6, 1.6, 3.2)),
        hand: Sides(at(9.4, -2.7, 1.55), at(10.0, 2.1, 2.75)),
        tail: vec![at(9.5, -0.6, 1.6), at(10.4, -2.4, 1.3), at(10.6, -3.9, 1.35), at(9.9, -5.2, 1.4), at(9.3, -5.8, 1.7)],
        out_cold: true,
    };
    let truffle = at(10.2, 2.9, 1.85);
    let mut things = vec![add(candy::sugar(Sphere(truffle, 1.15), 9, 0.05), 0.05)];
    let bite = truffle + (d * 0.75 + UP * 0.65 + t * 0.2).unit() * 1.15;
    for k in [-0.5, 0.0, 0.5] {
        things.push(sub(Sphere(bite + t * k + UP * (0.12 - 0.5 * k * k), 0.42), 0.03)); // the marks of its teeth
    }
    mouse.field(cfg, h, 4841, things)
}
