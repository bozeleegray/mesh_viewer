//! Bakunawa, Large, 50 mm base: the moon-eating sea dragon of Philippine (Visayan) mythology, which rises from the
//! sea to swallow the moon and so causes eclipses. The tales give it a mouth the size of a lake, whiskers, gills and two
//! pairs of wings, a large one and a smaller one further down the body; villagers beat pots and gongs to make it spit
//! the moon out.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, UP, V3, frame, interp, linspace, modulo, rot, v};
use crate::kits::common::{Sites, arange, arclen, gradient};
use crate::kits::parts::{Panel, membrane, polyline};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Height of the base.
const H: f64 = 3.6;
/// Mean height of the sea.
const W: f64 = H + 1.7;
const MOON: V3 = v(0.0, -10.4, W + 19.2);
const MOON_R: f64 = 4.7;
const SKULL: V3 = v(0.0, -4.2, W + 22.6);
/// Every surface moves out by this much in FDM mode.
const FDM_GROW: f64 = 0.16;
const BOAT: [f64; 2] = [9.6, -14.6];
const BOAT_YAW: f64 = 28.0;
/// Control points of a body: x, y, z above the sea, radius, heading in degrees, height of the sail.
const COILS: [[f64; 6]; 12] = [
    [-15.2, -8.6, 8.4, 0.8, 100.0, 0.0],
    [-16.8, -6.2, 4.9, 1.05, 100.0, 0.0],
    [-17.3, -2.6, -2.4, 1.4, 90.0, 0.5],
    [-15.8, 3.8, 3.6, 1.8, 70.0, 1.7],
    [-12.2, 10.6, -3.4, 2.1, 50.0, 0.8],
    [-6.8, 15.2, 4.6, 2.4, 25.0, 2.2],
    [0.5, 17.0, 7.6, 2.65, 0.0, 2.7],
    [8.0, 15.2, 2.6, 2.8, -25.0, 2.2],
    [12.0, 11.6, -4.2, 2.9, -50.0, 0.8],
    [15.8, 5.4, 4.8, 2.9, -75.0, 2.5],
    [17.0, -1.6, -4.2, 2.8, -90.0, 0.8],
    [17.0, -5.0, -8.0, 2.6, -90.0, 0.0],
];
const NECK: [[f64; 6]; 8] = [
    [-1.5, 10.0, -7.0, 3.7, -90.0, 0.0],
    [-0.6, 8.2, -2.0, 3.7, -90.0, 1.2],
    [0.9, 7.4, 3.0, 3.65, -90.0, 2.0],
    [1.3, 7.0, 8.0, 3.45, -90.0, 2.4],
    [0.6, 5.6, 13.0, 3.15, -90.0, 2.6],
    [0.0, 2.6, 18.0, 2.85, -90.0, 2.6],
    [0.0, -1.0, 21.4, 2.75, -90.0, 2.2],
    [0.0, -3.6, 22.4, 2.7, -90.0, 1.4],
];
fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Swept serpent body through control points listed from tail to head. The back is the side facing away from the heading
/// where the body climbs, and up where it runs level, so the sail stays on the outside of each coil.
struct Body {
    p: Vec<V3>,
    t: Vec<V3>,
    /// Toward its right side, toward its back.
    side: Vec<V3>,
    back: Vec<V3>,
    s: Vec<f64>,
    r: Vec<f64>,
    sail: Vec<f64>,
    around: f64,
}

/// Length of a row of scales.
const ROW: f64 = 1.45;

impl Body {
    fn new(ctrl: &[[f64; 6]], around: f64) -> Body {
        let p = spline(&ctrl.iter().map(|c| v(c[0], c[1], c[2] + W)).collect::<Vec<_>>(), 300);
        let k = (0..ctrl.len()).map(|i| i as f64).collect::<Vec<_>>();
        let along = |j: usize| {
            let col = ctrl.iter().map(|c| c[j]).collect::<Vec<_>>();
            linspace(0.0, ctrl.len() as f64 - 1.0, p.len()).map(|u| interp(u, &k, &col)).collect::<Vec<_>>()
        };
        let t = gradient(&p).into_iter().map(|t| t.unit()).collect::<Vec<_>>();
        let right = |(a, &t): (f64, &V3)| v(a.to_radians().sin(), -a.to_radians().cos(), 0.0).perp(t);
        let side = along(4).into_iter().zip(&t).map(right).collect::<Vec<_>>();
        let back = side.iter().zip(&t).map(|(s, &t)| s.cross(t)).collect();
        Body { s: arclen(&p), r: along(3), sail: along(5), p, t, side, back, around }
    }

    /// Where the line crosses the surface of the sea: point and radius. A point right at the surface counts twice, which
    /// doubles the splash round the neck.
    fn crossings(&self) -> Vec<(V3, f64)> {
        let side = |i: usize| self.p[i][2].total_cmp(&W);
        let at = |i: usize| (side(i) != side(i + 1)).then(|| (self.p[i], self.r[i]));
        (0..self.p.len() - 1).filter_map(at).collect()
    }

