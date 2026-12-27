//! Butcher, Medium, 25 mm base: a half-orc butcher in mid-chop, and a terrier with its paws on her block. She has the
//! joint pinned with her left hand, the cleaver back over her right shoulder. Base: worn cobbles, the chopping block,
//! a post with a hanging ham, a pail of bones, the dog. Described in `detailed/butcher.py`.
//! x > 0 is her left side. `vz(x, y, z)` takes z above the base top.
use crate::bases::{base_dims, bevel_base, Style};
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::figure::{arm_ops, bone, boot_ops, frame, grip_ops, ground, head_ops, open_hand_ops, to_local, torus, Local};
use crate::kits::human::{grad, Pchip};
use crate::kits::place::{two_bone, Union};
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Field, Func, Op, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const H: f64 = 3.2; // base_dims(DIAM).1
const HS: f64 = 1.08;
const BLOCK_R: f64 = 3.5;
const BLOCK_H: f64 = 7.4;
// rows: z, half-width x, half-depth y, center x, center y
const ROWS: [[f64; 5]; 9] = [
    [6.8, 3.6, 3.0, -0.3, 2.7],
    [8.0, 3.7, 3.05, -0.3, 2.65],
    [9.3, 3.1, 2.6, -0.25, 2.5],
    [10.4, 2.85, 2.4, -0.2, 2.25],
    [12.0, 3.2, 2.75, -0.1, 1.7],
    [13.2, 3.4, 2.85, 0.0, 1.35],
    [14.6, 3.25, 2.3, 0.05, 1.15],
    [15.7, 2.1, 1.7, 0.15, 0.85],
    [16.6, 1.2, 1.2, 0.25, 0.5],
];
const Z0: f64 = ROWS[0][0];
const Z1: f64 = ROWS[8][0];

