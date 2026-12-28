//! Wagon Driver (#1851), Medium NPC, 25 mm base: a steppe woman standing on the front board of a tent wagon, leaning her
//! whole weight back against the reins of a team of oxen that is out of sight in front of her.
use crate::Built;
use crate::Cfg;
use crate::Manifold;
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
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
/// mean ground level above the base top
const TURF: f64 = 0.55;
/// top of the deck
const DECK: f64 = 7.0;
/// top of the dash board
const DASH: f64 = 9.3;
static T: LazyLock<Local> = LazyLock::new(|| Local { c: at(-0.3, 2.0, DECK + 10.4), r: rot(-20.0, -2.0, 5.0), s: 1.0 });
/// drift of the hanging cloth in the torso frame per unit of -z
const PLUMB: V3 = v(-0.03716190669087289, 0.36397023426620234, -1.0);
const HEAD_R: M3 = M3([
    v(0.9863347480510395, -0.1562200770427064, -0.052335956242943835),
    v(0.15351474700604809, 0.9867632302347887, -0.052264231633826735),
    v(0.059807919532128086, 0.04351568665867654, 0.9972609476841365),
]);
const HEAD_C: V3 = v(-0.9472585562770068, 5.081168616251032, 31.37450492224844);
const HS: f64 = 1.0;
const ROBE: [V3; 10] = [
    v(-8.0, 3.9, 3.7),
    v(-5.5, 3.6, 3.4),
    v(-2.5, 3.2, 2.9),
    v(0.0, 2.85, 2.45),
    v(1.7, 2.35, 1.95),
    v(4.0, 2.55, 2.15),
    v(5.6, 2.8, 2.2),
    v(7.0, 2.75, 1.85),
    v(8.0, 1.75, 1.45),
    v(8.9, 1.25, 1.2),
];
const CLOAK: [V3; 8] = [
    v(-9.5, 6.3, 6.0),
    v(-6.0, 5.7, 5.2),
    v(-2.0, 4.9, 4.2),
    v(2.0, 4.3, 3.4),
    v(5.0, 4.1, 3.05),
    v(6.8, 3.75, 2.7),
    v(7.9, 2.7, 2.3),
    v(8.8, 2.0, 2.0),
];
const FISTS: Pair<V3> = Pair([v(-4.3, -1.6, 24.5), v(3.9, -3.9, 22.8)]);
const RINGS: Pair<(f64, f64)> = Pair([(-3.3, -1.5), (4.4, 6.2)]);
const RING_Y: f64 = -6.4;
const RING_Z: f64 = 10.15;
const POLE_END: V3 = v(0.3, -11.0, 6.5);
const WHIP_D: V3 = v(-0.35568677347885963, -0.21736413934819201, 0.9089773100015303);
static WHEEL: LazyLock<Local> =
    LazyLock::new(|| Local { c: at(9.0, 0.6, 5.55), r: M3([v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0), v(-1.0, 0.0, 0.0)]), s: 1.0 });
const HOOVES: [((f64, f64), f64); 4] = [((3.4, -9.9), 8.0), ((-2.6, -9.6), -10.0), ((2.0, 8.6), 5.0), ((-6.4, 7.7), 20.0)];
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

fn bump(z: f64, c: f64, w: f64) -> f64 {
    (-((z - c) / w).powi(2)).exp()
}

struct Robe {
    f: Vec<Pchip>,
    lo: V3,
    hi: V3,
}

impl Robe {
    fn new() -> Robe {
        let f_ = [1, 2]
            .into_iter()
            .map(|i| Pchip::new(ROBE.iter().map(|r| r[0]).collect::<Vec<_>>(), ROBE.iter().map(|r| r[i]).collect::<Vec<_>>()))
            .collect::<Vec<_>>();
        Robe { f: f_, lo: T.p(v(0.0, 0.0, 0.0)) - V3::splat(10.5), hi: T.p(v(0.0, 0.0, 0.0)) + V3::splat(10.5) }
    }
}

impl Prim for Robe {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let V3([x, y, z0]) = T.r.inv(p - T.c);
        let z = z0.clamp(ROBE[0][0], ROBE[ROBE.len() - 1][0]);
        let dn = (-z).clamp(0.0, 20.0);
        let (x, y) = (x - PLUMB[0] * dn, y - PLUMB[1] * dn);
        let [rx, ry]: [f64; 2] = std::array::from_fn(|i| {
            let p2 = &self.f[i];
            p2.at(z)
        });
        let (th, r) = (x.atan2(-y), x.hypot(y));
        let near = ((r - 0.8) / 0.7).clamp(0.0, 1.0);
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let low = ((0.3 - z) / 5.0).clamp(0.0, 1.0);
        let rc = rc + near * low * (0.34 * (8.0 * th + 0.8 * (2.0 * th).sin()).cos() + 0.14 * (3.0 * th + 1.0).cos());
        let rc = rc
            + near * 0.12 * (12.0 * th + 0.6 * z).cos() * ((z - 1.6) / 0.6).clamp(0.0, 1.0) * ((5.0 - z) / 2.6).clamp(0.0, 1.0); // gathers over the sash
        let rc = rc + near * 0.3 * bump(z, 5.6, 1.3) * (bump(th, 0.42, 0.42) + bump(th, -0.42, 0.42)); // bust under the cloth
        let hem = -6.6 + 5.0 * bump(th, 0.42, 0.6) + 0.2 * (5.0 * th).sin(); // thrown up over the raised thigh
        let band = ((1.05 - (z - hem)) / 0.18).clamp(0.0, 1.0);
        let rc = rc + 0.15 * near * band;
        smax(0.8 * (r - rc), (0.75 * (hem - z0)).max(z0 - ROBE[ROBE.len() - 1][0]), 0.22)
    }
}

