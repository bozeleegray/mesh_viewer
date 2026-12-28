//! Moon Priestess (#1767), Medium NPC, 25 mm base: she has lifted the moonwell's water out of its pool, and it stays in the
//! shape of a crescent between her raised hands. The fish that lived in it had other plans for the night. The frog in her
//! silver bowl watches it go by.
use crate::bases::base_dims;
use crate::geom::{basis, interp as pick_at, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::common::arange;
use crate::kits::folk::*;
use crate::kits::foliage::Leaf;
use crate::kits::person::open_hand;
use crate::kits::pose::{surface_ring, Joints, Pose, Sides};
use crate::kits::{bandit, elf};
use crate::noise::Noise2;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Op, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const S: f64 = 0.93;
/// Middle of the pool, radius of the water, middle radius of the rim.
const POOL: (f64, f64) = (0.0, -3.4);
const WATER: f64 = 6.2;
const RIM: f64 = 7.05;
/// Where the rising water leaves the pool.
const SPRING: (f64, f64) = (3.3, -6.6);
/// Center and middle radius of the crescent, which stands upright and opens to the sky.
const MOON: V3 = v(0.0, -1.6, 37.4 + H);
const MOON_R: f64 = 5.2;

/// Point of the crescent's middle line, a in degrees from its lowest point toward her left.
fn moon(a: f64, r: f64) -> V3 {
    let (s, c) = a.to_radians().sin_cos();
    MOON + v(s, 0.0, -c) * r
}

/// Thickness of the crescent there.
fn moon_r(cfg: &Cfg, a: f64) -> f64 {
    (1.6 * (a.abs() / 142.0 * PI / 2.0).cos().max(0.0).powf(0.8)).max(cfg.pick(0.36, 0.52))
}

/// Middle of a palm under the crescent and the direction of its fingers.
fn palm(sx: f64) -> (V3, V3, V3) {
    let a = sx * 46.0;
    let up = (MOON - moon(a, 1.0)).unit();
    let fwd = v(up[2] * sx, -0.12, -up[0] * sx).unit();
    (moon(a, MOON_R + 1.62), fwd, up)
}

fn joints() -> Joints {
    let hand = |sx| {
        let (c, f, _) = palm(sx);
        c - f * 0.3
    };
    let mut p = Pose {
        scale: S,
        pelvis: at(0.25, 2.7, 14.4),
        pelvis_rot: v(0.0, 2.0, 0.0),
        chest_rot: v(-5.0, -3.0, 0.0),
        head_rot: v(-17.0, 0.0, 6.0),
        head_scale: 1.12,
        arm_mul: 1.08,
        span_mul: 0.86,
        hand: Sides(hand(-1.0), hand(1.0)),
        elbow_pole: Sides(v(-1.0, 0.1, -0.1), v(1.0, 0.1, -0.1)),
        ..Pose::default()
    };
    p.pelvis[2] += H + 28.2 - p.solve().crown[2];
    p.solve()
}

/// The robe: held close to the body, its hem lying in a pool of its own round her feet.
fn robe(cfg: &Cfg) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let (n, m) = cfg.choose((9.0, 16.0), (7.0, 11.0));
    let deep = cfg.pick(1.0, 0.9);
    Gown {
        rows: vec![
            [-0.3, 6.3, 5.3, 0.0, 0.5],
            [0.5, 6.0, 5.0, 0.0, 0.5],
            [1.5, 4.7, 4.0, 0.0, 0.3],
            [4.0, 3.85, 3.3, 0.0, 0.0],
            [9.0, 3.3, 2.7, 0.1, -0.05],
            [12.6, 3.15, 2.5, 0.25, 0.05],
            [14.6, 2.95, 2.3, 0.25, 0.05],
            [17.2, 2.0, 1.65, 0.1, 0.0],
            [19.0, 2.35, 1.85, 0.0, 0.15],
            [20.6, 2.62, 1.9, 0.0, 0.3],
            [21.7, 2.6, 1.72, 0.0, 0.45],
        ],
        folds: move |a: f64, z: f64| {
            let amp = interp(z, &[(0.0, 0.5), (2.0, 0.42), (8.0, 0.25), (14.0, 0.1), (17.0, 0.05), (19.0, 0.0)]);
            deep * amp * ((n * a + 0.09 * z).sin() + 0.45 * (m * a - 0.16 * z + 1.3).sin())
        },
        frame: Local(at(0.0, 2.6, 0.0), M3::ID, 1.0),
    }
}

