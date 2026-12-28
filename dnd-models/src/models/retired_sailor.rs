//! Retired Sailor (#1744), Medium NPC, 25 mm base: seated on a keg in the tavern, arms flung wide to show how big the
//! fish was that got away. The one that did not is nailed to a plaque beside him, a finger long, and the parrot on his
//! shoulder has heard the story before: it looks the other way and yawns.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::person::open_hand;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Sphere, Tube};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const KEG: V3 = at0(0.0, 2.6);
const TABLE: V3 = at0(7.0, 1.3);
const TOP: f64 = 6.5;

const fn at0(x: f64, y: f64) -> V3 {
    v(x, y, H)
}

/// Floor boards, front to back, with butt joints, nails and a little grain.
fn boards(x: f64, y: f64) -> f64 {
    let u = (x + 1.3) / 2.8;
    let i = u.floor();
    let side = (u - i).min(1.0 - (u - i)) * 2.8;
    let w = y + 4.1 * (2.3 * i).sin();
    let end = (w - 9.0 * (w / 9.0).round()).abs();
    let nail = ((u - i - 0.5).abs() * 2.8 - 0.75).hypot(end - 0.75);
    let joint = side.min(end);
    let grain = 0.035 * (9.0 * (u - i) + 0.7 * (0.8 * y + i).sin()).sin();
    0.42 * ((joint - 0.08) / 0.2).clamp(0.0, 1.0) + 0.05 * (4.0 * i).sin() + grain + 0.13 * ((0.4 - nail) / 0.12).clamp(0.0, 1.0)
}

fn keg(cfg: &Cfg) -> Vec<Op> {
    let c = |z: f64| KEG + UP * z;
    let r = |z: f64| 3.25 - 0.55 * ((z - 3.2) / 3.1).powi(2);
    let zs: Vec<f64> = linspace(0.2, 6.3, 9).collect();
    let mut o: Vec<Op> = zs.windows(2).map(|z| add(Cone(c(z[0]), c(z[1]), r(z[0]), r(z[1])), 0.0)).collect();
    // the round ends of the cones above the head
    o.push(sub(Disc(c(6.3), c(11.0), 5.0, 0.05), 0.05));
    if !cfg.fdm {
        for a in round(16, 0.1) {
            let p: Vec<V3> = zs.iter().map(|&z| c(z) + v(a.cos(), a.sin(), 0.0) * (r(z) + 0.03)).collect();
            o.push(sub(Tube::new(&p, &[0.1; 9], true), 0.04));
        }
    }
    for z in [0.75, 2.1, 4.3, 5.65] {
        o.push(add(Disc(c(z - 0.36), c(z + 0.36), r(z) + cfg.pick(0.2, 0.3), 0.08), 0.03));
    }
    o
}

/// Tiny proud fish, its left side toward -y, head toward -x.
fn fish(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([-0.2, 0.0, 0.0], [1.35, 0.5, 0.62]), 0.05),
        add(l.cone([0.8, 0.0, 0.0], [1.35, 0.0, 0.0], 0.36, 0.3), 0.15),
        add(l.tube(&[[-0.4, 0.05, 0.5], [0.0, 0.05, 0.85], [0.5, 0.05, 0.5]], &[cfg.pick(0.3, 0.45)]), 0.08),
        add(l.sphere([-0.95, -0.42, 0.12], cfg.pick(0.2, 0.3)), 0.02),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([1.2, 0.0, 0.0], [1.85, 0.0, s * 0.62], 0.32, cfg.pick(0.3, 0.45)), 0.05));
    }
    if !cfg.fdm {
        o.push(sub(l.tube(&[[-0.6, -0.5, 0.42], [-0.45, -0.55, 0.0], [-0.6, -0.5, -0.4]], &[0.08]), 0.03)); // gill
        o.push(sub(l.tube(&[[-1.55, -0.2, -0.12], [-1.15, -0.45, -0.18]], &[0.08]), 0.03)); // mouth
        for x in [-0.1, 0.25, 0.6] {
            o.push(sub(l.tube(&[[x, -0.5, 0.3], [x + 0.15, -0.55, 0.0], [x, -0.5, -0.3]], &[0.06]), 0.02));
        }
    }
    o
}

