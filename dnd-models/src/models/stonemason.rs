//! Stonemason (#1772), Medium NPC, 25 mm base: a goliath, bald as a boulder, frees a face from a block of granite. It is
//! his own, down to the braided beard, except that it gets the head of hair he never had. He is at work on the front locks:
//! chisel set, mallet drawn back, tongue between his teeth. A wagtail on the uncut stone looks on.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::person;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// The slab under his left foot.
const STEP: f64 = 1.7;
/// The block: half width, half depth, height.
const BLOCK: [f64; 3] = [4.2, 3.7, 14.6];

fn stand() -> Local {
    Local(at(-4.6, 2.9, 0.0), rot(0.0, 0.0, 30.0), 1.0)
}
/// Trunk from the pelvis up: bent to the work, the right shoulder drawn back for the blow.
fn trunk() -> Local {
    let b = stand();
    Local(b.p(0.0, 0.0, 14.3), b.1 * rot(9.0, 5.0, -10.0), 1.0)
}
fn head_frame() -> Local {
    let t = trunk();
    Local(t.p(0.15, -1.15, 13.5), t.1 * rot(13.0, 6.0, 22.0), 1.06)
}
fn block() -> Local {
    Local(at(5.1, -0.5, 0.0), rot(0.0, 0.0, -9.0), 1.0)
}
/// Cutting edge of the chisel, in the hair of the portrait, and the direction from there to its butt.
fn chisel() -> (V3, V3) {
    (block().p(-2.9, -2.6, 12.9), v(-0.62, -0.1, 0.78).unit())
}

fn granite(cfg: &Cfg) -> Vec<Op> {
    let k = block();
    let [bx, by, bz] = BLOCK;
    let (coarse, fine) = (Noise3::new(2.6, 1772), Noise3::new(0.8, 72));
    let rough = cfg.pick(0.13, 0.05);
    let f = move |p: V3| {
        let q = k.1.inv(p - k.0);
        let n = 0.32 * coarse.at(q) + rough * fine.at(q);
        // split faces lean a little, the top slopes back
        let sides = smax(q[0].abs() - bx - 0.04 * (6.0 - q[2]), q[1].abs() - by - 0.03 * (6.0 - q[2]), 0.3);
        let d = smax(sides, q[2] - bz + 0.12 * q[1] + 0.1 * q[0], 0.35);
        let d = smax(d, (q[0] + q[1]) * 0.7 - 4.9, 0.2);
        (d + n) * 0.85
    };
    let e = v(bx + 1.3, by + 1.3, 0.0);
    let (lo, hi) = (k.0 - e - UP * 0.6, k.0 + e + UP * (bz + 1.4));
    let mut o = vec![add(Func(f, lo, hi), 0.0)];
    // halves of the drill holes along which it was split off
    for x in [-2.7, -0.9, 0.9, 2.7] {
        o.push(sub(k.cone([x, by + 0.35, 9.4], [x, by + 0.2, 16.0], cfg.pick(0.42, 0.5), 0.5), 0.08));
    }
    for y in [-1.6, 0.4, 2.2] {
        o.push(sub(k.cone([bx + 0.3, y, 10.4], [bx + 0.2, y, 16.0], cfg.pick(0.42, 0.5), 0.5), 0.08));
    }
    // cut back round the face; on its left side the stone still stands
    o.push(sub(k.cuboid([-2.6, -4.6, 11.4], [5.2, 3.6, 6.4], 0.5), 0.25));
    o.push(sub(k.cuboid([-5.6, -2.4, 11.0], [2.2, 3.4, 5.4], 0.5), 0.3));
    // furrows of the point chisel: slanting over the front below, level on the stone beside the face
    for i in 0..if cfg.fdm { 5 } else { 9 } {
        let x = -5.4 + f64::from(i) * cfg.pick(1.12, 1.9);
        let (a, b) = ((x.max(-3.9), 0.7 + (x.max(-3.9) - x) * 1.5), (x + 2.6, 4.6));
        let b = if b.0 > 3.9 { (3.9, a.1 + (3.9 - a.0) * 1.5) } else { b };
        if b.1 > a.1 + 0.8 {
            let y = -by - 0.28;
            o.push(sub(k.cone([a.0, y, a.1], [b.0, y, b.1], cfg.pick(0.27, 0.36), cfg.pick(0.24, 0.36)), 0.1));
        }
    }
    for i in 0..if cfg.fdm { 4 } else { 7 } {
        let z = 5.9 + f64::from(i) * cfg.pick(1.1, 1.9);
        o.push(sub(k.cone([2.7, -by - 0.15, z], [4.3, -by - 0.15, z + 0.5], cfg.pick(0.27, 0.36), 0.24), 0.1));
    }
    o
}

