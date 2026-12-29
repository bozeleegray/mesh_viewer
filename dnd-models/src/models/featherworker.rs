//! Featherworker (#1706), human, Medium NPC, 25 mm base: she holds up the finished headdress, and the parrot on the shield
//! stand pulls a plume out of it. The parrot has one tail feather left and two stubs: it is taking back its own.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::temple_folk::*;
use crate::sdf::{add, rod, smax, sub, Cone, Ellipsoid, Func, Op, Prim, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;

// ---------------------------------------------------------------- frames

/// As she stands: -Y ahead of her, x > 0 her left; z counts from the soles.
fn stand() -> Local {
    Local(at(-3.0, 1.6, PAVE), rot(0.0, 0.0, 15.0), 1.0)
}
/// Trunk, turned to the headdress.
fn trunk() -> Local {
    let b = stand();
    Local(b.c, b.r * rot(0.0, 0.0, 20.0), 1.0)
}
/// She looks past the headdress at the parrot.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.35, 19.4), rot(0.0, 0.0, 54.0) * rot(-6.0, 6.0, 0.0), 0.95)
}
fn shoulder(s: f64) -> V3 {
    trunk().p(2.15 * s, 0.1, 15.2)
}

/// Radius of the headband of the headdress, and half its height.
const BAND: f64 = 1.9;
const TALL: f64 = 0.65;
/// The headdress: the middle of its band.
fn dress() -> Local {
    Local(at(2.0, -2.3, PAVE + 18.5), rot(-4.0, 0.0, 20.0), 1.0)
}
/// Root of a plume on the band, `deg` from its front (positive: toward the parrot), and the way outward there.
fn socket(deg: f64) -> (V3, V3) {
    let l = dress();
    let (s, c) = deg.to_radians().sin_cos();
    (l.p(BAND * s, -BAND * c, 0.5 * TALL), l.dir(s, -c, 0.0))
}

/// Top of the stand, where the parrot sits.
fn perch() -> V3 {
    at(7.7, -0.4, PAVE + 18.7)
}
/// The parrot, leaning back to pull.
fn parrot_frame() -> Local {
    Local(perch(), rot(0.0, 0.0, -82.0) * rot(-13.0, 0.0, 0.0), 1.15)
}
/// Where its beak has the plume.
fn bite() -> V3 {
    parrot_frame().p(0.0, -1.75, 2.72)
}

// ---------------------------------------------------------------- base

/// Paving with a border of carved stones along the edge.
fn plaza(cfg: &Cfg) -> Vec<Op> {
    let stones = paving(cfg, 4.4, 1706);
    let (r0, r1) = (7.7, 9.9);
    let n = 16.0;
    let relief = move |x: f64, y: f64| {
        let r = x.hypot(y);
        if r < r0 - 0.15 {
            return stones(x, y);
        }
        // joints: the ring on the inside, and one between every two stones
        let t = (y.atan2(x) / TAU * n).rem_euclid(1.0);
        let joint = (t.min(1.0 - t) * TAU / n * r).min(r - r0).max(0.0);
        PAVE * (0.35 + 0.65 * (joint / 0.3).min(1.0))
    };
    let mut o = vec![ground(base_dims(DIAM).2, 1.2, relief)];
    for i in 0..16 {
        // the signs lie on their backs, their feet to the middle
        let a = TAU * (i as f64 + 0.5) / n;
        let e = v(a.cos(), a.sin(), 0.0);
        let l = Local(e * (0.5 * (r0 + r1)) + UP * (H + PAVE), M3([UP.cross(e) * -1.0, UP * -1.0, e]), 0.68);
        o.extend(sign(cfg, &l, [Sign::Star, Sign::Number(2), Sign::Spiral, Sign::Number(3)][i % 4]));
    }
    o
}

