//! Kitsune, Small, 25 mm base: the nine-tailed fox spirit of Japanese folklore sitting on a shrine
//! rock, chest out, its head turned with a sly half-open mouth, one fore paw laid on its star ball
//! (hoshi no tama), and its nine tails fanned behind it in two ranks, the tips curling like flames.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::claws::flame_ops;
use crate::kits::common::gradient;
use crate::kits::limbs::{chain, FlatCone};
use crate::kits::spinefur::{Hair, Spines};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Sphere};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::TAU;
use std::sync::Arc;

const DIAM: f64 = 25.0;
const SEED: u64 = 9009;
/// Top of the shrine rock above the base top.
const ROCK_H: f64 = 1.9;

type Line = (Vec<V3>, Vec<f64>);

/// n points of the Catmull-Rom curve through ctrl, with radii interpolated along it.
fn spline(ctrl: &[V3], radii: &[f64], n: usize) -> Line {
    let m = ctrl.len() - 1;
    let mut c = vec![ctrl[0] * 2.0 - ctrl[1]];
    c.extend(ctrl);
    c.push(ctrl[m] * 2.0 - ctrl[m - 1]);
    let knots: Vec<f64> = (0..=m).map(|i| i as f64).collect();
    linspace(0.0, m as f64, n)
        .map(|t| {
            let i = (t as usize).min(m - 1);
            let u = t - i as f64;
            let (p0, p1, p2, p3) = (c[i], c[i + 1], c[i + 2], c[i + 3]);
            let (s, e) = (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3, p1 * 3.0 - p0 - p2 * 3.0 + p3);
            ((p1 * 2.0 + (p2 - p0) * u + s * (u * u) + e * u.powi(3)) * 0.5, interp(t, &knots, radii))
        })
        .unzip()
}

/// A limb: its cones, and its line for the hair.
fn limb(ops: &mut Vec<Op>, hair: &mut Spines, ctrl: &[V3], radii: &[f64], up: V3) {
    let (pts, rs) = spline(ctrl, radii, 36);
    ops.extend(chain(&pts, &rs, 0.08));
    comb(hair, &pts, up);
}

fn comb(hair: &mut Spines, pts: &[V3], up: V3) {
    pts.iter().zip(gradient(pts)).for_each(|(&p, t)| hair.push(p, t, up.unit()));
}

/// A flat pointed lock of fur.
fn lock(cfg: &Cfg, base: V3, tip: V3, r: f64, side: V3) -> FlatCone {
    let t = cfg.pick(0.85, 1.15);
    FlatCone::new(base, tip, r, cfg.choose(0.3, 0.45), t, side).rounded(0.25 * t)
}

/// Mid point, upper point and tip of a tail relative to the base top; x is mirrored for the right-hand tails.
type Spec = [[f64; 3]; 4];
/// The far rank: the center tail and two pairs.
const BACK: [Spec; 3] = [
    [[0.0, 6.8, 8.5], [0.5, 7.4, 14.6], [-0.4, 7.0, 18.4], [-1.9, 6.2, 20.2]],
    [[3.4, 6.6, 7.6], [5.4, 6.8, 12.6], [5.0, 6.4, 16.6], [3.6, 5.6, 18.4]],
    [[5.6, 5.6, 4.4], [8.4, 5.2, 8.4], [8.3, 4.6, 12.4], [6.9, 3.8, 14.6]],
];
/// The near rank, in the gaps.
const FRONT: [Spec; 3] = [
    [[2.0, 4.8, 8.0], [2.9, 5.0, 12.0], [2.4, 4.4, 14.8], [1.2, 3.4, 16.0]],
    [[4.8, 4.2, 5.4], [7.0, 3.8, 9.4], [7.2, 3.2, 12.0], [6.0, 2.2, 13.4]],
    [[5.4, 4.0, 2.4], [8.3, 2.8, 3.8], [9.3, 1.4, 6.4], [8.4, 0.2, 8.4]],
];