/// Neck, shoulders, arms and open hands.
fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = |x: f64, y: f64, z: f64| j.chest + j.rc * (v(x, y, z) * S);
    let mut o = vec![
        add(Ellipsoid(c(0.0, 0.1, 0.3), v(2.5, 1.75, 2.6) * S, j.rc), 0.3),
        add(Ellipsoid(c(0.0, 0.35, 2.15), v(3.4, 1.35, 1.0) * S, j.rc), 0.8),
        add(Cone(c(0.0, 0.35, 2.3), j.neck + j.rh * v(0.0, 0.1, 1.2), 1.0 * S, 0.84 * S), 0.6),
    ];
    for sx in [-1.0, 1.0] {
        // collarbones, and the muscle that lifts the arm
        o.push(add(Cone(c(sx * 0.45, -0.75, 2.75), c(sx * 2.7, -0.35, 2.95), 0.3, 0.34), 0.3));
        o.push(add(Cone(c(sx * 0.7, 0.75, 3.2), j.sh[sx] + UP * 0.35, 0.8 * S, 0.9 * S), 0.7));
        o.extend(bandit::arm_ops(j, sx, 0.74, false));
        let (h, f, p) = palm(sx);
        // the kit calls the hand "left" whose thumb lies at f x p: that is the right one
        o.extend(open_hand(cfg, h, f, p, 0.92, 0.2, 0.42, sx < 0.0));
        o.push(add(Cone(j.wrist[sx], h - f * 0.4, 0.46, 0.48), 0.25));
        // bracelet
        let (a, b) = (j.elbow[sx], j.wrist[sx]);
        o.push(add(hoop(mix(a, b, 0.7), b - a, cfg.pick(0.7, 0.75), cfg.pick(0.32, 0.42)), 0.06));
    }
    o
}

