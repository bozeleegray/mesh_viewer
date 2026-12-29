//! Tea Master (#1704), Medium NPC, 25 mm base: on her knees she whisks a bowl of tea, and nothing will hurry her, not even
//! that the kettle has grown a raccoon dog's head, paws and tail to get off the coals and see what keeps the tea.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::kimono::{arm, collar, drum, obi, pin, seiza, sleeve, updo};
use crate::kits::person::open_hand;
use crate::kits::rustic::Hold;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// Top of the straw mat over the base top.
const MAT: f64 = 0.8;
/// Middle of the sunken hearth and half its opening.
const HEARTH: (f64, f64) = (5.6, -4.9);
const HOLE: f64 = 2.35;
/// Middle of the kettle and its radius.
const KETTLE: V3 = v(HEARTH.0, HEARTH.1, H + 3.7);
const BELLY: f64 = 2.15;
const SIDES: [f64; 2] = [-1.0, 1.0];

/// Scale of her frames: standing, she would be about 20 mm tall.
const TALL: f64 = 0.93;
fn seat() -> Local {
    Local(at(-2.4, 3.2, MAT), rot(0.0, 0.0, 20.0), TALL)
}
/// Trunk from the pelvis up, a little bent.
fn trunk() -> Local {
    let b = seat();
    Local(b.p(0.0, 0.4, 3.2), b.r * rot(7.0, 0.0, 0.0), TALL)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.7, 11.1), seat().r * rot(15.0, 3.0, 4.0), 0.92)
}
/// Foot of the bowl.
fn bowl() -> V3 {
    seat().p(0.7, -4.7, 7.0)
}

fn mat(cfg: &Cfg) -> Op {
    let (pitch, deep) = cfg.choose((0.75, 0.08), (1.7, 0.12));
    ground(base_dims(DIAM).2, 1.0, move |x, y| {
        let (hx, hy) = ((x - HEARTH.0).abs(), (y - HEARTH.1).abs());
        if hx.max(hy) < HOLE + 0.2 {
            return 0.0;
        }
        // two mats side by side, a cloth border on both sides of the seam
        let b = (x + 7.6).abs();
        if b < 1.0 {
            return MAT + 0.12 - if b < 0.12 { 0.3 } else { 0.0 };
        }
        MAT + deep * (TAU * x / pitch).cos() * if (y / 1.5).rem_euclid(2.0) < 1.0 { 1.0 } else { 0.6 }
    })
}

fn hearth(cfg: &Cfg) -> Vec<Op> {
    let c = at(HEARTH.0, HEARTH.1, 0.0);
    let mut o = Vec::new();
    for s in SIDES {
        for (x, y, ex, ey) in [(s * (HOLE + 0.4), 0.0, 0.42, HOLE + 0.8), (0.0, s * (HOLE + 0.4), HOLE + 0.8, 0.42)] {
            o.push(add(Cuboid(c + v(x, y, 0.5), v(ex, ey, 0.75), 0.1, M3::ID), 0.03));
        }
    }
    // ash with glowing coals heaped under the kettle, which they also carry in print
    o.push(add(Ellipsoid(c + UP * 0.1, v(2.3, 2.3, 0.7), M3::ID), 0.1));
    for (i, a) in round(cfg.choose(7, 5), 0.3).enumerate() {
        let r = 0.72 + 0.12 * (i % 3) as f64;
        o.push(add(boulder(c + v(1.25 * a.cos(), 1.25 * a.sin(), 0.75), v(r, 0.8 * r, 0.75), rot(0.0, 0.0, a.to_degrees()), 1704 + i as u64), 0.05));
    }
    o.push(add(boulder(c + UP * 1.25, v(0.95, 0.85, 0.85), M3::ID, 1720), 0.05));
    o
}

