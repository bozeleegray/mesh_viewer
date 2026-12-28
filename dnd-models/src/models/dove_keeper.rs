//! Dove Keeper (#1751), Medium NPC, 25 mm base: an old man of the desert town letting a message dove go.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::figure;
use crate::kits::folk;
use crate::kits::human;
use crate::kits::human::Swept;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::townsfolk;
use crate::kits::undead;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::smax;
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
const SAND: f64 = 0.4;
/// where he stands
const X0: f64 = -1.6;
/// where he stands
const Y0: f64 = 0.6;
const HS: f64 = 1.0;
const HEAD_C: V3 = v(-1.7000000000000002, -0.30000000000000004, 27.8);
const HEAD_R: M3 = M3([
    v(0.9135454576426009, -0.4067366430758002, 0.0),
    v(0.39287742804503417, 0.8824171510260543, -0.25881904510252074),
    v(0.10527118956908342, 0.23644296300480327, 0.9659258262890683),
]);
fn robe(cfg: &Cfg) -> Swept {
    Swept::new(
        &vec![
            [1.0, 4.1, 3.7, X0, Y0 + 0.2],
            [5.0, 3.6, 3.15, X0, Y0 + 0.2],
            [10.0, 3.0, 2.5, X0, Y0 + 0.15],
            [13.5, 2.6, 2.1, X0, Y0],
            [17.5, 2.85, 2.05, X0, Y0 - 0.1],
            [20.2, 2.75, 1.75, X0, Y0 - 0.1],
            [21.6, 1.7, 1.4, X0, Y0 - 0.2],
            [22.8, 1.05, 1.05, X0, Y0 - 0.4],
        ],
        Box::new(townsfolk::ragged(cfg, 1.5, 5, 0.35, 7.0, &[])),
        Box::new(move |th: f64, z: f64| {
            ((12.5 - z) / 8.0).clamp(0.0, 1.0)
                * (0.34 * (9.0 * th + 0.8 * (2.0 * th).sin()).cos() + 0.15 * (4.0 * th + 1.0).cos())
        }),
        None,
        0.8,
        0.0,
        0.9,
    )
}
fn coat(cfg: &Cfg) -> Swept {
    Swept::new(
        &vec![
            [4.2, 4.6, 4.2, X0, Y0 + 0.45],
            [8.0, 4.1, 3.6, X0, Y0 + 0.4],
            [13.0, 3.45, 2.8, X0, Y0 + 0.25],
            [17.5, 3.4, 2.5, X0, Y0],
            [20.2, 3.15, 2.1, X0, Y0 - 0.05],
            [21.6, 2.0, 1.65, X0, Y0 - 0.15],
            [22.5, 1.4, 1.35, X0, Y0 - 0.3],
        ],
        Box::new(townsfolk::ragged(cfg, 4.9, 12, 0.45, 8.0, &[(2.6, 0.18, 1.3), (-2.0, 0.16, 1.0)])),
        Box::new(move |th: f64, z: f64| {
            ((19.0 - z) / 12.0).clamp(0.0, 1.0)
                * (0.36 * (8.0 * th + 0.7 * (3.0 * th).sin() + 0.5).cos() + 0.14 * (3.0 * th).cos())
        }),
        Some(Box::new(move |z: f64| 0.42 + 0.35 * ((21.5 - z) / 14.0).clamp(0.0, 1.0))),
        1.7,
        0.0,
        0.9,
    )
}
const HANDS: Pair<(V3, V3, V3)> = Pair([
    (v(-5.9, -4.3, 26.8), v(-0.34631405502979623, -0.8410484193580766, 0.4155768660357555), v(0.1, 0.35, 1.0)),
    (v(4.9, -5.3, 23.8), v(0.43967877187142834, -0.8305043468682535, 0.34197237812222203), v(-0.15, 0.3, 1.0)),
]);
static WL: LazyLock<Local> = LazyLock::new(|| Local { c: folk::at(5.4, 5.0, SAND - 0.4), r: rot(0.0, 0.0, 12.0), s: 1.0 });
const WX: f64 = 4.2;
const WY: f64 = 1.8;
const HOLES: ((f64, f64), (f64, f64), (f64, f64)) = ((-1.75, 5.2), (1.75, 5.2), (0.0, 1.7));
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
}

