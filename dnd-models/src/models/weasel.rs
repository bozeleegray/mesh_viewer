//! Weasel (#1089), Tiny beast on a 25 mm base: pop goes the weasel. It has thrown the clown out of a jack-in-the-box, put on the
//! clown's cap and ruff and shoots up in front of the open lid, both forepaws flung out for applause. The clown stands on its
//! spring beside the box, bald, hands on its hips. The weasel is over life size, and the clown is larger than the box holds.
use crate::bases::{base_dims, bevel_base, one_body};
use crate::geom::{basis, linspace, modulo, rot, smoothstep, v, UP, V3};
use crate::kits::badger::locks;
use crate::kits::fur::{patch, weight, Cap, LockFur};
use crate::kits::limbs::limb;
use crate::kits::parts::{plank_floor, trim};
use crate::kits::place::{facing, Disc, Local};
use crate::kits::weasel::{Head, Paw};
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const H: f64 = 3.2; // height of the base
const SEED: u64 = 10893;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Half the width of the box, the height of its rim, and the floor inside it.
const HALF: f64 = 4.5;
const RIM: f64 = 6.6;
const INSIDE: f64 = 3.6;

/// A point with z above the base top.
fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Frame of the box: its middle on the base top, its front toward -y.
fn chest() -> Local {
    Local::new(above(0.7, 1.6, 0.0), rot(0.0, 0.0, 12.0), 1.0)
}

fn weasel_head() -> Head {
    Head { l: Local::new(chest().p(-0.2, -0.9, 15.7), rot(-6.0, 7.0, -8.0), 1.0), gape: 28.0, scowl: -0.12 }
}

// ------------------------------------------------------------------ the weasel

/// Bell with a slit, hanging toward `down`.
fn bell(cfg: &Cfg, c: V3, r: f64, down: V3) -> Vec<Op> {
    let mut ops = vec![add(Sphere(c, r), 0.04)];
    if !cfg.fdm {
        let across = basis(down, v(0.0, -1.0, 0.0)).0[0];
        ops.push(sub(rod(c + down * r - across * 0.4 * r, c + down * r + across * 0.4 * r, 0.12), 0.02));
        ops.push(add(Ring(c, down, r, 0.13), 0.03));
    }
    ops
}

/// The clown's cap between the ears: one horn hangs, the other is still on its way up.
fn cap(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let end = cfg.pick(0.36, 0.5);
    let mut ops = vec![
        add(l.ell([0.0, 0.35, 1.3], [1.15, 1.15, 0.95]), 0.05),
        add(l.vine(&[[-0.4, 0.35, 1.7], [-1.2, 0.35, 3.1], [-2.6, 0.3, 3.5], [-3.7, 0.2, 2.6]], &[0.85, 0.75, 0.55, end]), 0.2),
        add(l.vine(&[[0.4, 0.35, 1.7], [1.0, 0.4, 3.3], [2.1, 0.5, 4.4], [3.4, 0.5, 4.6]], &[0.85, 0.75, 0.55, end]), 0.2),
        // seam between the two halves, and the rolled brim
        sub(l.vine(&[[0.0, -0.8, 1.45], [0.0, -0.55, 1.95], [0.0, 0.35, 2.5]], &[cfg.pick(0.11, 0.17); 2]), 0.05),
        add(Ring(l.p(0.0, 0.35, 1.2), l.dir(0.0, 0.0, 1.0), 1.12, cfg.pick(0.3, 0.38)), 0.05),
    ];
    ops.extend(bell(cfg, l.p(-3.9, 0.15, 2.2), 0.62, l.dir(-0.3, 0.0, -1.0)));
    ops.extend(bell(cfg, l.p(3.85, 0.5, 4.6), 0.62, l.dir(1.0, 0.0, 0.0)));
    ops
}

/// Pleated ruff in the frame l, its folds `deep` at the edge.
fn ruff(l: &Local, r: f64, t: f64, folds: f64, deep: f64) -> Op {
    let q = *l;
    let sheet = move |p: V3| {
        let p = q.local(p);
        let d = p[0].hypot(p[1]);
        let wave = deep * smoothstep(0.45 * r, r, d) * (folds * p[1].atan2(p[0])).cos();
        0.6 * ((p[2] - wave).abs() - t / 2.0).max(d - r)
    };
    let e = V3::splat(r + t);
    add(Func(sheet, l.c - e, l.c + e), 0.08)
}

