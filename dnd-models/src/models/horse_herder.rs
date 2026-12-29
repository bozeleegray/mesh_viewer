//! Horse Herder (#1708), Medium NPC, 25 mm base: she calms a foal that has bitten through its rope. The palm on its nose does
//! it; the lasso pole has caught only one thing today, and that is her own hat.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::{coat, hand, woman, Eyes};
use crate::kits::folk::*;
use crate::kits::steppe_folk::{boot_leg, closing, foal_head, foal_mane, sash, sleeve, sleeve_on, turf, TURF};
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
const ARM: (f64, f64) = (4.5, 4.2);

// ---------------------------------------------------------------- frames

/// Where she stands: -Y ahead of her, x > 0 her left.
fn stand() -> Local {
    Local(at(-2.6, 1.7, 0.0), rot(0.0, 0.0, 8.0), 1.0)
}
/// Trunk from the pelvis up.
fn trunk() -> Local {
    let g = stand();
    Local(g.p(0.0, 0.0, 10.0), g.r * rot(4.0, 0.0, 0.0), 1.0)
}
/// Head, turned and bent to the foal.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.1, 11.3), stand().r * rot(0.0, 0.0, 14.0) * rot(6.0, 0.0, 0.0), 1.02)
}
/// The foal at her left side; it faces -Y, its feet on z = 0.
fn foal_frame() -> Local {
    Local(at(4.0, 3.3, TURF), rot(0.0, 0.0, -10.0), 1.0)
}
/// Head of the foal, turned to her.
fn muzzle_frame() -> Local {
    Local(foal_frame().p(-0.1, -4.8, 14.8), rot(0.0, 0.0, -28.0) * rot(28.0, 0.0, 0.0), 1.0)
}
/// Foot and tip of the lasso pole.
fn pole() -> (V3, V3) {
    (at(-7.4, -6.0, 0.2), at(-6.2, -0.4, 31.0))
}

// ---------------------------------------------------------------- the foal