/// Elven head looking up, and her hair, falling behind her to the hips.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    // a narrow face with a small chin, smooth brow and soft cheeks
    let mut o = vec![
        add(l.ell([0.0, 0.3, 0.2], [1.75, 2.15, 2.1]), 0.3),
        add(l.ell([0.0, -0.72, -0.7], [1.36, 1.33, 1.6]), 0.6),
        add(l.sphere([0.0, -1.58, -2.02], 0.38), 0.45),
    ];
    for sx in [-1.0, 1.0] {
        o.push(add(l.sphere([sx * 0.88, -1.4, -0.72], 0.5), 0.4));
        // eyes closed, the lashes a line on the lower edge of the lid
        o.push(sub(l.ell([sx * 0.66, -2.2, 0.04], [0.5, 0.36, 0.3]), 0.25));
        o.push(add(l.ell_r([sx * 0.66, -1.72, 0.0], [0.45, 0.32, 0.3], rot(0.0, -sx * 6.0, 0.0)), 0.06));
        if !cfg.fdm {
            let lash: Vec<[f64; 3]> = linspace(-1.0, 1.0, 7).map(|t| [sx * (0.68 + 0.43 * t), -2.03 + 0.16 * t * t, -0.13 + 0.13 * t * t + 0.05 * t]).collect();
            o.push(sub(l.tube(&lash, &[0.08]), 0.03));
            let brow: Vec<[f64; 3]> = linspace(0.25, 1.2, 6).map(|x: f64| [sx * x, -2.0 + 0.27 * x * x, 0.47 + 0.2 * (PI * x / 1.35).sin()]).collect();
            o.push(add(l.tube(&brow, &[0.1, 0.12, 0.07]), 0.08));
        }
        o.push(add(l.sphere([sx * 0.19, -2.18, -0.68], 0.18), 0.1));
    }
    o.push(add(l.cone([0.0, -1.88, 0.3], [0.0, -2.34, -0.56], 0.18, 0.2), 0.16));
    o.push(add(l.sphere([0.0, -2.35, -0.6], 0.23), 0.1));
    let (up, low) = (l.ell([0.0, -1.89, -1.2], [0.44, 0.24, 0.15]), l.ell([0.0, -1.85, -1.46], [0.36, 0.26, 0.17]));
    o.push(add(up, 0.08));
    o.push(add(low, 0.08));
    if !cfg.fdm {
        o.push(sub(l.tube(&[[-0.48, -1.93, -1.28], [0.0, -2.14, -1.33], [0.48, -1.93, -1.28]], &[0.07]), 0.03));
    }
    let (_, ears) = elf::face_ops(cfg, j);
    // hair combed from the crown to all sides
    let teeth = cfg.pick(13.0, 8.0);
    let comb = move |a: f64| 0.6 * (teeth * a).sin() + 0.4 * (teeth * 1.7 * a + 1.0).sin();
    let amp = 0.1;
    let on_cap = move |p: V3| {
        let q = l.1.inv(p - l.0) / l.2;
        amp * smoothstep(0.2, 1.1, q[0].hypot(q[1] - 0.5)) * comb(q[0].atan2(q[1] - 0.5))
    };
    o.push(add(Displace(l.ell([0.0, 0.6, 0.55], [2.12, 2.3, 2.2]), on_cap, amp), 0.08));
    o.push(add(Displace(l.ell([0.0, 1.5, -0.9], [1.75, 1.35, 1.9]), on_cap, amp), 0.3));
    o.extend(ears);
    // long locks down the back
    let w = Local(V3([0.0; 3]), M3::ID, 1.0);
    let from = l.p(0.0, 2.0, -0.6);
    o.push(add(curve(&[from, from + v(0.0, 0.5, -3.0), at(0.1, 5.3, 18.0), at(0.2, 5.35, 14.5)], &[1.35, 1.0, 0.75, 0.45]), 0.4));
    for (i, x) in linspace(-1.0, 1.0, cfg.choose(6, 4)).enumerate() {
        let t = 0.35 * (i as f64 * 2.3).sin();
        let p = [
            l.p(x * 1.3, 1.9 - 0.4 * x.abs(), -0.4).0,
            (from + v(x * 1.75, 1.25 - 0.6 * x * x, -3.2)).0,
            at(x * 1.75 + t, 6.1 - 0.75 * x * x, 17.6).0,
            at(x * 1.35 - t, 5.9 - 0.5 * x * x, 14.6).0,
            at(x * 0.95 + t, 6.0, 12.6 - 0.9 * (i % 2) as f64).0,
        ];
        o.extend(lock(cfg, &w, &p, [1.0, 0.0, 0.0], 0.4, 3, (0.36, 0.3), 0.06));
    }
    o
}

