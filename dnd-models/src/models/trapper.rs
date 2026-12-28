//! Trapper (#1789), half-orc, Medium NPC, 25 mm base: she limps home, a hand on the knee and the crossbow over the shoulder.
//! Her own trap has bitten her snowshoe in two. One hare hangs at her belt; another watches from the stump.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::{boot_leg, circle, coat, fur, hand, hem_fur, hood, sleeve, sleeve_on, trap, woman, Eyes};
use crate::kits::courtly::crossbow;
use crate::kits::folk::*;
use crate::kits::garb::rabbit_ops;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Func, Op};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SNOW: f64 = 0.8;
/// Scale of the crossbow.
const BOW: f64 = 0.9;

// ---------------------------------------------------------------- frames

/// Trunk from the pelvis up, bent toward the hurt leg.
fn trunk() -> Local {
    Local(at(-0.1, 1.6, 9.8), rot(20.0, 0.0, 0.0) * rot(0.0, 2.0, 0.0), 1.0)
}
/// Head up, turned to the hare on the stump.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.4, 11.35), rot(0.0, 0.0, 18.0) * rot(3.0, 0.0, 0.0), 1.03)
}
/// The right hand on the stock, and the way the crossbow points: up and back over the shoulder, away from the head.
fn hold() -> (V3, V3) {
    (at(-3.4, -4.0, 14.9), v(-0.28, 0.82, 0.5).unit())
}
/// The snowshoe under her right foot.
fn right_shoe() -> Local {
    Local(at(-2.4, 3.6, SNOW + 0.35), rot(0.0, 0.0, -8.0), 1.0)
}
/// Trap and stump.
fn trap_frame() -> Local {
    Local(at(-4.9, -6.6, SNOW - 0.15), rot(0.0, 0.0, -24.0), 1.0)
}
const STUMP: (f64, f64, f64) = (7.3, -3.9, 3.7);

// ---------------------------------------------------------------- base

/// Deep snow: the tracks of snowshoes behind her, a hole where the bare boot has sunk in.
fn snow(cfg: &Cfg) -> Op {
    let (big, small) = (Noise2::new(3.2, 1789), Noise2::new(0.8, 1790));
    let fine = cfg.pick(0.07, 0.03);
    let web = cfg.pick(0.1, 0.0);
    ground(base_dims(DIAM).2, 1.7, move |x, y| {
        let mut z = SNOW + 0.28 * big.at(x, y) + fine * small.at(x, y);
        for (cx, cy, turn) in [(4.0, 8.0, 6.0f64), (-8.6, -0.6, -12.0)] {
            let (s, c) = turn.to_radians().sin_cos();
            let (u, w) = (c * (x - cx) + s * (y - cy), -s * (x - cx) + c * (y - cy));
            let k = ((1.0 - half(w).max(0.01).recip() * u.abs()) / 0.2).clamp(0.0, 1.0) * f64::from(half(w) > 0.0);
            let net = web * ((4.2 * (u + w)).cos().max((4.2 * (u - w)).cos()));
            z += k * (SNOW - 0.5 + net - z);
        }
        // rim pushed up round the boot
        let d = ((x - 2.6) / 1.5).hypot((y + 2.0) / 2.6);
        z + 0.45 * (-((d - 1.15) / 0.22).powi(2)).exp()
    })
}

/// Half width of a snowshoe at y (its nose at -4.2, the end of its tail at 4.6), 0 beyond.
fn half(y: f64) -> f64 {
    interp(y, &[(-4.25, 0.0), (-4.0, 0.65), (-3.4, 1.2), (-2.4, 1.6), (-1.2, 1.7), (0.4, 1.45), (2.0, 0.85), (3.2, 0.4), (4.6, 0.2), (4.61, 0.0)])
}

