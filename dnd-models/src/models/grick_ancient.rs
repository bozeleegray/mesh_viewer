//! Grick Ancient, Large, 50 mm base: a huge old cave worm wound round a broken pillar, rearing over its top with
//! four long thorned tentacles thrown wide and its hooked beak agape.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, linspace, rot, v};
use crate::kits::common::{arclen, gradient, grain};
use crate::kits::grick::{Worm, helm_ops, sword_ops};
use crate::kits::monster::num::interp3;
use crate::kits::skeleton::ribcage_ops;
use crate::kits::undead::spline;
use crate::kits::{bones, monster};
use crate::mesh::largest;
use crate::noise::{Noise3, crust};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Op, Ring, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const COL: [f64; 2] = [0.0, 2.5];
const COL_R: f64 = 4.5;
const COL_H: f64 = 25.0;
const COIL: [[f64; 4]; 15] = [
    [48.0, 20.6, 0.6, 0.65],
    [62.0, 19.8, 1.1, 1.2],
    [82.0, 18.6, 1.7, 1.85],
    [108.0, 17.6, 2.2, 2.4],
    [140.0, 16.6, 2.7, 2.9],
    [172.0, 15.8, 3.1, 3.3],
    [205.0, 14.6, 3.4, 3.55],
    [240.0, 12.2, 3.8, 3.7],
    [278.0, 9.2, 5.4, 3.75],
    [318.0, 8.0, 8.3, 3.7],
    [360.0, 7.8, 11.2, 3.65],
    [405.0, 7.8, 14.4, 3.55],
    [450.0, 7.8, 17.8, 3.5],
    [495.0, 8.0, 21.6, 3.4],
    [535.0, 8.6, 26.4, 3.3],
];
const NECK: [[f64; 4]; 4] = [[0.2, 11.2, 31.6, 3.2], [0.2, 9.4, 36.6, 3.15], [0.0, 4.6, 39.4, 3.2], [-0.2, -0.6, 39.0, 3.3]];
/// Dense centreline, radii, dorsal vectors and tangents.
fn worm_line(hh: f64) -> (Vec<V3>, Vec<f64>, Vec<V3>, Vec<V3>) {
    let round = COIL.iter().map(|&[az, d, z, r]| {
        let a = az.to_radians();
        [COL[0] + d * a.sin(), COL[1] - d * a.cos(), z, r]
    });
    let pp = round.chain(NECK).collect::<Vec<_>>();
    let qq = spline(&pp.iter().map(|p| v(p[0], p[1], p[2])).collect::<Vec<_>>(), 110);
    let r = spline(&pp.iter().map(|p| v(p[3], 0.0, 0.0)).collect::<Vec<_>>(), 110).into_iter().map(|p| p[0]).collect();
    let tt = gradient(&qq).into_iter().map(V3::unit).collect::<Vec<_>>();
    let dor = qq.iter().zip(&tt).map(|(q, &t)| {
        let climb = ((q[2] - 3.4) / 4.0).clamp(0.0, 1.0);
        let over = ((q[2] - 24.0) / 6.0).clamp(0.0, 1.0);
        let away = v(q[0] - COL[0], q[1] - COL[1], 0.0).unit();
        let hint = UP * (1.0 - climb) + (away + UP * 0.35) * climb;
        let hint = hint * (1.0 - over) + v(0.0, 0.75, 0.65) * over;
        (hint - t * hint.dot(t)).unit()
    });
    let dor = dor.collect();
    (qq.iter().map(|&q| q + UP * hh).collect(), r, dor, tt)
}