    /// Lapped scales, free edges toward the tail; height in units of the relief.
    fn scales(&self, s: f64, th: f64) -> f64 {
        let u = s / ROW;
        let lap = |k: f64| {
            let q = th * self.around / (2.0 * PI) + 0.5 * modulo(k, 2.0);
            let b = q - q.round_ties_even();
            let a = k - u; // 0 at the root of the scale, toward the tail
            let edge = 1.62 - 3.4 * b * b;
            (0.25 + 0.75 * a / 1.62) * smooth((edge - a) / 0.16) * (1.0 - 1.2 * b * b)
        };
        lap(u.ceil()).max(lap(u.ceil() + 1.0)).max(0.0)
    }

    fn put(&self, cfg: &Cfg, f: &mut Field) {
        const STEP: usize = 8;
        let reach = self.r.iter().copied().fold(0.0, f64::max) + 1.0;
        let coarse = Sites::new(self.p.iter().copied().step_by(STEP).collect(), 1.5);
        let lo = self.p.iter().fold(self.p[0], |a, &b| a.min(b)) - V3::splat(reach + 4.0);
        let hi = self.p.iter().fold(self.p[0], |a, &b| a.max(b)) + V3::splat(reach + 4.0);
        let web = cfg.fdm_min(0.68, 1.12) / 2.0;
        f.map_box(lo, hi, |q, d| {
            if q[2] <= H - 1.0 {
                return d;
            }
            let [(c, dist)] = coarse.nearest(q, reach + 3.6);
            if dist >= reach + 3.6 {
                return d;
            }
            let near = (c * STEP).saturating_sub(STEP)..(c * STEP + STEP + 1).min(self.p.len());
            let j = near.min_by(|&a, &b| (q - self.p[a]).len().total_cmp(&(q - self.p[b]).len())).unwrap_or(c * STEP);
            let e = q - self.p[j];
            let along = e.dot(self.t[j]);
            let (x, y) = (e.dot(self.side[j]), e.dot(self.back[j]));
            let s = self.s[j] + along.clamp(-0.3, 0.3);
            // the arc length is close by: interpolate there
            let near = j.saturating_sub(20)..(j + 21).min(self.p.len());
            let [r, sail] = [&self.r, &self.sail].map(|q| interp(s, &self.s[near.clone()], &q[near.clone()]));
            let over = (along.abs() - 0.3).max(0.0); // past an end of the spline
            let rho = v(x, y, over).len();
            let th = x.atan2(y); // 0 on the back, +-pi on the belly
            let fit = (r / 2.6).clamp(0.55, 1.0);
            let skin = 0.3 * fit * self.scales(s, th);
            let w = modulo(s / (ROW * 1.05), 1.0); // belly plates: one lapped plate a row
            let plate = 0.1 + 0.24 * fit * (1.0 - w) * smooth(w / 0.14);
            let belly = smooth((th.abs() - 2.22) / 0.07);
            let groove = 0.16 * (-((th.abs() - 2.2) * r / 0.16).powi(2)).exp();
            let body = rho - r + 0.12 - (skin * (1.0 - belly) + plate * belly - groove);
            if sail <= 0.15 || over > 0.0 {
                return d.min(body).min(9.0);
            }
            // sail: rays raked toward the tail, the web scalloped between them
            let ht = y - r;
            let ray = (modulo((s + 0.75 * ht.max(0.0)) / 2.3, 1.0) - 0.5).abs() * 2.0; // 1 on a ray, 0 between
            let top = sail * (0.62 + 0.38 * ray.powi(2));
            let half = web + 0.2 * smooth((ray - 0.62) / 0.3) + 0.12 * (1.0 - ht).clamp(0.0, 1.0);
            d.min(body).min((x.abs() - half).max((ht - top) * 0.8).max(-y))
        });
    }
}

/// Panels between two edge curves, set in with a wide seam.
fn web(f: &mut Field, a: impl Fn(f64) -> V3, b: impl Fn(f64) -> V3, panel: Panel) {
    for op in membrane(a, b, panel) {
        f.apply(&*op.prim, op.cut, op.k, 0.2);
    }
}

/// Height of the sea at (x, y).
fn sea_height(holes: &[(V3, f64)], seed: u64) -> impl Fn(f64, f64) -> f64 + Sync {
    let (n1, n2, n3) = (Noise2::new(6.5, seed), Noise2::new(1.7, seed + 1), Noise2::new(3.2, seed + 2));
    let (holes, r_top) = (holes.to_vec(), base_dims(50.0).2);
    move |x, y| {
        let warp = n1.at(x, y);
        let mut out = 0.0;
        // crossing trains of sharp-crested swell
        for (deg, lam, amp) in [(62.0_f64, 6.4, 0.62), (28.0, 3.7, 0.26), (104.0, 2.3, 0.12)] {
            let a = deg.to_radians();
            let ph = (x * a.cos() + y * a.sin()) / lam + 0.45 * warp * 6.4 / lam;
            out += amp * (1.0 - 1.7 * (PI * ph).sin().abs().powf(0.85)) * (0.75 + 0.45 * n3.at(x, y));
        }
        let (mut calm, mut ring) = (1.0_f64, 0.0);
        for &(p, r) in &holes {
            let q = (x - p[0]).hypot(y - p[1]) - r;
            let g = (-q.max(0.0) / 1.9).exp();
            calm = calm.min(1.0 - 0.75 * g);
            ring += 0.42 * g * (2.0 * PI * q / 1.75).cos();
        }
        let out = out * calm + ring + 0.07 * n2.at(x, y);
        let t = smooth((r_top - 0.35 - x.hypot(y)) / 2.6);
        (H + 0.05) * (1.0 - t) + (W + out) * t
    }
}

