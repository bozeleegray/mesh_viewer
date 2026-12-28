//! Cormorant Fisher (#1815), Medium NPC, 25 mm base: a night fisher in his punt, calling in a cormorant with its throat full.
use crate::geom::Pair;
use crate::Built;
use crate::Cfg;
use crate::Manifold;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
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
/// water level above the base top
const WATER: f64 = 0.5;
const YAW: f64 = 0.3490658503988659;
const KEEL: V3 = v(0.3420201433256687, -0.9396926207859084, 0.0);
const PORT: V3 = v(0.9396926207859084, 0.3420201433256687, 0.0);
const HULL_S: [f64; 8] = [-10.6, -7.0, -3.0, 1.0, 4.0, 7.0, 9.5, 11.7];
static HALF: LazyLock<Pchip> = LazyLock::new(|| Pchip::new(HULL_S.to_vec(), vec![3.7, 4.6, 5.1, 5.1, 4.6, 3.35, 1.9, 0.55]));
static TOP: LazyLock<Pchip> = LazyLock::new(|| Pchip::new(HULL_S.to_vec(), vec![3.7, 3.3, 3.1, 3.1, 3.3, 3.9, 4.7, 5.9]));
/// floor boards; the foredeck starts at s = DECK
const FLOOR: f64 = 1.3;
/// floor boards; the foredeck starts at s = DECK
const DECK: f64 = 5.2;
static T: LazyLock<Local> = LazyLock::new(|| Local { c: at(-0.3, 1.5, 11.4), r: rot(13.0, -13.0, -8.0), s: 1.0 });
/// looking down at the bird
const HEAD_R: M3 = M3([
    v(0.8575973040867548, -0.4951340343707851, 0.13917310096006544),
    v(0.4474089828409687, 0.8516577011422393, 0.27295487201793284),
    v(-0.2536770902078865, -0.17181806684055803, 0.9519067631920857),
]);
const HEAD_C: V3 = v(-3.416089811738362, -1.5032466028018052, 25.710940289999755);
const HS: f64 = 1.05;
const TORSO: [[f64; 4]; 8] = [
    [-2.2, 2.35, 2.0, 0.1],
    [-0.4, 2.6, 2.15, 0.1],
    [1.8, 2.45, 1.95, 0.0],
    [4.0, 2.7, 2.05, -0.05],
    [6.0, 3.05, 2.15, -0.05],
    [7.4, 2.95, 1.9, 0.05],
    [8.6, 1.95, 1.5, 0.15],
    [9.4, 1.35, 1.3, 0.1],
];
const DECK_Z: f64 = 3.450990297339593;
const DK: V3 = v(3.094419523737621, -5.578043367625554, 8.400990297339593);
/// hip, ankle, yaw of the foot
static LEGS: LazyLock<Pair<(V3, V3, M3)>> = LazyLock::new(|| {
    Pair([
        (T.p(v(-1.4, 0.0, -0.3)), at(-2.0, 2.3, FLOOR + 1.75), rot(0.0, 0.0, -32.0)),
        (T.p(v(1.4, -0.2, -0.3)), DK + v(0.0, 1.1, 0.0), rot(0.0, 0.0, 14.0)),
    ])
});
static G1: LazyLock<Local> =
    LazyLock::new(|| Local { c: at(-5.9, -4.7, 7.0), r: rot(0.0, 0.0, 62.0) * rot(-34.0, 0.0, 0.0), s: 1.0 });
const NECK1: [V3; 5] = [
    v(-5.123795655927301, -5.112715170640066, 11.757938703597228),
    v(-5.009832493231118, -5.173310459107599, 13.533703498992107),
    v(-6.094334092366785, -4.596670730195208, 14.997036306152538),
    v(-7.2009394990002615, -4.008278198360602, 15.960996213249725),
    v(-7.672573719565744, -3.7575058349916253, 17.28940668586801),
];
static G2: LazyLock<Local> = LazyLock::new(|| Local { c: at(8.5, 0.5, 1.25), r: rot(6.0, 0.0, 4.0), s: 1.0 });
const NECK2: [V3; 5] = [
    v(8.628519581369709, -1.3379156406205313, 4.759109713802361),
    v(8.72599776100003, -2.731918554825594, 5.617744606922685),
    v(8.7237893521091, -2.7003368363180087, 7.229885332165452),
    v(8.684706311876026, -2.141423321647183, 8.595933720431566),
    v(8.714997612125167, -2.574609096992009, 9.857453645430024),
];
const HAND_R: V3 = v(-6.235942689812262, -4.521376103329095, 15.138935706790127);
const FIST_L: V3 = v(5.9, -0.7, 28.2);
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

fn f_b(s: f64, vv: f64, z: f64) -> V3 {
    at(0.0, 0.0, z) + KEEL * s + PORT * vv
}

struct Hull {
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

impl Hull {
    fn new(cfg: &Cfg) -> Hull {
        Hull { lo: at(-13.0, -13.0, -0.7), hi: at(13.0, 13.0, 7.0), cfg: *cfg }
    }
}

impl Prim for Hull {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let (s, vv, z) = (p[0] * KEEL[0] + p[1] * KEEL[1], p[0] * PORT[0] + p[1] * PORT[1], p[2] - H);
        let sc = s.clamp(HULL_S[0], HULL_S[HULL_S.len() - 1]);
        let (w, t) = (HALF.at(sc), TOP.at(sc));
        let q = (z / t).clamp(0.0, 1.0);
        let side = vv.abs() - w * (0.8 + 0.2 * q);
        let lap =
            if self.cfg.fdm { 0.0 } else { -0.2 * ((-((q - 0.4) / 0.05).powi(2)).exp() + (-((q - 0.68) / 0.05).powi(2)).exp()) }; // plank seams
        let out = smax(0.9 * (side - lap), (z - t).max((HULL_S[0] - s).max(s - HULL_S[HULL_S.len() - 1] + 0.6 * (1.0 - q))), 0.15);
        let wall = self.cfg.pick(0.95, 1.15);
        let hold = (0.9 * (side + wall)).max(HULL_S[0] + wall - s).max((s - DECK).max(FLOOR - z));
        let deck = (0.9 * (side + wall * 0.7)).max(DECK + 0.3 - s).max(t - 0.35 - z); // deck sunk inside the rail
        let mut out = smax(out, -hold, 0.1);
        if !self.cfg.fdm {
            let gap = (modulo(vv + 0.6, 1.45) - 0.72).abs() - 0.1; // seams of the floor and deck boards
            let groove = gap.max((if s < DECK { FLOOR - 0.22 } else { t - 0.57 }) - z);
            let inside = (side + wall).max(HULL_S[0] + wall - s);
            out = out.max(-groove.max(inside));
        }
        smax(out, -deck, 0.08)
    }
}

