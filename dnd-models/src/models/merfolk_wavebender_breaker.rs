//! Merfolk Wavebender (Breaker), Medium, 25 mm base: a merfolk mystic reared up on her coiled tail on a reef, calling the sea.
//! Her right hand is flung up and a breaker rises behind her at the gesture, curling over in foam claws; her left arm is
//! thrust out, palm first, and a waterspout twists up under it, ready to throw an enemy back.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::limbs::limb;
use crate::kits::monster;
use crate::kits::monster::num::{cumsum, interp3};
use crate::kits::parts::Slab;
use crate::kits::sea::hand;
use crate::kits::undead::spline;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{Ellipsoid, Field, Func, Op, Prim, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const ROCKS: [[f64; 6]; 4] = [
    [-0.6, 1.2, 4.6, 2.3, 0.0, 0.0],
    [4.6, 4.4, 2.4, 2.6, -6.0, 8.0],
    [-6.6, -2.2, 2.3, 1.5, 4.0, -6.0],
    [3.4, -5.2, 2.0, 1.3, 8.0, 5.0],
];
/// A rayed fin: rays from roots to tips, webbed; the web's free edge dips between the rays.
fn fin(roots: &[V3], tips: &[V3], r_ray: f64, r_web: f64, scallop: f64, k: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    for (i, (a, b)) in roots.iter().copied().zip(tips.iter().copied()).enumerate() {
        ops.push(add(limb(&[a, (a + b) / 2.0, b], &[r_ray * 1.25, r_ray * 1.05, r_ray], 2), k));
        if (i + 1) < roots.len() {
            let (a2, b2) = (roots[i + 1], tips[i + 1]);
            let m = (a + a2) / 2.0 * (1.0 - scallop) + (b + b2) / 2.0 * scallop;
            for t in [[a, a2, m], [a, m, a + (b - a) * 0.93], [a2, m, a2 + (b2 - a2) * 0.93]] {
                if (t[1] - t[0]).cross(t[2] - t[0]).len() > 0.001 {
                    ops.push(add(Slab(t, 2.0 * r_web), k));
                }
            }
        }
    }
    ops
}

fn sea(hh: f64, rr: f64, seed: u64) -> impl Prim {
    let (n1, n2) = (Noise2::new(2.8, seed), Noise2::new(0.95, seed + 1));
    let fn_ = move |p: V3| {
        let (xx, yy) = (p[0], p[1]);
        let s = (0.35 * xx - 0.94 * yy) / 3.0 + 0.35 * n1.at(xx, yy);
        let s = s - s.floor();
        let crest = (if s < 0.7 { (s / 0.7).powi(2) } else { (1.0 - s) / 0.3 }) * 0.85;
        let d = ROCKS.iter().map(|c| (xx - c[0]).hypot(yy - c[1]) - c[2]).fold(f64::MAX, f64::min);
        let foam = (-((d - 0.4) / 0.7).powi(2)).exp();
        let h = 0.3 + crest * (1.0 - 0.6 * foam) + foam * (0.5 + 0.5 * n2.at(xx * 1.3, yy * 1.3).abs()) + 0.1 * n2.at(xx, yy);
        let t = ((rr - 1.15 - xx.hypot(yy)) / 1.8).clamp(0.0, 1.0);
        let h = -0.12 + (h + 0.12) * t * t * (3.0 - 2.0 * t);
        (p[2] - hh - h) * 0.7
    };
    Func(fn_, v(-rr, -rr, hh - 0.6), v(rr, rr, hh + 2.4))
}

/// The wave: strands side by side on an arc behind her, highest behind the raised hand, each curling over. They
/// run down to ripples at both ends, sway, and vary in width, and a sheet of water behind fills between them.
fn breaker(cfg: &Cfg, f: &mut Field, pp: impl Fn(f64, f64, f64) -> V3, rng: &mut Rng) {
    let n = 21;
    let mut crest = Vec::new();
    for i in 0..n {
        let q = i as f64 / (n as f64 - 1.0);
        let a = (8.0 + 172.0 * q).to_radians(); // from her left, round the back, to her right
        let out = v(a.cos(), a.sin(), 0.0);
        let side = v(-a.sin(), a.cos(), 0.0);
        let env = (-((q - 0.66) / 0.33).abs().powf(2.4)).exp();
        let hgt = 1.3 + 21.3 * env + rng.uniform(-0.7, 0.7) * env;
        let o = pp(0.0, 0.0, 0.0);
        let lean = side * (0.05 * hgt);
        let sway = side * (0.35 * (1.7 * i as f64).sin());
        let c = 0.125 * hgt + 0.2; // size of the curl
        let pts = vec![
            o + out * 9.9 + v(0.0, 0.0, -0.4),
            o + out * 10.15 + lean * 0.3 + sway + v(0.0, 0.0, hgt * 0.35),
            o + out * 9.95 + lean * 0.7 - sway + v(0.0, 0.0, hgt * 0.7),
            o + out * (9.6 - 0.3 * c) + lean + v(0.0, 0.0, hgt * 0.92),
            o + out * (9.4 - 1.1 * c) + lean + v(0.0, 0.0, hgt),
            o + out * (9.2 - 1.8 * c) + lean + v(0.0, 0.0, hgt - 0.35 * c),
            o + out * (9.3 - 2.05 * c) + lean + v(0.0, 0.0, hgt - 0.9 * c),
        ];
        let w = [0.98, 0.72, 0.86, 0.66][i % 4] * (0.6 + hgt / 16.0).min(1.0);
        let lift = 0.25 * (i % 2) as f64; // alternate strands stand a little proud
        let pts = pts.iter().copied().enumerate().map(|(j, p)| p + out * lift * (j as f64).min(1.0)).collect::<Vec<_>>();
        f.add(limb(&pts, &[w * 1.25, w * 1.1, w * 1.05, w, w * 0.95, (w * 0.8).max(0.55), cfg.pick(0.42, 0.55)], 6), 0.3);
        crest.push(pts[..5].iter().copied().map(|p| p - out * 0.35).collect::<Vec<_>>());
        if hgt > 5.0 {
            // foam claws off the crest
            for (t, l) in [(4, 1.35), (5, 1.15)] {
                for s in if t == 5 { vec![-1.0, 1.0] } else { vec![if i % 2 == 1 { 1.0 } else { -1.0 }] } {
                    let p = pts[t];
                    let d = (-out * 0.8 + side * s * 0.75 + v(0.0, 0.0, if t == 4 { 0.6 } else { -0.1 })).unit();
                    let e = p + d * l * rng.uniform(0.8, 1.2);
                    f.add(limb(&[p, e, e - out * 0.5 + v(0.0, 0.0, -0.5)], &[0.58, 0.47, cfg.pick(0.36, 0.54)], 4), 0.18);
                }
            }
            if i % 3 == 0 {
                // spray sunk into the back of the crest
                f.add(Sphere(pts[3] + out * 0.6 + v(0.0, 0.0, 0.4), 0.5), 0.12);
            }
        }
    }
    for w in crest.windows(2) {
        let (u, vv) = (&w[0], &w[1]);
        for j in 0..4 {
            for t in [[u[j], vv[j], vv[j + 1]], [u[j], vv[j + 1], u[j + 1]]] {
                f.add(Slab(t, 2.0 * cfg.pick(0.42, 0.55)), 0.15);
            }
        }
    }
}

/// Waterspout: strands of unequal width and pitch round a swaying core, wide where it leaves the sea, narrow at the
/// waist and opening into a splash at the head.
fn spout(cfg: &Cfg, f: &mut Field, path: &[V3], rng: &mut Rng) {
    let cc = spline(path, 10);
    let n = cc.len();
    let tt = linspace(0.0, 1.0, n).collect::<Vec<_>>();
    let rad = tt.iter().copied().map(|t| 0.62 + 0.85 * (1.0 - t).powf(2.2) + 0.75 * t.powi(3)).collect::<Vec<_>>();
    f.add(limb(&cc, &rad.iter().copied().map(|q| q * 0.98).collect::<Vec<_>>(), 1), 0.35);
    for (j, [r, turns, t0, t1]) in
        [[0.62, 1.5, 0.0, 1.0], [0.46, 1.75, 0.0, 0.94], [0.55, 1.45, 0.0, 1.0], [0.42, 1.7, 0.08, 1.0], [0.5, 1.6, 0.0, 0.9]]
            .into_iter()
            .enumerate()
    {
        let (mut pts, k0, k1) = (Vec::new(), (t0 * (n as f64 - 1.0)) as usize, (t1 * (n as f64 - 1.0)) as usize);
        for i in k0..k1 + 1 {
            let a = 2.0 * PI * (turns * tt[i].powf(0.8) + j as f64 / 5.0) + 0.3 * (6.0 * tt[i] + j as f64).sin();
            pts.push(cc[i] + v(a.cos(), a.sin(), 0.0) * rad[i] * 0.95);
        }
        let o = (pts[pts.len() - 1] - cc[k1]).unit();
        let l = rng.uniform(0.8, 1.2);
        let end = pts[pts.len() - 1];
        pts.push(end + o * 0.7 * l + v(0.0, 0.0, 0.75));
        pts.push(end + o * 1.45 * l + v(0.0, 0.0, 0.9));
        pts.push(end + o * 1.8 * l + v(0.0, 0.0, 0.2));
        let m = pts.len();
        f.add(
            limb(
                &pts,
                &[[vec![r * 1.15], vec![r; m - 4]].concat(), vec![r * 0.95, cfg.pick(0.42, 0.55), cfg.pick(0.36, 0.54)]].concat(),
                2,
            ),
            0.22,
        );
    }
    f.sub(Ellipsoid(cc[cc.len() - 1] + v(0.0, 0.0, 1.15), v(1.05, 1.05, 1.5), M3::ID), 0.3); // hollow of the splash
    for i in 0..8 {
        // splash thrown up round the foot
        let a = 2.0 * PI * i as f64 / 8.0 + rng.uniform(-0.2, 0.2);
        let d = v(a.cos(), a.sin(), 0.0);
        let q = cc[0] + d * 1.5;
        let far = q + d * 0.9;
        if far[0].hypot(far[1]) < 10.6 {
            f.add(
                limb(&[q, q + d * 0.6 + v(0.0, 0.0, 1.0), q + d * 1.1 + v(0.0, 0.0, 1.25)], &[0.7, 0.5, cfg.pick(0.36, 0.54)], 4),
                0.25,
            );
        }
    }
}

fn head(cfg: &Cfg, g: &mut Field, hc: V3, mm: M3) {
    let ll = |x: f64, y: f64, z: f64| hc + mm * v(x, y, z);
    let ee = |q: V3, r: V3| Ellipsoid(ll(q[0], q[1], q[2]), r, mm);
    let mut ops = vec![
        add(ee(v(0.0, 0.2, 0.4), v(1.28, 1.45, 1.32)), 0.0),
        add(ee(v(0.0, -0.5, -0.3), v(1.02, 1.0, 1.3)), 0.3),
        add(ee(v(0.0, -0.92, -1.42), v(0.46, 0.42, 0.34)), 0.35),
    ];
    for sx in [-1.0, 1.0] {
        // upper lid stern brow
        ops.push(add(ee(v(sx * 0.64, -1.02, -0.42), v(0.42, 0.4, 0.34)), 0.25));
        ops.push(sub(ee(v(sx * 0.5, -1.62, 0.06), v(0.43, 0.32, 0.25)), 0.12));
        ops.push(add(ee(v(sx * 0.5, -1.15, 0.05), v(0.33, 0.26, 0.22)), 0.02));
        ops.push(add(
            limb(&[ll(sx * 0.16, -1.42, 0.1), ll(sx * 0.5, -1.47, 0.25), ll(sx * 0.9, -1.2, 0.12)], &[0.09, 0.1, 0.08], 4),
            0.03,
        ));
        ops.push(add(
            limb(&[ll(sx * 0.15, -1.5, 0.3), ll(sx * 0.52, -1.47, 0.5), ll(sx * 0.98, -1.1, 0.6)], &[0.14, 0.14, 0.1], 6),
            0.07,
        ));
    }
    ops.push(add(limb(&[ll(0.0, -1.4, 0.35), ll(0.0, -1.62, -0.05), ll(0.0, -1.84, -0.4)], &[0.15, 0.17, 0.2], 6), 0.1));
    ops.push(add(ee(v(-0.18, -1.6, -0.46), v(0.16, 0.2, 0.13)), 0.06));
    ops.push(add(ee(v(0.18, -1.6, -0.46), v(0.16, 0.2, 0.13)), 0.06));
    ops.push(add(ee(v(0.0, -1.36, -0.88), v(0.44, 0.26, 0.15)), 0.06));
    ops.push(add(ee(v(0.0, -1.32, -1.1), v(0.36, 0.27, 0.16)), 0.05));
    ops.push(sub(limb(&[ll(-0.45, -1.52, -1.0), ll(0.0, -1.68, -0.98), ll(0.45, -1.52, -1.0)], &[0.05, 0.07, 0.05], 4), 0.02));
    // hair: a cap, and locks swept back and to her left by the wind
    ops.push(add(ee(v(0.0, 0.45, 0.55), v(1.36, 1.36, 1.3)), 0.05));
    let r = cfg.pick(0.36, 0.5);
    let n = cfg.pick(11.0, 8.0);
    for i in 0..n as usize {
        let u = -1.0 + 2.0 * i as f64 / (n - 1.0);
        let a = u * 1.75; // round the head from temple to temple over the back
        let (x0, y0) = (1.32 * a.sin(), 0.4 + 1.3 * a.cos());
        let mut q = vec![
            ll(x0 * 0.35, -0.7 + 0.5 * y0, 1.75),
            ll(x0 * 0.85, y0 * 0.7 - 0.1, 1.35),
            ll(x0 * 1.1, y0 * 1.05, 0.3),
            ll(x0 * 1.1, y0 * 1.1 + 0.1, -0.9),
        ];
        let s0 = q[q.len() - 1];
        for m in 1..6 {
            let t = m as f64 / 5.0;
            q.push(
                s0 + v(
                    2.2 * t * t + 0.4 * (5.0 * t + i as f64 * 0.8).sin() - 0.55 * u * t,
                    0.75 * t + 1.2 * t * t + 0.25 * (4.0 * t + i as f64).cos(),
                    -4.6 * t + 1.9 * t.powi(3) + 0.25 * (i as f64 * 2.1).sin() * t,
                ),
            );
        }
        ops.push(add(limb(&q, &[r * 0.9, r, r * 1.15, r * 1.2, r * 1.25, r * 1.2, r * 1.1, r, cfg.r_feature(0.34)], 5), 0.07));
    }
    let c0 = ll(0.0, 1.1, -0.6);
    ops.push(add(
        limb(&[c0, c0 + v(0.2, 0.7, -1.6), c0 + v(0.9, 1.3, -2.8), c0 + v(2.0, 1.9, -3.2)], &[1.0, 0.95, 0.75, 0.5], 6),
        0.15,
    ));
    // fin ears
    for sx in [-1.0, 1.0] {
        let roots = (0..4).map(|i| ll(sx * 1.15, -0.1 + 0.1 * i as f64, 0.35 - 0.25 * i as f64)).collect::<Vec<_>>();
        let tips = [v(0.55, 0.3, 1.75), v(1.15, 0.55, 0.95), v(1.15, 0.65, 0.0), v(0.5, 0.5, -0.8)]
            .into_iter()
            .map(|d| ll(sx * (1.7 + d[0]), d[1], d[2]))
            .collect::<Vec<_>>();
        ops.extend(fin(&roots, &tips, cfg.pick(0.32, 0.5), cfg.pick(0.3, 0.5), 0.72, 0.05));
    }
    // crown of coral
    let band = linspace(-1.9, 1.9, 13).map(|a| ll(1.5 * a.sin(), 0.3 - 1.46 * a.cos(), 1.0 + 0.1 * a.cos())).collect::<Vec<_>>();
    ops.push(add(limb(&band, &vec![cfg.pick(0.3, 0.36); 13], 3), 0.03));
    let rr = cfg.pick(0.32, 0.5);
    for [a, h] in [[-1.25_f64, 1.5_f64], [-0.62, 2.1], [0.62, 2.1], [1.25, 1.5]] {
        let p = ll(1.46 * a.sin(), 0.3 - 1.42 * a.cos(), 1.05);
        let d = mm * v(0.45 * a.sin(), -0.12, 1.0).unit();
        let sd = mm * v(a.cos(), a.sin(), 0.0);
        ops.push(add(limb(&[p, p + d * h * 0.55 + sd * 0.12, p + d * h], &[0.42, rr * 1.1, rr], 4), 0.05));
        for &[t, s] in cfg.choose(&[[0.42, 1.0], [0.62, -1.0]][..], &[[0.5, if a > 0.0 { 1.0 } else { -1.0 }]][..]) {
            let b = p + d * h * t;
            ops.push(add(limb(&[b, b + sd * s * 0.55 + d * 0.3, b + sd * s * 0.65 + d * 0.8], &[rr, rr, rr], 3), 0.05));
        }
    }
    let p = ll(0.0, -1.16, 1.15);
    ops.push(add(limb(&[p, p + mm * v(0.0, -0.05, 0.75)], &[0.42, 0.4], 2), 0.05));
    ops.push(add(Sphere(p + mm * v(0.0, -0.05, 1.05), 0.52), 0.03));
    g.apply_ops(&ops);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1143;
    let diam = 25.0;
    let (rr, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-12.6, -12.6, hh - 0.6), v(12.6, 12.6, hh + 28.0), cfg.vox(cfg.pick(0.142, 0.142)));
    for (i, [x, y, r, h, lx, ly]) in ROCKS.into_iter().enumerate() {
        f.add(
            monster::thunderbird::shard(
                &[x, y],
                hh,
                r,
                h,
                &[lx, ly],
                seed + (7 * i) as u64,
                5 + i % 3,
                if i == 0 { 0.06 } else { 0.25 },
            ),
            0.08,
        );
    }
    f.add(sea(hh, rr, seed + 90), 0.12);
    breaker(cfg, &mut f, &pp, &mut rng);
    // tail
    let way = vec![
        pp(0.0, 0.2, 14.2),
        pp(0.0, -0.5, 11.6),
        pp(0.5, -0.9, 8.6),
        pp(1.9, 0.0, 5.6),
        pp(2.0, 2.9, 3.9),
        pp(-1.4, 4.6, 3.5),
        pp(-4.9, 2.7, 3.3),
        pp(-6.3, -1.0, 3.0),
        pp(-6.2, -4.4, 3.4),
        pp(-6.4, -6.4, 5.4),
        pp(-6.8, -6.9, 7.6),
    ];
    let tt = spline(&way, 8);
    let tr = linspace(0.0, 1.0, tt.len())
        .map(|t| {
            interp(t, &linspace(0.0, 1.0, 11).collect::<Vec<_>>(), &[1.95, 2.3, 2.3, 2.15, 2.0, 1.8, 1.55, 1.3, 1.05, 0.82, 0.7])
        })
        .collect::<Vec<_>>();
    let mut b = Field::new(v(-9.5, -9.5, hh - 0.4), v(6.0, 8.0, hh + 16.5), cfg.vox(0.15));
    for q in (0..tt.len() - 1).step_by(16) {
        let e = (q + 16).min(tt.len() - 1);
        b.add(limb(&tt[q..e + 1], &tr[q..e + 1], 1), 0.05);
        f.add(limb(&tt[q..e + 1], &tr[q..e + 1], 1), 0.05);
    }
    let seglen = [vec![0.0], cumsum(&tt.windows(2).map(|w| (w[1] - w[0]).len()).collect::<Vec<_>>())].concat();
    let at = |s: f64| interp3(s, &seglen, &tt);
    let (mut s, mut row) = (0.9, 0);
    let mut ref_ = v(1.0, 0.0, 0.0);
    let total = seglen[seglen.len() - 1];
    let mut frames = Vec::new();
    while s < total - 0.5 {
        let (c, d) = (at(s), (at((s + 0.3).min(total)) - at(s - 0.3)).unit());
        ref_ = (ref_ - d * ref_.dot(d)).unit();
        let vv = d.cross(ref_);
        let r = interp(s, &seglen, &tr);
        frames.push((s, c, d, r));
        let w = (0.36 * r + 0.06).max(0.5);
        let m = ((2.0 * PI * r / (1.62 * w)).round_ties_even() as usize).max(6);
        for j in 0..m {
            let an = 2.0 * PI * (j as f64 + 0.5 * (row % 2) as f64) / m as f64;
            let nr = ref_ * an.cos() + vv * an.sin();
            let y = d * 0.97 + nr * 0.25; // tilted, so each scale's tip stands over the next row
            let y = y.unit();
            let z = (nr - y * nr.dot(y)).unit();
            f.add(Ellipsoid(c + nr * (r + 0.02), v(w, w * 1.12, cfg.pick(0.3, 0.34)), M3([y.cross(z), y, z])), 0.04);
        }
        s += w * 1.15;
        row += 1;
    }
    // dorsal fin along the outside of the coil
    let (mut roots, mut tips) = (Vec::new(), Vec::new());
    for u in linspace(0.4, 0.74, 9) {
        let (c, d) = (at(u * total), (at(u * total + 0.3) - at(u * total - 0.3)).unit());
        let r = interp(u * total, &seglen, &tr);
        let o = v(c[0] + 1.6, c[1] - 0.6, 0.0);
        let nr = (o.unit() * 0.35 + v(0.0, 0.0, 1.0)).unit();
        let nr = (nr - d * nr.dot(d)).unit();
        roots.push(c + nr * r * 0.8);
        tips.push(c + nr * (r + 1.7 * (PI * (u - 0.34) / 0.46).sin()) + d * 0.8);
    }
    f.apply_ops(&fin(&roots, &tips, cfg.pick(0.33, 0.52), cfg.pick(0.31, 0.5), 0.8, 0.05));
    // fins at the hips
    for sx in [-1.0, 1.0] {
        let o = pp(sx * 1.9, 0.3, 12.6);
        let roots = (0..5).map(|i| o + v(0.0, 0.25 * i as f64, -0.45 * i as f64)).collect::<Vec<_>>();
        let tips = [v(2.3, 0.7, 0.3), v(2.9, 1.2, -1.0), v(2.8, 1.6, -2.4), v(2.1, 1.8, -3.6), v(1.1, 1.7, -4.4)]
            .into_iter()
            .map(|V3([x, y, z])| o + v(sx * x, y, z))
            .collect::<Vec<_>>();
        f.apply_ops(&fin(&roots, &tips, cfg.pick(0.34, 0.52), cfg.pick(0.32, 0.5), 0.8, 0.05));
    }
    // fluke: two rayed lobes
    let e = tt[tt.len() - 1];
    let up = (tt[tt.len() - 1] - tt[tt.len() - 4]).unit();
    let ac = v(0.9, -0.42, 0.0).unit();
    for sg in [-1.0, 1.0] {
        let (mut roots, mut tips) = (Vec::new(), Vec::new());
        for (j, [an, l]) in [[8.0_f64, 2.1_f64], [24.0, 3.3], [39.0, 4.5], [54.0, 5.0], [70.0, 4.4]].into_iter().enumerate() {
            let an = an.to_radians();
            roots.push(e - up * 0.1 + ac * sg * 0.09 * j as f64);
            tips.push(e + (up * an.cos() + ac * sg * an.sin()) * l + v(0.2, 0.42, 0.0) * (l / 5.0).powi(2) * 1.6);
        }
        f.apply_ops(&fin(&roots, &tips, cfg.pick(0.36, 0.52), cfg.pick(0.33, 0.5), 0.86, 0.05));
    }
    f.add(Ellipsoid(e, v(0.95, 0.8, 0.9), M3::ID), 0.2);
    // upper body, in a finer field
    let mut g = Field::new(v(-8.0, -9.4, hh + 12.6), v(8.6, 6.0, hh + 29.0), cfg.vox(cfg.pick(0.096, 0.105)));
    let dz = 3.2;
    let mut ops = vec![
        add(
            limb(
                &[pp(0.0, 0.2, 13.2), pp(0.0, 0.0, 14.8), pp(0.0, -0.15, 16.2), pp(0.0, -0.3, 17.3), pp(0.0, -0.1, 18.8)],
                &[2.0, 1.62, 1.28, 1.5, 1.35],
                6,
            ),
            0.0,
        ),
        add(Ellipsoid(pp(0.0, -0.25, 14.9 + dz), v(1.85, 1.3, 1.5), M3::ID), 0.5),
        add(limb(&[pp(-1.9, 0.05, 19.35), pp(0.0, 0.05, 19.6), pp(1.9, 0.05, 19.1)], &[0.8, 0.82, 0.8], 6), 0.5),
        sub(limb(&[pp(0.0, -1.62, 14.6), pp(0.0, -1.5, 16.4)], &[0.12, 0.1], 3), 0.35),
        sub(Sphere(pp(0.0, -1.62, 14.9), 0.17), 0.12),
        sub(limb(&[pp(0.0, 1.55, 14.6), pp(0.0, 1.35, 16.5), pp(0.0, 1.35, 18.6)], &[0.14, 0.14, 0.1], 3), 0.35),
    ];
    for sx in [-1.0, 1.0] {
        // scallop shells
        let c = pp(sx * 0.88, -1.12, 17.75);
        let nr = v(sx * 0.42, -1.0, 0.08).unit();
        let x = v(0.0, 0.0, 1.0).cross(nr).unit();
        let z = nr.cross(x);
        ops.push(add(Ellipsoid(c, v(0.95, 0.98, 0.78), M3([x, z, nr])), 0.12));
        for an in cfg
            .choose(&[-66.0, -40.0, -14.0, 14.0, 40.0, 66.0][..], &[-52.0, -18.0, 18.0, 52.0][..])
            .into_iter()
            .map(|a| f64::to_radians(*a))
            .collect::<Vec<_>>()
        {
            // ribs
            let q = [0.1, 0.6, 1.0, 1.3]
                .into_iter()
                .map(|t| {
                    c + (x * an.sin() * t + z * (an.cos() * t - 0.55))
                        + nr * (0.78
                            * (1.0 - (t * an.sin() / 0.95).powi(2) - ((t * an.cos() - 0.55) / 0.98).powi(2)).max(0.05).sqrt())
                })
                .collect::<Vec<_>>();
            ops.push(add(limb(&q, &[0.12, 0.17, 0.2, 0.2], 3), 0.03));
        }
    }
    ops.push(add(
        limb(
            &linspace(0.75, 2.0 * PI - 0.75, 13).map(|a| pp(1.7 * a.sin(), -0.15 - 1.25 * a.cos(), 17.25)).collect::<Vec<_>>(),
            &vec![0.24; 13],
            2,
        ),
        0.05,
    ));
    let hc = pp(0.1, -0.7, 22.5);
    let hm = rot(4.0, -4.0, 14.0);
    ops.push(add(limb(&[pp(0.0, 0.05, 19.3), pp(0.0, -0.15, 20.3), hc + v(0.0, 0.25, -0.6)], &[0.85, 0.74, 0.8], 6), 0.25));
    for i in 0..11 {
        // pearls
        let a = (-115.0 + 23.0 * i as f64).to_radians();
        ops.push(add(Sphere(pp(1.02 * a.sin(), -0.15 - 1.0 * a.cos(), 20.0 - 0.55 * a.cos()), cfg.r_feature(0.36)), 0.04));
    }
    ops.push(add(Sphere(pp(0.0, -1.35, 18.95), 0.46), 0.05));
    // girdle over the join of skin and scales: a twisted kelp cord, hung with shells and pearls
    let ring = |t: f64, k: f64| pp(k * 2.3 * t.sin(), -0.02 - k * 2.4 * t.cos(), 13.95 - 0.1 * t.cos());
    for j in [0.0, 1.0] {
        let pts = linspace(0.0, 2.0 * PI, 73)
            .map(|t| ring(t, 1.0 + 0.07 * (9.0 * t + j * PI).cos()) + v(0.0, 0.0, 0.2 * (9.0 * t + j * PI).sin()))
            .collect::<Vec<_>>();
        ops.push(add(limb(&pts, &[0.33, 0.33], 1), 0.08));
    }
    for i in 0..10 {
        let t = 2.0 * PI * i as f64 / 10.0;
        let q = ring(t, 1.09) - v(0.0, 0.0, 0.55);
        let o = v(t.sin(), -t.cos(), 0.0).unit();
        if i % 2 == 0 {
            let x = v(0.0, 0.0, 1.0).cross(o);
            ops.push(add(Ellipsoid(q - v(0.0, 0.0, 0.15), v(0.62, 0.68, 0.42), M3([x, v(0.0, 0.0, 1.0), o])), 0.05));
            for an in [-0.5_f64, 0.0, 0.5] {
                ops.push(add(
                    limb(
                        &[q + v(0.0, 0.0, 0.35) + o * 0.3, q + x * an.sin() * 0.8 - v(0.0, 0.0, an.cos() * 0.75) + o * 0.15],
                        &[0.12, 0.2],
                        3,
                    ),
                    0.03,
                ));
            }
        } else {
            ops.push(add(Sphere(q, cfg.r_feature(0.38)), 0.05));
        }
    }
    let arm_r = [pp(-2.1, 0.0, 19.2), pp(-4.7, -0.5, 20.6), pp(-5.3, -1.3, 24.2)];
    let arm_l = [pp(2.1, 0.0, 18.95), pp(4.0, -1.4, 16.9), pp(4.5, -4.7, 17.9)];
    for (sx, [sh, el, wr]) in [(-1.0, arm_r), (1.0, arm_l)] {
        let a = (wr - el).unit();
        ops.push(add(limb(&[sh, (sh + el) / 2.0 + v(0.0, -0.1, 0.05), el], &[0.9, 0.72, 0.52], 6), 0.2));
        ops.push(add(limb(&[el, el + (wr - el) * 0.3, el + (wr - el) * 0.7, wr], &[0.52, 0.68, 0.48, 0.42], 6), 0.12));
        let ua = (el - sh).unit();
        for (c, d, rad) in [(sh + (el - sh) * 0.5, ua, 0.74), (el + (wr - el) * 0.86, a, 0.5)] {
            // armlet, bracelet
            let e1 = d.cross(if d[2].abs() < 0.8 { v(0.2, 0.3, 1.0) } else { v(1.0, 0.2, 0.0) }).unit();
            let e2 = d.cross(e1);
            ops.push(add(
                limb(
                    &linspace(0.0, 2.0 * PI, 13).map(|t| c + (e1 * t.cos() + e2 * t.sin()) * rad).collect::<Vec<_>>(),
                    &vec![0.22; 13],
                    2,
                ),
                0.03,
            ));
        }
        let o = (if sx < 0.0 { v(sx * 0.9, 0.5, 0.0) } else { v(0.55, 0.3, -0.8) }).unit(); // forearm fin
        let o = (o - a * o.dot(a)).unit();
        let roots = [0.08, 0.28, 0.48, 0.68].into_iter().map(|t| el + (wr - el) * t + o * 0.3).collect::<Vec<_>>();
        let tips = [[0.0, 1.7], [0.2, 2.0], [0.45, 1.7], [0.68, 1.15]]
            .into_iter()
            .map(|[t, l]| el + (wr - el) * t + o * l - a * 0.75)
            .collect::<Vec<_>>();
        ops.extend(fin(&roots, &tips, cfg.pick(0.32, 0.5), cfg.pick(0.3, 0.5), 0.78, 0.05));
    }
    hand(cfg, &mut ops, arm_r[2], v(-0.05, -0.1, 1.0), v(0.45, -0.9, 0.1), v(1.0, 0.0, 0.0), 0.4, cfg.pick(1.25, 1.5), 0.95);
    hand(cfg, &mut ops, arm_l[2], v(0.1, -0.35, 1.0), v(0.1, -1.0, -0.3), v(-1.0, 0.0, 0.0), 0.15, cfg.pick(1.2, 1.5), 0.95);
    g.apply_ops(&ops);
    head(cfg, &mut g, hc, hm);
    let head_top = hc[2] + 1.8 - hh;
    // the waterspout, up to just under the outstretched hand
    spout(
        cfg,
        &mut f,
        &[pp(6.6, -5.6, 0.3), pp(6.9, -5.9, 4.0), pp(5.7, -6.3, 8.2), pp(5.5, -5.6, 11.6), pp(4.8, -5.5, 14.4)],
        &mut rng,
    );
    // shore life
    let mut ops = Vec::new();
    let c0 = pp(1.0, -9.2, 0.75);
    for j in 0..5 {
        let a = 2.0 * PI * j as f64 / 5.0 + 0.3;
        let d = v(a.cos(), a.sin(), 0.0);
        ops.push(add(limb(&[c0 + v(0.0, 0.0, 0.1), c0 + d * 0.9, c0 + d * 1.7 - v(0.0, 0.0, 0.2)], &[0.6, 0.5, 0.36], 3), 0.12));
    }
    let sp = pp(-1.9, -6.7, 0.9); // spiral shell
    let ax = v(-0.9, -0.25, 0.3).unit();
    let e1 = ax.cross(v(0.0, 0.0, 1.0)).unit();
    let e2 = ax.cross(e1);
    let q = linspace(0.0, 1.0, 41)
        .map(|t| sp + ax * 2.9 * t + (e1 * (4.0 * 2.0 * PI * t).cos() + e2 * (4.0 * 2.0 * PI * t).sin()) * 0.62 * (1.0 - t))
        .collect::<Vec<_>>();
    ops.push(add(limb(&q, &[0.72, 0.52, 0.42, 0.34], 1), 0.03));
    f.apply_ops(&ops);
    for i in 0..16 {
        // barnacles on the rock
        let a = 2.0 * PI * i as f64 / 16.0 + rng.uniform(-0.15, 0.15);
        let d = v(a.cos(), a.sin(), 0.0);
        if let Some(tp) = f.surface_point(pp(-0.6, 1.2, rng.uniform(1.0, 1.9)), d, 5.4) {
            if tp[0].hypot(tp[1]) < 8.4 {
                f.add(limb(&[tp - d * 0.2, tp + d * 0.3], &[0.52, 0.4], 2), 0.04);
                f.sub(Sphere(tp + d * 0.68, 0.24), 0.03);
            }
        }
    }
    if cfg.fdm {
        for (q, sigma, grow) in [(&mut f, 0.8, 0.1), (&mut g, 0.5, 0.05)] {
            q.map(|_, d| d.clamp(-1.0, 1.0));
            q.blur(sigma);
            q.map(|_, d| d - grow);
        }
    }
    f.floor(hh - 0.5);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (if p[2] < hh + 0.4 { r_top - 0.2 } else { rr - 0.1 })));
    for q in [&mut f, &mut g] {
        q.fill_voids();
        q.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    }
    let m = f.to_solid()?.union(&g.to_solid()?);
    let mut out = bevel_base(diam, cfg);
    for q in m.decompose() {
        if q.bounding_box().is_some_and(|b| b.min()[2] < hh - 0.05) {
            out = out.union(&q);
        }
    }
    figure(out, &[("head_top", head_top)])
}
