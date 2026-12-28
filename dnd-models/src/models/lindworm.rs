//! Lindworm, Large, 50 mm base: the wingless serpent-dragon of Norse and Germanic folklore, which lives deep in
//! the forest and broods over a treasure that grows as it grows. Swedish accounts give it a mane down the neck, eyes
//! like saucers, a forked tongue and a mouth full of white teeth. It lies in a ring round its hoard, climbs the back of
//! an old runestone and leans out over the top, its only two feet hooked over the stone's shoulders.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::frame;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::smoothstep;
use crate::geom::v;
use crate::kits::common;
use crate::kits::monster::faerie_dragon::FlatEllipse;
use crate::kits::monster::loft::Loft;
use crate::kits::monster::loft::cord as lcord;
use crate::kits::monster::loft::curve;
use crate::kits::monster::loft::lock;
use crate::kits::monster::mushhushshu::Swept;
use crate::kits::parts::Drum;
use crate::kits::place;
use crate::kits::townsfolk;
use crate::kits::wetland::Hide;
use crate::kits::wetland::Part;
use crate::mesh::no_specks;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Displace;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Op;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::smax;
use crate::sdf::sub;
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const BODY: [(f64, f64, f64, f64); 24] = [
    (0.6, -6.6, 34.4, 2.1),
    (0.4, -3.2, 35.0, 2.3),
    (0.0, -0.7, 32.6, 2.6),
    (0.0, -0.9, 29.2, 3.1),
    (0.0, 1.3, 26.4, 3.6),
    (0.0, 5.6, 25.0, 3.7),
    (-0.5, 9.8, 21.4, 3.6),
    (-0.4, 11.2, 15.5, 3.45),
    (1.6, 12.2, 9.4, 3.3),
    (6.6, 12.9, 4.9, 3.2),
    (13.0, 10.2, 3.0, 3.05),
    (17.4, 2.5, 2.7, 2.9),
    (17.1, -6.5, 2.55, 2.75),
    (11.6, -14.2, 2.4, 2.6),
    (2.0, -18.0, 2.2, 2.4),
    (-8.0, -16.5, 2.0, 2.2),
    (-15.4, -10.0, 1.8, 2.0),
    (-18.6, -1.0, 1.65, 1.8),
    (-17.4, 7.5, 1.45, 1.6),
    (-13.0, 14.2, 1.3, 1.4),
    (-7.4, 18.2, 1.7, 1.2),
    (-3.0, 19.4, 4.0, 1.0),
    (-1.9, 19.0, 7.2, 0.85),
    (-3.6, 18.8, 9.4, 0.62),
];
/// middle, half thickness, half width, spring of the arch, top
const STONE_Y: f64 = 3.3;
const STONE_T: f64 = 2.5;
const STONE_W: f64 = 7.9;
const STONE_Z: f64 = 14.0;
const STONE_TOP: f64 = 22.0;
const MOUND: [f64; 2] = [0.0, -7.2];
const MOUND_R: V3 = v(12.0, 7.8, 4.7);
/// Younger futhark: the strokes of a letter in a unit cell (width, height).
fn runes(ch: char) -> &'static [&'static [(f64, f64)]] {
    match ch {
        'r' => &[&[(0.0, 0.0), (0.0, 1.0), (0.6, 0.76), (0.0, 0.5), (0.6, 0.0)]],
        'a' => &[&[(0.3, 0.0), (0.3, 1.0)], &[(0.0, 0.66), (0.6, 0.4)]],
        'i' => &[&[(0.3, 0.0), (0.3, 1.0)]],
        's' => &[&[(0.0, 1.0), (0.0, 0.45), (0.5, 0.62), (0.5, 0.0)]],
        't' => &[&[(0.35, 0.0), (0.35, 1.0), (0.0, 0.66)], &[(0.35, 1.0), (0.7, 0.66)]],
        'u' => &[&[(0.0, 0.0), (0.0, 1.0), (0.6, 0.6), (0.6, 0.0)]],
        'n' => &[&[(0.3, 0.0), (0.3, 1.0)], &[(0.0, 0.4), (0.6, 0.66)]],
        'þ' => &[&[(0.0, 0.0), (0.0, 1.0)], &[(0.0, 0.82), (0.5, 0.52), (0.0, 0.24)]],
        ':' => &[&[(0.3, 0.25), (0.3, 0.3)], &[(0.3, 0.7), (0.3, 0.75)]],
        _ => unreachable!("no rune for {ch}"),
    }
}
const TEXT: &str = "raistu:stain:þinsi";
/// `loft.cord`, never thinner than 1.1 mm on FDM.
fn cord(cfg: &Cfg, pts: &[V3], rs: &[f64]) -> Loft {
    lcord(pts, &rs.iter().copied().map(|r| cfg.pick(r, r.max(0.55))).collect::<Vec<_>>())
}

fn back_hint(h: f64) -> impl Fn(V3) -> V3 {
    move |p: V3| {
        let mut w = smoothstep(h + 5.0, h + 11.0, p[2]);
        if p[0] < -1.0 && p[1] > 15.0 {
            // raised tail
            w = smoothstep(h + 3.0, h + 6.0, p[2]);
        }
        v(0.0, 0.0, 1.0) * (1.0 - w) + v(0.0, 1.0, 0.45) * w
    }
}

