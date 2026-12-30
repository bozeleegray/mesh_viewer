//! Aspidochelone (#2695), on the 50 mm Large base: the great fish of the Physiologus and the medieval bestiaries, so large that
//! sailors take its back for an island, moor to it and light a fire. The cook stirs the soup. The discoverer has planted the
//! flag, lies down to look over the edge of the new land, and meets its eye. It lifts a flipper, like someone with a question.
//! It lies along x with its head at -x; the face that is seen, the flipper and the boat are on the side of -y. A calf swims behind it.
use crate::bases::base_dims;
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::common::mushroom;
use crate::kits::legends::{blades, hide, on};
use crate::kits::sculpt::{boulder, bump, finish, ground, step, vine, Union};
use crate::kits::sea::gull;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Local, Op, Prim, Ring};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 50.0;
const SEED: u64 = 2695;
/// Sand and turf on the back: how thick they lie.
const SOIL: f64 = 0.9;
/// Middle and radii of the island over (x, y).
const ISLE: [f64; 4] = [-1.0, 1.5, 14.0, 8.5];
/// Where things stand on the island: x, y.
const POT: [f64; 2] = [0.6, -0.4];
const COOK: [f64; 2] = [4.6, 1.5];
const TREE: [f64; 2] = [9.8, 4.9];
const FLAG: [f64; 2] = [-10.4, 3.4];
const STAKE: [f64; 2] = [9.4, -2.4];
/// Root of the flukes.
const TAIL: V3 = on(18.2, 4.6, 12.8);
/// The head of the one who looks over the edge.
const PEER: V3 = on(-10.2, -9.4, 8.9);
const BOAT: V3 = on(10.0, -15.2, 1.3);
/// Crown of the tree over its foot: middle and radius of each clump.
const CROWN: [(V3, f64); 5] = [
    (v(0.9, 0.2, 9.0), 2.5),
    (v(-1.0, -0.3, 7.7), 2.0),
    (v(2.7, -0.2, 7.3), 1.8),
    (v(0.6, -1.7, 7.4), 1.8),
    (v(0.8, 1.9, 7.5), 1.9),
];

/// The great fish without its flukes and flippers.
fn hull() -> Union {
    let ell = |c: V3, r: V3| Box::new(Ellipsoid(c, r, M3::ID)) as Box<dyn Prim>;
    let stock = [on(10.0, 2.0, 4.5), on(15.0, 3.2, 4.4), on(18.3, 4.2, 6.6), on(18.9, 4.6, 9.8), TAIL];
    let parts = vec![
        ell(on(-8.0, 1.0, 4.5), v(13.0, 10.0, 7.5)),
        ell(on(4.0, 1.0, 4.0), v(13.0, 9.5, 8.0)),
        Box::new(vine(&stock, &[5.5, 3.6, 2.3, 1.6, 1.2])),
    ];
    Union(parts, 3.0)
}

/// Where the way from a point inside along `dir` comes within `lift` mm outside the surface.
fn hit(body: &impl Prim, from: V3, dir: V3, lift: f64) -> V3 {
    let d = dir.unit();
    let far = (0..500).map(|i| 0.05 * f64::from(i)).find(|t| body.at(from + d * *t) >= lift);
    from + d * far.expect("the way out is shorter than 25 mm")
}

/// Point of the island's ground over (x, y).
fn land(body: &impl Prim, [x, y]: [f64; 2]) -> V3 {
    hit(body, on(x, y, 4.0), UP, SOIL)
}

/// Point of the skin over (x, y), `lift` mm outside.
fn skin(body: &impl Prim, x: f64, y: f64, lift: f64) -> V3 {
    hit(body, on(x, y, 4.0), UP, lift)
}

/// The sea: a swell, and foam in rings round whatever swims in it.
fn sea() -> Op {
    let (_, h, r_top) = base_dims(DIAM);
    let (body, swell) = (hull(), Noise3::new(3.6, SEED));
    ground(h, r_top, 1.3, move |x, y| {
        let d = body.at(on(x, y, 0.6)).min((x + 4.0).hypot(1.5 * (y - 16.6)) - 4.4);
        let foam = 0.34 * (2.6 * d).cos() * (1.0 - d / 3.4).clamp(0.0, 1.0);
        (0.5 + 0.18 * swell.at(v(x, 1.7 * y, 0.0)) + foam).clamp(0.1, 1.1)
    })
}

