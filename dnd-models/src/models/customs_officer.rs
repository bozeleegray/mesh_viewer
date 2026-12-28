//! Customs Officer (#1739), Medium NPC, 25 mm base: an officer prying open a crate that is moving.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::frame;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::common;
use crate::kits::human;
use crate::kits::human::Pchip;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::sculpt;
use crate::kits::undead;
use crate::mesh::largest;
use crate::noise::Noise2;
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
const FLOOR: f64 = 0.35;
const OX: f64 = -2.5;
const OY: f64 = 1.7;
const HEAD_C: V3 = v(-2.45, 2.45, 27.099999999999998);
const HS: f64 = 1.1;
const HEAD_R: M3 = M3([
    v(0.898794046299167, 0.4383711467890774, 0.0),
    v(-0.4367030122276772, 0.8953738635996571, 0.08715574274765817),
    v(0.038206562897544726, -0.07833506268237697, 0.9961946980917455),
]);
const CR: (f64, f64) = (5.1, -5.0);
const CE: V3 = v(2.85, 2.45, 2.75);
const CYAW: f64 = -8.0;
static CRATE: LazyLock<Local> = LazyLock::new(|| Local { c: at(CR.0, CR.1, FLOOR + CE[2]), r: rot(0.0, 0.0, CYAW), s: 1.0 });
const LIFT: f64 = 21.0;
const TIP: V3 = v(2.8997314655234794, -4.488806909091538, 9.8);
const BAR_HAND: V3 = v(-2.15, -3.5999999999999996, 17.0);
const BAR_D: V3 = v(-0.5712944738827855, 0.10055395598351832, 0.8145621683131717);
const LIST_HAND: V3 = v(5.9, 0.5, 24.8);
const COAT: [[f64; 5]; 8] = [
    [5.2, 5.0, 4.6, -2.5, 2.0],
    [8.0, 4.3, 3.9, -2.5, 1.9],
    [10.8, 3.6, 3.2, -2.5, 1.8],
    [13.2, 3.65, 3.3, -2.5, 2.0],
    [16.0, 3.85, 3.3, -2.5, 2.4],
    [18.6, 3.9, 3.0, -2.5, 2.8],
    [20.3, 3.2, 2.4, -2.5, 3.0],
    [21.8, 1.8, 1.8, -2.5, 2.95],
];
static RX: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), COAT.iter().map(|r| r[1]).collect::<Vec<_>>()));
static RY: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), COAT.iter().map(|r| r[2]).collect::<Vec<_>>()));
static CX: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), COAT.iter().map(|r| r[3]).collect::<Vec<_>>()));
static CY: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), COAT.iter().map(|r| r[4]).collect::<Vec<_>>()));
const SA: f64 = 0.24434609527920614;
/// the way the list faces
const SF: V3 = v(0.24192189559966773, -0.9702957262759965, 0.0);
/// across it
const SW: V3 = v(0.9702957262759965, 0.24192189559966773, 0.0);
const BARREL: (f64, f64) = (7.3, 4.6);
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

fn f_b(x: f64, y: f64, z: f64) -> V3 {
    at(x + OX, y + OY, z)
}

