//! Qilin, Large, 50 mm base: the auspicious beast of Chinese legend, which appears when a sage is born and is so
//! gentle that it walks on clouds rather than bend a blade of grass. It steps out of a bank of cloud over a meadow, one
//! fore hoof raised, head turned, beside the jade book it brought to the house of Confucius.
use crate::Built;
use crate::Cfg;
use crate::Manifold;
use crate::Result;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::V3;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::smoothstep;
use crate::geom::v;
use crate::kits::common;
use crate::kits::monster::loft::Loft;
use crate::kits::monster::loft::cord;
use crate::kits::monster::loft::curve;
use crate::kits::monster::loft::curve3;
use crate::kits::monster::loft::muscle;
use crate::kits::monster::loft::row;
use crate::kits::monster::num::Cells;
use crate::kits::monster::num::arclen;
use crate::kits::monster::num::gradient;
use crate::kits::sculpt::averaged;
use crate::mesh::no_specks;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Prim;
use crate::sdf::Sphere;
use crate::sdf::smax;
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
/// cloud bank: center and radii
const BANK: (f64, f64, f64, f64) = (0.0, 2.6, 6.6, 12.2);
/// its height above the base top
const CLOUD: f64 = 1.9;
/// level of the planted hooves
const SOLE: f64 = 3.3;

/// A point given above the base top.
type Above<'a> = &'a dyn Fn(f64, f64, f64) -> V3;

/// A lock of hair: a flat blade from p0 leaving along d0 and falling toward `bend`, l long, w its half width
/// near the root. `side` is the direction it is broad in.
#[allow(clippy::too_many_arguments)]
fn lock(cfg: &Cfg, p0: V3, d0: V3, l: f64, w: f64, side: V3, bend: V3, t: f64, n: usize, wob: f64) -> Loft {
    let (d0, bend, side) = (d0.unit(), bend.unit(), side.unit());
    let t = t.max(cfg.pick(0.4, 0.5));
    let tip = cfg.pick(0.29, 0.5);
    let rows = linspace(0.0, 1.0, 8)
        .map(|u| {
            let p = p0 + (d0 * (u - 0.45 * u * u) + bend * (0.6 * u * u)) * l + side * (l * wob * (2.0 * PI * u * 0.95).sin());
            let prof = if u < 0.35 { 0.72 + 0.8 * u } else { 1.0 - ((u - 0.35) / 0.65).powf(2.1) };
            let hw = tip.max(w * prof);
            row(p, tip.max(t * (1.0 - 0.45 * u * u)), hw, hw)
        })
        .collect::<Vec<_>>();
    Loft::new(&rows, Some(side), n).blade(cfg.pick(0.17, 0.0))
}

/// Pastern, dewclaws and a cloven hoof from the fetlock to the middle of the sole at `toe`.
fn cloven(cfg: &Cfg, f: &mut Field, fet: V3, toe: V3, flat: bool) {
    let r = 1.12;
    let ax = (toe - fet).unit();
    let side = (v(1.0, 0.0, 0.0) - ax * ax[0]).unit();
    let mut fwd = side.cross(ax);
    if fwd[1] > 0.0 {
        fwd = -fwd;
    }
    let n = if flat { v(0.0, 0.0, 1.0) } else { -ax }; // normal of the flat sole
    f.add(Cone(fet, fet + (toe - fet) * 0.6, 0.8, 0.85), 0.3);
    let c = fet + (toe - fet) * 0.5;
    let l = (toe - c).len();
    let horn = move |p: V3| {
        let d = p - c;
        let (t, s, w) = (d.dot(ax), d.dot(side), d.dot(fwd));
        let q = (t / l).clamp(0.0, 1.2);
        let gap = (0.02 + 0.3 * q + 0.1 * w.clamp(0.0, 2.0)).clamp(0.0, 0.5); // the cleft, wider toward the toes
        let a = s.abs() - gap - 0.62;
        let wall = ((a / 0.62).powi(2) + ((w - 0.38 * q) / (r * (0.66 + 0.5 * q))).powi(2)).sqrt() - 1.0;
        let sole = -(p - toe).dot(n);
        smax(smax(wall * 0.55, sole, 0.25), -t - 0.15, 0.5)
    };
    let m = V3::splat(2.4);
    f.add(Func(horn, c.min(toe) - m, c.max(toe) + m), 0.08);
    f.add(Ellipsoid(c - ax * 0.05, v(1.12, 1.0, 0.72), M3([side, fwd, ax])), 0.25); // coronet
    for s in [-1.0, 1.0] {
        // dewclaws
        let p = fet - fwd * 0.72 + side * 0.42 * s;
        f.add(Cone(p, p - fwd * 0.45 + ax * 0.75, 0.42, cfg.pick(0.3, 0.45)), 0.1);
    }
}

/// A cloud's curled head: a low dome round `axis`, coiled like a rope from the rim to an eye in the middle.
#[allow(clippy::too_many_arguments)]
fn volute(cfg: &Cfg, c: V3, axis: V3, r_: f64, hand: f64, turn: f64, depth: f64, pitch: Option<f64>) -> impl Prim + 'static {
    let w = axis.unit();
    let u = v(0.3, 0.9, 0.1).cross(w).unit();
    let o = w.cross(u);
    let pitch = pitch.unwrap_or_else(|| (r_ / 2.3).max(cfg.pick(0.95, 1.25)));
    let groove = cfg.pick(0.42, 0.36);
    let coil = move |p: V3| {
        let d = p - c;
        let (a, b, e) = (d.dot(u), d.dot(o), d.dot(w));
        let r = (a * a + b * b).sqrt();
        let ph = r / pitch - hand * (b.atan2(a) + turn) / (2.0 * PI);
        let fr = (ph - ph.round_ties_even()).abs() * 2.0; // 1 in the middle of the rope, 0 in the groove
        let mut rope = (1.0 - (1.0 - fr).powi(2)).clamp(0.0, 1.0).sqrt();
        if r < 0.42 * pitch {
            rope = 1.0;
        }
        let k = ((r / r_).powi(2) + (e / (r_ * depth)).powi(2)).sqrt();
        let s = (k - 1.0) * r_ * depth;
        let g = groove * (1.0 - rope) * (e / 0.4).clamp(0.0, 1.0);
        (s + g) * 0.72
    };
    Func(coil, c - V3::splat(r_ * 1.05), c + V3::splat(r_ * 1.05))
}

fn n_rows(a: V3) -> V3 {
    a / (a.len() + 1e-9)
}

