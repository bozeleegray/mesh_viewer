//! Plague Zombie, Medium, 25 mm base: a victim of the pestilence thrown on the dead-cart too late or too early, bloated
//! with it, walking the street and ringing the corpse-collector's own bell.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{Cloth, Drape, SKEW, axes, lay, on};
use crate::kits::robed;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Local, Prim, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(1.0, -4.0, 20.5), r: rot(-8.0, 24.0, -8.0), s: 1.28 });
static CHEST: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, -1.3, 15.6), r: rot(20.0, 4.0, 6.0), s: 1.0 });
const BELLY: V3 = v(0.1, -1.9, 12.0);
const SH_R: V3 = v(-3.2, -1.4, 17.4);
const EL_R: V3 = v(-6.5, -0.4, 15.4);
const WR_R: V3 = v(-7.3, -2.6, 18.9);
const SH_L: V3 = v(3.2, -2.2, 17.2);
const EL_L: V3 = v(5.9, -2.0, 14.2);
const WR_L: V3 = v(5.5, -4.7, 16.3);
const D_TOP: V3 = v(5.7, 6.0, 9.6);
static BELL_AX: LazyLock<V3> = LazyLock::new(|| v(-0.42, -0.3, -1.0).unit());
static BELL_C: LazyLock<V3> = LazyLock::new(|| WR_R + v(-0.55, -1.35, 0.35));
/// Bandage of half width w laid flat along the points P with surface normals N; it is lightly creased along its length.
fn strip(pp: &[V3], nn: &[V3], w: f64, half: f64, wr: f64, seed: f64, crease: f64) -> impl Prim + 'static {
    let k = linspace(0.0, 1.0, pp.len()).collect::<Vec<_>>();
    let line = |q: &[V3]| [0, 1, 2].map(|i| Pchip::new(k.clone(), q.iter().map(|q| q[i]).collect()));
    let (cc, mm) = (line(pp), line(&nn.iter().map(|q| q.unit()).collect::<Vec<_>>()));
    let skin = |u: f64, vv: f64| {
        let (t, n) = (V3([0, 1, 2].map(|i| cc[i].slope(u))), V3([0, 1, 2].map(|i| mm[i].at(u))));
        let s = n.cross(t);
        let s = s / (s.len() + 1e-9);
        let e = (2.0 * vv - 1.0) * (1.0 + 0.12 * (23.0 * u + seed).sin() + 0.1 * (41.0 * u).sin());
        V3([0, 1, 2].map(|i| cc[i].at(u)))
            + s * (w * e)
            + n * (wr * (crease * e + 1.5 * (5.0 * u + seed).sin()).sin() - 0.22 * w * e * e)
    };
    Cloth::new(skin, half, 12.0)
}

fn body(cfg: &Cfg, f: &mut Field) {
    robed::leg(cfg, f, [v(1.5, 0.2, 9.6), v(2.7, -3.4, 6.2), v(2.7, -3.9, 1.5)], v(0.12, -1.0, 0.0), 0.3, 1.1, 1.12);
    // dragged, turned out
    robed::leg(cfg, f, [v(-1.6, 0.6, 9.4), v(-2.9, 0.6, 5.3), v(-4.1, 4.4, 1.7)], v(-0.8, -0.75, 0.0), 0.3, 1.1, 1.12);
    let cc = *CHEST;
    f.add(Ellipsoid(v(0.0, 0.5, 9.8), v(2.9, 2.2, 1.9), M3::ID), 0.5); // hips
    f.add(Ellipsoid(BELLY, v(3.45, 3.1, 2.75), rot(-10.0, 0.0, 0.0)), 0.6);
    f.add(Ellipsoid(BELLY + v(0.0, -0.75, -0.95), v(3.0, 2.6, 1.75), M3::ID), 0.6); // it sags over the rope
    f.add(cc.ell(v(0.0, 0.0, 0.0), v(2.7, 1.9, 2.5), M3::ID), 0.8);
    f.add(limb(&[SH_R, cc.p(v(0.0, 0.6, 1.9)), SH_L], &[1.25, 1.35, 1.25], 6), 0.5);
    for s in [-1.0, 1.0] {
        f.add(cc.ell(v(s * 1.25, -1.45, 0.5), v(1.25, 0.65, 0.95), rot(0.0, s * 18.0, 0.0)), 0.35); // slack breast
        // collarbones
        f.add(
            limb(&[cc.p(v(s * 0.4, -1.45, 1.95)), cc.p(v(s * 1.6, -1.2, 2.3)), cc.p(v(s * 2.8, -0.2, 1.9))], &vec![0.36; 3], 5),
            0.15,
        );
        f.add(cc.ell(v(s * 1.5, 1.45, 0.6), v(1.1, 0.5, 1.4), rot(0.0, s * -14.0, 0.0)), 0.3); // shoulder blades
    }
    f.add(limb(&[cc.p(v(0.0, 0.5, 1.7)), HEAD.p(v(-0.1, 0.8, -0.7))], &[1.25, 1.05], 4), 0.4);
    for s in [-1.0, 1.0] {
        f.add(limb(&[cc.p(v(s * 0.45, -1.2, 2.0)), HEAD.p(v(s * 1.0, 0.2, -0.8))], &[0.34, 0.34], 3), 0.15); // neck cords
    }
    for i in 0..8 {
        // spine
        let c = cc.p(v(0.0, 0.0, 1.7 - 0.85 * i as f64));
        f.add(Sphere(on(f, c, cc.r * v(0.0, 1.0, 0.1), -0.05, 9.0), cfg.pick(0.42, 0.5)), 0.18);
    }
    robed::arm(f, SH_R, EL_R, WR_R, 1.2);
    robed::arm(f, SH_L, EL_L, WR_L, 1.2);
}

