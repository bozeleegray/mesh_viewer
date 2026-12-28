//! Assassin (#1100), Medium, 25 mm base: a hooded killer crouched astride the ridge of a tiled roof, a light crossbow
//! levelled at someone in the street below, a poisoned shortsword held up and back in the other hand.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, UP, V3, basis, linspace, modulo, v};
use crate::kits::bandit;
use crate::kits::common::{arange, one_piece};
use crate::kits::courtly::{Sheet, crossbow};
use crate::kits::pose::{Joints, Pose, Sides, add_strap, sleeve_folds, surface_ring, torso};
use crate::kits::prims::{Blade, Skirt};
use crate::kits::undead::{even, spline};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube, add, rod, sub};
use crate::{Built, Cfg, Manifold, Result, figure};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SEED: u64 = 1100;
/// Height of the ridge line above the base top, and the fall of the roof per mm.
const RIDGE: f64 = 5.2;
const SLOPE: f64 = 0.42;
/// Center and half sizes of the chimney, and its height above the base top.
const CH: [f64; 2] = [5.1, 6.3];
const CHW: [f64; 2] = [1.9, 1.65];
const CH_TOP: f64 = 12.2;
fn roof_height(ax: f64) -> f64 {
    RIDGE - SLOPE * ax
}

/// The pose, and the height of the ground under the right and the left boot.
fn pose(h: f64) -> (Pose, [f64; 2]) {
    let s = 1.04;
    let foot = |x: f64| h + roof_height(x + 0.55) + 0.14; // sole height on the tiles
    let p = Pose {
        scale: s,
        pelvis: v(0.0, 1.7, h + 13.6),
        pelvis_rot: v(16.0, 0.0, -8.0),
        chest_rot: v(12.0, 0.0, 14.0),
        head_rot: v(-26.0, 2.0, -10.0),
        ankle: Sides(v(-3.6, 3.4, foot(3.6) + 1.25 * s), v(3.3, -4.6, foot(3.3) + 1.25 * s)),
        toe: Sides(v(-0.5, -0.9, 0.0), v(0.22, -1.0, 0.0)),
        knee_pole: Sides(v(-0.9, -0.9, 0.2), v(0.75, -1.0, 0.3)),
        hand: Sides(v(-7.9, 0.4, h + 25.4), v(4.3, -6.0, h + 17.6)),
        elbow_pole: Sides(v(-0.8, 0.7, -0.6), v(0.9, 0.3, -0.7)),
        ..Pose::default()
    };
    (p, [foot(3.6), foot(3.3)])
}

/// Leaf-pointed shortsword: grip center c, blade of length l along ax, flat: normal of the blade.
fn shortsword(cfg: &Cfg, f: &mut Field, c: V3, ax: V3, flat: V3, l: f64) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let n = flat.perp(ax).unit();
    let w = n.cross(ax);
    f.add(rod(c - ax * 1.25, c + ax * 1.2, cfg.r_haft(0.42)), 0.0);
    for t in arange(-1.0, 1.05, fp(0.34, 0.7)) {
        f.add(Ring(c + ax * t, (ax + w * 0.2).unit(), cfg.r_haft(0.42), fp(0.1, 0.12)), 0.04);
    }
    f.add(Sphere(c - ax * 1.6, 0.68), 0.08);
    f.add(Ring(c - ax * 1.6, n, 0.55, 0.2), 0.05);
    let g = c + ax * 1.35;
    let end = |sg: f64| g + w * sg * 1.75 + ax * 0.45;
    f.add(even(&spline(&[end(-1.0), g - w * 0.9, g, g + w * 0.9, end(1.0)], 3), fp(0.34, 0.5)), 0.08);
    for sg in [-1.0, 1.0] {
        f.add(Sphere(end(sg), fp(0.42, 0.56)), 0.05);
    }
    let line = [0.0, 0.3, 0.62, 0.8, 0.93, 1.0].map(|t| g + ax * l * t);
    let t = fp(0.72, 1.15);
    f.add(Blade::new(&line, &[0.72, 0.68, 0.78, 0.74, fp(0.42, 0.6), fp(0.06, 0.52)], t, n), 0.05);
    for sg in [-1.0, 1.0] {
        if !cfg.fdm {
            let o = n * sg * (0.5 * t + 0.1);
            f.sub(rod(g + ax * 0.5 + o, g + ax * l * 0.68 + o, 0.24), 0.05); // fuller
        }
        // poison running to the hilt
        for (x, o, r) in [(0.86, 0.1, 0.3), (0.6, -0.38, 0.26), (0.42, 0.3, 0.3), (0.2, -0.2, 0.26)] {
            let q = g + ax * l * x + w * o + n * sg * (0.5 * t - 0.05);
            f.add(Cone(q, q - ax * 0.9, 0.13, r), 0.06);
        }
    }
}

