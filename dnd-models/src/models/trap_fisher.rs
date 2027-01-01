//! Trap Fisher (#1796), Medium lizardfolk NPC, 25 mm base: she lifts her trap to see what is in it. What was in it sits on the end
//! of her snout, claws up, and she squints at it. A turtle has come to the platform for whatever falls off.
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::folk::{at, curve, finish, hoop, interp, mix, round, two_bone, Local, H};
use crate::kits::goblin::grip_hand_ops;
use crate::kits::lizard;
use crate::kits::marsh_folk::{coil, deck, mire, POOL};
use crate::kits::monster::lizardfolk::{self, scale_pass, Regions, Scute, Spine};
use crate::kits::monster::num::arclen;
use crate::kits::parts::rope;
use crate::kits::steppe_folk::reach;
use crate::kits::undead::spline;
use crate::sdf::{add, ops_bounds, smax, sub, Cone, Ellipsoid, Field, Func, Op, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Top of the platform over the base top, and its front edge.
const DECK: f64 = 1.5;
const FRONT: f64 = -6.9;
/// Length of a trap.
const LONG: f64 = 5.4;
/// Where the spear stands.
const SPEAR: (f64, f64) = (7.5, -3.9);

fn on(x: f64, y: f64, z: f64) -> V3 {
    at(x, y, DECK + z)
}
/// Trunk from the pelvis up.
fn trunk() -> Local {
    Local(on(0.2, 0.9, 13.6), rot(11.0, -2.0, 5.0), 1.0)
}
/// Head: turned a little to the trap.
fn head_frame() -> Local {
    Local(on(-0.3, -2.9, 26.6), rot(-3.0, 4.0, -13.0), 1.0)
}
/// The right hand on the bail of the trap.
fn bail() -> V3 {
    on(-7.1, -4.7, 21.6)
}
/// The left hand on the spear.
fn grasp() -> V3 {
    on(SPEAR.0, SPEAR.1, 17.2)
}

// ---------------------------------------------------------------- scene

/// Radius of a trap at the distance z from its tail.
fn girth(z: f64) -> f64 {
    interp(z, &[(0.0, 0.75), (0.9, 1.05), (2.4, 1.5), (4.0, 1.72), (LONG, 1.8)])
}

/// Wicker trap in the frame l: its tail at the origin, its mouth, a funnel, at z = LONG.
fn trap(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let l = *l;
    let n = cfg.pick(9.0, 7.0);
    let row = cfg.pick(0.62, 0.85);
    let weave = move |p: V3| {
        let q = l.local(p);
        let (r, a) = (q[0].hypot(q[1]), q[0].atan2(q[1]));
        let i = (q[2] / row).floor();
        let z = (q[2] / row - i - 0.5) * 2.0;
        let relief = 0.15 * (n * a + PI * i).cos() + 0.19 * (1.0 - z * z).max(0.0).sqrt();
        let side = (r - girth(q[2].clamp(0.0, LONG)) - relief) * 0.7;
        // the funnel goes half way in
        let funnel = r - interp(q[2], &[(2.6, 0.3), (LONG, 1.25)]);
        smax(side.max((q[2] - LONG).max(-q[2])), -funnel.max(2.6 - q[2]), 0.1)
    };
    let c = l.p(0.0, 0.0, 0.5 * LONG);
    let e = l.r.extent(v(2.3, 2.3, 0.5 * LONG + 0.2));
    let mut o = vec![add(Func(weave, c - e, c + e), 0.0)];
    let r = cfg.pick(0.34, 0.46);
    for z in [0.15, 2.4, LONG] {
        o.push(add(hoop(l.p(0.0, 0.0, z), l.dir(0.0, 0.0, 1.0), girth(z) + 0.1, r), 0.05));
    }
    // the stakes are drawn together at the tail
    o.push(add(l.cone([0.0, 0.0, 0.2], [0.0, 0.0, -0.7], 0.7, 0.45), 0.1));
    o.push(add(hoop(l.p(0.0, 0.0, -0.35), l.dir(0.0, 0.0, 1.0), 0.52, cfg.pick(0.28, 0.42)), 0.04));
    if !cfg.fdm {
        for a in round(9, 0.2) {
            o.push(sub(l.cone([0.7 * a.cos(), 0.7 * a.sin(), 3.2], [1.2 * a.cos(), 1.2 * a.sin(), LONG], 0.09, 0.13), 0.03)); // funnel
        }
    }
    o
}

/// Turtle in the water at the edge, its neck stretched, its mouth open.
fn turtle(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(2.4, -9.15, POOL), rot(0.0, 0.0, -98.0), 1.0);
    let mut o = vec![
        add(l.ell([0.0, 0.3, 0.35], [1.55, 1.95, 1.2]), 0.05),
        add(l.ell([0.0, 0.3, 0.25], [1.85, 2.25, 0.42]), 0.12), // margin of the shell
        add(l.tube(&[[0.0, -1.4, 0.35], [0.0, -2.2, 0.75], [-0.25, -2.7, 1.55]], &[0.62, 0.55, 0.52]), 0.12),
        add(l.tube(&[[0.0, 2.3, 0.2], [0.2, 3.0, 0.15]], &[0.4, cfg.pick(0.28, 0.45)]), 0.08),
    ];
    let h = Local(l.p(-0.35, -2.85, 1.95), l.r * rot(-24.0, 0.0, -26.0), 1.0);
    o.push(add(h.ell([0.0, -0.1, 0.15], [0.7, 0.95, 0.55]), 0.12));
    o.push(add(h.cone([0.0, -0.3, -0.25], [0.0, -0.95, -0.5], 0.45, cfg.pick(0.28, 0.42)), 0.08)); // lower jaw
    for s in SIDES {
        o.push(add(h.sphere([0.48 * s, -0.5, 0.35], cfg.pick(0.24, 0.34)), 0.03));
        o.push(add(l.ell_r([1.75 * s, -0.95, 0.2], [0.95, 0.5, cfg.pick(0.3, 0.42)], rot(0.0, -10.0 * s, 32.0 * s)), 0.1));
        o.push(add(l.ell_r([1.5 * s, 1.75, 0.15], [0.75, 0.45, cfg.pick(0.3, 0.42)], rot(0.0, -8.0 * s, -38.0 * s)), 0.1));
    }
    let shell = |x: f64, y: f64| [x, y, 0.35 + 1.2 * (1.0 - (x / 1.55).powi(2) - ((y - 0.3) / 1.95).powi(2)).max(0.0).sqrt()];
    let g = cfg.pick(0.12, 0.17);
    for s in SIDES {
        o.push(sub(l.tube(&linspace(-1.25, 1.85, 9).map(|y| shell(s * (0.5 + 0.08 * (6.1 * y).sin()), y)).collect::<Vec<_>>(), &[g]), 0.04));
        for y in [-0.65, 0.3, 1.25] {
            o.push(sub(l.tube(&linspace(0.5, 1.35, 5).map(|x| shell(s * x, 0.3 + (y - 0.3) * (1.0 + 0.12 * x))).collect::<Vec<_>>(), &[g]), 0.04));
        }
    }
    for y in [-0.65, 0.3, 1.25] {
        o.push(sub(l.tube(&[shell(-0.5, y), shell(0.0, y + 0.1), shell(0.5, y)], &[g]), 0.04));
    }
    o
}

