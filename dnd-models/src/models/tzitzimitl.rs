//! Tzitzimitl, Medium, 25 mm base: a star demon of Aztec myth, crawling head first down the stone of an eclipsed sun.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, Pair, V3, linspace, modulo, rot, v};
use crate::kits::boned;
use crate::kits::common::arange;
use crate::kits::human::Pchip;
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::monster::num::Cubic;
use crate::kits::monster::num::arclen;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{Cloth, SKEW, axes, lay};
use crate::noise::Noise3;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const R_SUN: f64 = 10.3;
static SUN: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, 4.3, 11.9), r: rot(-6.0, 0.0, 0.0), s: 1.0 });
static PEL: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.2, 0.9, 18.9), r: rot(160.0, 0.0, 6.0), s: 1.0 });
static CH: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.1, -1.9, 12.9), r: rot(146.0, 0.0, -5.0), s: 1.0 });
static HD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.1, -7.3, 9.6), r: rot(-4.0, 9.0, 7.0), s: 1.12 });
static SH: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([CH.p(v(-3.3, 0.5, 2.3)), CH.p(v(3.3, 0.5, 2.3))]));
static EL: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([v(-8.4, -3.6, 9.4), v(8.3, -4.4, 12.2)]));
static WR: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([v(-5.6, -7.3, 5.6), v(6.4, -6.4, 8.0)]));
static HIP: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([PEL.p(v(-2.2, 0.0, -0.5)), PEL.p(v(2.2, 0.0, -0.5))]));
static KN: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([v(-6.6, -1.2, 23.4), v(8.3, -2.2, 20.2)]));
static AN: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([v(-7.9, 3.6, 19.6), v(9.0, 2.0, 14.6)]));
static ALTAR: LazyLock<Local> = LazyLock::new(|| Local { c: v(-5.6, -7.0, 0.0), r: rot(0.0, 0.0, -28.0), s: 1.0 });
/// Distance in the plane to the nearest of n discs on the circle r0.
fn eye(r: f64, a: f64, r0: f64, n: f64, off: f64, s: f64) -> [f64; 2] {
    let q = modulo(a - off + PI / n, 2.0 * PI / n) - PI / n;
    [((r * q.cos() - r0).powi(2) + (r * q.sin()).powi(2)).sqrt() - s, q]
}

/// Relief of height h where d < 0, with sloping sides.
fn step(d: f64, h: f64, w: f64) -> f64 {
    h * (0.5 - d / w).clamp(0.0, 1.0)
}

/// Relief of the front face: rim band, rays and star eyes, day signs, inner rings.
fn front(r: f64, a: f64) -> f64 {
    let h = step((r - 9.75).abs() - 0.5, 0.42, 0.32)
        + step((r - 7.0).abs() - 0.2, 0.34, 0.32)
        + step((r - 4.4).abs() - 0.2, 0.34, 0.32);
    let q = modulo(a + PI / 8.0, PI / 4.0) - PI / 8.0; // eight rays
    let w = ((9.35 - r) / 2.2).clamp(0.0, 1.0) * 1.3;
    let ray = ((r * q.sin()).abs() - w).max(7.0 - r);
    let h = h.max(step(ray, 0.45, 0.32) - step((ray + 0.5).abs() - 0.06, 0.24, 0.24));
    let [e, _] = eye(r, a, 8.3, 8.0, PI / 8.0, 0.78);
    let h = h.max(step(e, 0.42, 0.32) - step((e + 0.38).abs() - 0.06, 0.3, 0.22));
    let m = 20.0;
    let q = modulo(a, 2.0 * PI / m) - PI / m;
    let i = (modulo(a, 2.0 * PI) / (2.0 * PI / m)).floor() as usize;
    let (x, y) = (r * q.sin(), r - 5.7);
    let cell = (x.abs() - 0.68).max(y.abs() - 0.82);
    let k = i % 4;
    let sign = if k == 0 {
        ((x * x + y * y).sqrt() - 0.34).abs() - 0.1
    } else if k == 1 {
        (y - 0.32).abs().min((y + 0.32).abs()) - 0.1
    } else if k == 2 {
        (x.abs() - 0.45 * (0.6 - y)).abs() - 0.1
    } else {
        x.abs().min(y.abs()) - 0.1
    };
    h.max(step(cell, 0.38, 0.32) - step(sign.max(cell + 0.16), 0.26, 0.2))
}

/// Relief of the back: a rayed sun with the moon across it, stars round the edge.
fn back(r: f64, a: f64) -> f64 {
    let (xx, zz) = (r * a.cos(), r * a.sin());
    let h = step((r - 9.8).abs() - 0.45, 0.4, 0.32);
    let q = modulo(a + PI / 18.0, PI / 9.0) - PI / 18.0;
    let ray = ((r * q.sin()).abs() - ((8.9 - r) / 2.6).clamp(0.0, 1.0) * 0.95).max(6.2 - r);
    let h = h.max(step(ray, 0.42, 0.32).max(step(r - 6.3, 0.55, 0.32) - step((r - 5.6).abs() - 0.12, 0.25, 0.32)));
    let moon = ((xx - 1.7).powi(2) + (zz + 2.0).powi(2)).sqrt() - 5.3;
    let h = if moon < 0.35 { step(moon + 0.05, 0.95, 0.6) } else { h };
    let e = ((xx - 1.7).powi(2) + (zz + 2.0).powi(2)).sqrt();
    h - step((e - 4.4).abs() - 0.08, 0.24, 0.26)
}