/// How far a point is from the joints of a wall whose stones are cl long and ch high, odd rows moved by half a stone.
fn joint(s: f64, z: f64, cl: f64, ch: f64) -> f64 {
    let zz = z / ch;
    let row = zz.floor();
    let q = s / cl + 0.5 * modulo(row, 2.0);
    ((0.5 - (zz - row - 0.5).abs()) * ch).min((0.5 - (q - q.floor() - 0.5).abs()) * cl)
}

/// Tiled roof with its ridge along Y, cut to a round brick wall of radius rw.
fn roof_ops(cfg: &Cfg, h: f64, rw: f64) -> Vec<Op> {
    let cfg = *cfg;
    let jit = Rng::new(SEED).uniforms(-0.07, 0.07, 512);
    let (pr, pc) = (2.35, 2.15); // tile gauge and width
    let tiles = move |x: f64, y: f64| {
        let down = x.abs() - 0.6;
        let side = if x > 0.0 { 137.0 } else { 0.0 };
        let mut best = 0.0_f64;
        // each tile lies over the head of the one below: take the higher of the two
        for k in [0.0, 1.0] {
            let row = (down / pr).floor() - k;
            let c = y / pc + 0.5 * modulo(row, 2.0);
            let i = c.floor();
            let a = 2.0 * (c - i) - 1.0;
            let b = (down / pr - row) / 1.42;
            let lim = 1.0 - 0.42 * (1.0 - (1.0 - 0.96 * a * a).sqrt());
            if b < lim && row >= -1.0 {
                let height = 0.12 + 0.5 * b + jit[modulo(row * 31.0 + i * 7.0 + side, 512.0) as usize];
                best = best.max(height * ((0.985 - a.abs()) / 0.07).clamp(0.0, 1.0));
            }
        }
        best
    };
    let house = move |p: V3| {
        let fp = |resin, fdm| cfg.pick(resin, fdm);
        let [x, y, z] = p.0;
        let line = h + roof_height(x.abs());
        let (ch, cl) = (fp(1.05, 1.35), fp(2.3, 2.9));
        let gap = joint(x.atan2(-y) * rw, z - h, cl, ch);
        let brick = 0.34 + fp(0.2, 0.16) * (1.0 - gap / fp(0.2, 0.26)).clamp(0.0, 1.0);
        let board = ((1.05 - (line - z)) / 0.12).clamp(0.0, 1.0); // bargeboard along the verge
        let mut rec = brick * (1.0 - board);
        if y < 0.0 {
            // round window in the front gable
            let z = z - h - 2.0;
            let w = x.hypot(z);
            rec *= 1.0 - ((0.4 - (w - 1.35).abs()) / 0.1).clamp(0.0, 1.0);
            if w < 1.02 && x.abs().min(z.abs()) > fp(0.28, 0.45) {
                rec += 0.45;
            }
        }
        ((z - line - tiles(x, y)) * 0.82).max(x.hypot(y) - rw + rec)
    };
    let caps = move |p: V3| {
        let q = (p[1] + 20.3) / 3.1;
        let d = p[0].hypot(p[2] - h - RIDGE + 0.05) - (1.02 + 0.26 * (q - q.floor()));
        (d * 0.95).max(p[0].hypot(p[1]) - rw)
    };
    vec![
        add(Func(house, v(-rw, -rw, h - 0.7), v(rw, rw, h + RIDGE + 1.0)), 0.0),
        add(Func(caps, v(-1.5, -rw - 0.2, h + RIDGE - 1.6), v(1.5, rw + 0.2, h + RIDGE + 1.5)), 0.05),
    ]
}

