//! Spirit Healer (#1824), human, Medium NPC, 25 mm base: an old woman shakes a fever out of the air. It hangs in the smoke of
//! the bowl with a sulky face, and gets the leaf bundle. The monkey on the gourd post has a rattle too.
use crate::geom::{linspace, rot, v, UP, V3};
use crate::kits::arctic::{woman, Eyes};
use crate::kits::city::talking;
use crate::kits::folk::*;
use crate::kits::temple_folk::*;
use crate::noise::Noise2;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// Height of the packed earth over the base top.
const EARTH: f64 = 0.4;

// ---------------------------------------------------------------- frames

/// As she stands: -Y ahead of her, x > 0 her left; z counts from the soles.
fn stand() -> Local {
    Local(at(0.6, 2.4, EARTH), rot(0.0, 0.0, -14.0), 1.0)
}
/// Trunk, bent by age.
fn trunk() -> Local {
    let b = stand();
    let m = b.r * rot(15.0, 0.0, 0.0);
    Local(b.p(0.0, 0.0, 7.5) - m * v(0.0, 0.0, 7.5), m, 1.0)
}
/// She stares at the fever.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.9, 18.6), stand().r * rot(12.0, -6.0, -14.0), 0.95)
}
fn shoulder(s: f64) -> V3 {
    trunk().p(2.0 * s, 0.1, 15.0)
}
/// The hand with the rattle and the way the handle points.
fn rattle_at() -> (V3, V3) {
    let b = stand();
    (b.p(4.5, -2.8, 19.6), b.dir(0.35, -0.2, 1.0))
}
/// The hand with the leaves and the way they point.
fn leaves_at() -> (V3, V3) {
    let c = stand().p(-4.2, -4.4, 12.0);
    (c, (fever_at() + v(1.2, 0.5, 1.2) - c).unit())
}
/// Middle of the fever's face.
fn fever_at() -> V3 {
    at(-7.0, -5.6, 7.6)
}
/// Seat of the monkey on the post.
fn perch() -> V3 {
    at(6.0, 5.4, 11.9)
}

// ---------------------------------------------------------------- ground and post

fn earth(cfg: &Cfg) -> Op {
    let (big, small) = (Noise2::new(3.4, 1824), Noise2::new(0.9, 1825));
    let fine = cfg.pick(0.09, 0.0);
    ground(crate::bases::base_dims(DIAM).2, 1.2, move |x, y| (EARTH + 0.22 * big.at(x, y) + fine * small.at(x, y)).max(0.05))
}

/// Gourd hanging from the point a on a cord: a bottle, its belly h below a.
fn gourd(cfg: &Cfg, a: V3, h: f64, r: f64) -> Vec<Op> {
    let c = a - UP * h;
    let mut o = vec![
        add(union![0.45 * r; Sphere(c, r), Sphere(c + UP * (1.25 * r), 0.55 * r)], 0.05),
        add(rod(a, c + UP * (1.5 * r), cfg.r_haft(0.45)), 0.08),
        // carved band
        sub(hoop(c + UP * (0.15 * r), UP, 0.99 * r, cfg.pick(0.12, 0.2)), 0.04),
    ];
    if !cfg.fdm {
        for i in 0..9 {
            let (s, k) = (TAU * i as f64 / 9.0).sin_cos();
            o.push(sub(Sphere(c + v(0.88 * r * s, 0.88 * r * k, -0.42 * r), 0.16), 0.04));
        }
    }
    o
}