/// The skin of the right flank has rotted through to the ribs.
fn flank(cfg: &Cfg, f: &mut Field) {
    let cc = *CHEST;
    let d = cc.r * v(-0.86, -0.5, 0.0).unit();
    let pp = [0.55, -0.45, -1.35].into_iter().map(|z| on(f, cc.p(v(0.0, 0.1, z)), d, 0.0, 9.0)).collect::<Vec<_>>();
    for (p, r) in pp.iter().copied().zip([0.85, 1.05, 0.8].into_iter()) {
        f.sub(Sphere(p + d * 0.22, r), 0.12);
    }
    for i in 0..cfg.choose(4, 3) {
        let z = 0.95 - cfg.pick(0.72, 1.0) * i as f64;
        let mut qq = Vec::new();
        for a in [-8.0_f64, 12.0, 32.0, 52.0, 72.0] {
            let t = a.to_radians();
            qq.push(cc.p(v(-2.62 * t.cos(), 0.05 - 1.85 * t.sin(), z - 0.35 * t.sin())));
        }
        f.add(limb(&qq, &vec![cfg.pick(0.32, 0.56); 5], 4), 0.06);
    }
}

/// A split in the belly, its lips curled back, with a loop of gut slipping out.
fn rent(cfg: &Cfg, f: &mut Field) {
    let c = BELLY + v(-0.5, 0.0, 0.0);
    let pp = [[-0.75, 1.25], [-0.35, 0.5], [0.1, -0.3], [0.55, -1.1]]
        .into_iter()
        .map(|[x, z]| on(f, c + v(x, 0.0, z), v(0.06, -1.0, -0.02), 0.0, 9.0))
        .collect::<Vec<_>>();
    f.sub(limb(&pp, &[0.18, 0.42, 0.52, 0.2], 5), 0.12);
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &pp.iter()
                    .copied()
                    .zip([0.18, 0.6, 0.7, 0.2].into_iter())
                    .map(|(p, w)| p + v(s * w, 0.02, s * w * 0.4))
                    .collect::<Vec<_>>(),
                &[0.24, 0.3, 0.32, 0.24],
                5,
            ),
            0.12,
        );
    }
    let g = pp[2] + v(0.0, 0.1, 0.1);
    f.add(
        limb(
            &[
                g + v(-0.15, 0.25, 0.4),
                g + v(-0.3, -0.5, -0.1),
                g + v(-0.75, -0.75, -1.3),
                g + v(-0.05, -0.75, -2.0),
                g + v(0.45, -0.55, -1.2),
                g + v(0.2, 0.2, -0.2),
            ],
            &vec![cfg.pick(0.42, 0.56); 6],
            6,
        ),
        0.05,
    );
}

/// Swelling of radius r where the ray from c along d leaves the body. kind: 0 whole with a head, 1 burst and weeping.
fn bubo(cfg: &Cfg, f: &mut Field, c: V3, d: V3, r: f64, kind: f64, rng: &mut Rng) {
    let d = d.unit();
    let p = on(f, c, d, 0.0, 4.2); // short reach: the ray must not land on an arm in front of the trunk
    let (u, vv) = (axes(d, SKEW).0[0], axes(d, SKEW).0[1]);
    f.add(Sphere(p - d * 0.25 * r, r), 0.22);
    for _ in 0..3 {
        // small ones round it
        let t = rng.uniform(0.0, 2.0 * PI);
        let q = on(f, p - d * 1.2 * r + (u * t.cos() + vv * t.sin()) * r * 1.2, d, -0.1 * r, 3.0);
        f.add(Sphere(q, r * rng.uniform(0.34, 0.5)), 0.14);
    }
    if kind != 0.0 {
        f.sub(Sphere(p + d * r * 0.8, r * 0.52), 0.1);
        if !cfg.fdm {
            for i in 0..2 {
                // weeping runs, down the skin
                let b = p + d * r * 0.2 + u * (i as f64 - 0.5) * r * 0.7;
                let ll = rng.uniform(1.0, 1.9);
                let qq = [0.3, 0.6, 1.0]
                    .into_iter()
                    .map(|t| on(f, c + v(0.0, 0.0, -ll * t) + (b - p) * 0.8, d, -0.08, 4.2))
                    .collect::<Vec<_>>();
                f.add(limb(&[vec![b], qq].concat(), &[0.2, 0.2, 0.22, 0.32], 4), 0.2);
            }
        }
    } else {
        f.add(Sphere(p + d * r * 0.68, r * 0.34), 0.06);
    }
}

