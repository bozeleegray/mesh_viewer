//! Queen (#1722), human, Medium NPC, 25 mm base: she rises from the throne to end an argument. The speaker is gone, only his hat
//! is still there; and she gets no farther, because the hound is asleep on the train of her mantle, with the scepter for a bone.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::city::combed;
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::person::open_hand;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Prim, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Height of the dais over the base top, and its front edge.
const DAIS: f64 = 1.5;
const EDGE: f64 = -6.3;
/// Radius at which dais, carpet and train end.
const RIM: f64 = 11.6;
/// Middle of the carpet and half its width.
const CARPET: (f64, f64) = (0.4, 2.9);
/// Shoulders, in the frame of the body.
const SHOULDER: [f64; 3] = [2.5, -1.1, 13.9];
/// Half the width of the throne between the middles of its arms.
const ARM: f64 = 4.2;

/// Her feet; she faces the speaker, a little to her right.
fn stand() -> Local {
    Local(at(0.4, -0.6, DAIS), rot(0.0, 0.0, -8.0), 1.0)
}
fn head_frame() -> Local {
    let b = stand();
    Local(b.p(0.0, -2.2, 18.7), b.r * rot(4.0, 0.0, -5.0), 0.95)
}
fn throne_frame() -> Local {
    Local(at(1.0, 4.0, DAIS), M3::ID, 1.0)
}
/// The hound: its head to -x, its legs to +y, which is away from her.
fn hound_frame() -> Local {
    Local(at(-7.5, 0.4, DAIS + 0.4), rot(0.0, 0.0, 90.0), 1.0)
}

// ---------------------------------------------------------------- ground

/// Tiles in front of the dais.
fn floor(cfg: &Cfg) -> Op {
    let joint = cfg.pick(0.2, 0.32);
    ground(base_dims(DIAM).2, 0.6, move |x, y| {
        const TILE: f64 = 2.9;
        let k = 0.5f64.sqrt();
        let near = |a: f64| (a / TILE - (a / TILE).round()).abs() * TILE;
        let gap = near((x + y) * k).min(near((x - y) * k));
        0.4 - 0.25 * smoothstep(joint, 0.4 * joint, gap)
    })
}

/// The dais with a molding under its edge, and the carpet that comes down over the step.
fn dais(cfg: &Cfg) -> Vec<Op> {
    let slab = move |p: V3| {
        let (z, r) = (p[2] - H, p[0].hypot(p[1]));
        let recess = 0.28 * smoothstep(0.95, 0.75, z); // the upper slab stands out
        smax(smax(z - DAIS, EDGE + recess - p[1], 0.15), smax(r - RIM + recess, -0.5 - z, 0.05), 0.15)
    };
    let e = RIM + 0.1;
    let mut o = vec![add(Func(slab, at(-e, EDGE - 0.1, -0.6), at(e, e, DAIS + 0.1)), 0.0)];

    let (xc, half) = CARPET;
    let line = cfg.pick(0.13, 0.2);
    let fine = cfg.choose(1.0, 0.0);
    let cloth = move |p: V3| {
        let (x, y, z) = (p[0] - xc, p[1], p[2] - H);
        let t = ((y - EDGE + 0.75) / 0.7).clamp(0.0, 1.0);
        let top = 0.68 + (DAIS - 0.4) * t * t * (3.0 - 2.0 * t);
        let slope = (DAIS - 0.4) * 6.0 * t * (1.0 - t) / 0.7;
        // border, and a row of lozenges between
        let edge = half - x.abs();
        let mut cut = smoothstep(0.14, 0.05, (edge - 0.62).abs());
        let cell = (y / 2.4 - (y / 2.4).round()).abs() * 2.4;
        let d = (x.abs() * 0.62 + cell - 0.95).abs();
        cut = cut.max(fine * smoothstep(0.13, 0.04, d) * smoothstep(0.8, 1.0, edge));
        let d = (z - top + line * cut) / (1.0 + slope * slope).sqrt() * 0.9;
        smax(smax(d, -0.4 - z, 0.05), smax(-edge, p[0].hypot(y) - RIM + 0.3, 0.1), 0.12)
    };
    o.push(add(Func(cloth, at(xc - half - 0.1, -RIM, -0.5), at(xc + half + 0.1, 2.0, DAIS + 0.6)), 0.0));
    o
}

/// Half width of the train along its length.
fn train_width(t: f64) -> f64 {
    interp(t, &[(0.0, 2.2), (0.3, 2.7), (0.7, 3.0), (1.0, 2.8)])
}

/// Middle line of the train on the dais: from the mantle round to her right and forward, under the hound.
fn train_line() -> Vec<V3> {
    spline(&[at(-2.4, 1.6, 0.0), at(-5.6, 3.2, 0.0), at(-7.9, 0.8, 0.0), at(-7.6, -3.0, 0.0)], 8)
}

