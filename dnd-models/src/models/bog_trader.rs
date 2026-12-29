//! Bog Trader (#1803), tortle, Medium NPC, 25 mm base: his shop hangs from his shell. He leans on his cane, looks over his
//! spectacles and holds out a bottle. On top of the bedroll a snail has opened a branch of its own, and in the crate of jars
//! the frog has read the price board and is leaving.
use crate::geom::{basis, linspace, rot, v, UP, V3};
use crate::kits::folk::*;
use crate::kits::forest_folk::{holding, turned};
use crate::kits::marsh_folk::{coil, deck, mire, POOL};
use crate::kits::rustic::Hold;
use crate::sdf::{add, rod, smax, sub, Cone, Ellipsoid, Func, Op, Prim, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Top of the boardwalk over the base top; its sides and its front end.
const DECK: f64 = 1.8;
const WALK: (f64, f64) = (-7.2, 8.3);
const FRONT: f64 = -6.8;
/// Shell in the frame of the trunk: center and radii of the dome.
const DOME: ([f64; 3], [f64; 3]) = ([0.0, 1.1, 4.6], [4.6, 3.6, 5.6]);
/// Height of the rope on the shell from which the goods hang.
const ROPE: f64 = 7.7;

/// Bottles by height and radius: the one he offers, a slim one and a round flask to hang up. Each ends in a cork.
const TALL: &[(f64, f64)] = &[(-1.7, 0.9), (-1.5, 0.98), (1.2, 0.98), (1.75, 0.72), (2.1, 0.45), (2.85, 0.42), (2.9, 0.6), (3.2, 0.6), (3.25, 0.4), (3.75, 0.45)];
const SLIM: &[(f64, f64)] = &[(-1.3, 0.62), (-1.2, 0.68), (0.55, 0.68), (0.95, 0.42), (1.35, 0.4), (1.4, 0.52), (1.62, 0.52), (1.67, 0.38), (2.0, 0.38)];
const FLASK: &[(f64, f64)] = &[(-1.0, 0.45), (-0.75, 0.78), (-0.3, 0.95), (0.15, 0.85), (0.6, 0.5), (0.8, 0.4), (1.2, 0.4), (1.25, 0.54), (1.45, 0.54), (1.5, 0.38), (1.85, 0.38)];
const JAR: &[(f64, f64)] = &[(0.0, 0.78), (0.2, 0.86), (2.0, 0.86), (2.35, 0.7), (2.55, 0.7), (2.6, 0.84), (2.95, 0.8)];
const OPEN_JAR: &[(f64, f64)] = &[(0.0, 0.78), (0.2, 0.86), (2.0, 0.86), (2.3, 0.76), (2.35, 0.9), (2.6, 0.9)];

/// He stands here, the soles at z = 0.
fn stand() -> Local {
    Local(at(0.2, 0.8, DECK), rot(0.0, 0.0, -8.0), 1.0)
}
/// Trunk, bent forward; the origin lies in the pelvis.
fn trunk() -> Local {
    let k = stand();
    Local(k.p(0.0, 0.3, 5.0), k.r * rot(10.0, 0.0, 0.0), 1.0)
}
fn head_frame() -> Local {
    Local(trunk().p(0.2, -4.4, 11.6), stand().r * rot(5.0, -4.0, 18.0), 1.15)
}
/// Point on the dome of the shell and the way off it. deg: 0 at the back, 90 at his left; z in the frame of the trunk.
fn on_shell(deg: f64, z: f64, out: f64) -> (V3, V3) {
    let (t, (c, r)) = (trunk(), DOME);
    let k = (1.0 - ((z - c[2]) / r[2]).powi(2)).max(0.0).sqrt();
    let (s, q) = deg.to_radians().sin_cos();
    let n = t.dir(k * s / r[0], k * q / r[1], (z - c[2]) / r[2].powi(2));
    (t.p(c[0] + r[0] * k * s, c[1] + r[1] * k * q, z) + n * out, n)
}
/// Point on the rim of the shell. deg: 0 at the top, 90 at his left.
fn rim(deg: f64) -> V3 {
    let (s, c) = deg.to_radians().sin_cos();
    trunk().p(4.7 * s, 0.2, DOME.0[2] + 5.7 * c)
}
/// Front of the belly at (x, z) in the frame of the trunk, `out` mm before it.
fn belly(x: f64, z: f64, out: f64) -> [f64; 3] {
    let y = |c: [f64; 3], r: [f64; 3]| c[1] - r[1] * (1.0 - ((x - c[0]) / r[0]).powi(2) - ((z - c[2]) / r[2]).powi(2)).max(0.0).sqrt();
    [x, y(BODY.0, BODY.1).min(y(PLATE.0, PLATE.1)) - out, z]
}
const BODY: ([f64; 3], [f64; 3]) = ([0.0, 0.0, 4.4], [3.3, 2.3, 5.0]);
const PLATE: ([f64; 3], [f64; 3]) = ([0.0, -0.4, 4.2], [2.7, 2.35, 4.6]);

// ---------------------------------------------------------------- scene

fn scene(cfg: &Cfg) -> Vec<Op> {
    const WATER: &[[f64; 4]] = &[[0.0, 0.0, 60.0, 60.0]];
    let mut o = vec![mire(cfg, DIAM, 1803, WATER, &[(1.6, -9.4), (-8.4, -2.0), (9.4, 4.0)])];
    o.extend(deck(cfg, DIAM, DECK, WALK, FRONT));
    for (x, y, h) in [(WALK.0 + 0.4, FRONT - 0.3, 3.4), (WALK.1 - 0.5, FRONT - 0.2, 2.8)] {
        o.push(add(Disc(at(x, y, -0.4), at(x, y, h), 0.95, 0.15), 0.08));
        for z in cfg.choose(vec![1.2, 1.75], vec![1.5]) {
            o.push(add(hoop(at(x, y, z), v(0.1, 0.1, 1.0), 0.98, cfg.pick(0.31, 0.44)), 0.05));
        }
        if !cfg.fdm {
            for r in [0.32, 0.62] {
                o.push(sub(hoop(at(x, y, h), UP, r, 0.09), 0.03)); // rings of the wood
            }
        }
    }
    // lily pad
    let pad = Local(at(1.6, -9.4, POOL), rot(0.0, 0.0, -30.0), 1.0);
    o.push(add(pad.disc([0.0, 0.0, -0.3], [0.0, 0.0, cfg.pick(0.35, 0.45)], 1.6, 1.6, 0.12), 0.04));
    o.push(sub(pad.cone([0.3, -0.3, 0.45], [1.7, -1.3, 0.45], 0.2, 0.55), 0.05));
    // bulrushes
    for (x, y, h, lean) in cfg.choose(vec![(9.2, 3.7, 8.6, 0.5), (9.6, 4.6, 6.6, 0.1), (9.0, 5.0, 10.2, -0.3)], vec![(9.2, 3.7, 8.0, 0.4), (9.1, 5.1, 9.6, -0.3)]) {
        let r = cfg.r_haft(0.4);
        let q = |t: f64| at(x + lean * t * t, y + 0.3 * t * t, -0.4 + h * t);
        o.push(add(curve(&[q(0.0), q(0.5), q(1.0)], &[r + 0.1, r, r]), 0.1));
        o.push(add(Cone(q(0.72), q(0.9), 0.66, 0.66), 0.05));
        o.push(add(curve(&[at(x, y, -0.3), at(x - 0.6 * lean, y + 0.5, 0.35 * h), at(x - 2.0 * lean, y + 0.9, 0.62 * h)], &[0.5, 0.45, cfg.pick(0.3, 0.5)]), 0.1));
    }
    o
}

/// Mooring post with the price board: bottle, pan, and a frog whose price has been struck out.
fn price_board(cfg: &Cfg) -> Vec<Op> {
    let q = |z: f64| at(-8.4 + 0.03 * z, -2.0, z);
    let mut o = vec![add(curve(&[q(-0.4), q(4.5), q(9.6)], &[0.95, 0.86, 0.8]), 0.08), add(Sphere(q(9.6), 0.92), 0.1)];
    let l = Local(q(6.9) + v(-0.1, -0.95, 0.0), rot(0.0, 5.0, -12.0), 1.0);
    let t = cfg.pick(0.42, 0.55);
    let (w, h) = (1.95, 2.2);
    let (seam, grain) = (cfg.pick(0.14, 0.2), cfg.pick(0.035, 0.0));
    // two boards with a seam between them, the lower corner split off
    let wood = move |p: V3| {
        let [x, y, z] = l.local(p).0;
        let edge = smax(smax(x.abs() - w, z.abs() - h, 0.1), (0.75 * x - z - 2.9) * 0.8, 0.08);
        let gap = seam * (1.0 - z.abs() / 0.16).max(0.0);
        smax(edge, y.abs() - t + gap + grain * (8.0 * z + 0.8 * x.sin()).cos(), 0.1) * 0.85
    };
    let (c, e) = (l.p(0.0, 0.0, 0.0), V3::splat(3.2));
    o.push(add(Func(wood, c - e, c + e), 0.04));
    for z in SIDES {
        o.push(add(l.sphere([0.0, -t, 1.95 * z], cfg.pick(0.3, 0.42)), 0.03)); // nails
    }
    let y = -t - 0.04;
    let r = cfg.pick(0.11, 0.17);
    let mut cut = |a: &[[f64; 3]]| o.push(sub(l.tube(a, &[r]), 0.03));
    // bottle: two coins
    cut(&[[-1.35, y, 1.0], [-1.35, y, 0.45], [-0.8, y, 0.45], [-0.8, y, 1.0]]);
    cut(&[[-1.07, y, 1.05], [-1.07, y, 1.55]]);
    for x in [0.3, 0.85] {
        cut(&[[x, y, 0.55], [x, y, 1.4]]);
    }
    // the frog, seen from the front: head, eyes; the price is crossed out
    let head: Vec<[f64; 3]> = linspace(0.0, TAU, 13).map(|a| [-1.05 + 0.5 * a.cos(), y, -1.0 + 0.36 * a.sin()]).collect();
    cut(&head);
    for x in [-1.4, -0.7] {
        cut(&[[x, y, -0.5], [x, y, -0.42]]);
    }
    for x in [0.25, 0.7, 1.15] {
        cut(&[[x, y, -1.35], [x, y, -0.6]]);
    }
    cut(&[[0.0, y, -1.2], [1.45, y, -0.75]]);
    o
}

/// Crate with four jars. In the one at the front the frog has pushed up the lid and looks out.
fn crate_of_jars(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(6.2, -3.3, DECK - 0.1), rot(0.0, 0.0, 6.0), 1.0);
    let (w, d, h) = (2.1, 1.95, 2.3);
    let mut o = vec![add(l.cuboid([0.0, 0.0, 0.5 * h], [w, d, 0.5 * h], 0.1), 0.04), sub(l.cuboid([0.0, 0.0, h], [w - 0.45, d - 0.45, h - 0.7], 0.1), 0.05)];
    // gaps between the slats, corner posts
    for z in [0.8, 1.55] {
        let r = cfg.pick(0.13, 0.18);
        for s in SIDES {
            o.push(sub(l.cone([-w, s * d, z], [w, s * d, z], r, r), 0.03));
            o.push(sub(l.cone([s * w, -d, z], [s * w, d, z], r, r), 0.03));
        }
    }
    for (x, y) in [(-w, -d), (w, -d), (-w, d), (w, d)] {
        o.push(add(l.cuboid([x * 0.93, y * 0.93, 0.5 * h + 0.1], [0.34, 0.34, 0.5 * h + 0.1], 0.08), 0.04));
    }
    for (i, (x, y)) in [(-0.88, -0.76), (0.88, -0.8), (-0.88, 0.8), (0.88, 0.78)].into_iter().enumerate() {
        let j = Local(l.p(x, y, 0.55), l.r, 1.0);
        if i == 1 {
            o.push(add(turned(j, OPEN_JAR), 0.05));
            o.extend(leaving_frog(cfg, &Local(j.p(0.0, 0.0, 2.6), j.r * rot(0.0, 0.0, -14.0), 1.0)));
            continue;
        }
        o.push(add(turned(j, JAR), 0.05));
        // cloth over the lid, tied down
        o.push(add(j.ell([0.0, 0.0, 2.95], [0.8, 0.8, 0.4]), 0.06));
        o.push(add(hoop(j.p(0.0, 0.0, 2.5), UP, 0.72, cfg.pick(0.24, 0.34)), 0.05));
    }
    o
}