/// Dove in the frame L (faces -y, stands on z = 0), about 5 mm long at scale 1; `turn` turns the head.
fn dove(cfg: &Cfg, f: &mut Field, l: Local, turn: f64, legs: bool, tail: bool) {
    let fd = cfg.fdm;
    let b = Union(
        vec![
            Box::new(l.ell(v(0.0, 0.1, 1.75), v(1.12, 1.75, 1.08), rot(-20.0, 0.0, 0.0))),
            Box::new(l.ball(v(0.0, -0.85, 2.05), v(0.98, 0.95, 1.05))),
            Box::new(l.cone(v(0.0, -1.0, 2.4), v(0.0, -1.25, 3.45), 0.78, 0.58)),
        ],
        0.45 * l.s,
    );
    f.add(b, 0.05);
    let n = Local { c: l.p(v(0.0, -1.3, 3.6)), r: l.r * rot(0.0, 0.0, turn), s: l.s };
    f.add(n.sphere(v(0.0, 0.0, 0.0), 0.72), 0.15);
    f.add(n.cone(v(0.0, -0.5, -0.05), v(0.0, cfg.pick(-1.2, -0.9), -0.25), cfg.pick(0.34, 0.56), cfg.pick(0.24, 0.5)), 0.08);
    if !fd {
        for sx in [-1.0, 1.0] {
            f.sub(n.sphere(v(sx * 0.72, -0.2, 0.1), 0.24), 0.02);
            f.add(n.sphere(v(sx * 0.62, -0.2, 0.1), 0.16), 0.0);
        }
    }
    if tail {
        for x in [-0.38, 0.0, 0.38] {
            f.add(
                Cuboid(
                    l.p(v(x * 1.35, 2.25, 0.95 + 0.1 * f64::from(x == 0.0))),
                    v(0.42, 1.35, cfg.pick(0.33, 0.56)) * l.s,
                    0.25 * l.s,
                    l.r * rot(-22.0, 0.0, -22.0 * x),
                ),
                0.08,
            );
        }
    }
    for sx in (if tail { vec![-1.0, 1.0] } else { vec![] }).into_iter() {
        // folded wings, tips crossed over the tail
        let rr = rot(-20.0, 0.0, 0.0) * rot(0.0, 0.0, sx * 14.0);
        f.add(l.ell(v(sx * 0.85, 0.45, 1.85), v(0.5, 1.75, 0.85), rr), 0.06);
        if !fd {
            for i in 0..3 {
                // feather edges
                f.sub(
                    Tube::new(
                        &[
                            l.p(v(sx * (1.38 - 0.06 * i as f64), -0.35 + 0.5 * i as f64, 2.35 - 0.3 * i as f64)),
                            l.p(v(sx * (1.3 - 0.1 * i as f64), 0.55 + 0.4 * i as f64, 1.75 - 0.22 * i as f64)),
                            l.p(v(sx * 0.9, 1.6 + 0.2 * i as f64, 1.35 - 0.1 * i as f64)),
                        ],
                        &vec![0.13; 3],
                        false,
                    ),
                    0.05,
                );
            }
        }
    }
    if legs {
        for sx in [-1.0, 1.0] {
            let r = cfg.pick(0.34, 0.52);
            f.add(l.cone(v(sx * 0.5, -0.2, 1.1), v(sx * 0.55, -0.35, 0.1), r / l.s, r / l.s), 0.12);
            f.add(l.cone(v(sx * 0.55, -0.35, 0.12), v(sx * 0.62, -0.95, 0.1), r / l.s, r / l.s), 0.08);
        }
    }
}

