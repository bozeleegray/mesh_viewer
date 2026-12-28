//! Guardian Naga, Large, 50 mm base: a goblin has prised the jewel out of its lotus altar, and the guardian has him by the tail.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, UP, V3, interp, linspace, modulo, rot, smoothstep, v};
use crate::kits::common::{arange, arclen};
use crate::kits::human::Pchip;
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::monster::num::Cells;
use crate::kits::monster::num::Cubic;
use crate::kits::monster::yokai::{self, SKEW, axes, lay};
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, smax, smin};
use crate::{Built, Cfg, Manifold, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const D: f64 = 50.0;
/// The thief.
fn gob() -> Local {
    Local { c: v(13.2, -10.2, 14.6), r: rot(10.0, 12.0, 24.0), s: 1.0 }
}
const TURNS: f64 = 1.6;
/// Control points tail tip -> crown of the hood: (point, radius, dorsal direction).
fn path() -> Vec<(V3, f64, V3)> {
    let gob = gob();
    let mut pp = Vec::new();
    for t in linspace(0.0, 1.0, 12) {
        let w = (-50.0_f64).to_radians() - 2.0 * PI * TURNS * (1.0 - t);
        let r = 0.62 + 0.9 * t;
        let u = v(w.cos(), w.sin(), 0.0);
        let rad = 1.65 + r + 0.9 * (0.12 - t).max(0.0) / 0.12;
        pp.push((gob.p(u * rad + v(0.0, 0.0, 2.5 - 5.2 * t)), r, gob.r * u));
    }
    pp.extend([
        (v(18.6, -7.8, 7.6), 1.75, v(0.9, 0.0, 0.5)),
        (v(19.0, -2.8, 3.6), 2.0, v(0.5, 0.0, 1.0)),
        (v(17.7, 4.0, 2.4), 2.5, v(0.1, 0.0, 1.0)),
        (v(13.2, 11.2, 2.9), 3.0, UP),
        (v(5.0, 15.8, 3.4), 3.6, UP),
        (v(-4.5, 15.6, 3.7), 3.9, UP),
        (v(-12.3, 9.6, 3.9), 4.1, UP),
        (v(-15.9, 0.2, 4.0), 4.3, UP),
        (v(-13.0, -9.2, 4.1), 4.4, UP),
        (v(-5.0, -14.2, 4.2), 4.4, UP),
        (v(3.4, -12.4, 4.5), 4.4, v(0.0, -0.1, 1.0)),
        (v(8.6, -5.8, 5.4), 4.3, v(0.2, -0.1, 1.0)),
        (v(9.6, 1.8, 7.4), 4.2, v(0.5, 0.0, 0.9)),
        (v(6.6, 8.2, 11.2), 4.1, v(0.65, 0.6, 0.4)),
        (v(2.6, 10.6, 16.6), 3.85, v(0.1, 1.0, 0.1)),
        (v(0.8, 10.2, 22.2), 3.5, v(-0.3, 1.0, 0.2)),
        (v(0.8, 8.4, 27.8), 3.1, v(-0.38, 1.0, 0.3)),
        (v(1.4, 5.8, 33.2), 2.6, v(-0.42, 1.0, 0.4)),
        (v(2.2, 2.9, 38.0), 1.6, v(-0.42, 1.0, 0.5)),
        (v(2.7, 1.2, 40.2), 0.9, v(-0.42, 1.0, 0.6)),
    ]);
    pp
}

/// Swept body with scales, sampled every 0.1 mm from the tip of the tail.
struct Serpent {
    len: f64,
    s: Vec<f64>,
    c: Vec<V3>,
    /// To its left, its back, and along it.
    m: Vec<M3>,
    r: Vec<f64>,
    /// The girth that sizes the scales, and how many scales go round it.
    rs: Vec<f64>,
    n: Vec<f64>,
    /// Rows of scales up to here.
    u: Vec<f64>,
    /// Half width of the hood, and where that begins and ends.
    w: Vec<f64>,
    h0: f64,
    h1: f64,
    cfg: Cfg,
}

impl Serpent {
    fn new(cfg: &Cfg) -> Serpent {
        let step = 0.1;
        let p = path();
        let x: Vec<V3> = p.iter().map(|p| p.0).collect();
        let mut u = vec![0.0];
        for e in x.windows(2) {
            u.push(u[u.len() - 1] + (e[1] - e[0]).len().powf(0.7));
        }
        let line = Cubic::new(&u, &x);
        let q: Vec<f64> = linspace(0.0, u[u.len() - 1], 6000).collect();
        let along = arclen(&q.iter().map(|&q| line.at(q)).collect::<Vec<_>>());
        let len = along[along.len() - 1];
        let s: Vec<f64> = arange(0.0, len, step).collect();
        let girth = Pchip::new(u.clone(), p.iter().map(|p| p.1).collect());
        let back = [0, 1, 2].map(|k| Pchip::new(u.clone(), p.iter().map(|p| p.2.unit()[k]).collect()));
        let (mut c, mut m, mut r) = (Vec::new(), Vec::new(), Vec::new());
        for &s in &s {
            let q = interp(s, &along, &q);
            let (at, t) = (line.at(q), line.slope(q));
            let t = t.unit();
            let d = V3([0, 1, 2].map(|k| back[k].at(q)));
            let d = (d - t * d.dot(t)).unit();
            c.push(at);
            m.push(M3([d.cross(t), d, t]));
            r.push(girth.at(q));
        }
        let (h0, h1) = (len - 21.5, len);
        let neck = interp(h0, &s, &r);
        let rs: Vec<f64> = s.iter().zip(&r).map(|(&s, &r)| if s > h0 { r.max(neck) } else { r }).collect();
        let n: Vec<f64> = rs.iter().map(|&r| if r > 2.25 { cfg.pick(26.0, 15.0) } else { cfg.pick(13.0, 9.0) }).collect();
        let mut rows = vec![0.0];
        for i in 0..s.len() - 1 {
            rows.push(rows[i] + step / (2.0 * PI * rs[i] / n[i] * 1.12));
        }
        let hood = |s: f64| {
            let a = ((s - h0) / (h1 - h0)).clamp(0.0, 1.0);
            let rise = || interp(a, &[0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.58], &[0.0, 0.13, 0.36, 0.62, 0.84, 0.97, 1.0]);
            10.6 * if a < 0.58 { rise() } else { (1.0 - ((a - 0.58) / 0.42).powi(2)).max(0.0).sqrt() }
        };
        let sharp: Vec<f64> = s.iter().map(|&s| hood(s)).collect();
        let smooth = |i: usize| (0..25).map(|k| sharp[(i + k).saturating_sub(12).min(sharp.len() - 1)]).sum::<f64>() / 25.0;
        let w = (0..s.len()).map(|i| if i + 30 < s.len() { smooth(i) } else { sharp[i] }).collect();
        Serpent { len, s, c, m, r, rs, n, u: rows, w, h0, h1, cfg: *cfg }
    }

    /// The sample at s, its center, axes and radius.
    fn at(&self, s: f64) -> (usize, V3, M3, f64) {
        let i = ((s / self.s[1]).round_ties_even().max(0.0) as usize).min(self.s.len() - 1);
        (i, self.c[i], self.m[i], self.r[i])
    }

    /// Distance in the section of sample i at x (to the left), y (toward the back), ds along it; ax: distance past an end.
    fn shape(&self, i: usize, x: f64, y: f64, ax: f64, ds: f64, hooded: bool) -> f64 {
        let cfg = &self.cfg;
        let (r, w, n) = (self.r[i], self.w[i], self.n[i]);
        let (s, u) = (self.s[i] + ds, self.u[i] + ds * n / (2.0 * PI * self.rs[i] * 1.12));
        let ph = x.atan2(y);
        let am = (r / 4.0).clamp(0.35, 1.0);
        let d = x.hypot(y) - r * (1.0 - 0.07 * (-ph.cos()).max(0.0).powi(2));
        let flat = (w / 3.0).clamp(0.0, 1.0); // 1 in the hood
        let diamonds = |at: f64, amp: f64| {
            let (fp, fq) = (modulo(u + at, 1.0), modulo(u - at, 1.0));
            let e = fp.min(1.0 - fp).min(fq.min(1.0 - fq));
            let e = smoothstep(0.0, 0.3, e);
            let back = 1.0 - 0.5 * (fp + fq); // 1 at the free, tailward end
            let keel = if cfg.fdm { 0.0 } else { 0.2 * (-((fp - fq) / 0.16).powi(2)).exp() * e };
            amp * (e * (0.6 + 0.4 * back) + keel)
        };
        let scutes = |amp: f64| {
            let g = modulo(u * 0.62, 1.0);
            amp * (1.15 - g).min(g / 0.12)
        };
        let past = |d: f64| if ax > 0.0 { d.max(0.0).hypot(ax) + d.min(0.0) } else { d };
        let amp = cfg.pick(0.27, 0.2) * am;
        let bel = ph.abs() - 2.2;
        let low = scutes(amp * 0.95);
        let k = (bel / 0.08 + 0.5).clamp(0.0, 1.0);
        let rel = diamonds(ph * n / (2.0 * PI), amp) * (1.0 - k) + low * k - 0.8 * amp * (-(bel / 0.07).powi(2)).exp();
        let body = d + 0.5 * amp - rel * (1.0 - flat);
        if !hooded {
            return past(body) * 0.85;
        }
        if w <= 0.06 {
            return past(body) * 0.8;
        }
        // hood: a blade across the neck, its edges curled forward
        let e = (x.abs() / w).min(1.3);
        let th = cfg.pick(0.74, 1.08) + 0.9 * (1.0 - e).max(0.0).powf(1.5) * (w / 7.0).min(1.0);
        let yc = 0.5 - 0.034 * x * x;
        let rib = (PI * 3.0 * e).sin().abs();
        let front = cfg.pick(0.2, 0.12) * (1.0 - rib.sqrt()) * ((e - 0.15) / 0.15).clamp(0.0, 1.0);
        let central = ((0.45 - e) / 0.06).clamp(0.0, 1.0);
        let fr = scutes(0.32) * central + front * (1.0 - central) + cfg.pick(0.42, 0.15) * (-((e - 0.95) / 0.05).powi(2)).exp();
        let z = s - self.h0 - 0.57 * (self.h1 - self.h0);
        let mark = self.mark(x, z);
        let around = if x.hypot(z) > 4.1 { ((mark - 0.32) / 0.2).clamp(0.0, 1.0) } else { 0.0 }; // smooth skin round the mark
        let bk =
            diamonds(x / (2.0 * PI * self.rs[i]) * n, 0.25) * around + cfg.pick(0.5, 0.36) * (0.5 - mark / 0.2).clamp(0.0, 1.0);
        let rl = if y > yc { bk } else { fr };
        let blade = smax((y - yc).abs() * 0.8 - th - rl * flat, (x.abs() - w) * 0.8, cfg.pick(0.6, 1.3));
        let inner = body + 0.25 * flat - if y > 0.0 { bk } else { low * 0.8 } * flat;
        past(smin(blade, inner, 0.7)) * 0.8
    }

    /// Distance to the monocled cobra's mark on the back of the hood: a ring round an eight-petaled lotus.
    fn mark(&self, x: f64, z: f64) -> f64 {
        let (q, a) = (x.hypot(z), x.atan2(z));
        let ring = (q - 4.1).abs() - self.cfg.pick(0.42, 0.55);
        let petal = q - 1.25 - 1.75 * (4.0 * a).cos().abs().powf(0.6);
        let groove = self.cfg.pick(0.22, 0.4) - (q - 1.1).abs(); // round the heart of the flower
        ring.min((petal * 0.6).max(groove))
    }

    /// Temple band: a flat ring with two rims and a row of beads.
    fn band(&self, f: &mut Field, s: f64, w: f64) {
        let cfg = &self.cfg;
        let (_, c, m, r) = self.at(s);
        let ring = move |p: V3| {
            let q = m.inv(p - c);
            let rim = (-((q[2].abs() - w) / 0.26).powi(2)).exp() * 0.3;
            smax(q[0].hypot(q[1]) - r - 0.32 - rim, q[2].abs() - w - 0.25, 0.15) * 0.8
        };
        f.add(Func(ring, c - V3::splat(r + w), c + V3::splat(r + w)), 0.05);
        let n = (2.0 * PI * r / cfg.pick(1.15, 1.9)) as usize;
        for j in 0..n {
            let a = 2.0 * PI * j as f64 / n as f64;
            let bead = c + m * v(a.cos() * (r + 0.35), a.sin() * (r + 0.35), 0.0);
            f.add(Ellipsoid(bead, cfg.choose(v(0.4, 0.4, 0.55), v(0.6, 0.6, 0.75)), m), 0.06);
        }
    }
}

/// The samples `span` of the serpent.
struct Coil {
    body: Arc<Serpent>,
    near: Cells,
    span: std::ops::Range<usize>,
    reach: f64,
    hooded: bool,
    bounds: (V3, V3),
}

impl Coil {
    fn all(body: &Arc<Serpent>) -> Vec<Coil> {
        let (b, last) = (body, body.s.len() - 1);
        let n = (b.len / 2.4) as usize;
        let cut = |i: usize| (last as f64 * i as f64 / n as f64) as usize;
        let coil = |i: usize| {
            let (from, to) = (cut(i), cut(i + 1));
            let span = from.saturating_sub(12)..(to + 13).min(last + 1);
            let r = b.r[span.clone()].iter().fold(0.0, |a: f64, &r| a.max(r)) + 0.6;
            let wide = b.w[span.clone()].iter().fold(0.0, |a: f64, &w| a.max(w));
            let mut box_ = (V3::splat(f64::INFINITY), V3::splat(-f64::INFINITY));
            let mut hold = |p: V3, r: f64| box_ = (box_.0.min(p - V3::splat(r)), box_.1.max(p + V3::splat(r)));
            (from..=to).for_each(|i| hold(b.c[i], r));
            if b.w[from..=to].iter().any(|&w| w > 0.1) {
                for (i, q) in (from..=to).flat_map(|i| [(i, -1.0), (i, 1.0)]) {
                    let (w, [side, back, _]) = (b.w[i], b.m[i].0);
                    let e = b.c[i] + side * w * q;
                    hold(e, 1.4);
                    hold(e - back * (0.034 * w * w), 1.4);
                }
            }
            let near = Cells::new(&b.c[span.clone()], 0.4);
            Coil { body: b.clone(), near, span, reach: r + wide * 1.15 + 1.0, hooded: wide >= 0.05, bounds: box_ }
        };
        (0..n).map(coil).collect()
    }
}

impl Prim for Coil {
    fn bbox(&self) -> (V3, V3) {
        self.bounds
    }
    fn at(&self, p: V3) -> f64 {
        let (b, last) = (&self.body, self.body.s.len() - 1);
        let [(j, dist)] = self.near.nearest_within::<1>(p, self.reach);
        if dist > self.reach {
            return 5.0;
        }
        let i = self.span.start + j;
        let q = b.m[i].inv(p - b.c[i]);
        let (x, y, ds) = (q[0], q[1], q[2]);
        // the neighboring stretches go on from there
        if i == self.span.start && ds < -0.06 && i > 0 || i + 1 == self.span.end && ds > 0.06 && i < last {
            return 5.0;
        }
        if i == 0 && ds < 0.0 || i == last && ds > 0.0 {
            return b.shape(i, x, y, ds.abs(), 0.0, self.hooded);
        }
        b.shape(i, x, y, 0.0, ds.clamp(-0.2, 0.2), self.hooded)
    }
}

fn head_frame(ss: &Serpent) -> Local {
    let (_, c, mm, _) = ss.at(ss.h0 + 0.585 * (ss.h1 - ss.h0));
    let f = (-mm.0[1] + v(0.0, 0.0, 0.12)).unit(); // looks down on the thief
    let z = (v(-0.06, 0.0, 1.0) - f * f[2]).unit();
    Local { c: c - mm.0[1] * 5.4 + v(0.0, 0.0, 0.2), r: M3([(-f).cross(z), -f, z]), s: 1.2 }
}

fn head(cfg: &Cfg, ss: &Serpent) -> Result<Manifold> {
    let (hh, fdm) = (head_frame(ss), cfg.fdm);
    let mut f = Field::new(hh.c - V3::splat(9.0), hh.c + V3::splat(9.5), cfg.vox(0.058));
    let lb = |pp: &[V3], q: &[f64], n: usize| {
        limb(
            &pp.iter().copied().map(|vv| hh.p(vv)).collect::<Vec<_>>(),
            &q.iter().copied().map(|vv| vv * hh.s).collect::<Vec<_>>(),
            n,
        )
    };
    f.add(hh.ell(v(0.0, 0.6, 1.0), v(2.65, 2.9, 2.9), M3::ID), 0.3);
    f.add(hh.ell(v(0.0, -0.5, -1.0), v(2.2, 2.1, 2.5), M3::ID), 0.7);
    f.add(hh.ell(v(0.0, -1.35, -3.0), v(1.05, 0.95, 0.75), M3::ID), 0.7); // chin
    f.add(lb(&[v(0.0, 0.8, -1.5), v(0.0, 2.0, -3.2), v(0.0, 3.2, -4.0)], &[1.9, 1.9, 1.7], 6), 0.7); // neck
    f.add(lb(&[v(0.0, 1.0, 0.6), v(0.0, 3.8, 0.8)], &[2.3, 1.8], 6), 0.6);
    for s in [-1.0, 1.0] {
        f.add(hh.ell(v(s * 1.45, -1.55, -0.75), v(0.85, 0.75, 0.6), M3::ID), 0.6); // cheekbone
        f.sub(hh.ell(v(s * 1.0, -2.75, 0.18), v(0.78, 0.55, 0.42), M3::ID), 0.35); // socket
        f.add(hh.ell(v(s * 1.0, -1.98, 0.12), v(0.68, 0.52, 0.4), rot(0.0, -s * 7.0, 0.0)), 0.05); // eyeball
        let r = cfg.pick(0.13, 0.2);
        // upper lid
        f.add(
            lb(
                &[v(s * 0.36, -2.38, 0.02), v(s * 0.68, -2.53, 0.36), v(s * 1.1, -2.46, 0.43), v(s * 1.75, -1.95, 0.16)],
                &[r, r * 1.25, r * 1.25, r],
                7,
            ),
            0.06,
        );
        f.add(
            lb(
                &[v(s * 0.36, -2.38, 0.0), v(s * 0.8, -2.45, -0.24), v(s * 1.3, -2.24, -0.2), v(s * 1.75, -1.95, 0.14)],
                &[r * 0.8, r * 0.85, r * 0.85, r * 0.8],
                7,
            ),
            0.06,
        );
        if !fdm {
            f.sub(hh.sphere(v(s * 0.98, -2.56, 0.08), 0.17), 0.04); // pupil
        }
        // brow
        f.add(
            lb(
                &[v(s * 0.3, -2.62, 0.62), v(s * 0.85, -2.5, 1.02), v(s * 1.5, -2.02, 1.02), v(s * 1.98, -1.35, 0.62)],
                &[0.18, 0.24, 0.2, 0.12],
                7,
            ),
            0.12,
        );
        f.add(hh.ell(v(s * 0.36, -2.75, -1.02), v(0.3, 0.35, 0.25), M3::ID), 0.12); // nostril wing
        // long pierced ear
        f.add(
            lb(
                &[
                    v(s * 2.5, -0.1, 1.0),
                    v(s * 2.95, 0.25, 1.1),
                    v(s * 3.0, 0.4, 0.2),
                    v(s * 2.7, 0.0, -0.9),
                    v(s * 2.65, -0.2, -2.0),
                ],
                &[0.32, 0.38, 0.38, 0.36, 0.42],
                8,
            ),
            0.12,
        );
        f.add(hh.ell(v(s * 2.45, 0.2, 0.2), v(0.45, 0.6, 1.2), M3::ID), 0.2);
        f.add(hh.ell(v(s * 2.7, -0.25, -2.6), v(0.62, 0.62, 0.72), M3::ID), 0.06);
        f.add(hh.cone(v(s * 2.7, -0.25, -3.0), v(s * 2.7, -0.25, -3.9), 0.42, cfg.pick(0.3, 0.5)), 0.06);
    }
    f.add(lb(&[v(0.0, -2.55, 0.65), v(0.0, -2.85, -0.1), v(0.0, -3.2, -0.85)], &[0.27, 0.27, 0.4], 6), 0.18); // nose
    // mouth: parted lips, two fangs
    f.add(hh.ell(v(0.0, -2.2, -1.85), v(0.95, 0.6, 0.6), M3::ID), 0.35);
    f.sub(hh.ell(v(0.0, -2.85, -1.88), v(0.72, 0.6, cfg.pick(0.24, 0.2)), M3::ID), 0.08);
    f.add(
        lb(
            &[v(-0.98, -2.2, -1.86), v(-0.45, -2.72, -1.6), v(0.0, -2.76, -1.68), v(0.45, -2.72, -1.6), v(0.98, -2.2, -1.86)],
            &[0.12, 0.21, 0.2, 0.21, 0.12],
            10,
        ),
        0.07,
    );
    f.add(
        lb(
            &[v(-0.92, -2.2, -1.92), v(-0.4, -2.62, -2.2), v(0.4, -2.62, -2.2), v(0.92, -2.2, -1.92)],
            &[0.12, 0.25, 0.25, 0.12],
            8,
        ),
        0.07,
    );
    if !fdm {
        for s in [-1.0, 1.0] {
            f.add(hh.cone(v(s * 0.42, -2.68, -1.62), v(s * 0.4, -2.72, -2.12), 0.13, 0.06), 0.02);
        }
    }
    // crown: diadem, then shrinking tiers to a bud
    let tier = |f: &mut Field, z: f64, r: f64, h: f64| f.add(drum(hh.p(v(0.0, 0.75, z)), hh.r, r * hh.s, h * hh.s), 0.05);
    tier(&mut f, 2.05, 2.98, 0.42);
    let nb = cfg.choose(22, 13);
    for i in 0..nb {
        let a = 2.0 * PI * i as f64 / nb as f64;
        f.add(hh.sphere(v(3.0 * a.sin(), 0.75 - 3.0 * a.cos(), 2.05), cfg.pick(0.26, 0.4)), 0.04);
    }
    for a in arange(-135.0, 136.0, 45.0).collect::<Vec<_>>().into_iter().map(f64::to_radians).collect::<Vec<_>>() {
        // leaves of the diadem
        let o = v(a.sin(), -a.cos(), 0.0);
        let big = if a.abs() < 0.1 { 1.35 } else { 1.0 };
        let b = v(0.0, 0.75, 2.4) + o * 2.75;
        f.add(
            FlatCone::new(
                hh.p(b),
                hh.p(b + o * 0.25 + v(0.0, 0.0, 1.35 * big)),
                0.72 * big,
                cfg.pick(0.25, 0.55),
                cfg.pick(0.8, 1.3),
                hh.r * o.cross(UP),
            )
            .rounded(0.2),
            0.08,
        );
        f.add(hh.ell(b + o * 0.35 + v(0.0, 0.0, 0.35), v(0.3, 0.3, 0.4), M3::ID), 0.05);
    }
    for (z, r, h) in [(2.9, 2.35, 0.5), (3.7, 1.9, 0.42), (4.4, 1.5, 0.4), (5.05, 1.1, 0.36)] {
        tier(&mut f, z, r, h);
        let m = ((2.0 * PI * r / cfg.pick(0.75, 1.3)) as usize).max(8);
        for i in 0..m {
            let a = 2.0 * PI * i as f64 / m as f64;
            f.add(hh.sphere(v(r * a.sin(), 0.75 - r * a.cos(), z + 0.05), cfg.pick(0.22, 0.34)), 0.04);
        }
    }
    f.add(hh.cone(v(0.0, 0.75, 1.5), v(0.0, 0.75, 5.4), 2.3, 0.8), 0.05);
    f.add(hh.ell(v(0.0, 0.75, 5.75), v(0.62, 0.62, 0.75), M3::ID), 0.1);
    f.add(hh.cone(v(0.0, 0.75, 6.0), v(0.0, 0.75, 6.9), 0.42, cfg.pick(0.22, 0.5)), 0.15);
    f.add(hh.ell(v(0.0, -2.35, 2.35), v(0.5, 0.4, 0.62), M3::ID), 0.04); // brow jewel
    f.map(|_, d| d - cfg.pick(0.0, 0.03));
    f.fill_voids();
    f.to_solid()
}

/// Flat drum round c along the third axis of `rr`, h half its height.
fn drum(c: V3, rr: M3, r: f64, h: f64) -> Disc {
    Disc { c, rr, r, h }
}

struct Disc {
    c: V3,
    rr: M3,
    r: f64,
    h: f64,
}

impl Prim for Disc {
    fn bbox(&self) -> (V3, V3) {
        let e = V3::splat(self.r + self.h + 0.3);
        (self.c - e, self.c + e)
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.rr.inv(p - self.c);
        smax(q[0].hypot(q[1]) - self.r, q[2].abs() - self.h, 0.15)
    }
}

/// Pectoral: two strings of beads hung across the front of the neck, with a pendant.
fn collar(cfg: &Cfg, f: &mut Field, ss: &Serpent) {
    for (s0, drop, x1, n, r) in
        [(0.3, 2.6, 4.0_f64, cfg.choose(15, 9), cfg.pick(0.5, 0.68)), (0.22, 3.4, 3.4, cfg.choose(13, 8), cfg.pick(0.46, 0.66))]
    {
        for q in linspace(-1.0, 1.0, n) {
            let (i, c, mm, rr) = ss.at(ss.h0 + s0 * (ss.h1 - ss.h0) - drop * (1.0 - q * q));
            if let Some(p) =
                f.surface_point(c + mm.0[0] * q * x1.min((ss.w[i] * 0.8).max(rr * 0.8)) + mm.0[1] * 0.2, -mm.0[1], 6.0)
            {
                f.add(Sphere(p, r), 0.05);
                if q == 0.0 && s0 > 0.25 {
                    f.add(Ellipsoid(p - mm.0[2] * 1.0, v(0.95, 0.7, 1.2), mm), 0.08);
                }
            }
        }
    }
}

fn goblin(cfg: &Cfg) -> Result<Manifold> {
    let (gg, fdm) = (gob(), cfg.fdm);
    let mut f = Field::new(gg.c - v(9.5, 11.0, 13.0), gg.c + v(9.5, 10.0, 14.0), cfg.vox(0.066));
    let lb = |pp: &[V3], q: &[f64], n: usize| {
        limb(
            &pp.iter().copied().map(|vv| gg.p(vv)).collect::<Vec<_>>(),
            &q.iter().copied().map(|vv| vv.max(cfg.pick(0.3, 0.66))).collect::<Vec<_>>(),
            n,
        )
    };
    f.add(lb(&[v(0.0, 0.1, -2.6), v(0.0, -0.1, 0.0), v(0.0, 0.1, 2.6)], &[1.75, 1.75, 2.0], 6), 0.3);
    f.add(lb(&[v(-1.9, 0.1, 3.3), v(0.0, 0.2, 3.6), v(1.9, 0.1, 3.3)], &[0.95, 1.2, 0.95], 6), 0.4);
    f.add(lb(&[v(0.0, 0.0, 3.6), v(0.0, -0.4, 4.9)], &[0.9, 0.9], 6), 0.3);
    // head thrown back, screaming at the face above
    let h = Local { c: gg.p(v(0.0, -0.6, 6.3)), r: gg.r * rot(-24.0, 0.0, -12.0), s: 1.0 };
    f.add(h.ell(v(0.0, 0.25, 0.35), v(1.95, 1.85, 1.6), M3::ID), 0.3);
    f.add(h.ell(v(0.0, -0.7, -0.75), v(1.35, 1.2, 1.0), M3::ID), 0.4);
    f.sub(h.ell(v(0.0, -1.75, -0.85), v(0.82, 0.95, 0.72), M3::ID), 0.12);
    f.add(
        limb(
            &[v(-0.9, -1.2, -0.7), v(-0.6, -1.6, -1.55), v(0.0, -1.75, -1.75), v(0.6, -1.6, -1.55), v(0.9, -1.2, -0.7)]
                .into_iter()
                .map(|q| h.p(q))
                .collect::<Vec<_>>(),
            &[0.25, 0.27, 0.3, 0.27, 0.25],
            8,
        ),
        0.1,
    );
    f.add(h.ell(v(0.0, -1.2, -1.2), v(0.4, 0.6, 0.25), rot(-15.0, 0.0, 0.0)), 0.06); // tongue
    for x in [-0.5, 0.5] {
        f.add(h.cone(v(x, -1.72, -1.5), v(x, -1.75, -1.02), cfg.pick(0.17, 0.26), cfg.pick(0.07, 0.18)), 0.03);
        f.add(h.cone(v(x * 0.9, -1.72, -0.25), v(x * 0.9, -1.78, -0.62), cfg.pick(0.15, 0.25), cfg.pick(0.07, 0.18)), 0.03);
    }
    // nose
    f.add(
        limb(
            &[v(0.0, -1.4, 0.45), v(0.0, -2.35, 0.15), v(0.0, -2.75, -0.3)].into_iter().map(|q| h.p(q)).collect::<Vec<_>>(),
            &[0.32, 0.42, 0.3],
            6,
        ),
        0.15,
    );
    for s in [-1.0, 1.0] {
        f.add(h.ell(v(s * 0.78, -1.32, 0.5), v(0.5, 0.42, 0.48), M3::ID), 0.05);
        if !fdm {
            f.sub(h.sphere(v(s * 0.78, -1.78, 0.52), 0.16), 0.04);
        }
        f.add(
            limb(
                &[v(s * 0.3, -1.6, 0.95), v(s * 0.8, -1.65, 1.18), v(s * 1.45, -1.1, 0.85)]
                    .into_iter()
                    .map(|q| h.p(q))
                    .collect::<Vec<_>>(),
                &[0.2, 0.26, 0.2],
                5,
            ),
            0.1,
        );
        let side = h.r * v(0.0, -0.55, 0.83);
        f.add(
            FlatCone::new(
                h.p(v(s * 1.5, 0.2, 0.3)),
                h.p(v(s * 4.9, 1.6, 1.5)),
                1.0,
                cfg.pick(0.28, 0.62),
                cfg.pick(0.85, 1.4),
                side,
            )
            .rounded(cfg.pick(0.3, 0.45)),
            0.2,
        );
        f.sub(FlatCone::new(h.p(v(s * 2.1, -0.15, 0.4)), h.p(v(s * 3.9, 0.85, 1.05)), 0.42, 0.1, 0.42, side).rounded(0.12), 0.12);
    }
    for (i, [x, y]) in [[0.0, 0.2], [-0.35, 0.9], [0.3, 1.4]].into_iter().enumerate() {
        // tuft
        f.add(h.cone(v(x * 0.5, y, 1.6), v(x * 1.6, y + 1.5, 2.6 - 0.4 * i as f64), 0.45, cfg.pick(0.16, 0.6)), 0.15);
    }
    // right arm: shoving at the coil; left arm: the jewel held high and away
    f.add(lb(&[v(-1.9, 0.1, 3.3), v(-3.9, -0.5, 3.5), v(-3.5, -2.2, 2.2)], &[0.8, 0.68, 0.6], 3), 0.2);
    for x in [-0.55, 0.0, 0.55] {
        f.add(
            lb(&[v(-3.4 + x * 0.5, -2.2, 2.1), v(-2.9 + x, -2.95, 1.9), v(-2.6 + x * 1.2, -3.2, 1.2)], &[0.4, 0.34, 0.27], 5),
            0.08,
        );
    }
    let (el, wr) = (v(3.9, -0.6, 4.3), v(3.7, -1.9, 7.6));
    f.add(lb(&[v(1.9, 0.1, 3.3), el, wr], &[0.8, 0.66, 0.56], 3), 0.2);
    f.add(gg.sphere(wr, 0.72), 0.15);
    let jc = wr + v(0.1, -0.3, 1.9);
    let (stone, thick) = (cfg.pick(1.4, 1.25), cfg.pick(0.22, 0.52));
    let (at, turn) = (gg.p(jc), gg.r);
    f.add(Func(move |p: V3| gem(p, at, turn, stone) - thick, at - V3::splat(2.6), at + V3::splat(2.6)), 0.02);
    for a in [20.0_f64, 110.0, 200.0, 300.0] {
        let o = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        f.add(
            lb(
                &[wr + o * 0.4 + v(0.0, 0.0, 0.2), wr + o * 1.35 + v(0.2, -0.15, 1.0), wr + o * 1.45 + v(0.3, -0.25, 1.9)],
                &[0.4, 0.33, 0.26],
                5,
            ),
            0.05,
        );
    }
    // kicking legs in ragged breeches
    for (s, kn, an, toe) in [
        (-1.0, v(-2.0, -2.6, -4.6), v(-2.2, -1.2, -7.4), v(-2.6, -3.7, -8.2)),
        (1.0, v(1.6, -0.5, -5.6), v(2.0, 2.4, -7.0), v(2.4, 2.4, -9.8)),
    ] {
        let hip = v(s * 0.9, 0.0, -2.6);
        let (kn, an, toe) = (kn, an, toe);
        f.add(lb(&[hip, kn], &[1.25, 0.98], 3), 0.3);
        f.add(lb(&[kn, kn * 0.4 + an * 0.6, an], &[0.92, 0.75, 0.55], 4), 0.15);
        // breeches hem
        f.add(lb(&[kn + (an - kn) * 0.28 + v(0.0, 0.0, 0.1), kn + (an - kn) * 0.36], &[1.12, 1.0], 2), 0.08);
        let d = (toe - an).unit();
        let w = d.cross(v(0.0, 1.0, 0.3)).unit();
        f.add(lb(&[an - d * 0.5, an + d * 1.5], &[0.68, 0.72], 3), 0.2);
        for q in [-0.6, 0.0, 0.6] {
            f.add(lb(&[an + d * 1.3 + w * q * 0.8, an + d * 2.7 + w * q * 1.5], &[0.44, 0.34], 3), 0.08);
        }
    }
    // belt, crossed strap and knife sheath
    f.add(
        limb(
            &linspace(0.0, 2.0 * PI, 17).map(|a| gg.p(v(1.85 * a.cos(), 0.1 + 1.85 * a.sin(), -2.9))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.33, 0.5); 17],
            2,
        ),
        0.05,
    );
    f.add(gg.cuboid(v(0.0, -1.95, -2.9), v(0.5, 0.3, 0.45), 0.12, M3::ID), 0.04);
    f.add(
        limb(
            &linspace(0.0, 2.0 * PI, 17)
                .map(|a| gg.p(v(2.0 * a.cos(), 0.1 + 2.0 * a.sin(), 1.7 + 1.7 * a.cos())))
                .collect::<Vec<_>>(),
            &vec![cfg.pick(0.36, 0.5); 17],
            2,
        ),
        0.05,
    );
    f.fill_voids();
    f.to_solid()
}

