//! Spider (#1094), Tiny beast on a 25 mm base: it knits its own socks. It sits on a cotton reel wound with its own silk, in
//! spectacles, six feet already in socks and the seventh sock on the needles. A fly, tied up to the chest in yarn, has to
//! hold the skein. Coordinates count z from the top of the base.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::drow_folk::{off, spun, thread, young};
use crate::kits::loft::{self, cord, tube};
use crate::kits::place::{Disc, Local};
use crate::kits::spider::jointed_leg;
use crate::noise::{Noise2, Noise3};
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;
use std::sync::Arc;

const SEED: u64 = 10_941;
/// Middle of the abdomen and its radii; it rests on the reel.
const ABDOMEN: (V3, V3) = (v(0.0, 5.6, 9.1), v(4.0, 4.3, 3.8));
/// Foot of the reel: its axis, the radius of its rims and of the wound silk, the height of its top.
const REEL: (V3, f64, f64, f64) = (v(0.0, 4.6, 0.0), 4.1, 3.2, 5.8);
/// Heel of the sock on the needles, and the open end of its leg.
const HEEL: V3 = v(0.0, -8.0, 5.7);
const OPEN: V3 = v(0.0, -8.0, 9.3);
/// Ball of yarn: middle and radius.
const BALL: (V3, f64) = (v(3.6, -8.1, 1.6), 1.75);
/// The fly's feet.
const FLY: V3 = v(-3.4, -7.3, 0.0);

/// Frame of the carapace, its front raised: the spider looks along local -y.
fn front() -> Local {
    Local::new(v(0.0, -0.9, 9.8), rot(-22.0, 0.0, 0.0), 1.0)
}

/// Point at t from the head to the tip of the needle whose head is on the side x.
fn needle(x: f64, t: f64) -> V3 {
    v(5.2 * x, -6.6, 10.9).lerp(v(-2.6 * x, -8.6, 8.9), t)
}

/// Knitted sock with its leg from `top` to `heel` and its toe along `out`. pattern 0: rows, 1: broad bands, 2: diamonds.
fn sock(cfg: &Cfg, f: &mut Field, top: V3, heel: V3, out: V3, pattern: usize, cuff: bool) {
    let toe = heel + out * 1.25 - UP * 0.08;
    let side = out.cross(UP);
    let amp = 0.12;
    let pattern = cfg.choose(pattern, 1); // FDM: only the bands print
    let knit = move |p: V3| {
        let q = p - heel;
        let u = q.dot(out);
        // length along the sock: up the leg, forward along the foot
        let w = ((u - 0.6) / 0.5).clamp(0.0, 1.0);
        let s = q[2] * (1.0 - w) - (u - 0.6) * w;
        let bands = amp * (4.0 * (TAU * s / 1.9).sin()).clamp(-1.0, 1.0);
        match pattern {
            0 => 0.08 * (TAU * s / 0.62).cos(),
            1 => bands,
            _ => amp * (TAU * s / 1.5).cos() * (4.0 * q.dot(side).atan2(u)).cos(),
        }
    };
    f.add(Displace(Tube::new(&[top, heel, toe], &[0.98, 1.05, 0.92], true), knit, amp), 0.0);
    if cuff {
        // ribbed cuff, rolled over
        let d = (top - heel).unit();
        let m = loft::facing(d);
        let ribs = cfg.pick(0.09, 0.0);
        let rib = move |p: V3| {
            let q = m.inv(p - top);
            ribs * (12.0 * q[1].atan2(q[0])).cos()
        };
        f.add(Displace(Disc { a: top - d * 0.75, b: top + d * 0.45, ra: 1.32, rb: 1.36, ease: 0.3 }, rib, 0.09), 0.04);
    }
}

