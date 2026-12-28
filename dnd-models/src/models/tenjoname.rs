//! Tenjoname, Medium, 25 mm base: the ceiling licker of Japanese folklore (Toriyama Sekien), a tall, gaunt yokai that comes
//! to cold, empty old houses at night and licks the ceilings, leaving the dark stains found on old boards.
use crate::bases::base_dims;
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::monster::num::arclen;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{lay, on, Cloth, Drape};
use crate::kits::thin_arms;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::LazyLock;

static F: LazyLock<V3> = LazyLock::new(|| v(0.75, -0.66, 0.0).unit());
static L: LazyLock<V3> = LazyLock::new(|| v(0.66, 0.75, 0.0).unit());
const POST: [f64; 2] = [7.0, 3.2];
const BEAM_Z: [f64; 2] = [23.7, 26.1];
const BEAM_Y: [f64; 2] = [2.35, 4.05];
const CHEST_TOP: f64 = 4.3;
static TANSU: LazyLock<Local> = LazyLock::new(|| Local { c: v(-3.5, -0.5, 0.0), r: rot(0.0, 0.0, 9.0), s: 1.0 });
const PEL: V3 = v(-2.3, 0.8, 13.2);
static CH: LazyLock<Local> = LazyLock::new(|| Local { c: v(-3.0, 0.8, 17.0), r: rot(-20.0, 0.0, 48.0), s: 1.0 });
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-2.75, 0.5, 21.0), r: rot(-50.0, 4.0, 44.0), s: 1.12 });
static SH_L: LazyLock<V3> = LazyLock::new(|| CH.p(v(1.95, 0.2, 1.7)));
const EL_L: V3 = v(2.4, 1.2, 19.4);
const WR_L: V3 = v(5.3, 1.55, 22.5);
static SH_R: LazyLock<V3> = LazyLock::new(|| CH.p(v(-1.95, 0.2, 1.7)));
const EL_R: V3 = v(-7.1, -1.8, 17.4);
const WR_R: V3 = v(-7.7, -3.3, 20.4);
/// Long bare foot from the ankle along toe, its back toward up; the toes bend down by curl (toe lengths).
fn foot(cfg: &Cfg, f: &mut Field, an: V3, toe: V3, up: V3, s: f64, curl: f64) {
    let (toe, up) = (toe.unit(), up.unit());
    let sd = toe.cross(up);
    let mm = M3([sd, toe, up]);
    let c = an - up * 0.75 * s;
    f.add(Ellipsoid(c - toe * 0.35 * s, v(0.72, 0.85, 0.65) * s, mm), 0.3);
    f.add(Ellipsoid(c + toe * 1.2 * s + up * 0.12 * s, v(0.72, 1.6, 0.55) * s, mm), 0.4);
    f.add(Ellipsoid(c + toe * 2.35 * s - up * 0.05, v(1.0, 0.65, 0.5) * s, mm), 0.3);
    for (_, x) in cfg.choose(&[-0.78_f64, -0.36, 0.0, 0.36, 0.74][..], &[-0.75, 0.0, 0.75][..]).iter().copied().enumerate() {
        let p = c + toe * (2.6 - 0.12 * x.abs()) * s + sd * x * s - up * 0.1 * s;
        let q = p + (toe * 0.6 + sd * 0.25 * x) * s + up * 0.12 * s;
        let e = p + (toe * 1.15 + sd * 0.35 * x) * s - up * curl * s;
        f.add(limb(&[p, q, e], &[cfg.pick(0.33, 0.52), cfg.pick(0.33, 0.52), cfg.pick(0.29, 0.5)], 4), 0.08);
    }
    if !cfg.fdm {
        for x in [-0.4, 0.0, 0.4] {
            // tendons
            f.add(
                limb(
                    &[c + toe * 0.3 * s + up * 0.55 * s + sd * x * 0.5, c + toe * 2.3 * s + up * 0.36 * s + sd * x * 1.4],
                    &[0.16, 0.14],
                    3,
                ),
                0.12,
            );
        }
    }
    for q in [-1.0, 1.0] {
        f.add(Sphere(an + sd * q * 0.5 * s, 0.32 * s), 0.15);
    }
}

fn leg(f: &mut Field, hip: V3, kn: V3, an: V3) {
    let back = (kn - hip).cross(an - kn).cross(an - hip).unit();
    let back = if back.dot((hip + an) / 2.0 - kn) > 0.0 { back } else { -back };
    f.add(limb(&[hip, (hip + kn) / 2.0 - back * 0.1, kn], &[1.25, 1.02, 0.72], 7), 0.4);
    f.add(Ellipsoid(kn - back * 0.2, v(0.8, 0.8, 0.9), M3::ID), 0.3);
    f.add(limb(&[kn, kn * 0.62 + an * 0.38 + back * 0.32, an], &[0.72, 0.84, 0.52], 7), 0.2);
    let d = (an - kn).unit();
    f.add(limb(&[kn - back * 0.5 + d * 0.7, an - back * 0.3 - d * 0.5], &[0.33, 0.28], 3), 0.18); // shin
    f.add(limb(&[hip * 0.6 + kn * 0.4 - back * 0.7, kn - back * 0.55 - d * 0.3], &[0.32, 0.26], 3), 0.2);
    // thigh cord
}

