//! Blood Hawk (#1090), Small, 25 mm base: a red hawk lands screaming on a fallen knight's great helm, wings thrown up. The
//! last defender of the helm is a mouse with a darning needle and a coat button for a shield. The mouse is well over life
//! size so that it prints. Coordinates count z from the top of the base.
use crate::bases::base_dims;
use crate::geom::{basis, interp, linspace, rot, v, M3, UP, V3};
use crate::kits::courtly::arrow;
use crate::kits::deer::grass;
use crate::kits::loft::{self, cord, facing, lock, Loft};
use crate::kits::plumage::Plume;
use crate::kits::props::ring;
use crate::kits::{folk, place};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const SEED: u64 = 10_907;
/// Height of the helm's flat top, on which the hawk stands.
const TOP: f64 = 7.2;
/// Center line (y) and half axes of the oval helm.
const HELM: (f64, f64, f64) = (0.6, 4.2, 4.7);

/// Position on the helm's outline in half axes: 1 on the wall.
fn oval(x: f64, y: f64) -> f64 {
    (x / HELM.1).hypot((y - HELM.0) / HELM.2)
}

/// Point on the helm's wall, `a` degrees round from the front toward its left side.
fn wall(a: f64, z: f64) -> V3 {
    let (s, c) = a.to_radians().sin_cos();
    v(HELM.1 * s, HELM.0 - HELM.2 * c, z)
}

/// Small feather of the body or wing.
fn small(cfg: &Cfg, p: V3, d: V3, n: V3, len: f64, w: f64) -> Plume {
    let mut q = Plume::new(p, d, n, len, w, cfg.pick(0.32, 0.5));
    (q.cup, q.shaft) = (0.3 * w, (0.12, 0.2));
    q
}

/// Wing on side x, thrown up and back: its plane runs from the shoulder up and out, and from the leading edge to the rear.
fn wing(cfg: &Cfg, f: &mut Field, x: f64, rng: &mut Rng) {
    let up = v(0.36 * x, 0.0, 0.93).unit();
    let rear = v(0.55 * x, 0.8, 0.0).perp(up);
    // the upper face looks inward and back
    let face = up.cross(rear) * x;
    let s = v(1.9 * x, 0.2, 15.6);
    let joints = [(0.0, 0.0), (3.2, 1.8), (7.8, -0.3), (9.7, 0.2)].map(|(a, b)| s + up * a + rear * b);
    // place along the arm (0 shoulder, 1 elbow, 2 wrist, 3 fingertip) and the way its feathers point
    let on = |t: f64| {
        let i = (t as usize).min(2);
        joints[i].lerp(joints[i + 1], t - i as f64)
    };
    let way = |t: f64| {
        let a = interp(t, &[0.0, 1.0, 2.0, 3.0], &[100.0, 84.0, 62.0, 8.0]).to_radians();
        up * a.cos() + rear * a.sin()
    };
    let flight = linspace(0.3, 0.9, 4).chain(linspace(1.05, 1.95, 9)).chain(linspace(2.12, 3.0, 8));
    for t in flight {
        let (p, d) = (on(t), way(t));
        let mut len = interp(t, &[0.0, 1.0, 2.0, 2.5, 3.0], &[4.2, 5.4, 6.6, 8.2, 8.0]);
        // no farther out than the base
        while (p + d * len)[0].hypot((p + d * len)[1]) > 11.5 {
            len -= 0.1;
        }
        let w = interp(t, &[0.0, 2.0, 3.0], &[0.85, 0.78, 0.66]);
        let mut q = Plume::new(p, d, face, len, w, cfg.pick(0.38, 0.56)).rolled(-0.2 * x);
        (q.sag, q.barbs, q.shaft) = (0.3, cfg.pick(0.05, 0.0), (cfg.pick(0.16, 0.1), 0.26));
        (q.taper, q.bars) = (if t > 2.0 { 2.4 } else { 1.5 }, (cfg.pick(0.06, 0.09), 1.9));
        f.add(q, 0.04);
    }
    f.add(cord(&joints, &[1.5, 1.2, 0.95, 0.6]), 0.35);
    // three rows of coverts on each face: start along the feather, height over the plane, length, half width
    for (row, (off, lift, len, w)) in
        [(0.5, 0.5, 3.0, 0.62), (0.1, 0.78, 2.1, 0.56), (-0.45, 0.95, 1.6, 0.5)].into_iter().enumerate()
    {
        let n = 14 + row;
        for side in [1.0, -1.0] {
            for i in 0..n {
                let t = 0.12 + 2.8 * (i as f64 + 0.5 * (row % 2) as f64) / n as f64;
                // the arm thins toward the hand
                let h = lift * interp(t, &[0.0, 2.0, 3.0], &[1.15, 0.95, 0.72]);
                let (d, nr) = (way(t), face * side);
                let p = on(t) + d * off + nr * h;
                f.add(small(cfg, p, d - nr * 0.09, nr, len * rng.uniform(0.92, 1.08), w), 0.08);
            }
        }
    }
}

