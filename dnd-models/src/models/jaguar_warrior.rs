//! Jaguar Warrior (#1827), Medium NPC, 25 mm base: a temple gate guard in a full jaguar suit, his face looking out through its jaws.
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
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::sculpt;
use crate::kits::townsfolk;
use crate::kits::undead;
use crate::mesh::largest;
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
static T: LazyLock<Local> = LazyLock::new(|| Local { c: at(-0.6, 1.5, 10.4), r: rot(17.0, 3.0, -16.0), s: 1.0 });
const HEAD_R: M3 = M3([
    v(0.9972609476841365, -0.052264231633826735, 0.052335956242943835),
    v(0.04856269998221007, 0.9963879900298119, 0.06966087492121549),
    v(-0.05578769034989243, -0.06692849479912931, 0.9961969233988566),
]);
const HEAD_C: V3 = v(-1.27778468325578, -3.041587337343506, 25.054457314968047);
const HS: f64 = 1.04;
static L_H: LazyLock<Local> = LazyLock::new(|| Local { c: HEAD_C, r: HEAD_R, s: HS });
static STONE: LazyLock<Local> = LazyLock::new(|| Local { c: at(3.6, -4.7, 1.0), r: rot(-3.0, 2.0, 14.0), s: 1.0 });
const STONE_E: V3 = v(3.9, 2.9, 1.55);
const TORSO: [[f64; 4]; 8] = [
    [-2.2, 2.4, 2.1, 0.1],
    [-0.4, 2.8, 2.3, 0.1],
    [1.8, 2.5, 2.0, 0.0],
    [4.0, 2.8, 2.1, -0.05],
    [6.0, 3.35, 2.35, -0.1],
    [7.5, 3.3, 2.05, 0.05],
    [8.7, 2.3, 1.7, 0.1],
    [9.6, 1.7, 1.6, 0.0],
];
/// where the front sole rests
const STEP: V3 = v(3.729761041763099, -4.584042806406347, 5.743442905097056);
/// the club, from the fist to its tip
const C_DIR: V3 = v(-0.29768702687697807, 0.33737863046057515, 0.8930610806309343);
/// the shield's face
const SH_N: V3 = v(0.42750444410628735, -0.8957235971750783, 0.12214412688751067);
const SH_C: V3 = v(6.5, -6.0, 18.4);
const SH_R: f64 = 3.75;
/// x across, y up, z out
const SH_M: M3 = M3([
    v(0.90248103778368, 0.4307295862149382, -0.0),
    v(-0.05261108923284238, 0.11023275839262213, 0.9925123738608439),
    v(0.42750444410628735, -0.8957235971750783, 0.12214412688751067),
]);
static SH: LazyLock<Local> = LazyLock::new(|| Local { c: SH_C, r: SH_M * rot(0.0, 0.0, -12.0), s: 1.0 });
const FIST: Pair<V3> = Pair([v(-7.4, 2.6, 23.8), v(5.751867222813997, -4.432483704943613, 18.186247777946853)]);
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    leg: Pair<(V3, V3, V3, M3)>,
    arm: Pair<(V3, V3, V3)>,
    crown: f64,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

struct Torso {
    f: Vec<Pchip>,
    lo: V3,
    hi: V3,
}

impl Torso {
    fn new() -> Torso {
        let f_ = (1..4)
            .map(|i| Pchip::new(TORSO.iter().map(|r| r[0]).collect::<Vec<_>>(), TORSO.iter().map(|r| r[i]).collect::<Vec<_>>()))
            .collect::<Vec<_>>();
        Torso { f: f_, lo: T.p(v(0.0, 0.0, 3.7)) - V3::splat(7.4), hi: T.p(v(0.0, 0.0, 3.7)) + V3::splat(7.4) }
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
        smax(0.85 * (r - rc), (TORSO[0][0] - z0).max(z0 - TORSO[TORSO.len() - 1][0]), 0.2)
    }
}