fn sun_stone(cfg: &Cfg, f: &mut Field, seed: u64) {
    let ns = Noise3::new(1.5, seed);
    let ll = *SUN;
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = ll.inv(p);
        let (r, a) = ((x * x + z * z).sqrt(), z.atan2(x));
        let h = if y < 0.0 { front(r, a) } else { back(r, a) };
        let n = ns.at(p);
        let mut edge = r - R_SUN - 0.12 * n;
        // broken rim: two bites
        for (bx, bz, s) in [(7.9, 7.6, 1.9), (-10.1, -2.2, 1.5)] {
            edge = edge.max(s - ((x - bx).abs() * 0.8 + (z - bz).abs() * 0.55).max((z - bz).abs()) + 0.35 * n);
        }
        smax(edge * 0.8, (y.abs() - 1.05 - h - 0.05 * n) * 0.62, 0.16)
    };
    let m = R_SUN + 0.4;
    f.add(Func(fn_, ll.c - v(m, 3.2, m), ll.c + v(m, 3.2, m)), 0.0);
    // plinth in two steps
    f.add(Cuboid(v(0.0, 4.9, 0.8), v(8.9, 3.7, 0.95), 0.15, M3::ID), 0.05);
    f.add(Cuboid(v(0.0, 4.6, 2.2), v(7.3, 2.9, 0.75), 0.15, M3::ID), 0.05);
    for [y, o] in [[1.2, -1.0], [8.6, 1.0]] {
        for i in 0..6 {
            // stepped frets, front and back
            let x = -6.5 + 2.6 * i as f64;
            f.sub(Cuboid(v(x, y, 1.0), v(0.95, 0.26, 0.52), 0.05, M3::ID), 0.06);
            f.add(Cuboid(v(x - 0.35, y - o * 0.1, 0.72), v(0.5, 0.3, 0.3), 0.05, M3::ID), 0.06);
            if cfg.fdm {
                continue;
            }
            f.add(Cuboid(v(x + 0.2, y - o * 0.1, 0.98), v(0.42, 0.3, 0.5), 0.05, M3::ID), 0.06);
        }
    }
    for [y, o] in [[1.7, -1.0], [7.5, 1.0]] {
        for x in [-5.8, -3.5, -1.2, 1.2, 3.5, 5.8] {
            // discs of jade
            f.add(Ellipsoid(v(x, y, 2.3), v(0.52, 0.3, 0.52), M3::ID), 0.05);
            f.sub(Sphere(v(x, y + o * 0.42, 2.3), 0.27), 0.05);
        }
    }
    let crack = cfg.pick(0.16, 0.24);
    for pp in [
        vec![[7.4, 6.2], [6.3, 4.9], [6.6, 3.4], [5.0, 2.2], [4.9, 0.6]],
        vec![[-8.9, -2.3], [-7.4, -2.9], [-6.6, -4.3], [-4.8, -4.6], [-4.0, -6.0]],
        vec![[5.9, -2.6], [6.6, -4.4], [5.4, -5.6], [5.6, -7.4]],
    ] {
        f.sub(
            limb(
                &pp.iter().map(|&[x, z]| ll.p(v(x, -1.45, z))).collect::<Vec<_>>(),
                &[[vec![crack * 1.6], vec![crack; pp.len() - 2]].concat(), vec![crack * 0.5]].concat(),
                3,
            ),
            0.04,
        );
    }
}

/// Little skull at c looking along n, about 2.6 s wide.
fn small_skull(cfg: &Cfg, f: &mut Field, c: V3, n: V3, s: f64, up: V3) {
    let n = n.unit();
    let z = up - n * n.dot(up);
    let z = z.unit();
    let ll = Local { c: c, r: M3([(-n).cross(z), -n, z]), s: s };
    let mut o = Vec::new();
    o.push(add(ll.ell(v(0.0, 0.1, 0.35), v(1.3, 1.3, 1.2), M3::ID), 0.05));
    o.push(add(ll.ell(v(0.0, -0.55, -0.75), v(0.85, 0.75, 0.75), M3::ID), 0.2));
    for x in [-1.0, 1.0] {
        o.push(add(ll.ell(v(x * 0.85, -0.7, -0.2), v(0.4, 0.4, 0.3), M3::ID), 0.1));
        o.push(sub(ll.ell(v(x * 0.52, -1.25, 0.18), v(cfg.pick(0.36, 0.4), 0.6, 0.4), M3::ID), 0.04));
    }
    o.push(sub(ll.ell(v(0.0, -1.35, -0.38), v(0.16, 0.35, 0.24), M3::ID), 0.03));
    o.push(sub(ll.cuboid(v(0.0, -1.35, -0.92), v(0.7, 0.28, cfg.pick(0.09, 0.13)), 0.0, M3::ID), 0.03));
    if !cfg.fdm {
        for x in [-0.3, 0.0, 0.3] {
            o.push(sub(ll.cuboid(v(x, -1.4, -0.92), v(0.06, 0.22, 0.34), 0.0, M3::ID), 0.02));
        }
    }
    f.apply_ops(&o);
}

