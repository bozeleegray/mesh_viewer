//! Star Reader (#1821), human, Medium NPC, 25 mm base: an old man takes the height of a planet through two crossed sticks and
//! has the bark book ready to write it down. The planet is a firefly that has sat down in the fork.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::hand;
use crate::kits::city::{brows, front_opening};
use crate::kits::folk::*;
use crate::kits::temple_folk::*;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// The round step: its middle, radius and top above the base top.
const STEP: V3 = V3([0.0, 1.0, 1.9]);
const STEP_R: f64 = 6.3;

// ---------------------------------------------------------------- frames

/// As he stands: -Y ahead of him, x > 0 his left; z counts from the soles.
fn stand() -> Local {
    Local(at(STEP[0], STEP[1], STEP[2]), rot(0.0, 0.0, -28.0), 1.0)
}
/// Trunk, bent back a little: the heavens are high.
fn trunk() -> Local {
    let b = stand();
    let m = b.r * rot(-3.0, 0.0, 0.0);
    Local(b.p(0.0, 0.0, 6.0) - m * v(0.0, 0.0, 6.0), m, 1.0)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.5, 19.4), stand().r * rot(-13.0, 4.0, 0.0), 0.95)
}
/// Where the sticks cross, before his right eye.
fn fork() -> Local {
    let l = head_frame();
    Local(l.p(-0.78, -5.2, 0.0), l.r, 1.0)
}
fn shoulder(s: f64) -> V3 {
    trunk().p(2.1 * s, 0.1, 15.2)
}

// ---------------------------------------------------------------- base

/// Round step with signs of the planets round its side.
fn step(cfg: &Cfg) -> Vec<Op> {
    let c = at(STEP[0], STEP[1], 0.0);
    let top = UP * STEP[2];
    let mut o = vec![add(Disc(c - UP * 0.5, c + top, STEP_R, 0.22), 0.05)];
    o.push(sub(hoop(c + top, UP, STEP_R - 0.95, cfg.pick(0.17, 0.26)), 0.05));
    let n = cfg.choose(16, 12);
    for i in 0..n {
        // rays on the top
        let (s, k) = (TAU * i as f64 / n as f64).sin_cos();
        let d = v(s, k, 0.0);
        o.push(sub(rod(c + top + d * 3.9, c + top + d * (STEP_R - 1.5), cfg.pick(0.15, 0.24)), 0.04));
    }
    let what = [Sign::Star, Sign::Number(2), Sign::Star, Sign::Spiral, Sign::Star, Sign::Number(4)];
    for i in 0..14 {
        let m = rot(0.0, 0.0, 360.0 * i as f64 / 14.0);
        o.extend(sign(cfg, &Local(c + m * v(0.0, -STEP_R, 1.18), m, 0.55), what[i % 6]));
    }
    o
}

/// Disc of polished obsidian in a frame of rays, propped against the step.
fn mirror(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(4.25, -3.89, 2.75), rot(0.0, 0.0, 41.0) * rot(-24.0, 0.0, 0.0), 1.0);
    let mut o = vec![add(l.disc([0.0, 0.45, 0.0], [0.0, -0.3, 0.0], 2.05, 2.05, 0.12), 0.04)];
    o.push(add(hoop(l.p(0.0, -0.3, 0.0), l.dir(0.0, 1.0, 0.0), 1.85, cfg.pick(0.3, 0.42)), 0.05));
    let n = cfg.choose(12, 8);
    for i in 0..n {
        let (s, c) = (TAU * i as f64 / n as f64).sin_cos();
        o.push(add(l.cone([1.9 * s, 0.05, 1.9 * c], [2.75 * s, 0.05, 2.75 * c], 0.46, cfg.pick(0.27, 0.42)), 0.06));
    }
    if !cfg.fdm {
        // glint across the glass
        o.push(add(l.tube(&[[-0.95, -0.3, 0.2], [-0.2, -0.3, 0.95]], &[0.14]), 0.05));
        o.push(add(l.tube(&[[-0.85, -0.3, -0.35], [0.35, -0.3, 0.85]], &[0.1]), 0.05));
    }
    o
}