/// Sand and turf with a ragged edge.
fn island() -> Op {
    let (body, rough) = (hull(), Noise3::new(2.4, SEED + 1));
    let f = move |p: V3| {
        let [cx, cy, rx, ry] = ISLE;
        let edge = ((p[0] - cx) / rx).hypot((p[1] - cy) / ry) - 1.0 + 0.09 * rough.at(v(p[0], p[1], 0.0));
        let top = body.at(p) - SOIL + 0.14 * rough.at(p * 1.7);
        smax(top, 8.0 * edge, 0.5).max(on(0.0, 0.0, 5.0)[2] - p[2])
    };
    add(Func(f, on(-17.0, -9.0, 4.5), on(15.0, 12.0, 15.5)), 0.15)
}

/// Mouth, throat, eyes, blowhole.
fn face(o: &mut Vec<Op>, body: &Union, cfg: &Cfg) {
    let w = cfg.pick(0.32, 0.42);
    // lines round the front of the head: t = -1..1 from one corner of the mouth to the other
    let round = |t: f64, z: f64, reach: f64, lift: f64| {
        let a = (180.0 + reach * t).to_radians();
        hit(body, on(-8.0, 1.0, z), v(a.cos(), a.sin(), 0.0), lift)
    };
    let line = |z: &dyn Fn(f64) -> f64, reach: f64, lift: f64| -> Vec<V3> {
        (-12..=12).map(|i| f64::from(i) / 12.0).map(|t| round(t, z(t), reach, lift)).collect()
    };
    // the lower lip is pushed out and trembles
    let mouth = |t: f64| 4.4 - 1.3 * t * t + 0.22 * (19.0 * t).cos();
    o.push(add(vine(&line(&|t| mouth(t) - 1.0, 66.0, -0.35), &[0.5, 0.9, 1.0, 0.9, 0.5]), 0.35));
    o.push(sub(vine(&line(&mouth, 70.0, 0.1), &[w]), 0.08));
    for s in [-1.0, 1.0] {
        // the corner of the mouth, and the pleats of the throat behind it
        let end = round(s, mouth(1.0), 72.0, 0.0);
        o.push(sub(Cone(end + UP * 0.5, end - UP * 0.7, w, w), 0.08));
        for z in [1.5, 2.5, 3.5] {
            let pleat: Vec<V3> = (0..7).map(|i| round(s * (1.0 + 0.05 * f64::from(i)), z, 84.0, 0.1)).collect();
            o.push(sub(vine(&pleat, &[w, w, 0.6 * w]), 0.08));
        }
        // the eye looks back and up at the visitor; the frame faces -y like a head
        let c = hit(body, on(-14.4, 1.0, 6.8), v(0.0, s, 0.0), -0.5);
        let e = Local { c, r: rot(-8.0, 0.0, if s < 0.0 { -25.0 } else { 205.0 }), s: 1.0 };
        // toward the island: +x, which is the other way in the frame of the far eye
        let back = -s;
        o.push(add(e.sphere(V3::default(), 2.15), 0.3));
        o.push(sub(e.sphere(v(0.0, -1.5, 0.0), 1.55), 0.1));
        o.push(add(e.sphere(v(0.0, -0.75, 0.0), 1.45), 0.02));
        let look = v(0.6 * back, -0.72, 0.36).unit();
        o.push(sub(e.sphere(v(0.0, -0.75, 0.0) + look * 1.5, 0.62), 0.03));
        // brow, raised on the side of the visitor
        let brow = [v(-1.7 * back, -0.7, 1.3), v(-0.3 * back, -1.0, 2.1), v(1.4 * back, -0.6, 2.1), v(2.2 * back, 0.0, 1.2)];
        o.push(add(vine(&brow.map(|q| e.p(q)), &[0.45, 0.7, 0.7, 0.45]), 0.15));
    }
    // it is getting warm: steam from the blowhole
    let hole = skin(body, -17.2, 1.0, 0.0);
    let up = v(-0.55, 0.0, 0.85).unit();
    o.push(add(Ring(hole, up, 1.15, 0.4), 0.2));
    for (q, r) in [(v(0.0, 0.0, 0.0), 0.75), (v(-0.2, 0.1, 1.2), 0.8), (v(0.3, -0.2, 2.3), 1.0), (v(-0.5, 0.2, 3.6), 1.25), (v(0.7, -0.3, 4.3), 1.15), (v(0.2, 0.5, 5.4), 0.9)] {
        o.push(add(Cone(hole + q, hole + q + UP * 0.1, r, r), 0.12));
    }
}

