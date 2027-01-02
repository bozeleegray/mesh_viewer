//! People of the Forest Treetop Village and the Desert Oasis Town, for Rust figures (Treetop Sentinel, Council Speaker, Gate
//! Sentry, ...; no Python original): the frames of a body that stands or sits, arms with any sleeve that hold something or
//! are open, cloaks and hems of leaves, roots, and the animals that live there.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::arctic;
use crate::kits::city;
use crate::kits::common::leaf;
use crate::kits::foliage::Bark;
use crate::kits::folk::{curve, grip, hoop, interp, lock, mix, shell, two_bone, Gown, Local};
use crate::kits::rustic::Hold;
use crate::kits::steppe_folk::TURF;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op};
use crate::{union, Cfg};

pub type Cloth = Gown<fn(f64, f64) -> f64>;
/// What covers an arm from the shoulder over the elbow to the wrist.
pub type Sleeve = fn(&Cfg, [V3; 3]) -> Vec<Op>;

/// Cloth without folds.
pub fn smooth(_: f64, _: f64) -> f64 {
    0.0
}

/// Frames of a body in millimeters, z counted from the soles of someone who stands: hips at 9.4, shoulders at 15.2, the head
/// between its ears at 19.4. The trunk turns about the waist, and the head sits on the trunk.
#[derive(Clone, Copy)]
pub struct Body {
    pub stand: Local,
    pub trunk: Local,
    pub head: Local,
}

impl Body {
    /// c: between the soles; `stand`: turn of the whole body; `trunk` and `head`: turns against it. s: scale of the head.
    pub fn new(c: V3, stand: M3, trunk: M3, head: M3, s: f64) -> Body {
        let b = Local(c, stand, 1.0);
        let r = stand * trunk;
        let t = Local(b.p(0.0, 0.0, 9.5) - r * v(0.0, 0.0, 9.5), r, 1.0);
        Body { stand: b, trunk: t, head: Local(t.p(0.0, -0.4, 19.3), stand * head, s) }
    }
    /// Someone who sits: c is the middle of the pelvis.
    pub fn sitting(c: V3, turn: M3, trunk: M3, head: M3, s: f64) -> Body {
        Body::new(c - turn * v(0.0, 0.0, 9.3), turn, trunk, head, s)
    }
    /// s: -1 right, +1 left.
    pub fn shoulder(&self, s: f64) -> V3 {
        self.trunk.p(2.2 * s, 0.1, 15.2)
    }
    pub fn hip(&self, s: f64) -> V3 {
        self.stand.p(1.25 * s, 0.1, 9.3)
    }
    /// Leg in trousers and a soft boot, the foot at (x, y), its toes turned out by `out`.
    pub fn boot(&self, cfg: &Cfg, s: f64, (x, y): (f64, f64), out: f64) -> Vec<Op> {
        let fwd = self.stand.dir(s * out, -1.0, 0.0);
        let a = self.stand.p(x, y, city::sole(1.0));
        city::leg(cfg, self.hip(s), a, fwd, fwd, (4.4, 4.3), 1.0, true).0
    }
    /// Neck from the collar into the head.
    pub fn neck(&self, r: f64) -> Op {
        add(Cone(self.trunk.p(0.0, 0.15, 16.0), self.head.p(0.0, 0.45, -1.1), r * 1.06, r), 0.25)
    }
    /// Jerkin or bodice, `grow` wider than the body; `broad`: 1 for a man, 0.88 for a woman.
    pub fn jerkin(&self, broad: f64, grow: f64) -> Cloth {
        let row = |z: f64, x: f64, y: f64, ay: f64| [z, x * broad + grow, y + grow, 0.0, ay];
        let rows = vec![
            row(8.2, 2.45, 1.95, 0.1),
            row(10.6, 2.2, 1.7, 0.0),
            row(13.2, 2.55, 1.95, -0.1),
            row(15.0, 2.6, 1.6, 0.1),
            row(16.2, 1.8, 1.25, 0.2),
            row(17.0, 1.1, 1.05, 0.1),
        ];
        Gown { rows, folds: smooth, frame: self.trunk }
    }
}

