//! Reed Cutter (#1801), Medium NPC, 25 mm base: bent under a bundle of reeds longer than she is tall, the sickle hanging from
//! her hand. She rolls her eyes up at a noise from the bundle: a bittern in it stands with its bill straight up and takes
//! itself for a reed.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::bandit;
use crate::kits::folk::*;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const S: f64 = 0.93;
/// Her right hand, on the haft of the sickle, and the direction from it to the blade.
const FIST: V3 = v(-6.2, -2.5, 11.0 + H);
const HAFT: V3 = v(-0.05, -0.88, -0.47);
/// The rope over her left shoulder, in the frame of the chest; she holds it at the sixth point.
const ROPE: [[f64; 3]; 8] = [
    [1.6, 4.6, 2.2],
    [1.65, 1.1, 2.9],
    [1.7, 0.0, 2.85],
    [1.75, -1.5, 2.0],
    [1.78, -2.5, 0.9],
    [1.75, -3.0, -0.5],
    [1.7, -2.95, -1.8],
    [1.6, -2.3, -3.2],
];
/// Lower and upper end of the reeds' stems along the bundle, and the heights of its two ties.
const ENDS: (f64, f64) = (-11.4, 13.0);
const TIES: [f64; 2] = [-6.0, 5.0];
/// Side of the bundle on which the bittern stands (degrees, her left front).
const BIRD: f64 = 25.0;

fn joints() -> Joints {
    let pose = Pose {
        scale: S,
        pelvis: at(0.0, 2.4, 12.9),
        pelvis_rot: v(12.0, 0.0, 0.0),
        chest_rot: v(20.0, 0.0, 3.0),
        head_rot: v(-24.0, 0.0, 12.0),
        head_scale: 1.12,
        span_mul: 0.86,
        elbow_pole: Sides(v(-0.6, 0.8, 0.0), v(0.7, -0.1, -1.0)),
        ankle: Sides(at(-1.9, -2.5, 1.3), at(2.6, 3.7, 1.3)),
        knee_pole: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        toe: Sides(v(-0.15, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        ..Pose::default()
    };
    // the left hand holds the rope in front of the chest
    let c = Pose { hand: Sides(FIST, FIST), ..pose }.solve();
    let [x, y, z] = ROPE[5];
    Pose { hand: Sides(FIST, c.chest + c.rc * v(x, y, z)), ..pose }.solve()
}

/// Frame of the bundle: z along the reeds, -y toward her back. It stands steeper than she does.
fn bundle_frame(j: &Joints) -> Local {
    Local(j.chest + j.rc * v(0.0, 6.0, 0.3), j.rc * rot(-20.0, 0.0, 0.0), 1.0)
}

/// Radius of the bundle, drawn in at the ties.
fn girth(z: f64) -> f64 {
    interp(z, &[(-11.5, 3.8), (-9.0, 3.6), (-7.0, 3.2), (-6.0, 3.05), (-5.0, 3.2), (-2.5, 3.5), (1.5, 3.5), (4.0, 3.2), (5.0, 3.05), (6.0, 3.2), (9.0, 3.5), (13.5, 3.8)])
}

/// Work jacket, in the frame of the chest.
fn jacket(cfg: &Cfg, j: &Joints) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let deep = cfg.pick(0.1, 0.07);
    Gown {
        rows: vec![
            [-3.4, 2.25, 1.9, 0.0, 0.05],
            [-2.6, 2.15, 1.8, 0.0, 0.05],
            [-1.0, 2.5, 2.0, 0.0, 0.0],
            [0.6, 2.8, 2.05, 0.0, 0.0],
            [1.8, 2.8, 1.85, 0.0, 0.05],
            [2.5, 2.2, 1.45, 0.0, 0.1],
            [3.0, 1.4, 1.1, 0.0, 0.12],
        ],
        // gathers that rise from the sash
        folds: move |a: f64, z: f64| deep * smoothstep(1.0, -2.6, z) * (12.0 * a + 0.6).sin(),
        frame: Local(j.chest, j.rc, 1.0),
    }
}

/// Its skirt below the sash, to the middle of the thighs, in the frame of the pelvis.
fn skirt(cfg: &Cfg, j: &Joints) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let n = cfg.choose(10.0, 7.0);
    let deep = cfg.pick(1.0, 0.8);
    Gown {
        rows: vec![
            [-3.6, 4.05, 3.7, 0.0, -0.45],
            [-2.0, 3.8, 3.35, 0.0, -0.3],
            [0.0, 3.3, 2.85, 0.0, 0.0],
            [1.6, 2.6, 2.2, 0.0, 0.05],
            [2.8, 2.15, 1.8, 0.0, 0.05],
            [3.4, 2.2, 1.8, 0.0, 0.05],
        ],
        folds: move |a: f64, z: f64| {
            let amp = interp(z, &[(-3.6, 0.32), (-1.5, 0.22), (0.5, 0.1), (2.6, 0.0)]);
            deep * amp * ((n * a).sin() + 0.4 * ((n + 4.0) * a + 1.1).sin())
        },
        frame: Local(j.pelvis, j.rp, 1.0),
    }
}

fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        o.extend(bandit::leg_ops(j, s, 1.02));
        // wide trousers, bloused over the wraps below the knee
        let (k, a) = (j.knee[s], j.ankle[s]);
        let d = (a - k).unit();
        o.push(add(Cone(j.hip[s], k, 1.8, 1.5), 0.5));
        o.push(add(Sphere(k + d * 0.5, 1.5), 0.4));
        for (t, r) in linspace(1.75, 5.0, cfg.choose(6, 4)).zip([1.02, 1.0, 0.97, 0.92, 0.86, 0.8]) {
            let tilt = (d + v(0.22 * s, 0.1, 0.0)).unit();
            o.push(add(hoop(k + d * t, tilt, r * 0.86, cfg.pick(0.34, 0.42)), 0.08));
        }
    }
    let cloth = skirt(cfg, j);
    let l = cloth.frame;
    o.push(add(cloth, 0.12));
    // the leading thigh pushes the cloth forward; hollow under the hem, behind it
    let thigh = mix(j.hip[-1.0], j.knee[-1.0], 0.5);
    o.push(add(Ellipsoid(thigh, v(1.75, 1.75, 2.6), basis(j.knee[-1.0] - j.hip[-1.0], UP)), 0.9));
    o.push(sub(l.ell([1.5, -0.3, -4.0], [1.9, 2.6, 1.0]), 0.12));
    o.push(add(Cone(j.hip[1.0], j.knee[1.0], 1.8, 1.5), 0.15)); // the thigh again, inside the hollow
    o.push(add(jacket(cfg, j), 0.15));
    let c = Local(j.chest, j.rc, 1.0);
    for s in [-1.0, 1.0] {
        o.push(add(c.ell([s * 0.98, -1.35, 0.15], [1.08, 0.82, 1.0]), 0.7));
    }
    o.push(sub(c.ell([0.0, -1.75, 3.1], [0.7, 1.1, 1.1]), 0.25)); // open at the throat
    o
}

