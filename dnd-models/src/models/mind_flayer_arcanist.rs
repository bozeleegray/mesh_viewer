//! Mind Flayer Arcanist, Medium, 25 mm base: an illithid that has taken up wizardry, to the disgust of its kin.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, interp, linspace, rot, v};
use crate::kits::common::grain;
use crate::kits::human::Pchip;
use crate::kits::monster::imp::Cyl;
use crate::kits::spined::{GROW, flame, horn, slab, taper, trim};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Local, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

const STEP: f64 = 2.6;
const CY: f64 = 1.6;
/// Outline of the robe: height, half width, half depth, shift back.
const ROBE: [[f64; 4]; 10] = [
    [-0.6, 6.0, 5.6, 1.1],
    [0.6, 5.5, 5.1, 0.9],
    [4.0, 4.5, 3.9, 0.4],
    [9.0, 3.6, 3.0, 0.1],
    [14.0, 2.75, 2.3, 0.0],
    [17.0, 2.9, 2.3, -0.1],
    [20.5, 3.7, 2.4, 0.0],
    [22.6, 3.4, 2.1, 0.1],
    [24.2, 1.9, 1.6, 0.0],
    [25.2, 1.2, 1.2, -0.2],
];
static CURVES: LazyLock<[Pchip; 3]> =
    LazyLock::new(|| [1, 2, 3].map(|k| Pchip::new(ROBE.iter().map(|r| r[0]).collect(), ROBE.iter().map(|r| r[k]).collect())));

/// Half width, half depth and shift back of the robe at height z over the step.
fn prof(z: f64) -> (f64, f64, f64) {
    let [a, b, s] = CURVES.each_ref().map(|c| c.at(z.clamp(ROBE[0][0], ROBE[9][0])));
    (a, b, s)
}

/// Point on the front of the robe at height z over the step, x to the side.
fn front(z: f64, x: f64, out: f64) -> V3 {
    let (a, b, s) = prof(z);
    v(x, CY + s - b * (1.0 - (x / a).powi(2)).max(0.0).sqrt() - out, STEP + z)
}

/// Thin fist closed round a grip of radius r at p, the palm on the wrist's side.
fn grip(f: &mut Field, p: V3, axis: V3, wrist: V3, r: f64, s: f64) {
    let a = axis.unit();
    let w = wrist - p;
    let w = (w - a * w.dot(a)).unit();
    let q = a.cross(w);
    let fr = 0.5 * s;
    let rr = r + fr * 0.8;
    f.add(Ellipsoid(p + w * (r + 0.55 * s), v(0.95 * s, 0.75 * s, 1.55 * s), M3([q, w, a])), 0.3);
    for (dz, sg, a1) in [(1.05, 1.0, 235.0), (0.0, 1.0, 245.0), (-1.05, 1.0, 235.0), (0.5, -1.0, 130.0)] {
        let th = linspace(15.0, a1, 14).map(f64::to_radians).collect::<Vec<_>>();
        f.add(
            Tube::new(
                &th.iter().copied().map(|t| p + a * dz * s + (w * t.cos() + q * sg * t.sin()) * rr).collect::<Vec<_>>(),
                &taper(fr * 1.05, fr * 0.8, 14, 1.8),
                false,
            ),
            0.05,
        );
        let t = 75.0_f64.to_radians();
        f.add(Sphere(p + a * dz * s + (w * t.cos() + q * sg * t.sin()) * (rr + 0.05), fr * 1.2), 0.08);
    }
}

