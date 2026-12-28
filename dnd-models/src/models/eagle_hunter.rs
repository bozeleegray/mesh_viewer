//! Eagle Hunter (#1845), Medium NPC, 25 mm base: an old steppe hunter launching a golden eagle from the fist.
use crate::Built;
use crate::Cfg;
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
use crate::kits::monster::thunderbird::feather;
use crate::kits::monster::thunderbird::shard;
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
static T: LazyLock<Local> = LazyLock::new(|| Local { c: at(2.7, 2.9, 11.2), r: rot(9.0, -5.0, 12.0), s: 1.0 });
/// looking up after the eagle
const HEAD_R: M3 = M3([
    v(0.9374035767904598, -0.3411869994463997, -0.0697564737441253),
    v(0.31600278932649284, 0.9175515353713504, -0.24133258602093888),
    v(0.14634470047913775, 0.2041827890553956, 0.9679321346536808),
]);
const HEAD_C: V3 = v(2.380503091846053, -0.14479548970014688, 26.355214015298166);
const HS: f64 = 1.05;
/// right, gloved
const FIST: V3 = v(-4.0, -4.5, 24.599999999999998);
/// left, with the hood
const HAND: V3 = v(9.0, -1.6, 16.6);
/// top of the rock under the left boot
const BOOT_TOP: f64 = 3.5;
const COAT: [[f64; 4]; 10] = [
    [-6.4, 4.6, 4.3, 0.5],
    [-4.0, 3.95, 3.6, 0.4],
    [-1.8, 3.35, 2.95, 0.2],
    [0.2, 2.85, 2.4, 0.1],
    [1.4, 2.75, 2.3, 0.0],
    [4.0, 3.05, 2.45, -0.1],
    [6.0, 3.4, 2.5, -0.1],
    [7.5, 3.25, 2.15, 0.05],
    [8.7, 2.2, 1.75, 0.1],
    [9.6, 1.6, 1.5, 0.1],
];
const LEGS: Pair<(V3, V3, V3, M3)> = Pair([
    (
        v(1.2319961146322715, 2.7369203213885176, 13.989671337865328),
        v(-0.2, 1.7, 9.4),
        v(-0.9, 6.9, 5.95),
        M3([
            v(0.984807753012208, -0.17364817766693033, 0.0),
            v(0.1726969147805622, 0.9794128730990714, 0.10452846326765347),
            v(-0.01815117716075269, -0.10294044103643694, 0.9945218953682733),
        ]),
    ),
    (
        v(4.237580042029622, 2.955882422136003, 14.287195881066335),
        v(5.9, -4.4, 15.100000000000001),
        v(5.5, -4.5, 8.7),
        M3([v(0.9902680687415704, 0.13917310096006544, 0.0), v(-0.13917310096006544, 0.9902680687415704, 0.0), v(0.0, 0.0, 1.0)]),
    ),
]);
static E: LazyLock<Local> = LazyLock::new(|| Local { c: FIST + v(-0.1, 0.5, 5.7), r: rot(-30.0, 0.0, -16.0), s: 1.0 });
const WING: [V3; 4] = [v(1.3, -0.6, 0.9), v(3.5, 0.9, 2.4), v(5.0, -0.6, 5.0), v(5.7, -0.2, 7.4)];
const DS: [f64; 7] = [0.0, 0.2, 0.45, 0.66, 0.8, 0.92, 1.0];
const DV: [V3; 7] = [
    v(0.1, 0.95, -0.45),
    v(0.3, 0.8, -0.5),
    v(0.55, 0.75, -0.2),
    v(0.72, 0.6, 0.2),
    v(0.68, 0.4, 0.6),
    v(0.45, 0.25, 0.9),
    v(0.22, 0.1, 1.0),
];
const DL: [f64; 7] = [4.3, 4.6, 5.0, 5.4, 6.0, 6.2, 5.8];
const PERCH: [f64; 2] = [-6.9, 6.0];
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Long quilted coat, belted at z = 1, the skirt split in front over the raised thigh.
struct Coat {
    f: Vec<Pchip>,
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

impl Coat {
    fn new(cfg: &Cfg) -> Coat {
        let f_ = (1..4)
            .map(|i| Pchip::new(COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), COAT.iter().map(|r| r[i]).collect::<Vec<_>>()))
            .collect::<Vec<_>>();
        Coat { f: f_, lo: T.p(v(0.0, 0.0, 1.6)) - V3::splat(9.6), hi: T.p(v(0.0, 0.0, 1.6)) + V3::splat(9.6), cfg: *cfg }
    }
}

impl Prim for Coat {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let V3([x, y, z0]) = T.r.inv(p - T.c);
        let z = z0.clamp(COAT[0][0], COAT[COAT.len() - 1][0]);
        let [rx, ry, cy]: [f64; 3] = std::array::from_fn(|i| {
            let p2 = &self.f[i];
            p2.at(z)
        });
        let yy = y - cy;
        let (th, r) = (x.atan2(-yy), (x * x + yy * yy).sqrt());
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let low = ((-0.5 - z0) / 5.0).clamp(0.0, 1.0);
        let rc = rc + low * (0.5 * (6.0 * th + 0.7).sin() + 0.2 * (11.0 * th).sin()); // hanging folds
        let (n, m) = (6.0, PI / self.cfg.pick(1.9, 2.3));
        let puff = (n * th + m * z0 * 0.5).sin().abs().min((n * th - m * z0 * 0.5).sin().abs());
        let rc = rc + self.cfg.pick(0.3, 0.26) * ((puff + 0.01).sqrt() - 0.75);
        let d = smax(0.75 * (r - rc), (COAT[0][0] + 0.35 * (3.0 * th).sin() - z0).max(z0 - COAT[COAT.len() - 1][0]), 0.25);
        let slit = 0.35 + 0.34 * (-0.2 - z0).clamp(0.0, 9.0); // half-width of the opening below the belt
        let cut = ((x - 1.5).abs() - slit).max(y + 0.4).max(z0 + 0.2) * 0.8;
        smax(d, -cut, 0.35)
    }
}

fn on_coat(f: &Field, deg: f64, z: f64, t_max: f64) -> Option<(V3, V3)> {
    let a = deg.to_radians();
    let q = f.surface_point(T.p(v(0.0, 0.1, z)), T.r * v(a.sin(), -a.cos(), 0.0), t_max)?;
    Some((q, human::grad(f, q)))
}

/// Tufts on the surface points [(q, n)], combed along flow (a vector, or a function of the point).
fn fur(cfg: &Cfg, f: &mut Field, pts: &[(V3, V3)], flow: impl Fn(V3) -> V3, l: f64, r: f64, seed: u64, lift: f64, k: f64) {
    let mut rng = Rng::new(seed);
    let (r, tip) = (cfg.pick(r * 1.06, r * 1.55), cfg.pick(0.31, 0.55));
    let mut cones: Vec<Box<dyn Prim>> = Vec::new();
    for (q, n) in pts.iter().copied() {
        let d = flow(q) + rng.normal3(0.0, 0.22);
        let d = (d - n * d.dot(n)).unit();
        let ll = l * rng.uniform(0.8, 1.25);
        let m = q + d * ll * 0.55 + n * (lift * 0.75);
        cones.push(Box::new(Cone(q - n * 0.1, m, r, r * 0.9)));
        cones.push(Box::new(Cone(m, q + d * ll + n * lift * 0.55, r * 0.9, tip)));
    }
    let mut cones = cones.into_iter().peekable();
    while cones.peek().is_some() {
        f.add(Union(cones.by_ref().take(24).collect(), 0.0), k);
    }
}

