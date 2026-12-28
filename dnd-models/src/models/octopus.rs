//! Octopus (#1093), Small, 25 mm base: an octopus that has moved into a sunken strongbox and will not share it.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, UP, V3, frame, interp, linspace, modulo, rot, v};
use crate::kits::common::arclen;
use crate::kits::human;
use crate::kits::place::Union;
use crate::kits::sculpt;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, Tube, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

/// Top of the 25 mm base.
const H: f64 = 3.2;
const SAND: f64 = 0.4;
static CH: LazyLock<Local> = LazyLock::new(|| Local { c: on(0.2, 2.5, SAND - 0.5), r: rot(0.0, 0.0, -5.0), s: 1.0 });
const CX: f64 = 6.0;
const CY: f64 = 4.0;
const CZ: f64 = 6.0;
static LID: LazyLock<Local> =
    LazyLock::new(|| Local { c: CH.p(v(0.0, CY - 0.2, CZ + 0.1)), r: CH.r * rot(-104.0, 0.0, 0.0), s: 1.0 });
const DAG: V3 = on(-7.0, -3.6, 15.2);
static DAG_A: LazyLock<V3> = LazyLock::new(|| v(-0.16, -0.2, 1.0).unit());
const GOB: V3 = on(7.1, -3.3, 13.4);
static GOB_A: LazyLock<V3> = LazyLock::new(|| v(0.22, -0.1, 1.0).unit());
static CRAB: LazyLock<Local> = LazyLock::new(|| Local { c: on(-5.7, -5.6, SAND + 0.95), r: rot(0.0, 0.0, 14.0), s: 1.0 });
const MC: V3 = on(-0.2, 2.5, 13.2);
static MR: LazyLock<M3> = LazyLock::new(|| rot(-16.0, -7.0, 0.0));
/// A point given above the base top.
const fn on(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Groove depth between boards of width w along coordinate u.
fn planks(cfg: &Cfg, u: f64, n: f64, w: f64) -> f64 {
    let e = (modulo(u / w + n, 1.0) - 0.5).abs() * w;
    cfg.pick(0.15, 0.0) * (1.0 - (w / 2.0 - e) / 0.16).clamp(0.0, 1.0)
}

fn box_d(cfg: &Cfg, p: V3) -> f64 {
    let V3([x, y, z]) = CH.r.inv(p - CH.c);
    let grain = cfg.pick(1.0, 0.0) * (0.05 * (9.0 * z + 1.3 * (0.9 * x).sin() + 1.1 * (1.1 * y).sin()).sin());
    let o = (x.abs() - CX).max(y.abs() - CY) + planks(cfg, z, 0.5, CZ / 3.0) + grain;
    let out = smax(o, (z - CZ).max(-z), 0.2);
    let t = cfg.pick(0.9, 1.2);
    let inn = (x.abs() - CX + t).max(y.abs() - CY + t).max(4.9 - z); // hoard level
    smax(out, -inn, 0.12)
}

/// Barrel lid: half an elliptic cylinder, open below. Local -y runs from the hinge to the lock, z is the outside.
fn lid_d(cfg: &Cfg, p: V3) -> f64 {
    let V3([x, y, z]) = LID.r.inv(p - LID.c);
    let vv = y + CY;
    let ang = z.atan2(vv * 0.75);
    let r = ((vv / CY).powi(2) + (z.max(0.0) / 2.7).powi(2)).sqrt();
    let out = smax((r - 1.0) * 2.8 + planks(cfg, ang, 0.5, PI / 7.0), (x.abs() - CX).max(-z), 0.2);
    let t = cfg.pick(1.45, 1.4);
    let r2 = ((vv / (CY - t)).powi(2) + (z.max(0.0) / (2.7 - t)).powi(2)).sqrt();
    let inn = ((r2 - 1.0) * 1.8).max(x.abs() - CX + t).max(-z - 1.0);
    smax(out, -inn, 0.12)
}

fn plate(c: V3, n: V3, r: f64, t: f64) -> impl Prim {
    let n = n.unit();
    sculpt::disc(c - n * t, c + n * t, r, r, 0.1)
}

fn coin(cfg: &Cfg, f: &mut Field, c: V3, n: V3, r: Option<f64>, rim: bool) {
    let r = r.unwrap_or(cfg.pick(0.85, 1.0));
    let t = cfg.pick(0.38, 0.6);
    f.add(plate(c, n, r, t), 0.1);
    if rim && !cfg.fdm {
        f.sub(Ring(c + n.unit() * t, n.unit(), r * 0.6, 0.1), 0.05);
    }
}

fn chest(cfg: &Cfg, f: &mut Field) {
    let c = CH.p(v(0.0, 0.0, CZ / 2.0));
    let cfg_ = *cfg;
    f.add(Func(move |p| box_d(&cfg_, p), c - V3::splat(8.5), c + V3::splat(8.5)), 0.0);
    let c = LID.p(v(0.0, -CY, 1.0));
    f.add(Func(move |p| lid_d(&cfg_, p), c - V3::splat(8.5), c + V3::splat(8.5)), 0.05);
    let (b, t) = (0.6, cfg.pick(0.3, 0.45));
    for x in [-3.7, 3.7] {
        // iron bands with rivets
        for y0 in [-1.0, 1.0] {
            f.add(CH.cuboid(v(x, y0 * CY, CZ / 2.0), v(b, t, CZ / 2.0), 0.12, M3::ID), 0.04);
            for z in [1.0, 3.0, 5.0] {
                f.add(CH.sphere(v(x, y0 * (CY + t), z), cfg.pick(0.27, 0.4)), 0.04);
            }
        }
        let aa = linspace(0.0, PI, 13).collect::<Vec<_>>();
        let pp = aa.iter().copied().map(|a| LID.p(v(x, -CY + (CY - 0.05) * a.cos(), 2.65 * a.sin()))).collect::<Vec<_>>();
        for dx in [-0.35, 0.0, 0.35] {
            f.add(
                Tube::new(&pp.iter().copied().map(|p| p + CH.r.0[0] * dx).collect::<Vec<_>>(), &vec![t + 0.12; 13], false),
                0.05,
            );
        }
        for i in [3, 6, 9] {
            let n = LID.r * v(0.0, aa[i].cos() * 2.7, aa[i].sin() * CY).unit();
            f.add(Sphere(pp[i] + n * (t + 0.12), cfg.pick(0.27, 0.4)), 0.04);
        }
    }
    for sx in [-1.0, 1.0] {
        // corner straps and side handles
        for sy in [-1.0, 1.0] {
            f.add(CH.cuboid(v(sx * (CX - 0.1), sy * (CY - 0.1), CZ / 2.0), v(0.42, 0.42, CZ / 2.0), 0.15, M3::ID), 0.04);
        }
        if sx > 0.0 {
            // an arm hides the other handle
            continue;
        }
        let aa = linspace(0.0, PI, 11).collect::<Vec<_>>();
        f.add(
            Tube::new(
                &aa.iter()
                    .copied()
                    .map(|a| CH.p(v(sx * (CX + 0.35 + 0.35 * a.sin()), 1.3 * a.cos(), 3.9 - 1.2 * a.sin())))
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.4, 0.56); 11],
                false,
            ),
            0.08,
        );
    }
    // lock plate; the padlock was picked and hangs open
    f.add(CH.cuboid(v(0.0, -CY, 4.4), v(1.15, t + 0.05, 1.25), 0.2, M3::ID), 0.04);
    if !cfg.fdm {
        for x in [-0.8, 0.8] {
            for z in [3.5, 5.3] {
                f.add(CH.sphere(v(x, -CY - t, z), 0.2), 0.03);
            }
        }
    }
    let aa = linspace(-0.3, PI, 10).collect::<Vec<_>>();
    f.add(
        Tube::new(
            &aa.iter().copied().map(|a| CH.p(v(0.75 * a.cos() * 0.9, -CY - 0.55, 3.55 + 0.95 * a.sin()))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.32, 0.5); 10],
            false,
        ),
        0.04,
    );
    f.add(CH.cuboid(v(0.0, -CY - 0.55, 2.75), v(0.98, 0.6, 0.85), 0.25, M3::ID), 0.05);
    f.sub(CH.sphere(v(0.0, -CY - 1.2, 2.9), 0.27), 0.03);
    if !cfg.fdm {
        f.sub(CH.cone(v(0.0, -CY - 1.2, 2.9), v(0.0, -CY - 1.2, 2.45), 0.14, 0.14), 0.03);
    }
    // hoard
    f.add(Ellipsoid(CH.p(v(0.0, 0.0, 4.7)), v(5.0, 3.0, 1.15), CH.r), 0.3);
    let mut rng = Rng::new(12);
    for _ in 0..cfg.choose(34, 20) {
        let (x, y) = (rng.uniform(-4.8, 4.8), rng.uniform(-2.8, 2.6));
        let z = 4.8 + 0.9 * (-(x / 3.5).powi(2)).exp() + rng.uniform(-0.25, 0.1);
        coin(
            cfg,
            f,
            CH.p(v(x, y, z)),
            v(rng.normal(0.0, 1.0) * 0.12, rng.normal(0.0, 1.0) * 0.12, 1.0),
            Some(rng.uniform(0.9, 1.15)),
            false,
        );
    }
}

