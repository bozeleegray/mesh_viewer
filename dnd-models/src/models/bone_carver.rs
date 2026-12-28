//! Bone Carver (#1788), Medium NPC, 25 mm base: an old man sits on a whale vertebra and drills the eye of a whale no bigger
//! than a thumb. The bearing of the drill is between his teeth; a lemming has moved into the shavings.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, UP, V3};
use crate::kits::arctic::{boot_leg, circle, coat, fur, hand, hem_fur, hood, sleeve, sleeve_on};
use crate::kits::folk::*;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, rod, smax, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SNOW: f64 = 0.6;
/// Top of the vertebra and of the board on his knees.
const SEAT: f64 = 4.4;
const BOARD: f64 = 8.0;

// ---------------------------------------------------------------- frames

/// The scene, turned a little toward his left.
fn scene() -> Local {
    Local(at(0.0, 0.0, 0.0), rot(0.0, 0.0, 12.0), 1.0)
}
/// Trunk from the pelvis up, bent over the work.
fn trunk() -> Local {
    let g = scene();
    Local(g.p(0.0, 3.6, 6.1), g.r * rot(24.0, 0.0, 0.0), 1.0)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.4, 11.35), scene().r * rot(26.0, 0.0, 0.0), 1.0)
}
/// Axis of the drill: 0 between the teeth, 1 in the head of the carving.
fn drill(t: f64) -> V3 {
    mix(head_frame().p(0.0, -2.35, -1.45), scene().p(-0.75, -3.3, BOARD + 0.9), t)
}
/// Stick of the bow, from the hand to the far end.
const BOW: [[f64; 3]; 5] = [[-6.6, -3.7, 11.0], [-4.2, -4.7, 11.2], [-0.5, -5.5, 11.4], [2.8, -5.0, 11.5], [4.5, -3.7, 11.5]];

// ---------------------------------------------------------------- base

fn snow(cfg: &Cfg) -> Op {
    let (big, small) = (Noise2::new(3.0, 1788), Noise2::new(0.8, 1789));
    let fine = cfg.pick(0.07, 0.03);
    ground(base_dims(DIAM).2, 1.3, move |x, y| SNOW + 0.2 * big.at(x, y) + fine * small.at(x, y))
}

/// The vertebra he sits on: a drum with a waist, wings to both sides, the arch and the spine behind.
fn vertebra(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let l = Local(g.p(0.0, 4.0, 0.0), g.r, 1.0);
    let (pores, deep) = (Noise3::new(0.7, 1788), cfg.pick(0.1, 0.05));
    let drum = move |p: V3| {
        let q = l.local(p);
        let t = 2.0 * q[2] / SEAT - 1.0;
        smax(q[0].hypot(q[1]) - 2.85 - 0.6 * t * t * t.abs() - deep * pores.at(p), (q[2] - SEAT).max(-0.3 - q[2]), 0.35) * 0.8
    };
    let e = l.r.extent(v(3.8, 3.8, 0.0)) + UP * 2.6;
    let c = l.p(0.0, 0.0, 0.5 * SEAT);
    let mut o = vec![add(Func(drum, c - e, c + e), 0.1)];
    for s in [-1.0, 1.0] {
        o.push(add(union![0.5; l.cone([s * 2.4, 0.4, 2.6], [s * 4.6, 1.0, 2.3], 1.05, 0.8), l.ell_r([s * 5.0, 1.2, 2.2], [1.5, 1.35, 0.7], rot(0.0, s * 8.0, s * 15.0))], 0.5));
        o.push(add(l.tube(&[[s * 1.5, 2.6, 3.2], [s * 1.6, 3.9, 3.5], [s * 0.3, 5.0, 3.4]], &[0.85, 0.7, 0.8]), 0.3));
    }
    o.push(add(l.ell_r([0.0, 5.3, 2.7], [cfg.pick(0.55, 0.6), 1.5, 2.2], rot(-12.0, 0.0, 0.0)), 0.3));
    o
}