/// Foam collar and a crown of thrown drops where the body breaks the surface.
fn splash(f: &mut Field, p: V3, r: f64, rng: &mut Rng) {
    let r_top = base_dims(50.0).2;
    let n = ((r * 6.5) as usize).max(9);
    for i in 0..n {
        let a = 2.0 * PI * (i as f64 + rng.uniform(-0.3, 0.3)) / n as f64;
        let o = v(a.cos(), a.sin(), 0.0);
        let q = v(p[0], p[1], W) + o * (r + 0.35 + rng.uniform(-0.1, 0.35));
        if q[0].hypot(q[1]) > r_top - 1.6 {
            continue;
        }
        f.add(Sphere(q + v(0.0, 0.0, 0.15), rng.uniform(0.5, 0.78)), 0.35);
        if i % 2 == 0 {
            let hgt = rng.uniform(1.0, 2.1);
            let t = q + o * 0.75 * hgt + v(0.0, 0.0, hgt);
            f.add(Tube::new(&[q, q + o * 0.18 * hgt + v(0.0, 0.0, 0.6 * hgt), t], &[0.8, 0.55, 0.36], false), 0.4);
        }
    }
}

/// One wing: arm through root..wrist, finger rays from the wrist to the tips, membrane back to `rear` on the
/// body. s = +1 left, -1 right; points are given for the left side.
fn wing(cfg: &Cfg, f: &mut Field, s: f64, arm: [V3; 3], tips: &[V3], rear: V3, r0: f64) {
    let t = cfg.fdm_min(0.72, 1.1);
    let m = v(s, 1.0, 1.0);
    let arm = arm.map(|p| p.zip(m, |a, b| a * b));
    let tips = tips.iter().copied().map(|p| p.zip(m, |a, b| a * b)).collect::<Vec<_>>();
    let rear = rear.zip(m, |a, b| a * b);
    let wrist = arm[arm.len() - 1];
    let aa = spline(&arm, 6);
    f.add(Tube::new(&aa, &linspace(r0, r0 * 0.62, aa.len()).collect::<Vec<_>>(), false), 0.5);
    f.add(Sphere(wrist, r0 * 0.72), 0.25);
    let mut rays = Vec::new();
    for (i, tip) in tips.iter().copied().enumerate() {
        let c = (wrist + tip) * 0.5 + v(0.0, 0.9, 0.9 - 0.25 * i as f64) * (tip - wrist).len() * 0.09;
        let qq = spline(&[wrist, c, tip], 6);
        rays.push(polyline(&qq));
        f.add(Tube::new(&qq, &linspace(r0 * 0.6, cfg.r_feature(0.4), qq.len()).collect::<Vec<_>>(), false), 0.15);
    }
    let claw = wrist + v(0.5 * s, -1.3, 1.3) * r0;
    f.add(Tube::new(&[wrist, (wrist + claw) * 0.5 + v(0.25 * s, 0.0, 0.35), claw], &[r0 * 0.6, r0 * 0.5, 0.36], false), 0.15);
    let hint = v(0.0, 1.0, 0.0);
    for ab in rays.windows(2) {
        web(f, &ab[0], &ab[1], Panel { t: t, nu: 8, nv: 4, scallop: 0.2, sag: 0.55, hint: hint, ..Panel::default() });
    }
    let mut edge = aa.iter().rev().copied().collect::<Vec<_>>();
    edge.push(rear);
    let back = polyline(&edge);
    // inner panel: last ray against the arm and the body
    web(f, &rays[rays.len() - 1], back, Panel { t: t, nu: 9, nv: 5, scallop: 0.16, sag: 0.6, hint: hint, ..Panel::default() });
    let mid = polyline(&[aa[aa.len() - 1], (tips[tips.len() - 1] + rear) * 0.5 * 0.92 + aa[aa.len() - 1] * 0.08]);
    f.add(
        Tube::new(
            &linspace(0.0, 0.9, 7).map(|u| mid(u) + v(0.0, 0.35, 0.0)).collect::<Vec<_>>(),
            &linspace(r0 * 0.5, 0.36, 7).collect::<Vec<_>>(),
            false,
        ),
        0.15,
    );
}

