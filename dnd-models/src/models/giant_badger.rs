//! Giant Badger (#1992), Medium, 25 mm base: the badger rears at the mouth of its sett to defend its cub from an adder.
//! One forepaw pins the snake, the other is drawn back to strike. The adder has wound its tail round the foreleg and
//! gapes up at the badger's jaws. Base: trodden earth and the bank of the sett, the cub looking out of the hole.
use crate::bases::{base_dims, bevel_base, one_body};
use crate::geom::{basis, interp, rot, smoothstep, tangents, v, M3, UP, V3};
use crate::kits::common::mushroom;
use crate::kits::foliage::scatter;
use crate::kits::fur::{catmull, frame_at, patch, weight, Cap, LockFur};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::parts::{tapered, trim};
use crate::kits::place::Local;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, smin, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;
use std::sync::Arc;

const DIAM: f64 = 25.0;
const H: f64 = 3.2; // height of the base
const SEED: u64 = 1992;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Center of the sett's mouth, and the way the tunnel runs from it.
const HOLE: V3 = v(7.7, -1.2, H + 1.9);

/// A point with z above the base top.
fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// A turned ellipsoid.
fn egg(c: V3, r: [f64; 3], m: M3) -> Ellipsoid {
    Ellipsoid(c, V3(r), m)
}

/// Axes of a paw or head: -y along `toes`, z toward `back` (its upper side).
fn facing(toes: V3, back: V3) -> M3 {
    let y = -toes.unit();
    let z = back.perp(y);
    M3([y.cross(z), y, z])
}

/// Half width and half height of the trunk at u, from the nape (0) to the rump (1).
fn trunk(u: f64) -> (f64, f64) {
    const U: [f64; 8] = [0.0, 0.12, 0.28, 0.45, 0.62, 0.8, 0.93, 1.0];
    (interp(u, &U, &[2.1, 2.6, 3.7, 4.2, 4.5, 4.5, 3.4, 2.0]), interp(u, &U, &[1.9, 2.5, 3.5, 3.7, 3.8, 3.9, 3.0, 1.9]))
}

/// How the head of a badger is set: its frame (-y forward, z up), and the angle of the gape in degrees.
struct Head {
    l: Local,
    gape: f64,
}

impl Head {
    /// Frame of the lower jaw, swung down about its hinge.
    fn jaw(&self) -> Local {
        let hinge = self.l.p(0.0, -0.5, -0.95);
        Local::new(hinge, self.l.r * rot(self.gape, 0.0, 0.0), self.l.s)
    }

    /// Skull, muzzle and jaw: a broad wedge with full cheeks.
    fn mass(&self) -> Vec<Op> {
        let (l, j, s) = (&self.l, self.jaw(), self.l.s);
        let mut ops = vec![
            add(l.ell([0.0, 0.0, 0.0], [2.35, 2.6, 1.85]), 0.0),
            add(l.ell([0.0, -1.7, 0.25], [1.6, 1.9, 1.15]), 0.7 * s),
            add(l.cone([0.0, -1.8, 0.0], [0.0, -4.7, -0.3], 1.3, 0.78), 0.6 * s),
            add(l.ell([0.0, -4.3, -0.35], [0.95, 0.95, 0.62]), 0.35 * s),
        ];
        for x in SIDES {
            ops.push(add(l.ell([x * 1.45, -0.2, -0.75], [1.2, 1.75, 1.15]), 0.7 * s));
        }
        if self.gape > 5.0 {
            // the open mouth, its roof arched
            ops.push(sub(Ellipsoid(l.p(0.0, -3.3, -1.45), v(1.15, 2.35, 0.62) * s, l.r * rot(self.gape * 0.35, 0.0, 0.0)), 0.15 * s));
        }
        ops.push(add(j.cone([0.0, 0.0, -0.5], [0.0, -3.35, -0.42], 0.98, 0.62), 0.35 * s));
        ops.push(add(j.ell([0.0, -3.4, -0.36], [0.66, 0.58, 0.5]), 0.2 * s));
        if self.gape > 5.0 {
            ops.push(sub(j.ell([0.0, -1.95, 0.2], [0.48, 1.7, 0.3]), 0.12 * s));
        }
        ops
    }

    /// Where p lies on the dark band of its side: 1 on it, 0 off it. The bands run from the nose over eye and ear.
    fn band(&self, p: V3) -> f64 {
        let q = self.l.local(p);
        if q[1] > 2.6 || q[1] < -4.9 || q[2] < -0.9 {
            return 0.0;
        }
        let a = q[0].abs().atan2(q[2] + 0.55).to_degrees();
        let (lo, hi) = (interp(q[1], &[-4.6, -2.5, 0.5, 2.0], &[28.0, 25.0, 27.0, 30.0]), interp(q[1], &[-4.6, -2.5, 0.5, 2.0], &[72.0, 74.0, 72.0, 74.0]));
        smoothstep(lo - 4.0, lo + 4.0, a) * smoothstep(hi + 4.0, hi - 4.0, a) * smoothstep(2.6, 1.6, q[1]) * smoothstep(-4.9, -4.3, q[1])
    }