/// Felt cloak thrown back over the shoulders: a shell with deepening folds, blown to her right at the hem.
struct Cloak {
    f: Vec<Pchip>,
    t: f64,
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

impl Cloak {
    fn new(cfg: &Cfg) -> Cloak {
        let f_ = [1, 2]
            .into_iter()
            .map(|i| Pchip::new(CLOAK.iter().map(|r| r[0]).collect::<Vec<_>>(), CLOAK.iter().map(|r| r[i]).collect::<Vec<_>>()))
            .collect::<Vec<_>>();
        let t_ = cfg.pick(0.52, 0.82);
        Cloak {
            f: f_,
            t: t_,
            lo: T.p(v(0.0, 2.0, 0.0)) - V3::splat(11.5),
            hi: T.p(v(0.0, 2.0, 0.0)) + V3::splat(11.5),
            cfg: *cfg,
        }
    }
}

impl Prim for Cloak {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let V3([x, y, z0]) = T.r.inv(p - T.c);
        let z = z0.clamp(CLOAK[0][0], CLOAK[CLOAK.len() - 1][0]);
        let dn = (-z).clamp(0.0, 20.0);
        let (x, y) = (x - PLUMB[0] * dn + 0.012 * dn.powi(2), y - PLUMB[1] * dn);
        let [rx, ry]: [f64; 2] = std::array::from_fn(|i| {
            let p2 = &self.f[i];
            p2.at(z)
        });
        let (th, r) = (x.atan2(-y), x.hypot(y));
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let low = ((5.0 - z) / 10.0).clamp(0.0, 1.0).powf(1.2);
        let rc = rc + low * (0.62 * (9.0 * th + 0.5 * (z * 0.35).sin()).cos() + 0.25 * (4.0 * th + 0.8).cos());
        let th0 = interp(z, &[-9.5, -3.0, 3.0, 6.4, 7.6, 8.8], &[1.75, 1.85, 1.95, 1.75, 0.95, 0.7]);
        let edge = (th0 - th.abs()) * r.max(1.0) * 0.8;
        let hem = -8.3 + 0.35 * (4.0 * th + 0.5).sin();
        let border = smax(edge, hem - z0, 0.4);
        let lip = self.cfg.pick(0.14, 0.1) * ((border + 0.95) / 0.15).clamp(0.0, 1.0); // bound edge
        let sheet = (r - rc).abs() - self.t - lip;
        smax(0.72 * sheet, smax(border, z0 - CLOAK[CLOAK.len() - 1][0], 0.3), 0.3)
    }
}

/// Outermost surface point round the axis of the cloth (drifting plumb below the hips) and its normal.
fn ray(f: &Field, _c: Option<f64>, deg: f64, z: f64, t_max: f64) -> Option<(V3, V3)> {
    let a = deg.to_radians();
    let dn = (-z).max(0.0);
    let q = f.surface_point(T.p(v(PLUMB[0] * dn, PLUMB[1] * dn, z)), T.r * v(a.sin(), -a.cos(), 0.0), t_max);
    match q {
        Some(q) => Some((q, human::grad(f, q))),
        None => None,
    }
}

fn rays(f: &Field, pts: &[(f64, f64)], t_max: f64) -> Vec<(V3, V3)> {
    pts.iter().filter_map(|&(a, z)| ray(f, None, a, z, t_max)).collect()
}

fn legs(cfg: &Cfg, f: &mut Field) {
    for (_sx, hip, mut ankle, r, pole, l1, l2) in [
        (-1.0, T.p(v(-1.45, 0.0, -0.4)), at(-2.9, 3.3, DECK + 2.0), rot(0.0, 0.0, -24.0), v(-0.35, -1.0, 0.1), 4.85, 4.75),
        (1.0, T.p(v(1.45, -0.2, -0.4)), at(1.9, -4.9, DASH + 2.0), rot(-13.0, 0.0, 6.0), v(0.25, -0.1, 1.0), 5.4, 5.2),
    ] {
        let (knee, ankle_new) = place::two_bone(hip, ankle, l1, l2, pole);
        ankle = ankle_new;
        let l = Local { c: ankle, r, s: 1.0 }; // boot frame: ankle at the origin, sole at z = -2.05, toe along -y
        let (th, sh) = ((knee - hip).unit(), (ankle - knee).unit());
        let ln = (ankle - knee).len();
        let fr = -((hip - knee).unit() + sh).unit();
        f.add(
            Union(
                vec![
                    Box::new(Cone(hip, knee, 1.9, 1.4)),
                    Box::new(Sphere(knee, 1.42)),
                    Box::new(Cone(knee, knee + sh * ln * 0.45, 1.4, 1.45)),
                ],
                0.5,
            ),
            0.5,
        );
        let u = fr.cross(sh).unit();
        for (ax, t0, sg, rr) in [(th, -1.0, 1.0, 0.3), (th, -2.1, 1.0, 0.28), (sh, 0.9, 1.0, 0.28), (sh, 0.5, -1.0, 0.36)] {
            let m = (fr * sg - ax * (fr * sg).dot(ax)).unit();
            let aa = linspace(-1.3, 1.3, 11).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &aa.iter()
                    .copied()
                    .map(|a| knee + ax * (t0 + 0.3 * a * a * (if t0 > 0.0 { 1.0 } else { -1.0 })))
                    .collect::<Vec<_>>(),
                &aa.iter().copied().map(|a| m * a.cos() + u * a.sin()).collect::<Vec<_>>(),
                rr,
                rr * 0.6,
                0.2,
                true,
                0.0,
                3.0,
                1.6,
            );
        }
        // felt boot: shaft with a bound top, seam down the front, turned-up toe
        let top = knee + sh * ln * 0.42;
        f.add(
            Union(
                vec![
                    Box::new(Cone(top, l.p(v(0.0, 0.05, -0.7)), 1.38, 1.1)),
                    Box::new(l.ball(v(0.0, -1.1, -1.15), v(1.08, 1.85, 0.92))),
                    Box::new(l.ball(v(0.0, -2.2, -1.2), v(1.0, 1.1, 0.8))),
                    Box::new(l.cone(v(0.0, -2.9, -1.2), v(0.0, -3.6, -0.55), 0.62, cfg.r_haft(0.46))),
                    Box::new(l.ball(v(0.0, 0.45, -1.2), v(0.98, 1.0, 0.9))),
                ],
                0.35,
            ),
            0.08,
        );
        f.add(sculpt::disc(top - sh * 0.35, top + sh * 0.55, 1.62, 1.68, 0.2), 0.06);
        let e = cfg.pick(0.28, 0.42);
        f.add(
            Union(
                [(-2.3, 1.05), (-1.7, 1.16), (-1.0, 1.1), (-0.2, 1.0), (0.45, 1.05)]
                    .into_iter()
                    .map(|(y, q)| {
                        Box::new(sculpt::disc(l.p(v(0.0, y, -1.85 - e)), l.p(v(0.0, y, -1.85 + e)), q, q, 0.12)) as Box<dyn Prim>
                    })
                    .collect::<Vec<_>>(),
                0.15,
            ),
            0.05,
        );
        for t in cfg.choose(vec![0.35, 0.8], vec![0.55]).into_iter() {
            // thong round the ankle
            f.add(Ring(ankle - sh * t, sh.unit(), 1.13, cfg.pick(0.27, 0.38)), 0.06);
        }
    }
}

