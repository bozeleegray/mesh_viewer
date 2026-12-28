//! Black Shuck, Large, 50 mm base: the great black dog of East Anglian folklore, on the day it is best remembered for. On 4 August
//! 1577 it broke into Holy Trinity, Blythburgh, in a thunderstorm, killed two of the congregation, brought the steeple
//! down through the roof, and left its claw marks burnt into the church door. Here it stalks out over that door, head
//! low and jaws open.
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::geom::{M3, Pair, V3, interp, linspace, modulo, rot, smoothstep, v};
use crate::kits::common::arange;
use crate::kits::loft::Loft;
use crate::kits::loft::Station;
use crate::kits::{loft, monster};
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::bounds;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Sphere, smax};
use crate::{Built, Cfg, Result, figure};
use manifold_csg::Manifold;
use std::f64::consts::PI;
use std::sync::Arc;

const DOOR: V3 = v(-0.4, -9.6, 9.0);
const DOOR_TOP: f64 = 1.95;

/// Pointed church door lying on the grass, apex to the front, its near end splintered off. (u, v) is its own frame: v
/// along the planks, toward the apex.
struct Door {
    hh: f64,
    rakes: Vec<Vec<[f64; 3]>>,
}

impl Door {
    fn turn() -> (f64, f64) {
        let (s, c) = DOOR[2].to_radians().sin_cos();
        (c, s)
    }
    fn uv(x: f64, y: f64) -> (f64, f64) {
        let ((c, s), dx, dy) = (Door::turn(), x - DOOR[0], y - DOOR[1]);
        (dx * c + dy * s, dx * s - dy * c)
    }
    /// Signed distance (roughly) to the outline.
    fn edge(u: f64, v: f64) -> f64 {
        let arc = (u.abs() + 5.4).hypot((v - 0.6).max(0.0)) - (8.6 + 5.4); // two-centered arch
        let jag = -9.0 + 1.7 * (2.3 * ((u + 8.6) / 2.15).floor() + 0.6).sin() + 0.5 * (modulo(u * 1.3, 1.0) - 0.5).abs();
        arc.max(jag - v)
    }
    fn leaf(&self, cfg: &Cfg, seed: u64) -> impl Prim + 'static {
        let (g, n, rakes, hh) = (cfg.pick(0.17, 0.24), Noise2::new(0.5, seed), self.rakes.clone(), self.hh);
        let shape = move |p: V3| {
            let (u, v) = Door::uv(p[0], p[1]);
            let mut top = DOOR_TOP + 0.045 * n.at(u * 2.2, v * 0.28); // grain
            let pl = (modulo(u + 8.6 + 1.075, 2.15) - 1.075).abs();
            top -= 0.26 * (-(pl / g).powi(2)).exp();
            for pts in &rakes {
                // scorched claw marks: a deep groove with a blistered lip
                let d = pts.iter().map(|&[a, b, w]| (u - a).hypot(v - b) / w).fold(f64::INFINITY, f64::min);
                top += 0.14 * (-((d - 1.0) / 0.3).powi(2)).exp() - 0.75 * (-(d / 0.42).powi(2)).exp();
            }
            smax(Door::edge(u, v), p[2] - hh - top, 0.15) * 0.8
        };
        Func(shape, v(-13.5, -23.6, hh + 0.2), v(13.5, 3.5, hh + DOOR_TOP + 0.6))
    }
    fn rake(&mut self, cfg: &Cfg, u: f64, v: f64, len: f64, lean: f64) {
        for i in 0..4 {
            let k = i as f64 - 1.5;
            let n = len * (1.0 - 0.1 * k.abs() - 0.05 * i as f64);
            let at = |t: f64| {
                let w = cfg.pick(0.95, 1.05) * (0.35 + 0.65 * (PI * (0.12 + 0.85 * t).min(1.0)).sin());
                [u + k * 1.6 + lean * t * n + 0.25 * (2.2 * t).sin(), v + n * t - 0.3 * k.abs(), w]
            };
            self.rakes.push(linspace(0.0, 1.0, 26).map(at).collect());
        }
    }
    /// Strap hinges with split curling ends, and studs.
    fn iron(&self, f: &mut Field) {
        let (c, s) = Door::turn();
        let at = |u: f64, w: f64, dz: f64| v(DOOR[0] + u * c + w * s, DOOR[1] + u * s - w * c, self.hh + DOOR_TOP + 0.05 + dz);
        for w in [-4.6, 4.4] {
            let strap = [(-8.0, 0.75), (-4.0, 0.66), (1.0, 0.58), (4.4, 0.5)].map(|(u, r)| (at(u, w, 0.0), 0.3, r, r));
            f.add(Loft::new(&strap, v(s, -c, 0.0), 24).blade(0.0), 0.08);
            for sg in [-1.0, 1.0] {
                let curl = [(4.0, 0.0), (5.2, 0.6), (6.1, 1.4), (5.8, 2.1), (5.1, 1.8)].map(|(u, d)| at(u, w + sg * d, 0.0));
                f.add(loft::cord(&curl, &[0.4, 0.4, 0.38, 0.38, 0.42]), 0.08);
            }
            for u in [-7.2, -4.6, -2.0, 0.6, 3.2] {
                f.add(Sphere(at(u, w, 0.28), 0.42), 0.06);
            }
        }
        for w in [-1.8, 1.4, 7.4] {
            for u in (0..8).map(|i| -7.52 + 2.15 * i as f64) {
                if Door::edge(u, w) < -0.8 && self.rakes.iter().flatten().all(|[a, b, _]| (a - u).hypot(b - w) > 1.1) {
                    f.add(Sphere(at(u, w, 0.02), 0.42), 0.06);
                }
            }
        }
    }
}

/// Churchyard turf as a height field above the base top, level under the paws.
struct Land {
    r: f64,
    level: [[f64; 3]; 2],
    n: [Noise2; 3],
}

