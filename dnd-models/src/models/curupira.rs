//! Curupira, Small, 25 mm base: the flame-haired guardian of the forest, storming down off a felled tree with the
//! woodcutter's axe snapped in two in its fists. Tupi-Guarani (Brazilian, Latin American) folklore.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{interp, linspace, modulo, rot, v, Pair, M3, UP, V3};
use crate::kits::limbs::limb;
use crate::kits::strips::{self, frame, ribbon, rope};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{smax, Cone, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::LazyLock;

static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.1, -3.2, 17.0), r: rot(6.0, 5.0, -10.0), s: 1.12 });
const HIP: Pair<V3> = Pair([v(-1.25, 0.2, 9.0), v(1.3, 0.5, 9.1)]);
const KNE: Pair<V3> = Pair([v(-3.2, -3.2, 6.0), v(3.9, -2.5, 8.7)]);
const ANK: Pair<V3> = Pair([v(-3.6, -4.9, 1.75), v(3.5, 1.3, 6.35)]);
const SHO: Pair<V3> = Pair([v(-2.65, -1.3, 14.0), v(2.6, -1.5, 13.6)]);
const ELB: Pair<V3> = Pair([v(-5.8, -0.9, 15.0), v(5.6, 0.3, 11.9)]);
const WRI: Pair<V3> = Pair([v(-6.4, -2.7, 18.1), v(7.4, -2.4, 11.1)]);
const FIST: Pair<V3> = Pair([v(-6.25, -3.35, 19.1), v(7.75, -3.35, 10.75)]);
static HAFT: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([v(-0.22, -0.1, 1.0).unit(), v(-0.12, -0.28, 1.0).unit()]));
const LOG: [V3; 2] = [v(-9.8, 3.4, 2.1), v(10.2, 2.4, 2.35)];
const LOG_R: f64 = 2.6;
/// Muscle belly on the segment a-b.
fn seg(a: V3, b: V3, r: f64, t: f64, ll: f64) -> impl Prim {
    let d = b - a;
    Ellipsoid(a + d * t, v(r, r, d.len() * ll), frame(d, UP))
}

fn body(cfg: &Cfg, f: &mut Field) {
    f.add(Ellipsoid(v(0.0, 0.5, 9.3), v(2.05, 1.6, 1.4), M3::ID), 0.3);
    f.add(Ellipsoid(v(0.0, -0.2, 11.0), v(1.75, 1.35, 2.0), rot(18.0, 0.0, 0.0)), 0.6);
    f.add(Ellipsoid(v(0.0, -0.9, 13.0), v(2.35, 1.7, 1.9), rot(22.0, 0.0, 0.0)), 0.6);
    for s in [-1.0, 1.0] {
        f.add(Ellipsoid(v(s * 1.0, -2.25, 13.35), v(1.12, 0.55, 0.8), rot(24.0, 0.0, s * 14.0)), 0.22); // chest
        f.add(Cone(v(s * 0.25, -2.35, 14.5), SHO[s] + v(0.0, -0.55, 0.65), 0.3, 0.32), 0.25); // collarbone
        f.add(limb(&[v(s * 0.5, -0.3, 15.6), v(s * 1.5, -0.5, 15.0), SHO[s] + v(0.0, 0.2, 0.5)], &[0.8, 0.85, 0.7], 5), 0.4);
        f.add(Ellipsoid(v(s * 1.25, 0.65, 13.4), v(0.95, 0.5, 1.25), rot(20.0, 0.0, -s * 12.0)), 0.25); // shoulder blade
        for j in 0..3 {
            // ribs
            let z = 12.3 - 0.62 * j as f64;
            let pp = vec![
                v(s * 0.75, -1.93 + 0.17 * j as f64, z),
                v(s * 1.6, -1.35 + 0.17 * j as f64, z + 0.18),
                v(s * 2.0, -0.4 + 0.1 * j as f64, z + 0.45),
            ];
            f.add(limb(&pp, &[0.18, 0.24, 0.16], 5), 0.22);
        }
        for j in 0..3 {
            // belly
            f.add(Ellipsoid(v(s * 0.45, -1.72 + 0.22 * j as f64, 11.75 - 0.72 * j as f64), v(0.42, 0.3, 0.36), M3::ID), 0.12);
        }
    }
    if !cfg.fdm {
        for j in 0..9 {
            // spine
            let z = 10.0 + 0.55 * j as f64;
            f.add(Sphere(v(0.0, 1.42 - 0.2 * (z - 11.5).max(0.0) + 0.12 * z.sin(), z), 0.28), 0.2);
        }
    }
    f.add(Cone(v(0.0, -1.2, 14.6), HEAD.p(v(0.0, 0.5, -0.9)), 1.05, 0.98), 0.4);
    for s in [-1.0, 1.0] {
        f.add(Cone(v(s * 0.3, -2.3, 14.5), HEAD.p(v(s * 0.95, 0.1, -0.9)), 0.3, 0.35), 0.2);
    }
    for s in [-1.0, 1.0] {
        let (hp, kn, an) = (HIP[s], KNE[s], ANK[s]);
        f.add(Cone(hp, kn, 1.35, 0.85), 0.45);
        f.add(seg(hp, kn, 1.42, 0.45, 0.5), 0.3);
        f.add(Sphere(kn, 0.92), 0.25);
        f.add(Ellipsoid(kn + (kn - (hp + an) / 2.0).unit() * 0.45, v(0.6, 0.55, 0.62), M3::ID), 0.15); // kneecap
        f.add(Cone(kn, an, 0.72, 0.52), 0.25);
        let c = ((hp + an) / 2.0 - kn).unit();
        f.add(seg(kn + c * 0.35, an + c * 0.15, 0.95, 0.36, 0.34), 0.3); // calf
                                                                         // arm
        let (sh, el, wr) = (SHO[s], ELB[s], WRI[s]);
        f.add(Ellipsoid(sh, v(1.12, 1.08, 1.1), M3::ID), 0.4);
        f.add(Cone(sh, el, 0.78, 0.62), 0.3);
        let up = ((sh + wr) / 2.0 - el).unit();
        f.add(seg(sh + up * 0.28, el + up * 0.28, 0.72, 0.52, 0.32), 0.2); // biceps
        f.add(seg(sh - up * 0.22, el - up * 0.22, 0.7, 0.42, 0.36), 0.2);
        f.add(Sphere(el, 0.68), 0.15);
        f.add(Cone(el, wr, 0.62, 0.46), 0.2);
        f.add(seg(el, wr, 0.84, 0.32, 0.34), 0.25);
        // hair on the forearm and calf, shaggy at the outer side
        let mut rng = Rng::new(if s < 0.0 { 39 } else { 41 });
        for (a, b, o, r0, n, ll) in [(el, wr, -up, 0.58, cfg.choose(13, 6), 1.35), (kn, an, c, 0.68, cfg.choose(15, 7), 1.5)] {
            let rr = frame(b - a, o);
            for i in 0..n {
                let t = 0.1 + 0.68 * i as f64 / (n - 1) as f64;
                let q = (-1.0_f64).powf(i as f64) * rng.uniform(0.1, 1.15);
                let e = rr.0[1] * q.cos() + rr.0[0] * q.sin();
                let p = a + (b - a) * t + e * r0;
                f.add(
                    limb(
                        &[p - e * 0.15, p + e * 0.42 + rr.0[2] * ll * 0.45, p + e * 0.5 + rr.0[2] * ll],
                        &[0.36, cfg.pick(0.38, 0.55), cfg.pick(0.3, 0.5)],
                        4,
                    ),
                    0.1,
                );
            }
        }
    }
}

