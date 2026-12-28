//! Normal Squirrel, Tiny, 25 mm base: a perfectly ordinary garden squirrel on the ridge of the bird feeder it was never supposed to reach, one arm round an acorn and the other hand putting one more seed into a cheek that is already full. Everything the homeowner has tried so far lies around it in pieces, and there is a second squirrel in the feeder.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::common;
use crate::kits::limbs::FlatCone;
use crate::kits::monster::young_dragon::catmull;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::add;
use crate::sdf::smax;
use crate::sdf::sub;
use std::collections::HashMap;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// feeder: height of the ridge, pitch of the roof
const RIDGE: f64 = 5.7;
const SLOPE: f64 = 0.6055446636049701;
/// feeder and squirrel are turned a little to its left
const YAW: f64 = 10.0;

fn feeder_frame(h: f64) -> Local {
    Local { c: v(0.2, 0.7, h - 0.1), r: rot(0.0, 5.0, YAW), s: 1.0 }
}

fn seat_frame(h: f64) -> Local {
    Local { c: feeder_frame(h).p(v(0.0, -0.3, RIDGE)), r: rot(0.0, 0.0, YAW), s: 1.0 }
}

/// Sunflower seed: a plump teardrop along u.
fn seed_shape(cfg: &Cfg, f: &mut Field, c: V3, u: V3, s: f64) {
    f.add(Cone(c - u * 0.22 * s, c + u * 0.42 * s, cfg.pick(0.36 * s, 0.58), cfg.pick(0.3, 0.52)), 0.05);
}

// ------------------------------------------------------------------ bird feeder
fn feeder(cfg: &Cfg, f: &mut Field, h: f64, seed: u64) {
    let l = feeder_frame(h);
    let (c, s) = (SLOPE.cos(), SLOPE.sin());
    let mut rng = Rng::new(seed);
    let lift = rng.uniforms(-0.1, 0.12, 2 * 8 * 12);
    let skew = rng.uniforms(-0.22, 0.22, 2 * 8 * 12);
    let lift: Vec<f64> = lift.into_iter().map(|x| x * cfg.pick(1.0, 0.0)).collect();
    let skew: Vec<f64> = skew.into_iter().map(|x| x * cfg.pick(1.0, 0.4)).collect();
    let at = |side: usize, r0: usize, k: usize| (side * 8 + r0) * 12 + k;
    let mut gone = vec![false; 2 * 8 * 12];
    for (side, r0, k) in [(1, 2, 1), (1, 3, 8), (0, 2, 8), (0, 1, 1)] {
        // shingles torn off
        gone[at(side, r0, k)] = !cfg.fdm;
    }
    let hy = cfg.pick(5.1, 4.8);
    let (slot_depth, slot_wide, deep) = (cfg.pick(0.24, 0.18), cfg.pick(0.2, 0.3), cfg.pick(0.95, 1.7));

    let house = move |q: V3| {
        let [x, y, z] = l.inv(q).0;
        let n = (z - RIDGE) * c + x.abs() * s; // height above the slope
        let t = x.abs() * c - (z - RIDGE) * s; // distance down it from the ridge
        let side = usize::from(x > 0.0);
        let r0 = (t / 1.5).floor().clamp(0.0, 7.0);
        let yy = (y + 7.0) / 1.55 + 0.5 * (r0 % 2.0);
        let k = yy.floor().clamp(0.0, 11.0) as usize;
        let i = (side * 8 + r0 as usize) * 12 + k;
        let u = t / 1.5 - r0 + skew[i];
        let lap = (0.38 * ((u + 0.1) / 0.95).min((1.18 - u) / 0.14)).clamp(-0.1, 0.4) + lift[i];
        let lap = if gone[i] { -0.12 } else { lap };
        let gap = (yy - yy.round_ties_even()).abs() * 1.55;
        let slot = slot_depth * (1.0 - gap / slot_wide).clamp(0.0, 1.0);
        let d = (n - lap + slot).max(-(n + deep));
        let d = d.max(t - 6.3 - 0.25 * skew[i]).max(y.abs() - hy);
        let board = (modulo(x + 0.65, 1.3) - 0.65).abs();
        let plank = 0.16 * (1.0 - board / 0.2).clamp(0.0, 1.0); // upright boards in the gables
        let rail = 0.16 * (1.0 - (modulo(z + 0.1, 1.2) - 0.6).abs() / 0.2).clamp(0.0, 1.0); // laid boards on the long sides
        let wall = (x.abs() - 3.8 + rail).max(y.abs() - 4.2 + plank).max((n + 0.5).max(-0.4 - z));
        d.min(wall) * 0.85
    };
    f.add(Func(house, v(-8.0, -7.0, h - 0.5), v(8.0, 8.0, h + 6.8)), 0.0);
    f.add(l.cuboid(v(0.0, 0.0, 0.3), v(4.7, 5.0, 0.5), 0.12, M3::ID), 0.0); // floor board
    for (y0, y1) in [(-5.4, -2.0), (-1.9, 5.4)] {
        // ridge capping in two lengths
        f.add(l.cone(v(0.0, y0, RIDGE + 0.05), v(0.0, y1, RIDGE + 0.05), 0.5, 0.5), 0.06);
    }
    for sx in [-1.0, 1.0] {
        // corner posts
        for sy in [-1.0, 1.0] {
            f.add(l.cuboid(v(sx * 3.75, sy * 4.15, 1.6), v(cfg.pick(0.42, 0.56), cfg.pick(0.42, 0.56), 1.7), 0.1, M3::ID), 0.0);
        }
    }
    // entrance hole with a turned rim
    let hc = v(0.0, -4.2, 2.35);
    f.sub(Cone(l.p(hc + v(0.0, 0.9, 0.0)), l.p(hc - v(0.0, 2.0, 0.0)), 1.5, 1.5), 0.0);
    let rim: Vec<V3> = linspace(0.0, 2.0 * PI, 25).map(|a| l.p(hc + v(1.75 * a.cos(), -0.1, 1.75 * a.sin()))).collect();
    f.add(Tube::new(&rim, &[cfg.pick(0.36, 0.5); 25], false), 0.05);
}

/// Chain link: a torus stretched along u, in the plane of u and v.
fn ring(c: V3, u: V3, vv: V3, rr: f64, r: f64, stretch: f64) -> impl Prim {
    let u = u.unit();
    let vv = (vv - u * vv.dot(u)).unit();
    let w = u.cross(vv);
    let link = move |q: V3| {
        let p = q - c;
        let (a, b, e) = (u.dot(p), vv.dot(p), w.dot(p));
        let a = (a.abs() - stretch).max(0.0);
        (((a * a + b * b).sqrt() - rr).powi(2) + e * e).sqrt() - r
    };
    let m = rr + r + stretch;
    Func(link, c - V3::splat(m), c + V3::splat(m))
}