/// Spread wing: the arm, and feathers fanned in the plane of the arm and the direction backward.
fn wing(cfg: &Cfg, f: &mut Field, l: Local, sx: f64) {
    let s = l.s;
    let t = cfg.pick(0.34, 0.56);
    let a = (l.r * v(sx * 0.62, -0.18, 0.76)).unit();
    let b = l.r * v(0.0, 1.0, 0.0);
    let b = (b - a * a.dot(b)).unit();
    let n = a.cross(b).unit();
    let ss = l.p(v(sx * 0.6, -0.55, 2.35));
    let ww = ss + a * 2.6 * s - b * 0.25 * s;
    let k = cfg.choose(1, 0) as f64;
    let mut fe = [(0.12, 96.0, 2.5), (0.42, 90.0, 2.7), (0.72, 82.0, 2.9)]
        .into_iter()
        .map(|(u, ph, ln)| (ss + (ww - ss) * u, ph, ln))
        .collect::<Vec<_>>();
    fe.extend(
        [(70.0, 3.2), (54.0, 3.6), (38.0, 4.0), (22.0, 4.3), (6.0, 4.2)].into_iter().map(|(ph, ln): (f64, f64)| (ww, ph, ln)),
    );
    for (i, (p, ph, ln)) in fe.iter().copied().enumerate() {
        let q = ph.to_radians();
        let d = a * q.cos() + b * q.sin();
        let off = n * 0.1 * (i % 2) as f64 * k;
        let w = cfg.pick(0.56, 0.68) * s;
        f.add(Cuboid(p + d * ln * s / 2.0 + off, v(w, ln * s / 2.0, t), 0.28, M3([d.cross(n), d, n])), 0.04);
        if k != 0.0 {
            // shaft
            for sd in [-1.0, 1.0] {
                f.sub(
                    Tube::new(
                        &[p + d * ln * s * 0.45 + n * sd * (t + 0.03) + off, p + d * ln * s * 0.9 + n * sd * (t + 0.03) + off],
                        &[0.09, 0.09],
                        false,
                    ),
                    0.03,
                );
            }
        }
    }
    let r = cfg.pick(0.62, 0.72) * s;
    f.add(
        Tube::new(
            &undead::spline(
                &[l.p(v(sx * 0.3, -0.35, 2.0)), ss, ss + (ww - ss) * 0.5 - b * 0.12, ww, ww + a * 1.5 * s + b * 0.2 * s],
                4,
            ),
            &linspace(r * 1.25, r * 0.65, 17).collect::<Vec<_>>(),
            false,
        ),
        0.12,
    );
}

/// The dove that has just left: climbing, tail spread, still touching the fingers with its feet and tail.
fn flying_dove(cfg: &Cfg, f: &mut Field) {
    let (p, d, _) = HANDS[-1.0];
    let tip = p + d * 1.35 + UP * 0.25;
    let l = Local { c: tip + v(0.15, -0.25, 0.2), r: rot(0.0, 0.0, 14.0) * rot(-36.0, 0.0, 0.0), s: 1.0 };
    dove(cfg, f, l, -14.0, false, false);
    for a in cfg.choose(vec![-34.0, -17.0, 0.0, 17.0, 34.0], vec![-26.0, 0.0, 26.0]).into_iter() {
        // fanned tail
        let rr = l.r * rot(-6.0, 0.0, 0.0) * rot(0.0, 0.0, a);
        f.add(
            Cuboid(l.p(v(0.0, 1.0, 1.3)) + rr * v(0.0, 1.55, 0.0), v(cfg.pick(0.5, 0.75), 1.6, cfg.pick(0.34, 0.56)), 0.28, rr),
            0.05,
        );
    }
    for sx in [-1.0, 1.0] {
        wing(cfg, f, l, sx);
        let r = cfg.pick(0.42, 0.58);
        let foot = p + d * (if sx < 0.0 { 1.15 } else { 0.7 }) + d.cross(UP).unit() * -sx * 0.42 + UP * 0.12;
        f.add(Tube::new(&[l.p(v(sx * 0.5, 0.1, 1.2)), foot], &[r * 1.2, r], false), 0.15);
        if sx > 0.0 {
            // message tube on the leg
            let c = (l.p(v(0.5, 0.1, 0.95)) + foot) / 2.0 + l.r * v(0.3, -0.35, 0.0);
            f.add(Cone(c - UP * 0.5, c + UP * 0.45, cfg.pick(0.55, 0.72), cfg.pick(0.55, 0.72)), 0.04);
        }
    }
}

