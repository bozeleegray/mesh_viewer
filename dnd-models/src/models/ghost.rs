//! Ghost (#65, realism pass), Medium, 25 mm base: a hooded spectre in a burial shroud gliding forward out
//! of a pool of grave mist, both clawed hands reaching out.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, basis, linspace, rot, smoothstep, v};
use crate::kits::anatomy::field_round;
use crate::kits::limbs::FlatCone;
use crate::kits::monster::bugbear::first_hit;
use crate::kits::parts;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Op, Prim, Sphere, add, smax, smin};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const Z_WAIST: f64 = 19.6;
/// Centre of the figure at height z (above the base top): a gentle forward lean.
fn axis_pt(z: f64) -> V3 {
    v(0.25 * (z / 7.0).sin(), 0.9 - 0.075 * z, z)
}

/// Thickness of the cloth.
fn cloth_t(cfg: &Cfg) -> f64 {
    cfg.pick(1.15, 1.3)
}

/// Hanging skirt shell from Z_WAIST down to a torn hem, in pipe folds whose depth grows toward the hem; it trails
/// behind (+Y) as the ghost glides forward.
struct Skirt {
    hh: f64,
    t: f64,
    jag: f64,
    solid: bool, // FDM: the hollow's rim and ceiling are too thin to slice at 0.4 mm
    nw: Noise2,
    nh: Noise2,
    nj: Noise2,
}

impl Skirt {
    fn new(cfg: &Cfg, hh: f64, seed: u64) -> Skirt {
        let [nw, nh, nj] = [0, 1, 2].map(|i| Noise2::new(1.0, seed + i));
        Skirt { hh, t: cloth_t(cfg), jag: cfg.pick(0.16, 0.0), solid: cfg.fdm, nw, nh, nj }
    }

    /// Fold profile, -1 in a valley to 1 on a ridge, irregularly spaced round the skirt.
    fn fold(&self, th: f64) -> f64 {
        let (s, c) = th.sin_cos();
        let noise = self.nw.at(c * 1.3 + 4.0, s * 1.3 + 4.0);
        let warp = th + 0.2 * (2.0 * th + 1.0).sin() + 0.1 * (3.0 * th + 2.0).sin() + 0.22 * noise;
        (9.0 * warp + 0.35).cos()
    }

    fn frac(z: f64) -> f64 {
        ((Z_WAIST - z) / (Z_WAIST - 4.0)).clamp(0.0, 1.3)
    }

    fn radius(&self, z: f64, th: f64) -> f64 {
        let s = Self::frac(z);
        let g = smoothstep(Z_WAIST - 2.2, Z_WAIST - 4.5, z); // the folds open out under the narrow waist
        let base = 1.85 + 0.4 * g + 1.9 * s.powf(1.4);
        let depth = (0.1 + 0.85 * s.powf(1.1)) * (0.3 + 0.7 * g);
        base + depth * ((0.5 + 0.5 * self.fold(th)).powf(0.6) - 0.45) // rounded ridges, narrow valleys
    }

    fn center(z: f64) -> (f64, f64) {
        let (a, s) = (axis_pt(z), Self::frac(z));
        (a[0], a[1] + 0.9 * s * s) // the skirt trails behind
    }

    /// Hem height (above the base top) round the skirt: higher in front, fold ridges hanging lower as tongues, torn edge.
    fn hem(&self, th: f64) -> f64 {
        let (s, c) = th.sin_cos();
        let p = 0.5 + 0.5 * self.fold(th);
        let tongue = (1.3 + 0.8 * self.nh.at(c * 2.0 + 9.0, s * 2.0 + 9.0)) * smoothstep(0.2, 0.75, p); // blunt, not pointed
        let jag = self.jag * self.nj.at(c * 4.0, s * 4.0);
        4.7 - 1.3 * s - tongue + 0.5 * self.nh.at(c * 1.5, s * 1.5) + jag
    }

    /// Angles of the fold ridges.
    fn ridges(&self) -> Vec<f64> {
        const M: usize = 720;
        let at = |i: usize| -PI + 2.0 * PI * i as f64 / M as f64;
        let p = (0..M).map(|i| self.fold(at(i))).collect::<Vec<_>>();
        (0..M).filter(|&i| p[i] > p[(i + M - 1) % M] && p[i] >= p[(i + 1) % M] && p[i] > 0.8).map(at).collect()
    }
}