/// Sword blade from a to b, flat side facing `nn`: lens-shaped section with a fuller; `tip` mm run to a point.
fn blade(cfg: &Cfg, a: V3, b: V3, w: f64, t: f64, nn: V3, tip: f64) -> impl Prim + 'static {
    let d = (b - a).unit();
    let side = nn.cross(d).unit();
    let nn = d.cross(side);
    let ln = (b - a).len();
    let cfg = *cfg;
    let section = move |q: V3| {
        let p = q - a;
        let (u, vv, n) = (d.dot(p), side.dot(p), nn.dot(p));
        let hw = w / 2.0 * (if tip != 0.0 { ((ln - u) / tip).clamp(cfg.pick(0.12, 0.55), 1.0) } else { 1.0 });
        let e = vv.abs() / (w / 2.0);
        let half = t / 2.0 * (1.0 - cfg.pick(0.6, 0.35) * ((e - 0.3) / 0.7).clamp(0.0, 1.0));
        let half = half - 0.16 * (1.0 - e / 0.3).clamp(0.0, 1.0) * ((ln - tip - u) / 0.4).clamp(0.0, 1.0); // fuller
        (vv.abs() - hw).max((n.abs() - half) * 0.85).max((-u).max(u - ln))
    };
    let m = w.max(t);
    Func(section, a.min(b) - V3::splat(m), a.max(b) + V3::splat(m))
}

// ------------------------------------------------------------------ what did not work
fn sword(cfg: &Cfg, f: &mut Field, h: f64) {
    let t = cfg.pick(1.1, 1.8);
    // hilt end, lying on the grass with its pommel up on the seed
    let o = v(8.2, -4.3, h + 1.15);
    let d = v(0.12, 1.0, -0.06).unit();
    let sd = UP.cross(d).unit();
    let mut ops = Vec::<Op>::new();
    ops.push(add(blade(cfg, o, o + d * 6.2, 2.1, t, UP + sd * 0.25, 0.0), 0.0));
    let e = o + d * 6.2;
    ops.push(sub(Cuboid(e + sd * 0.8 - d * 0.1, v(1.0, 0.6, 1.5), 0.0, rot(0.0, 0.0, 34.0)), 0.0)); // ragged break
    ops.push(sub(Cuboid(e - sd * 0.7 + d * 0.2, v(0.9, 0.45, 1.5), 0.0, rot(0.0, 0.0, -48.0)), 0.0));
    for (u, sg) in [(2.0, 1.0), (3.6, -1.0), (4.6, 1.0)] {
        // notches: it was tried more than once
        ops.push(sub(Cone(o + d * u + sd * sg * 1.2 - UP * 2.0, o + d * u + sd * sg * 1.2 + UP * 2.0, 0.36, 0.36), 0.0));
    }
    let g = cfg.pick(0.46, 0.6);
    ops.push(add(
        Tube::new(
            &[o - sd * 2.1 + d * 0.5, o - sd * 1.1 + d * 0.05, o, o + sd * 1.1 + d * 0.05, o + sd * 2.1 + d * 0.5],
            &[g * 1.25, g, g * 1.15, g, g * 1.25],
            false,
        ),
        0.06,
    ));
    ops.push(add(Cone(o, o - d * 2.5, cfg.r_feature(0.46), cfg.r_feature(0.4)), 0.05));
    for j in 0..cfg.choose(4, 3) {
        // wire on the grip
        let q = o - d * (0.7 + (if !cfg.fdm { 0.52 } else { 0.7 }) * j as f64);
        ops.push(add(Cone(q - d * 0.08, q + d * 0.08, cfg.pick(0.58, 0.68), cfg.pick(0.58, 0.68)), 0.03));
    }
    ops.push(add(Ellipsoid(o - d * 3.0, v(0.85, 0.85, 0.7), M3::ID), 0.05));
    // point end, driven into the lawn where it flew off
    let (a, b) = (v(8.4, 5.6, h + 4.6), v(7.7, 4.5, h - 0.7));
    let n = v(0.7, -0.7, 0.1);
    ops.push(add(blade(cfg, a, b, 2.1, t, n, 1.4), 0.0));
    let dd = (b - a).unit();
    let s2 = n.cross(dd).unit();
    let m = M3([s2, dd.cross(s2).unit(), dd]);
    ops.push(sub(Cuboid(a + s2 * 0.75, v(0.9, 1.5, 0.55), 0.0, m * rot(0.0, 32.0, 0.0)), 0.0));
    if !cfg.fdm {
        ops.push(sub(Cuboid(a - s2 * 0.75, v(0.9, 1.5, 0.4), 0.0, m * rot(0.0, -46.0, 0.0)), 0.0));
    }
    for o in ops.iter() {
        f.apply(&*o.prim, o.cut, o.k, 0.1);
    }
    for j in 0..5 {
        // clods round the cut
        let an = j as f64 * 1.3;
        f.add(Ellipsoid(v(7.8 + 1.0 * an.cos(), 4.7 + 1.0 * an.sin(), h + 0.1), v(0.6, 0.5, 0.45), M3::ID), 0.15);
    }
}

/// Shaft a -> b with a head at b and feathers at a.
fn arrow(cfg: &Cfg, f: &mut Field, a: V3, b: V3, side: V3, head: bool, fletch: bool) {
    let r = cfg.pick(0.36, 0.6);
    let d = (b - a).unit();
    let w0 = (side - d * side.dot(d)).unit();
    let w1 = d.cross(w0);
    f.add(Cone(a, b, r, r), 0.0);
    if head {
        f.add(FlatCone::new(b - d * 0.1, b + d * 1.8, 1.05, cfg.r_feature(0.2), cfg.pick(0.75, 1.05), w0).rounded(0.2), 0.05);
        f.add(Cone(b - d * 0.5, b + d * 0.2, r * 1.35, r * 1.35), 0.05);
    }
    if fletch {
        for j in 0..3 {
            let an = PI / 2.0 + j as f64 * 2.0 * PI / 3.0;
            let w = w0 * an.cos() + w1 * an.sin();
            f.add(FlatCone::new(a + w * 0.45 + d * 0.15, a + w * 0.35 + d * 2.0, 0.72, 0.4, cfg.pick(0.6, 1.0), w), 0.03);
        }
    }
}

fn broken_arrow(cfg: &Cfg, f: &mut Field, h: f64) {
    let r = cfg.pick(0.36, 0.6);
    let (a0, a1) = (v(5.9, -8.9, h + 0.75), v(2.4, -9.6, h + 0.55));
    arrow(cfg, f, a0, a1, UP, false, true);
    f.add(Cone(a1, a1 + v(-0.55, 0.2, 0.3), r * 0.85, cfg.r_feature(0.2)), 0.0);
    let (b0, b1) = (v(1.7, -8.5, h + 0.75), v(-1.6, -9.7, h + 0.5));
    arrow(cfg, f, b0, b1, v(0.3, -0.9, 0.2), true, false);
    f.add(Cone(b0, b0 + v(0.6, -0.05, 0.25), r * 0.85, cfg.r_feature(0.2)), 0.0);
}

