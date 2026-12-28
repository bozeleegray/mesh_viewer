//! Ippon-datara, Medium, 25 mm base: the one-eyed, one-legged smith spirit of Japanese (Kii, Nara) folklore, said to be
//! the ghost of a smith who lost an eye watching the furnace and a leg pumping the great foot-bellows (tatara). It is met
//! on the twentieth of the twelfth month, and leaves single footprints a foot wide in the snow.
use crate::bases::base_dims;
use crate::geom::interp;
use crate::geom::{M3, V3, modulo, rot, v};
use crate::kits::common::arange;
use crate::kits::limbs::limb;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::Cloth;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, add, smax, smin, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const PELVIS: V3 = v(0.7, 2.6, 11.6);
const CHEST: V3 = v(0.2, 0.4, 17.2);
static TORSO: LazyLock<Local> = LazyLock::new(|| Local { c: CHEST, r: rot(26.0, 8.0, -12.0), s: 1.0 });
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, -4.3, 21.3), r: rot(8.0, 0.0, -6.0), s: 1.0 });
const KNEE: V3 = v(1.7, -1.6, 7.6);
const ANKLE: V3 = v(1.5, 2.4, 2.3);
static FOOT: LazyLock<Local> = LazyLock::new(|| Local { c: v(1.4, 0.2, 0.75), r: rot(0.0, 0.0, -3.0), s: 1.0 });
static SH_R: LazyLock<V3> = LazyLock::new(|| TORSO.p(v(-4.1, 0.3, 2.2)));
static SH_L: LazyLock<V3> = LazyLock::new(|| TORSO.p(v(4.1, 0.0, 2.0)));
const EL_R: V3 = v(-8.6, 2.4, 21.6);
const HAND_R: V3 = v(-7.4, -0.4, 26.6);
const EL_L: V3 = v(7.2, -3.6, 13.6);
const HAND_L: V3 = v(2.9, -8.0, 10.6);
static HAFT: LazyLock<V3> = LazyLock::new(|| v(0.5, 0.42, 0.75).unit());
static HAMMER: LazyLock<V3> = LazyLock::new(|| HAND_R + *HAFT * 6.4);
const ANVIL: V3 = v(-4.7, -5.9, 0.0);
const FACE: f64 = 7.3;
const BLADE: [V3; 2] = [v(-1.9, -6.5, FACE + 0.35), v(-9.2, -5.6, FACE + 0.35)];
static FURNACE: LazyLock<Local> = LazyLock::new(|| Local { c: v(7.1, 5.0, 0.0), r: rot(0.0, 0.0, -55.0), s: 1.0 });
static BELLOWS: LazyLock<Local> = LazyLock::new(|| Local { c: v(-5.6, 6.6, 0.0), r: rot(0.0, 0.0, 32.0), s: 1.0 });
static PRINT: LazyLock<Local> = LazyLock::new(|| Local { c: v(5.3, -6.5, 0.0), r: rot(0.0, 0.0, -51.0), s: 0.72 });
const TOES: [V3; 5] =
    [v(-1.35, -3.65, 0.72), v(-0.42, -3.85, 0.56), v(0.42, -3.7, 0.52), v(1.16, -3.4, 0.49), v(1.8, -2.9, 0.46)];
fn pick(cfg: &Cfg, a: f64, b: f64) -> f64 {
    cfg.pick(a, b)
}

/// Distance (2D) to the outline of a broad bare left foot, toes toward -y; about 7.8 long.
fn sole(x: f64, y: f64) -> f64 {
    let g = ((x / 1.35).powi(2) + ((y - 2.7) / 1.45).powi(2)).sqrt() - 1.0;
    let g = smin(g, (((x - 0.25) / 1.25).powi(2) + ((y - 0.2) / 2.6).powi(2)).sqrt() - 1.0, 0.5);
    smin(g, ((x / 1.95).powi(2) + ((y + 1.9) / 1.5).powi(2)).sqrt() - 1.0, 0.5)
}

fn ground(cfg: &Cfg, r_top: f64, seed: u64) -> impl Prim + 'static {
    let cfg = *cfg;
    let (n1, n2, n3) = (Noise2::new(3.6, seed), Noise2::new(1.1, seed + 1), Noise2::new(5.0, seed + 2));
    let fn_ = move |p: V3| {
        let rock = 0.18 + 0.14 * n1.at(p[0], p[1]) + 0.07 * n2.at(p[0], p[1])
            - 0.2 * (1.0 - n3.at(p[0], p[1]).abs() / 0.07).clamp(0.0, 1.0);
        // snow: a deep drift at the front left, thinner ones elsewhere, melted back from the furnace
        let d1 = (((p[0] - 5.0) / 6.0).powi(2) + ((p[1] + 6.8) / 4.6).powi(2)).sqrt();
        let d2 = (((p[0] + 8.8) / 3.2).powi(2) + ((p[1] - 0.6) / 4.6).powi(2)).sqrt();
        let d3 = (((p[0] + 0.6) / 5.0).powi(2) + ((p[1] - 9.8) / 2.4).powi(2)).sqrt();
        let w = 0.16 * n1.at(p[0] + 7.0, p[1]);
        let snow = (1.45 * (1.0 - (d1 + w).abs().powf(2.2)))
            .max(0.95 * (1.0 - (d2 + w).abs().powi(2)))
            .max(0.9 * (1.0 - (d3 + w).abs().powi(2)));
        let V3([x, y, _]) = PRINT.inv(v(p[0], p[1], 0.0));
        let mut g = sole(x, y);
        for V3([tx, ty, tr]) in TOES.iter().copied() {
            g = smin(g, ((x - tx).powi(2) + (y - ty).powi(2)).sqrt() - tr * 0.95, pick(&cfg, 0.1, 1.0));
        }
        let dig = (0.5 - g / pick(&cfg, 0.35, 0.7)).clamp(0.0, 1.0);
        let rim = pick(&cfg, 0.22, 0.0) * (-((g - 0.35) / 0.28).powi(2)).exp();
        let snow = (if snow > 0.0 { snow + rim } else { snow }) - 1.05 * dig;
        let top = smax(rock, snow.max(-0.5), 0.45);
        let e = ((r_top - 0.1 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 1.3).clamp(0.0, 1.0);
        let top = (top + 0.3) * (e * (2.0 - e)).sqrt() - 0.3;
        (p[2] - top) * 0.8
    };
    Func(fn_, v(-r_top - 0.8, -r_top - 0.8, -0.7), v(r_top + 0.8, r_top + 0.8, 2.2))
}