impl Prim for Skirt {
    fn bbox(&self) -> (V3, V3) {
        (v(-8.5, -7.5, self.hh + 1.0), v(8.5, 9.0, self.hh + Z_WAIST + 1.0))
    }
    fn at(&self, p: V3) -> f64 {
        let z = p[2] - self.hh;
        let (cx, cy) = Self::center(z);
        let (dx, dy) = (p[0] - cx, p[1] - cy);
        let rho = (dx * dx + dy * dy).sqrt();
        let th = dy.atan2(dx);
        let d_out = (rho - self.radius(z, th)) / 1.5;
        // the hem height changes steeply round the tongues: scale the cut by its slope so it stays a distance
        let e = 0.01;
        let dh = (self.hem(th + e) - self.hem(th - e)) / (2.0 * e) / rho.max(0.5);
        let d_hem = (self.hem(th) - z) / (1.0 + dh * dh).sqrt();
        let d = d_out.max(d_hem).max(z - Z_WAIST);
        if self.solid {
            return d;
        }
        // hollow under the hem, so the edge shows the cloth thickness: the cavity follows the folds inside the shell
        // wall and has a smooth domed ceiling a little above the hem
        let zc = 5.6 - 1.3 * th.sin() - 0.06 * (dx * dx + dy * dy);
        smax(d, -smax(d_out + self.t, z - zc, 0.45), 0.15)
    }
}

/// Tatters continuing each skirt tongue: a tapering strip streaming back and down to the floor.
fn tatter_ops(cfg: &Cfg, sk: &Skirt, hh: f64, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let t = cfg.pick(0.78, 1.3);
    let mut ops = Vec::new();
    let mut ridges = sk.ridges();
    ridges.sort_by(|&a, &b| sk.hem(a).total_cmp(&sk.hem(b)));
    for th in ridges[..4].iter().copied() {
        // the longest tongues reach the floor; the rest end in the torn hem
        let zh = sk.hem(th);
        let r0 = sk.radius(zh + 0.4, th) - t - 0.2; // rooted inside the cloth, not laid flush on it
        let (cx, cy) = Skirt::center(zh + 0.4);
        let rad = v(th.cos(), th.sin(), 0.0);
        let p0 = v(cx + r0 * rad[0], cy + r0 * rad[1], hh + zh + 0.6);
        let trail = v(0.0, 1.0, 0.0); // streaming back
        let reach = rng.uniform(1.6, 2.4);
        let mut end = p0 + rad * reach * 0.8 + trail * rng.uniform(1.6, 2.8) * (0.7 - 0.3 * rad[1]);
        end[2] = hh + 0.25;
        let r_end = end[0].hypot(end[1] - 0.9);
        if r_end > 9.4 {
            // keep the tips on the base top
            let k = 9.4 / r_end;
            (end[0], end[1]) = (end[0] * k, 0.9 + (end[1] - 0.9) * k);
        }
        let mut pts = Vec::new();
        for u in linspace(0.0, 1.0, 7) {
            let mut q = p0 + (end - p0) * u;
            q[2] = p0[2] + (end[2] - p0[2]) * (1.0 - (1.0 - u).powf(1.6)); // falls steeply, then lies on the floor
            q += v(-rad[1], rad[0], 0.0) * 0.35 * (PI * u * 1.5).sin(); // a twist as it streams
            pts.push(q);
        }
        let w0 = rng.uniform(1.5, 1.8);
        for j in 0..pts.len() - 1 {
            let (a, b) = (pts[j], pts[j + 1]);
            let (u0, u1) = (j as f64 / (pts.len() as f64 - 1.0), (j as f64 + 1.0) / (pts.len() as f64 - 1.0));
            let radial = v(a[0], a[1] - 0.9, 0.0).unit();
            let side = if (b - a).unit()[2].abs() > 0.3 { radial.cross((b - a).unit()) } else { UP.cross((b - a).unit()) };
            let wa = w0 * (1.0 - 0.6 * u0.powf(1.3));
            let wb = if j < pts.len() - 2 { w0 * (1.0 - 0.6 * u1.powf(1.3)) } else { cfg.r_feature(0.28) };
            ops.push(add(FlatCone::new(a, b, wa, wb, t, side).rounded(0.3 * t), if j < 2 { cfg.pick(0.15, 0.45) } else { 0.15 }));
        }
    }
    ops
}