fn arms(cfg: &Cfg, f: &mut Field) {
    for (sx, (p, d, pn)) in HANDS.0.into_iter().zip([-1.0, 1.0]).map(|(a, s)| (s, a)) {
        let s = folk::at(X0 + sx * 2.55, Y0 - 0.1, 19.9);
        let (e, w) = place::two_bone(s, p - d * 0.9, 4.2, 4.5, v(sx * 0.8, 0.25, -1.1));
        let u = (w - e).unit();
        f.add(Union(vec![Box::new(Sphere(s, 1.5)), Box::new(Cone(s, e, 1.4, 1.2))], 0.3), 0.5);
        // wide sleeve fallen back to the elbow, open at the cuff
        let c = e + u * 1.7;
        let dn = (-UP + u * UP.dot(u)).unit();
        f.add(
            Union(
                vec![
                    Box::new(Sphere(e, 1.25)),
                    Box::new(Cone(e, c, 1.2, 1.5)),
                    Box::new(Cone(e + dn * 0.4, c + dn * 1.5, 1.05, 1.0)),
                ],
                0.4,
            ),
            0.25,
        );
        f.sub(
            Union(
                vec![
                    Box::new(Cone(c + u * 2.1, c + u * 1.2, 1.0, 0.85)),
                    Box::new(Cone(c + u * 2.2 + dn * 1.4, c + u * 1.15 + dn * 1.1, 0.5, 0.4)),
                ],
                0.4,
            ),
            0.12,
        );
        f.add(Cone(e, w, 0.85, 0.6), 0.12);
        f.add(Cone(w, p, 0.6, 0.55), 0.15);
        for (t, r) in [(0.35, 0.2), (0.62, 0.2), (0.86, 0.18)] {
            // folds
            f.sub(Ring(s + (e - s) * t, ((e - s).unit() + u * 0.35).unit(), 1.45, r), 0.2);
        }
        f.apply_ops(&figure::open_hand_ops(cfg, p, d, pn, cfg.pick(1.5, 1.45), 0.28, 0.25));
    }
}

/// Message tube with a cap at each end.
fn cylinder_case(cfg: &Cfg, f: &mut Field, a: V3, b: V3, r: f64) {
    let d = (b - a).unit();
    f.add(Cone(a, b, r, r), 0.05);
    for p in [a + d * 0.1, b - d * 0.1] {
        f.add(Ring(p, d.unit(), r * 0.8, cfg.pick(0.34, 0.5)), 0.04);
    }
}