    /// The bands raised over the pale stripes, both with fine short hair.
    fn coat(&self, cfg: &Cfg, f: &mut Field) {
        let (l, s) = (&self.l, self.l.s);
        let n = [Noise3::new(1.0, SEED + 5), Noise3::new(1.0, SEED + 6)];
        let (lift, hair) = (cfg.pick(0.27, 0.3) * s.sqrt(), cfg.pick(0.1, 0.0) * s);
        f.ripple(0.8 * s, |p| {
            let q = l.local(p);
            if q[1] > 3.2 || q[1] < -4.95 || q[0].abs() > 3.4 || q[2].abs() > 3.2 {
                return 0.0;
            }
            let b = self.band(p);
            // hairs run back over the skull: grooves long in y
            let g = |n: &Noise3, w: f64| (1.0 - n.at(v(q[0] / w, q[1] / (w * 6.0), q[2] / w)).abs() / 0.3).clamp(0.0, 1.0);
            let eye = (v(q[0].abs(), q[1], q[2]) - v(1.35, -2.75, 0.75)).len();
            let fade = smoothstep(3.2, 2.2, q[1]) * smoothstep(-4.9, -3.9, q[1]) * smoothstep(0.6, 1.1, eye);
            -lift * b + fade * hair * (0.12 + 1.1 * b) * (g(&n[0], 0.3) + 0.5 * g(&n[1], 0.18))
        });
    }

    /// Nose, eyes, ears, teeth and tongue.
    fn features(&self, cfg: &Cfg, f: &mut Field) {
        let (l, j, s) = (&self.l, self.jaw(), self.l.s);
        let r = |r: f64| cfg.r_feature(r * s);
        f.add(l.ell([0.0, -5.05, -0.12], [0.66, 0.42, 0.46]), 0.1 * s);
        for x in SIDES {
            f.sub(l.ell_r([x * 0.3, -5.45, -0.1], [0.15, 0.3, 0.17], rot(0.0, x * 25.0, 0.0)), 0.04 * s);
            // small eye under a brow, in the dark band
            let o = l.dir(x * 0.8, -0.42, 0.62);
            if let Some(e) = f.surface_point(l.p(x * 0.2, -2.3, 0.0), o, 4.0) {
                f.sub(Ellipsoid(e, v(0.5, 0.68, 0.44) * s, l.r), 0.1 * s);
                f.add(Sphere(e - o * 0.12 * s, 0.42 * s), 0.02);
                // heavy lid, low toward the nose: a scowl
                let over = l.dir(-x * 0.62, 0.0, 0.8).perp(o);
                let along = over.cross(o) * x;
                f.add(Cone(e + over * 0.36 * s - along * 0.6 * s, e + over * 0.5 * s + along * 0.6 * s, 0.22 * s, 0.22 * s), 0.2 * s);
            }
            // round ear with a thick pale rim
            let m = rot(-14.0, x * 38.0, x * 18.0);
            if let Some(e) = f.surface_point(l.p(x * 0.6, 0.9, 0.0), l.dir(x * 0.85, 0.1, 0.62), 5.0) {
                let c = e + l.dir(x * 0.6, 0.1, 0.75) * 0.22 * s;
                f.add(Ellipsoid(c, v(0.8, cfg.fdm_min(0.5, 0.68), 0.78) * s, l.r * m), 0.25 * s);
                f.sub(Ellipsoid(c + l.r * m * v(0.0, -0.44, 0.06) * s, v(0.45, 0.26, 0.45) * s, l.r * m), 0.08 * s);
            }
            if self.gape < 5.0 {
                let lips: Vec<V3> = [(0.12f64, -4.95f64, -0.75), (0.75, -4.3, -0.85), (1.15, -2.9, -0.95), (1.5, -1.6, -0.85)]
                    .iter()
                    .filter_map(|&(a, b, c)| f.surface_point(l.p(x * a * 0.3, b.max(-4.6), c + 0.15), l.dir(x, if b < -4.8 { -1.5 } else { 0.0 }, -0.2), 3.0))
                    .collect();
                if lips.len() > 1 {
                    f.sub(Tube::new(&lips, &vec![0.17 * s; lips.len()], false), 0.05);
                }
                continue;
            }
            // lips drawn up from the teeth, canines, and the shearing teeth behind them
            f.add(tapered(&[l.p(x * 1.3, -1.5, -1.05), l.p(x * 1.05, -2.9, -0.82), l.p(x * 0.78, -4.1, -0.78), l.p(x * 0.3, -4.95, -0.72)], &[0.26 * s, 0.24 * s, 0.24 * s, 0.2 * s], 6), 0.1 * s);
            f.add(tapered(&[j.p(x * 0.95, -0.7, 0.05), j.p(x * 0.68, -2.1, 0.0), j.p(x * 0.45, -3.4, 0.0)], &[0.24 * s, 0.22 * s, 0.2 * s], 6), 0.1 * s);
            f.add(tapered(&[l.p(x * 0.6, -4.2, -0.75), l.p(x * 0.62, -4.3, -1.4), l.p(x * 0.55, -4.12, -1.95)], &[r(0.3), r(0.24), cfg.pick(0.1 * s, 0.4)], 5), 0.04);
            f.add(tapered(&[j.p(x * 0.42, -3.35, 0.05), j.p(x * 0.46, -3.6, 0.7), j.p(x * 0.42, -3.5, 1.1)], &[cfg.pick(r(0.27), 0.38), cfg.pick(r(0.22), 0.36), cfg.pick(0.1 * s, 0.34)], 5), 0.04);
            for k in 0..cfg.choose(4, 0) {
                let t = f64::from(k) / 3.0;
                let (a, b) = (l.p(x * (0.72 + 0.3 * t), -3.45 + 1.5 * t, -0.85), j.p(x * (0.5 + 0.22 * t), -2.75 + 1.6 * t, 0.1));
                f.add(Cone(a, a - l.dir(0.0, 0.0, 1.0) * (0.42 + 0.14 * t) * s, r(0.24), cfg.tip(0.12 * s)), 0.04);
                f.add(Cone(b, b + j.dir(0.0, 0.0, 1.0) * (0.34 + 0.14 * t) * s, r(0.22), cfg.tip(0.12 * s)), 0.04);
            }
            for k in 0..cfg.choose(2, 0) {
                let a = x * (0.14 + 0.24 * f64::from(k));
                f.add(Cone(l.p(a, -4.75, -0.75), l.p(a, -4.8, -1.12), r(0.15), cfg.tip(0.12 * s)), 0.03);
            }
        }
        if self.gape > 5.0 {
            f.add(tapered(&[j.p(0.0, -0.4, 0.0), j.p(0.0, -1.7, 0.18), j.p(0.0, -2.9, 0.34), j.p(0.0, -3.5, 0.6)], &[0.5 * s, 0.5 * s, 0.42 * s, r(0.28)], 6), 0.08);
            if !cfg.fdm {
                f.sub(Tube::new(&[j.p(0.0, -1.4, 0.72), j.p(0.0, -2.6, 0.72), j.p(0.0, -3.4, 0.95)], &[0.07 * s; 3], false), 0.04);
            }
        }
    }
}