/// Middle of the log at x.
fn across(x: f64) -> f64 {
    interp(x, &[LOG[0][0], LOG[1][0]], &[LOG[0][1], LOG[1][1]])
}

/// Bare foot turned backwards: the heel to the front, long toes behind.
fn foot(cfg: &Cfg, f: &mut Field, s: f64) {
    let an = ANK[s];
    // flat on the ground
    let log = |y: f64| {
        let (yc, zc) = (across(an[0]), interp(an[0], &[LOG[0][0], LOG[1][0]], &[LOG[0][2], LOG[1][2]]));
        zc + ((LOG_R + 0.1).powi(2) - (y - yc).powi(2)).max(0.2).sqrt()
    };
    // the right one is wrapped over the log
    let gz = |y: f64| if s < 0.0 { 0.42 } else { log(y) };
    let yaw = if s < 0.0 { 10.0 } else { -8.0 };
    let rr = rot(0.0, 0.0, yaw);
    let pp = |x: f64, y: f64, z: f64| {
        let q = an + rr * v(x, y, 0.0);
        v(q[0], q[1], gz(q[1]) + z)
    };
    f.add(Ellipsoid(pp(0.0, -0.75, 0.52), v(0.8, 0.85, 0.78), M3::ID), 0.25); // heel, in front
    f.add(Cone(an + v(0.0, -0.45, 0.6), pp(0.0, -0.85, 0.6), 0.42, 0.42), 0.3); // tendon
    f.add(limb(&[pp(0.0, -0.4, 0.55), pp(0.0, 0.8, 0.85), pp(0.0, 1.9, 0.5)], &[0.78, 0.76, 0.6], 6), 0.3);
    f.add(limb(&[an, pp(0.0, 0.4, 1.1), pp(0.0, 1.6, 0.7)], &[0.58, 0.6, 0.45], 5), 0.3);
    for t in [-1.0, 1.0] {
        f.add(Sphere(an + rr * v(t * 0.5, 0.0, 0.0), 0.36), 0.2); // ankle bone
        f.add(Ellipsoid(pp(t * 0.45, 1.75, 0.42), v(0.55, 0.7, 0.45), rr), 0.2);
        // ball
    }
    let n = cfg.choose(5, 3);
    for i in 0..n {
        let u = i as f64 / (n as f64 - 1.0) * 2.0 - 1.0; // 1 = big toe side
        let big = i == 0;
        let x = u * cfg.pick(0.98, 0.95) * -s * -1.0;
        let r = cfg.pick(if big { 0.42 } else { 0.32 }, if big { 0.62 } else { 0.56 });
        let ll = (if big { 1.75 } else { 1.55 - 0.18 * u.abs() }) * 0.95;
        f.add(
            limb(
                &[pp(x * 0.8, 1.9, 0.45), pp(x * 1.2, 2.2 + ll * 0.45, 0.62), pp(x * 1.4, 2.2 + ll, 0.32)],
                &[r, r * 1.02, r * 0.98],
                5,
            ),
            0.08,
        );
    }
}

