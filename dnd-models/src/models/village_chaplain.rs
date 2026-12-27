//! Village Chaplain (#1716), Medium, 25 mm base: a round, tonsured chaplain sings out over his handbell for the evening
//! service, the prayer book clasped to his chest. Poor as church mice, the church mice give all the same: one lets a coin
//! into the poor box, the next waits its turn with another. He stands on the worn step of the chapel, a candle behind him.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Prim, Sphere};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// Top of the chapel step above the base top.
const STEP: f64 = 1.7;

fn stand() -> Local {
    Local(at(-1.5, 1.9, STEP), rot(0.0, 0.0, -8.0), 1.0)
}

/// Middle of the bell's handle, and the way it points: up and out to his right.
fn bell_hand() -> (V3, V3) {
    let b = stand();
    (b.p(-5.3, -1.9, 18.6), b.dir(-0.62, -0.3, 0.72))
}

/// Two long stones, hollowed by feet where he stands.
fn step() -> Vec<Op> {
    let worn = Noise2::new(1.6, 1716);
    let f = move |p: V3| {
        let (x, y, z) = (p[0], p[1], p[2] - H);
        let hollow = 0.3 * (-((x + 1.5) / 4.0).powi(2) - ((y + 4.6) / 2.6).powi(2)).exp();
        let joint = 0.35 * (1.0 - (x - 3.6 + 0.08 * worn.at(z * 2.0, y)).abs() / 0.26).clamp(0.0, 1.0);
        let top = STEP - hollow - joint + 0.06 * worn.at(x, y);
        let edge = -4.7 - 0.12 * worn.at(x * 0.6, z) + joint;
        smax(smax((z - top) * 0.8, (edge - y) * 0.85, 0.35), x.hypot(y) - 10.9, 0.3)
    };
    vec![
        add(Func(f, at(-11.3, -5.4, -0.6), at(11.3, 11.3, STEP + 0.3)), 0.0),
        sub(Ellipsoid(at(-7.9, -5.0, STEP), v(0.9, 0.7, 0.6), rot(0.0, 20.0, 30.0)), 0.08), // chipped edge
        sub(Ellipsoid(at(1.9, -4.9, STEP + 0.05), v(0.6, 0.45, 0.4), rot(0.0, -15.0, 0.0)), 0.08),
    ]
}

/// Mouse with a coin nearly its own size.
fn donor(cfg: &Cfg, l: &Local, tail: &[[f64; 3]]) -> Vec<Op> {
    let mut o = mouse(cfg, l, tail);
    let (c, d) = (l.p(0.0, -0.95, 0.62), l.dir(0.0, 1.0, 0.0));
    let t = cfg.pick(0.27, 0.36);
    o.push(add(Disc(c - d * t, c + d * t, 0.98, 0.08), 0.04));
    if !cfg.fdm {
        o.push(sub(hoop(c - d * t, d, 0.72, 0.09), 0.03));
        o.push(add(Sphere(c - d * (t - 0.05), 0.28), 0.04));
    }
    o
}

