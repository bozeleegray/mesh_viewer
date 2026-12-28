//! Firebird, Medium, 25 mm base: the Zhar-ptitsa of Slavic folklore, whose feathers glow like flame and who steals the
//! golden apples from the tsar's orchard. Caught in the act: it stands on a bough with its wings thrown up, an apple
//! clutched in one foot, and its burning train pours off the branch and sweeps round the tree to the ground.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, V3, interp, linspace, modulo, rot, v};
use crate::kits::limbs::limb;
use crate::kits::monster::num::{Cells, arclen, gradient, interp3, resample};
use crate::kits::monster::thunderbird;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Ellipsoid, Field, Func, Prim, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const W_S: [f64; 4] = [0.0, 0.3, 0.64, 1.0];
const W_P: [V3; 4] = [v(1.3, 0.9, 14.4), v(3.7, 2.3, 16.0), v(5.7, 1.0, 19.6), v(7.0, 1.2, 23.2)];
const D_S: [f64; 8] = [0.0, 0.16, 0.3, 0.48, 0.64, 0.8, 0.92, 1.0];
const D_V: [V3; 8] = [
    v(0.1, 0.0, -1.0),
    v(0.25, 0.0, -0.95),
    v(0.45, 0.0, -0.85),
    v(0.72, 0.0, -0.6),
    v(0.92, 0.0, -0.2),
    v(0.8, 0.0, 0.55),
    v(0.56, 0.0, 0.83),
    v(0.3, 0.0, 0.95),
];
const D_L: [f64; 8] = [3.0, 3.9, 4.8, 5.4, 5.7, 6.0, 6.6, 6.9];
const ARM: [[f64; 7]; 2] = [[0.0, 0.12, 0.3, 0.42, 0.64, 0.8, 1.0], [1.15, 1.0, 0.78, 0.82, 0.7, 0.58, 0.42]];
/// The corners of the box round some points.
fn corners(p: &[V3]) -> (V3, V3) {
    p.iter().fold((p[0], p[0]), |(lo, hi), &q| (lo.min(q), hi.max(q)))
}

/// A feather along the curve pts, its face toward face (a function of the curve points).
/// ws: [(fraction of the length, half width)]; tongues: (where the flame-cut edge starts, its depth);
/// eye: distance of the eye-spot from the tip in mm.
fn plume(
    cfg: &Cfg,
    pts: &[V3],
    face: impl Fn(V3) -> V3,
    ws: &[[f64; 2]],
    t: f64,
    eye: f64,
    tongues: [f64; 2],
    pitch: f64,
    barbs: f64,
) -> impl Prim + 'static {
    let q = spline(pts, 40);
    let ll = arclen(&q)[q.len() - 1];
    let (qq, s) = resample(&q, ((ll / 0.09) as usize).max(12));
    let tt = gradient(&qq).into_iter().map(V3::unit).collect::<Vec<_>>();
    let nn = qq.iter().zip(&tt).map(|(&q, &t)| face(q).perp(t)).collect::<Vec<_>>();
    let bb = tt.iter().zip(&nn).map(|(t, &n)| t.cross(n)).collect::<Vec<_>>();
    let tree = Cells::new(&qq, 0.4);
    let (fr, wv) = (ws.iter().map(|w| w[0]).collect::<Vec<_>>(), ws.iter().map(|w| w[1]).collect::<Vec<_>>());
    let wm = wv.iter().copied().fold(f64::MIN, f64::max);
    let reach = wm.hypot(t) + 0.9;
    let barbs = cfg.pick(barbs, barbs * 0.5);
    let (lo, hi) = corners(&qq);
    let fn_ = move |p: V3| {
        let (i, dist) = tree.nearest_within::<1>(p, reach)[0];
        if dist >= reach {
            return 0.8;
        }
        let away = p - qq[i];
        let vv = s[i] * ll + away.dot(tt[i]);
        let (u, h) = (away.dot(bb[i]), away.dot(nn[i]));
        let (au, q): (f64, f64) = (u.abs(), (vv / ll).clamp(0.0, 1.0));
        let w = interp(q, &fr, &wv);
        let ph = (vv - 0.9 * au) / pitch;
        let ph = ph - ph.floor();
        let ph = if ph < 0.64 { ph / 0.64 } else { (1.0 - ph) / 0.36 }; // rises slowly, falls back fast: a tongue of flame
        let cut = tongues[1] * ((q - tongues[0]) / 0.15).clamp(0.0, 1.0) * ((0.97 - q) / 0.05).clamp(0.0, 1.0);
        let half = w * (1.0 - cut * (1.0 - ph));
        let mut rel = 0.13 * (1.0 - au / 0.24).clamp(0.0, 1.0);
        let g = (vv - 1.0 * au) / 0.6;
        let mut groove = barbs
            * (1.0 - (2.0 * (g - g.floor()) - 1.0).abs())
            * ((au - 0.18) / 0.15).clamp(0.0, 1.0)
            * ((half - au - 0.08) / 0.2).clamp(0.0, 1.0);
        if eye != 0.0 {
            let r = ((u / 0.92).powi(2) + ((vv - (ll - eye)) / 1.2).powi(2)).sqrt();
            let on = ((1.05 - r) / 0.12).clamp(0.0, 1.0);
            rel = rel * (1.0 - on)
                + on * (0.24 * (1.0 - (r - 0.82).abs() / 0.2).clamp(0.0, 1.0)
                    + 0.34 * (1.0 - (r / 0.45).powi(2)).clamp(0.0, 1.0).sqrt());
            groove = groove * (1.0 - on);
        }
        let d = h.abs() - t * (1.0 - 0.2 * (au / wm).clamp(0.0, 1.0).powi(2)) - rel + groove;
        smax((au - half).max((-vv - 0.2).max(vv - ll)), d, 0.16) * 0.8
    };
    let m = reach - 0.4;
    Func(fn_, lo - V3::splat(m), hi + V3::splat(m))
}