/// The crescent of water, the stream that feeds it, the drops and the fish.
fn water(cfg: &Cfg, gown: &Gown<impl Fn(f64, f64) -> f64 + Send + Sync>) -> Vec<Op> {
    let line: Vec<f64> = linspace(-140.0, 140.0, 57).collect();
    let core: Vec<V3> = line.iter().map(|&a| moon(a, MOON_R)).collect();
    let rs: Vec<f64> = line.iter().map(|&a| moon_r(cfg, a)).collect();
    // currents wind round it
    let amp = cfg.pick(0.13, 0.12);
    let flow = move |p: V3| {
        let q = p - MOON;
        let (a, r) = (q[0].atan2(-q[2]), q[0].hypot(q[2]) - MOON_R);
        let fade = smoothstep(2.3, 1.5, a.abs());
        amp * fade * (3.0 * q[1].atan2(r) + 7.0 * a).sin()
    };
    let mut o = vec![add(Displace(Tube::new(&core, &rs, true), flow, amp), 0.08)];

    // the stream: out of the pool, round her hips and up past her right shoulder
    let mut p = vec![at(SPRING.0, SPRING.1, 0.0), at(5.0, -4.6, 3.2)];
    for (deg, z, out) in [(72.0, 8.2, 0.45), (125.0, 12.0, 0.3), (180.0, 15.0, 1.6), (232.0, 18.3, 1.0)] {
        p.push(gown.on(deg, z, out).0);
    }
    p.extend([at(-5.6, 3.9, 22.6), at(-7.2, 3.0, 28.0), at(-7.3, 1.3, 33.2), moon(-98.0, MOON_R + 0.1)]);
    let fine = spline(&p, 9);
    let n = fine.len();
    let main: Vec<f64> = (0..n).map(|i| 0.5 + 0.85 * (1.0 - i as f64 / 7.0).max(0.0).powi(2)).collect();
    o.push(add(Tube::new(&fine, &main, true), 0.15));
    for ph in cfg.choose(vec![0.0, 2.1, 4.2], vec![0.0, PI]) {
        // two strands twisted round it
        let q: Vec<V3> = (0..n)
            .map(|i| {
                let d = (fine[(i + 1).min(n - 1)] - fine[i.saturating_sub(1)]).unit();
                let m = basis(d, v(0.3, 0.9, 0.1));
                let (s, c) = (i as f64 * 0.36 + ph).sin_cos();
                fine[i] + (m.0[0] * s + m.0[1] * c) * 0.5
            })
            .collect();
        o.push(add(Tube::new(&q, &vec![cfg.pick(0.33, 0.5); n], true), 0.2));
    }
    // drops that it throws off
    for (i, side, r) in [(9, v(0.7, -0.7, 0.2), 0.5), (12, v(0.4, -1.0, 0.0), 0.42), (52, v(-0.8, -0.5, 0.0), 0.52), (58, v(-0.9, 0.5, 0.1), 0.42), (63, v(-0.8, -0.6, 0.0), 0.5), (70, v(-0.9, 0.3, 0.2), 0.55), (74, v(-0.5, -0.8, 0.2), 0.42)] {
        let i = i.min(n - 2);
        let e = side.perp((fine[i + 1] - fine[i]).unit());
        o.push(add(Sphere(fine[i] + e * 0.95, cfg.pick(r, 0.6)), 0.2));
    }
    // a crown of splashes where it leaves the pool
    let c = at(SPRING.0, SPRING.1, 0.2);
    for a in round(cfg.choose(9, 6), 0.3) {
        let d = v(a.cos(), a.sin(), 0.0);
        o.push(tongue(cfg, c + d * 1.2, d * 0.45, 0.95, cfg.pick(0.36, 0.5)));
    }
    o.push(add(hoop(c + UP * 0.15, UP, 1.2, 0.42), 0.15));
    // drops still hanging from the crescent
    for (a, len) in [(-15.0, 0.6), (5.0, 0.9), (21.0, 0.35)] {
        let q = moon(a, MOON_R + 1.35);
        o.push(add(Cone(q, q - UP * len, cfg.pick(0.42, 0.55), cfg.pick(0.32, 0.5)), 0.2));
        o.push(add(Sphere(q - UP * (len + 0.1), cfg.pick(0.46, 0.6)), 0.12));
    }
    o.extend(fish(cfg));
    o
}

