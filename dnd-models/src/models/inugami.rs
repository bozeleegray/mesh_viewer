//! Inugami, Medium, 25 mm base: the dog god of Japanese folklore (Shikoku and Kyushu). A dog was buried to the neck with food set just out
//! of its reach; when it was mad with hunger its head was struck off, and the skull, shut up in a jar and prayed to, bound
//! the dog's spirit to the family that did it. Here the jar has burst, and the first thing the spirit does is bring its paw
//! down on the food it was starved in front of.
use crate::Manifold;
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, V3, linspace, rot, smoothstep, v};
use crate::geom::{interp, modulo};
use crate::kits::common::{arclen, gradient};
use crate::kits::edt::thicken;
use crate::kits::loft;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Sphere};
use crate::sdf::{Prim, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const FLOOR: f64 = 0.5;
const JAR: [f64; 2] = [1.2, 5.0];
const HOLE: f64 = 24.0;
type Glyph = &'static [&'static [[f64; 2]]];
const INU: Glyph = &[
    &[[-0.42, 0.16], [0.42, 0.16]],
    &[[0.0, 0.46], [-0.02, 0.12], [-0.16, -0.22], [-0.42, -0.46]],
    &[[0.02, 0.12], [0.18, -0.2], [0.44, -0.46]],
    &[[0.2, 0.42], [0.32, 0.3]],
];
const KAMI: Glyph = &[
    &[[-0.3, 0.48], [-0.22, 0.36]],
    &[[-0.46, 0.22], [-0.14, 0.22], [-0.46, -0.12]],
    &[[-0.28, 0.06], [-0.28, -0.48]],
    &[[-0.22, -0.02], [-0.1, -0.12]],
    &[[0.04, 0.28], [0.04, -0.2]],
    &[[0.04, 0.28], [0.44, 0.28], [0.44, -0.2]],
    &[[0.04, 0.04], [0.44, 0.04]],
    &[[0.04, -0.2], [0.44, -0.2]],
    &[[0.24, 0.48], [0.24, -0.48]],
];

/// Lock of hair or tongue of smoke like `loft.lock`, but drawn out to a sharp point on resin.
fn wisp(cfg: &Cfg, p0: V3, d0: V3, ll: f64, w: f64, side: V3, bend: V3, t: f64, n: usize, wob: f64, tip: f64) -> loft::Loft {
    let (p0, d0, bend, side) = (p0, d0.unit(), bend.unit(), side.unit());
    let t = t.max(cfg.pick(0.3, 0.48));
    let tip = cfg.pick(tip, 0.48);
    let mut rows = Vec::new();
    for u in linspace(0.0, 1.0, 9) {
        let p = p0 + (d0 * (u - 0.45 * u * u) + bend * 0.6 * u * u) * ll + side * ll * wob * (2.0 * PI * u * 0.95).sin();
        let hw = tip.max(w * (if u < 0.35 { 0.75 + 0.75 * u } else { 1.02 * (1.0 - ((u - 0.35) / 0.65).powf(1.25)) }));
        rows.push((p, tip.max(t * (1.0 - 0.35 * u.powi(3))), hw, hw));
    }
    loft::Loft::new(&rows, side, n).blade(cfg.pick(0.17, 0.0))
}

/// Splayed, long-clawed paw. c is the middle of the sole, F points along the toes, U away from the ground.
fn paw(cfg: &Cfg, f: &mut Field, wr: V3, c: V3, ff: V3, uu: V3, s: f64) {
    let (ff, uu) = (ff.unit(), (uu - ff.unit() * ff.unit().dot(uu)).unit());
    let ss = ff.cross(uu);
    f.add(Cone(wr, c + uu * 0.95 * s - ff * 0.5 * s, 0.82 * s, 1.05 * s), 0.35);
    f.add(Ellipsoid(c + uu * 0.75 * s, v(1.35 * s, 1.4 * s, 0.8 * s), M3([ss, ff, uu])), 0.35);
    for (k, spread, ll) in [(-1.5, -0.42, 1.35), (-0.5, -0.13, 1.8), (0.5, 0.13, 1.8), (1.5, 0.42, 1.35)] {
        let d = (ff + ss * spread).unit();
        let r = c + ss * k * 0.8 * s + ff * 0.3 * s;
        let (kn, tip) = (r + d * ll * 0.5 * s + uu * 1.3 * s, r + d * ll * s + uu * 0.55 * s);
        f.add(Cone(r + uu * 0.9 * s, kn, 0.6 * s, 0.62 * s), 0.14);
        f.add(Cone(kn, tip, 0.6 * s, 0.52 * s), 0.08);
        let rt = cfg.pick(0.14, 0.46);
        f.add(
            loft::cord(
                &[tip + uu * 0.15 * s, tip + d * 0.8 * s + uu * 0.15 * s, tip + d * 1.5 * s - uu * 0.45 * s],
                &[cfg.pick(0.36, 0.48), cfg.pick(0.31, 0.47), rt],
            ),
            0.05,
        );
    }
}

