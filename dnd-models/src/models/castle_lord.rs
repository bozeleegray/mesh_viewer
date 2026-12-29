//! Castle Lord (#1810), human, Medium NPC, 25 mm base: from her folding stool she directs the battle with the war fan. On the
//! map before her feet a mouse is already eating the enemy's position.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::city::front_opening;
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::person::open_hand;
use crate::kits::samurai::*;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Where the curtain hangs, and its poles.
const CURTAIN: f64 = 7.7;
const POLE: f64 = 6.9;

fn seat() -> Local {
    Local(at(0.2, 2.2, 0.2), rot(0.0, 0.0, -10.0), 1.0)
}
/// Trunk from the pelvis up; she leans into the order.
fn trunk() -> Local {
    let b = seat();
    Local(b.p(0.0, 0.3, 5.3), b.r * rot(7.0, 0.0, 4.0), 0.93)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.6, 11.1), rot(3.0, 0.0, -13.0), 0.92)
}
fn map_frame() -> Local {
    Local(at(0.3, -7.6, 0.35), rot(0.0, 0.0, 4.0), 1.0)
}

/// Trodden earth.
fn earth(cfg: &Cfg) -> Op {
    let (big, fine) = (Noise2::new(3.0, 1810), Noise2::new(0.7, 1811));
    let amp = cfg.pick(0.06, 0.0);
    ground(base_dims(DIAM).2, 0.7, move |x, y| 0.2 + 0.12 * big.at(x, y) + amp * fine.at(x, y))
}

/// Crest: a crescent over a ring, raised on a surface with the outward direction n.
fn crest(cfg: &Cfg, p: V3, n: V3, r: f64) -> Vec<Op> {
    let m = basis(n, UP);
    let q = |a: f64, k: f64| p + (m.0[0] * a.sin() - m.0[1] * a.cos()) * (k * r);
    let t = cfg.pick(0.27, 0.4);
    let moon: Vec<V3> = linspace(-2.1, 2.1, 9).map(|a| q(a, 0.52)).collect();
    vec![add(hoop(p, n, r, t), 0.05), add(curve(&moon, &[0.7 * t, 1.35 * t, 0.7 * t]), 0.05)]
}

/// Crest curtain on two poles, behind the stool. The cloth reaches the ground, which carries it in print.
fn curtain(cfg: &Cfg) -> Vec<Op> {
    let th = cfg.pick(0.36, 0.5);
    let top = |x: f64| 11.4 - 0.9 * (1.0 - (x / POLE).powi(2));
    let y = |x: f64, z: f64| {
        // folds fall from the points where it is tied, the hem swings a little
        let k = smoothstep(12.0, 3.0, z);
        CURTAIN + 0.38 * k * (2.3 * x + 0.5).cos() + 0.25 * k * (0.9 * x).sin()
    };
    let f = move |p: V3| {
        let z = p[2] - H;
        smax(((p[1] - y(p[0], z)).abs() - th) * 0.72, (z - top(p[0])).max(p[0].abs() - POLE), 0.15)
    };
    let mut o = vec![add(Func(f, at(-POLE - 0.1, CURTAIN - 1.3, -0.3), at(POLE + 0.1, CURTAIN + 1.3, 11.6)), 0.05)];
    let r = cfg.r_haft(0.5);
    // rolled upper edge, knotted at even distances
    let line = |dz: f64| linspace(-POLE, POLE, 13).map(|x| at(x, y(x, top(x)), top(x) + dz)).collect::<Vec<_>>();
    o.push(add(curve(&line(-0.1), &[cfg.pick(0.44, 0.58)]), 0.08));
    for x in linspace(-POLE + 1.3, POLE - 1.3, cfg.choose(6, 4)) {
        let c = at(x, y(x, top(x)), top(x) + 0.35);
        o.push(add(Ellipsoid(c, v(0.5, 0.45, 0.42), M3::ID), 0.08)); // knots
    }
    for s in SIDES {
        let p = at(s * POLE, CURTAIN, 0.0);
        o.push(add(Cone(p - UP * 0.3, p + UP * 13.4, r, r), 0.06));
        o.push(add(Ellipsoid(p + UP * 13.6, v(0.72, 0.72, 0.62), M3::ID), 0.05));
        for z in [10.9, 11.4] {
            o.push(add(hoop(p + UP * z, UP + v(0.2 * s, 0.0, 0.0), r + 0.02, cfg.pick(0.3, 0.42)), 0.05));
        }
        // stones against the foot of the pole
        o.push(add(boulder(p + v(0.35 * s, -0.75, 0.2), v(0.95, 0.75, 0.7), rot(0.0, 0.0, 40.0 * s), 1812), 0.05));
    }
    // crests, in front at both sides of her and behind in the middle
    for (x, side) in [(-4.6, -1.0), (4.6, -1.0), (0.0, 1.0)] {
        let z = 7.4;
        let slope = (y(x + 0.05, z) - y(x - 0.05, z)) / 0.1;
        let n = v(-slope, 1.0, 0.0).unit() * side;
        o.extend(crest(cfg, at(x, y(x, z), z) + n * (th + 0.02), n, 1.55));
    }
    o
}

