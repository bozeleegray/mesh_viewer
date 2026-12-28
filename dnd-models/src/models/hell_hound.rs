//! Hell Hound, Medium, 25 mm base: it has caught a kobold with its bone, and pours fire down on the shield the kobold
//! holds over its head. The hound stands on a ledge of basalt columns, a snapped chain on its spiked collar.
//! The scene is laid out along Y with z = 0 at the base top and turned by `YAW` at the end; x > 0 is the left side.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::quadruped::{seg_ell, wolf_paw};
use crate::kits::sculpt::{bump, lerp, step, two_bone, vine, Disc};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 6614;
const YAW: f64 = -26.0;
/// Height of the ledge under the hound's paws.
const G: f64 = 4.4;

// ------------------------------------------------------------------ basalt
/// One column: center, height, and the walls it shares with its neighbours (normal, distance from the center).
struct Column {
    c: V3,
    top: f64,
    tilt: V3,
    walls: Vec<(V3, f64)>,
}

/// The ground: columns of basalt, five to seven sides each, low in front and a ledge at the back.
struct Basalt {
    cols: Vec<Column>,
    nz: Noise3,
}

impl Basalt {
    fn new() -> Basalt {
        let mut rng = Rng::new(SEED);
        let (dx, dy) = (3.1, 2.7);
        let mut at = Vec::new();
        for j in -7i32..=7 {
            for i in -7i32..=7 {
                let shift = if j.rem_euclid(2) == 1 { 0.5 } else { 0.0 };
                let (a, b) = (rng.uniform(-0.45, 0.45), rng.uniform(-0.45, 0.45));
                at.push(v((f64::from(i) + shift) * dx + a, f64::from(j) * dy + b + 0.4, 0.0));
            }
        }
        let cols = at
            .iter()
            .map(|&c| {
                let (j1, j2, j3) = (rng.uniform(-1.0, 1.0), rng.uniform(-1.0, 1.0), rng.uniform(-1.0, 1.0));
                let out = c[0].hypot(c[1]);
                let top = if c[1] < -3.9 || out > 9.65 {
                    0.35 + 0.22 * j1 + if c[1] > -3.0 { 0.35 } else { 0.0 }
                } else if c[0].abs() < 4.3 {
                    G + 0.08 * j1
                } else {
                    (G - 0.75 * (c[0].abs() - 3.0) + 0.7 * j1).max(0.8)
                };
                let walls = at
                    .iter()
                    .filter(|&&o| (o - c).len() > 1e-6 && (o - c).len() < 6.5)
                    .map(|&o| ((o - c).unit(), (o - c).len() / 2.0))
                    .collect();
                Column { c, top, tilt: v(0.05 * j2, 0.05 * j3, 0.0), walls }
            })
            .collect();
        Basalt { cols, nz: Noise3::new(1.3, SEED + 1) }
    }
    fn at(&self, p: V3) -> f64 {
        let mut best = 1e3f64;
        let n = 0.09 * self.nz.at(p);
        for c in &self.cols {
            let q = v(p[0] - c.c[0], p[1] - c.c[1], 0.0);
            if q.dot(q) > 12.0 {
                continue;
            }
            let side = c.walls.iter().map(|(n, d)| q.dot(*n) - d).fold(f64::NEG_INFINITY, f64::max);
            // the tops are worn into shallow dishes, their edges broken; joints cross the shafts
            let top = p[2] - c.top - q.dot(c.tilt) - 0.1 * (1.0 - step(0.0, 1.2, -side)) + 0.08;
            let edge = (side + top + 0.3) * 0.707;
            let joint = 0.13 * bump(((p[2] - c.top) / 1.55 + 0.45).fract().abs() - 0.5, 0.14) * step(-0.5, -0.9, p[2] - c.top);
            best = best.min(smax(smax(side - 0.04 + joint, top, 0.08), edge, 0.1) + n);
        }
        best
    }
}

