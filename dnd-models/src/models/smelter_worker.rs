//! Smelter Worker (#1773), dwarf, Medium NPC, 25 mm base: he drives the bar into the taphole and turns his face from the heat, what
//! is left of his beard in a leather bag. The iron runs into the molds, except the last: a newt has taken it for a bathtub.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::rustic::apron;
use crate::kits::sculpt::courses;
use crate::kits::steppe_folk::reach;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Packed ash of the floor over the base top.
const FLOOR: f64 = 0.5;
const ARM: (f64, f64) = (3.4, 3.3);
/// Front of the furnace in its frame, middle and radius of the arch, height of the wall.
const FRONT: f64 = 5.8;
const ARCH: (f64, f64, f64) = (0.2, 3.5, 2.1);
const WALL: f64 = 13.2;

// ---------------------------------------------------------------- frames

/// The furnace stands beyond x = FRONT and opens toward -x.
fn furnace() -> Local {
    Local(at(0.0, 0.0, 0.0), rot(0.0, 0.0, 28.0), 1.0)
}
/// Trunk from the pelvis up, leaning on the bar.
fn trunk() -> Local {
    Local(at(-2.5, 3.1, 6.6), rot(0.0, 0.0, -18.0) * rot(10.0, 6.0, 0.0), 1.0)
}
/// Head turned away from the furnace.
fn head_frame() -> Local {
    Local(trunk().p(-0.2, -0.7, 8.6), rot(0.0, 0.0, -44.0) * rot(6.0, -7.0, 0.0), 1.1)
}
/// The tap bar: where it enters the furnace, and its direction from there to the butt.
fn bar() -> (V3, V3) {
    (furnace().p(FRONT, ARCH.0, 4.2), (furnace().dir(-1.0, 0.0, 0.0) + UP * 0.4).unit())
}
/// Row of molds, their long sides along y.
fn molds() -> Local {
    Local(at(-3.0, -7.3, FLOOR), rot(0.0, 0.0, -10.0), 1.0)
}
const MOLDS: [f64; 3] = [-2.35, 0.0, 2.35];
/// Half sizes of a mold.
const MOLD: [f64; 3] = [1.2, 2.0, 0.75];

// ---------------------------------------------------------------- base

fn floor(cfg: &Cfg) -> Op {
    let (big, small) = (Noise2::new(2.4, 1773), Noise2::new(0.7, 1774));
    let fine = cfg.pick(0.1, 0.03);
    ground(base_dims(DIAM).2, 1.1, move |x, y| FLOOR + 0.12 * big.at(x, y) + fine * small.at(x, y))
}

