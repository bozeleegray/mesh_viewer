//! Hedge Witch (#1797), Medium NPC, 25 mm base: a hedge witch about to add one ingredient too many.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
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
use crate::kits::human;
use crate::kits::human::Pchip;
use crate::kits::human::Swept;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::sculpt;
use crate::kits::townsfolk;
use crate::kits::undead;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::smax;
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
/// centre of the belly
const POT: V3 = v(0.2, -5.7, 7.2);
const RIM: f64 = 7.3;
const HS: f64 = 1.02;
const HEAD_C: V3 = v(0.15, -0.7, 24.4);
const HEAD_R: M3 = M3([
    v(0.9803262614787073, -0.15526842625975007, 0.12186934340514748),
    v(0.11995031849605357, 0.9589679491538949, 0.2568898471879887),
    v(-0.1567556766049527, -0.23721759694928504, 0.9587259616541788),
]);
const HAND_N: V3 = v(-2.3, -6.0, 20.0);
const LAD_A: V3 = v(1.2, -6.4, 9.4);
const LAD_B: V3 = v(5.2, -1.6, 19.8);
const LD: V3 = v(0.3296902366978935, 0.39562828403747224, 0.857194615414523);
const HAND_L: V3 = v(3.7056457989039906, -3.3932250413152114, 15.914679077150375);
const ROWS: [[f64; 5]; 8] = [
    [0.2, 4.7, 4.2, 0.1, 4.8],
    [4.0, 3.95, 3.5, 0.1, 4.8],
    [8.5, 3.1, 2.75, 0.1, 4.55],
    [10.8, 2.65, 2.2, 0.1, 4.1],
    [14.0, 2.9, 2.2, 0.05, 3.05],
    [16.5, 2.95, 1.9, 0.0, 1.95],
    [18.2, 1.8, 1.5, 0.05, 1.1],
    [19.4, 1.05, 1.05, 0.1, 0.4],
];
static DRESS: LazyLock<Swept> = LazyLock::new(|| {
    Swept::new(
        &ROWS,
        Box::new(|t: f64| 0.55 + 0.25 * (5.0 * t + 1.0).sin() + 0.18 * (11.0 * t).sin()),
        Box::new(move |th: f64, z: f64| {
            ((10.5 - z) / 7.0).clamp(0.0, 1.0)
                * (0.34 * (10.0 * th + 0.9 * (2.0 * th).sin()).cos() + 0.14 * (4.0 * th + 1.0).cos())
        }),
        None,
        0.8,
        0.0,
        0.9,
    )
});
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

fn dir(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, z)
}

/// The rows of the dress between z0 and z1, widened by g0 at the bottom and g1 at the top.
fn grown(g0: f64, g1: f64, z0: f64, z1: f64) -> Vec<[f64; 5]> {
    let col = |i: usize| ROWS.iter().map(|r| r[i]).collect::<Vec<_>>();
    let [a, b, c, d] = [1, 2, 3, 4].map(|i| Pchip::new(col(0), col(i)));
    linspace(z0, z1, 7).zip(linspace(g0, g1, 7)).map(|(z, g)| [z, a.at(z) + g, b.at(z) + g, c.at(z), d.at(z)]).collect()
}

/// Open knit: a lattice of small hollows.
fn knit(cfg: &Cfg, a: f64, n: f64, p: f64) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let a = cfg.pick(a, 0.0);
    move |th, z| -a * ((n * th + p * z).cos() * (n * th - p * z).cos()).clamp(0.0, 1.0).powi(2)
}

fn hem1(t: f64) -> f64 {
    12.6 - 5.4 * ((1.0 - t.cos()) / 2.0).powf(1.6) + 0.2 * (6.0 * t).sin()
}

fn hem2(t: f64) -> f64 {
    16.2 - 2.6 * ((1.0 - t.cos()) / 2.0).powf(0.8) - 1.2 * (-(t / 0.5).powi(2)).exp() + 0.15 * (5.0 * t + 1.0).sin()
}

/// The long lower shawl.
fn shawl1(cfg: &Cfg) -> Swept {
    let k = knit(cfg, 0.2, 16.0, 2.6);
    let folds = move |th: f64, z: f64| k(th, z) + 0.2 * (6.0 * th + 0.4 * z).cos() * ((17.0 - z) / 6.0).clamp(0.0, 1.0);
    Swept::new(&grown(1.0, 0.45, 6.4, 18.9), Box::new(hem1), Box::new(folds), None, 0.8, 0.0, 0.9)
}

/// The short one over it.
fn shawl2(cfg: &Cfg) -> Swept {
    let k = knit(cfg, 0.22, 13.0, 2.2);
    let folds = move |th: f64, z: f64| k(th, z) + 0.16 * (5.0 * th - 0.5 * z).cos() * ((18.0 - z) / 3.0).clamp(0.0, 1.0);
    Swept::new(&grown(1.75, 0.95, 12.6, 18.9), Box::new(hem2), Box::new(folds), None, 0.8, 0.0, 0.9)
}