/// Poor box on a turned post, iron straps and a padlock; the first mouse on the lid.
fn poor_box(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(6.0, -5.7, 0.0), rot(0.0, 0.0, 14.0), 1.0);
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 0.4], [1.75, 1.6, 0.75], 0.15), 0.08),
        add(l.cone([0.0, 0.0, 0.8], [0.0, 0.0, 3.0], 1.05, 0.95), 0.12),
        add(hoop(l.p(0.0, 0.0, 1.75), UP, 1.0, cfg.pick(0.34, 0.42)), 0.08),
        add(l.cone([0.0, 0.0, 2.0], [0.0, 0.0, 3.3], 0.9, 1.6), 0.15),
        add(l.cuboid([0.0, 0.0, 4.5], [2.25, 1.75, 1.4], 0.12), 0.05),
        add(l.cuboid([0.0, 0.0, 5.95], [2.5, 2.0, 0.34], 0.15), 0.04),
    ];
    for z in [4.0, 4.95] {
        // board joints
        for (a, b) in [([-2.3, -1.78, z], [2.3, -1.78, z]), ([-2.28, -1.8, z], [-2.28, 1.8, z]), ([2.28, -1.8, z], [2.28, 1.8, z]), ([-2.3, 1.78, z], [2.3, 1.78, z])] {
            o.push(sub(l.cone(a, b, 0.13, 0.13), 0.04));
        }
    }
    for x in [-1.5, 1.5] {
        // iron straps up the front and over the lid, with nails
        o.push(add(l.cuboid([x, 0.0, 4.55], [0.36, 1.98, 1.5], 0.1), 0.03));
        o.push(add(l.cuboid([x, 0.0, 6.0], [0.36, 2.18, 0.5], 0.1), 0.03));
        if !cfg.fdm {
            for z in [3.6, 4.5, 5.35] {
                o.push(add(l.sphere([x, -1.98, z], 0.2), 0.03));
            }
        }
    }
    // hasp and padlock
    o.push(add(l.cuboid([0.0, -2.0, 5.55], [0.34, 0.24, 0.6], 0.1), 0.04));
    o.push(add(hoop(l.p(0.0, -2.12, 4.95), l.dir(0.0, 1.0, 0.0), 0.42, cfg.pick(0.24, 0.34)), 0.03));
    o.push(add(l.cuboid([0.0, -2.05, 4.35], [0.72, 0.42, 0.58], 0.15), 0.04));
    if !cfg.fdm {
        o.push(sub(l.sphere([0.0, -2.5, 4.42], 0.17), 0.03));
        o.push(sub(l.cone([0.0, -2.5, 4.4], [0.0, -2.5, 4.1], 0.09, 0.09), 0.03));
    }
    // slot, the coin halfway in
    o.push(sub(l.cuboid([0.0, -1.05, 6.4], [1.2, 0.36, 0.42], 0.05), 0.04));
    let s = cfg.pick(1.32, 1.5);
    let m = Local(l.p(0.0, 0.25, 6.25), l.1, s);
    o.extend(donor(cfg, &m, &[[0.0, 0.7, 0.25], [0.5, 1.15, 0.05], [1.15, 1.0, 0.15], [1.6, 0.5, 0.1]]));
    // the next in line, on the ground before the step
    let m = Local(at(-3.4, -7.9, 0.35), rot(0.0, 0.0, 28.0), s);
    o.extend(donor(cfg, &m, &[[0.0, 0.7, 0.3], [-0.6, 1.2, 0.15], [-1.4, 1.2, 0.1], [-2.0, 0.6, 0.1]]));
    o
}

/// Wrought stand with a thick candle, wax run down over the pan.
fn candle(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(6.7, 5.3, STEP), M3::ID, 1.0);
    let r = cfg.r_haft(0.5);
    let mut o = vec![add(l.cone([0.0, 0.0, 0.3], [0.0, 0.0, 8.6], r + 0.05, r), 0.1)];
    for a in round(3, 0.5) {
        let (s, c) = a.sin_cos();
        o.push(add(l.tube(&[[0.0, 0.0, 2.7], [0.95 * c, 0.95 * s, 1.9], [1.45 * c, 1.45 * s, 0.7], [2.25 * c, 2.25 * s, 0.25]], &[cfg.pick(0.38, 0.5)]), 0.12));
        o.push(add(l.sphere([2.25 * c, 2.25 * s, 0.2], 0.52), 0.08));
    }
    for (z, q) in [(3.0, 0.85), (5.6, 0.95), (7.5, 0.75)] {
        o.push(add(l.ell([0.0, 0.0, z], [q, q, 0.55]), 0.12));
    }
    o.push(add(l.cone([0.0, 0.0, 7.7], [0.0, 0.0, 8.7], 0.5, 1.6), 0.15));
    o.push(add(Disc(l.p(0.0, 0.0, 8.5), l.p(0.0, 0.0, 9.15), 1.95, 0.2), 0.06));
    o.push(add(Disc(l.p(0.0, 0.0, 8.9), l.p(0.0, 0.0, 12.6), 1.12, 0.25), 0.15));
    o.push(sub(l.ell([0.0, 0.0, 12.75], [0.75, 0.75, 0.4]), 0.1));
    for (i, a) in round(if cfg.fdm { 5 } else { 8 }, 0.3).enumerate() {
        let (s, c) = a.sin_cos();
        let z = [9.5, 10.9, 10.2, 11.4, 9.3, 10.6, 11.2, 9.9][i];
        let w = cfg.pick(0.27, 0.38);
        o.push(add(l.tube(&[[0.95 * c, 0.95 * s, 12.5], [1.18 * c, 1.18 * s, 12.1], [1.2 * c, 1.2 * s, z]], &[w, w, w * 1.25]), 0.08));
    }
    o.push(tongue(cfg, l.p(0.0, 0.0, 12.9), v(-0.35, 0.1, 0.0), 2.6, cfg.pick(0.6, 0.7)));
    o
}

