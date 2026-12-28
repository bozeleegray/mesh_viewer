//! Net Mender (#1736), Medium NPC, 25 mm base: a half-elf on a crate, the torn net over his knees, its edge held taut with a
//! bare toe, the needle drawn up high. A gull behind him has found the end of his twine and is unwinding the ball.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::human::bare_foot_ops;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sea;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere, Tube};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const S: f64 = 0.97;
/// The crate he sits on and the one of the gull: middle of the bottom, half sizes, turn.
const SEAT: (V3, [f64; 3], f64) = (v(0.0, 4.0, H), [3.2, 2.6, 3.0], 0.0);
const PERCH: (V3, [f64; 3], f64) = (v(7.5, 4.0, H), [1.9, 1.8, 1.65], 24.0);
/// Middle of the ball of twine.
const BALL: V3 = v(8.9, -1.7, H + 1.3);
/// His right hand, on the needle, and the way the needle points.
const PULL: V3 = v(-5.6, -3.4, 21.0 + H);
const NEEDLE: V3 = v(0.22, -0.12, 0.97);
/// Angles (degrees from the front, toward his left) between which the net lies on the ground.
const SPREAD: (f64, f64) = (-116.0, 64.0);
/// The hole he has not come to yet: x, y, radius.
const HOLE: [f64; 3] = [3.6, -8.3, 1.5];

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 2.6, 7.6),
        pelvis_rot: v(6.0, 0.0, 0.0),
        chest_rot: v(16.0, 0.0, -4.0),
        head_rot: v(-22.0, 0.0, -16.0),
        head_scale: 1.12,
        span_mul: 0.98,
        hand: Sides(PULL, at(1.8, -4.3, 10.2)),
        elbow_pole: Sides(v(-1.0, 0.3, -0.6), v(1.0, 0.4, -0.4)),
        ankle: Sides(at(-4.0, -6.0, 1.45), at(4.7, -3.4, 1.45)),
        knee_pole: Sides(v(-0.4, -0.6, 1.0), v(0.6, -0.6, 1.0)),
        toe: Sides(v(-0.1, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Relief of a net (0 to 1) in a plane with coordinates in mm: diamond meshes with a knot at every crossing.
fn mesh(cfg: &Cfg) -> impl Fn(f64, f64) -> f64 + Send + Sync + Copy + 'static {
    let (pitch, r) = cfg.choose((1.75, 0.33), (2.7, 0.5));
    move |x: f64, y: f64| {
        let line = |t: f64| (t / pitch - (t / pitch).round()).abs() * pitch;
        let (a, b) = (line((x + y) * 0.707), line((x - y) * 0.707));
        let cord = |d: f64| (1.0 - (d / r).powi(2)).max(0.0).sqrt();
        cord(a).max(cord(b)).max(1.25 * cord(a.hypot(b) * 0.62))
    }
}

/// Slatted crate with corner posts.
fn crate_box(cfg: &Cfg, (c, e, turn): (V3, [f64; 3], f64)) -> Vec<Op> {
    let l = Local(c, rot(0.0, 0.0, turn), 1.0);
    let [x, y, z] = e;
    let gap = cfg.pick(0.13, 0.2);
    let slats = move |p: V3| {
        let q = l.r.inv(p - l.c);
        let d = v(q[0].abs() - x, q[1].abs() - y, (q[2] - z).abs() - z);
        // boards round the sides, and front to back on the lid
        let on_lid = d[2] > d[0].max(d[1]);
        let t = if on_lid { q[0] / (2.0 * x / 4.0) } else { q[2] / (2.0 * z / 3.0) };
        let step = if on_lid { x / 2.0 } else { 2.0 * z / 3.0 };
        let joint = (t - t.round()).abs() * step;
        let cut = (1.0 - joint / gap).clamp(0.0, 1.0) * 0.4;
        d[0].max(d[1]).max(d[2]).max(-3.0) * 0.8 + cut
    };
    let r = x.hypot(y) + 0.4;
    let mut o = vec![add(Func(slats, c - v(r, r, 0.3), c + v(r, r, 2.0 * z + 0.3)), 0.0)];
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            o.push(add(l.cuboid([sx * (x - 0.35), sy * (y - 0.35), z - 0.05], [0.55, 0.55, z - 0.05], 0.1), 0.03));
            if !cfg.fdm {
                for h in [0.33, 1.0, 1.67] {
                    o.push(add(l.sphere([sx * (x - 0.35), sy * (y + 0.2), h * z], 0.17), 0.03));
                }
            }
        }
    }
    o
}

