//! Bone Golem, Large, 50 mm base: the dead of a whole catacomb, raised as one body, tearing itself out of the wall they were stacked in.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, UP, V3, interp, linspace, modulo, rot, v};
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::monster::num::Cubic;
use crate::kits::monster::yokai::{self, SKEW, axes, lay, on};
use crate::kits::undead::speaking_skull;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

static PEL: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.6, 5.0, 17.6), r: rot(16.0, 0.0, 10.0), s: 1.0 });
static CH: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.4, -0.4, 27.2), r: rot(34.0, -5.0, -4.0), s: 1.0 });
static HD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.7, -10.6, 32.2), r: rot(12.0, 6.0, -8.0), s: 1.75 });
static SH_R: LazyLock<V3> = LazyLock::new(|| CH.p(v(-9.2, 0.6, 5.2)));
const EL_R: V3 = v(-17.8, 3.2, 34.6);
const WR_R: V3 = v(-16.6, -4.0, 42.4);
static SH_L: LazyLock<V3> = LazyLock::new(|| CH.p(v(9.2, 0.6, 5.0)));
const EL_L: V3 = v(17.0, -3.6, 20.6);
const WR_L: V3 = v(13.8, -10.6, 10.4);
const FIST: V3 = v(13.0, -12.4, 4.6);
static HIP_R: LazyLock<V3> = LazyLock::new(|| PEL.p(v(-4.2, -0.6, -0.8)));
const KN_R: V3 = v(-9.6, -5.6, 13.2);
const AN_R: V3 = v(-9.4, -2.6, 3.4);
static HIP_L: LazyLock<V3> = LazyLock::new(|| PEL.p(v(4.2, 0.0, -0.8)));
const KN_L: V3 = v(8.6, 3.0, 10.6);
const AN_L: V3 = v(8.6, 12.0, 4.6);
/// Frame of a skull at c that looks along n.
fn facing(c: V3, n: V3, s: f64, up: V3, roll: f64) -> Local {
    let n = n.unit();
    let up = if n.dot(up.unit()).abs() < 0.95 { up } else { v(0.0, -1.0, 0.1) };
    let z = (up - n * up.dot(n)).unit();
    let rr = M3([(-n).cross(z), -n, z]);
    Local { c, r: rr * rot(0.0, roll, 0.0), s }
}

/// A thigh or shin bone: waisted shaft with a pair of knuckles at each end (or a claw at b).
fn long_bone(cfg: &Cfg, f: &mut Field, a: V3, b: V3, r: f64, k: f64, claw: bool) {
    let r = r.max(cfg.pick(0.36, 0.62));
    let d = b - a;
    let ll = d.len();
    let mm = axes(d, SKEW);
    f.add(limb(&[a, a + d * 0.25, a + d * 0.75, b], &[r * 1.2, r * 0.92, r * 0.92, if claw { 0.3 } else { r * 1.2 }], 4), k);
    for (e, s) in [(a, 1.0), (b, -1.0)] {
        if claw && s < 0.0 {
            continue;
        }
        for q in [-1.0, 1.0] {
            f.add(
                Ellipsoid(e + mm.0[0] * q * r * 0.8 + mm.0[2] * s * (0.2 * r).min(ll / 9.0), v(r * 1.05, r * 1.25, r * 1.2), mm),
                0.08,
            );
        }
    }
}

/// Limb of n long bones laid round a core from a (radius r0) to b (r1), with shorter ones wedged on top.
fn sheaf(cfg: &Cfg, f: &mut Field, a: V3, b: V3, [r0, r1]: [f64; 2], rng: &mut Rng, n: usize, r: f64) {
    let (twist, core) = (0.35, 0.86);
    let mm = axes(b - a, SKEW);
    let (n, r) = if cfg.fdm { (((n as f64 * 0.72) as usize).max(5), r * 1.12) } else { (n, r) };
    f.add(limb(&[a, b], &[r0 * core, r1 * core], 3), 0.3);
    let at = |t: f64, w: f64, lift: f64| {
        let q = (r0 + (r1 - r0) * t) * (1.0 + 0.1 * (PI * t).sin()) + lift;
        a + (b - a) * t + (mm.0[0] * w.cos() + mm.0[1] * w.sin()) * q
    };
    for i in 0..n {
        let w = 2.0 * PI * i as f64 / n as f64 + rng.uniform(-0.12, 0.12);
        let (t0, t1) = (rng.uniform(-0.06, 0.12), rng.uniform(0.88, 1.06));
        long_bone(
            cfg,
            f,
            at(t0, w, 0.0),
            at(t1, w + twist * rng.uniform(0.5, 1.3), 0.0),
            r * rng.uniform(0.85, 1.1),
            0.06,
            false,
        );
    }
    for i in 0..n / 2 {
        let w = 2.0 * PI * (i as f64 + 0.5) / (n / 2) as f64 + rng.uniform(-0.3, 0.3);
        let t0 = rng.uniform(0.05, 0.45);
        long_bone(cfg, f, at(t0, w, 0.45), at(t0 + rng.uniform(0.38, 0.5), w - 0.5, 0.45), r * 0.75, 0.06, false);
    }
}