/// The fish leaps across the opening of the moon, its tail still in the water.
fn fish(cfg: &Cfg) -> Vec<Op> {
    let q = |x: f64, z: f64| MOON + v(x, 0.0, z);
    let line = [q(-3.6, -2.4), q(-2.75, -0.6), q(-1.2, 0.85), q(0.7, 1.15), q(2.2, 0.35), q(2.95, -0.45)];
    let mut o = vec![add(curve(&line, &[0.55, 0.68, 1.15, 1.3, 1.02, 0.62]), 0.15)];
    // lips of a mouth wide open
    let d = v(0.7, 0.0, -0.72).unit();
    let m = q(3.05, -0.55);
    o.push(add(hoop(m, d, 0.5, cfg.pick(0.3, 0.36)), 0.08));
    o.push(sub(Cone(m - d * 0.4, m + d * 1.2, 0.3, 0.45), 0.05));
    // back fin and tail fin, flat, with rays
    let t = cfg.pick(0.32, 0.5);
    o.push(add(Clip(Ellipsoid(q(-0.6, 1.75), v(1.75, t, 1.5), rot(0.0, -12.0, 0.0)), Sphere(q(1.0, 0.6), 3.1), 0.2), 0.12));
    if !cfg.fdm {
        for (a, b) in [((-1.6, 1.6), (-2.3, 2.9)), ((-0.9, 2.1), (-1.4, 3.5)), ((-0.2, 2.35), (-0.45, 3.6)), ((0.45, 2.45), (0.4, 3.4))] {
            for y in [-0.36, 0.36] {
                o.push(sub(rod(q(a.0, a.1) + v(0.0, y, 0.0), q(b.0, b.1) + v(0.0, y, 0.0), 0.13), 0.04));
            }
        }
    }
    // point of its skin: along it, degrees up from the flank
    let (xs, zs, rs) = ([-2.75, -1.2, 0.7, 2.2], [-0.6, 0.85, 1.15, 0.35], [0.68, 1.15, 1.3, 1.02]);
    let skin = move |x: f64, deg: f64, sy: f64, out: f64| {
        let r = pick_at(x, &xs, &rs) + out;
        let (s, c) = deg.to_radians().sin_cos();
        q(x, pick_at(x, &xs, &zs) + 0.08 + r * s) + v(0.0, sy * r * c, 0.0)
    };
    for sy in [-1.0, 1.0] {
        // round eyes
        let e = skin(1.95, 22.0, sy, -0.18);
        o.push(add(Sphere(e, 0.56), 0.03));
        if !cfg.fdm {
            o.push(sub(Sphere(e + v(0.05, sy * 0.6, 0.0), 0.24), 0.03));
            // gill cover and scales
            let gill: Vec<V3> = [60.0, 25.0, -10.0, -45.0].iter().map(|&d: &f64| skin(1.0 - 0.3 * d.to_radians().cos(), d, sy, 0.02)).collect();
            o.push(sub(curve(&gill, &[0.13]), 0.05));
            for (i, x) in linspace(0.1, -1.9, 5).enumerate() {
                for d in [48.0, 16.0, -16.0] {
                    let d = d + 16.0 * (i % 2) as f64;
                    let p: Vec<V3> = [(-15.0, 0.22), (0.0, -0.05), (15.0, 0.22)].iter().map(|&(b, dx)| skin(x + dx, d + b, sy, 0.03)).collect();
                    o.push(sub(curve(&p, &[0.1]), 0.03));
                }
            }
        }
        let f = |x: f64, y: f64, z: f64| q(x, z) + v(0.0, sy * y, 0.0);
        o.push(add(curve(&[f(0.65, 0.95, 0.35), f(0.2, 1.75, -0.1), f(-0.35, 2.15, -0.35)], &[t, t * 1.3, t]), 0.15));
    }
    // the water closes behind the tail
    for (x, z, dx) in [(-4.15, -1.7, -0.1), (-2.9, -2.9, 0.75)] {
        o.push(tongue(cfg, q(x, z), v(dx, 0.0, 0.0), 1.7, cfg.pick(0.45, 0.55)));
    }
    o
}