/// Head and hands of a frog at the mouth of a jar (the origin), the lid on the back of its head.
fn leaving_frog(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.cone([0.0, 0.1, -0.6], [0.0, 0.0, 0.5], 0.62, 0.66), 0.1),
        add(l.ell_r([0.0, -0.3, 0.75], [0.95, 0.9, 0.55], rot(-10.0, 0.0, 0.0)), 0.1),
        sub(l.tube(&[[-0.85, -0.6, 0.72], [-0.45, -1.1, 0.6], [0.0, -1.24, 0.58], [0.45, -1.1, 0.6], [0.85, -0.6, 0.72]], &[cfg.pick(0.1, 0.15)]), 0.03),
    ];
    let lid = Local(l.p(0.1, 0.35, 1.4), l.r * rot(-24.0, 10.0, 0.0), 1.0);
    o.push(add(l.cone([0.05, 0.25, 0.8], [0.1, 0.35, 1.4], 0.5, 0.5), 0.08));
    o.push(add(lid.disc([0.0, 0.0, -0.22], [0.0, 0.0, 0.25], 0.95, 0.95, 0.12), 0.04));
    o.push(add(lid.sphere([0.0, 0.0, 0.4], cfg.pick(0.32, 0.42)), 0.06));
    for s in SIDES {
        o.push(add(l.sphere([s * 0.56, -0.55, 1.2], 0.38), 0.07));
        if !cfg.fdm {
            o.push(sub(l.tube(&[[s * 0.42, -0.92, 1.24], [s * 0.76, -0.87, 1.24]], &[0.09]), 0.02));
        }
        // hand over the edge of the jar
        o.push(add(l.tube(&[[s * 0.5, -0.45, 0.0], [s * 0.7, -0.75, 0.15], [s * 0.72, -0.98, -0.35]], &[cfg.pick(0.27, 0.42)]), 0.05));
    }
    o
}

