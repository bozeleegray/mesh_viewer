//! Lacedon Ghoul, Medium, 25 mm base: a drowned ghoul of the sea squatting on the keel of a capsized rowing boat, one
//! webbed claw hooked over the keel between its feet, the other reaching down for whoever is still in the water.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, UP, V3, linspace, modulo, rot, v};
use crate::kits::common::{arange, grain};
use crate::kits::monster::kobold::catmull;
use crate::kits::parts::{Panel, membrane, polyline};
use crate::kits::{claws, ghoul};
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube, add, cuts, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const W: f64 = 0.55;
const KEEL: f64 = 4.3;
const HL: f64 = 9.6;
const HW: f64 = 4.9;
/// Half beam at the fraction s of the half length: full amidships, drawn in to the stem and stern posts.
fn half_beam(s: f64) -> f64 {
    (HW * (1.0 - s.clamp(0.0, 1.0).powf(2.7))).max(0.45)
}

/// Height of the upturned hull's skin above the base top (no strakes).
fn hull_z(x: f64, y: f64) -> f64 {
    let s = (y.abs() / HL).clamp(0.0, 1.0);
    let w = half_beam(s);
    let top = KEEL * (1.0 - 0.34 * s.powi(3));
    let q = (x.abs() / w).clamp(0.0, 3.0);
    top - (top + 0.8) * q.powf(2.6)
}

/// Upturned clinker hull: a solid with lapped strakes, each overlapping the one toward the gunwale.
fn hull() -> impl Prim {
    let n = 5;
    let fn_ = move |p: V3| {
        let V3([xx, yy, zz]) = p;
        let s = (yy.abs() / HL).clamp(0.0, 1.2);
        let w = half_beam(s);
        let q = xx.abs() / w;
        let lap = modulo(q * n as f64, 1.0); // 0 at the keel-side edge of a strake, 1 at its lower edge
        // rises to the lap, then drops in a short ramp
        let step = 0.24 * ((if lap < 0.78 { lap / 0.78 } else { (1.0 - lap) / 0.22 }) - 0.5);
        // fade the laps out below the gunwale and where the hull draws in and they would be finer than a voxel
        let step = step * ((1.25 - q) * 5.0).clamp(0.0, 1.0) * ((w - 1.3) / 1.2).clamp(0.0, 1.0);
        // distance from the gaps to the skin straight up (a) and straight sideways (b): the height of their triangle
        let top = KEEL * (1.0 - 0.34 * s.clamp(0.0, 1.0).powi(3));
        let a = zz - hull_z(xx, yy);
        let b = xx.abs() - w * ((top - zz) / (top + 0.8)).max(0.0).powf(1.0 / 2.6);
        let d = a.signum() * (a * b).abs() / (a * a + b * b + 1e-09).sqrt();
        (d.max(zz - top) - step).max(yy.abs() - HL) * 0.8
    };
    Func(fn_, v(-HW - 1.0, -HL - 0.3, -1.0), v(HW + 1.0, HL + 0.3, KEEL + 1.0))
}

fn sea(seed: u64, rings: [[f64; 4]; 2]) -> impl Prim {
    let (n1, n2) = (Noise2::new(3.0, seed), Noise2::new(1.0, seed + 1));
    let fn_ = move |p: V3| {
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let mut h = W + 0.2 * n1.at(p[0], p[1]) + 0.05 * n2.at(p[0], p[1]);
        for [x, y, r0, a] in rings.iter() {
            let q = ((p[0] - x).powi(2) + (p[1] - y).powi(2)).sqrt();
            h = h + a * (2.0 * PI * (q - r0) / 1.6).cos() * (-(q - r0).max(0.0) / 2.2).exp() * (q / r0).clamp(0.0, 1.0);
        }
        // wash heaped along the sides of the hull
        let s = (p[1].abs() / HL).clamp(0.0, 1.0);
        let e = p[0].abs() - half_beam(s);
        let h = h + 0.45 * (-(e.max(0.0) / 0.7).powi(2)).exp() * (1.0 + 0.5 * n2.at(p[0], p[1]));
        let h = h + 0.13 * (2.0 * PI * e / 1.7).cos() * (-e.max(0.0) / 2.5).exp();
        let fade = ((11.4 - r) / 1.3).clamp(0.0, 1.0);
        (p[2] - ((h + 0.25) * fade * fade * (3.0 - 2.0 * fade) - 0.25)) * 0.7
    };
    Func(fn_, v(-12.0, -12.0, -0.7), v(12.0, 12.0, 2.6))
}

