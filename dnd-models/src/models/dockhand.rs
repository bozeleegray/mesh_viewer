//! Dockhand (#1741), Medium NPC, 25 mm base: a half-orc woman carrying a cask up the gangplank. It rides on a folded
//! sack on her right shoulder, the right hand flat against its side; her head leans out of its way and a cargo hook
//! swings from the left fist. Striped shirt with torn-off sleeves, tattooed arms, sash, rolled trousers, bandanna, one
//! tusk broken. Base: dock boards, the gangplank on its timbers, a heap of net with cork floats, two sacks of grain, and
//! a rat going aboard by the mooring line.
//! x > 0 is her left side.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::figure::{arm_ops, grip_ops, head_ops, open_hand_ops};
use crate::kits::sculpt::*;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const H: f64 = 3.2; // base_dims(DIAM).1
const FLOOR: f64 = 0.35;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Center line, half width and rise of the gangplank.
const PLANK: (f64, f64, f64) = (-0.2, 3.1, 0.2);
const HS: f64 = 1.08;

/// Top of the gangplank over the base top.
fn plank_z(y: f64) -> f64 {
    2.75 - PLANK.2 * y
}
/// Point over the base top.
fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}
/// Point over the plank under her hips.
fn b(x: f64, y: f64, z: f64) -> V3 {
    at(x, y, z + 2.7)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, _, r_top) = base_dims(DIAM);
    let mut o = vec![dock(r_top)];
    gangplank(&mut o);
    mooring(cfg, &mut o);
    net(cfg, &mut o);
    sacks(cfg, &mut o);
    dockhand(cfg, &mut o);
    Ok(finish(cfg, DIAM, 0.1, cfg.pick(0.04, 0.12), &o)?.into())
}

// ---------------------------------------------------------------- base
/// Weathered dock boards with nail heads.
fn dock(r_top: f64) -> Op {
    let (n1, n2) = (Noise2::new(1.0, 1741), Noise2::new(3.0, 1742));
    ground(H, r_top, 0.9, move |x, y| {
        const W: f64 = 2.6;
        let i = ((y + 0.7) / W).floor();
        let y0 = y + 0.7 - (i + 0.5) * W;
        let x0 = modulo(x + 5.3 * (i * 2.4).sin(), 13.0) - 6.5;
        let gap = (W / 2.0 - y0.abs()).min(6.5 - x0.abs());
        let grain = 0.05 * n1.at(x * 0.35 + i * 7.0, y * 3.2) + 0.03 * (y0 * 9.0 + 1.6 * n2.at(x * 0.6, i * 4.0)).sin();
        let nail = bump((6.5 - x0.abs() - 0.6).hypot(y0.abs() - 0.7), 0.4) * 0.17;
        FLOOR + 0.07 * (i * 5.1).sin() + grain + nail - 0.42 * bump(gap, 0.36)
    })
}

/// Two boards held together by cleats, their upper end on stacked timbers.
fn gangplank(o: &mut Vec<Op>) {
    let (cx, w, rise) = PLANK;
    let n = Noise2::new(1.0, 1743);
    let boards = move |p: V3| {
        let (x, y) = (p[0] - cx, p[1]);
        let d = p[2] - H - plank_z(y);
        let grain = 0.05 * n.at(x * 3.4, y * 0.35) + 0.03 * (x * 9.0 + (0.7 * y).sin()).sin() - 0.3 * bump(x - 0.1, 0.3);
        // the ends of the two boards do not quite meet
        let end = if x > 0.1 { -10.4 } else { -10.1 };
        smax((d - grain).max(-0.85 - d) * 0.95, (x.abs() - w).max(end - y).max(y - 9.8), 0.12)
    };
    o.push(add(Func(boards, at(cx - w - 0.3, -10.7, 0.0), at(cx + w + 0.3, 10.1, 5.4)), 0.0));
    let tilt = rot(-rise.atan().to_degrees(), 0.0, 0.0);
    for (k, y) in [-8.6, -5.9, -1.4, 1.3, 6.9].into_iter().enumerate() {
        let l = Local::new(at(cx, y, plank_z(y)), tilt * rot(0.0, 0.0, [1.5, -1.0, 1.0, -2.0, 1.2][k]), 1.0);
        o.push(add(l.cuboid([0.0, 0.0, 0.1], [w - 0.15, 0.4, 0.32], 0.1), 0.03));
        for s in SIDES {
            for x in [0.7, 2.3] {
                o.push(add(l.sphere([s * x, 0.0, 0.4], 0.21), 0.02));
            }
        }
    }
    // timbers under it
    for (y, z, tall, out, turn) in [(-8.7, 0.95, 0.95, 4.1, 2.0), (-8.6, 2.75, 0.95, 3.7, -3.0), (-1.6, 1.15, 1.15, 3.9, 2.0)] {
        let l = Local::new(at(cx, y, z), rot(0.0, 0.0, turn), 1.0);
        o.push(add(l.cuboid([0.0, 0.0, 0.0], [out, 1.0, tall], 0.14), 0.02));
        for s in SIDES {
            o.push(sub(Ring(l.p(s * (out + 0.02), 0.0, 0.0), l.dir(1.0, 0.0, 0.0), 0.5, 0.1), 0.03)); // growth rings
            o.push(sub(l.cone([s * (0.8 + z), -1.02, 0.3], [s * (2.2 + 0.3 * z), -1.02, 0.15], 0.1, 0.07), 0.05)); // checks
        }
    }
}