/// Corner of the furnace: courses of stone, an arch, the clay wall in it with the taphole, fire.
fn hearth(cfg: &Cfg) -> Vec<Op> {
    let l = furnace();
    let wall = move |p: V3| {
        let q = l.local(p);
        let (dx, dy, dr) = (FRONT + 0.035 * q[2] - q[0], (q[1] - 0.4).abs() - 4.5 + 0.03 * q[2], p[0].hypot(p[1]) - 11.2);
        let u = if dr > dx.max(dy) { 11.0 * q[1].atan2(q[0]) } else if dx > dy { q[1] } else { q[0] };
        let side = smax(smax(dx, dy, 0.5), dr, 0.4) - courses(u, q[2], 1.32, 2.4);
        // the wall is broken off in steps toward the back
        let top = WALL - 1.32 * ((q[1] + 1.0) / 2.4).floor().clamp(0.0, 2.0);
        smax(side, q[2] - top, 0.2) * 0.75
    };
    let mut o = vec![add(Func(wall, at(1.5, -3.5, -0.6), at(12.3, 12.3, WALL + 0.4)), 0.08)];
    let (y, z, r) = ARCH;
    o.push(sub(union![0.2; l.cone([FRONT - 1.5, y, z], [FRONT + 1.6, y, z], r, r * 0.9), l.cuboid([FRONT, y, 1.6], [2.0, 0.92 * r, 1.4], 0.3)], 0.12));
    // wedge stones of the arch
    let n = cfg.choose(9, 7);
    for a in linspace(-90.0, 90.0, n) {
        let (s, c) = f64::to_radians(a).sin_cos();
        let k = r + 0.62;
        let big = if a.abs() < 1.0 { 1.25 } else { 1.0 };
        let half = 0.46 * std::f64::consts::PI * k / (n - 1) as f64;
        o.push(add(l.cuboid_r([FRONT - 0.05, y + k * s, z + k * c], [0.55 * big, half, 0.68 * big], 0.14, rot(-a, 0.0, 0.0)), 0.04));
    }
    for s in SIDES {
        o.push(add(l.cuboid([FRONT - 0.05, y + s * (r + 0.62), 0.5 * z - 0.3], [0.5, 0.6, 0.5 * z - 0.35], 0.14), 0.04));
    }
    // iron band with bolts over the arch
    o.push(add(l.cuboid([FRONT + 0.15, 0.4, 7.7], [0.35, 4.6, 0.45], 0.12), 0.05));
    for y in cfg.choose(vec![-3.4, -1.5, 0.4, 2.3, 4.2], vec![-3.0, 0.4, 3.8]) {
        o.push(add(l.sphere([FRONT - 0.22, y, 7.7], cfg.pick(0.32, 0.45)), 0.04));
    }
    // fire round the bar, licking over the arch
    for (dy, h, k, r) in [(-1.35, 3.6, 0.7, 0.62), (1.4, 4.4, 0.9, 0.66), (-0.5, 2.6, 0.4, 0.5)] {
        o.push(tongue(cfg, l.p(FRONT + 0.7, y + dy, 2.4), l.dir(-1.0, 0.15 * dy, 0.0) * k, h, r));
    }
    o
}

/// Middle line of the molten iron, from the arch to the first mold.
fn stream() -> Vec<V3> {
    let l = furnace();
    let m = molds();
    let end = m.p(MOLDS[2] + 0.2, -0.1, 0.0);
    let mut p = vec![l.p(FRONT + 1.6, ARCH.0, FLOOR), l.p(FRONT - 0.6, ARCH.0 - 0.3, FLOOR)];
    p.extend([at(3.9, -0.4, FLOOR), at(3.9, -3.4, FLOOR), at(2.4, -6.3, FLOOR), end]);
    spline(&p, 6)
}

/// Channel between clay banks, the iron in it with a crust that wrinkles.
fn channel(cfg: &Cfg) -> Vec<Op> {
    let p = stream();
    let n = p.len();
    let mut o = vec![
        // out of the taphole
        add(curve(&[furnace().p(FRONT + 1.4, ARCH.0, 3.4), furnace().p(FRONT + 0.4, ARCH.0, 2.4), furnace().p(FRONT - 0.2, ARCH.0 - 0.1, FLOOR)], &[0.7, 0.62, 0.85]), 0.15),
        add(crate::sdf::Tube::new(&p.iter().map(|&q| q - UP * 0.3).collect::<Vec<_>>(), &vec![0.72; n], true), 0.1),
    ];
    for s in SIDES {
        let bank: Vec<V3> = (3..n - 5)
            .map(|i| {
                let d = (p[i + 1] - p[i - 1]).unit();
                p[i] + d.cross(UP) * (s * 1.12) + UP * (0.08 + 0.08 * (1.7 * i as f64 + s).sin())
            })
            .collect();
        o.push(add(crate::sdf::Tube::new(&bank, &vec![0.52; bank.len()], true), 0.12));
    }
    if !cfg.fdm {
        for i in (6..n - 4).step_by(2) {
            let d = (p[i + 1] - p[i - 1]).unit();
            let c = d.cross(UP);
            o.push(add(curve(&[p[i] - c * 0.5 + UP * 0.32, p[i] + d * 0.4 + UP * 0.42, p[i] + c * 0.5 + UP * 0.32], &[0.13]), 0.08));
        }
    }
    o
}

