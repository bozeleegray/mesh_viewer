//! Seahorse (#1093), Tiny beast on a 25 mm base: a chessboard lies on the sea floor, and its white knight has broken off. The
//! seahorse has wound its tail round the foot that was left, tucked in its chin and holds its breath: it is the knight now.
//! A hermit crab that lives in the black rook has come across the board, diagonally, and has noticed. Shown well over life size.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::insect::polygon;
use crate::kits::seahorse::{fin, Body, Skin, TAIL, TRUNK};
use crate::kits::sculpt::*;
use crate::noise::{Noise2, Noise3};
use crate::sdf::{add, rod, smax, sub, Cone, Ellipsoid, Func, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SEED: u64 = 10932;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Millimeters to one unit of the seahorse's body, which is made in the size of the Giant Seahorse.
const S: f64 = 0.4;
/// Millimeters to one unit of its head.
const HEAD: f64 = 0.42;
/// Middle of the knight's square, height of the board over the base top, edge of a square and turn of the board in degrees.
const FOOT: [f64; 2] = [0.6, 1.6];
const BOARD: f64 = 1.0;
const SQUARE: f64 = 4.8;
const TURN: f64 = 14.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut o = vec![board(cfg, h, r_top)];
    let top = h + BOARD;
    let at = |x: f64, y: f64, z: f64| v(x, y, top + z);
    pedestal(at(FOOT[0], FOOT[1], 0.0), &mut o);
    broken_knight(cfg, at(1.4, 7.5, 0.3), &mut o);
    pawn(cfg, &Local::new(at(6.4, -1.9, 0.0), M3::ID, 1.0), &mut o);
    starfish(cfg, at(6.4, -1.9, 4.1), &mut o);
    // a taken pawn, sinking into the sand beside the board
    pawn(cfg, &Local::new(at(-8.2, 3.6, -1.9), rot(-24.0, 22.0, 0.0), 1.0), &mut o);
    coral(cfg, v(7.4, 5.6, h), &mut o);
    hermit(cfg, at(-3.6, -4.7, 0.0), &mut o);
    let crown = seahorse(cfg, at(FOOT[0], FOOT[1], 0.0), &mut o);
    figure(finish(cfg, DIAM, 0.1, cfg.pick(0.03, 0.08), &o)?, &[("top", crown - h)])
}

