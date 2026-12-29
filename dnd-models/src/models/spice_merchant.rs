//! Spice Merchant (#1748), tabaxi, Medium NPC, 25 mm base: she leans over her baskets and blows a pinch of powder off her palm
//! for the customer to smell. The customer is a mouse on the front heap, and all of it lands on its head.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::desert_folk::{bracelets, sash, wide_arm, Headcloth};
use crate::kits::folk::*;
use crate::kits::person::open_hand;
use crate::kits::rustic::{basket, Hold};
use crate::kits::temple_folk::{paved, PAVE};
use crate::models::tabaxi_rogue::cat_head_ops;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;

// ---------------------------------------------------------------- frames

/// As she stands behind the baskets: -Y ahead of her, x > 0 her left; z counts from the soles.
fn stand() -> Local {
    Local(at(0.6, 4.2, PAVE), M3::ID, 1.0)
}
/// Trunk from the hips, bent forward over the wares.
fn trunk() -> Local {
    Local(stand().p(0.0, 0.3, 8.8), rot(26.0, 0.0, 8.0), 1.0)
}
/// The head stays level; she looks down at the customer.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.6, 10.4), rot(0.0, 0.0, -4.0) * rot(9.0, -5.0, 0.0), 1.12)
}
fn shoulder(s: f64) -> V3 {
    trunk().p(2.15 * s, 0.1, 6.4)
}
/// The open hand under her lips: middle of the palm, the way the fingers point.
fn palm() -> (V3, V3) {
    (head_frame().p(0.25, -3.75, -1.75), v(-0.55, -0.85, 0.12).unit())
}

/// Baskets: x, y, radius at the foot, height.
const BASKETS: [[f64; 4]; 3] = [[-4.6, -3.6, 2.5, 3.4], [4.6, -4.2, 2.3, 3.0], [-0.2, -7.7, 2.0, 2.6]];
/// Tip of the heap in a basket.
fn heap(i: usize) -> V3 {
    let [x, y, r, h] = BASKETS[i];
    at(x, y, PAVE + h - 0.9 + 1.25 * r)
}
/// The scoop: where it stands in the heap, and its end.
fn scoop() -> (V3, V3) {
    let [x, y, _, h] = BASKETS[0];
    (at(x - 0.2, y - 0.5, PAVE + h + 0.3), at(x + 0.4, y + 0.9, 10.6))
}

// ---------------------------------------------------------------- base

fn wares(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, [x, y, r, h]) in BASKETS.into_iter().enumerate() {
        let c = at(x, y, PAVE - 0.05);
        o.extend(basket(cfg, c, r, h));
        // the heap: a cone with a rounded tip, its foot inside the rim
        let tip = heap(i);
        o.push(add(Cone(c + UP * (h - 1.6), tip, r - 0.15, 0.45), 0.05));
        if !cfg.fdm {
            // each kind is patted into a pattern of its own: furrows, rings, none
            match i {
                0 => for a in round(9, 0.3) {
                    let d = v(a.cos(), a.sin(), 0.0);
                    o.push(sub(curve(&[tip + d * 0.5 - UP * 0.3, c + UP * h + d * (0.86 * r)], &[0.13]), 0.08));
                },
                1 => for t in [0.3, 0.52, 0.74] {
                    let q = mix(tip, c + UP * (h - 1.6), t);
                    o.push(sub(hoop(q + UP * (0.3 * t), UP, 0.45 + (r - 0.6) * t + 0.22, 0.13), 0.08));
                },
                _ => {}
            }
        }
    }
    // price tag on a stick in the left basket: three strokes
    let [x, y, r, h] = BASKETS[1];
    let l = Local(at(x + 0.62 * r, y - 0.1 * r, PAVE + h), rot(0.0, 9.0, 18.0), 1.0);
    let t = cfg.pick(0.36, 0.5);
    o.push(add(l.cone([0.0, 0.0, -1.0], [0.0, 0.0, 2.4], t, t), 0.06));
    o.push(add(l.cuboid([0.0, 0.0, 3.1], [1.15, t, 0.95], 0.12), 0.04));
    for k in [-0.6, 0.0, 0.6] {
        let r = cfg.pick(0.1, 0.17);
        o.push(sub(l.cone([k, -t - 0.02, 2.65], [k + 0.1, -t - 0.02, 3.55], r, r), 0.03));
    }
    // brass scoop
    let (a, b) = scoop();
    let d = (b - a).unit();
    let m = basis(d, v(-0.2, -1.0, 0.0));
    o.push(add(Cone(a + d * 1.2, b, cfg.pick(0.42, 0.5), cfg.pick(0.42, 0.5)), 0.08));
    o.push(add(Sphere(b, 0.62), 0.08));
    let blade = a + d * 0.35;
    o.push(add(Ellipsoid(blade, v(1.05, 0.72, 1.5), m), 0.08));
    o.push(sub(Ellipsoid(blade + m.0[1] * 0.62, v(0.72, 0.62, 1.1), m), 0.06));
    o.extend(mortar(cfg));
    o
}