fn moon(f: &mut Field, bites: &[V3], seed: u64) {
    let mut rng = Rng::new(seed);
    let n = 46;
    let spot = |i: usize, rng: &mut Rng| {
        let i = i as f64 + 0.5;
        let (ph, th) = ((1.0 - 2.0 * i / n as f64).acos(), PI * (1.0 + 5.0_f64.sqrt()) * i);
        (v(th.cos() * ph.sin(), th.sin() * ph.sin(), ph.cos()) + rng.normal3(0.0, 0.09)).unit()
    };
    let spots = (0..n).map(|i| spot(i, &mut rng)).collect::<Vec<_>>();
    let mut craters = Vec::new();
    for c in spots {
        craters.push((c, [0.34, 0.45, 0.6, 0.85, 1.15][rng.weighted(&[0.3, 0.28, 0.22, 0.13, 0.07])]));
    }
    // big ones where they are seen
    let face = [
        (v(-0.42, -0.86, 0.2).unit(), 1.45),
        (v(0.5, -0.8, -0.3).unit(), 1.15),
        (v(0.2, -0.95, 0.32).unit(), 0.75),
        (v(-0.9, -0.3, -0.25).unit(), 1.2),
        (v(0.93, -0.25, 0.22).unit(), 1.3),
    ];
    craters.retain(|&(c, r)| face.iter().all(|&(d, q)| (c - d).len() * MOON_R > r + q + 0.1));
    craters.extend(face);
    let (maria, grain) = (Noise3::new(3.4, seed + 1), Noise3::new(0.5, seed + 2));
    let mut cracks = Vec::new();
    for &b in bites {
        let u = (b - MOON).unit();
        let (a, c, _) = frame(u, UP);
        for _ in 0..3 {
            let g = rng.uniform(0.0, 2.0 * PI);
            let (mut p, mut d) = (u, a * g.cos() + c * g.sin());
            for _ in 0..5 {
                d = (d + rng.normal3(0.0, 0.45)).unit();
                let q = (p + d * 0.085).unit();
                cracks.extend(linspace(0.0, 1.0, 8).map(|t| p.lerp(q, t) * MOON_R));
                p = q;
            }
        }
    }
    let cracks = Sites::new(cracks, 0.25);
    let fn_ = move |p: V3| {
        let q = (p - MOON).len();
        let d = q - MOON_R;
        if d.abs() >= 0.9 {
            return d;
        }
        let u = (p - MOON) / q;
        let mut h = -0.16 * smooth((maria.at(u * MOON_R + V3::splat(9.0)) - 0.05) / 0.12) + 0.035 * grain.at(p);
        for &(c, r) in &craters {
            let g = (u - c).len() * MOON_R / r;
            if g < 1.7 {
                let dep = (0.42 * r + 0.08).min(0.42);
                h += if g < 1.0 { -dep + (dep + 0.17) * g.powi(3) } else { 0.17 * (-((g - 1.0) / 0.26).powi(2)).exp() };
            }
        }
        let [(_, k)] = cracks.nearest(u * MOON_R, 0.5);
        d - h + 0.34 * (1.0 - k.min(1.0) / 0.24).clamp(0.0, 1.0)
    };
    f.add(Func(fn_, MOON - V3::splat(MOON_R + 0.6), MOON + V3::splat(MOON_R + 0.6)), 0.0);
}

/// Rounded skin plates: distance to the cell walls of a jittered lattice.
fn pebbles(cell: f64, seed: u64) -> impl Fn(V3) -> f64 + Sync {
    let mut rng = Rng::new(seed);
    let g = arange(-8.0, 8.0, cell).collect::<Vec<_>>();
    let mut pts = Vec::new();
    for &x in &g {
        for &y in &g {
            for &z in &g {
                pts.push(
                    SKULL + v(x, y, z) + v(rng.uniform(-0.33, 0.33), rng.uniform(-0.33, 0.33), rng.uniform(-0.33, 0.33)) * cell,
                );
            }
        }
    }
    let pts = Sites::new(pts, cell);
    move |p| {
        let [(_, d0), (_, d1)] = pts.nearest(p, 20.0);
        -0.2 * smooth((d1 - d0) / (0.42 * cell))
    }
}

/// Centre lines of the jaw rails (left side) hugging the moon, and the tooth anchors on them.
fn jaws() -> [Vec<V3>; 2] {
    let up = vec![v(2.5, -4.6, 1.6), v(2.75, -7.4, 2.55), v(2.35, -10.4, 2.45), v(1.35, -13.4, 1.3), v(0.55, -15.0, -0.1)];
    let lo = vec![v(2.7, -3.6, -2.6), v(2.75, -5.9, -6.4), v(2.35, -8.7, -8.7), v(1.45, -11.7, -9.35), v(0.6, -13.7, -8.7)];
    let off = v(0.0, 0.0, SKULL[2]);
    // stand the rails off the crust, so the teeth show between lip and moon
    let out = |q: &[V3]| {
        q.iter()
            .copied()
            .enumerate()
            .map(|(i, p)| MOON + (p + off - MOON) * (if i == 0 { 1.03 } else { 1.14 }))
            .collect::<Vec<_>>()
    };
    [out(&up), out(&lo)]
}