struct Arm {
    p: Vec<V3>,
    /// The way the suckers face at each point.
    n: Vec<V3>,
    r0: f64,
    r1: f64,
}

impl Arm {
    fn new(p: &[V3], n: &[V3], r0: f64) -> Arm {
        Arm { p: p.to_vec(), n: n.to_vec(), r0, r1: 0.42 }
    }
    /// Spiral tip turning toward n, the sucker side inside.
    fn curl(mut self, n: V3, r: f64, turns: f64) -> Arm {
        let end = self.p[self.p.len() - 1];
        let d = (end - self.p[self.p.len() - 2]).unit();
        let n = (n - d * n.dot(d)).unit();
        let c = end + n * r;
        for t in linspace(0.0, 1.0, (8.0 * turns) as usize + 1).skip(1) {
            let (a, q) = (2.0 * PI * turns * t, r * (1.0 - 0.7 * t));
            let u = d * a.sin() - n * a.cos();
            self.p.push(c + u * q);
            self.n.push(-u);
        }
        self
    }
    /// Turns round a handle whose axis passes through c, starting beside direction start.
    fn coil(mut self, c: V3, axis: V3, r: f64, turns: f64, pitch: f64, start: V3) -> Arm {
        let (u, y, w) = frame(axis, start);
        for t in linspace(0.0, 1.0, (8.0 * turns.abs()) as usize + 1) {
            let a = 2.0 * PI * turns * t;
            let e = y * a.cos() + u * a.sin();
            self.p.push(c + e * r + w * pitch * turns.abs() * t);
            self.n.push(-e);
        }
        self
    }
    fn carve(&self, cfg: &Cfg, f: &mut Field) {
        let (q, n) = (spline(&self.p, 6), spline(&self.n, 6));
        let s = arclen(&q);
        let end = s[s.len() - 1];
        let r1 = cfg.pick(self.r1, self.r1.max(0.58));
        let rr: Vec<f64> = s.iter().map(|s| r1 + (self.r0 - r1) * (1.0 - s / end).powf(0.85)).collect();
        for i in (0..q.len() - 1).step_by(18) {
            let j = (i + 19).min(q.len());
            f.add(Tube::new(&q[i..j], &rr[i..j], false), 0.12);
        }
        let at = |x: f64, p: &[V3]| V3(std::array::from_fn(|k| interp(x, &s, &p.iter().map(|p| p[k]).collect::<Vec<_>>())));
        let (mut x, mut side) = (1.6, 1.0);
        while x < end - 1.2 {
            let (c, r) = (at(x, &q), interp(x, &s, &rr));
            let i = s.partition_point(|s| *s < x).clamp(1, q.len() - 2);
            let d = (q[i + 1] - q[i - 1]).unit();
            let o = at(x, &n);
            let o = (o - d * o.dot(d)).unit();
            let m = (o + d.cross(o) * 0.62 * side).unit();
            let b = cfg.pick((0.42 * r).max(0.27), (0.5 * r).max(0.5));
            let c = c + m * (r + 0.02);
            let (e, g, h) = frame(m, UP);
            f.add(Ellipsoid(c, v(b, b, b * 0.72), M3([e, g, h])), 0.05);
            f.sub(Sphere(c + m * b * 0.85, b * cfg.pick(0.62, 0.5)), 0.04);
            x += b * cfg.pick(1.25, 1.5);
            side = -side;
        }
    }
}