/// Hand closed round the haft.
fn fist(cfg: &Cfg, f: &mut Field, s: f64) {
    let (c, ax, wr) = (FIST[s], HAFT[s], WRI[s]);
    let u = wr - c;
    let u = (u - ax * u.dot(ax)).unit();
    let vv = ax.cross(u) * s;
    let rh = 0.5;
    f.add(Ellipsoid(c + u * 0.62, v(0.52, 0.9, 1.05), M3([u, vv, u.cross(vv)])), 0.15);
    f.add(Cone(wr, c + u * 0.7, 0.5, 0.6), 0.2);
    let n = cfg.choose(4, 3);
    let r = cfg.pick(0.33, 0.45);
    for i in 0..n {
        let h = (i as f64 - (n as f64 - 1.0) / 2.0) * cfg.pick(0.56, 0.75);
        let rr = rh + r * 0.62;
        let mut pp = Vec::new();
        for q in [25.0_f64, 75.0, 125.0, 170.0, 215.0] {
            let q = q.to_radians();
            let g = if (1.2 < q && q < 1.7) || (2.2 < q && q < 2.5) { 1.18 } else { 1.0 }; // knuckles
            pp.push(c + ax * h + (u * q.cos() + vv * q.sin()) * rr * g);
        }
        f.add(limb(&pp, &[r * 1.05, r * 1.08, r, r, r * 0.95], 5), 0.05);
    }
    let rr = rh + 0.4;
    let pp = [-0.35_f64, -1.0, -1.75]
        .into_iter()
        .enumerate()
        .map(|(j, q): (usize, f64)| c + ax * (0.35 + 0.35 * j as f64) + (u * q.cos() + vv * q.sin()) * rr)
        .collect::<Vec<_>>();
    f.add(limb(&pp, &[0.42, cfg.pick(0.38, 0.5), cfg.pick(0.36, 0.48)], 5), 0.08);
}

fn splinters(cfg: &Cfg, f: &mut Field, c: V3, d: V3, n: usize) {
    let rr = frame(d, UP);
    for i in 0..n {
        let a = i as f64 * 2.4;
        let o = (rr.0[0] * a.cos() + rr.0[1] * a.sin()) * 0.22;
        let ll = 0.5 + 1.9 * modulo(i as f64 * 0.618, 1.0);
        f.add(Cone(c + o - d * 0.5, c + o * 2.3 + d * ll, cfg.pick(0.36, 0.56), cfg.pick(0.3, 0.5)), 0.02);
    }
}

fn axe(cfg: &Cfg, f: &mut Field) {
    let r = cfg.pick(0.5, 0.58);
    // head half, in the raised fist
    let (c, d) = (FIST[-1.0], HAFT[-1.0]);
    let top = c + d * 4.3;
    f.add(Cone(c - d * 1.6, top, r, r), 0.05);
    splinters(cfg, f, c - d * 1.7, -d, cfg.choose(6, 3));
    let bx = (v(-1.0, -0.25, 0.0) - d * v(-1.0, -0.25, 0.0).dot(d)).unit(); // toward the edge
    let nn = d.cross(bx);
    let ee = c + d * 3.45;
    let cfg1 = *cfg;
    let blade = move |at: V3| {
        let [x, t, z] = [bx, nn, d].map(|w| (at - ee).dot(w));
        let hh = 0.85 + 1.25 * ((x - 0.5) / 2.6).clamp(0.0, 1.0).powf(1.7); // flares toward the edge
        let z = z + 0.12 * x.clamp(0.0, 3.0).powf(1.5); // bearded
        let edge = ((x + 0.6).powi(2) + z.powi(2)).sqrt() - 3.85;
        let th = interp(x, &[-1.4, 0.6, 2.4, 3.3], &[0.95, 0.85, 0.5, cfg1.pick(0.33, 0.52)]);
        let nick = 0.22 - ((x - 3.2).powi(2) + (z - 0.75).powi(2)).sqrt(); // a nick in the edge
        smax(smax(z.abs() - hh, edge, 0.1), -1.35 - x, 0.15).max(t.abs() - th).max(nick) * 0.75
    };
    f.add(Func(blade, ee - V3::splat(4.3), ee + V3::splat(4.3)), 0.04);
    // the long half in the low fist
    let (c, d) = (FIST[1.0], HAFT[1.0]);
    let lo = c - d * 4.6;
    f.add(limb(&[c + d * 1.7, c, c - d * 2.8, lo + v(0.0, -0.15, 0.0)], &[r, r, r * 1.05, r * 1.25], 6), 0.05);
    f.add(Ellipsoid(lo + v(0.0, -0.25, 0.0), v(0.78, 0.9, 0.62), M3::ID), 0.2); // knob
    splinters(cfg, f, c + d * 1.7, d, cfg.choose(6, 3));
}