/// Rope wound round a limb at t, laid on its surface.
fn rope(cfg: &Cfg, f: &mut Field, a: V3, b: V3, t: f64, r: f64, turns: usize) {
    let d = (b - a).unit();
    let mm = axes(d, SKEW);
    let q = cfg.pick(0.36, 0.55);
    for j in 0..turns {
        let o = a + (b - a) * t + d * (j as f64 - (turns as f64 - 1.0) / 2.0) * q * 1.75;
        let mut pp = Vec::new();
        for w in linspace(0.0, 2.0 * PI, 25) {
            let u = mm.0[0] * w.cos() + mm.0[1] * w.sin();
            let p = f.surface_point(o + d * 0.12 * (w + j as f64).sin(), u, r + 2.2);
            pp.push(p.map_or(r, |p| (p - o).dot(u)));
        }
        pp.pop();
        for _ in 0..12 {
            // a taut rope spans the hollows
            let was = pp.clone();
            for i in 0..24 {
                pp[i] = was[i].max(0.5 * (was[(i + 23) % 24] + was[(i + 1) % 24]));
            }
        }
        pp.push(pp[0]);
        f.add(
            limb(
                &linspace(0.0, 2.0 * PI, 25)
                    .zip(pp.iter().copied())
                    .map(|(w, p)| o + (mm.0[0] * w.cos() + mm.0[1] * w.sin()) * (p + 0.1))
                    .collect::<Vec<_>>(),
                &vec![q; 25],
                2,
            ),
            0.06,
        );
    }
}

/// Skulls packed round c, looking outward.
fn skulls(cfg: &Cfg, f: &mut Field, c: V3, r: f64, dirs: &[V3], s: f64, rng: &mut Rng) {
    f.add(Sphere(c, r * 0.9), 0.3);
    for n in dirs.iter().copied() {
        let n = n.unit();
        f.apply_ops(&speaking_skull(cfg, &facing(c + n * r, n, s * rng.uniform(0.94, 1.06), UP, rng.uniform(-22.0, 22.0))));
    }
}

fn pelvis(f: &mut Field) {
    f.add(PEL.ell(v(0.0, 1.0, 0.0), v(3.4, 2.4, 2.6), M3::ID), 0.3);
    for s in [-1.0, 1.0] {
        f.add(PEL.ell(v(s * 3.6, 0.6, 1.8), v(3.3, 1.0, 3.2), rot(-12.0, s * 28.0, s * 34.0)), 0.5); // wing
        f.sub(PEL.ell(v(s * 3.6, -1.1, 2.3), v(2.2, 1.1, 2.1), rot(-12.0, s * 28.0, s * 34.0)), 0.3);
        // crest
        f.add(
            limb(
                &[v(s * 0.9, 1.6, 3.4), v(s * 3.2, 1.5, 4.9), v(s * 5.6, 0.0, 4.3), v(s * 6.4, -1.9, 2.4)]
                    .into_iter()
                    .map(|q| PEL.p(q))
                    .collect::<Vec<_>>(),
                &[0.6, 0.75, 0.8, 0.7],
                6,
            ),
            0.25,
        );
        // pubic arch
        f.add(
            limb(
                &[v(s * 4.6, -1.2, -0.4), v(s * 2.3, -2.6, -1.6), v(0.0, -2.9, -1.9)]
                    .into_iter()
                    .map(|q| PEL.p(q))
                    .collect::<Vec<_>>(),
                &[1.1, 0.8, 0.8],
                5,
            ),
            0.3,
        );
        f.add(
            limb(
                &[v(s * 4.2, 0.4, -1.2), v(s * 2.6, 0.3, -3.6), v(s * 1.0, -2.2, -2.4)]
                    .into_iter()
                    .map(|q| PEL.p(q))
                    .collect::<Vec<_>>(),
                &[1.0, 0.85, 0.7],
                5,
            ),
            0.3,
        );
        f.add(PEL.sphere(v(s * 4.2, -0.3, -0.8), 2.3), 0.4);
        for z in [2.2, 0.9, -0.4] {
            // holes of the sacrum
            f.sub(PEL.sphere(v(s * 1.25, 3.35 - 0.12 * z * z, z), 0.42), 0.2);
        }
        for a in [-20.0_f64, 12.0, 40.0] {
            // flutes of the wing, behind
            let u = a.to_radians();
            f.sub(
                limb(
                    &[PEL.p(v(s * 2.9, 2.35, 0.9)), PEL.p(v(s * (2.9 + 2.4 * u.cos()), 1.6, 1.6 + 2.4 * u.sin() + 0.8))],
                    &[0.15, 0.32],
                    3,
                ),
                0.3,
            );
        }
    }
}

