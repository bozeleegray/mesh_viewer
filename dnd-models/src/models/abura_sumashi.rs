//! Abura-sumashi, Small, 25 mm base: the oil-presser of the Kusazumi pass on Amakusa in Japanese folklore, said to be the
//! ghost of an oil thief. An old woman crossing the pass told her grandchild that a thing dangling an oil bottle used to come
//! out here. "It still does!" said a voice, and there it was.
use crate::bases::{Stones, base_dims, bevel_base};
use crate::geom::{M3, UP, V3, frame, interp, linspace, rot, v};
use crate::kits::edt::edt;
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::monster::yokai::{self, Cloth};
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const ROCK_TOP: f64 = 3.4;
const PELVIS: V3 = v(0.2, 2.2, 7.4);
const BELLY: V3 = v(0.1, 0.7, 8.9);
const CHEST: V3 = v(0.0, 0.2, 11.0);
const NECK: V3 = v(0.0, -0.7, 12.9);
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, -3.0, 15.2), r: rot(4.0, 8.0, -8.0), s: 1.0 });
const STAFF: [V3; 5] = [v(7.9, -5.2, 0.0), v(7.5, -4.6, 6.0), v(7.6, -4.7, 11.0), v(6.9, -4.2, 15.6), v(7.5, -4.4, 18.2)];
const CORD: V3 = v(-5.7, -7.3, 13.1);
const CAPE0: V3 = v(0.0, -0.1, 13.2);
const CAPE1: V3 = v(0.0, 2.7, 5.2);
/// Point of the raincoat at angle a (0 = back, positive toward its left) and t = 0 (neck) .. 1 (hem).
fn cape(a: f64, t: f64, out: f64) -> V3 {
    let r = 1.7 + 2.6 * t.max(0.0).sqrt() + 1.5 * t * t + out;
    CAPE0 + (CAPE1 - CAPE0) * t + v(a.sin(), a.cos(), 0.0) * r
}

fn straw(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    f.add(Cloth::new(move |u: f64, vv: f64| cape(-1.75 + 3.5 * u, 0.94 * vv, 0.0), cfg.pick(0.42, 0.55), 11.0), 0.1);
    let tiers = [
        (0.62, 1.12, cfg.choose(47, 25), 1.78),
        (0.4, 0.86, cfg.choose(41, 22), 1.8),
        (0.18, 0.62, cfg.choose(33, 18), 1.85),
        (-0.02, 0.36, cfg.choose(25, 13), 2.0),
    ];
    for (t0, t1, n, w) in tiers {
        for i in 0..n {
            let a = -w + 2.0 * w * (i as f64 + rng.uniform(-0.25, 0.25)) / (n as f64 - 1.0);
            let e = t1 + rng.uniform(-0.07, 0.07);
            let da = rng.uniform(-0.05, 0.05);
            let o = cfg.pick(0.3, 0.35) + rng.uniform(-0.06, 0.1);
            let pp = vec![
                cape(a, t0, 0.1),
                cape(a + 0.3 * da, t0 + 0.4 * (e - t0), o),
                cape(a + da, t0 + 0.8 * (e - t0), o + 0.22),
                cape(a + 1.4 * da, e, o + 0.3),
            ];
            f.add(limb(&pp, &[0.3, cfg.pick(0.36, 0.56), cfg.pick(0.37, 0.58), cfg.pick(0.27, 0.5)], 4), 0.03);
        }
    }
    // skirt of straw under the belly, hung from a rope
    let c = v(0.1, 0.8, 7.7);
    let n = cfg.choose(40, 22);
    for i in 0..n {
        let a = 2.0 * PI * i as f64 / n as f64 + rng.uniform(-0.05, 0.05);
        let o = v(a.sin(), -a.cos(), 0.0);
        let ln = rng.uniform(2.1, 2.9);
        let pp = vec![
            c + v(o[0] * 2.6, o[1] * 2.4, 0.0),
            c + o * 3.15 + v(0.0, 0.0, -0.5 * ln),
            c + o * 3.55 + v(0.15 * (5.0 * i as f64).sin(), 0.0, -ln),
        ];
        f.add(limb(&pp, &[0.4, cfg.pick(0.37, 0.56), cfg.pick(0.28, 0.5)], 4), 0.04);
    }
    f.add(Ellipsoid(c + v(0.0, 0.0, -0.8), v(2.7, 2.5, 1.5), M3::ID), 0.2);
    for s in [0.0, PI] {
        let ring = linspace(0.0, 2.0 * PI, 73)
            .map(|q| {
                c + v(
                    (2.85 + 0.14 * (9.0 * q + s).cos()) * q.sin(),
                    -(2.7 + 0.14 * (9.0 * q + s).cos()) * q.cos(),
                    0.1 + 0.24 * (9.0 * q + s).sin(),
                )
            })
            .collect::<Vec<_>>();
        f.add(limb(&ring, &vec![cfg.pick(0.33, 0.45); 73], 1), 0.03);
    }
}

fn collar(cfg: &Cfg, f: &mut Field) {
    // plaited collar: two ropes twisted round each other
    let (c, m) = (NECK + v(0.0, 0.45, 0.15), 40);
    let rr = rot(20.0, 0.0, 0.0);
    for ph in [0.0, PI] {
        let mut pp = Vec::new();
        for t in linspace(0.0, 2.0 * PI, m + 1) {
            let tw = 9.0 * t + ph;
            let o = v(t.sin(), -t.cos(), 0.0);
            let q = o * (2.55 + 0.3 * tw.cos()) + UP * 0.3 * tw.sin();
            pp.push(c + rr * v(q[0] * 1.05, q[1], q[2]));
        }
        f.add(limb(&pp, &vec![cfg.pick(0.4, 0.52); pp.len()], 2), 0.04);
    }
    // knot and two cord ends on the breast
    let k0 = c + rr * v(0.0, -2.75, -0.45);
    f.add(Ellipsoid(k0, v(0.75, 0.55, 0.55), M3::ID), 0.08);
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[k0, k0 + v(s * 0.6, -0.4, -0.9), k0 + v(s * 0.95, -0.35, -2.1)],
                &[vec![cfg.pick(0.35, 0.52); 2], vec![cfg.pick(0.45, 0.56)]].concat(),
                5,
            ),
            0.05,
        );
    }
}