/// Returns the height of the crown (under the cap) above the base top.
fn weasel(cfg: &Cfg, f: &mut Field) -> Option<f64> {
    let (b, head) = (chest(), weasel_head());
    let l = head.l;
    // out of the box in one long S
    let spine = [b.p(0.0, 1.0, INSIDE - 0.4), b.p(0.6, 1.0, 6.0), b.p(0.8, 0.6, 8.6), b.p(0.3, 0.1, 11.0), b.p(-0.1, 0.0, 13.2), l.p(0.0, 1.3, 0.0)];
    let mut ops = vec![add(limb(&spine, &[2.3, 2.25, 1.95, 1.95, 1.5, 1.4], 10), 0.0)];
    ops.extend(head.mass());

    let paws = [
        // forepaws flung out, palms to the audience
        Paw { c: b.p(-5.5, -1.7, 13.3), m: facing(b.dir(-0.55, -0.15, 1.0), b.dir(0.1, 1.0, 0.1)), spread: 76.0 },
        Paw { c: b.p(5.4, -1.7, 14.4), m: facing(b.dir(0.4, -0.15, 1.0), b.dir(-0.1, 1.0, 0.1)), spread: 76.0 },
        // a hind foot over the front of the box
        Paw { c: b.p(2.1, -4.3, RIM + 0.45), m: facing(b.dir(0.1, -1.0, -0.4), b.dir(0.0, -0.4, 1.0)), spread: 50.0 },
    ];
    let legs = [
        (vec![b.p(-1.0, -0.2, 11.1), b.p(-3.3, -0.7, 10.0), b.p(-4.9, -1.5, 11.6), paws[0].c], [1.45, 1.1, 0.82, 0.7]),
        (vec![b.p(1.4, -0.2, 11.1), b.p(3.6, -0.7, 10.6), b.p(4.9, -1.5, 12.6), paws[1].c], [1.45, 1.1, 0.82, 0.7]),
        (vec![b.p(1.2, -0.2, 5.6), b.p(2.2, -1.9, 7.9), b.p(2.1, -3.2, RIM + 0.9), paws[2].c], [1.9, 1.4, 0.85, 0.7]),
    ];
    let mut segs: Vec<Cap> = Vec::new();
    for (q, r) in &legs {
        ops.push(add(limb(q, r, 10), 0.6));
        segs.extend((0..3).map(|i| (q[i], q[i + 1], r[i].min(r[i + 1] + 0.25))));
    }
    ops.extend(paws.iter().flat_map(Paw::mass));
    // the tail, over the left side of the box and down to the floor
    let tail = [b.p(1.2, 1.8, 5.2), b.p(2.8, 2.3, 7.2), b.p(4.4, 2.5, 7.25), b.p(5.25, 2.4, 6.0), b.p(5.3, 2.1, 3.8), b.p(6.0, 1.6, 1.9), b.p(7.3, 0.9, 0.95)];
    ops.push(add(limb(&tail, &[1.1, 0.95, 0.85, 0.85, 0.9, 0.85, 0.5], 8), 0.4));
    f.apply_ops(&ops);
    f.map(|_, d| d.clamp(-3.0, 3.0));
    f.blur(0.12 / f.h);
    let crown = f.surface_point(l.c, UP, 5.0)?[2] - H;

    // the coat runs down trunk, legs and tail; short on the pale throat and belly
    let tail_caps: Vec<Cap> = tail[1..].windows(2).map(|w| (w[0], w[1], 0.8)).collect();
    let flow = |p: V3| {
        let mut d = v(0.0, 0.12, -1.0).unit();
        for &(a, b, r) in &segs {
            d = d.lerp((b - a).unit(), 0.8 * weight(p, &[(a.lerp(b, 0.35), b, r)]));
        }
        for &c in &tail_caps {
            d = d.lerp((c.1 - c.0).unit(), weight(p, &[c]));
        }
        d.unit()
    };
    let bare: Vec<Cap> = [(l.p(0.0, 0.0, 0.0), l.p(0.0, -4.0, -0.6), 1.7), (l.p(0.0, -0.4, -1.0), head.jaw().p(0.0, -2.6, 0.0), 0.9)]
        .into_iter()
        .chain(paws.iter().map(|p| (p.c, p.c + p.m * v(0.0, -1.2, 0.0), 0.8)))
        .collect();
    let wide = cfg.pick(1.0, 1.4);
    let size = |p: V3| {
        let q = b.local(p);
        if weight(p, &tail_caps) > 0.5 {
            (1.6, 0.34 * wide)
        } else if weight(p, &segs) > 0.5 && (q[0].abs() > 2.6 || q[1] < -1.8) {
            (0.9, 0.28 * wide)
        } else {
            let belly = smoothstep(-0.6, -1.5, q[1]) * smoothstep(1.9, 1.1, (q[0] - 0.5).abs());
            (1.4 - 0.6 * belly, (0.38 - 0.1 * belly) * wide)
        }
    };
    locks(cfg, f, &mut Rng::new(SEED), |p| weight(p, &bare) < 0.4 && (p[2] > H + INSIDE + 1.6 || weight(p, &tail_caps) > 0.5 && p[2] > H + 0.6), flow, size);
    let short = |caps: Vec<Cap>, flow: V3, amp: f64, seed: u64| LockFur::new(cfg, caps, flow, 0.25, 0.6, amp, seed);
    patch(f, &short(vec![(l.p(0.0, 0.6, 0.0), l.p(0.0, -3.1, -0.2), 1.7)], l.dir(0.0, 1.0, 0.1), 0.085, SEED + 1), &[(l.p(0.0, -3.4, -0.3), l.p(0.0, -4.2, -0.3), 0.5)], 0.6);
    patch(f, &short(paws.iter().map(|p| (p.c, p.c + p.m * v(0.0, -0.8, 0.0), 0.9)).collect(), b.dir(0.0, -0.3, -1.0), 0.05, SEED + 2), &[], 0.6);

    for (i, p) in paws.iter().enumerate() {
        p.claws(cfg, f);
        if i < 2 {
            // pads on the palm
            f.add(Ellipsoid(p.c - p.m * v(0.0, 0.0, 0.5), v(0.5, 0.42, 0.24), p.m), 0.06);
            for (x, y) in [(-0.62, -0.72), (0.0, -0.95), (0.62, -0.72)] {
                f.add(Ellipsoid(p.c + p.m * v(x, y, -0.42), v(0.24, 0.26, 0.2), p.m), 0.05);
            }
        }
    }
    head.features(cfg, f);
    let neck = Local::new(b.p(0.05, -0.05, 12.4), b.r * rot(9.0, 0.0, 0.0), 1.0);
    let mut ops = cap(cfg, &l);
    ops.push(ruff(&neck, 2.75, cfg.pick(0.75, 1.0), cfg.pick(9.0, 7.0), cfg.pick(0.42, 0.36)));
    f.apply_ops(&ops);
    Some(crown)
}