/// Clay tatara: a tapered trough of rammed clay, charge burning in the open top, tuyeres low down, slag tapped at the end.
fn furnace(cfg: &Cfg, f: &mut Field, rng: &mut Rng, seed: u64) {
    let ll = *FURNACE;
    let (a0, b0, ht) = (3.7, 2.15, 6.0);
    let (nz, nf) = (Noise3::new(1.5, seed), Noise3::new(0.5, seed + 1));
    let wall = move |p: V3| {
        let (a, b) = (a0 - 0.1 * p[2], b0 - 0.1 * p[2]);
        // rim
        let (a, b) =
            (a + 0.3 * (-((p[2] - ht + 0.35) / 0.45).powi(2)).exp(), b + 0.3 * (-((p[2] - ht + 0.35) / 0.45).powi(2)).exp());
        let (qx, qy) = (p[0].abs() - a + 0.6, p[1].abs() - b + 0.6);
        (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - 0.6
    };
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = ll.inv(p);
        let n = nz.at(p);
        let course = (-((modulo((z + 0.15 * n) / 1.35, 1.0) - 0.5) / 0.09).powi(2)).exp();
        let crack = (1.0 - nz.at(v(p[0] + 9.0, p[1], p[2])).abs() / pick(cfg, 0.05, 0.03)).clamp(0.0, 1.0);
        let g = wall(v(x, y, z)) + 0.12 * n + 0.04 * nf.at(p) + 0.13 * course + 0.17 * crack;
        let g = smax(g, z - ht - 0.18 * n, 0.2);
        let t = pick(cfg, 0.72, 0.9);
        let inner = (x.abs() - (a0 - 0.6 - t)).max(y.abs() - (b0 - 0.6 - t)).max(ht - 1.1 - z);
        smax(g, -inner, 0.12) * 0.85
    };
    f.add(Func(fn_, ll.c - v(5.0, 5.0, 0.6), ll.c + v(5.0, 5.0, ht + 0.5)), 0.12);
    for _ in 0..16 {
        // charcoal
        let p = ll.p(v(rng.uniform(-2.2, 2.2), rng.uniform(-0.7, 0.7), ht - 0.75 + rng.uniform(0.0, 0.35)));
        f.add(
            Cuboid(p, v(0.5, 0.42, 0.45), 0.08, {
                let r = V3(std::array::from_fn(|_| rng.uniform(0.0, 90.0)));
                rot(r[0], r[1], r[2])
            }),
            0.04,
        );
    }
    for [x, y, h, s] in [
        [-2.1, 0.15, 2.6, 1.0],
        [-1.25, -0.3, 4.3, -1.0],
        [-0.35, 0.3, 3.4, 1.0],
        [0.45, -0.1, 5.6, 1.0],
        [1.3, 0.3, 3.8, -1.0],
        [2.1, -0.1, 2.4, -1.0],
    ] {
        let q = vec![
            v(x, y, ht - 0.8),
            v(x + 0.35 * s, y, ht - 0.4 + 0.3 * h),
            v(x - 0.3 * s, y + 0.15, ht - 0.4 + 0.65 * h),
            v(x + 0.3 * s, y, ht - 0.4 + h),
        ];
        f.add(limb(&q.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(), &[0.85, 0.82, 0.55, pick(cfg, 0.36, 0.66)], 6), 0.18);
    }
    for s in [-1.0, 1.0] {
        for x in [-2.4, -0.8, 0.8, 2.4] {
            let y = s * (b0 - 0.1);
            f.add(ll.cone(v(x, y - s * 0.2, 1.35), v(x, y + s * 0.4, 1.3), 1.0, 0.94), 0.1);
            f.sub(ll.cone(v(x, y + s * pick(cfg, 0.5, 1.0), 1.33), v(x, y + s * 1.6, 1.28), 0.27, 0.3), 0.05);
        }
    }
    // tap hole and slag: ropy, crusted, running round to the front
    f.add(ll.ell(v(a0 - 0.1, 0.0, 1.2), v(0.6, 1.3, 1.35), M3::ID), 0.15);
    f.sub(ll.ell(v(a0 + 0.5, 0.0, 1.2), v(0.9, 0.55, 0.65), M3::ID), 0.08);
    let e = ll.p(v(a0 - 0.2, 0.0, 0.8));
    let pp = vec![e, ll.p(v(a0 + 0.9, 0.0, 0.35)), v(10.1, 0.2, 0.2), v(9.6, -1.5, 0.2), v(8.9, -2.6, 0.2)];
    f.add(limb(&pp, &[0.5, 0.75, 0.95, 1.15, 0.9], 6), 0.2);
    for i in 0..7 {
        // folds of the crust
        let t = 0.3 + 0.1 * i as f64;
        let c = pp[1] * (1.0 - t).powi(2) + pp[2] * 2.0 * t * (1.0 - t) + pp[4] * t * t;
        let d = ((pp[2] - pp[1]) * 2.0 * (1.0 - t) + (pp[4] - pp[2]) * 2.0 * t).unit();
        let w = d.cross(v(0.0, 0.0, 1.0));
        let r = 0.75;
        f.add(
            limb(
                &[c - w * r + v(0.0, 0.0, 0.35), c + d * 0.4 + v(0.0, 0.0, 0.85), c + w * r + v(0.0, 0.0, 0.35)],
                &[0.24, 0.3, 0.24],
                5,
            ),
            0.08,
        );
    }
}

/// Treadle bellows (tatara): a plank chest with a rocking board on a pivot, and a clay duct to the furnace.
fn bellows(cfg: &Cfg, f: &mut Field) {
    let ll = *BELLOWS;
    f.add(ll.cuboid(v(0.0, 0.0, 0.75), v(3.6, 1.65, 1.2), 0.1, M3::ID), 0.05);
    for s in [-1.0, 1.0] {
        for x in [-3.0, 3.0] {
            f.add(ll.cuboid(v(x, s * 1.65, 0.75), v(0.36, 0.2, 1.25), 0.06, M3::ID), 0.03);
        }
    }
    f.add(ll.cone(v(0.0, -1.5, 2.2), v(0.0, 1.5, 2.2), 0.6, 0.6), 0.08);
    let tt = Local { c: ll.p(v(0.0, 0.0, 2.95)), r: ll.r * rot(0.0, 11.0, 0.0), s: 1.0 };
    f.add(tt.cuboid(v(0.0, 0.0, 0.0), v(3.9, 1.5, pick(cfg, 0.36, 0.52)), 0.1, M3::ID), 0.05);
    f.add(ll.cuboid(v(-2.6, 0.0, 2.5), v(0.55, 1.1, 0.9), 0.1, M3::ID), 0.05); // leather gusset under the raised end
    for y in [-0.5, 0.5] {
        f.sub(tt.cuboid(v(0.0, y, 0.45), v(4.2, 0.09, 0.2), 0.02, M3::ID), 0.04);
    }
    for x in [-2.9, 2.9] {
        f.add(tt.cuboid(v(x, 0.0, 0.35), v(pick(cfg, 0.35, 0.58), 1.6, pick(cfg, 0.28, 0.5)), 0.08, M3::ID), 0.03);
    }
    f.add(tt.ell(v(2.1, 0.3, 0.35), v(1.3, 1.0, 0.45), M3::ID), 0.25); // snow left on the low end
    let (a, b) = (ll.p(v(3.3, 0.4, 0.9)), FURNACE.p(v(-3.4, 0.4, 1.2)));
    let pp = vec![a, v(0.8, 9.4, 0.8), b];
    f.add(limb(&pp, &[0.8, 0.85, 0.75], 6), 0.15);
    for t in [0.2_f64, 0.5, 0.8] {
        let c = a * (1.0 - t).powi(2) + (pp[1] * 2.0 - (a + b) / 2.0) * 2.0 * t * (1.0 - t) + b * t * t;
        let d = ((pp[1] - a) * 2.0 * (1.0 - t) + (b - pp[1]) * 2.0 * t).unit();
        f.add(Ring(c, d.unit(), 0.78, 0.26), 0.08);
    }
}