fn body(cfg: &Cfg, f: &mut Field) {
    let cc = *CH;
    leg(f, PEL - *L * 0.95 - v(0.0, 0.0, 0.3), v(-1.9, -1.75, 9.2), v(-4.1, 0.1, 6.0));
    foot(cfg, f, v(-4.1, 0.1, 6.0), *F * 0.9 + v(0.0, 0.0, -0.3), *F * 0.3 + v(0.0, 0.0, 0.9), 1.0, -0.1);
    leg(f, PEL + *L * 0.95 - v(0.0, 0.0, 0.3), v(2.0, -0.9, 13.4), v(4.75, 2.0, 9.6));
    foot(cfg, f, v(4.75, 2.15, 9.5), v(0.1, 0.05, 1.0), v(-1.0, -0.42, 0.1), 1.0, 0.25);
    f.add(Ellipsoid(PEL, v(1.65, 1.5, 1.25), M3::ID), 0.4);
    for s in [-1.0, 1.0] {
        // hip bones
        f.add(
            limb(
                &[
                    PEL + *L * s * 0.4 + *F * 1.0 + v(0.0, 0.0, 0.3),
                    PEL + *L * s * 1.45 + *F * 0.4 + v(0.0, 0.0, 0.9),
                    PEL + *L * s * 1.2 - *F * 0.6 + v(0.0, 0.0, 0.9),
                ],
                &[0.35, 0.42, 0.35],
                5,
            ),
            0.2,
        );
    }
    f.add(limb(&[PEL, v(-2.25, 0.35, 14.9), cc.p(v(0.0, 0.1, -0.7)), cc.p(v(0.0, 0.1, 1.6))], &[1.2, 1.0, 1.45, 1.2], 8), 0.35);
    f.add(cc.ell(v(0.0, 0.0, 0.35), v(1.95, 1.4, 1.95), M3::ID), 0.4);
    f.add(limb(&[*SH_L, cc.p(v(0.0, 0.35, 1.7)), *SH_R], &[0.88, 0.95, 0.88], 6), 0.35);
    let neck = HEAD.p(v(0.0, 0.8, -0.8));
    f.add(limb(&[cc.p(v(0.0, 0.2, 1.8)), neck], &[0.85, 0.78], 4), 0.3);
    // gullet
    f.add(limb(&[cc.p(v(0.0, -0.55, 2.0)), cc.p(v(0.0, -0.9, 2.7)), HEAD.p(v(0.0, -0.2, -1.5))], &[0.3, 0.42, 0.35], 5), 0.15);
    for s in [-1.0, 1.0] {
        f.add(limb(&[cc.p(v(s * 0.3, -1.05, 1.75)), HEAD.p(v(s * 1.0, 0.4, -0.9))], &[0.3, 0.3], 3), 0.12);
        // collarbones
        f.add(
            limb(&[cc.p(v(s * 0.2, -1.2, 1.7)), cc.p(v(s * 1.1, -1.0, 1.95)), cc.p(v(s * 1.9, -0.2, 1.85))], &vec![0.32; 3], 5),
            0.12,
        );
        f.add(limb(&[cc.p(v(s * 0.7, 1.25, 1.6)), cc.p(v(s * 1.15, 1.2, 0.2))], &[0.45, 0.3], 4), 0.2);
        // shoulder blades
    }
    for i in 0..cfg.choose(6, 4) {
        // ribs, slanting down to the front
        let z = 1.2 - cfg.pick(0.52, 0.8) * i as f64;
        for s in [-1.0, 1.0] {
            let w = 0.12 + 0.1 * (i as f64 - 2.0).max(0.0);
            let pp = [v(w, 1.0, -0.12), v(0.7, 0.75, 0.0), v(1.0, 0.0, 0.2), v(0.6, -0.8, 0.35)]
                .into_iter()
                .map(|V3([a, b, e])| on(f, cc.p(v(0.0, 0.0, z)), cc.r * v(s * a, -b, e), 0.0, 9.0))
                .collect::<Vec<_>>();
            f.add(limb(&pp, &[cfg.pick(0.23, 0.5), cfg.pick(0.27, 0.52), cfg.pick(0.25, 0.5), 0.2], 7), 0.1);
        }
    }
    f.sub(limb(&[cc.p(v(0.0, -1.55, 1.2)), cc.p(v(0.0, -1.6, -0.6))], &[0.12, 0.16], 3), 0.12);
    f.sub(Ellipsoid(v(-2.25, 0.35, 15.0) + *F * 1.35, v(0.75, 0.75, 0.9), M3::ID), 0.4); // hollow belly
    for i in 0..9 {
        // spine
        let z = 14.0 + 0.58 * i as f64;
        let c = v(interp(z, &[13.2, 14.9, 17.0], &[-2.3, -2.25, -3.0]), interp(z, &[13.2, 14.9, 17.0], &[0.8, 0.35, 0.8]), z);
        f.add(Sphere(on(f, c, -*F, -0.05, 4.0), 0.34), 0.12);
    }
}