/// Arm whose hand is closed round `hold`; bones of 4.1 and 3.9 mm. `pole`: where the elbow points. Returns the parts, the
/// elbow and the wrist.
pub fn holding(cfg: &Cfg, sh: V3, hold: Hold, pole: V3, sleeve: Sleeve) -> (Vec<Op>, V3, V3) {
    let axis = hold.axis.unit();
    let out = hold.out.perp(axis).unit();
    let (e, w) = two_bone(sh, hold.c + out * (hold.rh + 0.95), 4.1, 3.9, pole);
    let mut o = sleeve(cfg, [sh, e, w]);
    o.push(add(Cone(w, hold.c + out * (hold.rh + 0.4), 0.62, 0.58), 0.18));
    o.extend(grip(cfg, hold.c, axis, out, hold.rh, 1.0, hold.thumb));
    (o, e, w)
}

/// Arm with an open hand: the middle of the palm at c, the fingers along `fwd`, the palm toward `palm`. s: -1 right, +1 left;
/// `fingers` and `thumb` as for `arctic::hand`.
#[allow(clippy::too_many_arguments)]
pub fn open_arm(cfg: &Cfg, s: f64, sh: V3, c: V3, fwd: V3, palm: V3, pole: V3, fingers: [(f64, f64); 4], thumb: f64, sleeve: Sleeve) -> (Vec<Op>, V3, V3) {
    let (e, w) = two_bone(sh, c - fwd.unit() * 1.3, 4.1, 3.9, pole);
    let mut o = sleeve(cfg, [sh, e, w]);
    o.push(add(Cone(w, c, 0.62, 0.55), 0.2));
    o.extend(arctic::hand(cfg, c, fwd, palm, 1.0, s > 0.0, fingers, thumb));
    (o, e, w)
}

/// Cloak open in front: `half` gives, for a height, the angle from the front in degrees at which the cloth begins. Both edges
/// are rolled.
pub fn cloak(cfg: &Cfg, g: impl Fn() -> Cloth, half: &'static [(f64, f64)]) -> Vec<Op> {
    let cut = move |q: V3| (interp(q[2], half) - q[0].atan2(-q[1]).to_degrees().abs()).to_radians() * q[0].hypot(q[1]) * 0.8;
    let mut o = vec![add(shell(g(), cfg.pick(0.75, 0.95), cut), 0.08)];
    let c = g();
    let (z0, z1) = (c.rows[0][0] + 0.3, c.rows[c.rows.len() - 1][0] - 0.4);
    for s in [-1.0, 1.0] {
        let edge: Vec<(f64, f64)> = linspace(z0, z1, 7).map(|z| (s * (interp(z, half) + 3.0), z)).collect();
        o.push(add(curve(&c.line(&edge, -0.25), &[cfg.pick(0.38, 0.5)]), 0.1));
    }
    o
}

/// Row of n leaves that hang down on a cloth from the height z, between two angles.
pub fn leaves(cfg: &Cfg, g: &Cloth, z: f64, (a0, a1): (f64, f64), n: usize, size: f64) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, a) in linspace(a0, a1, n).enumerate() {
        let (p, out) = g.on(a, z, 0.02);
        let side = UP.cross(out) * if i % 2 == 0 { 0.14 } else { -0.14 };
        o.extend(leaf(cfg, p, out + UP * 0.12, UP * -1.0 + side, size));
    }
    o
}

/// Fallen leaves on the forest floor: (x, y, the way they point in degrees).
pub fn litter(cfg: &Cfg, places: &[(f64, f64, f64)], size: f64) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, &(x, y, deg)) in places.iter().enumerate() {
        let (s, c) = deg.to_radians().sin_cos();
        let tilt = if i % 2 == 0 { 0.16 } else { -0.12 };
        o.extend(leaf(cfg, crate::kits::folk::at(x, y, TURF + 0.12), v(tilt, 0.1, 1.0), v(c, s, 0.06), size * (1.0 + tilt)));
    }
    o
}

/// Root or bough in furrowed bark.
pub fn root(cfg: &Cfg, pts: &[V3], rs: &[f64], seed: u64) -> Op {
    let thick = rs.iter().copied().fold(0.0, f64::max);
    add(Bark::new(cfg, pts, rs, seed, (5.0 * thick).clamp(5.0, 13.0) as usize, cfg.pick(0.13, 0.16) * thick.clamp(0.7, 1.6)), 0.25)
}