// ------------------------------------------------------------------ the box

/// Letters of POP as lines, 1.6 wide and 3.4 high.
fn letter(c: char) -> Vec<Vec<[f64; 2]>> {
    if c == 'P' {
        vec![vec![[-0.7, -1.7], [-0.7, 1.7]], vec![[-0.7, 1.7], [0.2, 1.7], [0.75, 1.25], [0.75, 0.45], [0.2, 0.0], [-0.7, 0.0]]]
    } else {
        vec![(0..=16).map(|k| TAU * f64::from(k) / 16.0).map(|a| [0.8 * a.cos(), 1.7 * a.sin()]).collect()]
    }
}

/// Painted box, its lid thrown back, the crank at its right side.
fn toy_box(cfg: &Cfg) -> Vec<Op> {
    let b = chest();
    let mid = (RIM - 0.2) / 2.0;
    let mut ops = vec![
        add(b.cuboid([0.0, 0.0, mid], [HALF, HALF, RIM - mid], 0.2), 0.0),
        sub(b.cuboid([0.0, 0.0, INSIDE + 3.0], [HALF - 1.0, HALF - 1.0, 3.0], 0.3), 0.05),
    ];
    // sunk panel on each side: POP in front, a diamond on the others
    let face = HALF - 0.28;
    for k in 0..4 {
        let l = Local::new(b.c, b.r * rot(0.0, 0.0, 90.0 * f64::from(k)), 1.0);
        ops.push(sub(l.cuboid([0.0, -HALF, 3.45], [3.75, 0.28, 2.45], 0.08), 0.04));
        if k > 0 {
            ops.push(add(l.cuboid_r([0.0, -face, 3.45], [1.5, 0.3, 1.5], 0.08, rot(0.0, 45.0, 0.0)), 0.04));
            continue;
        }
        let r = cfg.pick(0.34, 0.42);
        for (c, x) in [('P', -2.55), ('O', 0.0), ('P', 2.55)] {
            for line in letter(c) {
                let q: Vec<V3> = line.iter().map(|&[u, w]| l.p(x + u, -face, 3.45 + w)).collect();
                ops.push(add(Tube::new(&q, &vec![r; q.len()], true), 0.03));
            }
        }
    }
    // the lid leans back on two hinges; a sunburst on its inside
    let lid = Local::new(b.p(0.0, HALF - 0.4, RIM - 0.2), b.r * rot(-18.0, 0.0, 0.0), 1.0);
    let t = cfg.pick(0.5, 0.65);
    ops.push(add(lid.cuboid([0.0, 0.0, 3.9], [HALF, t, 4.5], 0.2), 0.05));
    ops.push(sub(lid.cuboid([0.0, -t, 4.3], [3.75, 0.2, 3.4], 0.08), 0.04));
    let c = [0.0, 0.18 - t, 4.3];
    for k in 0..12 {
        let (s, u) = (TAU * f64::from(k) / 12.0).sin_cos();
        let far = if k % 2 == 0 { 3.3 } else { 2.3 };
        ops.push(add(lid.cone(c, [far * s, c[1], c[2] + far * u], cfg.pick(0.5, 0.55), cfg.pick(0.24, 0.36)), 0.03));
    }
    for x in SIDES {
        ops.push(add(rod(b.p(x * 2.8 - 0.8, HALF + 0.1, RIM - 0.1), b.p(x * 2.8 + 0.8, HALF + 0.1, RIM - 0.1), 0.5), 0.06));
    }
    // crank
    let r = cfg.pick(0.45, 0.55);
    ops.extend([
        add(b.disc([-HALF + 0.4, 0.0, 3.45], [-HALF - 0.5, 0.0, 3.45], 1.05, 0.95, 0.1), 0.05),
        add(b.cone([-HALF, 0.0, 3.45], [-HALF - 1.3, 0.0, 3.45], r, r), 0.05),
        add(b.cone([-HALF - 1.3, 0.0, 3.45], [-HALF - 1.3, -1.9, 4.7], r, r), 0.05),
        add(b.cone([-HALF - 1.3, -1.9, 4.7], [-HALF - 2.1, -1.9, 4.7], r, r), 0.05),
        add(b.ell([-HALF - 2.4, -1.9, 4.7], [0.95, 0.8, 0.8]), 0.05),
    ]);
    ops
}