/// Four-point spark, its rays in one plane facing the front, the upright pair longer.
fn star(cfg: &Cfg, f: &mut Field, c: V3, r: f64) {
    let rr = rot(0.0, 12.0, -8.0);
    for i in 0..4 {
        let a = i as f64 * PI / 2.0;
        let ln = r * (if i % 2 == 0 { 1.0 } else { 0.75 });
        let d = rr * v(a.sin(), 0.0, a.cos());
        f.add(Cone(c, c + d * ln, pick(cfg, 0.52, 0.7), pick(cfg, 0.34, 0.7)), 0.02);
    }
}

fn anvil(cfg: &Cfg, f: &mut Field, seed: u64) {
    let c = ANVIL;
    let nz = Noise2::new(0.5, seed);
    let st = 4.1;
    let stump = move |p: V3| {
        let (x, y) = (p[0] - c[0], p[1] - c[1]);
        let a = y.atan2(x);
        let r = (x * x + y * y).sqrt();
        let rr = 2.45 + 0.75 * (-p[2].max(0.0) / 0.8).exp() * (0.5 + 0.5 * (5.0 * a + 1.0).cos()) + 0.12 * (3.0 * a).cos();
        let bark = 0.17 * (9.0 * a + 0.5 * (1.3 * p[2]).sin() + 0.6 * nz.at(a * 2.0, p[2] * 0.35)).sin().abs();
        let g = r - rr + (if r > 1.9 { bark } else { 0.0 });
        let ring = if !cfg.fdm { 0.07 * (2.0 * PI * r / 0.6).cos() } else { 0.0 };
        smax(g, p[2] - st + ring, 0.12) * 0.8
    };
    f.add(Func(stump, c + v(-3.5, -3.5, -0.6), c + v(3.5, 3.5, st + 0.2)), 0.1);
    for a in 0..10 {
        // iron hoop's rivets
        let t = a as f64 * PI / 5.0;
        f.add(Sphere(c + v(2.52 * t.cos(), 2.52 * t.sin(), 3.3), 0.3), 0.03);
    }
    f.add(
        Func(
            |p: V3| {
                smax((((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() - 2.3).abs() - 0.28, (p[2] - 3.3).abs() - 0.42, 0.08)
            },
            c + v(-2.7, -2.7, 2.8),
            c + v(2.7, 2.7, 3.8),
        ),
        0.03,
    );
    // anvil: waisted body, square heel, tapering horn
    let ll = Local { c: c + v(0.0, 0.0, st), r: rot(0.0, 0.0, -7.0), s: 1.0 };
    let h = FACE - st;
    let body = move |p: V3| {
        let V3([x, y, z]) = ll.inv(p);
        let w = 1.0 - 0.36 * (PI * (z / (h * 0.68)).clamp(0.0, 1.0)).sin().powf(0.8);
        let g = (x.abs() - 2.0 * w - (if z > h * 0.62 { 0.35 } else { 0.0 })).max(y.abs() - 1.45 * w);
        smax(g, (z - h).max(-z - 0.2), 0.12) * 0.75
    };
    f.add(Func(body, ll.c - v(3.0, 3.0, 0.3), ll.c + v(3.0, 3.0, h + 0.1)), 0.05);
    f.add(
        limb(
            &[ll.p(v(-1.6, 0.0, h - 0.78)), ll.p(v(-3.0, 0.0, h - 0.7)), ll.p(v(-4.5, 0.0, h - 0.4))],
            &[0.78, 0.68, pick(cfg, 0.36, 0.54)],
            6,
        ),
        0.08,
    );
    // the blade being forged, with a rough tang end in the tongs
    let [a, b] = BLADE;
    let d = (b - a).unit();
    let mm = Local { c: (a + b) / 2.0, r: M3([d, v(0.0, 0.0, 1.0).cross(d), v(0.0, 0.0, 1.0)]), s: 1.0 };
    let ln = (b - a).len() / 2.0;
    let blade = move |p: V3| {
        let V3([x, y, z]) = mm.inv(p);
        let y = y - 0.018 * (x + ln).powi(2) + 0.2;
        let w = 0.72 * ((ln - x) / 1.5).clamp(pick(cfg, 0.55, 0.85), 1.0);
        smax(y.abs() - w, z.abs() + 0.18 * y.abs() - pick(cfg, 0.42, 0.62), 0.08) * 0.9 + (x.abs() - ln).max(0.0)
    };
    f.add(Func(blade, a.min(b) - V3::splat(1.6), a.max(b) + V3::splat(1.6)), 0.03);
    // sparks still flying from the last blow
    let s0 = c + v(-0.3, -0.3, FACE + 0.6);
    for [x, y, z, r] in [[-4.0, -1.4, 2.2, 1.4], [-0.7, -2.2, 3.9, 1.6], [-3.0, 0.6, 5.4, 1.4]] {
        let e = s0 + v(x, y, z);
        f.add(limb(&[s0, s0 * 0.5 + e * 0.5 + v(0.0, 0.0, 0.35), e], &[0.5, pick(cfg, 0.4, 0.6), pick(cfg, 0.38, 0.6)], 5), 0.05);
        star(cfg, f, e, r);
    }
    for (x, y, z) in [(-2.6, -1.9, 0.7), (1.0, -1.9, 1.0), (-1.6, 1.6, 1.7)] {
        f.add(Cone(s0, s0 + v(x, y, z), 0.5, pick(cfg, 0.34, 0.58)), 0.05);
    }
}

fn torso(cfg: &Cfg, f: &mut Field) {
    let tt = *TORSO;
    let e = |f: &mut Field, q: V3, r: V3, rr: M3, k: f64| f.add(tt.ell(q, r, rr), k);
    f.add(Ellipsoid(PELVIS, v(2.7, 2.3, 2.0), M3::ID), 0.0);
    f.add(limb(&[PELVIS, PELVIS * 0.5 + CHEST * 0.5 + v(0.0, 0.5, 0.0), CHEST], &[2.45, 2.45, 2.9], 6), 0.6);
    e(f, v(0.0, 0.2, 0.3), v(3.6, 2.5, 2.9), M3::ID, 0.7);
    e(f, v(0.0, 0.7, 2.2), v(3.9, 1.8, 1.5), M3::ID, 0.7);
    f.add(limb(&[tt.p(v(0.0, 0.7, 2.6)), tt.p(v(0.0, -0.5, 3.9)), HEAD.p(v(0.0, 0.9, -0.6))], &[2.3, 2.0, 1.9], 6), 0.6);
    for s in [-1.0, 1.0] {
        e(f, v(s * 1.65, -1.85, 1.1), v(1.75, 0.95, 1.3), rot(0.0, s * 14.0, s * 12.0), 0.18); // chest
        e(f, v(s * 2.2, 1.0, 2.9), v(1.9, 1.35, 1.0), rot(0.0, s * 22.0, 0.0), 0.3); // trapezius
        e(f, v(s * 1.9, 2.05, 1.0), v(1.45, 0.75, 1.6), rot(0.0, -s * 15.0, s * 14.0), 0.22); // shoulder blade
        e(f, v(s * 3.0, 0.7, -0.6), v(0.95, 1.6, 2.3), rot(0.0, s * 12.0, 0.0), 0.3); // lats
        e(f, v(s * 0.95, 2.05, -2.0), v(0.8, 0.7, 2.0), M3::ID, 0.25); // loins
        for i in 0..3 {
            e(f, v(s * 0.75, -2.0 + 0.12 * i as f64, -0.7 - 1.05 * i as f64), v(0.78, 0.6, 0.56), M3::ID, 0.1); // belly
            f.sub(
                limb(
                    &[
                        tt.p(v(s * 3.55, -0.6, -0.3 - 0.85 * i as f64)),
                        tt.p(v(s * 2.9, -1.65, -0.75 - 0.85 * i as f64)),
                        tt.p(v(s * 1.9, -2.2, -0.9 - 0.85 * i as f64)),
                    ],
                    &[0.1, pick(cfg, 0.2, 0.17), 0.1],
                    6,
                ),
                0.15,
            );
        }
        // collar bone
        f.add(
            limb(
                &[tt.p(v(s * 0.3, -2.1, 2.55)), tt.p(v(s * 1.9, -1.35, 3.05)), tt.p(v(s * 3.5, -0.3, 2.95))],
                &[0.36, 0.4, 0.4],
                6,
            ),
            0.2,
        );
        f.sub(tt.sphere(v(s * 2.05, -2.85, 0.55), 0.13), 0.05);
        f.add(tt.sphere(v(s * 2.05, -2.62, 0.5), 0.24), 0.06);
    }
    f.sub(limb(&[tt.p(v(0.0, -2.9, 1.9)), tt.p(v(0.0, -2.75, 0.4))], &[0.16, 0.16], 6), 0.2);
    if !cfg.fdm {
        // scars across the chest and the side
        for pp in [
            [v(-2.9, -2.55, 1.9), v(-1.7, -2.95, 1.2), v(-0.7, -2.85, 0.4)],
            [v(-2.6, -2.75, 1.2), v(-1.5, -2.95, 0.6), v(-0.6, -2.7, -0.1)],
        ] {
            f.sub(limb(&pp.iter().copied().map(|q| tt.p(q)).collect::<Vec<_>>(), &[0.07, 0.17, 0.07], 6), 0.06);
        }
    }
}

/// The one leg: a bent, tree-trunk thigh and calf on a colossal bare foot.
fn leg(cfg: &Cfg, f: &mut Field) {
    let e = |f: &mut Field, c: V3, r: V3, d: V3, k: f64| f.add(Ellipsoid(c, r, frame_part(d, v(0.0, 1.0, 0.0))), k);
    let (th, sh) = ((KNEE - PELVIS).unit(), (ANKLE - KNEE).unit());
    f.add(limb(&[PELVIS + v(0.0, 0.2, -0.3), PELVIS * 0.5 + KNEE * 0.5 + v(0.0, -0.1, 0.1), KNEE], &[2.6, 2.55, 1.7], 6), 0.6);
    f.add(limb(&[KNEE, KNEE * 0.55 + ANKLE * 0.45 + v(0.0, 0.35, 0.0), ANKLE], &[1.65, 1.75, 1.2], 6), 0.35);
    e(f, KNEE + v(0.0, -0.85, 0.15), v(0.95, 0.75, 0.85), v(0.0, 0.4, 1.0), 0.2); // kneecap
    for s in [-1.0, 1.0] {
        e(f, KNEE - th * 1.7 + v(s * 1.05, -0.75, 0.25), v(0.95, 0.95, 1.6), th, 0.2);
        e(f, KNEE + sh * 1.9 + v(s * 0.85, 1.25, 0.35), v(0.95, 1.0, 1.9), sh, 0.2); // calf
        f.add(Sphere(ANKLE + v(s * 1.05, -0.1, -0.2), 0.62), 0.25); // ankle bones
    }
    f.add(limb(&[KNEE + sh * 0.9 + v(0.0, -1.15, -0.4), ANKLE + v(0.0, -0.95, 0.4)], &[0.5, 0.45], 6), 0.35); // shin
    // tendon
    f.add(limb(&[ANKLE + v(0.0, 0.55, 2.0), ANKLE + v(0.0, 0.95, 0.0), FOOT.p(v(0.0, 3.3, 0.0))], &[0.45, 0.45, 0.7], 6), 0.5);
    let ff = *FOOT;
    let foot = move |p: V3| {
        let V3([x, y, z]) = ff.inv(p);
        let top = 0.65 + 1.9 * (-((y - 2.1) / 2.2).powi(2)).exp() - 0.12 * x * x + 0.1;
        smax(sole(x, y) * 1.15 + 0.28 * z.max(0.0), smax(z - top, -z - 1.1, 0.2) * 0.75, 0.7)
    };
    f.add(Func(foot, ff.c + v(-3.0, -5.0, -1.2), ff.c + v(3.0, 5.0, 3.0)), 0.45);
    for (_, V3([x, y, mut r])) in TOES.iter().copied().enumerate() {
        r *= 1.08;
        f.add(
            limb(
                &[ff.p(v(x * 0.85, y + 1.7, 0.45)), ff.p(v(x, y + 0.55, 0.42)), ff.p(v(x * 1.02, y - 0.15, -0.05))],
                &[r * 0.9, r, r],
                6,
            ),
            0.1,
        );
        f.add(ff.ell(v(x * 1.02, y - 0.15 - r * 0.72, 0.16), v(r * 0.62, 0.34, r * 0.42), rot(-25.0, 0.0, 0.0)), 0.03); // nail
        if !cfg.fdm {
            f.add(limb(&[ff.p(v(x * 0.8, y + 1.7, 0.95)), ff.p(v(x * 0.5, 0.2, 1.75))], &[0.28, 0.28], 6), 0.35); // tendons
        }
    }
}

fn frame_part(d: V3, up: V3) -> M3 {
    let w = d.unit();
    let u = up.cross(w).unit();
    M3([u, w.cross(u), w])
}

/// Ragged waistcloth, rope belt knotted behind, and the scorched apron hanging over the knee.
fn cloth(cfg: &Cfg, f: &mut Field, seed: u64) {
    let mut rng = Rng::new(seed);
    let ph = rng.uniforms(0.0, 6.28, 4);
    let (zt, zb) = (PELVIS[2] + 0.9, 7.6);
    let fn_ = move |p: V3| {
        let t = ((zt - p[2]) / (zt - zb)).clamp(0.0, 1.3);
        let (x, y) = (p[0] - PELVIS[0] - 0.7 * t, p[1] - PELVIS[1] + 0.9 * t);
        let a = x.atan2(-y);
        let fold = (5.5 * a + 0.5 * (2.0 * a + ph[0]).sin() + 0.6 * t).sin().abs().powf(0.7);
        let rr = 1.0 / ((a.sin() / (2.75 + 0.75 * t)).powi(2) + (a.cos() / (2.4 + 1.0 * t)).powi(2)).sqrt()
            + (0.12 + pick(cfg, 0.5, 0.3) * t) * (fold - 0.55);
        let r = (x * x + y * y).sqrt();
        let rag =
            0.75 * (3.0 * a + ph[1]).sin() + 0.5 * (7.0 * a + ph[2]).sin() + pick(cfg, 0.15, 0.0) * (12.0 * a + ph[3]).sin();
        let rag = rag * pick(cfg, 1.0, 0.3);
        let hem = zb + 0.3 + (rag - 0.3) * ((r - 1.6) / 1.2).clamp(0.0, 1.0); // ragged at the edge, level inside
        smax((r - rr) * 0.75, (p[2] - zt).max((hem - p[2]) * 0.6), 0.2)
    };
    f.add(Func(fn_, v(-4.6, -3.6, 5.6), v(6.0, 7.0, zt + 0.1)), 0.12);
    // apron
    let apron = |u: f64, vv: f64| {
        let z = zt + 0.3 - 9.3 * vv;
        let x = PELVIS[0] + 1.1 * vv + (u - 0.5) * (4.0 + 1.0 * vv);
        let y = interp(z, &[2.8, 5.0, 7.2, 8.6, 10.5, 12.8], &[-2.9, -3.75, -4.15, -3.7, -1.45, 0.0]);
        let q = (u - 0.5) * 2.0;
        let y = y + (0.5 + 0.7 * (1.0 - vv)) * q * q + 0.24 * (8.5 * u + 0.6).sin() * vv;
        let z = z + (0.5 * (9.0 * u + 1.0).sin() + 0.35 * (17.0 * u).sin()) * (vv - 0.7).clamp(0.0, 1.0) / 0.3 + 0.3 * q * q;
        v(x, y, z)
    };
    f.add(Cloth::new(apron, pick(cfg, 0.4, 0.6), 11.0), 0.1);
    if !cfg.fdm {
        for (u, vv, r) in [(0.25, 0.62, 0.34), (0.68, 0.8, 0.42), (0.55, 0.45, 0.28), (0.8, 0.5, 0.25)] {
            // burns
            let p = apron(u, vv);
            f.sub(Sphere(p + v(0.0, -0.45, 0.0), r), 0.06);
        }
        for u in [0.05, 0.95] {
            // stitched edge
            for vv in arange(0.1, 0.9, 0.075).collect::<Vec<_>>() {
                let p = apron(u, vv);
                f.add(Ellipsoid(p + v(0.0, -0.3, 0.0), v(0.16, 0.18, 0.24), M3::ID), 0.03);
            }
        }
    }
    // rope belt
    let c = PELVIS + v(0.0, -0.05, 1.15);
    let n = 72;
    for s in 0..2 {
        let mut pp = Vec::new();
        for i in 0..n + 1 {
            let a = 2.0 * PI * i as f64 / n as f64;
            let w = 17.0 * a + PI * s as f64;
            let r = 1.0 + 0.085 * w.cos();
            pp.push(c + v(2.85 * r * a.sin(), -2.6 * r * a.cos(), 0.24 * w.sin()));
        }
        f.add(limb(&pp, &vec![pick(cfg, 0.36, 0.45); n + 1], 1), 0.03);
    }
    let k = c + v(0.2, 2.75, 0.0);
    f.add(Ellipsoid(k, v(0.75, 0.55, 0.62), M3::ID), 0.05);
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[k, k + v(s * 1.0, 0.45, 0.55), k + v(s * 1.5, 0.35, -0.2), k + v(s * 0.3, 0.15, -0.1)],
                &[pick(cfg, 0.38, 0.55), pick(cfg, 0.42, 0.56), pick(cfg, 0.42, 0.56), pick(cfg, 0.38, 0.55)],
                6,
            ),
            0.04,
        );
        f.add(
            limb(
                &[k, k + v(s * 0.45, 0.6, -1.2), k + v(s * 0.85, 0.5, -2.7)],
                &[pick(cfg, 0.4, 0.55), pick(cfg, 0.42, 0.58), 0.6],
                6,
            ),
            0.05,
        );
    }
}

