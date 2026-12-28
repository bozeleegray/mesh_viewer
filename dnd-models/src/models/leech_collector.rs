//! Leech Collector (#1799), Medium NPC, 25 mm base: a gaunt man on one leg in a bog pool, picking the catch off his other shin.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::biped;
use crate::kits::common;
use crate::kits::human;
use crate::kits::human::Pchip;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::sculpt;
use crate::kits::townsfolk;
use crate::kits::undead;
use crate::mesh::largest;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::smax;
use crate::sdf::sub;
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
static T: LazyLock<Local> = LazyLock::new(|| Local { c: at(-0.2, 2.3, 12.0), r: rot(19.0, -3.0, 8.0), s: 1.0 });
const HEAD_R: M3 = M3([
    v(0.9810602621904069, 0.17298739392508944, -0.08715574274765817),
    v(-0.1157549050031433, 0.884341023123289, 0.4522629288245585),
    v(0.15531118413882278, -0.4336084828093891, 0.8876159753616067),
]);
const HEAD_C: V3 = v(0.033104487282392986, -2.7253477936944845, 26.051338251589932);
const HS: f64 = 1.03;
/// raised leg, the shin across the front
const KNEE: V3 = v(5.0, -2.0, 15.7);
/// raised leg, the shin across the front
const ANKLE: V3 = v(0.7, -5.0, 13.600000000000001);
/// right fist
const TWEEZ: V3 = v(-1.3, -7.0, 19.2);
/// tweezer tips
const TIP: V3 = v(1.2, -6.9, 17.1);
/// middle of the jar
const JAR: V3 = v(7.0, -6.2, 12.8);
/// the palm lies on this side of the jar
const JOUT: V3 = v(0.631045299892914, 0.732826799875642, 0.2544537499568202);
const JHAND: V3 = v(8.1043292748126, -4.917553100217627, 13.245294062424437);
const COAT: [[f64; 4]; 10] = [
    [-5.6, 3.9, 3.0, 0.9],
    [-3.0, 3.35, 2.6, 0.6],
    [-1.0, 2.75, 2.15, 0.3],
    [0.6, 2.35, 1.85, 0.1],
    [2.2, 2.4, 1.85, 0.05],
    [4.4, 2.75, 2.05, 0.1],
    [6.4, 2.95, 2.05, 0.25],
    [7.6, 2.75, 1.8, 0.35],
    [8.6, 1.9, 1.5, 0.25],
    [9.4, 1.4, 1.35, 0.1],
];
const WATER: f64 = 0.4;
/// where the standing leg enters the water
const LEG: (f64, f64) = (-1.3, 1.5);
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

fn world_to(l: Local, p: V3) -> V3 {
    l.r.inv(p - l.c)
}

/// Short tail coat: the skirts only behind the hips, split up the back, with a frayed hem.
struct Coat {
    f: Vec<Pchip>,
    lo: V3,
    hi: V3,
}

impl Coat {
    fn new() -> Coat {
        let f_ = (1..4)
            .map(|i| Pchip::new(COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), COAT.iter().map(|r| r[i]).collect::<Vec<_>>()))
            .collect::<Vec<_>>();
        Coat { f: f_, lo: T.p(v(0.0, 0.0, 1.6)) - V3::splat(9.6), hi: T.p(v(0.0, 0.0, 1.6)) + V3::splat(9.6) }
    }
}

impl Prim for Coat {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let V3([x, y, z0]) = world_to(*T, p);
        let z = z0.clamp(COAT[0][0], COAT[COAT.len() - 1][0]);
        let [rx, ry, cy]: [f64; 3] = std::array::from_fn(|i| {
            let p2 = &self.f[i];
            p2.at(z)
        });
        let yy = y - cy;
        let (th, r) = (x.atan2(-yy), (x * x + yy * yy).sqrt());
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let low = ((-0.4 - z0) / 4.5).clamp(0.0, 1.0);
        let rc = rc + low * 0.4 * (8.0 * th + 0.7).sin();
        let hem = COAT[0][0] + 0.35 * (7.0 * th).sin() + 0.25 * (17.0 * th + 1.0).sin();
        let d = smax(0.75 * (r - rc), (hem - z0).max(z0 - COAT[COAT.len() - 1][0]), 0.25);
        let d = smax(d, -(y - 0.9 - 0.35 * (-z0).clamp(0.0, 6.0)).max(z0 + 0.1) * 0.85, 0.3); // nothing in front below the waist
        let vent = 0.1 + 0.2 * (-0.8 - z0).clamp(0.0, 9.0);
        smax(d, -((x + 0.2).abs() - vent).max(1.5 - y).max(z0 + 0.8) * 0.8, 0.3)
    }
}