/// Carapace, eyes, spectacles, jaws, palps and the abdomen with its spinnerets.
fn body(cfg: &Cfg, f: &mut Field) {
    let k = front();
    let fuzz = Noise3::new(0.55, SEED);
    let fur = cfg.pick(0.1, 0.0);
    let (c, r) = ABDOMEN;
    let (chev, step) = (cfg.pick(0.17, 0.2), 1.75);
    let coat = move |p: V3| {
        let q = p - c;
        // chevrons down the back, a pair of dimples in front of them
        let edge = ((q[2] - 0.6) / 0.7).clamp(0.0, 1.0) * ((2.7 - q[0].abs()) / 0.5).clamp(0.0, 1.0);
        let mark = -chev * edge * thread(off(q[1] - 0.6 * q[0].abs(), step), 0.5);
        mark + fur * fuzz.at(v(p[0] * 1.5, p[1] * 0.45, p[2] * 1.5))
    };
    f.add(Displace(Ellipsoid(c, r, M3::ID), coat, 0.3), 0.0);
    for x in [-0.75, 0.75] {
        f.add(Cone(v(x, 9.0, 8.0), v(0.8 * x, 10.1, 7.7), 0.75, cfg.pick(0.45, 0.55)), 0.2);
    }

    let fuzz = Noise3::new(0.5, SEED + 1);
    let short = move |p: V3| 0.8 * fur * fuzz.at(p);
    f.add(Cone(k.p(0.0, 2.2, -0.2), c - v(0.0, 3.4, 0.2), 1.3, 1.3), 0.25);
    f.add(Displace(k.ell([0.0, 0.0, 0.0], [2.9, 3.3, 2.0]), short, 0.12), 0.2);
    let fuzz = Noise3::new(0.5, SEED + 2);
    f.add(Displace(k.ell([0.0, -2.4, 0.5], [2.0, 1.6, 1.7]), move |p: V3| 0.8 * fur * fuzz.at(p), 0.12), 0.7);
    // grooves that run from the middle of the carapace to the legs
    for x in [-1.0, 1.0] {
        for y in [-1.0, 0.7, 2.1] {
            let line: Vec<V3> = linspace(0.12, 0.85, 7)
                .filter_map(|t| f.surface_point(k.p(2.6 * x * t, 0.4 + (y - 0.4) * t, 0.0), k.dir(0.0, 0.0, 1.0), 4.0))
                .collect();
            if line.len() > 3 {
                f.sub(cord(&line, &vec![cfg.pick(0.17, 0.22); line.len()]), 0.12);
            }
        }
    }

    for x in [-1.0, 1.0] {
        // jaws with their fangs, palps that steady the knitting
        f.add(k.cone([0.66 * x, -3.45, -0.5], [0.78 * x, -3.95, -1.95], 0.85, 0.62), 0.12);
        f.add(k.cone([0.75 * x, -4.0, -2.0], [0.4 * x, -4.2, -2.75], cfg.pick(0.34, 0.5), cfg.pick(0.2, 0.46)), 0.06);
        let at = needle(x, 0.5);
        let palp = [k.p(1.55 * x, -2.7, -0.6), k.p(2.6 * x, -4.2, -1.5), at + v(0.9 * x, 1.0, 0.4), at + v(0.0, 0.1, 0.3)];
        f.add(cord(&palp, &[0.6, 0.55, 0.5, 0.62]), 0.1);

        // two large eyes in front, four small ones behind them
        let eye = [0.98 * x, -3.65, 0.95];
        f.add(k.sphere(eye, 0.98), 0.05);
        if !cfg.fdm {
            // pupil turned down to the needles
            let look = k.dir(-0.12 * x, -1.0, -0.22);
            f.sub(Sphere(k.p(eye[0], eye[1], eye[2]) + look * 1.05, 0.36), 0.05);
        }
        for q in [[1.45 * x, -3.0, 1.6], [1.45 * x, -1.5, 1.6]] {
            f.add(k.sphere(q, cfg.pick(0.42, 0.52)), 0.04);
        }
        // spectacles: they rest on the jaws, the arms reach back to the sides of the head
        let t = cfg.pick(0.27, 0.46);
        f.add(Ring(k.p(1.2 * x, -4.4, 0.5), k.dir(0.0, 1.0, 0.0), 1.15, t), 0.03);
        f.add(k.vine(&[[2.3 * x, -4.35, 0.6], [2.35 * x, -3.4, 0.65], [1.85 * x, -2.2, 0.6]], &[t; 3]), 0.04);
    }
    let t = cfg.pick(0.3, 0.5);
    f.add(k.vine(&[[-0.45, -4.4, 0.95], [0.0, -4.5, 1.2], [0.45, -4.4, 0.95]], &[t; 3]), 0.04);
}