/// Head in its own frame (faces -Y). Returns (masses, details).
fn head_ops(cfg: &Cfg, cc: V3, rr: M3) -> (Vec<Op>, Vec<Op>) {
    let pp = |q: V3| cc + rr * q;
    let ee = |q: V3, rad: V3, rr2: Option<M3>| {
        Ellipsoid(
            pp(q),
            rad,
            match rr2 {
                Some(rr2) => rr * rr2,
                None => rr,
            },
        )
    };
    let up = [
        (4.0, -0.3, 2.3, 2.3, 2.2),
        (1.6, 0.5, 3.1, 2.4, 2.2),
        (-1.4, 0.6, 3.1, 2.1, 1.5),
        (-4.4, 0.1, 2.35, 1.6, 1.1),
        (-7.4, -0.1, 1.95, 1.35, 0.95),
        (-9.6, 0.1, 1.75, 1.35, 0.9),
        (-10.8, 0.2, 1.3, 1.05, 0.8),
    ];
    let lo = [
        (2.6, -1.7, 2.3, 1.1, 1.4),
        (-0.6, -2.1, 2.4, 0.7, 1.25),
        (-4.0, -2.1, 1.9, 0.55, 1.05),
        (-7.2, -2.0, 1.55, 0.5, 0.95),
        (-9.2, -1.7, 1.15, 0.5, 0.85),
    ];
    let (hinge, rj) = (v(0.0, 1.6, -1.4), rot(31.0, 0.0, 0.0));
    let j = |q: V3| pp(hinge + rj * (q - hinge));
    let (uu, dd) = (rr * v(0.0, 0.0, 1.0), rr * rj * v(0.0, 0.0, 1.0));
    let mut b = vec![
        add(
            Swept::new(
                &up.iter()
                    .copied()
                    .map(|(y, z, a, h, d)| {
                        let q0 = pp(v(0.0, y, z));
                        [q0[0], q0[1], q0[2], a, h, d]
                    })
                    .collect::<Vec<_>>(),
                Some(uu),
            ),
            1.0,
        ),
        add(
            Swept::new(
                &lo.iter()
                    .copied()
                    .map(|(y, z, a, h, d)| {
                        let q0 = j(v(0.0, y, z));
                        [q0[0], q0[1], q0[2], a, h, d]
                    })
                    .collect::<Vec<_>>(),
                Some(dd),
            ),
            0.35,
        ),
    ];
    let mut d: Vec<Op> = Vec::new();
    let wid = |rows: &[(f64, f64, f64, f64, f64)], y: f64| {
        interp(
            -y,
            &rows.iter().copied().map(|q| -q.0).collect::<Vec<_>>(),
            &rows.iter().copied().map(|q| q.2).collect::<Vec<_>>(),
        )
    };
    for s in [-1.0, 1.0] {
        // jaw muscle
        // cheekbone running down the snout
        b.push(add(ee(v(s * 2.2, 1.7, -0.9), v(1.3, 1.9, 1.7), Some(rot(20.0, 0.0, s * 8.0))), 0.7));
        b.push(add(ee(v(s * 1.9, -5.2, 0.35), v(0.7, 2.7, 0.7), Some(rot(4.0, 0.0, s * 9.0))), 0.5));
        b.push(add(ee(v(s * 0.95, -9.9, 1.0), v(0.75, 0.95, 0.7), None), 0.35));
        d.push(add(
            cord(
                cfg,
                &[j(v(s * 2.5, 1.2, -1.2)), pp(v(s * 2.6, 0.4, -1.7)), pp(v(s * 2.2, 0.5, -2.6)), j(v(s * 2.2, -0.8, -1.7))],
                &[0.5, 0.42, 0.42, 0.45],
            ),
            0.35,
        )); // stretched corner of the mouth
        // curled nose and nostril
        d.push(add(
            cord(
                cfg,
                &[
                    pp(v(s * 0.5, -7.6, 1.3)),
                    pp(v(s * 0.8, -9.3, 1.75)),
                    pp(v(s * 1.0, -10.7, 1.55)),
                    pp(v(s * 1.45, -11.1, 0.7)),
                    pp(v(s * 1.65, -10.2, 0.45)),
                ],
                &[0.3, 0.48, 0.52, 0.45, 0.34],
            ),
            0.2,
        ));
        d.push(sub(ee(v(s * 1.1, -10.75, 0.95), v(0.4, 0.55, 0.33), None), 0.08));
        // lips, then the teeth in them
        let jaws: [(&dyn Fn(V3) -> V3, &[(f64, f64, f64, f64, f64)], f64, f64); 2] =
            [(&pp, &up, -0.75, 1.0), (&j, &lo, -1.55, -1.0)];
        for (f, rows, z, k) in jaws {
            let ys = linspace(0.2, if k > 0.0 { -9.8 } else { -8.6 }, 7).collect::<Vec<_>>();
            d.push(add(
                cord(
                    cfg,
                    &ys.iter().copied().map(|y| f(v(s * 0.93 * wid(rows, y), y, z + 0.1 * (y * 1.3).sin()))).collect::<Vec<_>>(),
                    &vec![0.42; 7],
                ),
                0.15,
            ));
            let (mut y, mut i) = (if k > 0.0 { -10.2 } else { -8.7 }, 0);
            while y < -1.0 {
                let l = (if i == 1 {
                    1.9
                } else if i == 0 || i == 5 {
                    1.55
                } else {
                    1.0 + 0.22 * f64::from(i % 2)
                }) * (if k > 0.0 { 1.0 } else { 0.9 });
                let x = s * (0.86 * wid(rows, y) - 0.05);
                let r = if l > 1.5 { 0.42 } else { 0.34 };
                d.push(add(
                    lcord(
                        &[f(v(x, y, z)), f(v(x * 1.03, y - 0.1, z - k * l * 0.6)), f(v(x * 0.97, y + 0.22, z - k * l))],
                        &(if !cfg.fdm { [r, r * 0.86, cfg.r_feature(0.2)] } else { [0.55, 0.52, 0.47] }),
                    ),
                    0.05,
                ));
                y += cfg.pick(1.0, 1.5) * (if l > 1.5 { 1.15 } else { 1.0 });
                i += 1;
            }
        }
        // saucer eye: a ball in a raised ring, slit pupil, under a heavy brow
        let (e, look) = (v(s * 2.35, -2.1, 1.55), v(s * 1.0, -0.62, 0.14).unit());
        let (u, vv, w) = frame(look, UP);
        let m = rr * M3([u, vv, w]);
        d.push(sub(Sphere(pp(e + look * 0.75), 1.3), 0.2));
        d.push(add(Sphere(pp(e), 1.32), 0.03));
        d.push(add(Ring(pp(e + look * 0.72), (rr * look).unit(), 1.25, cfg.pick(0.3, 0.36)), 0.08));
        d.push(sub(Ellipsoid(pp(e + look * 1.35), v(0.27, 0.86, 0.5), m), 0.05));
        d.push(add(
            cord(
                cfg,
                &[
                    pp(v(s * 1.0, -4.6, 1.5)),
                    pp(v(s * 1.75, -3.6, 2.6)),
                    pp(v(s * 2.6, -1.9, 3.15)),
                    pp(v(s * 3.2, 0.0, 2.8)),
                    pp(v(s * 3.7, 1.5, 2.6)),
                ],
                &[0.4, 0.66, 0.74, 0.6, cfg.r_feature(0.3)],
            ),
            0.25,
        ));
        // ringed horns, swept back
        let hp = [v(s * 1.6, 1.0, 2.4), v(s * 2.3, 2.8, 4.3), v(s * 2.9, 5.4, 5.6), v(s * 3.0, 8.0, 5.9), v(s * 2.6, 10.0, 6.7)];
        let h = curve(
            &hp.iter()
                .zip([1.05, 0.95, 0.78, 0.58, cfg.r_feature(0.32)])
                .map(|(&q, r)| {
                    let q = pp(q);
                    [q[0], q[1], q[2], r]
                })
                .collect::<Vec<_>>(),
            16,
        );
        let at = |i: usize| v(h[i][0], h[i][1], h[i][2]);
        d.push(add(cord(cfg, &(0..h.len()).map(at).collect::<Vec<_>>(), &h.iter().map(|a| a[3]).collect::<Vec<_>>()), 0.35));
        for i in (3..13).step_by(cfg.choose(1, 2)) {
            d.push(add(Ring(at(i), (at(i + 1) - at(i - 1)).unit(), h[i][3] * 0.95, cfg.pick(0.2, 0.28)), 0.08));
        }
        // jowl spines
        for (y, z, l, upup) in [(2.6, 0.6, 3.4, 0.35), (2.7, -0.7, 3.9, 0.0), (2.5, -2.0, 3.3, -0.35), (1.7, -3.0, 2.5, -0.6)] {
            let a = v(s * 2.5, y, z);
            let vv = v(s * 0.75, 0.9, upup).unit();
            d.push(add(
                cord(
                    cfg,
                    &[pp(a), pp(a + vv * l * 0.55 + v(0.0, 0.0, -0.15)), pp(a + vv * l + v(0.0, 0.3, 0.25))],
                    &[0.62, 0.5, cfg.r_feature(0.28)],
                ),
                0.25,
            ));
        }
        d.push(add(
            cord(
                cfg,
                &[j(v(s * 0.8, -7.8, -2.6)), j(v(s * 0.9, -7.7, -3.7)), j(v(s * 0.7, -7.0, -4.8))],
                &[0.42, 0.38, cfg.r_feature(0.28)],
            ),
            0.15,
        )); // chin barbels
    }
    for (y, z) in [(-8.4, 1.35), (-7.1, 1.4), (-5.8, 1.62), (-4.5, 1.9)] {
        // bosses along the nose
        d.push(add(ee(v(0.0, y, z), v(0.62, 0.6, 0.45), None), 0.12));
    }
    // tongue, up out of the throat and forked
    let tg = [j(v(0.0, 0.4, -1.3)), j(v(0.0, -3.0, -1.0)), j(v(0.0, -6.6, -0.55)), j(v(0.2, -9.6, -0.5)), j(v(0.4, -11.6, -1.3))];
    d.push(add(
        Loft::new(
            &tg.iter()
                .zip([0.9, 0.95, 0.8, 0.62, 0.55])
                .zip(cfg.choose([0.45, 0.45, 0.42, 0.4, 0.36], [0.55; 5]))
                .map(|((p, a), c)| [p[0], p[1], p[2], a, c, c])
                .collect::<Vec<_>>(),
            Some(dd),
            14,
        ),
        0.12,
    ));
    for s in [-1.0, 1.0] {
        d.push(add(
            cord(
                cfg,
                &[tg[4], j(v(0.4 + s * 0.75, -12.8, -1.7)), j(v(0.4 + s * 1.7, -13.7, -1.2))],
                &[cfg.r_feature(0.38), cfg.r_feature(0.34), cfg.r_feature(0.3)],
            ),
            0.1,
        ));
    }
    (b, d)
}