fn buboes(cfg: &Cfg, f: &mut Field, seed: u64) {
    let mut rng = Rng::new(seed);
    let cc = *CHEST;
    let nn = (cc.p(v(0.0, 0.5, 1.7)) + HEAD.p(v(0.0, 0.8, -0.7))) / 2.0;
    bubo(cfg, f, nn, v(-1.0, -0.55, 0.1), 0.85, 1.0, &mut rng);
    bubo(cfg, f, nn + v(0.0, 0.0, -0.2), v(-0.5, 1.0, 0.2), 0.7, 0.0, &mut rng);
    bubo(cfg, f, cc.p(v(0.6, 0.0, 1.0)), cc.r * v(1.0, -0.65, -0.1), 0.9, 0.0, &mut rng); // left armpit
    bubo(cfg, f, cc.p(v(0.2, 0.0, 0.6)), cc.r * v(0.35, -1.0, 0.05), 0.6, 1.0, &mut rng);
    bubo(cfg, f, BELLY, v(0.95, -0.6, 0.15), 0.8, 1.0, &mut rng);
    bubo(cfg, f, BELLY, v(0.4, -1.0, 0.45), 0.5, 0.0, &mut rng);
    bubo(cfg, f, BELLY, v(-1.0, -0.25, -0.05), 0.62, 0.0, &mut rng);
    bubo(cfg, f, cc.p(v(0.0, 0.0, -0.4)), cc.r * v(-0.75, 1.0, 0.1), 0.85, 1.0, &mut rng); // back
    bubo(cfg, f, cc.p(v(0.0, 0.0, 0.6)), cc.r * v(0.65, 1.0, 0.3), 0.6, 0.0, &mut rng);
    bubo(cfg, f, cc.p(v(0.0, 0.0, -1.6)), cc.r * v(0.5, 1.0, -0.1), 0.7, 0.0, &mut rng);
    bubo(cfg, f, SH_L * 0.55 + EL_L * 0.45, v(0.8, 0.35, 0.5), 0.55, 0.0, &mut rng);
    bubo(cfg, f, SH_R * 0.5 + EL_R * 0.5, v(-0.2, -0.8, 0.7), 0.6, 1.0, &mut rng);
    bubo(cfg, f, v(2.1, -1.7, 7.9), v(0.9, -0.6, 0.1), 0.6, 0.0, &mut rng); // thigh
    bubo(cfg, f, v(2.7, -3.7, 3.9), v(1.0, 0.3, 0.1), 0.5, 1.0, &mut rng);
}

/// Blotches and sagging over everything added so far.
fn skin(cfg: &Cfg, f: &mut Field, seed: u64) {
    let (n1, n2) = (Noise3::new(1.3, seed), Noise3::new(0.55, seed + 1));
    let deep = cfg.pick(0.05, 0.02);
    f.map(|p, d| {
        let d = f64::from(d);
        if d.abs() < 0.5 { d + 0.07 * (1.0 - n1.at(p).abs() / 0.16).clamp(0.0, 1.0) + deep * n2.at(p) } else { d } // veined, blotched
    });
}