/// Eight legs: the first pair holds the needles, the others stand in their socks.
fn legs(cfg: &Cfg, f: &mut Field) {
    let k = front();
    let hair = Arc::new(Noise3::new(0.7, SEED + 3));
    let amp = cfg.pick(0.1, 0.0);
    let (rj, mids) = ([0.92, 0.8, 0.68, 0.58], [(0.95, 0.45), (0.76, 0.4), (0.6, 0.5)]);
    let mut ops = Vec::new();
    let mut socks = Vec::new();
    for x in [-1.0, 1.0] {
        let grip = needle(x, 0.2);
        let pts = [k.p(1.9 * x, -1.9, 0.0), v(4.7 * x, -3.6, 14.6), v(5.5 * x, -5.6, 13.4), grip + v(0.35 * x, 0.1, 0.15)];
        jointed_leg(&mut ops, &pts, &rj, &mids, &hair, amp, 0.84, 0.5);
        // the last joint hooks round the needle
        let hook = [pts[3], grip + v(-0.35 * x, -0.75, 0.0), grip + v(-0.75 * x, -0.15, -0.6)];
        ops.push(add(cord(&hook, &[0.56, 0.5, 0.42]), 0.05));
        for (i, (hip, foot, knee, reach)) in
            [([2.5, -0.5, -0.4], [8.0, -3.4], 11.0, 0.52), ([2.5, 0.8, -0.4], [8.6, 1.5], 12.4, 0.52), ([2.0, 2.0, -0.4], [6.1, 6.2], 11.9, 0.66)]
                .into_iter()
                .enumerate()
        {
            let hip = k.p(hip[0] * x, hip[1], hip[2]);
            let out = v(foot[0] * x, foot[1], 0.0).unit();
            let heel = out * 8.7 + UP * 1.0;
            let half = hip.lerp(heel, reach);
            let high = v(half[0], half[1], knee);
            let ankle = heel + UP * 4.9 - out * 0.35;
            jointed_leg(&mut ops, &[hip, high, ankle, heel], &rj, &mids, &hair, amp, 0.84, 0.5);
            // no two socks of a pair alike
            let pattern = (i + usize::from(x > 0.0)) % 3;
            socks.push((ankle.lerp(heel, 0.42), heel, out, pattern));
        }
    }
    f.apply_ops(&ops);
    for (top, heel, out, pattern) in socks {
        sock(cfg, f, top, heel, out, pattern, true);
    }
}

/// The needles, dressmaker's pins with round heads, with the seventh sock on them, knitted from the toe up; the ball of yarn.
fn knitting(cfg: &Cfg, f: &mut Field) {
    let r = cfg.pick(0.38, 0.54);
    sock(cfg, f, OPEN, HEEL, v(1.0, 0.0, 0.0), 1, false);
    for x in [-1.0, 1.0] {
        f.add(Cone(needle(x, 0.0), needle(x, 0.85), r, r), 0.03);
        f.add(Cone(needle(x, 0.85), needle(x, 1.0), r, cfg.pick(0.22, 0.46)), 0.0);
        f.add(Sphere(needle(x, 0.0), 0.85), 0.05);
        // stitches on the needle
        for t in linspace(0.55, 0.78, 4) {
            let along = (needle(x, 1.0) - needle(x, 0.0)).unit();
            f.add(Ring(needle(x, t), along, r + 0.05, cfg.pick(0.24, 0.3)), 0.04);
        }
    }
    let (c, b) = BALL;
    f.add(spun(cfg, c, V3::splat(b), rot(25.0, 30.0, 10.0), 0.7), 0.05);
    // from the ball to the needles, up the back of the sock
    let yarn = [c + v(0.2, 0.3, 1.2), v(2.9, -7.3, 4.0), v(1.5, -7.1, 5.6), v(0.9, -7.1, 7.4), needle(-1.0, 0.72)];
    f.add(tube(cfg, &yarn, &[0.4; 5]), 0.06);
}

