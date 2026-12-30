//! Parts shared by the creatures of Australian and African folklore (#174; no Python original): ground, water, hide, fur,
//! feet, trees, and a small person for scenes with a large creature.
use crate::bases::base_dims;
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::folk::{curve, face, pelt, shoe, Local, Mouth, Union};
use crate::kits::pose::{self, Joints, Pose};
use crate::kits::sculpt;
use crate::kits::true_dragon::claw;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, ops_bounds, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Prim, Sphere};
use crate::Cfg;

/// Diameter of the base of a Large or larger creature, and the height of its top.
pub const WIDE: f64 = 50.0;
pub const TOP: f64 = 3.6;

/// Point with z counted from the top of the wide base.
pub const fn on(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, z + TOP)
}

/// Height of trodden soil over (x, y), 0.75 mm at most.
pub fn soil(cfg: &Cfg, seed: u64) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let (big, grit) = (Noise3::new(2.6, seed), Noise3::new(0.6, seed + 1));
    let fine = cfg.pick(0.08, 0.04);
    move |x, y| (0.4 + 0.25 * big.at(v(x, y, 0.0)) + fine * grit.at(v(x, y, 3.0))).clamp(0.1, 0.75)
}

/// Height of water over (x, y), 1 mm at most: a slow swell, and rings round (x, y, how far they reach).
pub fn water(seed: u64, rings: Vec<[f64; 3]>) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let swell = Noise3::new(3.6, seed);
    move |x, y| {
        let mut h = 0.5 + 0.16 * swell.at(v(x, 1.8 * y, 0.0));
        for [cx, cy, far] in &rings {
            let d = (x - cx).hypot(y - cy);
            h += 0.28 * (1.0 - d / far).max(0.0) * (d * 3.6).cos();
        }
        h.clamp(0.1, 1.0)
    }
}

/// The top of the base with this height over it.
pub fn floor(diam: f64, h: impl Fn(f64, f64) -> f64 + Send + Sync + 'static) -> Op {
    let (_, top, r_top) = base_dims(diam);
    sculpt::ground(top, r_top, 1.1, h)
}

/// A part with uneven skin: `amp` mm of noise with lumps `cell` wide.
pub fn hide(p: impl Prim + 'static, cell: f64, amp: f64, seed: u64) -> impl Prim {
    let n = Noise3::new(cell, seed);
    Displace(p, move |q: V3| amp * n.at(q), amp)
}

/// Beaded hide of a lizard: rows of small round scales, broken by folds.
pub fn beads(cfg: &Cfg, seed: u64, p: impl Prim + 'static) -> impl Prim {
    let fold = Noise3::new(3.0, seed);
    let a = cfg.pick(0.13, 0.08);
    Displace(p, move |q: V3| a * ((4.6 * q[0]).sin() * (4.6 * q[1]).sin() + (4.6 * q[2]).cos()) * 0.6 + 0.25 * fold.at(q), 0.4)
}

/// Tufts over the limbs, given as (from, to), of a body made of these parts. They lie along the limb and hang a little. `keep`
/// leaves out places. size: (radius, length).
pub fn fur(cfg: &Cfg, body: &[Op], limbs: &[(V3, V3)], step: f64, size: (f64, f64), seed: u64, keep: impl Fn(V3) -> bool) -> Vec<Op> {
    let (lo, hi) = ops_bounds(body);
    let mut f = Field::new(lo - V3::splat(0.6), hi + V3::splat(0.6), cfg.vox(0.24));
    f.apply_ops(body);
    let mut o = Vec::new();
    for (i, &(a, b)) in limbs.iter().enumerate() {
        let d = (b - a).unit();
        o.extend(pelt(cfg, &f, &[a, a.lerp(b, 0.5), b], step, size, seed + i as u64, |_, _| d - UP * 0.5, &keep));
    }
    o
}

/// Eyeball with a pupil. look: where it looks, in the frame l; pupil: its half width and half height in units of the radius.
pub fn eye(cfg: &Cfg, l: &Local, q: [f64; 3], r: f64, look: [f64; 3], pupil: [f64; 2]) -> Vec<Op> {
    let d = v(look[0], look[1], look[2]).unit();
    let c = [q[0] + r * d[0], q[1] + r * d[1], q[2] + r * d[2]];
    let least = cfg.pick(0.12, 0.2) / l.s;
    let size = [(pupil[0] * r).max(least), 0.3 * r, (pupil[1] * r).max(least)];
    vec![add(l.sphere(q, r), 0.04), sub(l.ell_r(c, size, basis(UP, d)), 0.03)]
}