fn leaf(cfg: &Cfg, p: V3, d: V3, up: V3, ll: f64, w: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    thunderbird::feather(&cfg, p, d, up, ll, w, cfg.pick(0.42, 0.52), -0.5, 0.0, 0.1, 1.5)
}

/// An apple with a dimple at each end and a stem.
fn apple(cfg: &Cfg, f: &mut Field, c: V3, r: f64, tilt: V3, stem: f64) {
    let a = tilt.unit();
    let fn_ = move |p: V3| {
        let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let h = x * a[0] + y * a[1] + z * a[2];
        let q = (x * x + y * y + z * z - h * h).max(0.0).sqrt();
        let k = 1.0 + 0.1 * h / r; // broader at the shoulder
        let d = ((q / k).powi(2) + (h / 0.94).powi(2)).sqrt() - r;
        smax(d, 0.42 * r - (q.powi(2) + (h.abs() - 1.22 * r).powi(2)).sqrt(), 0.15 * r) * 0.85
    };
    f.add(Func(fn_, c - V3::splat(r * 1.15), c + V3::splat(r * 1.15)), 0.03);
    if stem != 0.0 {
        f.add(limb(&[c + a * r * 0.6, c + a * (r + stem)], &vec![cfg.r_feature(0.3); 2], 2), 0.06);
    }
}

