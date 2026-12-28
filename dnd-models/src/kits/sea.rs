//! Water: the heaving sea of Jörmungandr, from `detailed/jormungandr.py`, a fishing boat (`detailed/umibozu.py`), and
//! the webbed hands and weeds of water folk (`detailed/vodyanoy.py`).
use crate::geom::{M3, UP, V3, frame, linspace, modulo, rot, v};
use crate::kits::elemental::catmull;
use crate::kits::limbs::limb;
use crate::kits::monster::num::{Cells, arclen, gradient, interp3};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, Tube, add, smax, sub};
use crate::Cfg;
use std::f64::consts::PI;
use std::sync::Arc;

/// Heaving sea over the whole base top, with wave crests and foam rings where the tubes [(points, radii)]
/// break the surface at level w.
pub fn sea(cfg: &Cfg, h: f64, r_top: f64, w: f64, seed: u64, rng: &mut Rng, tubes: &[(&[V3], &[f64])], crests: usize) -> Field {
    let mut sea = Field::new(v(-r_top, -r_top, h - 0.8), v(r_top, r_top, h + 4.5), cfg.vox(0.13));
    let nz = Arc::new(Noise3::new(2.2, seed + 1));
    let nf = Arc::new(Noise3::new(0.8, seed + 2));
    let water = {
        let nf = nf.clone();
        let nz = nz.clone();
        move |p: V3| {
            let swell = 0.32 * (0.75 * p[0] + 0.35 * p[1] + 1.6 * nz.at(v(p[0], p[1], p[2] * 0.0))).sin()
                + 0.18 * (1.3 * p[1] - 0.5 * p[0]).sin()
                + 0.16 * nf.at(v(p[0], p[1], p[2] * 0.0));
            let rim = 0.5 * ((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 2.8)).max(0.0);
            (p[2] - (w - 0.15 + swell - rim)).max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.5))
        }
    };
    sea.add(Func(water, v(-r_top, -r_top, h - 0.7), v(r_top, r_top, w + 1.0)), 0.0);
    let wave = {
        let nf = nf.clone();
        move |p: V3| 0.3 * nf.at(p)
    };
    // wave crests: curled ridges inside and outside the ring
    for j in 0..crests {
        let a = j as f64 * 2.0 * PI / crests as f64 * 3.0 + rng.uniform(-0.3, 0.3);
        let rad = if j % 3 != 1 { [rng.uniform(3.0, 11.0), 8.0, 20.6][j % 3] } else { rng.uniform(4.0, 11.0) };
        let c = v(a.cos() * rad, a.sin() * rad, w);
        let yaw = a.to_degrees() + 90.0;
        sea.add(Displace(Ellipsoid(c, v(2.7, 0.9, 0.85), rot(0.0, 0.0, yaw)), wave.clone(), 0.3), 0.7);
        sea.add(
            Displace(
                Ellipsoid(c + v(0.0, 0.0, 0.55) - v(a.cos(), a.sin(), 0.0) * 0.35, v(1.7, 0.6, 0.55), rot(0.0, 0.0, yaw)),
                wave.clone(),
                0.3,
            ),
            0.35,
        );
    }
    // foam rings where coils break the surface
    for (p, r) in tubes {
        for i in 1..p.len() {
            let (a, b) = (p[i - 1], p[i]);
            if (a[2] - w) * (b[2] - w) < 0.0 {
                let q = a + (b - a) * (w - a[2]) / (b[2] - a[2]);
                sea.add(Displace(Ring(q, UP, r[i] + 0.75, 0.6), wave.clone(), 0.3), 0.35);
            }
        }
    }
    sea.map(|p, d| d.max(h - 0.6 - p[2]));
    sea.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.3)));
    sea.map(|_, d| if d == 0.0 { 1e-4 } else { d });
    sea
}