/// Head in the frame L (x its left, -y toward the nose), about eleven units long.
fn head(cfg: &Cfg, f: &mut Field, ll: &Local) {
    let (up, mm) = (ll.r.0[2], 1.0 / ll.s);
    let fp = |a: f64, b: f64| cfg.pick(a, b) * mm;
    let row = |y: f64, z: f64, w: f64, a: f64, b: f64| (ll.p(v(0.0, y, z)), w * ll.s, a * ll.s, b * ll.s);
    f.add(
        loft::Loft::new(
            &[
                row(2.0, -0.2, 1.7, 1.5, 1.9),
                row(0.0, 0.25, 2.2, 1.75, 2.0),
                row(-1.9, 0.25, 1.95, 1.4, 1.7),
                row(-3.4, -0.2, 1.4, 1.2, 1.15),
                row(-5.4, -0.45, 1.2, 1.05, 1.0),
                row(-7.2, -0.5, 1.2, 1.05, 1.0),
                row(-8.2, -0.55, 0.9, 0.85, 0.8),
            ],
            up,
            18,
        ),
        0.4,
    );
    // lower jaw, swung about the corner of the mouth
    let jt = Local { c: ll.p(v(0.0, -0.6, -1.3)), r: ll.r * rot(36.0, 0.0, 0.0), s: ll.s };
    let jp = |y: f64, z: f64, w: f64, a: f64, b: f64| (jt.p(v(0.0, y, z)), w * ll.s, a * ll.s, b * ll.s);
    f.add(
        loft::Loft::new(
            &[
                jp(0.7, 0.0, 1.7, 0.8, 1.1),
                jp(-1.6, -0.3, 1.45, 0.55, 1.05),
                jp(-4.0, -0.4, 1.12, 0.5, 0.85),
                jp(-6.0, -0.35, 1.02, 0.5, 0.8),
                jp(-7.0, -0.25, 0.75, 0.45, 0.65),
            ],
            up,
            16,
        ),
        0.3,
    );
    f.sub(jt.ell(v(0.0, -4.0, 0.58), v(0.62, 2.9, 0.45), M3::ID), 0.1);
    f.sub(ll.ell(v(0.0, -4.8, -1.75), v(0.68, 2.8, 0.4), M3::ID), 0.1);
    f.sub(ll.cone(v(0.0, -1.6, -1.5), v(0.0, -4.0, -2.1), 0.7, 0.75), 0.2);
    let tr = fp(0.12, 0.44);
    for sx in [-1.0, 1.0] {
        f.add(ll.ell(v(sx * 1.4, -0.7, -0.8), v(0.75, 1.5, 1.2), M3::ID), 0.35); // jaw muscle
        // cheekbone, sharp on a starved face
        f.add(ll.cone(v(sx * 1.95, -0.7, 0.0), v(sx * 1.25, -3.4, -0.35), 0.5, 0.34), 0.2);
        f.sub(ll.ell(v(sx * 1.75, -3.2, -1.05), v(0.5, 1.1, 0.42), M3::ID), 0.3); // hollow below it
        // lips drawn back off the teeth
        f.add(
            loft::cord(
                &[
                    v(sx * 1.28, -2.0, -2.0),
                    v(sx * 1.42, -3.3, -1.3),
                    v(sx * 1.32, -5.0, -1.1),
                    v(sx * 1.25, -7.0, -1.25),
                    v(sx * 0.7, -8.2, -1.05),
                ]
                .into_iter()
                .map(|q| ll.p(q))
                .collect::<Vec<_>>(),
                &[0.32, 0.33, 0.32, 0.38, 0.32],
            ),
            0.2,
        );
        f.add(
            loft::cord(
                &[
                    ll.p(v(sx * 1.28, -2.0, -2.0)),
                    jt.p(v(sx * 1.26, -3.0, 0.1)),
                    jt.p(v(sx * 1.06, -4.8, 0.08)),
                    jt.p(v(sx * 0.9, -6.3, 0.08)),
                ],
                &[0.32, 0.27, 0.25, 0.24],
            ),
            0.16,
        );
        for j in 0..4 {
            // snarl: folds up the side of the muzzle
            let y = -4.2 - 0.85 * j as f64;
            f.sub(
                loft::cord(
                    &[v(0.15, 0.3, 0.75), v(0.8, 0.0, 0.5), v(1.25, 0.15, -0.15), v(1.32, 0.5, -0.7)]
                        .into_iter()
                        .map(|V3([x, dy, z])| ll.p(v(sx * x, y + dy, z)))
                        .collect::<Vec<_>>(),
                    &[0.12, 0.2, 0.2, 0.1],
                ),
                0.12,
            );
        }
        for (y, l, r) in
            [(-7.35_f64, 2.0_f64, 0.52_f64), (-6.2, 0.75, 0.36), (-5.2, 0.95, 0.4), (-4.2, 0.95, 0.42), (-3.3, 0.7, 0.36)]
        {
            let x = if y > -7.0 { 0.98 } else { 0.85 };
            f.add(ll.cone(v(sx * x, y, -1.1), v(sx * (x + 0.05), y + 0.12 * l, -1.4 - 1.1 * l), r.max(fp(0.22, 0.48)), tr), 0.03);
        }
        for (y, l, r) in [(-6.4_f64, 1.8_f64, 0.55_f64), (-5.2, 0.75, 0.36), (-4.2, 0.85, 0.38), (-3.3, 0.7, 0.36)] {
            let x = if y > -6.0 { 0.88 } else { 0.7 };
            f.add(jt.cone(v(sx * x, y, 0.0), v(sx * (x + 0.05), y + 0.1, 0.2 + l), r.max(fp(0.22, 0.48)), tr), 0.03);
        }
        f.add(ll.cone(v(sx * 0.32, -8.0, -1.0), v(sx * 0.32, -8.05, -1.7), 0.3, tr.max(0.2)), 0.03);
        f.add(jt.cone(v(sx * 0.28, -6.95, 0.0), v(sx * 0.28, -6.95, 0.6), 0.28, tr.max(0.2)), 0.03);
        // eye: a slanted almond under a scowling brow, with a pinprick pupil
        let e = v(sx * 1.12, -2.55, 0.72);
        let a = v(sx * 0.75, -1.0, 0.25).unit();
        let o = v(sx * 0.62, 0.62, 0.62).unit();
        let o = (o - a * o.dot(a)).unit();
        let mmm = M3([o, a.cross(o), a]);
        f.sub(ll.ell(e + a * 0.55, v(1.15, 0.72, 0.8), mmm), 0.14);
        f.add(ll.ell(e + a * 0.05, v(1.05, 0.62, 0.66), mmm), 0.0);
        f.sub(ll.sphere(e + a * 0.82, 0.2), 0.04);
        let vv = a.cross(o);
        let vv = if vv[2] > 0.0 { vv } else { -vv };
        f.add(
            loft::cord(
                &[
                    e - o * 1.35 + vv * 0.05 + a * 0.3,
                    e - o * 0.4 + vv * 0.66 + a * 0.52,
                    e + o * 0.6 + vv * 0.66 + a * 0.35,
                    e + o * 1.45 + vv * 0.3,
                ]
                .into_iter()
                .map(|q| ll.p(q))
                .collect::<Vec<_>>(),
                &[0.4, 0.38, 0.33, 0.2],
            ),
            0.18,
        );
        f.add(
            loft::cord(
                &[e - o * 1.25 - vv * 0.1 + a * 0.2, e - vv * 0.72 + a * 0.32, e + o * 1.3 + a * 0.05]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &[0.18, 0.22, 0.18],
            ),
            0.12,
        );
        f.sub(ll.ell(v(sx * 1.7, -0.2, 1.35), v(0.55, 1.1, 0.6), M3::ID), 0.4); // sunken temple
        f.add(ll.ell(v(sx * 0.36, -8.3, 0.05), v(0.52, 0.55, 0.5), M3::ID), 0.14);
        f.sub(ll.ell(v(sx * 0.5, -8.8, 0.02), v(0.22, 0.34, 0.2), rot(0.0, sx * 25.0, 0.0)), 0.04);
        // tall ears, hollow in front
        let (b, tip) = (v(sx * 1.35, 0.75, 1.1), v(sx * 2.6, 2.3, 4.7));
        let (ax, op) = ((tip - b).unit(), v(sx * 0.7, -1.0, 0.3).unit());
        let op = (op - ax * op.dot(ax)).unit();
        let (wd, ln) = (ax.cross(op), (tip - b).len());
        let th = fp(0.32, 0.48);
        let q = |t: f64, dz: f64| b + ax * ln * t + op * (dz - 0.35 * (PI * t).sin());
        f.add(
            loft::Loft::new(
                &linspace(0.0, 1.0, 5)
                    .zip([1.2, 1.4, 1.15, 0.7, fp(0.17, 0.45)])
                    .map(|(t, k)| {
                        (ll.p(q(t, 0.0)), (th * (1.0 - 0.45 * t.powi(3))).max(fp(0.17, 0.42)) * ll.s, k * ll.s, k * ll.s)
                    })
                    .collect::<Vec<_>>(),
                ll.r * wd,
                16,
            )
            .blade(0.0),
            0.18,
        );
        f.sub(
            loft::Loft::new(
                &linspace(0.1, 0.7, 4)
                    .zip([0.75, 0.9, 0.65, 0.35])
                    .map(|(t, k)| (ll.p(q(t, th + 0.28)), 0.36 * ll.s, k * ll.s, k * ll.s))
                    .collect::<Vec<_>>(),
                ll.r * wd,
                12,
            )
            .blade(0.0),
            0.12,
        );
    }
    f.sub(ll.cone(v(0.0, -0.8, 2.0), v(0.0, -3.4, 1.05), 0.2, 0.22), 0.25); // furrow between the brows
    f.add(
        loft::Loft::new(
            &[
                (v(0.0, -1.6, 0.2), 0.5, 0.6),
                (v(0.05, -3.6, 0.55), 0.48, 0.7),
                (v(0.2, -5.7, 1.0), 0.48, 0.78),
                (v(0.45, -7.5, 0.75), 0.48, 0.85),
                (v(0.7, -8.3, -0.5), 0.48, 0.85),
                (v(0.85, -8.2, -1.7), 0.48, 0.6),
            ]
            .into_iter()
            .map(|(q, t, w)| (jt.p(q), t * ll.s, w * ll.s, w * ll.s))
            .collect::<Vec<_>>(),
            ll.r.0[0],
            26,
        )
        .blade(0.0),
        0.05,
    );
}