impl Land {
    fn new(r_top: f64, seed: u64, level: [[f64; 3]; 2]) -> Land {
        Land { r: r_top - 0.25, level, n: [Noise2::new(4.6, seed), Noise2::new(1.4, seed + 1), Noise2::new(0.55, seed + 2)] }
    }
    fn top(&self, x: f64, y: f64) -> f64 {
        let mut h = 0.95 + 0.3 * self.n[0].at(x, y) + 0.2 * self.n[1].at(x, y) + 0.09 * self.n[2].at(x, y);
        h += (-((x - 14.0).powi(2) + (y - 11.5).powi(2)) / 26.0).exp(); // grave mound
        for [px, py, pr] in self.level {
            let w = smoothstep(pr + 1.0, pr, (x - px).hypot(y - py));
            h = h * (1.0 - w) + 0.9 * w;
        }
        let w = smoothstep(self.r + 0.1, self.r - 1.6, x.hypot(y)).powf(0.6);
        h * w - 0.15 * (1.0 - w)
    }
}

/// A big splayed paw: c is the middle of the sole. `s` scales it.
fn paw(cfg: &Cfg, f: &mut Field, wr: V3, c: V3, yaw: f64, s: f64) {
    let a = yaw.to_radians();
    let (ff, ss) = (v(a.sin(), -a.cos(), 0.0), v(a.cos(), a.sin(), 0.0));
    let up = v(0.0, 0.0, 1.0);
    f.add(Cone(wr, c + up * 1.15 * s - ff * 0.4, 1.2 * s, 1.35 * s), 0.5);
    f.add(Ellipsoid(c + up * 0.85 * s, v(1.75 * s, 1.75 * s, 0.95 * s), rot(0.0, 0.0, yaw)), 0.5);
    for (k, spread, ll) in [(-1.5, -0.3, 1.35), (-0.5, -0.09, 1.85), (0.5, 0.09, 1.85), (1.5, 0.3, 1.35)] {
        let d = (ff + ss * spread).unit();
        let r = c + ss * k * 0.98 * s + ff * 0.3 * s;
        let kn = r + d * ll * 0.45 * s + up * 1.35 * s;
        let tip = r + d * ll * s + up * 0.62 * s;
        f.add(Cone(r + up * 1.0 * s, kn, 0.84 * s, 0.9 * s), 0.22);
        f.add(Cone(kn, tip, 0.88 * s, 0.78 * s), 0.12);
        let cl = tip + d * 0.35 * s + up * 0.18 * s;
        let rt = cfg.pick(0.2, 0.42);
        f.add(
            loft::cord(&[cl, cl + d * 0.75 * s + up * 0.08, cl + d * 1.3 * s - up * 0.65 * s], &[0.46, rt.max(0.38), rt]),
            0.08,
        );
    }
}