/// Jawbone of a whale set upright behind him, a line of animals scratched into it.
fn jawbone(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let line = [g.p(-6.6, 6.6, -0.3), g.p(-7.8, 6.9, 5.5), g.p(-7.5, 6.8, 11.5), g.p(-5.7, 6.3, 17.0), g.p(-3.9, 5.8, 20.0)];
    let mut o = vec![
        add(curve(&line, &[1.45, 1.15, 1.0, 0.85, cfg.pick(0.5, 0.6)]), 0.2),
        add(Ellipsoid(line[0] + UP * 0.9, v(2.0, 1.8, 0.9), g.r), 0.5), // snow heaped round its foot
    ];
    let q = spline(&line, 8);
    if !cfg.fdm {
        for (i, p) in q.iter().enumerate().skip(7).step_by(3).take(7) {
            let r = interp(i as f64 / (q.len() - 1) as f64, &[(0.0, 1.45), (0.25, 1.15), (0.5, 1.0), (0.75, 0.85), (1.0, 0.5)]);
            let c = *p + g.dir(0.0, -1.0, 0.0) * r;
            let x = g.dir(1.0, 0.0, 0.0);
            if i % 2 == 1 {
                o.push(sub(hoop(c, g.dir(0.0, -1.0, 0.0), 0.32, 0.1), 0.02));
                o.push(sub(Sphere(c, 0.13), 0.02));
            } else {
                o.push(sub(curve(&[c - x * 0.55 - UP * 0.2, c + UP * 0.2, c + x * 0.55 - UP * 0.2], &[0.1]), 0.02));
            }
        }
    }
    o
}

/// A small whale: belly at the origin, head toward -x, the flukes up.
fn whale(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.tube(&[[-1.5, 0.0, 0.62], [-0.5, 0.0, 0.72], [0.7, 0.0, 0.55], [1.7, 0.0, 0.7], [2.2, 0.0, 1.2]], &[0.62, 0.74, 0.52, 0.36, cfg.pick(0.3, 0.45)]), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([2.3, s * 0.45, 1.35], [cfg.pick(0.34, 0.45), 0.6, cfg.pick(0.27, 0.42)], rot(0.0, 0.0, -s * 22.0)), 0.06));
        o.push(add(l.ell_r([-0.4, s * 0.75, 0.32], [0.5, 0.36, 0.3], rot(0.0, 0.0, s * 25.0)), 0.06));
        if !cfg.fdm {
            o.push(sub(l.tube(&[[-2.1, s * 0.2, 0.5], [-1.5, s * 0.62, 0.45], [-0.95, s * 0.7, 0.62]], &[0.08]), 0.02));
        }
    }
    o
}

/// The finished ones on a slab of bone, in a row: bear, seal and whale.
fn row(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let l = Local(g.p(0.0, -9.0, SNOW), g.r, 1.0);
    let mut o = vec![add(l.cuboid([0.0, 0.0, 0.2], [4.5, 1.25, 0.5], 0.15), 0.08)];
    let b = Local(l.p(-3.1, 0.0, 0.65), g.r * rot(0.0, 0.0, 14.0), 1.0);
    o.push(add(union![0.35; b.ell([0.3, 0.0, 1.25], [1.0, 0.6, 0.62]), b.cone([-0.5, 0.0, 1.4], [-1.25, 0.0, 1.55], 0.48, 0.4), b.cone([-1.25, 0.0, 1.5], [-1.65, 0.0, 1.4], 0.35, 0.28)], 0.05));
    for (x, y) in [(-0.35, -0.32), (-0.35, 0.32), (0.9, -0.32), (0.9, 0.32)] {
        o.push(add(b.cone([x, y, 1.0], [x - 0.08, y, 0.0], 0.38, cfg.pick(0.34, 0.45)), 0.08));
    }
    let q = Local(l.p(-0.1, 0.0, 0.65), g.r * rot(0.0, 0.0, -10.0), 1.0);
    o.push(add(q.tube(&[[-0.75, 0.0, 1.35], [-0.65, 0.0, 0.85], [0.0, 0.0, 0.5], [0.9, 0.0, 0.4], [1.35, 0.0, 0.5]], &[0.42, 0.5, 0.6, 0.42, cfg.pick(0.32, 0.45)]), 0.05));
    o.push(add(q.cone([-0.75, 0.0, 1.35], [-1.15, 0.0, 1.35], 0.32, 0.25), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(q.ell([-0.35, s * 0.55, 0.2], [0.35, 0.45, 0.28]), 0.06));
        o.push(add(q.ell_r([1.45, s * 0.25, 0.45], [0.45, 0.26, 0.28], rot(0.0, 0.0, s * 25.0)), 0.06));
    }
    o.extend(whale(cfg, &Local(l.p(3.0, 0.0, 0.6), g.r * rot(0.0, 0.0, 10.0), 0.72)));
    o
}