/// His beard, forked into two short braids with a ring on each, the same on him and on the stone.
fn beard(cfg: &Cfg, l: &Local, y: f64) -> Vec<Op> {
    let mut o = vec![add(l.ell([0.0, y + 0.3, -2.25], [1.0, 0.6, 0.55]), 0.2)];
    for s in [-1.0, 1.0] {
        o.extend(braid(cfg, l, [s * 0.5, y, -2.6], [s * 0.85, y - 0.2, -3.45]));
    }
    o
}

fn braid(cfg: &Cfg, l: &Local, root: [f64; 3], tip: [f64; 3]) -> Vec<Op> {
    let mut o = Vec::new();
    let n = 3;
    for i in 0..n {
        let t = f64::from(i) / f64::from(n - 1);
        let q: [f64; 3] = std::array::from_fn(|j| root[j] + (tip[j] - root[j]) * t);
        for s in [-1.0, 1.0] {
            let w = 0.2 - 0.06 * t;
            o.push(add(l.ell_r([q[0] + s * w, q[1], q[2]], [0.36 - 0.06 * t, 0.42 - 0.06 * t, 0.46], rot(0.0, s * 32.0, 0.0)), cfg.pick(0.04, 0.12)));
        }
    }
    let d: [f64; 3] = std::array::from_fn(|j| (tip[j] - root[j]) * 0.33);
    let e = [tip[0] + d[0], tip[1] + d[1], tip[2] + d[2]];
    o.push(add(l.cone(tip, e, cfg.pick(0.36, 0.45), cfg.pick(0.3, 0.52)), 0.05));
    o.push(add(hoop(l.p(tip[0] + d[0] * 0.45, tip[1] + d[1] * 0.45, tip[2] + d[2] * 0.45), l.dir(d[0], d[1], d[2]), 0.36 * l.2, cfg.pick(0.24, 0.34)), 0.03));
    o
}

/// The portrait: serene, square-jawed, and with hair for two.
fn portrait(cfg: &Cfg) -> Vec<Op> {
    let k = block();
    let c = k.p(-0.75, -1.0, 8.9);
    let m = k.1 * rot(-4.0, 0.0, -6.0);
    let l = Local(c, m, 1.36);
    let mut o = person::head(cfg, c, m, 1.36, 0.0);
    // the corners of the mouth go up: well pleased with himself
    for s in [-1.0, 1.0] {
        o.push(sub(l.tube(&[[s * 0.35, -2.36, -1.49], [s * 0.7, -2.16, -1.36], [s * 0.88, -2.08, -1.2]], &[cfg.pick(0.16, 0.22)]), 0.08));
        o.push(add(l.tube(&[[s * 0.3, -2.1, 0.62], [s * 0.75, -2.08, 0.88], [s * 1.3, -1.7, 0.6]], &[cfg.pick(0.24, 0.34), 0.22]), 0.12));
    }
    o.extend(beard(cfg, &l, -2.0));
    // hair: a mane that stands up from a widow's peak, every lock with a wave and a tip of its own
    o.push(add(l.ell([0.0, 0.35, 1.35], [2.1, 1.9, 1.75]), 0.2));
    let rows: [(usize, f64, f64); 2] = if cfg.fdm { [(4, 0.8, 3.55), (5, 0.0, 3.05)] } else { [(6, 0.85, 3.7), (7, 0.0, 3.15)] };
    for (n, back, reach) in rows {
        for (i, a) in linspace(-78.0, 78.0, n).enumerate() {
            let long = reach + [0.0, 0.3, -0.15][i % 3];
            // q(turn, radius, y): the tips lean over to its right, away from the standing stone
            let q = |turn: f64, r: f64, y: f64| {
                let t: f64 = (a - turn).to_radians();
                [r * t.sin(), y + back, 0.1 + r * t.cos()]
            };
            let root = 1.62 + 0.25 * (a / 60.0).abs().min(1.0);
            let p = [q(0.0, root, -1.35), q(-9.0, root + 0.4 * (long - root), -1.95), q(6.0, root + 0.75 * (long - root), -1.65), q(24.0, long, -1.2)];
            let t = (a - 6.0).to_radians();
            o.extend(lock(cfg, &l, &p, [t.cos(), 0.0, -t.sin()], cfg.pick(0.42, 0.3), 3, (cfg.pick(0.36, 0.6), 0.28), cfg.pick(0.03, 0.2)));
        }
    }
    let n = if cfg.fdm { 3 } else { 5 };
    for s in [-1.0, 1.0] {
        for (i, u) in linspace(0.0, 1.0, n).enumerate() {
            // side locks, the hind ones longer and farther out
            let (x, y, e) = (0.75 * u, -0.75 + 1.3 * u, 0.2 * (i % 2) as f64);
            let p = [[s * 1.6, y - 0.1, 1.6], [s * (2.0 + x + e), y, 0.6], [s * (1.85 + x), y, -0.5 - 0.3 * u], [s * (2.15 + x + e), y - 0.1, -1.3 - 0.7 * u], [s * (1.75 + x), y - 0.35, -1.9 - 1.3 * u]];
            o.push(add(l.tube(&p, &[cfg.pick(0.45, 0.58), cfg.pick(0.42, 0.58), cfg.pick(0.3, 0.58)]), cfg.pick(0.06, 0.12)));
        }
    }
    o
}