/// The train with its border of ermine.
fn train(cfg: &Cfg) -> Vec<Op> {
    let line = train_line();
    let n = line.len();
    let path = line.clone();
    let sheet = move |p: V3| {
        let q = v(p[0], p[1], H);
        let (mut best, mut side, mut t) = (f64::MAX, 0.0, 0.0);
        for (i, w) in path.windows(2).enumerate() {
            let d = w[1] - w[0];
            let u = ((q - w[0]).dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let e = q - (w[0] + d * u);
            if e.len() < best {
                best = e.len();
                side = best * (d[0] * e[1] - d[1] * e[0]).signum();
                t = (i as f64 + u) / (n - 1) as f64;
            }
        }
        // folds run along it and spread toward its end
        let fold = 0.16 * smoothstep(0.0, 0.3, t) * (2.6 * side + 1.2 * t).cos();
        let z = p[2] - H - DAIS;
        smax(smax((z - 0.45 - fold) * 0.9, -0.4 - z, 0.05), smax((best - train_width(t)) * 0.9, p[0].hypot(p[1]) - RIM, 0.1), 0.2)
    };
    let mut o = vec![add(Func(sheet, at(-RIM - 0.1, -6.3, DAIS - 0.5), at(0.5, 7.0, DAIS + 0.8)), 0.25)];

    // border: along the outer side, round the end and back along the inner side
    let z = UP * (DAIS + 0.42);
    let side = |i: usize, s: f64| {
        let d = (line[(i + 1).min(n - 1)] - line[i.saturating_sub(1)]).unit();
        line[i] + d.cross(UP) * (s * train_width(i as f64 / (n - 1) as f64)) + z
    };
    let first = n / 4;
    let mut edge: Vec<V3> = (first..n).step_by(2).map(|i| side(i, 1.0)).collect();
    let (end, d, w) = (line[n - 1] + z, (line[n - 1] - line[n - 2]).unit(), train_width(1.0));
    edge.extend(linspace(75.0, -75.0, 6).map(|a: f64| {
        let (s, c) = a.to_radians().sin_cos();
        end + (d.cross(UP) * s + d * c) * w
    }));
    edge.extend((n / 2..n).rev().step_by(2).map(|i| side(i, -1.0)));
    // not beyond the dais
    for p in &mut edge {
        let r = p[0].hypot(p[1]);
        let k = ((RIM - 0.45) / r).min(1.0);
        *p = v(p[0] * k, p[1] * k, p[2]);
    }
    o.extend(ermine(cfg, &edge, cfg.pick(0.5, 0.58), |_| UP));
    o
}

/// Strip of ermine: a thick soft edge with the black tail tips as notches, for the paint.
fn ermine(cfg: &Cfg, line: &[V3], r: f64, out: impl Fn(V3) -> V3) -> Vec<Op> {
    let mut o = vec![add(curve(line, &[r]), 0.12)];
    if !cfg.fdm {
        let p = spline(line, 5);
        let mut run = 0.0;
        for w in p.windows(2) {
            run += (w[1] - w[0]).len();
            if run > 1.5 {
                run = 0.0;
                let (n, d) = (out(w[1]).unit(), (w[1] - w[0]).unit());
                o.push(sub(Cone(w[1] + n * r - d * 0.25, w[1] + n * (r + 0.04) + d * 0.3, 0.17, 0.09), 0.03));
            }
        }
    }
    o
}

// ---------------------------------------------------------------- throne

/// Lion's head at the end of an arm; it looks to the front.
fn lion(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.25, 0.0], [1.0, 0.6, 1.0]), 0.1), // mane
        add(l.ell([0.0, -0.3, 0.05], [0.68, 0.62, 0.7]), 0.08),
        add(l.ell([0.0, -0.82, -0.2], [0.45, 0.42, 0.36]), 0.1),
    ];
    if !cfg.fdm {
        o.push(add(l.sphere([0.0, -1.18, -0.05], 0.18), 0.05));
        o.push(sub(l.tube(&[[-0.36, -1.02, -0.34], [0.0, -1.27, -0.3], [0.36, -1.02, -0.34]], &[0.08]), 0.03));
        for s in SIDES {
            o.push(sub(l.sphere([s * 0.3, -0.88, 0.25], 0.13), 0.03));
        }
        for a in round(9, 0.35) {
            let (s, c) = a.sin_cos();
            o.push(sub(l.cone([0.68 * s, -0.22, 0.68 * c], [1.1 * s, 0.15, 1.1 * c], 0.09, 0.1), 0.04));
        }
    }
    o
}