/// Oil bowl on three feet, burning.
fn bowl(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-8.0, -3.7, PAVE - 0.1), M3::ID, 1.0);
    let mut o = Vec::new();
    for i in 0..3 {
        let (s, c) = (TAU * (i as f64 + 0.25) / 3.0).sin_cos();
        o.push(add(l.cone([1.05 * s, 1.05 * c, 0.1], [0.8 * s, 0.8 * c, 1.0], 0.42, 0.5), 0.12));
    }
    o.push(add(l.ell([0.0, 0.0, 1.65], [1.75, 1.75, 1.15]), 0.08));
    o.push(sub(l.disc([0.0, 0.0, 2.0], [0.0, 0.0, 3.4], 2.2, 2.2, 0.05), 0.03));
    o.push(add(hoop(l.p(0.0, 0.0, 2.0), UP, 1.55, cfg.pick(0.32, 0.42)), 0.05));
    o.push(sub(l.ell([0.0, 0.0, 2.2], [1.25, 1.25, 0.5]), 0.05));
    o.push(add(l.cone([0.0, 0.0, 1.4], [0.0, 0.0, 2.2], 0.55, 0.45), 0.1));
    let a = l.p(0.0, 0.0, 1.9);
    o.push(tongue(cfg, a, v(0.35, 0.1, 0.0), 3.2, 0.72));
    o.push(tongue(cfg, a + v(-0.35, -0.2, 0.0), v(-0.45, -0.1, 0.0), 2.1, 0.5));
    o.push(tongue(cfg, a + v(0.3, -0.25, 0.0), v(0.55, -0.2, 0.0), 1.8, 0.45));
    o
}

/// The folded book: it lies open on his left hand, runs down over the edge of the step and on across the paving.
fn book_strip(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let x = 2.3;
    let w = 1.45;
    let t = cfg.pick(0.3, 0.44);
    let p = [
        (-2.6, 11.0), (-4.35, 10.8), (-6.1, 11.05), (-7.0, 9.6), (-6.45, 7.8), (-7.1, 6.0), (-6.5, 4.2), (-7.15, 2.4), (-6.6, 0.6),
        (-7.2, -1.05), (-8.9, -1.0), (-10.1, -0.75),
    ];
    let p: Vec<V3> = p.map(|(y, z)| b.p(x, y, z)).into();
    let side = b.r.0[0];
    let r = cfg.pick(0.13, 0.22);
    let mut o = Vec::new();
    for (i, q) in p.windows(2).enumerate() {
        let d = q[1] - q[0];
        let n = side.cross(d.unit());
        let m = M3([side, d.unit(), n]);
        let c = mix(q[0], q[1], 0.5);
        o.push(add(Cuboid(c, v(w, 0.5 * d.len(), t), 0.08, m), 0.03));
        o.push(add(rod(q[1] - side * (w - 0.1), q[1] + side * (w - 0.1), t + 0.03), 0.02));
        // two columns of signs on the page
        // the written side looks up on the hand and on the ground, away from him in between
        let at = |u: f64, h: f64| c + side * u + d.unit() * h - n * t;
        for u in [-0.72, 0.72] {
            if cfg.fdm {
                o.push(sub(Sphere(at(u, 0.0), 0.3), 0.04));
                continue;
            }
            match (i + usize::from(u > 0.0)) % 3 {
                0 => {
                    o.push(sub(rod(at(u - 0.4, 0.3), at(u + 0.4, 0.3), r), 0.03));
                    for k in [-0.3, 0.05, 0.4] {
                        o.push(sub(Sphere(at(u + k - 0.05, -0.2), 0.17), 0.03));
                    }
                }
                1 => {
                    o.push(sub(rod(at(u - 0.4, 0.0), at(u + 0.4, 0.0), r), 0.03));
                    o.push(sub(rod(at(u, -0.42), at(u, 0.42), r), 0.03));
                }
                _ => {
                    o.push(sub(hoop(at(u, 0.0), n, 0.36, r), 0.03));
                    o.push(sub(Sphere(at(u, 0.0), 0.15), 0.03));
                }
            }
        }
    }
    o
}

// ---------------------------------------------------------------- the old man

type Cloth = Gown<fn(f64, f64) -> f64>;

fn robe() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.18 * ((9.0 - z) / 6.0).clamp(0.0, 1.0) * (7.0 * a + 0.4).cos()
    }
    let rows = vec![
        [1.0, 2.55, 2.3, 0.0, 0.0],
        [4.5, 2.2, 1.95, 0.0, 0.0],
        [8.5, 2.0, 1.7, 0.0, 0.0],
        [11.2, 1.75, 1.5, 0.0, 0.0],
        [13.4, 1.95, 1.55, 0.0, 0.0],
        [15.0, 2.15, 1.45, 0.0, 0.1],
        [16.2, 1.65, 1.2, 0.0, 0.2],
        [17.0, 1.05, 1.0, 0.0, 0.1],
    ];
    Gown { rows, folds, frame: trunk() }
}

