//! The owlbear (`detailed/owlbear.py`): contour feathers, the bear's limbs and the head of a great horned owl.
use crate::Cfg;
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::bones::bezier_tube;
use crate::kits::common::smoothstep;
use crate::kits::fur::{Cap, Coat};
use crate::kits::limbs::FlatCone;
use crate::kits::parts::{bez, paw_frame, surface_groove};
use crate::kits::place::{Local, frame};
use crate::kits::quadruped::seg_ell;
use crate::noise::Noise3;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Sphere, add, sub};
use std::f64::consts::PI;

/// Overlapping contour feathers carved into the surface, in staggered rows across the flow: each rises from its root,
/// tucked under the row above, to a rounded tip that laps over the row below.
pub struct FeatherFur {
    caps: Vec<Cap>,
    w: f64,
    l: f64,
    amp: f64,
    u: M3,
    row: Noise3,
    a: Noise3,
    b: Noise3,
}

impl FeatherFur {
    /// `caps`: where it applies; `flow`: from root to tip; width and length of a feather; `amp`: step between rows.
    pub fn new(caps: Vec<Cap>, flow: V3, width: f64, length: f64, amp: f64, seed: u64) -> FeatherFur {
        let [row, a, b] = [0, 17, 41].map(|k| Noise3::with_size(1.0, seed + k, 96));
        FeatherFur { caps, w: width, l: length, amp, u: frame(flow, UP), row, a, b }
    }
}

impl Coat for FeatherFur {
    fn caps(&self) -> &[Cap] {
        &self.caps
    }
    fn value(&self, p: V3) -> f64 {
        let [a, b, c] = self.u.inv(p).0;
        let (w, l) = (self.w, self.l);
        let t = c / l + 0.3 * self.row.at(v(a / (w * 3.0), b / (w * 3.0), c / (l * 4.0))); // rows wave gently
        let r = t.floor();
        let q = v(a / (w * 2.0), b / (w * 2.0), r * 0.37);
        let cell = |x: f64, n: &Noise3| (x / w + 0.5 * r.rem_euclid(2.0) + 0.18 * n.at(q)).rem_euclid(1.0) - 0.5;
        let u = (2.0 * cell(a, &self.a).hypot(cell(b, &self.b)) / 1.15).clamp(0.0, 1.0); // 0 on the rachis, 1 at the edge
        let tip = 0.95 - 0.7 * u * u;
        let along = t - r;
        let height = if along <= tip { (along / tip).clamp(0.0, 1.0).powf(0.75) } else { (1.0 - (along - tip) / 0.1).clamp(0.0, 1.0) };
        self.amp * (0.55 - height * (1.0 - 0.6 * smoothstep(0.62, 1.0, u))) // feathers part along their sides
    }
}

fn lerp(a: V3, b: V3, t: f64) -> V3 {
    a + (b - a) * t
}

/// Heavy bear forelimb. j: shoulder, elbow, wrist; `down`: the side its long fur hangs to.
pub fn foreleg(j: &[V3; 3], down: V3) -> Vec<Op> {
    let [sh, el, wr] = *j;
    let down = down.unit();
    let fore = (wr - el).unit();
    let normal = (el - sh).unit().cross(fore).unit(); // of the arm's plane
    let back = (el - sh - fore * (el - sh).dot(fore)).unit(); // away from the crook of the elbow
    vec![
        add(Cone(sh, el, 4.0, 3.3), 1.0),
        add(Cone(el, wr, 3.2, 2.35), 0.8),
        add(seg_ell(sh, el, 0.35, v(4.3, 4.4, 4.6), V3::default(), back), 1.2), // deltoid and triceps
        add(seg_ell(sh, el, 0.75, v(3.2, 3.5, 2.6), back * 0.9, back), 0.9),    // triceps over the elbow
        add(Sphere(el + back * 2.0, 1.7), 0.8),                                 // point of the elbow
        add(seg_ell(el, wr, 0.28, v(3.3, 3.5, 3.5), back * 0.4, back), 0.9),    // muscle belly of the forearm
        add(seg_ell(el, wr, 0.5, v(2.2, 2.4, 3.6), down * 1.7 + back * 0.5, down), 0.9), // hanging fur
        add(seg_ell(el, wr, 0.92, v(2.7, 2.2, 1.7), V3::default(), normal), 0.6), // broad wrist
    ]
}