/// Trunk, roots and the bough. Returns the bough's centre line.
fn tree(cfg: &Cfg, f: &mut Field, hh: f64, seed: u64) -> Vec<V3> {
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let (n1, n2) = (Noise3::new(0.62, seed), Noise3::new(1.7, seed + 1));
    let (n1, n2) = (Arc::new(n1), Arc::new(n2));
    let mut barked = |pts: &[V3], rs: &[f64], k: f64, amp: f64| {
        let tt = limb(pts, rs, 7);
        let (lo, hi) = tt.bbox();
        let ax = (pts[pts.len() - 1] - pts[0]).unit();
        let (n1, n2) = (n1.clone(), n2.clone());
        let fn_ = move |p: V3| {
            let s = (p[0] * ax[0] + p[1] * ax[1] + p[2] * ax[2]) * 0.78; // stretch the noise along the grain
            let q = n1.at(v(p[0] - ax[0] * s, p[1] - ax[1] * s, p[2] - ax[2] * s));
            (tt.at(p) + amp * (q.abs() * 1.6 - 0.35) + 0.1 * n2.at(p)) * 0.8
        };
        f.add(Func(fn_, lo - V3::splat(0.3), hi + V3::splat(0.3)), k);
    };
    barked(
        &[pp(-6.6, 5.0, -0.4), pp(-6.9, 4.7, 2.2), pp(-6.3, 4.0, 4.8), pp(-5.0, 2.8, 6.6)],
        &[2.25, 1.75, 1.6, 1.3],
        0.0,
        0.26,
    );
    let bough = vec![pp(-5.0, 2.8, 6.6), pp(-3.0, 1.2, 7.0), pp(-0.6, 0.0, 6.9), pp(1.8, -0.7, 7.1), pp(4.4, -1.8, 8.1)];
    barked(&bough, &[1.3, 1.05, 0.95, 0.8, 0.5], 0.4, 0.2);
    barked(&[pp(-6.4, 4.2, 4.6), pp(-7.6, 4.9, 7.0), pp(-7.6, 5.6, 9.4), pp(-6.8, 6.6, 11.6)], &[1.2, 1.0, 0.8, 0.5], 0.5, 0.2);
    barked(&[pp(-7.7, 5.2, 8.2), pp(-8.7, 3.6, 9.6), pp(-8.8, 1.8, 10.2)], &[0.72, 0.58, 0.45], 0.3, 0.12);
    for [a, ll] in [[-150.0_f64, 2.9_f64], [-95.0, 4.0], [-40.0, 4.2], [15.0, 4.0], [70.0, 3.8], [130.0, 2.9]] {
        // roots
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let n = v(-d[1], d[0], 0.0);
        let o = pp(-6.6, 5.0, 0.0);
        barked(
            &[
                o + d * 0.9 + v(0.0, 0.0, 1.3),
                o + d * 1.9 + v(0.0, 0.0, 0.65),
                o + d * ll * 0.75 + n * 0.45 + v(0.0, 0.0, 0.3),
                o + d * ll + v(0.0, 0.0, -0.1),
            ],
            &[0.95, 0.72, 0.55, 0.38],
            0.35,
            0.12,
        );
    }
    let kd = v(-0.25, -1.0, 0.1).unit(); // knot hole
    let c = pp(-6.75, 4.6, 2.7) + kd * 1.65;
    f.add(Ellipsoid(c, v(0.85, 0.5, 1.1), rot(0.0, 0.0, -14.0)), 0.35);
    f.sub(Ellipsoid(c + kd * 0.45, v(0.42, 0.6, 0.65), rot(0.0, 0.0, -14.0)), 0.12);
    // leaves and hanging fruit
    for (q, a, up, ll) in [
        (pp(4.4_f64, -1.8_f64, 8.1_f64), -20.0_f64, 0.5_f64, 2.3_f64),
        (pp(4.2, -1.7, 8.1), 40.0, 0.35, 2.2),
        (pp(4.2, -1.8, 8.0), -85.0, 0.2, 2.1),
        (pp(3.2, -1.3, 7.6), 80.0, 0.3, 2.0),
        (pp(-3.0, 1.0, 7.2), -100.0, 0.4, 2.2),
        (pp(-3.7, 1.6, 7.3), -145.0, 0.4, 2.1),
        (pp(-3.2, 1.5, 7.3), 100.0, 0.5, 2.0),
        (pp(-6.8, 6.6, 11.5), 60.0, 0.7, 2.3),
        (pp(-6.9, 6.5, 11.4), 150.0, 0.5, 2.1),
        (pp(-6.9, 6.4, 11.3), -20.0, 0.5, 2.1),
        (pp(-7.4, 5.9, 10.2), 100.0, 0.3, 2.0),
        (pp(-7.5, 5.7, 9.6), 0.0, 0.3, 2.0),
        (pp(-8.8, 1.9, 10.2), -90.0, 0.3, 2.2),
        (pp(-8.8, 2.0, 10.2), -30.0, 0.4, 2.1),
        (pp(-8.8, 2.2, 10.1), -150.0, 0.1, 1.9),
        (pp(-8.6, 3.6, 9.8), 10.0, 0.6, 2.0),
    ] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), up);
        f.add(leaf(cfg, q, d, v(0.55 * (3.0 * a).sin(), -0.8, 0.75), ll * 1.3, 0.95), 0.08);
    }
    for (q, r) in [(pp(-3.3, 0.8, 4.75), 1.1), (pp(4.0, -1.7, 5.75), 1.05), (pp(-8.8, 2.2, 8.0), 1.05)] {
        apple(cfg, f, q, r, v(0.05, 0.05, 1.0), 0.8);
    }
    bough
}

