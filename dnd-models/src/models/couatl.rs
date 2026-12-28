//! Couatl, Medium, 25 mm base: the feathered serpent, come home to find an imp at its egg.
use crate::bases::{Style, base_dims};
use crate::geom::M3;
use crate::geom::{V3, interp, linspace, modulo, rot, v};
use crate::kits::common::{Sites, arclen, gradient};
use crate::kits::folk::Clip;
use crate::kits::limbs::limb;
use crate::kits::monster;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::lay;
use crate::kits::parts::Slab;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cuboid, Ellipsoid, Field, Func, Local, Prim, Sphere};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

/// The serpent from the head: point, radius, direction of the belly.
const TRUNK: [(V3, f64, V3); 20] = [
    (v(0.75, -3.1, 23.6), 1.42, v(0.0, -0.5, -1.0)),
    (v(0.35, -0.6, 24.3), 1.5, v(0.0, -0.5, -1.0)),
    (v(-0.1, 1.5, 22.6), 1.65, v(0.0, -1.0, -0.4)),
    (v(-0.5, 2.3, 19.2), 1.95, v(0.0, -1.0, 0.0)),
    (v(-0.5, 1.7, 15.6), 2.0, v(0.0, -1.0, 0.1)),
    (v(0.5, 1.7, 12.0), 2.0, v(0.0, -1.0, 0.0)),
    (v(3.0, 3.4, 9.3), 1.95, v(-0.6, -1.0, -0.6)),
    (v(5.7, 1.7, 7.4), 1.9, v(-0.8, -0.2, -1.0)),
    (v(6.3, -2.4, 5.9), 1.85, v(-0.7, 0.3, -1.0)),
    (v(3.7, -6.3, 4.5), 1.8, v(-0.4, 0.7, -1.0)),
    (v(-1.0, -7.8, 3.2), 1.75, v(0.0, 0.7, -1.0)),
    (v(-5.7, -6.0, 2.2), 1.65, v(0.4, 0.5, -1.0)),
    (v(-8.6, -1.6, 1.6), 1.55, v(0.3, 0.0, -1.0)),
    (v(-8.4, 3.6, 1.4), 1.45, v(0.2, -0.2, -1.0)),
    (v(-5.0, 7.7, 1.3), 1.35, v(0.0, -0.2, -1.0)),
    (v(0.3, 9.2, 1.2), 1.25, v(0.0, -0.2, -1.0)),
    (v(5.4, 7.8, 1.15), 1.15, v(0.0, 0.0, -1.0)),
    (v(9.0, 4.2, 1.3), 1.05, v(0.0, 0.0, -1.0)),
    (v(10.4, 0.2, 2.8), 0.98, v(-0.6, 0.0, -1.0)),
    (v(10.6, -3.0, 6.0), 0.92, v(-1.0, 0.0, 0.0)),
];
const IMP: V3 = v(6.7, -5.7, 11.9);
static IMP_R: LazyLock<M3> = LazyLock::new(|| rot(6.0, 3.0, 20.0));
static IMP_D: LazyLock<Local> = LazyLock::new(|| Local { c: IMP, r: *IMP_R, s: 0.95 });
static BODY: LazyLock<Vec<(V3, f64, V3)>> = LazyLock::new(wound);
const HC: V3 = v(0.95, -4.2, 23.4);
static HR: LazyLock<M3> = LazyLock::new(|| rot(24.0, 0.0, 24.0));
static UP: LazyLock<Local> = LazyLock::new(|| Local { c: HC, r: *HR * rot(-22.0, 0.0, 0.0), s: 1.0 });
static LO: LazyLock<Local> = LazyLock::new(|| Local { c: HC, r: *HR * rot(24.0, 0.0, 0.0), s: 1.0 });
const PC: V3 = v(0.0, 0.9, 0.0);
const TIERS: [V3; 3] = [v(5.9, 0.0, 2.6), v(4.7, 2.6, 5.1), v(3.55, 5.1, 7.4)];
const EGG: V3 = v(-0.6, -1.15, 9.0);
/// The body, and the end of the tail, one and a half turns round the imp's waist, then up.
fn wound() -> Vec<(V3, f64, V3)> {
    let mut out = TRUNK.to_vec();
    let end = IMP_R.inv(TRUNK[TRUNK.len() - 1].0 - IMP);
    let a0 = end[1].atan2(end[0]);
    let n = 12;
    for i in 1..n + 1 {
        let u = i as f64 / n as f64;
        let a = a0 - 2.0 * PI * 1.5 * u;
        let o = v(a.cos(), a.sin(), 0.0);
        out.push((IMP_D.p(o * 1.62 + v(0.0, 0.0, -1.25 + 2.3 * u)), 0.88 - 0.3 * u, -(*IMP_R * o)));
    }
    let (e, d) = (out[out.len() - 1].0, (out[out.len() - 1].0 - out[out.len() - 2].0).unit());
    let b = out[out.len() - 1].2;
    out.extend([(e + d * 0.8 + v(0.0, 0.0, 0.9), 0.55, b), (e + d * 1.0 + v(0.0, 0.0, 2.2), 0.5, b)]);
    out
}

/// A feather: a thin blade along p0 + d L u + bend L u^2, broad in the plane square to nrm, with a quill and barbs on resin.
struct Plume {
    c: [V3; 9],
    nrm: V3,
    len: f64,
    /// Half width; width of the root as a fraction of it.
    w: f64,
    root: f64,
    /// How far the edges curl away from nrm.
    cup: f64,
    t: f64,
    barbs: bool,
}

impl Plume {
    fn new(cfg: &Cfg, p0: V3, d: V3, len: f64, w: f64, nrm: V3) -> Plume {
        let c = std::array::from_fn(|i| p0 + d.unit() * (len * i as f64 / 8.0));
        Plume { c, nrm: nrm.unit(), len, w, root: 0.55, cup: 0.0, t: cfg.pick(0.37, 0.6), barbs: !cfg.fdm }
    }
    fn bend(mut self, b: V3) -> Plume {
        let len = self.len;
        self.c.iter_mut().enumerate().for_each(|(i, c)| *c = *c + b * (len * (i as f64 / 8.0).powi(2)));
        self
    }
    fn cup(self, cup: f64) -> Plume {
        Plume { cup, ..self }
    }
    fn root(self, root: f64) -> Plume {
        Plume { root, ..self }
    }
    fn plain(self) -> Plume {
        Plume { barbs: false, ..self }
    }
}