// ---------------------------------------------------------------- the tortle

/// Rows of scales round a limb from a to b (radii ra, rb).
fn scales(cfg: &Cfg, a: V3, b: V3, (ra, rb): (f64, f64)) -> Vec<Op> {
    let mut o = Vec::new();
    if cfg.fdm {
        return o;
    }
    let m = basis(b - a, UP + v(0.13, 0.2, 0.0));
    let rows = ((b - a).len() / 0.72).round().max(1.0) as usize;
    for i in 0..rows {
        let t = (i as f64 + 0.5) / rows as f64;
        let r = ra + (rb - ra) * t;
        let n = (TAU * r / 0.8).round() as usize;
        for g in round(n, 0.5 * TAU / n as f64 * (i % 2) as f64) {
            let out = m.0[0] * g.cos() + m.0[1] * g.sin();
            o.push(add(Ellipsoid(mix(a, b, t) + out * (r - 0.1), v(0.33, 0.24, 0.36), basis(b - a, out)), 0.05));
        }
    }
    o
}

/// Bare arm: shoulder, elbow, wrist.
fn bare(cfg: &Cfg, [sh, e, w]: [V3; 3]) -> Vec<Op> {
    let mut o = vec![add(crate::union![0.4; Sphere(sh, 1.4), Cone(sh, e, 1.32, 1.06), Cone(e, w, 1.1, 0.78)], 0.35)];
    o.extend(scales(cfg, mix(sh, e, 0.35), e, (1.24, 1.06)));
    o.extend(scales(cfg, mix(e, w, 0.12), mix(e, w, 0.85), (1.06, 0.83)));
    o
}

