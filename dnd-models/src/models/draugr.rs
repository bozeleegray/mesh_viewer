//! Draugr, Medium, 25 mm base: the barrow-dead of the Norse sagas, a corpse that guards its hoard and breaks whoever
//! comes for it.
use crate::bases::{Style, base_dims, heightfield};
use crate::geom::{M3, V3, interp, linspace, modulo, rot, v};
use crate::kits::common::arange;
use crate::kits::insect::polygon;
use crate::kits::limbs::limb;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::Cloth;
use crate::kits::robed;
use crate::kits::robed::Folds;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const PELVIS: V3 = v(0.0, 0.9, 13.9);
const CHEST: V3 = v(0.0, -0.9, 18.9);
static TORSO: LazyLock<Local> = LazyLock::new(|| Local { c: CHEST, r: rot(20.0, 0.0, 8.0), s: 1.0 });
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.3, -4.0, 23.9), r: rot(4.0, -5.0, 12.0), s: 1.08 });
const HAND_R: V3 = v(-7.0, -1.3, 27.0);
static AXE: LazyLock<V3> = LazyLock::new(|| v(0.42, 0.42, 0.8).unit());
const HAND_L: V3 = v(6.2, -4.7, 16.8);
static SHIELD_N: LazyLock<V3> = LazyLock::new(|| v(0.5, -0.86, 0.1).unit());
const PIT: V3 = v(-3.0, 4.9, 0.0);
static SLAB: LazyLock<Local> = LazyLock::new(|| Local { c: v(3.3, -4.7, 2.95), r: rot(3.0, 3.0, -14.0), s: 1.0 });
/// The strokes (x0, y0, x1, y1) of a rune in a field one high.
fn rune(name: &str) -> &'static [[f64; 4]] {
    match name {
        "f" => &[[0.0, 0.0, 0.0, 1.0], [0.0, 0.55, 0.5, 0.85], [0.0, 0.25, 0.5, 0.55]],
        "u" => &[[0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.5, 0.6], [0.5, 0.6, 0.5, 0.0]],
        "th" => &[[0.0, 0.0, 0.0, 1.0], [0.0, 0.75, 0.45, 0.5], [0.45, 0.5, 0.0, 0.25]],
        "r" => &[[0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.45, 0.75], [0.45, 0.75, 0.0, 0.5], [0.0, 0.5, 0.5, 0.0]],
        "k" => &[[0.0, 0.0, 0.0, 1.0], [0.0, 0.45, 0.5, 0.95]],
        "n" => &[[0.25, 0.0, 0.25, 1.0], [0.0, 0.65, 0.5, 0.35]],
        "t" => &[[0.25, 0.0, 0.25, 1.0], [0.25, 1.0, 0.0, 0.7], [0.25, 1.0, 0.5, 0.7]],
        _ => &[[0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.45, 0.65]],
    }
}
/// Relief of mail: rows of rings, every other row shifted by half a ring; cu, cv are the lengths of the sheet (mm).
fn rings(cfg: &Cfg, cu: f64, cv: f64) -> impl Fn(f64, f64) -> f64 {
    let (p, fdm) = (0.86, cfg.fdm);
    let (nu, nv) = ((cu / p).round_ties_even(), (cv / (0.8 * p)).round_ties_even().max(1.0));
    move |u: f64, w: f64| {
        if fdm {
            return 0.0;
        }
        let row = (w * nv).floor();
        let (a, b) = (modulo(u * nu + 0.5 * modulo(row, 2.0), 1.0) - 0.5, modulo(w * nv, 1.0) - 0.5);
        0.17 * (-((a.hypot(b) - 0.34) / 0.14).powi(2)).exp() - 0.05
    }
}

/// Func of the local coordinates (x, y, z) in the frame R at c, inside a ball of radius r.
fn oriented(c: V3, rr: M3, shape: impl Fn(V3) -> f64 + Send + Sync + 'static, r: f64) -> impl Prim {
    Func(move |p: V3| shape(rr.inv(p - c)), c - V3::splat(r), c + V3::splat(r))
}

/// Rotation matrix with columns (across, up-ish, n).
fn axes(n: V3, up: V3) -> M3 {
    let n = n.unit();
    let x = up.cross(n).unit();
    M3([x, n.cross(x), n])
}

fn disc(c: V3, n: V3, r: f64, h: f64, e: f64) -> impl Prim {
    oriented(
        c,
        axes(n, v(0.13, 1.0, 0.2)),
        move |p: V3| smax((p[0] * p[0] + p[1] * p[1]).sqrt() - r, p[2].abs() - h, e),
        r + h + 0.2,
    )
}

/// Undressed slab: a box with half extents e, its corners knocked off by n random planes, and a rough skin.
fn stone(c: V3, e: V3, seed: u64, rr: M3, n: usize, rough: f64) -> impl Prim {
    let mut rng = Rng::new(seed);
    let nn = (0..n).map(|_| rng.normal3(0.0, 1.0)).collect::<Vec<_>>().into_iter().map(V3::unit).collect::<Vec<_>>();
    let off = nn.iter().map(|q| v(q[0].abs(), q[1].abs(), q[2].abs()).dot(e) * rng.uniform(0.66, 0.85)).collect::<Vec<_>>();
    let (noise, fine) = (Noise3::new(1.8, seed), Noise3::new(0.6, seed + 1));
    let fn_ = move |p: V3| {
        let mut g = smax(smax(p[0].abs() - e[0], p[1].abs() - e[1], 0.25), p[2].abs() - e[2], 0.2);
        for (vv, o) in nn.iter().copied().zip(off.iter().copied()) {
            g = smax(g, vv[0] * p[0] + vv[1] * p[1] + vv[2] * p[2] - o, 0.12);
        }
        (g + rough * noise.at(p) + 0.05 * fine.at(p)) * 0.85
    };
    oriented(c, rr, fn_, e.len() + 0.3)
}