/// Rope and shredded strips that swing back from the raised thigh.
fn kilt(cfg: &Cfg, f: &mut Field) {
    let n = cfg.choose(14, 9);
    for i in 0..n {
        let a = 2.0 * PI * i as f64 / n as f64 + 0.2;
        let o = *F * a.cos() + *L * a.sin();
        let b = PEL + o * 1.45 + v(0.0, 0.0, 0.55);
        let front = a.cos().max(0.0);
        let ln = 3.6 + 0.9 * (3.1 * i as f64).sin();
        let e = b + o * (1.0 + 0.35 * (2.3 * i as f64).sin()) + v(-0.55, 0.35, 0.0) * (1.0 - 0.5 * front) + v(0.0, 0.0, -ln);
        let t = o.cross(v(0.0, 0.0, 1.0)) * cfg.pick(0.36, 0.45);
        f.add(
            yokai::cloth(
                cfg,
                &[b - t, b + t],
                &[e - t * 0.8, e + t * 0.7],
                &Drape {
                    wave: 0.12,
                    n: 1.0,
                    rag: 1.0,
                    seed: i as f64,
                    belly: 0.45,
                    out: o,
                    size: 6.0,
                    half: Some(cfg.pick(0.31, 0.52)),
                },
            ),
            0.04,
        );
    }
    for dz in [0.35, 0.85] {
        f.add(
            yokai::rod(
                cfg,
                &linspace(0.0, 2.0 * PI, 13)
                    .map(|t| PEL + (*F * t.cos() + *L * t.sin()) * 1.42 + v(0.0, 0.0, dz + 0.1 * (3.0 * t).sin()))
                    .collect::<Vec<_>>(),
                &[0.34, 0.34],
                4,
            ),
            0.05,
        );
    }
    let k = PEL + *F * 1.75 - *L * 0.7 + v(0.0, 0.0, 0.55);
    f.add(Sphere(k, 0.62), 0.08);
    for q in [-0.5, 0.4] {
        f.add(
            yokai::rod(
                cfg,
                &[k, k + *F * 0.6 + *L * q + v(0.0, 0.0, -0.8), k + *F * 0.55 + *L * q * 1.8 + v(0.0, 0.0, -2.0)],
                &[0.34, 0.32],
                5,
            ),
            0.06,
        );
    }
}

fn head(cfg: &Cfg, f: &mut Field) {
    let hh = *HEAD;
    let mut ops = Vec::new();
    ops.push(add(hh.ell(v(0.0, 0.35, 0.65), v(1.45, 1.75, 1.45), M3::ID), 0.2));
    ops.push(add(hh.ell(v(0.0, -0.4, -0.45), v(1.25, 1.2, 1.25), M3::ID), 0.4));
    // jaw
    ops.push(add(
        limb(
            &[
                hh.p(v(-1.1, 0.1, -0.7)),
                hh.p(v(-1.0, -0.9, -1.55)),
                hh.p(v(0.0, -1.45, -1.95)),
                hh.p(v(1.0, -0.9, -1.55)),
                hh.p(v(1.1, 0.1, -0.7)),
            ],
            &[0.42, 0.42, 0.5, 0.42, 0.42],
            6,
        ),
        0.25,
    ));
    ops.push(sub(hh.ell(v(0.0, -1.5, -0.82), v(0.95, 0.95, 0.55), M3::ID), 0.1));
    for (z, y, r) in [(-0.3, -1.72, 0.3), (-1.4, -1.68, 0.32)] {
        // lips
        ops.push(add(
            limb(
                &[
                    hh.p(v(-1.12, -0.85, -0.82)),
                    hh.p(v(-0.6, y + 0.15, z - 0.06)),
                    hh.p(v(0.0, y, z)),
                    hh.p(v(0.6, y + 0.15, z - 0.06)),
                    hh.p(v(1.12, -0.85, -0.82)),
                ],
                &[0.2, r, r, r, 0.2],
                8,
            ),
            0.1,
        ));
    }
    for x in cfg.choose(&[-0.72, 0.72][..], &[][..]).iter().copied() {
        // upper fangs at the corners
        ops.push(add(hh.cone(v(x, -1.42, -0.42), v(x * 1.02, -1.5, -0.95), 0.2, 0.13), 0.04));
    }
    for s in [-1.0, 1.0] {
        // brows
        ops.push(add(
            limb(
                &[hh.p(v(s * 0.1, -1.4, 1.0)), hh.p(v(s * 0.65, -1.45, 1.3)), hh.p(v(s * 1.25, -0.75, 1.0))],
                &[0.28, 0.33, 0.2],
                6,
            ),
            0.12,
        ));
        ops.push(sub(hh.ell(v(s * 0.66, -1.42, 0.55), v(0.5, 0.4, 0.42), M3::ID), 0.15));
        ops.push(add(hh.sphere(v(s * 0.66, -1.2, 0.56), 0.52), 0.03)); // eyes
        ops.push(sub(hh.sphere(v(s * 0.62, -1.78, 0.74), cfg.pick(0.17, 0.22)), 0.03)); // pupils, rolled up
                                                                                        // bags
        ops.push(add(
            limb(
                &[hh.p(v(s * 0.15, -1.45, 0.32)), hh.p(v(s * 0.66, -1.62, 0.1)), hh.p(v(s * 1.2, -1.05, 0.35))],
                &[0.16, 0.2, 0.15],
                6,
            ),
            0.07,
        ));
        // cheekbones
        ops.push(add(
            limb(
                &[hh.p(v(s * 0.75, -1.3, -0.12)), hh.p(v(s * 1.25, -0.7, 0.0)), hh.p(v(s * 1.4, 0.1, 0.1))],
                &[0.3, 0.32, 0.2],
                5,
            ),
            0.15,
        ));
        ops.push(sub(hh.ell(v(s * 1.35, -0.55, -0.75), v(0.25, 0.5, 0.42), M3::ID), 0.2));
        ops.push(add(hh.ell(v(s * 1.6, 0.35, 0.1), v(cfg.pick(0.36, 0.52), 0.6, 0.9), rot(20.0, 0.0, s * 30.0)), 0.12)); // ears
        ops.push(add(hh.sphere(v(s * 0.33, -1.82, -0.05), cfg.pick(0.26, 0.34)), 0.1)); // nostrils
        if !cfg.fdm {
            ops.push(sub(hh.ell(v(s * 1.98, 0.12, 0.15), v(0.16, 0.26, 0.45), rot(20.0, 0.0, s * 30.0)), 0.08));
            ops.push(sub(hh.sphere(v(s * 0.3, -2.02, -0.2), 0.11), 0.03));
        }
    }
    ops.push(add(
        limb(
            &[hh.p(v(0.0, -1.45, 0.75)), hh.p(v(0.0, -1.85, 0.3)), hh.p(v(0.0, -2.12, 0.02))],
            &[0.22, 0.27, cfg.pick(0.38, 0.42)],
            5,
        ),
        0.12,
    ));
    if !cfg.fdm {
        for z in [1.5_f64, 1.8] {
            let y = -1.75 * (1.0 - ((z - 0.65) / 1.45).powi(2)).max(0.0).sqrt() + 0.35;
            ops.push(sub(
                limb(
                    &[hh.p(v(-0.7, y + 0.15, z - 0.06)), hh.p(v(0.0, y, z + 0.05)), hh.p(v(0.7, y + 0.15, z - 0.06))],
                    &[0.05, 0.08, 0.05],
                    5,
                ),
                0.05,
            ));
        }
    }
    f.apply_ops(&ops);
}