/// Paw with five toes and digging claws. c: middle of the palm; m: -y along the toes, z the back of the paw.
/// `claw`: length of the longest claw; `spread`: how far the toes fan out, in degrees.
struct Paw {
    c: V3,
    m: M3,
    claw: f64,
    spread: f64,
}

impl Paw {
    fn toe(&self, k: usize) -> (V3, V3) {
        let a = (self.spread * (k as f64 - 2.0) / 2.0).to_radians();
        let reach = [1.3, 1.6, 1.7, 1.6, 1.3][k];
        (self.c + self.m * v(a.sin() * reach * 1.15, -a.cos() * reach, -0.12), self.m * v(a.sin(), -a.cos(), 0.0))
    }
    fn mass(&self) -> Vec<Op> {
        let mut ops = vec![add(Ellipsoid(self.c, v(1.45, 1.55, 0.85), self.m), 0.5)];
        ops.extend((0..5).map(|k| add(Ellipsoid(self.toe(k).0, v(0.5, 0.62, 0.52), self.m), 0.22)));
        ops
    }
    fn claws(&self, cfg: &Cfg, f: &mut Field, pads: bool) {
        let down = self.m.0[2] * -1.0;
        for k in 0..5 {
            let (t, d) = self.toe(k);
            let len = self.claw * [0.78, 0.95, 1.0, 0.95, 0.78][k];
            let a = t + d * 0.3 - down * 0.18;
            let pts = [a, a + d * len * 0.45 - down * 0.12 * len, a + d * len * 0.8 + down * 0.06 * len, a + d * len + down * 0.38 * len];
            f.add(tapered(&pts, &[cfg.r_haft(0.45), cfg.r_haft(0.42), cfg.r_feature(0.34), cfg.tip(0.2)], 6), 0.06);
            if pads {
                f.add(Ellipsoid(t + down * 0.38, v(0.38, 0.45, 0.25), self.m), 0.05);
            }
        }
        if pads {
            f.add(Ellipsoid(self.c + down * 0.72, v(1.0, 0.62, 0.32), self.m), 0.08);
            for x in SIDES {
                f.add(Ellipsoid(self.c + self.m * v(x * 0.62, 0.75, -0.6), v(0.45, 0.4, 0.3), self.m), 0.06);
            }
        }
    }
}

/// The joints of the planted foreleg: elbow and wrist. The adder's tail is wound round it.
const ELBOW: V3 = v(4.5, -2.2, H + 5.4);
const WRIST: V3 = v(3.7, -5.0, H + 3.0);