/// Brilliant: octagonal girdle, crown and pavilion.
fn gem(p: V3, c: V3, rr: M3, r: f64) -> f64 {
    let V3([x, y, z]) = rr.inv(p - c);
    (0..8).map(|k| k as f64 * PI / 4.0).fold((z - 0.62 * r).max(-z - 1.1 * r), |d, a| {
        let u = x * a.cos() + y * a.sin();
        d.max(u * 0.75 + z * 0.66 - r * 0.86).max(u * 0.79 - z * 0.61 - r * 0.8)
    })
}

fn altar(cfg: &Cfg, f: &mut Field) {
    let c = v(-3.2, -2.2, 0.0);
    let mm = rot(0.0, 0.0, 18.0);
    for (z0, z1, w) in [(-0.4, 1.8, 5.4), (1.8, 3.4, 4.7), (3.4, 7.6, 3.6), (7.6, 8.6, 4.3)] {
        f.add(Cuboid(c + v(0.0, 0.0, (z0 + z1) / 2.0), v(w, w, (z1 - z0) / 2.0 + 0.05), 0.18, mm), 0.05);
    }
    for a in 0..4 {
        // panels with a boss
        let qq = rot(0.0, 0.0, 18.0 + 90.0 * a as f64);
        f.sub(Cuboid(c + qq * v(0.0, -3.7, 5.5), v(2.5, 0.42, 1.45), 0.12, qq), 0.08);
        f.add(Ellipsoid(c + qq * v(0.0, -3.3, 5.5), v(1.0, 0.6, 1.0), qq), 0.06);
    }
    let top = c + v(0.0, 0.0, 8.6);
    f.add(Ellipsoid(top + v(0.0, 0.0, 0.5), v(3.0, 3.0, 1.2), M3::ID), 0.1);
    for (ring, (n, rr, up, ll, w)) in
        [(cfg.choose(12, 8), 3.0, 0.45, 2.3, cfg.pick(1.05, 1.3)), (cfg.choose(10, 6), 2.3, 1.15, 2.2, cfg.pick(0.95, 1.2))]
            .into_iter()
            .enumerate()
    {
        // stone lotus
        for i in 0..n {
            let a = 2.0 * PI * (i as f64 + 0.5 * ring as f64) / n as f64;
            let o = v(a.cos(), a.sin(), 0.0);
            let b = top + o * (rr - 0.9) + v(0.0, 0.0, 0.7 + 0.45 * ring as f64);
            f.add(
                FlatCone::new(b, b + (o + v(0.0, 0.0, up)).unit() * ll, w, cfg.pick(0.3, 0.7), cfg.pick(0.88, 1.4), o.cross(UP))
                    .rounded(0.25),
                0.06,
            );
        }
    }
    f.add(Cone(top, top + v(0.0, 0.0, 2.1), 1.9, 1.75), 0.1);
    f.sub(Ellipsoid(top + v(0.0, 0.0, 2.95 + 0.6), v(1.35, 1.35, 1.7), M3::ID), 0.06); // empty socket
}

