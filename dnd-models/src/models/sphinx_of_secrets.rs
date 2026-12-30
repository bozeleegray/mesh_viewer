//! Sphinx of Secrets (#1079), Large, 50 mm base: it sits like a cat before its library door, wings raised, a single claw at its lips. Beside it
//! stands the riddle, carved in stone. The last visitor is still thinking; by now it is a skeleton with a very long beard.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::bones::plain_skull;
use crate::kits::folk::{book, boulder, curve, face, hoop, lock, Local, Mouth};
use crate::kits::griffon::feather_wing_ops;
use crate::kits::legends::{floor, on, soil, TOP, WIDE};
use crate::kits::limbs::limb;
use crate::kits::monster::vrock::scaled;
use crate::kits::sculpt;
use crate::kits::true_dragon::claw;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

/// Head: turned a little toward the visitor.
fn head_frame() -> Local {
    Local(on(-0.2, -4.0, 30.6), rot(6.0, 0.0, -8.0), 1.75)
}

/// Paw of a lion on something level: c is the middle of the paw, 1.3 s over it.
fn paw(cfg: &Cfg, c: V3, fwd: V3, s: f64) -> Vec<Op> {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let side = f.cross(UP);
    let mut o = vec![add(Ellipsoid(c, v(1.75, 2.0, 1.3) * s, M3([side, f, UP])), 0.4)];
    for x in [-1.2, -0.42, 0.42, 1.2f64] {
        let d = (f + side * (0.14 * x)).unit();
        let a = c + side * (x * s) + d * ((1.35 - 0.2 * x.abs()) * s) - UP * (0.25 * s);
        let e = a + d * (0.95 * s) - UP * (0.2 * s);
        o.push(add(Cone(a, e, 0.75 * s, 0.68 * s), 0.12));
        o.extend(claw(cfg, e + d * (0.4 * s), d, -UP, 0.9 * s, 0.3 * s));
    }
    o
}

/// Lion's body, sitting; muscle under a short coat.
fn body() -> Vec<Op> {
    let e = |x: f64, y: f64, z: f64, r: V3, t: M3, k: f64| add(Ellipsoid(on(x, y, z), r, t), k);
    let mut o = vec![
        e(0.0, 6.0, 6.8, v(6.0, 6.4, 6.4), M3::ID, 0.5),
        add(limb(&[on(0.0, 5.6, 8.0), on(0.0, 2.6, 14.4), on(0.0, -0.4, 21.0)], &[5.6, 4.7, 4.5], 8), 1.5),
        e(0.0, -2.0, 19.6, v(4.7, 4.1, 5.2), rot(-8.0, 0.0, 0.0), 1.5),
        e(0.0, -3.6, 17.0, v(3.0, 2.8, 4.0), M3::ID, 1.4), // keel of the chest
        add(Cone(on(0.0, -1.4, 23.0), on(-0.2, -3.0, 28.6), 3.5, 2.3), 1.2),
    ];
    for s in [-1.0, 1.0] {
        o.push(e(s * 4.9, 3.6, 6.2, v(2.9, 5.4, 5.6), rot(-14.0, 0.0, s * 8.0), 1.0)); // thigh
        o.push(e(s * 5.5, -0.6, 3.2, v(1.9, 2.4, 2.4), M3::ID, 1.0)); // knee
        o.push(add(Cone(on(s * 5.9, 3.4, 1.7), on(s * 6.0, -2.6, 1.6), 1.45, 1.4), 0.7));
        o.push(e(s * 3.7, -1.6, 20.6, v(2.3, 3.2, 4.4), rot(-10.0, s * 8.0, 0.0), 1.0)); // shoulder
        o.push(e(s * 2.8, 1.4, 22.4, v(2.0, 2.2, 1.9), M3::ID, 1.0)); // root of the wing
    }
    o
}