/// Post with two branches and gourds.
fn post(cfg: &Cfg) -> Vec<Op> {
    let top = perch();
    let foot = at(6.3, 5.0, 0.2);
    let q = |t: f64| mix(foot, top, t);
    let mut o = vec![
        add(curve(&[foot, q(0.35) + v(0.2, 0.15, 0.0), q(0.7) - v(0.15, 0.0, 0.0), top - UP * 0.4], &[1.15, 0.95, 0.9, 0.95]), 0.15),
        add(Disc(top - UP * 0.9, top, 1.15, 0.2), 0.15),
    ];
    // roots
    for (x, y) in [(1.7, -0.6), (-0.6, -1.8), (-1.6, 0.9), (0.7, 1.7)] {
        o.push(add(Cone(foot + v(0.0, 0.0, 0.9), foot + v(x, y, 0.1), 0.7, 0.4), 0.3));
    }
    if !cfg.fdm {
        // bark
        for i in 0..7 {
            let (s, c) = (TAU * i as f64 / 7.0).sin_cos();
            let p = |t: f64, z: f64| q(t) + v(1.0 * s, 1.0 * c, z);
            o.push(sub(curve(&[p(0.12, 0.0), p(0.3, 0.0), p(0.48, 0.0)], &[0.12]), 0.06));
            o.push(sub(curve(&[p(0.55, 0.0) * 1.0, p(0.7, 0.0), p(0.88, 0.0)], &[0.12]), 0.06));
        }
    }
    let r = cfg.pick(0.55, 0.62);
    let a = [q(0.76), at(7.6, 3.4, 9.9), at(8.6, 1.4, 10.6)];
    let b = [q(0.84), at(4.4, 7.4, 10.8), at(2.4, 8.7, 11.3)];
    for p in [a, b] {
        o.push(add(curve(&p, &[0.75, r, r]), 0.2));
        o.push(add(Sphere(p[2], r + 0.1), 0.05));
    }
    o.extend(gourd(cfg, a[2] - v(0.05, -0.3, 0.0), 3.6, 1.1));
    o.extend(gourd(cfg, a[1] - v(0.0, 0.2, 0.0), 2.9, 0.85));
    o.extend(gourd(cfg, b[2] + v(0.4, -0.2, 0.0), 3.3, 1.0));
    o
}

/// Rattle: handle from 1.4 below c to a gourd of radius r above it, with a tuft of feathers under the gourd.
fn rattle(cfg: &Cfg, c: V3, axis: V3, len: f64, r: f64, plumes: bool) -> Vec<Op> {
    let d = axis.unit();
    let rh = cfg.r_haft(0.42);
    let g = c + d * (len + 0.8 * r);
    let m = crate::geom::basis(d, v(0.0, -1.0, 0.0));
    let mut o = vec![
        add(rod(c - d * 1.4, g, rh), 0.05),
        add(Ellipsoid(g, v(r, r, 1.12 * r), m), 0.06),
        add(Sphere(g + d * (1.12 * r), cfg.pick(0.3, 0.42)), 0.12),
    ];
    if plumes {
        // carved: a band of holes for the sound and two lines
        for h in [-0.35, 0.35] {
            o.push(sub(hoop(g + d * (h * r), d, r * f64::sqrt(1.0 - (h / 1.12).powi(2)), cfg.pick(0.12, 0.2)), 0.04));
        }
        let n = cfg.choose(9, 6);
        for i in 0..n {
            let (s, k) = (TAU * i as f64 / n as f64).sin_cos();
            o.push(sub(Sphere(g + (m.0[0] * s + m.0[1] * k) * r, cfg.pick(0.2, 0.27)), 0.04));
        }
        for (s, k) in [(1.0, 0.2), (-0.9, 0.5), (0.1, -1.0)] {
            let side = m.0[0] * s + m.0[1] * k;
            let a = c + d * (len - 0.15);
            o.push(add(curve(&[a, a + side * 1.0 - d * 0.1, a + side * 1.6 - UP * 1.1], &[0.36, 0.42, cfg.pick(0.27, 0.42)]), 0.06));
        }
        o.push(add(hoop(c + d * (len - 0.1), d, rh, cfg.pick(0.3, 0.38)), 0.05));
    }
    o
}

fn monkey_on_post(cfg: &Cfg) -> Vec<Op> {
    let l = Local(perch(), rot(0.0, 0.0, -36.0), 1.0);
    // like her: one hand up with a rattle, the other one down
    let up = [1.7, -1.3, 4.3];
    let mut o = monkey(cfg, &l, [[-0.75, -1.45, 1.75], up], (-8.0, -6.0));
    o.extend(rattle(cfg, l.p(up[0], up[1], up[2]), l.dir(0.3, -0.2, 1.0), 0.75, 0.85, false));
    o
}

// ---------------------------------------------------------------- the fever

