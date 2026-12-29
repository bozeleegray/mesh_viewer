//! Parts of the deer, shared by the Elk, the Giant Elk, the Deer and the Goat: trunk and neck in slices, legs, cloven hooves, head,
//! eyes and ears; and what lives round them: grass and a wren. `s` scales a part from the Elk's size.
use crate::Cfg;
use crate::geom::{M3, UP, V3, basis, linspace, rot, smoothstep, v};
use crate::kits::fur::{catmull, frame_at};
use crate::kits::limbs::limb;
use crate::kits::place::Local;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Sphere, add, sub};
use std::f64::consts::PI;

/// Trunk and neck as slices along a curve through `ctrl`, with (half width, half height) at each of its points.
pub fn torso(ctrl: &[V3], wide: &[(f64, f64)], s: f64) -> Vec<Op> {
    assert_eq!(ctrl.len(), wide.len());
    let (pts, u) = catmull(ctrl, 260);
    let near = |c: &V3| (0..pts.len()).min_by(|&i, &j| (pts[i] - *c).len().total_cmp(&(pts[j] - *c).len())).unwrap_or(0);
    let at: Vec<f64> = ctrl.iter().map(|c| u[near(c)]).collect();
    let slice = |i: usize| {
        let k = at.partition_point(|&a| a <= u[i]).clamp(1, at.len() - 1);
        let t = smoothstep(at[k - 1], at[k], u[i]);
        let mix = |a: f64, b: f64| a + (b - a) * t;
        let r = v(mix(wide[k - 1].0, wide[k].0), 0.9, mix(wide[k - 1].1, wide[k].1));
        let tang = pts[(i + 1).min(pts.len() - 1)] - pts[i.saturating_sub(1)];
        add(Ellipsoid(pts[i], r * s, frame_at(tang)), 0.7 * s)
    };
    (0..pts.len()).step_by(2).map(slice).collect()
}

/// Leg through its joints: shoulder or hip, elbow or knee, wrist or hock, fetlock. `side`: 1 left, -1 right; `lean`: turn of
/// the forearm's muscle about X in degrees.
pub fn leg(&[a, b, c, d]: &[V3; 4], front: bool, side: f64, lean: f64, s: f64) -> Vec<Op> {
    let back = v(0.0, 1.0, 0.0) * s;
    let up = UP * s;
    let ell = |c: V3, r: V3, m: M3, k: f64| add(Ellipsoid(c, r * s, m), k * s);
    let mut ops = Vec::new();
    if front {
        ops.push(ell(a.lerp(b, 0.25) + v(side * 0.2, 0.0, 0.0) * s, v(1.7, 2.6, 3.9), rot(-14.0, 0.0, 0.0), 1.1)); // shoulder
        ops.push(add(limb(&[a, b, c.lerp(b, 0.12), d], &[1.9 * s, 1.65 * s, 0.98 * s, 0.78 * s], 8), 0.8 * s));
        ops.push(ell(b.lerp(c, 0.25), v(1.3, 1.5, 2.3), rot(lean, 0.0, 0.0), 0.8)); // forearm
        ops.push(ell(c, v(0.98, 1.05, 1.15), M3::ID, 0.35)); // knee
    } else {
        ops.push(ell(a.lerp(b, 0.35) + v(side * 0.2, 0.7, 0.0) * s, v(1.9, 3.5, 4.6), rot(-22.0, 0.0, 0.0), 1.2)); // thigh
        ops.push(add(Cone(b, c, 1.95 * s, 1.0 * s), 0.8 * s));
        ops.push(ell(b.lerp(c, 0.35) + back * 0.3, v(1.25, 1.8, 2.1), rot(35.0, 0.0, 0.0), 0.8));
        ops.push(add(Cone(b.lerp(c, 0.4) + back * 1.4, c + back * 0.55 + up * 0.35, 0.6 * s, 0.55 * s), 0.5 * s)); // Achilles
        ops.push(add(Sphere(c + back * 0.3, 0.95 * s), 0.3 * s)); // hock
        ops.push(add(Cone(c, d, 0.95 * s, 0.8 * s), 0.3 * s));
    }
    ops.push(add(Sphere(d, 0.95 * s), 0.3 * s));
    ops
}