fn boat(cfg: &Cfg, f: &mut Field) {
    f.add(Hull::new(cfg), 0.0);
    let r = cfg.pick(0.42, 0.55);
    let ss = linspace(HULL_S[0] + 0.3, HULL_S[HULL_S.len() - 1] - 0.2, 26).collect::<Vec<_>>();
    for g in [-1.0, 1.0] {
        // rubbing strake under the rail
        f.add(
            Tube::new(
                &ss.iter().copied().map(|s| f_b(s, g * (HALF.at(s) - 0.05), TOP.at(s) - 0.25)).collect::<Vec<_>>(),
                &vec![r; ss.len()],
                false,
            ),
            0.08,
        );
    }
    f.add(
        Tube::new(
            &[-3.6, 0.0, 3.6].into_iter().map(|vv| f_b(HULL_S[0] + 0.3, vv, TOP.at(HULL_S[0]) - 0.2)).collect::<Vec<_>>(),
            &vec![r * 1.1; 3],
            false,
        ),
        0.08,
    );
    f.add(Tube::new(&[f_b(11.3, 0.0, 0.3), f_b(11.5, 0.0, 3.6), f_b(11.6, 0.0, 6.6)], &[0.6, 0.62, 0.7], false), 0.12); // stem post
    f.add(
        Tube::new(
            &[-3.9, 0.0, 3.9].into_iter().map(|vv| f_b(DECK + 0.1, vv, TOP.at(DECK) - 0.45)).collect::<Vec<_>>(),
            &vec![0.5; 3],
            false,
        ),
        0.1,
    ); // deck beam
    for s in [-5.2, -1.4, 2.6] {
        // frames
        for g in [-1.0, 1.0] {
            f.add(
                Tube::new(
                    &[
                        f_b(s, g * (HALF.at(s) * 0.8 - 1.2), FLOOR),
                        f_b(s, g * (HALF.at(s) * 0.86 - 0.8), FLOOR + 0.6),
                        f_b(s, g * (HALF.at(s) - 0.95), TOP.at(s) - 0.4),
                    ],
                    &vec![0.45; 3],
                    false,
                ),
                0.1,
            );
        }
    }
}

/// Jacketed torso in the frame T: a superposed elliptical profile.
struct Torso {
    g: f64,
    f: Vec<Pchip>,
    lo: V3,
    hi: V3,
}

impl Torso {
    fn new(grow: f64) -> Torso {
        let g_ = grow;
        let f_ = (1..4)
            .map(|i| Pchip::new(TORSO.iter().map(|r| r[0]).collect::<Vec<_>>(), TORSO.iter().map(|r| r[i]).collect::<Vec<_>>()))
            .collect::<Vec<_>>();
        Torso { g: g_, f: f_, lo: T.p(v(0.0, 0.0, 3.7)) - V3::splat(7.6), hi: T.p(v(0.0, 0.0, 3.7)) + V3::splat(7.6) }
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
        smax(0.85 * (r - rc - self.g), (TORSO[0][0] - z0).max(z0 - TORSO[TORSO.len() - 1][0]), 0.2)
    }
}