/// Arm whose hand, three stout fingers with claws and a thumb, is closed round something.
fn arm(cfg: &Cfg, s: f64, hold: Hold, pole: V3) -> Vec<Op> {
    // the grip for FDM has three fingers, as he has
    let stout = Cfg { fdm: true, ..*cfg };
    let sleeve: fn(&Cfg, [V3; 3]) -> Vec<Op> = |_, _| Vec::new();
    let sh = trunk().p(3.2 * s, -1.0, 7.2);
    let (mut o, e, w) = holding(&stout, sh, hold, pole, sleeve);
    o.extend(bare(cfg, [sh, e, w]));
    let [u, out, axis] = basis(hold.axis, hold.out.perp(hold.axis.unit())).0;
    let ring = |z: f64, a: f64, r: f64| hold.c + axis * z + (out * a.to_radians().cos() + u * a.to_radians().sin()) * r;
    let r = hold.rh + 0.46;
    for z in [-0.92, 0.0, 0.92] {
        o.push(add(Cone(ring(z, 222.0, r + 0.12), ring(z, 222.0 + 58.0 / r.max(1.0), r + 0.2), 0.42, cfg.tip(0.15)), 0.05));
    }
    o
}

fn legs(cfg: &Cfg) -> Vec<Op> {
    let k = stand();
    let mut o = Vec::new();
    for s in SIDES {
        // the left foot a little forward
        let y = if s > 0.0 { -0.6 } else { 0.3 };
        let (hip, knee, foot) = (k.p(1.9 * s, 0.4, 5.3), k.p(2.45 * s, y - 0.7, 3.2), k.p(2.4 * s, y + 0.2, 0.95));
        o.push(add(crate::union![0.5; Cone(hip, knee, 1.75, 1.45), Cone(knee, foot, 1.42, 1.22)], 0.4));
        o.push(add(k.ell_r([2.45 * s, y - 0.35, 0.55], [1.38, 1.75, 0.8], rot(0.0, 0.0, 10.0 * s)), 0.25));
        o.extend(scales(cfg, mix(hip, knee, 0.75), knee, (1.5, 1.45)));
        o.extend(scales(cfg, knee, mix(knee, foot, 0.75), (1.42, 1.27)));
        for x in [-0.8, 0.0, 0.8] {
            let (a, b) = ([2.45 * s + x + 0.25 * s, y - 1.75 + 0.35 * x.abs(), 0.42], [2.45 * s + 1.15 * x + 0.32 * s, y - 2.55 + 0.45 * x.abs(), 0.18]);
            o.push(add(k.cone(a, b, 0.42, cfg.pick(0.22, 0.42)), 0.06));
        }
        // folds of skin at the knee
        for dz in [-0.35, 0.3] {
            o.push(sub(hoop(knee + UP * dz, v(0.0, 0.25, 1.0), 1.55, 0.1), 0.12));
        }
    }
    o.push(add(curve(&[k.p(0.0, 1.4, 4.4), k.p(0.1, 3.6, 3.2), k.p(0.7, 5.3, 1.7)], &[1.2, 0.8, cfg.pick(0.35, 0.5)]), 0.2));
    o
}

