//! Domovoi, Small, 25 mm base: the household spirit of Slavic folklore, a little old man covered head to foot
//! in shaggy grey hair who lives behind the stove. He guards the house and plays tricks when he is neglected.
use crate::Built;
use crate::Cfg;
use crate::Manifold;
use crate::Result;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::V3;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::common;
use crate::kits::limbs;
use crate::kits::monster::pelt::seg_dist;
use crate::kits::parts::plank_floor;
use crate::mesh::corners;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::smax;
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
/// top of the planks
const FLOOR: f64 = 0.4;
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-1.0, -3.9, 10.6), r: rot(-10.0, -5.0, 16.0), s: 1.0 });
const HIP: Pair<V3> = Pair([v(-2.5, -1.2, 4.6), v(-0.7, -1.7, 4.6)]);
const KNEE: Pair<V3> = Pair([v(-3.6, -1.3, 2.9), v(0.5, -3.9, 3.5)]);
const ANK: Pair<V3> = Pair([v(-4.3, 1.0, 1.75), v(0.6, -4.6, 1.2)]);
const SHO: Pair<V3> = Pair([v(-3.3, -2.1, 8.5), v(0.9, -2.7, 8.3)]);
const ELB: Pair<V3> = Pair([v(-6.1, -1.0, 9.0), v(3.4, -3.3, 6.8)]);
const WRI: Pair<V3> = Pair([v(-6.7, -1.9, 11.7), v(4.4, -5.3, 7.5)]);
const BROOM: V3 = v(-6.7, -2.6, 13.0);
const BROOM_AX: V3 = v(0.3030457633656632, 0.5050762722761053, 0.8081220356417687);
static STOVE: LazyLock<Local> = LazyLock::new(|| Local { c: v(2.35, 5.35, 0.0), r: M3::ID, s: 1.0 });
const BONES: [(Pair<V3>, Pair<V3>, f64); 3] = [
    (Pair([v(-3.3, -2.1, 8.5), v(0.9, -2.7, 8.3)]), Pair([v(-6.1, -1.0, 9.0), v(3.4, -3.3, 6.8)]), 0.5),
    (Pair([v(-6.1, -1.0, 9.0), v(3.4, -3.3, 6.8)]), Pair([v(-6.7, -1.9, 11.7), v(4.4, -5.3, 7.5)]), 0.5),
    (Pair([v(-2.5, -1.2, 4.6), v(-0.7, -1.7, 4.6)]), Pair([v(-3.6, -1.3, 2.9), v(0.5, -3.9, 3.5)]), 0.7),
];
/// half width, half depth, height to the sleeping ledge
const SW: f64 = 4.6;
const SD: f64 = 2.8;
const SH: f64 = 9.6;
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    head_top: f64,
}

fn clip(f: &mut Field, rt: f64) {
    f.map(|p, dist| dist.max(((p[0] * p[0] + p[1] * p[1]).sqrt() - rt).max(-0.6 - p[2])));
}

fn body(f: &mut Field) {
    f.add(Ellipsoid(v(-1.6, -1.6, 5.2), v(2.25, 1.95, 1.9), M3::ID), 0.3);
    f.add(Ellipsoid(v(-1.4, -2.2, 7.3), v(2.35, 1.95, 2.2), rot(14.0, 0.0, 0.0)), 0.6);
    f.add(Cone(SHO[-1.0] + v(0.6, 0.0, 0.0), SHO[1.0] - v(0.6, 0.0, 0.0), 1.15, 1.15), 0.6);
    f.add(Cone(v(-1.2, -2.6, 8.6), HEAD.p(v(0.0, 0.4, -0.6)), 1.35, 1.3), 0.4);
    for s in [-1.0, 1.0] {
        f.add(Cone(HIP[s], KNEE[s], 1.25, 0.98), 0.4);
        f.add(Cone(KNEE[s], ANK[s], 0.95, 0.68), 0.25);
        let (sh, el, wr) = (SHO[s], ELB[s], WRI[s]);
        f.add(Sphere(sh, 1.15), 0.4);
        f.add(Cone(sh, el, 0.95, 0.78), 0.35);
        f.add(Cone(el, wr, 0.8, 0.55), 0.2);
        f.add(limbs::seg(el, el + (wr - el) * 0.75, 0.9), 0.25);
    }
}

/// Locks of three strands on the body surface, combed along the nearest limb and hanging.
/// A few sit elsewhere than in the Python original (#2182): see `corners`. One corner that comes up in place of its neighbor is 0.777 mm
/// from a lock, just under `gap`, so the 147th lock is left out and the random numbers of all later ones shift by one place.
fn fur(cfg: &Cfg, f: &mut Field, rng: &mut Rng) -> Result<()> {
    let m = corners(&f.to_solid()?);
    let pts = rng.permutation(m.len()).into_iter().map(|i| m[i]).collect::<Vec<_>>();
    let normals = pts
        .iter()
        .map(|&p| {
            let g = V3([0, 1, 2].map(|k| {
                let e = M3::ID.0[k] * f.h;
                f.sample(p + e) - f.sample(p - e)
            }));
            g / (g.len() + 1e-9)
        })
        .collect::<Vec<_>>();
    let mut segs = vec![(v(-1.3, -2.4, 8.6), v(-1.6, -1.6, 4.6), 0.0)];
    for (a, b, w) in BONES {
        for s in [-1.0, 1.0] {
            segs.push((a[s], b[s], w));
        }
    }
    let shift = [2.1, 0.9, 0.9, 0.7, 0.7, 1.1, 1.1];
    let mut kept: Vec<V3> = Vec::new();
    let mut out = Vec::new();
    let gap = cfg.pick(0.78, 1.25);
    for (p, n) in pts.iter().copied().zip(normals.iter().copied()) {
        let mut i = 0;
        let mut best = f64::INFINITY;
        for (j, &(a, b, _)) in segs.iter().enumerate() {
            let q = seg_dist(p, a, b) - shift[j];
            if q < best {
                best = q;
                i = j;
            }
        }
        let (a, b, w) = segs[i];
        let t = ((p - a).dot(b - a) / (b - a).dot(b - a)).clamp(0.0, 1.0);
        // the small margin decides the points on this plane, which is a plane of the grid, as in the first version
        if (i == 3 || i == 4) && t > 0.8 || p[2] < 2.9 + 1e-6 || (p - HEAD.c).len() < 2.4 {
            continue;
        }
        if kept.iter().any(|&k| (k - p).dot(k - p) < gap * gap) {
            continue;
        }
        kept.push(p);
        let d = (b - a).unit() * w + v(0.0, 0.12, -1.0) * (if i == 0 { 1.0 } else { 0.6 }) + rng.normal3(0.0, 1.0) * 0.12;
        let l = (if i == 0 || i == 5 || i == 6 { 2.0 } else { 1.6 }) * rng.uniform(0.8, 1.2);
        out.push((p, n, (d - n * d.dot(n)).unit(), l));
    }
    let r = cfg.pick(0.31, 0.56);
    for (p, n, d, l) in out.iter().copied() {
        let sd = n.cross(d);
        let c = sd * rng.uniform(-0.25, 0.25);
        let pp = vec![
            p - n * 0.3,
            p + d * l * 0.35 + n * 0.16,
            p + d * l * 0.7 + n * 0.2 + c * 0.5,
            p + d * l + n * rng.uniform(0.05, 0.35) + c,
        ];
        for q in cfg.choose(vec![-1.0, 0.0, 1.0], vec![0.0]).into_iter() {
            f.add(
                limbs::limb(
                    &pp.iter().copied().zip([0.22, 0.34, 0.24, 0.04]).map(|(vv, o)| vv + sd * q * o).collect::<Vec<_>>(),
                    &[r, r * 1.08, r, r * 0.95],
                    4,
                ),
                0.04,
            );
        }
    }
    Ok(())
}