/// Shoulder, elbow and wrist of an arm, and its closed hand.
struct Arm {
    sh: V3,
    e: V3,
    w: V3,
    hand: Vec<Op>,
}

/// Arm whose hand closes round a haft at c; `w`: the way the thumb points along it.
fn arm(cfg: &Cfg, s: f64, c: V3, w: V3, rh: f64, pole: V3) -> Arm {
    let sh = trunk().p(s * 3.75, 0.1, 9.7);
    let axis = w.unit() * s;
    let mut f = (c - sh).unit();
    let (mut e, mut wr, mut out) = (c, c, c);
    for _ in 0..4 {
        f = f.perp(axis).unit();
        out = axis.cross(f);
        (e, wr) = two_bone(sh, c - f * 1.35 + out * (rh + 0.3), 5.7, 5.3, pole);
        f = (wr - e).unit();
    }
    Arm { sh, e, w: wr, hand: grip(cfg, c, axis, out, rh, 1.2, s) }
}

fn left(cfg: &Cfg) -> Arm {
    let (q, a) = chisel();
    arm(cfg, 1.0, q + a * 3.0, a, cfg.pick(0.42, 0.5), v(0.5, 0.6, -0.8))
}
fn mallet() -> (V3, V3) {
    (at(-8.3, 3.4, 29.6), v(0.08, 0.55, 0.82).unit())
}
fn right(cfg: &Cfg) -> Arm {
    let (c, a) = mallet();
    arm(cfg, -1.0, c, a, 0.5, v(-0.35, -1.0, -0.35))
}

/// Naked trunk, neck and arms.
fn skin(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = vec![
        add(t.ell([0.0, 0.1, 0.6], [2.75, 2.1, 2.0]), 0.3),
        add(t.ell([0.0, -0.1, 3.4], [2.6, 1.95, 2.9]), 0.8),
        add(t.ell([0.0, 0.1, 7.0], [3.5, 2.3, 3.3]), 0.8),
        add(union![0.5; t.cone([-3.0, 0.2, 9.6], [3.0, 0.2, 9.6], 1.35, 1.35)], 0.6),
        add(Cone(t.p(0.0, 0.3, 10.0), head_frame().p(0.0, 0.5, -1.1), 1.65, 1.4), 0.4),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(t.cone([s * 0.7, 0.8, 11.9], [s * 3.2, 0.5, 10.0], 0.8, 1.0), 0.6)); // trapezius
        // chest: a flat plate from the breastbone into the shoulder
        o.push(add(t.ell_r([s * 1.7, -1.6, 8.3], [1.75, 0.72, 1.2], rot(0.0, s * -16.0, s * 16.0)), 0.4));
        o.push(add(t.ell_r([s * 2.9, -0.95, 9.0], [1.3, 0.7, 0.95], rot(0.0, s * -30.0, s * 30.0)), 0.5));
        o.push(add(t.ell_r([s * 2.45, 0.6, 6.3], [1.0, 1.4, 3.1], rot(0.0, s * 9.0, 0.0)), 0.9)); // lats
        o.push(add(t.ell([s * 1.6, 1.75, 8.3], [1.25, 0.7, 1.7]), 0.5)); // shoulder blade
        for (z, x) in [(5.75, 0.72), (4.4, 0.7), (3.05, 0.66)] {
            o.push(add(t.ell([s * x, -1.62, z], [0.7, 0.52, 0.66]), 0.22));
        }
        for z in [6.0, 5.1, 4.2] {
            o.push(add(t.ell_r([s * 2.2, -1.2, z], [0.85, 0.55, 0.4], rot(0.0, s * 30.0, s * 35.0)), 0.3)); // serratus
        }
        // collarbone
        o.push(add(t.tube(&[[s * 0.45, -1.1, 10.3], [s * 1.7, -1.1, 10.5], [s * 3.0, -0.6, 10.65]], &[0.36]), 0.35));
    }
    o.push(sub(t.tube(&[[0.0, 2.45, 2.0], [0.0, 2.2, 5.0], [0.0, 2.65, 8.0], [0.0, 2.1, 10.5]], &[0.32]), 0.35)); // spine
    if !cfg.fdm {
        o.push(sub(t.sphere([0.0, -2.1, 2.45], 0.2), 0.1));
    }
    for a in [left(cfg), right(cfg)] {
        let d = (a.e - a.sh).unit();
        let g = (a.w - a.e).unit();
        // biceps on the inside of the bend, triceps outside
        let inside = (a.w - a.e).perp(d).unit();
        o.push(add(union![0.5; Ellipsoid(a.sh + d * 0.6, v(1.6, 1.55, 1.95), basis(d, UP)), Cone(a.sh, a.e, 1.25, 0.98)], 0.35));
        o.push(add(Ellipsoid(mix(a.sh, a.e, 0.58) + inside * 0.5, v(0.95, 0.95, 1.75), basis(d, inside)), 0.25));
        o.push(add(Ellipsoid(mix(a.sh, a.e, 0.52) - inside * 0.45, v(0.95, 0.9, 1.9), basis(d, inside)), 0.25));
        o.push(add(union![0.4; Sphere(a.e, 1.0), Ellipsoid(mix(a.e, a.w, 0.32), v(1.2, 1.1, 2.0), basis(g, inside)), Cone(a.e, a.w, 1.0, 0.72)], 0.25));
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Grit, (0.1, -0.1), (0.7, 0.52), 0.0);
    // heavy brow and jaw
    o.push(add(l.tube(&[[-1.55, -1.45, 0.45], [-0.7, -2.0, 0.55], [0.0, -2.0, 0.4], [0.7, -2.0, 0.6], [1.55, -1.4, 0.5]], &[0.3, 0.36, 0.34, 0.36, 0.3]), 0.3));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.3, -0.5, -1.35], [0.55, 0.85, 0.7]), 0.3));
    }
    o.push(add(l.ell([0.0, -1.45, -2.0], [0.95, 0.65, 0.55]), 0.25));
    // the right eye screwed up to take aim
    o.push(add(l.ell([-0.74, -1.9, 0.02], [0.6, 0.42, 0.46]), 0.08));
    if !cfg.fdm {
        o.push(sub(l.tube(&[[-0.28, -2.2, 0.0], [-0.74, -2.36, -0.1], [-1.24, -2.08, 0.05]], &[0.13]), 0.03));
        for z in [0.12, -0.3] {
            o.push(sub(l.tube(&[[-1.3, -1.95, 0.03], [-1.65, -1.6, z]], &[0.1, 0.07]), 0.04));
        }
    }
    // tongue in the corner of the mouth
    o.push(add(l.ell_r([0.3, -2.3, -1.42], [cfg.pick(0.3, 0.46), cfg.pick(0.5, 0.6), cfg.pick(0.2, 0.46)], rot(22.0, 0.0, 12.0)), 0.03));
    for s in [-1.0, 1.0] {
        o.push(add(hoop(l.p(s * 2.05, -0.02, -1.0), l.dir(1.0, 0.0, 0.0), 0.4, cfg.pick(0.28, 0.45)), 0.05)); // earring
    }
    o
}