fn arm_list() -> Vec<Arm> {
    let fl = SAND;
    let pin = CRAB.p(v(-1.9, -2.0, 0.55));
    let mut aa = Vec::new();
    // 1, 2: hanging over the front of the chest
    aa.push(
        Arm::new(
            &[
                on(1.6, -0.6, 7.6),
                on(3.0, -2.3, 7.5),
                on(3.4, -3.2, 5.6),
                on(3.8, -3.4, 3.1),
                on(4.6, -4.6, fl + 1.0),
                on(5.7, -6.4, fl + 0.65),
            ],
            &[v(0.0, 0.0, -1.0), v(0.0, 0.5, -1.0), v(0.0, 1.0, 0.0), v(0.0, 1.0, -0.2), v(0.0, 0.3, -1.0), v(0.0, 0.0, 1.0)],
            1.3,
        )
        .curl(v(-0.8, -0.2, 0.9), 1.45, 1.3),
    );
    aa.push(
        Arm::new(
            &[
                on(-1.5, -0.7, 7.6),
                on(-2.4, -2.5, 7.4),
                on(-2.4, -3.3, 5.4),
                on(-2.1, -3.7, 3.0),
                on(-1.6, -5.2, fl + 0.95),
                on(0.0, -7.0, fl + 0.7),
                on(1.6, -8.2, fl + 0.6),
            ],
            &[
                v(0.0, 0.0, -1.0),
                v(0.0, 0.5, -1.0),
                v(0.0, 1.0, 0.0),
                v(0.0, 1.0, -0.2),
                v(0.0, 0.3, -1.0),
                v(0.0, 0.3, 0.6),
                v(0.0, 0.0, 1.0),
            ],
            1.3,
        )
        .curl(v(0.0, 0.5, 1.0), 1.25, 1.35),
    );
    // 3: dagger
    aa.push(
        Arm::new(
            &[on(-1.9, -0.2, 8.1), on(-4.2, -1.5, 8.5), on(-6.6, -2.8, 9.2), on(-8.2, -3.5, 11.0), on(-8.3, -3.6, 13.0)],
            &[v(0.0, -0.5, -1.0), v(0.0, -1.0, -0.6), v(0.4, -1.0, 0.3), v(1.0, -0.6, 0.2), v(1.0, 0.0, 0.0)],
            1.25,
        )
        .coil(DAG - *DAG_A * 0.9, *DAG_A, 1.0, 1.7, 1.15, v(-1.0, 0.0, 0.0)),
    );
    // 4: goblet
    aa.push(
        Arm::new(
            &[on(1.9, -0.2, 8.1), on(4.3, -1.6, 8.0), on(6.6, -2.6, 8.4), on(8.1, -3.2, 10.0), on(8.1, -3.3, 11.9)],
            &[v(0.0, -0.5, -1.0), v(0.0, -1.0, -0.6), v(-0.4, -1.0, 0.3), v(-1.0, -0.6, 0.2), v(-1.0, 0.0, 0.0)],
            1.25,
        )
        .coil(GOB - *GOB_A * 1.0, *GOB_A, 0.98, -1.6, 1.1, v(1.0, 0.0, 0.0)),
    );
    // 5: round the left side of the chest, along the sand to the back
    aa.push(
        Arm::new(
            &[
                on(2.0, 0.8, 7.7),
                on(4.7, 1.0, 7.6),
                on(6.9, 1.4, 6.6),
                on(7.7, 1.9, 4.0),
                on(8.6, 3.2, fl + 1.0),
                on(8.7, 5.6, fl + 0.65),
            ],
            &[v(0.0, 0.0, -1.0), v(0.0, 0.0, -1.0), v(-1.0, 0.0, -0.3), v(-1.0, 0.0, 0.0), v(-0.3, 0.0, -1.0), v(0.0, 0.0, 1.0)],
            1.25,
        )
        .curl(v(-0.5, 0.2, 1.0), 1.3, 1.3),
    );
    // 6: over the right side, down to the crab
    aa.push(Arm {
        r1: 0.46,
        ..Arm::new(
            &[
                on(-2.0, 0.6, 7.7),
                on(-4.7, 0.2, 7.5),
                on(-6.9, -0.4, 6.4),
                on(-7.8, -1.6, 4.2),
                on(-8.7, -3.8, 2.5),
                pin + v(-0.7, 1.1, 1.0),
                pin + v(0.2, -0.2, 0.95),
                pin + v(1.0, -1.0, 0.2),
            ],
            &[
                v(0.0, 0.0, -1.0),
                v(0.0, 0.0, -1.0),
                v(1.0, 0.0, -0.3),
                v(1.0, 0.0, -0.4),
                v(0.6, 0.0, -1.0),
                v(0.3, 0.0, -1.0),
                v(0.0, 0.0, -1.0),
                v(-1.0, 0.0, -0.5),
            ],
            1.2,
        )
    });
    // 7: hooked over the edge of the lid
    let e = LID.p(v(3.4, -2.0 * CY, 0.2));
    aa.push(
        Arm::new(
            &[
                on(2.2, 2.6, 8.6),
                on(4.3, 3.6, 10.0),
                e + v(0.9, -1.7, -2.6),
                e + v(0.5, -1.0, -0.2),
                e + v(-0.1, 0.1, 0.9),
                e + v(-0.5, 1.4, 0.1),
                e + v(-0.6, 1.9, -1.8),
            ],
            &[
                v(0.0, 0.0, -1.0),
                v(0.0, 1.0, 0.0),
                v(0.0, 1.0, 0.0),
                v(0.0, 1.0, -0.3),
                v(0.0, 0.0, -1.0),
                v(0.0, -1.0, -0.4),
                v(0.0, -1.0, 0.0),
            ],
            1.15,
        )
        .curl(v(-0.9, 0.0, 0.1), 0.95, 1.1),
    );
    aa
}