/// Big hand closed round a shaft of radius rh along ax; out points from the shaft to the back of the hand.
fn fist(f: &mut Field, c: V3, ax: V3, out: V3, rh: f64, s: f64) {
    let ax = ax.unit();
    let out = (out - ax * out.dot(ax)).unit();
    let t = ax.cross(out);
    f.add(Ellipsoid(c + out * (rh + 0.5 * s), v(0.55 * s, 0.85 * s, 1.02 * s), M3([out, t, ax])), 0.15);
    let r = 0.32 * s;
    for i in 0..4 {
        let z = (i as f64 - 1.5) * 0.52 * s;
        let pp = [[0.35_f64, 0.62_f64], [1.2, 0.5], [2.2, 0.3], [3.2, 0.25], [3.9, 0.2]]
            .into_iter()
            .map(|[b, q]| c + ax * z + (out * b.cos() + t * b.sin()) * (rh + q * s))
            .collect::<Vec<_>>();
        f.add(limb(&pp, &[r, r * 1.12, r, r, r * 0.9], 4), 0.03);
        f.add(Sphere(pp[1] * 0.55 + pp[0] * 0.45 + out * 0.08, r * 1.12), 0.08); // knuckle
    }
    let pp = [[-0.4_f64, 0.5_f64], [-1.4, 0.42], [-2.4, 0.3]]
        .into_iter()
        .map(|[b, q]| c + ax * 0.8 * s + (out * b.cos() + t * b.sin()) * (rh + q * s))
        .collect::<Vec<_>>();
    f.add(limb(&pp, &[r * 1.25, r * 1.2, r], 4), 0.05);
}