/// Rope laid of three strands along a line (a smooth, thicker one on FDM).
fn rope(cfg: &Cfg, line: &[V3], r: f64, o: &mut Vec<Op>) {
    if cfg.fdm {
        return o.push(add(Tube::new(line, &vec![r.max(0.5); line.len()], true), 0.05));
    }
    o.push(add(Tube::new(line, &vec![0.74 * r; line.len()], true), 0.04));
    let mut run = 0.0;
    let phase: Vec<f64> = (0..line.len()).map(|i| {
        run += if i > 0 { (line[i] - line[i - 1]).len() } else { 0.0 };
        run * 0.8 / r
    }).collect();
    let n = line.len();
    for k in 0..3 {
        let p: Vec<V3> = (0..n).map(|i| {
            let m = basis(line[(i + 1).min(n - 1)] - line[i.saturating_sub(1)], v(0.31, 0.22, 0.93));
            let a = phase[i] + k as f64 * TAU / 3.0;
            line[i] + (m.0[0] * a.cos() + m.0[1] * a.sin()) * (0.48 * r)
        }).collect();
        o.push(add(Tube::new(&p, &vec![0.54 * r; n], true), 0.02));
    }
}

/// Iron bollard, a pile behind it, and the line between them with the rat on it.
fn mooring(cfg: &Cfg, o: &mut Vec<Op>) {
    let (c, q) = (at(-8.1, -4.9, 0.0), at(-7.5, 7.1, 0.0));
    o.push(add(disc(c - UP * 0.2, c + UP * 0.75, 1.75, 1.6, 0.15), 0.05));
    o.push(add(Cone(c + UP * 0.5, c + UP * 3.9, 1.1, 1.0), 0.15));
    o.push(add(Ellipsoid(c + UP * 4.25, v(1.65, 1.65, 0.72), M3::ID), 0.12));
    for i in 0..6 {
        let a = i as f64 * TAU / 6.0 + 0.3;
        o.push(add(Sphere(c + v(1.35 * a.cos(), 1.35 * a.sin(), 0.75), cfg.pick(0.22, 0.28)), 0.02));
    }
    let pile = move |p: V3| {
        let d = p - q;
        let a = d[1].atan2(d[0]);
        let r = d[0].hypot(d[1]);
        let w = 1.15 + 0.07 * (7.0 * a + 0.8 * d[2]).sin() + 0.05 * (3.0 * a).sin();
        smax(r - w, (d[2] - 5.3 + 0.05 * (r * 11.0).sin()).max(-0.2 - d[2]), 0.18) * 0.85
    };
    o.push(add(Func(pile, q - v(1.4, 1.4, 0.2), q + v(1.4, 1.4, 5.5)), 0.05));
    let r = 0.42;
    for (m, rad, z0, n) in [(c, 1.38, 1.75, 3), (q, 1.48, 2.7, 2)] {
        let n = if cfg.fdm { n - 1 } else { n };
        let pitch = cfg.pick(0.74, 0.95);
        let line: Vec<V3> = linspace(0.0, n as f64 * TAU, 32 * n + 1).map(|a: f64| m + v(rad * a.cos(), rad * a.sin(), z0 + pitch * a / TAU)).collect();
        rope(cfg, &line, r, o);
    }
    // the line leaves both on the plank's side and sags between them
    let (a, e) = (c + v(1.38, 0.1, 2.9), q + v(1.48, -0.1, 3.3));
    let mid = |t: f64| a + (e - a) * t - UP * (4.0 * 1.0 * t * (1.0 - t));
    let line: Vec<V3> = linspace(0.0, 1.0, 60).map(mid).collect();
    rope(cfg, &line, r, o);
    // loose end down the pile
    o.push(add(vine(&[q + v(-0.9, -1.2, 3.4), q + v(-0.7, -1.65, 2.2), q + v(-0.2, -1.6, 0.9), q + v(0.8, -2.0, 0.45)], &[cfg.pick(0.38, 0.5)]), 0.05));
    let t = 0.52;
    rat(cfg, mid(t) + UP * 0.4, mid(t - 0.05) - mid(t + 0.05), o);
}

/// Rat on the line, looking up at the cask, its tail wound once round the rope.
fn rat(cfg: &Cfg, c: V3, dir: V3, o: &mut Vec<Op>) {
    let l = Local::new(c, basis(UP.perp(dir.unit()), -dir), cfg.pick(1.12, 1.2)); // -y ahead, z up
    o.push(add(l.ell_r([0.0, 0.75, 0.72], [0.85, 1.1, 0.86], rot(8.0, 0.0, 0.0)), 0.05));
    o.push(add(l.ell_r([0.0, -0.4, 0.75], [0.62, 0.95, 0.66], rot(-18.0, 0.0, 0.0)), 0.3));
    let h = Local::new(l.p(0.05, -1.4, 1.3), l.r * rot(-24.0, 0.0, 14.0), l.s);
    o.push(add(h.ell([0.0, 0.0, 0.0], [0.56, 0.68, 0.52]), 0.2));
    o.push(add(h.cone([0.0, -0.35, -0.05], [0.0, -1.05, -0.14], 0.4, cfg.pick(0.2, 0.32)), 0.12));
    o.push(add(h.sphere([0.0, -1.18, -0.1], 0.16), 0.03));
    for s in SIDES {
        o.push(add(h.disc([s * 0.5, 0.25, 0.46], [s * 0.58, 0.0, 0.52], cfg.pick(0.4, 0.46), 0.4, 0.08), 0.06));
        if !cfg.fdm {
            o.push(sub(h.sphere([s * 0.6, -0.12, 0.54], 0.22), 0.05));
        }
        o.push(add(h.sphere([s * 0.36, -0.5, 0.2], 0.14), 0.02));
        // haunch and paws round the rope
        o.push(add(l.ell([s * 0.62, 0.85, 0.35], [0.36, 0.68, 0.6]), 0.1));
        o.push(add(l.cone([s * 0.5, 0.45, -0.05], [s * 0.42, 0.05, -0.3], 0.27, 0.24), 0.05));
        o.push(add(l.cone([s * 0.45, -0.75, 0.45], [s * 0.42, -0.95, -0.25], 0.27, 0.23), 0.06));
    }
    let r = cfg.pick(0.24, 0.42);
    let mut tail = vec![[0.0, 1.7, 0.6], [0.0, 2.2, 0.2]];
    for i in 0..9 {
        let a = i as f64 * TAU / 8.0;
        tail.push([0.5 * a.sin(), 2.45 + 0.14 * i as f64, -0.38 + 0.5 * a.cos()]);
    }
    o.push(add(l.vine(&tail, &[0.34, r, r]), 0.05));
}

