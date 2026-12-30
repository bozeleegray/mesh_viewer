//! Armor and arms of the hobgoblin officers (#1060; no Python original): cuirass, pauldrons, a skirt of lames, greaves and vambraces on
//! the joints of a pose, a sword, a quiver.
use crate::geom::{basis, linspace, v, V3, UP};
use crate::kits::folk::{curve, grip, Gown, Local};
use crate::kits::plate::{dome, lap, rim, shell};
use crate::kits::pose::{self, Joints};
use crate::kits::prims::Plate;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::Cfg;

/// Trunk, arms and legs in cloth under the armor, and boots. ground: height of each sole, the right one first.
pub fn soldier(j: &Joints, ground: [f64; 2]) -> Vec<Op> {
    let mut o = pose::torso(j, 0.0, 1.0);
    for (s, g) in [(-1.0, ground[0]), (1.0, ground[1])] {
        o.extend(pose::arm(j, s, 1.05, false));
        o.push(add(Cone(j.wrist[s], j.hand[s], 0.68 * j.s, 0.66 * j.s), 0.15));
        o.extend(pose::leg(j, s, 1.06));
        let (body, det) = pose::boot_ops(j, s, false, 0.5, g);
        o.extend(body);
        o.extend(det);
    }
    o
}

/// Breastplate and backplate with rolled edges, a ridge down the front and a gorget round the neck.
pub fn cuirass(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, j.s);
    let (a, b) = (c.p(0.0, 0.05, -3.9), c.p(0.0, 0.15, 3.3));
    let len = (b - a).len();
    let rows = [[0.0, 3.05, 2.35, 2.25], [0.2, 3.0, 2.4, 2.25], [0.5, 3.6, 2.95, 2.6], [0.78, 3.75, 2.85, 2.65], [1.0, 2.5, 1.9, 2.1]].map(|r| [r[0], r[1] * j.s, r[2] * j.s, r[3] * j.s]);
    let front = c.dir(0.0, -1.0, 0.0);
    let plate = shell(a, b, front, &rows, [0.28, 0.2], 0.2, move |t, _, _| rim(t * len, 0.4, 0.38, 0.22) + rim(t * len, len - 0.4, 0.38, 0.22));
    let mut o = vec![add(plate, 0.05)];
    let up = c.dir(0.0, 0.0, 1.0);
    for (z, r) in [(3.35, 1.95), (3.95, 1.7)] {
        o.push(add(Ring(c.p(0.0, 0.2, z), up, r * j.s, cfg.pick(0.38, 0.5)), 0.12)); // gorget
    }
    for s in [-1.0, 1.0] {
        // buckled straps down the sides, a line engraved along the breast
        for z in [-2.4, -0.6] {
            o.push(add(c.ell([3.35 * s + 0.12 * s * z, 0.0, z], [0.36, 0.85, 0.34]), 0.06));
        }
        if !cfg.fdm {
            let line = [[0.55 * s, -3.4, 2.0], [1.5 * s, -3.0, 1.2], [2.4 * s, -2.5, 1.3], [3.1 * s, -1.75, 2.1]];
            let on: Vec<V3> = line.iter().map(|q| c.p(q[0], q[1] + 0.35, q[2])).collect();
            o.push(sub(curve(&on, &[0.16]), 0.05));
        }
    }
    o
}

/// Shoulder armor in lames on the arm s, `size` 1 for plate, and the cops of the elbows.
pub fn pauldron(cfg: &Cfg, j: &Joints, s: f64, size: f64) -> Vec<Op> {
    let arm = (j.elbow[s] - j.sh[s]).unit();
    let out = (j.rc * v(0.55 * s, 0.0, 0.85) + arm * 0.25).unit();
    let k = size * j.s;
    let c = j.sh[s] + j.rc * v(0.1 * s, 0.0, 0.15);
    let front = j.rc * v(0.0, -1.0, 0.0);
    let mut o = vec![add(dome(c, out, front, v(2.05, 2.1, 1.9) * k, 4.0, cfg.pick(0.2, 0.3), [0.5, 1.75], 0.0), 0.05)];
    o.push(add(Sphere(c + out * (1.9 * k), cfg.pick(0.36, 0.48)), 0.08));
    o
}

