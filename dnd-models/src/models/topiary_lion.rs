//! Topiary Lion, Large, 50 mm base: a lion clipped out of a box hedge tears itself loose from the rest of the hedge and
//! goes for the gardener. Its loins are still bare, twisted branches; mane, coat and tail are leaves, teeth and claws
//! are thorns, the eyes are berries. The gardener crawls away under its raised paw, his coat tail pinned by the other.
use crate::bases::{base_dims, one_body, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::foliage::{scatter, Leaf};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 50.0;
const SEED: u64 = 794;
/// The hedge block: center above the ground, half extents.
const HEDGE: (V3, V3) = (v(0.0, 12.6, 5.0), v(11.0, 6.3, 5.6));

/// Points of a Catmull-Rom curve through `p`, n per span.
fn smooth(p: &[V3], n: usize) -> Vec<V3> {
    let at = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    let mut out: Vec<V3> = (0..p.len() as isize - 1)
        .flat_map(|i| {
            let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            (0..n).map(move |k| {
                let t = k as f64 / n as f64;
                (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (t * t) + (b * 3.0 - a - c * 3.0 + d) * (t * t * t)) * 0.5
            })
        })
        .collect();
    out.extend(p.last());
    out
}

/// A frame: an origin and its axes.
#[derive(Clone, Copy)]
struct Frame(V3, M3);

impl Frame {
    /// y along `y`, z as close to `z` as possible.
    fn new(o: V3, y: V3, z: V3) -> Frame {
        let y = y.unit();
        let z = (z - y * z.dot(y)).unit();
        Frame(o, M3([y.cross(z), y, z]))
    }
    fn p(&self, x: f64, y: f64, z: f64) -> V3 {
        self.0 + self.1 * v(x, y, z)
    }
    fn d(&self, x: f64, y: f64, z: f64) -> V3 {
        self.1 * v(x, y, z)
    }
}

/// Limbs of the lion as (from, to, radius, radius), from the body outward: they give the leaves their direction.
type Bone = (V3, V3, f64, f64);

struct Lion {
    bones: Vec<Bone>,
    head: Frame,
    paws: [Frame; 2],
    waist: [V3; 3],
}

fn lion(g: f64) -> Lion {
    let q = |x: f64, y: f64, z: f64| v(x, y, g + z);
    let (loin, rib, chest, neck) = (q(0.0, 8.5, 14.5), q(0.0, 4.2, 18.6), q(0.0, -0.6, 20.4), q(-0.4, -4.2, 24.6));
    let planted = [q(4.6, -0.8, 18.6), q(7.8, 2.0, 10.8), q(8.4, -5.0, 3.9), q(8.6, -7.4, 1.7)];
    let raised = [q(-4.6, -0.8, 19.6), q(-10.4, -0.2, 18.4), q(-13.0, -6.2, 23.6), q(-12.9, -8.6, 24.6)];
    let mut bones = vec![(rib, chest, 5.3, 6.3), (chest, neck, 5.9, 4.8)];
    for l in [planted, raised] {
        bones.extend([(l[0], l[1], 4.1, 2.9), (l[1], l[2], 2.8, 2.1), (l[2], l[3], 2.1, 2.2)]);
    }
    Lion {
        bones,
        head: Frame::new(q(-0.8, -8.2, 27.0), v(-0.2, -0.9, -0.34), UP),
        paws: [Frame::new(planted[3], v(0.0, -1.0, -0.08), UP), Frame::new(raised[3], v(-0.05, -0.85, -0.5), v(0.0, -0.5, 0.85))],
        waist: [q(0.0, 13.0, 8.0), loin, rib],
    }
}

/// Paw with four toes and thorn claws; `spread` fans the toes.
fn paw(cfg: &Cfg, f: Frame, spread: f64) -> Vec<Op> {
    let mut ops = vec![add(Ellipsoid(f.p(0.0, 0.5, 0.0), v(2.35, 2.4, 1.6), f.1), 0.5)];
    for (i, a) in linspace(-1.0, 1.0, 4).enumerate() {
        let x = a * (1.65 + spread);
        let y = if i == 0 || i == 3 { 2.0 } else { 2.7 };
        let toe = f.p(x, y, -0.25);
        ops.push(add(Ellipsoid(toe, v(0.85, 1.25, 1.05), f.1), 0.18));
        let (b, e) = (f.p(x * 1.05, y + 1.0, 0.1), f.p(x * 1.2, y + 2.35, -0.35 - spread));
        ops.push(add(Tube::new(&[toe, b, e], &[0.6, cfg.r_feature(0.48), cfg.tip(0.2)], true), 0.08));
    }
    ops
}

/// The head: clipped planes, berries for eyes, thorns for teeth, a leaf for a tongue.
fn head(cfg: &Cfg, f: Frame) -> Vec<Op> {
    let m = f.1;
    let mut ops = vec![
        add(Ellipsoid(f.p(0.0, 0.0, 0.4), v(3.9, 4.2, 3.6), m), 0.6),
        add(Cuboid(f.p(0.0, 4.3, -0.1), v(2.3, 2.8, 1.45), 0.8, m), 0.7),
        add(Cone(f.p(0.0, 1.8, 2.5), f.p(0.0, 6.0, 1.35), 1.35, 1.0), 0.5),
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(f.p(s * 2.9, 1.4, -0.6), v(1.5, 2.3, 1.9), m), 0.5)); // cheek
        ops.push(add(Ellipsoid(f.p(s * 1.15, 5.7, -0.55), v(1.3, 1.6, 1.25), m), 0.25)); // whisker pad
        ops.push(sub(Sphere(f.p(s * 2.05, 4.0, 1.55), 1.05), 0.25));
        ops.push(add(Ellipsoid(f.p(s * 1.95, 3.6, 2.75), v(1.75, 0.75, 0.62), m * rot(0.0, 0.0, -s * 32.0) * rot(18.0, -s * 24.0, 0.0)), 0.3)); // brow
        for i in 0..3 {
            ops.push(sub(Sphere(f.p(s * (1.5 + 0.5 * i as f64), 6.9 - 0.55 * i as f64, -0.25 - 0.3 * (i % 2) as f64), 0.2), 0.05));
        }
    }
    for s in [-1.0, 1.0] {
        let e = Frame(f.p(s * 3.1, -0.3, 3.7), m * rot(-12.0, s * 38.0, 0.0));
        ops.push(add(Ellipsoid(e.0, v(1.65, 0.85, 1.75), e.1), 0.25)); // ear
        ops.push(sub(Ellipsoid(e.p(0.0, 0.85, 0.15), v(1.05, 0.7, 1.15), e.1), 0.12));
    }
    // gape: throat, then the lower jaw turned down
    ops.push(sub(Ellipsoid(f.p(0.0, 3.6, -2.7), v(1.75, 4.0, 1.35), m), 0.25));
    let j = Frame(f.p(0.0, 0.3, -2.3), m * rot(-40.0, 0.0, 0.0));
    ops.push(add(Cuboid(j.p(0.0, 3.2, -0.9), v(1.9, 3.6, 0.9), 0.75, j.1), 0.5));
    ops.push(sub(Ellipsoid(j.p(0.0, 3.4, 0.35), v(1.05, 2.6, 0.75), j.1), 0.15));
    ops.push(add(Ellipsoid(f.p(0.0, 7.0, 1.0), v(1.25, 0.75, 0.8), m), 0.12));
    for s in [-1.0, 1.0] {
        ops.push(sub(Sphere(f.p(s * 0.62, 7.6, 0.75), 0.3), 0.08));
        ops.push(add(Sphere(f.p(s * 2.0, 3.75, 1.55), 0.8), 0.0)); // berry
        ops.push(sub(Sphere(f.p(s * 2.1, 4.6, 1.5), 0.24), 0.05));
        let (r, t) = (cfg.r_feature(0.55), cfg.tip(0.2));
        ops.push(add(Cone(f.p(s * 1.3, 6.1, -1.2), f.p(s * 1.35, 6.35, -3.3), r, t), 0.08));
        ops.push(add(Cone(j.p(s * 1.15, 5.5, -0.3), j.p(s * 1.2, 5.6, 1.6), r, t), 0.08));
        for (x, y) in if cfg.fdm { vec![(1.45, 4.2)] } else { vec![(1.5, 4.7), (1.5, 3.7), (1.45, 2.7)] } {
            ops.push(add(Cone(f.p(s * x, y, -1.2), f.p(s * x, y + 0.1, -2.35), cfg.r_feature(0.4), cfg.tip(0.2)), 0.05));
            ops.push(add(Cone(j.p(s * x * 0.9, y - 0.3, -0.3), j.p(s * x * 0.9, y - 0.3, 0.7), cfg.r_feature(0.38), cfg.tip(0.2)), 0.05));
        }
    }
    let t = cfg.pick(0.36, 0.5);
    ops.push(add(Leaf::new(j.p(0.0, 0.6, 0.1), j.d(0.0, 1.0, 0.13), j.d(0.0, 0.0, 1.0), 6.6, 1.0, t, 0.8), 0.1));
    ops
}

