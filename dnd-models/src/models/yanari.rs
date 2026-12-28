//! Yanari, Medium, 25 mm base: the "house rattlers" of Japanese folklore, a gang of small oni that shake, knock and
//! pry at an old house in the night, which is why it creaks.
use crate::bases::{Style, base_dims, heightfield};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::limbs::limb;
use crate::kits::monster::yokai::{axes, finish_whole, ik};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const FLOOR: f64 = 2.3;
const POST0: V3 = v(3.3, 2.0, 0.0);
const POST1: V3 = v(2.5, 2.7, 16.4);
/// Pot-bellied little oni. pel = pelvis; yaw 0 faces -Y; lean > 0 bends it forward; hands and feet = world targets
/// (right, left; right is -x in its own frame), None to leave out. head = extra rotation. Returns its frame.
fn oni(
    cfg: &Cfg,
    f: &mut Field,
    pel: V3,
    yaw: f64,
    hands: [V3; 2],
    feet: [V3; 2],
    s: f64,
    lean: f64,
    roll: f64,
    head: V3,
    horns: usize,
    mouth: &str,
    seed: u64,
    grip: [f64; 2],
    look: f64,
) {
    let mut rng = Rng::new(seed);
    let gg = Local { c: pel, r: rot(0.0, 0.0, yaw), s: s };
    let tt = Local { c: pel, r: rot(0.0, 0.0, yaw) * rot(lean, roll, 0.0), s: s };
    let fl = |r: f64| r.max(cfg.pick(0.315, 0.57) / s);
    let mut ops = Vec::new();
    ops.push(add(tt.ell(v(0.0, 0.0, 0.0), v(1.12, 0.95, 0.85), M3::ID), 0.2));
    ops.push(add(tt.ell(v(0.0, -0.32, 0.95), v(1.2, 1.12, 1.1), M3::ID), 0.35)); // belly
    ops.push(add(tt.ell(v(0.0, 0.05, 2.1), v(1.28, 0.85, 0.85), M3::ID), 0.4));
    for q in [-1.0, 1.0] {
        ops.push(add(tt.ell(v(q * 0.55, -0.62, 2.15), v(0.6, 0.35, 0.45), M3::ID), 0.12));
        ops.push(add(tt.ell(v(q * 0.6, 0.6, 2.0), v(0.6, 0.4, 0.7), M3::ID), 0.15));
    }
    ops.push(sub(tt.sphere(v(0.0, -1.55, 0.85), 0.2), 0.08));
    // loincloth: thick wrap, stripes, flap and knot
    ops.push(add(
        limb(
            &linspace(0.0, 2.0 * PI, 19)
                .map(|a| tt.p(v(1.2 * a.sin(), -1.1 * a.cos() - 0.05, 0.12 + 0.05 * (3.0 * a).sin())))
                .collect::<Vec<_>>(),
            &vec![0.4 * s; 19],
            2,
        ),
        0.08,
    ));
    ops.push(add(tt.cuboid(v(0.0, -1.2, -0.55), v(0.55, fl(0.3), 0.85), 0.15, rot(-8.0, 0.0, 0.0)), 0.1));
    for q in [-1.0, 1.0] {
        ops.push(add(
            limb(
                &[tt.p(v(0.0, 1.15, 0.15)), tt.p(v(q * 0.7, 1.75, 0.35)), tt.p(v(q * 1.05, 1.95, -0.35))],
                &[fl(0.42) * s, fl(0.38) * s, fl(0.31) * s],
                4,
            ),
            0.08,
        ));
    }
    if !cfg.fdm {
        for i in 0..8 {
            let a = 2.0 * PI * (i as f64 + 0.5) / 8.0;
            ops.push(sub(
                limb(
                    &[
                        tt.p(v(1.62 * a.sin(), -1.52 * a.cos() - 0.05, 0.45)),
                        tt.p(v(1.66 * (a + 0.14).sin(), -1.56 * (a + 0.14).cos() - 0.05, 0.12)),
                        tt.p(v(1.62 * a.sin(), -1.52 * a.cos() - 0.05, -0.22)),
                    ],
                    &[0.05, 0.14, 0.05],
                    3,
                ),
                0.05,
            ));
        }
    }
    // legs
    for (i, q) in [-1.0, 1.0].into_iter().enumerate() {
        let (hp, ft) = (tt.p(v(q * 0.62, -0.05, -0.25)), feet[i]);
        let kn = ik(hp, ft, 1.55 * s, 1.5 * s, gg.r * v(q * 0.75, -1.0, 0.25));
        ops.push(add(limb(&[hp, hp * 0.5 + kn * 0.5, kn], &[0.72 * s, 0.72 * s, 0.55 * s], 4), 0.2));
        ops.push(add(limb(&[kn, kn * 0.6 + ft * 0.4 + (kn - hp) * 0.04, ft], &[0.55 * s, 0.6 * s, 0.42 * s], 4), 0.12));
        let fw = (gg.r * v(q * 0.35, -1.0, 0.0)).unit();
        let sd = v(-fw[1], fw[0], 0.0);
        ops.push(add(Ellipsoid(ft + fw * 0.35 * s, v(0.85, 0.55, 0.42) * s, M3([fw, sd, v(0.0, 0.0, 1.0)])), 0.12));
        for j in [-1.0, 0.0, 1.0] {
            // three clawed toes
            let b = ft + fw * 0.85 * s + sd * 0.38 * j * s - v(0.0, 0.0, 0.08 * s);
            ops.push(add(Cone(b, b + (fw * 0.55 + sd * 0.14 * j) * s - v(0.0, 0.0, 0.06), fl(0.33) * s, fl(0.3) * s), 0.04));
        }
    }
    // arms
    for (i, q) in [-1.0, 1.0].into_iter().enumerate() {
        let (sh, hd) = (tt.p(v(q * 1.22, 0.05, 2.35)), hands[i]);
        let el = ik(sh, hd, 1.5 * s, 1.55 * s, tt.r * v(q * 1.0, 0.6, -0.6));
        ops.push(add(Sphere(sh, 0.62 * s), 0.25));
        ops.push(add(limb(&[sh, sh * 0.5 + el * 0.5, el], &[0.52 * s, 0.56 * s, 0.42 * s], 4), 0.15));
        ops.push(add(limb(&[el, el * 0.6 + hd * 0.4, hd], &[0.42 * s, 0.52 * s, 0.38 * s], 4), 0.08));
        let d = (hd - el).unit();
        let mm = axes(d, tt.r * v(0.0, 1.0, 0.2));
        ops.push(add(Ellipsoid(hd + d * 0.25 * s, v(0.52, 0.42, 0.5) * s, mm), 0.1));
        for j in 0..cfg.choose(4, 3) {
            // fingers: spread claws, or closed round a grip
            let t = (j as f64 - cfg.pick(1.5, 1.0)) * cfg.pick(0.3, 0.57);
            let b = hd + d * 0.5 * s + mm.0[0] * t * 1.1 * s;
            let pp;
            if grip[i] != 0.0 {
                pp = vec![b, b + (d * 0.42 + mm.0[1] * 0.22 * grip[i]) * s, b + (d * 0.35 + mm.0[1] * 0.62 * grip[i]) * s];
            } else {
                pp = vec![
                    b,
                    b + (d * 0.5 + mm.0[0] * t * 0.8 + mm.0[1] * 0.12) * s,
                    b + (d * 0.85 + mm.0[0] * t * 1.5 - mm.0[1] * 0.2) * s,
                ];
            }
            ops.push(add(limb(&pp, &[fl(0.31) * s, fl(0.3) * s, fl(0.3) * s], 3), 0.03));
        }
        let b = hd + (d * 0.1 - mm.0[0] * 0.45) * s;
        ops.push(add(
            limb(
                &[b, b + (d * 0.35 - mm.0[0] * 0.35) * s, b + (d * 0.75 - mm.0[0] * 0.4) * s],
                &[fl(0.33) * s, fl(0.31) * s, fl(0.3) * s],
                3,
            ),
            0.05,
        ));
    }
    // head: broad, heavy-jawed
    let hh = Local {
        c: tt.p(v(0.0, -0.45, 3.75)),
        r: tt.r * {
            let r = head;
            rot(r[0], r[1], r[2])
        },
        s: s * 1.12,
    };
    let fh = |r: f64| r.max(cfg.pick(0.315, 0.57) / hh.s);
    ops.push(add(limb(&[tt.p(v(0.0, 0.05, 2.5)), hh.p(v(0.0, 0.3, -0.4))], &[0.8 * s, 0.85 * s], 6), 0.3));
    ops.push(add(hh.ell(v(0.0, 0.15, 0.3), v(1.55, 1.4, 1.3), M3::ID), 0.2));
    ops.push(add(hh.ell(v(0.0, -0.35, -0.55), v(1.45, 1.15, 0.95), M3::ID), 0.35));
    let tz;
    if mouth == "howl" {
        ops.push(sub(hh.ell(v(0.0, -1.35, -0.72), v(0.95, 0.95, 0.68), M3::ID), 0.08));
        ops.push(add(
            limb(
                &[
                    hh.p(v(-1.05, -1.0, -0.65)),
                    hh.p(v(-0.75, -1.35, -1.3)),
                    hh.p(v(0.0, -1.5, -1.5)),
                    hh.p(v(0.75, -1.35, -1.3)),
                    hh.p(v(1.05, -1.0, -0.65)),
                ],
                &vec![fh(0.27) * hh.s; 5],
                4,
            ),
            0.1,
        ));
        ops.push(add(
            limb(
                &[hh.p(v(0.0, -0.6, -1.05)), hh.p(v(0.05, -1.3, -1.0)), hh.p(v(0.1, -1.55, -0.98))],
                &[0.42 * hh.s, 0.4 * hh.s, 0.32 * hh.s],
                4,
            ),
            0.06,
        ));
        tz = -1.15;
    } else {
        // grin, with the tongue out for "tongue"
        ops.push(sub(
            limb(
                &[
                    hh.p(v(-1.3, -1.0, -0.25)),
                    hh.p(v(-0.7, -1.5, -0.68)),
                    hh.p(v(0.0, -1.65, -0.8)),
                    hh.p(v(0.7, -1.5, -0.68)),
                    hh.p(v(1.3, -1.0, -0.25)),
                ],
                &[0.12 * hh.s, 0.28 * hh.s, 0.34 * hh.s, 0.28 * hh.s, 0.12 * hh.s],
                5,
            ),
            0.06,
        ));
        if mouth == "tongue" {
            ops.push(add(
                limb(
                    &[hh.p(v(0.1, -1.1, -0.85)), hh.p(v(0.25, -1.8, -0.95)), hh.p(v(0.4, -2.0, -1.6)), hh.p(v(0.45, -1.9, -2.0))],
                    &[0.42 * hh.s, 0.42 * hh.s, 0.38 * hh.s, fh(0.3) * hh.s],
                    5,
                ),
                0.06,
            ));
        } else {
            for x in cfg.choose(&[-0.45, 0.0, 0.45][..], &[]).iter().copied() {
                ops.push(add(hh.cuboid(v(x, -1.42, -0.62), v(0.2, 0.25, 0.24), 0.08, M3::ID), 0.02));
            }
        }
        tz = -0.85;
    }
    for q in [-1.0, 1.0] {
        // tusk
        ops.push(add(
            limb(
                &[hh.p(v(q * 0.72, -1.4, tz)), hh.p(v(q * 0.85, -1.62, tz + 0.45)), hh.p(v(q * 0.82, -1.62, tz + 0.95))],
                &[fh(0.32) * hh.s, fh(0.31) * hh.s, fh(0.28) * hh.s],
                3,
            ),
            0.05,
        ));
        if !cfg.fdm {
            ops.push(sub(hh.ell(v(q * 0.62, -1.3, 0.45), v(0.56, 0.42, 0.52), M3::ID), 0.12));
        }
        ops.push(add(hh.sphere(v(q * 0.62, -1.1, 0.48), 0.56), 0.04));
        ops.push(sub(hh.sphere(v(q * 0.6 + look, -1.68, 0.45), 0.22), 0.03));
        // brow
        ops.push(add(
            limb(
                &[hh.p(v(q * 0.32, -1.32, 0.98)), hh.p(v(q * 0.75, -1.2, 1.3)), hh.p(v(q * 1.25, -0.75, 1.32))],
                &[fh(0.25) * hh.s, fh(0.27) * hh.s, fh(0.24) * hh.s],
                4,
            ),
            cfg.pick(0.12, 0.3),
        ));
        ops.push(add(hh.ell(v(q * 1.05, -0.95, -0.05), v(0.45, 0.45, 0.36), M3::ID), 0.15));
        // ear
        ops.push(add(
            limb(
                &[hh.p(v(q * 1.4, 0.0, 0.2)), hh.p(v(q * 1.95, 0.15, 0.45)), hh.p(v(q * 2.35, 0.3, 0.95))],
                &[0.45 * hh.s, fh(0.38) * hh.s, fh(0.28) * hh.s],
                4,
            ),
            0.12,
        ));
        ops.push(add(hh.ell(v(q * 0.3, -1.5, 0.02), v(0.27, 0.28, 0.23), M3::ID), 0.08));
    }
    ops.push(add(hh.ell(v(0.0, -1.6, 0.12), v(0.34, 0.36, 0.3), M3::ID), 0.1));
    // horns
    for q in (if horns == 2 { &[-1.0, 1.0][..] } else { &[0.0] }).iter().copied() {
        let pp = vec![hh.p(v(q * 0.75, -0.6, 1.2)), hh.p(v(q * 1.05, -0.78, 1.85)), hh.p(v(q * 1.0, -1.05, 2.5))];
        ops.push(add(limb(&pp, &[0.5 * hh.s, 0.4 * hh.s, fh(0.27) * hh.s], 5), 0.08));
        if !cfg.fdm {
            ops.push(add(Ring(pp[0] * 0.55 + pp[1] * 0.45, (pp[1] - pp[0]).unit(), 0.45 * hh.s, 0.12), 0.05));
        }
    }
    // wild hair
    let n = cfg.choose(13, 8);
    for j in 0..n {
        let a = (-118.0 + 236.0 * j as f64 / (n as f64 - 1.0)).to_radians();
        let e = if j % 2 == 1 { rng.uniform(0.15, 1.0) } else { rng.uniform(-0.5, 0.2) };
        let d = v(a.sin(), 0.55 + 0.8 * a.cos(), e + 0.55).unit();
        let b = v(0.0, 0.2, 0.55) + d.zip(v(1.25, 1.1, 1.0), |a, b| a * b);
        let ln = rng.uniform(1.0, 1.5);
        ops.push(add(
            limb(
                &[hh.p(b - d * 0.2), hh.p(b + d * ln * 0.55 + v(0.0, 0.0, 0.12)), hh.p(b + d * ln + v(0.0, 0.0, 0.42))],
                &[0.52 * hh.s, fh(0.42) * hh.s, fh(0.28) * hh.s],
                4,
            ),
            0.1,
        ));
    }
    ops.push(add(hh.ell(v(0.0, 0.45, 0.75), v(1.4, 1.25, 1.05), M3::ID), 0.12));
    f.apply_ops(&ops);
}

