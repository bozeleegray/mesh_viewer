//! Will-o'-Wisp, 25 mm base: a grinning skull of fire, its flames streaming up and back, its tail wound round the dead
//! snag that carries the print. The traveller it has lured off the boardwalk is sunk to the chest in the bog: one hand
//! claws at the broken planks, the other still reaches for the light. His hat floats away; a bone hand sticks out of
//! the mud on the other side.
use crate::bases::base_dims;
use crate::geom::{interp, linspace, rot, tangents, v, UP, V3};
use crate::kits::limbs::limb;
use crate::kits::person;
use crate::kits::sculpt::{bump, finish, ground, lerp, spline, step, two_bone, Disc, Local};
use crate::noise::Noise3;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SEED: u64 = 575;
/// The traveller where he sinks, the hat, and the foot of the snag (over the base top).
const MAN: V3 = v(-2.3, -3.6, 0.0);
const HAT: V3 = v(4.4, -7.0, 0.75);
const SNAG: V3 = v(3.4, 5.6, 0.0);

/// Tongue of flame along a curve: flat, widest near the root, ending in a point, with a crease on either side of its
/// middle.
struct Flame {
    line: Vec<V3>,
    /// Direction at each point.
    dirs: Vec<V3>,
    side: V3,
    wide: f64,
    thick: f64,
    tip: f64,
    crease: f64,
}

impl Flame {
    fn new(cfg: &Cfg, pts: &[V3], side: V3, wide: f64, thick: f64) -> Flame {
        let line = spline(pts, 13);
        Flame { dirs: tangents(&line), line, side, wide, thick: thick.max(cfg.pick(0.4, 0.6)), tip: cfg.pick(0.22, 0.5), crease: cfg.pick(0.17, 0.0) }
    }
    /// Half width and half thickness a fraction t of the way.
    fn size(&self, t: f64) -> (f64, f64) {
        let w = interp(t, &[0.0, 0.25, 0.5, 0.75, 1.0], &[0.5, 1.0, 0.85, 0.48, 0.0]);
        (self.tip + (self.wide - self.tip) * w, self.tip + (self.thick - self.tip) * (1.0 - t).powf(0.7))
    }
}

impl Prim for Flame {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.line.iter().fold((self.line[0], self.line[0]), |(l, h), &p| (l.min(p), h.max(p)));
        let r = V3::splat(self.wide.max(self.thick) + 0.1);
        (lo - r, hi + r)
    }
    fn at(&self, p: V3) -> f64 {
        let n = self.line.len() - 1;
        let foot = |i: usize| {
            let (a, d) = (self.line[i], self.line[i + 1] - self.line[i]);
            let t = ((p - a).dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let q = p - a - d * t;
            (q.dot(q), t, q)
        };
        // the least over all pieces, not the nearest piece alone: that would jump inside a tight bend
        let piece = |best: f64, i: usize| {
            let (l2, t, q) = foot(i);
            if l2 > (best + self.wide.max(self.thick)).max(0.0).powi(2) {
                return best;
            }
            // the axis turns evenly from joint to joint, so the faces show no steps
            let axis = self.dirs[i].lerp(self.dirs[i + 1], t).unit();
            let x = self.side.perp(axis);
            let (w, h) = self.size((i as f64 + t) / n as f64);
            let u = v(q.dot(x), q.dot(axis.cross(x)), q.dot(axis));
            let r = v(w, h, h);
            let k = u.zip(r, |a, b| a / b);
            let k0 = k.len();
            let d = k0 * (k0 - 1.0) / (k.zip(r, |a, b| a / b).len() + 1e-9);
            best.min(d + self.crease * bump(u[0].abs() / w - 0.45, 0.28) * step(0.7, 1.2, w))
        };
        let near = (0..n).map(|i| (foot(i).0, i)).fold((f64::INFINITY, 0), |a, b| if b.0 < a.0 { b } else { a }).1;
        (0..n).fold(piece(1e6, near), piece)
    }
}