/// Snowshoe in the frame l, its nose toward -y, between y0 and y1: bent frame, webbing, two bars. The ends are splintered
/// where it is broken.
fn snowshoe(cfg: &Cfg, l: Local, y0: f64, y1: f64) -> Vec<Op> {
    let r = cfg.pick(0.4, 0.52);
    let th = cfg.pick(0.27, 0.42);
    let web = cfg.pick(0.13, 0.08);
    let net = move |p: V3| {
        let q = l.local(p);
        let cords = web * (5.2 * (q[0] + q[1])).cos().max((5.2 * (q[0] - q[1])).cos());
        let torn = 0.3 * (6.0 * q[0]).sin();
        smax(smax((q[0].abs() - half(q[1])) * 0.7, (y0 - q[1] + torn).max(q[1] - y1 + torn), 0.1), q[2].abs() - th - cords, 0.1) * 0.8
    };
    let c = l.p(0.0, 0.5 * (y0 + y1), 0.0);
    let e = l.r.extent(v(2.0, 0.5 * (y1 - y0) + 0.4, 0.7));
    let mut o = vec![add(Func(net, c - e, c + e), 0.05)];
    let (a, b) = (y0.max(-4.1), y1.min(4.6));
    for s in [-1.0, 1.0] {
        let line: Vec<V3> = linspace(a, b, 15).map(|y| l.p(s * half(y), y, 0.0)).collect();
        o.push(add(curve(&line, &[r]), 0.06));
        for (y, dir) in [(y0, -1.0), (y1, 1.0)] {
            if y > -4.0 && y < 4.5 {
                // splinters
                let x = s * half(y);
                o.push(add(l.cone([x, y, 0.0], [x + 0.25 * s, y + dir * (0.9 + 0.3 * s), 0.25], r, cfg.tip(0.12)), 0.05));
                o.push(add(l.cone([x, y, 0.0], [x - 0.3 * s, y + dir * 0.7, -0.05], 0.8 * r, cfg.tip(0.12)), 0.05));
            }
        }
    }
    for y in [-2.3, 0.6] {
        if y > a && y < b {
            o.push(add(l.cone([-half(y), y, 0.05], [half(y), y, 0.05], r, r), 0.05));
        }
    }
    o
}

/// The trap, shut on the front half of the left snowshoe; the tail half lies behind.
fn accident(cfg: &Cfg) -> Vec<Op> {
    let l = trap_frame();
    let mut o = trap(cfg, &l, 2.2, false);
    o.extend(snowshoe(cfg, Local(l.p(0.0, 0.05, 1.9), l.r * rot(-84.0, 0.0, 0.0) * rot(0.0, 9.0, 0.0), 1.0), -4.3, 0.9));
    o.extend(snowshoe(cfg, Local(at(7.6, 3.6, SNOW + 0.3), rot(4.0, 0.0, 62.0), 1.0), 0.2, 4.7));
    // chain to a stake in the snow
    let line = [l.p(-3.4, 0.0, 0.35), l.p(-4.0, 1.0, 0.45), l.p(-3.9, 2.2, 0.5)];
    let r = cfg.pick(0.27, 0.42);
    o.push(add(curve(&line, &[r]), 0.04));
    if !cfg.fdm {
        for (i, w) in spline(&line, 6).windows(2).enumerate().step_by(2) {
            let d = (w[1] - w[0]).unit();
            o.push(add(hoop(w[0], if i % 4 == 0 { UP } else { d.cross(UP) }, 0.34, 0.2), 0.03));
        }
    }
    o.push(add(Cone(line[2] - UP * 0.8, line[2] + UP * 1.2, 0.42, 0.52), 0.06));
    o
}

/// Stump with a cap of snow behind the hare.
fn stump(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(STUMP.0, STUMP.1, SNOW - 0.2), rot(4.0, -3.0, 0.0), 1.0);
    let h = STUMP.2;
    let bark = cfg.pick(0.16, 0.12);
    let wood = move |p: V3| {
        let q = l.local(p);
        let a = q[0].atan2(q[1]);
        let r = 2.05 + 0.75 * (-q[2] / 0.9).exp() * (0.6 + 0.4 * (5.0 * a).cos()) + bark * (13.0 * a + 0.9 * (1.6 * q[2]).sin()).cos();
        smax(q[0].hypot(q[1]) - r, (q[2] - h).max(-0.4 - q[2]), 0.12) * 0.7
    };
    let mut o = vec![add(Func(wood, l.p(-3.6, -3.6, -0.6), l.p(3.6, 3.6, h + 0.3)), 0.12)];
    if !cfg.fdm {
        for r in [0.7, 1.2, 1.65] {
            o.push(sub(hoop(l.p(0.1, -0.1, h), l.dir(0.0, 0.0, 1.0), r, 0.09), 0.03));
        }
    }
    o.push(add(l.ell_r([0.7, 1.2, h], [1.2, 0.9, 0.45], rot(0.0, 0.0, -30.0)), 0.3));
    o
}