/// Belly with its plates, and the domed shell with its scutes and rim.
fn shell_and_belly(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = vec![add(t.ell(BODY.0, BODY.1), 0.0)];
    let plate = t.ell(PLATE.0, PLATE.1);
    let (lo, hi) = plate.bbox();
    let deep = cfg.pick(0.16, 0.2);
    o.push(add(Func(move |p: V3| {
        let [x, y, z] = t.local(p).0;
        let seam = [1.3, 3.3, 5.3, 7.2].iter().map(|c| (z - c - 0.1 * x.abs()).abs()).fold(x.abs(), f64::min);
        smax(plate.at(p) + deep * (1.0 - seam / 0.24).max(0.0), y + 0.3, 0.2)
    }, lo, hi), 0.12));

    // scutes: a row of five down the back, four on each side
    let mut c: Vec<(f64, f64)> = [-4.5, -2.25, 0.0, 2.25, 4.5].map(|z| (0.0, z)).to_vec();
    c.extend(SIDES.iter().flat_map(|s| [-3.4, -1.15, 1.15, 3.4].map(|z| (2.85 * s, z))));
    let dome = t.ell(DOME.0, DOME.1);
    let (lo, hi) = (dome.bbox().0 - V3::splat(0.4), dome.bbox().1 + V3::splat(0.4));
    let (groove, ripple) = (cfg.pick(0.24, 0.28), cfg.pick(0.045, 0.0));
    o.push(add(Func(move |p: V3| {
        let q = t.local(p);
        let (x, z) = (q[0], q[2] - DOME.0[2]);
        let (mut a, mut b) = ((99.0, 0), (99.0, 0));
        for (i, k) in c.iter().enumerate() {
            let d = (x - k.0).hypot(z - k.1);
            if d < a.0 {
                (a, b) = ((d, i), a);
            } else if d < b.0 {
                b = (d, i);
            }
        }
        let (k, m) = (c[a.1], c[b.1]);
        // distance from the line between two scutes, rings of growth within each
        let seam = (b.0 * b.0 - a.0 * a.0) / (2.0 * (k.0 - m.0).hypot(k.1 - m.1));
        let relief = groove * (1.0 - seam / 0.34).max(0.0) - 0.26 * (1.0 - (a.0 / 1.5).powi(2)).max(0.0) + ripple * (9.0 * seam).cos();
        smax(dome.at(p) * 0.85 + relief, -0.1 - q[1], 0.2)
    }, lo, hi), 0.15));
    // the rim swells at every scute
    let n = 132;
    let line: Vec<V3> = (0..=n).map(|i| rim(360.0 * i as f64 / n as f64)).collect();
    let rs: Vec<f64> = (0..=n).map(|i| 0.5 + 0.2 * (11.0 * TAU * i as f64 / n as f64).sin().abs()).collect();
    o.push(add(Tube::new(&line, &rs, true), 0.1));
    // strap over the belly, coin purse
    let strap = [(-2.55, 7.2), (-1.4, 5.7), (0.0, 4.2), (1.4, 2.8), (2.6, 1.7)].map(|(x, z)| belly(x, z, 0.08));
    o.push(add(t.tube(&strap, &[cfg.pick(0.42, 0.5)]), 0.06));
    let p = t.at(V3(belly(1.55, 2.2, 0.45)));
    o.push(add(Ellipsoid(p - UP * 0.75, v(1.0, 0.8, 1.05), stand().r), 0.08));
    o.push(add(Cone(p + UP * 0.1, p + UP * 0.6, 0.45, 0.66), 0.05));
    o.push(add(hoop(p + UP * 0.2, UP, 0.5, cfg.pick(0.25, 0.36)), 0.04));
    o
}

/// Neck with folds and a kerchief; head with a horny beak, spectacles on the end of it, a battered top hat.
fn head(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let (a, e) = (t.p(0.0, -0.4, 7.8), l.p(0.0, 1.0, -0.4));
    let m = mix(a, e, 0.5) - UP * 0.3;
    let mut o = vec![add(curve(&[a, m, e], &[1.75, 1.42, 1.3]), 0.3)];
    let ax = (e - m).unit();
    for u in [0.15, 0.45, 0.75] {
        o.push(sub(hoop(mix(m, e, u), ax + UP * 0.1, 1.5, cfg.pick(0.12, 0.16)), 0.14));
    }
    o.extend(vec![
        add(l.ell([0.0, 0.2, 0.2], [1.6, 2.0, 1.5]), 0.3),
        add(l.ell([0.0, -1.3, -0.25], [1.25, 1.25, 1.0]), 0.4),
        add(l.ell([0.0, -0.95, -0.95], [1.12, 1.25, 0.6]), 0.2),
        // hooked tip of the beak
        add(l.cone([0.0, -2.3, -0.2], [0.0, -2.62, -0.95], 0.4, cfg.pick(0.2, 0.36)), 0.15),
        sub(l.tube(&[[-1.35, -0.6, -0.36], [-0.9, -1.95, -0.72], [0.0, -2.5, -0.74], [0.9, -1.95, -0.72], [1.35, -0.6, -0.36]], &[cfg.pick(0.12, 0.17)]), 0.05),
    ]);
    // whiskers of an old man
    o.extend(lock(cfg, &l, &[[0.0, -1.65, -1.3], [0.0, -1.95, -2.1], [0.15, -1.8, -3.0]], [1.0, 0.0, 0.0], 0.36, 3, (0.34, 0.26), 0.08));
    let glass = cfg.pick(0.2, 0.32);
    for s in SIDES {
        // eyes over the glasses; the left brow is up
        o.push(add(l.sphere([s * 0.88, -1.12, 0.92], 0.48), 0.05));
        let up = if s > 0.0 { 0.24 } else { 0.0 };
        o.push(add(l.tube(&[[s * 0.35, -1.5, 1.28 + up], [s * 0.88, -1.48, 1.42 + 1.3 * up], [s * 1.42, -0.95, 1.12 + up]], &[cfg.pick(0.22, 0.32)]), 0.08));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.88 + 0.08, -1.6, 0.9], 0.17), 0.02));
            o.push(add(l.tube(&[[s * 0.42, -1.4, 0.62], [s * 0.88, -1.52, 0.5], [s * 1.32, -1.15, 0.65]], &[0.13]), 0.05)); // bag under the eye
            o.push(sub(l.sphere([s * 0.2, -2.56, -0.22], 0.12), 0.04));
            for (y, z) in [(-0.2, -0.5), (0.35, -0.2), (0.3, -0.8), (0.95, -0.45), (0.9, 0.2)] {
                // scales on the cheek
                let x = 1.6 * (1.0f64 - ((y - 0.2) / 2.0f64).powi(2) - ((z - 0.2) / 1.5f64).powi(2)).max(0.0).sqrt();
                o.push(add(l.ell([s * (x - 0.06), y, z], [0.2, 0.32, 0.27]), 0.05));
            }
        }
        // spectacles
        let c = l.p(s * 0.72, -2.2, 0.2);
        let n = l.dir(s * 0.22, -1.0, 0.2);
        o.push(add(hoop(c, n, 0.6 * l.s, glass), 0.03));
        o.push(add(Ellipsoid(c, v(0.62, 0.62, 0.2) * l.s, basis(n, UP)), 0.02));
        o.push(add(l.tube(&[[s * 1.3, -2.0, 0.32], [s * 1.56, -0.6, 0.45], [s * 1.52, 0.5, 0.45]], &[glass]), 0.05));
    }
    o.push(add(l.tube(&[[-0.2, -2.32, 0.42], [0.0, -2.3, 0.56], [0.2, -2.32, 0.42]], &[glass]), 0.04));
    // hat, dented, with a price tag in the band
    let h = Local(l.p(0.1, 0.45, 1.5), l.r * rot(-8.0, 9.0, 0.0), 1.0);
    o.push(add(h.disc([0.0, 0.0, -0.05], [0.0, 0.0, cfg.pick(0.5, 0.65)], 2.15, 2.25, 0.2), 0.08));
    o.push(add(h.disc([0.0, 0.0, 0.0], [0.05, 0.1, 2.7], 1.35, 1.6, 0.18), 0.12));
    o.push(sub(h.ell([0.4, -0.2, 3.1], [1.0, 1.1, 0.75]), 0.2));
    o.push(sub(h.sphere([1.9, -1.0, 1.75], 0.75), 0.25));
    o.push(add(hoop(h.p(0.0, 0.0, 0.8), h.dir(0.0, 0.0, 1.0), 1.36, cfg.pick(0.3, 0.42)), 0.05));
    o.push(add(h.cuboid_r([-1.05, -1.2, 1.3], [0.5, cfg.pick(0.3, 0.42), 0.72], 0.08, rot(0.0, 14.0, -40.0)), 0.05));

    // kerchief round the foot of the neck
    let ax = (m - a).unit();
    let c = mix(a, m, 0.62);
    let f = (UP * -1.0).perp(ax);
    o.push(add(hoop(c, ax, 1.5, 0.52), 0.12));
    if !cfg.fdm {
        for d in [-0.2, 0.22] {
            o.push(sub(hoop(c + ax * d, ax, 1.98, 0.1), 0.08));
        }
    }
    let knot = c + f * 1.75;
    o.push(add(Sphere(knot, 0.66), 0.08));
    let side = ax.cross(f);
    for (s, long) in [(-1.0, 1.7), (1.0, 2.1)] {
        let g = f * 0.25 - UP;
        o.push(add(curve(&[knot, knot + g * (0.5 * long) + side * (0.45 * s), knot + g * long + side * (0.8 * s)], &[0.4, 0.52, cfg.pick(0.34, 0.5)]), 0.07));
    }
    o
}

