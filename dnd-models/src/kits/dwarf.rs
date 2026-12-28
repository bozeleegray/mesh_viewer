//! Dwarven faces, braided beards, a riveted skull cap and a wide buckled belt. From `detailed/dwarf.py`.
use crate::Cfg;
use crate::geom::{M3, UP, V3, basis, linspace, v};
use crate::kits::monster::arms::Plate;
use crate::kits::outfit;
use crate::kits::pose;
use crate::kits::pose::Joints;
use crate::kits::prims::{Inter, Plane};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere, add, rod, sub};
use std::f64::consts::PI;

/// The proportions of a dwarf (`DWARF`), for the rest of a pose.
pub fn dwarf() -> pose::Pose {
    pose::Pose { head_scale: 1.16, torso_mul: 0.84, leg_mul: 0.58, arm_mul: 0.8, span_mul: 1.22, ..Default::default() }
}

/// Dwarven face: heavy brow, deep-set eyes, bulbous nose, broad cheekbones, bushy brows. Returns ops.
pub fn dwarf_face_ops(cfg: &Cfg, jt: &Joints) -> Vec<Op> {
    let (hs, rr) = (jt.hs, jt.rh);
    let p = |q: V3| jt.on_head(q);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * hs, rr);
    let mut ops = vec![
        add(e(v(0.0, -1.3, 0.9), v(1.65, 1.0, 0.95)), 0.6),  // forehead into the brow
        add(e(v(0.0, -1.95, 0.45), v(1.45, 0.5, 0.4)), 0.3), // heavy brow ridge
        add(e(v(0.0, -1.3, -1.6), v(1.7, 1.15, 0.95)), 0.4), // broad jaw
        add(Cone(p(v(0.0, -2.2, 0.2)), p(v(0.0, -2.75, -0.7)), 0.28 * hs, 0.42 * hs), 0.15), // nose bridge
        add(Sphere(p(v(0.0, -2.8, -0.75)), 0.5 * hs), 0.15), // bulbous nose tip
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(p(v(sx * 0.38, -2.6, -0.85)), 0.28 * hs), 0.1)); // nostril wings
        ops.push(add(e(v(sx * 1.1, -1.75, -0.45), v(0.7, 0.55, 0.5)), 0.3)); // broad cheekbones
        ops.push(add(e(v(sx * 0.62, -2.12, 0.27), v(0.5, 0.25, 0.17)), 0.1)); // brow shelf over the eye
        ops.push(sub(Sphere(p(v(sx * 0.6, -2.3, -0.1)), 0.3 * hs), 0.1)); // deep-set eye socket
        ops.push(add(Sphere(p(v(sx * 0.6, -2.0, -0.07)), 0.26 * hs), 0.04)); // eyeball, set back
        // jaw angle
        ops.push(add(e(v(sx * 1.15, -1.1, -1.8), v(0.5, 0.8, 0.5)), 0.3));
        // bushy eyebrow: strands fanning out and up
        for j in 0..4 {
            let a = p(v(sx * 0.25, -2.15, 0.55 + 0.03 * (j as f64)));
            let b = p(v(sx * (1.15 - 0.08 * (j as f64)), -1.95 - 0.04 * (j as f64), 0.75 + 0.05 * (j as f64 - 1.5)));
            ops.push(add(rod(a, b, cfg.r_feature(0.14 * hs)), 0.05));
        }
    }
    ops
}