/// Wide cotton sleeve to just past the elbow, pushed up in folds.
fn sleeve(cfg: &Cfg, f: &mut Field, sh: V3, el: V3, wr: V3) {
    let e = el + (wr - el) * 0.3;
    f.add(limb(&[sh, sh * 0.5 + el * 0.5, el, e], &[1.45, 1.5, 1.55, 1.75], 6), 0.3);
    let d = (wr - el).unit();
    f.sub(Cone(e + d * 1.0, e + d * 2.4, 1.15, 1.35), 0.1);
    f.add(Ring(e + d * 0.85, d.unit(), 1.32, cfg.pick(0.36, 0.5)), 0.15);
    for [t, tilt] in [[0.35, 0.25], [0.62, -0.3], [0.88, 0.2]] {
        // folds
        let c = sh + (el - sh) * t;
        f.add(Ring(c - UP * 0.15, ((el - sh).unit() + v(0.0, tilt, tilt)).unit(), 1.36, cfg.pick(0.26, 0.34)), 0.28);
    }
    let n = cfg.choose(11, 7);
    let x = (el - sh).cross(UP).unit();
    let y = (el - sh).unit().cross(x);
    for i in 0..n {
        // straw of the raincoat over the shoulder
        let a = 2.0 * PI * i as f64 / n as f64;
        let o = x * a.cos() + y * a.sin();
        f.add(
            limb(
                &[sh + o * 1.2, sh * 0.6 + el * 0.4 + o * 1.62, sh * 0.3 + el * 0.7 + o * 1.8],
                &[0.4, cfg.pick(0.4, 0.56), cfg.pick(0.31, 0.5)],
                4,
            ),
            0.05,
        );
    }
}

/// Broad foot in a straw sandal (waraji), three thick toes gripping its front edge.
fn foot(cfg: &Cfg, f: &mut Field, s: f64, an: V3, yaw: f64) {
    let ll = Local { c: an, r: rot(0.0, 0.0, yaw), s: 1.0 };
    let (m, weave) = (ll.r, cfg.pick(0.05, 0.0));
    let sole = move |p: V3| {
        let [a, b, c] = m.inv(p - an).0;
        let w = 1.35 - 0.05 * (b + 0.8);
        let g = ((a / w).powi(2) + ((b + 0.9) / 2.75).powi(2) + 1e-09).sqrt();
        let g = (g - 1.0) * 1.3 + weave * (b * 2.0 * PI / 0.62).sin();
        smax(g * 0.8, (c + 1.15).abs() - 0.42, 0.12)
    };
    f.add(Func(sole, an - V3::splat(4.2), an + V3::splat(4.2)), 0.03);
    f.add(ll.ell(v(0.0, -0.5, -0.35), v(1.1, 1.85, 0.75), rot(10.0, 0.0, 0.0)), 0.25);
    f.add(limb(&[an + UP * 0.6, ll.p(v(0.0, 0.3, -0.3))], &[0.95, 0.95], 6), 0.3);
    for i in 0..3 {
        let x = s * (-0.68 + 0.66 * i as f64);
        f.add(
            limb(
                &[
                    ll.p(v(x * 0.9, -1.6, -0.45)),
                    ll.p(v(x * 1.1, -2.6 + 0.2 * i as f64, -0.3)),
                    ll.p(v(x * 1.15, -3.45 + 0.3 * i as f64, -0.75)),
                ],
                &[0.55, 0.55 - 0.04 * i as f64, cfg.pick(0.5, 0.54) - 0.03 * i as f64],
                5,
            ),
            0.05,
        );
    }
    let r = cfg.pick(0.31, 0.5);
    for x in [-1.0, 1.0] {
        // thongs from between the toes round to the heel
        f.add(
            limb(&[ll.p(v(0.0, -1.9, 0.2)), ll.p(v(x * 0.75, -0.9, 0.25)), ll.p(v(x * 1.12, 0.2, -0.55))], &vec![r; 3], 5),
            0.05,
        );
    }
    f.add(Ring(an + UP * 0.45, v(0.0, 0.25, 1.0).unit(), 0.88, r), 0.05);
}