/// Stone grown out of the hide: leaning crags along the spine, lapped plates beside them, knobs on the flanks.
fn crag_ops(cfg: &Cfg, worm: &Worm, tt: &[V3], seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let rock = crust(seed, 0.2, 0.07, 1.1);
    let mut ops = Vec::new();
    for m in 5..worm.phase[worm.phase.len() - 1] as usize - 1 {
        let i = worm.phase.partition_point(|&p| p < m as f64 + 0.5);
        let (r, d, t, c0) = (worm.r[i], worm.dorsal[i], tt[i], worm.q[i]);
        let s = t.cross(d);
        for [a, q] in [
            [[-30.0_f64, 0.34_f64], [30.0, 0.34]],
            if m % 2 == 1 { [[-66.0, 0.2], [66.0, 0.2]] } else { [[-48.0, 0.16], [52.0, 0.18]] },
        ]
        .concat()
        {
            let a = (a + rng.uniform(-5.0, 5.0)).to_radians();
            let n = d * a.cos() + s * a.sin();
            let w = (q * r * rng.uniform(0.85, 1.15)).max(0.4);
            let rr = M3([n.cross(t), t, n]) * rot(-12.0, 0.0, rng.uniform(-15.0, 15.0));
            ops.push(add(Displace(Ellipsoid(c0 + n * (r - 0.05), v(w, w * 1.05, 0.35 + 0.35 * w), rr), rock.clone(), 0.2), 0.08));
        }
        // a crag: a faceted cone raked back toward the tail, tallest on the raised body
        let h = r * rng.uniform(0.42, 0.62) * (if m % 2 == 1 { 1.0 } else { 0.72 });
        let p = c0 + d * (r - 0.6);
        let tip = p + d * (h + 0.6) - t * h * 0.55 + s * rng.uniform(-0.25, 0.25);
        ops.push(add(Displace(Cone(p, tip, 0.36 * r, cfg.r_feature(0.36)), rock.clone(), 0.2), 0.12));
        ops.push(add(
            Displace(
                Cone(p + s * 0.25 * r, p + s * 0.3 * r + d * h * 0.75 - t * h * 0.2, 0.24 * r, cfg.r_feature(0.34)),
                rock.clone(),
                0.2,
            ),
            0.1,
        ));
    }
    ops
}

