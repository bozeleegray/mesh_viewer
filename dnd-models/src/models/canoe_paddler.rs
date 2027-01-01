//! Canoe Paddler (#1825), grung, Small NPC, 25 mm base: on tiptoe on the bow, pulled up by his own paddle, he still cannot see
//! over the reeds. The kingfisher on top of the paddle can. Behind his back a caiman has begun on his string of fish.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::forest_folk::{cloak, leaves, Cloth};
use crate::noise::Noise3;
use crate::sdf::{add, bounds, ops_bounds, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// Height of the river over the base top.
const WATER: f64 = 0.4;

// ---------------------------------------------------------------- frames

/// The dugout: its bow points along -y, z counts from the base top.
fn boat() -> Local {
    Local(at(-0.6, -0.2, 0.0), rot(0.0, 0.0, 28.0), 1.0)
}
/// Tip of the bow, and where the closed foredeck ends.
const TIP: f64 = -8.4;
const DECK: f64 = -3.9;
/// Height of the edge of the hull.
fn sheer(y: f64) -> f64 {
    3.5 + 1.3 * smoothstep(-1.5, TIP, y)
}
/// Half the width of the hull at its edge.
fn beam(y: f64) -> f64 {
    3.15 * (1.0 - (1.0 - ((y - TIP) / 8.5).clamp(0.0, 1.0)).powf(2.3)).powf(0.62)
}
/// The grung, between the balls of his feet; the head is thrown back.
fn frog_man() -> Local {
    Local(boat().p(0.15, -5.9, sheer(-5.9) - 0.05), boat().r, 1.0)
}
fn head_frame() -> Local {
    let g = frog_man();
    Local(g.p(0.0, -0.25, 10.3), g.r * rot(-13.0, 0.0, -7.0), 1.0)
}
/// The paddle stands in the water beside the bow: its foot and its top.
fn paddle_line() -> (V3, V3) {
    let g = frog_man();
    let z = g.c[2] - H;
    (g.p(-3.2, -1.9, 0.2 - z), g.p(-2.75, -2.15, 23.0 - z))
}
/// Point on the shaft, z mm over the soles of the grung.
fn shaft(z: f64) -> V3 {
    let (a, b) = paddle_line();
    mix(a, b, (frog_man().c[2] + z - a[2]) / (b[2] - a[2]))
}
/// The caiman, only its head and the ridge of its back over the water, alongside the boat.
fn caiman_frame() -> Local {
    Local(at(-8.3, 3.4, WATER - 0.1), rot(0.0, 0.0, 15.0), 1.0)
}
/// Where the string of fish is tied to the hull, and the mouth that has the last one.
fn cleat() -> V3 {
    boat().p(-beam(-0.6) + 0.1, -0.6, sheer(-0.6) + 0.1)
}
fn jaws() -> V3 {
    caiman_frame().p(0.0, -3.55, 0.45)
}

// ---------------------------------------------------------------- river

/// Water with rings round the paddle, the bow and the caiman.
fn river(cfg: &Cfg) -> Vec<Op> {
    let (p, c) = (paddle_line().0, caiman_frame().p(0.0, -0.5, 0.0));
    let b = boat();
    let bow = b.p(0.0, TIP + 1.2, 0.0);
    let deep = cfg.pick(0.13, 0.1);
    let wave = move |x: f64, y: f64| {
        let ring = |q: V3, l: f64, fade: f64| {
            let r = (x - q[0]).hypot(y - q[1]);
            (TAU * r / l).cos() * (-r / fade).exp()
        };
        // long ripples across the current besides
        let q = b.local(v(x, y, H));
        WATER + deep * (1.5 * ring(p, 1.3, 2.6) + 1.3 * ring(c, 1.6, 4.0) + ring(bow, 1.7, 3.5)) + 0.06 * (1.5 * q[1] + 0.8 * (0.9 * q[0]).sin()).sin()
    };
    let mut o = vec![ground(base_dims(DIAM).2, 1.2, wave)];
    // lily pads with their notch, a flower on one
    for (x, y, r, deg) in [(-3.4, -8.6, 1.9, 40.0), (-6.2, -6.4, 1.45, 200.0), (7.6, 5.2, 1.9, 120.0), (9.2, 1.7, 1.35, 300.0), (-0.6, -10.6, 1.2, 100.0)] {
        o.extend(lily_pad(cfg, at(x, y, WATER), r, deg));
    }
    o.extend(water_lily(cfg, at(7.3, 5.5, WATER + 0.55), 1.55));
    o.extend(reeds(cfg));
    o
}

fn lily_pad(cfg: &Cfg, c: V3, r: f64, deg: f64) -> Vec<Op> {
    let m = rot(0.0, 0.0, deg);
    let t = cfg.pick(0.42, 0.6);
    let mut o = vec![add(Disc(c - UP * 0.5, c + UP * t, r, 0.12), 0.04)];
    if !cfg.fdm {
        for a in linspace(0.45, TAU - 0.45, 8) {
            let d = m * v(a.cos(), a.sin(), 0.0);
            o.push(sub(Cone(c + d * 0.35 + UP * (t + 0.03), c + d * (0.86 * r) + UP * (t + 0.03), 0.1, 0.1), 0.03));
        }
    }
    // the notch, down to the water
    let d = m * v(1.0, 0.0, 0.0);
    let w = cfg.pick(0.24, 0.34);
    o.push(sub(Cone(c + d * (0.25 * r) + UP * (t + 0.1), c + d * (1.15 * r) + UP * (t + 0.1), w, w + 0.28), 0.05));
    o
}

fn water_lily(cfg: &Cfg, c: V3, s: f64) -> Vec<Op> {
    let t = cfg.pick(0.32, 0.48);
    let mut o = vec![add(Ellipsoid(c + UP * 0.1, v(0.6, 0.6, 0.5), M3::ID), 0.08)];
    for (n, lean, long, a0) in cfg.choose(vec![(8, 66.0f64, 1.0, 0.0), (5, 30.0, 0.85, 0.35)], vec![(6, 62.0, 1.0, 0.0), (3, 24.0, 0.85, 0.35)]) {
        for a in round(n, a0) {
            let e = v(a.cos(), a.sin(), 0.0);
            let (k, h) = lean.to_radians().sin_cos();
            let d = e * k + UP * h;
            o.push(add(Ellipsoid(c + d * (0.62 * long * s), v((0.36 * s).max(t), t, 0.58 * long * s), basis(d, UP - e * 0.5)), 0.05));
        }
    }
    o
}

/// The reeds before the bow, higher than his eyes: stems, blades, brown spikes.
fn reeds(cfg: &Cfg) -> Vec<Op> {
    let b = boat();
    let mut o = Vec::new();
    // across the way of the boat; x, y in its frame, height, lean
    let stems = [
        (-0.6, -10.5, 18.6, -0.6),
        (0.7, -11.0, 20.6, 0.2),
        (1.9, -10.4, 19.4, 0.5),
        (3.0, -10.6, 21.2, 0.3),
        (4.1, -9.7, 19.0, 0.9),
        (5.0, -9.2, 20.2, 0.6),
        (3.4, -9.0, 17.2, 0.7),
        (5.7, -7.7, 18.2, 1.2),
    ];
    let r = cfg.pick(0.5, 0.58);
    for (i, &(x, y, h, lean)) in stems.iter().enumerate().filter(|(i, _)| !cfg.fdm || i % 4 != 2) {
        let foot = b.p(x, y, 0.1);
        let top = foot + b.r * v(lean, 0.25, 0.0) + UP * h;
        o.push(add(curve(&[foot, mix(foot, top, 0.5) - b.r * v(0.25 * lean, 0.1, 0.0), top], &[r + 0.12, r, cfg.r_haft(0.45)]), 0.1));
        if i % 3 != 2 {
            // spike of a bulrush with the bare tip over it
            let d = (top - foot).unit();
            o.push(add(union![0.2; Cone(top - d * 3.4, top - d * 0.9, 0.82, 0.8), Cone(top - d * 0.9, top + d * 0.7, cfg.pick(0.32, 0.48), cfg.pick(0.28, 0.48))], 0.05));
        } else {
            // plume
            for (k, s) in [(0.0, -1.0), (0.9, 1.0), (1.8, -1.0)] {
                let q = top - UP * k;
                o.push(add(curve(&[q - UP * 0.8, q + b.r * v(0.35 * s, 0.0, 0.5), q + b.r * v(0.95 * s, 0.1, 0.35)], &[0.42, 0.45, cfg.pick(0.3, 0.48)]), 0.12));
            }
        }
        // blades: one long, one bent over
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let q = |a: f64, z: f64| foot + b.r * v(a, 0.18 * a, 0.0) + UP * z;
        let w = cfg.pick(0.42, 0.52);
        o.push(add(curve(&[q(0.0, 0.2), q(0.35 * side, 4.5), q(0.8 * side, 9.0), q(1.3 * side, 12.6 - 0.2 * i as f64)], &[w + 0.2, w + 0.1, w, cfg.pick(0.28, 0.48)]), 0.1));
        if !cfg.fdm {
            o.push(add(curve(&[q(0.0, 2.5), q(-0.5 * side, 6.5), q(-1.2 * side, 8.6), q(-1.9 * side, 7.6)], &[w, w, 0.38, 0.28]), 0.1));
        }
    }
    // clump they grow from
    for (x, y, r) in [(0.9, -10.6, 1.5), (3.3, -10.0, 1.7), (5.1, -8.7, 1.3)] {
        o.push(add(Ellipsoid(b.p(x, y, 0.2), v(r, 0.85, 0.62), b.r), 0.25));
    }
    o
}

// ---------------------------------------------------------------- the dugout

fn dugout(cfg: &Cfg) -> Vec<Op> {
    let b = boat();
    let bark = Noise3::new(1.3, 1825);
    let (grain, wall) = (cfg.pick(0.07, 0.03), cfg.pick(0.75, 0.9));
    let hull = move |p: V3| {
        let q = b.local(p);
        let (x, y, z) = (q[0].abs(), q[1], q[2]);
        let top = sheer(y);
        // the sides fall in toward the keel
        let w = beam(y) - 0.13 * (top - z).max(0.0).powf(1.5);
        let rake = TIP + 0.32 * (top - z).max(0.0) - y;
        let out = smax(smax((x - w) * 0.8, z - top, 0.3), rake * 0.8, 0.5) + grain * (4.4 * z + 1.7 * x + 1.5 * bark.at(p)).sin();
        // burnt and scraped hollow, behind the foredeck
        let hollow = smax((x - w + wall) * 0.8, smax(1.6 - z, DECK - y, 0.5), 0.6);
        smax(out, -hollow, 0.2) * 0.85
    };
    let c = b.p(0.0, 2.2, 2.0);
    let e = b.r.extent(v(3.6, 10.9, 3.2));
    let mut o = vec![add(Func(hull, (c - e).with_z(H - 0.6), c + e), 0.03)];
    // a carved band under the edge: zigzag on both sides of the bow
    let w = cfg.pick(0.12, 0.2);
    for s in [-1.0, 1.0] {
        let q = |y: f64, z: f64| b.p(s * (beam(y) - 0.13 * z.powf(1.5) + 0.02), y, sheer(y) - z);
        let n = cfg.choose(9, 6);
        let step = 6.0 / n as f64;
        for i in 0..n {
            let y = TIP + 1.3 + step * i as f64;
            o.push(sub(Cone(q(y, 0.75), q(y + 0.5 * step, 1.35), w, w), 0.03));
            o.push(sub(Cone(q(y + 0.5 * step, 1.35), q(y + step, 0.75), w, w), 0.03));
        }
        // eyes that a boat needs
        let (c, d) = (q(TIP + 0.85, 1.9), b.dir(s, -0.75, 0.0));
        o.push(add(Ellipsoid(c - d * 0.12, v(0.62, 0.5, 0.35), basis(d, UP)), 0.06));
        o.push(sub(Sphere(c + d * 0.3, cfg.pick(0.2, 0.26)), 0.03));
    }
    // a thwart, a gourd to bail with, a mooring ring of vine at the bow
    o.push(add(b.cuboid([0.0, 2.2, 3.0], [2.9, 0.8, cfg.pick(0.35, 0.5)], 0.12), 0.06));
    let g = b.p(0.9, -1.7, 2.2);
    o.push(add(Ellipsoid(g, v(1.0, 1.0, 0.85), M3::ID), 0.08));
    o.push(sub(Sphere(g + UP * 0.8, 0.72), 0.06));
    o.push(add(curve(&[g + b.r * v(0.5, 0.6, 0.1), g + b.r * v(0.8, 1.5, 0.7), g + b.r * v(1.0, 2.2, 1.5)], &[0.5, 0.42, 0.46]), 0.1));
    o
}

/// Three fish on a string over the side; the caiman has the last of them by the head.
fn catch(cfg: &Cfg) -> Vec<Op> {
    let (a, m) = (cleat(), jaws());
    let r = cfg.r_haft(0.42);
    let way = [a + UP * 0.1, a + (m - a).with_z(0.0) * 0.12 - UP * 0.7, mix(a, m, 0.55) - UP * 0.45, m];
    let mut o = vec![add(curve(&way, &[r]), 0.05), add(hoop(a, boat().dir(0.0, 1.0, 0.0), 0.62, cfg.pick(0.34, 0.45)), 0.06)];
    let line = spline(&way, 6);
    let d = (m - a).with_z(0.0).unit();
    for (i, side) in [(5usize, 0.35), (10, -0.35)] {
        // hung by the gills, tail down
        let l = Local(line[i] - UP * 0.95, basis(d.cross(UP), UP) * rot(0.0, 0.0, 20.0 * side), 0.88);
        o.extend(fish(cfg, &l));
    }
    let k = caiman_frame();
    let l = Local(m + k.dir(0.75, -0.6, 0.0) * 0.9 + UP * 0.25, M3([UP, k.dir(-0.75, 0.6, 0.0), UP.cross(k.dir(-0.75, 0.6, 0.0))]), 0.95);
    o.extend(fish(cfg, &l));
    o
}

/// Fish with its head toward +y of l and its belly toward -x, 3.6 long, flat across z.
fn fish(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let t = cfg.pick(0.34, 0.5);
    let mut o = vec![
        add(l.ell([0.0, 0.2, 0.0], [0.72, 1.4, 0.5]), 0.04),
        add(l.cone([0.0, -0.8, 0.0], [0.0, -1.5, 0.0], 0.42, t), 0.12),
        add(l.tube(&[[0.55, 0.6, 0.0], [0.92, 0.0, 0.0], [0.5, -0.6, 0.0]], &[t]), 0.08),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([0.0, -1.4, 0.0], [0.62 * s, -2.15, 0.0], t, t), 0.05));
        o.push(add(l.sphere([0.12, 0.95, 0.38 * s], cfg.pick(0.2, 0.28)), 0.02));
        if !cfg.fdm {
            o.push(sub(l.tube(&[[0.5, 0.6, 0.38 * s], [0.0, 0.45, 0.54 * s], [-0.5, 0.6, 0.38 * s]], &[0.08]), 0.03));
            for y in [0.0, -0.4] {
                o.push(sub(l.tube(&[[0.42, y, 0.4 * s], [0.0, y - 0.15, 0.52 * s], [-0.42, y, 0.4 * s]], &[0.07]), 0.03));
            }
        }
    }
    o
}