fn head(cfg: &Cfg, f: &mut Field) {
    let ll = *HD;
    let fr = |q: f64| (q * ll.s).max(cfg.pick(0.33, 0.44));
    let lb = |pp: &[V3], q: &[f64]| {
        limb(
            &pp.iter().copied().map(|vv| ll.p(vv)).collect::<Vec<_>>(),
            &q.iter().copied().map(|vv| fr(vv)).collect::<Vec<_>>(),
            5,
        )
    };
    let mut o = Vec::new();
    o.push(add(ll.ell(v(0.0, 0.4, 0.7), v(1.62, 1.9, 1.6), M3::ID), 0.1));
    o.push(add(ll.ell(v(0.0, -0.6, 0.35), v(1.3, 1.05, 1.15), M3::ID), 0.3));
    o.push(add(ll.ell(v(0.0, -1.05, -0.75), v(0.9, 0.8, 0.7), M3::ID), 0.25));
    for s in [-1.0, 1.0] {
        o.push(sub(ll.ell(v(s * 1.75, -0.65, 0.35), v(0.42, 0.65, 0.75), M3::ID), 0.2));
        // brow, pulled down in the middle
        o.push(add(ll.ell(v(s * 0.72, -1.25, 0.72), v(0.76, 0.44, 0.26), rot(0.0, s * 16.0, s * 20.0)), 0.14));
        o.push(add(
            lb(
                &[v(s * 0.75, -1.4, -0.42), v(s * 1.24, -1.05, -0.4), v(s * 1.54, -0.3, -0.25), v(s * 1.5, 0.5, -0.2)],
                &[0.27, 0.33, 0.27, 0.26],
            ),
            cfg.pick(0.1, 0.3),
        ));
        o.push(sub(ll.ell(v(s * 0.7, -1.5, 0.12), v(0.47, 0.7, 0.5), rot(0.0, -s * 14.0, 0.0)), 0.08));
        o.push(sub(
            ll.cone(v(s * 0.17, -1.95, -0.62), v(s * 0.02, cfg.pick(-1.35, -1.6), -0.15), cfg.pick(0.18, 0.2), 0.12),
            0.04,
        ));
    }
    f.apply_ops(&o);
    for s in [-1.0, 1.0] {
        // star eyes glaring out of the sockets
        f.add(ll.sphere(v(s * 0.68, -1.12, 0.1), 0.27), 0.02);
    }
    // the jaw dropped wide: a horseshoe hinged under the cheekbones
    let jt = Local { c: ll.p(v(0.0, 0.1, -0.6)), r: ll.r * rot(30.0, 0.0, 0.0), s: ll.s };
    let jb = |pp: &[V3], q: &[f64]| {
        limb(
            &pp.iter().copied().map(|vv| jt.p(vv)).collect::<Vec<_>>(),
            &q.iter().copied().map(|vv| fr(vv)).collect::<Vec<_>>(),
            6,
        )
    };
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        o.push(add(
            jb(
                &[v(s * 1.28, 0.0, 0.1), v(s * 1.24, -0.05, -1.2), v(s * 0.95, -1.0, -1.75), v(0.0, -1.75, -1.85)],
                &[0.34, 0.42, 0.42, 0.46],
            ),
            0.12,
        ));
    }
    o.push(add(jt.ell(v(0.0, -0.75, -1.8), v(0.85, 0.95, 0.36), M3::ID), 0.15)); // floor of the mouth
    let r = cfg.pick(0.25, 0.33);
    let n = cfg.choose(5, 3);
    for i in 0..n {
        let b = (i as f64 - (n as f64 - 1.0) / 2.0) * cfg.pick(0.4, 0.58);
        let y = 0.42 * b * b;
        o.push(add(ll.cone(v(b, -1.62 + y, -1.0), v(b, -1.66 + y, -1.62), r, r * 0.85), 0.02));
        o.push(add(jt.cone(v(b, -1.72 + y, -1.8), v(b, -1.74 + y, -1.2), r, r * 0.85), 0.02));
    }
    f.apply_ops(&o);
    f.add(ll.ell(v(0.0, -0.1, -1.5), v(0.8, 0.75, 1.0), M3::ID), 0.15); // throat
    // flint knife for a tongue, with an eye and teeth cut in it as in the codices
    let (a, b) = (ll.p(v(0.0, -0.6, -1.75)), ll.p(v(0.1, -2.9, -3.0)));
    f.add(FlatCone::new(a, b, 0.66, cfg.pick(0.24, 0.48), cfg.pick(0.74, 1.08), ll.r * v(1.0, 0.0, 0.0)), 0.05);
    // brow band of star eyes
    let pp = linspace(-2.1, 2.1, 17)
        .map(|w| {
            ll.p(v(w.sin(), -w.cos(), 0.0).unit().zip(v(1.66, 2.0, 0.0), |a, b| a * b) + v(0.0, 0.42, 1.18 + 0.12 * w.cos()))
        })
        .collect::<Vec<_>>();
    f.add(limb(&pp, &vec![cfg.pick(0.32, 0.45); 17], 2), 0.05);
    for w in cfg.choose(&[-1.35_f64, -0.68, 0.0, 0.68, 1.35][..], &[-1.2, 0.0, 1.2]).iter().copied() {
        let d = v(w.sin(), -w.cos(), 0.0);
        let c = ll.p(d.zip(v(1.78, 2.12, 0.0), |a, b| a * b) + v(0.0, 0.42, 1.38 + 0.12 * w.cos()));
        let n3 = (ll.r * d).unit();
        f.add(Ellipsoid(c, v(0.62, 0.62, 0.4), axes(n3, SKEW)), 0.03);
        f.sub(Ring(c + n3 * 0.42, n3.unit(), 0.36, 0.13), 0.04);
    }
    // dishevelled, curling hair standing off the crown and falling behind the jaws
    let n = cfg.choose(17, 11);
    for i in 0..n {
        let w = -2.55 + 5.1 * i as f64 / (n as f64 - 1.0); // from her right ear over the crown to the left
        let q = 0.1 + 0.25 * (i % 3) as f64;
        let a = ll.p(v(1.45 * (w * 0.62).sin(), 0.5 + q, 0.7 + 1.45 * (w * 0.62).cos()));
        let d = (ll.r * v((w * 0.72).sin(), 0.25 + 0.3 * (i % 2) as f64, (w * 0.72).cos())).unit();
        let l = 2.6 + 0.9 * (i as f64 * 2.4).sin() + 0.5 * w.abs() * 0.6;
        let side = if w > 0.0 { 1.0 } else { -1.0 };
        let t = (d.cross(v(0.0, -1.0, 0.0)) * -side).unit();
        let pp = vec![
            a,
            a + d * l * 0.45 + t * 0.25,
            a + d * l * 0.8 - v(0.0, 0.0, 0.25),
            a + d * l + t * 0.75 - v(0.0, 0.25, 0.7),
            a + d * l * 0.88 + t * 1.25 - v(0.0, 0.5, 0.95),
        ];
        let r = cfg.pick(0.5, 0.62);
        f.add(yokai::rod(cfg, &pp, &[r * 1.25, r * 1.1, r, r * 0.85, r * 0.6], 6), 0.08);
    }
}