/// Height 0..1 of a diagonal bast plait: each strip is long one way, rounded across, dipping where it goes under.
fn plait(u: f64, vv: f64) -> f64 {
    let (fu, fv) = ((PI * modulo(u, 1.0)).sin(), (PI * modulo(vv, 1.0)).sin());
    let over = modulo(u.floor() + vv.floor(), 2.0) == 0.0;
    (if over { 1.0_f64.min(3.0 * fu) * fv.sqrt() } else { 1.0_f64.min(3.0 * fv) * fu.sqrt() }) * (0.75 + 0.25 * f64::from(over))
}

/// Wrapped shins with crossed cords, plaited bast shoes.
fn feet(cfg: &Cfg, f: &mut Field) {
    for (s, yaw, pit) in [(-1.0, -14.0, -24.0), (1.0, 8.0, 0.0)] {
        let (an, kn) = (ANK[s], KNEE[s]);
        let ax = (kn - an).unit();
        let r = limbs::along(ax);
        let l = (kn - an).len();
        let rad = |t: f64| 0.72 + 0.3 * t;
        f.add(Cone(an, an + ax * l * 0.8, 0.72, 0.94), 0.06);
        for ph in [0.0, PI] {
            // cords
            let c = linspace(0.0, 1.0, 22)
                .map(|t| (t, 2.0 * PI * 0.9 * t * (if ph != 0.0 { 1.0 } else { -1.0 })))
                .map(|(t, q)| an + ax * l * 0.8 * t + (r.0[0] * (ph + q).cos() + r.0[1] * (ph + q).sin()) * rad(t))
                .collect::<Vec<_>>();
            for (a, b) in c[..c.len() - 1].iter().copied().zip(c[1..].iter().copied()) {
                f.add(Cone(a, b, cfg.pick(0.2, 0.3), cfg.pick(0.2, 0.3)), 0.03);
            }
        }
        let ss = Local { c: an, r: rot(0.0, 0.0, yaw) * rot(pit, 0.0, 0.0), s: 1.0 };
        let g = cfg.pick(0.72, 1.0);
        let shoe = {
            let cfg = *cfg;
            move |q: V3| {
                let p = (0..3)
                    .map(|i| (q[0] - ss.c[0]) * ss.r.0[i][0] + (q[1] - ss.c[1]) * ss.r.0[i][1] + (q[2] - ss.c[2]) * ss.r.0[i][2])
                    .collect::<Vec<_>>();
                let y = p[1] + 0.75;
                let e = (((p[0].abs() / 0.98).powi(2) + (y.abs() / 1.75).powi(2) + ((p[2] + 0.2) / 0.78).powi(2)).sqrt() - 1.0)
                    * 0.85;
                let (u, vv) = ((p[0] + y) / g, (p[0] - y) / g); // diagonal plait
                let chk = plait(u, vv);
                smax(e - cfg.pick(0.13, 0.08) * chk, -0.72 - p[2], 0.1) * 0.8
            }
        };
        f.add(Func(shoe, ss.c - V3::splat(2.9), ss.c + V3::splat(2.9)), 0.05);
        f.add(Ring(ss.p(v(0.0, 0.1, 0.42)), (ss.r * v(0.0, 0.1, 1.0)).unit(), 0.78, cfg.pick(0.24, 0.34)), 0.04); // rim
    }
}

fn sash(cfg: &Cfg, f: &mut Field) {
    let c = v(-1.55, -1.75, 5.75);
    let ring = |a: f64, x: f64| c + v((2.55 + x) * a.sin(), -(2.25 + x) * a.cos(), 0.1 * (2.0 * a).sin());
    let th = linspace(0.0, 2.0 * PI, 49).collect::<Vec<_>>();
    for dz in cfg.choose(vec![-0.42, 0.0, 0.42], vec![-0.35, 0.35]).into_iter() {
        for (a, b) in th[..th.len() - 1].iter().copied().zip(th[1..].iter().copied()) {
            f.add(
                Cone(ring(a, 0.0) + v(0.0, 0.0, dz), ring(b, 0.0) + v(0.0, 0.0, dz), cfg.pick(0.33, 0.52), cfg.pick(0.33, 0.52)),
                0.04,
            );
        }
    }
    let k0 = ring(-0.95, 0.35); // knot on his right hip, two fringed ends blown back
    f.add(Ellipsoid(k0, v(0.6, 0.55, 0.6), M3::ID), 0.06);
    for (mut d, l) in [(v(-0.55, 0.1, -1.0), 2.5), (v(-1.0, 0.45, -0.5), 2.3)] {
        d = d.unit();
        for o in cfg.choose(vec![-0.28, 0.28], vec![0.0]).into_iter() {
            let sd = d.cross(v(0.0, 1.0, 0.0)).unit() * o;
            f.add(
                limbs::limb(
                    &[k0, k0 + d * l * 0.5 + sd + v(0.0, 0.0, 0.15), k0 + d * l + sd * 1.7],
                    &[0.34, cfg.pick(0.36, 0.55), cfg.pick(0.36, 0.55)],
                    6,
                ),
                0.05,
            );
        }
    }
}