/// Rim of the pool with its runes, water lilies, night flowers and the silver bowl.
fn shrine(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let polar = |a: f64, r: f64, z: f64| {
        let (s, c) = a.to_radians().sin_cos();
        at(POOL.0 + r * s, POOL.1 - r * c, z)
    };
    let n = 13;
    let w = cfg.pick(0.17, 0.24);
    let runes: [&[&[(f64, f64)]]; 5] = [
        &[&[(-0.5, -0.55), (-0.5, 0.55), (0.3, 0.2), (-0.5, -0.05)], &[(0.3, 0.2), (0.75, -0.55)]],
        &[&[(-0.55, 0.5), (0.0, -0.1), (0.55, 0.5)], &[(0.0, 0.55), (0.0, -0.55)]],
        &[&[(0.35, 0.6), (-0.2, 0.42), (-0.4, 0.0), (-0.2, -0.42), (0.35, -0.6)], &[(0.5, 0.0), (0.45, 0.02)]],
        &[&[(-0.6, -0.5), (-0.6, 0.5), (0.6, -0.5), (0.6, 0.5)]],
        &[&[(-0.6, 0.0), (0.0, 0.55), (0.6, 0.0), (0.0, -0.55), (-0.6, 0.0)]],
    ];
    for i in 0..n {
        let a = -180.0 + 360.0 * (i as f64 + 0.5) / n as f64;
        if a.abs() > 160.0 {
            continue; // under her robe
        }
        let k = i as f64;
        let m = rot(2.2 * (k * 2.1).sin(), 2.2 * (k * 1.3).cos(), a);
        let (c, e) = (polar(a, RIM, 0.35), v(1.55 + 0.05 * (k * 3.1).sin(), 1.0, 0.95 + 0.08 * (k * 1.9).sin()));
        o.push(add(Cuboid(c, e, 0.28, m), 0.0));
        for stroke in runes[i % 5] {
            let p: Vec<V3> = stroke.iter().map(|&(x, y)| c + m * v(x * 1.15, y * 0.85, e[2] + 0.02)).collect();
            o.push(sub(Tube::new(&p, &vec![w; p.len()], true), 0.03));
        }
    }
    // lily pads, one of them in flower
    for (x, y, r, turn) in [(-2.6, -6.4, 1.6, 0.5), (0.1, -7.5, 1.05, 2.4), (-4.4, -4.1, 1.0, 4.0)] {
        let c = at(x, y, 0.42);
        o.push(add(Disc(c - UP * 0.4, c + UP * 0.22, r, 0.12), 0.05));
        let d = v(f64::cos(turn), f64::sin(turn), 0.0);
        o.push(sub(Cone(c + d * 0.35 + UP * 0.3, c + d * (r + 0.4) + UP * 0.3, 0.12, 0.5), 0.05));
        if !cfg.fdm && r > 1.2 {
            for b in round(7, turn + 0.45) {
                o.push(sub(rod(c + UP * 0.3, c + v(b.cos(), b.sin(), 0.0) * (r - 0.3) + UP * 0.3, 0.1), 0.03));
            }
        }
    }
    blossom(cfg, &mut o, at(-2.7, -6.3, 0.6), UP, 0.85);
    // night flowers beside the pool
    let stalks = [
        (9.4, 2.4, 4.6, v(0.5, -0.5, 0.0), 1.2),
        (7.6, 5.4, 6.4, v(0.8, -0.2, 0.0), 1.3),
        (-8.9, 3.2, 5.2, v(-0.6, -0.5, 0.0), 1.25),
        (-6.9, 6.3, 3.6, v(-0.7, 0.4, 0.0), 1.1),
    ];
    for (x, y, h, lean, size) in stalks {
        let (a, top) = (at(x, y, 0.2), at(x, y, h) + lean);
        let r = cfg.r_haft(0.45);
        o.push(add(curve(&[a, a + UP * (h * 0.5) - lean * 0.2, top], &[r * 1.15, r, r]), 0.2));
        blossom(cfg, &mut o, top, (UP + lean * 0.7).unit(), size);
        for (k, b) in round(3, x).enumerate() {
            let d = v(b.cos(), b.sin(), 1.5);
            o.push(add(Leaf::new(a + UP * 0.1, d, UP, 2.1 + 0.3 * k as f64, 0.66, cfg.pick(0.4, 0.56), 0.6), 0.12));
        }
    }
    bowl(cfg, &mut o);
    o
}

/// Open flower with five pointed petals.
fn blossom(cfg: &Cfg, o: &mut Vec<Op>, c: V3, up: V3, s: f64) {
    let m = basis(up, v(0.2, -1.0, 0.1));
    o.push(add(Cone(c - up * (0.3 * s), c + up * (0.35 * s), 0.5 * s, 0.62 * s), 0.15));
    for a in round(5, 0.4) {
        let d = m.0[0] * a.cos() + m.0[1] * a.sin() + up * 0.75;
        o.push(add(Leaf::new(c + up * (0.05 * s), d, up, 1.75 * s, 0.68 * s, cfg.pick(0.4, 0.56), 0.45 * s), 0.1));
    }
    o.push(add(Sphere(c + up * (0.5 * s), cfg.r_feature(0.36 * s)), 0.08));
}