/// Platform over the water, two traps on it.
fn platform(cfg: &Cfg) -> Vec<Op> {
    const WATER: &[[f64; 4]] = &[[0.0, 0.0, 60.0, 60.0]];
    let mut o = vec![mire(cfg, DIAM, 1796, WATER, &[(2.4, -9.15), (-5.5, -8.4)])];
    o.extend(deck(cfg, DIAM, DECK, (-11.8, 11.8), FRONT));
    for (x, y) in [(-5.5, -8.2), (6.6, -7.9)] {
        // posts at the front edge
        o.push(add(crate::kits::folk::Disc(at(x, y, -0.4), at(x, y, DECK + 0.9), 0.9, 0.14), 0.06));
        o.push(add(hoop(at(x, y, DECK + 0.1), v(0.1, 0.05, 1.0), 0.92, cfg.pick(0.32, 0.44)), 0.05));
        o.push(add(Cone(at(x, y, 0.75), at(x, y + 1.9, 0.75), 0.5, 0.5), 0.08));
    }
    // two more traps, on their sides
    o.extend(trap(cfg, &Local(on(-10.0, 0.0, 0.85), basis(v(0.62, 0.78, 0.19), UP), 1.0)));
    o.extend(trap(cfg, &Local(on(-7.9, 7.6, 0.85), basis(v(0.98, 0.12, 0.19), UP), 1.0)));
    o
}