fn body(cfg: &Cfg, f: &mut Field) {
    f.add(Ellipsoid(PELVIS, v(2.7, 2.3, 1.9), M3::ID), 0.0);
    f.add(Ellipsoid(BELLY, v(2.9, 2.85, 2.5), rot(18.0, 0.0, 0.0)), 0.6);
    f.add(Ellipsoid(CHEST, v(2.9, 2.2, 2.2), rot(24.0, 0.0, 0.0)), 0.6);
    f.add(limb(&[CHEST + v(0.0, 0.3, 0.8), NECK, HEAD.p(v(0.0, 0.9, -1.2))], &[2.1, 1.9, 2.0], 6), 0.6);
    let legs = [
        (-1.0, PELVIS + v(-1.5, -0.2, -0.3), v(-3.7, -2.2, 6.9), v(-2.9, -0.9, ROCK_TOP + 1.65), -8.0),
        (1.0, PELVIS + v(1.5, 0.1, -0.3), v(4.3, 0.3, 6.6), v(3.7, 1.3, ROCK_TOP + 1.55), 26.0),
    ];
    for (s, hip, kn, an, yaw) in legs {
        f.add(limb(&[hip, hip * 0.5 + kn * 0.5, kn], &[1.7, 1.55, 1.2], 6), 0.5);
        f.add(limb(&[kn, kn * 0.5 + an * 0.5 + v(0.0, 0.35, 0.0), an], &[1.15, 1.2, 0.9], 6), 0.3);
        f.add(Sphere(kn + v(0.0, -0.35, 0.05), 1.05), 0.25);
        foot(cfg, f, s, an, yaw);
    }
    if let Some(q) = f.surface_point(BELLY, v(0.0, -1.0, 0.12), 5.0) {
        f.sub(Ellipsoid(q, v(0.32, 0.5, 0.42), M3::ID), 0.18); // navel
    }
    if !cfg.fdm {
        // creases over and under the belly
        for (z, w) in [(1.75, 1.5), (1.25, 1.9)] {
            let pp = [-0.55 * w / 1.9, 0.0, 0.55 * w / 1.9]
                .into_iter()
                .map(|a: f64| f.surface_point(BELLY + UP * z, v(a.sin(), -a.cos(), 0.0), 5.0))
                .collect::<Option<Vec<_>>>();
            if let Some(pp) = pp {
                f.sub(limb(&pp, &[0.1, 0.17, 0.1], 6), 0.15);
            }
        }
    }
}

/// Both arms; returns the right and the left wrist.
fn arms(cfg: &Cfg, f: &mut Field) -> [V3; 2] {
    let arms = [
        [CHEST + v(-2.6, -0.5, 0.5), v(-6.1, -2.3, 10.3), CORD + v(-0.35, 1.9, -0.2)],
        [CHEST + v(2.6, -0.2, 0.5), v(6.8, -0.4, 9.7), v(7.7, -2.6, 11.4)],
    ];
    for [sh, el, wr] in arms {
        f.add(limb(&[el, el * 0.5 + wr * 0.5, wr], &[1.05, 1.1, 0.85], 6), 0.0);
        sleeve(cfg, f, sh, el, wr);
    }
    arms.map(|a| a[2])
}

