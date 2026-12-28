//! Lamashtu, Medium, 25 mm base: the demoness of Mesopotamian myth who preys on mothers and infants. The bronze
//! and stone plaques hung against her show her with a lion's head and a donkey's ears and teeth, a serpent in each
//! hand and the feet of a bird of prey, kneeling on a donkey in a boat that carries her back down the river of the
//! underworld, with a piglet and a puppy beside her. This figure is that plaque in the round.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, V3, linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::limbs::FlatCone;
use crate::kits::loft;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Sphere};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// A point given by its height above the base top.
fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, base_dims(25.0).1 + z)
}

/// A long donkey ear, hollow toward `opening`.
fn ears(cfg: &Cfg, f: &mut Field, base: V3, tip: V3, opening: V3, w: f64) {
    let opening = opening.unit();
    let side = opening.cross(tip - base);
    let t = cfg.pick(0.72, 1.05);
    let mid = base + (tip - base) * 0.45;
    f.add(FlatCone::new(base, mid, w * 0.6, w, t, side).rounded(0.3 * t), 0.2);
    f.add(FlatCone::new(mid, tip, w, cfg.r_feature(0.2), t, side).rounded(0.3 * t), 0.1);
    let cut = opening * (t * 0.5 + 0.08);
    f.sub(FlatCone::new(base + (tip - base) * 0.3 + cut, base + (tip - base) * 0.82 + cut, w * 0.55, 0.1, 0.45, side), 0.08);
}

fn boat(cfg: &Cfg, f: &mut Field) {
    let rows = vec![
        [-10.3, 0.0, 6.2, 0.5, 0.45, 0.45],
        [-9.7, 0.0, 4.4, 1.0, 0.7, 0.8],
        [-8.0, 0.0, 2.4, 2.2, 0.8, 1.3],
        [-4.0, 0.0, 1.5, 3.7, 0.9, 1.7],
        [0.0, 0.0, 1.4, 4.0, 0.9, 1.7],
        [4.0, 0.0, 1.5, 3.7, 0.9, 1.7],
        [8.0, 0.0, 2.4, 2.2, 0.8, 1.3],
        [9.7, 0.0, 4.4, 1.0, 0.7, 0.8],
        [10.3, 0.0, 6.2, 0.5, 0.45, 0.45],
    ];
    let hull = loft::Loft::new(
        &rows.iter().copied().map(|[x, y, z, w, a, b]| (at(x, y, z), w, a, b)).collect::<Vec<_>>(),
        v(0.0, 0.0, 1.0),
        44,
    );
    f.add(hull.clone(), 0.1);
    for sx in [-1.0, 1.0] {
        for ang in [38.0, 72.0, 108.0, 140.0] {
            // reed bundles along the sides
            let pts = linspace(0.03, 0.97, 17).map(|t| hull.surf(t, ang, sx, -0.08)).collect::<Vec<_>>();
            f.add(loft::cord(&pts, &[[vec![0.28], vec![0.42; 15]].concat(), vec![0.28]].concat()), 0.05);
        }
    }
    for t in [0.14, 0.3, 0.7, 0.86] {
        // lashings round the bundles
        for sx in [-1.0, 1.0] {
            f.add(
                loft::cord(
                    &(0..181).step_by(20).map(|a| hull.surf(t, f64::from(a), sx, 0.32)).collect::<Vec<_>>(),
                    &vec![cfg.r_feature(0.24); 10],
                ),
                0.04,
            );
        }
    }
    for sx in [-1.0, 1.0] {
        // the curled ends, bound with a knot
        let e = at(sx * 10.25, 0.0, 6.1);
        f.add(
            loft::cord(
                &[
                    e,
                    e + v(sx * 0.35, 0.0, 0.9),
                    e + v(-sx * 0.2, 0.0, 1.55),
                    e + v(-sx * 0.95, 0.0, 1.25),
                    e + v(-sx * 0.8, 0.0, 0.65),
                ],
                &[0.55, 0.5, 0.46, 0.42, 0.38],
            ),
            0.15,
        );
        f.add(Ellipsoid(at(sx * 10.0, 0.0, 5.2), v(0.95, 0.95, 0.45), M3::ID), 0.05);
    }
}

