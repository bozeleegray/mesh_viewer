//! Ferryman (#1703), Medium NPC, 25 mm base: a gaunt ferryman leaning on his punt pole, the other hand out for the fare.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
use crate::figure;
use crate::geom::M3;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::figure;
use crate::kits::human;
use crate::kits::human::Swept;
use crate::kits::parts;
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
use crate::sdf::Op;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::smax;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
const WATER: f64 = 0.35;
const DECK: f64 = 2.35;
const POLE_A: V3 = v(-9.3, 1.6, 2.95);
const POLE_B: V3 = v(-7.9, -4.4, 33.6);
const PD: V3 = v(0.04478120300476776, -0.19191944144900464, 0.9803884800686654);
const GRIP: V3 = v(-8.384176182707995, -2.324959216965742, 23.0);
const PALM: V3 = v(4.3, -8.6, 19.4);
const HS: f64 = 0.98;
const HEAD_C: V3 = v(-1.3, -2.5, 27.9);
const HEAD_R: M3 = M3([
    v(0.9708566368455311, 0.20636194860240742, 0.12186934340514748),
    v(-0.21572063295737592, 0.973997388535896, 0.06923651956680049),
    v(-0.1044126391269443, -0.09350846643097196, 0.9901283591011188),
]);
fn robe(cfg: &Cfg) -> Swept {
    Swept::new(
        &[
            [5.4, 3.9, 3.6, 0.1, 1.2],
            [8.5, 3.35, 3.0, 0.1, 1.35],
            [12.0, 2.8, 2.35, 0.0, 1.45],
            [14.4, 2.45, 1.95, -0.15, 1.35],
            [17.5, 2.7, 1.95, -0.5, 0.7],
            [20.2, 2.75, 1.75, -0.8, -0.2],
            [21.6, 1.75, 1.4, -0.95, -0.8],
            [22.8, 1.05, 1.05, -1.05, -1.3],
        ],
        Box::new(townsfolk::ragged(cfg, 6.1, 3, 0.55, 9.0, &[(0.5, 0.22, 1.7), (-2.2, 0.2, 1.4), (2.0, 0.18, 1.0)])),
        Box::new(|th: f64, z: f64| {
            ((13.5 - z) / 6.0).clamp(0.0, 1.0)
                * (0.32 * (9.0 * th + 0.9 * (2.0 * th).sin()).cos() + 0.14 * (4.0 * th + 1.0).cos())
        }),
        None,
        0.8,
        0.0,
        0.9,
    )
}
fn cape(cfg: &Cfg) -> Swept {
    Swept::new(
        &[
            [9.6, 4.3, 3.6, -0.1, 1.9],
            [12.5, 4.0, 3.3, -0.2, 1.8],
            [15.5, 3.75, 2.9, -0.4, 1.4],
            [18.3, 3.55, 2.5, -0.65, 0.6],
            [20.3, 3.15, 2.15, -0.85, -0.15],
            [21.7, 2.05, 1.7, -0.95, -0.75],
            [22.7, 1.45, 1.4, -1.05, -1.15],
        ],
        Box::new(townsfolk::ragged(cfg, 10.6, 8, 0.7, 8.0, &[(2.7, 0.2, 1.8), (-2.4, 0.16, 1.2), (1.5, 0.16, 1.0)])),
        Box::new(|th: f64, z: f64| {
            ((20.5 - z) / 8.0).clamp(0.0, 1.0)
                * (0.36 * (8.0 * th + 0.7 * (3.0 * th).sin() + 0.5).cos() + 0.15 * (3.0 * th).cos())
        }),
        Some(Box::new(|z: f64| 0.35 + 0.75 * ((21.5 - z) / 9.0).clamp(0.0, 1.0))),
        2.0,
        0.0,
        0.9,
    )
}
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

fn on_pole(z: f64) -> V3 {
    POLE_A + PD * ((H + z - POLE_A[2]) / PD[2])
}