fn head(cfg: &Cfg, f: &mut Field, seed: u64) -> Vec<V3> {
    let mut bites = Vec::new();
    let [up, lo] = jaws();
    let peb = pebbles(0.95, seed);
    let mut skin = Field::new(SKULL - v(5.5, 15.0, 14.0), SKULL + v(5.5, 5.5, 8.0), f.h);
    skin.add(Ellipsoid(SKULL + v(0.0, 0.2, 0.0), v(3.1, 3.7, 2.7), rot(-8.0, 0.0, 0.0)), 0.0);
    skin.add(Ellipsoid(SKULL + v(0.0, -3.0, 1.6), v(2.3, 3.4, 1.7), rot(6.0, 0.0, 0.0)), 1.0); // forehead to snout
    for s in [-1.0, 1.0] {
        let m = v(s, 1.0, 1.0);
        let (uu, ll) = (
            spline(&up.iter().copied().map(|p| p.zip(m, |a, b| a * b)).collect::<Vec<_>>(), 7),
            spline(&lo.iter().copied().map(|p| p.zip(m, |a, b| a * b)).collect::<Vec<_>>(), 7),
        );
        skin.add(Tube::new(&uu, &linspace(1.2, 0.85, uu.len()).collect::<Vec<_>>(), false), 0.7);
        skin.add(Tube::new(&ll, &linspace(1.25, 0.8, ll.len()).collect::<Vec<_>>(), false), 0.7);
        skin.add(Ellipsoid(SKULL + v(s * 2.5, 0.3, -1.6), v(1.25, 2.1, 2.3), M3::ID), 0.7); // jaw muscle
    }
    let (u0, l0) = (
        spline(&up.iter().copied().map(|p| p.zip(v(0.0, 1.0, 1.0), |a, b| a * b) + v(0.0, 0.0, 0.55)).collect::<Vec<_>>(), 7),
        spline(&lo.iter().copied().map(|p| p.zip(v(0.0, 1.0, 1.0), |a, b| a * b) + v(0.0, 0.1, -0.35)).collect::<Vec<_>>(), 7),
    );
    skin.add(Tube::new(&u0, &linspace(2.0, 0.95, u0.len()).collect::<Vec<_>>(), false), 0.9); // roof of the snout
    skin.add(Tube::new(&l0, &linspace(1.5, 0.8, l0.len()).collect::<Vec<_>>(), false), 0.9); // floor of the lower jaw
    for (i, rad) in [(3, 0.75), (8, 0.75), (13, 0.68), (18, 0.55)] {
        // knobs down the snout
        let c = u0[i] + v(0.0, 0.2, 1.75 - 0.045 * i as f64);
        skin.add(Cone(c - v(0.0, 0.0, 0.6), c + v(0.0, 0.6, 0.75), rad, 0.38), 0.3);
    }
    // skin plates over the whole head, faded out toward the lips
    let mut lips = Vec::new();
    for s in [-1.0, 1.0] {
        for rail in [&up, &lo] {
            lips.extend(spline(&rail.iter().map(|p| v(s * p[0], p[1], p[2])).collect::<Vec<_>>(), 12));
        }
    }
    let lips = Sites::new(lips, 1.0);
    skin.map(|p, d| {
        if d.abs() >= 0.7 {
            return d;
        }
        let [(_, k)] = lips.nearest(p, 2.0);
        d + peb(p) * (0.25 + 0.75 * smooth((k - 1.1) / 0.7))
    });
    let (lo_, hi_) =
        (skin.lo + V3::splat(0.3), skin.lo + v(skin.n[0] as f64 - 1.0, skin.n[1] as f64 - 1.0, skin.n[2] as f64 - 1.0) * skin.h);
    f.add(Func(move |p: V3| skin.sample(p), lo_, hi_ - V3::splat(0.3)), 0.35);
    for s in [-1.0, 1.0] {
        let m = v(s, 1.0, 1.0);
        let (uu, ll) = (
            polyline(&spline(&up.iter().copied().map(|p| p.zip(m, |a, b| a * b)).collect::<Vec<_>>(), 8)),
            polyline(&spline(&lo.iter().copied().map(|p| p.zip(m, |a, b| a * b)).collect::<Vec<_>>(), 8)),
        );
        // teeth: the front pairs longest, every one aimed at the moon
        for (rail, us, ln) in [
            (&uu, [0.36, 0.5, 0.64, 0.78, 0.93], [1.2, 1.35, 1.5, 1.8, 2.2]),
            (&ll, [0.4, 0.53, 0.66, 0.79, 0.93], [1.2, 1.3, 1.5, 1.8, 2.1]),
        ] {
            for (u, l) in us.into_iter().zip(ln) {
                let p = rail(u);
                let inward = (MOON - p).unit();
                let q = p + inward * 0.45 + v(0.35 * s, 0.0, 0.0);
                let tip = MOON - (MOON - q).unit() * (MOON_R - 0.25).min((MOON - q).len() - l * 0.6);
                f.add(Tube::new(&[q, (q + tip) * 0.5 + v(0.12 * s, -0.12, 0.0), tip], &[0.62, 0.52, 0.34], false), 0.12);
                if u > 0.6 {
                    bites.push(tip);
                }
            }
        }
        // nostril, brow, eye
        let n = uu(0.93) + v(0.62 * s, -0.25, 0.75);
        f.add(Sphere(n, 0.62), 0.25);
        f.sub(Sphere(n + v(0.32 * s, -0.42, 0.18), 0.32), 0.08);
        let e = SKULL + v(2.75 * s, -2.3, 1.45);
        f.sub(Sphere(e + v(0.75 * s, -0.35, 0.0), 1.25), 0.2);
        f.add(Sphere(e, 1.0), 0.0);
        f.sub(Ellipsoid(e + v(0.95 * s, -0.3, 0.05), v(0.32, 0.17, 0.62), rot(0.0, 0.0, -15.0 * s)), 0.05); // slit pupil
        // brow
        f.add(
            Tube::new(
                &[
                    e + v(-0.5 * s, -1.75, 0.35),
                    e + v(0.25 * s, -0.85, 0.95),
                    e + v(0.55 * s, 0.4, 1.15),
                    e + v(0.75 * s, 1.9, 1.5),
                ],
                &[0.45, 0.6, 0.6, 0.38],
                false,
            ),
            0.2,
        );
        f.add(
            Tube::new(
                &[e + v(0.1 * s, -1.1, -0.75), e + v(0.45 * s, 0.0, -1.05), e + v(0.2 * s, 1.1, -0.6)],
                &[0.38, 0.42, 0.38],
                false,
            ),
            0.15,
        );
        // ringed horn sweeping back and up
        let h0 = SKULL + v(1.55 * s, 0.6, 2.0);
        let qq = spline(&[h0, h0 + v(0.9 * s, 1.7, 1.7), h0 + v(1.7 * s, 4.1, 2.4), h0 + v(1.9 * s, 6.3, 4.1)], 9);
        let t = linspace(0.0, 1.0, qq.len()).collect::<Vec<_>>();
        f.add(Tube::new(&qq, &t.iter().copied().map(|tt| 1.02 - 0.62 * tt).collect::<Vec<_>>(), false), 0.3);
        for i in (2..qq.len() - 7).step_by(3) {
            f.add(Ring(qq[i], (qq[i + 1] - qq[i - 1]).unit(), 0.98 - 0.62 * t[i], 0.2), 0.12);
        }
        let h1 = SKULL + v(2.3 * s, 0.7, 0.9);
        // side horn
        f.add(Tube::new(&[h1, h1 + v(1.1 * s, 1.3, 0.7), h1 + v(1.7 * s, 3.0, 1.7)], &[0.72, 0.55, 0.36], false), 0.25);
        // gill frill: a webbed fan behind the jaw
        let g0 = SKULL + v(2.7 * s, 1.0, -1.7);
        let ends = [v(3.7, 2.4, 1.9), v(4.3, 2.3, -0.4), v(3.9, 2.0, -2.6), v(2.6, 1.6, -4.3)]
            .into_iter()
            .map(|V3([x, y, z])| g0 + v(x * s, y, z))
            .collect::<Vec<_>>();
        let mut rays = Vec::new();
        for q in ends.iter().copied() {
            let ray = polyline(&[g0, (g0 + q) * 0.5 + v(0.25 * s, -0.3, 0.0), q]);
            f.add(
                Tube::new(
                    &linspace(0.0, 1.0, 6).map(&ray).collect::<Vec<_>>(),
                    &linspace(0.6, 0.4, 6).collect::<Vec<_>>(),
                    false,
                ),
                0.15,
            );
            rays.push(ray);
        }
        for ab in rays.windows(2) {
            web(
                f,
                &ab[0],
                &ab[1],
                Panel {
                    t: cfg.fdm_min(0.72, 1.1),
                    nu: 5,
                    nv: 3,
                    scallop: 0.24,
                    sag: 0.15,
                    hint: v(0.0, 1.0, 0.0),
                    ..Panel::default()
                },
            );
        }
        // the long whiskers ("wires" at the sides of the mouth), curling back
        let w0 = uu(0.84) + v(0.7 * s, 0.0, 0.1);
        let qq = spline(
            &[
                w0,
                w0 + v(2.4 * s, -0.5, 0.9),
                w0 + v(4.4 * s, 1.0, 0.0),
                w0 + v(5.0 * s, 3.4, -2.0),
                w0 + v(6.4 * s, 4.6, -3.2),
                w0 + v(7.4 * s, 4.0, -2.2),
            ],
            7,
        );
        f.add(Tube::new(&qq, &linspace(0.62, cfg.r_haft(0.46), qq.len()).collect::<Vec<_>>(), false), 0.2);
        let c0 = ll(0.8) + v(0.2 * s, 0.2, -0.6);
        let qq = spline(&[c0, c0 + v(0.5 * s, 0.2, -1.6), c0 + v(0.9 * s, 0.9, -2.9), c0 + v(1.7 * s, 0.9, -3.7)], 6);
        f.add(Tube::new(&qq, &linspace(0.6, cfg.r_haft(0.45), qq.len()).collect::<Vec<_>>(), false), 0.2); // chin barbel
        for (u, l) in [(0.12, 1.5), (0.3, 1.25), (0.48, 1.0)] {
            // spines under the jaw
            let p = ll(u) + v(0.7 * s, 0.4, -0.4);
            f.add(Cone(p, p + v(0.7 * s, 0.9, -0.5).unit() * l, 0.55, 0.36), 0.2);
        }
    }
    // tongue lapping up the side of the moon
    let tg = [v(0.15, 0.2, -1.0), v(0.55, -0.35, -0.85), v(0.9, -0.6, -0.4), v(0.95, -0.75, 0.15), v(0.72, -0.95, 0.55)]
        .into_iter()
        .map(|q| MOON + q.unit() * (MOON_R + 0.12))
        .collect::<Vec<_>>();
    let qq = spline(&tg, 7);
    let rs = linspace(0.95, 0.75, qq.len() - 5).chain(linspace(0.7, 0.4, 5)).collect::<Vec<_>>();
    f.add(Tube::new(&qq, &rs, false), 0.1);
    bites
}

