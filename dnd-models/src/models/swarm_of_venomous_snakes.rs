//! Swarm of Venomous Snakes (#1095), Medium, 25 mm base: somebody has cracked the big offering jar in a snake temple, and
//! it was not full of oil. Eleven snakes boil out of its mouth and its broken belly.
use crate::bases::base_dims;
use crate::bases::{Style, textured_base};
use crate::figure;
use crate::geom::smoothstep;
use crate::geom::{M3, UP, V3, frame, interp, linspace, modulo, rot, v};
use crate::kits::limbs::limb;
use crate::kits::monster::vrock::scaled;
use crate::kits::snake;
use crate::kits::spine::{Place, Spine};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Sphere, add, sub};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::LazyLock;

const JAR: [[f64; 2]; 11] = [
    [2.7, 0.0],
    [2.5, 0.9],
    [3.3, 2.6],
    [4.6, 5.6],
    [5.2, 9.0],
    [4.9, 12.2],
    [3.7, 15.0],
    [2.75, 16.8],
    [2.6, 18.2],
    [3.3, 19.4],
    [3.35, 20.2],
];
static JAR_R: LazyLock<M3> = LazyLock::new(|| rot(4.0, 5.0, 0.0));
const JAR_C: [f64; 2] = [0.0, 1.4];
const WALL: f64 = 0.95;

/// Radius of the jar at height z.
fn jar_r(z: f64) -> f64 {
    static SHAPE: LazyLock<(Vec<f64>, Vec<f64>)> = LazyLock::new(|| {
        let line = spline(&JAR.map(|[r, h]| v(r, h, 0.0)), 8);
        line.iter().map(|p| (p[1], p[0])).unzip()
    });
    interp(z, &SHAPE.0, &SHAPE.1)
}

#[derive(Clone, Copy, PartialEq)]
enum Marks {
    Plain,
    Diamond,
    Band,
}
use Marks::{Band, Diamond, Plain};

/// How a snake lies: its points, where it looks, radius, how far its back turns away from the jar, pattern, size of the head,
/// gape and hood (width, length).
type Lie = (Vec<V3>, V3, f64, f64, Marks, f64, f64, Option<(f64, f64)>);

/// Center line with frames and radius. The dorsal side turns towards `out` (away from the jar), up, or away from where the
/// head looks when the neck rears.
struct Snake {
    line: Spine,
    r0: f64,
    neck: f64,
    fwd: V3,
    thin: f64,
}

impl Snake {
    fn new(cfg: &Cfg, pts: &[V3], fwd: V3, r0: f64, out: f64, neck: f64) -> Snake {
        let fwd = fwd.unit();
        let mut line = Spine::new(&pts.iter().map(|p| (*p, UP)).collect::<Vec<_>>(), 16, 0.1);
        let n = line.p.len();
        let ahead = v(fwd[0], fwd[1], 0.0) * 0.7;
        let mut up: Vec<V3> = (0..n)
            .map(|i| {
                let away = v(line.p[i][0] - JAR_C[0], line.p[i][1] - JAR_C[1], 0.0);
                let rear = smoothstep(line.len - 13.0, line.len - 7.0, 0.1 * i as f64);
                UP * (1.0 - 0.6 * out) + away / (away.len() + 1e-6) * out - ahead * rear
            })
            .collect();
        let square = |up: &[V3]| up.iter().zip(&line.t).map(|(u, t)| *u - *t * u.dot(*t)).collect::<Vec<V3>>();
        for _ in 0..2 {
            let u = square(&up);
            up = (0..n)
                .map(|i| (0..13).fold(V3::default(), |sum, k| sum + u[(i + k).saturating_sub(6).min(n - 1)]) / 13.0)
                .collect();
        }
        line.u = square(&up).into_iter().map(V3::unit).collect();
        line.s = line.t.iter().zip(&line.u).map(|(t, u)| t.cross(*u)).collect();
        Snake { line, r0, neck, fwd, thin: cfg.pick(0.36, 0.55) }
    }
    fn r(&self, s: f64) -> f64 {
        let (lo, l) = (self.thin / self.r0, self.line.len);
        self.r0 * (lo + (1.0 - lo) * smoothstep(-1.0, 11.0, s)) * (1.0 - (1.0 - self.neck) * smoothstep(l - 9.0, l - 2.0, s))
    }
}