fn torso(cfg: &Cfg, f: &mut Field) {
    let tt = *TORSO;
    f.add(Ellipsoid(PELVIS, v(2.1, 1.65, 1.6), M3::ID), 0.0);
    f.add(limb(&[PELVIS, PELVIS * 0.5 + CHEST * 0.5 + v(0.0, 0.5, 0.0), CHEST], &[1.75, 1.4, 1.8], 6), 0.4);
    f.add(tt.ell(v(0.0, 0.2, 0.4), v(2.45, 1.7, 2.5), M3::ID), 0.5);
    f.add(tt.ell(v(0.0, 0.5, 2.1), v(2.8, 1.15, 0.95), M3::ID), 0.5);
    f.add(limb(&[tt.p(v(0.0, 0.3, 2.3)), tt.p(v(0.0, -0.6, 3.6)), HEAD.p(v(0.0, 0.7, -0.9))], &[1.25, 0.95, 1.05], 6), 0.4);
    for s in [-1.0, 1.0] {
        // cords of the neck
        f.add(
            limb(
                &[tt.p(v(s * 0.9, -0.9, 2.7)), tt.p(v(s * 0.85, -1.3, 3.6)), HEAD.p(v(s * 0.95, 0.0, -1.5))],
                &[0.36, 0.3, 0.36],
                4,
            ),
            0.1,
        );
    }
    // the wound: ribs over a dark hollow
    f.sub(tt.ell(v(-1.25, -1.55, -0.55), v(1.35, 1.0, 1.75), M3::ID), 0.1);
    for i in 0..cfg.choose(4, 3) {
        let z = 0.85 - i as f64 * cfg.pick(0.85, 1.1);
        let pp = vec![
            tt.p(v(-2.75, -0.1, z + 0.25)),
            tt.p(v(-2.2, -1.25, z)),
            tt.p(v(-1.2, -1.85, z - 0.25)),
            tt.p(v(0.1, -1.75, z - 0.1)),
        ];
        f.add(limb(&pp, &vec![cfg.pick(0.32, 0.52); 4], 6), 0.04);
    }
    // mail shirt, from the neck to the thigh
    let zz = vec![3.25, 2.95, 2.2, 0.6, -1.4, -3.4, -4.9, -7.0, -9.2];
    let vv = linspace(0.0, 1.0, zz.len()).collect::<Vec<_>>();
    let rx = vec![1.3, 2.35, 3.05, 3.0, 2.65, 2.45, 2.65, 3.15, 3.6];
    let ry = vec![1.2, 1.5, 1.75, 2.2, 2.0, 1.9, 2.15, 2.6, 3.0];
    let yy = vec![0.1, 0.3, 0.35, 0.15, 0.25, 0.5, 0.8, 0.95, 1.0];
    let shirt = |u: f64, vvv: f64| {
        let a = 2.0 * PI * u;
        let w = ((vvv - 0.66) / 0.34).clamp(0.0, 1.0);
        let fold = 1.0 + w * 0.12 * (7.0 * a + 0.6).sin() + 0.02 * (5.0 * a + 9.0 * vvv).sin();
        let q = v(
            interp(vvv, &vv, &rx) * fold * a.sin(),
            interp(vvv, &vv, &yy) - interp(vvv, &vv, &ry) * fold * a.cos(),
            interp(vvv, &vv, &zz),
        );
        let lean = (-q[2] - 3.0).max(0.0); // below the belt it hangs plumb instead of along the leaning trunk
        tt.p(q) + v(0.0, 0.12 * w - 0.3 * lean, 0.0)
    };
    let keep = |u: f64, vvv: f64| {
        let a = 2.0 * PI * u;
        let hem = 0.92 + 0.045 * (5.0 * a + 1.0).sin() + 0.05 * (11.0 * a + 2.0).sin()
            - 0.16 * (-((u - 0.12) / 0.045).powi(2)).exp()
            - 0.13 * (-((u - 0.66) / 0.03).powi(2)).exp();
        let d = (u - 0.93).abs().min(1.0 - (u - 0.93).abs());
        let r = (d / 0.082).hypot((vvv - 0.47) / 0.135);
        vvv < hem && r > 1.0 + 0.16 * (7.0 * (vvv - 0.47).atan2((u - 0.93) * 2.0)).sin()
    };
    f.add(Cloth::torn(shirt, cfg.pick(0.38, 0.58), (19.0, 14.0), rings(cfg, 17.5, 13.5), keep), 0.05);
    // belt with a buckle, and the seax in its sheath across the front
    let bb = Local { c: tt.p(v(0.0, 0.45, -3.55)), r: rot(12.0, 0.0, 4.0), s: 1.0 };
    let ring =
        linspace(0.0, 2.0 * PI, 37).map(|a| bb.p(v(2.72 * a.sin(), -2.2 * a.cos(), 0.06 * (3.0 * a).sin()))).collect::<Vec<_>>();
    f.add(limb(&ring, &vec![cfg.pick(0.42, 0.5); 37], 2), 0.05);
    f.add(Ring(bb.p(v(0.2, -2.45, 0.0)), v(0.05, -1.0, 0.2).unit(), 0.52, cfg.pick(0.27, 0.42)), 0.03);
    f.add(
        limb(
            &[bb.p(v(0.6, -2.6, -0.1)), bb.p(v(1.0, -2.85, -1.2)), bb.p(v(0.9, -3.0, -2.5))],
            &[0.36, 0.38, cfg.pick(0.34, 0.5)],
            4,
        ),
        0.05,
    );
    let (a, b) = (bb.p(v(-3.1, -1.2, -0.75)), bb.p(v(-3.0, 2.6, -1.7)));
    f.add(limb(&[a, a * 0.5 + b * 0.5 + v(-0.1, 0.0, -0.1), b], &[0.6, 0.56, 0.42], 6), 0.06);
    let d = (a - b).unit();
    f.add(Cone(a, a + d * 0.4, 0.68, 0.68), 0.03);
    f.add(limb(&[a + d * 0.4, a + d * 2.0, a + d * 2.6], &[0.42, 0.45, 0.6], 4), 0.04);
    for t in [0.25, 0.7] {
        f.add(Ring(a + (b - a) * t, d.unit(), 0.55, cfg.pick(0.24, 0.32)), 0.04);
    }
}

/// Shrunken leg in torn breeches, bound from the knee down, in a rotted shoe with the toes through it.
fn leg(cfg: &Cfg, f: &mut Field, s: f64, hip: V3, kn: V3, an: V3, yaw: f64, top: f64) {
    f.add(
        robed::folded(
            &[hip, hip * 0.5 + kn * 0.5, kn, kn + (an - kn) * 0.2],
            &[1.5, 1.45, 1.3, 1.0],
            &[0.05, 0.2, 0.22, 0.1],
            8,
            Folds { n: 8.0, twist: 0.9, seed: s + 3.0, soft: 0.0 },
        ),
        0.35,
    );
    f.add(Ellipsoid(kn + v(0.0, -0.35, 0.05), v(0.95, 0.9, 1.0), M3::ID), 0.2);
    let d = (an - kn).unit();
    f.add(limb(&[kn, kn * 0.6 + an * 0.4 + v(0.0, 0.3, 0.0), an], &[1.0, 1.02, 0.7], 6), 0.15);
    let ll = (an - kn).len();
    for (i, q) in arange(1.0, ll - 0.2, cfg.pick(0.66, 0.9)).collect::<Vec<_>>().into_iter().enumerate() {
        // leg bindings, each turn lapping the next
        let n = (d + v(0.16 * s * (-1.0_f64).powf(i as f64), 0.12, 0.0)).unit();
        let c = kn + d * q + v(0.0, 0.3 * (PI * q / ll).sin(), 0.0);
        f.add(Ring(c, n.unit(), 0.92 - 0.24 * (q / ll).powi(2), cfg.pick(0.3, 0.4)), 0.04);
    }
    let ff = Local { c: v(an[0], an[1], top), r: rot(0.0, 0.0, yaw), s: 1.0 };
    let h = an[2] - top;
    f.add(limb(&[an, ff.p(v(0.0, 0.25, h * 0.55)), ff.p(v(0.0, 0.45, 0.6))], &[0.75, 0.8, 0.72], 4), 0.15);
    f.add(limb(&[ff.p(v(0.0, 0.4, 0.55)), ff.p(v(0.0, -0.8, 0.75)), ff.p(v(0.0, -1.8, 0.55))], &[0.72, 0.82, 0.72], 4), 0.2);
    f.add(ff.cuboid(v(0.0, -0.75, 0.2), v(0.95, 1.85, 0.32), 0.22, M3::ID), 0.15); // sole
    f.add(Ring(ff.p(v(0.0, 0.05, h * 0.72)), (ff.r * v(0.0, -0.35, 1.0)).unit(), 0.82, cfg.pick(0.3, 0.4)), 0.06);
    for i in 0..cfg.choose(4, 3) {
        let x = (i as f64 - cfg.pick(1.5, 1.0)) * cfg.pick(0.46, 0.62);
        let pp =
            vec![ff.p(v(x * 0.9, -1.7, 0.68)), ff.p(v(x * 1.05, -2.5, 0.78)), ff.p(v(x * 1.1, -3.05 + 0.15 * x.abs(), 0.35))];
        f.add(limb(&pp, &[cfg.pick(0.33, 0.48), cfg.pick(0.33, 0.52), cfg.pick(0.31, 0.52)], 4), 0.04);
    }
}