fn step(x: f64, w: f64) -> f64 {
    let t = (x / w + 0.5).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Breeches, stockings with a turned calf, buckled shoes; the left foot forward.
fn legs(cfg: &Cfg, f: &mut Field) {
    for (_sx, hip, knee, ankle, yaw) in [
        (-1.0, f_b(-1.9, 0.6, 10.5), f_b(-2.4, 0.1, 6.6), f_b(-2.6, 1.3, 2.0), -24.0),
        (1.0, f_b(1.9, 0.5, 10.5), f_b(2.2, -1.5, 6.7), f_b(2.3, -1.5, 2.0), 14.0),
    ] {
        let d = (ankle - knee).unit();
        let l = Local { c: v(ankle[0], ankle[1], H + FLOOR - 0.08), r: rot(0.0, 0.0, yaw), s: 1.0 };
        f.add(
            Union(
                vec![
                    Box::new(Cone(hip, knee, 2.1, 1.45)),
                    Box::new(Cone(knee, ankle, 1.2, 0.82)),
                    Box::new(Ellipsoid(knee + (ankle - knee) * 0.38 + v(0.0, 0.35, 0.0), v(1.3, 1.3, 1.9), M3::ID)),
                ],
                0.45,
            ),
            0.2,
        );
        f.add(Ring(knee + d * 0.75, d.unit(), 1.22, cfg.r_feature(0.34)), cfg.pick(0.08, 0.2)); // knee band
        f.add(
            Union(
                vec![
                    Box::new(l.cone(v(0.0, 0.1, 1.0), v(0.0, 0.05, 1.9), 1.0, 0.95)),
                    Box::new(l.ball(v(0.0, -0.95, 0.85), v(1.1, 1.9, 0.85))),
                    Box::new(l.ball(v(0.0, -2.1, 0.75), v(1.05, 0.95, 0.72))),
                ],
                0.4,
            ),
            0.06,
        );
        f.add(l.cuboid(v(0.0, -1.05, 0.22), v(1.0, 1.85, 0.28), 0.27, M3::ID), 0.05); // sole
        f.add(l.cuboid(v(0.0, 0.75, 0.4), v(0.92, 0.55, 0.45), 0.2, M3::ID), 0.05); // heel
        let t = l.r * rot(28.0, 0.0, 0.0);
        f.add(l.cuboid(v(0.0, -0.95, 1.72), v(0.72, 0.62, 0.36), 0.15, rot(28.0, 0.0, 0.0)), 0.08); // tongue and buckle
        if !cfg.fdm {
            f.sub(
                Local { c: l.p(v(0.0, -0.95, 1.72)), r: t, s: 1.0 }.cuboid(v(0.0, 0.0, 0.42), v(0.44, 0.34, 0.2), 0.06, M3::ID),
                0.03,
            );
        }
    }
}

/// Half-angle of the coat's V opening at the chest.
fn lapel_edge(z: f64) -> f64 {
    interp(z, &[15.2, 16.5, 19.0, 20.5], &[0.0, 0.16, 0.46, 0.75])
}

fn hem_z(th: f64) -> f64 {
    5.5 + 0.12 * (4.0 * th + 1.0).sin() + 4.3 * (-((th - 0.03).abs() / 0.42).powf(2.6)).exp()
}

struct Coat {
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

impl Coat {
    fn new(cfg: &Cfg) -> Coat {
        Coat { lo: f_b(-6.6, -6.0, 5.0), hi: f_b(6.6, 7.0, 22.3), cfg: *cfg }
    }
}

impl Prim for Coat {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let z = (p[2] - H).clamp(COAT[0][0], COAT[COAT.len() - 1][0]);
        let (rx, ry) = (RX.at(z), RY.at(z));
        let (x, y) = (p[0] - CX.at(z), p[1] - CY.at(z));
        let (th, r) = (x.atan2(-y), (x * x + y * y).sqrt());
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let near = ((r - 1.2) / 0.8).clamp(0.0, 1.0);
        let low = ((10.8 - z) / 4.5).clamp(0.0, 1.0);
        let side = (th.abs() - 0.5).clamp(0.0, 0.5) * 2.0;
        let rc = rc + near * low * side * (0.34 * (10.0 * th + 0.7 * (2.0 * th).sin()).cos() + 0.12 * (5.0 * th).cos()); // skirt folds
        let rc = rc - near * 0.22 * (1.0 - (z - 10.8).abs() / 0.28).clamp(0.0, 1.0); // waist seam
        // back vent
        let rc = rc - near * 0.4 * (1.0 - (th.abs() - PI).abs() / 0.06).clamp(0.0, 1.0) * ((10.6 - z) / 0.5).clamp(0.0, 1.0);
        // lapped front edge, from the V down to the skirt opening
        let rc = rc
            + near
                * 0.2
                * step(0.1 - (th - 0.06).abs(), 0.06)
                * ((15.0 - z) / 0.5).clamp(0.0, 1.0)
                * ((z - 9.0) / 0.4).clamp(0.0, 1.0);
        // lapels: a raised flap either side of the sunken V
        let e = lapel_edge(z);
        let up = ((z - 14.9) / 0.5).clamp(0.0, 1.0) * ((20.7 - z) / 0.3).clamp(0.0, 1.0);
        let notch = if (z - 18.7).abs() < 0.22 { 0.25 } else { 0.0 };
        let wide = interp(z, &[15.0, 18.5, 20.5], &[0.12, 0.5, 0.45]) - notch;
        let a = th.abs();
        let rc =
            rc + near * up * (self.cfg.pick(0.42, 0.3) * step(a - e, 0.07) * step(e + wide - a, 0.07) - 0.3 * step(e - a, 0.07));
        let hem = hem_z(th);
        let braid = (1.3 - (z - hem - 0.45).abs() / 0.35).clamp(0.0, 1.0);
        let rc = rc + self.cfg.pick(0.2, 0.1) * braid * near * ((12.0 - z) / 2.0).clamp(0.0, 1.0);
        let hem = hem + (9.4 - hem) * ((rc - self.cfg.pick(1.25, 1.9) - r) / 0.8).clamp(0.0, 1.0); // hollow under the skirt
        smax(0.82 * (r - rc), (0.6 * (hem + H - p[2])).max(p[2] - H - COAT[COAT.len() - 1][0]), 0.22)
    }
}

fn on_coat(f: &Field, deg: f64, z: f64) -> Result<(V3, V3)> {
    let a = deg.to_radians();
    let q = f.surface_point(at(CX.at(z), CY.at(z), z), v(a.sin(), -a.cos(), 0.0), 7.5).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

/// Local frame on a surface: x across, -y outward, z up.
fn facing(q: V3, n: V3) -> Local {
    let n = n.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    Local { c: q, r: M3([(-n).cross(UP), -n, UP]), s: 1.0 }
}

fn clothes(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(Coat::new(cfg), 0.1);
    let fat = cfg.pick(0.0, 0.1);
    // two rows of buttons
    for z in [10.0, 11.9, 13.4, 14.9] {
        for a in [-19.0, 24.0] {
            let (q, n) = on_coat(f, a, z)?;
            f.add(Ellipsoid(q + n * 0.05, v(0.46 + fat, 0.46 + fat, 0.32 + fat), place::frame(n, UP)), 0.04);
        }
    }
    // pocket flaps, each with three buttons
    for a in [-74.0, 74.0] {
        let (q, n) = on_coat(f, a, 9.2)?;
        let l = facing(q, n);
        f.add(l.cuboid(v(0.0, 0.05, 0.0), v(1.35, 0.42, 0.62), 0.2, M3::ID), 0.06);
        if !cfg.fdm {
            for x in [-0.85, 0.0, 0.85] {
                f.add(l.sphere(v(x, -0.36, -0.2), 0.24), 0.04);
            }
        }
    }
    for a in [168.0, -168.0] {
        // buttons over the back vent
        let (q, _n) = on_coat(f, a, 11.3)?;
        f.add(Sphere(q, 0.42 + fat), 0.05);
    }
    sash(cfg, f)?;
    // neckcloth
    for (z, r, t) in [(21.2, 1.6, 0.6), (21.9, 1.45, 0.52)] {
        f.add(Ring(f_b(0.0, 1.05, z), v(0.0, -0.15, 1.0).unit(), r, t), 0.1);
    }
    let (q, _n) = on_coat(f, 0.0, 19.9)?;
    f.add(Ellipsoid(q + UP * 0.4, v(0.75, 0.6, 0.6), M3::ID), 0.1);
    for sx in [-1.0, 1.0] {
        f.add(Union(vec![Box::new(Cone(q + UP * 0.3, q + v(sx * 0.55, -0.12, -1.5), 0.42, 0.55))], 0.1), 0.08);
    }
    // epaulettes: a pad with a bullion fringe
    for sx in [-1.0, 1.0] {
        let e = Local { c: f_b(sx * 3.75, 1.35, 20.75), r: rot(0.0, sx * 17.0, 0.0), s: 1.0 };
        f.add(e.ball(v(0.0, 0.0, 0.0), v(1.55, 1.35, cfg.pick(0.5, 0.65))), 0.08);
        let nn = cfg.choose(11, 6);
        for a in linspace(-1.75, 1.75, nn) {
            let o = v(sx * a.cos() * 1.5, a.sin() * 1.35, 0.0);
            f.add(e.cone(o, o * 1.18 - v(0.0, 0.0, 1.05), cfg.pick(0.32, 0.52), cfg.pick(0.32, 0.52)), 0.05);
        }
    }
    Ok(())
}

fn sash(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let fat = cfg.pick(0.0, 0.1);
    let mut p: Vec<V3> = Vec::new();
    for a in linspace(0.0, 360.0, 61) {
        let (q, n) = on_coat(f, a, 11.3 + 0.35 * (a - 60.0).to_radians().cos())?;
        p.push(q + n * 0.12);
    }
    for (i, dz) in [-0.72, -0.25, 0.25, 0.72].into_iter().enumerate() {
        f.add(
            Tube::new(
                &p.iter()
                    .copied()
                    .enumerate()
                    .map(|(j, q)| q + UP * (dz + 0.12 * ((6.0 * j as f64).to_radians() * 3.0 + 2.0 * i as f64).sin()))
                    .collect::<Vec<_>>(),
                &vec![0.4 + fat; 61],
                false,
            ),
            0.05,
        );
    }
    let (q, n) = on_coat(f, -52.0, 11.0)?; // knot and two hanging ends on his right hip
    f.add(Ellipsoid(q + n * 0.25, v(0.85, 0.85, 0.75), M3::ID), 0.1);
    let t = UP.cross(n).unit();
    for (sg, ln) in [(-1.0, 4.0), (1.0, 3.1)] {
        let ee = vec![
            q + n * 0.3,
            q + n * 0.85 + t * sg * 0.45 - UP * 1.2,
            q + n * 1.0 + t * sg * 0.75 - UP * ln * 0.7,
            q + n * 1.15 + t * sg * 0.8 - UP * ln,
        ];
        for o in [-0.3, 0.3] {
            f.add(
                Tube::new(
                    &undead::spline(
                        &ee.iter().copied().enumerate().map(|(k, e)| e + t * o * (0.5 + 0.35 * k as f64)).collect::<Vec<_>>(),
                        5,
                    ),
                    &linspace(0.4, cfg.pick(0.42, 0.55), 16).collect::<Vec<_>>(),
                    false,
                ),
                0.08,
            );
        }
    }
    sword(cfg, f)?;
    Ok(())
}

/// Short sword through the sash on his left: scabbard with locket and chape, knuckle bow, ribbed grip.
fn sword(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let (q, n) = on_coat(f, 88.0, 10.7)?;
    let d = v(0.12, 0.62, -0.72).unit();
    let c = q + n * 0.35;
    let s = d.cross(n).unit();
    let l = Local { c, r: M3([s.cross(d), s, d]), s: 1.0 };
    let w = cfg.pick(0.42, 0.56);
    f.add(l.cuboid(v(0.0, 0.0, 3.0), v(w, 0.72, 4.0), 0.3, M3::ID), 0.06);
    f.add(l.cuboid(v(0.0, 0.0, -0.75), v(w + 0.12, 0.85, 0.5), 0.2, M3::ID), 0.04); // locket
    f.add(l.cuboid(v(0.0, 0.0, 6.5), v(w + 0.12, 0.85, 0.6), 0.3, M3::ID), 0.04); // chape
    f.add(l.sphere(v(0.0, 0.0, 7.25), 0.5), 0.08);
    f.add(l.cone(v(0.0, -1.25, -1.5), v(0.0, 1.25, -1.5), cfg.pick(0.34, 0.52), cfg.pick(0.34, 0.52)), 0.05); // guard
    f.add(l.cone(v(0.0, 0.0, -1.5), v(0.0, 0.0, -4.0), cfg.pick(0.42, 0.55), cfg.pick(0.42, 0.55)), 0.05);
    for z in (if !cfg.fdm { vec![-2.1, -2.7, -3.3] } else { vec![] }).into_iter() {
        f.add(Ring(l.p(v(0.0, 0.0, z)), d.unit(), 0.36, 0.17), 0.03);
    }
    f.add(l.sphere(v(0.0, 0.0, -4.25), 0.66), 0.06);
    f.add(
        Tube::new(
            &undead::spline(
                &[l.p(v(0.0, -1.25, -1.5)), l.p(v(0.0, -1.45, -2.6)), l.p(v(0.0, -1.1, -3.8)), l.p(v(0.0, -0.2, -4.3))],
                5,
            ),
            &vec![cfg.pick(0.31, 0.52); 16],
            false,
        ),
        0.05,
    );
    Ok(())
}

fn arms(cfg: &Cfg, f: &mut Field) {
    for (sx, s, hand, pole) in
        [(-1.0, f_b(-3.6, 1.1, 19.2), BAR_HAND, v(-1.0, 0.2, -0.6)), (1.0, f_b(3.6, 1.1, 19.2), LIST_HAND, v(0.5, 0.6, -1.0))]
    {
        let (ee, w) = place::two_bone(s, hand, 5.0, 4.9, pole);
        let (d, e) = ((w - ee).unit(), (ee - s).unit());
        let wr = w - d * 1.0;
        f.add(
            Union(
                vec![Box::new(Sphere(s, 1.95)), Box::new(Cone(s, ee, 1.85, 1.4)), Box::new(Cone(ee, wr - d * 0.6, 1.4, 1.2))],
                0.5,
            ),
            0.45,
        );
        let inn = ((s - ee).unit() + d).unit();
        let u = d.cross(inn).unit();
        for (t, r) in [(0.75, 0.24), (1.6, 0.2)] {
            // creases in the crook of the elbow
            for ax in [d, -e] {
                let m = (inn - ax * inn.dot(ax)).unit();
                f.sub(
                    Tube::new(
                        &linspace(-1.1, 1.1, 9).map(|a| ee + ax * t + (m * a.cos() + u * a.sin()) * 1.46).collect::<Vec<_>>(),
                        &linspace(-1.0, 1.0, 9).map(|q| interp(q, &[-1.0, 0.0, 1.0], &[0.08, r, 0.08])).collect::<Vec<_>>(),
                        false,
                    ),
                    0.18,
                );
            }
        }
        let c0 = ee + d * 1.7;
        f.add(sculpt::disc(c0, wr - d * 0.45, 1.72, 1.98, 0.2), 0.05); // turned-back cuff
        if !cfg.fdm {
            f.sub(sculpt::disc(wr - d * 0.62, wr + d * 0.3, 1.35, 1.45, 0.1), 0.1);
        }
        f.add(Ring(c0 + d * 0.1, d.unit(), 1.62, cfg.pick(0.26, 0.34)), 0.05); // braid
        let vv = (d.cross(UP) * -sx + UP * 0.2).unit();
        for t in [0.55, 1.2] {
            let q = c0 + d * t + vv * (1.7 + 0.14 * t);
            f.add(Sphere(q, 0.36 + cfg.pick(0.0, 0.12)), 0.04);
        }
        f.add(Cone(wr - d * 1.2, hand - d * 0.5, 0.95, 0.72), 0.08);
        let aa = linspace(0.0, 2.0 * PI, 41).collect::<Vec<_>>(); // shirt ruffle
        let (uu, vv2, _) = frame(d, UP);
        f.add(
            Tube::new(
                &aa.iter()
                    .copied()
                    .map(|a| {
                        wr - d * (0.28 + 0.06 * (8.0 * a).sin())
                            + (uu * a.cos() + vv2 * a.sin()) * (1.02 + 0.08 * (8.0 * a).cos())
                    })
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.34, 0.5); 41],
                false,
            ),
            0.06,
        );
        if sx < 0.0 {
            f.apply_ops(&human::grip_ops(
                cfg,
                hand,
                BAR_D,
                (wr - hand - BAR_D * (wr - hand).dot(BAR_D)).unit(),
                cfg.r_haft(0.5),
                1.15,
                1.0,
                245.0,
                false,
            ));
        } else {
            let back = wr - hand;
            f.apply_ops(&human::grip_ops(cfg, hand, SW, (back - SW * back.dot(SW)).unit(), 0.4, 1.12, -1.0, 245.0, false));
        }
    }
}