/// Thick sweater in the frame of the chest, knitted in cables.
fn sweater(cfg: &Cfg, j: &Joints) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let deep = cfg.pick(0.11, 0.09);
    let (n, pitch) = cfg.choose((9.0, 1.9), (6.0, 2.6));
    Gown {
        rows: vec![
            [-4.0, 2.85, 2.35, 0.0, 0.0],
            [-2.6, 3.05, 2.5, 0.0, -0.05],
            [-0.5, 3.1, 2.45, 0.0, 0.0],
            [1.0, 3.2, 2.25, 0.0, 0.0],
            [2.1, 2.9, 1.85, 0.0, 0.1],
            [2.9, 1.8, 1.45, 0.0, 0.15],
            [3.4, 1.25, 1.15, 0.0, 0.15],
        ],
        folds: move |a: f64, z: f64| {
            let cable = deep * (n * a + 0.9 * (TAU * z / pitch).sin()).cos();
            let slack = 0.12 * smoothstep(1.0, -2.0, z) * (2.2 * z + 1.3 * a.cos()).sin();
            cable + slack
        },
        frame: Local(j.chest, j.rc, 1.0),
    }
}

fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, 1.0);
    let mut o = vec![
        add(Ellipsoid(at(0.0, 2.9, 7.1), v(3.0, 2.5, 1.45), M3::ID), 0.0),
        add(Ellipsoid(at(0.0, 2.4, 8.4), v(2.7, 2.15, 1.9), M3::ID), 0.6),
    ];
    for s in [-1.0, 1.0] {
        // trousers, rolled to the calf; bare below
        let (h, k, a) = (j.hip[s], j.knee[s], j.ankle[s]);
        let cut = mix(k, a, 0.46);
        let d = (a - k).unit();
        o.push(add(union![0.5; Cone(h, k, 1.6, 1.28), Sphere(k, 1.3), Cone(k, cut, 1.24, 1.16)], 0.5));
        o.push(add(hoop(cut - d * 0.15, d, 1.08, cfg.pick(0.4, 0.5)), 0.1));
        o.push(add(hoop(cut - d * 0.65, d + v(0.1 * s, 0.0, 0.1), 1.12, cfg.pick(0.32, 0.42)), 0.12));
        if !cfg.fdm {
            // creases behind the bent knee
            for t in [0.12, 0.26] {
                let q = mix(k, a, t);
                let m = basis(d, v(0.0, 1.0, 0.2));
                let line: Vec<V3> = linspace(-75.0, 75.0, 7).map(|g: f64| {
                    let (n, c) = g.to_radians().sin_cos();
                    q + (m.0[0] * n + m.0[1] * c) * 1.24 + d * (0.35 * n)
                }).collect();
                o.push(sub(curve(&line, &[0.05, 0.13, 0.05]), 0.1));
            }
        }
        o.push(add(union![0.3; Cone(cut, a + UP * 0.4, 0.92, 0.66), Ellipsoid(mix(k, a, 0.5) + v(0.0, 0.25, 0.0), v(0.98, 1.0, 1.7), basis(d, v(0.0, -1.0, 0.0)))], 0.08));
        let (foot, toes) = bare_foot_ops(cfg, a, j.toe[s], H + 0.3, S, -s);
        o.extend(foot);
        o.extend(toes);
    }
    let knit = sweater(cfg, j);
    let hems = [-3.9, -3.3].map(|z| knit.band(-180.0, 180.0, z, 0.08, cfg.pick(0.36, 0.48)));
    o.push(add(knit, 0.15));
    for b in hems {
        o.push(add(b, 0.06));
    }
    // rolled collar
    for (z, r) in [(3.05, 1.42), (3.6, 1.32)] {
        o.push(add(hoop(c.p(0.0, 0.12, z), c.dir(0.0, -0.12, 1.0), r, 0.52), 0.06));
    }
    for s in [-1.0, 1.0] {
        let (h, e, w) = (j.sh[s], j.elbow[s], j.wrist[s]);
        let (d1, d2) = ((e - h).unit(), (w - e).unit());
        let end = mix(e, w, 0.9);
        o.push(add(union![0.6; Sphere(h, 1.5), Cone(h, e, 1.45, 1.22), Cone(e, end, 1.22, 0.98)], 0.35));
        for t in [0.02, 0.16] {
            o.push(add(hoop(end - d2 * (4.0 * t), d2, 0.86 + 0.3 * t, cfg.pick(0.34, 0.46)), 0.07)); // ribbed cuff
        }
        // folds in the bend of the elbow
        let bend = (d2 - d1 * d1.dot(d2)).unit();
        for t in [-0.7, 0.0, 0.7] {
            let along = (d1 + d2).unit();
            let side = along.cross(bend);
            let q = e + bend * 0.85 + along * t;
            let line = [q - side * 1.0 - bend * 0.75, q + bend * 0.12, q + side * 1.0 - bend * 0.75];
            o.push(sub(curve(&line, &[0.08, cfg.pick(0.17, 0.2), 0.08]), 0.15));
        }
    }
    o
}

