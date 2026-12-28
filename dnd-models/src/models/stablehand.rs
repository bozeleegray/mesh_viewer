//! Stablehand (#1718), Medium NPC, 25 mm base: she carries a saddle past the stall of a pony that would rather eat. It has the
//! end of her scarf between its teeth; she pushes its nose away without putting the saddle down.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::city::{leg, sole};
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::rustic::{arm, Hold};
use crate::kits::steed::neighing_head;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{self, add, smax, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;

// ---------------------------------------------------------------- frames

/// Where she walks, toward the viewer.
fn stand() -> Local {
    Local(at(-4.8, -1.8, 0.2), rot(0.0, 0.0, -8.0), 1.0)
}
/// Trunk from the pelvis up, leaning away from the pull of the scarf.
fn trunk() -> Local {
    let b = stand();
    Local(b.p(0.0, 0.0, 9.6), b.r * rot(0.0, 0.0, 12.0) * rot(5.0, -5.0, 0.0), 1.0)
}
/// Head, turned to the pony.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.4, 9.3), rot(0.0, 0.0, 34.0) * rot(2.0, -6.0, 0.0), 0.97)
}
/// Poll of the pony; its muzzle; the scale of its head.
const POLL: V3 = v(5.3, 4.1, 16.4 + H);
const MUZZLE: V3 = v(0.7, 2.2, 14.7 + H);
const HEAD: f64 = 0.7;
/// Head of the pony as `kits::steed` has it: x to its left, y along the face, z up from the face.
fn pony_head() -> sdf::Local {
    let y = (MUZZLE - POLL).unit();
    let z = UP.perp(y).unit();
    sdf::Local { c: POLL, r: M3([y.cross(z), y, z]), s: HEAD }
}
/// The front of the stall: its two posts, and the direction into it.
const POSTS: [V3; 2] = [v(9.7, 0.8, H), v(-0.3, 6.6, H)];
fn inward() -> V3 {
    let d = (POSTS[1] - POSTS[0]).unit();
    v(d[1], -d[0], 0.0)
}

// ---------------------------------------------------------------- the stall

fn stall(cfg: &Cfg) -> Vec<Op> {
    let (a, b) = (POSTS[0], POSTS[1]);
    let d = (b - a).unit();
    let m = M3([d, UP.cross(d), UP]);
    let mid = Local((a + b) * 0.5, m, 1.0);
    let half = 0.5 * (b - a).len();
    let high = 8.2;
    let mut o = Vec::new();
    for (p, tall) in [(a, 11.6), (b, 11.0)] {
        let l = Local(p, m, 1.0);
        o.push(add(l.cuboid([0.0, 0.0, 0.5 * tall - 0.2], [0.8, 0.8, 0.5 * tall + 0.2], 0.15), 0.04));
        o.push(add(l.cuboid([0.0, 0.0, tall + 0.1], [1.0, 1.0, 0.32], 0.15), 0.05));
        // chewed corner under the cap
        for (z, r) in [(tall - 1.3, 0.55), (tall - 2.1, 0.42)] {
            o.push(sub(Sphere(l.p(0.0, 0.0, z) + (inward() + d * 0.8).unit() * 1.35, r), 0.1));
        }
    }
    // boards with open joints, their grain, and a rail on top
    let grain = Noise2::new(0.7, 1718);
    let (joint, deep, th) = (cfg.pick(0.16, 0.24), cfg.pick(0.24, 0.2), cfg.pick(0.5, 0.6));
    let n = 4.0;
    let boards = move |p: V3| {
        let q = mid.local(p);
        let u = q[2] / (high / n);
        let near = (u - u.round()).abs() * high / n;
        let groove = deep * (1.0 - near / joint).clamp(0.0, 1.0);
        let relief = 0.06 * grain.at(0.35 * q[0] + 7.0 * u.floor(), 2.0 * q[2]) - groove;
        smax(q[1].abs() - th - relief, (q[2] - high).max(q[0].abs() - half).max(-0.4 - q[2]), 0.08) * 0.85
    };
    let c = mid.p(0.0, 0.0, 0.5 * high);
    let e = m.extent(v(half + 0.2, 0.9, 0.5 * high + 0.6));
    o.push(add(Func(boards, c - e, c + e), 0.03));
    o.push(add(mid.cuboid([0.0, 0.0, high + 0.1], [half, 0.72, 0.42], 0.18), 0.05));
    // brace across the boards on her side, with its nails
    let s = if mid.p(0.0, 1.0, 0.0)[1] < mid.c[1] { 1.0 } else { -1.0 };
    for x in [-0.55 * half, 0.55 * half] {
        o.push(add(mid.cuboid([x, s * (th + 0.1), 0.5 * high], [0.62, 0.32, 0.5 * high - 0.5], 0.1), 0.04));
        for z in [1.3, 3.1, 5.1, 7.1] {
            o.push(add(Sphere(mid.p(x, s * (th + 0.42), z), cfg.pick(0.27, 0.38)), 0.04));
        }
    }
    o
}