/// Powerful bear hind leg. j: hip, knee, ankle; sx: 1 for the left one.
pub fn hindleg(j: &[V3; 3], sx: f64) -> Vec<Op> {
    let [hp, kn, an] = *j;
    let back = v(0.0, 1.0, 0.0);
    vec![
        add(Cone(hp, kn, 4.6, 3.4), 1.2),
        add(Cone(kn, an, 3.2, 2.0), 0.9),
        add(seg_ell(hp, kn, 0.42, v(4.0, 4.6, 5.8), v(sx * 0.4, 0.4, 0.0), -back), 1.4), // thigh
        add(Ellipsoid(hp + v(sx * 0.6, 2.2, -1.4), v(3.4, 3.5, 4.8), rot(-15.0, 0.0, 0.0)), 1.4), // hamstrings and rump
        add(Sphere(kn - back * 1.4 + UP * 0.3, 1.8), 0.8),                               // kneecap
        add(seg_ell(kn, an, 0.3, v(2.6, 2.8, 3.4), back * 1.1, back), 1.0),              // calf
        add(Cone(lerp(kn, an, 0.45) + back * 1.5, an + back - UP * 0.7, 1.3, 0.95), 0.6), // Achilles tendon
    ]
}

/// Bear forepaw with five short toes, long curved claws and pads. c: center; `toes`: their direction; `dorsal`: away
/// from the palm. Returns the ops of the body and those laid over its coat.
pub fn forepaw(cfg: &Cfg, c: V3, toes: V3, dorsal: V3, s: f64, spread: f64) -> (Vec<Op>, Vec<Op>) {
    let l = Local::new(c, paw_frame(toes, dorsal), s);
    let mut body = vec![add(l.ell([0.0, -0.1, 0.05], [2.35, 1.9, 1.05]), 0.0), add(l.ell([0.0, -1.6, 0.15], [2.0, 1.5, 1.15]), 0.6)];
    let mut det = Vec::new();
    for x in [-1.9f64, -0.95, 0.0, 0.95, 1.9] {
        let xs = x * spread;
        let y = 1.55 - 0.14 * x.abs().powf(1.6);
        body.push(add(l.ell([xs, y, 0.2], [0.74, 0.8, 0.7]), 0.4));
        let a = (x * 7.0 * spread).to_radians(); // claws fanned out, curving toward the palm
        let ln = 2.3 - 0.2 * x.abs();
        let claw = |t: f64, z: f64| l.p(xs + a.sin() * ln * t, y + 0.5 + a.cos() * ln * t, 0.4 + z);
        det.extend(bezier_tube(claw(0.0, 0.0), claw(0.7, 0.75), claw(0.95, -1.6), cfg.r_feature(0.55 * s), cfg.r_feature(0.15 * s), 10, 0.1));
        det.push(add(l.ell([xs * 0.97, y - 0.05, -0.5], [0.48, 0.5, 0.24]), 0.1)); // pad
    }
    det.push(add(l.ell([0.0, 0.15, -0.92], [2.0, 0.85, 0.2]), 0.4)); // metacarpal pad
    det.push(add(l.ell([0.0, -1.75, -0.92], [0.75, 0.5, 0.26]), 0.2)); // carpal pad
    for x in [-1.42, -0.48, 0.48, 1.42].map(|x| x * spread) {
        det.push(sub(l.cone([x, 1.05, 0.95], [x, 2.05, 0.6], 0.13, 0.13), 0.08)); // clefts between the toes
    }
    (body, det)
}

/// Long hind foot flat on the ground. `heel`: back of the sole; `fwd`: direction of the toes; `side`: 1 for the left one.
pub fn hindfoot(cfg: &Cfg, heel: V3, fwd: V3, side: f64, s: f64) -> (Vec<Op>, Vec<Op>) {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let sd = f.cross(UP);
    let l = Local::new(heel, M3([sd, f, UP]), s);
    let mut body = vec![
        add(l.ell([0.0, 3.6, 1.05], [2.1, 4.0, 1.25]), 0.5),
        add(l.ell([0.0, 1.0, 1.55], [1.85, 1.7, 1.6]), 0.7),
        add(l.ell([-side * 0.2, 4.0, 1.9], [1.7, 2.6, 1.15]), 0.7),
    ];
    let mut det = Vec::new();
    for x in [-1.75f64, -0.88, 0.0, 0.88, 1.75] {
        let y = 7.15 - 0.22 * x.abs().powf(1.5) - if x * side < -1.0 { 0.3 } else { 0.0 }; // inner toe set back
        body.push(add(l.ell([x * 1.05, y, 0.75], [0.62, 0.72, 0.68]), 0.35));
        let a = (x * 6.0).to_radians();
        let claw = |t: f64, z: f64| l.p(x * 1.05 + a.sin() * t, y + 0.55 + a.cos() * t, 0.85 + z);
        det.extend(bezier_tube(claw(0.0, 0.0), claw(0.7, 0.1), claw(1.05, -0.5), cfg.r_feature(0.42 * s), cfg.r_feature(0.24 * s), 6, 0.06));
    }
    (body, det)
}