/// Tray with three bins of sorted feathers: short and broad ones, long ones, down.
fn tray(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-4.3, -5.8, PAVE - 0.1), rot(0.0, 0.0, -37.0), 1.0);
    let mut o = vec![add(l.cuboid([0.0, 0.0, 0.65], [2.8, 1.75, 0.65], 0.12), 0.04)];
    for x in [-1.75, 0.0, 1.75] {
        o.push(sub(l.cuboid([x, 0.0, 1.15], [cfg.pick(0.7, 0.62), 1.35, 0.65], 0.08), 0.03));
    }
    if !cfg.fdm {
        // stepped line along the front
        for i in 0..5 {
            let x = -2.2 + 1.1 * i as f64;
            o.push(sub(l.tube(&[[x - 0.35, -1.78, 0.4], [x, -1.78, 0.9]], &[0.12]), 0.03));
            o.push(sub(l.tube(&[[x, -1.78, 0.9], [x + 0.35, -1.78, 0.4]], &[0.12]), 0.03));
        }
    }
    let up = l.dir(0.0, 0.0, 1.0);
    let k = cfg.choose(3, 2);
    for i in 0..k {
        let t = i as f64;
        // each lies on the one before, its tip over the outer rim
        let a = l.p(-1.75, 1.0 - 0.45 * t, 0.85 + 0.3 * t);
        o.extend(feather(cfg, a, l.dir(0.05 * (t - 1.0), -1.0, 0.34), up, 2.3, 0.68, UP * -0.2));
        let a = l.p(0.0, 1.1 - 0.3 * t, 0.85 + 0.3 * t);
        o.extend(feather(cfg, a, l.dir(0.12 * (1.0 - t), -1.0, 0.3), up, 3.5, 0.55, UP * -0.4));
    }
    for (x, y, z, r) in [(1.6, -0.75, 1.0, 0.6), (1.95, 0.1, 1.05, 0.62), (1.6, 0.85, 1.0, 0.6), (1.75, -0.2, 1.55, 0.55)] {
        o.push(add(l.sphere([x, y, z], r), 0.12));
        // barbs of the down
        for (dx, dy) in [(0.3, 0.35), (-0.35, 0.1), (0.1, -0.4)] {
            o.push(add(l.cone([x, y, z + 0.1], [x + dx, y + dy, z + r + 0.15], 0.3, cfg.pick(0.24, 0.4)), 0.06));
        }
    }
    o
}

/// Pot of glue with its brush; it has run down the side, and a feather sticks to it.
fn glue_pot(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(2.7, -7.3, PAVE - 0.1), M3::ID, 1.0);
    let profile = [(0.0, 1.0), (0.4, 1.25), (1.2, 1.6), (1.9, 1.5), (2.4, 1.15), (2.9, 1.35)];
    let turned = move |p: V3| {
        let q = p - l.c;
        smax((q[0].hypot(q[1]) - interp(q[2], &profile)) * 0.8, (q[2] - 2.9).max(-q[2]), 0.15)
    };
    let mut o = vec![
        add(Func(turned, l.p(-1.8, -1.8, -0.1), l.p(1.8, 1.8, 3.1)), 0.08),
        add(hoop(l.p(0.0, 0.0, 2.8), UP, 1.2, cfg.pick(0.28, 0.4)), 0.06),
        sub(l.disc([0.0, 0.0, 2.55], [0.0, 0.0, 3.8], 0.95, 1.0, 0.08), 0.04),
        // the brush stands in it
        add(l.cone([-0.1, 0.2, 1.8], [0.85, 0.75, 5.3], cfg.r_haft(0.36), cfg.r_haft(0.36)), 0.06),
        add(l.sphere([0.87, 0.76, 5.4], cfg.pick(0.44, 0.52)), 0.06),
        // the drip, and a puddle under it
        add(l.tube(&[[-0.55, -0.85, 2.85], [-0.8, -1.25, 2.1], [-0.85, -1.4, 1.2], [-0.8, -1.3, 0.3]], &[0.4, 0.36, 0.42, 0.45]), 0.1),
        add(l.ell([-0.85, -1.4, 0.15], [0.85, 0.7, 0.3]), 0.12),
    ];
    o.extend(feather(cfg, l.p(1.35, -0.75, 0.55), v(0.25, -0.1, 1.0), v(0.8, -0.6, 0.0), 2.3, 0.55, v(0.35, -0.25, 0.0)));
    o
}