/// Head in the frame L (x its left, -y toward the nose).
fn head(cfg: &Cfg, f: &mut Field, ll: &Local) {
    let up = ll.r.0[2];
    let row = |y: f64, z: f64, w: f64, a: f64, b: f64| (ll.p(v(0.0, y, z)), w * ll.s, a * ll.s, b * ll.s);
    f.add(
        Loft::new(
            &[
                row(2.2, 0.0, 2.0, 1.6, 2.0),
                row(0.0, 0.25, 2.6, 1.9, 2.3),
                row(-2.0, 0.25, 2.3, 1.6, 2.0),
                row(-3.5, -0.1, 1.85, 1.5, 1.45),
                row(-5.4, -0.3, 1.62, 1.35, 1.25),
                row(-7.1, -0.35, 1.6, 1.3, 1.25),
                row(-8.1, -0.45, 1.2, 1.05, 0.95),
            ],
            up,
            18,
        ),
        0.7,
    );
    // lower jaw, swung open about the corner of the mouth
    let jt = Local { c: ll.p(v(0.0, -0.6, -1.5)), r: ll.r * rot(33.0, 0.0, 0.0), s: ll.s };
    let jp = |y: f64, z: f64, w: f64, a: f64, b: f64| (jt.p(v(0.0, y, z)), w * ll.s, a * ll.s, b * ll.s);
    f.add(
        Loft::new(
            &[
                jp(0.8, 0.0, 2.1, 0.9, 1.3),
                jp(-1.6, -0.3, 1.85, 0.6, 1.35),
                jp(-4.0, -0.4, 1.5, 0.55, 1.1),
                jp(-5.9, -0.4, 1.38, 0.55, 1.0),
                jp(-7.0, -0.3, 1.0, 0.5, 0.8),
            ],
            up,
            16,
        ),
        0.5,
    );
    f.sub(jt.ell(v(0.0, -4.0, 0.42), v(0.92, 3.0, 0.5), M3::ID), 0.15); // floor of the mouth
    f.sub(ll.ell(v(0.0, -4.6, -1.75), v(0.95, 2.9, 0.42), M3::ID), 0.15); // palate
    f.sub(ll.cone(v(0.0, -1.6, -1.7), v(0.0, -4.0, -2.3), 0.85, 0.9), 0.3); // throat
    let tr = cfg.pick(0.17, 0.36);
    for sx in [-1.0, 1.0] {
        f.add(ll.ell(v(sx * 1.75, -0.9, -0.95), v(0.85, 1.75, 1.35), M3::ID), 0.5); // jaw muscle
        f.add(ll.cone(v(sx * 2.25, -0.8, -0.1), v(sx * 1.6, -3.4, -0.25), 0.55, 0.4), 0.35); // cheekbone
        // flews: the upper lip, folded back off the teeth and joined to the lower one behind them
        f.add(
            loft::cord(
                &[
                    v(sx * 1.62, -2.2, -2.3),
                    v(sx * 1.78, -3.4, -1.7),
                    v(sx * 1.68, -5.0, -1.4),
                    v(sx * 1.58, -6.9, -1.45),
                    v(sx * 0.95, -8.15, -1.2),
                ]
                .into_iter()
                .map(|q| ll.p(q))
                .collect::<Vec<_>>(),
                &[0.42, 0.45, 0.45, 0.5, 0.4],
            ),
            0.22,
        );
        f.add(
            loft::cord(
                &[
                    vec![ll.p(v(sx * 1.62, -2.2, -2.3))],
                    [v(sx * 1.62, -3.0, 0.1), v(sx * 1.42, -4.8, 0.08), v(sx * 1.2, -6.2, 0.08)]
                        .into_iter()
                        .map(|q| jt.p(q))
                        .collect::<Vec<_>>(),
                ]
                .concat(),
                &[0.42, 0.36, 0.33, 0.3],
            ),
            0.2,
        );
        // wrinkles up the side of the muzzle
        for j in 0..4 {
            let y = -4.1 - 0.85 * j as f64;
            f.sub(
                loft::cord(
                    &[v(0.25, 0.25, 1.15 - 0.05 * j as f64), v(1.0, 0.0, 0.8), v(1.6, 0.15, 0.1), v(1.7, 0.5, -0.6)]
                        .into_iter()
                        .map(|V3([x, dy, z])| ll.p(v(sx * x, y + dy, z)))
                        .collect::<Vec<_>>(),
                    &[0.12, 0.22, 0.22, 0.1],
                ),
                0.18,
            );
        }
        // teeth
        for (y, l, r) in [(-7.4, 1.95, 0.5), (-6.3, 0.75, 0.36), (-5.4, 0.9, 0.4), (-4.45, 1.0, 0.43), (-3.5, 0.8, 0.4)] {
            let x = if y > -7.0 { 1.22 } else { 1.08 };
            f.add(ll.cone(v(sx * x, y, -1.35), v(sx * (x + 0.05), y + 0.12 * l, -1.55 - l), r, tr), 0.05);
        }
        for (y, l, r) in [(-6.35, 1.75, 0.46), (-5.3, 0.75, 0.36), (-4.4, 0.85, 0.38), (-3.5, 0.75, 0.36)] {
            let x = if y > -6.0 { 1.14 } else { 0.92 };
            f.add(jt.cone(v(sx * x, y, 0.0), v(sx * (x + 0.05), y + 0.1, 0.2 + l), r, tr), 0.05);
        }
        for x in [0.22, 0.62] {
            f.add(ll.cone(v(sx * x, -8.0 + 0.4 * x, -1.2), v(sx * x, -8.05 + 0.4 * x, -1.95), 0.27, tr.max(0.2)), 0.04);
            f.add(
                jt.cone(v(sx * x * 0.85, -7.05 + 0.4 * x, 0.0), v(sx * x * 0.85, -7.05 + 0.4 * x, 0.6), 0.26, tr.max(0.2)),
                0.04,
            );
        }
        // saucer eye: socket, great domed ball, lids, burning ring and pupil
        let e = v(sx * 1.42, -2.75, 0.78);
        let a = v(sx * 0.62, -1.0, 0.18).unit();
        f.sub(ll.ell(e + a * 0.5, v(1.15, 1.0, 1.05), M3::ID), 0.3);
        f.add(ll.sphere(e, 1.02), 0.0);
        let vv = (v(0.0, 0.0, 1.0) - a * a[2]).unit();
        let w = a.cross(vv);
        let circ = |r: f64, d: f64, n: usize| {
            linspace(0.0, 2.0 * PI, n).map(|q| ll.p(e + a * d + (w * q.cos() + vv * q.sin()) * r)).collect::<Vec<_>>()
        };
        f.add(loft::cord(&circ(0.98, 0.32, 17), &vec![0.25; 17]), 0.14);
        f.sub(loft::cord(&circ(0.5, 0.9, 17), &vec![0.13; 17]), 0.05);
        // brow: heavy, drawn down to the nose
        f.add(ll.cone(v(sx * 1.55, -1.2, 1.25), v(sx * 0.55, -3.6, 1.35), 0.5, 0.42), 0.6);
        // nostril
        f.add(ll.ell(v(sx * 0.5, -8.25, 0.3), v(0.62, 0.65, 0.58), M3::ID), 0.2);
        f.sub(ll.ell(v(sx * 0.62, -8.85, 0.27), v(0.27, 0.36, 0.23), rot(0.0, sx * 25.0, 0.0)), 0.06);
        // ears laid back, the left one torn
        let (b, tip) = (v(sx * 1.75, 0.6, 1.5), v(sx * 3.5, 4.0, 3.3));
        let (ax, op) = ((tip - b).unit(), v(sx * 0.75, -0.9, 0.6).unit());
        let op = (op - ax * op.dot(ax)).unit();
        let (wd, ln) = (ax.cross(op), (tip - b).len());
        let th = cfg.pick(0.42, 0.58);
        let q = |t: f64, dz: f64| b + ax * ln * t + op * (dz - 0.3 * (PI * t).sin());
        f.add(
            Loft::new(
                &linspace(0.0, 1.0, 5)
                    .zip([1.15, 1.3, 1.1, 0.8, cfg.pick(0.35, 0.58)].into_iter())
                    .map(|(t, k)| (ll.p(q(t, 0.0)), th, k, k))
                    .collect::<Vec<_>>(),
                ll.r * wd,
                16,
            )
            .blade(0.0),
            0.25,
        );
        f.sub(
            Loft::new(
                &linspace(0.08, 0.8, 4)
                    .zip([0.75, 0.85, 0.65, 0.4].into_iter())
                    .map(|(t, k)| (ll.p(q(t, th + 0.2)), 0.36, k, k))
                    .collect::<Vec<_>>(),
                ll.r * wd,
                12,
            )
            .blade(0.0),
            0.15,
        );
        if sx > 0.0 {
            f.sub(ll.cone(q(0.62, 0.0) + wd * 1.5, q(0.55, 0.0) + wd * 0.35, 0.62, 0.2), 0.05);
        }
    }
    f.sub(ll.cone(v(0.0, -8.95, 0.1), v(0.0, -8.45, -1.2), 0.14, 0.14), 0.08); // philtrum
    f.sub(ll.cone(v(0.0, -0.6, 2.3), v(0.0, -3.6, 1.35), 0.2, 0.25), 0.4); // furrow between the brows
    // tongue: up out of the floor, over the teeth on its left and hanging
    f.add(
        Loft::new(
            &[
                (v(0.0, -1.6, 0.2), 0.45, 0.7),
                (v(0.05, -3.6, 0.5), 0.36, 0.9),
                (v(0.25, -5.7, 0.95), 0.32, 0.95),
                (v(0.5, -7.5, 0.7), 0.32, 1.05),
                (v(0.8, -8.1, -0.5), 0.33, 1.1),
                (v(0.95, -7.9, -1.8), 0.33, 0.8),
            ]
            .into_iter()
            .map(|(q, t, w)| (jt.p(q), t, w, w))
            .collect::<Vec<_>>(),
            ll.r.0[0],
            26,
        )
        .blade(0.0),
        0.06,
    );
}

