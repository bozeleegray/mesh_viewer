//! Elwetritsch (#2837), Large, 50 mm base: the shy bird of Palatine folklore, something like a hen with a very long bill and antlers. Locals
//! take a visitor out at night with a sack and a lantern, tell them to hold the sack open and wait, and go home.
//! This goblin has fallen for it. It kneels, grinning, the sack held open before it; behind it stands the Elwetritsch and lowers a larger
//! sack over its head. The chick practises: it has a sack over its own head.
//! The hunt is given in the frame `hunt`: goblin and bird look toward its -y, to the right front of the base, and turn their right sides
//! (x < 0) to the viewer.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::fire_kin::lick;
use crate::kits::folk::curve;
use crate::kits::goblin::{grip_hand_ops, head, Mood};
use crate::kits::legends::{blades, eye, floor, on, shingles, soil, TOP as H, WIDE};
use crate::kits::limbs::FlatCone;
use crate::kits::place::Local;
use crate::kits::sculpt::{self, boulder, spline};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Func, Op, Prim, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const SEED: u64 = 2837;
/// Trunk of the bird: middle, radii (across, up, along) and the way its breast points.
const BODY: [V3; 3] = [v(0.0, 10.0, 13.2), v(4.9, 5.0, 6.6), v(0.0, -0.93, 0.36)];
/// The bird's sack: middle of its mouth, and its other end, which hangs from the bill.
const MOUTH: V3 = v(0.0, -6.3, 15.4);
const END: V3 = v(0.0, -5.5, 25.6);
/// Radius of the sack over the height from its mouth.
const LARGE: [[f64; 2]; 7] = [[5.0, 0.0], [5.2, 1.6], [4.8, 4.0], [3.8, 6.4], [2.4, 8.3], [1.1, 9.5], [0.0, 10.2]];
/// The goblin's sack, lying on the ground with its mouth to the front: middle of the mouth, way out of it.
const SMALL_MOUTH: V3 = v(0.0, -16.0, 4.0);
const SMALL_OUT: V3 = v(0.0, -0.86, 0.5);
const SMALL: [[f64; 2]; 6] = [[3.4, 0.0], [3.5, 1.2], [3.3, 3.0], [2.7, 4.8], [1.5, 6.2], [0.0, 6.7]];
/// Shoulder, elbow and wrist of the bird's left wing.
const ARM: [V3; 3] = [v(4.0, 6.4, 16.0), v(7.4, 3.6, 14.6), v(6.7, -2.4, 16.2)];
/// Main beam of the left antler in the frame of the head.
const BEAM: [[f64; 3]; 4] = [[0.9, 0.3, 1.4], [2.4, 2.2, 3.8], [4.2, 3.2, 6.6], [4.6, 2.2, 9.6]];
/// Posts of the vineyard on the base.
const POSTS: [[f64; 2]; 2] = [[3.0, 18.2], [17.0, 10.4]];

fn hunt() -> Local {
    Local::new(on(0.0, 0.0, 0.0), rot(0.0, 0.0, 62.0), 1.0)
}

/// Head of the bird; the bill points down to the end of the sack.
fn bird_head() -> Local {
    let k = hunt();
    Local::new(k.p(0.0, 3.6, 27.3), k.r * rot(10.0, 0.0, 0.0), 1.0)
}

/// Head of the goblin, turned a little to the viewer.
fn goblin_head() -> Local {
    let k = hunt();
    Local::new(k.p(0.0, -6.3, 10.9), k.r * rot(-4.0, 5.0, -24.0), 1.0)
}

fn chick_frame() -> Local {
    Local::new(on(-12.0, -13.0, 0.0), rot(0.0, 0.0, 24.0), 1.0)
}

/// Cloth that hangs in folds round the third axis of l: a shell along the profile (radius, height). `folds`: depth and number.
fn cloth(l: &Local, profile: &[[f64; 2]], thick: f64, folds: (f64, f64)) -> impl Prim + 'static {
    let (l, pts) = (*l, profile.to_vec());
    let end = pts[pts.len() - 1][1];
    let wide = pts.iter().map(|p| p[0]).fold(0.0, f64::max) + folds.0 + thick;
    let reach = V3::splat((wide * wide + 0.25 * end * end).sqrt() + thick) * l.s;
    let mid = l.p(0.0, 0.0, 0.5 * end);
    let f = move |p: V3| {
        let q = l.local(p);
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        // no folds on the axis, where they would meet in a point
        let r = r - folds.0 * (folds.1 * a + 0.5 * (0.6 * q[2]).sin()).cos() * (r / wide).min(1.0);
        let near = pts.windows(2).map(|w| {
            let (d, e) = ([w[1][0] - w[0][0], w[1][1] - w[0][1]], [r - w[0][0], q[2] - w[0][1]]);
            let t = ((d[0] * e[0] + d[1] * e[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0.0, 1.0);
            (e[0] - t * d[0]).hypot(e[1] - t * d[1])
        });
        0.9 * (near.fold(f64::INFINITY, f64::min) - 0.5 * thick) * l.s
    };
    Func(f, mid - reach, mid + reach)
}

/// Rope sewn into the mouth of a sack, on the same folds.
fn hem(l: &Local, radius: f64, r: f64, folds: (f64, f64)) -> impl Prim + 'static {
    let ring: Vec<V3> = linspace(0.0, TAU, 49)
        .map(|a| {
            let q = radius + folds.0 * (folds.1 * a).cos();
            l.p(q * a.cos(), q * a.sin(), 0.0)
        })
        .collect();
    curve(&ring, &[r])
}