/// The markings of his people, cut into the bare skin, and the pebbles of stone that grow in it.
fn markings(cfg: &Cfg, body: &[Op]) -> Vec<Op> {
    let f = field(cfg, body, 0.2);
    let (t, l) = (trunk(), head_frame());
    let mut o = Vec::new();
    let groove = cfg.pick(0.2, 0.27);
    let mut line = |c: V3, dirs: Vec<V3>| {
        let p: Vec<V3> = dirs.iter().filter_map(|&d| f.surface_point(c, d.unit(), 5.0)).collect();
        if p.len() == dirs.len() {
            o.push(sub(curve(&p, &[groove, groove * 1.15, groove * 0.8]), 0.05));
        }
    };
    // scalp: a pair of angular bands from the temple up, none on the crown: he is to look bald
    let c = l.p(0.0, 0.1, 0.4);
    let on = |x: f64, y: f64, z: f64| l.1 * v(x, y, z);
    for s in [-1.0, 1.0] {
        line(c, vec![on(s * 0.95, -1.35, 0.75), on(s * 0.85, -0.7, 1.35), on(s * 1.2, 0.0, 1.05), on(s * 0.95, 0.8, 1.2)]);
        if cfg.fdm {
            continue; // one band of each pair: the ridge between two would not print
        }
        line(c, vec![on(s * 1.3, -0.85, 0.65), on(s * 1.45, -0.2, 0.75), on(s * 1.3, 0.6, 0.85)]);
    }
    // chest, flank and back
    let c = t.p(0.0, 0.0, 7.6);
    let on = |a: f64, z: f64| t.1 * v(a.to_radians().sin(), -a.to_radians().cos(), z);
    for s in [-1.0, 1.0] {
        line(c, vec![on(s * 12.0, 0.55), on(s * 32.0, 0.2), on(s * 52.0, 0.4)]);
        line(c, vec![on(s * 160.0, 0.6), on(s * 140.0, 0.2), on(s * 150.0, -0.3), on(s * 165.0, -0.8)]);
        if !cfg.fdm {
            line(c, vec![on(s * 14.0, 0.25), on(s * 32.0, -0.1), on(s * 50.0, 0.1)]);
            line(c, vec![on(s * 142.0, 0.6), on(s * 122.0, 0.1), on(s * 132.0, -0.45), on(s * 148.0, -1.0)]);
        }
    }
    // bands round the upper arms, open on the inside
    for a in [left(cfg), right(cfg)] {
        let d = (a.e - a.sh).unit();
        let m = basis(d, a.sh - t.p(0.0, 0.0, 9.0));
        for (u, w) in [(0.42, 0.0), (0.6, 0.35)] {
            line(mix(a.sh, a.e, u), [-95.0, -50.0, 0.0, 50.0, 95.0].map(|q: f64| m.0[1] * q.to_radians().cos() + m.0[0] * q.to_radians().sin() + d * (w * (q / 40.0).cos() * 0.3)).into());
        }
    }
    // pebbles on the crown and the shoulders
    let mut rng = Rng::new(1772);
    let r = cfg.pick(0.27, 0.58);
    let mut stud = |c: V3, d: V3, k: f64| {
        if let Some(q) = f.surface_point(c, d.unit(), 5.0) {
            let r = r * k;
            o.push(add(Ellipsoid(q, v(r * 1.25, r, r * 0.75), basis(d, UP)), 0.05));
        }
    };
    let c = l.p(0.0, 0.1, 0.4);
    for (x, y, z) in [(-0.45, 1.5, 0.9), (0.35, 1.7, 0.6), (0.9, 1.4, 0.7), (-0.95, 1.4, 0.4)] {
        stud(c, l.1 * v(x, y, z), rng.uniform(0.9, 1.3));
    }
    for (a, s) in [(left(cfg), 1.0), (right(cfg), -1.0)] {
        for (x, y, z) in [(0.8, -0.5, 1.0), (1.0, 0.1, 0.75), (0.7, 0.6, 1.0), (1.0, -0.6, 0.35), (1.0, 0.7, 0.3)] {
            stud(a.sh, t.1 * v(s * x, y, z), rng.uniform(0.9, 1.35));
        }
    }
    o
}