fn on_coat(f: &Field, deg: f64, z: f64, t_max: f64) -> Result<(V3, V3)> {
    let a = deg.to_radians();
    let q = f.surface_point(T.p(v(0.0, 0.1, z)), T.r * v(a.sin(), -a.cos(), 0.0), t_max).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

fn on_front(f: &Field, x: f64, z: f64) -> Result<(V3, V3)> {
    let q = f.surface_point(T.p(v(x, 0.0, z)), -T.r.0[1], 5.0).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

/// A leech along the points Q, head first: thickest behind the middle, ringed, a sucker at each end.
fn leech(cfg: &Cfg, f: &mut Field, q: &[V3], r: f64, n_per: usize) {
    let r = cfg.pick(r, (r * 1.1).max(0.56));
    let p = undead::spline(q, n_per);
    let s = linspace(0.0, 1.0, p.len()).collect::<Vec<_>>();
    let rs =
        s.iter().copied().map(|t| r * interp(t, &[0.0, 0.12, 0.6, 0.9, 1.0], &[0.72, 0.66, 1.0, 0.8, 0.75])).collect::<Vec<_>>();
    f.add(Tube::new(&p, &rs.iter().copied().map(|t| t.max(cfg.r_feature(0.3))).collect::<Vec<_>>(), false), 0.05);
    f.add(Sphere(p[0], r * 0.95), 0.08);
    f.add(Sphere(p[p.len() - 1], r * 0.9), 0.05);
    if !cfg.fdm {
        let l = common::arclen(&p);
        for t in common::arange(0.5, l[l.len() - 1] - 0.3, 0.42) {
            let i = l.partition_point(|&a| a < t).min(p.len() - 1);
            f.sub(Ring(p[i], (p[i] - p[i - 1]).unit(), rs[i] + 0.07, 0.11), 0.03);
        }
    }
}

/// Long bony bare foot from the ankle along fwd, instep toward up.
fn foot(cfg: &Cfg, f: &mut Field, ankle: V3, fwd: V3, up: V3, s: f64) {
    let fw = fwd.unit();
    let up = (up - fw * up.dot(fw)).unit();
    let l = Local { c: ankle, r: M3([fw.cross(up) * -1.0, -fw, up]), s };
    f.add(
        Union(
            vec![
                Box::new(l.ball(v(0.0, 0.55, -0.75), v(0.78, 0.85, 0.75))),
                Box::new(l.cone(v(0.0, -0.1, -0.5), v(0.0, -2.0, -1.0), 0.72, 0.58)),
                Box::new(l.ball(v(0.0, -2.1, -1.1), v(1.0, 0.8, 0.5))),
            ],
            0.35,
        ),
        0.2,
    );
    for (i, x) in [-0.72, -0.3, 0.06, 0.4, 0.72].into_iter().enumerate() {
        let r = cfg.pick([0.36, 0.29, 0.28, 0.27, 0.27][i], 0.5);
        f.add(l.cone(v(x, -2.5, -1.12), v(x * 1.12, -3.3 + 0.12 * i as f64, -1.22), r, r), 0.07);
        if !cfg.fdm {
            f.add(l.cone(v(x * 0.4, -0.7, -0.05), v(x, -2.3, -0.72), 0.14, 0.14), 0.1);
        }
    }
    for g in [-1.0, 1.0] {
        f.add(l.sphere(v(g * 0.66, 0.05, 0.05), 0.36), 0.12);
    }
}

fn legs(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let leg = Pair([(T.p(v(-1.3, 0.1, -0.2)), at(-1.7, 0.3, 7.0), at(-1.3, 1.5, 1.5)), (T.p(v(1.3, -0.1, -0.1)), KNEE, ANKLE)]);
    f.add(
        Union(
            vec![
                Box::new(Ellipsoid(T.p(v(0.0, 0.2, 0.2)), v(2.2, 1.8, 1.6), T.r)),
                Box::new(Ellipsoid(T.p(v(0.0, 0.6, -0.8)), v(2.0, 1.6, 1.5), T.r)),
            ],
            0.4,
        ),
        0.2,
    );
    for (sx, (hip, knee, ankle)) in leg.0.into_iter().zip([-1.0, 1.0]).map(|(a, s)| (s, a)) {
        let (th, sh) = ((knee - hip).unit(), (ankle - knee).unit());
        let fr = if sx > 0.0 { -((hip - knee).unit() + (ankle - knee).unit()).unit() } else { v(0.1, -1.0, 0.1) };
        let fr = (fr - sh * fr.dot(sh)).unit();
        let (ln, lt) = ((ankle - knee).len(), (knee - hip).len());
        // trousers, rolled up above the knee in three thick turns
        let end = hip + th * (lt - 0.75);
        f.add(Union(vec![Box::new(Cone(hip, end, 1.8, 1.42))], 0.0), 0.45);
        let u = fr.cross(th).unit();
        let w = th.cross(u).unit();
        for (t0, sg, rr) in [(-1.9, 1.0, 0.36), (-2.7, -1.0, 0.34), (-3.4, 1.0, 0.3)] {
            let aa = linspace(-1.4, 1.4, 11).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &aa.iter().copied().map(|a| knee + th * (t0 + 0.25 * a * a)).collect::<Vec<_>>(),
                &aa.iter().copied().map(|a| w * sg * a.cos() + u * a.sin()).collect::<Vec<_>>(),
                rr,
                rr * 0.6,
                0.2,
                true,
                0.0,
                3.0,
                1.6,
            );
        }
        for (t, rr2, r) in [(0.35, 1.32, 0.42), (-0.25, 1.4, 0.45), (-0.85, 1.42, 0.4)] {
            f.add(Ring(end + th * t, (th + u * 0.07 * (if t > 0.0 { 1.0 } else { -1.0 })).unit(), rr2, r), 0.05);
        }
        // bony knee, thin shin with the calf slung behind it
        let cal = -fr;
        f.add(
            Union(
                vec![
                    Box::new(Cone(end, knee, 1.1, 1.0)),
                    Box::new(Sphere(knee, 1.08)),
                    Box::new(Cone(knee, ankle, 0.92, 0.68)),
                    Box::new(Ellipsoid(knee + sh * ln * 0.36 + cal * 0.42, v(0.92, 0.95, 1.5), place::frame(sh, UP))),
                ],
                0.35,
            ),
            0.1,
        );
        f.add(
            Ellipsoid(knee + (fr + th * 0.5).unit() * 0.72, v(0.62, 0.62, 0.55), place::frame((fr + th * 0.5).unit(), UP)),
            0.15,
        );
        f.add(Cone(knee + sh * 1.0 + fr * 0.55, ankle - sh * 0.6 + fr * 0.35, 0.36, 0.34), 0.2); // shin bone
        if sx < 0.0 {
            foot(cfg, f, ankle, v(-0.25, -1.0, 0.0), UP, 1.1);
        } else {
            foot(cfg, f, ankle, (sh * 0.45 + v(-0.45, -0.75, -0.35)).unit(), (fr + UP * 0.5).unit(), 1.05);
        }
    }
    // the catch: leeches hanging from the raised shin, two on the standing leg
    let sh = (ANKLE - KNEE).unit();
    for (t, side, l, sw) in [(0.2, -0.5, 2.3, 0.3), (0.42, 0.35, 3.0, -0.4), (0.63, -0.6, 2.2, 0.35), (0.84, 0.3, 2.6, 0.3)] {
        let c = KNEE + (ANKLE - KNEE) * t;
        let d = v(0.0, side - 0.55, -0.9).unit();
        let q = f.surface_point(c, d, 2.5).ok_or("no surface here")?;
        let n = human::grad(f, q);
        leech(
            cfg,
            f,
            &[q - n * 0.1, q + n * 0.45 - UP * 0.4, q + n * 0.5 - UP * l * 0.55 + sh * sw, q + n * 0.25 - UP * l + sh * sw * 1.7],
            0.52,
            6,
        );
    }
    for (z, a, dz) in [(4.6, -0.5, -1.7), (3.2, 0.7, 1.5)] {
        let c = at(-1.45, 1.0, z);
        let mut qq: Vec<V3> = Vec::new();
        for t in linspace(0.0, 1.0, 5) {
            let b = a + 1.1 * t * (if a < 0.0 { 1.0 } else { -1.0 });
            let q = f.surface_point(c + UP * dz * t, v(b.sin(), -b.cos(), 0.0), 2.2).ok_or("no surface here")?;
            qq.push(q + human::grad(f, q) * 0.2);
        }
        leech(cfg, f, &qq, 0.46, 3);
    }
    Ok(())
}

fn coat(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(Coat::new(), 0.15);
    // waistcoat showing between lapels; row of buttons
    for g in [-1.0, 1.0] {
        let qq = {
            let mut list = Vec::new();
            for (x, z) in [(0.75, 8.2), (1.35, 7.0), (1.5, 5.4), (1.35, 3.6), (1.5, 1.8), (1.9, 0.3)] {
                list.push(on_front(f, g * x, z)?);
            }
            list
        };
        let qq = qq.iter().copied().collect::<Vec<_>>();
        f.add(
            Tube::new(
                &undead::spline(&qq.iter().copied().map(|(q, n)| q + n * 0.02).collect::<Vec<_>>(), 5),
                &vec![cfg.pick(0.33, 0.45); 5 * (qq.len() - 1) + 1],
                false,
            ),
            0.1,
        );
        let (q, _n) = on_front(f, g * 1.75, 6.9)?; // lapel notch
        f.add(Ellipsoid(q, v(0.75, 0.32, 0.95), T.r * rot(0.0, g * 25.0, g * 25.0)), 0.08);
    }
    for z in [5.6, 4.3, 3.0, 1.7] {
        let (q, n) = on_front(f, 0.0, z)?;
        f.add(Sphere(q + n * 0.05, cfg.pick(0.3, 0.42)), 0.04);
    }
    if !cfg.fdm {
        let qq = {
            let mut list = Vec::new();
            for z in linspace(7.2, 0.6, 12) {
                list.push(on_front(f, 0.32, z)?.0);
            }
            list
        };
        f.sub(
            Tube::new(
                &qq.iter().copied().collect::<Vec<_>>(),
                &vec![0.12; qq.len()],
                false,
            ),
            0.05,
        );
    }
    // neckerchief
    f.add(Ring(T.p(v(0.0, -0.05, 9.0)), (T.r * v(0.0, -0.25, 1.0)).unit(), 1.4, 0.5), 0.1);
    let (mut q, mut n) = on_front(f, 0.0, 8.3)?;
    f.add(Sphere(q + n * 0.1, 0.5), 0.08);
    for g in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &[q + n * 0.1, q + n * 0.25 + T.r * v(g * 0.55, 0.0, -1.5)],
                &[cfg.pick(0.34, 0.48), cfg.pick(0.42, 0.52)],
                false,
            ),
            0.08,
        );
    }
    // back: seam, two buttons, a stitched patch
    for deg in [163.0, 197.0] {
        (q, n) = on_coat(f, deg, 0.0, 5.0)?;
        f.add(Sphere(q + n * 0.05, 0.38), 0.04);
    }
    let (q, n) = on_coat(f, 200.0, 4.9, 5.0)?;
    let m = place::frame(n, UP);
    f.add(Cuboid(q - n * 0.1, v(0.95, 1.05, 0.33), 0.12, m * rot(0.0, 0.0, 12.0)), 0.04);
    if !cfg.fdm {
        let s = m * rot(0.0, 0.0, 12.0);
        for a in (0..14).map(|i| (2.0 * PI) * i as f64 / 14.0) {
            let o = [a.cos(), a.sin()].into_iter().map(|t| t / a.cos().abs().max(a.sin().abs())).collect::<Vec<_>>();
            let p = q + s * v(o[0] * 0.95, o[1] * 1.05, 0.12);
            f.sub(Cone(p - s * v(o[0], o[1], 0.0) * 0.2, p + s * v(o[0], o[1], 0.0) * 0.18, 0.1, 0.1), 0.03);
        }
        let qq = {
            let mut list = Vec::new();
            for z in linspace(8.0, -0.4, 14) {
                list.push(on_coat(f, 180.0, z, 5.0)?.0);
            }
            list
        };
        f.sub(Tube::new(&qq, &vec![0.11; 14], false), 0.05);
    }
    // satchel on its strap: left shoulder to right hip
    let line = vec![
        (-88.0, 0.4),
        (-68.0, 1.3),
        (-45.0, 2.6),
        (-20.0, 4.3),
        (5.0, 5.8),
        (26.0, 7.0),
        (45.0, 7.8),
        (90.0, 8.2),
        (135.0, 7.8),
        (160.0, 6.6),
        (185.0, 5.0),
        (210.0, 3.3),
        (235.0, 1.8),
        (258.0, 0.8),
    ];
    let pp = {
        let mut list = Vec::new();
        for (a, z) in line.iter().copied() {
            list.push(on_coat(f, a, z, 5.0)?);
        }
        list
    };
    biped::strap(
        cfg,
        f,
        &pp.iter().copied().map(|(q, n)| (q + n * 0.1, n)).collect::<Vec<_>>(),
        0.85,
        cfg.pick(0.4, 0.55),
        0.05,
        false,
        0,
        0.28,
    );
    let (q, n) = on_coat(f, -98.0, -1.1, 5.0)?;
    let n = n.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let w = UP.cross(n);
    let s = Local { c: q + n * 0.75, r: M3([w, n, UP]), s: 1.0 };
    f.add(s.cuboid(v(0.0, 0.0, 0.0), v(1.75, 0.95, 1.55), 0.45, M3::ID), 0.08);
    f.add(s.cuboid(v(0.0, 0.75, 0.45), v(1.65, 0.42, 0.95), 0.3, M3::ID), 0.05);
    f.add(s.cuboid(v(0.0, 1.15, -0.4), v(0.42, 0.25, 0.42), 0.1, M3::ID), 0.04);
    for x in [-0.75, 0.55] {
        // stoppered phials in the satchel
        f.add(s.cone(v(x, 0.0, 1.2), v(x, 0.0, 2.2), 0.52, 0.48), 0.06);
        f.add(s.cone(v(x, 0.0, 2.3), v(x, 0.0, 2.8), 0.36, 0.42), 0.05);
    }
    Ok(())
}