/// Stone mortar with its pestle, at her right.
fn mortar(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-7.4, 2.6, PAVE - 0.1), M3::ID, 1.0);
    let mut o = vec![
        add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, 0.7], 1.45, 1.3, 0.15), 0.05),
        add(l.disc([0.0, 0.0, 0.5], [0.0, 0.0, 3.0], 1.05, 1.85, 0.15), 0.12),
        add(hoop(l.p(0.0, 0.0, 2.75), UP, 1.72, cfg.pick(0.3, 0.42)), 0.05),
        sub(l.cone([0.0, 0.0, 2.3], [0.0, 0.0, 3.6], 0.95, 1.4), 0.08),
    ];
    let (a, b) = ([0.1, 0.0, 1.9], [-1.15, 0.9, 5.4]);
    o.push(add(l.cone(a, b, 0.62, 0.45), 0.05));
    o.push(add(l.sphere(b, 0.66), 0.1));
    o
}

/// Post of the awning with its arm, a scalloped strip of cloth on it, and the scales that hang from its end.
fn awning(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(8.0, 5.2, PAVE), M3::ID, 1.0);
    let mut o = vec![
        add(l.disc([0.0, 0.0, -0.4], [0.0, 0.0, 0.9], 1.3, 1.15, 0.15), 0.08),
        add(l.cone([0.0, 0.0, 0.0], [0.0, 0.0, 20.0], 0.78, 0.66), 0.1),
        add(l.sphere([0.0, 0.0, 20.6], 0.85), 0.1),
    ];
    // the arm, with a brace
    let (z, end) = (18.9, -7.0);
    let r = cfg.pick(0.5, 0.58);
    o.push(add(l.cone([0.0, 1.0, z], [0.0, end, z], r, r), 0.08));
    o.push(add(l.cone([0.0, -0.2, z - 3.2], [0.0, -3.2, z - 0.2], r, r), 0.1));
    if !cfg.fdm {
        for k in 0..4 {
            o.push(add(hoop(l.p(0.0, 0.0, z - 3.6 - 0.42 * k as f64), UP, 0.72, 0.24), 0.04)); // lashing
        }
    }
    // cloth over the arm, its edge in scallops
    let th = cfg.pick(0.34, 0.48);
    for (i, y) in linspace(-0.9, end + 2.6, 3).enumerate() {
        o.push(add(l.cuboid([0.0, y, z - 0.3], [r + th, 0.95, 0.75], 0.25), 0.1));
        for s in [-1.0, 1.0] {
            o.push(add(l.ell([s * (r + 0.1), y, z - 0.95], [th, 0.98, 1.0 + 0.12 * (i % 2) as f64]), 0.05));
        }
    }
    // scales
    let c = l.p(0.0, end + 0.5, z);
    let k = Local(c - UP * 2.0, rot(0.0, 0.0, 62.0) * rot(0.0, 7.0, 0.0), 1.0);
    let t = cfg.pick(0.3, 0.45);
    o.push(add(Cone(c, k.c, t, t), 0.06));
    o.push(add(Sphere(k.c, 0.52), 0.06));
    o.push(add(k.cone([-2.0, 0.0, 0.0], [2.0, 0.0, 0.0], t + 0.04, t + 0.04), 0.06));
    for s in [-1.0, 1.0] {
        let a = k.p(2.0 * s, 0.0, 0.0);
        let pan = a - UP * 3.1;
        o.push(add(Sphere(a, t + 0.14), 0.04));
        o.push(add(Ellipsoid(pan, v(1.15, 1.15, cfg.pick(0.36, 0.48)), M3::ID), 0.05));
        o.push(add(hoop(pan + UP * 0.12, UP, 1.05, cfg.pick(0.24, 0.32)), 0.04));
        for g in round(3, 0.5) {
            o.push(add(Cone(a, pan + v(g.cos(), g.sin(), 0.1), cfg.pick(0.24, 0.4), cfg.pick(0.24, 0.4)), 0.04));
        }
        // seeds on one side, the weight on the other
        if s > 0.0 {
            o.push(add(Cone(pan, pan + UP * 0.75, 0.75, 0.3), 0.06));
        } else {
            o.push(add(Disc(pan, pan + UP * 0.95, 0.5, 0.1), 0.05));
            o.push(add(Sphere(pan + UP * 1.1, 0.3), 0.05));
        }
    }
    o
}