fn on_torso(f: &Field, deg: f64, z: f64) -> Result<(V3, V3)> {
    let a = deg.to_radians();
    let q = f.surface_point(T.p(v(0.0, 0.0, z)), T.r * v(a.sin(), -a.cos(), 0.0), 4.6).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

/// Two muscled segments under the pelt: a to b to c, with bellies as (offset along, offset toward the flexor side, radius).
fn limb(f: &mut Field, a: V3, b: V3, c: V3, ra: f64, rb: f64, rc: f64, belly_a: V3, belly_b: V3) {
    let (u, w) = ((b - a).unit(), (c - b).unit());
    let fl = ((a - b).unit() + (c - b).unit()).unit(); // inside of the joint
    let mut parts: Vec<Box<dyn Prim>> =
        vec![Box::new(Cone(a, b, ra, rb)), Box::new(Sphere(b - fl * 0.15, rb * 1.04)), Box::new(Cone(b, c, rb, rc))];
    for (V3([t, o, r]), p, d) in [(belly_a, a, u), (belly_b, b, w)] {
        parts.push(Box::new(Ellipsoid(p + d * t + fl * o, v(r, r, r * 1.55), place::frame(d, UP))));
    }
    f.add(Union(parts, 0.35), 0.55);
    // the pelt creases across the bend
    let s = fl.cross(w).unit();
    for (p, ax, t0, rr) in [(b, w, 0.7, 0.34), (b, u, -0.7, 0.34), (b, u, -1.6, 0.26), (b, w, 1.5, 0.24)] {
        let m = (fl - ax * fl.dot(ax)).unit();
        let aa = linspace(-1.2, 1.2, 9).collect::<Vec<_>>();
        townsfolk::fold_path(
            f,
            &vec![p + ax * t0; 9],
            &aa.iter().copied().map(|t| m * t.cos() + s * t.sin()).collect::<Vec<_>>(),
            rr,
            rr * 0.6,
            0.2,
            true,
            0.0,
            3.0,
            1.6,
        );
    }
}

fn suit(st: &mut State, f: &mut Field) {
    f.add(Torso::new(), 0.0);
    for sx in [-1.0, 1.0] {
        // chest, belly line and shoulder blades read through the pelt
        f.add(Ellipsoid(T.p(v(sx * 1.4, -1.75, 6.4)), v(1.45, 0.8, 1.05), T.r), 0.3);
        f.add(Ellipsoid(T.p(v(sx * 1.6, 1.7, 6.4)), v(1.2, 0.6, 1.5), T.r), 0.4);
        let (h, k, a, _) = st.leg[sx];
        f.add(Ellipsoid(T.p(v(sx * 1.3, 1.3, -0.7)), v(1.6, 1.5, 1.7), T.r), 0.5);
        limb(f, h, k, a + (k - a).unit() * 0.5, 2.05, 1.35, 0.95, v(2.0, -0.25, 1.85), v(1.5, 0.45, 1.4));
        let (s, e, w) = st.arm[sx];
        f.add(Ellipsoid(s, v(1.75, 1.7, 1.75), M3::ID), 0.5);
        limb(f, s, e, w - (w - e).unit() * 1.35, 1.35, 1.02, 0.85, v(2.4, 0.25, 1.25), v(1.3, 0.1, 1.2));
    }
    f.sub(Cone(T.p(v(0.0, -2.65, 7.2)), T.p(v(0.0, -2.25, 2.0)), 0.25, 0.25), 0.3);
    f.sub(Cone(T.p(v(0.0, 2.5, 7.4)), T.p(v(0.0, 2.25, 2.4)), 0.25, 0.25), 0.35);
    f.add(Cone(T.p(v(0.0, 0.0, 8.4)), L_H.p(v(0.0, 0.4, -0.9)), 2.05, 2.0), 0.6); // the pelt runs unbroken from shoulders to hood
}

/// The jaguar's head as a helm: skull, brows, muzzle, ears. Its mouth is opened later, in open_jaws.
fn hood(f: &mut Field) {
    let l = *L_H;
    f.add(
        Union(
            vec![
                Box::new(l.ball(v(0.0, 0.35, 0.75), v(2.65, 2.75, 2.75))),
                Box::new(l.ball(v(0.0, 0.5, -1.2), v(2.4, 2.35, 1.9))),
                Box::new(l.ball(v(0.0, -1.5, 2.55), v(1.75, 1.6, 1.05))),
                Box::new(l.ball(v(0.0, -2.7, 2.1), v(1.4, 1.75, 0.88))),
            ],
            0.55,
        ),
        0.5,
    );
    for sx in [-1.0, 1.0] {
        f.add(l.ball(v(sx * 0.68, -3.5, 1.78), v(0.82, 0.88, 0.66)), 0.15); // whisker pads
        f.add(l.ell(v(sx * 1.3, -1.45, 3.05), v(0.75, 0.85, 0.45), rot(12.0, sx * 22.0, sx * 15.0)), 0.25); // brow
        f.add(l.ell(v(sx * 2.35, -0.95, -0.2), v(0.6, 0.95, 1.9), rot(6.0, 0.0, 0.0)), 0.35); // cheek, the hinge of the jaws
        // ear: a rounded cup
        let e = Local { c: l.p(v(sx * 1.85, 0.55, 3.15)), r: HEAD_R * rot(0.0, sx * 32.0, -sx * 18.0), s: HS };
        f.add(e.ball(v(0.0, 0.0, 0.35), v(0.98, 0.58, 1.1)), 0.15);
        f.sub(e.ball(v(0.0, -0.62, 0.55), v(0.55, 0.4, 0.66)), 0.12);
    }
}

/// Broken rings with a dot in the middle, sunk into the pelt; plain spots on the lower limbs, head and in FDM.
fn rosettes(cfg: &Cfg, st: &mut State, f: &mut Field, seed: u64) {
    let mut rng = Rng::new(seed);
    // the grid points at the surface, in random order
    let [_, ny, nz] = f.n;
    let near = (0..f.d.len())
        .filter(|&i| (f.d[i].abs() as f64) < f.h * 0.6)
        .map(|i| f.lo + v((i / (ny * nz)) as f64, (i / nz % ny) as f64, (i % nz) as f64) * f.h)
        .collect::<Vec<_>>();
    let order = rng.permutation(near.len());
    let limb_pts = {
        let mut all: Vec<(V3, V3)> = [-1.0, 1.0].into_iter().map(|s| (st.leg[s].1, st.leg[s].2)).collect::<Vec<_>>();
        all.extend([-1.0, 1.0].into_iter().map(|s| (st.arm[s].1, st.arm[s].2)).collect::<Vec<_>>());
        all
    };
    let small = |p: V3| {
        if (p - HEAD_C).len() < 4.3 * HS {
            return true;
        }
        for (a, b) in limb_pts.iter().copied() {
            let t = ((p - a).dot(b - a) / (b - a).dot(b - a)).clamp(0.0, 1.0);
            if t > 0.12 && (p - a - (b - a) * t).len() < 2.0 {
                return true;
            }
        }
        false
    };
    let fd = cfg.fdm;
    let mut sp: Vec<(V3, bool, f64)> = Vec::new();
    for i in order.into_iter().take(40000) {
        let p = near[i];
        let s = small(p);
        let gap = if s { cfg.pick(1.0, 1.5) } else { cfg.pick(1.5, 1.7) };
        if sp.iter().all(|(q, _, g)| (p - *q).len() >= (gap + g) / 2.0) {
            sp.push((p, s, gap));
        }
    }
    for (p, s, _) in sp.iter().copied() {
        let n = human::grad(f, p);
        let (u, vv, _w) = frame(n, UP);
        if s || fd {
            let r = cfg.pick(0.3, 0.42);
            f.sub(Ellipsoid(p + n * 0.06, v(r, r * rng.uniform(0.75, 1.0), 0.24), M3([u, vv, n])), 0.05);
            continue;
        }
        let (m, a0) = (rng.integers(3, 5) as usize, rng.uniform(0.0, 6.28));
        let rr = rng.uniform(0.48, 0.58);
        for i in 0..m {
            let aa = linspace(0.32, 2.0 * PI / m as f64 - 0.32, 4)
                .map(|t| a0 + 2.0 * PI * i as f64 / m as f64 + t)
                .collect::<Vec<_>>();
            f.sub(
                Tube::new(
                    &aa.iter().copied().map(|a| p + n * 0.05 + (u * a.cos() + vv * a.sin()) * rr).collect::<Vec<_>>(),
                    &vec![0.19; 4],
                    false,
                ),
                0.05,
            );
        }
        if rng.unit() < 0.6 {
            f.sub(Sphere(p + n * 0.06, 0.17), 0.04);
        }
    }
}

/// Cut the mouth open round the face, then lips, fangs, lower jaw, nose and eyes.
fn open_jaws(cfg: &Cfg, st: &mut State, f: &mut Field) -> Result<()> {
    let l = *L_H;
    let fd = cfg.fdm;
    f.sub(l.ball(v(0.0, -2.6, -0.95), v(2.1, 2.7, 2.2)), 0.15);
    let (body, det) = bandit::head_ops(
        cfg,
        &Joints { hs: HS * 0.98, head: l.p(v(0.0, -0.35, -0.6)), rh: HEAD_R, ..Joints::default() },
        false,
        false,
        1.05,
        0.0,
        false,
    );
    for o in body[1..].iter().chain(&det) {
        f.apply(&*o.prim, o.cut, o.k.max(0.0), 0.0);
    }
    let ff = Local { c: l.p(v(0.0, -0.35, -0.6)), r: HEAD_R, s: HS * 0.98 };
    // war cry
    f.add(ff.ball(v(0.0, -1.8, -1.6), v(0.85, 0.6, 0.7)), 0.2);
    f.sub(ff.ball(v(0.0, -2.45, -1.55), v(0.6, 0.6, 0.42)), 0.06);
    if !fd {
        f.add(ff.ball(v(0.0, -2.12, -1.25), v(0.5, 0.16, 0.13)), 0.02); // upper teeth
    }
    for sx in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &[ff.p(v(sx * 0.22, -2.3, 0.38)), ff.p(v(sx * 0.72, -2.2, 0.66)), ff.p(v(sx * 1.25, -1.8, 0.62))],
                &[cfg.r_feature(0.3), cfg.r_feature(0.28), cfg.r_feature(0.2)],
                false,
            ),
            0.08,
        );
        if !fd {
            f.sub(ff.sphere(v(sx * 0.62, -2.24, -0.03), 0.12), 0.03);
            for dz in [-0.75, -1.1] {
                // war paint, two bars on each cheek
                f.sub(Cone(ff.p(v(sx * 0.85, -2.12, dz)), ff.p(v(sx * 1.5, -1.5, dz + 0.1)), 0.1, 0.1), 0.04);
            }
        }
        f.add(ff.ball(v(sx * 1.62, -0.7, -0.9), v(0.34, 0.34, 0.34)), 0.05); // ear spool
    }
    // rolled lip round the opening
    let lip = linspace(0.0, 2.0 * PI, 41)
        .map(|a| {
            l.p(v(
                2.12 * a.sin(),
                -1.2 - 1.0 * 0.0_f64.max(a.cos()).powf(1.5) - 1.0 * 0.0_f64.max(-a.cos()).powf(1.5),
                -0.88 + 2.18 * a.cos(),
            ))
        })
        .collect::<Vec<_>>();
    f.add(Tube::new(&lip, &vec![cfg.pick(0.36, 0.5); 41], false), 0.12);
    // upper jaw: roof edge and teeth, the canines framing the brow
    for sx in [-1.0, 1.0] {
        f.add(l.cone(v(sx * 0.98, -3.35, 1.5), v(sx * 1.1, -3.3, 0.35), cfg.pick(0.42, 0.55), cfg.pick(0.28, 0.46)), 0.05);
        for (_i, (x, y)) in [(1.35, -2.55), (1.55, -1.85)].into_iter().enumerate() {
            if !fd {
                f.add(l.cone(v(sx * x, y, 1.45), v(sx * x, y + 0.05, 0.75), 0.36, 0.28), 0.05);
            }
        }
    }
    for x in (if !fd { vec![-0.45, 0.0, 0.45] } else { vec![] }).into_iter() {
        f.add(l.cone(v(x, -3.95 + x.abs() * 0.3, 1.4), v(x, -3.92 + x.abs() * 0.3, 0.98), 0.29, 0.27), 0.05);
    }
    // lower jaw under the chin
    let j = undead::spline(
        &[
            (-2.2, -0.6, -1.7),
            (-1.9, -1.9, -3.0),
            (-1.05, -3.1, -3.5),
            (0.0, -3.5, -3.55),
            (1.05, -3.1, -3.5),
            (1.9, -1.9, -3.0),
            (2.2, -0.6, -1.7),
        ]
        .into_iter()
        .map(|q| l.p(v(q.0, q.1, q.2)))
        .collect::<Vec<_>>(),
        6,
    );
    f.add(
        Tube::new(
            &j,
            &linspace(-1.0, 1.0, j.len()).map(|t| interp(t, &[-1.0, 0.0, 1.0], &[0.7, 0.62, 0.7])).collect::<Vec<_>>(),
            false,
        ),
        0.2,
    );
    f.add(l.ball(v(0.0, -1.7, -3.45), v(1.7, 1.75, 0.6)), 0.25);
    for sx in [-1.0, 1.0] {
        f.add(l.cone(v(sx * 1.0, -3.1, -3.25), v(sx * 1.15, -3.3, -2.1), cfg.pick(0.4, 0.55), cfg.pick(0.28, 0.46)), 0.05);
        if !fd {
            f.add(l.cone(v(sx * 1.65, -2.2, -2.8), v(sx * 1.72, -2.25, -2.2), 0.36, 0.28), 0.05);
        }
    }
    for x in (if !fd { vec![-0.4, 0.0, 0.4] } else { vec![] }).into_iter() {
        f.add(l.cone(v(x, -3.45, -3.2), v(x, -3.52, -2.8), 0.29, 0.27), 0.05);
    }
    // nose, muzzle folds, eyes
    f.add(l.ball(v(0.0, -4.28, 2.35), v(0.62, 0.42, 0.42)), 0.1);
    f.sub(Cone(l.p(v(0.0, -4.7, 2.15)), l.p(v(0.0, -4.5, 1.35)), 0.12, 0.12), 0.06);
    for sx in [-1.0, 1.0] {
        f.sub(l.sphere(v(sx * 0.3, -4.66, 2.3), 0.15), 0.05);
        f.add(l.sphere(v(sx * 1.02, -2.5, 3.02), cfg.pick(0.52, 0.56)), 0.04);
        if !fd {
            f.sub(l.ball(v(sx * 1.1, -3.0, 3.1), v(0.12, 0.17, 0.27)), 0.03);
            f.add(
                Tube::new(
                    &[(0.45, -2.85, 3.1), (0.95, -2.6, 3.52), (1.65, -2.1, 3.35)]
                        .into_iter()
                        .map(|(x, y, z)| l.p(v(sx * x, y, z)))
                        .collect::<Vec<_>>(),
                    &[0.25, 0.32, 0.25],
                    false,
                ),
                0.08,
            );
            for i in 0..3 {
                // snarl
                f.sub(
                    Cone(
                        l.p(v(sx * (0.62 + 0.1 * i as f64), -3.2 + 0.42 * i as f64, 2.75 + 0.06 * i as f64)),
                        l.p(v(sx * (1.35 + 0.05 * i as f64), -3.05 + 0.42 * i as f64, 2.05)),
                        0.11,
                        0.11,
                    ),
                    0.07,
                );
            }
            for (_i, (y, z)) in [(-3.95, 1.85), (-3.6, 1.65), (-3.55, 2.0), (-3.2, 1.8)].into_iter().enumerate() {
                let q = f.surface_point(l.p(v(0.0, y, z)), HEAD_R * v(sx, -0.15, 0.0), 2.2).ok_or("no surface here")?;
                f.sub(Sphere(q, 0.12), 0.03);
            }
        }
    }
    st.crown = l.p(v(0.0, 0.35, 3.5))[2] - H;
    Ok(())
}