fn clothes(cfg: &Cfg, f: &mut Field) {
    f.add(Robe::new(), 0.12);
    // overlapping front edge: from the collar across to her right side and down to the sash
    let front = rays(
        f,
        &[
            (14.0, 8.35),
            (2.0, 7.7),
            (-14.0, 7.0),
            (-32.0, 6.4),
            (-50.0, 5.8),
            (-60.0, 5.0),
            (-62.0, 3.8),
            (-62.0, 2.6),
            (-62.0, 1.6),
        ],
        6.5,
    );
    biped::strap(cfg, f, &front, 0.95, cfg.pick(0.32, 0.45), 0.05, false, 0, 0.28);
    if !cfg.fdm {
        for i in [2, 4, 6] {
            // knotted cloth buttons
            let (q, n) = front[i];
            f.add(Sphere(q + n * 0.3, 0.36), 0.04);
        }
    }
    // below the sash the overlap runs on down the skirt
    townsfolk::fold_path(
        f,
        &linspace(-0.3, -5.6, 14).map(|z| T.p(v(PLUMB[0] * -z, PLUMB[1] * -z, z))).collect::<Vec<_>>(),
        &linspace(-1.08, -0.75, 14).map(|a| T.r * v(a.sin(), -a.cos(), 0.0)).collect::<Vec<_>>(),
        cfg.pick(0.24, 0.32),
        cfg.pick(0.24, 0.3),
        0.08,
        true,
        0.0,
        6.0,
        1.6,
    );
    // sash: three wound turns, a knot at her right hip, two hanging ends
    let mut turns: Vec<Vec<(V3, V3)>> = Vec::new();
    for (z, w) in [(0.35, 0.1), (0.95, -0.12), (1.55, 0.08)] {
        turns.push(rays(
            f,
            &linspace(0.0, 360.0, 41).map(|a| (a, z + w * (2.0 * a).to_radians().sin())).collect::<Vec<_>>(),
            6.5,
        ));
    }
    for pp in turns.iter() {
        f.add(
            Tube::new(
                &pp.iter().copied().map(|(q, n)| q + n * 0.02).collect::<Vec<_>>(),
                &vec![cfg.pick(0.42, 0.46); pp.len()],
                false,
            ),
            0.06,
        );
    }
    let (q, n) = ray(f, None, -34.0, 0.95, 6.5).expect("a point of the surface");
    f.add(Ellipsoid(q + n * 0.15, v(0.85, 0.6, 0.75), M3::ID), 0.1);
    for (s, ln) in [(-0.35, 4.6), (0.65, 3.6)] {
        let pp =
            rays(f, &linspace(0.0, 1.0, 9).map(|t| (-34.0 + 10.0 * s * (1.0 + 0.5 * t), 0.7 - ln * t)).collect::<Vec<_>>(), 6.5)
                .into_iter()
                .map(|(p, m)| (p + m * 0.1, m))
                .collect::<Vec<_>>();
        biped::strap(cfg, f, &pp, 1.05, cfg.pick(0.42, 0.55), 0.06, false, 0, 0.28);
        if !cfg.fdm {
            let (e, m) = pp[pp.len() - 1];
            for o in [-0.36, 0.0, 0.36] {
                // fringe
                let sd = m.cross(UP).unit() * o;
                f.add(Cone(e + sd + m * 0.12, e + sd + m * 0.14 - UP * 0.95, 0.24, 0.2), 0.04);
            }
        }
    }
    f.add(Cloak::new(cfg), 0.06);
    cloak_details(cfg, f);
    // leather water flask on a baldric at her left hip
    let pp = rays(f, &[(-40.0, 7.55), (-22.0, 6.9), (-4.0, 5.9), (14.0, 4.9), (32.0, 3.8), (48.0, 2.7), (58.0, 1.8)], 6.5);
    biped::strap(cfg, f, &pp, 0.8, cfg.pick(0.3, 0.42), 0.05, false, 0, 0.28);
    let (q, n) = ray(f, None, 72.0, -0.4, 6.5).expect("a point of the surface");
    let k = Local { c: q + n * 0.75, r: M3([n.cross(UP).unit(), n, UP]), s: 1.0 };
    f.add(
        Union(
            vec![
                Box::new(k.ball(v(0.0, 0.0, -0.5), v(1.5, 0.95, 1.55))),
                Box::new(k.cone(v(0.0, 0.0, 0.7), v(0.0, 0.0, 1.6), 0.7, 0.52)),
            ],
            0.45,
        ),
        0.08,
    );
    f.add(sculpt::disc(k.p(v(0.0, 0.0, 1.5)), k.p(v(0.0, 0.0, 2.15)), 0.66, 0.6, 0.12), 0.05);
    if !cfg.fdm {
        f.add(
            Tube::new(
                &linspace(-2.4, 2.4, 25).map(|a| k.p(v(1.5 * a.sin(), 0.0, -0.5 - 1.55 * a.cos()))).collect::<Vec<_>>(),
                &vec![0.27; 25],
                false,
            ),
            0.05,
        ); // welted seam
    }
    f.add(
        Tube::new(
            &undead::spline(&[k.p(v(0.0, 0.3, 1.2)), k.p(v(0.2, -0.3, 2.2)), pp[pp.len() - 1].0], 4),
            &vec![cfg.pick(0.36, 0.5); 9],
            false,
        ),
        0.08,
    );
}

fn cloak_details(cfg: &Cfg, f: &mut Field) {
    // ram's-horn scrolls appliqued on the back
    for s in [-1.0, 1.0] {
        let mut p: Vec<(f64, f64)> = Vec::new();
        for u in linspace(0.0, 1.0, 30) {
            let x: f64;
            let z: f64;
            if u < 0.35 {
                (x, z) = (0.35 + 0.3 * u, -2.6 + 14.0 * u);
            } else {
                let a = (u - 0.35) / 0.65 * 1.55 * 2.0 * PI;
                let rr = 1.55 - 1.05 * (u - 0.35) / 0.65;
                (x, z) = (2.0 - rr * a.cos(), 2.3 + rr * a.sin());
            }
            p.push((180.0 + s * (x / 4.3).to_degrees(), z));
        }
        let qq = rays(f, &p, 6.5);
        f.add(
            Tube::new(
                &qq.iter().copied().map(|(q, n)| q + n * 0.03).collect::<Vec<_>>(),
                &vec![cfg.pick(0.33, 0.42); qq.len()],
                false,
            ),
            0.06,
        );
    }
    let (q, _n) = ray(f, None, 180.0, 4.7, 6.5).expect("a point of the surface");
    f.add(Ellipsoid(q, v(0.65, 0.4, 0.8), M3::ID), 0.06);
    // rolled felt collar and the cord that closes it, with a round brooch
    let p =
        rays(f, &linspace(48.0, 312.0, 27).map(|a| (a, 8.35 + 0.35 * (a - 180.0).to_radians().cos())).collect::<Vec<_>>(), 4.0);
    f.add(Tube::new(&p.iter().copied().map(|(q, _)| q).collect::<Vec<_>>(), &vec![cfg.pick(0.55, 0.6); p.len()], false), 0.15);
    let p = rays(f, &linspace(-56.0, 56.0, 9).map(|a| (a, 7.5)).collect::<Vec<_>>(), 4.0);
    f.add(
        Tube::new(&p.iter().copied().map(|(q, n)| q + n * 0.12).collect::<Vec<_>>(), &vec![cfg.pick(0.33, 0.45); p.len()], false),
        0.05,
    );
    let (q, n) = ray(f, None, 0.0, 7.5, 4.0).expect("a point of the surface");
    f.add(sculpt::disc(q - n * 0.4, q + n * 0.32, 0.82, 0.75, 0.12), 0.04);
    f.add(Sphere(q + n * 0.3, 0.38), 0.05);
}