fn vz(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

fn head_c() -> V3 {
    vz(0.5, -0.9, 18.3)
}
fn head_r() -> M3 {
    rot(20.0, 3.0, 12.0)
}
fn block() -> V3 {
    vz(2.6, -6.3, 0.0)
}
fn cleaver_hand() -> V3 {
    vz(-6.3, 1.9, 19.0)
}
fn cd() -> V3 {
    v(0.22, 0.42, 1.0).unit()
}
fn meat_hand() -> V3 {
    vz(4.9, -5.3, BLOCK_H + 2.75)
}
fn shoulder(sx: f64) -> V3 {
    if sx < 0.0 { vz(-3.5, 1.3, 14.7) } else { vz(3.4, 0.5, 14.4) }
}
/// RX, RY, CX, CY over z.
fn rows() -> [Pchip; 4] {
    let z = ROWS.map(|r| r[0]);
    std::array::from_fn(|i| Pchip::new(z.to_vec(), ROWS.map(|r| r[i + 1]).to_vec()))
}

// ------------------------------------------------------------------ body and clothes
/// Shirt over a strong back and a full chest, bloused over the belt: its distance and box.
fn torso() -> (impl Fn(V3) -> f64 + Send + Sync + Clone + 'static, V3, V3) {
    let rows = std::sync::Arc::new(rows());
    let d = move |p: V3| {
        let [rx, ry, cx, cy] = &*rows;
        let z = (p[2] - H).clamp(Z0, Z1);
        let (rx, ry) = (rx.at(z), ry.at(z));
        let (x, y) = (p[0] - cx.at(z), p[1] - cy.at(z));
        let (th, r) = (x.atan2(-y), (x * x + y * y).sqrt());
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let near = ((r - 0.8) / 0.6).clamp(0.0, 1.0);
        let fold = 0.13 * (8.0 * th + 0.8 * z).cos() * ((z - 9.0) / 0.8).clamp(0.0, 1.0) * ((13.4 - z) / 1.6).clamp(0.0, 1.0);
        let back = 0.12 * (5.0 * th + 0.3).cos() * (th.abs() - 1.6).clamp(0.0, 1.0) * ((z - 11.0) / 2.0).clamp(0.0, 1.0);
        let blouse = 0.32 * (-((z - 9.9) / 0.55).powi(2)).exp();
        smax(0.85 * (r - rc - near * (fold + back + blouse)), (Z0 + H - p[2]).max(p[2] - H - Z1), 0.5)
    };
    (d, vz(-5.2, -2.6, 6.6), vz(5.2, 7.2, 17.0))
}

/// Point of the surface at angle th and height z, and the normal there.
fn on_body(f: &Field, rows: &[Pchip; 4], th: f64, z: f64) -> (V3, V3) {
    let n = v(th.sin(), -th.cos(), 0.0);
    let q = f.surface_point(vz(rows[2].at(z), rows[3].at(z), z), n, 6.0).expect("no body there");
    (q, grad(f, q))
}

/// Wool skirt to the calves, kicked back by the stride, its folds deepening toward the hem.
fn skirt(cfg: &Cfg, f: &mut Field) {
    let (lo, hi) = (2.7, 8.9);
    let func = move |p: V3| {
        let z = (p[2] - H).clamp(lo, hi);
        let u = (hi - z) / (hi - lo);
        let (x, y) = (p[0] + 0.3 + 0.3 * u, p[1] - 2.55 - 0.45 * u);
        let (th, r) = (x.atan2(-y), x.hypot(y));
        let (a, b) = (3.15 + 1.75 * u.powf(0.8), 2.65 + 1.85 * u.powf(0.8));
        let rc = 1.0 / ((th.sin() / a).powi(2) + (th.cos() / b).powi(2)).sqrt();
        let rc = rc + 0.42 * u.powf(1.2) * (11.0 * th + 0.9 * (2.0 * th).sin()).cos() * (r / 1.5).clamp(0.0, 1.0);
        let hem = lo + 0.2 * (3.0 * th).sin() - (p[2] - H);
        smax(0.8 * (r - rc), hem.max(p[2] - H - hi), 0.35)
    };
    f.add(Func(func, vz(-6.2, -2.8, lo - 0.3), vz(5.6, 8.6, hi)), 0.35);
    let (a, b) = (cfg.pick(3.5, 3.1), cfg.pick(3.1, 2.7));
    let hollow = move |p: V3| 0.8 * ((((p[0] + 0.6) / a).powi(2) + ((p[1] - 3.0) / b).powi(2)).sqrt() - 1.0).max((p[2] - H - lo - 1.1) / 1.0) * 1.5;
    f.sub(Func(hollow, vz(-4.4, -0.4, lo - 0.5), vz(3.2, 6.4, lo + 1.2)), 0.2);
    if !cfg.fdm {
        // stitched hem
        let n = 64;
        let p: Vec<V3> = linspace(0.0, 2.0 * PI, n + 1).filter_map(|a: f64| f.surface_point(vz(-0.6, 3.0, lo + 0.75), v(a.sin(), -a.cos(), 0.0), 8.0)).collect();
        f.sub(Tube::new(&p, &vec![0.11; p.len()], false), 0.08);
    }
}

fn boots(f: &mut Field) {
    for (sx, ankle, fwd) in [(-1.0, vz(-2.5, 4.9, 1.75), [-0.45, -1.0]), (1.0, vz(1.4, 0.6, 1.75), [0.2, -1.0])] {
        f.add(Cone(ankle + UP * 0.8, vz(sx * 1.5 - 0.4, 2.9, 5.6), 1.35, 1.7), 0.3);
        let (body, det) = boot_ops(ankle, fwd, 1.0, H + 0.15);
        f.apply_ops(&body);
        f.apply_ops(&det);
    }
}

/// One half of the split apron: leather from the waist to the shin, curling at the slit.
fn panel(cfg: &Cfg, f: &mut Field, x0: f64, x1: f64, seed: f64) {
    let t = cfg.pick(0.44, 0.64);
    let (xm, w) = ((x0 + x1) / 2.0, (x1 - x0) / 2.0);

    let func = move |p: V3| {
        let z = p[2] - H;
        let u = ((9.6 - z) / 6.4).clamp(0.0, 1.0);
        let side: f64 = (xm + 0.3f64).signum();
        let x = p[0] - xm - 0.55 * u * side;
        let q = p[0] + 0.3;
        let inner: f64 = (1.0 - (q / (3.5 + 1.9 * u)).powi(2)).clamp(0.02, 1.0);
        let ys = 2.6 - inner.sqrt() * (3.0 + 1.85 * u) - 0.12;
        let g = (3.0 + 1.85 * u) * q / (3.5 + 1.9 * u).powi(2) / inner.sqrt(); // slope, so the leather keeps its thickness round the hips
        let curl = 0.55 * u * ((-side * x - 0.5 * w) / w).clamp(0.0, 1.0).powf(1.5);
        let ys = ys - curl + 0.12 * u * (2.1 * p[0] + seed).sin();
        let bot = 3.1 + 0.2 * (1.3 * p[0] + seed).sin();
        smax(smax(((p[1] - ys).abs() / (1.0 + g * g).sqrt() - t) * 0.85, x.abs() - w * (1.0 + 0.12 * u), 0.2), (bot - z).max(z - 9.8), 0.2)
    };
    f.add(Func(func, vz(x0 - 1.4, -4.4, 2.7), vz(x1 + 1.4, 2.4, 9.9)), 0.1);
}

fn clothes(cfg: &Cfg, f: &mut Field) {
    let rows = rows();
    let (d, lo, hi) = torso();
    f.add(Func(d.clone(), lo, hi), 0.5);
    skirt(cfg, f);
    panel(cfg, f, -3.5, -0.55, 0.4);
    panel(cfg, f, -0.05, 2.9, 2.0);
    // bib: a leather layer over the chest, its top edge rolled, held by two straps crossed on the back
    let t = cfg.pick(0.44, 0.52);
    let bib = move |p: V3| {
        let z = p[2] - H;
        let w = interp(z, &[9.0, 11.5, 13.9], &[2.7, 2.3, 1.75]);
        smax(smax(d(p) - t, (p[0] - 0.0).abs() - w, 0.2), (9.0 - z).max(z - 13.9).max(p[1] - 1.6), 0.2)
    };
    f.add(Func(bib, vz(-3.2, -2.6, 8.9), vz(3.2, 1.8, 14.1)), 0.05);
    let r = cfg.pick(0.34, 0.52);
    let top: Vec<V3> = linspace(-0.62, 0.62, 9).map(|th| on_body(f, &rows, th, 13.85).0).collect();
    f.add(Tube::new(&top, &[r; 9], false), 0.1);
    for sx in [-1.0, 1.0] {
        let p: Vec<V3> = [(0.62, 13.8), (0.72, 14.6), (0.95, 15.3), (2.1, 15.1), (2.6, 14.2), (3.0, 12.8), (3.5, 11.2), (3.9, 9.9)]
            .iter()
            .map(|&(th, z)| on_body(f, &rows, sx * th, z).0)
            .collect();
        f.add(Tube::new(&spline(&p, 4), &vec![r * 1.05; 4 * (p.len() - 1) + 1], false), 0.1);
        let (q, n) = on_body(f, &rows, sx * 0.52, 13.5);
        f.add(Sphere(q + n * 0.05, cfg.pick(0.36, 0.5)), 0.04); // rivets
    }
    // collar and its laces
    f.add(torus(vz(0.3, 0.35, 16.0), v(0.05, -0.38, 1.0).unit(), 1.72, cfg.pick(0.4, 0.52)), 0.15);
    if !cfg.fdm {
        for z in [14.5, 15.0] {
            let (q, _) = on_body(f, &rows, 0.0, z);
            f.add(Cone(q + v(-0.4, 0.0, 0.1), q + v(0.4, 0.0, -0.1), 0.2, 0.2), 0.05);
        }
    }
    // belt with a buckle at the back
    let p: Vec<V3> = linspace(0.0, 2.0 * PI, 49).map(|th| on_body(f, &rows, th, 9.25).0).collect();
    for dz in [-0.35, 0.1, 0.5] {
        let q: Vec<V3> = p.iter().map(|&p| p + UP * dz).collect();
        f.add(Tube::new(&q, &[cfg.pick(0.4, 0.5); 49], false), 0.1);
    }
    let (q, n) = on_body(f, &rows, PI, 9.3);
    let l = Local::new(q + n * 0.15, M3([UP.cross(n), n, UP]), 1.0);
    f.add(l.cuboid(v(0.0, 0.0, 0.0), v(0.95, 0.35, 0.8), 0.15), 0.04);
    f.sub(l.cuboid(v(0.0, 0.4, 0.0), v(0.5, 0.25, 0.38), 0.08), 0.04);
    for (a, ln) in [(-0.5, 2.6), (0.5, 2.1)] {
        // tie ends
        let tie = spline(&[q + n * 0.3, q + n * 0.55 + v(a, 0.0, -ln * 0.5), q + n * 0.6 + v(a * 1.5, 0.0, -ln)], 5);
        f.add(Tube::new(&tie, &vec![cfg.pick(0.34, 0.52); tie.len()], false), 0.1);
    }
}

fn belt_tools(cfg: &Cfg, f: &mut Field) {
    let rows = rows();
    // knife roll on the left hip: a leather cylinder with two ties, three handles out of its mouth
    let (q, n) = on_body(f, &rows, 1.75, 9.1);
    let d = (UP + v(0.0, 0.25, 0.0)).unit();
    let c = q + n * 0.75 - UP * 1.5;
    f.add(Union(vec![Box::new(Cone(c - d * 1.7, c + d * 1.3, 1.0, 1.1))], 0.1), 0.1);
    for t in [-0.95, 0.6] {
        f.add(torus(c + d * t, d, 1.05, cfg.pick(0.26, 0.35)), 0.05);
    }
    let (u, w, _) = frame(d, UP);
    for i in 0..3 {
        let i = i as f64;
        let a: f64 = 2.1 * i + 0.4;
        let o = c + (u * a.cos() + w * a.sin()) * cfg.pick(0.55, 0.62);
        f.add(Cone(o + d * 1.5, o + d * (3.3 + 0.35 * i), cfg.pick(0.36, 0.5), cfg.pick(0.45, 0.52)), 0.05);
    }
    // sharpening steel on the right hip: ring, guard, ribbed handle, tapered rod
    let (q, n) = on_body(f, &rows, -1.8, 8.9);
    let c = q + n * 0.6;
    f.add(torus(c + UP * 0.1, n.cross(UP).unit(), 0.6, cfg.pick(0.28, 0.5)), 0.05);
    let p = |t: f64| c + n * 0.42 + UP * -t + n * 0.1 * t;
    f.add(Cone(p(0.7), p(2.5), 0.5, 0.56), 0.05);
    f.add(Ellipsoid(p(2.65), v(0.85, 0.85, 0.3), M3::ID), 0.05);
    f.add(Cone(p(2.7), p(6.0), cfg.pick(0.48, 0.58), cfg.pick(0.34, 0.56)), 0.05);
    for t in [1.1, 1.6, 2.1] {
        f.sub(torus(p(t), UP, 0.62, 0.13), 0.05);
    }
}

// ------------------------------------------------------------------ arms, cleaver
fn arms(cfg: &Cfg, f: &mut Field) {
    let s = 1.18;
    let (cd, side) = (cd(), v(-0.5, 0.75, 0.0));
    let vv = (side - cd * side.dot(cd)).unit();
    for (sx, l1, l2, pole) in [(-1.0, 3.9, 3.9, v(-1.0, -0.6, -0.6)), (1.0, 4.2, 4.3, v(1.0, 0.5, -0.3))] {
        let tgt = if sx < 0.0 { cleaver_hand() + vv * 0.7 - cd * 0.4 } else { meat_hand() + v(0.2, 0.9, 0.35) };
        let sh = shoulder(sx);
        let (el, wr) = two_bone(sh, tgt, l1, l2, pole);
        let d = (wr - el).unit();
        f.add(Sphere(sh + v(-sx * 0.5, 0.0, 0.0), 1.6), 0.7);
        f.apply_ops(&arm_ops(s, sx, sh, el, wr - d * 0.8, 1.12));
        let e = (el - sh).unit();
        f.add(Cone(sh, sh + e * 2.5, 1.45, 1.35), 0.3); // sleeve, rolled above the elbow
        for (t, r) in [(2.35, 1.3), (2.85, 1.2)] {
            f.add(torus(sh + e * t, (e + v(0.1, 0.1, 0.0)).unit(), r, cfg.pick(0.4, 0.5)), 0.12);
        }
        for a in [0.4f64, 2.2, 4.1] {
            let (u, w, _) = frame(e, UP);
            let o = u * a.cos() + w * a.sin();
            f.sub(Cone(sh + e * 0.3 + o * 1.62, sh + e * 2.0 + o * 1.5, 0.16, 0.1), 0.2);
        }
        if sx > 0.0 {
            f.apply_ops(&open_hand_ops(cfg, wr + d * 0.35, (d * 0.8 + v(-0.5, -0.6, -0.35)).unit(), v(-0.15, 0.0, -1.0), cfg.pick(1.55, 1.4), 0.7, 0.22));
        }
    }
    f.apply_ops(&grip_ops(cfg, cleaver_hand(), cd, vv, cfg.pick(0.48, 0.55), 1.22));
}

fn cleaver(cfg: &Cfg, f: &mut Field) {
    let cd = cd();
    let p = |t: f64| cleaver_hand() + cd * t;
    let lead = v(0.25, -1.0, 0.1);
    let e = (lead - cd * lead.dot(cd)).unit(); // the edge leads the swing
    let l = Local::new(p(0.0), M3([e.cross(cd), e, cd]), 1.0);
    let t = cfg.pick(0.36, 0.56);
    f.add(l.cone(v(0.0, 0.0, -2.1), v(0.0, 0.0, 2.0), 0.5, 0.5), 0.05);
    f.add(l.sphere(v(0.0, 0.0, -2.3), 0.72), 0.1);
    f.add(l.cuboid(v(0.0, 0.0, 1.9), v(0.55, 0.6, 0.3), 0.12), 0.05);
    f.add(l.cone(v(0.0, 0.1, 1.9), v(0.0, 0.3, 3.2), 0.48, 0.48), 0.08);
    f.add(l.cuboid(v(0.0, 1.2, 4.9), v(t, 1.9, 2.25), 0.14), 0.05);
    f.add(l.cuboid(v(0.0, -0.55, 4.9), v(t + 0.16, 0.28, 2.2), 0.14), 0.08); // thick spine
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            // ground edge
            f.sub(l.cuboid_r(v(s * (t + 0.13), 2.85, 4.9), v(0.25, 0.55, 2.6), 0.05, rot(0.0, 0.0, s * 17.0)), 0.03);
        }
        f.sub(l.cone(v(-1.0, 0.75, 6.2), v(1.0, 0.75, 6.2), 0.36, 0.36), 0.04); // hanging hole
    }
}