/// Frame of the bird's sack: its third axis runs from the mouth up to the bill.
fn large_sack() -> Local {
    let k = hunt();
    Local::new(k.at(MOUTH), k.r * basis((END - MOUTH).unit(), v(0.0, 1.0, 0.0)), 1.0)
}

fn small_sack() -> Local {
    let k = hunt();
    Local::new(k.at(SMALL_MOUTH), k.r * basis(-SMALL_OUT.unit(), v(0.0, 0.0, 1.0)), 1.0)
}

/// Square patch with stitches on the skin of a sack: a point on it and the way out.
fn patch(o: &mut Vec<Op>, cfg: &Cfg, c: V3, out: V3) {
    let m = basis(out, UP);
    let l = Local::new(c, m, 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.0], [1.25, 1.05, cfg.pick(0.42, 0.5)], 0.15), 0.05));
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            for t in [-0.6, 0.0, 0.6] {
                o.push(add(l.cone([1.0 * s, t, 0.35], [1.6 * s, t, 0.1], 0.15, 0.15), 0.02));
                o.push(add(l.cone([t, 0.85 * s, 0.35], [t, 1.4 * s, 0.1], 0.15, 0.15), 0.02));
            }
        }
    }
}

/// Bare foot of a bird with three toes in front and one behind. f: the way it points.
fn bird_foot(o: &mut Vec<Op>, cfg: &Cfg, c: V3, f: V3, s: f64) {
    let side = UP.cross(f).unit();
    let (r, tip) = (cfg.r_haft(0.62 * s), cfg.pick(0.24, 0.45));
    for (a, len) in [(-34.0f64, 3.0), (0.0, 3.5), (34.0, 3.0), (180.0, 1.8)] {
        let (n, m) = a.to_radians().sin_cos();
        let d = f * m + side * n;
        let end = c + d * (len * s);
        o.push(add(curve(&[c + UP * (0.2 * s), c + d * (0.5 * len * s) + UP * (0.3 * s), end], &[1.15 * r, r, 0.9 * r]), 0.15));
        o.push(add(Cone(end, end + d * (1.0 * s) - UP * 0.35, 0.8 * r, tip), 0.05));
    }
}

fn bird(o: &mut Vec<Op>, cfg: &Cfg) {
    let k = hunt();
    let [c, r, breast] = BODY;
    let body = (k.at(c), r, k.r * basis(breast.unit(), UP));
    o.push(add(Ellipsoid(body.0, body.1, body.2), 0.1));
    o.push(add(k.ell([0.0, 6.2, 14.6], [3.9, 3.4, 3.9]), 1.0));
    // the feathers lie toward the tail; none under the wings or where the neck begins
    let keep = move |p: V3| {
        let q = k.local(p);
        q[1] > 5.2 && !(q[1] < 8.6 && q[2] > 16.2)
    };
    o.extend(shingles(cfg, body, (0.95, 1.3), SEED, keep));
    // neck with a hackle of narrow feathers
    let neck = [v(0.0, 5.8, 15.6), v(0.0, 3.9, 19.2), v(0.0, 4.7, 23.2), v(0.0, 3.9, 26.6)].map(|q| k.at(q));
    let radii = [3.5, 2.5, 1.9, 1.75];
    o.push(add(curve(&neck, &radii), 0.8));
    let line = spline(&neck, 6);
    let last = (line.len() - 1) as f64;
    for (i, w) in line.windows(2).enumerate().skip(1).step_by(cfg.choose(2, 3)) {
        let along = (w[0] - w[1]).unit(); // down the neck
        let t = i as f64 / last;
        let rad = crate::geom::interp(t, &[0.0, 0.33, 0.67, 1.0], &radii);
        let m = basis(along, k.dir(0.0, 1.0, 0.0));
        let n = ((TAU * rad / cfg.pick(1.35, 2.0)) as usize).max(5);
        for j in 0..n {
            let (s, e) = (TAU * (j as f64 + 0.5 * ((i / 2) % 2) as f64) / n as f64).sin_cos();
            let out = m.0[0] * s + m.0[1] * e;
            let d = (along + out * 0.2).unit();
            let up = out.perp(d).unit();
            o.push(add(Ellipsoid(w[0] + out * (0.97 * rad) + d * 0.3, v(cfg.pick(0.62, 0.9), cfg.pick(0.3, 0.42), 1.35), M3([up.cross(d), up, d])), 0.05));
        }
    }
    for s in [-1.0, 1.0] {
        // thigh in feathers, bare shank
        let (hip, knee, foot) = (k.p(2.5 * s, 9.4, 10.0), k.p(2.9 * s, 10.6, 5.6), k.p(3.0 * s, 8.8, 0.9));
        o.push(add(Cone(hip, knee, 2.4, 1.25), 0.6));
        o.push(add(Cone(knee, foot, 0.95, 0.85), 0.2));
        if !cfg.fdm {
            for t in linspace(0.25, 0.85, 5) {
                let q = knee.lerp(foot, t) + k.dir(0.0, -1.0, 0.0) * 0.55;
                o.push(add(Ellipsoid(q, v(0.62, 0.45, 0.4), k.r), 0.04)); // scutes
            }
        }
        bird_foot(o, cfg, foot, k.dir(0.12 * s, -1.0, 0.0), 1.0);
        wing(o, cfg, s);
    }
    // tail of a hen: two rows of broad feathers set upright
    let back = k.dir(0.0, 0.85, -0.5);
    let thick = cfg.pick(0.75, 1.0);
    for (row, n) in [(0.0, 7), (1.0, 5)] {
        for x in linspace(-1.0, 1.0, n) {
            let x = x * (1.0 - 0.18 * row);
            let root = k.p(1.7 * x, 14.6 - 0.8 * row, 14.6 + 0.4 * row);
            let tip = k.p(5.0 * x, 20.0 - 1.4 * row, 23.4 - 2.8 * x * x - 2.4 * row);
            let side = back.cross((tip - root).unit());
            let m = root.lerp(tip, 0.72);
            o.push(add(FlatCone::new(root, m, 0.95, 1.25, thick, side), 0.08));
            o.push(add(FlatCone::new(m, tip, 1.25, 0.65, thick, side), 0.03));
        }
    }
}