/// Three molds: one full, one filling, and the bathtub.
fn ingots(cfg: &Cfg) -> Vec<Op> {
    let l = molds();
    let [w, len, h] = MOLD;
    let wall = cfg.pick(0.36, 0.48);
    let mut o = Vec::new();
    for (i, x) in MOLDS.into_iter().enumerate() {
        o.push(add(l.cuboid([x, 0.0, 0.5 * h], [w, len, 0.5 * h + 0.35], 0.14), 0.05));
        o.push(sub(l.cuboid([x, 0.0, h + 0.35], [w - wall, len - wall, 0.62], 0.12), 0.05));
        // level of the iron
        if i > 0 {
            o.push(add(l.cuboid([x, 0.0, 0.5 * h], [w - 0.2, len - 0.2, [0.0, 0.3, 0.52][i] + 0.1], 0.1), 0.03));
        }
        // lugs to lift it by
        for s in SIDES {
            if i > 0 || s < 0.0 {
                o.push(add(l.cone([x - 0.35, s * (len + 0.15), 0.55], [x + 0.35, s * (len + 0.15), 0.55], cfg.pick(0.3, 0.45), cfg.pick(0.3, 0.45)), 0.08));
            }
        }
    }
    // the iron runs over from the first mold into the second
    o.push(add(curve(&[l.p(MOLDS[2] - 0.4, 0.5, 0.75), l.p(0.5 * MOLDS[2], 0.5, 1.12), l.p(0.4, 0.5, 0.6)], &[0.42]), 0.08));
    // two finished ingots, crossed
    for (z, turn) in [(FLOOR + 0.45, 24.0), (FLOOR + 1.35, 78.0)] {
        let q = Local(at(-9.0, -2.6, z), rot(0.0, 0.0, turn), 1.0);
        o.push(add(union![0.12; q.cuboid([0.0, 0.0, -0.1], [0.72, 1.6, 0.36], 0.12), q.cuboid([0.0, 0.0, 0.2], [0.55, 1.42, 0.3], 0.12)], 0.04));
        if !cfg.fdm {
            o.push(sub(hoop(q.p(0.0, 0.0, 0.52), UP, 0.32, 0.09), 0.02)); // stamp
        }
    }
    o
}

/// Newt on its back in the mold, elbows on the rim, tail over the foot end.
fn newt(cfg: &Cfg) -> Vec<Op> {
    let m = molds();
    let len = MOLD[1];
    let l = Local(m.p(MOLDS[0], 0.0, 0.0), m.r, 1.0);
    let mut o = vec![
        // belly up, the head laid back on the front rim
        add(l.tube(&[[0.0, 1.3, 0.75], [0.0, 0.5, 0.95], [0.0, -0.6, 1.1], [0.0, -1.35, 1.5]], &[0.5, 0.68, 0.62, 0.45]), 0.08),
        add(union![0.2; l.ell([0.0, -1.95, 1.95], [0.62, 0.72, 0.48]), l.ell([0.0, -1.55, 2.2], [0.5, 0.42, 0.36])], 0.1),
        add(l.tube(&[[0.0, 1.3, 0.8], [0.1, len, 1.45], [0.3, len + 0.75, 1.0], [0.8, len + 1.15, 0.35], [1.5, len + 1.1, 0.1]], &[0.45, 0.4, 0.36, 0.34, cfg.pick(0.27, 0.45)]), 0.08),
    ];
    let r = cfg.pick(0.28, 0.44);
    for s in SIDES {
        o.push(add(l.tube(&[[s * 0.35, -0.95, 1.3], [s * 0.95, -0.85, 1.55], [s * 1.35, -0.55, 1.3]], &[r]), 0.06));
        // toes, spread on the edge
        for a in cfg.choose(vec![-40.0, 0.0, 40.0], vec![0.0]) {
            let (n, c) = f64::to_radians(a).sin_cos();
            o.push(add(l.cone([s * 1.3, -0.55, 1.28], [s * (1.3 + 0.42 * c), -0.55 + 0.42 * n, 1.05], cfg.pick(0.2, 0.42), cfg.pick(0.2, 0.4)), 0.04));
        }
        // knee out of the bath
        o.push(add(l.tube(&[[s * 0.35, 0.95, 0.9], [s * 0.55, 0.75, 1.6], [s * 0.6, 1.25, 0.95]], &[r]), 0.06));
        o.push(add(l.sphere([s * 0.42, -1.75, 2.42], cfg.pick(0.24, 0.36)), 0.04)); // eye
    }
    if !cfg.fdm {
        o.push(sub(l.tube(&[[-0.55, -1.95, 1.9], [-0.35, -2.45, 1.95], [0.0, -2.66, 1.92], [0.35, -2.45, 1.95], [0.55, -1.95, 1.9]], &[0.08]), 0.02));
        for y in [-0.3, 0.1, 0.5] {
            o.push(sub(l.tube(&[[-0.4, y, 1.55], [0.0, y - 0.05, 1.72], [0.4, y, 1.55]], &[0.07]), 0.03));
        }
    }
    o
}

