//! Mountain Guide (#1780), human, Medium NPC, 25 mm base: one foot on the rock, the ice axe planted, a hand on the next hold, she
//! calls back that this is the only way up. A young ibex stands on the ledge behind her back; it came without a rope.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::arctic::{coat, hand, sleeve, sleeve_on};
use crate::kits::city::{buttons, leg, sole};
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::noise::{Noise2, Noise3};
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Gravel over the base top.
const SCREE: f64 = 0.5;
/// Tops of the step under her left foot, of the ledge with the ibex and of the pillar with the hold.
const STEP: f64 = 4.0;
const LEDGE: f64 = 12.0;
const PILLAR: f64 = 18.0;
/// Scale of the boots.
const BOOT: f64 = 1.1;

// ---------------------------------------------------------------- frames

/// The climber's own axes: -Y toward the rock, which is on the right of the base; x > 0 (her left) is away from the viewer.
fn scene() -> Local {
    Local(at(0.0, 0.0, 0.0), rot(0.0, 0.0, 100.0), 1.0)
}
fn on(q: [f64; 3]) -> V3 {
    scene().p(q[0], q[1], q[2])
}
/// Trunk from the pelvis up, turned back a little toward the others.
fn trunk() -> Local {
    Local(on([-0.1, 0.1, 9.9]), scene().r * rot(0.0, 0.0, -14.0) * rot(6.0, 3.0, 0.0), 1.0)
}
/// Head turned over the right shoulder.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.3, 11.4), scene().r * rot(0.0, 0.0, -64.0) * rot(6.0, -4.0, 0.0), 1.04)
}
/// Palm on the loose block at the edge of the pillar.
fn hold() -> V3 {
    on([2.4, -6.75, PILLAR + 1.0])
}
/// Shaft of the ice axe: spike and top.
fn axe_line() -> (V3, V3) {
    (on([-4.7, -3.6, SCREE - 0.4]), on([-4.3, -3.2, 14.0]))
}

// ---------------------------------------------------------------- base

/// Block of layered rock in the frame l, half sizes e.
fn slab(cfg: &Cfg, l: Local, e: [f64; 3], seed: u64) -> Op {
    let rough = Noise3::new(1.6, seed);
    let deep = cfg.pick(0.26, 0.3);
    let relief = move |p: V3| {
        let q = l.local(p);
        // cracks between the layers, which dip a little; every other one is short
        let t = (q[2] + 0.22 * q[0] - 0.1 * q[1]) / 2.3;
        let d = (modulo(t, 1.0) - 0.5).abs() * 2.3;
        let part = 0.55 + 0.45 * (0.9 * q[0] + 2.1 * q[1] + 2.0 * t.floor()).sin();
        0.26 * rough.at(p) + deep * part * (1.0 - (d / 0.35).min(1.0))
    };
    add(Displace(l.cuboid([0.0, 0.0, 0.0], e, 0.4), relief, 0.6), 0.12)
}

fn rock(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let (big, small) = (Noise2::new(2.4, 1780), Noise2::new(0.65, 1781));
    let fine = cfg.pick(0.13, 0.04);
    let mut o = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| SCREE + 0.17 * big.at(x, y) + fine * small.at(x, y))];
    for (i, (c, e, turn)) in [
        ([1.4, -4.7, 0.5 * STEP - 0.4], [2.6, 1.9, 0.5 * STEP + 0.4], 6.0),
        ([-2.9, -8.2, 0.5 * LEDGE - 0.4], [2.2, 1.85, 0.5 * LEDGE + 0.4], -5.0),
        ([1.9, -8.3, 0.5 * PILLAR - 0.4], [2.45, 1.85, 0.5 * PILLAR + 0.4], 4.0),
    ]
    .into_iter()
    .enumerate()
    {
        o.push(slab(cfg, Local(on(c), g.r * rot(0.0, 0.0, turn), 1.0), e, 90 + i as u64));
    }
    // corners broken off
    for (c, n, k) in [([4.7, -6.3, 17.6], [0.8, 0.3, 0.6], 1.3), ([-5.4, -6.4, 11.0], [-0.8, 0.6, 0.35], 1.0), ([4.4, -9.8, 12.5], [0.9, -0.5, 0.2], 1.2), ([-1.2, -2.6, 4.0], [-0.6, 0.5, 0.6], 0.8)] {
        o.push(sub(Local(on(c), basis(g.dir(n[0], n[1], n[2]), UP), 1.0).cuboid([0.0, 0.0, 0.0], [2.4, 2.4, k], 0.2), 0.12));
    }
    // blocks at the foot
    for (i, (x, y, r)) in [(4.7, -4.6, 1.35), (-3.0, -5.5, 1.0), (-5.6, -6.6, 1.2), (5.6, -1.6, 0.8)].into_iter().enumerate() {
        o.push(add(boulder(on([x, y, SCREE + 0.35 * r]), v(1.15 * r, r, 0.9 * r), rot(0.0, 0.0, 70.0 * i as f64), 1780 + i as u64), 0.1));
    }
    // the hold: a block that has come loose and tips under her palm; crumbs fall from under it
    let l = Local(on([2.4, -7.35, PILLAR + 0.12]), g.r * rot(7.0, 4.0, -8.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.0], [1.5, 1.25, 0.5], 0.18), 0.04));
    for (x, z, r) in [(1.6, 15.6, 0.36), (2.5, 13.2, 0.42), (1.9, 10.6, 0.36)] {
        o.push(add(Sphere(on([x, -6.35, z]), cfg.fdm_min(r, 0.48)), 0.05));
    }
    o
}