fn on_torso(f: &Field, deg: f64, z: f64) -> Result<(V3, V3)> {
    let a = deg.to_radians();
    let q = f.surface_point(T.p(v(0.0, 0.0, z)), T.r * v(a.sin(), -a.cos(), 0.0), 4.8).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

/// Close-fitting leggings, cross-tied at the calf; bare feet in straw sandals.
fn legs(cfg: &Cfg, f: &mut Field) {
    for sx in [-1.0, 1.0] {
        let (hip, ankle, r) = LEGS[sx];
        let (knee, ankle) = place::two_bone(hip, ankle, 5.0, 5.1, v(0.25 * sx, -1.0, 0.25));
        let l = Local { c: ankle, r, s: 1.0 }; // foot frame: sole at z = -1.75, toes along -y
        let (_th, sh) = ((knee - hip).unit(), (ankle - knee).unit());
        let fr = -((hip - knee).unit() + (ankle - knee).unit() + UP * 0.001).unit();
        f.add(
            Union(
                vec![
                    Box::new(Cone(hip, knee, 1.95, 1.3)),
                    Box::new(Sphere(knee, 1.36)),
                    Box::new(Cone(knee, ankle, 1.22, 0.78)),
                    Box::new(Ellipsoid(knee + sh * 1.7 - fr * 0.42, v(1.12, 1.12, 1.6), place::frame(sh, UP))),
                ],
                0.45,
            ),
            0.5,
        );
        let u = fr.cross(sh).unit();
        for (t0, sg, rr) in [(0.7, -1.0, 0.3), (0.1, 1.0, 0.24), (1.3, 1.0, 0.24)] {
            let m = (fr * sg - sh * (fr * sg).dot(sh)).unit();
            let aa = linspace(-1.2, 1.2, 9).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &aa.iter().copied().map(|a| knee + sh * (t0 + 0.3 * a * a)).collect::<Vec<_>>(),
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
        // gaiter ties
        let n = cfg.choose(3, 2);
        for i in 0..n {
            let c = knee + sh * (1.6 + 2.7 * i as f64 / n as f64);
            f.add(
                Ring(
                    c - fr * 0.18,
                    (sh + u * (0.25 * (-1.0_f64).powf(i as f64))).unit(),
                    1.22 - 0.13 * i as f64 * 3.0 / n as f64,
                    cfg.pick(0.3, 0.42),
                ),
                0.08,
            );
        }
        // foot
        f.add(
            Union(
                vec![
                    Box::new(l.ball(v(0.0, 0.35, -0.8), v(0.72, 0.85, 0.8))),
                    Box::new(l.ball(v(0.0, -0.9, -0.95), v(0.82, 1.5, 0.62))),
                    Box::new(l.ball(v(0.0, -1.9, -1.15), v(0.95, 0.8, 0.45))),
                ],
                0.4,
            ),
            0.25,
        );
        let nt = cfg.choose(5, 3);
        for i in 0..nt {
            let x = (i as f64 / (nt as f64 - 1.0) - 0.5) * 1.55;
            let big = if i == (if sx > 0.0 { 0 } else { nt - 1 }) { 1.25 } else { 1.0 };
            f.add(
                l.cone(
                    v(x * 0.9, -2.2, -1.15),
                    v(x, -2.85 + 0.35 * (x + sx * 0.6).abs(), -1.25),
                    cfg.pick(0.24, 0.36) * big,
                    cfg.pick(0.24, 0.36) * big,
                ),
                0.07,
            );
        }
        // straw sandal: a thick braided sole and straps
        let e = cfg.pick(0.3, 0.45);
        f.add(
            Union(
                [(-2.3, 1.12), (-1.3, 1.15), (-0.3, 0.98), (0.6, 0.95)]
                    .into_iter()
                    .map(|(y, q)| Box::new(l.ball(v(0.0, y, -1.62), v(q, 0.95, e))) as Box<dyn Prim>)
                    .collect::<Vec<_>>(),
                0.2,
            ),
            0.05,
        );
        for (a, b, c) in [
            (v(-1.0, -0.8, -1.4), v(0.0, -1.75, -0.45), v(1.0, -0.8, -1.4)),
            (v(-0.9, 0.3, -1.3), v(0.0, -0.75, 0.1), v(0.9, 0.3, -1.3)),
        ] {
            f.add(Tube::new(&undead::spline(&[l.p(a), l.p(b), l.p(c)], 6), &vec![cfg.pick(0.35, 0.48); 13], false), 0.06);
        }
    }
}

/// One axis of `scipy.ndimage.gaussian_filter`: cut at 4 sigma, mirrored at the ends.
fn smooth(a: &[f64], sigma: f64) -> Vec<f64> {
    let (n, radius) = (a.len() as i64, (4.0 * sigma + 0.5) as i64);
    let w = (-radius..=radius).map(|i| (-0.5 * (i as f64 / sigma).powi(2)).exp()).collect::<Vec<_>>();
    let total: f64 = w.iter().sum();
    let mirrored = |i: i64| a[(if i < 0 { -1 - i } else if i >= n { 2 * n - 1 - i } else { i }) as usize];
    (0..n).map(|i| (-radius..=radius).zip(&w).map(|(j, w)| mirrored(i + j) * w).sum::<f64>() / total).collect()
}

const SKIRT: (usize, usize) = (72, 24); // steps round the waist, heights

/// Two tiers of straw hung from the waist. The radius is tabulated round the waist axis, pushed out by the legs under it.
struct Skirt {
    cfg: Cfg,
    zt: f64,
    zb: f64,
    /// radius by angle from -pi to pi (first and last the same), then by height from zb - 0.6 to zt
    tab: Vec<Vec<f64>>,
    ax: V3,
    n: usize,
    jag: Vec<(f64, f64)>,
}

impl Skirt {
    fn new(cfg: &Cfg, f: &Field, upper: bool, seed: u64) -> Skirt {
        let (zt, zb) = (T.p(v(0.0, 0.0, 1.0))[2], H + if upper { 8.9 } else { 6.4 });
        let (na, nz) = SKIRT;
        let ax = T.r.0[2] / T.r.0[2][2];
        // columns by height; the angles run three times round, so that the smoothing closes the ring
        let columns = linspace(zb - 0.6, zt, nz).map(|z| {
            let c = if z > T.c[2] { T.c + ax * (z - T.c[2]) } else { v(T.c[0], T.c[1], z) };
            let t = ((zt - z) / (zt - H - 6.0)).clamp(0.0, 1.0);
            let ring = linspace(-PI, PI, na + 1).take(na).map(|a| {
                let r = f.surface_point(c, v(a.sin(), -a.cos(), 0.0), 5.6).map_or(0.0, |q| (q - c)[0].hypot((q - c)[1]));
                (2.7 + 1.55 * t.powf(0.8)).max((r + 0.3).min(5.3)) + if upper { 0.45 } else { 0.0 }
            });
            smooth(&ring.collect::<Vec<_>>().repeat(3), 2.2)[na..=2 * na].to_vec()
        });
        let columns = columns.collect::<Vec<_>>();
        let tab = (0..=na).map(|i| smooth(&columns.iter().map(|c| c[i]).collect::<Vec<_>>(), 1.2)).collect();
        let n = cfg.choose(32, 18);
        let mut rng = Rng::new(seed);
        rng.uniforms(-0.35, 0.35, n + 1);
        let (hem, dep) = (rng.uniforms(-0.55, 0.65, n + 1), rng.uniforms(-0.12, 0.12, n + 1));
        Skirt { cfg: *cfg, zt, zb, tab, ax, n, jag: hem.into_iter().zip(dep).collect() }
    }

    fn radius(&self, a: f64, z: f64) -> f64 {
        let (na, nz) = SKIRT;
        let u = (a + PI) / (2.0 * PI) * na as f64;
        let w = (z.clamp(self.zb - 0.6, self.zt) - self.zb + 0.6) / (self.zt - self.zb + 0.6) * (nz - 1) as f64;
        let (i, j) = ((u as usize).min(na - 1), (w as usize).min(nz - 2));
        let (u, w) = (u - i as f64, w - j as f64);
        let row = |i: usize| self.tab[i][j] * (1.0 - w) + self.tab[i][j + 1] * w;
        row(i) * (1.0 - u) + row(i + 1) * u
    }
}

impl Prim for Skirt {
    fn bbox(&self) -> (V3, V3) {
        (v(T.c[0] - 6.8, T.c[1] - 6.8, self.zb - 0.8), v(T.c[0] + 6.8, T.c[1] + 6.8, self.zt + 0.2))
    }
    fn at(&self, p: V3) -> f64 {
        let up = (p[2] - T.c[2]).max(0.0);
        let (x, y) = (p[0] - T.c[0] - self.ax[0] * up, p[1] - T.c[1] - self.ax[1] * up);
        let (a, r) = (x.atan2(-y), x.hypot(y));
        let r = r - self.radius(a, p[2]);
        let drop = ((self.zt - p[2]) / (self.zt - self.zb)).clamp(0.0, 1.0);
        let u = (a / (2.0 * PI) + 0.5) * self.n as f64 + 0.35 * (1.3 * p[2] + 3.0 * a).sin() * drop; // strands wander a little
        let (hem, dep) = self.jag[u.clamp(0.0, self.n as f64) as usize];
        let s = (PI * u).sin().abs();
        let d = 0.75 * (r - self.cfg.pick(0.3, 0.38) * (s.powf(0.7) - 0.6) * (0.4 + 0.6 * drop) - dep * drop);
        // ragged only along the rim: inside, the skirt is solid with a flat underside
        let edge = ((r + 1.7) / 0.9).clamp(0.0, 1.0);
        let hem = self.zb + 0.75 * (1.0 - edge) + edge * (hem * self.cfg.pick(0.9, 0.5) + 0.45 * (1.0 - s)) - p[2];
        smax(d, (0.8 * hem).max(p[2] - self.zt), 0.12)
    }
}

fn clothes(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let fd = cfg.fdm;
    f.add(Torso::new(0.2), 0.4);
    f.add(T.ball(v(0.0, 0.9, 6.0), v(2.5, 1.5, 2.2)), 0.5); // shoulder blades under the cloth
    // creases pulled from the waist to the raised arm, and bunched over the bent side
    for (a0, z0, a1, z1, r) in [
        (-15.0, 1.6, 55.0, 6.0, 0.3),
        (10.0, 1.5, 75.0, 4.6, 0.28),
        (-75.0, 2.0, -20.0, 3.0, 0.32),
        (-85.0, 3.2, -35.0, 4.3, 0.3),
        (150.0, 1.7, 110.0, 5.5, 0.3),
        (185.0, 1.8, 135.0, 6.4, 0.3),
        (215.0, 1.8, 262.0, 3.2, 0.32),
        (205.0, 3.6, 250.0, 4.8, 0.26),
    ] {
        let tt = linspace(0.0, 1.0, 12).collect::<Vec<_>>();
        let aa = tt.iter().copied().map(|t| (a0 + (a1 - a0) * t).to_radians()).collect::<Vec<_>>();
        townsfolk::fold_path(
            f,
            &tt.iter().copied().map(|t| T.p(v(0.0, 0.0, z0 + (z1 - z0) * t + 0.5 * (PI * t).sin()))).collect::<Vec<_>>(),
            &aa.iter().copied().map(|a| T.r * v(a.sin(), -a.cos(), 0.0)).collect::<Vec<_>>(),
            r,
            r * 0.5,
            0.22,
            true,
            0.0,
            4.6,
            1.6,
        );
    }
    // skin in the neck opening, then the crossed collar: his left side over the right
    f.add(T.ball(v(0.0, -1.2, 7.7), v(1.0, 0.75, 1.3)), 0.2);
    for (sg, a1) in [(-1.0, 24.0), (1.0, -30.0)] {
        let mut rays = vec![
            (v(0.0, 0.3, 8.1), v(sg * -0.1, 1.0, 0.8)),
            (v(sg * 0.4, 0.3, 8.1), v(sg * 0.6, 1.0, 0.8)),
            (v(sg * 0.9, 0.0, 8.0), v(sg * 1.0, 0.0, 0.8)),
            (v(sg * 0.9, -0.2, 7.6), v(sg * 0.75, -0.8, 0.6)),
        ];
        rays.extend(
            linspace(7.2, 1.3, 9)
                .zip(linspace(sg * 36.0, a1, 9))
                .map(|(z, a)| (v(0.0, 0.0, z), v(a.to_radians().sin(), -a.to_radians().cos(), 0.0))),
        );
        let pts = {
            let mut list = Vec::new();
            for q in {
                let mut out = Vec::new();
                for (c, d) in rays.iter().copied() {
                    out.push(f.surface_point(T.p(c), T.r * d.unit(), 4.0).ok_or("no surface here")?);
                }
                out
            }
            .into_iter()
            {
                list.push(q);
            }
            list
        };
        let qq = undead::spline(&pts.iter().copied().map(|q| q - human::grad(f, q) * 0.12).collect::<Vec<_>>(), 4);
        f.add(Tube::new(&qq, &vec![cfg.pick(0.52, 0.66); qq.len()], false), 0.05);
    }
    if !fd {
        // running stitches of the patch on the back
        let (q, n) = on_torso(f, 205.0, 5.3)?;
        let pp = Local { c: q, r: place::frame(n, T.r.0[2]) * rot(0.0, 0.0, 8.0), s: 1.0 };
        for i in 0..16 {
            let t = i as f64 / 4.0;
            let c = vec![
                (-1.0 + 2.0 * modulo(t, 1.0), -1.0),
                (1.0, -1.0 + 2.0 * modulo(t, 1.0)),
                (1.0 - 2.0 * modulo(t, 1.0), 1.0),
                (-1.0, 1.0 - 2.0 * modulo(t, 1.0)),
            ][t as usize];
            let p = f.surface_point(pp.p(v(c.0, c.1, -1.0)), n, 2.5).ok_or("no surface here")?;
            f.sub(Sphere(p + n * 0.05, 0.19), 0.05);
        }
    }
    Ok(())
}

/// Straw rope round the waist holding the skirt, knotted at the front, and a gutting knife at the back.
fn belt(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let r = cfg.pick(0.46, 0.6);
    let mut pts: Vec<V3> = Vec::new();
    for a in linspace(0.0, 360.0, 37) {
        let (q, n) = on_torso(f, a, 1.15)?;
        pts.push(q + n * 0.12);
    }
    f.add(Tube::new(&pts, &vec![r; pts.len()], false), 0.05);
    if !cfg.fdm {
        f.apply_ops(&parts::rope(&pts, r));
    }
    let (q, n) = on_torso(f, 18.0, 1.15)?;
    f.add(Sphere(q + n * 0.1, 0.8), 0.1);
    for (x, y) in [(-0.5, 2.0), (0.6, 2.4)] {
        let e = q + n * 0.5 + T.r.0[0] * x - UP * y;
        f.add(
            Tube::new(
                &undead::spline(
                    &[
                        q,
                        q + n * 0.55 - UP * 0.6
                            + T.r.0[0] * x * 0.4,
                        e,
                    ],
                    5,
                ),
                &vec![r * 0.95; 11],
                false,
            ),
            0.06,
        );
    }
    let (q, n) = on_torso(f, 200.0, 1.7)?;
    let k = Local { c: q + n * 0.35, r: place::frame((T.r.0[2].cross(n) * -1.0 - T.r.0[2] * 0.35).unit(), n), s: 1.0 };
    f.add(k.cuboid(v(0.0, 0.0, 1.4), v(0.62, cfg.pick(0.42, 0.58), 1.9), 0.3, M3::ID), 0.08);
    f.add(k.cone(v(0.0, 0.0, -0.5), v(0.0, 0.0, -2.4), 0.5, 0.55), 0.06);
    Ok(())
}

/// One flat feather from root along d.
fn feather(cfg: &Cfg, f: &mut Field, root: V3, d: V3, ln: f64, w: f64, nrm: V3, k: f64) {
    let d = d.unit();
    let nrm = (nrm - d * nrm.dot(d)).unit();
    let m = M3([nrm.cross(d), nrm, d]);
    let t = cfg.pick(0.43, 0.64);
    f.add(Ellipsoid(root + d * ln * 0.5, v(w.max(cfg.pick(0.4, 0.62)), t, ln * 0.55), m), k);
    if !cfg.fdm && w > 0.5 {
        // shaft
        f.add(Cone(root + d * 0.2 + nrm * t * 0.8, root + d * ln * 0.75 + nrm * t * 0.55, 0.13, 0.1), 0.05);
    }
}

/// Cormorant: heavy low body, stiff wedge tail, snaking neck, hooked bill with a fish in it. wings: (elbow, wrist, tip) in the bird's
/// frame for its left wing, mirrored for the right; None = folded.
fn bird(
    cfg: &Cfg,
    f: &mut Field,
    gg: Local,
    neck: &[V3],
    look: V3,
    wings: Option<(V3, V3, V3)>,
    bulge: f64,
    seed: u64,
) -> Result<Vec<V3>> {
    let fd = cfg.fdm;
    let mut rng = Rng::new(seed);
    f.add(
        Union(
            vec![
                Box::new(gg.ball(v(0.0, 0.0, 0.0), v(1.55, 2.7, 1.45))),
                Box::new(gg.ball(v(0.0, -1.4, 0.4), v(1.3, 1.5, 1.35))),
                Box::new(gg.cone(v(0.0, 1.6, 0.0), v(0.0, 3.2, -0.1), 1.0, 0.65)),
            ],
            0.5,
        ),
        0.15,
    );
    let (x, back) = (gg.r.0[0], gg.r.0[1]);
    for i in 0..cfg.choose(5, 3) {
        // tail
        let a = (i as f64 - (cfg.choose(5, 3) as f64 - 1.0) / 2.0) * cfg.pick(0.17, 0.3);
        feather(
            cfg,
            f,
            gg.p(v(a * 2.2, 2.6, -0.1)),
            back * a.cos() + x * a.sin() - gg.r.0[2] * 0.08,
            2.5 - 1.3 * a.abs(),
            0.58,
            gg.r.0[2],
            0.08,
        );
    }
    let qq = undead::spline(neck, 8);
    let u = linspace(0.0, 1.0, qq.len()).collect::<Vec<_>>();
    f.add(
        Tube::new(
            &qq,
            &u.iter().copied().map(|t| interp(t, &[0.0, 0.3, 0.6, 1.0], &[1.15, 0.85, 0.7, 0.68])).collect::<Vec<_>>(),
            false,
        ),
        0.35,
    );
    // scale-like feathers in rows over back and breast
    if !fd {
        for (j, y) in common::arange(-2.0, 2.4, 0.72).enumerate() {
            for a in common::arange(-150.0, 151.0, 27.0) {
                let aa = (a + (if j % 2 != 0 { 13.5 } else { 0.0 })).to_radians();
                let d = gg.r * v(aa.sin(), 0.0, aa.cos());
                let q = f.surface_point(gg.p(v(0.0, y, 0.1)), d, 2.6).ok_or("no surface here")?;
                let n = human::grad(f, q);
                let b = (back - n * back.dot(n)).unit();
                f.add(Ellipsoid(q + b * 0.1, v(0.42, 0.2, 0.52), M3([n.cross(b), n, (b - n * -0.12).unit()])), 0.07);
            }
        }
    }
    // head
    let look = look.unit();
    let side = look.cross(UP).unit();
    let k = Local { c: qq[qq.len() - 1] + look * 0.2, r: M3([side, -look, side.cross(look).unit()]), s: 1.0 };
    f.add(k.ball(v(0.0, 0.0, 0.1), v(0.92, 1.25, 0.92)), 0.2);
    if bulge != 0.0 {
        // the fish stuck above the ring
        f.add(
            Ellipsoid(
                qq[qq.len() - 6] + look * 0.42,
                v(bulge, bulge * 1.05, 1.35),
                place::frame(qq[qq.len() - 3] - qq[qq.len() - 9], UP),
            ),
            0.3,
        );
        f.add(k.ball(v(0.0, -0.75, -0.55), v(0.6, 0.85, 0.5)), 0.25);
    }
    let rt = cfg.pick(0.3, 0.5);
    let op: f64 = 0.32; // gape, half
    f.add(
        Tube::new(
            &[
                k.p(v(0.0, -0.7, 0.2)),
                k.p(v(0.0, -1.9, 0.75 + op * 0.7)),
                k.p(v(0.0, -3.0, 0.8 + op)),
                k.p(v(0.0, -3.45, 0.35 + op)),
            ],
            &[0.46, 0.38, rt + 0.02, rt],
            false,
        ),
        0.08,
    );
    f.add(
        Tube::new(
            &[k.p(v(0.0, -0.7, -0.25)), k.p(v(0.0, -1.8, -0.75 - op * 0.7)), k.p(v(0.0, -2.8, -0.85 - op))],
            &[0.42, 0.34, rt],
            false,
        ),
        0.08,
    );
    for g in [-1.0, 1.0] {
        f.add(k.sphere(v(g * 0.74, -0.35, 0.32), cfg.pick(0.27, 0.34)), 0.03);
        if !fd {
            f.sub(k.sphere(v(g * 1.02, -0.42, 0.34), 0.11), 0.02);
            f.add(k.cone(v(g * 0.5, 0.1, 0.62), v(g * 0.6, -0.8, 0.5), 0.13, 0.13), 0.06);
        }
    }
    // crest
    for i in 0..cfg.choose(3, 1) {
        f.add(k.cone(v(0.0, 0.6, 0.45 - 0.3 * i as f64), v(0.0, 1.55 - 0.1 * i as f64, 0.55 - 0.45 * i as f64), 0.38, rt), 0.08);
    }
    // fish going down head first, its belly and forked tail still out of the bill
    let ff = Local { c: k.p(v(0.0, -1.2, 0.0)), r: k.r * rot(-16.0, 0.0, 0.0), s: 1.0 };
    f.add(
        Union(
            vec![
                Box::new(ff.ball(v(0.0, -1.6, 0.0), v(0.62, 2.1, 0.92))),
                Box::new(ff.cone(v(0.0, -3.0, 0.0), v(0.0, -4.2, 0.0), 0.6, 0.45)),
            ],
            0.3,
        ),
        0.08,
    );
    for g in [-1.0, 1.0] {
        f.add(ff.ell(v(0.0, -4.9, g * 0.62), v(cfg.pick(0.42, 0.7), 1.35, cfg.pick(0.5, 0.72)), rot(-g * 36.0, 0.0, 0.0)), 0.15);
    }
    if !fd {
        for g in [-1.0, 1.0] {
            f.add(ff.ball(v(g * 0.55, -2.3, -0.25), v(0.25, 0.6, 0.3)), 0.08);
        }
    }
    // wings
    for g in [-1.0, 1.0] {
        let Some(wings) = wings else {
            for i in 0..cfg.choose(4, 2) {
                feather(
                    cfg,
                    f,
                    gg.p(v(g * (1.35 - 0.16 * i as f64), -1.0 + 0.55 * i as f64, 0.55 + 0.22 * i as f64)),
                    back + gg.r.0[2] * -0.05 - x * g * 0.14,
                    3.6 - 0.25 * i as f64,
                    0.72,
                    (x * g + gg.r.0[2] * 0.8).unit(),
                    0.06,
                );
            }
            f.add(gg.ball(v(g * 1.3, -1.0, 0.5), v(0.45, 1.3, 0.85)), 0.2);
            continue;
        };
        let m = v(g, 1.0, 1.0);
        let s = gg.p(v(1.0, -1.2, 0.8).zip(m, |a, b| a * b));
        let [e, w, tip] = [wings.0, wings.1, wings.2].map(|p| gg.p(p.zip(m, |a, b| a * b)));
        let (dt, db) = ((tip - w).unit(), (back - gg.r.0[2] * 0.35).unit());
        let nrm = dt.cross(db).unit() * g;
        f.add(Tube::new(&[s, e, w, w + dt * 1.2], &[0.75, 0.52, 0.48, 0.42], false), 0.2);
        let l = (tip - w).len();
        let (npnp, ns) = (cfg.choose(7, 4) as f64, cfg.choose(6, 4) as f64);
        for i in 0..ns as usize {
            // secondaries along the arm
            let t = (i as f64 + 0.3) / ns;
            let p = if t < 0.5 { s + (e - s) * t * 2.0 } else { e + (w - e) * (2.0 * t - 1.0) };
            feather(cfg, f, p, db + dt * (0.1 + 0.3 * t), 2.8 + 0.4 * t, 0.62, nrm, 0.07);
        }
        for i in 0..npnp as usize {
            // primaries fanned from the wrist
            let t = i as f64 / (npnp - 1.0);
            feather(
                cfg,
                f,
                w + dt * 0.35 * t,
                dt * (t * 1.45 + 0.12).sin() + db * (t * 1.45 + 0.12).cos(),
                3.0 + (l - 3.0) * t.powf(0.8),
                0.6,
                nrm,
                0.06,
            );
        }
        for i in 0..cfg.choose(9, 5) {
            // coverts
            let t = (i as f64 + 0.4) / cfg.choose(9, 5) as f64;
            let p = if t < 0.5 { s + (e - s) * t * 2.0 } else { e + (w - e) * (2.0 * t - 1.0) };
            feather(
                cfg,
                f,
                p - nrm * 0.18 - db * 0.45,
                db + dt * (0.1 + 0.4 * t),
                1.7 + 0.12 * rng.uniform(-1.0, 1.0),
                0.5,
                nrm,
                0.07,
            );
            feather(cfg, f, p + nrm * 0.18 - db * 0.45, db + dt * (0.1 + 0.4 * t), 1.65, 0.5, nrm, 0.07);
        }
    }
    Ok(qq)
}

fn birds(cfg: &Cfg, f: &mut Field) -> Result<(Vec<V3>, Vec<V3>)> {
    let q1 = bird(
        cfg,
        f,
        *G1,
        &NECK1,
        (HEAD_C - NECK1[NECK1.len() - 1]).unit() * 0.35 + v(0.75, -0.62, 0.25).unit(),
        Some((v(1.9, -1.1, 2.4), v(2.5, -2.3, 4.6), v(3.0, 0.0, 8.6))),
        1.12,
        3,
    )?;
    // feet on the rail
    for (s, x) in [(0.9, 0.7), (2.7, -0.7)] {
        let foot = f_b(s, -(HALF.at(s) - 0.1), TOP.at(s) + 0.12);
        let hip = G1.p(v(x, 0.5, -0.8));
        let kn = (hip + foot) / 2.0 + G1.r.0[1] * 0.35;
        f.add(Tube::new(&[hip, kn, foot], &[0.95, 0.62, 0.5], false), 0.2);
        for o in (if !cfg.fdm { vec![-0.55, 0.0, 0.55] } else { vec![-0.4, 0.4] }).into_iter() {
            let e = foot + PORT * 0.95 + KEEL * o * 1.2;
            f.add(
                Tube::new(&[foot, foot + (e - foot) * 0.6 + UP * 0.15, e - UP * 0.3], &[0.36, 0.34, cfg.r_feature(0.3)], false),
                0.08,
            );
        }
    }
    let q2 = bird(cfg, f, *G2, &NECK2, v(0.08, -0.8, 0.6), None, 0.98, 8)?;
    let r = cfg.pick(0.32, 0.5);
    for (q, i) in [(&q1, 10), (&q2, 14)] {
        // throat ring
        f.add(Ring(q[i], (q[i + 1] - q[i - 1]).unit(), 0.86, r), 0.04);
    }
    Ok((q1, q2))
}

fn arms(cfg: &Cfg, f: &mut Field) {
    let fd = cfg.fdm;
    let ax_n = undead::spline(&NECK1, 8);
    let axis_r = (ax_n[19] - ax_n[15]).unit();
    for (sx, hand, pole, axis, rh) in
        [(-1.0, HAND_R, v(-0.7, 0.9, 0.5), axis_r, 0.82), (1.0, FIST_L, v(0.9, 0.55, -0.5), v(0.35, -0.75, -0.35).unit(), 0.75)]
    {
        let s = T.p(v(sx * 2.95, 0.1, 7.2 + (if sx > 0.0 { 0.5 } else { 0.0 })));
        let (e, w) = place::two_bone(s, hand, 4.9, 5.2, pole);
        let (d, b) = ((w - e).unit(), (e - s).unit());
        let hand_c = w;
        let w = w - d * 1.25;
        let inn = ((s - e).unit() + d).unit();
        // jacket sleeve, rolled above the elbow; bare forearm
        f.add(
            Union(
                vec![
                    Box::new(Ellipsoid(s + b * 0.4, v(1.6, 1.55, 1.8), place::frame(b, UP))),
                    Box::new(Cone(s, s + (e - s) * 0.8, 1.42, 1.38)),
                ],
                0.3,
            ),
            0.5,
        );
        f.add(
            Union(
                vec![
                    Box::new(Cone(s + (e - s) * 0.6, e, 0.98, 0.88)),
                    Box::new(Sphere(e - inn * 0.1, 0.9)),
                    Box::new(Cone(e, w, 0.92, 0.6)),
                    Box::new(Ellipsoid(e + d * 1.3 + inn * 0.12, v(1.05, 1.0, 1.5), place::frame(d, UP))),
                ],
                0.25,
            ),
            0.12,
        );
        f.add(Cone(w, hand_c - d * 0.35, 0.62, 0.68), 0.15);
        let c = s + (e - s) * 0.78;
        for (t, r) in [(0.0, 1.38), (-0.45, 1.42)] {
            // rolled cuff
            f.add(Ring(c + b * t, b.unit(), r - 0.3, cfg.pick(0.4, 0.5)), 0.1);
        }
        f.add(sculpt::disc(c - b * 0.55, c + b * 0.1, 1.45, 1.4, 0.2), 0.1);
        let u = b.cross(inn).unit();
        for (t0, r) in [(0.9, 0.32), (1.8, 0.3), (2.6, 0.28)] {
            for s0 in [-1.0, 1.0] {
                let aa = linspace(-0.2, 1.3, 9).collect::<Vec<_>>();
                townsfolk::fold_path(
                    f,
                    &aa.iter().copied().map(|a| s + b * (t0 + 0.6 * a)).collect::<Vec<_>>(),
                    &aa.iter().copied().map(|a| inn * a.cos() * 1.0 + u * s0 * a.sin()).collect::<Vec<_>>(),
                    r,
                    r * 0.5,
                    0.2,
                    true,
                    0.0,
                    2.6,
                    1.6,
                );
            }
        }
        f.apply_ops(&human::grip_ops(
            cfg,
            hand_c,
            if sx > 0.0 { axis } else { axis_r },
            (w - hand_c).unit(),
            rh,
            1.15,
            1.0,
            245.0,
            true,
        ));
        if sx > 0.0 {
            f.add(Cone(hand_c - axis * 1.2, hand_c + axis * 1.2, rh, rh), 0.05); // the bunched leashes in the fist
        }
    }
    if fd {
        return;
    }
}

fn leashes(cfg: &Cfg, f: &mut Field, q1: &[V3], q2: &[V3]) {
    let r = cfg.pick(0.46, 0.55);
    let ax = v(0.35, -0.75, -0.35).unit();
    let (h0, h1) = (FIST_L + ax * 1.0, FIST_L - ax * 1.0);
    let mut lines: Vec<Vec<V3>> = Vec::new();
    let (e1, e2) = (q1[10] + v(0.7, -0.5, 0.2).unit() * 0.7, q2[14] + v(0.0, 0.8, 0.0));
    for (e, sag) in [(e1, 1.2), (e2, 0.3)] {
        let p = linspace(0.0, 1.0, 15).map(|t| h0 + (e - h0) * t - UP * 4.0 * sag * t * (1.0 - t)).collect::<Vec<_>>();
        lines.push(p);
        f.add(Sphere(e, r * 1.35), 0.08);
    }
    // spare leash: a hanging coil behind the fist
    lines.push(undead::spline(
        &[
            h0,
            h0 + v(0.9, -0.2, -1.2),
            h0 + v(1.2, 0.2, -3.6),
            h0 + v(0.9, 1.2, -4.6),
            h1 + v(0.9, 0.5, -3.4),
            h1 + v(0.4, 0.3, -1.0),
            h1,
        ],
        6,
    ));
    lines.push(undead::spline(&[h1, h1 + v(0.4, 0.8, 0.0), h1 + v(0.7, 1.2, -1.6), h1 + v(0.6, 1.2, -5.6)], 6));
    f.add(Sphere(lines[lines.len() - 1][lines[lines.len() - 1].len() - 1], r * 1.5), 0.08);
    for q in lines.iter() {
        f.add(Tube::new(&q, &vec![r; q.len()], false), 0.04);
        if !cfg.fdm {
            f.apply_ops(&parts::rope(&q, r * 0.95));
        }
    }
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let fd = cfg.fdm;
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(T.p(v(0.0, 0.1, 8.0)), l.p(v(0.0, 0.35, -1.2)), 1.35, 1.2), 0.35);
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 1.0, 1.0, true);
    f.apply_ops(&{
        let mut all: Vec<Op> = body;
        all.extend(det);
        all
    });
    // calling: mouth open, lower lip pushed down
    f.sub(l.ball(v(0.0, -2.3, -1.52), v(0.46, 0.5, 0.33)), 0.08);
    f.add(l.ball(v(0.0, -2.14, -1.95), v(0.46, 0.22, 0.17)), 0.08);
    if !fd {
        f.add(l.ball(v(0.0, -2.0, -1.28), v(0.36, 0.2, 0.11)), 0.02); // upper teeth
    }
    for sx in [-1.0, 1.0] {
        let q = undead::spline(&[l.p(v(sx * 0.25, -2.32, 0.5)), l.p(v(sx * 0.75, -2.2, 0.74)), l.p(v(sx * 1.3, -1.8, 0.45))], 4);
        f.add(Tube::new(&q, &linspace(cfg.r_feature(0.26), cfg.r_feature(0.18), q.len()).collect::<Vec<_>>(), false), 0.07);
        if !fd {
            f.sub(l.sphere(v(sx * 0.6, -2.24, -0.04), 0.12), 0.03);
        }
        // thin moustache drooping past the mouth
        let q = undead::spline(
            &[
                l.p(v(sx * 0.15, -2.42, -1.12)),
                l.p(v(sx * 0.6, -2.28, -1.25)),
                l.p(v(sx * 0.85, -2.05, -1.9)),
                l.p(v(sx * 0.92, -2.0, -2.5)),
            ],
            4,
        );
        f.add(Tube::new(&q, &linspace(cfg.r_feature(0.24), cfg.r_feature(0.2), q.len()).collect::<Vec<_>>(), false), 0.06);
    }
    for i in 0..cfg.choose(5, 2) {
        // goatee
        let x = (i as f64 / (cfg.choose(5, 2) as f64 - 1.0) - 0.5) * 0.9;
        f.add(
            Tube::new(
                &undead::spline(
                    &[l.p(v(x, -2.05, -2.2)), l.p(v(x * 0.8, -2.45, -2.9)), l.p(v(x * 0.3, -2.45, -3.9 + 0.5 * x.abs()))],
                    4,
                ),
                &linspace(0.34, cfg.r_feature(0.2), 9).collect::<Vec<_>>(),
                false,
            ),
            0.08,
        );
    }
    // headcloth: wound tight round the skull, the peak folded over to the back, knotted over the left ear
    let k = Local { c: l.p(v(0.0, 0.25, 0.75)), r: HEAD_R * rot(-10.0, 0.0, 0.0), s: HS };
    f.add(
        Union(
            vec![
                Box::new(k.ball(v(0.0, 0.0, 0.35), v(2.08, 2.42, 1.75))),
                Box::new(k.ball(v(0.0, 0.5, 1.5), v(1.4, 1.75, 1.0))),
                Box::new(k.cone(v(0.0, 0.2, 1.9), v(0.0, 1.8, 2.3), 0.95, 0.65)),
                Box::new(k.cone(v(0.0, 1.8, 2.3), v(0.0, 2.8, 1.3), 0.65, 0.5)),
            ],
            0.45,
        ),
        0.06,
    );
    // clear the face again below the band
    for (z, tilt) in (if !fd { vec![(0.2, 4.0_f64), (0.75, -5.0)] } else { vec![(0.45, 0.0)] }).into_iter() {
        let a = linspace(0.0, 2.0 * PI, 41).collect::<Vec<_>>();
        let pts = a
            .iter()
            .copied()
            .map(|t| k.p(v(2.07 * t.sin(), -2.42 * t.cos(), z + tilt.to_radians() * 2.0 * t.sin())))
            .collect::<Vec<_>>();
        f.add(Tube::new(&pts, &vec![cfg.pick(0.36, 0.62); 41], false), 0.08);
    }
    for (i, (a0, a1)) in [(-70.0, 60.0), (-40.0, 85.0), (-100.0, 30.0), (110.0, 230.0), (140.0, 260.0)].into_iter().enumerate() {
        // wrapped folds
        let tt = linspace(0.0, 1.0, 11).collect::<Vec<_>>();
        townsfolk::fold_path(
            f,
            &vec![k.p(v(0.0, 0.0, 0.7)); 11],
            &tt.iter()
                .copied()
                .map(|t| {
                    k.r * v(
                        (a0 + (a1 - a0) * t).to_radians().sin(),
                        -(a0 + (a1 - a0) * t).to_radians().cos(),
                        0.45 + 0.9 * (if i % 2 != 0 { t } else { 1.0 - t }),
                    )
                })
                .collect::<Vec<_>>(),
            cfg.pick(0.24, 0.3),
            0.14,
            0.12,
            true,
            0.0,
            4.0,
            1.6,
        );
    }
    let kn = k.p(v(2.15, 0.5, 0.45));
    f.add(Sphere(kn, 0.62), 0.12);
    for (e, w) in [(v(3.0, 1.3, -1.3), 0.62), (v(2.6, 2.0, -0.7), 0.58)] {
        let d = k.p(e) - kn;
        let m = place::frame(d.unit(), k.r.0[0]);
        f.add(Ellipsoid(kn + d * 0.55, v(w, cfg.pick(0.36, 0.55), d.len() * 0.6), m), 0.08);
    }
    // hair at the nape
    for a in [130.0_f64, 150.0, 170.0, 190.0, 210.0, 230.0].map(f64::to_radians) {
        let lock = [(1.75, 1.95, 0.2), (1.65, 1.8, -1.0), (1.3, 1.5, -1.9)].map(|(x, y, z)| l.p(v(x * a.sin(), 0.3 - y * a.cos(), z)));
        f.add(Tube::new(&undead::spline(&lock, 4), &linspace(0.45, cfg.r_feature(0.28), 9).collect::<Vec<_>>(), false), 0.1);
    }
    st.crown = k.p(v(0.0, 0.8, 2.6))[2] - H;
}