/// Lumps of slag, full of bubbles, and the tongs against the side of the furnace.
fn litter(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, (x, y, r)) in [(6.9, -6.3, 1.6), (8.8, -4.4, 1.1), (4.9, -8.2, 0.9), (-9.6, 2.6, 1.0)].into_iter().enumerate() {
        let c = at(x, y, FLOOR + 0.4 * r);
        o.push(add(boulder(c, v(1.1 * r, r, 0.85 * r), rot(0.0, 0.0, 61.0 * i as f64), 73 + i as u64), 0.1));
        for (j, a) in round(cfg.choose(5, 3), i as f64).enumerate() {
            let k = 0.35 + 0.35 * (j % 2) as f64;
            let q = c + v(a.cos() * k, a.sin() * k, 0.85 - 0.3 * k) * r;
            o.push(sub(Sphere(q, 0.24 * r + 0.08), 0.06));
        }
    }
    let l = furnace();
    let r = cfg.pick(0.38, 0.5);
    let (foot, top) = ([7.6, -5.7, FLOOR], [7.4, -4.0, 8.8]);
    let q = |t: f64, x: f64| {
        let m = mix(V3(foot), V3(top), t);
        l.p(m[0] + x, m[1], m[2])
    };
    for s in SIDES {
        // handle, rivet, jaw
        o.push(add(curve(&[q(0.0, 0.85 * s), q(0.35, 0.6 * s), q(0.68, 0.1 * s), q(0.8, -0.62 * s), q(0.92, -0.6 * s), q(1.0, -0.15 * s)], &[r]), 0.05));
    }
    o.push(add(Ellipsoid(q(0.69, 0.0), v(0.62, 0.62, 0.62), M3::ID), 0.05));
    o
}

// ---------------------------------------------------------------- the worker

fn tap_bar(cfg: &Cfg) -> Vec<Op> {
    let (m, d) = bar();
    let r = cfg.r_haft(0.5);
    let e = m + d * 13.4;
    let side = d.cross(UP).unit();
    vec![
        add(Cone(m - d * 1.7, e, r, r), 0.05),
        // cross handle at the butt
        add(Cone(e - side * 1.0, e + side * 1.0, r * 0.95, r * 0.95), 0.06),
        add(hoop(m + d * 3.0, d, r + 0.05, cfg.pick(0.26, 0.4)), 0.04),
    ]
}