fn donkey(cfg: &Cfg, f: &mut Field) {
    let body = loft::Loft::new(
        &[
            (at(-5.6, 0.2, 4.1), 1.6, 1.5, 1.6),
            (at(-3.6, 0.2, 4.4), 2.5, 2.1, 2.1),
            (at(-0.4, 0.2, 4.2), 2.3, 1.85, 1.9),
            (at(2.6, 0.1, 4.5), 2.4, 2.2, 2.2),
            (at(4.4, -0.2, 4.8), 1.7, 1.8, 2.0),
        ],
        v(0.0, 0.0, 1.0),
        26,
    );
    f.add(body, 0.35);
    let poll = at(6.9, -1.0, 9.6);
    f.add(
        loft::Loft::new(
            &[(at(3.9, -0.1, 4.9), 1.55, 1.7, 1.7), (at(5.6, -0.5, 6.9), 1.15, 1.35, 1.35), (poll, 1.0, 1.05, 1.05)],
            v(-0.8, 0.0, 0.6),
            16,
        ),
        0.6,
    );
    let d = v(0.35, -0.85, -0.4).unit(); // nose: forward and out to the front
    let up = (v(0.0, 0.0, 1.0) - d * d[2]).unit();
    let s = d.cross(up);
    let pp = |a: f64, b: f64, c: f64| poll + s * a + d * b + up * c;
    f.add(
        loft::Loft::new(
            &[
                (pp(0.0, -0.2, 0.0), 1.1, 1.0, 1.1),
                (pp(0.0, 1.2, -0.1), 1.05, 0.9, 1.15),
                (pp(0.0, 2.5, -0.25), 0.72, 0.65, 0.75),
                (pp(0.0, 3.5, -0.3), 0.9, 0.75, 0.75),
            ],
            up,
            16,
        ),
        0.3,
    );
    for a in [-1.0, 1.0] {
        f.add(Sphere(pp(a * 0.88, 0.75, 0.35), 0.45), 0.1); // brow and eye
        f.add(Sphere(pp(a * 1.14, 0.95, 0.3), cfg.r_feature(0.24)), 0.02);
        f.sub(Sphere(pp(a * 0.42, 4.3, 0.0), 0.3), 0.05); // nostril
        ears(cfg, f, pp(a * 0.65, -0.1, 0.6), pp(a * 2.0, -0.7, 3.8), d * 0.6 + s * a * 0.5, 0.65);
    }
    f.sub(loft::cord(&[pp(-0.95, 3.1, -0.6), pp(0.0, 4.15, -0.55), pp(0.95, 3.1, -0.6)], &vec![0.12; 3]), 0.05); // mouth
    for i in 0..9 {
        // upright mane
        let t = i as f64 / 8.0;
        let o = at(3.2 + 3.5 * t, -0.1 - 0.9 * t, 6.4 + 3.9 * t);
        f.add(
            loft::lock(
                cfg,
                o - v(-0.3, 0.0, 0.2),
                v(-0.75, 0.0, 0.65),
                1.5,
                0.45,
                v(0.6, 0.0, 0.75),
                v(-1.0, 0.0, -0.2),
                0.5,
                0.0,
            ),
            0.1,
        );
    }
    for sx in [-1.0, 1.0] {
        // folded legs
        let y = sx * 2.0;
        f.add(loft::muscle(at(3.6, y * 0.7, 5.2), at(5.6, y * 1.1, 3.5), 0.9, 1.1, 0.65), 0.4);
        f.add(loft::cord(&[at(5.6, y * 1.1, 3.4), at(5.0, y * 1.25, 2.8), at(3.4, y * 1.35, 2.75)], &[0.7, 0.55, 0.45]), 0.2);
        f.add(Cone(at(3.5, y * 1.35, 2.75), at(2.6, y * 1.35, 2.7), 0.5, 0.65), 0.05); // hoof
        f.sub(Cone(at(3.25, y * 1.35, 3.6), at(3.25, y * 1.35 + sx * 0.8, 2.6), 0.14, 0.14), 0.05);
        f.add(loft::muscle(at(-4.6, y * 0.85, 4.9), at(-2.8, y * 1.15, 3.3), 1.1, 1.7, 0.65), 0.4);
        f.add(loft::cord(&[at(-2.9, y * 1.2, 3.2), at(-4.6, y * 1.45, 2.8), at(-2.8, y * 1.5, 2.75)], &[0.7, 0.55, 0.45]), 0.2);
        f.add(Cone(at(-2.8, y * 1.5, 2.75), at(-1.9, y * 1.5, 2.7), 0.5, 0.65), 0.05);
    }
    f.add(loft::cord(&[at(-6.4, 0.2, 5.0), at(-7.4, -0.6, 4.6), at(-7.7, -1.7, 3.3)], &[0.55, 0.42, 0.4]), 0.2);
    for a in [-0.4, 0.0, 0.4] {
        f.add(
            loft::lock(cfg, at(-7.7, -1.7, 3.5), v(a * 0.5, -0.4, -0.8), 1.6, 0.4, v(1.0, 0.0, 0.0), v(a, -0.6, -0.3), 0.45, 0.1),
            0.08,
        );
    }
}