/// Locks down the back of the neck, from the crown to the shoulders.
fn mane_ops(cfg: &Cfg, body: &Hide) -> Vec<Op> {
    let mut rng = Rng::new(8);
    let mut ops: Vec<Op> = Vec::new();
    let rows = cfg.choose(vec![-62.0, -37.0, -12.0, 14.0, 39.0, 64.0], vec![-56.0, -20.0, 18.0, 56.0]);
    for s0 in common::arange(0.4, 14.5, cfg.pick(1.75, 2.2)) {
        for &a in &rows {
            let a: f64 = a;
            let i = body.index(s0 + rng.uniform(-0.5, 0.5));
            let (p, o) = body.skin(i, a + rng.uniform(-6.0, 6.0), -0.35);
            let t = body.body.t[i];
            let l = (4.6 - 0.05 * s0) * rng.uniform(0.85, 1.2) * (if a.abs() < 20.0 { 1.12 } else { 0.95 });
            let bend = t + o * 0.12 + v(0.0, 0.25, -0.35);
            let wob = rng.uniform(-0.16, 0.16);
            ops.push(add(lock(cfg, p, o * 0.85 + t * 0.75, l, 0.72, t.cross(o), bend, 0.42, 11, wob), 0.12));
        }
    }
    ops
}

/// Hooked blades along the back from the shoulders to the tail.
fn spine_ops(cfg: &Cfg, body: &Hide) -> Vec<Op> {
    let (mut ops, mut s, end): (Vec<Op>, f64, f64) = (Vec::new(), 15.6, body.body.len[body.body.len.len() - 1]);
    let tf = cfg.pick(0.4, 0.56);
    while s < end - 2.5 {
        let i = body.index(s);
        let (r, t, u) = (body.body.r[i][0], body.body.t[i], body.body.u[i]);
        let h = 0.6 + 0.5 * r;
        let w = 0.36 * r + 0.25;
        let q = body.body.c[i] + u * (r - 0.3);
        let row = |p: V3, a: f64, b: f64| [p[0], p[1], p[2], a, b, b];
        ops.push(add(
            Loft::new(
                &[
                    row(q, tf, w),
                    row(q + u * h * 0.55 + t * 0.1 * h, tf, w * 0.85),
                    row(q + u * h + t * 0.55 * h, tf, tf.max(w * 0.5)),
                    row(q + u * h * 1.15 + t * 1.1 * h, tf * 0.95, tf),
                ],
                Some(t),
                9,
            )
            .blade(0.0),
            0.1,
        ));
        s += 0.78 * r + 0.6;
    }
    ops
}