/// Flat feather along a curve: barbs combed off a raised quill.
struct Feather {
    q: Vec<V3>,
    /// length along the curve
    s: Vec<f64>,
    side: V3,
    w: Pchip,
    half: f64,
    t: f64,
    barbs: bool,
}

const PLUME: [f64; 5] = [0.5, 0.85, 1.0, 0.8, 0.4];

impl Feather {
    /// pts from root to tip, `side` the width direction, `w` the shares of the half-width along it.
    fn new(pts: &[V3], side: V3, half: f64, t: f64, barbs: bool, w: [f64; 5]) -> Feather {
        let q = undead::spline(pts, 5);
        let w = Pchip::new(vec![0.0, 0.3, 0.7, 0.9, 1.0], w.map(|x| x * half).to_vec());
        Feather { s: common::arclen(&q), q, side: side.unit(), w, half, t, barbs }
    }
}

impl Prim for Feather {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.half + 0.2);
        let (lo, hi) = self.q.iter().fold((self.q[0], self.q[0]), |(lo, hi), q| (lo.zip(*q, f64::min), hi.zip(*q, f64::max)));
        (lo - m, hi + m)
    }
    fn at(&self, p: V3) -> f64 {
        let last = self.q.len() - 2;
        let mut best: f64 = 1e3;
        for i in 0..=last {
            let (a, b) = (self.q[i], self.q[i + 1]);
            let ln = (b - a).len();
            let d = (b - a) / ln;
            let e = (self.side - d * self.side.dot(d)).unit();
            let r = p - a;
            let t0 = r.dot(d);
            let t = t0.clamp(0.0, ln);
            let (x, y) = (r.dot(e), r.dot(d.cross(e)));
            let s = self.s[i] + t;
            let w = self.w.at(s / self.s[last + 1]);
            let mut th = self.t * (1.0 - 0.3 * (x.abs() / w).clamp(0.0, 1.0));
            if self.barbs {
                let comb = 0.5 + 0.5 * ((s + 0.8 * x.abs()) * 2.0 * PI / 0.62).cos();
                th += 0.14 * (-(x / 0.2).powi(2)).exp() - 0.07 * comb * (x.abs() / 0.25 - 0.6).clamp(0.0, 1.0);
            }
            let q = smax(y.abs() - th, (x.abs() - w) * 0.9, 0.2);
            best = best.min(if 0 < i && i < last { q.max((t0 - t).abs() - 0.12) } else { q.max(0.0).hypot(t0 - t) + q.min(0.0) });
        }
        best
    }
}