// ---------------------------------------------------------------- the seahorse
/// Returns the height of the crown of its head, without the coronet.
fn seahorse(cfg: &Cfg, foot: V3, o: &mut Vec<Op>) -> f64 {
    let fwd = v(-0.75, -0.66, 0.0).unit();
    let left = UP.cross(fwd);
    let place = |f: f64, s: f64, z: f64| foot + fwd * f + left * s + UP * z;
    // center (forward, left, up; mm), half depth, half width over half depth, tail share
    let mut rows = vec![
        ([1.6, 0.0, 15.4], 0.95, 0.85, 0.0), ([1.0, 0.0, 14.0], 1.1, 0.82, 0.0), ([0.6, 0.0, 12.4], 1.4, 0.78, 0.0),
        ([0.95, 0.0, 10.4], 1.95, 0.78, 0.0), ([1.5, 0.0, 8.4], 2.2, 0.78, 0.0), ([1.6, 0.0, 6.5], 1.8, 0.78, 0.0),
        ([1.75, 0.05, 4.95], 1.28, 0.86, 0.35),
    ];
    // twice round the stem, then along the foot and up into a curl
    for (deg, r, z, thick) in [
        (22.0, 1.7, 3.95, 1.0), (80.0, 1.58, 3.25, 0.86), (145.0, 1.5, 2.72, 0.76), (215.0, 1.45, 2.28, 0.69), (290.0, 1.45, 1.9, 0.63),
        (360.0, 1.52, 1.56, 0.59), (425.0, 1.8, 1.28, 0.56), (465.0, 2.3, 1.15, 0.54),
    ] {
        let a = f64::to_radians(deg);
        rows.push(([r * a.cos(), r * a.sin(), z], thick, 0.98, 1.0));
    }
    let (sn, cs) = f64::to_radians(500.0).sin_cos();
    for (r, z, thick) in [(3.05, 1.2, 0.53), (4.0, 1.5, 0.52), (4.65, 2.3, 0.51), (4.4, 3.25, 0.5), (3.5, 3.5, 0.49), (3.05, 2.8, 0.48)] {
        rows.push(([r * cs, r * sn, z], cfg.pick(thick, f64::max(thick, 0.55)), 1.0, 1.0));
    }
    let keys: Vec<_> = rows.iter().map(|(p, r, flat, tail)| ((fwd * p[0] + left * p[1] + UP * p[2]) / S, r / S, *flat, *tail)).collect();
    let (trunk_rings, tail_rings) = cfg.choose((9.0, 26.0), (8.0, 18.0));
    let body = Body::new(&keys, 10, -left, cfg.pick(1.35, 1.1), (trunk_rings, tail_rings));
    // point on the skin, direction outward, half depth of the body there; in mm
    let on_skin = |ring: f64, a: f64| {
        let (p, d, r) = body.at(ring, a);
        (foot + p * S, d, r * S)
    };
    o.push(add(Skin { body: body.clone(), pits: Noise3::new(1.0, SEED), c: foot, s: S }, 0.0));

    // a spine where ring and ridge cross, every third ring with longer ones
    let mut i = 1.0;
    while i < body.end() - 6.0 {
        let (trunk, long) = (i < trunk_rings + 0.5, i as usize % 3 == 1);
        for &a in if trunk { &TRUNK[..] } else { &TAIL[..] } {
            if !trunk && (cfg.fdm || !long) {
                continue;
            }
            let (p, d, r) = on_skin(i, a);
            let k = (0.12 * r + 0.13) * if long { 1.7 } else { 1.0 } * if a.abs() > 100.0 { 1.3 } else { 1.0 };
            let up = if trunk { UP * 0.25 } else { v(0.0, 0.0, 0.0) };
            let w = 0.12 * r + 0.14;
            o.push(add(Cone(p - d * 0.25, p + (d + up).unit() * k, cfg.pick(w, w.max(0.5)), cfg.pick(0.13, 0.42)), 0.08));
        }
        i += 1.0;
    }

    // fin on the lower back
    let (p, d, _) = on_skin(trunk_rings - 1.6, 180.0);
    let (q, _, _) = on_skin(trunk_rings - 3.0, 180.0);
    let l = Local::new(p + (q - p) * 0.5 - d * 0.25, basis(q - p, d), S);
    o.push(add(fin(l, 3.6, 6.4, 6.0, cfg.pick(1.1, 1.35), 0.4, 0.6, cfg.pick(0.26, 0.2)), 0.15));

    // locks of skin down the nape, cut like the mane of a chess knight
    for i in 0..5 {
        let (p, d, _) = on_skin(0.25 + 0.75 * f64::from(i), 180.0);
        let k = 1.0 - 0.09 * f64::from(i);
        let tip = p + d * (1.0 * k) - UP * (0.35 * k);
        o.push(add(vine(&[p - d * 0.4, p + d * (0.45 * k) + UP * (0.18 * k), tip], &[0.56, 0.48, cfg.pick(0.28, 0.45)]), 0.1));
    }
    head(cfg, &Local::new(place(2.4, 0.0, 16.2), basis(UP, -(fwd + left * 0.2)) * rot(27.0, 0.0, 0.0), HEAD), o)
}