/// A flat lobe: middle, direction, the direction of its width, half length, half width, half thickness.
fn lobe(c: V3, along: V3, across: V3, r: V3) -> Box<dyn Prim> {
    let u = along.unit();
    let w = across.perp(u);
    Box::new(Ellipsoid(c, r, M3([u, w, u.cross(w)])))
}

/// Flukes over the end of the tail, `s` their size.
fn flukes(o: &mut Vec<Op>, c: V3, s: f64) {
    let mut parts = vec![];
    for side in [-1.0, 1.0] {
        let (near, tip) = (v(0.0, 0.88 * side, 0.45), v(-0.25, 0.9 * side, 0.1));
        parts.push(lobe(c + near.unit() * (2.6 * s), near, UP, v(3.3, 1.7, 0.75) * s));
        parts.push(lobe(c + (v(0.0, 3.8 * side, 1.9) + tip) * s, tip, UP, v(2.2, 1.1, 0.6) * s));
    }
    o.push(add(Union(parts, 0.5), 0.4));
}

/// The raised flipper, and barnacles on skin and flipper.
fn fins(o: &mut Vec<Op>, body: &Union, cfg: &Cfg) {
    flukes(o, TAIL, 1.0);
    let x = v(1.0, 0.0, 0.0);
    let parts = vec![
        lobe(on(-4.6, -9.4, 2.6), v(0.0, -0.75, 0.65), x, v(3.2, 1.9, 0.95)),
        lobe(on(-5.0, -11.7, 5.9), v(-0.1, -0.45, 0.88), x, v(3.4, 1.75, 0.8)),
        lobe(on(-5.6, -12.9, 9.4), v(-0.22, -0.15, 0.95), x, v(2.9, 1.3, 0.65)),
    ];
    o.push(add(Union(parts, 1.0), 0.6));
    for (x, z, r) in [(-1.0, 4.4, 0.85), (0.6, 3.6, 0.65), (0.4, 5.2, 0.6), (6.4, 3.0, 0.8), (7.6, 4.2, 0.6), (3.4, 6.4, 0.6), (-8.8, 5.6, 0.6)] {
        let c = hit(body, on(x, 1.0, z), v(0.0, -1.0, 0.0), 0.0);
        let out = v(0.0, -1.0, 0.25).unit();
        o.push(add(Cone(c, c + out * (0.5 * r), r, 0.7 * r), 0.08));
        o.push(sub(Cone(c + out * (1.0 * r), c + out * (1.6 * r), cfg.pick(0.2, 0.28), 0.4 * r), 0.03));
    }
}

/// Head of a sailor, 1.3 mm in radius. l: x across, y up, z forward. gape: of the open mouth, 0 for a smile.
fn sailor_head(o: &mut Vec<Op>, l: &Local, gape: f64, cfg: &Cfg) {
    o.push(add(l.sphere(V3::default(), 1.3), 0.12));
    o.push(add(l.sphere(v(0.0, -0.1, 1.4), 0.42), 0.08));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere(v(1.28 * s, -0.05, 0.0), 0.4), 0.06));
        let eye = v(0.52 * s, 0.35, 1.0);
        o.push(add(l.sphere(eye, 0.45), 0.03));
        let p = cfg.pick(0.17, 0.24);
        o.push(sub(l.sphere(eye + v(0.0, 0.0, 0.45), p), 0.02));
    }
    if gape > 0.0 {
        o.push(sub(l.ball(v(0.0, -0.72, 1.12), v(0.34, 0.42, 0.42) * gape), 0.04));
    } else {
        let smile = [v(-0.55, -0.48, 1.12), v(0.0, -0.75, 1.1), v(0.55, -0.48, 1.12)].map(|q| l.p(q));
        o.push(sub(vine(&smile, &[cfg.pick(0.14, 0.2)]), 0.03));
    }
}

