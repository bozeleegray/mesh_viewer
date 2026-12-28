//! Carpenter (#1710), Medium NPC, 25 mm base: she leans into the stroke and planes a door plank, one long shaving curling
//! off the blade and down to the floor. A woodpecker has started on the other end of the plank and is not going to move;
//! the plane has stopped a hand short of its beak, and she gives it the look.
//! The plank lies along x. She stands behind it, turned toward her left, where the stroke goes (+x).
use crate::bases::base_dims;
use crate::geom::{linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::bands::{sweep, Section};
use crate::kits::folk::*;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere, Tube};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// Boards of the workshop floor, above the base top.
const FLOOR: f64 = 0.35;
/// Center line, top, half width and half length of the plank.
const PLANK_Y: f64 = -4.2;
const PLANK: f64 = 8.8;
const WIDE: f64 = 1.9;
const LONG: f64 = 10.3;
/// Middle of the plane; what lies behind its iron is finished.
const PLANE_X: f64 = 2.2;
/// Where the beak goes in.
const PECK: f64 = 6.5;
const SIDES: [f64; 2] = [-1.0, 1.0];

fn stand() -> Local {
    Local(at(-2.0, 3.6, FLOOR), rot(0.0, 0.0, 48.0), 1.0)
}

/// Trunk: bent forward over the plank, the left shoulder ahead. Heights in it are those of an upright figure.
fn trunk() -> Local {
    let b = stand();
    let m = b.1 * rot(0.0, 0.0, -14.0) * rot(30.0, 0.0, 0.0);
    Local(b.p(0.0, 0.0, 9.8) - m * v(0.0, 0.0, 10.5), m, 1.0)
}

/// The plane: toe toward +x, z = 0 on the wood.
fn plane_frame() -> Local {
    Local(at(PLANE_X, PLANK_Y, PLANK), M3::ID, 1.0)
}

/// Middle of the grips on the plane: tote (right hand) and horn (left hand).
fn holds() -> [V3; 2] {
    let l = plane_frame();
    [l.p(-2.3, 0.0, 2.65), l.p(2.55, 0.0, 2.65)]
}

fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.7, 19.3), rot(23.0, 4.0, 40.0), 0.98)
}

fn floorboards(cfg: &Cfg) -> Op {
    let gap = cfg.pick(0.16, 0.24);
    ground(base_dims(DIAM).2, 1.0, move |x, y| {
        let row = (y / 3.1).floor();
        let edge = |a: f64, w: f64| { let q = modulo(a, w); q.min(w - q) };
        // staggered butt joints
        let joint = edge(y, 3.1).min(edge(x + 5.3 * modulo(row, 2.0) + 1.7 * row, 13.0));
        let grain = 0.03 * (5.5 * y + 0.6 * (0.7 * x + 2.0 * row).sin()).sin();
        FLOOR + grain - 0.28 * (1.0 - joint / gap).clamp(0.0, 1.0)
    })
}

/// The door plank: planed bright behind the iron, rough and a shaving higher in front of it.
fn plank(cfg: &Cfg) -> Vec<Op> {
    let c = at(0.0, PLANK_Y, PLANK - 0.48);
    let e = v(LONG, WIDE, 0.48);
    let rough = cfg.pick(0.09, 0.12);
    let knots = [(-7.2, 0.5), (-1.4, -0.9), (8.3, 1.0)];
    let f = move |p: V3| {
        let q = p - c;
        // grain that runs round the knots
        let mut y = q[1] + 0.22 * (0.55 * q[0]).sin();
        let mut ring = 0.0;
        for (kx, ky) in knots {
            let (dx, dy) = (q[0] - kx, q[1] - ky);
            let near = (-(dx * dx / 2.6 + dy * dy / 0.5)).exp();
            y += 0.45 * near * dy.signum();
            ring += (-(dx * dx / 0.2 + dy * dy / 0.1)).exp();
        }
        let lines = 0.5 + 0.5 * (7.0 * y).sin();
        let ahead = ((q[0] - PLANE_X) / 0.4).clamp(0.0, 1.0);
        let top = e[2] - (1.0 - ahead) * 0.12 - rough * lines * (0.35 + 0.65 * ahead) + 0.06 * ring;
        let side = q[1].abs() - e[1] + 0.05 * (9.0 * q[2] + 0.4 * q[0]).sin();
        smax(smax(q[2] - top, -e[2] - q[2], 0.05), smax(side, q[0].abs() - e[0], 0.08), 0.1) * 0.85
    };
    let m = e + V3::splat(0.3);
    let mut o = vec![add(Func(f, c - m, c + m), 0.0)];
    // the row of holes is getting longer
    for (x, y) in [(7.0, -1.35), (7.15, -0.65), (6.9, 0.65), (7.1, 1.35)] {
        o.push(sub(Sphere(at(x, PLANK_Y + y, PLANK + 0.02), cfg.pick(0.27, 0.34)), 0.04));
    }
    o
}