/// Beard over the jaw and chin, with strand grooves running down its front. Applied to f.
pub fn beard_mass(f: &mut Field, jt: &Joints, seed: u64) {
    let p = |q: V3| jt.on_head(q);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * jt.hs, jt.rh);
    f.add(e(v(0.0, -1.75, -1.95), v(1.8, 0.95, 1.05)), 0.4);
    f.add(e(v(0.0, -1.95, -3.0), v(1.6, 0.9, 1.25)), 0.4);
    for sx in [-1.0, 1.0] {
        f.add(e(v(sx * 1.3, -1.3, -1.5), v(0.65, 0.8, 1.2)), 0.4);
    }
    let mut rng = Rng::new(seed + 11);
    let out = (p(v(0.0, -1.0, 0.0)) - p(v(0.0, 0.0, 0.0))).unit();
    for _ in 0..26 {
        let x = rng.uniform(-1.45, 1.45);
        let z0 = rng.uniform(-3.4, -2.0);
        let (o0, o1) = (p(v(x, -1.2, z0)), p(v(x * 0.96, -1.2, z0 - rng.uniform(0.6, 1.1))));
        let q0 = f.surface_point(o0, out, 3.5);
        let q1 = f.surface_point(o1, out, 3.5);
        if let (Some(a), Some(b)) = (q0, q1) {
            if (b - a).len() < 1.8 {
                f.sub(rod(a, b, 0.06), 0.03);
            }
        }
    }
}

/// Alternating-lobe braid along the polyline pts, with a two-band metal ring at each t in rings.
pub fn braid(cfg: &Cfg, f: &mut Field, pts: &[V3], rb: f64, fwd: V3, rings: &[f64]) {
    for i in 0..(pts.len() - 1) {
        let (a_, b_) = (pts[i], pts[i + 1]);
        let l = (b_ - a_).len();
        let nlob = ((l / 0.7) as usize).max(2);
        for j in 0..nlob {
            let c = a_.lerp(b_, (j as f64 + 0.5) / nlob as f64);
            let tilt = if (i * 7 + j) % 2 == 1 { 1.0 } else { -1.0 };
            let dd = (b_ - a_).unit();
            let side_ = dd.cross(fwd).unit();
            f.add(
                Ellipsoid(
                    c + side_ * tilt * 0.12,
                    v(rb * 0.85, rb * 0.62, rb * 0.95),
                    basis((dd + side_ * tilt * 0.6).unit(), fwd),
                ),
                0.08,
            );
        }
    }
    let seg = pts.windows(2).map(|w| (w[0], w[1])).map(|(a, b)| (b - a).len()).collect::<Vec<_>>();
    let total = seg.iter().sum::<f64>();
    for t in rings.iter().copied() {
        let (mut s_, mut i) = (t * total, 0);
        while i < seg.len() - 1 && s_ > seg[i] {
            s_ -= seg[i];
            i += 1;
        }
        let q = pts[i].lerp(pts[i + 1], (s_ / seg[i]).min(1.0));
        let ax = (pts[i + 1] - pts[i]).unit();
        f.add(Ring(q, ax.unit(), rb * 1.05, cfg.r_feature(0.22)), 0.04);
        f.add(Ring(q + ax * 0.3, ax.unit(), rb * 1.05, cfg.r_feature(0.22)), 0.04);
    }
}

/// Rounded riveted skull cap with a brow band; the face stays open. Returns ops.
pub fn skull_cap(cfg: &Cfg, jt: &Joints) -> Vec<Op> {
    let (s, rr) = (jt.hs, jt.rh);
    let p = |q: V3| jt.on_head(q);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    let skull = e(v(0.0, 0.25, 0.6), v(2.55, 2.75, 2.5));
    let cut = Plane(p(v(0.0, 0.0, 0.45)), rr * -v(0.0, 0.15, 1.0).unit());
    let mut ops = vec![add(Inter(skull, cut, cfg.pick(0.06, 0.25) * s), 0.08)];
    let mut band = Vec::new();
    for a in linspace(-PI, PI, 33) {
        let y = 0.25 - 2.75 * a.cos();
        band.push(p(v(2.55 * a.sin(), y, 0.45 - 0.15 * y + 0.12)));
    }
    ops.extend(
        band.windows(2).map(|w| (w[0], w[1])).map(|(a, b)| add(rod(a, b, cfg.r_feature(0.36 * s)), 0.08)).collect::<Vec<_>>(),
    );
    for i in (0..32).step_by(4) {
        let q = band[i];
        ops.push(add(Sphere(q + (q - p(v(0.0, 0.25, 0.62))).unit() * 0.3 * s, cfg.r_feature(0.22 * s)), 0.04));
    }
    ops
}