fn body(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(
        Union(
            vec![
                Box::new(Ellipsoid(on(0.0, 0.4, 8.2), v(3.3, 2.5, 2.0), M3::ID)),
                Box::new(Ellipsoid(on(0.0, 0.4, 10.2), v(2.6, 2.3, 2.2), M3::ID)),
                Box::new(Ellipsoid(MC, v(3.45, 3.3, 4.4), *MR)),
            ],
            1.6,
        ),
        0.25,
    );
    // web between the arm roots
    f.add(Ellipsoid(on(0.0, -0.4, 7.4), v(4.0, 2.5, 1.1), M3::ID), 0.8);
    // fold where the mantle meets the head, and the siphon
    let mut pp = Vec::new();
    for a in linspace(95.0_f64.to_radians(), 265.0_f64.to_radians(), 19) {
        let q = f
            .surface_point(on(0.0, 0.8, 10.6 - 0.5 * a.cos()), v(a.sin(), -a.cos(), 0.0), 6.0)
            .ok_or("no neck where the fold belongs")?;
        pp.push(q);
    }
    f.sub(Tube::new(&pp, &vec![0.35; pp.len()], false), 0.35);
    f.add(
        Tube::new(
            &spline(&[on(2.3, 0.4, 9.9), on(3.4, -0.4, 10.2), on(4.1, -1.2, 10.7)], 5),
            &linspace(1.05, 0.88, 11).collect::<Vec<_>>(),
            false,
        ),
        0.3,
    );
    f.sub(Sphere(on(4.5, -1.75, 11.05), 0.5), 0.12);
    // eyes on turrets
    for sx in [-1.0, 1.0] {
        let n = v(sx * 0.62, -1.0, 0.16).unit();
        let c = on(sx * 2.0, -1.35, 10.95);
        f.add(
            Ellipsoid(c - n * 0.3, v(1.5, 1.5, 1.35), {
                let (a, b, c) = frame(n, UP);
                M3([a, b, c])
            }),
            0.55,
        );
        f.add(Sphere(c + n * 0.45, 1.02), 0.05);
        let (u, vv, _) = frame(n, UP);
        for (s, r, dz) in [(1.0, 0.36, 0.62), (-1.0, 0.32, 0.68)] {
            // lids: the upper one low, a scowl
            let tilt = 0.32 * sx;
            let ll = linspace(-1.45, 1.45, 11)
                .map(|a| {
                    c + n * (0.62 + 0.45 * a.cos())
                        + u * 1.05 * a.sin()
                        + vv * s * (dz * a.cos() + 0.12)
                        + vv * (if s > 0.0 { tilt * a.sin() } else { 0.0 })
                })
                .collect::<Vec<_>>();
            f.add(Tube::new(&ll, &vec![cfg.pick(r, r + 0.12); 11], false), 0.1);
        }
        let q = c + n * 1.5;
        // slit pupil
        f.sub(Tube::new(&[q - u * 0.5 - vv * 0.05, q, q + u * 0.5 - vv * 0.05], &vec![cfg.pick(0.2, 0.24); 3], false), 0.04);
        for (d, ln) in [(0.0, 1.15), (0.6, 0.7), (-0.6, 0.6)] {
            // horn papillae over the eye
            let a = c - n * 0.2 + UP * 1.35 + u * d;
            f.add(Cone(a, a + UP * ln - n * 0.25 * ln + u * d * 0.4, cfg.pick(0.42, 0.62), cfg.pick(0.2, 0.5)), 0.18);
        }
    }
    // wrinkles between the eyes
    for (z, r) in [(11.7, 0.16_f64), (12.3, 0.15), (11.1, 0.15)] {
        let ll = linspace(-0.8, 0.8, 7)
            .filter_map(|x| f.surface_point(on(x, 1.0, z - 0.35 * x.abs()), v(0.0, -1.0, 0.0), 6.0))
            .collect::<Vec<_>>();
        f.sub(Tube::new(&ll.iter().map(|&q| q + v(0.0, -0.02, 0.0)).collect::<Vec<_>>(), &vec![r; ll.len()], false), 0.12);
    }
    // warts and papillae, thick on the crown and back
    let mut rng = Rng::new(93);
    for i in 0..cfg.choose(110, 34) {
        let z = rng.uniform(-0.55, 0.9);
        let a = 2.39996 * i as f64;
        let d = *MR * v((1.0 - z * z).sqrt() * a.cos(), (1.0 - z * z).sqrt() * a.sin(), z);
        let Some(q) = f.surface_point(MC, d, 5.2) else { continue };
        if q[1] < -0.2 && q[2] < H + 12.4 {
            continue;
        }
        let n = human::grad(f, q);
        let r = rng.uniform(0.22, 0.45) + cfg.pick(0.0, 0.2);
        if i % 4 == 0 {
            f.add(Cone(q - n * 0.2, q + n * r * 1.5, r * 1.1, cfg.pick(0.2, 0.5)), 0.15);
        } else {
            f.add(
                Ellipsoid(q, v(r * 1.2, r * 1.2, r * 0.75), {
                    let (a, b, c) = frame(n, UP);
                    M3([a, b, c])
                }),
                0.12,
            );
        }
    }
    Ok(())
}