/// A fan of plumes rising from the back of the helm and sweeping behind it.
fn crest(cfg: &Cfg, f: &mut Field) {
    let l = *L_H;
    let n = cfg.choose(7, 5) as f64;
    for (layer, (m, ln, w)) in [(n, 5.6, cfg.pick(0.86, 1.15)), (n - 1.0, 3.4, cfg.pick(0.8, 1.1))].into_iter().enumerate() {
        for i in 0..m as usize {
            let a = 108.0_f64.to_radians() * (i as f64 / (m - 1.0) - 0.5) * (if layer == 0 { 1.0 } else { 0.85 });
            let d = v(a.sin(), 0.0, a.cos());
            let r0 = v(0.0, 2.05 - 0.55 * layer as f64, 1.6) + d * 0.7;
            let pts = vec![
                l.p(r0),
                l.p(r0 + d * ln * 0.45 + v(0.0, 0.35, 0.0)),
                l.p(r0 + d * ln * 0.8 + v(0.0, 1.0, 0.0)),
                l.p(r0 + d * ln + v(0.0, 1.9, -0.15)),
            ];
            f.add(
                Feather::new(
                    &pts,
                    HEAD_R * v(a.cos(), 0.0, -a.sin()),
                    w,
                    cfg.pick(0.48, 0.64),
                    !cfg.fdm,
                    PLUME,
                ),
                0.06,
            );
        }
    }
    f.add(l.ball(v(0.0, 1.9, 1.75), v(1.75, 1.0, 1.45)), 0.25);
    for a in linspace(-1.25, 1.25, cfg.choose(9, 6)) {
        // beaded band where the quills are bound
        f.add(l.sphere(v(1.95 * a.sin(), 0.75 + 0.15 * a.cos(), 1.35 + 2.15 * a.cos()), cfg.pick(0.34, 0.5)), 0.06);
    }
}

fn feet(cfg: &Cfg, st: &mut State, f: &mut Field) {
    for (sx, (_hip, knee, ankle, rr)) in st.leg.0.into_iter().zip([-1.0, 1.0]).map(|(a, s)| (s, a)) {
        let l = Local { c: ankle, r: rr, s: 1.0 }; // sole at z = -1.62, toes along -y
        let sh = (ankle - knee).unit();
        f.add(
            Union(
                vec![
                    Box::new(Cone(ankle - sh * 0.9, l.p(v(0.0, 0.1, -0.7)), 0.85, 0.82)),
                    Box::new(l.ball(v(0.0, -1.0, -0.8), v(0.95, 1.7, 0.68))),
                    Box::new(l.ball(v(0.0, 0.45, -0.95), v(0.8, 0.8, 0.65))),
                ],
                0.35,
            ),
            0.12,
        );
        let toes = if !cfg.fdm { vec![(-0.72, 0.42), (-0.24, 0.32), (0.13, 0.3), (0.47, 0.29), (0.8, 0.28)] } else { vec![(-0.6, 0.52), (0.1, 0.5), (0.72, 0.5)] };
        for (i, (mut x, r)) in toes.iter().copied().enumerate() {
            x *= sx; // big toe on the inside
            let y = -2.75 + 0.75 * (i as f64 / (toes.len() as f64 - 1.0)).powf(1.5);
            f.add(l.cone(v(x * 0.85, -1.7, -1.0), v(x, y, -1.18), r, r * 0.95), 0.06);
        }
        let e = cfg.pick(0.38, 0.5);
        f.add(
            Union(
                [(-2.3, 1.08), (-1.7, 1.15), (-1.1, 1.08), (-0.4, 0.98), (0.35, 0.98)]
                    .into_iter()
                    .map(|(y, q)| {
                        Box::new(sculpt::disc(l.p(v(0.0, y, -1.62 - e)), l.p(v(0.0, y, -1.62 + e)), q, q, 0.1)) as Box<dyn Prim>
                    })
                    .collect::<Vec<_>>(),
                0.12,
            ),
            0.04,
        );
        // sandal: heel guard, instep thong, ankle tie
        f.add(l.cuboid(v(0.0, 0.95, -0.95), v(0.78, 0.42, 1.0), 0.25, M3::ID), 0.15);
        for (y0, z0) in [(-1.55, -0.42), (-0.6, 0.0)] {
            f.add(
                Tube::new(
                    &linspace(-1.57, 1.57, 11)
                        .map(|a| {
                            l.p(v(1.08 * a.sin(), y0 + 0.35 * a.cos(), -1.25 + (z0 + 1.35) * 0.0_f64.max(a.cos()).powf(0.6)))
                        })
                        .collect::<Vec<_>>(),
                    &vec![cfg.pick(0.22, 0.32); 11],
                    false,
                ),
                0.05,
            );
        }
        // hind paw of the pelt over the ankle: a furred cuff, claws hanging in front
        let top = ankle - sh * 0.75;
        f.add(sculpt::disc(top - sh * 0.7, top + sh * 0.35, 1.25, 1.42, 0.35), 0.12);
        let (_u, _vv, _w) = frame(sh, UP);
        let fwd = (rr * v(0.0, -1.0, 0.0) - sh * (rr * v(0.0, -1.0, 0.0)).dot(sh)).unit();
        let sd = sh.cross(fwd);
        for a in (if !cfg.fdm { vec![-0.95_f64, -0.32, 0.32, 0.95] } else { vec![-0.75, 0.0, 0.75] }).into_iter() {
            let o = fwd * a.cos() + sd * a.sin();
            f.add(Ellipsoid(top + sh * 0.3 + o * 1.25, v(0.45, 0.45, 0.5), M3::ID), 0.12);
            f.add(Cone(top + sh * 0.5 + o * 1.5, top + sh * 1.15 + o * 1.62, cfg.pick(0.33, 0.5), cfg.pick(0.27, 0.46)), 0.04);
        }
    }
}