fn foal(cfg: &Cfg) -> Vec<Op> {
    let f = foal_frame();
    let neck = [[0.0, -2.5, 9.7], [0.0, -3.9, 12.0], [-0.1, -4.5, 14.3]];
    let mut o = vec![
        add(union![0.9; f.ell([0.0, 0.3, 8.7], [1.8, 3.4, 1.9]), f.ell([0.0, 3.1, 9.1], [1.8, 1.9, 1.9]), f.ell([0.0, -2.4, 8.8], [1.55, 1.6, 1.95])], 0.12),
        add(f.tube(&neck, &[1.5, 1.1, 0.88]), 0.6),
    ];
    let thin = |r: f64| cfg.r_haft(r);
    for s in SIDES {
        // forelegs braced apart
        let (x, y) = (s * 1.55, if s > 0.0 { -3.6 } else { -2.2 });
        let (elbow, knee, fetlock) = ([s * 0.95, -2.3, 7.6], [s * 1.25, 0.5 * (y - 2.3) - 0.2, 4.3], [x, y, 1.35]);
        o.push(add(union![0.3; f.cone(elbow, knee, 1.05, 0.66), f.sphere(knee, 0.72), f.cone(knee, fetlock, 0.58, 0.52), f.sphere(fetlock, 0.62)], 0.4));
        o.push(add(union![0.2; f.cone(fetlock, [x, y - 0.35, 0.7], thin(0.5), 0.55), f.disc([x, y - 0.4, -0.15], [x, y - 0.35, 0.8], 0.86, 0.64, 0.1)], 0.08));
        // hind legs with the angle at the hock
        let (x, y) = (s * 1.2, if s > 0.0 { 3.6 } else { 4.4 });
        let (hock, fetlock) = ([x, y + 0.55, 4.5], [x, y, 1.35]);
        o.push(add(f.ell([s * 1.0, 3.2, 7.7], [1.0, 1.55, 1.95]), 0.5));
        o.push(add(union![0.3; f.cone([s * 1.1, 2.9, 6.6], hock, 1.0, 0.64), f.sphere(hock, 0.7), f.cone(hock, fetlock, 0.58, 0.52), f.sphere(fetlock, 0.62)], 0.35));
        o.push(add(union![0.2; f.cone(fetlock, [x, y - 0.35, 0.7], thin(0.5), 0.55), f.disc([x, y - 0.4, -0.15], [x, y - 0.35, 0.8], 0.86, 0.64, 0.1)], 0.08));
    }
    // bushy tail, clamped down
    for x in cfg.choose(vec![-0.3, 0.0, 0.3], vec![0.0]) {
        o.push(add(f.tube(&[[0.0, 4.6, 10.0], [x, 5.6, 9.2], [1.6 * x, 5.7, 7.3], [2.0 * x, 5.25, 5.6]], &[0.5, 0.62, 0.55, cfg.pick(0.34, 0.52)]), 0.1));
    }
    let m = spline(&neck.map(|q| f.p(q[0], q[1], q[2])), 5);
    o.extend(foal_mane(cfg, &m, f.dir(0.0, 1.0, 0.45), &[(0.0, 1.4), (0.5, 1.05), (1.0, 0.85)]));

    // both ears turned to her
    let q = muzzle_frame();
    o.extend(foal_head(cfg, &q, [[-1.35, 0.2, 2.2], [0.25, 0.1, 2.45]], false));
    // halter, and what is left of the rope, its strands chewed apart
    let r = cfg.pick(0.24, 0.38);
    o.push(add(hoop(q.p(0.0, -1.35, 0.0), q.dir(0.0, 1.0, 0.0), 0.82, r), 0.04));
    o.push(add(hoop(q.p(0.0, 0.45, -0.1), q.dir(0.0, 1.0, 0.45), 1.02, r), 0.04));
    for s in SIDES {
        o.push(add(q.tube(&[[s * 0.8, -1.35, -0.1], [s * 1.0, -0.4, -0.35], [s * 1.0, 0.45, -0.3]], &[r]), 0.04));
    }
    let ring = q.p(0.0, -1.3, -0.95);
    o.push(add(Sphere(ring, cfg.pick(0.38, 0.5)), 0.05));
    let end = ring - UP * 2.3 + v(0.15, -0.1, 0.0);
    o.push(add(curve(&[ring, mix(ring, end, 0.5) + v(-0.2, -0.1, 0.0), end], &[cfg.pick(0.36, 0.5)]), 0.05));
    for a in round(cfg.choose(4, 2), 0.4) {
        o.push(add(Cone(end, end + v(0.42 * a.cos(), 0.42 * a.sin(), -0.75), 0.3, cfg.pick(0.27, 0.48)), 0.05));
    }
    o
}

// ---------------------------------------------------------------- base