/// Toes from the ball c of a foot on level ground, spread by these angles about `fwd`. claw: length of the claws, 0 for none.
#[allow(clippy::too_many_arguments)]
pub fn toes(cfg: &Cfg, o: &mut Vec<Op>, c: V3, fwd: V3, angles: &[f64], len: f64, r: f64, claws: f64) {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let r = cfg.r_feature(r);
    for a in angles {
        let d = rot(0.0, 0.0, *a) * f;
        let (m, e) = (c + d * (0.55 * len) + UP * (0.35 * r), c + d * len - UP * (0.25 * r));
        o.push(add(curve(&[c, m, e], &[1.1 * r, r, 0.85 * r]), 0.3));
        if claws > 0.0 {
            o.extend(claw(cfg, e + d * (0.3 * r), d, -UP, claws, 0.6 * r));
        }
    }
}

/// Fingers or toes that end in suckers, spread about d; the suckers face along n. The hand is centered on c.
#[allow(clippy::too_many_arguments)]
pub fn suckers(cfg: &Cfg, o: &mut Vec<Op>, c: V3, d: V3, n: V3, angles: &[f64], len: f64, r: f64) {
    let d = d.unit();
    let n = n.perp(d).unit();
    let side = d.cross(n);
    let r = cfg.r_feature(r);
    o.push(add(Ellipsoid(c, v(1.7 * r, 0.95 * r, 1.7 * r), M3([side, n, d])), 0.3));
    for a in angles {
        let (s, k) = a.to_radians().sin_cos();
        let e = d * k + side * s;
        let tip = c + e * len;
        o.push(add(curve(&[c + e * r, c + e * (0.6 * len) - n * (0.4 * r), tip], &[r, 0.85 * r, 0.85 * r]), 0.2));
        o.push(add(Ellipsoid(tip + n * (0.15 * r), v(1.6 * r, 0.75 * r, 1.6 * r), M3([side, n, d])), 0.1));
        o.push(sub(Ellipsoid(tip + n * (0.95 * r), v(0.95 * r, 0.4 * r, 0.95 * r), M3([side, n, d])), 0.06));
    }
}

/// Trunk of a tree from a to b with bark, its foot spread into roots, its top splintered. r: radius at the foot and at the top.
pub fn trunk(cfg: &Cfg, a: V3, b: V3, r: [f64; 2], seed: u64) -> Op {
    let (big, fine) = (Noise3::new(2.4, seed), Noise3::new(0.8, seed + 1));
    let k = cfg.pick(0.12, 0.05);
    let h = b[2] - a[2];
    let f = move |p: V3| {
        let t = (p[2] - a[2]) / h;
        let (x, y) = (p[0] - a[0] - (b[0] - a[0]) * t, p[1] - a[1] - (b[1] - a[1]) * t);
        let w = x.atan2(-y);
        let foot = (-(p[2] - a[2]) / 1.6).exp() * (0.5 + 0.5 * (5.0 * w + 0.7).cos());
        let bark = 0.16 * (9.0 * w + 0.5 * (0.7 * p[2]).sin()).sin() + k * fine.at(v(p[0], p[1], 0.3 * p[2]));
        let side = x.hypot(y) - (r[0] + (r[1] - r[0]) * t.clamp(0.0, 1.0) + 0.45 * r[0] * foot.min(1.2) + 0.25 * big.at(p) + bark);
        let end = p[2] - b[2] + 0.5 * (4.3 * w).sin() + 0.3 * (11.0 * w).sin();
        (0.75 * side).max(0.6 * end)
    };
    let w = v(1.75 * r[0] + 0.6, 1.75 * r[0] + 0.6, 0.0);
    let (lo, hi) = (a.min(b.with_z(a[2])) - w, b.max(a.with_z(b[2])) + w);
    add(Func(f, lo - UP * 0.8, hi + UP * 0.9), 0.25)
}