fn head(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let h = *HEAD;
    f.add(h.ball(v(0.0, 0.2, 0.3), v(2.05, 2.05, 2.05)), 0.3);
    f.add(h.ball(v(0.0, -1.0, -1.0), v(1.45, 1.1, 1.35)), 0.3);
    f.add(h.ball(v(0.0, -1.55, -2.3), v(1.0, 0.8, 0.55)), 0.2); // dropped jaw
    f.sub(h.ball(v(0.0, -2.35, -1.5), v(0.8, 0.95, 0.62)), 0.06); // shouting mouth
    f.add(h.ball(v(0.0, -1.8, -1.98), v(0.45, 0.5, 0.22)), 0.05); // tongue
    for x in [-0.32, 0.36] {
        // the two teeth he has left
        f.add(h.cone(v(x, -2.0, -0.9), v(x, -2.12, -1.25), cfg.pick(0.24, 0.3), cfg.pick(0.24, 0.3)), 0.02);
    }
    f.add(h.cone(v(0.0, -1.95, 0.55), v(0.0, -2.65, -0.15), 0.4, 0.62), 0.15); // nose
    for s in [-1.0, 1.0] {
        f.add(h.sphere(v(s * 0.48, -2.45, -0.28), 0.36), 0.1);
        f.add(h.ell(v(s * 1.15, -1.6, -0.3), v(0.62, 0.55, 0.45), rot(0.0, s * 20.0, 0.0)), 0.2); // cheekbone
        let e = v(s * 0.82, -1.72, 0.55);
        f.sub(h.sphere(e, 0.58), 0.1);
        f.add(h.sphere(e + v(0.0, 0.08, 0.0), 0.47), 0.02);
        if !cfg.fdm {
            f.sub(h.sphere(e + v(-s * 0.03, -0.44, -0.02), 0.17), 0.03);
            f.add(
                limbs::limb(
                    &[(s * 0.4, -2.05, 0.18), (s * 0.85, -2.1, 0.02), (s * 1.3, -1.75, 0.2)]
                        .into_iter()
                        .map(|p| h.p(v(p.0, p.1, p.2)))
                        .collect::<Vec<_>>(),
                    &[0.15, 0.18, 0.14],
                    5,
                ),
                0.06,
            ); // bag under the eye
        }
        for (o, u) in cfg.choose(vec![(0.0, 0.0), (0.12, 0.28), (-0.1, 0.5)], vec![(0.0, 0.1)]) {
            // tufted brow, down at the nose
            f.add(
                limbs::limb(
                    &[
                        (s * 0.18, -2.25, 0.8 + u * 0.6),
                        (s * 0.85, -2.4 + o, 1.12 + u),
                        (s * 1.45, -1.95 + o * 0.5, 1.3 + u),
                        (s * 1.85, -1.5, 1.3 + 1.1 * u),
                    ]
                    .into_iter()
                    .map(|p| h.p(v(p.0, p.1, p.2)))
                    .collect::<Vec<_>>(),
                    &[cfg.pick(0.3, 0.56), cfg.pick(0.34, 0.6), cfg.pick(0.32, 0.6), cfg.pick(0.3, 0.56)],
                    6,
                ),
                0.05,
            );
        }
        if !cfg.fdm {
            // furrows across the forehead
            for (z, y) in [(1.75, -1.62), (2.0, -1.4)] {
                f.add(
                    limbs::limb(
                        &[(0.0, y - 0.02, z - 0.1), (s * 0.45, y, z), (s * 0.9, y + 0.32, z - 0.12)]
                            .into_iter()
                            .map(|p| h.p(v(p.0, p.1, p.2)))
                            .collect::<Vec<_>>(),
                        &[0.16, 0.17, 0.13],
                        5,
                    ),
                    0.08,
                );
            }
        }
        // pointed ear
        let r = rot(14.0, s * 62.0, s * 24.0);
        let c = v(s * 1.75, -0.1, 0.1);
        f.add(h.ell(c + r * v(0.0, 0.0, 0.95), v(0.62, cfg.pick(0.4, 0.58), 1.35), r), 0.12);
        f.add(h.cone(c + r * v(0.0, 0.0, 1.4), c + r * v(0.0, 0.1, 2.45), 0.42, cfg.pick(0.31, 0.5)), 0.15);
        if !cfg.fdm {
            f.sub(h.ell(c + r * v(0.0, -0.5, 1.0), v(0.34, 0.3, 0.8), r), 0.06);
        }
        // moustache
        for j in 0..cfg.choose(3, 1) {
            let o = 0.24 * j as f64;
            f.add(
                limbs::limb(
                    &[
                        (s * 0.12, -2.5, -0.66),
                        (s * 0.8, -2.5, -0.72 - o * 0.7),
                        (s * 1.45, -2.05, -1.15 - o * 1.3),
                        (s * 1.95, -1.75, -1.75 - 1.6 * o),
                    ]
                    .into_iter()
                    .map(|p| h.p(v(p.0, p.1, p.2)))
                    .collect::<Vec<_>>(),
                    &[cfg.pick(0.3, 0.5), cfg.pick(0.34, 0.52), cfg.pick(0.32, 0.5), cfg.pick(0.3, 0.5)],
                    6,
                ),
                0.05,
            );
        }
    }
    // hair streaming back from the brow
    let r = cfg.pick(0.32, 0.55);
    for _ in 0..cfg.choose(120, 34) {
        let z = rng.uniform(-0.75, 1.0);
        let a = rng.uniform(-PI, PI);
        let d = v(a.cos() * (1.0 - z * z).sqrt(), a.sin() * (1.0 - z * z).sqrt(), z);
        if d[1] < -0.35 && z < 0.75 || d[0].abs() > 0.75 && (-0.45 < z && z < 0.4) && d[1] < 0.3 {
            continue;
        }
        let q = v(0.0, 0.2, 0.3) + d * 1.95;
        let t = v(d[0] * 0.45, 1.0, 0.25 - 0.55 * 0.0_f64.max(d[1])) + rng.normal3(0.0, 1.0) * 0.12;
        let t = (t - d * 0.0_f64.min(t.dot(d)) * 1.0).unit();
        let l = rng.uniform(1.8, 2.7);
        let pp = vec![
            q - d * 0.2,
            q + t * l * 0.4 + d * 0.2,
            q + t * l * 0.75 + d * 0.15 - v(0.0, 0.0, 0.15),
            q + t * l + v(0.0, 0.0, 0.1),
        ];
        let sd = d.cross(t);
        for g in cfg.choose(vec![-1.0, 1.0], vec![0.0]).into_iter() {
            f.add(
                limbs::limb(
                    &pp.iter().copied().zip([0.2, 0.26, 0.18, 0.04]).map(|(vv, w)| h.p(vv + sd * g * w)).collect::<Vec<_>>(),
                    &[r, r * 1.1, r, r * 0.95],
                    4,
                ),
                0.05,
            );
        }
    }
}