/// Fish scales over the skin of f, and plates down the throat and belly. spine: dense centerline from the rump to
/// the poll; rad: radius there; up: the dorsal direction there.
fn scales(cfg: &Cfg, f: &mut Field, spine: &[V3], rad: &[f64], up: &[V3], hh: f64, seed: u64) {
    let mut rng = Rng::new(seed);
    let verts = f.triangles().0.chunks(3).map(|q| v(f64::from(q[0]), f64::from(q[1]), f64::from(q[2]))).collect::<Vec<_>>();
    let tt = gradient(spine).into_iter().map(n_rows).collect::<Vec<_>>();
    let tree = Cells::new(spine, 1.0);
    let arc = arclen(spine);
    // belly weight, limb weight and scale weight at the point p, with the nearest spine sample
    let frame = |p: V3| {
        let [(i, r)] = tree.nearest(p);
        let dl = p - spine[i];
        let down = -dl.dot(up[i]) / (r + 1e-6);
        let z = p[2] - hh;
        let mut belly = smoothstep(0.80, 0.86, down)
            * smoothstep(1.75, 1.5, r / rad[i])
            * if p[1] < -8.0 { 1.0 } else { smoothstep(3.0, 2.3, dl[0].abs()) };
        belly *= if p[1] > 6.5 { 0.0 } else { 1.0 };
        let limb = smoothstep(15.0, 11.5, z);
        let mut w = smoothstep(8.6, 10.4, z);
        if p[1] < -8.6 && z < 15.4 && p[0] > 1.6 {
            w *= smoothstep(-10.8, -8.8, p[1]); // raised fore leg
        }
        (belly, limb, w, i)
    };

    let (mut pts, mut near_spine, mut lm) = (Vec::new(), Vec::new(), Vec::new());
    for &p in &verts {
        let (b, limb, w, i) = frame(p);
        if w > 0.25 && b < 0.6 {
            pts.push(p);
            near_spine.push(i);
            lm.push(limb);
        }
    }
    let last = arc[arc.len() - 1];
    let pitch = near_spine
        .iter()
        .zip(&lm)
        .map(|(&i, &m)| cfg.pick(1.28, 1.6) * (1.0 - 0.18 * m) * (1.0 - 0.2 * smoothstep(0.62, 0.95, arc[i] / last)))
        .collect::<Vec<_>>();
    let kd = Cells::new(&pts, 0.6);
    let mut free = vec![true; pts.len()];
    let mut take = Vec::new();
    for j in rng.permutation(pts.len()) {
        if free[j] {
            take.push(j);
            let reach = 0.86 * pitch[j];
            for (k, &p) in pts.iter().enumerate() {
                if (p - pts[j]).dot(p - pts[j]) <= reach * reach {
                    free[k] = false;
                }
            }
        }
    }
    let mut cc = take;
    for _ in 0..30 {
        // push the centers apart until they pack evenly
        let q = cc.iter().map(|&i| pts[i]).collect::<Vec<_>>();
        let among = Cells::new(&q, 1.3);
        cc = q
            .iter()
            .zip(&cc)
            .map(|(&p, &at)| {
                let r = pitch[at];
                let mut push = V3::splat(0.0);
                for &(k, d) in &among.nearest::<8>(p)[1..] {
                    let e = (p - q[k]) / d.max(1e-6);
                    push = push + e * (1.25 * r - d).max(0.0);
                }
                let [(k, _)] = kd.nearest(p + push * 0.32);
                k
            })
            .collect();
    }
    cc.sort_unstable();
    cc.dedup();
    let c = cc.iter().map(|&i| pts[i]).collect::<Vec<_>>();
    let r = cc.iter().map(|&i| pitch[i]).collect::<Vec<_>>();
    let n = c.iter().map(|&p| n_rows(V3(M3::ID.0.map(|e| f.sample(p + e * 0.4) - f.sample(p - e * 0.4))))).collect::<Vec<_>>();
    let fl = cc
        .iter()
        .zip(&n)
        .map(|(&i, &n)| {
            let fl = -tt[near_spine[i]] * (1.0 - lm[i]) + v(0.0, 0.3, -1.0) * lm[i];
            n_rows(fl - n * fl.dot(n))
        })
        .collect::<Vec<_>>();
    let sd = n.iter().zip(&fl).map(|(n, &fl)| n.cross(fl)).collect::<Vec<_>>();
    let among = Cells::new(&c, 1.3);
    let amp = cfg.pick(0.34, 0.3);
    let plate_pitch = cfg.pick(1.35, 1.7);
    f.map(|q, d| {
        if !(d > -0.25 && d < 0.6) {
            return d;
        }
        let (b, _, w, i) = frame(q);
        let mut hgt: f64 = 0.0;
        for (m, _) in among.nearest::<9>(q) {
            let o = q - c[m];
            let (s, t) = (o.dot(fl[m]) / (0.92 * r[m]), o.dot(sd[m]) / (0.66 * r[m]));
            let out = (t.powi(2) + s.max(0.0).powi(2)).sqrt();
            let mut a = amp * (0.25 + 0.75 * ((s + 0.9) / 1.75).clamp(0.0, 1.0)) - 0.09 * t * t;
            a *= smoothstep(1.04, 0.86, out) * f64::from(s > -1.1);
            hgt = hgt.max(a);
        }
        // belly plates: overlapping, the free edge toward the tail
        let pl = (arc[i] + (q - spine[i]).dot(tt[i])) / plate_pitch;
        let saw = 1.0 - (pl - pl.floor());
        let plate = amp * (0.15 + 0.85 * saw * smoothstep(1.0, 0.9, saw));
        d - (hgt * w * (1.0 - b) + plate * b)
    });
}

/// A plume: n tongues of fire from o along d, fanned out in the plane of d and side, the middle ones longest.
#[allow(clippy::too_many_arguments)]
fn flames(cfg: &Cfg, f: &mut Field, o: V3, d: V3, side: V3, rng: &mut Rng, n: usize, l: f64, w: f64, bend: V3) {
    let (spread, k) = (0.5, 0.16);
    let (d, side) = (d.unit(), side.unit());
    let half = (n as f64 - 1.0) / 2.0;
    for i in 0..n {
        let a = (i as f64 - half) / half.max(1.0);
        let e = (d + side * a * spread).unit();
        let len = l * (1.05 - 0.4 * a.abs()) * rng.uniform(0.9, 1.1);
        let across = e.cross(side.cross(d)) + V3::splat(1e-6);
        let wob = 0.13 * if i % 2 != 0 { 1.0 } else { -1.0 };
        f.add(lock(cfg, o + side * a * w * 0.9, e, len, w, across, (bend + side * a * 0.5).unit(), 0.34, 11, wob), k);
    }
}