impl Prim for Plume {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.w + self.t + self.cup);
        let [lo, hi] = [V3::min, V3::max].map(|f| self.c.iter().fold(self.c[0], |a, &b| f(a, b)));
        (lo - m, hi + m)
    }
    fn at(&self, p: V3) -> f64 {
        // nearest piece of the shaft: place along it, how far past its ends, across, off the face
        let mut best = (f64::MAX, [0.0; 4]);
        for i in 0..8 {
            let (q, e) = (p - self.c[i], self.c[i + 1] - self.c[i]);
            let ln = e.len();
            let t = e / ln;
            let s = q.dot(t);
            let sc = s.clamp(0.0, ln);
            let r = (q - t * sc).len();
            if r < best.0 {
                let n = self.nrm.perp(t);
                best = (r, [(i as f64 + sc / ln) / 8.0, s - sc, q.dot(t.cross(n)), q.dot(n)]);
            }
        }
        let [u, past, across, off] = best.1;
        let k = 0.62;
        let y = (u / k).clamp(0.0, 1.0);
        let av = across.abs();
        let mut th = self.t * (1.0 - 0.06 * (av / self.w).clamp(0.0, 1.0));
        if self.barbs {
            th += 0.13 * (-(across / 0.13).powi(2)).exp();
            let ph = (u * self.len + 0.9 * av) / 0.62;
            th -= 0.06 * (PI * ph).sin().powi(6) * ((av - 0.12) / 0.1).clamp(0.0, 1.0);
        }
        let off = off + self.cup * (across / self.w).powi(2);
        // outline: straight sides, then half an ellipse
        let (a, b) = (self.len * (1.0 - k), self.w);
        let s = (u - k) * self.len + past.max(0.0);
        let o = if s > 0.0 {
            let k0 = (s / a).hypot(av / b);
            let k1 = (s / (a * a)).hypot(av / (b * b)) + 1e-6;
            if k0 < 0.2 { -b * 0.8 } else { k0 * (k0 - 1.0) / k1 }
        } else {
            av - self.w * (self.root + (1.0 - self.root) * y * y * (3.0 - 2.0 * y))
        };
        ((o + self.t).max(0.0).hypot(off).hypot(past.min(0.0)) - th) * 0.85
    }
}

/// Part of a prim where `cut` is below 0.
fn inside<A: Prim>(a: A, cut: impl Fn(V3) -> f64 + Send + Sync + 'static, k: f64) -> Clip<A, impl Prim> {
    Clip(a, Func(cut, V3::splat(-99.0), V3::splat(99.0)), k)
}

/// Dense centerline: points, radii, tangents, back (away from the belly) and side.
struct Line {
    p: Vec<V3>,
    r: Vec<f64>,
    t: Vec<V3>,
    back: Vec<V3>,
    side: Vec<V3>,
}

fn frames(n: usize) -> Line {
    let row = |&(p, r, b): &(V3, f64, V3)| {
        let b = b.unit();
        [p[0], p[1], p[2], r, b[0], b[1], b[2]]
    };
    let c = monster::loft::curve(&BODY.iter().map(row).collect::<Vec<_>>(), n);
    let p = c.iter().map(|q| v(q[0], q[1], q[2])).collect::<Vec<_>>();
    let t = gradient(&p).into_iter().map(|t| t.unit()).collect::<Vec<_>>();
    let back = c.iter().zip(&t).map(|(q, &t)| (-v(q[4], q[5], q[6])).perp(t)).collect::<Vec<_>>();
    let side = t.iter().zip(&back).map(|(t, &b)| t.cross(b)).collect();
    Line { r: c.iter().map(|q| q[3]).collect(), p, t, back, side }
}

fn body(f: &mut Field, ff: &Line) {
    let last = ff.p.len() - 1;
    for i in (0..last).step_by(60) {
        let j = (i + 60).min(last);
        let mut pts = ff.p[i..=j].iter().copied().step_by(12).collect::<Vec<_>>();
        if (j - i) % 12 > 0 {
            pts.push(ff.p[j]);
        }
        f.add(limb(&pts, &[ff.r[i], ff.r[(i + j) / 2], ff.r[j]], 3), 0.05);
    }
}

/// Keeled scales in staggered rows as relief of the skin; broad scutes along the belly.
fn scales(cfg: &Cfg, f: &mut Field, ff: &Line) {
    let (amp_s, amp_b) = cfg.choose((0.17, 0.2), (0.0, 0.16));
    let cum = arclen(&ff.p);
    let line = Sites::new(ff.p.clone(), 0.5);
    let mut grow = vec![0.0];
    for i in 1..cum.len() {
        let step = (cum[i] - cum[i - 1]) / (0.42 * (0.5 * (ff.r[i] + ff.r[i - 1])).powf(0.8) * 1.15);
        grow.push(grow[i - 1] + step);
    }
    f.map(|p, d| {
        if d.abs() >= 0.55 {
            return d;
        }
        let [(i, _)] = line.nearest(p, 5.0);
        let e = p - ff.p[i];
        let l = cum[i] + e.dot(ff.t[i]);
        let a = e.dot(ff.side[i]).atan2(e.dot(ff.back[i])); // 0 on the back, +-pi on the belly
        let near = i.saturating_sub(30)..(i + 31).min(cum.len());
        let dens = if l < 0.0 { 0.0 } else { interp(l, &cum[near.clone()], &grow[near]) };
        let girth = (ff.r[i] / 1.5).clamp(0.55, 1.0);
        // diamond lattice: the two families of oblique lines
        let q = a / (2.0 * PI) * 18.0;
        // nearest scale among three rows; each is a leaf with its free tip toward the tail
        let leaf = |row: f64| {
            let qq = q - 0.5 * modulo(row, 2.0);
            let dq = qq - qq.round_ties_even();
            let x = dens - row;
            let e = 1.0 - (dq / 0.56).hypot((x - 0.35) / 0.95);
            if e <= 0.0 {
                return -1.0;
            }
            let rise = 0.35 + 0.65 * (x + 0.3).clamp(0.0, 1.3) / 1.3 * (e / 0.22).clamp(0.0, 1.0);
            let keel = 0.28 * (-(dq / 0.1).powi(2)).exp() * (e / 0.4).clamp(0.0, 1.0);
            (rise + keel) * (e / 0.12).clamp(0.0, 1.0)
        };
        let row = dens.floor();
        let sc = leaf(row - 1.0).max(leaf(row)).max(leaf(row + 1.0)).clamp(0.0, 1.2) - 0.5;
        let z = modulo(dens * 0.8, 1.0);
        let be = (z / 0.8).clamp(0.0, 1.0) - ((z - 0.8) / 0.2).clamp(0.0, 1.0) - 0.5; // scutes: rising to a lip, then a step
        let w = ((a.abs() - 2.25) / 0.12).clamp(0.0, 1.0);
        let edge = (-((a.abs() - 2.25) / 0.09).powi(2)).exp();
        let fade = girth * (l - 0.4).clamp(0.0, 1.0) * ((0.55 - d.abs()) / 0.3).clamp(0.0, 1.0);
        d - fade * (amp_s * sc * (1.0 - w) + amp_b * be * w - 0.1 * edge)
    });
}