/// Lapstrake fishing boat of half length l in the frame m (u to the bow, v across, w up) about c, with its boatman
/// crouched against the forward thwart (`umibozu.py`).
pub fn boat(cfg: &Cfg, c: V3, m: M3, l: f64) -> Vec<Op> {
    let wall = cfg.pick(0.8, 1.6);
    let hull = move |p: V3| {
        let V3([u, vv, w]) = m.inv(p - c);
        let t = (u / l).clamp(-1.0, 1.0);
        let half = 2.75 * if t > -0.2 { (1.0 - ((t + 0.2) / 1.2).powi(2)).clamp(0.0, 1.0).sqrt() } else { 1.0 - 0.35 * (t + 0.2).powi(2) };
        let keel = -1.7 + 1.5 * t.clamp(0.0, 1.0).powi(3); // the forefoot rises to the stem
        let top = 1.15 + 1.35 * (t + 0.1).clamp(0.0, 2.0).powi(2) + 0.3 * t * t;
        let q = ((w - keel) / (top - keel).max(0.3)).clamp(0.0, 1.0);
        let lap = 0.16 * (1.0 - modulo(q * 4.0, 1.0));
        let hb = half * q.powf(0.42);
        let out = smax(smax(vv.abs() - hb - lap, keel - w, 0.1), (w - top).max(u.abs() - l), 0.1);
        let inn = (vv.abs() - hb + wall).max(keel + 0.9 - w).max((u + 0.2).abs() - l + wall + 0.2);
        smax(out, -inn, 0.1) * 0.75
    };
    let pp = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    let mut ops = vec![
        add(Func(hull, c - V3::splat(l + 1.5), c + V3::splat(l + 1.5)), 0.0),
        add(
            Tube::new(
                &[pp(l * 0.86, 0.0, -0.4), pp(l * 0.97, 0.0, 1.2), pp(l * 1.04, 0.0, 3.4)],
                &cfg.choose([0.5, 0.5, 0.42], [0.65, 0.65, 0.6]),
                false,
            ),
            0.12,
        ), // stem post
    ];
    for u in [-1.2, 3.3] {
        // thwarts
        let hw = 2.75 * (1.0 - ((u / l + 0.2) / 1.2f64).powi(2)).sqrt() - 0.2;
        ops.push(add(Tube::new(&[pp(u, -hw, 0.75), pp(u, hw, 0.75)], &[cfg.pick(0.42, 0.56); 2], false), 0.08));
    }
    let mast = [pp(1.9, 0.0, -0.9), pp(1.75, 0.1, 3.0), pp(1.6, 0.2, 5.0)];
    ops.push(add(Tube::new(&mast, &[0.5, 0.46, 0.42], false), 0.12)); // snapped mast
    for [a, b, h] in [[0.22, 0.1, 6.1], [-0.2, -0.12, 5.7], [0.0, 0.26, 5.5]] {
        let (p, q) = (pp(1.6 + a * 0.5, 0.2 + b * 0.5, 4.7), pp(1.55 + a, 0.2 + b, h));
        ops.push(add(Cone(p, q, cfg.r_feature(0.3), cfg.r_feature(0.2)), 0.05));
    }
    // the boatman, his hat tipped back to look up
    let k = pp(3.7, 0.1, 0.9);
    ops.push(add(Ellipsoid(k + UP * 0.5, v(0.95, 0.9, 1.35), M3::ID), 0.15));
    ops.push(add(Sphere(k + UP * 2.0, 0.66), 0.12));
    for sx in [-1.0, 1.0] {
        // arms flung over the head
        let sh = k + UP * 1.25 + m.0[1] * 0.75 * sx;
        let arm = [sh, sh + m.0[1] * 0.75 * sx + UP * 0.5, sh + m.0[1] * 0.45 * sx + UP * 1.55 - m.0[0] * 0.5];
        ops.push(add(Tube::new(&arm, &[cfg.r_feature(0.36); 3], false), 0.1));
    }
    let ax = v(0.3, -0.25, 1.0).unit();
    let (e1, e2, e3) = frame(ax, UP);
    for i in 0..6 {
        // conical straw hat, stepped by its courses
        let r = 1.5 - 0.23 * i as f64;
        ops.push(add(Ellipsoid(k + UP * 2.35 + ax * 0.2 * i as f64, v(r, r, 0.3), M3([e1, e2, e3])), 0.05));
    }
    ops
}