/// Mane of heavy locks, falling behind the tipped head and flicking up at the ends.
fn hair(cfg: &Cfg, f: &mut Field, seed: u64) {
    let mut rng = Rng::new(seed);
    let n = cfg.choose(34, 17);
    for i in 0..n {
        let t = (i as f64 + 0.5) / n as f64;
        let a = i as f64 * 2.39996;
        let q = t.sqrt();
        let d = v(a.cos() * q, 0.95 - 1.05 * q * q * 0.75, 0.55 + a.sin() * q).unit(); // head frame: crown to nape
        if d[1] < 0.05 && d[0].abs() > 0.75 {
            continue;
        }
        let p = HEAD.p(v(0.0, 0.35, 0.65) + d.zip(v(1.35, 1.65, 1.35), |a, b| a * b));
        let w = HEAD.r * d;
        let ln = rng.uniform(2.6, 4.6);
        let back = -*F * 0.9 + v(-0.15, 0.0, 0.0);
        let g = v(0.0, 0.0, -1.0);
        let p1 = p + w * 0.75 + back * 0.3;
        let p2 = p1 + (w * 0.35 + back * 0.55 + g * 0.45) * ln * 0.45;
        let p3 = p2 + (back * 0.55 + w * 0.2 + g * 0.6) * ln * 0.4 + rng.normal3(0.0, 0.18);
        let p4 = p3 + (back * 0.8 + v(0.0, 0.0, 0.35)) * ln * 0.22 + rng.normal3(0.0, 0.12);
        for mut pp in [p2, p3, p4] {
            // clear of the beam
            pp[1] = if pp[2] > BEAM_Z[0] - 1.0 { pp[1].min(BEAM_Y[0] + 0.3) } else { pp[1] };
        }
        f.add(
            limb(
                &[p - w * 0.3, p1, p2, p3, p4],
                &[cfg.pick(0.5, 0.62), cfg.pick(0.52, 0.66), cfg.pick(0.46, 0.62), cfg.pick(0.42, 0.6), cfg.pick(0.33, 0.58)],
                10,
            ),
            0.07,
        );
    }
}

fn tongue(cfg: &Cfg, f: &mut Field) {
    let m = HEAD.p(v(0.0, -0.5, -0.85));
    let fd = HEAD.r * v(0.0, -1.0, 0.0);
    let pp = vec![
        m,
        m + fd * 1.5 - HEAD.r * v(0.0, 0.0, 0.1),
        m + fd * 2.6 + *F * 0.35,
        v(0.75, -0.35, 23.55),
        v(1.35, 1.0, 23.5),
        v(1.45, 1.95, 24.4),
        v(1.15, 2.05, 25.4),
        v(0.6, 2.05, 26.3),
    ];
    let s = arclen(&pp);
    let s = s.iter().map(|x| x / s[s.len() - 1]).collect::<Vec<_>>();
    let c = [0, 1, 2].map(|i| Pchip::new(s.clone(), pp.iter().map(|p| p[i]).collect()));
    let (s0, s1) = (HEAD.r * v(1.0, 0.0, 0.0), v(1.0, 0.0, 0.3));
    let ww = Pchip::new([0.0, 0.2, 0.45, 0.7, 0.88, 1.0].to_vec(), [0.65, 0.72, 1.05, 1.55, 1.35, 0.2].to_vec());
    let frame_ = |u: f64| {
        let tt = V3([0, 1, 2].map(|i| c[i].slope(u))).unit();
        let q = (u * 1.3).clamp(0.0, 1.0);
        let ss = s0 * (1.0 - q) + s1 * q;
        let ss = (ss - tt * ss.dot(tt)).unit();
        [ss, ss.cross(tt)]
    };
    let fn_ = |u: f64, vv: f64| {
        let [ss, nn] = frame_(u);
        let x = 2.0 * vv - 1.0;
        let x = x.signum() * x.abs().powf(0.8);
        let g = -0.3 * (PI * u.clamp(0.0, 1.0)).sin() * x * x; // trough
        V3([0, 1, 2].map(|i| c[i].at(u))) + ss * (ww.at(u) * x) + nn * (g + 0.07 * (24.0 * u).sin())
    };
    let half = cfg.pick(0.46, 0.6);
    f.add(Cloth::new(fn_, half, 11.0), 0.12);
    let pt = |u: f64, x: f64, h: f64| fn_(u, 0.5 + 0.5 * x) + frame_(u)[1] * h;
    for sg in [-1.0, 1.0] {
        // both faces: groove down the middle, studs beside it
        f.sub(
            limb(
                &linspace(0.3, 0.93, 9).map(|u| pt(u, 0.0, sg * (half + 0.02))).collect::<Vec<_>>(),
                &[cfg.pick(0.13, 0.18), cfg.pick(0.17, 0.2), 0.1],
                6,
            ),
            0.12,
        );
        if !cfg.fdm {
            for (i, u) in linspace(0.34, 0.9, 13).enumerate() {
                for x in (if i % 2 == 1 { &[-0.5_f64, 0.5][..] } else { &[-0.72, -0.25, 0.25, 0.72] }).iter().copied() {
                    f.add(Sphere(pt(u, x.signum() * x.abs().powf(1.25), sg * (half - 0.0)), 0.14), 0.06);
                }
            }
        }
    }
}