/// Feathers lying back down the spine, thinning out along the coils.
fn mane(cfg: &Cfg, f: &mut Field, ff: &Line) {
    let Line { p: cc, r: rr, t: tt, back: bb, side: ss } = ff;
    let cum = arclen(cc);
    let (mut s, mut row) = (3.4, 0);
    while s < cfg.pick(43.0, 42.0) {
        let i = cum.partition_point(|&q| q < s);
        let g = interp(s, &[0.0, 14.0, 26.0, 47.0], &[1.0, 1.0, 0.72, 0.42]);
        for o in if row % 2 == 1 { vec![-0.42, 0.42] } else { vec![-0.85_f64, 0.0, 0.85] } {
            if s > 27.0 && o.abs() > 0.5 {
                continue;
            }
            let n = bb[i] * o.cos() + ss[i] * o.sin();
            let ln = 3.3 * g * (1.0 - 0.16 * o.abs());
            f.add(
                Plume::new(
                    cfg,
                    cc[i] + n * (rr[i] * 0.93),
                    tt[i] + n * 0.2,
                    ln,
                    (cfg.pick(0.78, 1.0) * g).max(cfg.pick(0.55, 0.88)),
                    n + tt[i] * -0.2,
                )
                .bend(n * 0.1 + ss[i] * 0.08 * o)
                .cup(0.12),
                0.06,
            );
        }
        s += cfg.pick(1.35, 1.9) * (0.45 + 0.55 * g);
        row += 1;
    }
}