/// Sea chest with the trophy on it: an oval plaque far too grand for its fish.
fn trophy(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-6.9, 1.2, 0.2), rot(0.0, 0.0, -16.0), 1.0);
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 1.1], [2.6, 1.8, 1.1], 0.12), 0.03),
        add(l.cuboid([0.0, 0.0, 2.55], [2.75, 1.95, 0.45], 0.18), 0.03),
    ];
    for x in [-1.7, 1.7] {
        o.push(add(l.cuboid([x, 0.0, 1.5], [0.36, 2.05, 1.52], 0.08), 0.03));
        for z in [0.6, 1.5, 2.55] {
            o.push(add(l.sphere([x, -2.05, z], cfg.pick(0.2, 0.28)), 0.03));
        }
    }
    o.push(add(l.cuboid([0.0, -1.95, 1.75], [0.55, 0.25, 0.6], 0.1), 0.03)); // lock
    if !cfg.fdm {
        o.push(sub(l.cone([0.0, -2.25, 1.8], [0.0, -2.25, 1.5], 0.13, 0.08), 0.02));
        o.push(sub(l.cone([-2.6, -1.82, 0.95], [2.6, -1.82, 0.95], 0.07, 0.07), 0.02));
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 2.6, -0.8, 1.8], [s * 2.95, -0.5, 1.3], [s * 2.95, 0.5, 1.3], [s * 2.6, 0.8, 1.8]], &[cfg.pick(0.34, 0.48)]), 0.06)); // rope handle
    }
    // the plaque leans back on a strut
    let k = Local(l.p(0.0, -0.75, 4.95), l.r * rot(-14.0, 0.0, 0.0), 1.0);
    let oval = move |rx: f64, rz: f64, y0: f64, y1: f64| {
        let e = V3::splat(rx + 0.3);
        Func(move |p: V3| {
            let q = k.r.inv(p - k.c);
            let d = ((q[0] / rx).hypot(q[2] / rz) - 1.0) * rz * 0.9;
            smax(d, (y0 - q[1]).max(q[1] - y1), 0.12)
        }, k.c - e, k.c + e)
    };
    o.push(add(oval(2.85, 2.05, -0.1, cfg.pick(0.65, 1.0)), 0.03));
    o.push(add(oval(2.45, 1.65, -0.38, 0.4), 0.03));
    o.push(add(k.cone([0.0, 0.5, 0.4], [0.0, 1.75, -1.9], 0.45, 0.5), 0.1));
    o.extend(fish(cfg, &Local(k.p(-0.1, -0.5, 0.28), k.r, 1.0)));
    o.push(add(k.cuboid([0.0, -0.42, -0.98], [0.95, 0.2, 0.27], 0.05), 0.02)); // name plate
    o
}