fn head(cfg: &Cfg, f: &mut Field) {
    let hh = &*HEAD;
    f.add(hh.ell(v(0.0, 0.3, 0.55), v(1.95, 2.05, 1.95), M3::ID), 0.3);
    f.add(hh.ell(v(0.0, -0.65, -1.05), v(1.6, 1.4, 1.1), M3::ID), 0.4);
    f.add(hh.ell(v(0.0, -1.6, -1.75), v(0.75, 0.5, 0.45), M3::ID), 0.3); // chin
    for s in [-1.0, 1.0] {
        f.add(hh.ell(v(s * 1.18, -1.35, -0.42), v(0.62, 0.55, 0.5), M3::ID), 0.3); // cheeks lifted by the grin
        f.sub(hh.ell(v(s * 0.84, -1.98, 0.42), v(0.74, 0.5, 0.56), M3::ID), 0.12);
        f.add(hh.sphere(v(s * 0.82, -1.42, 0.42), 0.57), 0.02);
        f.add(hh.cone(v(s * 0.22, -1.98, 0.82), v(s * 1.0, -1.88, 1.25), 0.34, 0.36), 0.12); // scowling brow
        f.add(hh.cone(v(s * 1.0, -1.88, 1.25), v(s * 1.7, -1.2, 1.2), 0.36, 0.25), 0.12);
        f.add(
            limb(
                &[v(s * 0.3, -1.88, 0.03), v(s * 0.85, -1.85, -0.13), v(s * 1.4, -1.45, 0.14)]
                    .into_iter()
                    .map(|p| hh.p(p))
                    .collect::<Vec<_>>(),
                &[0.17, 0.22, 0.17],
                5,
            ),
            0.08,
        );
        if !cfg.fdm {
            f.sub(hh.sphere(v(s * 0.74, -1.98, 0.4), 0.18), 0.03);
        }
    }
    f.add(hh.cone(v(0.0, -1.85, 0.5), v(0.0, -2.3, -0.2), 0.32, 0.42), 0.15); // broad nose
    for s in [-1.0, 1.0] {
        f.add(hh.ell(v(s * 0.42, -2.1, -0.25), v(0.35, 0.36, 0.28), M3::ID), 0.1);
        if !cfg.fdm {
            f.sub(hh.sphere(v(s * 0.27, -2.42, -0.45), 0.15), 0.05);
        }
    }
    // grin: a wide gash with its corners pulled up, lips, pointed teeth
    let q = linspace(-1.0, 1.0, 11).collect::<Vec<_>>();
    let mm = q.iter().copied().map(|t| v(1.35 * t, -2.02 + 0.62 * t * t, -1.18 + 0.55 * t * t)).collect::<Vec<_>>();
    let ww = q.iter().copied().map(|tt| 0.44 * (1.0 - (0.93 * tt).powi(4)).clamp(0.0, 1.0).sqrt() + 0.05).collect::<Vec<_>>();
    for o in [1.0, -1.0] {
        f.add(
            limb(
                &mm.iter()
                    .copied()
                    .zip(ww.iter().copied())
                    .map(|(m, w)| hh.p(m + v(0.0, cfg.pick(0.16, 0.24), o * (w + cfg.pick(0.16, 0.24)))))
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.28, 0.42) * hh.s; 11],
                3,
            ),
            0.12,
        );
    }
    f.sub(
        limb(
            &mm.iter().copied().map(|m| hh.p(m + v(0.0, 0.0, 0.0))).collect::<Vec<_>>(),
            &ww.iter().copied().map(|q| q * hh.s).collect::<Vec<_>>(),
            3,
        ),
        cfg.pick(0.05, 0.12),
    );
    let n = cfg.choose(7, 4);
    for i in 0..n {
        let mut t = (i as f64 + 0.5) / n as f64 * 2.0 - 1.0;
        t *= 0.88;
        let w = interp(t, &q, &ww);
        let b = v(1.35 * t, -1.83 + 0.55 * t * t, -1.18 + 0.55 * t * t);
        let ll = if [1, n - 2].contains(&i) { 0.66 } else { 0.46 };
        for o in cfg.choose(&[1.0, -1.0][..], &[1.0][..]).iter().copied() {
            let x = if o > 0.0 { 0.0 } else { 0.17 };
            f.add(
                hh.cone(
                    b + v(x, 0.05, o * (w + 0.05)),
                    b + v(x, -0.05, o * (w - ll)),
                    cfg.pick(0.27, 0.42),
                    cfg.pick(0.09, 0.34),
                ),
                0.02,
            );
        }
    }
    // ears: long, pointed, cupped, swept out and back
    for s in [-1.0, 1.0] {
        let pp = [v(s * 1.6, 0.1, 0.1), v(s * 2.6, 0.45, 0.6), v(s * 3.7, 0.9, 1.35), v(s * 4.75, 1.35, 2.3)]
            .into_iter()
            .map(|p| hh.p(p))
            .collect::<Vec<_>>();
        let up = hh.r * v(-s * 0.15, -1.0, 0.35);
        ribbon(f, &pp, &[0.85, 1.12, 0.82, 0.38], cfg.pick(0.46, 0.7), up, 7);
        let cup = spline(
            &[v(s * 1.95, 0.2, 0.15), v(s * 2.7, 0.5, 0.6), v(s * 3.75, 0.92, 1.35)]
                .into_iter()
                .map(|p| hh.p(p) + up.unit() * cfg.pick(0.47, 0.76))
                .collect::<Vec<_>>(),
            6,
        );
        for (i, p) in cup.iter().copied().enumerate() {
            let r = 0.55 - 0.3 * i as f64 / (cup.len() as f64 - 1.0);
            f.sub(Ellipsoid(p, v(r, 0.2, r * 1.3), frame(cup[1] - cup[0], up)), 0.14);
        }
        f.add(hh.ell(v(s * 1.95, -0.25, -0.25), v(0.3, 0.3, 0.4), M3::ID), 0.1);
    }
}