/// Rib cage seen from behind: ribs springing from the spine round a recessed core, shoulder blades.
fn ribs_open(cfg: &Cfg, f: &mut Field) {
    let (ll, rad) = (*CH, v(2.95, 2.1, 3.4));
    f.add(ll.ell(v(0.0, -0.1, -0.1), rad.zip(v(0.78, 0.74, 0.86), |a, b| a * b), M3::ID), 0.05);
    let m = cfg.choose(8, 5);
    let r = cfg.pick(0.33, 0.5);
    for i in 0..m {
        let z = rad[2] * (0.78 - 1.55 * i as f64 / (m as f64 - 1.0));
        let w = (1.0 - (z / rad[2]).powi(2)).max(0.1).sqrt().max(0.66);
        for s in [-1.0, 1.0] {
            let mut pp = Vec::new();
            for t in linspace(0.0, 1.0, 9) {
                let a = PI * (1.0 - t) + 0.12 * t;
                pp.push(ll.p(v(s * rad[0] * w * a.sin(), -rad[1] * w * a.cos(), z + 0.45 - rad[2] * 0.36 * t.powf(0.8))));
            }
            f.add(limb(&pp, &vec![r; 9], 3), 0.05);
        }
    }
    for s in [-1.0, 1.0] {
        // shoulder blades with their spines
        let c = ll.p(v(s * 1.95, 1.85, 1.3));
        let mm = ll.r * rot(6.0, 0.0, -s * 24.0) * rot(0.0, -s * 14.0, 0.0);
        let bb = Local { c: c, r: mm, s: 1.0 };
        f.add(
            FlatCone::new(
                bb.p(v(0.0, 0.0, 0.75)),
                bb.p(v(-s * 0.1, 0.0, -1.5)),
                0.95,
                0.35,
                cfg.pick(0.62, 0.95),
                mm * v(1.0, 0.0, 0.0),
            ),
            0.06,
        );
        f.add(limb(&[bb.p(v(-s * 0.8, 0.3, 0.45)), bb.p(v(0.2 * s, 0.5, 0.75)), SH[s]], &[0.33, 0.38, 0.5], 4), 0.08);
        f.add(limb(&[SH[s], ll.p(v(s * 1.6, -1.1, 2.9)), ll.p(v(0.0, -1.7, 2.5))], &[0.4, 0.34, 0.36], 4), 0.06);
    }
}