/// To the knees, blown to his right, drawn into a cord near the tip.
fn beard(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let cc = [HEAD.p(v(0.0, -1.45, -2.75)), v(-0.95, -5.8, 6.6), v(-1.7, -6.0, 5.0), v(-2.9, -5.7, 3.7), v(-4.4, -5.8, 2.7)];
    let w: [f64; 5] = [1.3, 1.45, 1.15, 0.6, 0.6];
    f.add(limbs::limb(&cc[..4], &[0.8, 1.05, 0.8, 0.5], 8), 0.2);
    f.add(Cone(cc[1] + v(0.0, 0.3, 0.4), v(-1.2, -3.6, 6.6), 0.9, 1.0), 0.4); // tied to the chest, no gap behind
    f.add(Cone(cc[2], v(-1.5, -3.2, 5.2), 0.65, 0.8), 0.4);
    let r = cfg.pick(0.31, 0.55);
    let n = cfg.choose(22, 9);
    for i in 0..n {
        let a = 2.0 * PI * i as f64 / n as f64;
        let ph = rng.uniform(0.0, 6.28);
        let mut p: Vec<V3> = Vec::new();
        for (j, (mut c, mut ww)) in cc.iter().copied().zip(w.iter().copied()).enumerate() {
            let t = (cc[(j + 1).min(4)] - cc[j.saturating_sub(1)]).unit();
            let u = t.cross(v(0.0, 1.0, 0.0)).unit();
            let vv = t.cross(u);
            let b = a + 0.22 * (ph + j as f64 * 1.9).sin();
            if j == 4 {
                // ragged tip
                c = c + t * rng.uniform(-0.5, 0.9);
                ww = ww * rng.uniform(0.3, 1.1);
            }
            p.push(c + (u * b.cos() * ww + vv * b.sin() * ww * 0.72) * (if j < 4 { 0.86 } else { 1.0 }));
        }
        f.add(limbs::limb(&p, &[r * 1.1, r * 1.25, r * 1.15, r, r], 7), 0.05);
    }
    let t = (cc[4] - cc[2]).unit();
    let q = cc[3] + t * 0.15;
    f.add(Ring(q, t.unit(), 0.72, cfg.pick(0.3, 0.42)), 0.04);
    f.add(Ring(q + t * 0.42, t.unit(), 0.68, cfg.pick(0.28, 0.4)), 0.04);
}

/// Right hand closed round the haft: four fingers over the knuckles, thumb across them.
fn fist(cfg: &Cfg, f: &mut Field) {
    let (c, ax, wr, rh) = (BROOM, BROOM_AX, WRI[-1.0], 0.45);
    let r = cfg.pick(0.34, 0.52);
    let palm = wr - c + v(-0.2, 0.5, 0.0);
    let palm = (palm - ax * palm.dot(ax)).unit();
    let b = -ax.cross(palm);
    f.add(Cone(wr, c + palm * 0.7, 0.56, 0.66), 0.25);
    f.add(Ellipsoid(c + palm * 0.7, v(0.55, 0.75, 1.15), M3([palm, ax.cross(palm), ax])), 0.15);
    let pt = |o: f64, a: f64| c + ax * o + (palm * a.to_radians().cos() + b * a.to_radians().sin()) * (rh + r * 0.75);
    for (o, j) in cfg
        .choose(vec![(-1.0, 0.0), (-0.35, 7.0), (0.32, 9.0), (0.98, 2.0)], vec![(-0.95, 0.0), (0.0, 6.0), (0.95, 0.0)])
        .into_iter()
    {
        let q = vec![pt(o * 0.9, 15.0) + palm * 0.25, pt(o, 72.0 + j) + b * 0.12, pt(o, 145.0 + j), pt(o * 0.95, 215.0 + j)];
        for i in 0..3 {
            f.add(Cone(q[i], q[i + 1], r * (1.08 - 0.05 * i as f64), r * (1.02 - 0.05 * i as f64)), 0.04);
            f.add(Sphere(q[i], r * (1.24 - 0.06 * i as f64)), 0.06);
        }
    }
    f.add(
        limbs::limb(
            &[pt(0.7, -25.0) + palm * 0.2, pt(1.3, -80.0), pt(1.2, -140.0), pt(0.9, -175.0)],
            &[r * 1.2, r * 1.15, r * 1.1, r],
            6,
        ),
        0.05,
    );
}