/// Brick chimney with a stepped cap and a pot.
fn chimney_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let (c, top) = (*cfg, h + CH_TOP);
    let stack = move |p: V3| {
        let fp = |resin, fdm| c.pick(resin, fdm);
        let (x, y, z) = (p[0] - CH[0], p[1] - CH[1], p[2]);
        let cap = if z > top - 1.1 {
            0.5
        } else if z > top - 1.9 {
            0.25
        } else {
            0.0
        };
        let (dx, dy) = (x.abs() - CHW[0] - cap, y.abs() - CHW[1] - cap);
        let gap = joint(if dx > dy { y } else { x }, z - h, 2.0, fp(1.0, 1.3));
        let g = if cap < 0.4 { fp(0.18, 0.15) * (1.0 - gap / fp(0.17, 0.24)).clamp(0.0, 1.0) } else { 0.0 };
        (dx.max(dy) + g).max((z - top).max(h - 0.5 - z)) * 0.95
    };
    let (ex, ey) = (CHW[0] + 0.7, CHW[1] + 0.7);
    let p = v(CH[0], CH[1], top);
    let mut ops = vec![
        add(Func(stack, v(CH[0] - ex, CH[1] - ey, h - 0.6), v(CH[0] + ex, CH[1] + ey, top + 0.1)), 0.05),
        add(Cone(p + UP * 0.1, p + UP * 1.7, 1.25, 1.1), 0.08),
        add(Ring(p + UP * 2.2, UP, 0.88, 0.42), 0.08),
    ];
    if !cfg.fdm {
        ops.push(sub(rod(p + UP * 1.5, p + UP * 3.4, 0.5), 0.05));
    }
    ops
}

/// The climbing rope: made fast round the chimney, its end running down the tiles.
fn rope(cfg: &Cfg, f: &mut Field, h: f64) {
    let r = cfg.pick(0.36, 0.52);
    let z = h + 6.3;
    let soft = |c: f64| c.abs().powf(0.42).copysign(c);
    let turns: Vec<V3> = linspace(0.0, TAU * 3.25, 118)
        .map(|a| v(CH[0] + (CHW[0] + 0.12) * soft(a.cos()), CH[1] + (CHW[1] + 0.12) * soft(a.sin()), z + 0.68 * a / TAU))
        .collect();
    let mut tail: Vec<V3> = [(9.0, -6.0), (7.9, -4.2), (7.2, -1.6), (7.9, 1.2), (7.3, 4.0)]
        .map(|(x, y): (f64, f64)| v(x, y, h + roof_height(x) + 0.72))
        .to_vec();
    tail.push(turns[0]);
    let lay = |p: V3| 0.06 * (9.0 * (p[0] + 0.8 * p[1] + 1.1 * p[2])).sin();
    f.add(Displace(even(&turns, r), lay, 0.07), 0.05);
    f.add(Displace(even(&spline(&tail, 7), r), lay, 0.07), 0.06);
    let knot = v(CH[0] - 0.3, CH[1] - CHW[1] - 0.45, z + 0.9);
    f.add(Ellipsoid(knot, v(0.75, 0.6, 0.85), M3::ID), 0.1);
    f.add(even(&spline(&[knot, knot + v(-0.5, -0.5, -0.9), knot + v(-0.7, -0.4, -2.0)], 4), r), 0.06);
}