/// Round table: a ship in a bottle, open toward the viewer, and a mug knocked over by the story.
fn table(cfg: &Cfg) -> Vec<Op> {
    let c = |z: f64| TABLE + UP * z;
    let l = Local(TABLE, rot(0.0, 0.0, 14.0), 1.0);
    let mut o = vec![
        add(union![0.4; Cone(c(0.4), c(2.4), 0.75, 0.95), Cone(c(2.4), c(5.8), 0.95, 0.65)], 0.1),
        add(Disc(c(TOP - 0.95), c(TOP), 3.2, 0.2), 0.06),
        add(Cone(c(TOP - 1.7), c(TOP - 0.8), 0.75, 1.6), 0.2),
    ];
    for z in [2.0, 2.8] {
        o.push(add(hoop(c(z), UP, 0.95, cfg.pick(0.28, 0.36)), 0.05));
    }
    for a in round(3, 0.5) {
        let d = v(a.cos(), a.sin(), 0.0);
        o.push(add(curve(&[c(1.6), c(1.25) + d * 1.3, c(0.6) + d * 2.4], &[0.62, 0.55, 0.62]), 0.12));
    }
    if !cfg.fdm {
        for x in [-1.9, -0.65, 0.65, 1.9] {
            o.push(sub(l.cone([x, -3.4, TOP], [x, 3.4, TOP], 0.09, 0.09), 0.03));
        }
    }
    // bottle on two chocks
    let b = Local(c(TOP) + v(-0.3, 1.1, 2.1), rot(0.0, 0.0, 6.0), 1.0);
    for x in [-1.2, 1.2] {
        o.push(add(b.cuboid([x, 0.0, -1.65], [0.4, 1.25, 0.6], 0.08), 0.03));
    }
    o.push(add(union![0.45; Disc(b.p(-2.4, 0.0, 0.0), b.p(1.7, 0.0, 0.0), 1.85, 0.45), Cone(b.p(1.5, 0.0, 0.0), b.p(2.5, 0.0, 0.0), 1.0, 0.62), Cone(b.p(2.4, 0.0, 0.0), b.p(3.3, 0.0, 0.0), 0.6, 0.55)], 0.04));
    o.push(add(hoop(b.p(3.15, 0.0, 0.0), b.dir(1.0, 0.0, 0.0), 0.55, cfg.pick(0.26, 0.36)), 0.04));
    o.push(add(b.cone([3.3, 0.0, 0.0], [3.75, 0.0, 0.0], 0.45, 0.4), 0.03)); // cork
    o.push(sub(b.cuboid([-0.35, -1.7, cfg.pick(0.1, 0.05)], [cfg.pick(1.45, 1.35), cfg.pick(1.65, 0.75), cfg.pick(0.95, 0.62)], cfg.pick(0.35, 0.25)), 0.1));
    // sea, hull, masts and square sails
    o.push(add(b.cuboid([-0.35, -0.5, -0.85], [1.5, 0.75, 0.25], 0.1), 0.05));
    o.push(add(b.tube(&[[-1.35, -0.8, -0.1], [-0.9, -0.85, -0.4], [0.1, -0.85, -0.4], [0.75, -0.8, -0.05]], &[0.28, 0.34, 0.34, cfg.pick(0.28, 0.4)]), 0.05));
    for (x, w, h) in if cfg.fdm { vec![(-0.35, 0.75, 0.35)] } else { vec![(-0.85, 0.34, 0.4), (0.05, 0.42, 0.46)] } {
        o.push(add(b.cone([x, -0.35, -0.4], [x, -0.35, 1.2], 0.32, 0.32), 0.03));
        o.push(add(b.cuboid([x, cfg.pick(-0.55, -0.85), cfg.pick(0.46, 0.35)], [w, 0.34, h], 0.1), 0.02));
        if !cfg.fdm {
            o.push(sub(b.cone([x - w, -0.92, 0.46], [x + w, -0.92, 0.46], 0.09, 0.09), 0.02)); // topsail over the course
        }
    }
    // mug on its side, the ale over the edge of the table
    let m = Local(c(TOP) + v(1.35, -1.55, 1.12), rot(0.0, 0.0, 14.0), 1.0);
    o.push(add(Disc(m.p(0.0, 1.0, 0.0), m.p(0.0, -1.2, 0.0), 1.2, 0.1), 0.05));
    for y in [0.7, -0.85] {
        o.push(add(hoop(m.p(0.0, y, 0.0), m.dir(0.0, 1.0, 0.0), 1.15, cfg.pick(0.24, 0.34)), 0.04));
    }
    o.push(sub(Disc(m.p(0.0, -2.2, 0.0), m.p(0.0, cfg.pick(-0.1, -0.6), 0.0), cfg.pick(0.62, 0.55), 0.1), 0.05));
    o.push(add(m.tube(&[[0.85, 0.65, 0.3], [1.75, 0.55, 0.55], [1.75, -0.55, 0.55], [0.85, -0.7, 0.3]], &[cfg.pick(0.34, 0.48)]), 0.05));
    let lip = m.p(0.0, -1.2, -1.0);
    let e = TABLE + (v(lip[0], lip[1], 0.0) - v(TABLE[0], TABLE[1], 0.0) + v(0.2, -1.0, 0.0)).unit() * 3.25;
    o.push(add(Ellipsoid(lip - v(0.0, 0.1, 0.05), v(1.1, 0.8, cfg.pick(0.32, 0.42)), M3::ID), 0.12));
    for (dx, z) in [(-0.35, 4.3), (0.55, 5.0)] {
        let q = e + v(dx, 0.05 * dx, 0.0);
        o.push(add(curve(&[lip + v(dx * 0.6, 0.0, 0.0), q + UP * TOP, q + UP * (TOP - 0.6), q + UP * z], &[0.4, cfg.pick(0.36, 0.5), cfg.pick(0.34, 0.5), 0.45]), 0.12));
    }
    let puddle = at(e[0], e[1] - 0.2, 0.35);
    o.push(add(Ellipsoid(puddle, v(1.6, 1.1, 0.4), rot(0.0, 0.0, 20.0)), 0.1));
    o
}

