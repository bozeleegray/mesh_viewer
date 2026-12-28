//! Kelpie, Large, 50 mm base: the shape-shifting water-horse of Scottish folklore stepping out of a dark loch
//! onto the shingle, neck arched and head turned to its left, jaws open, the left foreleg raised. Its mane and tail are
//! wet water-weed. It wears the bridle of the tales (whoever takes a kelpie's bridle commands it) with the reins
//! torn, and its hooves point backwards, the mark by which a kelpie is known.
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
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::smoothstep;
use crate::geom::v;
use crate::kits::common;
use crate::kits::place;
use crate::kits::steed::Skin;
use crate::kits::steed::neighing_head;
use crate::kits::swept::tube;
use crate::kits::undead;
use crate::noise::Noise2;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::add;
use crate::sdf::smin;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
/// loch surface above the base top
const WATER: f64 = 2.3;
/// top of the shingle bank
const BANK: f64 = 3.0;
/// Root, knee or hock, fetlock and sole center of each leg, above the base top: whether it is a hind leg, and its side.
const LEGS: [(bool, f64, [[f64; 3]; 4]); 4] = [
    (false, 1.0, [[2.75, -5.6, 14.6], [2.9, -11.4, 13.7], [2.9, -11.9, 9.0], [2.9, -10.6, 6.9]]),
    (false, -1.0, [[-2.7, -4.8, 14.6], [-2.7, -6.0, 9.4], [-2.6, -6.2, 5.2], [-2.6, -6.7, BANK - 0.1]]),
    (true, 1.0, [[3.1, 6.0, 14.2], [2.9, 9.6, 8.6], [2.8, 7.8, 3.6], [2.8, 7.0, 1.4]]),
    (true, -1.0, [[-3.1, 7.2, 14.2], [-2.9, 13.2, 9.3], [-2.8, 12.4, 3.9], [-2.8, 11.7, 1.4]]),
];

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    head_top: f64,
}

/// Trunk, neck and muscles. W places a point given above the base top.
fn body(w: &dyn Fn(f64, f64, f64) -> V3) -> (Vec<Op>, Skin) {
    let (up, bk) = (v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.5));
    let trunk = Skin::new(&[
        (w(0.0, 12.8, 18.8), 2.5, 4.0, up),
        (w(0.0, 11.8, 18.8), 3.1, 4.5, up),
        (w(0.0, 9.4, 18.5), 4.1, 5.1, up),
        (w(0.0, 5.4, 18.2), 3.95, 4.7, up),
        (w(0.0, 1.2, 17.6), 4.2, 5.0, up),
        (w(0.0, -2.6, 17.8), 4.05, 5.6, up),
        (w(0.0, -5.6, 18.1), 3.5, 5.6, up),
        (w(0.0, -8.2, 18.0), 2.6, 4.4, up),
        (w(0.0, -9.8, 17.8), 1.4, 2.6, up),
    ]);
    let neck = Skin::new(&[
        (w(0.0, -3.6, 18.6), 2.6, 5.0, v(0.0, 0.5, 1.0)),
        (w(0.0, -6.4, 21.6), 2.35, 4.7, v(0.0, 0.8, 1.0)),
        (w(0.2, -8.6, 25.6), 1.95, 3.7, v(0.0, 1.0, 0.8)),
        (w(0.7, -10.2, 29.4), 1.6, 2.8, bk),
        (w(1.2, -11.8, 32.3), 1.45, 2.2, v(0.0, 0.8, 1.0)),
        (w(1.7, -13.4, 33.6), 1.3, 1.7, v(0.0, 0.4, 1.0)),
    ]);
    let e = |c: [f64; 3], r: [f64; 3], a: [f64; 3]| Ellipsoid(w(c[0], c[1], c[2]), V3(r), rot(a[0], a[1], a[2]));
    let mut ops = vec![add(trunk, 0.0), add(e([0.0, -4.0, 22.6], [1.3, 3.6, 1.7], [8.0, 0.0, 0.0]), 1.2), add(neck.clone(), 1.6)];
    for x in [-1.0, 1.0] {
        let strap =
            [w(x * 1.3 + 1.0, -13.0, 31.0), w(x * 1.75 + 0.5, -11.6, 27.4), w(x * 1.95, -10.6, 23.0), w(x * 1.7, -9.6, 18.4)];
        ops.extend([
            add(e([x * 2.7, -4.4, 19.2], [1.15, 2.1, 4.6], [24.0, 0.0, 0.0]), 0.9), // shoulder blade
            add(e([x * 3.0, -3.6, 15.7], [1.35, 2.6, 2.2], [20.0, 0.0, 0.0]), 0.7), // triceps
            add(e([x * 2.5, -7.2, 16.2], [1.4, 1.9, 2.5], [-20.0, 0.0, 0.0]), 0.7), // point of the shoulder
            add(e([x * 1.2, -9.4, 16.0], [1.2, 1.3, 2.3], [-8.0, 0.0, x * 10.0]), 0.4), // breast
            add(tube(&strap, 0.5, 0.75, 5), 0.6),                                   // neck strap
            add(e([x * 2.6, 9.0, 20.6], [1.5, 3.6, 2.4], [14.0, 0.0, 0.0]), 1.1),   // croup
            add(e([x * 3.35, 5.7, 21.2], [0.6, 1.1, 0.8], [0.0, 0.0, 0.0]), 1.1),   // point of the hip
            add(e([x * 3.0, 7.6, 16.4], [1.6, 2.6, 4.4], [-22.0, 0.0, 0.0]), 1.5),  // thigh
            add(e([x * 2.4, 11.4, 17.0], [1.6, 2.5, 3.6], [14.0, 0.0, 0.0]), 1.6),  // hamstring
            sub(e([x * 5.1, 4.3, 17.2], [0.9, 1.0, 2.6], [-20.0, 0.0, 0.0]), 1.0),  // hollow of the flank
        ]);
        for j in 0..6 {
            // ribs, faint, under a wet coat
            let y = -1.0 + j as f64 * 0.95;
            let rib = [w(x * 4.45, y - 0.3, 19.6), w(x * 4.75, y + 0.1, 17.4), w(x * 4.35, y + 0.6, 15.0)];
            ops.push(sub(tube(&rib, 0.2, 0.16, 5), 0.35));
        }
    }
    // croup furrow
    ops.push(sub(tube(&[w(0.0, 14.6, 21.4), w(0.0, 9.0, 24.2), w(0.0, 5.0, 23.3)], 0.42, 0.3, 5), 0.6));
    (ops, neck)
}