/// The burning skull: slanted sockets with an ember in each, a jagged grin.
fn skull(cfg: &Cfg, l: &Local, o: &mut Vec<Op>) {
    o.push(add(l.ell([0.0, 0.3, 0.8], [3.2, 3.4, 3.2]), 0.3));
    o.push(add(l.ell([0.0, 1.5, -1.0], [2.5, 2.1, 2.4]), 0.8)); // the fire behind it, from which the tail runs
    o.push(add(l.ell([0.0, -0.9, -2.3], [2.35, 2.2, 2.0]), 0.8));
    o.push(add(l.ell([0.0, -2.0, -3.9], [0.95, 0.85, 0.75]), 0.6));
    for s in [-1.0, 1.0] {
        // cheekbone, running back to the temple; brow, low at the nose and flaring up into a point
        o.push(add(l.vine(&[[s * 1.0, -2.75, -1.15], [s * 2.0, -2.35, -0.95], [s * 2.75, -1.2, -0.35], [s * 3.0, 0.1, 0.4]], &[0.35, 0.62, 0.55, 0.4]), 0.55));
        o.push(add(l.vine(&[[s * 0.25, -3.25, 0.75], [s * 1.2, -3.2, 1.55], [s * 2.3, -2.5, 2.35], [s * 3.2, -1.7, 3.5]], &[0.5, 0.62, 0.5, 0.3]), 0.5));
    }
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell_r([s * 1.35, -3.15, 0.3], [1.3, 1.9, 0.92], rot(0.0, -s * 30.0, 0.0)), 0.15));
        o.push(add(l.sphere([s * 1.2, -1.5, 0.3], 0.46), 0.1));
        o.push(sub(l.ell_r([s * 0.33, -3.2, -0.95], [0.27, 0.8, 0.55], rot(0.0, s * 24.0, 0.0)), 0.1));
        // hollow of the cheek
        o.push(sub(l.ell([s * 2.7, -1.2, -2.3], [0.55, 1.1, 0.8]), 0.45));
    }
    let m = *l;
    let curve = |x: f64| -2.45 + 0.21 * x * x; // middle line of the grin, its corners up
    let gape = |x: f64| 1.05 * (1.0 - (x / 2.2).powi(2)).max(0.0).sqrt();
    let grin = move |p: V3| {
        let q = m.local(p);
        let hole = ((q[0] / 2.2).hypot((q[2] - curve(q[0])) / 1.05) - 1.0) * 0.9;
        hole.max(q[1] + 1.45)
    };
    o.push(sub(Func(grin, l.c - V3::splat(4.8), l.c + V3::splat(4.8)), 0.12));
    // fangs, those above between those below; their roots follow the jaw
    let front = |x: f64, z: f64| -(2.95 + 0.12 * z) + 0.3 * x * x;
    let tip = cfg.pick(0.2, 0.5);
    let (above, below): (&[f64], &[f64]) = cfg.choose((&[-1.5, -0.52, 0.52, 1.5], &[-1.03, 0.0, 1.03]), (&[-1.1, 0.0, 1.1], &[-0.55, 0.55]));
    for (row, up) in [(above, 1.0), (below, -1.0)] {
        for &x in row {
            let long = cfg.pick(1.2, 0.8);
            let (z0, z1) = (curve(x) + up * (gape(x) + 0.12), curve(x) + up * gape(x) * (1.0 - long));
            o.push(add(l.cone([x, front(x, z0) + 0.35, z0], [0.96 * x, front(x, z1) + 0.3, z1], cfg.pick(0.42, 0.6), tip), 0.05));
        }
    }
}