fn crowbar(cfg: &Cfg, f: &mut Field) {
    let r = cfg.r_haft(0.5);
    let end = BAR_HAND + BAR_D * 3.0;
    f.add(Cone(TIP, end, r, r), 0.05);
    let vv = (UP - BAR_D * UP.dot(BAR_D)).unit();
    let s = BAR_D.cross(vv);
    // hooked claw at the top, split at its tip
    let q = undead::spline(&[end, end + BAR_D * 0.9 - vv * 0.15, end + BAR_D * 1.5 - vv * 0.95, end + BAR_D * 1.0 - vv * 1.9], 6);
    f.add(Tube::new(&q, &linspace(r, cfg.pick(0.42, 0.55), q.len()).collect::<Vec<_>>(), false), 0.05);
    if !cfg.fdm {
        for sg in [-1.0, 1.0] {
            f.add(Cone(q[q.len() - 4], q[q.len() - 1] + s * sg * 0.42 - vv * 0.35, 0.42, 0.33), 0.05);
        }
    }
    // flattened toe under the lid
    f.add(
        Union(
            [-0.35, 0.35]
                .into_iter()
                .map(|o| Box::new(Cone(TIP + BAR_D * 0.6 + s * o, TIP - BAR_D * 1.1 + s * o * 1.6, 0.42, 0.42)) as Box<dyn Prim>)
                .collect::<Vec<_>>(),
            0.2,
        ),
        0.1,
    );
}