/// The stand: a post with a crossbar on a stepped foot, the feather shield hung on its front.
fn shield_stand(cfg: &Cfg) -> Vec<Op> {
    let top = perch();
    let foot = v(top[0], top[1], H + PAVE - 0.1);
    let r = cfg.pick(0.62, 0.75);
    let m = rot(0.0, 0.0, 8.0);
    let l = Local(foot, m, 1.0);
    let bar = |y: f64| top + m * v(0.0, y, -0.5);
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 0.4], [1.7, 1.7, 0.4], 0.1), 0.06),
        add(l.cuboid([0.0, 0.0, 1.05], [1.15, 1.15, 0.4], 0.1), 0.06),
        add(rod(l.p(0.0, 0.0, 1.0), top - UP * 0.5, r), 0.25),
        add(rod(bar(-1.6), bar(1.6), cfg.pick(0.5, 0.58)), 0.15),
        add(Sphere(bar(-1.65), 0.7), 0.06),
        add(Sphere(bar(1.65), 0.7), 0.06),
    ];
    for i in 0..cfg.choose(4, 2) {
        o.push(add(hoop(top - UP * (1.35 + 0.55 * i as f64), UP, r, cfg.pick(0.28, 0.4)), 0.04)); // cord that holds the bar
    }
    // the shield leans back against the post
    let s = Local(l.p(0.0, -1.55, 8.6), m * rot(-5.0, 0.0, -14.0), 1.0);
    let rim = 2.8;
    o.push(add(s.disc([0.0, 0.45, 0.0], [0.0, -0.25, 0.0], rim, rim, 0.12), 0.05));
    o.push(add(s.cone([0.0, 0.0, 1.0], [0.0, 1.7, 1.2], 0.6, 0.6), 0.2));
    o.push(add(s.cone([0.0, 0.0, -1.2], [0.0, 1.7, -1.2], 0.6, 0.6), 0.2));
    let face = s.dir(0.0, -1.0, 0.0);
    o.push(add(hoop(s.p(0.0, -0.2, 0.0), face, rim - 0.12, cfg.pick(0.3, 0.42)), 0.05));
    // ring of short feathers round a boss with a stepped spiral
    let n = cfg.choose(12, 8);
    for a in round(n, 0.0) {
        let d = |r: f64| [r * a.sin(), -0.2, r * a.cos()];
        let w = 0.95 * TAU * 1.9 / n as f64 / 2.0;
        o.push(add(union![0.1; Ellipsoid(s.p(d(1.85)[0], -0.25, d(1.85)[2]), v(w, 0.36, 0.75), basis_flat(s, a))], 0.04));
        if !cfg.fdm {
            o.push(sub(s.tube(&[[1.4 * a.sin(), -0.63, 1.4 * a.cos()], [2.35 * a.sin(), -0.58, 2.35 * a.cos()]], &[0.09]), 0.03));
        }
    }
    o.push(add(s.disc([0.0, 0.0, 0.0], [0.0, -0.68, 0.0], 1.2, 1.2, 0.12), 0.05));
    let boss = Local(s.p(0.0, -0.7, 0.0), s.r, 0.68);
    o.extend(sign(cfg, &boss, Sign::Star));
    // plumes that hang from the lower rim
    for a in cfg.choose(vec![-48.0, -24.0, 0.0, 24.0, 48.0], vec![-44.0, 0.0, 44.0]) {
        let (n, c) = f64::to_radians(a).sin_cos();
        let q = s.p((rim - 0.3) * n, 0.05, -(rim - 0.3) * c);
        o.extend(feather(cfg, q, s.dir(0.35 * n, 0.0, -1.0), face, 2.7, 0.6, v(0.0, 0.0, 0.0)));
    }
    o
}