// ------------------------------------------------------------------ head
fn head(cfg: &Cfg, f: &mut Field) {
    let (hc, hr) = (head_c(), head_r());
    let l = Local::new(hc, hr, HS);
    let pick = |a: f64, b: f64| cfg.pick(a, b);
    f.add(Cone(vz(0.2, 0.7, 15.2), l.p(v(0.0, 0.4, -1.2)), 1.45, 1.35), 0.5);
    let (body, det) = head_ops(cfg, hc, hr, HS, 1.22);
    f.apply_ops(&body);
    f.apply_ops(&det);
    f.add(l.ell(v(0.0, -2.35, -0.76), v(0.6, 0.42, 0.34)), 0.15); // broad nose
    f.add(l.ell(v(0.0, -1.85, -1.95), v(0.95, 0.55, 0.5)), 0.3); // jutting jaw
    let lip: Vec<V3> = linspace(-0.75, 0.75, 7).map(|x| l.p(v(x, -2.42 + 0.35 * x * x, -1.62))).collect();
    f.add(Tube::new(&lip, &[pick(0.24, 0.42); 7], false), 0.08);
    for sx in [-1.0, 1.0] {
        let tusk = [l.p(v(sx * 0.8, -2.0, -1.8)), l.p(v(sx * 0.9, -2.25, -1.4)), l.p(v(sx * 0.92, -2.25, -0.95))];
        f.add(Tube::new(&tusk, &[pick(0.32, 0.46), pick(0.32, 0.48), pick(0.2, 0.46)], false), 0.05); // tusks
        let brow = [l.p(v(sx * 0.3, -2.3, 0.46)), l.p(v(sx * 0.8, -2.15, 0.62)), l.p(v(sx * 1.3, -1.65, 0.55))];
        f.add(Tube::new(&brow, &[pick(0.24, 0.48), pick(0.24, 0.48), pick(0.18, 0.46)], false), 0.08); // brows
        f.add(l.cone(v(sx * 1.6, 0.3, -0.45), v(sx * 2.95, 1.0, 0.5), 0.66, cfg.r_feature(0.28)), 0.2); // pointed ears
        if !cfg.fdm {
            f.sub(l.cone(v(sx * 1.9, -0.3, -0.35), v(sx * 2.55, 0.35, 0.15), 0.28, 0.12), 0.1);
        }
        f.add(l.sphere(v(sx * 2.05, 0.2, -1.05), pick(0.32, 0.5)), 0.04); // ear studs
    }
    // kerchief: a cloth shell above a tilted hem, gathered to the knot at the nape
    let nb = v(0.0, 0.42, 1.0).unit();
    let cloth = move |p: V3| {
        let q = to_local(&l, p) / HS;
        let (x, y, z) = (q[0], q[1], q[2]);
        let k = ((x / 2.05).powi(2) + ((y - 0.35) / 2.48).powi(2) + ((z - 0.22) / 2.36).powi(2)).sqrt();
        let fold = (8.0 * x.atan2(3.6 - y)).sin() * ((y + 1.0) / 2.0).clamp(0.0, 1.0);
        smax(((k - 1.0) * 2.1 - 0.09 * fold) * HS * 0.88, (0.72 - (nb[1] * y + nb[2] * z)) * HS, 0.12)
    };
    f.add(Func(cloth, hc - V3::splat(3.3), hc + V3::splat(3.3)), 0.05);
    let mut hem = Vec::new();
    for a in linspace(0.0, 2.0 * PI, 41) {
        // the rolled hem runs where the cloth meets its cutting plane
        let mut q: f64 = 0.8;
        let (mut y, mut z) = (0.0, 0.0);
        for _ in 0..30 {
            y = 0.35 - 2.48 * q * a.cos();
            z = (0.76 - nb[1] * y) / nb[2];
            q = 0.5 * q + 0.5 * f64::max(0.05, 1.0 - ((z - 0.22) / 2.36f64).powi(2)).sqrt();
        }
        hem.push(l.p(v(2.05 * q * a.sin(), y, z)));
    }
    f.add(Tube::new(&hem, &[pick(0.27, 0.4); 41], false), 0.08);
    f.add(l.ell(v(0.0, 2.8, -0.5), v(0.7, 0.55, 0.55)), 0.12);
    let k = l.p(v(0.0, 2.8, -0.5));
    for e in [v(-1.3, 1.5, -1.0), v(0.9, 1.9, -0.6)] {
        let t = spline(&[k, k + e * 0.5 + UP * 0.4, k + e], 5);
        for o in [-0.3, 0.3] {
            let q: Vec<V3> = t.iter().enumerate().map(|(i, &c)| c + UP * o * (0.5 + i as f64 / t.len() as f64)).collect();
            f.add(Tube::new(&q, &vec![pick(0.34, 0.5); t.len()], false), 0.12);
        }
    }
    // braid down the back
    let p = spline(&[l.p(v(0.0, 2.2, -1.3)), vz(0.4, 3.6, 15.4), vz(0.3, 4.6, 13.8), vz(0.0, 5.0, 12.2), vz(-0.2, 5.2, 11.0)], 4);
    let n = p.len();
    for (i, &c) in p.iter().enumerate() {
        let s = 0.62 - 0.12 * i as f64 / n as f64;
        let alt = if i % 2 == 0 { 1.0 } else { -1.0 };
        f.add(Ellipsoid(c + v(0.24 * alt, 0.0, 0.0), v(0.62 * s / 0.6, 0.6 * s / 0.6, 0.48), rot(0.0, 32.0 * alt, 0.0)), 0.06);
    }
    f.add(Ellipsoid(p[n - 1] - UP * 0.7, v(0.5, 0.5, 0.8), M3::ID), 0.1);
}