/// Plate from the elbow to the wrist, with a cop over the elbow and a flared cuff.
pub fn vambrace(cfg: &Cfg, j: &Joints, s: f64) -> Vec<Op> {
    let (e, w) = (j.elbow[s], j.wrist[s]);
    let d = (w - e).unit();
    let point = ((e - j.sh[s]).unit() - d).unit();
    let k = j.s;
    let len = (w - e).len();
    let rows = [[0.16, 1.12, 1.12, 1.12], [0.4, 1.16, 1.16, 1.16], [0.85, 0.9, 0.9, 0.9], [1.0, 1.12, 1.12, 1.12]].map(|r| [r[0], r[1] * k, r[2] * k, r[3] * k]);
    let mut o = vec![add(shell(e, w, point, &rows, [0.12, 0.2], 0.12, move |t, _, _| rim(t * len, 0.98 * len, 0.3, 0.15)), 0.04)];
    o.push(add(Ellipsoid(e + point * 0.15, v(1.15, 1.0, 1.2) * k, basis(d, point)), 0.06));
    o.push(add(Cone(e + point * (0.8 * k), e + point * (1.75 * k), 0.62 * k, cfg.pick(0.3, 0.5)), 0.12));
    o
}

/// Greave and knee cop, down to the ankle.
pub fn greave(cfg: &Cfg, j: &Joints, s: f64) -> Vec<Op> {
    let (kn, an) = (j.knee[s], j.ankle[s]);
    let front = ((kn - j.hip[s]).unit() + (kn - an).unit()).unit();
    let k = j.s;
    let len = (an - kn).len();
    let rows = [[0.1, 1.28, 1.3, 1.2], [0.35, 1.38, 1.3, 1.5], [0.8, 1.05, 1.12, 1.05], [0.94, 1.18, 1.25, 1.15]].map(|r| [r[0], r[1] * k, r[2] * k, r[3] * k]);
    let mut o = vec![add(shell(kn, an, front, &rows, [0.16, 0.2], 0.12, move |t, _, _| rim(t * len, 0.92 * len, 0.3, 0.16)), 0.04)];
    let m = basis(kn - an, front);
    o.push(add(Ellipsoid(kn + front * (0.25 * k), v(1.28, 1.2, 1.35) * k, m), 0.06));
    for z in [-1.0, 1.0] {
        o.push(add(Ring(kn + front * (0.1 * k) + m.0[2] * (0.85 * z * k), m.0[2], 1.1 * k, cfg.pick(0.27, 0.4)), 0.08)); // lames above and below
    }
    o
}

/// Skirt of five lames, split over the thighs, on a belt with a buckle. low: how far it reaches below the middle of the pelvis.
pub fn skirt(cfg: &Cfg, j: &Joints, low: f64) -> Vec<Op> {
    let l = Local(j.pelvis, j.rp, j.s);
    let depth = cfg.pick(0.3, 0.42);
    let cut = cfg.pick(0.4, 0.45);
    let g = Gown {
        rows: vec![[-low, 4.2, 3.75, 0.0, 0.0], [-1.0, 3.75, 3.05, 0.0, 0.0], [1.2, 3.2, 2.45, 0.0, 0.0], [2.4, 2.95, 2.3, 0.0, 0.0]],
        folds: move |a: f64, z: f64| {
            if z > 1.7 {
                return 0.0;
            }
            // each lame rises to its lower edge; the splits lie over the thighs and behind
            let t = (1.7 - z) / 1.15;
            let split = [0.45, -0.45, 1.85, -1.85].map(|w| ((a - w) / 0.055).powi(2)).into_iter().fold(f64::INFINITY, f64::min);
            depth * lap(t - t.floor()) - cut * (-split).exp() * ((0.9 - z) / 0.5).clamp(0.0, 1.0)
        },
        frame: l,
    };
    let mut o = Vec::new();
    for i in 0..4 {
        // rivets
        let z = 0.95 - 1.15 * f64::from(i);
        if z < 0.3 - low || cfg.fdm {
            continue;
        }
        for a in [-52.0, -9.0, 9.0, 52.0, -90.0, 90.0, 140.0, -140.0] {
            o.push(add(Sphere(g.on(a, z, 0.0).0, 0.24), 0.03));
        }
    }
    o.push(add(g.band(-180.0, 180.0, 1.95, 0.12, cfg.pick(0.45, 0.55)), 0.08));
    let (b, n) = g.on(0.0, 1.95, 0.5);
    o.push(add(Ring(b, n, 0.72, cfg.pick(0.3, 0.42)), 0.06));
    o.push(add(g, 0.1));
    o
}