/// The clothed body with the face, up to the leather skirt.
fn body(cfg: &Cfg, f: &mut Field, j: &Joints, ground: [f64; 2]) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let s = j.s;
    let mut ops = torso(j, 0.0, 1.0);
    ops.extend(bandit::torso_extra_ops(j));
    ops.extend(bandit::garment_ops(j, 1.0));
    let mut det = Vec::new();
    for (sx, z) in [(-1.0, ground[0]), (1.0, ground[1])] {
        ops.extend(bandit::leg_ops(j, sx, 1.1));
        ops.extend(bandit::arm_ops(j, sx, 1.12, false));
        let (boot, fine) = bandit::boot_ops(cfg, j, sx, z, 0.62, true, 0.3);
        ops.extend(boot);
        let t = j.toe[sx].with_z(0.0).unit();
        let g = j.ankle[sx].with_z(z + fp(0.2, 0.3) * s);
        let line = [g - t * 0.5 * s, g + t * 1.5 * s, g + t * 2.5 * s];
        det.push(add(Blade::new(&line, &[0.86 * s, s, 0.78 * s], fp(0.4, 0.6) * s, UP), 0.05)); // sole
        det.extend(fine.into_iter().skip(2));
    }
    let (head, face) = bandit::head_ops(cfg, j, true, true, 1.0, 0.0, true);
    ops.extend(head);
    f.apply_ops(&ops);
    let p = j.pelvis;
    let skirt = Skirt {
        flare: 0.34,
        open: (0.1, 0.5),
        folds: (0.12, 10.0),
        hem_amp: 0.12,
        vent: 0.0,
        yaw: -8.0,
        ..Skirt::new(v(p[0], p[1] - 0.2, 0.0), 3.0 * s, 2.35 * s, p[2] + 0.9, p[2] - 2.9 * s, fp(0.85, 1.15))
    };
    f.add(skirt, 0.25);
    det.extend(face);
    f.apply_ops(&det);
    // the mask without its rolled hem, which read as a pair of lips in the hood's shadow
    f.apply_ops(&bandit::mask_ops(cfg, j, -0.12).0[..1]);
    let seam = [v(0.0, -2.92, -0.5), v(0.0, -2.72, -1.2), v(0.0, -2.45, -1.9), v(0.0, -2.0, -2.5)].map(|q| j.on_head(q));
    f.add(even(&spline(&seam, 4), fp(0.17, 0.3)), 0.1);
    for sx in [-1.0, 1.0] {
        // brows drawn down and together
        let brow = [v(sx * 0.2, -2.3, 0.2), v(sx * 0.62, -2.28, 0.36), v(sx * 1.15, -1.98, 0.6)].map(|q| j.on_head(q));
        f.add(Tube::new(&brow, &[fp(0.26, 0.4), fp(0.3, 0.42), fp(0.24, 0.36)], false), 0.08);
    }
}