/// Leg through P = root, knee or hock, fetlock, sole centre. The hoof's toe points backwards.
fn leg(p: &[V3], r: (f64, f64), hind: bool) -> Vec<Op> {
    let (a, k, f, h) = (p[0], p[1], p[2], p[3]);
    let m = |d: V3| place::frame(d, UP);
    let (d1, d2, d3) = ((k - a).unit(), (f - k).unit(), (h - f).unit());
    let side = v(1.0, 0.0, 0.0);
    let front = side.cross(d2).unit();
    let front = if front[1] < 0.2 { front } else { -front };
    let toe = d3.cross(side);
    let toe = (if toe[1] > 0.0 || d3[1] > 0.7 { toe } else { -toe }).unit();
    let hh = M3([toe.cross(d3).unit(), toe, d3]);
    let mut ops = vec![add(Cone(a, k, r.0, r.1), 0.8)];
    if hind {
        // gaskin
        // hock
        // hamstring tendon
        ops.push(add(Ellipsoid(a + d1 * 1.8 + front * 0.1, v(1.2, 1.7, 3.0), m(d1)), 0.7));
        ops.push(add(Ellipsoid(k - front * 0.35 - d2 * 0.3, v(0.8, 1.05, 1.15), m(d2)), 0.3));
        ops.push(add(Tube::new(&[k - front * 0.75 - d2 * 0.5, k - front * 0.5 - d1 * 3.4], &[0.5, 0.6], false), 0.4));
    } else {
        // forearm
        // knee
        ops.push(add(Ellipsoid(a + d1 * 1.9, v(1.25, 1.45, 2.7), m(d1)), 0.7));
        ops.push(add(Ellipsoid(k + front * 0.12, v(0.92, 0.95, 1.1), m((d1 + d2).unit())), 0.25));
    }
    // tendon
    // coronet
    ops.push(add(Cone(k, f, 0.74, 0.62), 0.3));
    ops.push(add(Tube::new(&[k + d2 * 0.9 - front * 0.5, f - d2 * 0.3 - front * 0.45], &[0.42, 0.42], false), 0.15));
    ops.push(add(Ellipsoid(f - front * 0.12, v(0.82, 0.9, 0.85), m(d2)), 0.25));
    ops.push(add(Cone(f, h - d3 * 1.3, 0.66, 0.74), 0.25));
    ops.push(add(Ellipsoid(h - d3 * 1.3, v(0.98, 1.05, 0.32), hh), 0.12));
    ops.push(add(Cone(h - d3 * 1.2, h + d3 * 0.5 + toe * 0.35, 0.88, 1.24), 0.08));
    ops.push(sub(Cuboid(h + d3 * 2.0, v(3.0, 3.0, 2.0), 0.0, hh), 0.08));
    ops
}

fn head_frame(w: &dyn Fn(f64, f64, f64) -> V3) -> (V3, M3) {
    let poll = w(1.75, -13.6, 33.4);
    let (yaw, pitch) = (24.0_f64.to_radians(), (-44.0_f64).to_radians());
    let fy = v(yaw.sin() * pitch.cos(), -yaw.cos() * pitch.cos(), pitch.sin());
    let lx = fy.cross(v(0.0, 0.0, 1.0)).unit();
    let lx = if lx[0] > 0.0 { lx } else { -lx };
    let uz = lx.cross(fy);
    (poll, M3([lx, fy, if uz[2] > 0.0 { uz } else { -uz }]))
}

