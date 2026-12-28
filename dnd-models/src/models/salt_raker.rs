//! Salt Raker (#1738), Medium NPC, 25 mm base: barefoot in the brine of a salt pan, she draws the salt toward her, and
//! stops to look at the crab that is riding on her rake, one claw round the handle and the other raised at her.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::bandit;
use crate::kits::folk::*;
use crate::kits::human::bare_foot_ops;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const S: f64 = 0.93;
/// Middle of the rake's board and the place of her upper (left) hand.
const BOARD: V3 = v(-3.0, -7.5, 1.4 + H);
const UPPER: V3 = v(3.7, -2.7, 17.2 + H);
/// Angle on the skirt where its hem is knotted up (degrees, her left front).
const KNOT: f64 = 48.0;
/// Salt cones: x, y, radius, height.
const CONES: [[f64; 4]; 3] = [[6.6, -5.2, 3.1, 4.6], [8.5, 1.2, 2.3, 3.3], [-7.6, 1.6, 2.6, 3.8]];

/// Direction of the handle, upward.
fn haft() -> V3 {
    (UPPER - BOARD).unit()
}

/// Frame of the rake's head on the ground: x along the board, y the way it is pulled, z up.
fn rake_frame() -> Local {
    let a = haft();
    let y = v(a[0], a[1], 0.0).unit();
    Local(BOARD.with_z(H), M3([y.cross(UP), y, UP]), 1.0)
}

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(1.0, 2.9, 13.9),
        pelvis_rot: v(8.0, 0.0, -4.0),
        chest_rot: v(13.0, 0.0, 12.0),
        head_rot: v(-5.0, 3.0, -30.0),
        head_scale: 1.12,
        span_mul: 0.86,
        hand: Sides(mix(BOARD, UPPER, 0.8), UPPER),
        elbow_pole: Sides(v(-1.0, -0.1, -1.0), v(1.0, 0.6, -0.5)),
        ankle: Sides(at(-1.7, 0.8, 1.45), at(3.4, 5.2, 1.45)),
        knee_pole: Sides(v(-0.2, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        toe: Sides(v(-0.12, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Blouse, in the frame of the chest.
fn blouse(cfg: &Cfg, j: &Joints) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let deep = cfg.pick(0.11, 0.08);
    Gown {
        rows: vec![
            [-3.4, 2.2, 1.85, 0.0, 0.05],
            [-2.6, 2.1, 1.75, 0.0, 0.05],
            [-1.0, 2.5, 2.0, 0.0, 0.0],
            [0.6, 2.8, 2.05, 0.0, 0.0],
            [1.8, 2.8, 1.85, 0.0, 0.05],
            [2.5, 2.2, 1.45, 0.0, 0.1],
            [3.0, 1.4, 1.1, 0.0, 0.12],
        ],
        // gathers that rise from the sash
        folds: move |a: f64, z: f64| deep * smoothstep(1.2, -2.6, z) * (13.0 * a).sin(),
        frame: Local(j.chest, j.rc, 1.0),
    }
}

/// Skirt, in the frame of the pelvis; its hem is cut in `clothes`.
fn skirt(cfg: &Cfg, j: &Joints) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let (n, m) = cfg.choose((9.0, 14.0), (7.0, 11.0));
    let deep = cfg.pick(1.0, 0.85);
    Gown {
        rows: vec![
            [-5.4, 4.4, 4.3, 0.0, -0.45],
            [-4.0, 4.3, 4.15, 0.0, -0.4],
            [-2.0, 3.95, 3.6, 0.0, -0.2],
            [0.0, 3.4, 2.95, 0.0, 0.0],
            [1.6, 2.6, 2.2, 0.0, 0.05],
            [2.8, 2.1, 1.75, 0.0, 0.05],
            [3.4, 2.15, 1.75, 0.0, 0.05],
        ],
        folds: move |a: f64, z: f64| {
            let amp = interp(z, &[(-5.4, 0.4), (-2.5, 0.28), (0.0, 0.15), (2.0, 0.06), (3.0, 0.0)]);
            // the folds lean toward the knot
            let off = a - KNOT.to_radians();
            let pull = 0.34 * (z + 2.6) * off * (-off * off).exp();
            deep * amp * ((n * (a + pull)).sin() + 0.4 * (m * (a + pull) + 1.1).sin())
        },
        frame: Local(j.pelvis, j.rp, 1.0),
    }
}

/// Height of the hem at an angle in degrees, in the frame of the pelvis: drawn up at the knot.
fn hem(deg: f64) -> f64 {
    let off = (deg - KNOT + 540.0).rem_euclid(360.0) - 180.0;
    interp(off.abs(), &[(0.0, -2.9), (12.0, -3.3), (30.0, -4.3), (65.0, -4.9), (180.0, -5.1)])
}

fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let cloth = skirt(cfg, j);
    let l = cloth.frame;
    let (lo, hi) = cloth.bbox();
    let cut = move |p: V3| {
        let q = l.1.inv(p - l.0);
        let a = q[0].atan2(-q[1]).to_degrees();
        smax(cloth.at(p), (hem(a) - q[2]) * 0.6, 0.15)
    };
    let mut o = vec![add(Func(cut, lo, hi), 0.0)];
    // the leading thigh pushes the cloth forward; hollow under the hem
    let thigh = mix(j.hip[-1.0], j.knee[-1.0], 0.38);
    o.push(add(Ellipsoid(thigh - v(0.0, 0.35, 0.0), v(1.5, 1.4, 2.3), M3::ID), 1.0));
    o.push(sub(l.ell([0.0, -0.35, -5.7], [3.45, 3.35, 1.9]), 0.12));
    o.push(add(blouse(cfg, j), 0.15));
    let c = Local(j.chest, j.rc, 1.0);
    for s in [-1.0, 1.0] {
        o.push(add(c.ell([s * 0.98, -1.4, 0.15], [1.08, 0.82, 1.0]), 0.7));
    }
    // open at the throat
    o.push(sub(c.ell([0.0, -1.75, 2.9], [0.85, 1.2, 1.25]), 0.25));
    o
}

/// Neck, arms, hands, bare legs and feet.
fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, S);
    let mut o = vec![
        add(c.ell([0.0, 0.1, 0.3], [2.4, 1.6, 2.6]), 0.2),
        add(Cone(c.p(0.0, 0.35, 2.2), j.neck + j.rh * v(0.0, 0.1, 1.2), 1.0 * S, 0.84 * S), 0.5),
    ];
    let a = haft();
    let r = cfg.r_haft(0.44);
    for s in [-1.0, 1.0] {
        o.extend(sleeved(cfg, j.sh[s], j.elbow[s], j.wrist[s], 0.78));
        // both thumbs up the handle, the back of each hand toward its wrist
        let (h, w) = (j.hand[s], j.wrist[s]);
        let out = (w - h).perp(a).unit();
        o.extend(grip(cfg, h, a * s, out, r, 0.86, s));
        o.push(add(Cone(w, h + out * (r + 0.35), 0.5, 0.5), 0.22));
        o.extend(bandit::leg_ops(j, s, 0.86));
        let (foot, toes) = bare_foot_ops(cfg, j.ankle[s], j.toe[s], H + 0.1, S, -s);
        o.extend(foot);
        o.extend(toes);
    }
    o
}