/// Returns the height of the crown.
fn head(cfg: &Cfg, f: &mut Field) -> Result<f64> {
    let kk = &*HEAD;
    let tube = |pp: &[V3], r: &[f64], k: f64| add(limb(&pp.iter().copied().map(|q| kk.p(q)).collect::<Vec<_>>(), &r, 6), k);
    // the potato: a tall lump, broader at the jaw, with knobs of growth
    let ops = vec![
        add(kk.ell(v(0.1, 0.4, 0.4), v(3.45, 3.1, 3.3), rot(0.0, 14.0, 0.0)), 0.0),
        add(kk.ell(v(0.0, -0.5, -1.4), v(3.35, 2.75, 2.1), M3::ID), 0.8),
        add(kk.ell(v(-1.1, 0.5, 3.0), v(2.0, 2.0, 1.7), M3::ID), 0.7),
        add(kk.ell(v(2.0, 1.5, 1.7), v(1.6, 1.6, 1.6), M3::ID), 0.6),
        add(kk.ell(v(-2.0, 1.9, 0.3), v(1.6, 1.5, 1.8), M3::ID), 0.6),
        add(kk.ell(v(0.7, 2.4, -0.4), v(1.9, 1.3, 1.6), M3::ID), 0.6),
    ];
    // dents with a lip above them, as on a potato; three have sprouted
    let dents = vec![
        (v(1.4, -1.0, 4.4), 0.0),
        (v(-2.6, 0.2, 3.4), 1.0),
        (v(0.9, 1.4, 3.6), 0.0),
        (v(3.8, 1.0, 1.8), 0.0),
        (v(2.6, 2.6, 1.6), 0.8),
        (v(-0.9, 3.4, 1.4), 0.7),
        (v(-2.7, 3.0, -0.6), 0.0),
        (v(0.9, 3.7, -1.2), 0.0),
        (v(-3.5, 1.4, 1.4), 0.0),
        (v(-0.5, -1.9, 3.0), 0.0),
    ];
    f.apply_ops(&ops);
    let mut ops = Vec::new();
    for (q, sprout) in dents.iter().copied() {
        let d = kk.r * q.unit();
        let Some(p) = f.surface_point(kk.p(v(0.0, 0.3, 0.3)), d, 6.0) else { continue };
        let (u, vv, w) = frame(d, UP);
        let tilt = 0.9 * (7.0 * q[0] + 3.0 * q[1]).sin(); // every dent lies at its own angle
        let (u, vv) = (u * tilt.cos() + vv * tilt.sin(), vv * tilt.cos() - u * tilt.sin());
        let mm = M3([u, vv, w]);
        ops.push(sub(Ellipsoid(p + w * 0.1, v(0.5, 0.42, 0.36), mm), 0.35));
        if sprout != 0.0 {
            // a fat curled shoot with two leaves opening
            let tip = p + w * 0.85 * sprout + u * 0.3;
            ops.push(add(
                limb(
                    &[p - w * 0.3, p + w * 0.42 * sprout - u * 0.12, tip],
                    &[cfg.pick(0.58, 0.65), cfg.pick(0.46, 0.55), cfg.pick(0.42, 0.5)],
                    6,
                ),
                0.1,
            ));
            for e in [-1.0, 1.0] {
                let d = (u * e + w * 0.55).unit();
                let nr = (w - d * w.dot(d)).unit();
                ops.push(add(Ellipsoid(tip + d * 0.62, v(0.78, 0.46, cfg.pick(0.31, 0.46)), M3([d, nr.cross(d), nr])), 0.06));
            }
        }
    }
    if !cfg.fdm {
        // warty skin over the crown and the nape
        let mut rng = Rng::new(12);
        for _ in 0..46 {
            let d = (rng.normal3(0.0, 1.0) + v(0.0, 0.5, 0.5)).unit();
            if d[1] < 0.05 && d[2] < 0.72 {
                continue;
            }
            if let Some(p) = f.surface_point(kk.p(v(0.0, 0.3, 0.3)), kk.r * d, 6.0) {
                let r = rng.uniform(0.14, 0.3);
                ops.push(if rng.unit() < 0.6 {
                    sub(Sphere(p + kk.r * d * r * 0.5, r), 0.12)
                } else {
                    add(Sphere(p - kk.r * d * r * 0.4, r + 0.06), 0.15)
                });
            }
        }
    }
    // eyes: the left one pops, the right one squints
    for s in [-1.0, 1.0] {
        let big = s > 0.0;
        let e = v(s * 1.35, -2.55, 0.55 + (if big { 0.12 } else { 0.0 }));
        let r = if big { 0.98 } else { 0.82 };
        ops.push(sub(kk.ell(e + v(0.0, -0.55, 0.0), v(1.2, 0.8, if big { 1.05 } else { 0.8 }), M3::ID), 0.2));
        ops.push(add(kk.sphere(e, r), 0.03));
        ops.push(sub(kk.sphere(e + v(0.05, -r - 0.03, -0.12), cfg.pick(0.32, 0.36)), 0.03));
        let [up, lo] = if big { [0.92, 0.88] } else { [0.42, 0.42] }; // lids
        let (a, b) = (cfg.pick(0.3, 0.42), cfg.pick(0.36, 0.46));
        ops.push(tube(
            &[e + v(-1.12, 0.05, 0.05), e + v(-0.5, -0.78, up), e + v(0.5, -0.78, up), e + v(1.12, 0.05, 0.05)],
            &[a, b, b, a],
            0.08,
        ));
        ops.push(tube(
            &[e + v(-1.12, 0.05, -0.05), e + v(-0.45, -0.8, -lo), e + v(0.45, -0.8, -lo), e + v(1.12, 0.05, -0.05)],
            &[a, b, b, a],
            0.12,
        ));
        let z = if big { 1.75 } else { 1.05 };
        ops.push(tube(
            &[
                v(s * 0.35, -3.05, z - (if big { 0.15 } else { 0.35 })),
                v(s * 1.2, -3.15, z + 0.3),
                v(s * 2.2, -2.5, z + 0.1),
                v(s * 2.85, -1.6, z - 0.6),
            ],
            &[0.5, 0.62, 0.55, 0.38],
            0.2,
        ));
        if !cfg.fdm {
            // crow's feet
            for i in [-1.0, 0.0, 1.0] {
                ops.push(sub(
                    limb(&[kk.p(v(s * 2.7, -1.75, 0.45 + 0.3 * i)), kk.p(v(s * 3.25, -0.95, 0.5 + 0.6 * i))], &[0.13, 0.09], 6),
                    0.1,
                ));
            }
        }
        // jug ears
        let mm = rot(0.0, s * 14.0, s * 32.0);
        ops.push(add(kk.ell(v(s * 3.75, -0.1, 0.0), v(cfg.pick(1.0, 1.1), cfg.pick(0.6, 0.8), cfg.pick(1.35, 1.45)), mm), 0.2));
        ops.push(sub(
            kk.ell(v(s * 3.95, -0.62, 0.05), v(cfg.pick(0.62, 0.5), cfg.pick(0.45, 0.35), cfg.pick(0.9, 0.75)), mm),
            0.15,
        ));
    }
    // nose
    ops.push(add(kk.ell(v(0.0, -3.05, 0.0), v(0.6, 0.7, 1.0), M3::ID), 0.25));
    ops.push(add(kk.ell(v(0.05, -3.85, -0.6), v(1.0, 0.85, 0.75), M3::ID), 0.2));
    for s in [-1.0, 1.0] {
        ops.push(add(kk.ell(v(s * 0.85, -3.45, -0.75), v(0.52, 0.55, 0.45), M3::ID), 0.15));
        ops.push(sub(kk.ell(v(s * 0.48, -3.95, -1.2), v(0.24, 0.3, 0.3), M3::ID), 0.08));
    }
    // crooked grin: open wider and pulled up higher on its left
    let xx = [-2.35, -1.25, 0.1, 1.45, 2.7];
    let yf = [-2.35, -3.0, -3.3, -3.0, -1.95];
    let zc = [-1.35, -1.95, -2.2, -1.85, -0.75];
    let hh = [0.12, 0.5, 0.75, 0.85, 0.2];
    let line = |dz: f64, dy: f64| (0..5).map(|i| v(xx[i], yf[i] + dy, zc[i] + hh[i] * dz)).collect::<Vec<_>>();
    ops.push(add(limb(&line(0.0, 0.35).into_iter().map(|q| kk.p(q)).collect::<Vec<_>>(), &[0.9, 1.15, 1.3, 1.25, 0.8], 6), 0.35));
    ops.push(sub(
        limb(&line(0.0, -0.45).into_iter().map(|q| kk.p(q)).collect::<Vec<_>>(), &[0.25, 0.62, 0.82, 0.88, 0.3], 6),
        0.06,
    ));
    ops.push(add(
        limb(&[kk.p(v(0.2, -2.3, -2.6)), kk.p(v(0.3, -3.35, -2.5)), kk.p(v(0.4, -3.8, -2.7))], &[0.75, 0.68, 0.55], 5),
        0.03,
    ));
    let lip = vec![cfg.pick(0.32, 0.44), cfg.pick(0.38, 0.46), cfg.pick(0.4, 0.48), cfg.pick(0.38, 0.46), cfg.pick(0.32, 0.44)];
    ops.push(tube(&line(1.18, -0.62), &lip, 0.1));
    ops.push(tube(&line(-1.22, -0.55), &lip, 0.1));
    for [x, top, w, h] in [
        [-1.25, 1.0, 0.36, 0.5],
        [-0.25, 1.0, 0.42, 0.62],
        [0.75, 1.0, 0.42, 0.55],
        [1.5, 1.0, 0.38, 0.5],
        [-0.75, 0.0, 0.36, 0.48],
        [1.75, 0.0, 0.38, 0.55],
    ] {
        if cfg.fdm && [-1.25, 0.75, -0.75].contains(&x) {
            // three stout teeth in FDM
            continue;
        }
        let [y, z, g] = [yf, zc, hh].map(|q| interp(x, &xx, &q));
        ops.push(add(
            kk.cuboid(
                v(x, y - 0.62, z + (g * 0.95 - h * 0.45) * (if top != 0.0 { 1.0 } else { -1.0 })),
                v(cfg.pick(w, 0.5), cfg.pick(0.36, 0.55), h),
                0.14,
                rot(0.0, 6.0 * x, 14.0 * x),
            ),
            0.03,
        ));
    }
    for (s, x, z) in [(-1.0, 2.75, -1.1), (1.0, 3.0, -0.45)] {
        // cheeks bunched by the grin, with a fold
        ops.push(add(kk.ell(v(s * (x - 0.45), -2.0, z + 0.45), v(0.85, 0.8, 0.7), M3::ID), 0.3));
        ops.push(tube(
            &[v(s * 1.45, -3.0, -0.75), v(s * (x - 0.1), -2.35, z - 0.05), v(s * (x + 0.1), -1.75, z - 1.0)],
            &[0.22, 0.33, 0.24],
            0.18,
        ));
    }
    // wart and chin stubble
    ops.push(add(kk.sphere(v(-1.9, -2.85, -0.45), 0.3), 0.08));
    f.apply_ops(&ops);
    let q = f.surface_point(kk.p(v(0.0, 0.3, 0.3)), UP, 8.0).ok_or("no skin where q belongs")?;
    Ok(q[2])
}