fn arms(cfg: &Cfg, f: &mut Field) {
    for (sx, l1, l2, pole) in [(-1.0, 4.5, 4.5, v(-1.0, 0.7, -0.3)), (1.0, 4.6, 4.6, v(1.0, 0.2, -0.6))] {
        let (s, hand) = (T.p(v(sx * 2.75, 0.0, 6.7)), FISTS[sx]);
        let (e, w) = place::two_bone(s, hand, l1, l2, pole);
        let (d, b) = ((w - e).unit(), (e - s).unit());
        let w = w - d * 1.05;
        f.add(
            Union(
                vec![
                    Box::new(Sphere(s, 1.4)),
                    Box::new(Cone(s, e, 1.4, 1.2)),
                    Box::new(Sphere(e, 1.2)),
                    Box::new(Cone(e, w, 1.2, 0.95)),
                ],
                0.35,
            ),
            0.35,
        );
        let inn = ((s - e).unit() + d).unit();
        let u = d.cross(inn).unit();
        for (ax, t0, rr) in [(b, -0.8_f64, 0.3), (b, -1.7, 0.26), (d, 0.8, 0.3), (d, 1.7, 0.26)] {
            // sleeve creases
            let m = (inn - ax * inn.dot(ax)).unit();
            let aa = linspace(-1.7, 1.7, 13).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &aa.iter().copied().map(|a| e + ax * (t0 + 0.2 * a * a * t0.signum())).collect::<Vec<_>>(),
                &aa.iter().copied().map(|a| m * a.cos() + u * a.sin()).collect::<Vec<_>>(),
                rr,
                rr * 0.5,
                0.18,
                true,
                0.0,
                2.6,
                1.6,
            );
        }
        f.add(sculpt::disc(w - d * 1.0, w + d * 0.15, 1.12, 1.35, 0.2), 0.06); // turned hoof-shaped cuff
        f.add(Cone(w, hand - d * 0.3, 0.62, 0.62), 0.12);
        let ax = if sx < 0.0 { WHIP_D } else { (hand - at(5.3, RING_Y, RING_Z)).unit() };
        f.apply_ops(&human::grip_ops(cfg, hand, ax, (w - hand).unit(), 0.55, 1.08, 1.0, 245.0, true));
    }
}

fn reins(cfg: &Cfg, f: &mut Field) {
    let r = cfg.pick(0.44, 0.56);
    for sx in [-1.0, 1.0] {
        let h = FISTS[sx];
        for (i, x) in [RINGS[sx].0, RINGS[sx].1].into_iter().enumerate() {
            let g = at(x, RING_Y, RING_Z);
            let o = v(0.35 * (if i != 0 { 1.0 } else { -1.0 }), 0.0, 0.0);
            let p = {
                let mut all: Vec<V3> = linspace(0.0, 1.0, 8).map(|t| (h + o * 0.4).lerp(g, t)).collect::<Vec<_>>();
                all.extend(
                    undead::spline(&[g, g + v((POLE_END[0] - x) * 0.12, -0.75, -0.9), POLE_END + v(x * 0.06, 0.0, 0.3)], 6)[1..]
                        .to_vec(),
                );
                all
            };
            f.add(Tube::new(&p, &vec![r; p.len()], false), 0.05);
        }
    }
    // spare ends of the left-hand reins, looped out of the fist
    let h = FISTS[1.0];
    let p = undead::spline(
        &[h, h + v(0.5, 0.2, 1.4), h + v(1.7, 0.6, 1.3), h + v(2.3, 1.0, -1.0), h + v(2.1, 1.0, -4.2), h + v(2.6, 1.0, -6.2)],
        6,
    );
    f.add(
        Tube::new(
            &p,
            &{
                let mut all: Vec<f64> = vec![r + 0.03; p.len() - 1];
                all.extend(vec![r + 0.22]);
                all
            },
            false,
        ),
        0.06,
    );
}