fn arm(cfg: &Cfg, f: &mut Field, s: f64, sh: V3, el: V3, hd: V3, _rng: &mut Rng) {
    let (u, vv) = ((el - sh).unit(), (hd - el).unit());
    let (lu, lv) = ((el - sh).len(), (hd - el).len());
    let wr = hd - vv * 1.3;
    let b = (vv - u * u.dot(vv)).unit(); // the side the elbow bends to: biceps
    let side = u.cross(b);
    let e = |f: &mut Field, c: V3, r: V3, d: V3, k: f64| f.add(Ellipsoid(c, r, frame_part(d, b)), k);
    f.add(limb(&[sh, sh * 0.5 + el * 0.5, el], &[1.75, 1.45, 1.2], 6), 0.5);
    f.add(limb(&[el, el + vv * lv * 0.3, wr, hd - vv * 0.5], &[1.2, 1.45, 0.92, 0.9], 6), 0.25);
    e(f, sh + u * 0.55 + v(0.35 * s, 0.0, 0.3), v(1.75, 1.8, 2.05), u, 0.25); // shoulder cap
    e(f, sh + u * lu * 0.6 + b * 0.62, v(1.05, 1.15, 1.6), u, 0.18); // biceps
    for q in [-1.0, 1.0] {
        e(f, sh + u * lu * 0.55 - b * 0.6 + side * 0.55 * q, v(0.85, 0.95, 1.75), u, 0.18); // triceps
    }
    e(f, el + vv * lv * 0.28 + side * 0.55, v(0.95, 1.05, 1.75), vv, 0.18); // forearm
    e(f, el + vv * lv * 0.32 - side * 0.6, v(0.85, 1.0, 1.7), vv, 0.18);
    f.add(Sphere(el - (b - u) * 0.55, 0.75), 0.3);
    if !cfg.fdm {
        for i in 0..3 {
            // tendons at the wrist
            let o = -b * 0.5 + side * (i as f64 - 1.0) * 0.5;
            f.add(limb(&[el + vv * lv * 0.45 + o * 1.9, wr + o * 1.35], &[0.22, 0.2], 6), 0.18);
        }
        // burn marks (raised rings of scar) and cuts, placed on the skin
        for (t, a, r) in [(0.35_f64, 0.4_f64, 0.42_f64), (0.55, 1.5, 0.34), (0.45, -0.9, 0.4), (0.7, -0.2, 0.3), (0.6, 2.6, 0.36)]
        {
            let c = el + vv * lv * t;
            let d = -b * a.cos() + side * a.sin();
            if let Some(p) = f.surface_point(c, d, 2.4) {
                f.add(Ring(p, d.unit(), r, 0.13), 0.06);
                f.sub(Ellipsoid(p + d * 0.05, v(r * 0.75, r * 0.75, 0.2), frame_part(d, u)), 0.06);
            }
        }
        for [t, a] in [[0.42, 0.7_f64], [0.52, 0.8], [0.62, 0.9], [0.45, -1.2]] {
            let mut pp = Vec::new();
            for q in [-0.45, 0.0, 0.45] {
                let d = -b * (a + q).cos() + side * (a + q).sin();
                pp.push(f.surface_point(sh + u * lu * (t + 0.12 * q), d, 2.6));
            }
            if let Some(pp) = pp.into_iter().collect::<Option<Vec<_>>>() {
                f.sub(limb(&pp, &[0.08, 0.17, 0.08], 6), 0.05);
            }
        }
    }
}

