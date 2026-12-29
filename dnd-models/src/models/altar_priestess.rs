//! Altar Priestess (#1823), human, Medium NPC, 25 mm base: she catches the first ray of the day in a polished disk over her
//! head and is blinded by it. The iguana on the altar step has been waiting for that patch of warmth.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::{woman, Eyes};
use crate::kits::folk::*;
use crate::kits::temple_folk::*;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// The altar step: middle along y, half width, half depth, top above the base top.
const STEP: [f64; 4] = [0.9, 7.2, 5.4, 1.9];
/// Radius of the disk.
const DISK: f64 = 2.7;

// ---------------------------------------------------------------- frames

/// As she stands: -Y ahead of her, x > 0 her left; z counts from the soles.
fn stand() -> Local {
    Local(at(0.0, 2.0, STEP[3]), rot(0.0, 0.0, -14.0), 1.0)
}
/// Trunk, bent back under the disk.
fn trunk() -> Local {
    let b = stand();
    let m = b.r * rot(-4.0, 0.0, 0.0);
    Local(b.p(0.0, 0.0, 6.0) - m * v(0.0, 0.0, 6.0), m, 1.0)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.45, 19.3), stand().r * rot(-14.0, 5.0, 6.0), 0.93)
}
fn shoulder(s: f64) -> V3 {
    trunk().p(2.1 * s, 0.0, 15.2)
}
/// The disk: it looks along -y of the frame, up at the sun.
fn disk_frame() -> Local {
    let b = stand();
    Local(b.p(0.0, -1.7, 24.3), b.r * rot(-26.0, 0.0, 0.0), 1.0)
}
/// Where a hand holds the rim, the way the rim runs there, and the way out from the middle.
fn rim(s: f64) -> (V3, V3, V3) {
    let l = disk_frame();
    let (x, z) = (s * 124f64).to_radians().sin_cos();
    (l.p(DISK * x, 0.0, DISK * z), l.dir(z, 0.0, -x), l.dir(x, 0.0, z))
}

// ---------------------------------------------------------------- altar

/// Flower of the marigold: a cushion of petals in two rings round c, open toward n.
fn marigold(cfg: &Cfg, c: V3, n: V3, r: f64) -> Vec<Op> {
    let m = crate::geom::basis(n, if n[2].abs() > 0.8 { v(0.0, 1.0, 0.0) } else { UP });
    let mut o = vec![add(Ellipsoid(c, v(0.8, 0.8, 0.6) * r, m), 0.05)];
    let rings = cfg.choose(vec![(8, 0.78, 0.0, 0.3), (6, 0.42, 0.42, 0.27)], vec![(6, 0.72, 0.0, 0.42)]);
    for (k, rr, h, t) in rings {
        for i in 0..k {
            let (s, q) = (TAU * (i as f64 + 2.0 * h) / k as f64).sin_cos();
            o.push(add(Sphere(c + m * v(rr * s, rr * q, h) * r, t * r), 0.03));
        }
    }
    o.push(add(Sphere(c + m.0[2] * (0.55 * r), 0.24 * r), 0.03));
    o
}

/// The step with a molding, rays on its top and the rising sun on its front.
fn step(cfg: &Cfg) -> Vec<Op> {
    let [y, w, d, h] = STEP;
    let mut o = vec![
        add(Cuboid(at(0.0, y, 0.5 * h - 0.4), v(w - 0.3, d - 0.3, 0.5 * h + 0.35), 0.12, M3::ID), 0.05),
        add(Cuboid(at(0.0, y, h - 0.35), v(w, d, 0.35), 0.15, M3::ID), 0.04),
        add(Cuboid(at(0.0, y, 0.2), v(w, d, 0.5), 0.15, M3::ID), 0.04),
    ];
    let line = cfg.pick(0.15, 0.24);
    let c = at(0.0, 2.0, h);
    o.push(sub(hoop(c, UP, 3.5, line), 0.04));
    for i in 0..cfg.choose(20, 14) {
        // the rays run to the edge of the step
        let (s, k) = (TAU * (i as f64 + 0.5) / cfg.pick(20.0, 14.0)).sin_cos();
        let far = |half: f64, u: f64, u0: f64| if u.abs() < 1e-6 { 99.0 } else { (half * u.signum() - u0) / u };
        let end = far(w - 0.7, s, 0.0).min(far(d - 0.7, k, 2.0 - y));
        let e = v(s, k, 0.0);
        o.push(sub(rod(c + e * 3.9, c + e * end, line), 0.04));
    }
    // front: half a sun with a face, a sign on either side
    let f = Local(at(0.0, y - d + 0.3, 0.35), M3::ID, 1.0);
    o.push(add(f.ell([0.0, 0.0, 0.1], [1.15, 0.42, 1.05]), 0.05));
    for a in linspace(-75.0, 75.0, cfg.choose(7, 5)) {
        let (s, c) = a.to_radians().sin_cos();
        o.push(add(f.cone([1.3 * s, 0.0, 0.1 + 1.15 * c], [2.3 * s, 0.0, 0.1 + 1.25 * c], cfg.pick(0.27, 0.4), cfg.pick(0.2, 0.36)), 0.04));
    }
    for s in [-1.0, 1.0] {
        o.push(sub(f.sphere([s * 0.4, -0.42, 0.5], cfg.pick(0.17, 0.25)), 0.03));
        o.extend(sign(cfg, &Local(at(s * 4.2, y - d + 0.3, 0.98), M3::ID, 0.5), Sign::Spiral));
        o.extend(sign(cfg, &Local(at(s * 5.9, y - d + 0.3, 0.98), M3::ID, 0.5), Sign::Star));
    }
    o
}