fn arms(cfg: &Cfg, f: &mut Field) {
    thin_arms::arm(f, *SH_L, EL_L, WR_L, 0.86);
    thin_arms::arm(f, *SH_R, EL_R, WR_R, 0.86);
    // against the beam
    f.apply_ops(&thin_arms::hand(cfg, WR_L, v(0.22, -0.05, 1.0), v(0.0, 1.0, 0.1), [75.0, 80.0, 85.0, 80.0], 0.22, 1.2, -1.0));
    // clawing the air
    f.apply_ops(&thin_arms::hand(cfg, WR_R, v(-0.12, -0.2, 1.0), v(0.75, -0.6, 0.0), [62.0, 42.0, 40.0, 58.0], 0.45, 1.35, 1.0));
}

/// The two coordinates that are not along the axis.
fn others(p: V3, axis: usize) -> (f64, f64) {
    [(p[1], p[2]), (p[0], p[2]), (p[0], p[1])][axis]
}

/// Relief of weathered wood: long grain along the axis.
fn grain(cfg: &Cfg, seed: u64, axis: usize) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
    let nz = Noise2::new(0.42, seed);
    let a = cfg.choose(0.07, 0.0);
    move |p: V3| {
        let (t, (q0, q1)) = (p[axis], others(p, axis));
        if a != 0.0 {
            a * nz.at(q0 + q1 * 1.3 + 0.12 * (0.8 * t).sin(), t * 0.09)
        } else {
            0.0
        }
    }
}

/// Squared timber; ends: depth of the splintering at its low and high end.
fn timber(cfg: &Cfg, c: V3, e: V3, seed: u64, axis: usize, r: f64, rr: M3, ends: [f64; 2]) -> impl Prim + 'static {
    let b = Cuboid(c, e, r, rr);
    let g = grain(cfg, seed, axis);
    let nz = Noise2::new(cfg.pick(0.55, 1.1), seed + 9);
    let (lo, hi) = b.bbox();
    let fn_ = move |p: V3| {
        let q = rr.inv(p - c);
        let mut vv = b.at(p) + g(q);
        let (o0, o1) = others(q, axis);
        for (s, k) in [(-1.0, ends[0]), (1.0, ends[1])] {
            if k != 0.0 {
                vv = vv.max((q[axis] * s - e[axis] + k * (0.5 + 0.5 * nz.at(o0 + 7.0, o1 * 0.25 + 3.0))) * 0.6);
            }
        }
        vv
    };
    Func(fn_, lo - V3::splat(0.1), hi + V3::splat(0.1))
}

/// Floor boards with gaps, nail heads and grain; one has rotted through.
fn floor(cfg: &Cfg, rr: f64, seed: u64) -> impl Prim + 'static {
    let cfg = *cfg;
    let nz = Noise2::new(0.5, seed);
    let wv = Noise2::new(3.0, seed + 1);
    let mut rng = Rng::new(seed);
    let lift = rng.uniforms(-0.1, 0.12, 12);
    let fn_ = move |p: V3| {
        let (x2, y2) = (p[0] + 0.0 * p[1], p[1] + 0.0 * p[0]);
        let a = 9.0_f64.to_radians();
        let (x, y) = (x2 * a.cos() + y2 * a.sin(), y2 * a.cos() - x2 * a.sin());
        let i = (y / 2.9 + 0.35).floor();
        let t = (y / 2.9 + 0.35 - i - 0.5).abs() * 2.9;
        let mut h = 0.35 + lift[(i + 5.0).rem_euclid(12.0) as usize] + 0.05 * wv.at(x, y);
        if !cfg.fdm {
            h = h + 0.07 * nz.at(x * 0.09, y + 0.15 * (0.7 * x + 2.0 * i).sin());
        }
        let h = h - cfg.pick(0.45, 0.4) * (1.35 - (1.45 - t).abs() / 0.12).clamp(0.0, 1.0);
        let xe = x - (if i % 2.0 == 0.0 { 3.6 } else { -5.2 }); // butt joints
        let h = h - 0.35 * (1.4 - xe.abs() / 0.12).clamp(0.0, 1.0);
        let k = ((x - 7.2) / 1.9).hypot((y + 4.4) / 1.3) + 0.25 * nz.at(x * 0.8, y * 0.8); // rotted hole
        let h = if k < 1.0 { -0.5 } else { h };
        let q = ((rr - 0.2 - (x2.powi(2) + y2.powi(2)).sqrt()) / 0.7).clamp(0.0, 1.0);
        (p[2] - h * q) * 0.6
    };
    Func(fn_, v(-rr, -rr, -0.7), v(rr, rr, 1.2))
}

