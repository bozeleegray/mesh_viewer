//! Ball Player (#1820), human, Medium NPC, 25 mm base: he slides in low, throws up the hip and drives the ball at the stone
//! ring. Nobody has hit it for a long time: a bird has built its nest in it.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::arctic::hand;
use crate::kits::city::brows;
use crate::kits::folk::*;
use crate::kits::temple_folk::*;
use crate::sdf::{add, rod, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// Radius of the ball.
const BALL: f64 = 1.95;

// ---------------------------------------------------------------- frames

/// Trunk: the origin in the hips, z up the spine, which leans far over to his right; x > 0 his left, now the upper side.
fn trunk() -> Local {
    Local(at(1.0, 0.6, 6.0), basis(v(-0.68, -0.05, 0.73), v(0.0, 1.0, 0.0)), 1.0)
}
/// The head stays level and turns after the ball.
fn head_frame() -> Local {
    Local(at(-5.2, -0.1, 14.3), rot(0.0, 0.0, 32.0) * rot(-6.0, -16.0, 0.0), 0.93)
}
/// The ball, still on the yoke.
fn ball_at() -> V3 {
    trunk().p(3.35 + BALL - 0.4, -0.2, 0.3)
}
/// Bar of the hand stone.
fn bar() -> V3 {
    at(-8.2, -3.1, 2.9)
}
/// The ring in the wall: center and radius.
const RING: V3 = V3([3.9, 4.6, 13.6 + H]);
const RING_R: f64 = 1.95;
const WALL_Y: f64 = 6.7;

// ---------------------------------------------------------------- court

/// Paving that rises toward the wall, with the scuff mark of the slide.
fn court(cfg: &Cfg) -> Op {
    let stones = paving(cfg, 5.2, 1820);
    let (a, b) = ([-0.8, -2.2], [-9.0, 1.6]);
    let deep = cfg.pick(0.3, 0.36);
    ground(base_dims(DIAM).2, 2.6, move |x, y| {
        let slope = 1.5 * smoothstep(2.8, 6.6, y);
        // two grooves side by side, shallower where the slide began
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = f64::hypot(dx, dy);
        let t = ((x - a[0]) * dx + (y - a[1]) * dy) / (l * l);
        let u = ((x - a[0]) * dy - (y - a[1]) * dx) / l;
        let along = smoothstep(-0.05, 0.05, t) * (1.0 - smoothstep(0.55, 1.0, t));
        let groove = (-((u.abs() - 0.5) / 0.3).powi(2)).exp();
        let ridge = (-((u.abs() - 1.15) / 0.28).powi(2)).exp();
        stones(x, y) + slope + along * (0.45 * deep * ridge - deep * groove)
    })
}

/// Section of the court wall, broken at one end, with the ring.
fn wall(cfg: &Cfg) -> Vec<Op> {
    let (y0, y1) = (WALL_Y, 9.0);
    let high = 2.5;
    let mid = 0.5 * (y0 + y1);
    let half = 0.5 * (y1 - y0);
    // left end of each course (his side of the break), and where its joint lies
    let courses = [(-6.6, -1.0), (-6.4, 2.3), (-5.2, -0.8), (-3.6, 2.4), (-1.6, 1.2), (0.6, 3.6), (1.7, 4.0)];
    let right = 6.1;
    let mut o = Vec::new();
    for (i, (x0, joint)) in courses.into_iter().enumerate() {
        let z = PAVE + high * (i as f64 + 0.5) - 0.2;
        for (a, b) in [(x0, joint), (joint, right)] {
            let e = v(0.5 * (b - a) - 0.06, half, 0.5 * high - 0.05);
            let c = at(0.5 * (a + b), mid + 0.06 * (((3 * i) % 4) as f64 - 1.5), z);
            o.push(add(Cuboid(c, e, 0.22, M3::ID), 0.0));
        }
        // the core closes the joints behind the face
        o.push(add(Cuboid(at(0.5 * (x0 + right), mid + 0.05, z), v(0.5 * (right - x0) - 0.35, half - 0.35, 0.5 * high + 0.2), 0.1, M3::ID), 0.05));
    }
    // signs on the face
    for (x, i, what) in [(4.2, 0, Sign::Spiral), (0.75, 2, Sign::Number(3)), (4.6, 2, Sign::Star), (0.1, 3, Sign::Spiral), (-3.7, 1, Sign::Star), (-0.2, 4, Sign::Number(2))] {
        let y = WALL_Y + 0.06 * (((3 * i) % 4) as f64 - 1.5);
        o.extend(sign(cfg, &Local(at(x, y, PAVE + high * (i as f64 + 0.5) - 0.2), M3::ID, 0.82), what));
    }
    o.extend(ring(cfg));
    // rubble at the broken end
    for (i, (x, y, r)) in [(-7.7, 5.9, 1.1), (-5.6, 5.4, 0.8)].into_iter().enumerate() {
        o.push(add(boulder(at(x, y, PAVE + 1.1), v(r, 0.85 * r, 0.8 * r), rot(20.0, 15.0, 50.0 * i as f64), 1821 + i as u64), 0.05));
    }
    o
}

/// The ring stands out from the wall, its hole looks along the court; the nest in it.
fn ring(cfg: &Cfg) -> Vec<Op> {
    let c = RING;
    let th = cfg.pick(0.62, 0.7);
    // flat stone ring with a raised rim
    let stone = move |p: V3| {
        let q = p - c;
        let r = q[1].hypot(q[2]);
        let rim = 0.14 * smoothstep(0.35, 0.5, (r - RING_R).abs());
        smax((r - RING_R).abs() - 0.72, q[0].abs() - th - rim, 0.12) * 0.9
    };
    let e = v(1.1, 2.9, 2.9);
    let mut o = vec![
        add(Func(stone, c - e, c + e), 0.05),
        // tenon into the wall
        add(Cuboid(c + v(0.0, 0.5 * (WALL_Y + 0.4 - c[1]) + 0.9, 0.0), v(th + 0.1, 0.9, 1.15), 0.15, M3::ID), 0.1),
    ];
    if !cfg.fdm {
        for a in linspace(0.0, TAU, 13).take(12) {
            for s in [-1.0, 1.0] {
                o.push(sub(Sphere(c + v(s * (th + 0.12), RING_R * a.cos(), RING_R * a.sin()), 0.24), 0.04));
            }
        }
    }
    // nest: twigs wound in the lower half of the hole, three chicks that want the ball
    let n = c + v(0.0, 0.0, -0.62);
    o.push(add(Ellipsoid(n - UP * 0.25, v(1.25, 1.05, 0.62), M3::ID), 0.05));
    for (i, z) in cfg.choose(vec![-0.28, -0.02, 0.24], vec![-0.1, 0.25]).into_iter().enumerate() {
        let axis = UP + v(0.16 * (i as f64 - 1.0), 0.1 - 0.12 * i as f64, 0.0);
        o.push(add(hoop(n + UP * z, axis, 0.98 + 0.08 * i as f64, cfg.pick(0.27, 0.4)), 0.04));
    }
    if !cfg.fdm {
        for (a, l) in [(0.5, 0.75), (1.9, 0.6), (3.6, 0.7), (4.6, 0.65)] {
            let d = v(f64::cos(a), f64::sin(a), 0.25);
            o.push(add(rod(n + d * 0.7, n + d * (1.0 + l), 0.3), 0.05));
        }
    }
    for (x, y) in cfg.choose(vec![(0.45, 0.35), (-0.5, 0.2), (0.05, -0.45)], vec![(0.35, 0.0), (-0.45, 0.0)]) {
        let h = n + v(x, y, 0.62);
        let r = cfg.pick(0.4, 0.46);
        o.push(add(union![0.2; Sphere(h, r), Sphere(h - UP * 0.45, r)], 0.04));
        let b = h + v(0.15 * x, -0.35, 0.28);
        o.push(add(Cone(h, b + UP * 0.22, 0.27, cfg.pick(0.16, 0.3)), 0.05));
        if !cfg.fdm {
            o.push(add(Cone(h, b + v(0.0, -0.12, -0.12), 0.22, 0.16), 0.03)); // the beak is open
        }
    }
    o
}

/// Stone with a grip, on which he leans.
fn hand_stone(cfg: &Cfg) -> Vec<Op> {
    let c = bar();
    let m = rot(0.0, 0.0, 35.0);
    let l = Local(c, m, 1.0);
    let floor = PAVE + H - c[2];
    let mut o = vec![add(l.cuboid([0.0, 0.0, floor + 0.7], [1.6, 0.95, 0.85], 0.35), 0.05)];
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 1.35, 0.0, floor + 1.2], [s * 1.35, 0.0, 0.0], 0.5, 0.48), 0.1));
    }
    o.push(add(l.cone([-1.35, 0.0, 0.0], [1.35, 0.0, 0.0], 0.48, 0.48), 0.08));
    o.extend(sign(cfg, &Local(l.p(0.0, -0.95, floor + 0.75), m, 0.6), Sign::Spiral));
    o
}