/// Net thrown down in a heap against the plank, cork floats on its head rope.
fn net(cfg: &Cfg, o: &mut Vec<Op>) {
    let c = at(6.1, 5.3, 0.0);
    let n = Noise2::new(2.6, 1744);
    let fdm = cfg.fdm;
    let heap = std::sync::Arc::new(move |x: f64, y: f64| {
        let (x, y) = (x - c[0], y - c[1]);
        let q = (x / 3.6).hypot(y / 3.8);
        2.3 * (1.0 - q * q).max(0.0).powf(1.5) + 0.55 * n.at(x, y) * step(1.0, 0.6, q) + 0.25 * (2.3 * x + 1.5 * (1.1 * y).sin()).sin() * step(1.0, 0.5, q)
    });
    let top = heap.clone();
    let body = move |p: V3| {
        let z = top(p[0], p[1]);
        let (x, y) = (p[0] - 0.5 * (0.9 * p[1]).sin(), p[1] + 0.45 * (0.8 * p[0]).sin());
        let m = if fdm { 1.75 } else { 1.05 };
        let (u, w) = ((x + y) / m, (x - y) / m);
        let d = |a: f64| (modulo(a, 1.0) - 0.5).abs() * m * 0.707;
        let (du, dw) = (d(u), d(w));
        let cord = if fdm { 0.34 } else { 0.24 };
        let mesh = 0.3 * bump(du, cord).max(bump(dw, cord)) + 0.12 * bump(du.hypot(dw), 0.36); // cords and knots
        (p[2] - H - z - mesh) * 0.55
    };
    let e = v(4.1, 4.3, 0.0);
    o.push(add(Func(body, c - e - UP * 0.3, c + e + UP * 4.2), 0.05));
    let pts: Vec<V3> = [[4.2, 2.6], [5.0, 4.1], [6.8, 3.8], [8.0, 5.3], [6.9, 6.9], [5.0, 7.0], [4.0, 8.4]]
        .iter().map(|p| at(p[0], p[1], heap(p[0], p[1]) + 0.35)).collect();
    let line: Vec<V3> = spline(&pts, 10).into_iter().map(|p| at(p[0], p[1], heap(p[0], p[1]) + 0.32)).collect();
    rope(cfg, &line, 0.36, o);
    for k in [8, 21, 34, 47] {
        let d = (line[k + 1] - line[k - 1]).unit();
        let c = line[k] + UP * 0.2;
        o.push(add(disc(c - d * 0.62, c + d * 0.62, 0.8, 0.8, 0.22), 0.03));
        o.push(sub(Ring(c, d, 0.86, 0.13), 0.05));
    }
}

/// Two sacks of grain with tied ears, one leaning on the other.
fn sacks(cfg: &Cfg, o: &mut Vec<Op>) {
    for (c, m, s) in [(at(6.9, -6.4, 1.45), rot(0.0, 0.0, 38.0), 1.0), (at(7.6, -3.3, 2.0), rot(62.0, 0.0, 62.0), 0.95)] {
        let l = Local::new(c, m, s);
        let sack = move |p: V3| {
            let q = l.local(p);
            let (x, y, z) = (q[0] / 2.6, q[1] / 1.75, q[2] / 1.35);
            // a cushion: superellipse in plan, with creases drawn to the corners
            let r = ((x.powi(4) + y.powi(4)).sqrt() + z * z).sqrt();
            let crease = 0.09 * (5.0 * q[1] + 1.2 * q[0]).sin() * step(0.55, 1.0, x.abs()) + 0.05 * (3.1 * q[0] - 1.4 * q[1]).sin();
            ((r - 1.0) * 1.3 - crease) * 0.75 * l.s
        };
        let e = m.extent(v(2.9, 2.0, 1.6)) * s;
        o.push(add(Func(sack, c - e, c + e), 0.03));
        for a in SIDES {
            for w in SIDES {
                o.push(add(l.cone([a * 2.0, w * 1.2, 0.0], [a * 2.75, w * 1.6, 0.12], 0.5, cfg.pick(0.38, 0.45)), 0.12)); // ears
            }
        }
        // stitched mouth along one end
        if !cfg.fdm {
            for y in linspace(-1.0, 1.0, 7) {
                o.push(add(l.cone([-2.62, y - 0.1, -0.22], [-2.62, y + 0.1, 0.26], 0.16, 0.16), 0.03));
            }
        }
    }
}

// ---------------------------------------------------------------- the dockhand
fn dockhand(cfg: &Cfg, o: &mut Vec<Op>) {
    legs(cfg, o);
    torso(cfg, o);
    let cask = Local::new(b(-4.35, 0.5, 18.5), basis(v(0.05, -1.0, 0.17), UP), 1.0);
    padding(cfg, o);
    barrel(cfg, &cask, o);
    load_arm(cfg, &cask, o);
    hook_arm(cfg, o);
    head(cfg, o);
}