fn house(cfg: &Cfg, g: &mut Field, seed: u64) {
    let (x0, x1) = (-7.2, 9.0);
    let (zc, hz) = ((BEAM_Z[0] + BEAM_Z[1]) / 2.0, (BEAM_Z[1] - BEAM_Z[0]) / 2.0);
    let (yc, hy) = ((BEAM_Y[0] + BEAM_Y[1]) / 2.0, (BEAM_Y[1] - BEAM_Y[0]) / 2.0);
    g.add(timber(cfg, v(POST[0], POST[1], 12.0), v(0.85, 0.85, 12.4), seed, 2, 0.12, M3::ID, [0.0, 0.0]), 0.03);
    // sill block
    g.add(timber(cfg, v(POST[0], POST[1], 0.75), v(1.25, 1.2, 0.55), seed + 1, 0, 0.12, M3::ID, [0.0, 0.0]), 0.05);
    g.add(timber(cfg, v((x0 + x1) / 2.0, yc, zc), v((x1 - x0) / 2.0, hy, hz), seed + 2, 0, 0.12, M3::ID, [1.5, 0.0]), 0.03);
    // brace from the post to the beam, on the far side
    let (a, b) = (v(POST[0] - 0.4, POST[1] + 0.35, 19.4), v(POST[0] - 4.4, POST[1] + 0.35, 24.1));
    let d = (b - a).unit();
    g.add(
        timber(
            cfg,
            (a + b) / 2.0,
            v((b - a).len() / 2.0, cfg.pick(0.5, 0.62), cfg.pick(0.5, 0.62)),
            seed + 3,
            0,
            0.12,
            M3([d, v(0.0, 1.0, 0.0), d.cross(v(0.0, 1.0, 0.0))]),
            [0.0, 0.0],
        ),
        0.04,
    );
    for p in [v(POST[0], POST[1] - 0.95, 22.0), v(POST[0], POST[1] - 0.95, 25.1)] {
        // pegs
        g.add(Cone(p, p + v(0.0, 0.4, 0.0), 0.34, 0.34), 0.03);
    }
    // ceiling boards across the beam, snapped off at different lengths, with a batten under them
    let zb = BEAM_Z[1] + 0.3;
    let t = cfg.pick(0.43, 0.62);
    for (i, V3([x, ya, yb])) in
        [v(-4.7, 2.0, 7.0), v(-2.2, 1.2, 9.2), v(0.3, 2.3, 9.9), v(2.8, 1.0, 8.2), v(5.3, 1.9, 9.6), v(7.7, 1.4, 6.9)]
            .into_iter()
            .enumerate()
    {
        let tilt = [0.0, 0.0, -2.0, 1.0, 0.0, 3.0][i];
        g.add(
            timber(
                cfg,
                v(x, (ya + yb) / 2.0, zb + t - 0.1 + 0.05 * (i % 2) as f64),
                v(1.19, (yb - ya) / 2.0, t),
                seed + 10 + i as u64,
                1,
                0.08,
                rot(0.0, 0.0, tilt * 0.5),
                [0.7, 1.2],
            ),
            0.0,
        );
    }
    g.add(
        timber(
            cfg,
            v(1.0, 6.2, zb - 0.35),
            v(6.6, cfg.pick(0.45, 0.65), cfg.pick(0.45, 0.65)),
            seed + 4,
            0,
            0.06,
            M3::ID,
            [0.0, 0.0],
        ),
        0.03,
    );
    if !cfg.fdm {
        let c = v(POST[0] - 0.75, BEAM_Y[0] + 0.5, BEAM_Z[0] + 0.1); // cobweb between post and beam
        for a in linspace(0.0, PI / 2.0, 5) {
            g.add(yokai::rod(cfg, &[c, c + v(-a.cos(), 0.0, -a.sin()) * 2.5], &[0.31, 0.31], 3), 0.03);
        }
        for r in [1.2, 2.1] {
            g.add(
                yokai::rod(
                    cfg,
                    &linspace(0.0, PI / 2.0, 9)
                        .map(|a| c + v(-a.cos(), 0.0, -a.sin()) * (r * (1.0 - 0.09 * (4.0 * a).sin().abs())))
                        .collect::<Vec<_>>(),
                    &[0.31, 0.31],
                    4,
                ),
                0.05,
            );
        }
    }
    // wet smear up the beam and the drips under it
    let y = BEAM_Y[0];
    for [x, z, a, b] in [[1.3, 24.9, 2.4, 1.15], [-0.6, 25.1, 1.6, 0.8], [3.2, 25.2, 1.0, 0.7], [-2.6, 24.8, 0.9, 0.6]] {
        g.add(Ellipsoid(v(x, y + 0.05, z), v(a, cfg.pick(0.2, 0.3), b), rot(0.0, -14.0, 0.0)), 0.15);
    }
    for [x, ln] in [[-1.2, 0.9], [3.4, 0.9], [-2.7, 0.55], [-0.3, 0.4]] {
        let p = v(x, y + 0.25, BEAM_Z[0] + 0.5);
        g.add(
            yokai::rod(
                cfg,
                &[p + v(0.0, 0.1, 0.7), p + v(0.0, -0.12, -0.3), p + v(0.0, 0.0, -0.5 - ln * 0.7)],
                &[0.33, 0.33, 0.31],
                4,
            ),
            0.12,
        );
        g.add(Sphere(p + v(0.0, 0.0, -0.5 - ln), cfg.pick(0.42, 0.58)), 0.12);
    }
}