/// Rings of long leaves round the neck, the outer ones over the shoulders and down the chest.
fn mane(cfg: &Cfg, f: Frame, rng: &mut Rng) -> Vec<Op> {
    let mut ops = Vec::new();
    let t = cfg.pick(0.42, 0.62);
    // from the back forward, so that the ring round the face lies on top: (back from the face, radius, leaves, length)
    for (k, (back, rad, n, len)) in [(-6.6, 4.9, 15, 7.4), (-4.7, 4.6, 16, 7.0), (-2.9, 4.0, 17, 6.2), (-1.0, 3.5, 17, 5.0)].into_iter().enumerate() {
        for i in 0..n {
            let a = TAU * (i as f64 + 0.5 * (k % 2) as f64 + rng.uniform(-0.12, 0.12)) / n as f64;
            let (c, s) = (a.cos(), a.sin());
            let low = (-s).max(0.0);
            let out = f.d(c, 0.0, s);
            let drop = 1.6 * low * -f64::min(back, -2.0) / 6.6;
            let at = f.p(c * rad * 0.9, back, s * rad * 0.9) + UP * -drop;
            let swept = f.d(0.0, -0.62 - 0.12 * (3 - k) as f64, 0.0);
            let dir = out + swept * (1.0 - 0.55 * low) + v(0.0, 0.0, -0.35 * c.abs());
            let up = f.d(0.0, 1.0, 0.0) + out * 0.55;
            let len = len * (1.0 + 0.18 * low) * rng.uniform(0.88, 1.1);
            ops.push(add(Leaf::new(at, dir, up, len, 0.235 * len, t, 0.16 * len), 0.08));
        }
    }
    // beard
    let j = Frame(f.p(0.0, 0.3, -2.3), f.1 * rot(-40.0, 0.0, 0.0));
    for (x, y) in [(-1.1, 3.6), (1.1, 3.6), (0.0, 4.8)] {
        ops.push(add(Leaf::new(j.p(x, y, -1.2), j.d(x * 0.25, -0.1, -1.0), j.d(0.0, 1.0, 0.0), 3.6, 0.95, t, 0.4), 0.1));
    }
    ops
}