fn spine(cfg: &Cfg, f: &mut Field) {
    let pp = vec![
        PEL.p(v(0.0, 0.9, 0.3)),
        PEL.p(v(0.0, 1.3, 2.0)),
        CH.p(v(0.0, 1.35, -3.0)),
        CH.p(v(0.0, 1.75, -0.6)),
        CH.p(v(0.0, 1.6, 1.6)),
        CH.p(v(0.0, 1.1, 3.4)),
        HD.p(v(0.0, 1.7, 0.2)),
    ];
    let crv = limb(&pp, &vec![cfg.pick(0.6, 0.72); 7], 8);
    f.add(crv, 0.08);
    f.add(limb(&[PEL.p(v(0.0, 0.3, 0.6)), CH.p(v(0.0, 0.2, -2.6))], &[1.0, 0.95], 4), 0.3); // dried gut under the ribs
    let s = arclen(&pp);
    let cc = Cubic::new(&s, &pp);
    let step = cfg.pick(0.92, 1.25);
    for q in arange(0.8, s[s.len() - 1] - 0.9, step).collect::<Vec<_>>() {
        let (p, t) = (cc.at(q), cc.slope(q).unit());
        let out = (v(0.0, -1.0, 0.15) - t * t.dot(v(0.0, -1.0, 0.15))).unit();
        let sd = out.cross(t);
        f.add(Ellipsoid(p, v(0.92, 0.7, 0.33), M3([sd, out, t])), 0.05);
        let neck = q > s[s.len() - 1] - 4.0; // shorter spines on the neck
        f.add(Cone(p, p + out * (if neck { 0.95 } else { 1.35 }) - t * 0.35, cfg.pick(0.38, 0.54), cfg.pick(0.36, 0.52)), 0.06);
    }
}

fn mask(cfg: &Cfg, f: &mut Field, c: V3, n: V3, s: f64, up: V3) {
    small_skull(cfg, f, c, n, s * cfg.pick(1.0, 1.1), up);
}

fn limbs(cfg: &Cfg, f: &mut Field) {
    let r = cfg.pick(0.5, 0.62);
    for s in [-1.0, 1.0] {
        boned::bone(cfg, f, SH[s], EL[s], r * 1.05, 0.04, 1.45);
        let d = (WR[s] - EL[s]).unit();
        let o = axes(d, SKEW).0[0];
        boned::bone(cfg, f, EL[s] + o * 0.32, WR[s] + o * 0.34, cfg.pick(0.36, 0.5), 0.04, 1.35);
        boned::bone(cfg, f, EL[s] - o * 0.32, WR[s] - o * 0.34, cfg.pick(0.36, 0.5), 0.04, 1.35);
        boned::bone(cfg, f, HIP[s], KN[s], r * 1.25, 0.04, 1.4);
        let d = (AN[s] - KN[s]).unit();
        let o = axes(d, SKEW).0[0];
        boned::bone(cfg, f, KN[s] + o * 0.3, AN[s] + o * 0.2, cfg.pick(0.52, 0.6), 0.04, 1.35);
        boned::bone(cfg, f, KN[s] - o * 0.62, AN[s] - o * 0.42, cfg.pick(0.34, 0.5), 0.04, 1.35);
        f.add(Sphere(HIP[s], 1.05), 0.15);
        let out = ((KN[s] - HIP[s]).unit() + (KN[s] - AN[s]).unit()).unit();
        mask(cfg, f, KN[s] + out * 0.35, (out + v(0.0, -1.3, 0.0)).unit(), 0.82, v(0.0, 0.0, 1.0));
        let out = ((EL[s] - SH[s]).unit() + (EL[s] - WR[s]).unit()).unit();
        mask(cfg, f, EL[s] + out * 0.3, (out + v(0.0, -1.2, 0.0)).unit(), 0.7, v(0.0, 0.0, 1.0));
    }
    let q = cfg.pick(0.37, 0.52);
    boned::hand(cfg, f, WR[-1.0], v(0.35, -0.55, -0.9).unit(), v(0.2, 0.75, -0.5), q, 1.3, 0.55, 0.92, -1.0);
    boned::hand(cfg, f, WR[1.0], v(0.02, -0.55, -0.8).unit(), v(-0.1, 0.6, -0.6), q, 1.55, 0.55, 1.08, 1.0);
    boned::hand(cfg, f, AN[-1.0], v(-0.15, 0.75, -0.42).unit(), v(0.0, -0.5, -0.9), q * 1.05, 1.3, 0.62, 0.95, 1.0);
    boned::hand(cfg, f, AN[1.0], v(0.05, 0.32, -1.0).unit(), v(0.0, 1.0, 0.1), q * 1.05, 1.4, 0.42, 1.0, -1.0);
}