fn legs(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = vec![add(t.ell([0.0, 0.0, -0.1], [2.9, 2.45, 1.7]), 0.1)];
    // the left one braced toward the furnace
    for (s, foot, toe) in [(-1.0, at(-5.0, 4.4, FLOOR + 1.22), v(-0.55, -1.0, 0.0)), (1.0, at(0.3, 3.3, FLOOR + 1.22), v(0.35, -1.0, 0.0))] {
        let (k, a) = two_bone(t.p(s * 1.5, 0.0, -0.3), foot, 2.95, 2.9, toe + UP * 0.1);
        let d = (a - k).unit();
        o.push(add(union![0.5; Cone(t.p(s * 1.5, 0.0, -0.3), k, 1.75, 1.45), Cone(k, a, 1.4, 1.1)], 0.3));
        // leather spats against the sparks
        o.push(add(Cone(mix(k, a, 0.45), a - UP * 0.2, 1.4, 1.5), 0.06));
        o.push(add(hoop(mix(k, a, 0.42), d, 1.38, cfg.pick(0.34, 0.45)), 0.06));
        o.extend(shoe(a, toe, 1.1));
    }
    o
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let shirt = Gown {
        rows: vec![[-0.9, 3.05, 2.55, 0.0, 0.0], [1.1, 3.1, 2.6, 0.0, 0.0], [3.0, 3.4, 2.6, 0.0, 0.0], [4.7, 3.4, 2.25, 0.0, 0.1], [5.9, 2.4, 1.75, 0.0, 0.1], [6.8, 1.5, 1.4, 0.0, -0.1]],
        folds: |a: f64, z: f64| 0.09 * ((3.2 - z) / 2.0).clamp(0.0, 1.0) * (10.0 * a + 1.5 * (2.0 * a).sin()).cos(),
        frame: t,
    };
    let front = Gown {
        rows: vec![[-4.6, 3.7, 3.35, 0.0, 0.0], [-1.5, 3.55, 3.1, 0.0, 0.0], [1.1, 3.4, 2.9, 0.0, 0.0], [3.0, 3.7, 2.9, 0.0, 0.0], [4.8, 3.6, 2.5, 0.0, 0.1]],
        folds: |a: f64, z: f64| 0.12 * ((0.5 - z) / 3.0).clamp(0.0, 1.0) * (8.0 * a).cos(),
        frame: t,
    };
    let mut trim = Vec::new();
    // burn holes in the apron
    let holes: Vec<Op> = cfg
        .choose(vec![(-14.0, -2.6, 0.34), (17.0, -1.2, 0.26), (6.0, -3.4, 0.24), (-24.0, 0.2, 0.22)], vec![(-14.0, -2.4, 0.4)])
        .into_iter()
        .map(|(a, z, r)| sub(Sphere(front.on(a, z, 0.0).0, r), 0.04))
        .collect();
    trim.extend(apron(cfg, front, &[(-4.6, 2.7), (1.0, 2.5), (3.0, 1.95), (4.8, 1.4)]));
    trim.extend(holes);
    let r = cfg.pick(0.36, 0.48);
    trim.push(add(shirt.band(-180.0, 180.0, 1.1, 0.35, cfg.pick(0.42, 0.52)), 0.1));
    for s in SIDES {
        trim.push(add(t.tube(&[[s * 1.35, -2.3, 4.7], [s * 1.75, -0.9, 6.25], [s * 1.5, 0.9, 6.1], [s * 0.4, 2.2, 4.4], [-s * 1.0, 2.7, 2.6], [-s * 1.7, 2.4, 1.1]], &[r]), 0.12));
    }
    // water flask at the left hip: a gourd on a cord, its stopper tied on
    let (q, n) = shirt.on(100.0, 0.9, 0.75);
    trim.push(add(union![0.35; Ellipsoid(q - UP * 2.1 + n * 0.25, v(1.0, 1.0, 1.05), M3::ID), Sphere(q - UP * 0.75 + n * 0.1, 0.62)], 0.08));
    trim.push(add(Cone(q - UP * 0.4, q + UP * 0.55, 0.34, cfg.pick(0.3, 0.45)), 0.05));
    trim.push(add(hoop(q - UP * 1.2 + n * 0.15, UP, 0.62, cfg.pick(0.27, 0.4)), 0.05));
    trim.push(add(Cone(q - UP * 1.2 - n * 0.4, q - n * 0.5 + UP * 0.2, cfg.pick(0.3, 0.45), cfg.pick(0.3, 0.45)), 0.06));
    let mut o = vec![add(t.cone([-2.7, 0.1, 4.7], [2.7, 0.1, 4.7], 1.55, 1.55), 0.4), add(shirt, 0.35)];
    o.extend(trim);
    o
}