/// A tentacle in the head frame L (x side, y forward, z up) at angle a (deg) round the mouth, through pts
/// (outward, forward, sideways). grip: world points appended at the end (a coil round something).
fn tentacle_ops(cfg: &Cfg, ll: &Local, a: f64, pts: &[V3], seed: u64, r0: f64, grip: Option<&[V3]>) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let a = a.to_radians();
    let (out, tan) = (v(a.cos(), 0.0, a.sin()), v(-a.sin(), 0.0, a.cos()));
    let fw = v(0.0, 1.0, 0.0);
    let cc = pts.iter().map(|&V3([o, y, z])| ll.p(out * o + fw * y + tan * z));
    let qq = spline(&cc.chain(grip.unwrap_or_default().iter().copied()).collect::<Vec<_>>(), 60);
    let grip = grip.is_some();
    let arc = arclen(&qq);
    // even spacing along the tentacle
    let long = arc[arc.len() - 1];
    let even = linspace(0.0, long, (long / 0.05) as usize).collect::<Vec<_>>();
    let qq = even.iter().map(|&s| interp3(s, &arc, &qq)).collect::<Vec<_>>();
    let r = even.iter().map(|s| {
        let u = s / long;
        r0 * (1.0 - u).powf(0.8) + 0.62 * u + 0.18 * (-((u - 0.3) / 0.14).powi(2)).exp()
    });
    let r = r.collect::<Vec<_>>();
    let ttt = gradient(&qq).into_iter().map(V3::unit).collect::<Vec<_>>();
    // grasping face: the inside of the curl, smoothed along the length
    let kk = gradient(&ttt);
    let ker = (0..121).map(|i| 0.5 - 0.5 * (PI * i as f64 / 60.0).cos()).collect::<Vec<_>>();
    let sum = ker.iter().sum::<f64>();
    let ref_ = ll.r * (fw * 0.8 - out);
    let inner = (0..qq.len()).map(|i| {
        let k = ker
            .iter()
            .enumerate()
            .fold(V3::default(), |a, (j, w)| a + kk[(i + j).saturating_sub(60).min(kk.len() - 1)] * (w / sum));
        let n = k / (k.len() + 1e-9) + ref_ * 0.35;
        (n - ttt[i] * n.dot(ttt[i])).unit()
    });
    let inner = inner.collect::<Vec<_>>();
    let dorsal = inner.iter().map(|&n| -n).collect::<Vec<_>>();
    let spacing = r.iter().map(|r| 0.42 + 0.4 * r).collect::<Vec<_>>();
    let mut ops = vec![add(Worm::new(&qq, &r, &dorsal, &spacing, seed, 1.25), 0.7)];
    let end = (qq.len() as f64 * (if grip { 0.55 } else { 0.9 })) as usize;
    for i in ((3.4 / 0.05) as usize..end).step_by((cfg.pick(1.75, 2.3) / 0.05) as usize) {
        // hooked thorns
        let (n, t) = (inner[i], ttt[i]);
        let side = n.cross(t);
        let ln = 1.0 + 0.75 * r[i];
        for g in if r[i] > 1.05 { vec![-1.0, 1.0] } else { vec![0.0] } {
            let n2 = (n + side * 0.55 * g).unit();
            let p = qq[i] + n2 * r[i] * 0.6;
            ops.push(add(
                Tube::new(
                    &[p, p + n2 * (r[i] * 0.4 + ln * 0.5), p + n2 * (r[i] * 0.4 + ln * 0.85) - t * ln * 0.55],
                    &[0.3 + 0.26 * r[i], cfg.r_feature(0.42), cfg.r_feature(0.3)],
                    false,
                ),
                0.1,
            ));
        }
    }
    for w in [0.2, 0.36, 0.52, 0.68] {
        // stony spurs on the back
        let i = (w * (qq.len() as f64 - 1.0)) as usize;
        if grip && w > 0.55 {
            continue;
        }
        let (n, t) = (-inner[i], ttt[i]);
        let p = qq[i] + n * r[i] * 0.5;
        let h = 1.5 * (1.0 - 0.35 * w) + rng.uniform(-0.1, 0.2);
        ops.push(add(
            Tube::new(
                &[p, p + n * (r[i] * 0.5 + h * 0.5), p + n * (r[i] * 0.5 + h) - t * h * 0.6],
                &[0.8 * r[i], cfg.r_feature(0.5), cfg.r_feature(0.32)],
                false,
            ),
            0.15,
        ));
    }
    if !grip {
        let k = (1.1 / 0.05) as usize;
        ops.push(add(
            Cone(
                qq[qq.len() - k],
                qq[qq.len() - k] - inner[inner.len() - k] * 1.6 - ttt[ttt.len() - k] * 1.1,
                cfg.r_feature(0.5),
                cfg.r_feature(0.32),
            ),
            0.1,
        ));
        ops.push(add(
            Cone(
                qq[qq.len() - 1],
                qq[qq.len() - 1] + ttt[ttt.len() - 1] * 1.5 + inner[inner.len() - 1] * 0.5,
                cfg.r_feature(0.55),
                cfg.r_feature(0.32),
            ),
            0.05,
        ));
    }
    ops
}