fn clothes(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let fd = cfg.fdm;
    f.add(coat(cfg), 0.06);
    let nn = linspace(24.0, 336.0, 22).map(|a| Ok(coat(cfg).touch(f, a, 21.4, 6.5)?.0)).collect::<Result<Vec<_>>>()?;
    f.add(Tube::new(&undead::spline(&nn, 3), &vec![0.55; 64], false), 0.15);
    for sx in [-1.0, 1.0] {
        // hemmed front edges of the coat
        let e = linspace(20.6, 5.8, 12)
            .map(|z| {
                Ok(coat(cfg)
                    .touch(f, sx * (0.42 + 0.35 * ((21.5 - z) / 14.0_f64).clamp(0.0, 1.0)).to_degrees() * 0.94, z, 6.5)?
                    .0)
            })
            .collect::<Result<Vec<_>>>()?;
        f.add(Tube::new(&e, &vec![cfg.pick(0.36, 0.52); 12], false), 0.12);
    }
    // sash, its ends hanging in front
    for (z, r) in [(13.9, 0.62), (13.0, 0.62)] {
        let p = linspace(-46.0, 46.0, 15)
            .map(|a| Ok(robe(cfg).touch(f, a, z + 0.25 * (a / 14.0).sin(), 5.0)?.0))
            .collect::<Result<Vec<_>>>()?;
        f.add(Tube::new(&p, &vec![r; 15], false), 0.08);
    }
    let (q, n) = robe(cfg).touch(f, 14.0, 13.4, 5.0)?;
    f.add(Sphere(q + n * 0.1, 0.85), 0.1);
    for (dx, ln) in [(-0.5, 4.6), (0.6, 3.4)] {
        let p = {
            let mut all: Vec<V3> = vec![q];
            all.extend(
                [0.35, 0.7, 1.0]
                    .into_iter()
                    .map(|t| Ok(robe(cfg).touch(f, 14.0 + dx * 9.0 * t, 13.4 - ln * t, 5.0)?.0))
                    .collect::<Result<Vec<_>>>()?,
            );
            all
        };
        f.add(Tube::new(&undead::spline(&p, 4), &linspace(0.5, 0.75, 13).collect::<Vec<_>>(), false), 0.1);
    }
    // seed pouch at his left hip, open and full
    let (q, n) = coat(cfg).touch(f, 58.0, 12.2, 6.5)?;
    let c = q + n * 0.9;
    f.add(
        Union(
            vec![
                Box::new(Ellipsoid(c - UP * 0.4, v(1.45, 1.3, 1.5), M3::ID)),
                Box::new(Cone(c + UP * 0.6, c + UP * 1.35, 1.05, 1.2)),
            ],
            0.4,
        ),
        0.12,
    );
    f.add(Ring(c + UP * 1.4, UP, 1.1, cfg.pick(0.34, 0.5)), 0.05);
    f.add(
        Tube::new(
            &undead::spline(&[c + n * 0.2 + UP * 1.3, q + UP * 2.6 + n * 0.2, robe(cfg).touch(f, 40.0, 14.0, 5.0)?.0], 4),
            &vec![cfg.pick(0.4, 0.55); 9],
            false,
        ),
        0.08,
    );
    f.sub(Ellipsoid(c + UP * 1.75, v(0.95, 0.95, 0.5), M3::ID), 0.1);
    let mut rng = Rng::new(3);
    for _ in 0..cfg.choose(12, 0) {
        let (a, r) = (rng.uniform(0.0, 6.28), 0.85 * rng.unit().sqrt());
        f.add(Sphere(c + v(r * a.cos(), r * a.sin(), 1.4 + 0.3 * (1.0 - r)), 0.33), 0.0);
    }
    // message tubes in a holder at his right hip
    let (q, n) = coat(cfg).touch(f, -52.0, 12.0, 6.5)?;
    let t = UP.cross(n).unit();
    for (_i, (u, z0, z1)) in cfg
        .choose(vec![(-1.45, -3.6, 1.7), (0.0, -4.3, 2.6), (1.45, -3.7, 1.4)], vec![(-0.95, -3.7, 1.5), (0.95, -4.1, 2.3)])
        .into_iter()
        .enumerate()
    {
        let b = q + n * 0.55 + t * u;
        cylinder_case(cfg, f, b + UP * z0 + t * u * 0.25, b + UP * z1 + t * u * 0.1, cfg.pick(0.6, 0.68));
    }
    for z in [-0.7] {
        f.add(
            Tube::new(
                &undead::spline(
                    &[
                        q - n * 0.2 - t * 2.5 + UP * z,
                        q + n * 0.95 - t * 1.75 + UP * z,
                        q + n * 1.15 + UP * z,
                        q + n * 0.95 + t * 1.75 + UP * z,
                        q - n * 0.2 + t * 2.5 + UP * z,
                    ],
                    4,
                ),
                &vec![cfg.pick(0.34, 0.5); 17],
                false,
            ),
            0.05,
        );
    }
    for (a, z, w, h, r) in [(165.0, 15.2, 1.3, 1.2, 10.0), (212.0, 9.6, 1.25, 1.5, -14.0)] {
        townsfolk::patch(cfg, f, &coat(cfg), a, z, w, h, r, 0.05);
    }
    townsfolk::patch(cfg, f, &robe(cfg), -8.0, 5.2, 1.05, 1.15, 9.0, 0.05);
    if !fd {
        f.sub(
            Tube::new(
                &[20.8, 19.5, 18.0].into_iter().map(|z| Ok(robe(cfg).touch(f, 0.0, z, 5.0)?.0)).collect::<Result<Vec<_>>>()?,
                &vec![0.12; 3],
                false,
            ),
            0.05,
        ); // neck opening of the robe
    }
    Ok(())
}

