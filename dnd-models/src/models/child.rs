//! Village Child (#47), Small, 25 mm base: a child waving with the right hand raised high, weight on
//! the right leg, a wooden toy sword held in the left hand with its tip resting on the ground.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, linspace, v, M3, V3};
use crate::kits::biped::rope_ops;
use crate::kits::garb::{cloth_noise, hair_clumps, Dress, Gown, Hair};
use crate::kits::limbs::chain;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::prims::{Diff, Inter, Plane};
use crate::kits::skeleton::tube_op;
use crate::kits::{human, pose};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const CROWN: f64 = 19.3;
/// The cape: its center, half axes, top and hem.
const CAPE_C: V3 = v(-0.1, 0.62, 0.0);
const CAPE_R: [f64; 2] = [2.05, 1.38];
const CAPE_TOP: f64 = 18.1;
const CAPE_BOT: f64 = 8.9;
fn pose(hh: f64) -> (Pose, f64) {
    let s = 0.62;
    let g = hh - 0.15;
    let za = g + 1.0 * s;
    let mut p = Pose {
        scale: s,
        head_scale: 1.56,
        pelvis: v(0.0, 0.2, 0.0),
        pelvis_rot: v(0.0, -5.0, 8.0),
        chest_rot: v(-6.0, 6.0, -6.0),
        head_rot: v(-10.0, -12.0, -8.0),
        ankle: Sides(v(-0.85, 0.5, za), v(1.75, -0.9, za)),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.45, -1.0, 0.0)),
        knee_pole: Sides(v(-0.1, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-4.0, -0.9, hh + 17.6), v(3.0, -1.9, hh + 6.6)),
        elbow_pole: Sides(v(-1.0, 0.4, -0.3), v(1.0, 0.3, -0.5)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.2, hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Child's face: full cheeks, a small snub nose, big eyes with irises, an open smile.
fn face_ops(cfg: &Cfg, jt: &Joints, pp: impl Fn(V3) -> V3) -> [Vec<Op>; 2] {
    let (s, rr) = (jt.hs, jt.rh);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(pp(v(sx * 1.0, -1.7, -1.0)), 0.7 * s), 0.5)); // cheeks
        det.push(add(Sphere(pp(v(sx * 0.62, -2.08, -0.06)), 0.3 * s), 0.05)); // bigger eyeballs
        det.push(sub(Sphere(pp(v(sx * 0.62, -2.37, -0.1)), 0.12 * s), 0.03)); // iris / pupil
                                                                              // raised brows
        det.push(add(Cone(pp(v(sx * 0.35, -2.22, 0.42)), pp(v(sx * 0.9, -2.1, 0.47)), 0.09 * s, 0.09 * s), 0.05));
    }
    ops.push(add(Sphere(pp(v(0.0, -2.42, -0.68)), 0.34 * s), 0.2)); // snub nose tip
                                                                    // open smile: a crescent hollow with the upper lip line
    let pts = linspace(-0.55, 0.55, 7).map(|x| pp(v(x, -2.12 + 0.15 * x * x, -1.48 + 0.3 * x * x))).collect::<Vec<_>>();
    for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
        det.push(sub(Cone(a, b, 0.15 * s, 0.15 * s), 0.05));
    }
    det.push(sub(Ellipsoid(pp(v(0.0, -2.15, -1.6)), v(0.38, 0.25, 0.16) * s, rr), 0.05));
    for sx in [-1.0, 1.0] {
        if !cfg.fdm {
            // smile dimples and upper lids over the big eyes (below the FDM minimum feature)
            det.push(sub(Sphere(pp(v(sx * 0.68, -2.05, -1.38)), 0.1 * s), 0.04));
            det.push(add(Ellipsoid(pp(v(sx * 0.62, -2.12, 0.16)), v(0.32, 0.14, 0.09) * s, rr), 0.04));
        }
    }
    [ops, det]
}