/// Withered arm: a torn mail sleeve, then skin dried onto the two bones of the forearm.
fn arm(cfg: &Cfg, f: &mut Field, s: f64, sh: V3, el: V3, hd: V3) {
    let (d1, d2) = ((el - sh).unit(), (hd - el).unit());
    f.add(limb(&[sh, sh * 0.5 + el * 0.5, el], &[1.2, 0.95, 0.72], 6), 0.4);
    f.add(Sphere(el, 0.78), 0.15);
    let n = d2.cross(d1).unit();
    let wr = hd - d2 * 1.1;
    for q in [-1.0, 1.0] {
        f.add(limb(&[el + n * 0.3 * q, el * 0.55 + wr * 0.45 + n * 0.42 * q, wr + n * 0.26 * q], &[0.55, 0.47, 0.42], 5), 0.06);
    }
    f.add(limb(&[el - d1 * 0.1, el * 0.7 + wr * 0.3 + n.cross(d2) * 0.35, wr], &[0.6, 0.55, 0.4], 6), 0.12);
    f.add(limb(&[wr, hd], &[0.55, 0.6], 3), 0.1);
    let u1 = d1.cross(v(0.1, 0.2, 1.0)).unit();
    let u2 = d1.cross(u1);
    let ll = (el - sh).len();
    let sleeve = |u: f64, vv: f64| {
        let a = 2.0 * PI * u;
        let r = 1.5 - 0.05 * vv + 0.1 * (4.0 * a).sin() * vv;
        sh + d1 * (vv * 0.8 * ll - 0.3) + (u1 * a.cos() + u2 * a.sin()) * r
    };
    f.add(
        Cloth::torn(sleeve, cfg.pick(0.38, 0.58), (9.5, 0.8 * ll), rings(cfg, 9.4, 0.8 * ll), |u: f64, vv: f64| {
            vv < 0.86 + 0.13 * (6.0 * PI * u + s).sin()
        }),
        0.12,
    );
    f.add(limb(&[sh, sh + d1 * 0.62 * ll], &[1.42, 1.3], 3), 0.05);
}

/// Twisted arm ring on the raised forearm.
fn spiral_ring(cfg: &Cfg, f: &mut Field, el: V3, hd: V3) {
    let d = (hd - el).unit();
    let c = el + (hd - el) * 0.36;
    for q in [-0.28, 0.28] {
        f.add(Ring(c + d * q, (d + v(0.12, 0.0, 0.0)).unit(), 0.86, cfg.pick(0.32, 0.46)), 0.04);
    }
}

