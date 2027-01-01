//! Dressmaker (#1731), tiefling, Medium NPC, 25 mm base: on his knees at the hem of a gown on its stand, pins between his
//! lips, one hand pinning while his tail holds the tape against the skirt. A mouse in the button box has found a button.
use crate::bases::base_dims;
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::city::*;
use crate::kits::folk::*;
use crate::noise::Noise2;
use crate::sdf::{add, rod, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// Top of the floorboards above the base top.
const FLOOR: f64 = 0.7;
const ARMS: (f64, f64) = (4.1, 4.0);

/// The gown on its stand: its front, where the overskirt is still open, looks past him to the viewer.
fn stand() -> Local {
    Local(at(4.0, 2.4, FLOOR - 0.15), rot(0.0, 0.0, -14.0), 1.0)
}
/// The man on his knees: -Y ahead of him, toward the gown.
fn kneel() -> Local {
    Local(at(-4.7, -0.9, FLOOR), rot(0.0, 0.0, 80.0), 1.0)
}
/// Trunk with its origin at the pelvis, bent over the work.
fn trunk() -> Local {
    let g = kneel();
    Local(g.p(0.0, 1.3, 5.0), g.r * rot(17.0, 0.0, -6.0), 1.0)
}
fn head_frame() -> Local {
    let t = trunk();
    Local(t.p(-0.1, -0.7, 10.7), kneel().r * rot(18.0, -4.0, -14.0), 0.97)
}

// ---------------------------------------------------------------- shop

fn boards(cfg: &Cfg) -> Op {
    let grain = Noise2::new(1.0, 1731);
    let (deep, fine) = (cfg.pick(0.28, 0.38), cfg.pick(0.06, 0.0));
    ground(base_dims(DIAM).2, 1.3, move |x, y| {
        let row = (y / 2.7).floor();
        let w = y - 2.7 * row;
        let end = (x + 4.1 * row).rem_euclid(12.0);
        let gap = w.min(2.7 - w).min(end.min(12.0 - end));
        FLOOR + 0.05 * (2.7 * row).sin() + fine * grain.at(0.35 * x, 3.0 * y) - deep * (1.0 - gap / 0.2).clamp(0.0, 1.0)
    })
}

const BODICE: [[f64; 5]; 7] = [[10.4, 2.3, 2.1, 0.0, 0.0], [11.8, 1.72, 1.5, 0.0, 0.0], [13.4, 2.0, 1.7, 0.0, -0.1], [15.0, 2.35, 1.85, 0.0, -0.1], [16.4, 2.3, 1.55, 0.0, 0.05], [17.5, 1.5, 1.15, 0.0, 0.1], [18.4, 0.85, 0.85, 0.0, 0.1]];

/// Dress form with the gown: pleated underskirt, overskirt pinned back in swags, bodice with its lacing.
fn gown(cfg: &Cfg) -> Vec<Op> {
    let l = stand();
    let over = Gown {
        rows: vec![[1.9, 4.75, 4.75, 0.0, 0.0], [4.5, 4.45, 4.4, 0.0, 0.0], [7.5, 3.75, 3.6, 0.0, 0.0], [9.8, 2.85, 2.65, 0.0, 0.0], [11.5, 1.95, 1.75, 0.0, 0.0]],
        folds: |a: f64, z: f64| 0.24 * ((11.0 - z) / 6.0).clamp(0.0, 1.0) * (9.0 * a).cos(),
        frame: l,
    };
    let open = |z: f64| interp(z, &[(1.5, 58.0), (5.0, 46.0), (8.0, 30.0), (11.0, 6.0)]);
    let r = cfg.pick(0.34, 0.48);
    let hem = over.band(open(2.2), 360.0 - open(2.2), 2.2, 0.0, r);
    let edges = [-1.0, 1.0].map(|s| curve(&over.line(&[2.2, 4.0, 5.8, 7.6, 9.3, 10.8].map(|z| (s * open(z), z)), 0.05), &[r]));
    // the side that is done: swags caught up by bows; the other hangs, with a row of pins along its edge
    let swags: Vec<Op> = [(62.0, 98.0), (98.0, 134.0)].iter().flat_map(|&(a0, a1)| {
        let m = 0.5 * (a0 + a1);
        [0.0, 0.9].map(|d| add(curve(&over.line(&[(a0, 7.0 - 0.4 * d), (0.5 * (a0 + m), 5.7 - d), (m, 5.2 - d), (0.5 * (a1 + m), 5.7 - d), (a1, 7.0 - 0.4 * d)], 0.12), &[cfg.pick(0.34, 0.5), 0.52, cfg.pick(0.34, 0.5)]), 0.12))
    }).collect();
    let mut bows = Vec::new();
    for a in [62.0, 98.0, 134.0] {
        let (p, n) = over.on(a, 7.1, 0.3);
        let side = UP.cross(n).unit();
        bows.push(add(Sphere(p, 0.42), 0.05));
        for s in [-1.0, 1.0] {
            bows.push(add(Ellipsoid(p + side * (0.75 * s) + UP * 0.15, v(0.62, cfg.fdm_min(0.34, 0.5), cfg.fdm_min(0.42, 0.5)), basis(UP, n)), 0.05));
            bows.push(add(Cone(p, p + side * (0.4 * s) - UP * 1.2, cfg.pick(0.27, 0.42), cfg.pick(0.27, 0.42)), 0.05));
        }
    }
    let mut pins = Vec::new();
    for z in cfg.choose(vec![3.0, 4.3, 8.3, 9.6], vec![3.2, 8.8]) {
        let (p, n) = over.on(-open(z) - 5.0, z, 0.0);
        pins.push(add(rod(p, p + n * 0.75, cfg.pick(0.3, 0.4)), 0.04));
        pins.push(add(Sphere(p + n * 0.8, cfg.pick(0.42, 0.48)), 0.02));
    }
    let mut o = vec![add(over, 0.0), front_opening(l, 1.2, 11.2, open)];
    let under = Gown {
        rows: vec![[0.0, 4.75, 4.75, 0.0, 0.0], [3.0, 4.3, 4.3, 0.0, 0.0], [7.0, 3.35, 3.2, 0.0, 0.0], [10.0, 2.2, 2.05, 0.0, 0.0], [11.6, 1.6, 1.4, 0.0, 0.0]],
        folds: {
            let (n, deep) = cfg.choose((26.0, 0.13), (16.0, 0.12));
            move |a: f64, z: f64| deep * ((11.0 - z) / 3.0).clamp(0.0, 1.0) * (n * a).cos()
        },
        frame: l,
    };
    let frills = [0.45, 1.5].map(|z| under.band(-180.0, 180.0, z, 0.0, cfg.pick(0.36, 0.5)));
    o.push(add(under, 0.04));
    o.extend(frills.map(|f| add(f, 0.1)));
    o.push(add(hem, 0.08));
    o.extend(edges.map(|e| add(e, 0.06)));
    o.extend(swags);
    o.extend(bows);
    o.extend(pins);
    // bodice
    let b = Gown { rows: BODICE.to_vec(), folds: |_: f64, _: f64| 0.0, frame: l };
    let waist = b.band(-180.0, 180.0, 11.6, 0.05, cfg.pick(0.36, 0.48));
    let neck = b.line(&[(-150.0, 17.0), (-90.0, 16.5), (-50.0, 15.9), (0.0, 15.3), (50.0, 15.9), (90.0, 16.5), (150.0, 17.0), (180.0, 17.1), (210.0, 17.0)], 0.05);
    let lace: Vec<Op> = [12.3, 13.2, 14.1].iter().flat_map(|&z| {
        [-1.0, 1.0].map(|s| sub(curve(&b.line(&[(s * 17.0, z), (0.0, z + 0.4), (-s * 17.0, z + 0.8)], 0.0), &[0.1]), 0.03))
    }).collect();
    let bones = [-1.0, 1.0].map(|s| curve(&b.line(&[(s * 24.0, 11.9), (s * 24.0, 13.4), (s * 27.0, 15.4)], 0.02), &[cfg.pick(0.26, 0.4)]));
    o.push(add(b, 0.1));
    o.push(add(waist, 0.05));
    o.push(add(curve(&neck, &[r]), 0.06));
    o.extend(bones.map(|q| add(q, 0.06)));
    if !cfg.fdm {
        o.extend(lace);
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.disc([s * 1.9, 0.05, 15.9], [s * 2.6, 0.05, 15.8], 0.95, 0.85, 0.12), 0.08)); // where the arms would be
        o.push(add(l.ell([s * 2.0, 0.05, 16.6], [0.85, 0.95, 0.55]), 0.12)); // cap sleeve
    }
    // turned knob
    o.push(add(l.disc([0.0, 0.1, 18.2], [0.0, 0.1, 18.7], 1.0, 1.0, 0.12), 0.04));
    o.push(add(l.sphere([0.0, 0.1, 19.4], 0.78), 0.12));
    o.push(add(l.sphere([0.0, 0.1, 20.2], cfg.pick(0.36, 0.46)), 0.1));
    o
}