fn flame(cfg: &Cfg, f: &mut Field, p: V3, h: f64, r: f64, ph: f64, lean: (f64, f64)) {
    let (mut q, mut rr) = (vec![], vec![]);
    for t in linspace(0.0, 1.0, 26) {
        let w = 1.25 * r * (5.2 * t + ph).sin() * t.powf(0.8);
        q.push(p + v(lean.0 * t * t + w * ph.cos(), lean.1 * t * t + w * ph.sin(), h * t));
        rr.push(
            cfg.pick(0.3, 0.52).max(r * (if t < 0.25 { 0.85 + 0.6 * t } else { ((t - 0.25) / 0.75 * PI / 2.0).cos().powf(0.9) })),
        );
    }
    f.add(Tube::new(&q, &rr, true), 0.22);
}

/// Iron cresset of pine logs on a pole lashed to the stem.
fn fire(cfg: &Cfg, f: &mut Field) {
    let (foot, top) = (f_b(9.6, 0.55, 3.4), at(7.3, -6.9, 13.4));
    let d = (top - foot).unit();
    let rp = cfg.r_haft(0.55);
    let qq = undead::spline(&[foot, foot + (top - foot) * 0.5 + at(0.5, 0.4, -H), top], 8);
    f.add(
        Tube::new(
            &qq,
            &{
                let mut all: Vec<f64> = vec![rp + 0.1; 8];
                all.extend(vec![rp; 9]);
                all
            },
            false,
        ),
        0.1,
    );
    if !cfg.fdm {
        // bamboo nodes
        for i in [3, 6, 9, 12] {
            f.add(Ring(qq[i], (qq[i + 1] - qq[i]).unit(), rp, 0.2), 0.06);
        }
    }
    for t in [0.6, 1.15, 1.7] {
        // lashing to the stem post
        let c = foot + d * t;
        f.add(
            Union(
                vec![Box::new(Ring(c, UP, 0.95, cfg.pick(0.34, 0.45))), Box::new(Cone(c, f_b(11.3, 0.0, 3.6 + t), 0.6, 0.6))],
                0.1,
            ),
            0.05,
        );
    }
    let k = Local { c: top, r: rot(0.0, 4.0, 0.0), s: 1.0 };
    let r = cfg.pick(0.4, 0.54);
    f.add(sculpt::disc(k.p(v(0.0, 0.0, -0.9)), k.p(v(0.0, 0.0, 0.35)), 0.85, 1.35, 0.15), 0.08);
    let n = cfg.choose(8, 6);
    for i in 0..n {
        let a = 2.0 * PI * (i as f64 + 0.5) / n as f64;
        let c = v(a.cos(), a.sin(), 0.0);
        f.add(
            Tube::new(
                &undead::spline(&[k.p(c * 0.9), k.p(c * 1.75 + UP * 1.0), k.p(c * 2.0 + UP * 2.6), k.p(c * 2.25 + UP * 3.5)], 4),
                &vec![r; 13],
                false,
            ),
            0.06,
        );
    }
    f.add(Ring(k.p(v(0.0, 0.0, 1.25)), k.r.0[2].unit(), 1.85, r), 0.05);
    f.add(Ring(k.p(v(0.0, 0.0, 2.7)), k.r.0[2].unit(), 2.05, r), 0.05);
    f.add(k.cone(v(0.0, 0.0, 0.6), v(0.0, 0.0, 2.2), 1.2, 1.45), 0.1); // embers
    for (a, z, t) in [(15.0_f64, 2.6, 14.0_f64), (80.0, 2.9, -12.0), (140.0, 3.3, 16.0)] {
        // split logs
        let c = v(a.to_radians().cos(), a.to_radians().sin(), t.to_radians().sin());
        f.add(sculpt::disc(k.p(v(0.0, 0.0, z) - c * 1.95), k.p(v(0.0, 0.0, z) + c * 1.95), 0.62, 0.55, 0.12), 0.08);
    }
    for (x, y, h, q, ph) in [
        (0.1, 0.1, 6.6, 1.0, 0.5),
        (-0.9, 0.3, 4.9, 0.8, 2.1),
        (0.9, -0.5, 4.5, 0.78, 3.4),
        (-0.2, -1.0, 4.9, 0.8, 5.1),
        (0.4, 1.0, 4.0, 0.72, 1.2),
        (-1.3, -0.75, 2.9, 0.75, 4.2),
        (1.3, 0.6, 2.7, 0.75, 0.0),
    ]
    .into_iter()
    .take(cfg.choose(7, 5))
    {
        flame(cfg, f, k.p(v(x, y, 3.0)), h, q, ph, (0.7 + 0.2 * x, 0.6 + 0.2 * y));
    }
}