// ------------------------------------------------------------------ base
fn block_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops = Vec::new();
    let (c, br, h) = (block(), BLOCK_R, BLOCK_H);
    let cfg = *cfg;

    let log = move |p: V3| {
        let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let (th, r) = (y.atan2(x), x.hypot(y));
        let bark = cfg.pick(0.13, 0.05) * (21.0 * th + 1.4 * (1.3 * z).sin()).sin() * ((h - 1.0 - z) / 0.3).clamp(0.0, 1.0) + 0.1 * (3.0 * th).sin();
        let waist = 0.3 * (PI * (z / h).clamp(0.0, 1.0)).sin() - 0.4 * (1.0 - z / 1.3).clamp(0.0, 1.0).powi(2);
        let dish = 0.18 * (-(r / 1.8).powi(2)).exp();
        let rings = 0.06 * (2.0 * PI * r / 0.8).cos() * cfg.pick(1.0, 0.0);
        smax((r - br - bark + waist) * 0.8, (z - h + dish - rings).max(-0.5 - z), 0.18)
    };
    ops.push(add(Func(log, c + v(-4.4, -4.4, -0.5), c + v(4.4, 4.4, h + 0.2)), 0.0));
    for z in [1.7, h - 1.3] {
        // iron hoops
        ops.push(add(torus(c + UP * z, UP, br - 0.3 * (PI * z / h).sin() + 0.02, cfg.pick(0.36, 0.45)), 0.05));
    }
    let t = c + UP * h;
    for (a, b) in [([-2.6, -0.6], [-1.0, -1.9]), ([-2.9, 0.5], [-1.7, -0.7]), ([-0.8, -2.9], [0.9, -2.6]), ([-2.2, 1.4], [-1.2, 1.9])] {
        let r = cfg.pick(0.17, 0.14);
        ops.push(sub(Cone(t + v(a[0], a[1], 0.0), t + v(b[0], b[1], 0.0), r, r), 0.03));
    }
    // the joint: a leg of pork across the block, its bone toward her cleaver side, two slices already off
    let (m0, m1) = (t + v(2.1, 0.5, 1.2), t + v(-0.5, -0.5, 1.0));
    let joint = Union(vec![Box::new(Ellipsoid(m0, v(1.9, 1.55, 1.35), rot(0.0, 6.0, 20.0))), Box::new(Cone(m0 + v(-0.8, -0.3, 0.0), m1, 1.25, 0.8))], 0.5);
    ops.push(add(joint, 0.06));
    let d = (m1 - m0).unit();
    bone(&cfg, &mut ops, m1, m1 + d * 1.7, cfg.pick(0.45, 0.58));
    for (i, q) in [0.6, 1.25, 1.9].into_iter().enumerate() {
        // scored rind
        ops.push(sub(torus(m0 + d * q - UP * 0.1, d, 1.42 - 0.2 * i as f64, 0.12), 0.08));
    }
    for (x, y, a) in [(-1.6, -1.7, 20.0), (-0.5, -2.3, -15.0)] {
        // chops, fat rim round the lean
        let q = t + v(x, y, 0.35);
        let r0 = rot(8.0, -6.0, a);
        ops.push(add(Ellipsoid(q, v(1.0, 0.8, 0.48), r0), 0.05));
        ops.push(sub(Ellipsoid(q + UP * 0.5, v(0.62, 0.45, 0.16), r0), 0.05));
    }
    ops
}