/// Ivy along a line on something, `out` the way off it, with a leaf at every step to alternate sides.
pub fn ivy(cfg: &Cfg, p: &[V3], out: impl Fn(V3) -> V3, size: f64) -> Vec<Op> {
    let line = crate::kits::undead::spline(p, 6);
    let mut o = vec![add(curve(p, &[cfg.pick(0.34, 0.46)]), 0.08)];
    for i in (2..line.len() - 1).step_by(cfg.choose(3, 5)) {
        let n = out(line[i]).unit();
        let d = (line[i + 1] - line[i - 1]).unit();
        let side = d.cross(n) * if i % 2 == 0 { 1.0 } else { -1.0 };
        o.extend(leaf(cfg, line[i] + n * 0.08, n + side * 0.2, side + d * 0.5, size));
    }
    o
}

/// Hair that falls down the back: locks from the crown over the points `mid` to `end` (frame of the head), as wide as the
/// head at the top and `spread` times that at the end.
pub fn fall(cfg: &Cfg, l: &Local, mid: [f64; 3], end: [f64; 3], spread: f64) -> Vec<Op> {
    let mut o = Vec::new();
    for x in linspace(-1.35, 1.35, cfg.choose(6, 4)) {
        let y = 1.75 - 0.32 * x * x;
        let u = 1.0 + 0.5 * (spread - 1.0);
        let p = [[0.8 * x, y - 0.5, 1.5], [1.1 * x, y + 0.25, 0.2], [mid[0] + u * x, mid[1] - 0.12 * x * x, mid[2]], [end[0] + spread * x, end[1] - 0.12 * x * x, end[2] + 0.25 * x.abs()]];
        o.extend(lock(cfg, l, &p, [1.0, 0.0, 0.0], 0.42, 3, (0.42, 0.28), 0.12));
    }
    o
}

/// Shut or open eyes and eyebrows aside, the marks of age on a head of `folk::face` or `faces::woman`: lines on the forehead,
/// at the corners of the eyes and beside the mouth.
pub fn wrinkles(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = Vec::new();
    if cfg.fdm {
        return o;
    }
    for z in [1.05, 1.35] {
        o.push(sub(l.tube(&[[-0.8, -1.88, z], [0.0, -2.0, z + 0.08], [0.8, -1.88, z]], &[0.08]), 0.05));
    }
    for s in [-1.0, 1.0] {
        o.push(sub(l.tube(&[[s * 0.5, -2.05, -0.75], [s * 0.85, -1.9, -1.15], [s * 0.85, -1.75, -1.55]], &[0.09]), 0.06));
        for z in [-0.15, 0.12] {
            o.push(sub(l.tube(&[[s * 1.22, -1.75, 0.02], [s * 1.55, -1.45, z]], &[0.08]), 0.04));
        }
    }
    o
}

/// Fox that sits upright, its brush laid round its left side; 6.3 high, it faces -y.
pub fn fox(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.tube(&[[0.0, 1.25, 1.1], [0.0, 0.7, 2.3], [0.0, -0.15, 3.6], [0.0, -0.45, 4.4]], &[1.35, 1.22, 0.92, 0.75]), 0.1),
        add(l.ell([0.0, -0.45, 2.7], [0.78, 0.7, 1.1]), 0.3),
        add(l.tube(&[[0.3, 2.3, 0.65], [1.6, 1.9, 0.6], [2.2, 0.4, 0.68], [1.9, -1.1, 0.6], [1.0, -1.9, 0.5]], &[0.5, 0.72, 0.8, 0.68, cfg.pick(0.3, 0.5)]), 0.12),
        add(l.ell([0.0, -0.65, 4.75], [0.98, 0.95, 0.84]), 0.2),
        add(l.cone([0.0, -1.15, 4.6], [0.0, -2.2, 4.32], 0.52, cfg.pick(0.29, 0.5)), 0.2),
        add(l.sphere([0.0, -2.36, 4.42], cfg.pick(0.26, 0.38)), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 0.48, -0.5, 2.4], [s * 0.46, -0.95, 0.4], cfg.pick(0.46, 0.55), cfg.pick(0.35, 0.55)), 0.12));
        o.push(add(l.ell([s * 0.46, -1.2, 0.25], [cfg.pick(0.38, 0.45), 0.55, 0.32]), 0.08));
        o.push(add(l.ell([s * 0.98, 0.85, 1.05], [0.62, 1.2, 1.05]), 0.15));
        o.push(add(l.ell([s * 1.05, -0.3, 0.28], [0.4, 0.85, 0.34]), 0.1));
        o.push(add(l.ell_r([s * 0.75, -0.85, 4.45], [0.34, 0.5, 0.5], rot(0.0, 0.0, s * 30.0)), 0.12)); // cheek ruff
        o.push(add(l.cone([s * 0.6, -0.4, 5.2], [s * 0.88, -0.25, 6.3], cfg.pick(0.5, 0.55), cfg.pick(0.25, 0.5)), 0.1));
        if !cfg.fdm {
            o.push(sub(l.cone([s * 0.68, -0.85, 5.35], [s * 0.85, -0.55, 6.0], 0.22, 0.1), 0.05));
            o.push(add(l.sphere([s * 0.44, -1.42, 4.95], 0.17), 0.02));
            o.push(sub(l.tube(&[[s * 1.2, -0.8, 0.95], [s * 1.55, 0.2, 1.15], [s * 1.35, 1.3, 1.1]], &[0.09]), 0.06)); // fur along the haunch
        }
    }
    o
}