// ---------------------------------------------------------------- the lizardfolk woman

/// Joints of arms and legs, by side.
struct Limbs {
    arms: [[V3; 3]; 2],
    legs: [[V3; 3]; 2],
    /// Back of each hand.
    out: [V3; 2],
}

/// The axis each hand closes round: the bail, the spear.
const AXES: [V3; 2] = [v(-0.94, 0.34, 0.0), UP];

fn limbs(cfg: &Cfg) -> Limbs {
    let t = trunk();
    let sh = [t.p(-3.3, 0.0, 7.9), t.p(3.3, 0.0, 7.9)];
    let rh = [cfg.pick(0.42, 0.52), cfg.r_haft(0.5)];
    let (er, wr, or) = reach(sh[0], bail(), AXES[0], rh[0], v(-0.8, 0.5, -1.0), (5.1, 4.6));
    let (el, wl, ol) = reach(sh[1], grasp(), AXES[1], rh[1], v(1.0, 0.7, -0.5), (5.1, 4.6));
    let leg = |s: f64, foot: V3| {
        let hip = t.p(1.95 * s, 0.1, -0.4);
        let (k, a) = two_bone(hip, foot, 6.6, 6.2, v(0.25 * s, -1.0, 0.0));
        [hip, k, a]
    };
    Limbs { arms: [[sh[0], er, wr], [sh[1], el, wl]], legs: [leg(-1.0, on(-2.9, 2.0, 2.0)), leg(1.0, on(3.2, -0.9, 2.0))], out: [or, ol] }
}

fn toes(s: f64) -> V3 {
    if s < 0.0 { v(-0.3, -1.0, 0.0).unit() } else { v(0.22, -1.0, 0.0).unit() }
}

fn tail_line() -> Vec<V3> {
    vec![trunk().p(0.0, 1.8, -0.7), on(0.5, 4.9, 9.2), on(1.4, 7.1, 4.5), on(3.2, 8.2, 1.5), on(5.9, 7.4, 1.0), on(8.1, 4.9, 0.95), on(8.7, 2.0, 0.9)]
}

/// Her body with its skin, in f; returns the axis of the body.
fn hide(cfg: &Cfg, f: &mut Field, ops: &[Op], m: &Limbs, tail: &[V3], thick: &[f64], head: (V3, V3, f64)) -> Spine {
    let t = trunk();
    f.apply_ops(ops);
    let l = head_frame();
    let (neck0, neck1) = (t.p(0.0, -0.2, 8.8), l.p(0.0, 1.4, -0.6));
    let axis = [neck1, mix(neck0, neck1, 0.5), neck0, t.p(0.0, 0.3, 6.3), t.p(0.0, 0.15, 3.1), t.p(0.0, 0.5, 0.3)];
    let run = arclen(tail);
    let neck_end = arclen(&axis[..3])[2] + 0.6;
    let sp = Spine::new(
        &axis,
        &tail_line(),
        |s, root| if s < root { 2.4 } else { crate::geom::interp(s - root, &run, thick) },
        t.dir(0.0, 1.0, 0.0),
        |s, root, r| if s < root { 0.7 + 0.24 * smoothstep(-0.5, 1.0, s - neck_end) } else { (0.5 * r).clamp(0.42, 1.0) * cfg.pick(1.0, 1.25) },
        mix(neck0, axis[3], 0.4),
    );
    let n = tail.len();
    let mut parts = Regions { limbs: Vec::new(), head: vec![head], fine: vec![head, (tail[n * 4 / 5], tail[n - 1], 1.2)] };
    for (i, s) in SIDES.into_iter().enumerate() {
        let ([hip, knee, ank], [sh, el, wr], d) = (m.legs[i], m.arms[i], toes(s));
        parts.limbs.extend([(hip + v(0.6 * s, 0.0, -0.6), knee, 1.9), (knee, ank, 1.6), (ank, ank + d * 3.5 - UP * 1.2, 1.6)]);
        parts.limbs.extend([(sh + (el - sh).unit() * 0.8, el, 1.5), (el, wr, 1.2)]);
        parts.fine.push((ank + UP, ank + d * 4.0 - UP * 1.5, 1.5));
        parts.fine.push((mix(el, wr, 0.75), wr + (wr - el).unit() * 2.0, 1.0));
    }
    scale_pass(cfg, f, &sp, &parts, 1796);
    lizard::head_details(cfg, f, l.c, l.r);
    sp
}