/// Low chest of drawers, one drawer pulled out with a cloth over its edge.
fn tansu(cfg: &Cfg, g: &mut Field, seed: u64) {
    let tt = *TANSU;
    let (hx, hy, h) = (3.6, 2.1, CHEST_TOP);
    g.add(timber(cfg, tt.p(v(0.0, 0.0, h / 2.0)), v(hx - 0.15, hy - 0.15, h / 2.0), seed, 0, 0.1, tt.r, [0.0, 0.0]), 0.03);
    g.add(
        timber(
            cfg,
            tt.p(v(0.0, 0.0, h - cfg.pick(0.38, 0.56))),
            v(hx + 0.15, hy + 0.15, cfg.pick(0.4, 0.58)),
            seed + 1,
            0,
            0.12,
            tt.r,
            [0.0, 0.0],
        ),
        0.03,
    );
    g.add(tt.cuboid(v(0.0, 0.0, 0.5), v(hx, hy, 0.45), 0.1, M3::ID), 0.03);
    let yf = -hy + 0.15;
    let fronts = [[-1.8, 1.6, 2.95, 0.62], [1.75, 1.6, 2.95, 0.62], [0.0, 3.35, 1.55, 0.6]];
    for (i, [x, w, z, q]) in fronts.iter().copied().enumerate() {
        let out = if i == 1 { 1.3 } else { 0.14 };
        g.add(tt.cuboid(v(x, yf - out / 2.0, z), v(w, out / 2.0 + 0.2, q), 0.07, M3::ID), 0.0);
        if i == 1 {
            g.sub(
                tt.cuboid(
                    v(x, yf - out / 2.0 + 0.12, z + cfg.pick(0.5, 0.85)),
                    v(w - cfg.pick(0.45, 0.62), out / 2.0 - cfg.pick(0.22, 0.2), 0.55),
                    0.05,
                    M3::ID,
                ),
                0.02,
            );
        }
        for px in (if i == 2 { &[-1.7, 1.7][..] } else { &[0.0] }).iter().copied() {
            // iron pulls
            let c = tt.p(v(x + px, yf - out - 0.05, z - 0.05));
            g.add(Cone(c, c + tt.r * v(0.0, 0.2, 0.0), cfg.pick(0.42, 0.56), cfg.pick(0.42, 0.56)), 0.02);
            if !cfg.fdm {
                g.add(Ring(c + tt.r * v(0.0, -0.08, -0.12), (tt.r * v(0.0, 1.0, 0.0)).unit(), 0.34, 0.2), 0.02);
            }
        }
    }
    if !cfg.fdm {
        // iron corner straps
        for sx in [-1.0, 1.0] {
            for z in [h - 0.45, 0.6] {
                g.add(tt.cuboid(v(sx * (hx - 0.35), -hy - 0.02, z), v(0.55, 0.2, 0.36), 0.06, M3::ID), 0.02);
            }
        }
    }
    let a = tt.p(v(1.1, yf - 1.35, 3.65));
    g.add(
        yokai::cloth(
            cfg,
            &[a + v(0.0, 0.55, -0.2), a + v(0.8, 0.6, -0.15), a + v(1.5, 0.75, -0.2)],
            &[a + v(-0.3, -0.45, -2.6), a + v(0.6, -0.55, -3.0), a + v(1.5, -0.25, -2.2)],
            &Drape {
                wave: 0.2,
                n: 2.0,
                rag: 1.0,
                seed: 2.0,
                belly: 0.5,
                out: v(0.1, -1.0, 0.35),
                size: 5.0,
                half: Some(cfg.pick(0.36, 0.6)),
            },
        ),
        0.08,
    );
}

/// Paper floor lamp on its side: frame, torn paper, spilt dish.
fn lamp(cfg: &Cfg, g: &mut Field) {
    let p = lay(g, -4.6, -7.4, 0.0, 9.0);
    let kk = Local { c: v(p[0], p[1], p[2] + 1.15), r: rot(0.0, 88.0, -28.0), s: 1.0 }; // local z lies along the floor
    let r = cfg.pick(0.36, 0.55);
    let (w, h) = (1.15, 1.9);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            g.add(kk.cuboid(v(sx * w, sy * w, 0.0), v(r, r, h + 0.35), 0.06, M3::ID), 0.03);
        }
    }
    for z in [-h, 0.1, h] {
        for s in [-1.0, 1.0] {
            g.add(kk.cuboid(v(s * w, 0.0, z), v(r, w, r), 0.06, M3::ID), 0.03);
            g.add(kk.cuboid(v(0.0, s * w, z), v(w, r, r), 0.06, M3::ID), 0.03);
        }
    }
    g.add(kk.cuboid(v(0.0, 0.0, 0.0), v(w - cfg.pick(0.08, 0.2), w - cfg.pick(0.1, 0.2), h), 0.05, M3::ID), 0.0); // paper
    if !cfg.fdm {
        // torn hole
        g.sub(
            Func(
                move |p: V3| {
                    ((p[0] - kk.p(v(-w, 0.0, 0.9))[0]).powi(2)
                        + (p[1] - kk.p(v(-w, 0.0, 0.9))[1]).powi(2)
                        + ((p[2] - kk.p(v(-w, 0.0, 0.9))[2]) * 1.1).powi(2))
                    .sqrt()
                        - 0.75
                        - 0.15 * (5.0 * (p[1] - kk.p(v(-w, 0.0, 0.9))[1]).atan2(p[0] - kk.p(v(-w, 0.0, 0.9))[0])).sin()
                },
                kk.p(v(-w, 0.0, 0.9)) - V3::splat(1.1),
                kk.p(v(-w, 0.0, 0.9)) + V3::splat(1.1),
            ),
            0.03,
        );
    }
    let q = lay(g, -0.9, -9.2, 0.25, 9.0);
    g.add(Cone(q - v(0.0, 0.0, 0.3), q + v(0.0, 0.0, 0.15), cfg.pick(0.7, 0.85), cfg.pick(1.0, 1.1)), 0.05);
    g.sub(Ellipsoid(q + v(0.0, 0.0, 0.95), v(cfg.pick(0.72, 0.6), cfg.pick(0.72, 0.6), cfg.pick(0.6, 0.65)), M3::ID), 0.08);
}