/// Cotton reel wound with silk, the thread coming down from the spinnerets.
fn reel(cfg: &Cfg, f: &mut Field) {
    let (c, rim, wound, top) = REEL;
    let at = |z: f64| c + UP * z;
    f.add(Disc { a: at(-0.4), b: at(1.1), ra: rim, rb: rim, ease: 0.25 }, 0.0);
    f.add(Disc { a: at(top - 1.1), b: at(top), ra: rim, rb: rim, ease: 0.25 }, 0.0);
    let pitch = cfg.pick(0.66, 1.0);
    let turns = move |p: V3| {
        let a = (p[1] - c[1]).atan2(p[0] - c[0]) / TAU;
        -0.16 * thread(off(p[2] - pitch * a, pitch), 0.42 * pitch)
    };
    f.add(Displace(Disc { a: at(0.8), b: at(top - 0.8), ra: wound, rb: wound, ease: 0.1 }, turns, 0.16), 0.0);
    let line = [v(0.0, 9.8, 7.9), v(0.0, 9.35, 6.6), v(0.0, 8.85, 5.4), v(0.3, 8.2, 4.2), v(0.9, 7.5, 3.4)];
    f.add(tube(cfg, &line, &[0.42; 5]), 0.08);
}

/// A house fly tied up in yarn, the skein between its forelegs. It has given up.
fn fly(cfg: &Cfg, f: &mut Field) {
    f.add(spun(cfg, FLY + UP * 2.2, v(1.7, 1.6, 2.6), M3::ID, 2.1), 0.0);
    let l = Local::new(FLY + UP * 5.2, rot(0.0, 0.0, 14.0) * rot(12.0, 0.0, 0.0), 1.0);
    f.add(Cone(FLY + UP * 3.9, l.c, 1.05, 0.8), 0.15);
    f.add(l.ell([0.0, 0.0, 0.0], [1.2, 0.95, 1.05]), 0.1);
    for x in [-1.0, 1.0] {
        let (c, m) = ([0.82 * x, -0.35, 0.22], rot(0.0, 12.0 * x, 25.0 * x));
        f.add(l.ell_r(c, [0.82, 0.88, 1.02], m), 0.04);
        // heavy upper lid
        f.add(l.ell_r([0.84 * x, -0.36, 0.62], [0.92, 0.98, 0.62], m), 0.02);
        if !cfg.fdm {
            f.sub(l.sphere([0.72 * x, -1.24, -0.12], 0.2), 0.03);
        }
        // wings, laid back, out of the wrapping
        let root = FLY + v(0.6 * x, 1.0, 3.7);
        let along = v(0.55 * x, 0.75, 0.62).unit();
        let face = v(0.5 * x, -0.55, 0.6).perp(along).unit();
        let wm = M3([face.cross(along), face, along]);
        f.add(Ellipsoid(root + along * 1.3, v(1.05, cfg.pick(0.36, 0.55), 2.0), wm), 0.08);
        for s in [-0.45, 0.1, 0.55] {
            if !cfg.fdm {
                let p = |t: f64, w: f64| root + along * t + wm * v(w, 0.0, 0.0) + face * 0.38;
                f.sub(cord(&[p(0.6, 0.3 * s), p(1.8, s), p(3.0, 0.9 * s)], &[0.12; 3]), 0.03);
            }
        }
    }
    // mouth turned down, feelers
    f.add(l.cone([0.0, -0.75, -0.45], [0.0, -1.2, -1.05], 0.42, cfg.pick(0.38, 0.5)), 0.1);
    // forelegs and the skein that hangs from them and lies on the wrapping
    let r = cfg.pick(0.4, 0.53);
    let hands = [v(-5.3, -9.0, 4.7), v(-2.2, -9.5, 4.7)];
    for (x, h) in [-1.0, 1.0].into_iter().zip(hands) {
        let elbow = FLY + v(1.95 * x, -0.9, 3.0);
        f.add(cord(&[FLY + v(1.1 * x, -0.3, 3.4), elbow, h, h + v(0.1 * x, -0.1, 0.65)], &[0.5, 0.45, r, r]), 0.08);
    }
    let [a, b] = hands;
    let mid = a.lerp(b, 0.5);
    for (y, sag) in [(-0.35, 1.7), (0.3, 2.3)] {
        let line = [a + v(-0.1, y, 0.0), mid + v(-0.8, 0.5 * y, -0.8 * sag), mid + v(0.0, 0.5 * y, -sag), mid + v(0.8, 0.5 * y, -0.8 * sag), b + v(0.1, y, 0.0)];
        let line = loft::curve(&line, 21);
        f.add(tube(cfg, &line, &[0.5; 21]), 0.05);
    }
    for h in hands {
        f.add(Ellipsoid(h, v(0.62, 0.8, 0.5), M3::ID), 0.1);
    }
}