fn pony(cfg: &Cfg) -> Vec<Op> {
    let h = pony_head();
    let inn = inward();
    let mid = (POSTS[0] + POSTS[1]) * 0.5;
    let d = (POSTS[1] - POSTS[0]).unit();
    let chest = mid + inn * 3.5 + UP * 7.8 + d * 0.2;
    let mut o = vec![
        // barrel, cut off by the edge of the base
        add(union![1.2; Ellipsoid(chest, v(2.5, 2.7, 3.2), M3([d, inn, UP])), Cone(chest + UP * 0.2, chest + inn * 5.0 + UP * 0.4, 2.75, 3.0)], 0.1),
    ];
    for s in [-1.0, 1.0] {
        // forelegs down to the straw
        let top = chest + d * (1.35 * s) - UP * 1.6;
        let knee = v(top[0], top[1], H + 3.3) - inn * 0.2;
        let foot = v(top[0], top[1], H + 0.6);
        o.push(add(union![0.4; Cone(top, knee, 1.35, 0.8), Cone(knee, foot + UP * 0.5, 0.75, 0.62)], 0.4));
        o.push(add(Cone(foot + UP * 0.6, foot - UP * 0.6, 0.72, 1.0), 0.1));
    }
    // neck: from the withers and the chest to the poll and the throat
    let y = h.r.0[1];
    let poll = h.p(v(0.0, 0.0, 0.2));
    let throat = h.p(v(0.0, 1.0, -1.3));
    let root = chest + inn * 0.4 + UP * 1.6;
    let bow = mix(root, poll, 0.55) + UP * 0.7 + inn * 0.25;
    o.push(add(union![0.9; Cone(root, bow, 2.25, 1.6), Cone(bow, poll, 1.6, 1.05), Cone(chest - inn * 0.7 + UP * 0.6, mix(root, throat, 0.55), 1.9, 1.25), Cone(mix(root, throat, 0.55), throat, 1.25, 0.85)], 0.8));
    o.extend(neighing_head(cfg, &h));
    // the mane falls to the side of the viewer, a thick forelock over the eyes
    let side = { let q = h.r.0[0]; if q[1] < 0.0 { q } else { q * -1.0 } };
    let crest = [h.p(v(0.0, -1.2, 1.3)), bow - y * 1.15 + UP * 0.75, root - y * 1.4 + UP * 1.6];
    let ridge = spline(&crest, 6);
    let n = cfg.choose(11, 7);
    let mut rng = Rng::new(1718);
    for i in 0..n {
        let k = i as f64 / (n - 1) as f64;
        let p = ridge[((ridge.len() - 1) as f64 * k) as usize];
        let len = rng.uniform(2.3, 3.1);
        let line = [p, p + side * 0.95 + UP * 0.25, p + side * 1.65 - UP * (0.5 * len), p + side * 1.75 - UP * len - y * 0.2];
        o.push(add(curve(&line, &[0.55, 0.6, 0.5, cfg.pick(0.28, 0.48)]), 0.12));
    }
    for (x, len) in [(-0.45, 2.6), (0.05, 3.1), (0.5, 2.5)] {
        let q = |x: f64, y: f64, z: f64| h.p(v(x, y, z));
        o.push(add(curve(&[q(0.3 * x, -0.9, 1.6), q(x, 0.4, 1.95), q(1.5 * x, 0.55 * len, 1.6), q(1.7 * x, len, 1.15)], &[0.45, 0.48, 0.42, cfg.pick(0.27, 0.46)]), 0.1));
    }
    o
}