/// Three strands of mist twisting round each other inside the skirt, down to a pool on the floor.
fn mist_ops(hh: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    for j in 0..3 {
        let (mut pts, mut rs) = (Vec::new(), Vec::new());
        for u in linspace(0.0, 1.0, 22) {
            let z = 0.6 + 16.0 * u;
            let a = 2.0 * PI * j as f64 / 3.0 + 2.0 * PI * 1.15 * u;
            let c = axis_pt(z);
            let rr = 0.6 + 1.6 * (1.0 - u).powi(4);
            pts.push(v(c[0] + rr * a.cos(), c[1] + rr * a.sin(), hh + z));
            rs.push(1.0 + 1.0 * (1.0 - u).powi(3));
        }
        for k in 0..pts.len() - 1 {
            ops.push(add(Cone(pts[k], pts[k + 1], rs[k], rs[k + 1]), 0.35));
        }
    }
    let c0 = axis_pt(0.0);
    ops.push(add(Ellipsoid(v(c0[0], c0[1], hh + 0.15), v(5.0, 4.8, 0.8), M3::ID), 1.0)); // the pool
    for j in 0..3 {
        // spiral ridges swirled into the pool
        let mut prev = None;
        for u in linspace(0.0, 1.0, 14) {
            let a = 2.0 * PI * j as f64 / 3.0 + 2.6 * u;
            let rr = 1.6 + 4.0 * u;
            let p = v(c0[0] + rr * a.cos(), c0[1] + rr * a.sin(), hh + 0.35 - 0.2 * u);
            if let Some(prev) = prev {
                ops.push(add(Cone(prev, p, 0.5 - 0.15 * u, 0.5 - 0.15 * u), 0.3));
            }
            prev = Some(p);
        }
    }
    ops
}

/// Broken grave marker standing on the crypt floor behind the ghost: a rounded-top slab with its upper right corner
/// snapped off on a slant. The bottom sinks 0.6 mm into the base so it fuses with the flagstones.
fn grave(cx: f64, cy: f64, hh: f64) -> impl Prim {
    let (w, t, top) = (1.7, 0.55, 5.6);
    let slab = move |p: V3| {
        let (x, z) = (p[0] - cx, p[2] - hh); // z: height above the base top
        let side = if z > top { (x * x + (z - top).powi(2)).sqrt() - w } else { (x.abs() - w).max(-0.6 - z) };
        let corner = 0.7 * (x - w * 0.9) + 0.7 * (z - (top - 0.4));
        side.max(corner).max((p[1] - cy).abs() - t)
    };
    let r = w + 0.6;
    Func(slab, v(cx - r, cy - t - 1.0, hh - 1.2), v(cx + r, cy + t + 1.0, hh + top + w + 1.0))
}

/// Gaunt, stooped frame under the shroud.
fn torso_ops(hh: f64) -> Vec<Op> {
    let zz = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    // waist chest hunched upper back neck
    let mut ops = vec![
        add(Ellipsoid(zz(0.0, 0.0, Z_WAIST - 0.6), v(2.45, 1.95, 2.0), M3::ID), 0.0),
        add(Ellipsoid(zz(0.0, -0.45, 20.3), v(2.85, 2.05, 3.2), rot(-12.0, 0.0, 0.0)), 1.0),
        add(Ellipsoid(zz(0.0, 0.75, 21.8), v(2.7, 1.9, 2.6), rot(-10.0, 0.0, 0.0)), 0.9),
        add(Cone(zz(0.0, -0.9, 24.0), zz(0.0, -1.3, 25.6), 1.25, 1.05), 0.6),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(Cone(zz(sx * 0.6, -1.1, 23.9), zz(sx * 3.3, -0.55, 23.3), 0.75, 0.8), 0.6)); // collarbone line
        ops.push(add(Ellipsoid(zz(sx * 3.3, -0.45, 23.0), v(0.85, 0.95, 0.8), M3::ID), 0.5)); // shoulder point
        // shoulder blades
        ops.push(add(Ellipsoid(zz(sx * 1.55, 1.95, 22.0), v(1.2, 0.65, 1.5), rot(-10.0, 0.0, sx * 12.0)), 0.6));
    }
    ops
}