/// The wizard's: brim up on one side, crown fallen over, and a bite taken out of it.
fn hat(cfg: &Cfg, f: &mut Field, h: f64) {
    let l = Local { c: v(-7.75, -4.3, h + 0.45), r: rot(12.0, -8.0, -25.0), s: 0.93 };
    let t = cfg.pick(0.42, 0.72);
    let mut ops = Vec::<Op>::new();
    let brim = move |p: V3| {
        let [x, y, z] = l.inv(p).0;
        let r = (x * x + y * y).sqrt();
        let th = y.atan2(x);
        let zz = 0.3 * (2.0 * th + 0.6).sin() * (r / 2.8).powi(2) + 0.18 * (5.0 * th).sin() * (r / 2.8).powi(3);
        let roll = 0.14 * (1.0 - (r - 2.65).abs() / 0.25).clamp(0.0, 1.0);
        let (a, b) = ((z - zz).abs() - t - roll + 0.25, r - 2.6);
        (a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - 0.25) * 0.8
    };
    ops.push(add(Func(brim, l.c - V3::splat(3.3), l.c + V3::splat(3.3)), 0.0));
    for (an, q) in [(-1.05_f64, 2.95), (-1.38, 2.7), (-1.7, 2.95)] {
        // the bite
        ops.push(sub(l.cone(v(q * an.cos(), q * an.sin(), -2.0), v(q * an.cos(), q * an.sin(), 2.0), 0.62, 0.62), 0.0));
    }
    let qq = catmull(
        &[v(0.0, 0.0, 0.0), v(0.05, 0.1, 1.4), v(-0.1, 0.35, 2.7), v(-0.95, 0.65, 3.65), v(-2.0, 0.8, 3.45), v(-2.7, 0.85, 2.7)],
        8,
    );
    let len = common::arclen(&qq);
    let s: Vec<f64> = len.iter().map(|w| w / len[len.len() - 1]).collect();
    let rr = s.iter().map(|&w| interp(w, &[0.0, 0.2, 0.45, 0.65, 0.85, 1.0], &[1.7, 1.3, 0.9, 0.66, 0.46, 0.32]));
    let rr: Vec<f64> = rr.zip(&s).map(|(w, &a)| w + 0.07 * (a * 24.0).sin() * (PI * a).sin().clamp(0.0, 1.0)).collect(); // crumpled
    ops.push(add(
        Tube::new(
            &qq.iter().copied().map(|q| l.p(q)).collect::<Vec<_>>(),
            &rr.iter().copied().map(|w| w.max(cfg.min_feature() / 2.0)).collect::<Vec<_>>(),
            true,
        ),
        0.3,
    ));
    let th = linspace(0.0, 2.0 * PI, 25).collect::<Vec<_>>();
    ops.push(add(
        Tube::new(
            &th.iter().copied().map(|a| l.p(v(1.6 * a.cos(), 1.6 * a.sin(), 0.62))).collect::<Vec<_>>(),
            &vec![0.32; 25],
            false,
        ),
        0.05,
    )); // band
    ops.push(add(l.cuboid(v(0.35, -1.75, 0.68), v(0.5, 0.3, 0.45), 0.08, rot(0.0, 0.0, 10.0)), 0.02)); // buckle
    ops.push(sub(l.cuboid(v(0.35, -2.08, 0.68), v(0.24, 0.16, 0.2), 0.0, rot(0.0, 0.0, 10.0)), 0.0));
    for q in [(-0.55, -1.35, 1.35), (0.75, -0.95, 1.75)] {
        // stars
        for a in [0.0, 60.0, 120.0] {
            let u = v(f64::to_radians(a).cos(), 0.0, f64::to_radians(a).sin()) * 0.36;
            ops.push(add(l.cone(v(q.0, q.1, q.2) - u, v(q.0, q.1, q.2) + u, 0.16, 0.16), 0.02));
        }
    }
    f.apply_ops(&ops);
}

/// War horn, blown at it once; the bell has split.
fn horn(cfg: &Cfg, f: &mut Field, h: f64) {
    let qq: Vec<V3> = [v(-5.2, 8.2, 1.0), v(-6.4, 7.0, 0.9), v(-7.4, 5.4, 1.0), v(-8.1, 3.7, 1.35), v(-8.6, 2.2, 1.9)]
        .into_iter()
        .map(|t| t + UP * h)
        .collect();
    let qq = catmull(&qq, 8);
    let len = common::arclen(&qq);
    let rr: Vec<f64> =
        len.iter().map(|t| interp(t / len[len.len() - 1], &[0.0, 0.3, 0.7, 0.9, 1.0], &[0.42, 0.62, 1.1, 1.5, 1.8])).collect();
    let mut ops = Vec::<Op>::new();
    ops.push(add(Tube::new(&qq, &rr, true), 0.0));
    let d = (qq[qq.len() - 1] - qq[qq.len() - 3]).unit();
    let e = qq[qq.len() - 1];
    ops.push(sub(Cuboid(e + d * 1.5, v(3.0, 1.5, 3.0), 0.0, M3([d.cross(UP).unit(), d, d.cross(UP).unit().cross(d)])), 0.0));
    let w = cfg.pick(0.7, 1.3);
    ops.push(sub(Tube::new(&[e + d * 0.4, e - d * 1.5, e - d * 2.4], &[1.85 - w, 1.4 - w, 0.25], false), 0.05));
    let side = d.cross(UP).unit();
    for (a, ln) in [(0.35_f64, 2.6), (2.0, 1.7)].into_iter().take(cfg.choose(2, 1)) {
        // cracks
        let o = UP * a.cos() + side * a.sin();
        let q = o.cross(d);
        for g in [1.1, 1.4, 1.7, 2.0] {
            ops.push(sub(
                Tube::new(
                    &[
                        e + o * g + d * 0.2,
                        e + o * g - d * ln * 0.4 + q * 0.2,
                        e + o * g - d * ln * 0.7 - q * 0.15,
                        e + o * g - d * ln,
                    ],
                    &[0.42, 0.3, 0.24, 0.12],
                    false,
                ),
                0.0,
            ));
        }
    }
    for vv in [0.12, 0.45, 0.72] {
        // bands
        let i = (vv * (qq.len() as f64 - 1.0)) as usize;
        let t = (qq[i + 1] - qq[i]).unit();
        ops.push(add(Cone(qq[i] - t * 0.2, qq[i] + t * 0.2, rr[i] + 0.17, rr[i] + 0.17), 0.02));
    }
    ops.push(add(Cone(qq[0] - (qq[1] - qq[0]).unit() * 0.3, qq[0], 0.62, 0.4), 0.05));
    f.apply_ops(&ops);
}