/// Neck and hands.
fn hands(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, S);
    let mut o = vec![add(Cone(c.p(0.0, 0.3, 2.4), j.neck + j.rh * v(0.0, 0.1, 1.4), 1.05 * S, 0.92 * S), 0.2)];
    // the right hand on the needle, the left on the mesh he is closing; both thumbs up
    for (s, a, r) in [(-1.0, NEEDLE.unit(), cfg.r_haft(0.45)), (1.0, twine_dir(j), cfg.pick(0.38, 0.5))] {
        let (h, w) = (j.hand[s], j.wrist[s]);
        let out = (w - h).perp(a).unit();
        o.extend(grip(cfg, h, a * s, out, r, 0.95, s));
        o.push(add(Cone(mix(w, h, -0.3), h + out * (r + 0.38), 0.6, 0.56), 0.22));
    }
    o
}

/// Lower end of the needle, where the twine leaves it.
fn heel() -> V3 {
    PULL - NEEDLE.unit() * 1.5
}

/// From his left hand up to the needle.
fn twine_dir(j: &Joints) -> V3 {
    (heel() - j.hand[1.0]).unit()
}

/// The netting needle, a flat blade with its tongue, and the twine drawn tight down to the net.
fn needle(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let a = NEEDLE.unit();
    let l = Local(PULL, basis(a, v(-0.35, -1.0, 0.0)), 1.0);
    let half = cfg.pick(0.34, 0.52);
    let blade = move |p: V3| {
        let q = l.r.inv(p - l.c);
        let w = interp(q[2], &[(0.7, 0.45), (1.4, 0.8), (3.4, 0.8), (4.9, 0.3)]);
        smax((q[0].abs() - w) * 0.9, (q[1].abs() - half).max(q[2] - 4.9).max(0.5 - q[2]), 0.12)
    };
    let (c, e) = (l.p(0.0, 0.0, 2.7), V3::splat(2.9));
    let mut o = vec![
        add(Cone(heel() - a * 0.1, PULL + a * 1.2, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.05),
        add(Func(blade, c - e, c + e), 0.12),
        add(l.sphere([0.0, 0.0, 4.8], cfg.pick(0.36, 0.52)), 0.1),
        // turns of twine on the blade
        add(l.ell([0.0, 0.0, 1.75], [cfg.pick(0.95, 1.05), half + 0.32, 0.62]), 0.05),
    ];
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            // the slot round the tongue
            o.push(sub(l.tube(&[[0.42, 0.42 * s, 2.7], [0.42, 0.42 * s, 3.7], [0.0, 0.42 * s, 4.1], [-0.42, 0.42 * s, 3.7], [-0.42, 0.42 * s, 2.7]], &[0.13]), 0.03));
            for z in [1.45, 1.75, 2.05] {
                o.push(sub(l.cone([-0.9, s * (half + 0.33), z - 0.05], [0.9, s * (half + 0.33), z + 0.05], 0.07, 0.07), 0.03));
            }
        }
    }
    let r = cfg.pick(0.32, 0.5);
    let hand = j.hand[1.0];
    o.push(add(Cone(heel(), hand - twine_dir(j) * 0.9, r, r), 0.06));
    o.push(add(Sphere(heel(), r + 0.2), 0.08));
    o
}