fn head(cfg: &Cfg, f: &mut Field) {
    let (uu, ll) = (&*UP, &*LO);
    let zu = |p: V3| -UP.inv(p)[2];
    let zl = |p: V3| LO.inv(p)[2];
    f.add(
        limb(
            &[BODY[0].0, BODY[0].0 * 0.4 + HC * 0.6 + *HR * v(0.0, 0.0, 0.15), HC + *HR * v(0.0, -0.6, 0.1)],
            &[1.45, 1.6, 1.35],
            5,
        ),
        0.5,
    );
    f.add(inside(uu.ell(v(0.0, -0.7, 0.2), v(2.15, 2.5, 1.75), M3::ID), zu, 0.25), 0.35);
    f.add(inside(uu.ell(v(0.0, -3.4, 0.05), v(1.45, 2.9, cfg.pick(1.35, 1.5)), M3::ID), zu, 0.25), 0.45);
    f.add(inside(ll.ell(v(0.0, -2.7, 0.1), v(1.6, 3.4, cfg.pick(1.45, 1.6)), M3::ID), zl, 0.25), 0.35);
    f.add(ll.ell(v(0.0, 0.0, -0.35), v(1.75, 1.8, 0.95), M3::ID), 0.4);
    for s in [-1.0, 1.0] {
        f.add(uu.ell(v(s * 1.5, 0.1, 0.3), v(1.0, 1.7, 1.0), rot(0.0, 0.0, s * 10.0)), 0.4); // venom glands
        f.add(ll.ell(v(s * 1.2, -0.6, -0.25), v(0.75, 1.5, 0.7), M3::ID), 0.3);
    }
    if !cfg.fdm {
        // small keeled scales over the cheeks and crown
        for (jt, up) in [(uu, 1.0), (ll, -1.0)] {
            f.map_box(jt.c - V3::splat(7.0), jt.c + V3::splat(7.0), |p, d| {
                let V3([x, y, z]) = jt.inv(p);
                if d.abs() >= 0.4 || z * up <= 0.12 || y <= -4.6 || y >= 1.6 {
                    return d;
                }
                let (row, a) = (y / 0.52, x.atan2((z + 0.5) * up) / 0.36);
                // two interleaved lattices
                let cell = |o: f64| {
                    let (p, a) = (row - o, a - o);
                    (p - p.round_ties_even()).hypot(a - a.round_ties_even())
                };
                d - 0.13 * (((0.56 - cell(0.0).min(cell(0.5))) / 0.2).clamp(0.0, 1.0) - 0.6)
            });
        }
    }
    // inside of the mouth
    f.sub(uu.ell(v(0.0, -2.9, -0.1), cfg.choose(v(1.0, 2.6, 0.55), v(0.7, 2.2, 0.38)), M3::ID), 0.15);
    f.sub(ll.ell(v(0.0, -2.8, 0.2), cfg.choose(v(1.0, 2.6, 0.52), v(0.7, 2.2, 0.42)), M3::ID), 0.15);
    f.sub(Ellipsoid(HC + *HR * v(0.0, -0.9, 0.0), cfg.choose(v(1.1, 1.5, 0.85), v(0.8, 1.3, 0.6)), *HR), 0.3);
    // stretched skin at the corners
    for s in [-1.0, 1.0] {
        let (a, b) = (uu.p(v(s * 1.55, -1.0, 0.2)), ll.p(v(s * 1.45, -1.0, -0.15)));
        f.add(limb(&[a, (a + b) / 2.0 + *HR * v(-s * 0.15, 0.35, 0.0), b], &[0.55, cfg.pick(0.45, 0.56), 0.55], 4), 0.2);
        // lips
        for (jt, w, l, bow, z) in [(uu, 1.42, 5.0, 0.16, 0.12), (ll, 1.5, 4.85, 0.0, -0.1)] {
            f.add(
                limb(
                    &linspace(0.02, 1.565, 9)
                        .map(|t| jt.p(v(s * w * t.cos().powf(0.7), -1.1 - l * t.sin(), z + bow * (2.0 * t).sin())))
                        .collect::<Vec<_>>(),
                    &cfg.choose(vec![0.38, 0.36, 0.34], vec![0.52, 0.52, 0.5]),
                    3,
                ),
                0.12,
            );
        }
        // fangs, and a few small teeth
        f.add(
            limb(
                &[uu.p(v(s * 0.78, -4.6, 0.1)), uu.p(v(s * 0.8, -4.75, -0.95)), uu.p(v(s * 0.74, -4.25, -2.1))],
                &[cfg.pick(0.45, 0.58), cfg.pick(0.37, 0.55), cfg.pick(0.25, 0.52)],
                5,
            ),
            0.12,
        );
        for y in cfg.choose(&[-3.4, -2.5, -1.7][..], &[]).iter().copied() {
            f.add(uu.cone(v(s * 1.1, y, 0.05), v(s * 1.06, y + 0.2, -0.72), 0.33, 0.24), 0.06);
        }
        for y in cfg.choose(&[-4.6, -3.6, -2.7][..], &[-4.3]).iter().copied() {
            f.add(
                ll.cone(
                    v(s * (if y > -4.0 { 1.15 } else { 0.8 }), y, 0.0),
                    v(s * (if y > -4.0 { 1.1 } else { 0.76 }), y + 0.2, cfg.pick(0.85, 0.9)),
                    cfg.pick(0.34, 0.5),
                    cfg.pick(0.24, 0.46),
                ),
                0.06,
            );
        }
        // eye under a heavy brow scale
        let e = v(s * 1.32, -2.05, 1.02);
        f.sub(uu.sphere(e + v(s * 0.28, -0.12, 0.02), 0.62), 0.12);
        f.add(uu.sphere(e, 0.68), 0.03);
        if !cfg.fdm {
            f.sub(uu.ell(e + v(s * 0.62, -0.2, 0.0), v(0.24, 0.17, 0.45), rot(0.0, 0.0, s * 18.0)), 0.03);
        }
        f.add(
            limb(
                &[
                    uu.p(v(s * 0.75, -3.35, 1.1)),
                    uu.p(v(s * 1.25, -2.4, 1.72)),
                    uu.p(v(s * 1.75, -1.3, 1.7)),
                    uu.p(v(s * 2.1, 0.0, 1.55)),
                ],
                &[0.3, 0.46, 0.5, 0.34],
                5,
            ),
            0.12,
        );
        f.add(
            limb(
                &[uu.p(v(s * 1.35, -2.85, 0.55)), uu.p(v(s * 1.82, -2.0, 0.42)), uu.p(v(s * 1.95, -1.2, 0.75))],
                &[0.24, 0.3, 0.24],
                5,
            ),
            0.12,
        );
        // nostril and the scroll of the snout
        f.sub(uu.ell(v(s * 0.6, -5.55, 0.75), v(0.2, 0.34, 0.22), M3::ID), 0.08);
        f.add(
            limb(
                &[uu.p(v(s * 0.3, -4.0, 1.25)), uu.p(v(s * 0.5, -5.1, 1.2)), uu.p(v(s * 0.42, -5.95, 0.95))],
                &[0.28, 0.36, 0.26],
                4,
            ),
            0.15,
        );
        if !cfg.fdm {
            for (y, z) in [(-4.9, 0.55), (-4.0, 0.62), (-3.2, 0.6)] {
                // heat pits along the lip
                if let Some(q) = f.surface_point(uu.p(v(s * 0.4, y, z)), uu.r * v(s, 0.0, 0.0), 3.0) {
                    f.sub(Sphere(q, 0.17), 0.06);
                }
            }
        }
    }
    // nose horn
    f.add(
        limb(
            &[uu.p(v(0.0, -5.3, 1.0)), uu.p(v(0.0, -6.05, 1.5)), uu.p(v(0.0, -5.75, 2.15))],
            &[0.55, 0.45, cfg.pick(0.32, 0.5)],
            5,
        ),
        0.2,
    );
    // head shields
    if !cfg.fdm {
        for [a, b] in [
            [v(0.0, -4.2, 2.0), v(0.0, 0.6, 2.4)],
            [v(-1.1, -1.7, 2.0), v(1.1, -1.7, 2.0)],
            [v(-0.8, -3.2, 2.0), v(0.8, -3.2, 2.0)],
            [v(-1.4, 0.0, 2.0), v(1.4, 0.0, 2.0)],
        ] {
            let pts = linspace(0.0, 1.0, 6)
                .map(|t| {
                    f.surface_point(
                        uu.p((a * (1.0 - t) + b * t).zip(v(1.0, 1.0, 0.0), |a, b| a * b) + v(0.0, 0.0, 0.4)),
                        uu.r.0[2],
                        3.0,
                    )
                })
                .collect::<Vec<_>>();
            let pts = pts.into_iter().flatten().collect::<Vec<_>>();
            if pts.len() > 2 {
                f.sub(limb(&pts, &[0.1, 0.1], 3), 0.06);
            }
        }
    }
    // tongue
    let t = vec![ll.p(v(0.0, -1.4, 0.0)), ll.p(v(0.0, -3.2, 0.45)), ll.p(v(-0.1, -4.9, 1.15)), ll.p(v(-0.35, -6.2, 1.2))];
    f.add(limb(&t, &[0.55, cfg.pick(0.44, 0.58), cfg.pick(0.38, 0.57)], 5), 0.1);
    for s in [-1.0, 1.0] {
        f.add(
            yokai::rod(
                cfg,
                &[
                    t[t.len() - 1] - ll.r * v(0.0, -0.3, 0.0),
                    t[t.len() - 1] + ll.r * v(s * 0.45, -0.7, 0.1),
                    t[t.len() - 1] + ll.r * v(s * 0.95, -1.3, 0.6),
                ],
                &[0.36, 0.32, 0.28],
                4,
            ),
            0.06,
        );
    }
}

/// Two rings of plumes round the neck behind the head.
fn ruff(cfg: &Cfg, f: &mut Field) {
    let c = HC + *HR * v(0.0, 1.15, 0.15);
    for (y, ll, w, sweep, n, off) in
        [(0.55, 5.2, 0.95, 0.62, cfg.choose(15, 11), 0.0), (0.0, 3.5, 0.8, 0.45, cfg.choose(15, 11), 0.5)]
    {
        for i in 0..n {
            let a = 2.0 * PI * (i as f64 + off) / n as f64;
            let o = *HR * v(a.sin(), 0.0, a.cos());
            let back = *HR * v(0.0, 1.0, 0.0);
            let up = 0.5 + 0.5 * a.cos();
            let ln = ll * (0.66 + 0.34 * up.powf(0.8)) * (1.0 + 0.05 * (if i % 2 == 0 { 1.0 } else { -1.0 }));
            let d = (o + back * sweep).unit();
            f.add(
                Plume::new(cfg, c + back * y + o * 1.15, d, ln, w * (0.85 + 0.15 * up), back - o * sweep)
                    .bend(back * 0.17)
                    .cup(0.1)
                    .root(0.6),
                0.07,
            );
        }
    }
}