/// The hare that got away, sitting up, one ear bent.
fn hare(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(STUMP.0, STUMP.1, SNOW + STUMP.2 - 0.3), rot(0.0, 0.0, -38.0), 0.95);
    let mut o = vec![
        add(union![0.4; l.ell_r([0.0, 0.35, 1.25], [0.98, 1.1, 1.35], rot(-14.0, 0.0, 0.0)), l.ell([0.0, -0.2, 2.1], [0.75, 0.75, 0.9])], 0.1),
        add(l.ell([0.0, -0.55, 3.2], [0.68, 0.85, 0.68]), 0.15),
        add(l.ell([0.0, -1.2, 3.02], [0.42, 0.42, 0.4]), 0.12),
        add(l.sphere([0.0, 1.4, 0.6], 0.5), 0.08),
        // one ear up, the other bent over at the tip
        add(l.tube(&[[-0.32, -0.3, 3.6], [-0.5, -0.05, 4.6], [-0.48, 0.05, 5.7]], &[0.36, 0.46, cfg.pick(0.28, 0.45)]), 0.1),
        add(l.tube(&[[0.32, -0.3, 3.6], [0.55, -0.05, 4.6], [1.0, -0.1, 5.1], [1.5, -0.2, 4.8]], &[0.36, 0.44, 0.4, cfg.pick(0.28, 0.45)]), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 0.85, 0.3, 0.75], [0.5, 1.0, 0.85], rot(-20.0, 0.0, 0.0)), 0.1)); // haunch
        o.push(add(l.cone([s * 0.75, 0.3, 0.2], [s * 0.72, -1.15, 0.15], 0.36, cfg.pick(0.32, 0.45)), 0.08));
        o.push(add(l.tube(&[[s * 0.5, -0.6, 2.1], [s * 0.42, -1.1, 1.55], [s * 0.35, -1.2, 1.15]], &[0.36, cfg.pick(0.31, 0.42), cfg.pick(0.3, 0.42)]), 0.06));
        if !cfg.fdm {
            o.push(add(l.sphere([s * 0.58, -0.85, 3.35], 0.19), 0.02));
        }
    }
    if !cfg.fdm {
        o.push(sub(l.tube(&[[-0.42, -0.62, 4.0], [-0.55, -0.48, 4.7], [-0.5, -0.32, 5.4]], &[0.14]), 0.05));
        o.push(sub(l.cone([0.0, -1.62, 3.08], [0.0, -1.58, 2.8], 0.07, 0.07), 0.02));
    }
    o
}

// ---------------------------------------------------------------- the trapper