/// About n evenly spread surface points hit by rays from c through an ellipsoid of the given radii.
fn shell(f: &Field, c: V3, r: M3, radii: V3, n: usize, seed: u64, keep: impl Fn(V3) -> bool) -> Vec<(V3, V3)> {
    let mut out: Vec<(V3, V3)> = Vec::new();
    for i in 0..n {
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / n as f64;
        let a = i as f64 * 2.399963 + seed as f64;
        let u = v((1.0 - z * z).sqrt() * a.cos(), (1.0 - z * z).sqrt() * a.sin(), z);
        if !keep(u) {
            continue;
        }
        let q = f.surface_point(c, r * u.zip(radii, |a, b| a * b), radii.0.into_iter().fold(f64::NEG_INFINITY, f64::max) * 1.5);
        if let Some(q) = q {
            out.push((q, human::grad(f, q)));
        }
    }
    out
}

/// Baggy trousers stuffed into high felt boots with turned-up toes.
fn legs(cfg: &Cfg, f: &mut Field) -> Result<()> {
    for (sx, (hip, knee, ankle, r)) in LEGS.0.into_iter().zip([-1.0, 1.0]).map(|(a, s)| (s, a)) {
        let l = Local { c: ankle, r, s: 1.0 }; // ankle at the origin, sole at z = -2.1, toe along -y
        let (th, sh) = ((knee - hip).unit(), (ankle - knee).unit());
        let fr = -((hip - knee).unit() + (ankle - knee).unit()).unit();
        let ln = (ankle - knee).len();
        f.add(
            Union(
                vec![
                    Box::new(Cone(hip, knee, 2.0, 1.6)),
                    Box::new(Sphere(knee, 1.55)),
                    Box::new(Cone(knee, knee + sh * ln * 0.4, 1.6, 1.7)),
                    Box::new(Ellipsoid(hip + th * 2.2 - fr * 0.3, v(1.9, 1.9, 2.4), place::frame(th, UP))),
                ],
                0.6,
            ),
            0.5,
        );
        let u = fr.cross(sh).unit();
        for (c, ax, t0, sg, rr) in [
            (knee, sh, 0.6, -1.0, 0.42),
            (knee, th, -0.9, -1.0, 0.42),
            (knee, th, -2.0, -1.0, 0.34),
            (knee, th, -1.3, 1.0, 0.32),
            (knee, th, -2.4, 1.0, 0.3),
            (knee, sh, 1.1, 1.0, 0.32),
        ] {
            let m = (fr * sg - ax * (fr * sg).dot(ax)).unit();
            let aa = linspace(-1.35, 1.35, 11).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &aa.iter()
                    .copied()
                    .map(|a| c + ax * (t0 + 0.3 * a * a * (if t0 > 0.0 { 1.0 } else { -1.0 })))
                    .collect::<Vec<_>>(),
                &aa.iter().copied().map(|a| m * a.cos() + u * a.sin()).collect::<Vec<_>>(),
                rr,
                rr * 0.6,
                0.22,
                true,
                0.0,
                3.2,
                1.6,
            );
        }
        // leather patch sewn over the knee
        if sx == 1.0 {
            let kn = (fr + UP * 0.35).unit();
            let k = Local { c: f.surface_point(knee, kn, 3.0).ok_or("no surface here")?, r: place::frame(kn, UP), s: 1.0 };
            f.add(Ellipsoid(k.c - kn * 0.75, v(1.32, 1.42, 1.05), k.r), 0.03);
            if !cfg.fdm {
                for a in (0..12).map(|i| (2.0 * PI) * i as f64 / 12.0) {
                    let q = f
                        .surface_point(k.c - kn * 1.1, kn * 0.75 + (k.r.0[0] * a.cos() + k.r.0[1] * a.sin()) * 0.82, 2.5)
                        .ok_or("no surface here")?;
                    f.sub(Sphere(q + human::grad(f, q) * 0.04, 0.16), 0.04);
                }
            }
        }
        let top = knee + sh * ln * 0.42;
        f.add(
            Union(
                vec![
                    Box::new(Cone(top, l.p(v(0.0, 0.05, -0.7)), 1.5, 1.22)),
                    Box::new(l.ball(v(0.0, -1.15, -1.1), v(1.15, 1.95, 1.0))),
                    Box::new(l.ball(v(0.0, -2.35, -1.1), v(1.0, 1.15, 0.85))),
                    Box::new(l.cone(v(0.0, -2.9, -1.1), v(0.0, -3.6, -0.55), 0.68, cfg.r_haft(0.42))),
                    Box::new(l.ball(v(0.0, 0.45, -1.15), v(1.05, 1.1, 0.98))),
                ],
                0.4,
            ),
            0.08,
        );
        f.add(sculpt::disc(top - sh * 0.3, top + sh * 0.75, 1.82, 1.76, 0.3), 0.08);
        let e = cfg.pick(0.28, 0.45);
        f.add(
            Union(
                [(-2.3, 1.1), (-1.8, 1.24), (-1.35, 1.22), (-0.8, 1.12), (-0.2, 1.08), (0.45, 1.1)]
                    .into_iter()
                    .map(|(y, q)| {
                        Box::new(sculpt::disc(l.p(v(0.0, y, -1.85 - e)), l.p(v(0.0, y, -1.85 + e)), q, q, 0.12)) as Box<dyn Prim>
                    })
                    .collect::<Vec<_>>(),
                0.15,
            ),
            0.05,
        );
        if !cfg.fdm {
            // applique scroll on the shaft and the band over the instep
            f.add(
                Tube::new(
                    &linspace(-1.5, 1.5, 11)
                        .map(|a| l.p(v(1.25 * a.sin(), -0.75 - 0.6 * a.cos(), -0.5 - 0.6 * a.sin().abs())))
                        .collect::<Vec<_>>(),
                    &vec![0.28; 11],
                    false,
                ),
                0.06,
            );
            for a in (0..14).map(|i| (2.0 * PI) * i as f64 / 14.0) {
                f.sub(Sphere(top + sh * 0.22 + (fr * a.cos() + u * a.sin()) * 1.86, 0.17), 0.05);
            }
        }
        for (t0, rr) in [(0.45, 0.28), (0.62, 0.24)] {
            let aa = linspace(-1.3, 1.3, 11).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &aa.iter().copied().map(|a| knee + sh * (ln * (t0 + 0.2) + 0.2 * a * a)).collect::<Vec<_>>(),
                &aa.iter().copied().map(|a| fr * a.cos() + u * a.sin()).collect::<Vec<_>>(),
                rr,
                rr * 0.6,
                0.18,
                true,
                0.0,
                2.6,
                1.6,
            );
        }
    }
    Ok(())
}