/// Raised wing; its surface is the plane of the arm turned out to the side.
fn wing(cfg: &Cfg, f: &mut Field, s: f64, [sh, el, wr, tip]: [V3; 4], back: f64, open: f64) {
    let e1 = v(s * 1.0, back, 0.0).unit(); // outward
    let ez = v(0.0, 0.0, 1.0);
    let nr = e1.cross(ez).unit(); // normal of the wing plane
    let nr = if nr[1] < 0.0 { nr } else { -nr }; // its front face
    let jt = monster::loft::curve3(&[sh, el, wr, tip], 61);
    let fit = |p: V3, d: V3, mut ll: f64, b: f64| {
        // shorten the feather to stay over the base
        while {
            let q = p + d * ll + v(0.0, b * ll, 0.0);
            q[0].hypot(q[1])
        } > 11.75
            && ll > 1.5
        {
            ll -= 0.1;
        }
        ll
    };
    let uu = |j: f64| (60.0 - j) / 48.0;
    let mut rows = Vec::new();
    // flight feathers: (place on the arm 0..1, angle above the horizontal, length)
    let n = cfg.choose(15, 10);
    for i in 0..n {
        let u = i as f64 / (n as f64 - 1.0);
        let j = 60.0 - 48.0 * u.powf(0.9);
        let ang = (88.0 - open - (148.0 - open) * u.powf(0.95)).to_radians();
        rows.push([j, ang, interp(u, &[0.0, 0.12, 0.3, 0.6, 1.0], &[10.2, 10.6, 9.2, 7.6, 5.2]), cfg.pick(0.98, 1.2)]);
    }
    for [j, ang, ll, w] in rows {
        let p = jt[j.round_ties_even() as usize];
        let d = e1 * ang.cos() + ez * ang.sin();
        let sweep = 0.26 * (1.0 - uu(j));
        let ll = fit(p, d, ll, sweep);
        let tl = nr * 1.0 + nr.cross(d) * 0.2 * s; // each overlaps the next
        f.add(Plume::new(cfg, p - nr * 0.15, d, ll, w, tl).bend(v(0.0, sweep, 0.0) + ez * -0.03).cup(0.06).root(0.7), 0.05);
    }
    for face in [nr, -nr] {
        for (m, a0, a1, l0, l1, w, lift) in
            [(cfg.choose(12, 8), 84.0, -54.0, 5.4, 3.3, 0.95, 0.32), (cfg.choose(11, 7), 80.0, -48.0, 3.0, 2.1, 0.8, 0.62)]
        {
            for i in 0..m {
                // greater and lesser coverts, front and back
                let u = (i as f64 + 0.3) / m as f64;
                let p = jt[(59.0 - 46.0 * u).round_ties_even() as usize];
                let ang = (a0 - open + (a1 - a0 + open) * u).to_radians();
                let d = e1 * ang.cos() + ez * ang.sin();
                f.add(
                    Plume::new(
                        cfg,
                        p + face * lift * 0.9,
                        d - face * 0.05,
                        fit(p, d, l0 + (l1 - l0) * u, 0.0),
                        cfg.pick(w, w * 1.25),
                        face + nr.cross(d) * 0.18 * s,
                    )
                    .bend(v(0.0, 0.12 * (1.0 - u), 0.0))
                    .cup(0.1)
                    .root(0.7),
                    0.05,
                );
            }
        }
    }
    f.add(limb(&jt.iter().copied().step_by(6).collect::<Vec<_>>(), &[1.35, 0.95, 0.85, 0.72, 0.5], 3), 0.25);
    f.add(Ellipsoid(sh * 0.7 + el * 0.3, v(1.5, 1.3, 1.2), M3::ID), 0.5);
    f.add(Sphere(wr, 0.95), 0.3);
    // alula
    f.add(
        limb(
            &[wr, wr + ez * 0.9 - e1 * 0.55 + nr * 0.3, wr + ez * 2.0 - e1 * 0.55 + nr * 0.4],
            &[0.6, 0.55, cfg.pick(0.32, 0.5)],
            4,
        ),
        0.12,
    );
    if !cfg.fdm {
        // small scale-like feathers over the arm
        for i in (1..58).step_by(3) {
            for face in [nr, -nr] {
                let t = (jt[i + 1] - jt[i - 1]).unit();
                let o = face.cross(t);
                let o = if o.dot(e1 - ez) > 0.0 { o } else { -o };
                let r = interp(i as f64, &[0.0, 10.0, 25.0, 60.0], &[1.25, 1.0, 0.72, 0.6]);
                for k in if i < 16 { vec![-0.75_f64, 0.0, 0.8] } else { vec![-0.35, 0.35] } {
                    let n = (face * k.cos() + o * k.sin()).unit();
                    f.add(
                        Plume::new(
                            cfg,
                            jt[i] + n * r,
                            t * 0.75 + o * 0.55 + n * 0.1,
                            if i < 25 { 1.75 } else { 1.35 },
                            0.62,
                            n - t * 0.1,
                        )
                        .cup(0.12)
                        .plain(),
                        0.05,
                    );
                }
            }
        }
    }
}