/// Rolls of cloth, the shears, and the button box with its guest.
fn supplies(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let k = cfg.pick(0.18, 0.0);
    for (i, (x, y, z, turn, half, r)) in [(-4.9, 7.4, 1.05, 22.0, 3.1, 1.25), (-4.2, 5.1, 1.0, 14.0, 2.9, 1.2), (-4.4, 6.3, 3.0, 26.0, 2.7, 1.15)].into_iter().enumerate() {
        let l = Local(at(x, y, FLOOR + z), rot(0.0, 0.0, turn), 1.0);
        let ph = 2.0 * i as f64;
        let roll = move |p: V3| {
            let q = l.local(p);
            let (d, a) = (q[1].hypot(q[2]), q[1].atan2(q[2]) + ph);
            let turn = ((d - 0.44 * a / (2.0 * PI)) / 0.44).rem_euclid(1.0) - 0.5;
            smax(d - r, q[0].abs() - half + k * (1.0 - turn.abs() / 0.25).max(0.0), 0.12) * 0.85
        };
        let e = l.r.extent(v(half + 0.3, r + 0.3, r + 0.3));
        o.push(add(Func(roll, l.c - e, l.c + e), 0.04));
        // loose edge of the cloth
        let q = |x: f64| [x, -r * 0.98, 0.25];
        o.push(add(l.tube(&[q(0.1 - half), q(half - 0.1)], &[cfg.pick(0.27, 0.4)]), 0.08));
    }
    // shears, half open
    let s = Local(at(2.6, -6.3, FLOOR + 0.28), rot(0.0, 0.0, 66.0), 1.0);
    let r = cfg.pick(0.32, 0.44);
    for t in [-1.0, 1.0] {
        o.push(add(s.cone([0.0, 0.0, 0.05], [t * 0.75, -2.5, 0.05], 0.5, cfg.pick(0.27, 0.42)), 0.05));
        o.push(add(s.cone([0.0, 0.0, 0.05], [-t * 0.6, 1.0, 0.05], 0.45, r), 0.05));
        o.push(add(hoop(s.p(-t * 0.85, 1.75, 0.1), UP, 0.72, r), 0.05));
    }
    o.push(add(s.sphere([0.0, 0.0, 0.4], cfg.pick(0.3, 0.42)), 0.04));
    // button box, the lid open behind the mouse
    let b = Local(at(-3.3, -6.0, FLOOR - 0.1), rot(0.0, 0.0, -8.0), 1.0);
    let w = cfg.pick(0.3, 0.45);
    o.push(add(b.cuboid([0.0, 0.0, 0.75], [1.75, 1.2, 0.8], 0.1), 0.0));
    o.push(sub(b.cuboid([0.0, 0.0, 1.5], [1.75 - 2.0 * w, 1.2 - 2.0 * w, 0.55], 0.1), 0.02));
    o.push(add(Cuboid(b.p(0.0, 1.55, 2.3), v(1.75, w, 0.95), 0.1, b.r * rot(-16.0, 0.0, 0.0)), 0.06));
    for (x, y) in [(-1.0, -0.4), (-0.8, 0.4), (0.9, -0.5), (1.0, 0.35), (0.1, -0.6)] {
        o.push(add(Ellipsoid(b.p(x, y, 1.2), v(0.42, 0.42, 0.24), rot(25.0 * x, 30.0 * y, 0.0)), 0.03));
    }
    let m = Local(b.p(0.1, 0.1, 1.15), b.r, 0.92);
    o.extend(mouse(cfg, &m, &[[0.0, 0.8, 0.4], [1.1, 0.7, 0.9], [2.0, 0.0, 0.7], [2.2, -0.7, -0.1]]));
    // the button in its paws
    let (c, n) = (m.p(0.0, -0.95, 0.75), m.dir(0.0, -1.0, 0.25));
    o.push(add(Disc(c - n * cfg.pick(0.16, 0.26), c + n * cfg.pick(0.16, 0.26), 0.62, 0.06), 0.03));
    if !cfg.fdm {
        for s in [-0.17, 0.17] {
            o.push(sub(Sphere(c + n * 0.22 + m.dir(1.0, 0.0, 0.0) * s, 0.1), 0.02));
        }
    }
    o
}