fn legs(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let mut o = vec![add(union![0.8; b.ell([0.0, 0.25, 14.0], [2.85, 2.35, 1.9]), t.ell([0.0, 0.2, 0.9], [2.85, 2.2, 1.3])], 0.05)];
    let toe = |a: f64| b.1 * v(a.to_radians().sin(), -a.to_radians().cos(), 0.0);
    for (s, knee, ankle, out) in [(1.0, [2.1, -2.7, 8.7], [1.7, -2.5, STEP + 1.35], 8.0), (-1.0, [-2.35, -0.5, 7.7], [-2.5, 1.3, 1.35], -32.0)] {
        let (h, k, a) = (b.p(s * 1.5, 0.1, 13.6), b.p(knee[0], knee[1], knee[2]), b.p(ankle[0], ankle[1], ankle[2]));
        o.push(add(union![0.5; Cone(h, k, 1.95, 1.4), Sphere(k, 1.4)], 0.5));
        // baggy trousers tucked into the boots
        let c = mix(k, a, 0.5);
        o.push(add(union![0.4; Cone(k, c, 1.38, 1.42), Sphere(c, 1.45)], 0.15));
        for (u, w) in [(0.08, 0.3), (0.3, -0.4)] {
            let q = mix(k, a, u);
            let m = basis(a - k, toe(out));
            let p = [-70.0, 0.0, 70.0].map(|x: f64| q + (m.0[1] * x.to_radians().cos() + m.0[0] * x.to_radians().sin()) * 1.44 + UP * (w * x / 70.0));
            o.push(sub(curve(&p, &[0.14, 0.24, 0.14]), 0.2));
        }
        // boot, its turned-down top, wrapped twice with a thong
        o.push(add(Cone(mix(k, a, 0.55), a, 1.32, 1.08), 0.08));
        o.push(add(hoop(mix(k, a, 0.57), a - k, 1.2, cfg.pick(0.38, 0.46)), 0.05));
        o.extend(shoe(a, toe(out), 1.12));
        for u in [0.76, 0.9] {
            o.push(add(hoop(mix(k, a, u), a - k, 1.14 - 0.12 * (u - 0.7), cfg.pick(0.24, 0.34)), 0.04));
        }
    }
    o
}