/// Woman's face, one eyebrow up and the mouth drawn to one side; kerchief and straw hat.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![
        add(l.ell([0.0, 0.3, 0.2], [1.78, 2.12, 2.1]), 0.2),
        add(l.ell([0.0, -0.72, -0.75], [1.45, 1.35, 1.55]), 0.6),
        add(l.sphere([0.0, -1.56, -1.95], 0.45), 0.45),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.95, -1.45, -0.68], 0.55), 0.35));
        o.push(sub(l.ell([s * 0.68, -2.2, 0.04], [0.5, 0.36, 0.36]), 0.2));
        o.push(add(l.ell([s * 0.68, -1.74, 0.03], [0.43, 0.32, 0.37]), 0.04));
        if !cfg.fdm {
            // she looks down at the crab
            o.push(sub(l.sphere([s * 0.68, -2.08, -0.1], 0.16), 0.02));
            for (h, r) in [(0.33, 0.14), (-0.32, 0.09)] {
                let lid: Vec<[f64; 3]> = linspace(-80.0, 80.0, 7)
                    .map(|a: f64| {
                        let (n, c) = a.to_radians().sin_cos();
                        [s * (0.68 + 0.46 * n), -2.0 + 0.2 * n.abs(), 0.03 + h * c]
                    })
                    .collect();
                o.push(add(l.tube(&lid, &[r]), 0.03));
            }
            // her left eyebrow is up
            let lift = if s > 0.0 { 0.72 } else { 0.5 };
            let brow: Vec<[f64; 3]> = linspace(0.25, 1.2, 6)
                .map(|x: f64| [s * x, -2.0 + 0.27 * x * x, lift + 0.12 * (1.0 + s) * (PI * x / 1.3).sin()])
                .collect();
            o.push(add(l.tube(&brow, &[0.11, 0.13, 0.09]), 0.08));
        }
        o.push(add(l.sphere([s * 0.19, -2.17, -0.66], 0.19), 0.1));
        // hair that shows in front of the kerchief
        let wave = [[0.0, -1.55, 1.6], [s * 0.85, -1.62, 1.25], [s * 1.5, -1.2, 0.5], [s * 1.68, -0.8, -0.4]];
        o.push(add(l.tube(&wave, &[cfg.pick(0.34, 0.45), 0.44, 0.44, cfg.pick(0.32, 0.45)]), 0.15));
        // rolled edge of the kerchief, down to the knot under the chin
        let edge = [[s * 1.2, -0.95, 1.6], [s * 1.85, -0.62, 0.5], [s * 1.88, -0.5, -0.8], [s * 1.3, -0.95, -2.0], [s * 0.2, -1.6, -2.55]];
        o.push(add(l.tube(&edge, &[cfg.pick(0.34, 0.46)]), 0.12));
        let end = [[s * 0.1, -1.75, -2.6], [s * 0.45, -1.95, -3.0], [s * 0.75, -1.9, -3.6]];
        o.push(add(l.tube(&end, &[cfg.pick(0.32, 0.46), 0.42, cfg.pick(0.36, 0.48)]), 0.1));
    }
    o.push(add(l.cone([0.0, -1.88, 0.3], [0.0, -2.36, -0.54], 0.19, 0.21), 0.16));
    o.push(add(l.sphere([0.0, -2.38, -0.56], 0.25), 0.1));
    o.push(add(l.ell([0.05, -1.87, -1.22], [0.48, 0.24, 0.14]), 0.08));
    o.push(add(l.ell([0.05, -1.84, -1.48], [0.42, 0.27, 0.17]), 0.08));
    let w = cfg.pick(0.08, 0.13);
    o.push(sub(l.tube(&[[-0.5, -1.92, -1.4], [-0.1, -2.12, -1.36], [0.35, -2.05, -1.3], [0.72, -1.82, -1.12]], &[w]), 0.03));
    o.push(add(l.ell([0.0, 0.75, -0.05], [2.0, 1.85, 2.15]), 0.15)); // kerchief
    o.push(add(l.sphere([0.0, -1.75, -2.6], cfg.pick(0.42, 0.52)), 0.06));
    o.extend(hat(cfg, &l));
    o
}