/// Fin: webbing between consecutive rays from roots[i] to tips[i], each ray a tapering spine.
fn fan(cfg: &Cfg, ops: &mut Vec<Op>, roots: &[V3], tips: &[V3], t: f64, hint: V3, scallop: f64, r0: f64, r1: f64) {
    for i in 0..tips.len() - 1 {
        ops.extend(membrane(
            polyline(&[roots[i], tips[i]]),
            polyline(&[roots[i + 1], tips[i + 1]]),
            Panel { t: t, nu: 6, nv: 3, scallop: scallop, sag: 0.0, hint: hint, k: 0.04, ..Panel::default() },
        ));
    }
    for (a, b) in roots.iter().copied().zip(tips.iter().copied()) {
        let (a, b) = (a, b);
        ops.push(add(Cone(a, b + (b - a).unit() * 0.2, cfg.pick(r0, 0.55), cfg.pick(r1 + 0.1, 0.5)), 0.08));
    }
}

/// Webbing to the second knuckle for a hand built with `_hand` (or `_left_hand`) and the same arguments.
fn finger_webs(cfg: &Cfg, ops: &mut Vec<Op>, wrist: V3, [fwd, palm_n]: [V3; 2], s: f64, spread: f64, curl: f64, mirror: bool) {
    let m = if mirror { v(-1.0, 1.0, 1.0) } else { V3::splat(1.0) };
    let (wrist, f, pn) = (wrist.zip(m, |a, b| a * b), fwd.zip(m, |a, b| a * b).unit(), palm_n.zip(m, |a, b| a * b));
    let pn = pn.perp(f);
    let sd = pn.cross(f).unit();
    let pc = wrist + f * 0.75 * s;
    let mut lines = Vec::new();
    for a in [-1.5_f64, -0.5, 0.5, 1.5] {
        let d = claws::rot_axis(f, pn, a * spread);
        let p = pc + f * 0.7 * s + sd * a * 0.32 * s;
        let ln = (0.95 - 0.13 * a.abs() - (if a > 1.0 { 0.08 } else { 0.0 })) * s;
        let q = p + d * ln;
        let d2 = claws::rot_axis(d, -sd, curl).unit();
        lines.push(vec![
            (p - f * 0.2 * s).zip(m, |a, b| a * b),
            q.zip(m, |a, b| a * b),
            (q + d2 * ln * 0.72).zip(m, |a, b| a * b),
        ]);
    }
    for w in lines.windows(2) {
        ops.extend(membrane(
            polyline(&w[0]), polyline(&w[1]),
            Panel { t: cfg.pick(0.5, 0.95), nu: 5, nv: 2, scallop: 0.22, k: 0.05, ..Panel::default() },
        ));
    }
}