// ---------------------------------------------------------------- the merchant

type Cloth = Gown<fn(f64, f64) -> f64>;

/// Long skirt, wide at the hem.
fn skirt() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.19 * ((7.5 - z) / 6.0).clamp(0.0, 1.0) * (8.0 * a + 0.6 * (2.0 * a).sin()).cos()
    }
    let rows = vec![[0.8, 3.0, 2.75, 0.0, 0.0], [4.0, 2.6, 2.35, 0.0, 0.05], [7.5, 2.25, 2.0, 0.0, 0.15], [9.6, 1.95, 1.7, 0.0, 0.1]];
    Gown { rows, folds, frame: stand() }
}
fn bodice() -> Cloth {
    fn folds(_: f64, _: f64) -> f64 {
        0.0
    }
    let rows = vec![
        [-1.2, 2.2, 1.95, 0.0, 0.0],
        [0.8, 2.0, 1.7, 0.0, 0.0],
        [2.6, 1.85, 1.55, 0.0, 0.0],
        [4.6, 2.25, 1.85, 0.0, -0.1],
        [6.2, 2.3, 1.5, 0.0, 0.05],
        [7.3, 1.6, 1.15, 0.0, 0.15],
        [8.1, 0.95, 0.9, 0.0, 0.05],
    ];
    Gown { rows, folds, frame: trunk() }
}

/// Cat's foot under the hem: three toes with claws.
fn paw(cfg: &Cfg, s: f64) -> Vec<Op> {
    let l = Local(stand().p(1.35 * s, -2.0, 0.0), rot(0.0, 0.0, 12.0 * s), 1.0);
    let mut o = vec![add(union![0.4; l.ell([0.0, 0.0, 0.55], [0.85, 1.2, 0.6]), l.cone([0.0, 0.6, 0.7], [0.0, 1.8, 1.6], 0.65, 0.8)], 0.12)];
    for (x, y) in [(-0.52, -0.85), (0.0, -1.1), (0.52, -0.85)] {
        o.push(add(l.ell([x, y, 0.42], [cfg.pick(0.34, 0.4), 0.5, 0.42]), 0.05));
        if !cfg.fdm {
            o.push(add(l.cone([x, y - 0.35, 0.42], [x, y - 0.75, 0.25], 0.2, 0.14), 0.05));
        }
    }
    o
}