/// Collar crossed left over right, sash, patch on the skirt, and the rope over the right shoulder.
fn trimmings(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (coat, gown) = (jacket(cfg, j), skirt(cfg, j));
    let r = cfg.pick(0.34, 0.5);
    let mut o = Vec::new();
    for line in [[(-62.0, 2.75), (-38.0, 1.9), (-12.0, 0.7), (6.0, -0.5)], [(62.0, 2.75), (38.0, 1.9), (8.0, 0.3), (-24.0, -2.4)]] {
        let p = coat.line(&line, 0.3);
        o.push(add(curve(&p, &[r]), 0.08));
    }
    for z in cfg.choose(vec![2.3, 2.9], vec![2.6]) {
        o.push(add(gown.band(-180.0, 180.0, z, 0.18, cfg.pick(0.4, 0.55)), 0.08));
    }
    // knot of the sash at her right front, with two ends
    let (c, _) = gown.on(-48.0, 2.6, 0.45);
    o.push(add(Sphere(c, 0.62), 0.1));
    for (a, z) in [(-40.0, -0.6), (-60.0, -0.1)] {
        let mid = gown.on((a - 48.0) / 2.0, 1.2, 0.4).0;
        o.push(add(curve(&[c, mid, gown.on(a, z, 0.3).0], &[cfg.pick(0.36, 0.48), 0.45, 0.52]), 0.08));
    }
    if !cfg.fdm {
        // patch over her left hip, with its stitches
        let corner = [(38.0, -2.9), (64.0, -2.7), (62.0, -0.8), (39.0, -1.0), (38.0, -2.9)];
        o.push(add(Tube::new(&gown.line(&corner, 0.03), &[0.15; 5], true), 0.04));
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
    let line = [
        [-1.6, 4.6, 2.2],
        [-1.65, 1.1, 2.9],
        [-1.7, 0.0, 2.85],
        [-1.75, -1.4, 2.0],
        [-1.95, -1.85, 0.6],
        [-2.3, -1.25, -0.9],
        [-2.45, 0.4, -1.8],
        [-1.5, 3.2, -2.4],
    ];
    o.push(add(l.tube(&line, &[cfg.pick(0.4, 0.52)]), 0.08));
    o
}

/// Neck, arms, the hands on rope and sickle, wooden shoes.
fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, S);
    let mut o = vec![add(Cone(c.p(0.0, 0.35, 2.2), j.neck + j.rh * v(0.0, 0.1, 1.2), 1.0 * S, 0.84 * S), 0.4)];
    let up = (V3(ROPE[4]) - V3(ROPE[6])).unit();
    // the axis each hand closes round, toward the thumb, and the way its back looks
    for (s, a, out) in [(-1.0, HAFT.unit(), v(-1.0, 0.0, 0.7)), (1.0, j.rc * up, j.wrist[1.0] - j.hand[1.0])] {
        let (h, w) = (j.hand[s], j.wrist[s]);
        o.extend(sleeved(cfg, j.sh[s], j.elbow[s], w, 0.78));
        let r = if s < 0.0 { cfg.r_haft(0.46) } else { cfg.pick(0.4, 0.52) };
        let out = out.perp(a);
        o.extend(grip(cfg, h, a * s, out, r, 0.86, s));
        o.push(add(Cone(w, h + out * (r + 0.35), 0.52, 0.52), 0.22));
        o.extend(clog(cfg, j.ankle[s], j.toe[s]));
    }
    let l = Local(j.chest, j.rc, 1.0);
    let r = cfg.pick(0.4, 0.52);
    o.push(add(l.tube(&ROPE, &[r]), 0.06));
    o.push(add(l.sphere(ROPE[7], r + 0.2), 0.08)); // knot in its end
    o
}

/// Wooden shoe: a full round toe that turns up to a point, a low heel, the opening edged.
fn clog(cfg: &Cfg, a: V3, toe: V3) -> Vec<Op> {
    let f = toe.with_z(0.0).unit();
    let l = Local(a.with_z(H + 0.12), M3([UP.cross(f) * -1.0, f, UP]), S);
    let tip = cfg.pick(0.34, 0.52);
    vec![
        add(l.ell([0.0, -0.15, 0.85], [0.98, 1.15, 0.85]), 0.0),
        add(l.ell([0.0, 1.35, 0.72], [1.02, 1.6, 0.72]), 0.3),
        add(l.tube(&[[0.0, 2.2, 0.62], [0.0, 2.9, 0.85], [0.0, 3.3, 1.45]], &[0.62, 0.5, tip]), 0.2),
        add(l.cuboid([0.0, -0.55, 0.12], [0.8, 0.6, 0.3], 0.1), 0.06),
        add(l.cuboid([0.0, 1.5, 0.12], [0.82, 0.75, 0.3], 0.1), 0.06),
        add(hoop(l.p(0.0, 0.05, 1.42), l.dir(0.0, -0.25, 1.0), 0.86, cfg.pick(0.32, 0.45)), 0.06),
    ]
}