/// A long sheet pinched at the top, fluttering away from the crate.
fn cargo_list(cfg: &Cfg, f: &mut Field) {
    let h = LIST_HAND;
    let z0 = h[2] - H;
    let pp = undead::spline(
        &[(-0.1, 0.9), (0.15, 0.0), (0.95, -1.3), (1.15, -3.0), (0.85, -4.8), (1.5, -6.0), (2.0, -5.4)].map(|(a, b)| v(a, z0 + b, 0.0)),
        5,
    );
    let seg = common::arclen(&pp);
    let t = cfg.pick(0.38, 0.56);
    let mut rng = Rng::new(9);
    let stop = rng.uniforms(0.5, 1.35, 20);
    let sheet = {
        let cfg = *cfg;
        let pp = pp.clone();
        move |pt: V3| {
            let w = (pt[0] - h[0]) * SW[0] + (pt[1] - h[1]) * SW[1];
            let a = (pt[0] - h[0]) * SF[0] + (pt[1] - h[1]) * SF[1] - 0.14 * (1.4 * w + 0.5 * pt[2]).sin();
            let z = pt[2] - H;
            let (mut best, mut s, mut sg) = (99.0, 0.0, 1.0);
            for i in 0..pp.len() - 1 {
                let (p, q) = (pp[i], pp[i + 1]);
                let (da, dz) = (q[0] - p[0], q[1] - p[1]);
                let l2 = da * da + dz * dz;
                let u = (((a - p[0]) * da + (z - p[1]) * dz) / l2).clamp(0.0, 1.0);
                let d = (a - p[0] - u * da).hypot(z - p[1] - u * dz);
                let m = d < best;
                best = if m { d } else { best };
                s = if m { seg[i] + u * l2.sqrt() } else { s };
                sg = if m { (da * (z - p[1]) - dz * (a - p[0])).signum() } else { sg };
            }
            let gap = cfg.pick(0.85, 1.5);
            let row = ((s - 2.3) / gap).floor();
            let vv = s - 2.3 - (row + 0.5) * gap;
            let line = (1.5 - vv.abs() / cfg.pick(0.12, 0.24)).clamp(0.0, 1.0)
                * f64::from(row >= 0.0)
                * f64::from(s < seg[seg.len() - 1] - 0.9);
            let line = line
                * f64::from(w < stop[row.clamp(0.0, 19.0) as usize])
                * f64::from(w > -1.4)
                * f64::from((w + 0.85).abs() > 0.16); // a column of ticks, then the goods
            let cut = if sg > 0.0 { line * cfg.pick(0.2, 0.15) } else { 0.0 };
            let edge = w.abs() - 1.85 + 0.06 * (2.3 * s).sin();
            smax(best - t + cut, edge, 0.15)
        }
    };
    f.add(Func(sheet, h - v(3.2, 3.2, 7.2), h + v(3.2, 3.2, 1.8)), 0.05);
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(f_b(0.0, 1.1, 21.0), l.p(v(0.0, 0.4, -1.2)), 1.65, 1.5), 0.3);
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, true, 1.1, 0.0, true);
    f.apply_ops(&body);
    // the eyes, wide with effort, from the kit; its closed mouth is left out
    f.apply_ops(
        &det.into_iter().filter(|o| !o.cut && o.prim.bbox().0[2] > l.p(v(0.0, -2.0, -0.55))[2] - 0.05).collect::<Vec<_>>(),
    );
    for sx in [-1.0, 1.0] {
        f.add(l.ball(v(sx * 1.12, -1.6, -0.72), v(0.55, 0.5, 0.42)), 0.25); // cheeks, pulled up
        f.add(l.sphere(v(sx * 0.34, -2.42, -0.72), 0.27), 0.1);
        let q =
            undead::spline(&[l.p(v(sx * 0.28, -2.3, 0.5)), l.p(v(sx * 0.75, -2.25, 0.82)), l.p(v(sx * 1.3, -1.8, 0.5))], 5); // raised brows
        f.add(Tube::new(&q, &linspace(cfg.r_feature(0.32), cfg.r_feature(0.22), q.len()).collect::<Vec<_>>(), false), 0.06);
    }
    f.add(l.cone(v(0.0, -2.1, 0.15), v(0.0, -2.65, -0.65), 0.28, 0.42), 0.1);
    for sx in [-1.0, 1.0] {
        // bulging eyes with drilled pupils
        f.sub(l.ball(v(sx * 0.72, -2.2, 0.08), v(0.46, 0.42, 0.38)), 0.1);
        f.add(l.sphere(v(sx * 0.72, -1.82, 0.08), 0.4), 0.03);
        if !cfg.fdm {
            f.sub(l.sphere(v(sx * 0.7, -2.24, 0.1), 0.13), 0.03);
        }
    }
    // bared teeth, the corners of the mouth pulled down
    f.add(l.ball(v(0.0, -1.75, -1.72), v(1.05, 0.62, 0.78)), 0.2);
    f.sub(l.ball(v(0.0, -2.4, -1.76), v(0.85, 0.62, cfg.pick(0.46, 0.42))), 0.08);
    if !cfg.fdm {
        f.add(l.ball(v(0.0, -1.72, -1.76), v(0.85, 0.5, 0.5)), 0.03); // set teeth
        f.sub(
            Tube::new(
                &linspace(-0.75, 0.75, 9).map(|x| l.p(v(x, -2.28 + 0.42 * x * x, -1.74 - 0.1 * x * x))).collect::<Vec<_>>(),
                &vec![0.09; 9],
                false,
            ),
            0.02,
        );
        for x in [-0.42, -0.14, 0.14, 0.42] {
            f.sub(l.cone(v(x, -2.26 + 0.4 * x * x, -1.4), v(x, -2.26 + 0.4 * x * x, -2.1), 0.06, 0.06), 0.02);
        }
    }
    for sx in [-1.0, 1.0] {
        // waxed moustache, side whiskers
        let mut q = undead::spline(
            &[
                l.p(v(sx * 0.08, -2.5, -1.12)),
                l.p(v(sx * 0.62, -2.45, -1.1)),
                l.p(v(sx * 1.15, -2.2, -1.45)),
                l.p(v(sx * 1.5, -2.0, -2.0)),
            ],
            5,
        );
        f.add(Tube::new(&q, &linspace(cfg.r_feature(0.36), cfg.r_feature(0.24), q.len()).collect::<Vec<_>>(), false), 0.06);
        for i in 0..cfg.choose(4, 2) {
            q = undead::spline(
                &[
                    l.p(v(sx * 1.72, -0.45 - 0.2 * i as f64, 0.3)),
                    l.p(v(sx * 1.72, -0.6 - 0.24 * i as f64, -0.7)),
                    l.p(v(sx * 1.5, -0.85 - 0.24 * i as f64, -1.55)),
                ],
                4,
            );
            f.add(Tube::new(&q, &linspace(cfg.r_feature(0.34), cfg.r_feature(0.26), q.len()).collect::<Vec<_>>(), false), 0.08);
        }
    }
    // hair clubbed at the nape with a ribbon
    f.add(l.ball(v(0.0, 0.75, -0.35), v(1.85, 1.95, 1.7)), 0.15);
    let root = l.p(v(0.0, 2.45, -1.2));
    let q = undead::spline(&[l.p(v(0.0, 1.9, -0.7)), root, root + v(-0.4, 0.5, -1.5), root + v(-0.6, 0.5, -2.7)], 6);
    f.add(
        Tube::new(
            &q,
            &linspace(0.0, 1.0, q.len())
                .map(|t| interp(t, &[0.0, 0.3, 0.7, 1.0], &[0.8, 0.62, 0.75, rf_tip(cfg)]))
                .collect::<Vec<_>>(),
            false,
        ),
        0.1,
    );
    for dz in [0.0, -0.45] {
        f.add(Ring(root + v(-0.05, 0.12, -0.25 + dz), v(0.0, -0.4, 1.0).unit(), 0.55, cfg.pick(0.28, 0.4)), 0.05);
    }
    tricorn(cfg, st, f, l);
}