/// Rolled trousers, bare shins, ankle boots; the left foot a step up the plank, the right heel leaving it.
fn legs(cfg: &Cfg, o: &mut Vec<Op>) {
    let up = v(0.0, PLANK.2, 1.0).unit();
    for (s, hip, foot, turn, lift) in [(1.0, b(1.35, 0.7, 7.9), (1.75, -3.7), 9.0, 0.0), (-1.0, b(-1.55, 0.9, 7.9), (-2.0, 4.3), -14.0, 15.0)] {
        let flat = basis(up, v(0.0, 1.0, 0.0)) * rot(0.0, 0.0, turn);
        let m = flat * rot(lift, 0.0, 0.0);
        let sole = at(foot.0, foot.1, plank_z(foot.1));
        let ball = [0.0, -1.7, 0.0];
        let c = Local::new(sole, flat, 1.0).p(ball[0], ball[1], ball[2]) - Local::new(V3::splat(0.0), m, 1.0).p(ball[0], ball[1], ball[2]);
        let f = Local::new(c, m, 1.12);
        let ankle = f.p(0.0, 0.1, 1.45);
        let (knee, _) = two_bone(hip, ankle, 4.15, 4.0, v(0.18 * s, -1.0, 0.1));
        let (thigh, shin) = ((knee - hip).unit(), (ankle - knee).unit());
        let cuff = knee + (ankle - knee) * 0.5;
        let calf = shin.cross(v(1.0, 0.0, 0.0)).unit(); // behind the shin or before it
        let calf = if calf[1] < 0.0 { -calf } else { calf };
        let first = o.len();
        o.push(add(Ellipsoid(hip + v(0.0, 0.7, 0.1), v(1.75, 1.75, 1.7), M3::ID), 0.5)); // seat
        o.push(add(Union(vec![Box::new(Cone(hip, knee, 1.75, 1.32)), Box::new(Cone(knee, cuff, 1.3, 1.28))], 0.5), 0.45));
        o.push(add(Ellipsoid(knee - thigh * 0.1 - calf * 0.45, v(1.0, 1.0, 1.0), M3::ID), 0.3));
        for (k, dz) in [0.0, 0.42].into_iter().enumerate() {
            o.push(add(Ring(cuff + shin * (dz - 0.1), (shin + v(0.08, 0.05 * k as f64, 0.0)).unit(), 1.12 - 0.05 * k as f64, cfg.pick(0.34, 0.4)), 0.08));
        }
        if !cfg.fdm {
            // creases across the lap and behind the knee, a stitched patch on the front knee
            let f = Field::from_ops(&o[first..], cfg.vox(0.16), 0.8);
            let front = -calf;
            let mut line = |pts: &[(f64, f64)], r: &[f64], k: f64| {
                // (along the leg from the knee, degrees round it from the front)
                let p: Vec<V3> = pts.iter().filter_map(|&(t, deg)| {
                    let (d, c) = if t < 0.0 { (thigh, knee + thigh * t) } else { (shin, knee + shin * t) };
                    let n = front.perp(d).unit();
                    let w = d.cross(n);
                    let a = deg.to_radians();
                    on(&f, c, n * a.cos() + w * a.sin(), 4.0).map(|(p, _)| p)
                }).collect();
                if p.len() > 2 {
                    o.push(sub(vine(&p, r), k));
                }
            };
            let fade = [0.05, 0.17, 0.2, 0.15, 0.04];
            for (t, a) in [(-2.9, 0.0), (-2.1, 10.0), (0.7, 0.0), (1.3, -15.0)] {
                line(&[(t, a - 65.0), (t + 0.25, a - 32.0), (t + 0.32, a), (t + 0.2, a + 32.0), (t - 0.05, a + 60.0)], &fade, 0.2);
            }
            for (t, a) in [(-1.0, 180.0), (-0.3, 175.0), (0.55, 185.0)] {
                line(&[(t, a - 75.0), (t, a - 40.0), (t - 0.12, a), (t, a + 40.0), (t, a + 75.0)], &fade, 0.2);
            }
            if s > 0.0 {
                let (t0, t1, w) = (-1.35, -0.15, 30.0);
                line(&[(t0, -w), (t0, 0.0), (t0, w)], &[0.09], 0.02);
                line(&[(t1, -w), (t1, 0.0), (t1, w)], &[0.09], 0.02);
                for x in [-w, w] {
                    line(&[(t0, x), (-0.75, x), (t1, x)], &[0.09], 0.02);
                    for t in [-1.15, -0.75, -0.35] {
                        line(&[(t, x - 7.0), (t, x), (t, x + 7.0)], &[0.09], 0.02);
                    }
                }
            }
        }
        // shin, calf and boot
        o.push(add(Cone(cuff, ankle, 0.95, 0.78), 0.1));
        o.push(add(Ellipsoid(cuff + shin * 0.5 + calf * 0.25, v(0.95, 0.95, 1.2), basis(shin, v(0.0, 1.0, 0.0))), 0.25));
        o.push(add(f.ell([0.0, -0.85, 0.72], [0.98, 1.8, 0.8]), 0.2));
        o.push(add(f.ell([0.0, -1.85, 0.62], [0.95, 0.95, 0.68]), 0.12));
        o.push(add(f.cuboid([0.0, -0.95, 0.13], [0.98, 1.9, 0.2], 0.12), 0.03));
        o.push(add(f.cuboid([0.0, 0.55, 0.2], [0.8, 0.5, 0.28], 0.1), 0.04));
        o.push(add(Cone(f.p(0.0, 0.1, 0.7), f.p(0.0, 0.12, 1.75), 1.02 * f.s, 1.0 * f.s), 0.15));
        o.push(add(Ring(f.p(0.0, 0.12, 1.85), f.dir(0.0, 0.0, 1.0), 0.82 * f.s, cfg.pick(0.3, 0.36)), 0.06));
        if !cfg.fdm {
            for (y, z) in [(-1.35, 1.42), (-1.0, 1.62), (-0.85, 1.95)] {
                o.push(add(f.vine(&[[-0.5, y + 0.12, z - 0.2], [0.0, y - 0.06, z], [0.5, y + 0.12, z - 0.2]], &[0.16]), 0.03)); // laces
            }
        }
    }
}