/// Loincloth: a broad wrapped band, a knot, and long embroidered ends in front and behind.
fn belt(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let fd = cfg.fdm;
    let c = T.p(v(0.0, 0.0, 0.9));
    let mut rad = linspace(0.0, 360.0, 31)
        .take(30)
        .map(|a| on_torso(f, a, 0.9 + 0.15 * a.to_radians().cos()).map_or(4.0, |(q, _)| (q - c).len()))
        .collect::<Vec<_>>();
    let mut sorted = rad.clone();
    sorted.sort_by(f64::total_cmp);
    let median = (sorted[14] + sorted[15]) / 2.0;
    rad.iter_mut().for_each(|r| *r = r.min(median * 1.3));
    for _ in 0..4 {
        // an even band, bridging the hollows between hip and belly
        rad = (0..30).map(|i| 0.25 * rad[(i + 29) % 30] + 0.5 * rad[i] + 0.25 * rad[(i + 1) % 30]).collect();
    }
    let mut pts: Vec<_> = Vec::new();
    for (i, a) in linspace(0.0, 2.0 * PI, 31).enumerate() {
        let q = rad[i % 30];
        let d = T.r * v(a.sin(), -a.cos(), 0.0);
        pts.push((T.p(v(0.0, 0.0, 0.9 + 0.15 * a.cos())) + d * (q + 0.05), d));
    }
    biped::strap(cfg, f, &pts, 1.7, cfg.pick(0.5, 0.6), 0.06, false, 0, 0.28);
    if !fd {
        for dz in [-0.42, 0.42] {
            f.sub(
                Tube::new(
                    &pts.iter().map(|(q, n)| *q + *n * 0.4 + T.r.0[2] * dz).collect::<Vec<_>>(),
                    &vec![0.12; pts.len()],
                    false,
                ),
                0.05,
            );
        }
    }
    // Lower ends hang plumb from the belt, swung by the lunge
    for front in [true, false] {
        let (q, n) = on_torso(f, if front { 0.0 } else { 180.0 }, 0.6)?;
        let out = v(n[0], n[1], 0.0).unit();
        let sd = UP.cross(out);
        let sw = if front { 0.9 } else { -0.5 };
        let p = vec![
            q - n * 0.35 + UP * 0.2,
            q + out * 0.75 - UP * 1.6 + sd * sw * 0.3,
            q + out * (if front { 1.0 } else { 1.2 }) - UP * 3.6 + sd * sw * 0.8,
            q + out * (if front { 0.75 } else { 1.7 }) - UP * 5.4 + sd * sw * 1.6,
        ];
        let p = undead::spline(&p, 6);
        let t2 = cfg.pick(0.42, 0.62);
        f.add(Feather::new(&[p[0], p[6], p[12], p[p.len() - 1]], sd, 1.5, t2, false, [0.55, 0.72, 0.9, 1.0, 1.0]), 0.1);
        let on = (p[p.len() - 1] - p[p.len() - 4]).unit().cross(sd);
        let on = (if on.dot(out) > 0.0 { on } else { -on }).unit();
        if !fd {
            // stepped border and fringe
            for (z, ww) in [(-5.0, 1.2), (-3.0, 1.3)] {
                f.sub(
                    Cone(p[z as usize] + on * (t2 + 0.05) - sd * ww, p[z as usize] + on * (t2 + 0.05) + sd * ww, 0.13, 0.13),
                    0.05,
                );
            }
            let c = (p[p.len() - 5] + p[p.len() - 3]) / 2.0;
            for x in [-0.8, 0.0, 0.8] {
                f.sub(Sphere(c + on * (t2 + 0.05) + sd * x, 0.2), 0.04);
            }
        }
        for x in linspace(-1.2, 1.2, cfg.choose(6, 3)) {
            let d = (p[p.len() - 1] - p[p.len() - 3]).unit();
            f.add(
                Cone(
                    p[p.len() - 1] + sd * x - d * 0.2,
                    p[p.len() - 1] + sd * x * 1.08 + d * 0.65,
                    cfg.pick(0.3, 0.52),
                    cfg.pick(0.3, 0.5),
                ),
                0.06,
            );
        }
        if front {
            // knot
            f.add(Ellipsoid(q + n * 0.45 + T.r.0[2] * 0.3, v(0.95, 0.8, 0.7), T.r), 0.12);
            for g in [-1.0, 1.0] {
                f.add(
                    Ellipsoid(
                        q + n * 0.5 + T.r.0[2] * 0.35 + T.r.0[0] * g * 1.05,
                        v(0.8, 0.55, 0.5),
                        T.r * rot(0.0, g * 20.0, 0.0),
                    ),
                    0.1,
                );
            }
        }
    }
    Ok(())
}

/// Rows of jade beads and a round pectoral on the chest.
fn collar(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let fd = cfg.fdm;
    for (_j, (z0, dip, r)) in
        (if !fd { vec![(8.1, 1.5, 0.36), (7.55, 1.7, 0.36)] } else { vec![(7.8, 1.6, 0.52)] }).into_iter().enumerate()
    {
        for a in common::arange(-84.0, 85.0, cfg.choose(12, 20) as f64) {
            let (q, n) = on_torso(f, a, z0 - dip * a.to_radians().cos().powi(2))?;
            f.add(Sphere(q + n * 0.1, r), 0.06);
        }
    }
    let (q, n) = on_torso(f, 0.0, 4.9)?;
    f.add(sculpt::disc(q - n * 0.5, q + n * 0.42, 1.15, 1.05, 0.15), 0.06);
    if !fd {
        f.sub(Ring(q + n * 0.45, n.unit(), 0.72, 0.13), 0.04);
    }
    f.sub(Sphere(q + n * 0.62, cfg.pick(0.35, 0.4)), 0.05);
    Ok(())
}

fn tail(f: &mut Field) {
    let q = T.p(v(0.2, 2.3, 0.0));
    let p = undead::spline(
        &[
            T.p(v(0.1, 1.6, 0.0)),
            q + at(0.4, 1.3, -1.0 - H),
            q + at(1.8, 2.6, -3.4 - H),
            q + at(3.8, 2.9, -4.6 - H),
            q + at(5.6, 1.7, -3.6 - H),
            q + at(6.2, 0.7, -1.4 - H),
            q + at(5.6, 0.5, 0.4 - H),
        ],
        7,
    );
    let r = linspace(0.0, 1.0, p.len()).map(|w| interp(w, &[0.0, 0.15, 0.9, 1.0], &[0.95, 0.72, 0.72, 0.6])).collect::<Vec<_>>();
    f.add(Tube::new(&p, &r, false), 0.4);
    let s = common::arclen(&p);
    for sv in common::arange(4.0, s[s.len() - 1] - 0.3, 1.25) {
        // dark rings
        let i = s.partition_point(|&a| a < sv);
        f.sub(Ring(p[i], (p[i] - p[i - 1]).unit(), r[i] + 0.12, 0.2), 0.08);
    }
    f.add(Sphere(p[p.len() - 1], 0.78), 0.2);
}