// ------------------------------------------------------------------ fire
/// One lick of flame: it leaves `p` along `d`, bends to `to` and thins in an S to a point. A smaller lick splits off.
#[allow(clippy::too_many_arguments)]
fn lick(o: &mut Vec<Op>, p: V3, d: V3, to: V3, len: f64, r: f64, rng: &mut Rng, cfg: &Cfg) {
    let (d, to) = (d.unit(), to.unit());
    let side = d.cross(to + v(0.013, 0.021, 0.0)).unit();
    let s = if rng.uniform(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
    let sway = s * rng.uniform(0.1, 0.17) * len;
    let tongue = |o: &mut Vec<Op>, p: V3, d: V3, len: f64, r: f64, sway: f64, k: f64| {
        let n = 14;
        let mut q = p;
        let (mut pts, mut rs) = (Vec::new(), Vec::new());
        for i in 0..=n {
            let t = f64::from(i) / f64::from(n);
            let w = (1.9 * PI * t).sin() * (0.45 + 0.75 * t);
            pts.push(q + side * (sway * w));
            let full = lerp(r, 0.2, t.powf(0.9)) * (1.0 + 0.25 * bump(t - 0.2, 0.25));
            rs.push(full.max(if t < 0.93 { cfg.pick(0.37, 0.58) } else { cfg.pick(0.24, 0.52) }));
            q += (d * (1.0 - t) + to * (0.25 + 1.1 * t)).unit() * (len / f64::from(n));
        }
        o.push(add(Tube::new(&pts, &rs, true), k));
    };
    tongue(o, p, d, len, r, sway, 0.35 * r);
    if len > cfg.pick(3.6, 3.0) {
        let q = p + d * (0.2 * len) + side * (0.3 * sway);
        let b = (d + to * 0.3 - side * (0.8 * s)).unit();
        tongue(o, q, b, 0.55 * len, 0.7 * r, -0.6 * sway, 0.3 * r);
    }
}

// ------------------------------------------------------------------ the hound
struct Leg {
    j: [V3; 4],
    front: bool,
    side: f64,
}

fn legs() -> [Leg; 4] {
    let l = |j: [[f64; 3]; 4], front, side| Leg { j: j.map(|q| v(q[0] * side, q[1], G + q[2])), front, side };
    [
        l([[1.9, -1.1, 9.7], [3.0, 0.9, 6.3], [2.75, -1.0, 2.3], [2.85, -1.7, 0.75]], true, -1.0),
        l([[1.9, -1.4, 9.7], [3.1, 0.3, 6.2], [2.9, -2.0, 2.3], [3.05, -2.7, 0.75]], true, 1.0),
        l([[1.6, 6.9, 9.4], [2.8, 3.9, 6.3], [2.7, 7.9, 3.9], [2.8, 7.0, 0.75]], false, -1.0),
        l([[1.6, 7.2, 9.3], [2.8, 4.7, 5.9], [2.7, 9.1, 3.7], [2.8, 8.4, 0.75]], false, 1.0),
    ]
}

/// The head: x to its left, f forward, z up.
#[derive(Clone, Copy)]
struct Head {
    c: V3,
    r: M3,
    s: f64,
}

impl Head {
    fn p(&self, x: f64, f: f64, z: f64) -> V3 {
        self.c + self.r * v(x, -f, z) * self.s
    }
    fn d(&self, x: f64, f: f64, z: f64) -> V3 {
        (self.r * v(x, -f, z)).unit()
    }
    fn e(&self, q: [f64; 3], r: [f64; 3], turn: M3) -> Ellipsoid {
        Ellipsoid(self.p(q[0], q[1], q[2]), v(r[0], r[1], r[2]) * self.s, self.r * turn)
    }
    /// The frame of the lower jaw, dropped by `open` degrees.
    fn jaw(&self, open: f64) -> Head {
        let piv = self.p(0.0, 0.5, -0.8);
        let r = self.r * rot(open, 0.0, 0.0);
        Head { c: piv - r * v(0.0, -0.5, -0.8) * self.s, r, s: self.s }
    }
}

const HEAD: ([f64; 3], [f64; 3]) = ([0.0, -4.5, G + 12.7], [33.0, 5.0, -5.0]);
const GAPE: f64 = 36.0;

fn head() -> Head {
    Head { c: V3(HEAD.0), r: rot(HEAD.1[0], HEAD.1[1], HEAD.1[2]), s: 1.12 }
}

fn head_ops(cfg: &Cfg, o: &mut Vec<Op>, det: &mut Vec<Op>) {
    let h = head();
    let j = h.jaw(GAPE);
    let id = M3::ID;
    o.push(add(h.e([0.0, 0.0, 0.15], [1.6, 1.9, 1.4], id), 0.8));
    o.push(add(h.e([0.0, 2.3, 0.05], [1.02, 1.7, 0.78], rot(7.0, 0.0, 0.0)), 0.5));
    o.push(add(h.e([0.0, 3.9, -0.12], [0.88, 1.15, 0.64], id), 0.4));
    // lower jaw, wide at the chin
    o.push(add(j.e([0.0, 2.3, -1.3], [0.86, 2.0, 0.42], id), 0.35));
    o.push(add(j.e([0.0, 3.9, -1.25], [0.74, 0.75, 0.46], id), 0.3));
    for s in [-1.0, 1.0] {
        o.push(add(h.e([1.3 * s, 0.25, -0.35], [0.72, 1.3, 1.1], rot(18.0, 0.0, 8.0 * s)), 0.4)); // jaw muscle
        o.push(add(h.e([1.05 * s, 1.3, -0.1], [0.6, 0.75, 0.36], rot(0.0, 0.0, 20.0 * s)), 0.25)); // cheekbone
        o.push(add(h.e([0.6 * s, 3.45, -0.42], [0.42, 1.35, 0.42], rot(0.0, 0.0, 4.0 * s)), 0.2)); // flews
        o.push(add(vine(&[h.p(1.12 * s, 1.2, -0.55), h.p(1.25 * s, 1.3, -1.15), j.p(1.0 * s, 1.35, -1.1)], &[0.42, 0.3, 0.42]), 0.25)); // corner of the mouth
    }
    let gape = h.jaw(0.5 * GAPE);
    det.push(sub(gape.e([0.0, 3.5, -0.98], [0.6, 2.5, 0.4], id), 0.15));
    for s in [-1.0, 1.0] {
        // eye deep under an angry brow
        det.push(sub(h.e([0.86 * s, 1.8, 0.46], [0.52, 0.55, 0.42], rot(0.0, 24.0 * s, 0.0)), 0.12));
        det.push(add(Sphere(h.p(0.84 * s, 1.68, 0.44), 0.42 * h.s), 0.03));
        det.push(add(vine(&[h.p(0.22 * s, 2.2, 0.62), h.p(0.75 * s, 1.85, 0.98), h.p(1.3 * s, 1.15, 1.0), h.p(1.45 * s, 0.3, 0.75)], &[0.2, 0.32, 0.36, 0.3]), 0.22));
        det.push(sub(Sphere(h.p(0.95 * s, 2.08, 0.42), 0.16), 0.03));
        // nose and nostrils
        det.push(add(h.e([0.24 * s, 4.85, 0.18], [0.36, 0.38, 0.36], id), 0.12));
        det.push(sub(Cone(h.p(0.3 * s, 5.25, 0.16), h.p(0.52 * s, 4.98, 0.2), 0.13, 0.1), 0.05));
        // teeth: canines, then cheek teeth
        let t = |a: V3, b: V3, r: f64| add(Cone(a, b, cfg.r_feature(r), cfg.tip(0.27)), 0.1);
        det.push(t(h.p(0.62 * s, 4.25, -0.6), h.p(0.68 * s, 4.45, -1.75), 0.4));
        det.push(t(j.p(0.55 * s, 4.05, -1.0), j.p(0.62 * s, 4.15, -0.05), 0.38));
        for k in 0..3 {
            let f = 3.35 - 0.62 * f64::from(k);
            det.push(t(h.p(0.72 * s, f, -0.7), h.p(0.78 * s, f - 0.05, -1.22), 0.38));
            det.push(t(j.p(0.64 * s, f - 0.1, -1.05), j.p(0.68 * s, f - 0.1, -0.52), 0.38));
        }
        det.push(add(Cone(h.p(0.17 * s, 4.65, -0.6), h.p(0.17 * s, 4.75, -1.0), cfg.r_feature(0.36), cfg.tip(0.28)), 0.08));
        // the lip drawn up in folds
        for k in 0..3 {
            let f = 2.45 + 0.55 * f64::from(k);
            det.push(sub(vine(&[h.p(0.05 * s, f + 0.2, 0.86 - 0.13 * f64::from(k)), h.p(0.66 * s, f, 0.6 - 0.1 * f64::from(k)), h.p(1.0 * s, f - 0.4, 0.0)], &[0.12, 0.15, 0.08]), 0.1));
        }
        // ragged ears laid back
        let (a, b) = (h.p(1.15 * s, -0.55, 0.85), h.p(2.15 * s, -3.0, 1.5));
        let open = h.d(0.8 * s, 0.35, 0.5);
        let w = open.cross(b - a);
        let t = cfg.pick(0.9, 1.1);
        det.push(add(FlatCone::new(a, b, 0.85, cfg.r_feature(0.34), t, w).rounded(0.3), 0.3));
        det.push(sub(FlatCone::new(a.lerp(b, 0.12) + open * (0.55 * t), a.lerp(b, 0.72) + open * (0.55 * t), 0.5, 0.14, 0.62, w), 0.12));
        // horns
        let horn = [h.p(0.62 * s, 0.75, 1.15), h.p(0.98 * s, 0.2, 2.1), h.p(1.25 * s, -1.0, 2.75), h.p(1.15 * s, -2.3, 2.75)];
        det.push(add(vine(&horn, &[0.55, 0.48, 0.38, cfg.r_feature(0.2)]), 0.12));
        for q in spline(&horn, 5).into_iter().skip(2).step_by(2).take(4) {
            det.push(add(Ring(q, h.d(0.2 * s, -0.75, 0.55), 0.36, 0.13), 0.06));
        }
    }
}

const SPINE: [[f64; 3]; 6] = [[0.0, -3.0, 11.9], [0.0, -1.2, 12.1], [0.0, 1.4, 11.8], [0.0, 4.2, 12.0], [0.0, 6.9, 11.3], [0.0, 8.4, 10.3]];

fn spine() -> Vec<V3> {
    SPINE.iter().map(|q| v(q[0], q[1], G + q[2])).collect()
}

fn hound(cfg: &Cfg) -> (Vec<Op>, Vec<Op>) {
    let q = |x: f64, y: f64, z: f64| v(x, y, G + z);
    let id = M3::ID;
    let mut o = vec![
        add(Ellipsoid(q(0.0, 0.3, 9.4), v(2.45, 3.9, 3.0), rot(-8.0, 0.0, 0.0)), 0.0), // ribs
        add(Ellipsoid(q(0.0, -1.3, 8.5), v(1.8, 1.8, 2.3), id), 0.9),                  // brisket
        add(Ellipsoid(q(0.0, 4.3, 10.3), v(1.45, 2.7, 1.5), rot(4.0, 0.0, 0.0)), 1.0),  // loin, belly drawn up
        add(Ellipsoid(q(0.0, 7.0, 9.7), v(1.9, 2.0, 1.8), rot(-22.0, 0.0, 0.0)), 0.9),  // croup
    ];
    let mut det = Vec::new();
    let hc = head();
    o.push(add(limb(&[q(0.0, -0.4, 10.3), q(0.0, -2.4, 11.7), hc.p(0.0, -0.9, -0.1)], &[2.4, 1.95, 1.6], 6), 0.8));
    for l in legs() {
        let [a, b, c, d] = l.j;
        let s = l.side;
        if l.front {
            let f = v(0.0, -1.0, 0.0);
            o.push(add(Ellipsoid(a + v(-0.15 * s, 0.9, 0.7), v(0.95, 1.7, 2.5), rot(-30.0, 8.0 * s, 0.0)), 0.55)); // shoulder blade
            o.push(add(Ellipsoid(a + v(0.35 * s, -0.4, -0.9), v(1.05, 1.15, 1.6), rot(25.0, 0.0, 0.0)), 0.4)); // point of the shoulder
            o.push(add(Cone(a, b, 1.15, 0.85), 0.45));
            o.push(add(seg_ell(a, b, 0.6, v(0.85, 1.0, 1.7), v(0.15 * s, 0.75, 0.0), f), 0.35)); // triceps
            o.push(add(Sphere(b + v(0.0, 0.45, 0.1), 0.6), 0.2)); // elbow
            o.push(add(limb(&[b, b.lerp(c, 0.35), c], &[0.92, 0.88, 0.58], 5), 0.3));
            o.push(add(seg_ell(b, c, 0.28, v(0.72, 0.85, 1.5), v(0.2 * s, -0.2, 0.0), f), 0.25));
            o.push(add(limb(&[c, c.lerp(d, 0.5), d], &[0.64, 0.66, 0.9], 3), 0.2));
            o.push(add(Sphere(c + v(0.0, 0.3, 0.0), 0.42), 0.15));
        } else {
            let back = v(0.0, 1.0, 0.0);
            o.push(add(Ellipsoid(a.lerp(b, 0.42) + v(0.1 * s, 0.75, 0.1), v(1.2, 2.0, 2.7), rot(38.0, 0.0, 0.0)), 0.55)); // thigh
            o.push(add(Cone(a, b, 1.5, 1.0), 0.45));
            o.push(add(Sphere(b + v(0.05 * s, -0.3, 0.0), 0.72), 0.25)); // knee
            o.push(add(limb(&[b, b.lerp(c, 0.4), c], &[0.95, 0.82, 0.52], 5), 0.3));
            o.push(add(seg_ell(b, c, 0.3, v(0.75, 0.85, 1.4), v(0.1 * s, 0.35, 0.3), back), 0.25));
            o.push(add(Cone(b.lerp(c, 0.35) + back * 0.7 + UP * 0.3, c + back * 0.5 + UP * 0.2, 0.42, 0.32), 0.2)); // tendon
            o.push(add(Sphere(c + back * 0.42 + UP * 0.1, 0.42), 0.12)); // hock
            o.push(add(limb(&[c, c.lerp(d, 0.55), d], &[0.6, 0.64, 0.88], 4), 0.2));
        }
        let sole = v(d[0], d[1] - 0.3, G - 0.08);
        let (b, e) = wolf_paw(cfg, sole, v(0.18 * s, -1.0, 0.0).unit(), UP, 1.42, l.front, s, false);
        o.extend(b);
        det.extend(e);
    }
    // tail: up from the croup and forward over the back, on fire (`fire`)
    o.push(add(limb(&tail()[..4], &[1.0, 0.8, 0.68, 0.6], 6), 0.5));
    head_ops(cfg, &mut o, &mut det);
    (o, det)
}

fn tail() -> [V3; 6] {
    [v(0.0, 7.8, G + 10.6), v(0.1, 9.5, G + 11.0), v(0.4, 10.6, G + 12.7), v(0.9, 10.4, G + 14.8), v(1.1, 9.3, G + 16.9), v(0.3, 9.4, G + 20.4)]
}

/// Ribs, the knuckles of the spine, and hide split like cooling lava.
fn hide(f: &mut Field) {
    let (n1, n2, n3) = (Noise3::new(2.3, SEED + 11), Noise3::new(2.3, SEED + 12), Noise3::new(0.7, SEED + 13));
    let h = head();
    let sp = spline(&spine(), 8);
    f.ripple(0.6, |p| {
        let z = p[2] - G;
        // ribs: slanted ridges on the flank
        let t = p[1] + 0.32 * (z - 9.4);
        let on = step(-1.0, -0.2, t) * step(4.6, 3.6, t) * step(6.3, 7.4, z) * step(12.0, 11.0, z) * step(1.0, 1.7, p[0].abs());
        let rib = on * 0.2 * (TAU * t / 1.05).cos();
        // knuckles along the spine
        let near = sp.iter().map(|q| (*q - p).len()).fold(f64::INFINITY, f64::min);
        let knob = -0.12 * step(1.3, 0.5, p[0].abs()) * step(1.5, 0.6, near) * (TAU * p[1] / 1.3).cos();
        // cracks: where either noise crosses zero, on shoulders, haunches and neck
        let q = p + V3::splat(0.35 * n3.at(p));
        let line = n1.at(q).abs().min(n2.at(q).abs());
        let face = (p - h.p(0.0, 2.6, -0.4)).len();
        let keep = step(3.2, 4.4, face) * step(6.4, 7.6, z) * step(9.4, 8.2, p[1]) * (1.0 - 0.7 * on);
        rib + knob + 0.17 * keep * step(0.2, 0.0, line) + 0.03 * n3.at(p * 1.7)
    });
}

/// Iron collar with spikes and the chain it has snapped.
fn collar(cfg: &Cfg, o: &mut Vec<Op>) {
    let h = head();
    let a = v(0.0, -2.1, G + 11.5);
    let ax = (h.p(0.0, -0.9, -0.1) - a).unit();
    let c = a + ax * 0.75;
    let m = basis(ax, UP);
    let r = 2.4;
    o.push(add(Disc { a: c - ax * 0.55, b: c + ax * 0.55, ra: r, rb: r - 0.08, ease: 0.15 }, 0.03));
    for s in [-0.55, 0.55] {
        o.push(add(Ring(c + ax * s, ax, r - 0.08, 0.32), 0.04));
    }
    for k in 0..9 {
        let t = TAU * (f64::from(k) + 0.5) / 9.0;
        let d = m.0[0] * t.cos() + m.0[1] * t.sin();
        o.push(add(Cone(c + d * (r - 0.1), c + d * (r + 1.0), 0.52, cfg.tip(0.2)), 0.06));
    }
    // the chain: from a ring at the left of the throat down to the ledge, its last link broken open
    let from = c + v(0.86, -0.1, -0.5).perp(ax) * (r + 0.1);
    let path = spline(&[from, from + v(0.9, 0.0, -1.6), from + v(1.75, 0.4, -4.2), v(4.75, -0.6, G + 3.4), v(5.2, -0.4, G + 1.0), v(5.6, 0.6, G - 0.6), v(6.2, 2.0, G - 1.6)], 12);
    let mut run = vec![0.0];
    for w in path.windows(2) {
        run.push(run[run.len() - 1] + (w[1] - w[0]).len());
    }
    let pick = |s: f64| {
        let i = run.partition_point(|&x| x < s).clamp(1, path.len() - 1);
        path[i - 1].lerp(path[i], ((s - run[i - 1]) / (run[i] - run[i - 1])).clamp(0.0, 1.0))
    };
    let (wire, half, wide) = (cfg.pick(0.36, 0.56), 0.95, cfg.pick(0.52, 0.62));
    let step = 2.0 * half - 0.62;
    let n = (run[run.len() - 1] / step) as usize;
    for i in 0..n {
        let (p, q) = (pick(i as f64 * step), pick((i + 1) as f64 * step));
        let m = basis(q - p, v(0.3, 1.0, 0.2));
        let side = if i % 2 == 0 { m.0[0] } else { m.0[1] };
        let mid = (p + q) / 2.0;
        let round: Vec<V3> = (0..=16)
            .map(|k| TAU * f64::from(k) / 16.0)
            .map(|t| mid + m.0[2] * ((half - wide) * t.cos().signum() * step_in(t.cos()) + wide * t.cos()) + side * (wide * t.sin()))
            .collect();
        o.push(add(Tube::new(&round, &vec![wire; round.len()], false), 0.02));
    }
}

/// On FDM no rod, tooth or band is thinner than the printer can lay down.
fn stout(ops: &mut [Op], cfg: &Cfg) {
    if cfg.fdm {
        ops.iter_mut().filter(|o| !o.cut).for_each(|o| o.prim.thicken(0.54));
    }
}

fn step_in(c: f64) -> f64 {
    step(0.0, 0.25, c.abs())
}

// ------------------------------------------------------------------ the kobold
struct Shield {
    c: V3,
    m: M3,
    r: f64,
}

fn shield() -> Shield {
    Shield { c: v(0.0, -6.9, 7.3), m: basis(v(0.1, 0.12, 1.0), v(0.0, 1.0, 0.0)), r: 4.0 }
}

impl Shield {
    fn p(&self, x: f64, y: f64, z: f64) -> V3 {
        self.c + self.m * v(x, y, z)
    }
    fn ops(&self, cfg: &Cfg, o: &mut Vec<Op>) {
        let half = cfg.pick(0.36, 0.52);
        let (c, m, r) = (self.c, self.m, self.r);
        let nz = Noise3::new(0.9, SEED + 21);
        let boards = move |p: V3| {
            let q = m.inv(p - c);
            let d = q[0].hypot(q[1]);
            let bow = -0.03 * d * d;
            let u = (q[0] / 1.35 + 0.5).rem_euclid(1.0) - 0.5;
            let seam = 0.16 * step(0.07, 0.02, (0.5 - u.abs()) * 1.35 / 1.6);
            let grain = 0.05 * nz.at(v(q[0] * 2.6, q[1] * 0.35, 0.0));
            (((q[2] - bow).abs() - half + seam + grain) * 0.9).max(d - r)
        };
        let e = V3::splat(r + 1.0);
        o.push(add(Func(boards, c - e, c + e), 0.05));
        let rim = -0.03 * r * r;
        o.push(add(Ring(self.p(0.0, 0.0, rim), m.0[2], r, cfg.pick(0.42, 0.55)), 0.04));
        for k in 0..10 {
            let t = TAU * f64::from(k) / 10.0;
            o.push(add(Sphere(self.p((r - 0.05) * t.cos(), (r - 0.05) * t.sin(), rim - 0.36), 0.27), 0.03));
        }
        o.push(add(Cuboid(self.p(0.0, 0.6, -0.55), v(3.3, 0.45, 0.3), 0.1, m), 0.04)); // batten across the back
    }
}

fn kobold(cfg: &Cfg, o: &mut Vec<Op>, det: &mut Vec<Op>) {
    let id = M3::ID;
    let y0 = -7.0;
    let hip = v(0.0, y0 + 0.6, 1.5);
    let neck = v(0.0, y0 - 0.9, 4.0);
    o.push(add(Ellipsoid(hip, v(1.35, 1.2, 1.15), id), 0.4));
    o.push(add(Ellipsoid(hip.lerp(neck, 0.55), v(1.25, 1.1, 1.6), rot(28.0, 0.0, 0.0)), 0.5));
    o.push(add(Cone(hip.lerp(neck, 0.8), neck + v(0.0, -0.6, 0.0), 0.85, 0.7), 0.4));
    let sh = shield();
    for s in [-1.0, 1.0] {
        // squatting legs, knees by the ears
        let ankle = v(1.75 * s, y0 - 0.3, 0.95);
        let (knee, ankle) = two_bone(hip + v(0.8 * s, -0.1, 0.0), ankle, 2.1, 2.1, v(0.75 * s, -0.9, 0.9));
        o.push(add(limb(&[hip + v(0.8 * s, 0.0, 0.0), knee], &[0.92, 0.62], 3), 0.35));
        o.push(add(limb(&[knee, ankle], &[0.58, cfg.r_haft(0.42)], 3), 0.15));
        for t in [-0.45, 0.0, 0.45] {
            let a = v(ankle[0] + 0.5 * t, ankle[1] - 0.3, 0.62);
            let d = v(0.25 * s + t, -1.0, 0.0).unit();
            o.push(add(limb(&[ankle, a, a + d * 0.85 - UP * 0.1], &[0.45, 0.38, cfg.r_feature(0.3)], 3), 0.1));
            det.push(add(Cone(a + d * 0.8, a + d * 1.3 - UP * 0.22, cfg.r_feature(0.24), cfg.tip(0.12)), 0.04));
        }
        // arms braced against the shield
        let (a, hand) = (v(1.15 * s, y0 - 0.5, 3.75), sh.p(2.35 * s, -1.75, -0.95));
        let (el, _) = two_bone(a, hand, 2.0, 2.1, v(1.0 * s, -0.4, -0.7));
        o.push(add(limb(&[a, el], &[0.66, 0.5], 3), 0.3));
        o.push(add(limb(&[el, hand], &[0.52, cfg.r_haft(0.4)], 3), 0.12));
        o.push(add(Sphere(hand, 0.55), 0.12));
        for t in [-0.5, 0.0, 0.5] {
            let k = hand + sh.m * v(t, -0.55, 0.15);
            det.push(add(limb(&[hand + sh.m * v(0.6 * t, 0.0, 0.0), k, k + sh.m * v(0.1 * t, -0.35, 0.5)], &[0.3, 0.3, cfg.r_feature(0.24)], 3), 0.05));
        }
    }
    // head turned up and to the side, mouth wide open
    let h = Head { c: v(0.05, y0 - 2.0, 4.15), r: rot(-4.0, 6.0, 14.0), s: 0.92 };
    let j = h.jaw(26.0);
    o.push(add(h.e([0.0, 0.0, 0.1], [1.12, 1.25, 0.98], id), 0.3));
    o.push(add(h.e([0.0, 1.35, -0.1], [0.72, 1.35, 0.5], id), 0.3));
    o.push(add(j.e([0.0, 1.2, -0.75], [0.68, 1.3, 0.52], id), 0.15));
    det.push(add(Sphere(h.p(0.0, 2.3, -0.05), 0.42), 0.15));
    det.push(add(Sphere(j.p(0.0, 2.1, -0.72), 0.36), 0.15));
    det.push(sub(h.jaw(13.0).e([0.0, 1.75, -0.55], [0.42, 1.3, 0.16], id), 0.08));
    for s in [-1.0, 1.0] {
        det.push(add(Sphere(h.p(0.72 * s, 0.68, 0.42), 0.47), 0.05)); // eyes popping
        det.push(sub(Sphere(h.p(0.93 * s, 1.12, 0.47), 0.17), 0.04));
        det.push(add(Cone(h.p(0.45 * s, 0.75, 1.0), h.p(1.1 * s, 0.35, 0.86), 0.18, 0.2), 0.06));
        det.push(sub(Sphere(h.p(0.24 * s, 2.68, 0.1), 0.12), 0.03));
        det.push(add(vine(&[h.p(0.6 * s, -0.5, 0.75), h.p(0.95 * s, -1.25, 1.15), h.p(1.05 * s, -2.0, 1.15)], &[0.42, 0.34, cfg.r_feature(0.17)]), 0.1));
        det.push(add(Cone(h.p(0.95 * s, -0.4, -0.05), h.p(1.75 * s, -1.0, 0.05), 0.4, cfg.r_feature(0.2)), 0.1)); // ear frill
        for k in 0..3 {
            let f = 2.35 - 0.5 * f64::from(k);
            det.push(add(Cone(h.p(0.42 * s, f, -0.38), h.p(0.44 * s, f, -0.72), cfg.pick(0.31, 0.32), cfg.pick(0.24, 0.25)), 0.03));
        }
    }
    // tail out from under the shield, wound round to the left
    let t = [hip + v(0.0, 0.7, -0.3), v(1.9, y0 + 2.0, 1.1), v(4.2, y0 + 1.5, 1.0), v(5.6, y0 - 0.4, 0.95), v(5.5, y0 - 2.0, 1.15), v(4.5, y0 - 2.5, 1.7)];
    o.push(add(vine(&t, &[0.95, 0.8, 0.62, 0.5, 0.45, cfg.r_feature(0.36)]), 0.3));
    // the hound's bone, dropped in front of it
    let (a, b) = (v(-5.6, y0 - 1.6, 1.0), v(-2.9, y0 + 1.2, 1.15));
    let d = (b - a).unit();
    let n = v(-d[1], d[0], 0.0);
    det.push(add(limb(&[a, a.lerp(b, 0.5), b], &[0.62, 0.46, 0.62], 4), 0.05));
    for (e, w) in [(a, -1.0), (b, 1.0)] {
        for s in [-1.0, 1.0] {
            det.push(add(Sphere(e + d * (0.25 * w) + n * (0.45 * s), 0.62), 0.12));
        }
    }
}

// ------------------------------------------------------------------ all the fire
fn fire(cfg: &Cfg, body: &Field) -> Vec<Op> {
    let mut o = Vec::new();
    let mut rng = Rng::new(SEED + 31);
    let h = head();
    // mane: from between the horns down the neck, over the withers, dying away along the back
    let mut crest = vec![h.p(0.0, 0.3, 1.0), h.p(0.0, -1.2, 1.0)];
    crest.extend(spine().into_iter().take(5));
    let line = spline(&crest, 6);
    let n = line.len();
    for (row, off, k) in [(0, 0.0, 1.0), (1, -0.95, 0.8), (2, 0.95, 0.8)] {
        let mut i = if row == 0 { 2 } else { 4 };
        while i < n - 2 {
            let t = i as f64 / (n - 1) as f64;
            let along = (line[(i + 1).min(n - 1)] - line[i - 1]).unit();
            let up = UP.perp(along);
            let from = line[i] - up * 0.6;
            let dir = (up + v(0.75 * off, 0.0, 0.0)).unit();
            if let Some(p) = body.surface_point(from, dir, 4.0) {
                let len = k * lerp(7.4, 4.0, step(0.15, 0.95, t)) * rng.uniform(0.85, 1.15) * step(-0.25, 0.2, t);
                let r = k * lerp(1.15, 0.85, t);
                lick(&mut o, p - dir * 0.35, dir + along * 0.35, v(0.25 * off, 0.75, 0.65), len, r, &mut rng, cfg);
            }
            i += if row == 0 { 4 } else { 5 };
        }
    }
    // tail: one tall flame with strands twisting up round it, and a lick to each side
    let t = tail();
    let line = spline(&t[2..], 8);
    let n = line.len() - 1;
    let fat = |u: f64| lerp(0.6, 0.26, u) + 0.95 * (PI * u.powf(0.75)).sin().max(0.0).powf(1.3);
    let rs: Vec<f64> = linspace(0.0, 1.0, n + 1).map(|u| fat(u).max(cfg.pick(0.26, 0.54))).collect();
    o.push(add(Tube::new(&line, &rs, true), 0.3));
    for k in 0..4 {
        let (pts, rs): (Vec<V3>, Vec<f64>) = (1..n)
            .map(|i| {
                let u = i as f64 / n as f64;
                let m = basis(line[i + 1] - line[i - 1], v(0.0, 1.0, 0.0));
                let a = TAU * f64::from(k) / 4.0 + 3.6 * u;
                (line[i] + (m.0[0] * a.cos() + m.0[1] * a.sin()) * (0.85 * fat(u)), cfg.pick(0.37, 0.52) * lerp(1.1, 0.95, u))
            })
            .unzip();
        o.push(add(Tube::new(&pts, &rs, true), 0.12));
    }
    lick(&mut o, line[5], v(-0.7, 0.4, 0.9), v(0.0, 0.1, 1.0), 3.0, 0.7, &mut rng, cfg);
    lick(&mut o, line[9], v(0.7, -0.5, 0.9), v(0.1, -0.1, 1.0), 3.4, 0.7, &mut rng, cfg);
    // the breath: a stream of twisted strands that widens to the shield
    let sh = shield();
    let mouth = h.jaw(0.5 * GAPE).p(0.0, 1.9, -0.95);
    let hit = sh.p(0.0, -0.5, 0.3);
    let m = basis(hit - mouth, v(0.0, 1.0, 0.0));
    let out = h.jaw(0.5 * GAPE).d(0.0, 1.0, 0.0);
    let core = spline(&[mouth, mouth + out * 2.3, mouth.lerp(hit, 0.62) + out * 0.7, hit], 3);
    let along = |t: f64| {
        let u = t * (core.len() - 1) as f64;
        let i = (u as usize).min(core.len() - 2);
        core[i].lerp(core[i + 1], u - i as f64)
    };
    let wide = |t: f64| 0.38 + 1.2 * t.powf(1.6) + 0.5 * step(0.75, 1.0, t);
    let rs: Vec<f64> = linspace(0.0, 1.0, core.len()).map(wide).collect();
    o.push(add(Tube::new(&core, &rs, true), 0.2));
    for k in 0..6 {
        let pts: Vec<V3> = linspace(0.12, 0.98, 10)
            .map(|t| {
                let a = TAU * f64::from(k) / 6.0 + 1.9 * t;
                along(t) + (m.0[0] * a.cos() + m.0[1] * a.sin()) * (0.92 * wide(t))
            })
            .collect();
        let rs: Vec<f64> = linspace(0.0, 1.0, 10).map(|t| cfg.r_feature(0.26 + 0.24 * t)).collect();
        o.push(add(Tube::new(&pts, &rs, false), 0.12));
    }
    // it bursts on the shield, runs to the rim and curls up from it
    let n = 11;
    for k in 0..n {
        let a = TAU * (f64::from(k) + rng.uniform(-0.2, 0.2)) / f64::from(n);
        let (y, x) = a.sin_cos();
        let reach = sh.r * rng.uniform(0.9, 1.08) * if y < -0.2 { 0.93 } else { 1.0 };
        let rise = rng.uniform(1.5, 2.9) * if y > 0.35 { 0.55 } else { 1.0 };
        let q = |r: f64, z: f64, turn: f64| sh.p(r * (a + turn).cos(), r * (a + turn).sin(), z);
        let r = rng.uniform(0.66, 0.85);
        let w = rng.uniform(-0.25, 0.25);
        let pts = [q(0.8, 0.5, 0.0), q(0.55 * reach, 0.25, 0.5 * w), q(0.93 * reach, 0.2, w), q(1.14 * reach, 0.35 * rise, 1.2 * w), q(1.1 * reach, 0.8 * rise, 1.6 * w), q(1.24 * reach, 1.2 * rise, 1.8 * w)];
        o.push(add(vine(&pts, &[0.9, r, 1.1 * r, 0.85 * r, cfg.pick(0.6, 0.8) * r, cfg.pick(0.22, 0.52)]), 0.3));
        if k % 2 == 0 {
            lick(&mut o, q(0.62 * reach, 0.2, 0.28), sh.m.0[2] * 0.8 + v(x, y, 0.0) * 0.7, UP + v(x, y, 0.0) * 0.1, rng.uniform(2.3, 3.2), 0.75, &mut rng, cfg);
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (r, h, r_top) = base_dims(DIAM);
    let vox = cfg.vox(0.1);
    let (lo, hi) = (v(-12.6, -12.6, -0.6), v(12.6, 12.6, 26.5));

    let (mut body, mut det) = hound(cfg);
    stout(&mut body, cfg);
    stout(&mut det, cfg);
    let mut f = Field::new(lo, hi, vox);
    f.apply_ops(&body);
    let flames = fire(cfg, &f);
    hide(&mut f);
    f.apply_ops(&det);
    let mut iron = Vec::new();
    collar(cfg, &mut iron);
    stout(&mut iron, cfg);
    f.apply_ops(&iron);

    let (mut o, mut late) = (Vec::new(), Vec::new());
    kobold(cfg, &mut o, &mut late);
    stout(&mut o, cfg);
    let mut k = Field::new(lo, v(12.6, 0.0, 10.0), vox);
    k.apply_ops(&o);
    let pebbles = Noise3::new(0.5, SEED + 22);
    k.ripple(0.4, |p| {
        let belly = step(0.9, 0.6, p[0].abs()) * step(-7.0, -7.5, p[1]) * step(3.6, 3.2, p[2]);
        0.07 * (1.0 - belly) * pebbles.at(p) + 0.09 * belly * (TAU * (p[2] + 0.3 * p[1]) / 0.62).cos()
    });
    shield().ops(cfg, &mut late);
    stout(&mut late, cfg);
    k.apply_ops(&late);

    let mut fl = Field::new(lo, hi, vox);
    fl.apply_ops(&flames);
    let nz = Noise3::new(1.1, SEED + 41);
    let sh = shield();
    fl.map(|p, d| {
        let q = sh.m.inv(p - sh.c);
        let (out, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        // on the shield it streams outward in ridges
        let near = step(2.6, 1.4, q[2]) * step(0.9, 2.0, out) * step(4.4, 3.4, out);
        let flow = 0.11 * near * (17.0 * a + 0.9 * out + 2.0 * nz.at(p)).sin();
        // and nothing of it comes through
        let under = if out < sh.r + 0.2 && q[2] > -3.0 { -q[2] - 0.03 * out * out } else { -1e3 };
        (d + if d.abs() < 0.4 { flow + 0.03 * nz.at(v(p[0], p[1], 0.5 * p[2])) } else { 0.0 }).max(under)
    });

    let rock = Basalt::new();
    let mut g = Field::new(lo, v(12.6, 12.6, G + 1.6), vox);
    g.map(|p, _| rock.at(p));

    let top = f.surface_point(v(0.0, -0.8, G + 10.0), UP, 5.0).map_or(0.0, |p| p[2]);
    let mut all = Vec::new();
    for (i, mut part) in [f, k, fl, g].into_iter().enumerate() {
        part.map(|p, d| {
            let rim = p[0].hypot(p[1]) - if i == 3 || p[2] < 0.9 { r_top - 0.15 } else { r - 0.2 };
            // the floor slopes off to the rim
            let slope = if i == 3 { (p[0].hypot(p[1]) - r_top - 0.05 + p[2].min(0.7)) * 0.707 } else { rim };
            d.max(-0.5 - p[2]).max(rim).max(slope)
        });
        part.fill_voids();
        all.push(part.to_solid()?.simplify(0.005));
    }
    let scene = Manifold::batch_union(&all).rotate(0.0, 0.0, YAW).translate(0.0, 0.0, h);
    let mut parts = scene.union(&bevel_base(DIAM, cfg)).decompose();
    parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    if let Some(p) = parts.iter().skip(1).find(|p| p.volume() > 0.05) {
        let b = p.bounding_box().ok_or("empty part")?;
        return Err(format!("loose part of {:.2} mm3 at {:?}..{:?}", p.volume(), b.min(), b.max()).into());
    }
    figure(parts.swap_remove(0), &[("height", top)])
}