/// Rabbit that sits on all fours with its ears up; 4.6 high, it faces -y.
pub fn rabbit(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(union![0.5; l.ell_r([0.0, 0.55, 1.15], [1.05, 1.5, 1.12], rot(-14.0, 0.0, 0.0)), l.ell([0.0, -0.65, 1.35], [0.78, 0.85, 0.95])], 0.1),
        add(l.ell([0.0, -1.3, 2.25], [0.72, 0.95, 0.74]), 0.2),
        add(l.ell([0.0, -2.0, 2.02], [0.5, 0.42, 0.42]), 0.15),
        add(l.sphere([0.0, 2.0, 1.05], 0.52), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 0.72, 0.95, 0.88], [0.6, 1.0, 0.85]), 0.12));
        o.push(add(l.ell([s * 0.75, -0.05, 0.25], [cfg.pick(0.35, 0.44), 0.9, 0.32]), 0.08));
        o.push(add(l.cone([s * 0.38, -1.0, 1.1], [s * 0.36, -1.4, 0.3], 0.38, cfg.pick(0.32, 0.44)), 0.1));
        o.push(add(l.tube(&[[s * 0.3, -0.95, 2.75], [s * 0.42, -0.65, 3.6], [s * 0.58, -0.4, 4.45]], &[0.32, 0.4, cfg.pick(0.27, 0.43)]), 0.1));
        if !cfg.fdm {
            o.push(sub(l.tube(&[[s * 0.42, -1.05, 3.1], [s * 0.52, -0.85, 3.9]], &[0.16]), 0.05));
            o.push(add(l.sphere([s * 0.62, -1.62, 2.42], 0.17), 0.02));
        }
    }
    o
}

/// Owl with ear tufts, its toes over what it sits on; 4.7 high, it faces -y. `tilt`: how far its head leans to its left, in
/// degrees.
pub fn owl(cfg: &Cfg, l: &Local, tilt: f64) -> Vec<Op> {
    let mut o = vec![
        add(l.ell_r([0.0, 0.2, 1.55], [1.15, 1.05, 1.65], rot(-10.0, 0.0, 0.0)), 0.1),
        add(l.cone([0.0, 0.9, 0.8], [0.0, 1.45, -0.6], 0.62, cfg.pick(0.4, 0.5)), 0.2),
    ];
    let h = Local(l.p(0.0, -0.1, 3.2), l.r * rot(0.0, tilt, 0.0), l.s);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.12, 1.0, 0.92]), 0.15));
    o.push(add(h.cone([0.0, -0.85, 0.0], [0.0, -1.25, -0.42], 0.3, cfg.pick(0.24, 0.4)), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(hoop(h.p(s * 0.47, -0.86, 0.1), h.dir(s * 0.4, -1.0, 0.1), 0.4 * h.s, cfg.pick(0.17, 0.28)), 0.05));
        o.push(add(h.sphere([s * 0.46, -0.82, 0.1], 0.27), 0.02));
        o.push(add(h.cone([s * 0.62, -0.25, 0.6], [s * 1.0, -0.2, 1.4], 0.36, cfg.pick(0.25, 0.42)), 0.1));
        o.push(add(l.ell_r([s * 1.02, 0.35, 1.5], [0.42, 0.95, 1.5], rot(-10.0, s * 5.0, 0.0)), 0.08));
        for x in cfg.choose(vec![0.25, 0.6], vec![0.42]) {
            o.push(add(l.cone([s * x, -0.45, 0.35], [s * x, -0.85, -0.05], cfg.pick(0.27, 0.42), cfg.pick(0.25, 0.4)), 0.06));
        }
        if !cfg.fdm {
            for z in [0.9, 1.4, 1.9] {
                // feathers of the breast and the wing
                o.push(sub(l.tube(&[[0.0, -0.95, z - 0.2], [s * 0.3, -0.88, z], [s * 0.62, -0.68, z - 0.1]], &[0.09]), 0.05));
                o.push(sub(l.tube(&[[s * 1.35, -0.25, z], [s * 1.46, 0.35, z - 0.25], [s * 1.35, 0.95, z - 0.3]], &[0.09]), 0.05));
            }
        }
    }
    o
}