/// Open, waving hand sized for a child figure: palm, four fingers spread in a fan (each at least
/// 0.72 mm thick so they stay distinct and printable), thumb out to the side.
fn waving_hand(cfg: &Cfg, c: V3, fwd: V3, palm: V3, s: f64) -> Vec<Op> {
    let f = fwd.unit();
    let pn = (palm - f * palm.dot(f)).unit();
    let sd = pn.cross(f);
    let mut ops = vec![add(Ellipsoid(c, v(0.95, 0.5, 0.85) * s, M3([sd, pn, f])), 0.2 * s)];
    let rr = cfg.pick(0.36, 0.53).max(0.25 * s);
    for i in 0..4 {
        let x = (-0.62 + 0.41 * i as f64) * s;
        let a = c + sd * x + f * 0.6 * s;
        let dirv = (f + sd * (-0.45 + 0.3 * i as f64)).unit();
        ops.push(add(Cone(a, a + dirv * 1.05 * s - pn * 0.1 * s, rr, rr * 0.95), cfg.pick(0.12 * s, 0.4)));
    }
    ops.push(add(Cone(c - sd * 0.7 * s, c - sd * 1.35 * s + f * 0.5 * s - pn * 0.1 * s, rr, rr * 0.95), cfg.pick(0.14 * s, 0.4)));
    ops
}

/// Toy sword: a whittled stick blade with a point, a cross stick nailed on as the guard, a cloth
/// wrap on the grip. c: grip centre; blade along +axis. Returns ops.
fn toy_sword(cfg: &Cfg, c: V3, axis: V3, flat: V3, s: f64) -> Vec<Op> {
    let ax = axis.unit();
    let nn = (flat - ax * flat.dot(ax)).unit();
    let wd = nn.cross(ax);
    let t = cfg.fdm_min(0.62, 1.05);
    let w = cfg.fdm_min(0.62, 1.05);
    let mm = M3([wd, nn, ax]);
    let g0 = c + ax * 1.05 * s;
    let ll = 7.4 * s;
    // stick point
    let mut ops = vec![
        add(Cuboid(c + ax * (ll / 2.0 - 0.9 * s), v(w * 0.55, t * 0.6, ll / 2.0 + 0.15), 0.18, mm), 0.0),
        add(Cone(g0 + ax * (ll - 2.3 * s), g0 + ax * (ll - 1.0 * s), w * 0.55, 0.2), 0.08),
    ];
    // guard: a cross stick nailed on, with a nail head
    ops.push(add(Cuboid(g0, v(1.55 * s, t * 0.55, 0.36 * s), 0.16, mm), 0.06));
    ops.push(add(Sphere(g0 + nn * t * 0.62, cfg.r_feature(0.2)), 0.03));
    for sg in [-1.0, 1.0] {
        // two more nails, near the ends of the cross stick
        ops.push(add(Sphere(g0 + nn * t * 0.6 + wd * sg * 1.05 * s, cfg.r_feature(0.16)), 0.03));
    }
    // a whittled notch on one edge of the blade, half way up
    ops.push(sub(Sphere(g0 + ax * ll * 0.42 + wd * w * 0.62, 0.22), 0.04));
    // knife facets along the blade and the grain
    for sg in [-1.0, 1.0] {
        for z in linspace(0.6, ll - 3.0, 4) {
            let p0 = g0 + ax * z * s * 0.9 + nn * sg * t * 0.68;
            ops.push(sub(Cuboid(p0 + wd * 0.1, v(w * 0.35, 0.06, 0.5), 0.04, mm), 0.03));
        }
    }
    // cloth wrap on the grip
    for i in 0..4 {
        ops.push(add(Ring(c + ax * (-0.65 + 0.4 * i as f64) * s, (ax + wd * 0.25).unit(), w * 0.62, cfg.r_feature(0.17)), 0.04));
    }
    ops
}

/// The point farthest along d.
fn farthest(pts: &[V3], d: V3) -> V3 {
    pts.iter().copied().max_by(|a, b| a.dot(d).total_cmp(&b.dot(d))).unwrap()
}