fn arms(cfg: &Cfg, f: &mut Field) {
    for (sx, hand, pole) in [(-1.0, TWEEZ, v(-1.0, 0.0, 0.1)), (1.0, JHAND, v(1.0, 0.5, 0.2))] {
        let s = T.p(v(sx * 2.75, 0.3, 7.2));
        let (e, _w) = place::two_bone(s, hand, 4.7, 4.9, pole);
        let (d, b) = ((hand - e).unit(), (e - s).unit());
        let w = hand - d * 1.1;
        let inn = ((s - e).unit() + d).unit();
        f.add(
            Union(
                vec![
                    Box::new(Ellipsoid(s + b * 0.3, v(1.3, 1.3, 1.6), place::frame(b, UP))),
                    Box::new(Cone(s, e, 1.22, 1.0)),
                    Box::new(Sphere(e - inn * 0.12, 1.0)),
                    Box::new(Cone(e, w - d * 0.9, 1.0, 1.02)),
                ],
                0.3,
            ),
            0.4,
        );
        let u = inn.cross(b).unit();
        for (c, ax, t0, sg, rr) in [
            (e, b, -0.7, 1.0, 0.34),
            (e, d, 0.6, 1.0, 0.34),
            (e, b, -1.6, 1.0, 0.28),
            (e, b, -2.5, -1.0, 0.26),
            (e, b, -1.2, -1.0, 0.28),
        ] {
            let m = (inn * sg - ax * (inn * sg).dot(ax)).unit();
            let aa = linspace(-1.5, 1.5, 11).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &aa.iter().copied().map(|a| c + ax * (t0 + 0.18 * a * a)).collect::<Vec<_>>(),
                &aa.iter().copied().map(|a| m * a.cos() + u * a.sin()).collect::<Vec<_>>(),
                rr,
                rr * 0.6,
                0.18,
                true,
                0.0,
                2.4,
                1.6,
            );
        }
        f.add(sculpt::disc(w - d * 1.5, w - d * 0.4, 1.25, 1.2, 0.2), 0.06); // worn cuff
        f.sub(Sphere(w - d * 0.2, 0.85), 0.1);
        f.add(Cone(w - d * 1.0, hand - d * 0.3, 0.62, 0.62), 0.1);
        if sx < 0.0 {
            let ax = (TIP - hand).unit();
            f.apply_ops(&human::grip_ops(cfg, hand, ax, (w - hand + UP * 0.2).unit(), 0.42, 1.12, 1.0, 245.0, true));
        } else {
            f.apply_ops(&human::grip_ops(cfg, JAR, UP, JOUT, 1.42, cfg.pick(1.12, 0.92), 1.0, 118.0, false));
        }
    }
    // tweezers: two long springy arms joined at the back, closed on the leech
    let ax = (TIP - TWEEZ).unit();
    let sd = ax.cross(UP).unit();
    let a = TWEEZ - ax * 1.9;
    f.add(Sphere(a, cfg.pick(0.45, 0.6)), 0.05);
    for g in [-1.0, 1.0] {
        let o = cfg.pick(0.42, 0.45);
        f.add(
            Tube::new(
                &undead::spline(&[a, TWEEZ - ax * 0.5 + sd * g * o, TWEEZ + ax * 1.4 + sd * g * o, TIP + sd * g * 0.12], 5),
                &vec![cfg.pick(0.33, 0.5); 16],
                false,
            ),
            0.05,
        );
    }
}