/// Chin tucked in, cheeks full of held breath, eyes rolled down at the hermit crab. The frame looks along -y.
fn head(cfg: &Cfg, l: &Local, o: &mut Vec<Op>) -> f64 {
    let fine = !cfg.fdm;
    o.push(add(l.ell([0.0, 0.0, 0.3], [2.6, 3.4, 2.9]), 0.3));
    o.push(add(l.cone([0.0, 1.0, -0.6], [0.0, 2.7, -2.4], 2.5, 2.3), 0.35));
    o.push(add(l.cone([0.0, -2.0, -0.1], [0.0, -4.6, -0.6], 2.0, 1.45), 0.3));
    o.push(add(l.vine(&[[0.0, -3.8, -0.5], [0.0, -6.0, -0.95], [0.0, -8.0, -1.1], [0.0, -9.6, -1.05]], &[1.5, 1.22, 1.18, 1.4]), 0.12));
    o.push(add(l.ell([0.0, -9.9, -1.2], [1.45, 1.05, 1.3]), 0.1));
    // lips pressed together
    let lips = [[-1.35, -10.1, -1.55], [-0.75, -10.8, -1.3], [0.0, -11.0, -1.2], [0.75, -10.8, -1.3], [1.35, -10.1, -1.55]];
    o.push(sub(l.vine(&lips, &[0.25, 0.32, 0.36, 0.32, 0.25]), 0.04));
    if fine {
        for y in [-5.7, -6.9, -8.1] {
            o.push(add(Ring(l.p(0.0, y, -0.95 + 0.06 * (y + 6.0)), l.dir(0.0, 1.0, 0.13), 1.17 * l.s, 0.09), 0.05));
        }
    }
    for s in SIDES {
        o.push(add(l.ell([s * 1.55, -1.9, -1.0], [1.35, 1.55, 1.4]), 0.12)); // full cheek
        o.push(add(l.ell_r([s * 1.45, 1.4, -1.2], [1.45, 2.3, 2.2], rot(12.0, 0.0, s * 8.0)), 0.18)); // gill cover
        let slit = [[s * 2.1, 3.1, 0.7], [s * 2.45, 3.6, -0.6], [s * 2.1, 3.4, -2.2], [s * 1.3, 2.6, -3.3]];
        o.push(sub(l.vine(&slit, &[0.25, 0.4, 0.4, 0.25]), 0.06));

        // eye turret, eyeball under a heavy lid, pupil low and to the front
        let e = l.p(s * 2.15, -0.9, 1.05);
        let d = l.dir(s, -0.4, 0.1);
        o.push(add(disc(e - d * (1.7 * l.s), e + d * (0.1 * l.s), 1.95 * l.s, 1.7 * l.s, 0.12), 0.12));
        let (r, thick) = (1.45 * l.s, cfg.pick(0.13, 0.2));
        o.push(add(Sphere(e, r), 0.02));
        let look = (d + l.dir(0.0, -0.55, -0.85) * 0.62).unit();
        o.push(sub(Sphere(e + look * (r + 0.05), cfg.pick(0.23, 0.28)), 0.02));
        let n = (l.dir(0.0, 0.12, 1.0) + d * 0.1).unit();
        let lid = move |p: V3| smax((p - e).len() - r - thick, 0.05 - (p - e).dot(n), 0.06);
        o.push(add(Func(lid, e - V3::splat(r + 0.3), e + V3::splat(r + 0.3)), 0.03));

        // spines over the eye and on the cheek
        o.push(add(l.cone([s * 1.7, -0.2, 2.2], [s * 2.5, 0.3, 4.0], 0.9, cfg.pick(0.4, 1.05)), 0.08));
        o.push(add(l.cone([s * 1.6, 0.4, -2.6], [s * 2.3, 0.3, -4.2], 0.85, cfg.pick(0.4, 1.05)), 0.08));
        // small fin behind the gill, spread for balance
        let z = l.dir(0.0, 0.0, 1.0);
        let y = l.dir(s * 0.75, 1.0, 0.0);
        let f = Local::new(l.p(s * 2.1, 3.0, -0.9), M3([y.cross(z), y, z]), l.s);
        o.push(add(fin(f, 1.7, 3.6, 4.0, cfg.pick(1.0, 1.3), 0.4, 0.2, cfg.pick(0.22, 0.15)), 0.1));
    }
    // coronet: five blunt points on a stalk
    let c = Local::new(l.p(0.0, 0.9, 2.5), l.r * rot(-20.0, 0.0, 0.0), l.s);
    o.push(add(c.cone([0.0, 0.0, -0.4], [0.0, 0.0, 1.8], 1.75, 1.4), 0.2));
    for a in linspace(0.25 * TAU, 1.05 * TAU, 5) {
        let q = |r: f64, z: f64| [r * a.cos(), r * a.sin(), z];
        o.push(add(c.vine(&[q(0.7, 1.4), q(1.5, 2.5), q(2.25, 3.9)], &[1.1, 0.95, cfg.pick(0.5, 1.05)]), 0.06));
    }
    l.p(0.0, 0.0, 3.2)[2]
}

