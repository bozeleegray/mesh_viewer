//! Crocodile Hunter (#1802), Medium NPC, 25 mm base: a swamp hunter tying a live crocodile's jaws shut.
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
use crate::noise::Noise2;
use crate::noise::Noise3;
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
/// mud level above the base top
const MUD: f64 = 0.45;
static T: LazyLock<Local> = LazyLock::new(|| Local { c: at(-1.2, 1.2, 10.7), r: rot(-22.0, -4.0, 7.0), s: 1.0 });
/// looking down at the jaws
const HEAD_R: M3 = M3([
    v(0.9794128730990714, -0.1726969147805622, 0.10452846326765347),
    v(0.15313465166862697, 0.9729982292294285, 0.1726969147805622),
    v(-0.13153023403822495, -0.15313465166862697, 0.9794128730990714),
]);
const HEAD_C: V3 = v(-2.4617931727422544, 4.8088609674880285, 25.520413095349163);
const HS: f64 = 1.05;
const TORSO: [[f64; 4]; 8] = [
    [-2.2, 2.3, 2.0, 0.1],
    [-0.4, 2.7, 2.2, 0.1],
    [1.8, 2.5, 1.95, 0.0],
    [4.0, 2.75, 2.05, -0.05],
    [6.0, 3.2, 2.2, -0.05],
    [7.5, 3.15, 1.95, 0.05],
    [8.7, 2.05, 1.55, 0.15],
    [9.6, 1.35, 1.3, 0.1],
];
const C_R: M3 = M3([
    v(-0.4071592303947147, 0.9133571925070627, 0.0),
    v(-0.913174432976639, -0.4070777592787427, -0.020003821094778513),
    v(-0.01827063387454046, -0.00814474040190358, 0.9997999035515097),
]);
static CR: LazyLock<Local> = LazyLock::new(|| Local { c: at(4.0, -3.7, 2.35), r: C_R, s: 1.0 });
const HEAD_Y: [f64; 9] = [-3.4, 0.0, 2.0, 4.0, 6.0, 8.0, 9.4, 10.4, 11.1];
static C_W: LazyLock<Pchip> = LazyLock::new(|| Pchip::new(HEAD_Y.to_vec(), vec![2.7, 3.15, 2.85, 2.2, 1.8, 1.6, 1.8, 1.6, 1.0]));
static C_T: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(HEAD_Y.to_vec(), vec![2.1, 2.05, 1.75, 1.3, 1.08, 0.98, 1.2, 1.1, 0.6]));
static C_B: LazyLock<Pchip> = LazyLock::new(|| Pchip::new(HEAD_Y.to_vec(), vec![2.2, 2.2, 1.9, 1.6, 1.4, 1.3, 1.3, 1.2, 0.8]));
const LEGS: Pair<(V3, V3, V3, M3)> = Pair([
    (
        v(-2.6027317078975507, 0.9145402561167579, 13.521375528681869),
        v(-4.0, -0.9, 10.100000000000001),
        v(-4.5, 3.0, 5.95),
        M3([v(0.882947592858927, -0.4694715627858908, 0.0), v(0.4694715627858908, 0.882947592858927, 0.0), v(0.0, 0.0, 1.0)]),
    ),
    (
        v(0.28605229966309653, 1.0824089633318559, 13.798408116656235),
        v(1.9, -3.7, 13.399999999999999),
        v(0.4470838991998355, -4.239854165416941, 8.864743644609003),
        M3([
            v(0.9945218953682733, 0.10452846326765347, 0.0),
            v(-0.10413070090691416, 0.9907374393020275, 0.08715574274765817),
            v(0.009110255854363642, -0.08667829446963064, 0.9961946980917455),
        ]),
    ),
]);
const FISTS: Pair<V3> = Pair([v(-7.4, -1.7, 21.8), v(4.5, -4.9, 18.6)]);
const KNOT: V3 = v(-3.007334032780011, -6.714265124850498, 6.847680819829373);
const BODY: [V3; 10] = [
    v(4.2, -3.6, 5.2),
    v(6.7, -1.9, 5.2),
    v(8.1, 1.4, 5.1),
    v(7.3, 5.2, 5.0),
    v(4.4, 8.1, 4.7),
    v(0.9, 9.3, 4.7),
    v(-2.6, 9.4, 5.9),
    v(-5.4, 8.5, 8.2),
    v(-6.7, 7.3, 11.2),
    v(-6.0, 6.7, 13.8),
];
const BODY_R: [f64; 10] = [2.5, 2.6, 2.75, 2.5, 2.1, 1.75, 1.45, 1.15, 0.85, 0.5];
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
    arms: Pair<(V3, V3, V3, V3)>,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Torso in the frame T. grow offsets it; vest=True cuts it to an open-fronted waistcoat.
struct Torso {
    g: f64,
    vest: bool,
    f: Vec<Pchip>,
    lo: V3,
    hi: V3,
}

impl Torso {
    fn new(grow: f64, vest: bool) -> Torso {
        let f_ = (1..4)
            .map(|i| Pchip::new(TORSO.iter().map(|r| r[0]).collect::<Vec<_>>(), TORSO.iter().map(|r| r[i]).collect::<Vec<_>>()))
            .collect::<Vec<_>>();
        Torso { g: grow, vest, f: f_, lo: T.p(v(0.0, 0.0, 3.7)) - V3::splat(7.6), hi: T.p(v(0.0, 0.0, 3.7)) + V3::splat(7.6) }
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
        let (lo, hi) = (TORSO[0][0] - z0, z0 - TORSO[TORSO.len() - 1][0]);
        if !self.vest {
            return smax(0.85 * (r - rc - self.g), lo.max(hi), 0.2);
        }
        let rc = rc + 0.3 * ((2.2 - z0) / 2.5).clamp(0.0, 1.0); // skirt of the vest flares over the hips
        let edge = 1.25 + 0.05 * (z0 - 4.5).abs().powf(1.5) + 0.12 * (2.3 * z0).sin(); // half-width of the front opening
        let front = if y < 0.0 { edge - x.abs() } else { -5.0 };
        let hem = -0.7 + 0.25 * (5.0 * th).sin() + 0.15 * (11.0 * th).sin() - z0;
        smax(smax(0.85 * (r - rc - self.g), hem.max(z0 - 8.7), 0.15), front, 0.15)
    }
}