/// Forelegs and paws: the left one on two books, the right one raised, a claw before the lips. Returns the paw at the lips, too.
fn legs(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        o.extend(paw(cfg, on(s * 6.0, -4.4, 1.7), v(0.12 * s, -1.0, 0.0), 1.05));
    }
    o.push(add(limb(&[on(4.1, -2.4, 19.0), on(4.8, -1.6, 11.4), on(4.3, -5.6, 5.6)], &[2.3, 1.65, 1.35], 8), 0.8));
    o.extend(paw(cfg, on(4.3, -6.6, 4.9), v(0.05, -1.0, 0.0), 1.05));
    // the raised one
    let l = head_frame();
    let lips = l.p(0.0, -2.75, -1.3);
    let c = lips + v(-1.7, -0.5, -4.4);
    let elbow = on(-7.6, -5.8, 16.0);
    o.push(add(limb(&[on(-4.1, -2.6, 19.4), elbow, c - UP * 1.6], &[2.3, 1.7, 1.3], 8), 0.8));
    let m = rot(0.0, 14.0, -6.0);
    o.push(add(Ellipsoid(c, v(1.75, 1.25, 1.85), m), 0.5));
    // bent toes, and the one that says hush
    for x in [-1.25, -0.45, 1.15] {
        let a = c + m * v(x, -0.4, 1.3);
        o.push(add(curve(&[a, a + m * v(0.0, -1.2, 0.5), a + m * v(0.0, -1.5, -0.7)], &[0.8, 0.72, 0.66]), 0.12));
        o.extend(claw(cfg, a + m * v(0.0, -1.7, -1.0), m * v(0.0, -0.5, -1.0).unit(), v(0.0, 1.0, 0.0), 0.8, 0.3));
    }
    let a = c + m * v(0.4, -0.3, 1.2);
    let e = lips - UP * 1.0 + v(0.0, -0.1, 0.0);
    o.push(add(curve(&[a, a.lerp(e, 0.5) - v(0.0, 0.3, 0.0), e], &[0.85, 0.75, 0.68]), 0.15));
    o.extend(claw(cfg, e + UP * 0.3, UP, v(0.0, 1.0, 0.0), 2.0, 0.42));
    // the claw touches the lower lip
    o.push(add(Cone(e, l.p(0.0, -2.0, -1.5), 0.5, 0.45), 0.1));
    o
}

/// A face that gives nothing away, in a striped headcloth with a jewel.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Purse, (-0.16, -0.05), (0.15, 0.34), 0.2);
    let r = |x: f64| cfg.r_haft(x);
    for s in [-1.0, 1.0] {
        // brows, lines of kohl
        o.push(add(l.tube(&[[s * 0.25, -2.02, 0.55], [s * 0.8, -1.95, 0.78], [s * 1.35, -1.5, 0.62]], &[0.3, 0.32, 0.26]), 0.1));
        o.push(add(l.tube(&[[s * 1.1, -1.75, 0.02], [s * 1.6, -1.2, -0.05]], &[cfg.r_feature(0.24)]), 0.06));
        // side of the cloth: falls behind the ear and forward over the chest
        for (i, x) in [0.0, 0.55, 1.1].into_iter().enumerate() {
            let k = i as f64;
            o.push(add(l.tube(&[[s * (1.75 + 0.2 * x), 0.2 + 0.3 * k, 1.0], [s * (2.35 + 0.25 * x), 0.1 + 0.35 * k, -0.9], [s * (2.2 + 0.4 * x), -0.5 + 0.4 * k, -2.8], [s * (1.3 + 0.6 * x), -1.2 + 0.4 * k, -4.7]], &[0.9, 1.05, 1.0, 0.85]), 0.25));
        }
        o.push(add(l.tube(&[[s * 0.95, -1.35, -4.75], [s * 1.7, -1.0, -4.85], [s * 2.6, -0.3, -4.75]], &[r(0.5)]), 0.12));
    }
    o.push(add(l.ell([0.0, 0.45, 0.85], [2.1, 2.1, 1.75]), 0.15));
    // stripes across the crown
    if !cfg.fdm {
        for t in linspace(-0.9, 2.1, 6) {
            let line: Vec<[f64; 3]> = linspace(-78.0, 78.0, 13)
                .map(|a| {
                    let (s, c) = f64::to_radians(a).sin_cos();
                    let k = (1.0 - ((t - 0.45) / 2.1) * ((t - 0.45) / 2.1)).sqrt();
                    [2.1 * k * s, t, 0.85 + 1.75 * k * c]
                })
                .collect();
            o.push(sub(l.tube(&line, &[0.2]), 0.08));
        }
    }
    let band: Vec<[f64; 3]> = linspace(-100.0, 100.0, 17).map(|a| { let (s, c) = f64::to_radians(a).sin_cos(); [2.12 * s, 0.2 - 2.15 * c, 1.15 + 0.1 * c] }).collect();
    o.push(add(l.tube(&band, &[r(0.55)]), 0.1));
    o.push(add(l.ell([0.0, -2.05, 1.35], [0.42, 0.4, 0.62]), 0.08));
    // tail of the cloth on the back
    o.push(add(l.tube(&[[0.0, 1.9, 0.4], [0.0, 2.5, -1.6], [0.0, 2.3, -3.6]], &[2.0, 1.5, 1.0]), 0.4));
    o
}

