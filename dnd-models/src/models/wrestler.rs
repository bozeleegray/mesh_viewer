//! Wrestler (#1846), Medium NPC, 25 mm base: a steppe champion dancing the eagle dance after his win.
use crate::Built;
use crate::Cfg;
use crate::Manifold;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::frame;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::biped;
use crate::kits::common;
use crate::kits::human;
use crate::kits::human::Pchip;
use crate::kits::parts;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::sculpt;
use crate::kits::townsfolk;
use crate::kits::undead;
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::add;
use crate::sdf::smax;
use crate::sdf::sub;
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
static T: LazyLock<Local> = LazyLock::new(|| Local { c: at(-0.9, 1.0, 10.6), r: rot(-7.0, -9.0, 6.0), s: 1.0 });
const HEAD_R: M3 = M3([
    v(0.9646020585144796, 0.25846434259635337, 0.052335956242943835),
    v(-0.2604256416373506, 0.9648646777681185, 0.034851668155187324),
    v(-0.0414892020579176, -0.04724761583043018, 0.9980211966240684),
]);
const HEAD_C: V3 = v(-2.7984467712308, 1.6091056385620122, 25.9579147133822);
const HS: f64 = 1.08;
const TORSO: [[f64; 4]; 8] = [
    [-2.3, 2.6, 2.3, 0.2],
    [-0.5, 3.15, 2.7, 0.1],
    [1.6, 3.35, 3.0, -0.35],
    [3.4, 3.4, 3.0, -0.45],
    [5.4, 3.5, 2.6, -0.15],
    [7.3, 3.6, 2.25, 0.1],
    [8.7, 2.5, 1.8, 0.25],
    [9.7, 1.6, 1.5, 0.15],
];
const LEGS: Pair<(V3, V3, V3, M3)> = Pair([
    (
        v(-2.4706111734329226, 0.7981599235709523, 13.247785254240007),
        v(-2.9, -0.7, 9.5),
        v(-2.2, 1.1, 5.300000000000001),
        M3([v(0.9271838545667874, -0.374606593415912, 0.0), v(0.374606593415912, 0.9271838545667874, 0.0), v(0.0, 0.0, 1.0)]),
    ),
    (
        v(0.7953088157164031, 0.8787801246177558, 14.102049269435568),
        v(2.9, -5.0, 15.2),
        v(2.5, -5.0, 10.100000000000001),
        M3([
            v(0.9945218953682733, 0.10452846326765347, 0.0),
            v(-0.10142352118280164, 0.9649803447637393, -0.24192189559966773),
            v(-0.025287723977830967, 0.2405966221428671, 0.9702957262759965),
        ]),
    ),
]);
const HANDS: Pair<V3> = Pair([v(-9.2, -0.6, 28.2), v(9.3, -2.2, 23.8)]);
const FWD: Pair<V3> = Pair([v(-0.42, -0.1, 0.9), v(0.62, -0.3, 0.45)]);
static RH: LazyLock<Local> = LazyLock::new(|| Local { c: at(7.3, -5.0, 6.3), r: rot(-6.0, 5.0, -6.0), s: 1.08 });
const SPINE: [V3; 5] = [v(3.9, 8.0, 5.4), v(6.2, 5.9, 5.9), v(7.4, 3.0, 6.1), v(7.7, 0.0, 6.1), v(7.4, -2.4, 6.300000000000001)];
const POST: V3 = v(-7.4, 5.4, 3.2);
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    arms: Pair<(V3, V3, V3)>,
    crown: f64,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Torso in the frame T. grow offsets it; jacket=True keeps only the back, flanks and shoulders of it.
struct Torso {
    g: f64,
    jacket: bool,
    f: Vec<Pchip>,
    lo: V3,
    hi: V3,
}

impl Torso {
    fn new(grow: f64, jacket: bool) -> Torso {
        let f_ = (1..4)
            .map(|i| Pchip::new(TORSO.iter().map(|r| r[0]).collect::<Vec<_>>(), TORSO.iter().map(|r| r[i]).collect::<Vec<_>>()))
            .collect::<Vec<_>>();
        Torso { g: grow, jacket, f: f_, lo: T.p(v(0.0, 0.0, 3.7)) - V3::splat(8.0), hi: T.p(v(0.0, 0.0, 3.7)) + V3::splat(8.0) }
    }
}

impl Prim for Torso {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let d = [p[0], p[1], p[2]].into_iter().zip(T.c.0.into_iter()).into_iter().map(|(a, c)| a - c).collect::<Vec<_>>();
        let [x, y, z0]: [f64; 3] = std::array::from_fn(|i| T.r.0[i][0] * d[0] + T.r.0[i][1] * d[1] + T.r.0[i][2] * d[2]);
        let z = z0.clamp(TORSO[0][0], TORSO[TORSO.len() - 1][0]);
        let [rx, ry, cy]: [f64; 3] = std::array::from_fn(|i| {
            let p2 = &self.f[i];
            p2.at(z)
        });
        let yy = y - cy;
        let (th, r) = (x.atan2(-yy), (x * x + yy * yy).sqrt());
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        if !self.jacket {
            return smax(0.85 * (r - rc - self.g), (TORSO[0][0] - z0).max(z0 - TORSO[TORSO.len() - 1][0]), 0.2);
        }
        let edge = 1.9 + 0.17 * (z0 - 8.5).abs().powf(1.15); // half-width of the open front, wider toward the hem
        let front = if y < 0.4 { edge - x.abs() } else { -5.0 };
        let hem = 3.2 + 0.12 * (6.0 * th).sin() - z0;
        smax(smax(0.85 * (r - rc - self.g), hem.max(z0 - 9.0), 0.15), front, 0.15)
    }
}

/// Flat strip through points: half-widths along the vectors at the points, half-thickness t.
struct Ribbon {
    q: Vec<V3>,
    s: Vec<V3>,
    w: Vec<f64>,
    t: f64,
}

impl Ribbon {
    fn new(q: &[V3], s: &[V3], w: &[f64], t: f64) -> Ribbon {
        let s = common::gradient(q).into_iter().zip(s).map(|(d, s)| (*s - d.unit() * s.dot(d.unit())).unit()).collect();
        Ribbon { q: q.to_vec(), s, w: w.to_vec(), t }
    }
}

