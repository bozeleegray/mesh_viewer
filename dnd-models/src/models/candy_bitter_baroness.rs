//! Baroness Bittersweet, Medium, 25 mm base: the villain of the candy realm, who tasted sugar once and swore that no
//! one else would. She stands in a gown of pleated wrapper with dark chocolate poured over it, splinters of the same
//! chocolate for a collar and crown, a whisk for a scepter, and on her palm a single truffle that she would like you
//! to try.
use crate::bases::base_dims;
use crate::geom::{basis, interp, linspace, rot, v, Pair, M3, UP, V3};
use crate::kits::candy::{self, TwistTube};
use crate::kits::garb::Dress;
use crate::kits::pose::{self, Pose};
use crate::kits::prims::Blade;
use crate::kits::undead::{even, spline, taper};
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{FRAC_PI_3, FRAC_PI_4, TAU};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (diam, seed) = (25.0, 4825);
    let (_, h, r_top) = base_dims(diam);
    let s = 0.96;
    let g = h + 0.3;
    let pz = g + 15.8 * s;
    let jt = pose::solve_pose(&Pose {
        scale: s,
        pelvis: v(0.0, 0.8, pz),
        pelvis_rot: v(-3.0, 0.0, 4.0),
        chest_rot: v(-5.0, 0.0, 6.0),
        head_rot: v(9.0, 5.0, 8.0),
        head_scale: 1.0,
        span_mul: 0.84,
        ankle: Pair([v(-1.6, 0.4, g + 1.3), v(1.6, 1.0, g + 1.3)]),
        hand: Pair([v(-7.0, -3.2, h + 17.4), v(6.8, -5.6, h + 18.4)]),
        elbow_pole: Pair([v(-1.0, 0.5, -0.6), v(0.8, 0.4, -1.0)]),
        ..Pose::default()
    });
    let rc = jt.rc;
    let chest = |x: f64, y: f64, z: f64| jt.chest + rc * (v(x, y, z) * s);
    let mut ops = pose::torso_ops(&jt, -0.55, 0.84);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm_ops(&jt, sx, 0.82, true));
        let q = jt.sh[sx] + UP * 0.1;
        ops.push(add(Ellipsoid(q + v(sx * 0.3, 0.0, 0.0), v(1.9, 1.8, 1.75), M3::ID), 0.3)); // puffed sleeve
        if !cfg.fdm {
            // pleats; the lands are too thin for FDM
            for a in (0..8).map(|i| f64::from(i) * FRAC_PI_4) {
                let o = v(0.0, a.cos(), a.sin());
                det.push(sub(rod(q + v(sx * 2.1, 0.0, 0.0) + o * 0.5, q + v(sx * 0.4, 0.0, 0.0) + o * 1.95, 0.13), 0.1));
            }
        }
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
    ops.push(add(candy::coat(over, 0.42, h + 9.0, 5.4, 13, seed, (0.0, 0.6)), 0.12));
    ops.push(add(Ring(jt.pelvis + v(0.0, -0.1, 2.0), jt.rp * UP, 2.55, 0.42), 0.12));
    // lacing on the bodice
    for (z, y) in [(0.1, -2.2), (1.2, -2.35), (-1.0, -2.2)] {
        for sg in [-1.0, 1.0] {
            let q = chest(0.0, y, z);
            det.push(add(rod(q + v(-0.62 * sg, 0.05, -0.4), q + v(0.62 * sg, 0.05, 0.4), cfg.r_feature(0.3)), 0.06));
        }
    }
    // collar of chocolate splinters
    let collar = ops.len();
    let neck = jt.neck + rc * v(0.0, 0.7, -0.7);
    for (i, a) in linspace(-1.75, 1.75, 9).enumerate() {
        let o = rc * v(a.sin(), 0.95 * a.cos() + 0.18, 0.0).unit();
        let d = (o * 0.62 + rc * v(0.0, 0.05, 1.0)).unit();
        let l = if i % 2 == 0 { 6.6 } else { 5.0 } - 1.4 * a.abs() / 1.75;
        let b = neck + o * 1.25;
        ops.push(add(Blade::new(&[b - d * 0.8, b + d * (0.55 * l), b + d * l], &[0.95, 1.05, 0.32], 1.1, o - d * o.dot(d)), 0.12));
    }
    let arc =
        |x: f64, y: f64, z: f64, end: f64, n: usize| linspace(-end, end, n).map(|a| neck + rc * v(x * a.sin(), y * a.cos(), z)).collect::<Vec<_>>();
    ops.push(add(even(&arc(1.75, 1.2, -0.1, 1.9, 13), cfg.pick(0.62, 0.95)), 0.25));
    candy::stout_ops(cfg, &mut ops[collar..]);
    if cfg.fdm {
        ops.push(add(even(&arc(1.5, 1.05, 0.9, 1.5, 9), 0.8), 0.3)); // fill the gaps between the roots of the splinters
    }
    // head: sharp cheeks, thin arched brows, piled hair
    let (hb, hd) = pose::head_ops(cfg, &jt, true, false, 0.86, false);
    let p = |x: f64, y: f64, z: f64| jt.on_head(v(x, y, z));
    let (r, hs) = (jt.rh, jt.hs);
    ops.extend(hb);
    det.extend(hd);
    for sx in [-1.0, 1.0] {
        let brow = [p(sx * 0.25, -2.25, 0.32), p(sx * 0.75, -2.15, 0.72), p(sx * 1.4, -1.75, 0.85)];
        det.push(add(even(&brow, cfg.r_feature(0.3)), 0.06));
        det.push(add(Sphere(p(sx, -1.65, -0.6), 0.42 * hs), 0.3));
        let curl = [p(sx * 1.9, -0.5, 0.6), p(sx * 2.15, -0.7, -0.8), p(sx * 1.95, -0.9, -2.0), p(sx * 2.3, -1.2, -2.6)];
        det.push(add(taper(&spline(&curl, 5), 0.45, 0.32), 0.1));
    }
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
    let (fb, fd) = pose::fist_ops(cfg, hr, ax, v(-1.0, 0.3, 0.0), 0.86);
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
    det.extend(pose::open_hand_ops(cfg, hl, v(0.35, -1.0, 0.1), UP, 0.95, 1.0));
    let tr = hl + v(0.15, -0.5, 1.35);
    det.push(add(candy::sugar(Sphere(tr, 1.3), 3, 0.07), 0.1));
    det.push(add(candy::coat(Sphere(tr, 1.32), 0.2, tr[2] + 0.35, 0.8, 6, 2, (tr[0], tr[1])), 0.03));
    det.push(add(even(&[tr + v(-0.5, 0.0, 1.4), tr + v(0.1, 0.1, 1.75), tr + v(0.5, -0.1, 1.5)], 0.34), 0.05));
    ops.extend(det);
    let body = candy::figure_field(cfg, &ops, h, 0.107);
    let mut ground = vec![candy::frosting(h, r_top, seed, 0.6, 1.0)];
    let u = cfg.pick(1.0, 0.88); // FDM: the puddles end inside the base top, without a thin lip
    for (x, y, a, b) in [(0.0, 0.5, 9.4, 9.0), (-6.4, -5.4, 3.6, 2.6), (6.8, 5.4, 3.0, 3.0), (3.0, -8.4, 2.4, 1.8)] {
        ground.push(add(Ellipsoid(v(x * u, y * u, h + 0.55), v(a * u, b * u, 0.62), M3::ID), 0.5));
    }
    // chocolates and cocoa beans
    for (x, y, a) in [(8.4, -3.8, 15.0), (-8.8, 3.6, 50.0)] {
        ground.push(add(Cuboid(v(x, y, h + 1.25), v(1.35, 1.35, 0.55), 0.15, rot(6.0, 5.0, a)), 0.05));
        ground.push(add(Cuboid(v(x, y, h + 1.85), v(0.85, 0.85, 0.3), 0.15, rot(6.0, 5.0, a)), 0.08));
    }
    for (x, y, a) in [(-3.4, -9.2, 0.4f64), (6.0, -7.4, 2.0), (-6.4, 7.6, 1.1)] {
        ground.push(add(Ellipsoid(v(x, y, h + 1.2), v(1.25, 0.75, 0.65), rot(0.0, 0.0, a.to_degrees())), 0.08));
    }
    figure(candy::assemble(cfg, diam, seed, vec![body], &ground, 0.113)?, &[("crown", jt.crown[2] - h)])
}