fn badger(cfg: &Cfg, f: &mut Field) -> f64 {
    let ctrl = [above(-0.5, -4.2, 11.3), above(-0.4, -3.2, 10.8), above(-0.1, -1.0, 9.4), above(0.0, 1.8, 7.7), above(0.0, 5.0, 6.2), above(0.1, 7.4, 5.0), above(0.3, 8.9, 3.9)];
    let (pts, u) = catmull(&ctrl, 200);
    let (tang, last) = (tangents(&pts), pts.len() - 1);
    let mut ops: Vec<Op> = Vec::new();
    for i in (0..=last).step_by(2) {
        let (w, h) = trunk(u[i]);
        ops.push(add(Ellipsoid(pts[i], v(w, 0.8, h), frame_at(tang[i])), 0.7));
    }
    ops.push(add(egg(above(0.0, -2.4, 7.6), [3.0, 2.4, 2.6], M3::ID), 1.0)); // chest
    let head = Head { l: Local::new(above(-0.9, -5.2, 11.7), rot(14.0, 6.0, -26.0), 1.0), gape: 34.0 };
    ops.extend(head.mass().into_iter().map(|o| if o.k == 0.0 { Op { k: 0.9, ..o } } else { o }));
    let nape = head.l.p(0.0, 1.6, -0.2);
    ops.push(add(Cone(pts[0], nape, 2.2, 2.0), 0.8));

    // legs: joints and radii from the body down
    let raised = facing(v(-0.25, -0.86, 0.45), v(-0.1, 0.42, 0.9));
    let paws = [
        Paw { c: above(-7.0, -4.6, 12.0), m: raised, claw: cfg.pick(2.2, 1.8), spread: 58.0 },
        Paw { c: above(3.5, -6.6, 2.35), m: facing(v(-0.05, -1.0, -0.22), v(0.0, -0.2, 1.0)), claw: 2.0, spread: 50.0 },
        Paw { c: above(-4.6, 3.6, 1.0), m: facing(v(-0.3, -1.0, 0.0), UP), claw: 1.0, spread: 40.0 },
        Paw { c: above(4.2, 3.2, 1.0), m: facing(v(0.12, -1.0, 0.0), UP), claw: 1.0, spread: 40.0 },
    ];
    let legs: [(Vec<V3>, Vec<f64>); 4] = [
        (vec![above(-2.4, -1.6, 8.6), above(-5.4, -1.5, 8.2), above(-6.4, -3.3, 10.7), paws[0].c], vec![2.7, 1.95, 1.45, 1.15]),
        (vec![above(2.4, -1.6, 8.6), ELBOW, WRIST, paws[1].c], vec![2.7, 1.9, 1.4, 1.15]),
        (vec![above(-2.6, 5.4, 5.0), above(-4.6, 3.4, 3.6), above(-4.7, 6.0, 1.5), paws[2].c], vec![3.1, 2.1, 1.2, 1.0]),
        (vec![above(2.6, 5.4, 5.0), above(4.4, 3.2, 3.6), above(4.5, 5.8, 1.5), paws[3].c], vec![3.1, 2.1, 1.2, 1.0]),
    ];
    let mut segs: Vec<Cap> = Vec::new();
    for (q, r) in &legs {
        ops.push(add(limb(q, r, 10), 0.8));
        segs.extend((0..2).map(|i| (q[i], q[i + 1], r[i].min(r[i + 1] + 0.4))));
    }
    ops.extend(paws.iter().flat_map(Paw::mass));
    let tail = [pts[last - 6], above(0.5, 9.5, 4.0), above(1.1, 10.7, 3.0)];
    ops.push(add(limb(&tail, &[1.9, 1.5, 0.7], 8), 0.5));
    f.apply_ops(&ops);
    f.map(|_, d| d.clamp(-3.0, 3.0));
    f.blur(0.16 / f.h);
    let top = f.surface_point(head.l.p(0.0, 0.0, 0.0), UP, 6.0).expect("no crown")[2] - H;

    // the way the coat lies: back along the trunk and down its sides, down the legs
    let flow = |p: V3| -> V3 {
        let i = (0..=last).min_by(|&a, &b| (p - pts[a]).len().total_cmp(&(p - pts[b]).len())).unwrap_or(0);
        let side = frame_at(tang[i]).0[0].dot((p - pts[i]).unit()).abs();
        let mut d = tang[i] - UP * (0.15 + 0.75 * side);
        for &(a, b, r) in &segs {
            let w = weight(p, &[(a.lerp(b, 0.35), b, r)]);
            d = d.lerp((b - a).unit(), 0.8 * w);
        }
        d.unit()
    };
    // locks: overlapping pointed tufts, longest on the flanks, over an undercoat of small ones
    let heads: [Cap; 2] = [(head.l.p(0.0, -0.5, 0.0), head.l.p(0.0, -4.6, -1.2), 2.7), (tail[1], tail[2], 1.5)];
    let feet: Vec<Cap> = paws.iter().map(|p| (p.c, p.c + p.m * v(0.0, -1.6, 0.0), 1.4)).collect();
    let mut rng = Rng::new(SEED);
    let bare = |p: V3| weight(p, &heads).max(weight(p, &feet));
    let spots = scatter(f, cfg.pick(0.7, 0.95), &mut rng, |p| bare(p) < 0.35 && p[2] > H + 0.6);
    let wide = cfg.pick(1.0, 1.35);
    let skin = Field { lo: f.lo, h: f.h, n: f.n, d: f.d.clone() };
    for (p, n) in spots {
        let back = flow(p);
        let d = back - n * back.dot(n);
        if d.len() < 0.2 {
            continue;
        }
        let on_leg = weight(p, &segs[..]) > 0.5 && (p[2] < H + 4.6 || p[0].abs() > 4.8);
        let front = smoothstep(-0.5, -5.0, p[1]);
        let len = (if on_leg { 1.15 } else { 1.9 - 0.6 * front }) * rng.uniform(0.8, 1.25);
        let d = (d.unit() + n.cross(d.unit()) * rng.uniform(-0.28, 0.28)).unit();
        let w = (if on_leg { 0.36 } else { 0.52 }) * wide * rng.uniform(0.85, 1.15);
        // the tip lies on the skin, however that curves
        let b = p + d * len * 0.8;
        let m = skin.normal(b);
        let (a, b) = (p - n * 0.16 - d * 0.2 * len, b - m * (skin.sample(b) - rng.uniform(-0.1, 0.04)));
        f.add(FlatCone::new(a, b, w, cfg.pick(0.1, 0.3), cfg.pick(0.46, 0.64), n.cross(d)).rounded(cfg.pick(0.18, 0.28)), 0.05);
    }
    // ruff behind the cheeks and tuft of the tail
    for x in SIDES {
        for k in 0..6 {
            let a = (20.0 + 26.0 * f64::from(k)).to_radians();
            let o = head.l.dir(x * a.sin(), 0.25, a.cos() * 0.8 - 0.15);
            if let Some(p) = f.surface_point(head.l.p(x * 0.5, 1.0, -0.2), o, 5.0) {
                let d = head.l.dir(x * a.sin() * 0.35, 1.0, -0.35);
                f.add(FlatCone::new(p - o * 0.35 - d * 0.6, p + d * 1.0 - o * 0.05, cfg.pick(0.62, 0.8), cfg.pick(0.14, 0.45), cfg.pick(0.5, 0.95), o.cross(d)).rounded(0.2), 0.12);
            }
        }
    }
    for k in 0..20 {
        let (a, tip) = (TAU * f64::from(k) / 10.0 + 0.3 * f64::from(k / 10), f64::from(k / 10));
        let (t, c) = ((tail[2] - tail[1]).unit(), tail[1] - (tail[2] - tail[1]).unit() * (0.9 - 1.1 * tip));
        let m = basis(t, UP);
        let o = m * v(a.cos(), a.sin(), 0.0);
        f.add(FlatCone::new(c + o * (1.25 - 0.45 * tip), c + t * 1.9 + o * (1.15 - 0.85 * tip), 0.55, cfg.pick(0.14, 0.3), 0.6, o.cross(t)).rounded(0.22), 0.12);
    }
    let paw_fur = LockFur::new(cfg, feet.iter().map(|&(a, b, r)| (a, b, r + 0.6)).collect(), v(0.0, -1.0, -0.3).unit(), 0.4, 0.8, 0.07, SEED + 3);
    patch(f, &paw_fur, &[], 0.8);
    head.coat(cfg, f);
    for (i, p) in paws.iter().enumerate() {
        p.claws(cfg, f, i == 0);
    }
    head.features(cfg, f);
    top
}