/// The flames round the skull, in two layers behind the face, and the licks on the brow.
fn mane(cfg: &Cfg, l: &Local, o: &mut Vec<Op>) {
    let mut tongue = |a: f64, y: f64, r: f64, len: f64, wide: f64, bend: f64, back: f64| {
        let (s, c) = a.to_radians().sin_cos();
        let root = l.p(r * s, y, 0.4 + r * c);
        let out = l.r * v(s, 0.0, c);
        let side = l.r * v(c, 0.0, -s);
        let rise = UP + v(0.42, back, 0.0); // it leans away from the traveller
        let at = |t: f64, w: f64| root + out * (len * 0.46 * t * (1.5 - 0.8 * t)) + rise * (len * 0.6 * t.powf(1.7)) + side * (bend * w);
        let pts = [root - out * 1.7, at(0.1, 0.0), at(0.36, 1.1), at(0.62, 0.3), at(0.84, -1.1), at(1.0, -0.5)];
        o.push(add(Flame::new(cfg, &pts, side, wide, 0.75), 0.3));
    };
    for (i, &(a, len)) in [(-138.0, 5.2), (-104.0, 7.4), (-68.0, 7.6), (-34.0, 9.0), (0.0, 11.0), (33.0, 9.6), (66.0, 7.2), (102.0, 7.8), (137.0, 5.0)].iter().enumerate() {
        tongue(a, 0.9, 2.7, len, if i % 2 == 0 { 1.65 } else { 1.25 }, if i % 2 == 0 { 0.8 } else { -0.8 }, 0.28);
    }
    for (i, &(a, len)) in [(-120.0, 7.0), (-84.0, 8.6), (-48.0, 9.8), (-15.0, 11.6), (17.0, 12.2), (50.0, 9.6), (84.0, 8.4), (120.0, 6.6)].iter().enumerate() {
        tongue(a, 2.4, 2.3, len, if i % 2 == 0 { 1.3 } else { 1.75 }, if i % 2 == 0 { -0.9 } else { 0.9 }, 0.62);
    }
    for &(a, len, b) in &[(-52.0, 4.2, 0.5), (-18.0, 5.0, -0.5), (18.0, 4.6, 0.5), (50.0, 4.4, -0.5)] {
        tongue(a, -0.8, 2.7, len, 0.95, b, 0.35);
    }
    // the back of the head: long licks one over the other
    for (x, z, len, b) in [(-1.6, 1.0, 6.5, 0.6), (1.6, 0.6, 7.0, -0.6), (0.0, -0.6, 7.5, 0.7)] {
        let r = l.p(x, 2.9, z);
        let pts = [r - UP, r + v(0.0, 0.9, 0.12 * len), r + v(b, 1.7, 0.42 * len), r + v(-0.3 * b, 2.4, 0.75 * len), r + v(-b, 3.2, len)];
        o.push(add(Flame::new(cfg, &pts, l.r.0[0], 1.3, 0.7), 0.3));
    }
}

/// Center line of the snag at a height over the base top, and its radius there.
fn trunk(z: f64) -> (V3, f64) {
    let t = z / 16.0;
    let x = interp(t, &[0.0, 0.3, 0.6, 1.0], &[SNAG[0], SNAG[0] + 0.3, 2.3, 1.7]);
    let y = interp(t, &[0.0, 0.3, 0.6, 1.0], &[SNAG[1], 5.3, 4.2, 2.7]);
    (v(x, y, z), interp(t, &[0.0, 0.08, 0.25, 0.6, 1.0], &[2.7, 2.0, 1.55, 1.3, 1.15]))
}