fn on_torso(f: &Field, deg: f64, z: f64) -> Result<(V3, V3)> {
    let a = deg.to_radians();
    let q = f.surface_point(T.p(v(0.0, 0.0, z)), T.r * v(a.sin(), -a.cos(), 0.0), 4.8).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

/// Height of the wavy lip line along the snout.
fn lip(y: f64) -> f64 {
    0.2 * (1.35 * y + 0.4).sin() + 0.3 * ((2.5 - y) / 3.0).clamp(0.0, 1.0)
}

struct CrocHead {
    lo: V3,
    hi: V3,
}

impl CrocHead {
    fn new() -> CrocHead {
        CrocHead { lo: CR.p(v(0.0, 4.0, 0.0)) - V3::splat(9.5), hi: CR.p(v(0.0, 4.0, 0.0)) + V3::splat(9.5) }
    }
}

impl Prim for CrocHead {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let d = [p[0], p[1], p[2]].into_iter().zip(CR.c.0.into_iter()).into_iter().map(|(a, c)| a - c).collect::<Vec<_>>();
        let [x, y, z]: [f64; 3] = std::array::from_fn(|i| CR.r.0[i][0] * d[0] + CR.r.0[i][1] * d[1] + CR.r.0[i][2] * d[2]);
        let yy = y.clamp(HEAD_Y[0], HEAD_Y[HEAD_Y.len() - 1]);
        let (w, h) = (C_W.at(yy), if z > 0.0 { C_T.at(yy) } else { C_B.at(yy) });
        let r = ((x.abs() / w).powf(2.5) + (z.abs() / h).powf(2.5) + 1e-09).powf(0.4);
        smax((r - 1.0) * w.min(h) * 0.8, (HEAD_Y[0] - y).max(y - HEAD_Y[HEAD_Y.len() - 1]) * 0.9, 0.6)
    }
}

/// Baggy trousers bloused over tall boots: the right foot dug into the mud, the left on the snout.
fn legs(cfg: &Cfg, f: &mut Field) {
    for (_sx, (hip, knee, ankle, r)) in LEGS.0.into_iter().zip([-1.0, 1.0]).map(|(a, s)| (s, a)) {
        let l = Local { c: ankle, r, s: 1.0 }; // boot frame: ankle at the origin, sole at z = -2.1, toe along -y
        let (th, sh) = ((knee - hip).unit(), (ankle - knee).unit());
        let fr = -((hip - knee).unit() + (ankle - knee).unit()).unit(); // front of the knee
        let ln = (ankle - knee).len();
        let parts: Vec<Box<dyn Prim>> = vec![
            Box::new(Cone(hip, knee, 2.1, 1.55)),
            Box::new(Sphere(knee, 1.58)),
            Box::new(Cone(knee, knee + sh * ln * 0.42, 1.55, 1.68)),
            Box::new(Ellipsoid(knee + sh * ln * 0.34 - fr * 0.3, v(1.6, 1.6, 1.3), place::frame(sh, UP))),
            Box::new(Ellipsoid(hip + th * 1.8 - fr * 0.4, v(1.9, 1.9, 2.4), place::frame(th, UP))),
        ];
        f.add(Union(parts, 0.6), 0.7);
        // creases crossing behind and in front of the knee
        let u = fr.cross(sh).unit();
        for (c, ax, t0, sg, rr) in [
            (knee, sh, 0.6, -1.0, 0.42),
            (knee, th, -0.9, -1.0, 0.42),
            (knee, th, -2.0, -1.0, 0.34),
            (knee, th, -3.0, -1.0, 0.3),
            (knee, th, -1.4, 1.0, 0.32),
            (knee, th, -2.5, 1.0, 0.28),
            (knee, sh, 1.2, 1.0, 0.32),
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
        // boot: shaft with a turned-down top, foot, sole, heel
        let top = knee + sh * ln * 0.55;
        f.add(
            Union(
                vec![
                    Box::new(Cone(top, l.p(v(0.0, 0.05, -0.7)), 1.42, 1.15)),
                    Box::new(l.ball(v(0.0, -1.15, -1.15), v(1.12, 1.9, 0.95))),
                    Box::new(l.ball(v(0.0, -2.3, -1.25), v(1.1, 1.15, 0.8))),
                    Box::new(l.ball(v(0.0, 0.45, -1.2), v(1.0, 1.05, 0.95))),
                ],
                0.4,
            ),
            0.08,
        );
        f.add(sculpt::disc(top - sh * 0.1, top + sh * 0.85, 1.66, 1.82, 0.25), 0.06);
        let e = cfg.pick(0.28, 0.45);
        f.add(
            Union(
                [(-2.25, 1.2), (-1.8, 1.24), (-1.35, 1.2), (-0.8, 1.08), (-0.2, 1.02), (0.45, 1.05)]
                    .into_iter()
                    .map(|(y, q)| {
                        Box::new(sculpt::disc(l.p(v(0.0, y, -1.9 - e)), l.p(v(0.0, y, -1.9 + e)), q, q, 0.12)) as Box<dyn Prim>
                    })
                    .collect::<Vec<_>>(),
                0.15,
            ),
            0.05,
        );
        f.add(l.cuboid(v(0.0, 0.78, -2.0), v(1.0, 0.7, 0.42), 0.18, M3::ID), 0.05);
        // ankle strap and creases over the instep
        for (t0, sg, rr) in [(-0.5, 1.0, 0.3), (-1.1, 1.0, 0.26), (-1.0, -1.0, 0.26)] {
            let m = (fr * sg - sh * (fr * sg).dot(sh)).unit();
            let aa = linspace(-1.3, 1.3, 11).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &aa.iter().copied().map(|a| ankle + sh * (t0 + 0.2 * a * a)).collect::<Vec<_>>(),
                &aa.iter().copied().map(|a| m * a.cos() + u * a.sin()).collect::<Vec<_>>(),
                rr,
                rr * 0.6,
                0.18,
                true,
                0.0,
                2.6,
                1.6,
            );
        }
        if !cfg.fdm {
            f.add(
                Tube::new(
                    &linspace(-1.5, 1.5, 11)
                        .map(|a| l.p(v(1.2 * a.sin(), -0.75 - 1.0 * a.cos() * 0.6, -0.55 - 0.55 * a.sin().abs())))
                        .collect::<Vec<_>>(),
                    &vec![0.3; 11],
                    false,
                ),
                0.06,
            );
            f.add(l.cuboid(v(1.12, -0.75, -1.05), v(0.2, 0.42, 0.42), 0.12, M3::ID), 0.05);
        }
    }
}