/// Three clawed toes and a thumb; c: palm, u: where the toes point, n: normal of the back of the foot.
fn foot_ops(cfg: &Cfg, c: V3, u: V3, n: V3, s: f64) -> Vec<Op> {
    let u = u.unit();
    let n = (n - u * n.dot(u)).unit();
    let vv = n.cross(u);
    let mut ops = vec![add(Ellipsoid(c, v(1.6, 1.5, 0.95), M3([vv, u, n])), 0.45)];
    for (a, l) in [(-34.0_f64, 2.8), (0.0, 3.2), (34.0, 2.8)] {
        let d = u * a.to_radians().cos() + vv * a.to_radians().sin();
        let (k, t) = (c + d * l * 0.62 + n * 0.5, c + d * l - n * 0.15);
        ops.push(add(cord(cfg, &[c + d * 0.6 + n * 0.1, k, t], &[0.8, 0.78, 0.62]), 0.18));
        ops.push(add(Sphere(k + n * 0.2, 0.68), 0.15));
        ops.push(add(
            cord(cfg, &[t + n * 0.15, t + d * 1.0 + n * 0.1, t + d * 1.8 - n * 0.75], &[0.52, 0.44, cfg.r_feature(0.28)]),
            0.05,
        ));
    }
    ops.push(add(
        cord(
            cfg,
            &[c - u * 0.5 - vv * s * 0.8, c - u * 0.4 - vv * s * 2.0 + n * 0.1, c + u * 0.4 - vv * s * 2.6 - n * 0.5],
            &[0.66, 0.52, cfg.r_feature(0.28)],
        ),
        0.15,
    ));
    ops
}

fn leg_ops(cfg: &Cfg, s: f64, h: f64) -> Vec<Op> {
    let z = |q: V3| v(s * q[0], q[1], q[2] + h);
    let pts = vec![z(v(2.4, 1.2, 26.6)), z(v(5.8, 3.0, 28.0)), z(v(8.6, 4.2, 26.6)), z(v(8.0, 2.8, 23.8)), z(v(6.7, 1.7, 21.0))];
    let leg = Hide::new(
        cfg,
        &pts.iter()
            .copied()
            .zip([2.4, 2.1, 1.65, 1.35, 1.15])
            .map(|(p, r)| [p[0], p[1], p[2], r, r * 1.08, r])
            .collect::<Vec<_>>(),
        |_| v(s * 0.5, 0.75, 0.6),
        cfg.choose(12, 9) as f64,
        false,
    );
    let mut ops = vec![add(leg, 0.8), add(Ellipsoid(z(v(3.0, 1.4, 27.0)), v(2.1, 2.5, 2.6), M3::ID), 0.9)];
    for (dz, l) in [(0.7, 2.6), (-0.5, 3.0), (-1.8, 2.2)] {
        // spurs behind the elbow
        let q = z(v(8.9, 4.7, 26.3 + dz));
        ops.push(add(
            cord(cfg, &[q, q + v(s * 0.5, l * 0.6, 0.0), q + v(s * 0.6, l, 0.5)], &[0.62, 0.48, cfg.r_feature(0.28)]),
            0.2,
        ));
    }
    ops.extend(foot_ops(cfg, z(v(6.1, 1.0, 20.1)), v(s * 0.12, -0.55, -0.85), v(s * 0.5, -0.65, 0.45), s));
    ops
}

/// Line of round-bottomed grooves cut into the face of the stone through (x, z) points.
fn groove(f: &mut Vec<Op>, pts: &[(f64, f64)], r: f64, face: f64) {
    for ((x0, z0), (x1, z1)) in pts.iter().copied().zip(pts[1..].iter().copied()) {
        f.push(sub(Cone(v(x0, face, z0), v(x1, face, z1), r, r), 0.02));
    }
}