/// Trunk and scales in one step: each voxel near the spine is measured in the spine's own frame.
fn body(cfg: &Cfg, f: &mut Field, sp: &Snake, pattern: Marks) {
    let (ps, na) = (cfg.pick(0.98, 1.3), cfg.pick(9.0, 7.0));
    let relief = |s: f64, phi: f64, r: f64| {
        let (u, w) = (s / ps, phi / (2.0 * PI) * na);
        let (mut best, mut second) = (9.0, 9.0);
        let (mut lip, mut cr, mut cc) = (0.0, 0.0, 0.0);
        for dr in [-1.0, 0.0, 1.0, 2.0] {
            let row = u.floor() + dr;
            let off = 0.5 * modulo(row, 2.0);
            let col = (w - off).round_ties_even();
            for dc in [-1.0, 0.0, 1.0] {
                let (du, dv) = (u - row - 0.5, w - (col + dc + off));
                let e = du.abs() * 0.96 + dv.abs();
                if e < best {
                    second = best;
                    (best, lip, cr, cc) = (e, -du, row, col + dc + off);
                } else {
                    second = f64::min(second, e);
                }
            }
        }
        let gap = ((second - best) / 0.45).clamp(0.0, 1.0);
        let amp = (r / 0.9).clamp(0.45, 1.0);
        let mut skin = amp * (0.13 * (0.5 - gap.powf(0.6)) - 0.07 * lip);
        let (sc, pc) = ((cr + 0.5) * ps, cc / na * 2.0 * PI); // the pattern follows whole scales
        let spot = (modulo(sc / (ps * 5.0), 1.0) - 0.5).abs() * 2.0 + (modulo(pc + PI, 2.0 * PI) - PI).abs() / 1.35;
        match pattern {
            Diamond if spot < 0.95 => skin -= 0.1 * amp * gap.sqrt(),
            Band if modulo(cr, 5.0) < 2.0 => skin -= 0.12 * amp * gap.sqrt(),
            _ => {}
        }
        let p2 = modulo(s / cfg.pick(0.8, 1.1), 1.0); // belly plates
        let scute = amp * (0.13 * (p2 - 0.5) + 0.03 + 0.13 * (0.14 - p2).clamp(0.0, 1.0) / 0.14);
        let wb = smoothstep(2.0, 2.25, phi.abs());
        let l = sp.line.len;
        (skin * (1.0 - wb) + scute * wb) * (1.0 - smoothstep(l - 1.2, l - 0.2, s))
    };
    sp.line.lay(f, 1.9 + 6.0 * f.h, |q: Place| {
        let r = sp.r(q.s);
        let d = q.side.hypot(q.up) - r;
        let d = if d.abs() < 0.5 { d + relief(q.s, q.side.atan2(q.up), r) } else { d };
        d.max(q.past) * 0.92
    });
}