fn head(cfg: &Cfg, f: &mut Field) {
    let ll = *HEAD;
    let mut ops = Vec::new();
    ops.push(add(ll.ell(v(0.0, 0.35, 0.75), v(1.6, 1.85, 1.6), M3::ID), 0.25));
    ops.push(add(ll.ell(v(0.0, -0.55, -0.3), v(1.25, 1.2, 1.2), M3::ID), 0.4));
    // jaw off its hinge on the right, hanging askew
    let jt = Local { c: ll.p(v(-0.12, -0.35, -1.55)), r: ll.r * rot(16.0, 13.0, 6.0), s: ll.s };
    ops.push(add(
        limb(
            &[
                jt.p(v(-1.15, 0.5, 0.75)),
                jt.p(v(-0.95, -0.45, -0.4)),
                jt.p(v(0.0, -1.15, -0.75)),
                jt.p(v(0.95, -0.45, -0.4)),
                jt.p(v(1.15, 0.5, 0.75)),
            ],
            &[0.36, 0.44, 0.56, 0.44, 0.36],
            6,
        ),
        0.3,
    ));
    ops.push(add(jt.ell(v(0.0, 0.05, -0.5), v(1.0, 1.0, 0.45), M3::ID), 0.3)); // floor of the mouth
    // slack throat
    ops.push(add(limb(&[jt.p(v(0.0, 0.2, -0.6)), jt.p(v(0.0, 1.2, -0.9)), ll.p(v(0.0, 0.9, -2.0))], &[0.8, 0.9, 1.0], 4), 0.4));
    // cheek still whole on the left
    ops.push(add(
        limb(&[ll.p(v(1.2, -0.45, -0.5)), jt.p(v(1.05, -0.1, 0.2)), jt.p(v(0.9, -0.5, -0.35))], &[0.4, 0.38, 0.42], 4),
        0.3,
    ));
    ops.push(sub(ll.ell(v(-0.05, -1.35, -1.3), v(0.78, cfg.pick(0.95, 0.65), cfg.pick(0.62, 0.52)), rot(0.0, 8.0, 0.0)), 0.1));
    // swollen tongue
    ops.push(add(
        limb(
            &[jt.p(v(0.1, -0.2, 0.1)), jt.p(v(0.25, -1.05, 0.12)), jt.p(v(0.45, -1.6, -0.35))],
            &[0.4, 0.38, cfg.pick(0.3, 0.46)],
            5,
        ),
        0.08,
    ));
    for s in [-1.0, 1.0] {
        // brow
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.12, -1.7, 0.72)), ll.p(v(s * 0.75, -1.58, 0.92 + 0.12 * s)), ll.p(v(s * 1.35, -0.8, 0.6))],
                &[cfg.pick(0.26, 0.36), cfg.pick(0.3, 0.42), cfg.pick(0.22, 0.36)],
                6,
            ),
            cfg.pick(0.22, 0.3),
        ));
        // cheekbone
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.75, -1.42, -0.28)), ll.p(v(s * 1.25, -0.75, -0.18)), ll.p(v(s * 1.45, 0.1, 0.05))],
                &[0.32, 0.34, 0.24],
                5,
            ),
            0.15,
        ));
        ops.push(sub(
            ll.ell(v(s * 0.64, -1.65, 0.22), v(0.46, cfg.pick(0.55, 0.42), cfg.pick(0.4, 0.34)), M3::ID),
            cfg.pick(0.1, 0.2),
        ));
        ops.push(add(ll.ell(v(s * 1.62, 0.35, 0.1), v(cfg.pick(0.3, 0.5), 0.46, 0.66), rot(12.0, 0.0, s * 25.0)), 0.12)); // ear
        if !cfg.fdm {
            ops.push(sub(ll.ell(v(s * 1.88, 0.2, 0.15), v(0.16, 0.2, 0.34), M3::ID), 0.06));
        }
    }
    ops.push(sub(ll.ell(v(-0.64, -1.35, 0.22), v(0.36, 0.55, 0.32), M3::ID), 0.08)); // empty socket
    ops.push(add(ll.sphere(v(0.64, -1.3, 0.2), cfg.pick(0.42, 0.48)), cfg.pick(0.0, 0.1))); // bulging eye
    if !cfg.fdm {
        ops.push(sub(ll.sphere(v(0.6, -1.78, 0.14), 0.13), 0.02));
        // bag under it
        ops.push(add(
            limb(&[ll.p(v(0.2, -1.55, 0.12)), ll.p(v(0.64, -1.72, -0.2)), ll.p(v(1.08, -1.35, 0.1))], &[0.17, 0.2, 0.17], 5),
            0.06,
        ));
    }
    // stump of the nose
    ops.push(add(
        limb(&[ll.p(v(0.0, -1.62, 0.55)), ll.p(v(0.0, -1.86, 0.12))], &[cfg.pick(0.27, 0.4), cfg.pick(0.3, 0.46)], 3),
        cfg.pick(0.12, 0.25),
    ));
    for s in cfg.choose(&[-1.0, 1.0][..], &[]).iter().copied() {
        ops.push(sub(ll.ell(v(s * 0.17, -1.85, -0.28), v(0.13, 0.4, 0.27), rot(0.0, s * -14.0, 0.0)), 0.04));
    }
    // upper teeth, bared past the corner on the right where the cheek has gone
    ops.push(sub(ll.ell(v(-1.15, -1.0, -0.85), v(0.42, 0.62, 0.42), M3::ID), 0.1));
    ops.push(add(
        limb(
            &[ll.p(v(-1.05, -0.55, -0.72)), ll.p(v(-0.72, -1.2, -0.68)), ll.p(v(0.0, -1.52, -0.66)), ll.p(v(0.72, -1.2, -0.68))],
            &[0.3, 0.32, 0.32, 0.28],
            5,
        ),
        0.08,
    ));
    for a in cfg.choose(&[-78.0_f64, -57.0, -36.0, -15.0, 8.0, 50.0][..], &[-50.0, -10.0, 30.0]).iter().copied() {
        let t = a.to_radians();
        let q = v(1.0 * t.sin(), -0.42 - 1.08 * t.cos(), -0.85);
        let ln = if a != -15.0 { 0.42 } else { 0.3 };
        ops.push(add(ll.cone(q, q + v(0.0, 0.03, -ln), cfg.pick(0.21, 0.4), cfg.pick(0.17, 0.4)), 0.03));
    }
    for a in cfg.choose(&[-55.0_f64, -28.0, 22.0, 48.0][..], &[]).iter().copied() {
        let t = a.to_radians();
        let q = jt.p(v(0.88 * t.sin(), -0.1 - 1.0 * t.cos(), -0.35));
        ops.push(add(Cone(q, q + jt.r * v(0.0, 0.0, 0.5), 0.26, 0.21), 0.03));
    }
    f.apply_ops(&ops);
    // lank hair, in patches; the scalp shows between
    for (i, V3([a, z, ln])) in [
        v(150.0, 1.5, 2.6),
        v(168.0, 0.9, 3.0),
        v(205.0, 1.2, 3.2),
        v(232.0, 0.8, 3.4),
        v(268.0, 1.2, 3.1),
        v(292.0, 0.7, 3.3),
        v(318.0, 1.3, 2.9),
        v(344.0, 1.0, 2.4),
        v(20.0, 1.7, 2.3),
    ]
    .into_iter()
    .step_by(cfg.choose(1, 2))
    .enumerate()
    {
        let t = (a - 180.0).to_radians(); // 0: its left; 90: back
        let o = v(t.cos(), if t > 0.0 { t.sin() } else { t.sin() * 0.5 }, 0.0);
        let o = v(-o[0], if ![150.0, 20.0].contains(&a) { o[1].abs() } else { -0.25 }, 0.0);
        let r0 = on(f, ll.p(v(0.0, 0.35, 0.8)), ll.r * (o + v(0.0, 0.0, z * 0.55)).unit(), -0.1, 9.0);
        let r1 = on(f, ll.p(v(0.0, 0.35, 0.1)), ll.r * (o + v(0.0, 0.0, 0.05)).unit(), 0.12, 9.0);
        let tip = r1 + ll.r * o * 0.25 + v(0.1 * (i as f64 * 2.1).sin(), 0.1, -0.55 * ln);
        f.add(yokai::rod(cfg, &[r0, (r0 + r1) / 2.0 + ll.r * o * 0.25, r1, tip], &[0.36, 0.44, 0.4, 0.3], 6), 0.1);
    }
}