fn body(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let mut o = Vec::new();
    // right foot on its snowshoe, tied on with a strap; left boot in the snow
    let q = right_shoe();
    let f = q.dir(0.0, -1.0, 0.0);
    let ankle = q.p(0.0, 0.5, 1.5);
    o.extend(boot_leg(cfg, at(-1.5, 1.8, 9.4), ankle, f, f + v(-0.25, 0.0, 0.0), 91));
    o.push(add(curve(&[q.p(-1.35, -0.8, 0.1), q.p(-0.9, -0.9, 1.3), q.p(0.0, -1.0, 1.75), q.p(0.9, -0.9, 1.3), q.p(1.35, -0.8, 0.1)], &[cfg.pick(0.32, 0.46)]), 0.06));
    let knee = v(0.15, -1.0, 0.35);
    let (hip, foot) = (at(1.3, 1.5, 9.4), at(2.4, -1.2, SNOW + 0.85));
    o.extend(boot_leg(cfg, hip, foot, v(0.2, -1.0, 0.0), knee, 92));
    let k = two_bone(hip, foot, 4.35, 4.2, knee).0;
    let c = coat(t, -2.9, 0.9, 0.05);
    let mut trim = hem_fur(cfg, &c, 93);
    trim.push(add(c.band(0.0, 360.0, 1.2, 0.12, cfg.pick(0.44, 0.54)), 0.12));
    let b = c.on(6.0, 1.2, 0.4).0;
    trim.push(add(hoop(b, c.on(6.0, 1.2, 0.4).1, 0.62, cfg.pick(0.27, 0.4)), 0.05));
    // front laced with toggles
    trim.push(sub(curve(&c.line(&[(0.0, 8.0), (0.0, 5.0), (0.0, 2.0)], 0.06), &[cfg.pick(0.14, 0.2)]), 0.06));
    for z in [3.2, 4.8, 6.4] {
        let (q, n) = c.on(0.0, z, 0.22);
        let w = n.cross(UP).unit() * 0.7;
        trim.push(add(Cone(q - w, q + w, cfg.pick(0.32, 0.48), cfg.pick(0.32, 0.48)), 0.05));
    }
    // the hare at the right hip, the second trap behind the left one
    let tie = c.on(-72.0, 1.0, 0.55).0;
    trim.push(add(hoop(tie, UP, 0.42, cfg.pick(0.26, 0.4)), 0.05));
    trim.extend(rabbit_ops(cfg, tie, v(-0.2, 0.05, -1.0), v(-0.7, -1.0, 0.0), 0.95));
    let (p, n) = c.on(118.0, -2.6, 0.75);
    let y = v(n[0], n[1], 0.0).unit();
    let s = Local(p, M3([UP.cross(y), y * -1.0, UP]), 0.8);
    trim.extend(trap(cfg, &s, 1.7, false));
    trim.push(add(Cone(s.p(0.0, 0.0, 2.2), c.on(118.0, 1.2, 0.2).0, cfg.pick(0.3, 0.44), cfg.pick(0.3, 0.44)), 0.06));
    // neck, shoulders, coat, collar
    o.push(add(Cone(t.p(0.0, 0.3, 8.0), l.p(0.0, 0.4, -1.3), 1.5, 1.4), 0.4));
    o.push(add(t.cone([-2.6, 0.1, 7.0], [2.6, 0.1, 7.0], 1.5, 1.5), 0.5));
    o.push(add(c, 0.25));
    o.extend(trim);
    let (p, x) = circle(t.p(0.0, 0.15, 8.5), t.r, 1.95, 1.85);
    o.extend(fur(cfg, &p, &x, 0.62, 0.85, UP * -0.5, 94));
    // left hand on the knee
    let sh = t.p(3.0, 0.1, 6.9);
    let h = k + v(0.15, -0.1, 1.72);
    let f = v(-0.15, -0.9, -0.35).unit();
    let (e, w) = two_bone(sh, h - f * 0.75 + UP * 0.95, 4.5, 4.2, v(1.0, 0.45, 0.0));
    o.extend(sleeve_on(cfg, [sh, e, w], (0.74, 0.64), 95));
    o.push(add(Cone(w, h - f * 0.35, 0.64, 0.58), 0.2));
    o.extend(hand(cfg, h, f, v(0.0, 0.35, -1.0), 1.12, true, [(26.0, 1.0), (27.0, 1.05), (28.0, 1.0), (30.0, 0.95)], 0.15));
    // right hand on the stock
    let (c, a) = hold();
    o.extend(sleeve(cfg, -1.0, t.p(-3.0, 0.1, 6.9), c, -a, 0.5, v(-0.6, 0.2, -1.0), false, 96));
    o
}

/// The crossbow; the hand is behind its trigger.
fn weapon(cfg: &Cfg) -> Vec<Op> {
    let (c, a) = hold();
    let mut o = Vec::new();
    crossbow(cfg, &mut o, c + a * (1.5 * BOW) + UP * 0.2, a, BOW);
    o
}