/// The net over his knees and down between his shins: a sheet along a line in the plane x = 0, sagging between the knees.
fn lap(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    // y and z of the line, half the width and half the thickness of the net there
    let rows = [
        [1.0, 9.6, 5.2, 0.55],
        [-1.2, 9.9, 5.9, 0.75],
        [-3.3, 9.75, 6.5, 0.75],
        [-4.9, 9.0, 6.2, 0.7],
        [-6.0, 6.9, 3.0, 0.6],
        [-6.8, 4.0, 2.5, 0.55],
        [-7.9, 1.6, 2.7, 0.55],
        [-9.0, 0.35, 3.0, 0.45],
    ];
    let line: Vec<V3> = spline(&rows.map(|r| v(0.0, r[0], r[1] + H)), 5);
    let n = line.len();
    let col = |k: usize| -> Vec<f64> {
        let table: Vec<(f64, f64)> = rows.iter().enumerate().map(|(i, r)| (i as f64, r[k])).collect();
        linspace(0.0, (rows.len() - 1) as f64, n).map(|x| interp(x, &table)).collect()
    };
    let (wide, thick) = (col(2), col(3));
    let mut run = vec![0.0];
    for i in 1..n {
        run.push(run[i - 1] + (line[i] - line[i - 1]).len());
    }
    let net = mesh(cfg);
    let lift = cfg.pick(0.32, 0.38);
    let sheet = move |p: V3| {
        // it hangs between the knees and over their outer sides
        let on_lap = smoothstep(-6.4, -4.4, p[1]);
        let x = p[0] - 0.5 * on_lap;
        let sag = if x.abs() < 5.0 { 1.0 - (x / 5.0).powi(2) } else { 0.8 * (x.abs() - 5.0).powi(2) };
        let fold = 0.3 * (1.9 * p[0] + 0.5).sin() * (1.0 - on_lap) + 0.16 * (1.6 * p[1] + 0.8 * p[0]).sin() * on_lap;
        let q = v(0.0, p[1] + fold * (1.0 - on_lap), p[2] + sag * on_lap + fold * on_lap);
        let (mut best, mut at_i, mut at_t) = (f64::MAX, 1, 0.0);
        for i in 1..line.len() {
            let (a, b) = (line[i - 1], line[i]);
            let d = b - a;
            let t = ((q - a).dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let e = (q - a - d * t).len();
            if e < best {
                (best, at_i, at_t) = (e, i, t);
            }
        }
        let of = |c: &[f64]| c[at_i - 1] + (c[at_i] - c[at_i - 1]) * at_t;
        let edge = p[0].abs() - of(&wide) - 0.25 * (2.3 * of(&run)).sin();
        smax(best - of(&thick) + 0.12 - lift * net(p[0], of(&run)), edge * 0.8, 0.35) * 0.72
    };
    let mut o = vec![add(Func(sheet, at(-7.2, -10.0, -0.3), at(7.7, 1.9, 11.3)), 0.05)];
    // the piece he has gathered in his left hand
    let h = j.hand[1.0];
    let foot = v(h[0] - 0.2, h[1] + 0.3, H + 8.6);
    o.push(add(Cone(foot, h - UP * 0.2, 1.15, cfg.pick(0.5, 0.62)), 0.5));
    let r = cfg.pick(0.31, 0.5);
    for (x, y) in [(-1.9, -0.4), (1.7, -0.7), (-0.7, 1.6), (0.9, 1.7)] {
        let e = foot + v(x, y, 0.15 - 0.12 * x * x);
        o.push(add(curve(&[h - UP * 0.4, mix(h, e, 0.5) - UP * 0.25, e], &[r]), 0.1));
    }
    o
}

/// Line of the net's edge on the ground at an angle in degrees: the rope that carries the corks.
fn head_rope(deg: f64) -> V3 {
    let (s, c) = deg.to_radians().sin_cos();
    // his right big toe has hooked it
    let r = 10.45 + 0.35 * (0.11 * deg).sin() - 0.35 * (-((deg + 21.0) / 9.0).powi(2)).exp();
    at(r * s, -r * c, 0.55)
}

/// Wet sand with the rest of the net, its rope and corks, and what the tide has left.
fn beach(cfg: &Cfg, rng: &mut Rng) -> Vec<Op> {
    let sand = Noise3::new(2.0, 1736);
    let net = mesh(cfg);
    let lift = cfg.pick(0.36, 0.42);
    let relief = move |x: f64, y: f64| {
        let p = v(x, y, 0.0);
        let bare = 0.32 + 0.13 * sand.at(p) + 0.07 * (2.6 * y + 0.7 * x + 1.5 * sand.at(p * 0.6)).sin();
        let (r, deg) = (x.hypot(y), x.atan2(-y).to_degrees());
        let side = smoothstep(SPREAD.0 - 3.0, SPREAD.0 + 2.0, deg) * smoothstep(SPREAD.1 + 3.0, SPREAD.1 - 2.0, deg);
        let rim = smoothstep(10.75, 10.3, r) * smoothstep(3.6, 4.6, r);
        let ragged = 0.22 * (5.0 * (y - HOLE[1]).atan2(x - HOLE[0])).sin();
        let torn = smoothstep(HOLE[2] - 0.2, HOLE[2] + 0.1, (x - HOLE[0]).hypot(y - HOLE[1]) + ragged);
        // it lies in soft waves
        let heave = 0.16 * (1..3).map(|k| (0.55 * f64::from(k) * x - 0.4 * y + f64::from(k)).sin()).sum::<f64>();
        bare + side * rim * torn * (lift * net(x + 0.25 * (0.8 * y).sin(), y + 0.25 * (0.7 * x).sin()) + 0.16 + heave)
    };
    let mut o = vec![ground(base_dims(DIAM).2, 1.6, relief)];
    let rope: Vec<V3> = linspace(SPREAD.0, SPREAD.1, 61).map(head_rope).collect();
    o.push(add(Tube::new(&rope, &[cfg.pick(0.38, 0.5); 61], true), 0.08));
    // corks threaded on it, clear of his foot
    for deg in [-108.0, -88.0, -67.0, -47.0, 6.0, 27.0, 48.0] {
        let (a, b, c) = (head_rope(deg - 3.0), head_rope(deg + 3.0), head_rope(deg));
        let d = (b - a).unit();
        let m = basis(d, UP);
        o.push(add(Disc(c + UP * 0.35 - d * 0.75, c + UP * 0.35 + d * 0.75, 0.92, 0.3), 0.05));
        if !cfg.fdm {
            for g in round(3, rng.uniform(0.0, 2.0)) {
                let out = m.0[0] * g.cos() + m.0[1] * g.sin();
                o.push(sub(Sphere(c + UP * 0.35 + out * 0.95 + d * rng.uniform(-0.4, 0.4), 0.14), 0.03));
            }
        }
    }
    // loose ends round the hole
    let r = cfg.pick(0.31, 0.5);
    for a in round(cfg.choose(6, 4), 0.5) {
        let d = v(a.cos(), a.sin(), 0.0);
        let q = at(HOLE[0], HOLE[1], 0.55) + d * (HOLE[2] + 0.35);
        let turn = v(-d[1], d[0], 0.0) * rng.uniform(-0.4, 0.4);
        o.push(add(curve(&[q, q - d * 0.5 + UP * 0.25 + turn * 0.4, q - d * 0.95 + turn], &[r]), 0.08));
    }
    // starfish at his right, behind; a scallop by the crate of the gull
    let c = at(-7.7, 5.6, 0.45);
    for a in round(5, 0.4) {
        let d = v(a.cos(), a.sin(), 0.0);
        o.push(add(curve(&[c + UP * 0.15, c + d * 1.1 + UP * 0.1, c + d * 1.95 - UP * 0.05], &[0.62, 0.52, cfg.pick(0.34, 0.5)]), 0.15));
    }
    let l = Local(at(1.8, 9.4, 0.5), rot(-16.0, 0.0, 20.0), 1.0);
    let ribs = cfg.pick(0.09, 0.0);
    let (c, e) = (l.c, V3::splat(1.9));
    let shell = move |p: V3| {
        let q = l.r.inv(p - l.c);
        let (r, a) = ((q[0]).hypot(q[1] + 1.1), q[0].atan2(q[1] + 1.1));
        let dome = q[2] - 0.55 * (1.0 - ((r - 0.9) / 1.6).powi(2)).max(0.0) - ribs * (14.0 * a).cos();
        smax(smax(dome, r - 2.2, 0.15), (a.abs() - 0.85) * r.max(0.3), 0.15).max(-0.7 - q[2]) * 0.8
    };
    o.push(add(Func(shell, c - e, c + e), 0.08));
    o
}

/// Cropped gray hair, the face lifted to the needle, the short pointed ears of a half-elf.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    // hair first: the face is cut into what comes down over the forehead
    let tuft = Noise3::new(0.42, 36);
    let rough = cfg.pick(0.16, 0.1);
    let crop = move |p: V3| {
        let q = l.r.inv(p - l.c) / l.s;
        let u = q - v(0.0, 0.3, 0.45);
        let cap = (u.zip(v(2.02, 2.28, 2.2), |a, r| a / r).len() - 1.0) * 2.05;
        // hairline: high in front with receding temples, down to the ears, low at the nape
        let line = interp(q[1], &[(-2.0, 1.35), (-1.2, 1.25), (-0.5, 0.35), (0.2, 0.15), (0.9, -0.6), (1.6, -1.35)]);
        let temple = 0.35 * smoothstep(0.5, 1.2, q[0].abs()) * smoothstep(-0.7, -1.4, q[1]);
        let stroke = (7.0 * q[0] + 1.6 * q[1]).sin() * 0.05;
        smax(cap + rough * tuft.at(q) + stroke, (line + temple - q[2]) * 0.8, 0.12) * 0.75 * l.s
    };
    let e = V3::splat(3.0 * l.s);
    let mut o = face(cfg, &l, Mouth::Purse, (-0.12, 0.14), (0.62, 0.34), 0.7);
    o.push(add(Func(crop, l.c - e, l.c + e), 0.05));
    for s in [-1.0, 1.0] {
        // tips of the ears
        o.push(add(l.cone([s * 1.98, 0.2, 0.25], [s * 2.5, 0.75, 1.35], 0.42, cfg.pick(0.27, 0.46)), 0.14));
        // thick brows, lifted
        let brow = [[s * 0.22, -2.1, 0.5], [s * 0.7, -2.15, 0.82], [s * 1.3, -1.72, 0.66]];
        o.push(add(l.tube(&brow, &[cfg.pick(0.2, 0.32), cfg.pick(0.24, 0.36), cfg.pick(0.16, 0.3)]), 0.08));
        if !cfg.fdm {
            // lines beside mouth and eye
            o.push(sub(l.tube(&[[s * 0.5, -2.05, -0.75], [s * 0.85, -1.85, -1.2], [s * 0.8, -1.7, -1.6]], &[0.08]), 0.05));
            for z in [-0.12, 0.08] {
                o.push(sub(l.cone([s * 1.22, -1.68, z], [s * 1.55, -1.35, 1.6 * z], 0.07, 0.05), 0.03));
            }
        }
    }
    o
}