/// Dragon's head in the frame L (x its left, -y toward the muzzle, z up).
fn head(cfg: &Cfg, f: &mut Field, l: Local) {
    let p = |q: V3| l.p(q);
    let up = l.r.0[2];
    let at = |y: f64, z: f64, w: f64, a: f64, b: f64| row(p(v(0.0, y, z)), w * l.s, a * l.s, b * l.s);
    f.add(
        Loft::new(
            &[
                at(1.4, -0.3, 1.5, 1.6, 1.7),
                at(-0.6, 0.2, 2.05, 1.7, 1.7),
                at(-2.6, 0.2, 2.0, 1.35, 1.35),
                at(-4.4, 0.0, 1.62, 0.95, 0.85),
                at(-6.0, 0.05, 1.55, 0.9, 0.8),
                at(-7.4, 0.1, 1.4, 0.8, 0.8),
            ],
            Some(up),
            18,
        ),
        0.7,
    );
    // lower jaw, dropped open
    f.add(
        Loft::new(
            &[
                at(0.0, -1.7, 1.45, 1.1, 1.0),
                at(-1.8, -2.5, 1.5, 0.75, 0.85),
                at(-3.8, -3.35, 1.25, 0.5, 0.75),
                at(-5.4, -3.9, 1.12, 0.45, 0.7),
                at(-6.5, -4.1, 0.9, 0.4, 0.6),
            ],
            Some(up),
            16,
        ),
        0.5,
    );
    f.sub(l.ell(v(0.0, -4.6, -2.95), v(0.72, 2.3, 0.42), rot(22.0, 0.0, 0.0)), 0.2); // trough of the jaw
    // tongue: lying in the jaw, tip curled up out of the mouth
    let tongue = [
        (v(0.0, -2.0, -2.0), 0.7, 0.42),
        (v(0.0, -4.0, -2.75), 0.72, 0.36),
        (v(0.0, -5.8, -3.2), 0.68, 0.33),
        (v(0.1, -7.2, -3.1), 0.55, 0.32),
        (v(0.2, -7.9, -2.4), 0.36, 0.32),
    ]
    .map(|(q, a, b)| row(p(q), a * l.s, b * l.s, b * l.s));
    f.add(Loft::new(&tongue, Some(up), 14), 0.1);
    for sx in [-1.0, 1.0] {
        let flip = |q: V3| p(v(sx * q[0], q[1], q[2]));
        // lips: a rolled edge along each jaw, meeting at the corner
        let lip = [
            v(1.75, -1.7, -1.35),
            v(1.72, -2.8, -0.85),
            v(1.6, -4.2, -0.62),
            v(1.62, -5.6, -0.72),
            v(1.42, -7.0, -0.62),
            v(0.75, -8.0, -0.4),
            v(0.0, -8.15, -0.35),
        ];
        let lip = curve3(&lip, 14).into_iter().map(flip).collect::<Vec<_>>();
        f.add(cord(&lip, &[0.34 * l.s; 14]), 0.18);
        let low = [
            v(1.75, -1.7, -1.45),
            v(1.6, -2.6, -2.25),
            v(1.32, -4.0, -2.95),
            v(1.15, -5.4, -3.5),
            v(0.8, -6.7, -3.75),
            v(0.0, -7.05, -3.8),
        ];
        let low = curve3(&low, 13).into_iter().map(flip).collect::<Vec<_>>();
        f.add(cord(&low, &[0.3 * l.s; 13]), 0.16);
        // fangs and cheek teeth
        let t = cfg.pick(0.24, 0.4);
        f.add(l.cone(v(sx * 1.2, -6.7, -0.7), v(sx * 1.25, -6.95, -2.25), 0.42, t), 0.05);
        f.add(l.cone(v(sx * 0.92, -5.95, -3.55), v(sx * 1.05, -6.0, -2.2), 0.38, t), 0.05);
        for &y in cfg.choose::<&[f64]>(&[-2.9, -3.7, -4.5, -5.3], &[-3.2, -4.6]) {
            f.add(l.cone(v(sx * 1.42, y, -0.7), v(sx * 1.38, y - 0.05, -1.38), 0.34, t * 0.9), 0.04);
            f.add(
                l.cone(
                    v(sx * (1.42 + 0.07 * (y + 2.9)), y - 0.3, -2.62 + 0.38 * (y + 3.2)),
                    v(sx * (1.38 + 0.07 * (y + 2.9)), y - 0.35, -2.0 + 0.38 * (y + 3.2)),
                    0.32,
                    t * 0.9,
                ),
                0.04,
            );
        }
        f.add(l.cone(v(sx * 0.42, -7.75, -0.5), v(sx * 0.42, -7.85, -1.15), 0.32, t), 0.04);
        // nose: broad bulb with flared, curled nostrils; snarl wrinkles behind it
        f.add(l.ball(v(sx * 0.62, -7.3, 0.95), v(0.85, 0.95, 0.72)), 0.3);
        let nostril = [(0.75, -8.05, 0.75), (1.35, -7.85, 1.0), (1.75, -7.2, 1.1), (1.7, -6.5, 0.75), (1.35, -6.3, 0.3)]
            .map(|(x, y, z)| p(v(sx * x, y, z)));
        f.add(cord(&nostril, &[0.28, 0.36, 0.38, 0.34, 0.24].map(|r| r * l.s)), 0.14);
        f.sub(l.ball(v(sx * 1.2, -7.5, 0.62), v(0.42, 0.42, 0.3)), 0.08);
        for j in 0..3 {
            let j = j as f64;
            let y = -5.5 + 0.78 * j;
            let wrinkle = [(0.15, 0.0, 1.0 + 0.12 * j), (0.8, -0.15, 0.85 + 0.14 * j), (1.45, 0.25, 0.35 + 0.1 * j)]
                .map(|(x, dy, z)| p(v(sx * x, y + dy, z)));
            f.add(cord(&wrinkle, &[0.2 * l.s, 0.27 * l.s, 0.17 * l.s]), 0.22);
        }
        // eye: a bulging ball under a heavy lid, slit pupil
        let e = v(sx * 1.55, -2.95, 0.95);
        f.sub(l.ball(e + v(sx * 0.25, -0.1, 0.0), v(0.75, 1.05, 0.9)), 0.3);
        f.add(l.sphere(e, 0.82), 0.0);
        let a = v(sx * 0.85, -0.5, 0.15).unit();
        let vv = (v(0.0, 0.0, 1.0) - a * a[2]).unit();
        let h = a.cross(vv);
        for (q0, q1, b) in [(185.0, 355.0, 0.22)] {
            let lid = linspace(q0, q1, 9)
                .map(f64::to_radians)
                .map(|q| p(e + a * 0.3 + (h * 1.12 * q.cos() + vv * 0.86 * q.sin()) * 0.84))
                .collect::<Vec<_>>();
            f.add(cord(&lid, &[b * l.s; 9]), 0.14);
        }
        f.sub(l.cone(e + a * 0.92 - vv * 0.3, e + a * 0.92 + vv * 0.1, 0.2, 0.2), 0.06);
        // upper lid, slanting down to the nose
        let (c, m) = (p(e), l.r * (vv * 0.95 + a * 0.12 + v(-sx * 0.1, 0.42, 0.0)).unit());
        let (r, cut) = (1.0 * l.s, 0.2 * l.s);
        let lid = move |q: V3| {
            let d = q - c;
            (d.len() - r).max(cut - d.dot(m))
        };
        f.add(Func(lid, c - V3::splat(1.2), c + V3::splat(1.2)), 0.08);
        // brow: a ridge breaking into three flames
        f.add(l.cone(v(sx * 0.7, -4.0, 1.2), v(sx * 1.9, -1.7, 1.95), 0.42, 0.5), 0.25);
        for (j, (dx, dz, ln)) in [(0.35, 0.75, 2.7), (0.75, 0.42, 3.1), (1.0, 0.05, 2.6)].into_iter().enumerate() {
            let j = j as f64;
            let d = v(sx * dx, 0.85, dz);
            let o = p(v(sx * (1.5 + 0.22 * j), -2.1 + 0.25 * j, 1.95 - 0.35 * j));
            let (across, bend) = (l.r * d.cross(v(sx * 1.0, 0.0, 0.3)), l.r * v(sx * 0.2, 0.7, 0.9));
            f.add(lock(cfg, o, l.r * d, ln * l.s, 0.62, across, bend, 0.36, 11, 0.12), 0.12);
        }
        // ear, laid back and out below the antler
        let (b, tip) = (v(sx * 1.75, 0.2, 0.75), v(sx * 4.6, 2.6, 1.6));
        let (ax, op) = ((tip - b).unit(), v(sx * 0.3, -1.0, 0.1).unit());
        let op = (op - ax * op.dot(ax)).unit();
        let (wd, ln) = (ax.cross(op), (tip - b).len());
        let th = cfg.pick(0.42, 0.58);
        let ear = linspace(0.0, 1.0, 5)
            .zip([0.6, 1.0, 1.05, 0.7, cfg.pick(0.3, 0.55)])
            .map(|(q, w)| row(p(b + ax * ln * q), th, w, w))
            .collect::<Vec<_>>();
        f.add(Loft::new(&ear, Some(l.r * wd), 14).blade(0.0), 0.15);
        let cup = linspace(0.12, 0.82, 4)
            .zip([0.4, 0.6, 0.55, 0.3])
            .map(|(q, w)| row(p(b + ax * ln * q + op * (th + 0.2)), 0.36, w, w))
            .collect::<Vec<_>>();
        f.sub(Loft::new(&cup, Some(l.r * wd), 10).blade(0.0), 0.12);
        // cheek mane: spiral curls, each with a tongue of hair trailing back
        for (j, (y, z, r, hd)) in
            [(-0.15, -0.55, 1.3, 1.0), (0.35, -2.75, 1.25, -1.0), (-1.7, -3.75, 1.0, -1.0)].into_iter().enumerate()
        {
            let x = [2.1, 1.85, 1.3][j];
            let jf = j as f64;
            let c = p(v(sx * x, y, z));
            let axis = l.r * v(sx * 1.0, -0.12, -0.12 * jf);
            f.add(volute(cfg, c, axis, r * l.s * 1.1, hd * sx, 1.0 + jf, 0.62, Some(cfg.pick(0.66, 1.0))), 0.06);
            for m in 0..2 {
                let mf = m as f64;
                let d = v(sx * 0.45, 0.9, -0.25 - 0.4 * jf + 0.5 * mf);
                let o = p(v(sx * (x - 0.3), y + 0.4, z - 0.3 + 0.5 * mf));
                let (across, bend) = (l.r * d.cross(v(sx * 1.0, 0.0, 0.0)), l.r * v(sx * 0.3, 0.7, -0.25 + 0.5 * mf));
                let wob = 0.13 * if m != 0 { 1.0 } else { -1.0 };
                f.add(lock(cfg, o, l.r * d, (3.8 - 0.3 * jf) * l.s, 0.72, across, bend, 0.34, 11, wob), 0.12);
            }
        }
        // whisker: from beside the nose, out and back in a long S
        let wk = curve3(
            &[
                v(sx * 1.35, -6.7, -0.2),
                v(sx * 2.7, -7.2, -0.7),
                v(sx * 3.8, -6.3, -1.6),
                v(sx * 4.4, -4.6, -2.3),
                v(sx * 4.8, -2.7, -2.3),
                v(sx * 5.3, -0.9, -1.6),
                v(sx * 6.0, 0.7, -1.0),
                v(sx * 6.9, 1.9, -1.2),
            ],
            24,
        );
        let wk = wk.into_iter().map(p).collect::<Vec<_>>();
        f.add(cord(&wk, &linspace(cfg.pick(0.5, 0.62), cfg.pick(0.35, 0.52), 24).collect::<Vec<_>>()), 0.12);
        // antler: beam swept back and out, three tines and a forked top
        let beam = curve(
            &[
                [sx * 0.95, -0.4, 1.4, 0.72],
                [sx * 1.5, 0.5, 3.3, 0.62],
                [sx * 2.6, 1.8, 4.6, 0.56],
                [sx * 3.5, 2.3, 6.1, 0.5],
                [sx * 3.6, 1.8, 7.6, cfg.pick(0.36, 0.5)],
            ],
            17,
        );
        let line = beam.iter().map(|q| p(v(q[0], q[1], q[2]))).collect::<Vec<_>>();
        f.add(cord(&line, &beam.iter().map(|q| q[3] * l.s).collect::<Vec<_>>()), 0.15);
        let burr = linspace(0.0, 2.0 * PI, 11)
            .map(|q| p(v(sx * 0.95 + 0.72 * q.cos(), -0.35 + 0.72 * q.sin(), 1.72)))
            .collect::<Vec<_>>();
        f.add(cord(&burr, &[0.3; 11]), 0.08); // burr
        for (j, d, ln) in [(3, v(0.1, -1.0, 0.55), 2.6), (8, v(0.75, 0.1, 0.9), 2.4), (11, v(-0.35, 0.95, 0.75), 2.5)] {
            let o = v(beam[j][0], beam[j][1], beam[j][2]);
            let d = v(sx * d[0], d[1], d[2]).unit();
            let (mid, end) = (o + d * ln * 0.55, o + d * ln + v(0.0, 0.0, 0.7));
            let tine = curve(
                &[[o[0], o[1], o[2], 0.48], [mid[0], mid[1], mid[2], 0.42], [end[0], end[1], end[2], cfg.pick(0.32, 0.5)]],
                6,
            );
            let line = tine.iter().map(|q| p(v(q[0], q[1], q[2]))).collect::<Vec<_>>();
            f.add(cord(&line, &tine.iter().map(|q| q[3] * l.s).collect::<Vec<_>>()), 0.18);
        }
    }
    f.add(l.cone(v(0.0, -1.0, 1.7), v(0.0, -6.2, 0.9), 0.5, 0.34), 0.35); // ridge of the nose
    f.add(l.sphere(v(0.0, -2.4, 1.85), 0.62), 0.2); // pearl on the brow
    for i in 0..7 {
        // beard
        let a = (i - 3) as f64;
        let o = p(v(0.24 * a, -6.2 + 0.32 * a.abs(), -4.45 + 0.05 * a.abs()));
        let bend = l.r * v(0.12 * a, -0.35 + 0.25 * (i % 2) as f64, -1.0);
        let wob = 0.09 * if i % 2 != 0 { 1.0 } else { -1.0 };
        let len = (5.4 - 0.75 * a.abs()) * l.s;
        f.add(lock(cfg, o, l.r * v(0.1 * a, 0.15, -1.0), len, 0.62, l.r.0[0], bend, 0.36, 11, wob), 0.12);
    }
}