fn catch(cfg: &Cfg, f: &mut Field) {
    let c = f_b(-7.2, 0.3, FLOOR - 0.15);
    let (ops, top) = townsfolk::basket_ops(cfg, c, UP, PORT, 2.5, 2.05, 3.9, 0.7, false);
    f.apply_ops(&ops);
    f.add(Ellipsoid(top - UP * 1.4, v(2.1, 2.1, 1.3), M3::ID), 0.1);
    for ((x, y), a, lean, s) in
        [((-0.8, 0.2), 20.0_f64, 0.5_f64, 0.72), ((0.8, 0.6), 200.0, 0.4, 0.68), ((0.2, -0.8), 110.0, 0.55, 0.7)]
    {
        // tails up out of the basket
        let d = v(a.to_radians().cos() * lean, a.to_radians().sin() * lean, 1.0).unit();
        let sd = d.cross(v((a * 2.0).to_radians().sin(), (a * 2.0).to_radians().cos(), 0.1)).unit();
        let p = top + v(x, y, -2.4);
        let l = Local { c: p, r: M3([sd, d.cross(sd), d]), s };
        f.add(
            Union(
                vec![
                    Box::new(l.ball(v(0.0, 0.0, 2.0), v(0.95, 1.6, 2.6))),
                    Box::new(l.cone(v(0.0, 0.0, 3.8), v(0.0, 0.0, 5.2), 0.75, 0.55)),
                ],
                0.3,
            ),
            0.08,
        );
        let tk = cfg.pick(0.55, 0.95);
        for g in [-1.0, 1.0] {
            f.add(l.ell(v(0.0, g * 1.0, 6.2), v(tk * 1.15, cfg.pick(0.75, 1.0), 2.0), rot(-g * 36.0, 0.0, 0.0)), 0.15);
        }
    }
}