/// Cairn that marks the way, on the open side of the base.
fn cairn() -> Vec<Op> {
    let mut z = SCREE - 0.25;
    let mut o = Vec::new();
    for (i, (r, h, dx, dy)) in [(2.35, 0.8, 0.0, 0.0), (1.9, 0.7, 0.2, -0.1), (1.55, 0.62, -0.15, 0.15), (1.1, 0.58, 0.1, 0.0), (0.72, 0.52, -0.05, -0.1)].into_iter().enumerate() {
        let c = at(-6.6 + dx, -5.0 + dy, z + h);
        o.push(add(boulder(c, v(r, 0.85 * r, h), rot(0.0, 0.0, 47.0 * i as f64), 40 + i as u64), 0.05));
        z += 2.0 * h - 0.22;
    }
    o
}

/// Iron piton driven in at p, its eye outside; `d` points out of the rock.
fn piton(cfg: &Cfg, p: V3, d: V3) -> Vec<Op> {
    let r = cfg.pick(0.3, 0.45);
    let e = p + d * 0.95;
    vec![add(Cone(p - d * 0.6, e, r, r), 0.04), add(Sphere(e, 1.35 * r), 0.04), add(hoop(e - UP * 0.45, d.cross(UP), 0.62, cfg.pick(0.26, 0.4)), 0.03)]
}

/// Ibex kid in the frame l (feet at the origin, it faces -Y, 5.7 units high), all four feet close together.
fn ibex(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = cfg.pick(0.34, 0.5);
    let mut o = vec![
        add(union![0.4; l.ell([0.0, 0.3, 2.75], [0.85, 1.4, 0.9]), l.ell([0.0, -0.6, 2.75], [0.75, 0.7, 0.9])], 0.1),
        add(l.cone([0.0, -0.95, 3.1], [0.0, -1.4, 4.3], 0.6, 0.46), 0.2),
        add(l.ell_r([0.0, -1.7, 4.55], [0.52, 0.8, 0.5], rot(14.0, 0.0, 0.0)), 0.12),
        add(l.cone([0.0, -2.0, 4.4], [0.0, -2.55, 4.15], 0.36, 0.28), 0.1),
        add(l.cone([0.0, 1.55, 3.1], [0.0, 1.95, 3.55], 0.32, cfg.pick(0.25, 0.42)), 0.08),
    ];
    for s in SIDES {
        o.push(add(l.cone([s * 0.42, -0.75, 2.3], [s * 0.38, -0.55, 0.1], r * 1.1, r), 0.12));
        o.push(add(l.tube(&[[s * 0.5, 1.0, 2.5], [s * 0.52, 1.3, 1.35], [s * 0.42, 0.75, 0.1]], &[0.55, r, r]), 0.12));
        for y in [-0.55, 0.75] {
            o.push(add(l.ell([s * 0.4, y - 0.1, 0.12], [0.4, 0.46, 0.3]), 0.04));
        }
        // ears out to the sides, the first inch of horn
        o.push(add(l.cone([s * 0.4, -1.35, 4.75], [s * 1.15, -1.15, 4.85], 0.3, cfg.pick(0.24, 0.42)), 0.06));
        o.push(add(l.cone([s * 0.24, -1.45, 4.9], [s * 0.34, -1.05, 5.65], 0.27, cfg.pick(0.22, 0.42)), 0.05));
        if !cfg.fdm {
            o.push(add(l.sphere([s * 0.45, -1.95, 4.68], 0.15), 0.02));
        }
    }
    if !cfg.fdm {
        o.push(sub(l.tube(&[[0.28, -2.42, 4.05], [0.0, -2.82, 4.08], [-0.28, -2.42, 4.05]], &[0.07]), 0.02));
    }
    o
}