fn clothes(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(Torso::new(0.0, false), 0.4);
    for sx in [-1.0, 1.0] {
        // bare chest and belly in the opening of the vest
        f.add(Ellipsoid(T.p(v(sx * 1.25, -1.6, 6.3)), v(1.35, 0.75, 0.95), T.r), 0.25);
        if !cfg.fdm {
            for z in [2.0, 3.2, 4.4] {
                f.add(Ellipsoid(T.p(v(sx * 0.6, -1.85, z)), v(0.5, 0.25, 0.48), T.r), 0.12);
            }
        }
    }
    f.sub(Cone(T.p(v(0.0, -2.45, 7.0)), T.p(v(0.0, -2.2, 1.9)), 0.24, 0.24), 0.2);
    f.add(Torso::new(cfg.pick(0.42, 0.55), true), 0.03);
    // lines of the belt and the spear's sling, taken on the smooth vest before the scutes go on
    let pts = {
        let mut list = Vec::new();
        for a in linspace(0.0, 360.0, 31) {
            list.push(on_torso(f, a, 0.75 + 0.1 * a.to_radians().cos())?);
        }
        list
    };
    let lift = cfg.pick(0.12, 0.0);
    let pts = pts.iter().copied().map(|(q, n)| (q + n * lift, n)).collect::<Vec<_>>();
    // sling: from the shaft over the left shoulder, across the chest and under the right arm to the back again
    let from = undead::spline(
        &[
            v(1.7, 0.0, 5.6),
            v(1.8, 0.0, 7.0),
            v(1.9, 0.0, 7.3),
            v(1.9, 0.0, 7.3),
            v(1.7, 0.0, 6.9),
            v(0.9, 0.0, 5.7),
            v(-0.2, 0.0, 4.6),
            v(-1.0, 0.0, 3.8),
            v(-1.0, 0.0, 3.3),
            v(-1.0, 0.0, 3.1),
            v(-0.6, 0.0, 3.4),
            v(0.4, 0.0, 3.9),
        ],
        3,
    );
    let toward = undead::spline(
        &[
            v(-0.1, 1.0, 0.0),
            v(0.0, 1.0, 0.3),
            v(0.0, 0.5, 0.9),
            v(0.0, -0.5, 0.9),
            v(0.0, -1.0, 0.1),
            v(0.0, -1.0, 0.0),
            v(0.0, -1.0, 0.0),
            v(-0.35, -1.0, 0.0),
            v(-1.0, -0.5, 0.0),
            v(-1.0, 0.3, 0.0),
            v(-0.6, 1.0, 0.0),
            v(0.0, 1.0, 0.0),
        ],
        3,
    );
    let sling =
        from.into_iter().zip(toward).filter_map(|(q, d)| f.surface_point(T.p(q), T.r * d.unit(), 4.0)).collect::<Vec<_>>();
    let sling = sling.iter().copied().map(|q| (q + human::grad(f, q) * lift, human::grad(f, q))).collect::<Vec<_>>();
    // crocodile-hide vest: rows of keeled scutes over the back and flanks, smaller to the front
    let stp = cfg.pick(1.22, 1.7);
    for (j, z) in common::arange(2.0, 7.6, stp).enumerate() {
        for deg in common::arange(52.0, 310.0, cfg.choose(22, 31) as f64) {
            let a = deg + (if j % 2 != 0 { 11.0 } else { 0.0 });
            let (q, n) = on_torso(f, a, z)?;
            let m = place::frame((T.r.0[2] - n * T.r.0[2].dot(n)).unit(), n); // x across, y out, z up
            let s = 1.0 + 0.2 * (a - 180.0).to_radians().cos();
            f.add(Ellipsoid(q, v(0.5 * s, 0.24, 0.55) * stp / 1.22, m), 0.06);
            if !cfg.fdm {
                f.add(Cone(q + n * 0.16 - m.0[2] * 0.35, q + n * 0.2 + m.0[2] * 0.3, 0.17, 0.17), 0.08);
            }
        }
    }
    // belt with a square buckle
    biped::strap(cfg, f, &pts, 1.15, cfg.pick(0.36, 0.5), 0.05, false, 0, 0.28);
    biped::strap(cfg, f, &sling, 0.95, cfg.pick(0.34, 0.5), 0.06, false, 0, 0.28);
    let (q, n) = on_torso(f, 0.0, 0.8)?;
    let b = Local { c: q, r: M3([n.cross(T.r.0[2]).unit(), n, (T.r.0[2] - n * n.dot(T.r.0[2])).unit()]), s: 1.0 };
    f.add(b.cuboid(v(0.0, 0.05, 0.0), v(0.85, cfg.pick(0.3, 0.45), 0.8), 0.15, M3::ID), cfg.pick(0.03, 0.12));
    if !cfg.fdm {
        f.sub(b.cuboid(v(0.0, 0.45, 0.0), v(0.5, 0.25, 0.45), 0.08, M3::ID), 0.03);
        f.add(b.cuboid(v(0.1, 0.2, 0.0), v(0.55, 0.14, 0.13), 0.08, M3::ID), 0.03);
    }
    // broad knife in a sheath on the right hip
    let (q, n) = on_torso(f, -80.0, 0.6)?;
    let kk = Local { c: q + n * 0.45, r: place::frame((T.r * v(0.1, 0.35, -1.0)).unit(), n), s: 1.0 };
    f.add(kk.cuboid(v(0.0, 0.0, 1.7), v(0.75, cfg.pick(0.42, 0.58), 2.0), 0.3, M3::ID), 0.08);
    f.add(kk.cuboid(v(0.0, 0.0, -0.45), v(0.95, cfg.pick(0.45, 0.6), cfg.pick(0.25, 0.52)), 0.15, M3::ID), 0.05);
    f.add(kk.cone(v(0.0, 0.0, -0.5), v(0.0, 0.0, -2.3), 0.44, 0.52), 0.05);
    if !cfg.fdm {
        for z in [-1.0, -1.5, -2.0] {
            f.sub(Ring(kk.p(v(0.0, 0.0, z)), kk.r.0[2].unit(), 0.56, 0.1), 0.05);
        }
    }
    if cfg.fdm {
        return Ok(());
    }
    // tooth necklace on the bare chest (too fine for FDM)
    let mut ring: Vec<(V3, V3)> = Vec::new();
    for a in linspace(-62.0, 62.0, 13) {
        let (q, n) = on_torso(f, a, 8.35 - 1.25 * a.to_radians().cos().powi(3))?;
        ring.push((q, n));
    }
    f.add(Tube::new(&ring.iter().copied().map(|(q, n)| q + n * 0.05).collect::<Vec<_>>(), &vec![0.25; 13], false), 0.05);
    for i in [3.0_f64, 4.5, 6.0, 7.5, 9.0] {
        let (a, b, t) = (ring[i as usize], ring[(i as usize + 1).min(12)], i.fract());
        let (q, n) = (a.0.lerp(b.0, t), a.1.lerp(b.1, t));
        f.add(
            Cone(q + n * 0.12, q + n * 0.22 - T.r.0[2] * (if i == 6.0 { 1.15 } else { 0.85 }), 0.32, cfg.r_feature(0.14)),
            0.05,
        );
    }
    Ok(())
}