fn imp(cfg: &Cfg, f: &mut Field) {
    let dd = &*IMP_D;
    let lm = |f: &mut Field, q: &[V3], r: &[f64], n: usize, k: f64| {
        f.add(
            limb(
                &q.iter().copied().map(|x| dd.p(x)).collect::<Vec<_>>(),
                &r.iter().copied().map(|x| (x * dd.s).max(cfg.pick(0.33, 0.56))).collect::<Vec<_>>(),
                n,
            ),
            /*k*/ k,
        )
    };
    f.add(dd.ell(v(0.0, 0.0, 1.7), v(1.35, 1.0, 1.25), M3::ID), 0.0);
    f.add(dd.ell(v(0.0, -0.1, 0.0), v(0.95, 0.85, 1.4), M3::ID), 0.4);
    f.add(dd.ell(v(0.0, 0.0, -1.6), v(1.1, 0.95, 0.9), M3::ID), 0.35);
    if !cfg.fdm {
        for z in [1.2, 1.65, 2.1] {
            // ribs
            for s in [-1.0, 1.0] {
                lm(
                    f,
                    &[v(s * 0.15, -0.95, z + 0.1), v(s * 0.8, -0.8, z), v(s * 1.3, -0.1, z + 0.25)],
                    &[0.18, 0.2, 0.18],
                    4,
                    0.12,
                );
            }
        }
    }
    // head thrown back
    let gg = Local { c: dd.p(v(0.0, -0.45, 4.15)), r: dd.r * rot(-20.0, 0.0, -42.0), s: dd.s * 1.24 };
    f.add(limb(&[dd.p(v(0.0, 0.0, 2.5)), gg.p(v(0.0, 0.2, -0.7))], &[0.6, 0.6], 3), 0.25);
    f.add(gg.ell(v(0.0, 0.1, 0.35), v(1.3, 1.3, 1.2), M3::ID), 0.12);
    f.add(gg.ell(v(0.0, -0.65, -0.55), v(0.85, 0.85, 0.85), M3::ID), 0.3);
    f.add(gg.ell(v(0.0, -0.7, -1.05), v(0.84, 0.95, 0.72), M3::ID), 0.2); // dropped jaw
    f.sub(gg.ell(v(0.0, -1.5, -0.66), cfg.choose(v(0.48, 0.75, 0.4), v(0.4, 0.4, 0.34)), M3::ID), 0.07);
    f.add(
        limb(
            &[gg.p(v(0.0, -0.6, -1.05)), gg.p(v(0.05, -1.4, -1.05)), gg.p(v(0.2, -2.0, -1.4))],
            &cfg.choose(vec![0.34, 0.34, 0.28], vec![0.5, 0.52, 0.5]),
            4,
        ),
        0.06,
    );
    for s in [-1.0, 1.0] {
        f.sub(gg.ell(v(s * 0.52, -1.15, 0.38), v(0.38, 0.32, 0.36), M3::ID), 0.1);
        f.add(gg.sphere(v(s * 0.52, -1.0, 0.36), cfg.pick(0.36, 0.42)), 0.03);
        f.add(
            limb(
                &[gg.p(v(s * 0.12, -1.3, 0.55)), gg.p(v(s * 0.55, -1.25, 0.88)), gg.p(v(s * 1.1, -0.75, 1.0))],
                &[0.24, 0.28, 0.22],
                4,
            ),
            0.08,
        );
        // horns
        f.add(
            limb(
                &[gg.p(v(s * 0.7, -0.3, 1.1)), gg.p(v(s * 1.15, -0.2, 1.9)), gg.p(v(s * 1.1, 0.35, 2.7))],
                &[cfg.pick(0.46, 0.58), cfg.pick(0.38, 0.55), cfg.pick(0.25, 0.52)],
                5,
            ),
            0.1,
        );
        // ears
        f.add(
            limb(
                &[gg.p(v(s * 1.1, 0.1, 0.2)), gg.p(v(s * 1.9, 0.25, 0.55)), gg.p(v(s * 2.65, 0.5, 0.75))],
                &[cfg.pick(0.5, 0.6), cfg.pick(0.44, 0.58), cfg.pick(0.27, 0.54)],
                4,
            ),
            0.1,
        );
        if !cfg.fdm {
            f.add(gg.cone(v(s * 0.3, -1.3, -0.25), v(s * 0.3, -1.38, -0.62), 0.17, 0.12), 0.03);
        }
    }
    f.add(limb(&[gg.p(v(0.0, -1.15, 0.4)), gg.p(v(0.0, -1.75, 0.1)), gg.p(v(0.0, -1.75, -0.12))], &[0.24, 0.32, 0.26], 4), 0.08);
    // arms: one shoves at the coil, the other waves its loot
    lm(f, &[v(-1.2, 0.0, 2.3), v(-2.4, -0.2, 1.4), v(-1.75, -1.2, 0.75)], &[0.52, 0.42, 0.36], 6, 0.2);
    for i in 0..3 {
        lm(
            f,
            &[v(-1.75, -1.2, 0.75), v(-1.5 + 0.4 * i as f64, -1.65, 0.75), v(-1.3 + 0.45 * i as f64, -1.65, 0.25)],
            &[0.33, 0.3, 0.27],
            4,
            0.05,
        );
    }
    lm(f, &[v(1.2, 0.0, 2.3), v(2.1, -0.2, 3.0), v(2.0, -1.0, 4.4)], &[0.52, 0.42, 0.36], 6, 0.2);
    let h = v(2.0, -1.05, 4.6);
    for i in 0..3 {
        lm(
            f,
            &[h, h + v(-0.35 + 0.35 * i as f64, -0.45, 0.35), h + v(-0.4 + 0.42 * i as f64, -0.2, 0.95)],
            &[0.36, 0.31, 0.28],
            4,
            0.05,
        );
    }
    // the shell
    f.add(
        inside(
            dd.ell(h + v(0.0, 0.15, 0.75), v(0.95, cfg.pick(0.5, 0.62), 0.95), M3::ID),
            |p: V3| {
                let q = IMP_D.inv(p);
                q[2] - 6.0 + 0.4 * (modulo(q[0] * 1.6, 2.0) - 1.0).abs()
            },
            0.05,
        ),
        0.04,
    );
    // legs kicking
    for (s, kn, an, toe) in [
        (-1.0, v(-1.5, -1.5, -2.6), v(-1.5, -0.6, -4.3), v(-0.2, -0.9, -0.5)),
        (1.0, v(1.2, -1.2, -3.0), v(0.9, 0.5, -4.4), v(0.3, -0.5, -0.8)),
    ] {
        let (kn, an, t) = (kn, an, toe.unit());
        lm(f, &[v(s * 0.65, -0.1, -1.7), kn], &[0.72, 0.5], 4, 0.25);
        lm(f, &[kn, kn * 0.6 + an * 0.4 + v(0.0, 0.15, 0.0), an], &[0.48, 0.46, 0.34], 4, 0.1);
        lm(f, &[an, an + t * 1.1], &[0.4, 0.42], 3, 0.15);
        for x in [-0.4, 0.0, 0.4] {
            lm(f, &[an + t * 0.9 + v(x * 0.7, 0.0, 0.0), an + t * 1.75 + v(x * 1.3, 0.0, 0.0)], &[0.32, 0.24], 3, 0.05);
        }
    }
    // crumpled bat wings, pinned by the coil
    for s in [-1.0, 1.0] {
        let (a, b) = (v(s * 0.7, 0.7, 2.2), v(s * 1.7, 1.7, 4.3));
        let tips = [v(s * 2.7, 1.9, 3.1), v(s * 2.5, 1.9, 1.7), v(s * 1.5, 1.6, 0.7)];
        lm(f, &[a, (a + b) / 2.0 + v(0.0, 0.2, 0.0), b], &[0.42, 0.36, 0.34], 4, 0.08);
        for t in tips.iter().copied() {
            lm(f, &[b, (b + t) / 2.0 + v(s * 0.15, 0.1, 0.1), t], &[0.33, 0.31, 0.3], 4, 0.05);
        }
        for (p, q) in tips.into_iter().zip([tips[1], tips[2], a]) {
            f.add(Slab([dd.p(b), dd.p(p), dd.p(q)], cfg.pick(0.62, 1.04)), 0.06);
        }
    }
}