fn club(cfg: &Cfg, f: &mut Field) {
    let fd = cfg.fdm;
    let c = FIST[-1.0];
    let r = cfg.r_haft(0.55);
    let e = (v(0.85, -0.5, 0.0) - C_DIR * v(0.85, -0.5, 0.0).dot(C_DIR)).unit();
    let k = Local { c, r: M3([e, C_DIR.cross(e), C_DIR]), s: 1.0 }; // x toward the edge, z along the club
    f.add(k.cone(v(0.0, 0.0, -2.4), v(0.0, 0.0, 3.0), r, r), 0.03);
    f.add(k.ball(v(0.0, 0.0, -2.6), v(0.85, 0.85, 0.65)), 0.1);
    for z in (if !fd { vec![-1.75, 1.75, 2.25] } else { vec![2.0] }).into_iter() {
        f.add(Ring(k.p(v(0.0, 0.0, z)), C_DIR.unit(), r + 0.02, 0.2), 0.05);
    }
    let (z0, z1) = (2.7, 11.6);
    let w = Pchip::new(vec![0.0, 0.18, 0.8, 1.0], vec![0.7, 1.2, 1.45, 1.3]);
    let t2 = cfg.pick(0.52, 0.66);
    let paddle = {
        let w = w.clone();
        move |p: V3| {
            let q = [p[0], p[1], p[2]].into_iter().zip(k.c.0.into_iter()).into_iter().map(|(a, o)| a - o).collect::<Vec<_>>();
            let [x, y, z]: [f64; 3] = std::array::from_fn(|i| k.r.0[i][0] * q[0] + k.r.0[i][1] * q[1] + k.r.0[i][2] * q[2]);
            let ww = w.at(((z - z0) / (z1 - z0)).clamp(0.0, 1.0));
            let d = smax(y.abs() - t2, x.abs() - ww, 0.2);
            // carved panel down the middle of both flats
            let pan = (x.abs() - ww + 0.42).max((z - 7.3).abs() - 3.5).max(t2 - 0.17 - y.abs());
            let d = if !fd { smax(d, -pan, 0.06) } else { d };
            smax(d, (z0 - z).max(z - z1), 0.35)
        }
    };
    f.add(Func(paddle, k.p(v(0.0, 0.0, 7.1)) - V3::splat(5.6), k.p(v(0.0, 0.0, 7.1)) + V3::splat(5.6)), 0.1);
    let n = cfg.choose(5, 4);
    for i in 0..n {
        // obsidian blades set along both edges
        let z = z0 + 1.55 + (i as f64 + 0.5) * (z1 - z0 - 1.6) / n as f64;
        let hh = (z1 - z0 - 1.6) / n as f64 / 2.0 - cfg.pick(0.1, 0.14);
        let ww = w.at((z - z0) / (z1 - z0));
        for g in [-1.0, 1.0] {
            let tip = cfg.pick(0.29, 0.46);
            let blade = {
                let cfg = *cfg;
                move |p: V3| {
                    let q =
                        [p[0], p[1], p[2]].into_iter().zip(k.c.0.into_iter()).into_iter().map(|(a, o)| a - o).collect::<Vec<_>>();
                    let [x, y, zz]: [f64; 3] =
                        std::array::from_fn(|j| k.r.0[j][0] * q[0] + k.r.0[j][1] * q[1] + k.r.0[j][2] * q[2]);
                    let u = x * g - ww + 0.3; // 0 inside the paddle, grows outward
                    let th = cfg.pick(0.46, 0.55) + (tip - cfg.pick(0.46, 0.55)) * (u / 1.2).clamp(0.0, 1.0);
                    (y.abs() - th).max((zz - z).abs() - hh + 0.12 * u.clamp(0.0, 2.0)).max((-u).max(u - 1.2)) * 0.9
                }
            };
            let m = k.p(v(g * (ww + 0.3), 0.0, z));
            f.add(Func(blade, m - V3::splat(1.5), m + V3::splat(1.5)), 0.04);
        }
    }
    if !fd {
        // stepped key carved in the panel
        for g in [-1.0, 1.0] {
            for i in 0..4 {
                let z = 4.7 + 1.75 * i as f64;
                f.add(k.cuboid(v(0.0, g * (t2 - 0.12), z), v(0.55, 0.16, 0.22), 0.05, M3::ID), 0.03);
                f.add(
                    k.cuboid(
                        v(0.38 * (if i % 2 != 0 { 1.0 } else { -1.0 }), g * (t2 - 0.12), z + 0.6),
                        v(0.2, 0.16, 0.45),
                        0.05,
                        M3::ID,
                    ),
                    0.03,
                );
            }
        }
    }
}