/// The strip that tied the jaw shut: still round the crown, one end hanging loose by the left cheek.
fn jaw_band(cfg: &Cfg, f: &mut Field) {
    let ll = *HEAD;
    let mut pp = Vec::new();
    for a in linspace(-100.0, 96.0, 11) {
        let t = a.to_radians();
        pp.push(on(f, ll.p(v(0.0, 0.1, 0.4)), ll.r * v(t.sin(), 0.16 + 0.08 * (3.0 * t).sin(), t.cos()), 0.0, 9.0));
    }
    f.add(
        strip(
            &pp,
            &pp.iter().copied().map(|p| p - ll.p(v(0.0, 0.1, 0.2))).collect::<Vec<_>>(),
            0.5,
            cfg.pick(0.34, 0.5),
            0.05,
            1.0,
            5.0,
        ),
        0.06,
    );
    let e = pp[pp.len() - 1];
    f.add(
        yokai::cloth(
            cfg,
            &[e + v(0.1, -0.5, 0.3), e + v(0.15, 0.5, 0.3)],
            &[e + v(1.5, -0.2, -4.0), e + v(1.6, 0.8, -4.4)],
            &Drape {
                wave: 0.25,
                n: 0.6,
                rag: 1.5,
                seed: 1.0,
                belly: 0.45,
                out: v(1.0, 0.3, 0.1),
                size: 6.0,
                half: Some(cfg.pick(0.33, 0.56)),
            },
        ),
        0.12,
    );
    let k = ll.p(v(1.6, 0.0, 0.6));
    f.add(Sphere(on(f, ll.p(v(0.0, 0.1, 0.4)), k - ll.p(v(0.0, 0.1, 0.4)), 0.0, 9.0), 0.55), 0.12);
}

/// Winding sheet: torn panels from the rope at the hips, a band over the left shoulder.
fn sheet(cfg: &Cfg, f: &mut Field) {
    let half = cfg.pick(0.36, 0.57);
    f.add(
        robed::robe(
            &[[7.6, 0.0, 0.4, 2.9, 2.35], [8.8, 0.0, 0.35, 3.0, 2.5], [9.9, 0.0, 0.25, 2.95, 2.45]],
            9.0,
            &[[7.0, 0.15], [10.0, 0.08]],
            0.6,
            2.0,
            0.0,
        ),
        0.25,
    );
    let ring = |a: f64, r: f64, z: f64| {
        let t = a.to_radians();
        v(3.15 * r * t.cos(), 0.35 + 2.65 * r * t.sin(), z)
    };
    // from, to (degrees; -90 is the front), length, flare, rag, seed
    for [a0, a1, ln, fl, rag, sd] in [
        [-140.0, -72.0, 5.4, 1.12, 1.5, 0.4],
        [-76.0, -30.0, 3.4, 1.12, 1.7, 2.2],
        [-12.0, 40.0, 5.6, 1.2, 1.7, 3.0],
        [44.0, 92.0, 6.6, 1.35, 1.3, 5.1],
        [96.0, 140.0, 4.4, 1.35, 1.9, 1.2],
        [146.0, 190.0, 6.0, 1.25, 1.5, 4.0],
        [194.0, 228.0, 3.2, 1.15, 1.8, 6.0],
    ] {
        let tt = linspace(a0, a1, 4).map(|a| ring(a, 1.0, 9.0)).collect::<Vec<_>>();
        let bb = linspace(a0 + 4.0, a1 - 2.0, 4).map(|a| ring(a, fl, 9.0 - ln)).collect::<Vec<_>>();
        let m = ((a0 + a1) / 2.0).to_radians();
        f.add(
            yokai::cloth(
                cfg,
                &tt,
                &bb,
                &Drape {
                    wave: 0.3,
                    n: 1.6,
                    rag: rag,
                    seed: sd,
                    belly: 0.35,
                    out: v(m.cos(), m.sin(), 0.0),
                    size: 7.0,
                    half: Some(half),
                },
            ),
            0.15,
        );
    }
    // rope under the belly, twisted, knotted in front
    for dz in [0.0, 0.72] {
        let mut pp = Vec::new();
        for t in linspace(0.0, 2.0 * PI, 97) {
            let c = v(0.0, 0.3, 9.0 + dz + 0.45 * t.sin());
            pp.push(c + v(3.22 * t.cos(), 2.75 * t.sin(), 0.0));
        }
        f.add(yokai::rod(cfg, &pp, &[0.4, 0.4], 1), 0.05);
        if !cfg.fdm {
            for i in (0..96).step_by(2) {
                // strands
                let d = (pp[i + 1] - pp[i]).unit();
                let o = (pp[i] - v(0.0, 0.3, pp[i][2])).unit();
                f.sub(
                    Cone(
                        pp[i] + o * 0.42 + v(0.0, 0.0, 0.3) - d * 0.16,
                        pp[i] + o * 0.42 - v(0.0, 0.0, 0.3) + d * 0.16,
                        0.08,
                        0.08,
                    ),
                    0.04,
                );
            }
        }
    }
    let kn = v(1.4, -2.6, 8.9);
    f.add(Sphere(kn, 0.78), 0.1);
    for pp in [[v(0.3, -0.5, -1.2), v(0.0, -0.4, -2.8)], [v(0.9, -0.3, -0.9), v(1.2, -0.2, -2.1)]] {
        f.add(yokai::rod(cfg, &[kn, kn + pp[0], kn + pp[1]], &[0.4, 0.4, 0.4], 6), 0.06);
        f.add(Sphere(kn + pp[1], cfg.pick(0.52, 0.62)), 0.06);
    }
}