/// What shows of the caiman: skull and snout, the eyes, the plates of its back and tail.
fn caiman(cfg: &Cfg) -> Vec<Op> {
    let l = caiman_frame();
    let mut o = vec![
        add(l.ell([0.0, 0.5, 0.0], [1.6, 1.6, 0.8]), 0.1),
        add(union![0.5; l.ell([0.0, -1.2, 0.05], [1.2, 1.5, 0.6]), l.ell([0.0, -2.7, 0.05], [0.95, 1.1, 0.52])], 0.35),
        add(l.ell([0.0, -3.35, 0.45], [0.5, 0.42, 0.34]), 0.15),
        add(l.ell([0.0, 2.5, -0.3], [1.8, 1.9, 0.75]), 0.4),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([0.85 * s, -0.2, 0.72], 0.6), 0.12));
        o.push(add(l.tube(&[[0.55 * s, -0.95, 0.85], [0.95 * s, -0.3, 1.32], [0.95 * s, 0.6, 0.95]], &[cfg.pick(0.26, 0.4)]), 0.1));
        if !cfg.fdm {
            let q = l.p(1.3 * s, -0.5, 0.85);
            o.push(sub(Cone(q - UP * 0.25, q + UP * 0.22, 0.09, 0.09), 0.02)); // slit pupil
            o.push(sub(l.sphere([0.22 * s, -3.6, 0.72], 0.13), 0.03));
            for i in 0..5 {
                // teeth over the lip
                let y = -3.2 + 0.55 * i as f64;
                let x = 0.78 + 0.08 * i as f64;
                o.push(add(l.cone([x * s, y, 0.18], [(x + 0.12) * s, y, -0.18], 0.2, 0.13), 0.03));
            }
        }
        for i in 0..cfg.choose(5, 3) {
            let t = i as f64 / cfg.pick(4.0, 2.0);
            let (x, y) = (s * (0.75 - 0.2 * t), 1.4 + 2.5 * t);
            o.push(add(l.cone([x, y, 0.1], [x, y + 0.25, 0.98 - 0.25 * t], 0.5, cfg.pick(0.26, 0.42)), 0.08));
        }
    }
    o
}

