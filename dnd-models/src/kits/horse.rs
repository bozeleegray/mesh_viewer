//! A horse (`detailed/horse.py`): body, legs and tail root, for a centaur, or the whole animal with neck and head.
use super::fiend::cubic;
use super::quadruped::hoof;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::Cfg;

/// Columns with the last along z and the first level.
pub fn along(z: V3) -> M3 {
    let z = z.unit();
    let x = UP.cross(z).unit();
    M3([x, z.cross(x), z])
}

/// Cones from point to point; the first joint is blended a little wider.
pub fn run(ops: &mut Vec<Op>, pts: [V3; 2], r: [f64; 2], k: f64) {
    ops.push(add(Cone(pts[0], pts[1], r[0], r[1]), k * 1.3));
}

/// Barrel, chest, hindquarters and shoulders.
fn body(g: f64, s: f64, y0: f64) -> Vec<Op> {
    let at = |x: f64, y: f64, z: f64| v(x * s, y0 + y * s, g + z * s);
    let ell = |c: V3, r: V3, m: M3, k: f64| add(Ellipsoid(c, r * s, m), k);
    let mut ops = vec![
        ell(at(0.0, 0.5, 15.2), v(4.1, 9.0, 4.4), M3::ID, 0.0),   // barrel
        ell(at(0.0, -7.6, 15.0), v(3.7, 3.6, 4.6), M3::ID, 1.6),  // deep chest
        ell(at(0.0, -10.0, 15.6), v(2.4, 1.6, 2.8), M3::ID, 1.2), // point of the chest
        ell(at(0.0, 7.6, 16.6), v(4.3, 4.8, 4.4), M3::ID, 1.4),   // hindquarters
        ell(at(0.0, 9.6, 18.5), v(3.0, 2.8, 1.8), M3::ID, 1.0),   // croup
        ell(at(0.0, -5.8, 19.0), v(1.8, 3.4, 1.8), M3::ID, 1.2),  // withers
        ell(at(0.0, 1.0, 11.2), v(3.0, 6.0, 1.5), M3::ID, 1.2),   // belly
    ];
    for sx in [-1.0, 1.0] {
        ops.push(ell(at(sx * 2.4, -6.6, 15.6), v(1.6, 2.6, 3.8), rot(-25.0, 0.0, 0.0), 1.0)); // shoulder
        ops.push(ell(at(sx * 2.7, 8.2, 14.6), v(1.7, 3.2, 3.8), rot(18.0, 0.0, 0.0), 1.0));
        // haunch
    }
    ops
}

/// Headless horse on the ground z = g, moved by y0 along Y and scaled by s; the foreleg on the side `raised` (1 left, -1
/// right) is lifted. Also returns the root of the tail.
pub fn horse_ops(g: f64, raised: f64, s: f64, y0: f64) -> (Vec<Op>, V3) {
    let mut ops = body(g, s, y0);
    let dock = legs_and_dock(&mut ops, g, raised, s, y0);
    (ops, dock)
}

/// Points on the neck and head: the line of the crest from the withers to the poll, and the eyes.
pub struct Neck {
    pub crest: Vec<V3>,
    pub poll: V3,
    pub eyes: [V3; 2],
}

/// The whole horse: as `horse_ops`, with the neck raised by neck_up and the face tilted head_pitch degrees below horizontal.
pub fn whole_horse(cfg: &Cfg, g: f64, raised: f64, head_pitch: f64, neck_up: f64, s: f64, y0: f64) -> (Vec<Op>, V3, Neck) {
    let at = |x: f64, y: f64, z: f64| v(x * s, y0 + y * s, g + z * s);
    let mut ops = body(g, s, y0);
    // neck: arched up and forward, a crest along the top
    let nt = at(0.0, -12.6 - 0.6 * neck_up, 24.6 + 1.6 * (neck_up - 1.0)); // throat-latch
    let crest_c = [at(0.0, -5.2, 20.0), at(0.0, -8.4, 23.6), at(0.0, -10.8, 26.4), nt + v(0.0, 0.6, 1.4) * s];
    let under_c = [at(0.0, -9.6, 14.2), at(0.0, -12.0, 17.2), at(0.0, -13.4, 20.4), nt + v(0.0, -0.4, -1.0) * s];
    for i in 0..7 {
        let t = i as f64 / 6.0;
        let (a, b) = (cubic(&crest_c, t), cubic(&under_c, t));
        let r = (a - b).len() / 2.0;
        let radii = v((1.55 + 0.35 * (1.0 - t)) * s, r * 0.9, r * 0.9 + 0.3);
        ops.push(add(Ellipsoid((a + b) / 2.0, radii, rot(-35.0 - 25.0 * t, 0.0, 0.0)), 1.0));
    }
    let crest = linspace(0.0, 1.0, 9).map(|t| cubic(&crest_c, t)).collect();
    let poll = nt + v(0.0, -0.6, 1.0) * s;
    let a = head_pitch.to_radians();
    let muzzle = poll + v(0.0, -a.cos(), -a.sin()) * 8.8 * s;
    let eyes = head(cfg, &mut ops, poll, muzzle, s);
    ops.push(add(Cone(nt, poll + (muzzle - poll) * 0.25, 1.6 * s, 1.5 * s), 0.8)); // throat-latch
    let dock = legs_and_dock(&mut ops, g, raised, s, y0);
    (ops, dock, Neck { crest, poll, eyes })
}