/// Trunk, tail and the overlapping feathers of the body.
fn body(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let line = [
        (v(0.0, 6.2, 9.8), 1.0, 0.75, 0.75),
        (v(0.0, 4.2, 11.4), 2.0, 1.7, 1.7),
        (v(0.0, 1.8, 13.3), 2.8, 2.5, 2.6),
        (v(0.0, -0.6, 14.7), 2.8, 2.4, 2.6),
        (v(0.0, -2.6, 15.7), 2.0, 1.75, 1.9),
    ];
    let trunk = Loft::new(&line, v(0.0, 0.6, 0.8), 24);
    f.add(trunk.clone(), 0.2);
    for i in 0..7 {
        // tail, spread and pressed down for balance
        let a = (i as f64 - 3.0) / 3.0;
        let (p, e) = (v(0.7 * a, 5.2, 10.4), v(3.3 * a, 9.9 - 0.7 * a * a, 4.7 + 0.5 * a * a));
        let mut q = Plume::new(p, e - p, v(0.2 * a, 0.75, 0.65), (e - p).len(), 0.85, cfg.pick(0.38, 0.56)).rolled(-0.12);
        (q.sag, q.barbs, q.bars) = (0.25, cfg.pick(0.05, 0.0), (cfg.pick(0.06, 0.09), 1.9));
        f.add(q, 0.06);
    }
    let mut coat = Vec::new();
    for r in 0..11 {
        let q = trunk.station(0.06 + 0.9 * r as f64 / 10.0);
        let n = interp(r as f64, &[0.0, 3.0, 7.0, 10.0], &[9.0, 15.0, 17.0, 14.0]).round() as usize;
        for j in 0..n {
            let a = TAU * (j as f64 + 0.5 * (r % 2) as f64) / n as f64;
            let d = q.s * a.sin() + q.u * a.cos();
            let Some(p) = f.surface_point(q.c, d, 3.8) else { continue };
            // the line runs from tail to breast, the feathers the other way
            let mut m = small(cfg, p - d * 0.12, d * 0.16 - q.t, d, rng.uniform(1.75, 2.1), 0.62);
            // dark streaks down the breast
            if d[2] < 0.0 {
                m.shaft = (cfg.pick(0.2, 0.14), 0.26);
            }
            coat.push(m);
        }
    }
    for m in coat {
        f.add(m, 0.08);
    }
}

