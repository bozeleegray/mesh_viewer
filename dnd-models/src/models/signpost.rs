//! `signpost` (1x1): a halfling is lost at the crossroads. He studies his map, which he holds upside down, and his own
//! footprints already run round the post twice. Two crows on the signpost show him the way, each with a wing in the
//! opposite direction, and shout at each other. A snail with a bundle on a stick overtakes him. The boards are carved with
//! a tankard, a crown and a skull; his pack and his stick lean at the foot of the post.
use crate::geom::{M3, UP, V3, linspace, rot, tangents, v};
use crate::kits::place::{Local, frame};
use crate::kits::undead::spline;
use crate::kits::village::{bx, relief_slab, solid, union};
use crate::kits::village_base::{PH, S, bark, plate};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

/// Mean level of the ground.
const GROUND: f64 = PH + 0.45;
/// Axis of the post, its half width and its top.
const POST: V3 = v(0.0, 3.2, 0.0);
const POST_W: f64 = 1.0;
const POST_TOP: f64 = 28.0;
/// Half height of a board, and the distance of its middle plane from the axis of the post.
const BOARD_H: f64 = 1.6;
const BOARD_OUT: f64 = 0.95;
/// Way of the snail over the ground, up to the snail itself.
const TRAIL: [[f64; 2]; 6] = [[-10.6, -9.2], [-8.0, -10.2], [-5.0, -10.3], [-2.0, -9.4], [1.0, -7.9], [3.6, -6.6]];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut parts = vec![plate(S, S), ground(cfg)];
    for ops in [signpost(cfg), crows(cfg), halfling(cfg), luggage(cfg), snail(cfg), grass(cfg)] {
        let part = solid(Field::from_ops(&ops, cfg.vox(0.1), 0.6));
        parts.push(&part ^ &bx(-11.6, 11.6, -11.6, 11.6, PH - 0.4, 45.0));
    }
    Ok(Built { pieces: vec![("prop", union(&parts))], info: Vec::new() })
}

/// Turned about the vertical so that the front of a body looks `deg` degrees from -Y toward +X.
fn facing(c: V3, deg: f64) -> Local {
    Local::new(c, rot(0.0, 0.0, deg), 1.0)
}

// ---------------------------------------------------------------- crossroads

/// Bare footprints on two laps round the post: middle, and direction in which the foot points.
fn footprints() -> Vec<([f64; 2], [f64; 2])> {
    let mut out = Vec::new();
    for (lap, n) in [(5.0, 12), (7.3, 18)] {
        for i in 0..n {
            let (s, c) = (TAU * f64::from(i) / f64::from(n)).sin_cos();
            let r = lap + if i % 2 == 0 { 0.6 } else { -0.6 };
            let p = [POST[0] + r * c, POST[1] + r * s];
            if p[0].abs().max(p[1].abs()) < 10.0 {
                out.push((p, [-s, c]));
            }
        }
    }
    out
}