/// Wing used as an arm: the last three feathers are hooked over the hem of the sack.
fn wing(o: &mut Vec<Op>, cfg: &Cfg, s: f64) {
    let k = hunt();
    let at = |p: V3| k.p(s * p[0], p[1], p[2]);
    let [root, elbow, wrist] = ARM;
    o.push(add(curve(&[at(root), at(elbow), at(wrist)], &[2.0, 1.45, 1.05]), 0.6));
    let out = k.dir(s, 0.0, 0.25);
    let thick = cfg.pick(0.72, 1.0);
    // long feathers and coverts, hanging back and down from the arm
    let n = 8;
    for (layer, reach) in [(0.0, 1.0), (1.0, 0.52)] {
        for t in linspace(0.0, 1.0, n) {
            let base = if t < 0.5 { root.lerp(elbow, 0.3 + 1.4 * t) } else { elbow.lerp(wrist, 2.0 * t - 1.0) };
            let tip = base + v(0.7 - 0.6 * t, 5.4 - 1.2 * t, -5.0 + 0.6 * t) * reach;
            let lift = out * (0.42 * layer + 0.25);
            let (a, b) = (at(base) + lift, at(tip) + lift);
            let side = out.cross((b - a).unit());
            let m = a.lerp(b, 0.68);
            o.push(add(FlatCone::new(a, m, 0.85, 1.15, thick, side), 0.06));
            o.push(add(FlatCone::new(m, b, 1.15, 0.5, thick, side), 0.03));
        }
    }
    // fingers over the hem
    let sack = large_sack();
    let r = cfg.pick(0.52, 0.62);
    for a in [-24.0f64, 2.0, 28.0] {
        let (n, c) = a.to_radians().sin_cos();
        // point of the hem, and the way out of the sack there
        let d = k.dir(s * c, -n, 0.0);
        let q = sack.c + d * LARGE[0][0];
        o.push(add(curve(&[at(wrist), q + d * 1.3 + UP * 0.9, q + d * 0.2 + UP * 0.85, q - d * 0.75 - UP * 0.1], &[0.95, 0.8, r, cfg.pick(0.36, 0.5)]), 0.12));
    }
}

/// Head, antlers, and the sack that hangs from the bill.
fn bird_face(o: &mut Vec<Op>, cfg: &Cfg) {
    let (k, h, sack) = (hunt(), bird_head(), large_sack());
    // sack first: nothing below cuts it
    let thick = cfg.pick(0.8, 1.1);
    let folds = (0.32, 9.0);
    o.push(add(cloth(&sack, &LARGE, thick, folds), 0.05));
    o.push(add(hem(&sack, LARGE[0][0], cfg.pick(0.55, 0.65), folds), 0.08));
    let side = k.dir(-1.0, -0.35, 0.12);
    patch(o, cfg, sack.p(0.0, 0.0, 3.4) + side * 4.95, side);
    // corner of the sack above the bill, spread like a flower
    let end = k.at(END);
    for i in 0..cfg.choose(7, 5) {
        let a = TAU * f64::from(i) / cfg.choose(7.0, 5.0);
        let d = k.dir(0.55 * a.sin(), 0.55 * a.cos() - 0.25, 1.0);
        o.push(add(Cone(end - UP * 0.6, end + d * 2.7, 0.7, cfg.pick(0.42, 0.52)), 0.25));
    }

    o.push(add(h.ell([0.0, 0.0, 0.0], [1.95, 2.4, 1.95]), 0.4));
    // bill: two long halves that pinch the cloth
    o.push(add(h.vine(&[[0.0, -1.2, 0.35], [0.0, -4.0, 0.65], [0.0, -7.4, 0.5], [0.0, -11.0, -0.25]], &[1.3, 0.92, 0.72, cfg.pick(0.4, 0.5)]), 0.15));
    o.push(add(h.vine(&[[0.0, -1.2, -0.75], [0.0, -4.0, -0.7], [0.0, -7.4, -0.65], [0.0, -10.2, -0.95]], &[0.95, 0.7, 0.58, cfg.pick(0.36, 0.5)]), 0.1));
    let cut = cfg.pick(0.14, 0.2);
    for s in [-1.0, 1.0] {
        // gap of the bill, drawn up into a smirk behind it
        o.push(sub(h.vine(&[[0.72 * s, -6.6, -0.15], [0.95 * s, -4.0, -0.12], [1.15 * s, -2.2, -0.25], [1.75 * s, -1.2, 0.35]], &[cut, cut, 1.2 * cut, cut]), 0.03));
        o.push(sub(h.ell([0.62 * s, -3.3, 1.1], [cfg.pick(0.2, 0.26), 0.5, 0.2]), 0.03)); // nostril
        // eye on the goblin, under a heavy lid and a brow
        let q = [1.35 * s, -0.95, 0.75];
        o.extend(eye(cfg, &h, q, 0.88, [0.75 * s, -0.75, -0.3], [0.42, 0.46]));
        o.push(add(h.ell_r([1.4 * s, -0.95, 1.2], [0.92, 0.98, 0.55], rot(16.0, 0.0, 0.0)), 0.04));
        // wattles
        o.push(add(h.ell([0.55 * s, -1.6, -2.1], [cfg.pick(0.45, 0.55), 0.75, 1.35]), 0.12));
    }
    antlers(o, cfg, &h);
}