/// Two turns of the sheet from the left shoulder across the chest to the right hip, and up the back.
fn shoulder_band(cfg: &Cfg, f: &mut Field) {
    let cc = *CHEST;
    let way = [
        [v(1.9, 0.2, 17.2), v(0.35, -0.5, 1.0)],
        [cc.p(v(1.1, 0.0, 1.3)), v(0.2, -1.0, 0.35)],
        [cc.p(v(0.2, 0.0, 0.0)), v(0.0, -1.0, 0.0)],
        [cc.p(v(-0.7, 0.0, -1.6)), v(-0.2, -1.0, 0.0)],
        [v(-1.4, 0.0, 11.4), v(-0.75, -1.0, 0.0)],
        [v(-1.4, 0.4, 10.0), v(-1.0, -0.35, 0.0)],
    ];
    let back = [
        [v(1.9, 0.2, 17.2), v(0.35, -0.2, 1.0)],
        [cc.p(v(1.4, 0.0, 1.2)), v(0.3, 1.0, 0.5)],
        [cc.p(v(0.3, 0.0, -0.4)), v(0.0, 1.0, 0.0)],
        [v(-0.8, 0.0, 12.0), v(-0.3, 1.0, 0.0)],
        [v(-1.4, 0.4, 10.0), v(-0.8, 0.8, 0.0)],
    ];
    for (ww, y) in [(&way[..], -1.0), (&back[..], 1.0)] {
        let pp = ww.iter().map(|&[c, d]| on(f, c, d, 0.05, 9.0)).collect::<Vec<_>>();
        f.add(
            strip(&pp, &ww.iter().map(|&[_, d]| d).collect::<Vec<_>>(), 0.95, cfg.pick(0.36, 0.55), cfg.pick(0.12, 0.05), y, 5.0),
            0.06,
        );
    }
    let e = on(f, cc.p(v(1.6, 0.0, 1.2)), v(0.3, 1.0, 0.5), 0.1, 9.0);
    // loose end
    f.add(
        yokai::cloth(
            cfg,
            &[e + v(-0.7, 0.0, 0.0), e + v(0.8, -0.2, 0.1)],
            &[e + v(-0.2, 1.7, -4.0), e + v(1.5, 1.4, -3.4)],
            &Drape {
                wave: 0.3,
                n: 0.8,
                rag: 1.6,
                seed: 2.0,
                belly: 0.6,
                out: v(0.0, 1.0, 0.2),
                size: 6.0,
                half: Some(cfg.pick(0.36, 0.57)),
            },
        ),
        0.15,
    );
}

/// The corpse-collector's hand-bell, swung out: turned grip, waist and lip, clapper, a crack up from the lip.
fn bell(cfg: &Cfg, f: &mut Field) {
    let (c, d) = (*BELL_C, *BELL_AX);
    let bb = Local { c: c, r: axes(d, SKEW), s: 1.0 }; // local z runs from the grip to the mouth
    robed::grip(cfg, f, WR_R, -d, c, 0.42, 1.0);
    f.add(bb.cone(v(0.0, 0.0, -1.7), v(0.0, 0.0, 2.2), cfg.pick(0.42, 0.55), cfg.pick(0.42, 0.55)), 0.05);
    f.add(bb.sphere(v(0.0, 0.0, -2.2), 0.62), 0.08);
    f.add(Ring(bb.p(v(0.0, 0.0, 2.05)), d.unit(), 0.42, cfg.pick(0.3, 0.4)), 0.05);
    f.add(
        limb(&[2.6, 3.1, 4.2, 5.2].into_iter().map(|z| bb.p(v(0.0, 0.0, z))).collect::<Vec<_>>(), &[0.75, 1.08, 1.25, 1.72], 5),
        0.05,
    );
    f.sub(bb.cuboid(v(0.0, 0.0, 7.05), v(2.4, 2.4, 1.5), 0.0, M3::ID), 0.03);
    f.add(Ring(bb.p(v(0.0, 0.0, 5.4)), d.unit(), 1.62, cfg.pick(0.34, 0.5)), 0.08);
    f.add(Ring(bb.p(v(0.0, 0.0, 3.5)), d.unit(), 1.08, cfg.pick(0.24, 0.36)), 0.05);
    f.sub(bb.cone(v(0.0, 0.0, 4.7), v(0.0, 0.0, 6.6), cfg.pick(0.8, 0.6), cfg.pick(1.55, 1.2)), 0.05);
    f.add(bb.cone(v(0.0, 0.0, 4.0), v(0.35, 0.2, 5.6), cfg.pick(0.34, 0.5), cfg.pick(0.34, 0.5)), 0.05);
    f.add(bb.sphere(v(0.4, 0.25, 5.8), 0.62), 0.05);
    if !cfg.fdm {
        let t = 215.0_f64.to_radians();
        let q = [v(2.0, 0.0, 5.6), v(1.75, 0.14, 4.9), v(1.45, -0.08, 4.4), v(1.3, 0.1, 3.9)]
            .into_iter()
            .map(|V3([r, o, z])| bb.p(v(r * (t + o).cos(), r * (t + o).sin(), z)))
            .collect::<Vec<_>>();
        f.sub(limb(&q, &[0.17, 0.15, 0.12, 0.07], 3), 0.03);
    }
}

/// Reaching hand, palm to the viewer.
fn claw(cfg: &Cfg, f: &mut Field) {
    let d = v(0.05, -0.62, 0.78).unit();
    let palm = v(-0.1, -0.78, -0.62).unit();
    let ops = robed::hand(cfg, WR_L, d, palm, [52.0, 26.0, 38.0, 64.0], 0.34, 1.6, -1.0);
    f.apply_ops(&ops);
}