fn whip(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let h = FISTS[-1.0];
    let (a, b) = (h - WHIP_D * 2.4, h + WHIP_D * 8.6);
    let r = cfg.r_haft(0.45);
    f.add(Cone(a, b, 0.6, r), 0.05);
    f.add(Sphere(a, 0.82), 0.08);
    for t in cfg.choose(vec![1.5, 1.95, 2.4], vec![1.7, 2.5]).into_iter() {
        // bound grip
        f.add(Ring(h + WHIP_D * t, WHIP_D.unit(), 0.52, cfg.pick(0.27, 0.36)), 0.05);
    }
    f.add(Sphere(b, 0.7), 0.08);
    let way = undead::spline(
        &[
            b,
            b + v(-0.5, 1.0, 1.5),
            b + v(-0.2, 3.6, 2.0),
            b + v(0.5, 6.3, 0.2),
            b + v(-0.2, 8.2, -3.3),
            b + v(-0.8, 8.5, -6.8),
            b + v(1.0, 8.9, -9.4),
            b + v(3.4, 9.2, -9.8),
        ],
        8,
    );
    let q = f.surface_point(T.p(v(0.0, 0.0, 2.0)), T.r * v(-0.72, 0.8, -0.1).unit(), 7.5).ok_or("no surface here")?;
    let way = undead::spline(
        &[
            way[0],
            way[8],
            way[16],
            way[24],
            way[32],
            (way[36] + q) / 2.0 + v(-0.7, 0.9, 0.7),
            q,
            q + v(0.6, 0.5, -2.0),
            q + v(-0.3, 0.8, -4.0),
        ],
        8,
    );
    let u = linspace(0.0, 1.0, way.len()).collect::<Vec<_>>();
    f.add(
        Tube::new(
            &way,
            &u.iter().copied().map(|w| interp(w, &[0.0, 1.0], &[cfg.pick(0.52, 0.6), cfg.r_haft(0.45)])).collect::<Vec<_>>(),
            false,
        ),
        0.06,
    );
    if !cfg.fdm {
        // plaited: beads crossing from side to side
        let s = common::arclen(&way);
        for (i, t) in common::arange(0.5, s[s.len() - 1] - 0.5, 0.62).enumerate() {
            let p = V3(std::array::from_fn(|k| interp(t, &s, &way.clone().iter().map(|r| r[k]).collect::<Vec<_>>())));
            let d = (V3(std::array::from_fn(|k| interp(t + 0.2, &s, &way.clone().iter().map(|r| r[k]).collect::<Vec<_>>()))) - p)
                .unit();
            let m = place::frame(d, UP);
            f.add(Ellipsoid(p + m.0[0] * (if i % 2 != 0 { 0.17 } else { -0.17 }), v(0.5, 0.5, 0.42), m), 0.04);
        }
    }
    Ok(())
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    let fd = cfg.fdm;
    f.add(Cone(T.p(v(0.0, 0.0, 7.9)), l.p(v(0.0, 0.35, -1.2)), 1.05, 1.0), 0.3);
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 0.74, 0.0, false);
    f.apply_ops(&body);
    for sx in [-1.0, 1.0] {
        // broad, wind-burned cheeks
        f.add(l.ball(v(sx * 1.05, -1.55, -0.6), v(0.66, 0.6, 0.5)), 0.3);
        f.add(l.ball(v(sx * 0.85, -1.05, -1.5), v(0.75, 0.8, 0.7)), 0.3);
    }
    // eyes and lids from the shared head; a shorter nose and no frown lines or nasolabial folds
    let low = l.p(v(0.0, 0.0, -0.75))[2];
    for o in det.iter().filter(|o| o.prim.bbox().0[2] > low).skip(1) {
        f.apply_op(o);
    }
    f.add(l.ball(v(0.0, -1.95, 0.85), v(0.95, 0.32, 0.34)), 0.25);
    for sx in [-1.0, 1.0] {
        f.add(l.ball(v(sx * 0.66, -1.93, -0.02), v(0.4, 0.33, 0.3)), 0.03);
        if !fd {
            f.add(
                Tube::new(
                    &linspace(-1.4, 1.4, 9)
                        .map(|a| l.p(v(sx * (0.66 + 0.46 * a.sin()), -2.12 + 0.26 * a.sin().powi(2), 0.04 + 0.26 * a.cos())))
                        .collect::<Vec<_>>(),
                    &vec![0.13; 9],
                    false,
                ),
                0.03,
            ); // upper lid
            f.sub(l.sphere(v(sx * 0.62, -2.32, -0.02), 0.13), 0.03);
        }
    }
    f.add(l.cone(v(0.0, -2.1, 0.15), v(0.0, -2.42, -0.6), 0.17, 0.24), 0.15);
    f.add(l.ball(v(0.0, -2.42, -0.68), v(0.36, 0.27, 0.22)), 0.1);
    // mouth open, shouting to the team: lips round it, upper teeth, tongue
    f.add(l.ball(v(0.0, -1.6, -1.6), v(0.95, 0.62, 0.8)), 0.3);
    f.add(l.ball(v(0.0, -1.95, -1.55), v(0.68, 0.38, 0.6)), 0.12);
    f.sub(l.ball(v(0.0, -2.45, -1.55), v(0.46, 0.55, 0.38)), 0.06);
    if !fd {
        f.add(l.ball(v(0.0, -2.02, -1.27), v(0.42, 0.18, 0.13)), 0.02);
    }
    f.add(l.ball(v(0.0, -1.6, -2.2), v(0.55, 0.45, 0.4)), 0.3);
    for sx in [-1.0, 1.0] {
        // straight brows, narrowed eyes
        let qq =
            undead::spline(&[l.p(v(sx * 0.32, -2.2, 0.62)), l.p(v(sx * 0.8, -2.08, 0.86)), l.p(v(sx * 1.35, -1.65, 0.62))], 4);
        f.add(Tube::new(&qq, &linspace(cfg.pick(0.18, 0.3), cfg.pick(0.12, 0.26), qq.len()).collect::<Vec<_>>(), false), 0.08);
        // hair drawn back from the temples into the braids
        let qq = undead::spline(
            &[
                l.p(v(sx * 0.5, -1.75, 1.35)),
                l.p(v(sx * 1.45, -1.15, 0.75)),
                l.p(v(sx * 1.8, -0.3, -0.5)),
                l.p(v(sx * 1.75, 0.2, -1.6)),
            ],
            5,
        );
        for o in cfg.choose(vec![0.0, 0.42], vec![0.2]).into_iter() {
            f.add(
                Tube::new(
                    &qq.iter().copied().map(|q| q + l.r * v(0.0, o, 0.0)).collect::<Vec<_>>(),
                    &vec![cfg.pick(0.34, 0.55); qq.len()],
                    false,
                ),
                0.08,
            );
        }
    }
    f.add(l.ball(v(0.0, 0.55, -0.4), v(1.85, 1.95, 1.9)), 0.2); // hair at the back
    if !fd {
        for a in linspace(105.0, 255.0, 13) {
            let d = v(a.to_radians().sin(), -a.to_radians().cos(), 0.0);
            townsfolk::fold_path(
                f,
                &linspace(0.6, -1.7, 7).map(|z| l.p(v(0.0, 0.5, z))).collect::<Vec<_>>(),
                &vec![l.r * d; 7],
                0.16,
                0.12,
                0.05,
                true,
                0.0,
                3.2,
                1.6,
            );
        }
    }
    // braids, drawn forward over the shoulders
    for (sx, pts) in [(1.0, (v(1.75, 0.2, -1.5), v(2.0, -0.7, -2.7))), (-1.0, (v(-1.75, 0.2, -1.5), v(-2.0, -0.7, -2.7)))] {
        let mut pp = [pts.0, pts.1].into_iter().map(|p| l.p(p)).collect::<Vec<_>>();
        let tail = if sx > 0.0 {
            vec![(24.0, 7.0), (27.0, 5.6), (24.0, 4.0), (22.0, 2.5)]
        } else {
            vec![(-26.0, 7.0), (-31.0, 5.6), (-29.0, 4.2), (-25.0, 3.0)]
        };
        pp.extend(rays(f, &tail, 3.3).into_iter().map(|(q, n)| q + n * 0.45));
        let qq = undead::spline(&pp, 8);
        let s = common::arclen(&qq);
        let at = |t: f64| V3(std::array::from_fn(|k| interp(t, &s, &qq.iter().map(|r| r[k]).collect::<Vec<_>>())));
        f.add(Tube::new(&qq, &vec![cfg.pick(0.5, 0.64); qq.len()], false), 0.1);
        for (i, t) in common::arange(0.2, s[s.len() - 1] - 0.7, cfg.pick(0.62, 0.95)).enumerate() {
            let d = (at(t + 0.2) - at(t)).unit();
            let out = (at(t) - T.p(v(0.0, 0.0, 5.0))).unit();
            let side = d.cross(out).unit() * (if i % 2 != 0 { 1.0 } else { -1.0 });
            f.add(
                Ellipsoid(at(t) + side * cfg.pick(0.27, 0.4), v(0.42, 0.45, 0.66), place::frame((d - side * 0.7).unit(), out)),
                0.04,
            );
        }
        let e = at(s[s.len() - 1] - 0.5);
        f.add(Sphere(e, 0.62), 0.05);
        f.add(Cone(e, at(s[s.len() - 1]) + (at(s[s.len() - 1]) - e).unit() * 0.7, 0.45, cfg.r_feature(0.36)), 0.05);
    }
    // hat: fur brim, quilted cone, knot on top
    let kk = Local { c: l.p(v(0.0, 0.2, 1.25)), r: HEAD_R * rot(-9.0, 0.0, 0.0), s: HS };
    let prof = Pchip::new(vec![0.0, 0.8, 1.8, 2.8, 3.7, 4.3], vec![2.15, 2.1, 1.75, 1.15, 0.62, 0.45]);
    let crown = {
        let cfg = *cfg;
        move |p: V3| {
            let V3([x, y, z]) = kk.r.inv(p - kk.c) / kk.s;
            let y = y / 1.06;
            let zz = z.clamp(0.0, 4.3);
            let (r, a) = (x.hypot(y), x.atan2(-y));
            let seam = (4.0 * a).sin().abs() * r / 4.0; // distance to the nearest of eight seams
            let rc = prof.at(zz) - cfg.pick(0.17, 0.12) * bump(seam, 0.0, 0.16) * ((3.4 - z) / 0.6).clamp(0.0, 1.0);
            smax(0.8 * (r - rc), (-0.3 - z).max(z - 4.3), 0.15) * HS
        }
    };
    f.add(Func(crown, kk.c - V3::splat(4.9), kk.c + V3::splat(4.9)), 0.08);
    f.add(kk.sphere(v(0.0, 0.0, 4.45), 0.66), 0.06);
    f.add(Ring(kk.p(v(0.0, 0.05, 0.35)), kk.r.0[2].unit(), 2.2 * HS, 0.68), 0.05);
    let mut rng = Rng::new(1851);
    for (z0, n0, lift) in
        cfg.choose(vec![(0.85, 15, 0.6_f64), (0.35, 17, 0.1), (-0.05, 15, -0.45)], vec![(0.35, 15, 0.0)]).into_iter()
    {
        // locks of fur, brushed round and outward
        for i in 0..n0 {
            let a = 2.0 * PI * (i as f64 + rng.uniform(-0.2, 0.2)) / n0 as f64 + z0;
            let (o, tn) = (v(a.sin(), -a.cos(), 0.0), v(a.cos(), a.sin(), 0.0));
            let p = o * (2.42 - 0.25 * lift.abs()) + v(0.0, 0.05, z0);
            f.add(
                kk.cone(
                    p,
                    p + o * 0.3 + tn * cfg.pick(0.95, 0.5) + v(0.0, 0.0, 0.75 * lift + rng.uniform(-0.2, 0.2)),
                    cfg.pick(0.48, 0.62),
                    cfg.pick(0.22, 0.5),
                ),
                cfg.pick(0.07, 0.12),
            );
        }
    }
    st.crown = kk.p(v(0.0, 0.0, 5.1))[2] - H;
}