/// Wide belt with a large buckle (tongue across the hole), laid on the current surface. Returns the
/// belt points.
pub fn wide_belt(cfg: &Cfg, f: &mut Field, jt: &Joints) -> Vec<V3> {
    let (s, pel, rp) = (jt.s, jt.pelvis, jt.rp);
    let width = cfg.fdm_min(1.15, 1.5);
    let wc = v(pel[0], pel[1], pel[2] + 1.45 * s);
    let belt = pose::surface_ring(f, wc, rp * v(0.0, 0.12, 1.0), rp * v(0.0, -1.0, 0.0), 48, 0.1, 7.0, None);
    pose::add_strap(f, &belt, wc, width, cfg.fdm_min(0.45, 1.0), true, 0.1, 2.5);
    if let Some(&front) = belt.iter().min_by(|a, b| a[1].total_cmp(&b[1])) {
        let nq = f.normal(front);
        let uu = UP.cross(nq).unit();
        let mb = M3([uu, nq.cross(uu), nq]);
        f.add(Cuboid(front + nq * 0.3, v(1.0, 0.85, cfg.fdm_min(0.25, 0.5)), 0.12, mb), 0.05);
        f.sub(Cuboid(front + nq * 0.5, v(0.6, 0.45, 0.25), 0.06, mb), 0.03);
        f.add(rod(front + nq * 0.35 - uu * 0.7, front + nq * 0.35 + uu * 0.7, cfg.r_feature(0.14)), 0.03);
    }
    belt
}

/// Dwarven features on a natural head: a broad fleshy nose, a heavy brow with strand-drawn brows, cheeks.
pub fn face_features(cfg: &Cfg, f: &mut Field, jt: &Joints) {
    let (hs, rh) = (jt.hs, jt.rh);
    let p = |q: V3| jt.on_head(q);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * hs, rh);
    f.add(Cone(p(v(0.0, -2.2, 0.15)), p(v(0.0, -2.62, -0.7)), 0.24 * hs, 0.33 * hs), 0.12); // broad nose bridge
    f.add(Sphere(p(v(0.0, -2.66, -0.8)), 0.36 * hs), 0.12); // fleshy tip
    f.add(e(v(0.0, -1.98, 0.47), v(1.32, 0.36, 0.28)), 0.22); // heavy brow
    for sx in [-1.0, 1.0] {
        f.add(e(v(sx * 0.36, -2.42, -0.9), v(0.26, 0.25, 0.2)), 0.08); // nostril wings
        f.add(e(v(sx * 1.05, -1.72, -0.62), v(0.45, 0.38, 0.34)), 0.3); // cheeks
        for j in 0..6 {
            // bushy brows: fine strands swept up and out
            let (j, x0) = (j as f64, 0.2 + 0.17 * j as f64);
            let b0 = p(v(sx * x0, -2.24 + 0.04 * j, 0.42 + 0.02 * j));
            let b1 = p(v(sx * (x0 + 0.4), -2.18 + 0.07 * j, 0.6 + 0.05 * j));
            f.add(Cone(b0, b1, cfg.r_feature(0.12 * hs), cfg.r_feature(0.08 * hs)), 0.04);
        }
    }
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            // a line of concentration between the brows
            f.sub(rod(p(v(sx * 0.12, -2.42, 0.36)), p(v(sx * 0.05, -2.42, 0.7)), 0.045 * hs), 0.03);
        }
    }
}

/// Height of the top edge of a belt of this width.
pub fn belt_top(jt: &Joints, width: f64) -> f64 {
    jt.pelvis[2] + 1.45 * jt.s + 0.5 * width
}