fn backbone(cfg: &Cfg, f: &mut Field) {
    let pp = [
        PEL.p(v(0.0, 1.4, 0.0)),
        PEL.p(v(0.0, 1.6, 3.4)),
        CH.p(v(0.0, 3.6, -5.6)),
        CH.p(v(0.0, 5.2, 0.0)),
        CH.p(v(0.0, 4.6, 5.0)),
        HD.p(v(0.0, 1.9, 0.2)),
    ];
    let mut u = vec![0.0];
    for w in pp.windows(2) {
        u.push(u[u.len() - 1] + (w[1] - w[0]).len());
    }
    let total = u[u.len() - 1];
    let curve = Cubic::new(&u, &pp);
    f.add(limb(&pp, &vec![1.7; 6], 6), 0.3);
    let n = cfg.choose(15, 11);
    for i in 0..n {
        let q = total * (0.06 + 0.86 * i as f64 / (n as f64 - 1.0));
        let (c, t) = (curve.at(q), curve.slope(q));
        let t = t.unit();
        let back = v(1.0, 0.0, 0.0).cross(t).unit();
        let back = if back[1] + back[2] > 0.0 { back } else { -back };
        let side = back.cross(t);
        let mm = M3([side, back, t]);
        f.add(Ellipsoid(c, v(2.15, 1.9, 0.78), mm), 0.1);
        let h = 2.6 + 2.2 * (PI * (i as f64 / (n as f64 - 1.0) * 1.05).min(1.0)).sin().powf(1.3);
        f.add(FlatCone::new(c + back * 1.2, c + back * (1.6 + h) - t * 1.1, 0.95, 0.5, cfg.pick(0.8, 1.3), t).rounded(0.25), 0.2);
        for s in [-1.0, 1.0] {
            f.add(Cone(c + side * s * 1.2, c + side * s * 3.0 + back * 0.7, 0.75, cfg.r_feature(0.45)), 0.15);
        }
    }
}

fn chest(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    f.add(CH.ell(v(0.0, 1.4, -0.2), cfg.choose(v(4.9, 3.9, 6.0), v(5.7, 4.8, 6.4)), M3::ID), 0.3);
    for (x, y, z, n, s) in [
        (-2.6, -2.2, 3.0, v(-0.5, -1.0, 0.1), 1.0),
        (1.7, -2.6, 3.2, v(0.25, -1.0, 0.0), 1.0),
        (-0.6, -3.0, -0.4, v(-0.1, -1.0, -0.1), 1.05),
        (3.8, -1.2, -0.2, v(0.9, -0.8, 0.0), 0.95),
        (-4.2, -1.0, -0.8, v(-1.0, -0.7, 0.0), 0.95),
        (1.9, -2.0, -3.7, v(0.3, -1.0, -0.2), 0.95),
        (-2.2, -1.8, -4.0, v(-0.4, -1.0, -0.2), 0.95),
    ] {
        f.apply_ops(&speaking_skull(cfg, &facing(CH.p(v(x, y, z)), CH.r * n, s, CH.r * UP, rng.uniform(-18.0, 18.0))));
    }
    let n = cfg.choose(6, 5);
    for i in 0..n {
        let z = 5.4 - 10.6 * i as f64 / (n as f64 - 1.0);
        let w = 7.6 - 0.07 * (z - 0.6).powi(2);
        for s in [-1.0, 1.0] {
            let mut pp = vec![
                v(s * 0.8, 5.0, z + 1.0),
                v(s * w * 0.62, 4.6, z + 0.9),
                v(s * w, 1.2, z - 0.2),
                v(s * w * 0.92, -2.8, z - 1.4),
                v(s * w * 0.55, -5.6, z - 1.9),
            ];
            pp.extend(if i < n - 2 { vec![v(s * 0.7, -6.5, z - 1.4)] } else { Vec::new() });
            let r = cfg.pick(0.72, 0.85);
            f.add(
                limb(
                    &pp.iter().copied().map(|q| CH.p(q)).collect::<Vec<_>>(),
                    &[r * 1.2, r * 1.1, r, r, r * 0.95, r * 1.1][..pp.len()],
                    8,
                ),
                0.12,
            );
        }
    }
    // breastbone
    f.add(limb(&[CH.p(v(0.0, -6.3, 5.4)), CH.p(v(0.0, -6.8, 1.0)), CH.p(v(0.0, -6.2, -3.6))], &[1.25, 0.95, 0.75], 5), 0.15);
    for z in [4.6, 2.4, 0.2, -2.0] {
        f.add(CH.ell(v(0.0, -6.9, z), v(1.15, 0.6, 0.75), M3::ID), 0.12);
    }
    for (s, sh) in [(-1.0, *SH_R), (1.0, *SH_L)] {
        long_bone(cfg, f, CH.p(v(s * 1.2, -6.0, 6.0)), sh + CH.r * v(-s * 1.0, -2.6, 0.6), 1.0, 0.06, false);
        f.add(CH.ell(v(s * 5.6, 4.7, 3.0), v(2.9, 0.8, 4.2), rot(6.0, s * 16.0, -s * 22.0)), 0.3); // shoulder blade
        f.add(
            limb(
                &[v(s * 3.4, 5.7, 6.4), v(s * 3.3, 6.0, 3.0), v(s * 4.4, 5.4, -0.8), v(s * 6.6, 4.4, 0.6), v(s * 8.2, 3.4, 4.6)]
                    .into_iter()
                    .map(|q| CH.p(q))
                    .collect::<Vec<_>>(),
                &[0.55, 0.6, 0.65, 0.6, 0.7],
                7,
            ),
            0.25,
        );
        for q in [v(4.6, 5.7, 1.2), v(5.6, 5.2, 2.4)] {
            // grooves of old muscle
            f.sub(
                limb(&[CH.p(v(s * q[0], q[1] + 0.35, q[2])), CH.p(v(s * (q[0] + 1.6), q[1] - 0.3, q[2] + 1.5))], &[0.35, 0.2], 3),
                0.2,
            );
        }
        for (y, z) in [(1.6, 6.8), (-0.8, 6.9), (-2.6, 6.6)] {
            // bones bridging neck and shoulder
            long_bone(cfg, f, CH.p(v(s * 1.2, y + 0.9, z)), sh + CH.r * v(-s * 0.6, y * 0.7, 1.6), 0.72, 0.06, false);
        }
        f.add(
            limb(&[CH.p(v(s * 2.8, 5.4, 3.4)), CH.p(v(s * 5.8, 5.9, 5.0)), CH.p(v(s * 8.6, 3.0, 6.2))], &[0.6, 0.85, 1.0], 5),
            0.25,
        );
        f.add(limb(&[CH.p(v(s * 3.0, 2.0, 3.8)), sh], &[2.8, 2.6], 3), 0.5);
    }
}