// ---------------------------------------------------------------- the paddle

fn paddle(cfg: &Cfg) -> Vec<Op> {
    let (a, b) = paddle_line();
    let g = frog_man();
    let d = (b - a).unit();
    let m = basis(d, g.dir(0.0, -1.0, 0.0));
    let r = cfg.r_haft(0.5);
    let l = Local(a, m, 1.0);
    let t = cfg.pick(0.36, 0.52);
    let mut o = vec![
        add(Cone(a + d * 1.5, b, r + 0.05, r), 0.05),
        // leaf-shaped blade with a midrib
        add(union![0.3; l.ell([0.0, 0.0, 2.6], [1.25, t, 2.9]), l.ell([0.0, 0.0, 4.6], [0.85, t, 1.9])], 0.08),
        add(Cone(a + d * 0.2, a + d * 6.4, cfg.pick(0.42, 0.5), r + 0.05), 0.12),
        // cross handle
        add(Cone(b - m.0[0] * 1.25, b + m.0[0] * 1.25, r + 0.02, r + 0.02), 0.12),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(b + m.0[0] * (1.3 * s), r + 0.12), 0.06));
        for z in cfg.choose(vec![2.0, 3.2, 4.4], vec![2.2, 3.8]) {
            // painted herringbone on the blade
            for y in [-1.0, 1.0] {
                o.push(sub(l.tube(&[[0.42 * s, y * (t + 0.02), z], [0.88 * s, y * (t - 0.04), z + 0.45]], &[cfg.pick(0.11, 0.18)]), 0.03));
            }
        }
    }
    for z in [17.4, 18.0, 6.9] {
        o.push(add(hoop(a + d * z, d, r, cfg.pick(0.28, 0.4)), 0.04));
    }
    // the kingfisher looks along the river, over everything
    let k = Local(b + UP * (r - 0.12), boat().r * rot(0.0, 0.0, 6.0), 0.95);
    o.push(add(union![0.35; k.ell_r([0.0, 0.15, 1.05], [0.8, 0.95, 1.05], rot(-24.0, 0.0, 0.0)), k.ell([0.0, -0.3, 2.2], [0.78, 0.9, 0.74])], 0.08));
    o.push(add(k.cone([0.0, -0.9, 2.2], [0.0, -2.75, 2.12], 0.42, cfg.pick(0.24, 0.42)), 0.08)); // dagger of a beak
    o.push(add(k.cone([0.0, 0.8, 0.6], [0.0, 1.55, -0.3], 0.48, cfg.pick(0.34, 0.48)), 0.12));
    for (y, z) in cfg.choose(vec![(0.1, 3.4), (0.55, 3.2), (0.85, 2.75)], vec![(0.3, 3.3), (0.85, 2.8)]) {
        o.push(add(k.cone([0.0, 0.55 * y - 0.1, 2.6], [0.0, y + 0.3, z], 0.36, cfg.pick(0.26, 0.42)), 0.06)); // ruffled crest
    }
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([0.68 * s, 0.45, 1.05], [0.32, 1.0, 0.62], rot(-32.0, 0.0, 6.0 * s)), 0.05));
        o.push(add(k.sphere([0.55 * s, -0.72, 2.38], cfg.pick(0.22, 0.3)), 0.02));
        o.push(add(k.cone([0.3 * s, -0.2, 0.3], [0.32 * s, -0.4, -0.25], cfg.pick(0.28, 0.42), cfg.pick(0.28, 0.42)), 0.06));
        if !cfg.fdm {
            o.push(sub(k.tube(&[[0.98 * s, -0.1, 1.15], [1.02 * s, 0.6, 0.75], [0.85 * s, 1.2, 0.35]], &[0.09]), 0.04));
        }
    }
    o
}