/// Broad collar: rows of beads on the chest.
fn collar(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, (w, d, y, z)) in [(3.6, 3.3, -2.2, 25.6), (4.5, 4.2, -2.1, 24.4), (5.3, 5.0, -1.9, 23.0)].into_iter().enumerate() {
        let line: Vec<V3> = linspace(-96.0, 96.0, 17)
            .map(|a| { let (s, c) = f64::to_radians(a).sin_cos(); on(w * s, y - d * c, z - 1.6 * c) })
            .collect();
        o.push(add(curve(&line, &[cfg.pick(0.72, 0.8)]), 0.25));
        if i == 2 {
            for p in line.iter().skip(2).step_by(2).take(7) {
                o.push(add(Ellipsoid(*p - UP * 0.9, v(0.62, 0.62, 0.95), M3::ID), 0.1));
            }
        }
    }
    // cloth under the beads
    o.push(add(Cone(on(0.0, -1.6, 22.4), on(0.0, -2.4, 26.0), 5.3, 3.2), 0.4));
    o
}

/// Stone tablet with a question mark, moss at its foot.
fn riddle(cfg: &Cfg) -> Vec<Op> {
    let l = Local(on(12.0, -11.6, 5.4), rot(-9.0, 4.0, 26.0), 1.0);
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, -0.8], [3.9, 1.0, 5.4], 0.25), 0.05),
        add(l.disc([0.0, -1.0, 4.4], [0.0, 1.0, 4.4], 3.9, 3.9, 0.25), 0.1),
        sub(l.sphere([4.3, -0.6, 5.6], 1.5), 0.15),
        add(boulder(on(12.2, -11.4, 0.6), v(5.0, 2.6, 1.6), rot(0.0, 0.0, 26.0), 10791), 0.3),
    ];
    let hook = [[-1.5, -1.0, 4.3], [-1.2, -1.0, 5.9], [0.1, -1.0, 6.6], [1.5, -1.0, 5.8], [1.5, -1.0, 4.2], [0.3, -1.0, 2.9], [0.0, -1.0, 1.6], [0.0, -1.0, 0.7]];
    o.push(add(l.tube(&hook, &[cfg.pick(0.6, 0.7)]), 0.1));
    o.push(add(l.sphere([0.0, -0.9, -1.0], 0.85), 0.08));
    // frame
    o.push(add(l.tube(&[[-3.2, -1.0, -3.6], [-3.2, -1.0, 4.4], [-2.2, -1.0, 6.7], [0.0, -1.0, 7.6], [1.6, -1.0, 7.2]], &[cfg.r_haft(0.4)]), 0.1));
    // crack
    o.push(sub(l.tube(&[[3.9, -1.0, 2.6], [2.8, -1.0, 1.4], [3.1, -1.0, 0.0], [2.2, -1.0, -1.4]], &[0.32, 0.26, 0.24, 0.18]), 0.08));
    o
}