/// Axes of a feather that lies on the shield, pointing `a` from its top: across, off the shield, along.
fn basis_flat(s: Local, a: f64) -> M3 {
    basis(s.dir(a.sin(), 0.0, a.cos()), s.dir(0.0, -1.0, 0.0))
}

// ---------------------------------------------------------------- the headdress and its thief

/// Band with bosses, a row of short feathers, the tall plumes, and the one that is on its way out.
fn headdress(cfg: &Cfg) -> Vec<Op> {
    let l = dress();
    let wall = cfg.pick(0.32, 0.42);
    let ring = move |p: V3| {
        let q = l.local(p);
        let (a, b) = ((q[0].hypot(q[1]) - BAND).abs() - wall, q[2].abs() - TALL);
        smax(a, b, 0.15)
    };
    let e = V3::splat(BAND + 1.0);
    let mut o = vec![add(Func(ring, l.c - e, l.c + e), 0.05)];
    let axis = l.dir(0.0, 0.0, 1.0);
    for z in [-TALL + 0.1, TALL - 0.1] {
        o.push(add(hoop(l.p(0.0, 0.0, z), axis, BAND + 0.12, cfg.pick(0.26, 0.4)), 0.05));
    }
    // tall plumes in a fan that leans back a little; the outer ones are shorter, and one is missing
    for deg in cfg.choose(vec![-62.0, -37.0, -12.0, 13.0, 38.0], vec![-62.0, -28.0, 6.0, 38.0]) {
        let (q, out) = socket(deg);
        let t = f64::to_radians(0.55 * deg);
        let len = 6.3 - 1.4 * (deg / 62.0).powi(2);
        let dir = l.dir(t.sin(), 0.1, t.cos());
        let droop = l.dir(0.4 * deg / 62.0, 0.6, 0.0) * 0.7;
        o.extend(feather(cfg, q - out * 0.1, dir, l.dir(0.35 * t.sin(), -1.0, 0.0), len, cfg.pick(0.88, 1.05), droop));
        // eye near the tip
        let c = q + dir * (0.78 * len) + droop * 0.6;
        o.push(add(Ellipsoid(c + l.dir(0.0, -1.0, 0.0) * 0.28, v(0.42, 0.26, 0.6), basis(dir, l.dir(0.0, -1.0, 0.0))), 0.05));
    }
    // short feathers before them
    for deg in cfg.choose(vec![-74.0, -49.0, -24.0, 0.0, 25.0, 50.0], vec![-54.0, -18.0, 18.0, 48.0]) {
        let (q, out) = socket(deg);
        let t = f64::to_radians(0.62 * deg);
        o.extend(feather(cfg, q + out * 0.2, l.dir(t.sin(), -0.08, t.cos()), out, 2.6, cfg.pick(0.62, 0.8), out * 0.35));
    }
    // bosses on the band, a large one in front
    for deg in cfg.choose(vec![-60.0, -38.0, 38.0, 60.0], vec![-52.0, 52.0]) {
        let (q, out) = socket(deg);
        let c = q - axis * (0.5 * TALL);
        o.push(add(Disc(c, c + out * 0.62, 0.42, 0.1), 0.05));
    }
    let (q, out) = socket(0.0);
    let c = q - axis * (0.3 * TALL);
    o.push(add(Disc(c, c + out * 0.7, 1.0, 0.12), 0.06));
    o.extend(sign(cfg, &Local(c + out * 0.72, l.r, 0.6), Sign::Spiral));
    // the stolen plume: the quill is still in the band, the rest in the beak
    let (q, _) = socket(68.0);
    let b = bite();
    let d = (b - q).unit();
    let len = (b - q).len();
    let up = UP.perp(d);
    let root = q + d * (0.24 * len);
    o.push(add(curve(&[q - d * 0.3, mix(q, root, 0.6) + up * 0.1, root + d * 0.8], &[cfg.pick(0.38, 0.52)]), 0.08));
    o.extend(feather(cfg, root, d, v(0.0, -1.0, 0.25), 0.76 * len + 0.75, cfg.pick(0.78, 0.95), up * 0.12));
    o
}

