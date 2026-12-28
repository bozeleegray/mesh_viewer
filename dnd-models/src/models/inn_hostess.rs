//! Inn Hostess (#1813), Medium NPC, 25 mm base: she bows a guest in out of the rain and holds the umbrella over what looks like
//! nobody. The guest is a frog with its bundle on a stick; its slippers are ready on the step.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::kimono::{arm, blossom, collar, drum, obi, pin, sandal, sleeve, umbrella, updo};
use crate::kits::person::open_hand;
use crate::kits::rustic::Hold;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// Top of the entry step over the base top, and how far ahead of her its edge lies.
const STEP: f64 = 1.5;
const EDGE: f64 = 4.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
const LANTERN: V3 = v(-4.4, -8.3, H);

/// Scale of her frames: upright she would be about 20 mm tall.
const TALL: f64 = 0.92;
/// As she stands: -y toward the guest, x > 0 her left.
fn stand() -> Local {
    Local(at(-3.6, 3.8, STEP), rot(0.0, 0.0, 35.0), TALL)
}
/// Trunk, z from the soles, bent at the hips.
fn trunk() -> Local {
    let b = stand();
    let m = b.r * rot(33.0, 0.0, 0.0);
    Local(b.p(0.0, 0.5, 8.9) - m * v(0.0, 0.0, 8.9 * TALL), m, TALL)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.6, 19.1), stand().r * rot(35.0, -3.0, 5.0), 0.92)
}
/// Her left fist on the shaft, and the way the shaft points.
fn fist() -> (V3, V3) {
    let b = stand();
    (b.p(5.0, -9.6, 12.8), b.dir(-0.12, -0.4, 0.92))
}
fn guest() -> Local {
    Local(at(5.9, -4.9, 0.15), rot(0.0, 0.0, -132.0), 1.05)
}

// ---------------------------------------------------------------- the way in

/// Wet flagstones with the rings of the drops.
fn yard(cfg: &Cfg) -> Op {
    let stones = heightfield(Style::Flagstone, 1813);
    let wave = cfg.pick(0.13, 0.17);
    let drops = [(1.6, -7.8, 2.0), (8.6, -0.8, 1.7), (-8.2, -5.6, 1.5), (4.9, -9.9, 1.4)];
    ground(base_dims(DIAM).2, 1.2, move |x, y| {
        let mut h = stones(x, y);
        for (a, b, r) in drops {
            let d = (x - a).hypot(y - b);
            if d < r {
                // still water in the joints, one ring in the other
                let k = ((r - d) / 0.4).clamp(0.0, 1.0);
                h = h * (1.0 - k) + k * (0.3 + wave * (TAU * d / 0.85).cos());
            }
        }
        h
    })
}

fn step(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let r = base_dims(DIAM).2;
    let inside = || Disc(v(0.0, 0.0, H - 1.0), v(0.0, 0.0, H + 4.0), r - 0.1, 0.1);
    let (back, half) = (20.0, 0.5 * (20.0 + EDGE));
    let mut o = vec![add(Clip(b.cuboid([0.0, 0.5 * (back - EDGE), -0.5 * STEP - 0.25], [16.0, half, 0.5 * STEP + 0.25], 0.12), inside(), 0.12), 0.02)];
    // the beam along its edge, seams of the boards
    o.push(add(Clip(b.cuboid([0.0, 0.5 - EDGE, -0.5], [16.0, 0.62, 0.62], 0.12), inside(), 0.12), 0.03));
    for y in linspace(-1.2, 12.4, 6) {
        o.push(sub(b.cone([-15.0, y, 0.02], [15.0, y, 0.02], cfg.pick(0.14, 0.2), cfg.pick(0.14, 0.2)), 0.05));
    }
    // sandals of the guests who are in, one pair kicked off
    let s = cfg.pick(0.78, 0.9);
    for (x, y, turn) in [(-6.3, -5.9, 184.0), (-4.7, -5.95, 178.0), (-2.4, -5.9, 181.0), (-0.8, -5.9, 177.0)] {
        o.extend(sandal(cfg, &Local(b.p(x, y, 0.03 - STEP), b.r * rot(0.0, 0.0, turn), s), false));
    }
    // and the slippers for the one who comes now
    for (x, turn) in [(3.3, 6.0), (4.6, -5.0)] {
        o.extend(sandal(cfg, &Local(b.p(x, 0.2 - EDGE + 0.9, -0.05), b.r * rot(0.0, 0.0, turn), cfg.pick(0.62, 0.75)), false));
    }
    o
}