fn throne(cfg: &Cfg) -> Vec<Op> {
    let t = throne_frame();
    let mut o = vec![
        // seat with its cushion
        add(t.cuboid([0.0, 0.1, 2.3], [ARM, 2.4, 2.6], 0.15), 0.05),
        add(t.cuboid([0.0, 0.1, 0.2], [ARM + 0.45, 2.75, 0.5], 0.12), 0.05),
        add(t.ell([0.0, -0.1, 4.9], [3.6, 2.4, 0.8]), 0.1),
    ];
    for s in SIDES {
        let x = s * ARM;
        // turned front post, side panel with two openings, arm
        o.push(add(t.cone([x, -2.2, 0.2], [x, -2.2, 7.4], 0.62, 0.62), 0.05));
        for (z, r) in [(1.2, 0.6), (4.9, 0.6), (6.9, 0.55)] {
            o.push(add(hoop(t.p(x, -2.2, z), UP, r, cfg.pick(0.3, 0.4)), 0.06));
        }
        o.push(add(t.cuboid([x, 0.1, 6.1], [0.42, 2.3, 1.5], 0.08), 0.05));
        for y in [-0.75, 1.0] {
            let hole = union![0.1; t.cone([x - 1.0, y, 5.75], [x + 1.0, y, 5.75], 0.5, 0.5), t.cone([x - 1.0, y, 6.35], [x + 1.0, y, 6.35], 0.45, 0.45)];
            o.push(sub(hole, 0.06));
        }
        o.push(add(t.cuboid([x, -0.2, 7.75], [0.68, 2.6, 0.42], 0.25), 0.06));
        o.extend(lion(cfg, &Local(t.p(x, -2.95, 7.85), M3::ID, 1.0)));
        // rear post with a finial
        o.push(add(t.cone([x, 2.5, 0.0], [x, 2.5, 15.6], 0.62, 0.62), 0.05));
        for z in [8.3, 14.9] {
            o.push(add(hoop(t.p(x, 2.5, z), UP, 0.6, cfg.pick(0.3, 0.4)), 0.06));
        }
        o.push(add(t.sphere([x, 2.5, 16.2], 0.88), 0.06));
        o.push(add(t.cone([x, 2.5, 16.8], [x, 2.5, 17.5], 0.45, cfg.pick(0.28, 0.45)), 0.08));
    }

    // back: a panel under a pointed arch, padded in front
    let arch = |x: f64| 15.0 + 2.6 * (1.0 - (x.abs() / ARM)).max(0.0).powf(0.8);
    let pad = cfg.pick(0.16, 0.0);
    let panel = move |p: V3| {
        let q = t.local(p);
        let (x, y, z) = (q[0], q[1] - 2.5, q[2]);
        // buttoned cloth: lozenges between crossing grooves
        let inside = smoothstep(0.75, 1.05, (ARM - x.abs()).min(arch(x) - z).min(z - 5.4));
        let g = |a: f64| (PI * a / 1.7).sin().abs().min(0.5);
        let quilt = pad * inside * (g(x + 0.8 * z) + g(x - 0.8 * z)) * 2.0;
        let front = (-y - 0.42 - if y < 0.0 { quilt } else { 0.0 }) * 0.85;
        smax(smax(front, y - 0.42, 0.05), smax((z - arch(x)) * 0.7, x.abs() - ARM, 0.05).max(-z), 0.1)
    };
    o.push(add(Func(panel, t.p(-ARM, 1.6, 0.0), t.p(ARM, 3.0, 17.8)), 0.04));
    let top: Vec<[f64; 3]> = linspace(-ARM, ARM, 13).map(|x| [x, 2.5, arch(x)]).collect();
    o.push(add(crate::sdf::Tube::new(&world(&t, &top), &[cfg.pick(0.52, 0.6); 13], true), 0.06));
    // a crown at the point of the arch
    let c = [0.0, 2.5, 18.1];
    o.push(add(t.ell(c, [1.0, 0.55, 0.55]), 0.08));
    for x in [-0.8, 0.0, 0.8] {
        let z = 19.4 - 0.35 * x * x;
        o.push(add(t.cone([0.8 * x, 2.5, 18.2], [1.1 * x, 2.5, z], 0.4, cfg.pick(0.28, 0.45)), 0.05));
        o.push(add(t.sphere([1.1 * x, 2.5, z], cfg.pick(0.34, 0.5)), 0.04));
    }
    // her arms on the rear: a shield with a bend, a rose over it
    let y = 2.92;
    let shield = [[0.0, y, 6.8], [-1.7, y, 8.6], [-1.9, y, 11.4], [0.0, y, 11.1], [1.9, y, 11.4], [1.7, y, 8.6], [0.0, y, 6.8]];
    let r = cfg.pick(0.27, 0.4);
    o.push(add(crate::sdf::Tube::new(&world(&t, &shield), &[r; 7], true), 0.05));
    o.push(add(t.tube(&[[-1.5, y, 8.5], [0.0, y, 9.5], [1.6, y, 10.6]], &[1.2 * r]), 0.05));
    for a in round(5, 0.0) {
        o.push(add(t.ell([0.75 * a.sin(), y, 13.2 + 0.75 * a.cos()], [0.52, 0.32, 0.52]), 0.03));
    }
    o.push(add(t.sphere([0.0, y + 0.2, 13.2], 0.38), 0.03));
    o
}