/// Horn sheath along a curve, flattened from side to side: half width w and half depth h from base to tip.
fn sheath(cfg: &Cfg, curve: [V3; 3], n: usize, w: [f64; 2], h: [f64; 2], side: V3, k: f64) -> Vec<Op> {
    let at = |t: f64| bez(curve[0], curve[1], curve[2], t);
    let step = 1.0 / n as f64;
    let horn = |i: usize| {
        let (t0, t1) = (i as f64 * step, (i + 1) as f64 * step);
        let (a, b, t) = (at(t0), at(t1), 0.5 * (t0 + t1));
        let tg = (b - a).unit();
        let pp = tg.cross(side).unit();
        let rw = cfg.r_feature(w[0] + (w[1] - w[0]) * t);
        let rad = v(rw, cfg.r_feature(h[0] + (h[1] - h[0]) * t), 0.5 * (b - a).len() + 0.6 * rw);
        add(Ellipsoid((a + b) * 0.5, rad, M3([pp.cross(tg), pp, tg])), k)
    };
    (0..n).map(horn).collect()
}

/// Outward direction of the surface near p.
fn grad(f: &Field, p: V3) -> V3 {
    let e = f.h;
    let d = |q: V3| f.sample(p + q) - f.sample(p - q);
    let g = v(d(v(e, 0.0, 0.0)), d(v(0.0, e, 0.0)), d(v(0.0, 0.0, e)));
    if g.len() > 1e-9 { g.unit() } else { v(0.0, -1.0, 0.0) }
}

/// Head of a great horned owl in its frame: -Y forward, centered in the cranium.
pub struct Head(pub Local);

impl Head {
    /// Capsule of the face, where the coat fades out.
    pub fn quiet(&self) -> Cap {
        (self.0.p(0.0, -2.0, 0.0), self.0.p(0.0, -5.5, -1.5), 2.0)
    }

    /// The ops of the head's body, and the facial disc and beak laid over its coat.
    pub fn ops(&self, cfg: &Cfg) -> (Vec<Op>, Vec<Op>) {
        let (l, s) = (&self.0, self.0.s);
        let mut body = vec![
            add(l.ell([0.0, 0.5, 0.4], [4.8, 4.0, 3.9]), 0.0),
            add(l.ell([0.0, -1.5, -0.7], [4.7, 3.0, 3.7]), 1.2),  // flat face
            add(l.ell([0.0, 2.0, -2.6], [4.3, 3.6, 3.4]), 1.5),   // back of the head into the neck
            add(l.ell([0.0, -1.8, -3.6], [3.2, 2.6, 1.9]), 1.2), // chin and throat
        ];
        let sides = [-1.0, 1.0];
        body.extend(sides.map(|sx| add(l.ell([sx * 3.55, -0.8, -1.3], [1.6, 2.6, 2.8]), 0.9))); // cheeks behind the disc
        let mut det: Vec<Op> = sides.map(|sx| sub(l.sphere([sx * 2.0, -7.55, -0.5], 4.45), 0.6)).into(); // dishes of the disc
        det.push(add(l.ell([0.0, -3.75, 0.9], [0.85, 0.8, 1.7]), 0.5)); // ridge between them
        det.push(add(l.ell([0.0, -4.15, 0.1], [1.0, 0.85, 0.8]), 0.3)); // cere with its nostrils
        det.extend(sides.map(|sx| sub(l.ell([sx * 0.45, -4.85, 0.35], [0.16, 0.2, 0.12]), 0.04)));
        // beak: a hooked upper mandible, the lower one dropped
        let side = l.r * v(1.0, 0.0, 0.0);
        let upper = [l.p(0.0, -4.35, 0.15), l.p(0.0, -6.9, 0.1), l.p(0.0, -6.35, -3.05)];
        det.extend(sheath(cfg, upper, 14, [0.95 * s, 0.17 * s], [1.15 * s, 0.22 * s], side, 0.12 * s));
        det.push(add(l.ell([0.0, -5.0, -0.75], [0.82, 1.0, 0.95]), 0.25));
        let lower = [l.p(0.0, -3.9, -1.95), l.p(0.0, -5.1, -2.6), l.p(0.0, -5.15, -4.15)];
        det.extend(sheath(cfg, lower, 9, [0.78 * s, 0.22 * s], [0.6 * s, 0.22 * s], side, 0.1 * s));
        det.push(sub(l.ell_r([0.0, -4.7, -2.0], [0.55, 1.15, 0.55], rot(-20.0, 0.0, 0.0)), 0.08)); // gape and its corners
        det.extend(sides.map(|sx| sub(l.cone([sx * 0.75, -4.4, -1.55], [sx * 2.3, -3.25, -2.0], 0.24, 0.24), 0.12)));
        (body, det)
    }