/// Moulted feather stuck in at p, pointing along d, its flat side toward n.
fn feather(cfg: &Cfg, f: &mut Field, p: V3, d: V3, n: V3, ln: f64, w: f64) {
    let d = d.unit();
    let n = (n - d * n.dot(d)).unit();
    let r = M3([d.cross(n), d, n]);
    let t = cfg.pick(0.34, 0.56);
    let ff = Local { c: p, r, s: 1.0 };
    let vane = {
        let cfg = *cfg;
        move |q: V3| {
            let V3([x, y, z]) = ff.r.inv(q - ff.c);
            let u = ((y / ln - 0.12) / 0.88).clamp(0.0, 1.0);
            let mut e = w * 1.55 * (PI * u.powf(0.75)).sin().clamp(0.0, 1.0).powf(0.7);
            let z = z - 0.05 * y * y / ln; // curved a little
            if !cfg.fdm {
                e = e - 0.35 * (1.0 - (y - 0.55 * ln - 0.5 * x.abs()).abs() / 0.16).clamp(0.0, 1.0) * f64::from(x > 0.0); // split in the vane
            }
            smax(smax(0.75 * (x.abs() - e), z.abs() - t, 0.2), (y - 0.56 * ln).abs() - 0.46 * ln, 0.1)
        }
    };
    let c = p + d * ln * 0.55;
    f.add(Func(vane, c - V3::splat(ln * 0.75), c + V3::splat(ln * 0.75)), 0.05);
    f.add(Tube::new(&[p - d * 0.5, p + d * ln * 0.88], &[t + 0.16, t + 0.04], false), 0.06);
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let _fd = cfg.fdm;
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(folk::at(X0, Y0 - 0.2, 21.4), l.p(v(0.0, 0.35, -1.2)), 1.05, 0.95), 0.3);
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 0.9, 1.0, true);
    f.apply_ops(&body);
    for sx in [-1.0, 1.0] {
        f.sub(l.ball(v(sx * 1.28, -1.5, -1.05), v(0.36, 0.45, 0.5)), 0.35);
    }
    f.apply_ops(&det);
    f.add(l.cone(v(0.0, -2.3, 0.1), v(0.0, -2.85, -0.6), 0.28, 0.4), 0.1);
    for sx in [-1.0, 1.0] {
        // bushy brows
        f.add(
            Tube::new(
                &[l.p(v(sx * 0.25, -2.3, 0.5)), l.p(v(sx * 0.8, -2.2, 0.72)), l.p(v(sx * 1.4, -1.75, 0.45))],
                &vec![cfg.pick(0.27, 0.42); 3],
                false,
            ),
            0.1,
        );
    }
    // long beard: broad locks from cheek to cheek, falling over the chest and drawn to a point
    let (r0, r1) = cfg.choose((0.62, 0.34), (0.75, 0.55));
    f.add(
        Union(
            vec![
                Box::new(l.ball(v(0.0, -1.45, -2.0), v(1.15, 0.75, 0.8))),
                Box::new(Cone(l.p(v(0.0, -1.5, -2.2)), folk::at(X0 - 0.15, Y0 - 2.6, 17.6), 0.85, 0.5)),
            ],
            0.4,
        ),
        0.2,
    );
    for (i, x) in linspace(-1.0, 1.0, cfg.choose(8, 5)).enumerate() {
        let a = l.p(v(1.45 * x, -1.95 + 1.0 * x * x, -1.35 - 0.55 * (1.0 - x * x)));
        let z = 14.6 + 3.4 * x.abs().powf(1.3) + 0.35 * (i % 2) as f64;
        let m = folk::at(X0 - 0.1 + 1.35 * x, Y0 - 3.05 + 0.6 * x * x, 19.4);
        let e = folk::at(X0 - 0.2 + 0.75 * x, Y0 - 2.95 + 0.25 * x.abs(), z);
        let pp = undead::spline(
            &[
                a,
                m + (a - m) * 0.45 + v(0.15 * (-1.0_f64).powf(i as f64), -0.25, 0.0),
                m + (e - m) * 0.45 + v(-0.18 * (-1.0_f64).powf(i as f64), 0.0, 0.0),
                e,
            ],
            6,
        );
        f.add(Tube::new(&pp, &linspace(r0, r1, pp.len()).collect::<Vec<_>>(), false), 0.02);
    }
    for sx in [-1.0, 1.0] {
        // moustache
        f.add(
            Tube::new(
                &undead::spline(
                    &[
                        l.p(v(sx * 0.1, -2.45, -1.15)),
                        l.p(v(sx * 0.75, -2.4, -1.4)),
                        l.p(v(sx * 1.35, -2.0, -1.35)),
                        l.p(v(sx * 1.95, -1.6, -0.95)),
                    ],
                    5,
                ),
                &linspace(0.42, cfg.pick(0.3, 0.5), 16).collect::<Vec<_>>(),
                false,
            ),
            0.08,
        );
    }
    // turban: bands wound crosswise round a core
    f.add(l.ball(v(0.0, 0.3, 1.75), v(2.35, 2.55, 1.55)), 0.1);
    let aa = linspace(0.0, 2.0 * PI, 37).collect::<Vec<_>>();
    for (z, rx, ry, tx, ty) in [
        (0.95, 2.05, 2.35, -6.0, 5.0),
        (1.45, 2.2, 2.45, 8.0, -14.0),
        (1.65, 2.15, 2.4, 6.0, 15.0),
        (2.25, 1.85, 2.1, -4.0, -10.0),
        (2.6, 1.45, 1.7, 8.0, 9.0),
        (3.05, 0.85, 1.05, 0.0, -6.0),
    ] {
        let t = Local { c: l.p(v(0.0, 0.3, z)), r: HEAD_R * rot(tx, ty, 0.0), s: HS };
        f.add(
            Tube::new(
                &aa.iter().copied().map(|a| t.p(v(rx * a.cos(), ry * a.sin(), 0.0))).collect::<Vec<_>>(),
                &vec![cfg.pick(0.6, 0.66); 37],
                false,
            ),
            0.05,
        );
    }
    f.add(l.ball(v(0.0, 0.3, 3.2), v(0.8, 0.9, 0.65)), 0.1);
    st.crown = l.p(v(0.0, 0.3, 3.85))[2] - H;
    let pp = vec![
        l.p(v(0.9, 2.5, 1.0)),
        l.p(v(1.2, 3.3, -0.6)),
        folk::at(X0 + 1.5, Y0 + 2.6, 19.8),
        folk::at(X0 + 1.7, Y0 + 3.1, 17.0),
    ]; // loose end down the back
    for dx in [-0.4, 0.4] {
        f.add(
            Tube::new(
                &undead::spline(&pp.iter().copied().map(|p| p + v(dx, 0.0, 0.0)).collect::<Vec<_>>(), 5),
                &linspace(0.6, 0.75, 16).collect::<Vec<_>>(),
                false,
            ),
            0.15,
        );
    }
    // feathers behind his left ear
    let out = HEAD_R * v(1.0, 0.0, 0.0);
    for (y, d, ln, w) in cfg
        .choose(
            vec![(-0.6, v(0.35, 0.25, 1.0), 4.6, 0.62), (0.4, v(0.6, 0.55, 0.9), 5.0, 0.68), (1.3, v(0.65, 0.95, 0.6), 4.2, 0.6)],
            vec![(-0.4, v(0.4, 0.2, 1.0), 4.4, 0.75), (1.0, v(0.7, 0.8, 0.7), 4.6, 0.75)],
        )
        .into_iter()
    {
        feather(cfg, f, l.p(v(2.25, y, 1.6)), HEAD_R * v(d[0], d[1], d[2]), out + v(0.0, -0.6, 0.0), ln, w);
    }
}