fn piglet(cfg: &Cfg, f: &mut Field) {
    let ll = Local { c: at(7.3, -1.7, 3.8), r: rot(0.0, 0.0, 28.0) * rot(0.0, 18.0, 0.0), s: 1.0 };
    f.add(ll.ell(v(0.0, 0.0, 0.0), v(1.45, 1.05, 1.05), M3::ID), 0.15);
    f.add(ll.sphere(v(1.25, -0.3, 0.8), 0.85), 0.35); // head, raised
    f.add(ll.cone(v(1.6, -0.45, 1.0), v(2.25, -0.65, 1.55), 0.48, 0.45), 0.1); // snout
    for a in [-1.0, 1.0] {
        f.sub(ll.sphere(v(2.5, -0.65 + a * 0.18, 1.75), 0.14), 0.02);
        f.add(ll.cone(v(1.0, -0.3 + a * 0.55, 1.35), v(0.6, -0.3 + a * 0.9, 2.05), 0.34, cfg.r_feature(0.16)), 0.08);
        f.add(ll.sphere(v(1.75, -0.35 + a * 0.6, 1.25), cfg.r_feature(0.15)), 0.02);
        for x in [-0.8, 0.7] {
            f.add(ll.cone(v(x, a * 0.55, -0.4), v(x + 0.2, a * 0.75, -1.5), 0.42, 0.34), 0.15);
        }
    }
    f.add(
        loft::cord(
            &[v(-1.3, 0.0, 0.2), v(-1.9, -0.2, 0.55), v(-1.75, -0.35, 1.05), v(-1.4, -0.3, 0.85)]
                .into_iter()
                .map(|q| ll.p(q))
                .collect::<Vec<_>>(),
            &vec![cfg.r_feature(0.24); 4],
        ),
        0.05,
    );
}