/// Trunk: leans back behind the belly.
fn trunk() -> Local {
    let m = rot(-6.0, 3.0, -6.0);
    Local(KEG + UP * 6.2 - m * v(0.0, 0.0, 6.2), m, 1.0)
}

const ROWS: [[f64; 5]; 8] = [[5.9, 2.45, 2.2, 0.0, 0.0], [7.4, 2.75, 2.6, 0.0, -0.3], [9.2, 2.75, 2.65, 0.0, -0.45], [11.0, 2.55, 2.25, 0.0, -0.3], [12.8, 2.65, 1.9, 0.0, -0.05], [14.2, 2.5, 1.6, 0.0, 0.1], [15.3, 1.55, 1.25, 0.0, 0.15], [16.0, 1.05, 1.0, 0.0, 0.1]];

fn body(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = Vec::new();
    // open waistcoat, then the jersey inside it, the stripes knitted in
    let vest = Gown {
        rows: ROWS.iter().map(|r| [r[0], r[1] + 0.38, r[2] + 0.38, r[3], r[4]]).collect(),
        folds: |a: f64, z: f64| 0.1 * ((12.0 - z) / 5.0).clamp(0.0, 1.0) * (6.0 * a).cos(),
        frame: t,
    };
    let open = |z: f64| interp(z, &[(6.0, 50.0), (9.0, 44.0), (12.0, 34.0), (14.5, 42.0), (15.5, 60.0)]);
    let hem = vest.band(50.0, 310.0, 6.5, 0.0, cfg.pick(0.32, 0.46));
    let edges = [-1.0, 1.0].map(|s| curve(&vest.line(&[6.5, 8.0, 9.5, 11.0, 12.5, 14.0, 15.0].map(|z| (s * open(z), z)), -0.05), &[cfg.pick(0.34, 0.48)]));
    let pockets = [-78.0, 78.0].map(|a| curve(&vest.line(&[(a - 16.0, 8.6), (a, 8.4), (a + 16.0, 8.6)], 0.06), &[cfg.pick(0.3, 0.45)]));
    // cinch strap across the back
    let strap = vest.band(142.0, 218.0, 9.6, 0.05, cfg.pick(0.38, 0.48));
    let clasp = vest.on(180.0, 9.6, 0.3);
    let seams = [128.0, 232.0].map(|a: f64| curve(&vest.line(&[(180.0 + (a - 180.0) * 0.6, 14.6), (a, 11.5), (a, 7.2)], 0.05), &[0.1]));
    let buttons: Vec<V3> = [7.6, 9.1, 10.6].map(|z| vest.on(open(z) + 10.0, z, 0.1).0).into();
    o.push(add(vest, 0.1));
    if !cfg.fdm {
        for q in seams {
            o.push(sub(q, 0.05));
        }
    }
    o.push(add(strap, 0.06));
    o.push(add(hoop(clasp.0, clasp.1, 0.6, cfg.pick(0.28, 0.38)), 0.04));
    let c = t.c;
    o.push(sub(Func(move |p: V3| {
        let q = t.r.inv(p - t.c);
        let a = q[0].atan2(-q[1] + 0.2).abs().to_degrees();
        ((a - open(q[2])).to_radians().clamp(-1.0, 1.0) * q[0].hypot(q[1]).max(0.3) * 0.8).max(KEG[2] + 6.4 - p[2])
    }, c + v(-3.6, -6.0, 5.6), c + v(3.6, 2.5, 17.0)), 0.05));
    let pitch = cfg.pick(1.3, 2.0);
    let jersey = Gown { rows: ROWS.to_vec(), folds: move |_: f64, z: f64| 0.13 * (2.2 * (2.0 * PI * z / pitch).sin()).clamp(-1.0, 1.0), frame: t };
    let belt = jersey.band(-180.0, 180.0, 8.25, 0.1, cfg.pick(0.45, 0.55));
    let buckle = jersey.on(0.0, 8.25, 0.4);
    o.push(add(jersey, 0.05));
    o.push(add(hem, 0.08));
    o.push(add(belt, 0.06));
    let m = basis(buckle.1, t.dir(0.0, 0.0, 1.0));
    let plate = Local(buckle.0, M3([m.0[0], m.0[2], m.0[1]]), 1.0);
    o.push(add(plate.cuboid([0.0, 0.0, 0.0], [0.85, 0.32, 0.62], 0.1), 0.04));
    if !cfg.fdm {
        o.push(sub(plate.cuboid([0.0, 0.4, 0.0], [0.45, 0.25, 0.26], 0.05), 0.03));
    }
    for e in edges.into_iter().chain(pockets) {
        o.push(add(e, 0.08));
    }
    for p in buttons {
        o.push(add(Sphere(p, cfg.pick(0.3, 0.42)), 0.04));
    }
    // seat of the breeches, a little over the edge of the keg
    o.push(add(Ellipsoid(KEG + UP * 6.95, v(2.85, 2.55, 0.95), M3::ID), 0.35));
    o.push(add(Ellipsoid(KEG + v(0.0, -2.0, 7.1), v(1.7, 1.5, 1.0), M3::ID), 0.4));

    // left leg: knee over the edge, buckled shoe flat on the boards
    let (hip, knee, ankle) = (KEG + v(1.35, -0.3, 7.2), at(2.75, -2.6, 7.0), at(2.6, -2.9, 1.6));
    o.push(add(union![0.4; Cone(hip, knee, 1.6, 1.25), Cone(knee, mix(knee, ankle, 0.32), 1.25, 1.2)], 0.35));
    let cuff = mix(knee, ankle, 0.34);
    o.push(add(hoop(cuff, ankle - knee, 1.12, cfg.pick(0.36, 0.45)), 0.08));
    o.push(add(union![0.4; Cone(cuff, mix(knee, ankle, 0.58), 0.85, 0.95), Cone(mix(knee, ankle, 0.58), ankle, 0.95, 0.68)], 0.08));
    for u in [0.72, 0.82] {
        o.push(add(hoop(mix(knee, ankle, u), ankle - knee, 0.72, cfg.pick(0.3, 0.4)), 0.1)); // stocking slipping down
    }
    let toe = v(0.25, -1.0, 0.0);
    o.extend(shoe(ankle, toe, 1.0));
    o.push(add(hoop(ankle + toe.unit() * 1.2 + UP * 0.45, v(0.1, -0.45, 1.0), 0.42, cfg.pick(0.26, 0.36)), 0.04));
    // right leg: a turned peg, stretched out in front
    let (hip, knee) = (KEG + v(-1.35, -0.3, 7.2), at(-2.4, -2.5, 6.6));
    let foot = at(-3.7, -7.4, 0.55);
    o.push(add(union![0.4; Cone(hip, knee, 1.6, 1.3), Sphere(knee, 1.3)], 0.35));
    let d = (foot - knee).unit();
    let q = |x: f64| knee + d * x;
    o.push(add(hoop(q(0.75), d, 1.15, cfg.pick(0.38, 0.46)), 0.08)); // breeches rolled over the socket
    o.push(add(Cone(q(0.6), q(2.5), 1.2, 0.95), 0.05));
    for x in [1.45, 2.35] {
        o.push(add(hoop(q(x), d, 1.08 - 0.1 * (x - 1.45), cfg.pick(0.27, 0.36)), 0.04));
    }
    o.push(add(Cone(q(2.4), q(3.6), 0.95, 0.55), 0.1));
    o.push(add(Cone(q(3.4), foot, 0.55, 0.62), 0.08));
    o.push(add(hoop(q(3.9), d, 0.55, cfg.pick(0.27, 0.36)), 0.05));
    let l = (foot - knee).len();
    o.push(add(Disc(q(l - 1.0), q(l - 0.1), 0.8, 0.12), 0.05)); // ferrule
    o
}