// ---------------------------------------------------------------- the guide

/// Boots with iron points: two rows down from the edge of the sole, two in front.
fn spikes(cfg: &Cfg, ankle: V3, fwd: V3) -> Vec<Op> {
    let (f, r) = (v(fwd[0], fwd[1], 0.0).unit(), cfg.pick(0.3, 0.45));
    let side = f.cross(UP);
    let base = ankle - UP * (sole(BOOT) - 0.42);
    let mut o = Vec::new();
    for s in SIDES {
        for y in cfg.choose(vec![-0.7, 0.8, 2.2], vec![-0.4, 1.8]) {
            let p = base + f * y + side * (s * 0.95 * BOOT);
            o.push(add(Cone(p, p + side * (0.3 * s) - UP * 0.6, r, cfg.tip(0.14)), 0.05));
        }
        let p = base + f * (2.85 * BOOT) + side * (0.42 * s);
        o.push(add(Cone(p, p + f * 0.75 - UP * 0.3, r, cfg.tip(0.14)), 0.05));
    }
    // straps over the instep
    o.push(add(hoop(ankle + f * 0.95 - UP * 0.25, f + UP * 0.35, 1.0 * BOOT, cfg.pick(0.27, 0.4)), 0.08));
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (g, t, l) = (scene(), trunk(), head_frame());
    let mut o = Vec::new();
    for (hip, foot, fwd, pole) in [
        (on([-1.35, 0.2, 9.6]), on([-1.7, 1.5, SCREE + sole(BOOT)]), g.dir(-0.3, -1.0, 0.0), g.dir(-0.3, -1.0, 0.1)),
        (on([1.3, 0.0, 9.6]), on([1.5, -3.5, STEP + sole(BOOT)]), g.dir(0.15, -1.0, 0.0), g.dir(0.2, -1.0, 0.4)),
    ] {
        o.extend(leg(cfg, hip, foot, fwd, pole, (4.35, 4.2), BOOT, true).0);
        o.extend(spikes(cfg, foot, fwd));
    }
    let c = coat(t, -2.7, 0.55, 0.0);
    let r = cfg.pick(0.32, 0.46);
    let mut trim = vec![
        add(c.band(0.0, 360.0, -2.45, 0.0, cfg.pick(0.38, 0.5)), 0.1),
        add(c.band(0.0, 360.0, 1.0, 0.12, cfg.pick(0.42, 0.52)), 0.08),
        sub(curve(&c.line(&[(4.0, 8.0), (4.0, 4.0), (4.0, 1.6)], 0.05), &[cfg.pick(0.13, 0.18)]), 0.05),
        sub(curve(&c.line(&[(4.0, 0.4), (4.0, -1.0), (4.0, -2.8)], 0.05), &[cfg.pick(0.13, 0.18)]), 0.05),
        add(c.band(-180.0, 180.0, 8.45, 0.05, cfg.pick(0.5, 0.58)), 0.12),
    ];
    trim.extend(buttons(cfg, &c, -4.0, &[2.6, 4.2, 5.8], cfg.pick(0.32, 0.45)));
    // pitons on a ring at the right hip
    let (q, n) = c.on(-78.0, 0.8, 0.55);
    trim.push(add(hoop(q, n, 0.6, cfg.pick(0.27, 0.4)), 0.05));
    let side = n.cross(UP).unit();
    for (i, x) in cfg.choose(vec![-0.62, 0.0, 0.62], vec![-0.5, 0.5]).into_iter().enumerate() {
        let a = q + side * (0.7 * x) - UP * 0.55 + n * 0.12;
        let e = a + side * (0.7 * x) - UP * (2.0 + 0.2 * (i % 2) as f64) + n * 0.25;
        trim.push(add(Sphere(a, cfg.pick(0.36, 0.48)), 0.03));
        trim.push(add(Cone(a, e, cfg.pick(0.32, 0.45), cfg.tip(0.16)), 0.04));
    }
    // rope from the belt to the piton in the ledge
    let hook = on([-2.4, -6.35, 7.4]);
    let ring = hook + g.dir(0.0, 1.0, 0.0) * 0.95 - UP * 0.95;
    let tie = c.on(8.0, 1.0, 0.45).0;
    trim.push(add(Ellipsoid(tie, v(0.72, 0.62, 0.62), M3::ID), 0.06));
    trim.push(add(curve(&[tie, mix(tie, ring, 0.5) - UP * 0.75, ring], &[r]), 0.05));
    o.extend(piton(cfg, hook, g.dir(0.0, 1.0, 0.0)));
    o.push(add(Cone(t.p(0.0, 0.3, 8.0), l.p(0.0, 0.4, -1.3), 1.45, 1.3), 0.4));
    o.push(add(t.cone([-2.6, 0.1, 6.9], [2.6, 0.1, 6.9], 1.5, 1.5), 0.5));
    o.push(add(c, 0.3));
    o.extend(trim);
    // left palm on the hold
    let h = hold();
    let fwd = g.dir(0.05, -1.0, -0.05);
    let (e, w) = two_bone(t.p(3.0, 0.1, 6.9), h - fwd * 1.3 + UP * 0.1, 4.5, 4.2, g.dir(0.9, 0.2, -0.8));
    o.extend(sleeve_on(cfg, [t.p(3.0, 0.1, 6.9), e, w], (0.74, 0.64), 81));
    o.push(add(Cone(w, h - fwd * 0.35, 0.64, 0.58), 0.2));
    o.extend(hand(cfg, h, fwd, UP * -1.0, 1.12, true, [(9.0, 1.0), (10.0, 1.05), (11.0, 1.0), (14.0, 0.95)], 0.1));
    // right hand under the head of the axe, thumb up
    let (a, b) = axe_line();
    let fist = mix(a, b, 0.855);
    o.extend(sleeve(cfg, -1.0, t.p(-3.0, 0.1, 6.9), fist, a - b, cfg.r_haft(0.48), g.dir(-0.6, 1.0, -0.2), false, 82));
    o.extend(rope(cfg, &t));
    o
}