/// Skull and crossbones in low relief at p.
fn motif(cfg: &Cfg, f: &mut Field, p: V3, n: V3, s: f64) {
    let n = n.unit();
    let sd = v(0.0, 0.0, 1.0).cross(n).unit();
    let up = n.cross(sd);
    small_skull(cfg, f, p + up * 0.85 * s - n * 0.35, n, 0.72 * s, up);
    for x in [-1.0, 1.0] {
        let d = (sd * x + up * 0.55).unit();
        let c = p - up * 0.75 * s + n * 0.04;
        boned::bone(cfg, f, c - d * 1.15 * s, c + d * 1.15 * s, 0.3, 0.04, cfg.pick(1.5, 1.0));
    }
}

fn skirt(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(PEL.ell(v(0.0, -0.1, -0.4), v(2.75, 2.1, 2.3), M3::ID), 0.2);
    f.add(limb(&[PEL.p(v(0.0, 0.0, -0.8)), v(0.2, 1.9, 21.3), v(0.3, 5.2, 22.0)], &[2.2, 1.7, 1.0], 6), 0.4);
    // path of the cloth: waist, over the hips, over the rim, down the back
    let qq = [
        v(0.0, -1.5, 17.5),
        v(0.0, -2.0, 19.2),
        v(0.0, -1.0, 21.4),
        v(0.0, 2.2, 22.8),
        v(0.0, 5.4, 22.9),
        v(0.0, 7.2, 21.4),
        v(0.0, 7.65, 18.0),
        v(0.0, 7.6, 14.0),
        v(0.0, 7.9, 9.0),
    ];
    let s = arclen(&qq);
    let s = s.iter().map(|q| q / s[s.len() - 1]).collect::<Vec<_>>();
    let (py, pz) = (Pchip::new(s.clone(), qq.map(|q| q[1]).to_vec()), Pchip::new(s, qq.map(|q| q[2]).to_vec()));
    let wd = Pchip::new(vec![0.0, 0.15, 0.35, 0.6, 1.0], vec![2.2, 2.6, 2.9, 4.1, 5.2]);
    let fn_ = |u: f64, vv: f64| {
        let x = (u - 0.5) * 2.0;
        let vv = vv * (1.0 - 0.025 * (5.2 * x + 0.6).sin().abs() - 0.05 * x * x);
        let (ny, nz) = (-pz.slope(vv), py.slope(vv));
        let m = (ny * ny + nz * nz).sqrt() + 1e-09;
        let (ny, nz) = (ny / m, nz / m);
        let amp = 0.3 + 0.2 * ((vv - 0.3) / 0.5).clamp(0.0, 1.0);
        let fold = -amp * (2.9 * PI * x + 0.5 * (3.0 * vv).sin()).sin().abs() + 0.25;
        let drop = 2.1 * (1.0 - vv / 0.42).clamp(0.0, 1.0) * x.abs().powf(2.4)
            + 0.55 * ((vv - 0.2) / 0.3).clamp(0.0, 1.0) * x.abs().powi(3);
        let off = fold - drop;
        v(0.2 + x * wd.at(vv), py.at(vv) + ny * off, pz.at(vv) + nz * off)
    };
    f.add(Cloth::new(fn_, cfg.pick(0.42, 0.58), 26.0), 0.12);
    // belt with a skull at the back
    let bb = *PEL;
    let pp = linspace(0.0, 2.0 * PI, 25).map(|w| bb.p(v(2.35 * w.sin(), 2.0 * w.cos() + 0.1, 1.15))).collect::<Vec<_>>();
    for k in [-0.32, 0.32] {
        f.add(limb(&pp.iter().copied().map(|p| p + bb.r.0[2] * k).collect::<Vec<_>>(), &vec![cfg.pick(0.4, 0.5); 25], 2), 0.05);
    }
    let c = bb.p(v(0.0, 2.35, 1.0));
    small_skull(cfg, f, c, v(0.0, -1.0, 0.1), cfg.pick(1.0, 1.1), v(0.0, 0.0, 1.0));
    if !cfg.fdm {
        // a border of beads down both edges and a panel in front
        for x in [-1.0, 1.0] {
            for vv in linspace(0.12, 0.93, 26) {
                let q = fn_(0.5 + 0.47 * x, vv);
                f.add(Sphere(q + v(x * 0.5, q[1] - 3.0, q[2] - 17.0).unit() * 0.3, 0.37), 0.04);
            }
        }
    }
    let p = f.surface_point(v(0.2, 1.0, 20.2), v(0.0, -1.0, 0.15), 6.0).ok_or("no skin where p belongs")?;
    motif(cfg, f, p + v(0.0, 0.1, 0.25), v(0.0, -1.0, 0.35), 0.95);
    // panels and shells on the back
    for [x, z] in [[-2.9, 14.4], [0.2, 14.9], [3.3, 14.4]] {
        if let Some(p) = f.surface_point(v(x, 7.3, z), v(0.0, 1.0, 0.0), 3.0) {
            motif(cfg, f, p - v(0.0, 0.1, 0.0), v(0.0, 1.0, 0.0), 0.92);
        }
    }
    let n = cfg.choose(9, 7);
    for i in 0..n {
        let x = 0.2 + (i as f64 / (n as f64 - 1.0) - 0.5) * 9.4;
        let z = 10.35 + 0.06 * (x - 0.2).powi(2);
        let Some(p) = f.surface_point(v(x, 7.3, z), v(0.0, 1.0, 0.0), 3.0) else { continue };
        f.add(Sphere(p + v(0.0, -0.05, 0.1), cfg.pick(0.4, 0.5)), 0.04);
        f.add(Ellipsoid(p + v(0.0, 0.0, -0.85), v(cfg.pick(0.42, 0.52), cfg.pick(0.42, 0.52), 0.85), M3::ID), 0.05);
        if !cfg.fdm {
            f.sub(Cone(p + v(0.0, 0.45, -0.4), p + v(0.0, 0.45, -1.35), 0.1, 0.1), 0.02);
        }
    }
    Ok(())
}