fn head(cfg: &Cfg, f: &mut Field, sp: &Snake, g: f64, gape: f64) {
    let fwd = sp.fwd;
    let up = (UP - fwd * fwd[2]).unit();
    let side = up.cross(fwd);
    let last = sp.line.p.len() - 1;
    let end = sp.line.p[last];
    let c = end + fwd * 0.95 * g;
    let mut h = snake::head(cfg, V3::default(), fwd, up, side, gape);
    let mut ops = vec![add(Cone(end - sp.line.t[last] * 0.4, c - fwd * 0.2, sp.r(sp.line.len) * 1.02, 0.95 * g), 0.3)];
    // where the tongue comes out, and its direction
    let (root, dr) = match gape > 10.0 {
        true => (h.lower(0.0, 0.0, 1.5), h.rl.0[2]),
        false => (h.upper(0.0, -0.25, 2.4), (fwd - up * 0.12).unit()),
    };
    if gape < 10.0 {
        // closed: no fangs, the mouth is a line between the jaws
        h.detail.drain(..2 * h.fangs[0].len() + 2);
        h.body.push(add(Ellipsoid(fwd * 1.4 - up * 0.12, v(0.85, 0.42, 2.0), M3([side, up, fwd])), 0.1 / g));
    }
    ops.extend(scaled(h.body, c, g));
    ops.extend(scaled(h.detail, c, g));
    if !cfg.fdm {
        // at 1 mm a forked tongue is a knob
        let rt = 0.3;
        let a = c + root * g;
        let m = a + dr * (if gape > 10.0 { 2.4 } else { 2.1 }) * g + up * 0.1;
        ops.push(add(limb(&[a, (a + m) / 2.0 + up * 0.12, m], &[rt * 1.1, rt, rt], 5), 0.08));
        for sx in [-1.0, 1.0] {
            let fork = [m, m + dr * 0.5 + side * sx * 0.25 + up * 0.1, m + dr * 0.95 + side * sx * 0.55 + up * 0.35];
            ops.push(add(limb(&fork, &[rt, rt, rt * 0.9], 3), 0.05));
        }
    }
    let grow = cfg.pick(0.04, 0.14); // thin jaws, brows and forks up to the minimum feature
    for op in ops.iter_mut().filter(|op| !op.cut) {
        let thin = std::mem::replace(&mut op.prim, Box::new(Sphere(c, 0.0)));
        op.prim = Box::new(Displace(thin, move |_: V3| -grow, grow));
    }
    f.apply_ops(&ops);
}

/// Spread hood behind the head, cupped forwards, with ribs and an eye mark on its back.
fn hood(cfg: &Cfg, f: &mut Field, sp: &Snake, w: f64, ln: f64) {
    let i = (10.0 * (sp.line.len - 0.42 * ln - 0.6)).ceil() as usize;
    let (c, ax) = (sp.line.p[i], sp.line.t[i]);
    let fr = (-sp.line.u[i]).unit(); // the way the belly faces
    let sd = ax.cross(fr);
    let th = cfg.pick(0.55, 0.68);
    let pitch = cfg.pick(1.0, 1.4);
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = M3([sd, fr, ax]).inv(p - c);
        let t = z / (0.5 * ln);
        let bend: f64 = if t > 0.0 { t } else { t * 0.92 };
        let half = w * (1.0 - bend.powi(2)).clamp(0.0001, 1.0).sqrt() * (1.0 + 0.16 * t);
        let y = y - 0.16 * x * x / w + 0.12;
        let rib = 0.07 * (z * PI / pitch + 0.5 * x.abs()).sin().abs() * (x.abs() - 0.8).clamp(0.0, 1.0);
        let e = ((x.abs() - (half - th)).max(0.0).powi(2) + y * y).sqrt() - th;
        (e + rib).max(z.abs() - 0.5 * ln) * 0.75
    };
    let ex = sd.abs() * (w * 1.3) + fr.abs() * 1.8 + ax.abs() * 0.55 * ln;
    f.apply_ops(&[add(Func(fn_, c - ex, c + ex), 0.35)]);
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        // spectacle mark
        if let Some(q) = f.surface_point(c + sd * sx * w * 0.42 + fr * 0.1 + ax * 0.5, -fr, 2.5) {
            ops.push(add(Sphere(q, cfg.pick(0.42, 0.5)), 0.06));
            if !cfg.fdm {
                ops.push(sub(Sphere(q - fr * 0.38, 0.24), 0.04));
            }
        }
    }
    f.apply_ops(&ops);
}