/// Wide straw hat, pushed back: coils of plaited straw round a domed crown.
fn hat(cfg: &Cfg, l: &Local) -> Vec<Op> {
    const RIM: f64 = 4.3;
    let m = Local(l.p(0.0, 0.15, 0.0), l.1 * rot(-11.0, 0.0, 0.0), l.2);
    let brim_z = |r: f64| 1.15 - 0.1 * (r - 2.3) - 0.035 * (r - 2.3).max(0.0).powi(2);
    let half = cfg.pick(0.3, 0.45) / l.2;
    let ridge = cfg.pick(0.05, 0.0);
    let straw = move |p: V3| {
        let q = m.1.inv(p - m.0) / m.2;
        let r = q[0].hypot(q[1]);
        let wavy = 0.12 * (3.0 * q[0].atan2(q[1]) + 0.7).sin() * smoothstep(2.5, RIM, r);
        let brim = smax((q[2] - brim_z(r) - wavy).abs() - half, r - RIM, 0.12);
        let up = q - v(0.0, 0.0, 0.75);
        let crown = smax(up.len() - 2.4, 1.0 - q[2], 0.1);
        let run = if r > 2.4 { r } else { 2.4 * up[2].atan2(r) };
        (brim.min(crown) + ridge * (TAU * run / 0.52).cos()) * 0.85 * m.2
    };
    let c = m.p(0.0, 0.0, 1.5);
    let e = V3::splat((RIM + 0.5) * m.2);
    let ring = |r: f64, z: f64| -> Vec<V3> {
        linspace(0.0, TAU, 49).map(|a| {
            let wavy = 0.12 * (3.0 * a + 0.7).sin() * smoothstep(2.5, RIM, r);
            m.p(r * a.sin(), r * a.cos(), z + wavy)
        }).collect()
    };
    let mut o = vec![add(Func(straw, c - e, c + e), 0.05)];
    // bound edge and hatband
    o.push(add(Tube::new(&ring(RIM - 0.08, brim_z(RIM)), &[cfg.pick(0.36, 0.5); 49], true), 0.06));
    for z in cfg.choose(vec![1.55, 1.95], vec![1.7]) {
        let r = (2.4_f64.powi(2) - (z - 0.75_f64).powi(2)).sqrt() + 0.06;
        o.push(add(Tube::new(&ring(r, z), &[cfg.pick(0.28, 0.45); 49], true), 0.05));
    }
    o
}