/// Heart: two lobes tapering along d, with the stumps of its vessels.
fn heart(f: &mut Field, c: V3, d: V3, s: f64) {
    let mm = axes(d, SKEW);
    let u = mm.0[0];
    let r = (0.5 * s).max(0.42);
    for x in [-1.0, 1.0] {
        f.add(Cone(c + u * x * 0.3 * s, c + d.unit() * 1.05 * s, r, (0.24 * s).max(0.32)), 0.1);
    }
    f.add(Cone(c, c - d.unit() * 0.75 * s, 0.34, 0.34), 0.06);
}

fn necklace(cfg: &Cfg, f: &mut Field) {
    let pp = vec![
        CH.p(v(2.3, 0.3, 3.3)),
        v(2.7, -5.0, 6.6),
        v(1.5, -5.7, 4.9),
        v(0.0, -5.9, 4.3),
        v(-1.5, -5.7, 4.9),
        v(-2.7, -5.0, 6.6),
        CH.p(v(-2.3, 0.3, 3.3)),
    ];
    f.add(yokai::rod(cfg, &pp, &vec![cfg.pick(0.36, 0.55); 7], 6), 0.05);
    heart(f, v(1.75, -5.8, 4.2), v(0.1, -0.1, -1.0), 1.05);
    heart(f, v(-1.75, -5.8, 4.2), v(-0.1, -0.1, -1.0), 1.05);
    // severed hand, fingers down
    let c = v(0.0, -6.0, 3.4);
    f.add(Ellipsoid(c, v(0.72, 0.42, 0.72), M3::ID), 0.1);
    for x in cfg.choose(&[-0.5, -0.17, 0.17, 0.5][..], &[-0.42, 0.42]).iter().copied() {
        f.add(
            Cone(c + v(x, 0.0, -0.4), c + v(x * 1.25, -0.1, -1.6 + x.abs() * 0.5), cfg.pick(0.27, 0.45), cfg.pick(0.25, 0.42)),
            0.03,
        );
    }
    f.add(Cone(c + v(0.55, 0.0, 0.0), c + v(1.1, -0.05, -0.55), cfg.pick(0.29, 0.45), cfg.pick(0.29, 0.45)), 0.05);
}

/// The altar of the new fire: fire board and drill, the ember going out under her claw.
fn altar(cfg: &Cfg, f: &mut Field) {
    let ll = *ALTAR;
    f.add(ll.cuboid(v(0.0, 0.0, 0.5), v(3.1, 2.4, 0.75), 0.12, M3::ID), 0.04);
    f.add(ll.cuboid(v(0.0, 0.0, 1.45), v(2.6, 1.9, 0.6), 0.12, M3::ID), 0.04);
    for x in [-1.6, 0.0, 1.6] {
        // discs along the front (the sign of jade)
        for y in [-1.95] {
            let c = ll.p(v(x, y, 1.4));
            let n = ll.r * v(0.0, -1.0, 0.0);
            f.add(Ellipsoid(c, v(0.5, 0.5, 0.26), axes(n, SKEW)), 0.03);
            f.sub(Sphere(c + n * 0.34, 0.24), 0.03);
        }
    }
    f.add(ll.cuboid(v(0.1, 0.0, 2.2), v(2.2, 0.62, 0.4), 0.1, rot(0.0, 0.0, 8.0)), 0.04); // fire board
    for x in [-1.6, -0.8] {
        f.sub(Sphere(ll.p(v(x, -0.2, 2.65)), 0.3), 0.04);
    }
    f.add(yokai::rod(cfg, &[ll.p(v(1.5, 0.1, 2.3)), ll.p(v(2.0, 0.5, 5.6))], &vec![cfg.pick(0.4, 0.55); 2], 3), 0.05); // drill
    f.add(ll.ell(v(2.02, 0.5, 5.6), v(0.55, 0.55, 0.4), M3::ID), 0.05);
    for (i, [x, y]) in [[0.6, -0.9], [-0.5, -1.0], [1.2, -1.1], [-1.3, 0.95], [0.4, 1.0]].into_iter().enumerate() {
        // tinder
        let w = i as f64 * 1.3;
        let d = v(w.cos(), w.sin(), 0.12) * 0.7;
        f.add(limb(&[ll.p(v(x, y, 2.2) - d), ll.p(v(x, y, 2.3) + d)], &vec![cfg.pick(0.33, 0.5); 2], 2), 0.05);
    }
}