/// Standing paper lantern with a glowing ring for a crest.
fn lantern(cfg: &Cfg) -> Vec<Op> {
    let c = |z: f64| LANTERN + UP * z;
    let r = |z: f64| 1.45 + 0.35 * (1.0 - ((z - 3.3) / 2.5).powi(2)).max(0.0);
    let mut o = vec![
        add(Disc(c(-0.3), c(0.75), 1.6, 0.12), 0.04),
        add(union![0.3; Cone(c(1.8), c(3.3), 1.42, 1.6), Cone(c(3.3), c(4.8), 1.6, 1.42), Disc(c(0.8), c(5.8), 1.45, 0.1)], 0.05),
        add(Disc(c(5.7), c(6.35), 1.5, 0.12), 0.04),
        add(curve(&[c(6.2) - v(0.9, 0.0, 0.0), c(7.6) - v(0.7, 0.0, 0.0), c(7.9), c(7.6) + v(0.7, 0.0, 0.0), c(6.2) + v(0.9, 0.0, 0.0)], &[cfg.pick(0.32, 0.46)]), 0.05),
    ];
    for z in linspace(1.25, 5.3, cfg.choose(8, 5)) {
        o.push(add(hoop(c(z), UP, r(z) + 0.02, cfg.pick(0.2, 0.28)), 0.08));
    }
    let n = v(0.2, -1.0, 0.0).unit();
    o.push(add(hoop(c(3.3) + n * 1.72, n, 0.82, cfg.pick(0.26, 0.36)), 0.05));
    o.push(add(Sphere(c(3.3) + n * 1.6, 0.46), 0.05));
    o
}

// ---------------------------------------------------------------- the guest

/// Frog on its hind legs, returning the bow; a bundle on a stick over its shoulder.
fn frog(cfg: &Cfg) -> Vec<Op> {
    let l = guest();
    let mut o = vec![
        add(union![0.5; l.ell([0.0, 0.35, 0.95], [1.05, 1.1, 0.95]), l.ell([0.0, -0.1, 1.85], [0.85, 0.8, 0.85])], 0.05),
        add(l.ell_r([0.0, -0.6, 2.75], [1.1, 1.05, 0.66], rot(14.0, 0.0, 0.0)), 0.2),
    ];
    if !cfg.fdm {
        o.push(sub(l.tube(&[[-0.95, -1.05, 2.72], [-0.5, -1.5, 2.55], [0.0, -1.66, 2.5], [0.5, -1.5, 2.55], [0.95, -1.05, 2.72]], &[0.09]), 0.03));
    }
    for s in SIDES {
        o.push(add(l.sphere([s * 0.62, -0.5, 3.3], cfg.pick(0.42, 0.48)), 0.08));
        if !cfg.fdm {
            o.push(sub(l.cone([s * 0.8, -0.95, 3.28], [s * 1.0, -0.6, 3.3], 0.09, 0.09), 0.03));
        }
        // folded hind legs, long feet
        o.push(add(l.cone([s * 0.8, 0.6, 0.7], [s * 1.35, -0.45, 1.05], 0.62, 0.48), 0.12));
        o.push(add(l.cone([s * 1.35, -0.45, 0.95], [s * 1.2, 0.35, 0.3], 0.44, 0.36), 0.08));
        for t in [-0.35, 0.0, 0.35] {
            o.push(add(l.cone([s * 1.15, 0.2, 0.22], [s * (1.25 + 1.2 * t), -1.35 + 0.4 * f64::abs(t), 0.2], 0.34, cfg.pick(0.3, 0.42)), 0.06));
        }
    }
    // right hand on its breast, the left one on the stick
    let r = cfg.pick(0.32, 0.45);
    o.push(add(l.tube(&[[-0.75, -0.1, 2.0], [-1.1, -0.65, 1.55], [-0.35, -1.0, 1.65]], &[0.36, r, r]), 0.08));
    o.push(add(l.tube(&[[0.75, -0.1, 2.0], [1.3, -0.7, 1.75], [1.2, -1.15, 2.25]], &[0.36, r, r]), 0.08));
    let stick = [[1.15, -1.9, 1.9], [1.35, 0.2, 2.75], [1.45, 2.1, 3.45]];
    o.push(add(l.tube(&stick, &[r]), 0.05));
    // bundle: a knotted cloth
    o.push(add(l.ell([1.4, 1.75, 2.35], [0.95, 0.95, 0.9]), 0.12));
    for s in SIDES {
        o.push(add(l.cone([1.42, 1.8, 3.2], [1.42 + s * 0.85, 1.9, 3.75], 0.42, cfg.pick(0.3, 0.44)), 0.06));
    }
    o
}