/// Short leather apron with a pocket of chisels, and the belt it hangs from.
fn apron(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let g = Gown {
        rows: vec![[8.4, 4.0, 4.75, 0.35, -0.2], [10.5, 3.75, 4.1, 0.25, -0.15], [12.6, 3.4, 3.15, 0.1, -0.1], [14.6, 2.98, 2.45, 0.05, 0.0], [15.6, 2.75, 2.25, 0.1, -0.05]],
        folds: |a: f64, z: f64| 0.13 * ((14.5 - z) / 5.0).clamp(0.0, 1.0) * (7.0 * a).cos(),
        frame: b,
    };
    let half = |z: f64| interp(z, &[(8.4, 54.0), (13.0, 60.0), (15.6, 74.0)]);
    let r = cfg.pick(0.24, 0.42);
    let hem: Vec<(f64, f64)> = linspace(-50.0, 50.0, 13).map(|a| (a, 8.7 + 0.0004 * a * a)).collect();
    let mut trim = vec![add(curve(&g.line(&hem, -0.06), &[r]), 0.05)];
    for s in [-1.0, 1.0] {
        trim.push(add(curve(&g.line(&[9.4, 11.0, 12.6, 14.2].map(|z| (s * (half(z) - 2.0), z)), -0.08), &[r]), 0.05));
    }
    // belt and the knot of the strings behind
    let belt = [14.65, 15.2].map(|z| add(g.band(-180.0, 180.0, z, -0.05, cfg.pick(0.38, 0.45)), 0.1));
    for s in [-1.0, 1.0] {
        let p = [(180.0, 14.8), (180.0 + s * 9.0, 13.6), (180.0 + s * 13.0, 12.2)];
        trim.push(add(curve(&g.line(&p, 0.15), &[cfg.pick(0.32, 0.45)]), 0.1));
        trim.push(add(curve(&g.line(&[(180.0, 14.9), (180.0 + s * 16.0, 15.4), (180.0 + s * 18.0, 14.4), (180.0, 14.8)], 0.5), &[cfg.pick(0.28, 0.42)]), 0.08));
    }
    trim.push(add(Sphere(g.on(180.0, 14.9, 0.55).0, 0.55), 0.06));
    // pocket on his right with two chisels in it
    let (pk, n) = g.on(-24.0, 11.4, 0.1);
    let m = basis(n, UP);
    let pocket = Local(pk, M3([m.0[0], m.0[2], m.0[1]]), 1.0);
    trim.push(add(pocket.cuboid([0.0, 0.0, 0.0], [1.35, 0.42, 1.15], 0.25), 0.08));
    trim.push(add(pocket.cone([-1.2, 0.38, 1.05], [1.2, 0.38, 1.05], cfg.pick(0.22, 0.32), cfg.pick(0.22, 0.32)), 0.05));
    for (x, z) in [(-0.6, 2.7), (0.55, 2.2)] {
        trim.push(add(pocket.cone([x, 0.1, 0.8], [x * 1.15, 0.15, z], cfg.pick(0.3, 0.52), cfg.pick(0.3, 0.52)), 0.04));
        trim.push(add(Disc(pocket.p(x * 1.13, 0.15, z - 0.1), pocket.p(x * 1.16, 0.15, z + 0.3), cfg.pick(0.44, 0.66), 0.1), 0.03));
    }
    let front = Func(
        {
            move |p: V3| {
                let q = b.1.inv(p - b.0);
                let a = q[0].atan2(-q[1]).abs().to_degrees();
                (a - half(q[2])).to_radians() * q[0].hypot(q[1]).max(0.5)
            }
        },
        b.0 - v(6.0, 6.0, 0.0) + UP * 7.5,
        b.0 + v(6.0, 6.0, 17.0),
    );
    let mut o = vec![add(Clip(g, front, 0.1), 0.05)];
    o.extend(belt);
    o.extend(trim);
    o
}

fn tools(cfg: &Cfg) -> Vec<Op> {
    // chisel: flared edge, octagonal shank, struck head
    let (q, a) = chisel();
    let r = cfg.pick(0.42, 0.56);
    let m = basis(a, v(0.0, 0.2, 1.0));
    let mut o = vec![
        add(Cone(q + a * 0.7, q + a * 5.0, r, r), 0.0),
        add(Cuboid(q + a * 0.45, v(cfg.pick(0.75, 0.85), cfg.pick(0.27, 0.54), 0.75), 0.12, m), 0.15),
        add(Disc(q + a * 4.9, q + a * 5.6, r + 0.24, 0.16), 0.08),
    ];
    // mallet: turned beech head, worn hollow on one side
    let (c, a) = mallet();
    let p = |x: f64| c + a * x;
    o.push(add(Cone(p(-1.7), p(2.2), 0.5, 0.52), 0.0));
    o.push(add(Sphere(p(-1.75), 0.68), 0.12));
    o.push(add(union![0.3; Disc(p(1.7), p(2.7), 1.25, 0.25), Cone(p(2.9), p(4.9), 1.55, 1.95), Disc(p(4.4), p(5.9), 1.98, 0.35)], 0.05));
    o.push(sub(Disc(p(6.5), p(12.0), 3.0, 0.1), 0.05));
    for x in [2.75, 5.35] {
        o.push(sub(hoop(p(x), a, if x < 3.0 { 1.72 } else { 2.05 }, cfg.pick(0.14, 0.24)), 0.05));
    }
    let hit = (chisel().0 - c).perp(a).unit();
    o.push(sub(Ellipsoid(p(4.2) + hit * 2.35, v(1.1, 0.55, 1.0), basis(a, hit)), 0.15));
    if !cfg.fdm {
        for u in round(12, 0.2) {
            let m = basis(a, UP);
            let d = m.0[0] * u.cos() + m.0[1] * u.sin();
            o.push(sub(Cone(p(3.2) + d * 1.72, p(5.0) + d * 2.08, 0.09, 0.09), 0.04));
        }
    }
    o
}