/// Cowl shell (local -Y forward) opened at the front, with a rolled hem along the opening's edge and a deep interior;
/// c the center of the head, r its frame.
fn hood(cfg: &Cfg, c: V3, r: M3) -> impl Prim {
    let part = |q: V3, radii: V3| Ellipsoid(c + r * q, radii, r);
    let outer = part(v(0.0, 0.2, 0.0), v(2.75, 3.0, 3.3));
    let brim = part(v(0.0, -1.5, 1.45), v(2.3, 1.75, 1.7)); // soft brim overhanging the face
    let back = part(v(0.0, 1.3, 1.2), v(2.1, 2.3, 2.2)); // cloth bagging at the back of the head
    let drape = part(v(0.0, 0.9, -2.9), v(3.6, 3.0, 2.3)); // falls onto the shoulders
    let open = part(v(0.0, -3.2, -0.85), v(1.75, 2.5, 2.55));
    let cave = part(v(0.0, -1.0, cfg.pick(-1.0, -1.2)), cfg.choose(v(1.75, 2.05, 1.85), v(1.6, 1.95, 1.65))); // deep shadowed interior
    let r_hem = cfg.pick(0.36, 0.52);
    let (a, b) = (outer.bbox(), drape.bbox());
    let shell = move |p: V3| {
        let o = smin(smin(outer.at(p), brim.at(p), 0.8), back.at(p), 0.9);
        let o = smin(o, drape.at(p), 0.9);
        let (op, cv) = (open.at(p), cave.at(p));
        let d = o.max(-op).max(-cv.max(-op - 0.9));
        let hem = ((o * o + op * op).sqrt() - r_hem).max(-cv - 0.25);
        d.min(hem)
    };
    Func(shell, a.0.min(b.0) - V3::splat(1.0), a.1.max(b.1) + V3::splat(1.0))
}

/// Skull-like face sunk in the hood: hollow orbits with ember points, gaunt cheeks, a gaping jaw.
fn face_ops(cfg: &Cfg, c_head: V3, rr: M3) -> Vec<Op> {
    let c = c_head + rr * v(0.0, -0.4, -0.5);
    let mut ops = parts::small_skull(cfg, c, 0.0, -14.0, 0.0, 0.64, true, None);
    for sx in [-1.0, 1.0] {
        // ember eyes deep in the orbits
        ops.push(add(Sphere(c + rr * v(sx * 0.48, -1.2, -0.22), cfg.r_feature(0.22)), 0.05));
    }
    ops
}

/// Bell sleeve from the shoulder through the elbow to an open cuff, sagging into a droop under the forearm; the cuff is
/// cut across, its edge softly rounded, the mouth open.
fn sleeve(cfg: &Cfg, arm: &Arm, droop: Ellipsoid) -> impl Prim {
    let Arm { sh, el, cuff, d, .. } = *arm;
    let (upper, elbow, fore) = (Cone(sh, el, 1.3, 1.2), Sphere(el, 1.22), Cone(el, cuff, 1.2, 1.85));
    let mouth = Cone(cuff - d * 1.8, cuff + d * 1.2, 0.55, 1.95 - cloth_t(cfg) - 0.45);
    let boxes = [upper.bbox(), elbow.bbox(), fore.bbox(), droop.bbox()];
    let (lo, hi) = boxes.into_iter().reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).expect("four parts");
    let nrm = (d + v(0.0, 0.0, 0.35)).unit(); // the cut face is tilted so the droop hangs lower than the top
    let shell = move |p: V3| {
        let o = smin(smin(upper.at(p), elbow.at(p), 0.5), fore.at(p), 0.5);
        let o = smin(o, droop.at(p), 0.7);
        smax(smax(o, (p - cuff).dot(nrm) - 0.25, 0.3), -mouth.at(p), 0.25)
    };
    Func(shell, lo - V3::splat(1.0), hi + V3::splat(1.0))
}