/// The nine tails.
fn tails(cfg: &Cfg, g: f64) -> Vec<Line> {
    let root = v(0.0, 3.3, g + 3.0);
    let pairs = |a: &'static [Spec]| a.iter().flat_map(|t| [(t, -1.0), (t, 1.0)]);
    let specs = std::iter::once((&BACK[0], 1.0)).chain(pairs(&BACK[1..])).chain(pairs(&FRONT));
    specs
        .enumerate()
        .map(|(i, (spec, sx))| {
            let mut ctrl = vec![root + v(if spec[0][0] == 0.0 { 0.0 } else { sx * 0.4 }, 0.0, 0.0)];
            ctrl.extend(spec.map(|[x, y, z]| v(sx * x, y, g + z)));
            let fat = if i < 5 { 1.0 } else { 0.92 };
            spline(&ctrl, &[0.8, 1.1 * fat, 1.55 * fat, 1.15 * fat, cfg.r_feature(0.22)], 64)
        })
        .collect()
}

/// Long grooves twisting up a tail, dividing it into locks; they stop short of the pale tip.
fn tail_locks((pts, rs): &Line, phase: f64) -> Vec<Op> {
    let n = pts.len() as f64;
    let tang = gradient(pts);
    let r_cut = 0.16;
    let mut ops = Vec::new();
    for k in 0..6 {
        let line: Vec<V3> = ((n * 0.14) as usize..(n * 0.72) as usize)
            .map(|i| {
                let t = tang[i].unit();
                let u = t.cross(v(0.0, 1.0, 0.0)).unit();
                let w = t.cross(u);
                let a = phase + TAU * k as f64 / 6.0 + 1.7 * i as f64 / n;
                pts[i] + (u * a.cos() + w * a.sin()) * (rs[i] + r_cut * 0.45)
            })
            .collect();
        ops.extend(line.windows(2).map(|w| sub(rod(w[0], w[1], r_cut), 0.2)));
    }
    ops
}

/// The head, and the details applied after the fur; local frame -y forward, +z up.
fn head(cfg: &Cfg, hc: V3, r: M3) -> (Vec<Op>, Vec<Op>) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let at = Local { c: hc, r, s: 1.18 };
    let p = |x, y, z| at.p(v(x, y, z));
    let mut ops = vec![
        add(at.ball(v(0.0, 0.15, 0.15), v(1.75, 1.7, 1.55)), 0.3), // skull
        add(at.ball(v(0.0, -0.9, -0.3), v(1.25, 1.3, 1.0)), 0.5),  // stop and upper cheeks
        add(Cone(p(0.0, -1.0, -0.2), p(0.0, -3.3, -0.55), 1.05, 0.55), 0.4), // muzzle
        add(at.ball(v(0.0, -2.0, 0.02), v(0.42, 1.4, 0.3)), 0.3),  // bridge
        add(Cone(p(0.0, -0.6, -1.15), p(0.0, -2.75, -1.48), 0.68, 0.42), 0.2), // jaw
    ];
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        // cheek and brow
        ops.push(add(at.ball(v(sx * 0.95, -0.55, -0.55), v(0.85, 0.8, 0.72)), 0.4));
        ops.push(add(at.ell(v(sx * 0.72, -1.15, 0.55), v(0.62, 0.45, 0.3), rot(0.0, sx * -24.0, sx * 22.0)), 0.25));
    }
    // mouth: a gap between muzzle and jaw, turned up at the corners
    if !cfg.fdm {
        det.push(sub(at.ell(v(0.0, -2.75, -1.13), v(1.1, 1.35, 0.13), rot(-6.0, 0.0, 0.0)), 0.1));
    }
    for sx in [-1.0, 1.0] {
        det.push(sub(Cone(p(sx * 0.95, -1.55, -0.98), p(sx * 1.35, -0.85, -0.6), 0.16, 0.1), 0.08));
        // slanted eyes: a socket, an eyeball, an upright slit
        let eye = v(sx * 0.82, -1.3, 0.1);
        let re = rot(0.0, sx * -28.0, sx * 30.0);
        det.push(sub(at.ell(eye, v(0.56, 0.42, 0.36), re), 0.08));
        det.push(add(at.ell(eye + v(-sx * 0.04, 0.16, 0.0), v(0.45, 0.38, 0.27), re), 0.04));
        let front = eye + v(sx * 0.1, -0.24, 0.0);
        det.push(sub(rod(at.p(front + UP * 0.24), at.p(front - UP * 0.24), 0.1), 0.02));
        // fangs
        let (ra, rb) = (cfg.choose(0.34, 0.5), cfg.choose(0.3, 0.45));
        det.push(add(Cone(p(sx * 0.36, -2.75, -0.8), p(sx * 0.38, -2.8, -1.25), ra, rb), 0.03));
    }
    det.push(add(at.ball(v(0.0, -3.55, -0.42), v(0.48, 0.36, 0.36)), 0.15)); // nose
    for sx in [-1.0, 1.0] {
        det.push(sub(Sphere(p(sx * 0.26, -3.9, -0.45), 0.14), 0.03));
    }
    // flame mark engraved on the brow, between the eyes and the ears
    let mark = v(0.0, -1.12, 1.43);
    det.push(sub(Sphere(at.p(mark), 0.3), 0.04));
    det.push(sub(Cone(at.p(mark), at.p(mark + v(0.0, 0.75, 0.24)), 0.2, 0.08), 0.03));
    // cheek ruffs
    for sx in [-1.0, 1.0] {
        for (b, t, w) in [
            ([1.0, -0.2, -0.3], [2.5, 0.7, -0.55], 1.0),
            ([0.9, -0.1, -0.7], [2.1, 0.7, -1.5], 0.95),
            ([0.7, 0.0, -0.9], [1.4, 0.3, -2.1], 0.6),
        ] {
            let (b, t) = (p(b[0] * sx, b[1], b[2]), p(t[0] * sx, t[1], t[2]));
            det.push(add(lock(cfg, b, t, w, (r * v(0.0, -1.0, 0.0)).cross(t - b)), 0.2));
        }
    }
    // tall cupped ears
    for sx in [-1.0, 1.0] {
        let (b0, tip) = (p(sx * 0.98, 0.3, 0.85), p(sx * 1.95, 0.45, 3.45));
        let opening = r * v(sx * 0.3, -1.0, 0.1).unit();
        let side = opening.cross(tip - b0);
        let t = fp(1.05, 1.25);
        det.push(add(FlatCone::new(b0, tip, 1.25, cfg.choose(0.16, 0.5), t, side).rounded(0.3 * t), 0.2));
        let cut = opening * (t * 0.5 + fp(0.22, 0.55));
        det.push(sub(FlatCone::new(b0.lerp(tip, 0.2) + cut, b0.lerp(tip, 0.82) + cut, 0.6, 0.08, 0.8, side), 0.1));
        det.push(add(Cone(b0 - opening * 0.2, b0.lerp(tip, 0.4) - opening * 0.2, 0.6, 0.35), 0.35));
    }
    (ops, det)
}