/// Snubbing post, rubbed bare by ropes; the bitten end of the rope still wound round it.
fn post(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-7.6, 6.3, 0.0), rot(3.0, -4.0, 0.0), 1.0);
    let mut o = vec![
        add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, 7.4], 1.25, 1.0, 0.2), 0.05),
        add(l.ell([0.0, 0.0, 0.55], [1.9, 1.9, 0.55]), 0.3),
        sub(hoop(l.p(0.0, 0.0, 6.2), l.dir(0.0, 0.0, 1.0), 1.15, 0.22), 0.15),
    ];
    for a in round(cfg.choose(7, 4), 0.5) {
        let (s, c) = a.sin_cos();
        o.push(sub(l.tube(&[[1.2 * c, 1.2 * s, 1.2], [1.12 * c + 0.1, 1.12 * s, 3.0], [1.13 * c, 1.13 * s, 4.2]], &[cfg.pick(0.12, 0.17)]), 0.06));
    }
    let r = cfg.pick(0.36, 0.48);
    // two and a half turns, then down to the grass and along it
    let turns = linspace(0.0, 1.0, 34).map(|t| { let a = 5.3 * PI * t + 0.6; [1.28 * a.cos(), 1.28 * a.sin(), 5.7 - 1.5 * t] });
    o.push(add(l.tube(&turns.collect::<Vec<_>>(), &[r]), 0.05));
    let a = 5.3 * PI + 0.6;
    let start = l.p(1.28 * a.cos(), 1.28 * a.sin(), 4.2);
    let line = [start, at(-6.6, 4.9, 2.0), at(-7.4, 3.9, TURF + 0.25), at(-9.2, 3.2, TURF + 0.2), at(-9.7, 1.6, TURF + 0.2), at(-8.7, 0.4, TURF + 0.2)];
    o.push(add(curve(&line, &[r]), 0.06));
    for a in [-0.6, 0.0, 0.6] {
        let e = line[5];
        o.push(add(Cone(e, e + v(0.85 * f64::cos(a), -0.85 * f64::sin(a + 0.6), 0.1), 0.3, cfg.pick(0.27, 0.48)), 0.05));
    }
    o
}

/// Hoof prints round the foal: it did not stand still.
fn prints(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (x, y, a) in cfg.choose(vec![(0.4, -6.6, 20.0), (3.0, -7.4, -15.0), (5.9, -5.6, -50.0), (8.4, -2.6, -70.0), (-2.6, -7.6, 60.0)], vec![(1.0, -7.0, 10.0), (6.4, -5.4, -50.0)]) {
        let l = Local(at(x, y, TURF + 0.12), rot(0.0, 0.0, a), 1.0);
        let arc: Vec<[f64; 3]> = linspace(-140.0, 140.0, 13).map(|b: f64| { let (s, c) = b.to_radians().sin_cos(); [0.72 * s, -0.82 * c, 0.05] }).collect();
        o.push(sub(l.tube(&arc, &[cfg.pick(0.24, 0.3)]), 0.08));
    }
    o
}

// ---------------------------------------------------------------- the woman