/// Hair burning upward: tongues that rise from the scalp and are blown back, in layers.
fn flames(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let hh = &*HEAD;
    f.add(hh.ell(v(0.0, 1.1, 1.6), v(1.95, 1.9, 1.8), M3::ID), 0.35);
    f.add(hh.ell(v(0.0, 2.3, 2.7), v(1.25, 1.2, 1.6), rot(-32.0, 0.0, 0.0)), 0.5);
    let rows = cfg.choose(
        &[[1.0, 15.0, 2.7], [0.7, 11.0, 4.0], [0.34, 6.0, 4.7], [0.0, 1.0, 5.0]][..],
        &[[0.98, 10.0, 2.8], [0.6, 7.0, 4.2], [0.2, 3.0, 4.9]][..],
    );
    for &[lev, n, ll] in rows {
        for i in 0..n as usize {
            let a = 2.0 * PI * (i as f64 + 0.5 * modulo(n, 2.0)) / n + rng.uniform(-0.1, 0.1);
            let e = v(a.sin(), -a.cos(), 0.0);
            let fr = (-e[1]).max(0.0); // 1 at the forehead
            let root = v(1.85 * lev * e[0], 0.6 + 1.7 * lev * e[1], 1.3 + 1.1 * (1.0 - 0.9 * lev.powi(2)).sqrt() + 0.25 * fr);
            let ln = ll * rng.uniform(0.8, 1.25);
            let sg = if e[0] >= 0.0 { 1.0 } else { -1.0 }; // the tongues curl outward, then lick back in
            let side = v(a.cos(), a.sin(), 0.0) * sg * (if i / 2 % 2 == 0 { 1.0 } else { -1.0 });
            let w = 0.55 * rng.uniform(0.7, 1.2);
            let pp = vec![
                root - e * 0.4 - v(0.0, 0.0, 0.6),
                root + e * 0.5 + v(0.0, 0.08 * ln, 0.24 * ln) + side * w * 0.6,
                root + e * (0.4 + 0.5 * lev) + v(0.0, 0.3 * ln, 0.5 * ln) - side * w * 0.5,
                root + e * (0.4 + 0.6 * lev) * (1.0 - 0.4 * fr) + v(0.0, 0.52 * ln, 0.74 * ln) - side * w * 0.2,
                root + e * (0.4 + 0.9 * lev) * (1.0 - 0.8 * fr) + v(0.0, 0.62 * ln, 1.0 * ln) + side * w * 1.5,
            ];
            let r = 0.5 + 0.1 * ll;
            f.add(
                limb(
                    &pp.iter().copied().map(|p| hh.p(p)).collect::<Vec<_>>(),
                    &[r * 0.7, r, r * 0.85, (r * 0.55).max(cfg.pick(0.36, 0.55)), cfg.pick(0.29, 0.48)],
                    8,
                ),
                cfg.pick(0.06, 0.1),
            );
        }
    }
    // nape: ragged tongues run down between the shoulders
    let n = cfg.choose(9, 5);
    for lay in cfg.choose(&[0.0, 1.0][..], &[0.0][..]).iter().copied() {
        for i in 0..n - lay as usize {
            let x = ((i as f64 + 0.5 * lay) / (n as f64 - 1.0) - 0.5) * 2.0;
            let ll = rng.uniform(0.75, 1.3) * (1.0 - 0.3 * x.abs()) * (if lay != 0.0 { 0.72 } else { 1.0 });
            let o = 0.45 * lay + rng.uniform(0.0, 0.2);
            let w = 0.3 * (-1.0_f64).powf(i as f64);
            let pp = vec![
                hh.p(v(1.6 * x, 1.7 - 0.7 * x * x + o, 1.3)),
                hh.p(v(1.85 * x + w, 2.65 - 0.7 * x * x + o, 0.1)),
                hh.p(v(1.75 * x - w, 3.2 - 0.6 * x * x + o, -1.7 * ll)),
                hh.p(v(1.9 * x + 1.5 * w, 4.0 - 0.6 * x * x + o * 1.6, -3.3 * ll)),
            ];
            f.add(limb(&pp, &[0.5, 0.58, 0.46, cfg.pick(0.29, 0.5)], 7), 0.05);
        }
    }
}

/// Leaf with a midrib along the points P.
fn leaf(cfg: &Cfg, f: &mut Field, pp: &[V3], w: f64, t: f64, up: V3) {
    ribbon(f, &pp, &[w * 0.5, w * 0.95, w, w * 0.7, cfg.pick(0.31, 0.5)], t, up, 5);
    let cc = spline(pp, 5);
    let u = up.unit();
    f.add(
        limb(
            &cc[..cc.len() - 2].iter().copied().map(|p| p + u * t * 0.92).collect::<Vec<_>>(),
            &vec![cfg.pick(0.19, 0.26); cc.len() - 2],
            2,
        ),
        0.05,
    );
}

fn dress(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let ring = |a: f64, z: f64, r: f64| v((2.1 + r) * a.sin(), 0.4 - (1.72 + r) * a.cos(), z);
    for [z0, ll, n, o, r] in cfg
        .choose(&[[9.55, 3.4, 9.0, 0.0, 0.0], [9.9, 2.5, 9.0, 0.5, 0.38]][..], &[[9.7, 2.9, 9.0, 0.0, 0.15]][..])
        .iter()
        .copied()
    {
        for i in 0..n as usize {
            let a = 2.0 * PI * (i as f64 + o) / n + rng.uniform(-0.08, 0.08);
            let e = v(a.sin(), -a.cos(), 0.0);
            let ln = ll * rng.uniform(0.85, 1.15);
            let p = ring(a, z0, r);
            // lifted over the thighs in front, blown back behind
            let lift = 0.95 * (-e[1]).max(0.0) + 0.55 * e[0].abs();
            let tw = v(-e[1], e[0], 0.0) * rng.uniform(-0.35, 0.35);
            let pp = vec![
                p + v(0.0, 0.0, 0.25),
                p + e * (0.35 + 0.25 * lift) - v(0.0, 0.0, 0.28 * ln),
                p + e * (0.5 + 0.5 * lift) - v(0.0, 0.0, 0.55 * ln) + tw * 0.5,
                p + e * (0.55 + 0.7 * lift) + v(0.0, 0.25, -0.8 * ln) + tw,
                p + e * (0.75 + 0.75 * lift) + v(0.0, 0.45, -ln) + tw * 1.6,
            ];
            leaf(cfg, f, &pp, cfg.pick(1.0, 1.0), cfg.pick(0.35, 0.57), e + v(0.0, 0.0, 0.35));
        }
    }
    rope(cfg, f, &linspace(0.0, 2.0 * PI, 37).map(|t| ring(t, 10.0 + 0.12 * (2.0 * t).sin(), 0.18)).collect::<Vec<_>>(), 0.4);
    // necklace of seeds with jaguar teeth
    let n = cfg.choose(17, 9);
    for i in 0..n {
        let t = (i as f64 / (n as f64 - 1.0) - 0.5) * 2.0;
        let o = v(2.0 * t, -2.9 + 1.7 * t * t, 13.55 + 1.55 * t * t);
        let Some(s) = f.surface_point(v(o[0] * 0.6, -0.9, o[2]), v(o[0] * 0.35, -1.0, 0.12), 3.0) else { continue };
        f.add(Sphere(s + v(0.0, -0.08, 0.0), cfg.pick(0.29, 0.45)), 0.03);
        if i % cfg.choose(3, 2) == cfg.choose(2, 0) && t.abs() < 0.7 {
            f.add(
                limb(
                    &[s + v(0.0, -0.12, 0.0), s + v(0.05 * t, -0.3, -0.65), s + v(0.0, -0.1, -1.25)],
                    &[0.36, cfg.pick(0.33, 0.48), cfg.pick(0.27, 0.45)],
                    4,
                ),
                0.05,
            );
        }
    }
    // feathers tied round the upper arms
    for s in [-1.0, 1.0] {
        let d = (ELB[s] - SHO[s]).unit();
        let c = SHO[s] + d * 1.75;
        for o in cfg.choose(&[-0.2, 0.2][..], &[0.0][..]).iter().copied() {
            f.add(Ring(c + d * o, d.unit(), 0.78, cfg.pick(0.25, 0.42)), 0.03);
        }
        let rr = frame(d, v(0.0, 0.9, 0.3));
        for q in cfg.choose(&[-0.55_f64, 0.0, 0.55][..], &[-0.3, 0.45][..]).iter().copied() {
            let e = rr.0[1] * q.cos() + rr.0[0] * q.sin();
            let p = c + e * 0.75;
            leaf(
                cfg,
                f,
                &[
                    p,
                    p + e * 0.8 + v(0.0, 0.2, -0.3),
                    p + e * 1.4 + v(0.0, 0.35, -1.0),
                    p + e * 1.7 + v(0.0, 0.5, -1.9),
                    p + e * 1.7 + v(0.0, 0.6, -2.7),
                ],
                0.46,
                cfg.pick(0.35, 0.57),
                e + v(0.0, 0.0, 0.3),
            );
        }
    }
}