/// Points of a frame as points of the world.
fn world(l: &Local, p: &[[f64; 3]]) -> Vec<V3> {
    p.iter().map(|q| l.p(q[0], q[1], q[2])).collect()
}

// ---------------------------------------------------------------- the queen

/// Dress from hem to neck; she leans forward out of the seat.
fn dress(cfg: &Cfg) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync + 'static> {
    let deep = cfg.pick(0.28, 0.22);
    Gown {
        rows: vec![
            [-0.3, 4.6, 4.3, 0.0, 0.1],
            [1.0, 4.3, 4.0, 0.0, 0.1],
            [4.0, 3.55, 3.2, 0.0, 0.05],
            [7.5, 2.75, 2.35, 0.0, -0.05],
            [9.6, 2.1, 1.7, 0.0, -0.3],
            [11.6, 2.4, 1.85, 0.0, -0.7],
            [13.2, 2.65, 1.75, 0.0, -1.0],
            [14.6, 2.1, 1.45, 0.0, -1.3],
            [15.4, 1.15, 1.15, 0.0, -1.45],
        ],
        folds: move |a: f64, z: f64| {
            // the front panel hangs smooth between the borders
            let side = smoothstep(0.35, 0.7, a.abs());
            deep * smoothstep(9.0, 2.0, z) * side * (10.0 * a.abs() + 0.5 * (3.0 * a).sin()).cos()
        },
        frame: stand(),
    }
}

/// The mantle; it is open in front, and on her left thrown back behind the arm.
fn mantle(cfg: &Cfg) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync + 'static> {
    let deep = cfg.pick(0.3, 0.24);
    Gown {
        rows: vec![
            [-0.3, 5.5, 4.9, -0.7, 0.8],
            [1.5, 5.0, 4.4, -0.55, 0.65],
            [5.0, 4.15, 3.6, -0.3, 0.35],
            [9.0, 3.4, 2.9, 0.0, 0.0],
            [12.0, 3.25, 2.55, 0.0, -0.5],
            [13.8, 3.15, 2.3, 0.0, -0.8],
            [15.0, 2.2, 1.85, 0.0, -1.15],
            [15.7, 1.6, 1.5, 0.0, -1.35],
        ],
        folds: move |a: f64, z: f64| deep * smoothstep(12.5, 4.0, z) * (8.0 * a + 0.6).cos(),
        frame: stand(),
    }
}

/// Angle at which the mantle begins on her right (-1) and her left (1), in degrees.
fn opening(s: f64, z: f64) -> f64 {
    if s < 0.0 {
        interp(z, &[(0.0, 62.0), (5.0, 66.0), (11.0, 78.0), (15.7, 60.0)])
    } else {
        interp(z, &[(0.0, 112.0), (6.0, 124.0), (10.5, 132.0), (13.0, 100.0), (15.7, 60.0)])
    }
}