// ---------------------------------------------------------------- the scarf

/// Where the pony has it: between the upper and the lower teeth.
fn bite() -> V3 {
    pony_head().p(v(0.6, 6.3, -1.9))
}

fn scarf(cfg: &Cfg) -> Vec<Op> {
    let (l, t) = (head_frame(), trunk());
    let neck = mix(t.p(0.0, 0.1, 7.2), l.p(0.0, 0.3, -2.0), 0.55);
    let ax = l.p(0.0, 0.3, -2.0) - t.p(0.0, 0.1, 7.2);
    let r = cfg.pick(0.5, 0.58);
    let mut o = Vec::new();
    // two turns round her neck
    for (u, wide) in [(-0.5, 1.75), (0.35, 1.6)] {
        o.push(add(hoop(neck + ax.unit() * u, ax + v(0.12 * u, 0.1, 0.0), wide, r + 0.1), 0.1));
    }
    o.push(add(Ellipsoid(neck, v(1.7, 1.6, 0.9), M3::ID), 0.1));
    // the end in the pony's mouth, pulled tight: three strands of a knitted band
    let start = neck + t.dir(0.35, 1.0, 0.0) * 1.6;
    let end = bite();
    let run = end - start;
    let up = UP.perp(run.unit()).unit();
    let tip = end + pony_head().r.0[0] * -1.2 + UP * -0.2;
    for u in [-1.0, 0.0, 1.0] {
        let w = |k: f64, dz: f64| mix(start, end, k) + up * (u * (0.62 - 0.35 * k)) - UP * dz;
        o.push(add(curve(&[w(0.0, 0.0), w(0.35, 0.2), w(0.7, 0.2), w(1.0, 0.0), tip - UP * (0.4 + 0.25 * u), tip - UP * (1.7 + 0.2 * u) + run.unit() * (0.35 * u)], &[r]), 0.08));
    }
    // folds where the pull starts
    if !cfg.fdm {
        for k in [0.12, 0.22, 0.32] {
            let c = mix(start, end, k) - UP * 0.15;
            let n = run.cross(up).unit();
            for s in [-1.0, 1.0] {
                o.push(sub(Cone(c + n * (0.55 * s) + up * 0.7, c + n * (0.55 * s) - up * 0.6, 0.12, 0.12), 0.06));
            }
        }
    }
    // the other end over her chest, with a fringe
    let a = neck + t.dir(-0.35, -1.0, 0.0) * 1.6;
    for u in [-1.0, 0.0, 1.0] {
        let x = -0.75 + 0.62 * u;
        let foot = t.p(x - 0.25, -2.6, 2.6);
        o.push(add(curve(&[a + t.dir(1.0, 0.0, 0.0) * (0.4 * u), t.p(x, -2.35, 5.6), foot], &[r]), 0.08));
        o.push(add(Cone(foot, foot - UP * 0.95 - t.r.0[1] * 0.1, r * 0.72, cfg.pick(0.32, 0.48)), 0.05));
    }
    o
}