fn fringe(cfg: &Cfg, f: &mut Field, g: &Swept, hem: fn(f64) -> f64, n: usize, seed: u64, ln: f64) {
    let mut rng = Rng::new(seed);
    let (r0, r1) = cfg.choose((0.36, 0.33), (0.56, 0.52));
    for i in 0..n {
        let a = 2.0 * PI * (i as f64 + 0.5) / n as f64 - PI;
        let z = hem(a) + 0.35;
        let q = f.surface_point(g.axis(z), dir(a.sin(), -a.cos(), 0.0), 6.5);
        let o = dir(a.sin(), -a.cos(), 0.0);
        let s = dir(o[1], -o[0], 0.0) * rng.uniform(-0.25, 0.25);
        let Some(q) = q else {
            continue;
        }; // an arm is in the way
        let q = q - o * 0.2;
        let e = f.surface_point(g.axis(z - ln), o, 6.5);
        let e = e.filter(|e| (*e - q).len() <= ln * 1.5).map_or(q - UP * ln, |e| e + o * 0.12);
        f.add(Tube::new(&[q, (q + e) / 2.0 + o * 0.12 + s, e + s * 1.5], &[r0, r0, r1], false), 0.07);
        if !cfg.fdm {
            f.add(Sphere(q - UP * 0.25, 0.42), 0.08);
        }
    }
}

fn clothes(cfg: &Cfg, f: &mut Field) {
    f.add(&*DRESS, 0.0);
    for sx in [-1.0, 1.0] {
        // clogs under the hem
        f.add(
            Union(
                vec![
                    Box::new(Ellipsoid(at(sx * 1.6 + 0.1, 0.55, 0.85), v(0.95, 1.5, 0.75), M3::ID)),
                    Box::new(Cone(at(sx * 1.65 + 0.1, -0.4, 0.85), at(sx * 1.7 + 0.1, -1.05, 1.35), 0.55, cfg.pick(0.36, 0.52))),
                ],
                0.4,
            ),
            0.12,
        );
    }
    // apron, tied high
    f.add(
        Func(
            |p: V3| {
                smax(
                    DRESS.at(p) - cfg.pick(0.3, 0.42),
                    ((p[0] - 0.1).abs() - 1.9 - 0.06 * (H + 10.0 - p[2]))
                        .max((p[1] - 3.6).max(H + 2.3 + 0.25 * (2.4 * p[0]).sin() - p[2])),
                    0.1,
                )
            },
            at(-4.0, -1.5, 1.5),
            at(4.0, 4.0, 12.0),
        ),
        0.03,
    );
    townsfolk::patch(cfg, f, &*DRESS, -14.0, 5.6, 0.95, 1.05, 14.0, 0.05);
    townsfolk::patch(cfg, f, &*DRESS, 118.0, 5.0, 1.2, 1.1, -12.0, 0.05);
    townsfolk::patch(cfg, f, &*DRESS, -125.0, 4.2, 1.1, 1.3, 10.0, 0.05);
    let shawl = shawl1(cfg);
    f.add(&shawl, 0.03);
    fringe(cfg, f, &shawl, hem1, cfg.choose(34, 18), 3, 1.5);
}

fn shawl_top(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let shawl = shawl2(cfg);
    f.add(&shawl, 0.12);
    fringe(cfg, f, &shawl, hem2, cfg.choose(30, 16), 9, 1.25);
    let n = linspace(0.0, 360.0, 25).map(|a| Ok(shawl.touch(f, a, 18.4, 4.0)?.0)).collect::<Result<Vec<_>>>()?;
    f.add(Tube::new(&n, &vec![0.55; 25], false), 0.15);
    let (q, _) = shawl.touch(f, 6.0, 17.4, 5.0)?; // knot
    f.add(Sphere(q, 0.72), 0.12);
    for (x, ln) in [(-0.8, 1.9), (0.7, 2.3)] {
        let e = q + dir(x, -0.25, -ln);
        f.add(Tube::new(&[q, q + dir(x * 0.7, -0.35, -ln * 0.5), e], &[0.5, 0.62, 0.68], false), 0.08);
    }
    Ok(())
}