/// Night river: a light chop, the bow wave spreading along both sides, rings round the swimming bird.
fn water_ops(r_top: f64, seed: u64) -> Vec<Op> {
    let (n1, n2) = (Noise2::new(2.4, seed), Noise2::new(1.1, seed + 1));
    let c2 = G2.c;
    let fnfn = move |p: V3| {
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let (s, vv) = (p[0] * KEEL[0] + p[1] * KEEL[1], p[0] * PORT[0] + p[1] * PORT[1]);
        let h = 0.12 * n1.at(p[0], p[1]) + 0.05 * n2.at(p[0], p[1]);
        let gap = vv.abs() - HALF.at(s.clamp(HULL_S[0], HULL_S[HULL_S.len() - 1])) * 0.82;
        let run = ((11.5 - s) / 22.0).clamp(0.0, 1.0);
        let wob = gap + 0.3 * n1.at(p[0], p[1]);
        let h = h
            + 0.55 * (-((wob - 0.35 - 1.5 * run) / 0.55).powi(2)).exp() * (1.0 - 0.55 * run)
            + 0.28 * (-((wob - 2.0 - 3.0 * run) / 0.6).powi(2)).exp();
        let q = ((p[0] - c2[0]) / 0.75).hypot((p[1] - c2[1]) / 1.15);
        let h = h + 0.24 * (2.0 * PI * (q - 2.3) / 1.3).cos() * (-(q - 2.3).abs() / 1.8).exp();
        let top = H + WATER + h - 0.65 * ((r - r_top + 1.1) / 0.9).clamp(0.0, 1.0).powi(2);
        (0.7 * (p[2] - top)).max(r - r_top - 1.0)
    };
    vec![add(Func(fnfn, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 1.7)), 0.0)]
}