/// Solid along a curve (`Sweep` of `detailed/merfolk_wavebender_crest.py`): `section(u, a, b)` is the distance to the
/// cross-section at the fraction u of the length, a along the width axis and b along the thickness axis.
pub struct Swept<F> {
    /// Points 0.08 mm apart, and the frames there: along the curve, across it (width) and through it (thickness).
    pub line: Vec<V3>,
    pub frames: Vec<M3>,
    cells: Cells,
    len: f64,
    reach: f64,
    section: F,
}

impl<F: Fn(f64, f64, f64) -> f64 + Send + Sync> Swept<F> {
    /// `hint(u)` is the wanted width axis, `reach` bounds the size of the section.
    pub fn new(ctrl: &[V3], section: F, hint: impl Fn(f64) -> V3, reach: f64) -> Swept<F> {
        let c = catmull(ctrl, 40);
        let s = arclen(&c);
        let len = s[s.len() - 1];
        let n = (len / 0.08) as usize;
        let line: Vec<V3> = linspace(0.0, len, n).map(|x| interp3(x, &s, &c)).collect();
        let frame = |(u, t): (f64, V3)| {
            let (t, w) = (t.unit(), hint(u));
            let w = (w - t * w.dot(t)).unit();
            M3([t, w, t.cross(w)])
        };
        let frames = linspace(0.0, 1.0, n).zip(gradient(&line)).map(frame).collect();
        Swept { cells: Cells::new(&line, 0.5), line, frames, len, reach, section }
    }
    /// Index of the place at the fraction u.
    pub fn index(&self, u: f64) -> usize {
        (u.clamp(0.0, 1.0) * (self.line.len() - 1) as f64).round_ties_even() as usize
    }
}

impl<F: Fn(f64, f64, f64) -> f64 + Send + Sync> Prim for Swept<F> {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.line.iter().fold((self.line[0], self.line[0]), |(a, b), &p| (a.min(p), b.max(p)));
        (lo - V3::splat(self.reach), hi + V3::splat(self.reach))
    }
    fn at(&self, p: V3) -> f64 {
        let [(i, far)] = self.cells.nearest_within::<1>(p, self.reach + 1.5);
        if far > self.reach + 1.5 {
            return 50.0;
        }
        let last = self.line.len() - 1;
        let V3([t, a, b]) = self.frames[i].inv(p - self.line[i]);
        let d = (self.section)((self.len * i as f64 / last as f64 + t) / self.len, a, b);
        d.max(if i == 0 { -t } else if i == last { t } else { -9.0 }) // flat ends
    }
}

/// Slender webless hand: d along the fingers, palm the way the palm faces, thumb the side the thumb is on.
/// Returns the middle of the palm.
#[allow(clippy::too_many_arguments)]
pub fn hand(cfg: &Cfg, ops: &mut Vec<Op>, wrist: V3, d: V3, palm: V3, thumb: V3, curl: f64, spread: f64, s: f64) -> V3 {
    let d = d.unit();
    let palm = (palm - d * palm.dot(d)).unit();
    let t = d.cross(palm);
    let t = if t.dot(thumb) > 0.0 { t } else { -t };
    let c = wrist + d * 0.75 * s;
    ops.push(add(Ellipsoid(c, v(0.72, 0.42, 0.9) * s, M3([t, palm, d])), 0.2));
    let r = cfg.r_feature(0.3);
    let ls = if cfg.fdm { &[1.25, 1.45, 1.15][..] } else { &[1.25, 1.4, 1.3, 1.05] }; // room for a gap between thicker fingers
    for (i, l_) in ls.iter().enumerate() {
        let k = 0.6 - 1.2 * i as f64 / (ls.len() as f64 - 1.0);
        let a = c + (d * 0.55 + t * k) * s;
        let b = a + (d * *l_ * 0.55 + t * k * 0.5 * spread + palm * curl * 0.35) * s;
        let e = b + (d * *l_ * 0.5 * (1.0 - 0.5 * curl) + t * k * 0.45 * spread + palm * curl * 0.7) * s;
        ops.push(add(limb(&[a, b, e], &[r * 1.05, r, r * 0.95], 4), 0.06));
    }
    let a = c + (t * 0.45 - d * 0.4) * s;
    ops.push(add(
        limb(&[a, a + (t * 0.6 + d * 0.45 + palm * 0.3) * s, a + (t * 0.75 + d * 1.0 + palm * 0.6) * s], &[r * 1.15, r * 1.05, r], 4),
        0.08,
    ));
    c
}