/// The rope: strands side by side from the right shoulder to the left hip, tied together at the breast.
fn rope(cfg: &Cfg, t: &Local) -> Vec<Op> {
    let mut o = Vec::new();
    let r = cfg.pick(0.4, 0.52);
    let ring = |a: f64, k: f64, d: f64| t.p(k * 3.35 * a.sin() + 0.1 + 0.8 * d, 0.1 - k * 2.95 * a.cos(), 4.7 - k * 4.1 * a.sin() + 0.6 * d);
    for (k, d) in cfg.choose(vec![(1.0, -0.62), (1.04, 0.0), (1.0, 0.62)], vec![(1.0, -0.5), (1.02, 0.5)]) {
        let line: Vec<V3> = linspace(0.0, TAU, 33).map(|a| ring(a, k, d)).collect();
        o.push(add(curve(&line, &[r]), 0.05));
        if !cfg.fdm {
            // lay of the strands
            for w in line.windows(2) {
                let u = (w[1] - w[0]).unit();
                let m = basis(u, w[0] - t.p(0.0, 0.1, 4.7)).0;
                o.push(sub(Cone(w[0] + m[1] * r + m[0] * 0.25 - u * 0.2, w[0] + m[1] * r - m[0] * 0.25 + u * 0.2, 0.08, 0.08), 0.03));
            }
        }
    }
    let c = ring(-0.25, 1.02, 0.0);
    for d in [-0.3, 0.3] {
        let m = basis(ring(-0.15, 1.02, 0.0) - ring(-0.35, 1.02, 0.0), t.dir(0.0, -1.0, 0.0));
        o.push(add(Ellipsoid(c + m.0[2] * d + m.0[1] * 0.1, v(1.15, 0.62, cfg.pick(0.32, 0.42)), m), 0.05));
    }
    o
}