/// Tufts of grass or reeds: blades from c, h high.
pub fn blades(cfg: &Cfg, c: V3, h: f64, n: usize, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let blade = |i: usize| {
        let a = 6.283 * (i as f64 + rng.uniform(-0.3, 0.3)) / n as f64;
        let d = v(a.cos(), a.sin(), 0.0);
        let z = h * rng.uniform(0.65, 1.0);
        let line = [c + d * 0.3 - UP * 0.4, c + d * (0.12 * h) + UP * (0.6 * z), c + d * (0.32 * h) + UP * z];
        add(curve(&line, &[0.5, cfg.pick(0.38, 0.5), cfg.pick(0.24, 0.42)]), 0.12)
    };
    (0..n).map(blade).collect()
}

/// A small person in shirt and trousers for scenes with a large creature. Hands are simple, so that they hold a pole or lie on
/// something. look: where the pupils point. legs: false for someone who sits in a boat.
pub fn person(cfg: &Cfg, pose: &Pose, mouth: Mouth, look: (f64, f64), legs: bool) -> (Joints, Vec<Op>) {
    let j = pose.solve();
    let s = j.s;
    let mut o = pose::torso(&j, 0.7, 1.0);
    for sx in [-1.0, 1.0] {
        o.extend(pose::arm(&j, sx, 1.12, false));
        if legs {
            o.extend(pose::leg(&j, sx, 1.1));
            o.extend(shoe(j.ankle[sx], j.toe[sx], s));
        }
        o.push(add(Cone(j.wrist[sx], j.hand[sx], 0.62 * s, 0.7 * s), 0.1));
        o.push(add(Sphere(j.hand[sx], 0.85 * s), 0.1));
    }
    o.extend(face(cfg, &Local(j.head, j.rh, j.hs), mouth, look, (0.35, 0.45), 0.0));
    // hem of the shirt, belt
    let l = Local(j.pelvis, j.rp, s);
    o.push(add(l.ell([0.0, 0.05, 1.0], [3.2, 2.4, 0.55]), 0.1));
    (j, o)
}

/// Hat with a round brim on the head of a `person`, or on the ground: l stands at the middle of the brim. r: radius of the brim.
pub fn hat(cfg: &Cfg, l: &Local, r: f64) -> Vec<Op> {
    let t = cfg.pick(0.32, 0.5) / l.s;
    vec![
        add(l.disc([0.0, 0.0, -t], [0.0, 0.0, t], r, r, 0.6 * t), 0.08),
        add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, 0.72 * r], 0.6 * r, 0.5 * r, 0.12 * r), 0.12),
        sub(l.ell([0.0, 0.0, 0.8 * r], [0.16 * r, 0.42 * r, 0.16 * r]), 0.1),
    ]
}

/// Overlapping feathers or scales on an ellipsoid (center, radii, frame): rows from its top (+z of the frame) down, `size` =
/// (half width, half length), their lower ends standing out. `keep` leaves out places.
pub fn shingles(cfg: &Cfg, (c, r, m): (V3, V3, M3), size: (f64, f64), seed: u64, keep: impl Fn(V3) -> bool) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let k = cfg.pick(1.0, 1.5);
    let (w, l) = (size.0 * k, size.1 * k);
    let rows = (std::f64::consts::PI * r[2] / (1.35 * l)) as usize;
    let mut o = Vec::new();
    for i in 1..rows {
        let (sz, cz) = (std::f64::consts::PI * i as f64 / rows as f64).sin_cos();
        let n = ((6.283 * r[0].max(r[1]) * sz / (1.7 * w)) as usize).max(4);
        for q in 0..n {
            let (s, k) = (6.283 * (q as f64 + 0.5 * (i % 2) as f64 + rng.uniform(-0.08, 0.08)) / n as f64).sin_cos();
            let p = c + m * v(r[0] * sz * s, r[1] * sz * k, r[2] * cz);
            if !keep(p) {
                continue;
            }
            let out = (m * v(sz * s / r[0], sz * k / r[1], cz / r[2])).unit();
            let down = (m * v(r[0] * cz * s, r[1] * cz * k, -r[2] * sz)).perp(out).unit();
            // the free end is lifted a little
            let d = (down + out * 0.16).unit();
            let up = out.perp(d).unit();
            o.push(add(Ellipsoid(p + d * (0.25 * l), v(w, cfg.pick(0.26, 0.34), l), M3([up.cross(d), up, d])), 0.05));
        }
    }
    o
}