fn barnacle(ops: &mut Vec<Op>, cuts_: &mut Vec<Op>, p: V3, n: V3, r: f64) {
    let n = n.unit();
    ops.push(add(Cone(p - n * 0.15, p + n * r * 0.75, r, r * 0.62), 0.06));
    cuts_.push(sub(Sphere(p + n * r * 0.95, r * 0.42), 0.03));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1141;
    let mut rng = Rng::new(seed);
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let tt = hh;
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 21.5), cfg.vox(cfg.pick(0.082, 0.088)));
    let (n1, n2, n3) =
        (Arc::new(Noise3::new(0.32, seed + 1)), Arc::new(Noise3::new(1.4, seed + 2)), Arc::new(Noise3::new(0.16, seed + 3)));
    let skin = grain([(0.025, &n3), (0.03, &n1)]);
    let vv = |x: f64, y: f64, z: f64| v(x, y, tt + z);
    let xa = v(1.0, 0.0, 0.0);
    let deck = |x: f64, y: f64, dz: f64| vv(x, y, hull_z(x, y) + dz);
    // hull
    let hull = hull();
    f.add(Func(|p: V3| hull.at(p - UP * tt), hull.bbox().0 + UP * tt, hull.bbox().1 + UP * tt), 0.0);
    let mut ops = Vec::new();
    let ys = linspace(-HL + 0.5, HL - 0.5, 25).collect::<Vec<_>>();
    for (a, c) in ys.windows(2).map(|w| (w[0], w[1])) {
        // keel
        ops.push(add(Cone(deck(0.0, a, 0.12), deck(0.0, c, 0.12), cfg.pick(0.42, 0.55), cfg.pick(0.42, 0.55)), 0.05));
    }
    for sy in [-1.0, 1.0] {
        // stem and stern post
        ops.push(add(Cone(deck(0.0, sy * (HL - 0.6), 0.1), vv(0.0, sy * (HL + 0.2), 0.0), 0.5, 0.55), 0.12));
    }
    f.apply_ops(&ops);
    // stove-in hole on the left side toward the bow, with broken plank ends round it
    let (hx, hy) = (2.9, -4.6);
    let hp = deck(hx, hy, 0.0);
    let hn = v(1.0, -0.15, 0.95).unit();
    f.sub(
        Displace(Ellipsoid(hp + hn * 0.2, v(1.15, 1.5, 1.35), ghoul::frame(hn, v(0.0, 1.0, 0.0))), grain([(0.3, &n2)]), 0.3),
        0.05,
    );
    let mut ops = Vec::new();
    for (y0, dy, ln) in [(hy - 1.7, 1.0, 0.9), (hy + 1.75, -1.0, 1.1), (hy + 1.6, -1.0, 0.8)] {
        let x0 = hx + rng.uniform(-0.7, 0.6);
        let p = deck(x0, y0, -0.1);
        ops.push(add(
            Cuboid(
                p + v(0.0, dy * ln * 0.45, 0.1),
                v(0.42, ln, cfg.pick(0.24, 0.42)),
                0.08,
                rot(dy * 12.0, 38.0, rng.uniform(-14.0, 14.0)),
            ),
            0.05,
        ));
    }
    f.apply_ops(&ops);
    // trunk: a deep hunch over the knees
    let (p0, p1, p2, p3, p4) =
        (vv(0.0, 3.4, 7.1), vv(0.0, 3.5, 9.1), vv(0.0, 2.3, 11.2), vv(0.0, 0.5, 12.5), vv(0.0, -0.8, 12.9));
    let u = (p3 - p1).unit();
    let b = xa.cross(u).unit();
    let mm = M3([xa, b, u]);
    let u_p = (p1 - p0).unit();
    let b_p = xa.cross(u_p).unit();
    let mp = M3([xa, b_p, u_p]);
    let mut ops = Vec::new();
    let rib_c = (p2 + p3) * 0.5 + b * 0.5;
    ops.push(add(Displace(Ellipsoid(rib_c, v(2.2, 1.6, 2.3), mm), skin.clone(), 0.07), 0.0));
    ops.push(add(Displace(Ellipsoid(p1 + b * 0.2, v(1.4, 1.05, 1.6), mm), skin.clone(), 0.07), 0.6));
    ops.push(add(Displace(Ellipsoid(p0 + b_p * 0.2, v(1.85, 1.35, 1.2), mp), skin.clone(), 0.07), 0.6));
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(p0 + xa * sx * 0.9 - b_p * 0.75 - u_p * 0.4, v(0.95, 0.85, 1.0), mp), 0.4));
        ops.push(add(
            Ellipsoid(p3 - b * 0.8 + xa * sx * 1.25 - u * 0.5, v(0.95, 0.42, 1.15), mm * rot(0.0, sx * 12.0, 0.0)),
            0.35,
        ));
    }
    f.apply_ops(&ops);
    let mut ops = Vec::new();
    let rr = cfg.pick(0.29, 0.45);
    for z in [1.3_f64, 0.7, 0.1, -0.5, -1.05] {
        let s = (1.0 - (z / 2.35).powi(2)).sqrt();
        for sx in [-1.0, 1.0] {
            let mut pts = Vec::new();
            for phi in linspace(-52.0, 62.0, 12) {
                let ph = phi.to_radians();
                pts.push(rib_c + mm * v(sx * 2.24 * s * ph.cos(), 1.63 * s * ph.sin(), z - 0.45 * (phi + 52.0) / 114.0));
            }
            ops.push(add(Tube::new(&pts, &linspace(rr, rr * 0.85, 12).collect::<Vec<_>>(), false), 0.18));
        }
    }
    let (st0, st1) = (rib_c + mm * v(0.0, 1.57, 1.3), rib_c + mm * v(0.0, 1.5, -0.9));
    ops.push(add(Cone(st0, st1, cfg.pick(0.27, 0.4), cfg.pick(0.27, 0.4)), 0.2));
    let mut sh = Pair([V3::default(); 2]);
    for sx in [-1.0, 1.0] {
        sh[sx] = p3 + xa * sx * 2.3 + b * 0.15 + u * 0.05;
        ops.push(add(Cone(st0 + u * 0.1, sh[sx] + b * 0.2 + u * 0.1, cfg.pick(0.28, 0.42), 0.32), 0.18));
        ops.push(add(Ellipsoid(sh[sx] + u * 0.15, v(0.55, 0.55, 0.4), mm), 0.3));
    }
    f.apply_ops(&ops);
    // legs: squatting across the keel
    let mut ops = Vec::new();
    let legs = Pair([
        (v(-4.4, -1.3, 8.6), [-2.6, 1.7], [-2.8, -0.3], [-0.35, -1.0]),
        (v(4.5, -1.7, 9.0), [2.6, 1.0], [2.75, -1.0], [0.3, -1.0]),
    ]);
    let mut calf = Pair([[V3::default(); 4]; 2]);
    for sx in [1.0, -1.0] {
        let (kk, aa, bb, fw) = legs[sx];
        let hip = p0 + xa * sx * 1.25 + b_p * 0.2 - u_p * 0.1;
        let (knee, ball) = (vv(kk[0], kk[1], kk[2]), deck(bb[0], bb[1], 0.45));
        let ankle = deck(aa[0], aa[1], 1.35);
        let out = ghoul::bend_out(hip, knee, ankle);
        let (th, sd) = ((knee - hip).unit(), (ankle - knee).unit());
        let rmin = cfg.pick(0.32, 0.56);
        ops.push(add(
            Displace(
                ghoul::seg(
                    cfg,
                    hip,
                    knee,
                    out,
                    &[
                        [0.0, 0.95, 0.95, -0.05],
                        [0.28, 0.84, 0.88, 0.06],
                        [0.62, 0.62, 0.64, 0.04],
                        [0.9, 0.52, 0.5, 0.0],
                        [1.0, 0.58, 0.5, -0.04],
                    ],
                    Some(rmin),
                ),
                skin.clone(),
                0.06,
            ),
            0.35,
        ));
        ops.push(add(Ellipsoid(knee + out * 0.4, v(0.36, 0.22, 0.42), ghoul::frame((th - sd).unit(), out)), 0.12));
        ops.push(add(
            Displace(
                ghoul::seg(
                    cfg,
                    knee,
                    ankle,
                    out,
                    &[
                        [0.0, 0.56, 0.54, 0.0],
                        [0.15, 0.55, 0.57, -0.08],
                        [0.36, 0.52, 0.66, -0.2],
                        [0.62, 0.42, 0.46, -0.08],
                        [0.88, 0.36, 0.36, 0.0],
                        [1.0, 0.38, 0.36, 0.0],
                    ],
                    Some(rmin),
                ),
                skin.clone(),
                0.05,
            ),
            0.25,
        ));
        let fo = out.perp(sd);
        let ll = (ankle - knee).len();
        ops.push(add(
            Cone(knee + sd * 0.8 + fo * 0.42, knee + sd * ll * 0.8 + fo * 0.28, cfg.pick(0.16, 0.42), cfg.pick(0.13, 0.4)),
            0.1,
        ));
        calf[sx] = [knee, ankle, sd, -fo];
        // the hull falls away outboard: the foot stands on the height under its ball, webs run between the toes
        let g = ball[2] - 0.45;
        let mut o = Vec::new();
        ghoul::foot(cfg, &mut o, ankle, ball, v(fw[0], fw[1], 0.0), g, -sx);
        ghoul::sturdy(&mut o, cfg.pick(0.2, 0.5));
        ops.extend(o);
        let fv = v(fw[0], fw[1], 0.0).unit();
        let side = v(-fv[1], fv[0], 0.0);
        ops.push(add(
            Ellipsoid(ball + fv * 0.75 - v(0.0, 0.0, 0.18), v(1.15, 0.85, cfg.pick(0.3, 0.5)), M3([side, fv, v(0.0, 0.0, 1.0)])),
            0.1,
        ));
        // weed the foot has scraped up
        ops.push(add(
            Displace(
                Ellipsoid(ball + fv * 0.2 - xa * sx * 0.35 - v(0.0, 0.0, 0.75), v(1.1, 1.35, 0.6), rot(0.0, sx * 22.0, 0.0)),
                grain([(0.16, &n2)]),
                0.16,
            ),
            0.35,
        ));
    }
    f.apply_ops(&ops);
    // arms
    let mut ops = Vec::new();
    let w_r = deck(-0.55, -4.0, 1.25);
    let e_r = vv(-3.9, -1.6, 8.6) + v(-0.4, -1.4, 0.0);
    let (e_l, w_l) = (vv(6.1, -0.9, 12.1), vv(5.4, -5.0, 9.9));
    for (sx, e, w) in [(-1.0, e_r, w_r), (1.0, e_l, w_l)] {
        ghoul::arm(cfg, &mut ops, sh[sx], e, w, skin.clone(), xa * sx + u * 0.6, 1.05);
    }
    let h_r = [v(0.25, -1.0, -0.35), v(0.0, 0.3, -1.0)];
    let h_l = [v(-0.12, -0.8, -0.5), v(-0.15, 0.4, -1.0)];
    claws::hand(cfg, &mut ops, w_r, h_r[0], h_r[1], 1.1, 15.0, 24.0, 0.9, 18.0);
    finger_webs(cfg, &mut ops, w_r, h_r, 1.1, 15.0, 24.0, false);
    ghoul::sturdy(&mut ops, cfg.pick(0.2, 0.5));
    ghoul::left_hand(cfg, &mut ops, w_l, h_l[0], h_l[1], 1.25, 19.0, 17.0, 1.1, 18.0);
    finger_webs(cfg, &mut ops, w_l, h_l, 1.25, 19.0, 17.0, true);
    f.apply_ops(&ops);
    // fins: spine, forearms, calves
    let ft = cfg.pick(0.55, 1.0);
    let mut ops = Vec::new();
    let back = catmull(&[p0 - b_p * 1.25, p1 - b * 1.05, p2 - b * 1.15, p3 - b * 0.95, p4 - b * 0.7 + u * 0.1], 5);
    ops.push(add(Tube::new(&back, &vec![cfg.pick(0.34, 0.5); back.len()], false), 0.25));
    let ix = linspace(1.0, back.len() as f64 - 2.0, 8).map(|q| q.round_ties_even() as usize);
    let (mut roots, mut tips) = (Vec::new(), Vec::new());
    for (j, i) in ix.enumerate() {
        let t = j as f64 / 7.0;
        let tn = (back[i + 1] - back[i - 1]).unit();
        let o = (-b).perp(tn);
        let ln = 0.7 + 2.5 * (PI * (0.12 + 0.8 * t)).sin().powf(0.8);
        roots.push(back[i]);
        tips.push(back[i] + o * ln - tn * (0.55 * ln));
    }
    fan(cfg, &mut ops, &roots, &tips, ft, xa, 0.2, 0.3, 0.17);
    for (sx, e, w) in [(-1.0, e_r, w_r), (1.0, e_l, w_l)] {
        let ax = (w - e).unit();
        let o = (ghoul::bend_out(sh[sx], e, w) + xa * sx * 0.5).perp(ax);
        let rt = [0.5, 1.4, 2.3, 3.1].into_iter().map(|q| e + ax * q + o * 0.2).collect::<Vec<_>>();
        fan(
            cfg,
            &mut ops,
            &rt,
            &rt.iter()
                .copied()
                .zip([1.5, 1.9, 1.6, 0.9].into_iter())
                .zip([1.2, 1.0, 0.7, 0.4].into_iter())
                .map(|((p, ln), bk)| p + o * ln - ax * bk)
                .collect::<Vec<_>>(),
            ft,
            ax.cross(o),
            0.18,
            0.3,
            0.17,
        );
    }
    for sx in [-1.0, 1.0] {
        let [kk, _, sd, bk] = calf[sx];
        let o = (bk + xa * sx * 0.9).perp(sd);
        let rt = [1.6, 2.4, 3.2].into_iter().map(|q| kk + sd * q + o * 0.2).collect::<Vec<_>>();
        fan(
            cfg,
            &mut ops,
            &rt,
            &rt.iter().copied().zip([1.4, 1.7, 1.1].into_iter()).map(|(p, ln)| p + o * ln - sd * 0.7).collect::<Vec<_>>(),
            ft,
            sd.cross(o),
            0.18,
            0.3,
            0.17,
        );
    }
    f.apply_ops(&ops);
    // neck and head
    let hc = vv(0.35, -3.6, 14.0);
    let hf = v(0.32, -1.0, -0.06).unit();
    let hu = v(-0.1, 0.0, 1.0).perp(hf);
    let hs = hf.cross(hu).unit();
    let hs = if hs[0] > 0.0 { hs } else { -hs };
    let qq = |x: f64, y: f64, z: f64| hc + hs * x + hf * y + hu * z;
    let mut ops = Vec::new();
    let (n0, n9) = (p4 - b * 0.2 - u * 0.4, hc - hu * 0.9 - hf * 0.6);
    ops.push(add(
        Displace(
            ghoul::seg(cfg, n0, n9, -b, &[[0.0, 1.0, 0.9, 0.0], [0.5, 0.78, 0.78, 0.0], [1.0, 0.75, 0.75, 0.0]], None),
            skin.clone(),
            0.05,
        ),
        0.4,
    ));
    ops.push(add(Cone(hc - hu * 1.9, st0 - b * 0.1, 0.58, 0.55), 0.3));
    f.apply_ops(&ops);
    let (hadd, hcut, mut hdet) = ghoul::head(cfg, hc, hf, hu, skin.clone());
    // the pointed ears are replaced by fins: drop the ops that belong to them (built from the ear root out)
    let er = [-1.0, 1.0].into_iter().map(|sx| qq(sx * 1.25, -0.25, 0.0)).collect::<Vec<_>>();
    let et = [-1.0, 1.0].into_iter().map(|sx| qq(sx * 2.25, -1.75, 0.85)).collect::<Vec<_>>();
    let ear: Vec<_> = er.iter().copied().zip(et.iter().copied()).map(|(a, z)| [a, z]).collect();
    let is_ear = |o: &Op| {
        let (lo, hi) = o.prim.bbox();
        let c = (lo + hi) * 0.5;
        ear.iter().any(|&[a, z]| {
            let t = ((c - a).dot(z - a) / (z - a).dot(z - a)).clamp(0.0, 1.0);
            (c - a - (z - a) * t).len() < 0.02
        })
    };
    f.apply_ops(&hadd.into_iter().filter(|o| !is_ear(o)).collect::<Vec<_>>());
    f.apply_ops(&cuts(hcut.into_iter().skip(2).collect())); // cuts 0 and 1 are the ear hollows
    if cfg.fdm {
        // eyes, nasal bridge, tongue and two spaced fangs: a full row of teeth closes the mouth
        hdet = hdet.into_iter().enumerate().filter(|(i, _)| [0, 1, 2, 13].contains(i)).map(|(_, o)| o).collect();
        for sx in [-1.0, 1.0] {
            hdet.push(add(Cone(qq(sx * 0.7, 0.95, -1.05), qq(sx * 0.64, 1.0, -1.4), 0.4, 0.38), 0.05));
        }
    }
    f.apply_ops(&hdet);
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        // fin ears
        let rt = (0..4).map(|j| qq(sx * 1.12, -0.25 - 0.1 * j as f64, 0.45 - 0.4 * j as f64)).collect::<Vec<_>>();
        let tp = vec![qq(sx * 1.9, -1.3, 2.2), qq(sx * 2.75, -1.5, 1.2), qq(sx * 2.85, -1.6, 0.1), qq(sx * 2.2, -1.5, -0.9)];
        fan(cfg, &mut ops, &rt, &tp, ft, hf, 0.2, 0.28, 0.17);
    }
    // low crest on the skull
    let cr = [[-0.4, 1.8], [-1.3, 1.55], [-2.0, 1.0]].into_iter().map(|[y, z]| qq(0.0, y, z)).collect::<Vec<_>>();
    fan(
        cfg,
        &mut ops,
        &cr,
        &cr.iter()
            .copied()
            .zip([0.5, 0.95, 0.6].into_iter())
            .zip([0.8, 1.0, 1.0].into_iter())
            .map(|((p, a), c)| p + hu * a - hf * c)
            .collect::<Vec<_>>(),
        ft,
        hs,
        0.15,
        0.26,
        0.17,
    );
    f.apply_ops(&ops);
    let nd = (n9 - n0).unit();
    for sx in [-1.0, 1.0] {
        // gill slits
        for q in [0.25, 0.5, 0.75] {
            let c = n0 + (n9 - n0) * q + hs * sx * 0.86;
            f.sub(Cone(c + hu * 0.4 - nd * 0.1, c - hu * 0.45 + nd * 0.1, cfg.pick(0.12, 0.16), cfg.pick(0.12, 0.16)), 0.04);
        }
    }
    let head_top = hc[2] + 1.9 - hh;
    // net round the hips, floats, kelp
    let mut ops = Vec::new();
    let br = cfg.pick(0.27, 0.45);
    for (kk, [dz, gr]) in [[0.55, 0.0], [-0.05, 0.12]].into_iter().enumerate() {
        // two turns of head rope
        let lp = linspace(0.0, 2.0 * PI, 33)
            .map(|a| {
                p0 + u_p * (dz + 0.12 * (2.0 * a + kk as f64).sin())
                    + b_p * (0.2 + (1.5 + gr) * a.sin())
                    + xa * (2.0 + gr) * a.cos()
            })
            .collect::<Vec<_>>();
        ops.push(add(Tube::new(&lp, &vec![br; 33], false), 0.08));
    }
    for a in [0.35_f64, 2.0, 3.5, 5.0] {
        let c = p0 + b_p * (0.2 + 1.75 * a.sin()) + xa * 2.25 * a.cos();
        // corks
        ops.push(add(Ellipsoid(c, v(0.62, 0.62, 0.42), ghoul::frame(v(-a.sin(), 0.0, 0.0) + b_p * a.cos(), u_p)), 0.05));
    }
    f.apply_ops(&ops);
    // the rest of the net lies over the strakes behind it: diamond mesh laid on the hull
    let mut ops = Vec::new();
    let nr = cfg.pick(0.2, 0.42);
    let pitch = cfg.pick(1.25, 2.0);
    let net_pt = |a: f64, c: f64| {
        let (x, y) = (a, 4.0 + c);
        deck(x.clamp(-4.6, 4.6), y, 0.12)
    };
    for g in [-1.0, 1.0] {
        for c0 in arange(-6.0, 12.0, pitch).collect::<Vec<_>>() {
            let mut pts = Vec::new();
            for a in linspace(-4.3, 4.3, 26) {
                let c = c0 + g * a * 0.9;
                let edge = 4.2 + 0.5 * (2.1 * a).sin();
                if (0.4 < c && c < edge) && hull_z(a, 4.0 + c) > 0.3 {
                    pts.push(net_pt(a, c));
                }
            }
            if pts.len() > 2 {
                ops.push(add(Tube::new(&pts, &vec![nr; pts.len()], false), 0.05));
            }
        }
    }
    // its rope sags from the hip down to the mesh, with a cork on it
    let q0 = p0 - b_p * 1.5 - xa * 1.2;
    let rp = catmull(&[q0, vv(-1.9, 5.7, 6.0), vv(-1.8, 6.3, 4.9), deck(-1.2, 6.4, 0.1)], 6);
    ops.push(add(Tube::new(&rp, &vec![cfg.pick(0.32, 0.5); rp.len()], false), 0.08));
    ops.push(add(Ellipsoid(rp[8], v(0.6, 0.6, 0.45), ghoul::frame(rp[9] - rp[7], xa)), 0.05));
    f.apply_ops(&ops);
    let mut kelp = Vec::new();
    let kt = cfg.pick(0.3, 0.5);
    let mut blade = |pts: &[V3], w: f64| {
        let c = catmull(&pts.iter().copied().map(|p| p).collect::<Vec<_>>(), 6);
        for i in 0..c.len() - 1 {
            let t = i as f64 / (c.len() as f64 - 1.0);
            let d = (c[i + 1] - c[i]).unit();
            let wd = (w * (0.65 + 0.5 * (PI * (t * 1.1).min(1.0)).sin()) * (1.0 + 0.18 * (11.0 * t).sin())).max(kt);
            kelp.push(add(Ellipsoid((c[i] + c[i + 1]) * 0.5, v(wd, kt, 0.42), ghoul::frame(d, b)), 0.1));
        }
    };
    // draped over the shoulders and down the chest
    blade(
        &[
            p3 - b * 1.1 + xa * 1.5,
            p3 + xa * 1.75 + u * 0.75,
            st0 + xa * 1.45 + b * 0.35,
            st1 + xa * 1.5 + b * 0.3,
            st1 + xa * 1.4 + b * 0.35 - v(0.0, 0.0, 1.6),
        ],
        0.42,
    );
    blade(&[p3 - b * 1.1 - xa * 1.3, p3 - xa * 1.5 + u * 0.8, st0 - xa * 1.1 + b * 0.35, st1 - xa * 0.7 + b * 0.4], 0.42);
    // and hanging in strings from the reaching forearm
    let fa = (w_l - e_l).unit();
    for [q, ln] in [[1.7, 2.6], [3.0, 3.6]] {
        let p = e_l + fa * q;
        blade(&[p + v(0.0, 0.0, 0.35), p + v(0.1, 0.0, -0.9), p + v(0.25, 0.1, -ln * 0.6 - 0.3), p + v(0.0, 0.2, -ln)], 0.36);
    }
    f.apply_ops(&kelp);
    // sea, drowned sailor, oar
    let (axx, ay) = (7.6, -5.9);
    let rings = [[axx, ay, 1.1, 0.24], [-7.9, -5.6, 0.8, 0.12]];
    let sea = sea(seed, rings);
    f.add(Func(|p: V3| sea.at(p - UP * tt), sea.bbox().0 + UP * tt, sea.bbox().1 + UP * tt), 0.12);
    let mut ops = Vec::new();
    // the sailor's arm, sleeve torn at the forearm, reaching up toward the ghoul's claw
    let w1 = vv(axx + 0.1, ay + 0.1, 3.9);
    ops.push(add(
        ghoul::seg(
            cfg,
            vv(axx + 0.3, ay + 0.3, -0.3),
            w1,
            v(0.0, -1.0, 0.0),
            &[[0.0, 0.85, 0.8, 0.0], [0.45, 0.72, 0.68, 0.0], [1.0, 0.46, 0.4, 0.0]],
            None,
        ),
        0.1,
    ));
    let cf = vv(axx + 0.2, ay + 0.2, 2.1);
    ops.push(add(Ring(cf, UP, 0.72, cfg.pick(0.3, 0.42)), 0.1)); // cuff
    ops.push(add(Cone(vv(axx + 0.3, ay + 0.3, -0.2), cf, 1.1, 0.92), 0.08));
    claws::hand(cfg, &mut ops, w1, v(-0.15, 0.05, 1.0), v(-0.4, 1.0, 0.0), 1.05, 17.0, 15.0, 0.35, 18.0);
    ghoul::sturdy(&mut ops, cfg.pick(0.27, 0.5));
    let (o0, o1) = (vv(-8.0, 5.6, W + 0.25), vv(-7.4, -4.0, W + 0.35)); // oar afloat on the right
    ops.push(add(Cone(o0, o1, cfg.pick(0.42, 0.5), cfg.pick(0.42, 0.5)), 0.08));
    let od = (o1 - o0).unit();
    ops.push(add(Ellipsoid(o1 + od * 1.1, v(0.95, 0.32, 2.0), ghoul::frame(od, v(0.15, 0.0, 1.0))), 0.15));
    ops.push(add(Sphere(o0, cfg.pick(0.55, 0.6)), 0.1));
    f.apply_ops(&ops);
    // barnacles
    let (mut ops, mut cuts_) = (Vec::new(), Vec::new());
    let mut spots = vec![
        (p3 + xa * 1.9 - b * 0.75 + u * 0.2, -b + xa * 0.5 + u * 0.4, 0.42),
        (p3 + xa * 2.55 - b * 0.35 - u * 0.2, xa - b * 0.6, 0.36),
        (p3 + xa * 1.35 - b * 1.1 - u * 0.5, -b, 0.34),
    ];
    for (x, y, r) in [
        (-2.9, -5.6, 0.5),
        (-3.5, -4.7, 0.42),
        (-2.3, -6.5, 0.4),
        (-3.7, 4.0, 0.45),
        (3.9, 3.0, 0.5),
        (3.6, 4.0, 0.4),
        (1.5, -7.4, 0.42),
        (-3.6, -6.0, 0.36),
    ] {
        let g0 = v((hull_z(x - 0.1, y) - hull_z(x + 0.1, y)) / 0.2, (hull_z(x, y - 0.1) - hull_z(x, y + 0.1)) / 0.2, 1.0);
        spots.push((deck(x, y, 0.0), g0, r));
    }
    for (p, n, r) in spots.iter().copied() {
        barnacle(&mut ops, &mut cuts_, p, n, cfg.pick(r, r * 1.15));
    }
    f.apply_ops(&ops);
    if !cfg.fdm {
        f.apply_ops(&cuts_);
    }
    f.map(|_, d| d - cfg.pick(0.035, 0.06)); // grow the skin a little: margin for the thinnest edges
    f.floor(hh - 0.6);
    f.within(r_top - 0.12);
    f.fill_voids();
    let m = bevel_base(diam, cfg).union(&f.to_solid()?);
    let m = largest(m);
    figure(m, &[("head_top", head_top)])
}