fn flesh(cfg: &Cfg, m: &Limbs, tail: &[V3], thick: &[f64]) -> (Vec<Op>, Vec<Op>, (V3, V3, f64)) {
    let (t, l) = (trunk(), head_frame());
    let mut o = vec![
        add(t.ell([0.0, 0.0, 0.0], [2.85, 2.2, 2.15]), 0.0),
        add(t.ell([0.0, -0.2, 2.9], [2.2, 1.95, 2.3]), 1.2),
        add(t.ell([0.0, -0.25, 6.3], [2.95, 2.3, 2.6]), 1.3),
        add(t.ell([0.0, 0.7, 7.1], [2.8, 1.75, 2.2]), 1.1),
    ];
    for s in SIDES {
        o.push(add(t.sphere([3.25 * s, 0.05, 7.85], 1.35), 0.9));
        o.push(add(t.ell([1.35 * s, -1.9, 6.6], [1.35, 0.8, 1.2]), 0.8));
    }
    let (neck0, neck1) = (t.p(0.0, -0.2, 8.8), l.p(0.0, 1.4, -0.6));
    o.push(add(Cone(neck0, neck1, 1.75, 1.45), 0.9));
    let (skull, hold) = lizard::head_ops(l.c, l.r);
    o.extend(skull);
    let mut post = Vec::new();
    for (i, s) in SIDES.into_iter().enumerate() {
        o.extend(lizardfolk::leg(cfg, m.legs[i], s));
        let (b, p) = lizardfolk::foot(cfg, m.legs[i][2], toes(s), on(0.0, 0.0, 0.05)[2], 0.95);
        o.extend(b);
        post.extend(p);
        o.extend(lizardfolk::arm(cfg, m.arms[i], v(0.0, -1.0, 0.3)));
    }
    for i in 0..tail.len() - 1 {
        o.push(add(Cone(tail[i], tail[i + 1], thick[i], thick[i + 1]), if i < 4 { 0.6 } else { 0.15 }));
    }
    (o, post, hold)
}

/// Low crest from the nape to the middle of the tail.
fn crest(cfg: &Cfg, f: &mut Field, sp: &Spine) {
    let mut found = Vec::new();
    let end = sp.root + 0.6 * (sp.s[sp.s.len() - 1] - sp.root);
    let mut row = 0.5;
    loop {
        let s = interp_row(sp, row);
        if s > end {
            break;
        }
        let i = sp.s.partition_point(|&q| q < s).min(sp.p.len() - 1);
        if let Some(q) = f.surface_point(sp.p[i], sp.d[i], 5.0) {
            let h = interp(s / end, &[(0.0, 1.0), (0.15, 1.35), (0.45, 0.7), (0.7, 0.85), (1.0, 0.5)]);
            found.push((q, sp.d[i], sp.t[i], h, sp.pitch[i]));
        }
        row += 1.0;
    }
    let thin = cfg.pick(0.7, 1.05);
    for (q, d, t, h, step) in found {
        let tip = q + (d + t * 0.7).unit() * h;
        f.add(Scute::new(q - d * 0.4, tip, (0.5 * step + 0.25 * h, cfg.pick(0.34, 0.5)), (cfg.pick(0.85, 1.15), thin, thin), t, 0.1), 0.15);
    }
}

/// Arc length at which a row of scutes lies.
fn interp_row(sp: &Spine, row: f64) -> f64 {
    crate::geom::interp(row, &sp.row, &sp.s)
}