// ---------------------------------------------------------------- the grung

/// Skin: everything that wears the pattern.
fn frame(cfg: &Cfg) -> Vec<Op> {
    let g = frog_man();
    let l = head_frame();
    let mut o = vec![
        add(g.ell([0.0, 0.3, 5.0], [1.3, 1.1, 1.05]), 0.1),
        add(g.ell([0.0, -0.05, 6.4], [1.42, 1.25, 1.4]), 0.6),
        add(g.ell([0.0, 0.1, 7.9], [1.5, 1.05, 1.05]), 0.6),
        add(Cone(g.p(0.0, 0.1, 8.3), l.p(0.0, 0.25, -0.5), 1.05, 1.15), 0.4),
        // wide flat skull, snout, blown throat
        add(l.ell([0.0, 0.25, 0.15], [2.1, 1.85, 1.22]), 0.4),
        add(l.ell([0.0, -1.2, -0.05], [1.8, 1.3, 0.88]), 0.5),
        add(l.ell([0.0, -0.65, -0.85], [1.4, 1.25, 0.8]), 0.25),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([1.15 * s, -0.5, 1.0], 0.84), 0.3));
        // long legs, almost straight; heels high
        let (hip, ankle, ball) = (g.p(0.85 * s, 0.35, 4.8), g.p(1.05 * s, 0.75, 2.15), g.p(1.15 * s, -0.1, 0.42));
        let (k, _) = two_bone(hip, ankle, 1.75, 1.6, g.dir(0.6 * s, -1.0, 0.0));
        o.push(add(union![0.3; Cone(hip, k, 1.02, 0.7), Ellipsoid(mix(hip, k, 0.4), v(0.98, 0.98, 1.2), basis(k - hip, UP + v(0.1, 0.2, 0.0)))], 0.35));
        o.push(add(union![0.25; Cone(k, ankle, 0.68, 0.52), Sphere(k, 0.72)], 0.15));
        o.push(add(Cone(ankle, ball, 0.55, 0.52), 0.15));
        for a in cfg.choose(vec![-34.0, 2.0, 36.0], vec![-30.0, 28.0]) {
            // toes with round pads, webbed
            let d = g.r * rot(0.0, 0.0, a + 10.0 * s) * v(0.0, -1.0, 0.0);
            let e = ball.with_z(g.c[2] + 0.28) + d * 1.25;
            o.push(add(Cone(ball, e, 0.42, cfg.pick(0.32, 0.45)), 0.14));
            o.push(add(Ellipsoid(e + d * 0.1, v(0.5, 0.5, 0.34), M3::ID), 0.06));
        }
    }
    o.extend(arm(cfg, -1.0));
    o.extend(arm(cfg, 1.0));
    o
}