fn fluke(cfg: &Cfg, f: &mut Field, body: &Body) {
    let (p, back) = (body.p[0], -body.t[0]);
    let side = body.side[0];
    for s in [-1.0, 1.0] {
        let tips = vec![
            p + back * 1.6 + side * s * 6.0 + v(0.0, 0.0, 1.4),
            p + back * 2.9 + side * s * 4.5 + v(0.0, 0.0, 0.6),
            p + back * 2.7 + side * s * 2.5,
            p + back * 1.9 + side * s * 0.5,
        ];
        let a0 = p - back * 0.8;
        let mut rays = Vec::new();
        for (i, q) in tips.iter().copied().enumerate() {
            let qq = spline(&[a0, (a0 + q) * 0.5 - back * (0.5 - 0.15 * i as f64), q], 6);
            rays.push(polyline(&qq));
            f.add(Tube::new(&qq, &linspace(if i == 0 { 0.72 } else { 0.55 }, 0.4, qq.len()).collect::<Vec<_>>(), false), 0.2);
        }
        for ab in rays.windows(2) {
            web(
                f,
                &ab[0],
                &ab[1],
                Panel { t: cfg.fdm_min(0.75, 1.1), nu: 6, nv: 3, scallop: 0.12, sag: 0.1, hint: back, ..Panel::default() },
            );
        }
    }
}