/// A strand of length L from p, setting out along d and falling under gravity over the skin: it is lifted out to
/// `lie` mm above the hide, held to it while within `cling` mm, and hangs free beyond. wave = (amplitude, phase).
fn drape(skin: &Field, p: V3, d: V3, l: f64, wave: (f64, f64), lie: f64, cling: f64, step: f64, fall: f64) -> Vec<V3> {
    let (mut p, mut d) = (p, d.unit());
    let (mut out, e) = (vec![p], 0.15);
    let n = ((l / step) as usize).max(3);
    for i in 0..n {
        d = (d + v(0.0, 0.0, -fall)).unit();
        let side = if d[2].abs() < 0.9 { d.cross(v(0.0, 0.0, 1.0)) } else { v(0.0, 1.0, 0.0) };
        let dd = (d + side * wave.0 * (wave.1 + 2.0 * i as f64 * step).sin()).unit();
        p = p + dd * step;
        let vv = skin.sample(p);
        if vv < cling {
            let g = slope(skin, p, e);
            let g = g / (g.len() + 1e-06);
            p = p + g * (lie - vv) * (if vv < lie { 1.0 } else { 0.5 });
            d = (d - g * d.dot(g).min(0.0)).unit();
        }
        out.push(p);
    }
    out
}

/// Differences of the skin's distance over 2 e along each axis.
fn slope(skin: &Field, p: V3, e: f64) -> V3 {
    V3(M3::ID.0.map(|a| skin.sample(p + a * e) - skin.sample(p - a * e)))
}

/// Lay a tube along Q, optionally with pondweed leaves down both edges and a drop at the end.
fn strand(cfg: &Cfg, f: &mut Field, skin: &Field, q: &[V3], r0: f64, r1: f64, k: f64, drip: bool, leaves: f64) {
    let t = linspace(0.0, 1.0, q.len()).collect::<Vec<_>>();
    f.add(Tube::new(q, &t.iter().copied().map(|w| r0 + (r1 - r0) * w + 0.1 * (PI * w).sin()).collect::<Vec<_>>(), true), k);
    if drip {
        f.add(Ellipsoid(q[q.len() - 1] - v(0.0, 0.0, 0.25), v(r1 + 0.14, r1 + 0.14, r1 + 0.42), M3::ID), 0.12);
    }
    if leaves != 0.0 {
        // narrow blades lying flat on the hide, alternating down the strand
        let mut side = 1.0;
        for i in (4..q.len() - 1).step_by(5) {
            let d = (q[i + 1] - q[i - 1]).unit();
            let g = slope(skin, q[i], 0.2);
            let g = if g.len() > 0.001 { g.unit() } else { v(1.0, 0.0, 0.0) };
            side = -side;
            let a = (d + g.cross(d).unit() * side * 0.55).unit();
            let o = g.cross(a).unit();
            f.add(Ellipsoid(q[i] + a * leaves * 0.85, v(0.55, cfg.pick(0.34, 0.52), leaves), M3([o, a.cross(o), a])), 0.12);
        }
    }
}