fn rf_tip(cfg: &Cfg) -> f64 {
    cfg.pick(0.36, 0.52)
}

/// A round brim of radius R folded up along three chords: every wall is the circle segment beyond its chord.
fn tricorn(cfg: &Cfg, st: &mut State, f: &mut Field, l: Local) {
    let k = Local { c: l.p(v(0.0, 0.5, 1.25)), r: l.r * rot(-13.0, 5.0, 0.0), s: HS };
    let (rr, a) = (4.55, 2.45);
    let t = cfg.pick(0.36, 0.52);
    let tilt = 17.0_f64.to_radians();
    let ang = [60.0_f64, 180.0, 300.0].into_iter().map(|q| q.to_radians()).collect::<Vec<_>>(); // outward normals of the chords, 0 is the front
    let loc = move |p: V3| V3(k.r.inv(p - k.c).0.map(|q| q / HS));
    let brim = {
        let cfg = *cfg;
        let ang = ang.clone();
        move |p: V3| {
            let V3([x, y, z]) = loc(p);
            let r = (x * x + y * y).sqrt();
            let n = ang.iter().copied().map(|q| x * q.sin() - y * q.cos()).collect::<Vec<_>>();
            let tri = n[0].max(n[1]).max(n[2]) - a;
            let droop = -0.02 * r * r;
            let mut d = smax((z - droop).abs() - t, tri.max(r - rr), 0.15);
            for (q, m) in ang.iter().copied().zip(n.iter().copied()) {
                let s = x * q.cos() + y * q.sin();
                let e = m - a;
                let h = z * tilt.cos() + e * tilt.sin() + 0.2;
                let o = e * tilt.cos() - z * tilt.sin();
                let o = o - 0.045 * s * s + 0.12; // bowed inwards at the middle
                let seg = (s * s + (h.max(0.0) + a).powi(2)).sqrt() - rr + 0.25;
                let rim = (1.4 - (seg + 0.3).abs() / 0.28).clamp(0.0, 1.0) * cfg.pick(0.14, 0.08); // braid along the edge
                d = d.min(smax(o.abs() - t - rim, seg.max(-h - 0.3), 0.18));
            }
            d * HS * 0.9
        }
    };
    f.add(Func(brim, k.c - V3::splat(6.2), k.c + V3::splat(6.2)), 0.1);
    f.add(
        Union(
            vec![
                Box::new(k.cone(v(0.0, 0.0, 0.1), v(0.0, 0.0, 0.8), 2.2, 2.05)),
                Box::new(k.ball(v(0.0, 0.0, 0.85), v(2.1, 2.15, 1.15))),
            ],
            0.4,
        ),
        0.15,
    );
    // cockade on his left front wall
    let q = ang[0];
    let n = v(q.sin(), -q.cos(), 0.0);
    let o = n * (a + 0.62) + v(0.0, 0.0, 1.35);
    let w = k.r * (n + v(0.0, 0.0, -0.3)).unit();
    let p = k.p(o);
    for i in 0..cfg.choose(9, 5) {
        let g = 2.0 * PI * i as f64 / cfg.choose(9, 5) as f64;
        let (u, vv, _) = frame(w, UP);
        f.add(Sphere(p + (u * g.cos() + vv * g.sin()) * 0.68 + w * 0.05, cfg.pick(0.36, 0.55)), 0.04);
    }
    f.add(Sphere(p + w * 0.25, 0.45), 0.04);
    st.crown = k.p(v(0.0, 0.0, 2.0))[2] - H;
}

