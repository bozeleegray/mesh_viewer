//! Black Bear (#2151), Medium, 25 mm base: the bear stands at a hollow bee tree, one arm in the nest up to the elbow, and
//! licks the comb it holds in the other paw. Its cub sits below and catches the honey that runs off. The bees object.
//! Base: forest floor with the roots of the tree, fallen leaves, a dropped piece of comb, fern and toadstools.
use crate::bases::{base_dims, bevel_base, one_body};
use crate::geom::{rot, smoothstep, v, M3, UP, V3};
use crate::kits::common::mushroom;
use crate::kits::edt::{open, thicken};
use crate::kits::foliage::{scatter, Bark, Leaf};
use crate::kits::fur::{patch, weight, Cap, LockFur};
use crate::kits::fungus::bracket;
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::parts::{tapered, trim};
use crate::kits::place::Local;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Prim, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;
use std::sync::Arc;

const DIAM: f64 = 25.0;
const H: f64 = 3.2; // height of the base
const SEED: u64 = 2151;
const SIDES: [f64; 2] = [-1.0, 1.0];

/// A point with z above the base top.
const fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Middle of the way into the nest, on the bark, and the direction out of it.
const NEST: V3 = above(-6.3, -1.0, 14.6);
const OUT: V3 = v(0.34, -0.94, 0.0);
/// Middle of the comb in the bear's paw.
const COMB: V3 = above(0.5, -7.3, 13.2);

/// Axes of a paw or head: -y along `toes`, z toward `back` (its upper side).
fn axes(toes: V3, back: V3) -> M3 {
    let y = -toes.unit();
    let z = back.perp(y);
    M3([y.cross(z), y, z])
}

/// Head of a black bear: a straight profile from brow to nose, tall round ears, the mouth open by `gape` degrees.
/// `snout`: length of the muzzle, 1 for a grown bear.
struct Head {
    l: Local,
    gape: f64,
    snout: f64,
}

impl Head {
    /// A point in the head's frame, the muzzle shortened by `snout`.
    fn at(&self, x: f64, y: f64, z: f64) -> [f64; 3] {
        [x, if y < -1.6 { -1.6 + (y + 1.6) * self.snout } else { y }, z]
    }
    fn p(&self, x: f64, y: f64, z: f64) -> V3 {
        let [x, y, z] = self.at(x, y, z);
        self.l.p(x, y, z)
    }

    /// Frame of the lower jaw, swung down about its hinge; its origin is the hinge.
    fn jaw(&self) -> Local {
        Local::new(self.l.p(0.0, -0.9, -1.15), self.l.r * rot(self.gape, 0.0, 0.0), self.l.s)
    }

    fn mass(&self) -> Vec<Op> {
        let (l, j, s, n) = (&self.l, self.jaw(), self.l.s, self.snout);
        let mut ops = vec![
            add(l.ell([0.0, 0.1, 0.1], [2.45, 2.5, 2.1]), 0.9 * s),
            add(l.ell([0.0, -0.9, 0.95], [1.75, 1.6, 1.15]), 0.7 * s), // forehead
            add(l.cone(self.at(0.0, -1.7, -0.1), self.at(0.0, -4.5, -0.42), 1.38, 1.0), 0.55 * s),
            add(l.ell(self.at(0.0, -3.0, 0.42), [0.86, 1.9 * n, 0.6]), 0.4 * s), // bridge of the nose
            add(l.ell(self.at(0.0, -4.6, -0.5), [1.06, 0.8, 0.78]), 0.3 * s),
        ];
        for x in SIDES {
            ops.push(add(l.ell([x * 1.55, -0.3, -0.75], [1.15, 1.6, 1.25]), 0.7 * s)); // cheek
            ops.push(add(l.ell(self.at(x * 0.55, -4.1, -0.85), [0.58, 1.15 * n, 0.52]), 0.25 * s)); // flews
        }
        ops.push(sub(Ellipsoid(self.p(0.0, -3.4, -1.55), v(0.95, 2.2 * n, 0.55) * s, l.r * rot(self.gape * 0.35, 0.0, 0.0)), 0.15 * s));
        ops.push(add(j.cone([0.0, 0.2, -0.4], [0.0, -2.9 * n, -0.3], 1.05, 0.68), 0.35 * s));
        ops.push(add(j.ell([0.0, -3.0 * n, -0.28], [0.72, 0.62, 0.52]), 0.2 * s));
        ops.push(sub(j.ell([0.0, -1.7 * n, 0.3], [0.52, 1.5 * n, 0.34]), 0.12 * s));
        ops
    }