/// Handbell: turned handle, flared bronze mouth with a bead line, the clapper thrown against the lip.
fn bell(cfg: &Cfg) -> Vec<Op> {
    let (c, d) = bell_hand();
    let m = basis(d, UP);
    let o0 = c + d * 1.75;
    let r = cfg.r_haft(0.42);
    let rows = [(0.0, 0.7), (0.35, 1.2), (0.9, 1.42), (2.0, 1.55), (2.8, 1.85), (3.5, 2.3)];
    let wall = cfg.pick(0.62, 0.7);
    let f = move |p: V3| {
        let q = m.inv(p - o0);
        let (l, z) = (q[0].hypot(q[1]), q[2]);
        let edge = interp(z, &rows);
        let outer = smax((l - edge) * 0.8, (-z).max(z - 3.5), 0.12);
        smax(outer, -((l - edge + wall) * 0.8).max(0.8 - z), 0.1)
    };
    let e = V3::splat(4.6);
    let end = o0 + d * 3.45 + (m.0[0] * 0.6 - m.0[1] * 0.8) * 0.95;
    let mut o = vec![
        add(Cone(c - d * 1.6, o0 + d * 0.2, r, r), 0.12),
        add(Ellipsoid(c - d * 1.75, v(0.75, 0.75, 0.6), m), 0.08),
        add(Disc(o0 - d * 0.35, o0 + d * 0.1, 0.85, 0.12), 0.08),
        add(Func(f, o0 - e, o0 + e), 0.05),
        add(Cone(o0 + d * 0.5, end, cfg.pick(0.35, 0.5), cfg.pick(0.35, 0.5)), 0.05),
        add(Sphere(end, 0.75), 0.05),
    ];
    o.push(add(hoop(o0 + d * 3.35, d, 2.08, cfg.pick(0.36, 0.42)), 0.1)); // rolled lip
    for (t, q) in [(1.3, 1.46), (2.6, 1.78)] {
        o.push(add(hoop(o0 + d * t, d, q, cfg.pick(0.2, 0.3)), 0.05));
    }
    o
}

/// Wide sleeve of the habit from the shoulder over the elbow to `cut` of the forearm, open at the end; then the arm.
fn sleeve(cfg: &Cfg, sh: V3, wrist: V3, pole: V3, cut: f64, hand: V3) -> Vec<Op> {
    let (e, w) = two_bone(sh, wrist, 4.1, 3.9, pole);
    let (d1, d2) = ((e - sh).unit(), (w - e).unit());
    let end = mix(e, w, cut);
    let sag = (UP * -1.0 - d2 * -d2[2]) * 0.45;
    let arm = union![0.6; Sphere(sh, 1.6), Cone(sh, e, 1.55, 1.5), Cone(e, end + sag, 1.5, 1.75)];
    let (lo, hi) = arm.bbox();
    let along = (d1 + d2).unit();
    let cloth = move |p: V3| {
        let q = p - e;
        // cut square at the opening, creased round the elbow
        smax(arm.at(p) * 0.9 + 0.13 * (-q.dot(q) / 7.0).exp() * (4.4 * q.dot(along)).cos(), (p - end).dot(d2), 0.15)
    };
    vec![
        add(Func(cloth, lo, hi), 0.35),
        sub(Cone(end + sag + d2 * 0.5, end + sag * 0.8 - d2 * 1.0, 1.2, 0.95), 0.1),
        add(hoop(end + sag - d2 * 0.18, d2, 1.62, cfg.pick(0.3, 0.42)), 0.08),
        add(Cone(e, w, 1.0, 0.7), 0.08),
        add(Cone(w, hand, 0.7, 0.62), 0.2),
    ]
}