/// Sawhorses under both ends and the clamp that holds the plank to the left one.
fn trestles(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let r = cfg.pick(0.5, 0.6);
    let under = PLANK - 0.96;
    for x in [-6.6, 6.6] {
        let l = Local(at(x, PLANK_Y, 0.0), M3::ID, 1.0);
        o.push(add(l.cuboid([0.0, 0.0, under - 0.5], [0.62, 2.15, 0.6], 0.1), 0.02));
        for sy in SIDES {
            for sx in SIDES {
                o.push(add(l.cone([sx * 0.35, sy * 1.35, under - 0.6], [sx * 1.25, sy * 2.2, FLOOR - 0.1], r, r), 0.05));
            }
            // spreader between the legs of a pair
            o.push(add(l.cone([-0.95, sy * 1.92, 2.7], [0.95, sy * 1.92, 2.7], r * 0.85, r * 0.85), 0.05));
        }
        o.push(add(l.cone([0.0, -1.92, 2.7], [0.0, 1.92, 2.7], r * 0.85, r * 0.85), 0.05));
    }
    let l = Local(at(-6.6, PLANK_Y, 0.0), M3::ID, 1.0);
    let t = cfg.pick(0.42, 0.52);
    // iron bow: over the edge, down the front, back under the beam
    for w in [[[0.0, -0.7, PLANK + 0.3], [0.0, -2.6, PLANK + 0.3]], [[0.0, -2.6, PLANK + 0.3], [0.0, -2.6, 5.4]], [[0.0, -2.6, 5.4], [0.0, -1.0, 5.4]]] {
        o.push(add(l.cone(w[0], w[1], t, t), 0.06));
    }
    o.push(add(Disc(l.p(0.0, -0.8, PLANK - 0.2), l.p(0.0, -0.8, PLANK + 0.45), 0.62, 0.1), 0.05));
    o.push(add(l.cone([0.0, -1.1, 4.1], [0.0, -1.1, under - 0.9], t * 0.9, t * 0.9), 0.05)); // screw
    o.push(add(Disc(l.p(0.0, -1.1, under - 1.45), l.p(0.0, -1.1, under - 0.95), 0.62, 0.1), 0.05));
    o.push(add(l.cone([-0.95, -1.1, 4.1], [0.95, -1.1, 4.1], cfg.r_feature(0.32), cfg.r_feature(0.32)), 0.05));
    if !cfg.fdm {
        for z in linspace(4.7, 5.0, 2).chain(linspace(5.9, 6.2, 2)) {
            o.push(add(hoop(l.p(0.0, -1.1, z), UP, t * 0.9, 0.09), 0.03)); // thread
        }
    }
    o
}

/// Wooden jack plane: stock, iron with its wedge, tote and horn.
fn plane(cfg: &Cfg) -> Vec<Op> {
    let l = plane_frame();
    let rh = cfg.pick(0.5, 0.56);
    let lean = rot(0.0, -25.0, 0.0);
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 0.6], [3.2, 0.86, 0.75], 0.14), 0.0),
        sub(l.cuboid([0.62, 0.0, 1.35], [0.42, 0.6, 0.45], 0.08), 0.04), // throat
        add(Cuboid(l.p(-0.02, 0.0, 1.85), v(cfg.pick(0.3, 0.5), 0.6, 1.15), 0.08, lean), 0.03),
        add(Cuboid(l.p(-0.4, 0.0, 1.6), v(0.3, 0.46, 0.8), 0.1, lean), 0.03),
    ];
    for h in holds() {
        o.push(add(Cone(h - UP * 1.6, h + UP * 1.2, rh * 1.15, rh), 0.12));
        o.push(add(Sphere(h + UP * 1.45, rh * 1.35), 0.12));
    }
    if !cfg.fdm {
        // a line scored along the stock, the maker's stamp on the toe
        for s in SIDES {
            o.push(sub(l.cone([-2.8, s * 0.88, 1.0], [2.8, s * 0.88, 1.0], 0.07, 0.07), 0.03));
        }
        o.push(sub(l.cuboid([3.22, 0.0, 0.7], [0.08, 0.38, 0.2], 0.03), 0.02));
    }
    o
}