    /// Nose, eyes, ears and teeth, and the tongue along `tongue` (world points after its root).
    fn features(&self, cfg: &Cfg, f: &mut Field, tongue: &[V3]) {
        let (l, j, s, n) = (&self.l, self.jaw(), self.l.s, self.snout);
        let nose = Ellipsoid(self.p(0.0, -5.15, 0.02), v(0.82, 0.5, 0.6) * s, l.r * rot(-14.0, 0.0, 0.0));
        f.add(nose, 0.1 * s);
        for x in SIDES {
            f.sub(l.ell_r(self.at(x * 0.36, -5.72, 0.05), [0.2, 0.34, 0.22], rot(0.0, x * 30.0, 0.0)), 0.04 * s);
            let o = l.dir(x * 0.72, -0.62, 0.36);
            if let Some(e) = f.surface_point(l.p(x * 0.35, -1.0, 0.5), o, 4.0) {
                f.sub(Ellipsoid(e, v(0.6, 0.6, 0.5) * s, l.r), 0.15 * s);
                f.add(Sphere(e - o * 0.14 * s, 0.46 * s), 0.02);
                // lids: the upper one heavy, both meeting toward the nose
                let over = l.dir(0.0, 0.1, 1.0).perp(o);
                let along = over.cross(o) * x;
                for (lift, r) in [(0.46, 0.22), (-0.44, 0.15)] {
                    let (a, b, c) = (e - along * 0.6 * s, e + over * lift * s + o * 0.1 * s, e + along * 0.6 * s);
                    f.add(tapered(&[a, b, c], &[0.12 * s, r * s, 0.12 * s], 6), 0.08 * s);
                }
            }
            {
                // ear: a round shell open to the front, hair in the cup
                let s = if cfg.fdm { s.max(0.86) } else { s }; // a cub's would vanish on FDM
                let m = l.r * rot(-6.0, x * 26.0, x * 20.0);
                if let Some(e) = f.surface_point(l.p(x * 0.7, 0.7, 0.4), l.dir(x * 0.72, 0.1, 0.75), 5.0) {
                    let c = e + m * v(0.0, 0.0, 0.55) * s;
                    f.add(Ellipsoid(c - m * v(0.0, 0.0, 0.6) * s, v(1.0, 0.8, 0.7) * s, m), 0.35 * s);
                    f.add(Ellipsoid(c, v(1.12, cfg.fdm_min(0.58, 0.75), 1.2) * s, m), 0.25 * s);
                    f.sub(Ellipsoid(c + m * v(0.0, -0.58, 0.1) * s, v(0.74, 0.42, 0.82) * s, m), 0.1 * s);
                    for k in 0..cfg.choose(3, 0) {
                        let k = f64::from(k) - 1.0;
                        f.add(Cone(c + m * v(k * 0.4, -0.3, -0.75) * s, c + m * v(k * 0.28, -0.3, 0.05) * s, 0.2 * s, 0.12 * s), 0.12 * s);
                    }
                }
            }
            // lips
            f.add(tapered(&[self.p(x * 1.3, -1.5, -1.25), self.p(x * 1.08, -2.8, -1.1), self.p(x * 0.88, -4.2, -1.12), self.p(x * 0.35, -5.0, -0.98)], &[0.24 * s, 0.22 * s, 0.22 * s, 0.2 * s], 6), 0.12 * s);
            let up = |y: f64, z: f64| self.p(x * 0.66, y, z);
            f.add(tapered(&[up(-4.35, -0.95), up(-4.45, -1.55), up(-4.3, -2.05)], &[cfg.r_feature(0.29 * s), cfg.r_feature(0.24 * s), cfg.tip(0.12 * s)], 5), 0.04);
            let low = |y: f64, z: f64| j.p(x * 0.46, y * n, z);
            f.add(tapered(&[low(-2.95, 0.0), low(-3.15, 0.55), low(-3.05, 0.95)], &[cfg.r_feature(0.26 * s), cfg.r_feature(0.22 * s), cfg.tip(0.11 * s)], 5), 0.04);
        }
        let mut path = vec![j.p(0.0, -0.4, 0.0), j.p(0.0, -1.6 * n, 0.25)];
        path.extend(tongue);
        let (q, last) = (path.len() - 1, path[path.len() - 1]);
        for (i, w) in path.windows(2).enumerate() {
            let r = |i: usize| (if i == q { 0.5 } else { 0.62 }) * s;
            f.add(FlatCone::new(w[0], w[1], r(i), r(i + 1), cfg.fdm_min(0.68 * s.sqrt(), 0.95), l.r.0[0]).rounded(0.2 * s), 0.15 * s);
        }
        if !cfg.fdm {
            f.sub(Cone(path[q - 1] + l.dir(0.0, -0.4, 1.0) * 0.3 * s, last + l.dir(0.0, -0.6, 0.7) * 0.3 * s, 0.07, 0.05), 0.04);
        }
    }

    /// Short hair on the face: grooves that run back over the skull, none on nose and eyes.
    fn coat(&self, cfg: &Cfg, f: &mut Field) {
        if cfg.fdm {
            return;
        }
        let (l, s) = (&self.l, self.l.s);
        let (a, b) = (Noise3::new(1.0, SEED + 5), Noise3::new(1.0, SEED + 6));
        f.ripple(0.6 * s, |p| {
            let q = l.local(p);
            if q[1] > 2.6 || q[1] < -4.7 * self.snout || q[0].abs() > 3.4 || q[2].abs() > 2.9 {
                return 0.0;
            }
            let g = |n: &Noise3, w: f64| (1.0 - n.at(v(q[0] / w, q[1] / (w * 5.0), q[2] / w)).abs() / 0.3).clamp(0.0, 1.0);
            let fade = smoothstep(2.6, 1.4, q[1]) * smoothstep(-4.6 * self.snout, -2.2, q[1]).max(0.25);
            0.16 * s * fade * (g(&a, 0.42) + 0.5 * g(&b, 0.24) - 0.3)
        });
    }
}