/// Acorn, point down in its frame, with a scaled cap.
fn acorn(cfg: &Cfg, f: &mut Field, c: V3, rr: M3, s: f64) {
    let l = Local { c, r: rr, s };
    f.apply_each(&[
        add(l.ball(v(0.0, 0.0, -0.2), v(1.55, 1.55, 1.95)), 0.0),
        add(l.cone(v(0.0, 0.0, -1.9), v(0.0, 0.0, -2.35), 0.4, 0.22), 0.25),
    ]);
    let cap = move |p: V3| {
        let [x, y, z] = l.inv(p).0;
        let z0 = z - 0.45;
        let r = ((x / 1.82).powi(2) + (y / 1.82).powi(2) + (z0 / 1.4).powi(2)).sqrt();
        let th = y.atan2(x);
        let vv = z0 / 0.42;
        let knob = 0.13 * (th * 11.0 + PI * modulo(vv.floor(), 2.0)).cos() * (PI * vv).sin().abs();
        ((r - 1.0) * 1.4 - knob).max(-z0) * s * 0.85
    };
    f.add(Func(cap, l.c - V3::splat(2.4 * s), l.c + V3::splat(2.4 * s)), 0.03);
    let q = 0.32_f64.max(cfg.r_feature(0.3) / s);
    f.add(l.cone(v(0.0, 0.0, 1.6), v(0.3, 0.0, 2.4), q * 1.15, q), 0.1);
}

fn lawn(cfg: &Cfg, f: &mut Field, h: f64, seed: u64) {
    let mut rng = Rng::new(seed + 3);
    // seed: a drift under the entrance hole, thinning out over the grass
    let l = feeder_frame(h);
    let c0 = l.p(v(-0.4, -5.6, 0.0));
    f.add(Ellipsoid(v(c0[0], c0[1], h - 0.1), v(3.0, 1.6, 0.95), M3::ID), 0.2);
    for _ in 0..cfg.choose(75, 34) {
        let (x, y) = (c0[0] + rng.normal(0.0, 1.7), c0[1] - rng.normal(0.0, 1.3).abs() + 0.5);
        if x.hypot(y) > 10.6 || (x + 7.9).hypot(y + 4.6) < 3.2 {
            continue;
        }
        let e = ((x - c0[0]) / 3.0).powi(2) + ((y - c0[1]) / 1.6).powi(2);
        let z = h + 0.12 + 0.95 * 0.0_f64.max(1.0 - e).sqrt();
        let t = rng.uniform(0.0, 2.0 * PI);
        let u = v(t.cos(), t.sin(), rng.uniform(-0.1, 0.35)).unit();
        seed_shape(cfg, f, v(x, y, z), u, rng.uniform(0.9, 1.1));
    }
    sword(cfg, f, h);
    broken_arrow(cfg, f, h);
    hat(cfg, f, h);
    horn(cfg, f, h);
    for (x, y, a, s) in [(4.6, 8.9, 200.0, 0.62), (-9.6, -0.6, 70.0, 0.6)] {
        acorn(cfg, f, v(x, y, h + 0.9), rot(76.0, 0.0, a), s);
    }
    // the last links of the chain, off the back of the ridge and over the grass
    let r = cfg.pick(0.31, 0.56);
    let rr = cfg.pick(0.62, 0.85);
    let qq = [v(-2.6, 7.6, h + 0.55), v(-1.1, 8.5, h + 0.6), v(0.5, 9.1, h + 0.6), v(2.1, 9.2, h + 0.6)];
    for (j, q) in qq.iter().copied().enumerate() {
        let u = (if j + 1 < qq.len() { qq[j + 1] - q } else { q - qq[j - 1] }).unit();
        let vv = UP.cross(u).unit();
        f.add(ring(q, u, vv + UP * (if j % 2 != 0 { 0.45 } else { -0.45 }), rr, r, 0.42), 0.0);
    }
    // grass: tapering blades that bend outward
    for (x, y, m) in [
        (-8.9, 5.8, 0.9),
        (10.1, -0.4, 0.9),
        (-4.4, 9.2, 1.0),
        (7.1, 7.4, 1.1),
        (10.0, 3.4, 0.8),
        (5.6, 6.6, 1.0),
        (-6.0, 1.0, 1.0),
        (6.2, 1.6, 1.0),
    ] {
        let k = cfg.choose(6, 3);
        for j in 0..k {
            let a = 2.0 * PI * (j as f64 + rng.uniform(-0.3, 0.3)) / k as f64;
            let u = v(a.cos(), a.sin(), 0.0);
            let ln = m * rng.uniform(1.7, 3.1);
            let c = v(x, y, h - 0.2) + u * 0.36;
            let mut b = rng.uniform(0.4, 1.0);
            let out = {
                let q = c + u * b * 1.2;
                q[0].hypot(q[1])
            } + 0.6;
            b -= 0.0_f64.max(out - 11.3); // none cut off by the rim of the base
            f.add(
                Tube::new(
                    &[c, c + UP * ln * 0.55 + u * b * 0.35, c + UP * ln + u * b * 1.2],
                    &cfg.choose(vec![0.42, 0.4, 0.31], vec![0.66, 0.66, 0.62]),
                    false,
                ),
                0.08,
            );
        }
    }
}

/// Skull, muzzle, cheeks and ears in the frame L (faces -y). `cheeks`: how full, right and left.
fn head_mass(cfg: &Cfg, f: &mut Field, l: Local, cheeks: (f64, f64), k: f64) {
    let s = l.s;
    let mn = cfg.min_feature() / s;
    let mut ops = Vec::<Op>::new();
    ops.push(add(l.ball(v(0.0, 0.1, 0.25), v(2.95, 3.05, 2.7)), k * s));
    ops.push(add(l.ball(v(0.0, -1.6, 0.35), v(1.7, 1.8, 1.7)), 0.8 * s)); // bridge of the nose
    ops.push(add(l.ball(v(0.0, -2.85, -0.55), v(1.2, 1.45, 1.02)), 0.6 * s)); // muzzle
    ops.push(add(l.ball(v(0.0, -2.4, -1.35), v(0.95, 1.2, 0.7)), 0.4 * s)); // chin
    for (sx, c) in [-1.0, 1.0].into_iter().zip([cheeks.0, cheeks.1]) {
        ops.push(add(l.ball(v(sx * (1.5 + 0.35 * c), -1.35, -1.05), v(1.65 * c, 1.7 * c, 1.5 * c)), 0.45 * s));
    }
    for sx in [-1.0, 1.0] {
        let (b, d) = (v(sx * 1.75, 0.75, 2.1), v(sx * 0.42, 0.16, 1.0).unit());
        let side = (l.r * v(1.0, sx * 0.55, 0.0)).unit();
        ops.push(add(
            FlatCone::new(l.p(b - d * 0.4), l.p(b + d * 1.9), 1.3 * s, 0.45 * s, 1.0_f64.max(1.3 * mn) * s, side)
                .rounded(0.3 * s),
            0.35 * s,
        ));
    }
    f.apply_ops(&ops);
}