/// Body of the adder: rows of keeled scales, a raised zigzag down the back and broad plates on the belly.
struct Serpent {
    pts: Vec<V3>,
    r: Vec<f64>,
    s: Vec<f64>,
    back: Vec<V3>, // direction of its back at each point
    relief: f64,
    pad: f64,
}

impl Serpent {
    fn new(cfg: &Cfg, pts: Vec<V3>, r: Vec<f64>, up: impl Fn(f64) -> V3) -> Serpent {
        let s = crate::kits::common::arclen(&pts);
        let (total, tang) = (s[s.len() - 1], tangents(&pts));
        let back = tang.iter().zip(&s).map(|(t, s)| up(s / total).perp(*t)).collect();
        let pad = r.iter().fold(0.0, |a: f64, b| a.max(*b)) + 0.2;
        Serpent { pts, r, s, back, relief: cfg.pick(0.1, 0.0), pad }
    }
}

impl Prim for Serpent {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.pts.iter().fold((self.pts[0], self.pts[0]), |(a, b), p| (a.min(*p), b.max(*p)));
        (lo - V3::splat(self.pad), hi + V3::splat(self.pad))
    }
    fn at(&self, p: V3) -> f64 {
        let mut best = (f64::INFINITY, 0, 0.0);
        for i in 1..self.pts.len() {
            let (a, d) = (self.pts[i - 1], self.pts[i] - self.pts[i - 1]);
            let t = ((p - a).dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let e = (p - a - d * t).len() - (self.r[i - 1] + (self.r[i] - self.r[i - 1]) * t);
            if e < best.0 {
                best = (e, i, t);
            }
        }
        let (e, i, t) = best;
        if e.abs() > 0.4 {
            return e;
        }
        let r = self.r[i - 1] + (self.r[i] - self.r[i - 1]) * t;
        let s = self.s[i - 1] + (self.s[i] - self.s[i - 1]) * t;
        let axis = (self.pts[i] - self.pts[i - 1]).unit();
        let up = self.back[i - 1].lerp(self.back[i], t).perp(axis);
        let q = p - self.pts[i - 1].lerp(self.pts[i], t);
        let a = q.dot(axis.cross(up)).atan2(q.dot(up)); // 0 on the back
        let saw = |x: f64| (x - x.floor() - 0.5).abs() * 2.0; // 0 mid-cell, 1 at its edge
        let zigzag = smoothstep(0.42, 0.3, (a - 0.42 * (2.0 * saw(s / 1.9) - 1.0)).abs());
        let belly = smoothstep(1.9, 2.1, a.abs());
        let (n, pitch) = (11.0, 0.62);
        let (x, y) = (a * n / TAU + s / pitch, a * n / TAU - s / pitch);
        let scale = saw(x).max(saw(y)).powi(4) * (1.0 - belly) + saw(s / 0.55).powi(6) * belly;
        let taper = (r / 0.8).min(1.0);
        e + taper * (self.relief * (scale - 0.35) - 0.1 * zigzag * (1.0 - belly))
    }
}