fn arms(cfg: &Cfg, f: &mut Field) {
    let _vv = dir(-0.4, 0.55, 0.9).unit(); // hand above the tail, seen from the front
    let _o = LD.cross(dir(-0.6, 1.0, 0.3).unit()).unit();
    let o = (dir(0.75, 0.55, 0.1) - LD * dir(0.75, 0.55, 0.1).dot(LD)).unit();
    let axis = dir(0.12, -0.1, 1.0).unit();
    let b = (dir(-0.65, 0.7, 0.3) - axis * dir(-0.65, 0.7, 0.3).dot(axis)).unit();
    for (_sx, s, hand, l1, l2, pole) in [
        (-1.0, at(-2.75, 1.5, 16.7), HAND_N + b * 0.8, 4.4, 4.7, v(-1.0, 0.2, -0.75)),
        (1.0, at(2.8, 1.6, 16.6), HAND_L + o * 0.8, 4.3, 4.5, v(1.0, 0.5, -0.5)),
    ] {
        let (e, w) = place::two_bone(s, hand, l1, l2, pole);
        let d = (w - e).unit();
        f.add(Union(vec![Box::new(Sphere(s, 1.4)), Box::new(Cone(s, e, 1.3, 1.1)), Box::new(Sphere(e, 1.12))], 0.3), 0.35);
        let c = e + d * 2.0;
        let dn = (-UP + d * UP.dot(d)).unit();
        f.add(Union(vec![Box::new(Cone(e, c, 1.1, 1.3)), Box::new(Cone(e + dn * 0.1, c + dn * 0.7, 1.0, 0.95))], 0.4), 0.2);
        f.sub(
            Union(
                vec![
                    Box::new(Cone(c + d * 2.0, c + d * 1.05, 0.92, 0.78)),
                    Box::new(Cone(c + d * 2.0 + dn * 0.8, c + d * 1.05 + dn * 0.5, 0.5, 0.4)),
                ],
                0.4,
            ),
            0.12,
        );
        for t in [0.55, 0.85] {
            f.sub(Ring(s + (e - s) * t, ((e - s).unit() + d * 0.35).unit(), 1.36, 0.2), 0.2);
        }
        f.add(Cone(e, w, 0.72, 0.56), 0.12);
        f.add(Cone(w, hand, 0.56, 0.52), 0.12);
        if !cfg.fdm {
            f.add(Ring(w - d * 0.35, (d + dir(0.1, 0.1, 0.2)).unit(), 0.62, 0.3), 0.05); // bracelet
        }
    }
    f.apply_ops(&human::grip_ops(cfg, HAND_N, axis, b, 0.5, 1.0, 1.0, 245.0, true));
    f.apply_ops(&human::grip_ops(cfg, HAND_L, LD, o, 0.48, 1.0, 1.0, 245.0, true));
}