/// Trodden earth with the footprints and the trail of the snail.
fn ground(cfg: &Cfg) -> Manifold {
    let n = Noise2::new(2.4, 19);
    let xs: Vec<f64> = linspace(-11.1, 11.1, if cfg.draft { 60 } else { 150 }).collect();
    let prints = footprints();
    // 1 inside an ellipse, falling to 0 at its edge
    let dent = |a: f64, b: f64, ra: f64, rb: f64| (2.5 * (1.0 - (a / ra).hypot(b / rb))).clamp(0.0, 1.0);
    relief_slab(&xs, &xs, PH - 0.5, |x, y| {
        let mut deep: f64 = 0.0;
        for ([px, py], [dx, dy]) in &prints {
            let (qx, qy) = (x - px, y - py);
            let (along, across) = (qx * dx + qy * dy, qy * dx - qx * dy);
            deep = deep.max(dent(along - 0.35, across, 0.85, 0.65)).max(dent(along + 0.65, across, 0.65, 0.5));
            if !cfg.fdm {
                for t in [-0.45, 0.0, 0.45] {
                    deep = deep.max(dent(along - 1.55 + 0.5 * t * t, across - t, 0.24, 0.24));
                }
            }
        }
        // the trail is a smooth furrow
        let far = TRAIL
            .windows(2)
            .map(|w| {
                let (dx, dy) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
                let t = (((x - w[0][0]) * dx + (y - w[0][1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                (x - w[0][0] - t * dx).hypot(y - w[0][1] - t * dy)
            })
            .fold(f64::INFINITY, f64::min);
        let trail = (2.5 * (1.0 - far / 0.85)).clamp(0.0, 1.0);
        GROUND + (1.0 - trail) * (0.2 * n.at(x, y)).clamp(-0.12, 0.12) - 0.3 * deep.max(0.75 * trail)
    })
}

/// Tufts of grass at the edge.
fn grass(cfg: &Cfg) -> Vec<Op> {
    let mut rng = Rng::new(19);
    let mut o = Vec::new();
    for [x, y] in [[-9.7, 9.5], [9.6, 9.3], [-9.9, -3.2], [10.0, -2.2], [9.6, -10.2], [2.2, 9.9]] {
        for _ in 0..cfg.choose(7, 4) {
            let (a, h) = (rng.uniform(0.0, TAU), rng.uniform(1.4, 2.6));
            let d = v(a.cos(), a.sin(), 0.0);
            let foot = v(x, y, GROUND - 0.3) + d * 0.35;
            let k = Local::new(foot, M3::ID, 1.0);
            let q = |p: V3| [p[0], p[1], p[2]];
            let (thick, thin) = (cfg.pick(0.42, 0.6), cfg.r_feature(0.3));
            o.push(add(k.vine(&[[0.0; 3], q(d * 0.25 + UP * (0.6 * h)), q(d * 0.8 + UP * h)], &[thick, thick, thin]), 0.1));
        }
    }
    o
}

/// What is carved into a board.
#[derive(Clone, Copy)]
enum Sign {
    Tankard,
    Crown,
    Skull,
}

/// Board that points in the direction `deg` (0 = +X), nailed to that side of the post which is seen from the front. The
/// frame has x along the board, z up, and its origin in the middle plane beside the axis of the post.
struct Board {
    k: Local,
    long: f64,
    /// Side of the frame (sign of y) that is seen from the front.
    side: f64,
}

impl Board {
    fn new(deg: f64, z: f64, drop: f64, long: f64) -> Board {
        let side = if deg.to_radians().cos() > 0.0 { -1.0 } else { 1.0 };
        let across = rot(0.0, 0.0, deg).0[1] * side;
        Board { k: Local::new(POST.with_z(z) + across * BOARD_OUT, rot(0.0, drop, deg), 1.0), long, side }
    }

    fn ops(&self, cfg: &Cfg, sign: Sign, seed: u64) -> Vec<Op> {
        let (k, long, side) = (self.k, self.long, self.side);
        let t = cfg.pick(0.55, 0.75);
        let n = Noise3::new(0.7, seed);
        let amp = cfg.pick(0.09, 0.0);
        let shape = move |p: V3| {
            let q = k.local(p);
            let point = (q[0] + 0.9 * q[2].abs() - long) / 1.35;
            // the other end is broken off, along the grain
            let torn = -2.5 - 0.45 * (2.6 * q[2]).sin() - q[0];
            let grain = amp * n.at(v(0.25 * q[0], q[1], 2.6 * q[2]));
            smax((q[2].abs() - BOARD_H).max(point).max(torn), q[1].abs() - t, 0.15) + grain
        };
        let e = k.r.extent(v(0.5 * long + 1.6, t, BOARD_H)) + V3::splat(0.2);
        let c = k.p(0.5 * long - 1.5, 0.0, 0.0);
        let mut o = vec![add(Func(shape, c - e, c + e), 0.0)];
        let face = side * t;
        // nails
        let r = cfg.pick(0.32, 0.5);
        for (x, z) in [(-0.5, 0.85), (0.5, -0.85)] {
            o.push(add(k.ell([x, face, z], [r, 0.25, r]), 0.02));
        }
        // the picture, 0.3 mm deep, in the middle of the free part of the board
        let x = 0.5 * long + 0.1;
        let deep = 0.3;
        let cut = |x0: f64, z: f64, hx: f64, hz: f64| sub(k.cuboid([x + x0, face, z], [hx, deep, hz], 0.08), 0.02);
        let line = |a: [f64; 2], b: [f64; 2], ra: f64, rb: f64| {
            sub(k.cone([x + a[0], face, a[1]], [x + b[0], face, b[1]], ra, rb), 0.02)
        };
        match sign {
            Sign::Tankard => {
                o.push(cut(-0.3, -0.25, 0.7, 0.75));
                let g = cfg.pick(0.2, 0.28);
                o.push(sub(Ring(k.p(x + 0.6, face, -0.2), k.dir(0.0, 1.0, 0.0), 0.62, g), 0.02));
                // froth
                o.extend([-0.8, -0.3, 0.2].map(|a| line([a, 0.65], [a, 0.7], 0.34, 0.34)));
            }
            Sign::Crown => {
                o.push(cut(0.0, -0.75, 1.15, 0.25));
                for a in [-1.0, 0.0, 1.0] {
                    o.push(line([0.75 * a, -0.6], [1.1 * a, 0.55], 0.36, 0.16));
                    o.push(line([1.1 * a, 0.7], [1.1 * a, 0.72], 0.26, 0.26));
                }
            }
            Sign::Skull => {
                o.push(sub(k.ell([x, face, 0.25], [1.1, deep, 0.98]), 0.02));
                o.push(cut(0.0, -0.8, 0.55, 0.4));
                // the eyes are left standing
                let r = cfg.pick(0.27, 0.38);
                let (a, b) = (face - side * 0.5, face - side * 0.02);
                o.extend([-0.45, 0.45].map(|q| add(k.disc([x + q, a, 0.2], [x + q, b, 0.2], r, r, 0.04), 0.0)));
            }
        }
        o
    }

    /// Point on the upper edge, x along the board.
    fn on_top(&self, x: f64) -> V3 {
        self.k.p(x, 0.0, BOARD_H)
    }
}

/// Board on which the second crow sits.
fn upper_board() -> Board {
    Board::new(8.0, 25.4, 0.0, 9.6)
}

/// The post with its cap, the three boards, and the stones at its foot.
fn signpost(cfg: &Cfg) -> Vec<Op> {
    let mid = 0.5 * (POST_TOP + PH - 0.3);
    let post = Cuboid(POST.with_z(mid), v(POST_W, POST_W, POST_TOP - mid), 0.2, M3::ID);
    let mut o = vec![
        add(Displace(post, bark(0.7, 21, cfg.pick(0.12, 0.05)), 0.2), 0.0),
        add(Cuboid(POST.with_z(POST_TOP + 0.2), v(1.45, 1.45, 0.55), 0.2, M3::ID), 0.03),
    ];
    o.extend(upper_board().ops(cfg, Sign::Tankard, 22));
    o.extend(Board::new(184.0, 21.5, 3.0, 9.6).ops(cfg, Sign::Crown, 23));
    o.extend(Board::new(-30.0, 17.6, 4.0, 9.4).ops(cfg, Sign::Skull, 24));
    let mut rng = Rng::new(10);
    let n = Arc::new(Noise3::new(0.9, 25));
    for i in 0..7 {
        let a = TAU * (f64::from(i) + rng.uniform(-0.2, 0.2)) / 7.0;
        let r = rng.uniforms(0.85, 1.35, 3);
        let c = POST.with_z(GROUND + 0.35) + v(a.cos(), a.sin(), 0.0) * 1.75;
        let n = n.clone();
        let stone = Ellipsoid(c, v(r[0], r[1], 0.8 * r[2]), rot(0.0, 12.0, a.to_degrees()));
        o.push(add(Displace(stone, move |p: V3| 0.2 * n.at(p), 0.25), 0.05));
    }
    o
}

// ---------------------------------------------------------------- crows

/// One crow on the cap of the post, one on the upper board. Each looks at the other and points away from it.
fn crows(cfg: &Cfg) -> Vec<Op> {
    let cap = POST.with_z(POST_TOP + 0.75);
    let mut o = crow(cfg, &facing(cap, 8.0), rot(10.0, 0.0, 62.0), -1.0, v(-1.0, -0.12, 0.12));
    o.extend(crow(cfg, &facing(upper_board().on_top(5.4), -4.0), rot(-14.0, 0.0, -62.0), 1.0, v(1.0, -0.12, 0.16)));
    o
}

/// Crow with its feet at the origin of k and its head turned to `look`; the wing on the side `s` points along `way`.
fn crow(cfg: &Cfg, k: &Local, look: M3, s: f64, way: V3) -> Vec<Op> {
    let tip = cfg.r_feature(0.22);
    let mut o = vec![
        add(k.ell_r([0.0, 0.15, 1.55], [0.98, 1.6, 1.0], rot(-24.0, 0.0, 0.0)), 0.0),
        add(k.cone([0.0, -0.6, 2.0], [0.0, -1.0, 2.8], 0.8, 0.62), 0.3),
        // tail
        add(k.cuboid_r([0.0, 2.1, 0.95], [0.62, 1.3, cfg.pick(0.33, 0.5)], cfg.pick(0.2, 0.4), rot(-20.0, 0.0, 0.0)), 0.2),
        // the folded wing
        add(k.ell_r([-0.8 * s, 0.55, 1.5], [0.38, 1.7, 0.75], rot(-26.0, 0.0, -5.0 * s)), cfg.pick(0.05, 0.2)),
    ];
    if !cfg.fdm {
        for (a, b) in [(1.85, 1.1), (1.45, 0.75)] {
            o.push(sub(k.cone([-1.17 * s, 0.2, a], [-1.05 * s, 1.6, b], 0.11, 0.11), 0.04));
        }
    }
    let leg = cfg.pick(0.38, 0.52);
    for side in [-1.0, 1.0] {
        o.push(add(k.cone([0.45 * side, 0.0, 0.95], [0.48 * side, -0.05, -0.1], leg, leg), 0.1));
        o.push(add(k.ell([0.48 * side, -0.3, 0.0], [0.36, 0.55, 0.3]), 0.05));
    }

    // head, beak wide open
    let h = Local::new(k.p(0.0, -1.1, 3.05), look, 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [0.76, 0.86, 0.74]), 0.2));
    o.push(add(h.cone([0.0, -0.55, 0.08], [0.0, -1.95, 0.2], 0.4, tip), 0.05));
    o.push(add(h.cone([0.0, -0.5, -0.2], [0.0, -1.5, cfg.pick(-0.85, -1.15)], 0.34, tip), 0.05));
    for side in [-1.0, 1.0] {
        o.push(add(h.sphere([0.58 * side, -0.4, 0.24], cfg.pick(0.22, 0.3)), 0.02));
    }

    // the pointing wing, held out like an arm: front edge, web, hanging feathers, and the longest feather as the finger
    let d = way.unit();
    let root = k.p(0.7 * s, -0.25, 2.15);
    let flat = frame(d, UP); // second axis up, third one along the wing
    let edge = cfg.r_haft(0.45);
    o.push(add(Cone(root, root + d * 3.6, 0.55, edge), 0.15));
    o.push(add(Cone(root + d * 3.4, root + d * 4.7, edge, cfg.r_feature(0.32)), 0.05));
    o.push(add(Ellipsoid(root + d * 1.7 - UP * 0.45, v(cfg.pick(0.32, 0.5), 0.75, 2.0), flat), 0.1));
    let r = cfg.pick(0.34, 0.5);
    for (x, lean, long) in cfg.choose(
        vec![(0.7, 0.25, 1.15), (1.4, 0.35, 1.25), (2.1, 0.5, 1.3), (2.8, 0.75, 1.2), (3.3, 1.0, 0.75)],
        vec![(0.8, 0.3, 1.1), (1.95, 0.5, 1.2), (3.1, 0.8, 0.95)],
    ) {
        let a = root + d * x;
        o.push(add(Cone(a, a + d * lean - UP * long, r, r), 0.05));
    }
    o
}

// ---------------------------------------------------------------- halfling

fn halfling_frame() -> Local {
    facing(v(-3.7, -3.6, GROUND), 6.0)
}

/// The map: a sheet that is level in his hands and hangs down in front. `line` runs from his belly to the lower edge.
struct Map {
    k: Local,
    line: Vec<V3>,
    /// Half width and half thickness.
    w: f64,
    t: f64,
}

impl Map {
    fn new(cfg: &Cfg) -> Map {
        let path = [[-1.6, 7.2], [-3.3, 7.3], [-4.6, 7.0], [-5.5, 6.0], [-5.9, 4.6], [-5.8, 3.3]];
        let line = spline(&path.map(|[y, z]| v(0.0, y, z)), 6);
        Map { k: halfling_frame(), line, w: 2.9, t: cfg.pick(0.35, 0.55) }
    }

    /// Point on the upper side: x across, u = 0 at his belly to 1 at the lower edge (local coordinates).
    fn on(&self, x: f64, u: f64) -> [f64; 3] {
        let f = u.clamp(0.0, 1.0) * (self.line.len() - 1) as f64;
        let i = (f as usize).min(self.line.len() - 2);
        let p = self.line[i].lerp(self.line[i + 1], f - i as f64);
        let d = tangents(&self.line)[i];
        [x, p[1] + self.t * d[2], p[2] - self.t * d[1]]
    }

    fn ops(&self, cfg: &Cfg) -> Vec<Op> {
        let (k, line, w, t) = (self.k, self.line.clone(), self.w, self.t);
        let sheet = move |p: V3| {
            let q = k.local(p);
            let flat = v(0.0, q[1], q[2]);
            let near = line
                .windows(2)
                .map(|s| {
                    let e = s[1] - s[0];
                    let a = ((flat - s[0]).dot(e) / e.dot(e)).clamp(0.0, 1.0);
                    (flat - s[0] - e * a).len()
                })
                .fold(f64::INFINITY, f64::min);
            smax(near - t, q[0].abs() - w, 0.12)
        };
        let c = k.p(0.0, -3.7, 5.3);
        let e = k.r.extent(v(w, 2.8, 2.7)) + V3::splat(0.3);
        let mut o = vec![add(Func(sheet, c - e, c + e), 0.03)];
        // The drawing. The castle on the hanging part is upright for the viewer, and so upside down for him.
        let g = cfg.pick(0.17, 0.25);
        let mut draw = |pts: &[[f64; 2]]| {
            for s in pts.windows(2) {
                // short pieces, which follow the bend of the sheet
                let q: Vec<[f64; 3]> = (0..=4)
                    .map(|i| f64::from(i) / 4.0)
                    .map(|a| self.on(s[0][0] + a * (s[1][0] - s[0][0]), s[0][1] + a * (s[1][1] - s[0][1])))
                    .collect();
                o.extend(q.windows(2).map(|r| sub(k.cone(r[0], r[1], g, g), 0.02)));
            }
        };
        draw(&[[-1.6, 0.9], [-1.6, 0.6], [-0.6, 0.6], [-0.6, 0.72], [0.6, 0.72], [0.6, 0.6], [1.6, 0.6], [1.6, 0.9], [-1.6, 0.9]]);
        if !cfg.fdm {
            // roofs of the towers, the gate
            draw(&[[-1.6, 0.6], [-1.1, 0.5], [-0.6, 0.6]]);
            draw(&[[0.6, 0.6], [1.1, 0.5], [1.6, 0.6]]);
            draw(&[[0.0, 0.9], [0.0, 0.82]]);
            // the way, in dashes
            for (a, b) in [([0.1, 0.55], [0.3, 0.49]), ([0.5, 0.43], [0.4, 0.37]), ([0.1, 0.32], [-0.3, 0.28])] {
                draw(&[a, b]);
            }
        }
        // the cross at its end
        draw(&[[-1.2, 0.28], [-0.7, 0.17]]);
        draw(&[[-1.2, 0.17], [-0.7, 0.28]]);
        o
    }
}

fn halfling(cfg: &Cfg) -> Vec<Op> {
    let k = halfling_frame();
    let n = Arc::new(Noise3::new(1.4, 31));
    let amp = cfg.pick(0.2, 0.1);
    let folds = move |p: V3| amp * n.at(v(1.3 * p[0], 1.3 * p[1], 0.5 * p[2]));

    let mut o = vec![
        add(Displace(k.ell([0.0, 0.0, 6.0], [2.2, 1.85, 2.2]), folds.clone(), 0.25), 0.0),
        add(k.ell([0.0, 0.15, 8.0], [1.95, 1.45, 1.5]), 0.5),
        // short cloak down his back
        add(Displace(k.ell([0.0, 1.15, 6.2], [2.55, 1.2, 3.5]), folds.clone(), 0.25), 0.1),
        // neck and scarf
        add(k.cone([0.0, 0.0, 8.8], [0.0, -0.2, 10.2], 0.95, 0.85), 0.1),
        add(Ring(k.p(0.0, -0.05, 9.25), k.dir(0.0, -0.15, 1.0), 1.1, 0.5), 0.05),
    ];
    // breeches, bare calves, large bare feet with fur on them
    for (s, turn) in [(-1.0, -16.0), (1.0, 22.0)] {
        let x = 1.15 * s;
        o.push(add(Displace(k.cone([0.85 * s, 0.1, 4.9], [x, 0.0, 3.1], 1.35, 1.05), folds.clone(), 0.25), 0.3));
        o.push(add(Ring(k.p(x, 0.0, 2.75), UP, 0.75, 0.36), 0.06));
        o.push(add(k.cone([x, 0.05, 3.0], [x, 0.1, 0.8], 0.72, 0.56), 0.1));
        let f = Local::new(k.p(x, 0.0, 0.0), k.r * rot(0.0, 0.0, turn), 1.0);
        o.push(add(f.cone([0.0, 0.3, 0.45], [0.0, -1.3, 0.4], 0.62, 0.66), 0.2));
        o.push(add(f.cone([-0.3, -1.4, 0.3], [0.3, -1.4, 0.3], 0.5, 0.5), 0.15));
        let (toes, r) = cfg.choose((4, 0.3), (2, 0.5));
        for i in 0..toes {
            let a = (f64::from(i) / f64::from(toes - 1) - 0.5) * 2.0;
            // the big toe is the inner one
            let big = if a * s < -0.9 { 0.08 } else { 0.0 };
            o.push(add(f.sphere([0.72 * a, -2.0 + 0.2 * a * a, 0.3], r + big), 0.04));
        }
        let fur = cfg.r_feature(0.3);
        for a in cfg.choose(vec![-0.35, 0.0, 0.35], vec![0.0]) {
            o.push(add(f.cone([0.8 * a, -0.4, 0.95], [1.3 * a, -1.25, 1.05], 0.38, fur), 0.05));
        }
    }
    if !cfg.fdm {
        // buttons of the waistcoat, below the map
        o.extend([5.0, 5.9].map(|z| {
            let y = -1.85 * (1.0 - ((z - 6.0) / 2.2_f64).powi(2)).sqrt();
            add(k.sphere([0.0, y, z], 0.3), 0.02)
        }));
    }

    // arms, elbows out; a hand on each edge of the map
    for s in [-1.0, 1.0] {
        let elbow = [3.4 * s, -0.5, 6.1];
        o.push(add(Displace(k.cone([1.9 * s, 0.1, 8.4], elbow, 1.0, 0.85), folds.clone(), 0.25), 0.15));
        o.push(add(Displace(k.cone(elbow, [3.15 * s, -2.3, 6.9], 0.85, 0.7), folds.clone(), 0.25), 0.1));
        o.push(add(Ring(k.p(3.15 * s, -2.35, 6.9), k.dir(-0.14 * s, -0.92, 0.4), 0.58, 0.32), 0.05));
        o.push(add(k.ell([3.05 * s, -3.15, 7.15], [0.55, 0.85, 0.65]), 0.1));
    }
    o.extend(Map::new(cfg).ops(cfg));
    let finger = cfg.pick(0.32, 0.5);
    for s in [-1.0, 1.0] {
        // thumb on the map, fingers under it
        o.push(add(k.cone([3.0 * s, -3.0, 7.65], [2.15 * s, -3.45, 7.85], finger * 1.1, finger), 0.05));
        for i in 0..cfg.choose(3, 2) {
            let y = -2.9 - cfg.pick(0.5, 0.8) * f64::from(i);
            o.push(add(k.cone([3.1 * s, y, 6.95], [2.2 * s, y - 0.1, 6.72], finger, finger), 0.04));
        }
    }
    o.extend(halfling_head(cfg, &k));
    o
}

/// Head bent a little over the map: round face with worried brows, curls, and the travelling hat with its brim turned up.
fn halfling_head(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let h = Local::new(k.p(0.0, -0.4, 11.0), k.r * rot(7.0, 0.0, 6.0), 1.0);
    let n = Noise3::new(0.75, 33);
    let curl = cfg.pick(0.28, 0.12);
    let mut o = vec![
        add(Displace(h.ell([0.0, 0.45, 0.1], [1.85, 1.55, 1.75]), move |p: V3| curl * n.at(p), 0.35), 0.0),
        add(h.ell([0.0, 0.0, 0.0], [1.55, 1.6, 1.7]), 0.03),
        add(h.ell([0.0, -1.1, -1.05], [0.9, 0.6, 0.55]), 0.2),
    ];
    let brow = cfg.r_feature(0.26);
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.8 * s, -0.9, -0.4], 0.66), 0.12));
        // pointed ear, out of the curls
        o.push(add(h.cone([1.55 * s, 0.0, -0.1], [2.3 * s, 0.3, 0.6], 0.5, cfg.r_feature(0.3)), 0.06));
        o.push(add(h.sphere([0.6 * s, -1.24, 0.22], cfg.pick(0.34, 0.4)), 0.02));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.56 * s, -1.62, 0.12], 0.14), 0.02));
            o.push(sub(h.sphere([1.85 * s, 0.0, 0.2], 0.22), 0.05));
        }
        // brows, higher at the nose
        o.push(add(h.vine(&[[0.22 * s, -1.52, 0.86], [0.7 * s, -1.42, 0.78], [1.15 * s, -1.08, 0.5]], &[brow; 3]), 0.04));
        // curls at the temples
        for q in [[1.5 * s, -0.62, 0.45], [1.66 * s, -0.3, -0.75], [1.45 * s, -0.55, -0.35]] {
            o.push(add(h.sphere(q, 0.42), 0.05));
        }
    }
    o.push(add(h.ell([0.0, -1.72, -0.18], [0.42, 0.52, 0.4]), 0.08));
    // mouth, drawn to one side
    let r = cfg.pick(0.16, 0.24);
    o.push(sub(h.vine(&[[-0.4, -1.62, -1.02], [0.05, -1.7, -0.92], [0.5, -1.58, -1.08]], &[r; 3]), 0.03));

    // hat: brim, crown with a dent, band, and a feather that lies back along the crown
    let c = Local::new(h.p(0.0, 0.15, 1.4), h.r * rot(-12.0, 5.0, 0.0), 1.0);
    let half = cfg.pick(0.32, 0.5);
    o.push(add(c.disc([0.0, 0.0, -half], [0.0, 0.0, half], 2.65, 2.75, 0.2), 0.0));
    o.push(add(c.disc([0.0, 0.0, 0.0], [0.0, 0.0, 2.1], 1.7, 1.2, 0.35), 0.15));
    o.push(sub(c.ell([0.0, 0.0, 2.5], [0.4, 1.1, 0.7]), 0.25));
    o.push(add(c.disc([0.0, 0.0, half], [0.0, 0.0, half + 0.5], 1.82, 1.75, 0.08), 0.0));
    let quill = cfg.r_feature(0.34);
    let plume = [[1.6, -0.5, 0.6], [1.75, 0.3, 1.5], [1.75, 1.3, 2.3], [1.6, 2.3, 2.6]];
    o.push(add(c.vine(&plume, &[quill, 1.35 * quill, 1.5 * quill, quill]), 0.05));
    o
}