/// Paw with five toes and hooked climbing claws. c: middle of the palm; m: -y along the toes, z the back of the paw.
struct Paw {
    c: V3,
    m: M3,
    s: f64,
    spread: f64,
    /// How far the toes bend to the palm, in degrees.
    curl: f64,
}

impl Paw {
    fn new(c: V3, toes: V3, back: V3, s: f64, spread: f64, curl: f64) -> Paw {
        Paw { c, m: axes(toes, back), s, spread, curl }
    }
    /// Middle of a toe, its direction, and the way down from it.
    fn toe(&self, k: usize) -> (V3, V3, V3) {
        let a = (self.spread * (k as f64 - 2.0) / 2.0).to_radians();
        let b = self.curl.to_radians();
        let reach = [1.2, 1.5, 1.6, 1.5, 1.2][k] * self.s;
        let d = self.m * v(a.sin() * b.cos(), -a.cos() * b.cos(), -b.sin());
        let n = self.m * v(-a.sin() * b.sin(), a.cos() * b.sin(), -b.cos());
        (self.c + self.m * v(a.sin() * 1.15 * reach, -a.cos() * reach, -0.1 * self.s - 0.5 * b.sin() * reach), d, n)
    }
    fn mass(&self) -> Vec<Op> {
        let s = self.s;
        let mut ops = vec![add(Ellipsoid(self.c, v(1.5, 1.5, 0.9) * s, self.m), 0.5 * s)];
        ops.extend((0..5).map(|k| add(Ellipsoid(self.toe(k).0, v(0.5, 0.64, 0.56) * s, self.m), 0.2 * s)));
        ops
    }
    fn claws(&self, cfg: &Cfg, f: &mut Field) {
        for k in 0..5 {
            let (t, d, n) = self.toe(k);
            let len = 1.25 * self.s * [0.8, 0.95, 1.0, 0.95, 0.8][k];
            let a = t + d * 0.35 * self.s - n * 0.15 * self.s;
            let pts = [a, a + d * len * 0.5 - n * 0.05 * len, a + d * len * 0.85 + n * 0.18 * len, a + d * len + n * 0.5 * len];
            f.add(tapered(&pts, &[cfg.r_haft(0.4 * self.s), cfg.r_haft(0.36 * self.s), cfg.r_feature(0.28 * self.s), cfg.tip(0.14)], 5), 0.05);
        }
    }
}

/// The coat: overlapping pointed locks over the skin, `size` long, lying along `flow`, where `bare` is low.
fn locks(cfg: &Cfg, f: &mut Field, size: f64, seed: u64, flow: impl Fn(V3) -> V3, bare: impl Fn(V3) -> f64) {
    let mut rng = Rng::new(seed);
    let spots = scatter(f, cfg.pick(0.42, 0.6) * size, &mut rng, |p| bare(p) < 0.4 && p[2] > H + 0.7);
    let wide = cfg.pick(0.31, 0.42) * size;
    let skin = f.clone();
    for (p, n) in spots {
        let d = flow(p).perp(n);
        let len = size * rng.uniform(0.85, 1.3) * (1.0 - 0.45 * bare(p));
        let d = (d + n.cross(d) * rng.uniform(-0.3, 0.3)).unit();
        // the tip lies on the skin, however that curves
        let b = p + d * len * 0.8;
        let m = skin.normal(b);
        let (a, b) = (p - n * 0.18 - d * 0.2 * len, b - m * (skin.sample(b) - rng.uniform(-0.06, 0.1)));
        let w = wide * rng.uniform(0.8, 1.2);
        f.add(FlatCone::new(a, b, w, cfg.pick(0.09, 0.3), cfg.pick(0.5, 0.66), n.cross(d)).rounded(cfg.pick(0.18, 0.28)), 0.05);
    }
}