/// Meadow and the floor of the cloud bank as one height field above the base top.
#[derive(Clone)]
struct Land {
    rr: f64,
    n1: Noise2,
    n2: Noise2,
    n3: Noise2,
}

impl Land {
    fn new(r_top: f64, seed: u64) -> Land {
        Land { rr: r_top - 0.25, n1: Noise2::new(4.6, seed), n2: Noise2::new(1.3, seed + 1), n3: Noise2::new(0.6, seed + 2) }
    }
    fn bank(&self, x: f64, y: f64) -> f64 {
        (((x - BANK.0) / BANK.2).powi(2) + ((y - BANK.1) / BANK.3).powi(2)).sqrt()
    }
    fn top(&self, x: f64, y: f64) -> f64 {
        let (q, r) = (self.bank(x, y), x.hypot(y));
        let mut h = 0.55 + 0.25 * self.n1.at(x, y) + 0.14 * self.n2.at(x, y) + 0.06 * self.n3.at(x, y);
        let w = smoothstep(1.12, 0.96, q);
        h = h * (1.0 - w) + (CLOUD + 0.12 * self.n1.at(x, y)) * w;
        let w = smoothstep(self.rr + 0.1, self.rr - 1.6, r).powf(0.6);
        h * w - 0.15 * (1.0 - w) // just under the base top at the rim
    }
}