fn book(cfg: &Cfg, f: &mut Field) {
    let b = Local { c: at(4.45, 2.2, 12.6), r: rot(28.0, -7.0, 6.0), s: 1.0 };
    let t = cfg.pick(0.62, 0.92) / 2.0;
    for s in [-1.0, 1.0] {
        f.add(b.cuboid(v(s * (0.95 - t), 0.0, 0.0), v(t, 2.0, 2.55), 0.1, M3::ID), 0.03);
    }
    f.add(b.cuboid(v(0.0, 0.1, 0.0), v(0.85, 1.75, 2.3), 0.05, M3::ID), 0.02);
    f.add(b.cuboid(v(0.0, 1.9, 0.0), v(0.95, 0.34, 2.55), 0.3, M3::ID), 0.05);
    if !cfg.fdm {
        for i in 0..5 {
            // page edges
            for sz in [-1.0, 1.0] {
                f.sub(
                    b.cone(
                        v(-0.24 + 0.16 * (i as f64 - 0.5), -1.5, sz * 2.36),
                        v(-0.24 + 0.16 * (i as f64 - 0.5), 1.5, sz * 2.36),
                        0.05,
                        0.05,
                    ),
                    0.02,
                );
            }
        }
        for z in [-1.5, 0.0, 1.5] {
            f.add(b.cuboid(v(0.0, 2.15, z), v(0.9, 0.2, 0.2), 0.1, M3::ID), 0.05);
        }
    }
    for sy in [-1.0, 1.0] {
        // corner pieces and the clasp
        for sz in [-1.0, 1.0] {
            f.add(b.sphere(v(0.9, sy * 1.6, sz * 2.15), cfg.pick(0.36, 0.5)), 0.06);
        }
    }
    f.add(b.cuboid(v(0.1, -1.95, -0.2), v(0.95, 0.32, 0.45), 0.15, M3::ID), 0.04);
    f.add(b.sphere(v(0.95, 0.0, 0.0), 0.6), 0.1);
    // ribbon marker
    let a = b.p(v(0.1, -0.6, -2.3));
    f.add(
        Tube::new(
            &undead::spline(&[a, a + dir(0.1, -0.2, -1.0), a + dir(0.4, 0.1, -2.1)], 5),
            &vec![cfg.pick(0.36, 0.52); 11],
            false,
        ),
        0.06,
    );
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) -> Result<()> {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(at(0.1, 0.6, 18.4), l.p(v(0.0, 0.35, -1.2)), 1.0, 0.95), 0.3);
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 0.85, 1.0, false);
    f.apply_ops(&body);
    f.add(l.cone(v(0.0, -1.8, -2.0), v(0.0, -2.35, -2.35), 0.45, 0.34), 0.2); // pointed chin
    for sx in [-1.0, 1.0] {
        f.sub(l.ball(v(sx * 1.35, -1.35, -1.3), v(0.38, 0.45, 0.5)), 0.3);
        f.add(l.ball(v(sx * 1.05, -1.75, -0.6), v(0.48, 0.42, 0.42)), 0.2); // apple cheeks, lifted by the grin
    }
    f.apply_ops(&det);
    // hooked nose and its wart
    f.add(
        Tube::new(
            &undead::spline(
                &[l.p(v(0.0, -2.1, 0.3)), l.p(v(0.0, -2.75, 0.05)), l.p(v(0.0, -3.25, -0.6)), l.p(v(0.0, -3.15, -1.15))],
                5,
            ),
            &linspace(0.36, 0.38, 16).map(|t| t * HS).collect::<Vec<_>>(),
            false,
        ),
        0.12,
    );
    f.add(l.sphere(v(0.3, -2.95, -0.2), cfg.r_feature(0.27)), 0.04);
    // wide open grin
    f.sub(
        Tube::new(
            &undead::spline(
                &[l.p(v(-1.05, -1.9, -1.1)), l.p(v(-0.5, -2.35, -1.6)), l.p(v(0.5, -2.35, -1.6)), l.p(v(1.05, -1.9, -1.1))],
                5,
            ),
            &linspace(0.0, 1.0, 16).map(|t| interp(t, &[0.0, 0.5, 1.0], &[0.14, 0.42, 0.14])).collect::<Vec<_>>(),
            false,
        ),
        0.08,
    );
    if !cfg.fdm {
        for (x, z) in [(-0.42, -1.36), (0.3, -1.32), (0.05, -1.86)] {
            // what is left of her teeth
            f.add(l.cuboid(v(x, -2.1, z), v(0.2, 0.32, 0.27), 0.08, M3::ID), 0.03);
        }
    }
    for sx in [-1.0, 1.0] {
        // brows, arched high
        f.add(
            Tube::new(
                &[l.p(v(sx * 0.3, -2.3, 0.5)), l.p(v(sx * 0.85, -2.1, 0.95)), l.p(v(sx * 1.4, -1.6, 0.6))],
                &vec![cfg.pick(0.26, 0.38); 3],
                false,
            ),
            0.08,
        );
    }
    // hair: a mat close to the head and tangled locks
    f.add(l.ball(v(0.0, 0.6, 0.1), v(1.95, 2.1, 1.9)), 0.15);
    let mut rng = Rng::new(77);
    let mut tips: Vec<(V3, V3)> = Vec::new();
    let n = cfg.choose(30, 16);
    for i in 0..n {
        let a = (-107.0 + 214.0 * i as f64 / (n as f64 - 1.0)).to_radians() + PI; // from one temple round the back to the other
        let q = v(a.sin(), -a.cos() * 1.05 + 0.25, 0.0);
        let a0 = l.p(q * 1.75 + v(0.0, 0.0, rng.uniform(-0.1, 0.9)));
        let o = l.r * q.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
        let ln = rng.uniform(3.0, 5.0) * (if a.sin().abs() > 0.8 { 0.8 } else { 1.0 });
        let mut pp = vec![a0];
        for j in 1..5 {
            let t = j as f64 / 4.0;
            pp.push(a0 + o * (0.5 + 1.25 * t * rng.uniform(0.5, 1.3)) - UP * ln * t + o.cross(UP) * rng.uniform(-0.6, 0.6));
        }
        let qq = undead::spline(&pp, 5);
        f.add(Tube::new(&qq, &linspace(cfg.pick(0.56, 0.75), cfg.pick(0.38, 0.54), qq.len()).collect::<Vec<_>>(), false), 0.1);
        tips.push((qq[9], o));
    }
    let r = cfg.pick(0.33, 0.54); // twigs and a leaf
    for (i, tw) in cfg
        .choose(
            vec![(3.0, 0.5), (8.0, -0.4), (n as f64 - 5.0, 0.6), (n as f64 - 9.0, -0.5), ((n / 2) as f64, 0.3)],
            vec![(3.0, 0.4), (n as f64 - 4.0, 0.4)],
        )
        .into_iter()
    {
        let (p, o) = tips[i as usize];
        let s = o.cross(UP);
        let (a, b) = (p - s * 1.0 - o * 0.3, p + s * 0.7 + o * 1.5 + UP * (0.9 + tw));
        f.add(Tube::new(&[a, p + o * 0.3, b], &vec![r; 3], false), 0.05);
        let m = (p + o * 0.3 + b) / 2.0;
        f.add(Cone(m, m + o * 0.8 - UP * 0.35 + s * 0.4, r, r), 0.05);
    }
    // hat
    let g = Local { c: l.p(v(0.0, 0.25, 1.15)), r: HEAD_R * rot(-30.0, -7.0, 0.0), s: 1.0 };
    let t = cfg.pick(0.42, 0.62);
    let brim = move |pt: V3| {
        let V3([x, y, z]) = g.r.inv(pt - g.c);
        let (r, a) = (x.hypot(y), y.atan2(x));
        let w = ((r - 1.8) / 2.6).clamp(0.0, 1.2);
        let mid = w * (-0.6 * (2.0 * a + 0.4).cos() + 0.25 * (5.0 * a).cos() - 0.3);
        let edge = 4.35 + 0.25 * (3.0 * a + 1.0).sin()
            - 0.9 * (1.3 - (modulo(a - 0.5 + PI, 2.0 * PI) - PI).abs() / 0.13).clamp(0.0, 1.0);
        smax(0.85 * ((z - mid).abs() - t), r - edge, 0.2)
    };
    f.add(Func(brim, g.c - V3::splat(5.4), g.c + V3::splat(5.4)), 0.0);
    let pp = undead::spline(
        &[
            (0.0, 0.0, -0.2),
            (0.1, 0.0, 1.6),
            (-0.3, 0.35, 3.4),
            (0.35, 0.9, 5.1),
            (1.7, 1.25, 6.2),
            (3.1, 1.1, 6.0),
            (3.9, 0.8, 5.0),
        ]
        .into_iter()
        .map(|q| g.p(v(q.0, q.1, q.2)))
        .collect::<Vec<_>>(),
        7,
    );
    let u = linspace(0.0, 1.0, pp.len()).collect::<Vec<_>>();
    let rad = u
        .iter()
        .copied()
        .map(|w| interp(w, &[0.0, 0.17, 0.34, 0.5, 0.68, 0.85, 1.0], &[2.2, 1.95, 1.55, 1.15, 0.85, 0.65, 0.5]))
        .collect::<Vec<_>>();
    f.add(Tube::new(&pp, &rad, false), 0.3);
    for (i, tl, ph) in [(13, 0.4, 1.0_f64), (19, -0.4, 0.2), (24, 0.35, 2.0), (30, -0.35, 1.2)] {
        // creases where it buckles
        let d = (pp[i + 1] - pp[i - 1]).unit();
        let s = place::frame(d, UP) * dir(ph.cos(), ph.sin(), 0.0);
        f.sub(Ring(pp[i], (d + s * tl).unit(), rad[i] + 0.12, 0.24), 0.22);
    }
    f.add(Sphere(pp[pp.len() - 1] - UP * 0.35, 0.68), 0.05); // little bell on the point
    if !cfg.fdm {
        f.sub(
            Cone(pp[pp.len() - 1] - UP * 1.1 - dir(0.4, 0.0, 0.0), pp[pp.len() - 1] - UP * 1.1 + dir(0.4, 0.0, 0.0), 0.12, 0.12),
            0.03,
        );
    }
    st.crown = pp.iter().copied().zip(rad.iter().copied()).map(|(p, rr)| p[2] + rr).fold(f64::NEG_INFINITY, f64::max) - H;
    for dz in [0.55, 0.95] {
        // band with a buckle, a mushroom and a feather stuck in it
        f.add(Ring(g.p(v(0.04, 0.0, dz)), g.r.0[2].unit(), 2.12, cfg.pick(0.32, 0.42)), 0.05);
    }
    let q = g.p(v(-0.35, -2.2, 0.75));
    f.add(Local { c: q, r: g.r, s: 1.0 }.cuboid(v(0.0, 0.0, 0.0), v(0.62, 0.42, 0.6), 0.15, M3::ID), 0.04);
    if !cfg.fdm {
        f.sub(Local { c: q, r: g.r, s: 1.0 }.cuboid(v(0.0, -0.45, 0.0), v(0.32, 0.2, 0.3), 0.05, M3::ID), 0.03);
    }
    let a = g.p(v(-2.1, -0.4, 0.8));
    f.apply_ops(&townsfolk::mushroom_ops(cfg, a, (g.r * dir(-0.75, -0.25, 1.0)).unit(), cfg.pick(0.85, 1.05), 0.9, 1.0));
    let p = g.p(v(-0.25, -1.35, 3.0)); // patch on the hat
    let nn = (g.r * dir(-0.15, -1.0, 0.35)).unit();
    if !cfg.fdm {
        for (x, y, ang) in [(-0.35, 0.3, 0.3), (0.3, 0.3, -0.3), (0.0, -0.35, 0.1)] {
            let (uu, vv, _ww) = frame(nn, UP);
            let c = f.surface_point(p - nn + uu * x + vv * y, nn, 3.0).ok_or("no surface here")?;
            f.add(Cone(c - vv * 0.32, c + vv * 0.32 + uu * ang * 0.4, 0.15, 0.15), 0.06);
        }
    }
    Ok(())
}