/// Sizes of a webbed hand or foot (`web`).
#[derive(Clone, Copy)]
pub struct Web {
    pub length: f64,
    pub fingers: usize,
    /// They are fanned over this angle to either side (radians).
    pub spread: f64,
    /// Height of the heel.
    pub heel: f64,
    /// The sheet bends down by curl * r^2.
    pub curl: f64,
    /// Thickness of the sheet above and below the middle, and height of the finger bones on it.
    pub sheet: f64,
    pub under: f64,
    pub bone: f64,
}

/// A webbed hand or foot: finger bones on a web whose edge is scalloped between them. c: heel; columns of m: forward, side,
/// normal.
pub fn web(cfg: &Cfg, c: V3, m: M3, w: Web) -> impl Prim + 'static {
    let l = w.length;
    let (sheet, bone, under) = (cfg.pick(w.sheet, w.sheet + 0.2), cfg.pick(w.bone, w.bone + 0.1), cfg.pick(w.under, w.under + 0.2));
    let places = linspace(-w.spread, w.spread, w.fingers).zip(linspace(-1.0, 1.0, w.fingers));
    let fingers = places.map(|(t, u)| (t, l * (1.0 - 0.14 * u.abs().powf(1.5)))).collect::<Vec<_>>();
    let wd = 0.085 * l + 0.1;
    let shape = move |p: V3| {
        let q = m.inv(p - c);
        let (r, t) = ((q[0] * q[0] + q[1] * q[1]).sqrt() + 1e-6, q[1].atan2(q[0]));
        let (mut ridge, mut edge) = (0.0_f64, 0.74 * l);
        for &(ti, li) in &fingers {
            let off = r * (t - ti).clamp(-1.5, 1.5).sin().abs();
            let knuckle = 1.0 + 0.35 * (-((r / li - 0.5) / 0.08).powi(2)).exp() + 0.35 * (-((r / li - 0.93) / 0.08).powi(2)).exp();
            ridge = ridge.max((-(off / wd).powi(2)).exp() * bone * knuckle);
            edge = edge.max(0.74 * l + (li - 0.74 * l) * (-(off / (1.5 * wd)).powi(2)).exp());
        }
        let h = q[2] + w.curl * r * r;
        let past = t.abs() - w.spread;
        let side = match past {
            past if past > 1.57 => r - wd,
            past if past > 0.0 => r * past.min(1.57).sin() - wd,
            _ => -wd,
        };
        let top = h - sheet - ridge - w.heel * (-(r / (0.36 * l)).powi(2)).exp();
        smax(smax(smax(top, r - edge, 0.25), side, 0.2), -h - under, 0.2) * 0.7
    };
    let e = V3::splat(l + 0.8);
    Func(shape, c - e, c + e)
}

/// How a strand falls: by its weight (`sag`), in `steps`, in waves of a height and phase.
pub struct Fall {
    pub sag: f64,
    pub steps: usize,
    pub wave: f64,
    pub phase: f64,
}