/// The bell out of the steeple, on its side in the turf with a crack up from the lip.
fn bell(cfg: &Cfg, f: &mut Field, hh: f64, land: &Land) {
    let (x, y) = (-14.6, 5.2);
    let ax = v(-0.62, -0.72, 0.16).unit(); // crown to mouth
    let c = v(x, y, hh + land.top(x, y) + 3.1);
    let s = ax.cross(v(0.0, 0.0, 1.0)).unit();
    let u = s.cross(ax);
    let prof =
        monster::loft::curve::<2>(&[[-4.4, 0.6], [-4.0, 2.0], [-3.0, 2.55], [0.0, 2.95], [2.4, 3.7], [3.9, 4.9], [4.4, 5.1]], 60);
    let (along, radius): (Vec<f64>, Vec<f64>) = prof.iter().map(|p| (p[0], p[1])).unzip();
    let wall = cfg.pick(0.95, 1.2);
    let fn_ = move |at: V3| {
        let d = vec![at[0] - c[0], at[1] - c[1], at[2] - c[2]];
        let [t, p, q] = [ax, s, u].map(|a| (0..3).map(|i| d[i] * a[i]).sum::<f64>());
        let (r, th) = (p.hypot(q), q.atan2(p));
        let rr = interp(t, &along, &radius);
        let band = [-2.6, -1.0, 2.6, 3.5].into_iter().map(|b| 0.2 * (-((t - b) / 0.2).powi(2)).exp()).sum::<f64>();
        let lett =
            if (modulo(th * 13.0 / PI, 1.0) - 0.5).abs() < 0.27 { 0.2 * smoothstep(0.62, 0.5, (t + 1.8).abs()) } else { 0.0 };
        let out = ((r - rr - band - lett) * 0.72).max(t.abs() - 4.4);
        let inn = ((r - rr + wall) * 0.72).max(-t - 3.2);
        let crack = (th - 1.15 - 0.1 * (t * 3.1).sin()).abs() * r - 0.28 * smoothstep(-0.6, 4.4, t) - 0.02;
        smax(out, -inn, 0.15).max(-crack.max(-t - 0.4))
    };
    f.add(Func(fn_, c - V3::splat(7.4), c + V3::splat(7.4)), 0.12);
    for a in [-0.8, 0.0, 0.8] {
        // canons (the loops it hung from)
        let b = c - ax * 4.3;
        f.add(
            loft::cord(
                &[b + s * a * 0.6, b - ax * 1.1 + s * a * 1.6, b - ax * 1.5 + s * a, b - ax * 1.1 + u * 0.7, b + u * 0.6],
                &vec![0.5; 5],
            ),
            0.1,
        );
    }
    let e = c + ax * 3.9 - u * 2.9;
    f.add(loft::cord(&[c - ax * 2.6, c + ax * 1.0 - u * 1.4, e], &[0.5, 0.55, 0.6]), 0.1); // clapper
    f.add(Sphere(e, 1.05), 0.15);
}