// ---------------------------------------------------------------- the stablehand

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let l = head_frame();
    let mut o = Vec::new();
    // in mid step: tall boots, breeches
    for (s, x, y, turn) in [(1.0, 1.5, -2.3, 0.15), (-1.0, -1.5, 2.1, -0.2)] {
        let f = b.dir(turn, -1.0, 0.0);
        let (parts, k) = leg(cfg, t.p(1.2 * s, 0.0, -0.1), b.p(x, y, sole(0.98)), f, b.dir(0.1 * s, -1.0, 0.0), (4.6, 4.5), 0.98, true);
        o.extend(parts);
        // the top of the boot turned down below the knee
        let a = b.p(x, y, sole(0.98));
        let d = (a - k).unit();
        o.push(add(Cone(mix(k, a, 0.24), mix(k, a, 0.42), 1.42, 1.3), 0.06));
        o.push(add(hoop(mix(k, a, 0.42), d, 1.22, cfg.pick(0.28, 0.4)), 0.05));
    }
    let shirt = Gown {
        rows: vec![[-1.8, 2.75, 2.45, 0.0, 0.05], [0.0, 2.6, 2.2, 0.0, 0.0], [2.0, 2.2, 1.85, 0.0, 0.0], [4.2, 2.55, 2.05, 0.0, -0.05], [5.8, 2.5, 1.8, 0.0, 0.15], [7.1, 1.5, 1.3, 0.0, 0.1]],
        folds: |a: f64, z: f64| ((1.6 - z) / 3.0).clamp(0.0, 1.0) * 0.18 * (8.0 * a).cos(),
        frame: t,
    };
    // sleeveless jerkin, laced in front
    let jerkin = Gown {
        rows: vec![[-2.3, 3.1, 2.85, 0.0, 0.05], [0.0, 2.85, 2.45, 0.0, 0.0], [2.0, 2.42, 2.08, 0.0, 0.0], [4.2, 2.75, 2.28, 0.0, -0.05], [5.6, 2.6, 2.0, 0.0, 0.12]],
        folds: |a: f64, z: f64| ((1.4 - z) / 3.0).clamp(0.0, 1.0) * 0.16 * (6.0 * a + 0.4).cos(),
        frame: t,
    };
    let mut trim = vec![
        add(jerkin.band(-180.0, 180.0, 1.7, 0.05, cfg.pick(0.4, 0.52)), 0.08),
        add(jerkin.band(14.0, 346.0, -2.15, 0.0, cfg.pick(0.3, 0.42)), 0.1),
    ];
    for s in [-1.0, 1.0] {
        trim.push(add(curve(&jerkin.line(&[(s * 13.0, -2.1), (s * 7.0, 0.2), (s * 6.0, 3.0), (s * 13.0, 5.3)], 0.0), &[cfg.pick(0.3, 0.42)]), 0.08));
    }
    // hoof pick on a loop at her left hip: ring, shaft, hook
    let (p, n) = jerkin.on(72.0, 1.0, 0.3);
    let m = Local(p, basis(UP.perp(n), n), 1.0);
    let r = cfg.pick(0.32, 0.45);
    trim.push(add(hoop(m.p(0.0, 0.0, 0.3), n, 0.5, cfg.pick(0.26, 0.38)), 0.05));
    trim.push(add(m.tube(&[[0.0, 0.0, -0.2], [0.0, 0.1, -1.5], [0.05, 0.2, -2.6], [0.55, 0.25, -3.1], [1.0, 0.25, -2.75]], &[r + 0.08, r + 0.08, r, r, cfg.pick(0.28, 0.42)]), 0.05));
    // a brush pushed under the belt behind
    let (p, n) = jerkin.on(150.0, 1.9, 0.35);
    let m = Local(p, basis(UP.perp(n), n), 1.0);
    trim.push(add(m.cuboid_r([0.0, 0.1, 0.0], [0.95, 0.48, 1.55], 0.25, rot(0.0, 14.0, 0.0)), 0.05));

    o.push(add(Cone(t.p(0.0, 0.15, 6.4), l.p(0.0, 0.35, -1.2), 1.1, 1.0), 0.3));
    o.push(add(shirt, 0.25));
    o.push(add(jerkin, 0.05));
    o.extend(trim);
    o
}