fn legs(cfg: &Cfg, f: &mut Field) -> Vec<Op> {
    let mut fr: Vec<Op> = Vec::new();
    for (sx, hip, ankle, fwd) in [
        (1.0, at(1.4, 0.9, 10.5), at(2.2, -2.6, DECK + 1.0), v(0.25, -1.0, 0.0)),
        (-1.0, at(-1.3, 1.6, 10.5), at(-1.9, 3.4, DECK + 1.0), v(-0.75, -1.0, 0.0)),
    ] {
        let (k, a) = place::two_bone(hip, ankle, 4.2, 4.3, v(0.15 * sx, -1.0, 0.1));
        let s = (a - k).unit();
        f.add(
            Union(
                vec![
                    Box::new(Cone(hip, k, 1.35, 0.95)),
                    Box::new(Sphere(k, 1.0)),
                    Box::new(Cone(k, a, 0.92, 0.62)),
                    Box::new(Ellipsoid(k + s * 1.5 + dir(0.0, 0.35, 0.0), v(0.85, 0.85, 1.3), place::frame(s, UP))),
                ],
                0.35,
            ),
            0.3,
        );
        let (body, det) = human::bare_foot_ops(cfg, a, fwd, H + DECK - 0.12, 0.92, 1.0);
        f.apply_ops(&body);
        fr.extend(det);
    }
    fr
}

/// Wide sleeves slipping back from thin forearms.
fn arms(cfg: &Cfg, f: &mut Field) {
    let vv = dir(-1.0, 0.75, 0.0).unit();
    let vv = (vv - PD * vv.dot(PD)).unit();
    for (sx, s, hand, l1, l2, pole) in [
        (-1.0, at(-3.1, -0.1, 20.0), GRIP + vv * 0.75, 3.9, 4.2, v(-1.0, 0.2, -1.2)),
        (1.0, at(1.6, -0.5, 20.0), PALM + dir(-0.1, 1.0, -0.1), 4.6, 4.8, v(0.7, 0.4, -1.1)),
    ] {
        let (e, w) = place::two_bone(s, hand, l1, l2, pole);
        let d = (w - e).unit();
        f.add(Union(vec![Box::new(Sphere(s, 1.45)), Box::new(Cone(s, e, 1.35, 1.15))], 0.3), 0.5);
        f.add(Cone(e, w, 0.85, 0.6), 0.2); // forearm
        // sleeve: flared, hanging below the arm, hollow at the cuff
        let c = e + d * 1.9;
        let dn = (-UP + d * UP.dot(d)).unit();
        f.add(
            Union(
                vec![
                    Box::new(Sphere(e, 1.2)),
                    Box::new(Cone(e, c, 1.15, 1.45)),
                    Box::new(Cone(e + dn * 0.2, c + dn * 1.1, 1.0, 0.95)),
                ],
                0.4,
            ),
            0.25,
        );
        f.sub(
            Union(
                vec![
                    Box::new(Cone(c + d * 2.0, c + d * 1.25, 0.95, 0.8)),
                    Box::new(Cone(c + d * 2.1 + dn * 1.0, c + d * 1.25 + dn * 0.7, 0.5, 0.4)),
                ],
                0.4,
            ),
            0.12,
        );
        f.add(Cone(e, w, 0.74, 0.58), 0.12);
        for (t, r) in [(0.35, 0.22), (0.62, 0.2), (0.86, 0.2)] {
            let p = s + (e - s) * t;
            f.sub(Ring(p, ((e - s).unit() + d * 0.35).unit(), 1.42, r), 0.2);
        }
        if sx < 0.0 {
            f.add(Cone(w, GRIP + vv * 0.9, 0.6, 0.55), 0.15);
            f.apply_ops(&human::grip_ops(cfg, GRIP, PD, vv, 0.55, 1.0, 1.0, 245.0, true));
        } else {
            f.apply_ops(&figure::open_hand_ops(
                cfg,
                PALM,
                v(0.08, -1.0, 0.12).unit(),
                v(0.12, 0.1, 1.0),
                cfg.pick(1.6, 1.45),
                0.22,
                0.22,
            ));
        }
    }
}