fn chaplain(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let mut o = Vec::new();
    // sandals below the hem
    for (s, y, turn) in [(1.0, -3.2, 0.25), (-1.0, -2.6, -0.4)] {
        let (a, f) = (b.p(s * 1.75, y, 1.05), b.dir(turn, -1.0, 0.0));
        o.extend(shoe(a, f, 0.95));
        let w = f.cross(UP);
        for t in [0.75, 1.45] {
            let q = a + f * t;
            o.push(add(curve(&[q + w * 0.95 - UP * 0.75, q + w * 0.55 + UP * 0.35, q - w * 0.55 + UP * 0.35, q - w * 0.95 - UP * 0.75].map(|p| p - UP * 0.12 * t), &[cfg.pick(0.26, 0.4)]), 0.05));
        }
    }

    // the habit
    let habit = Gown {
        rows: vec![[-0.3, 4.35, 4.1, 0.0, 0.0], [2.5, 4.0, 3.75, 0.0, 0.0], [5.5, 3.8, 3.6, 0.0, -0.15], [7.2, 3.8, 3.65, 0.0, -0.35], [9.2, 4.0, 3.95, 0.0, -0.55], [11.0, 3.8, 3.5, 0.0, -0.4], [12.8, 3.45, 2.7, 0.0, -0.05], [14.1, 2.85, 2.1, 0.0, 0.15], [15.2, 1.5, 1.4, 0.0, 0.1]],
        folds: |a: f64, z: f64| {
            let skirt = ((7.0 - z) / 5.0).clamp(0.0, 1.0) * 0.36 * (9.0 * a + 0.8 * (2.0 * a).sin() + 0.12 * z).cos();
            skirt + 0.2 * (-((z - 7.9) / 0.55).powi(2)).exp() - 0.12 * (-((z - 7.1) / 0.4).powi(2)).exp()
        },
        frame: b,
    };
    let hem = habit.band(-180.0, 180.0, 0.75, -0.02, cfg.pick(0.26, 0.4));
    // rope belt: two strands wound round each other, both ends hanging with knots
    let tw = cfg.pick(0.17, 0.12);
    let rr = cfg.pick(0.29, 0.42);
    for ph in [0.0, PI] {
        let p: Vec<V3> = linspace(0.0, 360.0, 145).map(|a| { let u = a.to_radians() * 24.0 + ph; habit.on(a, 7.1 + tw * u.sin(), 0.15 + tw * u.cos()).0 }).collect();
        let n = p.len();
        o.push(add(crate::sdf::Tube::new(&p, &vec![rr; n], true), 0.05));
    }
    let (k, kn) = habit.on(-24.0, 7.1, 0.35);
    for (da, len) in [(-5.0, 4.4), (5.0, 3.2)] {
        let end = habit.on(-24.0 + da, 7.1 - len, 0.35).0;
        let mid = habit.on(-24.0 + da * 1.2, 7.1 - len * 0.5, 0.35).0;
        o.push(add(curve(&[k, mid, end], &[cfg.pick(0.36, 0.48)]), 0.08));
        for t in [0.45, 0.75] {
            o.push(add(Sphere(mix(k, end, t) * 0.5 + if t < 0.6 { mid } else { mix(mid, end, 0.5) } * 0.5, cfg.pick(0.52, 0.62)), 0.06));
        }
        o.push(add(Cone(end, end - UP * 0.8 + kn * 0.05, 0.4, cfg.pick(0.52, 0.58)), 0.06));
    }
    o.push(add(Ellipsoid(k, v(0.75, 0.6, 0.62), basis(UP, kn)), 0.08));

    // holy symbol: a wooden sun on a cord, resting on the belly
    let (sun, sn) = habit.on(-18.0, 10.0, 0.22);
    let mut cord = vec![b.p(-1.45, -0.6, 15.1)];
    cord.extend(habit.line(&[(-30.0, 13.3), (-24.0, 11.8)], 0.12));
    cord.push(sun + UP * 1.0);
    let f = Local(sun, basis(sn, UP), 1.0);
    let mut badge = vec![add(Disc(sun - sn * 0.5, sun + sn * 0.24, 0.72, 0.1), 0.04)];
    for (i, a) in round(8, 0.0).enumerate() {
        let (s, c) = a.sin_cos();
        let l = if i % 2 == 0 { 1.4 } else { 1.15 };
        badge.push(add(f.cone([0.6 * c, 0.6 * s, -0.05], [l * c, l * s, -0.08], cfg.pick(0.3, 0.38), cfg.pick(0.24, 0.36)), 0.04));
    }
    if !cfg.fdm {
        badge.push(sub(hoop(sun + sn * 0.24, sn, 0.42, 0.09), 0.03));
    }
    o.push(add(habit, 0.15));
    o.push(add(hem, 0.1));
    o.push(add(curve(&cord, &[cfg.pick(0.24, 0.38)]), 0.06));
    o.extend(badge);

    // cowl: a thick roll round the neck, the hood hanging down the back
    let roll: Vec<[f64; 3]> = linspace(0.0, TAU, 25).map(|a: f64| [2.05 * a.sin(), 0.05 - 1.95 * a.cos(), 14.75 - 0.55 * a.cos()]).collect();
    o.push(add(b.tube(&roll, &[0.72]), 0.3));
    let roll: Vec<[f64; 3]> = linspace(0.0, TAU, 25).map(|a: f64| [2.75 * a.sin(), 0.1 - 2.45 * a.cos(), 14.0 - 0.85 * a.cos()]).collect();
    o.push(add(b.tube(&roll, &[0.55]), 0.35));
    o.push(add(union![0.8; b.ell([0.0, 2.45, 13.8], [2.1, 1.35, 1.6]), b.cone([0.0, 2.6, 12.8], [0.0, 2.75, 10.6], 1.15, 0.45)], 0.35));
    o.push(sub(b.ell([0.0, 2.75, 15.2], [1.3, 0.6, 0.75]), 0.3));

    // right arm up, the bell in the fist
    let (c, d) = bell_hand();
    let out = b.dir(0.45, 0.35, -0.9);
    let out = (out - d * out.dot(d)).unit();
    o.extend(sleeve(cfg, b.p(-2.95, 0.2, 13.3), c + out * 1.5, b.dir(-1.0, 0.3, -0.5), 0.35, c + out * 0.9));
    o.extend(grip(cfg, c, d, out, cfg.r_haft(0.42), 1.12, 1.0));
    o.extend(bell(cfg));

    // prayer book against the chest, the left hand spread over the cover
    let k = Local(b.p(1.45, -3.85, 12.1), b.1 * rot(-14.0, -10.0, 14.0) * M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]), 1.0);
    o.extend(book(cfg, &k, [1.6, 2.1, 0.75]));
    if !cfg.fdm {
        for (x, y) in [(-1.25, 1.7), (1.25, 1.7), (-1.25, -1.7), (1.25, -1.7)] {
            o.push(add(k.sphere([x, y, 0.72], 0.25), 0.03));
        }
    }
    // ribbon out of the pages
    o.push(add(k.tube(&[[0.4, -1.7, 0.0], [0.5, -2.5, 0.05], [0.35, -3.3, 0.0]], &[cfg.pick(0.3, 0.42)]), 0.04));
    let palm = k.p(1.05, -0.35, 1.05);
    let wrist = k.p(2.5, -1.0, 0.85);
    o.extend(sleeve(cfg, b.p(2.95, 0.2, 13.3), wrist, b.dir(1.0, 0.1, -0.9), 0.62, palm));
    let hm = k.1 * rot(0.0, 0.0, 20.0);
    o.push(add(Ellipsoid(palm, v(1.15, 0.95, 0.48), hm), 0.15));
    let rf = cfg.pick(0.31, 0.46);
    let n = if cfg.fdm { 3 } else { 4 };
    for i in 0..n {
        let u = f64::from(i) / f64::from(n - 1);
        let (y0, y1) = (-0.95 + 1.35 * u, -1.25 + 2.15 * u);
        let l = 1.0 - 0.25 * (u - 0.6).abs();
        o.push(add(curve(&[k.p(0.55, y0, 1.15), k.p(0.55 - 0.85 * l, 0.5 * (y0 + y1) + 0.05, 1.25), k.p(0.55 - 1.7 * l, y1, 0.95)], &[rf * 1.12, rf, rf * 0.92]), 0.05));
    }
    o.push(add(curve(&[k.p(1.45, 0.2, 1.05), k.p(1.25, 1.0, 1.15), k.p(0.95, 1.65, 0.95)], &[rf * 1.25, rf * 1.1, rf]), 0.06));

    o.extend(head(cfg));
    o
}