/// The grown bear. Returns the height of its crown.
fn bear(cfg: &Cfg, f: &mut Field) -> f64 {
    let mut ops: Vec<Op> = Vec::new();
    // the trunk, from the rump to the neck: center, half width, half depth, half height
    for (x, y, z, w, d, h, k) in [
        (1.7, 2.6, 4.0, 4.4, 3.9, 3.2, 0.0),
        (1.7, 1.5, 7.0, 4.9, 4.6, 3.6, 1.5),
        (1.4, 1.3, 10.3, 4.4, 4.0, 3.4, 1.5),
        (1.0, 1.4, 13.2, 4.2, 3.4, 3.0, 1.4),
        (0.5, 0.6, 15.8, 3.0, 2.8, 2.6, 1.3),
    ] {
        ops.push(add(Ellipsoid(above(x, y, z), v(w, d, h), M3::ID), k));
    }
    let head = Head { l: Local::new(above(0.1, -1.5, 18.1), rot(17.0, 5.0, 5.0), 1.0), gape: 24.0, snout: 1.0 };
    ops.push(add(Cone(above(0.4, 0.7, 15.6), head.l.p(0.0, 0.9, -0.3), 2.7, 2.25), 1.0));
    ops.push(add(Ellipsoid(above(1.8, 6.4, 4.6), v(0.9, 0.9, 1.1), rot(-30.0, 0.0, 0.0)), 0.5)); // stub of a tail
    ops.extend(head.mass());

    let grip = Paw::new(COMB + v(2.95, 0.75, -0.5), v(-0.3, -1.0, 0.12), v(1.0, -0.3, 0.0), 1.0, 46.0, 42.0);
    let paws = [
        grip,
        Paw::new(above(4.6, -2.0, 0.95), v(0.24, -1.0, 0.0), UP, 1.15, 40.0, 4.0),
        Paw::new(above(-1.6, -2.4, 0.95), v(-0.22, -1.0, 0.0), UP, 1.15, 40.0, 4.0),
    ];
    let legs: [(Vec<V3>, Vec<f64>); 4] = [
        (vec![above(3.6, 0.6, 13.7), above(6.3, -2.0, 10.4), above(5.0, -5.0, 11.4), paws[0].c], vec![2.6, 1.9, 1.45, 1.15]),
        (vec![above(4.2, 1.6, 4.4), above(5.1, -0.8, 3.6), above(4.7, 0.4, 1.4), paws[1].c], vec![3.0, 2.3, 1.6, 1.2]),
        (vec![above(-0.8, 1.4, 4.4), above(-1.9, -1.2, 3.6), above(-1.5, 0.0, 1.4), paws[2].c], vec![3.0, 2.3, 1.6, 1.2]),
        (vec![above(-1.6, 0.6, 14.0), above(-4.3, -3.9, 12.7), above(-5.5, -2.7, 14.0), NEST - OUT * 1.4], vec![2.6, 1.9, 1.5, 1.2]),
    ];
    let mut segs: Vec<Cap> = Vec::new();
    for (q, r) in &legs {
        ops.push(add(limb(q, r, 10), 0.9));
        segs.extend((0..2).map(|i| (q[i], q[i + 1], r[i].min(r[i + 1] + 0.4))));
    }
    ops.extend(paws.iter().flat_map(Paw::mass));
    f.apply_ops(&ops);
    f.map(|_, d| d.clamp(-3.0, 3.0));
    f.blur(0.13 / f.h);
    let top = f.surface_point(head.l.p(0.0, 0.0, 0.0), UP, 6.0).expect("no crown")[2] - H;

    let face: [Cap; 2] = [(head.l.p(0.0, -0.9, 0.2), head.l.p(0.0, -4.8, -0.9), 2.35), (head.l.p(0.0, -1.0, -1.2), head.jaw().p(0.0, -3.0, -0.3), 1.2)];
    let feet: Vec<Cap> = paws.iter().map(|p| (p.c, p.c + p.m * v(0.0, -1.7, 0.0), 1.5)).collect();
    let flow = |p: V3| {
        // down the trunk, parted on the breast, back over the neck
        let up = smoothstep(H + 14.5, H + 17.5, p[2]);
        let mut d = v(0.12 * (p[0] - 1.2), 0.25, -1.0).lerp(head.l.dir(0.0, 1.0, -0.55), 0.8 * up);
        for &(a, b, r) in &segs {
            d = d.lerp((b - a).unit(), 0.8 * weight(p, &[(a.lerp(b, 0.35), b, r)]));
        }
        d
    };
    locks(cfg, f, 1.75, SEED, flow, |p| weight(p, &face).max(weight(p, &feet)));
    // ruff behind the cheeks
    for x in SIDES {
        for k in 0..7 {
            let a = (30.0 + 20.0 * f64::from(k)).to_radians();
            let o = head.l.dir(x * a.sin(), 0.15, a.cos());
            if let Some(p) = f.surface_point(head.l.p(x * 0.4, 0.7, -0.2), o, 5.0) {
                let d = head.l.dir(x * a.sin() * 0.3, 1.0, -0.6);
                f.add(FlatCone::new(p - o * 0.3 - d * 0.7, p + d * 1.2, 0.6, cfg.pick(0.12, 0.4), cfg.pick(0.55, 0.9), o.cross(d)).rounded(0.2), 0.12);
            }
        }
    }
    let hair = LockFur::new(cfg, feet.iter().map(|&(a, b, r)| (a, b, r + 0.5)).collect(), v(0.0, -1.0, -0.4), 0.45, 0.9, 0.07, SEED + 3);
    patch(f, &hair, &[], 0.8);
    head.coat(cfg, f);
    paws.iter().for_each(|p| p.claws(cfg, f));
    head.features(cfg, f, &[head.jaw().p(0.05, -3.2, 0.62), COMB + v(-0.3, -0.35, 2.35), COMB + v(-0.3, -0.85, 1.55)]);
    top
}