fn snag(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let nz = Noise3::new(1.7, SEED);
    let deep = cfg.pick(0.24, 0.14);
    let bark = move |p: V3| {
        let z = p[2] - h;
        // smooth the kinks of the line
        let (a, b) = (trunk((z - 1.0).clamp(0.0, 16.0)), trunk((z + 1.0).clamp(0.0, 16.0)));
        let (c, r) = (a.0.lerp(b.0, 0.5), 0.5 * (a.1 + b.1));
        let (x, y) = (p[0] - c[0], p[1] - c[1]);
        let f = y.atan2(x) + 0.13 * z + 0.35 * nz.at(p * 0.6);
        let ridge = deep * (1.0 - 2.0 * (0.15 + (3.5 * f).sin().powi(2)).sqrt()) - 0.6 * deep * (9.0 * f).sin();
        let splinter = 0.7 * (4.0 * f).sin() + 0.5 * (7.0 * f + 1.0).sin();
        smax((x.hypot(y) - r - ridge - 0.14 * nz.at(p)) * 0.8, z - 17.2 - splinter, 0.15)
    };
    o.push(add(Func(bark, v(-1.5, -0.5, h - 0.4), v(7.0, 9.0, h + 18.6)), 0.0)); // its splintered top is lost in the fire
    let (a, b) = (trunk(12.5).0 + UP * h, trunk(16.0).0 + v(-0.1, -0.5, h + 1.8));
    o.push(add(Cone(a, b, 1.35, 1.7), 0.5)); // fire fills the gaps between its top and the tail
    for (a, len, r) in [(-150.0, 5.2, 0.95), (-95.0, 4.2, 0.85), (-40.0, 4.8, 0.95), (25.0, 3.8, 0.8), (95.0, 3.8, 0.85), (160.0, 5.0, 0.9)] {
        let (s, c) = f64::to_radians(a).sin_cos();
        let (d, n) = (v(c, s, 0.0), v(-s, c, 0.0));
        let q = SNAG + UP * h;
        o.push(add(limb(&[q + d + UP * 2.0, q + d * 2.3 + UP * 0.95, q + d * (0.7 * len) + n * 0.6 + UP * 0.5, q + d * len - UP * 0.2], &[r, 0.85 * r, 0.7 * r, 0.45], 6), 0.5));
    }
    let (r0, r1) = (cfg.pick(0.8, 0.9), cfg.pick(0.32, 0.55));
    let mut branch = |pts: &[[f64; 3]], a: f64, b: f64| {
        let p: Vec<V3> = pts.iter().map(|q| V3(*q) + UP * h).collect();
        o.push(add(limb(&p, &[a, 0.5 * (a + b), b], 5), 0.35));
    };
    branch(&[[3.2, 4.8, 7.0], [5.6, 5.4, 8.8], [7.4, 5.0, 9.2], [8.8, 5.6, 11.6], [8.4, 5.4, 13.6]], r0, r1);
    branch(&[[7.4, 5.0, 9.2], [9.0, 4.0, 9.8], [10.2, 3.6, 11.4]], 0.55, r1);
    branch(&[[8.8, 5.6, 11.6], [9.9, 6.0, 12.6]], 0.45, r1);
    branch(&[[2.6, 4.6, 8.6], [0.4, 6.4, 9.8], [-1.8, 6.8, 9.6], [-3.6, 7.4, 11.6], [-3.4, 7.0, 13.8]], r0, r1);
    branch(&[[-1.8, 6.8, 9.6], [-3.6, 6.2, 9.2], [-5.0, 6.4, 10.2]], 0.55, r1);
    // a knothole
    o.push(sub(Ellipsoid(v(2.2, 3.4, h + 4.2), v(0.55, 0.8, 0.85), rot(0.0, 12.0, 0.0)), 0.25));
}

/// The tail: down from the back of the skull and round the snag, its end curling off.
fn tail(cfg: &Cfg, l: &Local, h: f64, o: &mut Vec<Op>) {
    for (a0, turns, low, w, start) in [(-70.0, 1.35, 5.4, 1.35, l.p(-0.2, 1.2, -0.6)), (110.0, 0.85, 9.0, 1.1, l.p(0.5, 2.0, -0.4))] {
        let mut pts = vec![start];
        let n = 15;
        for t in linspace(0.0, 1.0, n) {
            let z = lerp(14.0, low, t);
            let (c, r) = trunk(z);
            let a = f64::to_radians(a0) - TAU * turns * t;
            let r = r + 0.35 + 1.5 * step(0.86, 1.0, t);
            pts.push(c + v(r * a.cos(), r * a.sin(), h + 0.9 * step(0.86, 1.0, t)));
        }
        o.push(add(Flame::new(cfg, &pts, UP, w, 0.8), 0.45));
        // licks that peel off its upper edge
        for i in [3usize, 6, 9] {
            if i as f64 > 12.0 * turns {
                continue;
            }
            let (c, _) = trunk(pts[i][2] - h);
            let out = v(pts[i][0] - c[0], pts[i][1] - c[1], 0.0).unit();
            let along = (pts[i - 1] - pts[i]).unit();
            let q = pts[i];
            let p = [q, q + along * 0.8 + out * 0.5 + UP * 0.7, q + along * 1.2 + out * 1.0 + UP * 1.7, q + along * 0.8 + out * 1.5 + UP * 2.9];
            o.push(add(Flame::new(cfg, &p, along, 0.75, 0.5), 0.2));
        }
    }
}