/// Smoking bowl; in the smoke hangs the fever, with a sulky face.
fn fever(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-5.7, -6.3, EARTH - 0.1), rot(0.0, 0.0, 20.0), 1.0);
    let mut o = tripod_bowl(cfg, &l);
    for (x, y) in [(0.55, 0.3), (-0.5, 0.35), (0.05, -0.6)] {
        o.push(add(l.sphere([x, y, 1.95], 0.5), 0.05));
    }
    let f = fever_at();
    let p = [l.p(0.0, 0.0, 1.7), l.p(0.6, 0.3, 3.4), l.p(-0.3, -0.2, 5.0), f - UP * 1.0, f];
    o.extend(smoke(cfg, &p, &[0.6, 0.68, 0.72, 0.85, 1.0]));
    // it looks at her, up from under its brows
    let h = Local(f, rot(0.0, 0.0, 32.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.1], [1.4, 1.15, 1.3]), 0.25));
    // a wisp for hair, two for arms that will not let go
    o.push(add(h.tube(&[[0.0, 0.1, 1.1], [-0.35, 0.2, 1.9], [0.3, 0.3, 2.5], [0.8, 0.2, 2.2]], &[0.7, 0.52, 0.45, cfg.pick(0.3, 0.45)]), 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(h.tube(&[[s * 0.7, 0.0, -1.0], [s * 1.6, -0.35, -1.0], [s * 1.7, -0.7, -0.35]], &[0.5, 0.46, cfg.pick(0.33, 0.45)]), 0.12));
        o.push(sub(h.ell([s * 0.5, -1.1, 0.25], [cfg.pick(0.3, 0.34), 0.35, 0.26]), 0.04));
        o.push(add(h.tube(&[[s * 0.15, -1.12, 0.42], [s * 0.5, -1.12, 0.6], [s * 0.95, -0.85, 0.75]], &[cfg.pick(0.18, 0.27)]), 0.05));
    }
    o.push(sub(h.tube(&[[-0.5, -1.02, -0.62], [0.0, -1.16, -0.34], [0.5, -1.02, -0.62]], &[cfg.pick(0.14, 0.22)]), 0.03));
    o.push(add(h.ell([0.0, -0.98, -0.72], [0.4, 0.3, 0.2]), 0.08)); // the lower lip
    o
}

// ---------------------------------------------------------------- the healer

type Cloth = Gown<fn(f64, f64) -> f64>;