/// The cub, sitting with its muzzle up. Returns where its tongue ends.
fn cub(cfg: &Cfg, f: &mut Field) -> V3 {
    let face = v(-0.92, -0.38, 0.0).unit();
    let l = Local::new(above(6.5, -6.3, 0.35), axes(face, UP), 1.0);
    let head = Head { l: Local::new(l.p(0.0, -0.7, 6.1), l.r * rot(-34.0, 8.0, 0.0), 0.66), gape: 26.0, snout: 0.78 };
    let mut ops = vec![
        add(l.ell([0.0, 0.3, 1.7], [2.1, 1.9, 1.8]), 0.0),
        add(l.ell([0.0, 0.0, 3.2], [1.75, 1.6, 1.8]), 0.7),
        add(Cone(l.p(0.0, -0.1, 4.0), head.l.p(0.0, 0.5, -0.3), 1.35, 1.25), 0.6),
    ];
    let paws = [
        Paw::new(l.p(-1.7, -2.3, 0.5), l.dir(-0.3, -1.0, 0.3), l.dir(0.0, 0.3, 1.0), 0.62, 40.0, 0.0),
        Paw::new(l.p(1.7, -2.3, 0.5), l.dir(0.3, -1.0, 0.3), l.dir(0.0, 0.3, 1.0), 0.62, 40.0, 0.0),
        Paw::new(l.p(-1.5, -2.5, 4.3), l.dir(0.1, -0.7, 0.7), l.dir(0.0, 0.7, 0.7), 0.58, 46.0, 14.0),
        Paw::new(l.p(1.0, -2.0, 1.9), l.dir(0.0, -0.8, -0.6), l.dir(0.0, -0.6, 0.8), 0.58, 40.0, 10.0),
    ];
    for (x, p) in SIDES.iter().zip(&paws) {
        ops.push(add(limb(&[l.p(x * 1.2, 0.2, 1.4), l.p(x * 1.9, -1.1, 1.5), p.c], &[1.4, 1.0, 0.66], 8), 0.4));
    }
    for (x, p) in SIDES.iter().zip(&paws[2..]) {
        ops.push(add(limb(&[l.p(x * 1.0, -0.2, 3.8), l.p(x * 1.65, -1.1, 2.9), p.c], &[1.05, 0.78, 0.62], 8), 0.4));
    }
    ops.extend(head.mass());
    ops.extend(paws.iter().flat_map(Paw::mass));
    f.apply_ops(&ops);
    f.map(|_, d| d.clamp(-3.0, 3.0));
    f.blur(0.09 / f.h);
    let mut bare: Vec<Cap> = paws.iter().map(|p| (p.c, p.c + p.m * v(0.0, -0.9, 0.0), 0.8)).collect();
    bare.push((head.l.p(0.0, -1.0, 0.0), head.p(0.0, -4.8, -0.9), 1.6));
    locks(cfg, f, cfg.pick(1.05, 1.3), SEED + 40, |p| if p[2] > H + 5.0 { head.l.dir(0.0, 1.0, -0.4) } else { v(0.0, 0.0, -1.0) + (p - l.c) * 0.08 }, |p| weight(p, &bare));
    head.coat(cfg, f);
    paws.iter().for_each(|p| p.claws(cfg, f));
    let tip = head.jaw().p(0.0, -3.6, 0.75);
    head.features(cfg, f, &[head.jaw().p(0.0, -2.4, 0.45), tip]);
    tip
}

/// A slab of comb: its frame (x across, y through it, z up), half its width and half its height.
struct Comb {
    l: Local,
    w: f64,
    h: f64,
    edge: Arc<Noise3>,
}

impl Comb {
    const T: f64 = 0.75; // half its thickness

    /// The one in the bear's paw, and the one it dropped.
    fn both() -> [Comb; 2] {
        let new = |c, m, w, h, seed| Comb { l: Local::new(c, m, 1.0), w, h, edge: Arc::new(Noise3::new(1.1, SEED + seed)) };
        [new(COMB, rot(-6.0, 0.0, 4.0), 2.3, 2.1, 8), new(above(-3.0, -8.2, 1.5), rot(-50.0, 4.0, -14.0), 2.3, 1.95, 9)]
    }

    /// Distance to its torn outline, in the plane of the slab.
    fn side(&self) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
        let (w, h, edge) = (self.w, self.h, self.edge.clone());
        move |q| (((q[0] / w).abs().powi(3) + (q[2] / h).abs().powi(3)).cbrt() - 1.0) * w.min(h) * 0.8 + 0.35 * edge.at(q)
    }

    /// A shape in the frame of the slab.
    fn shape(&self, f: impl Fn(V3) -> f64 + Send + Sync + 'static) -> impl Prim {
        let (l, e) = (self.l, V3::splat(self.w.max(self.h) + 1.0));
        Func(move |p| 0.8 * f(l.local(p)), l.c - e, l.c + e)
    }

    fn slab(&self) -> impl Prim {
        let side = self.side();
        self.shape(move |q| smax(q[1].abs() - Comb::T, side(q), 0.25))
    }

    /// The hexagonal cells on both faces, none along the edge.
    fn cells(&self, cfg: &Cfg) -> impl Prim {
        let (pitch, wall, deep) = (cfg.pick(0.86, 1.3), cfg.pick(0.34, 0.55), cfg.pick(0.28, 0.35));
        let side = self.side();
        self.shape(move |q| {
            // nearest cell of the hexagonal lattice: two interleaved rectangular ones
            let row = pitch * 3f64.sqrt();
            let near = |x: f64, z: f64| (x - pitch * (x / pitch).round(), z - row * (z / row).round());
            let (a, b) = (near(q[0], q[2]), near(q[0] + pitch / 2.0, q[2] + row / 2.0));
            let (x, z) = if a.0.hypot(a.1) < b.0.hypot(b.1) { a } else { b };
            let hex = x.abs().max(0.5 * x.abs() + 0.866 * z.abs()) - (pitch - wall) / 2.0;
            hex.max((q[1].abs() - Comb::T - 0.05 + deep / 2.0).abs() - deep / 2.0 - 0.05).max(side(q) + 0.45)
        })
    }
}