/// The shaving: out of the throat, over the front edge and down to the floor in loops, always curling the same way.
fn shaving(cfg: &Cfg) -> Vec<Op> {
    let l = plane_frame();
    let (w, t) = (0.5, cfg.pick(0.31, 0.5));
    let turns = 4.25;
    let r = 1.15;
    let (from, to) = (at(PLANE_X + 0.45, -7.5, 9.7), at(PLANE_X - 5.1, -7.5, FLOOR + r + 0.12));
    let n = (turns * 18.0) as usize;
    let mut line = spline(&[l.p(0.6, -0.1, 1.0), l.p(0.6, -0.6, 2.1), l.p(0.55, -1.9, 2.75), l.p(0.5, -3.5, 2.5), from - v(0.0, r, 0.0)], 6);
    line.pop();
    line.extend(linspace(0.0, 1.0, n + 1).map(|u| {
        let (s, c) = (u * turns * TAU).sin_cos();
        mix(from, to, u) - v(0.0, c, s) * r
    }));
    let k = line.len();
    let places: Vec<Section> = (0..k)
        .map(|i| {
            let d = (line[(i + 1).min(k - 1)] - line[i.saturating_sub(1)]).unit();
            let side = v(1.0, 0.0, 0.0).perp(d).unit();
            Section { at: line[i], side, normal: d.cross(side), w, t }
        })
        .collect();
    sweep(&places, 7).into_iter().map(|p| add(p, 0.02)).collect()
}

/// Woodpecker on the end of the plank, facing the plane, its beak in the wood.
fn woodpecker(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(9.0, PLANK_Y, PLANK), rot(0.0, 0.0, -90.0), 1.0);
    let beak = 9.0 - PECK; // along -y of its frame
    let mut o = vec![
        add(union![0.6; l.ell_r([0.0, 0.25, 1.7], [0.98, 0.95, 1.6], rot(24.0, 0.0, 0.0)), l.sphere([0.0, -0.85, 2.75], 0.78)], 0.05),
        // stiff tail, propped on the wood
        add(l.cone([0.0, 0.7, 0.75], [0.0, 1.45, 0.1], 0.62, 0.42), 0.15),
        // head, crest swept back, chisel of a beak
        add(l.ell_r([0.0, -1.25, 2.85], [0.78, 0.98, 0.8], rot(30.0, 0.0, 0.0)), 0.12),
        add(l.tube(&[[0.0, -1.55, 3.4], [0.0, -0.75, 3.85], [0.0, 0.1, 3.95]], &[0.45, 0.5, cfg.pick(0.28, 0.5)]), 0.12),
        add(l.tube(&[[0.0, -1.1, 3.45], [0.0, -0.3, 3.55], [0.0, 0.35, 3.45]], &[0.42, 0.42, cfg.pick(0.27, 0.5)]), 0.1),
        add(l.cone([0.0, -1.8, 2.35], [0.0, -beak, 0.0], 0.46, cfg.pick(0.27, 0.5)), 0.08),
    ];
    for s in SIDES {
        // folded wings, the tips crossed over the tail
        o.push(add(l.ell_r([s * 0.78, 0.5, 1.75], [cfg.pick(0.36, 0.45), 0.72, 1.5], rot(30.0, 0.0, s * 10.0)), 0.06));
        o.push(add(l.cone([s * 0.65, 0.95, 1.0], [s * 0.2, 1.6, 0.4], 0.4, cfg.pick(0.3, 0.5)), 0.08));
        // legs and toes gripping the edge of a grain line
        o.push(add(l.cone([s * 0.5, -0.15, 0.7], [s * 0.6, -0.4, 0.1], cfg.pick(0.36, 0.5), cfg.pick(0.32, 0.5)), 0.08));
        for x in cfg.choose(vec![-0.28, 0.28], vec![0.0]) {
            o.push(add(l.cone([s * 0.6, -0.4, 0.08], [s * 0.6 + x, -1.05, 0.06], cfg.pick(0.27, 0.5), cfg.pick(0.25, 0.5)), 0.05));
        }
        o.push(add(l.sphere([s * 0.6, -1.6, 2.98], cfg.pick(0.24, 0.36)), 0.03));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.8, -1.68, 3.0], 0.09), 0.02));
            // stripe from the beak down the cheek, bars across the wing
            o.push(sub(l.tube(&[[s * 0.5, -1.9, 2.3], [s * 0.76, -1.3, 2.35], [s * 0.72, -0.7, 2.3]], &[0.09]), 0.05));
            for (y, z) in [(0.1, 2.45), (0.4, 1.95), (0.7, 1.45)] {
                o.push(sub(l.tube(&[[s * 1.08, y - 0.5, z - 0.2], [s * 1.2, y, z], [s * 0.98, y + 0.5, z + 0.2]], &[0.1]), 0.05));
            }
        }
    }
    o
}