/// Eyes, nose, mouth, teeth, hollows of the ears.
fn face(cfg: &Cfg, f: &mut Field, l: Local, tufts: bool) {
    let s = l.s;
    let mn = cfg.min_feature() / 2.0 / s;
    for sx in [-1.0, 1.0] {
        let e = v(sx * 1.88, -1.78, 0.55);
        let look = v(sx * 0.66, -0.75, 0.1).unit();
        f.sub(l.sphere(e + look * 0.3, 1.2), 0.15 * s); // socket
        f.add(l.sphere(e - look * 0.3, 1.2), 0.02 * s); // all dark, no pupil
        let nz = (UP - look * 0.5 + v(sx * 0.12, 0.0, 0.0)).unit(); // upper lid, arched over the eye
        let (o, ro) = (l.p(e - look * 0.3), 1.31 * s);
        let nw = l.r * nz;
        let lid = move |q: V3| {
            let p = v(q[0] - o[0], q[1] - o[1], q[2] - o[2]);
            smax(
                (p[0].powi(2) + p[1].powi(2) + p[2].powi(2)).sqrt() - ro,
                0.62 * s - (p[0] * nw[0] + p[1] * nw[1] + p[2] * nw[2]),
                0.14 * s,
            )
        };
        f.add(Func(lid, o - V3::splat(ro), o + V3::splat(ro)), 0.07 * s);
        let ex = nw.cross(UP + V3::splat(0.01)).unit();
        let ey = nw.cross(ex);
        f.add(
            Tube::new(
                &linspace(0.0, 2.0 * PI, 37)
                    .map(|a| o + nw * 0.63 * s + (ex * a.cos() + ey * a.sin()) * 1.07 * s)
                    .collect::<Vec<_>>(),
                &vec![0.13 * s; 37],
                false,
            ),
            0.04 * s,
        ); // its edge
        let u = look.cross(UP).unit();
        let vv = u.cross(look);
        let n = 25;
        let (mut pts, mut rs) = (vec![], vec![]);
        for a in linspace(0.0, 2.0 * PI, n) {
            // lids: a rim, heavier above, drawn out to a corner in front
            let (ca, sa) = (a.cos(), a.sin());
            let front = 0.0_f64.max(ca * -sx * (if u[0] > 0.0 { 1.0 } else { -1.0 }));
            pts.push(l.p(e + look * (0.3 - 0.2 * front) + (u * ca * (1.0 + 0.2 * front) + vv * sa * 0.93) * 1.08));
            rs.push((0.17 + 0.07 * 0.0_f64.max(sa)).max(0.6 * mn) * s);
        }
        f.add(Tube::new(&pts, &rs, false), 0.1 * s);
        let (b, d) = (v(sx * 1.75, 0.75, 2.1), v(sx * 0.42, 0.16, 1.0).unit()); // ear
        let side = v(1.0, sx * 0.55, 0.0).unit();
        let fr = side.cross(d).unit();
        let fr = if fr[1] < 0.0 { fr } else { -fr };
        if s > 0.8 || !cfg.fdm {
            f.sub(
                Ellipsoid(
                    l.p(b + d * 0.85 + fr * (if cfg.fdm || s < 0.8 { 0.95 } else { 0.76 })),
                    v(0.75, 0.55, 1.3) * s,
                    l.r * M3([side, fr, d]),
                ),
                0.1 * s,
            );
        }
        if tufts {
            let t = b + d * 1.9;
            for j in [-1.0_f64, 0.0, 1.0] {
                let w = (d + side * j * 0.22 + v(0.0, 0.1, 0.0)).unit();
                f.add(
                    Tube::new(
                        &[
                            l.p(t - d * 0.5 + side * j * 0.26),
                            l.p(t + w * 0.55),
                            l.p(t + (w + v(0.0, 0.25, 0.0)).unit() * (1.25 - 0.5 * j.abs())),
                        ],
                        &[0.4 * s, 0.34_f64.max(mn) * s, 0.22_f64.max(mn) * s],
                        true,
                    ),
                    0.14,
                );
            }
        }
        // nostril, smile
        f.sub(l.sphere(v(sx * 0.3, -4.38, -0.32), 0.12), 0.02);
        f.sub(
            Tube::new(
                &[
                    l.p(v(0.0, -4.2, -1.0)),
                    l.p(v(sx * 0.5, -3.95, -1.22)),
                    l.p(v(sx * 1.0, -3.35, -1.15)),
                    l.p(v(sx * 1.3, -2.9, -0.85)),
                ],
                &vec![0.15 * s; 4],
                false,
            ),
            0.05 * s,
        );
    }
    f.add(l.ball(v(0.0, -4.12, -0.2), v(0.55, 0.4, 0.38)), 0.05 * s);
    for sx in [-1.0, 1.0] {
        f.sub(l.sphere(v(sx * 0.27, -4.48, -0.24), 0.12), 0.02 * s);
    }
    f.sub(l.cone(v(0.0, -4.4, -0.55), v(0.0, -4.2, -1.0), 0.12, 0.12), 0.03 * s);
    let w = 0.42_f64.max(1.05 * mn);
    f.add(l.cuboid(v(0.0, -3.7, -1.42), v(w, 0.32_f64.max(mn), 0.55), 0.1, M3::ID), 0.02 * s); // front teeth
    if !cfg.fdm && s > 0.8 {
        f.sub(l.cone(v(0.0, -4.05, -1.2), v(0.0, -4.05, -2.2), 0.09, 0.09), 0.0);
    }
}