/// Feathered thighs, scaled shanks, and toes that run over the helm and hook round its edge.
fn legs(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for x in [-1.0, 1.0] {
        let (h, k, a) = (v(x * 1.5, 1.0, 12.6), v(x * 2.0, -0.7, 10.1), v(x * 1.9, -1.4, TOP + 0.75));
        f.add(Cone(h, k, 1.9, 1.05), 0.5);
        f.add(Cone(k, a, 0.78, 0.62), 0.2);
        for j in 0..3 {
            let l = Local { c: a.lerp(k, 0.12 + 0.2 * j as f64), r: facing(k - a), s: 1.0 };
            f.sub(ring(&l, 0.0, 0.8, cfg.pick(0.12, 0.1), 0.0, 0.0, 1.0), 0.06);
        }
        for r in 0..3 {
            for i in 0..9 {
                let q = TAU * (i as f64 + 0.5 * (r % 2) as f64) / 9.0;
                let d = v(q.cos(), q.sin(), 0.0);
                let p = h.lerp(k, 0.2 + 0.28 * r as f64) + d * (1.5 - 0.22 * r as f64);
                f.add(small(cfg, p, k - h - d * 0.25, d, rng.uniform(1.6, 1.9), 0.56), 0.1);
            }
        }
        for (ang, long) in [(-30.0, 3.0), (0.0, 3.0), (30.0, 3.0), (180.0, 1.5)] {
            let q = f64::to_radians(ang + 5.0 * x);
            let d = v(q.sin(), -q.cos(), 0.0);
            let e = |t: f64, z: f64| v(a[0], a[1], TOP + z) + d * t;
            // to the edge of the helm, or as far as the toe reaches
            let mut t = 0.0;
            while t < long && oval(e(t, 0.0)[0], e(t, 0.0)[1]) < 1.0 {
                t += 0.05;
            }
            let r = [0.6, 0.52, 0.46];
            f.add(cord(&[a, e(0.5 * t, 0.62), e(t - 0.3, 0.38)], &r), 0.12);
            let tip = cfg.pick(0.25, 0.43);
            let claw = if t < long {
                [e(t - 0.35, 0.4), e(t + 0.32, 0.05), e(t + 0.36, -1.2)]
            } else {
                [e(t - 0.35, 0.4), e(t + 0.3, 0.45), e(t + 0.75, 0.05)]
            };
            f.add(cord(&claw, &[0.45, 0.4, tip]), 0.05);
        }
    }
}

/// Short neck, raised hackles and the screaming head.
fn neck_head(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let k = Local { c: v(0.2, -5.4, 18.1), r: rot(0.0, 0.0, 8.0) * rot(24.0, 0.0, 0.0), s: 1.1 };
    let q = |x: f64, y: f64, z: f64| k.p(v(x, y, z));
    f.add(cord(&[v(0.0, -1.2, 15.2), v(0.0, -3.2, 17.0), q(0.0, 0.3, 0.0)], &[1.95, 1.7, 1.4]), 0.4);
    // ruff round the neck
    let ax = v(0.0, -0.7, 0.7).unit();
    let b = basis(ax, UP);
    for (r, (o, l, n)) in [(0.2, 2.2, 13), (0.9, 1.9, 12), (1.6, 1.6, 11)].into_iter().enumerate() {
        for i in 0..n {
            let a = TAU * (i as f64 + 0.5 * (r % 2) as f64) / n as f64;
            let d = b * v(a.sin(), a.cos(), 0.0);
            let p = v(0.0, -1.7, 15.7) + ax * o + d * (1.6 - 0.12 * r as f64);
            let len = l * rng.uniform(0.88, 1.12);
            f.add(lock(cfg, p, d * 0.5 - ax * 0.7, len, 0.52, ax.cross(d), d * 0.3 - ax, 0.36, 0.03), 0.1);
        }
    }
    f.add(k.ball(v(0.0, 0.0, 0.1), v(1.35, 1.7, 1.35)), 0.3);
    f.add(k.ball(v(0.0, -1.15, -0.1), v(0.95, 1.05, 0.95)), 0.3);
    // hackles: three rows on crown and nape, on end
    for (y, z, l, n) in [(0.1, 1.3, 1.3, 4), (0.8, 1.15, 1.6, 5), (1.35, 0.7, 1.7, 5)] {
        for i in 0..n {
            let a = i as f64 / (n - 1) as f64 * 2.0 - 1.0;
            let p = q(0.75 * a, y, z - 0.22 * a * a);
            let (d, side) = (k.r * v(0.45 * a, 0.9, 0.75), k.r * v(1.0, 0.0, -0.3 * a));
            f.add(lock(cfg, p, d, l * rng.uniform(0.9, 1.1), 0.42, side, k.r * v(0.2 * a, 1.0, 0.1), 0.34, 0.02), 0.1);
        }
    }
    // upper bill with its hook, lower bill dropped, tongue
    let bill =
        [(q(0.0, -1.2, 0.15), 0.8, 0.75, 0.7), (q(0.0, -2.0, 0.15), 0.63, 0.66, 0.56), (q(0.0, -2.7, 0.0), 0.5, 0.54, 0.46)];
    f.add(Loft::new(&bill, k.r.0[2], 12).cap(1.0), 0.08);
    let hook = [q(0.0, -2.6, 0.0), q(0.0, -3.05, -0.32), q(0.0, -3.2, -0.82), q(0.0, -3.1, -1.35)];
    for (w, (r, s)) in hook.windows(2).zip([(0.52, 0.47), (0.47, 0.38), (0.38, cfg.pick(0.25, 0.42))]) {
        f.add(Cone(w[0], w[1], r, s), 0.08);
    }
    let jaw =
        [(q(0.0, -0.8, -0.75), 0.62, 0.42, 0.42), (q(0.0, -1.75, -1.5), 0.48, 0.34, 0.36), (q(0.0, -2.4, -2.05), 0.36, 0.3, 0.3)];
    f.add(Loft::new(&jaw, k.r.0[2], 10).cap(1.0), 0.05);
    if !cfg.fdm {
        f.add(cord(&[q(0.0, -1.1, -0.8), q(0.0, -1.7, -0.95), q(0.0, -2.15, -1.0)], &[0.27, 0.25, 0.24]), 0.05);
    }
    for x in [-1.0, 1.0] {
        // eye with its pupil under a heavy brow, nostril
        f.sub(k.ball(v(x * 1.15, -0.7, 0.32), v(0.42, 0.55, 0.45)), 0.1);
        f.add(k.sphere(v(x * 0.96, -0.72, 0.3), 0.44), 0.02);
        if !cfg.fdm {
            f.sub(k.sphere(v(x * 1.39, -0.86, 0.3), 0.13), 0.02);
        }
        f.add(cord(&[q(x * 0.6, -1.6, 0.62), q(x * 1.15, -0.85, 0.84), q(x * 1.2, 0.2, 0.95)], &[0.27, 0.34, 0.23]), 0.08);
        f.sub(k.ball(v(x * 0.66, -1.7, 0.35), v(0.2, 0.28, 0.14)), 0.03);
    }
}