/// The runestone with its serpent band.
fn stone_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let (n1, n2) = (Noise3::new(3.2, 41), Noise3::new(0.9, 42));
    let slab = {
        let n1 = n1.clone();
        move |p: V3| {
            let z = p[2] - h;
            let e = ((p[0] / STONE_W).powi(2) + ((z - STONE_Z).max(0.0) / (STONE_TOP - STONE_Z)).powi(2)).sqrt();
            let d = smax((e - 1.0) * 7.9, (p[1] - STONE_Y).abs() - STONE_T, 1.3);
            let side = smoothstep(0.86, 1.0, e).max(smoothstep(STONE_Y - 0.5, STONE_Y + 1.5, p[1])); // only the carved face is dressed
            d + side * (0.45 * n1.at(p) + 0.16 * n2.at(p))
        }
    };
    let mut ops = vec![add(Func(slab, v(-8.8, STONE_Y - 3.4, h - 1.0), v(8.8, STONE_Y + 3.4, h + 22.8)), 0.0)];
    let face = STONE_Y - STONE_T;
    let g = cfg.pick(0.27, 0.36);
    let hw: f64 = 1.12; // half width of the band
    let line = curve(
        &[
            [-1.6, 5.4],
            [-4.2, 5.0],
            [-5.8, 7.4],
            [-5.9, 11.0],
            [-5.6, 14.6],
            [-3.9, 17.6],
            [0.0, 19.0],
            [3.9, 17.6],
            [5.6, 14.6],
            [5.9, 11.0],
            [5.8, 7.4],
            [4.2, 5.0],
            [1.6, 5.4],
        ],
        70,
    )
    .into_iter()
    .map(|[x, z]| v(x, z, 0.0))
    .collect::<Vec<_>>();
    // to the outside of the loop
    let n = common::gradient(&line)
        .into_iter()
        .map(|t| {
            let t = t.unit();
            v(-t[1], t[0], 0.0)
        })
        .collect::<Vec<_>>();
    let up = |q: &[V3]| q.iter().map(|p| (p[0], p[1] + h)).collect::<Vec<_>>();
    for k in [-hw, hw] {
        groove(&mut ops, &up(&line.iter().zip(&n).map(|(&w, &q)| w + q * k).collect::<Vec<_>>()), g, face);
    }
    let s = common::arclen(&line);
    let text = if cfg.fdm { TEXT.replace(':', "") } else { TEXT.to_string() };
    let pitch = (s[s.len() - 1] - 3.0) / text.chars().count() as f64;
    let column = |a: &[V3], k: usize| a.iter().map(|p| p[k]).collect::<Vec<_>>();
    let (lx, ly, nx, ny) = (column(&line, 0), column(&line, 1), column(&n, 0), column(&n, 1));
    for (i, ch) in text.chars().enumerate() {
        let s0 = 1.6 + pitch * (i as f64 + 0.2);
        for stroke in runes(ch) {
            let pts = stroke
                .iter()
                .map(|&(a, b)| {
                    let q = s0 + a * 1.25;
                    let c = v(interp(q, &s, &lx), interp(q, &s, &ly), 0.0);
                    let m = v(interp(q, &s, &nx), interp(q, &s, &ny), 0.0);
                    c + m * (b - 0.5) * 1.5
                })
                .collect::<Vec<_>>();
            groove(&mut ops, &up(&pts), cfg.pick(0.2, 0.27), face);
        }
    }
    // inside the loop: the serpent's head (left) and tail (right) knotted round each other
    let knots: [(&[[f64; 2]], usize); 3] = [
        (&[[-1.6, 6.2], [0.9, 7.4], [2.6, 9.6], [1.6, 12.0], [-0.6, 13.2], [-2.4, 14.4], [-2.0, 15.8], [-0.4, 15.9]], 26),
        (&[[-1.6, 4.6], [1.6, 6.0], [3.8, 9.2], [2.7, 12.8], [0.0, 14.2], [-1.2, 14.8]], 26),
        (&[[1.6, 6.3], [-0.6, 7.6], [-2.7, 9.6], [-2.3, 11.6], [-0.4, 11.6], [0.5, 10.2], [-0.4, 9.2]], 26),
    ];
    for (pts, samples) in knots {
        let q = curve(pts, samples).into_iter().map(|[x, z]| v(x, z, 0.0)).collect::<Vec<_>>();
        groove(&mut ops, &up(&q), g, face);
    }
    ops.push(sub(Sphere(v(-1.25, face, h + 15.2), 0.4), 0.02));
    for (x, y, z, r) in [(-7.4, 1.6, 0.3, 2.0), (7.6, 2.2, 0.2, 2.2), (-8.4, 4.8, 0.2, 1.8), (4.6, 6.6, 0.0, 1.8)] {
        // packing stones
        ops.push(add(
            Displace(
                Ellipsoid(v(x, y, h + z), v(r, r * 0.8, r * 0.75), rot(0.0, 0.0, x * 20.0)),
                {
                    let n1 = n1.clone();
                    move |p: V3| 0.22 * n1.at(p)
                },
                0.3,
            ),
            0.15,
        ));
    }
    ops
}

/// Height of the hoard above the base top.
fn mound_z(x: f64, y: f64) -> f64 {
    let q = ((x - MOUND[0]) / MOUND_R[0]).powi(2) + ((y - MOUND[1]) / MOUND_R[1]).powi(2);
    MOUND_R[2] * 0.0_f64.max(1.0 - q).sqrt()
}