/// Her face, turned up under a wide cone of plaited reed.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    // both eyes up at the bird, one corner of the mouth pulled down
    let mouth = [[-0.66, -1.82, -1.5], [-0.25, -2.08, -1.36], [0.25, -2.09, -1.33], [0.6, -1.9, -1.4]];
    let mut o = kerchief_head(cfg, &l, (0.14, 0.17), [(0.52, 0.12), (0.66, 0.26)], &mouth);
    const RIM: f64 = 4.5;
    const RISE: f64 = 0.56;
    let m = Local(l.p(0.0, 0.15, 0.0), l.r * rot(-10.0, 0.0, 0.0), l.s);
    let top = |r: f64| 3.55 - RISE * r.hypot(0.35);
    let half = cfg.pick(0.31, 0.46) / l.s;
    let (rows, ribs) = cfg.choose((0.05, 0.05), (0.0, 0.06));
    let hat = move |p: V3| {
        let q = m.r.inv(p - m.c) / m.s;
        let r = q[0].hypot(q[1]);
        let plait = rows * (TAU * r / 0.55).cos() + ribs * smoothstep(0.8, 2.5, r) * (16.0 * q[0].atan2(q[1])).cos();
        smax((q[2] - top(r)).abs() * 0.87 - half + plait, (r - RIM) * 0.95, 0.12) * 0.9 * m.s
    };
    let (mid, e) = (m.p(0.0, 0.0, 2.2), V3::splat((RIM + 0.5) * m.s));
    o.push(add(m.ell([0.0, 0.1, 1.6], [1.9, 1.9, 1.5]), 0.1)); // pad between the kerchief and the hat
    o.push(add(Func(hat, mid - e, mid + e), 0.06));
    let edge: Vec<V3> = linspace(0.0, TAU, 49).map(|a| m.p((RIM - 0.08) * a.sin(), (RIM - 0.08) * a.cos(), top(RIM))).collect();
    o.push(add(Tube::new(&edge, &[cfg.pick(0.38, 0.52); 49], true), 0.06));
    o.push(add(m.sphere([0.0, 0.0, top(0.0) + 0.15], 0.42), 0.1));
    o
}

/// The sickle, hanging from her right hand with the point toward her.
fn sickle(cfg: &Cfg) -> Vec<Op> {
    // the blade lies between two circles: radius R1 about c, and R2 about a point AWAY from it
    const R1: f64 = 3.0;
    const R2: f64 = 2.7;
    const AWAY: f64 = 0.9;
    let a = HAFT.unit();
    let n = a.cross(UP).unit();
    let p = a.cross(n); // from the haft down to the middle of the blade
    let p = if p[2] > 0.0 { -p } else { p };
    let x = (R1 * R1 - R2 * R2 + AWAY * AWAY) / (2.0 * AWAY);
    let horn = (x / R1).acos();
    let (s, c) = horn.sin_cos();
    let (e1, e2) = (-a * s - p * c, a * c - p * s);
    let r = cfg.r_haft(0.46);
    let neck = FIST + a * 2.4;
    let mid = neck + p * R1;
    let on = move |deg: f64, r: f64| {
        let t = horn + deg.to_radians();
        mid + (e1 * t.cos() + e2 * t.sin()) * r
    };
    let half = cfg.pick(0.34, 0.52);
    let normal = e1.cross(e2);
    let blade = move |q: V3| {
        let q = q - mid;
        let (u, w, h) = (q.dot(e1), q.dot(e2), q.dot(normal));
        smax((u.hypot(w) - R1).max(R2 - (u - AWAY).hypot(w)), h.abs() - half, 0.08)
    };
    let e = V3::splat(R1 + 0.4);
    let point = 360.0 - 2.0 * horn.to_degrees();
    let tip = cfg.pick(0.32, 0.5);
    vec![
        add(Cone(FIST - a * 1.9, FIST + a * 1.7, r + 0.06, r), 0.06),
        add(Sphere(FIST - a * 2.0, r + 0.2), 0.12),
        add(hoop(FIST + a * 1.65, a, r, cfg.pick(0.3, 0.4)), 0.05), // ferrule
        add(curve(&[FIST + a * 1.5, neck - a * 0.2, on(12.0, R1 - 0.2), on(30.0, R1 - 0.35)], &[r, 0.42, tip.max(0.36), tip]), 0.06),
        add(Func(blade, mid - e, mid + e), 0.05),
        // the point is as thick as it has to be to print
        add(curve(&[on(point - 36.0, R1 - 0.4), on(point - 18.0, R1 - 0.27), on(point - 6.0, R1 - 0.18)], &[tip]), 0.05),
        // back of the blade
        add(curve(&linspace(14.0, point - 40.0, 9).map(|d| on(d, R1 - 0.2)).collect::<Vec<_>>(), &[half + cfg.pick(0.09, 0.03)]), 0.05),
    ]
}