/// The cook, with a beard, an apron and a hat, and the soup.
fn kitchen(o: &mut Vec<Op>, body: &Union, cfg: &Cfg) {
    let pot = land(body, POT);
    // four logs, flames that lick round the pot, three feet
    for i in 0..4 {
        let d = rot(0.0, 0.0, 25.0 + 90.0 * f64::from(i)) * v(1.0, 0.0, 0.0);
        o.push(add(Cone(pot + d * 0.4 + UP * 0.6, pot + d * 2.9 + UP * 0.25, 0.6, 0.55), 0.06));
    }
    for i in 0..9 {
        let d = rot(0.0, 0.0, 40.0 * f64::from(i)) * v(1.0, 0.0, 0.0);
        let z = [3.5, 2.6, 3.0][i as usize % 3];
        let root = pot + d * 1.35 + UP * 0.3;
        let bend = pot + d * 2.15 + UP * (0.5 * z);
        o.push(add(Cone(root, bend, 0.8, 0.62), 0.1));
        o.push(add(Cone(bend, pot + d * 2.3 + UP * z, 0.62, cfg.pick(0.24, 0.42)), 0.1));
    }
    o.push(add(Cone(pot, pot + UP * 2.6, 1.1, 1.0), 0.1));
    let c = pot + UP * 3.5;
    o.push(add(Ellipsoid(c, v(2.0, 2.0, 1.7), M3::ID), 0.05));
    o.push(add(Ring(c + UP * 1.2, UP, 1.6, 0.38), 0.05));
    o.push(sub(Ellipsoid(c + UP * 1.9, v(1.35, 1.35, 1.0), M3::ID), 0.05));
    // a fish has gone in head first
    let fish = c + v(-0.55, -0.35, 0.5);
    let t = cfg.pick(0.32, 0.5);
    o.push(add(Cone(fish, fish + UP * 1.6, 0.6, t), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(Cone(fish + UP * 1.5, fish + v(0.75 * s, 0.0, 2.4), t, t), 0.05));
    }

    let feet = land(body, COOK);
    let b = Local { c: feet, r: rot(0.0, 0.0, -65.0), s: 1.0 };
    for s in [-1.0, 1.0] {
        o.push(add(b.cone(v(0.75 * s, 0.1, -0.2), v(0.65 * s, 0.1, 2.6), 0.72, 0.8), 0.1));
        o.push(add(b.cone(v(0.75 * s, 0.0, 0.2), v(0.9 * s, -0.8, 0.15), 0.6, 0.55), 0.08));
    }
    o.push(add(b.ball(v(0.0, -0.15, 3.6), v(1.75, 1.6, 1.6)), 0.25));
    o.push(add(b.cone(v(0.0, 0.0, 4.2), v(0.0, -0.05, 5.5), 1.4, 1.05), 0.3));
    // apron and its string
    o.push(add(b.ball(v(0.0, -1.05, 2.6), v(1.15, 0.8, 1.5)), 0.06));
    o.push(add(Ring(b.p(v(0.0, -0.1, 3.9)), UP, 1.55, cfg.pick(0.3, 0.38)), 0.04));
    let l = Local { c: b.p(v(0.0, -0.35, 7.2)), r: basis(b.r * v(0.0, -1.0, -0.12), UP), s: 1.0 };
    sailor_head(o, &l, 0.0, cfg);
    for x in [-0.6, 0.0, 0.6] {
        o.push(add(l.cone(v(x, -1.05, 0.7), v(0.8 * x, -1.9, 0.9), 0.55, cfg.pick(0.34, 0.45)), 0.12));
    }
    o.push(add(l.ball(v(0.0, 0.95, -0.1), v(2.0, 0.42, 2.0)), 0.04));
    o.push(add(l.ball(v(0.0, 1.25, -0.1), v(1.2, 0.95, 1.2)), 0.08));
    // both hands on the ladle, which stands in the soup
    let spoon = c + b.r * v(0.1, 0.5, 0.8);
    let grip = b.p(v(0.1, -2.3, 6.0));
    let shaft = |t: f64| grip.lerp(spoon, t);
    o.push(add(Cone(shaft(-0.35), spoon, cfg.r_haft(0.4), cfg.r_haft(0.4)), 0.05));
    for (s, t) in [(-1.0, -0.12), (1.0, 0.22)] {
        let arm = [b.p(v(1.2 * s, 0.0, 5.3)), b.p(v(1.75 * s, -1.1, 4.7)), shaft(t)];
        o.push(add(vine(&arm, &[0.72, 0.62, 0.52]), 0.12));
        o.push(add(Cone(shaft(t - 0.03), shaft(t + 0.03), 0.62, 0.62), 0.06));
    }
}