fn log(cfg: &Cfg, f: &mut Field, seed: u64) {
    let [a, b] = LOG;
    let d = b - a;
    let ll = d.len();
    let rr = frame(d, UP);
    let (n1, n2) = (Noise2::new(0.8, seed + 3), Noise2::new(0.35, seed + 4));
    let (deep, seam, saw, turns, split) =
        (cfg.pick(0.22, 0.15), cfg.pick(0.14, 0.08), cfg.pick(0.09, 0.07), 2.0 * PI / cfg.pick(0.52, 0.8), cfg.pick(0.12, 0.0));
    let fn_ = move |at: V3| {
        let p = rr.inv(at - a);
        let th = p[0].atan2(p[1]);
        let r = p[0].hypot(p[1]);
        let w = th * 2.6 + 0.35 * n1.at(p[2] * 0.4, th * 1.2); // bark: long plates split by furrows
        let g = (modulo(w * 1.45 + 0.25 * (p[2] * 0.9).sin(), 1.0) - 0.5).abs() * 2.0;
        let bark = (g * 1.7).clamp(0.0, 1.0) * deep + 0.07 * n2.at(th * 2.6, p[2] * 0.35);
        let cr = (modulo(p[2] / 1.9 + 0.5 * (w * 1.45).floor(), 1.0) - 0.5).abs() * 2.0;
        let bark = bark - (1.0 - cr / 0.12).clamp(0.0, 1.0) * seam;
        let side = r - (LOG_R - 0.12 + bark + 0.12 * (2.0 * th + p[2] * 0.3).sin());
        // sawn ends with rings; the bark stands a little proud of the wood
        let ring = if r < LOG_R - 0.35 { saw * (r * turns).cos() } else { 0.0 };
        let crack = if r < 1.9 { (1.0 - (p[0] * 0.8 + p[1] * 0.6).abs() / 0.14).clamp(0.0, 1.0) * split } else { 0.0 };
        let end = (if r < LOG_R - 0.3 { 0.14 } else { 0.0 }) + ring + crack;
        let cut = (p[2] - ll + end).max(-p[2] + end);
        // the axe's notch
        let up = p[0] * rr.0[0][2] + p[1] * rr.0[1][2];
        let notch = 1.35 - (p[2] - 2.9).abs() - (LOG_R - up) * 0.85;
        side.max(cut).max(notch * 0.75) * 0.8
    };
    let e = LOG_R + 0.7;
    f.add(Func(fn_, a.min(b) - v(0.2, e, e), a.max(b) + v(0.2, e, e)), 0.04);
}

fn ground(seed: u64, rt: f64) -> impl Prim {
    let (n1, n2, n3) = (Noise2::new(2.6, seed), Noise2::new(0.9, seed + 1), Noise2::new(0.4, seed + 2));
    let fn_ = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = (x * x + y * y).sqrt();
        let t = 0.38 + 0.2 * n1.at(x, y) + 0.12 * n2.at(x, y) + 0.05 * n3.at(x, y);
        // litter banked against the log
        let t = t + 0.7 * (-((y - across(x)) / 2.6).powi(4)).exp();
        let flat = (-(((x - ANK[-1.0][0]) / 1.5).powi(2) + ((y - ANK[-1.0][1] - 0.8) / 2.7).powi(2)).powi(2)).exp();
        let mut t = t * (1.0 - flat) + 0.45 * flat;
        for (cx, cy, rz) in [(-2.6_f64, 7.3_f64, 8.0_f64), (0.6, 9.0, -6.0)] {
            // tracks: heel to the front, toes behind
            let (c, s) = (rz.to_radians().cos(), rz.to_radians().sin());
            let (u, vv) = ((x - cx) * c + (y - cy) * s, -(x - cx) * s + (y - cy) * c);
            let mut m = ((u / 0.62).powi(2) + ((vv + 0.85) / 0.65).powi(2))
                .sqrt()
                .min(((u / 0.72).powi(2) + ((vv - 0.25) / 0.95).powi(2)).sqrt());
            for j in 0..5 {
                m = m.min(
                    ((u + 0.78 - 0.4 * j as f64).powi(2) + (vv - 1.72 + 0.1 * j as f64).powi(2)).sqrt()
                        / (if j > 0 { 0.21 } else { 0.29 }),
                );
            }
            t = t - 0.42 * ((1.15 - m) / 0.3).clamp(0.0, 1.0) + 0.12 * (-((m - 1.4) / 0.25).powi(2)).exp();
        }
        let t = t.max(0.05) * ((rt - r) / 1.1).clamp(0.0, 1.0).powf(0.5);
        (p[2] - t).max(-0.6 - p[2]).max((p[0] * p[0] + p[1] * p[1]).sqrt() - rt) * 0.75
    };
    Func(fn_, v(-rt, -rt, -0.7), v(rt, rt, 1.9))
}