fn floor(cfg: &Cfg, f: &mut Field) {
    // tipped bowl, hearts rolling out
    let c = v(2.6, -9.0, 1.0);
    let n = v(-0.75, -0.45, 0.42).unit();
    let mm = axes(n, SKEW);
    f.add(Ellipsoid(c, v(1.55, 1.55, 1.25), mm), 0.05);
    f.sub(
        Func(
            |p: V3| -((p[0] - c[0]) * n[0] + (p[1] - c[1]) * n[1] + (p[2] - c[2]) * n[2]) + 0.25,
            c - V3::splat(2.6),
            c + V3::splat(2.6),
        ),
        0.03,
    );
    f.sub(Ellipsoid(c + n * 0.35, v(1.0, 1.0, 0.85), mm), 0.05);
    f.add(Ring(c + n * 0.2, n.unit(), 1.36, cfg.pick(0.33, 0.5)), 0.04);
    for (x, y, w) in [(0.2_f64, -10.2_f64, 0.4_f64), (-1.0, -8.9, 2.4), (1.1, -8.6, 4.0)] {
        heart(f, lay(f, x, y, 0.4, 9.0), v(w.cos(), w.sin(), -0.1), 1.0);
    }
    // obsidian-edged club against the plinth
    let (a, b) = (v(5.4, -8.4, 0.7), v(8.6, -1.0, 1.9));
    let d = (b - a).unit();
    let s = d.cross(v(0.0, 0.0, 1.0)).unit();
    f.add(Cone(a, a + d * 2.6, cfg.pick(0.42, 0.55), cfg.pick(0.42, 0.55)), 0.05);
    f.add(Sphere(a, 0.62), 0.05);
    let mm = M3([s, d, s.cross(d)]);
    f.add(Cuboid(a + d * 5.0, v(0.85, 2.7, cfg.pick(0.42, 0.55)), 0.12, mm), 0.06);
    f.add(Cuboid(a + d * 5.0 - v(0.0, 0.0, 0.7), v(0.5, 2.3, 0.7), 0.1, mm), 0.1); // rests on rubble
    for i in 0..5 {
        for x in [-1.0, 1.0] {
            f.add(Cuboid(a + d * (3.0 + i as f64 * 1.0) + s * x * 0.95, v(0.42, 0.4, cfg.pick(0.3, 0.5)), 0.06, mm), 0.02);
        }
    }
    // chips fallen from the rim, a skull
    for [x, y, r, w] in [
        [10.0_f64, -2.7_f64, 0.8_f64, 1.0_f64],
        [9.4, -4.6, 0.6, 2.0],
        [3.9, -5.8, 0.7, 3.0],
        [-10.6, -1.2, 0.9, 4.0],
        [-9.6, 0.0, 0.6, 5.0],
        [-0.6, -2.6, 0.7, 6.0],
        [2.4, -3.2, 0.5, 7.0],
    ] {
        f.add(
            Cuboid(v(x, y, r * 0.45), v(r, r * 0.8, r * 0.7), 0.08, rot(18.0 * w.sin(), 14.0 * (w * 2.0).cos(), 50.0 * w)),
            0.05,
        );
    }
    small_skull(cfg, f, v(-1.5, -5.4, 1.0), v(-0.3, -1.0, 0.25), 1.0, v(0.25, 0.0, 1.0));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1507;
    let diam = 25.0;
    let rr = base_dims(25.0).0;
    let mut f = yokai::new_field(cfg, diam, 27.0, cfg.pick(0.085, 0.088));
    f.add(yokai::ground(rr, Style::Flagstone, seed, 0.0, 1.0), 0.0);
    sun_stone(cfg, &mut f, seed);
    altar(cfg, &mut f);
    floor(cfg, &mut f);
    skirt(cfg, &mut f)?;
    ribs_open(cfg, &mut f);
    spine(cfg, &mut f);
    limbs(cfg, &mut f);
    necklace(cfg, &mut f);
    head(cfg, &mut f);
    f.map(|_, d| d - cfg.pick(0.03, 0.085));
    let m = yokai::finish(cfg, &mut f, diam, 0.0)?;
    let top = m.bounding_box().map_or(0.0, |b| b.max()[2]) - base_dims(diam).1;
    figure(m, &[("top", top)])
}