/// Deck of planks running along x: butted boards with rounded edges, grain and uneven sawn ends.
fn plank_fn(
    cfg: &Cfg,
    _axis_len: f64,
    _axis_w: f64,
    width: f64,
    seed: u64,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    z0: f64,
    z1: f64,
    gap: f64,
) -> impl Prim + 'static {
    let grain = Noise2::new(1.0, seed);
    let mut rng = Rng::new(seed);
    let n = ((y1 - y0) / width).round_ties_even() as usize;
    let off = rng.uniforms(-0.45, 0.35, n);
    let lev = rng.uniforms(-0.1, 0.06, n);
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let i = ((p[1] - y0) / width).floor().clamp(0.0, n as f64 - 1.0);
            let vv = p[1] - y0 - (i + 0.5) * width;
            let top = z1 + H + lev[i as usize] - gap * ((vv.abs() - width / 2.0 + 0.28) / 0.28).clamp(0.0, 1.0).powi(2);
            let top = top + cfg.pick(0.09, 0.0) * grain.at(p[0] * 0.22 + 7.0 * i, p[1] * 2.2);
            let d = (p[2] - top).max(z0 + H - p[2]);
            let d = smax(d, (x0 + off[i as usize] - p[0]).max(p[0] - x1 + off[modulo(i + 1.0, n as f64) as usize]), 0.15);
            smax(d, vv.abs() * 0.0 + (y0 - p[1]).max(p[1] - y1), 0.15) * 0.8
        }
    };
    Func(fnfn, at(x0 - 0.6, y0 - 0.1, z0 - 0.1), at(x1 + 0.6, y1 + 0.1, z1 + 0.3))
}