fn bottle(cfg: &Cfg, f: &mut Field) {
    let d = v(0.55, -0.3, 0.62).unit(); // from the foot of the bottle to its mouth, tipped by the swing
    let nk = CORD + v(0.25, -0.35, -4.6); // cord round the neck
    let (e0, e1, e2) = frame(d, UP);
    let bb = Local { c: nk, r: M3([e0, e1, e2]), s: 1.0 };
    let r = cfg.pick(0.42, 0.55);
    f.add(
        limb(&[CORD + UP * 1.7 + v(0.2, 0.2, 0.0), CORD, CORD - UP * 2.2 + v(0.05, -0.05, 0.0), nk + UP * 0.75], &vec![r; 4], 4),
        0.05,
    );
    // loose end
    f.add(limb(&[CORD + UP * 1.5, CORD + v(0.6, -0.5, 2.3), CORD + v(1.0, -0.9, 1.3)], &[r, r, cfg.pick(0.45, 0.56)], 5), 0.05);
    let prof =
        vec![[-4.55, 1.35], [-3.9, 1.85], [-2.9, 2.05], [-1.9, 1.75], [-1.0, 0.95], [-0.1, 0.68], [0.7, 0.72], [1.15, 1.05]];
    let radius = Pchip::new(prof.iter().map(|p| p[0]).collect(), prof.iter().map(|p| p[1]).collect());
    let (z0, z1, twine, m) = (prof[0][0], prof[7][0], cfg.pick(0.17, 0.0), bb.r);

    let pot = move |p: V3| {
        let [a, b, w] = m.inv(p - nk).0;
        let rr = radius.at(w.clamp(z0, z1));
        let th = b.atan2(a);
        let on = ((-1.5 - w) / 0.3).clamp(0.0, 1.0) * ((w + 4.3) / 0.3).clamp(0.0, 1.0); // netted belly
        let net = (-((3.0 * th + 1.4 * w).sin() / 0.3).powi(2)).exp().max((-((3.0 * th - 1.4 * w).sin() / 0.3).powi(2)).exp());
        let band = twine * on * net + 0.1 * (-((w + 1.3) / 0.14).powi(2)).exp(); // and a turned ring over it
        let g = ((a * a + b * b).sqrt() - rr - band) * 0.75;
        smax(g, (z0 - w).max(w - z1), 0.25)
    };
    f.add(Func(pot, nk - V3::splat(5.6), nk + V3::splat(5.6)), 0.03);
    f.sub(bb.cone(v(0.0, 0.0, 0.75), v(0.0, 0.0, 1.6), 0.45, 0.62), 0.06);
    f.add(Ring(nk, d.unit(), 0.82, cfg.pick(0.36, 0.5)), 0.04);
    f.add(Ring(nk - d * 0.5, d.unit(), 0.92, cfg.pick(0.34, 0.5)), 0.04);
    // the oil: over the lip, down in a rope and out in a slick
    let p = bb.p(UP);
    let o = v(d[0], d[1], 0.0).unit();
    let t = p + o * 0.95 - UP * 0.35;
    let foot = v(t[0] + 0.25, t[1] + 0.1, 0.4);
    let ro = cfg.pick(0.42, 0.56);
    f.add(
        limb(
            &[
                p - o * 0.2,
                p + o * 0.5 + UP * 0.05,
                t,
                t * 0.8 + foot * 0.2 + o * 0.22,
                t * 0.5 + foot * 0.5 - o * 0.05,
                t * 0.22 + foot * 0.78 + o * 0.12,
                foot,
            ],
            &[0.5, 0.5, 0.46, ro + 0.1, ro, ro + 0.08, 0.75],
            5,
        ),
        0.12,
    );
    f.add(Sphere(t * 0.6 + foot * 0.4, ro + 0.16), 0.25);
    for [x, y, rx, ry] in [[0.0, 0.2, 1.9, 1.35], [1.5, 0.7, 1.3, 0.9], [-1.6, 0.8, 1.2, 0.85], [2.9, 0.4, 0.7, 0.5]] {
        f.add(Ellipsoid(v(foot[0] + x, foot[1] + y, 0.5), v(rx, ry, 0.45), M3::ID), 0.3);
    }
    f.add(Ring(v(foot[0], foot[1], 0.95), UP.unit(), 1.0, 0.24), 0.2);
    let n = cfg.choose(7, 5);
    for i in 0..n {
        // crown of the splash
        let o = v((2.0 * PI * i as f64 / n as f64 + 0.4).cos(), (2.0 * PI * i as f64 / n as f64 + 0.4).sin(), 0.0);
        let c = v(foot[0], foot[1], 0.0);
        f.add(
            limb(
                &[c + o * 0.85 + UP * 0.6, c + o * 1.15 + UP * 1.15, c + o * 1.4 + UP * (1.4 + 0.3 * (i % 2) as f64)],
                &[0.55, 0.46, cfg.pick(0.36, 0.52)],
                6,
            ),
            0.3,
        );
    }
}