fn head_ops(cfg: &Cfg, ll: &Local, seed: u64) -> Vec<Op> {
    let rock = crust(seed, 0.18, 0.08, 1.2);
    let soft = Arc::new(Noise3::new(1.5, seed + 3));
    let fwd = ll.r.0[1];
    let mut ops = vec![
        add(Displace(Ring(ll.p(v(0.0, -3.0, 0.0)), fwd.unit(), 3.3, 1.05), grain([(0.25, &soft)]), 0.27), 0.5),
        add(Displace(Ring(ll.p(v(0.0, -4.6, -0.1)), fwd.unit(), 2.95, 0.8), grain([(0.22, &soft)]), 0.24), 0.4),
        add(Displace(ll.ell(v(0.0, -0.2, 0.0), v(4.1, 4.3, 3.85), M3::ID), rock.clone(), 0.2), 0.4),
    ];
    // crown: three rows of lapped plates, each lying over the one in front of it
    for [y, z, w, l, tilt] in [[2.3, 3.05, 2.1, 1.7, -20.0], [0.3, 3.65, 2.5, 1.8, -6.0], [-1.8, 3.75, 2.3, 1.7, 8.0]] {
        ops.push(add(Displace(ll.ell(v(0.0, y, z), v(w, l, 0.85), rot(tilt, 0.0, 0.0)), rock.clone(), 0.2), 0.08));
        for sx in [-1.0, 1.0] {
            ops.push(add(
                Displace(
                    ll.ell(v(sx * 2.65, y - 0.2, z - 1.25), v(1.3, l * 0.85, 0.8), rot(tilt, sx * 48.0, 0.0)),
                    rock.clone(),
                    0.2,
                ),
                0.08,
            ));
        }
    }
    for [x, y, z, h] in [
        [0.0, 1.7, 3.7, 1.9],
        [0.0, -0.7, 4.2, 2.6],
        [0.0, -3.0, 4.0, 2.4],
        [2.4, -1.9, 3.3, 3.0],
        [-2.4, -1.9, 3.3, 3.0],
        [3.5, -2.2, 1.4, 2.4],
        [-3.5, -2.2, 1.4, 2.4],
    ] {
        // horns swept back
        let o = v(x * 0.75, 0.0, z).unit();
        let p = v(x, y, z) - o * 0.5;
        ops.push(add(
            Tube::new(
                &[ll.p(p), ll.p(p + o * h * 0.5 + v(0.0, -0.35 * h, 0.0)), ll.p(p + o * h * 0.8 + v(0.0, -1.05 * h, 0.0))],
                &[0.95, 0.68, cfg.r_feature(0.34)],
                false,
            ),
            0.18,
        ));
    }
    ops
}

/// Lips, throat and beak; after the tentacles, so their roots do not fill the mouth.
fn mouth_ops(cfg: &Cfg, ll: &Local, seed: u64) -> Vec<Op> {
    let soft = Arc::new(Noise3::new(1.0, seed + 5));
    let fwd = ll.r.0[1];
    let mut ops = vec![
        add(Displace(Ring(ll.p(v(0.0, 3.5, 0.0)), fwd.unit(), 2.95, 0.85), grain([(0.18, &soft)]), 0.2), 0.25),
        sub(ll.ell(v(0.0, 4.2, 0.0), v(2.55, 3.2, 2.6), M3::ID), 0.15),
    ];
    for j in 0..cfg.choose(18, 12) {
        // creases across the lips
        let a = 2.0 * PI * (j as f64 + 0.5) / cfg.pick(18.0, 12.0);
        let e = v(a.cos(), 0.0, a.sin());
        ops.push(sub(Cone(ll.p(e * 2.5 + v(0.0, 4.6, 0.0)), ll.p(e * 3.9 + v(0.0, 4.0, 0.0)), 0.16, 0.16), 0.1));
    }
    // beak: broad at the root, each half a stack of ellipsoids narrowing to its hook
    let up = vec![v(0.0, 1.0, 1.6), v(0.0, 3.4, 2.6), v(0.0, 5.8, 3.0), v(0.0, 7.8, 2.3), v(0.0, 8.7, 0.9), v(0.0, 8.6, -0.1)];
    let lo = vec![v(0.0, 1.0, -1.7), v(0.0, 3.2, -2.75), v(0.0, 5.0, -3.35), v(0.0, 6.4, -3.2), v(0.0, 7.1, -2.4)];
    ops.push(add(
        Tube::new(
            &up.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(),
            &[1.3, 1.25, 1.0, 0.72, 0.48, cfg.r_feature(0.3)],
            true,
        ),
        0.1,
    ));
    ops.push(add(
        Tube::new(&lo.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(), &[1.1, 1.05, 0.82, 0.55, cfg.r_feature(0.3)], true),
        0.1,
    ));
    for sx in [-1.0, 1.0] {
        ops.push(add(
            Tube::new(
                &[
                    ll.p(v(sx * 1.6, 1.0, 1.0)),
                    ll.p(v(sx * 1.4, 3.8, 1.75)),
                    ll.p(v(sx * 0.9, 6.0, 2.1)),
                    ll.p(v(sx * 0.2, 7.8, 1.6)),
                ],
                &[0.6, 0.55, 0.5, 0.45],
                false,
            ),
            0.3,
        ));
        ops.push(add(
            Tube::new(
                &[
                    ll.p(v(sx * 1.5, 1.0, -1.7)),
                    ll.p(v(sx * 1.2, 3.6, -2.4)),
                    ll.p(v(sx * 0.6, 5.6, -2.8)),
                    ll.p(v(0.0, 6.7, -2.7)),
                ],
                &[0.55, 0.5, 0.45, 0.4],
                false,
            ),
            0.3,
        ));
    }
    // keel
    ops.push(add(
        Tube::new(
            &[ll.p(v(0.0, 2.6, 3.6)), ll.p(v(0.0, 4.6, 3.95)), ll.p(v(0.0, 6.8, 3.75)), ll.p(v(0.0, 8.5, 2.2))],
            &vec![cfg.r_feature(0.45); 4],
            false,
        ),
        0.25,
    ));
    // tongue
    ops.push(add(
        Tube::new(
            &[ll.p(v(0.0, 0.5, -0.9)), ll.p(v(0.0, 3.2, -1.2)), ll.p(v(0.0, 5.0, -0.9)), ll.p(v(0.0, 6.2, 0.0))],
            &[0.9, 0.75, 0.6, 0.45],
            false,
        ),
        0.2,
    ));
    ops
}