/// Bare muscled arms with bite scars; wrapped wrists.
fn arms(cfg: &Cfg, st: &mut State, f: &mut Field) {
    for (sx, pole) in [(-1.0, v(-1.0, 0.5, -0.35)), (1.0, v(1.0, 0.25, -0.45))] {
        let hand = FISTS[sx];
        let ss = T.p(v(sx * 3.3, 0.1, 7.4));
        let (e, w) = place::two_bone(ss, hand, 4.9, 5.0, pole);
        let (d, b2) = ((w - e).unit(), (e - ss).unit());
        let w = w - d * 1.1;
        st.arms[sx] = (ss, e, w, hand);
        let inn = ((ss - e).unit() + d).unit(); // inside of the elbow
        f.add(
            Union(
                vec![
                    Box::new(Ellipsoid(ss + b2 * 0.5, v(1.55, 1.5, 1.85), place::frame(b2, UP))),
                    Box::new(Cone(ss, e, 1.25, 0.92)),
                    Box::new(Ellipsoid(ss + b2 * 2.7 + inn * 0.42, v(1.0, 1.05, 1.45), place::frame(b2, UP))),
                    Box::new(Ellipsoid(ss + b2 * 2.5 - inn * 0.42, v(0.95, 0.95, 1.55), place::frame(b2, UP))),
                    Box::new(Sphere(e - inn * 0.12, 0.92)),
                    Box::new(Cone(e, w, 0.95, 0.62)),
                    Box::new(Ellipsoid(e + d * 1.35 + inn * 0.1, v(1.12, 1.05, 1.5), place::frame(d, UP))),
                ],
                0.25,
            ),
            0.35,
        );
        f.add(Cone(w, hand - d * 0.35, 0.62, 0.66), 0.15);
        for t in (if !cfg.fdm { vec![0.0, 0.42, 0.84] } else { vec![0.4] }).into_iter() {
            // wrist wrapping
            f.add(
                if !cfg.fdm {
                    sculpt::disc(w - d * (t + 0.28), w - d * (t - 0.24), 0.9, 0.86, 0.15)
                } else {
                    sculpt::disc(w - d * 1.0, w + d * 0.2, 0.98, 0.95, 0.2)
                },
                0.05,
            );
        }
        // scars: a crescent of tooth marks on the upper arm, long rakes down the forearm
        let side = v(sx * 0.55, -1.0, 0.25).unit();
        let su = b2.cross(side).unit();
        for i in 0..5 {
            let a = -0.8 + 0.4 * i as f64;
            let q = f.surface_point(ss + b2 * (2.1 + 1.0 * (1.5 * a).cos()), side * a.cos() + su * a.sin(), 3.0);
            if let Some(q) = q {
                if !cfg.fdm {
                    f.sub(Sphere(q + human::grad(f, q) * 0.05, 0.24), 0.1);
                }
            }
        }
        for o in [-0.42, 0.0, 0.42] {
            townsfolk::fold_path(
                f,
                &linspace(0.5, 2.5, 8).map(|t| e + d * t).collect::<Vec<_>>(),
                &linspace(0.0, 1.0, 8).map(|t| (side + d.cross(side) * (o + 0.12 * t)).unit()).collect::<Vec<_>>(),
                cfg.pick(0.2, 0.3),
                0.12,
                0.08,
                true,
                0.0,
                2.4,
                1.6,
            );
        }
    }
}

/// Three turns round the jaws, a knot on top, and both ends hauled up to the fists, their tails hanging free.
fn rope(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let r = cfg.pick(0.47, 0.58);
    let mut lines: Vec<Vec<V3>> = Vec::new();
    for y in [6.75, 7.6, 8.45] {
        let (w, t, b2) = (C_W.at(y) + 0.12, C_T.at(y) + 0.12, C_B.at(y) + 0.1);
        let mut ring: Vec<V3> = Vec::new();
        for a in linspace(0.0, 2.0 * PI, 37) {
            let (c, s) = (a.cos(), a.sin());
            let e = (c.abs().powf(2.5) + s.abs().powf(2.5)).powf(-0.4);
            ring.push(CR.p(v(w * c * e, y + 0.18 * c, (if s > 0.0 { t } else { b2 }) * s * e)));
        }
        lines.push(ring);
    }
    f.add(Ellipsoid(KNOT, v(1.0, 1.15, 0.7), C_R), 0.12);
    for o in [-1.0, 1.0] {
        f.add(Ring(KNOT + C_R.0[0] * 0.3 * o + UP * 0.15, (C_R.0[1] + C_R.0[0] * (0.7 * o)).unit(), 0.62, r * 0.85), 0.05);
    }
    for sx in [-1.0, 1.0] {
        let h = FISTS[sx];
        let ax = (h - KNOT).unit();
        // dead straight from the knot to the fist: it is under load
        let tail = vec![
            h,
            h + ax * 1.3,
            h + ax * 1.9 + at(sx * 0.9, -0.3, 0.1 - H),
            h + at(sx * 1.9, -0.7, 0.2 - H),
            h + at(sx * 2.2, -0.8, -1.9 - H),
            h + at(sx * 1.9, -0.9, -4.2 - H),
        ];
        lines.push(linspace(0.0, 1.0, 14).map(|t| KNOT.lerp(h - ax * 0.2, t)).collect::<Vec<_>>());
        lines.push(undead::spline(&tail, 6));
        let e = lines[lines.len() - 1][lines[lines.len() - 1].len() - 1];
        f.add(Sphere(e, r * 1.45), 0.08); // whipped end
    }
    for qq in lines.iter() {
        f.add(Tube::new(&qq, &vec![r * (if !cfg.fdm { 0.95 } else { 1.0 }); qq.len()], false), 0.04);
        if !cfg.fdm {
            f.apply_ops(&parts::rope(&qq, r));
        }
    }
    for sx in [-1.0, 1.0] {
        let (_ss, _ee, ww, hand) = st.arms[sx];
        let ax = (hand - KNOT).unit();
        f.apply_ops(&human::grip_ops(cfg, hand, ax, (ww - hand).unit(), r * 1.05, 1.18, 1.0, 245.0, true));
    }
}