/// The spotted hide, worn as a cape.
fn cape() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        let low = ((13.0 - z) / 10.0).clamp(0.0, 1.0);
        // the hem hangs in points, like the legs of a skin
        0.3 * low * (5.0 * a).cos()
    }
    let rows = vec![
        [2.7, 3.7, 3.25, 0.0, 0.55],
        [7.0, 3.35, 2.8, 0.0, 0.4],
        [11.2, 3.0, 2.3, 0.0, 0.2],
        [14.2, 3.0, 2.0, 0.0, 0.15],
        [15.9, 2.5, 1.65, 0.0, 0.2],
        [16.9, 1.6, 1.4, 0.0, 0.2],
    ];
    Gown { rows, folds, frame: trunk() }
}

/// Half the angle by which the cape stands open in front.
fn gap(z: f64) -> f64 {
    interp(z, &[(2.0, 78.0), (9.0, 70.0), (13.5, 62.0), (15.2, 40.0), (17.0, 30.0)])
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (stand(), trunk(), head_frame());
    let (g, c) = (robe(), cape());
    // rosettes, staggered; the edge of the hide; its tail
    let mut late = Vec::new();
    for (i, z) in cfg.choose(vec![4.2, 6.0, 7.8, 9.6, 11.4, 13.2, 14.8], vec![4.6, 7.4, 10.2, 13.0]).into_iter().enumerate() {
        let n = cfg.choose(9, 6);
        for k in 0..n {
            let a = gap(z) + 14.0 + (332.0 - 2.0 * gap(z)) * (k as f64 + 0.5 * (i % 2) as f64) / n as f64;
            if a > 350.0 - gap(z) {
                continue;
            }
            let (q, n) = c.on(a, z, 0.0);
            late.push(sub(hoop(q, n, cfg.pick(0.47, 0.5), cfg.pick(0.14, 0.24)), 0.04));
            if !cfg.fdm {
                late.push(sub(Sphere(q, 0.15), 0.03));
            }
        }
    }
    for s in [-1.0, 1.0] {
        let edge: Vec<(f64, f64)> = linspace(3.0, 15.8, 9).map(|z| (s * gap(z), z)).collect();
        late.push(add(curve(&c.line(&edge, -0.15), &[cfg.pick(0.36, 0.46)]), 0.08));
        // the forepaws, knotted on the breast
        let paw = [c.on(s * 38.0, 15.6, 0.05).0, t.p(0.9 * s, -1.85, 14.9), t.p(0.1 * s, -2.0, 14.1), t.p(-0.75 * s, -1.95, 13.1)];
        late.push(add(curve(&paw, &[0.62, 0.52, 0.5, 0.56]), 0.08));
        let toes = paw[3] - UP * 0.35;
        for x in cfg.choose(vec![-0.36, 0.0, 0.36], vec![-0.28, 0.28]) {
            late.push(add(Sphere(toes + t.r * v(x, -0.2, -0.12), cfg.pick(0.29, 0.42)), 0.05));
        }
    }
    let tail = [c.on(180.0, 5.0, 0.1).0, c.on(181.0, 3.2, 0.35).0, b.p(0.2, 4.35, 1.4), b.p(0.7, 4.7, 0.45), b.p(1.9, 4.8, 0.4), b.p(2.7, 4.3, 0.45)];
    late.push(add(curve(&tail, &[0.7, 0.62, 0.58, 0.55, 0.52, cfg.pick(0.42, 0.5)]), 0.12));
    for i in cfg.choose(vec![2, 3, 4], vec![3]) {
        late.push(add(hoop(tail[i], tail[i + 1] - tail[i - 1], 0.52, cfg.pick(0.25, 0.36)), 0.05));
    }
    let mut o = vec![add(c, 0.05), front_opening(t, 2.2, 17.2, gap)];
    for s in [-1.0, 1.0] {
        o.extend(sandal(cfg, b.p(1.2 * s, -1.0, 1.15), b.dir(0.2 * s, -1.0, 0.0), UP, s, 1.0));
        o.push(add(Cone(b.p(1.2 * s, -1.0, 1.1), b.p(1.0 * s, 0.0, 4.0), 0.58, 0.9), 0.15));
    }
    // sash with two ends, a border at the hem
    for z in cfg.choose(vec![9.6, 10.3], vec![9.9]) {
        o.push(add(g.band(-180.0, 180.0, z, 0.08, cfg.pick(0.4, 0.52)), 0.06));
    }
    for (a, z) in [(-14.0, 5.6), (6.0, 4.9)] {
        o.push(add(curve(&[g.on(-4.0, 9.9, 0.35).0, g.on(0.5 * (a - 4.0), 7.8, 0.3).0, g.on(a, z, 0.2).0], &[0.45, 0.5, cfg.pick(0.52, 0.6)]), 0.08));
    }
    o.push(add(g.band(-180.0, 180.0, 1.45, 0.0, cfg.pick(0.3, 0.42)), 0.06));
    o.push(add(g, 0.1));
    o.push(add(Cone(t.p(0.0, 0.1, 16.3), l.p(0.0, 0.4, -1.2), 1.0, 0.92), 0.25));
    o.extend(late);
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let mut o = Vec::new();
    // the right hand holds one of the sticks near its lower end, clear of the face
    let (a, c) = (stick(1.0, 0.0), stick(1.0, -2.7));
    let axis = (a - c).unit();
    let sh = shoulder(-1.0);
    let rh = cfg.r_haft(0.36);
    let out = ((sh - c).unit() + b.dir(-0.35, 0.0, 0.0)).perp(axis);
    let (e, w) = two_bone(sh, c + out * (rh + 0.95), 4.1, 4.0, b.dir(-1.0, -0.1, -0.7));
    o.extend(bare_arm(cfg, [sh, e, w], 1.0, 1.0));
    o.push(add(Cone(w, c + out * (rh + 0.4), 0.58, 0.54), 0.15));
    o.extend(grip(cfg, c, axis, out, rh, 0.95, 1.0));
    // the left one lies flat under the book
    let palm = b.p(2.3, -4.35, 10.35);
    let d = b.dir(0.0, -1.0, 0.08);
    let (e, w) = two_bone(shoulder(1.0), palm - d * 1.25, 4.1, 4.0, b.dir(0.8, 0.6, -0.8));
    o.extend(bare_arm(cfg, [shoulder(1.0), e, w], 1.0, 1.0));
    o.push(add(Cone(w, palm - d * 0.3, 0.58, 0.54), 0.2));
    o.extend(hand(cfg, palm, d, UP, 1.05, true, [(3.0, 1.0), (3.0, 1.05), (4.0, 1.0), (6.0, 0.95)], 0.0));
    o
}