/// Returns its height above the base top.
fn crown(cfg: &Cfg, f: &mut Field) -> f64 {
    let ax = (*MR * v(0.1, -0.24, 1.0)).unit();
    let c = MC + ax * 3.75;
    let kk = Local {
        c: c,
        r: {
            let (a, b, c) = frame(ax, v(0.0, 1.0, 0.0));
            M3([a, b, c])
        },
        s: 1.0,
    };
    let (rr, t) = (2.1, cfg.pick(0.5, 0.62));
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = kk.r.inv(p - kk.c);
        let (a, r) = (y.atan2(x), x.hypot(y));
        let s = (modulo(a * 5.0 / (2.0 * PI), 1.0) - 0.5).abs() * 2.0;
        let top = 0.65 + 1.25 * s.powf(1.3);
        smax((r - rr - 0.14 * z).abs() - t, ((z - top) * 0.72).max(-0.75 - z), 0.12)
    };
    f.add(Func(fn_, c - V3::splat(3.6), c + V3::splat(3.6)), 0.03);
    f.add(Ring(c - ax * 0.55, ax.unit(), rr + 0.12, t + 0.08), 0.04);
    let mut top: f64 = 0.0;
    for i in 0..5 {
        let a = 2.0 * PI * i as f64 / 5.0;
        let p = kk.p(v((rr + 0.28) * a.cos(), (rr + 0.28) * a.sin(), 2.0));
        f.add(Sphere(p, cfg.pick(0.42, 0.58)), 0.06);
        top = top.max(p[2] + 0.42);
        let b = a + PI / 5.0;
        if !cfg.fdm {
            f.add(kk.sphere(v((rr + 0.45) * b.cos(), (rr + 0.45) * b.sin(), 0.1), 0.34), 0.03); // stones
        }
    }
    top - H
}