/// The kettle with its paws on the frame of the hearth, its lid for a hat.
fn kettle(cfg: &Cfg) -> Vec<Op> {
    let k = Local(KETTLE, M3::ID, 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 0.0], [BELLY, BELLY, 1.85]), 0.0),
        add(hoop(k.p(0.0, 0.0, -0.1), UP, BELLY + 0.02, cfg.pick(0.3, 0.42)), 0.06),
        add(Disc(k.p(0.0, 0.2, 1.3), k.p(0.0, 0.2, 2.15), 1.25, 0.12), 0.12),
    ];
    // rows of knobs in the iron
    let bead = cfg.pick(0.24, 0.4);
    for (z, n) in cfg.choose(vec![(0.5, 20), (0.95, 17)], vec![(0.75, 11)]) {
        let r = BELLY * (1.0 - f64::powi(z / 1.85, 2)).sqrt();
        for a in round(n, 0.1) {
            o.push(add(Sphere(k.p(r * a.cos(), r * a.sin(), z), bead), 0.04));
        }
    }
    // lugs and the bail
    let r = cfg.pick(0.36, 0.48);
    for s in SIDES {
        o.push(add(k.sphere([s * 1.75, 0.7, 1.1], 0.55), 0.1));
    }
    o.push(add(k.tube(&[[-1.75, 0.7, 1.2], [-1.85, 0.8, 2.6], [-1.0, 0.95, 4.0], [0.0, 1.0, 4.35], [1.0, 0.95, 4.0], [1.85, 0.8, 2.6], [1.75, 0.7, 1.2]], &[r]), 0.06));
    // legs spread to the four sides, off the coals
    for x in SIDES {
        for y in SIDES {
            let paw = [x * (HOLE + 0.35), y * (HOLE + 0.2), -2.15];
            o.push(add(k.cone([x * 1.35, y * 1.35, -0.5], [paw[0], paw[1], paw[2] + 0.2], 0.72, 0.56), 0.2));
            o.push(add(k.ell([paw[0], paw[1] - 0.15, paw[2] + 0.05], [0.62, 0.78, 0.45]), 0.12));
            if !cfg.fdm {
                for t in [-0.2, 0.2] {
                    o.push(sub(k.cone([paw[0] + t, paw[1] - 1.0, paw[2] + 0.1], [paw[0] + t, paw[1] - 0.65, paw[2] + 0.42], 0.09, 0.07), 0.03));
                }
            }
        }
    }
    // tail, ringed
    let tail = [[0.7, 1.7, 0.0], [2.0, 2.7, 0.3], [3.1, 2.7, 1.7], [3.2, 2.0, 3.4], [2.7, 1.5, 4.7]];
    o.push(add(k.tube(&tail, &[0.7, 0.95, 1.15, 1.05, cfg.pick(0.35, 0.5)]), 0.15));
    let line = spline(&tail.map(|p| k.at(V3(p))), 6);
    for i in [9, 13, 17] {
        let d = (line[i + 1] - line[i - 1]).unit();
        o.push(sub(hoop(line[i], d, 1.17, cfg.pick(0.14, 0.2)), 0.12));
    }
    o.extend(raccoon_dog(cfg));
    o
}