fn antlers(o: &mut Vec<Op>, cfg: &Cfg, h: &Local) {
    let tip = cfg.pick(0.3, 0.5);
    for s in [-1.0, 1.0] {
        let p = |q: [f64; 3]| [s * q[0], q[1], q[2]];
        o.push(add(h.ell(p([0.95, 0.35, 1.7]), [0.95, 0.95, 0.45]), 0.1)); // burr
        o.push(add(h.vine(&BEAM.map(p), &[0.85, 0.75, 0.66, tip]), 0.15));
        let tines = [
            ([1.4, 0.95, 2.3], [1.9, -0.9, 3.2], [2.1, -2.3, 4.9]),
            ([3.0, 2.6, 4.8], [3.3, 1.0, 6.0], [3.4, -0.3, 8.0]),
            ([3.5, 2.95, 5.6], [5.0, 4.2, 6.6], [5.5, 5.3, 8.4]),
        ];
        for (a, b, c) in tines {
            o.push(add(h.vine(&[p(a), p(b), p(c)], &[0.66, 0.56, tip]), 0.15));
        }
    }
}

/// The hunter on its knees.
fn goblin(o: &mut Vec<Op>, cfg: &Cfg) {
    let (k, h) = (hunt(), goblin_head());
    let sack = small_sack();
    let folds = (0.22, 8.0);
    o.push(add(cloth(&sack, &SMALL, cfg.pick(0.75, 1.0), folds), 0.05));
    o.push(add(hem(&sack, SMALL[0][0], cfg.pick(0.5, 0.6), folds), 0.08));

    // breeches and bare shins, soles up
    let hips = k.ell([0.0, -1.4, 4.3], [2.3, 2.0, 1.8]);
    o.push(add(hips, 0.2));
    for s in [-1.0, 1.0] {
        let (hip, knee, heel) = (k.p(1.2 * s, -1.8, 4.0), k.p(2.1 * s, -5.6, 1.6), k.p(1.8 * s, 0.6, 1.1));
        o.push(add(Cone(hip, knee, 1.55, 1.3), 0.4));
        o.push(add(Cone(knee, heel, 1.15, 0.75), 0.25));
        o.push(add(Sphere(heel, 0.85), 0.2));
        let ball = k.p(1.9 * s, 2.1, 0.75);
        o.push(add(Cone(heel, ball, 0.75, 0.85), 0.2));
        for x in cfg.choose(vec![-0.6, 0.0, 0.6], vec![-0.45, 0.45]) {
            let a = ball + k.dir(1.0, 0.0, 0.0) * x;
            o.push(add(Cone(a, a + k.r * v(0.3 * x, 1.3, -0.1), cfg.pick(0.38, 0.5), cfg.pick(0.24, 0.42)), 0.08));
        }
        // patch on the knee
        o.push(add(Ellipsoid(knee + k.dir(0.3 * s, -0.9, 0.3) * 0.9, v(0.9, 0.55, 0.9), k.r), 0.05));
    }
    // jerkin: belly, chest, hem below the belt
    o.push(add(k.ell([0.0, -2.6, 6.1], [2.3, 2.0, 1.9]), 0.6));
    o.push(add(k.ell_r([0.0, -4.0, 8.1], [2.6, 1.9, 1.9], rot(25.0, 0.0, 0.0)), 0.6));
    let up = k.dir(0.0, -0.45, 1.0);
    let waist = k.p(0.0, -2.05, 5.0);
    let m = basis(up, k.dir(0.0, -1.0, 0.0));
    let n = cfg.choose(12, 8);
    for i in 0..n {
        // tabs of the hem
        let (s, c) = (TAU * f64::from(i) / f64::from(n)).sin_cos();
        let out = m.0[0] * s + m.0[1] * c;
        let (a, b) = (waist + out * 2.0, waist + out * 2.7 - up * 1.5);
        o.push(add(FlatCone::new(a, b, 0.75, 0.65, cfg.pick(0.7, 0.95), up.cross(out).unit()), 0.08));
    }
    let belt: Vec<V3> = linspace(0.0, TAU, 25).map(|a| waist + up * 0.2 + (m.0[0] * a.sin() + m.0[1] * a.cos()) * 2.15).collect();
    o.push(add(curve(&belt, &[cfg.pick(0.42, 0.52)]), 0.05));
    // seam down the back
    if !cfg.fdm {
        o.push(sub(k.vine(&[[0.0, -2.2, 10.0], [0.0, -1.0, 8.2], [0.0, -0.5, 6.4]], &[0.14]), 0.03));
    }
    // neck, collar and head
    let nape = k.p(0.0, -4.9, 9.3);
    o.push(add(Cone(nape, h.p(0.0, 0.5, -0.8), 1.25, 1.1), 0.3));
    let collar = basis(k.dir(0.0, -0.5, 1.0), k.dir(0.0, -1.0, 0.0));
    let ring: Vec<V3> = linspace(0.0, TAU, 21).map(|a| nape + (collar.0[0] * a.sin() + collar.0[1] * a.cos()) * 1.45).collect();
    o.push(add(curve(&ring, &[cfg.pick(0.45, 0.55)]), 0.1));
    // hands on the hem of its sack, at both sides near the top
    for s in [-1.0, 1.0] {
        let a = 40.0f64.to_radians();
        let across = k.dir(1.0, 0.0, 0.0);
        let top = across.cross(k.r * SMALL_OUT.unit()).unit();
        let top = if top[2] < 0.0 { -top } else { top };
        let out = across * (s * a.cos()) + top * a.sin();
        let along = top * a.cos() - across * (s * a.sin());
        let rh = cfg.pick(0.55, 0.65);
        let c = k.at(SMALL_MOUTH) + out * SMALL[0][0];
        o.extend(grip_hand_ops(cfg, c, along, out, rh, 1.0, 200.0));
        let wrist = c + out * (rh + 0.6) + k.dir(0.0, 1.0, 0.1) * 0.7;
        let (shoulder, elbow) = (k.p(2.4 * s, -4.4, 8.7), k.p(4.3 * s, -8.8, 6.0));
        o.push(add(Cone(shoulder, elbow, 1.2, 0.85), 0.3));
        o.push(add(Cone(elbow, wrist, 0.85, 0.62), 0.2));
        // rolled sleeve
        let d = (elbow - shoulder).unit();
        let q = shoulder.lerp(elbow, 0.72);
        o.push(add(Cone(q, q + d * 0.5, 1.3, 1.3), 0.08));
    }
    o.extend(head(cfg, &h, Mood::Grin, [3.6, 1.5, 1.3]));
}