fn legs(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let mut o = vec![add(union![0.8; b.ell([0.0, 0.15, 9.2], [2.5, 2.1, 1.75]), b.ell([0.0, 0.7, 8.9], [2.3, 1.9, 1.5])], 0.1)];
    // left foot forward under the plank side, right leg stretched back: the push comes from there
    for (s, ankle, toe) in [(1.0, [1.9, -3.1], [0.2, -1.0]), (-1.0, [-1.9, 3.7], [-0.55, -1.0])] {
        let (hip, a) = (b.p(s * 1.3, 0.1, 9.2), b.p(ankle[0], ankle[1], 1.15));
        let (k, a) = two_bone(hip, a, 4.75, 4.75, b.dir(s * 0.25, -1.0, 0.0));
        let d = (a - k).unit();
        let top = mix(k, a, 0.42);
        o.push(add(union![0.5; Cone(hip, k, 1.6, 1.18), Cone(k, a, 1.18, 0.98)], 0.35));
        // boots with a turned-down top
        o.push(add(Cone(top, a, 1.32, 1.0), 0.08));
        for z in [0.1, 0.55] {
            o.push(add(hoop(top + d * z, d, 1.18, cfg.pick(0.34, 0.44)), 0.08));
        }
        o.extend(shoe(a, b.dir(toe[0], toe[1], 0.0), 0.98));
        if !cfg.fdm {
            // creases behind the knee
            let back = b.dir(0.0, 1.0, 0.1);
            for z in [-0.5, 0.35] {
                let c = k + d * z + back * 0.95;
                let x = b.dir(1.0, 0.0, 0.0);
                o.push(sub(curve(&[c - x * 0.9 - back * 0.45, c + back * 0.2, c + x * 0.9 - back * 0.45], &[0.08, 0.13, 0.08]), 0.12));
            }
        }
    }
    o
}