fn newt(cfg: &Cfg, f: &mut Field) {
    let ax = dir(0.12, -0.1, 1.0).unit();
    let p = undead::spline(
        &[
            HAND_N + ax * 2.4 + dir(0.7, 0.0, -0.1),
            HAND_N + ax * 1.6,
            HAND_N,
            HAND_N - ax * 1.4,
            at(-1.1, -6.0, 14.3),
            at(-0.35, -6.0, 12.7),
            at(-0.3, -6.1, 11.2),
            at(-0.75, -6.6, 10.1),
        ],
        6,
    );
    let u = linspace(0.0, 1.0, p.len()).collect::<Vec<_>>();
    f.add(
        Tube::new(
            &p,
            &u.iter()
                .copied()
                .map(|t| {
                    interp(
                        t,
                        &[0.0, 0.2, 0.45, 0.58, 0.72, 0.85, 0.92, 1.0],
                        &[cfg.pick(0.34, 0.52), 0.46, 0.52, 0.85, 1.0, 0.72, 0.62, 0.6],
                    )
                })
                .collect::<Vec<_>>(),
            false,
        ),
        0.06,
    );
    let d = (p[p.len() - 1] - p[p.len() - 4]).unit();
    let side = d.cross(dir(0.0, -1.0, 0.3)).unit();
    let kk = Local { c: p[p.len() - 1] + d * 0.35, r: M3([side, -d, side.cross(-d)]), s: 1.0 };
    f.add(kk.ball(v(0.0, 0.0, 0.0), v(0.92, 1.1, 0.62)), 0.15);
    for sx in [-1.0, 1.0] {
        for z in [0.35] {
            f.add(kk.sphere(v(sx * 0.55, 0.05, z), cfg.pick(0.36, 0.45)), 0.05);
            f.add(kk.sphere(v(sx * 0.55, 0.05, -z), cfg.pick(0.36, 0.45)), 0.05);
        }
    }
    let r = cfg.pick(0.34, 0.52);
    for (i, reach, up) in [(26, 1.6, -0.5), (35, 1.7, 0.6)] {
        // legs thrown out, toes spread
        let c = p[i];
        for sx in [-1.0, 1.0] {
            let k = c + dir(sx * 1.35, -0.25, 0.35 * up);
            let e = c + dir(sx * (reach + 0.35), -0.55, up * 1.5);
            f.add(Tube::new(&[c, k, e], &[r * 1.15, r * 1.05, r], false), 0.12);
            for t in cfg.choose(vec![-0.45, 0.0, 0.45], vec![0.0]).into_iter() {
                let q = e + dir(sx * (0.45 - t * 0.5), -0.1, 0.35_f64.copysign(up) + t * 0.9);
                f.add(Cone(e, q, cfg.pick(0.29, 0.5), cfg.pick(0.29, 0.5)), 0.04);
            }
        }
    }
    if !cfg.fdm {
        // crest along the back
        for i in (17..38).step_by(2) {
            f.add(Sphere(p[i] + dir(0.0, if i > 22 { 0.75 } else { 0.5 }, 0.1), 0.27), 0.12);
        }
    }
}