fn dagger(cfg: &Cfg, f: &mut Field) {
    let (u, vv, w) = frame(*DAG_A, v(0.3, -1.0, 0.0));
    f.add(Cone(DAG - w * 1.4, DAG + w * 1.6, cfg.pick(0.45, 0.58), cfg.pick(0.45, 0.58)), 0.03);
    f.add(Sphere(DAG - w * 1.7, 0.72), 0.05);
    let g = DAG + w * 1.75;
    f.add(
        Tube::new(
            &[g - u * 1.55 + w * 0.25, g - u * 0.7, g + u * 0.7, g + u * 1.55 + w * 0.25],
            &vec![cfg.pick(0.42, 0.56); 4],
            false,
        ),
        0.05,
    );
    let mm = Local { c: g, r: M3([u, vv, w]), s: 1.0 };
    let (ln, hw, t) = (5.6, cfg.pick(0.85, 1.0), cfg.pick(0.46, 0.66));
    let blade = move |p: V3| {
        let V3([x, y, z]) = mm.r.inv(p - mm.c);
        let half = hw * ((ln - z) / 2.2).clamp(0.0, 1.0).powf(0.6);
        let th = t * (1.0 - 0.45 * x.abs() / hw);
        smax((x.abs() - half).max(y.abs() - th), (-z).max((z - ln) * 0.8), 0.18)
    };
    f.add(Func(blade, g - V3::splat(6.2), g + V3::splat(6.2)), 0.05);
}