/// The discoverer: flat on the belly, holding on to the edge, head over it. The hat has fallen into the sea.
fn discoverer(o: &mut Vec<Op>, body: &Union, cfg: &Cfg) {
    let hips = skin(body, -7.5, -2.0, 1.7);
    let chest = skin(body, -9.4, -6.2, 1.3);
    o.push(add(Cone(hips, chest, 1.25, 1.4), 0.2));
    o.push(add(Ring(hips.lerp(chest, 0.18), (chest - hips).unit(), 1.2, cfg.pick(0.3, 0.38)), 0.05));
    o.push(add(Cone(chest, PEER, 0.95, 0.8), 0.2));
    let l = Local { c: PEER, r: basis(v(-1.0, 0.12, -0.3), v(-0.2, -0.3, 1.0)), s: 1.0 };
    sailor_head(o, &l, 1.0, cfg);
    // hair on end
    for i in 0..7 {
        let a = (-75.0 + 25.0 * f64::from(i)).to_radians();
        let d = v(a.sin(), a.cos(), -0.35).unit();
        o.push(add(l.cone(d * 0.9, d * 2.15, 0.55, cfg.pick(0.25, 0.42)), 0.08));
    }
    let side = v(0.92, -0.39, 0.0);
    for (s, x, y) in [(-1.0, -12.0, -5.2), (1.0, -6.9, -7.0)] {
        let hand = skin(body, x, y, 0.2);
        let shoulder = chest + side * (1.05 * s);
        let elbow = shoulder.lerp(hand, 0.5) + UP * 0.7;
        o.push(add(vine(&[shoulder, elbow, hand], &[0.75, 0.65, 0.55]), 0.12));
        o.push(add(Ellipsoid(hand, v(0.75, 0.75, 0.6), M3::ID), 0.08));
    }
    // one leg lies flat, the other kicks
    let thigh = |s: f64| hips + side * (0.6 * s);
    let knee = [skin(body, -7.4, 1.9, 1.4), skin(body, -5.6, 1.5, 1.4)];
    let foot = [skin(body, -7.3, 4.9, 1.4), knee[1] + v(0.3, 1.3, 2.4)];
    for (i, s) in [-1.0, 1.0].into_iter().enumerate() {
        o.push(add(vine(&[thigh(s), knee[i], foot[i]], &[0.95, 0.78, 0.65]), 0.15));
    }
    o.push(add(Cone(foot[0], foot[0] + v(-0.2, 0.9, -0.4), 0.7, 0.55), 0.1));
    o.push(add(Cone(foot[1], foot[1] + v(0.2, 1.0, 0.5), 0.7, 0.55), 0.1));
    let hat = on(-12.0, -16.2, 0.75);
    let m = rot(9.0, -6.0, 0.0);
    o.push(add(Ellipsoid(hat, v(2.0, 2.0, 0.5), m), 0.05));
    o.push(add(Ellipsoid(hat + UP * 0.6, v(1.15, 1.15, 1.1), m), 0.08));
}