/// Left hand: index finger out at the mouse, the rest curled, thumb cocked.
fn point(cfg: &Cfg, f: &mut Field) {
    let r = cfg.pick(0.33, 0.52);
    let wr = WRI[1.0];
    let d = v(0.12, -0.9, -0.32).unit();
    let h = Local {
        c: wr + d * 0.95,
        r: M3([v(0.0, 0.0, 1.0).cross(-d).unit(), -d, v(0.0, 0.0, 1.0).cross(-d).unit().cross(-d)]),
        s: 1.0,
    };
    f.add(Cone(wr, h.p(v(0.0, 0.2, 0.0)), 0.56, 0.6), 0.2);
    f.add(h.ball(v(0.0, 0.0, 0.0), v(0.95, 0.95, 0.55)), 0.15);
    let x0: f64 = -0.68;
    let pp = [(x0, -0.6, 0.1), (x0 - 0.03, -1.55, 0.2), (x0, -2.35, 0.12), (x0 + 0.02, -3.0, 0.0)]
        .into_iter()
        .map(|p| h.p(v(p.0, p.1, p.2)))
        .collect::<Vec<_>>();
    for i in 0..3 {
        f.add(Cone(pp[i], pp[i + 1], r * (1.12 - 0.06 * i as f64), r * (1.04 - 0.05 * i as f64)), 0.04);
        f.add(Sphere(pp[i], r * 1.25), 0.06);
    }
    for x in cfg.choose(vec![-0.12, 0.38, 0.85], vec![0.05, 0.75]).into_iter() {
        let q = [(x, -0.6, 0.12), (x, -1.35, 0.0), (x, -1.2, -0.62), (x, -0.45, -0.65)]
            .into_iter()
            .map(|p| h.p(v(p.0, p.1, p.2)))
            .collect::<Vec<_>>();
        for i in 0..3 {
            f.add(Cone(q[i], q[i + 1], r * 1.05, r), 0.04);
            f.add(Sphere(q[i + 1], r * 1.15), 0.05);
        }
    }
    f.add(
        limbs::limb(
            &[(-0.7, 0.25, 0.1), (-1.25, -0.3, 0.35), (-1.45, -0.95, 0.85)]
                .into_iter()
                .map(|p| h.p(v(p.0, p.1, p.2)))
                .collect::<Vec<_>>(),
            &[r * 1.15, r * 1.1, r],
            6,
        ),
        0.06,
    );
}

fn besom(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let (c, ax) = (BROOM, BROOM_AX);
    let rr = limbs::along(ax);
    let bend = rr.0[0] * 0.22;
    f.add(
        limbs::limb(
            &[c - ax * 3.6, c - ax * 1.4 + bend, c + ax * 1.5, c + ax * 4.2 - bend, c + ax * 5.4],
            &vec![cfg.r_haft(0.45); 5],
            6,
        ),
        0.05,
    );
    for (t, a) in [(-2.5, 0.6_f64), (2.6, 2.6)] {
        // knots in the haft
        f.add(Sphere(c + ax * t + (rr.0[0] * a.cos() + rr.0[1] * a.sin()) * 0.22, 0.4), 0.12);
    }
    let b = c + ax * 3.9;
    f.add(Cone(b, b + ax * 3.2, 0.7, 1.1), 0.08);
    let r = cfg.pick(0.31, 0.54);
    let mut n: f64 = 0.0;
    for (ring, m, spread, l) in cfg
        .choose(
            vec![(0.42, 7, 0.12, 5.7), (0.72, 13, 0.27, 5.2), (0.82, 10, 0.42, 4.5)],
            vec![(0.4, 4, 0.12, 5.2), (0.72, 8, 0.3, 4.7)],
        )
        .into_iter()
    {
        for i in 0..m {
            let a = 2.0 * PI * (i as f64 + 0.5 * modulo(n, 2.0)) / m as f64 + rng.uniform(-0.12, 0.12);
            let o = rr.0[0] * a.cos() + rr.0[1] * a.sin();
            let l1 = l * rng.uniform(0.86, 1.12);
            let p = vec![
                b - ax * rng.uniform(0.3, 0.6) + o * ring * 0.8,
                b + ax * 0.6 + o * ring,
                b + ax * l1 * 0.55 + o * (ring + l1 * spread * 0.4),
                b + ax * l1 + o * (ring + l1 * spread) + v(0.0, 0.35, -0.1) * rng.uniform(0.0, 1.5),
            ];
            f.add(limbs::limb(&p, &[r, r, r * 1.05, r * 0.97], 6), 0.04);
        }
        n += 1.0;
    }
    for z in [0.15, 0.62, 1.09] {
        f.add(Ring(b + ax * z, ax.unit(), 0.98, cfg.pick(0.27, 0.4)), 0.04);
    }
}