/// The great helm, sunk in the mud: brow band with the eye slits, front bar over the top, rivets, breaths, a dent.
fn helm(cfg: &Cfg, g: &mut Field) {
    let shell = |p: V3| {
        let front = p[1] < HELM.0;
        let edge = |a: f64| (a / 0.15).clamp(0.0, 1.0);
        let bar = edge(0.6 - p[0].abs());
        let mut side = (oval(p[0], p[1]) - 1.0) * HELM.1;
        side -= 0.2 * edge((p[2] - 4.0).min(5.8 - p[2]));
        if front {
            // a slight prow
            side -= 0.3 * (-(p[0] / 0.9).powi(2)).exp() + 0.15 * bar;
        }
        let lid = p[2] - TOP - 0.15 * bar;
        let (a, b) = (side + 0.45, lid + 0.45);
        (a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - 0.45) * 0.88
    };
    g.add(Func(shell, v(-5.1, -5.0, -0.6), v(5.1, 6.0, TOP + 0.4)), 0.1);
    for x in [-1.0, 1.0] {
        for inset in [-0.1, 0.5] {
            let slit = [16.0, 31.0, 48.0].map(|a| {
                let p = wall(a * x, 4.95);
                p + (v(0.0, HELM.0, p[2]) - p).unit() * inset
            });
            g.sub(cord(&slit, &[cfg.pick(0.34, 0.42); 3]), 0.05);
        }
        // breaths in the shape of a cross
        for (a, z) in [(27.0, 2.4), (18.0, 2.4), (36.0, 2.4), (27.0, 3.2), (27.0, 1.6)] {
            g.sub(Sphere(wall(a * x, z), cfg.pick(0.24, 0.34)), 0.04);
        }
    }
    for i in 0..12 {
        g.add(Sphere(wall(15.0 + 30.0 * i as f64, 6.35), cfg.pick(0.28, 0.4)), 0.04);
    }
    // a mace has been here, and claws
    g.sub(Ellipsoid(wall(82.0, 3.0) + v(0.75, 0.0, 0.0), v(1.3, 1.7, 1.7), M3::ID), 0.4);
    if !cfg.fdm {
        for i in 0..3 {
            let a = -66.0 - 9.0 * i as f64;
            g.sub(cord(&[wall(a, 3.8), wall(a - 3.0, 2.6), wall(a - 8.0, 1.3)], &[0.1, 0.2, 0.1]), 0.04);
        }
    }
}