/// The traveller, sunk to the chest.
fn traveller(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let l = Local::new(MAN + UP * h, rot(-8.0, 6.0, 42.0), 1.0);
    // coat over chest and shoulders, its skirt spread on the water
    o.push(add(l.ell([0.0, 0.0, 0.6], [2.95, 2.1, 3.3]), 0.1));
    o.push(add(l.ell([0.0, 0.3, 2.7], [3.3, 1.75, 1.35]), 0.7));
    // lapels, buttons, the strap of his pack and the pack itself
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 1.15, -1.55, 3.5], [s * 0.25, -2.15, 1.2], 0.42, 0.34), 0.08));
    }
    o.push(sub(l.cone([0.0, -2.3, 1.3], [0.0, -2.35, -0.4], 0.13, 0.13), 0.1));
    o.push(add(l.sphere([-0.5, -2.05, 0.9], 0.27), 0.03));
    for (a, b, c) in [([-2.6, -0.9, 2.3], [-1.9, -1.6, 1.4], [-1.0, -2.0, 0.9]), ([-2.7, -0.7, 1.4], [-2.1, -1.45, 0.5], [-1.4, -1.85, 0.1]), ([1.2, -1.95, 1.9], [0.9, -2.05, 1.2], [0.6, -2.1, 0.4]), ([-2.6, 1.0, 1.8], [-2.9, 0.3, 1.0], [-2.85, -0.3, 0.2])] {
        o.push(sub(l.vine(&[a, b, c], &[0.1, 0.26, 0.1]), 0.3)); // folds the wet coat is drawn into
    }
    o.push(add(l.vine(&[[2.2, 0.9, 4.0], [2.1, -0.8, 3.7], [1.75, -1.75, 2.2], [2.0, -1.8, 0.5]], &[0.38, 0.4]), 0.05));
    o.push(add(l.cuboid_r([0.2, 2.7, 1.7], [2.1, 1.35, 2.2], 0.7, rot(6.0, 0.0, 0.0)), 0.12));
    o.push(add(l.cuboid_r([0.2, 2.9, 3.35], [2.25, 1.5, 0.75], 0.45, rot(10.0, 0.0, 0.0)), 0.05));
    o.push(add(l.cone([-2.1, 2.7, 4.7], [2.5, 2.7, 4.7], 0.95, 0.95), 0.08)); // bedroll
    for x in [-1.1, 1.5] {
        o.push(add(Ring(l.p(x, 2.7, 4.7), l.dir(1.0, 0.0, 0.0), 0.95, 0.27), 0.04));
    }
    // neck in a scarf whose end hangs over the shoulder
    o.push(add(l.cone([0.0, 0.1, 3.4], [0.0, -0.3, 5.2], 1.1, 1.0), 0.2));
    let m = Ring(l.p(0.0, -0.1, 4.15), l.dir(0.0, -0.35, 1.0), 1.25, 0.55);
    o.push(add(m, 0.1));
    // head thrown back toward the light, mouth open
    let hd = Local::new(l.p(0.0, -0.55, 6.9), rot(-24.0, 8.0, 36.0), 0.88);
    o.extend(person::head(cfg, hd.c, hd.r, hd.s, 1.1));
    for i in 0..13 {
        // wet hair in locks from the crown
        let a = f64::to_radians(-128.0 + 256.0 * f64::from(i) / 12.0); // 0 at the back
        let (s, c) = a.sin_cos();
        let low = if a.abs() > 1.7 { 1.15 } else { -1.5 };
        let p = |f: f64, z: f64| [f * 1.95 * s, 0.35 + f * 2.3 * c, z];
        o.push(add(hd.vine(&[p(0.1, 2.35), p(0.72, 1.9), p(1.04, 0.5 * (low + 1.2)), p(1.1, low)], &[0.5, 0.52, cfg.pick(0.34, 0.5)]), 0.1));
    }
    // the arm that reaches for the light
    let mut arm = |sh: V3, el: V3, wr: V3| {
        o.push(add(Sphere(sh, 1.0), 0.8));
        o.push(add(Cone(sh, el, 1.08, 0.82), 0.4));
        let cuff = wr - (wr - el).unit() * 1.1;
        o.push(add(Cone(el, cuff, 0.84, 0.9), 0.2));
        o.push(add(Disc::new(cuff - (wr - el).unit() * 0.5, cuff + (wr - el).unit() * 0.25, 1.05, 1.15), 0.08));
        o.push(add(Cone(cuff, wr, 0.6, 0.52), 0.05));
        // folds of the sleeve
        for (t, a) in [(0.3, 0.5), (0.62, -0.4)] {
            let d = (el - sh).unit();
            o.push(add(Ring(sh.lerp(el, t), (d + UP.cross(d) * a).unit(), 0.92, 0.24), 0.18));
        }
        for (t, a) in [(0.2, -0.45), (0.5, 0.35)] {
            let d = (wr - el).unit();
            o.push(add(Ring(el.lerp(cuff, t), (d + v(0.3, 1.0, 0.0).cross(d) * a).unit(), 0.8, 0.22), 0.18));
        }
    };
    let (sl, sr) = (l.p(3.0, 0.1, 3.1), l.p(-3.0, 0.1, 2.8));
    let (el, wl) = two_bone(sl, v(1.5, -5.4, h + 9.9), 4.4, 4.7, v(0.7, -0.3, -0.6));
    let (er, wr) = two_bone(sr, v(-6.9, -6.3, h + 2.5), 3.3, 3.5, v(-0.5, -0.6, 0.8));
    arm(sl, el, wl);
    arm(sr, er, wr);
    let f = (v(0.1, -0.1, 1.0) + (wl - el).unit() * 0.5).unit();
    o.extend(person::open_hand(cfg, wl + f * 0.95, f, v(0.2, 1.0, 0.25), 1.1, 0.25, 0.75, true));
    let f = v(-0.85, -0.35, -0.15).unit();
    o.extend(person::open_hand(cfg, wr + f * 0.8 - UP * 0.1, f, v(0.0, 0.0, -1.0), 0.98, 0.55, 0.6, false));
}