// ---------------------------------------------------------------- chess pieces
/// Piece from the lathe: its outline as (radius, height), first and last point on the axis side at radius -1.
fn turned(l: &Local, outline: &'static [[f64; 2]]) -> Op {
    let (l, r) = (*l, outline.iter().map(|q| q[0]).fold(0.0, f64::max));
    let (lo, hi) = (outline[0][1], outline[outline.len() - 1][1]);
    let e = l.r.extent(v(r, r, (hi - lo) / 2.0)) * l.s;
    let c = l.p(0.0, 0.0, (lo + hi) / 2.0);
    let f = move |p: V3| {
        let q = l.local(p);
        l.s * (polygon([q[0].hypot(q[1]), q[2]], outline) - 0.05)
    };
    add(Func(f, c - e - V3::splat(0.1), c + e + V3::splat(0.1)), 0.0)
}

/// Foot and stem of the white knight; the stem ends in a break.
fn pedestal(c: V3, o: &mut Vec<Op>) {
    const FOOT_LINE: [[f64; 2]; 12] = [
        [-1.0, -0.5], [2.4, -0.5], [2.4, 0.3], [2.2, 0.5], [1.95, 0.56], [1.95, 0.76], [1.55, 0.98], [1.1, 1.35], [0.92, 1.9], [0.85, 3.0],
        [0.85, 4.9], [-1.0, 4.9],
    ];
    o.push(turned(&Local::new(c, M3::ID, 1.0), &FOOT_LINE));
    // splinters of the break
    for (x, y, z) in [(0.45, 0.2, 0.75), (-0.3, 0.4, 0.45), (-0.05, -0.4, 0.6)] {
        o.push(add(Cone(c + v(x, y, 4.6), c + v(x * 1.1, y * 1.1, 4.9 + z), 0.42, 0.24), 0.05));
    }
}

fn pawn(cfg: &Cfg, l: &Local, o: &mut Vec<Op>) {
    const LINE: [[f64; 2]; 14] = [
        [-1.0, -0.5], [1.65, -0.5], [1.65, 0.3], [1.5, 0.5], [1.3, 0.56], [1.3, 0.76], [0.95, 1.1], [0.76, 1.7], [0.66, 2.8], [1.05, 3.0],
        [1.05, 3.25], [0.7, 3.4], [0.6, 4.0], [-1.0, 4.0],
    ];
    o.push(turned(l, &LINE));
    o.push(add(l.sphere([0.0, 0.0, 4.1], 1.05), 0.05));
    for (a, z, r) in [(4.3f64, 1.0, 1.0), (5.4, 0.35, 1.6), (4.9, 1.9, 0.72)] {
        let d = v(a.cos(), a.sin(), 0.25);
        barnacle(cfg, l.p(d[0] * r, d[1] * r, z), l.dir(d[0], d[1], d[2]), o);
    }
}

fn barnacle(cfg: &Cfg, p: V3, d: V3, o: &mut Vec<Op>) {
    o.push(add(disc(p - d * 0.25, p + d * 0.32, 0.55, 0.36, 0.06), 0.05));
    if !cfg.fdm {
        o.push(sub(Sphere(p + d * 0.38, 0.19), 0.03));
    }
}

/// A starfish over the head of the pawn, which has got itself crowned.
fn starfish(cfg: &Cfg, c: V3, o: &mut Vec<Op>) {
    for i in 0..5 {
        let a = 0.35 + TAU * f64::from(i) / 5.0;
        let q = |polar: f64, r: f64| {
            let t = polar.to_radians();
            c + v(a.cos() * t.sin(), a.sin() * t.sin(), t.cos()) * r
        };
        let arm = [q(0.0, 1.2), q(35.0, 1.2), q(68.0, 1.2), q(92.0, 1.45)];
        o.push(add(vine(&arm, &[0.5, 0.45, 0.4, cfg.pick(0.3, 0.45)]), 0.12));
        if !cfg.fdm {
            for (polar, r) in [(18.0, 1.63), (38.0, 1.6), (58.0, 1.55)] {
                o.push(add(Sphere(q(polar, r), 0.14), 0.04));
            }
        }
    }
    o.push(add(Sphere(c + UP * 1.62, 0.2), 0.05));
}