fn stove(cfg: &Cfg, f: &mut Field, seed: u64) {
    let ss = *STOVE;
    f.add(ss.cuboid(v(0.0, 0.0, 0.9), v(SW + 0.35, SD + 0.35, 0.95), 0.12, M3::ID), 0.0); // plinth
    f.add(ss.cuboid(v(0.0, 0.0, SH / 2.0), v(SW, SD, SH / 2.0), 0.25, M3::ID), 0.06);
    // plaster fallen away: running-bond bricks in a ragged patch, front and sides
    let n = Noise3::new(1.7, seed + 3);
    let (bh, bl, mo) = (0.86, 1.9, cfg.pick(0.1, 0.16));
    let n2 = Noise3::new(0.9, seed + 4);
    f.map(|p, d| {
        if d.abs() >= 0.6 {
            return d;
        }
        let q = ss.r.inv(p - ss.c);
        let front = (q[1] + SD).abs() < (q[0].abs() - SW).abs();
        let u = if front || (q[1] - SD).abs() < (q[0].abs() - SW).abs() { q[0] } else { q[1] };
        let row = (q[2] / bh).floor();
        let uu = u / bl + 0.5 * row.rem_euclid(2.0);
        let e = ((q[2] / bh - row - 0.5).abs() * -bh + bh / 2.0).min((0.5 - (uu - uu.floor() - 0.5).abs()) * bl);
        let brick = 0.12 + 0.2 * (1.0 - e / (mo * 1.8)).clamp(0.0, 1.0);
        let below = |c: bool| if c { 9.0 } else { 0.0 };
        let patch = (1.0 - ((q[0] + 3.9) / 1.9).hypot((q[2] - 3.0) / 2.6) * f64::from(q[1] < SD * 0.6) - below(q[1] >= SD * 0.6))
            .max(1.0 - ((q[0] - 1.6) / 2.6).hypot((q[2] - 6.0) / 2.4) - below(q[1] < SD * 0.5))
            .max(1.0 - ((q[1] - 0.6) / 1.9).hypot((q[2] - 5.6) / 2.3) - below(q[0] < SW * 0.9));
        let w = ((patch + 0.35 * n.at(p)) / 0.07).clamp(0.0, 1.0) * f64::from(q[2] > 1.9);
        d + (w * brick + (1.0 - w) * 0.03 * n2.at(p))
    });
    // stepped cornice
    for (z, x) in [(SH - 0.75, 0.22), (SH - 0.2, 0.5)] {
        f.add(ss.cuboid(v(0.0, 0.0, z), v(SW + x, SD + x, cfg.pick(0.36, 0.52)), 0.08, M3::ID), 0.03);
    }
    // chimney
    f.add(ss.cuboid(v(3.0, 1.35, SH + 2.4), v(1.35, 1.2, 2.6), 0.15, M3::ID), 0.08);
    f.add(ss.cuboid(v(3.0, 1.35, SH + 4.4), v(1.65, 1.5, cfg.pick(0.36, 0.52)), 0.08, M3::ID), 0.03);
    f.add(ss.cuboid(v(3.0, 1.35, SH + 5.0), v(1.45, 1.3, cfg.pick(0.36, 0.52)), 0.08, M3::ID), 0.03);
    f.sub(ss.cuboid(v(3.0, 1.35, SH + 5.4), cfg.choose(v(0.75, 0.62, 0.8), v(0.55, 0.42, 0.8)), 0.08, M3::ID), 0.03);
    if !cfg.fdm {
        // damper plate
        f.add(ss.cuboid(v(3.0, 0.1, SH + 2.6), v(0.6, 0.22, 0.42), 0.06, M3::ID), 0.02);
        f.add(Ring(ss.p(v(3.0, -0.2, SH + 2.5)), (ss.r * v(0.0, 1.0, 0.0)).unit(), 0.3, 0.17), 0.03);
    }
    // hearth shelf and arched mouth
    let (mx, mz) = (1.75, 3.0);
    f.add(ss.cuboid(v(mx, -SD - 0.35, mz - 0.45), v(2.35, 0.85, cfg.pick(0.4, 0.55)), 0.12, M3::ID), 0.05);
    for s in [-1.0, 1.0] {
        f.add(
            ss.cone(
                v(mx + s * 1.7, -SD - 0.1, mz - 0.8),
                v(mx + s * 1.7, -SD - 0.65, mz - 0.6),
                cfg.pick(0.36, 0.52),
                cfg.pick(0.36, 0.52),
            ),
            0.08,
        ); // corbels
    }
    let a = linspace(0.0, PI, cfg.choose(9, 7)).collect::<Vec<_>>();
    for t in a {
        // voussoirs
        let m = rot(0.0, (PI / 2.0 - t).to_degrees(), 0.0);
        f.add(
            ss.cuboid(
                v(mx + 1.85 * t.cos(), -SD - 0.05, mz + 1.35 + 1.85 * t.sin()),
                if !cfg.fdm { v(0.27, 0.36, 0.42) } else { v(0.52, 0.5, 0.5) },
                0.07,
                m,
            ),
            cfg.pick(0.02, 0.12),
        );
    }
    for s in [-1.0, 1.0] {
        f.add(
            ss.cuboid(
                v(mx + s * 1.85, -SD - 0.05, mz + 0.55),
                if !cfg.fdm { v(0.42, 0.36, 0.62) } else { v(0.52, 0.5, 0.65) },
                0.07,
                M3::ID,
            ),
            cfg.pick(0.02, 0.12),
        );
    }
    let mouth = move |p: V3| {
        let [x, y, z]: [f64; 3] = std::array::from_fn(|i| {
            (p[0] - ss.c[0]) * ss.r.0[i][0] + (p[1] - ss.c[1]) * ss.r.0[i][1] + (p[2] - ss.c[2]) * ss.r.0[i][2]
        });
        let zz = (z - (mz + 1.35)).max(0.0);
        (((x - mx).powi(2) + zz.powi(2)).sqrt() - 1.45).max(mz - z).max((y + SD + 0.2).abs() - 2.6)
    };
    f.sub(Func(mouth, ss.p(v(mx, -SD, mz)) - V3::splat(4.0), ss.p(v(mx, -SD, mz)) + V3::splat(4.5)), 0.05);
    let mut rng = Rng::new(seed + 5);
    let ember = cfg.choose((0.33, 0.48), (0.5, 0.6));
    for _ in 0..cfg.choose(16, 9) {
        // embers
        f.add(
            ss.sphere(v(mx + rng.uniform(-1.15, 1.15), -SD + rng.uniform(-0.1, 1.9), mz + 0.12), rng.uniform(ember.0, ember.1)),
            0.05,
        );
    }
    for s in [-1.0, 1.0] {
        f.add(
            ss.cone(
                v(mx + s * 0.95, -SD + 0.2, mz + 0.25),
                v(mx + s * 0.35, -SD + 1.6, mz + 0.45),
                cfg.pick(0.36, 0.52),
                cfg.pick(0.36, 0.52),
            ),
            0.04,
        ); // logs
    }
    let pp = ss.p(v(mx, -SD + 0.35, mz + 1.35)); // iron pot (chugunok)
    f.add(Ellipsoid(pp, v(0.92, 0.92, 0.8), M3::ID), 0.05);
    f.add(Cone(pp - v(0.0, 0.0, 0.9), pp - v(0.0, 0.0, 0.3), 0.5, 0.75), 0.05);
    f.add(Ring(pp + v(0.0, 0.0, 0.72), v(0.0, 0.0, 1.0).unit(), 0.62, cfg.pick(0.26, 0.36)), 0.04);
    // warming niches and a sun rosette
    for x in cfg.choose(vec![-3.4, -1.7], vec![-2.4]).into_iter() {
        f.sub(ss.cuboid(v(x, -SD, 6.6), v(0.55, 0.7, 0.6), 0.1, M3::ID), 0.05);
        f.sub(ss.cone(v(x, -SD - 0.7, 7.15), v(x, -SD + 0.12, 7.15), 0.55, 0.55), 0.03);
    }
    let c = v(mx, -SD - 0.03, 7.55);
    f.add(ss.ball(c, v(0.42, 0.3, 0.42)), 0.03);
    for i in 0..cfg.choose(10, 7) {
        let t = 2.0 * PI * i as f64 / cfg.choose(10, 7) as f64;
        let o = v(t.cos(), 0.0, t.sin());
        f.add(ss.cone(c + o * 0.72, c + o * 0.98, cfg.pick(0.2, 0.42), cfg.pick(0.2, 0.42)), cfg.pick(0.02, 0.1));
    }
}