/// The end of the boardwalk: planks across a sunken beam, one of them snapped.
fn boardwalk(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let m = rot(0.0, 0.0, 34.0); // x: along the planks, inward; y: across them
    let c = v(-7.9, -5.3, h + 1.15);
    let (thick, deep) = (cfg.pick(0.5, 0.65), cfg.pick(0.55, 0.3)); // of a plank, and of its broken edge
    for (y, x0, x1, tilt) in [(-4.6, -1.1, 1.6, 3.0), (-2.25, -2.1, 2.2, -2.0), (0.1, -2.3, 1.5, 4.0), (2.45, -1.9, 2.4, -3.0), (4.8, -0.9, 1.9, 2.0)] {
        let r = m * rot(tilt, 0.0, 0.7 * tilt);
        let q = c + m * v(0.5 * (x0 + x1), y, 0.02 * tilt);
        let half = 0.5 * (x1 - x0);
        let broken = y == 0.1;
        let plank = move |p: V3| {
            let u = r.inv(p - q);
            let grain = 0.07 * (6.5 * u[1] + 0.8 * (0.9 * u[0] + y).sin()).sin().abs();
            let end = if broken { deep * (5.0 * u[1]).sin() + 0.3 * deep * (11.0 * u[1]).sin() } else { 0.0 };
            smax(smax(u[1].abs() - 1.02, u[2].abs() - thick + grain, 0.12), (u[0] - half - end).max(-u[0] - half) * 0.7, 0.1)
        };
        let e = V3::splat(half + 1.2);
        o.push(add(Func(plank, q - e, q + e), 0.0));
        if !broken && !cfg.fdm {
            for y in [-0.45, 0.45] {
                o.push(add(Ellipsoid(q + r * v(half - 0.7, y, 0.5), v(0.24, 0.24, 0.17), r), 0.02)); // nails
            }
        }
    }
    // the beam under them and a mooring post with a rope
    o.push(add(Cuboid(c + m * v(0.4, 0.1, -0.85), v(0.6, 5.6, 0.55), 0.15, m), 0.0));
    let post = c + m * v(1.6, 6.4, 0.0);
    o.push(add(Disc::new(post - UP * 1.6, post + v(0.35, 0.2, 3.6), 0.85, 0.75), 0.05));
    for z in [1.7, 2.25] {
        o.push(add(Ring(post + v(0.2, 0.1, z), rot(8.0, 5.0, 0.0).0[2], 0.86, 0.33), 0.04));
    }
    o.push(add(limb(&[post + v(0.9, -0.5, 1.8), post + v(1.4, -0.9, 0.9), post + v(1.5, -1.2, -0.2), post + v(2.2, -1.2, -1.1)], &[0.36, 0.36], 5), 0.05));
}