// ------------------------------------------------------------------ what lies around it

/// The clown that lived in the box: a wooden head and trunk on a spring.
fn clown(cfg: &Cfg) -> Vec<Op> {
    let l = Local::new(above(-5.6, -6.6, 0.4), rot(0.0, 0.0, 38.0), 1.0);
    let wire = cfg.pick(0.34, 0.45);
    let turns = cfg.pick(2.75, 2.2);
    let coil: Vec<V3> = linspace(0.0, 1.0, 56).map(|t| (t, TAU * turns * t)).map(|(t, a)| l.p(1.02 * a.cos(), 1.02 * a.sin(), 0.6 + 2.9 * t)).collect();
    let mut ops = vec![
        add(l.disc([0.0, 0.0, -0.6], [0.0, 0.0, 0.5], 1.75, 1.65, 0.12), 0.0),
        add(l.cone([0.0, 0.0, 0.3], [0.0, 0.0, 3.8], 0.74, 0.74), 0.05), // the peg that keeps the spring straight
        add(Tube::new(&coil, &vec![wire; coil.len()], true), 0.04),
        add(l.disc([0.0, 0.0, 3.4], [0.0, 0.0, 5.3], 1.35, 0.85, 0.25), 0.05),
        add(l.sphere([0.0, 0.0, 6.75], 1.5), 0.1),
        add(l.sphere([0.0, -1.6, 6.7], cfg.pick(0.42, 0.5)), 0.04), // nose
        // the mouth, corners down
        sub(l.vine(&[[-0.6, -1.05, 5.85], [0.0, -1.34, 6.1], [0.6, -1.05, 5.85]], &[cfg.pick(0.14, 0.2); 2]), 0.04),
        // the last hair on its head
        add(l.vine(&[[0.0, 0.1, 8.0], [0.1, 0.0, 8.7], [0.6, -0.2, 9.1], [0.9, -0.3, 8.7]], &[cfg.pick(0.3, 0.42), cfg.pick(0.25, 0.42)]), 0.06),
    ];
    for z in [4.0, 4.65] {
        ops.push(add(l.sphere([0.0, -1.28 + 0.25 * (z - 3.4), z], cfg.pick(0.24, 0.3)), 0.03)); // buttons
    }
    for x in SIDES {
        let r = cfg.pick(0.4, 0.52);
        ops.extend([
            // hands on its hips
            add(l.vine(&[[x * 0.7, 0.0, 4.9], [x * 2.0, 0.15, 4.6], [x * 1.95, -0.05, 3.9], [x * 1.1, -0.4, 3.7]], &[r, r, r]), 0.08),
            add(l.sphere([x * 1.15, -0.45, 3.7], r + 0.1), 0.05),
            // tuft of hair over the ear
            add(l.sphere([x * 1.45, 0.25, 6.9], 0.55), 0.06),
            add(l.sphere([x * 1.35, 0.45, 7.45], 0.45), 0.06),
            add(l.sphere([x * 0.55, -1.27, 7.0], cfg.pick(0.3, 0.36)), 0.02), // eye
            add(l.cone([x * 0.22, -1.42, 7.22], [x * 0.9, -0.98, 7.45], cfg.pick(0.24, 0.34), cfg.pick(0.22, 0.32)), 0.04), // brow
            add(l.sphere([x * 0.85, -1.1, 6.35], 0.36), 0.08), // cheek
        ]);
    }
    ops
}