/// Post with a braced arm, an iron hook and a ham in its net.
fn post_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops = Vec::new();
    let c = vz(8.2, 4.9, 0.0);
    let top = 15.2;
    ops.push(add(Local::new(c + UP * top / 2.0, rot(0.0, 0.0, 25.0), 1.0).cuboid(v(0.0, 0.0, 0.0), v(0.75, 0.75, top / 2.0 + 0.4), 0.15), 0.05));
    ops.push(add(Local::new(c + UP * (top + 0.1), rot(0.0, 0.0, 25.0), 1.0).cuboid(v(0.0, 0.0, 0.0), v(1.0, 1.0, 0.35), 0.15), 0.08));
    let o = v(-0.05, -1.0, 0.0).unit();
    let a = c + UP * (top - 1.2);
    ops.push(add(Cone(a - o * 1.0, a + o * 4.2, 0.62, 0.62), 0.05));
    ops.push(add(Cone(c + UP * (top - 4.0), a + o * 2.6, 0.5, 0.5), 0.05));
    for i in 0..5 {
        // stones wedging its foot
        let w: f64 = 2.0 * PI * i as f64 / 5.0 + 0.3;
        ops.push(add(Ellipsoid(c + v(1.35 * w.cos(), 1.35 * w.sin(), 0.3), v(0.85, 0.7, 0.7), rot(0.0, 0.0, w.to_degrees())), 0.08));
    }
    let p = a + o * 3.6;
    let r = cfg.pick(0.36, 0.52);
    ops.push(add(torus(p, o, 0.8, r), 0.05));
    ops.push(add(Tube::new(&[p - UP * 0.7, p - UP * 2.0], &[r, r], false), 0.05));
    let h = p - UP * 4.6;
    let ham = Union(vec![Box::new(Ellipsoid(h - UP * 0.9, v(1.65, 1.5, 1.9), M3::ID)), Box::new(Cone(h, h + UP * 2.2, 1.2, 0.62))], 0.4);
    ops.push(add(ham, 0.08));
    ops.push(add(Sphere(h + UP * 2.7, 0.72), 0.12));
    let n = cfg.pick(8.0, 5.0);
    for s in [-1.0, 1.0] {
        // netting: two sets of cords spiraling down
        for i in 0..n as usize {
            let cord: Vec<V3> = linspace(0.0, 1.0, 13)
                .map(|q| {
                    let w: f64 = 2.0 * PI * i as f64 / n + s * 1.7 * q;
                    let z = 2.1 - 4.6 * q;
                    let rr = interp(z, &[-2.6, -2.0, -0.9, 0.4, 1.4, 2.2], &[0.7, 1.3, 1.62, 1.35, 0.95, 0.62]);
                    h + v(rr * w.cos(), rr * 0.93 * w.sin(), z)
                })
                .collect();
            ops.push(add(Tube::new(&cord, &[cfg.pick(0.17, 0.28); 13], false), 0.06));
        }
    }
    ops
}