/// The chick with a sack over its head: bill and antler buds have come through, two holes for the eyes.
fn chick(o: &mut Vec<Op>, cfg: &Cfg) {
    let q = chick_frame();
    let body = (q.p(0.0, 0.7, 4.0), v(2.4, 2.3, 2.8), q.r * basis(v(0.0, -0.9, 0.4).unit(), UP));
    o.push(add(Ellipsoid(body.0, body.1, body.2), 0.1));
    o.extend(shingles(cfg, body, (0.62, 0.85), SEED + 1, move |p| q.local(p)[2] < 5.4 && q.local(p)[2] > 2.0));
    for (x, z) in [(-0.7, 6.2), (0.0, 6.9), (0.7, 6.2)] {
        o.push(add(q.cone([0.5 * x, 2.6, 4.6], [1.3 * x, 4.3, z], 0.65, cfg.pick(0.36, 0.5)), 0.1));
    }
    for s in [-1.0, 1.0] {
        let foot = q.p(1.25 * s, 0.5, 0.75);
        o.push(add(Cone(q.p(1.1 * s, 0.7, 2.6), foot, cfg.pick(0.6, 0.7), cfg.pick(0.52, 0.6)), 0.15));
        bird_foot(o, cfg, foot, q.dir(0.15 * s, -1.0, 0.0), 0.55);
        // stubs of wings, held out for balance
        let (a, b) = (q.p(1.9 * s, 0.3, 4.6), q.p(4.1 * s, 0.9, 5.4));
        o.push(add(Ellipsoid(a.lerp(b, 0.5), v(cfg.pick(0.45, 0.55), 0.95, 1.6), basis(b - a, q.dir(0.0, 1.0, 0.0))), 0.12));
    }
    // sack over the head, its hem flared on the shoulders
    let l = Local::new(q.p(0.0, -0.8, 5.0), q.r * rot(5.0, 4.0, 0.0), 1.0);
    let profile = [[2.75, 0.0], [2.3, 1.1], [2.15, 2.6], [1.95, 4.0], [1.2, 5.0], [0.0, 5.4]];
    let folds = (0.2, 7.0);
    o.push(add(l.ell([0.0, 0.0, 2.6], [1.95, 1.95, 2.6]), 0.1));
    o.push(add(cloth(&l, &profile, cfg.pick(0.7, 1.0), folds), 0.05));
    o.push(add(hem(&l, profile[0][0], cfg.pick(0.42, 0.52), folds), 0.06));
    for s in [-1.0, 1.0] {
        // eye in its hole
        o.push(sub(l.sphere([0.92 * s, -2.05, 3.5], 0.78), 0.05));
        o.extend(eye(cfg, &l, [0.88 * s, -1.6, 3.5], 0.68, [0.15 * s, -1.0, 0.15], [0.42, 0.46]));
        let r = cfg.pick(0.42, 0.52);
        o.push(add(l.cone([0.8 * s, 0.2, 4.6], [1.45 * s, 0.3, 6.6], r + 0.1, r), 0.1));
        o.push(add(l.cone([1.2 * s, 0.25, 5.8], [2.2 * s, 0.1, 6.5], r, 0.9 * r), 0.1));
    }
    o.push(add(l.vine(&[[0.0, -1.6, 2.3], [0.0, -3.4, 2.4], [0.0, -5.0, 1.9]], &[0.85, 0.6, cfg.pick(0.32, 0.48)]), 0.06));
    o.push(add(l.vine(&[[0.0, -1.6, 1.6], [0.0, -3.2, 1.5], [0.0, -4.2, 1.2]], &[0.6, 0.48, cfg.pick(0.3, 0.46)]), 0.06));
}