fn trim(f: &mut Field, r: f64, r_top: f64) -> Result<Manifold> {
    f.map(|p, d| {
        let rim = (p[0].powi(2) + p[1].powi(2)).sqrt() - (if p[2] < H + 1.0 { r_top - 0.1 } else { r - 0.1 });
        d.max(H - 0.6 - p[2]).max(rim)
    });
    f.fill_voids();
    Ok(f.to_solid()?)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1815;
    let mut st = State::default();
    let (r, _, r_top) = base_dims(DIAM);
    let h = cfg.vox(0.124);
    let mut f = Field::new(at(-r, -r, 0.5), at(r, r, 31.5), h);
    legs(cfg, &mut f);
    f.add(Torso::new(0.0), 0.4);
    let tiers: Vec<Box<dyn Prim>> = vec![Box::new(Skirt::new(cfg, &f, false, seed)), Box::new(Skirt::new(cfg, &f, true, seed + 1))];
    for s in tiers.into_iter() {
        f.add(s, 0.05);
    }
    clothes(cfg, &mut f)?;
    belt(cfg, &mut f)?;
    arms(cfg, &mut f);
    head(cfg, &mut st, &mut f);
    let mut b = Field::new(at(-r, -r, -0.7), at(r, r, 24.5), h);
    boat(cfg, &mut b);
    catch(cfg, &mut b);
    fire(cfg, &mut b);
    let (q1, q2) = birds(cfg, &mut b)?;
    leashes(cfg, &mut f, &q1, &q2);
    let out = textured_base(DIAM, Style::Rocky, seed, cfg)?
        .union(&trim(&mut Field::from_ops(&water_ops(r_top, seed), h, 0.6), r, r_top)?)
        .union(&trim(&mut b, r, r_top)?)
        .union(&trim(&mut f, r, r_top)?);
    let out = largest(out);
    figure(out, &[("crown", st.crown)])
}