/// Leather roll with three files, the shavings and the lemming in them.
fn litter(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let l = Local(g.p(7.5, -3.4, SNOW + 0.2), g.r * rot(0.0, 0.0, 28.0), 1.0);
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 0.0], [1.75, 2.1, 0.32], 0.15), 0.08),
        add(l.cone([-1.7, 2.0, 0.35], [1.7, 2.0, 0.35], 0.5, 0.5), 0.1), // the part still rolled up
    ];
    let r = cfg.pick(0.32, 0.46);
    for (x, y) in [(-1.1, -0.1), (0.0, 0.25), (1.1, -0.2)] {
        o.push(add(l.cuboid([x, y - 0.7, 0.5], [r, 1.3, r], 0.08), 0.04));
        o.push(add(l.cone([x, y + 0.4, 0.55], [x, y + 1.3, 0.55], 0.36, 0.48), 0.05));
        if !cfg.fdm {
            for k in 0..5 {
                let y = y - 1.8 + 0.42 * k as f64;
                o.push(sub(l.cone([x - 0.4, y, 0.84], [x + 0.4, y + 0.2, 0.84], 0.07, 0.07), 0.01));
            }
        }
    }
    // curls of bone, thick round the lemming
    let mut rng = Rng::new(1788);
    let mut spots = vec![(-3.9, -5.6), (-0.4, -5.0), (0.6, -6.6), (4.8, -5.9), (-5.2, -7.0)];
    for a in linspace(-0.4, 5.4, cfg.choose(11, 7)) {
        spots.push((-7.6 + 1.35 * a.cos(), -2.4 + 1.25 * a.sin()));
    }
    for (x, y) in spots {
        let c = g.p(x, y, SNOW + 0.35);
        let a = rng.uniform(0.0, 6.28);
        let (u, w) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        let k = rng.uniform(0.42, 0.62);
        let p: Vec<V3> = linspace(-1.6, 3.4, 9).enumerate().map(|(i, t)| c + (u * t.cos() + UP * t.sin()) * k + w * (0.09 * i as f64 - 0.3)).collect();
        o.push(add(curve(&p, &[cfg.pick(0.28, 0.42)]), 0.05));
    }
    o.extend(mouse(cfg, &Local(g.p(-7.6, -2.4, SNOW), g.r * rot(0.0, 0.0, 38.0), 1.0), &[[0.1, 0.8, 0.35], [0.3, 1.2, 0.3], [0.5, 1.35, 0.35]]));
    o
}

// ---------------------------------------------------------------- the work