fn raccoon_dog(cfg: &Cfg) -> Vec<Op> {
    // looks over the edge toward her bowl
    let l = Local(KETTLE + v(-0.5, -1.55, 1.95), rot(4.0, 0.0, -28.0), 0.98);
    let mut o = vec![
        add(l.ell([0.0, 0.3, 0.0], [1.5, 1.35, 1.25]), 0.25),
        add(l.cone([0.0, -0.7, -0.3], [0.0, -1.75, -0.42], 0.68, 0.4), 0.2),
        add(l.sphere([0.0, -2.1, -0.25], cfg.pick(0.28, 0.42)), 0.05),
    ];
    for s in SIDES {
        // ruff of the cheeks, mask, ears
        o.push(add(l.cone([s * 1.0, -0.2, -0.35], [s * 1.85, 0.2, -0.75], 0.7, cfg.pick(0.3, 0.46)), 0.15));
        o.push(add(l.ell_r([s * 0.68, -0.92, 0.18], [0.52, 0.28, 0.36], rot(0.0, s * 24.0, s * 24.0)), 0.05));
        o.push(add(l.ell([s * 1.15, 0.25, 1.05], [0.55, cfg.pick(0.34, 0.46), 0.6]), 0.1));
        if !cfg.fdm {
            o.push(add(l.sphere([s * 0.6, -1.14, 0.22], 0.2), 0.02));
            o.push(sub(l.sphere([s * 0.58, -1.36, 0.24], 0.1), 0.02));
            o.push(sub(l.ell([s * 1.18, -0.08, 1.12], [0.3, 0.2, 0.34]), 0.05));
            o.push(sub(l.tube(&[[0.0, -2.05, -0.55], [s * 0.3, -1.75, -0.72], [s * 0.6, -1.25, -0.62]], &[0.09]), 0.03));
        }
    }
    // the lid, askew between the ears
    let h = Local(l.p(0.0, 0.2, 1.2), l.r * rot(-6.0, 9.0, 0.0), 1.0);
    o.push(add(Disc(h.p(0.0, 0.0, -0.3), h.p(0.0, 0.0, 0.2), 1.12, 0.12), 0.05));
    o.push(add(h.cone([0.0, 0.0, 0.1], [0.0, 0.0, 0.5], 0.6, 0.34), 0.08));
    o.push(add(h.sphere([0.0, 0.0, 0.75], cfg.pick(0.38, 0.48)), 0.05));
    o
}

/// Caddy with the scoop across its lid, a second cloth folded on the mat, and the flower in its vase.
fn things(cfg: &Cfg) -> Vec<Op> {
    let c = at(-4.0, -7.3, MAT);
    let mut o = vec![
        add(Disc(c - UP * 0.3, c + UP * 2.0, 1.2, 0.25), 0.03),
        add(Disc(c + UP * 1.45, c + UP * 2.45, 1.28, 0.3), 0.02),
        add(curve(&[c + v(-1.5, 0.35, 2.6), c + v(0.0, 0.0, 2.6), c + v(1.5, -0.35, 2.65), c + v(2.0, -0.5, 3.0)], &[cfg.pick(0.31, 0.46), cfg.pick(0.31, 0.46), cfg.pick(0.31, 0.46), 0.46]), 0.05),
    ];
    let q = Local(at(-7.9, -3.0, MAT), rot(0.0, 0.0, 24.0), 1.0);
    o.push(add(q.cuboid([0.0, 0.0, 0.2], [1.3, 1.1, 0.35], 0.2), 0.03));
    o.push(add(q.cuboid([0.12, 0.1, 0.65], [1.2, 1.0, 0.3], 0.2), 0.03));
    // narrow vase on a foot
    let p = at(6.6, 5.5, MAT);
    o.push(add(Cuboid(p + UP * 0.1, v(1.5, 1.5, 0.4), 0.12, rot(0.0, 0.0, 12.0)), 0.03));
    o.push(add(union![0.5; Ellipsoid(p + UP * 1.7, v(1.15, 1.15, 1.4), M3::ID), Cone(p + UP * 2.6, p + UP * 4.5, 0.62, 0.55)], 0.05));
    o.push(add(hoop(p + UP * 4.6, UP, 0.5, cfg.pick(0.3, 0.42)), 0.05));
    let r = cfg.pick(0.34, 0.5);
    let bend = [p + UP * 4.2, p + v(-0.2, 0.0, 6.2), p + v(-1.0, -0.4, 8.0), p + v(-1.5, -1.0, 9.0)];
    o.push(add(curve(&bend, &[r]), 0.06));
    let f = bend[3];
    let n = v(-0.45, -0.85, 0.35).unit();
    let m = basis(n, UP);
    for i in 0..5 {
        let (s, c) = (TAU * i as f64 / 5.0).sin_cos();
        let d = m.0[0] * s + m.0[1] * c;
        o.push(add(Ellipsoid(f + d * 0.8 + n * 0.2, v(0.68, cfg.pick(0.32, 0.46), 0.78), basis(d + n * 0.4, n)), 0.05));
    }
    o.push(add(Sphere(f + n * 0.5, cfg.pick(0.46, 0.55)), 0.05));
    for (t, d) in [(1, v(0.9, -0.3, 0.45)), (2, v(0.75, 0.2, 0.75)), (1, v(-0.75, -0.55, 0.3))] {
        let (a, d) = (bend[t], d.unit());
        o.push(add(Ellipsoid(a + d * 1.1, v(0.55, cfg.pick(0.31, 0.46), 1.15), basis(d, UP)), 0.1));
    }
    o
}