/// Dormouse asleep in a ball, its brush over its nose; 2.4 long.
pub fn dormouse(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.1, 0.75], [1.25, 1.05, 0.85]), 0.1),
        add(l.ell([-0.75, -0.55, 0.75], [0.62, 0.6, 0.55]), 0.12),
        add(l.tube(&[[1.0, 0.5, 0.45], [1.35, -0.4, 0.42], [0.55, -1.1, 0.42], [-0.45, -1.2, 0.48]], &[0.36, 0.46, 0.5, cfg.pick(0.4, 0.46)]), 0.07),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([-0.75 + s * 0.38, -0.3, 1.28], cfg.pick(0.27, 0.36)), 0.06));
        if !cfg.fdm {
            o.push(sub(l.tube(&[[-0.75 + s * 0.12, -1.12, 0.86], [-0.75 + s * 0.42, -0.98, 0.82]], &[0.08]), 0.02)); // shut eyes
        }
    }
    o
}

/// Hanging horn: the mouthpiece at a, its bell at the end of the points, two bands, a thong from both ends to `strap`.
pub fn horn(cfg: &Cfg, p: &[V3], r: f64, strap: V3) -> Vec<Op> {
    let n = p.len() - 1;
    let d = (p[n] - p[n - 1]).unit();
    let thong = cfg.pick(0.28, 0.42);
    vec![
        add(curve(p, &[cfg.pick(0.32, 0.45), 0.55 * r, 0.8 * r, r]), 0.06),
        add(hoop(p[n], d, 0.95 * r, cfg.pick(0.27, 0.4)), 0.05),
        sub(Cone(p[n] + d * (0.9 * r), p[n] - d * 0.7, 0.75 * r, 0.3 * r), 0.05),
        add(hoop(mix(p[n - 1], p[n], 0.35), d, 0.86 * r, cfg.pick(0.24, 0.36)), 0.05),
        add(curve(&[p[0], mix(p[0], strap, 0.55), strap], &[thong]), 0.08),
        add(curve(&[p[n - 1], mix(p[n - 1], strap, 0.55), strap], &[thong]), 0.08),
    ]
}

/// Blade in the plane of `axis` and `edge`: from its foot at a, `len` long, `w` half as wide, the point toward `edge`.
pub fn blade(cfg: &Cfg, a: V3, axis: V3, edge: V3, len: f64, w: f64) -> Vec<Op> {
    let (d, e) = (axis.unit(), edge.perp(axis.unit()).unit());
    let line = crate::kits::undead::spline(&[a, a + d * (0.35 * len) - e * (0.12 * w), a + d * (0.7 * len), a + d * len + e * (0.9 * w)], 5);
    let n = line.len() - 1;
    let mut o = Vec::new();
    for (i, q) in line.windows(2).enumerate() {
        let t = i as f64 / n as f64;
        let wide = w * interp(t, &[(0.0, 0.7), (0.3, 1.0), (0.65, 1.05), (1.0, 0.42)]);
        let seg = q[1] - q[0];
        o.push(add(Ellipsoid(mix(q[0], q[1], 0.5), v(cfg.pick(0.3, 0.5), wide.max(cfg.pick(0.32, 0.5)), 1.1 * seg.len()), basis(seg, e)), 0.12));
    }
    o
}