fn head(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let ll = *HEAD;
    let eye = v(0.0, -1.7, 0.85);
    let re = 2.15;
    // jaw chin
    let ops = vec![
        add(ll.ell(v(0.0, 0.3, 0.7), v(2.75, 2.7, 2.75), M3::ID), 0.4),
        add(ll.ell(v(0.0, -0.7, -1.7), v(2.45, 1.95, 1.35), M3::ID), 0.4),
        add(ll.ell(v(0.0, -1.75, -2.35), v(1.35, 0.95, 0.8), M3::ID), 0.3),
        sub(ll.sphere(eye + v(0.0, -0.5, 0.0), re + 0.12), 0.3),
        add(ll.sphere(eye, re), 0.03),
    ];
    f.apply_ops(&ops);
    // iris raised off the eyeball, with rays; a deep pupil that keeps a highlight
    let ee = Local { c: ll.p(eye), r: ll.r * rot(6.0, 0.0, -3.0), s: ll.s };
    let iris = move |p: V3| {
        let V3([x, y, z]) = ee.inv(p);
        let q = (x * x + z * z).sqrt();
        let r = (q * q + y * y).sqrt();
        let a = z.atan2(x);
        let ray = pick(cfg, 0.04, 0.0) * (14.0 * a).cos() * ((q - 0.5) / 0.2).clamp(0.0, 1.0);
        let lift = pick(cfg, 0.2, 0.12) - pick(cfg, 0.12, 0.05) * ((1.3 - q) / 0.4).clamp(0.0, 1.0);
        smax(r - re - lift - ray, (q - 1.5).max(y), 0.1)
    };
    f.add(Func(iris, ee.c - V3::splat(2.4), ee.c + V3::splat(2.4)), 0.02);
    f.sub(ee.cone(v(0.0, -re - 0.6, 0.0), v(0.0, -re + 0.35, 0.0), 0.58, 0.46), 0.04);
    f.add(ee.sphere(v(0.34, -re - 0.02, 0.36), pick(cfg, 0.26, 0.32)), 0.02);
    let lids = move |p: V3| {
        // one skin over the eyeball with an almond-shaped opening
        let V3([x, y, z]) = ee.inv(p);
        let shut = 1.0 - (x.abs() / 1.9).powf(2.4);
        let edge = if z > 0.0 { z - 1.15 * shut + 0.16 * (1.0 - x.abs() / 1.9) } else { -z - 1.35 * shut };
        smax((x * x + y * y + z * z).sqrt() - re - pick(cfg, 0.46, 0.3), -(if y < 0.0 { edge } else { 1.0 }) * 0.8, 0.14)
    };
    f.add(Func(lids, ee.c - V3::splat(re) - V3::splat(0.8), ee.c + V3::splat(re) + V3::splat(0.8)), 0.05);
    if !cfg.fdm {
        for i in 0..3 {
            // bags under the eye
            let r = re + 0.45 + 0.34 * i as f64;
            f.sub(
                limb(
                    &[-0.95_f64, -0.5, 0.0, 0.5, 0.95]
                        .into_iter()
                        .map(|a| ll.p(eye + v(r * a.sin(), -0.75 + 0.5 * a.abs() + 0.12 * i as f64, -r * a.cos())))
                        .collect::<Vec<_>>(),
                    &[0.07, 0.13, 0.13, 0.13, 0.07],
                    6,
                ),
                0.08,
            );
        }
    }
    for s in [-1.0, 1.0] {
        // brow: one knotted V, with bristling tufts at its ends
        f.add(
            limb(
                &[
                    ll.p(v(0.0, -3.35, 2.45)),
                    ll.p(v(s * 1.1, -3.1, 2.95)),
                    ll.p(v(s * 2.15, -2.0, 3.1)),
                    ll.p(v(s * 2.75, -0.9, 2.5)),
                ],
                &[0.62, 0.68, 0.6, 0.42],
                6,
            ),
            0.15,
        );
        for i in 0..cfg.choose(6, 4) {
            let t = i as f64 / (pick(cfg, 6.0, 4.0) - 1.0);
            let p = v(s * (0.5 + 1.9 * t), -3.45 + 1.9 * t.powf(1.4), 2.75 + 0.35 * t);
            f.add(
                limb(
                    &[
                        ll.p(p),
                        ll.p(p + v(s * 0.22, -0.32, 0.5)),
                        ll.p(p + v(s * (0.5 + 0.7 * t), -0.1, 1.05 + 0.2 * (3.0 * i as f64).cos())),
                    ],
                    &[0.4, pick(cfg, 0.4, 0.58), pick(cfg, 0.36, 0.66)],
                    4,
                ),
                0.05,
            );
        }
        f.sub(limb(&[ll.p(v(s * 0.3, -4.0, 2.6)), ll.p(v(s * 0.34, -3.7, 3.25))], &[0.12, 0.1], 6), 0.1); // frown
        // nose, folds, cheek
        f.add(ll.ell(v(s * 0.62, -3.35, -1.25), v(0.5, 0.5, 0.42), M3::ID), 0.12);
        f.sub(ll.sphere(v(s * 0.42, -3.85, -1.5), pick(cfg, 0.2, 0.22)), 0.06);
        f.add(ll.ell(v(s * 1.75, -2.25, -1.1), v(0.85, 0.7, 0.6), rot(0.0, s * 25.0, s * 25.0)), 0.2);
        // ear
        f.add(ll.ell(v(s * 2.75, 0.35, 0.3), v(0.5, 0.85, 1.2), rot(-12.0, s * 12.0, s * 25.0)), 0.12);
        f.add(limb(&[ll.p(v(s * 2.9, 0.6, 0.9)), ll.p(v(s * 3.5, 1.1, 1.8))], &[0.55, pick(cfg, 0.32, 0.53)], 6), 0.15);
        f.sub(ll.ell(v(s * 3.2, 0.0, 0.35), v(0.3, 0.42, 0.7), rot(-12.0, s * 12.0, s * 25.0)), 0.1);
    }
    f.add(ll.ell(v(0.0, -3.45, -1.1), v(0.62, 0.68, 0.52), M3::ID), 0.15);
    // snarl: gritted teeth, two tusks from the lower jaw
    let mz = -2.12;
    let mm = [-1.75, -0.9, 0.0, 0.9, 1.75]
        .into_iter()
        .map(|x| ll.p(v(x, -2.95 + 0.17 * x * x, mz - 0.1 * x * x + 0.0)))
        .collect::<Vec<_>>();
    f.add(limb(&mm, &[0.55, 0.78, 0.82, 0.78, 0.55], 6), 0.15);
    let m2 = mm.iter().copied().map(|p| p + ll.r * v(0.0, -0.62, 0.0)).collect::<Vec<_>>();
    f.sub(limb(&m2, &[0.3, 0.5, 0.54, 0.5, 0.3], 6), 0.06);
    let n = cfg.choose(7, 4);
    for i in 0..n {
        let x = -1.2 + 2.4 * i as f64 / (n as f64 - 1.0);
        for q in [-1.0, 1.0] {
            let c = v(x, -3.28 + 0.17 * x * x, mz - 0.1 * x * x + q * 0.25);
            f.add(ll.ell(c, v(pick(cfg, 0.24, 0.44), 0.36, pick(cfg, 0.3, 0.34)), M3::ID), 0.015);
        }
    }
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[ll.p(v(s * 1.28, -3.05, -2.6)), ll.p(v(s * 1.42, -3.6, -2.0)), ll.p(v(s * 1.5, -3.6, -1.1))],
                &[0.46, pick(cfg, 0.42, 0.55), pick(cfg, 0.32, 0.55)],
                6,
            ),
            0.04,
        );
    }
    // beard round the jaw
    for (row, m) in [cfg.choose(13, 8), cfg.choose(11, 7)].into_iter().enumerate() {
        for i in 0..m {
            let a = -1.75 + 3.5 * i as f64 / (m as f64 - 1.0);
            let o = v(a.sin(), -a.cos(), 0.0);
            let p = v(0.0, -0.35, -2.3 - 0.45 * row as f64) + o.zip(v(2.25, 2.0, 0.0), |a, b| a * b) * (1.0 - 0.18 * row as f64);
            let ln = rng.uniform(1.5, 2.2) * (1.15 - 0.2 * a.abs() / 1.75);
            f.add(
                limb(
                    &[
                        ll.p(p),
                        ll.p(p + o * 0.5 + v(0.0, 0.0, -0.5 * ln)),
                        ll.p(p + o * 0.35 + v(0.3 * (3.0 * i as f64).sin(), 0.0, -ln)),
                    ],
                    &[0.46, pick(cfg, 0.44, 0.56), pick(cfg, 0.35, 0.66)],
                    4,
                ),
                0.06,
            );
        }
    }
    // twisted headband, knotted at its left temple
    let (c0, n) = (v(0.0, 0.35, 2.95), 64);
    for s in 0..2 {
        let mut pp = Vec::new();
        for i in 0..n + 1 {
            let a = 2.0 * PI * i as f64 / n as f64;
            let w = 13.0 * a + PI * s as f64;
            let r = 1.0 + 0.09 * w.cos();
            pp.push(ll.p(c0 + v(2.28 * r * a.sin(), -2.3 * r * a.cos(), 0.27 * w.sin() + 0.75 * a.cos())));
        }
        f.add(limb(&pp, &vec![pick(cfg, 0.38, 0.46); n + 1], 1), 0.03);
    }
    let k = ll.p(c0 + v(2.45, -0.4, 0.2));
    f.add(Sphere(k, 0.66), 0.05);
    for d in [v(0.55, -0.5, 1.5), v(1.5, 0.3, 1.1)] {
        f.add(limb(&[k, k + ll.r * d * 0.55, k + ll.r * d], &[0.42, 0.44, pick(cfg, 0.5, 0.66)], 4), 0.05);
    }
    // wild hair: crown, then the mane down the back
    for (row, (y, z, m, sp, ln, up)) in [
        (-0.9, 2.95, 7, 1.3, 1.9, 1.5),
        (0.4, 3.0, 8, 1.6, 2.5, 1.0),
        (1.6, 2.1, 9, 2.1, 2.9, 0.25),
        (2.1, 0.8, 9, 2.3, 2.8, -0.35),
        (2.0, -0.5, 8, 2.1, 2.6, -0.8),
    ]
    .into_iter()
    .enumerate()
    {
        let m = cfg.choose(m, (m * 2 / 3).max(4));
        for i in 0..m {
            let q = -1.0 + 2.0 * i as f64 / (m as f64 - 1.0);
            let p = v(sp * q, y - (if row > 1 { 0.55 * q * q } else { 0.0 }), z - 0.45 * q * q);
            let d = v(0.95 * q + rng.uniform(-0.2, 0.2), if row > 0 { 1.0 } else { 0.35 }, up + rng.uniform(-0.15, 0.15)).unit();
            let l1 = ln * rng.uniform(0.8, 1.2);
            f.add(
                limb(
                    &[
                        ll.p(p),
                        ll.p(p + d * l1 * 0.5 + v(0.0, 0.0, 0.12)),
                        ll.p(p + d * l1 + v(0.15 * (5.0 * i as f64).sin(), 0.0, if row < 2 { 0.3 } else { -0.45 })),
                    ],
                    &[0.58, pick(cfg, 0.52, 0.62), pick(cfg, 0.35, 0.66)],
                    5,
                ),
                0.06,
            );
        }
    }
    for j in 0..8 {
        // down the spine
        let t = j as f64 / 7.0;
        let c = TORSO.p(v(0.0, 2.35 - 0.35 * t, 3.0 - 5.2 * t));
        let w = 1.25 * (1.0 - 0.65 * t);
        let m = if j < 5 { cfg.choose(5, 3) } else { 3 };
        for i in 0..m {
            let q = -1.0 + 2.0 * i as f64 / (m as f64 - 1.0);
            let p = c + TORSO.r * v(w * q, -0.15 * q * q - 0.2, 0.2 * (i % 2) as f64);
            let d = TORSO.r * v(0.45 * q, 0.75, -0.75).unit();
            let l1 = rng.uniform(1.5, 2.1) * (1.0 - 0.3 * t);
            f.add(
                limb(
                    &[p, p + d * l1 * 0.55, p + d * l1 + v(0.0, -0.1, -0.35)],
                    &[0.5, pick(cfg, 0.44, 0.58), pick(cfg, 0.34, 0.7)],
                    4,
                ),
                0.06,
            );
        }
    }
}