/// Points spread over the surface of the field, at least `step(p)` apart, with their outward normals.
fn surface(f: &Field, step: &dyn Fn(V3) -> f64, seed: u64, keep: &dyn Fn(V3) -> bool) -> (Vec<V3>, Vec<V3>, Vec<f64>) {
    let [_, ny, nz] = f.n;
    let band = (0.55 * f.h) as f32;
    let mut p = Vec::new();
    for (i, d) in f.d.iter().enumerate() {
        if d.abs() < band {
            let q = f.lo + v((i / (ny * nz)) as f64, (i / nz % ny) as f64, (i % nz) as f64) * f.h;
            if keep(q) {
                p.push(q);
            }
        }
    }
    let p: Vec<V3> = Rng::new(seed).permutation(p.len()).into_iter().map(|i| p[i]).collect();
    let st: Vec<f64> = p.iter().map(|&q| step(q)).collect();
    let cell = |q: V3| q.0.map(|x| x.floor() as i64);
    let mut cells = HashMap::<[i64; 3], Vec<usize>>::new();
    for (j, &q) in p.iter().enumerate() {
        cells.entry(cell(q)).or_default().push(j);
    }
    let mut alive = vec![true; p.len()];
    let mut out = Vec::new();
    for j in 0..p.len() {
        if alive[j] {
            out.push(j);
            let (lo, hi) = (cell(p[j] - V3::splat(st[j])), cell(p[j] + V3::splat(st[j])));
            for x in lo[0]..=hi[0] {
                for y in lo[1]..=hi[1] {
                    for z in lo[2]..=hi[2] {
                        for &i in cells.get(&[x, y, z]).into_iter().flatten() {
                            if (p[i] - p[j]).len() <= st[j] {
                                alive[i] = false;
                            }
                        }
                    }
                }
            }
        }
    }
    let st = out.iter().map(|&j| st[j]).collect();
    let p: Vec<V3> = out.iter().map(|&j| p[j]).collect();
    let n: Vec<V3> = p.iter().map(|&q| gradient(f, q)).collect();
    (p.iter().zip(&n).map(|(&q, &n)| q - n * f.sample(q)).collect(), n, st)
}

fn gradient(f: &Field, p: V3) -> V3 {
    let e = 0.25;
    let n = V3(M3::ID.0.map(|a| f.sample(p + a * e) - f.sample(p - a * e)));
    n / (n.len() + 1e-9)
}

/// Overlapping locks: each starts under the surface, follows it along the flow F and ends a little proud of it.
fn lay_fur(cfg: &Cfg, f: &mut Field, p: &[V3], n: &[V3], flow: &[V3], size: &[f64]) {
    let lift = 0.2;
    let rt = 0.6 * cfg.min_feature() / 2.0;
    let mut locks = Vec::new();
    for i in 0..p.len() {
        let ff = flow[i] - n[i] * flow[i].dot(n[i]);
        let ln = ff.len();
        if ln <= 0.12 {
            continue;
        }
        let (mut ff, z) = (ff / ln, size[i]);
        let (mut path, mut nrm) = (vec![p[i]], vec![n[i]]);
        for _ in 0..3 {
            // walk over the surface as it was before the first lock
            let mut q = path[path.len() - 1] + ff * (0.55 * z);
            let mut nq = V3::splat(0.0);
            for _ in 0..2 {
                nq = gradient(f, q);
                q = q - nq * f.sample(q).clamp(-0.6, 0.6);
            }
            ff = ff - nq * ff.dot(nq);
            ff = ff / (ff.len() + 1e-9);
            path.push(q);
            nrm.push(nq);
        }
        locks.push((z, path, nrm));
    }
    for (z, path, nrm) in locks {
        let rs = [0.42 * z, 0.42 * z, 0.34 * z, (0.2 * z).max(rt)];
        let up = [-0.1 * z, 0.06 * z, 0.14 * z, lift * z * 0.9];
        let pts: Vec<V3> = (0..4).map(|j| path[j] + nrm[j] * (up[j] - rs[j])).collect();
        f.add(Tube::new(&pts, &rs, false), 0.04);
    }
}

/// The plume: a flat core under overlapping locks that sweep out and up from it.
fn tail(cfg: &Cfg, f: &mut Field, ss: Local) -> (V3, V3, V3, V3) {
    let qq = catmull(
        &[
            v(0.0, 3.6, 1.9),
            v(-0.1, 5.4, 1.7),
            v(-0.5, 7.0, 3.0),
            v(-1.0, 7.6, 5.6),
            v(-1.6, 7.2, 8.6),
            v(-2.2, 6.3, 11.4),
            v(-2.7, 6.0, 13.8),
            v(-3.0, 7.0, 15.6),
            v(-2.9, 8.5, 15.5),
            v(-2.6, 9.1, 14.2),
        ],
        12,
    );
    let widths = [1.2, 1.7, 2.4, 3.0, 3.3, 3.3, 3.0, 2.5, 1.9, 1.0];
    let s = common::arclen(&qq);
    let si: Vec<f64> = linspace(0.0, s[s.len() - 1], 600).collect();
    let end = si[si.len() - 1];
    let p: Vec<V3> =
        si.iter().map(|&g| V3([0, 1, 2].map(|k| interp(g, &s, &qq.iter().map(|q| q[k]).collect::<Vec<_>>())))).collect();
    let knots: Vec<f64> = linspace(0.0, 1.0, widths.len()).collect();
    let w: Vec<f64> = si.iter().map(|&g| interp(g / end, &knots, &widths)).collect();
    let tt: Vec<V3> = common::gradient(&p).into_iter().map(V3::unit).collect();
    let aa: Vec<V3> = tt.iter().map(|&t| (v(1.0, 0.0, 0.0) - t * t[0]).unit()).collect();
    let bb: Vec<V3> = tt.iter().zip(&aa).map(|(&t, &a)| t.cross(a)).collect();
    let flat: f64 = 0.6;
    let mut ops = Vec::<Op>::new();
    let core: f64 = 0.62;
    for i in (0..p.len() - 1).step_by(12) {
        let m = ss.r * M3([aa[i], bb[i], tt[i]]);
        ops.push(add(Ellipsoid(ss.p(p[i]), v(core * w[i], core * flat * w[i] + 0.15, 0.9), m), 0.25));
    }
    let mut rng = Rng::new(77);
    let rt = cfg.pick(0.27, 0.55);
    let (pitch, wide) = cfg.choose((1.15, 1.2), (1.6, 1.7));
    let (mut x, mut ring) = (0.2, 0_i64);
    let last = si.len() as i64 - 1;
    while x < end {
        let i = (x / end * last as f64) as i64;
        let n = 5.max((2.0 * PI * w[i as usize] * 0.75 / wide).round_ties_even() as usize);
        for j in 0..n {
            let a = 2.0 * PI * (j as f64 + 0.5 * (ring % 2) as f64 + rng.uniform(-0.18, 0.18)) / n as f64;
            let ca = a.cos();
            let i0 = (i + rng.integers(-6, 7)).max(0).min(last);
            let ln = (0.75 + 0.45 * w[i0 as usize]) * rng.uniform(1.3, 1.75);
            let mut q = Vec::new();
            for (vv, rad) in [(0.0, 0.42), (0.3, 0.7), (0.65, 0.92), (1.0, 1.06 + 0.12 * ca.abs())] {
                let g = x + (i0 - i) as f64 * end / last as f64 + vv * ln;
                let m = ((g / end * last as f64) as i64).min(last);
                let m = if m < 0 { m + last + 1 } else { m } as usize;
                let over = 0.0_f64.max(g - end);
                let ww = w[m].max(0.9) * rad * (if over == 0.0 { 1.0 } else { 0.25_f64.max(1.0 - over * 0.5) });
                let twist = a + 0.22 * vv * (3.0 * x).sin();
                q.push(ss.p(p[m] + tt[m] * over + aa[m] * ww * twist.cos() + bb[m] * ww * flat * twist.sin()));
            }
            let rb = cfg.pick(0.62, 0.8);
            let q = catmull(&q, 3);
            let rs: Vec<f64> =
                linspace(0.0, 1.0, q.len()).map(|t| interp(t, &[0.0, 0.3, 0.65, 1.0], &[rb, rb * 1.08, rb * 0.84, rt])).collect();
            ops.push(add(Tube::new(&q, &rs, true), 0.04));
        }
        x += pitch;
        ring += 1;
    }
    f.apply_ops(&ops);
    (ss.p(p[330]), ss.r * tt[330], ss.r * aa[330], ss.r * bb[330])
}