/// Burner with coals; its smoke leans away from her.
fn burner(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-5.0, -1.9, STEP[3] - 0.1), M3::ID, 1.0);
    let mut o = tripod_bowl(cfg, &l);
    for (x, y) in [(0.55, 0.3), (-0.5, 0.35), (0.05, -0.6)] {
        o.push(add(l.sphere([x, y, 1.95], 0.5), 0.05));
    }
    let p = [l.p(0.0, 0.0, 1.8), l.p(-0.5, 0.1, 3.8), l.p(0.35, -0.2, 5.8), l.p(-0.55, 0.0, 7.6), l.p(-1.3, 0.35, 9.2), l.p(-0.8, 0.6, 10.3)];
    o.extend(smoke(cfg, &p, &[0.62, 0.66, 0.7, 0.66, 0.6, cfg.pick(0.42, 0.52)]));
    o
}

/// The iguana, flat on its belly, chin up, eyes shut.
fn iguana(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(4.5, -2.1, STEP[3]), rot(0.0, 0.0, 38.0), 1.0);
    let spine = [[0.0, -1.3, 1.0], [0.05, -0.5, 0.7], [0.1, 0.6, 0.65], [0.0, 1.7, 0.55], [-0.3, 2.7, 0.42], [-1.1, 3.6, 0.4], [-2.0, 3.8, 0.4]];
    let mut o = vec![
        add(l.tube(&spine, &[0.5, 0.75, 0.88, 0.62, 0.48, 0.45, cfg.pick(0.36, 0.48)]), 0.08),
        add(l.ell([0.1, 0.4, 0.5], [1.05, 1.25, 0.52]), 0.2),
        add(l.ell_r([0.0, -1.85, 1.4], [0.55, 0.85, 0.48], rot(-24.0, 0.0, 0.0)), 0.12),
        // the skin under the throat
        add(l.ell([0.0, -1.55, 0.75], [cfg.pick(0.3, 0.42), 0.5, 0.5]), 0.12),
    ];
    for s in [-1.0, 1.0] {
        for (y, dy) in [(-0.5, -0.65), (1.15, 0.7)] {
            let foot = l.p(s * 1.75, y + dy, 0.22);
            o.push(add(l.tube(&[[s * 0.6, y, 0.6], [s * 1.3, y + 0.15 * dy, 0.75], [s * 1.75, y + dy, 0.28]], &[0.44, 0.38, cfg.pick(0.34, 0.45)]), 0.08));
            if !cfg.fdm {
                for a in [-0.5, 0.0, 0.5f64] {
                    o.push(add(rod(foot, foot + l.r * v(s * a.cos() * 0.6, -0.35 + a.sin() * 0.6, -0.05), 0.2), 0.04));
                }
            }
        }
        if !cfg.fdm {
            // eyelid, the line of the mouth: it smiles
            o.push(sub(l.tube(&[[s * 0.42, -2.2, 1.72], [s * 0.52, -1.95, 1.62], [s * 0.5, -1.7, 1.66]], &[0.1]), 0.03));
            o.push(sub(l.tube(&[[s * 0.25, -2.62, 1.6], [s * 0.5, -2.1, 1.32], [s * 0.5, -1.6, 1.3]], &[0.08]), 0.03));
        }
    }
    // comb along the back
    for t in linspace(0.0, 1.0, cfg.choose(9, 5)) {
        let y = -1.2 + 3.0 * t;
        let z = 1.5 - 0.45 * t - 0.12 * (1.0 - 2.0 * t).abs();
        o.push(add(l.cone([0.05, y, z - 0.25], [0.05, y + 0.18, z + 0.32], cfg.pick(0.27, 0.42), cfg.pick(0.15, 0.36)), 0.05));
    }
    o
}