fn hammer(cfg: &Cfg, f: &mut Field) {
    let d = *HAFT;
    let rh = cfg.r_haft(0.56);
    f.add(Cone(HAND_R - d * 3.1, *HAMMER + d * 2.1, rh, rh), 0.0);
    f.add(Cone(HAND_R - d * 3.3, HAND_R - d * 2.9, rh + 0.22, rh + 0.22), 0.06);
    if !cfg.fdm {
        for i in 0..4 {
            f.add(Ring(HAND_R + d * (1.75 + 0.42 * i as f64), d.unit(), rh, 0.17), 0.04); // binding
        }
    }
    let ax = v(-0.62, -0.78, 0.0);
    let ax = (ax - d * ax.dot(d)).unit(); // toward the striking face
    let ll = Local { c: *HAMMER, r: M3([ax, d.cross(ax), d]), s: 1.0 };
    let nz = Noise3::new(0.9, 77);
    let head = move |p: V3| {
        let V3([x, y, z]) = ll.inv(p);
        let band = (1.0 - (x - 2.35).abs() / 0.42).clamp(0.0, 1.0).max((1.0 - (x - 0.95).abs() / 0.42).clamp(0.0, 1.0));
        let w = 1.55 + 0.24 * (band * 5.0).clamp(0.0, 1.0) - 0.45 * ((x - 3.05) / 0.6).clamp(0.0, 1.0);
        let t = ((-x - 0.7) / 2.9).clamp(0.0, 1.0); // peen
        let hz = w * (1.0 - t) + 0.38 * t;
        let hy = w * (1.0 - t) + 1.3 * t;
        let (qy, qz) = (y.abs() - hy, z.abs() - hz);
        let g = smax(smax(qy, qz, 0.1), (y.abs() + z.abs()) * 0.7071 - (hy + hz) * 0.7071 * 0.86, 0.08);
        smax(g * 0.9, (x - 3.6).max(-x - 3.6), 0.12) * 0.9 + 0.035 * nz.at(p)
    };
    f.add(Func(head, *HAMMER - V3::splat(4.6), *HAMMER + V3::splat(4.6)), 0.04);
    for (y, z, r) in [(0.4, 0.3, 0.5), (-0.5, -0.4, 0.42), (0.35, -0.65, 0.35)] {
        // dents in the face
        f.sub(ll.sphere(v(3.75, y, z), r * 0.75), 0.06);
    }
    f.add(ll.cuboid(v(0.0, 0.0, 1.75), v(0.5, 0.75, 0.3), 0.08, M3::ID), 0.05); // collar round the eye
    f.add(ll.cuboid(v(0.0, 0.0, 2.3), v(pick(cfg, 0.3, 0.5), 0.62, 0.45), 0.06, M3::ID), 0.04); // wedge
}