/// Cloven hoof with its dewclaws: middle of the sole at c, toes along f, its upper side toward `up`.
pub fn hoof(cfg: &Cfg, c: V3, f: V3, up: V3, fetlock: V3, s: f64) -> Vec<Op> {
    let side = f.cross(up).unit() * s;
    let (f, up) = (f * s, up * s);
    let mut ops = vec![add(Cone(fetlock, c + up - f * 0.1, 0.86 * s, 0.8 * s), 0.3 * s)];
    for t in [-1.0, 1.0] {
        ops.push(add(Cone(c + side * t * 0.42 + up * 0.8 - f * 0.2, c + side * t * 0.4 + up * 0.3 + f * 0.95, 0.66 * s, 0.4 * s), 0.06 * s));
        ops.push(add(Cone(c + side * t * 0.45 + up * 0.2 - f * 0.5, c + side * t * 0.45 + up * 0.2 + f * 0.7, 0.66 * s, 0.56 * s), 0.06 * s));
        ops.push(add(Sphere(fetlock - f * 0.75 + side * t * 0.45 - up * 0.35, cfg.r_feature(0.36 * s)), 0.1 * s));
    }
    ops.push(sub(Cone(c + f * 0.6 + up * 1.0, c + f * 1.7 + up * 0.1, 0.13 * s, 0.2 * s), 0.05 * s));
    ops
}

/// Skull, long muzzle, cheeks and brows, looking along local -y. `jaw`: hinge, end and chin of the lower jaw.
pub fn head(l: &Local, [hinge, end, chin]: [[f64; 3]; 3]) -> Vec<Op> {
    let s = l.s;
    let mut ops = vec![
        add(l.ell([0.0, 0.0, 0.0], [1.6, 2.0, 1.6]), 0.8 * s),
        add(l.cone([0.0, -0.9, -0.1], [0.0, -5.5, 0.0], 1.42, 0.9), 0.5 * s),
        add(l.ell([0.0, -6.1, 0.05], [0.98, 1.0, 0.82]), 0.35 * s),
        add(l.ell([0.0, -2.6, 0.75], [0.75, 2.6, 0.7]), 0.5 * s),
        add(l.cone(hinge, end, 1.0, 0.58), 0.5 * s),
        add(l.ell(chin, [0.68, 0.7, 0.5]), 0.25 * s),
    ];
    for t in [-1.0, 1.0] {
        ops.push(add(l.ell([t * 0.75, -1.0, -0.75], [0.85, 1.6, 1.15]), 0.5 * s));
        ops.push(add(l.ell([t * 1.15, -1.75, 0.95], [0.45, 0.85, 0.32]), 0.3 * s)); // brow
    }
    ops
}

/// Eyes with the dark gland before them, flared nostrils and ears, on a finished head. `ear`: the way the left ear points and
/// the way it opens, in the head's axes.
pub fn face(f: &mut Field, l: &Local, ear: (V3, V3)) {
    let s = l.s;
    for t in [-1.0, 1.0] {
        let o = l.dir(t, -0.18, 0.3);
        if let Some(e) = f.surface_point(l.p(0.0, -1.75, 0.15), o, 4.0 * s) {
            f.sub(Ellipsoid(e, v(0.62, 0.42, 0.3) * s, M3([l.r.0[1], l.r.0[2], o])), 0.12 * s);
            f.add(Sphere(e - o * 0.26 * s, 0.44 * s), 0.03 * s);
        }
        if let (Some(a), Some(b)) = (f.surface_point(l.p(0.0, -2.75, 0.0), o, 4.0 * s), f.surface_point(l.p(0.0, -3.5, -0.15), o, 4.0 * s)) {
            f.sub(Cone(a, b, 0.17 * s, 0.12 * s), 0.06 * s);
        }
        f.sub(l.ell_r([t * 0.72, -6.6, 0.3], [0.24, 0.46, 0.28], rot(0.0, 0.0, t * 35.0)), 0.06 * s);
        let turned = |q: V3| l.dir(t * q[0], q[1], q[2]);
        let (a, d) = (l.p(t * 1.25, 0.7, 0.55), turned(ear.0));
        let m = basis(d, turned(ear.1)); // z: along the ear, y: out of its opening
        let d = d * s;
        f.add(Cone(a - d * 0.4, a + d * 0.8, 0.62 * s, 0.7 * s), 0.3 * s);
        f.add(Ellipsoid(a + d * 2.0, v(1.05, 0.62, 2.0) * s, m), 0.2 * s);
        f.sub(Ellipsoid(a + d * 2.1 + m.0[1] * 0.62 * s, v(0.6, 0.45, 1.4) * s, m), 0.1 * s);
    }
}