fn body(cfg: &Cfg) -> Vec<Op> {
    let (g, t, l) = (stand(), trunk(), head_frame());
    let mut o = Vec::new();
    for s in SIDES {
        let fwd = g.dir(0.25 * s, -1.0, 0.0);
        o.extend(boot_leg(cfg, g.p(1.35 * s, 0.0, 9.6), g.p(1.7 * s, -1.2 - 0.6 * s, TURF + 1.28), fwd, fwd, (4.35, 4.2)));
    }
    let c = coat(t, -8.2, 1.2, 0.0);
    let mut trim = closing(cfg, &c, -7.4);
    for (z, r) in cfg.choose(vec![(-7.9, 0.36), (-7.1, 0.24)], vec![(-7.8, 0.48)]) {
        trim.push(add(c.band(-180.0, 180.0, z, 0.02, r), 0.06));
    }
    trim.extend(sash(cfg, &c, -28.0));
    for s in SIDES {
        trim.push(add(t.ell([s * 1.25, -1.7, 4.7], [1.35, 1.05, 1.2]), 0.5));
    }
    // bridle over the right shoulder: two straps with a rosette, the bit at the lower end
    let on = |a: f64, z: f64| c.on(a, z, 0.28).0;
    let r = cfg.pick(0.33, 0.46);
    let bit = on(-36.0, 2.7);
    trim.push(add(curve(&[bit, on(-44.0, 5.2), on(-50.0, 7.0), t.p(-2.2, 0.0, 8.75), on(-134.0, 6.9), on(-150.0, 4.8), on(-156.0, 2.6)], &[r]), 0.06));
    trim.push(add(curve(&[bit, on(-26.0, 5.0), on(-34.0, 7.1), t.p(-1.6, -0.1, 8.75), on(-150.0, 7.0), on(-164.0, 4.8), on(-156.0, 2.6)], &[r]), 0.06));
    trim.push(add(Sphere(on(-34.0, 5.1), cfg.pick(0.5, 0.6)), 0.08));
    for a in [-50.0, -21.0] {
        let (p, n) = c.on(a, 2.6, 0.35);
        trim.push(add(hoop(p, n, 0.62, cfg.pick(0.29, 0.42)), 0.05));
    }
    trim.push(add(Cone(on(-50.0, 2.6), on(-21.0, 2.6), r, r), 0.05));
    // milk flask of leather on the right hip, with a stopper and a cord to the sash
    let (p, n) = c.on(-84.0, -1.3, 0.75);
    let k = Local(p, basis(n, UP), 1.0);
    trim.push(add(union![0.4; k.ell([0.0, -0.35, 0.0], [1.3, 1.35, 0.72]), k.cone([0.0, 0.6, 0.0], [0.0, 1.4, 0.0], 0.62, 0.48)], 0.08));
    trim.push(add(k.sphere([0.0, 1.75, 0.0], 0.5), 0.05));
    trim.push(add(hoop(k.p(0.0, 1.05, 0.0), UP, 0.55, cfg.pick(0.27, 0.4)), 0.05));
    trim.push(add(curve(&[k.p(-0.9, 0.3, 0.1), k.p(-0.75, 1.5, 0.0), c.on(-70.0, 1.2, 0.3).0], &[cfg.pick(0.3, 0.44)]), 0.05));

    o.push(add(Cone(t.p(0.0, 0.3, 8.0), l.p(0.0, 0.5, -1.2), 1.4, 1.2), 0.4));
    o.push(add(t.cone([-2.5, 0.1, 6.9], [2.5, 0.1, 6.9], 1.45, 1.45), 0.5));
    o.push(add(c, 0.25));
    o.extend(trim);
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let (a, b) = pole();
    let mut o = sleeve(cfg, -1.0, t.p(-3.0, 0.1, 6.8), mix(a, b, 0.47), a - b, cfg.r_haft(0.5), v(-1.0, 0.1, -0.6), ARM);
    // the left palm on the bridge of the nose, fingers toward the nostrils
    let q = muzzle_frame();
    let (c, f) = (q.p(-0.15, -2.3, 0.95), q.dir(0.75, -0.66, 0.0));
    let sh = t.p(3.0, 0.1, 6.8);
    let (e, w) = two_bone(sh, c - f * 1.15 + q.dir(0.0, 0.0, 1.0) * 0.25, ARM.0, ARM.1, v(0.1, 0.1, -1.0));
    o.extend(sleeve_on(cfg, [sh, e, w]));
    o.push(add(Cone(w, c - f * 0.3, 0.6, 0.55), 0.2));
    o.extend(hand(cfg, c, f, q.dir(0.0, 0.0, -1.0), 1.08, true, [(12.0, 1.0), (14.0, 1.0), (16.0, 1.0), (20.0, 1.0)], 0.0));
    o
}