fn clothes(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let fd = cfg.fdm;
    f.add(cape(cfg), 0.06);
    // rolled collar and the cord that closes the cape
    let nn = linspace(28.0, 332.0, 22).map(|a| Ok(cape(cfg).touch(f, a, 21.5, 6.5)?.0)).collect::<Result<Vec<_>>>()?;
    f.add(
        Tube::new(
            &undead::spline(
                &nn.iter()
                    .copied()
                    .enumerate()
                    .map(|(i, p)| p + dir(0.0, 0.0, 0.25 * (3.0 * i as f64).sin()))
                    .collect::<Vec<_>>(),
                3,
            ),
            &vec![0.62; 64],
            false,
        ),
        0.15,
    );
    f.add(
        Tube::new(
            &undead::spline(&[nn[0], (nn[0] + nn[nn.len() - 1]) / 2.0 + dir(0.0, -0.35, -0.35), nn[nn.len() - 1]], 5),
            &vec![cfg.pick(0.34, 0.5); 11],
            false,
        ),
        0.06,
    );
    // belt: a rope, on the robe where the cape is open
    let pts = linspace(-50.0, 50.0, 17).map(|a| Ok(robe(cfg).touch(f, a, 13.9, 3.6)?.0)).collect::<Result<Vec<_>>>()?;
    let r = cfg.pick(0.42, 0.58);
    f.add(Tube::new(&pts, &vec![r; 17], false), 0.05);
    if !fd {
        f.apply_ops(&parts::rope(&pts, r));
    }
    let (q, n) = robe(cfg).touch(f, 4.0, 13.9, 4.0)?;
    f.add(Sphere(q + n * 0.05, 0.75), 0.08);
    for (x, l) in [(-0.55, 3.2), (0.35, 2.5)] {
        let e = f.surface_point(robe(cfg).axis(13.9 - l), dir(x * 0.3, -1.0, 0.0), 6.0).ok_or("no surface here")?;
        f.add(
            Tube::new(
                &undead::spline(&[q, q + n * 0.3 + dir(x * 0.6, 0.0, -1.0), e + dir(x, -0.15, 0.0)], 5),
                &vec![r * 0.95; 11],
                false,
            ),
            0.08,
        );
        f.add(Sphere(e + dir(x, -0.15, 0.0), r * 1.35), 0.06);
    }
    // coin pouch by his left hip
    let (q, n) = robe(cfg).touch(f, 42.0, 13.3, 4.0)?;
    let c = q + n * 0.75 - UP * 1.3;
    f.add(
        Union(
            vec![Box::new(Ellipsoid(c, v(1.15, 1.0, 1.3), M3::ID)), Box::new(Cone(c + UP * 0.9, c + UP * 1.7, 0.6, 0.75))],
            0.35,
        ),
        0.12,
    );
    f.add(Ring(c + UP * 1.2, UP, 0.62, cfg.pick(0.25, 0.4)), 0.05);
    if !fd {
        for a in 0..6 {
            let t = a as f64 * PI / 3.0;
            f.sub(
                Cone(c + dir(t.cos() * 0.75, t.sin() * 0.75, 1.0), c + dir(t.cos() * 1.2, t.sin() * 1.05, 0.0), 0.14, 0.06),
                0.1,
            );
        }
    }
    // hook knife on his right hip: handle up, blade curling forward
    let (q, n) = robe(cfg).touch(f, -40.0, 13.5, 4.0)?;
    let a = q + n * 0.45;
    let t = n.cross(UP).unit();
    f.add(Cone(a + UP * 1.3, a - UP * 0.7, cfg.pick(0.42, 0.56), cfg.pick(0.36, 0.52)), 0.06);
    let aa = linspace(0.0, 1.0, 9).collect::<Vec<_>>();
    let b = aa
        .iter()
        .copied()
        .map(|s| a - UP * (0.8 + 2.6 * (1.9 * s).sin()) + t * 1.5 * (1.0 - (2.3 * s).cos()) + n * 0.05)
        .collect::<Vec<_>>();
    f.add(Tube::new(&b, &linspace(cfg.pick(0.5, 0.6), cfg.pick(0.34, 0.5), 9).collect::<Vec<_>>(), false), 0.1);
    // patches
    townsfolk::patch(cfg, f, &cape(cfg), 150.0, 16.3, 1.35, 1.15, 12.0, 0.05);
    townsfolk::patch(cfg, f, &cape(cfg), 208.0, 13.6, 1.15, 1.4, -18.0, 0.05);
    townsfolk::patch(cfg, f, &cape(cfg), 100.0, 13.8, 1.05, 1.2, 25.0, 0.05);
    townsfolk::patch(cfg, f, &robe(cfg), 14.0, 9.6, 1.0, 1.1, -10.0, 0.05);
    Ok(())
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(at(-1.05, -1.0, 21.6), l.p(v(0.0, 0.35, -1.2)), 0.95, 0.85), 0.3);
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 0.82, 1.0, true);
    f.apply_ops(&body);
    for sx in [-1.0, 1.0] {
        // hollow cheeks and sunk eyes
        f.sub(l.ball(v(sx * 1.3, -1.5, -1.15), v(0.42, 0.5, 0.62)), 0.35);
        f.sub(l.ball(v(sx * 0.65, -2.15, -0.35), v(0.42, 0.25, 0.14)), 0.15);
    }
    f.apply_ops(&det);
    f.add(l.cone(v(0.0, -2.2, 0.15), v(0.0, -2.85, -0.65), 0.27, 0.36), 0.1); // beaked nose
    f.add(l.sphere(v(0.0, -2.72, -0.85), 0.3), 0.08);
    for sx in [-1.0, 1.0] {
        // bushy brows
        f.add(
            Tube::new(
                &[l.p(v(sx * 0.25, -2.35, 0.42)), l.p(v(sx * 0.8, -2.2, 0.62)), l.p(v(sx * 1.35, -1.75, 0.38))],
                &vec![cfg.pick(0.24, 0.4); 3],
                false,
            ),
            0.1,
        );
    }
    // thin beard: a few long strands from the chin, moustache ends hanging beside the mouth
    let (r0, r1) = cfg.choose((0.42, 0.34), (0.6, 0.52));
    for (x, y, ln) in cfg
        .choose(
            vec![(-0.5, -1.7, 2.5), (-0.2, -2.0, 3.6), (0.15, -2.05, 4.1), (0.5, -1.75, 2.9), (0.0, -1.7, 3.3)],
            vec![(-0.3, -1.85, 2.9), (0.25, -1.9, 3.6)],
        )
        .into_iter()
    {
        let a = l.p(v(x, y, -2.0));
        f.add(
            Tube::new(
                &undead::spline(
                    &[
                        a + UP * 0.3,
                        a + dir(x * 0.2, -0.45, -ln * 0.4),
                        a + dir(-x * 0.5 - 0.1, -0.35, -ln * 0.75),
                        a + dir(-x * 0.2 + 0.25, -0.6, -ln),
                    ],
                    5,
                ),
                &linspace(r0, r1, 16).collect::<Vec<_>>(),
                false,
            ),
            0.1,
        );
    }
    for sx in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &undead::spline(
                    &[
                        l.p(v(sx * 0.1, -2.45, -1.15)),
                        l.p(v(sx * 0.65, -2.3, -1.4)),
                        l.p(v(sx * 0.95, -2.05, -2.2)),
                        l.p(v(sx * 0.85, -2.1, -3.0)),
                    ],
                    5,
                ),
                &linspace(r1, r1 * 0.95, 16).collect::<Vec<_>>(),
                false,
            ),
            0.08,
        );
        // lank hair from under the hat
        for (y, x, ln) in [(0.6, 1.75, 3.4), (1.3, 1.6, 4.0), (-0.1, 1.85, 2.6)].into_iter().take(cfg.choose(3, 1)) {
            let a = l.p(v(sx * x, y, 0.2));
            f.add(
                Tube::new(
                    &undead::spline(&[a, a + dir(sx * 0.35, 0.05, -ln * 0.5), a + dir(sx * 0.1, 0.25, -ln)], 5),
                    &linspace(0.55, cfg.pick(0.5, 0.66), 11).collect::<Vec<_>>(),
                    false,
                ),
                0.35,
            );
        }
    }
    for x in cfg.choose(vec![-1.0, -0.2, 0.7], vec![]).into_iter() {
        let a = l.p(v(x, 2.0, 0.0));
        f.add(
            Tube::new(
                &undead::spline(&[a, a + dir(x * 0.1, 0.35, -1.6), a + dir(x * 0.25, 0.1, -3.2)], 5),
                &linspace(0.7, 0.55, 11).collect::<Vec<_>>(),
                false,
            ),
            0.3,
        );
    }
    f.add(l.ball(v(0.0, 1.05, -0.7), cfg.choose(v(1.75, 1.5, 2.3), v(2.0, 1.75, 2.5))), 0.3); // hair matted on the neck
    // reed hat: a shallow cone of radial reeds held by hoops, its rim frayed
    let g = Local { c: l.p(v(0.0, 0.1, 0.7)), r: HEAD_R * rot(-20.0, 6.0, 0.0), s: 1.0 };
    let n_r = cfg.choose(38, 22) as f64;
    let mut rng = Rng::new(17);
    let mut fray = rng.uniforms(-0.3, 0.2, (n_r + 1.0) as usize).into_iter().map(|t| t * cfg.pick(1.0, 0.0)).collect::<Vec<_>>();
    for i in [6, 7, 19] {
        fray[i] -= cfg.pick(0.9, 0.0);
    }
    let t = cfg.pick(0.6, 0.86);
    let hat = {
        let cfg = *cfg;
        let fray = fray.clone();
        move |p: V3| {
            let V3([x, y, z]) = g.r.inv(p - g.c);
            let (r, a) = (x.hypot(y), (y.atan2(x) / (2.0 * PI) + 0.5) * n_r);
            let i = a.floor().clamp(0.0, n_r);
            let s = (PI * a).sin().abs();
            let mid = 3.05 - 0.62 * r + 0.012 * r * r - 0.9 * (-r / 0.5).exp() * 0.4;
            let mid = mid + cfg.pick(0.14, 0.1) * (s - 0.6) * (r / 2.5).clamp(0.0, 1.0);
            let sag = 0.35 * (y.atan2(x) * 2.0 + 0.7).cos() * ((r - 3.0) / 2.0).clamp(0.0, 1.0);
            smax(
                0.78 * ((z - mid - sag).abs() - t),
                0.85 * (r - 0.5 * (z - mid - sag) - 5.0 - fray[i as usize] + cfg.pick(0.25, 0.1) * (1.0 - s)),
                0.3,
            )
        }
    };
    let c = g.p(v(0.0, 0.0, 0.8));
    f.add(Func(hat, c - V3::splat(6.6), c + V3::splat(6.6)), 0.0);
    f.add(g.cone(v(0.0, 0.0, 0.3), v(0.0, 0.0, 1.9), 2.3, 1.5), 0.3); // filled under the crown
    f.add(g.cone(v(0.0, 0.0, 1.4), v(0.0, 0.0, 3.35), 1.2, 0.55), 0.3);
    f.add(g.sphere(v(0.0, 0.0, 3.45), 0.62), 0.08);
    for r in [2.3_f64, 4.2] {
        // hoops
        let aa = linspace(0.0, 2.0 * PI, 41).collect::<Vec<_>>();
        let z = |a: f64| 3.05 - 0.62 * r + 0.012 * r * r + 0.35 * (2.0 * a + 0.7).cos() * ((r - 3.0) / 2.0).max(0.0).min(1.0) + t;
        f.add(
            Tube::new(
                &aa.iter().copied().map(|a| g.p(v(r * a.cos(), r * a.sin(), z(a)))).collect::<Vec<_>>(),
                &vec![cfg.pick(0.27, 0.36); 41],
                false,
            ),
            0.05,
        );
    }
    st.crown = g.p(v(0.0, 0.0, 4.05))[2] - H;
    // chin cord
    f.add(
        Tube::new(
            &undead::spline(
                &[
                    l.p(v(-1.75, -0.6, 0.6)),
                    l.p(v(-1.45, -0.95, -1.2)),
                    l.p(v(-0.55, -1.5, -2.5)),
                    l.p(v(0.55, -1.5, -2.5)),
                    l.p(v(1.45, -0.95, -1.2)),
                    l.p(v(1.75, -0.6, 0.6)),
                ],
                5,
            ),
            &vec![cfg.pick(0.27, 0.4); 26],
            false,
        ),
        0.05,
    );
}