/// The great skull: jaw hinged wide open, tusks, a split brow and ringed horns.
fn head(cfg: &Cfg, f: &mut Field) {
    let ll = *HD;
    let lb = |pp: &[V3], q: &[f64]| {
        limb(
            &pp.iter().copied().map(|vv| ll.p(vv)).collect::<Vec<_>>(),
            &q.iter().copied().map(|vv| vv * ll.s).collect::<Vec<_>>(),
            6,
        )
    };
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.4, 0.75), v(1.68, 1.95, 1.6), M3::ID), 0.3),
        add(ll.ell(v(0.0, -0.7, 0.35), v(1.3, 1.05, 1.05), M3::ID), 0.4),
        add(ll.ell(v(0.0, -1.25, -0.75), v(0.88, 0.8, 0.62), M3::ID), 0.3),
        add(ll.ell(v(0.0, 0.5, -0.9), v(0.95, 0.9, 1.0), M3::ID), 0.5),
    ];
    for s in [-1.0, 1.0] {
        // scowling brow jaw
        ops.push(sub(ll.ell(v(s * 1.8, -0.6, 0.4), v(0.42, 0.7, 0.75), M3::ID), 0.25));
        ops.push(add(lb(&[v(s * 0.12, -1.72, 0.42), v(s * 0.7, -1.68, 0.78), v(s * 1.35, -1.0, 0.98)], &[0.24, 0.3, 0.24]), 0.2));
        ops.push(add(
            lb(
                &[v(s * 0.7, -1.62, -0.45), v(s * 1.25, -1.2, -0.42), v(s * 1.62, -0.35, -0.22), v(s * 1.6, 0.5, -0.1)],
                &[0.27, 0.33, 0.25, 0.25],
            ),
            0.15,
        ));
        ops.push(add(
            lb(
                &[
                    v(s * 1.42, 0.35, -0.45),
                    v(s * 1.38, 0.3, -1.7),
                    v(s * 1.12, -0.35, -2.75),
                    v(s * 0.7, -1.35, -3.3),
                    v(0.0, -1.75, -3.42),
                ],
                &[0.34, 0.42, 0.42, 0.4, 0.46],
            ),
            0.2,
        ));
    }
    ops.push(add(ll.ell(v(0.0, -0.2, -2.7), v(0.95, 1.0, 0.45), rot(28.0, 0.0, 0.0)), 0.25));
    ops.push(add(lb(&[v(0.0, 0.9, -0.6), v(0.0, 0.6, -2.4)], &[0.85, 0.7]), 0.3));
    for s in [-1.0, 1.0] {
        ops.push(sub(ll.ell(v(s * 0.72, -1.65, 0.12), v(0.5, 0.75, 0.46), rot(0.0, s * 16.0, 0.0)), 0.12));
        ops.push(sub(ll.cone(v(s * 0.7, -1.4, 0.1), v(s * 0.6, -0.4, 0.1), 0.4, 0.26), 0.08));
        ops.push(sub(ll.cone(v(s * 0.18, -2.15, -0.62), v(s * 0.04, -1.5, -0.16), 0.2, 0.13), 0.05));
    }
    f.apply_ops(&ops);
    let r = cfg.pick(0.17, 0.27);
    for &x in cfg.choose(&[-0.75_f64, -0.45, -0.15, 0.15, 0.45, 0.75][..], &[-0.66, -0.22, 0.22, 0.66]) {
        let big = x.abs() > 0.6;
        let y = -1.98 + 0.55 * x * x;
        f.add(
            ll.cone(
                v(x, y, -1.05),
                v(x * 1.02, y - 0.05, if big { -1.95 } else { -1.55 }),
                r * (if big { 1.35 } else { 1.0 }),
                r * (if big { 0.75 } else { 0.9 }),
            ),
            0.04,
        );
        let yl = -1.78 + 0.6 * x * x;
        f.add(
            ll.cone(
                v(x * 0.95, yl, -3.15),
                v(x, yl - 0.06, if big { -2.35 } else { -2.75 }),
                r * (if big { 1.35 } else { 1.0 }),
                r * (if big { 0.75 } else { 0.9 }),
            ),
            0.04,
        );
    }
    let mut cr = |pp: &[V3], w: &[f64]| {
        let line = pp.iter().map(|&q| on(f, ll.p(v(0.0, 0.4, 0.75)), ll.r * q, 0.0, 6.0)).collect::<Vec<_>>();
        f.sub(limb(&line, w, 3), 0.05);
    };
    cr(
        &[
            v(-0.5, -1.0, 0.42),
            v(-0.56, -1.0, 0.6),
            v(-0.4, -1.0, 0.72),
            v(-0.46, -1.0, 0.95),
            v(-0.2, -0.8, 1.05),
            v(-0.14, -0.5, 1.2),
        ],
        &[0.26, 0.24, 0.24, 0.2, 0.18, 0.08],
    );
    cr(&[v(-0.46, -1.0, 0.95), v(-0.75, -0.8, 1.05), v(-0.95, -0.7, 1.0)], &[0.18, 0.14, 0.08]);
    if !cfg.fdm {
        // suture over the crown
        cr(
            &(0..12)
                .map(|i| v(if i % 2 == 0 { 0.09 } else { -0.09 }, 0.1 + 0.12 * f64::from(i), 1.2 - 0.1 * f64::from(i)))
                .collect::<Vec<_>>(),
            &[0.1; 12],
        );
    }
    for s in [-1.0, 1.0] {
        let pp =
            [v(s * 1.2, 0.3, 1.5), v(s * 2.7, 0.4, 1.9), v(s * 3.9, -0.3, 2.5), v(s * 4.3, -1.6, 3.5), v(s * 3.7, -2.6, 4.7)]
                .into_iter()
                .map(|q| ll.p(q))
                .collect::<Vec<_>>();
        f.add(limb(&pp, &[1.45, 1.3, 1.0, 0.75, cfg.pick(0.32, 0.55)], 8), 0.3);
        for t in linspace(0.2, 1.9, cfg.choose(7, 4)) {
            // growth rings
            let i = (t as usize).min(3);
            let c = pp[i] + (pp[i + 1] - pp[i]) * (t - i as f64);
            f.add(
                Ring(
                    c,
                    (pp[i + 1] - pp[i]).unit(),
                    interp(t, &[0.0, 1.0, 2.0, 3.0, 4.0], &[1.45, 1.3, 1.0, 0.75, 0.4]) - 0.05,
                    0.27,
                ),
                0.12,
            );
        }
    }
}