fn shield(cfg: &Cfg, f: &mut Field) {
    let fd = cfg.fdm;
    let s = *SH;
    let t2 = cfg.pick(0.5, 0.65);
    // feathers hang from the lower rim (plumb), short ones all round
    let n = cfg.choose(9, 7);
    for i in 0..n {
        let a = (-90.0 + 118.0 * (i as f64 / (n as f64 - 1.0) - 0.5)).to_radians();
        let r0 = v(a.cos(), a.sin(), 0.0) * (SH_R - 0.7);
        let c = 1.0 - (i as f64 / (n as f64 - 1.0) - 0.5).abs() * 0.7;
        let p = vec![
            s.p(r0 + v(0.0, 0.0, 0.05)),
            s.p(r0 + v(a.cos() * 0.9, -1.6 * c, 0.1)),
            s.p(r0 + v(a.cos() * 1.3, -3.1 * c, 0.05)),
            s.p(r0 + v(a.cos() * 1.4, -4.1 * c, -0.35)),
        ];
        f.add(Feather::new(&p, s.r.0[0], cfg.pick(0.62, 0.8), cfg.pick(0.48, 0.62), !fd, PLUME), 0.05);
    }
    f.add(sculpt::disc(s.p(v(0.0, 0.0, -t2)), s.p(v(0.0, 0.0, t2)), SH_R, SH_R, 0.15), 0.04);
    f.add(Ring(s.p(v(0.0, 0.0, 0.12)), SH_N.unit(), SH_R - 0.15, cfg.pick(0.52, 0.62)), 0.06);
    if !fd {
        for a in common::arange(0.0, 360.0, 15.0) {
            // lashing round the rim
            let q = v(a.to_radians().cos(), a.to_radians().sin(), 0.0) * (SH_R - 0.15);
            f.sub(Ring(s.p(q + v(0.0, 0.0, 0.12)), (s.r * v(-q[1], q[0], 0.0)).unit(), 0.62, 0.13), 0.05);
        }
    }
    // raised field: a stepped fret, twice, turned about the centre
    let (z, e, k) = (t2, cfg.pick(0.24, 0.3), 0.03);
    let b = cfg.pick(0.25, 0.42);
    for g in [1.0, -1.0] {
        let boxes = if fd { vec![(0.0, 0.62, 2.1, b), (1.7, 1.45, b, 0.95), (0.55, 2.15, 1.25, b)] } else { vec![
                (0.0, 0.42, 2.7, b),
                (2.1, 1.3, b, 1.05),
                (1.05, 2.3, 1.25, b),
                (0.05, 1.75, b, 0.75),
                (0.6, 1.2, 0.75, b),
                (-1.05, 0.85, 0.45, 0.35),
                (-1.9, 0.85, 0.5, 0.35),
                (-1.9, 1.35, 0.5, 0.3),
                (-2.05, 0.8, 0.4, 0.4),
        ] };
        for (x, y, w, h) in boxes {
            f.add(s.cuboid(v(g * x, g * y, z), v(w, h, e), 0.06, M3::ID), k);
        }
    }
    // grip behind: a bar held in the fist, and a pad joining the forearm to the board
    f.add(s.cone(v(0.0, -1.9, -1.75), v(0.0, 1.9, -1.75), cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.05);
    for g in [-1.0, 1.0] {
        f.add(s.cone(v(0.0, g * 1.9, -1.75), v(0.0, g * 2.2, -0.2), cfg.r_haft(0.48), 0.65), 0.1);
    }
    // an arrow has already struck: broken off short in the board
    let (aa, d) = (s.p(v(-1.6, -2.0, 0.2)), (SH_N + s.r.0[1] * 0.35 - s.r.0[0] * 0.25).unit());
    f.add(Cone(aa, aa + d * 2.6, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.05);
}

fn hands(cfg: &Cfg, st: &mut State, f: &mut Field) {
    for sx in [-1.0, 1.0] {
        let (_s, e, w) = st.arm[sx];
        let d = (w - e).unit();
        let ax = if sx < 0.0 { C_DIR } else { SH.r.0[1] };
        let r = cfg.r_haft(if sx < 0.0 { 0.55 } else { 0.45 });
        f.add(Cone(w - d * 1.6, w - d * 0.35, 0.68, 0.7), 0.1);
        // wrist band of beads between two cords, forepaw claws of the pelt below it
        for t2 in (if !cfg.fdm { vec![2.15, 1.15] } else { vec![1.6] }).into_iter() {
            f.add(
                sculpt::disc(
                    w - d * (t2 + cfg.pick(0.22, 0.6)),
                    w - d * (t2 - cfg.pick(0.22, 0.6)),
                    cfg.pick(1.02, 1.2),
                    cfg.pick(1.02, 1.2),
                    0.12,
                ),
                0.05,
            );
        }
        let (u, vv, _ww) = frame(d, UP);
        let n = cfg.choose(9, 0);
        for i in 0..n {
            let a = 2.0 * PI * i as f64 / n as f64;
            f.add(Sphere(w - d * 1.65 + (u * a.cos() + vv * a.sin()) * 0.82, 0.36), 0.05);
        }
        f.apply_ops(&human::grip_ops(
            cfg,
            FIST[sx],
            ax,
            if sx > 0.0 { (e - FIST[sx]).unit() } else { ((e - FIST[sx]).unit() + v(-0.4, 0.8, 0.0) * 0.7).unit() },
            r,
            1.15,
            1.0,
            245.0,
            true,
        ));
    }
}

/// The fallen block: the front face carries a fanged mask, a step fret runs round the top edge.
fn gate_stone_ops(cfg: &Cfg) -> Vec<Op> {
    let (ss, V3([ex, ey, _ez]), _fd) = (*STONE, STONE_E, cfg.fdm);
    let mut ops = vec![
        add(ss.cuboid(v(0.0, 0.0, 0.0), STONE_E, 0.3, M3::ID), 0.0),
        sub(ss.ell(v(-4.1, -2.2, 1.6), v(0.9, 1.3, 1.1), rot(20.0, 30.0, 0.0)), 0.3),
        sub(ss.ell(v(4.1, 2.4, 1.2), v(0.8, 1.5, 1.2), rot(0.0, 40.0, 20.0)), 0.3),
    ];
    let y = -ey;
    for g in [-1.0, 1.0] {
        // goggle eyes, brow scrolls
        ops.push(add(Ring(ss.p(v(g * 1.55, y, 0.62)), ss.r.0[1].unit(), 0.55, 0.32), 0.05));
        ops.push(add(ss.sphere(v(g * 1.55, y + 0.02, 0.62), cfg.pick(0.26, 0.42)), 0.04));
        ops.push(add(ss.cuboid(v(g * 2.95, y, 0.1), v(0.42, 0.3, 1.05), 0.12, M3::ID), 0.05));
        ops.push(add(
            ss.cone(v(g * 1.25, y - 0.1, -0.35), v(g * 1.2, y - 0.25, -1.25), cfg.pick(0.36, 0.5), cfg.pick(0.28, 0.46)),
            0.05,
        )); // fangs
    }
    ops.push(add(ss.ball(v(0.0, y, 0.35), v(0.5, 0.5, 0.5)), 0.08));
    ops.push(add(ss.cuboid(v(0.0, y, -0.2), v(2.1, 0.32, 0.2), 0.1, M3::ID), 0.06));
    ops.push(sub(ss.cuboid(v(0.0, y, -0.85), v(0.85, 0.25, 0.32), 0.1, M3::ID), 0.06));
    for x in [-0.42, 0.42] {
        ops.push(add(ss.cone(v(x, y - 0.08, -0.4), v(x, y - 0.1, -0.85), cfg.pick(0.27, 0.42), cfg.pick(0.2, 0.4)), 0.04));
    }
    for yy in [-1.6, 0.0, 1.6] {
        // side panels
        ops.push(sub(ss.cuboid(v(ex, yy, 0.1), v(0.15, 0.6, 0.8), 0.05, M3::ID), 0.05));
        ops.push(add(ss.cuboid(v(ex - 0.05, yy, 0.0), v(0.17, 0.34, 0.45), 0.05, M3::ID), 0.08));
    }
    ops.push(sub(
        Tube::new(
            &[(-3.0, -0.6, 1.6), (-2.3, 0.4, 1.62), (-1.9, 1.3, 1.6), (-1.1, 1.8, 1.6)]
                .into_iter()
                .map(|p| ss.p(v(p.0, p.1, p.2)))
                .collect::<Vec<_>>(),
            &[0.15, 0.2, 0.2, 0.15],
            false,
        ),
        0.05,
    )); // crack
    let mut rng = Rng::new(3);
    for _ in 0..9 {
        // chips broken off it
        let (a, r) = (rng.uniform(2.6, 3.9), rng.uniform(6.5, 9.5));
        let s = rng.uniform(0.6, 0.95);
        ops.push(add(
            Local {
                c: at(r * a.cos(), r * a.sin(), 0.35),
                r: rot(
                    V3(std::array::from_fn(|_| rng.uniform(-35.0, 35.0)))[0],
                    V3(std::array::from_fn(|_| rng.uniform(-35.0, 35.0)))[1],
                    V3(std::array::from_fn(|_| rng.uniform(-35.0, 35.0)))[2],
                ),
                s: 1.0,
            }
            .cuboid(v(0.0, 0.0, 0.0), v(s, s * 0.85, s * 0.75), 0.28, M3::ID),
            0.05,
        ));
    }
    ops
}

/// Broad drooping leaf, notched along its edge, with a sunk midrib and veins.
struct Leaf {
    c: V3,
    a: f64,
    ln: f64,
    w: f64,
    rise: f64,
    k: f64,
    t: f64,
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

impl Leaf {
    fn new(cfg: &Cfg, root: V3, az: f64, ln: f64, w: f64, rise: f64) -> Leaf {
        let c_ = root;
        let a_ = az.to_radians();
        let ln_ = ln;
        let w_ = w;
        let rise_ = rise;
        let k_ = rise * PI * 0.78 / ln * (PI * 0.82).cos();
        let t_ = cfg.pick(0.52, 0.7);
        Leaf {
            c: c_,
            a: a_,
            ln: ln_,
            w: w_,
            rise: rise_,
            k: k_,
            t: t_,
            lo: c_ - v(ln + 0.5, ln + 0.5, 2.0),
            hi: c_ + v(ln + 0.5, ln + 0.5, rise + 1.5),
            cfg: *cfg,
        }
    }
}

impl Prim for Leaf {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let (dx, dy, z) = (p[0] - self.c[0], p[1] - self.c[1], p[2] - self.c[2]);
        let (x, y) = (dx * self.a.cos() + dy * self.a.sin(), -dx * self.a.sin() + dy * self.a.cos());
        let s = (x / self.ln).clamp(0.0, 1.0);
        let w = self.w
            * ((PI * (0.06 + 0.88 * s).powf(0.75)).sin().powf(0.8) * 0.86 + 0.18)
            * (1.0 - self.cfg.pick(0.12, 0.06) * (0.5 + 0.5 * (2.0 * PI * (x - 0.5 * y.abs()) / 1.5).cos()));
        let ph = PI * (0.04 + 0.78 * s);
        let mid = self.rise * ph.sin() - 0.22 * y.abs() + 0.2;
        let t2 = self.t * (1.05 + (self.rise * PI * 0.78 / self.ln * ph.cos()).powi(2)).sqrt(); // as thick on the steep parts
        let groove = if self.cfg.fdm {
            0.0
        } else {
            0.13 * (-(y / 0.16).powi(2)).exp() + 0.07 * (2.0 * PI * (x - 0.7 * y.abs()) / 0.95).cos().clamp(0.0, 1.0).powi(3)
        };
        let q = (z - mid - t2 + groove).max(mid - t2 - z);
        0.7 * smax(
            smax(q, y.abs() - w, 0.15),
            (-x).max((x - self.ln + self.k * (z - self.rise * (PI * 0.82).sin() - 0.2)) / 1.0_f64.hypot(self.k)),
            0.25,
        )
    }
}

fn foliage_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    for ((x, y), leaves) in [
        ((6.6, 6.2), ((15.0, 3.6, 1.35, 1.7), (100.0, 3.4, 1.3, 2.2), (170.0, 4.4, 1.4, 3.0), (-60.0, 4.2, 1.35, 2.4))),
        ((-8.6, -1.0), ((200.0, 2.6, 1.15, 1.5), (-70.0, 4.2, 1.3, 2.3), (95.0, 4.0, 1.25, 2.0), (-15.0, 3.6, 1.2, 1.4))),
    ] {
        let c = at(x, y, 0.1);
        ops.push(add(Ellipsoid(c + UP * 0.2, v(1.1, 1.1, 0.8), M3::ID), 0.1));
        for (az, ln, w, mut rise) in [leaves.0, leaves.1, leaves.2, leaves.3] {
            rise *= 0.8;
            ops.push(add(Leaf::new(cfg, c + UP * 0.15_f64, az, ln, w, rise), 0.08));
            let d = v(az.to_radians().cos(), az.to_radians().sin(), 0.0);
            for s in [0.25, 0.5] {
                // stalk under the leaf, so it is not a free plate
                let z = rise * (PI * (0.04 + 0.78 * s)).sin();
                ops.push(add(Cone(c + d * ln * s * 0.6, c + d * ln * s + UP * z, 0.6, 0.55), 0.15));
            }
        }
    }
    ops
}

/// Snapped arrow: the fletched half stands in the paving, cracked through.
fn arrow_ops(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.r_haft(0.45);
    let a = at(-4.2, -8.2, -0.2);
    let d = v(0.28, 0.12, 1.0).unit();
    let b = a + d * 3.3;
    let e = v(0.95, -0.1, 0.45).unit();
    let c = b + e * 4.2;
    let mut ops = vec![
        add(Cone(a, b, r, r), 0.05),
        add(Cone(b, c, r, r), 0.1),
        add(Cone(b, b + d * 0.8, r * 0.9, cfg.r_feature(0.3)), 0.05),
        add(Sphere(b, r * 1.25), 0.1),
    ];
    // prop: the fallen half rests on a shard of stone
    let aa = Local { c: c - e * 1.5, r: place::frame(e, UP), s: 1.0 };
    let t2 = cfg.pick(0.3, 0.52);
    for k in 0..3 {
        let q = 2.0 * PI * k as f64 / 3.0 + 0.5;
        ops.push(add(
            aa.cuboid(v(0.55 * q.cos(), 0.55 * q.sin(), 0.0), v(0.65, t2, 1.35), 0.12, rot(0.0, 0.0, q.to_degrees())),
            0.06,
        ));
    }
    ops
}

fn trim(g: &mut Field, r: f64, r_top: f64) -> Result<Manifold> {
    g.map(|p, d| {
        let rim = (p[0].powi(2) + p[1].powi(2)).sqrt() - (if p[2] < H + 0.8 { r_top - 0.1 } else { r - 0.1 });
        d.max(H - 0.6 - p[2]).max(rim)
    });
    g.fill_voids();
    Ok(g.to_solid()?)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1827;
    let mut st = State::default();
    for (s, hip, ankle, r, pole) in [
        (1.0, v(1.45, -0.1, -0.3), STEP + v(0.1, 1.1, 1.62), rot(-3.0, 2.0, 6.0), v(0.35, -1.0, 0.2)),
        (-1.0, v(-1.45, 0.1, -0.3), at(-4.5, 6.5, 2.75), rot(24.0, 0.0, -30.0), v(-0.55, -1.0, 0.0)),
    ] {
        let hip = T.p(hip);
        let (knee, ankle) = place::two_bone(hip, ankle, 5.5, 5.2, pole);
        st.leg[s] = (hip, knee, ankle, r);
    }
    for (s, pole) in [(-1.0, v(-1.0, -0.1, -0.75)), (1.0, v(0.9, 0.5, -0.9))] {
        let shoulder = T.p(v(s * 3.35, 0.0, 7.5));
        let (elbow, wrist) = place::two_bone(shoulder, FIST[s], 4.9, 5.0, pole);
        st.arm[s] = (shoulder, elbow, wrist);
    }
    let (r, _, r_top) = base_dims(DIAM);
    let h = cfg.vox(0.122);
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 35.0), h);
    suit(&mut st, &mut f);
    hood(&mut f);
    if !cfg.fdm {
        let noise = Noise3::new(0.42, seed);
        f.map(|p, d| {
            let band = d.abs() < 0.35;
            if band { d + 0.05 * noise.at(v(p[0], p[1], p[2] * 0.45)) } else { d }
        });
    }
    rosettes(cfg, &mut st, &mut f, seed);
    tail(&mut f);
    open_jaws(cfg, &mut st, &mut f)?;
    crest(cfg, &mut f);
    feet(cfg, &mut st, &mut f);
    collar(cfg, &mut f)?;
    belt(cfg, &mut f)?;
    club(cfg, &mut f);
    shield(cfg, &mut f);
    hands(cfg, &mut st, &mut f);
    let m = trim(&mut f, r, r_top)?;
    let ground = trim(
        &mut Field::from_ops(
            &{
                let mut all: Vec<Op> = gate_stone_ops(cfg);
                all.extend(foliage_ops(cfg));
                all.extend(arrow_ops(cfg));
                all
            },
            h,
            0.6,
        ),
        r,
        r_top,
    )?;
    let base = textured_base(DIAM, Style::Flagstone, seed, cfg)?;
    let out = base.union(&ground).union(&m);
    let out = largest(out);
    figure(out, &[("crown", st.crown)])
}