/// The cane in his right hand and the bottle in his left one.
fn offer(cfg: &Cfg) -> Vec<Op> {
    let k = stand();
    let r = cfg.r_haft(0.5);
    let (foot, top) = (k.p(-4.6, -5.6, -0.2), k.p(-4.4, -4.6, 9.9));
    let d = (top - foot).unit();
    let bend = v(0.18, 0.0, 0.0);
    let mut o = vec![add(curve(&[foot, mix(foot, top, 0.35) - bend, mix(foot, top, 0.65) + bend, top], &[r, r + 0.05, r + 0.08, r + 0.12]), 0.05)];
    o.push(add(Ellipsoid(top + d * 0.35, v(0.95, 1.05, 0.8), basis(d, UP + v(1.0, 0.0, 0.0))), 0.15)); // burl
    o.push(add(Sphere(top + v(0.55, -0.5, 0.75), 0.5), 0.2));
    for u in [0.22, 0.48, 0.7] {
        o.push(add(Sphere(mix(foot, top, u) + v(if u > 0.4 { 0.25 } else { -0.2 }, -0.15, 0.0), r + 0.12), 0.12)); // knots
    }
    let c = mix(foot, top, 0.885);
    o.extend(arm(cfg, -1.0, Hold { c, axis: d * -1.0, rh: r + 0.1, out: k.dir(-0.8, 0.6, 0.0), thumb: -1.0 }, k.dir(-1.0, 0.5, -0.4)));

    let b = Local(k.p(5.9, -8.0, 12.7), k.r * rot(12.0, 6.0, 0.0), 1.0);
    o.push(add(turned(b, TALL), 0.04));
    o.extend(arm(cfg, 1.0, Hold { c: b.p(0.0, 0.0, -0.55), axis: b.dir(0.0, 0.0, 1.0), rh: 0.95, out: k.dir(0.8, 0.6, 0.0), thumb: 1.0 }, k.dir(0.7, 0.2, -1.0)));
    // price tag on a string round the neck of the bottle
    o.push(add(hoop(b.p(0.0, 0.0, 2.25), b.dir(0.0, 0.0, 1.0), 0.48, cfg.pick(0.25, 0.36)), 0.04));
    let tag = Local(b.p(-0.35, -0.95, 1.35), b.r * rot(0.0, 10.0, -20.0), 1.0);
    o.push(add(tag.cuboid([0.0, 0.0, 0.0], [0.5, cfg.pick(0.3, 0.42), 0.62], 0.08), 0.04));
    o.push(add(rod(tag.p(0.0, 0.0, 0.45), b.p(-0.15, -0.45, 2.2), cfg.pick(0.25, 0.36)), 0.04));
    o
}