/// Sword held at h, its point along d, `flat` the way a face of the blade looks. blade: length and half width; hilt: length of the grip and half
/// width of the guard. The hand is `hand` mm behind the guard; the back of it toward `back`.
#[allow(clippy::too_many_arguments)]
pub fn sword(cfg: &Cfg, h: V3, d: V3, flat: V3, blade: [f64; 2], hilt: [f64; 2], hand: f64, back: V3) -> Vec<Op> {
    let d = d.unit();
    let n = flat.perp(d);
    let side = d.cross(n);
    let g = h + d * hand; // middle of the guard
    let r = cfg.r_haft(0.44);
    let [len, w] = blade;
    let pts = [(0.0, -w), (0.8 * len, -0.78 * w), (len, 0.0), (0.8 * len, 0.78 * w), (0.0, w)];
    let steel = Plate::new(g, d, side, &pts, cfg.pick(0.95, 1.2)).beveled(cfg.pick(0.42, 0.9), 0.6 * w, &[true, true, true, true, false]).rounded(0.06);
    let mut o = vec![add(steel, 0.05)];
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            o.push(sub(Cone(g + d * 0.8 + n * (0.56 * s), g + d * (0.62 * len) + n * (0.54 * s), 0.2, 0.14), 0.04)); // fuller
        }
    }
    let half = hilt[1];
    o.push(add(curve(&[g - side * half + d * 0.35, g - side * (0.5 * half), g, g + side * (0.5 * half), g + side * half + d * 0.35], &[cfg.pick(0.4, 0.52)]), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(g + side * (s * half) + d * 0.35, cfg.pick(0.5, 0.6)), 0.05));
    }
    let end = g - d * hilt[0];
    o.push(add(Cone(g, end, r, r), 0.06));
    let turns = cfg.choose(9, 5);
    for i in 0..turns {
        o.push(add(Ring(g.lerp(end, (f64::from(i) + 0.6) / f64::from(turns)), (d + side * 0.15).unit(), r, cfg.pick(0.16, 0.26)), 0.05));
    }
    o.push(add(Ellipsoid(end - d * 0.35, v(0.78, 0.55, 0.78), basis(d, n)), 0.06));
    o.extend(grip(cfg, h, d, back, r, 1.0, 1.0));
    o
}

/// Quiver from a up to b with n arrows.
pub fn quiver(cfg: &Cfg, a: V3, b: V3, n: usize) -> Vec<Op> {
    let d = (b - a).unit();
    let m = basis(d, UP);
    let mut o = vec![add(Cone(a, b, 1.0, 1.3), 0.12), add(Ring(b, d, 1.26, cfg.pick(0.3, 0.45)), 0.06), add(Ring(a.lerp(b, 0.35), d, 1.12, cfg.pick(0.27, 0.42)), 0.06)];
    let r = cfg.r_haft(0.32);
    for i in 0..n {
        let w = std::f64::consts::TAU * i as f64 / n as f64;
        let q = m * v(0.72 * w.sin(), 0.72 * w.cos(), 0.0);
        let (p, len) = (b + q - d, 3.2 + 0.7 * (2.3 * i as f64).sin());
        let e = (d + q * 0.05).unit();
        o.push(add(Cone(p, p + e * len, r, r), 0.06));
        for k in 0..3 {
            // feathers
            let t = f64::from(k) * 2.094 + w;
            let f = m * v(t.sin(), t.cos(), 0.0);
            o.push(add(Ellipsoid(p + e * (len - 0.95) + f * 0.34, v(cfg.pick(0.24, 0.4), 0.5, 0.95), basis(e, f)), 0.04));
        }
    }
    o
}

/// Hair drawn tight over the skull l and tied on the crown, the tail falling through these local points.
pub fn topknot(cfg: &Cfg, l: &Local, tail: &[[f64; 3]]) -> Vec<Op> {
    let mut o = vec![add(l.ell([0.0, 0.5, 0.5], [2.08, 2.12, 2.12]), 0.1)];
    let knot = tail[0];
    if !cfg.fdm {
        for a in linspace(-110.0, 110.0, 9) {
            // combed up to the knot
            let (s, c) = a.to_radians().sin_cos();
            let on = |r: f64, z: f64| [2.1 * r * s, 0.5 - 2.14 * r * c * 0.98, 0.5 + 2.12 * z];
            o.push(sub(l.tube(&[on(0.97, 0.22), on(0.8, 0.6), on(0.35, 0.93)], &[0.1, 0.13, 0.1]), 0.05));
        }
    }
    o.push(add(l.cone([knot[0], knot[1] - 0.1, knot[2] - 0.9], knot, 0.8, 0.62), 0.15));
    o.push(add(Ring(l.at(V3(knot)), l.dir(0.0, 0.3, 1.0), 0.6 * l.s, cfg.pick(0.27, 0.4)), 0.05));
    for x in [-0.45, 0.0, 0.45] {
        let p: Vec<[f64; 3]> = tail.iter().enumerate().map(|(i, q)| [q[0] + x * (i as f64 / 2.0).min(1.0), q[1] + 0.2 * x.abs(), q[2]]).collect();
        o.push(add(l.tube(&p, &[0.5, 0.62, 0.55, cfg.pick(0.28, 0.5)]), 0.1));
    }
    o
}