/// Plume of a reed at p: a soft spike of tufts that hangs over to one side.
fn plume(cfg: &Cfg, p: V3, up: V3, lean: V3, len: f64) -> Vec<Op> {
    let line = [p - up * 0.5, p + up * (len * 0.4) + lean * (len * 0.12), p + up * (len * 0.75) + lean * (len * 0.36), p + up * (len * 0.92) + lean * (len * 0.75)];
    let mut o = vec![add(curve(&line, &[cfg.r_haft(0.42), 0.66, 0.6, cfg.pick(0.32, 0.5)]), 0.08)];
    if !cfg.fdm {
        let side = up.cross(lean).unit();
        for (i, t) in [0.3, 0.45, 0.6, 0.75].into_iter().enumerate() {
            let q = mix(line[1], line[2], (t - 0.3) / 0.45);
            let w = if i % 2 == 0 { side } else { -side };
            let d = (up * 0.5 + w * 0.75 + lean * 0.45).unit();
            o.push(add(Cone(q, q + d * (0.24 * len), 0.42, 0.3), 0.08));
        }
    }
    o
}

/// The reeds on her back: a core, the outer stems one by one, the cut ends below and the plumes above, two ties.
fn bundle(cfg: &Cfg, l: &Local, rng: &mut Rng) -> Vec<Op> {
    let f = *l;
    let n = cfg.choose(24, 15);
    let (lo, hi) = (ENDS.0 + 0.9, ENDS.1 - 0.9);
    let core = move |p: V3| {
        let q = f.r.inv(p - f.c);
        smax((q[0].hypot(q[1]) - girth(q[2]) + 0.25) * 0.9, (q[2] - hi).max(lo - q[2]), 0.2)
    };
    let e = l.r.extent(v(4.1, 4.1, (hi - lo) / 2.0 + 0.2));
    let mid = l.p(0.0, 0.0, (lo + hi) / 2.0);
    let mut o = vec![add(Func(core, mid - e, mid + e), 0.0)];
    let place = |a: f64, r: f64, z: f64| l.p(r * a.sin(), -r * a.cos(), z);
    let up = l.dir(0.0, 0.0, 1.0);
    // angle from the bittern, in radians
    let from_bird = |a: f64| ((a - BIRD.to_radians() + PI).rem_euclid(TAU) - PI).abs();
    let stem = cfg.pick(0.42, 0.62);
    for (i, a) in round(n, 0.1).enumerate() {
        let (z0, z1) = (ENDS.0 + rng.uniform(-0.6, 0.7), ENDS.1 + rng.uniform(-0.9, 0.6));
        let (twist, bow) = (rng.uniform(-0.09, 0.09), rng.uniform(-0.12, 0.1));
        let line: Vec<V3> = linspace(z0, z1, 14)
            .map(|z| place(a + twist * z / 12.0, girth(z) - 0.12 + bow * (1.0 - (z / 12.0).powi(2)), z))
            .collect();
        o.push(add(Tube::new(&line, &[stem; 14], true), 0.05));
        if !cfg.fdm {
            // hollow at the cut, with a node further up
            o.push(sub(Sphere(line[0] - up * 0.42, 0.24), 0.03));
            let z = rng.uniform(-3.5, 2.5);
            o.push(add(hoop(place(a + twist * z / 12.0, girth(z) - 0.12, z), up, 0.26, 0.24), 0.04));
        }
        if i % 2 == 0 && from_bird(a) > 0.75 {
            let lean = l.dir(a.sin(), -a.cos(), 0.0);
            o.extend(plume(cfg, line[13], up, lean, rng.uniform(3.4, 4.3)));
        }
    }
    // the inner stems show at both ends
    for (k, r) in [(cfg.choose(11, 7), 2.3), (cfg.choose(5, 3), 0.95)] {
        for (i, a) in round(k, 0.4).enumerate() {
            let z0 = ENDS.0 + rng.uniform(-0.5, 0.5);
            o.push(add(Cone(place(a, r, z0), place(a, r * 0.95, lo + 1.0), stem, stem), 0.04));
            if !cfg.fdm {
                o.push(sub(Sphere(place(a, r, z0) - up * 0.42, 0.24), 0.03));
            }
            let z1 = ENDS.1 + rng.uniform(0.0, 0.8);
            o.push(add(Cone(place(a, r * 0.95, hi - 1.0), place(a, r, z1), stem, stem), 0.04));
            if i % 2 == 0 {
                let lean = l.dir(a.sin(), 0.35 - a.cos(), 0.0);
                o.extend(plume(cfg, place(a, r, z1), up, lean, rng.uniform(3.6, 4.6)));
            }
        }
    }
    // blades that have come loose, broken over
    for (deg, z, len) in [(-70.0_f64, 9.5, 4.2), (95.0, 8.5, 4.6), (160.0, 1.5, 4.0), (-115.0, -1.5, 4.4), (80.0, -2.0, 3.6)] {
        let a = deg.to_radians();
        let g = girth(z);
        let line = [place(a, g - 0.5, z - 1.4), place(a, g + 0.5, z + 0.4), place(a + 0.1, g + 1.3, z + 0.5), place(a + 0.2, g + 1.7, z + 0.7 - 0.45 * len)];
        o.push(add(curve(&line, &[0.42, 0.5, 0.48, cfg.pick(0.32, 0.5)]), 0.08));
    }
    let r = cfg.pick(0.36, 0.52);
    for z in TIES {
        for dz in cfg.choose(vec![-0.36, 0.36], vec![0.0]) {
            o.push(add(hoop(l.p(0.0, 0.0, z + dz), up, girth(z) + 0.32, r), 0.06));
        }
        // knot at the back with two ends
        let (c, out) = (place(PI, girth(z) + 0.45, z), l.dir(0.0, 1.0, 0.0));
        o.push(add(Sphere(c, 0.72), 0.1));
        for s in [-1.0, 1.0] {
            let across = l.dir(1.0, 0.0, 0.0) * s;
            o.push(add(curve(&[c, c + across * 0.8 - up * 0.5 - out * 0.05, c + across * 1.1 - up * 1.7 - out * 0.25], &[r]), 0.06));
        }
    }
    o
}