// ---------------------------------------------------------------- the shop

/// Frame of something that lies on the shell: y off it, z up along it.
fn place(deg: f64, z: f64) -> Local {
    let (p, n) = on_shell(deg, z, 0.0);
    Local(p, basis(UP.perp(n), n), 1.0)
}
/// Cord over the shell from the height z up to the rope, with a loop round it.
fn cord(cfg: &Cfg, deg: f64, z: f64) -> Vec<Op> {
    let q = |z: f64| on_shell(deg, z, 0.3).0;
    let r = cfg.pick(0.28, 0.42);
    vec![add(curve(&[q(z), q(0.5 * (z + ROPE)), q(ROPE)], &[r]), 0.05), add(Sphere(on_shell(deg, ROPE, 0.25).0, r + 0.2), 0.05)]
}

fn goods(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let thin = cfg.pick(0.3, 0.44);
    let rope: Vec<V3> = linspace(-88.0, 88.0, 15).map(|a| on_shell(a, ROPE - 0.35 * (a / 88.0).powi(2), 0.12).0).collect();
    let mut o = vec![add(curve(&rope, &[cfg.pick(0.34, 0.46)]), 0.05)];

    // frying pan at his left, its handle up
    let l = place(68.0, 4.3);
    o.extend(cord(cfg, 68.0, 7.0));
    o.push(add(l.disc([0.0, -0.9, 0.0], [0.0, 0.85, 0.0], 1.6, 1.85, 0.12), 0.05));
    o.push(sub(l.disc([0.0, 0.42, 0.0], [0.0, 1.4, 0.0], 1.3, 1.55, 0.08), 0.05));
    o.push(add(l.cone([0.0, 0.45, 1.6], [0.0, 0.35, 3.0], 0.42, cfg.pick(0.34, 0.45)), 0.08));

    // saucepan at his right, bottom out
    let l = place(-66.0, 3.9);
    o.extend(cord(cfg, -66.0, 6.4));
    o.push(add(l.disc([0.0, -0.8, 0.0], [0.0, 1.5, 0.0], 1.55, 1.45, 0.2), 0.05));
    for y in [0.35, 1.2] {
        o.push(add(hoop(l.p(0.0, y, 0.0), l.dir(0.0, 1.0, 0.0), 1.48, cfg.pick(0.2, 0.3)), 0.05));
    }
    o.push(add(l.cone([0.0, 0.3, 1.4], [0.0, 0.3, 2.7], 0.42, cfg.pick(0.34, 0.45)), 0.08));

    // kettle at the back
    let l = place(-2.0, 3.6);
    o.extend(cord(cfg, -2.0, 5.6));
    o.push(add(l.ell([0.0, 0.75, 0.0], [1.5, 1.35, 1.25]), 0.06));
    o.push(add(l.disc([0.0, 0.75, -1.25], [0.0, 0.75, -0.7], 1.1, 1.2, 0.12), 0.05));
    o.push(add(l.disc([0.0, 0.75, 0.95], [0.0, 0.75, 1.35], 0.8, 0.7, 0.12), 0.04));
    o.push(add(l.sphere([0.0, 0.75, 1.5], cfg.pick(0.34, 0.42)), 0.05));
    o.push(add(l.tube(&[[1.1, 0.8, -0.2], [1.8, 0.9, 0.1], [2.1, 0.95, 0.9]], &[0.55, 0.42, cfg.pick(0.34, 0.45)]), 0.08));
    let arc: Vec<[f64; 3]> = linspace(-90.0, 90.0, 9).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [1.25 * s, 0.7 - 0.35 * c, 0.5 + 1.75 * c] }).collect();
    o.push(add(l.tube(&arc, &[thin]), 0.05));

    // bottles between them, each with its string
    for (deg, z, flask) in [(30.0, 6.2, true), (-36.0, 5.9, false), (46.0, 0.9, false), (-37.0, 1.2, true)] {
        let l = place(deg, z);
        let b = Local(l.p(0.0, 0.5, 0.0), l.r, 1.0);
        o.push(add(turned(b, if flask { FLASK } else { SLIM }), 0.05));
        o.push(add(hoop(b.p(0.0, 0.0, 1.05), b.dir(0.0, 0.0, 1.0), 0.45, cfg.pick(0.25, 0.36)), 0.04));
        // the cords of the lower ones run behind those above
        o.extend(cord(cfg, deg, z + 1.0));
        o.push(add(rod(b.p(0.0, 0.0, 1.05), on_shell(deg, z + 1.1, 0.2).0, thin), 0.05));
    }

    // from the rim down his flanks, in sight from the front: two bottles at his left; a bottle and a ladle at his right
    let hang = |o: &mut Vec<Op>, deg: f64, flask: bool, drop: f64| {
        let p = rim(deg);
        let b = Local(p - UP * drop + stand().dir(0.0, -0.25, 0.0) * 0.3, stand().r, 1.0);
        o.push(add(turned(b, if flask { FLASK } else { SLIM }), 0.05));
        o.push(add(rod(b.p(0.0, 0.0, 1.2), p, thin), 0.06));
        o.push(add(hoop(b.p(0.0, 0.0, 1.05), UP, 0.45, cfg.pick(0.25, 0.36)), 0.04));
    };
    hang(&mut o, 84.0, true, 2.4);
    hang(&mut o, 124.0, false, 2.6);
    hang(&mut o, -122.0, true, 2.6);
    let k = stand();
    let p = rim(-84.0);
    let q = |x: f64, y: f64, z: f64| p + k.r * v(x, y, z);
    o.push(add(curve(&[q(0.0, 0.0, 0.2), q(-0.15, -0.1, -1.6), q(0.0, -0.1, -2.9)], &[cfg.pick(0.36, 0.46)]), 0.06));
    o.push(add(Sphere(q(0.1, -0.5, -3.4), 0.95), 0.05));
    o.push(sub(Sphere(q(0.05, -1.15, -3.05), 0.72), 0.05));

    // coil of rope low on the back, over the tail
    let (c, n) = on_shell(4.0, 0.4, 0.25);
    o.extend(coil(cfg, &Local(c, basis(n, UP * -1.0), 1.0), 1.05, 2));

    // bedroll across the top of the shell, tied on
    let b = Local(t.p(0.0, 2.2, 10.85), t.r, 1.0);
    let (r, w) = (1.3, 3.5);
    o.push(add(b.disc([-w, 0.0, 0.0], [w, 0.0, 0.0], r, r, 0.25), 0.1));
    o.push(add(b.tube(&[[-w + 0.1, -0.75, 1.02], [0.0, -0.8, 1.03], [w - 0.1, -0.75, 1.02]], &[0.36]), 0.06)); // edge of the blanket
    for s in SIDES {
        o.push(add(hoop(b.p(1.6 * s, 0.0, 0.0), b.dir(1.0, 0.0, 0.0), r, cfg.pick(0.32, 0.45)), 0.05));
        for q in cfg.choose(vec![0.85, 0.42], vec![0.7]) {
            o.push(sub(hoop(b.p(s * w, 0.0, 0.0), b.dir(1.0, 0.0, 0.0), q, cfg.pick(0.12, 0.18)), 0.05));
        }
    }
    o.extend(snail(cfg, &Local(b.p(2.45, -0.1, r - 0.15), k.r * rot(0.0, 0.0, 14.0), 1.0)));
    o
}