/// Open claw of long bones: d runs from the wrist to the fingers, palm is the way the palm looks.
fn claw_hand(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, palm: V3) {
    let d = d.unit();
    let palm = (palm - d * palm.dot(d)).unit();
    let side = d.cross(palm);
    f.add(Ellipsoid(wr + d * 1.6, v(3.0, 1.6, 2.6), M3([side, palm, d])), 0.4);
    for i in 0..4 {
        let x = i as f64 - 1.5;
        let q = wr + side * x * 1.15 + d * 0.6;
        let out = (d + side * x * 0.24).unit();
        let (mut p, mut a) = (q, (-8.0_f64).to_radians());
        for (j, [ll, r]) in [[4.2, 0.82], [3.9, 0.74], [3.4, 0.66], [3.0, 0.6]].into_iter().enumerate() {
            let vv = out * a.cos() + palm * a.sin();
            long_bone(cfg, f, p, p + vv * ll, r, 0.06, j == 3);
            p = p + vv * (ll + 0.1);
            a += ([26.0, 34.0, 30.0, 0.0][j] + 4.0 * x.abs()).to_radians();
        }
    }
    let (mut p, mut vv) = (wr + side * 2.0 + d * 0.4, (side * 1.0 + d * 0.45 + palm * 0.45).unit());
    for (j, [ll, r]) in [[3.6, 0.85], [3.2, 0.74], [2.9, 0.62]].into_iter().enumerate() {
        long_bone(cfg, f, p, p + vv * ll, r, 0.06, j == 2);
        p = p + vv * (ll + 0.1);
        vv = (vv + d * 0.45 + palm * 0.3).unit();
    }
}

fn foot(cfg: &Cfg, f: &mut Field, an: V3, yaw: f64) {
    let ff = rot(0.0, 0.0, yaw) * v(0.0, -1.0, 0.0);
    f.add(limb(&[an, v(an[0], an[1], 1.6) + ff * 0.6], &[2.0, 2.0], 3), 0.4);
    f.add(Ellipsoid(v(an[0], an[1], 1.2) - ff * 2.0, v(1.7, 1.9, 1.6), M3::ID), 0.4);
    for i in 0..4 {
        let w = rot(0.0, 0.0, yaw + (f64::from(i) - 1.5) * 19.0) * v(0.0, -1.0, 0.0);
        let c = v(an[0], an[1], 0.0);
        long_bone(cfg, f, c + w * 1.2 + v(0.0, 0.0, 2.0), c + w * 4.6 + v(0.0, 0.0, 1.25), 0.85, 0.06, false);
        long_bone(cfg, f, c + w * 4.8 + v(0.0, 0.0, 1.2), c + w * 7.4 + v(0.0, 0.0, 0.45), 0.72, 0.06, true);
    }
}