/// Squared timber: local x is the grain. Worn, slightly uneven.
fn plank(cfg: &Cfg, c: V3, e: V3, rr: M3, seed: u64, grain: f64, wear: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let (c, e, rr) = (c, e, rr);
    let b = Cuboid(c, e, 0.14, rr);
    let (n1, n2) = (Noise3::new(0.9, seed), Noise3::new(0.32, seed + 1));
    let g = cfg.choose(grain, 0.0);
    let (lo, hi) = b.bbox();
    let fn_ = move |p: V3| {
        let q = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [x, y, z] = (rr.inv(q)).0;
        b.at(p) + wear * n1.at(p) + (if g != 0.0 { g * n2.at(v(x * 0.12, y, z)) * 1.6 } else { 0.0 })
    };
    Func(fn_, lo - V3::splat(0.1), hi + V3::splat(0.1))
}

/// Broken end of a timber: long splinters along d, spread over the half widths w (two vectors).
fn split(cfg: &Cfg, f: &mut Field, c: V3, d: V3, n: usize, w: &[V3], seed: u64, r0: f64) {
    let mut rng = Rng::new(seed);
    for _ in 0..n {
        let o = w[0] * rng.uniform(-0.85, 0.85) + w[1] * rng.uniform(-0.8, 0.8);
        f.add(Cone(c + o - d * 0.5, c + o * 1.1 + d * rng.uniform(0.7, 1.9), cfg.pick(r0, 0.6), cfg.pick(0.3, 0.57)), 0.06);
    }
}