/// Wagtail on the uncut top of the block, head cocked at the portrait. Feet at the origin, it faces -y.
fn bird(cfg: &Cfg) -> Vec<Op> {
    let k = block();
    let l = Local(k.p(1.9, 1.0, BLOCK[2] - 0.45), k.1 * rot(0.0, 0.0, -48.0), 1.12);
    let mut o = vec![
        add(l.ell_r([0.0, 0.1, 1.25], [0.82, 1.25, 0.88], rot(-18.0, 0.0, 0.0)), 0.05),
        add(l.sphere([0.0, -0.95, 2.2], 0.72), 0.2),
        add(l.cone([0.05, -1.45, 2.2], [0.1, -2.2, 2.1], 0.32, cfg.pick(0.17, 0.42)), 0.05),
        add(l.tube(&[[0.0, 0.9, 1.2], [0.0, 2.0, 1.35], [0.0, 3.0, 1.8]], &[0.55, cfg.pick(0.4, 0.55), cfg.pick(0.34, 0.52)]), 0.15),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 0.72, 0.35, 1.3], [0.3, 1.15, 0.58], rot(-14.0, 0.0, s * -8.0)), 0.04));
        o.push(add(l.cone([s * 0.32, 0.0, 0.7], [s * 0.38, -0.1, -0.2], cfg.pick(0.3, 0.45), cfg.pick(0.27, 0.45)), 0.08));
        if !cfg.fdm {
            o.push(add(l.sphere([s * 0.52, -1.3, 2.38], 0.15), 0.02));
            o.push(sub(l.tube(&[[s * 0.98, -0.3, 1.35], [s * 1.02, 0.5, 1.15], [s * 0.7, 1.3, 1.2]], &[0.09]), 0.03));
        }
    }
    o
}