/// The hand of an earlier victim, bare bone, clutching up out of the mud.
fn bones(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let c = v(8.3, -3.0, h);
    let m = rot(-6.0, -12.0, 25.0);
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    let r = cfg.pick(0.36, 0.55);
    for s in [-1.0, 1.0] {
        o.push(add(Cone(p(0.5 * s, 0.0, -0.5), p(0.4 * s, 0.0, 2.5), r + 0.08, r), 0.05));
    }
    o.push(add(Ellipsoid(p(0.0, 0.0, 2.95), v(0.95, 0.5, 0.6), m), 0.1));
    let (fingers, knuckle): (&[(f64, f64)], f64) = cfg.choose((&[(-0.93, 0.88), (-0.31, 1.0), (0.31, 1.05), (0.93, 0.9)], 1.22), (&[(-1.05, 0.9), (0.0, 1.05), (1.05, 0.95)], 1.08));
    for &(x, l) in fingers {
        let q = [p(0.6 * x, 0.0, 3.1), p(1.1 * x, 0.1, 4.4), p(1.5 * x, -0.35, 4.4 + 1.1 * l), p(1.55 * x, -1.15, 4.6 + 1.6 * l), p(1.45 * x, -1.75, 4.2 + 1.5 * l)];
        for w in q.windows(2) {
            o.push(add(Cone(w[0], w[1], r * 0.95, r * 0.85), 0.03));
            o.push(add(Sphere(w[0], r * knuckle), 0.06));
        }
    }
    let t = [p(-0.6, 0.0, 2.9), p(-1.6, -0.5, 3.6), p(-2.0, -1.2, 4.5), p(-1.8, -1.7, 5.2)];
    for w in t.windows(2) {
        o.push(add(Cone(w[0], w[1], r, r * 0.9), 0.03));
        o.push(add(Sphere(w[1], r * 1.15), 0.06));
    }
}

fn hat(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let l = Local::new(HAT + UP * h, rot(10.0, -9.0, 20.0), 1.0);
    let brim = move |p: V3| {
        let q = l.local(p);
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let z = 0.32 * (r / 2.7).powi(2) * (2.0 * a + 0.6).cos();
        smax((q[2] - z).abs() - 0.36, r - 2.75 - 0.12 * (3.0 * a).sin(), 0.25) * 0.85
    };
    o.push(add(Func(brim, l.c - V3::splat(3.4), l.c + V3::splat(3.4)), 0.0));
    o.push(add(l.disc([0.0, 0.0, 0.1], [0.0, 0.0, 1.95], 1.5, 1.2, 0.4), 0.12));
    o.push(sub(l.ell([0.0, 0.0, 2.15], [0.4, 1.3, 0.5]), 0.3)); // crease
    o.push(add(Ring(l.p(0.0, 0.0, 0.6), l.dir(0.0, 0.0, 1.0), 1.38, 0.28), 0.03)); // band
    let f = [l.p(-1.3, -0.5, 0.6), l.p(-1.6, 0.0, 1.3), l.p(-1.7, 0.8, 2.0), l.p(-1.6, 1.8, 2.3)];
    o.push(add(Flame::new(cfg, &f, l.dir(-0.2, -0.6, 1.0), 0.6, 0.36), 0.05)); // feather
}