/// Ice axe with a long shaft: pick toward the viewer, adze behind it, spike in a ferrule.
fn axe(cfg: &Cfg) -> Vec<Op> {
    let (a, b) = axe_line();
    let d = (b - a).unit();
    let p = scene().dir(-1.0, -0.15, 0.0).perp(d);
    let r = cfg.r_haft(0.48);
    let mut o = vec![
        add(Cone(a + d * 0.9, b, r, r), 0.05),
        add(Cone(a + d * 1.9, a + d * 0.5, r * 1.25, r * 0.8), 0.05),
        add(union![0.2; Ellipsoid(b, v(0.62, 0.8, 0.6), basis(d, p)), Cone(b - d * 0.9, b, r * 1.15, r * 1.2)], 0.05),
        add(curve(&[b + p * 0.4, b + p * 1.6 - d * 0.12, b + p * 2.9 - d * 0.75], &[0.52, 0.42, cfg.tip(0.16)]), 0.08),
        add(Cone(b - p * 0.4, b - p * 1.2 - d * 0.1, 0.42, 0.4), 0.08),
        // adze: a flat blade across
        add(Ellipsoid(b - p * 1.6 - d * 0.2, v(0.95, 0.75, cfg.pick(0.27, 0.42)), basis(d, p)), 0.1),
    ];
    if !cfg.fdm {
        for t in [1.9, 2.2, 2.5] {
            o.push(sub(Sphere(b + p * t - d * (0.42 + 0.35 * (t - 1.6)), 0.12), 0.03)); // teeth of the pick
        }
    }
    o
}

/// She calls: mouth open, one brow up; cap with a rolled edge, goggles pushed up on it, a braid down the back.
fn head(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let mouth = [[-0.5, -1.92, -1.35], [-0.2, -2.1, -1.35], [0.2, -2.1, -1.35], [0.5, -1.92, -1.35]];
    let mut o = woman(cfg, &l, &Woman { look: (-0.08, -0.06), brows: [0.25, 0.08], nose: (0.5, 0.27), broad: 1.0, mouth });
    o.push(add(l.ell([0.0, -1.62, -1.72], [0.55, 0.45, 0.4]), 0.2)); // jaw dropped
    o.push(sub(l.ell([0.0, -2.12, -1.38], [0.42, 0.42, 0.27]), 0.06));
    if !cfg.fdm {
        o.push(add(l.ell([0.0, -1.86, -1.2], [0.34, 0.16, 0.1]), 0.02)); // upper teeth
    }
    let braid = [l.p(0.0, 1.9, -0.9), l.p(0.0, 2.35, -2.2), t.p(0.9, 2.55, 6.6), t.p(1.2, 2.95, 4.4), t.p(1.2, 3.0, 2.2)];
    o.extend(plait(cfg, &braid, t.dir(0.0, 1.0, 0.0), 0.85));
    o.push(add(curve(&braid[..4], &[0.62, 0.5]), 0.06));
    let c = Local(l.p(0.0, 0.3, 1.0), l.r * rot(-9.0, 0.0, 0.0), l.s);
    let dome = |a: f64, z: f64, out: f64| {
        let k = (1.0 - (z / 2.15).powi(2)).max(0.0).sqrt();
        c.p((2.12 * k + out) * a.sin(), -(2.3 * k + out) * a.cos(), z)
    };
    o.push(add(c.ell([0.0, 0.0, 0.0], [2.12, 2.3, 2.15]), 0.05));
    if !cfg.fdm {
        for a in round(16, 0.0) {
            // ribs of the knitting
            let rib: Vec<V3> = linspace(0.6, 1.95, 6).map(|z| dome(a, z, 0.03)).collect();
            o.push(sub(curve(&rib, &[0.12]), 0.06));
        }
    }
    let band: Vec<V3> = linspace(0.0, TAU, 33).map(|a| dome(a, 0.42, 0.05)).collect();
    o.push(add(crate::sdf::Tube::new(&band, &[cfg.pick(0.46, 0.55); 33], true), 0.08));
    o.push(add(c.sphere([0.0, 0.0, 2.3], 0.62), 0.08));
    // goggles
    let strap: Vec<V3> = linspace(0.0, TAU, 33).map(|a| dome(a, 1.15, 0.05)).collect();
    o.push(add(crate::sdf::Tube::new(&strap, &[cfg.pick(0.27, 0.4); 33], true), 0.05));
    for s in SIDES {
        let (p, q) = (dome(0.36 * s, 1.15, 0.12), dome(0.36 * s, 1.15, 1.0));
        let n = (q - p).unit() + UP * 0.35;
        o.push(add(Ellipsoid(p, v(0.6, 0.6, 0.34), basis(n, UP)), 0.04));
        o.push(add(hoop(p + n.unit() * 0.12, n, 0.58, cfg.pick(0.26, 0.38)), 0.04));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = rock(cfg);
    ops.extend(cairn());
    ops.extend(ibex(cfg, &Local(on([-3.0, -8.1, LEDGE - 0.1]), rot(0.0, 0.0, -40.0), 1.0)));
    ops.extend(body(cfg));
    ops.extend(axe(cfg));
    ops.extend(head(cfg));
    let crown = head_frame().p(0.0, 0.0, 3.9)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