/// Eyes that both look at the end of her snout.
fn squint(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = Vec::new();
    let goal = V3([0.0, -4.2, 1.5]);
    for s in SIDES {
        let c = V3([0.98 * s, -0.95, 1.12]);
        let d = (goal - c).unit();
        let q = |p: V3| [p[0], p[1], p[2]];
        o.push(add(l.sphere(q(c), 0.66), 0.12));
        o.push(add(l.sphere(q(c + d * 0.16), 0.58), 0.02));
        o.push(sub(l.sphere(q(c + d * 0.78), cfg.pick(0.2, 0.27)), 0.02));
        // lids, drawn up toward the middle
        let m = basis(d, UP);
        let lid = |h: f64| -> Vec<[f64; 3]> {
            linspace(-85.0, 85.0, 7).map(|a: f64| { let (n, k) = a.to_radians().sin_cos(); q(c + m.0[0] * (0.62 * n) + m.0[1] * (h * k) + d * (0.2 + 0.28 * k)) }).collect()
        };
        o.push(add(l.tube(&lid(0.5), &[cfg.pick(0.17, 0.26)]), 0.05));
        if !cfg.fdm {
            o.push(add(l.tube(&lid(-0.48), &[0.13]), 0.04));
        }
    }
    o
}

/// Crayfish at the end of the snout, looking her in the eye.
fn crayfish(cfg: &Cfg) -> Vec<Op> {
    let h = head_frame();
    // its own frame: -y toward her eyes
    let l = Local(h.p(0.0, -4.15, 0.85), h.r * rot(0.0, 0.0, 180.0) * rot(-16.0, 0.0, 0.0), 1.0);
    let thin = cfg.pick(0.27, 0.45);
    let mut o = vec![
        add(l.ell([0.0, -0.1, 0.1], [0.62, 1.15, 0.58]), 0.06),
        add(l.cone([0.0, -0.9, 0.25], [0.0, -1.55, 0.35], 0.34, cfg.pick(0.16, 0.38)), 0.08), // rostrum
    ];
    // tail over the front of the snout, its fan spread
    for (i, (y, z, r)) in [(0.95, 0.0, 0.58), (1.4, -0.35, 0.54), (1.7, -0.85, 0.5), (1.8, -1.4, 0.46)].into_iter().enumerate() {
        let turn = 22.0 * i as f64 + 12.0;
        o.push(add(l.ell_r([0.0, y, z], [r, 0.42, 0.85 * r], rot(-turn, 0.0, 0.0)), 0.05));
    }
    for x in cfg.choose(vec![-0.62, -0.32, 0.0, 0.32, 0.62], vec![-0.5, 0.0, 0.5]) {
        o.push(add(l.cone([0.4 * x, 1.75, -1.6], [1.15 * x, 1.7, -2.4 + 0.5 * f64::abs(x)], 0.3, cfg.pick(0.32, 0.46)), 0.05));
    }
    for s in SIDES {
        // claws raised
        o.push(add(l.tube(&[[0.45 * s, -0.7, 0.2], [1.1 * s, -0.95, 0.5], [1.05 * s, -1.05, 1.15]], &[thin + 0.04]), 0.06));
        o.push(add(l.ell_r([1.05 * s, -1.1, 1.65], [0.42, cfg.pick(0.32, 0.45), 0.62], rot(0.0, 8.0 * s, 0.0)), 0.06));
        for (x, long) in [(-0.2, 1.0), (0.26, 0.8)] {
            o.push(add(l.cone([(1.08 + x) * s, -1.12, 2.0], [(1.12 + 1.5 * x) * s, -1.2, 2.0 + long], cfg.pick(0.24, 0.4), cfg.pick(0.13, 0.34)), 0.04));
        }
        o.push(add(l.sphere([0.32 * s, -0.95, 0.62], cfg.pick(0.23, 0.36)), 0.03));
        for (y, d) in [(-0.35, -0.2), (0.05, 0.05), (0.45, 0.3)] {
            o.push(add(l.tube(&[[0.45 * s, y, -0.1], [0.95 * s, y + d, 0.0], [1.0 * s, y + 1.4 * d, -0.75]], &[thin]), 0.05)); // legs, down the sides of the snout
        }
        if !cfg.fdm {
            o.push(add(l.tube(&[[0.2 * s, -1.2, 0.35], [0.55 * s, -1.75, 0.9], [0.95 * s, -1.75, 1.0]], &[0.25]), 0.05)); // feelers, laid against the claws
        }
    }
    if !cfg.fdm {
        o.push(sub(hoop(l.p(0.0, 0.25, 0.1), l.dir(0.0, 1.0, 0.25), 0.62, 0.08), 0.03)); // groove of the neck
    }
    o
}