fn tail_line() -> Vec<V3> {
    let b = stand();
    [[0.0, 1.5, 7.6], [-0.7, 3.1, 7.2], [-2.6, 4.0, 8.6], [-3.4, 3.9, 11.2], [-2.9, 3.5, 13.4], [-1.7, 3.4, 14.6], [-0.8, 3.5, 14.0]]
        .map(|q| b.p(q[0], q[1], q[2]))
        .into()
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (stand(), trunk(), head_frame());
    let (s, g) = (skirt(), bodice());
    let mut o = Vec::new();
    for x in [-1.0, 1.0] {
        o.extend(paw(cfg, x));
        o.push(add(Cone(b.p(1.3 * x, -0.2, 1.2), b.p(1.1 * x, 0.0, 5.0), 0.8, 1.2), 0.2));
    }
    let band = cfg.pick(0.3, 0.44);
    o.push(add(s.band(0.0, 360.0, 1.3, 0.0, band), 0.08));
    if !cfg.fdm {
        // a row of lozenges over the hem
        for i in 0..14 {
            let (q, n) = s.on(360.0 * (i as f64 + 0.5) / 14.0, 2.45, 0.0);
            o.push(add(Ellipsoid(q, v(0.3, 0.2, 0.48), basis(UP, n)), 0.04));
        }
    }
    o.push(add(s, 0.1));
    o.push(add(union![0.8; b.ell([0.0, 0.3, 8.9], [2.0, 1.85, 1.6]), t.ell([0.0, 0.0, 0.8], [1.95, 1.65, 1.6])], 0.5));
    for x in [-1.0, 1.0] {
        o.push(add(t.ell([0.85 * x, -1.2, 5.0], [1.05, 0.95, 1.05]), 0.5));
    }
    o.extend(sash(cfg, &g, -0.5, 1.4, -48.0, 5.0));
    o.push(add(Cone(t.p(0.0, 0.2, 7.2), l.p(0.0, 0.5, -0.9), 1.05, 1.0), 0.3));
    // necklace of coins
    for a in linspace(-70.0, 70.0, cfg.choose(9, 5)) {
        let (q, n) = g.on(a, 6.95 - 0.9 * a.to_radians().cos(), 0.12);
        o.push(add(Disc(q - n * 0.25, q + n * cfg.pick(0.14, 0.24), cfg.pick(0.36, 0.5), 0.06), 0.04));
    }
    o.push(add(g, 0.25));
    let tail = tail_line();
    o.push(add(curve(&tail, &[0.85, 0.8, 0.78, 0.76, 0.74, 0.7, cfg.pick(0.5, 0.55)]), 0.3));
    o
}

/// The left palm at the lips, the right hand propped on the scoop.
fn arms(cfg: &Cfg) -> Vec<Op> {
    let (c, f) = palm();
    let sh = shoulder(1.0);
    let (mut o, e, w) = wide_sleeve(cfg, sh, c - f * 1.25 - UP * 0.1, v(0.75, 0.1, -1.0), 0.5, c - f * 0.5, 1.95, cfg.pick(0.55, 0.75));
    o.extend(open_hand(cfg, c, f, UP, 1.1, 0.25, 0.25, true));
    o.extend(bracelets(cfg, e, w, 0.88, 2, 0.8));
    let (a, b) = scoop();
    let g = mix(a, b, 0.8);
    let hold = Hold { c: g, axis: b - a, rh: cfg.pick(0.42, 0.5), out: shoulder(-1.0) - g, thumb: 1.0 };
    let (p, e, w) = wide_arm(cfg, shoulder(-1.0), hold, v(-1.0, 0.5, -0.1), 1.05, 0.55, 1.95);
    o.extend(p);
    o.extend(bracelets(cfg, e, w, 0.9, 2, 0.8));
    o
}

/// The powder: a last pinch on the palm, a cloud before it, then a trail that comes down on the front heap.
fn powder(cfg: &Cfg) -> Vec<Op> {
    let (c, f) = palm();
    let m = heap(2);
    let line = [c + UP * 0.35, c + f * 1.6 + UP * 0.5, mix(c + f * 3.2, m, 0.22), mix(c + f * 3.4, m, 0.5) + v(0.7, -0.2, 0.0), mix(c + f * 2.4, m, 0.74) - v(0.5, 0.0, 0.0), m + UP * 2.2];
    let mut o = vec![add(curve(&line, &[0.45, 0.85, 1.0, 0.8, 0.72, 0.62]), 0.1)];
    // billows, smaller toward the end
    let q = spline(&line, 5);
    let n = cfg.choose(15, 9);
    for (i, t) in linspace(0.16, 0.92, n).enumerate() {
        let p = q[(t * (q.len() - 1) as f64) as usize];
        let (s, k) = (2.4 * i as f64).sin_cos();
        let r = 0.85 - 0.4 * t;
        o.push(add(Sphere(p + v(0.62 * s, 0.62 * k, 0.15 * (5.0 * t).sin()) * (1.2 - 0.6 * t), r), 0.1));
    }
    o
}