/// A run of honey: a thread along `pts` that swells to a drop at its end.
fn honey(cfg: &Cfg, f: &mut Field, pts: &[V3], r: f64, drop: f64) {
    let q = cfg.r_haft(r);
    f.add(tapered(pts, &[q * 1.7, q * 1.1, q, q * 1.1], 7), 0.35);
    f.add(Ellipsoid(pts[pts.len() - 1], v(drop, drop, drop * 1.25), M3::ID), 0.3);
}

/// A bee on the surface at p with normal n, its head toward d.
fn bee(cfg: &Cfg, f: &mut Field, p: V3, n: V3, d: V3, s: f64) {
    let s = s * cfg.pick(1.0, 1.15);
    let l = Local::new(p + n * cfg.pick(0.2, 0.12) * s, axes(d.perp(n), n), s);
    f.add(l.ell([0.0, 0.42, 0.0], [0.42, 0.72, 0.4]), 0.03);
    f.add(l.sphere([0.0, -0.35, 0.06], 0.42), 0.03);
    f.add(l.sphere([0.0, -0.82, 0.0], 0.3), 0.03);
    if !cfg.fdm {
        for y in [0.3, 0.62, 0.92] {
            f.sub(crate::sdf::Ring(l.p(0.0, y, 0.0), l.r.0[1], 0.42 * s, 0.05), 0.02);
        }
    }
    for x in SIDES {
        let m = rot(8.0, x * -14.0, x * 32.0);
        f.add(l.ell_r([x * 0.5, 0.35, 0.2], [0.4, 0.92, cfg.pick(0.36, 0.42)], m), cfg.pick(0.04, 0.1));
    }
}

/// The bee tree: a hollow trunk broken off above the nest.
fn tree(cfg: &Cfg, f: &mut Field) {
    let axis = [above(-7.5, 2.2, -0.8), above(-7.4, 1.9, 5.0), above(-7.2, 1.7, 11.0), above(-7.2, 1.8, 17.0), above(-7.0, 2.1, 23.5)];
    f.add(Bark::new(cfg, &axis, &[3.5, 2.9, 2.85, 2.75, 2.5], SEED + 11, 15, 0.42).twisted(0.05).knots(&[(0.36, 2.2, 1.0)]), 0.0);
    // roots
    for (a, len, r) in [(-150.0f64, 2.4, 1.3), (-98.0, 6.4, 1.4), (-52.0, 5.6, 1.2), (30.0, 5.2, 1.2), (75.0, 5.4, 1.3), (130.0, 2.8, 1.2)] {
        let (o, c) = (v(a.to_radians().cos(), a.to_radians().sin(), 0.0), axis[0]);
        let side = o.cross(UP) * 0.7;
        let pts = [c + o * 1.6 + UP * 3.6, c + o * 3.1 + UP * 1.8, c + o * (2.4 + 0.5 * len) + UP * 1.0 + side, c + o * (2.0 + len) + UP * 0.55];
        f.add(Bark::new(cfg, &pts, &[r, r * 0.9, r * 0.7, 0.55], SEED + 20 + a.abs() as u64, 6, 0.25), 0.7);
    }
    // broken crown: long splinters round a rotten core
    let jag = Noise2::new(0.9, SEED + 12);
    let c = axis[4];
    f.map_box(above(-11.5, -2.5, 17.0), above(-3.0, 6.0, 26.0), |p, d| {
        let (x, y) = (p[0] - c[0], p[1] - c[1]);
        let a = y.atan2(x);
        let r = x.hypot(y);
        let edge = H + 19.8 + 1.7 * (a - 2.0).cos() + 1.5 * (2.0 * a).sin().abs() + cfg.pick(0.8, 0.4) * jag.at(2.2 * a.cos(), 2.2 * a.sin());
        let bowl = smoothstep(1.3, 0.4, r) * cfg.pick(1.5, 0.6);
        smax(d, 0.6 * (p[2] - edge + bowl), cfg.pick(0.3, 0.5))
    });
    // stub of a branch over the nest
    let limb = [above(-7.4, 1.6, 16.8), above(-9.2, -0.6, 18.0), above(-9.7, -2.6, 19.4)];
    f.add(Bark::new(cfg, &limb, &[1.4, 1.05, 0.75], SEED + 31, 7, 0.25), 0.6);
    f.sub(Ellipsoid(limb[2] + v(-0.1, -0.5, 0.5), v(0.5, 0.45, 0.5), M3::ID), 0.15);
    // way into the nest: healed bark swells round it
    let m = axes(OUT, UP);
    let mouth = NEST + UP * 0.6;
    let lip = move |p: V3| {
        let q = m.inv(p - mouth);
        let e = (q[0] / 1.75).hypot(q[2] / 2.9);
        ((e - 1.0) * 1.9).hypot(q[1] - 0.25) - 0.72
    };
    f.add(Func(lip, mouth - V3::splat(3.9), mouth + V3::splat(3.9)), 0.4);
    f.sub(Ellipsoid(mouth - OUT * 0.4, v(1.65, 2.5, 2.75), m), 0.2);
    // combs hanging in it
    for &(x, z) in cfg.choose(&[(-0.95, 1.75), (0.0, 2.0), (0.95, 1.75)][..], &[(-0.7, 1.9), (0.7, 1.9)][..]) {
        f.add(Ellipsoid(mouth + m * v(x, 1.0, z), v(cfg.pick(0.38, 0.55), 1.3, 1.35), m), 0.08);
    }
    // honey running down the bark
    for (x, z0, len, r) in [(-0.9, -2.2, 3.8, 0.42), (0.15, -2.5, 5.6, 0.5), (1.0, -2.0, 2.6, 0.38)] {
        let o = mouth + m * v(x, 0.0, z0);
        let on = |t: f64| f.surface_point(axis[2] * 0.0 + v(-7.2, 1.75, o[2] - len * t), (o - v(-7.2, 1.75, o[2])).unit(), 5.0).unwrap_or(o);
        let pts = [o + OUT * 0.2, on(0.35), on(0.7), on(1.0)];
        honey(cfg, f, &pts, r, r * 1.55);
    }
    // scores of climbing claws
    for k in 0..4 {
        let a = (-94.0 + 17.0 * f64::from(k)).to_radians();
        let at = |z: f64, da: f64| above(-7.4 + 3.05 * (a + da).cos(), 1.9 + 3.05 * (a + da).sin(), z);
        f.sub(Cone(at(8.6 - 0.3 * f64::from(k), 0.0), at(5.0 - 0.2 * f64::from(k), 0.14), cfg.pick(0.24, 0.28), 0.14), 0.12);
    }
    let mut ops = Vec::new();
    for (a, z, r) in [(200.0f64, 5.6, 1.3), (188.0, 7.5, 1.0), (214.0, 8.9, 0.75), (120.0, 11.5, 1.3), (108.0, 13.3, 1.0)] {
        let o = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        if let Some(p) = f.surface_point(above(-7.35, 1.85, z), o, 5.0) {
            bracket(cfg, p - o * 0.15, o, r, &mut ops);
        }
    }
    f.apply_ops(&ops);
}