fn limbs(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    // raised arm
    sheaf(cfg, f, *SH_R, EL_R, [2.6, 2.1], rng, 9, 0.72);
    sheaf(cfg, f, EL_R, WR_R, [2.2, 2.7], rng, 10, 0.68);
    f.add(Sphere(EL_R, 2.4), 0.3);
    // planted arm
    sheaf(cfg, f, *SH_L, EL_L, [2.7, 2.3], rng, 9, 0.74);
    sheaf(cfg, f, EL_L, WR_L, [2.4, 3.1], rng, 11, 0.7);
    f.add(Sphere(EL_L, 2.5), 0.3);
    // legs
    sheaf(cfg, f, *HIP_R, KN_R, [3.0, 2.3], rng, 10, 0.78);
    sheaf(cfg, f, KN_R, AN_R, [2.3, 1.8], rng, 9, 0.7);
    sheaf(cfg, f, *HIP_L, KN_L, [3.0, 2.3], rng, 10, 0.78);
    sheaf(cfg, f, KN_L, AN_L, [2.3, 2.2], rng, 9, 0.7);
    f.add(Sphere(KN_L, 2.4), 0.3);
    f.add(Sphere(KN_R, 2.2), 0.3);
    for [e, u] in [[EL_R, v(-0.5, 0.8, -0.5)], [EL_L, v(0.7, 0.7, -0.1)]] {
        // elbow knobs
        f.add(Ellipsoid(e + u.unit() * 1.8, v(1.3, 1.3, 1.3), M3::ID), 0.3);
    }
    rope(cfg, f, EL_R, WR_R, 0.72, 3.3, 3);
    rope(cfg, f, EL_L, WR_L, 0.55, 3.4, 3);
    rope(cfg, f, *HIP_R, KN_R, 0.62, 3.2, 3);
    rope(cfg, f, KN_R, AN_R, 0.62, 2.8, 2);
    f.apply_ops(&speaking_skull(cfg, &facing(KN_R + v(-0.3, -2.1, 0.5), v(-0.25, -1.0, 0.15), 1.15, UP, 0.0)));
    f.apply_ops(&speaking_skull(cfg, &facing(KN_L + v(1.6, -1.6, 0.5), v(0.7, -1.0, 0.1), 1.05, UP, 12.0)));
    foot(cfg, f, AN_R, -14.0);
    let d = (WR_R - EL_R).unit();
    claw_hand(cfg, f, WR_R, d + v(0.1, -0.35, 0.0), v(0.25, -1.0, -0.55));
    // shoulders and fist
    skulls(cfg, f, *SH_R + v(-0.6, 0.0, 0.6), 2.7, &[v(-0.2, -1.0, 0.15), v(-0.75, -0.35, 1.0), v(0.1, 1.0, 0.75)], 1.3, rng);
    skulls(
        cfg,
        f,
        *SH_L + v(0.8, 0.0, 0.6),
        2.8,
        &[v(0.1, -1.0, 0.1), v(1.0, -0.05, 0.15), v(0.15, -0.3, 1.0), v(0.45, 1.0, 0.45)],
        1.3,
        rng,
    );
    f.add(limb(&[WR_L, FIST], &[2.7, 3.5], 3), 0.4);
    let mm = axes(FIST - WR_L, SKEW);
    for i in 0..cfg.choose(11, 7) {
        // wrist bones
        let w = 2.0 * PI * i as f64 / cfg.pick(11.0, 7.0);
        let o = mm.0[0] * w.cos() + mm.0[1] * w.sin();
        long_bone(cfg, f, WR_L - mm.0[2] * 0.8 + o * 2.8, WR_L + mm.0[2] * 3.4 + o * 3.5, 0.7, 0.06, false);
    }
    f.add(Sphere(FIST, 3.9), 0.3);
    for i in 0..6 {
        // a ring of skulls for knuckles
        let w = (-118.0 + 60.0 * i as f64).to_radians();
        let n = v(w.cos(), w.sin(), 0.02);
        let at = facing(
            FIST + n * 3.5 + v(0.0, 0.0, -0.9 + 0.5 * (i % 2) as f64),
            n + v(0.0, 0.0, 0.12),
            1.28,
            UP,
            rng.uniform(-12.0, 12.0),
        );
        f.apply_ops(&speaking_skull(cfg, &at));
    }
}