/// Arm to the shaft, the right hand over his head, the left one before his chest; long fingers with pads round it.
fn arm(cfg: &Cfg, s: f64) -> Vec<Op> {
    let g = frog_man();
    let sh = g.p(1.42 * s, 0.0, 8.3);
    let c = shaft(if s < 0.0 { 12.6 } else { 7.4 });
    let (a, b) = paddle_line();
    let d = (b - a).unit();
    let out = (sh - c).perp(d);
    let rh = cfg.r_haft(0.5);
    let (e, w) = two_bone(sh, c + out * (rh + 0.75), 2.75, 2.6, g.dir(if s < 0.0 { -1.0 } else { 0.25 }, if s < 0.0 { 0.3 } else { -1.0 }, -0.75));
    let mut o = vec![
        add(union![0.3; Sphere(sh, 0.88), Cone(sh, e, 0.76, 0.56)], 0.3),
        add(union![0.25; Cone(e, w, 0.58, 0.46), Ellipsoid(mix(e, w, 0.35), v(0.66, 0.66, 0.95), basis(w - e, UP + v(0.1, 0.2, 0.0)))], 0.12),
    ];
    o.extend(grip(cfg, c, d, out, rh, 0.82, 1.0));
    // pads at the ends of the fingers
    let m = basis(d, out);
    let k = cfg.choose(4, 3);
    for i in 0..k {
        let z = (i as f64 - 0.5 * (k as f64 - 1.0)) * cfg.pick(0.44, 0.75);
        let (sn, cs) = 232f64.to_radians().sin_cos();
        o.push(add(Sphere(c + d * z + (m.0[1] * cs + m.0[0] * sn) * (rh + 0.3), cfg.pick(0.36, 0.5)), 0.05));
    }
    o
}