/// Ruyi clouds round the edge of the bank, their streamers sweeping out over the meadow.
fn clouds(cfg: &Cfg, f: &mut Field, vv: Above, land: &Land) {
    for (x, y, r, hd) in [
        (0.2, 0.6, 3.3, 1.0),
        (-0.6, 6.2, 2.7, -1.0),
        (3.6, 3.6, 2.4, -1.0),
        (-3.9, 2.6, 2.5, 1.0),
        (0.6, -4.6, 2.5, -1.0),
        (3.9, -1.6, 2.3, 1.0),
        (-0.2, 11.0, 2.4, 1.0),
        (4.0, -6.4, 2.6, 1.0),
    ] {
        f.add(volute(cfg, vv(x, y, CLOUD - 0.55), v(0.05 * x, 0.02 * y, 1.0), r, hd, x + y, 0.55, None), 0.1);
    }
    let n = 13;
    for i in 0..n {
        let a = 2.0 * PI * i as f64 / n as f64 + 0.12;
        let e = v(a.cos(), a.sin(), 0.0);
        let big = i % 2 == 0;
        let r = if big { 3.7 } else { 2.8 };
        let p = vv(BANK.0 + e[0] * (BANK.2 + 0.5), BANK.1 + e[1] * (BANK.3 + 0.3), if big { 1.6 } else { 1.0 });
        let hd = if i % 4 < 2 { 1.0 } else { -1.0 };
        f.add(volute(cfg, p, e * 0.85 + v(0.0, 0.0, 0.7), r, hd, a, 0.66, None), 0.12);
        if big {
            // a smaller head budding from its shoulder
            let s = e.cross(v(0.0, 0.0, 1.0)) * hd;
            let bud = p + s * 2.8 + e * 1.1 + v(0.0, 0.0, -0.5);
            f.add(volute(cfg, bud, e * 0.8 + s * 0.4 + v(0.0, 0.0, 0.6), 1.95, -hd, a + 1.0, 0.62, None), 0.08);
        }
    }
    // streamers: parallel ropes that leave the bank and taper out along the ground, each ending in a curl
    for (x, y, a0, da, ln, hd) in [
        (6.6, -5.5, -0.25, 1.15, 10.5, 1.0),
        (-6.0, -6.0, 3.5, -1.0, 10.0, -1.0),
        (7.4, 9.5, 0.3, 1.1, 10.0, 1.0),
        (-7.4, 8.5, 2.9, -1.1, 10.5, -1.0),
    ] {
        for j in 0..3 {
            let off = j as f64 - 1.0;
            let mut pts = Vec::new();
            let mut q = (x + 0.85 * off * -f64::sin(a0), y + 0.85 * off * f64::cos(a0));
            let (m, lj) = (10, ln * (1.0 - 0.17 * off.abs()));
            let mut a = a0;
            for k in 0..m {
                a = a0 + da * (k as f64 / (m as f64 - 1.0)).powf(1.3);
                pts.push(q);
                q = (q.0 + lj / m as f64 * a.cos(), q.1 + lj / m as f64 * a.sin());
            }
            let t = linspace(0.0, 1.0, m).collect::<Vec<_>>();
            let line = pts
                .iter()
                .zip(&t)
                .map(|(&(px, py), &u)| vv(px, py, land.top(px, py) + 0.28 + 0.75 * (1.0 - u).powi(2)))
                .collect::<Vec<_>>();
            f.add(cord(&line, &t.iter().map(|u| 0.82 - 0.36 * u).collect::<Vec<_>>()), 0.08);
            if j == 1 {
                let (px, py) = pts[m - 1];
                let axis = v(0.12 * px / 20.0, 0.12 * py / 20.0, 1.0);
                f.add(volute(cfg, vv(px, py, land.top(px, py) + 0.25), axis, 1.75, hd, a, 0.7, None), 0.08);
            }
        }
    }
}

/// Lingzhi, the mushroom of immortality: kidney-shaped caps with growth rings on lacquered stalks.
fn lingzhi(cfg: &Cfg, f: &mut Field, vv: Above, land: &Land, x: f64, y: f64, caps: &[(f64, f64, f64, f64, f64)]) {
    for &(dx, dy, z, r, a) in caps {
        let p0 = vv(x + 0.3 * dx, y + 0.3 * dy, land.top(x, y) - 0.2);
        let c = vv(x + dx, y + dy, z);
        f.add(cord(&[p0, (p0 + c) / 2.0 + v(0.3, -0.25, 0.0), c], &[0.62, 0.52, 0.58]), 0.15);
        let u = (a.cos(), a.sin());
        let under = cfg.pick(0.35, 0.5);
        let cap = move |p: V3| {
            let aa = (p[0] - c[0]) * u.0 + (p[1] - c[1]) * u.1;
            let bb = -(p[0] - c[0]) * u.1 + (p[1] - c[1]) * u.0;
            let cc = p[2] - c[2] - 0.12 * aa;
            let q = (aa * aa + bb * bb).sqrt();
            let th = bb.atan2(-aa);
            let rr = r * (1.0 - 0.42 * (-(th / 0.5).powi(2)).exp()); // notch at the stalk
            let t = q / rr;
            let top = 0.75 * (1.0 - t * t).clamp(0.0, 1.0).sqrt() + 0.09 * (q * 2.0 * PI / 0.85).cos();
            ((q - rr) * 0.8).max(cc - top).max(-cc - under) * 0.75
        };
        f.add(Func(cap, c - v(r * 1.1, r * 1.1, 1.0), c + v(r * 1.1, r * 1.1, 1.3)), 0.05);
    }
}