/// Leaning headstone: shouldered top, winged death's head, lines of lettering.
fn headstone(f: &mut Field, hh: f64, land: &Land) {
    let (x, y) = (14.4, 12.4);
    let mm = rot(-9.0, 7.0, 24.0);
    let c = v(x, y, hh + land.top(x, y) + 4.6);
    let (n1, n2) = (Noise3::new(1.9, 3), Noise3::new(0.6, 4));
    let amp = 0.36;
    let fn_ = move |p: V3| {
        let V3([a, b, w]) = mm.inv(p - c);
        let aa = a.abs();
        let slab = (aa - 4.0).max(w - 3.6);
        let lobes = (a.hypot(w - 3.4) - 2.7).min((aa - 3.2).hypot(w - 3.6) - 0.8);
        let q = smax(slab.min(lobes), b.abs() - 0.95, 0.2);
        let inner = (aa - 3.35).max(w - 2.9).min(a.hypot(w - 3.4) - 2.1);
        let face = smoothstep(0.55, 0.15, (b + 0.95).abs());
        let mut cut = (-(inner / 0.16).powi(2)).exp(); // border
        for (i, (z, ll)) in [(0.9, 2.4), (-0.1, 2.7), (-1.1, 2.0), (-2.1, 2.5)].into_iter().enumerate() {
            let word = (modulo(a * 1.45 + 0.37 * i as f64, 1.0) - 0.5).abs() < 0.36;
            cut = cut.max(if word { if aa < ll { smoothstep(0.32, 0.2, (w - z).abs()) } else { 0.0 } } else { 0.0 });
        }
        let chip = (a - 4.1).hypot(w - 3.9) - 1.0 + 0.3 * n1.at(p);
        let q = q + 0.12 * n1.at(p) + 0.05 * n2.at(p) + amp * cut * face;
        q.max(-chip) * 0.8
    };
    f.add(Func(fn_, c - V3::splat(7.6), c + V3::splat(7.6)), 0.25);
    let ll = Local { c: c, r: mm, s: 1.0 };
    f.add(ll.ell(v(0.0, -1.0, 3.95), v(0.95, 0.6, 0.95), M3::ID), 0.05); // skull
    f.add(ll.cuboid(v(0.0, -1.1, 3.05), v(0.55, 0.42, 0.42), 0.15, M3::ID), 0.1);
    for sx in [-1.0, 1.0] {
        f.sub(ll.ell(v(sx * 0.4, -1.6, 3.9), v(0.28, 0.35, 0.3), M3::ID), 0.04);
        for j in 0..3 {
            // wing feathers
            f.add(
                ll.cone(
                    v(sx * 0.9, -0.95, 3.75 - 0.42 * j as f64),
                    v(sx * (2.0 - 0.1 * j as f64), -0.95, 4.3 - 0.72 * j as f64),
                    0.34,
                    0.27,
                ),
                0.03,
            );
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1577;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.165, 0.168));
    let mut rng = Rng::new(seed);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_top - 0.5, -24.9, hh - 0.6), v(r_top + 0.5, 24.9, hh + 27.0), h);
    // barrel, high at the withers and tucked up behind; neck carried low
    let barrel = Loft::new(
        &[
            (vv(0.0, 14.6, 14.6), 1.9, 1.9, 2.3),
            (vv(0.0, 12.0, 15.6), 3.3, 2.7, 3.2),
            (vv(0.0, 8.0, 16.0), 3.2, 2.3, 3.1),
            (vv(0.0, 3.6, 15.9), 3.7, 2.8, 4.3),
            (vv(0.0, -1.0, 15.7), 4.5, 3.7, 5.6),
            (vv(0.0, -5.0, 15.9), 4.2, 4.3, 5.5),
            (vv(0.0, -8.0, 15.6), 3.1, 3.4, 4.2),
        ],
        v(0.0, 0.0, 1.0),
        36,
    );
    f.add(&barrel, 0.0);
    let neck = Loft::new(
        &[
            (vv(0.0, -4.4, 17.0), 3.4, 3.4, 4.4),
            (vv(0.1, -8.2, 17.6), 3.1, 3.0, 3.7),
            (vv(0.0, -11.2, 17.2), 2.8, 2.5, 3.1),
            (vv(-0.3, -13.8, 16.4), 2.4, 2.0, 2.5),
        ],
        v(0.0, 0.0, 1.0),
        26,
    );
    f.add(&neck, 1.5);
    // legs: joints above the base top; the forefeet stand on the door
    let q = |sx: f64, a: [V3; 4]| a.map(|a| vv(sx * a[0], a[1], a[2]));
    let zt = DOOR_TOP - 0.1;
    let fore = Pair([
        q(-1.0, [v(3.0, -5.4, 13.4), v(4.3, -1.6, 9.8), v(4.5, -3.0, 4.9), v(4.6, -4.8, zt)]),
        q(1.0, [v(3.0, -6.6, 13.6), v(4.4, -5.0, 9.8), v(4.5, -10.6, 5.6), v(4.7, -13.0, zt)]),
    ]);
    let hind = Pair([
        q(-1.0, [v(2.7, 12.4, 15.0), v(4.3, 9.6, 9.6), v(4.1, 16.6, 6.6), v(4.3, 16.2, 0.8)]),
        q(1.0, [v(2.7, 11.8, 15.0), v(4.3, 7.0, 10.2), v(4.1, 12.4, 6.2), v(4.3, 10.4, 0.8)]),
    ]);
    for sx in [-1.0, 1.0] {
        let [sh, el, wr, pa] = fore[sx];
        // shoulder blade
        f.add(loft::muscle(barrel.surf(0.8, 24.0, sx, -0.9), sh + v(sx * 0.5, 0.0, -0.6), 1.35, 2.5, 0.62), 0.7);
        f.add(loft::muscle(sh + v(0.0, -1.0, 0.6), el, 1.6, 2.1, 0.75), 0.6);
        f.add(loft::muscle(barrel.surf(0.66, 82.0, sx, -0.6), el + v(0.0, 0.8, 0.3), 1.2, 1.7, 0.6), 0.6); // triceps
        f.add(Sphere(el + v(0.0, 0.7, 0.2), 1.05), 0.4);
        f.add(Cone(el, wr, 1.45, 1.05), 0.5);
        f.add(loft::muscle(el, el + (wr - el) * 0.75, 1.55, 1.75, 0.55), 0.4);
        f.add(Ellipsoid(wr, v(1.15, 1.15, 1.2), M3::ID), 0.3);
        f.add(
            loft::cord(
                &[wr + (el - wr) * 0.5 + v(0.0, -1.05, 0.0), wr + v(0.0, -0.9, 0.4), (wr + pa) / 2.0 + v(0.0, -0.7, 0.8)],
                &[0.3, 0.32, 0.3],
            ),
            0.25,
        );
        paw(cfg, &mut f, wr, pa, sx * 6.0, 1.05);
        let [hp, st, ho, pa] = hind[sx];
        f.add(loft::muscle(hp + v(0.0, 1.0, 1.4), st + v(0.0, 0.5, 0.2), 2.2, 3.3, 0.62), 0.9);
        f.add(loft::muscle(hp + v(0.0, 2.2, 0.0), st + (ho - st) * 0.45 + v(0.0, 0.9, 0.5), 1.5, 1.7, 0.6), 0.7);
        f.add(Sphere(st, 1.45), 0.6);
        // flank fold
        f.add(loft::muscle(barrel.surf(0.4, 112.0, sx, -1.0), st + v(-sx * 0.8, 0.2, 0.5), 0.9, 1.5, 0.6), 1.0);
        f.add(Cone(st, ho, 1.5, 0.9), 0.5);
        f.add(loft::muscle(st + v(sx * 0.2, 0.3, 0.1), st + (ho - st) * 0.65, 1.35, 1.65, 0.6), 0.5);
        f.add(Cone(ho + (st - ho) * 0.5 + v(0.0, 1.4, 0.9), ho + v(0.0, 0.85, 0.6), 0.5, 0.55), 0.3); // Achilles tendon
        f.add(Ellipsoid(ho, v(0.95, 1.15, 1.2), M3::ID), 0.25);
        let w = pa + v(0.0, 0.6, 2.1);
        f.add(Cone(ho, w, 0.98, 1.0), 0.3);
        paw(cfg, &mut f, w, pa, sx * 5.0, 1.0);
        // ribs behind the shoulder, hip bone
        for j in 0..5 {
            let t0 = 0.4 + 0.052 * j as f64;
            let pts = (48..146)
                .step_by(12)
                .map(|a| barrel.surf(t0 + 0.03 * (a as f64).to_radians().cos(), a as f64, sx, 0.28))
                .collect::<Vec<_>>();
            f.sub(
                loft::cord(
                    &pts,
                    &(0..pts.len())
                        .map(|i| 0.12 + 0.34 * (PI * (i as f64 + 1.0) / (pts.len() as f64 + 1.0)).sin())
                        .collect::<Vec<_>>(),
                ),
                0.55,
            );
        }
        let p = barrel.surf(0.24, 42.0, sx, -0.3);
        f.add(loft::muscle(p + v(0.0, -1.2, 0.0), p + v(0.0, 1.5, 0.0), 0.75, 0.9, 0.5), 0.5);
    }
    for i in 0..9 {
        // knobs of the spine over the loins
        f.add(Sphere(barrel.surf(0.14 + 0.05 * i as f64, 0.0, 1.0, -0.12), 0.62), 0.3);
    }
    let (n1, n2) = (Noise3::new(0.62, seed), Noise3::new(1.7, seed + 5));
    f.ripple(0.5, |p| {
        let (al, ac) = (0.8 * p[1] - 0.6 * p[2], 0.6 * p[1] + 0.8 * p[2]);
        cfg.pick(0.12, 0.08) * n1.at(v(p[0], 0.22 * al, ac)) + 0.04 * n2.at(p)
    });
    // the coat
    let tuft =
        |f: &mut Field, rng: &mut Rng, mut o: V3, nrm: V3, flow: V3, ll: f64, w: f64, lift: f64, k: f64, t: f64, droop: f64| {
            let nrm = nrm.unit();
            for _ in 0..3 {
                // root it on the surface
                o = o - nrm * f.sample(o).clamp(-0.25, 1.0);
            }
            let flow = (flow - nrm * flow.dot(nrm)).unit();
            let d = (flow + nrm * lift + V3(std::array::from_fn(|_| rng.uniform(-0.1, 0.1)))).unit();
            let b = (flow - nrm * 0.12 + v(0.0, 0.0, -droop) + V3(std::array::from_fn(|_| rng.uniform(-0.12, 0.12)))).unit();
            f.add(
                loft::lock(
                    cfg,
                    o - nrm * 0.25,
                    d,
                    ll * rng.uniform(0.85, 1.15),
                    w * rng.uniform(0.85, 1.15),
                    d.cross(nrm),
                    b,
                    t,
                    rng.uniform(0.04, 0.1) * rng.choice(&[-1.0, 1.0]),
                ),
                k,
            );
        };
    let on = |lf: &Loft, t: f64, ang: f64, sx: f64| {
        let a = lf.surf(t, ang, sx, 0.0);
        (a, (lf.surf(t, ang, sx, 0.5) - a).unit(), lf.station(t).t)
    };
    let down = v(0.0, 0.0, -1.0);
    // ruff: rings of long locks from the shoulders to behind the ears, longest under the throat
    for (i, t) in linspace(0.14, 0.95, 8).enumerate() {
        let n = 8;
        for sx in [-1.0, 1.0] {
            for j in 0..n {
                let ang = 12.0 + (j as f64 + 0.5 * (i % 2) as f64) * 158.0 / n as f64;
                let (o, nr, tt) = on(&neck, t, ang, sx);
                let a = ang.to_radians();
                tuft(
                    &mut f,
                    &mut rng,
                    o,
                    nr,
                    -tt * 1.0 + down * (0.35 + 0.6 * a.sin()),
                    3.5 + (if ang > 120.0 { 1.1 } else { 0.0 }),
                    0.95,
                    0.5,
                    0.16,
                    0.36,
                    0.35,
                );
            }
        }
    }
    // shoulders and brisket
    for (t, a0, a1, n) in [(0.88_f64, 50.0, 175.0, 6), (0.79, 30.0, 175.0, 8), (0.7, 25.0, 60.0, 3), (0.7, 125.0, 176.0, 3)] {
        for sx in [-1.0, 1.0] {
            for ang in linspace(a0, a1, n) {
                let (o, nr, tt) = on(&barrel, t, ang, sx);
                tuft(
                    &mut f,
                    &mut rng,
                    o + nr * (if ang < 110.0 { 0.3 } else { 0.0 }),
                    nr,
                    -tt + down * 0.7,
                    3.3,
                    0.95,
                    0.45,
                    0.16,
                    0.36,
                    0.35,
                );
            }
        }
    }
    // belly fringe
    for t in linspace(0.3, 0.66, 9) {
        for sx in [-1.0, 1.0] {
            let (o, nr, tt) = on(&barrel, t + 0.012 * sx, 160.0, sx);
            tuft(&mut f, &mut rng, o, nr, -tt * 0.8 + down * 0.6, 2.9, 0.8, 0.5, 0.16, 0.36, 0.8);
        }
    }
    // hackles, standing up along the whole back
    for (row, (off, n)) in [(0.0_f64, 17), (15.0, 16), (-15.0, 16)].into_iter().enumerate() {
        for t in linspace(0.1, 0.93, n).map(|ttt| ttt + 0.02 * (row % 2) as f64).collect::<Vec<_>>() {
            let (o, nr, tt) = on(&barrel, t.min(0.96), off.abs(), if off >= 0.0 { 1.0 } else { -1.0 });
            let ll = (2.2 + 2.0 * smoothstep(0.25, 0.75, t)) * (if row == 0 { 1.0 } else { 0.85 });
            tuft(&mut f, &mut rng, o, nr, -tt, ll, 0.75, 1.15, 0.16, 0.36, -0.1);
        }
    }
    // short locks lying close over loins, rump and flanks
    for (i, t) in linspace(0.05, 0.56, 10).enumerate() {
        for sx in [-1.0, 1.0] {
            for ang in arange(32.0 + 9.0 * (i % 2) as f64, if t > 0.36 { 62.0 } else { 118.0 }, 19.0).collect::<Vec<_>>() {
                let (o, nr, tt) = on(&barrel, t, ang, sx);
                tuft(
                    &mut f,
                    &mut rng,
                    o + nr * (if ang > 45.0 { 0.5 * (-((t - 0.2) / 0.1).powi(2)).exp() } else { 0.0 }),
                    nr,
                    -tt + down * 0.5,
                    2.0,
                    0.72,
                    0.16,
                    0.16,
                    0.3,
                    0.35,
                );
            }
        }
    }
    // breeches, thighs, elbows and hocks
    for sx in [-1.0, 1.0] {
        let [hp, st, ho, _] = hind[sx];
        for i in 0..5 {
            for j in 0..3 {
                let o = hp
                    + (ho - hp) * (0.12 + 0.13 * i as f64)
                    + v(sx * (1.9 - 0.75 * j as f64), 1.9 + 0.35 * j as f64 - 0.1 * i as f64, 0.4);
                tuft(
                    &mut f,
                    &mut rng,
                    o,
                    v(sx * (0.9 - 0.4 * j as f64), 0.8, 0.0),
                    v(0.0, 0.55, -1.0),
                    3.0 - 0.2 * i as f64,
                    0.85,
                    0.4,
                    0.16,
                    0.36,
                    0.35,
                );
            }
        }
        for i in 0..5 {
            for j in 0..4 {
                let o = hp
                    + (st - hp) * (-0.1 + 0.24 * i as f64)
                    + v(sx * 1.95, 2.0 - 1.35 * j as f64 - 0.6 * (i % 2) as f64, 1.4 - 0.3 * j as f64);
                tuft(
                    &mut f,
                    &mut rng,
                    o,
                    v(sx * 1.0, -0.1 * j as f64, 0.15),
                    v(0.0, 0.75, -0.8),
                    2.6,
                    0.85,
                    0.3,
                    0.16,
                    0.36,
                    0.35,
                );
            }
        }
        for i in 0..3 {
            tuft(
                &mut f,
                &mut rng,
                ho + (st - ho) * (0.05 + 0.2 * i as f64) + v(0.0, 0.8, 0.5),
                v(sx * 0.2, 1.0, 0.1),
                down,
                1.9,
                0.6,
                0.45,
                0.16,
                0.36,
                0.35,
            );
        }
        let [sh, el, wr, _] = fore[sx];
        for i in 0..5 {
            let o = el + (wr - el) * (0.17 * i as f64 - 0.05) + v(sx * 0.2 * (i % 2) as f64, 1.2, 0.1);
            tuft(
                &mut f,
                &mut rng,
                o,
                v(sx * 0.15, 1.0, -0.1),
                v(0.0, 0.4, -1.0),
                2.7 - 0.25 * i as f64,
                0.72,
                0.5,
                0.16,
                0.36,
                0.35,
            );
        }
        for i in 0..3 {
            for j in 0..3 {
                let o = sh + (el - sh) * (0.1 + 0.3 * i as f64) + v(sx * 1.65, 1.2 - 1.2 * j as f64, 0.3);
                tuft(&mut f, &mut rng, o, v(sx * 1.0, 0.0, 0.1), v(0.0, 0.6, -1.0), 2.7, 0.85, 0.3, 0.16, 0.36, 0.35);
            }
        }
    }
    // brush: low, swung to its left
    let tl = Loft::free(
        &[
            (vv(0.0, 14.4, 15.4), 1.3, 1.3, 1.3),
            (vv(0.3, 17.0, 14.6), 1.25, 1.25, 1.25),
            (vv(1.2, 19.0, 11.6), 1.3, 1.3, 1.3),
            (vv(2.6, 20.2, 8.4), 1.2, 1.2, 1.2),
            (vv(4.8, 20.6, 6.4), 0.95, 0.95, 0.95),
            (vv(7.4, 19.8, 6.4), 0.6, 0.6, 0.6),
        ],
        20,
    );
    f.add(&tl, 0.6);
    for i in 0..40 {
        let t = 0.05 + 0.93 * i as f64 / 39.0;
        let Station { c, t: tt, u: uu, s: ss, r } = tl.station(t);
        let a = 2.4 * i as f64;
        let e = uu * a.cos() + ss * a.sin();
        let d = (tt + e * 0.5).unit();
        f.add(
            loft::lock(
                cfg,
                c + e * r[0] * 0.55,
                d,
                (3.6 + 1.6 * (PI * t).sin()) * rng.uniform(0.9, 1.1),
                0.9,
                d.cross(e),
                (tt * 1.0 + e * 0.15 + down * 0.25).unit(),
                0.34,
                0.07 * (if i % 2 == 1 { 1.0 } else { -1.0 }),
            ),
            0.16,
        );
    }
    // the churchyard
    let level = [-1.0, 1.0].map(|sx| [hind[sx][3][0], hind[sx][3][1], 2.2]);
    let land = Arc::new(Land::new(r_top, seed, level));
    let turf = land.clone();
    f.add(
        Func(move |p: V3| (p[2] - hh - turf.top(p[0], p[1])) * 0.8, v(-r_top, -r_top, hh - 0.6), v(r_top, r_top, hh + 3.2)),
        0.1,
    );
    let mut door = Door { hh, rakes: Vec::new() };
    door.rake(cfg, -4.9, -1.6, 8.6, 0.5);
    door.rake(cfg, 0.6, -7.2, 9.0, 0.45);
    f.add(door.leaf(cfg, seed), 0.05);
    door.iron(&mut f);
    bell(cfg, &mut f, hh, &land);
    headstone(&mut f, hh, &land);
    for (x, y, s) in [
        (-10.6_f64, 14.6, 1.7),
        (-7.6, 18.6, 1.3),
        (15.8, 2.4, 1.5),
        (18.8, -1.2, 1.0),
        (12.8, 4.6, 0.9),
        (-13.4, 12.6, 1.0),
        (17.0, -9.6, 1.1),
        (-17.6, -5.2, 0.9),
    ] {
        // masonry
        let mm = rot(rng.uniform(-22.0, 22.0), rng.uniform(-22.0, 22.0), rng.uniform(0.0, 180.0));
        let c = vv(x, y, land.top(x, y) + 0.35 * s);
        f.add(Cuboid(c, v(1.35 * s, 0.95 * s, 0.75 * s), 0.18, mm), 0.1);
        f.sub(Cuboid(c + mm * v(1.3 * s, 0.9 * s, 0.7 * s), V3::splat(0.5 * s), 0.1, rot(30.0, 40.0, 20.0)), 0.08);
    }
    for (x, y, s) in [
        (-20.6_f64, 0.6_f64, 1.0_f64),
        (-12.8, -15.6, 1.0),
        (12.6, -14.8, 1.0),
        (19.4, 7.0, 1.0),
        (10.4, 9.2, 0.9),
        (17.4, 14.4, 0.9),
        (-15.6, 14.2, 1.0),
        (10.2, 16.8, 0.9),
        (-3.0, 21.6, 0.9),
        (20.4, -5.6, 0.9),
        (-9.6, 9.4, 0.8),
        (-14.8, -9.8, 0.8),
    ] {
        // grass
        let c = vv(x, y, land.top(x, y) - 0.25);
        let m = cfg.choose(11, 6);
        for j in 0..m {
            let (q0, w) = (2.4 * j as f64 + x, ((j as f64 + 0.3) / m as f64).sqrt());
            let mut d = v(q0.cos(), q0.sin(), 0.0) * w;
            if x.hypot(y) > 18.5 {
                // near the rim: lean in
                let o = v(x, y, 0.0) / x.hypot(y);
                d = d - o * 0.85 * d.dot(o).max(0.0);
            }
            f.add(
                loft::lock(
                    cfg,
                    c + d * 0.8 * s,
                    d * 0.3 + v(0.0, 0.0, 1.0),
                    s * rng.uniform(3.0, 4.4) * (1.1 - 0.3 * w),
                    cfg.pick(0.42, 0.5),
                    v(-q0.sin(), q0.cos(), 0.0),
                    d * 1.3 + v(0.0, 0.0, 0.45),
                    0.28,
                    0.0,
                ),
                0.06,
            );
        }
    }
    // the face, on this grid and once more on a finer one
    let hl = Local { c: vv(-0.5, -12.4, 16.7), r: rot(0.0, 0.0, -14.0) * rot(12.0, 0.0, 0.0) * rot(0.0, -5.0, 0.0), s: 1.24 };
    let face = |g: &mut Field| {
        let mut st = Rng::new(seed + 9);
        head(cfg, g, &hl);
        for sx in [-1.0, 1.0] {
            // cheek tufts and the hair between the ears
            for j in 0..5 {
                let o = hl.p(v(sx * (2.35 - 0.1 * j as f64), 0.6, 0.9 - 0.8 * j as f64));
                let d = hl.r * v(sx * 0.6, 0.9, -0.25 - 0.1 * j as f64);
                g.add(
                    loft::lock(
                        cfg,
                        o,
                        d,
                        3.0 * st.uniform(0.9, 1.1),
                        0.8,
                        hl.r * v(0.0, 0.3, 1.0),
                        hl.r * v(sx * 0.15, 1.0, -0.5),
                        0.34,
                        0.1,
                    ),
                    0.15,
                );
            }
        }
        for x in [-0.9, 0.0, 0.9] {
            g.add(
                loft::lock(
                    cfg,
                    hl.p(v(x, -0.3, 1.9)),
                    hl.r * v(0.1 * x, 0.8, 0.7),
                    3.2,
                    0.75,
                    hl.r * v(1.0, 0.0, 0.0),
                    hl.r * v(0.1 * x, 1.0, -0.05),
                    0.34,
                    0.1,
                ),
                0.15,
            );
        }
    };
    let (lo, hi) = (v(-3.0, -10.2, -8.4), v(3.0, -0.6, 3.0)); // the box (head frame) taken from the fine grid
    let corner = |i: usize| hl.p(v([lo, hi][i & 1][0], [lo, hi][i >> 1 & 1][1], [lo, hi][i >> 2][2]));
    let (a, b) = bounds((0..8).map(|i| (corner(i), corner(i))));
    let mut g = f.refined(a - V3::splat(0.4), b + V3::splat(0.4), cfg.vox(0.1));
    face(&mut f);
    face(&mut g);
    // a hair thicker all over, for the tips of the locks
    let grow = cfg.pick(0.015, 0.04);
    f.map(|_, d| d - grow);
    g.map(|_, d| d - grow);
    f.map(|p, d| d.max((hh - 0.55 - p[2]).max(if p[2] < hh + 1.5 { p[0].hypot(p[1]) - (r_top - 0.2) } else { -9.0 })));
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (rr - 0.25)));
    // the air pockets left where locks and muscles overlap
    f.fill_voids();
    g.fill_voids();
    let head_top = hl.p(v(0.0, -0.2, 2.15))[2] - hh;
    let cut = |e: f64| {
        let ([x, y, z], c) = (((hi - lo) * hl.s + V3::splat(2.0 * e)).0, hl.p((lo + hi) / 2.0));
        let [a, b, d] = hl.r.0;
        Manifold::cube(x, y, z, true).transform(&[a[0], a[1], a[2], b[0], b[1], b[2], d[0], d[1], d[2], c[0], c[1], c[2]])
    };
    let m = f.to_solid()?.difference(&cut(-0.03)).union(&g.to_solid()?.intersection(&cut(0.0)));
    let m = largest(m);
    figure(bevel_base(diam, cfg).union(&m), &[("head_top", head_top)])
}