/// The white knight's head, lying where it fell: a flat carving in the shape of a horse's head. x: toward the mane, y: up the
/// piece, z: across it.
fn broken_knight(cfg: &Cfg, c: V3, o: &mut Vec<Op>) {
    const SHAPE: [[f64; 2]; 19] = [
        [-1.1, 0.1], [-0.4, -0.25], [0.2, 0.15], [0.7, -0.2], [1.25, 0.0], [1.5, 1.2], [1.55, 2.6], [1.2, 3.9], [0.6, 4.7], [0.3, 5.6],
        [-0.25, 4.95], [-1.0, 4.5], [-2.1, 3.4], [-2.55, 2.8], [-2.3, 2.1], [-1.7, 2.0], [-1.1, 2.4], [-0.45, 2.3], [-0.9, 1.4],
    ];
    let l = Local::new(c, rot(-4.0, 7.0, 0.0) * M3([v(0.0, 1.0, 0.0), v(-1.0, 0.0, 0.0), UP]), 1.0);
    let f = move |p: V3| {
        let q = l.local(p);
        // thinner toward the mane and the muzzle
        let half = 0.95 - 0.09 * (q[0] + 0.3).abs();
        smax(polygon([q[0], q[1]], &SHAPE), q[2].abs() - half, 0.45) * 0.95
    };
    let (m, e) = (l.p(-0.5, 2.7, 0.0), l.r.extent(v(2.1, 3.0, 1.0)));
    o.push(add(Func(f, m - e, m + e), 0.05));
    o.push(add(l.ell([-0.35, 3.3, 0.55], [0.85, 0.95, 0.5]), 0.15)); // jaw
    o.push(add(l.sphere([-0.7, 4.05, 0.75], 0.3), 0.05)); // eye
    let w = cfg.pick(0.13, 0.2);
    o.push(sub(l.vine(&[[-2.4, 2.6, 0.78], [-1.9, 2.65, 0.85], [-1.45, 2.85, 0.9]], &[w]), 0.03)); // mouth
    o.push(sub(l.sphere([-2.1, 3.05, 0.85], w * 1.3), 0.03)); // nostril
    for y in [0.9, 1.75, 2.6, 3.45] {
        o.push(sub(l.vine(&[[0.45, y + 0.35, 0.95], [1.0, y + 0.1, 0.9], [1.65, y - 0.3, 0.7]], &[w, w * 1.3, w * 1.5]), 0.04)); // mane
    }
}