/// Shoulder, elbow, cuff and direction of the forearm on side sx.
struct Arm {
    sx: f64,
    sh: V3,
    el: V3,
    cuff: V3,
    d: V3,
}

/// The sleeve and its tatters.
fn sleeve_ops(cfg: &Cfg, arm: &Arm) -> (Op, Vec<Op>) {
    let sx = arm.sx;
    let t = cloth_t(cfg);
    let turn = basis(-UP + arm.d * arm.d[2], arm.d);
    let droop = Ellipsoid(arm.el + (arm.cuff - arm.el) * 0.62 + v(0.0, 0.25, -1.05), v(1.35, 1.0, 1.9), turn);
    let low = droop.0 - UP * 0.9; // lowest point of the droop
    let mut det = Vec::new();
    for (j, V3([dx, dy, ll])) in [v(0.3, 0.9, 3.0), v(-0.25, 1.3, 3.6)].into_iter().enumerate() {
        // hanging, drawn back a little
        let a = low + v(sx * dx * 0.5, 0.2 * j as f64, 0.25);
        let b = a + v(sx * dx, dy, -ll); // streaming back and down
        let mid = (a + b) / 2.0 + v(sx * 0.35, -0.35, 0.2);
        let side = v(1.0, 0.0, 0.0);
        det.push(add(FlatCone::new(a, mid, 0.85, 0.62, t, side).rounded(0.3 * t), 0.25));
        det.push(add(FlatCone::new(mid, b, 0.62, cfg.r_feature(0.22), t, side).rounded(0.3 * t), 0.1));
    }
    (add(sleeve(cfg, arm, droop), 0.6), det)
}

/// Bony hand reaching out of the cuff: radius and ulna, carpals, metacarpals with knuckles, four
/// three-jointed fingers (middle ones longest) ending in hooked claws, and a thumb; splayed, grasping.
fn hand_ops(cfg: &Cfg, arm: &Arm) -> Vec<Op> {
    let &Arm { sx, cuff, d, .. } = arm;
    let mm = basis(d, UP); // columns: side, up, forward
    let pp = |q: V3| cuff + mm * q;
    let mut ops = Vec::new();
    for [s, r] in [[-1.0, 0.3], [1.0, 0.27]] {
        // radius and ulna, out of the dark of the cuff
        ops.push(add(Cone(pp(v(s * 0.3, 0.0, -1.4)), pp(v(s * 0.25, 0.05, 0.75)), cfg.r_feature(r), cfg.r_feature(r)), 0.06));
        ops.push(add(Sphere(pp(v(s * 0.3, 0.05, 0.75)), cfg.r_feature(r * 1.25)), 0.06));
    }
    ops.push(add(Ellipsoid(pp(v(0.0, 0.05, 1.15)), v(0.72, 0.36, 0.42), mm), 0.15)); // carpals
    ops.push(add(Ellipsoid(pp(v(0.0, 0.08, 1.75)), v(0.82, 0.24, 0.62), mm), 0.2)); // back of the hand
    let lens = [v(1.05, 0.72, 0.55), v(1.2, 0.82, 0.6), v(1.15, 0.8, 0.58), v(0.92, 0.62, 0.48)];
    for (j, x) in [-0.6, -0.2, 0.2, 0.6].into_iter().enumerate() {
        let xi = x * sx; // index finger on the inner side
        let k0 = pp(v(xi, 0.12, 2.3));
        ops.push(add(Cone(pp(v(xi * 0.6, 0.12, 1.25)), k0, cfg.r_feature(0.22), cfg.r_feature(0.25)), 0.06)); // metacarpal
        ops.push(add(Sphere(k0, cfg.r_feature(0.31)), 0.06)); // knuckle
        let spread = xi * 0.32;
        let V3([l1, l2, l3]) = lens[if sx > 0.0 { j } else { 3 - j }];
        let k1 = k0 + mm * v(spread, 0.3, 1.0).unit() * l1;
        let k2 = k1 + mm * v(spread * 0.5, -0.45, 1.0).unit() * l2;
        let k3 = k2 + mm * v(spread * 0.2, -1.0, 0.75).unit() * l3;
        for (a, b, ra, rb) in [(k0, k1, 0.28, 0.25), (k1, k2, 0.25, 0.23), (k2, k3, 0.23, 0.21)] {
            ops.push(add(Cone(a, b, cfg.r_feature(ra), cfg.r_feature(rb)), 0.05));
            ops.push(add(Sphere(b, cfg.r_feature(rb) * 1.12), 0.05));
        }
        let tip = k3 + mm * v(0.0, -0.75, 0.3);
        ops.push(add(Cone(k3, tip, cfg.r_feature(0.22), cfg.tip(0.07)), 0.04)); // hooked claw
    }
    let th0 = pp(v(-sx * 0.78, -0.08, 1.15)); // thumb on the inner side (the frame's side axis is world +X)
    let th1 = th0 + mm * v(-sx * 0.55, -0.4, 0.85);
    let th2 = th1 + mm * v(-sx * 0.1, -0.55, 0.55);
    ops.push(add(Cone(th0, th1, cfg.r_feature(0.28), cfg.r_feature(0.25)), 0.06));
    ops.push(add(Sphere(th1, cfg.r_feature(0.28)), 0.05));
    ops.push(add(Cone(th1, th2, cfg.r_feature(0.25), cfg.r_feature(0.22)), 0.05));
    ops.push(add(Cone(th2, th2 + mm * v(0.0, -0.55, 0.35), cfg.r_feature(0.21), cfg.tip(0.07)), 0.04));
    ops
}