/// Flag, crooked tree, grass, stones.
fn plants(o: &mut Vec<Op>, body: &Union, cfg: &Cfg) {
    let foot = land(body, FLAG);
    let pole = cfg.r_haft(0.42);
    o.push(add(Cone(foot - UP * 0.5, foot + UP * 9.4, pole, pole), 0.05));
    o.push(add(Ellipsoid(foot + UP * 9.6, v(0.7, 0.7, 0.7), M3::ID), 0.03));
    let thick = cfg.pick(0.38, 0.55);
    let cloth = move |p: V3| {
        let q = p - foot;
        // swallow-tailed, waving
        let end = 4.6 - 1.5 * bump(q[2] - 7.4, 1.5);
        let wave = 0.42 * (1.5 * q[0]).sin() * step(0.0, 1.5, q[0]);
        let edge = (q[0] - end).max(-q[0]).max((q[2] - 7.4).abs() - 1.5);
        0.75 * smax((q[1] - wave).abs() - thick, edge, 0.12)
    };
    o.push(add(Func(cloth, foot + v(-0.3, -1.3, 5.6), foot + v(5.0, 1.3, 9.2)), 0.08));

    let foot = land(body, TREE);
    let trunk = [v(0.0, 0.0, -0.6), v(-0.6, 0.1, 2.0), v(0.5, 0.1, 4.6), v(0.8, 0.2, 7.6)];
    o.push(add(vine(&trunk.map(|q| foot + q), &[1.25, 0.8, 0.7, 0.7]), 0.35));
    for (i, (q, _)) in CROWN.iter().enumerate().skip(1) {
        o.push(add(Cone(foot + v(0.4, 0.1, 4.4 + 0.2 * i as f64), foot + *q, 0.55, 0.5), 0.15));
    }
    for (i, (q, r)) in CROWN.iter().enumerate() {
        o.push(add(hide(Ellipsoid(foot + *q, v(*r, *r, 0.85 * r), M3::ID), 0.7, cfg.pick(0.3, 0.22), SEED + 20 + i as u64), 0.12));
    }

    for (i, (x, y, z, n)) in [(-3.6, 5.6, 2.2, 7), (5.4, 6.4, 2.4, 7), (6.6, -2.8, 2.0, 6), (-12.2, 0.4, 1.8, 6), (10.9, 1.6, 2.0, 6), (1.6, -4.4, 1.6, 6)].into_iter().enumerate() {
        o.extend(blades(cfg, land(body, [x, y]), z, n, SEED + 10 + i as u64));
    }
    let mut g = Rng::new(SEED + 5);
    for (x, y, s) in [(-1.0, 7.0, 1.4), (0.8, 7.6, 0.9), (6.6, 4.2, 1.0), (-3.2, -4.2, 0.9)] {
        o.push(add(boulder(land(body, [x, y]), v(s, 0.85 * s, 0.75 * s), &mut g, 18), 0.08));
    }
}

/// The boat, moored to a stake; a gull waits in it. It knows.
fn boat(o: &mut Vec<Op>, body: &Union, cfg: &Cfg) {
    let m = basis(UP, v(-0.55, 0.835, 0.0));
    let l = Local { c: BOAT, r: m, s: 1.0 };
    let (len, wall) = (5.2, cfg.pick(0.7, 1.0));
    let shell = move |p: V3| {
        let V3([u, w, z]) = l.inv(p);
        let t = (u / len).clamp(-1.0, 1.0);
        let half = 2.3 * (1.0 - t * t).powf(0.7);
        let (keel, top) = (-1.3 + 0.9 * t.powi(4), 0.9 + 1.2 * t * t);
        let q = ((z - keel) / (top - keel)).clamp(0.0, 1.0);
        let lap = 0.14 * (1.0 - (3.0 * q).fract());
        let side = w.abs() - half * q.powf(0.45);
        let outer = smax(smax(side - lap, keel - z, 0.1), (z - top).max(u.abs() - len), 0.1);
        let inner = (side + wall).max(keel + 0.8 - z).max(u.abs() - len + 1.2);
        0.7 * smax(outer, -inner, 0.1)
    };
    let e = V3::splat(len + 1.0).with_z(3.2);
    o.push(add(Func(shell, BOAT - e, BOAT + e), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(l.cone(v(4.7 * s, 0.0, -0.3), v(5.1 * s, 0.0, 2.5), 0.55, 0.5), 0.1));
    }
    for u in [-2.2, 1.6] {
        o.push(add(l.cone(v(u, -1.7, 0.3), v(u, 1.7, 0.3), 0.5, 0.5), 0.06));
    }
    // oars across the seats
    for s in [-1.0, 1.0] {
        let r = cfg.r_haft(0.38);
        o.push(add(l.cone(v(-3.0, 0.75 * s, 0.75), v(3.1, 0.75 * s, 0.85), r, r), 0.05));
        o.push(add(l.ball(v(3.1, 0.75 * s, 0.85), v(1.2, 0.6, cfg.pick(0.36, 0.5))), 0.06));
    }
    o.extend(gull(cfg, l.p(v(-2.2, 0.0, 0.7)), -75.0, 0.85));

    let foot = land(body, STAKE);
    let knot = foot + UP * 1.5;
    o.push(add(Cone(foot - UP * 0.5, foot + v(0.0, 0.2, 2.4), 0.6, 0.5), 0.05));
    o.push(add(Ring(knot, UP, 0.62, 0.36), 0.05));
    let rope = [knot + v(0.2, -0.6, 0.0), skin(body, 10.6, -5.0, 0.3), on(12.7, -9.0, 3.1), l.p(v(4.9, 0.0, 1.8))];
    o.push(add(vine(&rope, &[cfg.pick(0.42, 0.52)]), 0.06));
}