fn spear(cfg: &Cfg, f: &mut Field) {
    let (a, b2) = (T.p(v(3.7, 3.35, -3.0)), T.p(v(-3.6, 2.7, 11.1)));
    let d = (b2 - a).unit();
    let r = cfg.r_haft(0.5);
    f.add(Cone(a, b2, r, r), 0.05);
    f.add(Cone(a - d * 0.4, a + d * 0.6, r + 0.14, r + 0.14), 0.05);
    let l = Local { c: b2, r: place::frame(d, T.r.0[1]), s: 1.0 };
    f.add(l.cone(v(0.0, 0.0, -1.6), v(0.0, 0.0, 0.6), 0.68, 0.6), 0.06);
    let t = cfg.pick(0.42, 0.62);
    let prof = Pchip::new(vec![0.0, 0.5, 1.5, 3.2, 4.6], vec![0.55, 0.9, 1.15, 0.8, cfg.pick(0.2, 0.4)]);
    let blade = move |p: V3| {
        let q = [p[0], p[1], p[2]].into_iter().zip(l.c.0.into_iter()).into_iter().map(|(aa, c)| aa - c).collect::<Vec<_>>();
        let [x, y, z]: [f64; 3] = std::array::from_fn(|i| l.r.0[i][0] * q[0] + l.r.0[i][1] * q[1] + l.r.0[i][2] * q[2]);
        let w = prof.at(z.clamp(0.0, 4.6));
        let th = t * (1.35 - 0.8 * (x.abs() / w).clamp(0.0, 1.0)); // midrib to edge
        smax(smax(y.abs() - th, (x.abs() - w) * 0.85, 0.12), (-z).max(z - 4.6), 0.12)
    };
    f.add(Func(blade, l.p(v(0.0, 0.0, 2.3)) - V3::splat(3.2), l.p(v(0.0, 0.0, 2.3)) + V3::splat(3.2)), 0.08);
    if !cfg.fdm {
        for z in [-1.3, -0.9, -0.5] {
            f.add(Ring(l.p(v(0.0, 0.0, z)), d.unit(), 0.68, 0.16), 0.04);
        }
        for z in [-0.4, 0.4, 1.2] {
            f.add(Ring(l.p(v(0.0, 0.0, z - 9.5)), d.unit(), 0.55, 0.2), 0.05);
        }
    }
    // packing between the shaft and the vest, so it rests on the back
    for z in [1.5, 4.5, 7.0] {
        let u = (z + 3.2) / 18.6;
        let p = a + (b2 - a) * u;
        f.add(Cone(p, T.p(T.r.inv(p - T.c).zip(v(0.9, 0.0, 1.0), |a, b| a * b) + v(0.0, 1.4, 0.0)), 0.55, 0.8), 0.2);
    }
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(T.p(v(0.0, 0.1, 8.6)), l.p(v(0.0, 0.35, -1.2)), 1.55, 1.4), 0.4); // bull neck
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 1.15, 0.0, true);
    f.apply_ops(&{
        let mut all: Vec<Op> = body;
        all.extend(det);
        all
    });
    f.add(l.ball(v(0.0, -2.7, -0.72), v(0.4, 0.34, 0.32)), 0.12); // broken nose
    // teeth clenched with the effort
    f.add(l.ball(v(0.0, -1.75, -1.6), v(1.0, 0.5, 0.62)), 0.2);
    f.sub(l.ball(v(0.0, -2.35, -1.55), v(0.78, 0.36, 0.36)), 0.06);
    f.add(l.ball(v(0.0, -1.95, -1.55), v(0.76, 0.24, 0.34)), 0.02);
    if !cfg.fdm {
        f.sub(l.cone(v(-0.75, -2.12, -1.55), v(0.75, -2.12, -1.55), 0.07, 0.07), 0.02);
        for x in [-0.45, -0.15, 0.15, 0.45] {
            f.sub(l.cone(v(x, -2.18, -1.3), v(x, -2.18, -1.8), 0.06, 0.06), 0.02);
        }
    }
    f.add(l.ball(v(0.0, -2.05, -2.15), v(0.75, 0.42, 0.42)), 0.15); // jutting chin
    f.sub(l.ball(v(0.0, -2.5, -2.2), v(0.1, 0.2, 0.25)), 0.1);
    for sx in [-1.0, 1.0] {
        // brows drawn down hard to the nose
        let qq =
            undead::spline(&[l.p(v(sx * 0.22, -2.3, 0.42)), l.p(v(sx * 0.75, -2.22, 0.72)), l.p(v(sx * 1.35, -1.75, 0.62))], 4);
        f.add(Tube::new(&qq, &linspace(cfg.r_feature(0.32), cfg.r_feature(0.2), qq.len()).collect::<Vec<_>>(), false), 0.07);
        f.add(l.ball(v(sx * 0.68, -1.93, 0.02), v(0.42, 0.3, 0.34)), 0.02);
        if !cfg.fdm {
            // pouched lower lid, small dark pupil
            f.add(
                Tube::new(
                    &linspace(-1.2, 1.2, 7)
                        .map(|a| l.p(v(sx * (0.68 + 0.46 * a.sin()), -2.1 + 0.22 * a.sin().powi(2), 0.0 - 0.36 * a.cos())))
                        .collect::<Vec<_>>(),
                    &vec![0.12; 7],
                    false,
                ),
                0.06,
            );
            f.sub(l.sphere(v(sx * 0.64, -2.3, 0.02), 0.14), 0.03);
        }
        // long moustache, down past the corners of the mouth and flicked out
        let qq = undead::spline(
            &[
                l.p(v(sx * 0.08, -2.5, -1.08)),
                l.p(v(sx * 0.7, -2.42, -1.12)),
                l.p(v(sx * 1.15, -2.05, -1.7)),
                l.p(v(sx * 1.3, -1.95, -2.5)),
                l.p(v(sx * 1.62, -2.0, -2.95)),
            ],
            5,
        );
        f.add(
            Tube::new(
                &qq,
                &linspace(0.0, 1.0, qq.len())
                    .map(|t| interp(t, &[0.0, 0.3, 0.7, 1.0], &[0.3, 0.42, 0.38, cfg.r_feature(0.2)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.07,
        );
        // sideburns
        f.add(
            Tube::new(
                &[l.p(v(sx * 1.75, -0.45, 0.6)), l.p(v(sx * 1.66, -0.6, -0.5)), l.p(v(sx * 1.48, -0.85, -1.4))],
                &[0.32, 0.38, cfg.r_feature(0.25)],
                false,
            ),
            0.1,
        );
    }
    if !cfg.fdm {
        // scar across the left cheek and brow
        f.sub(Cone(l.p(v(0.95, -2.1, 0.85)), l.p(v(1.15, -1.95, -0.95)), 0.13, 0.13), 0.05);
    }
    // hair tied at the nape
    for a in [118.0_f64, 140.0, 160.0, 180.0, 200.0, 220.0, 242.0].map(f64::to_radians) {
        let d = v(1.75 * a.sin(), -2.0 * a.cos(), 0.0);
        let qq = undead::spline(&[l.p(v(0.0, 0.3, 0.9) + d), l.p(v(0.0, 0.4, -0.4) + d), l.p(v(a.sin() * 0.5, 2.0, -1.7))], 4);
        f.add(Tube::new(&qq, &vec![0.5; qq.len()], false), cfg.pick(0.1, 0.3));
    }
    f.add(l.ball(v(0.0, 2.1, -1.75), v(0.6, 0.55, 0.42)), 0.1);
    f.add(
        Tube::new(
            &undead::spline(&[l.p(v(0.0, 2.1, -1.8)), l.p(v(0.2, 2.7, -2.6)), l.p(v(0.6, 2.7, -3.6))], 5),
            &linspace(0.0, 1.0, 11).map(|t| interp(t, &[0.0, 0.5, 1.0], &[0.5, 0.62, cfg.r_feature(0.25)])).collect::<Vec<_>>(),
            false,
        ),
        0.08,
    );
    // broad hat, pulled down, one side pinned up; a band of crocodile teeth
    let kk = Local { c: l.p(v(0.0, 0.2, 1.25)), r: HEAD_R * rot(-9.0, 4.0, 0.0), s: HS };
    let t = cfg.pick(0.47, 0.66);
    let brim = move |p: V3| {
        let d = [p[0], p[1], p[2]].into_iter().zip(kk.c.0.into_iter()).into_iter().map(|(aa, c)| aa - c).collect::<Vec<_>>();
        let [x, y, z]: [f64; 3] = std::array::from_fn(|i| (kk.r.0[i][0] * d[0] + kk.r.0[i][1] * d[1] + kk.r.0[i][2] * d[2]) / HS);
        let (a, r) = (x.atan2(-y), ((x / 0.98).powi(2) + (y / 1.05).powi(2)).sqrt());
        let q = ((r - 1.9) / 1.9).clamp(0.0, 1.2);
        let zc = q.powf(1.6) * (1.0 * a.sin().abs().powi(2) - 0.3 + 0.12 * (3.0 * a + 1.0).sin()) + 0.05;
        let rim = 3.75 + 0.1 * (5.0 * a).sin();
        let nick = (x - 2.9).hypot(y + 2.5) - 0.62; // a bite out of the brim
        smax(smax(((z - zc).abs() - t * (1.0 + 0.35 * q * a.sin().abs())) * 0.8, r - rim, 0.35), -nick, 0.1) * HS
    };
    f.add(Func(brim, kk.c - V3::splat(4.8), kk.c + V3::splat(4.8)), 0.08);
    f.add(
        Union(
            vec![
                Box::new(kk.cone(v(0.0, 0.0, 0.1), v(0.0, 0.1, 1.5), 1.98, 1.75)),
                Box::new(kk.ball(v(0.0, 0.1, 1.7), v(1.75, 1.95, 1.4))),
            ],
            0.3,
        ),
        0.15,
    );
    f.sub(kk.ball(v(0.0, 0.0, 3.45), v(0.5, 1.7, 0.85)), 0.5);
    for sx in [-1.0, 1.0] {
        f.sub(kk.ball(v(sx * 1.75, -1.25, 2.6), v(0.55, 0.8, 0.8)), 0.45);
    }
    f.add(Ring(kk.p(v(0.0, 0.0, 0.62)), kk.r.0[2].unit(), 2.02 * HS, cfg.pick(0.3, 0.4)), 0.1);
    let n = cfg.choose(13, 8);
    for i in 0..n {
        // teeth stand up round the crown
        let a = 2.0 * PI * (i as f64 + 0.5) / n as f64;
        let d = v(a.sin(), -a.cos(), 0.0);
        f.add(
            kk.cone(
                d * 2.05 + v(0.0, 0.0, 0.55),
                d * 2.3 + v(0.0, 0.0, 1.45 + 0.12 * (i % 2) as f64),
                cfg.pick(0.42, 0.52),
                cfg.pick(0.2, 0.5),
            ),
            0.05,
        );
    }
    st.crown = kk.p(v(0.0, 0.1, 3.0))[2] - H;
}

/// Point of the skull's surface at y along the snout, a radians round from the top.
fn c_surface(f: &Field, y: f64, a: f64) -> Result<V3> {
    Ok(f.surface_point(CR.p(v(0.0, y, 0.0)), C_R * v(a.sin(), 0.0, a.cos()), 4.5).ok_or("no surface here")?)
}

fn croc(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let fd = cfg.fdm;
    let qq = undead::spline(&BODY, 8);
    let u = linspace(0.0, 1.0, qq.len()).collect::<Vec<_>>();
    let rr = Pchip::new(linspace(0.0, 1.0, BODY.len()).collect::<Vec<_>>(), BODY_R.to_vec());
    let rr = u.iter().map(|&t| rr.at(t)).collect::<Vec<_>>();
    f.add(Tube::new(&qq, &rr, false), 0.0);
    f.add(CrocHead::new(), 0.7);
    let m = qq.len();
    let tn = (0..m).map(|i| (qq[(i + 1).min(m - 1)] - qq[i.saturating_sub(1)]).unit()).collect::<Vec<_>>();
    let s = common::arclen(&qq);
    let along = |sv: f64| {
        let [p, t] =
            [&qq, &tn].map(|aa| V3(std::array::from_fn(|k| interp(sv, &s, &aa.iter().map(|r| r[k]).collect::<Vec<_>>()))));
        let t = t.unit();
        // the back keeps facing up, and faces outward where the tail stands on end
        let ref_ = UP + v(p[0], p[1], 0.0).unit() * (1.2 * 0.0_f64.max(t[2])) * (if t[2] > 0.3 { 1.0 } else { 0.0 });
        let up = (ref_ - t * ref_.dot(t)).unit();
        (p, t, up, t.cross(up), interp(sv, &s, &rr))
    };
    // scutes in transverse rows over neck and back, a pair of crests on the tail merging into one
    let stp = cfg.pick(1.3, 1.75);
    for (_j, sv) in common::arange(2.6, s[s.len() - 1] - 0.8, stp).enumerate() {
        let (p, t, up, sd, r) = along(sv);
        let tail = sv > 15.5;
        let m2 = if !tail { 5 } else { if sv < 22.0 { 2 } else { 1 } };
        for i in 0..m2 {
            let a = (i as f64 - (m2 as f64 - 1.0) / 2.0) * (if !tail { 0.5 } else { 0.62 });
            let n = up * a.cos() + sd * a.sin();
            let m = M3([n.cross(t), n, t]);
            if tail {
                let h = (if m2 == 2 { 1.0 } else { 1.25 }) * 1.0_f64.min(0.45 + r / 2.2);
                let b2 = p + n * (r - 0.25);
                f.add(
                    Union(
                        vec![
                            Box::new(Cone(b2 - t * 0.45, b2 + n * h + t * 0.35, cfg.pick(0.52, 0.66), cfg.pick(0.38, 0.6))),
                            Box::new(Cone(b2 + t * 0.4, b2 + n * h + t * 0.35, cfg.pick(0.5, 0.66), cfg.pick(0.38, 0.6))),
                        ],
                        0.15,
                    ),
                    0.08,
                );
            } else {
                f.add(Ellipsoid(p + n * r, v(r * 0.25, 0.3, stp * 0.44), m), 0.08);
                f.add(
                    Cone(p + n * (r + 0.18) - t * 0.4, p + n * (r + 0.34) + t * 0.35, cfg.pick(0.2, 0.36), cfg.pick(0.2, 0.36)),
                    0.1,
                );
            }
        }
    }
    // tail and flank scales: shallow rings and rows of small scales
    if !fd {
        for sv in common::arange(15.8, s[s.len() - 1] - 1.0, 0.95) {
            let (p, t, _up, _sd, r) = along(sv);
            f.sub(Ring(p, t.unit(), r + 0.12, 0.2), 0.08);
        }
        for (j, sv) in common::arange(3.0, 15.5, 0.8).enumerate() {
            let (p, _t, up, sd, r) = along(sv);
            for g in [-1.0, 1.0] {
                for i in 0..3 {
                    let a = g * (1.33 + 0.27 * i as f64 + 0.13 * (j % 2) as f64);
                    let n = up * a.cos() + sd * a.sin();
                    f.add(Ellipsoid(p + n * (r - 0.02), v(0.36, 0.36, 0.36), M3::ID), 0.05);
                }
            }
        }
    }
    // head
    let side_x = |y: f64, z: f64| {
        let (w, h) = (C_W.at(y), if z > 0.0 { C_T.at(y) } else { C_B.at(y) });
        w * (1.0 - 0.98_f64.min(z.abs() / h).powf(2.5)).powf(0.4)
    };
    let ys = linspace(-0.6, 10.7, 30).collect::<Vec<_>>();
    for g in [-1.0, 1.0] {
        let lipl = ys.iter().copied().map(|y| CR.p(v(g * (side_x(y, lip(y)) + 0.02), y, lip(y)))).collect::<Vec<_>>();
        f.sub(Tube::new(&lipl, &vec![cfg.pick(0.28, 0.3); lipl.len()], false), 0.06);
        // interlocked teeth, outside the closed lips: uppers down, lowers up, the big fourth lower in its notch
        for (i, y) in common::arange(1.9, 10.7, cfg.pick(0.72, 1.15)).enumerate() {
            if 6.2 < y && y < 9.0 {
                continue; // under the rope
            }
            let upup = i % 2 == 0;
            let big = if upup && (4.0 < y && y < 5.0) || !upup && y > 9.0 { 1.3 } else { 1.0 };
            let z0 = lip(y) + (if upup { 0.12 } else { -0.12 });
            let z1 = z0 + (if upup { -0.95 } else { 0.85 }) * big;
            f.add(
                Cone(
                    CR.p(v(g * (side_x(y, z0) - 0.02), y, z0)),
                    CR.p(v(g * (side_x(y, z1) + 0.12), y + 0.05, z1)),
                    cfg.pick(0.34, 0.45) * big.sqrt(),
                    cfg.pick(0.15, 0.4),
                ),
                0.03,
            );
        }
        // jaw muscle, orbits, lids, rolling eye with a slit pupil, bony ridge down the snout
        f.add(CR.ball(v(g * 2.55, -0.6, -0.2), v(0.95, 1.7, 1.35)), 0.4);
        f.add(CR.ell(v(g * 1.4, 1.35, 1.7), v(0.85, 1.15, 0.95), rot(0.0, 0.0, g * 10.0)), 0.3);
        let e = CR.p(v(g * 1.88, 1.6, 1.95));
        f.add(Sphere(e, 0.55), 0.04);
        if !fd {
            f.add(CR.ell(v(g * 1.55, 1.5, 2.35), v(0.7, 1.15, 0.36), rot(0.0, g * 28.0, 0.0)), 0.15);
            f.add(CR.ball(v(g * 2.0, 1.55, 1.4), v(0.5, 0.95, 0.3)), 0.15);
            f.sub(CR.ball(v(g * 2.44, 1.68, 1.98), v(0.16, 0.1, 0.36)), 0.03);
        }
        f.add(
            Tube::new(
                &(0..5)
                    .map(|k| CR.p(v(g * (1.05 - 0.09 * k as f64), 2.6 + 0.85 * k as f64, C_T.at(2.6 + 0.85 * k as f64) - 0.05)))
                    .collect::<Vec<_>>(),
                &linspace(0.42, 0.3, 5).collect::<Vec<_>>(),
                false,
            ),
            0.2,
        );
        f.add(CR.ball(v(g * 0.5, 10.0, 1.12), v(0.5, 0.62, 0.4)), 0.2); // nostrils
        f.sub(CR.ball(v(g * 0.5, 10.1, 1.52), v(0.17, 0.3, 0.25)), 0.06);
        f.add(CR.ball(v(g * 1.6, -1.6, 1.75), v(0.75, 0.9, 0.5)), 0.25); // corner of the skull table
        if !fd {
            // sensory pits
            let mut rng = Rng::new((5.0 + g) as u64);
            for _ in 0..26 {
                let (y, z) = (rng.uniform(2.5, 10.2), rng.uniform(-0.9, 0.75));
                if (z - lip(y)).abs() > 0.32 {
                    f.sub(Sphere(CR.p(v(g * (side_x(y, z) + 0.06), y, z)), 0.15), 0.05);
                }
            }
        }
    }
    if !fd {
        // flat plates over the skull, small scales on the cheeks
        let mut rng = Rng::new(11);
        for _ in 0..70 {
            let (y, a) = (rng.uniform(-2.8, 2.4), rng.uniform(-1.45, 1.45));
            if a.abs() > 0.45 && y > 0.2 {
                continue;
            }
            let q = c_surface(f, y, a)?;
            f.add(Ellipsoid(q, v(0.42, 0.5, 0.42) * rng.uniform(0.75, 1.1), C_R), 0.05);
        }
    }
    for y in [-2.6, -1.4] {
        for x in [-0.55, 0.55] {
            f.add(CR.ball(v(x, y, 2.05), v(0.5, 0.52, 0.42)), 0.1);
        }
    }
    // near forefoot, clawing at the mud
    let (sh, el, wr) = (at(6.6, -2.9, 1.9), at(8.0, -4.8, 2.7), at(6.1, -6.8, 1.0));
    f.add(
        Union(
            vec![
                Box::new(Cone(sh, el, 1.45, 0.98)),
                Box::new(Cone(el, wr, 1.0, 0.72)),
                Box::new(Ellipsoid((el + wr) / 2.0, v(0.95, 1.0, 0.9), M3::ID)),
                Box::new(Ellipsoid(wr - UP * 0.2, v(1.1, 1.0, 0.6), M3::ID)),
            ],
            0.3,
        ),
        0.35,
    );
    if !fd {
        for k in 0..5 {
            for o in [-0.5, 0.1, 0.7] {
                let q = f.surface_point(sh + (el - sh) * (0.35 + 0.17 * k as f64), v(0.5 + o * 0.6, -0.6, 0.7 - 0.5 * o), 2.5);
                if let Some(q) = q {
                    f.add(Ellipsoid(q, v(0.36, 0.36, 0.3), M3::ID), 0.05);
                }
            }
        }
    }
    let fingers = cfg.choose(vec![178.0, 208.0, 238.0, 268.0, 298.0], vec![180.0, 219.0, 258.0, 297.0]);
    for (k, a) in fingers.into_iter().map(f64::to_radians).enumerate() {
        let d = v(a.cos(), a.sin(), 0.0);
        let l = cfg.pick(1.65, 1.45) + 0.35 * (PI * k as f64 / 4.0).sin();
        let (kn, tp) = (wr + d * l * 0.62 + UP * 0.18, wr + d * l * 1.15 - UP * 0.3);
        let finger =
            Union(vec![Box::new(Cone(wr - UP * 0.1, kn, 0.45, 0.42)), Box::new(Cone(kn, tp, 0.42, cfg.pick(0.36, 0.55)))], 0.05);
        f.add(finger, 0.12);
        f.add(Cone(tp, tp + d * cfg.pick(0.75, 0.4) - UP * 0.42, cfg.pick(0.34, 0.55), cfg.r_feature(0.16)), 0.05);
    }
    Ok(())
}

/// Churned mud: pushed up round the crocodile and the boot, sliding ridges behind them.
fn mud_ops(r_top: f64, seed: u64) -> Vec<Op> {
    let (n1, n2, n3) = (Noise2::new(2.8, seed), Noise2::new(1.1, seed + 1), Noise2::new(3.6, seed + 2));
    let qq = {
        let mut all: Vec<V3> = undead::spline(&BODY[..7], 5);
        all.extend(linspace(0.0, 11.0, 9).map(|y| CR.p(v(0.0, y, 0.0))).collect::<Vec<_>>());
        all
    };
    let foot = LEGS[-1.0].2;
    let mud = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        let dist = qq.iter().map(|q| (x - q[0]).hypot(y - q[1])).fold(99.0, f64::min);
        let bump = |t: f64, c: f64, w: f64| (-((t - c) / w).powi(2)).exp();
        let wob = dist + 0.35 * n3.at(x, y);
        let df = (x - foot[0]).hypot((y - foot[1] + 1.2) * 0.75);
        let h = 0.16 * n1.at(x, y) + 0.1 * n2.at(x, y) + 0.7 * bump(wob, 2.7, 0.6) + 0.28 * bump(wob, 4.3, 0.45);
        let h = h + 0.6 * bump(df, 2.1, 0.55) + 0.2 * bump(df, 3.4, 0.45);
        let top = H + MUD + h - 0.75 * ((r - r_top + 1.3) / 1.1).clamp(0.0, 1.0).powi(2);
        (0.7 * (p[2] - top)).max(r - r_top - 1.0)
    };
    let mut ops = vec![add(Func(mud, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 1.9)), 0.0)];
    let mut rng = Rng::new(seed);
    for _ in 0..16 {
        // clods thrown out
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(4.0, 10.4));
        let s = rng.uniform(0.35, 0.6);
        ops.push(add(Ellipsoid(at(r * a.cos(), r * a.sin(), MUD + 0.25), v(s * 1.2, s, s * 0.8), M3::ID), 0.2));
    }
    ops
}

