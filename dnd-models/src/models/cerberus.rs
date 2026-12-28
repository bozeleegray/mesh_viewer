//! Cerberus, Large, 50 mm base: the three-headed hound of Hades, planted on the threshold of the underworld in front
//! of its broken gate. Its serpent tail rears over its back and snakes stand up out of its mane.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, basis, interp, linspace, modulo, rot, v};
use crate::kits::fur::{FurRegion, LockFur, fur_pass};
use crate::kits::limbs::limb;
use crate::kits::monster::num::{Cells, arclen, gradient};
use crate::kits::monster::{canine, dire_wolf, wolf};
use crate::kits::undead::spline;
use crate::kits::{biped, fur, monster};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, add, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const SH: f64 = 1.6;
const STEP: f64 = 1.9; // height of the threshold

/// Weathering of the marble.
type Crust = Arc<dyn Fn(V3) -> f64 + Send + Sync>;

/// Scaled snake body through `pts` with radii `rs` (interpolated along its length). The scales are laid out on the
/// unrolled skin (length along the spine by angle round it), in a frame carried along the spine without twist, so the
/// rows follow every bend. n: scales round the body; amp: relief (mm).
struct Snake {
    q: Vec<V3>,
    s: Vec<f64>,
    rs: Vec<f64>,
    /// Belly-up and sideways direction at each sample.
    u: Vec<V3>,
    v: Vec<V3>,
    near: Cells,
    n: f64,
    amp: f64,
    pitch: f64,
}

impl Snake {
    fn new(pts: &[V3], rs: &[f64], n: usize, amp: f64, up: V3, n_per: usize) -> Snake {
        let q = spline(pts, n_per);
        let s = arclen(&q);
        let at = linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>();
        let rs = s.iter().map(|&x| interp(x / s[s.len() - 1], &at, rs)).collect::<Vec<_>>();
        let t = gradient(&q).into_iter().map(V3::unit).collect::<Vec<_>>();
        let mut last = up;
        let u = t.iter().map(|&t| {
            last = (last - t * last.dot(t)).unit();
            last
        });
        let u = u.collect::<Vec<_>>();
        let v = t.iter().zip(&u).map(|(t, &u)| t.cross(u)).collect();
        let pitch = 2.0 * PI * rs.iter().copied().fold(0.0, f64::max) / n as f64;
        Snake { near: Cells::new(&q, 1.0), q, s, rs, u, v, n: n as f64, amp, pitch }
    }
}

impl Prim for Snake {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.rs.iter().copied().fold(0.0, f64::max) + self.amp);
        let (lo, hi) = self.q.iter().fold((self.q[0], self.q[0]), |(a, b), &p| (a.min(p), b.max(p)));
        (lo - r, hi + r)
    }
    fn at(&self, p: V3) -> f64 {
        let [(i, _)] = self.near.nearest::<1>(p);
        // the two segments that meet at the nearest sample
        let [a, b] = [i.saturating_sub(1), i.min(self.q.len() - 2)].map(|j| {
            let (a, ab) = (self.q[j], self.q[j + 1] - self.q[j]);
            let t = ((p - a).dot(ab) / ab.dot(ab)).clamp(0.0, 1.0);
            let w = p - a - ab * t;
            (w.len() - (self.rs[j] * (1.0 - t) + self.rs[j + 1] * t), j, t, w)
        });
        let (mut d, j, t, w) = if b.0 < a.0 { b } else { a };
        if self.amp > 0.0 && d.abs() < 0.6 {
            let (u, v) = (self.u[j] * (1.0 - t) + self.u[j + 1] * t, self.v[j] * (1.0 - t) + self.v[j + 1] * t);
            let a = (self.s[j] * (1.0 - t) + self.s[j + 1] * t) / (self.pitch * 1.5);
            let th = w.dot(v).atan2(w.dot(u));
            let b = self.n * th / (2.0 * PI);
            let (fu, fv) = (modulo(a + b, 1.0), modulo(a - b, 1.0));
            let e = fu.min(1.0 - fu).min(fv.min(1.0 - fv));
            let scales = (e / 0.22).clamp(0.0, 1.0) - 0.3 * (fu + fv) / 2.0;
            let fb = modulo(a * 1.6, 1.0);
            let belly = (fb.min(1.0 - fb) / 0.2).clamp(0.0, 1.0) - 0.3 * fb;
            let k = ((th.abs() - 2.25) / 0.2).clamp(0.0, 1.0);
            d -= self.amp * ((1.0 - k) * scales + k * belly);
        }
        d * 0.9
    }
}