// ---------------------------------------------------------------- the man

fn body(cfg: &Cfg) -> Vec<Op> {
    let (g, t) = (kneel(), trunk());
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let (hip, knee, ankle) = (t.p(s * 1.05, 0.0, 0.1), g.p(s * 1.55, -1.5, 1.0), g.p(s * 1.25, 2.6, 0.85));
        o.push(add(union![0.4; Cone(hip, knee, 1.6, 1.15), Sphere(knee, 1.18)], 0.35));
        o.push(add(union![0.4; Cone(knee, mix(knee, ankle, 0.4), 1.1, 1.0), Cone(mix(knee, ankle, 0.4), ankle, 1.0, 0.72)], 0.15));
        o.push(add(hoop(mix(knee, ankle, 0.3), ankle - knee, 0.98, cfg.pick(0.32, 0.42)), 0.06));
        // shoe on its toe, the sole turned back
        let toe = g.p(s * 1.2, 3.5, 0.55);
        o.push(add(union![0.3; Sphere(ankle + g.dir(0.0, 0.25, 0.4) * 0.3, 0.9), Cone(ankle, toe, 0.85, 0.7)], 0.1));
        let d = g.dir(0.0, 0.62, -0.78);
        let c = mix(ankle, toe, 0.45) + g.dir(0.0, 0.78, 0.62) * 0.72;
        o.push(add(Cuboid(c, v(0.8, 0.24, 1.35), 0.2, basis(d, g.dir(0.0, 0.78, 0.62))), 0.04));
    }
    // fitted waistcoat with a pointed front, over shirt and breeches
    let w = Gown {
        rows: vec![[-0.7, 2.15, 1.95, 0.0, 0.0], [0.6, 2.1, 1.8, 0.0, 0.0], [2.3, 1.78, 1.5, 0.0, 0.0], [4.5, 2.15, 1.7, 0.0, -0.05], [6.1, 2.3, 1.5, 0.0, 0.1], [7.3, 1.65, 1.2, 0.0, 0.2], [8.0, 1.1, 1.0, 0.0, 0.15]],
        folds: |a: f64, z: f64| 0.07 * (6.0 * a + 1.3 * z).cos() * (1.0 - ((z - 2.3) / 1.6).powi(2)).max(0.0),
        frame: t,
    };
    let r = cfg.pick(0.3, 0.44);
    let hem = w.band(-180.0, 180.0, -0.4, 0.0, r);
    let neck = [-1.0, 1.0].map(|s| curve(&w.line(&[(s * 5.0, 4.6), (s * 20.0, 6.0), (s * 48.0, 7.2), (s * 110.0, 7.6), (s * 180.0, 7.7)], 0.05), &[r]));
    let studs = buttons(cfg, &w, 4.0, &[0.6, 1.7, 2.8, 3.9], 0.28);
    let seam = curve(&w.line(&[(-4.0, -0.4), (-4.0, 2.0), (-4.0, 4.4)], 0.03), &[0.1]);
    let pocket = curve(&w.line(&[(-66.0, 1.0), (-48.0, 0.8), (-30.0, 1.0)], 0.06), &[cfg.pick(0.27, 0.42)]);
    let strap = w.band(146.0, 214.0, 2.0, 0.05, cfg.pick(0.32, 0.45));
    let clasp = w.on(180.0, 2.0, 0.3);
    o.push(add(w, 0.2));
    if !cfg.fdm {
        o.push(sub(seam, 0.03));
    }
    o.extend([hem, strap].map(|q| add(q, 0.06)));
    o.extend(neck.map(|q| add(q, 0.06)));
    o.push(add(pocket, 0.06));
    o.push(add(hoop(clasp.0, clasp.1, 0.5, cfg.pick(0.26, 0.38)), 0.04));
    o.extend(studs);
    o.push(add(Ellipsoid(t.p(0.0, 0.45, -0.5), v(2.1, 1.95, 1.4), t.r), 0.4));
    // cravat
    o.push(add(hoop(t.p(0.0, 0.05, 8.0), t.dir(0.0, -0.3, 1.0), 1.05, cfg.pick(0.42, 0.5)), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(t.ell_r([s * 0.65, -1.35, 7.5], [0.68, 0.4, 0.42], rot(0.0, s * 18.0, 0.0)), 0.06));
    }
    o.push(add(t.sphere([0.0, -1.5, 7.45], 0.4), 0.05));
    o
}