/// A round wicker basket, heaped with apples.
fn basket(cfg: &Cfg, f: &mut Field, o: V3, r: f64, h: f64) {
    let fn_ = move |p: V3| {
        let (x, y, z) = (p[0] - o[0], p[1] - o[1], p[2] - o[2]);
        let (q, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let rr = r * (0.82 + 0.18 * (z / h).clamp(0.0, 1.0));
        let row = z / 0.52;
        let i = row.floor();
        let weave = (a * 9.0 + PI * modulo(i, 2.0)).sin() * (PI * (row - i)).sin();
        let rim =
            0.3 * (1.0 - ((z - h + 0.25) / 0.38).powi(2)).clamp(0.0, 1.0).sqrt() * (1.0 + 0.25 * (a * 22.0 + z * 5.0).sin());
        let d = q - rr - 0.17 * weave - rim;
        let well = (rr - 0.62 - q).max(0.0) - 1e-09;
        d.max(-z - 0.5).max(if well > 0.0 { z - h + 0.7 } else { z - h }) * 0.75
    };
    f.add(Func(fn_, o - v(r + 0.6, r + 0.6, 0.5), o + v(r + 0.6, r + 0.6, h + 0.1)), 0.03);
    for (x, y, z, rr, t) in [
        (-0.7, -0.45, 0.1, 0.92, v(0.4, -0.5, 1.0)),
        (0.75, -0.3, 0.05, 0.9, v(-0.3, -0.8, 0.7)),
        (0.05, 0.8, 0.15, 0.92, v(0.2, 0.4, 1.0)),
        (0.0, -0.05, 1.05, 0.9, v(0.3, -0.3, 1.0)),
    ] {
        apple(cfg, f, o + v(x, y, h + z), rr, t, if z > 0.12 { 0.35 } else { 0.0 });
    }
}

fn wing(cfg: &Cfg, f: &mut Field, sx: f64, hh: f64, rng: &mut Rng) {
    let mm = v(sx, 1.0, 1.0);
    let line = spline(&W_P, 12);
    let ls = linspace(0.0, 1.0, line.len()).map(|t| interp(t, &[0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0], &W_S)).collect::<Vec<_>>();
    let frame_at = |s: f64| {
        let p = interp3(s, &ls, &line);
        let nn = (v(-0.05, -0.95, -0.28) * (1.0 - s) + v(-0.5, -0.86, 0.1) * s).unit(); // underside, cupped forward
        let d = interp3(s, &D_S, &D_V);
        let d = d.perp(nn);
        ((p + v(0.0, 0.0, hh)).zip(mm, |a, b| a * b), d.zip(mm, |a, b| a * b), nn.zip(mm, |a, b| a * b), interp(s, &D_S, &D_L))
    };
    let t = cfg.pick(0.42, 0.55);
    let k = linspace(0.0, 1.0, 12);
    let mut ops = vec![add(
        limb(
            &k.clone().map(|s| frame_at(s).0).collect::<Vec<_>>(),
            &k.map(|s| interp(s, &ARM[0], &ARM[1])).collect::<Vec<_>>(),
            4,
        ),
        0.4,
    )];
    for (i, s) in linspace(0.08, 0.6, 8).chain(linspace(0.67, 1.0, 7)).enumerate() {
        // flight feathers
        let (p, d, nn, mut ll) = frame_at(s);
        let prim = i >= 8;
        ll *= 1.0 + rng.uniform(-0.04, 0.04);
        let side = d.cross(nn) * sx; // toward the wing tip or back again: the burning tips flicker both ways
        let b = (if prim { -0.55 } else { 0.4 }) + 0.22 * (-1.0_f64).powf(i as f64);
        let q = vec![p, p + d * ll * 0.4, p + d * ll * 0.75 - side * b * 0.45, p + d * ll + side * b * 0.75 + nn * 0.25];
        let w = if prim { 0.74 } else { 0.82 };
        ops.push(add(
            plume(
                cfg,
                &q,
                |_| nn + side * 0.18,
                &[[0.0, 0.5], [0.3, w], [0.68, w], [0.86, w * 0.75], [1.0, 0.3]],
                t,
                0.0,
                [0.45, 0.32],
                1.3,
                0.1,
            ),
            0.03,
        ));
    }
    for face in [1.0, -1.0] {
        for (frac, off, n, w) in [(0.5, 0.36, 13, 0.7), (0.29, 0.6, 15, 0.6)] {
            // coverts
            for j in 0..n {
                let s = 0.04 + 0.94 * (j as f64 + (if n == 15 { 0.4 } else { 0.0 })) / n as f64;
                let (p, d, nn, ll) = frame_at(s);
                let side = d.cross(nn) * sx;
                ops.push(add(
                    thunderbird::feather(
                        cfg,
                        p + nn * face * off * (1.0 - 0.25 * s),
                        d - nn * face * 0.05,
                        nn * face + side * 0.14 * face,
                        ll * frac * rng.uniform(0.93, 1.07),
                        w,
                        cfg.pick(0.32, 0.4),
                        0.12,
                        0.0,
                        0.08,
                        3.0,
                    ),
                    0.04,
                ));
            }
        }
        for j in 0..16 {
            // marginal coverts over the leading edge
            let s = 0.06 + 0.92 * j as f64 / 16.0;
            let (p, d, nn, _) = frame_at(s);
            let r = interp(s, &ARM[0], &ARM[1]);
            for [u, l] in [[0.62_f64, 1.05], [-0.25, 1.15]] {
                let o = (nn * face * (1.0 - u * u).sqrt() - d * u).unit();
                ops.push(add(
                    thunderbird::feather(cfg, p + o * (r + 0.02), d + o * 0.04, o, l, 0.5, 0.28, 0.05, 0.0, 0.0, 3.0),
                    0.05,
                ));
            }
        }
    }
    f.apply_ops(&ops);
}

/// A toe through pts that ends in a hooked talon.
fn toe(cfg: &Cfg, pts: &[V3], s: f64) -> impl Prim + 'static {
    limb(pts, &[linspace(0.42 * s, 0.36 * s, pts.len() - 1).collect::<Vec<_>>(), vec![cfg.pick(0.31, 0.45)]].concat(), 5)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1902;
    let diam = 25.0;
    let (rr, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-12.6, -12.6, hh - 0.6), v(12.6, 12.6, hh + 32.0), cfg.vox(cfg.pick(0.12, 0.126)));
    tree(cfg, &mut f, hh, seed + 2);
    // body, kept in its own field as the form that the feathers follow
    let (tail, chest) = (pp(0.1, 3.0, 11.0), pp(0.0, -0.3, 14.0));
    let ax = (chest - tail).unit();
    let bm = M3([v(1.0, 0.0, 0.0), ax.cross(v(1.0, 0.0, 0.0)), ax]);
    let hc = pp(0.5, -2.3, 20.0);
    let neck = vec![pp(0.0, -0.6, 14.6), pp(0.0, -1.6, 16.4), pp(0.1, -1.6, 18.2), hc + v(0.0, 0.35, -0.2)];
    let mut b = Field::new(v(-6.0, -6.0, hh + 7.0), v(6.0, 7.0, hh + 23.0), cfg.vox(0.15));
    let mut ops = vec![
        add(Ellipsoid((tail + chest) / 2.0, v(2.05, 2.0, 3.6), bm), 0.0),
        add(Ellipsoid(chest + v(0.0, -0.2, -0.3), v(2.15, 1.95, 2.2), bm), 0.8),
        add(Ellipsoid(tail + v(0.0, 0.3, 0.0), v(1.35, 1.05, 1.8), bm), 0.6),
        add(limb(&neck, &[1.75, 1.3, 0.98, 0.95], 6), 0.7),
    ];
    let legs = Pair([
        [pp(-1.1, 1.5, 11.6), pp(-1.7, -0.5, 10.6), pp(-1.3, 0.75, 9.0), pp(-1.2, 0.25, 8.0)],
        [pp(1.2, 1.0, 12.0), pp(2.3, -1.9, 11.7), pp(2.5, -2.0, 10.1), pp(2.6, -2.7, 9.3)],
    ]);
    for sx in [-1.0, 1.0] {
        let [hp, kn, an, _] = legs[sx];
        ops.push(add(limb(&[hp, (hp + kn) / 2.0, kn], &[1.45, 1.3, 0.92], 6), 0.5));
        ops.push(add(limb(&[kn, (kn + an) / 2.0, an], &[0.92, 0.68, 0.5], 6), 0.3));
    }
    for sx in [-1.0, 1.0] {
        let arm = spline(&W_P, 12).iter().map(|q| v(q[0] * sx, q[1], q[2] + hh)).collect::<Vec<_>>();
        ops.push(add(limb(&[pp(sx * 0.7, -1.2, 13.4), pp(sx * 1.4, -0.4, 14.3), arm[2]], &[1.2, 1.1, 0.95], 6), 0.6));
        ops.push(add(
            limb(&arm[..14], &linspace(0.0, 0.33, 14).map(|s| interp(s, &ARM[0], &ARM[1])).collect::<Vec<_>>(), 2),
            0.35,
        ));
    }
    b.apply_ops(&ops);
    f.apply_ops(&ops);
    // the train
    let root = tail + v(0.05, 0.9, -0.3);
    let t = cfg.pick(0.48, 0.58);
    for (j, [end, mid, r1, lift]) in [
        [-64.0_f64, 10.0_f64, 9.4_f64, 1.5_f64],
        [-33.0, 33.0, 10.0, 1.9],
        [-3.0, 54.0, 9.6, 1.5],
        [27.0, 75.0, 10.1, 1.9],
        [57.0, 97.0, 9.7, 1.5],
        [88.0, 121.0, 10.0, 1.8],
    ]
    .into_iter()
    .enumerate()
    {
        let ring = |a: f64, r: f64, z: f64| pp(r * a.to_radians().cos(), r * a.to_radians().sin(), z);
        let q1 = root + v(mid.to_radians().cos(), 1.1, 0.45).unit() * 2.3;
        let q = vec![
            root - v(0.0, 0.8, 0.0),
            q1,
            ring(mid, 7.6, 7.4),
            ring(mid + (end - mid) * 0.42, 9.4, 3.2),
            ring(mid + (end - mid) * 0.74, r1, 0.95),
            ring(end, r1 - 0.2, 1.0),
            ring(end - 11.0, r1 - 0.8 + 0.5 * (j % 2) as f64, lift + 0.3),
        ];
        f.add(
            plume(
                cfg,
                &q,
                |q| v(q[0], q[1], 7.0),
                &[[0.0, 0.5], [0.2, 0.66], [0.5, 0.88], [0.68, 1.0], [0.83, 1.5], [0.9, 1.3], [0.95, 0.8], [1.0, 0.36]],
                t,
                3.1,
                [0.2, 0.3],
                1.7,
                0.12,
            ),
            0.05,
        );
    }
    let down = v(0.05, 0.92, -0.25).unit();
    let up = v(1.0, 0.0, 0.0).cross(down).unit();
    for (rrr, n, ll, sp) in [(0.1, 7, 4.0, 60.0), (0.5, 6, 3.0, 50.0), (0.8, 5, 2.1, 42.0)] {
        // coverts over the root of the train
        for a in linspace(-sp, sp, n) {
            let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
            f.add(
                thunderbird::feather(
                    cfg,
                    tail + v(s * 0.9, 0.2, 0.0) + up * (0.55 + rrr * c),
                    down * c + v(s, 0.0, 0.0) + v(0.0, 0.0, -0.25 * s.abs()),
                    up + v(s * 0.7, 0.0, 0.0),
                    ll,
                    0.68,
                    cfg.pick(0.34, 0.45),
                    -0.35,
                    0.0,
                    0.09,
                    2.6,
                ),
                0.05,
            );
        }
    }
    for sx in [-1.0, 1.0] {
        wing(cfg, &mut f, sx, hh, &mut rng);
    }
    // contour feathers
    let mut shingle = |f: &mut Field,
                       a0: V3,
                       a1: V3,
                       rad: f64,
                       flow: V3,
                       pitch: f64,
                       ll: f64,
                       w: f64,
                       lift: f64,
                       skip: Option<&dyn Fn(V3) -> bool>,
                       t_max: f64| {
        let aa = (a1 - a0).unit();
        let u = aa.cross(if aa[2].abs() < 0.9 { v(0.31, 0.2, 0.93) } else { v(1.0, 0.0, 0.0) }).unit();
        let vv = aa.cross(u);
        let n = (((a1 - a0).len() / pitch) as usize).max(1);
        for i in 0..n + 1 {
            let o = a0 + (a1 - a0) * i as f64 / n as f64;
            let m = ((2.0 * PI * rad / (w * 1.55)) as usize).max(6);
            for j in 0..m {
                let an = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64 + rng.uniform(-0.1, 0.1)) / m as f64;
                let Some(tp) = b.surface_point(o, u * an.cos() + vv * an.sin(), t_max) else { continue };
                if skip.is_some_and(|skip| skip(tp)) {
                    continue;
                }
                let g = thunderbird::grad(&b, tp, 0.2);
                let fl = flow - g * flow.dot(g);
                if fl.len() > 0.2 {
                    f.add(
                        thunderbird::feather(
                            cfg,
                            tp - g * 0.15,
                            fl.unit() + g * 0.08,
                            g,
                            ll * rng.uniform(0.9, 1.12),
                            w,
                            0.27,
                            lift,
                            0.0,
                            0.0,
                            2.6,
                        ),
                        0.04,
                    );
                }
            }
        }
    };
    let wing_root = |q: V3| q[0].abs() > 2.5 && q[2] > hh + 12.5;
    shingle(&mut f, tail, chest + ax * 0.5, 2.1, -ax, 0.72, 1.4, 0.5, 0.12, Some(&wing_root), 3.4);
    let nk = spline(&neck, 3);
    for i in 1..nk.len() - 2 {
        let aa = (nk[i + 1] - nk[i]).unit();
        shingle(&mut f, nk[i], nk[i] + aa * 0.3, 1.25, -aa + v(0.0, 0.0, -0.25), 0.6, 1.6, 0.4, 0.22, Some(&wing_root), 3.4);
    }
    for sx in [-1.0, 1.0] {
        let [hp, kn, an, ft] = legs[sx];
        shingle(
            &mut f,
            hp,
            kn,
            1.25,
            (kn - hp).unit() + (an - kn).unit() * 0.7,
            0.72,
            1.3,
            0.46,
            0.12,
            Some(&|q: V3| q[0] * sx < 0.7),
            3.4,
        );
        shingle(&mut f, kn, kn + (an - kn) * 0.7, 0.85, (an - kn).unit(), 0.55, 1.2, 0.38, 0.18, None, 3.4);
        f.add(limb(&[an, (an + ft) / 2.0, ft], &[0.5, 0.44, 0.5], 6), 0.12);
        f.add(Sphere(ft, 0.56), 0.15);
    }
    // the right foot grips the bough; the left one has the apple
    let c = pp(-1.2, 0.3, 6.95);
    let ba = v(2.4, -1.0, 0.0).unit();
    let fwd = v(-ba[1], ba[0], 0.0) * -1.0;
    for (off, sg, spread) in [(-0.95, 1.0, -0.5), (0.0, 1.0, 0.0), (0.95, 1.0, 0.5), (0.05, -1.0, 0.0)] {
        let arc = if sg > 0.0 {
            vec![[0.35, 1.25], [0.95, 1.34], [1.5, 1.32], [2.05, 1.2]]
        } else {
            vec![[0.4, 1.25], [1.1, 1.3], [1.8, 1.15]]
        };
        f.add(
            toe(
                cfg,
                &[
                    vec![legs[-1.0][3]],
                    [0.5_f64, 0.9, 1.0, 1.0]
                        .into_iter()
                        .zip(arc)
                        .map(|(k, [a, r]): (f64, [f64; 2])| {
                            c + ba * (off * k + spread * k * 0.3) + fwd * sg * a.sin() * r + v(0.0, 0.0, a.cos() * r)
                        })
                        .collect::<Vec<_>>(),
                ]
                .concat(),
                1.0,
            ),
            0.1,
        );
    }
    let ac = pp(2.7, -3.3, 8.0);
    apple(cfg, &mut f, ac, 1.2, v(0.55, -0.75, 0.45), 0.45);
    let top = (legs[1.0][3] - ac).unit();
    let e1 = top.cross(v(0.3, 0.2, 1.0)).unit();
    let e2 = top.cross(e1);
    for a in [15.0_f64, 85.0, 155.0, 265.0] {
        let o = e1 * a.to_radians().cos() + e2 * a.to_radians().sin();
        f.add(
            toe(
                cfg,
                &[
                    vec![legs[1.0][3]],
                    [[0.45_f64, 1.36_f64], [1.0, 1.42], [1.5, 1.4], [2.0, 1.2]]
                        .into_iter()
                        .map(|[q, r]| ac + (top * q.cos() + o * q.sin()) * r)
                        .collect::<Vec<_>>(),
                ]
                .concat(),
                1.0,
            ),
            0.08,
        );
    }
    // head
    let hm = rot(8.0, 0.0, 26.0);
    let s = 0.62;
    let ll = |x: f64, y: f64, z: f64| hc + hm * (v(x, y, z) * s);
    // cere
    let mut h = vec![
        add(Ellipsoid(hc, v(1.95, 2.35, 1.9) * s, hm), 0.3),
        add(Ellipsoid(ll(0.0, -1.4, -0.2), v(1.35, 1.6, 1.35) * s, hm), 0.25),
        add(
            limb(
                &[ll(0.0, -1.8, 0.1), ll(0.0, -3.2, 0.25), ll(0.0, -4.4, -0.35), ll(0.0, -4.8, -1.5)],
                &[0.8, 0.68, 0.48, cfg.r_feature(0.26)],
                6,
            ),
            0.12,
        ),
        add(limb(&[ll(0.0, -1.4, -1.1), ll(0.0, -2.7, -1.75), ll(0.0, -3.6, -1.9)], &[0.6, 0.46, cfg.r_feature(0.32)], 6), 0.1),
        add(limb(&[ll(-0.9, -2.35, 0.3), ll(0.0, -2.5, 1.15), ll(0.9, -2.35, 0.3)], &vec![0.24; 3], 6), 0.1),
    ];
    for sx in [-1.0, 1.0] {
        h.push(sub(
            limb(&[ll(sx * 1.35, -1.7, -0.75), ll(sx * 0.95, -3.0, -0.95), ll(sx * 0.5, -4.1, -1.3)], &[0.13, 0.17, 0.15], 3),
            0.05,
        ));
        h.push(sub(Ellipsoid(ll(sx * 1.6, -1.15, 0.35), v(0.6, 0.85, 0.7) * s, hm), 0.1));
        h.push(add(Sphere(ll(sx * 1.22, -1.15, 0.33), 0.41), 0.02));
        h.push(add(
            limb(&[ll(sx * 0.8, -2.2, 0.85), ll(sx * 1.4, -1.3, 1.15), ll(sx * 1.7, -0.1, 1.0)], &[0.2, 0.27, 0.22], 6),
            0.06,
        ));
        h.push(sub(Sphere(ll(sx * 0.98, -2.75, 0.5), 0.13), 0.03));
    }
    f.apply_ops(&h);
    for (y, zs) in [(0.1, 6), (1.1, 7), (2.0, 7)] {
        // crown and cheeks
        for j in 0..zs + 1 {
            let a = (-120.0 + 240.0 * j as f64 / zs as f64).to_radians();
            let d = hm * v(a.sin(), 0.0, a.cos());
            if let Some(tp) = f.surface_point(ll(0.0, y, 0.0), d, 1.8) {
                f.add(
                    thunderbird::feather(
                        cfg,
                        tp - d * 0.13,
                        hm * v(0.0, 1.0, -0.2) + d * 0.1,
                        d,
                        1.2,
                        0.36,
                        0.26,
                        0.14,
                        0.0,
                        0.0,
                        2.5,
                    ),
                    0.04,
                );
            }
        }
    }
    for a in [-58.0_f64, -29.0, 0.0, 29.0, 58.0] {
        // crest: a fan of plumes that catch fire at the tip
        let d = v(a.to_radians().sin(), 0.0, a.to_radians().cos());
        let l = 5.0 - 0.018 * a.abs();
        let q = vec![
            ll(0.0, 0.0, 0.0) + hm * (d * 0.8 + v(0.0, 0.2, 0.0)),
            hc + hm * (d * l * 0.5 + v(0.0, 0.7, 0.0)),
            hc + hm * (d * l * 0.8 + v(0.0, 1.35, 0.0)),
            hc + hm * (d * l * 1.04 + v(0.35 * (a + 1.0).signum(), 1.4, 0.0)),
        ];
        f.add(
            plume(
                cfg,
                &q,
                |_| hm * v(0.0, -1.0, 0.3),
                &[[0.0, 0.4], [0.45, 0.4], [0.7, 0.86], [0.84, 0.7], [1.0, 0.32]],
                cfg.pick(0.44, 0.55),
                0.0,
                [0.55, 0.28],
                1.2,
                0.1,
            ),
            0.08,
        );
    }
    // the orchard floor
    basket(cfg, &mut f, pp(-4.6, -6.4, 0.1), 1.9, 2.5);
    for (x, y, r, tl) in
        [(-0.7, -7.6, 1.05, v(0.8, -0.4, 0.5)), (-8.9, -2.6, 1.0, v(-0.3, -0.8, 0.6)), (0.6, 5.2, 1.0, v(0.5, 0.2, 0.9))]
    {
        apple(cfg, &mut f, pp(x, y, r * 0.88), r, tl, 0.4);
    }
    // a swell of ground under the lost feather
    f.add(Ellipsoid(pp(0.6, -4.3, 0.1), v(0.8, 2.5, 0.55), rot(0.0, 0.0, -57.0)), 0.3);
    f.add(
        plume(
            cfg,
            &[pp(3.2, -2.3, 0.7), pp(1.8, -3.5, 0.8), pp(0.2, -4.6, 0.75), pp(-1.7, -5.1, 1.1)],
            |_| v(0.0, 0.0, 1.0),
            &[[0.0, 0.3], [0.2, 0.42], [0.5, 1.0], [0.75, 1.1], [0.9, 0.7], [1.0, 0.25]],
            cfg.pick(0.4, 0.55),
            1.9,
            [0.25, 0.4],
            1.1,
            0.1,
        ),
        0.05,
    );
    for [x, y] in [[-3.0, -2.4], [-9.3, 0.6], [-1.6, 8.6], [4.4, -3.3], [-6.9, -9.0], [-0.9, 2.2], [4.6, 3.0]] {
        // grass
        for j in 0..6 {
            let a = 2.0 * PI * (j as f64 + rng.uniform(-0.3, 0.3)) / 6.0;
            let d = v(a.cos(), a.sin(), 0.0);
            let l = rng.uniform(1.0, 1.7);
            f.add(
                limb(
                    &[pp(x, y, -0.2) + d * 0.15, pp(x, y, l * 0.6) + d * 0.4, pp(x, y, l) + d * rng.uniform(0.7, 1.0)],
                    &[0.46, 0.42, cfg.pick(0.34, 0.45)],
                    4,
                ),
                0.05,
            );
        }
    }
    for (x, y, a) in [(-2.7_f64, -9.4_f64, 30.0_f64), (0.4, -10.2, 160.0), (-9.6, -5.2, 70.0), (-2.4, 5.6, 200.0)] {
        // fallen leaves
        f.add(leaf(cfg, pp(x, y, 0.45), v(a.to_radians().cos(), a.to_radians().sin(), 0.12), v(0.0, 0.0, 1.0), 2.5, 0.95), 0.05);
    }
    if cfg.fdm {
        // round the knife edges that a 0.4 mm nozzle cannot draw, and thicken everything
        f.map(|_, d| d.clamp(-1.0, 1.0));
        f.blur(0.9);
        f.map(|_, d| d - 0.13);
    }
    f.floor(hh - 0.5);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (if p[2] < hh + 0.4 { r_top - 0.2 } else { rr - 0.1 })));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let head_top = hc[2] + 1.9 * s - hh;
    let mut out = textured_base(diam, Style::Earth, seed, cfg)?;
    for q in f.to_solid()?.decompose() {
        if q.bounding_box().is_some_and(|b| b.min()[2] < hh - 0.05) {
            out = out.union(&q);
        }
    }
    figure(out, &[("head_top", head_top)])
}