/// Right arm with the saddle over it, the bridle in the fist.
fn load(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let rh = cfg.pick(0.62, 0.7);
    let c = b.p(-2.6, -4.9, 11.9);
    let hold = Hold { c, axis: v(0.1, 0.1, 1.0), rh, out: b.dir(-0.1, 0.99, -0.1), thumb: 1.0 };
    let (mut o, e, w) = arm(cfg, t.p(-2.6, 0.1, 5.7), hold, b.dir(-0.2, 0.6, -1.0), 0.97, 0.94);
    // saddle on the forearm: -y to the pommel, z up
    let y = (e - w).unit();
    let z = UP.perp(y).unit();
    let l = Local(mix(e, w, 0.5) + z * 0.75, M3([y.cross(z), y, z]), 0.92);
    let seat = move |p: V3| {
        let q = l.local(p);
        // the seat dips between pommel and cantle and falls off to both sides
        let top = 0.45 + 0.13 * q[1] * q[1] - 0.2 * q[0] * q[0];
        let out = (q[0] / 1.95).hypot(q[1] / 2.75);
        smax(smax((q[2] - top) * 0.8, (out - 1.0) * 1.9, 0.3), -0.75 - 0.32 * q[0] * q[0] - q[2], 0.2) * 0.8 * l.s
    };
    o.push(add(Func(seat, l.c - V3::splat(3.6), l.c + V3::splat(3.6)), 0.1));
    let r = cfg.pick(0.42, 0.52);
    o.push(add(l.tube(&[[-1.65, 1.7, 0.15], [-1.0, 2.35, 1.35], [0.0, 2.6, 1.8], [1.0, 2.35, 1.35], [1.65, 1.7, 0.15]], &[r]), 0.15));
    o.push(add(l.tube(&[[-1.2, -1.95, 0.25], [0.0, -2.3, 1.35], [1.2, -1.95, 0.25]], &[r + 0.05]), 0.15));
    o.push(add(l.sphere([0.0, -2.45, 1.75], 0.55), 0.12));
    for s in [-1.0, 1.0] {
        // flap with its seam, knee roll, stirrup leather and iron
        let turn = rot(0.0, -s * 12.0, 0.0);
        let th = cfg.pick(0.36, 0.5);
        let f = Local(l.p(s * 1.95, -0.1, -1.55), l.r * turn, l.s);
        let flap = move |p: V3| {
            let q = f.local(p);
            let edge = ((q[1] / (1.75 - 0.18 * q[2])).abs().powf(3.0) + (q[2] / 2.0).abs().powf(3.0)).powf(1.0 / 3.0);
            smax((edge - 1.0) * 1.5, q[0].abs() - th, 0.15) * 0.8 * f.s
        };
        o.push(add(Func(flap, f.c - V3::splat(2.9), f.c + V3::splat(2.9)), 0.12));
        o.push(add(f.tube(&[[s * th, -1.35, 1.2], [s * (th + 0.1), -1.5, 0.0], [s * th, -1.45, -1.2]], &[cfg.pick(0.3, 0.42)]), 0.1));
        let (x, low) = (s * (th + 0.18), if s < 0.0 { -2.9 } else { -2.4 });
        let g = cfg.pick(0.32, 0.46);
        o.push(add(f.tube(&[[x, 0.1, 1.6], [x, 0.12, 0.0], [x, 0.15, low]], &[g + 0.05]), 0.05));
        if !cfg.fdm {
            o.push(add(f.cuboid([x + s * 0.15, 0.1, 0.9], [0.27, 0.5, 0.42], 0.08), 0.03)); // buckle
        }
        o.push(add(f.tube(&[[x, 0.15, low], [x, -0.7, low - 0.7], [x, -0.8, low - 1.5], [x, 1.1, low - 1.5], [x, 1.0, low - 0.7], [x, 0.15, low]], &[g]), 0.05));
    }
    // the bridle hangs from her fist in loops, the bit at the bottom
    let strap = cfg.pick(0.33, 0.48);
    let q = |x: f64, y: f64, z: f64| c + b.r * v(x, y, z);
    o.push(add(Cone(q(0.0, 0.0, -1.2), q(0.1, 0.0, 1.25), rh, rh), 0.08));
    for (x, y, low) in [(-0.7, -0.45, -5.0), (0.75, -0.3, -4.2)] {
        o.push(add(curve(&[q(0.0, 0.0, 1.1), q(0.0, 0.0, -1.1), q(x, y, -2.4), q(1.1 * x, y, low), q(0.15 * x, y - 0.25, low - 0.6)], &[strap]), 0.06));
    }
    o.push(add(curve(&[q(0.05, 0.0, 1.1), q(-0.4, -0.6, 1.75), q(0.4, -0.85, 1.6), q(0.05, -0.3, 0.9)], &[strap]), 0.06));
    // bit: a jointed bar with a ring at each end
    let (u, w) = (q(-0.8, -0.5, -5.2), q(0.85, -0.4, -4.5));
    o.push(add(Cone(u, w, strap, strap), 0.05));
    for p in [u, w] {
        o.push(add(hoop(p - UP * 0.35, b.dir(0.3, -1.0, 0.0), 0.62, cfg.pick(0.27, 0.42)), 0.05));
    }
    // brow band between the two cheek straps
    o.push(add(curve(&[q(-0.72, -0.45, -2.7), q(0.0, -0.8, -3.0), q(0.75, -0.3, -2.7)], &[strap]), 0.05));
    o
}