// ---------------------------------------------------------------- luggage and snail

/// His pack with bedroll and frying pan, and the walking stick that leans against the post.
fn luggage(cfg: &Cfg) -> Vec<Op> {
    let k = facing(v(3.5, 3.0, GROUND - 0.1), 10.0);
    let n = Noise3::new(1.2, 41);
    let r = cfg.pick(0.32, 0.5);
    let mut o = vec![
        add(Displace(k.cuboid([0.0, 0.0, 2.1], [1.9, 1.35, 2.2], 0.75), move |p: V3| 0.15 * n.at(p), 0.2), 0.0),
        // flap
        add(k.cuboid([0.0, -0.1, 3.6], [1.95, 1.5, 0.75], 0.4), 0.05),
        // bedroll
        add(k.disc([-2.25, 0.0, 5.0], [2.25, 0.0, 5.0], 1.05, 1.05, 0.2), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(Ring(k.p(1.3 * s, 0.0, 5.0), k.dir(1.0, 0.0, 0.0), 1.02, r), 0.04));
        // side pocket
        o.push(add(k.ell([1.85 * s, 0.0, 1.4], [0.6, 0.95, 1.1]), 0.1));
        if !cfg.fdm {
            o.push(sub(Ring(k.p(2.25 * s, 0.0, 5.0), k.dir(1.0, 0.0, 0.0), 0.55, 0.13), 0.02));
        }
    }
    // pan: bottom outward, handle up over the bedroll
    o.push(add(k.disc([0.0, -1.1, 1.9], [0.0, -1.95, 1.9], 1.4, 1.15, 0.1), 0.03));
    let grip = cfg.r_haft(0.45);
    o.push(add(k.cone([0.0, -1.5, 3.0], [0.0, -1.3, 6.2], grip, grip + 0.08), 0.05));

    let (foot, top) = (v(5.0, -1.2, GROUND - 0.3), v(0.85, 2.05, 13.6));
    let wood = cfg.r_haft(0.48);
    o.push(add(Cone(foot, top, wood, wood + 0.05), 0.0));
    o.push(add(Sphere(top, 0.8), 0.15));
    o.push(add(Sphere(foot.lerp(top, 0.45), wood + 0.14), 0.2)); // a knot
    o
}