fn wagon_ops(cfg: &Cfg) -> Vec<Op> {
    let fd = cfg.fdm;
    let ii = Local { c: at(0.0, 0.0, 0.0), r: M3::ID, s: 1.0 };
    let mut ops =
        vec![add(plank_fn(cfg, 0.0, 0.0, 2.45, 12, -7.0, 7.2, -6.7, 5.55, DECK - 1.25, DECK, cfg.pick(0.42, 0.35)), 0.0)];
    for x in [-5.2, 5.4] {
        // side sills
        ops.push(add(ii.cuboid(v(x, -0.6, DECK - 1.8), v(0.75, 5.9, 0.75), 0.15, M3::ID), 0.05));
    }
    if !fd {
        for x in [-5.2, 5.4] {
            // nail heads
            for k in 0..5 {
                for s in [-0.6, 0.6] {
                    ops.push(add(Ellipsoid(at(x, -5.5 + 2.45 * k as f64 + s, DECK - 0.02), v(0.3, 0.3, 0.17), M3::ID), 0.03));
                }
            }
        }
    }
    // axle beam and axle
    ops.push(add(ii.cuboid(v(0.6, 0.6, 5.1), v(6.6, 0.95, 0.95), 0.15, M3::ID), 0.06));
    ops.push(add(Cone(at(6.0, 0.6, 5.55), at(9.0, 0.6, 5.55), 0.75, 0.75), 0.08));
    // dash board with a cloud scroll, end posts and the rings for the reins
    ops.push(add(
        ii.cuboid(v(0.1, -6.35, (DECK + DASH) / 2.0 - 0.4), v(7.0, 0.62, (DASH - DECK) / 2.0 + 0.4), 0.18, M3::ID),
        0.04,
    ));
    ops.push(add(Cone(at(-6.8, -6.35, DASH), at(7.0, -6.35, DASH), 0.72, 0.72), 0.05));
    for x in [-6.9, 7.1] {
        ops.push(add(ii.cuboid(v(x, -6.35, DASH - 1.4), v(0.75, 0.8, 2.3), 0.15, M3::ID), 0.05));
        ops.push(add(ii.sphere(v(x, -6.35, DASH + 1.45), 0.85), 0.1));
    }
    let zc = DECK + 0.95;
    for (x0, _s) in [(-4.4, 1.0), (4.6, -1.0)] {
        for m in [-1.0, 1.0] {
            let p = linspace(0.0, 1.0, 18)
                .map(|u| {
                    at(
                        x0 + m * (0.95 + (0.75 - 0.5 * u) * (4.2 * PI * u / 1.6 + PI).cos()),
                        -6.98,
                        zc + (0.75 - 0.5 * u) * (4.2 * PI * u / 1.6).sin(),
                    )
                })
                .collect::<Vec<_>>();
            ops.push(add(Tube::new(&p, &vec![cfg.pick(0.27, 0.36); 18], false), 0.05));
        }
    }
    for x in RINGS.0.into_iter().flat_map(|(a, b)| [a, b]) {
        ops.push(add(Ring(at(x, RING_Y, RING_Z), v(0.0, 1.0, 0.0), 0.78, cfg.pick(0.34, 0.45)), 0.08));
    }
    // draught pole with its iron ring
    let (p0, p1) = (at(0.2, -2.0, 4.8), POLE_END - v(0.0, -0.5, 0.35));
    ops.push(add(Cone(p0, p1, 0.95, 0.8), 0.08));
    ops.push(add(Ring(POLE_END + v(0.0, 0.9, -0.2), (p1 - p0).unit(), 0.86, cfg.pick(0.32, 0.42)), 0.05));
    ops.push(add(Ring(POLE_END + v(0.0, 0.0, 0.25), v(1.0, 0.0, 0.0).unit(), 0.62, cfg.pick(0.36, 0.48)), 0.08));
    ops.push(add(Cone(p1, at(p1[0], -10.4, 0.2), 0.62, 0.95), 0.2));
    ops.push(add(Cone(at(0.2, 0.4, 5.0), p0, 0.95, 0.95), 0.05));
    // wheel
    let (w, rr) = (*WHEEL, 4.75);
    let _prof = |r: f64| ((r - (rr - 0.1)).abs() - 0.72).max(0.0);
    let rim = {
        let cfg = *cfg;
        move |q: V3| {
            let V3([x, y, z]) = w.r.inv(q - w.c) / w.s;
            let (r, a) = (x.hypot(y), y.atan2(x));
            let fel = cfg.pick(0.12, 0.08) * bump((2.5 * a).sin().abs() * rr / 2.5, 0.0, 0.14); // joints of the felloes
            let wood = smax((r - rr + 0.35).abs() - 0.6 + fel, z.abs() - 0.72 + fel, 0.12);
            let tyre = smax((r - rr - 0.2).abs() - 0.28, z.abs() - 0.85, 0.1);
            wood.min(tyre)
        }
    };
    ops.push(add(Func(rim, w.c - v(1.2, 5.6, 5.6), w.c + v(1.2, 5.6, 5.6)), 0.05));
    let n = cfg.choose(10, 8);
    for i in 0..n {
        let a = 2.0 * PI * (i as f64 + 0.5) / n as f64;
        let u = v(a.cos(), a.sin(), 0.0);
        ops.push(add(w.cone(u * 0.8, u * (rr - 0.6), cfg.pick(0.42, 0.55), cfg.pick(0.36, 0.52)), 0.08));
        if !fd {
            ops.push(add(w.sphere(u * 2.2, 0.47), 0.1));
        }
    }
    ops.push(add(sculpt::disc(w.p(v(0.0, 0.0, 1.0)), w.p(v(0.0, 0.0, -1.15)), 1.3, 1.1, 0.15), 0.06));
    ops.push(add(Ring(w.p(v(0.0, 0.0, -0.85)), w.r.0[2].unit(), 1.12, cfg.pick(0.27, 0.36)), 0.05));
    ops.push(add(sculpt::disc(w.p(v(0.0, 0.0, -1.0)), w.p(v(0.0, 0.0, -1.75)), 0.72, 0.6, 0.12), 0.05));
    ops.push(add(w.cone(v(0.0, -0.95, -1.45), v(0.0, 0.95, -1.45), cfg.pick(0.3, 0.45), cfg.pick(0.3, 0.45)), 0.05));
    ops
}

/// Rock under the far side of the wagon: a few planes cut from a lump, so it reads as split stone.
fn boulder_ops(cfg: &Cfg) -> Vec<Op> {
    let c = at(-4.7, 1.0, 2.0);
    let (n1, n2) = (Noise3::new(1.5, 31), Noise3::new(0.6, 32));
    let mut rng = Rng::new(3);
    let cuts = common::arange(0.0, 6.2, 0.75)
        .map(|a| (v(a.cos(), a.sin(), rng.uniform(-0.1, 0.7)).unit(), rng.uniform(3.1, 3.9)))
        .collect::<Vec<_>>();
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let (x, y, z) = (p[0] - c[0], (p[1] - c[1]) * 0.8, p[2] - c[2]);
            let mut d = (x * x + y * y + (z * 0.95).powi(2)).sqrt() - 4.4;
            for (n, o) in cuts.iter().copied() {
                d = smax(d, x * n[0] + y * n[1] + z * n[2] - o, 0.2);
            }
            let d = d.max(p[2] - H - 5.6);
            0.8 * (d + 0.14 * n1.at(p) + cfg.pick(0.05, 0.0) * n2.at(p))
        }
    };
    let mut ops = vec![add(Func(fnfn, c - v(4.8, 5.8, 4.8), c + v(4.8, 5.8, 4.8)), 0.0)];
    for (x, y, r) in [(6.0, 8.3, 1.2), (3.2, -9.0, 0.95), (-9.3, -3.6, 1.15), (-2.0, 9.7, 0.9)] {
        ops.push(add(Ellipsoid(at(x, y, TURF + 0.1), v(r, r * 0.8, r * 0.7), rot(10.0, 8.0, 40.0 * x)), 0.15));
    }
    ops
}