/// The leech that will not let go: stretched from the shin to the tweezers.
fn prize(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let c = KNEE + (ANKLE - KNEE) * 0.55;
    let d = (TIP - c).unit();
    let q = f.surface_point(c, d, 2.5).ok_or("no surface here")?;
    leech(
        cfg,
        f,
        &[q - d * 0.1, q + (TIP - q) * 0.35 - UP * 0.1, q + (TIP - q) * 0.7, TIP, TIP + d * 0.9 - UP * 0.35 + v(-0.2, 0.0, 0.0)],
        0.55,
        6,
    );
    f.add(Sphere(q, 0.72), 0.35); // the skin pulled up with it
    Ok(())
}

fn jar_body(cfg: &Cfg, f: &mut Field, c: V3, rr: M3, r: f64, h: f64, lid: bool) -> Local {
    let j = Local { c, r: rr, s: 1.0 };
    f.add(sculpt::disc(j.p(v(0.0, 0.0, -h)), j.p(v(0.0, 0.0, h * 0.55)), r, r, 0.35), 0.04);
    f.add(sculpt::disc(j.p(v(0.0, 0.0, h * 0.4)), j.p(v(0.0, 0.0, h * 0.95)), r * 0.88, r * 0.72, 0.15), 0.12);
    f.add(Ring(j.p(v(0.0, 0.0, h * 0.98)), j.r.0[2].unit(), r * 0.74, cfg.pick(0.32, 0.42)), 0.05);
    if !cfg.fdm {
        for z in [-h * 0.72, h * 0.3] {
            f.add(Ring(j.p(v(0.0, 0.0, z)), j.r.0[2].unit(), r - 0.03, 0.15), 0.04);
        }
    }
    if lid {
        // cloth tied over the mouth
        f.add(j.ball(v(0.0, 0.0, h * 1.02), v(r * 0.95, r * 0.95, 0.5)), 0.06);
        let n = cfg.choose(11, 7);
        for i in 0..n {
            let a = 2.0 * PI * i as f64 / n as f64;
            let o = v(a.cos(), a.sin(), 0.0);
            f.add(
                j.cone(
                    o * r * 0.8 + v(0.0, 0.0, h * 0.95),
                    o * r * 1.0 + v(0.0, 0.0, h * 0.5),
                    cfg.pick(0.32, 0.48),
                    cfg.pick(0.32, 0.48),
                ),
                0.08,
            );
        }
        f.add(Ring(j.p(v(0.0, 0.0, h * 0.8)), j.r.0[2].unit(), r * 0.9, cfg.pick(0.24, 0.4)), 0.04);
    } else {
        f.sub(sculpt::disc(j.p(v(0.0, 0.0, h * 0.35)), j.p(v(0.0, 0.0, h * 1.4)), r * 0.36, r * 0.42, 0.1), 0.06);
    }
    j
}