/// Sitting up on its haunches, looking at the tongue.
fn rat(cfg: &Cfg, g: &mut Field) {
    let p = lay(g, 7.4, -0.9, 0.0, 9.0);
    let kk = Local { c: p, r: rot(0.0, 0.0, -62.0), s: 1.08 }; // local -y: the way it looks
    let f = g;
    f.add(kk.ell(v(0.0, 0.35, 0.8), v(0.9, 1.05, 0.95), M3::ID), 0.1);
    f.add(kk.ell(v(0.0, -0.1, 1.7), v(0.68, 0.7, 1.0), rot(12.0, 0.0, 0.0)), 0.3);
    f.add(
        limb(
            &[kk.p(v(0.0, -0.2, 2.6)), kk.p(v(0.0, -0.8, 3.0)), kk.p(v(0.0, -1.35, 3.3))],
            &[0.64, cfg.pick(0.5, 0.62), cfg.pick(0.34, 0.58)],
            5,
        ),
        0.2,
    );
    for s in [-1.0, 1.0] {
        f.add(
            kk.ell(v(s * 0.5, 0.05, 3.1), v(cfg.pick(0.4, 0.58), cfg.pick(0.33, 0.56), cfg.pick(0.42, 0.58)), M3::ID),
            cfg.pick(0.05, 0.2),
        );
        f.add(kk.ell(v(s * 0.6, -0.25, 0.45), v(0.42, 0.9, 0.45), M3::ID), 0.1);
        f.add(
            limb(
                &[kk.p(v(s * 0.5, -0.45, 1.9)), kk.p(v(s * 0.42, -1.0, 1.65)), kk.p(v(s * 0.25, -1.2, 1.9))],
                &[cfg.pick(0.36, 0.6), cfg.pick(0.35, 0.6), cfg.pick(0.33, 0.58)],
                4,
            ),
            0.1,
        );
        if !cfg.fdm {
            f.sub(kk.sphere(v(s * 0.52, -0.3, 3.18), 0.2), 0.05);
            f.add(kk.sphere(v(s * 0.36, -0.88, 3.28), 0.14), 0.02);
        }
    }
    f.add(
        yokai::rod(
            cfg,
            &[kk.p(v(0.0, 1.1, 0.4)), kk.p(v(0.7, 2.0, 0.3)), kk.p(v(1.6, 1.9, 0.3)), kk.p(v(2.1, 1.0, 0.25))],
            &[0.45, cfg.pick(0.38, 0.6), cfg.pick(0.34, 0.58)],
            6,
        ),
        0.1,
    );
}

fn litter(cfg: &Cfg, g: &mut Field, seed: u64) {
    // pool of drool under the tongue
    for [x, y, a, b] in [[2.8, -4.6, 1.7, 1.25], [4.2, -5.7, 1.0, 0.75], [1.4, -6.1, 0.75, 0.55]] {
        g.add(Ellipsoid(v(x, y, 0.4), v(a, b, 0.36), M3::ID), 0.2);
    }
    let c = lay(g, 2.8, -4.6, 0.0, 9.0);
    g.add(Ring(c, UP, 0.72, 0.16), 0.06);
    g.add(Sphere(c + v(0.0, 0.0, 0.1), 0.24), 0.08);
    // broken ceiling board, propped on the back of the chest
    let (a, b) = (v(-8.4, 3.7, 0.5), v(-1.6, 2.2, 3.9));
    let d = (b - a).unit();
    g.add(
        timber(
            cfg,
            (a + b) / 2.0,
            v((b - a).len() / 2.0, 1.1, cfg.pick(0.43, 0.6)),
            seed,
            0,
            0.08,
            M3([d, v(0.0, 0.0, 1.0).cross(d).unit(), d.cross(v(0.0, 0.0, 1.0).cross(d).unit())]),
            [1.8, 1.2],
        ),
        0.04,
    );
    for [x, y, t, ln] in
        [[-9.6, -3.6, 65.0, 1.3], [3.4, -9.0, 20.0, 1.7], [2.0, 7.6, 15.0, 1.8], [6.2, 7.0, 70.0, 1.3], [-2.6, 8.4, -50.0, 1.5]]
    {
        // splinters
        let p = lay(g, x, y, 0.0, 9.0);
        g.add(
            timber(
                cfg,
                p,
                v(ln, cfg.pick(0.45, 0.6), cfg.pick(0.4, 0.6)),
                seed.wrapping_add_signed(t as i64),
                0,
                0.06,
                rot(2.0, 3.0, t),
                [0.5, 0.6],
            ),
            0.04,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 6565;
    let r_top = base_dims(25.0).2;
    let mut f = yokai::new_field(cfg, 25.0, 28.2, 0.088);
    let mut g = yokai::new_field(cfg, 25.0, 28.2, 0.088);
    g.add(floor(cfg, r_top, seed), 0.0);
    house(cfg, &mut g, seed + 20);
    tansu(cfg, &mut g, seed + 40);
    litter(cfg, &mut g, seed + 60);
    lamp(cfg, &mut g);
    rat(cfg, &mut g);
    kilt(cfg, &mut f);
    body(cfg, &mut f);
    head(cfg, &mut f);
    hair(cfg, &mut f, seed);
    arms(cfg, &mut f);
    tongue(cfg, &mut f);
    yokai::merge(&mut f, &g, 0.05);
    let m = yokai::finish(cfg, &mut f, 25.0, 0.0)?;
    let head_top = HEAD.p(v(0.0, 0.35, 2.1))[2];
    figure(m, &[("head_top", head_top)])
}