/// Sash, the knotted hem, a patch, and the straps of the basket.
fn trimmings(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let gown = skirt(cfg, j);
    let mut o = Vec::new();
    for z in cfg.choose(vec![2.35, 2.9], vec![2.6]) {
        o.push(add(gown.band(-180.0, 180.0, z, 0.15, cfg.pick(0.38, 0.55)), 0.08));
    }
    // ends of the sash at her right hip
    let (c, _) = gown.on(-62.0, 2.6, 0.4);
    o.push(add(Sphere(c, 0.58), 0.1));
    for (a, z) in [(-56.0, -1.2), (-72.0, -0.4)] {
        o.push(add(curve(&[c, gown.on((a - 62.0) / 2.0, z / 2.0 + 1.3, 0.4).0, gown.on(a, z, 0.3).0], &[cfg.pick(0.36, 0.48), 0.45, 0.5]), 0.08));
    }
    // knot in the hem: a bunch of cloth with two ears
    let (c, n) = gown.on(KNOT, -2.7, 0.35);
    let side = UP.cross(n).unit();
    o.push(add(Sphere(c, 0.72), 0.25));
    for s in [-1.0, 1.0] {
        let tip = c + side * (s * 1.15) + n * 0.45 + UP * (0.35 - 0.5 * s);
        o.push(add(curve(&[c, mix(c, tip, 0.55) + n * 0.2, tip], &[0.4, 0.52, cfg.pick(0.36, 0.5)]), 0.12));
    }
    if !cfg.fdm {
        // patch on the front of the skirt, with its stitches
        let corner = [(-34.0, -3.6), (-12.0, -3.4), (-10.0, -1.7), (-33.0, -1.9), (-34.0, -3.6)];
        o.push(add(Tube::new(&gown.line(&corner, 0.02), &[0.15; 5], true), 0.04));
        for k in 0..4 {
            let (p, q) = (corner[k], corner[k + 1]);
            for t in [0.25, 0.5, 0.75] {
                let (a, z) = (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
                let (da, dz) = if k % 2 == 0 { (0.0, 0.3) } else { (4.5, 0.0) };
                o.push(add(Tube::new(&gown.line(&[(a - da, z - dz), (a + da, z + dz)], 0.1), &[0.13; 2], true), 0.03));
            }
        }
    }
    let l = Local(j.chest, j.rc, 1.0);
    for s in [-1.0, 1.0] {
        let line = [
            [s * 1.5, 2.3, 1.7],
            [s * 1.65, 1.1, 2.75],
            [s * 1.7, 0.0, 2.8],
            [s * 1.75, -1.35, 2.0],
            [s * 1.95, -1.75, 0.6],
            [s * 2.3, -1.2, -0.9],
            [s * 2.4, 0.4, -1.8],
            [s * 1.3, 2.5, -2.2],
        ];
        o.push(add(l.tube(&line, &[cfg.pick(0.38, 0.52)]), 0.08));
    }
    o
}

/// Wicker basket on her back, heaped with salt.
fn basket(cfg: &Cfg, j: &Joints, rng: &mut Rng) -> Vec<Op> {
    let c = Local(j.chest, j.rc, 1.0);
    let l = Local(c.p(0.0, 3.9, -0.4), c.1 * rot(-5.0, 0.0, 0.0), 1.0);
    let (bottom, top) = (-3.0, 2.5);
    let rad = |z: f64| 2.2 + 0.14 * z;
    let (n, amp) = cfg.choose((10.0, 0.1), (7.0, 0.09));
    let row = cfg.pick(0.62, 1.1);
    let wicker = move |p: V3| {
        let q = l.1.inv(p - l.0);
        let r = q[0].hypot(q[1]);
        // every row of canes passes the stakes on the other side
        let weave = amp * (n * q[0].atan2(q[1])).sin() * (PI * q[2] / row).sin();
        smax((r - rad(q[2]) - weave) * 0.8, (q[2] - top).max(bottom - q[2]), 0.25)
    };
    let e = l.1.extent(v(3.0, 3.0, 3.1));
    let mid = l.p(0.0, 0.0, -0.25);
    let mut o = vec![add(Func(wicker, mid - e, mid + e), 0.05)];
    let axis = l.dir(0.0, 0.0, 1.0);
    for (z, t) in [(bottom + 0.25, 0.3), (top, 0.4)] {
        o.push(add(hoop(l.p(0.0, 0.0, z), axis, rad(z), cfg.pick(t, 0.5)), 0.05));
    }
    o.push(add(l.ell([0.0, 0.0, top - 0.1], [2.25, 2.25, 1.15]), 0.05));
    for _ in 0..cfg.choose(26, 9) {
        let (a, r) = (rng.uniform(0.0, TAU), 1.9 * rng.uniform(0.0, 1.0).sqrt());
        let z = top - 0.12 + 1.15 * (1.0 - (r / 2.25).powi(2)).sqrt();
        o.push(crystal(cfg, rng, l.p(r * a.sin(), r * a.cos(), z)));
    }
    o
}

/// A coarse grain of salt, half sunk at p.
fn crystal(cfg: &Cfg, rng: &mut Rng, p: V3) -> Op {
    let e = cfg.pick(0.32, 0.52) * rng.uniform(0.85, 1.25);
    let turn = rot(rng.uniform(0.0, 60.0), rng.uniform(0.0, 60.0), rng.uniform(0.0, 90.0));
    add(Cuboid(p, V3::splat(e), 0.05, turn), 0.03)
}

/// Salt raked into cones, a wooden scoop in the largest.
fn cones(cfg: &Cfg, rng: &mut Rng) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, [x, y, r, h]) in CONES.into_iter().enumerate() {
        let grain = Noise3::new(0.8, 1738 + i as u64);
        let slope = h / r.hypot(h);
        let heap = move |p: V3| {
            let z = p[2] - H;
            let d = ((p[0] - x).hypot(p[1] - y) - r * (1.0 - z / h)) * slope;
            smax(d, z - h + 0.45, 0.5) + 0.09 * grain.at(p)
        };
        let e = r + 0.9;
        o.push(add(Func(heap, at(x - e, y - e, -0.7), at(x + e, y + e, h + 0.3)), 0.25));
        for _ in 0..cfg.choose((7.0 * r) as usize, (2.5 * r) as usize) {
            let (a, t) = (rng.uniform(0.0, TAU), rng.uniform(0.05, 0.8));
            let q = r * (1.0 - t) - 0.05;
            o.push(crystal(cfg, rng, at(x + q * a.cos(), y + q * a.sin(), h * t)));
        }
    }
    let [x, y, _, h] = CONES[0];
    let foot = at(x + 0.1, y + 0.1, h - 1.9);
    let d = v(0.3, 0.42, 1.0).unit();
    let r = cfg.r_haft(0.42);
    o.push(add(rod(foot, foot + d * 4.6, r), 0.1));
    o.push(add(Sphere(foot + d * 4.7, r + 0.2), 0.12));
    let blade = v(0.95, cfg.pick(0.32, 0.5), 1.1);
    o.push(add(Cuboid(foot + d * 0.9, blade, 0.25, basis(d, v(0.4, -1.0, 0.0))), 0.12));
    o
}