/// Shirt sleeves in gauntlets that reach to the elbow.
fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let (m, d) = bar();
    let r = cfg.r_haft(0.5);
    let mut o = Vec::new();
    // both hands over the bar, the thumbs toward each other
    for (s, along, pole) in [(1.0, 4.9, v(0.75, -0.7, -0.2)), (-1.0, 11.0, v(-1.0, 0.1, -0.4))] {
        let (sh, c) = (t.p(s * 3.2, 0.0, 4.7), m + d * along);
        let (e, w, out) = reach(sh, c, d, r + 0.1, pole, ARM);
        let u = (w - e).unit();
        o.push(add(union![0.4; Sphere(sh, 1.55), Cone(sh, e, 1.5, 1.25), Cone(e, w, 1.2, 0.8)], 0.35));
        o.push(add(hoop(mix(sh, e, 0.62), e - sh, 1.35, cfg.pick(0.32, 0.42)), 0.15)); // fold of the sleeve
        // cuff, open toward the elbow, a seam and a strap
        let cuff = mix(e, w, 0.12);
        o.push(add(Cone(cuff, w, 1.5, 0.98), 0.05));
        o.push(add(hoop(cuff, u, 1.45, cfg.pick(0.34, 0.45)), 0.05));
        o.push(add(hoop(mix(e, w, 0.78), u, 1.06, cfg.pick(0.29, 0.42)), 0.05));
        o.push(add(Cone(w, c + out * (r + 0.45), 0.95, 0.72), 0.2));
        o.extend(grip(cfg, c, d, out, r, 1.25, s));
    }
    o
}