/// Pail of bones behind her on the right.
fn pail_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops = Vec::new();
    let c = vz(-7.6, 4.4, 0.0);
    let (staves, wall) = (cfg.pick(0.07, 0.0), cfg.pick(0.6, 1.0));

    let pail = move |p: V3| {
        let z = p[2] - c[2];
        let r = (p[0] - c[0]).hypot(p[1] - c[1]);
        let w = 1.75 + 0.16 * z;
        let stave = staves * (7.0 * (p[1] - c[1]).atan2(p[0] - c[0])).sin().abs();
        let d = smax((r - w - stave) * 0.95, (z - 3.6).max(-0.4 - z), 0.1);
        smax(d, -(r - (w - wall)).max(2.9 - z), 0.08)
    };
    ops.push(add(Func(pail, c + v(-2.6, -2.6, -0.4), c + v(2.6, 2.6, 3.7)), 0.0));
    for z in [0.7, 2.7] {
        ops.push(add(torus(c + UP * z, UP, 1.75 + 0.16 * z, cfg.pick(0.3, 0.42)), 0.05));
    }
    let b = cfg.pick(0.4, 0.55);
    bone(cfg, &mut ops, c + v(-0.6, 0.5, 2.6), c + v(-1.5, 1.0, 5.3), b);
    bone(cfg, &mut ops, c + v(0.5, 0.3, 2.6), c + v(0.9, 1.0, 5.8), b);
    bone(cfg, &mut ops, c + v(0.2, -0.6, 2.6), c + v(0.9, -1.5, 4.7), b);
    ops
}