fn marsh(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let r = |a: f64| cfg.r_haft(a);
    let mut stem = |x: f64, y: f64, dx: f64, dy: f64, z: f64, cat: bool| {
        let q = v(x, y, h - 0.2);
        let top = q + v(dx, dy, z);
        o.push(add(limb(&[q, q + v(0.2 * dx, 0.2 * dy, 0.5 * z), top], &[r(0.5), r(0.46), cfg.pick(0.36, 0.5)], 5), 0.12));
        if cat {
            let d = (top - q - v(0.2 * dx, 0.2 * dy, 0.5 * z)).unit();
            o.push(add(Cone(top - d * 0.4, top + d * 1.7, 0.78, 0.72), 0.1));
            o.push(add(Cone(top + d * 1.9, top + d * 3.2, cfg.pick(0.36, 0.5), cfg.pick(0.28, 0.5)), 0.08));
        }
    };
    for (x, y, dx, dy, z, cat) in [
        (-7.8, 6.0, -0.8, 0.3, 7.6, true),
        (-6.6, 7.2, 0.3, 0.8, 6.0, true),
        (-8.6, 4.8, -1.0, -0.6, 5.2, false),
        (9.6, 1.0, 0.9, -0.4, 6.4, true),
        (9.3, 2.4, 0.6, 0.6, 4.6, false),
    ] {
        stem(x, y, dx, dy, z, cat);
    }
    // blades of sedge at their feet and round the bone hand
    for (x, y, n, z) in [(-7.6, 6.1, 7, 4.4), (9.3, 1.4, 6, 3.6), (-2.6, 9.2, 5, 3.0), (8.7, -4.9, 4, 2.4)] {
        for i in 0..n {
            let a = TAU * f64::from(i) / f64::from(n) + x;
            let d = v(a.cos(), a.sin(), 0.0);
            let q = v(x, y, h - 0.2) + d * 0.3;
            let k = z * (0.75 + 0.25 * (2.4 * f64::from(i)).sin());
            let pts = [q, q + d * 0.25 + UP * (0.5 * k), q + d * 0.7 + UP * (0.85 * k), q + d * 1.3 + UP * (1.1 * k)];
            o.push(add(Flame { crease: 0.0, tip: cfg.pick(0.2, 0.5), ..Flame::new(cfg, &pts, d.cross(UP), 0.72, 0.45) }, 0.1));
        }
    }
    // lily pads
    for (x, y, k, a) in [(0.7, -9.3, 1.35, 0.6), (-0.4, 4.2, 1.4, 3.9), (-3.3, 5.4, 1.0, 5.2)] {
        let c = v(x, y, h + 0.35);
        let pad = move |p: V3| {
            let (q, f) = ((p - c)[0].hypot((p - c)[1]), (p[1] - c[1]).atan2(p[0] - c[0]));
            let gap = (f - a).sin().atan2((f - a).cos()).abs();
            let vein = 0.06 * (5.0 * f).cos().abs();
            smax((p[2] - c[2] - 0.12 * (q / k).powi(4)).abs() - 0.3 + vein, (q - k).max((0.3 - gap) * q), 0.12) * 0.85
        };
        let e = V3::splat(k + 0.6);
        o.push(add(Func(pad, c - e, c + e), 0.0));
    }
    for (x, y, k) in [(6.4, -0.6, 0.9), (-5.6, 9.0, 0.9), (6.8, 7.2, 0.9), (0.2, 9.8, 0.7), (-9.6, 2.6, 0.8)] {
        o.push(add(Ellipsoid(v(x, y, h + 0.3), v(1.25 * k, k, 0.8 * k), rot(8.0, 6.0, 60.0 * x)), 0.15));
    }
}

/// Height of the bog over the base top: rings on the water round the man and the hat, mud banks at the back.
fn bog(fdm: bool) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let nz = Noise3::new(2.2, SEED + 1);
    let deep = if fdm { 0.16 } else { 0.13 };
    move |x, y| {
        let n = nz.at(v(x, y, 0.0));
        let ring = |c: V3, r0: f64, reach: f64, wide: f64| {
            let r = (x - c[0]).hypot(y - c[1]) - r0;
            deep * (TAU * r / wide).cos() * step(reach, 0.35 * reach, r) * step(-0.6, 0.2, r)
        };
        let water = 0.2 + ring(MAN, 3.2, 6.5, 1.5) + ring(HAT, 2.6, 3.0, 1.2);
        let bank = step(-1.2, 1.2, 0.62 * y + 0.5 * x - 3.0 + 1.6 * n).max(step(-1.0, 1.0, y - 0.35 * x - 7.4 + 1.5 * n));
        let bank = bank.max(step(3.2, 1.6, (x - 8.3).hypot(y + 3.0) + 0.8 * n));
        lerp(water, 0.75 + 0.3 * n + 0.12 * nz.at(v(2.6 * x, 2.6 * y, 9.0)), bank)
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut o = vec![ground(h, r_top, 2.5, bog(cfg.fdm))];
    boardwalk(cfg, h, &mut o);
    marsh(cfg, h, &mut o);
    snag(cfg, h, &mut o);
    bones(cfg, h, &mut o);
    hat(cfg, h, &mut o);
    traveller(cfg, h, &mut o);
    let l = Local::new(v(1.0, -0.5, h + 19.6), rot(17.0, -6.0, -16.0), 1.0);
    tail(cfg, &l, h, &mut o);
    mane(cfg, &l, &mut o);
    skull(cfg, &l, &mut o);
    let solid = finish(cfg, DIAM, 0.11, cfg.pick(0.05, 0.1), &o)?;
    let top = solid.bounding_box().ok_or("empty figure")?.max()[2] - h;
    figure(solid, &[("height", top)])
}