/// Point of the staff at height z.
fn on_staff(z: f64) -> V3 {
    V3(std::array::from_fn(|i| interp(z, &STAFF.map(|p| p[2]), &STAFF.map(|p| p[i]))))
}

fn staff(cfg: &Cfg, f: &mut Field) {
    f.add(limb(&STAFF, &[0.62, 0.56, 0.55, 0.66, 0.72], 8), 0.05);
    let e = STAFF[4];
    f.add(Sphere(e, 0.95), 0.3);
    f.add(
        limb(
            &[e, e + v(-0.9, -0.2, 1.0), e + v(-2.0, -0.3, 0.8), e + v(-2.5, -0.4, -0.2)],
            &[0.7, 0.62, 0.55, cfg.pick(0.42, 0.54)],
            6,
        ),
        0.2,
    );
    for (z, a) in [(3.2, 0.6_f64), (7.3, 2.6), (14.3, 5.2)] {
        // knots and a trimmed twig
        let q = on_staff(z);
        let o = v(a.cos(), a.sin(), 0.35);
        f.add(Sphere(q + o * 0.35, 0.52), 0.2);
        f.add(Cone(q, q + o.unit() * 1.25, 0.5, cfg.pick(0.4, 0.54)), 0.15);
    }
}

/// Worn paving slabs across the front, turf and earth behind.
fn ground(rr: f64, seed: u64) -> impl Prim {
    let slabs = Stones::new(4.2, seed, 0.6, 0.38);
    let (fine, mid) = (Noise2::new(0.55, seed + 2), Noise2::new(2.6, seed + 3));
    let fn_ = move |p: V3| {
        let (x2, y2) = (p[0], p[1]);
        let w = mid.at(x2, y2);
        let pav = 0.12 + 1.35 * slabs.at(x2 + 0.3 * w, y2);
        let ear = 0.42 + 0.22 * w + 0.12 * fine.at(x2, y2);
        let m = ((y2 - 1.5 + 0.9 * w + 0.12 * x2) / 0.7).clamp(0.0, 1.0);
        let h = pav * (1.0 - m) + ear * m + 0.05 * fine.at(x2, y2);
        let q = ((rr - 0.25 - (x2 * x2 + y2 * y2).sqrt()) / 0.9).clamp(0.0, 1.0);
        (p[2] - 0.05 - h * q) * 0.7
    };
    Func(fn_, v(-rr, -rr, -0.7), v(rr, rr, 1.8))
}

/// Crooked marker stone of the pass: chipped, carved, with moss on its head.
fn marker(cfg: &Cfg, f: &mut Field, seed: u64) {
    let mm = Local { c: v(-8.2, 4.6, 0.2), r: rot(3.0, -8.0, -14.0), s: 1.0 };
    let nz = Noise3::new(1.3, seed + 5);
    let b = Cuboid(mm.p(v(0.0, 0.0, 4.3)), v(1.75, 1.2, 4.7), 0.35, mm.r);
    let (worn, (lo, hi)) = (Ellipsoid(mm.p(v(0.0, 0.0, 2.0)), v(3.0, 3.0, 7.1), mm.r), b.bbox());
    f.add(Func(move |p: V3| smax(b.at(p) + 0.12 * nz.at(p), worn.at(p), 0.3), lo, hi), 0.1);
    for (p, e, r) in [
        (v(1.8, -1.2, 7.3), v(0.7, 0.6, 0.9), 40.0),
        (v(-1.8, -1.1, 3.2), v(0.45, 0.5, 1.1), 45.0),
        (v(1.8, 1.2, 4.0), v(0.5, 0.5, 1.3), 45.0),
    ] {
        f.sub(Cuboid(mm.p(p), e, 0.05, mm.r * rot(0.0, 12.0, r)), 0.05);
    }
    f.sub(Cuboid(mm.p(v(0.0, -1.35, 4.3)), v(1.15, 0.36, 2.9), 0.12, mm.r), 0.06);
    let r = cfg.pick(0.15, 0.24);
    for (z, strokes) in [
        (6.0, &[[[-0.75, 0.45], [0.75, 0.55]], [[0.0, 0.9], [0.0, -0.8]], [[-0.65, -0.75], [0.65, -0.75]]][..]),
        (3.9, &[[[-0.75, 0.6], [0.75, 0.6]], [[-0.1, 0.6], [-0.7, -0.7]], [[0.1, 0.1], [0.75, -0.7]]][..]),
        (2.2, &[[[-0.7, 0.35], [0.7, 0.45]], [[0.0, 0.45], [0.0, -0.55]]][..]),
    ] {
        for &[[x0, z0], [x1, z1]] in strokes {
            f.sub(limb(&[mm.p(v(x0, -1.0, z + z0)), mm.p(v(x1, -1.0, z + z1))], &[r, r * 0.9], 6), 0.03);
        }
    }
    for [x, y, z, q] in [
        [-0.7, 0.2, 8.75, 0.8],
        [0.4, 0.4, 8.9, 0.7],
        [-1.5, 0.3, 7.9, 0.6],
        [-0.9, 0.9, 8.3, 0.7],
        [1.0, 0.8, 0.7, 0.9],
        [-1.4, -0.9, 0.7, 0.7],
    ] {
        let n2 = Noise3::new(0.45, seed + 6);
        let e = Ellipsoid(mm.p(v(x, y, z)), v(q, q, 0.45), mm.r);
        let (lo, hi) = e.bbox();
        f.add(Func(move |p: V3| e.at(p) + 0.1 * n2.at(p), lo, hi), 0.15);
    }
}