/// Fluted pillar of three drums, broken off at the top, on a square plinth.
fn pillar_ops(hh: f64, seed: u64) -> Vec<Op> {
    let n = Arc::new(Noise3::new(2.6, seed));
    let fine = Arc::new(Noise3::new(0.7, seed + 1));
    let [cx, cy] = COL;
    let chip = grain([(0.2, &n), (0.06, &fine)]);
    let col = move |p: V3| {
        let (x, y, z) = (p[0] - cx, p[1] - cy, p[2] - hh);
        let (r, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let drum = ((z - 2.6) / 7.8).floor();
        let flute = 0.42 * (7.0 * (a + 0.12 * drum)).sin().abs().powf(0.7);
        let joint = 0.5 * (1.0 - (z - 2.6 - 7.8 * ((z - 2.6) / 7.8).round_ties_even()).abs() / 0.38).clamp(0.0, 1.0);
        let side = r - (COL_R - 0.35 + flute - joint) - 0.22 * (n.at(p) - 0.35).clamp(0.0, 1.0) * 3.0 + 0.05 * fine.at(p);
        let top = (z - (COL_H - 1.2 + 0.32 * x - 0.28 * y + 1.5 * n.at(v(p[0], p[1], p[2] * 0.2)) + 0.25 * fine.at(p))) * 0.8;
        (side * 0.8).max(top).max(-0.5 - z)
    };
    vec![
        add(Func(col, v(cx - 5.2, cy - 5.2, hh - 0.5), v(cx + 5.2, cy + 5.2, hh + COL_H + 5.0)), 0.0),
        add(Displace(Cuboid(v(cx, cy, hh + 0.6), v(5.6, 5.6, 0.9), 0.25, rot(0.0, 0.0, 8.0)), chip.clone(), 0.27), 0.1),
        add(Displace(Ring(v(cx, cy, hh + 1.9), UP.unit(), 4.4, 0.75), chip.clone(), 0.27), 0.1),
    ]
}

/// A fallen, fluted drum lying on its side, one end broken.
fn drum_ops(c: V3, axis: V3, ll: f64, r: f64, seed: u64) -> Vec<Op> {
    let (u, vv, w) = frame(axis, UP);
    let n = Arc::new(Noise3::new(1.8, seed));
    let fn_ = move |p: V3| {
        let [a, b, t] = [u, vv, w].map(|e| e.dot(p - c));
        let (rad, ang) = ((a * a + b * b).sqrt(), b.atan2(a));
        let side = rad - (r - 0.35 + 0.42 * (7.0 * ang).sin().abs().powf(0.7));
        let ends = (-t - ll).max(t - ll - 0.35 * a - 0.9 * n.at(p));
        let pin = 0.6 - (a.abs().max(b.abs()) - 0.5).max((t + ll).abs() - 0.1); // dowel hole
        (side.max(ends) * 0.8).max(pin - 0.6)
    };
    let e = ll + r + 1.5;
    vec![add(Func(fn_, c - V3::splat(e), c + V3::splat(e)), 0.05)]
}

/// Spear haft from the splintered butt p to the head at q.
fn spear_ops(cfg: &Cfg, p: V3, q: V3, head: bool) -> Vec<Op> {
    let d = (q - p).unit();
    let (u, vv, _) = frame(d, UP);
    let r = cfg.pick(0.58, 0.68);
    let mut ops = vec![add(Cone(p, q, r, r), 0.05)];
    for a in [0.3_f64, 2.4, 4.4] {
        // splinters
        let e = u * a.cos() + vv * a.sin();
        ops.push(add(Cone(p + e * 0.22, p + e * 0.3 - d * (0.8 + 0.25 * a), 0.4, cfg.r_feature(0.3)), 0.05));
    }
    if head {
        let mm = M3([u, vv, d]);
        ops.push(add(Cone(q - d * 0.3, q + d * 1.0, 0.85, 0.7), 0.1));
        ops.push(add(Ring(q - d * 0.3, d.unit(), 0.65, 0.28), 0.05));
        ops.push(add(Ellipsoid(q + d * 2.4, v(1.5, 0.6, 2.1), mm), 0.15));
        ops.push(add(Cone(q + d * 2.6, q + d * 5.0, 0.75, cfg.r_feature(0.32)), 0.25));
    }
    ops
}

/// Weapons left in the hide: a sword hilt, a spear stump and two arrows.
fn stuck_ops(cfg: &Cfg, worm: &Worm, tt: &[V3]) -> Vec<Op> {
    let mut ops = Vec::new();
    let at = |az_t: f64, side: f64, lean: [f64; 2]| {
        let i = (az_t * (worm.q.len() as f64 - 1.0)) as usize;
        let (d, t) = (worm.dorsal[i], tt[i]);
        let s = t.cross(d);
        let a = side.to_radians();
        let n = d * a.cos() + s * a.sin();
        [worm.q[i] + n * (worm.r[i] - 0.8), (n + t * lean[0] + UP * lean[1]).unit()]
    };
    let [p, d] = at(0.6, 12.0, [0.1, 0.45]); // sword, buried to half its blade
    let (u, vv, _) = frame(d, UP);
    let mm = M3([u, vv, d]);
    let gg = Local { c: p, r: mm, s: 1.0 };
    ops.push(add(gg.cuboid(v(0.0, 0.0, 1.9), v(1.0, 0.5, 2.3), 0.2, M3::ID), 0.1));
    ops.push(add(gg.cuboid(v(0.0, 0.0, 4.4), v(2.3, 0.55, 0.5), 0.2, M3::ID), 0.05));
    ops.push(add(gg.cone(v(0.0, 0.0, 4.4), v(0.0, 0.0, 7.2), 0.55, 0.55), 0.05));
    ops.push(add(gg.sphere(v(0.0, 0.0, 7.6), 0.85), 0.05));
    ops.extend(
        [5.3, 5.9, 6.5].into_iter().map(|z| add(Ring(gg.p(v(0.0, 0.0, z)), d.unit(), 0.5, 0.2), 0.03)).collect::<Vec<_>>(),
    );
    let [p, d] = at(0.4, -34.0, [-0.3, 0.3]);
    ops.extend(spear_ops(cfg, p + d * 6.5, p, false));
    for (ttt, side, lean) in [(0.875, 48.0, [-0.35, 0.25]), (0.83, -44.0, [-0.3, 0.35])] {
        let [p, d] = at(ttt, side, lean);
        let (u, vv, _) = frame(d, UP);
        let r = cfg.pick(0.45, 0.58);
        ops.push(add(Cone(p, p + d * 5.6, r, r), 0.1));
        for k in 0..3 {
            // fletching
            let a = 2.0 * PI * k as f64 / 3.0;
            let e = u * a.cos() + vv * a.sin();
            let mm = M3([e, d.cross(e), d]);
            ops.push(add(Cuboid(p + d * 4.7 + e * 0.5, v(0.65, cfg.pick(0.34, 0.52), 1.05), 0.1, mm), 0.05));
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1136;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(diam);
    let vv = |p: V3| v(p[0], p[1], p[2] + hh);
    let mut f = Field::new(v(-rr, -rr, hh - 0.7), v(rr, rr, hh + 56.0), cfg.vox(0.18));
    let mut rng = Rng::new(seed);
    let rock = crust(seed, 0.25, 0.08, 1.3);
    // pillar, rubble and the last victim
    let mut ops = pillar_ops(hh, seed);
    ops.extend(drum_ops(vv(v(-14.6, -10.4, 3.3)), v(0.75, -0.62, 0.0), 2.7, 3.7, seed + 4));
    for (x, y, s) in [
        (-19.0, -4.0, 1.5),
        (-9.4, -16.6, 1.3),
        (-8.0, -13.2, 0.9),
        (19.6, -9.5, 1.2),
        (-20.8, 1.2, 0.9),
        (20.4, 7.6, 0.8),
        (5.0, 21.4, 1.1),
        (-13.0, 18.6, 1.0),
        (21.6, -3.6, 0.9),
        (-2.8, -21.2, 0.8),
    ] {
        ops.push(add(
            Displace(
                Cuboid(vv(v(x, y, s * 0.4)), v(s * 1.2, s, s * 0.75), 0.15, {
                    let r = rng.uniforms(-18.0, 18.0, 2);
                    rot(r[0], r[1], rng.uniform(0.0, 90.0))
                }),
                rock.clone(),
                0.25,
            ),
            0.1,
        ));
    }
    let rl = M3([v(0.0, 1.0, 0.0), v(0.0, 0.0, -1.0), v(-1.0, 0.0, 0.0)]); // chest up, head toward -x
    let turn = rot(0.0, 0.0, -168.0);
    let rc = vv(v(5.4, -13.6, 1.9));
    ops.extend(ribcage_ops(cfg, rc, turn * rl, 1.25, 0.44, 0.3));
    ops.push(add(
        Tube::new(
            &[rc + turn * v(-5.4, 0.0, -1.3), rc + turn * v(0.0, 0.0, -1.7), rc + turn * v(6.0, 0.4, -1.4)],
            &[0.75, 0.9, 0.7],
            false,
        ),
        0.1,
    ));
    let (o, _) = monster::undead::skull_ops(cfg, vv(v(12.6, -15.6, 2.1)), rot(0.0, 10.0, 12.0), 1.12, 20.0, true);
    ops.extend(o);
    ops.extend(helm_ops(cfg, vv(v(18.2, -12.6, 1.3)), 55.0, -38.0, 14.0));
    ops.extend(sword_ops(cfg, vv(v(-5.6, -20.8, 0.6)), vv(v(6.4, -20.2, 0.5))));
    for [a, b] in [[[-0.6, -16.4], [-5.2, -13.0]], [[8.4, -9.4], [14.6, -9.6]], [[-16.6, 14.0], [-20.4, 9.2]]] {
        ops.extend(bones::bone(cfg, vv(v(a[0], a[1], 0.5)), vv(v(b[0], b[1], 0.5)), 0.55, 0.95));
    }
    f.apply_ops(&ops);
    // the worm
    let (qq, r, dor, tt) = worm_line(hh);
    let spacing = r.iter().map(|r| 0.4 + 0.45 * r).collect::<Vec<_>>();
    let worm = Worm::new(&qq, &r, &dor, &spacing, seed, 1.6);
    let mut ops = crag_ops(cfg, &worm, &tt, seed + 7);
    ops.extend(stuck_ops(cfg, &worm, &tt));
    f.add(worm, 0.0);
    f.apply_ops(&ops);
    let fw = v(-0.1, -1.0, -0.1).unit();
    let s = fw.cross(UP).unit();
    let ll = Local { c: qq[qq.len() - 1] + fw * 2.6, r: M3([s, fw, s.cross(fw)]), s: 1.0 };
    // L.x points to world -X (its right side), so angles under 90 and over 270 are on its right
    let mut ops = head_ops(cfg, &ll, seed + 11);
    ops.extend(tentacle_ops(
        cfg,
        &ll,
        38.0,
        &[
            v(2.2, 1.0, 0.0),
            v(6.0, 0.4, 0.3),
            v(10.8, 1.0, 1.2),
            v(14.6, 4.0, 1.8),
            v(15.2, 8.2, 1.0),
            v(12.4, 10.6, -0.4),
            v(10.0, 9.0, -0.8),
        ],
        seed + 20,
        1.75,
        None,
    ));
    ops.extend(tentacle_ops(
        cfg,
        &ll,
        145.0,
        &[
            v(2.2, 1.0, 0.0),
            v(6.2, 0.2, -0.4),
            v(11.6, 0.0, -1.8),
            v(16.0, 2.0, -2.0),
            v(17.6, 6.0, 0.2),
            v(15.2, 9.0, 1.8),
            v(12.4, 8.2, 1.6),
        ],
        seed + 21,
        1.8,
        None,
    ));
    ops.extend(tentacle_ops(
        cfg,
        &ll,
        208.0,
        &[
            v(2.2, 1.0, 0.0),
            v(6.6, 1.0, 0.4),
            v(11.4, 2.2, 1.4),
            v(14.4, 5.8, 1.8),
            v(13.2, 9.6, 0.4),
            v(10.0, 10.2, -0.8),
            v(8.4, 8.0, -0.8),
        ],
        seed + 22,
        1.75,
        None,
    ));
    // the fourth winds round a torn-away spear
    let (sp0, sp1) = (vv(v(-13.6, -11.0, 17.5)), vv(v(-15.4, -14.2, 37.0)));
    let sd = (sp1 - sp0).unit();
    let (u, vvv, _) = frame(sd, UP);
    let mut coil = Vec::new();
    for k in 0..11 {
        let t = k as f64 / 10.0;
        let b = 0.6 + 2.0 * PI * 1.55 * t;
        coil.push(sp0 + sd * (10.5 - 6.2 * t) + (u * b.cos() + vvv * b.sin()) * (1.5 - 0.35 * t));
    }
    ops.extend(tentacle_ops(
        cfg,
        &ll,
        322.0,
        &[v(2.2, 1.0, 0.0), v(5.6, 1.0, 0.2), v(8.6, 2.6, 0.6)],
        seed + 23,
        1.75,
        Some(&coil),
    ));
    ops.extend(spear_ops(cfg, sp0, sp1, true));
    ops.extend(mouth_ops(cfg, &ll, seed + 11));
    f.apply_ops(&ops);
    let head_top = ll.p(v(0.0, 0.0, 4.6))[2] - hh;
    if cfg.fdm {
        f.map(|_, d| d - 0.1);
    }
    // trim to the base
    f.floor(hh - 0.6);
    let k = ((hh + 3.0 - f.lo[2]) / f.h).ceil(); // layers under this one stay inside the edge of the base top
    let (z0, dz) = (f.lo[2], f.h);
    f.map(|p, d| if (p[2] - z0) / dz < k - 0.5 { d.max(p[0].hypot(p[1]) - (r_top - 0.15)) } else { d });
    f.within(rr - 0.05);
    f.fill_voids();
    let m = textured_base(diam, Style::Flagstone, seed, cfg)?.union(&f.to_solid()?);
    // the largest shell alone: sealed cavities are shells of their own
    figure(largest(m), &[("head_top", head_top)])
}