/// Shirt, leather apron, and what she carries on it.
fn clothes(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let mut o = Vec::new();
    let shirt = Gown {
        rows: vec![[9.6, 2.45, 2.0, 0.0, 0.1], [11.3, 2.2, 1.85, 0.0, 0.0], [13.3, 2.6, 2.05, 0.0, 0.0], [15.2, 2.8, 1.85, 0.0, 0.2], [16.6, 1.95, 1.4, 0.0, 0.25], [17.5, 1.1, 1.05, 0.0, 0.15]],
        folds: |a: f64, z: f64| 0.09 * ((13.5 - z) / 2.5).clamp(0.0, 1.0) * (10.0 * a + 1.5 * (2.0 * a).sin()).cos(),
        frame: t,
    };
    o.push(add(shirt, 0.35));
    for s in SIDES {
        o.push(add(t.ell([s * 1.05, -1.4, 13.4], [1.15, 0.95, 1.15]), 0.5));
        // open collar
        o.push(add(t.tube(&[[0.0, 1.1, 17.1], [s * 1.15, 0.5, 17.1], [s * 0.95, -0.85, 16.6], [s * 0.25, -1.55, 15.9]], &[cfg.pick(0.34, 0.46)]), 0.1));
    }

    // skirt of the apron: hangs straight from the bent waist, pushed out by the forward knee, open behind
    let apron = Gown {
        rows: vec![[3.6, 3.5, 4.8, 0.0, 0.1], [6.0, 3.35, 4.65, 0.0, 0.1], [8.2, 2.95, 3.6, 0.0, 0.1], [10.0, 2.6, 2.5, 0.0, 0.0], [10.9, 2.45, 2.3, 0.0, -0.1]],
        folds: |a: f64, z: f64| {
            let low = ((9.0 - z) / 3.0).clamp(0.0, 1.0);
            low * (1.05 * (-((a - 0.55) / 0.5).powi(2)).exp() + 0.12 * (6.0 * a + 0.8).cos())
        },
        frame: b,
    };
    let half = |z: f64| interp(z, &[(3.6, 3.1), (8.0, 2.75), (10.9, 2.1)]);
    let front = Func(move |p: V3| {
        let q = b.1.inv(p - b.0);
        let side = (q[0] - 0.3 * ((9.0 - q[2]) / 3.0).clamp(0.0, 1.0)).abs() - half(q[2]);
        // hollow below the lap
        let inner = ((q[0] / 2.65).hypot(q[1] / 3.9) - 1.0) * 2.6 + 1.2 * (q[2] - 6.2).max(0.0);
        side.max(q[1] + 0.8).max(-inner)
    }, b.0 - v(6.5, 6.5, 0.0), b.0 + v(6.5, 6.5, 12.0));
    let bib = Gown {
        rows: vec![[10.3, 2.55, 2.25, 0.0, 0.0], [11.4, 2.45, 2.2, 0.0, 0.0], [13.3, 2.85, 2.75, 0.0, 0.0], [14.4, 2.85, 2.6, 0.0, 0.0], [15.1, 2.75, 2.2, 0.0, 0.0]],
        folds: |_, _| 0.0,
        frame: t,
    };
    let top = Func(move |p: V3| {
        let q = t.1.inv(p - t.0);
        (q[0].abs() - interp(q[2], &[(10.8, 2.0), (15.1, 1.5)])).max(q[1] + 0.8)
    }, t.p(0.0, 0.0, 12.7) - V3::splat(5.0), t.p(0.0, 0.0, 12.7) + V3::splat(5.0));
    let seam = cfg.pick(0.3, 0.44);
    let edge = bib.line(&[(-31.0, 14.85), (0.0, 14.9), (31.0, 14.85)], 0.0);
    let hem: Vec<V3> = linspace(-34.0, 38.0, 13).map(|a| apron.on(a, 3.8, 0.0).0).collect();
    let string = bib.band(-180.0, 180.0, 10.95, 0.0, cfg.pick(0.34, 0.48));
    let pocket = [apron.line(&[(-34.0, 7.4), (-31.0, 5.3), (-20.0, 4.9), (-6.0, 5.0), (-3.0, 7.2)], 0.0), linspace(-34.0, -3.0, 6).map(|a| apron.on(a, 7.3, 0.05).0).collect()];
    let (rule, n) = apron.on(-20.0, 7.5, 0.25);
    o.push(add(Clip(apron, front, 0.12), 0.05));
    o.push(add(Clip(bib, top, 0.12), 0.05));
    for line in [&edge, &hem] {
        o.push(add(curve(line, &[seam]), 0.08));
    }
    o.push(add(string, 0.08));
    for line in &pocket {
        o.push(add(curve(line, &[cfg.pick(0.24, 0.36)]), 0.06));
    }
    for s in SIDES {
        // straps to the back of the neck, bow over the string
        let r = cfg.pick(0.32, 0.48);
        o.push(add(t.tube(&[[s * 1.3, -1.95, 14.9], [s * 1.6, -1.0, 16.5], [s * 1.3, 0.9, 16.95], [0.0, 1.5, 16.6]], &[r]), 0.12));
        o.push(add(t.tube(&[[0.0, 2.05, 10.95], [s * 1.0, 2.6, 11.7], [s * 1.7, 2.45, 11.0], [s * 0.9, 2.35, 10.6], [0.0, 2.05, 10.95]], &[r]), 0.06));
        o.push(add(t.tube(&[[0.0, 2.05, 10.95], [s * 0.6, 2.55, 9.8], [s * 0.95, 2.6, 8.6]], &[cfg.pick(0.35, 0.5)]), 0.08));
    }

    // folding rule in the pocket: two leaves together, the third half open
    let across = UP.cross(n).unit();
    let up = (UP + n * 0.12).unit();
    let leaf = |c: V3, turn: f64| {
        let d = up * turn.to_radians().cos() + across * turn.to_radians().sin();
        let y = n.perp(d).unit();
        Cuboid(c + d * 1.15, v(0.4, cfg.pick(0.3, 0.5), 1.35), 0.08, M3([y.cross(d), y, d]))
    };
    let joint = rule + up * 1.6;
    o.push(add(leaf(rule - up * 0.8, 0.0), 0.05));
    o.push(add(leaf(joint, -58.0), 0.03));
    o.push(add(Sphere(joint + n * 0.12, cfg.pick(0.42, 0.55)), 0.04));

    // mallet through a loop at her right hip
    let m = Local(b.p(-3.15, 0.4, 9.2), b.1 * rot(0.0, 6.0, 8.0), 1.0);
    o.push(add(m.cuboid([0.0, 0.0, 0.0], [0.72, 1.3, 0.8], 0.14), 0.04));
    o.push(add(m.cone([0.0, 0.0, 1.1], [0.0, 0.0, -3.9], cfg.r_haft(0.45), cfg.r_haft(0.5)), 0.05));
    o.push(add(hoop(m.p(0.0, 0.0, -1.15), m.dir(0.0, 0.0, 1.0), 0.6, cfg.pick(0.3, 0.42)), 0.06));
    o.push(add(m.tube(&[[0.45, -0.35, -1.15], [0.6, -0.4, 0.2], [0.75, -0.35, 1.1]], &[cfg.pick(0.32, 0.45)]), 0.08));
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let mut o = Vec::new();
    let [tote, horn] = holds();
    // right: elbow up behind the push; left: pressing the toe down
    for (s, hand, pole) in [(-1.0, tote, b.dir(-0.8, 0.9, 0.1)), (1.0, horn, b.dir(0.9, 0.3, -0.4))] {
        let sh = t.p(s * 2.6, 0.15, 15.2);
        let out = (sh - hand).perp(UP).unit();
        let (e, w) = two_bone(sh, hand + out * 1.4 + UP * 0.1, 4.0, 3.9, pole);
        o.extend(sleeved(cfg, sh, e, w, 0.92));
        o.push(add(Cone(w - (w - e).unit() * 0.3, hand + out * 0.9, 0.62, 0.62), 0.15));
        o.extend(grip(cfg, hand, UP, out, cfg.pick(0.5, 0.56), 1.02, 1.0));
    }
    o
}