/// The gardener, on hands and knees, looking up in terror; g: ground.
fn gardener(cfg: &Cfg, g: f64, pin: V3) -> Vec<Op> {
    let q = |x: f64, y: f64, z: f64| v(x, y, g + z);
    let (hip, sho) = (q(0.2, -14.0, 5.6), q(-6.4, -16.6, 7.9));
    let b = Frame::new(sho, sho - hip, UP); // x: its right, y: forward, z: up
    let hipf = Frame(hip, b.1);
    let r = |x: f64| cfg.r_feature(x);
    let mut ops = vec![
        add(Ellipsoid(hipf.p(0.0, 0.0, 0.0), v(2.35, 2.4, 2.2), b.1), 0.5),
        add(Tube::new(&[hip, (hip + sho) * 0.5 + UP * 0.7, sho], &[2.1, 2.05, 2.1], true), 0.6),
        add(Ellipsoid(b.p(0.0, -0.3, 0.0), v(3.1, 1.9, 1.8), b.1), 0.7),
    ];
    // legs: knees on the ground, boots trailing
    for (s, knee, heel) in [(1.0, q(-1.6, -11.0, 1.3), q(3.6, -11.6, 1.2)), (-1.0, q(-0.6, -18.0, 1.3), q(5.4, -17.0, 1.1))] {
        ops.push(add(Tube::new(&[hipf.p(s * 1.2, 0.0, -0.4), knee], &[1.65, 1.25], true), 0.3));
        ops.push(add(Tube::new(&[knee, heel], &[1.2, 0.95], true), 0.12));
        let d = (heel - knee).unit();
        ops.push(add(Ring(heel - d * 0.9, d, 0.95, 0.35), 0.06)); // boot top
        ops.push(add(Cone(heel, heel + d * 0.9 + UP * 0.1, 1.05, 0.95), 0.1));
        ops.push(add(Cone(heel + d * 0.8, heel + d * 1.3 - UP * 0.25, 0.95, 0.7), 0.1));
        for k in 0..2 {
            let c = knee + d * (1.2 + 1.1 * k as f64); // creases of the trousers
            ops.push(sub(Ring(c, (d + UP * 0.4).unit(), 1.28, 0.16), 0.12));
        }
    }
    // coat tail, stretched to the lion's paw
    let tail = [hipf.p(0.6, -0.6, 1.5), hipf.p(1.0, -3.4, 0.7), pin + v(-2.6, -1.2, 1.0), pin + v(0.0, 0.4, 0.1)];
    let side = v(0.35, -0.9, 0.0).unit();
    for w in linspace(-1.0, 1.0, 5) {
        let pts: Vec<V3> = tail.iter().enumerate().map(|(i, &p)| p + side * (w * [1.9, 1.7, 1.25, 1.4][i]) + UP * (0.22 * (w * 5.0 + i as f64).sin())).collect();
        ops.push(add(Tube::new(&pts, &[r(0.5); 4], true), 0.35));
    }
    // seat patch, shirt creases, belt, braces
    ops.push(add(Cuboid(hipf.p(-1.15, -2.0, 0.75), v(0.75, 0.55, 0.75), 0.2, b.1 * rot(-22.0, 0.0, 14.0)), 0.04));
    for (i, y) in [-0.9, 0.9, 2.4].into_iter().enumerate() {
        let c = hipf.p(0.0, 3.4 + y, 0.75);
        ops.push(sub(Ring(c, (b.1 .0[1] + b.1 .0[0] * (0.35 - 0.3 * i as f64) + UP * 0.25).unit(), 2.2, 0.2), 0.2));
    }
    let ax = b.1 .0[1];
    ops.push(add(Ring(hipf.p(0.0, 1.9, 0.35), ax, 2.0, 0.36), 0.05));
    for s in [-1.0, 1.0] {
        ops.push(add(Tube::new(&[hipf.p(s * 0.9, 1.6, 2.2), hipf.p(s * 0.95, 4.4, 2.65), b.p(s * 1.3, -0.4, 1.75)], &[r(0.36); 3], true), 0.05));
    }
    // left arm props him up, right arm reaches for the shears
    let hands = [q(-9.4, -19.8, 0.8), q(-13.4, -14.2, 0.9)];
    for (s, elbow, hand) in [(-1.0, q(-7.4, -20.6, 4.4), hands[0]), (1.0, q(-9.9, -12.8, 4.3), hands[1])] {
        let a = b.p(s * 2.6, -0.1, -0.1);
        ops.push(add(Tube::new(&[a, elbow], &[1.35, 1.1], true), 0.3));
        let u = (elbow - a).unit();
        for k in [0.45, 0.75] {
            ops.push(sub(Ring(a + (elbow - a) * k, (u + UP * 0.45).unit(), 1.34, 0.17), 0.14)); // sleeve creases
        }
        let d = (hand - elbow).unit();
        let cuff = elbow + d * 1.6;
        ops.push(add(Cone(elbow, cuff, 1.12, 1.18), 0.1)); // rolled sleeve
        ops.push(add(Ring(cuff, d, 0.85, 0.38), 0.05));
        ops.push(add(Tube::new(&[elbow, hand], &[0.95, 0.7], true), 0.05));
        ops.push(add(Ellipsoid(hand, v(0.95, 0.95, 0.6), M3::ID), 0.15));
        let flat = v(d[0], d[1], 0.0).unit();
        for k in linspace(-0.75, 0.75, 4) {
            let f = flat * k.cos() + v(-flat[1], flat[0], 0.0) * k.sin();
            ops.push(add(Cone(hand + f * 0.5, hand + f * 1.7 - UP * 0.35, r(0.34), r(0.3)), 0.06));
        }
    }
    // head, turned up and toward the viewer
    let h = Frame::new(b.p(0.1, 2.9, 2.0), v(-0.72, -0.66, 0.16), UP);
    let m = h.1;
    ops.push(add(Cone(sho, h.p(0.0, -0.6, -1.0), 1.25, 1.1), 0.3));
    ops.push(add(Ring(b.p(0.0, 1.1, 0.9), (h.0 - sho).unit(), 1.3, 0.45), 0.1)); // neckerchief
    ops.push(add(Ellipsoid(h.p(0.0, 0.0, 0.35), v(1.75, 2.05, 2.05), m), 0.2));
    ops.push(add(Ellipsoid(h.p(0.0, 0.7, -1.35), v(1.25, 1.35, 1.25), m), 0.35));
    ops.push(add(Cone(h.p(0.0, 1.8, 0.45), h.p(0.0, 2.45, -0.15), 0.38, 0.52), 0.12));
    ops.push(sub(Ellipsoid(h.p(0.0, 2.0, -1.5), v(0.62, 0.9, 0.72), m), 0.08)); // scream
    for s in [-1.0, 1.0] {
        ops.push(sub(Sphere(h.p(s * 0.72, 1.95, 0.55), 0.5), 0.1));
        ops.push(add(Sphere(h.p(s * 0.72, 1.62, 0.52), 0.48), 0.0));
        ops.push(add(Cone(h.p(s * 0.3, 1.95, 1.4), h.p(s * 1.2, 1.55, 1.15), r(0.3), r(0.3)), 0.06));
        ops.push(add(Tube::new(&[h.p(s * 0.1, 2.15, -0.6), h.p(s * 0.8, 1.95, -0.75), h.p(s * 1.5, 1.5, -1.25)], &[0.42, 0.42, r(0.3)], true), 0.05)); // moustache
        ops.push(add(Ellipsoid(h.p(s * 1.75, 0.1, 0.1), v(0.4, 0.55, 0.7), m), 0.08));
        for k in 0..4 {
            // a wreath of hair round a bald crown, on end
            let a = 0.15 + 0.5 * k as f64;
            let at = h.p(s * 1.55 * a.cos(), -0.2 - 1.75 * a.sin(), 0.55);
            ops.push(add(Cone(at, at + h.d(s * 0.95 * a.cos(), -0.95 * a.sin(), 0.65), 0.62, r(0.3)), 0.12));
        }
    }
    ops
}