/// The adder: tail round the badger's foreleg, body under its paw, neck reared and jaws open at the badger's face.
fn adder(cfg: &Cfg, f: &mut Field) {
    let axis = (WRIST - ELBOW).unit();
    let m = basis(axis, UP);
    let mut ctrl: Vec<V3> = Vec::new();
    for k in 0..=13 {
        let t = f64::from(k) / 13.0;
        let a = -0.6 + 1.75 * TAU * t;
        let r = 2.05 - 0.35 * t + 0.1;
        ctrl.push(ELBOW.lerp(WRIST, 0.12 + 0.86 * t) + m * v(a.cos(), a.sin(), 0.0) * r);
    }
    let end = ctrl[ctrl.len() - 1];
    ctrl.extend([
        v(end[0].max(5.0), end[1] - 1.2, H + 1.7),
        above(5.5, -7.6, 0.95),
        above(3.6, -8.2, 0.9),
        above(1.0, -7.6, 0.85),
        above(-1.6, -6.2, 0.85),
        above(-4.2, -5.6, 0.9),
        above(-6.6, -6.6, 1.1),
        above(-6.5, -8.5, 1.9),
        above(-4.7, -9.2, 3.0),
        above(-4.4, -9.7, 3.8),
        above(-4.9, -9.5, 4.6),
    ]);
    let (pts, u) = catmull(&ctrl, 260);
    let low = cfg.r_haft(0.4);
    let r: Vec<f64> = u.iter().map(|&t| interp(t, &[0.0, 0.2, 0.45, 0.6, 0.8, 0.92, 1.0], &[low, 0.6, 0.88, 1.0, 0.98, 0.74, 0.7])).collect();
    let end = pts[pts.len() - 1];
    let aim = v(-0.1, 0.62, 0.78).unit(); // at the badger's throat
    let away = v(-0.35, -0.9, 0.0);
    f.add(Serpent::new(cfg, pts, r, |t| UP + away * (0.9 * smoothstep(0.72, 0.86, t))), 0.0);
    // head: a flat spade, wide at the back, the mouth open
    let l = Local::new(end + aim * 0.3, facing(aim, v(0.0, -0.78, 0.62)), 1.0);
    let (up, lo) = (Local::new(l.c, l.r * rot(-24.0, 0.0, 0.0), 1.0), Local::new(l.c, l.r * rot(30.0, 0.0, 0.0), 1.0));
    let mut ops = vec![
        add(l.ell([0.0, 0.1, 0.0], [1.0, 0.95, 0.75]), 0.3),
        add(up.ell([0.0, -0.8, 0.12], [1.08, 1.25, cfg.pick(0.54, 0.74)]), 0.25),
        add(up.ell([0.0, -2.0, 0.08], [0.72, 0.95, cfg.pick(0.46, 0.68)]), 0.3),
        add(lo.ell([0.0, -0.7, -0.15], [0.92, 1.2, cfg.pick(0.48, 0.72)]), 0.2),
        add(lo.ell([0.0, -1.8, -0.12], [0.6, 0.85, cfg.pick(0.44, 0.68)]), 0.2),
        sub(lo.ell([0.0, -1.35, cfg.pick(0.32, 0.62)], [0.5, 1.1, 0.25]), 0.08),
    ];
    for x in SIDES {
        ops.push(add(up.ell([x * 0.72, -1.25, 0.42], [0.3, 0.55, 0.2]), 0.1)); // brow plates
        ops.push(add(up.ell([x * 0.84, -1.5, 0.2], [0.3, 0.32, 0.3]), 0.02));
        ops.push(add(tapered(&[up.p(x * 0.36, -2.35, -0.15), up.p(x * 0.38, -2.5, -0.7), up.p(x * 0.36, -2.25, -1.15)], &[cfg.r_feature(0.26), cfg.r_feature(0.2), cfg.tip(0.09)], 5), 0.04));
        if !cfg.fdm {
            ops.push(sub(up.sphere([x * 0.3, -2.92, 0.12], 0.1), 0.02));
            // the dark V on the crown
            ops.push(sub(tapered(&[up.p(0.0, -1.45, 0.66), up.p(x * 0.28, -0.8, 0.7), up.p(x * 0.62, 0.1, 0.62)], &[0.12, 0.15, 0.13], 5), 0.03));
        }
    }
    f.apply_ops(&ops);
}