fn pole(cfg: &Cfg, f: &mut Field) {
    let n = 18;
    let p = (0..n + 1)
        .map(|i| {
            POLE_A
                + (POLE_B - POLE_A) * i as f64 / n as f64
                + dir(0.1 * (i as f64 * 1.3).sin(), 0.1 * (i as f64 * 0.9).cos(), 0.0) * f64::from(0 < i && i < n)
        })
        .collect::<Vec<_>>();
    f.add(Tube::new(&p, &vec![cfg.r_haft(0.55); n + 1], false), 0.04);
    for z in [4.6, 9.7, 14.6, 24.3, 27.8] {
        // knots in the wood
        let c = on_pole(z);
        f.add(Ellipsoid(c, v(0.72, 0.72, 0.45), place::frame(PD, UP)), 0.2);
    }
    f.add(Sphere(POLE_B, 0.72), 0.15);
    for i in 0..4 {
        // rag binding above the hand
        f.add(Ring(on_pole(22.1 + 0.5 * i as f64), (PD + dir(0.18, 0.1, 0.0)).unit(), 0.6, 0.34), 0.06);
    }
    let e = on_pole(22.2);
    f.add(
        Tube::new(
            &undead::spline(&[e + dir(0.0, -0.5, 0.0), e + dir(-0.5, -0.9, -0.7), e + dir(-0.35, -0.8, -1.7)], 5),
            &vec![0.42; 11],
            false,
        ),
        0.08,
    );
}