/// Frond of fern from p, bending over along o.
fn frond(cfg: &Cfg, f: &mut Field, p: V3, o: V3, len: f64, rise: f64) {
    let at = |t: f64| p + o * len * t + UP * rise * (1.9 * t - 1.6 * t * t);
    let r = cfg.r_feature(0.36);
    f.add(tapered(&[at(0.0), at(0.33), at(0.66), at(1.0)], &[r * 1.2, r, r, cfg.tip(0.3)], 6), 0.05);
    let n = cfg.choose(6, 5);
    for k in 1..=n {
        let t = f64::from(k) / f64::from(n + 1);
        let (c, d) = (at(t), (at(t + 0.02) - at(t)).unit());
        let side = d.cross(UP).unit();
        let ln = len * 0.3 * (1.25 - t) * smoothstep(0.0, 0.2, t);
        for x in SIDES {
            let tip = c + side * x * ln + d * ln * 0.45 - UP * 0.12 * ln;
            f.add(FlatCone::new(c, tip, cfg.pick(0.42, 0.5), cfg.pick(0.3, 0.36), cfg.pick(0.64, 0.9), d).rounded(0.2), 0.04);
        }
    }
}

/// Forest floor.
fn ground(cfg: &Cfg, f: &mut Field) {
    let (_, _, r_top) = base_dims(DIAM);
    let n = Arc::new([Noise2::new(3.6, SEED + 1), Noise2::new(1.2, SEED + 2), Noise2::new(0.5, SEED + 3)]);
    let soil = move |p: V3| {
        let V3([x, y, z]) = p;
        let top = 0.4 + 0.24 * n[0].at(x, y) + 0.13 * n[1].at(x, y) + 0.06 * n[2].at(x, y);
        0.75 * (z - H - top * smoothstep(r_top, r_top - 0.9, x.hypot(y)))
    };
    f.add(Func(soil, above(-r_top, -r_top, -0.7), above(r_top, r_top, 2.0)), 0.3);
    let mut rng = Rng::new(SEED + 4);
    // fallen leaves
    for _ in 0..cfg.choose(46, 26) {
        let (a, r) = (rng.uniform(0.0, TAU), 11.0 * rng.unit().sqrt());
        let (x, y) = (r * a.cos(), r * a.sin());
        let Some(p) = f.surface_point(above(x, y, -0.3), UP, 1.6) else { continue };
        let b = rng.uniform(0.0, TAU);
        let up = v(rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25), 1.0);
        let len = rng.uniform(1.5, 2.3);
        let d = v(b.cos(), b.sin(), rng.uniform(0.0, 0.12));
        f.add(Leaf::new(p - d * len * 0.5 + UP * 0.14, d, up, len * 1.15, len * 0.34, cfg.pick(0.27, 0.42), rng.uniform(0.0, 0.3)), 0.03);
    }
    for (x, y, r) in [(9.6, 1.6, 0.9), (10.2, 3.2, 0.6), (0.4, -10.2, 0.6), (4.0, 9.6, 0.8), (-6.8, -8.4, 0.7)] {
        let c = Noise3::new(0.9, SEED + 7);
        f.add(Displace(Ellipsoid(above(x, y, 0.4), v(r, r * 0.8, r * 0.65), rot(8.0, 0.0, x * 40.0)), move |p| 0.12 * c.at(p), 0.2), 0.08);
    }
    // a dropped piece of comb, leaning on a root
    let [_, dropped] = Comb::both();
    f.add(dropped.slab(), 0.03);
    let l = dropped.l;
    honey(cfg, f, &[l.p(0.5, -0.5, -1.0), l.p(0.7, -0.9, -1.6), above(-2.2, -9.8, 0.65), above(-1.8, -10.2, 0.55)], 0.45, 0.75);
    for (x, y, a, len, rise) in [(-7.6, -4.4, 180.0f64, 2.6, 2.6), (-7.6, -4.4, -115.0, 3.1, 3.0), (-7.4, -4.4, -62.0, 3.2, 2.2), (6.2, 6.2, 18.0, 2.9, 2.8), (6.2, 6.2, 74.0, 3.1, 3.0), (6.0, 6.2, 130.0, 3.8, 2.6)] {
        frond(cfg, f, above(x, y, 0.3), v(a.to_radians().cos(), a.to_radians().sin(), 0.0), len, rise);
    }
    for (x, y, s, lean) in [(-1.8, 8.6, 1.4, 0.1), (-0.5, 9.4, 1.05, -0.2), (-2.8, 9.8, 0.85, -0.1), (10.4, -2.4, 1.0, -0.2), (10.0, -1.2, 0.8, 0.1)] {
        f.apply_ops(&mushroom(cfg, above(x, y, 0.35), v(lean, 0.05, 1.0), s));
    }
}