/// A bittern among the reeds: thin and upright, its bill to the sky, both eyes looking down past it.
fn bittern(cfg: &Cfg, bundle: &Local) -> Vec<Op> {
    let l = Local(bundle.c, bundle.r * rot(0.0, 0.0, BIRD), 1.0);
    // `out` mm in front of the reeds at height z
    let q = |x: f64, out: f64, z: f64| [x, -girth(z) - out, z];
    let mut o = vec![
        add(l.ell(q(0.0, 0.45, 9.7), [1.25, 1.2, 1.95]), 0.12),
        add(l.tube(&[q(0.0, 0.7, 10.6), q(0.0, 0.85, 12.0), q(0.0, 0.6, 13.3), q(0.0, 0.55, 14.5)], &[1.0, 0.82, 0.66, 0.66]), 0.25),
        add(l.ell(q(0.0, 0.6, 14.8), [0.72, 0.74, 0.95]), 0.15),
        add(l.cone(q(0.0, 0.62, 15.4), q(0.0, 0.5, 18.0), 0.46, cfg.pick(0.3, 0.5)), 0.1),
        // back of the neck, resting on the plumes behind it
        add(l.cone(q(0.0, 0.2, 11.0), q(0.0, 0.0, 14.8), 0.5, 0.5), 0.2),
    ];
    let toe = cfg.pick(0.31, 0.5);
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r(q(s * 0.95, 0.3, 9.6), [0.45, 0.9, 1.9], rot(0.0, 0.0, s * 14.0)), 0.06)); // folded wing
        o.push(add(l.sphere(q(s * 0.5, 1.12, 14.75), cfg.pick(0.36, 0.46)), 0.04));
        let foot = q(s * 0.65, 0.1, 7.0);
        o.push(add(l.cone(q(s * 0.5, 0.4, 8.4), foot, cfg.pick(0.36, 0.5), cfg.pick(0.34, 0.5)), 0.08));
        for x in cfg.choose(vec![-0.55, 0.0, 0.55], vec![-0.4, 0.4]) {
            o.push(add(l.cone(foot, q(s * 0.65 + x, 0.12, 6.1 + 0.4 * f64::abs(x)), toe, toe), 0.06));
        }
        if !cfg.fdm {
            // the pupils look down at her
            o.push(sub(l.sphere(q(s * 0.47, 1.5, 14.6), 0.16), 0.02));
            o.push(sub(l.cone(q(s * 0.44, 0.75, 15.4), q(s * 0.3, 0.6, 17.2), 0.07, 0.05), 0.02)); // gape of the bill
            // edges of the wing feathers
            for z in [8.7, 9.6, 10.5] {
                o.push(sub(l.cone(q(s * 1.42, 0.1, z + 0.5), q(s * 1.1, 1.05, z - 0.3), 0.08, 0.08), 0.03));
            }
        }
    }
    if !cfg.fdm {
        // dark streaks from the chin to the breast: its imitation of reeds
        for x in [-0.4, 0.0, 0.4] {
            let side = 0.35 * f64::abs(x);
            o.push(sub(l.tube(&[q(x, 1.2 - side, 14.0), q(x, 1.25 - side, 13.2), q(x * 1.2, 1.65 - side, 12.0), q(x * 1.5, 1.68 - side, 10.8), q(x * 1.6, 1.63 - side, 9.4)], &[0.09]), 0.03));
        }
    }
    o
}