/// Garden shears, open, lying at `f` with the points along y.
fn shears(cfg: &Cfg, f: Frame) -> Vec<Op> {
    let mut ops = Vec::new();
    for s in [-1.0, 1.0] {
        let a = (s * 17.0f64).to_radians();
        let k = Frame(f.p(0.0, 0.0, s * 0.18), f.1 * rot(0.0, 0.0, a.to_degrees()));
        let t = cfg.pick(0.4, 0.62);
        ops.push(add(Leaf::new(k.p(0.0, -0.8, 0.0), k.d(0.0, 1.0, 0.0), f.d(0.0, 0.0, 1.0), 8.2, 1.3, t, 0.0), 0.05));
        ops.push(add(Tube::new(&[k.p(0.0, 0.0, 0.0), k.p(s * 0.5, -1.6, 0.1), k.p(s * 0.5, -2.6, 0.1)], &[0.42, 0.42, 0.42].map(|x| cfg.r_feature(x)), true), 0.1));
        ops.push(add(Cone(k.p(s * 0.5, -2.6, 0.1), k.p(s * 0.5, -5.4, 0.1), 0.62, 0.72), 0.04)); // wooden grip
    }
    ops.push(add(Sphere(f.p(0.0, 0.0, 0.3), 0.62), 0.05));
    ops
}