fn robe(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (seat(), trunk(), head_frame());
    let g = || Gown {
        rows: vec![[-0.4, 2.4, 2.1, 0.0, 0.1], [1.6, 2.15, 1.9, 0.0, 0.0], [4.2, 2.25, 1.85, 0.0, -0.1], [6.4, 2.45, 1.75, 0.0, 0.0], [7.9, 2.05, 1.45, 0.0, 0.15], [8.9, 1.15, 1.05, 0.0, 0.2]],
        folds: |a: f64, z: f64| 0.05 * (5.0 * a + 0.8 * z).cos() * ((z - 4.5) / 1.5).clamp(0.0, 1.0) * ((8.0 - z) / 1.5).clamp(0.0, 1.0),
        frame: t,
    };
    let mut o = seiza(cfg, &b);
    o.push(add(g(), 0.35));
    o.push(add(Cone(t.p(0.0, 0.1, 8.0), l.p(0.0, 0.4, -1.2), 0.95, 0.88), 0.25));
    o.push(sub(t.ell([0.0, -1.4, 8.5], [0.6, 0.6, 1.0]), 0.12));
    o.extend(collar(cfg, &g(), 8.6, 3.0));
    o.extend(obi(cfg, g(), 1.2, 4.3, 0.35));
    o.extend(drum(cfg, &Local(t.p(0.0, 2.1, 2.9), t.r, 0.9)));
    // the tea cloth, folded to a triangle and tucked into the sash at her left
    let (p, n) = g().on(62.0, 2.4, 0.55);
    let side = UP.cross(n).unit();
    for (x, len) in cfg.choose(vec![(-0.5, 1.5), (0.0, 2.2), (0.5, 1.5)], vec![(-0.4, 1.6), (0.35, 1.9)]) {
        o.push(add(curve(&[p + side * x + UP * 0.8, p + side * (0.4 * x) - UP * len], &[0.42, 0.4]), 0.15));
    }

    // left hand under the bowl
    let c = bowl() - UP * 0.42;
    let fwd = b.dir(-0.75, -0.65, 0.0);
    let sh = t.p(2.15, 0.1, 7.5);
    let (e, w) = two_bone(sh, c - fwd * 1.3 - UP * 0.1, 3.5, 3.3, b.dir(1.0, 0.2, -0.8));
    o.extend(sleeve(cfg, [sh, e, w], 0.6, 0.82, 2.4));
    o.push(add(Cone(w, c - fwd * 0.3, 0.55, 0.45), 0.15));
    o.extend(open_hand(cfg, c, fwd, UP, 0.95, 0.35, 0.25, true));
    // right hand on the whisk
    let c = bowl() + UP * 3.1;
    let hold = Hold { c, axis: b.dir(-0.15, 0.1, 1.0), rh: cfg.pick(0.45, 0.52), out: b.dir(-0.9, 0.3, 0.0), thumb: 1.0 };
    o.extend(arm(cfg, t.p(-2.15, 0.1, 7.5), hold, b.dir(-1.0, 0.2, -0.6), 0.6, 0.85, 0.92, 2.4).0);
    o
}