// ---------------------------------------------------------------- the hostess

fn robe(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (stand(), trunk(), head_frame());
    let skirt = Gown {
        rows: vec![[-0.1, 2.5, 2.2, 0.0, 0.0], [1.5, 2.3, 2.0, 0.0, 0.0], [4.0, 2.25, 2.0, 0.0, 0.05], [7.0, 2.5, 2.3, 0.0, 0.2], [9.0, 2.5, 2.3, 0.0, 0.3], [10.3, 1.8, 1.6, 0.0, 0.1]],
        folds: |a: f64, z: f64| 0.09 * ((7.5 - z) / 4.0).clamp(0.0, 1.0) * (5.0 * a + 0.5 * z).cos(),
        frame: b,
    };
    let g = || Gown {
        rows: vec![[8.6, 2.45, 2.15, 0.0, 0.2], [10.4, 2.1, 1.85, 0.0, 0.0], [12.6, 2.2, 1.8, 0.0, -0.05], [14.6, 2.4, 1.7, 0.0, 0.0], [16.0, 2.0, 1.4, 0.0, 0.15], [17.0, 1.1, 1.0, 0.0, 0.2]],
        folds: |a: f64, z: f64| 0.05 * (5.0 * a + 0.8 * z).cos() * ((z - 13.0) / 1.0).clamp(0.0, 1.0) * ((16.0 - z) / 1.5).clamp(0.0, 1.0),
        frame: t,
    };
    // the robe laps left over right; the under-robe shows at the hem
    let r = cfg.pick(0.32, 0.46);
    let mut trim = vec![
        add(skirt.band(-180.0, 180.0, 0.75, 0.0, cfg.pick(0.36, 0.48)), 0.08),
        add(curve(&skirt.line(&[(-14.0, 9.0), (-20.0, 6.0), (-22.0, 3.0), (-16.0, 0.7)], 0.05), &[r]), 0.08),
    ];
    for (deg, z, q) in cfg.choose(vec![(24.0, 2.6, 1.0), (62.0, 4.4, 0.85), (100.0, 2.4, 1.05), (150.0, 3.9, 0.95), (196.0, 2.3, 1.05), (238.0, 4.2, 0.85), (-62.0, 2.5, 1.0), (30.0, 6.0, 0.8)], vec![(30.0, 3.0, 1.2), (105.0, 3.4, 1.2), (190.0, 3.0, 1.2), (-70.0, 3.2, 1.2)]) {
        trim.extend(blossom(cfg, &skirt, deg, z, q));
    }
    let mut o = vec![add(skirt, 0.05), add(g(), 0.6)];
    o.extend(trim);
    o.push(add(Cone(t.p(0.0, 0.1, 16.0), l.p(0.0, 0.4, -1.2), 0.95, 0.88), 0.25));
    o.push(sub(t.ell([0.0, -1.4, 16.6], [0.6, 0.6, 1.0]), 0.12));
    o.extend(collar(cfg, &g(), 16.7, 3.0));
    o.extend(obi(cfg, g(), 9.6, 12.8, 0.35));
    o.extend(drum(cfg, &Local(t.p(0.0, 2.1, 11.3), t.r, 1.0)));
    // toes of the slippers under the hem
    for (s, turn) in [(-1.0, 4.0), (1.0, -4.0)] {
        o.extend(sandal(cfg, &Local(b.p(s * 0.95, -1.3, -0.05), b.r * rot(0.0, 0.0, turn), 1.1), true));
    }

    // left arm: the umbrella held out over the guest
    let (c, ax) = fist();
    let hold = Hold { c, axis: ax, rh: cfg.r_haft(0.5), out: b.dir(0.8, 0.6, 0.0), thumb: 1.0 };
    o.extend(arm(cfg, t.p(2.15, 0.1, 15.2), hold, b.dir(0.6, 0.0, -1.0), 0.55, 0.92, 0.92, 3.3).0);
    // right hand flat on the thigh
    let c = b.p(-1.5, -2.5, 8.2);
    let fwd = b.dir(0.25, -0.2, -1.0);
    let sh = t.p(-2.15, 0.1, 15.2);
    let (e, w) = two_bone(sh, c - fwd * 1.35 + b.dir(0.0, -1.0, 0.0) * 0.15, 3.6, 3.4, b.dir(-1.0, 0.5, 0.2));
    o.extend(sleeve(cfg, [sh, e, w], 0.6, 0.85, 2.9));
    o.push(add(Cone(w, c - fwd * 0.3, 0.55, 0.48), 0.15));
    o.extend(open_hand(cfg, c, fwd, b.dir(0.0, 1.0, 0.0), 0.95, 0.15, 0.15, false));
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = woman(cfg, &l, &Woman {
        look: (0.08, 0.02),
        brows: [0.14, 0.14],
        nose: (0.42, 0.25),
        broad: 0.97,
        mouth: [[-0.56, -1.96, -1.2], [-0.2, -2.1, -1.36], [0.2, -2.1, -1.36], [0.56, -1.96, -1.2]],
    });
    o.extend(updo(cfg, &l));
    // comb across the front of the bun, two pins with hanging beads
    let r = cfg.pick(0.32, 0.46);
    o.push(add(l.tube(&[[-1.15, 0.75, 2.55], [-0.7, 0.65, 3.1], [0.0, 0.6, 3.3], [0.7, 0.65, 3.1], [1.15, 0.75, 2.55]], &[r]), 0.06));
    if !cfg.fdm {
        for x in [-0.6, -0.2, 0.2, 0.6] {
            o.push(sub(l.cone([x, 0.28, 3.45 - 0.4 * x * x], [x, 0.3, 2.8], 0.08, 0.08), 0.03));
        }
    }
    for s in SIDES {
        let end = [s * 2.35, 1.4, 2.2];
        o.extend(pin(cfg, &l, [s * 0.8, 1.9, 1.9], end, 0.42));
        // the beads lie against the hair
        o.push(add(l.tube(&[end, [s * 2.2, 1.0, 1.3], [s * 2.0, 0.8, 0.5]], &[cfg.pick(0.3, 0.44)]), 0.08));
        o.push(add(l.sphere([s * 2.0, 0.8, 0.45], cfg.pick(0.4, 0.5)), 0.05));
    }
    o
}