fn tunic_details(cfg: &Cfg, f: &mut Field, jt: &Joints) {
    let s = jt.s;
    let (rc, rp) = (jt.rc, jt.rp);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    // twisted rope belt, knot on the left hip with two hanging ends
    let wc = jt.pelvis + rp * (v(0.0, 0.0, 1.55) * s);
    let ring = pose::surface_ring(f, wc, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 36, 0.12, 12.0, None);
    if !ring.is_empty() {
        let pts = [&ring[..], &ring[..1]].concat();
        f.apply_each(&rope_ops(&pts, cfg.pick(0.42, 0.66), 3.0));
        let hip = farthest(&ring, rp * v(1.0, -0.6, 0.0));
        let out = (hip - wc).unit();
        f.add(Sphere(hip + out * 0.2, 0.55), 0.1); // knot
        for (j, dx) in [-0.3, 0.35].into_iter().enumerate() {
            let a = hip + out * 0.3 + rp * v(0.0, dx, 0.0);
            let b = a + out * 0.35 + v(0.0, 0.0, -2.0 - 0.5 * j as f64) + rp * v(0.0, dx * 0.6, 0.0);
            f.apply_each(&rope_ops(&[a, (a + b) / 2.0 + out * 0.15, b], cfg.pick(0.4, 0.66), 3.0));
            f.add(Sphere(b, cfg.r_feature(0.36)), 0.05); // frayed end
            for t in 0..4 {
                let ang = t as f64 * PI / 2.0;
                f.add(Cone(b, b + v(0.25 * ang.cos(), 0.25 * ang.sin(), -0.55), cfg.r_feature(0.15), cfg.r_feature(0.15)), 0.04);
            }
        }
    }
    // drawstring neckline: a rolled collar with a small slit and two tie ends
    let collar = pose::surface_ring(f, jt.neck - up_c * 0.35 * s, up_c, fwd_c, 28, 0.0, 4.0, None);
    for (aa, bb) in collar.iter().copied().zip([&collar[1..], &collar[..1]].concat().iter().copied()) {
        f.add(Cone(aa, bb, cfg.r_feature(0.26), cfg.r_feature(0.26)), 0.12);
    }
    if !collar.is_empty() {
        let front = farthest(&collar, fwd_c);
        f.sub(Cone(front + fwd_c * 0.1, front + fwd_c * 0.1 - up_c * 1.6, 0.14, 0.14), 0.05);
        for sx in [-1.0, 1.0] {
            f.add(
                Cone(
                    front + fwd_c * 0.25,
                    front + fwd_c * 0.35 - up_c * 1.4 + rc * v(sx * 0.35, 0.0, 0.0),
                    cfg.r_feature(0.15),
                    cfg.r_feature(0.15),
                ),
                0.04,
            );
        }
    }
    // a square patch sewn on the tunic front, with stitches
    if let Some(q) = f.surface_point(jt.chest + rc * (v(0.9, 0.0, -2.4) * s), fwd_c, 6.0) {
        let b = basis(fwd_c, up_c).0;
        let mm = M3([b[0], b[2], b[1]]);
        f.add(Cuboid(q + fwd_c * 0.02, v(0.7, cfg.fdm_min(0.3, 0.5), 0.65), 0.12, mm), 0.05);
        for u in linspace(-0.55, 0.55, 5) {
            for vv in [-0.55, 0.55] {
                f.sub(Sphere(q + fwd_c * 0.18 + mm.0[0] * u + mm.0[1] * vv, 0.08), 0.02);
            }
        }
    }
    // wide sleeves: rolled-back cuffs, folds at the elbows
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let ax = (wr - el).unit();
        f.add(Ring(wr - ax * 0.55, ax.unit(), 0.98 * s * 1.05, cfg.r_feature(0.34)), 0.12);
        f.sub(Ring(wr - ax * 0.12, ax.unit(), 0.6, 0.22), 0.08); // sleeve opening round the wrist
        let sd = (ax.cross(v(0.0, 0.0, 1.0)) + V3::splat(1e-06)).unit();
        for i in 0..2 {
            let c0 = el + ax * (0.25 + 0.3 * i as f64);
            f.sub(Ring(c0, (ax + sd * 0.5).unit(), 0.86 * s * 1.32 + 0.04, 0.06), 0.04);
        }
    }
}

/// Grain-sack cape: a shell hung round the shoulders (closed over them, open at the front),
/// flaring and billowing out behind, with tubular folds and a ragged, rolled hem.
fn cape_prim(cfg: &Cfg, seed: u64) -> impl Prim + 'static {
    let t = cfg.pick(1.05, 1.45);
    let hang = |r: f64, up: f64, down: f64, bead: f64| {
        Gown::new(
            Dress {
                c: CAPE_C,
                rx: CAPE_R[0] - r,
                ry: CAPE_R[1] - r,
                z_top: CAPE_TOP - up,
                z_bot: CAPE_BOT - down,
                flare: 0.27,
                folds: (0.12, 9.0),
                hem_amp: 0.25,
                bead,
                back_bulge: 0.9,
            },
            0.22,
            seed + 3,
            0.0,
            (0.0, 0.0),
        )
    };
    let (outer, inner) = (hang(0.0, 0.0, 0.0, cfg.pick(0.26, 0.5)), hang(t, t, 1.5, 0.0));
    let shell = Diff(outer, inner, 0.08);
    let shell = Inter(shell, Plane(v(0.0, 0.95, 0.0), v(0.0, -1.0, 0.0).unit()), 0.15); // open in front of the shoulders
    let (cx, cy) = (CAPE_C[0], CAPE_C[1]);
    let slope = move |p: V3| {
        // the top falls away from the neck over the shoulders instead of a flat shelf
        let r = ((p[0] - cx).powi(2) + (1.3 * (p[1] - cy)).powi(2)).sqrt();
        0.92 * (p[2] - (CAPE_TOP + 0.5 - 0.45 * r))
    };
    let (lo, hi) = shell.bbox();
    Inter(shell, Func(slope, lo, hi), 0.2)
}