/// Toy block with a W on it.
fn block(cfg: &Cfg) -> Vec<Op> {
    let l = Local::new(above(5.7, -6.2, 1.5), rot(0.0, 0.0, 24.0), 1.0);
    let mut ops = vec![add(l.cuboid([0.0; 3], [1.45; 3], 0.18), 0.0)];
    let w: Vec<V3> = [(-0.85, 0.8), (-0.42, -0.75), (0.0, 0.35), (0.42, -0.75), (0.85, 0.8)].iter().map(|&(x, z)| l.p(x, -1.45, z)).collect();
    let r = cfg.pick(0.22, 0.3);
    ops.push(if cfg.fdm { sub(Tube::new(&w, &[r; 5], true), 0.03) } else { add(Tube::new(&w, &[r; 5], true), 0.03) });
    ops.push(sub(Ring(l.p(0.0, 0.0, 1.45), UP, 0.85, cfg.pick(0.17, 0.22)), 0.04));
    ops.push(sub(l.cuboid_r([1.45, 0.0, 0.0], [0.2, 0.7, 0.7], 0.05, rot(45.0, 0.0, 0.0)), 0.04));
    ops
}

/// Spinning top on its side.
fn top(cfg: &Cfg) -> Vec<Op> {
    let (tip, d) = (above(-0.9, -9.4, 0.4), v(0.735, 0.17, 0.656).unit());
    let r = cfg.pick(0.4, 0.52);
    let mut ops = vec![
        add(Disc::new(tip, tip + d * 1.75, 0.3, 1.55), 0.05),
        add(Disc::new(tip + d * 1.65, tip + d * 2.6, 1.55, 0.7), 0.1),
        add(Cone(tip + d * 2.4, tip + d * 3.7, r, r), 0.06),
        add(Sphere(tip + d * 3.75, r + 0.12), 0.05),
    ];
    for s in [0.75, 1.25] {
        ops.push(sub(Ring(tip + d * s, d, 0.3 + 1.25 * s / 1.75, 0.12), 0.03));
    }
    ops
}

/// Ball sewn from six strips.
fn ball(cfg: &Cfg) -> Vec<Op> {
    let (c, r) = (above(-8.2, 3.9, 1.85), 1.65);
    let m = rot(28.0, 20.0, 0.0);
    let (wide, deep) = (cfg.pick(0.17, 0.24), cfg.pick(0.16, 0.2));
    let skin = move |p: V3| {
        let q = m.inv(p - c);
        let a = modulo(q[1].atan2(q[0]), TAU / 6.0) - TAU / 12.0;
        let seam = (TAU / 12.0 - a.abs()) * q[0].hypot(q[1]);
        0.8 * (q.len() - r + deep * smoothstep(wide, 0.0, seam))
    };
    vec![add(Func(skin, c - V3::splat(r), c + V3::splat(r)), 0.05), add(Ellipsoid(c + m.0[2] * r, v(0.5, 0.5, 0.22), m), 0.05)]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let r = DIAM / 2.0;
    let mut f = Field::new(above(-r, -r, -0.7), above(r, r, 22.4), cfg.vox(cfg.pick(0.09, 0.1)));
    // the weasel first: its fur must not run over the box
    let crown = weasel(cfg, &mut f).ok_or("no head")?;
    let mut room = f.like();
    let planks = plank_floor(SEED + 4, base_dims(DIAM).2 - 0.2);
    let (lo, hi) = planks.bbox();
    room.add(Func(move |p: V3| planks.at(p - UP * H), lo + UP * H, hi + UP * H), 0.0);
    for part in [toy_box(cfg), clown(cfg), block(cfg), top(cfg), ball(cfg)] {
        room.apply_ops(&part);
    }
    f.merge(&room);
    trim(&mut f, DIAM);
    f.fill_voids();
    let mut built: Built = one_body(&[bevel_base(DIAM, cfg), f.to_solid()?.simplify(0.006)])?.into();
    built.info.push(("top", crown));
    Ok(built)
}