fn head(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let ll = *HEAD;
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.15, 0.45), v(1.7, 1.95, 1.7), M3::ID), 0.3),
        add(ll.ell(v(0.0, -1.05, -0.45), v(1.12, 0.95, 0.95), M3::ID), 0.2),
    ];
    for s in [-1.0, 1.0] {
        // cheekbone
        ops.push(add(
            limb(
                &[v(s * 1.5, 0.1, -0.35), v(s * 1.28, -1.0, -0.42), v(s * 0.85, -1.75, -0.62)]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &[0.34, 0.36, 0.3],
                6,
            ),
            0.12,
        ));
        // jaw
        ops.push(add(
            limb(
                &[v(s * 1.4, 0.3, -0.7), v(s * 1.35, -0.1, -2.1), v(s * 1.0, -1.3, -3.35), v(0.0, -1.9, -3.65)]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &[0.45, 0.48, 0.45, 0.46],
                6,
            ),
            0.1,
        ));
        // dried cheek
        ops.push(add(
            limb(
                &[v(s * 1.3, -0.65, -0.6), v(s * 1.18, -0.75, -1.7), v(s * 1.05, -1.1, -3.05)]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.32, 0.5); 3],
                4,
            ),
            0.06,
        ));
    }
    ops.push(add(ll.ell(v(0.0, -1.2, -1.15), v(1.0, 0.78, 0.45), M3::ID), 0.1)); // upper jaw
    ops.push(sub(ll.ell(v(0.0, -1.7, -2.25), v(0.98, 1.3, cfg.pick(0.92, 0.8)), M3::ID), 0.08)); // the roar
    // tongue
    ops.push(add(
        limb(
            &[v(0.0, -0.4, -2.7), v(0.0, -1.1, -2.75), v(0.0, -1.65, -2.6)].into_iter().map(|q| ll.p(q)).collect::<Vec<_>>(),
            &[0.4, 0.42, cfg.pick(0.32, 0.5)],
            4,
        ),
        0.05,
    ));
    let n = cfg.choose(7, 4);
    for i in 0..n {
        let a = -0.95 + 1.9 * i as f64 / (n as f64 - 1.0);
        let (x, y) = (0.88 * a.sin(), -1.05 - 0.85 * a.cos());
        let w = cfg.pick(0.21, 0.32);
        ops.push(add(
            ll.ell(v(x, y, -1.42), v(w, w, cfg.pick(0.38, 0.42) + (if [1, n - 2].contains(&i) { 0.12 } else { 0.0 })), M3::ID),
            0.02,
        ));
        ops.push(add(ll.ell(v(x * 0.95, y - 0.08, -3.12), v(w, w, 0.36), M3::ID), 0.02));
    }
    for s in [-1.0, 1.0] {
        ops.push(sub(ll.ell(v(s * 0.76, -1.8, 0.02), v(0.52, 1.05, 0.48), M3::ID), 0.06));
    }
    f.apply_ops(&ops);
    // spectacle helm: riveted bowl, brow band, eye rings and nasal
    let hh = ll;
    let bowl = move |p: V3| {
        let s = hh.s;
        let (x, y, z) = (p[0] / s, p[1] / s, p[2] / s);
        let k0 = ((x / 2.08).powi(2) + ((y - 0.12) / 2.3).powi(2) + ((z - 0.5) / 2.1).powi(2)).sqrt();
        smax((k0 - 1.0) * 2.05, 0.55 - z, 0.1) * s
    };
    f.add(oriented(hh.c, hh.r, bowl, 3.2), 0.02);
    f.add(
        limb(
            &linspace(0.0, 2.0 * PI, 33).map(|a| hh.p(v(2.1 * a.sin(), 0.12 - 2.3 * a.cos(), 0.78))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.33, 0.44); 33],
            2,
        ),
        0.04,
    );
    let arc = linspace(-1.45, 1.45, 11).collect::<Vec<_>>();
    f.add(
        limb(
            &arc.iter().copied().map(|a| hh.p(v(0.0, 0.12 - 2.3 * a.sin(), 0.5 + 2.12 * a.cos()))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.3, 0.4); 11],
            2,
        ),
        0.05,
    );
    f.add(
        limb(
            &arc.iter().copied().map(|a| hh.p(v(2.08 * a.sin(), 0.12, 0.5 + 2.1 * a.cos()))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.3, 0.4); 11],
            2,
        ),
        0.05,
    );
    f.add(
        limb(
            &[hh.p(v(0.0, 0.12, 2.5)), hh.p(v(0.0, 0.18, 3.0)), hh.p(v(0.0, 0.25, 3.45))],
            &[0.55, 0.42, cfg.pick(0.3, 0.46)],
            3,
        ),
        0.08,
    );
    if !cfg.fdm {
        for i in 0..16 {
            // rivets
            let a = 2.0 * PI * (i as f64 + 0.5) / 16.0;
            f.add(Sphere(hh.p(v(2.36 * a.sin(), 0.12 - 2.58 * a.cos(), 0.8)), 0.2), 0.03);
        }
    }
    for s in [-1.0, 1.0] {
        let ring = linspace(0.0, 2.0 * PI, 21)
            .map(|a| {
                hh.p(v(
                    s * 0.8 + 0.74 * a.cos(),
                    -2.02 + 0.42 * (s * (s * 0.8 + 0.74 * a.cos()) - 0.6).max(0.0),
                    0.03 + 0.62 * a.sin() + 0.2 * a.cos() * s,
                ))
            })
            .collect::<Vec<_>>();
        f.add(limb(&ring, &vec![cfg.pick(0.3, 0.46); 21], 2), 0.04);
        f.add(
            limb(
                &[hh.p(v(s * 0.12, -2.5, 0.35)), hh.p(v(s * 0.85, -2.4, 0.72)), hh.p(v(s * 1.7, -1.6, 1.05))],
                &vec![cfg.pick(0.36, 0.46); 3],
                4,
            ),
            0.05,
        );
    }
    f.add(
        limb(
            &[hh.p(v(0.0, -2.35, 0.8)), hh.p(v(0.0, -2.4, 0.1)), hh.p(v(0.0, -2.4, -0.75))],
            &[0.36, cfg.pick(0.32, 0.44), cfg.pick(0.36, 0.46)],
            4,
        ),
        0.05,
    );
    // hair: matted locks from under the bowl, thrown back and to its left
    for (row, m) in [cfg.choose(13, 8), cfg.choose(11, 7)].into_iter().enumerate() {
        for i in 0..m {
            let a = 0.95 + (2.0 * PI - 1.9) * i as f64 / (m as f64 - 1.0); // 0 = the face
            let o = v(a.sin(), -a.cos(), 0.0);
            let p0 = v(1.75 * o[0], 0.15 + 1.95 * o[1], 0.55 - 0.75 * row as f64);
            let l1 = rng.uniform(3.0, 4.6) * (if o[1].abs() < 0.5 && o[1] < 0.3 { 0.75 } else { 1.0 });
            let w = rng.uniform(-0.35, 0.35);
            let pp = vec![
                p0,
                p0 + o * 0.6 + v(w, 0.25, -l1 * 0.35),
                p0 + o * 0.7 + v(0.3 - w, 0.9, -l1 * 0.7),
                p0 + o * 0.9 + v(0.8 + w, 1.7, -l1),
            ];
            f.add(
                limb(
                    &pp.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(),
                    &[0.42, cfg.pick(0.47, 0.58), cfg.pick(0.42, 0.55), cfg.pick(0.32, 0.55)],
                    5,
                ),
                0.05,
            );
        }
    }
    // moustache and beard
    for s in [-1.0, 1.0] {
        for i in 0..cfg.choose(2, 1) {
            let pp = vec![
                v(s * 0.3, -1.95, -1.0),
                v(s * (1.1 + 0.1 * i as f64), -1.8, -1.15 - 0.1 * i as f64),
                v(s * (1.5 + 0.12 * i as f64), -1.45, -2.3),
                v(s * (1.6 + 0.2 * i as f64), -1.6, -3.9 + 0.7 * i as f64),
            ];
            f.add(
                limb(
                    &pp.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(),
                    &[cfg.pick(0.33, 0.5), cfg.pick(0.36, 0.55), cfg.pick(0.37, 0.58), cfg.pick(0.34, 0.56)],
                    5,
                ),
                0.05,
            );
        }
    }
    let m = cfg.choose(9, 5);
    for i in 0..m {
        // locks, alternately in front and behind
        let a = -1.45 + 2.9 * i as f64 / (m as f64 - 1.0);
        let (o, fr) = (v(a.sin(), -a.cos(), 0.0), (i % 2) as f64 * 0.5);
        let p0 = v(1.2 * o[0], -0.8 + 1.1 * o[1], -3.55);
        let l1 = 2.9 + 1.7 * a.cos() - 0.9 * fr + rng.uniform(-0.3, 0.3);
        let w = rng.uniform(-0.25, 0.25);
        let pp = vec![
            p0,
            p0 + o * (0.45 + fr * 0.6) + v(w, 0.0, -l1 * 0.35),
            p0 + o * (0.55 + fr * 0.5) + v(-w, 0.0, -l1 * 0.7),
            p0 + o * (0.35 + fr) + v(w, 0.0, -l1),
        ];
        f.add(
            limb(
                &pp.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(),
                &[0.44, cfg.pick(0.43, 0.58), cfg.pick(0.4, 0.58), cfg.pick(0.34, 0.56)],
                5,
            ),
            0.02,
        );
    }
    for s in [-1.0, 1.0] {
        // braids, each tied off with a bead
        let (p00, p1) = (ll.p(v(s * 0.6, -2.0, -3.8)), ll.p(v(s * 0.95, -2.3, -7.4)));
        let d = (p1 - p00).unit();
        let x = d.cross(v(0.0, 1.0, 0.0)).unit();
        let k = cfg.choose(8, 5);
        for i in 0..k {
            let t = i as f64 / (k as f64 - 1.0);
            let c = p00 + (p1 - p00) * t + x * 0.2 * (-1.0_f64).powf(i as f64);
            let r = cfg.pick(0.42, 0.52) * (1.0 - 0.2 * t);
            f.add(Ellipsoid(c, v(r, r, r * 1.35), rot(0.0, 28.0 * (-1.0_f64).powf(i as f64), 0.0)), 0.03);
        }
        f.add(Cone(p1 + d * 0.3, p1 + d * 0.75, cfg.pick(0.5, 0.6), cfg.pick(0.5, 0.6)), 0.03);
        f.add(limb(&[p1 + d * 0.7, p1 + d * 1.7], &[0.42, cfg.pick(0.3, 0.5)], 3), 0.04);
    }
}