fn house(cfg: &Cfg, f: &mut Field, rng: &mut Rng, rr: f64) {
    // yard: flagstones
    let stone = heightfield(Style::Flagstone, 5);
    let yard = move |p: V3| {
        let q = ((rr - 0.2 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 0.8).clamp(0.0, 1.0);
        (p[2] - 0.02 - (0.1 + stone(p[0], p[1])) * q) * 0.8
    };
    f.add(Func(yard, v(-rr, -rr, -0.7), v(rr, rr, 1.4)), 0.0);
    // veranda boards run to the front; the edge is uneven
    let (y0, w) = (-5.2, cfg.pick(2.32, 2.9));
    let xs = arange(-11.6 + w / 2.0, 11.8, w).collect::<Vec<_>>();
    for (i, x) in xs.iter().copied().enumerate() {
        let e = 0.35 * (2.7 * i as f64).sin();
        if (x - 6.6).abs() < w * 0.52 {
            // the sprung board: the back half stays, the front half is prised up below
            f.add(
                plank(
                    cfg,
                    v(x, 5.0, FLOOR - 0.45),
                    v(6.0, w / 2.0 - 0.1, cfg.pick(0.45, 0.56)),
                    rot(0.0, 0.0, 90.0),
                    60 + i as u64,
                    0.045,
                    0.05,
                ),
                0.0,
            );
            continue;
        }
        f.add(
            plank(
                cfg,
                v(x, 3.4 + e / 2.0, FLOOR - 0.45 + 0.06 * (5.0 * i as f64).sin()),
                v(8.6 - e / 2.0, w / 2.0 - 0.1, cfg.pick(0.45, 0.56)),
                rot(0.0, 0.0, 90.0),
                60 + i as u64,
                0.045,
                0.05,
            ),
            0.0,
        );
    }
    f.add(Cuboid(v(0.0, 4.0, FLOOR - 0.85), v(12.0, 8.3, 0.42), 0.1, M3::ID), 0.0); // joists and the dark under the boards
    f.add(Cuboid(v(0.0, 4.6, 0.6), v(12.0, 8.0, 1.0), 0.1, M3::ID), 0.0);
    f.add(
        plank(cfg, v(0.0, y0 + 0.75, FLOOR - 1.2), v(11.6, cfg.pick(0.45, 0.65), cfg.pick(0.45, 0.6)), M3::ID, 90, 0.045, 0.05),
        0.05,
    );
    for x in [-8.2, -2.8, 2.8, 8.0] {
        // posts on footing stones
        f.add(Cuboid(v(x, y0 + 0.75, 0.9), v(0.55, 0.5, 1.0), 0.1, M3::ID), 0.0);
        f.add(Ellipsoid(v(x, y0 + 0.75, 0.3), v(1.1, 1.0, 0.5), M3::ID), 0.1);
    }
    // stepping stone and thrown clogs
    f.add(Cuboid(v(-2.6, -7.9, 0.5), v(2.5, 1.3, 0.75), 0.35, rot(0.0, 0.0, 4.0)), 0.08);
    for (c, rz, tip) in [(v(-3.4, -7.8, 1.65), 65.0, 0.0), (v(0.9, -8.9, 0.95), -28.0, 78.0)] {
        let gg = Local { c: c, r: rot(tip, 0.0, rz), s: 1.0 };
        f.add(gg.cuboid(v(0.0, 0.0, 0.2), v(1.35, 0.62, cfg.pick(0.33, 0.6)), 0.2, M3::ID), 0.04);
        for x in [-0.6, 0.55] {
            f.add(gg.cuboid(v(x, 0.0, -0.22), v(cfg.pick(0.27, 0.57), 0.6, 0.42), 0.08, M3::ID), 0.03);
        }
        f.add(
            limb(
                &[gg.p(v(-0.3, -0.5, 0.4)), gg.p(v(0.35, -0.2, 0.75)), gg.p(v(0.8, 0.0, 0.42))],
                &vec![cfg.pick(0.27, 0.57); 3],
                4,
            ),
            0.04,
        );
        f.add(
            limb(
                &[gg.p(v(-0.3, 0.5, 0.4)), gg.p(v(0.35, 0.2, 0.75)), gg.p(v(0.8, 0.0, 0.42))],
                &vec![cfg.pick(0.27, 0.57); 3],
                4,
            ),
            0.04,
        );
    }
    // corner post, split where it is struck
    let d = (POST1 - POST0).unit();
    let mm = M3([d, v(0.0, 1.0, 0.0).cross(d).unit(), d.cross(v(0.0, 1.0, 0.0).cross(d).unit())]);
    f.add(plank(cfg, (POST0 + POST1) / 2.0, v((POST1 - POST0).len() / 2.0, 1.05, 1.05), mm, 33, 0.07, 0.05), 0.05);
    let hit = POST0 + d * 9.2;
    f.sub(Ellipsoid(hit + v(-1.25, -0.4, 0.0), v(0.55, 0.8, 0.8), M3::ID), 0.1);
    for [a, ln] in [[70.0_f64, 3.4_f64], [112.0, 2.6], [-75.0, 3.6], [-108.0, 2.4]] {
        let t = a.to_radians();
        let pp = vec![
            hit + v(-1.05, -0.5, 0.0),
            hit + v(-1.12, -0.5 + 0.35 * t.cos() * ln * 0.5, t.sin() * ln * 0.5),
            hit + v(-1.05, -0.5 + 0.5 * t.cos() * ln, t.sin() * ln),
        ];
        f.sub(limb(&pp, &[cfg.pick(0.26, 0.3), 0.2, 0.08], 5), 0.04);
    }
    for (j, vv) in [v(-1.0, -0.6, 0.7), v(-1.1, -0.5, -0.4), v(-0.9, -1.0, 0.1)].into_iter().enumerate() {
        // splinters standing off
        let b = hit + v(-1.0, -0.75 + 0.4 * j as f64, 0.5 - 0.5 * j as f64);
        f.add(Cone(b, b + vv * 0.9, cfg.pick(0.36, 0.57), cfg.pick(0.3, 0.57)), 0.05);
    }
    // crossbeam: whole over the post to the right, snapped and sagging to the left
    let zb = 16.2;
    f.add(plank(cfg, v(5.6, 2.9, zb + 0.1), v(4.9, 1.0, 0.95), rot(0.0, 1.5, 0.0), 34, 0.07, 0.05), 0.05);
    let sag = rot(0.0, -11.0, 0.0);
    f.add(plank(cfg, v(-4.1, 3.0, zb - 1.95), v(5.0, 1.0, 0.95), sag, 35, 0.07, 0.05), 0.05);
    split(
        cfg,
        f,
        v(0.7, 3.0, zb - 1.0),
        v(1.0, 0.0, 0.35).unit(),
        cfg.choose(9, 5),
        &[v(0.0, 0.9, 0.0), v(0.0, 0.0, 0.8)],
        3,
        0.55,
    );
    split(cfg, f, v(0.9, 2.9, zb + 0.2), v(-1.0, 0.0, 0.15), cfg.choose(7, 4), &[v(0.0, 0.9, 0.0), v(0.0, 0.0, 0.8)], 4, 0.55);
    // joist ends lying on the beam
    for [x, z] in [[-7.6, zb - 1.75], [7.9, zb + 0.95]] {
        f.add(plank(cfg, v(x, 2.6, z + 0.5), v(2.4, 0.62, 0.62), rot(0.0, 0.0, 90.0), 36, 0.045, 0.05), 0.05);
    }
    // left: shoji in its frame, tilted out of the track
    let tt = Local { c: v(-5.1, 3.6, FLOOR + 5.1), r: rot(5.0, 5.0, 0.0), s: 1.0 };
    let th = cfg.pick(0.36, 0.56);
    let (ww, ht) = (4.1, 5.3);
    let paper = tt.cuboid(v(0.0, 0.1, 0.0), v(ww, th, ht), 0.05, M3::ID);
    f.add(paper, 0.0);
    let (hx, hz) = (-1.6, 0.9);
    let hole = Local { c: tt.p(v(hx, 0.0, hz)), r: tt.r, s: 1.0 };
    f.sub(Ellipsoid(hole.c, v(1.95, 1.6, 2.0), tt.r), 0.05);
    for x in [-ww, ww] {
        f.add(tt.cuboid(v(x, 0.0, 0.0), v(0.48, 0.62, ht + 0.3), 0.1, M3::ID), 0.03);
    }
    for z in [-ht, ht] {
        f.add(tt.cuboid(v(0.0, 0.0, z), v(ww + 0.4, 0.62, 0.48), 0.1, M3::ID), 0.03);
    }
    f.add(tt.cuboid(v(0.0, -0.05, -ht + 1.6), v(ww, 0.5, 1.3), 0.05, M3::ID), 0.03); // board at the foot
    let bar = cfg.pick(0.3, 0.57);
    for x in cfg.choose(&[-2.45, -0.8, 0.85, 2.45][..], &[-1.4, 1.4]).iter().copied() {
        for [a, b] in [[-ht + 2.8, ht]] {
            if (x - hx).abs() < 1.6 {
                // snapped at the hole
                f.add(tt.cone(v(x, -0.25, a), v(x * 1.0, -0.35, -1.0 - 0.3 * x.abs()), bar, bar), 0.03);
                f.add(tt.cone(v(x, -0.25, b), v(x * 1.0, -0.5, 2.3 + 0.2 * x.abs()), bar, bar), 0.03);
            } else {
                f.add(tt.cone(v(x, -0.25, a), v(x, -0.25, b), bar, bar), 0.03);
            }
        }
    }
    for z in cfg.choose(&[-1.5, 0.35, 2.2, 4.1][..], &[-1.0, 3.6]).iter().copied() {
        for s in [-1.0, 1.0] {
            let q = hx + s * (1.0 - ((z - hz) / 2.1).powi(2)).max(0.0).sqrt() * 1.9;
            f.add(tt.cone(v(s * ww, -0.25, z), v(if (z - hz).abs() < 2.0 { q } else { 0.0 }, -0.3, z), bar, bar), 0.03);
        }
    }
    for j in 0..cfg.choose(9, 6) {
        // torn paper curling out
        let a = 2.0 * PI * j as f64 / cfg.pick(9.0, 6.0) + 0.2;
        let o = v(a.cos(), 0.0, a.sin());
        f.add(
            limb(
                &[hole.p(o * 1.95), hole.p(o * 1.75 + v(0.0, -0.7, 0.0)), hole.p(o * 2.2 + v(0.0, -1.25, 0.0))],
                &[cfg.pick(0.42, 0.55), cfg.pick(0.36, 0.57), cfg.pick(0.3, 0.57)],
                4,
            ),
            0.08,
        );
    }
    // right: plaster on bamboo lath, the top broken away
    let nz = Noise3::new(1.3, 77);
    let yw = 3.2;
    let edge = |x: f64| FLOOR + 8.6 - 0.62 * (x - 4.0) + 0.5 * (2.1 * x).sin() + 0.3 * (5.3 * x).sin();
    let wall = move |p: V3| {
        let n = nz.at(p);
        let d = ((p[1] - yw).abs() - 0.55 - 0.05 * n).max((3.5 - p[0]).max(p[0] - 10.6));
        d.max((p[2] - edge(p[0])) * 0.7)
    };
    f.add(Func(wall, v(3.4, yw - 0.8, FLOOR - 0.6), v(10.8, yw + 0.8, FLOOR + 10.5)), 0.03);
    // fallen plaster shows the lath
    for sy in [-1.0, 1.0] {
        let cut = Ellipsoid(v(6.9 - 0.8 * sy, yw + sy * 0.85, FLOOR + 5.4), v(2.0, cfg.pick(0.55, 0.42), 2.1), M3::ID);
        f.sub(cut, 0.04);
    }
    let r = cfg.pick(0.3, 0.57);
    for x in cfg.choose(&[4.9, 5.9, 6.9, 7.9, 8.9][..], &[5.4, 7.0, 8.6]).iter().copied() {
        f.add(
            Cone(
                v(x, yw - 0.12, FLOOR + 2.5),
                v(x + 0.15 * (3.0 * x).sin(), yw - 0.12, edge(x) + cfg.pick(1.2, 0.9) + 0.5 * (4.0 * x).sin()),
                r,
                r,
            ),
            0.03,
        );
    }
    for z in cfg.choose(&[3.7, 4.8, 5.9, 7.0][..], &[4.2, 6.2]).iter().copied() {
        f.add(Cone(v(4.4, yw - 0.3, FLOOR + z), v(9.3, yw - 0.3, FLOOR + z + 0.1), r, r), 0.03);
    }
    if !cfg.fdm {
        for pp in [vec![[4.6, 1.2], [5.0, 2.3], [4.7, 3.3], [5.2, 4.2]], vec![[9.4, 1.0], [8.8, 2.0], [9.2, 3.0], [8.6, 3.8]]] {
            for sy in [-1.0, 1.0] {
                f.sub(
                    limb(
                        &pp.iter().map(|&[x, z]| v(x, yw + sy * 0.6, FLOOR + z)).collect::<Vec<_>>(),
                        &[0.08, 0.16, 0.14, 0.18],
                        4,
                    ),
                    0.05,
                );
            }
        }
    }
    f.add(plank(cfg, v(7.2, yw - 0.1, FLOOR + 0.55), v(3.6, 0.8, 0.5), M3::ID, 37, 0.045, 0.05), 0.03);
    // rubble under it and fallen tiles
    for i in 0..12 {
        let (x, y) = (rng.uniform(4.4, 9.4), if i % 2 == 1 { rng.uniform(4.3, 6.5) } else { rng.uniform(0.9, 1.9) });
        let q = rng.uniform(0.6, 0.95);
        f.add(
            Cuboid(v(x, y, FLOOR + 0.25), v(q, q * 0.85, q * 0.75), 0.25, {
                let r = V3(std::array::from_fn(|_| rng.uniform(-40.0, 40.0)));
                rot(r[0], r[1], r[2])
            }),
            0.05,
        );
    }
    for (c, rz, tl) in [
        (v(-7.4, 7.6, FLOOR + 0.5), 20.0, 9.0),
        (v(-4.4, 8.4, FLOOR + 0.6), -35.0, -12.0),
        (v(-6.0, 6.6, FLOOR + 1.15), 70.0, 14.0),
        (v(1.4, 7.6, FLOOR + 0.5), 10.0, 6.0),
    ] {
        let gg = Local { c: c, r: rot(tl, 0.0, rz), s: 1.0 };
        let tile = move |p: V3| {
            let q = v(p[0] - gg.c[0], p[1] - gg.c[1], p[2] - gg.c[2]);
            let [x, y, z] = (gg.r.inv(q)).0;
            let h = 0.24 * (PI * x / 1.3).sin();
            smax((z - h).abs() * 0.9 - cfg.pick(0.5, 0.72), (x.abs() - 1.55).max(y.abs() - 1.35), 0.3)
        };
        f.add(Func(tile, c - V3::splat(2.3), c + V3::splat(2.3)), 0.06);
    }
}

fn mallet(cfg: &Cfg, f: &mut Field, a: V3, b: V3, s: f64) {
    let d = (b - a).unit();
    f.add(Cone(a, b, cfg.pick(0.4, 0.62), cfg.pick(0.42, 0.62)), 0.08);
    let mm = axes(d, v(0.0, 1.0, 0.1));
    let u = mm.0[0];
    f.add(Cone(b - u * 1.35 * s, b + u * 1.35 * s, 1.05 * s, 1.05 * s), 0.05);
    f.sub(Cuboid(b + u * 2.35 * s, v(0.6 * s, 2.0, 2.0), 0.0, M3([u, mm.0[1], d])), 0.06);
    f.sub(Cuboid(b - u * 2.35 * s, v(0.6 * s, 2.0, 2.0), 0.0, M3([u, mm.0[1], d])), 0.06);
    for q in [-1.0, 1.0] {
        f.add(Ring(b + u * q * 1.0 * s, u.unit(), 1.02 * s, cfg.pick(0.24, 0.3)), 0.04);
    }
}

fn gang(cfg: &Cfg, f: &mut Field) {
    let ff = FLOOR;
    // the ringleader, winding up; he faces the post, his grin turned to the viewer
    let (h1, h2) = (v(-1.8, -1.3, ff + 11.2), v(-0.6, -1.6, ff + 10.7));
    mallet(cfg, f, v(0.9, -1.9, ff + 10.0), v(-3.8, -0.8, ff + 12.3), 1.15);
    oni(
        cfg,
        f,
        v(-1.1, -3.0, ff + 2.9),
        48.0,
        [h1, h2],
        [v(-3.2, -2.5, ff + 0.45), v(0.5, -4.3, ff + 0.45)],
        1.22,
        -10.0,
        -8.0,
        v(4.0, 0.0, -34.0),
        2,
        "grin",
        1,
        [1.0, 1.0],
        0.0,
    );
    // the shaker, wrapped round the post
    let p = POST0 + (POST1 - POST0).unit() * 7.6;
    oni(
        cfg,
        f,
        p + v(0.35, -2.1, -0.4),
        168.0,
        [p + v(1.5, 0.3, 3.0), p + v(-1.3, 0.4, 3.6)],
        [p + v(1.35, 0.1, -2.6), p + v(-1.35, -0.1, -2.0)],
        1.0,
        -14.0,
        0.0,
        v(-14.0, 0.0, 142.0),
        1,
        "tongue",
        2,
        [0.0, 0.0],
        0.0,
    );
    // through the shoji
    let c = v(-7.0, 2.7, ff + 5.4);
    oni(
        cfg,
        f,
        c,
        6.0,
        [c + v(-2.6, -2.6, 0.2), c + v(2.4, -3.0, 1.9)],
        [c + v(-1.0, 2.9, -1.0), c + v(1.3, 3.0, 0.4)],
        1.0,
        48.0,
        0.0,
        v(-46.0, 6.0, 0.0),
        2,
        "howl",
        3,
        [0.0, 0.0],
        0.0,
    );
    // stamping on the beam
    let c = v(-3.4, 2.7, 17.95);
    oni(
        cfg,
        f,
        c,
        -8.0,
        [c + v(-3.0, -0.5, 4.3), c + v(3.6, -0.9, 3.4)],
        [c + v(-1.6, -0.5, -0.9), c + v(0.9, 0.0, -2.0)],
        0.95,
        -4.0,
        8.0,
        v(-8.0, 6.0, 0.0),
        2,
        "howl",
        4,
        [0.0, 0.0],
        0.0,
    );
    // prising up the board
    let x = 6.6;
    let (b0, b1) = (v(x, 0.6, ff - 0.2), v(x - 0.1, -4.9, ff + 1.9));
    let d = (b1 - b0).unit();
    let mm = M3([d, v(0.0, 0.0, 1.0).cross(d).unit(), d.cross(v(0.0, 0.0, 1.0).cross(d).unit())]);
    f.add(plank(cfg, (b0 + b1) / 2.0, v(3.0, cfg.pick(1.05, 1.35), cfg.pick(0.4, 0.57)), mm, 70, 0.045, 0.05), 0.03);
    f.add(Cuboid(v(x, -2.0, 0.9), v(0.6, 0.6, 1.2), 0.1, M3::ID), 0.03);
    let (tip, end) = (v(x - 0.9, -4.5, ff + 0.55), v(x + 3.3, -6.3, ff + 4.7));
    let e = (end - tip).unit();
    f.add(limb(&[tip + v(-0.9, 0.3, 0.35), tip, tip * 0.6 + end * 0.4, end], &vec![cfg.pick(0.36, 0.57); 4], 6), 0.05);
    let c = v(8.5, -3.3, ff + 2.0);
    oni(
        cfg,
        f,
        c,
        38.0,
        [tip + e * 4.6, tip + e * 3.5],
        [v(7.5, -3.3, ff + 0.4), v(9.6, -2.6, ff + 0.4)],
        0.9,
        8.0,
        0.0,
        v(0.0, 0.0, -30.0),
        1,
        "grin",
        5,
        [1.0, 1.0],
        0.0,
    );
    // the smallest, on the wall with a pot and a ladle
    let c = v(7.4, 2.9, ff + 8.6);
    let pot = c + v(-1.6, -1.9, 1.5);
    f.add(Ellipsoid(pot, v(1.25, 0.95, 1.25), rot(20.0, 0.0, 15.0)), 0.06);
    if !cfg.fdm {
        f.sub(Ellipsoid(pot + v(0.25, 1.0, 0.1), v(0.6, 0.5, 0.6), M3::ID), 0.05);
    }
    f.add(Ring(pot + v(0.02, -0.1, 0.0), v(0.2, -1.0, 0.3).unit(), 1.15, cfg.pick(0.24, 0.3)), 0.05);
    let (l0, l1) = (c + v(1.5, -1.3, 3.0), c + v(0.2, -2.3, 5.1));
    f.add(Cone(l0, l1, cfg.pick(0.31, 0.57), cfg.pick(0.31, 0.57)), 0.04);
    f.add(Ellipsoid(l1, v(0.75, 0.6, 0.6), M3::ID), 0.05);
    oni(
        cfg,
        f,
        c,
        4.0,
        [pot + v(-0.5, 0.75, 0.4), l0 * 0.8 + l1 * 0.2],
        [c + v(-0.9, -1.35, -1.9), c + v(1.0, -1.3, -1.7)],
        0.85,
        4.0,
        0.0,
        v(-4.0, 6.0, 8.0),
        2,
        "howl",
        6,
        [0.0, 1.0],
        0.0,
    );
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 8989;
    let (rr, _, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 27.5), cfg.vox(0.088));
    house(cfg, &mut f, &mut rng, r_top);
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - 11.3)); // a square edge to the veranda
    let mut b = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 27.5), f.h);
    gang(cfg, &mut b);
    f.merge(&b);
    figure(finish_whole(cfg, &mut f, 25.0, cfg.vox(0.006))?, &[])
}