/// Stacked bones in a broken stone frame along the back edge, burst open where the golem came out.
fn wall(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let top = |x: f64| 13.5 - 8.0 * (-((x - 5.0) / 4.4).powi(2)).exp() - 0.1 * (x + 12.0) - (if x > 9.0 { 2.5 } else { 0.0 });
    let y0 = 17.7;
    for i in 0..12 {
        // rubble core
        let x = -11.0 + 2.0 * i as f64;
        let h = (top(x) - 2.2).max(1.0);
        f.add(Cuboid(v(x, y0 + 0.8, h / 2.0 - 0.3), v(1.15, 1.7, h / 2.0 + 0.3), 0.2, M3::ID), 0.25);
    }
    // courses, from the floor up
    let (mut z, mut row) = (1.0, 0);
    let p = cfg.pick(2.0, 2.5);
    while z < 14.5 {
        let sk = row == 2 || row == 5;
        let dz = if sk { 3.5 } else { cfg.pick(1.75, 2.1) };
        let w = if sk { 3.4 } else { p * 1.15 };
        let mut x = -11.0 + (if row % 2 == 1 { 0.5 * w } else { 0.0 });
        while x < 12.0 {
            if (z + dz * 0.5) < top(x) {
                for sy in [-1.0, 1.0] {
                    let y = y0 + 0.8 + sy * 1.55;
                    if x.hypot(y) > 23.4 {
                        continue;
                    }
                    if sk {
                        let at = facing(
                            v(x, y + sy * 0.1, z + 1.0),
                            v(rng.uniform(-0.12, 0.12), sy, 0.0),
                            1.0,
                            UP,
                            rng.uniform(-9.0, 9.0),
                        );
                        f.apply_ops(&speaking_skull(cfg, &at));
                    } else {
                        // end of a thigh bone: ball and knuckle
                        let r = p * 0.36;
                        let t = rng.uniform(-0.5, 0.5);
                        for q in [-1.0, 1.0] {
                            f.add(
                                Ellipsoid(
                                    v(x + q * r * 0.72 * t.cos(), y + sy * rng.uniform(0.1, 0.5), z + q * r * 0.72 * t.sin()),
                                    v(r * 0.95, 1.0, r * 1.1),
                                    M3::ID,
                                ),
                                0.08,
                            );
                        }
                    }
                }
            }
            x += w;
        }
        z += dz;
        row += 1;
    }
    for i in 0..cfg.choose(16, 9) {
        // loose bones along the broken top
        let x = -10.0 + 20.0 * i as f64 / (cfg.pick(16.0, 9.0) - 1.0);
        let a = rng.uniform(-0.6, 0.6);
        let c = lay(f, x, y0 + 0.8 + rng.uniform(-0.8, 0.8), 0.2, 16.0);
        let d = v(a.sin(), a.cos(), rng.uniform(-0.15, 0.15)) * rng.uniform(1.5, 2.1);
        long_bone(cfg, f, c - d, c + d, 0.68, 0.06, false);
    }
    // stone jamb with a bracket at its head
    for (z, h, dx) in [(0.0, 3.6, 0.0), (3.6, 3.4, 0.15), (7.0, 3.5, -0.1), (10.5, 3.0, 0.1)] {
        let zc = z + h / 2.0;
        f.add(Cuboid(v(-12.4 + dx, 17.9, zc), v(1.7, 2.3, h / 2.0 - 0.08), 0.25, rot(0.0, 0.0, 32.0)), 0.05);
    }
    for [h, zc] in [[3.2, 1.6], [2.6, 4.5]] {
        // what is left of the other jamb
        f.add(
            Cuboid(v(13.0, 17.2, zc), v(1.5, 2.2, h / 2.0 - 0.08), 0.25, rot(0.0, if zc < 2.0 { 0.0 } else { 7.0 }, -34.0)),
            0.05,
        );
    }
    f.add(Cuboid(v(-12.2, 17.8, 14.2), v(2.2, 2.7, 0.8), 0.3, rot(4.0, -5.0, 32.0)), 0.05);
}

/// Bones pouring from the breach, over the trailing foot.
fn heap(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    f.add(Ellipsoid(v(8.0, 14.4, 0.0), v(5.8, 4.8, 3.6), M3::ID), 0.5);
    f.add(Ellipsoid(v(2.0, 13.6, 0.0), v(5.0, 4.0, 2.2), M3::ID), 0.6);
    for _ in 0..cfg.choose(80, 40) {
        let (w, q) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 1.0).sqrt());
        let (x, y) = (6.4 + 8.2 * q * w.cos(), 13.2 + 5.2 * q * w.sin());
        let a = rng.uniform(0.0, PI);
        let d = v(a.cos(), a.sin(), 0.0) * rng.uniform(1.6, 2.9);
        if (x + d[0]).hypot(y + d[1]).max((x - d[0]).hypot(y - d[1])) > 22.6 {
            continue;
        }
        let pp = [-1.0, 1.0].into_iter().map(|s| lay(f, x + s * d[0], y + s * d[1], 0.15, 7.0)).collect::<Vec<_>>();
        if pp[0][2].max(pp[1][2]) > 6.4 {
            continue;
        }
        long_bone(cfg, f, pp[0], pp[1], rng.uniform(0.45, 0.7), 0.06, false);
    }
    for (x, y, n) in [
        (13.4, 11.6, v(0.8, -0.6, 0.25)),
        (3.4, 10.6, v(-0.3, -1.0, 0.3)),
        (-1.6, 13.6, v(-0.6, -0.8, 0.4)),
        (13.6, 15.4, v(1.0, 0.1, 0.4)),
    ] {
        let p = lay(f, x, y, 0.55, 7.0);
        f.apply_ops(&speaking_skull(cfg, &facing(p, n, 1.0, UP, rng.uniform(-35.0, 35.0))));
    }
}