/// Open hand with three very long, slightly bent, nailed fingers along d; the thumb is on the side of `inner`.
fn hand(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, palm: V3, inner: V3, s: f64) {
    let d = d.unit();
    let n = (palm - d * palm.dot(d)).unit();
    let mut q = d.cross(n);
    if q.dot(inner) < 0.0 {
        q = -q;
    }
    f.add(Ellipsoid(wr + d * 1.2 * s, v(1.2, 0.62, 1.4) * s, M3([q, n, d])), 0.35);
    let r = cfg.pick(0.46, 0.47);
    for (off, ln, bend) in [(0.85, 1.0, 0.25), (0.0, 1.16, 0.12), (-0.85, 0.98, 0.5)] {
        let e = (d + q * off * 0.42).unit();
        let b = wr + (d * 1.9 + q * off) * s;
        let k1 = b + e * 1.7 * ln * s;
        let k2 = k1 + (e + n * bend).unit() * 1.4 * ln * s;
        let k3 = k2 + (e + n * bend * 2.6).unit() * 1.2 * ln * s;
        f.add(Tube::new(&[b, k1, k2, k3], &[r * 1.12, r * 1.05, r, r * cfg.pick(0.68, 1.0)], false), 0.1);
        for k in [k1, k2] {
            f.add(Sphere(k - n * 0.04, r * 1.22), 0.06);
        }
    }
    let b = wr + (d * 0.8 + q * 0.95) * s;
    let k1 = b + (q + n * 0.3 + d * 0.5).unit() * 1.35 * s;
    f.add(Tube::new(&[b, k1, k1 + (q * 0.4 + n * 0.3 + d).unit() * 1.5 * s], &[r * 1.25, r * 1.1, r * cfg.pick(0.85, 1.0)], false), 0.12);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1145;
    let diam = 25.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let fdm = cfg.fdm;
    let mut f =
        Field::new(v(-r_b - 0.4, -r_b - 0.4, hh - 0.7), v(r_b + 0.4, r_b + 0.4, hh + 38.0), cfg.vox(cfg.pick(0.13, 0.135)));
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let vv = |p: V3| p + v(0.0, 0.0, hh);
    let (n3, n1) = (Arc::new(Noise3::new(2.4, seed + 1)), Arc::new(Noise3::new(0.8, seed + 2)));
    let stone = grain([(0.18, &n3), (0.08, &n1)]);
    // robe: folds that open toward the hem; the front panel is smooth
    let robe = |p: V3| {
        let z = p[2] - hh - STEP;
        let (a, b, s) = prof(z);
        let dy = p[1] - CY - s;
        let ang = p[0].atan2(-dy);
        let k = ((p[0] / a).powi(2) + (dy / b).powi(2)).sqrt();
        let low = ((13.5 - z) / 13.5).clamp(0.0, 1.0);
        let side = ((ang.abs() - 0.42) / 0.3).clamp(0.0, 1.0);
        let fold = ((11.0 * ang + 0.12 * z + 0.5 * (3.0 * ang).sin()).sin() * 0.42 + (19.0 * ang + 1.0).sin() * 0.12)
            * low.powf(0.7)
            * side;
        let d = (k - 1.0) * a.min(b) + fold;
        (d * 0.8).max((z - 25.0).max(-0.8 - z))
    };
    f.add(Func(robe, v(-7.5, -7.5, hh + STEP - 0.8), v(7.5, 9.8, hh + STEP + 25.0)), 0.0);
    // cloak: a second, heavier layer over the back and sides
    let cloak = |p: V3| {
        let z = p[2] - hh - STEP;
        let (a, b, s) = prof(z);
        let q = ((22.0 - z) / 22.0).clamp(0.0, 1.0);
        let dy = p[1] - CY - s - 1.5 * q.powf(2.2);
        let ang = p[0].atan2(dy); // 0 = back
        let k = ((p[0] / (a + 0.8)).powi(2) + (dy / (b + 0.8)).powi(2)).sqrt();
        let fold = (9.0 * ang + 0.1 * z + 0.7).sin() * (0.12 + 0.5 * q.powf(0.8)) + (17.0 * ang).sin() * 0.12 * q;
        let d = (k - 1.0) * (a.min(b) + 0.8) + fold;
        (d * 0.8).max((ang.abs() - 1.62) * p[0].hypot(dy).max(0.6)).max(z - 22.6).max(-3.2 - z)
    };
    f.add(Func(cloak, v(-8.5, -3.0, hh - 0.6), v(8.5, 11.5, hh + STEP + 22.6)), 0.12);
    for sx in [-1.0, 1.0] {
        // rolled hem down each front edge
        let mut pts = Vec::new();
        for z in linspace(0.1, 21.6, 30) {
            let (a, b, s) = prof(z);
            let q = (22.0 - z) / 22.0;
            let t = sx * 1.6;
            let fold = (9.0 * t + 0.1 * z + 0.7).sin() * (0.12 + 0.5 * q.powf(0.8)) + (17.0 * t).sin() * 0.12 * q;
            let k = 1.0 - (fold + 0.12) / (a.min(b) + 0.8);
            pts.push(vv(v((a + 0.8) * k * t.sin(), CY + s + 1.5 * q.powf(2.2) + (b + 0.8) * k * t.cos(), STEP + z)));
        }
        f.add(Tube::new(&pts, &vec![0.5; 30], false), 0.12);
    }
    // front panel: a bordered strip with a glyph, from the sash to the hem
    let zs = linspace(13.4, 0.2, 16).collect::<Vec<_>>();
    for sx in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &zs.iter().copied().map(|z| vv(front(z, sx * (1.0 + 0.035 * (13.4 - z)), 0.0))).collect::<Vec<_>>(),
                &vec![0.34; 16],
                false,
            ),
            0.06,
        );
    }
    for z in [0.5, 2.2, 11.6] {
        f.add(
            Tube::new(
                &linspace(-1.0, 1.0, 5)
                    .map(|tt| tt * (1.0 + 0.035 * (13.4 - z)))
                    .map(|x| vv(front(z, x, 0.0)))
                    .collect::<Vec<_>>(),
                &vec![0.32; 5],
                false,
            ),
            0.05,
        );
    }
    let c = vv(front(6.6, 0.0, 0.05));
    f.add(Ring(c, v(0.0, -1.0, 0.18).unit(), 0.72, 0.27), 0.04); // an eye over a pair of scales, in short strokes
    f.add(Sphere(c, 0.34), 0.03);
    f.add(Tube::new(&[vv(front(4.6, 0.0, 0.05)), vv(front(5.6, 0.0, 0.05))], &[0.27, 0.27], false), 0.04);
    f.add(
        Tube::new(&[vv(front(4.0, -0.75, 0.05)), vv(front(4.7, 0.0, 0.05)), vv(front(4.0, 0.75, 0.05))], &vec![0.27; 3], false),
        0.04,
    );
    for [z, w] in [[8.5, 0.62], [9.4, 0.42]] {
        f.add(
            Tube::new(&[vv(front(z, -w, 0.05)), vv(front(z - 0.3, 0.0, 0.05)), vv(front(z, w, 0.05))], &vec![0.27; 3], false),
            0.04,
        );
    }
    f.add(Sphere(vv(front(10.4, 0.0, 0.05)), 0.36), 0.03);
    // chest: crossed lapels with a rolled edge, soft folds, and a medallion on a chain
    for [sx, lift] in [[1.0, 0.0], [-1.0, 0.22]] {
        for [u, w] in [[0.0, 0.5], [0.85, 0.34], [1.6, 0.32]] {
            let pts = linspace(15.0, 22.4 - 0.3 * u, 9)
                .map(|z| front(z, sx * (-1.1 + 0.36 * (z - 14.6)) + sx * u * ((z - 14.0) / 4.0).min(1.0), lift + 0.05))
                .collect::<Vec<_>>();
            f.add(Tube::new(&pts.iter().copied().map(|q| vv(q)).collect::<Vec<_>>(), &vec![w; 9], false), 0.16);
        }
    }
    let chain = [[-1.9, 22.4], [-1.3, 20.6], [-0.6, 19.4], [0.0, 19.0], [0.6, 19.4], [1.3, 20.6], [1.9, 22.4]]
        .into_iter()
        .map(|[x, z]| vv(front(z, x, 0.42)))
        .collect::<Vec<_>>();
    f.add(Tube::new(&spline(&chain, 5), &vec![0.32; 31], false), 0.06);
    let c = vv(front(18.1, 0.0, 0.45));
    f.add(Cyl::new(c, v(0.0, -1.0, 0.1), 1.05, 0.4, 0.12), 0.06);
    f.add(Ellipsoid(c + v(0.0, -0.35, 0.0), v(0.6, 0.4, 0.36), M3::ID), 0.03);
    // sash, scroll and purse
    for (z, r, tilt) in [(14.9, 0.55, 0.12), (14.0, 0.5, -0.08), (13.2, 0.45, 0.1)] {
        let (a, b, s) = prof(z);
        f.add(
            Tube::new(
                &linspace(0.0, 2.0 * PI, 37)
                    .map(|t| vv(v(a * t.sin(), CY + s - b * t.cos(), STEP + z + tilt * 2.0 * t.sin())))
                    .collect::<Vec<_>>(),
                &vec![r; 37],
                false,
            ),
            0.1,
        );
    }
    f.add(Ellipsoid(vv(front(14.1, 0.0, 0.35)), v(0.95, 0.5, 1.15), M3::ID), 0.08); // clasp
    f.sub(Ring(vv(front(14.1, 0.0, 0.9)), v(0.0, -1.0, 0.0).unit(), 0.5, 0.17), 0.04);
    let q = vv(front(12.0, 2.0, 0.5));
    let d = v(0.75, -0.25, -0.62).unit();
    f.add(Cyl::new(q + d * 0.7, d, 0.68, 2.2, 0.15), 0.06);
    for t in [-1.5, 2.9] {
        f.add(Ring(q + d * t, d.unit(), 0.55, 0.3), 0.04);
    }
    f.add(Ellipsoid(q + d * 0.7 + v(0.0, -0.62, 0.1), v(0.62, 0.4, 0.62), M3::ID), 0.04); // wax seal
    let q = vv(front(11.4, -2.1, 0.5));
    f.add(Ellipsoid(q, v(0.95, 0.85, 1.2), M3::ID), 0.08);
    f.add(Ring(q + UP * 1.15, UP, 0.5, 0.26), 0.06);
    // shoulders, sleeves and arms
    let gr = pp(-5.6, -6.3, 14.6);
    let (e_r, w_r) = (pp(-7.2, 0.0, 16.6), pp(-5.9, -4.2, 15.1));
    let (e_l, w_l) = (pp(7.8, -0.8, 18.0), pp(7.6, -4.6, 23.8));
    for (sx, el, wr) in [(-1.0, e_r, w_r), (1.0, e_l, w_l)] {
        let sh = pp(sx * 3.4, CY, STEP + 21.0);
        f.add(Sphere(sh, 1.75), 0.6);
        f.add(
            Tube::new(
                &spline(&[sh, (sh + el) / 2.0 + v(sx * 0.35, 0.1, 0.0), el], 5),
                &linspace(1.6, 1.5, 11).collect::<Vec<_>>(),
                false,
            ),
            0.5,
        );
        let d = (wr - el).unit();
        let cuff = el + (wr - el) * 0.66;
        let drop = (-UP - d * (-UP).dot(d)).unit();
        let ln = (cuff - el).len();
        let ss = M3([drop.cross(d), drop, d]);
        let sleeve = move |p: V3, inner: f64| {
            let V3([x, y, z]) = ss.inv(p - el);
            let q = (z / ln).clamp(0.0, 1.0);
            let y = y - y.clamp(0.0, 2.9 * q.powf(1.3)); // the open end hangs down
            let rr = 1.45 + 0.3 * q - inner;
            let fold = 0.13 * (4.2 * x + 2.0 * y).sin() * q;
            let back = z.min(0.0);
            ((x * x + y * y + back * back).sqrt() - rr + fold).max(z - ln) * 0.9
        };
        let (rad, wall) = (V3::splat(ln + 5.0), cfg.pick(0.78, 0.7));
        f.add(Func(move |p: V3| sleeve(p, 0.0), el - rad, el + rad), 0.3);
        f.sub(Func(move |p: V3| sleeve(p - d * 0.3, wall).max((cuff - d * 1.7 - p).dot(d)), el - rad, el + rad), 0.08);
        f.add(Tube::new(&[cuff - d * 2.4, wr], &[0.95, 0.72], false), 0.15);
        let rim = linspace(0.0, 2.0 * PI, 29)
            .map(|a| {
                let hang = if a.sin() > 0.0 { 2.9 } else { 0.0 };
                cuff - d * 0.25 + ss.0[0] * 1.42 * a.cos() + ss.0[1] * (1.42 * a.sin() + hang)
            })
            .collect::<Vec<_>>();
        f.add(Tube::new(&rim, &vec![cfg.pick(0.44, 0.5); 29], false), 0.12); // rolled cuff
        let o = (el - sh).cross(d).unit();
        for u in [0.55, 0.8] {
            // folds gathered at the elbow
            let m = sh + (el - sh) * u;
            let e1 = (el - sh).unit();
            let e2 = o.cross(e1);
            f.add(
                Tube::new(
                    &linspace(-1.2, 1.2, 9)
                        .map(|a| m + (o * a.cos() + e2 * a.sin()) * 1.42 + e1 * 0.45 * a.sin())
                        .collect::<Vec<_>>(),
                    &taper(0.42, 0.3, 9, 1.8),
                    false,
                ),
                0.25,
            );
        }
        // two lapped shoulder plates
        let o = v(sx * 1.0, 0.0, 0.75).unit();
        for (r, h) in [(2.35, 0.0), (1.85, 0.62)] {
            let mm = M3([v(0.0, 1.0, 0.0).cross(o).unit(), v(0.0, 1.0, 0.0), o]);
            f.add(Ellipsoid(sh + o * (0.75 + h), v(r, r * 1.02, 0.95), mm), 0.05);
        }
        horn(cfg, &mut f, &[sh + o * 1.9, sh + o * 2.9 + UP * 0.3, sh + o * 3.6 + UP * 1.3], 0.65, 0.28, 0.15, 1.8, 6);
    }
    hand(cfg, &mut f, w_l, v(0.12, -0.12, 1.0), v(-0.15, -1.0, 0.0), v(-1.0, 0.0, 0.0), 0.9);
    // rune ring turning round the raised fingers
    let (rc, rn) = (w_l + v(0.12, -0.35, 3.0), v(0.1, -1.0, 0.1).unit());
    f.add(Ring(rc, rn.unit(), 2.75, cfg.pick(0.36, 0.42)), 0.05);
    let u = rn.cross(UP).unit();
    for i in 0..8 {
        let a = PI * (i as f64 + 0.5) / 4.0;
        let o = u * a.cos() + u.cross(rn) * a.sin();
        if i % 2 == 1 {
            f.add(Cone(rc + o * 2.7, rc + o * 3.55, 0.48, 0.38), 0.05);
        } else {
            f.add(Ellipsoid(rc + o * 2.75, v(0.72, 0.6, 0.72), M3::ID), 0.04);
        }
    }
    // staff: a knotted shaft with a brain gripped in four claws
    let ax = v(-0.07, 0.05, 1.0).unit();
    let (foot, top) = (gr - ax * 14.4, gr + ax * 11.0);
    let r0 = cfg.pick(0.56, 0.58);
    let shaft = linspace(0.0, 1.0, 26)
        .map(|t| foot + (top - foot) * t + v(0.12 * (9.0 * t).sin(), 0.12 * (11.0 * t).cos(), 0.0))
        .collect::<Vec<_>>();
    f.add(Tube::new(&shaft, &vec![r0; 26], false), 0.05);
    f.add(Cone(foot, foot + ax * 1.6, 0.85, 0.7), 0.06);
    for t in [3.4, 4.4, 8.6, 9.6, 10.4] {
        f.add(Ring(gr + ax * t, ax.unit(), r0, 0.3), 0.05);
    }
    for t in [-3.6, -7.0] {
        f.add(Ellipsoid(gr + ax * t, v(0.85, 0.85, 0.7), M3::ID), 0.2);
    }
    let bc = top + ax * 1.9;
    f.add(Sphere(bc, 1.55), 0.1);
    let folds = |p: V3| {
        let (x, y, z) = ((p[0] - bc[0]).abs(), p[1] - bc[1], p[2] - bc[2]);
        0.26 * (-((3.6 * y + 1.8 * (2.6 * z + 1.5 * x).sin()).sin() / 0.45).powi(2)).exp()
    };
    f.add(Displace(Ellipsoid(bc, v(1.6, 1.85, 1.6), M3::ID), folds, 0.3), 0.03);
    f.sub(
        Tube::new(
            &linspace(-1.5, 1.5, 14).map(|a| bc + v(0.0, 2.0 * a.sin(), 1.75 * a.cos())).collect::<Vec<_>>(),
            &vec![0.24; 14],
            false,
        ),
        0.08,
    );
    for i in 0..4 {
        let a = PI * (i as f64 + 0.5) / 2.0;
        let o = v(a.cos(), a.sin(), 0.0);
        horn(
            cfg,
            &mut f,
            &[
                top - ax * 0.4,
                top + o * 1.5 + ax * 0.4,
                bc + o * 2.05 + ax * 0.3,
                bc + o * 1.7 + ax * 1.7,
                bc + o * 1.15 + ax * 2.5,
            ],
            0.6,
            0.3,
            0.1,
            2.2,
            6,
        );
    }
    grip(&mut f, gr, ax, w_r, r0, 0.95);
    // collar: a high shell behind the head, rising to three points
    let zc = hh + STEP + 21.6;
    let wall = cfg.pick(0.64, 0.72);
    let collar = move |p: V3| {
        let z = p[2] - zc;
        let dy = p[1] - CY + 0.1;
        let ang = p[0].atan2(dy).abs();
        let r = 2.5 + 0.3 * z + 0.024 * z * z;
        let rho = p[0].hypot(dy * 1.08);
        let z = z + (0.3 + 0.048 * z) * (rho - r); // the rim is cut square to the wall
        let top = 6.0 + 1.5 * (2.0 * PI * ang / 1.3).cos();
        let rib = 0.14 * (-((ang - 0.62) / 0.07).powi(2)).exp();
        ((rho - r).abs() - wall - rib).max((ang - 1.7) * r.max(0.5)).max((z - top) * 0.55).max(-z) * 0.85
    };
    f.add(Func(collar, v(-7.5, -4.0, zc), v(7.5, 9.0, zc + 8.2)), 0.2);
    // neck and head
    let kk = Local { c: pp(0.0, 0.5, STEP + 29.0), r: rot(10.0, 0.0, 4.0), s: 1.42 };
    f.add(Cone(pp(0.0, CY - 0.1, STEP + 23.5), kk.p(v(0.0, 0.35, -1.2)), 1.05, 0.95), 0.4);
    f.add(kk.ell(v(0.0, 0.35, 0.75), v(1.75, 2.15, 1.85), M3::ID), 0.0); // long cranium
    f.add(kk.ell(v(0.0, 1.5, 1.5), v(1.6, 1.75, 1.5), M3::ID), 0.6);
    f.add(kk.ell(v(0.0, -0.5, -0.9), v(1.15, 1.05, 1.0), M3::ID), 0.5); // hub of the tentacles
    let c0 = kk.p(v(0.0, 0.9, 1.1));
    // furrows of the brain, on the crown only
    f.ripple(0.8, |p| {
        if (p - c0).len() >= 4.6 {
            return 0.0;
        }
        let V3([x, ly, lz]) = kk.r.inv(p - kk.c) / kk.s;
        let up = ((lz - 0.75 + 0.45 * ly) / 0.6).clamp(0.0, 1.0) * ((lz + 0.6) / 0.6).clamp(0.0, 1.0);
        let lx = x.abs();
        let gyri = (3.3 * ly - 1.4 * lz + 1.9 * (2.5 * lx + 1.1 * lz).sin() + 0.8 * (4.1 * lz + ly).sin()).sin();
        let furrow = (-(gyri / cfg.pick(0.42, 0.55)).powi(2)).exp() + 1.2 * (-(x / 0.13).powi(2)).exp();
        0.3 * furrow.min(1.2) * up
    });
    for sx in [-1.0, 1.0] {
        let me = rot(0.0, sx * 48.0, 0.0) * rot(0.0, 0.0, sx * 24.0);
        let e = v(sx * 0.95, -1.42, 0.35);
        f.sub(kk.ell(e + v(0.0, -0.25, 0.0), v(0.62, 0.5, 0.95), me), 0.12);
        f.add(kk.ell(e + v(0.0, 0.05, 0.0), v(0.42, 0.42, 0.72), me), 0.03); // blank eye
        // scowling brow
        f.add(
            Tube::new(
                &spline(
                    &[
                        kk.p(v(sx * 0.12, -1.85, 0.35)),
                        kk.p(v(sx * 0.75, -1.9, 1.05)),
                        kk.p(v(sx * 1.65, -1.15, 1.35)),
                        kk.p(v(sx * 1.95, -0.3, 1.0)),
                    ],
                    6,
                ),
                &linspace(0.0, PI, 19).map(|tt| 0.36 + 0.24 * tt.sin()).collect::<Vec<_>>(),
                false,
            ),
            0.15,
        );
        // cheek
        f.add(
            Tube::new(
                &spline(&[kk.p(v(sx * 0.35, -1.7, -0.3)), kk.p(v(sx * 1.1, -1.5, -0.4)), kk.p(v(sx * 1.7, -0.8, 0.0))], 6),
                &vec![0.36; 13],
                false,
            ),
            0.2,
        );
        for (pts, r0) in [
            (
                vec![
                    v(0.38, -0.95, -1.0),
                    v(0.42, -1.75, -2.0),
                    v(0.5, -2.1, -3.4),
                    v(0.8, -2.25, -4.6),
                    v(1.5, -2.6, -5.1),
                    v(2.0, -3.1, -4.6),
                    v(1.75, -3.35, -4.0),
                ],
                0.82,
            ),
            (
                vec![
                    v(0.95, -0.8, -0.9),
                    v(1.6, -1.5, -1.7),
                    v(2.35, -2.2, -2.7),
                    v(3.2, -2.6, -2.5),
                    v(3.6, -2.75, -1.5),
                    v(3.1, -2.95, -0.8),
                    v(2.55, -3.05, -1.2),
                ],
                0.74,
            ),
        ] {
            let qq = spline(&pts.iter().copied().map(|V3([a, b, c])| kk.p(v(sx * a, b, c))).collect::<Vec<_>>(), 8);
            let rq = taper(r0, cfg.pick(0.36, 0.42), qq.len(), 1.1);
            f.add(Tube::new(&qq, &rq, true), 0.22);
            for i in (9..qq.len() - 3).step_by(3) {
                // suckers on the outer face of the curl
                let m = qq[i] + v(0.0, -1.0, -0.15).unit() * rq[i] * 0.85;
                f.add(Sphere(m, (rq[i] * 0.5).max(0.27)), 0.04);
            }
        }
    }
    f.add(kk.ell(v(0.0, -1.35, 0.05), v(0.3, 0.6, 0.85), M3::ID), 0.3); // ridge between the eyes
    // ground: the step, columns, lava, coins and helmet
    f.add(slab((0.3, 2.0), 7.9, hh - 0.6, hh + STEP, (0.0, 0.0), seed + 5, &stone), 0.08);
    f.add(slab((1.6, -4.6), 4.7, hh - 0.6, hh + 1.3, (0.02, 0.0), seed + 6, &stone), 0.08);
    // stolen spellbooks in two stacks, a candle on the taller one
    for [x, y, z, w, d, h, yaw] in [
        [8.7, 4.4, 0.8, 1.9, 2.4, 0.85, 12.0],
        [8.5, 4.6, 2.35, 1.75, 2.2, 0.75, -14.0],
        [8.8, 4.3, 3.75, 1.55, 2.0, 0.7, 24.0],
        [-8.8, 4.0, 0.7, 1.7, 2.2, 0.8, -20.0],
        [-8.6, 4.2, 2.1, 1.55, 2.0, 0.7, 8.0],
    ] {
        let bb = Local { c: pp(x, y, z), r: rot(0.0, 0.0, yaw), s: 1.0 };
        f.add(bb.cuboid(v(0.0, 0.0, 0.0), v(w, d, h), 0.18, M3::ID), 0.0);
        let g = if x < 0.0 { 1.0 } else { -1.0 }; // the spine faces outward, the cut pages inward and to the front
        f.sub(bb.cuboid(v(g * w, 0.0, 0.0), v(0.3, d * 0.96, h - 0.34), 0.05, M3::ID), 0.04);
        f.sub(bb.cuboid(v(g * 0.25, -d, 0.0), v(w * 0.92, 0.3, h - 0.34), 0.05, M3::ID), 0.04);
        f.add(bb.cuboid(v(-g * w * 0.98, 0.0, 0.0), v(0.3, d * 0.97, h), 0.2, M3::ID), 0.1);
        for y in [-0.5, 0.5] {
            f.add(bb.cuboid(v(-g * (w + 0.12), y * d, 0.0), v(0.3, 0.3, h * 0.96), 0.12, M3::ID), 0.05);
        }
    }
    f.add(Cyl::new(pp(8.8, 4.3, 5.4), UP, 0.72, 1.1, 0.15), 0.1);
    f.add(Sphere(pp(8.4, 3.7, 5.2), 0.42), 0.15);
    flame(cfg, &mut f, pp(8.8, 4.3, 7.1), 2.0, 0.6, 1.0);
    for [x, y, r, h] in [[5.6, 9.2, 1.5, 5.4], [-6.0, 8.8, 1.35, 4.0], [-3.4, 10.4, 1.0, 2.2]] {
        // stalagmites
        let z = linspace(-0.4, h, 14).collect::<Vec<_>>();
        f.add(
            Tube::new(
                &z.iter().copied().map(|q| pp(x, y, q)).collect::<Vec<_>>(),
                &z.iter()
                    .map(|q| interp(q / h, &[0.0, 0.15, 1.0], &[r, r * 0.7, 0.36]) + 0.1 * (4.2 * q).sin())
                    .collect::<Vec<_>>(),
                false,
            ),
            0.12,
        );
    }
    // open book in front of the step
    let bb = Local { c: pp(0.8, -8.9, 1.25), r: rot(16.0, 0.0, -10.0), s: 1.0 };
    f.add(bb.cuboid(v(0.0, 0.0, -0.6), v(2.5, 1.65, 0.65), 0.1, M3::ID), 0.05);
    for sx in [-1.0, 1.0] {
        f.add(bb.ell(v(sx * 1.15, 0.0, 0.0), v(1.25, 1.6, 0.42), M3::ID), 0.05);
        for y in [-0.85, -0.2, 0.45, 1.05] {
            f.sub(bb.cone(v(sx * 0.55, y, 0.48), v(sx * 1.75, y, 0.44), 0.14, 0.14), 0.04);
        }
    }
    f.sub(bb.cone(v(0.0, -1.7, 0.35), v(0.0, 1.7, 0.35), 0.2, 0.2), 0.06);
    let qq = Local { c: pp(7.2, -5.6, 1.35), r: rot(-8.0, 14.0, 28.0), s: 1.0 }; // skull, the crown gone
    f.add(qq.ell(v(0.0, 0.35, 0.3), v(1.55, 1.85, 1.5), M3::ID), 0.0);
    f.add(qq.cuboid(v(0.0, -1.15, -0.85), v(0.85, 0.7, 0.7), 0.3, M3::ID), 0.3);
    f.sub(qq.ell(v(0.0, 0.5, 1.75), v(1.05, 1.3, 1.0), M3::ID), 0.08);
    for sx in [-1.0, 1.0] {
        f.sub(qq.sphere(v(sx * 0.68, -1.35, 0.1), 0.48), 0.06);
        f.add(qq.ell(v(sx * 1.05, -0.95, -0.45), v(0.4, 0.55, 0.28), M3::ID), 0.1);
    }
    f.sub(qq.ell(v(0.0, -1.75, -0.45), v(0.2, 0.4, 0.3), M3::ID), 0.04);
    for x in [-0.3, 0.3] {
        f.sub(qq.cone(v(x, -1.9, -1.05), v(x, -1.9, -1.6), 0.12, 0.12), 0.03);
    }
    for (x, y, r) in [(10.2, -1.2, 0.8), (-9.4, -2.6, 0.9), (-7.4, -8.0, 0.7), (-3.6, -10.4, 0.6), (4.4, -10.4, 0.6)] {
        f.add(Displace(Ellipsoid(pp(x, y, 0.15), v(r * 1.2, r, r * 0.8), rot(8.0, 11.0, 53.0 * x)), stone.clone(), 0.3), 0.15);
    }
    if fdm {
        f.map(|_, d| d - GROW);
    }
    trim(&mut f, hh, r_b, r_top, 0.2);
    let head_top = kk.p(v(0.0, 0.6, 2.7))[2] - hh;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(largest(base.union(&f.to_solid()?)), &[("head_top", head_top)])
}
