//! Hooded Stranger (#44), Medium, 25 mm base: a cloaked traveller leaning on a staff, weight on the left
//! leg, right ankle crossed in front, the left hand resting on a sword hilt that shows through the opening
//! of the cloak.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::V3;
use crate::geom::basis;
use crate::geom::linspace;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::biped;
use crate::kits::common;
use crate::kits::garb;
use crate::kits::hood;
use crate::kits::human;
use crate::kits::place::Union;
use crate::kits::pose;
use crate::kits::pose::Joints;
use crate::kits::pose::Pose;
use crate::kits::pose::Sides;
use crate::kits::prims::Cloak;
use crate::kits::prims::Diff;
use crate::kits::prims::Inter;
use crate::kits::prims::Plane;
use crate::kits::prims::Skirt;
use crate::kits::townsfolk;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const CROWN: f64 = 30.4;
fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 1.12;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.6, 0.6, 0.0),
        pelvis_rot: v(0.0, -6.0, 10.0),
        chest_rot: v(4.0, 9.0, -16.0),
        head_rot: v(5.0, 0.0, 6.0),
        ankle: Sides(v(0.55, -2.6, za + 0.55), v(1.9, 0.5, za)),
        toe: Sides(v(0.35, -1.0, -0.35), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(0.3, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        hand: Sides(v(-5.2, -3.6, h + 19.2), v(3.0, -3.0, h + 14.0)),
        elbow_pole: Sides(v(-1.0, 0.4, -0.8), v(1.0, 0.6, -0.4)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.6, 0.6, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Drape folds: grooves radiating back from the opening over the crown and sides, and folds hanging
/// from the cowl over the shoulders, all laid on the built surface.
fn hood_folds(cfg: &Cfg, f: &mut Field, j: &Joints) {
    let (hs, r, s, rc) = (j.hs, j.rh, j.s, j.rc);
    let gw = cfg.pick(1.0, 1.35);
    let p = |q: V3| j.head + r * (q * hs);
    for (sx, y0, w) in [(-1.0, -0.9, 1.0), (-1.0, 0.1, 0.8), (1.0, -0.8, 1.0), (1.0, 0.2, 0.8)] {
        let us = linspace(0.0, 1.0, 7).collect::<Vec<_>>(); // down the side of the hood from near the crown toward the nape
        let cs = us.iter().copied().map(|u| p(v(0.0, y0 + 1.9 * u, 1.1 - 2.5 * u))).collect::<Vec<_>>();
        let ds = us.iter().copied().map(|u| r * v(sx, 0.1, 0.55 - 0.7 * u).unit()).collect::<Vec<_>>();
        let rays: Vec<(V3, V3)> = cs.into_iter().zip(ds).collect();
        human::fold_path(f, &rays, 0.07 * gw * w, 0.22 * gw * w, 0.25, true, 0.0, 6.0, 1.6);
    }
    let up_c = rc * v(0.0, 0.0, 1.0);
    let c0 = j.neck + rc * (v(0.0, 0.3, 0.05) * s);
    for a in [-120.0_f64, -88.0, -58.0, -30.0, 34.0, 62.0, 92.0, 124.0, 158.0, -155.0, 180.0] {
        let ar = a.to_radians();
        let d = rc * v(ar.sin(), -ar.cos(), 0.0);
        let zs = linspace(0.75, -1.25, 5).collect::<Vec<_>>();
        let rays: Vec<(V3, V3)> = zs.iter().map(|&z| (c0 + up_c * z * s, (d - up_c * 0.35).unit())).collect();
        human::fold_path(f, &rays, 0.1 * gw, 0.34 * gw, 0.2, true, 0.0, 7.0, 1.6);
    }
}

/// Shoulder cape the cloak hangs from: a rounded shell over the shoulders and upper arms, its lower
/// edge sloping down toward the back, open in a V at the throat.
fn cape_ops(j: &Joints) -> Vec<Op> {
    let (s, rc) = (j.s, j.rc);
    let pc = |q: V3| j.chest + rc * (q * s);
    let e = |q: V3, r: V3| Ellipsoid(pc(q), r * s, rc);
    let up = rc * v(0.0, 0.0, 1.0);
    let fwd = rc * v(0.0, -1.0, 0.0);
    let outer = Union(
        vec![Box::new(e(v(0.0, 0.35, 1.3), v(4.95, 3.45, 2.45))), Box::new(e(v(0.0, 1.05, 0.1), v(4.55, 2.95, 2.5)))],
        0.8 * s,
    );
    let m = Inter(outer, Plane(pc(v(0.0, 0.0, -0.85)), (-(up + fwd * 0.25).unit()).unit()), 0.12 * s);
    let vv = Cone(pc(v(0.0, -3.5, -0.9)), pc(v(0.0, -2.6, 2.2)), 0.55 * s, 1.15 * s);
    vec![add(Diff(m, vv, 0.25 * s), 0.35)]
}

/// Stitched hem band, frayed V notches in the hem, two sewn patches and a darned tear on the back.
fn cloak_details(cfg: &Cfg, f: &mut Field, j: &Joints, cloak: &Cloak, h: f64, rng: &mut Rng) {
    let pel = j.pelvis;
    let k = &cloak.0;
    let yaw = k.yaw.to_radians();
    let c = v(k.c[0], k.c[1], 0.0);
    let up = v(0.0, 0.0, 1.0);
    // long folds falling beside each front edge, widening toward the hem
    let zs = linspace(k.z_top - 4.5, k.z_bot + 1.2, 9).collect::<Vec<_>>();
    for sg in [-1.0, 1.0] {
        for (dl, w) in [(0.32, 1.0), (0.8, 0.8)] {
            let mut ds: Vec<V3> = Vec::new();
            for z in zs.iter().copied() {
                let frac = (k.z_top - z) / (k.z_top - k.z_bot);
                let th = sg * (k.open.0 + (k.open.1 - k.open.0) * frac + dl) + yaw;
                ds.push(v(th.sin(), -th.cos(), 0.0));
            }
            let rays: Vec<(V3, V3)> = zs.iter().zip(ds).map(|(&z, d)| (v(c[0], c[1], z), d)).collect();
            human::fold_path(f, &rays, 0.3 * w, 0.8 * w, 0.15, true, 0.0, 12.0, 3.5);
        }
    }
    let mut hem: Vec<(V3, V3, f64)> = Vec::new();
    for a in common::arange(-180.0, 180.0, 6.0).map(|t| t.to_radians()) {
        let th = a - yaw;
        if th.abs() < k.open.1 + 0.12 {
            continue;
        }
        let d = v(a.sin(), -a.cos(), 0.0);
        let zb = cloak.hem(th);
        if let Some(q) = f.surface_point(v(c[0], c[1], zb + 0.9), d, 12.0) {
            hem.push((q, d, zb));
        }
    }
    for (i, (q, _, zb)) in hem.iter().copied().enumerate() {
        if !cfg.fdm {
            // stitches along the hem band
            f.sub(Sphere(q + up * 0.25, 0.09), 0.02);
        }
        if i % 5 == 2 {
            // frayed V notch cut up from the hem
            let b = v(q[0], q[1], zb);
            f.sub(Cone(b - up * 0.4, b + up * (0.75 + 0.35 * rng.unit()), cfg.pick(0.34, 0.5), 0.05), 0.05);
        }
    }
    // patches and a darned tear on the back of the cloak
    for (az, z, w, hh, rot_) in [(172.0_f64, 12.5, 2.0, 1.7, 0.2), (-128.0, 6.5, 1.6, 1.4, -0.25)] {
        let a = az.to_radians();
        let d = v(a.sin(), -a.cos(), 0.0);
        if let Some(q) = f.surface_point(v(pel[0], pel[1] + 0.35, h + z), d, 11.0) {
            patch(cfg, f, q, human::grad(f, q), w, hh, rot_, 0.22, 0.25);
        }
    }
    let a = 140.0_f64.to_radians();
    let d = v(a.sin(), -a.cos(), 0.0);
    let mut pts: Vec<V3> = Vec::new();
    for z in linspace(7.6, 10.4, 7) {
        if let Some(q) = f.surface_point(v(pel[0], pel[1] + 0.35, h + z), d, 11.0) {
            pts.push(q);
        }
    }
    for (aa, bb) in pts.windows(2).map(|w| (w[0], w[1])) {
        // the tear: a sewn-up seam with cross stitches
        f.sub(Cone(aa, bb, 0.1, 0.1), 0.03);
    }
    if !cfg.fdm {
        for q in pts.iter().copied().skip(1).take(pts.len().saturating_sub(2)) {
            let n = human::grad(f, q);
            let sd = n.cross(up).unit();
            f.add(Cone(q - sd * 0.35 + up * 0.12, q + sd * 0.35 - up * 0.12, 0.09, 0.09), 0.03);
        }
    }
}

/// Stitched patch at surface point p (normal n): a thin rounded plate with a row of stitch holes.
fn patch(cfg: &Cfg, f: &mut Field, p: V3, n: V3, w: f64, hgt: f64, rot_: f64, th: f64, emb: f64) {
    let u = v(0.0, 0.0, 1.0).cross(n).unit();
    let vv = n.cross(u);
    let (u, vv) = (u * rot_.cos() + vv * rot_.sin(), u * -rot_.sin() + vv * rot_.cos());
    let th = cfg.fdm_min(th, 0.4);
    f.add(Cuboid(p + n * (th - emb) / 2.0, v(w / 2.0, hgt / 2.0, (th + emb) / 2.0), 0.12, M3([u, vv, n])), 0.08);
    if cfg.fdm {
        return;
    }
    for a in common::arange(0.0, 360.0, 24.0).map(|t| t.to_radians()) {
        let q = p + u * (w / 2.0 - 0.22) * a.cos() * 1.08 + vv * (hgt / 2.0 - 0.22) * a.sin() * 1.08 + n * th;
        f.sub(Sphere(q, 0.09), 0.02);
    }
}

/// Ring brooch pinning the cloak at the throat: a penannular ring, a pin across it and a boss.
fn brooch(cfg: &Cfg, f: &mut Field, j: &Joints) {
    let (s, rc) = (j.s, j.rc);
    let (fwd, up) = (rc * v(0.0, -1.0, 0.0), rc * v(0.0, 0.0, 1.0));
    let Some(q) = f.surface_point(j.chest + up * 1.1 * s, (fwd + up * 0.1).unit(), 8.0) else { return };
    let n = human::grad(f, q);
    let c = q + n * 0.1;
    f.add(Ring(c, n.unit(), 0.6, cfg.r_feature(0.17)), 0.05);
    let sd = n.cross(up).unit();
    let dp = (sd + up * 0.5).unit();
    f.add(Cone(c - dp * 1.0 + n * 0.12, c + dp * 1.05 + n * 0.12, cfg.r_feature(0.13), cfg.r_feature(0.1)), 0.04); // pin across the ring
    f.add(Sphere(c - dp * 0.05 + n * 0.12, cfg.r_feature(0.2)), 0.04); // the pin's hinge loop
}

/// Surface point on the belt line at angle `ang` (degrees, 0 = front, 90 = the figure's left).
fn belt_point(f: &Field, j: &Joints, ang: f64, dz: f64) -> (Option<V3>, V3) {
    let (s, rp) = (j.s, j.rp);
    let wc = j.pelvis + rp * (v(0.0, 0.0, 1.3) * s) + v(0.0, 0.0, dz);
    let a = ang.to_radians();
    let d = rp * v(a.sin(), -a.cos(), 0.0);
    (f.surface_point(wc, d, 8.0), d)
}

/// Flap pouch (front right of the buckle) and a dagger in a tooled sheath tucked slantwise through the
/// belt (front left).
fn belt_gear(cfg: &Cfg, f: &mut Field, j: &Joints) {
    pouch(cfg, f, j);
    dagger(cfg, f, j);
}

fn pouch(cfg: &Cfg, f: &mut Field, j: &Joints) {
    let up = v(0.0, 0.0, 1.0);
    let (Some(q), d) = belt_point(f, j, -20.0, -0.15) else { return }; // flap pouch hanging from the belt
    let tg = up.cross(d).unit();
    let m = M3([tg, d, up]);
    let c = q + d * 0.5 - up * 0.95;
    f.add(Cuboid(c, v(0.9, 0.5, 0.95), 0.3, m), 0.12);
    f.add(Cuboid(c + d * 0.42 + up * 0.35, v(0.95, 0.25, 0.65), 0.2, m), 0.1); // flap
    f.add(Sphere(c + d * 0.68 - up * 0.2, cfg.r_feature(0.22)), 0.05); // button
    if !cfg.fdm {
        for x in linspace(-0.7, 0.7, 6) {
            f.sub(Sphere(c + d * 0.67 + tg * x + up * 0.82, 0.08), 0.02);
        }
    }
}

/// The dagger: the sheath runs down and to the left under the belt, the hilt rises above it.
fn dagger(cfg: &Cfg, f: &mut Field, j: &Joints) {
    let up = v(0.0, 0.0, 1.0);
    let (Some(q), d) = belt_point(f, j, 13.0, 0.0) else { return };
    let tg = up.cross(d).unit();
    let ax = (-up + tg * 0.55).unit(); // blade direction
    let top = q + d * 0.45 + up * 0.15;
    let tipp = top + ax * 3.6;
    biped::tube(f, &[top, tipp - ax * 0.4], &[0.48, 0.34], 0.05, false); // sheath
    f.add(Cone(tipp - ax * 0.6, tipp, 0.38, 0.24), 0.05); // chape
    f.add(Cone(top - ax * 0.05, top + ax * 0.45, 0.54, 0.54), 0.04); // throat
    let gq = top - ax * 0.2;
    let gx = ax.cross(d).unit();
    f.add(Cone(gq - gx * 0.8, gq + gx * 0.8, cfg.r_feature(0.22), cfg.r_feature(0.22)), 0.04); // guard
    f.add(Cone(gq, gq - ax * 1.4, cfg.r_haft(0.3), cfg.r_haft(0.3)), 0.04); // grip
    f.add(Sphere(gq - ax * 1.6, 0.4), 0.05); // pommel
    if !cfg.fdm {
        for t in [0.35, 0.75, 1.15] {
            f.add(Ring(gq - ax * t, ax.unit(), cfg.r_haft(0.3), 0.07), 0.02); // grip binding
        }
        f.sub(Cone(top + ax * 1.0 + d * 0.46, tipp - ax * 0.9 + d * 0.34, 0.06, 0.06), 0.02); // tooling line
    }
}

/// Leather waterskin hanging on a cord from c, on the `out` side: a plump bag with a side seam, a
/// bound neck and a stopper.
fn waterskin(cfg: &Cfg, f: &mut Field, c: V3, out: V3) {
    let up = v(0.0, 0.0, 1.0);
    let tg = up.cross(out).unit();
    let neck = c + out * 0.35 - up * 0.9;
    let body = neck + out * 0.25 - up * 1.75;
    f.add(Cone(c, neck + up * 0.2, cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5)), 0.05); // cord
    f.add(Ellipsoid(body, v(0.95, 0.7, 1.3), M3([tg, out, up])), 0.2);
    f.add(Cone(neck - up * 0.1, body + up * 0.9, 0.36, 0.58), 0.15); // neck
    f.add(Ring(neck - up * 0.05, up.unit(), 0.38, cfg.r_feature(0.14)), 0.04); // binding round the neck
    f.add(Cone(neck, neck + up * 0.4 + out * 0.2, 0.28, 0.24), 0.04); // stopper
    if !cfg.fdm {
        // side seam
        f.sub(Cone(body + tg * 0.9 + up * 0.85, body + tg * 0.88 - up * 1.05, 0.07, 0.07), 0.03);
    }
}

/// Criss-cross laces up the front of the boot shaft, under the turned-down cuff.
fn boot_laces(cfg: &Cfg, f: &mut Field, j: &Joints, sx: f64) {
    if cfg.fdm {
        return;
    }
    let (k, a) = (j.knee[sx], j.ankle[sx]);
    let ax = (k - a).unit();
    let fw = (j.toe[sx] - ax * j.toe[sx].dot(ax)).unit();
    let sd = ax.cross(fw).unit();
    let tp = a + (k - a) * 0.42;
    let mut rows: Vec<[V3; 2]> = Vec::new();
    for t in linspace(0.05, 0.72, 5) {
        let c = a + (tp - a) * t;
        let row = [-1.0, 1.0].map(|sg| f.surface_point(c, (fw + sd * sg * 0.38).unit(), 3.5));
        if let [Some(a), Some(b)] = row {
            rows.push([a, b]);
        }
    }
    for w in rows.windows(2) {
        let ([a0, a1], [b0, b1]) = (w[0], w[1]);
        for (p, q) in [(a0, b1), (a1, b0)] {
            f.add(Cone(p, q, 0.1, 0.1), 0.03);
        }
    }
    for row in rows.iter() {
        for &p in row {
            f.sub(Sphere(p, 0.11), 0.02); // eyelets
        }
    }
}

/// Natural walking staff: a gentle bow, grain lines, branch scars, a gnarled root head, a leather grip
/// bound round the hand with a hanging tie, and an iron ferrule.
fn staff(cfg: &Cfg, f: &mut Field, b: V3, sd: V3, l: f64, rs: f64, rh: V3, seed: u64) {
    let mut rng = Rng::new(seed);
    let side = sd.cross(v(0.0, 0.0, 1.0)).unit();
    let up2 = side.cross(sd);
    let bow = |t: f64| b + sd * t + side * 0.35 * (PI * t / l).sin() + up2 * 0.12 * (2.0 * PI * t / l).sin();
    let ts = linspace(0.0, l, 14).collect::<Vec<_>>();
    let pts = ts.iter().copied().map(|t| bow(t)).collect::<Vec<_>>();
    let rad = ts.iter().copied().map(|t| rs * (0.9 + 0.2 * t / l)).collect::<Vec<_>>(); // thicker toward the head
    biped::tube(f, &pts, &rad, 0.05, false);
    let axis = |t: f64| (bow((t + 0.2).min(l)) - bow((t - 0.2).max(0.0))).unit();
    if !cfg.fdm {
        // grain: shallow lines running along the shaft, drifting slightly round it
        for j in 0..7 {
            let ph = 2.0 * PI * j as f64 / 7.0 + rng.uniform(-0.2, 0.2);
            let mut gp: Vec<V3> = Vec::new();
            for t in linspace(1.4, l - 2.6, 16) {
                let a = ph + 0.04 * t;
                let d = side * a.cos() + up2 * a.sin();
                let q = f.surface_point(bow(t), d, 2.0);
                if let Some(q) = q {
                    gp.push(q);
                }
            }
            for (aa, bb) in gp.windows(2).map(|w| (w[0], w[1])) {
                if (bb - aa).len() < 3.0 {
                    f.sub(Cone(aa, bb, 0.055, 0.055), 0.02);
                }
            }
        }
    }
    for (t, a) in [(6.0, 0.6_f64), (13.5, 3.2), (23.0, 1.9)] {
        // branch scars: an oval boss with a cut stub
        let d = side * a.cos() + up2 * a.sin();
        let c = bow(t) + d * rs * 0.55;
        let m = basis(d, axis(t));
        f.add(Ellipsoid(c, v(rs * 0.6, rs * 0.85, rs * 0.55), m), 0.15);
        if !cfg.fdm {
            f.sub(Ellipsoid(c + d * rs * 0.55, v(0.16, 0.26, 0.12), m), 0.05);
        }
    }
    let top = bow(l);
    let hd = axis(l);
    f.add(Ellipsoid(top - hd * 0.2, v(rs * 1.3, rs * 1.2, rs * 1.7), basis(hd, side)), 0.25); // gnarled root head
    f.add(
        Ellipsoid(top + hd * 0.6 + side * 0.35, v(rs * 0.95, rs * 0.85, rs * 1.15), basis((hd + side * 0.5).unit(), up2)),
        0.25,
    );
    f.add(
        Ellipsoid(
            top + hd * 0.2 - side * 0.3 - up2 * 0.25,
            v(rs * 0.8, rs * 0.75, rs * 1.0),
            basis((hd - side * 0.6).unit(), up2),
        ),
        0.2,
    );
    f.add(
        Cone(
            top + hd * 0.6 + side * 0.35,
            top + hd * 1.3 + side * 1.05 + up2 * 0.1,
            cfg.r_haft(rs * 0.55),
            cfg.r_haft(rs * 0.45),
        ),
        0.12,
    ); // broken twig
    // leather grip round the hand: a sleeve, a binding at each end, and a tie hanging below
    let th = (rh - b).dot(sd);
    let (g0, g1) = (th - 2.2, th + 2.0);
    let gpts = linspace(g0, g1, 6).map(|t| bow(t)).collect::<Vec<_>>();
    biped::tube(f, &gpts, &vec![rs + 0.14; 6], 0.04, false);
    if !cfg.fdm {
        // the strap's spiral edge
        let u0 = side;
        for i in 0..48 {
            let t = g0 + (g1 - g0) * i as f64 / 47.0;
            let a = 2.0 * PI * 4.0 * i as f64 / 47.0;
            let dd = u0 * a.cos() + up2 * a.sin();
            f.sub(Sphere(bow(t) + dd * (rs + 0.16), 0.07), 0.02);
        }
    }
    for t in [g0, g1] {
        f.add(Ring(bow(t), axis(t).unit(), rs + 0.16, cfg.r_feature(0.2)), 0.04);
    }
    let kn = bow(g0 - 0.15) + side * (rs + 0.25);
    f.add(Sphere(kn, cfg.r_feature(0.32)), 0.05);
    let tie = vec![kn, kn - v(0.0, 0.0, 1.2) + side * 0.3, kn - v(0.0, 0.0, 2.3) + side * 0.25];
    for (aa, bb) in tie[..tie.len() - 1].iter().copied().zip(tie[1..].iter().copied()) {
        f.add(Cone(aa, bb, cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5)), 0.05);
    }
    f.add(Ring(bow(l - 3.6), axis(l - 3.6).unit(), rs + 0.06, cfg.r_feature(0.16)), 0.04); // cord lashed round the staff
    // hung on the staff
    let out = v(-0.7, -0.7, 0.0).unit();
    waterskin(cfg, f, bow(l - 3.6) + out * (rs + 0.1), out);
    // iron ferrule at the foot
    f.add(Cone(b - sd * 0.1, b + sd * 1.1, rs * 1.08, rs * 1.0), 0.03);
    f.add(Ring(bow(1.1), sd.unit(), rs * 1.02, cfg.r_feature(0.14)), 0.03);
}

/// A shallow puddle between the cobbles, a fallen leaf and a few loose stones.
fn base_props(cfg: &Cfg, h: f64, seed: u64) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let pc = v(4.0, -6.6, h - 0.7);
    let blobs: Vec<Box<dyn Prim>> = vec![
        Box::new(Ellipsoid(pc, v(2.6, 1.6, 0.95), M3::ID)),
        Box::new(Ellipsoid(pc + v(1.6, 0.8, 0.0), v(1.5, 1.2, 0.95), M3::ID)),
        Box::new(Ellipsoid(pc + v(-1.5, 0.6, 0.0), v(1.3, 1.0, 0.95), M3::ID)),
    ];
    ops.push(add(Inter(Union(blobs, 0.6), Plane(v(0.0, 0.0, h + 0.13), v(0.0, 0.0, 1.0).unit()), 0.05), 0.15)); // still water
    // fallen leaf: a flat oval blade, lifted at the tip, with a midrib, veins and a stalk
    let lc = v(-2.6, -8.6, h + 0.24);
    let ld = v(1.0, 0.45, 0.0).unit();
    let ls = v(0.0, 0.0, 1.0).cross(ld).unit();
    let lt = cfg.pick(0.3, 0.5);
    let m = M3([ls, ld, v(0.0, 0.0, 1.0)]);
    ops.push(add(Ellipsoid(lc, v(1.25, 2.1, lt), m), 0.1));
    ops.push(add(
        Ellipsoid(lc + ld * 1.35 + v(0.0, 0.0, 0.18), v(0.75, 0.95, lt * 0.9), basis((v(0.0, 0.0, 1.0) - ld * 0.3).unit(), ld)),
        0.25,
    ));
    ops.push(add(
        Cone(lc - ld * 1.95, lc - ld * 2.8 + ls * 0.25 - v(0.0, 0.0, 0.1), cfg.r_feature(0.16), cfg.r_feature(0.16)),
        0.04,
    )); // stalk
    if !cfg.fdm {
        ops.push(sub(Cone(lc - ld * 1.9 + v(0.0, 0.0, lt), lc + ld * 1.9 + v(0.0, 0.0, lt + 0.12), 0.07, 0.07), 0.02)); // midrib groove
        for t in [-1.1, -0.4, 0.3, 1.0] {
            for sg in [-1.0, 1.0] {
                let a0 = lc + ld * t + v(0.0, 0.0, lt * 0.95);
                ops.push(sub(Cone(a0, a0 + ls * sg * 0.95 + ld * 0.55 - v(0.0, 0.0, 0.05), 0.05, 0.05), 0.02));
            }
        }
    }
    let mut rng = Rng::new(seed + 9);
    for (x, y, r) in [(8.6, -5.6, 0.65), (9.7, -3.6, 0.45), (-5.9, -9.2, 0.6), (0.9, -10.3, 0.45), (-9.9, 3.2, 0.55)] {
        let ax = (rng.normal3(0.0, 1.0).zip(v(1.0, 1.0, 0.3), |a, b| a * b) + v(0.0, 0.0, 0.2)).unit();
        ops.push(add(Ellipsoid(v(x, y, h + 0.05), v(r * 1.3, r, r * 0.75), basis(v(0.0, 0.0, 1.0), ax)), 0.12));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 44;
    let dd = DIAM;
    let (_, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.135);
    let (p, g) = pose(hh);
    let j = p.solve();
    let s = j.s;
    let mut rng = Rng::new(seed);
    let (mut ops, mut det) = (vec![], vec![]);
    ops.extend(pose::torso(&j, 0.0, 1.0));
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::arm_ops(&j, sx, 1.25, false));
        ops.extend(bandit::leg_ops(&j, sx, 1.1));
        let (b, d) = bandit::boot_ops(cfg, &j, sx, g, 0.42, true, 0.16);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &j, false, false, 1.1, 0.7, false);
    let pp = |q: V3| j.on_head(q);
    let (hs, rhrh) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rhrh);
    // a square, stubbled jaw; a scar through the lip and another down the right cheek
    let mut face = vec![
        add(e(v(0.0, -1.3, -1.55), v(1.4, 1.0, 0.85)), 0.4),
        sub(Cone(pp(v(0.18, -2.4, -1.05)), pp(v(0.4, -2.25, -1.85)), 0.06 * hs, 0.06 * hs), 0.03),
        sub(Cone(pp(v(-0.55, -2.18, -0.3)), pp(v(-1.2, -1.68, -1.35)), 0.065 * hs, 0.065 * hs), 0.03),
    ];
    for sx in [-1.0, 1.0] {
        face.push(sub(e(v(sx * 1.15, -1.75, -1.0), v(0.38, 0.45, 0.45)), 0.35)); // lean cheek under the cheekbone
    }
    let (hood, hood_det) = hood::hood_ops(cfg, &j);
    let pel = j.pelvis;
    let zt = j.chest[2] + 0.9 * s;
    let cloak = Cloak(Skirt {
        c: v(pel[0] - 0.2, pel[1] + 0.55, 0.0),
        rx: 3.85 * s,
        ry: 3.15 * s,
        z_top: zt,
        z_bot: g + 1.15,
        t: cfg.pick(1.0, 1.45),
        flare: 0.2,
        open: (0.46, 0.86),
        folds: (cfg.pick(0.7, 0.6), 11.0),
        hem_amp: 0.22,
        vent: 0.0,
        yaw: 6.0,
    });
    let cape = cape_ops(&j);
    // right hand on the staff
    let rh = j.hand[-1.0];
    let bb = v(-7.6, -4.6, hh - 0.2);
    let sd = (rh - bb).unit();
    let l: f64 = 31.0;
    let rs = cfg.r_haft(0.56);
    let hand_r = human::grip_ops(cfg, rh, sd, v(-0.85, 0.35, 0.2), rs + 0.14, s * 0.95, 1.0, 245.0, false);
    // left hand on the sword hilt; scabbard angled down and back under the cloak
    let lh = j.hand[1.0];
    let d_s = v(0.3, 0.85, -1.0).unit();
    let hand_l = human::grip_ops(cfg, lh, -d_s, v(0.9, 0.0, 0.45), 0.45, s * 0.95, -1.0, 245.0, false);
    let guard = lh + d_s * 1.35;
    let props = base_props(cfg, hh, seed);
    let (los, his) = townsfolk::bounds(&[&ops, &det, &hood, &cape, &hb, &face, &hand_r, &hand_l, &props], &[&cloak]);
    let (mut lo, mut hi) = ((los) - V3::splat(1.2), (his) + V3::splat(1.2));
    lo[0] = lo[0].min(-r_top);
    lo[1] = lo[1].min(-r_top);
    hi[0] = hi[0].max(r_top);
    hi[1] = hi[1].max(r_top);
    lo[2] = lo[2].max(hh - 1.0);
    hi[2] = hi[2].max(bb[2] + sd[2] * l + 2.5);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.5);
    f.apply_each(&det);
    // tunic belt with a buckle, sleeve and trouser folds
    let rp = j.rp;
    let wc = pel + rp * (v(0.0, 0.0, 1.3) * s);
    let belt = pose::surface_ring(&f, wc, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 40, 0.1, 12.0, None);
    pose::add_strap(&mut f, &belt, wc, 0.75 * s, cfg.fdm_min(0.38 * s, 1.0), true, 0.1, 2.5);
    let fp = rp * v(0.0, -1.0, 0.0);
    if !belt.is_empty() {
        let front = belt
            .iter()
            .copied()
            .min_by(|&a, &b| a.dot(rp * v(0.0, 1.0, 0.0)).total_cmp(&b.dot(rp * v(0.0, 1.0, 0.0))))
            .expect("a point");
        let mb = M3([0, 1, 2].map(|i| basis(fp, rp * v(0.0, 0.0, 1.0)).0[[0, 2, 1][i]]));
        f.add(Cuboid(front + fp * 0.22 * s, v(0.5 * s, cfg.fdm_min(0.2 * s, 0.5), 0.45 * s), 0.1 * s, mb), 0.06);
        f.sub(Cuboid(front + fp * 0.42 * s, v(0.28, 0.2, 0.25) * s, 0.05 * s, mb), 0.04);
    }
    for sx in [-1.0, 1.0] {
        pose::sleeve_folds(&mut f, j.elbow[sx], j.sh[sx], 1.1 * s, 2, s, j.wrist[sx] - j.elbow[sx]);
        boot_laces(cfg, &mut f, &j, sx);
    }
    // tunic hem: a short skirt below the belt, with a stitched edge
    let tunic = Skirt {
        c: v(pel[0], pel[1] + 0.05, 0.0),
        rx: 3.15 * s,
        ry: 2.3 * s,
        z_top: pel[2] + 0.9 * s,
        z_bot: pel[2] - 1.9 * s,
        t: cfg.pick(0.7, 1.1),
        flare: 0.15,
        open: (0.0, 0.0),
        folds: (0.18, 9.0),
        hem_amp: 0.12,
        vent: 0.0,
        yaw: 0.0,
    };
    f.add(tunic, 0.3);
    belt_gear(cfg, &mut f, &j);
    // sword: scabbard (pressing the cloak out behind the hip), guard, wrapped grip, pommel
    let throat = guard + d_s * 0.25;
    let tip = throat + d_s * 10.5;
    biped::tube(&mut f, &[throat, tip - d_s * 0.6], &[0.62, 0.48], 0.05, false);
    f.add(Cone(tip - d_s * 0.9, tip, 0.58, 0.36), 0.06); // chape
    f.add(Cone(throat - d_s * 0.05, throat + d_s * 0.7, 0.72, 0.72), 0.05); // locket
    let gx = d_s.cross(v(0.0, -1.0, 0.25)).unit();
    f.add(Cone(guard - gx * 1.5, guard + gx * 1.5, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.06); // cross-guard
    for sg in [-1.0, 1.0] {
        f.add(Sphere(guard + gx * sg * 1.55 + d_s * 0.12, cfg.r_feature(0.4)), 0.05); // quillon finials
    }
    f.add(Cone(guard - d_s * 0.1, lh - d_s * 1.35, 0.42, 0.4), 0.04); // grip
    pose::grip_wrap(&mut f, lh - d_s * 0.2, d_s, 2.2, 0.42, 5.0, 1.0);
    f.add(Sphere(lh - d_s * 1.65, 0.62), 0.06); // pommel
    f.add(Cone(lh - d_s * 1.4, lh - d_s * 1.9, 0.35, 0.35), 0.04);
    // cloak; it falls over the right arm where the arm pushes out through it
    f.add(&cloak, 0.3);
    f.apply_each(&cape);
    let (sh_r, el_r) = (j.sh[-1.0], j.elbow[-1.0]);
    f.add(Cone(sh_r + v(0.0, 0.0, 0.3), sh_r.lerp(el_r, 0.8) + v(0.0, 0.0, 0.1), 1.7 * s, 1.35 * s), 0.5);
    f.add(Cone(sh_r.lerp(el_r, 0.3) + v(0.0, 0.3, -0.6), sh_r.lerp(el_r, 0.75) + v(0.0, 0.4, -2.2), 0.95 * s, 0.7 * s), 0.6);
    garb::cloth_noise(&mut f, seed, cfg.pick(0.05, 0.03), 1.6, &[(j.head, 3.2 * hs), (lh, 1.6), (rh, 1.6)]);
    cloak_details(cfg, &mut f, &j, &cloak, hh, &mut rng);
    let neck = j.neck[2];
    townsfolk::texture(&mut f, move |pk: V3| pk[2] < neck - 1.5, cfg.pick(0.03, 0.0), 0.28, seed + 3, v(1.0, 1.0, 0.35), 0.35);
    // face, then the hood round it (the face's temple hollows must not cut the hood)
    townsfolk::apply_padded(&mut f, &hb, 0.5);
    townsfolk::apply_padded(&mut f, &face, 0.5);
    townsfolk::apply_padded(&mut f, &hd, 0.5);
    f.apply_each(&hood);
    f.apply_each(&hood_det);
    hood::hood_hem(cfg, &mut f, &j);
    hood_folds(cfg, &mut f, &j);
    brooch(cfg, &mut f, &j);
    if !cfg.fdm {
        // stubble on the jaw, chin and upper lip
        let c = j.head;
        let jaw = |pk: V3| {
            let ql = rhrh.inv(pk - c) / hs;
            (ql[1] < -0.9 && ql[2] < -0.95) && ql[2] > -2.6
        };
        townsfolk::texture(&mut f, jaw, 0.03, 0.1, seed + 6, v(1.0, 1.0, 1.0), 0.2);
    }
    // staff and hands; gloves with flared cuffs
    staff(cfg, &mut f, bb, sd, l, rs, rh, seed);
    f.apply_each(&hand_r);
    f.apply_each(&hand_l);
    for sx in [-1.0, 1.0] {
        let (el, wr) = (j.elbow[sx], j.wrist[sx]);
        let ax = (wr - el).unit();
        f.add(Cone(wr + ax * 0.35, wr - ax * 0.75, 0.6 * s, 0.8 * s), 0.15); // glove cuff, flaring over the sleeve
        if !cfg.fdm {
            f.sub(Ring(wr - ax * 0.55, ax.unit(), 0.8 * s, 0.06), 0.02); // cuff seam
        }
    }
    f.apply_each(&props);
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let base = textured_base(dd, Style::Cobblestone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", j.crown[2] - hh)])
}