/// Plate hinged at the brow band, hanging beside the cheek to local height z_bot (a long one reaches -1.9).
pub fn cheek_guard(cfg: &Cfg, jt: &Joints, sx: f64, z_bot: f64) -> Op {
    let top = jt.on_head(v(sx * 2.25, -0.6, 0.35));
    let bot = jt.on_head(v(sx * 2.0, if z_bot <= -1.9 { -1.1 } else { -0.9 }, z_bot));
    let down = (bot - top).unit();
    let u = down.cross(jt.rh * v(sx, 0.0, 0.0)).unit();
    let l = (bot - top).len();
    let poly =
        [[-0.75, 0.0], [0.75, 0.0], [0.62, l * 0.7], [0.5, l - 0.25], [0.2, l], [-0.2, l], [-0.5, l - 0.25], [-0.62, l * 0.7]];
    add(Plate::new(top, u, down, &poly, cfg.pick(0.6, 1.0), None, 0.0, None, 0.12), 0.06)
}

/// Where a foot points, on the ground.
fn ahead(jt: &Joints, sx: f64) -> V3 {
    v(jt.toe[sx][0], jt.toe[sx][1], 0.0).unit()
}

/// Reinforced toe cap and an instep strap on a boot of `pose::boot_ops` (ground at height g).
pub fn heavy_boot(cfg: &Cfg, f: &mut Field, jt: &Joints, sx: f64, g: f64) {
    let (s, an, fd) = (jt.s, jt.ankle[sx], ahead(jt, sx));
    let foot = v(an[0], an[1], g) + fd * 1.05 * s;
    f.add(Ellipsoid(foot + fd * 1.55 * s + UP * 0.5 * s, v(0.92, 0.95, 0.55) * s * 1.15, basis(UP, fd)), 0.1);
    f.add(Ring(foot + fd * 0.35 * s + UP * 0.78 * s, fd, 0.92 * s, cfg.r_feature(0.2)), 0.05);
}

/// Plate greave over the shin (a shell round the leg with a raised front ridge and rolled edges) and a poleyn with a fan
/// wing over the knee.
pub fn greaves(cfg: &Cfg, f: &mut Field, jt: &Joints, sx: f64) {
    let (s, kn, an) = (jt.s, jt.knee[sx], jt.ankle[sx]);
    let ax = (kn - an).unit();
    let fd = ahead(jt, sx).perp(ax);
    let l = (kn - an).len();
    let rad_at = |f: &Field, t: f64| f.surface_point(an + ax * l * t, fd, 4.0).map_or(0.9 * s, |q| (q - an - ax * l * t).len());
    let (r0, r1) = (rad_at(f, 0.35), rad_at(f, 0.8));
    let (a, b) = (an + ax * l * 0.3, an + ax * l * 0.9);
    let tg = cfg.pick(0.35, 0.5);
    f.add(Cone(a, b, r0 + tg, r1 + tg), 0.25);
    f.add(Ring(b - ax * 0.05, ax, r1 + tg - 0.05, cfg.r_feature(0.16)), 0.05); // rolled top edge
    f.add(Ring(a + ax * 0.05, ax, r0 + tg - 0.05, cfg.r_feature(0.16)), 0.05);
    let pts: Vec<V3> = linspace(0.32, 0.88, 7).filter_map(|t| f.surface_point(an + ax * l * t, fd, 4.0)).collect();
    if pts.len() > 2 {
        outfit::ridge_line(f, &pts, cfg.r_feature(0.18), 0.05, 1.8);
    }
    let pc = kn + fd * 0.85 * s;
    f.add(Ellipsoid(pc, v(0.95, 1.0, 0.62) * s, basis(fd, ax)), 0.15); // poleyn cop
    let side = ax.cross(fd).unit() * -sx;
    // fan wing
    f.add(Ellipsoid(pc + side * 0.75 * s - fd * 0.25 * s, v(0.7, 0.75, 0.3) * s, basis((fd + side).unit(), ax)), 0.12);
}