/// Arm of the jersey, striped, sleeve pushed up over the forearm; the open hand marks where the fish ended.
fn arm(cfg: &Cfg, s: f64) -> Vec<Op> {
    let t = trunk();
    let sh = t.p(s * 2.45, 0.1, 13.95);
    let hand = at(s * 9.7, -2.4, if s > 0.0 { 15.9 } else { 15.3 });
    let fwd = v(s * 0.3, -0.45, 1.0).unit();
    let palm = v(-s, -0.25, 0.1).unit();
    let (e, w) = two_bone(sh, hand - fwd * 1.15, 4.3, 4.2, v(0.0, 0.35, -1.0));
    let cuff = mix(e, w, 0.42);
    let d = (w - e).unit();
    let mut o = vec![
        add(union![0.4; Sphere(sh, 1.35), Cone(sh, e, 1.3, 1.1), Cone(e, cuff, 1.1, 1.05)], 0.3),
        add(hoop(cuff, d, 0.98, cfg.pick(0.38, 0.46)), 0.08),
        add(union![0.4; Cone(cuff, mix(e, w, 0.6), 0.82, 0.88), Cone(mix(e, w, 0.6), w, 0.88, 0.58)], 0.06),
        add(Cone(w, hand, 0.58, 0.5), 0.2),
    ];
    let us = if cfg.fdm { vec![0.5, 0.85] } else { vec![0.4, 0.62, 0.84] };
    for u in us {
        o.push(add(hoop(mix(sh, e, u), e - sh, 1.13 - 0.12 * u, cfg.pick(0.26, 0.36)), 0.05));
    }
    o.extend(open_hand(cfg, hand, fwd, palm, 1.34, 0.12, 0.35, s > 0.0));
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let l = Local(t.p(-0.1, -0.75, 18.35), rot(-3.0, -5.0, -14.0), 1.0);
    let mut o = vec![
        add(Cone(t.p(0.0, 0.1, 15.0), l.p(0.0, 0.5, -1.0), 1.05, 1.0), 0.25),
        add(hoop(t.p(0.0, 0.05, 15.75), t.dir(0.0, -0.25, 1.0), 1.25, cfg.pick(0.42, 0.5)), 0.12),
    ];
    o.extend(face(cfg, &l, Mouth::Grit, (0.05, 0.03), (1.0, 0.5), 0.0));
    // the good eye wide open, the right one shut for good
    o.push(add(l.ell([0.74, -1.88, 0.06], [0.55, 0.42, 0.48]), 0.06));
    o.push(add(l.ell([-0.74, -1.92, 0.02], [0.6, 0.42, 0.5]), 0.08));
    if !cfg.fdm {
        o.push(sub(l.sphere([0.7, -2.36, 0.08], 0.25), 0.02));
        o.push(add(l.tube(&[[0.22, -2.0, 0.12], [0.42, -2.18, 0.42], [0.78, -2.22, 0.54], [1.12, -2.02, 0.42], [1.34, -1.76, 0.1]], &[0.18]), 0.04));
        o.push(sub(l.tube(&[[-0.3, -2.22, -0.02], [-0.74, -2.38, -0.22], [-1.24, -2.12, -0.02]], &[0.15]), 0.03));
    }
    for s in [-1.0, 1.0] {
        // brows: the one over the good eye goes up
        let up = if s > 0.0 { 0.28 } else { -0.05 };
        o.extend(lock(cfg, &l, &[[s * 0.25, -2.1, 0.55 + up * 0.5], [s * 0.75, -2.3, 0.75 + up], [s * 1.25, -1.9, 0.68 + up], [s * 1.6, -1.6, 0.4 + up]], [0.0, 0.0, 1.0], 0.13, 2, (0.24, 0.16), 0.08));
        o.push(add(l.ell([s * 1.85, 0.4, -0.1], [0.45, 0.6, 0.8]), 0.1));
        o.push(add(l.sphere([s * 1.98, -0.05, -0.95], cfg.pick(0.3, 0.42)), 0.05)); // earring
    }
    // beard round the jaw, the upper lip shaved
    o.push(add(l.ell([0.0, -1.1, -2.5], [1.3, 0.8, 0.7]), 0.3));
    let n = if cfg.fdm { 7 } else { 13 };
    for (i, a) in linspace(-1.0, 1.0, n).enumerate() {
        let a: f64 = a;
        let (sn, cs) = (a * 1.45).sin_cos();
        let len = 1.0 + 1.15 * cs + 0.25 * ((i * 5) % 3) as f64;
        let r0 = [1.72 * sn, 0.1 - 1.85 * cs, -1.95 + 1.45 * a * a];
        let mid = [1.75 * sn, -0.15 - 2.05 * cs, r0[2] - len * 0.5];
        let end = [1.05 * sn, -0.55 - 1.95 * cs, r0[2] - len];
        o.extend(lock(cfg, &l, &[r0, mid, end], [1.0, 0.0, 0.0], 0.22, 2, (0.36, 0.28), 0.1));
    }
    // mouth open in full flow, the upper teeth showing
    o.push(add(l.ell([0.0, -1.7, -1.3], [0.85, 0.5, 0.55]), 0.15));
    o.push(sub(l.ell([-0.05, -2.2, -1.36], [0.55, cfg.pick(0.5, 0.35), 0.33]), 0.08));
    if cfg.fdm {
        o.push(add(l.ell([0.0, -2.35, -0.45], [0.55, 0.62, 0.5]), 0.15)); // a stouter nose
    } else {
        o.push(add(l.ell([-0.05, -1.78, -1.12], [0.45, 0.28, 0.13]), 0.03));
    }
    // hair at the nape, below the cap
    for a in linspace(105.0, 255.0, if cfg.fdm { 7 } else { 13 }) {
        let (sn, cs) = f64::to_radians(a).sin_cos();
        let q = |r: f64, z: f64| [r * sn, 0.1 - 1.08 * r * cs, z];
        o.push(add(l.tube(&[q(1.85, 1.0), q(2.0, 0.0), q(1.9, -0.9), q(2.05, -1.6)], &[cfg.pick(0.42, 0.55), cfg.pick(0.42, 0.55), cfg.pick(0.32, 0.5)]), 0.08));
    }
    // knitted cap: ribs, rolled edge, the crown sagging back
    let rib = cfg.pick(0.07, 0.0);
    let ribs = move |p: V3| {
        let q = l.r.inv(p - l.c);
        let (x, y, z) = (q[0], q[1] - 0.2, q[2] - 1.5);
        let e = ((x / 2.08).powi(2) + (y / 2.2).powi(2) + (z / 1.75).powi(2)).sqrt();
        let rib = rib * (18.0 * y.atan2(x)).cos() * (x.hypot(y) / 1.2).min(1.0);
        smax((e - 1.0) * 1.7 - rib, -0.7 - z, 0.1)
    };
    let e = V3::splat(3.4);
    o.push(add(Func(ribs, l.p(0.0, 0.0, 1.5) - e, l.p(0.0, 0.0, 1.5) + e), 0.05));
    o.push(add(l.tube(&[[0.0, 0.5, 2.3], [-0.25, 1.2, 2.55], [-0.6, 1.9, 2.1]], &[1.1, 1.05, 0.85]), 0.5));
    let roll: Vec<V3> = linspace(0.0, 2.0 * PI, 33).map(|a| l.p(2.0 * a.sin(), 0.15 - 2.12 * a.cos(), 1.35 + 0.12 * a.cos())).collect();
    o.push(add(Tube::new(&roll, &[cfg.pick(0.42, 0.5); 33], true), 0.05));
    if !cfg.fdm {
        for a in round(30, 0.05) {
            let f = |r: f64, z: f64| l.p(r * a.sin(), 0.15 - (r + 0.12) * a.cos(), z + 0.12 * a.cos());
            o.push(sub(curve(&[f(2.35, 1.0), f(2.46, 1.35), f(2.35, 1.72)], &[0.08]), 0.04));
        }
    }
    // pipe in the left corner of the mouth
    let r = cfg.pick(0.31, 0.5);
    o.push(add(l.tube(&[[0.5, -1.8, -1.3], [1.15, -2.7, -1.45], [1.95, -3.4, -2.0]], &[r]), 0.05));
    let bowl = |z: f64| l.p(2.1, -3.6, z);
    o.push(add(union![0.2; Sphere(bowl(-1.95), 0.62), Cone(bowl(-1.9), bowl(-1.05), 0.62, 0.7)], 0.08));
    o.push(add(hoop(bowl(-1.0), l.dir(0.0, 0.0, 1.0), 0.55, cfg.pick(0.25, 0.32)), 0.04));
    if !cfg.fdm {
        o.push(sub(Cone(bowl(-0.95), bowl(0.0), 0.3, 0.3), 0.05));
    }
    o
}