/// Lantern with a candle, open between its four posts.
fn lantern(o: &mut Vec<Op>, cfg: &Cfg) {
    let k = hunt();
    let l = Local::new(k.p(-8.8, -13.6, 0.4), rot(0.0, 0.0, 20.0), 1.0);
    o.push(add(l.disc([0.0, 0.0, -0.3], [0.0, 0.0, 0.8], 2.2, 2.1, 0.12), 0.05));
    let r = cfg.pick(0.32, 0.5);
    for a in [45.0f64, 135.0, 225.0, 315.0] {
        let (s, c) = a.to_radians().sin_cos();
        o.push(add(l.cone([1.75 * c, 1.75 * s, 0.6], [1.75 * c, 1.75 * s, 5.2], r, r), 0.05));
    }
    o.push(add(l.disc([0.0, 0.0, 0.5], [0.0, 0.0, 2.4], 0.75, 0.68, 0.1), 0.05));
    o.push(lick(cfg, l.p(0.0, 0.0, 2.2), UP, 2.0, 0.55));
    o.push(add(l.disc([0.0, 0.0, 5.0], [0.0, 0.0, 5.5], 2.25, 2.2, 0.1), 0.05));
    o.push(add(l.disc([0.0, 0.0, 5.4], [0.0, 0.0, 6.9], 1.95, 0.7, 0.1), 0.05));
    let handle: Vec<[f64; 3]> = linspace(0.0, 180.0, 9)
        .map(|a| {
            let (s, c) = a.to_radians().sin_cos();
            [1.15 * c, 0.0, 6.6 + 2.1 * s]
        })
        .collect();
    o.push(add(l.tube(&handle, &[cfg.pick(0.32, 0.5)]), 0.08));
}

/// Leaf of a vine with five lobes, c at its middle, `out` the way its face looks.
fn leaf(o: &mut Vec<Op>, cfg: &Cfg, c: V3, out: V3, s: f64) {
    let l = Local::new(c, basis(out, UP), s);
    let t = cfg.pick(0.36, 0.5) / s;
    for (a, len) in [(-125.0f64, 0.95), (-62.0, 1.25), (0.0, 1.5), (62.0, 1.25), (125.0, 0.95)] {
        let turn = rot(0.0, 0.0, a);
        // the middle lobe hangs down
        let d = turn * v(0.0, 1.0, 0.0);
        o.push(add(l.ell_r((d * (0.5 * len)).0, [0.62, 0.8 * len, t], turn), 0.08));
    }
}

/// Two posts with old vines, tied to a cane between them, and their grapes.
fn vines(o: &mut Vec<Op>, cfg: &Cfg) {
    let [a, b] = POSTS.map(|[x, y]| on(x, y, 0.0));
    let along = (b - a).unit();
    let front = along.cross(UP).unit(); // toward the viewer
    let front = if front[1] > 0.0 { -front } else { front };
    for (i, p) in [a, b].into_iter().enumerate() {
        let top = 17.5 - 1.5 * i as f64;
        o.push(add(Cone(p, p + UP * top, 0.85, 0.7), 0.1));
        // gnarled stem
        let q = |u: f64, w: f64, z: f64| p + along * (if i == 0 { u } else { -u }) + front * w + UP * z;
        o.push(add(curve(&[q(1.9, 0.4, -0.3), q(1.1, 1.1, 2.6), q(1.5, 0.5, 5.4), q(0.5, 0.9, 8.4), q(1.2, 0.3, 11.2)], &[1.6, 1.2, 1.3, 1.0, 0.85]), 0.3));
        o.push(add(Sphere(q(1.3, 0.8, 5.0), 1.35), 0.4));
        o.push(add(Cone(q(0.2, 0.0, 8.6), q(0.2, 0.0, 9.2), 1.35, 1.35), 0.1)); // tie
        leaf(o, cfg, q(0.2, 0.9, top - 1.6), front + UP * 0.35, 1.25);
        leaf(o, cfg, q(0.1, 0.9, top - 4.4), front + UP * 0.2 + along * 0.2, 1.1);
    }
    let cane = |t: f64| a.lerp(b, t) + UP * (11.4 + 0.9 * (3.0 * t * std::f64::consts::PI).sin() - 0.5 * t);
    let line: Vec<V3> = linspace(0.0, 1.0, 9).map(cane).collect();
    o.push(add(curve(&line, &[0.75]), 0.2));
    o.push(add(Cone(a + UP * 6.6, b + UP * 6.6, cfg.pick(0.38, 0.5), cfg.pick(0.38, 0.5)), 0.05)); // wire
    for (t, z, s) in [(0.25, 0.9, 1.25), (0.42, -0.2, 1.1), (0.6, 1.0, 1.3), (0.8, 0.2, 1.15)] {
        leaf(o, cfg, cane(t) + front * 0.8 + UP * z, front + UP * 0.35 + along * (t - 0.5), s);
    }
    // grapes: rings that narrow downward round a core
    let r = cfg.pick(0.68, 0.85);
    for (t, n) in [(0.32, 4), (0.52, 5), (0.7, 4)] {
        let c = cane(t) + front * 0.7 - UP * 0.6;
        let deep = 1.05 * f64::from(n);
        o.push(add(Cone(c, c - UP * deep, 0.95, 0.5), 0.1));
        for i in 0..n {
            let wide = 1.25 * (1.0 - f64::from(i) / (f64::from(n) + 0.6));
            let m = if i + 1 == n { 3 } else { 6 };
            for j in 0..m {
                let (s, e) = (TAU * (f64::from(j) + 0.5 * f64::from(i % 2)) / f64::from(m)).sin_cos();
                o.push(add(Sphere(c + v(wide * e, wide * s, -0.5 - 1.05 * f64::from(i)), r), 0.03));
            }
        }
    }
}