/// The jade book: slips laced side by side, one end still rolled up.
fn book(cfg: &Cfg, f: &mut Field, vv: Above, land: &Land, x: f64, y: f64, ang: f64) {
    let m = rot(0.0, 0.0, ang);
    let z = land.top(x, y) + 0.45;
    let (n, w) = (8, cfg.pick(1.0, 1.15));
    let nf = n as f64;
    for i in 0..n {
        let c = vv(x, y, z + if i % 2 != 0 { 0.12 } else { 0.0 }) + m * v((i as f64 - nf / 2.0) * w, 0.0, 0.0);
        f.add(Cuboid(c, v(w * 0.47, 3.1, 0.42), 0.15, m), 0.03);
        if !cfg.fdm {
            // characters down each slip
            for yy in common::arange(-1.35, 1.6, 0.68) {
                let p = c + m * v(0.0, yy, 0.44);
                let long = if (i + (yy * 3.0) as i32) % 2 != 0 { 0.11 } else { 0.2 };
                f.sub(Cuboid(p, v(0.2, long, 0.14), 0.05, m), 0.03);
            }
        }
    }
    let c = vv(x, y, z + 0.95) + m * v((nf / 2.0 + 0.35) * w, 0.0, 0.0);
    for a in linspace(-0.6, 4.4 * PI, 15) {
        // the roll: slips on a spiral
        let r = 1.35 - 0.055 * a;
        let p = c + m * v(-r * a.sin(), 0.0, -r * a.cos());
        f.add(Cuboid(p, v(0.46, 3.1, 0.34), 0.12, m * rot(0.0, a.to_degrees(), 0.0)), 0.05);
    }
    f.add(Cone(c - m * v(0.0, 2.9, 0.0), c + m * v(0.0, 2.9, 0.0), 0.7, 0.7), 0.0);
    for yy in [-2.1, 2.1] {
        // lacing
        let a = vv(x, y, z + 0.5) + m * v(-(nf / 2.0 + 0.3) * w, yy, 0.0);
        let lace = [a, a + m * v(nf * w * 0.5, 0.0, 0.08), a + m * v(nf * w * 0.96, 0.0, 0.0)];
        f.add(cord(&lace, &[cfg.pick(0.27, 0.4); 3]), 0.06);
        let wrap = linspace(-0.6, 3.4, 9).map(|b| c + m * v(1.42 * b.cos(), yy, 1.42 * b.sin())).collect::<Vec<_>>();
        f.add(cord(&wrap, &[cfg.pick(0.27, 0.4); 9]), 0.06);
    }
}