/// Hood drawn over the head, open in front of the ears, with a peak at the back; it runs down to `collar`.
pub fn hood(cfg: &Cfg, l: &Local, collar: V3) -> Vec<Op> {
    let l = *l;
    let shape = union![0.6; l.ell([0.0, 0.45, 0.25], [2.3, 2.5, 2.55]), l.tube(&[[0.0, 1.3, 1.6], [0.0, 2.6, 1.5], [0.0, 3.5, 0.7]], &[1.4, 0.9, cfg.pick(0.38, 0.5)]), Cone(l.p(0.0, 0.7, -1.3), collar, 1.6, 1.9)];
    let (lo, hi) = crate::sdf::Prim::bbox(&shape);
    let cloth = move |p: V3| {
        let q = l.local(p);
        crate::sdf::smax(crate::sdf::Prim::at(&shape, p), (-1.0 - 0.12 * q[2] - q[1]) * l.s, 0.15)
    };
    let rim: Vec<[f64; 3]> = linspace(-142.0, 142.0, 15)
        .map(|a: f64| {
            let (s, c) = a.to_radians().sin_cos();
            let z = 0.25 + 2.1 * c;
            [1.9 * s, -1.05 - 0.12 * z, z]
        })
        .collect();
    let mut o = vec![add(crate::sdf::Func(cloth, lo, hi), 0.08), add(l.tube(&rim, &[cfg.pick(0.36, 0.48)]), 0.1)];
    for s in [-1.0, 1.0] {
        // folds toward the peak
        o.push(sub(l.tube(&[[s * 1.75, -0.2, 1.7], [s * 1.35, 1.3, 2.0], [s * 0.5, 2.6, 1.75]], &[0.1, 0.17, 0.1]), 0.15));
        o.push(sub(l.tube(&[[s * 2.25, -0.2, 0.0], [s * 2.0, 1.4, 0.2], [s * 0.9, 2.6, 0.6]], &[0.1, 0.17, 0.1]), 0.15));
    }
    o
}

/// Frog that sits and croaks, its mouth open; 2.5 high, it faces -y.
pub fn frog(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell_r([0.0, 0.35, 0.95], [1.15, 1.45, 0.82], rot(-22.0, 0.0, 0.0)), 0.1),
        add(l.ell_r([0.0, -0.75, 1.55], [1.08, 0.95, 0.62], rot(-14.0, 0.0, 0.0)), 0.2),
        add(l.ell([0.0, -0.95, 0.95], [0.82, 0.72, 0.6]), 0.12), // the throat, blown up
        sub(l.ell([0.0, -1.65, 1.5], [0.78, 0.5, cfg.pick(0.2, 0.26)]), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.62, -0.65, 2.1], 0.4), 0.08));
        o.push(add(l.tube(&[[s * 0.8, 1.2, 0.7], [s * 1.6, 0.1, 0.85], [s * 1.3, 0.9, 0.3], [s * 1.75, -0.45, 0.2]], &[0.55, cfg.pick(0.5, 0.52), cfg.pick(0.4, 0.52), cfg.pick(0.3, 0.52)]), 0.08));
        o.push(add(l.tube(&[[s * 0.75, -0.6, 0.9], [s * 1.05, -0.95, 0.55], [s * 0.85, -1.4, 0.15]], &cfg.choose([0.38, 0.32, 0.3], [0.52; 3])), 0.08));
        if !cfg.fdm {
            o.push(sub(l.tube(&[[s * 0.45, -1.02, 2.15], [s * 0.8, -0.98, 2.15]], &[0.1]), 0.02)); // slit pupils
        }
    }
    o
}

/// Vessel turned on a wheel: radius by height, solid, in a frame of scale 1.
pub fn turned(l: Local, profile: &'static [(f64, f64)]) -> impl crate::sdf::Prim {
    let (z0, z1) = (profile[0].0, profile[profile.len() - 1].0);
    let big = profile.iter().map(|q| q.1).fold(0.0, f64::max) + 0.3;
    let (c, e) = (l.p(0.0, 0.0, 0.5 * (z0 + z1)), l.r.extent(v(big, big, 0.5 * (z1 - z0) + 0.2)));
    crate::sdf::Func(move |p: V3| {
        let q = l.local(p);
        crate::sdf::smax((q[0].hypot(q[1]) - interp(q[2], profile)) * 0.8, (q[2] - z1).max(z0 - q[2]), 0.15)
    }, c - e, c + e)
}

/// Height of the sand over the base top.
pub const SAND: f64 = 0.55;