/// Rat of body length about 3.6 s, nose along -y before the turn.
fn rat(cfg: &Cfg, g: &mut Field, p: V3, yaw: f64, s: f64, pitch: f64, tail: &[V3], up: f64) {
    let ll = Local { c: p, r: rot(pitch, 0.0, yaw), s: s };
    g.add(ll.ell(v(0.0, 0.6, 0.85), v(0.95, 1.35, 0.95), M3::ID), 0.2);
    g.add(ll.ell(v(0.0, -0.6, 0.85), v(0.72, 1.0, 0.72), M3::ID), 0.35);
    g.add(ll.cone(v(0.0, -1.4, 1.1 + up), v(0.0, -2.45, 0.8 + up), 0.62, cfg.pick(0.35, 0.52)), 0.25);
    for q in [-1.0, 1.0] {
        g.add(
            ll.ell(v(q * 0.52, -1.05, 1.5 + up), v(cfg.pick(0.42, 0.5), cfg.pick(0.36, 0.55), cfg.pick(0.4, 0.45)), M3::ID),
            cfg.pick(0.15, 0.25),
        );
        g.add(ll.cone(v(q * 0.65, 0.9, 0.5), v(q * 0.85, 0.1, 0.15), cfg.pick(0.54, 0.62), cfg.pick(0.38, 0.58)), 0.12);
        g.add(ll.cone(v(q * 0.5, -0.9, 0.5), v(q * 0.6, -1.5, 0.12), cfg.pick(0.38, 0.58), cfg.pick(0.36, 0.58)), 0.1);
        if !cfg.fdm {
            g.sub(ll.sphere(v(q * 0.42, -1.85, 1.25 + up), 0.11), 0.02);
        }
    }
    g.add(
        yokai::rod(
            cfg,
            &[vec![ll.p(v(0.0, 1.6, 0.6))], tail.iter().copied().map(|t| ll.p(t) + v(0.0, 0.0, 0.25)).collect::<Vec<_>>()]
                .concat(),
            &[0.42, 0.38, 0.33, 0.31],
            6,
        ),
        0.08,
    );
}

/// Wheel off the dead-cart, propped on its stub of axle, a spoke snapped and the rim broken.
fn wheel(cfg: &Cfg, g: &mut Field) {
    let ww = Local { c: v(-5.0, 7.2, 4.3), r: rot(74.0, 0.0, 24.0), s: 1.0 }; // local z is the axle
    let rr = 4.3;
    g.add(Ring(ww.p(v(0.0, 0.0, 0.0)), ww.r.0[2].unit(), rr, 0.55), 0.05);
    g.add(Ring(ww.p(v(0.0, 0.0, 0.0)), ww.r.0[2].unit(), rr + 0.25, 0.5), 0.05);
    g.sub(ww.cuboid(v(rr * 1.25_f64.cos(), rr * 1.25_f64.sin(), 0.0), v(0.75, 1.2, 1.4), 0.1, rot(0.0, 0.0, 80.0)), 0.05);
    let n = cfg.choose(10, 8);
    for i in 0..n {
        let t = 2.0 * PI * i as f64 / n as f64 + 0.1;
        let u = v(t.cos(), t.sin(), 0.0);
        if [2].contains(&i) {
            g.add(ww.cone(u * 0.8, u * 2.3 + v(0.1, 0.0, 0.0), cfg.pick(0.36, 0.55), cfg.pick(0.36, 0.55)), 0.06); // snapped
        } else {
            g.add(ww.cone(u * 0.8, u * rr, cfg.pick(0.36, 0.55), cfg.pick(0.32, 0.55)), 0.06);
        }
    }
    g.add(ww.cone(v(0.0, 0.0, -0.5), v(0.0, 0.0, 0.5), 1.0, 1.0), 0.08);
    g.add(ww.cone(v(0.0, 0.0, 0.0), v(0.0, 0.0, 1.4), 0.55, 0.55), 0.08);
    g.add(Ring(ww.p(v(0.0, 0.0, 0.75)), ww.r.0[2].unit(), 0.72, 0.34), 0.05);
    g.add(ww.cone(v(0.0, 0.0, 0.0), v(0.0, 0.0, -2.2), 0.6, 0.6), 0.08);
    g.add(Cone(ww.p(v(0.0, 0.0, -2.1)), v(-6.6, 9.3, 0.2), 0.62, 0.7), 0.1); // broken shaft under the axle
}

/// House door wrenched off its hinges, daubed with the cross that shut the sick in.
fn door(cfg: &Cfg, g: &mut Field) {
    let diam = Local { c: v(5.4, 6.9, 4.2), r: rot(-14.0, 4.0, -26.0), s: 1.0 }; // face toward -y
    let w = 1.15;
    for (i, h) in [4.6, 5.4, 4.9].into_iter().enumerate() {
        let x = (i as f64 - 1.0) * 2.0 * w;
        g.add(diam.cuboid(v(x, 0.0, h - 5.0), v(w - 0.06, cfg.pick(0.5, 0.65), h), 0.12, M3::ID), 0.05);
        if !cfg.fdm {
            for q in [-0.45, 0.2, 0.62] {
                // grain
                g.sub(
                    limb(
                        &[
                            diam.p(v(x + q, -0.55, -3.5)),
                            diam.p(v(x + q + 0.12, -0.55, 0.0)),
                            diam.p(v(x + q - 0.1, -0.55, h * 0.8)),
                        ],
                        &[0.07, 0.11, 0.05],
                        4,
                    ),
                    0.05,
                );
            }
        }
    }
    for (i, h) in [9.2, 10.8, 9.8].into_iter().enumerate() {
        // torn tops
        let x = (i as f64 - 1.0) * 2.0 * w;
        g.sub(diam.cuboid(v(x + 0.7, 0.0, h - 4.7), v(0.9, 1.2, 0.8), 0.05, rot(0.0, 38.0, 0.0)), 0.04);
    }
    // painted cross, running at the ends
    let t = cfg.pick(0.72, 0.9);
    g.add(limb(&[diam.p(v(-0.1, -t, 4.0)), diam.p(v(0.0, -t, 1.0)), diam.p(v(0.15, -t, -2.4))], &[0.42, 0.5, 0.42], 5), 0.05);
    g.add(limb(&[diam.p(v(-2.3, -t, 1.2)), diam.p(v(0.0, -t, 1.5)), diam.p(v(2.3, -t, 1.7))], &[0.4, 0.48, 0.4], 5), 0.05);
    for V3([x, z, ln]) in
        cfg.choose(&[v(-2.0, 1.1, 1.3), v(-1.1, 1.2, 0.8), v(1.3, 1.5, 1.6), v(2.1, 1.5, 0.9)][..], &[]).iter().copied()
    {
        g.add(diam.cone(v(x, -0.58, z), v(x, -0.58, z - ln), 0.24, 0.32), 0.06);
    }
    for z in [-3.4] {
        // strap hinge and its nails, latch ring
        g.add(diam.cuboid(v(-0.6, -0.6, z), v(2.6, 0.3, 0.38), 0.1, M3::ID), 0.03);
        for x in [-2.6, -1.0, 0.8] {
            g.add(diam.sphere(v(x, -0.88, z), cfg.pick(0.3, 0.36)), 0.04);
        }
    }
    for z in [-1.8, 2.9] {
        g.add(diam.cuboid(v(0.0, 0.75, z), v(3.2, 0.42, 0.55), 0.1, M3::ID), 0.05); // ledges on the back
    }
}