fn column(cfg: &Cfg, f: &mut Field) {
    let (c, r) = (v(-14.4, 15.0, 0.0), 2.35);
    let nf = cfg.pick(12.0, 9.0);
    f.add(Cuboid(c + v(0.0, 0.0, 0.5), v(3.0, 3.0, 0.85), 0.2, rot(0.0, 0.0, 44.0)), 0.05);
    f.add(Ring(c + v(0.0, 0.0, 1.6), UP, 2.35, 0.5), 0.08);
    f.add(Ring(c + v(0.0, 0.0, 2.4), UP, 2.2, 0.35), 0.08);
    let fn_ = move |p: V3| {
        let (x, y) = (p[0] - c[0], p[1] - c[1]);
        let a = y.atan2(x);
        let rho = (x * x + y * y).sqrt();
        let fl = 0.3 * (nf * a / 2.0).sin().abs().powf(0.7);
        let brk = 13.0 + 0.42 * x - 0.3 * y + 0.4 * (2.3 * x + 1.0).sin() * (2.9 * y).cos() + 0.1 * (5.0 * x + 3.0 * y).sin();
        let joint = 0.22 * (-((p[2] - 7.4) / 0.14).powi(2)).exp();
        smax((rho - r + 0.3 - fl + joint) * 0.8, (p[2] - brk) * 0.55, 0.12)
    };
    f.add(Func(fn_, c - v(3.0, 3.0, 0.3), c + v(3.0, 3.0, 17.0)), 0.05);
    let mut pp = Vec::new();
    for t in linspace(0.0, 1.0, 15) {
        // creeper
        let a = (-120.0_f64).to_radians() + t * 7.0;
        pp.push(c + v(a.cos() * 2.5, a.sin() * 2.5, 1.0 + 11.2 * t));
    }
    f.add(limb(&pp, &vec![cfg.pick(0.42, 0.58); 15], 3), 0.08);
    for i in 1..15 {
        let o = (pp[i] - c).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
        for q in [-1.0, 1.0] {
            let t = o.cross(UP) * q;
            let b = pp[i] + o * 0.2;
            f.add(
                FlatCone::new(
                    b,
                    b + t * 1.25 + v(0.0, 0.0, 0.35 * q) + o * 0.2,
                    cfg.pick(0.62, 0.9),
                    cfg.pick(0.25, 0.55),
                    cfg.pick(0.8, 1.3),
                    o.cross(t),
                )
                .rounded(0.2),
                0.08,
            );
        }
    }
}