fn tortoise(cfg: &Cfg, f: &mut Field) {
    let tt = Local { c: v(5.4, -7.2, 0.35), r: rot(0.0, 0.0, -62.0), s: 1.0 };
    let n = cfg.pick(1.0, 0.5);
    // scutes: distance to the nearest two of a set of centers
    let middle = [-1.45, -0.1, 1.25].map(|y| [0.0, y]);
    let sides = [-1.0, 1.0].iter().flat_map(|s| [-1.5, -0.45, 0.6, 1.6].map(|y| [s * 1.35, y]));
    let centers: Vec<[f64; 2]> = middle.into_iter().chain(sides).collect();
    let (at, turn) = (tt.c, tt.r);
    let shell = move |q: V3| {
        let p = turn.inv(q - at);
        let k = ((p[0] / 1.75).powi(2) + (p[1] / 2.3).powi(2) + ((p[2] - 0.55) / 1.75).powi(2)).sqrt();
        let (mut a, mut b) = (f64::MAX, f64::MAX);
        for c in &centers {
            let d = (p[0] - c[0]).hypot(p[1] - c[1]);
            (a, b) = if d < a { (d, a) } else { (a, b.min(d)) };
        }
        let g = n * (0.17 * (1.0 - (b - a) / 0.28).clamp(0.0, 1.0) - 0.12 * (1.0 - a / 0.65).clamp(0.0, 1.0));
        ((k - 1.0) * 1.6 + g).max(0.45 - p[2]) * 0.75
    };
    f.add(Func(shell, tt.c - V3::splat(2.6), tt.c + V3::splat(2.8)), 0.05);
    f.add(tt.ell(v(0.0, 0.0, 0.55), v(1.85, 2.4, 0.38), M3::ID), 0.08);
    f.add(tt.ell(v(0.0, 0.0, 0.3), v(1.35, 1.9, 0.5), M3::ID), 0.1);
    f.add(tt.cone(v(0.0, -1.9, 0.75), v(0.0, -2.9, 1.35), 0.5, 0.5), 0.15);
    f.add(tt.ell(v(0.0, -3.15, 1.45), v(0.55, 0.72, 0.5), M3::ID), 0.12);
    for s in [-1.0, 1.0] {
        if !cfg.fdm {
            f.sub(tt.sphere(v(s * 0.5, -3.35, 1.6), 0.14), 0.03);
        }
        for [y, dy] in [[-1.5, -0.75], [1.55, 0.6]] {
            f.add(tt.cone(v(s * 1.05, y, 0.6), v(s * 1.8, y + dy, 0.1), 0.56, 0.5), 0.12);
        }
    }
}

/// Clump of arching fronds with leaflets.
fn fern(cfg: &Cfg, f: &mut Field, c: V3, a0: f64, n: usize, ll: f64, rng: &mut Rng) {
    let r = cfg.pick(0.36, 0.57);
    for i in 0..n {
        let a = a0 + i as f64 * 3.5 / (n as f64 - 1.0) + rng.uniform(-0.1, 0.1); // away from the log
        let e = v(a.cos(), a.sin(), 0.0);
        let ln = ll * rng.uniform(0.85, 1.1);
        let bend = [
            c,
            c + e * 0.25 * ln + v(0.0, 0.0, 0.6 * ln),
            c + e * 0.65 * ln + v(0.0, 0.0, 0.78 * ln),
            c + e * ln + v(0.0, 0.0, 0.45 * ln),
        ];
        let pp = spline(&bend, 5).into_iter().map(|p| strips::inside(p, 11.0)).collect::<Vec<_>>();
        for (p, q) in pp.windows(2).map(|w| (w[0], w[1])) {
            f.add(Cone(p, q, r, r), 0.04);
        }
        let s = e.cross(v(0.0, 0.0, 1.0));
        if cfg.fdm {
            ribbon(f, &[pp[4], pp[8], pp[12], pp[pp.len() - 1]], &[0.7, 1.1, 0.95, 0.57], 0.6, v(0.0, 0.0, 1.0) + e * 0.4, 3);
            continue;
        }
        for j in (3..pp.len() - 1).step_by(2) {
            let w = 1.45 * (PI * (j as f64 - 1.0) / (pp.len() as f64 + 0.5)).sin();
            let t = (pp[j + 1] - pp[j - 1]).unit();
            for k in [-1.0, 1.0] {
                f.add(
                    Cone(pp[j], strips::inside(pp[j] + s * k * w + t * 0.45 * w - v(0.0, 0.0, 0.18 * w), 11.1), 0.33, 0.3),
                    0.04,
                );
            }
        }
    }
}