/// The umbrella, and the drops that run off its ribs.
fn shelter(cfg: &Cfg) -> Vec<Op> {
    let (c, ax) = fist();
    let u = Local(c + ax * 6.4, crate::geom::basis(ax, UP), 1.0);
    let n = cfg.choose(14, 10);
    let mut o = umbrella(cfg, u, 4.4, 1.9, n, 8.6, cfg.r_haft(0.5));
    o.push(add(u.sphere([0.0, 0.0, -8.6], cfg.r_haft(0.5) + 0.12), 0.05));
    for i in (0..n).step_by(2) {
        let (s, k) = (TAU * i as f64 / n as f64).sin_cos();
        let p = u.p(4.45 * s, 4.45 * k, 0.0);
        let len = [0.75, 1.1, 0.6][i / 2 % 3];
        o.push(add(Cone(p, p - UP * len, cfg.pick(0.3, 0.46), cfg.pick(0.34, 0.5)), 0.1));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![yard(cfg)];
    ops.extend(step(cfg));
    ops.extend(lantern(cfg));
    // a puddle the guest came through
    ops.push(add(Ellipsoid(guest().c - UP * 0.1, v(2.6, 2.3, 0.45), M3::ID), 0.15));
    ops.extend(frog(cfg));
    ops.extend(robe(cfg));
    ops.extend(head(cfg));
    ops.extend(shelter(cfg));
    let crown = head_frame().p(0.0, 0.9, 2.5)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