/// Broad quay slabs in staggered rows, worn and chipped.
fn slab_ops(r_top: f64) -> Vec<Op> {
    let mut rng = Rng::new(1739);
    let (n1, n2) = (Noise2::new(1.9, 3), Noise2::new(0.7, 4));
    let (a, w) = (5.6, 4.1);
    let lev = (0..24).map(|_| -> [f64; 24] { std::array::from_fn(|_| rng.uniform(-0.09, 0.09)) }).collect::<Vec<_>>();
    let rot_ = 9.0_f64.to_radians();
    let fnfn = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        let (u, vv) = (x * rot_.cos() + y * rot_.sin(), -x * rot_.sin() + y * rot_.cos());
        let j = (vv / w).floor();
        let u = u + 0.5 * a * modulo(j, 2.0) + 0.25 * (2.1 * j).sin();
        let i = (u / a).floor();
        let (uu, vv2) = ((u - (i + 0.5) * a) / (a / 2.0), (vv - (j + 0.5) * w) / (w / 2.0));
        let q = (uu.abs().powi(8) + vv2.abs().powi(8)).powf(0.125);
        let top = FLOOR + 0.05 + lev[(i + 10.0) as usize][(j + 10.0) as usize]
            - 0.05 * q * q
            - 0.42 * ((q - 0.88) / 0.1).clamp(0.0, 1.0)
            + 0.07 * n1.at(x, y)
            + 0.04 * n2.at(x, y);
        let top = top - 0.22 * ((n1.at(x + 9.0, y) - 0.45) / 0.1).clamp(0.0, 1.0); // spalls
        let top = top.max(-0.12);
        let top = top - 0.5 * ((r - r_top + 1.0) / 0.9).clamp(0.0, 1.0).powi(2);
        (0.65 * (p[2] - H - top)).max(r - r_top - 1.0)
    };
    vec![add(Func(fnfn, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 1.0)), 0.0)]
}

/// Planked crate with battens and nails, its lid prised up toward the crowbar.
fn crate_ops(cfg: &Cfg) -> Vec<Op> {
    let fd = cfg.fdm;
    let V3([ex, ey, ez]) = CE;
    let l = *CRATE;
    let mut ops = vec![
        add(l.cuboid(v(0.0, 0.0, 0.0), v(ex, ey, ez), 0.12, M3::ID), 0.0),
        sub(l.cuboid(v(0.0, 0.0, ez), v(ex - cfg.pick(0.7, 1.05), ey - cfg.pick(0.7, 1.05), 1.5), 0.2, M3::ID), 0.05),
    ];
    if !fd {
        for z in [-1.0, 0.75] {
            // gaps between the planks
            for sg in [-1.0, 1.0] {
                ops.push(sub(l.cuboid(v(0.0, sg * ey, z), v(ex + 0.2, 0.17, 0.1), 0.05, M3::ID), 0.02));
                ops.push(sub(l.cuboid(v(sg * ex, 0.0, z), v(0.17, ey + 0.2, 0.1), 0.05, M3::ID), 0.02));
            }
        }
    }
    let bt = cfg.pick(0.3, 0.42);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            // corner battens
            ops.push(add(l.cuboid(v(sx * (ex - 0.45), sy * ey, 0.0), v(0.55, bt, ez), 0.1, M3::ID), 0.02));
            ops.push(add(l.cuboid(v(sx * ex, sy * (ey - 0.45), 0.0), v(bt, 0.55, ez), 0.1, M3::ID), 0.02));
            for z in [-ez + 0.55, ez - 0.75] {
                ops.push(add(l.sphere(v(sx * (ex - 0.45), sy * (ey + bt), z), cfg.pick(0.22, 0.36)), 0.03));
                if !fd {
                    ops.push(add(l.sphere(v(sx * (ex + bt), sy * (ey - 0.45), z), 0.22), 0.03));
                }
            }
        }
    }
    for sy in [-1.0, 1.0] {
        // diagonal braces
        let a = (2.0 * ez - 0.9).atan2(2.0 * ex - 1.9).to_degrees();
        ops.push(add(
            l.cuboid(v(0.0, sy * ey, 0.0), v((ex - 1.0).hypot(ez - 0.4), bt * 0.8, 0.42), 0.08, rot(0.0, -a, 0.0)),
            0.02,
        ));
    }
    // lid, turning on the far edge
    let r = rot(0.0, LIFT, 0.0);
    let k = Local { c: l.p(v(ex, 0.0, ez + 0.1)), r: l.r * r, s: 1.0 };
    let t = cfg.pick(0.42, 0.58);
    ops.push(add(k.cuboid(v(-ex, 0.0, t), v(ex + 0.2, ey + 0.2, t), 0.12, M3::ID), 0.0));
    if !fd {
        for y in [-0.9, 0.9] {
            ops.push(sub(k.cuboid(v(-ex, y, 2.0 * t), v(ex + 0.4, 0.09, 0.2), 0.04, M3::ID), 0.02));
        }
        let mut rng = Rng::new(2);
        for y in [-1.9, -1.3, -0.3, 0.4, 1.4, 2.0] {
            let y1 = rng.uniform(-0.15, 0.15);
            ops.push(sub(
                k.cone(
                    v(-2.0 * ex + 0.4 + rng.uniform(0.0, 1.0), y, 2.0 * t + 0.02),
                    v(-0.5 - rng.uniform(0.0, 1.0), y + y1, 2.0 * t + 0.02),
                    0.08,
                    0.08,
                ),
                0.03,
            ));
        }
    }
    for x in [-2.0 * ex + 0.75, -0.7] {
        // cross battens with nails
        ops.push(add(k.cuboid(v(x, 0.0, 2.0 * t + 0.12), v(0.52, ey + 0.1, 0.34), 0.1, M3::ID), 0.02));
        for y in [-1.8, 0.0, 1.8] {
            ops.push(add(k.sphere(v(x, y, 2.0 * t + 0.42), cfg.pick(0.23, 0.36)), 0.03));
        }
    }
    if !fd {
        // nails drawn out of the wood
        for y in [-1.75, 1.75] {
            ops.push(add(k.cone(v(-2.0 * ex + 0.1, y, 0.1), v(-2.0 * ex + 0.1, y, -0.75), 0.31, 0.31), 0.03));
        }
    }
    // what is inside: a heap of wet body and an eye at the gap
    ops.push(add(l.ball(v(-0.3, -0.1, ez - 0.5), v(2.0, 1.75, 1.6)), 0.1));
    let e = l.p(v(-0.85, -ey + 0.35, ez + 0.5));
    let n = l.r * v(-0.25, -1.0, 0.15).unit();
    ops.push(add(Sphere(e, 0.98), 0.1));
    ops.push(add(Sphere(e + n * 0.42, 0.74), 0.03));
    if !fd {
        ops.push(sub(Ellipsoid(e + n * 1.2, v(0.3, 0.3, 0.13), M3::ID), 0.04));
    }
    ops
}