/// A dragonfly at rest, its feet at p, looking along `d`.
fn dragonfly(cfg: &Cfg, p: V3, d: V3) -> Vec<Op> {
    let l = Local(p + UP * 0.35, basis(UP, -d), 1.0);
    let r = cfg.pick(0.32, 0.5);
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.1], [0.48, 0.75, 0.52]), 0.1),
        add(l.tube(&[[0.0, 0.5, 0.15], [0.0, 1.8, 0.4], [0.0, 3.2, 0.3]], &[r + 0.05, r, r + 0.03]), 0.08),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.27, -0.85, 0.15], cfg.pick(0.38, 0.48)), 0.06));
        for (y, turn) in [(-0.3, -12.0), (0.42, 14.0)] {
            let m = rot(0.0, -s * 9.0, s * turn);
            let c = l.p(s * 0.1, y, 0.4) + l.r * m * v(s * 1.6, 0.0, 0.0);
            o.push(add(Cuboid(c, v(1.55, 0.42, cfg.pick(0.31, 0.5)), 0.28, l.r * m), 0.06));
        }
    }
    o
}

/// Mud with a puddle, cut stubble, and the reeds that are left: at her left front a bulrush with a dragonfly on it.
fn marsh(cfg: &Cfg, j: &Joints, rng: &mut Rng) -> Vec<Op> {
    let mud = Noise3::new(2.2, 1801);
    let fine = Noise3::new(0.8, 18);
    let relief = move |x: f64, y: f64| {
        let p = v(x, y, 0.0);
        let soil = 0.42 + 0.17 * mud.at(p) + 0.07 * fine.at(p);
        let d = ((x - 6.0) / 4.2).hypot((y + 5.6) / 3.4);
        let ring = 0.2 + 0.05 * (TAU * (x - 8.3).hypot(y + 5.2) / 1.1).cos();
        ring + (soil - ring) * smoothstep(0.85, 1.12, d)
    };
    let mut o = vec![ground(base_dims(DIAM).2, 1.2, relief)];
    let top = base_dims(DIAM).2 - 0.8;
    let shoes = [j.ankle[-1.0] + j.toe[-1.0] * 1.2, j.ankle[1.0] + j.toe[1.0] * 1.2];
    // stubble in rough rows, cut on the slant
    let r = cfg.pick(0.45, 0.6);
    for ix in -5..=5 {
        for iy in -5..=5 {
            let x = 2.3 * f64::from(ix) + 1.1 * f64::from(iy & 1) + rng.uniform(-0.4, 0.4);
            let y = 2.1 * f64::from(iy) + rng.uniform(-0.4, 0.4);
            let (h, lean) = (rng.uniform(1.0, 2.3), v(rng.uniform(-0.2, 0.2), rng.uniform(-0.2, 0.2), 0.0));
            let skip = rng.uniform(0.0, 1.0) < 0.3;
            let p = at(x, y, 0.0);
            let on_shoe = shoes.iter().any(|q| ((p[0] - q[0]) / 2.0).hypot((p[1] - q[1]) / 3.4) < 1.0);
            if skip || on_shoe || x.hypot(y) > top - 0.4 {
                continue;
            }
            let e = p + UP * h + lean * h;
            o.push(add(Disc(p - UP * 0.4, e, r, 0.1), 0.12));
            if !cfg.fdm {
                o.push(sub(Sphere(e + UP * 0.08, 0.25), 0.03));
            }
        }
    }
    let r = cfg.r_haft(0.46);
    let mut blade = |a: V3, b: V3, sway: V3| {
        let line = [a - UP * 0.4, mix(a, b, 0.5) + sway, b];
        o.push(add(curve(&line, &[0.55, 0.5, cfg.pick(0.32, 0.5)]), 0.12));
    };
    // standing reeds at the right back and the left
    blade(at(-8.6, 4.4, 0.0), at(-9.6, 4.9, 8.6), v(0.4, 0.0, 0.0));
    blade(at(-8.1, 5.3, 0.0), at(-7.6, 7.4, 6.2), v(-0.3, 0.0, 0.0));
    blade(at(8.9, -2.0, 0.0), at(9.9, -0.4, 7.2), v(-0.4, 0.2, 0.0));
    blade(at(8.6, -2.6, 0.0), at(9.2, -5.2, 5.0), v(0.3, 0.1, 0.0));
    let (foot, crown) = (at(8.3, -2.2, 0.0), at(8.1, -2.8, 10.6));
    let mid = mix(foot, crown, 0.5) + v(0.25, 0.0, 0.0);
    o.push(add(curve(&[foot - UP * 0.4, mid, crown], &[r + 0.08, r, r]), 0.12));
    let d = (crown - mid).unit();
    o.push(add(Cone(crown - d * 3.6, crown - d * 1.5, 0.82, 0.82), 0.08)); // seed head
    o.extend(dragonfly(cfg, crown, v(-0.75, -0.66, 0.0)));
    let (foot, crown) = (at(-9.0, 3.5, 0.0), at(-9.3, 2.7, 9.8));
    o.push(add(curve(&[foot - UP * 0.4, mix(foot, crown, 0.5) + v(-0.2, 0.0, 0.0), crown], &[r + 0.08, r, r]), 0.12));
    o.extend(plume(cfg, crown, UP, v(-0.2, 1.0, 0.0).unit(), 3.6));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut rng = Rng::new(1801);
    let l = bundle_frame(&j);
    let mut ops = marsh(cfg, &j, &mut rng);
    ops.extend(clothes(cfg, &j));
    ops.extend(bundle(cfg, &l, &mut rng)); // after the hollow of the skirt, which would cut into it
    ops.extend(trimmings(cfg, &j));
    ops.extend(body(cfg, &j));
    ops.extend(head(cfg, &j));
    ops.extend(bittern(cfg, &l));
    ops.extend(sickle(cfg));
    let f: Field = field(cfg, &ops, 0.112);
    Ok(finish(cfg, f, DIAM)?.into())
}