/// Hollow, glazed earthenware jar, broken open on one side.
struct Jar {
    c: V3,
    /// Heights, radii and wall thickness (measured level, so that the wall is even on the slopes).
    z: Vec<f64>,
    r: Vec<f64>,
    wall: Vec<f64>,
    runs: Noise2,
    clay: Noise3,
    /// Corners of the break: angle round its middle, and how far out.
    corners: [Vec<f64>; 2],
    crack: f64,
}

impl Jar {
    fn new(cfg: &Cfg, hh: f64, seed: u64) -> Jar {
        let prof =
            [(0.0, 2.5), (0.6, 2.75), (2.0, 3.85), (3.7, 4.4), (5.2, 4.0), (6.3, 2.9), (6.9, 2.45), (7.4, 2.6), (8.2, 3.0)];
        let line = loft::curve(&prof.map(|(z, r)| v(z, r, 0.0)), 80);
        let (z, r): (Vec<f64>, Vec<f64>) = line.iter().map(|p| (p[0], p[1])).unzip();
        let slope = |i: usize| {
            let step = |i: usize| ((r[i + 1] - r[i]) / (z[i + 1] - z[i]), z[i + 1] - z[i]);
            match i {
                0 => step(0).0,
                i if i + 1 == z.len() => step(i - 1).0,
                i => {
                    let ((a, h0), (b, h1)) = (step(i - 1), step(i));
                    (a * h1 + b * h0) / (h0 + h1)
                }
            }
        };
        let wall = (0..z.len()).map(|i| cfg.pick(0.74, 1.12) * (1.0 + slope(i).powi(2)).sqrt().min(1.9)).collect();
        let mut rng = Rng::new(seed);
        let mut ang: Vec<f64> = (0..11).map(|i| (i as f64 + rng.uniform(-0.3, 0.3)) * 2.0 * PI / 11.0).collect();
        ang.sort_by(f64::total_cmp);
        let out: Vec<f64> = (0..11).map(|i| if i % 2 == 1 { 1.22 } else { 0.86 } * rng.uniform(0.92, 1.08)).collect();
        let ang = [vec![ang[10] - 2.0 * PI], ang.clone(), vec![ang[0] + 2.0 * PI]].concat();
        let corners = [ang, [vec![out[10]], out.clone(), vec![out[0]]].concat()];
        let c = v(JAR[0], JAR[1], hh + FLOOR - 0.05);
        Jar { c, z, r, wall, corners, runs: Noise2::new(1.5, seed), clay: Noise3::new(0.7, seed + 1), crack: cfg.pick(0.13, 0.2) }
    }
    fn r(&self, z: f64) -> f64 {
        interp(z, &self.z, &self.r)
    }
    /// Point on the outside at `deg` from straight ahead (toward its left) and height z, and the normal there.
    fn on(&self, deg: f64, z: f64, out: f64) -> (V3, V3) {
        let a = deg.to_radians();
        let d = v(a.sin(), -a.cos(), 0.0);
        let n = (d - v(0.0, 0.0, (self.r(z + 0.1) - self.r(z - 0.1)) / 0.2)).unit();
        (self.c + d * self.r(z) + v(0.0, 0.0, z) + n * out, n)
    }
}

impl Prim for Jar {
    fn bbox(&self) -> (V3, V3) {
        (self.c - v(5.2, 5.2, 0.1), self.c + v(5.2, 5.2, 8.5))
    }
    fn at(&self, p: V3) -> f64 {
        let V3([x, y, z]) = p - self.c;
        let (r, th) = (x.hypot(y), x.atan2(-y));
        let round = self.r(z);
        // runs of glaze
        let run = ((modulo(th * 4.4 / 2.3 + 0.35, 1.0) - 0.5) / 0.13).powi(2);
        let glaze = 4.3 + 0.9 * self.runs.at(th * 4.4, 0.0) - 1.3 * (-run).exp();
        let rings = if z < glaze { 0.035 * (z * 9.0).sin() } else { 0.0 };
        let outer = r - round - 0.17 * smoothstep(-0.12, 0.12, z - glaze) - rings - 0.05 * self.clay.at(p);
        let d = (outer * 0.8).max((z - 8.2).max(-z));
        let mut d = smax(d, -((r - round + interp(z, &self.z, &self.wall)) * 0.8).max(0.9 - z), 0.12);
        let turn = |a: f64| modulo(a + PI, 2.0 * PI) - PI;
        let (u, w) = (turn(th - HOLE.to_radians()) * 4.3 / 3.15, (z - 4.25) / 2.0);
        let a = modulo(w.atan2(u), 2.0 * PI);
        let past = u.hypot(w) - interp(a, &self.corners[0], &self.corners[1]);
        for i in (1..11).step_by(2) {
            // cracks running on from the corners
            let da = turn(a - self.corners[0][i + 1] - 0.16 * (past * 7.0 + i as f64).sin());
            let crack = (da.abs() * u.hypot(w) * 2.5 - self.crack * smoothstep(1.4, 0.0, past)).max(past - 1.1);
            d = d.max((-crack).min(r - round + 0.24));
        }
        d.max(if r > 1.2 { -past * 1.9 } else { -9.0 })
    }
}

/// The dog's skull, two and a half units wide.
fn skull(cfg: &Cfg, f: &mut Field, ll: &Local) {
    f.add(ll.ell(v(0.0, 0.4, 0.1), v(1.15, 1.5, 1.05), M3::ID), 0.1);
    f.add(ll.cone(v(0.0, -0.9, -0.1), v(0.0, -3.5, -0.4), 0.82, 0.55), 0.25);
    f.add(ll.cone(v(0.0, 1.4, 0.9), v(0.0, -0.6, 1.0), 0.3, 0.25), 0.2);
    for sx in [-1.0, 1.0] {
        f.add(
            loft::cord(
                &[v(sx * 1.0, 0.9, -0.45), v(sx * 1.65, -0.1, -0.4), v(sx * 1.35, -1.3, -0.4), v(sx * 0.7, -1.8, -0.4)]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &vec![0.34 * ll.s; 4],
            ),
            0.1,
        );
        f.sub(ll.ell(v(sx * 0.85, -0.85, 0.25), v(0.5, 0.55, 0.5), M3::ID), 0.05);
        f.sub(ll.ell(v(sx * 0.22, -4.0, -0.2), v(0.17, 0.4, 0.28), M3::ID), 0.03);
        for [y, l] in [[-3.4, 0.7], [-2.7, 0.4], [-2.1, 0.45], [-1.5, 0.45]] {
            f.add(ll.cone(v(sx * 0.48, y, -0.7), v(sx * 0.5, y, -0.85 - l), 0.36, cfg.pick(0.28, 0.46)), 0.05);
        }
    }
}