/// What the bear holds, the honey running off it, and the bees.
fn robbery(cfg: &Cfg, f: &mut Field, tongue: V3) {
    let [held, _] = Comb::both();
    f.add(held.slab(), 0.05);
    let l = held.l;
    let low = l.p(1.3, 0.0, -1.7);
    honey(cfg, f, &[low, low.lerp(tongue, 0.3), low.lerp(tongue, 0.65), tongue + UP * 0.1], 0.34, 0.5);
    for (x, len) in [(-1.2, 1.7), (-0.1, 2.6)] {
        let a = l.p(x, 0.0, -1.75);
        honey(cfg, f, &[a, a - UP * len * 0.35, a - UP * len * 0.7, a - UP * len], 0.34, 0.5);
    }
    // bees: (a point inside, the way out, the way the bee looks)
    let bees = [
        (above(0.3, 0.6, 17.4), v(0.35, 0.9, 0.8), v(-0.6, 0.0, 1.0)),
        (above(1.0, 1.0, 13.0), v(0.35, 1.0, 0.1), v(-0.3, 0.0, 1.0)),
        (above(1.4, 1.0, 9.6), v(-0.2, 1.0, 0.1), v(0.4, 0.0, 1.0)),
        (above(1.4, 0.8, 9.0), v(-0.35, -1.0, 0.1), v(-0.5, 0.0, 1.0)),
        (above(4.6, -0.4, 12.4), v(0.8, -0.3, 0.6), v(-0.5, 0.0, 0.6)),
        (above(-7.2, 1.8, 11.0), v(-0.35, -1.0, 0.0), v(0.5, 0.0, 1.0)),
        (above(-7.2, 1.8, 18.6), v(0.3, -1.0, 0.0), v(0.1, 0.0, -1.0)),
        (above(-7.2, 1.8, 17.4), v(-0.55, 0.9, 0.0), v(-0.4, 0.0, 1.0)),
        (above(-7.2, 1.8, 15.2), v(-1.0, -0.6, 0.0), v(0.5, -0.5, 0.2)),
        (above(-4.6, -7.6, 1.0), v(-0.4, 0.1, 1.0), v(1.0, -0.3, 0.0)),
        (above(6.8, -5.6, 6.4), v(0.3, 0.5, 1.0), v(-1.0, -0.2, 0.0)),
    ];
    // those on the heads would be lumps on an FDM print
    let heads = |c: V3| (c[2] > H + 16.5 && c[0] > 0.0) || c[0] > 6.0;
    for (c, o, d) in bees.into_iter().filter(|b| !cfg.fdm || !heads(b.0)) {
        if let Some(p) = f.surface_point(c, o.unit(), 7.0) {
            bee(cfg, f, p, o.unit(), d, cfg.pick(0.85, 0.95));
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let r = DIAM / 2.0;
    let mut f = Field::new(above(-r, -r, -0.7), above(r, r, 24.5), cfg.vox(cfg.pick(0.093, 0.1)));
    let mut scene = f.like();
    let mut young = f.like();
    let top = bear(cfg, &mut f);
    tree(cfg, &mut scene);
    ground(cfg, &mut scene);
    let tongue = cub(cfg, &mut young);
    scene.merge(&young);
    scene.merge(&f);
    robbery(cfg, &mut scene, tongue);
    trim(&mut scene, DIAM);
    scene.fill_voids();
    // hair-thin ridges go, thin parts grow to what the printer can hold
    open(&mut scene, cfg.pick(0.2, 0.34), 1.0, 0.06);
    thicken(&mut scene, cfg.pick(0.29, 0.47), cfg.pick(0.065, 0.1));
    Comb::both().iter().for_each(|c| scene.sub(c.cells(cfg), 0.04));
    trim(&mut scene, DIAM);
    scene.fill_voids();
    let mut built: Built = one_body(&[bevel_base(DIAM, cfg), scene.to_solid()?.simplify(0.008)])?.into();
    built.info.push(("top", top));
    Ok(built)
}