/// The part of a gown that is left when a wedge in front is taken away.
fn open_gown<F: Fn(f64, f64) -> f64 + Send + Sync + 'static>(g: Gown<F>, open: impl Fn(f64, f64) -> f64 + Send + Sync + 'static) -> impl Prim {
    let (lo, hi) = g.bbox();
    let f = g.frame;
    Func(move |p: V3| {
        let q = f.local(p);
        let a = q[0].atan2(-q[1]);
        let wedge = (open(a.signum(), q[2]).to_radians() - a.abs()).clamp(-1.0, 1.0) * q[0].hypot(q[1]) * 0.8;
        smax(g.at(p), wedge, 0.15)
    }, lo, hi)
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let g = dress(cfg);
    let trim = cfg.pick(0.28, 0.42);
    let mut o = vec![add(dress(cfg), 0.1)];
    for s in SIDES {
        o.push(add(b.ell([s * 0.95, -2.15, 12.1], [0.95, 0.75, 0.95]), 0.6));
        // borders of the overskirt, and the seams that run to the point of the bodice
        o.push(add(curve(&g.line(&[(s * 6.0, 8.3), (s * 14.0, 6.5), (s * 19.0, 3.5), (s * 21.0, 0.3)], 0.05), &[trim]), 0.08));
        o.push(add(curve(&g.line(&[(s * 45.0, 14.2), (s * 32.0, 12.2), (s * 20.0, 10.0), (s * 4.0, 8.2)], 0.06), &[trim]), 0.08));
    }
    // girdle, and its end down the front with a pendant
    o.push(add(g.band(-180.0, 180.0, 9.3, 0.12, cfg.pick(0.36, 0.46)), 0.05));
    let end = g.on(0.0, 4.6, 0.12).0;
    o.push(add(curve(&g.line(&[(0.0, 9.3), (0.0, 7.2), (0.0, 4.6)], 0.12), &[cfg.pick(0.26, 0.42)]), 0.05));
    o.push(add(Ellipsoid(end, v(0.55, 0.42, 0.72), b.r), 0.05));
    if !cfg.fdm {
        for z in [5.6, 6.4, 7.2, 8.0] {
            o.push(add(Sphere(g.on(0.0, z, 0.2).0, 0.34), 0.03));
        }
        // embroidery of the front panel: a vine from side to side
        let vine: Vec<(f64, f64)> = linspace(0.9, 4.0, 11).enumerate().map(|(i, z)| (if i % 2 == 0 { -9.0 } else { 9.0 }, z)).collect();
        o.push(add(curve(&g.line(&vine, 0.0), &[0.17]), 0.04));
        for q in vine {
            o.push(add(Sphere(g.on(1.45 * q.0, q.1, 0.05).0, 0.27), 0.03));
        }
    }
    o.push(add(g.band(-180.0, 180.0, 0.35, 0.02, cfg.pick(0.36, 0.45)), 0.08));
    // tip of a slipper: she has taken a step
    o.push(add(b.ell([-1.1, -4.35, 0.42], [0.72, 0.95, 0.5]), 0.08));

    // mantle with a border of ermine
    let m = mantle(cfg);
    let c = b.p(0.0, 0.0, 8.0);
    let away = move |p: V3| v(p[0] - c[0], p[1] - c[1], 0.0);
    for s in SIDES {
        let zs: &[f64] = if s < 0.0 { &[0.3, 3.0, 6.0, 9.0, 11.5, 13.2] } else { &[0.3, 3.0, 6.0, 8.5, 10.5, 12.2, 13.4] };
        let line = m.line(&zs.iter().map(|&z| (s * (opening(s, z) + 4.0), z)).collect::<Vec<_>>(), -0.15);
        o.extend(ermine(cfg, &line, cfg.pick(0.52, 0.6), away));
    }
    o.push(add(open_gown(m, opening), 0.1));
    o
}

/// Shoulder cape of ermine, closed by a chain with a jewel.
fn cape(cfg: &Cfg) -> Vec<Op> {
    let make = || Gown {
        rows: vec![
            [11.7, 3.75, 2.75, 0.0, -0.55],
            [12.9, 3.65, 2.65, 0.0, -0.75],
            [14.2, 3.1, 2.3, 0.0, -1.0],
            [15.2, 2.05, 1.85, 0.0, -1.25],
            [16.1, 1.5, 1.5, 0.0, -1.5],
        ],
        folds: |a: f64, z: f64| 0.1 * smoothstep(14.5, 12.0, z) * (9.0 * a).cos(),
        frame: stand(),
    };
    let open = |z: f64| interp(z, &[(11.7, 62.0), (13.2, 48.0), (15.0, 34.0), (16.1, 30.0)]);
    let g = make();
    let mut o = vec![add(open_gown(make(), move |_, z| open(z)), 0.08)];
    let r = cfg.pick(0.46, 0.56);
    o.push(add(g.band(open(12.0) + 2.0, 358.0 - open(12.0), 12.0, -0.12, r), 0.1));
    for s in SIDES {
        o.push(add(curve(&g.line(&[12.0, 13.2, 14.4, 15.6].map(|z| (s * (open(z) + 3.0), z)), -0.12), &[r]), 0.1));
    }
    o.push(add(g.band(33.0, 327.0, 15.7, 0.0, r), 0.1));
    if !cfg.fdm {
        // tail tips in rows
        for (k, z) in [12.75, 13.7, 14.6].into_iter().enumerate() {
            for i in 0..12 {
                let a = 66.0 + 20.7 * (i as f64 + 0.5 * (k % 2) as f64);
                let (p, _) = g.on(a, z + 0.25, 0.0);
                o.push(sub(Cone(p, g.on(a, z - 0.3, 0.02).0, 0.1, 0.19), 0.03));
            }
        }
    }
    let d = dress(cfg);
    let hang = d.on(0.0, 13.2, 0.15).0;
    let (a, e) = (g.on(-open(14.2) - 3.0, 14.2, 0.1).0, g.on(open(14.2) + 3.0, 14.2, 0.1).0);
    let mid = |p: V3, deg: f64| mix(p, d.on(deg, 13.5, 0.2).0, 0.75);
    o.push(add(curve(&[a, mid(a, -20.0), hang, mid(e, 20.0), e], &[cfg.pick(0.3, 0.44)]), 0.06));
    for p in [a, e] {
        o.push(add(Sphere(p, cfg.pick(0.55, 0.62)), 0.05));
    }
    o.push(add(Ellipsoid(hang, v(0.62, 0.45, 0.72), stand().r), 0.04));
    o
}