/// Parrot braced on the bar, wings half open, beak shut on the plume. Of its tail there are one feather and two stubs left.
fn parrot(cfg: &Cfg) -> Vec<Op> {
    let l = parrot_frame();
    let tip = cfg.pick(0.32, 0.48);
    let mut o = vec![
        add(union![0.45; l.ell_r([0.0, 0.2, 1.4], [0.95, 0.92, 1.45], rot(-16.0, 0.0, 0.0)), l.ell([0.0, -0.25, 3.05], [0.86, 0.98, 0.9])], 0.08),
        // the hooked upper half of the beak over the plume, the lower half under it
        add(l.tube(&[[0.0, -0.8, 3.25], [0.0, -1.5, 3.4], [0.0, -2.05, 3.1], [0.0, -2.15, 2.6]], &[0.72, 0.62, 0.46, tip]), 0.05),
        add(l.tube(&[[0.0, -0.7, 2.6], [0.0, -1.2, 2.25], [0.0, -1.65, 2.32]], &[0.5, 0.46, tip]), 0.06),
        // the last tail feather, and the stubs
        add(l.tube(&[[0.0, 0.8, 0.5], [0.0, 1.45, -0.8], [0.0, 1.7, -2.3], [0.0, 1.75, -3.6]], &[0.7, 0.6, 0.6, cfg.pick(0.36, 0.52)]), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 0.35, 0.75, 0.5], [s * 0.75, 1.55, -0.45], 0.5, cfg.pick(0.32, 0.48)), 0.1));
        // wing, lifted for balance: the arm and three long feathers
        let (a, e) = ([s * 0.7, 0.2, 2.2], [s * 1.75, 0.75, 2.75]);
        o.push(add(l.cone(a, e, 0.6, 0.45), 0.2));
        for (i, (x, y, z)) in [(1.0, 0.75, 0.75), (0.95, 0.9, 0.15), (0.75, 1.0, -0.45)].into_iter().enumerate() {
            let t = 1.0 - 0.4 * i as f64;
            let q = l.p(a[0] + (e[0] - a[0]) * t, a[1] + (e[1] - a[1]) * t, a[2] + (e[2] - a[2]) * t);
            o.extend(feather(cfg, q, l.dir(s * x, y, z), l.dir(s * -0.4, 1.0, 0.0), 2.5 - 0.2 * i as f64, cfg.pick(0.58, 0.72), UP * -0.3));
        }
        // eye, wide open, and its bare rim
        o.push(add(l.sphere([s * 0.7, -0.62, 3.28], 0.3), 0.03));
        if !cfg.fdm {
            o.push(add(hoop(l.p(s * 0.8, -0.66, 3.28), l.dir(s, -0.25, 0.05), 0.36, 0.13), 0.03));
            o.push(sub(l.sphere([s * 1.0, -0.7, 3.28], 0.13), 0.02));
            for z in [1.0, 1.5] {
                // feathers of the breast
                o.push(sub(l.tube(&[[s * 0.1, -0.78, z], [s * 0.35, -0.72, z - 0.2], [s * 0.6, -0.5, z]], &[0.09]), 0.04));
            }
        }
        for dx in [-0.2, 0.2] {
            let x = s * 0.42 + dx;
            o.push(add(l.tube(&[[x, 0.1, 0.2], [x + 0.4 * dx, -0.5, 0.05], [x + 0.4 * dx, -0.72, -0.5]], &[cfg.pick(0.3, 0.42)]), 0.06)); // toes
        }
    }
    for (y, h) in cfg.choose(vec![(-0.5, 5.1), (-0.05, 4.85), (0.35, 4.3)], vec![(-0.45, 4.9), (0.3, 4.3)]) {
        // crest, raised in anger
        o.push(add(l.tube(&[[0.0, y, 3.6], [0.0, y + 0.2, 0.5 * (3.7 + h)], [0.0, y + 0.75, h]], &[cfg.pick(0.38, 0.55), cfg.pick(0.35, 0.52), tip]), 0.06));
    }
    o
}