/// The gull with the end of the twine in its bill, the ball it is unwinding, and the knife in the lid of the crate.
fn company(cfg: &Cfg) -> Vec<Op> {
    const YAW: f64 = 16.0;
    const BIG: f64 = 1.15;
    let foot = PERCH.0 + UP * (2.0 * PERCH.1[2]) + rot(0.0, 0.0, YAW) * v(0.0, 0.1, 0.0);
    let mut o = sea::gull(cfg, foot, YAW, BIG);
    let bill = foot + rot(0.0, 0.0, YAW) * (v(0.0, -2.25, 2.45) * BIG);
    let r = cfg.pick(0.32, 0.5);
    // up from the ball, through the bill, and a loose end
    let top = BALL + v(-0.2, 0.3, 1.15);
    o.push(add(curve(&[top, mix(top, bill, 0.5) + v(0.25, -0.35, -0.2), bill], &[r]), 0.06));
    let side = rot(0.0, 0.0, YAW) * v(-1.0, 0.0, 0.0);
    o.push(add(curve(&[bill, bill + side * 0.6 + UP * 0.05, bill + side * 0.95 - UP * 0.8, bill + side * 0.75 - UP * 1.6], &[r]), 0.06));
    // ball: turns of twine in three directions
    o.push(add(Sphere(BALL, 1.25), 0.05));
    let turns = cfg.choose(vec![-0.66, -0.22, 0.22, 0.66], vec![-0.45, 0.45]);
    for (a, n) in [(v(0.3, 0.2, 1.0), 1.0), (v(1.0, 0.3, 0.2), 0.9), (v(-0.2, 1.0, -0.3), 0.8)] {
        let a = a.unit();
        for &t in &turns {
            let t = t * n;
            o.push(add(hoop(BALL + a * t, a, (1.27_f64.powi(2) - t * t).sqrt(), cfg.pick(0.2, 0.32)), 0.03));
        }
    }
    // knife
    let p = SEAT.0 + v(-2.1, 1.75, 2.0 * SEAT.1[2]);
    let d = v(-0.22, 0.12, 1.0).unit();
    let m = basis(d, v(1.0, 0.4, 0.0));
    let flat = cfg.pick(0.32, 0.5);
    o.push(add(Cuboid(p + d * 0.7, v(flat, 0.62, 1.1), 0.08, m), 0.08));
    o.push(add(Cone(p + d * 1.7, p + d * 4.0, cfg.r_haft(0.52), cfg.r_haft(0.6)), 0.06));
    o.push(add(hoop(p + d * 1.8, d, 0.5, cfg.pick(0.3, 0.42)), 0.05));
    o.push(add(Sphere(p + d * 4.05, 0.68), 0.1));
    if !cfg.fdm {
        for z in [2.4, 2.9, 3.4] {
            o.push(sub(hoop(p + d * z, d, 0.6, 0.08), 0.03)); // whipping on the handle
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut rng = Rng::new(1736);
    let mut ops = beach(cfg, &mut rng);
    ops.extend(crate_box(cfg, SEAT));
    ops.extend(crate_box(cfg, PERCH));
    ops.extend(clothes(cfg, &j));
    ops.extend(lap(cfg, &j));
    ops.extend(hands(cfg, &j));
    ops.extend(needle(cfg, &j));
    ops.extend(head(cfg, &j));
    ops.extend(company(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.112), DIAM)?.into())
}