/// Fan of plumes at the end of the tail.
fn tail(cfg: &Cfg, f: &mut Field, ff: &Line) {
    let tip = ff.p[ff.p.len() - 1];
    let out = v(tip[0], tip[1], 0.0).unit();
    let ax = v(0.05, 0.25, 1.0).unit();
    let side = ax.cross(out).unit();
    for i in 0..cfg.choose(7, 5) {
        let x = (i as f64 / (cfg.pick(7.0, 5.0) - 1.0) - 0.5) * 2.0;
        let dd = (ax + side * x * 0.95).unit();
        let mut ll = 4.0 - 1.0 * x.abs();
        while {
            let q = tip + dd * ll;
            q[0].hypot(q[1])
        } > 11.8
            && ll > 1.5
        {
            ll -= 0.1;
        }
        f.add(Plume::new(cfg, tip - dd * 0.4, dd, ll, cfg.pick(0.8, 0.95), out + side * 0.15).bend(-out * 0.08).cup(0.08), 0.08);
    }
}

fn pyramid(cfg: &Cfg, f: &mut Field, seed: u64) {
    let cfg = *cfg;
    let pp = Local { c: PC, r: M3::ID, s: 1.0 };
    let n1 = Noise3::new(1.3, seed + 3);
    let tiers = move |p: V3| {
        let V3([x, y, z]) = pp.inv(p);
        let mut d = f64::MAX;
        let m = x.abs().max(y.abs());
        let lat = if x.abs() > y.abs() { y } else { x };
        for V3([hw, z0, z1]) in TIERS.iter().copied() {
            let h = (z - z0) / (z1 - z0);
            // talud: a sloping foot; tablero: a framed, recessed panel; a cornice
            let w = hw - 0.05 - cfg.pick(0.25, 0.2) * h.clamp(0.0, 0.35) / 0.35;
            let pan = (h - 0.52).abs() < 0.17 && lat.abs() < hw - 0.95;
            let w = w - (if pan { cfg.pick(0.2, 0.0) } else { 0.0 });
            let mut w = if z > z1 - cfg.pick(0.72, 1.1) { hw } else { w };
            if !cfg.fdm {
                // step frets in the panels
                let c = lat / 0.8;
                let k = (c - c.round_ties_even()).abs();
                w = w
                    + (if (pan && k < 0.3) && (h - 0.52).abs() < 0.11 - (if k > 0.15 { 0.2 } else { 0.0 }) { 0.2 } else { 0.0 });
                let j = (lat + if z0 > 2.0 { 0.7 } else { 0.0 }) / 2.1;
                if !pan && (j - j.round_ties_even()).abs() * 2.1 < 0.09 {
                    w -= 0.09;
                }
            }
            let q = (m - w).max((z0 - 0.6 - z).max(z - z1));
            d = d.min(q);
        }
        (d + 0.07 * n1.at(p)) * 0.8
    };
    let e = TIERS[0][0] * 1.45;
    f.add(Func(tiers, v(PC[0] - e, PC[1] - e, -0.6), v(PC[0] + e, PC[1] + e, 7.6)), 0.12);
    // broken corners
    for (c, r) in [(v(-6.1, -5.2, 3.3), 1.9), (v(-5.0, 5.7, 5.6), 1.4), (v(3.6, 3.5, 7.6), 0.9), (v(-3.6, -3.6, 7.5), 0.9)] {
        let g = Noise3::new(0.9, seed + (r * 10.0) as u64);
        let c = pp.p(c);
        f.sub(
            Func(
                move |p: V3| {
                    let q = p - c;
                    (q[0].abs() + q[1].abs() + q[2].abs()) * 0.62 - r + 0.3 * g.at(p)
                },
                c - V3::splat(r * 1.7),
                c + V3::splat(r * 1.7),
            ),
            0.05,
        );
    }
    // stairway up the front, with balustrades
    let (y0, y1, n) = (-8.6, -3.3, 9);
    for i in 0..n {
        let (ya, zt) = (y0 + (y1 - y0) * i as f64 / n as f64, 7.4 * (i as f64 + 1.0) / n as f64);
        f.add(
            pp.cuboid(
                v(0.0, (ya + y1 + 1.0) / 2.0, zt / 2.0 - 0.3),
                v(1.55, (y1 + 1.0 - ya) / 2.0, zt / 2.0 + 0.3),
                0.06,
                M3::ID,
            ),
            0.03,
        );
    }
    for s in [-1.0, 1.0] {
        for i in 0..24 {
            let t = i as f64 / 23.0;
            let (y, z) = (y0 + 0.2 + (y1 - y0) * t, 7.4 * t + 0.5);
            f.add(pp.cuboid(v(s * 1.9, y + 0.2, z / 2.0 - 0.2), v(0.42, 0.22, z / 2.0 + 0.35), 0.05, M3::ID), 0.0);
        }
    }
}