/// Point on one of the sticks (s: -1 or +1), t mm above the fork.
fn stick(s: f64, t: f64) -> V3 {
    fork().p(0.5 * s * t, 0.24 * s, 0.866 * t)
}

/// The two sticks, notched for the degrees, and the firefly in the fork.
fn sticks(cfg: &Cfg) -> Vec<Op> {
    let f = fork();
    let r = cfg.r_haft(0.36);
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let q = |t: f64| stick(s, t);
        let low = if s > 0.0 { -4.2 } else { -3.0 };
        o.push(add(rod(q(low), q(3.6), r), 0.04));
        o.push(add(Sphere(q(3.6), r + 0.16), 0.05));
        o.push(add(Sphere(q(low), r + 0.12), 0.05));
        if !cfg.fdm {
            for t in linspace(1.6, 3.1, 4) {
                o.push(sub(hoop(q(t), q(1.0) - q(0.0), r, 0.09), 0.03));
            }
        }
    }
    // lashing
    o.push(add(f.ell([0.0, 0.0, 0.0], [0.62, 0.72, 0.55]), 0.06));
    // firefly: thorax, head, folded wing cases, the lamp raised
    let l = Local(f.p(0.0, 0.0, 0.95), f.r * rot(0.0, 0.0, 25.0), 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.0], [0.5, 0.62, 0.5]), 0.08));
    o.push(add(l.sphere([0.0, -0.68, 0.12], cfg.pick(0.34, 0.44)), 0.05));
    o.push(add(l.cone([0.0, 0.4, 0.15], [0.0, 1.35, 0.7], 0.48, 0.42), 0.06));
    o.push(add(l.sphere([0.0, 1.45, 0.78], 0.48), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([0.42 * s, 0.45, 0.62], [0.36, 0.85, cfg.pick(0.3, 0.42)], rot(28.0, 0.0, 22.0 * s)), 0.05));
        if !cfg.fdm {
            o.push(add(l.tube(&[[0.14 * s, -0.85, 0.35], [0.35 * s, -1.15, 0.65]], &[0.27, 0.22]), 0.04));
        }
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Purse, (-0.02, 0.06), (0.9, 0.62), 0.8);
    o.extend(brows(cfg, &l, [(0.72, 1.0), (0.4, 0.5)], 0.27));
    // the left eye is shut
    o.push(add(l.ell([0.72, -1.8, 0.03], [0.5, 0.42, 0.44]), 0.08));
    o.push(sub(l.tube(&[[0.28, -2.06, -0.02], [0.72, -2.22, -0.12], [1.18, -1.98, 0.02]], &[cfg.pick(0.12, 0.18)]), 0.03));
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            // crow's feet, the fold from the nose
            for (z, dz) in [(0.25, 0.2), (0.02, 0.0), (-0.2, -0.2)] {
                o.push(sub(l.tube(&[[s * 1.3, -1.66, z], [s * 1.6, -1.35, z + dz]], &[0.09]), 0.03));
            }
            o.push(sub(l.tube(&[[s * 0.6, -2.05, -0.6], [s * 0.95, -1.88, -1.05], [s * 0.98, -1.72, -1.55]], &[0.1]), 0.06));
        }
    }
    // thin beard
    o.extend(lock(cfg, &l, &[[0.0, -1.85, -2.0], [0.05, -2.2, -2.9], [0.0, -2.05, -3.8], [0.1, -1.9, -4.6]], [1.0, 0.0, 0.0], 0.32, 3, (0.36, 0.27), 0.08));
    o.extend(ear_spools(cfg, &l, 2.05));
    o.extend(headdress(cfg, &l));
    o
}