/// What those who went home have left: an empty bottle, its cork, stones, grass, a fallen leaf.
fn litter(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = Local::new(on(-1.4, -20.0, 1.55), rot(0.0, 0.0, 12.0), 1.0);
    o.push(add(l.disc([-3.4, 0.0, 0.0], [0.9, 0.0, 0.0], 1.35, 1.35, 0.25), 0.05));
    o.push(add(l.cone([0.6, 0.0, 0.0], [2.2, 0.0, 0.0], 1.25, 0.62), 0.2));
    o.push(add(l.disc([1.6, 0.0, 0.0], [4.1, 0.0, 0.0], 0.62, 0.58, 0.08), 0.1));
    o.push(add(l.disc([3.4, 0.0, 0.0], [4.0, 0.0, 0.0], 0.8, 0.8, 0.1), 0.05));
    o.push(sub(l.cone([3.9, 0.0, 0.0], [4.6, 0.0, 0.0], 0.3, 0.36), 0.03));
    // label
    o.push(add(l.disc([-2.6, 0.0, 0.0], [-0.3, 0.0, 0.0], 1.5, 1.5, 0.1), 0.03));
    // earth under it, so that it does not lie on a line
    o.push(add(l.ell([-1.0, 0.0, -1.3], [3.6, 1.3, 0.6]), 0.3));
    let mut g = Rng::new(SEED + 2);
    for (x, y, s) in [(-18.8, -9.0, 1.6), (-20.6, -5.8, 1.0), (19.6, 3.0, 1.4), (-3.4, 20.2, 1.3), (15.6, -14.4, 1.2)] {
        o.push(add(boulder(on(x, y, 0.4), v(s, 0.9 * s, 0.8 * s), &mut g, 14), 0.1));
    }
    for (i, (x, y, z)) in [(-17.6, -6.2, 2.8), (20.2, 5.4, 2.8), (9.6, 18.0, 2.6), (13.0, -17.4, 2.4), (-0.6, 15.2, 2.6), (-16.0, 13.6, 2.6), (-21.0, 3.0, 2.4)].into_iter().enumerate() {
        o.extend(blades(cfg, on(x, y, 0.2), z, 6, SEED + 10 + i as u64));
    }
    leaf(o, cfg, on(-14.4, -5.0, 0.75), v(0.15, -0.1, 1.0), 1.2);
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, soil(cfg, SEED))];
    vines(&mut o, cfg);
    litter(&mut o, cfg);
    lantern(&mut o, cfg);
    chick(&mut o, cfg);
    goblin(&mut o, cfg);
    bird(&mut o, cfg);
    bird_face(&mut o, cfg);
    o
}