/// Soft fold standing `out` proud of the surface along points traced from origins along dirs.
fn ridge(f: &mut Field, origins: &[V3], dirs: &[V3], r: f64, out: f64) {
    let rays = origins.iter().zip(dirs);
    let pts = rays.filter_map(|(&o, &d)| Some((first_hit(f, o, d, 7.0)?, d.unit()))).collect::<Vec<_>>();
    for ((a, da), (b, db)) in pts.windows(2).map(|w| (w[0], w[1])) {
        if (b - a).len() > 2.6 {
            continue;
        }
        f.add(Cone(a - da * (r - out), b - db * (r - out), r, r), 0.22);
    }
}

/// Folds of the upper shroud: drape folds from the shoulder points, sag folds from the armpits,
/// catenary cowl folds across the chest and compression folds at the elbows.
fn drape_folds(f: &mut Field, hh: f64, arms: &[Arm]) {
    let ctr = |z: f64| v(axis_pt(z)[0], axis_pt(z)[1], hh + z);
    let mut lines = Vec::new(); // (side, azimuth at the top, z top, azimuth at the bottom, z bottom); azimuth from the front
    for sx in [-1.0, 1.0] {
        for [a0, z0, a1, z1] in [
            [62.0, 22.6, 30.0, 17.4],
            [78.0, 22.2, 55.0, 17.6],
            [94.0, 21.0, 82.0, 17.8],
            [118.0, 22.4, 148.0, 17.6],
            [100.0, 21.8, 118.0, 17.8],
            [140.0, 22.8, 162.0, 18.0],
        ] {
            // front drape folds from the shoulder blades
            lines.push((sx, a0, z0, a1, z1));
        }
    }
    for (sx, a0, z0, a1, z1) in lines {
        let n = 7;
        let os = linspace(0.0, 1.0, n).map(|u| ctr(z0 + (z1 - z0) * u)).collect::<Vec<_>>();
        let ds = linspace(0.0, 1.0, n)
            .map(|u| v(sx * (a0 + (a1 - a0) * u).to_radians().sin(), -(a0 + (a1 - a0) * u).to_radians().cos(), 0.0))
            .collect::<Vec<_>>();
        ridge(f, &os, &ds, 0.3, 0.12);
    }
    // catenary cowl folds hanging across the chest below the face
    for (z0, sag, span) in [(24.4, 0.9, 1.9), (23.4, 1.5, 2.3), (22.4, 2.0, 2.5)] {
        let (mut os, mut ds) = (Vec::new(), Vec::new());
        for u in linspace(-1.0, 1.0, 9) {
            let z = z0 - sag * (1.0 - u * u);
            let c = ctr(z);
            os.push(c);
            ds.push(v(u * span / 3.0, -1.0, 0.1));
        }
        ridge(f, &os, &ds, 0.36, 0.15);
    }
    // compression folds at the elbows and over the forearm
    for &Arm { sx, sh, el, cuff, .. } in arms {
        for (p, ax, a0, a1) in [
            (el + (sh - el) * 0.18, sh - el, 40.0, 200.0),
            (el + (cuff - el) * 0.2, cuff - el, -20.0, 160.0),
            (el + (cuff - el) * 0.42, cuff - el, 10.0, 130.0),
        ] {
            let ax = ax.unit();
            let u = ax.cross(UP).unit();
            let vv = u.cross(ax);
            let ds = linspace(a0, a1, 5).map(f64::to_radians).map(|a| vv * a.cos() + u * a.sin() * sx).collect::<Vec<_>>();
            ridge(f, &[p; 5], &ds, 0.28, 0.11);
        }
        // a long drape fold along the top of the forearm
        let ax = (cuff - el).unit();
        let os = linspace(0.15, 0.85, 5).map(|u| el + (cuff - el) * u).collect::<Vec<_>>();
        ridge(f, &os, &[UP - ax * ax[2]; 5], 0.3, 0.12);
    }
}