/// Lips pressed together, one eyebrow up, eyes on the bird; hair pinned up, pencil behind the right ear.
fn head(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let mut o = vec![
        add(Cone(t.p(0.0, 0.25, 16.5), l.p(0.0, 0.4, -1.1), 1.1, 1.02), 0.3),
        add(l.ell([0.0, 0.1, 0.35], [1.85, 2.0, 2.0]), 0.1),
        add(l.ell([0.0, -0.65, -0.8], [1.48, 1.35, 1.42]), 0.5),
        add(l.ell([0.0, -1.42, -1.88], [0.6, 0.52, 0.42]), 0.35),
        add(l.ell([0.0, -1.62, -1.35], [0.72, 0.42, 0.45]), 0.2),
    ];
    for s in SIDES {
        o.push(add(l.ell([s * 1.0, -1.4, -0.68], [0.56, 0.5, 0.46]), 0.25)); // cheeks
        o.push(sub(l.ell([s * 0.72, -2.15, 0.1], [0.46, 0.32, 0.3]), 0.2));
        o.push(add(l.ell_r([s * 0.72, -1.68, 0.06], [0.42, 0.32, 0.3], rot(0.0, -s * 6.0, s * 14.0)), 0.03));
        o.push(add(l.tube(&[[s * 0.28, -2.0, 0.16], [s * 0.7, -2.06, 0.4], [s * 1.2, -1.75, 0.2]], &[cfg.pick(0.14, 0.24)]), 0.05));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.72 + 0.15, -2.0, 0.02], 0.14), 0.03));
        }
        // left eyebrow up, right one down
        let z = if s > 0.0 { 0.3 } else { 0.0 };
        o.push(add(l.tube(&[[s * 0.3, -2.03, 0.62 + z * 0.6], [s * 0.8, -2.0, 0.84 + z], [s * 1.38, -1.6, 0.6 + z * 0.8]], &[cfg.pick(0.18, 0.27), cfg.pick(0.14, 0.25)]), 0.08));
        o.push(add(l.sphere([s * 0.24, -2.14, -0.55], 0.19), 0.1));
        o.push(add(l.ell([s * 1.88, 0.1, -0.2], [cfg.pick(0.3, 0.42), 0.45, 0.6]), 0.1));
        if !cfg.fdm {
            o.push(sub(l.ell([s * 2.14, -0.04, -0.14], [0.16, 0.2, 0.34]), 0.05));
        }
    }
    o.push(add(l.cone([0.0, -1.9, 0.3], [0.0, -2.34, -0.42], 0.19, 0.27), 0.14));
    // mouth: a firm line, drawn up on the bird's side
    let lip = |y: f64, z: f64, x: f64| [[-x, -1.86 - y, -1.44 + z], [0.0, -2.02 - y, -1.36 + z], [x, -1.86 - y, -1.2 + z]];
    o.push(add(l.tube(&lip(0.0, 0.12, 0.52), &[0.13, cfg.pick(0.17, 0.22), 0.13]), 0.06));
    o.push(add(l.tube(&lip(0.0, -0.15, 0.42), &[0.14, cfg.pick(0.19, 0.24), 0.14]), 0.06));
    o.push(sub(l.tube(&lip(0.14, -0.01, 0.6), &[cfg.pick(0.08, 0.12)]), 0.03));

    // hair combed back from the forehead and pinned up in a knot
    for (i, a) in linspace(-78.0, 78.0, if cfg.fdm { 7 } else { 13 }).enumerate() {
        let (s, c) = a.to_radians().sin_cos();
        let q = |y: f64, z: f64, w: f64| [1.98 * s * w, y, 0.3 + (z - 0.3) * (0.35 + 0.65 * c)];
        let r = cfg.pick(0.32, 0.62) + 0.05 * (i % 3) as f64;
        o.push(add(l.tube(&[q(-1.5, 1.85, 0.87), q(-0.6, 2.45, 1.0), q(0.9, 2.3, 0.98), q(1.8, 1.5, 0.7), [0.35 * s, 2.15, 1.0]], &[r * 0.85, r, r, r]), 0.05));
    }
    for x in linspace(-1.3, 1.3, if cfg.fdm { 4 } else { 7 }) {
        o.push(add(l.tube(&[[x * 1.15, 1.35 - 0.2 * x.abs(), -1.3], [x, 1.95 - 0.25 * x.abs(), -0.3], [x * 0.3, 2.2, 0.8]], &[cfg.pick(0.34, 0.55)]), 0.06));
    }
    o.push(add(l.ell([0.0, 0.7, 0.4], [1.95, 1.65, 1.95]), 0.2));
    let knot = [0.0, 2.55, 1.35];
    o.push(add(l.ell(knot, [1.15, 1.0, 1.1]), 0.12));
    for (r, y) in [(1.0, 0.25), (0.6, 0.72)] {
        o.push(add(hoop(l.p(knot[0], knot[1] + y, knot[2] + y * 0.3), l.dir(0.0, 1.0, 0.3), r, cfg.pick(0.3, 0.42)), 0.05)); // wound strand
    }
    for s in SIDES {
        // strands that have come loose at the temples
        o.extend(lock(cfg, &l, &[[s * 1.62, -1.0, 0.85], [s * 1.92, -1.1, 0.1], [s * 1.72, -1.2, -0.75], [s * 1.85, -1.1, -1.5]], [0.0, 1.0, 0.0], 0.18, 2, (0.3, 0.27), 0.1));
    }
    // carpenter's pencil: over the ear, along the temple
    let r = cfg.pick(0.32, 0.5);
    let (a, z) = (l.p(-2.12, 1.1, 0.75), l.p(-1.95, -2.15, 0.6));
    o.push(add(Cone(a, z, r, r), 0.05));
    o.push(add(Cone(z, z + (z - a).unit() * 0.7, r, cfg.pick(0.2, 0.5)), 0.03));
    o
}