/// Paper lantern, dropped and rolled on its side, one panel burst.
fn lantern(cfg: &Cfg, f: &mut Field) {
    let ll = Local { c: v(3.7, -8.0, 2.05), r: rot(0.0, -80.0, -20.0), s: 1.0 };
    let (c, m, ribs, pitch) = (ll.c, ll.r, cfg.pick(0.11, 0.12), cfg.pick(0.62, 1.05));
    let body = move |p: V3| {
        let [x, y, z] = m.inv(p - c).0;
        let r = (x * x + y * y).sqrt();
        let rib = ribs * (0.5 + 0.5 * (2.0 * PI * z / pitch).cos());
        smax((r - 2.05 * (1.0 - (z / 2.2).powi(2)).clamp(0.05, 1.0).sqrt() + rib) * 0.8, z.abs() - 1.95, 0.1)
    };
    f.add(Func(body, ll.c - V3::splat(3.0), ll.c + V3::splat(3.0)), 0.05);
    f.sub(ll.ell(v(1.75, -0.5, 0.3), v(0.95, 0.7, 0.85), rot(0.0, 0.0, 20.0)), 0.05); // burst panel (the top one)
    for s in [-1.0, 1.0] {
        // lacquered rims
        let (e, t) = (ll.p(v(0.0, 0.0, s * 2.1)), cfg.pick(0.33, 0.5));
        f.add(
            Func(
                move |p: V3| smax((p - e).len() - 1.12, (p - e).dot(m.0[2]).abs() - t, 0.08),
                e - V3::splat(1.5),
                e + V3::splat(1.5),
            ),
            0.04,
        );
    }
    f.sub(ll.ell(v(0.0, 0.0, -2.6), v(0.75, 0.75, 0.6), M3::ID), 0.05); // open mouth of the lantern
    let r = cfg.r_haft(0.45);
    let a = ll.p(v(0.0, 0.0, 2.2));
    f.add(
        limb(
            &[a, v(a[0] - 0.7, a[1] + 0.7, 1.15), v(a[0] - 1.1, a[1] + 1.8, 0.85), v(a[0] - 1.0, a[1] + 3.2, 0.9)],
            &[r, r, r, r],
            6,
        ),
        0.06,
    );
}

/// The traveller's sedge hat, lying behind the boulder.
fn hat(cfg: &Cfg, f: &mut Field) {
    let c = v(1.0, 9.1, 0.75);
    let (e0, e1, e2) = frame(v(0.1, 0.42, 0.9).unit(), UP);
    let (rr, spokes, weave) = (M3([e0, e1, e2]), cfg.pick(0.09, 0.1), cfg.pick(0.08, 0.0));
    let n = cfg.pick(20.0, 12.0);
    let fn_ = move |p: V3| {
        let [a, b, w] = rr.inv(p - c).0;
        let r = (a * a + b * b).sqrt();
        let th = b.atan2(a);
        let top = 1.75 - 0.6 * r;
        let rib = spokes * (n * th).sin() * ((r - 0.7) / 0.8).clamp(0.0, 1.0);
        let ring = weave * (r * 2.0 * PI / 0.72).cos();
        smax(smax((w - top - rib - ring) * 0.75, r - 2.95, 0.15), -(w + 1.2), 0.1)
    };
    f.add(Func(fn_, c - V3::splat(3.4), c + V3::splat(3.4)), 0.04);
    f.add(Ring(c + e2 * 0.05, e2, 2.8, cfg.pick(0.36, 0.5)), 0.05);
    f.add(Sphere(c + e2 * 1.75, 0.42), 0.1);
}