// ---------------------------------------------------------------- the woman

type Cloth = Gown<fn(f64, f64) -> f64>;

fn skirt() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.13 * ((8.5 - z) / 6.0).clamp(0.0, 1.0) * (7.0 * a + 0.7 * (2.0 * a).sin()).cos()
    }
    let rows = vec![[1.1, 2.55, 2.35, 0.0, 0.1], [4.5, 2.5, 2.25, 0.0, 0.1], [8.0, 2.45, 2.05, 0.0, 0.1], [10.2, 1.95, 1.65, 0.0, 0.05]];
    Gown { rows, folds, frame: stand() }
}

/// The bodice under the cape.
fn bodice() -> Cloth {
    fn folds(_: f64, _: f64) -> f64 {
        0.0
    }
    let rows = vec![
        [8.4, 2.3, 1.95, 0.0, 0.1],
        [11.0, 1.95, 1.6, 0.0, 0.0],
        [13.4, 2.2, 1.85, 0.0, -0.1],
        [15.0, 2.25, 1.5, 0.0, 0.1],
        [16.2, 1.65, 1.2, 0.0, 0.2],
        [17.0, 1.05, 1.0, 0.0, 0.1],
    ];
    Gown { rows, folds, frame: trunk() }
}

/// Short cape over the back and the shoulders.
fn cape() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.14 * ((15.5 - z) / 3.0).clamp(0.0, 1.0) * (8.0 * a).cos()
    }
    let rows = vec![
        [11.6, 2.95, 2.45, 0.0, 0.6],
        [13.6, 2.95, 2.25, 0.0, 0.5],
        [15.4, 2.85, 1.85, 0.0, 0.35],
        [16.4, 1.9, 1.45, 0.0, 0.3],
        [17.1, 1.25, 1.2, 0.0, 0.2],
    ];
    Gown { rows, folds, frame: trunk() }
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (stand(), trunk(), head_frame());
    let (k, g, c) = (skirt(), bodice(), cape());
    let mut o = Vec::new();
    for x in [-1.0, 1.0] {
        o.extend(sandal(cfg, b.p(1.2 * x, -1.15, 1.15), b.dir(0.22 * x, -1.0, 0.0), UP, x, 1.0));
        o.push(add(Cone(b.p(1.2 * x, -1.15, 1.1), b.p(1.0 * x, -0.2, 4.0), 0.62, 1.0), 0.15));
    }
    // the wrapped skirt: two borders with a stepped line between them, and the edge that comes round to the front
    let cord = cfg.pick(0.24, 0.42);
    let mut late = Vec::new();
    for z in cfg.choose(vec![1.45, 3.35], vec![1.6]) {
        late.push(add(k.band(-180.0, 180.0, z, 0.0, cord), 0.05));
    }
    let n = cfg.choose(26, 16);
    for i in 0..n {
        let a = |i: usize| 360.0 * i as f64 / n as f64;
        let z = |i: usize| if i % 2 == 0 { 1.95 } else { 2.85 };
        late.push(add(rod(k.on(a(i), z(i), 0.0).0, k.on(a(i + 1), z(i + 1), 0.0).0, cfg.pick(0.21, 0.4)), 0.04));
    }
    let edge = [(20.0, 9.2), (24.0, 7.0), (27.0, 4.5), (30.0, 1.4)];
    late.push(add(curve(&k.line(&edge, 0.08), &[cfg.pick(0.32, 0.45)]), 0.08));
    // sash, knotted at her right hip
    for z in [8.9, 9.6] {
        late.push(add(k.band(-180.0, 180.0, z, 0.12, cfg.pick(0.44, 0.52)), 0.08));
    }
    let knot = k.on(-48.0, 9.2, 0.45).0;
    late.push(add(Sphere(knot, 0.72), 0.12));
    for (da, dz) in [(-9.0, -3.0), (7.0, -3.6)] {
        late.push(add(curve(&[knot, k.on(-48.0 + 0.6 * da, 9.2 + 0.5 * dz, 0.45).0, k.on(-48.0 + da, 9.2 + dz, 0.25).0], &[0.42, 0.46, 0.55]), 0.08));
    }
    o.push(add(k, 0.1));
    o.push(add(Cone(t.p(0.0, 0.15, 16.2), l.p(0.0, 0.4, -1.2), 1.02, 0.95), 0.25));
    o.push(add(g, 0.12));
    // the cape is open in front
    let (lo, hi) = c.bbox();
    let cut = move |p: V3| {
        let q = t.local(p);
        let a = q[0].atan2(-q[1]).abs();
        // open 50 degrees to each side, less at the neck
        let half = f64::to_radians(interp(q[2], &[(11.6, 58.0), (15.0, 48.0), (17.0, 22.0)]));
        smax(cape().at(p), (half - a) * q[0].hypot(q[1]) * 0.8, 0.2)
    };
    o.push(add(Func(cut, lo, hi), 0.1));
    // its hem and collar are feathers
    let hem = cfg.choose(11, 7);
    for a in linspace(68.0, 292.0, hem) {
        let (q, n) = c.on(a, 12.3, -0.1);
        o.extend(feather(cfg, q, UP * -1.0 + n * 0.12, n, 2.2, cfg.pick(0.68, 0.95), n * -0.1));
    }
    for a in linspace(76.0, 284.0, cfg.choose(10, 6)) {
        let (q, n) = c.on(a, 14.4, 0.0);
        o.extend(feather(cfg, q, UP * -1.0 + n * 0.1, n, 1.9, cfg.pick(0.6, 0.85), n * -0.1));
    }
    // beads: two rows and a pendant
    let g = bodice();
    for (z, sag, n) in cfg.choose(vec![(16.35, 0.7, 15), (15.8, 1.1, 17)], vec![(16.1, 0.9, 9)]) {
        for a in linspace(-88.0, 88.0, n) {
            o.push(add(Sphere(g.on(a, z - sag * a.to_radians().cos(), 0.12).0, cfg.pick(0.3, 0.46)), 0.04));
        }
    }
    o.push(add(Ellipsoid(g.on(0.0, 14.1, 0.12).0, v(0.5, 0.36, 0.6), t.r), 0.05));
    o.extend(late);
    o
}