    /// Relief of the finished face: grooves of the disc, deep-set eyes, scowling brow, rim, bristles and ear tufts.
    pub fn details(&self, cfg: &Cfg, f: &mut Field) {
        let (l, r, s) = (&self.0, self.0.r, self.0.s);
        let fwd = r * v(0.0, -1.0, 0.0);
        for sx in [-1.0, 1.0] {
            self.eye(cfg, f, sx);
        }
        for sx in [-1.0, 1.0] {
            // brow from the roots of the tufts down to the cere, overhanging the eye
            let pts = [l.p(sx * 0.45, -4.25, 0.95), l.p(sx * 1.6, -3.95, 1.75), l.p(sx * 2.75, -3.2, 2.35), l.p(sx * 3.6, -2.2, 2.85)];
            let rads = [0.45, 0.55, 0.55, 0.5].map(|r| r * s);
            for i in 0..3 {
                f.add(Cone(pts[i], pts[i + 1], rads[i], rads[i + 1]), 0.35);
            }
            f.add(l.ell_r([sx * 1.9, -3.55, 1.3], [1.45, 0.55, 0.42], rot(0.0, -sx * 24.0, 0.0)), 0.3);
            // short feathers laid along it
            let t = cfg.pick(0.6, 1.05);
            let along = (pts[3] - pts[0]).unit();
            for u in linspace(0.05, 0.9, 9) {
                let q = lerp(pts[0], pts[3], u);
                let n = grad(f, q);
                let Some(p) = f.surface_point(q - n * 1.5, n, 4.0) else {
                    continue;
                };
                let d = (along - n * along.dot(n)).unit();
                let (a, b) = (p - d * 0.45 * s - n * 0.25, p + d * 1.1 * s + n * 0.05);
                f.add(FlatCone::new(a, b, 0.5 * s, cfg.r_feature(0.2 * s), t, n.cross(d)).rounded(0.35 * t), 0.12);
            }
        }
        // bristles over the base of the beak
        let t = cfg.pick(0.55, 1.0);
        for sx in [-1.0, 0.0, 1.0] {
            let (a, b) = (l.p(sx * 0.55, -3.9, 0.9), l.p(sx * 0.75, -4.75, -0.1));
            let side = if sx == 0.0 { r * v(1.0, 0.0, 0.0) } else { fwd.cross(b - a).unit() };
            f.add(FlatCone::new(a, b, 0.45 * s, cfg.r_feature(0.15 * s), t, side).rounded(0.3 * t), 0.15);
        }
        self.rim(cfg, f);
        for sx in [-1.0, 1.0] {
            self.ear_tuft(cfg, f, sx);
        }
    }

    fn eye(&self, cfg: &Cfg, f: &mut Field, sx: f64) {
        let (l, r, s) = (&self.0, self.0.r, self.0.s);
        let ec = l.p(sx * 1.95, -3.0, 0.15);
        // feather grooves from the socket out to the rim, none under the brow
        let o = l.p(sx * 1.95, 0.5, 0.15);
        let n = if cfg.fdm { 16 } else { 30 };
        for j in 0..n {
            let a = 2.0 * PI * j as f64 / n as f64;
            if a.sin() > 0.55 {
                continue;
            }
            let rd = r * v(a.cos(), 0.0, a.sin());
            let to = |reach: f64| ec - o + rd * reach * s;
            surface_groove(f, o, to(2.05), to(3.5 + 0.25 * (j % 2) as f64), cfg.pick(0.11, 0.2), 0.07, 6, 0.0);
        }
        let ed = r * v(sx * 0.12, -1.0, 0.0).unit();
        f.sub(Sphere(ec + ed * 0.25 * s, 1.75 * s), 0.3); // socket
        f.add(Sphere(ec - ed * 0.55 * s, 1.55 * s), 0.06); // eyeball, its front below the socket's rim
        f.sub(Sphere(ec + ed * 1.55 * s, 0.62 * s), 0.06); // pupil
        let lid: Vec<V3> = linspace(200.0, 340.0, 7)
            .map(|a| a.to_radians())
            .map(|a| ec + (r * v(a.cos(), 0.0, a.sin())) * 1.65 * s + ed * 0.55 * s)
            .collect();
        let rl = cfg.r_feature(0.22 * s);
        lid.windows(2).for_each(|w| f.add(Cone(w[0], w[1], rl, rl), 0.12));
    }