/// Right arm, levelled at the place where the speaker stood.
fn right_arm(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let [x, y, z] = SHOULDER;
    let sh = b.p(-x, y, z);
    let f = v(-0.2, -0.975, 0.03).unit();
    let n = v(0.8, 0.0, -0.6).perp(f); // the palm
    let t = f.cross(n); // toward the thumb
    let c = sh + f * 6.7;
    let mut o = wide_sleeve(cfg, sh, c - f * 1.0, b.dir(-0.8, 0.0, -0.7), 0.58, c - f * 0.3, 1.6, 0.5).0;
    o.push(add(Ellipsoid(c, v(0.8, 0.42, 0.92), M3([t, n, f])), 0.15));
    let r = cfg.pick(0.29, 0.48);
    let q = |a: f64, side: f64, bend: f64| c + f * a + t * side + n * bend;
    // the forefinger
    o.push(add(curve(&[q(0.6, 0.5, 0.0), q(1.5, 0.55, -0.05), q(2.35, 0.55, 0.05)], &[r * 1.12, r * 1.02, r * 0.95]), 0.05));
    let rest: &[f64] = cfg.choose(&[0.02, -0.38, -0.74], &[-0.1, -0.68]);
    for &s in rest {
        // folded into the palm
        o.push(add(curve(&[q(0.65, s, -0.02), q(1.25, s, 0.12), q(1.25, s, 0.68), q(0.55, s, 0.72)], &[r * 1.08, r * 1.05, r, r * 0.95]), 0.04));
    }
    o.push(add(curve(&[q(-0.35, 0.6, 0.15), q(0.3, 0.75, 0.6), q(0.95, 0.2, 0.95)], &[r * 1.3, r * 1.15, r]), 0.08));
    if !cfg.fdm {
        // signet on the forefinger
        o.push(add(hoop(q(1.05, 0.53, -0.02), f, 0.3, 0.16), 0.03));
        o.push(add(Sphere(q(1.05, 0.62, -0.38), 0.27), 0.03));
    }
    o
}

/// Left arm: she pushes herself up on the lion of the throne's arm.
fn left_arm(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), throne_frame());
    let [x, y, z] = SHOULDER;
    let f = v(0.0, -1.0, -0.22).unit();
    let up = UP.perp(f);
    let c = t.p(ARM, -2.55, 9.05);
    let wrist = c - f * 1.05 + up * 0.4;
    let mut o = wide_sleeve(cfg, b.p(x, y, z), wrist, v(0.6, 1.0, 0.1), 0.52, c - f * 0.45 + up * 0.1, 1.6, 0.5).0;
    o.extend(open_hand(cfg, c, f, up * -1.0, 0.95, 0.5, 0.35, true));
    o
}