fn flowers(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let top = STEP[3] + 0.3;
    for (x, y, z, r, tx, ty) in [
        (-2.7, -3.4, top, 1.0, 0.1, -0.35),
        (-0.9, -3.7, top, 0.85, 0.0, -0.4),
        (1.2, -3.5, top, 1.05, 0.15, -0.3),
        (5.9, 3.9, top, 1.05, 0.3, 0.0),
        (5.7, 5.3, top, 0.85, 0.2, 0.2),
        (-6.0, 3.0, top, 1.0, -0.3, 0.0),
        (-5.6, 4.9, top, 0.9, -0.2, 0.2),
        (-3.3, -7.0, PAVE + 0.35, 1.1, -0.1, -0.35),
        (2.9, -7.4, PAVE + 0.35, 1.0, 0.2, -0.3),
        (4.8, -6.5, PAVE + 0.35, 0.85, 0.2, -0.2),
    ] {
        o.extend(marigold(cfg, at(x, y, z), v(tx, ty, 1.0).unit(), r));
    }
    o
}

// ---------------------------------------------------------------- the priestess

type Cloth = Gown<fn(f64, f64) -> f64>;

fn robe() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.2 * ((9.5 - z) / 7.0).clamp(0.0, 1.0) * (8.0 * a + 0.5 * (3.0 * a).sin()).cos()
    }
    let rows = vec![
        [0.35, 3.1, 2.8, 0.0, 0.15],
        [4.0, 2.65, 2.35, 0.0, 0.1],
        [8.6, 2.3, 1.9, 0.0, 0.0],
        [11.2, 1.75, 1.5, 0.0, 0.0],
        [13.2, 2.05, 1.8, 0.0, -0.15],
        [15.0, 2.15, 1.5, 0.0, 0.05],
        [16.2, 1.6, 1.2, 0.0, 0.15],
        [17.0, 1.0, 1.0, 0.0, 0.1],
    ];
    Gown { rows, folds, frame: trunk() }
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (stand(), trunk(), head_frame());
    let g = robe();
    let bead = |r: f64| cfg.pick(r, r.max(0.42));
    let mut late = Vec::new();
    // border of the hem: a stepped line between two cords
    for z in cfg.choose(vec![0.75, 2.45], vec![0.8]) {
        late.push(add(g.band(-180.0, 180.0, z, 0.0, cfg.pick(0.28, 0.42)), 0.05));
    }
    let n = cfg.choose(26, 16);
    let zigzag: Vec<V3> = (0..=n).map(|i| g.on(360.0 * i as f64 / n as f64, if i % 2 == 0 { 1.2 } else { cfg.pick(2.0, 2.4) }, 0.0).0).collect();
    for q in zigzag.windows(2) {
        late.push(add(rod(q[0], q[1], cfg.pick(0.22, 0.4)), 0.04));
    }
    // strings of beads from the sash to the border, in front longer
    for (a, z0) in cfg.choose(
        vec![(-62.0, 5.6), (-40.0, 4.6), (-20.0, 3.8), (0.0, 3.2), (20.0, 3.8), (40.0, 4.6), (62.0, 5.6)],
        vec![(-50.0, 5.4), (-25.0, 4.4), (0.0, 3.8), (25.0, 4.4), (50.0, 5.4)],
    ) {
        let step = cfg.pick(0.62, 0.95);
        let k = ((9.6 - z0) / step) as usize;
        for i in 0..=k {
            late.push(add(Sphere(g.on(a, 9.6 - step * i as f64, 0.1).0, bead(0.3)), 0.05));
        }
        late.push(add(Ellipsoid(g.on(a, z0 - 0.45, 0.1).0, v(0.42, 0.42, 0.6), t.r), 0.05));
    }
    // sash
    for z in cfg.choose(vec![10.1, 10.75], vec![10.4]) {
        late.push(add(g.band(-180.0, 180.0, z, 0.08, cfg.pick(0.42, 0.55)), 0.06));
    }
    // collar of three rows of beads
    for (z, r, n) in cfg.choose(vec![(16.35, 0.3, 18), (15.75, 0.33, 24), (15.0, 0.38, 26)], vec![(16.2, 0.42, 10), (15.2, 0.48, 14)]) {
        for i in 0..n {
            let a = 360.0 * i as f64 / n as f64;
            late.push(add(Sphere(g.on(a, z - 0.6 * a.to_radians().cos().max(0.0), 0.12).0, r), 0.05));
        }
    }
    // garland of marigolds, hanging low
    for (a, z) in [(-34.0, 13.5), (-19.0, 12.5), (0.0, 12.0), (19.0, 12.5), (34.0, 13.5)] {
        let (q, n) = g.on(a, z, 0.2);
        late.extend(marigold(cfg, q, n, cfg.pick(0.72, 0.8)));
    }
    // the plait down her back
    let line = [l.p(0.0, 2.0, -0.2), t.p(0.0, 2.1, 16.6), g.on(180.0, 14.6, 0.35).0, g.on(180.0, 12.4, 0.35).0, g.on(180.0, 10.3, 0.6).0, g.on(180.0, 8.2, 0.3).0, g.on(180.0, 6.4, 0.25).0];
    late.push(add(curve(&line[..6], &[0.6]), 0.1));
    late.extend(plait(cfg, &line, t.dir(0.0, 1.0, 0.0), 1.05));
    // pouch for the incense, on a strap from the right shoulder to the left hip
    let strap = [g.on(-150.0, 15.6, 0.1).0, g.on(-100.0, 16.1, 0.1).0, g.on(-52.0, 14.6, 0.12).0, g.on(-8.0, 13.3, 0.1).0, g.on(42.0, 11.7, 0.12).0, g.on(78.0, 9.6, 0.25).0];
    late.push(add(curve(&strap, &[cfg.pick(0.3, 0.42)]), 0.06));
    let p = Local(g.on(80.0, 8.3, 0.55).0, t.r * rot(0.0, 0.0, 78.0), 1.0);
    late.push(add(union![0.3; p.ell([0.0, 0.0, -0.2], [1.05, 0.72, 1.15]), p.ell([0.0, 0.0, 0.75], [0.62, 0.5, 0.55])], 0.08));
    late.push(add(hoop(p.p(0.0, 0.0, 0.85), p.r.0[2], 0.55, cfg.pick(0.27, 0.4)), 0.05));
    late.extend(sign(cfg, &Local(p.p(0.0, -0.7, -0.3), p.r, 0.55), Sign::Star));
    for x in cfg.choose(vec![-0.55, 0.0, 0.55], vec![-0.4, 0.4]) {
        late.push(add(p.cone([x, -0.1, -1.1], [1.15 * x, -0.1, -1.95], cfg.pick(0.27, 0.42), cfg.pick(0.32, 0.46)), 0.05));
    }
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        o.extend(sandal(cfg, b.p(1.2 * s, -1.5, 1.15), b.dir(0.2 * s, -1.0, 0.0), UP, s, 0.95));
        o.push(add(Cone(b.p(1.2 * s, -1.5, 1.1), b.p(1.0 * s, -0.3, 4.0), 0.58, 0.95), 0.15));
    }
    o.push(add(g, 0.1));
    o.push(add(Cone(t.p(0.0, 0.1, 16.2), l.p(0.0, 0.4, -1.2), 0.98, 0.9), 0.25));
    o.extend(late);
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let sh = shoulder(s);
        let (c, axis, away) = rim(s);
        let rh = 0.45;
        // the wrist comes from below, a little behind the disk
        let out = (away + UP * -0.8 + b.dir(0.0, 1.0, 0.0) * 0.25).perp(axis).unit();
        let (e, w) = two_bone(sh, c + out * (rh + 0.9), 4.1, 4.0, b.dir(s, 0.25, 0.0));
        // a short sleeve, slipped back to the shoulder
        let d = (e - sh).unit();
        let cut = sh + d * 1.7;
        o.push(add(union![0.5; Sphere(sh - UP * 0.15, 1.35), Cone(sh, cut, 1.35, 1.5)], 0.35));
        o.push(add(hoop(cut, d, 1.32, cfg.pick(0.36, 0.46)), 0.06));
        o.extend(bare_arm(cfg, [sh, e, w], 0.98, 0.55));
        o.push(add(Cone(w, c + out * (rh + 0.4), 0.56, 0.54), 0.15));
        o.extend(grip(cfg, c, axis, out, rh, 0.93, -s));
    }
    o
}