/// The customer, white to the shoulders.
fn customer(cfg: &Cfg) -> Vec<Op> {
    let l = Local(heap(2) - UP * 0.25, rot(0.0, 0.0, -24.0), 1.0);
    let mut o = mouse(cfg, &l, &[[0.1, 0.8, 0.3], [0.7, 1.3, -0.4], [1.3, 0.9, -1.0], [1.5, 0.0, -1.5]]);
    for (x, y, z, r) in [(0.0, -0.1, 2.0, 0.42), (0.3, 0.2, 1.95, 0.35), (-0.3, 0.15, 1.95, 0.36), (0.45, 0.1, 1.25, 0.3), (-0.45, 0.0, 1.2, 0.3)] {
        o.push(add(l.sphere([x, y, z], cfg.pick(r, r + 0.06)), 0.08));
    }
    // what missed it
    for (i, a) in round(5, 0.8).enumerate() {
        let r = 0.42 - 0.04 * i as f64;
        o.push(add(Ellipsoid(l.c + v(a.cos() * 0.95, a.sin() * 0.95, -0.55), v(r, r, 0.32), M3::ID), 0.12));
    }
    o
}

/// Cat's head in a silk headcloth, the ears through it, with rings.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let ([skull, detail, ears], _, _) = cat_head_ops(cfg, l.c, l.r, l.s);
    let mut o = skull;
    let h = Headcloth { l, c: [0.0, 0.08, 0.02], r: [2.05, 2.15, 1.95], edge: (1.22, 0.5) };
    o.extend(h.ops(cfg));
    // a string of beads along the edge
    for a in linspace(-66.0, 66.0, cfg.choose(9, 5)) {
        o.push(add(Sphere(h.rim(a, 0.3), cfg.pick(0.24, 0.36)), 0.04));
    }
    // round lips: she blows
    o.push(add(l.ell([0.0, -2.35, -1.12], [0.38, 0.34, 0.3]), 0.08));
    o.push(sub(l.sphere([0.0, -2.75, -1.1], cfg.pick(0.17, 0.22)), 0.04));
    o.extend(detail);
    o.extend(ears);
    // rings in the right ear; the left one has its own
    let (sn, cs) = 20f64.to_radians().sin_cos();
    for k in [0.25, 0.75] {
        let q = [-0.95 - sn * k - 0.62 + 0.22 * k, 0.25 - 0.12 * k, 0.85 + cs * k];
        o.push(add(hoop(l.p(q[0], q[1], q[2]), l.dir(0.2, 1.0, 0.0), 0.42, cfg.pick(0.3, 0.36)), 0.06));
    }
    // ends of the headcloth down the back
    let t = trunk();
    let k = h.rim(180.0, 0.2);
    for (x, z, r) in [(-0.8, 4.6, 0.62), (0.7, 3.5, 0.7)] {
        o.push(add(curve(&[k, mix(k, t.p(0.6 * x, 1.7, 6.9), 0.5), t.p(0.8 * x, 1.75, 6.4), t.p(x, 1.75, z)], &[0.5, 0.55, r, r + 0.12]), 0.1));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![paved(cfg, DIAM, 3.6, 1748)];
    ops.extend(wares(cfg));
    ops.extend(awning(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    ops.extend(customer(cfg));
    ops.extend(powder(cfg));
    let mut f = field(cfg, &ops, 0.115);
    // the coat shows on the tail
    let line = tail_line();
    let along = spline(&line, 6);
    let flow = move |p: V3, out: V3| {
        let near = |i: &usize| (along[*i] - p).len();
        let i = (0..along.len() - 1).min_by(|a, b| near(a).total_cmp(&near(b))).unwrap_or(0);
        (along[i + 1] - along[i]).unit() + out * 0.1
    };
    let tufts = pelt(cfg, &f, &line[1..], 0.7, (0.27, 1.0), 1748, flow, |_| true);
    f.apply_ops(&tufts);
    // tips of the ears
    let l = head_frame();
    let crown = l.p(0.0, 0.0, 0.85 + 1.9 * 20f64.to_radians().cos())[2] - H + 0.3;
    figure(finish(cfg, f, DIAM)?, &[("crown", crown)])
}