/// The face of a woman who has heard enough, hair in a net, crown.
fn head(cfg: &Cfg) -> Vec<Op> {
    let (b, l) = (stand(), head_frame());
    let mut o = vec![add(Cone(b.p(0.0, -1.35, 14.6), l.p(0.0, 0.3, -1.2), 1.05, 0.95), 0.25)];
    o.extend(woman(cfg, &l, &Woman {
        look: (-0.05, -0.02),
        brows: [0.24, 0.0],
        nose: (0.62, 0.25),
        broad: 1.0,
        mouth: [[-0.55, -1.96, -1.5], [-0.2, -2.12, -1.34], [0.2, -2.12, -1.34], [0.55, -1.96, -1.5]],
    }));
    o.extend(combed(cfg, &l, [0.0, 2.1, -0.7], 92.0));
    o.push(add(l.ell([0.0, 2.35, -0.6], [1.35, 1.05, 1.2]), 0.12));
    if !cfg.fdm {
        // net over the knot of hair
        for a in [-40.0, 40.0f64] {
            for d in [-0.62, 0.0, 0.62] {
                let (s, c) = a.to_radians().sin_cos();
                let line: Vec<[f64; 3]> = linspace(-1.1, 1.1, 7)
                    .map(|u| {
                        let (x, z) = (u * c - d * s, u * s + d * c);
                        [x, 2.35 + 1.05 * (1.0 - (x / 1.35).powi(2) - (z / 1.2).powi(2)).max(0.0).sqrt(), z - 0.6]
                    })
                    .collect();
                o.push(sub(l.tube(&line, &[0.09]), 0.04));
            }
        }
        for s in SIDES {
            // lines from the nose to the corners of the mouth, and under the eyes
            o.push(sub(l.tube(&[[s * 0.42, -2.08, -0.72], [s * 0.66, -1.98, -1.05], [s * 0.76, -1.86, -1.4]], &[0.07]), 0.05));
            o.push(sub(l.tube(&[[s * 0.42, -2.0, -0.42], [s * 0.75, -1.98, -0.5], [s * 1.05, -1.85, -0.4]], &[0.06]), 0.05));
        }
    }
    for s in SIDES {
        // ear drops, against the jaw
        o.push(add(l.ell([s * 1.62, -0.55, -1.3], [cfg.pick(0.3, 0.44), cfg.pick(0.32, 0.44), 0.45]), 0.05));
    }

    // crown: a band with a velvet cap, eight points with a ball on each
    let k = Local(l.p(0.0, 0.25, 1.65), l.r * rot(-5.0, 0.0, 0.0), 0.95);
    o.push(add(k.disc([0.0, 0.0, -0.1], [0.0, 0.0, 1.0], 2.12, 2.25, 0.1), 0.04));
    o.push(add(k.ell([0.0, 0.0, 0.95], [1.75, 1.75, 1.25]), 0.08));
    for z in [0.02, 0.88] {
        o.push(add(hoop(k.p(0.0, 0.0, z), k.dir(0.0, 0.0, 1.0), 2.05 + 0.06 * z, cfg.pick(0.27, 0.36)), 0.04));
    }
    let n = cfg.choose(8, 6);
    let r = cfg.pick(0.34, 0.5);
    for (i, a) in round(n, 0.0).enumerate() {
        let (s, c) = a.sin_cos();
        let high = if i % 2 == 0 { 2.35 } else { 1.85 };
        o.push(add(k.cone([2.0 * s, -2.0 * c, 0.8], [2.2 * s, -2.2 * c, high], cfg.pick(0.52, 0.6), cfg.pick(0.27, 0.45)), 0.05));
        o.push(add(k.sphere([2.22 * s, -2.22 * c, high + 0.12], r), 0.04));
        if !cfg.fdm {
            // stones on the band
            o.push(add(k.ell_r([2.2 * s, -2.2 * c, 0.45], [0.3, 0.24, 0.26], rot(0.0, 0.0, a.to_degrees())), 0.03));
        }
    }
    o
}

// ---------------------------------------------------------------- hound and hat

/// The hound asleep, its chin on the scepter, which it holds between its forepaws.
fn hound(cfg: &Cfg) -> Vec<Op> {
    let k = hound_frame();
    let mut o = vec![
        add(union![0.7; k.ell([-1.4, 0.0, 1.45], [1.6, 1.35, 1.45]), k.ell([0.6, -0.1, 1.3], [2.1, 1.15, 1.2]), k.ell([2.1, 0.3, 1.25], [1.45, 1.45, 1.3])], 0.1),
        add(k.cone([-2.2, 0.0, 1.9], [-3.3, 0.15, 2.3], 1.05, 0.8), 0.35),
        // hind leg folded at the side, the tail round it
        add(k.ell([1.9, 1.15, 1.1], [1.2, 0.72, 1.0]), 0.2),
        add(k.tube(&[[2.6, 1.5, 0.65], [1.3, 2.0, 0.5], [0.1, 2.1, 0.42]], &[0.62, 0.48, cfg.pick(0.44, 0.52)]), 0.12),
        add(k.tube(&[[3.2, 0.2, 0.9], [3.6, 1.6, 0.5], [2.5, 2.75, 0.45], [1.0, 3.0, 0.42]], &[0.5, 0.45, cfg.pick(0.38, 0.5), cfg.pick(0.29, 0.48)]), 0.12),
        // forelegs
        add(k.tube(&[[-1.9, 0.95, 0.9], [-3.0, 1.35, 0.5], [-4.7, 1.0, 0.45]], &[0.65, 0.48, 0.5]), 0.12),
        add(k.tube(&[[-2.0, -0.8, 0.9], [-3.1, -0.95, 0.5], [-4.8, -0.6, 0.45]], &[0.65, 0.48, 0.5]), 0.12),
        // collar
        add(hoop(k.p(-2.85, 0.1, 2.12), k.dir(-0.93, 0.13, 0.34), 0.9, cfg.pick(0.3, 0.42)), 0.05),
    ];
    if !cfg.fdm {
        for y in [1.0, -0.6] {
            for d in [-0.17, 0.17] {
                o.push(sub(k.cone([-4.75, y + d, 0.75], [-5.35, y + d, 0.4], 0.08, 0.08), 0.04)); // toes
            }
        }
        for x in [-1.3, -0.7, -0.1] {
            // ribs
            o.push(sub(k.tube(&[[x, 0.85, 2.35], [x + 0.2, 1.32, 1.6], [x + 0.15, 1.3, 1.0]], &[0.08, 0.12, 0.08]), 0.12));
        }
    }
    let l = Local(k.p(-3.85, 0.25, 2.3), k.r * rot(4.0, 5.0, -106.0), 0.95);
    o.push(add(l.ell([0.0, 0.0, 0.1], [0.98, 1.15, 0.88]), 0.2));
    o.push(add(l.cone([0.0, -0.7, -0.15], [0.0, -2.05, -0.38], 0.66, 0.46), 0.2));
    o.push(add(l.sphere([0.0, -2.48, -0.22], cfg.pick(0.25, 0.36)), 0.06));
    for s in SIDES {
        o.push(add(l.ell_r([s * 0.98, 0.35, -0.12], [cfg.pick(0.32, 0.5), 0.6, 0.88], rot(-14.0, -s * 14.0, 0.0)), 0.1));
        if !cfg.fdm {
            o.push(sub(l.tube(&[[s * 0.4, -1.02, 0.36], [s * 0.66, -0.82, 0.2], [s * 0.84, -0.5, 0.34]], &[0.1]), 0.03)); // shut eye
            o.push(sub(l.tube(&[[s * 0.46, -1.0, -0.5], [s * 0.42, -1.7, -0.52], [s * 0.2, -2.35, -0.5]], &[0.08]), 0.03)); // mouth
        }
    }

    // scepter across the forepaws
    let (a, e) = (k.p(-4.0, -2.0, 1.2), k.p(-4.4, 2.3, 0.95));
    let d = (e - a).unit();
    let r = cfg.r_haft(0.45);
    o.push(add(Cone(a, e, r, r), 0.05));
    o.push(add(Sphere(a, cfg.pick(0.62, 0.72)), 0.05));
    for u in [0.12, 0.8] {
        o.push(add(hoop(mix(a, e, u), d, r, cfg.pick(0.27, 0.36)), 0.05));
    }
    let orb = e + d * 0.35 - UP * 0.05;
    o.push(add(Sphere(orb, 0.88), 0.05));
    o.push(add(hoop(orb, d, 0.8, cfg.pick(0.25, 0.32)), 0.04));
    o
}