/// The calf behind it, with a small island of its own.
fn calf(o: &mut Vec<Op>, cfg: &Cfg) {
    let c = on(-4.0, 16.6, 1.5);
    o.push(add(hide(Ellipsoid(c, v(4.6, 2.9, 2.7), M3::ID), 1.6, 0.06, SEED + 40), 0.1));
    o.push(add(vine(&[c + v(2.6, 0.0, 0.2), c + v(5.2, 0.2, 0.4), c + v(6.0, 0.3, 2.4)], &[1.9, 1.0, 0.6]), 0.4));
    flukes(o, c + v(6.0, 0.3, 2.4), 0.5);
    let top = c + v(0.4, 0.0, 2.2);
    o.push(add(hide(Ellipsoid(top, v(2.5, 1.8, 0.95), M3::ID), 0.9, 0.12, SEED + 41), 0.06));
    o.extend(mushroom(cfg, top + v(0.3, 0.1, 0.7), v(0.15, 0.1, 1.0), 1.5));
    o.extend(blades(cfg, top + v(-1.0, -0.3, 0.6), 1.4, 5, SEED + 42));
    for s in [-1.0, 1.0] {
        let eye = c + v(-3.0, 1.7 * s, 1.3);
        o.push(add(Cone(eye, eye + UP * 0.05, 0.65, 0.65), 0.04));
        let look = v(-0.45, 0.8 * s, 0.35).unit();
        let p = cfg.pick(0.27, 0.34);
        o.push(sub(Cone(eye + look * 0.6, eye + look * 0.8, p, p), 0.03));
    }
    let r = |a: f64, z: f64| hit(&Ellipsoid(c, v(4.6, 2.9, 2.7), M3::ID), c, v(-(a.to_radians().cos()), a.to_radians().sin(), z), 0.05);
    o.push(sub(vine(&[r(-30.0, 0.12), r(-15.0, 0.05), r(0.0, 0.02), r(15.0, 0.05), r(30.0, 0.12)], &[cfg.pick(0.22, 0.3)]), 0.05));
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let body = hull();
    let mut o = vec![sea(), add(hide(hull(), 1.8, 0.1, SEED + 2), 0.12), island()];
    face(&mut o, &body, cfg);
    fins(&mut o, &body, cfg);
    plants(&mut o, &body, cfg);
    kitchen(&mut o, &body, cfg);
    discoverer(&mut o, &body, cfg);
    boat(&mut o, &body, cfg);
    calf(&mut o, cfg);
    o
}

/// Top of the flagpole above the base top.
fn top() -> f64 {
    land(&hull(), FLAG)[2] - base_dims(DIAM).1 + 10.3
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.14, cfg.pick(0.04, 0.09), &parts(cfg))?, &[("top", top())])
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(super::DIAM, super::parts);
    }
}