/// The visitor: chin in hand, elbow on the knee, the beard down to the ground, a tally of the days on the block.
fn thinker(cfg: &Cfg) -> Vec<Op> {
    let b = Local(on(-12.4, -10.6, 2.0), rot(0.0, 0.0, -24.0), 1.0);
    let mut o = vec![add(b.cuboid([0.0, 0.0, 0.0], [3.1, 2.5, 2.4], 0.25), 0.1)];
    for (i, x) in linspace(-2.4, 2.0, cfg.choose(9, 5)).enumerate() {
        // every fifth stroke crosses the four before it
        let e = if i % 5 == 4 { 2.2 } else { 0.0 };
        o.push(sub(b.cone([x - e, -2.5, -0.5], [x, -2.5, 1.2], 0.2, 0.2), 0.06));
    }
    let q = |x: f64, y: f64, z: f64| b.p(x, y, z);
    let r = cfg.r_haft(0.55);
    // pelvis, spine, ribs
    let spine = [q(0.0, 0.4, 3.0), q(0.0, 0.9, 5.4), q(0.0, 0.4, 7.8), q(0.0, -0.8, 9.8)];
    o.push(add(b.ell([0.0, 0.2, 3.1], [2.1, 1.2, 1.1]), 0.3));
    o.push(sub(b.sphere([-1.0, -1.0, 3.6], 0.55), 0.1));
    o.push(sub(b.sphere([1.0, -1.0, 3.6], 0.55), 0.1));
    o.push(add(curve(&spine, &[0.8, 0.7, 0.75, 0.7]), 0.2));
    for (y, z, w) in [(0.8, 5.5, 1.5), (0.7, 6.7, 1.75), (0.3, 7.9, 1.65)] {
        let ring: Vec<[f64; 3]> = linspace(-180.0, 180.0, 17).map(|a| { let (s, c) = f64::to_radians(a).sin_cos(); [w * s, y - 1.1 + 1.2 * c, z - 0.35 + 0.35 * c] }).collect();
        o.push(add(b.tube(&ring, &[r]), 0.12));
    }
    o.push(add(b.cone([0.0, -1.5, 4.9], [0.0, -1.95, 7.7], r, 0.7), 0.15));
    let (sh, neck) = ([1.9, -0.4, 8.7], [0.0, -0.3, 8.9]);
    let skull = Local(q(0.0, -2.4, 11.9), b.r * rot(16.0, 0.0, 8.0), 0.92);
    o.extend(plain_skull(cfg, skull.c, skull.r, skull.s, None));
    o.push(add(skull.tube(&[[1.5, 0.2, -1.6], [1.1, -1.5, -2.6], [0.0, -2.1, -2.8], [-1.1, -1.5, -2.6], [-1.5, 0.2, -1.6]], &[0.6]), 0.15)); // jaw
    o.push(add(Cone(q(0.0, -0.8, 9.6), skull.p(0.0, 0.6, -1.2), 0.75, 0.75), 0.15));
    let (knee, hip) = ([1.5, -4.2, 4.0], [1.2, -0.2, 3.0]);
    for s in [-1.0, 1.0] {
        let m = |p: [f64; 3]| q(s * p[0], p[1], p[2]);
        o.push(add(Cone(q(neck[0], neck[1], neck[2]), m(sh), r, 0.75), 0.15));
        o.push(add(curve(&[m(hip), m([1.4, -2.2, 3.7]), m(knee)], &[0.8, r, 0.85]), 0.12));
        o.push(add(Sphere(m(knee), 0.95), 0.1));
        o.push(add(curve(&[m(knee), m([1.5, -4.1, 1.2]), m([1.5, -4.0, -1.2])], &[0.8, r, 0.65]), 0.12));
        o.push(add(Cone(m([1.5, -3.8, -1.4]), m([1.7, -5.6, -1.6]), 0.75, 0.62), 0.15));
    }
    // right elbow on the knee, the fist under the jaw; the other arm lies on its knee
    let chin = skull.p(-0.7, -1.9, -3.5);
    let fist = [chin, q(-1.5, -4.0, 5.0), q(-sh[0], sh[1], sh[2])];
    o.push(add(Cone(fist[2], fist[1], 0.65, 0.65), 0.12));
    o.push(add(Cone(fist[1], fist[0], 0.65, 0.6), 0.12));
    o.push(add(Sphere(fist[1], 0.8), 0.1));
    o.push(add(Ellipsoid(fist[0], v(1.0, 0.85, 0.85), b.r), 0.12));
    let (e, h) = (q(2.8, -1.6, 5.8), q(1.4, -4.2, 5.0));
    o.push(add(curve(&[q(sh[0], sh[1], sh[2]), e], &[0.65]), 0.12));
    o.push(add(curve(&[e, h], &[0.65]), 0.12));
    o.push(add(Ellipsoid(h, v(0.95, 1.2, 0.6), b.r), 0.12));
    // beard
    let g = Local(b.c, b.r, 1.0);
    let root = b.local(skull.p(0.35, -2.1, -2.9));
    for (x, end) in [(-0.35, [0.2, -5.8, -1.7]), (0.45, [0.9, -6.4, -1.75])] {
        o.extend(lock(cfg, &g, &[[root[0] + x, root[1], root[2]], [0.3 + x, -5.0, 5.4], [0.3 + x, -5.3, 1.4], end], [1.0, 0.0, 0.0], 0.55, 3, (0.55, 0.45), 0.15));
    }
    o
}