fn puppy(cfg: &Cfg, f: &mut Field) {
    f.add(Ellipsoid(at(-6.0, -1.0, 6.5), v(0.95, 0.95, 1.35), rot(0.0, 25.0, 0.0)), 0.2); // sitting body
    f.add(Ellipsoid(at(-6.4, -0.9, 5.7), v(1.15, 1.15, 0.85), M3::ID), 0.3); // haunches
    f.add(Sphere(at(-5.45, -1.35, 8.1), 0.82), 0.2);
    f.add(Cone(at(-5.05, -1.5, 8.25), at(-4.3, -1.8, 8.65), 0.45, 0.34), 0.12); // muzzle
    f.add(Sphere(at(-4.2, -1.85, 8.75), cfg.r_feature(0.22)), 0.02);
    for a in [-1.0, 1.0] {
        f.add(Cone(at(-5.8, -1.35 + a * 0.55, 8.6), at(-6.1, -1.35 + a * 0.8, 9.6), 0.36, cfg.r_feature(0.16)), 0.08);
        f.add(Sphere(at(-4.9, -1.55 + a * 0.45, 8.45), cfg.r_feature(0.14)), 0.02);
        f.add(
            loft::cord(
                &[at(-5.6, -1.2 + a * 0.55, 6.9), at(-5.0, -1.3 + a * 0.6, 5.9), at(-4.7, -1.35 + a * 0.6, 5.7)],
                &[0.36, 0.32, 0.36],
            ),
            0.1,
        );
    }
    f.add(loft::cord(&[at(-7.2, -0.8, 5.8), at(-8.0, -0.7, 6.3), at(-8.0, -0.8, 7.2)], &[0.42, 0.34, cfg.r_feature(0.24)]), 0.1);
}

/// A bird's foot clamped on the donkey: three toes forward and one back, hooked.
fn talons(cfg: &Cfg, f: &mut Field, ankle: V3, fwd: V3) {
    let fwd = fwd.unit();
    let sd = v(0.0, 0.0, 1.0).cross(fwd);
    let c = ankle + v(0.0, 0.0, -0.55) + fwd * 0.3;
    f.add(Cone(ankle, c, 0.55, 0.62), 0.2);
    for (d, ln) in [[-1.0, 0.0, 1.0].into_iter().map(|a| (fwd + sd * a * 0.75, 1.0)).collect::<Vec<_>>(), vec![(-fwd, 0.75)]]
        .concat()
        .iter()
        .copied()
    {
        let d = d.unit();
        let k1 = c + d * 1.1 * ln + v(0.0, 0.0, 0.05);
        let tip = k1 + d * 0.7 * ln + v(0.0, 0.0, -1.0);
        f.add(loft::cord(&[c, k1, k1 + d * 0.6 * ln - v(0.0, 0.0, 0.3), tip], &[0.45, 0.4, 0.34, cfg.r_feature(0.14)]), 0.08);
    }
    for t in [0.2, 0.45, 0.7] {
        // scales up the shank
        f.add(Sphere(ankle + v(0.0, 0.0, t) + fwd * 0.45, cfg.r_feature(0.3)), 0.05);
    }
}

/// Two-headed serpent: one end wound up the forearm and rearing over the fist, the other hanging below it.
fn serpent(cfg: &Cfg, f: &mut Field, sx: f64, el: V3, h: V3) {
    let ax = (h - el).unit();
    let u = ax.cross(v(0.0, 1.0, 0.0)).unit();
    let vv = ax.cross(u);
    let coil = linspace(0.12, 0.82, 15)
        .zip(linspace(0.0, 3.6 * PI, 15))
        .map(|(t, a)| el + (h - el) * t + (u * a.cos() + vv * a.sin()) * 0.95)
        .collect::<Vec<_>>();
    let low =
        [v(sx * 1.9, -0.5, -3.4), v(sx * 0.8, -0.2, -3.9), v(sx * 0.3, 0.1, -2.6)].into_iter().map(|q| h + q).collect::<Vec<_>>();
    let head = h + v(sx * 1.55, -0.9, 3.3);
    let up = [v(0.0, -0.6, 0.5), v(-sx * 0.2, -0.5, 1.9), v(sx * 0.4, -0.6, 3.0)].into_iter().map(|q| h + q).collect::<Vec<_>>();
    let pts = [[[[low, vec![el + (h - el) * 0.05 + u * 0.95]].concat(), coil].concat(), up].concat(), vec![head]].concat();
    f.add(
        loft::cord(
            &pts,
            &[[vec![cfg.r_feature(0.34), 0.45, 0.52], vec![0.55; pts.len() - 6]].concat(), vec![0.55, 0.5, 0.45]].concat(),
        ),
        0.06,
    );
    for [p, d] in [[head, v(sx * 0.85, -0.5, -0.1).unit()], [h + v(sx * 1.9, -0.5, -3.4), v(sx * 0.8, -0.3, 0.5).unit()]] {
        let s = d.cross(v(0.0, 0.0, 1.0)).unit();
        let t = s.cross(d);
        let rr = M3([s, d, t]);
        f.add(Ellipsoid(p + d * 0.55, v(0.68, 0.95, 0.46), rr), 0.15);
        f.sub(Cone(p + d * 0.7 - t * 0.08, p + d * 1.8 - t * 0.2, 0.08, 0.24), 0.04); // gape
        for e in [-1.0, 1.0] {
            f.add(Sphere(p + d * 0.65 + s * e * 0.52 + t * 0.27, cfg.r_feature(0.25)), 0.02);
        }
    }
}