/// Lantern hanging from a bent stick at the front right corner of the raft.
fn lantern(cfg: &Cfg, f: &mut Field) {
    let a = at(-3.4, -8.9, DECK - 0.4);
    let r = cfg.pick(0.5, 0.62);
    let p = undead::spline(
        &[
            a,
            a + dir(-0.5, 0.2, 3.0),
            a + dir(-1.3, 0.3, 6.3),
            a + dir(-2.9, 0.3, 8.6),
            a + dir(-4.6, 0.7, 8.5),
            a + dir(-5.1, 0.9, 7.6),
        ],
        6,
    );
    f.add(Tube::new(&p, &linspace(r * 1.25, r, p.len()).collect::<Vec<_>>(), false), 0.08);
    f.add(Tube::new(&[a + dir(-0.35, 0.1, 2.2), a + dir(0.4, -0.2, 3.3)], &[0.42, 0.42], false), 0.1); // stub of a twig
    for i in 0..3 {
        f.add(Ring(a + UP * (0.75 + 0.45 * i as f64), v(0.15 * (-1.0_f64).powf(i as f64), 0.1, 1.0).unit(), 0.68, 0.32), 0.06);
    }
    let c = p[p.len() - 1] - UP * 2.75;
    let rr = cfg.pick(0.37, 0.52);
    f.add(Ring(c + UP * 2.4, v(0.3, 1.0, 0.0).unit(), 0.62, rr), 0.05);
    f.add(sculpt::disc(c + UP * 1.2, c + UP * 1.95, 1.35, 0.45, 0.1), 0.05);
    f.add(sculpt::disc(c + UP * 1.05, c + UP * 1.35, 1.5, 1.5, 0.1), 0.05);
    f.add(sculpt::disc(c - UP * 1.75, c - UP * 1.2, 1.5, 1.35, 0.1), 0.05);
    f.add(Cone(c - UP * 1.2, c + UP * 1.1, 1.12, 1.12), 0.05); // glass
    for i in 0..4 {
        let t = PI / 4.0 + i as f64 * PI / 2.0;
        let o = dir(t.cos(), t.sin(), 0.0) * 1.15;
        f.add(Cone(c + o - UP * 1.4, c + o + UP * 1.2, rr, rr), 0.05);
    }
    if !cfg.fdm {
        // flame drawn on the glass
        for i in 0..4 {
            let t = i as f64 * PI / 2.0;
            let o = dir(t.cos(), t.sin(), 0.0) * 1.12;
            f.add(Tube::new(&[c + o - UP * 0.75, c + o - UP * 0.2, c + o * 0.95 + UP * 0.65], &[0.32, 0.36, 0.1], false), 0.06);
        }
    }
}