fn goblet(cfg: &Cfg, f: &mut Field) {
    let gg = Local {
        c: GOB,
        r: {
            let (a, b, c) = frame(*GOB_A, UP);
            M3([a, b, c])
        },
        s: 1.0,
    };
    f.add(gg.cone(v(0.0, 0.0, -1.5), v(0.0, 0.0, 1.5), cfg.pick(0.42, 0.56), cfg.pick(0.42, 0.56)), 0.03);
    f.add(gg.sphere(v(0.0, 0.0, -1.7), 0.75), 0.2); // what shows of the foot between the coils
    let c = gg.p(v(0.0, 0.0, 3.1));
    let cup = move |p: V3| {
        let V3([x, y, z]) = gg.r.inv(p - gg.c);
        let (r, q) = (x.hypot(y), z - 3.0);
        let prof = 1.72 - 1.2 * (-q / 1.6).clamp(0.0, 1.0).powf(2.2);
        let o = smax((r - prof) * 0.85, (q - 1.5).max(-1.65 - q), 0.15);
        let i = (r - (prof - cfg.pick(0.62, 0.85))).max(0.1 - q);
        smax(o, -i, 0.1)
    };
    f.add(Func(cup, c - V3::splat(2.8), c + V3::splat(2.8)), 0.05);
    f.add(Ring(gg.p(v(0.0, 0.0, 4.35)), GOB_A.unit(), 1.6, cfg.pick(0.3, 0.42)), 0.04);
    if !cfg.fdm {
        for i in 0..7 {
            let a = 2.0 * PI * i as f64 / 7.0;
            f.add(gg.sphere(v(1.68 * a.cos(), 1.68 * a.sin(), 3.2), 0.27), 0.05);
        }
    }
}

fn crab(cfg: &Cfg, f: &mut Field) {
    let ll = *CRAB;
    f.add(ll.ell(v(0.0, 0.0, 0.0), v(1.9, 1.35, 0.85), M3::ID), 0.05);
    f.add(ll.ell(v(0.0, 0.15, 0.3), v(1.6, 1.1, 0.8), M3::ID), 0.2);
    f.add(ll.ell(v(0.0, -0.2, -0.6), v(1.3, 1.1, 0.7), M3::ID), 0.2);
    if !cfg.fdm {
        for (x, y) in [(-0.7_f64, 0.2_f64), (0.7, 0.2), (0.0, 0.55), (0.0, -0.25)] {
            f.add(ll.sphere(v(x, y, 0.95), 0.27), 0.1);
        }
    }
    let r = cfg.pick(0.36, 0.52);
    for sx in [-1.0, 1.0] {
        // eye stalks
        f.add(
            Tube::new(
                &[ll.p(v(sx * 0.5, -1.0, 0.4)), ll.p(v(sx * 0.6, -1.35, 1.15))],
                &[cfg.pick(0.3, 0.5), cfg.pick(0.36, 0.52)],
                false,
            ),
            0.05,
        );
        for i in 0..cfg.choose(4, 3) {
            let y = -0.6 + i as f64 * cfg.pick(0.6, 0.9);
            f.add(
                Tube::new(
                    &[ll.p(v(sx * 1.4, y * 0.7, 0.0)), ll.p(v(sx * 2.3, y * 1.35, 0.55)), ll.p(v(sx * 2.75, y * 1.8, -0.7))],
                    &[r, r, r * 0.95],
                    false,
                ),
                0.08,
            );
        }
        let z = if sx < 0.0 { 0.1 } else { 1.5 }; // the free claw is up, the other one is held down
        let (a, b) = (ll.p(v(sx * 1.4, -0.8, 0.0)), ll.p(v(sx * 2.2, -1.4, z * 0.6)));
        let c = ll.p(v(sx * 1.9, -2.1, z));
        f.add(Union(vec![Box::new(Cone(a, b, 0.42, 0.42)), Box::new(Cone(b, c, 0.45, 0.6))], 0.1), 0.08);
        f.add(ll.ell(v(sx * 1.85, -2.35, z + 0.1), v(0.68, 0.85, 0.6), M3::ID), 0.1);
        if sx > 0.0 {
            for e in [-1.0_f64, 1.0] {
                f.add(
                    Tube::new(
                        &[
                            ll.p(v(sx * 1.85, -2.7, z + 0.2)),
                            ll.p(v(sx * 1.85 + e * 0.55, -3.2, z + 0.65)),
                            ll.p(v(sx * 1.85 + e * 0.2, -3.6, z + 1.05)),
                        ],
                        &[0.42, cfg.pick(0.36, 0.5), cfg.pick(0.3, 0.5)],
                        false,
                    ),
                    0.06,
                );
            }
        }
    }
}