/// The disk: a rolled rim with rays, a mirror face with the glint of the sun on it.
fn disk(cfg: &Cfg) -> Vec<Op> {
    let l = disk_frame();
    let mut o = vec![
        add(l.disc([0.0, 0.38, 0.0], [0.0, -0.3, 0.0], DISK, DISK, 0.12), 0.04),
        add(hoop(l.c, l.r.0[1], DISK, 0.45), 0.05),
        sub(hoop(l.p(0.0, -0.3, 0.0), l.r.0[1], DISK - 0.75, cfg.pick(0.13, 0.2)), 0.04),
        // on the back a boss and a ring
        add(l.ell([0.0, 0.4, 0.0], [0.95, 0.45, 0.95]), 0.08),
        add(hoop(l.p(0.0, 0.38, 0.0), l.r.0[1], 1.6, cfg.pick(0.25, 0.36)), 0.05),
    ];
    for i in 0..24 {
        // rays, but not where the hands are
        let a = 15.0 * i as f64;
        let from_top = if a > 180.0 { 360.0 - a } else { a };
        if (100.0..150.0).contains(&from_top) || (cfg.fdm && i % 2 == 1) {
            continue;
        }
        let (s, c) = a.to_radians().sin_cos();
        let far = DISK + if i % 2 == 0 { 1.45 } else { 1.0 };
        o.push(add(l.cone([DISK * s, 0.0, DISK * c], [far * s, 0.0, far * c], 0.42, cfg.pick(0.2, 0.42)), 0.05));
    }
    // glint: a star with four long points
    for (x, z, r) in [(0.0, 1.35, 0.17), (1.35, 0.0, 0.17), (0.0, -1.35, 0.17), (-1.35, 0.0, 0.17)] {
        o.push(add(l.cone([0.35, -0.3, 0.35], [0.35 + x, -0.3, 0.35 + z], 0.34, cfg.pick(r, 0.28)), 0.05));
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    // she laughs, blinded
    let mouth = [[-0.52, -1.95, -1.16], [-0.2, -2.12, -1.36], [0.2, -2.12, -1.36], [0.52, -1.95, -1.16]];
    let mut o = woman(cfg, &l, Eyes::Squeezed, [(0.42, 0.14), (0.42, 0.14)], &mouth);
    // hair, parted, back to the plait
    o.push(add(l.ell([0.0, 0.75, 0.1], [1.95, 1.75, 2.1]), 0.15));
    for s in [-1.0, 1.0] {
        let wave = [[0.0, -1.5, 1.72], [s * 0.85, -1.62, 1.35], [s * 1.5, -1.2, 0.55], [s * 1.75, -0.5, -0.4], [s * 1.5, 0.8, -1.2], [s * 0.4, 1.9, -0.6]];
        o.push(add(l.tube(&wave, &[cfg.pick(0.36, 0.46), 0.46, 0.5, 0.48]), 0.15));
        if !cfg.fdm {
            for x in [0.35, 0.8, 1.25] {
                o.push(sub(l.tube(&[[s * x, -0.9, 2.0 - 0.3 * x], [s * 1.25 * x, 0.6, 2.05 - 0.45 * x * x], [s * 0.9 * x, 2.1, 0.7]], &[0.1]), 0.05));
            }
        }
    }
    o.extend(ear_spools(cfg, &l, 1.98));
    // crown: a band with studs, the sun behind it
    let band: Vec<[f64; 3]> = linspace(-180.0, 180.0, 25).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [2.02 * s, 0.35 - 2.12 * c, 1.35] }).collect();
    o.push(add(l.tube(&band, &[cfg.pick(0.4, 0.48)]), 0.06));
    for a in linspace(-60.0, 60.0, cfg.choose(7, 5)) {
        let (s, c) = a.to_radians().sin_cos();
        o.push(add(l.sphere([2.3 * s, 0.35 - 2.42 * c, 1.4], cfg.pick(0.3, 0.42)), 0.05));
    }
    o.push(add(l.disc([0.0, 1.45, 1.7], [0.0, 0.75, 1.7], 2.2, 2.2, 0.12), 0.08));
    o.push(add(hoop(l.p(0.0, 0.75, 1.7), l.r.0[1], 1.95 * l.s, cfg.pick(0.27, 0.4)), 0.05));
    for a in linspace(-90.0, 90.0, cfg.choose(11, 7)) {
        let (s, c) = a.to_radians().sin_cos();
        o.push(add(l.cone([2.1 * s, 1.1, 1.7 + 2.1 * c], [3.15 * s, 1.15, 1.7 + 3.15 * c], 0.42, cfg.pick(0.22, 0.44)), 0.05));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![paved(cfg, DIAM, 4.3, 1823)];
    ops.extend(step(cfg));
    ops.extend(burner(cfg));
    ops.extend(iguana(cfg));
    ops.extend(flowers(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(disk(cfg));
    ops.extend(arms(cfg));
    let crown = disk_frame().p(0.0, 0.0, DISK + 1.45)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