/// Handsaw left standing in the beam it was cutting.
fn sawing(cfg: &Cfg) -> Vec<Op> {
    let b = Local(at(5.75, 6.4, FLOOR + 0.9), rot(0.0, 0.0, 75.0), 1.0);
    let mut o = vec![add(b.cuboid([0.0, 0.0, 0.0], [3.3, 1.0, 1.0], 0.12), 0.02)];
    for (y, z) in [(0.0, 0.0), (0.35, -0.2)] {
        o.push(sub(hoop(b.p(-3.34, y, z), b.dir(1.0, 0.0, 0.0), 0.35 + y, 0.09), 0.04)); // year rings on the cut end
    }
    let d = b.dir(0.0, -(22f64.to_radians().cos()), 22f64.to_radians().sin());
    let n = b.dir(1.0, 0.0, 0.0);
    let s = Local(b.p(0.6, 0.0, 1.2), M3([d, n, d.cross(n)]), 1.0);
    let t = cfg.pick(0.31, 0.52);
    let teeth = cfg.pick(0.16, 0.0);
    let blade = move |p: V3| {
        let q = s.1.inv(p - s.0);
        let back = interp(q[0], &[(-3.8, 0.35), (2.9, 1.25)]);
        let edge = -0.6 + teeth * (modulo(q[0], 0.55) / 0.55 - 0.5).abs() * 2.0;
        smax(smax(q[2] - back, (edge - q[2]) * 0.8, 0.05), smax(q[0] - 2.9, -3.8 - q[0], 0.05), 0.05).max(q[1].abs() - t)
    };
    o.push(add(Func(blade, s.0 - V3::splat(4.4), s.0 + V3::splat(4.4)), 0.02));
    let r = cfg.pick(0.42, 0.55);
    o.push(add(s.tube(&[[2.6, 0.0, 0.95], [3.5, 0.0, 1.35], [4.25, 0.0, 0.75], [4.15, 0.0, -0.35], [3.4, 0.0, -0.75], [2.6, 0.0, -0.3]], &[r]), 0.06));
    o
}