fn floor(cfg: &Cfg, f: &mut Field, r_top: f64) {
    let (n1, n2) = (Noise2::new(3.2, 4), Noise2::new(1.1, 9));
    let fn_ = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        let w = 0.5 + 0.5 * (3.3 * (y * 0.85 + x * 0.35) + 1.7 * n1.at(x, y)).sin();
        let top = SAND + 0.2 * w.powf(1.5) + 0.12 * n1.at(x, y) + 0.03 * n2.at(x, y);
        let (a, b) = ((x - 0.2).abs() - CX, (y - 2.5).abs() - CY); // sand banked up against the chest
        let e = a.max(0.0).hypot(b.max(0.0));
        let top = top + 0.7 * (-(e / 0.9).powi(2)).exp();
        let top = top - 0.55 * ((r - r_top + 1.0) / 0.9).clamp(0.0, 1.0).powi(2);
        (0.7 * (p[2] - H - top)).max(r - r_top - 1.0)
    };
    f.add(Func(fn_, on(-r_top - 1.0, -r_top - 1.0, -0.7), on(r_top + 1.0, r_top + 1.0, 1.8)), 0.0);
    let mut rng = Rng::new(31);
    for [x, y] in
        [[2.6, -5.6], [3.4, -9.6], [8.6, -5.4], [-1.8, -9.4], [-3.6, -5.8], [7.6, -8.0], [-9.4, 1.6], [9.9, -1.6], [-8.4, 7.0]]
            [..cfg.choose(9, 5)]
            .iter()
            .copied()
    {
        coin(cfg, f, on(x, y, SAND + 0.32), v(rng.normal(0.0, 1.0) * 0.18, rng.normal(0.0, 1.0) * 0.18, 1.0), None, true);
    }
    // starfish
    let c = on(-8.3, 3.7, SAND + 0.35);
    for i in 0..5 {
        let a = 2.0 * PI * i as f64 / 5.0 + 0.3;
        let d = v(a.cos(), a.sin(), 0.0);
        f.add(Tube::new(&[c, c + d * 0.9 + UP * 0.05, c + d * 1.9 - UP * 0.1], &[0.62, 0.55, cfg.pick(0.35, 0.52)], false), 0.15);
        if !cfg.fdm {
            for t in [0.5, 1.0, 1.45] {
                f.add(Sphere(c + d * t + UP * 0.5, 0.16), 0.06);
            }
        }
    }
    // kelp growing up beside and behind the lid
    let r = cfg.pick(0.5, 0.66);
    for (x, y, h, ph) in [(-5.2, 9.2, 13.5, 0.3), (-3.2, 9.9, 9.6, 1.7), (-7.0, 8.3, 7.4, 2.9)] {
        let pp = linspace(0.1, h, 14)
            .map(|z| on(x + 0.55 * (0.62 * z + ph).sin() * (z / 3.0).min(1.0), y - 0.07 * z + 0.25 * (0.5 * z + ph).cos(), z))
            .collect::<Vec<_>>();
        f.add(
            Tube::new(
                &spline(&pp, 3),
                &linspace(0.0, 1.0, 40).map(|t| interp(t, &[0.0, 0.7, 1.0], &[r * 1.15, r, r * 0.95])).collect::<Vec<_>>(),
                false,
            ),
            0.1,
        );
        for j in (1..12).step_by(cfg.choose(1, 2)) {
            let s = if j % 2 == 1 { 1.0 } else { -1.0 };
            let d = v(s, 0.12, 0.85).unit();
            let q = pp[j];
            f.add(
                Ellipsoid(q + d * 0.95, v(0.5, cfg.pick(0.42, 0.6), 1.35), {
                    let (a, b, c) = frame(d, v(0.0, 1.0, 0.0));
                    M3([a, b, c])
                }),
                0.12,
            );
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let _seed = 1093;
    let (rr, _, r_top) = base_dims(25.0);
    let mut f = Field::new(on(-rr, -rr, -0.7), on(rr, rr, 25.5), cfg.vox(0.12));
    floor(cfg, &mut f, r_top);
    chest(cfg, &mut f);
    body(cfg, &mut f)?;
    for a in arm_list() {
        a.carve(cfg, &mut f);
    }
    let crown = crown(cfg, &mut f);
    dagger(cfg, &mut f);
    goblet(cfg, &mut f);
    crab(cfg, &mut f);
    f.map(|p, d| d.max(H - 0.6 - p[2]).max(p[0].hypot(p[1]) - (if p[2] < H + 1.0 { r_top - 0.1 } else { rr - 0.1 })));
    f.fill_voids();
    figure(largest(bevel_base(25.0, cfg).union(&f.to_solid()?)), &[("crown", crown)])
}