/// Mane, forelock, strands over the back, fetlock feathering and tail.
fn weed(
    cfg: &Cfg,
    f: &mut Field,
    skin: &Field,
    neck: &Skin,
    tt: &dyn Fn(f64, f64, f64) -> V3,
    w: &dyn Fn(f64, f64, f64) -> V3,
    rng: &mut Rng,
) {
    let (r0, r1) = (cfg.pick(0.5, 0.58), cfg.pick(0.31, 0.5));
    for j in 0..15 {
        // mane: locks of three strands down both sides of the crest
        let t = 0.2 + 0.79 * j as f64 / 14.0;
        let (u, d) = neck.sides(t);
        let along = u.cross(d);
        for sx in [1.0, -1.0] {
            if sx < 0.0 && j % 3 == 2 {
                continue;
            }
            let root = neck.on(t, sx * 0.12, -0.1);
            let l = (if sx > 0.0 { 8.6 } else { 6.8 }) + 2.2 * (PI * t).sin() + rng.uniform(-1.2, 1.4);
            let (ph, amp) = (rng.uniform(0.0, 6.28), rng.uniform(0.3, 0.6));
            let hi = 0.12 + 0.3 * (j % 2) as f64; // alternate locks lie over their neighbours
            for m in 0..3 {
                let qq = drape(
                    skin,
                    root + along * (m as f64 - 1.0) * 0.42,
                    u * sx + d * 0.35 - along * 0.25,
                    l * [1.0, 0.8, 1.12][m],
                    (amp, ph + 0.9 * m as f64),
                    hi + 0.14 * f64::from(m == 1),
                    1.1,
                    0.4,
                    0.3,
                );
                strand(cfg, f, skin, &qq, r0, r1, 0.07, m == 2, if m == 2 && j % 4 == 1 { 1.1 } else { 0.0 });
            }
        }
    }
    for (j, x) in [-0.75, -0.3, 0.2, 0.7].into_iter().enumerate() {
        // forelock
        let qq = drape(
            skin,
            tt(x * 0.5, -0.1, 1.5),
            tt(x * 1.6, 4.0, 0.0) - tt(0.0, 0.0, 0.0),
            [4.6, 6.0, 5.2, 4.2][j],
            (0.25, 1.7 * j as f64),
            0.18,
            1.1,
            0.4,
            0.12,
        );
        strand(cfg, f, skin, &qq, r0 * 0.95, r1, 0.14, false, 0.0);
    }
    for (y, x, l, a) in [(-0.6, 1.0, 8.5, 0.2), (0.6, -1.0, 8.5, 0.1), (3.6, 1.0, 9.5, 0.5), (9.0, -1.0, 8.6, 0.2)] {
        let c = skin.surface_point(w(0.0, y, 19.0), v(0.0, 0.0, 1.0), 9.0).expect("no back under the pondweed"); // pondweed trailing over the back
        for m in 0..2 {
            let qq = drape(
                skin,
                c + v(-x * 0.8, m as f64 * 0.6, -0.1),
                v(x, a + 0.25 * m as f64, 0.0),
                l * [1.0, 0.7][m],
                (0.16, y + 2.0 * m as f64),
                0.18,
                1.1,
                0.4,
                0.3,
            );
            strand(cfg, f, skin, &qq, r0 * 0.85, r1, 0.14, true, if m == 0 { 1.1 } else { 0.0 });
        }
    }
    for (hind, sx, leg) in LEGS {
        // wet feathering behind and beside the fetlocks
        let [fl, ho] = [leg[2], leg[3]].map(|q| w(q[0], q[1], q[2]));
        let ax = (ho - fl).unit();
        let fr = ax.cross(v(1.0, 0.0, 0.0)).unit(); // the foot is turned round, so its feathering is in front
        let turn = if hind || sx != 1.0 { fr[1] > 0.0 } else { fr[1] > 0.0 && fr[2] < 0.0 };
        let fr = if turn { -fr } else { fr };
        for j in 0..9 {
            let b = (-100.0 + 25.0 * j as f64).to_radians();
            let o = fr * b.cos() + v(1.0, 0.0, 0.0) * b.sin();
            let lock = [fl + o * 0.5 - ax * 0.8, fl + o * 0.92 + ax * 0.1, fl + o * 0.98 + ax * (0.85 + 0.35 * (j % 2) as f64)];
            f.add(tube(&lock, 0.42, r1, 5), 0.12);
        }
    }
    // tail: a core with weed ropes round it, falling into the loch and fanning out on the water
    let core = undead::spline(
        &[
            w(0.0, 12.8, 20.8),
            w(0.1, 15.2, 21.6),
            w(0.7, 17.4, 20.0),
            w(1.9, 18.4, 15.8),
            w(2.6, 18.2, 10.6),
            w(2.0, 18.6, 6.0),
            w(1.6, 19.0, WATER),
        ],
        6,
    );
    let n = core.len();
    f.add(
        Tube::new(
            &core,
            &common::arange(0.0, n as f64, 1.0)
                .map(|q| interp(q / n as f64, &[0.0, 0.35, 0.8, 1.0], &[1.05, 0.9, 1.1, 0.9]))
                .collect::<Vec<_>>(),
            true,
        ),
        0.4,
    );
    for j in 0..15 {
        let a0 = 2.0 * PI * j as f64 / 15.0;
        let (ph, amp) = (rng.uniform(0.0, 6.28), rng.uniform(0.25, 0.6));
        let mut qq: Vec<V3> = Vec::new();
        for i in 2..n - 3 {
            let q = i as f64 / n as f64;
            let (u, vv, _) = frame(core[(i + 1).min(n - 1)] - core[i - 1], v(1.0, 0.0, 0.0));
            let (a, r) =
                (a0 + 1.5 * q + amp * (ph + 6.0 * q).sin(), 0.5 + 1.9 * q.powf(1.5) + 0.35 * (2.0 * ph + 7.0 * q).sin() * q);
            qq.push(core[i] + (u * a.cos() * 1.35 + vv * a.sin() * 0.8) * r);
        }
        let e = qq[qq.len() - 1];
        if j % 4 == 3 {
            // some locks end above the water, dripping
            strand(cfg, f, skin, &undead::spline(&qq[..qq.len() - 2 - j % 3], 2), r0, r1, 0.16, true, 0.0);
            continue;
        }
        let th = e[1].atan2(e[0]);
        let sg = if e[0] < core[core.len() - 1][0] { 1.0 } else { -1.0 };
        let reach = rng.uniform(0.22, 0.62);
        for q in [0.25, 0.5, 0.75, 1.0] {
            // the rest fan out on the loch, curling with the ripples
            let r = (e[0].hypot(e[1]) + 0.4).min(20.4) * (1.0 - 0.12 * q * (j % 3) as f64) + 0.55 * (ph + 5.5 * q).sin();
            qq.push(v(r * (th + sg * q * reach).cos(), r * (th + sg * q * reach).sin(), w(0.0, 0.0, WATER + 0.15)[2]));
        }
        strand(cfg, f, skin, &undead::spline(&qq, 3), r0 * 1.05, r1 * 1.1, 0.16, false, 0.0);
    }
}