fn props(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    // straw sandal that came off in the rush, tipped against the slab
    let ss = Local { c: v(-0.2, -9.6, 1.0), r: rot(12.0, 8.0, 70.0), s: 1.0 };
    let (sole, flat) =
        (ss.ell(v(0.0, 0.0, 0.0), v(1.15, 2.05, 6.0), M3::ID), ss.cuboid(v(0.0, 0.0, 0.0), v(3.0, 3.0, 0.34), 0.05, M3::ID));
    f.add(Func(move |p: V3| smax(sole.at(p), flat.at(p), 0.15), ss.c - V3::splat(2.4), ss.c + V3::splat(2.4)), 0.05);
    for y in linspace(-1.5, 1.5, cfg.choose(8, 4)) {
        // plaited straw
        let w = 1.05 * (1.0 - (y / 2.05).powi(2)).max(0.05).sqrt();
        f.add(
            limb(&[ss.p(v(-w, y, 0.25)), ss.p(v(0.0, y + 0.12, 0.34)), ss.p(v(w, y, 0.25))], &vec![cfg.pick(0.17, 0.25); 3], 6),
            0.05,
        );
    }
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[ss.p(v(0.0, -1.3, 0.3)), ss.p(v(s * 0.65, -0.3, 0.95)), ss.p(v(s * 0.95, 0.9, 0.3))],
                &vec![cfg.pick(0.31, 0.5); 3],
                6,
            ),
            0.05,
        );
    }
    // mountain grass and ferns behind
    for (x, y, n, h0) in [(7.6, 4.9, 13, 6.4), (5.9, 8.2, 8, 3.8), (-4.2, 8.9, 9, 4.8), (9.2, 0.2, 8, 3.6), (-9.6, -0.8, 7, 3.0)]
    {
        let n = cfg.choose(n, n * 6 / 10);
        for i in 0..n {
            let a = 2.0 * PI * i as f64 / n as f64 * 2.0 + rng.uniform(-0.3, 0.3);
            let o = v(a.cos(), a.sin(), 0.0);
            let inner = i % 2;
            let h = h0 * (if inner > 0 { 1.0 } else { 0.6 }) * rng.uniform(0.8, 1.0);
            let p = v(x, y, 0.2) + o * (if inner > 0 { 0.35 } else { 0.95 });
            let lean = if inner > 0 { cfg.pick(0.32, 0.22) } else { cfg.pick(0.62, 0.45) };
            f.add(
                limb(
                    &[
                        p,
                        p + o * 0.25 * lean * h + v(0.0, 0.0, h * 0.5),
                        p + o * lean * h * 0.65 + v(0.0, 0.0, h * 0.85),
                        p + o * lean * h * 1.15 + v(0.0, 0.0, h * cfg.pick(0.86, 0.95)),
                    ],
                    &[cfg.pick(0.4, 0.55), cfg.pick(0.36, 0.53), cfg.pick(0.32, 0.5), cfg.pick(0.29, 0.5)],
                    5,
                ),
                0.03,
            );
        }
    }
}

/// Pare off fins and slivers that a ball of radius r does not fit into; everything thicker keeps its surface.
fn open(cfg: &Cfg, f: &mut Field, r: f64) {
    if cfg.draft {
        return;
    }
    let r = r / f.h;
    let depth = edt(&f.d.iter().map(|&d| d < 0.0).collect::<Vec<_>>(), f.n);
    let mut away = f.like();
    away.d = edt(&depth.iter().map(|&d| d < r).collect::<Vec<_>>(), f.n).into_iter().map(|d| d as f32).collect();
    away.map(|_, d| (d - r) * f.h);
    away.blur(1.1);
    f.d.iter_mut().zip(&away.d).for_each(|(d, a)| *d = d.max(a - 0.17));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 3131;
    let (rr, hh, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 23.0), cfg.vox(0.088));
    let mut g = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 11.0), f.h);
    // the pass
    g.add(ground(r_top, seed), 0.0);
    g.add(yokai::rock(v(0.8, 2.6, 0.9), v(6.6, 6.0, ROCK_TOP - 0.9), 1828, 18), 0.1);
    g.add(yokai::rock(v(-3.0, -0.6, 0.9), v(3.6, 3.7, ROCK_TOP - 1.0), 1833, 14), 0.1);
    for (i, [x, y, r]) in
        [[7.4, 1.6, 1.7], [-7.0, 0.9, 1.2], [8.9, -2.2, 1.0], [-1.6, 10.3, 0.9], [-10.4, 1.4, 0.8]].into_iter().enumerate()
    {
        g.add(yokai::rock(v(x, y, 0.3), v(r, r * 0.85, r * 0.7), seed + 10 + i as u64, 10), 0.06);
    }
    marker(cfg, &mut g, seed);
    lantern(cfg, &mut g);
    hat(cfg, &mut g);
    props(cfg, &mut g, &mut rng);
    // the oil-presser
    body(cfg, &mut f);
    straw(cfg, &mut f, &mut rng);
    collar(cfg, &mut f);
    let [right, left] = arms(cfg, &mut f);
    let head_top = head(cfg, &mut f)?;
    staff(cfg, &mut f);
    bottle(cfg, &mut f);
    yokai::grip(cfg, &mut f, left, STAFF[3] - STAFF[2], on_staff(left[2]), 0.56, 1.0);
    yokai::grip(cfg, &mut f, right, v(0.0, -0.05, 1.0), CORD, 0.42, -1.0);
    yokai::merge(&mut f, &g, 0.08);
    open(cfg, &mut f, cfg.pick(0.25, 0.42));
    // evens out ragged creases
    f.map(|_, d| d.clamp(-0.8, 0.8));
    f.blur(0.6);
    f.map(|_, d| d - cfg.pick(0.0, 0.03));
    // trim to the base
    f.floor(-0.55);
    f.map(|p, d| smax(d, p[0].hypot(p[1]) - (r_top - 0.12 + (rr - r_top) * ((p[2] - 0.4) / 2.0).clamp(0.0, 1.0)), 0.12));
    f.fill_voids();
    let m = bevel_base(25.0, cfg).union(&f.to_solid()?.translate(0.0, 0.0, hh));
    let m = largest(m);
    figure(m.simplify(cfg.vox(0.006)), &[("head_top", head_top)])
}