fn fingers(f: &mut Field, pts: &[[V3; 3]], r: f64) {
    for q in pts.iter() {
        f.add(Tube::new(q, &[r * 1.08, r, r * 0.92], false), 0.05);
    }
}

fn sign(x: f64) -> f64 {
    if x == 0.0 { 0.0 } else { x.signum() }
}

/// The animal in a field of its own, so that its fur leaves the feeder alone.
fn squirrel(cfg: &Cfg, hh: f64, h: f64, r_top: f64, seed: u64) -> Field {
    let (ss, l0) = (seat_frame(hh), feeder_frame(hh));
    let mut f = Field::new(v(-10.5, -7.5, hh + 2.0), v(7.0, r_top + 0.6, hh + 24.0), h);
    let hl = Local { c: ss.p(v(0.1, -1.5, 9.9)), r: ss.r * rot(4.0, 9.0, 15.0), s: 1.0 }; // turned to its left, cocked
    let mut ops = Vec::<Op>::new();
    for (c, r) in [
        (v(0.0, 2.0, 2.7), v(3.0, 2.9, 3.0)),
        (v(0.0, 0.4, 3.3), v(2.8, 2.6, 3.0)),
        (v(0.0, 1.1, 5.6), v(2.5, 2.3, 2.7)),
        (v(0.0, -0.2, 6.5), v(2.3, 2.0, 2.4)),
        (v(0.0, -0.4, 8.0), v(2.0, 1.9, 1.8)),
    ] {
        ops.push(add(ss.ball(c, r), 0.9));
    }
    let mut feet = Vec::new();
    for sx in [-1.0, 1.0] {
        // folded hind leg: hip, knee up beside the belly, heel under the rump
        let on = |x: f64, y: f64, u: f64| l0.p(v(x, y, RIDGE - x.abs() * SLOPE.tan() + u));
        let (he, ba) = (on(sx * 3.35, 1.3, 1.15), on(sx * 3.75, -2.6, 0.95));
        let (hip, kn) = (ss.p(v(sx * 1.9, 2.2, 2.4)), ss.p(v(sx * 3.15, -1.5, 2.1)));
        ops.push(add(Tube::new(&[hip, ss.p(v(sx * 2.7, 0.5, 2.5)), kn], &[2.3, 2.05, 1.25], true), 0.5));
        ops.push(add(Tube::new(&[kn, he], &[1.05, 0.8], true), 0.3));
        let d = (ba - he).unit();
        let nr = (l0.r * v(sx * SLOPE.sin(), 0.0, SLOPE.cos())).unit();
        let s = d.cross(nr);
        ops.push(add(Ellipsoid((he + ba) / 2.0 - nr * 0.15, v(1.0, 2.45, 0.75), M3([s, d, nr])), 0.25));
        feet.push((ba, d, s, nr));
    }
    // right arm round the acorn, left hand at the mouth
    let ac = ss.p(v(-0.55, -3.75, 5.0));
    let arm_r = [v(-1.8, -0.7, 7.0), v(-3.3, -1.9, 5.0), v(-2.4, -4.4, 4.4)].map(|q| ss.p(q));
    let arm_l = [v(1.8, -0.7, 7.0), v(3.5, -2.3, 5.5), v(2.75, -4.35, 6.9)].map(|q| ss.p(q));
    for a in [arm_r, arm_l] {
        ops.push(add(Tube::new(&a, &[1.25, 1.0, 0.66], true), 0.35));
    }
    f.apply_ops(&ops);
    head_mass(cfg, &mut f, hl, (1.0, 1.22), 0.7);

    // ---- coat
    let mut bare: Vec<(V3, f64)> = vec![(hl.p(v(0.0, -3.5, -0.5)), 1.5)];
    bare.extend([-1.0, 1.0].map(|sx| (hl.p(v(sx * 2.1, -2.0, 0.6)), 1.5)));
    bare.extend([-1.0, 1.0].map(|sx| (hl.p(v(sx * 2.3, 0.85, 3.5)), 1.35)));
    bare.extend([arm_r, arm_l].map(|a| (a[2], 0.9)));
    bare.push((ac, 1.7));
    bare.extend(feet.iter().map(|&(b, d, _, _)| (b - d * 0.7, 1.9)));
    let hc = hl.c;

    let keep = |p: V3| bare.iter().all(|&(c, r)| (p - c).len() > r) && ss.inv(p)[2] > -1.0;
    let headness = |p: V3| ((3.9 - (p - hc).len()) / 0.7).clamp(0.0, 1.0);
    let size = |p: V3| {
        let q = ss.inv(p);
        let chest = (1.0 - (q - v(0.0, -2.3, 6.8)).zip(v(2.2, 1.6, 1.7), |a, b| a / b).len()).clamp(0.0, 0.4) / 0.4;
        cfg.pick(1.0, 1.45) * (0.95 - 0.27 * headness(p) + 0.3 * chest)
    };

    let (p, n, z) = surface(&f, &|p: V3| size(p) * 0.8, seed, &keep);
    let flow: Vec<V3> = p
        .iter()
        .map(|&p| {
            let q = ss.inv(p);
            // down the body and back
            let mut ff = v(0.0, 0.35, -1.0) + v(0.25 * sign(q[0]), 0.0, 0.0);
            let leg = ((q[0].abs() - 1.6) / 0.8).clamp(0.0, 1.0) * f64::from(q[2] < 4.4);
            ff = ff * (1.0 - leg) + v(0.8 * sign(q[0]), 0.6, -0.6) * leg;
            for a in [arm_r, arm_l] {
                // along the arms
                for i in [0, 1] {
                    let u = ss.r.inv(a[i + 1] - a[i]);
                    let ln = u.len();
                    let t = ((p - a[i]).dot(a[i + 1] - a[i]) / ln.powi(2)).clamp(0.0, 1.0);
                    if (p - (a[i] + (a[i + 1] - a[i]) * t)).len() < 1.35 {
                        ff = u / ln;
                    }
                }
            }
            let ff = ss.r * ff;
            let hd = headness(p);
            let away = (p - hl.p(v(0.0, -4.2, -0.3))).unit();
            ff * (1.0 - hd) + (away + v(0.0, 0.0, -0.25)) * hd
        })
        .collect();
    lay_fur(cfg, &mut f, &p, &n, &flow, &z);
    for sx in [-1.0, 1.0] {
        // cheek ruff, standing off the neck
        for j in 0..3 {
            let jf = f64::from(j);
            let c = v(if sx > 0.0 { 2.65 } else { -2.25 }, -0.5 + 0.55 * jf, -0.9 - 0.4 * jf);
            let d = v(sx * 0.75, 0.75, -0.55 - 0.1 * jf).unit();
            f.add(
                Tube::new(
                    &[hl.p(c - d * 0.3), hl.p(c + d * 0.35), hl.p(c + d * 0.85 + v(0.0, 0.0, -0.35))],
                    &[0.6, 0.52, cfg.r_feature(0.25)],
                    false,
                ),
                0.08,
            );
        }
    }
    for (x, y, z0) in [
        (0.0, -2.0, 7.5),
        (-0.9, -1.9, 7.3),
        (0.9, -1.9, 7.3),
        (-0.45, -2.15, 6.8),
        (0.5, -2.15, 6.8),
        (1.3, -1.9, 6.4),
        (0.15, -2.3, 6.1),
    ] {
        // bib
        f.add(
            Tube::new(
                &[ss.p(v(x, y + 0.3, z0 + 0.4)), ss.p(v(x * 1.05, y - 0.25, z0 - 0.4)), ss.p(v(x * 1.1, y - 0.4, z0 - 1.3))],
                &[0.6, 0.52, cfg.r_feature(0.26)],
                false,
            ),
            0.06,
        );
    }
    let (at, tt, ta, tb) = tail(cfg, &mut f, ss);
    face(cfg, &mut f, hl, true);
    // acorn and hands
    acorn(cfg, &mut f, ac, ss.r * rot(-16.0, -14.0, 0.0), 1.0);
    let r = cfg.pick(0.33, 0.56);
    let al = Local { c: ac, r: ss.r, s: 1.0 };
    f.add(Sphere(arm_r[2], 0.78), 0.25);
    let n = cfg.choose(4, 3);
    fingers(
        &mut f,
        &linspace(0.05, -1.4, n)
            .map(|z| [al.p(v(-1.55, -1.0, z)), al.p(v(-0.85, -1.62, z - 0.05)), al.p(v(0.05, -1.72, z - 0.15))])
            .collect::<Vec<_>>(),
        r,
    );
    // left hand pinching a seed at the corner of the mouth
    let wr = arm_l[2];
    let hand = ss.p(v(2.35, -4.95, 7.45));
    f.add(Tube::new(&[wr, hand], &[0.72, 0.72], false), 0.2);
    let sd = hl.p(v(1.0, -4.35, -1.65));
    let u = (sd - hand).unit();
    let vv = u.cross(UP).unit();
    let w = vv.cross(u);
    for j in 0..n {
        let a2 = -0.9 + 1.8 * j as f64 / (n as f64 - 1.0);
        let o = (vv * a2.cos() * 0.9 + w * a2.sin()) * 0.62;
        f.add(
            Tube::new(&[hand + o * 0.8, hand + u * 0.6 + o * 1.05, sd - u * 0.1 + o * 0.6], &[r * 1.05, r, r * 0.92], false),
            0.05,
        );
    }
    seed_shape(cfg, &mut f, sd, (hl.p(v(0.3, -3.6, -1.3)) - sd).unit(), 1.15);
    // toes with claws, over the edges of the shingles
    let k = cfg.choose(5, 3);
    for &(b, d, s, nr) in feet.iter() {
        for j in linspace(-1.0, 1.0, k) {
            let a2 = b + s * j * 0.82 - d * (0.25 + 0.3 * j.abs()) - nr * 0.2;
            let e = (d + s * j * 0.32).unit();
            let m2 = a2 + e * 0.75 + nr * 0.12;
            let t2 = a2 + e * 1.35 - nr * 0.2;
            f.add(Tube::new(&[a2, m2, t2], &cfg.choose(vec![0.42, 0.37, 0.34], vec![0.6, 0.6, 0.58]), false), 0.05);
            if !cfg.fdm {
                f.add(Cone(t2, t2 + e * 0.35 - nr * 0.32, 0.27, 0.2), 0.03);
            }
        }
    }
    // the arrow in the tail
    let d = (ta * 0.93 + tb * 0.22 + UP * -0.3).unit();
    let c = at + tt * 0.6;
    arrow(cfg, &mut f, c - d * 6.7, c + d * 5.3, UP, true, true);
    f
}