/// The competition: a snail that faces -y, its feet at the origin, a bottle on one side of its shell and a pan on the other.
fn snail(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let thin = cfg.pick(0.26, 0.42);
    let mut o = vec![
        add(l.tube(&[[0.0, 1.55, 0.15], [0.0, 0.2, 0.3], [0.0, -1.0, 0.35], [0.0, -1.45, 1.05]], &[cfg.pick(0.3, 0.45), 0.6, 0.55, 0.46]), 0.08),
        add(l.ell([0.0, 0.3, 1.4], [0.72, 1.12, 1.12]), 0.08),
    ];
    for s in SIDES {
        o.push(add(l.cone([s * 0.2, -1.5, 1.2], [s * 0.5, -1.8, 2.05], thin, thin), 0.06));
        o.push(add(l.sphere([s * 0.5, -1.8, 2.1], thin + 0.07), 0.04));
        if !cfg.fdm {
            // whorl
            let p: Vec<[f64; 3]> = linspace(0.0, 2.2 * TAU, 23)
                .map(|a| {
                    let q = 0.12 + 0.062 * a;
                    let x = 0.72 * (1.0 - (q / 1.12).powi(2)).max(0.0).sqrt();
                    [s * (x + 0.02), 0.3 + q * a.cos(), 1.4 + q * a.sin()]
                })
                .collect();
            o.push(sub(l.tube(&p, &[0.1]), 0.04));
        }
    }
    // strap over the shell
    o.push(add(l.tube(&[[0.85, 0.3, 1.45], [0.6, 0.3, 2.2], [0.0, 0.3, 2.55], [-0.6, 0.3, 2.2], [-0.85, 0.3, 1.5]], &[thin]), 0.05));
    o.push(add(l.sphere([1.0, 0.3, 0.7], 0.48), 0.05));
    o.push(add(l.cone([1.0, 0.3, 0.9], [0.92, 0.3, 1.5], cfg.pick(0.28, 0.42), cfg.pick(0.28, 0.42)), 0.04));
    o.push(add(l.disc([-0.6, 0.3, 0.8], [-1.05, 0.3, 0.8], 0.62, 0.68, 0.08), 0.04));
    o.push(sub(l.disc([-0.92, 0.3, 0.8], [-1.4, 0.3, 0.8], 0.42, 0.46, 0.05), 0.04));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = scene(cfg);
    ops.extend(price_board(cfg));
    ops.extend(crate_of_jars(cfg));
    ops.extend(shell_and_belly(cfg));
    ops.extend(legs(cfg));
    ops.extend(goods(cfg));
    ops.extend(head(cfg));
    ops.extend(offer(cfg));
    let crown = head_frame().p(0.0, 0.2, 1.7)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.1), DIAM)?, &[("crown", crown)])
}