fn quilt_and_cat(cfg: &Cfg, f: &mut Field) {
    let ss = *STOVE;
    let z = SH + 0.2;
    let g: f64 = 1.15;
    let fall_y = cfg.pick(0.36, 0.5);
    let quilt = move |p: V3| {
        // patchwork, hanging over the front cornice
        let [x, y, zz]: [f64; 3] = ss.r.inv(p - ss.c).0;
        let top = ((x + 1.7).abs() - 2.75).max((y + 0.5).abs() - 2.95).max((zz - z - 0.25).abs() - 0.3);
        let wav = 0.14 * (x * 2.3).sin();
        let fall = ((x + 1.7).abs() - 2.75)
            .max((y + 3.55 + wav).abs() - fall_y)
            .max((zz - z + 0.75).abs() - 1.3 - 0.12 * (x * 4.6).sin());
        let vv = if y < -3.2 { zz } else { y };
        let e = 0.5 - ((x / g).rem_euclid(1.0) - 0.5).abs().max(((vv / g).rem_euclid(1.0) - 0.5).abs());
        smax(top.min(fall), -9.0, 0.1) - 0.08 + 0.16 * (-(e * g / 0.13).powi(2)).exp()
    };
    let at = ss.p(v(-1.7, -1.3, z));
    f.add(Func(quilt, at - v(3.8, 4.2, 2.6), at + v(3.8, 4.2, 1.6)), 0.06);
    // cat lying along the edge, looking down, tail hanging over
    let c = Local { c: ss.p(v(-1.9, -1.55, z + 1.3)), r: ss.r * rot(0.0, 0.0, 12.0), s: 1.0 };
    f.add(c.ball(v(0.55, 0.25, 0.05), v(1.8, 1.1, 1.05)), 0.1);
    f.add(c.ball(v(1.5, 0.15, 0.05), v(1.0, 1.0, 0.95)), 0.25); // haunch
    f.add(c.ball(v(1.45, -0.6, -0.35), v(0.75, 0.42, 0.55)), 0.12);
    f.add(c.cone(v(-0.75, -0.2, 0.35), v(-1.35, -0.95, 0.75), 0.75, 0.72), 0.25);
    let k = Local { c: c.p(v(-1.45, -1.25, 0.95)), r: c.r * rot(22.0, 0.0, -6.0), s: 1.0 };
    f.add(k.ball(v(0.0, 0.0, 0.0), v(0.95, 0.85, 0.78)), 0.1);
    f.add(k.ball(v(0.0, -0.72, -0.24), v(0.46, 0.36, 0.32)), 0.1);
    for s in [-1.0, 1.0] {
        f.add(k.cone(v(s * 0.5, 0.05, 0.4), v(s * 0.66, 0.05, 0.98), 0.5, cfg.pick(0.3, 0.46)), 0.12);
        if !cfg.fdm {
            f.sub(k.ball(v(s * 0.36, -0.76, 0.16), v(0.19, 0.16, 0.14)), 0.03);
        }
        f.add(
            limbs::limb(
                &[(-0.7 + s * 0.4, -0.5, -0.35), (-1.0 + s * 0.42, -1.4, -0.72), (-1.05 + s * 0.42, -2.3, -0.85)]
                    .into_iter()
                    .map(|p| c.p(v(p.0, p.1, p.2)))
                    .collect::<Vec<_>>(),
                &[0.45, 0.42, 0.42],
                5,
            ),
            0.08,
        );
    }
    f.add(
        limbs::limb(
            &[(2.2, 0.0, -0.4), (2.6, -1.0, -0.7), (2.45, -2.2, -0.9), (2.35, -2.45, -2.2), (2.9, -2.4, -3.0)]
                .into_iter()
                .map(|p| c.p(v(p.0, p.1, p.2)))
                .collect::<Vec<_>>(),
            &[0.42, 0.42, 0.42, 0.42, cfg.pick(0.4, 0.52)],
            7,
        ),
        0.06,
    );
}