fn litter(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    // bracket fungi on the front of the log
    for V3([x, z, r]) in cfg
        .choose(
            &[v(-7.6, 2.6, 1.1), v(-6.6, 1.7, 0.85), v(6.6, 3.0, 1.15), v(7.8, 2.0, 0.95)][..],
            &[v(-7.4, 2.4, 1.2), v(7.0, 2.6, 1.3)][..],
        )
        .iter()
        .copied()
    {
        let y = across(x) - (LOG_R.powi(2) - (z - 2.2).powi(2)).sqrt();
        f.add(Ellipsoid(v(x, y, z), v(r * 1.15, r, cfg.pick(0.38, 0.57)), rot(8.0, 0.0, 0.0)), 0.08);
        f.add(Ellipsoid(v(x, y + 0.2, z + 0.3), v(r * 0.75, r * 0.6, 0.3), rot(8.0, 0.0, 0.0)), 0.06);
    }
    // liana wound over the trunk
    let mut pp = Vec::new();
    for t in linspace(0.0, 1.0, 15) {
        let x = 8.6 - 3.6 * t;
        let yc = across(x);
        let a = -2.0 + 4.6 * t;
        pp.push(v(x, yc + (LOG_R + 0.18) * a.sin(), 2.25 + (LOG_R + 0.18) * a.cos()));
    }
    f.add(limb(&pp, &vec![cfg.pick(0.42, 0.57); pp.len()], 3), 0.06);
    // stump of a branch on the back
    f.add(limb(&[v(-5.4, 4.2, 3.8), v(-6.0, 5.8, 5.4), v(-6.2, 6.5, 6.6)], &[0.95, 0.72, 0.62], 5), 0.35);
    splinters(cfg, f, v(-6.2, 6.5, 6.5), v(-0.1, 0.35, 1.0).unit(), cfg.choose(5, 3));
    // bottle of cachaca, corked, and a coil of rope tobacco
    let bb = Local { c: v(1.6, -3.9, 1.0), r: rot(-82.0, 0.0, 118.0), s: 1.0 };
    f.add(bb.cone(v(0.0, 0.0, -0.9), v(0.0, 0.0, 1.2), 0.82, 0.82), 0.05);
    f.add(bb.cone(v(0.0, 0.0, 1.2), v(0.0, 0.0, 2.2), 0.8, 0.45), 0.12);
    f.add(bb.cone(v(0.0, 0.0, 2.2), v(0.0, 0.0, 3.1), cfg.pick(0.4, 0.57), cfg.pick(0.4, 0.57)), 0.03);
    f.add(Ring(bb.p(v(0.0, 0.0, 2.95)), bb.r.0[2].unit(), 0.4, cfg.pick(0.2, 0.3)), 0.03);
    if !cfg.fdm {
        for z in [-0.75, 1.05] {
            f.add(Ring(bb.p(v(0.0, 0.0, z)), bb.r.0[2].unit(), 0.8, 0.13), 0.03);
        }
    }
    let c = v(-7.6, -4.2, 0.62);
    let cc = linspace(0.0, 4.0 * PI, 45)
        .map(|t| c + v((0.6 + 0.115 * t) * t.cos(), (0.6 + 0.115 * t) * t.sin(), 0.05 * (3.0 * t).sin()))
        .collect::<Vec<_>>();
    rope(cfg, f, &[cc.clone(), vec![cc[cc.len() - 1] + v(0.1, 1.0, -0.1)]].concat(), cfg.pick(0.42, 0.5));
    rope(
        cfg,
        f,
        &linspace(1.0, 7.5, 25).map(|t| c + v(1.05 * t.cos(), 1.05 * t.sin(), 0.62 - 0.03 * t)).collect::<Vec<_>>(),
        cfg.pick(0.42, 0.5),
    );
    // fallen leaves
    for [x, y, a, s] in [
        [-6.0_f64, -8.0_f64, 40.0_f64, 1.1_f64],
        [0.6, -8.4, -35.0, 1.05],
        [8.9, -3.4, 80.0, 1.05],
        [-9.8, -1.0, 100.0, 1.0],
        [-6.9, 8.0, -50.0, 1.0],
        [-1.6, -8.0, 160.0, 0.8],
    ] {
        let q = a.to_radians();
        let e = v(q.cos(), q.sin(), 0.0);
        let c = v(x, y, 0.55);
        leaf(
            cfg,
            f,
            &[c - e * 1.3 * s + v(0.0, 0.0, 0.15), c - e * 0.6 * s, c, c + e * 0.7 * s, c + e * 1.4 * s + v(0.0, 0.0, 0.2)],
            0.68 * s,
            cfg.pick(0.35, 0.57),
            v(0.1, 0.05, 1.0),
        );
    }
    fern(cfg, f, v(6.4, 7.0, 0.3), -0.2, cfg.choose(5, 4), 3.9, rng);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1560;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.08, 0.09));
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-11.7, -11.7, -0.7), v(11.7, 11.7, 28.5), h);
    body(cfg, &mut f);
    for s in [-1.0, 1.0] {
        foot(cfg, &mut f, s);
    }
    if !cfg.fdm {
        // skin
        let nz = Noise3::new(0.6, seed + 7);
        f.ripple(0.3, |p| 0.02 * nz.at(p));
    }
    head(cfg, &mut f);
    dress(cfg, &mut f, &mut rng);
    flames(cfg, &mut f, &mut rng);
    axe(cfg, &mut f);
    for s in [-1.0, 1.0] {
        fist(cfg, &mut f, s);
    }
    f.map(|_, d| d - cfg.pick(0.0, 0.07)); // FDM: the whole figure grows a little (tips, fingers, lids)
    f.add(ground(seed, r_top - 0.2), 0.0);
    log(cfg, &mut f, seed);
    litter(cfg, &mut f, &mut rng);
    tortoise(cfg, &mut f);
    let head_top = HEAD.p(v(0.0, 0.3, 2.5))[2];
    f.fill_voids();
    f.map(|p, d| d.max(((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.05)).max(-0.6 - p[2])));
    let mut m = f.to_solid()?;
    if !cfg.draft {
        m = m.simplify(0.01);
    }
    let m = bevel_base(diam, cfg).union(&m.translate(0.0, 0.0, hh));
    let m = largest(m);
    figure(m, &[("head_top", head_top)])
}