/// Trodden earth, the bank with the sett's mouth, roots, grass and mushrooms.
fn sett(cfg: &Cfg, f: &mut Field) {
    let r_top = base_dims(DIAM).2;
    let (big, mid, fine) = (Noise2::new(3.4, SEED), Noise2::new(1.2, SEED + 1), Noise2::new(0.5, SEED + 2));
    let floor = move |p: V3| {
        let [x, y, z] = p.0;
        let q = x.hypot(y);
        let mut top = 0.42 + 0.2 * big.at(x, y) + 0.12 * mid.at(x, y) + 0.05 * fine.at(x, y);
        // spoil heaped before the hole
        top += 0.75 * (-((x - 7.6) / 2.6).powi(2) - ((y + 4.6) / 2.6).powi(2)).exp();
        // furrows its hind claws have torn
        for k in 0..3 {
            let c = -6.2 + 1.15 * f64::from(k);
            let d = (x - c - 0.12 * (y - 1.0)).abs() + 0.5 * ((y - 0.2).abs() - 1.7).max(0.0);
            top -= 0.36 * smoothstep(0.42, 0.05, d);
        }
        top *= smoothstep(r_top, r_top - 0.9, q);
        0.75 * (z - H - top)
    };
    f.add(Func(floor, above(-r_top, -r_top, -0.7), above(r_top, r_top, 2.0)), 0.0);
    // the bank: clods and stones packed together
    let n = Arc::new([Noise3::new(1.5, SEED + 3), Noise3::new(0.55, SEED + 4)]);
    let crumb = move |p: V3| 0.42 * n[0].at(p) + 0.16 * n[1].at(p);
    let mut ops = vec![
        add(Displace(egg(above(7.9, 3.2, 1.0), [3.7, 5.0, 5.2], rot(0.0, 0.0, 14.0)), crumb.clone(), 0.6), 0.4),
        add(Displace(egg(above(7.2, 6.2, 0.6), [3.6, 3.6, 4.4], M3::ID), crumb.clone(), 0.6), 0.5),
    ];
    let slope = Noise3::new(1.3, SEED + 11);
    let mut rng = Rng::new(SEED + 9);
    for (x, y, z, r) in [(9.9, 0.6, 1.0, 0.95), (9.6, 6.0, 1.4, 1.0), (6.8, 9.0, 1.3, 1.1), (9.4, 3.0, 3.9, 0.8), (-9.2, 3.6, 0.5, 1.15), (-7.8, 6.6, 0.4, 0.75), (9.0, -5.0, 0.7, 0.7), (-9.7, 1.2, 0.35, 0.6), (4.2, 9.8, 0.5, 0.6), (0.6, -10.2, 0.35, 0.55)] {
        let m = rot(rng.uniform(-25.0, 25.0), rng.uniform(-25.0, 25.0), rng.uniform(0.0, 180.0));
        ops.push(add(Cuboid(above(x, y, z), v(r, r * 0.78, r * 0.62), r * 0.3, m), 0.1));
    }
    let mut bank = Field::new(f.lo, f.lo + V3(f.n.map(|n| (n - 1) as f64)) * f.h, f.h);
    bank.apply_ops(&ops);
    // its outer side falls away inside the rim of the base
    bank.map(|p, d| smax(d, 0.93 * (p[0].hypot(p[1]) + 0.2 * (p[2] - H) - r_top + 0.35 + 0.3 * slope.at(p)), 1.0));
    // loose clods all over it
    let (rough, blend) = (cfg.pick(0.32, 0.15), cfg.pick(0.14, 0.3));
    for (p, _) in scatter(&bank, cfg.pick(1.1, 1.9), &mut rng, |p| p[2] > H + 0.4 && (p - HOLE).len() > 2.6 && p[0].hypot(p[1]) < 10.7) {
        let size = cfg.pick(0.45, 0.75) + 0.42 * rng.unit().powi(2);
        let e = [0.0; 3].map(|_: f64| size * rng.uniform(0.75, 1.3));
        let m = rot(rng.uniform(0.0, 90.0), rng.uniform(0.0, 90.0), 0.0);
        let c = crumb.clone();
        let r = 0.45 * e[0].min(e[1]).min(e[2]);
        bank.add(Displace(Cuboid(p, V3(e), r, m), move |p| rough * c(p * 1.9), 0.25), blend);
    }
    f.d.iter_mut().zip(&bank.d).for_each(|(a, b)| *a = smin(f64::from(*a), f64::from(*b), 0.3) as f32);
    f.apply_ops(&[
        sub(Displace(Cone(HOLE - v(0.2, 2.4, 0.3), HOLE + v(-0.3, 3.2, -0.6), 2.3, 1.7), { let n = Noise3::new(0.9, SEED + 8); move |p| 0.18 * n.at(p) }, 0.2), 0.3),
    ]);
    // roots over the hole, one hanging into it
    let e = cfg.r_haft(0.3);
    let core = above(6.6, 3.6, 0.6);
    let on_bank = |f: &Field, az: f64, el: f64| {
        let (a, b) = (az.to_radians(), el.to_radians());
        let o = v(a.sin() * b.cos(), -a.cos() * b.cos(), b.sin());
        f.surface_point(core, o, 9.0).unwrap_or(core) + o * 0.1
    };
    let arch = vec![on_bank(f, 78.0, 32.0), on_bank(f, 48.0, 48.0), above(7.7, -1.3, 5.0), above(5.9, -0.6, 4.7), above(5.0, 0.8, 4.0)];
    let hang = vec![on_bank(f, 40.0, 50.0), above(10.0, -1.4, 3.2), above(10.3, -2.2, 1.7), above(10.1, -3.0, 0.4)];
    let over = vec![on_bank(f, 60.0, 60.0), on_bank(f, 95.0, 58.0), on_bank(f, 125.0, 40.0), on_bank(f, 138.0, 15.0)];
    let fork = vec![on_bank(f, 100.0, 57.0), on_bank(f, 92.0, 40.0), on_bank(f, 98.0, 18.0)];
    for (pts, r) in [(arch, 0.6), (hang, 0.45), (over, 0.6), (fork, 0.45)] {
        f.add(tapered(&pts, &[r, r * 0.95, r * 0.8, e], 8), 0.18);
    }
    // grass: tufts of bent blades
    for (x, y, z, n, h) in [(7.2, 4.6, 5.9, cfg.choose(6, 4), 3.0), (-9.3, -1.4, 0.3, cfg.choose(5, 4), 2.8), (-6.2, 8.0, 0.3, cfg.choose(7, 5), 3.4)] {
        for k in 0..n {
            let a = TAU * (f64::from(k) * 0.38 + rng.uniform(-0.05, 0.05));
            let lean = 0.12 + 0.62 * f64::from(k) / f64::from(n);
            let (o, h) = (v(a.cos(), a.sin(), 0.0), h * rng.uniform(0.8, 1.1) * (1.1 - 0.45 * lean));
            let at = |t: f64| above(x, y, z - 0.3) + o * (0.25 + lean * h * t * t) + UP * (h * (t - 0.35 * lean * t * t * t));
            let r = |r: f64| cfg.r_feature(r);
            f.add(tapered(&[at(0.0), at(0.4), at(0.8), at(1.0)], &[r(0.4), r(0.38), r(0.35), cfg.tip(0.26)], 5), 0.08);
        }
    }
    for (x, y, z, s, lean) in [(-9.0, 5.8, 0.4, 1.25, 0.1), (-8.0, 4.6, 0.4, 0.95, -0.2), (-9.9, 4.6, 0.3, 0.8, -0.1)] {
        f.apply_ops(&mushroom(cfg, above(x, y, z - 0.1), v(lean, 0.05, 1.0), s));
    }
}