/// Straw hat lying brim down, tilted.
fn hat(cfg: &Cfg, f: Frame) -> Vec<Op> {
    let m = f.1;
    let mut ops = vec![add(Ellipsoid(f.p(0.0, 0.0, 0.0), v(3.7, 3.4, cfg.pick(0.62, 0.8)), m), 0.0), add(Ellipsoid(f.p(0.0, 0.0, 0.6), v(1.95, 1.85, 1.85), m), 0.3)];
    for r in [2.6, 3.2] {
        ops.push(sub(Ring(f.p(0.0, 0.0, 0.55), m.0[2], r, 0.15), 0.08)); // plaits
    }
    for (z, r) in [(1.55, 1.75), (2.05, 1.4)] {
        ops.push(sub(Ring(f.p(0.0, 0.0, z), m.0[2], r, 0.16), 0.08));
    }
    ops.push(add(Ring(f.p(0.0, 0.0, 0.85), m.0[2], 1.88, 0.32), 0.05)); // band
    ops
}

/// Stone urn with a clipped ball of box; returns the parts and the ball.
fn urn(c: V3) -> (Vec<Op>, (V3, f64)) {
    let p = |z: f64| c + UP * z;
    let ops = vec![
        add(Cuboid(p(0.5), v(2.5, 2.5, 0.95), 0.15, M3::ID), 0.0),
        add(Cone(p(1.4), p(2.6), 1.5, 0.95), 0.2),
        add(Ring(p(2.5), UP, 0.95, 0.42), 0.08),
        add(Ellipsoid(p(5.0), v(2.85, 2.85, 2.4), M3::ID), 0.3),
        add(Ring(p(6.6), UP, 2.6, 0.55), 0.1),
        add(Ring(p(5.2), UP, 2.85, 0.3), 0.05),
    ];
    let mut all = ops;
    for i in 0..10 {
        let a = TAU * i as f64 / 10.0; // gadroons round the bowl
        let d = v(a.cos(), a.sin(), 0.0);
        all.push(add(Cone(p(3.1) + d * 1.4, p(4.7) + d * 2.65, 0.4, 0.5), 0.08));
    }
    (all, (p(9.4), 2.8))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let g = h + 0.35;
    let mut rng = Rng::new(SEED);
    let l = lion(g);
    let (hc, he) = (HEDGE.0 + UP * g, HEDGE.1);
    let mut trim: Vec<Op> = Vec::new(); // leaves and everything else that goes on top

    // The lion under its leaves.
    let mut core: Vec<Op> = l.bones.iter().map(|&(a, b, ra, rb)| add(Tube::new(&[a, b], &[ra, rb], true), 1.6)).collect();
    core.push(add(Ellipsoid(l.head.p(0.0, -4.4, -0.6), v(5.0, 4.0, 5.2), l.head.1), 1.0));
    core.push(add(Ellipsoid(v(0.0, -3.4, g + 18.2), v(4.4, 3.4, 5.0), M3::ID), 1.2)); // breast
    // hind legs and rump, still half in the hedge
    let hind = [Frame::new(v(-7.6, 4.2, g + 1.5), v(-0.15, -1.0, 0.0), UP), Frame::new(v(5.2, 3.6, g + 1.5), v(0.1, -1.0, 0.0), UP)];
    for (s, f) in [(-1.0, hind[0]), (1.0, hind[1])] {
        core.push(add(Ellipsoid(v(s * 9.4, 11.6, g + 6.4), v(3.4, 5.6, 4.9), rot(-18.0, 0.0, 0.0)), 1.0));
        core.push(add(Tube::new(&[v(f.0[0], 9.0, g + 2.6), f.0], &[2.4, 1.9], true), 1.0));
    }
    let coat = Field::from_ops(&core, cfg.vox(0.2), 1.0);

    // Coat: leaves lie along the limbs, pointing away from the body.
    let (waist, headf) = (l.waist, l.head);
    let bare = |p: V3| {
        let q = headf.1.inv(p - headf.0);
        let on_paw = l.paws.iter().chain(&hind).any(|f| f.1.inv(p - f.p(0.0, 1.6, -0.2)).zip(v(3.2, 3.4, 2.4), |a, b| a / b).len() < 1.0);
        let torn = p[1] > 8.3 + 0.6 * (2.1 * p[0]).sin() && p[2] > g + 10.2 && p[0].abs() < 8.0;
        q[1] > -1.6 && q[2] > -3.4 && q.len() < 8.5 || torn || on_paw || p[2] < g + 0.4
    };
    let t = cfg.pick(0.33, 0.58);
    let along = |p: V3| {
        l.bones
            .iter()
            .map(|&(a, b, ra, _)| {
                let d = b - a;
                let u = ((p - a).dot(d) / d.dot(d)).clamp(0.0, 1.0);
                ((p - a - d * u).len() / ra, d.unit())
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(-UP, |b| b.1)
    };
    for (p, n) in scatter(&coat, cfg.pick(1.05, 1.45), &mut rng, |p| !bare(p)) {
        let body = p[2] > g + 12.0 && p[0].abs() < 6.0;
        // on the trunk they sweep back and down, as a coat does
        let flow = if body || p[1] > 5.5 { v(0.0, 0.7, -0.75) } else { along(p) };
        let stray = v(rng.normal(0.0, 0.3), rng.normal(0.0, 0.3), rng.normal(0.0, 0.3));
        let d = flow + stray;
        let d = d - n * d.dot(n);
        if d.len() < 0.1 {
            continue;
        }
        let len = cfg.pick(1.9, 2.4) * rng.uniform(0.85, 1.2);
        trim.push(add(Leaf::new(p - n * 0.22, d.unit() + n * 0.34, n, len, 0.36 * len, t, 0.1 * len), 0.04));
    }
    trim.extend(mane(cfg, l.head, &mut rng));

    // The loins: bare branches twisted together, from the hedge into the ribs.
    for i in 0..7 {
        let a0 = TAU * i as f64 / 7.0;
        let n = 9;
        let pts: Vec<V3> = (0..n)
            .map(|k| {
                let u = k as f64 / (n - 1) as f64;
                let c = waist[0] * (1.0 - u).powi(2) + waist[1] * (2.0 * u * (1.0 - u)) + waist[2] * u * u;
                let a = a0 + 2.1 * u;
                let r = 3.1 + 1.5 * (2.0 * u - 0.9).powi(2);
                c + v(a.cos(), 0.0, 0.0) * r + v(0.0, 0.72, 0.69) * (a.sin() * r)
            })
            .collect();
        let rs: Vec<f64> = (0..n).map(|k| 1.25 - 0.3 * (PI * k as f64 / 8.0).sin()).collect();
        // snapped side shoot
        let k = 3 + i % 3;
        let d = (pts[k] - (waist[0] + waist[2]) * 0.5).unit() + (pts[k + 1] - pts[k]).unit() * 0.9;
        let e = pts[k] + d.unit() * rng.uniform(2.2, 3.4);
        trim.push(add(Tube::new(&pts, &rs, true), 0.12));
        trim.push(add(Cone(pts[k], e, 0.6, cfg.r_feature(0.42)), 0.15));
        if i % 2 == 0 {
            trim.push(add(Leaf::new(e - d.unit() * 0.4, d, UP, 2.2, 0.8, t, 0.3), 0.05));
        }
    }
    trim.push(add(Tube::new(&[waist[0], waist[1], waist[2]], &[2.6, 2.3, 2.8], true), 0.2)); // shut inside: no hollow

    // Tail: a bare stem with a clipped ball.
    let tail = [v(3.0, 15.5, g + 9.0), v(4.4, 17.6, g + 14.0), v(8.0, 18.4, g + 17.0), v(10.6, 17.2, g + 20.5), v(10.2, 15.8, g + 24.0)];
    let tail = smooth(&tail, 6);
    trim.push(add(Tube::new(&tail, &linspace(1.35, 0.9, tail.len()).collect::<Vec<_>>(), true), 0.2));
    let (urn_ops, ball) = urn(v(18.0, -0.6, g - 0.4));
    for (c, r) in [(tail[tail.len() - 1] + UP * 1.4, 2.9), ball] {
        let f = Field::from_ops(&[add(Sphere(c, r), 0.0)], cfg.vox(0.2), 0.8);
        trim.push(add(Sphere(c, r), 0.1));
        for (p, n) in scatter(&f, cfg.pick(0.85, 1.15), &mut rng, |_| true) {
            let d = n.cross(v(rng.normal(0.0, 1.0), rng.normal(0.0, 1.0), rng.normal(0.0, 1.0)).unit()).unit();
            let len = cfg.pick(1.95, 2.4);
            trim.push(add(Leaf::new(p - n * 0.16, d + n * 0.3, n, len, 0.36 * len, t, 0.15), 0.04));
        }
    }

    // Paws and head go on after the leaves, so that they stay clean.
    trim.extend(paw(cfg, l.paws[0], 0.25));
    trim.extend(paw(cfg, l.paws[1], 0.75));
    for f in hind {
        trim.extend(paw(cfg, f, 0.2));
    }
    let face = head(cfg, l.head);
    let f = Field::from_ops(&face, cfg.vox(0.2), 0.8);
    trim.extend(face);
    let open = |p: V3| {
        let q = headf.1.inv(p - headf.0);
        let eye = v(q[0].abs() - 2.0, q[1] - 4.0, q[2] - 1.7).len() < 1.75;
        let ear = v(q[0].abs() - 3.1, q[1] + 0.1, q[2] - 3.9).len() < 2.0;
        let muzzle = q[1] > 4.3 + 0.35 * q[2] || (q[0].abs() < 1.9 && q[2] < -0.8);
        !(eye || ear || muzzle || q[2] < -3.0)
    };
    for (p, n) in scatter(&f, cfg.pick(0.95, 1.4), &mut rng, open) {
        let q = headf.1.inv(p - headf.0);
        let d = headf.d(q[0].signum() * 0.35 * (q[0].abs() / 1.5).min(1.0), -0.8, 0.45) + v(rng.normal(0.0, 0.15), 0.0, rng.normal(0.0, 0.15));
        let len = cfg.pick(1.5, 2.0) * rng.uniform(0.9, 1.15);
        trim.push(add(Leaf::new(p - n * 0.24, (d - n * d.dot(n)).unit() + n * 0.26, n, len, 0.38 * len, t, 0.1), 0.04));
    }
    core.extend(trim);
    let vox = cfg.vox(0.115);
    let mut beast = Field::from_ops(&core, vox, 0.6);
    beast.fill_voids();

    // The hedge: leaves in every direction, then clipped flat a little above the block.
    let block = |grow: f64, r: f64| Cuboid(hc, he + V3::splat(grow), r, M3::ID);
    let mut hedge = vec![add(block(0.0, 0.6), 0.0)];
    let f = Field::from_ops(&hedge, cfg.vox(0.2), 0.8);
    for (p, n) in scatter(&f, cfg.pick(1.05, 1.45), &mut rng, |p| p[2] > g) {
        let d = n.cross(v(rng.normal(0.0, 1.0), rng.normal(0.0, 1.0), rng.normal(0.0, 1.0)).unit()).unit();
        let len = cfg.pick(1.8, 2.3) * rng.uniform(0.85, 1.15);
        hedge.push(add(Leaf::new(p - n * 0.25, d + n * cfg.pick(0.45, 0.25), n, len, 0.37 * len, t, 0.1), 0.04));
    }
    let mut hedge = Field::from_ops(&hedge, vox, 0.6);
    let clip = block(cfg.pick(0.55, 0.8), 0.3);
    use crate::sdf::Prim;
    hedge.map(|p, d| d.max(clip.at(p)));

    // Where the lion broke out: long shoots and leaves round the hole.
    let mut torn = Vec::new();
    for i in 0..15 {
        let a = TAU * (i as f64 + rng.uniform(-0.25, 0.25)) / 15.0;
        let o = v(a.cos() * 5.6, 11.6 + a.sin() * 4.3, g + 10.0);
        let d = v(a.cos() * 0.8, a.sin() * 0.7, rng.uniform(0.6, 1.0)).unit();
        let e = o + d * rng.uniform(2.2, 3.6);
        torn.push(add(Tube::new(&[o - d, e], &[0.62, cfg.r_feature(0.42)], true), 0.15));
        for s in [-1.0, 1.0] {
            torn.push(add(Leaf::new(o + d * 1.3, d + d.cross(UP).unit() * (s * 0.9), UP, 2.6, 0.9, t, 0.4), 0.06));
        }
        torn.push(add(Leaf::new(e - d * 0.5, d, UP, 2.4, 0.85, t, 0.3), 0.06));
    }

    // Ground: man, shears, hat, urn, ladder, clippings.
    let mut props = gardener(cfg, g, l.paws[0].0 + v(-0.4, -0.8, -1.2));
    let mut low = shears(cfg, Frame::new(v(-16.8, -9.4, g + 0.8), v(-0.1, 1.0, 0.08), UP));
    low.extend(hat(cfg, Frame::new(v(11.2, -16.4, g + 0.75), v(0.3, 1.0, 0.2), v(0.12, -0.18, 1.0))));
    low.extend(urn_ops);
    let foot = [v(-20.6, 7.4, g - 0.4), v(-19.4, 13.0, g - 0.4)];
    let top = [v(-10.9, 8.6, g + 17.6), v(-10.5, 12.2, g + 17.6)];
    for i in 0..2 {
        low.push(add(Cone(foot[i], top[i], 0.62, 0.55), 0.0));
    }
    for u in linspace(0.13, 0.93, 6) {
        let (a, b) = (foot[0] + (top[0] - foot[0]) * u, foot[1] + (top[1] - foot[1]) * u);
        let r = cfg.r_haft(0.45);
        low.push(add(Cone(a, b, r, r), 0.08));
    }
    let mut litter = 0;
    while litter < 46 {
        let (a, q) = (rng.uniform(0.0, TAU), 22.0 * rng.unit().sqrt());
        let p = v(q * a.cos(), q * a.sin(), g + 0.1);
        let len = rng.uniform(1.8, 2.7);
        let turn = rng.uniform(0.0, TAU);
        litter += 1;
        if p[1] > 5.0 && p[0].abs() < 12.0 {
            continue;
        }
        let d = v(turn.cos(), turn.sin(), rng.uniform(0.0, 0.2));
        low.push(add(Leaf::new(p, d, UP, len, 0.36 * len, cfg.pick(0.36, 0.62), 0.2), 0.05));
    }
    props.extend(low);

    let bark = Noise3::new(0.9, SEED);
    let mut solids = vec![textured_base(DIAM, Style::Flagstone, SEED, cfg)?];
    for mut f in [beast, hedge, Field::from_ops(&torn, vox, 0.6), Field::from_ops(&props, vox, 0.6)] {
        f.map(|p, d| (d + 0.02 * bark.at(p)).max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top + 0.4)));
        solids.push(f.to_solid()?.simplify(0.018));
    }
    Ok(one_body(&solids)?.into())
}