fn jar(cfg: &Cfg, f: &mut Field) {
    let j = jar_body(cfg, f, JAR, rot(6.0, -8.0, 0.0), 1.5, 1.9, false);
    leech(
        cfg,
        f,
        &[j.p(v(-0.5, -0.4, 0.9)), j.p(v(-0.75, -0.75, 2.1)), j.p(v(-1.45, -1.05, 1.6)), j.p(v(-1.5, -1.0, 0.2))],
        0.45,
        5,
    );
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) -> Result<()> {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(T.p(v(0.0, 0.1, 8.4)), l.p(v(0.0, 0.4, -1.2)), 1.15, 1.1), 0.3);
    f.add(l.sphere(v(0.0, -0.75, -2.75), 0.45), 0.25); // Adam's apple
    let (body, mut det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 0.85, 1.0, false);
    let pp = |q: V3| Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }.on_head(q);
    for sx in [-1.0, 1.0] {
        det.push(sub(l.ball(v(sx * 1.42, -1.35, -1.25), v(0.38, 0.6, 0.6)), 0.3)); // hollow cheeks
    }
    f.apply_ops(&{
        let mut all: Vec<Op> = body;
        all.extend(det);
        all
    });
    f.add(l.cone(v(0.0, -2.3, -0.1), v(0.0, -3.15, -0.85), 0.3, 0.4), 0.12); // a long nose
    f.add(l.ball(v(0.0, -2.05, -2.15), v(0.5, 0.45, 0.45)), 0.2);
    f.add(l.ell(v(0.36, -2.45, -1.5), if !cfg.fdm { v(0.27, 0.42, 0.2) } else { v(0.42, 0.5, 0.4) }, rot(18.0, 0.0, 20.0)), 0.05); // tip of the tongue
    for sx in [-1.0, 1.0] {
        let qq = undead::spline(
            &[
                l.p(v(sx * 0.18, -2.3, 0.35)),
                l.p(v(sx * 0.75, -2.3, 0.62 + 0.15 * f64::from(sx > 0.0))),
                l.p(v(sx * 1.45, -1.75, 0.35)),
            ],
            4,
        );
        f.add(Tube::new(&qq, &linspace(cfg.r_feature(0.28), cfg.r_feature(0.3), qq.len()).collect::<Vec<_>>(), false), 0.07);
        if !cfg.fdm {
            f.sub(l.sphere(v(sx * 0.6, -2.29, -0.08), 0.13), 0.03);
        }
        f.apply_ops(&bandit::ear_ops(cfg, &pp, HEAD_R, HS, sx));
    }
    if !cfg.fdm {
        // stubble
        let mut rng = Rng::new(5);
        for _ in 0..60 {
            let a = rng.uniform(-1.2, 1.2);
            let q = f
                .surface_point(l.p(v(0.0, -0.6, rng.uniform(-2.2, -1.3))), HEAD_R * v(a.sin(), -a.cos(), -0.25), 2.5)
                .ok_or("no surface here")?;
            if HEAD_R.inv(q - l.c)[2] < -1.7 * HS {
                f.sub(Sphere(q + human::grad(f, q) * 0.03, 0.1), 0.02);
            }
        }
    }
    // lank hair from under the hat
    f.add(l.ball(v(0.0, 0.5, 0.2), v(1.9, 2.1, 2.1)), 0.08);
    let n = cfg.choose(17, 10);
    for (i, a) in linspace(68.0_f64.to_radians(), 292.0_f64.to_radians(), n).enumerate() {
        let o = v(a.sin(), -a.cos(), 0.0);
        let o2 = o.zip(v(1.9, 2.15, 1.0), |a, b| a * b);
        let ll = 3.2 + 0.7 * (2.3 * i as f64).sin();
        let aa = l.p(o2 * 0.95 + v(0.0, 0.35, 0.9));
        let b = l.p(o2 * 1.04 + v(0.0, 0.35, -0.8));
        let cc = b + (-UP * ll * 0.55 + HEAD_R * o * 0.1);
        let d = cc + (-UP * ll * 0.35 + HEAD_R * o * 0.25);
        let qq = undead::spline(&[aa, b, cc, d], 4);
        f.add(
            Tube::new(
                &qq,
                &linspace(0.0, 1.0, qq.len())
                    .map(|t| interp(t, &[0.0, 0.5, 1.0], &[0.45, cfg.pick(0.42, 0.55), cfg.pick(0.3, 0.48)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            cfg.pick(0.07, 0.2),
        );
    }
    // tall hat: dented, the brim sagging, set back on the head
    let k = Local { c: l.p(v(0.0, 0.35, 1.0)), r: HEAD_R * rot(-20.0, -5.0, 0.0), s: HS };
    let brim = {
        let cfg = *cfg;
        move |p: V3| {
            let V3([x, y, z]) = world_to(k, p);
            let (r, th) = ((x * x + y * y).sqrt(), x.atan2(-y));
            let z = z - 0.045 * (r - 1.8).powi(2) * (r - 1.8).signum() * (1.0 - 2.0 * th.cos().powi(2)) * 1.6;
            let (q0, q1) = (r - (3.6 + 0.12 * (3.0 * th).sin()), z.abs() - cfg.pick(0.36, 0.55));
            smax(q0, q1, 0.25) * 0.9
        }
    };
    let c = k.p(v(0.0, 0.0, 0.0));
    f.add(Func(brim, c - V3::splat(4.4), c + V3::splat(4.4)), 0.06);
    f.add(sculpt::disc(k.p(v(0.0, 0.0, -0.1)), k.p(v(0.1, 0.1, 2.6)), 2.35 * HS, 2.05 * HS, 0.15), 0.12);
    f.add(sculpt::disc(k.p(v(0.1, 0.1, 2.3)), k.p(v(0.45, 0.25, 5.3)), 2.05 * HS, 2.35 * HS, 0.25), 0.35);
    f.sub(k.ball(v(-2.4, -0.9, 3.5), v(0.75, 1.3, 1.0)), 0.4); // dent
    f.sub(k.ball(v(0.45, 0.25, 5.65), v(1.7, 1.7, 0.45)), 0.2);
    f.add(sculpt::disc(k.p(v(0.0, 0.0, 0.35)), k.p(v(0.03, 0.03, 1.25)), 2.42 * HS, 2.32 * HS, 0.12), 0.04); // band
    if !cfg.fdm {
        for a in linspace(0.3, 1.2, 4) {
            // torn crown, stitched up
            let p = k.p(v(0.3 + 2.25 * a.sin(), 0.2 - 2.25 * a.cos(), 4.1));
            f.sub(Cone(p + k.r.0[2] * 0.4, p - k.r.0[2] * 0.4, 0.12, 0.12), 0.03);
        }
        f.sub(
            Tube::new(
                &linspace(0.1, 1.4, 12).map(|a| k.p(v(0.3 + 2.3 * a.sin(), 0.2 - 2.3 * a.cos(), 4.1))).collect::<Vec<_>>(),
                &vec![0.13; 12],
                false,
            ),
            0.03,
        );
    }
    // feather in the band, and the leech climbing the crown
    let p = k.p(v(2.35, 0.3, 0.8));
    let qq = undead::spline(&[p, k.p(v(2.95, 0.7, 2.2)), k.p(v(3.0, 1.4, 3.9)), k.p(v(2.8, 2.3, 5.0))], 5);
    f.add(
        Tube::new(
            &qq,
            &linspace(0.0, 1.0, qq.len())
                .map(|t| {
                    interp(t, &[0.0, 0.4, 0.85, 1.0], &[cfg.pick(0.32, 0.5), 0.55, cfg.pick(0.45, 0.55), cfg.pick(0.3, 0.48)])
                })
                .collect::<Vec<_>>(),
            false,
        ),
        0.08,
    );
    let mut qq: Vec<V3> = Vec::new();
    for (a, z) in [(-0.9_f64, 1.7), (-0.45, 2.2), (-0.2, 3.2), (-0.45, 4.2), (-0.15, 4.9)] {
        let q = f.surface_point(k.p(v(0.2, 0.1, z)), k.r * v(a.sin(), -a.cos(), 0.0), 3.5).ok_or("no surface here")?;
        qq.push(q + human::grad(f, q) * 0.22);
    }
    leech(cfg, f, &qq.iter().rev().copied().collect::<Vec<_>>(), 0.5, 5);
    st.crown = k.p(v(0.45, -1.8, 5.3))[2] - H;
    Ok(())
}

/// Signed distance-like value: below 0 in the pool.
fn pool(x: f64, y: f64) -> f64 {
    let a = (y + 1.6).atan2(x + 0.2);
    let r = ((x + 0.2).powi(2) + (y + 1.6).powi(2)).sqrt();
    r - (8.3 + 0.7 * (2.0 * a + 0.6).sin() + 0.45 * (5.0 * a + 2.0).sin())
}

struct Bog {
    n1: Noise2,
    n2: Noise2,
    lo: V3,
    hi: V3,
}

impl Bog {
    fn new(r: f64) -> Bog {
        let n1_ = Noise2::new(3.0, 17);
        let n2_ = Noise2::new(0.8, 18);
        Bog { n1: n1_, n2: n2_, lo: at(-r, -r, -0.6), hi: at(r, r, 2.6) }
    }
    fn height(&self, x: f64, y: f64) -> f64 {
        let p = pool(x, y);
        let bank =
            WATER + 0.35 + p.clamp(0.0, 3.0) * 0.32 + 0.25 * self.n1.at(x, y) * p.clamp(0.0, 1.0) + 0.09 * self.n2.at(x, y);
        let r = ((x - LEG.0).powi(2) + (y - LEG.1).powi(2)).sqrt();
        let w = WATER + 0.13 * (2.0 * PI * (r - 1.4) / 1.5).cos() * (-(r - 1.4).clamp(0.0, 9.0) / 3.2).exp();
        let t = (p / 0.6 + 0.5).clamp(0.0, 1.0);
        let t = t * t * (3.0 - 2.0 * t);
        let edge = ((11.45 - (x * x + y * y).sqrt()) / 1.5).clamp(0.0, 1.0); // the bog runs out into the bevel
        (w * (1.0 - t) + bank * t) * (edge * (2.0 - edge)).sqrt() - 0.1
    }
}

impl Prim for Bog {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        (p[2] - H - self.height(p[0], p[1])) * 0.85
    }
}

/// Floating pad with a notch, its rim a little raised.
fn lily(cfg: &Cfg, f: &mut Field, x: f64, y: f64, r: f64, a: f64, z: f64, flower: bool, _frog: bool) {
    let c = at(x, y, z + 0.1);
    let t = cfg.pick(0.3, 0.42);
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
            let q = (dx * dx + dy * dy).sqrt();
            let th = dy.atan2(dx) - a.to_radians();
            let th = (modulo(th + PI, 2.0 * PI) - PI).abs();
            let rib = if !cfg.fdm { 0.07 * (9.0 * th).cos() * (q / r).clamp(0.0, 1.0) } else { 0.0 };
            let d = smax(q - r, (dz - 0.22 * (q / r).powi(4) + rib).abs() - t, 0.15);
            smax(d, -(q * th.clamp(0.0, 1.5).sin() - 0.32 * q).max(-q * th.cos()), 0.08) * 0.9
        }
    };
    f.add(Func(fnfn, c - v(r, r, 0.9), c + v(r, r, 0.9)), 0.04);
    if flower {
        let p = c + UP * 0.2;
        for (mut m, el, l, w) in [(8, 18.0_f64, 1.35, 0.42), (6, 52.0, 1.15, 0.38)] {
            m = cfg.pick(m as f64, if el < 30.0 { 6.0 } else { 4.0 }) as usize;
            for i in 0..m {
                let b = 2.0 * PI * i as f64 / m as f64 + el;
                let d = v(b.cos() * el.to_radians().cos(), b.sin() * el.to_radians().cos(), el.to_radians().sin());
                f.add(
                    Union(
                        vec![
                            Box::new(Cone(p + d * 0.2, p + d * l * 0.6, 0.32, w)),
                            Box::new(Cone(p + d * l * 0.6, p + d * l + UP * 0.15, w, cfg.pick(0.31, 0.42))),
                        ],
                        0.0,
                    ),
                    0.05,
                );
            }
        }
        f.add(Sphere(p + UP * 0.45, 0.45), 0.05);
    }
}