fn work(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let mut o = vec![add(g.cuboid([0.0, -2.4, BOARD - 0.6], [3.7, 2.0, 0.6], 0.15), 0.08)];
    if !cfg.fdm {
        for (x, y) in [(-2.4, 0.1), (-1.0, -0.1), (2.9, 0.05)] {
            o.push(sub(g.tube(&[[x, -4.3, BOARD], [x + y, -2.6, BOARD + 0.02], [x, -0.9, BOARD]], &[0.08]), 0.02));
        }
    }
    o.extend(whale(cfg, &Local(g.p(0.3, -3.3, BOARD - 0.08), g.r, 1.0)));
    // drill, its bearing between the teeth
    let r = cfg.r_haft(0.45);
    let d = (drill(1.0) - drill(0.0)).unit();
    let h = head_frame();
    o.push(add(h.cuboid([0.0, -2.2, -1.28], [0.95, 0.62, 0.42], 0.2), 0.05));
    o.push(add(rod(drill(0.0), drill(0.86), r), 0.05));
    o.push(add(Cone(drill(0.82), drill(1.0), r, cfg.pick(0.26, 0.45)), 0.04));
    // bow and its string, turned round the drill
    o.push(add(g.tube(&BOW, &[cfg.pick(0.45, 0.55)]), 0.05));
    let s = cfg.pick(0.28, 0.42);
    let m = drill(0.52) + g.dir(0.0, -1.0, 0.0) * r;
    for (a, b) in [(g.p(BOW[4][0], BOW[4][1], BOW[4][2]), m), (m - UP * 0.35, g.p(-4.3, -4.65, 11.2))] {
        o.push(add(rod(a, b, s), 0.04));
    }
    for t in cfg.choose(vec![0.45, 0.53, 0.61], vec![0.49, 0.6]) {
        o.push(add(hoop(drill(t), d + g.dir(0.12, 0.0, 0.0), r + 0.1, s), 0.04));
    }
    for q in [BOW[4], [-4.3, -4.65, 11.2]] {
        o.push(add(g.sphere(q, 0.62), 0.06)); // knots
    }
    o
}

// ---------------------------------------------------------------- the man

fn body(cfg: &Cfg) -> Vec<Op> {
    let (g, t, l) = (scene(), trunk(), head_frame());
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let f = g.dir(0.22 * s, -1.0, 0.0);
        o.extend(boot_leg(cfg, g.p(1.4 * s, 3.3, 6.0), g.p(2.6 * s, -2.6, SNOW + 1.05), f, g.dir(0.1 * s, -1.0, 1.2), 41 + u64::from(s > 0.0)));
    }
    // seat and lap of the coat
    o.push(add(Ellipsoid(g.p(0.0, 1.2, 6.2), v(3.1, 2.4, 1.15), g.r * rot(-4.0, 0.0, 0.0)), 0.4));
    let c = coat(t, -1.5, 0.75, 0.05);
    let mut trim = hem_fur(cfg, &c, 43);
    trim.push(add(c.band(0.0, 360.0, 1.3, 0.1, cfg.pick(0.42, 0.52)), 0.12));
    if !cfg.fdm {
        // stitched band over the shoulders, seen from behind
        let z: Vec<(f64, f64)> = linspace(100.0, 260.0, 25).enumerate().map(|(i, a)| (a, if i % 2 == 0 { 4.6 } else { 5.2 })).collect();
        trim.push(sub(curve(&c.line(&z, 0.02), &[0.11]), 0.04));
        for z in [4.25, 5.55] {
            trim.push(sub(c.band(95.0, 265.0, z, 0.02, 0.1), 0.04));
        }
    }
    // knife in its sheath on the belt behind
    let (a, b) = (c.on(142.0, 1.9, 0.45).0, c.on(150.0, -1.2, 0.7).0);
    trim.push(add(Cone(a, b, 0.62, cfg.pick(0.4, 0.5)), 0.05));
    trim.push(add(Cone(a, a + (a - b).unit() * 1.7, 0.42, 0.52), 0.05));
    let (p, x) = circle(t.p(0.0, 0.15, 8.4), t.r, 1.95, 1.85);
    trim.extend(fur(cfg, &p, &x, 0.6, 0.8, UP * -0.5, 44));
    o.push(add(Cone(t.p(0.0, 0.3, 8.0), l.p(0.0, 0.4, -1.3), 1.45, 1.35), 0.4));
    o.push(add(t.cone([-2.5, 0.1, 7.0], [2.5, 0.1, 7.0], 1.45, 1.45), 0.5));
    o.push(add(c, 0.25));
    o.extend(trim);
    // right hand on the bow
    let q = |i: usize| g.p(BOW[i][0], BOW[i][1], BOW[i][2]);
    let axis = q(0) - q(1);
    o.extend(sleeve(cfg, -1.0, t.p(-3.0, 0.1, 6.9), mix(q(0), q(1), 0.45), axis, cfg.pick(0.45, 0.55), g.dir(-0.9, 0.3, -0.5), false, 45));
    // left hand over the tail of the carving; the ring finger and the little finger are stumps
    let (f, palm) = (g.dir(-0.85, -0.42, -0.25), UP * -1.0);
    let h = g.p(2.55, -2.35, BOARD + 1.2);
    let sh = t.p(3.0, 0.1, 6.9);
    let (e, w) = two_bone(sh, h - f * 1.3, 4.5, 4.2, g.dir(0.8, 0.5, -0.9));
    o.extend(sleeve_on(cfg, [sh, e, w], (0.72, 0.6), 46));
    o.push(add(Cone(w, h - f * 0.3, 0.6, 0.55), 0.2));
    o.extend(hand(cfg, h, f, palm, 1.08, true, [(24.0, 1.05), (22.0, 1.1), (6.0, 0.36), (6.0, 0.32)], 0.1));
    o
}