/// Leather cap with a plate of dark glass before the eyes; under it the nose, clenched teeth, a singed mustache; the beard bag.
fn head(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let thin = |r: f64, f: f64| cfg.pick(r, f);
    let mut o = vec![add(Cone(t.p(0.0, 0.1, 5.8), l.p(0.0, 0.4, -1.0), 1.65, 1.5), 0.3)];
    o.extend(face(cfg, &l, Mouth::Grit, (0.0, 0.0), (0.75, 0.68), 0.0));
    // cap down to the nape, with seams and a button
    let cap = |a: f64, b: f64| l.p(2.08 * b.sin() * a.sin(), 0.15 - 2.25 * b.sin() * a.cos(), 0.55 + 2.2 * b.cos());
    o.push(add(union![0.3; l.ell([0.0, 0.15, 0.55], [2.08, 2.25, 2.2]), l.ell([0.0, 1.35, -0.9], [1.75, 0.95, 1.6])], 0.05));
    for a in round(cfg.choose(6, 4), 0.52) {
        let seam: Vec<V3> = linspace(0.2, 1.35, 6).map(|b| cap(a, b)).collect();
        o.push(add(curve(&seam, &[thin(0.2, 0.32)]), 0.08));
    }
    o.push(add(Sphere(l.p(0.0, 0.15, 2.8), 0.4), 0.06));
    // the visor
    let (zc, half, th) = (0.55, 0.92, cfg.pick(0.3, 0.42));
    let (rx, ry) = (2.45, 2.62);
    let k = l;
    let plate = move |p: V3| {
        let q = k.local(p);
        let a = q[0].atan2(-q[1]).abs();
        let e = 1.0 / (a.sin() / rx).hypot(a.cos() / ry);
        let r = q[0].hypot(q[1]);
        smax(smax((r - e).abs() - th, (q[2] - zc).abs() - half, 0.12), (a - 1.25) * r, 0.12) * 0.85 * k.s
    };
    let (c, e) = (l.p(0.0, -1.2, zc), V3::splat(4.0));
    o.push(add(Func(plate, c - e, c + e), 0.03));
    let edge = |deg: f64, z: f64| {
        let a = f64::to_radians(deg);
        let e = 1.0 / (a.sin() / rx).hypot(a.cos() / ry) + 0.15;
        l.p(e * a.sin(), -e * a.cos(), z)
    };
    let mut frame: Vec<V3> = linspace(-70.0, 70.0, 13).map(|a| edge(a, zc + half)).collect();
    frame.extend(linspace(70.0, -70.0, 13).map(|a| edge(a, zc - half)));
    frame.push(frame[0]);
    for w in frame.windows(2) {
        o.push(add(Cone(w[0], w[1], thin(0.3, 0.42), thin(0.3, 0.42)), 0.03));
    }
    if !cfg.fdm {
        // glint of the fire in the glass
        for z in [0.25, 0.75] {
            o.push(sub(Cone(edge(20.0, z) + l.dir(0.35, -1.0, 0.0) * 0.12, edge(38.0, z + 0.45) + l.dir(0.6, -0.8, 0.0) * 0.12, 0.09, 0.09), 0.03));
        }
    }
    for s in SIDES {
        // hinges, and the thongs of the bag that go up to them
        o.push(add(l.disc([s * 1.7, -0.45, 0.6], [s * 2.72, -0.6, 0.6], 0.62, 0.55, 0.12), 0.05));
        o.push(add(l.tube(&[[s * 2.25, -0.45, 0.2], [s * 2.05, -0.9, -1.0], [s * 1.45, -1.45, -1.95]], &[thin(0.3, 0.42)]), 0.08));
        // mustache: short, the ends frizzled
        o.push(add(l.tube(&[[s * 0.18, -2.55, -0.98], [s * 0.85, -2.35, -1.05], [s * 1.4, -1.95, -1.35], [s * 1.75, -1.95, -1.15], [s * 1.7, -2.1, -0.8]], &[thin(0.32, 0.4), 0.42, 0.36, 0.3, thin(0.25, 0.4)]), 0.06));
    }
    // the bag: a drawstring under the lip, a seam, a patch
    o.push(add(union![0.5; l.ell([0.0, -1.45, -2.2], [1.35, 0.95, 0.65]), l.ell([0.0, -1.85, -3.5], [1.3, 1.0, 1.35])], 0.15));
    let mouth: Vec<V3> = linspace(-2.2, 2.2, 13).map(|a: f64| l.p(1.42 * a.sin(), -1.42 - 1.0 * a.cos(), -1.98)).collect();
    o.push(add(curve(&mouth, &[thin(0.3, 0.42)]), 0.08));
    o.push(sub(curve(&[l.p(0.0, -2.5, -2.4), l.p(0.0, -2.92, -3.4), l.p(0.0, -2.6, -4.5)], &[thin(0.12, 0.16)]), 0.06));
    if !cfg.fdm {
        for z in [-2.7, -3.15, -3.6, -4.05] {
            let y = -1.85 - 1.0 * (1.0 - ((z + 3.5) / 1.35f64).powi(2)).max(0.0).sqrt();
            o.push(add(l.cone([-0.3, y + 0.02, z], [0.3, y + 0.02, z - 0.08], 0.12, 0.12), 0.03));
        }
    }
    // it has burned through at the bottom: what is left of the beard sticks out in frizzy ends
    for (x, z, turn) in cfg.choose(vec![(-0.55, -5.4, -0.5), (0.0, -5.6, 0.4), (0.5, -5.3, 0.55)], vec![(-0.35, -5.3, -0.4), (0.4, -5.4, 0.4)]) {
        o.push(add(l.tube(&[[0.6 * x, -1.9, -4.5], [x, -2.05, -5.0], [x + 0.6 * turn, -2.3, 0.5 * (z - 5.0)], [x + 0.2 * turn, -2.45, z]], &[0.36, 0.34, thin(0.3, 0.45), thin(0.26, 0.45)]), 0.08));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor(cfg)];
    ops.extend(hearth(cfg));
    ops.extend(channel(cfg));
    ops.extend(ingots(cfg));
    ops.extend(newt(cfg));
    ops.extend(litter(cfg));
    ops.extend(legs(cfg));
    ops.extend(clothes(cfg));
    ops.extend(head(cfg));
    ops.extend(tap_bar(cfg));
    ops.extend(arms(cfg));
    let crown = head_frame().p(0.0, 0.15, 3.2)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