/// Bangka with two outriggers: a paddler in the stern and a villager standing to beat a gong at the dragon.
fn boat(cfg: &Cfg, f: &mut Field) {
    let z = W + 0.75;
    let mm = rot(0.0, 0.0, BOAT_YAW) * rot(0.0, -5.0, 0.0); // bow (+x) up on the swell
    let c = v(BOAT[0], BOAT[1], z);
    let w = |q: V3| c + mm * q;
    let ll = 5.6;
    let hull = move |p: V3, grow: f64| {
        let V3([x, y, h]) = mm.inv(p - c);
        let t = (x.abs() / ll).clamp(0.0, 1.2);
        let beam = 1.45 * (1.0 - t.powf(2.4)).max(0.0).sqrt() + 0.02;
        let sheer = 0.9 + 1.0 * t.powf(2.5);
        let keel = -1.0 + 0.9 * t.powi(3);
        let e = ((h - keel) / (sheer - keel)).clamp(0.02, 1.0).powf(0.45);
        let side = (y.abs() - beam * e + grow) * 0.8;
        if grow != 0.0 {
            // the hollow: open at the top, bow and stern left solid
            return side.max(x.abs() - 3.9).max((h - 9.0).max((keel + grow - h) * 0.8));
        }
        side.max(x.abs() - 5.3).max((h - sheer).max((keel - h) * 0.8))
    };
    let wall = cfg.fdm_min(0.62, 0.8);
    let (lo, hi) = (c - V3::splat(6.6), c + V3::splat(6.6));
    f.add(Func(move |p| hull(p, 0.0), lo, hi), 0.0);
    f.sub(Func(move |p: V3| hull(p, wall).max(c[2] - 0.25 - p[2]), lo, hi), 0.05);
    for sg in [-1.0, 1.0] {
        f.add(Cone(w(v(5.0 * sg, 0.0, -0.1)), w(v(5.35 * sg, 0.0, 1.75)), 0.55, 0.5), 0.15); // stem posts
    }
    for x in [-2.7, 0.2, 2.6] {
        f.add(Cone(w(v(x, -1.3, 0.8)), w(v(x, 1.3, 0.8)), 0.4, 0.4), 0.08); // thwarts
    }
    for sg in [-1.0, 1.0] {
        for x in [-2.0, 2.1] {
            f.add(
                Tube::new(
                    &spline(&[w(v(x, 0.9 * sg, 0.95)), w(v(x, 2.3 * sg, 1.35)), w(v(x, 3.5 * sg, 0.1))], 5),
                    &vec![0.42; 11],
                    false,
                ),
                0.1,
            );
        }
        // outrigger float
        f.add(
            Tube::new(
                &spline(
                    &[w(v(-3.7, 3.5 * sg, 0.0)), w(v(0.0, 3.5 * sg, -0.05)), w(v(3.4, 3.5 * sg, 0.1)), w(v(4.4, 3.4 * sg, 0.6))],
                    5,
                ),
                &vec![0.48; 16],
                false,
            ),
            0.1,
        );
    }
    let up = v(0.0, 0.0, 1.0);
    let fw = mm * v(1.0, 0.0, 0.0);
    // paddler, sitting in the stern
    let b = w(v(-2.7, 0.0, 1.0));
    f.add(Cone(b, b + up * 1.7 + fw * 0.25, 0.78, 0.66), 0.15);
    let hd = b + up * 2.75 + fw * 0.35;
    f.add(Sphere(hd, 0.62), 0.12);
    f.add(Cone(hd + up * 0.35, hd + up * 1.0, 1.15, 0.36), 0.05); // salakot hat
    let (grip, blade) = (w(v(-2.2, -0.8, 2.7)), w(v(-3.2, -2.3, -0.5)));
    f.add(Cone(grip + (grip - blade) * 0.12, blade, 0.4, 0.4), 0.05);
    f.add(Ellipsoid(blade + v(0.0, 0.0, 0.4), v(0.7, 0.45, 1.1), mm), 0.1);
    for q in [grip, grip * 0.6 + blade * 0.4] {
        f.add(Tube::new(&[b + up * 1.6, (b + up * 1.6 + q) * 0.5 + fw * 0.35, q], &[0.42, 0.4, 0.42], false), 0.12);
    }
    // gong beater, standing amidships and turned to the dragon
    let b = w(v(1.2, 0.0, -0.1));
    let to = v(MOON[0] - b[0], MOON[1] + 6.0 - b[1], 0.0).unit();
    let rt = v(to[1], -to[0], 0.0);
    let hip = b + up * 2.5;
    for sg in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &[b + rt * 0.55 * sg, b + rt * 0.6 * sg + up * 1.3 + to * 0.2, hip + rt * 0.3 * sg],
                &[0.5, 0.47, 0.55],
                false,
            ),
            0.15,
        );
    }
    let ch = hip + up * 1.75 - to * 0.15;
    f.add(Cone(hip, ch, 0.72, 0.85), 0.2);
    f.add(Ring(hip + up * 0.1, up.unit(), 0.72, 0.24), 0.08);
    let hd = ch + up * 1.4 - to * 0.05;
    f.add(Sphere(hd, 0.64), 0.12);
    f.add(Sphere(hd - to * 0.2 + up * 0.18, 0.68), 0.08); // hair
    f.add(Ring(hd + up * 0.15, up.unit(), 0.62, 0.2), 0.05); // headcloth
    let g = ch + up * 1.5 - rt * 1.9 + to * 0.7;
    f.add(
        Tube::new(&[ch - rt * 0.7 + up * 0.2, ch - rt * 1.45 + up * 0.5 + to * 0.2, g + up * 0.7], &[0.45, 0.42, 0.42], false),
        0.12,
    );
    let gu = (rt * 0.75 + to * 0.65).unit();
    f.add(Cone(g - gu * 0.12, g + gu * 0.12, 0.6, 0.6), 0.0);
    f.add(
        Ellipsoid(g, v(1.35, 1.35, 0.45), {
            let (a, b, c) = frame(gu, UP);
            M3([a, b, c])
        }),
        0.05,
    );
    f.add(Ring(g + gu * 0.35, gu.unit(), 1.2, 0.36), 0.08);
    f.add(Sphere(g + gu * 1.2, 0.5), 0.1);
    let m = ch + rt * 1.9 + up * 1.7 + to * 0.3;
    f.add(Tube::new(&[ch + rt * 0.7 + up * 0.2, ch + rt * 1.6 + up * 0.5, m], &[0.45, 0.42, 0.42], false), 0.12);
    f.add(Cone(m, m + up * 1.4 - rt * 0.5, 0.38, 0.38), 0.05);
    f.add(Sphere(m + up * 1.5 - rt * 0.55, 0.62), 0.05);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2043;
    let mut rng = Rng::new(seed);
    let r_top = base_dims(50.0).2;
    let mut f = Field::new(v(-24.8, -r_top, H - 0.8), v(24.8, r_top, H + 37.0), cfg.vox(0.115));
    let (coils, neck) = (Body::new(&COILS, 15.0), Body::new(&NECK, 18.0));
    let holes = [coils.crossings(), neck.crossings()].concat();
    let sea = sea_height(&holes, seed);
    f.map(|p, _d| ((p[2] - sea(p[0], p[1])) * 0.8).max(H - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.3)));
    for (p, r) in holes {
        splash(&mut f, p, r, &mut rng);
    }
    coils.put(cfg, &mut f);
    neck.put(cfg, &mut f);
    fluke(cfg, &mut f, &coils);
    for s in [-1.0, 1.0] {
        wing(
            cfg,
            &mut f,
            s,
            [v(2.0, 6.0, W + 12.6), v(5.8, 8.2, W + 14.0), v(10.2, 8.8, W + 20.6)],
            &[v(14.6, 9.6, W + 30.0), v(20.2, 9.6, W + 26.0), v(21.6, 8.8, W + 19.4), v(17.6, 7.8, W + 13.6)],
            v(3.0, 7.0, W + 8.4),
            1.25,
        );
        wing(
            cfg,
            &mut f,
            s,
            [v(3.2, 6.6, W + 5.0), v(5.4, 5.4, W + 5.4), v(7.4, 4.2, W + 7.6)],
            &[v(10.0, 3.4, W + 11.0), v(11.8, 2.6, W + 8.0), v(10.6, 2.2, W + 4.6)],
            v(3.4, 6.2, W + 2.2),
            0.9,
        );
    }
    let bites = head(cfg, &mut f, seed);
    moon(&mut f, &bites, seed + 7); // after the head: its cracks start at the tooth marks
    boat(cfg, &mut f);
    let head_top = SKULL[2] + 3.6 - H;
    if cfg.fdm {
        f.map(|_, d| d - FDM_GROW);
    }
    f.floor(H - 0.6);
    f.fill_voids();
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = f.to_solid()?.simplify(cfg.vox(0.008));
    let m = largest(m);
    figure(bevel_base(50.0, cfg).union(&m), &[("head_top", head_top)])
}