/// Iron-bound chest on the mound, lid thrown back, full of coins. Local frame: the front is -y.
fn chest_ops(cfg: &Cfg, c: V3, m: M3) -> Vec<Op> {
    let p = |q: V3| c + m * q;
    let b = |q: V3, e: V3, r: f64, rr: Option<M3>| {
        Cuboid(
            p(q),
            e,
            r,
            match rr {
                Some(rr) => m * rr,
                None => m,
            },
        )
    };
    let mut ops = vec![
        add(b(v(0.0, 0.0, 0.0), v(3.1, 2.0, 1.6), 0.1, None), 0.0),
        sub(b(v(0.0, 0.0, 1.5), cfg.choose(v(2.4, 1.3, 1.0), v(2.05, 1.0, 1.0)), 0.1, None), 0.0),
    ];
    for z in [-0.55, 0.45] {
        // plank seams
        for y in [-2.0, 2.0] {
            ops.push(sub(Cone(p(v(-3.2, y, z)), p(v(3.2, y, z)), 0.13, 0.13), 0.02));
        }
    }
    // half-round lid, open past the vertical
    let rl = rot(-102.0, 0.0, 0.0);
    let hinge = v(0.0, 2.0, 1.6);
    let l = |q: V3| hinge + rl * q;
    ops.push(add(Drum::new(p(l(v(-3.1, -2.0, 0.0))), p(l(v(3.1, -2.0, 0.0))), 2.0, 2.0), 0.0));
    ops.push(sub(b(l(v(0.0, -2.0, -1.1)), v(3.6, 2.4, 1.1), 0.0, Some(rl)), 0.0));
    ops.push(sub(Drum::new(p(l(v(-2.5, -2.0, 0.0))), p(l(v(2.5, -2.0, 0.0))), cfg.pick(1.3, 0.9), cfg.pick(1.3, 0.9)), 0.03));
    for x in [-2.35, 0.0, 2.35] {
        // iron straps
        ops.push(add(b(v(x, 0.0, -0.05), v(cfg.pick(0.38, 0.5), 2.18, 1.7), 0.08, None), 0.0));
        ops.push(sub(b(v(x, 0.0, 1.6), v(0.6, cfg.pick(1.3, 1.0), 1.0), 0.1, None), 0.0));
        ops.push(add(Ring(p(l(v(x, -2.0, 0.0))), m.0[0].unit(), 2.0, cfg.pick(0.27, 0.34)), 0.02));
        for z in [-0.95, 0.0, 0.95] {
            ops.push(add(Sphere(p(v(x, -2.2, z)), 0.24), 0.03));
        }
    }
    ops.push(sub(b(l(v(0.0, -2.0, -1.25)), v(3.8, 2.6, 1.2), 0.0, Some(rl)), 0.0));
    ops.push(add(b(v(0.0, 0.0, 0.6), v(2.8, 1.7, 0.7), 0.1, None), 0.0));
    ops.push(add(b(v(0.0, -2.3, 0.9), v(0.62, 0.35, 0.62), 0.1, None), 0.03));
    ops.push(sub(Sphere(p(v(0.0, -2.72, 0.85)), 0.22), 0.02));
    ops.push(add(Ellipsoid(p(v(0.0, 0.0, 1.1)), v(2.4, 1.35, 0.95), m), 0.0));
    ops
}

fn coin(cfg: &Cfg, c: V3, n: V3, r: f64) -> Op {
    let n = n.unit();
    let u = n.cross(v(0.3, 1.0, 0.2)).unit();
    add(FlatEllipse::new(c, u, n.cross(u), n, r, r, cfg.pick(0.24, 0.4)), 0.03)
}

/// Skull in a nasal helmet, resting on the coins; faces local -y.
fn skull_ops(cfg: &Cfg, c: V3, m: M3) -> Vec<Op> {
    let p = |q: V3| c + m * q;
    let e = |q: V3, rad: V3| Ellipsoid(p(q), rad, m);
    let mut ops = vec![add(e(v(0.0, 0.0, 0.0), v(1.55, 1.8, 1.6)), 0.0), add(e(v(0.0, -0.95, -1.15), v(1.05, 0.85, 0.95)), 0.3)];
    for s in [-1.0, 1.0] {
        ops.push(sub(e(v(s * 0.62, -1.75, -0.3), v(0.42, 0.6, 0.42)), 0.05));
        ops.push(add(e(v(s * 1.05, -1.2, -0.8), v(0.38, 0.5, 0.3)), 0.15));
    }
    ops.push(sub(e(v(0.0, -1.95, -0.95), v(0.24, 0.4, 0.34)), 0.05));
    ops.push(sub(Cone(p(v(-0.8, -1.75, -1.6)), p(v(0.8, -1.75, -1.6)), 0.14, 0.14), 0.03));
    ops.push(add(e(v(0.0, 0.05, 0.75), v(1.85, 2.05, 1.6)), 0.0));
    ops.push(add(Ring(p(v(0.0, 0.05, 0.45)), m.0[2].unit(), 1.85, cfg.pick(0.3, 0.38)), 0.05));
    ops.push(add(
        cord(
            cfg,
            &[p(v(0.0, -1.95, 0.6)), p(v(0.0, -1.6, 1.7)), p(v(0.0, 0.05, 2.35)), p(v(0.0, 1.7, 1.7)), p(v(0.0, 2.0, 0.6))],
            &[0.34, 0.36, 0.4, 0.36, 0.34],
        ),
        0.08,
    ));
    ops.push(add(
        cord(
            cfg,
            &[p(v(-1.85, 0.0, 0.6)), p(v(-1.35, 0.0, 1.75)), p(v(0.0, 0.05, 2.35)), p(v(1.35, 0.0, 1.75)), p(v(1.85, 0.0, 0.6))],
            &vec![0.3; 5],
        ),
        0.08,
    ));
    ops.push(add(Cone(p(v(0.0, -2.0, 0.5)), p(v(0.0, -2.15, -0.75)), 0.36, cfg.pick(0.32, 0.5)), 0.05));
    ops
}