/// The trap in her hand, its bail, water running out of it.
fn catch(cfg: &Cfg) -> Vec<Op> {
    let (c, a) = (bail(), AXES[0] * -1.0);
    let l = Local(c - UP * (2.7 + LONG), basis(UP, a.cross(UP)), 1.0);
    let mut o = trap(cfg, &l);
    let r = cfg.pick(0.42, 0.52);
    let rim = c - UP * 2.7;
    o.push(add(curve(&[rim - a * 1.85 - UP * 0.3, c - a * 1.55 - UP * 0.7, c - a * 0.9, c + a * 0.9, c + a * 1.55 - UP * 0.7, rim + a * 1.85 - UP * 0.3], &[r]), 0.05));
    for s in SIDES {
        o.push(add(Sphere(rim + a * (1.85 * s) - UP * 0.2, r + 0.22), 0.08));
    }
    for (w, z, long) in cfg.choose(vec![(0.4f64, 0.7, 1.5), (2.2, 1.6, 1.1), (3.6, 0.5, 1.9), (5.0, 2.1, 1.2)], vec![(0.4, 0.7, 1.3), (3.6, 0.6, 1.5)]) {
        let p = l.p(girth(z) * w.cos(), girth(z) * w.sin(), z);
        let t = cfg.pick(0.3, 0.46);
        o.push(add(Cone(p, p - UP * long, t + 0.08, t), 0.12));
        o.push(add(Sphere(p - UP * long, t + 0.1), 0.08));
    }
    // a second crayfish has only got one claw out
    let k = l.p(-0.6, 0.7, LONG);
    o.push(add(Cone(k - UP * 1.6, k + UP * 0.2, cfg.pick(0.32, 0.45), cfg.pick(0.32, 0.45)), 0.05));
    o.push(add(Ellipsoid(k + UP * 0.55, v(cfg.fdm_min(0.46, 0.5), cfg.fdm_min(0.38, 0.5), 0.6), M3::ID), 0.05));
    for s in SIDES {
        o.push(add(Cone(k + UP * 0.8 + a * (0.2 * s), k + UP * 1.55 + a * (0.34 * s), cfg.pick(0.25, 0.4), cfg.pick(0.14, 0.34)), 0.04));
    }
    o
}

/// Fishing spear with three barbed prongs, the line wound round its shaft.
fn spear(cfg: &Cfg) -> Vec<Op> {
    let q = |z: f64| on(SPEAR.0, SPEAR.1, z);
    let r = cfg.r_haft(0.5);
    let mut o = vec![add(Cone(q(-0.3), q(27.0), r + 0.06, r), 0.06), add(Cone(q(24.9), q(27.2), 0.78, 0.7), 0.1)];
    let t = cfg.pick(0.33, 0.48);
    for (a, out) in [(0.0, 0.0), (0.4, 1.15), (0.4 + PI, 1.15)] {
        let d = v(f64::cos(a), f64::sin(a), 0.0);
        let top = if out > 0.0 { 30.4 } else { 31.2 };
        let e = q(top) + d * out;
        o.push(add(curve(&[q(26.6) + d * (0.4 * out), q(27.7) + d * out, e], &[t + 0.08, t, t]), 0.08));
        o.push(add(Cone(e, e + UP * 1.0, t, cfg.tip(0.1)), 0.03));
        let b = if out > 0.0 { d * -1.0 } else { v(0.4, -0.9, 0.0) };
        o.push(add(Cone(e - UP * 0.1, e - UP * 0.75 + b * 0.5, t * 0.95, cfg.tip(0.13)), 0.04)); // barb
    }
    for z in linspace(25.0, 26.8, cfg.choose(5, 3)) {
        o.push(add(hoop(q(z), v(0.06, 0.1, 1.0), 0.72, cfg.pick(0.26, 0.4)), 0.05));
    }
    for z in linspace(9.6, 12.6, cfg.choose(8, 5)) {
        o.push(add(hoop(q(z), v(0.1, -0.08, 1.0), r + 0.12 + 0.12 * (PI * (z - 9.6) / 3.0).sin(), cfg.pick(0.3, 0.42)), 0.05)); // line
    }
    o
}

/// Points on the skin, `out` mm above it, met by rays from the axis of the trunk: (height, angle from the front).
fn on_skin(f: &Field, pts: &[(f64, f64)], out: f64) -> Vec<V3> {
    let t = trunk();
    pts.iter()
        .filter_map(|&(z, a)| {
            let (s, c) = a.to_radians().sin_cos();
            let d = t.dir(s, -c, 0.0);
            f.surface_point(t.p(0.0, 0.1, z), d, 5.0).map(|q| q + d * out)
        })
        .collect()
}