/// Small smile, one thick plait down the back; the noose of the lasso pole pulls the point of the hat aside.
fn head(cfg: &Cfg) -> Vec<Op> {
    let (l, t) = (head_frame(), trunk());
    let mouth = [[-0.62, -1.9, -1.22], [-0.25, -2.1, -1.35], [0.25, -2.1, -1.35], [0.62, -1.9, -1.22]];
    let mut o = woman(cfg, &l, Eyes::Open(0.1, -0.12), [(0.5, 0.14), (0.5, 0.14)], &mouth);
    for s in SIDES {
        o.push(add(l.tube(&[[s * 0.15, -1.6, 1.6], [s * 1.1, -1.5, 1.25], [s * 1.72, -0.8, 0.2], [s * 1.6, 0.4, -1.2]], &[cfg.pick(0.42, 0.5)]), 0.12));
    }
    o.push(add(l.ell([0.0, 0.65, -0.1], [1.88, 1.75, 1.95]), 0.2));
    let back = [l.p(0.0, 2.1, -0.9), t.p(0.1, 2.5, 8.2), t.p(0.15, 2.85, 5.4), t.p(0.35, 3.05, 1.6)];
    o.extend(plait(cfg, &back, stand().dir(0.0, 1.0, 0.1), 0.95));

    // felt hat; its point leans to the pole
    let cone = [[0.0, 0.3, 1.0], [0.0, 0.4, 2.5], [-0.15, 0.5, 4.1], [-0.8, 0.55, 5.7], [-1.75, 0.6, 6.8]];
    o.push(add(l.tube(&cone, &[2.0, 1.85, 1.22, 0.8, 0.6]), 0.06));
    for (z, r, w) in [(1.15, 2.05, 0.52), (1.75, 2.28, 0.5)] {
        o.push(add(l.tube(&linspace(0.0, TAU, 33).map(|a| [r * a.sin(), 0.3 - r * 1.06 * a.cos(), z]).collect::<Vec<_>>(), &[w]), 0.2));
    }
    if !cfg.fdm {
        for a in round(8, 0.39) {
            // quilted seams
            let (s, c) = a.sin_cos();
            o.push(sub(l.tube(&[[1.92 * s, 0.38 - 1.92 * c, 2.3], [1.6 * s - 0.05, 0.45 - 1.6 * c, 3.2], [1.24 * s - 0.15, 0.5 - 1.24 * c, 4.1]], &[0.11]), 0.05));
        }
    }
    o.push(add(l.sphere([-1.95, 0.6, 7.0], 0.72), 0.06));
    o
}

/// Lasso pole; the noose runs from its tip round the hat and back.
fn lasso(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let (a, b) = pole();
    let r = cfg.r_haft(0.5);
    let q = cfg.pick(0.34, 0.48);
    let mut o = vec![add(Cone(a, b, r, r), 0.06), add(Sphere(b, r + 0.2), 0.05)];
    let d = (b - a).unit();
    // drawn tight under the point of the hat, creasing the felt
    let c = l.p(-0.62, 0.54, 5.3);
    let ax = l.dir(-0.5, 0.05, 1.0);
    o.push(add(hoop(c, ax, 0.92, q), 0.05));
    let side = (b - c).perp(ax).unit();
    let near = c + side * 0.98;
    o.push(add(Sphere(near, q + 0.2), 0.05));
    let low = mix(a, b, 0.76);
    o.push(add(curve(&[near, mix(near, b, 0.5) - UP * 0.25, b], &[q]), 0.05));
    o.push(add(curve(&[near, mix(near, low, 0.5) - UP * 0.35, low], &[q]), 0.05));
    // lashings
    for (p, n) in [(b - d * 0.4, 1), (low, 3)] {
        for i in 0..n {
            o.push(add(hoop(p + d * (0.55 * (i as f64 - 1.0)), d, r + 0.1, cfg.pick(0.28, 0.4)), 0.05));
        }
    }
    // leather round the grip
    for t in cfg.choose(vec![0.36, 0.38, 0.4, 0.54, 0.56, 0.58], vec![0.38, 0.56]) {
        o.push(add(hoop(mix(a, b, t), d, r, cfg.pick(0.2, 0.32)), 0.05));
    }
    o.push(add(Ellipsoid(a + UP * 0.35, v(1.0, 1.0, 0.5), M3::ID), 0.2));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = turf(cfg, DIAM, 1708, &[(9.6, 3.4), (-9.8, -2.6), (-2.2, 9.6), (8.0, -6.6)]);
    ops.extend(prints(cfg));
    ops.extend(post(cfg));
    ops.extend(foal(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(lasso(cfg));
    ops.extend(arms(cfg));
    let crown = head_frame().p(0.0, 0.3, 2.3)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