fn frog(f: &mut Field, x: f64, y: f64, a: f64) {
    let l = Local { c: at(x, y, WATER + 0.35), r: rot(0.0, 0.0, a), s: 0.8 };
    f.add(
        Union(
            vec![
                Box::new(l.ell(v(0.0, 0.4, 0.75), v(1.0, 1.45, 0.8), rot(-24.0, 0.0, 0.0))),
                Box::new(l.ball(v(0.0, -0.85, 1.25), v(0.9, 0.85, 0.6))),
            ],
            0.3,
        ),
        0.05,
    );
    f.sub(
        Tube::new(
            &linspace(-1.4, 1.4, 11).map(|b| l.p(v(0.95 * b.sin(), -0.85 - 0.9 * b.cos(), 1.12))).collect::<Vec<_>>(),
            &vec![0.12; 11],
            false,
        ),
        0.04,
    );
    for g in [-1.0, 1.0] {
        f.add(l.sphere(v(g * 0.55, -0.75, 1.78), 0.4), 0.06);
        f.add(l.ell(v(g * 1.05, 0.95, 0.55), v(0.5, 1.1, 0.6), rot(0.0, 0.0, g * 25.0)), 0.1);
        f.add(l.cone(v(g * 1.35, 0.3, 0.2), v(g * 1.5, -0.6, 0.1), 0.36, 0.42), 0.08);
        f.add(
            Tube::new(
                &[l.p(v(g * 0.75, -0.6, 0.8)), l.p(v(g * 1.1, -0.75, 0.4)), l.p(v(g * 0.95, -1.35, 0.1))],
                &[0.4, 0.36, 0.42],
                false,
            ),
            0.08,
        );
    }
}