/// Studs of the leather, the belt with what hangs on it, the bandolier with its vials of poison.
fn leather(cfg: &Cfg, f: &mut Field, j: &Joints) -> Result<()> {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let s = j.s;
    let (rc, rp) = (j.rc, j.rp);
    let pc = |q: V3| j.chest + rc * (q * s);
    let pp = |q: V3| j.pelvis + rp * (q * s);
    let (up_c, up_p, fwd_c) = (rc * UP, rp * UP, rc * v(0.0, -1.0, 0.0));
    let (bax, bo) = (rc * v(0.68, 0.0, 0.73).unit(), j.chest - up_c * 0.5 * s); // the bandolier lies in this plane
    for (i, z) in arange(-4.6, 2.4, fp(1.2, 1.7)).enumerate() {
        let n = cfg.choose(16, 11);
        let c = pc(v(0.0, 0.1, z));
        for k in 0..n {
            let a = TAU * (f64::from(k) + 0.5 * (i % 2) as f64) / f64::from(n);
            let Some(q) = f.surface_point(c, rc * v(a.sin(), -a.cos(), 0.0), 6.5) else { continue };
            let front = (q - bo).dot(fwd_c);
            if front > -1.4 && (q - c).len() < 4.3 * s && (q - bo).dot(bax).abs() > (if front > 0.0 { 1.25 } else { 0.8 }) {
                f.add(Sphere(q, fp(0.28, 0.5)), 0.03);
            }
        }
    }
    let n = cfg.choose(20, 13);
    for k in 0..n {
        // and along the hem of the skirt
        let a = TAU * (f64::from(k) + 0.5) / f64::from(n);
        if let Some(q) = f.surface_point(j.pelvis - UP * 2.0 * s, v(a.sin(), -a.cos(), 0.0), 6.0) {
            f.add(Sphere(q, fp(0.27, 0.5)), 0.03);
        }
    }

    // belt and buckle
    let wc = pp(v(0.0, 0.0, 1.35));
    let fd = rp * v(0.0, -1.0, 0.0);
    let ring = surface_ring(f, wc, up_p, fd, 44, 0.1, 6.0, None);
    add_strap(f, &ring, wc, 0.95 * s, cfg.fdm_min(0.42 * s, 1.0), true, 0.08, 2.5);
    let front = ring.iter().copied().max_by(|a, b| a.dot(fd).total_cmp(&b.dot(fd))).ok_or("no waist")?;
    let m = M3([fd.cross(up_p), fd, up_p]);
    f.add(Cuboid(front + fd * 0.22, v(0.98, 0.42, 0.85), 0.15, m), 0.05);
    if !cfg.fdm {
        f.sub(Cuboid(front + fd * 0.75, v(0.4, 0.35, 0.27), 0.08, m), 0.03);
    }
    // pouch
    let d = (rp * v(0.95, 0.35, 0.0)).unit();
    let q = f.surface_point(pp(v(0.0, 0.0, 0.3)), d, 8.0).ok_or("no left hip")?;
    let m = basis(d, up_p);
    f.add(Cuboid(q + d * 0.4, v(0.95, 1.0, 0.65), 0.35, m), 0.12);
    f.add(Cuboid(q + d * 0.52 + m.0[1] * 0.55, v(1.02, 0.45, 0.68), 0.25, m), 0.05);
    f.add(Sphere(q + d * 1.2 + m.0[1] * 0.2, fp(0.25, 0.5)), 0.04);
    // bolt case
    let d = (rp * v(-1.0, 0.25, 0.0)).unit();
    let q = f.surface_point(pp(v(0.0, 0.0, 0.2)), d, 8.0).ok_or("no right hip")?;
    let ax = (up_p + rp * v(-0.15, 0.55, 0.0)).unit();
    let c = q + d * 0.75;
    f.add(Cone(c - ax * 2.6, c + ax * 1.4, 0.72, 0.95), 0.1);
    for (t, r) in [(-2.2, 0.72), (1.3, 0.92)] {
        f.add(Ring(c + ax * t, ax, r, fp(0.2, 0.34)), 0.05);
    }
    let b = basis(ax, d);
    let n = cfg.choose(5, 3);
    for i in 0..n {
        let a = TAU * f64::from(i) / f64::from(n);
        let o = (b.0[0] * a.cos() + b.0[1] * a.sin()) * fp(0.52, 0.5);
        f.add(Cone(c + ax * 1.2 + o, c + ax * 2.6 + o * 1.25, fp(0.3, 0.5), fp(0.26, 0.5)), 0.03);
    }

    // bandolier with poison vials
    let strap = surface_ring(f, bo, bax, fwd_c, 48, 0.05, 9.0, None);
    add_strap(f, &strap, j.chest, s, cfg.fdm_min(0.4 * s, 1.0), true, 0.08, 2.5);
    for (x, z) in [(-2.05, 1.55), (-0.95, 0.5), (0.2, -0.55), (1.3, -1.6)] {
        let Some(q) = f.surface_point(pc(v(x * 0.5, 0.0, z)), (rc * v(x * 0.35, -1.0, 0.0)).unit(), 6.5) else { continue };
        let o = (q - j.chest).perp(up_c).unit();
        let up = (up_c + rc * v(0.25, 0.0, 0.0)).unit();
        let c = q + o * 0.32;
        f.add(Ellipsoid(c - up * 0.45, v(0.56, 0.56, 0.72), basis(up, o)), 0.05);
        f.add(rod(c + up * 0.1, c + up * 0.75, fp(0.27, 0.5)), 0.06);
        f.add(rod(c + up * 0.75, c + up, fp(0.36, 0.52)), 0.03);
        f.add(Ring(q + o * 0.3 - up * 0.2, up, 0.55, fp(0.14, 0.2)), 0.04);
    }
    Ok(())
}