fn coat(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(Coat::new(cfg), 0.25);
    // overlap of the coat front and its fur edge
    if !cfg.fdm {
        let qq = [(2.0, 8.4), (16.0, 7.0), (26.0, 5.6), (30.0, 4.0), (30.0, 2.4)]
            .into_iter()
            .map(|(a, z)| on_coat(f, a, z, 3.6).ok_or("no surface here"))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        f.add(
            Tube::new(
                &undead::spline(&qq.iter().copied().map(|(q, n)| q + n * 0.02).collect::<Vec<_>>(), 5),
                &vec![0.26; 21],
                false,
            ),
            0.08,
        );
        for (q, n) in qq[1..qq.len() - 1].iter().copied() {
            f.add(Ellipsoid(q + n * 0.2 + T.r.0[0] * -0.35, v(0.42, 0.28, 0.28), T.r), 0.04);
        }
    }
    // hem: a band of fur all round except over the slit
    let mut hem: Vec<(V3, V3)> = Vec::new();
    for (_i, deg) in common::arange(48.0, 372.0, cfg.pick(7.5, 12.0)).enumerate() {
        for z in [-5.9, -5.2] {
            hem.extend(on_coat(f, deg + (if z > -5.5 { 4.0 } else { 0.0 }), z, 7.5));
        }
    }
    fur(cfg, f, &hem, |_| -T.r.0[2], 1.25, 0.42, 3, 0.3, 0.07);
    // broad belt with metal plaques
    let pts = linspace(0.0, 360.0, 31).filter_map(|a| on_coat(f, a, 1.05, 6.5)).map(|(q, n)| (q + n * 0.1, n)).collect::<Vec<_>>();
    biped::strap(cfg, f, &pts, 1.35, cfg.pick(0.4, 0.5), 0.05, false, 0, 0.28);
    for (i, deg) in [0.0, 32.0, 64.0, 96.0, 128.0, 160.0, 200.0, 232.0, 264.0, 296.0, 328.0].into_iter().enumerate() {
        let Some((q, n)) = on_coat(f, deg, 1.05, 6.5) else { continue };
        let s = if i == 0 { 1.35 } else { 1.0 };
        f.add(
            Ellipsoid(
                q + n * 0.02,
                v(0.55, 0.55, 0.3) * s,
                place::frame(n, UP),
            ),
            0.05,
        );
        if !cfg.fdm {
            f.sub(Sphere(q + n * 0.36 * s, 0.2 * s), 0.04);
        }
    }
    // knife on the left hip
    let (q, n) = on_coat(f, 82.0, 0.6, 6.5).ok_or("no surface here")?;
    let k = Local { c: q + n * 0.4, r: place::frame((T.r * v(0.1, -0.35, -1.0)).unit(), n), s: 1.0 };
    f.add(k.cuboid(v(0.0, 0.0, 1.5), v(0.7, cfg.pick(0.42, 0.58), 1.9), 0.3, M3::ID), 0.08);
    f.add(k.cone(v(0.0, 0.0, -0.3), v(0.0, 0.0, -2.0), 0.44, 0.55), 0.05);
    // arm rest (baldak): a forked stick pushed through the back of the belt
    let (a, b) = (T.p(v(-3.0, 3.2, -4.0)), T.p(v(1.9, 2.95, 5.4)));
    let d = (b - a).unit();
    let r = cfg.r_haft(0.55);
    let sd = d.cross(T.r.0[1]).unit();
    f.add(Tube::new(&[a, b], &[r, r], false), 0.12);
    for g in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &undead::spline(&[b - d * 0.4, b + d * 0.9 + sd * g * 0.95, b + d * 2.3 + sd * g * 1.35], 5),
                &linspace(r, r * 0.92, 11).collect::<Vec<_>>(),
                false,
            ),
            0.2,
        );
        f.add(Sphere(b + d * 2.3 + sd * g * 1.35, r * 1.3), 0.08);
    }
    for z in (if !cfg.fdm { vec![0.0, 0.35, 0.7] } else { vec![0.3] }).into_iter() {
        f.add(Ring(b - d * (0.5 + z), d.unit(), r * 0.95, 0.24), 0.05);
    }
    for t in [0.42, 0.6, 0.8] {
        // rests on the coat
        let p = a + (b - a) * t;
        f.add(Cone(p, p - T.r.0[1] * 1.5, 0.5, 0.75), 0.2);
    }
    Ok(())
}