/// A viper's head at p looking along d: wide jaws, brow ridges, eyes, open mouth, tongue. s: half length (mm).
fn snake_head(cfg: &Cfg, f: &mut Field, p: V3, d: V3, up: V3, s: f64, gape: f64, fangs: bool) {
    let d = d.unit();
    let mm = basis(d, up); // columns: across, up, forward
    let pp = |x: f64, y: f64, z: f64| p + mm * v(x, y, z) * s;
    let lo = mm * rot(gape, 0.0, 0.0);
    f.add(Ellipsoid(pp(0.0, 0.05, 0.0), v(0.82, 0.55, 0.8) * s, mm), 0.35 * s);
    f.add(Ellipsoid(pp(0.0, 0.12, 0.75), v(0.6, 0.36, 0.85) * s, mm), 0.25 * s);
    f.add(Ellipsoid(pp(0.0, -0.12, 0.1) + lo * v(0.0, -0.12, 0.65) * s, v(0.5, 0.25, 0.8) * s, lo), 0.12 * s);
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(pp(sx * 0.52, -0.02, -0.1), v(0.42, 0.36, 0.55) * s, mm), 0.2 * s); // venom glands
        f.add(Ellipsoid(pp(sx * 0.4, 0.42, 0.55), v(0.2, 0.15, 0.42) * s, mm), 0.1 * s); // brow ridge
        f.add(Sphere(pp(sx * 0.5, 0.26, 0.62), 0.19 * s), 0.03 * s); // eye
        if fangs {
            f.add(
                Cone(
                    pp(sx * 0.3, -0.05, 1.22),
                    pp(sx * 0.28, -0.62, 1.12),
                    cfg.r_feature(0.26),
                    cfg.choose(0.12, cfg.r_feature(0.12)),
                ),
                0.06,
            );
            f.sub(Sphere(pp(sx * 0.2, 0.3, 1.52), 0.1 * s), 0.05); // nostril
        }
    }
    if fangs {
        let (a, m) = (pp(0.0, -0.3, 0.6), pp(0.0, -0.45, 1.9));
        f.add(limb(&[a, (a + m) / 2.0 + mm.0[1] * 0.1 * s, m], &vec![cfg.r_feature(0.3); 3], 3), 0.05);
        for sx in [-1.0, 1.0] {
            f.add(limb(&[m, m + mm * v(sx * 0.22, 0.05, 0.42) * s], &[cfg.r_feature(0.3), cfg.r_feature(0.26)], 2), 0.05);
        }
    }
}

/// Fluted Doric shaft standing at c; top_n tilts the broken top.
fn column(cfg: &Cfg, c: V3, height: f64, r: f64, top_n: V3, capital: bool, crust: Option<Crust>) -> impl Prim + 'static {
    let cfg = *cfg;
    let (c, tn) = (c, top_n.unit());
    let fn_ = move |p: V3| {
        let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let rr = (x * x + y * y).sqrt();
        let a = y.atan2(x) * 12.0 / (2.0 * PI);
        let rad = r * (1.0 - 0.012 * z);
        let fl = cfg.pick(0.26, 0.22) * (1.0 - (modulo(a, 1.0) * 2.0 - 1.0).abs().powf(2.2)); // flutes with sharp arrises
        let mut d = rr - (rad - fl);
        let mut cut = tn[0] * x + tn[1] * y + tn[2] * (z - height);
        if let Some(crust) = &crust {
            let chips = crust(p);
            d = d + 0.3 * (chips - 0.35).clamp(0.0, 1.0);
            cut = cut + (if capital { 0.0 } else { 0.55 * chips });
        }
        d.max(cut) * 0.85
    };
    let e = v(r + 0.3, r + 0.3, 0.0);
    Func(fn_, c - e - v(0.0, 0.0, 1.0), c + e + v(0.0, 0.0, height + 2.0))
}

/// Barred gate leaf: frame, bars with spear points, a riveted cross rail and a ring. o: lower hinge corner.
fn gate_leaf(cfg: &Cfg, f: &mut Field, o: V3, across: V3, up: V3, w: f64, hgt: f64, r: f64, broken: &[usize]) {
    let (across, up) = (across.unit(), up.unit());
    let n = across.cross(up);
    let mm = M3([across, up, n]);
    let pp = |x: f64, y: f64| o + across * x + up * y;
    let t = cfg.pick(0.5, 0.62);
    for y in [0.7, hgt * 0.52, hgt * 0.86] {
        f.add(Cuboid(pp(w / 2.0, y), v(w / 2.0, 0.62, t), 0.12, mm), 0.05);
    }
    let nb = 5;
    for j in 0..nb {
        let x = 0.55 + (w - 1.1) * j as f64 / (nb as f64 - 1.0);
        let top = if broken.contains(&j) { hgt * 0.52 } else { hgt };
        f.add(limb(&[pp(x, 0.2), pp(x, top)], &[r, r], 2), 0.06);
        if !broken.contains(&j) {
            // leaf-shaped spear point
            f.add(Ellipsoid(pp(x, top) + up * 0.7, v(0.72, 1.35, r.max(0.42)), mm), 0.08);
        }
        for y in [0.7, hgt * 0.52, hgt * 0.86] {
            if y < top {
                for sg in [-1.0, 1.0] {
                    f.add(Sphere(pp(x, y) + n * sg * t, cfg.r_feature(0.33)), 0.04); // rivets
                }
            }
        }
    }
    f.add(Ring(pp(w * 0.62, hgt * 0.52 - 1.5) + n * 0.35, n.unit(), 1.05, cfg.r_feature(0.33)), 0.05);
}