/// Shoulder guards, bracers, shin guards, sleeve folds, and the sheath of the throwing knives on the left thigh.
fn guards(cfg: &Cfg, f: &mut Field, j: &Joints) -> Result<()> {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let s = j.s;
    let folds = cfg.choose(2, 1);
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (j.sh[sx], j.elbow[sx], j.wrist[sx]);
        let ax = (el - sh).unit();
        let out = v(sx, 0.0, 0.35).perp(ax).unit();
        let m = basis(ax, out);
        for (o, r) in [(0.35, 1.72), (1.25, 1.62), (2.1, 1.48)] {
            let c = sh + ax * o + out * 0.22;
            f.add(Ellipsoid(c, v(r, r, 0.95) * s, m), 0.03);
            for a in [-0.9_f64, 0.0, 0.9] {
                f.add(Sphere(c + (m.0[0] * a.sin() + m.0[1] * a.cos()) * r * s * 0.97 + ax * 0.3, fp(0.24, 0.48)), 0.03);
            }
        }
        let ax = (wr - el).unit();
        let (a, b) = (el + ax * 1.7 * s, wr - ax * 0.15 * s);
        f.add(Cone(a, b, 1.08 * s, 0.82 * s), 0.04);
        let side = ax.cross(UP).unit();
        for t in [0.02, 0.98] {
            f.add(Ring(a + (b - a) * t, ax, (1.08 - 0.26 * t) * s, fp(0.18, 0.3)), 0.05);
        }
        for t in [0.3, 0.55, 0.8] {
            // straps
            let c = a + (b - a) * t;
            f.add(Ring(c, ax, (1.06 - 0.26 * t) * s, fp(0.14, 0.24)), 0.03);
            f.add(Cuboid(c + side * (1.12 - 0.26 * t) * s, v(0.32, 0.32, 0.3), 0.08, basis(ax, side)), 0.03);
        }
        sleeve_folds(f, el, sh, s, folds, s, wr - el);
        let (an, kn) = (j.ankle[sx], j.knee[sx]);
        let ax = (kn - an).unit();
        let front = j.toe[sx].perp(ax).unit();
        let m = basis(ax, front);
        for (t, r) in [(0.42, 0.9), (0.62, 1.0), (0.82, 1.05)] {
            // three overlapping plates down the shin
            f.add(Ellipsoid(an + (kn - an) * t + front * 0.28, v(0.98, 0.95, 1.25) * r * s, m), 0.03);
        }
        let c = kn + front * 0.42 * s + ax * 0.1;
        f.add(Ellipsoid(c, v(0.98, 0.8, 1.02) * s, m), 0.05); // knee cop
        f.add(Sphere(c + front * 0.8 * s, fp(0.3, 0.5)), 0.05);
        for t in [0.45, 0.75] {
            f.add(Ring(an + (kn - an) * t, ax, 0.98 * s, fp(0.17, 0.3)), 0.04);
        }
        sleeve_folds(f, kn, j.hip[sx], 1.18 * s, folds, s, an - kn);
        f.add(Cone(wr, j.hand[sx] - (j.hand[sx] - el).unit() * 0.2, 0.52 * s, 0.6 * s), 0.15);
    }

    let (hp, kn) = (j.hip[1.0], j.knee[1.0]);
    let ax = (kn - hp).unit();
    let out = v(1.0, -0.2, 0.25).perp(ax).unit();
    for t in [0.42, 0.66] {
        let mut ring = surface_ring(f, hp + (kn - hp) * t, ax, out, 22, 0.0, 3.2, None);
        ring.push(*ring.first().ok_or("no thigh")?);
        f.add(even(&ring, fp(0.26, 0.42)), 0.06);
    }
    let q = f.surface_point(hp + (kn - hp) * 0.55, out, 4.0).ok_or("no thigh")?;
    let sd = out.cross(ax);
    let m = M3([sd, out, ax]);
    let deep = fp(0.36, 0.52);
    f.add(Cuboid(q + out * 0.12, v(1.05, deep, 1.45), 0.2, m), 0.06);
    for o in [-0.56, 0.56] {
        let b = q + out * 0.3 + sd * o - ax * 1.35;
        f.add(rod(b, b - ax * 1.35, fp(0.32, 0.52)), 0.04);
        f.add(Sphere(b - ax * 1.55, fp(0.36, 0.52)), 0.04);
    }
    Ok(())
}