fn cape_dir(th: f64) -> V3 {
    v(th.sin(), -th.cos(), 0.0)
}

/// Running stitches above the tunic hem (front half).
fn tunic_extras(f: &mut Field, jt: &Joints) {
    let pel = jt.pelvis;
    let s = jt.s;
    let zb = pel[2] - 3.9 * s;
    for th in linspace(-1.75, 1.75, 30) {
        if let Some(q) = f.surface_point(v(pel[0], pel[1], zb + 0.62), cape_dir(th), 5.0) {
            f.sub(
                Cone(q - v(0.0, 0.0, 0.0) + cape_dir(th + 0.5 * PI) * 0.09, q - cape_dir(th + 0.5 * PI) * 0.09, 0.055, 0.055),
                0.02,
            );
        }
    }
}

/// Freckles over the nose and cheeks: shallow dents on the face surface (resin only).
fn freckles(cfg: &Cfg, f: &mut Field, jt: &Joints, pp: impl Fn(V3) -> V3) {
    if cfg.fdm {
        return;
    }
    let mut rng = Rng::new(470);
    let hs = jt.hs;
    for i in 0..18 {
        let sx = if i % 2 == 1 { -1.0 } else { 1.0 };
        let (x, z) = (sx * rng.uniform(0.2, 1.3), rng.uniform(-1.0, -0.35));
        let tgt = pp(v(x, -2.6, z));
        if let Some(q) = f.surface_point(jt.head, tgt - jt.head, (tgt - jt.head).len() + 0.6) {
            if f.sample(q - (tgt - jt.head).unit() * 0.45) < -0.25 {
                // only on the skin itself: solid behind the point (not on a hair strand over the face)
                f.sub(Sphere(q, 0.075 * hs), 0.02);
            }
        }
    }
}

/// Project pt onto the surface along the ray from origin; push it out by `out`.
fn onto(f: &mut Field, origin: V3, pt: V3, out: f64) -> Option<V3> {
    let d = pt - origin;
    let ll = d.len();
    f.surface_point(origin, d, ll + 0.8).map(|q| q + d / ll * out)
}