/// The snail, in good spirits and on the right way, its bundle on a stick across the shell.
fn snail(cfg: &Cfg) -> Vec<Op> {
    let k = facing(v(6.3, -7.2, GROUND - 0.1), 78.0);
    let mut o = vec![
        add(k.ell([0.0, 0.2, 0.35], [0.95, 3.0, 0.55]), 0.0),
        add(k.cone([0.0, -1.7, 0.6], [0.0, -2.9, 1.5], 0.7, 0.68), 0.35),
        add(k.sphere([0.0, -3.0, 1.65], 0.72), 0.2),
    ];
    let stalk = cfg.r_feature(0.32);
    for s in [-1.0, 1.0] {
        let eye = [0.62 * s, -3.4, 3.2];
        o.push(add(k.cone([0.32 * s, -3.0, 2.0], eye, stalk * 1.15, stalk), 0.08));
        o.push(add(k.sphere(eye, cfg.pick(0.45, 0.58)), 0.03));
    }
    // a smile
    let r = cfg.pick(0.13, 0.2);
    o.push(sub(k.vine(&[[-0.5, -3.5, 1.65], [0.0, -3.73, 1.42], [0.5, -3.5, 1.65]], &[r; 3]), 0.02));

    // shell with a spiral cut into both sides
    let (mid, big, wide) = ([0.0, 0.5, 2.25], 1.8, 1.25);
    o.push(add(k.ell(mid, [wide, big, big]), 0.05));
    let (turns, g) = cfg.choose((2.2, 0.16), (1.4, 0.24));
    for s in [-1.0, 1.0] {
        let pts: Vec<[f64; 3]> = linspace(0.0, 1.0, 26)
            .map(|t| {
                let rho = big * (0.93 - 0.8 * t);
                let (sin, cos) = (TAU * turns * t - 0.5 * PI).sin_cos();
                let x = wide * (1.0 - (rho / big).powi(2)).sqrt();
                [s * x, mid[1] + rho * cos, mid[2] + rho * sin]
            })
            .collect();
        o.extend(pts.windows(2).map(|w| sub(k.cone(w[0], w[1], g, g), 0.02)));
    }

    // stick, and the bundle with the two ends of its knot
    let wood = cfg.r_haft(0.45);
    o.push(add(k.cone([0.0, -1.3, 3.65], [0.0, 3.3, 5.0], wood, wood), 0.05));
    o.push(add(k.ell([0.0, 3.1, 4.05], [0.95, 0.95, 0.9]), 0.1));
    let end = cfg.r_feature(0.33);
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.0, 3.1, 4.95], [0.85 * s, 3.3, 5.75], 0.42, end), 0.05));
    }
    o
}