fn skirt() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.2 * ((8.0 - z) / 6.0).clamp(0.0, 1.0) * (8.0 * a + 0.6 * (2.0 * a).sin()).cos()
    }
    let rows = vec![[1.7, 3.0, 2.75, 0.0, 0.1], [4.5, 2.75, 2.45, 0.0, 0.0], [8.0, 2.4, 2.05, 0.0, -0.05], [9.8, 2.0, 1.75, 0.0, -0.3]];
    Gown { rows, folds, frame: stand() }
}
fn blouse() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.12 * ((12.0 - z) / 3.0).clamp(0.0, 1.0) * (6.0 * a + 0.4).cos()
    }
    let rows = vec![
        [8.3, 2.35, 2.05, 0.0, 0.0],
        [10.8, 1.95, 1.7, 0.0, 0.0],
        [13.0, 2.1, 1.75, 0.0, 0.0],
        [14.8, 2.15, 1.6, 0.0, 0.25],
        [16.0, 1.65, 1.3, 0.0, 0.25],
        [16.8, 1.05, 1.05, 0.0, 0.0],
    ];
    Gown { rows, folds, frame: trunk() }
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (stand(), trunk(), head_frame());
    let (k, g) = (skirt(), blouse());
    let mut late = Vec::new();
    // skirt: two borders and a fringe
    for z in cfg.choose(vec![2.6, 4.3], vec![3.2]) {
        late.push(add(k.band(-180.0, 180.0, z, 0.0, cfg.pick(0.26, 0.42)), 0.05));
    }
    let n = cfg.choose(24, 14);
    for i in 0..n {
        let a = 360.0 * i as f64 / n as f64;
        if !cfg.fdm {
            let q = k.line(&[(a - 7.0, 3.1), (a, 3.8), (a + 7.0, 3.1)], 0.0);
            late.push(add(rod(q[0], q[1], 0.2), 0.03));
            late.push(add(rod(q[1], q[2], 0.2), 0.03));
        }
        late.push(add(rod(k.on(a, 2.0, -0.1).0, k.on(a, 2.0, 0.05).0 - UP * 1.0, cfg.pick(0.3, 0.48)), 0.05));
    }
    // belt cord
    for z in cfg.choose(vec![8.7, 9.3], vec![9.0]) {
        late.push(add(g.band(-180.0, 180.0, z, 0.1, cfg.pick(0.4, 0.52)), 0.06));
    }
    // necklace: seeds, and a claw after every second one
    let hang = |a: f64| g.on(a, 13.0 + 2.6 * (a / 90.0).powi(2), 0.18);
    let n = cfg.choose(15, 9);
    for (i, a) in linspace(-88.0, 88.0, n).enumerate() {
        let (q, out) = hang(a);
        if i % 2 == 1 {
            let tip = q - t.dir(0.0, 0.0, 1.0) * 1.15 + out * 0.3 - t.dir(1.0, 0.0, 0.0) * (0.004 * a);
            late.push(add(Cone(q, tip, cfg.pick(0.33, 0.44), cfg.pick(0.17, 0.38)), 0.05));
        } else {
            late.push(add(Sphere(q, cfg.pick(0.42, 0.5)), 0.04));
        }
    }
    late.push(add(curve(&[hang(-88.0).0, g.on(-140.0, 15.9, 0.1).0, g.on(180.0, 16.0, 0.1).0, g.on(140.0, 15.9, 0.1).0, hang(88.0).0], &[cfg.pick(0.3, 0.42)]), 0.05));
    // medicine bag at the left hip, its strap over the right shoulder
    let strap = [g.on(-165.0, 14.8, 0.1).0, g.on(-120.0, 15.9, 0.15).0, g.on(-58.0, 14.9, 0.15).0, g.on(-10.0, 12.2, 0.12).0, g.on(38.0, 10.6, 0.15).0, g.on(76.0, 9.0, 0.35).0];
    late.push(add(curve(&strap, &[cfg.pick(0.34, 0.44)]), 0.06));
    let p = Local(k.on(78.0, 7.0, 0.65).0, b.r * rot(0.0, 0.0, 76.0), 1.0);
    late.push(add(p.cuboid([0.0, 0.0, -0.1], [1.45, 0.75, 1.55], 0.6), 0.1));
    late.push(add(p.ell([0.0, -0.45, 0.75], [1.35, 0.5, 0.95]), 0.05)); // flap
    late.push(add(p.sphere([0.0, -0.95, 0.25], cfg.pick(0.32, 0.42)), 0.04));
    late.push(add(p.tube(&[[-1.2, 0.0, 1.2], [0.0, 0.1, 2.3], [1.2, 0.0, 1.2]], &[cfg.pick(0.34, 0.44)]), 0.08));
    for x in cfg.choose(vec![-0.95, -0.32, 0.32, 0.95], vec![-0.8, 0.0, 0.8]) {
        late.push(add(p.cone([x, -0.2, -1.5], [1.1 * x, -0.25, -2.4], cfg.pick(0.27, 0.42), cfg.pick(0.32, 0.46)), 0.05));
    }
    // herbs that look out of it
    for (x, z) in cfg.choose(vec![(-0.8, 2.3), (-0.25, 2.7), (0.35, 2.4)], vec![(-0.5, 2.4), (0.4, 2.3)]) {
        late.push(add(p.cone([0.7 * x, 0.15, 1.2], [x, -0.15, z], 0.32, cfg.pick(0.36, 0.45)), 0.06));
    }
    // gray hair down her back in strands
    for (i, x) in linspace(-1.0, 1.0, 5).enumerate() {
        let a = 180.0 - 26.0 * x;
        let end = [11.2, 9.9, 9.2, 10.1, 11.0][i];
        let p = [l.p(1.5 * x, 1.5, 0.3), t.p(1.5 * x, 2.1, 17.2), g.on(a, 15.2, 0.3).0, g.on(a + 3.0, 0.5 * (15.2 + end), 0.35).0, g.on(a - 3.0, end, 0.3).0];
        let p = p.map(|q| t.local(q).0);
        late.extend(lock(cfg, &t, &p, [1.0, 0.0, 0.0], 0.5, 3, (0.42, 0.3), cfg.pick(0.08, 0.15)));
    }
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let y = if s > 0.0 { -1.0 } else { -1.9 };
        o.extend(sandal(cfg, b.p(1.25 * s, y, 1.15), b.dir(0.24 * s, -1.0, 0.0), UP, s, 0.95));
        o.push(add(Cone(b.p(1.25 * s, y, 1.1), b.p(1.0 * s, -0.2, 4.5), 0.56, 0.95), 0.15));
    }
    o.push(add(k, 0.1));
    o.push(add(g, 0.4));
    o.push(add(Cone(t.p(0.0, 0.1, 16.0), l.p(0.0, 0.5, -1.1), 0.98, 0.9), 0.25));
    o.extend(late);
    o
}