/// The second squirrel, in the entrance hole.
fn young(cfg: &Cfg, f: &mut Field, hh: f64) {
    let l = feeder_frame(hh);
    let hl = Local { c: l.p(v(0.0, -5.15, 2.75)), r: l.r * rot(-4.0, -12.0, -8.0), s: 0.56 };
    f.add(l.cone(v(0.0, -3.4, 2.3), v(0.0, -4.8, 2.5), 1.2, 1.1), 0.05);
    head_mass(cfg, f, hl, (1.2, 1.12), 0.6);
    face(cfg, f, hl, false);
    let r = cfg.pick(0.3, 0.56);
    for sx in [-1.0, 1.0] {
        let c = l.p(v(sx * 1.65, -4.75, 1.05));
        f.add(Sphere(c, 0.58), 0.1);
        for j in cfg.choose(vec![-1.0, 0.0, 1.0], vec![-0.6, 0.6]).into_iter() {
            let q = v(sx * 1.65 + j * 0.46, -4.95, 1.15);
            f.add(Tube::new(&[l.p(q), l.p(q + v(0.0, -0.5, -0.05)), l.p(q + v(0.0, -0.65, -0.55))], &vec![r; 3], false), 0.05);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1903;
    let dd = DIAM;
    let (_, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.108);
    let mut g = Field::new(v(-r_top, -r_top, hh - 0.8), v(r_top, r_top, hh + 7.2), h);
    feeder(cfg, &mut g, hh, seed);
    young(cfg, &mut g, hh);
    lawn(cfg, &mut g, hh, seed);
    g.floor(hh - 0.6);
    g.within(r_top - 0.15);
    let f = squirrel(cfg, hh, h, r_top, seed);
    let solid = f.d.iter().enumerate().filter(|(_, d)| **d < 0.0).map(|(i, _)| i % f.n[2]).max().unwrap_or(0);
    let head_top = f.lo[2] + solid as f64 * f.h - hh;
    let base = textured_base(dd, Style::Earth, seed, cfg)?;
    figure(base.union(&g.to_solid()?).union(&f.to_solid()?), &[("head_top", head_top)])
}