/// Headstall, browband, noseband, rosettes and bit rings; the reins are torn.
fn bridle(cfg: &Cfg, f: &mut Field, skin: &Field, neck: &Skin, t: &dyn Fn(f64, f64, f64) -> V3, hr: M3) {
    let r = cfg.pick(0.31, 0.5);
    let lay = |f: &mut Field, rays: &[(V3, V3)]| {
        let pp = rays.iter().filter_map(|&(o, d)| skin.surface_point(o, d, 3.4)).collect::<Vec<_>>();
        f.add(Tube::new(&pp, &vec![r; pp.len()], true), 0.06);
    };
    for (y, z, a) in [(4.7, 0.1, 180.0), (0.95, 0.0, 112.0)] {
        // noseband, browband
        lay(
            f,
            &linspace(-a, a, 33)
                .map(|q| q.to_radians())
                .map(|b| (t(0.0, y, z), hr * v(b.sin(), 0.0, b.cos())))
                .collect::<Vec<_>>(),
        );
    }
    for x in [-1.0, 1.0] {
        lay(
            f,
            &linspace(0.95, 4.7, 12).zip(linspace(-0.45, -0.2, 12)).map(|(y, z)| (t(0.0, y, z), hr.0[0] * x)).collect::<Vec<_>>(),
        );
        for (y, z) in [(0.95, -0.4), (4.7, -0.2)] {
            let p = skin.surface_point(t(0.0, y, z), hr.0[0] * x, 3.4).expect("no hide under the rosette");
            f.add(Ellipsoid(p, v(0.62, 0.62, 0.42), place::frame(hr.0[0], UP)), 0.05);
        }
        let c = t(x * 0.95, 4.9, -1.25); // bit ring
        let an = linspace(0.0, 2.0 * PI, 15).collect::<Vec<_>>();
        f.add(
            Tube::new(
                &an.iter().copied().map(|q| c + (hr.0[1] * q.cos() + hr.0[2] * q.sin()) * 0.85).collect::<Vec<_>>(),
                &vec![r; 15],
                false,
            ),
            0.05,
        );
        let qq = if x > 0.0 {
            // this rein still lies along the neck and is torn off at the shoulder
            let (a, b) = (c - hr.0[2] * 0.8, neck.on(0.3, x * 1.75, 0.4));
            let mut q0 = vec![];
            for q in linspace(0.0, 1.0, 14) {
                let mut p = a + (b - a) * q - v(0.0, 0.0, 2.6 * (PI * q).sin());
                let vv = skin.sample(p);
                if vv < 0.45 {
                    let g = slope(skin, p, 0.2);
                    p = p + g.unit() * (0.45 - vv);
                }
                q0.push(p);
            }
            let mut all = undead::spline(&q0, 2);
            let (end, before) = (q0[q0.len() - 1], q0[q0.len() - 2]);
            all.extend_from_slice(&drape(skin, end, end - before, 5.0, (0.2, 0.0), 0.4, 1.1, 0.4, 0.3)[1..]);
            all
        } else {
            drape(skin, c - hr.0[2] * 0.8, v(0.0, 0.0, -1.0), 6.0, (0.3, 1.0), 0.2, 1.1, 0.4, 0.3)
        };
        f.add(Tube::new(&qq, &vec![r * 1.12; qq.len()], true), 0.08);
    }
}

/// Heights of closely packed, water-rounded stones.
fn pebbles(cell: f64, seed: u64, relief: f64) -> impl Fn(f64, f64) -> f64 {
    let g = common::arange(-26.0, 26.0 + cell, cell).collect::<Vec<_>>();
    let mut rng = Rng::new(seed);
    let mut c = Vec::new();
    for &x in &g {
        for &y in &g {
            let jx = rng.uniform(-0.42, 0.42);
            let jy = rng.uniform(-0.42, 0.42);
            c.push(v(x + jx * cell, y + jy * cell, 0.0));
        }
    }
    let lift = rng.uniforms(-0.18, 0.22, c.len());
    let sites = common::Sites::new(c, cell);
    move |x, y| {
        let [(i, d0), (_, d1)] = sites.nearest(v(x, y, 0.0), 8.0 * cell);
        let e = ((d1.powi(2) - d0.powi(2)) / (1.5 * cell.powi(2))).clamp(0.0, 1.0);
        let dome = (1.0 - (1.0 - e).powf(2.4)).sqrt();
        (dome - 0.75) * relief + lift[i] * (3.0 * e).min(1.0)
    }
}