/// Her arms; the hands carry the band from below, the thumbs in front.
fn arms(cfg: &Cfg) -> Vec<Op> {
    let l = dress();
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let c = l.p(s * BAND, 0.1, -0.1);
        let axis = l.dir(0.0, -s, 0.0);
        let sh = shoulder(s);
        let out = (UP * -0.8 + l.dir(s * 0.55, 0.0, 0.0)).perp(axis);
        let rh = cfg.pick(0.62, 0.72);
        let (e, w) = two_bone(sh, c + out * (rh + 0.95) + (sh - c).unit() * 0.35, 4.3, 4.1, trunk().dir(if s < 0.0 { -0.6 } else { 0.7 }, 0.0, -1.0));
        o.extend(bare_arm(cfg, [sh, e, w], 0.98, 0.35));
        o.push(add(Cone(w, c + out * (rh + 0.4), 0.58, 0.6), 0.18));
        o.extend(grip(cfg, c, axis, out, rh, 0.95, s));
        // band round the upper arm
        o.push(add(hoop(mix(sh, e, 0.62), e - sh, 0.98, cfg.pick(0.28, 0.42)), 0.05));
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let who = Woman {
        look: (0.12, 0.05),
        brows: [0.02, 0.3],
        nose: (0.52, 0.28),
        broad: 1.0,
        mouth: [[-0.55, -1.98, -1.22], [-0.2, -2.12, -1.3], [0.2, -2.12, -1.33], [0.5, -2.0, -1.45]],
    };
    let mut o = woman(cfg, &l, &who);
    o.extend(ear_spools(cfg, &l, 1.95));
    // hair wound into a bun at the back of the crown
    let bun = Local(l.p(0.0, 1.75, 1.55), l.r * rot(-48.0, 0.0, 0.0), l.s);
    o.push(add(bun.ell([0.0, 0.0, 0.2], [1.35, 1.35, 1.05]), 0.15));
    let coil: Vec<[f64; 3]> = linspace(0.0, 2.25 * TAU, 28).map(|a| { let r = 1.3 - 0.075 * a; [r * a.cos(), r * a.sin(), 0.25 + 0.075 * a] }).collect();
    o.push(add(bun.tube(&coil, &[cfg.pick(0.34, 0.46)]), 0.05));
    o.push(add(hoop(bun.p(0.0, 0.0, -0.3), bun.r.0[2], 1.3, cfg.pick(0.3, 0.42)), 0.06));
    // the bone needle through it, the thread still in its eye
    let r = cfg.r_haft(0.36);
    let (a, b) = (bun.p(-2.7, 0.15, 0.1), bun.p(2.6, -0.15, 0.75));
    o.push(add(Cone(a, b, r, r + 0.06), 0.06));
    let eye = b + (b - a).unit() * 0.35;
    o.push(add(Ellipsoid(eye, v(cfg.pick(0.36, 0.48), 0.52, 0.72), basis(b - a, UP)), 0.06));
    if !cfg.fdm {
        o.push(sub(rod(eye - bun.r.0[2] * 0.8, eye + bun.r.0[2] * 0.8, 0.16), 0.03));
    }
    let c = cape();
    let on_cape = c.on(128.0, 14.6, 0.05).0;
    o.push(add(curve(&[eye, l.p(2.3, 2.2, 0.0), mix(l.p(2.0, 2.3, -1.6), on_cape, 0.4), on_cape], &[cfg.pick(0.3, 0.46)]), 0.08));
    // two small feathers behind the right ear
    for (x, z) in cfg.choose(vec![(-0.5, 1.0), (-0.95, 0.6)], vec![(-0.7, 0.8)]) {
        o.extend(feather(cfg, l.p(-1.6, 0.6, 0.6), l.dir(x, 0.55, z), l.dir(-0.6, -1.0, 0.0), 2.4, 0.55, UP * -0.3));
    }
    o
}

/// Feathers that fell on the paving.
fn fallen(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (x, y, deg) in [(0.3, -5.0, 25.0), (5.0, -5.2, -65.0), (3.3, 4.6, 100.0), (-7.6, -1.6, 200.0)] {
        let (s, c) = f64::to_radians(deg).sin_cos();
        o.extend(feather(cfg, at(x, y, PAVE + 0.12), v(c, s, 0.05), UP, 2.4, 0.62, UP * 0.15));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = plaza(cfg);
    ops.extend(fallen(cfg));
    ops.extend(tray(cfg));
    ops.extend(glue_pot(cfg));
    ops.extend(shield_stand(cfg));
    ops.extend(clothes(cfg));
    ops.extend(head(cfg));
    ops.extend(headdress(cfg));
    ops.extend(arms(cfg));
    ops.extend(parrot(cfg));
    let crown = head_frame().p(0.0, 0.05, 2.3)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