fn tongs(cfg: &Cfg, f: &mut Field) {
    let r = pick(cfg, 0.4, 0.55);
    let (a, b) = (HAND_L, BLADE[0] + (BLADE[1] - BLADE[0]).unit() * 0.8);
    let d = (b - a).unit();
    let side = d.cross(v(0.0, 0.0, 1.0)).unit();
    let up = side.cross(d);
    let ln = (b - a).len();
    for s in [-1.0, 1.0] {
        let pp = vec![
            a - d * 2.6 + up * 0.5 * s,
            a + up * 0.3 * s,
            a + d * ln * 0.5 - up * 0.1 * s,
            a + d * ln * 0.75 - up * 0.85 * s,
            b - up * 0.62 * s,
        ];
        f.add(limb(&pp, &vec![r; 5], 6), 0.05);
    }
    f.add(Cone(a + d * ln * 0.5 - side * 0.55, a + d * ln * 0.5 + side * 0.55, 0.62, 0.62), 0.05); // rivet
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 8383;
    let (rr, _, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 37.5), cfg.vox(0.095));
    let mut g = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 16.0), f.h);
    g.add(ground(cfg, r_top, seed), 0.0);
    for (i, V3([x, y, r])) in
        [v(-9.6, -3.3, 1.5), v(-1.2, -9.9, 1.2), v(-10.0, 3.6, 1.2), v(9.7, -4.7, 1.0), v(4.2, 10.0, 1.1)].into_iter().enumerate()
    {
        g.add(yokai::rock(v(x, y, 0.2), v(r, r * 0.85, r * 0.75), seed + 10 + i as u64, 11), 0.06);
    }
    furnace(cfg, &mut g, &mut rng, seed + 3);
    bellows(cfg, &mut g);
    anvil(cfg, &mut g, seed + 5);
    // the smith
    torso(cfg, &mut f);
    leg(cfg, &mut f);
    arm(cfg, &mut f, -1.0, *SH_R, EL_R, HAND_R, &mut rng);
    arm(cfg, &mut f, 1.0, *SH_L, EL_L, HAND_L, &mut rng);
    cloth(cfg, &mut f, seed + 7);
    head(cfg, &mut f, &mut rng);
    hammer(cfg, &mut f);
    tongs(cfg, &mut f);
    fist(&mut f, HAND_R, *HAFT, HAND_R - EL_R, cfg.r_haft(0.56), 1.4);
    fist(&mut f, HAND_L, BLADE[0] - HAND_L, HAND_L - EL_L + v(0.0, 0.0, 1.0), 0.5, 1.4);
    yokai::merge(&mut f, &g, 0.08);
    let head_top = HEAD.p(v(0.0, 0.3, 3.45))[2];
    figure(yokai::finish(cfg, &mut f, 25.0, 0.0)?, &[("head_top", head_top)])
}