/// The hood, its front edge drawn out to a lip that shades the eyes.
fn hood(cfg: &Cfg, f: &mut Field, j: &Joints) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let hs = j.hs;
    let (mut ops, det) = bandit::hood_ops(cfg, j);
    ops.extend(det.into_iter().take(28)); // rim and seam only: the kit's cowl folds would leave pits beside the cloak
    f.apply_ops(&ops);
    bandit::hood_folds(cfg, f, j);
    let lip = |p: V3| {
        let [a, b, c] = (j.rh.inv(p - j.head) / hs).0;
        let peak = 0.3 * (-(a / 0.55).powi(2)).exp() * (-b / 1.5).clamp(0.0, 1.0);
        let q = V3([a / 2.38, (b - 0.25) / (3.1 + peak), (c - 0.15) / (2.42 + 0.6 * peak)]).len();
        let edge = -2.95 + 0.5 * (1.75 - c) - 0.25 * (-(a / 0.6).powi(2)).exp();
        let (skin, front) = ((q - 1.0) * 2.45, (edge - b) * 0.85);
        let shell = (skin.abs() - fp(0.28, 0.47)).max(front).max(b - 0.4).max(-1.9 - c);
        let bead = skin.hypot(front + 0.2) - fp(0.32, 0.5);
        shell.min(bead.max(-1.9 - c)) * hs * 0.9
    };
    let c = j.on_head(v(0.0, -1.0, 0.0));
    f.add(Func(lip, c - V3::splat(4.6), c + V3::splat(4.6)), 0.2);
}