/// Tail round the left side with a tuft, books under the left paw, pebbles.
fn scene(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, soil(cfg, 10790))];
    let tail = [on(0.0, 11.4, 3.4), on(4.6, 14.6, 1.8), on(10.8, 12.6, 1.7), on(14.4, 6.4, 1.7), on(14.6, -0.4, 1.8), on(12.4, -4.4, 2.4)];
    o.push(add(curve(&tail, &[2.0, 1.35, 1.2, 1.1, 1.0, 1.2]), 0.6));
    let (e, d) = (tail[5], (tail[5] - tail[4]).unit());
    o.push(add(Ellipsoid(e + d * 0.6, v(1.7, 1.7, 2.1), crate::geom::basis(d, UP)), 0.4));
    for (x, z) in [(-0.8, 0.4), (0.0, 0.9), (0.8, 0.3), (0.0, -0.4)] {
        let s = d.cross(UP).unit();
        o.push(add(Cone(e + d, e + d * 3.4 + s * x + UP * z, 1.0, cfg.r_feature(0.35)), 0.2));
    }
    for (z, a, w) in [(1.2, 12.0, 3.3), (2.75, -8.0, 2.9)] {
        o.extend(book(cfg, &Local(on(4.4, -7.4, z), rot(0.0, 0.0, a), 1.0), [w, 2.7, 0.85]));
    }
    o.push(add(Cone(on(4.4, -7.4, 0.0), on(4.4, -7.4, 3.0), 1.8, 1.8), 0.05));
    // a scroll that nobody was meant to read, sealed
    let (a, b) = (on(-3.0, -14.4, 1.3), on(2.2, -16.0, 1.3));
    o.push(add(Cone(a, b, 1.0, 1.0), 0.15));
    o.push(add(hoop(a.lerp(b, 0.5), b - a, 1.0, cfg.r_haft(0.4)), 0.08));
    o.push(add(Sphere(a.lerp(b, 0.5) - v(0.2, 0.9, -0.3), 0.65), 0.08));
    for (x, y, r, i) in [(-14.6, 6.6, 2.4, 0), (-12.0, 10.2, 1.7, 1), (17.6, -3.6, 1.4, 2)] {
        o.push(add(boulder(on(x, y, 0.4), v(1.2, 1.0, 0.8) * r, rot(0.0, 0.0, 50.0 * f64::from(i)), 10792 + i as u64), 0.2));
    }
    // foot of a broken column behind it
    let c = Local(on(-11.6, 13.0, 0.0), rot(0.0, 0.0, 0.0), 1.0);
    o.push(add(Cuboid(c.p(0.0, 0.0, 0.8), v(3.2, 3.2, 1.0), 0.2, c.r), 0.05));
    o.push(add(c.disc([0.0, 0.0, 1.5], [0.6, 0.0, 6.0], 2.5, 2.4, 0.2), 0.15));
    for a in linspace(0.0, 330.0, 12) {
        let (s, k) = f64::to_radians(a).sin_cos();
        o.push(sub(c.cone([2.6 * s, 2.6 * k, 2.2], [0.6 + 2.5 * s, 2.5 * k, 6.4], 0.38, 0.38), 0.08));
    }
    o.push(sub(c.ell([2.0, -1.4, 6.6], [2.6, 2.4, 1.4]), 0.15));
    o
}

/// Quills through the narrow ends of the five outer feathers of `feather_wing_ops`, which would hang on by a hair at this size.
fn quills(cfg: &Cfg, sx: f64) -> Vec<Op> {
    let (wr, hd) = (v(sx * 4.7, 0.9, 4.6), v(sx * 6.1, 0.1, 7.0));
    let span = (hd - wr).unit();
    let nrm = span.cross(v(0.0, 1.0, -0.6)).unit() * sx;
    let back = nrm.cross(span).unit();
    let back = if back[1] < 0.0 { -back } else { back };
    (0..5)
        .map(|i| {
            let t = f64::from(i) / 8.0;
            let (s, c) = (6.0 + 74.0 * t).to_radians().sin_cos();
            let d = span * c + back * s;
            let l = (4.3 - 1.1 * t) * if i % 2 == 1 { 1.0 } else { 0.94 };
            let a = hd + (wr - hd) * (0.9 * t) + nrm * (0.09 * f64::from(i));
            add(Cone(a + d * (l - 0.7), a + d * (l + 0.7), cfg.r_feature(0.2), cfg.r_feature(0.17)), 0.05)
        })
        .collect()
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    const WING: f64 = 1.72;
    let mut o = scene(cfg);
    o.extend(body());
    o.extend(legs(cfg));
    o.extend(collar(cfg));
    o.extend(head(cfg));
    let fine = cfg.before_scaling(WING);
    for s in [-1.0, 1.0] {
        let mut wing = feather_wing_ops(&fine, s, V3::default());
        wing.extend(quills(&fine, s));
        o.extend(scaled(wing, on(s * 3.0, 1.9, 22.8), WING));
    }
    o.extend(riddle(cfg));
    o.extend(thinker(cfg));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, WIDE, 0.13, 0.0, &parts(cfg))?, &[("top", head_frame().p(0.0, 0.3, 2.6)[2] - TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(WIDE, parts);
    }
}