fn raft(cfg: &Cfg, f: &mut Field, r_top: f64) {
    let (n1, n2) = (Noise2::new(4.0, 21), Noise2::new(1.6, 6));
    let drops = vec![(POLE_A[0] + 0.3, POLE_A[1] - 0.4), (8.6, 7.6)];
    let water = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        let mut top = WATER + 0.07 * n1.at(x, y) + 0.03 * n2.at(x, y);
        for (a, b) in drops.iter().copied() {
            let e = (x - a).hypot(y - b);
            top = top + 0.17 * (e * 4.2).cos() * (-e / 2.6).exp();
        }
        let top = top - 0.5 * ((r - r_top + 1.0) / 0.9).clamp(0.0, 1.0).powi(2);
        (0.7 * (p[2] - H - top)).max(r - r_top - 1.0)
    };
    f.add(Func(water, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 1.2)), 0.0);
    for y in [-6.6, 5.8] {
        // cross logs under the planks
        f.add(Cone(at(-7.6, y, 0.75), at(7.6, y + 0.3, 0.75), 0.85, 0.85), 0.1);
        for sx in [-1.0, 1.0] {
            f.sub(Ring(at(sx * 8.42, y + (if sx > 0.0 { 0.3 } else { 0.0 }), 0.75), v(1.0, 0.0, 0.0).unit(), 0.45, 0.1), 0.03);
        }
    }
    let mut rng = Rng::new(44);
    let ends = vec![(-7.4, 6.6), (-9.0, 8.3), (-10.2, 9.0), (-9.6, 9.6), (-8.8, 8.2), (-7.2, 7.4)];
    let w: f64 = 2.35;
    for (i, (y0, y1)) in ends.iter().copied().enumerate() {
        // planks with grain, worn ends and nail heads
        let x = (i as f64 - 2.5) * w + 0.1;
        let p = Local {
            c: at(x, (y0 + y1) / 2.0, DECK - 0.5 + rng.uniform(-0.07, 0.07)),
            r: rot(rng.uniform(-0.5, 0.5), rng.uniform(-2.0, 2.0), rng.uniform(-1.2, 1.2)),
            s: 1.0,
        };
        let (ln, ph, nk) = ((y1 - y0) / 2.0, rng.uniform(0.0, 6.0), rng.uniform(-ln(y0, y1), ln(y0, y1)));
        let plank = {
            let cfg = *cfg;
            move |q: V3| {
                let V3([u, vv, h]) = p.r.inv(q - p.c);
                let ring = (u - 0.3).hypot((vv - nk) * 0.35); // grain flowing round a knot
                let g =
                    if cfg.fdm { 0.0 } else { 0.07 * (8.5 * u + 0.8 * (0.7 * vv + ph).sin() + 2.2 * (-ring / 0.5).exp()).sin() };
                let edge = vv.abs() - ln + 0.25 * (3.1 * u + ph).sin() + 0.12 * (7.0 * u + 2.0 * ph).sin();
                smax(smax(u.abs() - w / 2.0 + 0.11, edge, 0.2), h.abs() - 0.52 + g, 0.12)
            }
        };
        f.add(Func(plank, p.c - dir(1.8, ln + 1.0, 1.4), p.c + dir(1.8, ln + 1.0, 1.4)), 0.03);
    }
    let r = cfg.pick(0.4, 0.55);
    for y in [-6.6, 5.9] {
        // lashings: rope over every joint, crossed, down round the logs
        for i in 0..5 {
            let x = (i as f64 - 2.0) * w + 0.1;
            for s in [-1.0, 1.0] {
                let qq = undead::spline(
                    &[
                        at(x - 0.75 * s, y - 1.25, DECK - 0.35),
                        at(x - 0.55 * s, y - 0.8, DECK + 0.12),
                        at(x + 0.55 * s, y + 0.8, DECK + 0.12),
                        at(x + 0.75 * s, y + 1.25, DECK - 0.35),
                    ],
                    4,
                );
                f.add(Tube::new(&qq, &vec![r; qq.len()], false), 0.04);
            }
        }
    }
    // reeds and cattails behind the raft
    let rr = cfg.pick(0.46, 0.6);
    for (x, y, h, lx, ly, cat) in [
        (8.3, 5.9, 15.5, 1.1, -0.2, 1.0),
        (7.1, 7.7, 19.0, -0.9, 0.6, 1.0),
        (9.4, 4.0, 10.5, 0.7, -0.9, 0.0),
        (5.9, 9.2, 13.0, 0.9, 0.5, 0.0),
        (8.6, 7.0, 8.0, 0.6, 1.0, 0.0),
    ]
    .into_iter()
    .take(cfg.choose(5, 4))
    {
        let a = at(x, y, 0.0);
        let p = undead::spline(&[a, a + dir(0.0, 0.0, h * 0.4), a + dir(lx * 0.35, ly * 0.35, h * 0.75), a + dir(lx, ly, h)], 5);
        f.add(Tube::new(&p, &linspace(rr * 1.25, rr, p.len()).collect::<Vec<_>>(), false), 0.1);
        if cat != 0.0 {
            let d = (p[p.len() - 1] - p[p.len() - 3]).unit();
            f.add(Cone(p[p.len() - 1] - d * 2.9, p[p.len() - 1] - d * 0.7, 0.9, 0.9), 0.05);
            f.add(Cone(p[p.len() - 1], p[p.len() - 1] + d * 0.8, rr, cfg.pick(0.32, 0.5)), 0.05);
        }
        for (s, t0, lf) in [(1.0, 0.1, 0.5), (-1.0, 0.25, 0.42)] {
            // blades
            let b = p[(t0 * (p.len() as f64 - 1.0)) as usize];
            let o = if x < 9.0 { dir(s * 0.9, -0.4 * s, 0.0).unit() } else { dir(-0.6, s * 0.8, 0.0).unit() };
            let qq = undead::spline(&[b, b + o * 0.9 + UP * h * lf * 0.6, b + o * 1.7 + UP * h * lf], 6);
            for e in [-0.3, 0.0, 0.3] {
                f.add(
                    Tube::new(
                        &qq.iter().copied().map(|t| t + o.cross(UP) * e).collect::<Vec<_>>(),
                        &linspace(cfg.pick(0.36, 0.55), cfg.pick(0.3, 0.5), qq.len()).collect::<Vec<_>>(),
                        false,
                    ),
                    0.08,
                );
            }
        }
    }
    // lily pads, one of them on the open water in front
    for (x, y, a, q) in [(6.9, -8.0, 0.6_f64, 1.35), (9.7, -2.6, 2.4, 1.2), (-10.0, -3.9, 4.0, 1.05), (-7.3, 7.9, 1.3, 1.35)] {
        let c = at(x, y, WATER + 0.12);
        f.add(Ellipsoid(c, v(q, q, 0.42), M3::ID), 0.0);
        f.sub(
            Cone(
                c + dir(a.cos(), a.sin(), 0.0) * 0.35 + UP * 0.2,
                c + dir(a.cos(), a.sin(), 0.0) * q * 1.1 + UP * 0.2,
                0.12,
                0.35,
            ),
            0.06,
        );
    }
    f.apply_ops(&townsfolk::frog_ops(
        cfg,
        &Local { c: at(4.9, -4.9, DECK - 0.05), r: rot(0.0, 0.0, -38.0), s: 0.92 },
        2,
        0,
        0.0,
        5,
    ));
}

fn ln(a: f64, b: f64) -> f64 {
    0.35 * (b - a)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut st = State::default();
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 32.0), cfg.vox(0.125));
    raft(cfg, &mut f, r_top);
    let toes = legs(cfg, &mut f);
    f.add(robe(cfg), 0.05);
    arms(cfg, &mut f);
    clothes(cfg, &mut f)?;
    f.apply_ops(&toes);
    head(cfg, &mut st, &mut f);
    pole(cfg, &mut f);
    lantern(cfg, &mut f);
    figure(place::finish(cfg, f, DIAM)?, &[("crown", st.crown)])
}