/// Lion's head in the frame L (x her left, -y toward the nose) with a donkey's teeth and ears.
fn head(cfg: &Cfg, f: &mut Field, ll: &Local) {
    f.add(ll.ell(v(0.0, 0.2, 0.1), v(1.75, 1.8, 1.55), M3::ID), 0.3); // cranium
    f.add(ll.cone(v(0.0, -0.8, 0.1), v(0.0, -2.15, -0.25), 0.9, 0.72), 0.35); // muzzle
    f.add(ll.cone(v(0.0, -0.9, 0.75), v(0.0, -2.45, 0.2), 0.45, 0.4), 0.2); // nose bridge
    f.add(ll.ell(v(0.0, -2.65, 0.15), v(0.6, 0.35, 0.34), M3::ID), 0.08); // nose leather
    let jaw = Local { c: ll.p(v(0.0, -0.3, -0.85)), r: ll.r * rot(30.0, 0.0, 0.0), s: ll.s };
    f.sub(ll.ell(v(0.0, -2.0, -1.0), v(0.95, 1.35, 0.55), M3::ID), 0.12);
    f.add(jaw.cone(v(0.0, 0.0, -0.25), v(0.0, -1.9, -0.45), 0.8, 0.55), 0.15);
    f.add(jaw.cone(v(0.0, -0.4, 0.05), v(0.0, -1.75, -0.05), 0.35, 0.28), 0.05); // tongue
    for sx in [-1.0, 1.0] {
        f.add(ll.ell(v(sx * 0.55, -2.15, -0.15), v(0.65, 0.62, 0.52), M3::ID), 0.15); // whisker pads
        f.add(ll.ell(v(sx * 1.15, -0.55, -0.35), v(0.75, 0.9, 0.72), M3::ID), 0.35); // cheeks
        f.sub(ll.sphere(v(sx * 0.25, -3.0, 0.1), 0.15), 0.04);
        f.sub(ll.ell(v(sx * 0.75, -1.55, 0.6), v(0.52, 0.4, 0.34), rot(0.0, -sx * 18.0, 0.0)), 0.1); // eye socket
        f.add(ll.sphere(v(sx * 0.74, -1.33, 0.58), 0.36), 0.02);
        f.add(ll.cone(v(sx * 1.2, -1.2, 1.15), v(sx * 0.42, -1.7, 0.86), 0.28, 0.34), 0.12); // scowling brow
        // fangs
        f.add(ll.cone(v(sx * 0.72, -2.25, -0.5), v(sx * 0.74, -2.3, -1.45), cfg.r_feature(0.28), cfg.pick(0.1, 0.45)), 0.04);
        f.add(jaw.cone(v(sx * 0.55, -1.8, -0.1), v(sx * 0.6, -1.95, 0.7), cfg.r_feature(0.24), cfg.pick(0.1, 0.45)), 0.04);
        f.add(ll.ell(v(sx * 0.24, -2.42, -0.68), v(0.21, 0.2, 0.4), M3::ID), 0.02); // donkey's square incisors
        f.add(jaw.ell(v(sx * 0.2, -1.9, 0.08), v(0.18, 0.18, 0.3), M3::ID), 0.02);
        ears(cfg, f, ll.p(v(sx * 1.05, 0.1, 1.1)), ll.p(v(sx * 2.9, 0.6, 5.0)), ll.r * v(sx * 0.15, -1.0, 0.3), 0.85 * ll.s);
    }
}