/// The mouse, its back with the button to the viewer, the needle raised against the hawk.
fn defender(cfg: &Cfg, g: &mut Field) {
    let l = place::Local::new(v(0.9, -8.6, 0.42), rot(0.0, 0.0, 172.0), 1.55);
    let mut ops = folk::mouse(cfg, &l, &[[0.0, 0.7, 0.25], [0.9, 1.0, 0.14], [1.7, 0.7, 0.12], [2.0, 0.0, 0.12]]);
    let r = cfg.pick(0.17, 0.32);
    ops.push(crate::sdf::add(l.cone([0.0, -0.62, 0.55], [1.2, -1.9, 2.5], r, cfg.pick(0.15, 0.3)), 0.03));
    // button: a dished disc with a rim and four holes
    ops.push(crate::sdf::add(l.disc([0.0, 0.5, 1.05], [0.0, 0.93, 1.05], 0.8, 0.8, 0.06), 0.04));
    ops.push(crate::sdf::add(Ring(l.p(0.0, 0.93, 1.05), l.dir(0.0, 1.0, 0.0).unit(), 0.68 * l.s, cfg.pick(0.18, 0.28)), 0.03));
    for (x, z) in [(-0.2, 0.85), (0.2, 0.85), (-0.2, 1.25), (0.2, 1.25)] {
        ops.push(crate::sdf::sub(l.sphere([x, 0.95, z], cfg.pick(0.12, 0.15)), 0.02));
    }
    g.apply_ops(&ops);
}

/// Trampled mud with the helm, the mouse, two spent arrows, a lost feather, stones and grass.
fn ground(cfg: &Cfg, g: &mut Field, r_top: f64, rng: &mut Rng) {
    let (n1, n2) = (Noise2::new(3.4, SEED), Noise2::new(0.8, SEED + 1));
    loft::ground(g, r_top, |x, y| {
        // pushed up round the helm
        let bank = 0.45 * (-((oval(x, y) - 1.12) / 0.14).powi(2)).exp();
        0.45 + 0.2 * n1.at(x, y) + 0.07 * n2.at(x, y) + bank
    });
    helm(cfg, g);
    for (x, y, r) in [(7.9, 3.6, 1.2), (-7.2, -6.4, 1.1), (-8.9, -3.6, 0.8), (5.4, 8.2, 0.9)] {
        let [a, b, c]: [f64; 3] = std::array::from_fn(|_| rng.uniform(-25.0, 25.0));
        g.add(Cuboid(v(x, y, 0.4), v(r, r * 0.85, r * 0.75), 0.25, rot(a, b, c)), 0.08);
    }
    arrow(cfg, g, v(-7.6, 1.6, 0.5), v(-0.12, 0.1, 1.0), 7.6);
    arrow(cfg, g, v(-6.3, 5.2, 0.5), v(-0.22, 0.18, 1.0), 6.6);
    for c in [v(8.8, -0.6, 0.2), v(-9.4, -0.9, 0.2), v(1.0, 9.6, 0.2)] {
        g.apply_ops(&grass(cfg, c, rng));
    }
    let mut lost = Plume::new(v(5.0, -8.2, 0.66), v(0.55, 0.83, 0.0), UP, 5.0, 0.95, cfg.pick(0.4, 0.55));
    (lost.barbs, lost.bars) = (cfg.pick(0.05, 0.0), (cfg.pick(0.06, 0.09), 1.7));
    g.add(lost, 0.05);
    defender(cfg, g);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    let mut rng = Rng::new(SEED);
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r, -r, -0.6), v(r, r, 34.0), cfg.vox(0.088));
    let mut g = f.like();
    body(cfg, &mut f, &mut rng);
    for x in [-1.0, 1.0] {
        wing(cfg, &mut f, x, &mut rng);
    }
    legs(cfg, &mut f, &mut rng);
    neck_head(cfg, &mut f, &mut rng);
    ground(cfg, &mut g, r_top, &mut rng);
    // the crown of the head, not the wings
    figure(loft::finish(cfg, f, &g, DIAM)?, &[("top", 19.6)])
}