/// Height of bank and loch, z(x, y).
fn ground(h: f64, seed: u64) -> impl Fn(f64, f64) -> f64 {
    let (n1, n2, n3) = (Noise2::new(5.5, seed), Noise2::new(1.5, seed + 1), Noise2::new(3.0, seed + 2));
    let mut src = LEGS.iter().filter(|l| l.0).map(|l| (l.2[2][0], l.2[2][1], 1.0)).collect::<Vec<_>>();
    src.extend([(1.5, 18.6, 1.0), (-2.7, 14.0, 0.0)]);
    let peb = pebbles(1.9, seed + 4, 0.75);
    move |x, y| {
        let r = (x.powi(2) + y.powi(2)).sqrt();
        let e = y + 1.5 * n1.at(x, y) - 0.012 * x.powi(2);
        let b = BANK + 0.25 * n1.at(x + 9.0, y) - 3.0 * smoothstep(-6.5, 6.0, e) + 0.7 * smoothstep(-9.0, -20.0, y);
        let dry = smoothstep(WATER - 0.2, WATER + 0.25, b);
        let peb = peb(x, y);
        let mut wat = WATER + 0.16 * n3.at(x, y) + 0.1 * (1.3 * y + 1.4 * n1.at(x, y) + 0.2 * x).sin() + 0.05 * n2.at(x, y);
        for &(x0, y0, w) in &src {
            // rings spreading from the legs and the tail
            let d = (x - x0).hypot(y - y0);
            wat += w * 0.26 * (2.0 * PI * d / 1.55).sin() * (-d / 5.0).exp() * smoothstep(0.6, 1.4, d);
        }
        wat += 0.32 * (-((b - WATER + 0.03) / 0.13).powi(2)).exp() * (0.75 + 0.4 * n2.at(x, y)); // the lip of water on the shingle
        let top = if dry > 0.0 { wat.max((b + peb) * dry + wat * (1.0 - dry)) } else { wat };
        let rim = ((r - 20.6) / (23.3 - 20.6)).clamp(0.0, 1.0);
        h + top * (1.0 - 0.92 * rim.powf(2.4)).clamp(0.0, 1.0).sqrt()
    }
}