fn pot(cfg: &Cfg, f: &mut Field) {
    let c = POT;
    let wall = cfg.pick(0.75, 1.15);
    let fnfn = move |p: V3| {
        let (r, z) = ((p[0] - c[0]).hypot(p[1] - c[1]), p[2] - c[2]);
        let ball = (((r / 3.6).powi(2) + (z / 3.15).powi(2)).sqrt() - 1.0) * 3.15;
        let neck = (r - 2.95).max((1.5 - z).max(z - RIM + 4.0));
        let out = smax(-smax(-ball, -neck, 0.5), z - RIM + 4.0, 0.1);
        let inn = (r - 2.95 + wall).max(2.55 - z);
        smax(out, -inn, 0.1)
    };
    f.add(Func(fnfn, c - V3::splat(4.2), c + V3::splat(4.2)), 0.0);
    f.add(Ring(at(POT[0], POT[1], RIM), UP, 3.0, cfg.pick(0.42, 0.55)), 0.12);
    f.add(Ring(at(POT[0], POT[1], 5.0), UP, 3.5, cfg.pick(0.24, 0.36)), 0.1);
    for a in [0.4_f64, 2.5, 4.6] {
        // feet
        let o = dir(a.cos(), a.sin(), 0.0);
        f.add(
            Tube::new(&[c + o * 2.4 - UP * 1.6, c + o * 3.0 - UP * 2.9, c + o * 3.35 - UP * 3.8], &[0.85, 0.6, 0.72], false),
            0.15,
        );
    }
    for sx in [-1.0, 1.0] {
        // ring handles
        let q = c + dir(sx * 3.55, -0.2, 1.0);
        f.add(Sphere(q, 0.6), 0.1);
        f.add(Ring(q + dir(sx * 0.42, 0.0, -0.75), dir(1.0, 0.25 * sx, 0.35 * sx).unit(), 0.8, cfg.pick(0.34, 0.5)), 0.05);
    }
    // brew
    let mut rng = Rng::new(1797);
    let kb = cfg.pick(0.05, 0.14);
    for i in 0..30 {
        let (a, r) = (2.39996 * i as f64, 2.5 * ((i as f64 + 0.5) / 30.0).sqrt());
        f.add(
            Sphere(at(c[0] + r * a.cos(), c[1] + r * a.sin(), RIM - 0.25 + 0.5 * (1.0 - r / 2.5)), rng.uniform(0.45, 0.85)),
            kb,
        );
    }
    // the brew climbs toward the newt
    let top = at(-0.75, -6.75, 9.4);
    let p = undead::spline(&[at(-0.3, -6.0, 7.2), at(0.1, -6.3, 8.4), top], 5);
    f.add(Tube::new(&p, &linspace(1.15, 0.6, p.len()).collect::<Vec<_>>(), false), 0.3);
    for _i in 0..16 {
        let q = p[rng.integers(0, p.len() as i64) as usize];
        let n = rng.normal3(0.0, 1.0).zip(v(1.0, 1.0, 0.4), |a, b| a * b).unit();
        f.add(Sphere(q + n * 0.62, rng.uniform(0.34, 0.6) + cfg.pick(0.0, 0.1)), kb);
    }
    // and runs over the rim
    for (a, ln) in [(-1.9_f64, 2.8), (-1.45, 1.7), (-0.35, 2.3), (3.4, 2.0)] {
        let o = dir(a.cos(), a.sin(), 0.0);
        let b = at(c[0], c[1], RIM);
        let qq = vec![
            b + o * 2.4 + UP * 0.1,
            b + o * 3.1 + UP * 0.42,
            b + o * 3.5 - UP * 0.4,
            b + o * (3.45 + 0.08 * ln) - UP * ln * 0.75,
            b + o * 3.72 - UP * ln,
        ];
        f.add(
            Tube::new(
                &undead::spline(&qq, 4),
                &linspace(0.0, 1.0, 17).map(|t| interp(t, &[0.0, 0.7, 1.0], &[0.6, 0.45, 0.62])).collect::<Vec<_>>(),
                false,
            ),
            0.1,
        );
    }
    f.add(Tube::new(&[LAD_A - LD * 0.5, LAD_A + LD * 5.0, LAD_B], &vec![cfg.r_haft(0.48); 3], false), 0.04); // ladle
    let s = LD.cross(dir(1.0, 0.0, 0.0)).unit();
    f.add(
        Tube::new(
            &undead::spline(&[LAD_B, LAD_B + LD * 0.8 - s * 0.3, LAD_B + LD * 0.9 - s * 1.2, LAD_B + LD * 0.1 - s * 1.5], 5),
            &vec![cfg.r_haft(0.48); 16],
            false,
        ),
        0.05,
    );
    // fire
    for a in [0.0_f64, 1.35, 3.3, 4.0, 5.4] {
        let o = dir(a.cos(), a.sin(), 0.0);
        let b = at(c[0], c[1], 0.75);
        f.add(sculpt::disc(b + o * 0.6, b + o * 4.1 + UP * 0.1, 0.62, 0.72, 0.1), 0.05);
        if !cfg.fdm {
            f.sub(Ring(b + o * 4.1 + UP * 0.1, o.unit(), 0.38, 0.09), 0.03);
        }
    }
    for i in 0..9 {
        let a = 0.35 + 2.0 * PI * i as f64 / 9.0;
        let o = dir(a.cos(), a.sin(), 0.0);
        let b = at(c[0], c[1], 0.5) + o * (2.5 + 0.4 * (i % 2) as f64);
        let w = o.cross(UP) * 0.35 * (-1.0_f64).powf(i as f64);
        f.add(
            Tube::new(
                &undead::spline(&[b, b + UP * 0.9 + w, b + UP * 1.7 + o * 0.2, b + UP * 2.5 + o * 0.35 - w], 4),
                &linspace(0.72, cfg.pick(0.36, 0.52), 13).collect::<Vec<_>>(),
                false,
            ),
            0.1,
        );
    }
}