/// Shirt with knitted stripes, its sleeves torn off at the shoulder; sash with its ends blown back; a sheath knife.
fn torso(cfg: &Cfg, o: &mut Vec<Op>) {
    let rows = [
        (6.7, 2.7, 2.4, -0.15, 0.95), (8.1, 3.15, 2.65, -0.15, 0.95), (9.3, 2.75, 2.25, -0.1, 0.75), (10.3, 2.6, 2.05, -0.05, 0.6), (11.8, 2.95, 2.35, 0.0, 0.4),
        (13.0, 3.3, 2.65, 0.05, 0.25), (14.3, 3.1, 2.1, 0.1, 0.25), (15.3, 2.1, 1.6, 0.2, 0.1), (16.2, 1.25, 1.25, 0.35, -0.15),
    ];
    let shape = Profile(rows.iter().map(|&(z, a, d, x, y)| [b(0.0, 0.0, z)[2], a, d, x, y]).collect());
    let z0 = b(0.0, 0.0, 0.0)[2];
    let (lo, hi) = shape.bbox(0.9);
    let mut t: Vec<Op> = Vec::new();
    let s = shape.clone();
    // skin at the neckline and trousers at the hips
    t.push(add(Func(move |p: V3| {
        let (_, r, rc) = s.polar(p[0], p[1], p[2]);
        let z = p[2] - z0;
        smax((r - rc + 0.12) * 0.85, (6.7 - z).max(z - 16.2), 0.5)
    }, lo, hi), 0.5));
    let s = shape.clone();
    let (deep, wide) = (cfg.pick(0.24, 0.26), cfg.pick(1.1, 1.5));
    t.push(add(Func(move |p: V3| {
        let (a, r, rc) = s.polar(p[0], p[1], p[2]);
        let z = p[2] - z0;
        let inner = step(0.6, 1.4, r);
        // pulled up on the side of the load
        let fold = 0.1 * inner * (5.0 * a + 1.1 * z).sin() * step(9.6, 10.6, z) * step(13.0, 11.2, z);
        let blouse = 0.32 * bump(z - 10.75, 0.9);
        let bust = 0.65 * bump(z - 12.75, 1.5) * bump(a.abs() - 0.52, 0.62);
        let sag = z + 0.12 * (3.0 * a).sin() - 0.25 * bump(a, 1.2) - 0.05 * (p[0] + 3.0).max(0.0);
        let stripe = 0.5 * deep * (TAU * sag / wide).sin();
        let neck = 15.55 - 1.35 * bump(a, 1.1) - 0.3 * bump(PI - a.abs(), 1.0);
        smax((r - rc - 0.16 - fold - blouse - bust - stripe) * 0.8, (9.4 - z).max((z - neck) * 0.8), 0.12)
    }, lo, hi), 0.0));
    let probe = Field::from_ops(&t, cfg.vox(0.16), 0.8);
    let spot = |deg: f64, z: f64| {
        let (c, d) = shape.ray(deg, z0 + z);
        on(&probe, c, d, 5.0).map(|(p, n)| Local::new(p, basis(UP, -n), 1.0)) // -y is outward
    };
    o.extend(t);
    // bound neckline
    let line: Vec<V3> = linspace(-180.0, 180.0, 37).filter_map(|deg| {
        let a: f64 = f64::to_radians(deg);
        spot(deg, 15.4 - 1.35 * bump(a, 1.1) - 0.3 * bump(PI - a.abs(), 1.0)).map(|l| l.c)
    }).collect();
    o.push(add(Tube::new(&line, &vec![cfg.pick(0.26, 0.36); line.len()], false), 0.06));
    // sash: three folds of cloth round the waist
    for k in 0..3 {
        let k = k as f64;
        let line: Vec<V3> = linspace(0.0, 360.0, 49).filter_map(|deg: f64| {
            let a = deg.to_radians();
            spot(deg, 9.1 + 0.5 * k + 0.16 * (a + 1.7 * k).sin()).map(|l| l.p(0.0, 0.05, 0.0))
        }).collect();
        o.push(add(Tube::new(&line, &vec![cfg.pick(0.42, 0.46); line.len()], false), 0.06));
    }
    if let Some(l) = spot(52.0, 9.55) {
        o.push(add(l.ell_r([0.0, -0.35, 0.0], [0.72, 0.52, 0.62], rot(0.0, 20.0, 0.0)), 0.06));
        for (x, len, r) in [(0.35, 2.6, 0.62), (-0.35, 3.3, 0.7)] {
            let end = [[x * 0.3, -0.4, -0.2], [x, -0.75, -0.35 * len], [x + 0.35, -0.45, -0.7 * len], [x + 0.75, 0.0, -len]];
            for w in [-0.24, 0.0, 0.24] {
                let e = end.map(|q| [q[0] + w * (1.0 - q[2] / 1.7), q[1] + 0.3 * w * w, q[2]]);
                o.push(add(l.vine(&e, &[0.3, cfg.pick(0.3, 0.42) * (0.7 + 0.4 * r)]), 0.08));
            }
        }
    }
    // sheath knife across the small of her back
    if let Some(l) = spot(165.0, 9.4) {
        let k = Local::new(l.p(0.0, -0.55, 0.0), l.r * rot(0.0, 68.0, 0.0), 1.0);
        o.push(add(k.cuboid([0.0, 0.0, -0.95], [0.55, 0.32, 1.35], 0.2), 0.05));
        o.push(add(k.cone([0.0, 0.0, -2.0], [0.0, 0.0, -2.75], 0.42, 0.32), 0.1));
        o.push(add(k.cuboid([0.0, 0.0, 0.42], [0.62, 0.42, 0.16], 0.08), 0.03));
        o.push(add(k.cone([0.0, 0.0, 0.5], [0.0, 0.0, 1.9], cfg.pick(0.34, 0.42), cfg.pick(0.4, 0.46)), 0.05));
        o.push(add(k.sphere([0.0, 0.0, 2.0], 0.48), 0.05));
    }
}