/// Silver bowl on the rim, and the frog that sits in it.
fn bowl(cfg: &Cfg, o: &mut Vec<Op>) {
    let c = at(-6.6, -6.7, 1.2);
    o.push(add(Cone(c - UP * 0.6, c + UP * 0.25, 1.05, 0.7), 0.1));
    o.push(add(Clip(Sphere(c + UP * 2.15, 2.1), Disc(c - UP * 0.5, c + UP * 2.05, 5.0, 0.05), 0.08), 0.12));
    o.push(add(hoop(c + UP * 1.95, UP, 2.02, cfg.pick(0.32, 0.42)), 0.05));
    o.push(sub(Ellipsoid(c + UP * 2.35, v(1.6, 1.6, 0.85), M3::ID), 0.05));
    // the frog looks up at the fish
    let l = Local(c + UP * 2.4, rot(-24.0, 0.0, 42.0), 0.92);
    o.push(add(l.ell_r([0.0, 0.25, 0.25], [1.2, 1.4, 1.05], rot(22.0, 0.0, 0.0)), 0.1));
    o.push(add(l.ell([0.0, -0.75, 1.0], [1.12, 1.0, 0.72]), 0.3));
    o.push(sub(curve(&[l.p(-1.12, -0.95, 1.05), l.p(-0.6, -1.65, 0.86), l.p(0.6, -1.65, 0.86), l.p(1.12, -0.95, 1.05)], &[cfg.pick(0.12, 0.18)]), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.68, -0.6, 1.68], 0.5), 0.1));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.78, -1.05, 1.83], 0.17), 0.02));
        }
        // thighs folded beside it, forefeet on the edge of the bowl
        o.push(add(l.ell_r([s * 1.05, 0.55, 0.0], [0.55, 1.0, 0.7], rot(20.0, 0.0, s * 20.0)), 0.12));
        o.push(add(l.tube(&[[s * 0.8, -0.6, 0.35], [s * 1.15, -1.1, -0.1], [s * 0.85, -1.75, -0.35]], &[cfg.r_haft(0.36)]), 0.12));
    }
}

/// What lies on the finished surface: circlet, straps, girdle, pendant and the embroidered hem.
fn dress(cfg: &Cfg, f: &mut Field, j: &Joints, gown: &Gown<impl Fn(f64, f64) -> f64 + Send + Sync>) -> Result<()> {
    let miss = "no surface here";
    // circlet with a crescent on the brow
    let up = j.rh * UP;
    let c = j.on_head(v(0.0, 0.1, 1.2));
    let line = surface_ring(f, c, j.rh * v(0.0, 0.16, 1.0).unit(), j.rh * v(0.0, -1.0, 0.0), 40, cfg.pick(-0.1, -0.05), 5.0, None);
    let r = cfg.pick(0.3, 0.42);
    for (i, a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        if (b - *a).len() < 1.2 {
            f.add(rod(*a, b, r), 0.04);
        }
    }
    let brow = f.surface_point(c, j.rh * v(0.0, -1.0, 0.16), 5.0).ok_or(miss)?;
    crescent(cfg, f, brow + up * 0.3, j.rh * v(1.0, 0.0, 0.0), up, cfg.pick(0.5, 0.62));

    let on_chest = |f: &Field, x: f64, z: f64| f.surface_point(at(x, 3.0, z), v(0.0, -1.0, 0.0), 4.0).ok_or(miss);
    // folds of the bodice, drawn to her left hip
    for k in 0..cfg.choose(5, 3) {
        let (t, w) = (k as f64, cfg.choose(1.0, 1.7));
        let p = gown.line(&[(-62.0 + 16.0 * t * w, 19.8 - 0.35 * t * w), (-25.0 + 14.0 * t * w, 18.3 - 0.3 * t * w), (38.0 + 9.0 * t * w, 16.6 - 0.05 * t * w)], 0.0);
        f.add(curve(&p, &[0.16, cfg.pick(0.28, 0.34), 0.2]), 0.22);
    }
    // edge of the bodice
    f.add(gown.band(-180.0, 180.0, 21.55, -0.05, cfg.pick(0.3, 0.42)), 0.08);
    // pendant on a chain
    let p = on_chest(f, 0.0, 21.2)?;
    for sx in [-1.0, 1.0] {
        let mut q = vec![p];
        for (x, z) in [(0.32, 21.75), (0.62, 22.3), (0.92, 22.9)] {
            q.push(on_chest(f, sx * x, z)?);
        }
        q.push(j.neck + j.rc * v(sx * 1.05, 0.0, 0.5));
        f.add(curve(&q, &[cfg.pick(0.3, 0.42)]), 0.06);
    }
    crescent(cfg, f, p - UP * 0.45 - v(0.0, 0.12, 0.0), v(1.0, 0.0, 0.0), UP, cfg.pick(0.62, 0.7));
    // girdle low on the hips, dipping in front, with a moon disc and two hanging ends
    let dip = |a: f64| 15.6 - 1.5 * (0.5 + 0.5 * a.to_radians().cos()).powi(2);
    for d in cfg.choose(vec![-0.32, 0.32], vec![0.0]) {
        let p: Vec<V3> = arange(-180.0, 181.0, 6.0).map(|a| gown.on(a, dip(a) + d, 0.08).0).collect();
        f.add(Tube::new(&p, &vec![cfg.pick(0.32, 0.5); p.len()], true), 0.06);
    }
    let (c, n) = gown.on(0.0, dip(0.0), 0.1);
    f.add(Disc(c - n * 0.6, c + n * 0.45, 0.95, 0.15), 0.06);
    if cfg.fdm {
        f.add(Sphere(c + n * 0.3, 0.55), 0.05);
    } else {
        f.sub(Sphere(c + n * 1.15 + v(0.22, 0.0, 0.25), 0.82), 0.03);
    }
    for (x, len) in [(-3.5, 7.4), (3.5, 5.9)] {
        let p: Vec<V3> = linspace(0.4, len, 8).map(|z| gown.on(x + x * 0.3 * z.sqrt(), dip(0.0) - z, 0.22).0).collect();
        f.add(curve(&p, &[cfg.pick(0.38, 0.55)]), 0.08);
        let e = p[p.len() - 1];
        f.add(Cone(e, e - UP * 0.95, 0.42, 0.62), 0.08);
    }
    // embroidery above the hem: moons between two lines
    if !cfg.fdm {
        for z in [3.1, 4.9] {
            let p: Vec<V3> = arange(-180.0, 181.0, 3.0).map(|a| gown.on(a, z, 0.02).0).collect();
            f.add(Tube::new(&p, &vec![0.2; p.len()], true), 0.1);
        }
        for a in arange(-170.0, 180.0, 20.0) {
            let (c, n) = gown.on(a, 4.0, 0.0);
            let side = UP.cross(n).unit();
            let p: Vec<V3> = linspace(-130.0, 130.0, 7).map(|t: f64| c + (side * t.to_radians().sin() - UP * t.to_radians().cos()) * 0.42).collect();
            f.add(Tube::new(&p, &[0.15, 0.2, 0.24, 0.26, 0.24, 0.2, 0.15], true), 0.05);
        }
    }
    Ok(())
}