/// Wire-haired terrier up on its hind legs, forepaws on the block, tongue out, one ear up and one down.
fn dog_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops = Vec::new();
    let pick = |a: f64, b: f64| cfg.pick(a, b);
    let b = block();
    let d = (v(b[0], b[1], 0.0) - v(-5.4, -7.2, 0.0)).unit();
    let l = Local::new(vz(-4.6, -7.1, 0.15), M3([d, UP.cross(d), UP]), 1.0); // local +x toward the block
    let lt = pick(0.48, 0.56);
    let tube = |f: &Local, pts: &[V3], rs: &[f64]| {
        let p: Vec<V3> = pts.iter().map(|&q| f.p(q)).collect();
        Tube::new(&p, rs, false)
    };
    ops.push(add(l.ell(v(-1.2, 0.0, 2.3), v(1.15, 1.05, 1.25)), 0.0));
    ops.push(add(l.cone(v(-1.0, 0.0, 2.6), v(0.6, 0.0, 4.9), 1.05, 1.1), 0.4));
    ops.push(add(l.cone(v(0.6, 0.0, 5.2), v(0.75, 0.0, 6.5), 0.85, 0.7), 0.4));
    for s in [-1.0, 1.0] {
        ops.push(add(l.ell_r(v(-1.0, s * 0.75, 1.8), v(0.95, 0.55, 1.15), rot(0.0, 25.0, 0.0)), 0.25));
        ops.push(add(tube(&l, &[v(-0.6, s * 0.85, 1.2), v(-1.55, s * 0.9, 0.85), v(-1.1, s * 0.9, 0.3)], &[0.6, lt, lt]), 0.15));
        ops.push(add(l.ell(v(-0.8, s * 0.9, 0.32), v(0.75, 0.45, 0.38)), 0.12));
        ops.push(add(tube(&l, &[v(0.8, s * 0.7, 4.7), v(1.9, s * 0.75, 4.2), v(3.0, s * 0.75, 5.0 - 0.3 * s)], &[0.62, lt, lt]), 0.2));
        ops.push(add(l.ell(v(3.2, s * 0.75, 5.2 - 0.3 * s), v(0.5, 0.46, 0.5)), 0.12));
    }
    ops.push(add(tube(&l, &[v(-2.0, 0.0, 2.2), v(-2.8, 0.1, 2.7), v(-3.1, 0.3, 3.7)], &[0.55, 0.5, lt]), 0.15));
    let m = Local::new(l.p(v(1.0, 0.0, 7.2)), l.r * rot(0.0, -20.0, -16.0), 1.15);
    ops.push(add(m.ell(v(0.0, 0.0, 0.0), v(1.05, 0.95, 0.92)), 0.2));
    ops.push(add(m.cone(v(0.5, 0.0, -0.1), v(1.75, 0.0, -0.1), 0.66, 0.5), 0.2));
    ops.push(add(m.cone(v(0.3, 0.0, -0.5), v(1.3, 0.0, -0.85), 0.45, 0.34), 0.12));
    ops.push(add(m.sphere(v(2.12, 0.0, 0.18), 0.32), 0.06));
    ops.push(add(tube(&m, &[v(0.8, 0.0, -0.55), v(1.5, 0.15, -0.75), v(1.7, 0.3, -1.35)], &[0.38, 0.4, 0.42]), 0.06));
    for s in [-1.0, 1.0] {
        ops.push(sub(m.sphere(v(0.84, s * 0.46, 0.36), 0.26), 0.08));
        ops.push(add(m.sphere(v(0.74, s * 0.45, 0.34), 0.25), 0.02));
        ops.push(add(m.cone(v(0.65, s * 0.35, 0.74), v(1.05, s * 0.6, 0.6), pick(0.26, 0.4), pick(0.26, 0.4)), 0.08));
        for j in 0..3 {
            // beard
            let j = j as f64;
            ops.push(add(m.cone(v(1.4 - 0.35 * j, s * 0.45, -0.3), v(1.5 - 0.4 * j, s * 0.65, -0.95), pick(0.28, 0.5), pick(0.18, 0.48)), 0.08));
        }
    }
    ops.push(add(tube(&m, &[v(-0.3, 0.6, 0.6), v(-0.4, 0.85, 1.3), v(0.0, 1.0, 1.75), v(0.45, 1.05, 1.35)], &[0.45, 0.45, 0.42, pick(0.3, 0.45)]), 0.1)); // folded ear
    ops.push(add(tube(&m, &[v(-0.3, -0.6, 0.6), v(-0.55, -1.2, 0.5), v(-0.6, -1.35, -0.4)], &[0.45, 0.48, pick(0.34, 0.45)]), 0.1));
    let mut rng = Rng::new(3);
    for _ in 0..pick(44.0, 18.0) as usize {
        // wire coat
        let t = rng.uniform(0.0, 1.0);
        let a: f64 = rng.uniform(-2.2, 2.2);
        let sp = v(-1.2 + 1.9 * t, 0.0, 2.3 + 3.4 * t);
        let o = v(-0.8, 0.0, 0.55) * a.cos() + v(0.0, 1.0, 0.0) * a.sin();
        let q = sp + o * 0.98;
        let noise = V3(std::array::from_fn(|_| rng.normal(0.0, 1.0)));
        let dd = v(-0.3, 0.0, -0.9) + noise * 0.25;
        ops.push(add(Tube::new(&[l.p(q), l.p(q + o * 0.2 + dd * 0.35), l.p(q + o * 0.22 + dd * 0.85)], &[pick(0.32, 0.48), pick(0.3, 0.48), pick(0.17, 0.42)], false), 0.07));
    }
    ops.push(add(torus(l.p(v(0.72, 0.0, 5.95)), l.r * v(0.2, 0.0, 1.0).unit(), 0.86, pick(0.28, 0.36)), 0.06));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const SEED: u64 = 1686;
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(vz(-r, -r, -0.7), vz(r, r, 28.0), cfg.vox(cfg.pick(0.11, 0.115)));
    boots(&mut f);
    clothes(cfg, &mut f);
    belt_tools(cfg, &mut f);
    arms(cfg, &mut f);
    head(cfg, &mut f);
    cleaver(cfg, &mut f);
    f.map(|p, d| d.max((H - 0.6) - p[2]));
    f.fill_voids();
    let fuller = cfg.pick(0.0, 0.04); // FDM: everything a hair fuller, for the wall-thickness limit
    f.map(|_, d| d - fuller);
    let m = f.to_solid()?;
    let mut ops = vec![add(ground(r, Style::Cobblestone, SEED, 1.1, H), 0.0)];
    ops.extend(block_ops(cfg));
    ops.extend(post_ops(cfg));
    ops.extend(pail_ops(cfg));
    ops.extend(dog_ops(cfg));
    let mut g = Field::from_ops(&ops, cfg.vox(cfg.pick(0.11, 0.115)), 0.63);
    g.map(|p, d| {
        let rim = (p[0] * p[0] + p[1] * p[1]).sqrt() - if p[2] < H + 1.0 { r_top - 0.1 } else { r - 0.1 };
        d.max((H - 0.6) - p[2]).max(rim)
    });
    g.fill_voids();
    let fuller = cfg.pick(0.0, 0.03);
    g.map(|_, d| d - fuller);
    let mut out = bevel_base(DIAM, cfg).union(&g.to_solid()?).union(&m);
    let parts = out.decompose();
    if parts.len() > 1 {
        out = parts.into_iter().max_by(|a, b| a.volume().total_cmp(&b.volume())).expect("parts");
    }
    let mut built = Built::from(out);
    built.info.push(("height", (head_c() + head_r() * v(0.0, 0.35, 2.58) * HS)[2] - H)); // top of the kerchief
    Ok(built)
}