/// Slab, chips, the square against the block, the plumb line over its edge, a bucket of tools.
fn yard(cfg: &Cfg) -> Vec<Op> {
    let (b, k) = (stand(), block());
    let s = b.p(1.85, -3.1, 0.5);
    let mut o = vec![add(boulder(s, v(2.5, 3.9, STEP - 0.4), b.1 * rot(0.0, 0.0, 8.0), 5), 0.05)];
    // square: a long and a short arm of iron
    let y = -BLOCK[1] - 0.75;
    let q = Local(k.p(0.9, y - 0.2, 0.4), k.1 * rot(-7.0, 10.0, 0.0), 1.0);
    let (w, t) = (cfg.pick(0.36, 0.5), cfg.pick(0.3, 0.45));
    o.push(add(q.cuboid([0.0, 0.0, 2.3], [w, t, 2.5], 0.08), 0.03));
    o.push(add(q.cuboid([1.0, 0.0, 4.5], [1.35, t, w], 0.08), 0.03));
    if !cfg.fdm {
        for i in 1..9 {
            let z = 0.35 + 0.5 * f64::from(i);
            o.push(sub(q.cone([-0.4, -0.33, z], [if i % 2 == 0 { 0.1 } else { -0.1 }, -0.33, z], 0.06, 0.06), 0.02));
        }
    }
    // plumb line from a peg at the top of the standing stone
    let x = 3.55;
    let y = |z: f64| -BLOCK[1] + 0.03 * (z - 6.0) - 0.12;
    let line: Vec<V3> = [13.4, 10.5, 7.5, 4.6].map(|z| k.p(x, y(z), z)).into();
    o.push(add(curve(&line, &[cfg.pick(0.24, 0.36)]), 0.03));
    o.push(add(k.cone([x, y(13.4) + 0.8, 13.5], [x, y(13.4) - 0.6, 13.6], cfg.pick(0.36, 0.45), cfg.pick(0.33, 0.45)), 0.04));
    o.push(add(union![0.15; k.cone([x, y(4.4) - 0.15, 4.5], [x, y(4.0) - 0.2, 3.7], 0.38, 0.72), k.cone([x, y(3.7) - 0.2, 3.7], [x, y(2.4) - 0.1, 2.4], 0.72, cfg.pick(0.22, 0.42))], 0.04));
    // bucket
    let c = |z: f64| at(-5.6, -6.0, z);
    o.push(add(Cone(c(0.3), c(3.1), 1.5, 1.85), 0.05));
    o.push(sub(Disc(c(3.3), c(9.0), 4.0, 0.02), 0.04));
    o.push(sub(Disc(c(cfg.pick(2.2, 2.6)), c(9.0), cfg.pick(1.22, 1.15), 0.1), 0.05));
    for (z, r) in [(0.95, 1.62), (2.55, 1.82)] {
        o.push(add(hoop(c(z), UP, r, cfg.pick(0.26, 0.36)), 0.04));
    }
    if !cfg.fdm {
        for a in round(14, 0.0) {
            let d = v(a.cos(), a.sin(), 0.0);
            o.push(sub(Cone(c(0.3) + d * 1.58, c(3.3) + d * 1.93, 0.09, 0.09), 0.03));
        }
    }
    let r = cfg.pick(0.42, 0.56);
    for (x, y, h, wood) in [(-0.6, 0.45, 6.0, false), (0.65, 0.35, 5.3, true)] {
        let (p, e) = (c(1.6) + v(x * 0.4, y * 0.4, 0.0), c(h) + v(x * 1.9, y * 1.6, 0.0));
        o.push(add(Cone(p, e, r, r), 0.04));
        let d = (e - p).unit();
        if wood {
            // a hammer with a pick end
            let s = v(0.8, -0.6, 0.0).perp(d).unit();
            o.push(add(union![0.15; Cuboid(e - s * 0.3, v(0.52, 0.52, 0.75), 0.12, basis(s, d)), Cone(e + s * 0.3, e + s * 1.5, cfg.pick(0.48, 0.56), cfg.pick(0.34, 0.52))], 0.05));
        } else {
            o.push(add(Cuboid(e, v(0.75, cfg.pick(0.34, 0.56), 0.6), 0.1, basis(d, v(0.3, 1.0, 0.0))), 0.12));
        }
    }
    // rag over the rim
    o.push(add(curve(&[c(2.4) + v(0.3, -1.1, 0.0), c(3.45) + v(0.35, -1.75, 0.0), c(2.3) + v(0.4, -2.1, 0.0), c(1.2) + v(0.3, -2.0, 0.0)], &[0.45, 0.5, 0.55, cfg.pick(0.45, 0.55)]), 0.15));
    // chips: wedges of stone, thickest under the face
    let mut rng = Rng::new(358);
    let n = if cfg.fdm { 16 } else { 46 };
    for i in 0..n {
        let u = f64::from(i) / f64::from(n);
        let (x, y) = (rng.uniform(-3.4, 6.5), -5.2 - 4.6 * u * rng.uniform(0.4, 1.0));
        let r = rng.uniform(0.32, 0.72) * cfg.pick(1.0, 1.45);
        if x.hypot(y) > 10.0 {
            continue;
        }
        let m = rot(rng.uniform(-35.0, 35.0), rng.uniform(-35.0, 35.0), rng.uniform(0.0, 180.0));
        o.push(add(Cuboid(at(x, y, 0.3 + 0.3 * r), v(r, r * 0.75, r * 0.5), 0.08, m), 0.05));
    }
    for (x, y, r) in [(1.6, -6.9, 1.25), (-1.9, -7.9, 0.95), (-9.4, -1.6, 1.2), (-4.0, 8.6, 1.4), (1.8, 7.2, 1.7), (4.3, 6.9, 1.1)] {
        o.push(add(boulder(at(x, y, 0.35), v(r * 1.15, r, r * 0.8), rot(0.0, 0.0, 40.0 * x), (10.0 + x) as u64), 0.05));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (big, small) = (Noise2::new(4.0, 1772), Noise2::new(1.1, 73));
    let floor = move |x: f64, y: f64| {
        // quarry floor: ledges split along the bed of the rock
        let h = 1.5 + 1.1 * big.at(x, y) + 0.05 * x;
        let (i, t) = (h.floor(), h - h.floor());
        0.28 * (i + (t / 0.18).min(1.0)) + 0.09 * small.at(x, y)
    };
    let mut body = skin(cfg);
    body.extend(head(cfg));
    let marks = markings(cfg, &body);
    // stone and bucket first: their hollows are cut with parts that would reach into the man
    let mut ops = vec![ground(base_dims(DIAM).2, 1.4, floor)];
    ops.extend(granite(cfg));
    ops.extend(portrait(cfg));
    ops.extend(yard(cfg));
    ops.extend(body);
    ops.extend(marks);
    ops.extend(beard(cfg, &head_frame(), -1.8)); // over the markings on the chest
    ops.extend(legs(cfg));
    ops.extend(apron(cfg));
    ops.extend(tools(cfg));
    for a in [left(cfg), right(cfg)] {
        // wrist strap, then the hand over the haft
        let d = (a.w - a.e).unit();
        ops.push(add(Disc(a.w - d * 1.75, a.w - d * 0.35, 1.0, 0.2), 0.05));
        ops.push(add(Cone(a.w - d * 0.3, a.w + d * 0.5, 0.75, 0.7), 0.25));
        ops.extend(a.hand);
    }
    ops.extend(bird(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}