/// Ball of raw rubber: strips wound on each other.
fn ball(cfg: &Cfg) -> Vec<Op> {
    let c = ball_at();
    let mut o = vec![add(Sphere(c, BALL), 0.12)];
    let r = cfg.pick(0.12, 0.2);
    for (axis, u) in [(v(0.3, 0.2, 1.0), 0.35), (v(0.3, 0.2, 1.0), -0.35), (v(1.0, -0.3, 0.3), 0.3), (v(1.0, -0.3, 0.3), -0.4), (v(0.2, 1.0, -0.4), 0.0)] {
        let a = axis.unit();
        o.push(sub(hoop(c + a * (u * BALL), a, BALL * f64::sqrt(1.0 - u * u), r), 0.05));
    }
    o
}

// ---------------------------------------------------------------- the player

/// Hip, knee, ankle: the right leg folded under him, on the knee pad; the left one stretched out ahead.
fn legs() -> [[V3; 3]; 2] {
    let t = trunk();
    let right = {
        let hip = t.p(-1.1, 0.0, -0.5);
        let knee = hip + (at(-0.7, -2.4, PAVE + 1.45) - hip).unit() * 4.3;
        [hip, knee, knee + (at(1.6, 1.6, PAVE + 0.75) - knee).unit() * 4.1]
    };
    let hip = t.p(1.1, 0.0, -0.5);
    let (k, a) = two_bone(hip, at(6.7, -3.9, PAVE + 1.15), 4.4, 4.2, v(0.2, -0.3, 1.0));
    [right, [hip, k, a]]
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let mut o = vec![
        add(union![0.9;
            t.ell([0.0, 0.0, 0.2], [1.95, 1.5, 1.5]),
            t.ell([0.0, 0.05, 2.7], [1.6, 1.2, 1.9]),
            t.ell([0.0, 0.05, 5.2], [2.2, 1.5, 2.1]),
            t.cone([-1.9, 0.1, 6.55], [1.9, 0.1, 6.55], 0.95, 0.95)], 0.2),
        add(Cone(t.p(0.0, 0.1, 6.9), l.p(0.0, 0.35, -1.2), 1.12, 1.02), 0.35),
        add(t.ell([0.9, -1.1, 5.6], [0.95, 0.55, 0.75]), 0.25),
        add(t.ell([-0.9, -1.1, 5.6], [0.95, 0.55, 0.75]), 0.25),
    ];
    // breastbone, arch of the ribs, belly
    let r = cfg.pick(0.16, 0.24);
    o.push(sub(t.tube(&[[0.0, -1.62, 6.2], [0.0, -1.5, 4.9], [0.0, -1.32, 3.6], [0.0, -1.25, 2.2]], &[r]), 0.12));
    for s in [-1.0, 1.0] {
        o.push(sub(t.tube(&[[0.1 * s, -1.5, 4.75], [0.85 * s, -1.38, 4.2], [1.5 * s, -0.75, 3.7]], &[r]), 0.12));
        if !cfg.fdm {
            for z in [2.6, 3.4] {
                o.push(sub(t.tube(&[[0.1 * s, -1.28, z], [0.75 * s, -1.12, z + 0.05]], &[0.12]), 0.1));
            }
        }
        o.push(sub(t.tube(&[[0.35 * s, 1.55, 6.0], [0.3 * s, 1.35, 3.6], [0.25 * s, 1.25, 2.4]], &[r]), 0.2));
    }
    // legs, the right sole turned up behind him
    let [right, left] = legs();
    o.extend(bare_leg(right, v(0.0, 0.3, 1.0), 1.0));
    o.extend(bare_leg(left, v(0.0, 0.2, -1.0), 1.0));
    let shin = (right[2] - right[1]).unit();
    o.extend(sandal(cfg, right[2], shin * 0.9 - UP * 0.12, shin * 0.45 + UP * -0.9, -1.0, 0.95));
    o.extend(sandal(cfg, left[2], v(0.85, -0.6, 0.3), v(-0.25, 0.1, 1.0), 1.0, 0.95));
    // knee pad: a stuffed roll tied behind
    let k = right[1];
    let bone = (right[0] - k).unit();
    let m = basis(mix(bone, -shin, 0.5), v(-0.2, -1.0, 0.0));
    o.push(add(Ellipsoid(k + v(-0.1, -0.35, -0.1), v(1.4, 1.15, 1.45), m), 0.08));
    for w in [-0.75, 0.75] {
        o.push(add(hoop(k + m.0[2] * w, m.0[2], 1.18, cfg.pick(0.32, 0.44)), 0.06));
    }
    // loincloth: it hangs plumb, blown back a little by the slide
    let hang = |x: f64, y: f64, w: f64, len: f64| {
        let a = t.p(x, y, -0.6);
        let d = (UP * -1.0 + v(-0.25, 0.0, 0.0)).unit();
        let n = v(0.0, -1.0, 0.0);
        let m = M3([n.cross(d), n, d]);
        let c = a + d * (0.5 * len);
        (Cuboid(c, v(w, cfg.pick(0.36, 0.5), 0.5 * len), 0.2, m), Cone(c + d * (0.42 * len) - m.0[0] * w, c + d * (0.42 * len) + m.0[0] * w, cfg.pick(0.44, 0.55), cfg.pick(0.44, 0.55)))
    };
    let front = hang(-0.2, -1.75, 0.95, 3.0);
    let back = hang(-0.3, 1.75, 1.0, 2.8);
    for (cloth, hem) in [front, back] {
        o.push(add(cloth, 0.12));
        o.push(add(hem, 0.06));
    }
    // sash under the yoke
    for z in cfg.choose(vec![1.75, 2.25], vec![1.95]) {
        o.push(add(Func(oval(t, z, 1.62, 1.28, cfg.pick(0.34, 0.48)), t.c - V3::splat(5.0), t.c + V3::splat(5.0)), 0.06));
    }
    o.extend(yoke(cfg, &t));
    o
}