/// The tall cloth, wound round a core, each turn tilted against the last.
fn headdress(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![add(l.cone([0.0, 0.3, 1.2], [0.0, 0.65, 4.5], 1.95, 1.75), 0.08)];
    let turns = [(1.15, 1.95, 0.62), (2.1, 1.92, 0.66), (3.05, 1.82, 0.64), (4.0, 1.74, 0.66)];
    for (i, (z, r, t)) in turns.into_iter().enumerate() {
        let tilt = if i % 2 == 0 { 8.0 } else { -9.0 };
        let m = l.r * rot(-6.0, tilt, 0.0);
        let c = l.p(0.0, 0.22 + 0.107 * z, z);
        o.push(add(hoop(c, m.0[2], r * l.s, t * l.s), 0.08));
        if !cfg.fdm {
            // creases of the wound cloth
            for h in [-0.28, 0.22] {
                o.push(sub(hoop(c + m.0[2] * h, m.0[2], (r + f64::sqrt(t * t - h * h)) * l.s, 0.1), 0.05));
            }
        }
    }
    o.push(add(l.ell([0.0, 0.7, 4.75], [1.5, 1.5, 0.95]), 0.15));
    // knot over the brow, its ends standing up
    o.push(add(l.ell([0.0, -2.35, 1.75], [0.72, 0.5, 0.62]), 0.08));
    for s in [-1.0, 1.0] {
        let end = [[s * 0.2, -2.35, 1.9], [s * 0.85, -2.45, 2.6], [s * 1.35, -2.2, 3.5]];
        o.push(add(l.tube(&end, &[0.42, 0.5, cfg.pick(0.5, 0.56)]), 0.08));
    }
    // two long feathers behind
    for (x, len) in [(-0.55, 3.3), (0.6, 2.8)] {
        o.extend(feather(cfg, l.p(x, 1.6, 3.9), l.dir(0.45 * x, 0.35, 1.0), l.dir(0.0, -1.0, 0.3), len, cfg.pick(0.66, 0.85), l.dir(0.0, 1.0, 0.0) * 0.9));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![paved(cfg, DIAM, 4.2, 1821)];
    ops.extend(step(cfg));
    ops.extend(body(cfg));
    ops.extend(mirror(cfg));
    ops.extend(bowl(cfg));
    ops.extend(head(cfg));
    ops.extend(sticks(cfg));
    ops.extend(arms(cfg));
    ops.extend(book_strip(cfg));
    let crown = head_frame().p(0.0, 3.65, 7.1)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