/// Fins on the back of a body along these points: a fin at every `step` mm, leaning toward the end of the line. size: height over the
/// middle of the body at the start and at the end, on top of the radius there; back: where the back faces.
pub fn fins(cfg: &Cfg, line: &[V3], radii: &[f64], step: f64, size: [f64; 2], back: impl Fn(V3) -> V3) -> Vec<Op> {
    let mut o = Vec::new();
    let mut run = step;
    let n = line.len();
    for i in 1..n - 1 {
        run += (line[i] - line[i - 1]).len();
        if run < step {
            continue;
        }
        run = 0.0;
        let u = i as f64 / (n - 1) as f64;
        let t = (line[i + 1] - line[i - 1]).unit();
        let out = back(line[i]).perp(t).unit();
        let h = size[0] + (size[1] - size[0]) * u;
        let r = radii[(u * (radii.len() - 1) as f64).round() as usize];
        let d = (out + t * 0.55).unit();
        let up = t.perp(d).unit();
        let c = line[i] + out * (r + 0.2 * h);
        o.push(add(Ellipsoid(c, v(cfg.pick(0.34, 0.5), 0.75 * step, 0.95 * h), M3([up.cross(d), up, d])), 0.2));
    }
    o
}

/// Head of a horse on something that is not one: skull at the origin of l, the muzzle 7 units in front of it (-y), a neck joins it behind and
/// below. jaw: how far the mouth is open, in units. look: where the eyes point, in l; it is mirrored for the right one.
pub fn horse_head(cfg: &Cfg, l: &Local, jaw: f64, look: [f64; 3]) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.0], [2.0, 2.4, 2.3]), 0.8),
        add(Union(vec![Box::new(l.cone([0.0, -0.8, 0.2], [0.0, -5.6, -0.7], 1.85, 1.15)), Box::new(l.ell([0.0, -6.0, -0.9], [1.35, 1.35, 1.15]))], 0.7), 0.6),
        add(Union(vec![Box::new(l.ell([0.0, -0.4, -1.4], [1.6, 1.9, 1.9])), Box::new(l.cone([0.0, -1.2, -1.9 - 0.2 * jaw], [0.0, -5.7, -1.9 - jaw], 1.0, 0.72))], 0.6), 0.3),
        add(l.cone([0.0, -1.0, 1.75], [0.0, -5.4, 0.35], 0.5, 0.42), 0.5), // bridge of the nose
    ];
    if jaw > 0.3 {
        o.push(sub(l.cone([0.0, -3.4, -1.7 - 0.25 * jaw], [0.0, -7.2, -1.75 - 0.5 * jaw], 0.35, 0.5 * jaw), 0.12));
        for x in [-0.66, -0.22, 0.22, 0.66] {
            o.push(add(l.cone([x, -6.5 + 0.5 * x * x, -1.5], [x, -6.7 + 0.5 * x * x, -2.15], 0.25, 0.22), 0.05));
        }
    } else {
        let line = [[-1.15, -4.2, -1.6], [-0.85, -6.7, -1.65], [0.85, -6.7, -1.65], [1.15, -4.2, -1.6]];
        o.push(sub(l.tube(&line, &[cfg.pick(0.13, 0.2)]), 0.06));
    }
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell([s * 0.75, -6.95, -0.55], [0.34, 0.42, 0.5]), 0.12));
        o.push(add(l.ell([s * 1.3, -1.5, 0.75], [0.75, 0.95, 0.8]), 0.3));
        o.extend(eye(cfg, l, [s * 1.45, -1.7, 0.7], 0.72, [s * look[0], look[1], look[2]], [0.42, 0.42]));
        o.push(add(l.tube(&[[s * 1.1, -2.5, 1.1], [s * 1.75, -1.9, 1.55], [s * 2.05, -0.9, 1.2]], &[0.36]), 0.2));
        o.push(sub(l.tube(&[[s * 1.75, -2.6, -0.4], [s * 1.55, -4.0, -0.75]], &[0.24, 0.18]), 0.2)); // cheek
        // ears
        o.push(add(l.cone([s * 1.0, 0.3, 1.7], [s * 1.5, 0.5, 4.0], 0.72, cfg.pick(0.24, 0.42)), 0.2));
        o.push(sub(l.cone([s * 1.05, -0.4, 2.2], [s * 1.45, 0.05, 3.4], 0.36, 0.16), 0.08));
    }
    o
}