/// Oval ring round the trunk at the height z, half width a, half depth b.
fn oval(t: Local, z: f64, a: f64, b: f64, r: f64) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
    move |p: V3| {
        let q = t.local(p);
        let l = q[0].hypot(q[1]);
        let edge = if l < 1e-6 { a.min(b) } else { l / (q[0] / a).hypot(q[1] / b) };
        ((l - edge) * 0.9).hypot(q[2] - z) - r
    }
}

/// The hip yoke: a thick padded horseshoe, open at the right, with carved sides.
fn yoke(cfg: &Cfg, t: &Local) -> Vec<Op> {
    let t = *t;
    let pad = move |p: V3| {
        let q = t.local(p);
        let l = q[0].hypot(q[1]);
        let edge = if l < 1e-6 { 2.0 } else { l / (q[0] / 2.45).hypot(q[1] / 2.0) };
        // a rounded box in section
        let (u, w) = (((l - edge) * 0.9).abs() - 0.45, (q[2] - 0.3).abs() - 0.7);
        u.max(0.0).hypot(w.max(0.0)) + u.max(w).min(0.0) - 0.42
    };
    let e = V3::splat(4.6);
    let mut o = vec![add(Func(pad, t.c - e, t.c + e), 0.06)];
    let surf = move |a: f64, z: f64| {
        let (s, c) = a.to_radians().sin_cos();
        let r = 1.0 / (s / 2.45).hypot(c / 2.0) + 0.45 / 0.9 + 0.45;
        (t.p(r * s, -r * c, z), t.r * v(s, -c, 0.0))
    };
    // cords along both edges
    for z in [-0.55, 1.15] {
        let p: Vec<V3> = linspace(-180.0, 180.0, 33).map(|a| surf(a, z).0).collect();
        o.push(if cfg.fdm { sub(curve(&p, &[0.2]), 0.05) } else { sub(curve(&p, &[0.13]), 0.04) });
    }
    for (a, what) in [(-48.0, Sign::Spiral), (0.0, Sign::Star), (48.0, Sign::Spiral), (150.0, Sign::Star), (-150.0, Sign::Star)] {
        let (q, n) = surf(a, 0.3);
        let y = -n;
        o.extend(sign(cfg, &Local(q, M3([y.cross(t.r.0[2]), y, t.r.0[2]]), 0.62), what));
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = Vec::new();
    // the right one props him up on the stone
    let sh = t.p(-2.5, 0.0, 6.5);
    let c = bar();
    let axis = rot(0.0, 0.0, 35.0).0[0];
    let out = (UP + (sh - c).unit() * 0.6).perp(axis);
    let (e, w) = two_bone(sh, c + out * 1.4, 4.1, 4.0, v(-0.7, 0.8, 0.1));
    o.extend(bare_arm(cfg, [sh, e, w], 1.0, 0.0));
    o.push(add(Cone(w, c + out * 0.9, 0.6, 0.56), 0.15));
    o.extend(grip(cfg, c, axis, out, 0.48, 1.0, 1.0));
    // the left one flies up for balance, the fingers spread
    let sh = t.p(2.5, 0.0, 6.5);
    let (e, w) = two_bone(sh, at(1.6, -4.0, 16.4), 4.1, 4.0, v(0.6, 0.6, 0.6));
    o.extend(bare_arm(cfg, [sh, e, w], 1.0, 0.0));
    let d = ((w - e).unit() + UP * 0.35).unit();
    let c = w + d * 1.2;
    o.push(add(Cone(w, c - d * 0.3, 0.58, 0.55), 0.2));
    o.extend(hand(cfg, c, d, v(0.5, -1.0, -0.3), 1.05, true, [(5.0, 1.0), (12.0, 1.0), (16.0, 0.95), (9.0, 1.0)], 0.0));
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Grit, (0.17, -0.12), (0.75, 0.6), 0.0);
    o.extend(brows(cfg, &l, [(0.42, 0.66), (0.42, 0.66)], 0.24));
    o.extend(ear_spools(cfg, &l, 2.15));
    // helmet: a cap of quilted cotton over a rolled band
    let cap = move |p: V3| {
        let q = l.local(p);
        let d = (v(q[0] / 2.3, (q[1] - 0.25) / 2.45, (q[2] - 0.65) / 2.25).len() - 1.0) * 2.25;
        let a = q[0].atan2(-q[1] + 0.25);
        let quilt = if q[2] > 1.2 { 0.1 * (4.0 * a).cos().abs().powi(8) } else { 0.0 };
        smax(d + quilt, 0.75 - q[2], 0.15) * 0.85 * l.s
    };
    let e = V3::splat(3.4);
    o.push(add(Func(cap, l.p(0.0, 0.2, 1.5) - e, l.p(0.0, 0.2, 1.5) + e), 0.06));
    let band: Vec<V3> = linspace(-PI, PI, 25).map(|a| l.p(2.25 * a.sin(), 0.22 - 2.4 * a.cos(), 1.0 + 0.12 * a.cos())).collect();
    o.push(add(curve(&band, &[cfg.pick(0.44, 0.52)]), 0.06));
    if !cfg.fdm {
        for (i, q) in band.windows(2).enumerate() {
            // the band is twisted
            let d = (q[1] - q[0]).unit();
            o.push(sub(hoop(mix(q[0], q[1], 0.5), d + UP * if i % 2 == 0 { 0.5 } else { 0.45 }, 0.46, 0.08), 0.04));
        }
    }
    // brow plate with a sign
    let plate = Local(l.p(0.0, -2.35, 1.7), l.r * rot(-14.0, 0.0, 0.0), l.s);
    o.push(add(plate.ell([0.0, 0.05, 0.0], [0.95, 0.45, 0.95]), 0.05));
    o.extend(sign(cfg, &Local(plate.p(0.0, -0.38, 0.0), plate.r, 0.5), Sign::Star));
    // plumes in a fan over the crown, swept back by the slide
    let n = cfg.choose(7, 5);
    let back = l.dir(0.0, 0.55, 0.0);
    for (i, u) in linspace(-1.0, 1.0, n).enumerate() {
        let (s, c) = (u * 62f64.to_radians()).sin_cos();
        let root = l.p(1.25 * s, 0.55, 1.75 + 0.95 * c);
        let dir = l.dir(s, 0.28, c);
        let len = 4.6 - 0.9 * u * u + 0.25 * (i % 2) as f64;
        o.extend(feather(cfg, root, dir, l.dir(0.0, -1.0, 0.15), len, cfg.pick(0.74, 0.95), back * 0.9));
    }
    // roll at the foot of the plumes
    let roll: Vec<V3> = linspace(-66.0, 66.0, 7).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); l.p(1.65 * s, 0.4, 1.6 + 1.4 * c) }).collect();
    o.push(add(curve(&roll, &[cfg.pick(0.5, 0.58)]), 0.1));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![court(cfg)];
    ops.extend(wall(cfg));
    ops.extend(hand_stone(cfg));
    ops.extend(body(cfg));
    ops.extend(ball(cfg));
    ops.extend(arms(cfg));
    ops.extend(head(cfg));
    let crown = head_frame().p(0.0, 1.1, 7.5)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