/// Squinting along the drill; the teeth clenched on its bearing, a thin forked beard.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Grit, (-0.02, -0.12), (0.62, 0.5), 0.8);
    let thin = |r: f64, f: f64| cfg.pick(r, f);
    for s in [-1.0, 1.0] {
        // lids: his right eye nearly shut, the left a slit
        let low = if s < 0.0 { 0.12 } else { 0.0 };
        o.push(add(l.ell([s * 0.74, -1.84, 0.36 - low], [0.56, 0.34, 0.26]), 0.05));
        o.push(add(l.ell([s * 0.74, -1.84, -0.24 + 0.5 * low], [0.52, 0.32, 0.2]), 0.05));
        // bushy brow, mustache, beard
        o.push(add(l.tube(&[[s * 0.2, -2.12, 0.62], [s * 0.85, -2.15, 0.78], [s * 1.5, -1.62, 0.45]], &[thin(0.26, 0.36), thin(0.32, 0.4), thin(0.2, 0.32)]), 0.07));
        o.push(add(l.tube(&[[s * 0.25, -2.35, -0.85], [s * 1.0, -2.1, -1.05], [s * 1.4, -1.75, -1.7], [s * 1.5, -1.75, -2.6]], &[thin(0.28, 0.4), thin(0.34, 0.42), thin(0.3, 0.42), thin(0.25, 0.4)]), 0.06));
        o.extend(lock(cfg, &l, &[[s * 0.35, -1.6, -1.95], [s * 0.55, -1.75, -2.8], [s * 0.75, -1.6, -3.8]], [1.0, 0.0, 0.0], 0.36, 3, (0.34, 0.27), 0.08));
        if !cfg.fdm {
            // crow's feet, and the crease beside the nose
            for (z, dz) in [(0.26, 0.2), (0.08, 0.02), (-0.1, -0.16)] {
                o.push(sub(l.tube(&[[s * 1.28, -1.72, z], [s * 1.62, -1.35, z + dz]], &[0.08]), 0.03));
            }
            o.push(sub(l.tube(&[[s * 0.6, -2.05, -0.5], [s * 0.98, -1.95, -0.9]], &[0.09]), 0.03));
        }
    }
    o.extend(hood(cfg, &l, 47));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![snow(cfg)];
    ops.extend(vertebra(cfg));
    ops.extend(jawbone(cfg));
    ops.extend(row(cfg));
    ops.extend(litter(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(work(cfg));
    let crown = head_frame().p(0.0, 1.0, 3.1)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