/// Left arm, the flat hand against the side of the pony's nose, the fingers over the bridge of it.
fn shove(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let h = pony_head();
    // out: from the nose toward her, up: along the fingers
    let out = (h.r.0[1] * 0.55 - h.r.0[0] * 0.85).unit();
    let up = h.r.0[2];
    let m = basis(up, out);
    let x = m.0[0];
    let palm = h.p(v(-1.2, 7.2, 0.2));
    let sh = t.p(2.6, 0.1, 5.7);
    let (e, w) = two_bone(sh, palm + out * 0.85 - up * 0.45, 3.95, 3.8, v(0.6, -1.0, -0.6));
    let mut o = sleeved(cfg, sh, e, w, 0.95);
    o.push(add(Cone(w, palm + out * 0.15 - up * 0.2, 0.6, 0.62), 0.2));
    o.push(add(Ellipsoid(palm, v(0.9, 0.5, 0.88), m), 0.12));
    let r = cfg.pick(0.29, 0.48);
    for u in linspace(-1.0, 1.0, cfg.choose(4, 3)) {
        // bent over the nose
        let a = palm + x * (0.62 * u) + up * 0.55;
        let b = palm + x * u + up * (1.15 - 0.12 * u * u) - out * 0.2;
        let c = palm + x * (1.2 * u) + up * (1.45 - 0.2 * u * u) - out * 0.8;
        o.push(add(curve(&[a, b, c], &[r * 1.08, r, r]), 0.08));
    }
    // thumb, on the side of the nostrils
    let s = if x.dot(h.r.0[1]) > 0.0 { 1.0 } else { -1.0 };
    o.push(add(curve(&[palm + x * (0.5 * s) - up * 0.35, palm + x * (1.15 * s) + up * 0.05 - out * 0.05, palm + x * (1.45 * s) + up * 0.35 - out * 0.35], &[r * 1.15, r * 1.1, r]), 0.1));
    o
}

/// Teeth set, one brow down; hair cropped short, standing up at the crown, a straw in it.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let face = Woman {
        look: (0.1, 0.02),
        brows: [0.22, 0.0],
        nose: (0.46, 0.27),
        broad: 1.0,
        mouth: [[-0.55, -1.94, -1.22], [-0.2, -2.1, -1.36], [0.2, -2.1, -1.4], [0.58, -1.92, -1.52]],
    };
    let mut o = woman(cfg, &l, &face);
    let mut rng = Rng::new(1719);
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.85, 0.1, -0.3], [cfg.pick(0.34, 0.45), 0.45, 0.65]), 0.1)); // ear
    }
    // short tufts in rows from the crown outward
    let rows = cfg.choose(vec![(0.3, 6), (0.75, 10), (1.2, 13), (1.65, 14)], vec![(0.35, 5), (0.95, 7), (1.55, 9)]);
    for (tilt, n) in rows {
        for a in round(n, 2.0 * tilt) {
            // none over the face
            let (s, c) = a.sin_cos();
            if tilt > 1.0 && -c > 0.35 {
                continue;
            }
            let d = v(s * f64::sin(tilt), c * f64::sin(tilt), f64::cos(tilt));
            let root = [1.75 * d[0], 0.45 + 1.8 * d[1], 0.1 + 2.0 * d[2]];
            let j = rng.uniform(-0.25, 0.25);
            let lift = 0.55 - 0.2 * tilt;
            let tip = [root[0] + 0.75 * d[0] + j, root[1] + 0.8 * d[1] + 0.25, root[2] + 0.35 * d[2] + lift - 0.55 * tilt];
            let mid = [0.5 * (root[0] + tip[0]) + 0.15 * d[0], 0.5 * (root[1] + tip[1]) + 0.15 * d[1], 0.5 * (root[2] + tip[2]) + 0.2];
            o.push(add(l.tube(&[root, mid, tip], &[0.55, 0.46, cfg.pick(0.27, 0.46)]), 0.1));
        }
    }
    // fringe pushed to one side
    for (x, z) in cfg.choose(vec![(-0.9, 1.25), (-0.3, 1.15), (0.3, 1.1), (0.9, 1.05)], vec![(-0.7, 1.2), (0.5, 1.1)]) {
        o.push(add(l.tube(&[[x - 0.4, -0.7, 2.25], [x, -1.6, 1.8], [x + 0.55, -1.85, z]], &[0.5, 0.44, cfg.pick(0.27, 0.45)]), 0.1));
    }
    let r = cfg.pick(0.27, 0.42);
    o.push(add(l.cone([-1.5, 0.9, 1.2], [-0.7, 1.7, 2.75], r, r), 0.03));
    o
}