/// Small crescent, open upward, on a surface.
fn crescent(cfg: &Cfg, f: &mut Field, c: V3, side: V3, up: V3, r: f64) {
    let p: Vec<V3> = linspace(-125.0, 125.0, 9).map(|t: f64| c + (side * t.to_radians().sin() - up * t.to_radians().cos()) * r).collect();
    let (a, b) = (cfg.pick(0.3, 0.42), cfg.pick(0.38, 0.5));
    f.add(curve(&p, &[a, b, a]), 0.05);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let moss = Noise2::new(1.0, 1767);
    let fine = cfg.pick(1.0, 0.6);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| {
        let r = (x - POOL.0).hypot(y - POOL.1);
        if r < WATER + 0.6 {
            // rings spread from the place where the water rises
            let q = (x - SPRING.0).hypot(y - SPRING.1);
            0.32 + 0.2 * (q * 2.0 * PI / 1.7).cos() * smoothstep(11.0, 3.0, q)
        } else {
            0.6 + 0.2 * moss.at(x * 0.45, y * 0.45) + 0.12 * fine * moss.at(x * 1.7 + 9.0, y * 1.7)
        }
    })];
    let (j, gown) = (joints(), robe(cfg));
    ops.extend(shrine(cfg));
    ops.extend(body(cfg, &j));
    ops.push(add(robe(cfg), 0.12));
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(at(sx * 1.0, 1.45, 20.3), v(1.05, 0.8, 1.0), M3::ID), 0.9));
    }
    ops.extend(head(cfg, &j));
    ops.extend(water(cfg, &gown));
    let mut f = field(cfg, &ops, 0.112);
    dress(cfg, &mut f, &j, &gown)?;
    Ok(finish(cfg, f, DIAM)?.into())
}