/// Eyes, mouth and what he wears.
fn dress(cfg: &Cfg) -> Vec<Op> {
    let g = frog_man();
    let l = head_frame();
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        // huge eyes strained upward, lids wide open
        let n = l.dir(0.5 * s, -0.72, 0.5);
        let c = l.p(1.15 * s, -0.5, 1.0) + n * 0.28;
        o.push(sub(Sphere(c + n * 0.25, 0.72), 0.06));
        o.push(add(Sphere(c, 0.72), 0.03));
        let m = basis(n, UP);
        o.push(add(hoop(c + n * 0.22, n, 0.72, cfg.pick(0.2, 0.32)), 0.06));
        if !cfg.fdm {
            let q = c + n * 0.72 + m.0[1] * 0.12;
            o.push(sub(Cone(q - m.0[0] * 0.24, q + m.0[0] * 0.24, 0.11, 0.11), 0.02));
        }
        o.push(sub(l.sphere([0.3 * s, -2.42, 0.32], cfg.pick(0.13, 0.2)), 0.04));
        // ear drum
        let e = l.p(1.98 * s, 0.35, 0.0);
        o.push(add(hoop(e, l.dir(s, 0.1, 0.1), 0.45, cfg.pick(0.2, 0.32)), 0.06));
    }
    // the mouth pressed shut with the effort, the corners down
    let lip: Vec<[f64; 3]> = linspace(-72.0, 72.0, 11)
        .map(|a: f64| {
            let (s, c) = a.to_radians().sin_cos();
            [1.92 * s, -1.05 - 1.46 * c, -0.3 - 0.34 * s.abs().powi(3) + 0.05 * c]
        })
        .collect();
    o.push(sub(l.tube(&lip, &[cfg.pick(0.12, 0.2)]), 0.05));
    // cape of leaves, tied under the throat
    o.extend(cloak(cfg, cape, &[(3.0, 118.0), (5.5, 106.0), (7.6, 88.0), (8.8, 58.0), (9.4, 38.0)]));
    let c = cape();
    for (i, z) in cfg.choose(vec![4.0, 5.2, 6.4, 7.6, 8.6], vec![4.3, 6.2, 8.1]).into_iter().enumerate() {
        let a = 124.0 - 6.5 * (z - 4.0) + if i % 2 == 0 { 0.0 } else { 10.0 };
        o.extend(leaves(cfg, &c, z, (a, 360.0 - a), cfg.choose(6, 4), cfg.pick(0.92, 1.25)));
    }
    let tie = g.p(0.0, -1.0, 8.75);
    for s in [-1.0, 1.0] {
        o.push(add(curve(&[c.on(40.0 * s, 9.1, 0.0).0, g.p(0.5 * s, -1.0, 8.85), tie], &[cfg.pick(0.3, 0.45)]), 0.08));
        o.push(add(curve(&[tie, tie + g.r * v(0.35 * s, -0.25, -0.5), tie + g.r * v(0.5 * s, -0.2, -1.3)], &[cfg.pick(0.29, 0.44)]), 0.06));
    }
    o.push(add(Sphere(tie - g.dir(0.0, 1.0, 0.0) * 0.1, cfg.pick(0.42, 0.52)), 0.05));
    // cord round the hips with a flap of bark cloth and a hook knife
    let ring: Vec<V3> = linspace(0.0, TAU, 21).map(|a| g.p(1.36 * a.sin(), 0.22 - 1.2 * a.cos(), 5.25)).collect();
    o.push(add(curve(&ring, &[cfg.pick(0.32, 0.45)]), 0.06));
    o.push(add(Cuboid(g.p(0.0, -1.05, 4.2), v(0.72, cfg.pick(0.32, 0.45), 1.15), 0.2, g.r * rot(-8.0, 0.0, 0.0)), 0.1));
    if !cfg.fdm {
        for x in [-0.35, 0.0, 0.35] {
            o.push(sub(g.tube(&[[x, -1.42, 5.0], [x, -1.27, 3.2]], &[0.09]), 0.04));
        }
    }
    let k = g.p(1.4, -0.1, 4.7);
    o.push(add(Cone(g.p(1.35, 0.1, 5.4), k, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.06));
    o.push(add(curve(&[k, k + g.r * v(0.3, 0.0, -0.9), k + g.r * v(0.3, -0.6, -1.5)], &[0.4, 0.36, cfg.pick(0.27, 0.45)]), 0.05));
    o
}