/// Strip of paper along the points `rows`, w its half width. glyphs: (position along it 0..1, strokes).
fn paper(cfg: &Cfg, f: &mut Field, rows: &[V3], side: V3, w: f64, glyphs: &[(f64, Glyph)], size: f64) {
    let t = cfg.pick(0.3, 0.48);
    let lf = loft::Loft::new(&rows.iter().copied().map(|p| (p, t, w, w)).collect::<Vec<_>>(), side, 22).blade(0.0);
    f.add(&lf, 0.03);
    if cfg.fdm {
        return;
    }
    for (s, strokes) in glyphs.iter().copied() {
        let q = lf.station(s);
        let (c, tt, uu, ss) = (q.c, q.t, q.u, if q.s[2] > 0.0 || (q.s[2].abs() < 0.3 && q.s[1] < 0.0) { q.s } else { -q.s });
        for st in strokes.iter() {
            let mut pts = Vec::new();
            for &[x, y] in st.iter() {
                let q = c + uu * x * size - tt * y * size;
                pts.push(q + ss * (t * 1.4 + 0.04));
            }
            for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
                f.sub(Cone(a, b, 0.17, 0.17), 0.0);
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 3939;
    let diam = 25.0;
    let (rr, hh, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-rr, -rr, hh - 0.6), v(rr, rr, hh + 26.0), cfg.vox(0.1247));
    let down = v(0.0, 0.0, -1.0);
    // body: chest and loins of a starved hound, then smoke going down into the jar. Back = 'up' of the loft
    let col = [
        [0.0, -4.1, 14.2, 1.7, 2.0, 2.2],
        [0.0, -2.4, 13.9, 2.35, 2.4, 3.2],
        [0.0, -0.2, 14.3, 2.5, 2.0, 3.2],
        [0.0, 2.2, 15.1, 2.0, 1.6, 2.1],
        [0.0, 4.3, 15.3, 1.55, 1.5, 1.4],
        [0.0, 6.4, 14.4, 1.6, 1.6, 1.6],
        [0.2, 7.7, 12.4, 1.35, 1.35, 1.35],
        [0.8, 7.2, 10.2, 1.2, 1.2, 1.2],
        [1.4, 5.6, 8.6, 1.5, 1.5, 1.5],
        [1.2, 5.0, 6.6, 1.75, 1.75, 1.75],
    ];
    let body = loft::Loft::free(&col.iter().copied().map(|r| (vv(r[0], r[1], r[2]), r[3], r[4], r[5])).collect::<Vec<_>>(), 54);
    // the carried frame starts from an arbitrary roll: turn it so that 'up' is the back
    let body = body.roll(|i, last| if i < 30 { v(0.0, 0.25, 1.0) } else { last });
    f.add(&body, 0.0);
    let neck = loft::Loft::new(
        &[
            (vv(0.0, -2.2, 14.8), 1.9, 2.0, 2.5),
            (vv(0.0, -4.4, 16.0), 1.75, 1.7, 2.1),
            (vv(0.0, -5.9, 17.2), 1.55, 1.4, 1.7),
            (vv(-0.1, -7.0, 18.0), 1.35, 1.2, 1.4),
        ],
        v(0.0, 0.5, 1.0),
        24,
    );
    f.add(&neck, 0.9);
    // forelegs: its right one down on the tray, its left one raised to strike
    let (paw_r, paw_l) = (vv(-3.3, -7.6, 2.75), vv(3.7, -7.7, 9.8));
    let fore = Pair([
        [vv(-1.9, -3.0, 12.6), vv(-3.1, -0.9, 9.6), vv(-3.3, -5.9, 5.4)],
        [vv(1.9, -3.4, 13.0), vv(3.6, -2.6, 9.9), vv(3.8, -5.7, 11.0)],
    ]);
    for sx in [-1.0, 1.0] {
        let [sh, el, wr] = fore[sx];
        f.add(loft::muscle(vv(sx * 1.2, -0.9, 16.0), sh + v(sx * 0.25, 0.0, -0.3), 0.75, 1.35, 0.6), 0.35); // shoulder blade
        f.add(loft::muscle(sh + v(0.0, -0.6, 0.5), el, 0.95, 1.25, 0.72), 0.4);
        f.add(loft::muscle(vv(sx * 2.0, 0.0, 13.4), el + v(0.0, 0.4, 0.2), 0.75, 1.0, 0.6), 0.4); // triceps
        f.add(Sphere(vv(sx * 1.95, -0.3, 12.3), 1.0), 0.4); // fills the armpit
        f.add(Sphere(el + v(0.0, 0.35, 0.05), 0.72), 0.2);
        f.add(Cone(el, wr, 0.82, 0.62), 0.3);
        f.add(loft::muscle(el, el + (wr - el) * 0.7, 0.9, 1.02, 0.55), 0.25);
        f.add(Sphere(wr, 0.74), 0.15);
    }
    paw(cfg, &mut f, fore[-1.0][2], paw_r, v(-0.12, -1.0, -0.18), v(0.0, 0.0, 1.0), 0.86);
    paw(cfg, &mut f, fore[1.0][2], paw_l, v(0.12, -1.0, -0.45), v(0.0, -0.25, 1.0), 0.86);
    // hind legs that fade below the hock
    let mut hind = Pair([[V3::default(); 3]; 2]);
    for sx in [-1.0, 1.0] {
        let (hp, st, ho) = (vv(sx * 1.2, 4.9, 15.0), vv(sx * 2.9, 3.0, 11.9), vv(sx * 3.2, 6.6, 10.3));
        hind[sx] = [hp, st, ho];
        f.add(loft::muscle(hp, st + v(0.0, 0.3, 0.2), 1.15, 1.8, 0.66), 0.5);
        f.add(loft::muscle(hp + v(0.0, 1.0, -0.4), (st + ho) / 2.0 + v(0.0, 0.5, 0.3), 0.9, 1.0, 0.6), 0.4);
        f.add(Sphere(st, 0.9), 0.3);
        f.add(Cone(st, ho, 0.9, 0.62), 0.3);
        f.add(loft::muscle(st, st + (ho - st) * 0.7, 0.8, 0.95, 0.6), 0.25);
        f.add(Cone(st + (ho - st) * 0.5 + v(0.0, 0.5, 0.7), ho + v(0.0, 0.45, 0.4), 0.34, 0.36), 0.15);
        f.add(Sphere(ho, 0.68), 0.15);
        f.add(loft::muscle(body.surf(0.36, 38.0, sx, -0.1), body.surf(0.47, 38.0, sx, -0.1), 0.5, 0.55, 0.5), 0.3); // hip bone
        for j in 0..6 {
            // ribs
            let t0 = 0.125 + 0.036 * j as f64;
            let pts = (40..158)
                .step_by(13)
                .map(|a| body.surf(t0 + 0.018 * (a as f64).to_radians().cos(), a as f64, sx, 0.16))
                .collect::<Vec<_>>();
            f.sub(
                loft::cord(
                    &pts,
                    &(0..pts.len())
                        .map(|i| 0.08 + 0.23 * (PI * (i as f64 + 1.0) / (pts.len() as f64 + 1.0)).sin())
                        .collect::<Vec<_>>(),
                ),
                0.26,
            );
        }
        f.sub(Ellipsoid(body.surf(0.355, 100.0, sx, 0.4), v(0.7, 1.3, 1.3), M3::ID), 0.7); // hollow flank
    }
    for i in 0..13 {
        // knobs of the spine
        f.add(Sphere(body.surf(0.13 + 0.035 * i as f64, 0.0, 1.0, -0.02), 0.42), 0.14);
    }
    // short coat: fine streaks running back and down
    let hair = Noise3::new(0.42, seed);
    f.ripple(0.3, |p| cfg.pick(0.07, 0.05) * hair.at(v(p[0], 0.22 * (0.8 * p[1] - 0.6 * p[2]), 0.6 * p[1] + 0.8 * p[2])));
    // the coat
    let tuft = |rng: &mut Rng, f: &mut Field, mut o: V3, nrm: V3, flow: V3, ll: f64, w: f64, lift: f64, droop: f64| {
        let nrm = nrm.unit();
        for _ in 0..3 {
            // root it on the surface
            o = o - nrm * f.sample(o).clamp(-0.2, 0.7);
        }
        let flow = (flow - nrm * flow.dot(nrm)).unit();
        let d = (flow + nrm * lift + V3(std::array::from_fn(|_| rng.uniform(-0.1, 0.1)))).unit();
        let b = (flow - nrm * 0.12 + v(0.0, 0.0, -droop) + V3(std::array::from_fn(|_| rng.uniform(-0.12, 0.12)))).unit();
        f.add(
            wisp(
                cfg,
                o - nrm * 0.18,
                d,
                ll * rng.uniform(0.85, 1.15),
                w * rng.uniform(0.85, 1.15),
                d.cross(nrm),
                b,
                0.37,
                9,
                rng.uniform(0.04, 0.1) * rng.choice(&[-1.0, 1.0]),
                0.25,
            ),
            0.12,
        );
    };
    let on = |lf: &loft::Loft, t: f64, ang: f64, sx: f64| {
        let a = lf.surf(t, ang, sx, 0.0);
        (a, (lf.surf(t, ang, sx, 0.4) - a).unit(), lf.station(t).t)
    };
    for (i, t) in linspace(0.2, 0.95, 6).enumerate() {
        // ruff
        for sx in [-1.0, 1.0] {
            for j in 0..6 {
                let ang = 14.0 + (j as f64 + 0.5 * (i % 2) as f64) * 158.0 / 6.0;
                let (o, nr, tt) = on(&neck, t, ang, sx);
                tuft(
                    &mut rng,
                    &mut f,
                    o,
                    nr,
                    -tt + down * (0.3 + 0.6 * ang.to_radians().sin()),
                    2.2 + (if ang > 120.0 { 0.8 } else { 0.0 }),
                    0.62,
                    0.5,
                    0.35,
                );
            }
        }
    }
    for (t, a0, n) in [(0.05, 60.0, 4), (0.11, 110.0, 3)] {
        // brisket
        for sx in [-1.0, 1.0] {
            for ang in linspace(a0, 175.0, n) {
                let (o, nr, tt) = on(&body, t, ang, sx);
                tuft(&mut rng, &mut f, o, nr, tt + down * 0.8, 2.0, 0.6, 0.4, 0.35);
            }
        }
    }
    for (off, n) in [(0.0_f64, 13), (16.0, 12), (-16.0, 12)] {
        // hackles
        for t in linspace(0.08, 0.52, n).map(|ttt| ttt + (if off != 0.0 { 0.015 } else { 0.0 })).collect::<Vec<_>>() {
            let (o, nr, tt) = on(&body, t, off.abs(), if off >= 0.0 { 1.0 } else { -1.0 });
            tuft(&mut rng, &mut f, o, nr, tt, (2.7 - 2.0 * t) * (if off == 0.0 { 1.0 } else { 0.8 }), 0.5, 1.1, -0.1);
        }
    }
    for sx in [-1.0, 1.0] {
        let [hp, st, ho] = hind[sx];
        for i in 0..4 {
            // breeches
            for j in 0..2 {
                let o = hp + (ho - hp) * (0.2 + 0.18 * i as f64) + v(sx * (1.1 - 0.7 * j as f64), 1.1, 0.2);
                tuft(&mut rng, &mut f, o, v(sx * (0.8 - 0.5 * j as f64), 0.9, 0.0), v(0.0, 0.6, -1.0), 2.2, 0.55, 0.45, 0.35);
            }
        }
        for i in 0..3 {
            // thigh
            for j in 0..3 {
                let o = hp + (st - hp) * (0.05 + 0.3 * i as f64) + v(sx * 1.2, 1.0 - 0.85 * j as f64, 0.6 - 0.2 * j as f64);
                tuft(&mut rng, &mut f, o, v(sx * 1.0, -0.1 * j as f64, 0.15), v(0.0, 0.8, -0.8), 1.6, 0.5, 0.25, 0.35);
            }
        }
        let [sh, el, wr] = fore[sx];
        for i in 0..4 {
            // feathering of the forearm
            let o = el + (wr - el) * (0.2 * i as f64 - 0.05) + v(sx * 0.12 * (i % 2) as f64, 0.7, -0.1);
            tuft(&mut rng, &mut f, o, v(sx * 0.15, 0.8, -0.5), v(0.0, 0.6, -1.0), 1.9 - 0.2 * i as f64, 0.5, 0.45, 0.35);
        }
        for i in 0..2 {
            for j in 0..2 {
                let o = sh + (el - sh) * (0.15 + 0.35 * i as f64) + v(sx * 1.0, 0.7 - 1.0 * j as f64, 0.2);
                tuft(&mut rng, &mut f, o, v(sx * 1.0, 0.0, 0.1), v(0.0, 0.6, -1.0), 1.8, 0.55, 0.25, 0.35);
            }
        }
    }
    // smoke: ridges wound round the column, tongues rising off it, billows boiling over the lip
    let up = v(0.0, 0.0, 1.0);
    for k in 0..5 {
        let mut pts = Vec::new();
        for i in 0..16 {
            let t = 0.99 - 0.4 * i as f64 / 15.0;
            let loft::Station { c, u: uu, s: ss, r, .. } = body.station(t);
            let a = k as f64 * 0.4 * PI + 4.2 * i as f64 / 15.0;
            pts.push(c + (uu * a.cos() + ss * a.sin()) * r[0] * 0.86);
        }
        f.add(loft::cord(&pts, &linspace(0.6, PI - 0.1, 16).map(|ttt| 0.25 + 0.4 * ttt.sin()).collect::<Vec<_>>()), 0.13);
    }
    let lick = |f: &mut Field, o: V3, mut d: V3, mut bend: V3, ll: f64, w: f64, wob: f64| {
        let out = (o.zip(v(1.0, 1.0, 0.0), |a, b| a * b) + v(0.0, 0.001, 0.0)).unit();
        let end = o + (d.unit() * 0.55 + bend.unit() * 0.6) * ll;
        let over = end[0].hypot(end[1]) - (rr - 0.9);
        if over > 0.0 {
            (d, bend) = (d.unit() - out * over / ll * 0.8, bend.unit() - out * over / ll * 1.1);
        }
        f.add(wisp(cfg, o, d, ll, w, d.cross(out).unit(), bend, 0.42, 14, wob, 0.12), 0.2);
    };
    for i in 0..15 {
        // up the back of the column
        let t = 0.93 - 0.4 * i as f64 / 14.0;
        let loft::Station { c, t: tt, u: uu, s: ss, r } = body.station(t);
        let a = [-1.25_f64, 0.0, 1.25, -0.6, 0.65][i as usize % 5];
        let e = uu * a.cos() + ss * a.sin();
        lick(
            &mut f,
            c + e * r[0] * 0.75,
            (-tt + e * 0.55 + up * 0.4).unit(),
            up + e * 0.25,
            [4.4, 5.2, 4.0, 3.6, 4.8][i as usize % 5],
            0.95,
            0.12 * (-1.0_f64).powi(i),
        );
    }
    for sx in [-1.0, 1.0] {
        // the hind legs blow away below the hock
        let [_, _, ho] = hind[sx];
        for (j, [dx, dy, dz, ll]) in
            [[0.25, 0.7, -0.7, 4.6], [0.0, 0.9, -0.25, 4.6], [0.5, 0.5, -1.0, 3.6], [0.2, 0.9, 0.3, 3.8]].into_iter().enumerate()
        {
            let d = v(sx * dx, dy, dz).unit();
            lick(&mut f, ho - d * 0.35, d, v(sx * 0.25, 0.35, 0.9 - 0.25 * j as f64), ll, 0.8, 0.12 * (-1.0_f64).powi(j as i32));
        }
    }
    let jar = Jar::new(cfg, hh, seed);
    let lip = jar.c + v(0.0, 0.0, 8.2);
    for i in 0..16 {
        let deg = 24.0 + 22.5 * i as f64;
        let front = (deg - HOLE).to_radians().cos();
        let a = deg.to_radians();
        let o = v(a.sin(), -a.cos(), 0.0);
        let q = 0.62 + 0.28 * (i % 2) as f64 + 0.16 * rng.uniform(-1.0, 1.0);
        if front > 0.6 {
            // over the skull: only filling the mouth
            f.add(Sphere(lip + o * 1.7 + up * 0.1, 0.8 * q + 0.25), 0.12);
            continue;
        }
        f.add(Sphere(lip + o * 2.1 + up * 0.4, q + 0.3), 0.12);
        f.add(Sphere(lip + o * (3.1 + 0.25 * (i % 2) as f64) + up * (0.1 - 0.35 * (i % 2) as f64), q + 0.15), 0.12);
        let c = lip + o * 3.55 + up * (-0.85 - 0.5 * (i % 3) as f64);
        f.add(Sphere(c, q), 0.12);
        if i % 3 == 1 {
            // one runs on down the shoulder of the jar
            for [z, w] in [[5.9, 0.62], [5.1, 0.52], [4.45, 0.4]] {
                f.add(Sphere(jar.on(deg + 5.0 * (z - 5.0), z, 0.15).0, w), 0.15);
            }
        }
    }
    // the jar, the ash and the skull in it
    f.add(&jar, 0.0);
    let ash = Noise2::new(0.9, seed + 4);
    f.add(
        Func(
            |p: V3| {
                ((p[2] - jar.c[2] - 2.0 - 0.22 * ash.at(p[0], p[1])) * 0.8)
                    .max((p[0] - jar.c[0]).hypot(p[1] - jar.c[1]) - jar.r(p[2] - jar.c[2]) + 0.15)
            },
            jar.c - v(4.0, 4.0, 0.0),
            jar.c + v(4.0, 4.0, 2.3),
        ),
        0.0,
    );
    let ha = HOLE.to_radians();
    skull(
        cfg,
        &mut f,
        &Local {
            c: jar.c + v(ha.sin(), -ha.cos(), 0.0) * 1.35 + v(0.0, 0.0, 3.05),
            r: rot(0.0, 0.0, HOLE - 12.0) * rot(4.0, 7.0, 0.0),
            s: 1.0,
        },
    );
    // straw rope round the neck of the jar, snapped at the front, with zigzag paper streamers
    let mut ring = Vec::new();
    for i in 0..49 {
        let g = HOLE + 14.0 + (360.0 - 34.0) * i as f64 / 48.0;
        ring.push(jar.on(g, 6.65, 0.38).0);
    }
    let end0 = vec![jar.on(HOLE + 10.0, 6.2, 0.6).0];
    let end1 = vec![jar.on(HOLE - 24.0, 6.0, 0.55).0, jar.on(HOLE - 30.0, 5.2, 0.6).0];
    let path = loft::curve(&[end0, ring, end1].concat(), 190);
    let (line, turn) = (gradient(&path), arclen(&path));
    for k in 0..2 {
        let mut q = Vec::new();
        for i in (0..path.len()).step_by(2) {
            let t = line[i].unit();
            let a = v(0.1, 0.1, 1.0).unit().perp(t);
            let ph = turn[i] * 2.0 * PI / 2.3 + k as f64 * PI;
            q.push(path[i] + (a * ph.cos() + t.cross(a) * ph.sin()) * 0.32);
        }
        f.add(loft::cord(&q, &vec![cfg.pick(0.4, 0.5); q.len()]), 0.03);
    }
    for g in [-48.0_f64, 76.0, 124.0, 178.0, 232.0] {
        // shide
        let th = cfg.pick(0.36, 0.48);
        let s = v(g.to_radians().cos(), g.to_radians().sin(), 0.0);
        let mut z = 6.2;
        for i in 0..3 {
            let (p0, _) = jar.on(g, z, 0.32);
            let (p1, _) = jar.on(g, z - 1.2, 0.32);
            let u = (p0 - p1).unit();
            let o = s * (if i % 2 == 1 { 0.42 } else { -0.42 });
            let nn = s.cross(u).unit();
            f.add(Cuboid((p0 + p1) / 2.0 + o, v(0.62, th, 0.72), 0.08, M3([s, nn, s.cross(nn)])), 0.02);
            z -= 1.15;
        }
    }
    // floorboards
    let (grain, gn) = (Noise2::new(0.45, seed + 7), Noise2::new(3.0, seed + 8));
    let (pw, gp) = (3.1, cfg.pick(0.14, 0.2));
    let boards = |p: V3| {
        let i = ((p[0] + 1.1) / pw).floor();
        let u = p[0] + 1.1 - i * pw;
        let gap = u.min(pw - u);
        let joint = (modulo(p[1] + 5.3 * i + 40.0, 13.0) - 6.5).abs();
        let top =
            FLOOR + 0.06 * grain.at(p[0] * 2.0 + 0.5 * gn.at(p[0], p[1] * 0.5), p[1] * 0.16 + 3.0 * i) + 0.05 * (5.1 * i).sin();
        let top = top - 0.34 * (-(gap / gp).powi(2)).exp() - 0.34 * (-(joint / gp).powi(2)).exp();
        let nail = (u - 0.7).abs().min((u - pw + 0.7).abs()).hypot(joint - 0.75);
        let top = top + 0.16 * smoothstep(0.34, 0.2, nail);
        let w = smoothstep(r_top - 0.05, r_top - 0.75, p[0].hypot(p[1]));
        (p[2] - hh - (top * w - 0.2 * (1.0 - w))) * 0.8
    };
    f.add(Func(boards, v(-r_top, -r_top, hh - 0.6), v(r_top, r_top, hh + 1.0)), 0.03);
    // the offering tray under the paw, split across, one half kicked up
    let tc = vv(-4.2, -6.9, FLOOR);
    for [yaw, tilt, y0, y1, dx] in [[18.0, 0.0, -1.95, 0.35, 0.0], [26.0, 13.0, 0.55, 2.3, -0.25]] {
        let ll = Local { c: tc + v(dx, 0.0, 0.0), r: rot(0.0, 0.0, yaw) * rot(tilt, 0.0, 0.0), s: 1.0 };
        let (ym, yh) = ((y0 + y1) / 2.0, (y1 - y0) / 2.0);
        f.add(ll.cuboid(v(0.0, ym, 1.55), v(2.3, yh, cfg.pick(0.32, 0.5)), 0.06, M3::ID), 0.02);
        f.add(ll.cuboid(v(0.0, ym, 0.7), v(1.55, yh * 0.78, 0.75), 0.06, M3::ID), 0.02);
        // the round hole in the stand
        f.sub(ll.ell(v(0.0, if y0 < 0.0 { y0 } else { y1 }, 0.75), v(0.62, 0.5, 0.42), M3::ID), 0.03);
        for sx in [-1.0, 1.0] {
            f.add(ll.cuboid(v(sx * 2.15, ym, 2.0), v(cfg.pick(0.3, 0.48), yh, 0.42), 0.06, M3::ID), 0.02);
        }
        f.add(
            ll.cuboid(v(0.0, if y0 < 0.0 { y0 + 0.2 } else { y1 - 0.2 }, 2.0), v(2.3, cfg.pick(0.3, 0.48), 0.42), 0.06, M3::ID),
            0.02,
        );
        for i in 0..6 {
            // splintered edge
            let x = -1.9 + 0.76 * i as f64;
            let y = if y0 < 0.0 { y1 } else { y0 };
            let s = if y0 < 0.0 { 1.0 } else { -1.0 };
            f.add(
                ll.cone(
                    v(x, y - 0.3 * s, 1.55),
                    v(x + 0.1, y + s * (0.35 + 0.35 * (i * 7 % 3) as f64), 1.6),
                    cfg.pick(0.32, 0.5),
                    cfg.pick(0.27, 0.48),
                ),
                0.04,
            );
        }
    }
    // grilled fish thrown off it
    let ll = Local { c: vv(1.3, -9.1, FLOOR + 0.55), r: rot(0.0, 0.0, 64.0) * rot(0.0, 0.0, 0.0), s: 1.0 };
    f.add(
        loft::Loft::new(
            &[
                (v(0.0, -2.1, 0.0), 0.4, 0.42),
                (v(0.1, -1.2, 0.0), 0.55, 0.85),
                (v(0.15, 0.0, 0.0), 0.55, 0.95),
                (v(0.05, 1.2, 0.0), 0.5, 0.6),
                (v(-0.1, 1.9, 0.0), 0.4, 0.42),
            ]
            .into_iter()
            .map(|(q, a, b)| (ll.p(q), a, b, b))
            .collect::<Vec<_>>(),
            ll.r.0[0],
            20,
        ),
        0.05,
    );
    for s in [-1.0, 1.0] {
        f.add(ll.cone(v(-0.1, 1.8, 0.0), v(s * 0.8 - 0.1, 2.75, 0.05), 0.36, cfg.pick(0.32, 0.48)), 0.08);
    }
    f.add(ll.cone(v(0.7, -0.4, 0.0), v(1.15, 0.6, 0.0), 0.34, cfg.pick(0.32, 0.48)), 0.1);
    // gill
    f.sub(
        loft::cord(
            &[v(0.65, -1.0, 0.55), v(0.05, -0.75, 0.62), v(-0.6, -1.0, 0.5)].into_iter().map(|q| ll.p(q)).collect::<Vec<_>>(),
            &vec![0.13; 3],
        ),
        0.03,
    );
    f.add(ll.sphere(v(0.25, -1.55, 0.42), 0.21), 0.02);
    for y in [0.0, 0.55, 1.05] {
        // scored skin
        f.sub(ll.cone(v(0.65, y, 0.5), v(-0.4, y - 0.35, 0.58), 0.12, 0.12), 0.03);
    }
    // rice bowl on its side, rice spilling out
    // local z = axis of the bowl
    let ll = Local { c: vv(5.7, -6.5, FLOOR + 1.35), r: rot(0.0, 0.0, 25.0) * rot(78.0, 0.0, 0.0), s: 1.0 };
    let wl = cfg.pick(0.6, 1.05);
    let bowl = |p: V3| {
        let d = v(p[0] - ll.c[0], p[1] - ll.c[1], p[2] - ll.c[2]);
        let V3([x, y, z]) = ll.r.inv(d);
        let r = x.hypot(y);
        let s = (r.powi(2) + (z - 0.9).powi(2)).sqrt();
        let sh = (s - 1.95).max(1.95 - wl - s).max(z - 0.75);
        let foot = ((r - 0.7).abs() - 0.3).max((z + 1.15).abs() - 0.32);
        sh.min(foot)
    };
    f.add(Func(bowl, ll.c - V3::splat(2.6), ll.c + V3::splat(2.6)), 0.03);
    let rn = Noise3::new(0.42, seed + 11);
    let c = ll.p(v(0.0, 0.0, 0.8));
    for (q, r) in [(c + v(0.0, 0.0, -0.35), 1.1), (c + v(0.2, -0.85, -0.85), 0.95), (c + v(-0.5, -1.2, -1.0), 0.75)] {
        f.add(
            Func(
                |p: V3| {
                    let d = (p - q).zip(v(1.0, 1.0, 1.25), |a, b| a * b);
                    (d.len() - r - 0.16 * rn.at(p)) * 0.75
                },
                q - V3::splat(r + 0.3),
                q + V3::splat(r + 0.3),
            ),
            0.08,
        );
    }
    // rice balls with their strip of seaweed
    for (x, y, yaw) in [(8.6, -3.3, 40.0), (-0.9, -5.4, -35.0)] {
        let mm = rot(0.0, 0.0, yaw);
        let c = vv(x, y, FLOOR + 0.5);
        let oni = |p: V3| {
            let (a, b) = (
                mm.0[0][0] * (p[0] - c[0]) + mm.0[0][1] * (p[1] - c[1]),
                mm.0[1][0] * (p[0] - c[0]) + mm.0[1][1] * (p[1] - c[1]),
            );
            let tri = (b.max(0.866 * a.abs() - 0.5 * b) - 0.42).max(0.0) - 0.35;
            let tri = tri.max((p[2] - c[2]).abs() - 0.55);
            let nori = (a.abs() - 0.42).max((b - 0.45).abs() - 0.5).max((p[2] - c[2]).abs() - 0.68);
            (tri + 0.08 * rn.at(p)).min(nori) * 0.85
        };
        f.add(Func(oni, c - V3::splat(1.6), c + V3::splat(1.6)), 0.04);
    }
    // talisman torn off the jar, lettered with the name
    let p = [
        vv(9.8, 3.8, FLOOR + 1.5),
        vv(9.7, 3.1, FLOOR + 0.8),
        vv(9.0, 1.9, FLOOR + 0.3),
        vv(7.9, 0.5, FLOOR + 0.25),
        vv(6.6, -0.9, FLOOR + 0.25),
    ];
    paper(cfg, &mut f, &p, v(1.4, -1.25, 0.0).unit(), 1.15, &[(0.47, INU), (0.8, KAMI)], 1.55);
    // potsherds, curved like the wall they came from
    for (x, y, r, tilt, yaw, upp) in [
        (3.6, -2.7, 1.45, [14.0, 8.0], 20.0, 0.35),
        (6.0, -3.4, 1.0, [-12.0, 16.0], 75.0, 0.35),
        (1.0, -2.6, 0.95, [10.0, -14.0], 130.0, 0.3),
        (-4.6, 0.2, 1.2, [-10.0, 14.0], 200.0, 0.3),
        (-7.6, 1.6, 1.0, [16.0, 6.0], 280.0, 0.3),
        (-6.8, 5.6, 1.25, [8.0, -12.0], 330.0, 0.3),
        (-9.2, -1.6, 0.9, [-8.0, -14.0], 50.0, 0.3),
        (-3.2, 9.6, 1.0, [12.0, 8.0], 100.0, 0.3),
        (7.4, 7.6, 0.9, [8.0, 8.0], 10.0, 0.3),
    ] {
        let mm = rot(0.0, 0.0, yaw) * rot(tilt[0], tilt[1], 0.0);
        let c = vv(x, y, FLOOR + upp);
        let mut an: Vec<f64> = (0..5).map(|i| rng.uniform(-0.3, 0.3) + i as f64 * 2.0 * PI / 5.0).collect();
        an.sort_by(f64::total_cmp);
        let ds = rng.uniforms(0.62, 1.0, 5).into_iter().map(|q| q * r).collect::<Vec<_>>();
        let th = cfg.pick(0.4, 0.52);
        let sherd = |p: V3| {
            let d = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
            let V3([a, b, w]) = mm.inv(d);
            let mut sh = ((a.powi(2) + b.powi(2) + (w + 4.0).powi(2)).sqrt() - 4.1).abs() - th;
            for (q, s) in an.iter().copied().zip(ds.iter().copied()) {
                sh = sh.max(a * q.cos() + b * q.sin() - s);
            }
            sh
        };
        f.add(Func(sherd, c - V3::splat(r * 1.7 + 0.4), c + V3::splat(r * 1.7 + 0.4)), 0.02);
    }
    // the head, on this grid and once more on a finer one
    let hl = Local { c: vv(-0.15, -6.9, 18.6), r: rot(0.0, 0.0, -13.0) * rot(17.0, 0.0, 0.0) * rot(0.0, -7.0, 0.0), s: 0.63 };
    let face = |g: &mut Field| {
        let mut st = Rng::new(seed + 9);
        head(cfg, g, &hl);
        for sx in [-1.0, 1.0] {
            // cheek tufts
            for j in 0..6 {
                let o = hl.p(v(sx * (1.95 - 0.08 * j as f64), 0.6 - 0.35 * (j % 2) as f64, 0.7 - 0.55 * j as f64));
                let d = hl.r * v(sx * 0.7, 0.9, -0.2 - 0.1 * j as f64);
                g.add(
                    wisp(
                        cfg,
                        o,
                        d,
                        2.1 * st.uniform(0.8, 1.2),
                        0.5,
                        hl.r * v(0.0, 0.3, 1.0),
                        hl.r * v(sx * 0.2, 1.0, -0.5),
                        0.31,
                        9,
                        0.1,
                        0.23,
                    ),
                    0.09,
                );
            }
        }
        for x in [-0.7, 0.0, 0.7] {
            g.add(
                wisp(
                    cfg,
                    hl.p(v(x, -0.2, 1.7)),
                    hl.r * v(0.1 * x, 0.8, 0.7),
                    2.2,
                    0.5,
                    hl.r * v(1.0, 0.0, 0.0),
                    hl.r * v(0.1 * x, 1.0, -0.05),
                    0.31,
                    9,
                    0.1,
                    0.23,
                ),
                0.09,
            );
        }
    };
    let (lo, hi) = (v(-2.6, -10.2, -8.0), v(2.6, -0.5, 2.6)); // the box (head frame) taken from the fine grid
    let cor = (0..8).map(|i| {
        hl.p(V3([4, 2, 1].map(|b| if i & b == 0 { lo } else { hi }).into_iter().enumerate().fold([0.0; 3], |mut c, (k, e)| {
            c[k] = e[k];
            c
        })))
    });
    let mut g = Field::new(
        cor.clone().reduce(V3::min).unwrap() - V3::splat(0.4),
        cor.reduce(V3::max).unwrap() + V3::splat(0.4),
        cfg.vox(0.075),
    );
    let mut near = f.like();
    near.d.iter_mut().zip(&f.d).for_each(|(a, b)| *a = b.min(5.0));
    g.map(|p, _| near.sample(p));
    face(&mut f);
    face(&mut g);
    for (q, grow) in [(&mut f, 0.1), (&mut g, 0.055)] {
        if cfg.fdm {
            q.map(|_, d| d - 0.04);
        }
        thicken(q, cfg.pick(0.3, 0.49), cfg.pick(grow, 0.13));
    }
    f.map(|p, d| {
        let r = p[0].hypot(p[1]);
        let rim = if p[2] < hh + 1.2 { r - (r_top - 0.1) } else { -9.0 };
        d.max((hh - 0.55 - p[2]).max(rim)).max(r - (rr - 0.15))
    });
    for q in [&mut f, &mut g] {
        // fill the air pockets left where locks and muscles overlap
        q.fill_voids();
        q.map(|_, d| if d.abs() < 1e-4 { 1e-4 } else { d }); // a corner exactly on the surface can make the mesh non-manifold
    }
    let head_top = hl.p(v(0.0, -0.2, 2.0))[2] - hh;
    let cut = |e: f64| {
        let [x, y, z] = ((hi - lo) * hl.s + V3::splat(2.0 * e)).0;
        let ([a, b, c], o) = (hl.r.0, hl.p((lo + hi) / 2.0));
        Manifold::cube(x, y, z, true).transform(&[a.0, b.0, c.0, o.0].concat().try_into().unwrap())
    };
    let m = f.to_solid()?.difference(&cut(-0.03)).union(&g.to_solid()?.intersection(&cut(0.0)));
    figure(bevel_base(diam, cfg).union(&largest(m)), &[("head_top", head_top)])
}