// ---------------------------------------------------------------- straw

/// Straw on the floor, a heap of it, and the pitchfork stuck in the heap, leaning on the post.
fn straw(cfg: &Cfg) -> Vec<Op> {
    let mut rng = Rng::new(1720);
    let heap = at(6.4, -5.0, 0.0);
    let mut o = vec![add(Ellipsoid(heap, v(3.3, 2.6, 1.9), rot(0.0, 0.0, 35.0)), 0.3)];
    let r = cfg.pick(0.27, 0.42);
    for _ in 0..cfg.choose(46, 22) {
        // lying on the heap, one end out
        let (a, k) = (rng.uniform(0.0, TAU), rng.uniform(0.1, 0.95f64));
        let q = v(3.2 * k * a.cos(), 2.5 * k * a.sin(), 1.85 * (1.0 - k * k).sqrt());
        let p = heap + rot(0.0, 0.0, 35.0) * q;
        let g = rng.uniform(0.0, TAU);
        let d = v(g.cos(), g.sin(), rng.uniform(-0.15, 0.25)).unit();
        let n = rng.uniform(0.8, 1.4);
        o.push(add(Cone(p - d * n, p + d * n, r, r), 0.05));
    }
    for _ in 0..cfg.choose(34, 18) {
        let (a, k) = (rng.uniform(0.0, TAU), rng.uniform(2.0, 10.2));
        let p = v(k * a.cos(), k * a.sin(), H + 0.24);
        let g = rng.uniform(0.0, TAU);
        let d = v(g.cos(), g.sin(), 0.0);
        let n = rng.uniform(0.8, 1.5);
        o.push(add(curve(&[p - d * n, p + v(0.0, 0.0, 0.08), p + d * n + d.cross(UP) * rng.uniform(-0.4, 0.4)], &[r]), 0.05));
    }
    // pitchfork: three tines into the straw, the handle against the stall post
    let foot = heap + v(0.6, 0.6, 2.7);
    let top = v(POSTS[0][0] - 0.75, POSTS[0][1] - 1.05, H + 12.6);
    let d = (top - foot).unit();
    let side = d.cross(UP).unit();
    let haft = cfg.r_haft(0.45);
    o.push(add(Cone(foot, top + d * 0.4, haft, haft), 0.05));
    o.push(add(Cone(foot - d * 0.2, foot + d * 1.3, haft + 0.2, haft + 0.12), 0.06));
    let t = cfg.pick(0.36, 0.48);
    for u in [-1.0, 0.0, 1.0] {
        o.push(add(curve(&[foot, foot + side * (0.75 * u) - d * 0.35, foot + side * (1.15 * u) - d * 1.2, foot + side * (1.15 * u) - d * 3.2], &[t]), 0.08));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let relief = heightfield(Style::Earth, 1718);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| 0.1 + relief(x, y))];
    ops.extend(pony(cfg));
    ops.extend(stall(cfg));
    ops.extend(straw(cfg));
    ops.extend(body(cfg));
    ops.extend(load(cfg));
    ops.extend(head(cfg));
    ops.extend(scarf(cfg));
    ops.extend(shove(cfg));
    let crown = head_frame().p(0.0, 0.4, 2.4)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.12), DIAM)?, &[("crown", crown)])
}