/// Wind-blown sand with ripples across the direction `wind` (degrees).
pub fn sand(cfg: &Cfg, diam: f64, seed: u64, wind: f64) -> Op {
    let (big, bend) = (crate::noise::Noise2::new(3.6, seed), crate::noise::Noise2::new(2.2, seed + 1));
    let (s, c) = wind.to_radians().sin_cos();
    let deep = cfg.pick(0.11, 0.08);
    crate::kits::folk::ground(crate::bases::base_dims(diam).2, 1.2, move |x, y| {
        let u = x * c + y * s + 0.55 * bend.at(x, y);
        // steep on the lee side
        let t = (u / 1.25).rem_euclid(1.0);
        SAND + 0.16 * big.at(x, y) + deep * if t < 0.7 { 2.0 * t / 0.7 - 1.0 } else { 1.0 - 2.0 * (t - 0.7) / 0.3 }
    })
}

/// Wall of mud bricks: half sizes e in a frame of scale 1, the origin in the middle of its foot; h: height of a course.
pub fn mud_wall(cfg: &Cfg, l: Local, e: [f64; 3], h: f64, seed: u64) -> impl crate::sdf::Prim {
    let block = crate::sdf::Cuboid(l.p(0.0, 0.0, e[2]), V3(e), 0.3, l.r);
    let (lo, hi) = crate::sdf::Prim::bbox(&block);
    let worn = crate::noise::Noise3::new(1.4, seed);
    let deep = cfg.pick(0.17, 0.2);
    let half = cfg.pick(0.13, 0.2);
    crate::sdf::Func(move |p: V3| {
        let q = l.local(p);
        // along the face that is nearest
        let (u, top) = if q[0].abs() - e[0] > q[1].abs() - e[1] { (q[1], false) } else { (q[0], q[2] > 2.0 * e[2] - 0.12) };
        let row = (q[2] / h).floor();
        let (dz, w) = (((q[2] / h - row) - 0.5).abs() * h, 2.1 * h);
        let t = u / w + 0.5 * row.rem_euclid(2.0);
        let du = (0.5 - ((t - t.floor()) - 0.5).abs()) * w;
        let joint = if top { du } else { du.min(0.5 * h - dz) };
        crate::sdf::Prim::at(&block, p) * 0.9 + deep * (1.0 - (joint / half).powi(2)).max(0.0) + 0.08 * worn.at(p)
    }, lo, hi)
}

/// Rows of round scales on a garment between two heights and angles, each row half a scale on from the last.
pub fn scales(cfg: &Cfg, g: &Cloth, (z0, z1): (f64, f64), (a0, a1): (f64, f64), n: usize) -> Vec<Op> {
    let mut o = Vec::new();
    let (n, dz) = (cfg.choose(n, 2 * n / 3), cfg.pick(1.05, 1.5));
    let rows = ((z1 - z0) / dz).round() as usize;
    let step = (a1 - a0) / n as f64;
    for i in 0..=rows {
        let z = z0 + dz * i as f64;
        for k in 0..n {
            let a = a0 + step * (k as f64 + if i % 2 == 0 { 0.5 } else { 0.0 });
            let (p, out) = g.on(a, z, 0.02);
            let w = 0.56 * (g.on(a + step, z, 0.0).0 - p).len();
            let m = basis(UP + out * 0.22, out);
            o.push(add(Ellipsoid(p, v(w, cfg.pick(0.3, 0.42), 0.68 * dz), m), 0.04));
        }
    }
    o
}

#[cfg(test)]
mod tests {
    /// FDM: hardly any of the surface is thinner than 1 mm. What is left are the edges of grooves, feet and dents.
    #[test]
    fn small_parts_are_not_too_thin_for_fdm() {
        use super::*;
        use crate::Manifold;
        let cfg = &Cfg { fdm: true, ..Cfg::default() };
        let check = |name: &str, m: &Manifold, most: f64| {
            let thin = crate::check::thin_share(cfg, m);
            println!("{name}: {thin:.4}");
            assert!(thin < most, "{name}: {thin}");
        };
        let l = |s: f64| Local(v(0.0, 0.0, 0.0), M3::ID, s);
        check("fox", &crate::kits::underdark::rock(cfg, &fox(cfg, &l(0.95)), 0.16), 0.07);
        check("frog", &crate::kits::underdark::rock(cfg, &frog(cfg, &l(1.15)), 0.14), 0.04);
    }
}