/// Parrot on the left shoulder, crest up, looking the other way with its eyes shut in a long yawn. Origin at its feet,
/// it faces -y.
fn parrot(cfg: &Cfg) -> Vec<Op> {
    let l = Local(trunk().p(3.9, 0.2, 14.75), rot(0.0, 6.0, 58.0), 1.3);
    let mut o = vec![
        add(union![0.45; l.ell_r([0.0, 0.2, 1.4], [0.95, 0.92, 1.45], rot(-16.0, 0.0, 0.0)), l.ell([0.0, -0.25, 3.05], [0.86, 0.98, 0.9])], 0.08),
        // beak: the hooked upper half thrown up, the lower one dropped
        add(l.tube(&[[0.0, -0.8, 3.2], [0.0, -1.45, 3.5], [0.0, -2.05, 3.3], [0.0, -2.25, 2.7]], &[0.72, 0.62, 0.46, cfg.pick(0.28, 0.45)]), 0.05),
        add(l.tube(&[[0.0, -0.7, 2.55], [0.0, -1.15, 2.1], [0.0, -1.55, 2.0]], &[0.5, 0.44, cfg.pick(0.32, 0.46)]), 0.06),
        // tail
        add(l.tube(&[[0.0, 0.8, 0.5], [0.0, 1.5, -0.8], [0.0, 1.8, -2.1]], &[0.72, 0.64, cfg.pick(0.42, 0.55)]), 0.1),
        add(l.tube(&[[0.35, 0.8, 0.5], [0.45, 1.4, -0.6], [0.5, 1.65, -1.4]], &[0.55, cfg.pick(0.5, 0.6), cfg.pick(0.36, 0.55)]), 0.06),
    ];
    for s in [-1.0, 1.0] {
        // folded wing, its long feathers over the root of the tail
        o.push(add(l.ell_r([s * 0.82, 0.4, 1.5], [0.42, 0.85, 1.2], rot(-14.0, 0.0, 0.0)), 0.05));
        o.push(add(l.tube(&[[s * 0.9, 0.6, 1.3], [s * 0.7, 1.15, 0.2], [s * 0.4, 1.4, -0.4]], &[0.5, cfg.pick(0.42, 0.56), cfg.pick(0.3, 0.52)]), 0.08));
        // closed eye: a bulge with the seam of the lids
        o.push(add(l.ell([s * 0.72, -0.62, 3.25], [0.24, 0.34, 0.32]), 0.03));
        if !cfg.fdm {
            o.push(sub(l.tube(&[[s * 0.9, -0.95, 3.25], [s * 0.99, -0.62, 3.13], [s * 0.93, -0.3, 3.25]], &[0.1]), 0.02));
            for z in [0.95, 1.4, 1.85] {
                o.push(sub(l.tube(&[[s * 1.1, -0.3, z + 0.25], [s * 1.27, 0.3, z - 0.05], [s * 1.12, 0.95, z - 0.45]], &[0.1]), 0.04));
            }
        }
        for dx in [-0.18, 0.18] {
            let x = s * 0.4 + dx;
            o.push(add(l.cone([x, 0.0, 0.15], [x + dx * 0.6, -0.75, 0.0], 0.25, 0.24), 0.05)); // toes
        }
    }
    // crest: three feathers curling back, two on FDM
    let crest = if cfg.fdm { vec![(-0.45, 3.7, 4.95), (0.3, 3.4, 4.35)] } else { vec![(-0.45, 3.7, 5.0), (0.0, 3.6, 4.75), (0.4, 3.3, 4.2)] };
    for (y, z, h) in crest {
        o.push(add(l.tube(&[[0.0, y, z], [0.0, y + 0.25, (z + h) / 2.0 + 0.1], [0.0, y + 0.85, h]], &[cfg.pick(0.38, 0.6), cfg.pick(0.36, 0.56), cfg.pick(0.27, 0.5)]), 0.06));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let wear = Noise2::new(2.0, 1744);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| 0.1 + boards(x, y) + 0.05 * wear.at(x, y))];
    ops.extend(keg(cfg));
    ops.extend(trophy(cfg));
    ops.extend(table(cfg));
    ops.extend(body(cfg));
    ops.extend(arm(cfg, -1.0));
    ops.extend(arm(cfg, 1.0));
    ops.extend(head(cfg));
    ops.extend(parrot(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}