impl Prim for Ribbon {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.w.iter().copied().fold(0.0, f64::max) + self.t);
        let (lo, hi) = self.q.iter().fold((self.q[0], self.q[0]), |(lo, hi), q| (lo.zip(*q, f64::min), hi.zip(*q, f64::max)));
        (lo - m, hi + m)
    }
    fn at(&self, p: V3) -> f64 {
        let mut best = f64::INFINITY;
        for i in 0..self.q.len() - 1 {
            let e = self.q[i + 1] - self.q[i];
            let d = p - self.q[i];
            let u = (d.dot(e) / e.dot(e)).clamp(0.0, 1.0);
            let d = d - e * u;
            let w = d.dot(self.s[i] + (self.s[i + 1] - self.s[i]) * u);
            let rest = (d.dot(d) - w * w).max(0.0);
            let q = (w.abs() - (self.w[i] + (self.w[i + 1] - self.w[i]) * u) + self.t).max(0.0);
            best = best.min((q * q + rest).sqrt() - self.t);
        }
        best
    }
}

fn on_torso(f: &Field, deg: f64, z: f64) -> Result<(V3, V3)> {
    let a = deg.to_radians();
    let q = f.surface_point(T.p(v(0.0, 0.0, z)), T.r * v(a.sin(), -a.cos(), 0.0), 5.6).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

/// Bare, heavy thighs; tall boots with upturned toes.
fn legs(cfg: &Cfg, f: &mut Field) -> Result<()> {
    for (sx, (hip, knee, ankle, rr)) in LEGS.0.into_iter().zip([-1.0, 1.0]).map(|(a, s)| (s, a)) {
        let l = Local { c: ankle, r: rr, s: 1.0 }; // boot frame: ankle at the origin, sole at z = -2.1, toe along -y
        let (th, sh) = ((knee - hip).unit(), (ankle - knee).unit());
        let fr = -((hip - knee).unit() + (ankle - knee).unit()).unit(); // front of the knee
        let ft = (fr - th * fr.dot(th)).unit();
        let out = ft.cross(th).unit() * (if ft.cross(th)[0] * sx > 0.0 { 1.0 } else { -1.0 });
        let lt = (knee - hip).len();
        let ln = (ankle - knee).len();
        let ee = |q: V3, r: V3, d: V3| Ellipsoid(q, r, place::frame(d, ft));
        f.add(
            Union(
                vec![
                    Box::new(Cone(hip, knee, 2.15, 1.35)),
                    Box::new(ee(hip + th * lt * 0.42 + ft * 0.45 + out * 0.45, v(1.5, 1.4, 2.5), th)),
                    Box::new(ee(hip + th * lt * 0.5 - ft * 0.6, v(1.5, 1.35, 2.3), th)),
                    Box::new(ee(hip + th * lt * 0.72 + ft * 0.5 - out * 0.75, v(0.85, 0.85, 1.15), th)),
                    Box::new(Ellipsoid(knee + fr * 0.2, v(1.42, 1.42, 1.42), M3::ID)),
                    Box::new(Cone(knee, knee + sh * ln * 0.4, 1.35, 1.4)),
                ],
                0.35,
            ),
            0.5,
        );
        f.add(Ellipsoid(knee + fr * 1.15, v(0.78, 0.78, 0.78), M3::ID), 0.35); // kneecap
        // boot: shaft with a stiff rolled top, calf, foot, thick felt sole, toe turned up to a point
        let top = knee + sh * ln * 0.36;
        f.add(
            Union(
                vec![
                    Box::new(Cone(top, l.p(v(0.0, 0.05, -0.6)), 1.55, 1.2)),
                    Box::new(Ellipsoid(top + sh * 0.9 - fr * 0.35, v(1.55, 1.55, 1.7), M3::ID)),
                    Box::new(l.ball(v(0.0, -1.1, -1.1), v(1.18, 1.9, 0.98))),
                    Box::new(l.ball(v(0.0, 0.45, -1.15), v(1.05, 1.08, 0.98))),
                ],
                0.4,
            ),
            0.06,
        );
        f.add(sculpt::disc(top - sh * 0.3, top + sh * 0.5, 1.88, 1.8, 0.2), 0.05);
        let qq = undead::spline(
            &[l.p(v(0.0, -1.6, -1.25)), l.p(v(0.0, -2.75, -1.15)), l.p(v(0.0, -3.55, -0.55)), l.p(v(0.0, -3.75, 0.3))],
            5,
        );
        f.add(
            Tube::new(
                &qq,
                &linspace(0.0, 1.0, qq.len())
                    .map(|t| interp(t, &[0.0, 0.45, 1.0], &[0.95, 0.75, cfg.r_feature(0.33)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.2,
        );
        let e = cfg.pick(0.32, 0.45);
        f.add(
            Union(
                [(-2.5, 0.98), (-2.1, 1.16), (-1.6, 1.25), (-1.0, 1.18), (-0.4, 1.1), (0.2, 1.1), (0.55, 1.1)]
                    .into_iter()
                    .map(|(y, q)| {
                        Box::new(sculpt::disc(l.p(v(0.0, y, -1.88 - e)), l.p(v(0.0, y, -1.88 + e)), q, q, 0.12)) as Box<dyn Prim>
                    })
                    .collect::<Vec<_>>(),
                0.15,
            ),
            0.05,
        );
        let u = fr.cross(sh).unit();
        let m = (fr - sh * fr.dot(sh)).unit();
        for (t0, rr2) in [(-0.4, 0.3), (-1.0, 0.27), (-1.6, 0.24)] {
            // creases over the instep
            let aa = linspace(-1.3, 1.3, 11).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &aa.iter().copied().map(|a| ankle + sh * (t0 + 0.2 * a * a)).collect::<Vec<_>>(),
                &aa.iter().copied().map(|a| m * a.cos() + u * a.sin()).collect::<Vec<_>>(),
                rr2,
                rr2 * 0.6,
                0.18,
                true,
                0.0,
                2.8,
                1.6,
            );
        }
        if !cfg.fdm {
            // applique scroll on the outside of the shaft and a seam up the front
            let c = (top + sh * 0.5 + ankle) / 2.0 + sh * 0.1;
            for g in [-1.0, 1.0] {
                let o = (u * g).unit();
                let mut pts: Vec<V3> = Vec::new();
                for a in linspace(0.0, 1.55 * PI, 14) {
                    let r = 0.85 - 0.11 * a;
                    pts.extend(f.surface_point(c + sh * (r * a.cos()), (o + m * (0.62 * r * a.sin())).unit(), 3.0));
                }
                if pts.len() > 3 {
                    f.add(Tube::new(&pts, &vec![0.2; pts.len()], false), 0.05);
                }
            }
            let pts = linspace(0.2, 0.85, 8).filter_map(|s| f.surface_point(top + (ankle - top) * s, m, 3.0)).collect::<Vec<_>>();
            f.add(Tube::new(&pts, &vec![0.2; pts.len()], false), 0.05);
        }
    }
    Ok(())
}

fn clothes(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let fd = cfg.fdm;
    f.add(Torso::new(0.0, false), 0.5);
    for sx in [-1.0, 1.0] {
        // heavy chest over the belly
        f.add(Ellipsoid(T.p(v(sx * 1.55, -1.75, 6.25)), v(1.75, 0.95, 1.2), T.r), 0.3);
        if !fd {
            f.add(Sphere(T.p(v(sx * 1.85, -2.68, 5.85)), 0.17), 0.06);
        }
    }
    f.add(Ellipsoid(T.p(v(0.0, -1.35, 2.9)), v(2.6, 2.25, 2.2), T.r), 0.5);
    f.sub(Cone(T.p(v(0.0, -2.95, 7.2)), T.p(v(0.0, -2.9, 5.6)), 0.22, 0.22), 0.2);
    let (q, n) = on_torso(f, 0.0, 3.35)?;
    f.sub(Sphere(q + n * 0.02, 0.24), 0.12); // navel
    // collarbones
    for sx in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &[T.p(v(sx * 0.4, -1.75, 8.1)), T.p(v(sx * 1.6, -1.75, 8.35)), T.p(v(sx * 2.7, -1.2, 8.3))],
                &vec![0.28; 3],
                false,
            ),
            0.25,
        );
    }
    // briefs: a band round the hips cut high over the thighs
    for a in linspace(-32.0, 32.0, 7) {
        let Ok((q, n)) = on_torso(f, a, -1.0) else { continue };
        f.add(Ellipsoid(q - n * 0.35, v(0.8, 0.7, 1.25), T.r), 0.3);
    }
    f.add(Ellipsoid(T.p(v(0.0, -1.0, -2.1)), v(1.3, 1.35, 1.1), T.r), 0.5);
    for sx in [-1.0, 1.0] {
        // seat and the cut of the leg
        f.add(Ellipsoid(T.p(v(sx * 1.35, 1.7, -0.9)), v(1.6, 1.35, 1.6), T.r), 0.35);
        let (hip, knee, ..) = LEGS[sx];
        let d = ((knee - hip).unit() + T.r.0[0] * (0.25 * sx)).unit();
        let (u, w, _) = frame(d, UP);
        let c = hip + d * 1.15;
        let mut ring: Vec<V3> = Vec::new();
        for a in linspace(0.0, 2.0 * PI, 31) {
            let Some(q) = f.surface_point(c, u * a.cos() + w * a.sin(), 4.2) else { continue };
            let V3([x, _, z]) = T.r.inv(q - T.c);
            if z < -1.2 || x * sx > 0.6 && (sx > 0.0 || z < -0.2) {
                // not on the pelvis below the belt
                ring.push(q);
            }
        }
        for (a, b) in ring[..ring.len() - 1].iter().copied().zip(ring[1..].iter().copied()) {
            if (b - a).len() < 1.5 {
                f.add(Cone(a, b, cfg.pick(0.3, 0.42), cfg.pick(0.3, 0.42)), 0.06);
            }
        }
    }
    // jacket: back, flanks and shoulders
    f.add(Torso::new(cfg.pick(0.42, 0.58), true), 0.03);
    for sx in [-1.0, 1.0] {
        // piping along the open edge
        let mut pts: Vec<V3> = Vec::new();
        for z in linspace(3.5, 8.6, 13) {
            let x = sx * (2.05 + 0.17 * (z - 8.5).abs().powf(1.15));
            let Some(q) = f.surface_point(T.p(v(x, 0.6, z)), -T.r.0[1], 5.0) else { continue };
            pts.push(q);
        }
        f.add(Tube::new(&pts, &vec![cfg.pick(0.27, 0.42); pts.len()], false), 0.06);
    }
    // cord tied across the belly, holding the jacket
    let pts =
        linspace(-78.0, 78.0, 23).filter_map(|a| on_torso(f, a, 4.35 - 0.3 * a.to_radians().cos()).ok()).collect::<Vec<_>>();
    let cc = pts.iter().copied().map(|(q, n)| q + n * 0.12).collect::<Vec<_>>();
    let r = cfg.pick(0.3, 0.5);
    f.add(Tube::new(&cc, &vec![r; cc.len()], false), 0.05);
    if !fd {
        f.apply_ops(&parts::rope(&cc, 0.34));
    }
    let (q, n) = on_torso(f, 0.0, 4.05)?;
    f.add(Ellipsoid(q, v(0.62, 0.5, 0.52), T.r), 0.06);
    for (sx, l) in (if !fd { vec![(-1.0, 1.1), (1.0, 1.35)] } else { vec![] }).into_iter() {
        let Some(e) = f.surface_point(T.p(v(sx * 0.75, 0.0, 4.05 - l)), -T.r.0[1], 6.0) else { continue };
        f.add(Tube::new(&[q, e + n * 0.1], &[r, r], false), 0.05);
        f.add(Sphere(e + n * 0.05, r * 1.4), 0.05);
    }
    // stitched panel seam and drape across the back
    townsfolk::fold_path(
        f,
        &linspace(3.7, 8.0, 14).map(|z| T.p(v(0.0, 0.0, z))).collect::<Vec<_>>(),
        &vec![T.r.0[1]; 14],
        0.17,
        0.17,
        0.08,
        true,
        0.0,
        5.0,
        1.6,
    );
    for sx in [-1.0, 1.0] {
        for (x0, x1, z0, z1) in [(2.9, 1.0, 7.4, 4.9), (3.0, 1.6, 6.4, 3.9)] {
            townsfolk::fold_path(
                f,
                &linspace(0.0, 1.0, 10).map(|u| T.p(v(0.0, 0.0, z0 + (z1 - z0) * u))).collect::<Vec<_>>(),
                &linspace(0.0, 1.0, 10).map(|u| T.r * v(sx * (x0 + (x1 - x0) * u), 2.4, 0.0).unit()).collect::<Vec<_>>(),
                0.36,
                0.15,
                0.2,
                true,
                0.0,
                5.5,
                1.6,
            );
        }
    }
    // prize belt: broad strap, square plaques, a great round boss in front
    let mut b0 = Field::new(T.c - V3::splat(9.0), T.c + V3::splat(9.0), 0.2); // the bare torso, so that the belt does not climb the raised thigh
    b0.add(Torso::new(0.12, false), 0.0);
    b0.add(Ellipsoid(T.p(v(0.0, -1.35, 2.9)), v(2.6, 2.25, 2.2), T.r), 0.5);
    let pts = linspace(0.0, 360.0, 33).filter_map(|a| on_torso(&b0, a, 1.55).ok()).collect::<Vec<_>>();
    biped::strap(cfg, f, &pts, 1.75, cfg.pick(0.4, 0.55), 0.05, false, 0, 0.28);
    for a in [-128.0, -88.0, -48.0, 48.0, 88.0, 128.0, 180.0] {
        let Ok((q, n)) = on_torso(&b0, a, 1.55) else { continue };
        let m = M3([n.cross(T.r.0[2]).unit(), n, (T.r.0[2] - n * n.dot(T.r.0[2])).unit()]);
        let bb = Local { c: q, r: m, s: 1.0 };
        f.add(bb.cuboid(v(0.0, 0.0, 0.0), v(0.78, cfg.pick(0.36, 0.95), 0.78), 0.14, M3::ID), 0.05);
        f.add(bb.sphere(v(0.0, cfg.pick(0.3, 0.85), 0.0), cfg.pick(0.36, 0.5)), 0.05);
    }
    let (q, n) = on_torso(&b0, 0.0, 1.55)?;
    let q = q + n * cfg.pick(0.0, 0.65); // the FDM strap is thicker
    f.add(sculpt::disc(q - n * 1.1, q + n * 0.38, 1.6, 1.5, 0.12), 0.05);
    f.add(Ring(q + n * 0.36, n.unit(), 1.25, cfg.pick(0.22, 0.32)), 0.05);
    f.add(Ellipsoid(q + n * 0.35, v(0.6, 0.6, 0.6), M3::ID), 0.06);
    if !fd {
        let (u, w, _) = frame(n, UP);
        for i in 0..8 {
            let a = 2.0 * PI * i as f64 / 8.0;
            f.add(Sphere(q + n * 0.4 + (u * a.cos() + w * a.sin()) * 0.86, 0.19), 0.04);
        }
    }
    Ok(())
}

/// Open hand, fingers fanned like pinions and bent slightly back.
fn fist(cfg: &Cfg, f: &mut Field, wr: V3, c: V3, fwd: V3, palm: V3, thumb: f64, s: f64) {
    let fwd = fwd.unit();
    let pn = (palm - fwd * palm.dot(fwd)).unit();
    let sd = pn.cross(fwd) * thumb; // toward the thumb
    let rf = cfg.pick(0.35, 0.52);
    let nf = cfg.choose(4, 3);
    f.add(Cone(wr, c, 0.72, 0.75), 0.2);
    f.add(Ellipsoid(c + fwd * 0.1, v(1.12, 0.6, 1.1) * s, M3([sd, pn, fwd])), 0.2);
    for i in 0..nf {
        let u = 1.0 - 2.0 * i as f64 / (nf as f64 - 1.0);
        let a = c + (sd * u * 0.82 + fwd * 0.75) * s;
        let d = (fwd + sd * u * cfg.pick(0.42, 0.62)).unit();
        let l = (0.98 - 0.16 * (u + 0.15).abs()) * s;
        let b = a + d * l;
        let e = b + (d - pn * 0.22).unit() * l * 0.75;
        let g = e + (d - pn * 0.38).unit() * l * 0.5;
        f.add(
            Union(
                vec![
                    Box::new(Cone(a, b, rf * 1.08, rf)),
                    Box::new(Cone(b, e, rf, rf * 0.96)),
                    Box::new(Cone(e, g, rf * 0.96, rf * 0.86)),
                ],
                0.03,
            ),
            0.07,
        );
        f.add(Sphere(a - pn * 0.2, rf * 1.1), 0.08);
    }
    let a = c + (sd * 0.75 - fwd * 0.35) * s;
    let b = a + (sd + fwd * 0.45).unit() * 0.85 * s;
    f.add(
        Union(
            vec![
                Box::new(Cone(a, b, rf * 1.35, rf * 1.1)),
                Box::new(Cone(b, b + (sd * 0.5 + fwd).unit() * 0.75 * s, rf * 1.1, rf * 0.9)),
            ],
            0.05,
        ),
        0.12,
    );
}

/// Thick arms in tight jacket sleeves, bunched at the elbow, a cuff at the wrist.
fn arms(cfg: &Cfg, st: &mut State, f: &mut Field) -> Result<()> {
    for (sx, pole) in [(-1.0, v(-0.7, 0.35, -0.7)), (1.0, v(0.5, 0.45, -0.4))] {
        let hand = HANDS[sx] - v(sx * cfg.pick(0.0, 0.7), 0.0, 0.0); // thicker fingers, same base
        let s = T.p(v(sx * 3.55, 0.15, 7.6));
        let fw = FWD[sx].unit();
        let (e, ww) = place::two_bone(s, hand - fw * 1.3, 4.5, 4.3, pole);
        let (b, d) = ((e - s).unit(), (ww - e).unit());
        st.arms[sx] = (s, e, ww);
        let inn = ((s - e).unit() + d).unit();
        f.add(
            Union(
                vec![
                    Box::new(Ellipsoid(s + b * 0.5, v(2.0, 1.9, 2.15), place::frame(b, UP))),
                    Box::new(Cone(s, e, 1.65, 1.3)),
                    Box::new(Ellipsoid(s + b * 2.5 + inn * 0.4, v(1.25, 1.25, 1.6), place::frame(b, UP))),
                    Box::new(Ellipsoid(s + b * 2.4 - inn * 0.5, v(1.25, 1.25, 1.7), place::frame(b, UP))),
                    Box::new(Cone(e, ww, 1.32, 0.95)),
                    Box::new(Ellipsoid(e + d * 1.3, v(1.42, 1.35, 1.6), place::frame(d, UP))),
                ],
                0.3,
            ),
            0.35,
        );
        // sleeve creases across the inside of the elbow and at the armpit
        let sd = inn.cross(b).unit();
        for (c, ax, t0, rr) in [
            (e, b, -0.55_f64, 0.34),
            (e, b, -1.2, 0.3),
            (e, d, 0.55, 0.34),
            (e, d, 1.25, 0.28),
            (e, d, 2.1, 0.24),
            (s, b, 1.3, 0.3),
        ] {
            let m = (inn - ax * inn.dot(ax)).unit();
            let aa = linspace(-1.5, 1.5, 13).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &aa.iter().copied().map(|a| c + ax * (t0 + 0.22 * a * a * t0.signum())).collect::<Vec<_>>(),
                &aa.iter().copied().map(|a| m * a.cos() + sd * a.sin()).collect::<Vec<_>>(),
                rr,
                rr * 0.55,
                0.2,
                true,
                0.0,
                3.2,
                1.6,
            );
        }
        f.add(sculpt::disc(ww - d * 0.75, ww + d * 0.1, 1.2, 1.24, 0.15), 0.05);
        if !cfg.fdm {
            // shoulder seam
            let (u, w, _) = frame(b, UP);
            let ring = {
                let mut list = Vec::new();
                for a in linspace(0.0, 2.0 * PI, 31) {
                    list.push(f.surface_point(s + b * 1.2, u * a.cos() + w * a.sin(), 2.6));
                }
                list
            };
            for (a, c) in ring[..ring.len() - 1].iter().copied().zip(ring[1..].iter().copied()) {
                let (Some(a), Some(c)) = (a, c) else { continue };
                if (c - a).len() < 0.8 {
                    f.add(Cone(a, c, 0.18, 0.18), 0.05);
                }
            }
        }
        fist(cfg, f, ww, hand, fw, v(sx * 0.3, -0.5, -0.8), sx, cfg.pick(1.0, 1.08));
    }
    Ok(())
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let ll = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(T.p(v(0.0, 0.1, 8.6)), ll.p(v(0.0, 0.35, -1.1)), 2.0, 1.75), 0.6); // bull neck
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 1.35, 0.0, true);
    f.apply_ops(&body);
    for sx in [-1.0, 1.0] {
        // full cheeks and a second chin
        f.add(ll.ball(v(sx * 1.15, -1.25, -1.05), v(0.85, 0.85, 0.85)), 0.3);
    }
    f.add(ll.ball(v(0.0, -1.05, -2.25), v(1.45, 1.05, 0.7)), 0.35);
    f.apply_ops(&det);
    // shout of triumph: open mouth, upper teeth, tongue
    f.add(ll.ball(v(0.0, -1.75, -1.65), v(1.05, 0.62, 0.85)), 0.2);
    f.sub(ll.ball(v(0.0, -2.45, -1.72), v(0.82, 0.85, 0.62)), 0.05);
    for sx in [-1.0, 1.0] {
        // corners of the mouth pulled up
        f.sub(ll.ell(v(sx * 0.66, -2.3, -1.45), v(0.45, 0.7, 0.3), rot(0.0, -sx * 32.0, 0.0)), 0.06);
    }
    f.add(ll.ball(v(0.0, -1.95, -1.36), v(0.74, 0.36, 0.22)), 0.03);
    for sx in [-1.0, 1.0] {
        let q =
            undead::spline(&[ll.p(v(sx * 0.38, -2.22, 0.78)), ll.p(v(sx * 0.85, -2.12, 1.0)), ll.p(v(sx * 1.42, -1.7, 0.5))], 4);
        f.add(Tube::new(&q, &linspace(cfg.r_feature(0.3), cfg.r_feature(0.2), q.len()).collect::<Vec<_>>(), false), 0.07);
        f.add(ll.ball(v(sx * 0.66, -1.9, 0.0), v(0.44, 0.33, 0.34)), 0.02);
        if !cfg.fdm {
            f.sub(ll.sphere(v(sx * 0.62, -2.27, 0.0), 0.13), 0.03);
        }
        let q = undead::spline(
            &[
                ll.p(v(sx * 0.1, -2.52, -1.02)),
                ll.p(v(sx * 0.75, -2.45, -0.92)),
                ll.p(v(sx * 1.35, -2.1, -0.95)),
                ll.p(v(sx * 1.85, -1.85, -0.5)),
            ],
            5,
        );
        f.add(
            Tube::new(
                &q,
                &linspace(0.0, 1.0, q.len())
                    .map(|t| interp(t, &[0.0, 0.4, 1.0], &[0.3, 0.38, cfg.r_feature(0.2)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.07,
        );
    }
    f.add(ll.ball(v(0.0, 0.5, -0.2), v(1.85, 2.0, 1.7)), 0.15); // cropped hair at the back
    // hat: four stiff brim flaps turned up round a quilted dome that runs to a point with a knot
    let k = Local { c: ll.p(v(0.0, 0.15, 1.0)), r: HEAD_R * rot(-5.0, 0.0, 0.0), s: HS };
    let t = cfg.pick(0.36, 0.52);
    let brim = move |p: V3| {
        let d = [p[0], p[1], p[2]].into_iter().zip(k.c.0.into_iter()).into_iter().map(|(a, c)| a - c).collect::<Vec<_>>();
        let [x, y, z]: [f64; 3] = std::array::from_fn(|i| (k.r.0[i][0] * d[0] + k.r.0[i][1] * d[1] + k.r.0[i][2] * d[2]) / HS);
        let (a, r) = (x.atan2(-y), (x * x + (y / 1.08).powi(2)).sqrt());
        let rc = 2.2 + 0.32 * z.clamp(0.0, 2.2); // flares outward
        let top = 1.05 + 0.75 * (2.0 * a).cos().abs().powf(0.8);
        smax(((r - rc).abs() - t) * 0.9, (-0.15 - z).max((z - top) * 0.8), 0.25) * HS
    };
    f.add(Func(brim, k.c - V3::splat(4.0), k.c + V3::splat(4.0)), 0.06);
    let prof = Pchip::new(vec![-0.2, 0.8, 1.8, 2.8, 3.7, 4.5], vec![2.15, 2.1, 1.75, 1.1, 0.6, 0.42]);
    let dome = move |p: V3| {
        let d = [p[0], p[1], p[2]].into_iter().zip(k.c.0.into_iter()).into_iter().map(|(a, c)| a - c).collect::<Vec<_>>();
        let [x, y, z]: [f64; 3] = std::array::from_fn(|i| (k.r.0[i][0] * d[0] + k.r.0[i][1] * d[1] + k.r.0[i][2] * d[2]) / HS);
        let (a, r) = (x.atan2(-y), (x * x + (y / 1.06).powi(2)).sqrt());
        let rr = prof.at(z.clamp(-0.2, 4.5)) * (1.0 - 0.055 * (4.0 * a).cos().abs().powi(6));
        smax((r - rr) * 0.8, (-0.2 - z).max(z - 4.5), 0.2) * HS
    };
    f.add(Func(dome, k.c - V3::splat(5.4), k.c + V3::splat(5.4)), 0.06);
    f.add(Ring(k.p(v(0.0, 0.0, 4.05)), k.r.0[2].unit(), 0.5 * HS, 0.26), 0.05);
    f.add(k.sphere(v(0.0, 0.0, 4.75), 0.62), 0.06);
    st.crown = k.p(v(0.0, 0.0, 5.37))[2] - H;
    // two silk tails from the back of the hat, blown to his right
    for (sx, l) in [(-1.0, 1.0), (1.0, 0.82)] {
        let q = undead::spline(
            &[
                k.p(v(sx * 0.55, 2.3, 0.8)),
                k.p(v(sx * 0.7 - 0.1, 3.05, -0.4)),
                k.p(v(sx * 0.85 - 0.5, 3.1, -2.2 * l)),
                k.p(v(sx * 0.95 - 1.1, 3.5, -4.2 * l)),
            ],
            5,
        );
        f.add(
            Ribbon::new(
                &q,
                &vec![k.r.0[0] + k.r.0[1] * 0.25; q.len()],
                &vec![cfg.pick(0.62, 0.72); q.len()],
                cfg.pick(0.34, 0.52),
            ),
            0.06,
        );
    }
}

/// The prize scarf: a tail off the right forearm, a swag across the back, over the left forearm, down to the ram.
fn scarf(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let t = cfg.pick(0.36, 0.54);
    let [r, l] = [-1.0, 1.0].map(|sx| st.arms[sx].1 + (st.arms[sx].2 - st.arms[sx].1) * 0.55); // the middle of the forearms
    let o = 1.35 + t * 0.4; // over the sleeve
    let a = vec![
        r + v(-0.7, -2.0, -6.6),
        r + v(-0.25, -1.75, -4.2),
        r + v(0.15, -1.6, -1.6),
        r + v(0.2, -0.95, 0.75),
        r + v(0.3, 0.5, o),
        r + v(1.2, 2.0, -0.6),
        T.p(v(-3.4, 3.1, 7.8)),
        T.p(v(0.0, 3.15, 5.9)),
        T.p(v(3.4, 3.1, 7.2)),
        l + v(-1.0, 1.9, -0.2),
        l + v(-0.2, 0.4, o),
        l + v(0.1, -1.2, 0.7),
        l + v(0.3, -1.9, -2.0),
        v(l[0] + 1.7, -4.2, H + 13.4),
        v(10.2, -5.3, H + 9.4),
        v(9.6, -6.9, H + 6.7),
        RH.p(v(0.95, -2.0, -0.85)),
        RH.p(v(-0.2, -1.8, -0.8)),
    ];
    let (x, z) = (v(1.0, 0.0, 0.0), UP);
    let mut s = vec![
        x,
        x - UP * 0.3,
        x,
        x,
        x,
        x + z * 0.8,
        z + x * 0.2,
        z,
        z - x * 0.2,
        -x + z * 0.8,
        -x,
        -x,
        -x,
        x * -0.7 + v(0.0, 0.7, 0.0),
        v(-0.15, 1.0, 0.0),
        v(0.0, 0.8, 0.6),
        v(0.0, 0.3, 1.0),
        v(0.0, 0.2, 1.0),
    ];
    for i in 1..s.len() {
        // keep the width vectors on one side
        if s[i].dot(s[i - 1]) < 0.0 {
            s[i] = -s[i];
        }
    }
    let n = 7;
    let q = undead::spline(&a, n);
    let u = linspace(0.0, a.len() as f64 - 1.0, q.len()).collect::<Vec<_>>();
    let sv = (0..q.len())
        .map(|i| {
            let k = (u[i] as usize).min(s.len() - 2);
            s[k].lerp(s[k + 1], u[i] - k as f64)
        })
        .collect::<Vec<_>>();
    let mut w = vec![1.25; a.len()];
    w[a.len() - 3..].copy_from_slice(&[1.05, 0.75, 0.5]);
    let wd = u.iter().copied().map(|b| interp(b, &(0..a.len()).map(|i| i as f64).collect::<Vec<_>>(), &w)).collect::<Vec<_>>();
    f.add(Ribbon::new(&q, &sv, &wd, t), 0.08);
    let sn = sv.iter().map(|s| s.unit()).collect::<Vec<_>>();
    // hemmed long edges; a knotted fringe on the free tail
    if !cfg.fdm {
        for g in [-1.0, 1.0] {
            let n = q.len() - 9;
            let edge = (0..n).map(|i| q[i] + sn[i] * (wd[i] - 0.25) * g).collect::<Vec<_>>();
            f.add(Tube::new(&edge, &vec![0.42; n], false), 0.06);
        }
    }
    for i in linspace(-0.85, 0.85, cfg.choose(4, 3)) {
        let p = q[0] + sn[0] * i;
        f.add(Cone(p + UP * 0.3, p - UP * 1.1 + sn[0] * i * 0.25, cfg.pick(0.32, 0.5), cfg.pick(0.32, 0.5)), 0.06);
    }
}

fn ram(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let fd = cfg.fdm;
    let q = undead::spline(&SPINE, 6);
    f.add(
        Tube::new(
            &q,
            &linspace(0.0, 1.0, q.len()).map(|h| interp(h, &[0.0, 0.25, 0.7, 1.0], &[2.1, 2.55, 2.55, 2.25])).collect::<Vec<_>>(),
            false,
        ),
        0.0,
    );
    // neck
    let (nb, nt) = (SPINE[SPINE.len() - 1] + v(0.0, -0.4, 0.6), RH.p(v(0.0, 0.7, -0.5)));
    f.add(Cone(nb, nt, 2.0, 1.35), 0.6);
    f.add(Sphere(at(4.2, 9.0, 1.7), 1.25), 0.3); // fat tail
    // fleece: tight curls all over body and neck
    let pr = cfg.pick(0.98, 1.5);
    let ax = {
        let mut all: Vec<V3> = undead::spline(&SPINE, 12);
        all.extend(linspace(0.3, 0.72, 3).map(|s2| nb + (nt - nb) * s2).collect::<Vec<_>>());
        all
    };
    let mut rng = Rng::new(46);
    let mut got: Vec<(V3, V3, f64)> = Vec::new();
    let mut cand: Vec<V3> = Vec::new();
    for (i, c) in ax.iter().copied().enumerate() {
        let d = (ax[(i + 1).min(ax.len() - 1)] - ax[i.saturating_sub(1)]).unit();
        let (u, w, _) = frame(d, UP);
        let a0 = rng.uniform(0.0, 0.2);
        for i in 0..40 {
            let a = 2.0 * PI * i as f64 / 40.0 + a0;
            cand.extend(f.surface_point(c, u * a.cos() + w * a.sin(), 3.8).filter(|q| q[2] > H + 0.4));
        }
    }
    for _ in 0..160 {
        // the tail
        cand.extend(f.surface_point(at(4.2, 9.0, 1.7), rng.normal3(0.0, 1.0), 2.0).filter(|q| q[2] > H + 0.4));
    }
    for i in rng.permutation(cand.len()) {
        // locks of mixed size, no rows
        let (q, r) = (cand[i], rng.uniform(0.44, 0.78) * pr);
        if got.iter().all(|(g, _, s)| (q - *g).len() > 0.8 * (r + s)) {
            got.push((q, human::grad(f, q), r));
        }
    }
    for (q2, n, r) in got.iter().copied() {
        f.add(Ellipsoid(q2 + n * 0.08, v(r, r, r), M3::ID), 0.07);
        if !fd {
            f.sub(Sphere(q2 + n * (r + 0.12), 0.36 * r + 0.05), 0.1); // the hollow in the curl
        }
    }
    // folded hind leg on the inner side, folded forelegs in front
    for (pts, r0, r1) in [
        ((at(4.9, 4.2, 2.0), at(3.6, 1.8, 1.7), at(4.4, 4.6, 0.65)), 1.25, 0.6),
        ((at(6.0, -2.6, 1.9), at(5.3, -5.4, 1.4), at(5.7, -2.6, 0.65)), 1.05, 0.62),
        ((at(8.3, -2.8, 1.9), at(8.0, -5.9, 1.4), at(8.4, -3.4, 0.65)), 1.05, 0.62),
    ] {
        f.add(Union(vec![Box::new(Cone(pts.0, pts.1, r0, 0.8)), Box::new(Cone(pts.1, pts.2, 0.72, r1))], 0.12), 0.2);
    }
    for (x, y) in [(5.75, -6.2), (8.0, -6.7)] {
        // cloven hooves of the folded forelegs, pointing forward
        for g in [-1.0, 1.0] {
            f.add(Cone(at(x + 0.3 * g, y + 0.5, 0.75), at(x + 0.36 * g, y - 0.55, 0.55), 0.5, 0.4), 0.03);
        }
    }
    // head: long Roman nose, jaw working on the scarf
    let ll = *RH;
    f.add(
        Union(
            vec![
                Box::new(ll.ball(v(0.0, 0.2, 0.1), v(1.3, 1.5, 1.35))),
                Box::new(ll.cone(v(0.0, -0.3, 0.1), v(0.0, -2.2, -0.3), 1.05, 0.72)),
                Box::new(ll.ball(v(0.0, -2.45, -0.35), v(0.76, 0.66, 0.62))),
                Box::new(ll.ball(v(0.0, -1.3, 0.35), v(0.62, 1.3, 0.62))),
            ],
            0.3,
        ),
        0.25,
    );
    f.add(Union(vec![Box::new(ll.cone(v(0.0, 0.1, -0.9), v(0.0, -2.1, -1.35), 0.72, 0.46))], 0.0), 0.15); // lower jaw
    for x in [-1.0, 1.0] {
        if !fd {
            f.sub(ll.ell(v(x * 0.32, -3.0, -0.2), v(0.12, 0.2, 0.17), rot(0.0, x * 30.0, 0.0)), 0.05);
        }
        f.add(ll.sphere(v(x * 0.98, -0.72, 0.42), 0.36), 0.04);
        if !fd {
            f.add(
                Tube::new(
                    &[ll.p(v(x * 0.9, -1.15, 0.6)), ll.p(v(x * 1.14, -0.72, 0.82)), ll.p(v(x * 1.2, -0.25, 0.6))],
                    &vec![0.16; 3],
                    false,
                ),
                0.06,
            ); // heavy lid
            f.sub(ll.ball(v(x * 1.33, -0.78, 0.38), v(0.1, 0.22, 0.09)), 0.03);
        }
        f.add(
            Tube::new(
                &[ll.p(v(x * 1.2, 0.3, -0.1)), ll.p(v(x * 1.9, -0.1, -0.35)), ll.p(v(x * 2.25, -0.65, -0.75))],
                &[0.42, 0.46, cfg.r_feature(0.3)],
                false,
            ),
            0.08,
        ); // ear
        // horn: ridged spiral from the brow back, down and forward round the ear
        let a2 = linspace(0.0, 1.0, 34).collect::<Vec<_>>();
        let ang = a2.iter().copied().map(|h| (100.0 - 395.0 * h).to_radians()).collect::<Vec<_>>();
        let rad = a2.iter().copied().map(|h| 1.62 - 0.62 * h).collect::<Vec<_>>();
        let h = a2
            .iter()
            .copied()
            .zip(ang.iter().copied().map(|h| PI - h))
            .zip(rad.iter().copied())
            .map(|((a, b), c)| (a, b, c))
            .map(|(s2, g, rr)| ll.p(v(x * (0.75 + 1.75 * s2.powf(0.8)), 1.0 - rr * g.cos() * 1.0, -0.15 + rr * g.sin())))
            .collect::<Vec<_>>();
        let mut rh = a2.iter().copied().map(|m| 0.84 - 0.42 * m).collect::<Vec<_>>();
        if !fd {
            rh = rh
                .iter()
                .copied()
                .zip(common::arange(0.0, 34.0, 1.0))
                .map(|(m, t0)| m * (1.0 + 0.1 * (t0 * PI).cos()))
                .collect::<Vec<_>>();
        }
        f.add(Tube::new(&h, &rh.iter().copied().map(|m| m.max(cfg.r_feature(0.3))).collect::<Vec<_>>(), false), 0.05);
    }
    f.add(ll.ball(v(0.0, 0.1, 1.2), v(0.8, 0.8, 0.55)), 0.1); // poll wool
    // winner's collar with a bell
    let c = nb + (nt - nb) * 0.62;
    let d = (nt - nb).unit();
    let (u, w, _) = frame(d, UP);
    let mut ring: Vec<V3> = Vec::new();
    for a2 in linspace(0.0, 2.0 * PI, 25) {
        let q2 = f.surface_point(c, u * a2.cos() + w * a2.sin(), 2.6);
        if let Some(q2) = q2 {
            ring.push(q2);
        }
    }
    f.add(Tube::new(&ring, &vec![cfg.pick(0.4, 0.5); ring.len()], false), 0.05);
    let q2 = f.surface_point(c, v(-0.15, -1.0, -0.5).unit(), 3.5).ok_or("no surface here")?;
    f.add(
        Union(
            vec![
                Box::new(Sphere(q2 + v(0.0, -0.25, -0.55), 0.66)),
                Box::new(Cone(q2 + v(0.0, -0.25, -0.5), q2 + v(0.0, -0.3, -1.1), 0.5, 0.78)),
            ],
            0.1,
        ),
        0.05,
    );
    Ok(())
}

/// Corner post of the ring with its rope let down along the edge.
fn post_ops(cfg: &Cfg) -> Vec<Op> {
    let fd = cfg.fdm;
    let mut ops = vec![
        add(Cone(POST - UP * 0.5, POST + v(-0.4, 0.3, 8.2), 1.0, 0.86), 0.0),
        add(Sphere(POST + v(-0.42, 0.32, 9.0), 1.12), 0.1),
        add(Ring(POST + v(-0.4, 0.3, 7.75), UP, 0.88, 0.3), 0.05),
    ];
    let r = cfg.pick(0.46, 0.56);
    let t = POST + v(-0.3, 0.22, 5.9);
    let mut lines: Vec<Vec<V3>> = Vec::new();
    for dz in [-0.75, 0.0, 0.75] {
        lines.push(
            linspace(0.0, 2.0 * PI, 19)
                .map(|a2| t + v(1.05 * a2.cos(), 1.05 * a2.sin(), dz + 0.12 * a2.sin()))
                .collect::<Vec<_>>(),
        );
    }
    lines.push(undead::spline(
        &[
            t + v(-0.7, -0.8, 0.0),
            t + v(-1.2, -2.3, -2.2),
            at(-9.3, 1.0, 1.2),
            at(-9.6, -1.8, 0.5),
            at(-8.6, -4.6, 0.5),
            at(-6.6, -7.2, 0.5),
            at(-4.4, -7.6, 0.55),
            at(-4.6, -5.9, 0.6),
            at(-6.2, -5.2, 0.6),
        ],
        6,
    ));
    lines.push(undead::spline(
        &[
            t + v(0.6, 0.85, 0.0),
            t + v(1.7, 2.0, -2.4),
            at(-4.0, 8.3, 1.0),
            at(-1.6, 9.5, 0.5),
            at(0.8, 9.6, 0.45),
            at(2.2, 8.7, 0.45),
        ],
        6,
    ));
    for q in lines.iter() {
        ops.push(add(Tube::new(&q, &vec![r * 0.95; q.len()], false), 0.05));
        if !fd {
            ops.extend(parts::rope(&q, r));
        }
    }
    ops.push(add(Sphere(lines[3][lines[3].len() - 1], r * 1.4), 0.06));
    if !fd {
        // grain of the wood
        for a2 in (0..9).map(|i| (2.0 * PI) * i as f64 / 9.0) {
            let d = v(a2.cos(), a2.sin(), 0.0);
            ops.push(sub(
                Cone(
                    POST + d * 1.03 + UP * (0.8 + 0.5 * (3.0 * a2).sin()),
                    POST + d * 0.97 + UP * (3.6 + (5.0 * a2).sin()),
                    0.13,
                    0.13,
                ),
                0.05,
            ));
        }
    }
    ops
}

/// Tufts round the edge, flattened blades where he has danced.
fn grass_ops(cfg: &Cfg, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let mut ops: Vec<Op> = Vec::new();
    let tip = cfg.pick(0.3, 0.5);
    for (x, y, n, h) in [
        (-3.4, -9.0, 5, 2.2),
        (0.6, -9.3, 6, 2.6),
        (-9.6, 2.9, 4, 2.4),
        (-5.6, 7.9, 5, 2.8),
        (-1.4, 6.0, 5, 2.0),
        (-5.9, 1.4, 4, 1.7),
        (1.8, 4.4, 4, 1.8),
        (3.6, -9.0, 5, 2.4),
    ] {
        for i in 0..n {
            let a2 = 2.0 * PI * i as f64 / n as f64 + rng.uniform(-0.4, 0.4);
            let d = v(a2.cos(), a2.sin(), 0.0);
            let hh = h * rng.uniform(0.7, 1.35);
            let p = at(x, y, -0.1) + d * cfg.pick(0.45, 0.6);
            let q = undead::spline(&[p, p + d * 0.3 + UP * hh * 0.6, p + d * rng.uniform(0.5, 1.2) + UP * hh], 3);
            ops.push(add(Tube::new(&q, &linspace(cfg.pick(0.36, 0.5), tip, q.len()).collect::<Vec<_>>(), false), 0.08));
        }
    }
    for _ in 0..46 {
        // trampled flat, lying in a swirl round the standing foot
        let (a2, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(2.6, 9.2));
        let p = at(-2.2 + r * a2.cos(), r * a2.sin(), 0.22);
        if p[0].hypot(p[1]) > 10.4 {
            continue;
        }
        let g = a2 + PI / 2.0 + rng.uniform(-0.5, 0.5);
        let d = v(g.cos(), g.sin(), 0.0);
        ops.push(add(Cone(p, p + d * rng.uniform(1.0, 1.9), 0.38, 0.26), 0.08));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1846;
    let mut st = State::default();
    let (rr, _, r_top) = base_dims(DIAM);
    let h = cfg.vox(cfg.pick(0.124, 0.127));
    let finish = |g: &mut Field, low: f64| -> Result<Manifold> {
        g.map(|p, d| {
            let rim = (p[0].powi(2) + p[1].powi(2)).sqrt() - (if p[2] < H + 1.0 { low } else { rr - 0.1 });
            d.max(H - 0.6 - p[2]).max(rim)
        });
        g.fill_voids();
        g.to_solid()
    };
    let mut f = Field::new(at(-rr, -rr, -0.7), at(rr, rr, 32.5), h);
    legs(cfg, &mut f)?;
    clothes(cfg, &mut f)?;
    arms(cfg, &mut st, &mut f)?;
    head(cfg, &mut st, &mut f);
    scarf(cfg, &mut st, &mut f);
    let m = finish(&mut f, r_top - 0.1)?;
    let mut c = Field::new(at(-rr, -rr, -0.7), at(rr, rr, 11.0), h);
    ram(cfg, &mut c)?;
    let r = finish(&mut c, r_top - 0.1)?;
    let g = finish(
        &mut Field::from_ops(
            &{
                let mut all: Vec<Op> = post_ops(cfg);
                all.extend(grass_ops(cfg, seed));
                all
            },
            h,
            0.6,
        ),
        r_top - 0.1,
    )?;
    let base = textured_base(DIAM, Style::Earth, seed, cfg)?;
    let out = base.union(&g).union(&r).union(&m);
    let out = largest(out);
    figure(out, &[("crown", st.crown)])
}