/// Threshold, gate, dead man, cake, coins.
fn ground(cfg: &Cfg, hh: f64, r_top: f64, seed: u64) -> Field {
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let [n1, n2] = [(2.2, seed), (0.8, seed + 1)].map(|(cell, seed)| Arc::new(Noise3::new(cell, seed)));
    let crust: Crust = {
        let (n1, n2) = (n1.clone(), n2.clone());
        Arc::new(move |p| n1.at(p) + 0.35 * n2.at(p))
    };
    let [c1, c2, c3] = [(); 3].map(|()| crust.clone());
    let (n3, knobs) = (n1.clone(), *cfg);
    let mut g = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 27.5), cfg.vox(0.158));
    let slab = move |p: V3| {
        let c = c1(p);
        let edge = 5.4 + 0.5 * (p[0] * 0.35 + 1.0).sin() + 0.5 * n3.at(p); // worn front edge
        let d = (p[2] - (hh + STEP) + 0.1 * c.clamp(0.0, 1.0)).max(edge - p[1]);
        let mut d = d.max((p[2] - (hh + STEP) + edge - p[1] + 0.45) * 0.707); // nosing worn round
        for [x0, sl] in [[-6.6, 0.03], [0.4, -0.05], [7.4, 0.02]] {
            // paving joints
            d = d.max(0.22 - (p[0] - x0 - sl * (p[1] - 12.0)).hypot(p[2] - (hh + STEP + 0.02)));
        }
        // a crack across the stones
        let ck = (p[0] - 3.2 + 0.55 * (p[1] - 12.0) + 1.1 * n3.at(v(p[0], p[1], 0.0))).abs();
        d.max(0.2 - ck.hypot(p[2] - (hh + STEP + 0.02))) * 0.8
    };
    g.add(Func(slab, pp(-r_top, 3.6, -0.7), pp(r_top, r_top, STEP + 0.4)), 0.0);
    // gate frame
    let (cl, cr) = (pp(10.6, 16.9, STEP - 0.3), pp(-10.6, 16.9, STEP - 0.3));
    for c in [cl, cr] {
        g.add(Cuboid(c + v(0.0, 0.0, 0.5), v(2.9, 2.9, 0.75), 0.15, M3::ID), 0.05); // plinth
        g.add(Ring(c + v(0.0, 0.0, 1.6), UP, 1.95, 0.6), 0.1);
    }
    g.add(column(cfg, cl, 20.4, 2.15, v(0.0, 0.0, 1.0), true, Some(crust.clone())), 0.08);
    g.add(column(cfg, cr, 9.6, 2.15, v(0.55, -0.3, 1.0), false, Some(crust.clone())), 0.08);
    g.add(Cone(cl + v(0.0, 0.0, 19.0), cl + v(0.0, 0.0, 20.4), 1.5, 2.55), 0.15); // echinus
    g.add(Cuboid(cl + v(0.0, 0.0, 21.3), v(2.9, 2.9, 0.6), 0.12, M3::ID), 0.04); // abacus
    let lx = cl + v(-1.7, 0.0, 23.3);
    let lintel = move |p: V3| {
        // stump of the lintel, broken off toward the middle, a taenia along the top
        let (x, y, z) = (p[0] - lx[0], p[1] - lx[1], p[2] - lx[2]);
        let band = if (z - 1.05).abs() < knobs.pick(0.3, 0.5) { knobs.pick(0.3, 0.2) } else { 0.0 };
        let d = (y.abs() - 2.1 - band).max(z.abs() - 1.55).max(x - 4.3);
        let d = smax(d, (-x - 3.4 - knobs.pick(0.8, 0.25) * z + knobs.pick(0.9, 0.45) * c2(p)) * 0.7, knobs.pick(0.0, 0.8));
        d * 0.8
    };
    g.add(Func(lintel, lx - v(6.2, 2.6, 1.8), lx + v(4.6, 2.6, 1.8)), 0.03);
    // leaf still hanging on the left column; the other torn down, lying across the step on the left
    let r = cfg.pick(0.46, 0.6);
    let g_l = pp(8.9, 16.9, STEP - 0.1);
    gate_leaf(cfg, &mut g, g_l, v(-1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), 7.6, 14.6, r, &[3]);
    for z in [3.2, 12.4] {
        // hinges
        g.add(limb(&[pp(8.4, 16.9, STEP + z), pp(9.4, 16.9, STEP + z)], &[0.85, 0.85], 2), 0.08);
    }
    let up = v(0.12, -1.0, -0.1).unit();
    gate_leaf(cfg, &mut g, pp(18.6, 7.6, STEP + 0.05), v(-0.99, -0.12, 0.0), up, 6.6, 13.0, r, &[1]);
    // the drum of the broken column
    let (dc, dax) = (pp(-15.6, 1.4, 1.65), v(0.35, 1.0, 0.0).unit());
    let md = basis(dax, v(0.0, 0.0, 1.0));
    let col = column(cfg, v(0.0, 0.0, 0.0), 5.4, 2.1, v(0.25, 0.2, 1.0), false, None);
    let drum = move |p: V3| {
        let q = md.inv(p - dc) + v(0.0, 0.0, 2.7);
        col.at(q).max(-q[2]) + 0.12 * c3(p).clamp(0.0, 1.0)
    };
    g.add(Func(drum, dc - V3::splat(4.6), dc + V3::splat(4.6)), 0.08);
    // rubble
    let mut rng = Rng::new(seed);
    for (x, y, s) in [
        (-9.6, 3.4, 1.1),
        (-19.0, 7.4, 1.3),
        (-12.0, 7.6, 1.0),
        (-19.5, -5.6, 0.9),
        (18.6, -8.6, 1.0),
        (4.4, 3.6, 0.8),
        (-4.0, 18.6, 1.3),
        (20.4, -4.6, 0.7),
        (-15.6, -8.6, 0.8),
        (-7.0, 21.0, 1.0),
    ] {
        let zz = if y > 6.5 { STEP } else { 0.0 };
        g.add(
            Cuboid(pp(x, y, zz + s * 0.35), v(s, s * 0.8, s * 0.7), 0.12, {
                let r = rng.uniforms(-25.0, 25.0, 2);
                rot(r[0], r[1], rng.uniform(0.0, 180.0))
            }),
            0.08,
        );
    }
    // the dead man: head and arms out of a broken hole in the ground, under the low head
    let hc = pp(-9.4, -15.6, 0.2);
    for j in 0..9 {
        // slabs heaved up round the hole
        let a = 2.0 * PI * j as f64 / 9.0 + 0.3;
        let q = hc + v(4.0 * a.cos(), 3.6 * a.sin(), 0.15);
        if q[0].hypot(q[1]) < r_top - 1.2 {
            g.add(Cuboid(q, v(1.2, 0.95, 0.42), 0.12, rot(0.0, 0.0, a.to_degrees()) * rot(0.0, -24.0, 0.0)), 0.06);
        }
    }
    g.add(limb(&[hc + v(0.2, 1.4, -0.3), hc + v(0.0, 0.2, 0.9)], &[1.1, 0.8], 2), 0.2);
    g.apply_ops(&monster::undead::skull_ops(cfg, hc + v(0.0, -0.3, 2.5), rot(-24.0, 0.0, -10.0), 0.88, 24.0, !cfg.fdm).0);
    for (wr, el, fan) in
        [(pp(-5.4, -19.4, 0.85), pp(-6.2, -15.8, 2.7), -0.15), (pp(-13.4, -17.4, 0.85), pp(-12.4, -14.2, 2.8), 0.2)]
    {
        let sh = hc + v(if wr[0] > hc[0] { 0.9 } else { -0.9 }, 1.0, 0.1);
        g.add(limb(&[sh, el], &[0.55, 0.5], 2), 0.12);
        g.add(Sphere(el, 0.66), 0.12);
        g.add(limb(&[el, wr], &[0.52, 0.42], 2), 0.12);
        let d = (wr - el).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
        let sd = d.cross(v(0.0, 0.0, 1.0));
        g.add(Ellipsoid(wr + d * 0.7, v(0.85, 0.85, 0.45), M3::ID), 0.15);
        for i in 0..4 {
            // clawing fingers
            let u = (d + sd * (fan + 0.32 * (i as f64 - 1.5))).unit();
            let b = wr + d * 0.8 + sd * 0.42 * (i as f64 - 1.5);
            g.add(
                limb(
                    &[b, b + u * 0.95 + v(0.0, 0.0, 0.35), b + u * 1.8 + v(0.0, 0.0, -0.55)],
                    &[cfg.r_feature(0.3), cfg.r_feature(0.3), cfg.r_feature(0.24)],
                    3,
                ),
                0.05,
            );
        }
    }
    // honey-cake with a bite out of it, obols
    let ck = pp(5.6, -19.2, 0.5);
    let cake = move |p: V3| {
        let (a, b) = ((p[0] - ck[0]).hypot(p[1] - ck[1]) - 2.0, (p[2] - ck[2]).abs() - 0.95);
        smax(a, b, 0.5)
    };
    g.add(Func(cake, ck - V3::splat(2.1), ck + V3::splat(2.1)), 0.0);
    for j in 0..8 {
        let a = 2.0 * PI * j as f64 / 8.0;
        g.sub(Cone(ck + v(0.55 * a.cos(), 0.55 * a.sin(), 1.05), ck + v(2.2 * a.cos(), 2.2 * a.sin(), 1.0), 0.22, 0.22), 0.1);
    }
    for a in [-0.5_f64, 0.1, 0.7] {
        g.sub(Sphere(ck + v(2.05 * a.cos(), 2.05 * a.sin(), 0.5), 0.78), 0.05);
    }
    for (x, y, tl) in [(0.6, -20.6, 0.0), (-0.9, -19.4, 12.0), (1.6, -18.6, -10.0), (14.4, -14.4, 6.0)] {
        let mm = rot(tl, tl * 0.6, 0.0);
        let c = pp(x, y, 0.38);
        g.add(Func(move |p| coin(p, c, mm), c - V3::splat(1.3), c + V3::splat(1.3)), 0.03);
    }
    if cfg.fdm {
        g.map(|_, d| d - 0.05);
    }
    g.map(|p, d| {
        let mut rim = p[0].hypot(p[1]) - (r_top - 0.45);
        if rim.abs() < 1.0 && d < 1.0 {
            rim += 0.22 * n1.at(p) + 0.12 * n2.at(p); // broken stone, not a sawn edge
        }
        smax(d, rim, 0.45).max(hh - 0.6 - p[2])
    });
    g
}