/// Folded sack between the shoulder and the cask, its ends hanging before and behind.
fn padding(cfg: &Cfg, o: &mut Vec<Op>) {
    let r = cfg.pick(0.38, 0.46);
    for k in 0..2 {
        let k = k as f64;
        for i in 0..6 {
            let x = -5.25 + 0.52 * i as f64 + 0.15 * k;
            let sag = 0.12 * (2.1 * i as f64 + k).sin();
            let ends = 0.9 * k;
            let p = [b(x - 0.1, -2.55 + 0.35 * k, 14.35 + ends + sag), b(x, -2.05, 15.65 + 0.4 * k), b(x, 0.4, 16.0 + 0.35 * k), b(x, 2.5, 15.25 + 0.4 * k), b(x + 0.1, 3.0 - 0.3 * k, 14.0 + ends - sag)];
            o.push(add(vine(&p, &[r]), 0.16));
        }
    }
}

/// Cask: staves, four flat hoops with rivets, the bung on top, a head at each end, an anchor burned into the front one.
fn barrel(cfg: &Cfg, l: &Local, o: &mut Vec<Op>) {
    let l = *l;
    const HALF: f64 = 3.7;
    let radius = |z: f64| 2.12 + 0.5 * (1.0 - (z / HALF).powi(2));
    let seam = cfg.pick(0.17, 0.1);
    let staves = move |p: V3| {
        let q = l.local(p);
        let (r, z) = (q[0].hypot(q[1]), q[2]);
        let a = q[1].atan2(q[0]);
        let hoop = [0.95, 1.65, 2.75, 3.35].chunks(2).any(|h| z.abs() > h[0] && z.abs() < h[1]);
        let i = modulo(a / TAU * 16.0, 1.0) - 0.5;
        let w = radius(z) + if hoop { 0.2 } else { -seam * bump(0.5 - i.abs(), 0.2) };
        smax((r - w) * 0.85, z.abs() - HALF, 0.08)
    };
    let e = l.r.extent(v(3.0, 3.0, HALF + 0.2));
    o.push(add(Func(staves, l.c - e, l.c + e), 0.02));
    for s in SIDES {
        o.push(sub(l.disc([0.0, 0.0, s * (HALF - 0.42)], [0.0, 0.0, s * (HALF + 0.5)], 1.55, 1.62, 0.04), 0.04));
        for x in [-0.95, 0.95] {
            if !cfg.fdm {
                // joints of the head boards
                let y = (1.5f64 * 1.5 - x * x).sqrt();
                o.push(sub(l.cone([x, -y, s * (HALF - 0.4)], [x, y, s * (HALF - 0.4)], 0.09, 0.09), 0.03));
            }
        }
    }
    for z in [-3.05, -1.3, 1.3, 3.05] {
        for a in [1.1f64, 2.5] {
            let r = radius(z) + 0.2;
            o.push(add(l.sphere([r * a.cos(), r * a.sin(), z], cfg.pick(0.19, 0.26)), 0.02));
        }
    }
    let top = radius(0.0);
    o.push(add(l.disc([0.0, top - 0.3, 0.0], [0.0, top + 0.38, 0.0], 0.5, 0.42, 0.06), 0.03));
    if !cfg.fdm {
        // brand
        let z = HALF - 0.36;
        let r = 0.15;
        let mut mark = |p: &[[f64; 3]]| o.push(sub(l.vine(p, &[r]), 0.02));
        mark(&[[0.0, 0.85, z], [0.0, -1.0, z]]);
        mark(&[[-0.5, 0.55, z], [0.5, 0.55, z]]);
        mark(&[[-0.75, -0.35, z], [-0.5, -0.85, z], [0.0, -1.05, z], [0.5, -0.85, z], [0.75, -0.35, z]]);
        o.push(sub(Ring(l.p(0.0, 1.1, z), l.dir(0.0, 0.0, 1.0), 0.26, 0.12), 0.02));
    }
}

/// Bare arm out of a torn-off sleeve.
fn arm(cfg: &Cfg, sx: f64, sh: V3, el: V3, wr: V3, o: &mut Vec<Op>) {
    let mut a = arm_ops(1.24, sx, sh, el, wr, 1.0);
    a.push(add(Sphere(sh, 1.42), 0.5));
    // tattoos: a band of rope and waves round the forearm, an anchor on the shoulder
    let f = Field::from_ops(&a, cfg.vox(0.14), 0.6);
    o.extend(a);
    let u = (el - sh).unit();
    let r = cfg.pick(0.27, 0.38);
    let n = 26;
    let edge: Vec<V3> = (0..=n).filter_map(|i| {
        let t = i as f64 / n as f64 * TAU;
        let m = basis(u, UP);
        let d = m.0[0] * t.cos() + m.0[1] * t.sin();
        on(&f, sh + u * (0.45 + 0.13 * (5.0 * t).sin()), d, 4.0).map(|(p, _)| p)
    }).collect();
    o.push(add(Tube::new(&edge, &vec![r; edge.len()], false), 0.12)); // frayed armhole
    if cfg.fdm {
        return;
    }
    let fore = (wr - el).unit();
    let m = basis(fore, UP);
    let mut band = |s: &dyn Fn(f64) -> f64, n: usize, r: f64| {
        let p: Vec<V3> = (0..=n).filter_map(|i| {
            let t = i as f64 / n as f64 * TAU;
            on(&f, el + fore * s(t), m.0[0] * t.cos() + m.0[1] * t.sin(), 3.0).map(|(p, _)| p)
        }).collect();
        o.push(sub(Tube::new(&p, &vec![r; p.len()], false), 0.02));
    };
    band(&|_| 1.15, 40, 0.13);
    band(&|t| 1.75 + 0.3 * (7.0 * t).sin(), 84, 0.14);
    band(&|_| 2.35, 40, 0.13);
    band(&|_| 2.75, 40, 0.11);
    // anchor on the outside of the upper arm
    let out = v(sx, -0.75, 0.1).perp(u).unit();
    let side = u.cross(out).unit();
    let mut line = |pts: &[(f64, f64)], r: f64| {
        let p: Vec<V3> = spline(&pts.iter().map(|&(x, z)| sh + u * (1.85 + z) + side * x).collect::<Vec<_>>(), 5)
            .into_iter().filter_map(|c| on(&f, c, out, 4.0).map(|(p, _)| p)).collect();
        o.push(sub(Tube::new(&p, &vec![r; p.len()], false), 0.02));
    };
    line(&[(0.0, -0.7), (0.0, 0.95)], 0.13);
    line(&[(-0.4, -0.4), (0.4, -0.4)], 0.12);
    line(&[(-0.75, 0.4), (-0.4, 0.85), (0.0, 1.0), (0.4, 0.85), (0.75, 0.4)], 0.13);
}