/// Rotten cloak streaming off the back under a wolfskin collar, pinned at the right shoulder.
fn cloak(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let tt = *TORSO;
    let fn_ = |u: f64, vv: f64| {
        let a = (u - 0.5) * 2.0; // -1 at its right edge
        let x = a * (2.6 + 2.6 * vv) + 2.2 * vv * vv + 0.35 * (6.0 * vv + 2.0 * a).sin() * vv;
        let y = 2.35 - 0.9 * a * a * (1.0 - vv)
            + 4.2 * vv.powf(1.2)
            + (0.15 + 0.75 * vv) * (6.3 * a + 1.9 * (2.1 * a + 0.8).sin() + 1.8 * vv + 0.5).sin()
            + 0.3 * vv * (13.0 * a - 4.0 * vv).sin();
        let z = 21.6 - 0.7 * a * a - 14.6 * vv + 0.5 * (4.0 * a + 1.0).sin() * vv;
        v(x, y, z)
    };
    let keep = |u: f64, vv: f64| {
        let hem = 0.86 + 0.07 * (23.0 * u + 1.0).sin() + 0.07 * (41.0 * u).sin()
            - 0.25 * (-((u - 0.3) / 0.03).powi(2)).exp()
            - 0.2 * (-((u - 0.74) / 0.025).powi(2)).exp();
        let mut ok = vv < hem;
        for (a, b, r) in [(0.56, 0.6, 0.1), (0.2, 0.5, 0.085), (0.85, 0.42, 0.085)] {
            // moth holes
            ok &= (u - a).hypot((vv - b) * 1.7) > r * (1.0 + 0.25 * (5.0 * (vv - b).atan2(u - a)).sin());
        }
        ok
    };
    f.add(Cloth::torn(fn_, cfg.pick(0.4, 0.58), (14.0, 16.0), |_, _| 0.0, keep), 0.1);
    // collar: rows of pointed tufts over the shoulders
    for row in 0..cfg.choose(3, 2) {
        let m = cfg.choose(19, 11) - row;
        for i in 0..m {
            let a = (-128.0 + 256.0 * (i as f64 + 0.5 * (row % 2) as f64) / (m as f64 - 0.5)).to_radians();
            let o = v(a.sin(), a.cos(), 0.0);
            let r = 1.35 + 0.62 * row as f64;
            let p0 = tt.p(v(o[0] * r * 1.35, 0.35 + o[1] * r * 0.95, 3.6 - 0.42 * row as f64 - 0.1 * o[0].abs()));
            let u = tt.r * v(o[0], o[1] * 0.9, -0.6 - 0.25 * row as f64).unit();
            let u = (u + rng.normal3(0.0, 0.12)).unit();
            let ln = rng.uniform(1.6, 2.2);
            f.add(
                limb(
                    &[p0 - u * 0.2, p0 + u * ln * 0.55 + v(0.0, 0.0, 0.12), p0 + u * ln + v(0.0, 0.0, -0.35)],
                    &[0.5, cfg.pick(0.5, 0.6), cfg.pick(0.32, 0.55)],
                    4,
                ),
                0.06,
            );
        }
    }
    let c = tt.p(v(-1.95, -1.75, 2.1)); // ring brooch
    let n = (tt.r * v(-0.25, -1.0, 0.35)).unit();
    f.add(Sphere(c - n * 0.35, 0.7), 0.1);
    f.add(Ring(c, n.unit(), 0.68, cfg.pick(0.27, 0.42)), 0.02);
    let x = axes(n, v(0.0, 0.0, 1.0));
    f.add(limb(&[c + x * v(-0.9, -1.0, 0.2), c + x * v(0.8, 0.95, 0.2)], &vec![cfg.pick(0.27, 0.42); 2], 2), 0.02);
}

/// Bearded axe: ash haft with a knob, and a broad blade drawn down into the beard, nicked along the edge.
fn axe(cfg: &Cfg, f: &mut Field) {
    let r = cfg.r_haft(0.46);
    let (a, b) = (HAND_R - *AXE * 3.6, HAND_R + *AXE * 8.35);
    f.add(limb(&[a, HAND_R, b], &[r, r, r], 4), 0.03);
    f.add(Sphere(a, r + 0.18), 0.08);
    let e = (v(-0.45, -0.9, 0.0) - *AXE * v(-0.45, -0.9, 0.0).dot(*AXE)).unit(); // toward the edge
    let rr = M3([e, *AXE, e.cross(*AXE)]);
    let c = HAND_R + *AXE * 7.2;
    let mut vv = vec![[-0.6, 0.85], [0.9, 0.7], [2.6, 1.1], [4.3, 2.3]];
    vv.extend(
        [
            linspace(0.12, 0.88, 7).map(|t| [4.3 + 0.75 * (PI * t).sin(), 2.3 - 6.9 * t]).collect::<Vec<_>>(),
            vec![[4.1, -4.6], [3.0, -3.9], [2.3, -2.2], [1.7, -1.2], [0.9, -0.8], [-0.6, -0.9]],
        ]
        .concat(),
    );
    let vv = vv;
    let cfg = *cfg;
    let nick = [[5.2, 0.7], [5.15, -1.7]];
    let blade = move |at: V3| {
        let mut g = polygon([at[0], at[1]], &vv);
        for p in nick.iter() {
            g = smax(g, 0.42 - ((at[0] - p[0]).powi(2) + (at[1] - p[1]).powi(2)).sqrt(), 0.05);
        }
        let half = interp(at[0].clamp(0.0, 5.0), &[0.0, 1.2, 3.4, 5.0], &[0.85, 0.55, cfg.pick(0.48, 0.58), cfg.pick(0.3, 0.46)]);
        smax(g, (at[2].abs() - half) * 0.95, 0.08)
    };
    f.add(oriented(c, rr, blade, 6.8), 0.05);
    f.add(Cone(c - *AXE * 0.95, c + *AXE * 0.8, 0.74, 0.74), 0.08);
    f.add(Cuboid(c - e * 0.85, v(0.4, 0.75, 0.6), 0.1, rr), 0.08); // poll
    if !cfg.fdm {
        // knotwork: one interlaced line on either face
        for s in [-1.0, 1.0] {
            let pp = linspace(0.0, 1.0, 13)
                .map(|t| {
                    c + rr * v(1.5 + 2.1 * t, 0.15 + (0.45 + 0.3 * t) * (3.0 * PI * t).sin() - 0.5 * t, s * (0.62 - 0.12 * t))
                })
                .collect::<Vec<_>>();
            f.sub(limb(&pp, &vec![0.16; 13], 2), 0.03);
        }
    }
    for q in [-2.9, -2.4, -1.9] {
        // leather grip
        f.add(Ring(HAND_R + *AXE * q, AXE.unit(), r - 0.03, cfg.pick(0.22, 0.24)), 0.04);
    }
}