/// Boards waiting behind her, curls of wood all over the floor.
fn floor(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (x, y, z, yaw, len) in [(-1.6, 8.7, 0.4, 3.0, 4.0), (-1.3, 8.6, 1.25, -4.0, 3.7), (-2.0, 8.8, 2.1, 7.0, 3.0)] {
        let l = Local(at(x, y, FLOOR + z), rot(0.0, 0.0, yaw), 1.0);
        o.push(add(l.cuboid([0.0, 0.0, 0.0], [len, 1.15, 0.47], 0.08), 0.0));
        if !cfg.fdm {
            for (y, a) in [(-0.6, 0.1), (0.1, -0.12), (0.65, 0.08)] {
                o.push(sub(l.tube(&[[-len, y, 0.5], [-0.3 * len, y + a, 0.5], [0.4 * len, y - a, 0.5], [len, y, 0.5]], &[0.08]), 0.03));
            }
        }
    }
    for (x, y, a, s) in [(-4.4, -8.6, 0.4, 1.0), (5.2, -8.8, 2.3, 0.9), (0.6, -3.6, 1.0, 0.95), (-9.6, -0.6, 1.8, 0.9), (-2.4, -1.6, 4.0, 0.85), (9.6, -0.2, 0.9, 0.9), (-7.6, 7.2, 2.4, 0.9)] {
        let ax = v(f64::cos(a), f64::sin(a), 0.0);
        let side = UP.cross(ax);
        let q: Vec<V3> = linspace(0.0, 1.0, 26)
            .map(|t: f64| {
                let (g, r) = (t * 9.5, (1.0 - 0.55 * t) * 0.85 * s);
                at(x, y, FLOOR + 0.9 * s) + ax * (t * 1.5 - 0.6) + (side * g.cos() - UP * g.sin()) * r
            })
            .collect();
        o.push(add(Tube::new(&q, &[cfg.pick(0.32, 0.5); 26], true), 0.04));
    }
    // sawdust under the kerf
    o.push(add(Ellipsoid(at(3.3, 7.0, FLOOR - 0.05), v(1.1, 0.9, 0.4), M3::ID), 0.25));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floorboards(cfg)];
    ops.extend(trestles(cfg));
    ops.extend(plank(cfg));
    ops.extend(plane(cfg));
    ops.extend(sawing(cfg));
    ops.extend(floor(cfg));
    ops.extend(legs(cfg));
    ops.extend(clothes(cfg));
    ops.extend(arms(cfg));
    ops.extend(head(cfg));
    ops.extend(shaving(cfg));
    ops.extend(woodpecker(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}