/// Wren with its tail cocked and its beak open, feet at p, looking along `dir`.
pub fn wren(cfg: &Cfg, p: V3, dir: V3) -> Vec<Op> {
    let l = Local::new(p + UP * 1.15, basis(UP, -dir), 1.0); // local -y: the way it looks
    let r = cfg.r_feature(0.32);
    let mut ops = vec![
        add(l.cone([0.0, 0.0, -1.2], [0.0, 0.0, 0.0], 0.62, 0.7), 0.2),
        add(l.ell_r([0.0, 0.1, 0.2], [1.15, 1.5, 1.15], rot(-25.0, 0.0, 0.0)), 0.3),
        add(l.sphere([0.0, -1.15, 1.35], 0.92), 0.3),
        add(l.cone([0.0, -1.9, 1.62], [0.0, -2.75, 2.0], r, cfg.tip(0.16)), 0.1),
        add(l.cuboid_r([0.0, 1.75, 1.35], [0.5, 1.15, 0.34], 0.15, rot(58.0, 0.0, 0.0)), 0.25),
    ];
    if !cfg.fdm {
        ops.push(add(l.cone([0.0, -1.85, 1.3], [0.0, -2.65, 1.3], r, 0.16), 0.08)); // the beak is shut on FDM
    }
    for s in [-1.0, 1.0] {
        ops.push(add(l.ell_r([s * 0.95, 0.35, 0.3], [0.35, 1.15, 0.7], rot(-20.0, 0.0, 0.0)), 0.08)); // wings
        ops.push(sub(l.sphere([s * 0.78, -1.55, 1.6], 0.2), 0.03));
    }
    ops
}

/// Tuft of bent grass blades round `c`, a point a little below the ground.
pub fn grass(cfg: &Cfg, c: V3, rng: &mut Rng) -> Vec<Op> {
    let k = cfg.choose(8, 5);
    let blade = |i: i32| {
        let a = 2.0 * PI * (f64::from(i) + rng.uniform(-0.3, 0.3)) / f64::from(k);
        let o = v(a.cos(), a.sin(), 0.0);
        let (h, lean) = (rng.uniform(1.9, 3.3), rng.uniform(0.3, 0.8));
        let root = c + o * 0.28;
        let mid = root + UP * h * 0.6 + o * h * lean * 0.3;
        let tip = mid + UP * h * 0.35 + o * h * lean * 0.7;
        add(limb(&[root, mid, tip], &[cfg.pick(0.52, 0.62), cfg.pick(0.48, 0.58), cfg.pick(0.34, 0.52)], 5), 0.12)
    };
    (0..k).map(blade).collect()
}

/// Antler tine from `root`: it leaves along d0 and bends to d1 over the length len, r0 thick at the root and r1 at the point.
/// Returns its line and the radii along it.
pub fn tine(root: V3, d0: V3, d1: V3, len: f64, r0: f64, r1: f64) -> (Vec<V3>, Vec<f64>) {
    let mut line = vec![root];
    for t in linspace(0.0, 1.0, 8) {
        line.push(line[line.len() - 1] + d0.lerp(d1, t).unit() * (len / 8.0));
    }
    let r = linspace(1.0, 0.0, line.len()).map(|t| r1 + (r0 - r1) * t).collect();
    (line, r)
}