/// Round shield: seven planks, one split away at the rim, iron boss and rim, two arrows still in it.
fn shield(cfg: &Cfg, f: &mut Field) {
    let rr = axes(*SHIELD_N, v(0.0, 0.0, 1.0)) * rot(0.0, 0.0, 14.0);
    let c = HAND_L + *SHIELD_N * 1.15;
    let r = 4.6;
    let t = cfg.pick(0.43, 0.6);
    let (at_grain, at_seam) = (cfg.pick(0.045, 0.0), cfg.pick(0.15, 0.12));
    let planks = move |p: V3| {
        let q = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let w = 1.42;
        let i = (p[0] / w).round_ties_even();
        let seam = (p[0] - (i - 0.5) * w).abs();
        let seam = seam.min((p[0] - (i + 0.5) * w).abs());
        let step = 0.06 * (12.9 * i).sin();
        let grain = at_grain * (9.0 * p[0] + 0.9 * (1.4 * p[1] + 3.0 * i).sin()).sin();
        let half = t + step + grain - at_seam * (-(seam / 0.13).powi(2)).exp();
        let g = smax(q - r, (p[2] + 0.02 * q * q).abs() - half, 0.06);
        // the broken plank, with a splintered end
        let gap = ((p[0] - 2.0 * w).abs() - 0.5 * w).max(2.0 + 0.55 * (modulo(p[0] * 1.9, 1.0) - 0.5).abs() * 2.0 - p[1]);
        smax(g, -gap, 0.05)
    };
    f.add(oriented(c, rr, planks, r + 0.6), 0.02);
    let ll = Local { c: c, r: rr, s: 1.0 };
    let (a0, a1) = (82.0_f64.to_radians(), 400.0_f64.to_radians()); // the rim is gone where the plank is
    let pp = linspace(a0, a1, 49).map(|a| ll.p(v(r * a.cos(), r * a.sin(), -0.02 * r * r))).collect::<Vec<_>>();
    f.add(limb(&pp, &vec![cfg.pick(0.42, 0.56); 49], 2), 0.03);
    f.add(disc(ll.p(v(0.0, 0.0, 0.35)), rr.0[2], 1.75, 0.3, 0.08), 0.03);
    f.add(ll.ell(v(0.0, 0.0, 0.5), v(1.25, 1.25, 1.15), M3::ID), 0.08);
    f.add(ll.cone(v(0.0, 0.0, 1.4), v(0.0, 0.0, 2.0), 0.45, cfg.pick(0.32, 0.48)), 0.12);
    for i in 0..6 {
        let a = 2.0 * PI * (i as f64 + 0.5) / 6.0;
        f.add(ll.sphere(v(1.5 * a.cos(), 1.5 * a.sin(), 0.66), cfg.pick(0.23, 0.32)), 0.03);
    }
    for i in 0..10 {
        // clamps of the rim
        let a = a0 + (a1 - a0) * (i as f64 + 0.5) / 10.0;
        f.add(
            ll.cuboid(
                v(4.25 * a.cos(), 4.25 * a.sin(), -0.36),
                v(0.62, 0.36, cfg.pick(0.52, 0.66)),
                0.1,
                rot(0.0, 0.0, a.to_degrees()),
            ),
            0.03,
        );
    }
    f.sub(ll.cone(v(-3.6, 1.6, 0.62), v(-1.6, 2.9, 0.62), 0.2, 0.26), 0.03); // axe cuts
    f.sub(ll.cone(v(1.2, -3.2, 0.5), v(3.1, -2.2, 0.5), 0.2, 0.24), 0.03);
    // arrows
    for ([x, y], vv, ln) in [([-2.0, -2.2], v(-0.3, -0.12, 1.0), 4.2), ([-0.6, 3.0], v(0.3, 0.2, 1.0), 2.2)] {
        let vv = vv.unit();
        let (a, b) = (ll.p(v(x, y, 0.0)), ll.p(v(x, y, 0.0) + vv * ln));
        f.add(Cone(a, b, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.08);
        if ln > 3.0 {
            // fletching
            let d = rr * vv;
            let qq = axes(d, v(0.0, 0.0, 1.0));
            for i in 0..3 {
                let g = (120.0 * i as f64 + 20.0).to_radians();
                let o = qq * v(g.cos(), g.sin(), 0.0);
                let mm = M3([o, d.cross(o), d]);
                f.add(Cuboid(b - d * 0.95 + o * 0.5, v(0.65, cfg.pick(0.34, 0.6), 0.95), 0.12, mm), 0.03);
            }
        }
    }
}

fn mound_z(xx: f64, yy: f64) -> f64 {
    let q = ((11.2 - ((xx * 1.0).powi(2) + (yy - 0.6).powi(2)).sqrt()) / 6.0).clamp(0.0, 1.0);
    // dug away in front
    3.9 * q * q * (3.0 - 2.0 * q) * (1.0 - 0.85 * (-((xx - 0.6) / 5.6).powi(4) - ((yy + 8.6) / 3.9).powi(4)).exp())
}

fn mound(rr: f64, seed: u64) -> impl Prim {
    let height = heightfield(Style::Earth, seed);
    let fn_ = move |p: V3| {
        let h = height(p[0], p[1]) + mound_z(p[0], p[1]);
        (p[2] - h * ((rr - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 0.9).clamp(0.0, 1.0).powf(0.7)) * 0.72
    };
    Func(fn_, v(-rr, -rr, -0.7), v(rr, rr, 5.2))
}

/// Runes cut into the face z of the frame L, along x.
fn runes(cfg: &Cfg, f: &mut Field, ll: &Local, text: &[&str], x0: f64, y0: f64, z: f64, sz: f64, step: f64) {
    if cfg.fdm {
        return;
    }
    for (i, ch) in text.iter().copied().enumerate() {
        let (ox, oy) = (x0 + i as f64 * step, y0);
        for [a, b, c, d] in rune(ch).iter().copied() {
            f.sub(ll.cone(v(ox + a * sz, oy + b * sz, z), v(ox + c * sz, oy + d * sz, z), 0.21, 0.21), 0.03);
        }
    }
}

fn runestone(cfg: &Cfg, f: &mut Field) {
    let (noise, fine) = (Noise3::new(1.6, 5), Noise3::new(0.6, 6));
    // local z faces the front, local y is up
    let ll = Local { c: v(-8.0, -3.0, 4.2), r: rot(-7.0, 5.0, -24.0) * rot(90.0, 0.0, 0.0), s: 1.0 };
    let fn_ = move |p: V3| {
        let w = interp(p[1].clamp(-4.0, 4.8), &[-4.0, 0.0, 2.5, 4.0, 4.8], &[2.1, 2.15, 1.9, 1.2, 0.35]);
        let n = 0.1 * noise.at(p) + 0.04 * fine.at(p);
        (smax(smax((p[0] + 0.08 * p[1]).abs() - w, (p[1] - 0.3).abs() - 4.5, 0.4), p[2].abs() - 0.85, 0.2) + n) * 0.85
    };
    f.add(oriented(ll.c, ll.r, fn_, 5.6), 0.08);
    // a serpent along the edge, its head coming down in the middle
    let pp = vec![[1.25, -2.9], [1.45, -0.6], [1.2, 1.7], [0.45, 3.2], [-0.7, 3.3], [-1.4, 1.9], [-1.5, -0.6], [-1.3, -2.9]];
    f.add(
        limb(&pp.iter().copied().map(|[x, y]| ll.p(v(x, y, 0.86))).collect::<Vec<_>>(), &vec![cfg.pick(0.32, 0.42); 8], 6),
        0.03,
    );
    let pp = vec![[0.7, 2.6], [-0.1, 2.0], [0.35, 1.1], [-0.25, 0.4]];
    f.add(
        limb(
            &pp.iter().copied().map(|[x, y]| ll.p(v(x, y, 0.88))).collect::<Vec<_>>(),
            &[cfg.pick(0.27, 0.4), cfg.pick(0.32, 0.42), cfg.pick(0.32, 0.42), cfg.pick(0.42, 0.5)],
            6,
        ),
        0.03,
    );
    for (i, ch) in ["f", "t", "u", "k"].iter().copied().enumerate() {
        runes(cfg, f, &ll, &[ch], -0.85 + 1.0 * (i % 2) as f64, -1.5 - 1.55 * (i / 2) as f64, 0.82, 1.2, 0.7);
    }
    f.add(stone(v(-7.2, -5.0, 0.5), v(1.1, 0.8, 0.7), 31, M3::ID, 9, 0.12), 0.06);
}

/// The thief: an arm and shoulder out from under the capstone, fingers dug in, the spade just beyond them.
fn robber(cfg: &Cfg, f: &mut Field) {
    let z = 0.7;
    let (sh, el, wr) = (v(1.9, -6.7, 1.5), v(-0.4, -8.6, 1.3), v(-2.5, -7.9, z + 0.35));
    f.add(
        robed::folded(
            &[sh, sh * 0.5 + el * 0.5, el, el * 0.4 + wr * 0.6],
            &[1.05, 1.0, 0.95, 0.9],
            &[0.04, 0.14, 0.16, 0.05],
            8,
            Folds { n: 6.0, twist: 0.6, seed: 2.0, soft: 0.0 },
        ),
        0.12,
    );
    let d = (wr - el).unit();
    f.add(Ring(el * 0.4 + wr * 0.6, d.unit(), 0.72, cfg.pick(0.3, 0.4)), 0.05);
    f.add(limb(&[el * 0.4 + wr * 0.6, wr], &[0.55, 0.52], 3), 0.05);
    let hd = wr + d * 0.75;
    f.add(Ellipsoid(hd, v(0.85, 0.72, 0.45), rot(0.0, 0.0, d[1].atan2(d[0]).to_degrees())), 0.12);
    let x = d.cross(v(0.0, 0.0, 1.0)).unit();
    for i in 0..cfg.choose(4, 3) {
        let o = (i as f64 - cfg.pick(1.5, 1.0)) * cfg.pick(0.44, 0.6);
        let pp = vec![
            hd + d * 0.4 + x * o,
            hd + d * 1.15 + x * o * 1.35 + v(0.0, 0.0, 0.35),
            hd + d * 1.75 + x * o * 1.5 + v(0.0, 0.0, -0.5),
        ];
        f.add(limb(&pp, &[cfg.pick(0.33, 0.48), cfg.pick(0.33, 0.5), cfg.pick(0.31, 0.5)], 4), 0.04);
    }
    f.add(
        limb(
            &[hd + x * 0.5, hd + x * 1.1 + d * 0.3 + v(0.0, 0.0, 0.1), hd + x * 1.3 + d * 0.8 + v(0.0, 0.0, -0.4)],
            &[0.36, 0.34, cfg.pick(0.3, 0.42)],
            4,
        ),
        0.05,
    );
    // face down beside the arm: the back of a hooded head
    f.add(Ellipsoid(v(3.0, -8.3, 1.25), v(1.2, 1.25, 1.1), rot(0.0, 0.0, 20.0)), 0.12);
    f.add(
        limb(&[v(1.9, -8.6, 0.9), v(2.4, -9.5, 1.2), v(3.5, -9.5, 1.2), v(4.1, -8.4, 0.9)], &vec![cfg.pick(0.4, 0.46); 4], 6),
        0.1,
    );
    // tail of the hood
    f.add(limb(&[v(3.0, -8.2, 2.2), v(3.6, -7.6, 2.4), v(4.6, -7.9, 1.5)], &[0.6, 0.5, cfg.pick(0.35, 0.5)], 6), 0.2);
    // spade: wooden, with an iron shoe
    let (a, b) = (v(-7.4, -7.2, 0.75), v(-2.2, -10.4, 0.75));
    let d = (b - a).unit();
    f.add(Cone(a + d * 0.2, b - d * 1.6, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.06);
    f.add(Cone(a + v(0.45, 0.75, 0.0), a - v(0.35, 0.55, 0.0), cfg.pick(0.42, 0.5), cfg.pick(0.42, 0.5)), 0.06);
    let rr = M3([d, v(0.0, 0.0, 1.0).cross(d), v(0.0, 0.0, 1.0)]);
    f.add(Cuboid(b - d * 0.4, v(1.35, 0.95, cfg.pick(0.36, 0.5)), 0.2, rr), 0.06);
    f.add(Cuboid(b + d * 0.45, v(0.5, 1.1, cfg.pick(0.5, 0.62)), 0.2, rr), 0.04);
}

/// Point of the ground over (x, y), raised by up.
fn on(f: &Field, x: f64, y: f64, up: f64) -> V3 {
    f.surface_point(v(x, y, -0.4), v(0.0, 0.0, 1.0), 8.0).unwrap_or(v(x, y, 0.4)) + v(0.0, 0.0, up)
}

/// Grave goods spilled down the side of the mound: coins, a gold-bound horn, a neck ring, a cup, an old skull.
fn hoard(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let c = on(f, 8.2, 1.6, -0.2);
    f.add(Ellipsoid(c, v(2.0, 2.3, 0.7), M3::ID), 0.3);
    let pts = (0..cfg.choose(18, 9))
        .map(|i| {
            [
                8.2 + 2.0 * (i as f64 / 17.0).sqrt() * (2.4 * i as f64).cos(),
                1.6 + 2.6 * (i as f64 / 17.0).sqrt() * (2.4 * i as f64).sin(),
            ]
        })
        .collect::<Vec<_>>();
    for [x, y] in pts.iter() {
        if x.hypot(*y) < 10.6 {
            let c = on(f, *x, *y, 0.08);
            f.add(
                disc(c, v(rng.uniform(-0.5, 0.6), rng.uniform(-0.5, 0.5), 1.0), cfg.pick(0.66, 0.8), cfg.pick(0.32, 0.5), 0.08),
                0.0,
            );
        }
    }
    let p = on(f, 8.0, 1.2, 0.35);
    f.add(Ring(p, v(0.45, -0.5, 0.8).unit(), 1.15, cfg.pick(0.36, 0.56)), 0.02);
    // drinking horn
    let q = on(f, 8.8, -3.0, 0.45);
    let pp = [v(-0.5, -1.6, 0.35), v(0.2, -0.5, 0.25), v(0.3, 0.8, 0.3), v(-0.3, 1.9, 0.75), v(-1.0, 2.5, 1.5)]
        .into_iter()
        .map(|vv| q + vv)
        .collect::<Vec<_>>();
    f.add(limb(&pp, &[1.0, 0.85, 0.66, 0.52, cfg.pick(0.4, 0.56)], 6), 0.06);
    let d = (pp[0] - pp[1]).unit();
    f.add(Ring(pp[0], d.unit(), 0.88, cfg.pick(0.27, 0.36)), 0.03);
    f.sub(Ellipsoid(pp[0] + d * 1.05, v(0.55, 0.55, 0.55), M3::ID), 0.05);
    f.add(Ring(pp[2], (pp[3] - pp[1]).unit(), 0.62, cfg.pick(0.24, 0.3)), 0.03);
    // skull of the last one
    let c = on(f, 5.6, 7.2, 0.75);
    let ll = Local { c: c, r: rot(-12.0, 14.0, 150.0), s: 0.95 };
    f.add(ll.ell(v(0.0, 0.2, 0.25), v(1.15, 1.4, 1.1), M3::ID), 0.06);
    f.add(ll.ell(v(0.0, -0.95, -0.4), v(0.72, 0.55, 0.6), M3::ID), 0.12);
    for s in [-1.0, 1.0] {
        f.sub(ll.sphere(v(s * 0.48, -1.2, 0.05), cfg.pick(0.33, 0.36)), 0.05);
        f.add(ll.ell(v(s * 0.85, -0.7, -0.35), v(0.3, 0.5, 0.26), M3::ID), 0.08);
    }
    f.sub(ll.sphere(v(0.0, -1.5, -0.35), 0.18), 0.04);
}

fn grass(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for [x, y] in [[-9.8, 2.4], [-8.0, 6.6], [1.4, 10.0], [8.9, 5.2], [7.7, -7.2], [-4.4, -5.7]] {
        let Some(p) = f.surface_point(v(x, y, -0.4), v(0.0, 0.0, 1.0), 8.0) else { continue };
        f.add(Ellipsoid(p, v(0.95, 0.95, 0.4), M3::ID), 0.25);
        let n = cfg.choose(7, 4);
        for i in 0..n {
            // stiff pointed blades fanning out of one clump
            let a = 2.0 * PI * i as f64 / (n as f64 - 1.0) + x;
            let q = if i == n - 1 { 0.0 } else { 1.0 };
            let o = v(a.cos(), a.sin(), 0.0) * q;
            let ln = rng.uniform(1.5, 2.1) + 0.5 * (1.0 - q);
            let pp = vec![p + o * 0.4 - v(0.0, 0.0, 0.2), p + o * 0.72 + v(0.0, 0.0, ln * 0.5), p + o * 1.25 + v(0.0, 0.0, ln)];
            f.add(limb(&pp, &[cfg.pick(0.52, 0.65), cfg.pick(0.45, 0.62), cfg.pick(0.33, 0.56)], 4), 0.12);
        }
    }
}

fn barrow(cfg: &Cfg, g: &mut Field, rng: &mut Rng, seed: u64, r_top: f64) {
    g.add(mound(r_top, seed), 0.0);
    // the pit, with kerb stones standing in its edge
    g.sub(Cone(PIT + v(0.0, 0.0, 4.4), PIT + v(0.2, 0.0, 7.5), 3.1, 4.3), 0.35);
    g.sub(Ellipsoid(PIT + v(0.0, 0.0, 3.6), v(3.2, 3.2, 2.2), M3::ID), 0.3);
    for (i, V3([a, w, h])) in
        [v(150.0_f64, 1.35_f64, 1.9_f64), v(103.0, 1.5, 2.3), v(55.0, 1.3, 2.0), v(8.0, 1.2, 1.7), v(196.0, 1.15, 1.5)]
            .into_iter()
            .enumerate()
    {
        let t = a.to_radians();
        let o = v(t.cos(), t.sin(), 0.0);
        g.add(
            stone(
                PIT + o * 3.9 + v(0.0, 0.0, 3.1),
                v(0.75, w, h),
                seed + 20 + i as u64,
                rot(0.0, 0.0, a) * rot(0.0, 9.0, 0.0),
                7,
                0.12,
            ),
            0.08,
        );
    }
    g.add(stone(SLAB.c, v(4.1, 3.1, 0.75), seed + 3, SLAB.r, 6, 0.07), 0.05);
    runes(cfg, g, &*SLAB, &["th", "r", "u", "t", "n", "k"], -3.0, -2.5, 0.72, 1.1, 1.05);
    runestone(cfg, g);
    robber(cfg, g);
    for (x, y, r) in [(-1.6, -4.6, 0.9), (7.6, -0.9, 0.8), (-9.6, 4.4, 0.9), (0.4, 9.0, 0.8)] {
        g.add(
            stone(
                v(x, y, mound_z(x, y) + 0.3),
                v(r, r * 0.8, r * 0.65),
                seed.strict_add_signed((40.0 + 7.0 * x) as i64),
                M3::ID,
                9,
                0.12,
            ),
            0.06,
        );
    }
    hoard(cfg, g, rng);
    grass(cfg, g, rng);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 873;
    let (rr, _, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 38.5), cfg.vox(0.098));
    let mut g = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 13.0), f.h);
    barrow(cfg, &mut g, &mut rng, seed, r_top);
    // the draugr
    torso(cfg, &mut f);
    leg(cfg, &mut f, 1.0, PELVIS + v(1.2, -0.2, -0.5), v(3.8, -4.7, 10.9), v(3.4, -3.2, 5.0), 8.0, 3.62);
    leg(cfg, &mut f, -1.0, PELVIS + v(-1.2, 0.1, -0.5), v(-3.1, 0.9, 7.8), v(-3.1, 4.5, 3.0), -14.0, 1.5);
    let (sh_r, el_r) = (TORSO.p(v(-2.75, 0.4, 2.0)), v(-6.9, 0.6, 22.2));
    let (sh_l, el_l) = (TORSO.p(v(2.75, 0.4, 2.0)), v(6.7, -0.4, 17.9));
    arm(cfg, &mut f, -1.0, sh_r, el_r, HAND_R);
    arm(cfg, &mut f, 1.0, sh_l, el_l, HAND_L);
    spiral_ring(cfg, &mut f, el_r, HAND_R);
    cloak(cfg, &mut f, &mut rng);
    head(cfg, &mut f, &mut rng);
    axe(cfg, &mut f);
    shield(cfg, &mut f);
    yokai::fist(cfg, &mut f, HAND_R, *AXE, v(-0.5, 0.6, 0.0), cfg.r_haft(0.46), 1.0);
    f.add(limb(&[HAND_L - v(0.0, 0.0, 1.6), HAND_L + v(0.0, 0.0, 1.6)], &[0.45, 0.45], 2), 0.03);
    f.add(limb(&[HAND_L + v(0.0, 0.0, 1.6), HAND_L + v(0.0, 0.0, 1.9) + *SHIELD_N * 1.0], &[0.45, 0.5], 2), 0.05);
    f.add(limb(&[HAND_L - v(0.0, 0.0, 1.6), HAND_L - v(0.0, 0.0, 1.9) + *SHIELD_N * 1.0], &[0.45, 0.5], 2), 0.05);
    yokai::fist(cfg, &mut f, HAND_L, v(0.0, 0.0, 1.0), -*SHIELD_N, 0.45, 1.0);
    yokai::merge(&mut f, &g, 0.08);
    let head_top = HEAD.p(v(0.0, 0.12, 2.6))[2];
    figure(yokai::finish(cfg, &mut f, 25.0, 0.0)?, &[("head_top", head_top)])
}