/// The last hunter's boot, standing in the mud with its toe bitten off: hollow, the upper torn in scallops.
fn torn_boot_ops(cfg: &Cfg) -> Vec<Op> {
    let l = Local { c: at(-8.3, -3.0, 2.2), r: rot(4.0, 10.0, -24.0), s: 1.0 };
    let mut ops = vec![
        add(
            Union(
                vec![
                    Box::new(l.cone(v(0.0, 0.6, -0.8), v(0.0, 0.8, 2.6), 1.1, 1.3)),
                    Box::new(l.ball(v(0.0, -0.6, -0.95), v(1.1, 1.9, 1.0))),
                ],
                0.4,
            ),
            0.0,
        ),
        add(l.cuboid(v(0.0, -0.6, -1.8), v(1.14, 2.0, cfg.pick(0.28, 0.45)), 0.2, M3::ID), 0.05),
        add(Ring(l.p(v(0.0, 0.8, 2.7)), l.r.0[2].unit(), 1.12, cfg.pick(0.42, 0.55)), 0.08),
        sub(l.cone(v(0.0, 0.75, cfg.pick(1.9, 2.7)), v(0.0, 0.8, 5.0), cfg.pick(0.55, 0.42), cfg.pick(0.66, 0.5)), 0.1),
        sub(l.ball(v(1.3, 0.2, 3.5), v(0.55, 0.7, 0.45)), 0.2),
    ]; // tear in the top
    for (x, z, q) in [(-0.75, -0.9, 0.7), (0.05, -0.35, 0.8), (0.85, -0.95, 0.7)] {
        // the bite
        ops.push(sub(l.sphere(v(x, -2.35, z), q), 0.05));
    }
    if !cfg.fdm {
        ops.push(sub(l.ball(v(0.0, -1.7, -0.95), v(0.45, 0.6, 0.35)), 0.1));
        for i in 0..4 {
            // laces
            let z = 0.1 + 0.55 * i as f64;
            ops.push(add(l.cone(v(-0.4, -0.5 + 0.06 * i as f64, z), v(0.4, -0.5 + 0.06 * i as f64, z + 0.28), 0.17, 0.17), 0.04));
        }
    }
    ops
}