/// Round-bellied kettle on a hook from the front corner of the deck.
fn kettle_ops(cfg: &Cfg) -> Vec<Op> {
    let c = at(-5.6, -8.35, 3.0);
    let k = Local { c, r: rot(0.0, -7.0, 197.0), s: 0.92 };
    let prof = Pchip::new(vec![-1.7, -1.2, -0.2, 0.8, 1.4, 1.7], vec![1.2, 1.65, 1.95, 1.5, 0.95, 0.9]);
    let pot = move |p: V3| {
        let V3([x, y, z]) = k.r.inv(p - k.c) / k.s;
        smax((x.hypot(y) - prof.at(z.clamp(-1.7, 1.7))) * 0.8, (z - 1.7).max(-1.7 - z), 0.15)
    };
    let mut ops = vec![
        add(Func(pot, c - V3::splat(2.6), c + V3::splat(2.6)), 0.0),
        add(Ring(k.p(v(0.0, 0.0, 0.85)), k.r.0[2].unit(), 1.42, cfg.pick(0.24, 0.32)), 0.06),
        add(k.ball(v(0.0, 0.0, 1.75), v(1.0, 1.0, 0.42)), 0.06),
        add(k.sphere(v(0.0, 0.0, 2.3), cfg.pick(0.36, 0.5)), 0.08),
        add(
            Tube::new(
                &undead::spline(
                    &[k.p(v(-1.3, 0.0, -0.3)), k.p(v(-2.3, 0.0, 0.1)), k.p(v(-2.6, 0.0, 1.0)), k.p(v(-3.1, 0.0, 1.5))],
                    5,
                ),
                &linspace(0.62, cfg.pick(0.4, 0.5), 16).collect::<Vec<_>>(),
                false,
            ),
            0.12,
        ),
    ];
    let top = k.p(v(0.0, 0.0, 3.75));
    ops.push(add(
        Tube::new(
            &linspace(0.0, PI, 19).map(|a| k.p(v(1.35 * a.cos(), 0.0, 1.15 + 2.6 * a.sin()))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.36, 0.5); 19],
            false,
        ),
        0.08,
    ));
    ops.push(add(
        Tube::new(
            &undead::spline(
                &[top + v(0.0, -0.45, -0.15), top + v(0.0, -0.1, 0.35), top + v(0.0, 0.7, 0.5), at(-5.6, -6.6, 7.6)],
                4,
            ),
            &vec![cfg.pick(0.45, 0.55); 13],
            false,
        ),
        0.1,
    ));
    ops
}

/// Short turf with a wheel rut and cloven hoof prints; tufts of taller grass.
fn ground_ops(cfg: &Cfg, r_top: f64, seed: u64) -> Vec<Op> {
    let (n1, n2) = (Noise2::new(3.2, seed), Noise2::new(0.7, seed + 1));
    let fnfn = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let rut = ((1.35 - (x - 9.0 - 0.15 * (0.5 * y).sin()).abs()) / 0.4).clamp(0.0, 1.0);
        let ridge = bump((x - 9.0).abs(), 1.65, 0.4);
        let mut h = 0.1 * n1.at(x, y) + 0.12 * (1.0 - rut) * n2.at(x, y) - 0.4 * rut + 0.18 * ridge;
        for ((a, b), deg) in HOOVES.iter().copied() {
            let t = deg.to_radians();
            let (u, vv) = ((x - a) * t.cos() + (y - b) * t.sin(), -(x - a) * t.sin() + (y - b) * t.cos());
            for s in [-1.0, 1.0] {
                let e = (((u - s * 0.52) / 0.44).powi(2) + ((vv + 0.1 * s * u) / 0.95).powi(2)).sqrt();
                h = h - 0.4 * ((1.15 - e) / 0.4).clamp(0.0, 1.0);
            }
        }
        let top = H + TURF + h - 0.5 * ((x.hypot(y) - r_top + 1.0) / 0.9).clamp(0.0, 1.0).powi(2);
        (0.75 * (p[2] - top)).max(x.hypot(y) - r_top - 1.0)
    };
    let mut ops = vec![add(Func(fnfn, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 1.3)), 0.0)];
    let mut rng = Rng::new(seed);
    for (x, y, s) in [
        (-9.6, 2.9, 1.2),
        (-8.6, 5.9, 1.0),
        (-3.7, 8.4, 1.25),
        (0.4, 10.1, 1.0),
        (4.6, 7.3, 1.2),
        (6.6, -7.9, 1.1),
        (-9.9, -1.0, 0.95),
        (3.4, -7.6, 0.8),
        (8.0, 7.2, 0.8),
    ] {
        for i in 0..cfg.choose(8, 5) {
            let a = 2.4 * i as f64 + rng.uniform(0.0, 0.6);
            let o = v(a.cos(), a.sin(), 0.0);
            let q = 0.25 + 0.75 * (i as f64 / 8.0).sqrt();
            let p = at(x, y, 0.2) + o * 0.55 * q;
            let ht = s * rng.uniform(2.2, 3.2) * (1.15 - 0.45 * q);
            let (r0, r1) = (cfg.pick(0.44, 0.58), cfg.pick(0.3, 0.52));
            ops.push(add(
                Tube::new(&[p, p + o * 0.3 * q + UP * ht * 0.55, p + o * 1.0 * q + UP * ht], &[r0, r0 * 0.95, r1], false),
                cfg.pick(0.06, 0.15),
            ));
        }
    }
    ops
}

fn clip(f: &mut Field, r: f64, r_top: f64) -> Result<Manifold> {
    f.map(|p, d| {
        let rim = (p[0].powi(2) + p[1].powi(2)).sqrt() - (if p[2] < H + 1.0 { r_top - 0.1 } else { r - 0.1 });
        d.max(H - 0.6 - p[2]).max(rim)
    });
    f.fill_voids();
    Ok(f.to_solid()?)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1851;
    let mut st = State::default();
    let (r, _, r_top) = base_dims(DIAM);
    let h = cfg.vox(0.134);
    let mut f = Field::new(at(-r, -r, 1.0), at(r, r, 37.0), h);
    legs(cfg, &mut f);
    clothes(cfg, &mut f);
    arms(cfg, &mut f);
    head(cfg, &mut st, &mut f);
    reins(cfg, &mut f);
    whip(cfg, &mut f)?;
    let m = clip(&mut f, r, r_top)?;
    let mut g = Field::from_ops(
        &{
            let mut all: Vec<Op> = ground_ops(cfg, r_top, seed);
            all.extend(boulder_ops(cfg));
            all.extend(wagon_ops(cfg));
            all.extend(kettle_ops(cfg));
            all
        },
        h,
        0.6,
    );
    let out = bevel_base(DIAM, cfg).union(&clip(&mut g, r, r_top)?).union(&m);
    let out = largest(out);
    figure(out, &[("crown", st.crown)])
}