fn jar(cfg: &Cfg, f: &mut Field, x: f64, y: f64, r: f64, h: f64, seed: u64, eyes: usize) {
    let c = at(x, y, 0.2);
    let e = cfg.pick(0.0, 0.1);
    f.add(sculpt::disc(c, c + UP * h, r, r, 0.3), 0.03);
    f.add(sculpt::disc(c + UP * (h - 0.1), c + UP * (h + 0.5), r * 0.72, r * 0.72, 0.1), 0.15);
    f.add(Ring(c + UP * (h + 0.45), UP, r * 0.72, 0.26 + e), 0.05);
    f.add(sculpt::disc(c + UP * (h + 0.4), c + UP * (h + 1.25), r * 0.55, r * 0.64, 0.1), 0.04);
    let mut rng = Rng::new(seed);
    if eyes != 0 {
        // eyeballs pressed against the glass
        for i in 0..eyes {
            let a = 2.4 * i as f64 + 3.6;
            let o = dir(a.cos(), a.sin(), 0.0);
            let q = c + o * (r - 0.12) + UP * (0.65 + (h - 1.3) * modulo(i as f64 * 0.618, 1.0));
            f.add(Sphere(q, 0.52), 0.05);
            if !cfg.fdm {
                f.sub(Sphere(q + o * 0.55, 0.2), 0.03);
            }
        }
    } else {
        for _i in 0..3 {
            let a = rng.uniform(0.0, 6.28);
            let o = dir(a.cos(), a.sin(), 0.0);
            f.add(
                Tube::new(
                    &undead::spline(
                        &[
                            c + o * r + UP * 0.5,
                            c + o * (r + 0.05) + UP * h * 0.45 + o.cross(UP) * 0.3,
                            c + o * r + UP * (h - 0.5) - o.cross(UP) * 0.2,
                        ],
                        4,
                    ),
                    &vec![0.36; 9],
                    false,
                ),
                0.08,
            );
        }
        f.add(Ring(c + UP * (h - 0.05), UP, r * 0.95, 0.27 + e), 0.06);
    }
}