fn base_props(cfg: &Cfg, f: &mut Field) {
    let _r_top = base_dims(DIAM).2;
    let bog = Bog::new(12.5);
    f.add(&bog, 0.0);
    let hz = |x: f64, y: f64| bog.height(x, y);
    // ring of water drawn up the leg
    f.add(Ring(at(LEG.0, LEG.1, WATER + 0.05), UP, 1.0, 0.35), 0.15);
    lily(cfg, f, -5.4, -4.6, 2.0, 200.0, WATER, false, false);
    frog(f, -5.4, -4.6, 25.0);
    lily(cfg, f, 2.2, -8.2, 1.7, 80.0, WATER, true, false);
    lily(cfg, f, -2.0, -8.6, 1.3, 330.0, WATER, false, false);
    lily(cfg, f, 5.2, 0.6, 1.5, 20.0, WATER, false, false);
    // a leech swimming up to the free meal
    leech(
        cfg,
        f,
        &(0..4)
            .map(|i| {
                at(-3.4 - 0.5 * i as f64, -0.4 - 0.75 * i as f64, WATER + 0.12)
                    + v(0.5, -0.3, 0.0) * (if i % 2 != 0 { 1.0 } else { -1.0 }) * 0.8
            })
            .collect::<Vec<_>>(),
        0.45,
        5,
    );
    // second jar on the bank, half pushed into the mud, full
    let j = at(6.6, 6.6, hz(6.6, 6.6) + 1.45);
    jar_body(cfg, f, j, rot(-6.0, 8.0, 0.0), 1.55, 1.9, true);
    // reeds and cattails on the far bank
    let mut rng = Rng::new(12);
    for (x, y, h, cat) in [
        (-7.6, 6.4, 11.5, 1.0),
        (-6.5, 7.6, 9.3, 1.0),
        (-8.6, 4.9, 7.6, 0.0),
        (-5.3, 8.6, 7.4, 0.0),
        (-7.9, 7.2, 5.6, 0.0),
        (-9.4, 3.6, 5.2, 0.0),
    ] {
        let z0 = hz(x, y);
        let mut l = v(rng.uniform(-0.5, 0.3), rng.uniform(-0.2, 0.5), 0.0);
        while (x + l[0] * 1.2).hypot(y + l[1] * 1.2) > 11.4 {
            l = l * 0.7;
        }
        let qq = undead::spline(&[at(x, y, z0 - 0.4), at(x, y, z0) + l * 0.3 + UP * h * 0.5, at(x, y, z0) + l * 1.2 + UP * h], 6);
        f.add(
            Tube::new(
                &qq,
                &linspace(0.62, if cat != 0.0 { cfg.pick(0.42, 0.56) } else { cfg.pick(0.34, 0.52) }, qq.len())
                    .collect::<Vec<_>>(),
                false,
            ),
            0.15,
        );
        if cat != 0.0 {
            let d = (qq[qq.len() - 1] - qq[qq.len() - 3]).unit();
            f.add(Cone(qq[qq.len() - 1] - d * 2.7, qq[qq.len() - 1] - d * 1.1, 0.86, 0.82), 0.05);
        }
    }
    for (x, y, dd, l) in [
        (-7.2, 7.0, (0.9, 0.2), 6.0),
        (-7.0, 6.2, (-0.3, -1.0), 5.2),
        (-5.8, 8.0, (1.0, -0.1), 5.0),
        (-8.6, 4.2, (0.3, -1.0), 4.6),
    ] {
        let z0 = hz(x, y);
        let d3 = v(dd.0, dd.1, 0.0);
        let qq = undead::spline(
            &[
                at(x, y, z0 - 0.3),
                at(x, y, z0 + l * 0.62) + d3 * 0.7,
                at(x, y, z0 + l * 0.85) + d3 * 1.7,
                at(x, y, z0 + l * 0.62) + d3 * 2.7,
            ],
            6,
        );
        f.add(
            Tube::new(
                &qq,
                &linspace(0.0, 1.0, qq.len())
                    .map(|t| interp(t, &[0.0, 0.5, 1.0], &[0.6, cfg.pick(0.5, 0.6), cfg.pick(0.33, 0.52)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.12,
        );
    }
    // heron's track across the mud, front left
    for (x, y, a) in [(8.2, 2.6, 150.0_f64), (9.3, -0.6, 168.0)] {
        for (b, l) in [(-32.0, 1.15), (0.0, 1.35), (32.0, 1.15), (180.0, 0.7)] {
            let d = v((a + b).to_radians().sin(), (a + b).to_radians().cos(), 0.0);
            let p = at(x, y, 0.0);
            let qq = linspace(0.0, l, 5).map(|t| p + d * t).collect::<Vec<_>>();
            let qq = qq.iter().copied().map(|q| v(q[0], q[1], H + hz(q[0], q[1]) + 0.05)).collect::<Vec<_>>();
            f.sub(Tube::new(&qq, &linspace(0.3, 0.2, 5).collect::<Vec<_>>(), false), 0.08);
        }
    }
    for _ in 0..9 {
        // pebbles on the bank
        let (a, r) = (rng.uniform(-0.3, 2.6), rng.uniform(9.0, 10.6));
        let (x, y) = (r * a.cos(), r * a.sin());
        if pool(x, y) > 0.8 {
            f.add(Ellipsoid(at(x, y, hz(x, y) + 0.05), v(0.55, 0.42, 0.35), rot(0.0, 0.0, 90.0 * a)), 0.1);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut st = State::default();
    let (rr, _, r_top) = base_dims(DIAM);
    let h = cfg.vox(cfg.pick(0.135, 0.142));
    let lo = at(-rr, -rr, -0.7);
    let mut f = Field::new(lo, at(rr, rr, 34.0), h);
    legs(cfg, &mut f)?;
    coat(cfg, &mut f)?;
    arms(cfg, &mut f);
    head(cfg, &mut st, &mut f)?;
    prize(cfg, &mut f)?;
    jar(cfg, &mut f);
    let mut b = Field::new(lo, at(rr, rr, 14.5), h);
    base_props(cfg, &mut b);
    let mut out = bevel_base(DIAM, cfg); // the bog covers the whole top
    for mut g in [b, f] {
        if cfg.fdm {
            // round off the thinnest edges and thicken everything a little
            g.map(|_, d| d.clamp(-1.0, 1.0));
            g.blur(0.6);
            g.map(|_, d| d - 0.05);
        }
        g.map(|p, d| {
            let r = (p[0].powi(2) + p[1].powi(2)).sqrt();
            let rim = r - (if p[2] < H + 1.0 { r_top - 0.1 } else { rr - 0.1 });
            d.max(H - 0.6 - p[2]).max(rim)
        });
        g.fill_voids();
        out = out.union(&g.to_solid()?);
    }
    let out = largest(out);
    figure(out, &[("crown", st.crown)])
}