/// Five-petalled flower on a short stem; p is its heart.
fn flower(cfg: &Cfg, f: &mut Field, p: V3, r: f64, tilt: (f64, f64)) {
    let m = rot(tilt.0, tilt.1, 0.0);
    f.add(Cone(p - v(0.0, 0.0, 2.6), p, cfg.pick(0.36, 0.52), cfg.pick(0.36, 0.52)), 0.1);
    for j in 0..5 {
        let a = 2.0 * PI * j as f64 / 5.0;
        let at = p + m * v(a.cos() * r * 0.62, a.sin() * r * 0.62, 0.12);
        let turn = m * rot(0.0, 0.0, a.to_degrees()) * rot(0.0, -18.0, 0.0);
        f.add(Ellipsoid(at, v(r * 0.5, r * 0.42, cfg.pick(0.32, 0.5)), turn), 0.03);
    }
    f.add(Sphere(p + m * v(0.0, 0.0, 0.32), 0.42), 0.05);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 7171;
    let dd = DIAM;
    let (rr, hh, r_top) = base_dims(dd);
    let h = cfg.vox(cfg.pick(0.161, 0.165));
    let mut rng = Rng::new(seed);
    let vv = move |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_top, -24.6, hh - 0.6), v(r_top, 24.6, hh + 43.0), h);

    // legs. Joints: (x, y, z) above the base top; hooves stand on the cloud
    let q = |sx: f64, a: [(f64, f64, f64); 5]| a.map(|(x, y, z)| vv(sx * x, y, z));
    let hind = Pair([
        q(-1.0, [(2.4, 10.2, 19.0), (3.4, 7.2, 13.8), (3.1, 14.2, 10.0), (3.1, 13.6, 5.5), (3.2, 12.4, SOLE)]),
        q(1.0, [(2.4, 10.0, 19.0), (3.4, 5.8, 14.0), (3.0, 11.6, 9.6), (3.0, 10.1, 5.3), (3.1, 9.0, SOLE)]),
    ]);
    let fore = Pair([
        q(-1.0, [(2.5, -7.4, 17.2), (2.9, -5.0, 13.8), (2.9, -6.4, 8.8), (2.9, -6.0, 5.4), (3.0, -7.0, SOLE)]),
        q(1.0, [(2.5, -7.8, 17.4), (3.0, -6.4, 14.6), (3.2, -12.6, 14.2), (3.3, -11.9, 9.1), (3.4, -10.2, 7.3)]),
    ]);
    // the ground and the clouds, with a hollow round each planted hoof
    let land = Land::new(r_top, seed);
    let meadow = land.clone();
    let ground = move |p: V3| (p[2] - hh - meadow.top(p[0], p[1])) * 0.8;
    f.add(Func(ground, v(-r_top, -r_top, hh - 0.6), v(r_top, r_top, hh + 3.6)), 0.1);
    clouds(cfg, &mut f, &vv, &land);
    for p in [hind[1.0][4], hind[-1.0][4], fore[-1.0][4]] {
        f.add(Ellipsoid(p - v(0.0, 0.0, 0.9), v(2.3, 2.6, 1.3), M3::ID), 0.3);
        let hollow = move |q: V3| (((q[0] - p[0]) / 2.0).hypot((q[1] - p[1] - 0.2) / 2.2) * 2.0 - 2.0).max(p[2] - 0.12 - q[2]);
        f.sub(Func(hollow, p - V3::splat(2.4), p + V3::splat(3.0)), 0.25);
    }

    // barrel: deep chest, tucked waist; neck arched up and turned to its left
    let at = |x: f64, y: f64, z: f64, w: f64, a: f64, b: f64| row(vv(x, y, z), w, a, b);
    let barrel = Loft::new(
        &[
            at(0.0, 12.2, 19.0, 1.8, 1.8, 2.3),
            at(0.0, 9.8, 19.2, 3.2, 2.5, 3.3),
            at(0.0, 5.8, 18.6, 3.2, 2.2, 3.1),
            at(0.0, 1.6, 18.2, 3.6, 2.3, 3.8),
            at(0.0, -2.6, 18.4, 3.8, 2.7, 4.6),
            at(0.0, -6.2, 19.0, 3.3, 3.0, 4.5),
            at(0.0, -8.8, 19.4, 2.2, 2.5, 3.2),
        ],
        Some(v(0.0, -0.1, 1.0)),
        34,
    );
    f.add(&barrel, 0.0);
    let neck = Loft::new(
        &[
            at(0.0, -4.8, 20.0, 2.7, 3.0, 4.2),
            at(0.1, -8.4, 22.8, 2.2, 2.7, 3.3),
            at(0.5, -10.2, 26.0, 1.85, 2.2, 2.5),
            at(1.1, -10.6, 29.0, 1.7, 1.9, 1.9),
            at(1.7, -11.2, 30.8, 1.6, 1.6, 1.6),
        ],
        Some(v(-0.2, 1.0, 0.75).unit()),
        34,
    );
    f.add(&neck, 1.7);
    for sx in [-1.0, 1.0] {
        let [hip, st, ho, fe, to] = hind[sx];
        f.add(muscle(hip + v(0.0, 1.0, 1.4), st + v(0.0, 0.6, 0.4), 2.1, 3.1, 0.62), 0.9); // thigh
        f.add(muscle(hip + v(0.0, 2.2, 0.0), ho + (st - ho) * 0.55 + v(0.0, 1.0, 0.0), 1.45, 1.7, 0.6), 0.7); // hamstring
        f.add(Sphere(st, 1.35), 0.7);
        f.add(muscle(barrel.surf(0.40, 118.0, sx, -1.0), st + v(-sx * 0.8, 0.2, 0.4), 1.0, 1.5, 0.6), 1.1); // flank fold
        f.add(Cone(st, ho, 1.35, 0.8), 0.5);
        f.add(muscle(st + v(sx * 0.2, 0.3, 0.2), st + (ho - st) * 0.62, 1.2, 1.5, 0.6), 0.5); // gaskin
        f.add(Cone(ho + (st - ho) * 0.55 + v(0.0, 1.4, 0.6), ho + v(0.0, 0.85, 0.75), 0.45, 0.5), 0.3); // Achilles tendon
        f.add(Ellipsoid(ho, v(0.85, 1.05, 1.1), M3::ID), 0.25);
        f.add(Sphere(ho + v(0.0, 0.85, 0.6), 0.55), 0.2); // point of the hock
        f.add(Cone(ho, fe, 0.76, 0.68), 0.3);
        let bk = v(0.0, 0.52, -0.05);
        f.add(Cone(ho + bk, fe + bk * 0.8, 0.42, 0.42), 0.12);
        f.add(Sphere(fe, 0.88), 0.25);
        cloven(cfg, &mut f, fe, to, true);
        let [sh, el, kn, fe, to] = fore[sx];
        f.add(muscle(barrel.surf(0.74, 28.0, sx, -0.9), sh, 1.1, 2.0, 0.58), 0.7); // shoulder blade
        f.add(muscle(sh + v(0.0, -0.4, 0.6), el, 1.45, 1.75, 0.75), 0.6); // upper arm
        f.add(Ellipsoid(vv(sx * 1.15, -9.4, 18.0), v(1.35, 1.3, 2.6), rot(12.0, 0.0, 0.0)), 0.9); // breast
        f.add(Sphere(el + v(0.0, 0.5, 0.2), 0.9), 0.5);
        f.add(Cone(el, kn, 1.15, 0.8), 0.5);
        f.add(muscle(el, el + (kn - el) * 0.62, 1.25, 1.45, 0.6), 0.5);
        f.add(Ellipsoid(kn, v(0.95, 1.02, 1.02), M3::ID), 0.25);
        f.add(Cone(kn, fe, 0.74, 0.68), 0.25);
        let bk = v(0.0, 0.55, 0.0);
        f.add(Cone(kn + bk, fe + bk * 0.8, 0.42, 0.42), 0.12);
        f.add(Sphere(fe, 0.88), 0.25);
        cloven(cfg, &mut f, fe, to, sx < 0.0);
    }
    // scales
    let dense = |l: &Loft, a: f64, b: f64| {
        linspace(a, b, 90)
            .map(|t| {
                let (c, _, u, _, r) = l.at_t(t);
                [c[0], c[1], c[2], u[0], u[1], u[2], r[0].max(r[1]).max(r[2])]
            })
            .collect::<Vec<_>>()
    };
    let mut rows = dense(&barrel, 0.0, 0.74);
    rows.extend(dense(&neck, 0.22, 1.0));
    // round off the join
    let cols: [Vec<f64>; 7] = std::array::from_fn(|k| {
        let mut c = vec![rows[0][k]; 7];
        c.extend(rows.iter().map(|r| r[k]));
        c.extend([rows[rows.len() - 1][k]; 7]);
        averaged(&c, &[1.0 / 15.0; 15])
    });
    let spine = (0..rows.len()).map(|i| v(cols[0][i], cols[1][i], cols[2][i])).collect::<Vec<_>>();
    let up = (0..rows.len()).map(|i| n_rows(v(cols[3][i], cols[4][i], cols[5][i]))).collect::<Vec<_>>();
    scales(cfg, &mut f, &spine, &cols[6], &up, hh, seed);

    // mane: five rows of tongues streaming back from the crest
    let hl = Local { c: vv(2.1, -11.9, 32.2), r: rot(0.0, 0.0, 34.0) * rot(14.0, 0.0, 0.0) * rot(0.0, 6.0, 0.0), s: 1.08 };
    let wind = v(-0.1, 1.0, 0.2);
    for (k, (off, n, sp)) in
        [(0.7, 10, 0.7), (-0.7, 10, -0.7), (0.32, 10, 0.32), (-0.32, 10, -0.32), (0.0, 10, 0.05)].into_iter().enumerate()
    {
        for (i, t) in linspace(0.06, 0.97, n).enumerate() {
            let (c, tt, u, ss, r) = neck.at_t(t);
            let ss = if ss[0] > 0.0 { ss } else { -ss };
            let o = c + u * (r[1] - 0.35) + ss * off;
            let l = (if k < 2 { 5.4 } else { 6.2 }) * (0.75 + 0.4 * t) * rng.uniform(0.85, 1.15);
            let jitter = V3(std::array::from_fn(|_| rng.uniform(-0.1, 0.1)));
            let d = (u * (0.6 + 0.1 * k as f64) + ss * sp + wind * 0.5 - tt * 0.2 + jitter).unit();
            let lift = if k < 2 { -0.55 } else { 0.35 };
            let b = (ss * sp * 0.7 + wind * 0.8 + v(0.0, 0.0, lift + rng.uniform(-0.15, 0.15))).unit();
            let w = rng.uniform(0.8, 1.05);
            let wob = 0.12 * if (i + k) % 2 != 0 { 1.0 } else { -1.0 };
            f.add(lock(cfg, o, d, l, w, tt, b, 0.34, 11, wob), 0.15);
        }
    }
    // crest of small flames down the back
    for (i, t) in linspace(0.05, 0.78, 15).enumerate() {
        let (c, tt, u, _, r) = barrel.at_t(t);
        let l = 2.7 + 0.5 * (i % 2) as f64;
        f.add(lock(cfg, c + u * (r[1] - 0.2), u * 0.8 - tt * 0.5, l, 0.85, tt, -tt * 0.8 + u * 0.45, 0.4, 8, 0.08), 0.15);
    }
    // plumes at the shoulders, stifles and hocks
    for sx in [-1.0, 1.0] {
        let out = v(sx * 1.0, 0.0, 0.0);
        let (el, st, ho) = (fore[sx][1], hind[sx][1], hind[sx][2]);
        let (o, d) = (el + v(sx * 0.9, 0.9, 0.6), v(sx * 0.42, 1.0, 0.45));
        flames(cfg, &mut f, o, d, v(0.0, -0.4, 1.0), &mut rng, 5, 6.2, 0.85, v(sx * 0.12, 0.7, 0.7));
        let (o, d) = (ho + v(sx * 0.1, 0.7, 0.9), v(sx * 0.15, 1.0, 0.6));
        flames(cfg, &mut f, o, d, v(0.0, -0.5, 1.0), &mut rng, 3, 4.4, 0.72, v(0.0, 0.35, 0.95));
        let (o, d) = (st + v(sx * 1.0, 0.8, 1.6), v(sx * 0.4, 1.0, 0.6));
        flames(cfg, &mut f, o, d, v(0.0, -0.5, 1.0), &mut rng, 3, 4.6, 0.75, v(sx * 0.1, 0.6, 0.8));
        let kn = fore[sx][2];
        let (o, d) = (kn + v(0.0, 0.6, 0.0), out * 0.1 + v(0.0, 1.0, 0.3));
        flames(cfg, &mut f, o, d, v(0.0, -0.3, 1.0), &mut rng, 3, 3.2, 0.62, v(0.0, 0.6, 0.7));
    }
    // tail: an ox's, carried up in an S, ending in a fan of separate flames
    let tl = Loft::new(
        &[
            at(0.0, 11.8, 19.6, 1.3, 1.3, 1.3),
            at(0.0, 14.6, 20.6, 1.0, 1.0, 1.0),
            at(0.3, 16.8, 22.6, 0.85, 0.85, 0.85),
            at(0.5, 17.2, 25.0, 0.85, 0.85, 0.85),
            at(0.4, 16.6, 26.6, 1.0, 1.0, 1.0),
            at(0.3, 15.8, 28.2, 0.9, 0.9, 0.9),
        ],
        None,
        22,
    );
    f.add(&tl, 0.5);
    for i in 0..24 {
        let t = 0.5 + 0.5 * i as f64 / 23.0;
        let (c, tt, _, _, r) = tl.at_t(t);
        let a = 2.4 * i as f64;
        let e = v(0.95 * a.cos(), a.sin(), 0.0).unit();
        let d = (tt * 0.75 + e * (0.72 - 0.5 * (i as f64 / 23.0))).unit();
        let b = v(0.35 * e[0], 0.3 * e[1] - 0.1, 1.0).unit();
        let l = (5.0 + 2.4 * i as f64 / 23.0) * rng.uniform(0.88, 1.1);
        let w = rng.uniform(1.15, 1.45);
        let across = d.cross(b.cross(d) + V3::splat(0.01));
        let wob = 0.13 * if i % 2 != 0 { 1.0 } else { -1.0 };
        f.add(lock(cfg, c + e * r[0] * 0.4, d, l, w, across, b, 0.42, 11, wob), 0.15);
    }

    // the meadow
    book(cfg, &mut f, &vv, &land, 11.6, -15.2, 28.0);
    lingzhi(
        cfg,
        &mut f,
        &vv,
        &land,
        -14.8,
        -11.0,
        &[(0.0, 0.0, 4.6, 2.3, 0.6), (-2.0, 1.6, 3.2, 1.7, 2.4), (1.6, -2.4, 2.8, 1.6, -0.9)],
    );
    for (x, y) in [
        (2.6_f64, -18.6_f64),
        (-4.6, -19.4),
        (-11.0, -17.8),
        (19.2, -7.6),
        (19.6, 4.2),
        (13.2, 17.2),
        (3.0, 21.2),
        (-12.8, 17.0),
        (-20.4, 5.8),
        (-13.6, 1.4),
        (-20.4, -4.2),
        (13.6, 2.2),
        (1.4, -13.6),
    ] {
        let s = rng.uniform(0.85, 1.15);
        let c = vv(x, y, land.top(x, y) - 0.25);
        let m = cfg.choose(8, 5);
        for j in 0..m {
            let (q0, w) = (2.4 * j as f64 + x, ((j as f64 + 0.3) / m as f64).sqrt());
            let mut d = v(q0.cos(), q0.sin(), 0.0) * w;
            if x.hypot(y) > 18.5 {
                // near the rim: lean in, not over the edge
                let o = v(x, y, 0.0) / x.hypot(y);
                d = d - o * (0.85 * 0.0_f64.max(d.dot(o)));
            }
            let l = s * rng.uniform(2.4, 3.6) * (1.1 - 0.3 * w);
            let (side, bend) = (v(-q0.sin(), q0.cos(), 0.0), d * 1.2 + v(0.0, 0.0, 0.6));
            f.add(lock(cfg, c + d * 0.8 * s, d * 0.3 + v(0.0, 0.0, 1.0), l, 0.68, side, bend, 0.28, 7, 0.0), 0.06);
        }
    }
    for (x, y, r) in [
        (6.2, -17.8, 1.35),
        (-7.4, -16.2, 1.45),
        (16.6, -2.6, 1.3),
        (17.0, 9.6, 1.45),
        (-17.4, 9.8, 1.4),
        (-8.6, 18.8, 1.3),
        (8.6, 18.6, 1.35),
        (-17.4, -5.6, 1.3),
    ] {
        let at = vv(x, y, land.top(x, y) + 1.8);
        let tilt = (rng.uniform(-22.0, 22.0), rng.uniform(-22.0, 22.0));
        flower(cfg, &mut f, at, r, tilt);
    }

    // the face, on this grid and once more on a finer one
    let (lo, hi) = (v(-3.2, -9.2, -5.1), v(3.2, 0.9, 2.9)); // the box (head frame) taken from the fine grid
    let mut cor = Vec::new();
    for x in [lo[0], hi[0]] {
        for y in [lo[1], hi[1]] {
            for z in [lo[2], hi[2]] {
                cor.push(hl.p(v(x, y, z)));
            }
        }
    }
    let (a, b) = cor.iter().fold((cor[0], cor[0]), |(a, b), &p| (a.min(p), b.max(p)));
    let mut g = f.refined(a - V3::splat(0.4), b + V3::splat(0.4), cfg.vox(0.1));
    head(cfg, &mut f, hl);
    head(cfg, &mut g, hl);

    if cfg.fdm {
        f.map(|_, dist| dist - 0.06);
        g.map(|_, dist| dist - 0.06);
    }
    f.map(|pt, dist| dist.max((hh - 0.55 - pt[2]).max(if pt[2] < hh + 1.5 { pt[0].hypot(pt[1]) - (r_top - 0.2) } else { -9.0 })));
    f.map(|pt, dist| dist.max(pt[0].hypot(pt[1]) - (rr - 0.25)));
    // fill the air pockets left where locks and muscles overlap: air not joined to the outside
    f.fill_voids();
    g.fill_voids();
    let head_top = hl.p(v(0.0, -1.0, 1.9))[2] - hh;
    let cube = |e: f64| {
        let size = (hi - lo) * hl.s + V3::splat(2.0 * e);
        let (m, c) = (hl.r, hl.p((lo + hi) / 2.0));
        Manifold::cube(size[0], size[1], size[2], true)
            .transform(&std::array::from_fn(|i| if i < 9 { m.0[i / 3][i % 3] } else { c[i - 9] }))
    };
    let m = f.to_solid()?.difference(&cube(-0.03)).union(&g.to_solid()?.intersection(&cube(0.0)));
    let m = common::largest(no_specks(&m, 60)?);
    figure(bevel_base(dd, cfg).union(&m), &[("head_top", head_top)])
}