/// A paw whose pad center is c, and its four toes with claws; drape lowers the toes, for a paw curved over a ball.
fn paw(cfg: &Cfg, c: V3, fwd: V3, s: f64, drape: f64) -> (Op, Vec<Op>) {
    let f = fwd.unit();
    let x = UP.cross(f).unit();
    let pad = add(Ellipsoid(c, v(0.72, 0.85, 0.5) * s, M3::ID), 0.3);
    let mut det = Vec::new();
    for (off, lead) in [(-0.54, 0.62), (-0.18, 0.82), (0.18, 0.82), (0.54, 0.62)] {
        let t = c + x * off * s + f * lead * s - UP * (0.1 + drape);
        det.push(add(Ellipsoid(t, v(0.24, 0.34, 0.3) * s, M3::ID), 0.08));
        let claw = Cone(t + f * 0.22 * s, t + f * 0.52 * s - UP * 0.25, cfg.choose(0.36, 0.52), cfg.choose(0.32, 0.5));
        det.push(add(claw, 0.03));
    }
    (pad, det)
}

/// The shrine rock, the lantern with its foxfire, the skull and leaf, foxfire wisps and pebbles.
fn scenery(cfg: &Cfg, h: f64, rng: &mut Rng) -> Result<Manifold> {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    // the rock: a flat-topped, weathered boulder under the fox
    let top = h + ROCK_H;
    let boulder = |c, r| add(Ellipsoid(c, r, M3::ID), 0.4);
    let ops = [
        boulder(v(0.0, -0.6, h + 0.4), v(5.2, 5.6, 2.1)),
        boulder(v(2.0, -3.6, h + 0.3), v(3.4, 3.0, 2.0)),
        boulder(v(-2.4, 1.6, h + 0.2), v(3.8, 3.8, 1.9)),
        sub(Cuboid(v(0.0, 0.0, top + 3.0), v(9.0, 9.0, 3.0), 0.0, M3::ID), 0.25), // flat top
    ];
    let mut rock = Field::from_ops(&ops, cfg.vox(0.125), 1.0);
    let nz = Noise3::new(0.9, SEED + 20);
    rock.map(|p, d| if d.abs() < 0.5 && p[2] < top - 0.25 { d + 0.22 * nz.at(v(p[0], p[1], p[2] * 2.5)) } else { d });
    // stone lantern at the front right
    let lc = v(-7.4, -5.2, h);
    let z = |dz: f64| lc + UP * dz;
    let eaves = fp(2.55, 2.95);
    let roof = move |p: V3| {
        let q = p - lc;
        let u = q[0].abs().max(q[1].abs());
        ((u - f64::min(1.75, eaves - (q[2] - 5.7) * 1.05)) * 0.75).max(5.7 - q[2]).max(q[2] - 7.25)
    };
    let mut ops = vec![
        add(Cuboid(z(0.35), v(1.55, 1.55, 0.45), 0.15, M3::ID), 0.0),
        add(Cone(z(0.6), z(3.0), 0.8, 0.65), 0.2),
        add(Cuboid(z(3.25), v(1.4, 1.4, 0.55), 0.12, M3::ID), 0.1),
        add(Cuboid(z(4.6), V3::splat(1.15), 0.1, M3::ID), 0.05),
        add(Func(roof, z(5.6) - V3::splat(2.1), z(7.4) + V3::splat(2.1)), 0.03),
        add(Sphere(z(7.4), 0.55), 0.15),
        add(Cone(z(7.6), z(8.1), 0.45, cfg.choose(0.45, 0.55)), 0.1),
    ];
    if cfg.fdm {
        // thin posts would break: blind windows, the flame carved in relief in each
        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            let n = v(dx, dy, 0.0);
            let half = v(if dx == 0.0 { 0.55 } else { 0.45 }, if dy == 0.0 { 0.55 } else { 0.45 }, 0.68);
            ops.push(sub(Cuboid(z(4.6) + n * 1.15, half, 0.2, M3::ID), 0.03));
            ops.push(add(Ellipsoid(z(4.45) + n * 0.75, v(0.45, 0.45, 0.62), M3::ID), 0.1));
        }
    } else {
        ops.push(sub(Cuboid(z(4.6), v(0.52, 1.4, 0.68), 0.2, M3::ID), 0.03));
        ops.push(sub(Cuboid(z(4.6), v(1.4, 0.52, 0.68), 0.2, M3::ID), 0.03));
        ops.extend(flame_ops(cfg, z(4.15), 0.55, &Arc::new(Noise3::new(0.4, SEED + 11))));
    }
    // the skull a fox sets on its head to take human shape, and the leaf for the same trick, front left
    let sc = v(6.8, -5.4, h + 0.9);
    ops.push(add(Ellipsoid(sc, v(1.35, 1.45, 1.2), M3::ID), 0.05));
    ops.push(add(Ellipsoid(sc + v(-0.25, -1.0, -0.45), v(0.9, 0.8, 0.65), M3::ID), 0.3));
    for sx in [-1.0, 1.0] {
        ops.push(sub(Sphere(sc + v(-0.25 + sx * 0.52, -1.42, -0.05), 0.42), 0.06));
    }
    ops.push(sub(Ellipsoid(sc + v(-0.25, -1.8, -0.55), v(0.2, 0.25, 0.3), M3::ID), 0.04));
    let lf = v(4.6, -8.4, h + 0.12);
    let d = v(1.0, -0.25, 0.0).unit();
    for s in [1.0, -1.0] {
        ops.push(add(FlatCone::new(lf, lf + d * s * 1.7, 0.95, 0.1, fp(0.6, 1.0), d.cross(UP)).rounded(0.1), 0.05));
    }
    ops.push(add(rod(lf - d * 1.9 + UP * 0.2, lf + d * 1.5 + UP * 0.25, cfg.r_feature(0.36)), 0.05));
    for (x, y, r) in [(-7.6, 3.4, 0.6), (-9.0, 0.4, 0.45), (7.8, 4.6, 0.55), (0.8, -9.6, 0.45), (-3.4, 8.6, 0.5)] {
        let turn = rot(0.0, 0.0, rng.uniform(0.0, 180.0));
        ops.push(add(Ellipsoid(v(x, y, h + 0.1), v(r * 1.2, r, r * 0.7), turn), 0.12));
    }
    // foxfire (kitsune-bi) wisps drifting up from the ground: each teardrop flame curls round the rim, all the same way
    for (cx, cy, sz) in [(-8.6, 0.0, 1.25), (8.6, -0.8, 1.05), (-6.2, 6.6, 0.95), (6.0, 7.2, 1.15)] {
        let side = UP.cross(v(cx, cy, 0.0).unit());
        let c = v(cx, cy, h + 0.5 * sz);
        let line = [c, c + UP * 0.9 * sz, c + side * 0.25 * sz + UP * 2.0 * sz, c + side * sz + UP * 3.0 * sz];
        let (pts, rs) = spline(&line, &[0.95 * sz, 0.8 * sz, 0.45 * sz, fp(0.34, 0.52)], 24);
        ops.extend(chain(&pts, &rs, 0.08));
    }
    let mut props = Field::from_ops(&ops, cfg.vox(0.105), 0.6);
    props.fill_voids();
    Ok(rock.to_solid()?.union(&props.to_solid()?))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let (_, h, r_top) = base_dims(DIAM);
    let g = h + ROCK_H;
    let mut rng = Rng::new(SEED);
    let (mut det, mut hair) = (Vec::new(), Spines::default());
    let at = |x, y, z| v(x, y, g + z);

    // trunk: seated, rising from the pelvis to a deep chest
    let mut ops = vec![
        add(Ellipsoid(at(0.0, 1.6, 3.0), v(2.15, 2.5, 2.4), rot(30.0, 0.0, 0.0)), 0.0), // pelvis
        add(Ellipsoid(at(0.0, 0.35, 5.3), v(1.9, 2.0, 3.0), rot(30.0, 0.0, 0.0)), 1.1), // loin and ribs
        add(Ellipsoid(at(0.0, -1.0, 7.6), v(2.15, 1.95, 2.45), rot(22.0, 0.0, 0.0)), 1.0), // chest
        add(Ellipsoid(at(0.0, -2.0, 7.0), v(1.45, 1.2, 1.8), M3::ID), 0.8),             // brisket
    ];
    let back = [at(0.0, 2.8, 2.0), at(0.0, 0.6, 5.4), at(0.0, -1.0, 8.4)];
    comb(&mut hair, &spline(&back, &[1.0; 3], 40).0, v(0.0, 1.0, 0.6));
    for sx in [-1.0, 1.0] {
        // shoulder, thigh, then the shank and the long hind foot
        ops.push(add(Ellipsoid(at(sx * 1.35, -1.15, 8.0), v(0.95, 1.4, 2.1), rot(20.0, 0.0, 0.0)), 0.7));
        ops.push(add(Ellipsoid(at(sx * 2.1, 1.3, 2.7), v(1.25, 2.55, 2.0), rot(38.0, 0.0, sx * -8.0)), 0.55));
        let shank = [at(sx * 2.4, 0.0, 1.7), at(sx * 2.55, 1.9, 0.8), at(sx * 2.45, -1.6, 0.55)];
        limb(&mut ops, &mut hair, &shank, &[1.05, 0.72, 0.6], UP);
        let (pad, toes) = paw(cfg, at(sx * 2.45, -2.15, 0.4), v(sx * 0.12, -1.0, 0.0), 0.95, 0.0);
        ops.push(pad);
        det.extend(toes);
    }
    // forelegs: the right one straight, the left one raised onto the star ball
    let ahead = v(0.0, -1.0, 0.0);
    let ball = at(2.15, -4.6, 1.6);
    let right = [at(-1.3, -1.6, 7.4), at(-1.35, -2.3, 4.9), at(-1.3, -3.4, 2.2), at(-1.35, -3.8, 0.65)];
    limb(&mut ops, &mut hair, &right, &[1.15, 0.85, 0.58, 0.6], ahead);
    let left = [at(1.35, -1.6, 7.4), at(1.85, -2.6, 5.0), at(2.0, -4.0, 4.4), at(2.15, -4.6, 3.75)];
    limb(&mut ops, &mut hair, &left, &[1.15, 0.85, 0.62, 0.62], ahead);
    for (c, drape) in [(at(-1.35, -4.1, 0.42), 0.0), (at(2.15, -4.75, 3.5), 0.35)] {
        let (pad, toes) = paw(cfg, c, ahead, 1.0, drape);
        ops.push(pad);
        det.extend(toes);
    }
    // neck and head, turned to the fox's right
    let hc = at(-0.45, -2.5, 12.6);
    let r = rot(4.0, -9.0, -24.0);
    let neck = [at(0.0, -0.7, 8.2), at(-0.1, -1.55, 10.3), hc + r * v(0.0, 0.5, -0.4)];
    limb(&mut ops, &mut hair, &neck, &[1.9, 1.45, 1.3], v(0.0, 1.0, 0.3));
    let (hops, hdet) = head(cfg, hc, r);
    let tl = tails(cfg, g);
    let tail_ops = || tl.iter().flat_map(|(p, r)| chain(p, r, 0.03));
    ops.extend(tail_ops());
    let vox = cfg.vox(0.118);
    let mut f = Field::from_ops(&ops, vox, 4.0);

    // fur: short grooves along the body and legs, long locks up each tail; the muzzle stays smooth
    let grooves = Hair { pitch: fp(1.0, 1.5), amp: fp(0.06, 0.07), band: 0.4, slant: 0.2, clump: 2.0, seed: SEED };
    hair.hair(&mut f, grooves, |_, _| 1.0);
    // tails back to their smooth surface wherever they are outside the body
    let smooth = Field::from_ops(&tail_ops().collect::<Vec<_>>(), vox, 1.0);
    let off = (smooth.lo - f.lo) / vox;
    let shift = V3(off.0.map(|a| (a - a.round_ties_even()) * vox)); // from node to node of the two grids
    f.map(|p, d| {
        let t = smooth.sample(p + shift);
        if t.abs() < 0.3 {
            d.min(t)
        } else {
            d
        }
    });
    // on FDM the ridges between the grooves would fall under 1 mm, so the tails stay smooth there
    if !cfg.fdm {
        for (i, line) in tl.iter().enumerate() {
            f.apply_ops(&tail_locks(line, 0.9 * i as f64));
        }
    }
    f.apply_ops(&hops.into_iter().chain(hdet).collect::<Vec<_>>());
    // bib of overlapping pointed locks down the chest
    let bib: [(f64, &[f64], f64); 4] = [
        (9.2, &[-1.1, 0.0, 1.1], 1.3),
        (8.2, &[-1.3, -0.45, 0.45, 1.3], 1.25),
        (7.2, &[-0.8, 0.0, 0.8], 1.3),
        (6.2, &[-0.4, 0.4], 1.2),
    ];
    for (z, xs, ln) in bib {
        for &x in xs {
            let on = |x, z| f.surface_point(at(x, -0.9, z), ahead, 40.0);
            if let (Some(top), Some(low)) = (on(x, z), on(x * 0.85, z - ln)) {
                let (a, b) = (top + v(0.0, 0.3, 0.1), low + v(x * 0.15, -0.12, 0.0));
                det.push(add(lock(cfg, a, b, 0.6, v(1.0, 0.0, 0.0)), 0.15));
            }
        }
    }
    f.apply_ops(&det);
    // the star ball under the raised paw: a pearl with a flame-shaped point, on the rock
    f.apply_ops(&[
        add(Sphere(ball, 1.6), 0.1),
        add(Cone(ball + v(0.9, -0.5, 0.9), ball + v(2.0, -1.0, 2.5), 0.65, cfg.r_feature(0.12)), 0.35),
    ]);
    // engraved swirl round the pearl
    let tilt = rot(20.0, 30.0, 0.0);
    let q = |i: usize| {
        let a = TAU * i as f64 / 24.0;
        ball + tilt * (v(a.cos(), a.sin(), 0.25 * a.sin()) * 1.62)
    };
    for i in 0..24 {
        if q(i)[2] < g + 3.0 && q(i)[1] < ball[1] + 0.6 {
            f.sub(rod(q(i), q(i + 1), 0.17), 0.03);
        }
    }
    // keep everything above the ground and inside the base
    f.fill_voids();
    f.floor(h - 0.6);
    f.within(r_top - 0.25);
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    let m = base.union(&scenery(cfg, h, &mut rng)?).union(&f.to_solid()?);
    figure(m, &[("head_top", hc[2] + 2.0 - h)])
}