/// Bowl with froth to the rim, and the bamboo whisk standing in it.
fn tea(cfg: &Cfg) -> Vec<Op> {
    let (c, b) = (bowl(), seat());
    let r = 1.65;
    let mut o = vec![
        add(Disc(c - UP * 0.15, c + UP * 0.4, 0.8, 0.1), 0.05),
        add(union![0.3; Ellipsoid(c + UP * 1.0, v(r, r, 0.95), M3::ID), Disc(c + UP * 0.8, c + UP * 1.8, r, 0.2)], 0.05),
        sub(Disc(c + UP * 1.45, c + UP * 2.6, r - cfg.pick(0.5, 0.6), 0.1), 0.05),
        add(hoop(c + UP * 1.75, UP, r - 0.25, cfg.pick(0.32, 0.42)), 0.04),
    ];
    for (i, a) in round(cfg.choose(9, 5), 0.2).enumerate() {
        let q = 0.85 - 0.12 * (i % 3) as f64;
        o.push(add(Sphere(c + v(q * a.cos(), q * a.sin(), 1.42), cfg.pick(0.3, 0.45)), 0.08));
    }
    // whisk: handle, thread, tines
    let ax = b.dir(-0.15, 0.1, 1.0);
    let grip = c + UP * 3.1;
    let q = |t: f64| grip + ax * t;
    let h = cfg.pick(0.45, 0.52);
    o.push(add(Disc(q(-1.0), q(1.35), h, 0.08), 0.03));
    o.push(add(hoop(q(-0.85), ax, h + 0.02, cfg.pick(0.24, 0.34)), 0.04));
    o.push(add(Cone(q(-1.75), q(-0.9), 0.62, h), 0.05));
    let m = basis(ax, v(0.0, -1.0, 0.0));
    for a in round(cfg.choose(10, 6), 0.0) {
        let d = m.0[0] * a.cos() + m.0[1] * a.sin();
        let t = cfg.pick(0.24, 0.36);
        o.push(add(Cone(q(-0.95) + d * 0.35, q(-1.95) + d * 0.68, t, t), 0.03));
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = woman(cfg, &l, &Woman {
        look: (0.03, -0.14),
        brows: [0.1, 0.1],
        nose: (0.5, 0.27),
        broad: 0.98,
        mouth: [[-0.5, -1.99, -1.27], [-0.18, -2.1, -1.35], [0.18, -2.1, -1.35], [0.5, -1.99, -1.27]],
    });
    if !cfg.fdm {
        // years: beside the mouth, at the corners of the eyes, across the brow
        for s in SIDES {
            o.push(sub(l.tube(&[[s * 0.45, -2.08, -0.72], [s * 0.78, -1.98, -1.05], [s * 0.82, -1.86, -1.5]], &[0.09]), 0.05));
            for dz in [-0.16, 0.12] {
                o.push(sub(l.cone([s * 1.2, -1.76, 0.03 + dz], [s * 1.52, -1.45, 0.03 + 2.0 * dz], 0.08, 0.05), 0.04));
            }
        }
        o.push(sub(l.tube(&linspace(-0.7, 0.7, 5).map(|x| [x, -1.86 + 0.16 * x * x, 1.12 + 0.06 * (4.0 * x).cos()]).collect::<Vec<_>>(), &[0.08]), 0.05));
    }
    o.extend(updo(cfg, &l));
    o.extend(pin(cfg, &l, [-1.5, 1.9, 1.75], [2.3, 1.9, 2.5], 0.42));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![mat(cfg)];
    ops.extend(hearth(cfg));
    ops.extend(kettle(cfg));
    ops.extend(things(cfg));
    ops.extend(robe(cfg));
    ops.extend(tea(cfg));
    ops.extend(head(cfg));
    let crown = head_frame().p(0.0, 0.35, 2.57)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.11), DIAM)?, &[("crown", crown)])
}