/// Height of the antlers over the base top.
fn antler_top() -> f64 {
    let [x, y, z] = BEAM[BEAM.len() - 1];
    bird_head().p(x, y, z)[2] + 0.3 - H
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, WIDE, 0.12, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", antler_top())])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn both() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { fdm, ..Cfg::default() })
    }

    type Boxed = Vec<(Op, V3, V3)>;

    fn boxed(o: Vec<Op>) -> Boxed {
        o.into_iter().map(|a| { let (lo, hi) = a.prim.bbox(); (a, lo, hi) }).collect()
    }

    fn made(cfg: &Cfg, makers: &[fn(&mut Vec<Op>, &Cfg)]) -> Boxed {
        let mut o = Vec::new();
        makers.iter().for_each(|m| m(&mut o, cfg));
        boxed(o)
    }

    /// Distance to the parts, added and cut in order without the blends. Far from the box of a part, the distance to the box will do.
    fn distance(o: &[(Op, V3, V3)], p: V3) -> f64 {
        o.iter().fold(1e3, |d: f64, (a, lo, hi)| {
            let far = (*lo - p).max(p - *hi).max(V3::splat(0.0)).len();
            let near = if far > 1.5 { far } else { a.prim.at(p) };
            if a.cut { d.max(-near) } else { d.min(near) }
        })
    }

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(WIDE, parts);
    }

    #[test]
    fn what_tells_the_story_is_in_view() {
        // seen from the front and a little above
        let view = v(0.0, -0.94, 0.34).unit();
        let (k, h, g, c) = (hunt(), bird_head(), goblin_head(), chick_frame());
        let points = [
            ("bird's right eye", h.p(-2.4, -1.75, 0.45)),
            ("bill", h.p(-1.1, -4.0, 0.8)),
            ("tip of the right antler", h.p(-4.6, 2.0, 9.3) - UP * 0.2 + view),
            ("right wing at the hem", k.p(-7.5, -6.3, 16.6)),
            ("patch on the large sack", k.p(-5.6, -8.0, 19.0)),
            ("goblin's right eye", g.p(-0.95, -2.65, 0.5)),
            ("goblin's left eye", g.p(0.95, -2.65, 0.5)),
            ("goblin's teeth", g.p(-0.4, -2.75, -1.6)),
            ("mouth of the small sack", k.p(0.0, -16.6, 3.6)),
            ("goblin's right knee", k.p(-3.4, -6.4, 2.6)),
            ("right foot of the bird", k.p(-3.4, 6.0, 2.0)),
            ("candle", k.p(-8.8, -13.6, 3.2) + view * 0.9),
            ("chick's right eye", c.p(-1.0, -3.3, 8.6)),
            ("chick's left eye", c.p(1.0, -3.3, 8.6)),
            ("chick's bill", c.p(-0.7, -5.2, 7.8)),
            ("bottle", on(-2.4, -21.6, 2.4)),
        ];
        let mut covered = Vec::new();
        for cfg in both() {
            let o = boxed(parts(&cfg));
            for (name, q) in &points {
                if let Some((t, d)) = linspace(0.0, 45.0, 260).map(|t| (t, distance(&o, *q + view * t))).find(|(_, d)| *d <= 0.0) {
                    covered.push(format!("fdm {}: {name}, {t:.1} mm before it ({d:.2})", cfg.fdm));
                }
            }
        }
        assert!(covered.is_empty(), "covered: {covered:#?}");
    }

    /// The goblin has noticed nothing yet: nobody touches anybody.
    #[test]
    fn everyone_is_apart() {
        let groups: [(&str, &[fn(&mut Vec<Op>, &Cfg)]); 5] =
            [("goblin", &[goblin]), ("bird", &[bird, bird_face]), ("chick", &[chick]), ("lantern", &[lantern]), ("vines", &[vines])];
        let mut close = Vec::new();
        for cfg in both() {
            let made: Vec<_> = groups.iter().map(|(n, m)| (n, made(&cfg, m))).collect();
            // round each group; where fewer than two of these boxes meet, nothing can touch
            let boxes: Vec<_> = made.iter().map(|(_, o)| o.iter().filter(|a| !a.0.cut).map(|a| (a.1, a.2)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap()).collect();
            let mut least = vec![vec![(f64::INFINITY, V3::default()); 5]; 5];
            for x in linspace(-24.0, 24.0, 73) {
                for y in linspace(-24.0, 24.0, 73) {
                    // toes may touch in the soil
                    for z in linspace(1.2, 38.0, 57) {
                        let p = on(x, y, z);
                        if boxes.iter().filter(|(lo, hi)| (*lo - p).max(p - *hi).max(V3::splat(0.0)).len() < 1.0).count() < 2 {
                            continue;
                        }
                        let d: Vec<f64> = made.iter().map(|(_, o)| distance(o, p).max(0.0)).collect();
                        for i in 0..5 {
                            for j in 0..i {
                                if d[i] + d[j] < least[i][j].0 {
                                    least[i][j] = (d[i] + d[j], hunt().local(p));
                                }
                            }
                        }
                    }
                }
            }
            for i in 0..5 {
                for j in 0..i {
                    if least[i][j].0 < 0.7 {
                        close.push(format!("fdm {}: {} and {}, {:.2} mm at {:.1?}", cfg.fdm, made[i].0, made[j].0, least[i][j].0, least[i][j].1));
                    }
                }
            }
        }
        assert!(close.is_empty(), "{close:#?}");
    }

    #[test]
    fn height_and_outline() {
        let mut wrong = Vec::new();
        for cfg in both() {
            let o = boxed(parts(&cfg));
            let top = antler_top();
            // the height in the Python file
            if (top - 37.4).abs() > 0.3 {
                wrong.push(format!("fdm {}: the antlers end at {top:.2}", cfg.fdm));
            }
            for x in linspace(-24.0, 24.0, 97) {
                for y in linspace(-24.0, 24.0, 97) {
                    if distance(&o, on(x, y, top + 0.3)) < 0.0 {
                        wrong.push(format!("fdm {}: higher than the antlers at {x:.1}, {y:.1}", cfg.fdm));
                    }
                }
            }
            for a in linspace(0.0, 360.0, 361) {
                let (s, c) = a.to_radians().sin_cos();
                for z in linspace(1.3, 37.0, 100) {
                    if distance(&o, on(24.6 * c, 24.6 * s, z)) < 0.0 {
                        wrong.push(format!("fdm {}: over the rim at {a:.0} degrees, {z:.1}", cfg.fdm));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{:#?}", &wrong[..wrong.len().min(20)]);
    }
}