/// Right hand with a pin at the open edge of the overskirt, left hand on a fold of it; a pincushion on the left wrist.
fn arms(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), stand());
    let mut o = Vec::new();
    // points on the overskirt, as (angle, height) of its frame, 5 mm of skirt radius at this height
    let on = |deg: f64, z: f64, r: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        (l.p(r * s, -r * c, z), l.dir(s, -c, 0.0))
    };
    let (p, n) = on(-46.0, 6.2, 4.15);
    let sh = t.p(-2.1, 0.1, 6.0);
    let c = p + n * 1.15;
    let r = cfg.pick(0.3, 0.42);
    let ax = (n + UP * 0.35).unit() * -1.0;
    let (e, w, out) = reach(sh, c, ax, r, ARMS, v(-0.3, -0.9, -0.5));
    o.extend(sleeved(cfg, sh, e, w, 0.86));
    o.extend(hold(cfg, w, c, ax, out, r, 0.96, 1.0));
    o.push(add(rod(c - ax * 1.5, c + ax * 1.3, r), 0.02));
    o.push(add(Sphere(c - ax * 1.6, cfg.pick(0.44, 0.5)), 0.02));
    // the fold he pulls out toward him
    let (p, n) = on(-108.0, 7.6, 3.75);
    let sh = t.p(2.1, 0.1, 6.0);
    let c = p + n * 0.95;
    let ax = (UP + n * 0.15).unit();
    let (e, w, out) = reach(sh, c, ax, 0.45, ARMS, v(-0.2, 0.9, -0.5));
    o.push(add(curve(&[c - ax * 3.4 - n * 0.75, c - ax * 1.4, c, c + ax * 1.2, c + ax * 2.6 - n * 1.6], &[0.4, 0.5, 0.45, 0.5, 0.35]), 0.2));
    o.extend(sleeved(cfg, sh, e, w, 0.86));
    o.extend(hold(cfg, w, c, ax, out, 0.45, 0.96, 1.0));
    let d = (w - e).unit();
    let up = UP.perp(d).unit();
    let q = mix(e, w, 0.8);
    o.push(add(hoop(q, d, 0.72, cfg.pick(0.28, 0.4)), 0.05));
    o.push(add(Ellipsoid(q + up * 0.95, v(0.85, 0.6, 0.85), basis(d, up)), 0.06));
    for (i, a) in round(cfg.choose(5, 3), 0.4).enumerate() {
        let x = (up * 1.1 + d * (0.7 * a.cos()) + d.cross(up) * (0.7 * a.sin())).unit();
        let b = q + up * 0.95;
        let len = 1.3 + 0.12 * (i % 2) as f64;
        o.push(add(rod(b + x * 0.4, b + x * len, cfg.pick(0.3, 0.4)), 0.03));
        o.push(add(Sphere(b + x * len, cfg.pick(0.4, 0.46)), 0.02));
    }
    o
}