/// Bare arm of the healer from the shoulder to the hand round c, painted with rings.
fn arm(cfg: &Cfg, sh: V3, c: V3, axis: V3, out: V3, pole: V3, thumb: f64) -> Vec<Op> {
    let rh = cfg.r_haft(0.42);
    let out = out.perp(axis.unit()).unit();
    let (e, w) = two_bone(sh, c + out * (rh + 0.92), 4.0, 3.9, pole);
    let d = (e - sh).unit();
    let cut = sh + d * 1.5;
    let mut o = vec![
        // short sleeve
        add(union![0.5; Sphere(sh, 1.35), Cone(sh, cut, 1.35, 1.5)], 0.35),
        add(hoop(cut, d, 1.3, cfg.pick(0.34, 0.45)), 0.06),
    ];
    o.extend(bare_arm(cfg, [sh, e, w], 1.0, 0.85));
    // the paint stands out as raised rings and dots
    let r = cfg.pick(0.17, 0.27);
    for (a, b, t, rr) in [(sh, e, 0.62, 0.86), (sh, e, 0.78, 0.8), (e, w, 0.2, 0.78), (e, w, 0.42, 0.76), (e, w, 0.6, 0.66)] {
        o.push(add(hoop(mix(a, b, t), b - a, rr, r), 0.04));
    }
    o.push(add(Cone(w, c + out * (rh + 0.4), 0.56, 0.54), 0.15));
    o.extend(grip(cfg, c, axis.unit(), out, rh, 0.95, thumb));
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let (c, axis) = rattle_at();
    let mut o = rattle(cfg, c, axis, 1.9, 1.5, true);
    let sh = shoulder(1.0);
    o.extend(arm(cfg, sh, c, axis, (sh - c).unit() + b.dir(0.4, 0.2, 0.0), b.dir(1.0, 0.1, -0.5), 1.0));
    let (c, d) = leaves_at();
    o.extend(leaves(cfg, c, d));
    let sh = shoulder(-1.0);
    o.extend(arm(cfg, sh, c, d, b.dir(-1.0, 0.1, 0.3), b.dir(-1.0, 0.5, -0.2), 1.0));
    o
}