/// Folding stool: two crossed frames, the seat slung between their upper rails.
fn stool(cfg: &Cfg) -> Vec<Op> {
    let b = seat();
    let r = cfg.pick(0.46, 0.56);
    let mut o = vec![add(b.cuboid([0.0, 0.4, 3.35], [2.3, 2.1, 0.42], 0.3), 0.05)];
    for s in SIDES {
        o.push(add(b.cone([s * 2.35, -1.7, 0.2], [s * 2.35, 2.4, 3.45], r, r), 0.05));
        o.push(add(b.cone([s * 2.0, 2.5, 0.2], [s * 2.0, -1.6, 3.45], r, r), 0.05));
        o.push(add(b.cone([s * 1.9, 0.42, 1.85], [s * 2.8, 0.42, 1.85], 0.46, 0.46), 0.04)); // pivot
    }
    for (y, z, x) in [(-1.7, 0.25, 2.6), (2.5, 0.25, 2.6), (-1.6, 3.4, 2.7), (2.4, 3.4, 2.7)] {
        o.push(add(b.cone([-x, y, z], [x, y, z], r, r), 0.05));
    }
    o
}

/// Map held down by stones, with a river, a road and the two castles; the mouse sits where the enemy was.
fn map(cfg: &Cfg) -> Vec<Op> {
    let m = map_frame();
    let (ex, ey) = (3.9, 2.0);
    let th = cfg.pick(0.32, 0.45);
    // the corners curl up
    let sheet = move |p: V3| {
        let q = m.local(p);
        let c = (q[0].abs() / ex).min(1.3).powi(4) * (q[1].abs() / ey).min(1.3).powi(2);
        smax((q[2] - 0.35 * c).abs() - th, (q[0].abs() - ex).max(q[1].abs() - ey), 0.1) * 0.85
    };
    let e = m.r.extent(v(ex + 0.1, ey + 0.1, 1.2));
    let mut o = vec![add(Func(sheet, m.c - e, m.c + e), 0.03)];
    let w = cfg.pick(0.12, 0.2);
    let z = th + 0.03;
    for d in cfg.choose(vec![0.0, 0.32], vec![0.0]) {
        o.push(sub(m.tube(&[[-1.6 + d, 2.1, z], [-1.2 + d, 0.9, z], [-0.2 + d, 0.2, z], [-0.3 + d, -0.9, z], [0.5 + d, -2.1, z]], &[w]), 0.04));
    }
    if !cfg.fdm {
        for t in linspace(0.0, 1.0, 8) {
            let x = -2.6 + 4.4 * t; // the road is a row of dashes
            o.push(sub(m.cone([x, -1.2 + 0.5 * (3.0 * t).sin(), z], [x + 0.3, -1.2 + 0.5 * (3.0 * t + 0.2).sin(), z], 0.09, 0.09), 0.03));
        }
    }
    // her castle: a keep of two stories
    o.push(add(m.cuboid([-2.2, 0.5, 0.6], [0.62, 0.5, 0.45], 0.08), 0.03));
    o.push(add(m.cuboid([-2.2, 0.5, 1.2], [0.42, 0.36, 0.35], 0.08), 0.03));
    // stones on the corners
    for (i, (x, y)) in [(-3.3, -1.5), (3.3, -1.5), (-3.4, 1.6), (3.4, 1.5)].into_iter().enumerate() {
        o.push(add(boulder(m.p(x, y, 0.75), v(0.85, 0.72, 0.62), rot(0.0, 0.0, 55.0 * i as f64), 1815 + i as u64), 0.05));
    }
    let l = Local(m.p(1.7, 0.35, th - 0.05), m.r * rot(0.0, 0.0, -24.0), 0.92);
    o.extend(mouse(cfg, &l, &[[0.1, 0.8, 0.35], [1.0, 1.2, 0.3], [1.7, 0.7, 0.3], [1.8, -0.2, 0.3]]));
    // crumbs of the enemy
    for (x, y) in cfg.choose(vec![(1.1, -0.9), (1.9, -1.0), (2.5, -0.5)], vec![(1.5, -0.95)]) {
        o.push(add(m.cuboid_r([x, y, th + 0.1], [0.3, 0.24, 0.26], 0.06, rot(0.0, 0.0, 70.0 * x)), 0.03));
    }
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (seat(), trunk(), head_frame());
    // surcoat over the armor, open in front, falling over the back of the stool
    let coat = Gown {
        rows: vec![[-3.6, 3.7, 3.3, 0.0, 0.4], [-0.6, 3.3, 2.85, 0.0, 0.35], [2.4, 3.1, 2.65, 0.0, 0.1], [5.2, 3.35, 2.65, 0.0, 0.05], [7.2, 2.9, 2.15, 0.0, 0.1], [8.6, 1.6, 1.4, 0.0, 0.3]],
        folds: |a: f64, z: f64| 0.12 * smoothstep(4.0, -3.0, z) * (7.0 * a).cos(),
        frame: t,
    };
    let open = |z: f64| interp(z, &[(-3.6, 74.0), (0.0, 58.0), (4.0, 46.0), (8.6, 40.0)]);
    let zs = [-3.3, -1.0, 1.5, 4.0, 6.2, 7.6, 8.3];
    let r = cfg.pick(0.4, 0.5);
    let mut trim: Vec<Op> = SIDES.map(|s| add(curve(&coat.line(&zs.map(|z| (s * (open(z) + 1.0), z)), 0.0), &[r]), 0.06)).into();
    trim.push(add(coat.band(open(-3.4), 360.0 - open(-3.4), -3.4, 0.0, cfg.pick(0.34, 0.48)), 0.06));
    let (p, n) = coat.on(180.0, 4.6, 0.0);
    trim.extend(crest(cfg, p, n, 1.35));
    let mut o = vec![add(coat, 0.05), front_opening(t, -4.2, 9.2, open)];

    // hips, legs apart, feet flat on the ground
    o.push(add(t.ell([0.0, 0.0, -0.1], [2.5, 2.2, 1.9]), 0.1));
    for s in SIDES {
        let hip = t.p(s * 1.3, -0.2, -0.3);
        let ankle = b.p(s * 2.6, -4.2, 1.25);
        let (ops, k) = armored_leg(cfg, hip, ankle, b.dir(s * 0.35, -1.0, 0.0), b.dir(s * 0.35, -1.0, 1.0));
        o.extend(ops);
        // a panel of the armor on each thigh
        let z = (hip - k).unit();
        let x = (UP + b.dir(s, 0.0, 0.0) * 0.35).perp(z).unit();
        o.extend(plate(cfg, &Local(mix(hip, k, 0.12) + x * 1.75, M3([x, z.cross(x), z]), 0.93), 1.45, 3.2));
    }
    o.extend(cuirass(cfg, &t));
    o.push(add(Cone(t.p(0.0, 0.1, 8.0), l.p(0.0, 0.4, -1.2), 1.1, 1.0), 0.25));
    o.extend(trim);

    // right arm: the war fan
    let (c, ax) = fan();
    let sh = t.p(-2.75, 0.1, 7.6);
    let (arm, hand) = grasp(cfg, sh, c, ax, cfg.r_haft(0.46), -1.0, 0.96, b.dir(-1.0, 0.2, -0.7));
    o.extend(armored_arm(cfg, arm, b.dir(-0.8, 0.0, 0.8), 0.96));
    o.extend(shoulder_plate(cfg, sh, arm[1], b.dir(-1.0, 0.0, 0.4), 0.93));
    o.extend(hand);
    // left hand on the knee, elbow out
    let sh = t.p(2.75, 0.1, 7.6);
    let hip = t.p(1.3, -0.2, -0.3);
    let knee = two_bone(hip, b.p(2.6, -4.2, 1.25), 3.9, 4.1, b.dir(0.35, -1.0, 1.0)).0;
    let fwd = (knee - hip).unit();
    let up = UP.perp(fwd).unit();
    let c = mix(hip, knee, 0.86) + up * 2.05;
    let (e, w) = two_bone(sh, c - fwd * 1.1 + up * 0.45, 3.95, 3.75, b.dir(1.0, 0.5, 0.1));
    o.extend(armored_arm(cfg, [sh, e, w], b.dir(0.8, 0.0, 0.8), 0.96));
    o.extend(shoulder_plate(cfg, sh, e, b.dir(1.0, 0.0, 0.4), 0.93));
    o.push(add(Cone(w, c - fwd * 0.3, 0.58, 0.5), 0.15));
    o.extend(open_hand(cfg, c, fwd, up * -1.0, 0.96, 0.35, 0.3, true));

    o.extend(sword(cfg, &Sword { g: t.p(0.9, -3.0, 2.0), d: b.dir(0.5, 0.84, -0.22), hilt: 2.4, sheath: 6.6, drawn: 0.0 }));
    o
}