fn rush_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let r = cfg.r_haft(0.45);
    for ((x, y), (dx, dy), h) in
        [((-9.6, 1.6), (-0.6, -0.4), 9.6), ((-9.3, 3.2), (0.1, 0.5), 11.6), ((-8.4, 4.6), (-0.7, 0.7), 8.2)]
    {
        let qq = undead::spline(&[at(x, y, -0.2), at(x + dx * 0.3, y + dy * 0.3, h * 0.55), at(x + dx, y + dy, h)], 6);
        ops.push(add(Tube::new(&qq, &vec![r + 0.08; qq.len()], false), 0.08));
        let d = (qq[qq.len() - 1] - qq[qq.len() - 3]).unit();
        ops.push(add(Cone(qq[qq.len() - 1] - d * 2.4, qq[qq.len() - 1] - d * 0.6, 0.78, 0.74), 0.06));
        ops.push(add(Cone(qq[qq.len() - 1] - d * 0.4, qq[qq.len() - 1] + d * 0.5, r, cfg.r_feature(0.3)), 0.06));
    }
    for ((x, y), (dx, dy), h) in
        [((-9.9, 0.6), (-0.7, -1.5), 5.0), ((-9.2, 2.4), (1.5, 0.2), 5.6), ((-8.7, 4.0), (-1.2, 0.5), 6.4)]
    {
        let qq = undead::spline(
            &[
                at(x, y, -0.2),
                at(x + dx * 0.25, y + dy * 0.25, h * 0.6),
                at(x + dx * 0.7, y + dy * 0.7, h),
                at(x + dx, y + dy, h - 0.9),
            ],
            5,
        );
        ops.push(add(
            Tube::new(
                &qq,
                &linspace(0.0, 1.0, qq.len())
                    .map(|t| interp(t, &[0.0, 0.6, 1.0], &[0.62, 0.55, cfg.r_feature(0.35)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.1,
        ));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1802;
    let mut st = State::default();
    let (r, _, r_top) = base_dims(DIAM);
    let h = cfg.vox(0.124);
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 31.5), h);
    legs(cfg, &mut f);
    clothes(cfg, &mut f)?;
    arms(cfg, &mut st, &mut f);
    spear(cfg, &mut f);
    head(cfg, &mut st, &mut f);
    rope(cfg, &mut st, &mut f);
    let noise = Noise3::new(0.55, seed);
    f.map(|p, d| d.max(H - 0.6 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - r + 0.1));
    f.fill_voids();
    let m2 = f.to_solid()?;
    let mut c = Field::new(at(-r, -r, -0.7), at(r, r, 13.0), h);
    croc(cfg, &mut c)?;
    c.map(|p, d| {
        let band = d.abs() < 0.35;
        if band { d + cfg.pick(0.05, 0.02) * noise.at(p) } else { d }
    });
    c.map(|p, d| {
        let rim = (p[0].powi(2) + p[1].powi(2)).sqrt() - (if p[2] < H + 1.0 { r_top - 0.1 } else { r - 0.1 });
        d.max(H - 0.6 - p[2]).max(rim)
    });
    c.fill_voids();
    let mut ground = Field::from_ops(
        &{
            let mut all: Vec<Op> = mud_ops(r_top, seed);
            all.extend(torn_boot_ops(cfg));
            all.extend(rush_ops(cfg));
            all
        },
        h,
        0.6,
    );
    ground.map(|p, d| {
        let _rim = (p[0].powi(2) + p[1].powi(2)).sqrt() - (if p[2] < H + 1.0 { r_top - 0.1 } else { r - 0.1 });
        let rim = (p[0].powi(2) + p[1].powi(2)).sqrt() - (if p[2] < H + 1.0 { r_top - 0.1 } else { r - 0.1 });
        d.max(H - 0.6 - p[2]).max(rim)
    });
    ground.fill_voids();
    let base = textured_base(DIAM, Style::Rocky, seed, cfg)?;
    let out = base.union(&ground.to_solid()?).union(&c.to_solid()?).union(&m2);
    let out = largest(out);
    figure(out, &[("crown", st.crown)])
}