/// Right arm: elbow out in front, the hand flat on the outside of the cask, its fingers over the top.
fn load_arm(cfg: &Cfg, cask: &Local, o: &mut Vec<Op>) {
    let sh = b(-3.35, 0.2, 14.4);
    let hold = |deg: f64, z: f64, off: f64| {
        let a = deg.to_radians();
        let r = 2.12 + 0.5 * (1.0 - (z / 3.7f64).powi(2)) + off;
        cask.p(-r * a.cos(), r * a.sin(), z)
    };
    // is local -x her right? the frame turns with the axis, so ask it
    let right = if cask.dir(1.0, 0.0, 0.0)[0] > 0.0 { 1.0 } else { -1.0 };
    let place = |deg: f64, z: f64, off: f64| if right > 0.0 { hold(deg, z, off) } else { hold(180.0 - deg, z, off) };
    let hand = place(-6.0, 2.15, 0.38);
    let wrist = place(-34.0, 2.35, 0.75);
    let (el, wr) = two_bone(sh, wrist, 3.9, 3.8, v(-0.75, -0.75, -0.75));
    arm(cfg, -1.0, sh, el, wr, o);
    let palm = cask.c + cask.dir(0.0, 0.0, 1.0) * 2.15 - hand;
    let fwd = place(18.0, 2.05, 0.3) - place(-18.0, 2.2, 0.38);
    o.push(add(Cone(wr, hand, 0.66, 0.6), 0.2));
    o.extend(open_hand_ops(cfg, hand, fwd, palm, cfg.pick(1.5, 1.4), 0.75, 0.25));
}

/// Left arm, a little out for balance: the wooden grip of the cargo hook in the fist, its shank between the fingers.
fn hook_arm(cfg: &Cfg, o: &mut Vec<Op>) {
    let sh = b(3.45, 0.3, 14.15);
    let c = b(6.7, -1.9, 7.9);
    let axis = v(-0.25, -1.0, 0.2).unit();
    let out = v(0.75, 0.05, 0.65).perp(axis).unit();
    let (el, wr) = two_bone(sh, c + out * 0.75 + v(-0.1, 0.35, 0.75), 3.95, 3.8, v(0.7, 1.0, 0.0));
    arm(cfg, 1.0, sh, el, wr, o);
    o.push(add(Cone(wr, c + out * 0.8, 0.66, 0.6), 0.2));
    let g = cfg.pick(0.44, 0.52);
    o.extend(grip_ops(cfg, c, axis, out, g, 1.22));
    o.push(add(Cone(c - axis * 1.75, c + axis * 1.75, g, g), 0.03));
    for s in SIDES {
        o.push(add(Sphere(c + axis * s * 1.8, g + 0.16), 0.06));
    }
    // iron: a shank and a long curved point
    let down = v(0.05, 0.12, -1.0).perp(axis).unit();
    let p = |along: f64, d: f64| c + down * d + axis * along;
    let r = cfg.pick(0.36, 0.5);
    o.push(add(Tube::new(&[p(0.0, 0.0), p(0.0, 1.9)], &[r, r], false), 0.03));
    o.push(add(Ring(p(0.0, 1.55), down, 0.32, cfg.pick(0.3, 0.36)), 0.05));
    o.push(add(vine(&[p(0.0, 1.7), p(-0.05, 2.9), p(0.35, 4.0), p(1.4, 4.45), p(2.35, 3.8), p(2.6, 2.75)], &[r, r, r * 1.12, r * 1.12, r, cfg.pick(0.17, 0.42)]), 0.04));
}