/// The speaker's hat, dropped at the foot of the dais, its plume over the tiles.
fn hat(cfg: &Cfg) -> Vec<Op> {
    let h = Local(at(5.45, -8.25, 0.7), rot(0.0, 0.0, -10.0), 1.0);
    let th = cfg.pick(0.32, 0.45);
    let brim = move |p: V3| {
        let q = h.local(p);
        let (r, a) = (q[0].hypot(q[1]), q[0].atan2(-q[1]));
        // turned up on one side
        let z = 0.75 * (r / 1.85).powi(3) * (0.5 - 0.5 * (a - 0.6).cos()).powi(2);
        smax(((q[2] - z).abs() - th) * 0.75, r - 1.85, 0.15)
    };
    let e = v(2.0, 2.0, 0.6);
    let mut o = vec![
        add(Func(brim, h.c - e, h.c + e + UP * 0.8), 0.05),
        // it lies flat: filled under the brim
        add(h.disc([0.0, 0.0, -0.7], [0.0, 0.0, 0.1], 1.45, 1.45, 0.05), 0.1),
        add(union![0.3; h.disc([0.0, 0.0, 0.0], [0.0, 0.05, 1.35], 1.12, 0.98, 0.25), h.ell([0.0, 0.05, 1.35], [0.95, 0.95, 0.35])], 0.1),
        sub(h.ell([0.0, 0.05, 1.98], [0.4, 0.85, 0.42]), 0.12),
        add(hoop(h.p(0.0, 0.0, 0.42), UP, 1.02, cfg.pick(0.28, 0.38)), 0.05),
    ];
    let plume = [[-0.95, 0.1, 0.65], [-1.2, -0.7, 1.45], [-0.7, -1.75, 1.35], [0.3, -2.05, 0.1]];
    o.push(add(h.tube(&plume, &[cfg.pick(0.34, 0.5), 0.56, 0.6, cfg.pick(0.32, 0.5)]), 0.08));
    if !cfg.fdm {
        let quill = plume.map(|q| [q[0] - 0.12, q[1] - 0.1, q[2] + 0.52]);
        o.push(sub(h.tube(&quill, &[0.1]), 0.04));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor(cfg)];
    ops.extend(dais(cfg));
    ops.extend(throne(cfg));
    ops.extend(train(cfg));
    ops.extend(clothes(cfg));
    ops.extend(right_arm(cfg));
    ops.extend(left_arm(cfg));
    ops.extend(cape(cfg));
    ops.extend(head(cfg));
    ops.extend(hound(cfg));
    ops.extend(hat(cfg));
    let crown = head_frame().p(0.0, 0.25, 1.65 + 0.95 * 2.8)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.112), DIAM)?, &[("crown", crown)])
}