fn props(cfg: &Cfg, f: &mut Field) {
    let z = FLOOR;
    // milk spilled from the tipped bowl
    for (x, y, a, b) in [(-6.0, -6.6, 1.7, 1.25), (-4.6, -7.9, 1.6, 0.95), (-3.0, -8.7, 1.0, 0.65), (-7.5, -5.4, 0.7, 0.55)] {
        f.add(Ellipsoid(v(x, y, z + 0.02), v(a, b, 0.32), M3::ID), 0.35);
    }
    let bb = Local { c: v(-7.7, -3.7, z + 1.05), r: rot(66.0, 0.0, -38.0), s: 1.0 };
    f.add(bb.ball(v(0.0, 0.0, 0.0), v(1.65, 1.65, 1.15)), 0.05);
    f.sub(bb.cuboid(v(0.0, 0.0, 1.55), v(2.2, 2.2, 1.25), 0.0, M3::ID), 0.05);
    f.add(Ring(bb.p(v(0.0, 0.0, 0.3)), (bb.r * v(0.0, 0.0, 1.0)).unit(), cfg.pick(1.42, 1.38), cfg.pick(0.33, 0.6)), 0.05);
    f.sub(bb.ball(v(0.0, 0.0, 0.55), cfg.choose(v(1.12, 1.12, 1.0), v(0.95, 0.95, 0.7))), 0.05);
    f.add(bb.cone(v(0.0, 0.0, -1.0), v(0.0, 0.0, -1.2), 0.75, 0.75), 0.06);
    // mouse at full stretch with the crust
    let m = Local { c: v(5.0, -6.7, z), r: rot(0.0, 0.0, 50.0), s: 1.12 };
    f.add(m.ell(v(0.0, 0.3, 0.72), v(0.72, 1.15, 0.68), rot(8.0, 0.0, 0.0)), 0.1);
    f.add(m.ell(v(0.0, -0.85, 0.8), v(0.52, 0.7, 0.5), rot(12.0, 0.0, 0.0)), 0.15);
    f.add(m.cone(v(0.0, -1.1, 0.72), v(0.0, -1.6, 0.6), 0.36, 0.28), 0.1);
    for s in [-1.0, 1.0] {
        f.add(
            m.ell(
                v(s * 0.48, -0.55, 1.28),
                v(0.4, cfg.pick(0.29, 0.5), if !cfg.fdm { 0.42 } else { 0.5 }),
                rot(-15.0, 0.0, s * 25.0),
            ),
            0.04,
        );
        f.add(m.cone(v(s * 0.45, 0.8, 0.45), v(s * 0.7, 1.45, 0.12), cfg.pick(0.36, 0.48), cfg.pick(0.27, 0.46)), 0.08);
        f.add(m.cone(v(s * 0.35, -0.6, 0.45), v(s * 0.55, -1.15, 0.1), cfg.pick(0.28, 0.46), cfg.pick(0.27, 0.46)), 0.06);
    }
    f.add(
        limbs::limb(
            &[(0.0, 1.3, 0.6), (0.2, 2.2, 0.4), (-0.3, 3.1, 0.3), (0.3, 3.9, 0.22)]
                .into_iter()
                .map(|p| m.p(v(p.0, p.1, p.2)))
                .collect::<Vec<_>>(),
            &vec![cfg.pick(0.3, 0.5); 4],
            6,
        ),
        0.05,
    );
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            f.add(m.sphere(v(s * 0.36, -1.12, 0.98), 0.17), 0.02); // eye
        }
    }
    f.add(m.ball(v(0.0, -2.0, 0.62), v(0.95, 0.5, 0.6)), 0.03); // crust of bread
    if !cfg.fdm {
        for x in [-0.4, 0.05, 0.5] {
            f.sub(m.cone(v(x, -2.2, 1.25), v(x + 0.12, -1.7, 1.25), 0.14, 0.14), 0.03);
        }
    }
    for (x, y) in [(3.0, -8.9), (3.9, -9.4), (2.2, -7.9)] {
        // crumbs
        f.add(Sphere(v(x, y, z + 0.1), cfg.pick(0.34, 0.55)), 0.05);
    }
    // the old bast shoe on its cord
    let ss = Local { c: v(8.4, -0.9, z + 0.75), r: rot(0.0, 0.0, 28.0), s: 1.0 };
    let g = cfg.pick(0.8, 1.05);
    let shoe = {
        let cfg = *cfg;
        move |q: V3| {
            let p = (0..3)
                .map(|i| (q[0] - ss.c[0]) * ss.r.0[i][0] + (q[1] - ss.c[1]) * ss.r.0[i][1] + (q[2] - ss.c[2]) * ss.r.0[i][2])
                .collect::<Vec<_>>();
            let e = (((p[0] / 1.15).powi(2) + (p[1] / 2.2).powi(2) + (p[2] / 1.0).powi(2)).sqrt() - 1.0) * 1.0;
            let (u, vv) = ((p[0] + p[1] + 0.5 * p[2]) / g, (p[0] - p[1] + 0.5 * p[2]) / g);
            let chk = plait(u, vv);
            let open = ((p[0] / cfg.pick(0.72, 0.5)).powi(2)
                + ((p[1] - 0.75) / cfg.pick(1.05, 0.8)).powi(2)
                + ((p[2] - cfg.pick(0.75, 1.0)) / cfg.pick(0.95, 0.6)).powi(2))
            .sqrt()
                - 1.0;
            smax(smax(e - cfg.pick(0.14, 0.08) * chk, -0.75 - p[2], 0.1), -open * 0.7, 0.08) * 0.8
        }
    };
    f.add(Func(shoe, ss.c - V3::splat(2.7), ss.c + V3::splat(2.7)), 0.05);
    f.add(
        limbs::limb(
            &[(0.0, 2.0, 0.4), (-0.7, 2.6, 0.0), (-1.7, 1.9, -0.55), (-2.0, 0.4, -0.6), (-1.5, -0.9, -0.6), (-2.1, -2.0, -0.6)]
                .into_iter()
                .map(|p| ss.p(v(p.0, p.1, p.2)))
                .collect::<Vec<_>>(),
            &vec![cfg.pick(0.3, 0.5); 6],
            6,
        ),
        0.05,
    );
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1147;
    let mut st = State::default();
    let d = DIAM;
    let (_, h, r_top) = base_dims(d);
    let mut rng = Rng::new(seed);
    let rt = r_top - 0.2;
    let mut f = Field::new(v(-11.6, -10.5, -0.7), v(7.4, 7.5, 25.5), cfg.vox(cfg.pick(0.075, 0.085)));
    body(&mut f);
    fur(cfg, &mut f, &mut rng)?;
    feet(cfg, &mut f);
    sash(cfg, &mut f);
    head(cfg, &mut f, &mut rng);
    beard(cfg, &mut f, &mut rng);
    fist(cfg, &mut f);
    besom(cfg, &mut f, &mut rng);
    point(cfg, &mut f);
    f.fill_voids();
    let mut g = Field::new(v(-r_top, -r_top, -0.7), v(r_top, r_top, 16.0), cfg.vox(0.09));
    stove(cfg, &mut g, seed);
    quilt_and_cat(cfg, &mut g);
    g.add(plank_floor(seed, rt), 0.05);
    props(cfg, &mut g);
    st.head_top = HEAD.p(v(0.0, 0.2, 2.35))[2];
    let slim = |m: Manifold| {
        if !cfg.draft { m.simplify(0.01) } else { m }
    };
    clip(&mut f, rt);
    clip(&mut g, rt);
    let m = slim(f.to_solid()?).union(&slim(g.to_solid()?));
    let m = bevel_base(d, cfg).union(&m.translate(0.0, 0.0, h));
    let m = common::largest(m);
    figure(m, &[("head_top", st.head_top)])
}