/// The egg in a nest of plumes; the hatchling looks out.
fn egg(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let ee = Local { c: EGG, r: rot(-8.0, 10.0, 0.0), s: 1.0 };
    let n = cfg.choose(10, 8);
    for i in 0..n {
        let a = 2.0 * PI * (i as f64 + rng.uniform(-0.2, 0.2)) / n as f64;
        let (o, q) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        f.add(
            Plume::new(
                cfg,
                v(EGG[0], EGG[1], 7.45) + o * 0.6,
                o + q * 0.35 + v(0.0, 0.0, 0.12 + 0.2 * (i % 2) as f64),
                rng.uniform(2.2, 2.7),
                cfg.pick(0.62, 0.8),
                v(0.0, 0.0, 1.0) - o * 0.2 + q * 0.25,
            )
            .bend(q * 0.12 + v(0.0, 0.0, 0.1))
            .cup(-0.08),
            0.05,
        );
    }
    let shell = move |p: V3| {
        let V3([x, y, z]) = ee.inv(p);
        let a = y.atan2(x);
        let r = ((x / 1.4).powi(2) + (y / 1.4).powi(2) + (z / 1.85).powi(2)).sqrt();
        let d = (r - 1.0) * 1.4;
        let rim = 0.55 + 0.28 * (modulo(a * 7.0 / (2.0 * PI), 1.0) * 2.0 - 1.0).abs() * 2.0;
        d.max((z - rim) * 0.8)
    };
    f.add(Func(shell, EGG - V3::splat(2.1), EGG + V3::splat(2.1)), 0.06);
    f.sub(ee.ell(v(0.0, 0.0, 1.2), cfg.choose(v(0.9, 0.9, 0.65), v(0.6, 0.6, 0.4)), M3::ID), 0.05);
    // hatchling
    let b = vec![ee.p(v(0.1, 0.2, 0.2)), ee.p(v(0.1, 0.35, 1.5)), ee.p(v(0.05, -0.05, 2.45))];
    f.add(limb(&b, &[0.72, 0.6, 0.55], 5), 0.1);
    let hh = Local { c: b[b.len() - 1], r: rot(4.0, 0.0, -8.0), s: 1.0 };
    f.add(hh.ell(v(0.0, -0.25, 0.15), v(0.95, 1.05, 0.75), M3::ID), 0.12);
    f.add(hh.ell(v(0.0, -1.0, 0.0), v(0.55, 0.75, 0.42), M3::ID), 0.2);
    for s in [-1.0, 1.0] {
        f.add(hh.sphere(v(s * 0.62, -0.72, 0.38), cfg.pick(0.36, 0.42)), 0.04);
        for (x, z, ln) in [(0.55, 1.0, 1.35), (1.0, 0.25, 1.2)] {
            f.add(
                Plume::new(
                    cfg,
                    hh.p(v(s * 0.35, 0.35, 0.25)),
                    hh.r * v(s * x, 0.35, z),
                    ln + 0.3,
                    cfg.pick(0.55, 0.62),
                    hh.r * v(0.0, -1.0, 0.35),
                )
                .root(0.8)
                .plain(),
                0.06,
            );
        }
    }
    f.add(
        Plume::new(cfg, hh.p(v(0.0, 0.3, 0.4)), hh.r * v(0.0, 0.35, 1.0), 1.75, cfg.pick(0.55, 0.62), hh.r * v(0.0, -1.0, 0.4))
            .plain(),
        0.06,
    );
    if !cfg.fdm {
        f.sub(
            limb(&[hh.p(v(-0.62, -0.7, -0.08)), hh.p(v(0.0, -1.85, -0.05)), hh.p(v(0.62, -0.7, -0.08))], &[0.09, 0.09], 5),
            0.04,
        );
    }
}

fn litter(cfg: &Cfg, f: &mut Field) {
    // the imp's trident across the paving at the foot of the stair
    let (a, b) = (lay(f, 9.6, -5.0, 0.0, 9.0) + v(0.0, 0.0, 0.45), lay(f, 3.2, -10.2, 0.0, 9.0) + v(0.0, 0.0, 0.45));
    let d = (b - a).unit();
    let sd = d.cross(v(0.0, 0.0, 1.0)).unit();
    f.add(yokai::rod(cfg, &[a, (a + b) / 2.0, b], &[0.42, 0.42], 3), 0.12);
    f.add(yokai::rod(cfg, &[b - sd * 1.05, b, b + sd * 1.05], &[0.42, 0.42], 3), 0.08);
    for x in [-1.0, 0.0, 1.0] {
        f.add(
            yokai::rod(
                cfg,
                &[b + sd * x, b + sd * x * 1.1 + d * (1.7 + (if x == 0.0 { 0.5 } else { 0.0 }))],
                &[0.42, cfg.pick(0.32, 0.5)],
                3,
            ),
            0.06,
        );
    }
    // marigolds
    for (x, y, r) in
        [(-4.0, -10.0, 1.05), (-6.2, -8.9, 0.85), (-10.6, 1.4, 0.8), (9.9, 5.2, 0.8), (-7.6, 8.2, 0.95), (-1.2, -10.9, 0.75)]
    {
        let g = lay(f, x, y, 0.0, 9.0) + v(0.0, 0.0, 0.2);
        f.add(Ellipsoid(g, v(r * 0.8, r * 0.8, 0.45), M3::ID), 0.08);
        for (m, rr, z, tilt) in [(9, 0.72, 0.1, 15.0), (6, 0.42, 0.36, 40.0)] {
            for i in 0..m {
                let t = 360.0 * (i as f64 + (if m == 6 { 0.5 } else { 0.0 })) / m as f64;
                let mm = rot(0.0, 0.0, t) * rot(0.0, -tilt, 0.0);
                f.add(
                    Ellipsoid(g + mm * v(r * rr, 0.0, 0.0) + v(0.0, 0.0, z), v(0.42 * r, 0.34 * r, cfg.pick(0.31, 0.42)), mm),
                    cfg.pick(0.04, 0.1),
                );
            }
        }
        f.add(Sphere(g + v(0.0, 0.0, 0.55), 0.3 * r), 0.05);
    }
    // blocks fallen from the pyramid
    for (x, y, z, e) in [(-7.8, -7.6, 20.0, 0.8), (7.9, -8.2, 50.0, 0.6), (-10.2, -3.6, 35.0, 0.6)] {
        let g = lay(f, x, y, 0.0, 9.0);
        f.add(Cuboid(g + v(0.0, 0.0, e * 0.5), v(e, e * 0.75, e * 0.7), 0.12, rot(12.0, 8.0, z)), 0.05);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 9797;
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, 25.0, 42.0, 0.1);
    let rr = base_dims(25.0).2;
    let ff = frames(1400);
    body(&mut f, &ff);
    scales(cfg, &mut f, &ff);
    for s in [-1.0, 1.0] {
        let t = if s > 0.0 { 0.6 } else { 0.0 };
        wing(
            cfg,
            &mut f,
            s,
            [
                v(-0.5 + s * 1.1, 2.9, 18.6),
                v(-0.3 + s * 3.7, 4.9, 19.6 - t),
                v(-0.2 + s * 4.6, 4.2, 26.4 - t),
                v(-0.2 + s * 5.2, 3.9, 29.4 - t),
            ],
            if s > 0.0 { 0.38 } else { -0.06 },
            if s > 0.0 { 9.0 } else { 0.0 },
        );
    }
    mane(cfg, &mut f, &ff);
    ruff(cfg, &mut f);
    head(cfg, &mut f);
    let p = f.surface_point(UP.p(v(0.0, -0.8, 0.8)), v(0.0, 0.0, 1.0), 3.0);
    let head_top = p.map_or(25.0, |p| p[2]);
    f.add(yokai::ground(rr, Style::Flagstone, seed, 0.1, 1.0), 0.1);
    pyramid(cfg, &mut f, seed);
    egg(cfg, &mut f, &mut rng);
    litter(cfg, &mut f);
    imp(cfg, &mut f);
    tail(cfg, &mut f, &ff);
    let whole = yokai::finish(cfg, &mut f, 25.0, cfg.pick(0.009, 0.01))?;
    // simplifying can part a sliver
    figure(largest(whole), &[("head_top", head_top)])
}