fn lamashtu(cfg: &Cfg, f: &mut Field, rng: &mut Rng) -> Local {
    let torso = loft::Loft::new(
        &[
            (at(-0.5, 0.3, 9.0), 1.85, 1.35, 1.35),
            (at(-0.4, 0.2, 10.6), 1.6, 1.2, 1.2),
            (at(-0.3, 0.0, 12.0), 1.35, 1.0, 1.0),
            (at(-0.25, -0.1, 13.8), 2.05, 1.4, 1.4),
            (at(-0.2, -0.1, 15.1), 2.2, 1.25, 1.25),
            (at(-0.2, -0.1, 16.1), 1.1, 0.8, 0.8),
        ],
        v(0.0, -1.0, 0.0),
        24,
    );
    f.add(torso.clone(), 0.25);
    f.add(Cone(at(-0.2, -0.1, 15.6), at(-0.2, -0.5, 17.6), 1.15, 1.1), 0.4); // neck
    // legs: right knee down on the donkey's back, left talon braced on its shoulder
    let (hip_r, knee_r, an_r) = (at(-1.5, 0.3, 9.3), at(-2.7, -2.0, 6.9), at(-4.6, -0.2, 7.3));
    let (hip_l, knee_l, an_l) = (at(0.6, 0.2, 9.4), at(3.5, -2.5, 9.7), at(3.6, -2.0, 7.2));
    for [hip, kn, an] in [[hip_r, knee_r, an_r], [hip_l, knee_l, an_l]] {
        f.add(loft::muscle(hip, kn, 1.15, 1.15, 0.62), 0.5);
        f.add(Sphere(kn, 0.82), 0.3);
        f.add(loft::cord(&[kn, kn + (an - kn) * 0.35, an], &[0.8, 0.82, 0.5]), 0.3);
    }
    talons(cfg, f, an_r, v(-1.0, -0.25, 0.0));
    talons(cfg, f, an_l, v(0.3, -1.0, 0.0));
    let mut arms = Pair([[V3::default(); 2]; 2]);
    for sx in [-1.0, 1.0] {
        let (sh, el, h) = (at(-0.2 + sx * 2.3, -0.1, 14.9), at(-0.2 + sx * 4.5, -0.3, 13.4), at(-0.2 + sx * 5.8, -1.5, 16.2));
        arms[sx] = [el, h];
        f.add(Sphere(sh, 1.05), 0.5);
        f.add(loft::muscle(sh, el, 0.82, 0.82, 0.65), 0.3);
        f.add(Cone(sh, el, 0.72, 0.55), 0.25);
        f.add(Sphere(el, 0.62), 0.15);
        f.add(loft::cord(&[el, el + (h - el) * 0.3, h], &[0.66, 0.68, 0.46]), 0.2);
        f.add(Ellipsoid(h, v(0.82, 0.72, 0.88), M3::ID), 0.2);
        for i in 0..4 {
            // long fingers curled round the serpent, each ending in a hooked nail
            let z = -0.6 + 0.42 * i as f64;
            let a = h + v(sx * 0.55, -0.35, z);
            let b = h + v(0.0, -0.85, z);
            f.add(
                loft::cord(
                    &[a, b, h + v(-sx * 0.8, -0.55, z - 0.05), h + v(-sx * 1.05, -0.05, z - 0.2)],
                    &[0.3, 0.3, 0.28, cfg.r_feature(0.14)],
                ),
                0.04,
            );
        }
    }
    let hl = Local { c: at(-0.2, -0.75, 18.6), r: rot(8.0, 0.0, 0.0), s: 1.08 };
    head(cfg, f, &hl);
    let on = |t: f64, ang: f64, sx: f64| {
        let a = torso.surf(t, ang, sx, 0.0);
        (a, (torso.surf(t, ang, sx, 0.4) - a).unit())
    };
    let tuft = |f: &mut Field, rng: &mut Rng, o: V3, nrm: V3, d: V3, ll: f64, w: f64, lift: f64, k: f64| {
        let (nrm, d) = (nrm.unit(), d.unit());
        let a = (d + nrm * lift + V3(std::array::from_fn(|_| rng.uniform(-0.1, 0.1)))).unit();
        f.add(
            loft::lock(
                cfg,
                o - nrm * 0.15,
                a,
                ll * rng.uniform(0.85, 1.15),
                w,
                a.cross(nrm),
                d + nrm * 0.05,
                0.44,
                rng.uniform(0.02, 0.06) * rng.choice(&[-1.0, 1.0]),
            ),
            k,
        );
    };
    let down = v(0.0, 0.0, -1.0);
    // mane: three rings about the face, then falling over breast, shoulders and back
    for (ring, V3([r, y, ll])) in [v(1.55, -0.2, 1.9), v(1.7, 0.6, 2.4), v(1.35, 1.35, 2.4)].into_iter().enumerate() {
        let n = 13 - ring;
        for j in 0..n {
            let a = -PI * 0.5 + 2.0 * PI * (j as f64 + 0.5) / n as f64; // from under the chin round
            let out = hl.r * v(a.cos(), 0.0, a.sin());
            let o = hl.p(v(a.cos() * r, y, a.sin() * r * 0.92));
            let d = out * 0.6 + hl.r * v(0.0, 0.7, 0.0) + down * (if a.sin() < 0.4 { 0.75 } else { 0.15 });
            tuft(f, rng, o, out, d, ll, 0.78, 0.3, 0.18);
        }
    }
    let falls: [(f64, &[f64]); 3] =
        [(0.82, &[0.0, 30.0, 60.0, 90.0, 120.0, 150.0, 178.0]), (0.66, &[105.0, 135.0, 165.0]), (0.5, &[140.0, 170.0])];
    for (t, angs) in falls {
        for sx in [-1.0, 1.0] {
            for ang in angs.iter().copied() {
                let (o, nr) = on(t, ang, sx);
                // up = -y: angle 0 is the breast, 180 the spine
                tuft(f, rng, o, nr, down + nr * 0.05, if ang < 100.0 { 3.0 } else { 2.7 }, 0.82, 0.25, 0.14);
            }
        }
    }
    // belt and the long fringed skirt
    for sx in [-1.0, 1.0] {
        f.add(
            loft::cord(
                &(0..181).step_by(20).map(|a| torso.surf(0.17, f64::from(a), sx, 0.2)).collect::<Vec<_>>(),
                &vec![0.34; 10],
            ),
            0.08,
        );
        for (row, t) in [0.17, 0.08].into_iter().enumerate() {
            for ang in arange(8.0 + 11.0 * row as f64, 181.0, 24.0).collect::<Vec<_>>() {
                if sx > 0.0 && (30.0 < ang && ang < 90.0) {
                    // parted over the raised leg
                    continue;
                }
                let (o, nr) = on(t, ang, sx);
                tuft(f, rng, o + nr * 0.2, nr, down + nr * 0.3, 3.4 - 0.4 * row as f64, 0.85, 0.3, 0.12);
            }
        }
    }
    // shaggy thighs, shins and upper arms
    for [hip, kn, an] in [[hip_r, knee_r, an_r], [hip_l, knee_l, an_l]] {
        for (a, b, r) in [(hip, kn, 0.95), (kn, an, 0.6)] {
            let ax = (b - a).unit();
            let u = ax.cross(v(0.0, 0.0, 1.0)).unit();
            let vvv = ax.cross(u);
            for (i, t) in [0.25, 0.6].into_iter().enumerate() {
                for j in 0..5 {
                    let th = 2.0 * PI * (j as f64 + 0.5 * i as f64) / 5.0;
                    let nr = u * th.cos() + vvv * th.sin();
                    tuft(f, rng, a + (b - a) * t + nr * r * 0.7, nr, ax, 1.4, 0.55, 0.05, 0.15);
                }
            }
        }
    }
    for sx in [-1.0, 1.0] {
        let [el, _] = arms[sx];
        // hair hanging under the upper arms
        let sh = at(-0.2 + sx * 2.3, -0.1, 14.9);
        for t in [0.3, 0.6, 0.9] {
            tuft(
                f,
                rng,
                sh + (el - sh) * t + v(0.0, 0.35, -0.45),
                v(0.0, 0.5, -0.8),
                v(sx * 0.2, 0.35, -1.0),
                1.7,
                0.6,
                0.05,
                0.15,
            );
        }
    }
    for [x, z] in [[0.0, 0.5], [-0.55, -0.1], [0.55, -0.1]] {
        // the crown of the mane, behind
        tuft(f, rng, hl.p(v(x, 1.75, z)), hl.r * v(x, 1.0, z), hl.r * v(x * 0.4, 0.45, -1.0), 2.3, 0.75, 0.15, 0.2);
    }
    for sx in [-1.0, 1.0] {
        let [el, h] = arms[sx];
        serpent(cfg, f, sx, el, h);
    }
    hl
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 5252;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(25.0);
    let h = cfg.vox(cfg.pick(0.106, 0.112));
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-r_top - 0.3, -r_top - 0.3, hh - 0.6), v(r_top + 0.3, r_top + 0.3, hh + 27.0), h);
    let river = |p: V3| {
        // ripples running down the river, breaking against the hull
        let hull = (p[0] / 1.15).hypot(p[1] * 2.2);
        let w = 0.22 * (2.6 * p[1] + 1.1 * (0.55 * p[0]).sin()).sin()
            + 0.26 * (2.4 * hull).sin() * (-((hull - 9.5) / 3.0).powi(2)).exp();
        let fade = ((r_top - 0.5 - p[0].hypot(p[1])) / 1.5).clamp(0.0, 1.0);
        (p[2] - hh - 0.05 - (0.35 + w) * fade) * 0.8
    };
    f.add(Func(river, v(-r_top, -r_top, hh - 0.6), v(r_top, r_top, hh + 1.6)), 0.0);
    boat(cfg, &mut f);
    donkey(cfg, &mut f);
    piglet(cfg, &mut f); // in the bow, beyond the donkey's forelegs
    puppy(cfg, &mut f);
    let hl = lamashtu(cfg, &mut f, &mut rng);
    let streaks = Noise3::new(0.5, seed);
    let relief =
        |p: V3| if p[2] > hh + 3.0 { cfg.pick(0.05, 0.03) * streaks.at(v(p[0] * 1.5, p[1] * 1.5, p[2] * 0.4)) } else { 0.0 };
    f.ripple(0.3, relief); // fine streaked hair on every surface above the deck
    f.map(|_, d| d - cfg.pick(0.035, 0.08)); // carry lock tips, nails and ear rims over the minimum wall
    f.map(|p, d| d.max((hh - 0.55 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.2))));
    // fill sealed pockets left where locks and limbs overlap
    f.fill_voids();
    let head_top = hl.p(v(0.0, 0.2, 1.65))[2] - hh;
    let m = largest(f.to_solid()?);
    figure(bevel_base(diam, cfg).union(&m), &[("head_top", head_top)])
}