fn cape() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.12 * ((8.0 - z) / 4.0).clamp(0.0, 1.0) * (6.0 * a).cos()
    }
    let rows = vec![
        [3.0, 2.3, 1.95, 0.0, 0.75],
        [5.5, 2.15, 1.8, 0.0, 0.6],
        [7.6, 2.1, 1.55, 0.0, 0.4],
        [8.8, 1.7, 1.3, 0.0, 0.25],
        [9.4, 1.35, 1.2, 0.0, 0.15],
    ];
    Gown { rows, folds, frame: frog_man() }
}

/// Bright skin of a poison frog: raised blotches with narrow lanes between them, on the skin `body` only.
fn pattern(cfg: &Cfg, f: &mut Field) {
    let cells = Noise3::new(cfg.pick(0.95, 1.35), 1826);
    let high = cfg.pick(0.15, 0.2);
    let (g, l) = (frog_man(), head_frame());
    f.ripple(0.3, |p| {
        let q = g.local(p);
        // plain on the belly, the throat and the face below the mouth
        let front = smoothstep(-0.2, 0.5, q[1]).max(smoothstep(0.9, 1.4, q[0].abs()));
        let h = l.local(p);
        let bare = if h[2] > -0.6 { smoothstep(-0.45, -0.1, h[2]) } else { front };
        -high * bare * smoothstep(-0.02, 0.16, cells.at(p))
    });
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let skin = frame(cfg);
    let mut rest = dress(cfg);
    rest.extend(paddle(cfg));
    rest.extend(dugout(cfg));
    rest.extend(caiman(cfg));
    rest.extend(catch(cfg));
    rest.extend(river(cfg));
    let (lo, hi) = bounds([ops_bounds(&skin), ops_bounds(&rest)]);
    let mut f = Field::new(v(lo[0] - 0.6, lo[1] - 0.6, H - 0.7), hi + V3::splat(0.6), cfg.vox(0.11));
    // the pattern goes on before anything covers the skin
    f.apply_ops(&skin);
    pattern(cfg, &mut f);
    f.apply_ops(&rest);
    let crown = head_frame().p(1.15, -0.5, 1.85)[2] - H;
    figure(finish(cfg, f, DIAM)?, &[("head_top", crown)])
}