/// Bundle of long leaves, bound at the stalks, spread at the tips.
fn leaves(cfg: &Cfg, c: V3, d: V3) -> Vec<Op> {
    let d = d.unit();
    let b = stand();
    let face = b.dir(0.3, -1.0, 0.45).perp(d).unit();
    let x = face.cross(d);
    let rh = cfg.r_haft(0.42);
    let mut o = vec![add(Cone(c - d * 1.4, c + d * 1.6, rh + 0.08, rh + 0.25), 0.05)];
    for t in cfg.choose(vec![1.15, 1.6], vec![1.35]) {
        o.push(add(hoop(c + d * t, d, 0.6, cfg.pick(0.28, 0.4)), 0.05));
    }
    // stalks behind the hand
    for s in [-1.0, 0.0, 1.0] {
        o.push(add(rod(c - d * 1.0, c - d * 1.9 + x * (0.4 * s) + face * (0.2 * s), cfg.r_haft(0.3)), 0.05));
    }
    let drag = UP * 0.7; // the leaves lag behind the stroke
    for (row, n) in cfg.choose([(0.0, 5), (1.0, 4)], [(0.0, 4), (1.0, 3)]) {
        for u in linspace(-1.0, 1.0, n) {
            let dir = d + x * (0.5 * u) + face * (0.28 * row - 0.12);
            let len = 4.6 - 0.7 * u * u - 0.7 * row;
            o.extend(feather(cfg, c + d * 1.4 + x * (0.25 * u) + face * (0.25 * row), dir, face, len, cfg.pick(0.72, 0.85), drag));
        }
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mouth = [[-0.4, -2.0, -1.36], [-0.1, -2.12, -1.36], [0.1, -2.12, -1.36], [0.4, -2.0, -1.36]];
    let mut o = woman(cfg, &l, Eyes::Open(-0.12, -0.04), [(0.42, 0.3), (0.42, 0.3)], &mouth);
    // hollow cheeks, a chin that stands out, a hooked nose
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell([s * 1.3, -1.55, -1.35], [0.3, 0.45, 0.42]), 0.25));
    }
    o.push(add(l.sphere([0.0, -1.85, -2.05], 0.42), 0.25));
    o.push(add(l.ell([0.0, -2.42, -0.35], [0.24, 0.27, 0.4]), 0.1));
    o.extend(talking(cfg, &l, 0.42, 0.26));
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            for (z, dz) in [(0.25, 0.2), (0.02, 0.0), (-0.2, -0.2)] {
                o.push(sub(l.tube(&[[s * 1.25, -1.68, z], [s * 1.55, -1.38, z + dz]], &[0.09]), 0.03));
            }
            o.push(sub(l.tube(&[[s * 0.5, -2.05, -0.62], [s * 0.88, -1.88, -1.05], [s * 0.92, -1.72, -1.6]], &[0.1]), 0.05));
        }
        for z in [1.0, 1.28] {
            o.push(sub(l.tube(&[[-0.8, -1.75, z], [0.0, -1.95, z + 0.06], [0.8, -1.75, z]], &[0.08]), 0.04));
        }
    }
    // hair combed back from the brow, two strands beside the face
    o.push(add(l.ell([0.0, 0.7, 0.3], [1.95, 1.75, 2.1]), 0.15));
    for s in [-1.0, 1.0] {
        let strand = [[s * 0.9, -1.2, 1.75], [s * 1.7, -0.85, 0.6], [s * 1.85, -0.7, -0.9], [s * 1.75, -1.0, -2.3], [s * 1.55, -1.45, -3.4]];
        o.extend(lock(cfg, &l, &strand, [0.0, 1.0, 0.0], 0.4, 3, (0.4, 0.28), cfg.pick(0.08, 0.15)));
        if !cfg.fdm {
            for x in [0.3, 0.85, 1.4] {
                o.push(sub(l.tube(&[[s * x, -0.8, 2.2 - 0.35 * x], [s * 1.1 * x, 0.6, 2.42 - 0.5 * x * x], [s * x, 2.0, 1.2 - 0.3 * x]], &[0.11]), 0.05));
            }
        }
    }
    // headband with a sign and three feathers behind
    let band: Vec<[f64; 3]> = linspace(-180.0, 180.0, 25).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [2.05 * s, 0.35 - 2.1 * c, 1.45 - 0.1 * c] }).collect();
    o.push(add(l.tube(&band, &[cfg.pick(0.42, 0.5)]), 0.06));
    for a in linspace(-50.0, 50.0, cfg.choose(6, 4)) {
        let (s, c) = a.to_radians().sin_cos();
        o.push(add(l.sphere([2.38 * s, 0.35 - 2.45 * c, 1.38], cfg.pick(0.27, 0.42)), 0.05));
    }
    for (x, len) in [(-0.75, 3.2), (0.1, 4.0), (0.95, 3.4)] {
        o.extend(feather(cfg, l.p(x, 1.95, 1.3), l.dir(0.35 * x, 0.3, 1.0), l.dir(0.0, -1.0, 0.3), len, cfg.pick(0.68, 0.85), l.dir(0.0, 1.0, 0.0) * 0.8));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![earth(cfg)];
    ops.extend(post(cfg));
    ops.extend(monkey_on_post(cfg));
    ops.extend(fever(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    let crown = head_frame().p(0.0, 2.8, 5.4)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