/// The cub in the hole: head and two paws on the lip.
fn cub(cfg: &Cfg, f: &mut Field) {
    let head = Head { l: Local::new(HOLE + v(0.25, -1.1, 0.35), rot(4.0, -8.0, 6.0), 0.68), gape: 0.0 };
    let mut ops = head.mass();
    ops.push(add(Cone(head.l.p(0.0, 0.6, -0.4), HOLE + v(0.0, 2.6, -0.9), 1.25, 1.5), 0.4));
    f.apply_ops(&ops);
    head.coat(cfg, f);
    head.features(cfg, f);
    for x in SIDES {
        let c = HOLE + v(x * 1.05, -2.0, -1.0);
        f.add(Cone(HOLE + v(x * 0.9, 0.0, -1.2), c, 0.55, 0.5), 0.15);
        for k in 0..3 {
            let k = f64::from(k) - 1.0;
            let t = c + v(k * 0.34, -0.42 + 0.1 * k.abs(), 0.0);
            f.add(Sphere(t, cfg.pick(0.32, 0.42)), 0.06);
            if !cfg.fdm {
                f.add(Cone(t, t + v(k * 0.08, -0.5, -0.22), 0.3, 0.14), 0.03);
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let r = DIAM / 2.0;
    let new = |h: f64| Field::new(above(-r, -r, -0.7), above(r, r, 17.0), h);
    let h = cfg.vox(cfg.pick(0.09, 0.1));
    let mut f = new(h);
    let top = badger(cfg, &mut f);
    let mut scene = new(h);
    sett(cfg, &mut scene);
    let mut young = new(h);
    cub(cfg, &mut young);
    adder(cfg, &mut young);
    scene.d.iter_mut().zip(&young.d).zip(&f.d).for_each(|((s, y), b)| *s = s.min(*y).min(*b));
    trim(&mut scene, DIAM);
    scene.fill_voids();
    let mut built: Built = one_body(&[bevel_base(DIAM, cfg), scene.to_solid()?.simplify(0.006)])?.into();
    built.info.push(("top", top));
    Ok(built)
}