fn play_details(cfg: &Cfg, f: &mut Field, jt: &Joints) {
    let s = jt.s;
    let rp = jt.rp;
    let up = v(0.0, 0.0, 1.0);
    let (cx, cy) = (CAPE_C[0], CAPE_C[1]);
    // cape: gathered collar rolled round the back of the neck
    let mut pts = Vec::new();
    for a in linspace(-1.45, 1.45, 15) {
        let (xx, y) = (a.sin() * (CAPE_R[0] + 0.05), a.cos() * (CAPE_R[1] + 0.05));
        pts.push(v(cx + xx, cy + y, CAPE_TOP + 0.15 - 0.45 * xx.hypot(1.3 * y)));
    }
    f.apply_each(&chain(&pts, &[cfg.r_feature(0.3); 15], 0.1));
    for a in linspace(-1.3, 1.3, 9) {
        // gathers below the collar
        let (xx, y) = (a.sin() * (CAPE_R[0] + 0.25), a.cos() * (CAPE_R[1] + 0.25));
        let p0 = v(cx + xx, cy + y, CAPE_TOP - 0.2 - 0.45 * xx.hypot(1.3 * y));
        f.sub(Cone(p0, p0 + v(a.sin() * 0.3, a.cos() * 0.3, -1.1), 0.09, 0.04), 0.04);
    }
    // cape: running stitches above the hem, a darned patch, a sewn-on crown
    for th in linspace(PI - 1.85, PI + 1.85, 34) {
        let d = cape_dir(th);
        let z = CAPE_BOT + 0.85;
        if let Some(q) = f.surface_point(v(cx, cy, z), d, 7.0) {
            if q[1] > 1.15 {
                let tg = cape_dir(th + 0.5 * PI);
                f.sub(Cone(q + tg * 0.1, q - tg * 0.1, 0.06, 0.06), 0.02);
            }
        }
    }
    let q = f.surface_point(v(cx, cy, 14.4), v(0.0, 1.0, 0.0), 7.0);
    if let Some(q) = q {
        let n = v(0.0, 1.0, 0.0);
        let mm = M3([v(1.0, 0.0, 0.0), n, up]);
        let tr = cfg.pick(0.28, 0.6);
        f.add(Cuboid(q + n * 0.02, v(0.8, tr, 0.24), 0.08, mm), 0.04); // crown band
        for (i, x) in [-0.62, 0.0, 0.62].into_iter().enumerate() {
            // three rounded points, sewn flat on the cloth
            let b0 = q - n * 0.12 + v(x, 0.0, 0.15);
            f.add(Cone(b0, b0 + up * (if i == 1 { 0.62 } else { 0.45 }), cfg.pick(0.34, 0.55), cfg.pick(0.3, 0.5)), 0.06);
        }
        for x in linspace(-0.7, 0.7, 6) {
            // stitches along the band
            f.sub(Sphere(q + n * (tr + 0.02) + v(x, 0.0, -0.12), 0.06), 0.02);
        }
    }
    let th = PI - 0.75; // darned patch, lower on the cape's left
    let q = f.surface_point(v(cx, cy, 11.0), cape_dir(th), 7.0);
    if let Some(q) = q {
        let n = cape_dir(th);
        let mm = M3([cape_dir(th + 0.5 * PI), n, up]);
        f.add(Cuboid(q, v(0.6, cfg.fdm_min(0.22, 0.5), 0.55), 0.12, mm), 0.04);
        for u in (if !cfg.fdm { linspace(-0.45, 0.45, 4).collect::<Vec<_>>() } else { Vec::new() }).iter().copied() {
            // cross-hatched darning
            f.sub(Cone(q + n * 0.2 + mm.0[0] * u + up * 0.45, q + n * 0.2 + mm.0[0] * u - up * 0.45, 0.045, 0.045), 0.02);
            f.sub(Cone(q + n * 0.2 + up * u - mm.0[0] * 0.5, q + n * 0.2 + up * u + mm.0[0] * 0.5, 0.045, 0.045), 0.02);
        }
    }
    // cords from the cape's corners, knotted at the breastbone
    let ch = jt.chest;
    if let Some(k0) = f.surface_point(ch + v(0.0, 0.0, 0.75), v(0.0, -1.0, 0.0), 5.0) {
        let knot = k0 + v(0.0, -0.22, 0.0);
        let rr = cfg.pick(0.3, 0.5);
        for sx in [-1.0, 1.0] {
            let c0 = v(sx * 2.0, 0.95, CAPE_TOP - 0.35);
            let mut pts = Vec::new();
            for t in linspace(0.0, 1.0, 9) {
                let b = c0 * (1.0 - t).powi(2) + v(sx * 1.9, -1.2, 17.6) * (2.0 * (1.0 - t) * t) + knot * (t * t);
                let q = if 0.0 < t && t < 1.0 { onto(f, ch, b, 0.18) } else { Some(b) };
                if let Some(q) = q {
                    pts.push(q);
                }
            }
            f.apply_each(&rope_ops(&pts, rr, 3.0));
        }
        f.add(Sphere(knot, 0.42), 0.08);
        for (j, sx) in [-1.0, 1.0].into_iter().enumerate() {
            // two tie ends with frayed tips
            let e = knot + v(sx * 0.35, -0.18, -1.15 - 0.3 * j as f64);
            f.add(Cone(knot, e, cfg.r_feature(0.2), cfg.r_feature(0.2)), 0.04);
            for a in 0..3 {
                let ang = 2.0 * PI * a as f64 / 3.0;
                f.add(
                    Cone(e, e + v(0.18 * ang.cos(), 0.18 * ang.sin() - 0.05, -0.4), cfg.r_feature(0.12), cfg.r_feature(0.12)),
                    0.03,
                );
            }
        }
    }
    // bandage knotted round the scraped left knee
    let (kn, hp, an) = (jt.knee[1.0], jt.hip[1.0], jt.ankle[1.0]);
    let shin = (an - kn).unit();
    let thigh = (hp - kn).unit();
    let side = shin.cross(v(0.0, 1.0, 0.0)).unit();
    for (_, (c, ax, tl)) in
        [(kn + shin * 0.3, shin, 0.35), (kn + thigh * 0.15, (thigh - shin).unit(), -0.4)].into_iter().enumerate()
    {
        let axt = (ax + side * tl).unit();
        f.add(Ring(c, axt.unit(), 0.5, cfg.r_feature(0.16)), 0.06);
    }
    if let Some(ko) = f.surface_point(kn, side, 3.0) {
        f.add(Sphere(ko + side * 0.12, 0.33), 0.05);
        for (j, dz) in [-0.25, 0.2].into_iter().enumerate() {
            f.add(
                Cone(
                    ko + side * 0.2,
                    ko + side * 0.55 + shin * (0.75 + 0.25 * j as f64) + v(0.0, -0.1 * j as f64, dz * 0.3),
                    cfg.r_feature(0.15),
                    cfg.r_feature(0.15),
                ),
                0.03,
            );
        }
    }
    // patch on the raised right elbow
    let (el, sh, wr) = (jt.elbow[-1.0], jt.sh[-1.0], jt.wrist[-1.0]);
    let out = (el - (sh + wr) / 2.0).unit();
    if let Some(q) = f.surface_point(el, out, 3.0) {
        if !cfg.fdm {
            // stitched outline below the FDM minimum feature
            let mm = basis(out, wr - el); // columns: across, along the forearm, normal
            let corners = [[-0.5, -0.55], [0.5, -0.55], [0.5, 0.55], [-0.5, 0.55]]
                .into_iter()
                .map(|[u, vv]| q + mm.0[0] * u + mm.0[1] * vv)
                .collect::<Vec<_>>();
            for (c0, c1) in corners.iter().copied().zip([&corners[1..], &corners[..1]].concat().iter().copied()) {
                f.sub(Cone(c0, c1, 0.06, 0.06), 0.02); // the patch's edge
            }
            for u in linspace(-0.36, 0.36, 4) {
                for vv in [-0.4, 0.4] {
                    f.sub(Sphere(q + mm.0[0] * u + mm.0[1] * vv, 0.06), 0.02);
                    f.sub(Sphere(q + mm.0[1] * u + mm.0[0] * vv * 0.85, 0.06), 0.02);
                }
            }
        }
    }
    // slingshot tucked behind the rope belt, front right
    let wc = jt.pelvis + rp * (v(0.0, 0.0, 1.55) * s);
    let d = (rp * v(-0.55, -0.83, 0.0)).unit();
    let q = f.surface_point(wc, d, 6.0);
    if let Some(q) = q {
        let rh = cfg.r_haft(0.3);
        let sd = d.cross(up).unit();
        let (h0, j0) = (q + d * 0.3 - up * 1.5, q + d * 0.48 + up * 0.75);
        f.add(Cone(h0, j0, rh, rh * 1.05), 0.05);
        f.add(Sphere(h0, rh * 1.05), 0.04);
        let mut tips = Vec::new();
        for sg in [-1.0, 1.0] {
            let tp = j0 + (sd * sg * 0.55 + up * 0.85 + d * 0.15).unit() * 1.15;
            f.add(Cone(j0, tp, rh, rh * 0.9), 0.06);
            f.add(Sphere(tp, rh * 1.05), 0.03); // knob where the band is tied
            tips.push(tp);
        }
        let pouch = (tips[0] + tips[1]) / 2.0 + d * 0.55 - up * 0.85;
        for tp in tips.iter().copied() {
            f.add(Cone(tp + d * 0.1, pouch, cfg.r_feature(0.13), cfg.r_feature(0.13)), 0.03);
            // cord band sagging to the pouch
        }
        f.add(Ellipsoid(pouch, v(0.45, 0.34, 0.36), basis(d, up)), 0.05);
        for z in linspace(-1.2, 0.0, 4) {
            // whittled grip: shallow rings
            f.sub(Ring(q + d * 0.32 + up * (z - 0.1), up.unit(), rh + 0.03, 0.05), 0.02);
        }
    }
    // drawstring marble bag at the right hip
    let d2 = (rp * v(-1.0, -0.55, 0.0)).unit();
    if let Some(q) = f.surface_point(wc, d2, 6.0) {
        let neck = q + d2 * 0.6 - up * 0.55;
        let body = neck - up * 1.0 + d2 * 0.25;
        f.add(Ellipsoid(body, v(0.8, 0.7, 0.85), basis(up, d2)), 0.12);
        f.add(Cone(neck - up * 0.25, neck + up * 0.28, 0.42, 0.3), 0.08); // gathered neck
        f.add(Ring(neck, up.unit(), 0.34, cfg.r_feature(0.12)), 0.03); // drawstring
                                                                       // loop to the belt
        f.add(Cone(neck + d2 * 0.1, q + d2 * 0.12 + up * 0.15, cfg.r_feature(0.14), cfg.r_feature(0.14)), 0.03);
        let sb = up.cross(d2);
        for [a, z] in [[-0.5_f64, -0.1_f64], [0.4, 0.15], [0.0, -0.45]] {
            // marbles pressing out the cloth
            let dd = (d2 * a.cos() + sb * a.sin()).unit();
            f.add(Sphere(body + dd * 0.68 + up * z, 0.24), 0.12);
        }
    }
}