/// Teeth clenched at the hare; tusks, an old scar through the brow; the hood is the head of a wolf.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mouth = [[-0.62, -1.86, -1.5], [-0.2, -2.1, -1.36], [0.25, -2.1, -1.36], [0.66, -1.84, -1.42]];
    let mut o = woman(cfg, &l, Eyes::Open(0.1, -0.08), [(0.42, 0.04), (0.42, 0.14)], &mouth);
    // broad jaw, heavy brow, flat nose
    o.push(add(l.ell([0.0, -1.0, -1.6], [1.45, 1.05, 0.7]), 0.35));
    o.push(add(l.tube(&[[-1.25, -1.55, 0.5], [-0.5, -1.92, 0.5], [0.0, -1.9, 0.38], [0.5, -1.92, 0.5], [1.25, -1.55, 0.5]], &[0.28]), 0.15));
    o.push(add(l.ell([0.0, -2.22, -0.6], [0.5, 0.26, 0.26]), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.56, -1.95, -1.66], [s * 0.66, -2.2, -1.35], [s * 0.63, -2.16, -0.92]], &[cfg.pick(0.24, 0.36), cfg.pick(0.22, 0.36), cfg.tip(0.12)]), 0.05));
        // hair at the temples
        o.push(add(l.tube(&[[s * 0.4, -1.45, 1.7], [s * 1.15, -1.4, 1.2], [s * 1.65, -1.0, 0.2], [s * 1.75, -0.95, -1.2], [s * 1.6, -1.35, -2.4]], &[cfg.pick(0.36, 0.46), 0.45, 0.45, 0.42, cfg.pick(0.27, 0.45)]), 0.12));
    }
    if !cfg.fdm {
        o.push(sub(l.tube(&[[-1.05, -1.9, 1.15], [-0.8, -2.2, 0.55], [-0.95, -2.0, -0.5], [-0.85, -1.98, -0.85]], &[0.11]), 0.03));
    }
    o.extend(hood(cfg, &l, 97));
    // the wolf's muzzle over her forehead, its ears and shut eyes
    let w = Local(l.p(0.0, -0.3, 2.75), l.r * rot(12.0, 0.0, 0.0), l.s);
    o.push(add(union![0.5; w.ell([0.0, 0.3, 0.1], [1.75, 1.5, 0.85]), w.cone([0.0, -0.9, 0.1], [0.0, -2.3, 0.0], 0.82, 0.52)], 0.2));
    o.push(add(w.ell([0.0, -2.75, 0.22], [0.4, 0.3, 0.32]), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(w.cone([s * 1.15, 0.7, 0.5], [s * 1.6, 1.0, 2.2], 0.68, cfg.pick(0.25, 0.45)), 0.12));
        if !cfg.fdm {
            o.push(sub(w.cone([s * 1.2, 0.15, 0.85], [s * 1.55, 0.6, 1.75], 0.28, 0.1), 0.06));
            o.push(sub(w.tube(&[[s * 0.45, -0.98, 0.78], [s * 0.75, -0.72, 0.72], [s * 1.12, -0.5, 0.75]], &[0.12]), 0.04));
            for i in 0..3 {
                let x = s * (0.3 + 0.45 * i as f64);
                o.push(sub(w.tube(&[[x, -0.3, 1.05 - 0.12 * i as f64], [1.05 * x, 0.5, 1.0 - 0.1 * i as f64], [1.1 * x, 1.4, 0.65]], &[0.1]), 0.06));
            }
        }
        // upper teeth along the edge of the muzzle
        for y in cfg.choose(vec![-2.2, -1.7, -1.2], vec![-1.9]) {
            o.push(add(w.cone([s * 0.48, y, -0.3], [s * 0.5, y, -0.95], cfg.pick(0.22, 0.4), cfg.tip(0.12)), 0.05));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![snow(cfg)];
    ops.extend(stump(cfg));
    ops.extend(accident(cfg));
    ops.extend(snowshoe(cfg, right_shoe(), -4.3, 4.7));
    ops.extend(hare(cfg));
    ops.extend(weapon(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    let crown = head_frame().p(0.0, 0.2, 3.7)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