/// The amphora: solid below, hollow behind the hole and in the neck, both open to the outside.
fn jar(cfg: &Cfg, f: &mut Field, hh: f64, seed: u64, hole: V3) -> impl Fn(f64, f64, f64) -> V3 + Copy {
    let o = v(JAR_C[0], JAR_C[1], hh - 0.25);
    let mut rng = Rng::new(seed);
    let hv = JAR_R.inv(hole - o); // the hole in jar coordinates
    let ha = hv[1].atan2(hv[0]);
    let jag = rng.uniforms(-1.0, 1.0, 11);
    // > 0 outside the hole: distance on the wall from its jagged outline, and the place there
    let edge = move |a: f64, z: f64| {
        let x = (modulo(a - ha + PI, 2.0 * PI) - PI) * 5.0;
        let y = z - hv[2];
        let t = modulo(y.atan2(x) / (2.0 * PI), 1.0) * 11.0;
        let i = t as usize % 11;
        let u = t - t.floor();
        v(x.hypot(y * 1.05) - (3.15 + 0.62 * (jag[i] * (1.0 - u) + jag[(i + 1) % 11] * u)), x, y)
    };
    let (n, line, wall) = (cfg.pick(16.0, 11.0), cfg.pick(0.2, 0.3), WALL * cfg.pick(1.0, 1.25));
    let fn_ = move |at: V3| {
        let V3([x, y, z]) = JAR_R.inv(at - o);
        let (r, a) = (x.hypot(y), y.atan2(x));
        let rr = jar_r(z);
        let mut d = r - rr;
        for z0 in [3.6, 11.4, 14.0, 16.9] {
            // raised bands
            d -= 0.2 * (1.6 - f64::abs(z - z0) / 0.24).clamp(0.0, 1.0);
        }
        // zigzag frieze between two bands
        let zig = (modulo(a * n / (2.0 * PI), 1.0) - 0.5).abs() * 2.0 * 1.3 + 12.05;
        d = d + (if (z - 12.7).abs() < 1.0 { 0.2 * (1.5 - (z - zig).abs() / line).clamp(0.0, 1.0) } else { 0.0 });
        let V3([e, hx, hy]) = edge(a, z);
        for (ang, ln, sd) in [(62.0_f64, 5.5_f64, 1.0_f64), (140.0, 4.6, 2.0), (205.0, 4.8, 3.0), (330.0, 4.5, 4.0)] {
            // cracks from the hole
            let t = ang.to_radians();
            let (p, q) = (hx * t.cos() + hy * t.sin(), -hx * t.sin() + hy * t.cos());
            let q = q + 0.35 * (2.1 * p + sd).sin() + 0.16 * (5.3 * p + 2.0 * sd).sin();
            d = d + (if p > 2.0 && p < 2.6 + ln { 0.3 * (1.5 - q.abs() / 0.16).clamp(0.0, 1.0) } else { 0.0 });
        }
        let body = d.max((-z - 0.4).max(z - 20.2)) * 0.9;
        let inner = r - (rr - wall);
        let pit = inner.max(3.8 - z).max(z - 13.2); // hollow belly
        let cut = e.max(1.5 - r) * 0.8;
        let depth = pit.max(-(x * ha.cos() + y * ha.sin()) - 0.5);
        let front = x * ha.cos() + y * ha.sin() > 0.0;
        let cut = if front { cut } else { 9.0 };
        let neck = inner.max(16.0 - z);
        body.max(-depth.min(cut).min(neck))
    };
    f.apply_ops(&[add(Func(fn_, v(o[0] - 7.6, o[1] - 7.6, hh - 0.6), v(o[0] + 7.6, o[1] + 7.6, hh + 21.5)), 0.0)]);
    let jt = move |a: f64, z: f64, k: f64| {
        o + *JAR_R * v((jar_r(z) + k) * a.to_radians().cos(), (jar_r(z) + k) * a.to_radians().sin(), z)
    };
    let mut ops = Vec::new();
    let rh = cfg.pick(0.62, 0.72);
    ops.push(add(
        limb(
            &[jt(8.0, 17.6, -0.3), jt(8.0, 18.0, 1.5), jt(8.0, 16.6, 2.6), jt(8.0, 14.2, 1.9), jt(8.0, 12.6, -0.2)],
            &[rh * 1.2, rh, rh, rh, rh * 1.3],
            5,
        ),
        0.3,
    ));
    // stump of the broken handle
    ops.push(add(limb(&[jt(176.0, 13.0, -0.3), jt(176.0, 13.8, 1.1)], &[rh * 1.35, rh * 1.05], 5), 0.3));
    ops.push(sub(Cuboid(jt(176.0, 14.4, 1.9), v(0.9, 0.9, 0.75), 0.0, rot(20.0, 35.0, 10.0)), 0.0));
    f.apply_ops(&ops);
    jt
}