fn tentacle_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let mut rng = Rng::new(17);
    let tentacle = |rng: &mut Rng, ops: &mut Vec<Op>, q: &[V3], r0: f64, r1: f64, inner: &dyn Fn(usize) -> V3, first: f64| {
        let n = q.len();
        let rs = linspace(0.0, 1.0, n).map(|t| r0 + (r1 - r0) * t.powf(0.9)).collect::<Vec<_>>();
        ops.push(add(Tube::new(q, &rs, false), 0.12));
        let ln = common::arclen(q);
        let mut s = first;
        while s < ln[ln.len() - 1] - 0.3 {
            let i = ln.partition_point(|&a| a < s).min(n - 2);
            let i = i.max(1);
            let d = (q[i + 1] - q[i - 1]).unit();
            let vv = inner(i);
            let vv = (vv - d * vv.dot(d)).unit();
            let u = d.cross(vv);
            let b = (0.42 * rs[i]).max(cfg.pick(0.2, 0.36));
            for sg in (if !cfg.fdm { vec![-1.0, 1.0] } else { vec![0.0] }).into_iter() {
                let o = (vv + u * 0.55 * sg).unit();
                let c = q[i] + o * rs[i] * 0.95;
                ops.push(add(Sphere(c, b), 0.05));
                if !cfg.fdm && b > 0.26 {
                    ops.push(sub(Sphere(c + o * b * 1.0, b * 0.5), 0.03));
                }
            }
            s += b * 2.3;
        }
        for i in (2..n - 2).step_by(5) {
            // warts on the outside
            if !cfg.fdm {
                let d = (q[i + 1] - q[i - 1]).unit();
                let vv = inner(i);
                let w = (-(vv - d * vv.dot(d)).unit() + rng.normal3(0.0, 1.0) * 0.35).unit();
                ops.push(add(Sphere(q[i] + w * rs[i] * 0.9, 0.24), 0.08));
            }
        }
    };
    // wound round the crowbar
    let a = BAR_D.cross(UP).unit();
    let b = BAR_D.cross(a);
    let r = cfg.r_haft(0.5);
    let tt = linspace(0.0, 1.0, 34).collect::<Vec<_>>();
    let mut h: Vec<V3> = Vec::new();
    for t in tt.iter().copied() {
        let g = 2.2 + 2.0 * PI * 2.2 * t;
        let off = r + 0.8 - 0.3 * t;
        h.push(TIP + BAR_D * (1.0 + 3.7 * t) + (a * g.cos() + b * g.sin()) * off);
    }
    let d = (h[h.len() - 1] - h[h.len() - 3]).unit();
    let out = (h[h.len() - 1] - (TIP + BAR_D * 4.7)).unit();
    let q = {
        let mut all: Vec<V3> = undead::spline(
            &[CRATE.p(v(-0.9, 0.3, CE[2] - 0.2)), (CRATE.p(v(-0.9, 0.3, CE[2] - 0.2)) + h[0]) / 2.0 + UP * 0.15, h[0]],
            5,
        )[..undead::spline(
            &[CRATE.p(v(-0.9, 0.3, CE[2] - 0.2)), (CRATE.p(v(-0.9, 0.3, CE[2] - 0.2)) + h[0]) / 2.0 + UP * 0.15, h[0]],
            5,
        )
        .len()
            - 1]
            .to_vec();
        let end = h[h.len() - 1];
        all.extend(h);
        all.extend(vec![end + d * 0.7 + out * 0.3, end + d * 1.2 + out * 0.95 + BAR_D * 0.3]);
        all
    };
    tentacle(&mut rng, &mut ops, &q, 0.95, cfg.pick(0.45, 0.55), &|i: usize| TIP + BAR_D * (q[i] - TIP).dot(BAR_D) - q[i], 1.4);
    // feeling its way out over the front edge and up
    let p = |x: f64, y: f64, z: f64| CRATE.p(v(x, y, z));
    let V3([ex, ey, ez]) = CE;
    let cc = undead::spline(
        &[
            p(-2.0, -1.2, ez - 0.3),
            p(-2.55, -ey + 0.1, ez + 0.75),
            p(-2.9, -ey - 1.15, ez + 0.9),
            p(-3.35, -ey - 1.35, ez + 2.6),
            p(-3.0, -ey - 0.7, ez + 4.4),
            p(-3.6, -ey - 0.45, ez + 5.9),
            p(-4.7, -ey - 0.75, ez + 6.0),
            p(-4.9, -ey - 1.0, ez + 5.0),
            p(-4.2, -ey - 1.0, ez + 4.75),
        ],
        7,
    );
    tentacle(&mut rng, &mut ops, &cc, 0.95, cfg.pick(0.38, 0.52), &|i: usize| l_in(&cc, i), 2.6);
    // and one down the outside, holding on
    let gg = undead::spline(
        &[
            p(-1.6, 0.9, ez - 0.2),
            p(-ex + 0.1, 1.2, ez + 0.6),
            p(-ex - 0.75, 1.3, ez - 0.2),
            p(-ex - 0.75, 1.0, ez - 2.2),
            p(-ex - 0.8, 0.2, ez - 3.6),
            p(-ex - 0.8, -0.8, ez - 3.3),
        ],
        6,
    );
    tentacle(&mut rng, &mut ops, &gg, 0.82, cfg.pick(0.42, 0.55), &|_: usize| CRATE.r * v(-0.4, 0.2, 1.0), 99.0);
    ops
}