// ---------------------------------------------------------------- the neighbor
/// Hermit crab in the black rook, caught halfway across two squares.
fn hermit(cfg: &Cfg, c: V3, o: &mut Vec<Op>) {
    const LINE: [[f64; 2]; 14] = [
        [-1.0, 0.0], [1.7, 0.0], [1.7, 0.45], [1.5, 0.62], [1.35, 0.66], [1.35, 0.88], [1.12, 1.25], [1.02, 1.9], [1.0, 2.9], [1.45, 3.3],
        [1.45, 3.55], [1.4, 3.65], [1.4, 4.7], [-1.0, 4.7],
    ];
    let fwd = v(0.3, -0.95, 0.0).unit();
    let l = Local::new(c, basis(UP, -fwd), 1.0); // -y: forward
    let rook = Local::new(l.p(0.0, 0.0, 0.85), l.r * rot(-11.0, 0.0, 0.0), 1.15);
    o.push(turned(&rook, &LINE));
    // battlements: a hollow and slots across it
    o.push(sub(rook.disc([0.0, 0.0, 3.95], [0.0, 0.0, 5.5], 0.85, 0.85, 0.05), 0.03));
    let slots = cfg.choose(3, 2);
    for i in 0..slots {
        let turn = rot(0.0, 0.0, 30.0 + 180.0 * f64::from(i) / f64::from(slots));
        o.push(sub(rook.cuboid_r([0.0, 0.0, 4.75], [2.2, cfg.pick(0.24, 0.3), 0.5], 0.04, turn), 0.03));
    }
    let b = rook.dir(-0.5, -1.0, 0.2);
    barnacle(cfg, rook.p(-0.45, -0.9, 2.3), b, o);

    // soft hind part under the rook, which carries it; shell, face
    o.push(add(l.cone([0.0, 0.1, -0.1], [0.0, 0.1, 1.3], 1.25, 1.1), 0.1));
    o.push(add(l.ell([0.0, -1.7, 1.15], [1.15, 1.2, 0.85]), 0.25));
    o.push(add(l.ell([0.0, -2.5, 0.95], [0.75, 0.55, 0.55]), 0.15));
    let leg = cfg.pick(0.42, 0.5);
    for s in SIDES {
        // stalked eyes, looking up at the new knight
        let e = l.p(s * 0.62, -2.6, 2.95);
        o.push(add(Cone(l.p(s * 0.4, -2.1, 1.6), e, 0.36, cfg.pick(0.32, 0.45)), 0.08));
        o.push(add(Sphere(e, 0.52), 0.04));
        if !cfg.fdm {
            o.push(sub(Sphere(e + (l.dir(0.0, -0.75, 0.0) + UP * 0.45).unit() * 0.54, 0.2), 0.02));
            // feelers, laid back along the rook's foot
            o.push(add(l.vine(&[[s * 0.75, -2.5, 1.3], [s * 1.5, -2.45, 1.75], [s * 2.0, -1.6, 1.75]], &[0.3, 0.26, 0.24]), 0.05));
        }
        for i in 0..3 {
            let i = f64::from(i);
            let (hip, knee) = ([s * 0.7, -1.7 + 0.35 * i, 1.0], [s * (2.15 + 0.1 * i), -1.75 + 1.05 * i, 1.45]);
            let toe = [s * (2.95 + 0.12 * i), -2.2 + 1.45 * i, 0.05];
            o.push(add(l.cone(hip, knee, leg * 1.1, leg), 0.08));
            o.push(add(l.cone(knee, toe, leg * 1.05, cfg.pick(0.27, 0.45)), 0.05));
        }
    }
    // the big claw lifted, the small one on the board
    claw(cfg, &l, [0.8, -2.1, 1.1], [1.75, -3.1, 1.2], [1.75, -3.35, 2.4], 1.0, o);
    claw(cfg, &l, [-0.8, -2.2, 1.0], [-1.55, -3.0, 0.75], [-1.25, -4.0, 0.5], 0.72, o);
}

/// Claw on an arm: shoulder, wrist, and the middle of the hand; two fingers beyond it, a little open.
fn claw(cfg: &Cfg, l: &Local, shoulder: [f64; 3], wrist: [f64; 3], hand: [f64; 3], k: f64, o: &mut Vec<Op>) {
    let r = cfg.pick(0.42, 0.5);
    o.push(add(l.cone(shoulder, wrist, r, r), 0.08));
    let (w, c) = (l.at(V3(wrist)), l.at(V3(hand)));
    let d = (c - w).unit();
    let m = basis(d, l.dir(0.0, -1.0, 0.35)); // the fingers open along the first axis
    o.push(add(Cone(w, c, r, 0.5 * k), 0.08));
    o.push(add(Ellipsoid(c, v(0.85, 0.58, 0.85) * k, m), 0.08));
    for s in SIDES {
        let q = |x: f64, z: f64| c + (m.0[0] * (s * x) + m.0[2] * z) * k;
        let tip = cfg.pick(0.22, 0.45);
        o.push(add(vine(&[q(0.45, 0.4), q(0.72, 1.05), q(0.34, 1.75)], &[0.45 * k, f64::max(0.36 * k, tip), tip]), 0.03));
    }
}