fn rattle(f: &mut Field, sp: &Spine, g: f64) {
    let ax = (-sp.t[0] + UP * 0.35).unit();
    let (u, vv, w) = frame(ax, UP);
    let rr = M3([u, vv, w]);
    let (mut p, mut ops) = (sp.p[0] - ax * 0.1, Vec::new());
    for i in 0..5 {
        let k = g * (1.0 - 0.08 * i as f64);
        ops.push(add(Ellipsoid(p + ax * 0.3, v(0.78 * k, 0.6 * k, 0.4), rr), 0.12));
        p = p + ax * 0.62;
    }
    f.apply_ops(&ops);
}

/// Curved, broken piece of the jar wall.
fn shard(cfg: &Cfg, ops: &mut Vec<Op>, c: V3, yaw: f64, tilt: f64, w: f64, h: f64, rad: f64) {
    let mm = rot(tilt, 0.0, 0.0);
    let mm = rot(0.0, 0.0, yaw) * mm;
    let th = cfg.pick(0.42, 0.72);
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = mm.inv(p - c);
        let shell = (x.hypot(z + rad) - rad).abs() - th;
        let sides = [x - w + 0.35 * y, -x - w * 0.8 - 0.5 * y, y - h + 0.3 * x, -y - h * 0.8 + 0.45 * x];
        let cut = sides.into_iter().fold(f64::NEG_INFINITY, f64::max);
        shell.max(cut) * 0.8
    };
    let e = w.max(h) * 1.7;
    ops.push(add(Func(fn_, c - V3::splat(e), c + V3::splat(e)), 0.05));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1095;
    let diam = 25.0;
    let (rr, hh, r_top) = base_dims(25.0);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let ww = rr + 0.2;
    let mut f = Field::new(v(-ww, -ww, hh - 0.7), v(ww, ww, hh + 34.0), cfg.vox(0.139));
    let hole = vv(1.0, -3.6, 8.0);
    let jt = jar(cfg, &mut f, hh, seed, hole);
    let aa = |qq: V3| v(JAR_C[0], JAR_C[1], hh - 0.25) + *JAR_R * qq;
    let q = linspace(0.0, 1.0, 13).collect::<Vec<_>>();
    let gc = [5.3_f64, -6.0]; // the rattlesnake's coils
    let coil = [
        vec![vv(9.6, -4.4, 3.4), vv(9.2, -5.0, 1.9)],
        q.iter()
            .copied()
            .map(|t| {
                vv(
                    gc[0] + (2.75 - 1.1 * t) * (5.9 + 10.4 * t).cos(),
                    gc[1] + (2.75 - 1.1 * t) * (5.9 + 10.4 * t).sin(),
                    0.95 + 2.0 * smoothstep(0.45, 0.8, t),
                )
            })
            .collect::<Vec<_>>(),
    ]
    .concat();
    // points, look, radius, outward, pattern, head size, gape, hood
    let snakes: Vec<Lie> = vec![
        (
            vec![
                aa(v(0.4, 0.6, 14.8)),
                aa(v(0.6, 0.9, 18.0)),
                aa(v(0.2, 1.7, 21.0)),
                aa(v(-0.3, 1.5, 23.6)),
                aa(v(-0.4, 0.2, 26.0)),
                aa(v(-0.4, -1.1, 27.6)),
            ],
            v(-0.05, -1.0, -0.12),
            1.12,
            0.0,
            Plain,
            0.86,
            0.0,
            Some((2.75, 6.6)),
        ),
        (
            vec![
                aa(v(0.9, -0.6, 14.8)),
                aa(v(1.3, -0.8, 19.0)),
                aa(v(2.6, -1.4, 21.7)),
                aa(v(4.4, -1.7, 21.8)),
                aa(v(5.4, -3.1, 20.5)),
                aa(v(5.4, -4.6, 20.4)),
            ],
            v(0.12, -1.0, 0.0),
            0.98,
            0.0,
            Diamond,
            0.86,
            62.0,
            None,
        ),
        (
            vec![
                aa(v(-1.0, 0.2, 14.8)),
                aa(v(-1.3, 0.1, 19.0)),
                aa(v(-2.7, 0.2, 21.4)),
                aa(v(-4.5, -0.1, 20.2)),
                jt(188.0, 16.6, 1.0),
                jt(202.0, 13.6, 0.8),
                jt(216.0, 11.4, 0.85),
                jt(229.0, 9.8, 1.6),
                jt(236.0, 10.0, 3.0),
            ],
            v(-0.45, -0.88, 0.05),
            0.95,
            0.5,
            Band,
            0.8,
            0.0,
            None,
        ),
        (
            vec![
                vv(0.6, 3.0, 5.6),
                vv(1.0, 0.2, 7.0),
                vv(1.4, -2.4, 7.9),
                vv(2.6, -5.1, 8.0),
                vv(3.6, -6.3, 9.8),
                vv(2.4, -5.9, 11.9),
                vv(1.0, -6.9, 13.0),
            ],
            v(-0.12, -1.0, -0.05),
            0.98,
            0.0,
            Band,
            0.86,
            66.0,
            None,
        ),
        (
            vec![
                vv(-1.6, 3.0, 4.6),
                vv(-1.0, 0.2, 5.8),
                vv(-0.4, -2.6, 6.3),
                vv(-1.0, -5.1, 5.4),
                vv(-2.3, -6.3, 2.6),
                vv(-4.2, -6.9, 0.95),
                vv(-6.9, -6.2, 0.9),
                vv(-8.7, -3.7, 0.9),
                vv(-9.1, -1.0, 1.3),
                vv(-8.4, 0.7, 2.9),
            ],
            v(-0.22, 0.96, 0.12),
            0.95,
            0.0,
            Diamond,
            0.8,
            0.0,
            None,
        ),
        (
            vec![
                vv(8.4, -2.4, 0.8),
                vv(9.7, -0.4, 0.85),
                vv(8.3, 1.4, 1.0),
                jt(8.0, 3.0, 1.0),
                jt(32.0, 4.6, 0.85),
                jt(62.0, 6.6, 0.8),
                jt(94.0, 8.8, 0.8),
                jt(124.0, 11.2, 0.85),
                jt(142.0, 13.6, 1.4),
                jt(130.0, 15.6, 2.9),
            ],
            v(-0.35, 0.93, 0.0),
            0.95,
            1.0,
            Diamond,
            0.82,
            55.0,
            None,
        ),
        (
            [coil, vec![vv(5.6, -4.8, 4.3), vv(5.0, -5.2, 5.6)]].concat(),
            v(0.15, -1.0, 0.08),
            0.98,
            0.0,
            Diamond,
            0.84,
            55.0,
            None,
        ),
        (
            vec![
                vv(-0.4, 10.2, 0.8),
                vv(2.6, 9.9, 0.9),
                vv(5.4, 8.4, 0.9),
                vv(7.0, 6.1, 1.2),
                vv(6.7, 5.0, 3.6),
                vv(6.2, 4.8, 6.2),
                vv(6.6, 5.1, 8.4),
            ],
            v(-0.05, 1.0, -0.05),
            1.0,
            0.0,
            Band,
            0.78,
            0.0,
            Some((2.3, 5.2)),
        ),
        (
            vec![
                vv(2.0, 7.1, 0.8),
                vv(-0.7, 7.8, 0.9),
                vv(-3.0, 9.6, 0.9),
                vv(-5.6, 8.6, 0.95),
                vv(-6.2, 6.3, 1.6),
                vv(-5.7, 6.0, 3.6),
            ],
            v(0.45, 0.88, 0.05),
            0.95,
            0.0,
            Plain,
            0.78,
            0.0,
            None,
        ),
        (
            vec![vv(-8.6, -6.2, 0.7), vv(-6.5, -8.9, 0.8), vv(-3.6, -9.3, 0.9), vv(-1.0, -8.3, 1.0), vv(0.0, -6.5, 2.4)],
            v(-0.12, -1.0, 0.05),
            0.92,
            0.0,
            Band,
            0.78,
            0.0,
            None,
        ),
        (
            vec![
                aa(v(1.4, 0.9, 14.8)),
                aa(v(1.5, 1.4, 19.0)),
                aa(v(2.2, 3.0, 21.3)),
                aa(v(2.3, 4.3, 19.8)),
                jt(58.0, 16.4, 1.0),
                jt(66.0, 14.4, 0.9),
                jt(80.0, 13.0, 1.1),
                jt(90.0, 12.9, 2.3),
            ],
            v(0.12, 1.0, -0.05),
            0.92,
            0.5,
            Band,
            0.78,
            0.0,
            None,
        ),
    ];
    let mut sps = Vec::new();
    for (pts, fwd, r, out, pat, _, _, wide) in &snakes {
        let sp = Snake::new(cfg, pts, *fwd, *r, *out, if wide.is_some() { 0.82 } else { 0.76 });
        body(cfg, &mut f, &sp, *pat);
        let (end, tip) = (sp.line.p[0], sp.r(0.0)); // a pointed tail in place of a flat cut
        f.apply_ops(&[add(Cone(end, end - sp.line.t[0] * 1.5, tip * 1.02, cfg.pick(0.3, 0.5)), 0.05)]);
        sps.push(sp);
    }
    for (sp, (_, _, _, _, _, g, gape, wide)) in sps.iter().zip(&snakes) {
        if let Some((w, ln)) = wide {
            hood(cfg, &mut f, sp, *w, *ln);
        }
        head(cfg, &mut f, sp, *g, *gape);
    }
    rattle(&mut f, &sps[6].line, 1.0);
    // shards and coins
    let mut ops = Vec::new();
    for (x, y, z, yaw, tilt, w, h) in [
        (-1.9, -10.0 + 5.0, 0.7, 20.0, 14.0, 1.5, 1.3_f64),
        (9.6, 3.6, 0.75, 70.0, -14.0, 1.2, 1.5),
        (-9.0, 4.9, 0.75, 130.0, 12.0, 1.4, 1.2),
        (1.6, -10.4, 0.7, -25.0, -12.0, 1.3, 0.9),
        (-6.0, 2.6, 0.9, 60.0, 24.0, 1.5, 1.4),
    ] {
        shard(cfg, &mut ops, vv(x, y, z), yaw, tilt, w, h, 4.5);
    }
    for (x, y, z, t) in [
        (-3.6, -4.6, 0.5, 8.0),
        (-5.0, -3.9, 0.55, -10.0),
        (-4.3, -3.4, 0.85, 16.0),
        (-6.3, -2.6, 0.5, 6.0),
        (3.4, -10.6, 0.55, 10.0),
        (8.9, 6.0, 0.5, -8.0),
    ] {
        let mm = rot(t, t * 0.6, 0.0);
        let c = vv(x, y, z);
        let ax = mm.0[2];
        let half = cfg.pick(0.36, 0.56);
        let coin = move |p: V3| {
            let h = ax.dot(p - c);
            let r = ((p - c).dot(p - c) - h * h).max(0.0).sqrt();
            (r - 0.95).max(h.abs() - half - (if r > 0.62 || r < 0.25 { 0.1 } else { 0.0 }))
        };
        ops.push(add(Func(coin, c - V3::splat(1.2), c + V3::splat(1.2)), 0.0));
    }
    f.apply_ops(&ops);
    f.floor(hh - 0.6);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.2) - 0.9 * ((p[2] - hh - 1.0) / 3.0).clamp(0.0, 1.0)));
    f.map(|_, d| if d == 0.0 { 1e-4 } else { d });
    f.fill_voids();
    let top = f.d.iter().enumerate().filter(|(_, d)| **d < 0.0).map(|(i, _)| i % f.n[2]).max().ok_or("no snakes")?;
    let fig_top = f.lo[2] + f.h * top as f64 - hh;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(largest(base.union(&f.to_solid()?)), &[("fig_top", fig_top)])
}