/// Spinning top on its side, three marbles, a weed tuft between the cobbles.
fn base_props(cfg: &Cfg, hh: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    let c = v(6.3, 2.4, hh + 0.72);
    let ax = v(0.85, 0.4, -0.28).unit();
    let mm = basis(ax, v(0.0, 0.0, 1.0));
    ops.push(add(Ellipsoid(c, v(0.95, 0.95, 0.5), mm), 0.1)); // the top's body
    ops.push(add(Cone(c, c + ax * 1.35, 0.85, 0.22), 0.12)); // cone to the point
    ops.push(add(Cone(c - ax * 0.3, c - ax * 1.25, cfg.r_haft(0.3), cfg.r_haft(0.3)), 0.06)); // spindle
    ops.push(add(Sphere(c - ax * 1.3, cfg.r_haft(0.33)), 0.04));
    for z in [-0.15_f64, 0.2, 0.55] {
        ops.push(sub(Ring(c + ax * z, ax.unit(), 0.9 - 0.45 * z.max(0.0), 0.055), 0.02));
        // turned rings
    }
    for [x, y] in [[3.1, -7.7], [4.05, -8.15], [-3.7, -6.9]] {
        ops.push(add(Sphere(v(x, y, hh + 0.32), cfg.pick(0.48, 0.62)), 0.06));
    }
    let root = v(-7.6, 3.6, hh + 0.05);
    for i in 0..7 {
        // dandelion growing between the cobbles: a rosette of toothed leaves on the ground
        let a = 2.0 * PI * i as f64 / 7.0 + 0.3;
        let o = v(a.cos(), a.sin(), 0.0);
        let c = root + o * 1.0 + v(0.0, 0.0, 0.12);
        ops.push(add(Ellipsoid(c, v(1.05, 0.42, cfg.pick(0.34, 0.6)), basis(v(0.0, 0.0, 1.0), v(0.0, 0.0, 1.0).cross(o))), 0.12));
        for t in (if cfg.fdm { &[][..] } else { &[-0.45, 0.1, 0.6] }).iter().copied() {
            // teeth notched along each leaf's edges
            for sg in [-1.0, 1.0] {
                ops.push(sub(Sphere(c + o * t + v(0.0, 0.0, 1.0).cross(o) * sg * 0.52, 0.16), 0.03));
            }
        }
    }
    let tipd = root + v(0.5, -0.2, 3.1);
    ops.extend([tube_op(&[root, root + v(0.15, 0.0, 1.6), tipd], cfg.r_haft(0.3), cfg.r_haft(0.3), 0.06)]); // stalk
    ops.push(add(Sphere(tipd + v(0.05, 0.0, 0.45), 0.75), 0.15)); // seed head clock
    let mut rng = Rng::new(5);
    for _ in 0..26 {
        let vv = rng.normal3(0.0, 1.0).unit();
        ops.push(sub(Sphere(tipd + v(0.05, 0.0, 0.45) + vv * 0.82, 0.14), 0.03));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 47;
    let diam = 25.0;
    let (_, hh, _) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.072, 0.075));
    let (p, g) = pose(hh);
    let jt = p.solve();
    let (s, hs) = (jt.s, jt.hs);
    let mut rng = Rng::new(seed);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(pose::torso(&jt, 0.3, 1.0));
    let (_, _) = (jt.rc, jt.rp);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.32, false));
        ops.extend(pose::leg(&jt, sx, 0.86));
        let (b, d) = human::bare_foot_ops(cfg, jt.ankle[sx], jt.toe[sx], g + 0.05, s * 1.05, 1.0);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = pose::head(cfg, &jt, true, false, 0.92, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    let [fo, fd] = face_ops(cfg, &jt, pp);
    let hair = hair_clumps(
        cfg,
        pp,
        hs,
        &mut rng,
        &Hair { n: 85, whorl: v(0.5, 0.9, 2.1), length: (0.95, 1.6), r0: 0.38, lift: 0.16, fringe: !cfg.fdm },
    );
    // tunic skirt: loose, knee length, ragged hem
    let pel = jt.pelvis;
    let wz = pel[2] + 1.6 * s;
    let tunic = Gown::new(
        Dress {
            c: v(pel[0], pel[1], 0.0),
            rx: 3.35 * s,
            ry: 2.65 * s,
            z_top: wz,
            z_bot: pel[2] - 3.9 * s,
            flare: 0.3,
            folds: (0.14, 9.0),
            hem_amp: 0.2,
            bead: cfg.pick(0.3, 0.5),
            back_bulge: 0.0,
        },
        0.15,
        seed,
        0.0,
        (0.0, 0.0),
    );
    let cape = cape_prim(cfg, seed);
    // waving right hand, toy sword in the left
    let rh = jt.hand[-1.0];
    let wave = waving_hand(cfg, rh + v(-0.05, 0.0, 0.3), v(-0.3, -0.05, 1.0).unit(), v(0.0, -1.0, 0.1), s * 1.15);
    let lh = jt.hand[1.0];
    let tip = v(lh[0] + 1.6, lh[1] - 3.2, g + 0.35);
    let s_ax = (tip - lh).unit();
    let (fb_l, fd_l) = pose::fist(cfg, lh, -s_ax, v(0.9, 0.2, 0.3), s * 1.1);
    let sword = toy_sword(cfg, lh, s_ax, v(1.0, 0.0, 0.25), 1.0);
    // dropped wooden ball on the street
    let ball = vec![add(Sphere(v(-5.4, -5.0, hh + 0.95), 1.15), 0.2)];
    let props = base_props(cfg, hh);
    let (mut lo, mut hi) = (tunic.bbox().0.min(cape.bbox().0), tunic.bbox().1.max(cape.bbox().1));
    for list in [&ops, &det, &fo, &fd, &hair, &wave, &fb_l, &sword, &ball, &props] {
        for q in list.iter().filter(|o| !o.cut) {
            (lo, hi) = (lo.min(q.prim.bbox().0), hi.max(q.prim.bbox().1));
        }
    }
    let (mut lo, hi) = (lo - V3::splat(1.0), hi + V3::splat(1.0));
    lo[2] = lo[2].max(hh - 1.0);
    let mut f = Field::new(lo, hi, h);
    f.apply_ops(&ops);
    f.add(&tunic, 0.35);
    let mut clear = vec![(jt.head, 2.9 * hs), (rh, 1.2), (lh, 1.0)];
    clear.extend([-1.0, 1.0].into_iter().flat_map(|sx| [(jt.ankle[sx], 1.6), (jt.knee[sx], 1.4)]));
    cloth_noise(&mut f, seed, 0.04, 1.0, &clear);
    f.apply_each(&fo);
    f.apply_each(&det);
    f.apply_each(&fd);
    f.apply_each(&hair);
    tunic_details(cfg, &mut f, &jt);
    tunic_extras(&mut f, &jt);
    freckles(cfg, &mut f, &jt, pp);
    f.add(&cape, 0.12);
    play_details(cfg, &mut f, &jt);
    f.apply_each(&wave);
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    f.apply_each(&sword);
    f.apply_each(&ball);
    f.apply_each(&props);
    // wood grain on the ball
    for a in [0.0_f64, 1.0, 2.1] {
        let c0 = v(-5.4, -5.0, hh + 0.95);
        f.sub(Ring(c0, v(a.cos(), a.sin(), 0.4).unit(), 1.15, 0.06), 0.03);
    }
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let crown = jt.crown[2] - hh;
    let base = textured_base(diam, Style::Cobblestone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", crown)])
}