/// Soft crumple and a fine weave over the cloth; the mist below the hem stays smooth and billowing.
fn cloth_pass(f: &mut Field, hh: f64, seed: u64) {
    let (n1, n2, n3) = (Noise3::new(1.6, seed), Noise3::new(0.35, seed + 1), Noise3::new(2.4, seed + 2));
    f.ripple(0.6, |p| {
        let z = p[2] - hh;
        let a = axis_pt(z);
        let rho = (p[0] - a[0]).hypot(p[1] - a[1]);
        let mist = smoothstep(7.5, 4.0, z) * smoothstep(2.6, 1.4, rho) + smoothstep(1.3, 0.4, z) * smoothstep(3.2, 4.2, rho);
        let cloth = 0.06 * n1.at(p) + 0.018 * n2.at(p);
        (1.0 - mist) * cloth + mist * 0.14 * n3.at(v(p[0] * 0.8, p[1] * 0.8, p[2] * 0.4))
    });
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 65;
    let diam = 25.0;
    let (_, hh, _) = base_dims(diam);
    let h = cfg.vox(0.11);
    let mut ops = torso_ops(hh);
    let (head_c, head_r) = (v(0.0, -1.15, hh + 28.75), rot(-14.0, 0.0, 0.0));
    ops.push(add(hood(cfg, head_c, head_r), 0.6));
    let arms = [-1.0, 1.0].map(|sx| {
        let [sh, el, cuff] = [v(sx * 3.5, -0.4, hh + 23.0), v(sx * 4.95, -2.95, hh + 21.65), v(sx * 4.15, -5.55, hh + 22.75)];
        Arm { sx, sh, el, cuff, d: (cuff - el).unit() }
    });
    let mut tatters = Vec::new();
    for arm in &arms {
        let (cloth, hanging) = sleeve_ops(cfg, arm);
        ops.push(cloth);
        tatters.extend(hanging);
    }
    let sk = Skirt::new(cfg, hh, seed);
    tatters.extend(tatter_ops(cfg, &sk, hh, seed + 3));
    ops.push(add(sk, 0.5));
    let mut body = mist_ops(hh);
    body.extend(ops);
    let hands = arms.iter().flat_map(|arm| hand_ops(cfg, arm)).collect::<Vec<_>>();
    let face = face_ops(cfg, head_c, head_r);
    let marker = [add(grave(-7.0, -4.0, hh), 0.3)]; // broken marker at the rear left of the crypt floor
    let mut f = field_round(&[&body, &tatters, &hands, &face, &marker], 1.0, hh - 1.0, h);
    f.apply_ops(&body);
    drape_folds(&mut f, hh, &arms);
    f.apply_ops(&tatters);
    cloth_pass(&mut f, hh, seed);
    for part in [&face[..], &hands, &marker] {
        f.apply_each(part);
    }
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let top = f.surface_point(head_c + v(0.0, 0.3, 0.0), UP, 8.0).ok_or("no skin on the hood")?;
    let head_top = top[2] - hh;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("head_top", head_top)])
}