fn arms(cfg: &Cfg, f: &mut Field) {
    let mut reach = Pair([(v(0.0, 0.0, 0.0), v(0.0, 0.0, 0.0), v(0.0, 0.0, 0.0)); 2]); // elbow, wrist, direction of the forearm
    for (sx, hand, pole) in [(-1.0, FIST, v(-0.8, 0.5, -0.7)), (1.0, HAND, v(0.9, 0.6, -0.1))] {
        let s = T.p(v(sx * 3.25, 0.1, 7.3));
        let (e, _ww) = place::two_bone(s, hand, 4.7, 5.0, pole);
        let (d, b) = ((hand - e).unit(), (e - s).unit());
        let ww = hand - d * 1.15;
        let inn = ((s - e).unit() + d).unit();
        f.add(
            Union(
                vec![
                    Box::new(Ellipsoid(s + b * 0.4, v(1.65, 1.65, 1.9), place::frame(b, UP))),
                    Box::new(Cone(s, e, 1.55, 1.3)),
                    Box::new(Sphere(e - inn * 0.1, 1.28)),
                    Box::new(Cone(e, ww, 1.3, 1.1)),
                ],
                0.35,
            ),
            0.45,
        );
        // sleeve creases, deepest inside the elbow, and quilting rings
        let u = inn.cross(b).unit();
        for (c, ax, t0, sg, rr) in [
            (e, b, -0.8, 1.0, 0.4),
            (e, d, 0.7, 1.0, 0.4),
            (e, b, -1.8, 1.0, 0.32),
            (e, b, -2.8, -1.0, 0.28),
            (e, b, -1.4, -1.0, 0.3),
            (e, d, 1.4, -1.0, 0.26),
        ] {
            let m = (inn * sg - ax * (inn * sg).dot(ax)).unit();
            let aa = linspace(-1.5, 1.5, 11).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &aa.iter().copied().map(|a| c + ax * (t0 + 0.18 * a * a)).collect::<Vec<_>>(),
                &aa.iter().copied().map(|a| m * a.cos() + u * a.sin()).collect::<Vec<_>>(),
                rr,
                rr * 0.6,
                0.2,
                true,
                0.0,
                2.6,
                1.6,
            );
        }
        reach[sx] = (e, ww, d);
    }
    // heavy glove: gauntlet over the sleeve with a wide, scalloped mouth
    let (e, _, d) = reach[-1.0];
    let ln = (FIST - e).len();
    let m0 = FIST - d * (ln - 1.0);
    f.add(sculpt::disc(m0, FIST - d * 0.7, 1.95, 1.25, 0.25), 0.05);
    f.add(Ring(m0 + d * 0.25, d.unit(), 1.82, cfg.pick(0.32, 0.5)), 0.08);
    let (vv, w, _) = frame(d, UP);
    if !cfg.fdm {
        for t in [1.0, 2.7] {
            let rr = 1.95 - 0.7 * t / (ln - 1.7);
            for a in (0..15).map(|i| (2.0 * PI) * i as f64 / 15.0) {
                f.sub(Sphere(m0 + d * t + (vv * a.cos() + w * a.sin()) * (rr + 0.05), 0.15), 0.04);
            }
        }
    }
    let ax = d.cross(UP).unit(); // fist closed on the jesses, knuckles forward, thumb side up
    f.apply_ops(&human::grip_ops(cfg, FIST, (ax.cross(d) * 0.8 + ax * 0.6).unit(), (-d).unit(), 0.62, 1.5, 1.0, 245.0, false));
    f.add(Sphere(FIST, 1.25), 0.3);
    // left hand, with the eagle's hood held by its topknot
    let (_, ww, d) = reach[1.0];
    let (p, q, _) = frame(d, UP);
    let n = cfg.choose(13, 8);
    let ring = (0..n)
        .map(|i| {
            let a = 2.0 * PI * i as f64 / n as f64;
            let o = p * a.cos() + q * a.sin();
            (ww - d * 0.5 + o * 1.2, o)
        })
        .collect::<Vec<_>>();
    f.add(Ring(ww - d * 0.5, d.unit(), 0.95, 0.5), 0.1);
    fur(cfg, f, &ring, |_| d, 0.95, 0.38, 5, 0.3, 0.07);
    f.add(Cone(ww, HAND - d * 0.3, 0.72, 0.75), 0.12);
    f.apply_ops(&human::grip_ops(cfg, HAND, UP + v(0.15, -0.25, 0.0), (ww - HAND).unit(), 0.5, 1.2, 1.0, 245.0, true));
    let k = Local { c: HAND + v(0.1, -0.35, -2.7), r: rot(12.0, 6.0, 20.0), s: 1.0 };
    f.add(Tube::new(&[k.p(v(0.0, 0.0, 0.8)), HAND, HAND + v(0.1, -0.3, 1.5)], &[0.42, 0.48, cfg.r_haft(0.45)], false), 0.08);
    f.add(
        Union(
            vec![
                Box::new(k.ball(v(0.0, 0.0, 0.0), v(1.22, 1.45, 1.35))),
                Box::new(k.cone(v(0.0, -0.7, -0.2), v(0.0, -1.75, -0.45), 0.8, 0.55)),
            ],
            0.3,
        ),
        0.08,
    );
    f.sub(k.ball(v(0.0, 0.05, -1.5), v(0.6, 0.75, 0.75)), 0.12);
    if !cfg.fdm {
        f.add(
            Tube::new(
                &linspace(0.1, 2.6, 13).map(|a| k.p(v(0.0, 1.45 * a.cos(), 1.36 * a.sin()))).collect::<Vec<_>>(),
                &vec![0.24; 13],
                false,
            ),
            0.05,
        );
        for g in [-1.0, 1.0] {
            // eye panels
            f.add(Ring(k.p(v(g * 1.02, -0.45, 0.1)), (k.r * v(g * 1.0, -0.35, 0.1)).unit(), 0.48, 0.17), 0.05);
        }
    }
    for g in cfg.choose(vec![-0.5, 0.0, 0.5], vec![0.0]).into_iter() {
        // plume on the topknot
        let p = HAND + v(0.1, -0.3, 1.3);
        f.add(
            Tube::new(
                &undead::spline(&[p, p + v(g, -0.2, 0.9), p + v(g * 2.2, -0.2, 1.6)], 4),
                &linspace(cfg.pick(0.42, 0.7), cfg.pick(0.31, 0.6), 9).collect::<Vec<_>>(),
                false,
            ),
            0.1,
        );
    }
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(T.p(v(0.0, 0.1, 8.6)), l.p(v(0.0, 0.35, -1.2)), 1.5, 1.4), 0.4);
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 1.0, 1.0, false);
    f.apply_ops(&{
        let mut all: Vec<Op> = body;
        all.extend(det);
        all
    });
    f.add(l.ball(v(0.0, -2.72, -0.75), v(0.36, 0.32, 0.32)), 0.12);
    // shouting: open mouth under the moustache
    f.sub(l.ball(v(0.0, -2.25, -1.62), v(0.48, 0.5, 0.36)), 0.08);
    for sx in [-1.0, 1.0] {
        f.add(l.ball(v(sx * 1.05, -1.62, -0.5), v(0.5, 0.42, 0.38)), 0.15); // high cheekbones
        let qq = undead::spline(&[l.p(v(sx * 0.2, -2.3, 0.5)), l.p(v(sx * 0.75, -2.22, 0.72)), l.p(v(sx * 1.4, -1.75, 0.45))], 4);
        f.add(Tube::new(&qq, &linspace(cfg.r_feature(0.24), cfg.r_feature(0.3), qq.len()).collect::<Vec<_>>(), false), 0.07); // bushy brows
        if !cfg.fdm {
            f.sub(l.sphere(v(sx * 0.62, -2.3, 0.02), 0.13), 0.03);
            for dz in [-0.1, 0.16] {
                // squint lines
                f.sub(l.cone(v(sx * 1.1, -1.95, dz), v(sx * 1.5, -1.6, dz * 2.2), 0.09, 0.09), 0.04);
            }
        }
        // long thin moustache
        let qq = undead::spline(
            &[
                l.p(v(sx * 0.08, -2.5, -1.1)),
                l.p(v(sx * 0.7, -2.4, -1.15)),
                l.p(v(sx * 1.1, -2.1, -1.75)),
                l.p(v(sx * 1.2, -2.15, -2.7)),
            ],
            5,
        );
        f.add(
            Tube::new(
                &qq,
                &linspace(0.0, 1.0, qq.len())
                    .map(|t| interp(t, &[0.0, 0.3, 0.7, 1.0], &[0.27, 0.36, 0.33, cfg.r_feature(0.2)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.07,
        );
    }
    // wispy beard, blown to his left
    for (i, x) in linspace(-0.62, 0.62, cfg.choose(5, 3)).enumerate() {
        let qq = undead::spline(
            &[
                l.p(v(x, -1.95 - 0.2 * (2.0 * x).cos(), -2.05)),
                l.p(v(x * 0.9 + 0.15, -2.35, -3.0)),
                l.p(v(x * 0.55 + 0.55, -2.25, -4.1 - 0.35 * (i % 2) as f64)),
            ],
            5,
        );
        f.add(
            Tube::new(
                &qq,
                &linspace(0.0, 1.0, qq.len())
                    .map(|t| interp(t, &[0.0, 0.5, 1.0], &[0.42, 0.42, cfg.r_feature(0.2)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            cfg.pick(0.07, 0.2),
        );
    }
    // fox-fur hat: cloth crown, deep fur brim, ear flaps and neck flap
    f.add(l.ball(v(0.0, 0.35, 1.55), v(2.25, 2.5, 2.3)), 0.1);
    f.add(l.cone(v(0.0, 0.4, 3.3), v(0.0, 0.4, 4.0), 0.6, 0.42), 0.35);
    if !cfg.fdm {
        // seams of the crown
        for a in (0..4).map(|i| PI * i as f64 / 4.0) {
            f.sub(
                Tube::new(
                    &linspace(-1.2, 1.2, 19)
                        .map(|b| l.p(v(2.3 * a.cos() * b.sin(), 0.35 + 2.55 * a.sin() * b.sin(), 1.55 + 2.35 * b.cos())))
                        .collect::<Vec<_>>(),
                    &vec![0.13; 19],
                    false,
                ),
                0.08,
            );
        }
        f.add(l.sphere(v(0.0, 0.4, 4.05), 0.5), 0.08);
    }
    let brim = linspace(0.0, 2.0 * PI, 33)
        .map(|a| l.p(v(2.35 * a.sin(), 0.3 - 2.55 * a.cos(), 1.45 + 0.45 * a.cos())))
        .collect::<Vec<_>>();
    f.add(Tube::new(&brim, &vec![0.85; 33], false), 0.2);
    for sx in [-1.0, 1.0] {
        f.add(
            Union(
                vec![
                    Box::new(l.ball(v(sx * 2.1, 0.75, -0.6), v(0.7, 1.15, 1.7))),
                    Box::new(l.ball(v(sx * 2.3, 0.75, -2.0), v(0.7, 1.0, 1.2))),
                ],
                0.4,
            ),
            0.25,
        );
    }
    f.add(l.ball(v(0.0, 2.3, -0.7), v(1.75, 0.85, 2.3)), 0.3);
    let ctr = l.p(v(0.0, 0.3, 1.3));
    let _step = cfg.choose(17, 11) as f64;
    let mut pts: Vec<(V3, V3)> = Vec::new();
    for i in 0..33 {
        let b = brim[i];
        let o = (b - ctr).unit();
        for e in linspace(-0.9, 1.2, cfg.choose(4, 3)) {
            let n = (o * e.cos() + HEAD_R.0[2] * e.sin()).unit();
            pts.push((b + n * 0.8, n));
        }
    }
    if cfg.fdm {
        pts = pts.iter().copied().step_by(2).collect::<Vec<_>>();
    }
    fur(
        cfg,
        f,
        &pts,
        |q: V3| {
            HEAD_R.0[2].cross((q - ctr).unit()) * 0.9 * (if (q - HEAD_C).dot(HEAD_R.0[0]) > 0.0 { 1.0 } else { -1.0 })
                - HEAD_R.0[2] * 0.3
        },
        1.2,
        0.36,
        7,
        0.3,
        0.07,
    );
    for sx in [-1.0, 1.0] {
        let c = l.p(v(sx * 2.0, 0.75, -1.2));
        fur(
            cfg,
            f,
            &shell(f, c, HEAD_R, v(0.9, 1.3, 2.4), cfg.choose(70, 40), 0, |u: V3| u[0] * sx > 0.1 && u[1] > -0.8),
            |_| -HEAD_R.0[2],
            1.1,
            0.36,
            (8.0 + sx) as u64,
            0.3,
            0.07,
        );
    }
    fur(
        cfg,
        f,
        &shell(f, l.p(v(0.0, 2.1, -0.9)), HEAD_R, v(1.8, 0.9, 2.4), cfg.choose(90, 46), 0, |u: V3| u[1] > 0.0),
        |_| -HEAD_R.0[2],
        1.4,
        0.38,
        12,
        0.3,
        0.07,
    );
    // fur collar
    let col = linspace(0.7, 2.0 * PI - 0.7, 25)
        .map(|a| T.p(v(2.0 * a.sin(), 0.1 - 1.9 * a.cos(), 8.5 - 0.7 * a.cos())))
        .collect::<Vec<_>>();
    f.add(Tube::new(&col, &vec![0.85; 25], false), 0.2);
    let mut pts: Vec<(V3, V3)> = Vec::new();
    for q in col.iter().copied().step_by(cfg.choose(1, 2)) {
        let o = (q - T.p(v(0.0, 0.1, 8.7))).unit();
        for e in [-0.5_f64, 0.35, 1.0] {
            let n = (o * e.cos() + T.r.0[2] * e.sin()).unit();
            pts.push((q + n * 0.8, n));
        }
    }
    fur(cfg, f, &pts, |_| T.r.0[2] * -0.8 + v(0.3, 0.0, 0.0), 1.1, 0.36, 15, 0.3, 0.07);
    st.crown = l.p(v(0.0, 0.4, 4.5))[2] - H;
}

fn eagle(cfg: &Cfg, f: &mut Field, seed: u64) {
    let mut rng = Rng::new(seed);
    let r = E.r;
    // body, neck, thighs
    f.add(
        Union(
            vec![
                Box::new(E.ball(v(0.0, 0.3, 0.0), v(1.85, 3.3, 1.9))),
                Box::new(E.ball(v(0.0, -1.4, 0.05), v(1.9, 1.9, 2.0))),
                Box::new(E.cone(v(0.0, -2.0, 0.7), v(0.0, -3.5, 1.95), 1.5, 1.15)),
                Box::new(E.cone(v(0.0, 2.4, 0.0), v(0.0, 4.0, 0.1), 1.35, 0.9)),
            ],
            0.7,
        ),
        0.0,
    );
    for sx in [-1.0, 1.0] {
        let (hip, knee) = (E.p(v(sx * 1.1, 0.6, -0.9)), E.p(v(sx * 1.35, -0.7, -2.5)));
        let foot = FIST + (r.0[0] * sx * 0.95).zip(v(1.0, 1.0, 0.0), |a, b| a * b) + v(-0.1, -0.1, 1.75);
        let ank = foot + v(0.0, 0.45, 1.1);
        f.add(
            Union(
                vec![
                    Box::new(Cone(hip, knee, 1.25, 0.88)),
                    Box::new(Cone(knee, ank, 0.88, 0.7)),
                    Box::new(Cone(ank, foot, 0.7, 0.62)),
                ],
                0.3,
            ),
            0.4,
        );
        for t in linspace(0.0, 0.8, 5) {
            // trouser feathers
            let p = if t < 0.6 { hip + (knee - hip) * t } else { knee + (ank - knee) * (t - 0.6) / 0.6 };
            let ad = (ank - hip).unit();
            let (u, vv, _) = frame(ad, UP);
            for a in (0..6).map(|i| (2.0 * PI) * i as f64 / 6.0).map(|w| w + 0.5 * t * 5.0) {
                let n = u * a.cos() + vv * a.sin();
                let q = f.surface_point(p, n, 1.8);
                if let Some(q) = q {
                    f.add(feather(cfg, q - n * 0.18, ad + n * 0.08, n, 1.25, 0.5, cfg.pick(0.3, 0.55), 0.1, 0.0, 0.0, 2.8), 0.05);
                }
            }
        }
        // toes over the fist, talons sunk in the leather
        let fw = (-r.0[1]).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
        let lt = fw.cross(UP);
        for a in [-38.0_f64, 0.0, 38.0, 180.0] {
            let d = fw * a.to_radians().cos() + lt * a.to_radians().sin();
            let qq =
                undead::spline(&[foot, foot + d * 0.8 + UP * 0.18, foot + d * 1.45 - UP * 0.35, foot + d * 1.75 - UP * 1.15], 4);
            f.add(
                Tube::new(
                    &qq,
                    &linspace(0.0, 1.0, qq.len())
                        .map(|w| interp(w, &[0.0, 0.6, 1.0], &[0.48, 0.42, cfg.r_feature(0.24)]))
                        .collect::<Vec<_>>(),
                    false,
                ),
                0.08,
            );
        }
        // jess: a strap from the leg down into the fist, its end hanging
        let j = vec![
            ank - UP * 0.4,
            foot + v(sx * 0.2, 1.3, -0.6),
            FIST + v(sx * 0.5 - 0.3, 1.7, -1.2),
            FIST + v(sx * 0.7 - 0.5, 1.3, -3.4),
            FIST + v(sx * 0.9 - 0.5, 0.9, -5.0),
        ];
        f.add(Tube::new(&undead::spline(&j, 5), &vec![cfg.r_haft(0.45); 21], false), 0.08);
        f.add(Ring(ank - UP * 0.35, UP, 0.62, 0.3), 0.05);
    }
    // wings
    for sx in [-1.0, 1.0] {
        let mm = v(sx, 1.0, 1.0);
        let line = undead::spline(&WING.clone(), 10);
        let ls = linspace(0.0, 1.0, line.len()).collect::<Vec<_>>();
        let at = |s: f64| {
            let p = V3(std::array::from_fn(|i| interp(s, &ls, &line.iter().map(|r| r[i]).collect::<Vec<_>>())));
            let nn = v(-0.45, -0.75, 0.1 - 0.5 * (1.0 - s)).unit(); // ventral face
            let d = V3(std::array::from_fn(|i| interp(s, &DS, &DV.iter().map(|r| r[i]).collect::<Vec<_>>())));
            let d = (d - nn * d.dot(nn)).unit();
            (E.p(p.zip(mm, |a, b| a * b)), r * d.zip(mm, |a, b| a * b), r * nn.zip(mm, |a, b| a * b), interp(s, &DS, &DL))
        };
        let rad = |s: f64| interp(s, &[0.0, 0.15, 0.35, 0.66, 1.0], &[1.25, 1.1, 0.85, 0.72, 0.45]);
        let ss = linspace(0.0, 1.0, 40).collect::<Vec<_>>();
        f.add(
            Tube::new(
                &ss.iter().copied().map(|s| at(s).0).collect::<Vec<_>>(),
                &ss.iter().copied().map(|s| rad(s)).collect::<Vec<_>>(),
                false,
            ),
            0.5,
        );
        let t = cfg.pick(0.38, 0.7);
        for (i, s) in linspace(0.04, 0.64, 13).chain(linspace(0.68, 1.0, 8)).enumerate() {
            let (p, d, nn, mut l) = at(s);
            let prim = i >= 13;
            let side = d.cross(nn) * sx;
            while {
                let q = p + d * l;
                q[0].hypot(q[1])
            } > 11.9
                && l > 2.0
            {
                l -= 0.1;
            }
            f.add(
                feather(
                    cfg,
                    p,
                    d,
                    nn + side * 0.16,
                    l * rng.uniform(0.97, 1.03),
                    if prim { 0.8 } else { 0.92 },
                    t,
                    if prim { 0.55 } else { 0.3 },
                    (if prim { -0.35 } else { 0.15 }) * sx,
                    cfg.pick(0.09, 0.0),
                    if prim { 3.0 } else { 6.0 },
                ),
                0.03,
            );
        }
        for face in [1.0, -1.0] {
            for (frac, off, n) in [(0.5, 0.34, 14), (0.29, 0.58, 16)] {
                for j in 0..n {
                    let (p, d, nn, l) = at(0.03 + 0.94 * (j as f64 + 0.25) / n as f64);
                    f.add(
                        feather(
                            cfg,
                            p + nn * face * off * 0.9,
                            d - nn * face * 0.05,
                            nn * face,
                            l * frac * rng.uniform(0.93, 1.07),
                            0.62,
                            cfg.pick(0.3, 0.55),
                            0.08,
                            0.0,
                            cfg.pick(0.06, 0.0),
                            4.0,
                        ),
                        0.04,
                    );
                }
            }
            for j in 0..15 {
                // marginal coverts
                let s = 0.05 + 0.92 * j as f64 / 15.0;
                let (p, d, nn, _l) = at(s);
                let o = (nn * face * 0.8 - d * 0.35).unit();
                f.add(
                    feather(cfg, p + o * (rad(s) - 0.12), d + o * 0.05, o, 1.35, 0.52, cfg.pick(0.28, 0.45), 0.05, 0.0, 0.0, 4.0),
                    0.05,
                );
            }
        }
    }
    // tail, fanned
    for j in [-4.0_f64, 4.0, -3.0, 3.0, -2.0, 2.0, -1.0, 1.0, 0.0] {
        let a = (9.5 * j).to_radians();
        let d = v(a.sin(), a.cos(), 0.02);
        f.add(
            feather(
                cfg,
                E.p(v(0.22 * j, 2.9, 0.15 - 0.06 * j.abs())),
                r * d,
                r * v(0.1 * j.signum(), 0.0, 1.0),
                6.0 - 0.1 * j.abs(),
                0.8,
                cfg.pick(0.38, 0.7),
                0.4,
                0.0,
                cfg.pick(0.09, 0.0),
                7.0,
            ),
            0.03,
        );
    }
    for face in [1.0, -1.0] {
        for j in linspace(-2.5, 2.5, 5) {
            let a = (9.0 * j).to_radians();
            f.add(
                feather(
                    cfg,
                    E.p(v(0.3 * j, 2.6, 0.15 + face * 0.5)),
                    r * v(a.sin(), a.cos(), 0.0),
                    r.0[2] * face,
                    3.0,
                    0.62,
                    cfg.pick(0.3, 0.55),
                    0.0,
                    0.0,
                    cfg.pick(0.06, 0.0),
                    4.0,
                ),
                0.05,
            );
        }
    }
    // contour feathers: rows shingled from the tail forward; long gold hackles on the neck
    let axis = vec![
        (3.0, 0.05),
        (2.1, 0.05),
        (1.2, 0.0),
        (0.3, 0.0),
        (-0.6, 0.0),
        (-1.5, 0.2),
        (-2.2, 0.75),
        (-2.75, 1.25),
        (-3.2, 1.7),
    ];
    for (i, (y, z)) in axis.iter().copied().enumerate() {
        let neck = i > 5;
        let nn2 = if neck { 11 } else { 13 };
        for j in 0..nn2 {
            let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / nn2 as f64;
            let n = r * v(a.sin(), 0.0, a.cos());
            let q = f.surface_point(E.p(v(0.0, y, z)), n, 2.5);
            let Some(q) = q else {
                continue;
            };
            if r.inv(q - E.c)[0].abs() > 1.75 {
                continue;
            }
            let g = human::grad(f, q);
            let fl = r * (if neck { v(0.0, 1.0, -0.75) } else { v(0.0, 1.0, 0.0) });
            let fl = fl - g * fl.dot(g);
            if fl.len() > 0.25 {
                f.add(
                    feather(
                        cfg,
                        q - g * 0.16,
                        fl.unit() + g * 0.08,
                        g,
                        if neck { 1.9 } else { 1.7 },
                        if neck { 0.42 } else { 0.6 },
                        cfg.pick(0.28, 0.45),
                        0.16,
                        0.0,
                        0.0,
                        2.4,
                    ),
                    0.05,
                );
            }
        }
    }
    // head: flat crown, hooked beak open in a scream
    let k = Local { c: E.p(v(0.0, -3.95, 2.35)), r: r * rot(20.0, 0.0, 8.0), s: 0.72 };
    let mut h = vec![
        add(k.ball(v(0.0, 0.0, 0.0), v(1.75, 2.3, 1.65)), 0.4),
        add(k.ball(v(0.0, -1.4, -0.1), v(1.3, 1.5, 1.2)), 0.35),
        add(
            Tube::new(
                &undead::spline(
                    &[(0.0, -1.6, 0.2), (0.0, -3.1, 0.4), (0.0, -4.3, -0.1), (0.0, -4.85, -1.2), (0.0, -4.8, -2.1)]
                        .into_iter()
                        .map(|q| k.p(v(q.0, q.1, q.2)))
                        .collect::<Vec<_>>(),
                    5,
                ),
                &linspace(0.0, 1.0, 21)
                    .map(|w| interp(w, &[0.0, 0.25, 0.5, 0.75, 1.0], &[0.85, 0.82, 0.68, 0.48, cfg.pick(0.28, 0.48)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.15,
        ),
        add(
            Tube::new(
                &undead::spline(
                    &[(0.0, -0.9, -1.0), (0.0, -2.3, -2.1), (0.0, -3.6, -2.7)]
                        .into_iter()
                        .map(|q| k.p(v(q.0, q.1, q.2)))
                        .collect::<Vec<_>>(),
                    5,
                ),
                &linspace(0.75, cfg.pick(0.34, 0.5), 11).collect::<Vec<_>>(),
                false,
            ),
            0.15,
        ),
        sub(k.cone(v(0.0, -2.2, -0.95), v(0.0, -4.0, -1.55), 0.32, 0.5), 0.08),
    ];
    for sx in [-1.0, 1.0] {
        h.push(sub(k.ball(v(sx * 1.45, -1.35, 0.3), v(0.5, 0.75, 0.5)), 0.12));
        h.push(add(k.sphere(v(sx * 1.08, -1.35, 0.3), 0.55), 0.03));
        h.push(add(
            Tube::new(
                &[k.p(v(sx * 0.7, -2.4, 0.75)), k.p(v(sx * 1.3, -1.5, 1.0)), k.p(v(sx * 1.5, -0.3, 0.9))],
                &[0.26, 0.34, 0.3],
                false,
            ),
            0.08,
        ));
    }
    f.apply_ops(&h);
    for (y, m) in [(0.3, 7), (1.3, 7)] {
        for j in 0..m {
            let a = (-120.0 + 240.0 * j as f64 / (m as f64 - 1.0)).to_radians();
            let n = k.r * v(a.sin(), 0.0, a.cos());
            let q = f.surface_point(k.p(v(0.0, y, 0.0)), n, 1.9);
            if let Some(q) = q {
                f.add(
                    feather(
                        cfg,
                        q - n * 0.12,
                        k.r * v(0.0, 1.0, -0.35) + n * 0.2,
                        n,
                        1.7,
                        0.4,
                        cfg.pick(0.28, 0.45),
                        0.22,
                        0.0,
                        0.0,
                        2.3,
                    ),
                    0.05,
                );
            }
        }
    }
}

fn drape(f: &Field, x: f64, y: f64, up: f64) -> V3 {
    let q = f.surface_point(at(x, y, -0.4), UP, 8.0);
    q.unwrap_or(at(x, y, 0.0)) + UP * up
}

fn rocks(f: &mut Field) {
    f.add(shard(&[5.4, -5.6], H - 0.2, 3.1, BOOT_TOP + 0.25, &[0.0, 0.0], 41, 6, 0.04), 0.08);
    f.add(shard(&[8.4, -3.0], H - 0.2, 1.9, 2.1, &[0.0, 8.0], 43, 5, 0.25), 0.08);
    f.add(shard(&[2.0, -7.6], H - 0.2, 1.7, 1.6, &[8.0, 0.0], 44, 5, 0.25), 0.08);
    f.add(shard(&[-5.6, -4.0], H - 0.2, 3.2, 2.4, &[3.0, -4.0], 47, 7, 0.12), 0.08);
    f.add(shard(&[7.6, 5.6], H - 0.2, 1.8, 1.7, &[-6.0, 6.0], 49, 5, 0.25), 0.08);
    let mut rng = Rng::new(6);
    for _ in 0..14 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(5.0, 10.4));
        let s = rng.uniform(0.35, 0.7);
        f.add(Ellipsoid(at(r * a.cos(), r * a.sin(), 0.15), v(s * 1.3, s, s * 0.8), rot(0.0, 0.0, a.to_degrees())), 0.1);
    }
}

/// A fox skin thrown over the low rock: head hanging to the front, legs spread, brush trailing behind.
fn pelt(cfg: &Cfg, f: &mut Field) {
    let spine = vec![(-7.2, 0.6), (-6.7, -1.4), (-6.0, -3.6), (-5.3, -5.8), (-4.6, -7.8)];
    let s = undead::spline(&spine.iter().map(|(x, y)| v(*x, *y, 0.0)).collect::<Vec<_>>(), 5)
        .into_iter()
        .map(|q| drape(f, q[0], q[1], 0.2))
        .collect::<Vec<_>>();
    let hw = linspace(0.0, 1.0, s.len())
        .map(|t| interp(t, &[0.0, 0.2, 0.55, 0.8, 1.0], &[1.0, 1.75, 1.6, 1.75, 0.95]))
        .collect::<Vec<_>>();
    let side = v(2.6, 0.75, 0.0).unit();
    let mut prims: Vec<Box<dyn Prim>> = Vec::new();
    for (p, w) in s.iter().copied().zip(hw.iter().copied()) {
        let [a, b] = [p - side * w, p + side * w].map(|q| drape(f, q[0], q[1], 0.12));
        prims.push(Box::new(Tube::new(
            &[a, (a + p) / 2.0 + UP * 0.05, p, (b + p) / 2.0 + UP * 0.05, b],
            &[0.42, 0.5, 0.55, 0.5, 0.42],
            false,
        )));
    }
    for (i, g, e) in [(4, -1.0, (-1.5, 0.9)), (4, 1.0, (1.6, 0.9)), (16, -1.0, (-1.7, -0.9)), (16, 1.0, (1.6, -0.6))] {
        let a = s[i] + side * g * hw[i] * 0.8;
        let q = [0.0, 0.35, 0.7, 1.0].into_iter().map(|t| drape(f, a[0] + e.0 * t, a[1] + e.1 * t, 0.15)).collect::<Vec<_>>();
        prims.push(Box::new(Tube::new(&q, &[0.62, 0.55, 0.48, 0.5], false)));
    }
    f.add(Union(prims, 0.25), 0.05);
    let mut pts: Vec<(V3, V3)> = Vec::new();
    for (p, w) in s[1..].iter().copied().zip(hw[1..].iter().copied()) {
        for t in linspace(-0.95, 0.95, cfg.choose(7, 4)) {
            let [x, y] = [(p + side * w * t)[0], (p + side * w * t)[1]];
            let q = drape(f, x, y, 0.0);
            pts.push((q, human::grad(f, q)));
        }
    }
    fur(cfg, f, &pts, |_| v(-0.3, 1.0, 0.0), 1.25, 0.34, 21, 0.22, 0.07);
    // brush
    let bb = undead::spline(
        &[drape(f, -7.3, 0.4, 0.3), drape(f, -8.4, 1.6, 0.8), drape(f, -9.3, 3.0, 0.9), drape(f, -9.8, 4.3, 0.6)],
        6,
    );
    f.add(
        Tube::new(
            &bb,
            &linspace(0.0, 1.0, bb.len())
                .map(|h| interp(h, &[0.0, 0.25, 0.7, 1.0], &[0.55, 0.95, 1.05, 0.45]))
                .collect::<Vec<_>>(),
            false,
        ),
        0.15,
    );
    let mut pts: Vec<(V3, V3)> = Vec::new();
    for i in 1..bb.len() - 1 {
        let ax = (bb[i + 1] - bb[i - 1]).unit();
        let (u, vv, _) = frame(ax, UP);
        for a in linspace(-1.4, 1.4, cfg.choose(5, 3)) {
            let n = vv * a.cos() + u * a.sin();
            let q = f.surface_point(bb[i], n, 2.0);
            if let Some(q) = q {
                pts.push((q, n));
            }
        }
    }
    fur(cfg, f, &pts, |_| (bb[bb.len() - 1] - bb[0]).unit(), 1.4, 0.36, 22, 0.3, 0.07);
    // head, flat on the rock's front edge, chin down
    let c = drape(f, -4.4, -8.0, 0.55);
    let l = Local { c, r: rot(16.0, 0.0, 14.0), s: 1.0 };
    f.add(
        Union(
            vec![
                Box::new(l.ball(v(0.0, 0.0, 0.0), v(1.3, 1.25, 0.85))),
                Box::new(l.cone(v(0.0, -0.8, -0.1), v(0.0, -2.3, -0.3), 0.72, 0.42)),
            ],
            0.3,
        ),
        0.12,
    );
    f.add(l.sphere(v(0.0, -2.55, -0.2), 0.36), 0.05);
    for g in [-1.0, 1.0] {
        f.add(l.cone(v(g * 0.8, 0.45, 0.45), v(g * 1.2, 0.95, 1.7), 0.62, cfg.pick(0.3, 0.48)), 0.1);
        f.sub(l.ball(v(g * 0.95, 0.15, 1.05), v(0.24, 0.3, 0.5)), 0.08);
        f.sub(l.cone(v(g * 0.42, -0.95, 0.52), v(g * 0.85, -0.5, 0.5), 0.16, 0.16), 0.05);
        f.add(l.ball(v(g * 1.15, -0.1, -0.25), v(0.55, 0.85, 0.5)), 0.15);
    }
}

fn perch(cfg: &Cfg, f: &mut Field) {
    let [x, y] = PERCH;
    let a = at(x, y, -0.3);
    let b = at(x + 0.15, y - 0.1, 8.0);
    f.add(sculpt::disc(a, b, 0.95, 0.8, 0.15), 0.15);
    let d = v(0.72, 0.7, 0.0).unit();
    f.add(Tube::new(&[b - d * 2.9, b + d * 2.9], &[0.95, 0.95], false), 0.15);
    for g in [-1.0, 1.0] {
        f.add(sculpt::disc(b + d * g * 2.7, b + d * g * 3.5, 0.72, 0.72, 0.12), 0.05);
        f.add(Cone(b - UP * 2.4, b + d * g * 1.9, cfg.r_haft(0.48), cfg.r_haft(0.48)), 0.12);
    }
    if !cfg.fdm {
        for t in common::arange(-2.4, 2.5, 0.6) {
            // leather winding
            f.sub(Ring(b + d * t, (d + UP * 0.25).unit(), 1.05, 0.15), 0.08);
        }
        for z in [1.5, 3.0, 4.2] {
            f.sub(Cone(at(x - 0.9, y - 0.4, z), at(x - 0.6, y - 0.85, z + 1.3), 0.14, 0.14), 0.05);
        }
    }
    // leash, tied round the post
    f.add(Ring(at(x, y, 4.4), (UP + v(0.15, 0.0, 0.0)).unit(), 0.92, cfg.pick(0.34, 0.45)), 0.06);
    let q = undead::spline(
        &[
            at(x + 0.8, y - 0.5, 4.3),
            at(x + 1.2, y - 0.9, 2.6),
            at(x + 1.0, y - 1.3, 0.9),
            at(x + 1.9, y - 1.9, 0.45),
            at(x + 3.2, y - 1.4, 0.4),
        ],
        5,
    );
    f.add(Tube::new(&q, &vec![cfg.r_haft(0.45); q.len()], false), 0.1);
}

fn grass(cfg: &Cfg, f: &mut Field) {
    let mut rng = Rng::new(31);
    for (x, y, n, h) in [
        (9.4, 0.6, 6, 3.4),
        (2.6, 9.3, 7, 3.6),
        (-1.2, -9.4, 6, 2.6),
        (9.0, -6.2, 5, 2.6),
        (-10.0, -2.2, 5, 3.0),
        (5.6, 8.0, 6, 3.0),
        (-3.4, 9.6, 6, 3.2),
        (-0.9, -5.6, 5, 2.4),
        (1.6, -10.2, 4, 2.2),
        (10.0, 3.2, 5, 2.8),
    ] {
        for i in 0..cfg.choose(n, 3) {
            let a = 2.0 * PI * i as f64 / n as f64 + rng.uniform(-0.4, 0.4);
            let l = h * rng.uniform(0.75, 1.15);
            let foot = |r: f64, z: f64| at(x + r * a.cos(), y + r * a.sin(), z);
            let q = undead::spline(&[foot(0.35, -0.2), foot(0.65, l * 0.55), foot(1.15 + 0.25 * l, l)], 5);
            f.add(
                Tube::new(
                    &q,
                    &linspace(0.0, 1.0, q.len())
                        .map(|t| interp(t, &[0.0, 0.5, 1.0], &cfg.choose(v(0.54, 0.5, 0.37), v(0.75, 0.66, 0.58)).0))
                        .collect::<Vec<_>>(),
                    false,
                ),
                0.1,
            );
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1845;
    let mut st = State::default();
    let (r, _, r_top) = base_dims(DIAM);
    let h = cfg.vox(cfg.pick(0.139, 0.142));
    let lo = at(-r, -r, -0.7);
    let mut f = Field::new(lo, at(r, r, 32.0), h); // hunter
    legs(cfg, &mut f)?;
    coat(cfg, &mut f)?;
    arms(cfg, &mut f);
    head(cfg, &mut st, &mut f);
    let mut e = Field::new(at(-r, -r, 15.0), at(r, r, 43.0), h);
    eagle(cfg, &mut e, 1845);
    let mut b = Field::new(lo, at(r, r, 11.0), h);
    rocks(&mut b);
    pelt(cfg, &mut b);
    perch(cfg, &mut b);
    grass(cfg, &mut b);
    let base = textured_base(DIAM, Style::Rocky, seed, cfg)?;
    let mut out = base.clone();
    for (mut g, blur, grow) in [(b, 0.6, 0.05), (f, 0.6, 0.05), (e, 0.9, 0.12)] {
        if cfg.fdm { // round off the thinnest edges and thicken everything a little
            g.map(|_, d| d.clamp(-1.0, 1.0));
            g.blur(blur);
            g.map(|_, d| d - grow);
        }
        g.map(|p, d| {
            let rim = (p[0].powi(2) + p[1].powi(2)).sqrt() - (if p[2] < H + 1.0 { r_top - 0.1 } else { r - 0.1 });
            d.max(H - 0.6 - p[2]).max(rim)
        });
        g.fill_voids();
        out = out.union(&g.to_solid()?);
    }
    let out = largest(out);
    figure(out, &[("crown", st.crown)])
}