/// Harness of twisted cords crossed over breast and back, belt, a loincloth of fish skin, a line at the hip.
fn harness(cfg: &Cfg, f: &mut Field) -> Vec<Op> {
    let t = trunk();
    let r = cfg.pick(0.36, 0.5);
    let mut o = Vec::new();
    let mut cord = |p: Vec<V3>| {
        if p.len() > 1 {
            let n = p.len();
            o.push(add(Tube::new(&p, &vec![r; n], true), 0.05));
            if !cfg.fdm {
                o.extend(rope(&p, r));
            }
        }
    };
    let full: Vec<f64> = linspace(-180.0, 180.0, 41).collect();
    for dz in cfg.choose(vec![-0.4, 0.4], vec![0.0]) {
        cord(on_skin(f, &full.iter().map(|&a| (0.75 + dz, a)).collect::<Vec<_>>(), 0.1));
        for s in SIDES {
            // from the hip over the breast to the other shoulder, in front and behind
            for (a0, a1) in [(62.0, -38.0), (118.0, 218.0)] {
                let line: Vec<(f64, f64)> = linspace(0.0, 1.0, 17).map(|u| (1.0 + 7.3 * u + dz, s * (a0 + (a1 - a0) * u))).collect();
                cord(on_skin(f, &line, 0.1));
            }
        }
    }
    // shoulder pieces join the ends of the cords
    for s in SIDES {
        let ends = on_skin(f, &[(8.3, 38.0 * s), (8.3, 142.0 * s)], 0.05);
        if let [a, b] = ends[..] {
            let top = f.surface_point(t.p(1.9 * s, 0.1, 7.6), t.dir(0.0, 0.0, 1.0), 5.0).unwrap_or(t.p(1.9 * s, 0.1, 9.0));
            o.push(add(curve(&[a, top + UP * 0.1, b], &[cfg.pick(0.5, 0.58)]), 0.08));
        }
    }
    if let [c] = on_skin(f, &[(4.65, 0.0)], 0.25)[..] {
        o.push(add(Ellipsoid(c, v(0.95, 0.42, 0.95), t.r), 0.06)); // a scallop where they cross
        for a in cfg.choose(vec![-50.0f64, -25.0, 0.0, 25.0, 50.0], vec![-30.0, 30.0]) {
            let d = t.dir(a.to_radians().sin(), -0.45, a.to_radians().cos());
            o.push(sub(Cone(c + t.dir(0.0, -0.42, -0.55), c + t.dir(0.0, -0.3, -0.5) + d * 1.3, 0.08, 0.13), 0.04));
        }
    }
    for back in [false, true] {
        // front and back flap, scales in rows
        let (y0, len, w) = if back { (2.45, 3.4, 1.5) } else { (-2.3, 5.2, 1.6) };
        let th = cfg.pick(0.34, 0.48);
        let l = Local(t.p(0.0, y0, 0.6), rot(0.0, 0.0, 5.0), 1.0);
        let sg = if back { 1.0 } else { -1.0 };
        let depth = cfg.pick(0.13, 0.1);
        let cloth = move |p: V3| {
            let q = l.local(p);
            let u = -q[2];
            let row = (u / 0.85).floor();
            let (a, b) = ((q[0] / 0.95 + 0.5 * row.rem_euclid(2.0)).rem_euclid(1.0) - 0.5, u / 0.85 - row);
            let scale = depth * smoothstep(0.62, 0.45, a.hypot(0.55 * b)) * (0.4 + 0.6 * b);
            let y = sg * (0.35 * (u / 2.5).clamp(0.0, 1.0)) + 0.16 * (2.4 * q[0] + 0.5).sin() * (u / len);
            let hem = len - 0.35 * (q[0] / w).powi(2) + 0.2 * (4.0 * q[0]).sin();
            smax((q[1] - y).abs() - th - scale, (q[0].abs() - w).max(u - hem).max(-u - 0.4), 0.15) * 0.75
        };
        o.push(add(Func(cloth, l.p(-2.2, -1.6, -len - 0.8), l.p(2.2, 1.6, 0.8)), 0.12));
    }
    // coil of line on the left hip
    if let [p] = on_skin(f, &[(-0.2, 66.0)], 0.45)[..] {
        let n = t.dir(0.9, -0.42, 0.15);
        o.extend(coil(cfg, &Local(p - UP * 0.9, basis(n, UP * -1.0), 1.0), 1.25, cfg.choose(4, 2)));
    }
    o
}