fn floor_things(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for w in [-172.0_f64, -140.0, -112.0, -84.0, -50.0, -20.0, 160.0] {
        // cracks round the fist
        let (mut pp, mut a, mut p) = (Vec::new(), w.to_radians(), v(FIST[0], FIST[1], 0.0));
        for _ in 0..6 {
            pp.push(v(p[0], p[1], 0.22));
            a += rng.uniform(-0.5, 0.5);
            p = p + v(a.cos(), a.sin(), 0.0) * 2.3;
        }
        f.sub(limb(&pp, &[0.5, 0.42, 0.36, 0.3, 0.24, 0.12], 2), 0.06);
    }
    // split shield, one edge propped on a paving slab
    let ll = Local { c: v(2.6, -16.4, 1.7), r: rot(24.0, -14.0, 25.0), s: 1.0 };
    let t = cfg.pick(0.45, 0.62);
    let disc = move |p: V3| {
        let q = ll.r.inv(p - ll.c);
        let r = q[0].hypot(q[1]);
        let plank = 0.12 * (-(modulo(q[0] + 0.7, 1.4) - 0.7).powi(2) / 0.012).exp();
        (r - 4.5).max((q[2] + 0.02 * r * r).abs() - t + plank).max(-6.0) * 0.8
    };
    f.add(Ellipsoid(ll.c + v(0.2, 0.9, -1.2), v(3.4, 2.6, 1.3), M3::ID), 0.2);
    f.add(Func(disc, ll.c - V3::splat(4.9), ll.c + V3::splat(4.9)), 0.05);
    f.add(Ring(ll.p(v(0.0, 0.0, -0.4)), ll.r.0[2].unit(), 4.45, cfg.pick(0.45, 0.62)), 0.05);
    f.add(ll.ell(v(0.0, 0.0, 0.35), v(1.35, 1.35, 1.0), M3::ID), 0.06);
    f.add(Ring(ll.p(v(0.0, 0.0, 0.45)), ll.r.0[2].unit(), 1.45, 0.28), 0.05);
    for i in 0..8 {
        let w = 2.0 * PI * (i as f64 + 0.5) / 8.0;
        f.add(ll.ell(v(4.4 * w.cos(), 4.4 * w.sin(), 0.0), v(0.4, 0.4, 0.38), M3::ID), 0.04);
    }
    f.sub(
        limb(
            &[v(5.2, 1.0, 0.0), v(3.2, 0.7, 0.2), v(2.4, 1.5, 0.3), v(1.3, 1.6, 0.4), v(0.3, 2.5, 0.4), v(-1.2, 3.0, 0.4)]
                .into_iter()
                .map(|q| ll.p(q))
                .collect::<Vec<_>>(),
            &[0.75, 0.55, 0.5, 0.42, 0.35, 0.15],
            2,
        ),
        0.05,
    );
    // stray bones
    for [x, y, a, s] in [
        [-17.5, -9.5, 40.0_f64, 2.6],
        [-3.6, -19.6, 160.0, 2.3],
        [-18.6, 4.4, 100.0, 2.6],
        [19.6, 2.0, 75.0, 2.4],
        [-3.0, 4.6, 20.0, 2.4],
    ] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0) * s;
        long_bone(cfg, f, v(x, y, 0.75) + d, v(x, y, 0.75) - d, 0.62, 0.06, false);
    }
    f.apply_ops(&speaking_skull(cfg, &facing(v(-16.6, -13.0, 1.7), v(-0.5, -1.0, 0.15), 1.05, UP, 24.0)));
    f.apply_ops(&speaking_skull(cfg, &facing(v(-18.6, 9.4, 1.6), v(-1.0, -0.2, 0.2), 1.0, UP, -30.0)));
}

/// An old sword driven into the back beside the spine.
fn sword(cfg: &Cfg, f: &mut Field) {
    let (a, d) = (CH.p(v(-3.6, 2.6, -2.4)), (CH.r * v(-0.42, 1.0, -0.22)).unit());
    let s = d.cross(v(0.2, 0.1, 1.0)).unit();
    let g = a + d * 9.6;
    f.add(FlatCone::new(a, g, 0.95, 1.05, cfg.pick(0.75, 1.2), s).rounded(0.2), 0.05);
    f.add(
        limb(
            &[g - s * 2.4 - d * 0.4, g, g + s * 2.4 - d * 0.4],
            &[cfg.pick(0.5, 0.65), cfg.pick(0.55, 0.65), cfg.pick(0.5, 0.65)],
            4,
        ),
        0.08,
    );
    f.add(Cone(g, g + d * 3.0, cfg.pick(0.5, 0.62), cfg.pick(0.5, 0.62)), 0.06);
    f.add(Sphere(g + d * 3.5, 0.95), 0.08);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 6661;
    let diam = 50.0;
    let rr = base_dims(diam).0;
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, diam, 56.0, cfg.pick(0.115, 0.13));
    f.add(yokai::ground(rr, Style::Flagstone, seed, 0.0, 1.0), 0.0);
    wall(cfg, &mut f, &mut rng);
    pelvis(&mut f);
    backbone(cfg, &mut f);
    chest(cfg, &mut f, &mut rng);
    limbs(cfg, &mut f, &mut rng);
    heap(cfg, &mut f, &mut rng);
    floor_things(cfg, &mut f, &mut rng);
    sword(cfg, &mut f);
    head(cfg, &mut f);
    f.map(|_, d| d - cfg.pick(0.05, 0.075)); // a little thicker all over: cheekbones, teeth and brows of the small skulls
    let head_top = HD.p(v(0.0, 0.4, 2.35))[2];
    figure(yokai::finish(cfg, &mut f, diam, cfg.vox(0.0155))?, &[("head_top", head_top)])
}