// ---------------------------------------------------------------- the sea floor
/// Chessboard with a broken edge, half under the sand.
fn board(cfg: &Cfg, h: f64, r_top: f64) -> Op {
    let (n1, n2) = (Noise2::new(3.1, SEED), Noise2::new(0.8, SEED + 1));
    let (sn, cs) = TURN.to_radians().sin_cos();
    let (lift, seam, hatch) = (cfg.pick(0.13, 0.18), cfg.pick(0.12, 0.0), cfg.pick(0.1, 0.0));
    ground(h, r_top, 2.6, move |x, y| {
        let (dx, dy) = (x - FOOT[0], y - FOOT[1]);
        let (a, b) = ((dx * cs + dy * sn) / SQUARE + 0.5, (dy * cs - dx * sn) / SQUARE + 0.5);
        let edge = |t: f64| (0.5 - (modulo(t, 1.0) - 0.5).abs()) * SQUARE;
        let e = edge(a).min(edge(b));
        let light = modulo(a.floor() + b.floor(), 2.0) > 0.5;
        let side = if light { lift } else { -lift };
        let mut z = BOARD + side * step(0.0, 0.16, e) - seam * step(0.2, 0.0, e);
        if !light {
            z -= hatch * (0.5 + 0.5 * ((a + b) * SQUARE * TAU / 0.95).cos()) * step(0.25, 0.45, e);
        }
        let ripple = 0.5 + 0.5 * (2.6 * (0.4 * x + y) + 2.0 * n1.at(x, y)).sin();
        let sand = 0.42 + 0.26 * ripple.powf(1.5) + 0.05 * n2.at(x, y);
        // drifts: behind, over the fallen knight, and round the taken pawn
        let drift = (0.85 * bump((x + 0.8).hypot(1.3 * (y - 8.6)), 6.0)).max(0.9 * bump((x + 8.6).hypot(y - 4.0), 4.5));
        let sand = sand + drift;
        // the break runs wide of the hermit crab's legs
        let broken = 9.4 + 1.3 * n1.at(1.3 * x + 20.0, 1.3 * y) + 1.3 * bump((x + 4.0).hypot(y + 8.0), 6.0);
        lerp(sand, z.max(sand), step(broken + 0.15, broken - 0.15, x.hypot(y)))
    })
}

/// A small branching coral.
fn coral(cfg: &Cfg, c: V3, o: &mut Vec<Op>) {
    o.push(add(Ellipsoid(c + UP * 0.45, v(1.35, 1.15, 0.75), M3::ID), 0.2));
    let thin = cfg.pick(0.42, 0.52);
    let branches: [(&[[f64; 3]], f64); 6] = [
        (&[[0.0, 0.0, 0.5], [0.15, 0.1, 2.4], [-0.1, 0.4, 4.3], [0.1, 0.6, 6.4]], 0.72),
        (&[[0.1, 0.1, 2.0], [0.9, 0.0, 3.2], [1.2, -0.2, 5.0]], 0.56),
        (&[[0.1, 0.2, 2.9], [-0.7, 0.9, 4.2], [-0.9, 1.3, 5.6]], 0.54),
        (&[[1.0, -0.05, 3.6], [1.75, 0.35, 4.4]], 0.48),
        (&[[0.0, 0.45, 4.6], [0.75, 0.8, 5.6]], 0.48),
        (&[[0.0, 0.0, 0.8], [-0.6, -1.0, 1.7], [-0.75, -1.35, 2.9]], 0.55),
    ];
    for (line, r) in branches {
        let p: Vec<V3> = line.iter().map(|q| c + V3(*q)).collect();
        let tip = p[p.len() - 1];
        o.push(add(vine(&p, &[r, thin]), 0.12));
        o.push(add(Sphere(tip, thin + 0.12), 0.05));
    }
    // pebbles and a ribbon of weed washed against its foot
    for (x, y, r) in [(-2.1, 1.6, 0.6), (-1.2, 2.6, 0.45), (1.6, -2.3, 0.5)] {
        o.push(add(Ellipsoid(c + v(x, y, 0.75), v(r * 1.3, r, r * 0.8), rot(0.0, 0.0, 40.0 * x)), 0.05));
    }
    let weed: Vec<V3> = [[1.3, -3.4, 0.9], [0.9, -2.4, 1.0], [1.5, -1.6, 0.95], [1.0, -0.7, 0.9]].iter().map(|q| c + V3(*q)).collect();
    o.push(add(Tube::new(&spline(&weed, 6), &[0.34; 19], false), 0.08));
    o.push(add(rod(weed[1], weed[1] + v(-0.6, 0.45, 0.0), 0.32), 0.06));
}