    /// Heart-shaped ridge around the disc with two staggered rows of short feathers, their tips toward the disc.
    fn rim(&self, cfg: &Cfg, f: &mut Field) {
        let (l, s) = (&self.0, self.0.s);
        let mut pts = Vec::new();
        for i in 0..52 {
            let (sin, cos) = (2.0 * PI * i as f64 / 52.0).sin_cos();
            // notch at the top, where the brows meet over the beak
            let notch = if sin.abs() < 0.45 && cos > 0.0 { 1.2 * (1.0 - sin.abs() / 0.45) } else { 0.0 };
            let d = l.r * v(4.45 * sin, -3.0, 3.75 * cos - 0.75 - notch).unit();
            // the brow carries the rim over the top
            pts.extend(f.surface_point(l.c, d, 14.0).filter(|_| cos < 0.75));
        }
        for w in pts.windows(2).filter(|w| (w[0] - w[1]).len() < 2.0 * s) {
            f.add(Cone(w[0], w[1], 0.42 * s, 0.42 * s), 0.3);
        }
        let t = cfg.pick(0.7, 1.05);
        let center = l.p(0.0, -4.0, -0.5);
        for (i, &p) in pts.iter().enumerate() {
            let n = grad(f, p);
            let inward = center - p;
            let inward = (inward - n * inward.dot(n)).unit();
            let (ln, off) = if i % 2 == 0 { (1.35 * s, 0.0) } else { (0.95 * s, 0.35 * s) };
            let (a, b) = (p - inward * (0.4 * s + off) - n * 0.35, p + inward * (ln - off) - n * 0.1);
            f.add(FlatCone::new(a, b, 0.6 * s, cfg.r_feature(0.22 * s), t, n.cross(inward)).rounded(0.35 * t), 0.15);
        }
    }

    /// Three layers of curved feathers graded in length, rising up, out and back from the outer end of the brow.
    fn ear_tuft(&self, cfg: &Cfg, f: &mut Field, sx: f64) {
        let (l, r, s) = (&self.0, self.0.r, self.0.s);
        let t = cfg.pick(0.8, 1.12);
        let fwd = r * v(0.0, -1.0, 0.0);
        let root = l.p(sx * 3.25, -1.7, 3.1);
        f.add(l.ell([sx * 3.0, -1.3, 2.8], [1.3, 1.25, 0.9]), 0.6);
        for (dy, ln, fan) in [(0.55, 4.9, &[-0.5f64, 0.0, 0.5][..]), (0.0, 4.0, &[-0.55, 0.0, 0.55]), (-0.5, 2.9, &[-0.4, 0.4])] {
            for &u in fan {
                let a = (20.0 + 7.0 * u).to_radians();
                let ln = (ln - 0.55 * u.abs()) * s;
                let d = r * v(sx * a.sin(), 0.25 + 0.08 * dy, a.cos()).unit();
                let b0 = root + r * v(sx * 0.3 * u, 0.7 * dy, -0.2) * s;
                let mid = b0 + d * ln * 0.5;
                // the tip half sweeps back and out, the tips parting a little
                let bend = r * (v(sx * 0.25, 0.55, 0.0) * 0.6 + v(sx * 0.32 * u, 0.12 * dy, 0.0));
                let tip = mid + (d + bend).unit() * ln * 0.5;
                let side = fwd.cross(tip - b0);
                f.add(FlatCone::new(b0, mid, 0.72 * s, 0.6 * s, t, side).rounded(0.3 * t), 0.35);
                f.add(FlatCone::new(mid, tip, 0.6 * s, cfg.r_feature(0.14 * s), t, side).rounded(0.3 * t), 0.1);
                if !cfg.fdm && dy < 0.3 {
                    // groove down the front of the feather
                    let ax = (tip - b0).unit();
                    let out = (fwd - ax * fwd.dot(ax)).unit() * (t * 0.55);
                    f.sub(Cone(lerp(b0, mid, 0.5) + out, lerp(mid, tip, 0.6) + out, 0.09, 0.09), 0.04);
                }
            }
        }
    }
}