fn props(cfg: &Cfg, h: f64, z: &dyn Fn(f64, f64) -> f64, rng: &mut Rng) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let at = |x: f64, y: f64, dz: f64| v(x, y, z(x, y) + dz);
    // Pictish stone
    let c = at(-12.6, -10.6, 3.6);
    let m = rot(-7.0, 5.0, 24.0);
    let (w0, hh, th) = (2.7, 4.9, 1.05);
    let nz = Noise3::new(1.3, 77);
    let g = cfg.pick(0.15, 0.21);
    let stone = move |pt: V3| {
        let q = m.inv(pt - c);
        let (x, y, u) = (q[0], q[1], q[2]);
        let wide = w0 - 0.05 * (u + hh) + 0.25 * (0.7 * u + 1.0).sin();
        let edge = (x.abs() - wide).max(u - hh + 0.16 * (x + 0.6).powi(2));
        let d = edge.max(y.abs() - th) + 0.22 * (1.0 + edge.min(y.abs() - th) / 0.35).clamp(0.0, 1.0);
        let d = d.max(-hh - 1.0 - u) + 0.1 * nz.at(pt);
        let seg = |x0: f64, v0: f64, x1: f64, v1: f64| {
            let (dx, dv) = (x1 - x0, v1 - v0);
            let t = (((x - x0) * dx + (u - v0) * dv) / (dx * dx + dv * dv)).clamp(0.0, 1.0);
            (x - x0 - t * dx).hypot(u - v0 - t * dv)
        };
        let mut ln: f64 = 9.0;
        let cv = u - 2.9;
        let (ro, ri) = (x.hypot(cv + 1.1), x.hypot(cv + 2.3)); // crescent
        ln = ln.min(if ri > 1.75 { (ro - 1.8).abs() } else { 9.0 });
        ln = ln.min(if ro < 1.8 { (ri - 1.75).abs() } else { 9.0 });
        for sx in [-1.0, 1.0] {
            // V-rod
            ln = ln.min(seg(0.0, 0.1, sx * 1.7, 3.2));
        }
        ln = ln.min(((x + 1.0).hypot(u + 1.6) - 0.7).abs()); // mirror and its handle
        ln = ln.min(seg(-1.0, -2.3, -1.0, -3.3));
        ln = ln.min(seg(0.4, -1.1, 1.7, -1.1)); // comb
        for x0 in [0.4, 1.05, 1.7] {
            ln = ln.min(seg(x0, -1.1, x0, -2.9));
        }
        let cut = (1.0 - (ln - g) / 0.16).clamp(0.0, 1.0) * f64::from(y < 0.0) * ((-0.4 - edge) / 0.2).clamp(0.0, 1.0);
        (d + 0.3 * cut) * 0.8
    };
    ops.push(add(Func(stone, c - V3::splat(7.0), c + V3::splat(7.0)), 0.2));
    for (x, y, r) in [(-14.9, -9.0, 1.0), (-10.6, -12.4, 0.8), (-12.8, -13.2, 1.1), (-9.6, -10.2, 0.6)] {
        // packing stones
        ops.push(add(Ellipsoid(at(x, y, 0.1), v(r * 1.2, r, r * 0.8), rot(10.0, -8.0, 40.0 * r)), 0.15));
    }
    // larger stones on the bank and at the waterline
    for (x, y, r) in [
        (6.4, -18.6, 1.3),
        (-4.8, -18.2, 1.0),
        (17.0, -7.6, 1.6),
        (18.6, -4.6, 1.0),
        (-19.3, -3.4, 1.4),
        (8.6, -4.6, 0.9),
        (2.4, -20.0, 0.8),
        (-8.0, -4.0, 0.8),
    ] {
        ops.push(add(
            Ellipsoid(
                at(x, y, 0.0),
                v(r * 1.25, r, r * 0.75),
                rot(rng.uniform(-12.0, 12.0), rng.uniform(-12.0, 12.0), rng.uniform(0.0, 180.0)),
            ),
            0.15,
        ));
    }
    // bulrushes
    for (x, y, l, a) in [(-16.4, 1.6, 13.0, 0.3_f64), (-18.4, 4.0, 10.6, 0.9), (-14.6, 4.8, 11.6, -0.6), (-16.8, 7.6, 9.0, 1.5)] {
        let b = at(x, y, -0.6);
        let t = b + v(-0.9 * a.cos(), 0.9 * a.sin(), l);
        ops.push(add(tube(&[b, (b + t) / 2.0 + v(0.35, 0.0, 0.0), t], cfg.pick(0.48, 0.6), cfg.pick(0.4, 0.55), 5), 0.25));
        let d = (t - b).unit();
        ops.push(add(Cone(t - d * 3.6, t - d * 1.3, 0.88, 0.84), 0.06));
    }
    for j in 0..9 {
        // leaf blades, bent over at the tips
        let a = 2.4 * j as f64;
        let b = at(-16.6 + 2.3 * a.cos(), 4.6 + 3.2 * a.sin(), -0.5);
        let mut o = v(a.cos(), a.sin(), 0.0) * rng.uniform(0.6, 1.0);
        if {
            let q = b + o * 2.0;
            q[0].hypot(q[1])
        } > 21.8
        {
            o = -o * 0.5;
        }
        let l = rng.uniform(5.0, 9.0);
        let blade =
            [b, b + o * 0.35 + v(0.0, 0.0, l * 0.55), b + o * 1.1 + v(0.0, 0.0, l * 0.95), b + o * 1.7 + v(0.0, 0.0, l * 1.2)];
        let q = undead::spline(&blade, 5);
        let (r0, r1) = (0.46, cfg.r_feature(0.32).max(cfg.pick(0.32, 0.5)));
        let rs = linspace(0.0, 1.0, q.len()).map(|t| r0 + (r1 - r0) * t + 0.1 * (PI * t).sin()).collect::<Vec<_>>();
        ops.push(add(Tube::new(&q, &rs, true), 0.2));
    }
    // lily pads, one in flower
    for (x, y, r, a) in
        [(13.2, 9.6, 2.5, 0.4), (17.6, 5.6, 2.1, 2.0), (16.6, 11.6, 1.7, 3.6), (-9.0, 15.8, 2.2, 5.0), (-12.8, 12.8, 1.8, 1.0)]
    {
        let p = v(x, y, h + WATER + 0.25);
        let pad = move |pt: V3| {
            let (u, vv, w) = (pt[0] - p[0], pt[1] - p[1], pt[2] - p[2]);
            let q = u.hypot(vv);
            let ph = vv.atan2(u) - a;
            let ph = (modulo(ph + PI, 2.0 * PI) - PI).abs();
            let top = 0.16 + 0.3 * ((q - r * 0.72) / (r * 0.28)).clamp(0.0, 1.0).powi(2)
                - 0.14
                    * (1.0 - (modulo(ph * 4.5 / PI, 1.0) - 0.5).abs() * q * 0.7 / 0.16).clamp(0.0, 1.0)
                    * f64::from(q < r * 0.8);
            let notch = (0.24 - ph) * q;
            (q - r).max(w - top).max((-0.7 - w).max(notch)) * 0.8
        };
        ops.push(add(Func(pad, p - V3::splat(r) - V3::splat(0.8), p + V3::splat(r) + V3::splat(0.8)), 0.05));
    }
    let p = v(14.6, 12.9, h + WATER + 0.5);
    ops.push(add(Sphere(p + v(0.0, 0.0, 0.35), 0.6), 0.1));
    for (ring, (n, tilt, l)) in
        cfg.choose([(8, 32.0_f64, 1.25), (6, 62.0, 1.1)], [(6, 30.0, 1.35), (3, 66.0, 1.1)]).into_iter().enumerate()
    {
        for j in 0..n {
            let (a, b) = (2.0 * PI * (j as f64 + 0.5 * ring as f64) / n as f64, tilt.to_radians());
            let d = v(a.cos() * b.cos(), a.sin() * b.cos(), b.sin());
            ops.push(add(
                Ellipsoid(p + d * l * 0.85, v(cfg.pick(0.46, 0.62), cfg.pick(0.33, 0.56), l * 0.9), place::frame(d, UP)),
                0.06,
            ));
        }
    }
    // a rider's boot, lost on the shingle
    let q = at(11.4, -13.6, 1.05);
    let bb = rot(0.0, 0.0, 38.0) * rot(-6.0, -9.0, 0.0);
    let pp = |a: f64, b: f64, cc: f64| q + bb * v(a, b, cc);
    ops.push(add(Cone(pp(0.0, 1.2, 0.2), pp(0.0, 1.3, 4.6), 1.0, 1.3), 0.1));
    ops.push(add(Ellipsoid(pp(0.0, 0.0, 0.15), v(0.95, 1.7, 0.95), bb), 0.4));
    ops.push(add(Ellipsoid(pp(0.0, -1.6, -0.1), v(1.02, 1.5, 0.75), bb), 0.4));
    ops.push(sub(Cuboid(pp(0.0, 1.2, 6.7), v(3.0, 3.0, 1.3), 0.0, bb), 0.05));
    ops.push(sub(Cone(pp(0.0, 1.3, cfg.pick(2.8, 4.7)), pp(0.0, 1.3, 6.0), 0.55, cfg.pick(0.8, 0.62)), 0.06));
    ops.push(add(Ellipsoid(pp(0.0, -0.35, -0.75), v(1.18, 2.8, 0.38), bb), 0.04));
    ops.push(add(Cuboid(pp(0.0, 1.35, -1.2), v(0.95, 0.75, 0.6), 0.15, bb), 0.05));
    for j in 0..3 {
        // creases at the ankle
        let z = 0.5 * j as f64;
        ops.push(sub(tube(&[pp(-1.2, 0.3, 1.3 + z), pp(0.0, -0.15, 0.95 + z), pp(1.2, 0.3, 1.3 + z)], 0.12, 0.12, 5), 0.12));
    }
    let an = linspace(0.0, 2.0 * PI, 17).collect::<Vec<_>>();
    ops.push(add(
        Tube::new(
            &an.iter().copied().map(|t| pp(1.3 * t.cos(), 1.3 + 1.3 * t.sin(), 4.9)).collect::<Vec<_>>(),
            &vec![cfg.r_feature(0.3); 17],
            false,
        ),
        0.06,
    )); // turned-down top
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1802;
    let mut st = State::default();
    let d = DIAM;
    let (_, hh, r_top) = base_dims(d);
    let h = cfg.vox(cfg.pick(0.125, 0.128));
    let mut rng = Rng::new(seed);
    let w = move |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 40.0), h);
    let (mut ops, neck) = body(&w);
    for (hind, _, q) in LEGS {
        ops.extend(leg(&q.map(|q| w(q[0], q[1], q[2])), if hind { (1.9, 1.0) } else { (1.5, 0.95) }, hind));
    }
    let (poll, hr) = head_frame(&w);
    let head = Local { c: poll, r: hr, s: 1.3 };
    let t = move |x: f64, y: f64, z: f64| head.p(v(x, y, z));
    ops.extend(neighing_head(cfg, &head));
    f.apply_ops(&ops);
    st.head_top = t(0.0, 0.5, 1.5)[2] - hh;
    // the bare hide: weed and straps are laid on this, not on each other
    let skin = f.clone();
    bridle(cfg, &mut f, &skin, &neck, &t, hr);
    weed(cfg, &mut f, &skin, &neck, &t, &w, &mut rng);
    // bank, loch and props
    let z = ground(hh, seed);
    let (lo, step, ny) = (f.lo, f.h, f.n[1]);
    let at = |k: usize, i: usize| lo[k] + step * i as f64;
    let (xs, ys) = (f.n[0], ny);
    let zs = (0..xs * ys).map(|i| f64::from(z(at(0, i / ys), at(1, i % ys)) as f32)).collect::<Vec<_>>();
    f.apply_ops(&props(cfg, hh, &z, &mut rng));
    f.map(|p, dist| {
        let node = |k: usize| ((p[k] - lo[k]) / step).round() as usize;
        let zk = zs[node(0) * ny + node(1)];
        smin(dist, (p[2] - zk) * 0.8, 0.22).max((hh - 0.6) - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.25))
    });
    f.map(|_, dist| if dist == 0.0 { 0.0001 } else { dist });
    // fill the specks of air sealed in between strands and hide
    f.fill_voids();
    let m = common::largest(f.to_solid()?);
    let base = textured_base(d, Style::Rocky, seed, cfg)?;
    figure(base.union(&m), &[("head_top", st.head_top)])
}