/// The tail comes round the front along the floor and lifts the end of the tape to the height of the waist.
fn tail(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let f = |x: f64, y: f64, z: f64| at(x, y, FLOOR + z);
    let hook = f(6.9, -4.3, 8.4);
    let p = [t.p(0.0, 1.6, -0.2), f(-9.0, -2.4, 3.4), f(-8.6, -5.4, 0.7), f(-5.6, -8.7, 0.55), f(-0.6, -9.6, 0.5), f(4.6, -8.6, 0.55), f(7.5, -6.4, 2.4), f(7.6, -5.2, 5.6), f(7.1, -4.6, 8.0), hook + v(-0.8, 0.1, 0.55), hook + v(-1.5, -0.1, -0.1)];
    let mut o = vec![add(curve(&p, &[1.15, 0.95, 0.85, 0.75, 0.7, 0.66, 0.6, 0.56, 0.5]), 0.25)];
    // the point of the tail, bent over the tape
    let e = hook + v(-1.7, -0.1, -0.35);
    let m = basis(v(-0.75, -0.1, -0.65), v(0.0, -1.0, 0.0));
    o.push(add(Ellipsoid(e, v(0.8, cfg.pick(0.36, 0.5), 0.7), m), 0.08));
    o.push(add(Cone(e, e + m * v(0.0, 0.0, 1.4), 0.6, cfg.pick(0.26, 0.42)), 0.1));
    // tape: hangs to the floor and runs out in a curl, marked every millimeter and a half
    let (w, th) = (0.62, cfg.pick(0.28, 0.42));
    let x0 = hook[0] - 0.85;
    let y0 = hook[1] + 0.1;
    let (z0, z1) = (H + FLOOR - 0.1, hook[2] + 0.35);
    let mark = cfg.pick(0.12, 0.0);
    let strip = move |p: V3| {
        let y = p[1] - y0 - 0.22 * (0.7 * (p[2] - z0)).sin();
        let k = ((p[2] - z0) / 1.5).rem_euclid(1.0) - 0.5;
        let cut = if p[0] > x0 { mark * (1.0 - k.abs() / 0.09).max(0.0) } else { 0.0 };
        smax(smax((p[0] - x0).abs() - w, (z0 - p[2]).max(p[2] - z1), 0.08), y.abs() - th + cut, 0.06) * 0.85
    };
    o.push(add(Func(strip, v(x0 - 0.9, y0 - 0.9, z0 - 0.2), v(x0 + 0.9, y0 + 0.9, z1 + 0.2)), 0.05));
    let c = v(x0, y0 - 1.0, H + FLOOR + 0.05);
    for (r, h) in [(1.0, 0.3), (0.55, 0.3)] {
        o.push(add(hoop(c + UP * h, UP, r, cfg.pick(0.32, 0.42)), 0.06));
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let mut o = vec![add(Cone(t.p(0.0, 0.2, 7.2), l.p(0.0, 0.45, -1.2), 0.95, 0.9), 0.2)];
    o.extend(face(cfg, &l, Mouth::Purse, (0.0, -0.12), (0.95, 0.36), 0.6));
    o.extend(brows(cfg, &l, [(0.5, 0.78), (0.5, 0.78)], 0.18));
    // pins between the lips
    for (x, dx, dz) in cfg.choose(vec![(-0.27, -0.45, 0.12), (0.02, 0.05, -0.15), (0.3, 0.5, 0.05)], vec![(-0.2, -0.4, 0.0), (0.25, 0.5, 0.0)]) {
        let (a, b) = ([x, -2.1, -1.28], [x + dx, -3.55, -1.28 + dz]);
        o.push(add(l.cone(a, b, cfg.pick(0.31, 0.42), cfg.pick(0.31, 0.42)), 0.02));
        o.push(add(l.sphere(b, cfg.pick(0.4, 0.46)), 0.02));
    }
    // pointed beard and ears
    o.extend(lock(cfg, &l, &[[0.0, -1.95, -1.95], [0.0, -2.15, -2.6], [0.0, -2.35, -3.4]], [1.0, 0.0, 0.0], 0.28, 3, (0.32, 0.2), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 1.9, 0.2, 0.05], [s * 2.7, 0.95, 0.95], 0.48, cfg.pick(0.22, 0.42)), 0.12));
    }
    // hair tied at the nape with a ribbon
    let knot = [0.0, 2.35, -0.75];
    o.extend(combed(cfg, &l, knot, 98.0));
    o.push(add(l.sphere(knot, 0.6), 0.1));
    o.extend(lock(cfg, &l, &[knot, [0.1, 3.05, -1.6], [0.0, 2.9, -2.8], [-0.2, 3.3, -3.9]], [1.0, 0.0, 0.0], 0.35, 3, (0.42, 0.28), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 0.72, 2.7, -0.75], [0.62, 0.36, 0.42], rot(0.0, s * 14.0, 0.0)), 0.06));
    }
    // short horns, ringed, swept back
    let horn = |s: f64| [[s * 0.95, -1.15, 1.85], [s * 1.35, -1.25, 2.9], [s * 1.75, -0.6, 3.75], [s * 1.95, 0.45, 4.1]];
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&horn(s), &[0.66, 0.58, 0.46, cfg.pick(0.24, 0.44)]), 0.1));
        if !cfg.fdm {
            for (q, d) in [([s * 1.13, -1.25, 2.35], [s * 0.35, -0.1, 1.0]), ([s * 1.24, -1.28, 2.65], [s * 0.4, 0.0, 1.0])] {
                o.push(sub(hoop(l.p(q[0], q[1], q[2]), l.dir(d[0], d[1], d[2]), 0.62, 0.08), 0.04));
            }
        }
    }
    // a spool pushed on the left horn, a hank of thread over the right one
    let (c, d) = (l.p(1.72, -0.68, 3.66), l.dir(0.33, 0.72, 0.6));
    o.push(add(Disc(c - d * 0.62, c + d * 0.62, 0.78, 0.08), 0.03));
    for s in [-1.0, 1.0] {
        o.push(add(Disc(c + d * (0.72 * s) - d * cfg.pick(0.17, 0.26), c + d * (0.72 * s) + d * cfg.pick(0.17, 0.26), 1.08, 0.06), 0.02));
    }
    if !cfg.fdm {
        for x in [-0.3, 0.0, 0.3] {
            o.push(sub(hoop(c + d * x, d, 0.8, 0.07), 0.02));
        }
    }
    let r = cfg.pick(0.27, 0.42);
    for (y, dz) in cfg.choose(vec![(-0.75, 0.0), (-0.45, 0.12), (-0.15, -0.05)], vec![(-0.6, 0.0)]) {
        let q = |x: f64, z: f64| [-1.75 - x, y, 3.65 + dz + z];
        o.push(add(l.tube(&[q(-0.45, 0.1), q(0.0, 0.62), q(0.5, 0.1), q(0.72, -1.2), q(0.45, -2.2), q(0.15, -1.3), q(-0.45, 0.1)], &[r]), 0.06));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![boards(cfg)];
    ops.extend(gown(cfg));
    ops.extend(supplies(cfg));
    ops.extend(body(cfg));
    ops.extend(tail(cfg));
    ops.extend(arms(cfg));
    ops.extend(head(cfg));
    let crown = head_frame().p(0.0, 0.1, 2.6)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.11), DIAM)?, &[("crown", crown)])
}