/// The plague doctor's beak mask, trodden into the street, one lens out.
fn mask(cfg: &Cfg, g: &mut Field) {
    let mm = Local { c: lay(g, -4.6, -7.6, 0.75, 9.0), r: rot(-18.0, 24.0, 58.0), s: 1.0 };
    g.add(mm.ell(v(0.0, 0.5, 0.2), v(1.5, 1.35, 1.35), M3::ID), 0.05);
    g.add(
        limb(
            &[mm.p(v(0.0, -0.3, 0.1)), mm.p(v(0.0, -2.0, 0.1)), mm.p(v(0.0, -3.4, -0.35)), mm.p(v(0.0, -4.6, -1.0))],
            &[1.05, 0.82, 0.55, cfg.pick(0.32, 0.5)],
            7,
        ),
        0.3,
    );
    g.sub(mm.ell(v(0.0, 2.1, 0.2), v(1.0, 1.1, 0.95), M3::ID), 0.1); // empty behind
    for s in [-1.0, 1.0] {
        g.add(
            Ring(mm.p(v(s * 0.78, -0.55, 0.75)), (mm.r * v(s * 0.75, -0.75, 0.5).unit()).unit(), 0.5, cfg.pick(0.27, 0.38)),
            0.04,
        );
    }
    g.sub(mm.sphere(v(-0.82, -0.6, 0.8), cfg.pick(0.36, 0.3)), 0.03);
    for i in (0..cfg.choose(5, 0)).map(|i| i as f64) {
        // stitched seam down the beak
        let y = -1.3 - 0.6 * i;
        g.add(mm.cone(v(-0.3, y, 0.95 - 0.2 * i), v(0.3, y, 0.95 - 0.2 * i), 0.2, 0.2), 0.06);
    }
    // strap
    g.add(
        yokai::rod(
            cfg,
            &[mm.p(v(1.2, 0.9, 0.2)), mm.p(v(2.2, 1.6, -0.4)), lay(g, -4.6, -3.9, 0.2, 9.0), lay(g, -6.3, -3.2, 0.2, 9.0)],
            &[0.34, 0.34],
            6,
        ),
        0.06,
    );
}

/// End of the sheet, dragged along the ground behind the trailing foot.
fn train(cfg: &Cfg, g: &mut Field) {
    let pp = vec![[-0.6, 3.0], [0.2, 5.0], [-0.4, 7.0], [0.6, 9.2]];
    for [o, r] in [[-0.75, 0.4], [0.0, 0.5], [0.75, 0.4]] {
        g.add(
            yokai::rod(
                cfg,
                &pp.iter()
                    .copied()
                    .enumerate()
                    .map(|(i, [x, y])| lay(g, x + o * (1.0 + 0.25 * i as f64), y, 0.15, 9.0))
                    .collect::<Vec<_>>(),
                &[r, r],
                6,
            ),
            0.35,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1348;
    let r_top = base_dims(25.0).2;
    let mut f = yokai::new_field(cfg, 25.0, 25.5, 0.088);
    let mut g = yokai::new_field(cfg, 25.0, 12.5, 0.088);
    g.add(yokai::ground(r_top, Style::Cobblestone, seed, 0.0, 1.0), 0.0);
    wheel(cfg, &mut g);
    door(cfg, &mut g);
    mask(cfg, &mut g);
    train(cfg, &mut g);
    let at = lay(&g, 6.6, -6.6, -0.05, 9.0);
    rat(cfg, &mut g, at, 118.0, 0.95, 0.0, &[v(0.0, 2.2, -0.1), v(0.7, 3.4, -0.1), v(0.2, 4.6, 0.0)], 0.0);
    rat(cfg, &mut g, D_TOP, 25.0, cfg.pick(0.88, 1.0), 8.0, &[v(0.4, 2.3, -0.6), v(0.7, 2.6, -2.2), v(0.1, 2.3, -3.8)], 0.25);
    body(cfg, &mut f);
    flank(cfg, &mut f);
    rent(cfg, &mut f);
    buboes(cfg, &mut f, seed);
    skin(cfg, &mut f, seed);
    head(cfg, &mut f);
    sheet(cfg, &mut f);
    shoulder_band(cfg, &mut f);
    jaw_band(cfg, &mut f);
    bell(cfg, &mut f);
    claw(cfg, &mut f);
    yokai::merge(&mut f, &g, 0.08);
    let m = yokai::finish(cfg, &mut f, 25.0, 0.0)?;
    let head_top = HEAD.p(v(0.0, 0.3, 2.35))[2];
    figure(m, &[("head_top", head_top)])
}