/// Points of a strand from p along d, falling under its weight and lying `lift` above the surface of the field.
pub fn drape(f: &Field, p: V3, d: V3, length: f64, lift: f64, fall: Fall) -> Vec<V3> {
    let mut d = d.unit();
    let side = d.cross(v(0.03, 0.02, 1.0)).unit();
    let step = length / fall.steps as f64;
    let mut pts = vec![p];
    for i in 0..fall.steps {
        let last = pts[i];
        d = (d + v(0.0, 0.0, -fall.sag) + side * (fall.wave * (fall.phase + 1.5 * i as f64).cos())).unit();
        let mut q = last + d * step;
        for _ in 0..4 {
            let above = f.sample(q);
            if above >= lift {
                break;
            }
            let near = |p: V3| f.sample(p).clamp(-3.0, 3.0);
            let g = V3([v(0.12, 0.0, 0.0), v(0.0, 0.12, 0.0), v(0.0, 0.0, 0.12)].map(|a| near(q + a) - near(q - a)));
            if g.len() < 1e-6 {
                break;
            }
            q = q + g.unit() * (lift - above).min(0.6);
        }
        d = (q - last).unit();
        pts.push(q);
    }
    pts
}

/// A lock of weed or wet hair: full in the middle, pointed at the end.
pub fn strand(pts: &[V3], r: f64, tip: f64) -> Tube {
    let rs = linspace(0.0, 1.0, pts.len()).map(|q| tip + (r - tip) * (1.15 * (1.0 - q.powf(2.2))).clamp(0.0, 1.0));
    limb(pts, &rs.collect::<Vec<_>>(), 3)
}

/// Herring gull standing at `foot`, facing -Y turned by `yaw` degrees, its bill closed (`fisherman.py`). At s = 1 its head is
/// 3.3 mm high and its bill ends 2.55 mm in front of `foot`.
pub fn gull(cfg: &Cfg, foot: V3, yaw: f64, s: f64) -> Vec<Op> {
    let l = Local { c: foot, r: rot(0.0, 0.0, yaw), s };
    let mut ops = vec![
        add(l.ell(v(0.0, 0.2, 1.5), v(0.95, 1.65, 0.95), rot(-14.0, 0.0, 0.0)), 0.0),
        add(l.ball(v(0.0, -1.05, 2.65), v(0.62, 0.72, 0.65)), 0.4),
        add(Cone(l.p(v(0.0, -1.55, 2.6)), l.p(v(0.0, -2.55, 2.45)), 0.3, cfg.r_feature(0.16)), 0.08),
        add(l.sphere(v(0.0, -2.45, 2.35), cfg.pick(0.17, 0.26)), 0.05),
        add(l.cuboid(v(0.0, 2.05, 1.15), v(0.5, 0.9, cfg.pick(0.3, 0.42)), cfg.pick(0.15, 0.2), rot(-12.0, 0.0, 0.0)), 0.15),
    ]; // hooked bill tip / gonys
    for s in [-1.0, 1.0] {
        ops.push(add(
            l.ell(v(s * 0.78, 0.55, 1.6), v(cfg.pick(0.32, 0.44), 1.85, 0.7), rot(-10.0, 0.0, s * 4.0)),
            cfg.pick(0.05, 0.3),
        ));
        ops.push(add(l.sphere(v(s * 0.5, -1.25, 2.85), 0.15), 0.03));
        ops.push(add(
            Cone(l.p(v(s * 0.4, 0.05, 0.9)), l.p(v(s * 0.42, -0.1, -0.05)), cfg.pick(0.3, 0.4), cfg.pick(0.3, 0.4)),
            0.1,
        ));
        ops.push(add(l.cuboid(v(s * 0.42, -0.45, 0.06), v(0.4, 0.55, 0.12), 0.1, M3::ID), 0.05)); // webbed foot
        if !cfg.fdm {
            for k2 in 0..3 {
                ops.push(sub(
                    Cone(
                        l.p(v(s * 1.1, 0.0 + 0.5 * k2 as f64, 1.85 - 0.1 * k2 as f64)),
                        l.p(v(s * 1.0, 1.0 + 0.5 * k2 as f64, 1.3 - 0.1 * k2 as f64)),
                        0.08,
                        0.08,
                    ),
                    0.03,
                )); // wing feather edges
            }
        }
    }
    ops
}