fn ground(cfg: &Cfg, f: &mut Field, r_top: f64) {
    let (n1, n2) = (Noise2::new(5.0, 11), Noise2::new(1.1, 4));
    let sand = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        let top = SAND + 0.12 * n1.at(x, y) + 0.05 * n2.at(x, y) + 0.12 * (2.6 * (0.5 * x + y) + 1.6 * n1.at(x, y)).sin()
            - 0.5 * ((r - r_top + 1.0) / 0.9).clamp(0.0, 1.0).powi(2);
        (0.7 * (p[2] - H - top)).max(r - r_top - 1.0)
    };
    f.add(Func(sand, folk::at(-r_top - 1.0, -r_top - 1.0, -0.7), folk::at(r_top + 1.0, r_top + 1.0, 1.4)), 0.0);
    let n3 = Noise2::new(1.3, 8);
    let (bh, bw) = (1.75, 3.3);
    let gr = cfg.pick(0.2, 0.14);
    let wall = {
        let cfg = *cfg;
        move |p: V3| {
            let V3([x, y, z]) = WL.r.inv(p - WL.c);
            let row = (z / bh).floor();
            let ez = (z / bh - row - 0.5).abs() * bh;
            let joint = (modulo(x / bw + 0.5 * modulo(row, 2.0), 1.0) - 0.5).abs() * bw;
            let jy = (modulo(y / bw + 0.25 + 0.5 * modulo(row, 2.0), 1.0) - 0.5).abs() * bw;
            let face = if y.abs() - WY > x.abs() - WX { joint } else { jy };
            let g = gr * (1.0 - (bh / 2.0 - ez) / 0.22).clamp(0.0, 1.0).max((1.0 - (bw / 2.0 - face) / 0.22).clamp(0.0, 1.0));
            let wear = if cfg.fdm { 0.0 } else { 0.1 * n3.at(x + 0.7 * y, z) };
            let side = smax(x.abs() - WX, y.abs() - WY, 0.5) + g + wear;
            let d = smax(side, z - 10.5, 0.35);
            let step = (2.2 - x).max(8.75 - z); // broken corner, one brick lower
            0.8 * smax(d, -step, 0.3)
        }
    };
    f.add(Func(wall, WL.c - v(6.2, 5.2, 1.0), WL.c + v(6.2, 5.2, 11.5)), 0.08);
    for (hx, hz) in [HOLES.0, HOLES.1, HOLES.2] {
        // nest holes with pointed heads, a clay lip below
        let hole = move |p: V3| {
            let V3([x, y, z]) = WL.r.inv(p - WL.c);
            let u = (x - hx).abs();
            smax(smax(u - 1.08, 0.72 * (u + z - hz - 2.9), 0.15), (hz - z).max(y + WY - 1.7), 0.1)
        };
        let c = WL.p(v(hx, -WY, hz + 1.4));
        f.sub(Func(hole, c - V3::splat(2.6), c + V3::splat(2.6)), 0.12);
        f.add(
            WL.cone(
                v(hx - 1.15, -WY - 0.12, hz - 0.18),
                v(hx + 1.15, -WY - 0.12, hz - 0.18),
                cfg.pick(0.45, 0.55),
                cfg.pick(0.45, 0.55),
            ),
            0.12,
        );
    }
    dove(cfg, f, Local { c: WL.p(v(-1.7, -0.2, 10.35)), r: WL.r * rot(0.0, 0.0, 30.0), s: 0.98 }, -28.0, true, true);
    dove(cfg, f, Local { c: WL.p(v(1.75, -WY - 0.1, 5.0)), r: WL.r * rot(8.0, 0.0, 0.0), s: 0.8 }, 24.0, false, false);
    // fallen brick and scattered seed
    f.add(Cuboid(folk::at(9.3, -2.2, SAND + 0.35), v(1.0, 1.5, 0.75), 0.25, rot(8.0, 6.0, 35.0)), 0.08);
    let mut rng = Rng::new(21);
    let r = cfg.pick(0.34, 0.55);
    for _ in 0..cfg.choose(34, 14) {
        let (a, q) = (rng.uniform(0.0, 6.28), 3.0 * rng.unit().sqrt());
        let (x, y) = (4.6 + 1.3 * q * a.cos(), -5.4 + q * a.sin());
        if x.hypot(y) > r_top - 1.2 {
            continue;
        }
        let b = rng.uniform(0.0, 3.14);
        f.add(Cone(folk::at(x, y, SAND + 0.12), folk::at(x + 0.32 * b.cos(), y + 0.32 * b.sin(), SAND + 0.12), r, r), 0.04);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut st = State::default();
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(folk::at(-r, -r, -0.7), folk::at(r, r, 36.0), cfg.vox(0.125));
    ground(cfg, &mut f, r_top);
    let mut toes: Vec<Op> = Vec::new();
    for (_sx, x, y, d) in [(1.0, X0 + 1.7, Y0 - 1.9, v(0.35, -1.0, 0.0)), (-1.0, X0 - 1.6, Y0 - 2.3, v(-0.3, -1.0, 0.0))] {
        let a = folk::at(x, y, SAND + 1.0);
        f.add(Cone(a, a + v(0.0, 1.4, 2.5), 0.7, 0.9), 0.2);
        let (body, det) = human::bare_foot_ops(cfg, a, d, H + SAND - 0.05, 0.95, 1.0);
        f.apply_ops(&body);
        toes.extend(det);
    }
    f.add(robe(cfg), 0.05);
    arms(cfg, &mut f);
    clothes(cfg, &mut f)?;
    f.apply_ops(&toes);
    head(cfg, &mut st, &mut f);
    flying_dove(cfg, &mut f);
    figure(place::finish(cfg, f, DIAM)?, &[("crown", st.crown)])
}