/// Toward the side the curl closes on: suckers face him and end up inside the coil.
fn l_in(c: &[V3], i: usize) -> V3 {
    let m = (c[c.len() - 1] + c[c.len() - 9]) * 0.5;
    m - c[i] + v(-1.5, 1.0, 0.0) * f64::from((i as f64) < c.len() as f64 * 0.6)
}

fn barrel_ops(cfg: &Cfg) -> Vec<Op> {
    let c = at(BARREL.0, BARREL.1, 0.0);
    let h: f64 = 6.3;
    let prof = Pchip::new(vec![0.0, h / 2.0, h], vec![1.95, 2.4, 1.95]);
    let n = cfg.choose(14, 9) as f64;
    let body = {
        let cfg = *cfg;
        let prof = prof.clone();
        move |p: V3| {
            let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - H);
            let (r, th) = (x.hypot(y), y.atan2(x));
            let saw = (modulo(th * n / (2.0 * PI), 1.0) - 0.5).abs() * 2.0;
            let rr = prof.at(z.clamp(0.0, h)) - 0.16 * ((saw - 0.8) / 0.2).clamp(0.0, 1.0);
            let top = h - 0.55 * ((cfg.pick(1.5, 1.2) - r) / 0.12 + 0.5).clamp(0.0, 1.0); // head set below the chime
            let top = top
                - (if (modulo(x + 0.45, 0.95) - 0.47).abs() < 0.09 { 0.14 } else { 0.0 })
                    * f64::from(r < 1.4)
                    * f64::from(!cfg.fdm);
            ((r - rr) * 0.95).max(((z - top) * 0.8).max(-0.3 - z))
        }
    };
    let mut ops = vec![add(Func(body, c - v(2.6, 2.6, 0.3), c + v(2.6, 2.6, h + 0.2)), 0.0)];
    for z in [0.75, 1.9, h - 1.9, h - 0.75] {
        for dz in [-0.2, 0.2] {
            ops.push(add(Ring(c + UP * (z + dz), UP, prof.at(z) - 0.02, cfg.pick(0.24, 0.32)), 0.04));
        }
    }
    // wax stamp with its ribbon on the belly, and a second on the head
    let g = (-118.0_f64).to_radians();
    let nn = v(g.cos(), g.sin(), 0.0);
    let q = c + nn * 2.4 + UP * (h / 2.0 + 0.05);
    let t = UP.cross(nn);
    for sg in [-1.0, 1.0] {
        ops.push(add(
            Cone(q - nn * 0.12, q + t * sg * 0.55 - UP * 1.5 - nn * 0.15, cfg.pick(0.34, 0.5), cfg.pick(0.34, 0.5)),
            0.05,
        ));
    }
    for (o, m) in [(q, nn), (c + UP * (h - 0.55), UP)] {
        ops.push(add(sculpt::disc(o - m * 0.3, o + m * 0.3, 0.95, 0.95, 0.1), 0.08));
        ops.push(add(Ring(o + m * 0.28, m.unit(), 0.72, cfg.pick(0.2, 0.32)), 0.04));
        ops.push(add(Sphere(o + m * 0.22, 0.32), 0.05));
    }
    ops
}

/// Iron mooring ring lying on the slabs, its staple let into the stone, with a turn of cut rope.
fn ring_ops(cfg: &Cfg) -> Vec<Op> {
    let c = at(-7.0, -5.6, FLOOR + 0.3);
    let r = cfg.pick(0.4, 0.52);
    let mut ops = vec![add(sculpt::disc(c - UP * 0.4, c + UP * 0.12, 1.25, 1.25, 0.1), 0.05)];
    let k = c + v(0.0, 0.0, 0.55);
    ops.push(add(
        Tube::new(
            &[k + v(-0.7, 0.0, -0.6), k + v(-0.5, 0.0, 0.35), k + v(0.5, 0.0, 0.35), k + v(0.7, 0.0, -0.6)],
            &(if !cfg.fdm { vec![0.38, 0.4, 0.4, 0.38] } else { vec![0.52; 4] }),
            false,
        ),
        0.05,
    ));
    ops.push(add(Ring(c + v(0.0, -1.35, 0.35), v(0.0, 0.2, 1.0).unit(), 1.4, r), 0.04));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let _seed = 1739;
    let mut st = State::default();
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 31.0), cfg.vox(0.115));
    legs(cfg, &mut f);
    clothes(cfg, &mut f)?;
    arms(cfg, &mut f);
    head(cfg, &mut st, &mut f);
    crowbar(cfg, &mut f);
    cargo_list(cfg, &mut f);
    f.map(|p, d| d.max(H - 0.6 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - r + 0.1));
    f.fill_voids();
    let m = f.to_solid()?;
    let mut g = Field::from_ops(
        &{
            let mut all: Vec<Op> = slab_ops(r_top);
            all.extend(crate_ops(cfg));
            all.extend(tentacle_ops(cfg));
            all.extend(barrel_ops(cfg));
            all.extend(ring_ops(cfg));
            all
        },
        cfg.vox(0.115),
        0.6,
    );
    g.map(|p, d| {
        let rim = (p[0].powi(2) + p[1].powi(2)).sqrt() - (if p[2] < H + 1.0 { r_top - 0.1 } else { r - 0.1 });
        d.max(H - 0.6 - p[2]).max(rim)
    });
    g.fill_voids();
    let out = bevel_base(DIAM, cfg).union(&g.to_solid()?).union(&m);
    let out = largest(out);
    figure(out, &[("crown", st.crown)])
}