/// Spiderling in a knitted cap, on the floor at p and looking along d.
fn spiderling(cfg: &Cfg, g: &mut Field, p: V3, d: V3, s: f64) {
    g.apply_ops(&young(cfg, p, UP, d, s));
    let s = s * cfg.pick(1.0, 1.2); // as in `young`
    let head = p + d.unit() * (0.4 * s) + UP * (0.62 * s);
    let rib = cfg.pick(0.07, 0.0);
    let cap = Displace(Ellipsoid(head + UP * 0.25, v(0.62, 0.62, 0.72) * s, M3::ID), move |q: V3| rib * (9.0 * (q[1] - head[1]).atan2(q[0] - head[0])).cos(), 0.07);
    g.add(cap, 0.04);
    g.add(Sphere(head + UP * (0.25 + 0.85 * s), cfg.pick(0.42, 0.55)), 0.06);
}

/// Floorboards with a lost button on them and two spiderlings.
fn ground(cfg: &Cfg, g: &mut Field, r_top: f64) {
    let grain = Noise2::new(0.7, SEED + 4);
    loft::ground(g, r_top, |x, y| {
        let y = y + 1.4;
        let board = (y / 5.2).floor();
        let joint = 0.38 * thread(off(y, 5.2), 0.34);
        // one butt joint in every board
        let butt = 0.3 * thread(x - 9.0 * (2.3 * board + 0.6).sin(), 0.28);
        0.5 + 0.08 * grain.at(0.22 * x + 7.0 * board, 1.6 * y) - joint.max(butt)
    });
    // the button leans on the ball of yarn
    let l = Local::new(v(6.5, -6.3, 1.0), rot(0.0, 0.0, 40.0) * rot(0.0, 24.0, 0.0), 1.0);
    g.add(l.disc([0.0, 0.0, -0.5], [0.0, 0.0, 0.3], 1.6, 1.6, 0.2), 0.0);
    g.add(Ring(l.p(0.0, 0.0, 0.3), l.dir(0.0, 0.0, 1.0), 1.28, cfg.pick(0.3, 0.42)), 0.05);
    for a in linspace(45.0, 315.0, 4).map(f64::to_radians) {
        let (x, y) = (0.5 * a.cos(), 0.5 * a.sin());
        g.apply_ops(&[sub(l.cone([x, y, -0.05], [x, y, 0.8], cfg.pick(0.2, 0.26), cfg.pick(0.2, 0.26)), 0.03)]);
    }
    let floor = 0.34;
    spiderling(cfg, g, v(-4.5, -2.3, floor), v(0.5, -0.9, 0.0), 1.35);
    spiderling(cfg, g, v(4.7, -2.7, floor), v(-0.8, -0.7, 0.0), 1.15);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r, -r, -0.6), v(r, r, 17.0), cfg.vox(0.085));
    let mut g = f.like();
    body(cfg, &mut f);
    legs(cfg, &mut f);
    knitting(cfg, &mut f);
    reel(cfg, &mut f);
    fly(cfg, &mut f);
    ground(cfg, &mut g, r_top);
    // the crown between the eyes, below the knees of the raised legs
    let top = front().p(0.0, -2.4, 2.2)[2];
    figure(loft::finish(cfg, f, &g, DIAM)?, &[("top", top)])
}
