//! Gibbering Mouther, Medium, 25 mm base: rearing over a friar sunk to the ribs in the floor, licking his tonsure.
use crate::bases::base_dims;
use crate::geom::{M3, V3, interp, linspace, modulo, rot, v};
use crate::kits::common::arclen;
use crate::kits::limbs::limb;
use crate::kits::monster::num::FieldExt;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{SKEW, axes, lay, on};
use crate::kits::robed;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Op;
use crate::sdf::{Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const VOX: f64 = 0.09;
const FRIAR: V3 = v(-2.9, -7.0, 0.0);
static HEAD: LazyLock<V3> = LazyLock::new(|| FRIAR + v(0.1, -0.35, 9.5));
const AXIS: [V3; 6] =
    [v(0.0, 1.6, 3.4), v(4.0, 1.4, 3.6), v(8.0, 1.0, 3.7), v(12.0, 0.8, 2.9), v(15.5, 0.6, 1.5), v(18.0, 0.6, 0.6)];
const EAR_POD: [V3; 5] = [v(6.2, 0.6, 2.2), v(7.0, -4.2, 2.8), v(6.2, -7.2, 5.2), v(4.7, -7.8, 7.6), v(3.1, -7.8, 8.9)];
const BOOK_POD: [V3; 4] = [v(6.0, 1.0, 1.6), v(8.5, -1.4, 1.9), v(8.6, -3.5, 2.6), v(7.7, -5.0, 2.8)];
const LEFT_POD: [V3; 4] = [v(-4.0, 3.0, 2.2), v(-7.6, 0.8, 2.0), v(-9.0, -2.0, 2.6), v(-8.6, -3.7, 3.9)];
const EAR_R: [f64; 5] = [2.6, 1.9, 1.55, 1.45, 1.7];
const BOOK_R: [f64; 4] = [2.6, 2.0, 1.8, 1.85];
const LEFT_R: [f64; 4] = [2.8, 2.0, 1.6, 1.75];

/// Field in which every part is evaluated `reach` past its surface, so that later soft blends find it.
struct Flesh {
    f: Field,
    reach: f64,
}

impl Flesh {
    fn new(cfg: &Cfg, top: f64, reach: f64) -> Flesh {
        Flesh { f: yokai::new_field(cfg, 25.0, top, VOX), reach }
    }
    fn add(&mut self, prim: impl Prim, k: f64) {
        self.f.add(Wide(prim, 1.5 * self.reach), k);
    }
    fn sub(&mut self, prim: impl Prim, k: f64) {
        self.f.sub(Wide(prim, 1.5 * self.reach), k);
    }
    fn add_all(&mut self, ops: Vec<Op>) {
        let wide = |op: Op| Op { cut: op.cut, prim: Box::new(Wide(op.prim, 1.5 * self.reach)), k: op.k };
        self.f.apply_ops(&ops.into_iter().map(wide).collect::<Vec<_>>());
    }
}

impl std::ops::Deref for Flesh {
    type Target = Field;
    fn deref(&self) -> &Field {
        &self.f
    }
}

/// A part with a wider margin round its box.
struct Wide<P>(P, f64);

impl<P: Prim> Prim for Wide<P> {
    fn bbox(&self) -> (V3, V3) {
        self.0.bbox()
    }
    fn at(&self, p: V3) -> f64 {
        self.0.at(p)
    }
    fn pad(&self) -> f64 {
        self.0.pad() + self.1
    }
}

/// The middle of the body at height z.
fn mid(z: f64) -> V3 {
    let at = |k: usize| interp(z, &AXIS.map(|q| q[0]), &AXIS.map(|q| q[k]));
    v(at(1), at(2), z)
}

/// Direction by azimuth (0 = front, positive toward x > 0) and elevation, degrees.
fn dir(az: f64, el: f64) -> V3 {
    let (a, e) = (az.to_radians(), el.to_radians());
    v(a.sin() * e.cos(), -a.cos() * e.cos(), e.sin())
}

fn floor(cfg: &Cfg, g: &mut Flesh, seed: u64) {
    let (n1, n2, n3) = (Noise3::new(2.6, seed), Noise3::new(0.7, seed + 1), Noise3::new(3.2, seed + 2));
    let jw = cfg.pick(0.26, 0.38);
    let fn_ = move |p: V3| {
        let rr = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let soft = ((11.6 - rr) / 5.0).clamp(0.0, 1.0); // 0: still stone, 1: dough
        let (dx, dy) = (p[0] - FRIAR[0], p[1] - FRIAR[1]);
        let r = (dx * dx + dy * dy).sqrt() + 1e-06;
        let tw = 0.95 * (-r / 3.6).exp() * ((11.8 - rr) / 2.5).clamp(0.0, 1.0); // the joints are dragged round him
        let (c, s) = (tw.cos(), tw.sin());
        let (x, y) = (FRIAR[0] + c * dx - s * dy, FRIAR[1] + s * dx + c * dy);
        let (x, y) = (x + (0.1 + 0.75 * soft) * n3.at(v(p[0], p[1], 0.0)), y + (0.1 + 0.75 * soft) * n3.at(v(p[0], p[1], 9.0)));
        let (x, y) = (0.96 * x + 0.28 * y, -0.28 * x + 0.96 * y);
        let row = ((y + 0.6) / 4.2).floor();
        let vv = ((y + 0.6) / 4.2 - row - 0.5) * 4.2;
        let u = (modulo((x + 2.4 * modulo(row, 2.0)) / 5.0, 1.0) - 0.5) * 5.0;
        let e = (2.1 - vv.abs()).min(2.5 - u.abs());
        let j = (1.0 - e / (jw + 0.35 * soft)).clamp(0.0, 1.0).powf(1.3);
        let h =
            0.6 - 0.36 * j + 0.07 * n1.at(v(p[0], p[1], 0.0)) + cfg.pick(0.05, 0.0) * (1.0 - soft) * n2.at(v(p[0], p[1], 0.0));
        let fall = (-(r - 2.6).clamp(0.0, 9.0) / 2.6).exp();
        let h = h + cfg.pick(0.3, 0.34) * fall * (2.0 * PI * (r - 2.7) / 1.5).cos() - 0.35 * (-((r - 2.9) / 0.8).powi(2)).exp();
        (p[2] - h * ((11.45 - rr) / 0.8).clamp(0.0, 1.0)) * 0.75
    };
    g.add(Func(fn_, v(-12.5, -12.5, -0.7), v(12.5, 12.5, 1.9)), 0.0);
}

fn blisters(cfg: &Cfg, g: &mut Flesh, _rng: &mut Rng) {
    for (x, y, r) in [
        (-6.9, -8.0, 0.95),
        (3.2, -10.3, 0.6),
        (-0.9, -10.6, 0.5),
        (-8.5, -6.7, 0.6),
        (-9.6, 3.2, 0.9),
        (-10.1, 1.4, 0.55),
        (-8.6, 5.6, 0.6),
        (9.9, 2.6, 0.8),
        (10.3, 0.9, 0.5),
        (-5.4, -9.9, 0.55),
        (7.6, 7.6, 0.7),
        (0.2, -10.9, 0.45),
        (-10.6, -1.0, 0.5),
    ] {
        let p = lay(&g, x, y, -0.1, 9.0);
        g.add(Ellipsoid(p, v(r, r, r * 0.85), M3::ID), 0.3);
        if r > 0.75 {
            // burst
            let q = p + v(0.1, -0.2, r * 0.9);
            g.sub(Sphere(q, r * 0.5), 0.08);
            g.add(Ring(q - v(0.0, 0.0, 0.12), v(0.1, -0.2, 1.0).unit(), r * 0.62, cfg.pick(0.32, 0.5)), 0.12);
        }
    }
}

fn mass(cfg: &Cfg, f: &mut Flesh, seed: u64) {
    let lobes = vec![
        (v(1.5, 3.4, 1.8), v(8.4, 7.4, 3.6), 0.0),
        (v(-3.6, 5.0, 4.6), v(4.6, 4.6, 4.0), 0.0),
        (v(5.6, 3.6, 4.6), v(4.6, 5.0, 3.6), 0.0),
        (v(1.2, 4.6, 7.4), v(6.2, 5.6, 4.2), 0.0),
        (v(-1.6, 2.6, 10.4), v(4.6, 4.7, 3.2), 0.0),
        (v(3.6, 3.0, 10.8), v(4.2, 4.8, 3.2), 0.0),
        (v(0.8, 0.9, 14.2), v(5.5, 4.9, 3.9), -14.0),
        (v(0.2, 1.2, 17.2), v(3.9, 3.7, 2.9), -10.0),
        (v(3.2, 2.2, 17.0), v(2.4, 2.5, 2.3), 0.0),
    ];
    for (i, (c, r, rx)) in lobes.iter().copied().enumerate() {
        f.add(Ellipsoid(c, r, rot(rx, 0.0, 0.0)), if i == 0 { 0.0 } else { 0.75 });
    }
    // rolls of slack flesh hanging one over the other
    for [z, a0, a1, r, sag] in [
        [3.4, 20.0, 120.0, 1.5, 0.9],
        [4.4, -150.0, -62.0, 1.4, 0.9],
        [6.6, 35.0, 170.0, 1.35, 1.1],
        [7.4, -175.0, -50.0, 1.3, 1.0],
        [9.7, 48.0, 150.0, 1.2, 0.9],
        [10.4, -140.0, -48.0, 1.15, 0.9],
        [12.4, 70.0, 185.0, 1.1, 0.7],
        [13.0, 190.0, 285.0, 1.05, 0.7],
        [2.2, 130.0, 215.0, 1.4, 0.5],
    ] {
        let mut pp = Vec::new();
        for t in linspace(0.0, 1.0, 8) {
            let q = on(f, mid(z), dir(a0 + (a1 - a0) * t, 0.0), -0.55, 12.0);
            pp.push(q - v(0.0, 0.0, sag * (PI * t).sin()));
        }
        f.add(Wide(limb(&pp, &[0.5, r, r * 1.08, r, 0.5], 4), 2.6), 0.3);
    }
    // pseudopods
    f.add(Wide(limb(&EAR_POD, &EAR_R, 7), 2.6), 0.9);
    f.add(Wide(limb(&BOOK_POD, &BOOK_R, 7), 2.6), 0.9);
    f.add(Wide(limb(&LEFT_POD, &LEFT_R, 7), 2.6), 0.9);
    let n4 = Noise3::new(0.5, seed + 6);
    let (n0, n1, n2) = (Noise3::new(3.0, seed + 3), Noise3::new(1.3, seed + 4), Noise3::new(2.2, seed + 5));
    let (crease, pores) = (cfg.pick(0.3, 0.24), cfg.pick(0.06, 0.0));
    f.f.map(|p, d| {
        if d.abs() >= 1.5 {
            return d;
        }
        let V3([x, y, z]) = p;
        let wx = x + 0.8 * n2.at(p);
        // soft wrinkles, mostly level
        let fold = (-(n1.at(v(0.55 * wx, 0.55 * y, 1.25 * z + 0.6 * n2.at(v(y, z, x)))) / 0.2).powi(2)).exp();
        d - (0.3 * n0.at(v(x, y, 0.8 * z)) - crease * fold + pores * n4.at(p))
    });
}

/// How a mouth looks: half width and half height, turn in its plane, fangs or human teeth and their size, thickness of the lips,
/// depth (from the size if not given), smile (> 0 lifts the corners), swelling round it and strings of spit.
#[derive(Clone, Copy)]
struct Mouth {
    w: f64,
    h: f64,
    roll: f64,
    fangs: bool,
    tooth: f64,
    lip: f64,
    depth: Option<f64>,
    tongue: bool,
    smile: f64,
    swell: f64,
    spit: usize,
}

const MOUTH: Mouth = Mouth {
    w: 1.0,
    h: 1.0,
    roll: 0.0,
    fangs: false,
    tooth: 1.0,
    lip: 0.42,
    depth: None,
    tongue: false,
    smile: 0.0,
    swell: 0.3,
    spit: 0,
};

/// Mouth at p facing n. Lips follow the surface.
fn mouth(cfg: &Cfg, f: &mut Flesh, rng: &mut Rng, p: V3, n: V3, look: Mouth) -> Local {
    let Mouth { w, h, roll, fangs, tooth, lip, depth, tongue, smile, swell, spit } = look;
    let n = n.unit();
    let up = if n[2].abs() < 0.95 { (v(0.0, 0.0, 1.0) - n * n[2]).unit() } else { (v(0.0, 1.0, 0.0) - n * n[1]).unit() };
    let uu = up.cross(n);
    let (c, s) = (roll.to_radians().cos(), roll.to_radians().sin());
    let (uu, vv) = (uu * c + up * s, up * c - uu * s);
    let ll = Local { c: p, r: M3([uu, vv, n]), s: 1.0 };
    let depth = depth.unwrap_or(0.8 * w.min(2.4 * h) + 0.5);
    let lip = lip.max(cfg.pick(0.4, 0.55));
    let nn = 28;
    let tt = linspace(0.0, 2.0 * PI, nn + 1).collect::<Vec<_>>();
    let rim = |t: f64, k: f64| {
        let (x, y) = (k * t.cos(), k * t.sin());
        v(w * x, h * y * (1.0 - 0.18 * x * x) + smile * h * (x * x - 0.4), 0.0)
    };
    let mut zr = Vec::new();
    for t in tt[..tt.len() - 1].iter().copied() {
        let q = ll.p(rim(t, 1.06));
        let s0 = f.surface_point(q - n * 1.6, n, 3.4);
        zr.push(s0.map_or(0.0, |s0| (s0 - p).dot(n).clamp(-0.7, 0.9)));
    }
    let near = |i: usize| (zr[(i + nn - 1) % nn] + zr[i % nn] + zr[(i + 1) % nn]) / 3.0;
    let zr: Vec<f64> = (0..=nn).map(near).collect();
    let zat = |t: f64| interp(modulo(t, 2.0 * PI), &tt, &zr);
    let at = |t: f64, k: f64, dz: f64| ll.p(rim(t, k) + v(0.0, 0.0, zat(t) + dz));
    // muzzle
    f.add(
        limb(&tt.iter().copied().map(|t| at(t, 1.12, -0.25 * lip)).collect::<Vec<_>>(), &[lip * 1.5, lip * 1.7, lip * 1.5], 3),
        swell + 0.25,
    );
    let hole = move |p: V3| {
        let V3([x, y, z]) = ll.r.inv(p - ll.c);
        let k = 1.0 - 0.5 * (-(z + 0.4) / depth).clamp(0.0, 1.0).powf(1.5);
        let yy = y - smile * h * ((x / w).powi(2) - 0.4);
        let q = ((x / (w * k)).powi(2) + (yy / (h * k * (1.0 - 0.18 * (x / w).clamp(-1.0, 1.0).powi(2)))).powi(2)).sqrt();
        smax((q - 1.0) * w.min(h) * 0.8, -depth - z, 0.3) * 0.85
    };
    let b = w.max(h) + depth + 1.2;
    f.sub(Func(hole, ll.c - V3::splat(b), ll.c + V3::splat(b)), 0.12);
    f.add(
        limb(
            &tt.iter().copied().map(|t| at(t, 1.05, 0.0)).collect::<Vec<_>>(),
            &linspace(0.0, 2.0 * PI, 57).map(|t| lip * (1.0 + 0.14 * (7.0 * t + w).sin())).collect::<Vec<_>>(),
            4,
        ),
        0.1,
    );
    if lip >= 0.5 && !cfg.fdm {
        // puckers
        let m = (2.0 * PI * w.hypot(h) / (2.3 * lip).max(1.05)) as usize;
        for j in 0..m {
            let t = 2.0 * PI * (j as f64 + rng.uniform(-0.25, 0.25)) / m as f64;
            let o = (ll.r * rim(t, 1.0)).unit();
            let q = at(t, 1.05, 0.0);
            f.sub(
                limb(
                    &[0.35_f64, 0.9, 1.45, 2.0, 2.5]
                        .into_iter()
                        .map(|e| q + (o * e.cos() + n * e.sin()) * lip * 1.18)
                        .collect::<Vec<_>>(),
                    &[0.12, 0.3 * lip + 0.04, 0.12],
                    2,
                ),
                0.5 * lip,
            );
        }
    }
    for sg in [-1.0, 1.0] {
        let ts = linspace(18.0_f64.to_radians(), 162.0_f64.to_radians(), 13).map(|ttt| ttt * sg).collect::<Vec<_>>();
        // gum
        f.add(
            limb(
                &ts.iter().copied().map(|t| at(t, 0.93, -0.55 * lip - 0.15)).collect::<Vec<_>>(),
                &vec![cfg.pick(0.26, 0.4); 2],
                2,
            ),
            0.12,
        );
        let tw = ((if fangs { 0.72 } else { 0.62 }) * tooth).max(cfg.pick(0.8, 1.3));
        let arc = arclen(&ts.iter().map(|t| at(*t, 0.86, 0.0)).collect::<Vec<_>>());
        let m = ((arc[arc.len() - 1] / tw) as usize).max(2);
        for j in 0..m {
            let t = interp((j as f64 + 0.5) / m as f64 * arc[arc.len() - 1], &arc, &ts);
            if rng.unit() < 0.07 {
                continue; // a gap
            }
            let q = at(t, 0.87, -0.3 * lip - 0.1);
            let d =
                (ll.r * rim(t, 1.0) * -0.35 - ll.r.0[1] * sg * h * 0.9 + n * 0.12 + ll.r.0[0] * rng.normal(0.0, 0.1) * h).unit();
            let ln = (h * 0.62).min((if fangs { 1.25 } else { 0.95 }) * tooth) * rng.uniform(0.85, 1.15);
            let sd = d.cross(n).unit();
            if !fangs {
                let mm = M3([sd, d.cross(sd), d]);
                f.add(
                    Cuboid(
                        q + d * ln * 0.4,
                        v(tw * 0.41, cfg.pick(0.33, 0.54).max(0.24 * tooth), ln * 0.62),
                        0.14 * tooth.min(1.0),
                        mm,
                    ),
                    0.03,
                );
            } else {
                f.add(
                    limb(
                        &[q - d * 0.2, q + d * ln * 0.5, q + d * ln],
                        &[(tw * 0.44).max(cfg.pick(0.42, 0.58)), cfg.pick(0.37, 0.56), cfg.pick(0.32, 0.53)],
                        3,
                    ),
                    0.05,
                );
            }
        }
    }
    if tongue {
        f.add(ll.ell(v(0.1 * w, -0.5 * h, -0.5 * depth), v(0.6 * w, 0.42 * h, 0.75 * depth), M3::ID), 0.1);
        f.sub(
            ll.cone(v(0.1 * w, -0.02 * h, -0.8 * depth), v(0.1 * w, -0.1 * h, 0.1), cfg.pick(0.14, 0.2), cfg.pick(0.14, 0.2)),
            0.12,
        );
    }
    for j in 0..spit {
        // strings of drool from the lower lip
        let t = [-62.0_f64, -118.0, -95.0][j].to_radians();
        let q = at(t, 1.12, 0.35 * lip);
        let ln = v(2.0, 1.3, 1.7)[j];
        let s0 = f.surface_point(q + n * 0.15 - v(0.0, 0.0, ln) - n * 1.5, n, 3.5);
        let e = s0.unwrap_or(q - v(0.0, 0.0, ln));
        f.add(
            limb(&[q, q * 0.5 + e * 0.5 + n * 0.1, e], &[cfg.pick(0.34, 0.54), cfg.pick(0.31, 0.54), cfg.pick(0.34, 0.54)], 4),
            0.12,
        );
        f.add(Sphere(e, cfg.pick(0.4, 0.55)), 0.1);
    }
    ll
}

/// Lidded eye on the surface at p: ball, drilled pupil, two thick lids.
fn eye(cfg: &Cfg, f: &mut Flesh, p: V3, n: V3, r: f64, look: V3, wide: f64, roll: f64) {
    let n = n.unit();
    let mm = axes(n, v(0.05, 0.1, 1.0)) * rot(0.0, 0.0, roll);
    let b = p + n * r * 0.12;
    f.add(Sphere(p - n * r * 0.38, r * 1.34), 0.4);
    f.sub(Sphere(b, r * 1.03), 0.05);
    f.add(Sphere(b, r), 0.0);
    let mut d = (n * 0.9 + (look - b).unit() * 0.8).unit();
    if n.dot(d) < 0.72 {
        d = (n + d * 0.6).unit();
    }
    let w = (0.3 * r).max(cfg.pick(0.35, 0.56));
    for s in [-1.0, 1.0] {
        let mut q = Vec::new();
        for a in linspace(0.03, PI - 0.03, 9) {
            let el = wide * cfg.pick(1.0, 1.25) * (if s > 0.0 { 1.0 } else { 0.85 }) * a.sin().max(0.0);
            let o = (mm.0[0] * a.cos() * 1.0 + mm.0[1] * s * el + n * (0.12 + 0.62 * a.sin().max(0.0))).unit();
            q.push(b + o * r);
        }
        f.add(limb(&q, &[w, w * (if s > 0.0 { 1.2 } else { 1.0 }), w], 2), 0.16);
    }
    f.sub(
        limb(&[b + d * (r * 1.02 - cfg.pick(0.4, 0.22)), b + d * r * 1.2], &vec![(0.3 * r).max(cfg.pick(0.22, 0.32)); 2], 2),
        cfg.pick(0.1, 0.22),
    );
}

/// Roots first, all on the bare flesh, then the mouths, then the eyes.
fn features(cfg: &Cfg, f: &mut Flesh, rng: &mut Rng) -> (Local, Vec<(V3, f64)>) {
    let great = on(f, v(0.7, 1.0, 14.3), dir(-4.0, -4.0), 0.0, 9.0);
    // z, azimuth, elevation, w, h, options the one with the arm in it
    let mouths = [
        (10.2, 38.0, -6.0, Mouth { w: 1.75, h: 0.95, smile: 0.45, roll: -8.0, spit: 1, ..MOUTH }),
        (7.6, 82.0, -5.0, Mouth { w: 1.7, h: 1.35, fangs: true, roll: 12.0, tongue: true, ..MOUTH }),
        (13.2, 98.0, 5.0, Mouth { w: 1.7, h: 0.75, roll: -18.0, smile: -0.4, ..MOUTH }),
        (10.6, -72.0, 0.0, Mouth { w: 1.75, h: 1.35, roll: 10.0, tongue: true, spit: 2, ..MOUTH }),
        (5.6, -92.0, 0.0, Mouth { w: 1.6, h: 0.8, fangs: true, roll: -14.0, smile: 0.5, ..MOUTH }),
        (14.6, -100.0, 8.0, Mouth { w: 1.25, h: 0.95, fangs: true, roll: 20.0, ..MOUTH }),
        (12.6, 176.0, 5.0, Mouth { w: 2.3, h: 1.45, roll: -9.0, tongue: true, spit: 3, ..MOUTH }),
        (4.4, 138.0, 0.0, Mouth { w: 1.8, h: 1.0, roll: 14.0, smile: 0.4, ..MOUTH }),
        (8.4, 132.0, 0.0, Mouth { w: 1.2, h: 1.0, fangs: true, ..MOUTH }),
        (4.6, -152.0, 0.0, Mouth { w: 1.9, h: 0.9, roll: -10.0, smile: 0.4, ..MOUTH }),
        (8.0, -160.0, 0.0, Mouth { w: 1.9, h: 1.7, lip: 0.5, ..MOUTH }),
        (18.0, 40.0, 48.0, Mouth { w: 1.15, h: 0.8, roll: 15.0, ..MOUTH }),
    ];
    // z, azimuth, elevation, radius
    let eyes = [
        [16.4, -22.0, 24.0, 1.45],
        [16.6, 22.0, 26.0, 1.15],
        [17.2, 0.0, 50.0, 0.85],
        [15.2, -56.0, 12.0, 1.0],
        [15.4, 58.0, 10.0, 1.25],
        [11.0, 66.0, 4.0, 0.95],
        [11.2, 8.0, -14.0, 0.8],
        [9.4, 14.0, -10.0, 1.0],
        [7.6, 48.0, 0.0, 1.15],
        [12.8, -44.0, -6.0, 0.75],
        [8.0, -50.0, 0.0, 0.95],
        [7.8, -106.0, 0.0, 1.2],
        [12.4, -112.0, 0.0, 1.0],
        [17.2, -120.0, 25.0, 1.0],
        [17.0, 150.0, 25.0, 1.25],
        [15.2, 134.0, 5.0, 0.85],
        [10.6, 158.0, 0.0, 0.9],
        [9.6, -168.0, 0.0, 1.15],
        [15.4, -160.0, 12.0, 0.9],
        [11.0, 118.0, 0.0, 0.8],
        [6.6, 160.0, 0.0, 0.8],
        [6.0, 110.0, 0.0, 0.95],
        [4.4, -122.0, 0.0, 0.8],
        [18.4, -60.0, 55.0, 0.7],
        [18.6, 180.0, 60.0, 0.75],
        [13.8, 78.0, -14.0, 0.6],
        [9.0, 100.0, 0.0, 0.7],
        [3.4, 170.0, 0.0, 0.7],
    ];
    let mut taken = vec![(great, 5.0)];
    let (mut mr, mut er) = (Vec::new(), Vec::new());
    for (z, az, el, look) in mouths {
        let p = on(f, mid(z), dir(az, el), 0.0, 14.0);
        mr.push((p, (f.grad(p, 0.7).unit() + dir(az, el) * 0.6).unit(), look));
        taken.push((p, look.w.max(look.h) + 0.5));
    }
    for [z, az, el, r] in eyes {
        let p = on(f, mid(z), dir(az, el), 0.0, 14.0);
        if taken[1..].iter().copied().any(|(q, d)| (p - q).len() < 0.93 * (d + r * 1.25))
            || (p - great).zip(v(5.6, 5.0, 4.6), |a, b| a / b).len() < 0.85 + 0.12 * r
        {
            continue;
        }
        er.push((p, f.grad(p, 0.7).unit(), r));
        taken.push((p, r * 1.3));
    }
    let mut small = 0;
    for _ in 0..900 {
        // small ones crowd into the gaps
        let (z, az) = (rng.uniform(2.6, 18.5), rng.uniform(-180.0, 180.0));
        let el = rng.uniform(-5.0, 10.0) + (if z > 17.0 { 45.0 } else { 0.0 });
        let (p, r) = (on(f, mid(z), dir(az, el), 0.0, 14.0), rng.uniform(0.5, 0.72) * cfg.pick(1.0, 1.4));
        if p[2] < 1.6
            || (p - great).zip(v(5.8, 5.0, 4.8), |a, b| a / b).len() < 1.0
            || taken.iter().copied().any(|(q, d)| (p - q).len() < d + r * 1.35)
        {
            continue;
        }
        if (p - FRIAR)[0].hypot((p - FRIAR)[1]) < 3.6 && p[2] < 10.0 {
            continue;
        }
        er.push((p, f.grad(p, 0.7).unit(), r));
        taken.push((p, r * 1.3));
        small += 1;
        if small > cfg.choose(24, 6) {
            break;
        }
    }
    let ll = great_mouth(cfg, f, rng, great);
    let all: Vec<Local> = mr.into_iter().map(|(p, n, look)| mouth(cfg, f, rng, p, n, look)).collect();
    for (p, n, r) in er {
        let front = p[1] < 1.0;
        eye(
            cfg,
            f,
            p,
            n,
            r,
            if front { *HEAD } else { p + n * 4.0 + rng.normal3(0.0, 2.4) },
            rng.uniform(0.62, 0.95),
            rng.uniform(-25.0, 25.0),
        );
    }
    reach(cfg, f, &all[10]);
    (ll, taken)
}

fn great_mouth(cfg: &Cfg, f: &mut Flesh, rng: &mut Rng, p: V3) -> Local {
    let ll = mouth(
        cfg,
        f,
        rng,
        p,
        v(-0.07, -1.0, -0.12),
        Mouth { w: 4.0, h: 2.75, roll: -5.0, lip: 0.72, depth: Some(4.2), swell: 0.5, tooth: 1.55, smile: 0.1, ..MOUTH },
    );
    for sg in [-1.0, 1.0] {
        // the second row
        for j in 0..cfg.choose(7, 5) {
            let a = interp(j as f64, &[0.0, cfg.pick(6.0, 4.0)], &[28.0, 152.0]).to_radians() * sg;
            if sg < 0.0 && a.cos().abs() < 0.45 {
                continue; // the tongue lies here
            }
            let q = ll.p(v(3.35 * a.cos(), 2.25 * a.sin(), -1.7));
            let d = (ll.r * v(-0.35 * a.cos(), -a.sin(), 0.25)).unit();
            f.add(
                limb(
                    &[q - d * 0.5, q + d * 0.6, q + d * 1.4],
                    &[cfg.pick(0.5, 0.6), cfg.pick(0.4, 0.55), cfg.pick(0.22, 0.5)],
                    3,
                ),
                0.08,
            );
        }
    }
    ll
}

fn pod_mouths(cfg: &Cfg, f: &mut Flesh, rng: &mut Rng) {
    let d = ((*HEAD + v(1.6, 0.0, 0.0) - EAR_POD[4]).unit() + v(0.0, -0.75, 0.1)).unit();
    mouth(
        cfg,
        f,
        rng,
        EAR_POD[4] + d * 1.25,
        d,
        Mouth { w: 1.15, h: 1.2, lip: 0.36, depth: Some(1.5), tooth: 0.8, swell: 0.2, ..MOUTH },
    );
    for (z, r, o) in [(3, 0.75, v(0.35, -0.8, 0.6)), (2, 0.6, v(0.6, -0.8, -0.1))] {
        let q = EAR_POD[z] + o.unit() * 1.3;
        eye(cfg, f, q, o.unit(), r * cfg.pick(1.0, 1.1), *HEAD, 0.7, 0.0);
    }
    let d = v(0.1, -1.0, 0.35).unit();
    mouth(
        cfg,
        f,
        rng,
        LEFT_POD[3] + d * 1.2,
        d,
        Mouth {
            w: 1.25,
            h: 0.95,
            roll: 8.0,
            fangs: true,
            lip: 0.36,
            depth: Some(1.4),
            tooth: 0.8,
            tongue: true,
            swell: 0.2,
            ..MOUTH
        },
    );
    eye(cfg, f, LEFT_POD[2] + v(-0.3, -0.75, 1.0) * 1.2, v(-0.3, -0.7, 0.9), 0.65, *HEAD, 0.7, 0.0);
    // the book, chewed from one corner
    let c = v(5.7, -7.6, 2.0);
    let bb = Local { c, r: rot(0.0, -14.0, -28.0) * rot(-12.0, 0.0, 0.0), s: 1.0 };
    let d = v(-0.6, -0.78, -0.05).unit();
    let p = BOOK_POD[3] + d * 1.4;
    mouth(cfg, f, rng, p, d, Mouth { w: 1.75, h: 1.15, fangs: true, depth: Some(1.7), tooth: 0.85, swell: 0.2, ..MOUTH });
    f.add(bb.cuboid(v(0.0, 0.0, 0.0), v(1.4, 1.95, 0.68), 0.12, M3::ID), 0.03);
    for s in [-1.0, 1.0] {
        f.add(bb.cuboid(v(-0.05, 0.0, s * 0.68), v(1.58, 2.1, cfg.pick(0.31, 0.45)), 0.08, M3::ID), 0.02);
    }
    f.add(bb.cuboid(v(1.45, 0.0, 0.0), v(0.2, 2.1, 0.8), 0.15, M3::ID), 0.05);
    if !cfg.fdm {
        for z in [-0.3, 0.0, 0.3] {
            f.sub(bb.cone(v(-1.44, -1.95, z), v(-1.44, 1.95, z), 0.09, 0.09), 0.03);
            f.sub(bb.cone(v(-1.4, -1.99, z), v(1.2, -1.99, z), 0.09, 0.09), 0.03);
        }
    }
    f.add(bb.cuboid(v(0.0, -0.35, 0.92), v(0.2, 1.05, 0.14), 0.05, M3::ID), 0.04); // cross on the cover
    f.add(bb.cuboid(v(0.0, -0.1, 0.92), v(0.75, 0.2, 0.14), 0.05, M3::ID), 0.04);
    for t in [-0.55, 0.05, 0.6] {
        // upper teeth sunk in it
        let q = p + d * 0.25 + v(0.0, 0.0, 0.85) + v(0.79, -0.61, 0.0) * t * 1.5;
        f.add(
            limb(
                &[q - d * 0.35 + v(0.0, 0.0, 0.3), q, q + d * 0.2 - v(0.0, 0.0, 0.75)],
                &[cfg.pick(0.36, 0.55), cfg.pick(0.32, 0.52), cfg.pick(0.24, 0.5)],
                3,
            ),
            0.05,
        );
    }
}

/// An arm out of the mouth at the back, sleeve torn at the wrist, the fingers spread.
fn reach(cfg: &Cfg, f: &mut Flesh, ll: &Local) {
    let up = ll.r.inv(v(0.0, 0.0, 1.0));
    let (a, el, wr) = (ll.p(v(0.3, -0.3, -1.6)), ll.p(v(0.2, -0.1, 0.9)), ll.p(v(0.0, 0.2, 1.3) + up * 1.5));
    f.add(limb(&[a, el, wr], &[1.0, 0.92, cfg.pick(0.58, 0.66)], 5), 0.1);
    f.add(limb(&[a, el * 0.6 + a * 0.4, el * 0.7 + wr * 0.3], &[1.15, 1.15, 1.12], 4), 0.06); // sleeve
    let d = (ll.r * (up + v(-0.12, 0.0, 0.0))).unit();
    f.add_all(robed::hand(cfg, wr, d, -ll.r.0[2], [24.0, 8.0, 14.0, 30.0], 0.3, cfg.pick(1.16, 1.08), 1.0));
}

/// Out over the lower lip and right across the friar's crown.
fn tongue(cfg: &Cfg, f: &mut Flesh, ll: &Local) {
    let tt = *HEAD + v(0.0, 0.1, 1.95);
    let pp = vec![
        ll.p(v(0.2, -0.9, -2.8)),
        ll.p(v(-0.7, -1.1, -0.6)),
        ll.p(v(-1.1, -1.5, 1.1)),
        tt + v(2.1, 0.5, 0.75),
        tt + v(0.7, -0.2, 0.4),
        tt + v(-1.0, -0.4, -0.05),
        tt + v(-2.35, -0.3, -0.75),
        tt + v(-3.35, -0.3, -0.6),
        tt + v(-3.9, -0.3, 0.3),
    ];
    let ww = vec![
        v(1.0, 0.0, 0.0),
        v(1.0, 0.0, 0.0),
        v(1.0, 0.1, 0.0),
        v(0.75, -0.65, 0.0),
        v(0.1, -1.0, 0.0),
        v(0.0, -1.0, 0.05),
        v(0.0, -1.0, 0.0),
        v(0.0, -1.0, 0.0),
        v(0.0, -1.0, 0.0),
    ];
    let wd = [1.5, 1.4, 1.25, 1.2, 1.2, 1.15, 1.0, 0.75, 0.35];
    let r = [1.0, 0.9, 0.8, 0.72, 0.68, 0.66, 0.62, 0.6, cfg.pick(0.5, 0.6)];
    for s in [-1.0, 1.0] {
        // two fat edges, a groove between
        f.add(
            limb(
                &pp.iter()
                    .copied()
                    .zip(ww.iter().copied())
                    .zip(wd.iter().copied())
                    .map(|((p, w), q)| p + w.unit() * s * q * 0.55)
                    .collect::<Vec<_>>(),
                &r.iter().copied().zip(wd.iter().copied()).map(|(x, q)| x * (0.85 + 0.15 * q)).collect::<Vec<_>>(),
                6,
            ),
            0.12,
        );
    }
    f.add(
        limb(
            &pp.iter().copied().map(|p| p - v(0.0, 0.0, 0.12)).collect::<Vec<_>>(),
            &r.iter().copied().map(|x| x * 0.85).collect::<Vec<_>>(),
            6,
        ),
        0.2,
    );
    for j in [5, 7] {
        // spittle running off it
        let q = pp[j] + ww[j].unit() * wd[j] * 0.9 + v(0.0, 0.0, -0.2);
        f.add(limb(&[q, q + v(0.0, -0.15, -0.9)], &[cfg.pick(0.33, 0.52), cfg.pick(0.36, 0.54)], 3), 0.15);
    }
}

/// Warts, veins; pores on resin.
fn skin(cfg: &Cfg, f: &mut Flesh, rng: &mut Rng, mut taken: Vec<(V3, f64)>) {
    let mut n = 0;
    for _ in 0..1500 {
        let (z, az) = (rng.uniform(1.8, 18.8), rng.uniform(-180.0, 180.0));
        let p = on(f, mid(z), dir(az, rng.uniform(-5.0, 10.0) + (if z > 17.0 { 40.0 } else { 0.0 })), 0.0, 14.0);
        let r = rng.uniform(0.32, 0.5) * cfg.pick(1.0, 1.3);
        if p[2] < 1.2 || taken.iter().copied().any(|(q, d)| (p - q).len() < d + r) {
            continue;
        }
        if (p - FRIAR)[0].hypot((p - FRIAR)[1]) < 3.8 && p[2] < 12.5 {
            continue;
        }
        f.add(Sphere(p - (p - mid(z)).unit() * r * 0.45, r), 0.15);
        taken.push((p, r + 0.35));
        n += 1;
        if n > cfg.choose(90, 45) {
            break;
        }
    }
}

fn friar(cfg: &Cfg, f: &mut Flesh) {
    let dd = Local { c: FRIAR, r: rot(-3.0, 2.0, 6.0), s: 1.0 };
    let lm = |f: &mut Flesh, q: &[V3], r: &[f64], n: usize, k: f64| {
        f.add(
            limb(
                &q.iter().copied().map(|x| dd.p(x)).collect::<Vec<_>>(),
                &r.iter().copied().map(|x| x.max(cfg.pick(0.0, 0.46))).collect::<Vec<_>>(),
                n,
            ),
            /*k*/ k,
        )
    };
    f.add(limb(&[dd.p(v(0.0, 0.2, -0.5)), dd.p(v(0.0, 0.15, 2.4)), dd.p(v(0.0, 0.1, 4.9))], &[2.35, 2.2, 1.9], 6), 0.0);
    f.add(dd.ell(v(0.0, 0.15, 5.3), v(2.95, 1.65, 1.45), M3::ID), 0.6);
    // folds of the habit, pulled up by the arms
    for [x, y, tx, ty] in [
        [-1.5, -1.8, -2.5, -0.9],
        [-0.7, -2.15, -1.7, -1.3],
        [0.8, -2.15, 1.8, -1.25],
        [1.7, -1.7, 2.6, -0.8],
        [-2.2, -0.8, -3.0, -0.2],
        [2.3, -0.7, 3.1, -0.1],
        [0.1, -2.3, 0.3, -1.7],
    ] {
        lm(f, &[v(x, y, -0.1), v(x * 0.95, y * 0.98, 2.4), v(tx, ty, 5.6)], &[0.46, 0.4, 0.34], 5, 0.3);
    }
    // arms: elbows out and up, the wide sleeves fallen to them
    let gg = Local { c: *HEAD, r: dd.r * rot(9.0, 5.0, 4.0), s: 1.0 };
    for s in [-1.0, 1.0] {
        let (sh, el) = (dd.p(v(s * 2.35, 0.1, 5.6)), dd.p(v(s * 4.35, -0.75, 6.3)));
        let wr = gg.p(v(s * 2.65, -0.45, -1.75));
        f.add(limb(&[sh, sh * 0.5 + el * 0.5, el], &[1.35, 1.25, 1.1], 5), 0.35);
        let d = (wr - el).unit();
        let m = el + d * 1.25;
        f.add(limb(&[el, el + d * 0.6, m], &[1.12, 1.18, 1.3], 4), 0.15);
        f.add(Ring(m, d.unit(), 0.98, cfg.pick(0.32, 0.42)), 0.06); // cuff
        if !cfg.fdm {
            f.sub(limb(&[m + d * 0.55, m + d * 1.4], &[0.62, 0.66], 2), 0.1);
        }
        f.add(limb(&[el + d * 0.4, wr], &[0.72, cfg.pick(0.56, 0.62)], 4), 0.06);
        for t in [-0.4, 0.25] {
            // creases of the hanging sleeve
            let q = sh * (0.45 - t * 0.5) + el * (0.55 + t * 0.5);
            f.add(limb(&[q + v(0.0, -0.6, 0.9), q + v(0.0, -1.15, 0.0), q + v(0.0, -0.6, -0.95)], &[0.2, 0.32, 0.24], 4), 0.2);
        }
        let up = (gg.r * v(-s * 0.1, 0.3, 1.0)).unit();
        f.add_all(robed::hand(
            cfg,
            wr,
            up,
            gg.r * v(-s, 0.05, 0.0),
            [16.0, 14.0, 14.0, 18.0],
            0.1,
            cfg.pick(1.12, 1.04),
            if s > 0.0 { 1.0 } else { -1.0 },
        ));
    }
    // cowl: a thick roll round the neck, the hood hanging behind
    f.add(limb(&[dd.p(v(0.0, 0.0, 6.0)), *HEAD - v(0.0, 0.0, 1.2)], &[1.15, 1.05], 3), 0.2);
    for (z, rr, r) in [(6.45, 1.55, 0.55), (5.95, 1.95, 0.5)] {
        let pp = linspace(0.0, 2.0 * PI, 17)
            .map(|a| dd.p(v(rr * a.sin(), 0.25 - rr * 0.95 * a.cos(), z - 0.45 * a.cos().max(0.0))))
            .collect::<Vec<_>>();
        f.add(limb(&pp, &[r, r * 1.1, r], 3), 0.12);
    }
    f.add(dd.ell(v(0.0, 2.0, 5.2), v(1.4, 0.9, 1.5), M3::ID), 0.25);
    // cross on a cord
    for s in [-1.0, 1.0] {
        let q = [[s * 1.35, 5.7], [s * 0.85, 4.5], [0.0, 3.6]]
            .into_iter()
            .map(|[x, z]| on(f, dd.p(v(x, 0.2, z)), dd.r * v(0.0, -1.0, 0.0), cfg.pick(0.08, -0.08), 5.0))
            .collect::<Vec<_>>();
        f.add(limb(&q, &vec![cfg.pick(0.25, 0.36); 2], 5), 0.1);
    }
    let q = on(f, dd.p(v(0.0, 0.2, 2.6)), dd.r * v(0.0, -1.0, 0.0), 0.12, 5.0);
    f.add(Cuboid(q, v(cfg.pick(0.31, 0.5), cfg.pick(0.34, 0.5), 1.0), 0.08, dd.r), 0.05);
    f.add(Cuboid(q + v(0.0, 0.0, 0.28), v(cfg.pick(0.72, 0.95), cfg.pick(0.34, 0.5), cfg.pick(0.31, 0.4)), 0.08, dd.r), 0.05);
    friar_head(cfg, f, &gg);
}

fn friar_head(cfg: &Cfg, f: &mut Flesh, gg: &Local) {
    let lm = |f: &mut Flesh, q: &[V3], r: &[f64], n: usize, k: f64| {
        f.add(
            limb(
                &q.iter().copied().map(|x| gg.p(x)).collect::<Vec<_>>(),
                &r.iter().copied().map(|x| x.max(cfg.pick(0.0, 0.36))).collect::<Vec<_>>(),
                n,
            ),
            /*k*/ k,
        )
    };
    f.add(gg.ell(v(0.0, 0.2, 0.35), v(1.8, 1.95, 1.8), M3::ID), 0.15);
    f.add(gg.ell(v(0.0, -0.55, -0.75), v(1.42, 1.25, 1.3), M3::ID), 0.35);
    f.add(gg.ell(v(0.0, -0.95, -1.75), v(0.95, 0.85, 0.6), M3::ID), 0.3); // dropped jaw
    f.add(gg.ell(v(0.0, -0.5, -2.05), v(1.15, 0.9, 0.5), M3::ID), 0.25); // second chin
    for s in [-1.0, 1.0] {
        f.sub(gg.ell(v(s * 0.72, -1.78, 0.22), v(0.52, 0.4, 0.3), M3::ID), 0.15);
        // lids squeezed shut
        lm(f, &[v(s * 0.3, -1.6, 0.1), v(s * 0.75, -1.66, 0.24), v(s * 1.2, -1.36, 0.14)], &[0.2, 0.32, 0.2], 4, 0.05);
        if !cfg.fdm {
            f.sub(
                limb(
                    &[gg.p(v(s * 0.32, -1.95, 0.02)), gg.p(v(s * 0.75, -1.98, 0.14)), gg.p(v(s * 1.25, -1.6, 0.02))],
                    &[0.07, 0.1, 0.07],
                    4,
                ),
                0.04,
            );
            for z in [0.32, -0.12] {
                // crow's feet
                f.sub(limb(&[gg.p(v(s * 1.25, -1.5, 0.1)), gg.p(v(s * 1.62, -1.12, z))], &[0.09, 0.05], 2), 0.05);
            }
        }
        // brows
        lm(f, &[v(s * 0.4, -1.74, 1.02), v(s * 0.85, -1.74, 0.76), v(s * 1.42, -1.2, 0.34)], &[0.2, 0.3, 0.18], 4, 0.07);
        f.add(gg.ell(v(s * 0.98, -1.38, -0.5), v(0.62, 0.55, 0.5), M3::ID), 0.15); // cheeks
        lm(f, &[v(s * 0.42, -1.95, -0.35), v(s * 0.98, -1.72, -0.95), v(s * 0.95, -1.5, -1.6)], &[0.12, 0.17, 0.1], 4, 0.15);
    }
    f.add(gg.ell(v(0.0, -1.8, 0.12), v(0.3, 0.45, 0.62), M3::ID), 0.12);
    f.add(gg.ell(v(0.0, -2.08, -0.28), v(0.5, 0.48, 0.38), M3::ID), 0.12);
    f.sub(gg.ell(v(0.0, -1.85, -1.22), v(0.64, 0.95, 0.66), M3::ID), 0.08); // the howl
    f.add(
        limb(
            &linspace(0.0, 2.0 * PI, 13)
                .map(|a| gg.p(v(0.68 * a.cos(), -1.72 + 0.12 * (2.0 * a).cos(), -1.22 + 0.7 * a.sin())))
                .collect::<Vec<_>>(),
            &vec![cfg.pick(0.24, 0.38); 2],
            2,
        ),
        0.06,
    );
    f.add(gg.cuboid(v(0.0, -1.62, -0.78), v(0.42, 0.2, 0.17), 0.06, M3::ID), 0.04); // upper teeth
    f.add(gg.ell(v(0.0, -1.35, -1.68), v(0.4, 0.6, 0.24), M3::ID), 0.06); // tongue
    if !cfg.fdm {
        for z in [1.0, 1.3] {
            f.sub(
                limb(
                    &[
                        gg.p(v(-0.8, -1.72 + 0.2 * (z - 1.0), z)),
                        gg.p(v(0.0, -1.88 + 0.2 * (z - 1.0), z + 0.1)),
                        gg.p(v(0.8, -1.72 + 0.2 * (z - 1.0), z)),
                    ],
                    &[0.06, 0.1, 0.06],
                    4,
                ),
                0.06,
            );
        }
    }
    // the fringe round the tonsure, in locks
    for (ring, V3([z0, z1, r])) in [v(1.15, 0.0, 0.38), v(0.55, -0.75, 0.4)].into_iter().enumerate() {
        let m = cfg.choose(19, 13);
        for j in 0..m {
            let a = (-118.0 + 236.0 * (j as f64 + 0.5 * (ring % 2) as f64) / (m as f64 - 1.0)).to_radians();
            let (c, s) = (a.cos(), a.sin()); // a = 0: the back of the head
            let e = 0.25 * (5.0 * j as f64).sin();
            lm(
                f,
                &[
                    v(1.42 * s, 0.2 + 1.55 * c, z0 + 0.12),
                    v(1.84 * s, 0.2 + 1.98 * c, 0.5 * (z0 + z1) + 0.15),
                    v(1.9 * (a + 0.1 * e).sin(), 0.2 + 2.02 * (a + 0.1 * e).cos(), z1 + e),
                ],
                &[r * 0.8, r, r * 0.85],
                4,
                0.08,
            );
        }
    }
}

fn candlestick(cfg: &Cfg, g: &mut Flesh) {
    let ll = Local { c: v(1.0, -9.7, 0.3), r: axes(v(0.3, -0.05, 0.9).unit(), SKEW), s: 1.0 };
    g.add(ll.cone(v(0.0, 0.0, -0.5), v(0.0, 0.0, 2.2), cfg.pick(0.42, 0.55), cfg.pick(0.42, 0.55)), 0.1);
    g.add(ll.sphere(v(0.0, 0.0, 0.9), 0.68), 0.1);
    g.add(ll.ell(v(0.0, 0.0, 2.2), v(1.15, 1.15, cfg.pick(0.46, 0.6)), M3::ID), 0.08);
    g.add(ll.cone(v(0.0, 0.0, 2.3), v(0.0, 0.0, 4.1), 0.58, 0.54), 0.08);
    for (a, z) in [(0.4_f64, 2.9_f64), (2.5, 3.3), (4.3, 2.8)] {
        // wax
        g.add(ll.cone(v(0.55 * a.cos(), 0.55 * a.sin(), 4.0), v(0.6 * a.cos(), 0.6 * a.sin(), z), 0.2, 0.28), 0.08);
    }
    g.add(ll.cone(v(0.0, 0.0, 4.4), v(0.1, 0.0, 4.8), cfg.pick(0.33, 0.54), cfg.pick(0.33, 0.54)), 0.08);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2067;
    let mut rng = Rng::new(seed);
    let diam = 25.0;
    let (mut f, mut g, mut h) = (Flesh::new(cfg, 24.5, 1.1), Flesh::new(cfg, 7.5, 0.4), Flesh::new(cfg, 15.0, 0.4));
    floor(cfg, &mut g, seed);
    blisters(cfg, &mut g, &mut rng);
    candlestick(cfg, &mut g);
    mass(cfg, &mut f, seed);
    let (ll, taken) = features(cfg, &mut f, &mut rng);
    skin(cfg, &mut f, &mut rng, taken);
    pod_mouths(cfg, &mut f, &mut rng);
    friar(cfg, &mut h);
    yokai::merge(&mut f.f, &h, 0.06);
    tongue(cfg, &mut f, &ll);
    let head_top = on(&f, mid(15.0), v(0.0, 0.0, 1.0), 0.0, 14.0)[2];
    let r_top = base_dims(diam).2;
    g.f.map(|p, d| smax(d, p[0].hypot(p[1]) - (r_top - 0.15 + 0.1 * p[2].clamp(0.0, 6.0)), 0.2));
    yokai::merge(&mut f.f, &g, 0.3); // everything sinks into the dough
    figure(yokai::finish(cfg, &mut f.f, diam, 0.011)?, &[("head_top", head_top)])
}