/// Head from the poll to the tip of the muzzle. Returns the centers of the eyes.
fn head(cfg: &Cfg, ops: &mut Vec<Op>, poll: V3, muzzle: V3, s: f64) -> [V3; 2] {
    let fwd = (muzzle - poll).unit();
    let sd = fwd.cross(UP).unit();
    let sd = if sd[0] < 0.0 { -sd } else { sd };
    let up = fwd.cross(sd).unit();
    let m = M3([sd, -fwd, up]);
    let l = (muzzle - poll).len();
    let p = |t: f64, x: f64, z: f64| poll + fwd * l * t + sd * x * s + up * z * s;
    let ell = |c: V3, r: V3| Ellipsoid(c, r * s, m);
    ops.extend([
        add(ell(p(0.12, 0.0, 0.0), v(1.55, 1.7, 1.5)), 0.0), // forehead
        add(ell(p(0.3, 0.0, -0.9), v(1.6, 1.6, 1.7)), 0.8),  // jowl
        add(Cone(p(0.2, 0.0, 0.6), p(0.82, 0.0, 0.1), 1.15 * s, 0.85 * s), 0.6), // nasal bone
        add(Cone(p(0.35, 0.0, -1.2), p(0.85, 0.0, -0.75), 0.9 * s, 0.7 * s), 0.6), // lower jaw
        add(ell(p(0.9, 0.0, -0.25), v(1.05, 1.0, 1.0)), 0.5), // soft muzzle
    ]);
    let eyes = [-1.0, 1.0].map(|sx| p(0.22, sx * 1.35, 0.55));
    for (sx, eye) in [-1.0, 1.0].into_iter().zip(eyes) {
        ops.push(sub(ell(p(0.97, sx * 0.55, 0.1), v(0.28, 0.25, 0.36)), 0.08)); // flared nostril
        ops.push(add(ell(p(0.97, sx * 0.62, 0.15), v(0.32, 0.32, 0.44)), 0.05));
        ops.push(add(ell(p(0.2, sx * 1.15, 0.9), v(0.6, 0.5, 0.25)), 0.25)); // brow
        ops.push(add(Sphere(eye, 0.4 * s), 0.08));
        let ear = p(-0.05, sx * 0.8, 1.2);
        let tip = ear + up * 1.9 * s + sd * sx * 0.35 * s - fwd * 0.2 * s;
        ops.push(add(Cone(ear, tip, 0.55 * s, cfg.r_feature(0.24)), 0.15)); // pricked ear
    }
    ops.push(sub(Cone(p(0.95, -0.55, -0.75), p(0.95, 0.55, -0.75), 0.1 * s, 0.1 * s), 0.04)); // mouth line
    eyes
}

/// The four legs, one foreleg perhaps raised, and the root of the tail, whose end is returned.
pub fn legs_and_dock(ops: &mut Vec<Op>, g: f64, raised: f64, s: f64, y0: f64) -> V3 {
    let at = |x: f64, y: f64, z: f64| v(x * s, y0 + y * s, g + z * s);
    let ell = |c: V3, r: V3, m: M3, k: f64| add(Ellipsoid(c, r * s, m), k);
    let fwd = v(0.0, -1.0, 0.0);
    for sx in [-1.0, 1.0] {
        let x = sx * 2.3;
        let lifted = raised == sx;
        let elbow = at(x * 1.08, -7.4, 11.4);
        let (knee, fetlock) = if lifted { (at(x, -11.0, 9.6), at(x, -10.0, 5.2)) } else { (at(x, -7.8, 6.3), at(x, -8.0, 1.75)) };
        // forearm muscle
        ops.push(ell(elbow + (knee - elbow) * 0.3, v(1.25, 1.35, 2.4), along(knee - elbow), 0.6));
        run(ops, [elbow, knee], [1.25 * s, 0.82 * s], 0.5);
        ops.push(ell(knee, v(0.85, 0.9, 0.95), M3::ID, 0.25));
        run(ops, [knee, fetlock], [0.68 * s, 0.62 * s], 0.25);
        ops.push(add(Sphere(fetlock, 0.8 * s), 0.25));
        if lifted {
            let c = fetlock + v(0.0, -0.9, -1.4) * s;
            let f = (c - fetlock).unit();
            run(ops, [fetlock, c - f * 0.4 * s], [0.66 * s, 0.6 * s], 0.2);
            ops.push(add(Cone(c - f * 0.1, c - f * (1.2 * s), 1.05 * s, 0.82 * s), 0.12));
        } else {
            run(ops, [fetlock, at(x, -8.35, 1.25)], [0.66 * s, 0.62 * s], 0.2); // pastern
            ops.extend(hoof(at(x, -8.7, 0.0), fwd, s));
        }
        let x = sx * 2.5;
        let (hock, fetlock) = (at(x, 10.4, 6.6), at(x, 9.6, 1.75));
        ops.push(ell(at(sx * 2.8, 7.4, 12.6), v(1.7, 2.6, 3.0), rot(-20.0, 0.0, 0.0), 0.9)); // thigh
        run(ops, [at(x * 1.12, 4.8, 12.4), hock], [1.45 * s, 0.85 * s], 0.6);
        ops.push(ell(hock + v(0.0, 0.25, 0.1) * s, v(0.8, 1.05, 0.95), M3::ID, 0.25));
        run(ops, [hock, fetlock], [0.72 * s, 0.62 * s], 0.25);
        ops.push(add(Sphere(fetlock, 0.8 * s), 0.25));
        run(ops, [fetlock, at(x, 9.2, 1.25)], [0.66 * s, 0.62 * s], 0.2);
        ops.extend(hoof(at(x, 9.0, 0.0), fwd, s));
    }
    let dock = at(0.0, 11.6, 18.4) + v(0.0, 0.8, -0.4) * s;
    ops.push(add(Cone(at(0.0, 10.4, 18.8), dock, s, 0.75 * s), 0.4));
    dock
}