/// Necklace: shells on a cord round the neck.
fn necklace(cfg: &Cfg, f: &Field) -> Vec<Op> {
    let t = trunk();
    let c = t.p(0.0, -0.55, 9.6);
    let m = t.r * rot(16.0, 0.0, 0.0);
    let q = |a: f64, out: f64| {
        let d = m * v(a.sin(), -a.cos(), 0.0);
        f.surface_point(c, d, 4.5).map(|q| (q + d * out, d))
    };
    let ring: Vec<V3> = linspace(0.0, TAU, 33).filter_map(|a| q(a, 0.08)).map(|q| q.0).collect();
    let n = ring.len();
    let mut o = vec![add(Tube::new(&ring, &vec![cfg.pick(0.32, 0.46); n], true), 0.05)];
    for (i, a) in linspace(-1.35, 1.35, cfg.choose(7, 5)).enumerate() {
        let Some((p, d)) = q(a, 0.3) else { continue };
        let k = Local(p - UP * 0.65, basis(UP, d), if i % 2 == 0 { 0.8 } else { 0.62 });
        if i % 2 == 0 {
            // cockle, ribbed
            o.push(add(k.ell([0.0, 0.0, 0.0], [0.85, 0.5, 0.85]), 0.05));
            for x in cfg.choose(vec![-0.55, -0.2, 0.2, 0.55], vec![]) {
                o.push(sub(k.cone([0.2 * x, 0.52, 0.7], [x, 0.4, -0.75], 0.09, 0.13), 0.03));
            }
        } else {
            // turret shell, point down
            o.push(add(k.cone([0.0, 0.0, 0.3], [0.0, 0.05, -1.3], cfg.pick(0.6, 0.75), cfg.pick(0.2, 0.6)), 0.05));
        }
    }
    o
}

fn hands(cfg: &Cfg, m: &Limbs) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, (c, rh)) in [(bail(), cfg.pick(0.42, 0.52)), (grasp(), cfg.r_haft(0.5))].into_iter().enumerate() {
        let s = SIDES[i];
        // thumb toward the axis on the left, away from it on the right
        o.extend(grip_hand_ops(cfg, c, AXES[i], m.out[i], rh, s, 235.0));
        o.push(add(Cone(m.arms[i][2], c + m.out[i] * (rh + 0.4), 0.62, 0.62), 0.2));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let m = limbs(cfg);
    let tail = spline(&tail_line(), 6);
    let n = tail.len();
    let thick: Vec<f64> = linspace(0.0, 1.0, n).map(|u| (1.9 * (1.0 - u).powf(0.85)).max(cfg.r_haft(0.0) + 0.1)).collect();
    let (body, post, skull) = flesh(cfg, &m, &tail, &thick);

    // everything around her whose place does not depend on the skin
    let mut scene = platform(cfg);
    scene.extend(turtle(cfg));
    scene.extend(spear(cfg));
    scene.extend(catch(cfg));
    scene.extend(squint(cfg));
    scene.extend(crayfish(cfg));
    scene.extend(hands(cfg, &m));

    // the grid has to hold both
    let ((a0, a1), (b0, b1)) = (ops_bounds(&body), ops_bounds(&scene));
    let (lo, hi) = (a0.min(b0), a1.max(b1));
    let mut f = Field::new(v(lo[0] - 0.6, lo[1] - 0.6, H - 0.7), hi + V3::splat(0.6), cfg.vox(0.112));
    let sp = hide(cfg, &mut f, &body, &m, &tail, &thick, skull);
    f.apply_ops(&post);
    crest(cfg, &mut f, &sp);
    let dress = harness(cfg, &mut f);
    let shells = necklace(cfg, &f);
    f.apply_ops(&dress);
    f.apply_ops(&shells);
    f.apply_ops(&scene);
    let crown = head_frame().p(0.0, 0.2, 1.5)[2] - H;
    figure(finish(cfg, f, DIAM)?, &[("crown", crown)])
}