/// Broad half-orc face, jaw set, looking up the plank past the cask; bandanna knotted behind the left ear.
fn head(cfg: &Cfg, o: &mut Vec<Op>) {
    let l = Local::new(b(1.35, -0.95, 17.95), rot(4.0, 11.0, 17.0), HS);
    o.push(add(Cone(b(0.45, 0.3, 15.0), l.p(0.0, 0.5, -1.2), 1.5, 1.35), 0.4));
    for s in SIDES {
        o.push(add(Cone(b(0.35 + s * 1.9, 0.6, 15.2), l.p(s * 0.7, 0.9, -1.2), 0.75, 0.6), 0.45)); // neck muscles
    }
    let (body, det) = head_ops(cfg, l.c, l.r, HS, 1.24);
    o.extend(body);
    o.extend(det);
    o.push(add(l.ell([0.0, -2.35, -0.76], [0.62, 0.42, 0.34]), 0.15)); // broad nose
    o.push(add(l.ell([0.0, -1.85, -1.95], [0.95, 0.55, 0.5]), 0.3)); // jutting jaw
    o.push(add(l.vine(&[[-0.75, -2.2, -1.6], [0.0, -2.44, -1.66], [0.75, -2.2, -1.52]], &[cfg.pick(0.24, 0.42)]), 0.08));
    for s in SIDES {
        // the left tusk is broken off
        let tall = if s > 0.0 { 0.35 } else { 1.0 };
        let r = cfg.pick(0.32, 0.46);
        o.push(add(l.vine(&[[s * 0.8, -2.0, -1.8], [s * 0.92, -2.28, -1.4], [s * 0.96, -2.28, -1.4 + 0.65 * tall]], &[r, r, if s > 0.0 { r * 0.9 } else { cfg.pick(0.17, 0.42) }]), 0.05));
        // brows drawn down over the nose
        let t = cfg.pick(0.26, 0.46);
        o.push(add(l.vine(&[[s * 0.25, -2.38, 0.36], [s * 0.8, -2.2, 0.62], [s * 1.35, -1.65, 0.56]], &[t, t, cfg.pick(0.18, 0.42)]), 0.08));
        // pointed ear with two rings on the left
        o.push(add(l.cone([s * 1.6, 0.3, -0.45], [s * 2.85, 1.15, 0.35], 0.66, cfg.r_feature(0.28)), 0.2));
        if !cfg.fdm {
            o.push(sub(l.cone([s * 1.9, -0.28, -0.38], [s * 2.5, 0.4, 0.05], 0.28, 0.12), 0.1));
        }
        o.push(add(Ring(l.p(s * 2.02, 0.12, -1.35), l.dir(0.35, 1.0, 0.0), 0.48 * l.s, cfg.pick(0.24, 0.38)), 0.05));
        // cropped hair at the temples
        for (y, z) in [(-0.95, 0.35), (-0.6, 0.15), (-0.75, -0.3)] {
            o.push(add(l.vine(&[[s * 1.55, y + 0.2, z + 0.4], [s * 1.78, y, z], [s * 1.62, y - 0.12, z - 0.55]], &[0.24, 0.24, cfg.pick(0.16, 0.38)]), 0.06));
        }
    }
    if !cfg.fdm {
        // scar through the right brow
        o.push(sub(l.vine(&[[-1.05, -2.3, 1.0], [-1.15, -2.15, 0.3], [-1.2, -1.95, -0.8]], &[0.07, 0.14, 0.06]), 0.04));
    }
    // hair at the nape
    for (i, x) in linspace(-1.35, 1.35, cfg.choose(6, 4)).enumerate() {
        let y = 2.35 - 0.35 * x * x;
        let e = -1.75 - 0.25 * (i as f64 * 2.3).sin();
        o.push(add(l.vine(&[[x, y - 0.4, 0.0], [x * 1.08, y + 0.02, -0.8], [x * 1.05, y - 0.05, e]], &[0.5, 0.42, cfg.pick(0.2, 0.42)]), 0.1));
    }
    // braid brought forward over the left collarbone
    let line = spline(&[l.p(1.5, 1.7, -0.9), b(2.6, 0.7, 15.9), b(2.35, -1.05, 15.4), b(1.75, -2.5, 14.0), b(1.6, -3.05, 12.7), b(1.6, -3.0, 11.6)], 9);
    let n = line.len();
    for k in 0..3 {
        let p: Vec<V3> = line.iter().enumerate().map(|(i, &q)| {
            let a = i as f64 / (n - 1) as f64 * 3.1 * TAU + k as f64 * TAU / 3.0;
            let m = basis(line[(i + 1).min(n - 1)] - line[i.saturating_sub(1)], v(0.2, -1.0, 0.35));
            q + m.0[0] * (0.46 * a.sin()) + m.0[1] * (0.24 * (2.0 * a).sin())
        }).collect();
        let r: Vec<f64> = linspace(0.5, cfg.pick(0.38, 0.46), n).collect();
        o.push(add(Tube::new(&p, &r, true), 0.03));
    }
    let tie = line[n - 1];
    o.push(add(Ring(tie, UP, 0.42, cfg.pick(0.28, 0.36)), 0.04));
    o.push(add(vine(&[tie, tie + v(0.05, -0.12, -0.6), tie + v(0.0, 0.1, -1.35)], &[0.4, 0.5, cfg.pick(0.2, 0.42)]), 0.05));
    // bandanna: cloth above a tilted hem, folds running to the knot
    let k = l;
    let knot = v(1.35, 2.15, -0.1);
    let cloth = move |p: V3| {
        let q = k.local(p);
        let e = v(q[0] / 2.08, (q[1] - 0.35) / 2.5, (q[2] - 0.22) / 2.4);
        let d = q - knot;
        let fold = 0.17 * (9.0 * d[0].atan2(d[2].hypot(0.4) - 0.6 * d[1])).sin() * step(5.2, 1.4, d.len());
        let hem = 0.74 - 0.42 * q[1];
        smax((e.len() - 1.0) * 2.1 - fold, (hem - q[2]) * 0.92, 0.12) * k.s * 0.88
    };
    let e = V3::splat(3.3);
    o.push(add(Func(cloth, l.c - e, l.c + e), 0.05));
    let hem: Vec<V3> = linspace(0.0, TAU, 49).map(|a| {
        // where the cloth meets its cutting plane
        let (mut w, mut y, mut z) = (1.0f64, 0.0, 0.0);
        for _ in 0..30 {
            y = 0.35 - 2.5 * w * a.cos();
            z = 0.78 - 0.42 * y;
            w = 0.5 * w + 0.5 * (1.0 - ((z - 0.22) / 2.4f64).powi(2)).max(0.05).sqrt();
        }
        l.p(2.08 * w * a.sin(), y, z)
    }).collect();
    o.push(add(Tube::new(&hem, &[cfg.pick(0.22, 0.34); 49], false), 0.1));
    o.push(add(l.ell([1.35, 2.3, -0.1], [0.62, 0.55, 0.52]), 0.1));
    for (d, len) in [([0.75, 0.6, -0.35], 2.1), ([0.2, 0.85, -0.75], 2.5)] {
        for w in [-0.27, 0.0, 0.27] {
            let q = |t: f64, lift: f64| [1.35 + d[0] * t * len, 2.3 + d[1] * t * len, -0.1 + d[2] * t * len + lift + w * (0.5 + 1.2 * t)];
            o.push(add(l.vine(&[q(0.0, 0.0), q(0.4, 0.3), q(0.75, 0.15), q(1.0, 0.3)], &[0.3, cfg.pick(0.32, 0.45), cfg.pick(0.26, 0.42)]), 0.1));
        }
    }
}