/// An obol lying at c.
fn coin(p: V3, c: V3, mm: M3) -> f64 {
    let V3([u, vv, w]) = mm.inv(p - c);
    let r = (u * u + vv * vv).sqrt();
    (r - 0.95).max(w.abs() - 0.33 - (if (r - 0.78).abs() < 0.14 { 0.1 } else { 0.0 }) - (if r < 0.38 { 0.12 } else { 0.0 }))
}

/// FDM: at the 1 mm minimum the small teeth merge into a clot, so only the fangs and every other cheek tooth stay.
/// The teeth of `dire_wolf::head_ops` are the parts joined with k = 0.04: twelve cheek teeth, then the incisors.
fn fewer_teeth(ops: &mut Vec<Op>) {
    let mut n = 0;
    ops.retain(|o| {
        if o.cut || o.k != 0.04 * SH {
            return true;
        }
        n += 1;
        n <= 12 && n % 6 < 2 // upper and lower of each side alternate; keep the rearmost and foremost
    });
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1773;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-17.5, -23.5, hh - 0.4), v(17.5, 17.5, hh + 38.0), cfg.vox(cfg.pick(0.145, 0.15)));
    // trunk
    // rib cage chest shoulder mass under the three necks croup
    let mut ops = vec![
        add(
            limb(&[pp(0.0, 10.6, 16.4), pp(0.0, 6.0, 16.6), pp(0.0, 1.0, 17.0), pp(0.0, -4.0, 18.4)], &[3.5, 3.2, 3.9, 4.6], 4),
            0.0,
        ),
        add(Ellipsoid(pp(0.0, -2.2, 16.4), v(4.5, 6.2, 5.3), rot(-10.0, 0.0, 0.0)), 1.6),
        add(Ellipsoid(pp(0.0, -6.6, 17.0), v(4.9, 3.2, 4.9), M3::ID), 1.5),
        add(Ellipsoid(pp(0.0, -5.0, 20.4), v(5.6, 3.6, 2.8), M3::ID), 1.5),
        add(Ellipsoid(pp(0.0, 10.0, 16.2), v(3.7, 3.6, 3.4), M3::ID), 1.4),
    ];
    let (mut det, mut paws, mut legs) = (Vec::new(), Vec::new(), Vec::new());
    for (sx, wx, wy) in [(-1.0, -5.4, -7.6), (1.0, 5.9, -11.2)] {
        let jt =
            [pp(sx * 4.4, -5.6, 17.6), pp(sx * 5.3, -4.2 + 0.3 * (wy + 7.6), 11.4), pp(wx, wy + 1.0, 4.3), pp(wx, wy + 0.2, 1.7)];
        ops.push(add(Ellipsoid(pp(sx * 4.2, -4.0, 18.6), v(1.7, 3.0, 4.4), rot(-20.0, sx * 8.0, 0.0)), 1.0));
        ops.extend(dire_wolf::foreleg_ops(cfg, &jt, 2.15));
        paws.push((pp(wx, wy - 0.5, 0.05), true, sx, 2.25));
        legs.push(jt);
    }
    for (sx, wx, wy) in [(-1.0, -4.9, 9.4), (1.0, 5.2, 12.6)] {
        let jt =
            [pp(sx * 3.0, 10.0, 15.8), pp(sx * 4.6, wy - 5.0, 10.6), pp(wx, wy + 2.3, STEP + 5.2), pp(wx, wy + 0.6, STEP + 1.6)];
        ops.extend(dire_wolf::hindleg_ops(cfg, &jt, 2.15));
        ops.push(add(Ellipsoid((jt[0] + jt[1]) / 2.0 + v(sx * 0.1, 0.5, 0.6), v(2.1, 3.5, 4.2), rot(32.0, 0.0, 0.0)), 1.0));
        paws.push((pp(wx, wy, STEP - 0.1), false, sx, 2.1));
        legs.push(jt);
    }
    // three necks and heads
    // head centre, rotation, jaw, neck points
    let heads = [
        (pp(0.0, -11.6, 28.0), rot(-4.0, 0.0, 0.0), 48.0, [pp(0.0, -3.6, 19.0), pp(0.0, -6.6, 23.8), pp(0.0, -10.2, 27.2)]),
        (pp(9.4, -9.6, 23.2), rot(-12.0, 0.0, 50.0), 40.0, [pp(2.6, -3.8, 18.8), pp(5.8, -5.8, 21.4), pp(8.4, -8.4, 22.6)]),
        (pp(-9.0, -11.2, 17.6), rot(14.0, 0.0, -30.0), 30.0, [pp(-2.6, -4.4, 18.6), pp(-6.0, -6.6, 19.6), pp(-8.3, -9.8, 18.0)]),
    ];
    let mut infos = Vec::new();
    let nk = heads.map(|(.., nn)| nn);
    for (i, &(hc, h_r, jaw, nn)) in heads.iter().enumerate() {
        ops.push(add(limb(&nn, &[4.0, 3.5, 3.0], 5), 0.9));
        let (hb, mut hd, mut info) = dire_wolf::head_ops(cfg, hc, h_r, SH, 1.08, 1.1, jaw);
        if i != 1 {
            info.scar = Vec::new();
        }
        ops.extend(hb);
        if cfg.fdm {
            // close the thin web of the palate at the back of the mouth
            ops.push(add(Ellipsoid(hc + h_r * v(0.0, -2.3, -1.05) * SH, v(0.65, 1.1, 0.5) * SH, h_r), 0.25 * SH));
        }
        if cfg.fdm {
            fewer_teeth(&mut hd);
        }
        det.extend(hd);
        infos.push(info);
    }
    for (c, front, sx, s) in paws.iter().copied() {
        let [b, d] = wolf::paw_ops(cfg, c, v(0.0, -1.0, 0.0), UP, s, front, sx, false);
        ops.extend(b);
        det.extend(d);
    }
    f.apply_ops(&ops);
    // coat
    let mut regs =
        vec![LockFur::new(cfg, vec![(pp(0.0, 9.0, 16.5), pp(0.0, -1.0, 17.0), 4.6)], v(0.0, 0.85, -0.52), 0.85, 2.2, 0.24, seed)];
    let mut quiet = Vec::new();
    for (i, (&(hc, h_r, _, nn), info)) in heads.iter().zip(&infos).enumerate() {
        let i = i as u64;
        regs.push(LockFur::new(
            cfg,
            vec![(info.muzzle0, info.muzzle1, 1.8)],
            h_r * v(0.0, 1.0, 0.3),
            0.34,
            0.6,
            0.04,
            seed + 10 * i + 1,
        ));
        regs.push(LockFur::new(cfg, vec![(hc, info.skull, 2.6)], h_r * v(0.0, 1.0, 0.1), 0.45, 1.0, 0.11, seed + 10 * i + 2));
        regs.push(LockFur::new(
            cfg,
            vec![(nn[0], nn[2], 4.2)],
            (nn[0] - nn[2]).unit() + v(0.0, 0.1, -0.35),
            0.85,
            2.5,
            0.34,
            seed + 10 * i + 3,
        ));
        quiet.push((info.muzzle1, info.nose, 1.3));
        quiet.push((info.jaw0, info.jaw1, 1.3));
        quiet.push((info.muzzle0, info.muzzle1, 0.8));
    }
    for (i, jt) in (0..).zip(&legs) {
        regs.push(LockFur::new(cfg, vec![(jt[0], jt[1], 2.6)], v(0.0, 0.35, -1.0), 0.75, 1.9, 0.2, seed + 50 + i));
        regs.push(LockFur::new(cfg, vec![(jt[1], jt[3], 1.6)], v(0.0, 0.1, -1.0), 0.42, 1.0, 0.07, seed + 60 + i));
    }
    fur_pass(&mut f, &regs, &LockFur::new(cfg, Vec::new(), v(0.0, 0.4, -0.9), 0.8, 2.0, 0.2, seed + 70), &quiet, 1.0);
    for sx in [-1.0, 1.0] {
        // ribs showing through
        for j in 0..5 {
            let pts = linspace(0.0, 1.0, 7)
                .map(|q| f.surface_point(pp(0.0, 3.4 - 1.7 * j as f64 - 1.5 * q, 18.6 - 4.2 * q), v(sx, 0.0, -0.3 * q), 7.0))
                .collect::<Vec<_>>();
            let pts = pts.iter().copied().flatten().map(|p| p + v(sx * 0.1, 0.0, 0.0)).collect::<Vec<_>>();
            if j < 4 && pts.len() > 3 {
                f.sub(limb(&pts, &[0.26, 0.34, 0.26], 2), 0.6);
            }
        }
    }
    // mane: locks round the neck roots, down the nape and the chest; roots are found on the bare mass first
    let mut locks = Vec::new();
    for nn in nk {
        let ax = (nn[0] - nn[2]).unit();
        let uu = v(0.0, 0.0, 1.0).cross(ax).unit();
        let vv = ax.cross(uu);
        for q in [0.95, 0.72, 0.5, 0.3] {
            let o = nn[2] + (nn[0] - nn[2]) * q;
            for j in 0..13 {
                let a = 2.0 * PI * (j as f64 + 5.0 * q) / 13.0 + rng.uniform(-0.1, 0.1);
                let rd = uu * a.cos() + vv * a.sin();
                let p = fur::first_hit(&f, o, rd, 5.4);
                let Some(p) = p else { continue };
                locks.push(monster::nemean_lion::lock(
                    cfg,
                    p - rd * 0.55,
                    ax + rd * 0.3 + v(0.0, 0.0, -0.25),
                    v(rng.uniform(-0.3, 0.3), 0.2, -0.5),
                    rng.uniform(2.6, 4.2),
                    rng.uniform(0.52, 0.76),
                    None,
                ));
            }
        }
    }
    for (i, z) in linspace(12.6, 20.6, 8).enumerate() {
        // chest
        for mut x in linspace(-3.9, 3.9, 8).map(|t| t + (if i % 2 == 1 { 0.28 } else { -0.28 })).collect::<Vec<_>>() {
            x += rng.uniform(-0.35, 0.35);
            let p = fur::first_hit(&f, pp(0.6 * x, -5.0, z + rng.uniform(-0.6, 0.6)), v(0.1 * x, -1.0, 0.0), 8.0);
            if let Some(p) = p {
                locks.push(monster::nemean_lion::lock(
                    cfg,
                    p + v(0.0, 0.4, 0.0),
                    v(0.08 * x + rng.uniform(-0.22, 0.22), -0.05, -1.0),
                    v(rng.uniform(-0.9, 0.9), rng.uniform(0.3, 0.8), -0.2),
                    rng.uniform(2.6, 4.6),
                    rng.uniform(0.5, 0.74),
                    None,
                ));
            }
        }
    }
    for q in locks {
        f.add(q, 0.16);
    }
    if !cfg.fdm {
        // hair: fine strands drawn over coat and locks alike
        let mut strands = nk
            .iter()
            .copied()
            .enumerate()
            .map(|(i, nn)| {
                FurRegion::new(
                    &[(nn[0], nn[2], 4.8)],
                    (nn[0] - nn[2]).unit() + v(0.0, 0.1, -0.45),
                    0.36,
                    9.0,
                    0.17,
                    seed + 80 + i as u64,
                )
            })
            .collect::<Vec<_>>();
        strands.push(FurRegion::new(
            &[(pp(0.0, 9.5, 16.0), pp(0.0, 0.5, 17.0), 5.0)],
            v(0.0, 0.85, -0.52),
            0.36,
            9.0,
            0.17,
            seed + 84,
        ));
        strands.push(FurRegion::new(
            &[(pp(0.0, -7.0, 18.0), pp(0.0, -7.0, 10.0), 4.6)],
            v(0.0, 0.05, -1.0),
            0.36,
            9.0,
            0.17,
            seed + 85,
        ));
        let skulls = heads.iter().zip(&infos).map(|(h, info)| (h.0, info.skull, 1.2));
        quiet.extend(skulls.chain(paws.iter().map(|p| (p.0, p.0 + v(0.0, -1.8, 0.6), 1.5))));
        fur_pass(&mut f, &strands, &FurRegion::new(&[], v(0.0, 0.25, -1.0), 0.34, 7.0, 0.13, seed + 86), &quiet, 0.6);
    }
    f.apply_ops(&det);
    for (&(hc, h_r, ..), info) in heads.iter().zip(&infos) {
        canine::surface_details(&mut f, info);
        f.apply_ops(&dire_wolf::ear_ops(cfg, hc, h_r, SH, 1.08));
    }
    // iron collars with studs
    let mut chain0 = V3::default();
    for (i, nn) in nk.iter().copied().enumerate() {
        let ax = (nn[2] - nn[1]).unit();
        let o = nn[1] + (nn[2] - nn[1]) * 0.35;
        let uu = v(0.0, 0.0, 1.0).cross(ax).unit();
        let vv = ax.cross(uu);
        f.add(Ellipsoid(o, v(3.3, 3.3, 1.9), basis(ax, uu)), 0.5); // the neck fills its collar
        let mut ring = Vec::new();
        for a in linspace(0.0, 2.0 * PI, 36 + 1).take(36) {
            let rd = uu * a.cos() + vv * a.sin();
            let p = fur::first_hit(&f, o, rd, 7.0);
            if let Some(p) = p {
                ring.push((p, rd));
            }
        }
        // no wider than the neck, even where it meets the shoulders
        let rr = ring.iter().map(|&(p, _)| (p - o).len().min(3.2)).collect::<Vec<_>>();
        let n = rr.len();
        // ignore locks standing out
        let lo = (0..n).map(|j| (0..5).map(|q| rr[(j + n + q - 2) % n]).fold(f64::MAX, f64::min)).collect::<Vec<_>>();
        // hammered round
        let rr = (0..n).map(|j| (0..7).map(|q| lo[(j + n + q - 3) % n]).sum::<f64>() / 7.0 + 0.25);
        let ring = ring.iter().zip(rr).map(|(&(_, rd), r)| (o + rd * (r + 0.1), rd)).collect::<Vec<_>>();
        for (j, &(a, na)) in ring.iter().enumerate() {
            let b = ring[(j + 1) % n].0;
            // leather lining, so the iron never stands off the neck
            f.add(Cuboid((a + b) / 2.0 - na * 1.6, v(0.7, 1.7, (b - a).len() * 0.7), 0.1, basis(b - a, na)), 0.12);
        }
        biped::strap(cfg, &mut f, &ring, 1.7, cfg.pick(0.75, 1.0), 0.05, true, 0, 0.28);
        for &(p, rd) in ring.iter().step_by(4) {
            f.add(Cone(p + rd * 0.3, p + rd * 1.45, 0.62, cfg.pick(0.2, 0.5)), 0.06); // spikes
        }
        if i == 1 {
            let low = |q: &(V3, V3)| q.0[2] - 0.5 * q.0[0];
            let (p, rd) = ring.iter().copied().min_by(|a, b| low(a).total_cmp(&low(b))).unwrap_or_default();
            chain0 = p + rd * 0.9;
            f.add(Ring(chain0 + v(0.0, 0.0, -0.3), rd.cross(ax).unit(), 0.95, cfg.r_feature(0.36)), 0.08);
        }
    }
    // serpent tail
    let tail = vec![
        pp(0.0, 10.8, 17.6),
        pp(0.2, 14.0, 18.4),
        pp(1.4, 15.0, 22.0),
        pp(3.4, 12.6, 25.6),
        pp(3.4, 8.6, 25.0),
        pp(1.6, 5.8, 26.4),
        pp(2.2, 3.6, 30.0),
        pp(4.6, 1.8, 31.4),
    ];
    f.add(Snake::new(&tail, &[2.1, 1.7, 1.45, 1.4, 1.35, 1.25, 1.1, 1.05], 14, cfg.pick(0.17, 0.12), -UP, 14), 0.6);
    snake_head(cfg, &mut f, tail[tail.len() - 1] + v(0.5, -0.5, 0.1), v(0.75, -0.75, -0.1), v(0.0, 0.0, 1.0), 1.75, 40.0, true);
    // small snakes out of the mane and down the spine
    let rs = cfg.pick(0.5, 0.62);
    let mut spots = Vec::new();
    for (i, nn) in nk.iter().copied().enumerate() {
        let side = (nn[2] - nn[0]).cross(v(0.0, 0.0, 1.0)).unit();
        for (q, off, ln) in [(0.72, 0.5, 5.0), (0.4, -0.6, 5.6)] {
            spots.push((
                nn[0] + (nn[2] - nn[0]) * q,
                (v(0.0, 0.45, 1.0)
                    + side * off
                    + v((if i == 1 { 0.5 } else { 0.0 }) - (if i == 2 { 0.5 } else { 0.0 }), 0.0, 0.0))
                .unit(),
                ln,
            ));
        }
    }
    for [y, x] in [[-1.0, -0.9], [1.6, 1.0], [4.0, -1.0]] {
        spots.push((pp(x * 0.6, y, 17.5), v(0.5 * x, 0.1, 1.0).unit(), 4.8));
    }
    for (i, (o, d, ln)) in spots.iter().copied().enumerate() {
        let p = fur::first_hit(&f, o, d, 8.0);
        let Some(p) = p else { continue };
        let sd = d.cross(v(0.2, 1.0, 0.1)).unit() * (if i % 2 == 1 { 1.0 } else { -1.0 });
        let fw = v(if p[0].abs() > 2.0 { 0.35 * p[0].signum() } else { 0.25 * sd[0] }, -1.0, 0.1).unit();
        let pts = vec![
            p - d * 1.0,
            p + d * ln * 0.22 + sd * 0.65,
            p + d * ln * 0.5 - sd * 0.55,
            p + d * ln * 0.8 + sd * 0.25,
            p + d * ln * 0.98 + fw * 0.75,
            p + d * ln * 0.96 + fw * 1.5,
        ];
        f.add(Snake::new(&pts, &[rs * 1.35, rs * 1.25, rs * 1.1, rs, rs], 8, cfg.pick(0.07, 0.0), -fw, 8), 0.25);
        snake_head(
            cfg,
            &mut f,
            pts[pts.len() - 1] + fw * 0.2,
            fw + v(0.0, 0.0, -0.15),
            v(0.0, 0.0, 1.0),
            cfg.pick(0.98, 1.1),
            30.0,
            false,
        );
    }
    // the snapped chain
    let land = pp(12.4, -9.4, 0.75);
    let top = chain0 + v(0.1, 0.0, -1.2);
    let mid = (top + land) / 2.0 + v(0.5, 0.3, -0.6);
    let size = cfg.pick(1.75, 1.95);
    let path = spline(&[top, mid, land, pp(14.4, -11.2, 0.6), pp(12.6, -14.2, 0.6), pp(9.6, -14.8, 0.6)], 6);
    monster::chain_devil::chain(cfg, &mut f, &path, size, 0.04);
    if cfg.fdm {
        f.map(|_, d| d - 0.05);
    }
    f.floor(hh - 0.3);
    let hc = heads[0].0;
    let head_top = fur::first_hit(&f, hc, UP, 9.0).map_or(0.0, |p| p[2] - hh);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let m = base.union(&ground(cfg, hh, r_top, seed).to_solid()?).union(&f.to_solid()?);
    let m = largest(m);
    figure(m, &[("head_top", head_top)])
}