fn hoard_ops(cfg: &Cfg, hh: f64, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let n1 = Noise3::new(1.4, seed + 1);
    let at = |x: f64, y: f64, dz: f64| v(x, y, hh + mound_z(x, y) + dz);
    let mut g = vec![add(
        Displace(
            Ellipsoid(v(MOUND[0], MOUND[1], hh - 0.1), MOUND_R, M3::ID),
            {
                let n1 = n1.clone();
                move |p: V3| 0.18 * n1.at(p)
            },
            0.3,
        ),
        0.0,
    )];
    for _ in 0..620 {
        let (a, q) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 1.1).sqrt());
        let (x, y) = (MOUND[0] + a.cos() * MOUND_R[0] * q, MOUND[1] + a.sin() * MOUND_R[1] * q);
        let n =
            v((x - MOUND[0]) / MOUND_R[0].powi(2) * 6.0, (y - MOUND[1]) / MOUND_R[1].powi(2) * 6.0, 1.0) + rng.normal3(0.0, 0.28);
        g.push(coin(cfg, at(x, y, 0.12), n, rng.uniform(0.62, 0.85)));
    }
    // chest
    let m = rot(6.0, -5.0, -28.0);
    let c = at(-6.4, -6.2, 1.0);
    g.extend(chest_ops(cfg, c, m));
    for _ in 0..26 {
        let q = [rng.uniform(-2.2, 2.2), rng.uniform(-1.2, 1.2)];
        let h = 1.1 + 0.95 * 0.0_f64.max(1.0 - (q[0] / 2.4).powi(2) - (q[1] / 1.35).powi(2)).sqrt();
        let p = c + m * v(q[0], q[1], h);
        let n = m * (v(q[0] * 0.25, q[1] * 0.4, 1.0) + rng.normal3(0.0, 0.25));
        g.push(coin(cfg, p, n, 0.68));
    }
    // sword driven into the mound
    let (a, d) = (at(6.8, -5.6, -0.6), v(0.26, 0.05, 1.0).unit());
    let e = d.cross(v(0.25, -1.0, 0.0)).unit(); // breadth of the blade and guard
    let t = cfg.pick(0.36, 0.55);
    g.push(add(
        Loft::new(
            &[(0.0, 0.85), (3.0, 0.9), (6.2, 0.95), (8.4, 0.98)]
                .into_iter()
                .map(|(q, w)| {
                    let q0 = a + d * q;
                    [q0[0], q0[1], q0[2], t, w, w]
                })
                .collect::<Vec<_>>(),
            Some(e),
            14,
        )
        .blade(0.0),
        0.0,
    ));
    g.push(add(
        cord(cfg, &[a + d * 8.5 - e * 1.9 - d * 0.1, a + d * 8.5, a + d * 8.5 + e * 1.9 - d * 0.1], &[0.5, 0.58, 0.5]),
        0.05,
    ));
    g.push(add(Cone(a + d * 8.6, a + d * 11.4, cfg.r_haft(0.52), cfg.r_haft(0.52)), 0.05));
    g.extend(common::arange(9.3, 11.2, cfg.pick(0.5, 0.75)).map(|q| add(Ring(a + d * q, d.unit(), 0.52, 0.2), 0.04)));
    for (q, r) in [(-0.72, 0.52), (0.0, 0.72), (0.72, 0.52)] {
        // lobed pommel
        g.push(add(Sphere(a + d * (11.8 + 0.15 * f64::from(q == 0.0)) + e * q, r), 0.06));
    }
    // goblet
    let (c, ax) = (at(-1.2, -11.2, -0.1), v(-0.25, -0.3, 1.0).unit());
    g.push(add(Drum::new(c - ax * 0.2, c + ax * 0.2, 1.05, 1.0), 0.05));
    g.push(add(Cone(c, c + ax * 1.7, 0.7, cfg.r_feature(0.4)), 0.15));
    g.push(add(Ring(c + ax * 1.5, ax.unit(), 0.42, 0.26), 0.05));
    g.push(add(Ellipsoid(c + ax * 3.1, v(1.25, 1.25, 1.5), place::frame(ax, UP)), 0.1));
    g.push(sub(Drum::new(c + ax * 3.7, c + ax * 5.6, 1.6, 1.6), 0.0));
    g.push(add(Ring(c + ax * 3.65, ax.unit(), 1.2, cfg.pick(0.27, 0.36)), 0.04));
    g.push(sub(Ellipsoid(c + ax * 3.7, cfg.choose(v(0.76, 0.76, 1.0), v(0.62, 0.62, 0.9)), place::frame(ax, UP)), 0.04));
    for i in 0..6 {
        let q = PI * i as f64 / 3.0;
        let (u, vv, _) = frame(ax, UP);
        g.push(add(Sphere(c + ax * 2.9 + (u * q.cos() + vv * q.sin()) * 1.22, 0.32), 0.05));
    }
    // crown
    let (c, ax) = (at(3.4, -10.6, 0.45), v(0.3, -0.5, 1.0).unit());
    let (u, vv, _) = frame(ax, UP);
    g.push(add(Ring(c, ax.unit(), 1.5, 0.42), 0.05));
    g.push(add(Ring(c + ax * 0.55, ax.unit(), 1.52, 0.33), 0.05));
    for j in 0..6 {
        let o = u * (j as f64 * PI / 3.0).cos() + vv * (j as f64 * PI / 3.0).sin();
        let tall = j % 2 == 0;
        let tip = c + o * 1.7 + ax * (if tall { 2.2 } else { 1.6 });
        g.push(add(Cone(c + o * 1.5 + ax * 0.5, tip, 0.44, cfg.r_feature(0.3)), 0.06));
        g.push(add(Sphere(tip, if tall { 0.4 } else { 0.3 }), 0.04));
        if tall {
            g.push(add(Sphere(c + o * 1.95 + ax * 0.25, 0.3), 0.04));
        }
    }
    // arm rings
    for (x, y, n) in [(0.6, -7.4, v(0.3, -0.5, 1.0)), (4.1, -7.2, v(-0.3, -0.7, 0.8))] {
        let c = at(x, y, 0.35);
        g.push(add(Ring(c, n.unit(), 1.25, 0.36), 0.03));
        let (u, vv, _) = frame(n, UP);
        g.extend(linspace(0.0, 2.0 * PI, 9).take(8).map(|q| add(Sphere(c + (u * q.cos() + vv * q.sin()) * 1.25, 0.46), 0.05)));
    }
    // round shield, half buried, and the skull
    let (c, n) = (at(9.6, -9.4, 0.9), v(0.45, -0.75, 0.62).unit());
    let (u, vv, _) = frame(n, UP);
    g.push(add(FlatEllipse::new(c, u, vv, n, 2.7, 2.7, cfg.pick(0.45, 0.55)), 0.0));
    g.push(add(Ring(c + n * 0.15, n, 2.65, cfg.pick(0.33, 0.4)), 0.04));
    g.push(add(Ellipsoid(c + n * 0.35, v(0.95, 0.95, 0.95), M3::ID), 0.08));
    for k in [-1.6, -0.55, 0.55, 1.6] {
        // plank seams
        let w = (2.4_f64.powi(2) - k * k).sqrt();
        g.push(sub(Cone(c + n * 0.55 + u * k - vv * w, c + n * 0.55 + u * k + vv * w, 0.14, 0.14), 0.02));
    }
    g.push(add(Ellipsoid(c + n * 0.4, v(0.9, 0.9, 0.9), M3::ID), 0.03));
    g.extend(skull_ops(cfg, at(1.4, -5.0, 2.3), rot(-8.0, 8.0, 12.0)));
    // forest floor: mossy stones, toadstools
    let n2 = Noise3::new(0.7, seed + 2);
    for (x, y, r) in [(9.6, 19.0, 2.4), (12.6, 17.4, 1.6), (-9.6, 9.0, 2.4), (-11.6, 6.0, 1.5), (21.4, 6.6, 1.3)] {
        g.push(add(
            Displace(
                Ellipsoid(v(x, y, hh + 0.2), v(r, r * 0.8, r * 0.75), rot(0.0, 0.0, x * 13.0)),
                {
                    let (n1, n2) = (n1.clone(), n2.clone());
                    move |p: V3| 0.3 * n1.at(p) + 0.13 * n2.at(p)
                },
                0.45,
            ),
            0.2,
        ));
    }
    for (x, y, sc) in [
        (6.4, 18.8, 1.25),
        (5.0, 20.4, 0.9),
        (7.4, 21.0, 0.75),
        (-10.6, 11.4, 1.1),
        (-7.4, 11.6, 0.8),
        (-19.4, -11.6, 1.0),
        (-17.6, -14.0, 0.75),
        (18.8, -13.0, 0.9),
    ] {
        g.extend(townsfolk::mushroom_ops(cfg, v(x, y, hh - 0.1), v(0.05, -0.1, 1.0), sc, 0.9, 1.0));
    }
    g
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2061;
    let d = DIAM;
    let (_, h, _) = base_dims(d);
    let (lo, hi) = (v(-24.4, -24.4, h - 0.9), v(24.4, 24.4, h + 43.5));
    let mut f = Field::new(lo, hi, cfg.vox(cfg.pick(0.128, 0.13)));
    f.apply_ops(&{
        let mut all: Vec<Op> = stone_ops(cfg, h);
        all.extend(hoard_ops(cfg, h, seed));
        all
    });
    let body = Arc::new(Hide::new(
        cfg,
        &BODY.iter().copied().map(|(x, y, z, r)| [x, y, z + h, r, r, r * 0.97]).collect::<Vec<_>>(),
        back_hint(h),
        cfg.choose(20, 15) as f64,
        true,
    ));
    let mut w = f.like();
    let n = body.body.c.len();
    let edges = linspace(0.0, n as f64, 17).map(|x| x as usize).collect::<Vec<_>>();
    w.apply_ops(&edges.windows(2).map(|e| add(Part(body.clone(), e[0], (e[1] + 1).min(n)), 0.0)).collect::<Vec<_>>());
    let (c, rr) = (v(0.9, -9.6, h + 34.0), rot(13.0, 0.0, 13.0));
    let (mass, det) = head_ops(cfg, c, rr);
    w.apply_ops(&{
        let mut all: Vec<Op> = mass;
        all.extend(leg_ops(cfg, -1.0, h));
        all.extend(leg_ops(cfg, 1.0, h));
        all
    });
    w.apply_ops(&{
        let mut all: Vec<Op> = mane_ops(cfg, &body);
        all.extend(spine_ops(cfg, &body));
        all.extend(det);
        all
    });
    f.merge(&w);
    f.map(|p, dist| dist.max(h - 0.6 - p[2]));
    f.map(|p, dist| dist.max((p[0].powi(2) + p[1].powi(2)).sqrt() - 23.8));
    f.fill_voids();
    let mut m = f.to_solid()?;
    if !cfg.draft {
        // merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.01);
    }
    let base = textured_base(d, Style::Earth, seed, cfg)?;
    let out = no_specks(&base.union(&m), 400)?;
    let parts = common::largest(out);
    figure(parts, &[("top", 37.0)])
}