/// The rake, and the salt it has gathered.
fn rake(cfg: &Cfg, rng: &mut Rng) -> Vec<Op> {
    let (l, a) = (rake_frame(), haft());
    let r = cfg.r_haft(0.44);
    let mut o = vec![add(l.cuboid([0.0, 0.0, 1.45], [3.0, cfg.pick(0.42, 0.52), 0.75], 0.12), 0.0)];
    let n = cfg.choose(6, 5);
    for x in linspace(-2.6, 2.6, n) {
        o.push(add(l.cone([x, 0.0, 1.0], [x, -0.1, -0.1], cfg.pick(0.38, 0.52), cfg.pick(0.32, 0.5)), 0.05));
    }
    // handle, a little crooked, with a worn end; two braces
    let end = UPPER + a * 2.3;
    let bow = a.cross(UP).unit();
    o.push(add(curve(&[BOARD, mix(BOARD, UPPER, 0.4) + bow * 0.12, mix(BOARD, UPPER, 0.8), UPPER, end], &[r * 1.12, r, r, r, r]), 0.1));
    o.push(add(Sphere(end, r + 0.1), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(Cone(l.p(s * 1.2, 0.0, 1.9), BOARD + a * 2.1, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.12));
    }
    if !cfg.fdm {
        for x in [-2.3, 2.3] {
            o.push(add(l.sphere([x, -0.42, 1.6], 0.17), 0.03)); // nails
        }
        o.push(sub(l.cone([-2.9, -0.44, 1.2], [2.9, -0.44, 1.3], 0.07, 0.07), 0.03));
    }
    // the ridge in front of the board, on her side
    let grain = Noise3::new(0.7, 91);
    let ridge = l.cone([-2.6, 1.05, 0.15], [2.5, 1.05, 0.15], 1.0, 1.15);
    let (lo, hi) = ridge.bbox();
    o.push(add(Func(move |p: V3| ridge.at(p) + 0.12 * grain.at(p), lo - V3::splat(0.2), hi + V3::splat(0.2)), 0.15));
    for _ in 0..cfg.choose(24, 8) {
        let (x, t) = (rng.uniform(-2.6, 2.6), rng.uniform(-0.1, 1.1));
        o.push(crystal(cfg, rng, l.p(x, 1.05 + 1.05 * t.sin(), 0.15 + 1.05 * t.cos())));
    }
    o
}

/// The crab on the rake's board: faces her, one claw closed on the handle, the other up.
fn crab(cfg: &Cfg) -> Vec<Op> {
    let l = Local(rake_frame().p(1.9, 0.0, 2.62), rot(-8.0, 0.0, 175.0), 0.92);
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.0], [1.55, 1.15, 0.72]), 0.08),
        add(l.ell([0.0, 0.1, 0.22], [1.15, 0.85, 0.65]), 0.2),
    ];
    let r = cfg.pick(0.32, 0.54);
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 0.42, -0.85, 0.2], [s * 0.5, -1.1, 1.0], cfg.pick(0.32, 0.5), cfg.pick(0.34, 0.5)), 0.05)); // eyes
        for (y, x1, y1) in [(-0.3, 2.2, -0.5), (0.2, 2.35, 0.4), (0.65, 2.0, 1.25)] {
            let leg = [[s * 1.1, y, 0.0], [s * 1.75, (y + y1) * 0.5, 0.35], [s * x1, y1, -0.8]];
            o.push(add(l.tube(&leg, &[r]), 0.06));
        }
    }
    if !cfg.fdm {
        for (x, y) in [(-0.45, 0.0), (0.45, 0.0), (0.0, 0.45), (-0.8, 0.35), (0.8, 0.35)] {
            o.push(add(l.sphere([x, y, 0.8 - 0.12 * f64::abs(x)], 0.15), 0.05));
        }
    }
    let mut claw = |root: V3, elbow: V3, hand: V3, d: V3, side: V3| {
        o.push(add(Cone(root, elbow, r * 1.1, r * 1.1), 0.08));
        o.push(add(Cone(elbow, hand, r * 1.1, r * 1.25), 0.08));
        o.push(add(Sphere(hand + d * 0.35, 0.62), 0.1));
        for s in [-1.0, 1.0] {
            let a = hand + d * 0.5 + side * (0.36 * s);
            let line = [a, a + d * 0.7 + side * (0.32 * s), a + d * 1.4 + side * (0.05 * s)];
            o.push(add(curve(&line, &[cfg.pick(0.38, 0.52), cfg.pick(0.36, 0.52), cfg.pick(0.3, 0.5)]), 0.05));
        }
    };
    // round the handle
    let grab = BOARD + haft() * 2.7;
    let root = l.p(0.85, -0.7, 0.05);
    let d = (grab - root).unit();
    let hand = grab - d * 1.05;
    claw(root, mix(root, hand, 0.5) + UP * 0.25, hand, d, d.cross(UP).unit());
    // and up at her
    let (root, elbow) = (l.p(-0.9, -0.7, 0.05), l.p(-1.75, -1.15, 0.7));
    claw(root, elbow, elbow + UP * 0.9, v(-0.1, 0.25, 1.0).unit(), v(1.0, 0.1, 0.0).unit());
    o
}