/// Head thrown back in song: full cheeks, eyebrows up, a fringe of curls round the shaved crown.
fn head(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let l = Local(b.p(0.0, -0.95, 17.75), b.1 * rot(-8.0, 5.0, -14.0), 1.03);
    let mut o = vec![add(Cone(b.p(0.0, 0.1, 14.2), l.p(0.0, 0.3, -0.8), 1.5, 1.4), 0.35)];
    o.extend(face(cfg, &l, Mouth::Purse, (-0.1, 0.08), (0.38, 0.52), 0.0));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.12, -1.4, -0.85], [0.74, 0.66, 0.64]), 0.25));
        o.extend(lock(cfg, &l, &[[s * 0.34, -2.12, 1.02], [s * 0.85, -2.06, 1.2], [s * 1.45, -1.65, 0.72]], [0.0, 0.0, 1.0], 0.13, 2, (0.27, 0.22), 0.07));
    }
    // double chin, open mouth
    o.push(add(l.ell([0.0, -0.95, -2.2], [1.35, 1.0, 0.62]), 0.3));
    o.push(add(l.ell([0.0, -1.75, -1.42], [0.8, 0.52, 0.75]), 0.15));
    let ring: Vec<[f64; 3]> = linspace(0.0, TAU, 17).map(|a: f64| [0.5 * a.sin(), -2.2 + 0.1 * (1.0 - a.cos()), -1.42 + 0.52 * a.cos()]).collect();
    o.push(add(l.tube(&ring, &[cfg.pick(0.2, 0.28)]), 0.08));
    o.push(sub(l.ell([0.0, -2.4, -1.42], [0.4, 0.8, 0.44]), 0.05));
    // fringe: two rows of curls
    let n = if cfg.fdm { 11 } else { 17 };
    for (row, (z, wide, r)) in [(0.95, 1.0, 0.5), (0.3, 1.05, 0.52), (-0.4, 1.03, 0.5), (-1.0, 0.95, 0.45)].into_iter().enumerate() {
        for a in linspace(58.0, 302.0, n - row) {
            let (s, c) = f64::to_radians(a + 4.0 * (row as f64 * 2.3).sin()).sin_cos();
            if row > 0 && c > -0.1 {
                continue; // face and ears
            }
            let p = l.p(1.88 * wide * s, 0.12 - 2.05 * wide * c, z + 0.1 * (a * 0.37).sin());
            let out = l.dir(s, -c, 0.2);
            o.push(add(Sphere(p, cfg.pick(r, r + 0.13)), 0.08));
            if !cfg.fdm {
                o.push(sub(hoop(p + out * 0.44, out, 0.24, 0.08), 0.05));
            }
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let relief = heightfield(Style::Flagstone, 1716);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| relief(x, y))];
    ops.extend(step());
    ops.extend(candle(cfg));
    ops.extend(chaplain(cfg));
    ops.extend(poor_box(cfg));
    // a coin that missed, on the step
    let c = at(2.9, -3.6, STEP + 0.12);
    ops.push(add(Disc(c - UP * 0.4, c + v(0.03, 0.0, 0.2), 0.85, 0.08), 0.04));
    ops.push(add(Cuboid(c + UP * 0.2, v(0.3, 0.3, 0.12), 0.05, rot(0.0, 0.0, 30.0)), 0.03));
    let mut f = field(cfg, &ops, 0.12);
    let fuller = cfg.pick(0.015, 0.045); // for the wall-thickness limit
    f.map(|_, d| d - fuller);
    let mut built: Built = finish(cfg, f, DIAM)?.into();
    built.info.push(("height", stand().p(0.0, 0.0, 20.2)[2] - H));
    Ok(built)
}