fn things(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for (x, y, s) in [(-19.0, -9.6, 1.0), (-13.6, -16.6, 1.1), (-7.6, -20.3, 1.0)] {
        // oil lamps
        let g = lay(f, x, y, 0.0, 2.0);
        f.add(Ellipsoid(g + v(0.0, 0.0, 0.35), v(1.5 * s, 1.5 * s, 0.8 * s), M3::ID), 0.1);
        f.add(Ring(g + v(0.0, 0.0, 0.85 * s), UP, 1.3 * s, cfg.pick(0.3, 0.52)), 0.06);
        f.add(
            limb(
                &[g + v(0.0, 0.0, 0.7), g + v(0.1, 0.0, 1.7), g + v(-0.1, 0.1, 2.5), g + v(0.2, 0.0, 3.5)],
                &[cfg.pick(0.5, 0.7), cfg.pick(0.72, 0.85), cfg.pick(0.5, 0.7), cfg.pick(0.15, 0.52)],
                8,
            ),
            0.12,
        );
    }
    // sack burst open under the thief
    let g = lay(f, 9.6, -17.8, 0.0, 2.0);
    f.add(Ellipsoid(g + v(0.0, 0.0, 0.8), v(2.0, 1.6, 1.4), rot(0.0, 0.0, 25.0)), 0.2);
    f.add(limb(&[g + v(-1.3, -0.5, 1.0), g + v(-2.5, -0.9, 0.9)], &[0.7, 0.95], 3), 0.2);
    f.add(Ring(g + v(-1.75, -0.65, 0.95), v(-1.0, -0.35, 0.0).unit(), 0.72, cfg.pick(0.24, 0.4)), 0.05);
    let mut n = 0;
    while n < cfg.choose(34, 12) {
        // coins
        let (x, y) = (rng.normal(13.5, 3.4), rng.normal(-15.6, 2.2));
        if x.hypot(y) > 21.6 || x.hypot(y) < 14.0 {
            continue;
        }
        let p = lay(f, x, y, 0.12, 2.6);
        if p[2] > 2.2 {
            continue;
        }
        let nn = v(rng.normal(0.0, 0.28), rng.normal(0.0, 0.28), 1.0).unit();
        let (rr, h) = (cfg.pick(0.85, 1.0), cfg.pick(0.3, 0.45));
        let qq = axes(nn, SKEW);
        f.add(drum(p, qq, rr, h), 0.02);
        n += 1;
    }
    // dagger
    let g = lay(f, 1.6, -20.3, 0.25, 2.0);
    let d = v(1.0, 0.12, 0.0).unit();
    f.add(FlatCone::new(g, g + d * 4.0, 0.62, cfg.pick(0.12, 0.35), cfg.pick(0.6, 0.95), d.cross(UP)).rounded(0.15), 0.03);
    f.add(limb(&[g - d.cross(UP) * 1.1, g + d.cross(UP) * 1.1], &vec![cfg.pick(0.33, 0.5); 2], 2), 0.05);
    f.add(limb(&[g, g - d * 1.9], &vec![cfg.pick(0.36, 0.52); 2], 2), 0.05);
    f.add(Sphere(g - d * 2.1, 0.55), 0.05);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(127);
    let mut f = yokai::new_field(cfg, D, 43.5, cfg.pick(0.1, 0.115));
    f.add(yokai::ground(base_dims(D).0, Style::Flagstone, 5, 0.0, cfg.pick(1.0, 0.6)), 0.0);
    altar(cfg, &mut f);
    column(cfg, &mut f);
    things(cfg, &mut f, &mut rng);
    let ss = Arc::new(Serpent::new(cfg));
    for coil in Coil::all(&ss) {
        f.add(coil, 0.0);
    }
    let thick = ss.r.iter().position(|&r| r > 2.25).unwrap_or(0);
    for s in [ss.s[thick], ss.len * 0.47, ss.len - 35.0] {
        ss.band(&mut f, s, if s < ss.len * 0.4 { 1.2 } else { 1.5 });
    }
    collar(cfg, &mut f, &ss);
    let mut m = yokai::finish(cfg, &mut f, D, cfg.vox(0.019))?;
    for part in [head(cfg, &ss)?, goblin(cfg)?] {
        // on finer grids of their own
        m = m.union(&part.simplify(cfg.vox(0.006)).translate(0.0, 0.0, base_dims(D).1));
    }
    let m = largest(m);
    figure(m, &[])
}