/// Right hand on the fan, and the way its handle points.
fn fan() -> (V3, V3) {
    let (b, t) = (seat(), trunk());
    (t.p(-2.75, 0.1, 7.6) + b.dir(-0.1, -1.0, 0.0) * 6.6 + UP * 0.2, b.dir(0.05, -0.55, 0.83))
}

/// Rigid war fan: a board with a waist on each side, bound along the edge, with a disc on it.
fn war_fan(cfg: &Cfg) -> Vec<Op> {
    let (c, ax) = fan();
    let x = ax.cross(seat().dir(0.0, -1.0, 0.0)).unit();
    let n = x.cross(ax);
    // board: x across, y out of its face, z along the handle
    let f = Local(c + ax * 3.7, M3([x, ax.cross(x), ax]), 1.0);
    let th = cfg.pick(0.34, 0.5);
    let outline = |z: f64| 1.85 * (1.0 - (z / 2.45).powi(4)).max(0.0).sqrt() - 0.42 * (-(z / 0.55).powi(2)).exp();
    let board = move |p: V3| {
        let q = f.local(p);
        smax(q[1].abs() - th, (q[0].abs() - outline(q[2])) * 0.6, 0.1).max(q[2].abs() - 2.4)
    };
    let e = f.r.extent(v(2.0, th + 0.1, 2.5));
    let r = cfg.r_haft(0.46);
    let mut o = vec![
        add(Func(board, f.c - e, f.c + e), 0.05),
        add(Cone(c - ax * 1.9, c + ax * 5.7, r, r), 0.06),
        add(Ellipsoid(c - ax * 2.0, v(r + 0.14, r + 0.14, 0.42), basis(ax, n)), 0.05),
    ];
    let zs: Vec<f64> = linspace(-2.25, 2.25, 13).collect();
    for s in SIDES {
        let mut edge = vec![[0.0, 0.0, -2.35]];
        edge.extend(zs.iter().map(|&z| [s * outline(z), 0.0, z]));
        edge.push([0.0, 0.0, 2.35]);
        o.push(add(f.tube(&edge, &[cfg.pick(0.4, 0.54)]), 0.05));
        // sun on both faces
        o.push(add(f.ell([0.0, s * th, 0.95], [0.85, cfg.pick(0.32, 0.4), 0.85]), 0.04));
    }
    // tassel from the end of the handle
    let q = c - ax * 2.3;
    o.push(add(curve(&[q, q + v(0.15, 0.25, -0.7), q + v(0.1, 0.35, -1.5)], &[cfg.pick(0.34, 0.5), cfg.pick(0.36, 0.52), 0.55]), 0.08));
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = woman(cfg, &l, &Woman {
        look: (-0.06, 0.0),
        brows: [0.02, 0.02],
        nose: (0.52, 0.26),
        broad: 1.0,
        mouth: [[-0.52, -1.98, -1.42], [-0.2, -2.11, -1.33], [0.2, -2.11, -1.33], [0.52, -1.98, -1.4]],
    });
    o.extend(helmet(cfg, &l, false));
    // chin cord
    for s in SIDES {
        o.push(add(l.tube(&[[s * 1.95, -0.5, 0.4], [s * 1.62, -1.05, -1.0], [s * 0.6, -1.5, -2.25], [0.0, -1.65, -2.45]], &[cfg.pick(0.29, 0.44)]), 0.06));
        o.push(add(l.tube(&[[0.0, -1.7, -2.45], [s * 0.35, -1.95, -2.9], [s * 0.45, -2.0, -3.4]], &[cfg.pick(0.31, 0.46)]), 0.06));
    }
    // crescent over the brow, on a holder
    let (y, z, r) = (-2.55, 4.55, 2.95);
    o.push(add(l.cone([0.0, -2.3, 1.1], [0.0, y, 2.0], 0.55, 0.5), 0.1));
    let moon: Vec<[f64; 3]> = linspace(-0.7 * PI, 0.7 * PI, 13).map(|a| [r * a.sin(), y - 0.05 * a * a, z - r * a.cos()]).collect();
    o.push(add(l.tube(&moon, &[cfg.pick(0.34, 0.52), cfg.pick(0.5, 0.58), 0.68, cfg.pick(0.5, 0.58), cfg.pick(0.34, 0.52)]), 0.06));
    // hair, tied behind, down over the surcoat
    let t = trunk();
    let tail = [l.p(0.0, 2.2, -1.4), t.p(0.0, 2.55, 7.6), t.p(0.15, 3.05, 5.4), t.p(0.0, 3.1, 2.6)];
    o.push(add(curve(&tail, &[0.75, 0.85, 0.75, cfg.pick(0.42, 0.55)]), 0.12));
    let line = spline(&tail, 6);
    for i in [7, 12] {
        o.push(add(hoop(line[i], line[i + 1] - line[i - 1], 0.78, cfg.pick(0.27, 0.38)), 0.05));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    // the body first: the wedge that opens the surcoat would cut the stool too
    let mut ops = vec![earth(cfg)];
    ops.extend(body(cfg));
    ops.extend(curtain(cfg));
    ops.extend(stool(cfg));
    ops.extend(map(cfg));
    ops.extend(war_fan(cfg));
    ops.extend(head(cfg));
    let crown = head_frame().p(0.0, 0.25, 3.6)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.11), DIAM)?, &[("crown", crown)])
}