/// Shallow brine with rings round her ankles, furrows behind the rake, and the clay rim of the pan with a water gourd on it.
fn pan(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = rake_frame();
    let feet = [j.ankle[-1.0], j.ankle[1.0]];
    let clay = Noise3::new(1.6, 7);
    let relief = move |x: f64, y: f64| {
        let q = l.1.inv(v(x, y, H) - l.0);
        // bare clay in the furrows the teeth have drawn
        let raked = smoothstep(3.5, 3.0, q[0].abs()) * smoothstep(0.2, -0.3, q[1]);
        let furrow = 0.24 + 0.17 * (TAU * q[0] / 1.04).cos();
        let mut brine = 0.27;
        for a in feet {
            let d = (x - a[0]).hypot(y - a[1]);
            brine += 0.09 * (TAU * d / 1.35).cos() * smoothstep(5.0, 1.0, d);
        }
        let (r, a) = (x.hypot(y), y.atan2(x).to_degrees().rem_euclid(360.0));
        let along = smoothstep(18.0, 34.0, a) * smoothstep(214.0, 196.0, a);
        let across = ((r - 10.2) / 1.35).abs().min(1.0);
        let rim = along * (1.0 - across * across).powi(2) * (1.6 + 0.35 * clay.at(v(x, y, 0.0)));
        (brine + (furrow - brine) * raked).max(rim)
    };
    let mut o = vec![ground(base_dims(DIAM).2, 2.1, relief)];
    // gourd on the rim, its neck tied with a cord
    let g = Local(at(-4.7, 8.3, 1.0), rot(0.0, 8.0, 0.0), 1.0);
    o.push(add(g.ell([0.0, 0.0, 0.95], [1.35, 1.35, 1.25]), 0.2));
    o.push(add(g.sphere([0.0, 0.0, 2.65], 0.85), 0.35));
    o.push(add(g.cone([0.0, 0.0, 3.2], [0.1, 0.0, 4.0], 0.5, 0.45), 0.12));
    o.push(add(hoop(g.p(0.0, 0.0, 2.05), g.dir(0.0, 0.0, 1.0), 0.82, cfg.pick(0.3, 0.45)), 0.06));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut rng = Rng::new(1738);
    let mut ops = pan(cfg, &j);
    ops.extend(cones(cfg, &mut rng));
    ops.extend(clothes(cfg, &j));
    ops.extend(body(cfg, &j));
    ops.extend(basket(cfg, &j, &mut rng));
    ops.extend(trimmings(cfg, &j));
    ops.extend(head(cfg, &j));
    ops.extend(rake(cfg, &mut rng));
    ops.extend(crab(cfg));
    let f: Field = field(cfg, &ops, 0.112);
    Ok(finish(cfg, f, DIAM)?.into())
}