fn ground(cfg: &Cfg, f: &mut Field, r_top: f64) {
    let (n1, n2, n3) = (Noise2::new(3.4, 41), Noise2::new(1.2, 8), Noise2::new(0.55, 5));
    let fnfn = move |q: V3| {
        let (x, y) = (q[0], q[1]);
        let r = x.hypot(y);
        let top = 0.35 + 0.22 * n1.at(x, y) + 0.1 * n2.at(x, y) + 0.04 * n3.at(x, y);
        let p = ((x + 8.2) / 1.25).hypot((y - 3.4) / 1.7); // puddle
        let w = ((1.7 - p) / 0.4).clamp(0.0, 1.0);
        let top = top * (1.0 - w) + w * (0.0 + 0.09 * (4.5 * p).cos()) + 0.18 * (-((p - 1.9) / 0.25).powi(2)).exp();
        let e = (x - POT[0]).hypot(y - POT[1]);
        let top = top + 0.25 * (-((e - 4.4) / 0.5).powi(2)).exp(); // raked ash round the fire
        let top = top - 0.55 * ((r - r_top + 1.0) / 0.9).clamp(0.0, 1.0).powi(2);
        (0.7 * (q[2] - H - top)).max(r - r_top - 1.0)
    };
    f.add(Func(fnfn, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 1.6)), 0.0);
    // stone with the one-eyed toad
    f.add(
        Union(
            vec![
                Box::new(Ellipsoid(at(-7.7, -3.4, 0.4), v(2.5, 2.2, 1.0), M3::ID)),
                Box::new(Ellipsoid(at(-8.4, -2.3, 0.3), v(1.6, 1.6, 0.8), M3::ID)),
            ],
            0.4,
        ),
        0.15,
    );
    f.apply_ops(&townsfolk::frog_ops(
        cfg,
        &Local { c: at(-7.6, -3.5, 1.2), r: rot(0.0, 0.0, 38.0), s: 1.12 },
        1,
        cfg.choose(26, 0),
        0.12,
        5,
    ));
    jar(cfg, f, 7.4, -4.4, 1.35, 2.9, 2, 9);
    jar(cfg, f, 8.9, -1.3, 1.25, 2.1, 5, 0);
    jar(cfg, f, 7.0, 0.4, 1.05, 3.4, 7, 0);
    for (x, y, h, tx) in [(6.9, 7.2, 1.0, 0.5), (8.3, 6.0, 0.75, 0.8), (7.9, 7.6, 0.6, 0.2)] {
        f.apply_ops(&townsfolk::mushroom_ops(cfg, at(x, y, 0.2), dir(tx * 0.3, 0.15, 1.0).unit(), 1.25 * h + 0.35, 0.9, 1.0));
    }
    let r = cfg.pick(0.36, 0.54); // marsh grass
    let mut rng = Rng::new(23);
    for (x, y) in [(-6.2, 7.8), (-9.2, 6.0), (9.9, 3.2), (-10.4, -0.6), (5.2, -9.2)] {
        for _i in 0..cfg.choose(6, 3) {
            let a = rng.uniform(0.0, 6.28);
            let o = dir(a.cos(), a.sin(), 0.0);
            let h = rng.uniform(1.8, 3.4);
            let b = at(x, y, 0.1) + o * 0.45;
            let e = b + o * rng.uniform(0.3, 0.9) + UP * h;
            f.add(Tube::new(&[b, (b + e) / 2.0 + UP * 0.25 - o * 0.1, e], &[r * 1.15, r * 1.05, r * 0.95], false), 0.12);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut st = State::default();
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 32.0), cfg.vox(0.125));
    ground(cfg, &mut f, r_top);
    clothes(cfg, &mut f);
    arms(cfg, &mut f);
    shawl_top(cfg, &mut f)?;
    book(cfg, &mut f);
    head(cfg, &mut st, &mut f)?;
    pot(cfg, &mut f);
    newt(cfg, &mut f);
    figure(place::finish(cfg, f, DIAM)?, &[("crown", st.crown)])
}