/// The cloak from under the cowl, caught by the wind: a sheet of points.
fn cloak(cfg: &Cfg, f: &mut Field, j: &Joints, h: f64) {
    const NU: usize = 170;
    const NV: usize = 190;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let wide = v(1.0, 0.45, -0.12).unit();
    let gust = v(-0.35, 1.0, 0.35).unit();
    let sheet: Vec<Vec<V3>> = linspace(-1.0, 1.0, NU)
        .map(|u| {
            let top = j.chest + j.rc * (v(4.3 * u, 1.9 - 1.5 * u * u, 2.9 - 0.8 * u * u) * j.s);
            // the middle of the hem is blown back and to the right
            let hem = v(-3.4, 8.7, h + 9.6) + wide * (u * 6.0) + UP * (0.7 * (2.1 * u + 0.6).sin() + 0.9 * u * u);
            let mid = (top + hem) * 0.5 + v(0.2, 1.4, 1.2); // the wind fills it
            let row: Vec<V3> = linspace(0.0, 1.0, NV)
                .map(|w| {
                    let fold = w.powf(1.2) * (0.85 * (7.4 * u + 1.2 * w + 0.4).sin() + 0.3 * (15.0 * u + 2.0 * w + 1.0).sin());
                    top * (1.0 - w).powi(2) + mid * (2.0 * w * (1.0 - w)) + hem * (w * w) + gust * fold
                })
                .collect();
            let torn = 1.0 - 0.1 * ((9.0 * u + 0.5).sin() * 0.5 + 0.5) - 0.07 * (17.0 * u).sin().abs();
            linspace(0.0, 1.0, NV)
                .map(|t| {
                    let k = t * torn * (NV as f64 - 1.0);
                    let i = (k as usize).min(NV - 2);
                    row[i].lerp(row[i + 1], k - i as f64)
                })
                .collect()
        })
        .collect();
    let up = j.rc * UP;
    f.add(Sheet::new(sheet.concat(), fp(0.78, 1.15)), 0.18);
    for side in [0, NU - 1] {
        let edge: Vec<V3> = sheet[side].iter().step_by(10).copied().collect();
        f.add(even(&edge, fp(0.45, 0.6)), 0.08);
    }
    let collar: Vec<V3> = sheet.iter().step_by(8).map(|row| row[2] + up * 0.15).collect();
    f.add(even(&collar, 0.62), 0.45); // rolled seam where it meets the cowl

    // clasp at the throat
    let fwd = j.rc * v(0.0, -1.0, 0.0);
    if let Some(q) = f.surface_point(j.neck - up * j.s, fwd + up * 0.1, 6.0) {
        f.add(Ellipsoid(q, v(0.62, 0.62, 0.4), basis(fwd, up)), 0.05);
        f.add(Ring(q + fwd * 0.2, fwd, 0.55, fp(0.16, 0.26)), 0.04);
    }
}

fn weapons(cfg: &Cfg, f: &mut Field, j: &Joints) {
    let s = j.s;
    let c = j.hand[1.0];
    let aim = v(-0.1, -0.95, -0.32).unit();
    let mut ops = Vec::new();
    crossbow(cfg, &mut ops, c, aim, 1.0);
    f.apply_ops(&ops);
    let side = aim.cross(UP).unit();
    let up = side.cross(aim);
    f.apply_ops(&bandit::grip_ops(cfg, c + up * 0.1, aim, (side * -0.55 - up * 0.8).unit(), 0.5, 0.98 * s, 1.0, 245.0, true));
    let c = j.hand[-1.0];
    let ax = v(-0.3, -0.42, 0.86).unit();
    shortsword(cfg, f, c, ax, v(0.35, -1.0, 0.1), 9.4);
    f.apply_ops(&bandit::grip_ops(cfg, c, ax, v(-1.0, 0.35, 0.1), cfg.r_haft(0.42), s, 1.0, 245.0, true));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (r, h, r_top) = base_dims(DIAM);
    let (p, ground) = pose(h);
    let j = p.solve();
    let e = r + 0.3;
    let mut f = Field::new(v(-e, -e, h - 0.7), v(e, e, h + 38.0), cfg.vox(cfg.pick(0.118, 0.122)));
    body(cfg, &mut f, &j, ground);
    leather(cfg, &mut f, &j)?;
    guards(cfg, &mut f, &j)?;
    hood(cfg, &mut f, &j);
    cloak(cfg, &mut f, &j, h);
    weapons(cfg, &mut f, &j);
    f.apply_ops(&roof_ops(cfg, h, r_top - 0.2));
    f.apply_ops(&chimney_ops(cfg, h));
    rope(cfg, &mut f, h);

    // clip to the base, the higher parts a little less
    f.map(|p, d| {
        let low = ((p[2] - h - 1.0) / 3.0).clamp(0.0, 1.0);
        let d = d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.05) - 0.8 * low);
        if d == 0.0 { 1e-4 } else { d }
    });
    f.fill_voids();
    let man = one_piece(f.to_solid()?, 1.0)?;
    figure(Manifold::batch_union(&[bevel_base(DIAM, cfg), man]), &[("crown", j.crown[2] - h)])
}
