//! Horn Bowyer (#1848), Medium NPC, 25 mm base: he has stepped through his new horn bow and bends it round the back of his
//! thigh against its curve. The loop of the string is still two fingers short of the nock.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::coat;
use crate::kits::folk::*;
use crate::kits::steppe_folk::{boot_leg, closing, drip, grooves, sash, sleeve, turf, TURF};
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
const ARM: (f64, f64) = (4.6, 4.3);
const LEG: (f64, f64) = (4.35, 4.2);

// ---------------------------------------------------------------- frames

/// The scene as he stands in it: -Y ahead of him, x > 0 his left.
fn scene() -> Local {
    Local(at(0.8, 0.2, 0.0), rot(0.0, 0.0, 10.0), 1.0)
}
/// Trunk from the pelvis up: bent forward, turned to the end of the bow.
fn trunk() -> Local {
    let g = scene();
    Local(g.p(0.2, 1.3, 9.6), g.r * rot(0.0, 0.0, -24.0) * rot(13.0, 2.0, 0.0), 1.0)
}
/// Head, his eyes on the nock.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.6, 11.3), scene().r * rot(0.0, 0.0, -52.0) * rot(9.0, -5.0, 0.0), 1.02)
}

/// Line of the bow in the scene: over the left instep, between the legs, round the back of the right thigh, up at his right
/// side. The two last points are the stiff end with the nock, which bends the other way.
const BOW: [[f64; 3]; 10] = [
    [3.9, -4.4, 1.5],
    [2.9, -3.9, 2.5],
    [1.2, -2.0, 3.5],
    [-0.1, 0.5, 5.2],
    [-1.6, 2.6, 7.2],
    [-3.9, 3.2, 10.0],
    [-6.0, 1.6, 13.0],
    [-6.6, -1.3, 15.4],
    [-6.4, -3.5, 17.3],
    [-7.0, -4.3, 18.9],
];
/// Lower end of the string, and the middle of its loop.
const STRING: ([f64; 3], [f64; 3]) = ([3.1, -4.5, 2.5], [-5.4, -4.9, 16.6]);
/// Where the left hand holds the string.
const PULL: f64 = 0.8;

fn on(q: [f64; 3]) -> V3 {
    scene().p(q[0], q[1], q[2])
}

// ---------------------------------------------------------------- bow

fn bow(cfg: &Cfg) -> Vec<Op> {
    let p = spline(&BOW.map(on), 6);
    let n = p.len() - 1;
    // thick at the handle, slim at the ends
    let r = |t: f64| cfg.r_haft(interp(t, &[(0.0, 0.47), (0.2, 0.62), (0.42, 0.72), (0.5, 0.82), (0.58, 0.72), (0.8, 0.6), (1.0, 0.47)]));
    let rs: Vec<f64> = (0..=n).map(|i| r(i as f64 / n as f64)).collect();
    let mut o = vec![add(Tube::new(&p, &rs, true), 0.03)];
    let ring = |t: f64, w: f64| {
        let i = ((t * n as f64) as usize).min(n - 1);
        add(hoop(p[i], p[i + 1] - p[i], rs[i] - 0.02, w), 0.04)
    };
    // sinew bound round the joints of horn and wood
    for t in cfg.choose(vec![0.13, 0.155, 0.18, 0.44, 0.47, 0.53, 0.56, 0.82, 0.845, 0.87], vec![0.15, 0.45, 0.55, 0.85]) {
        o.push(ring(t, cfg.pick(0.2, 0.3)));
    }
    // nocks
    for (e, q) in [(p[0], p[1]), (p[n], p[n - 1])] {
        o.push(add(Sphere(e, cfg.pick(0.58, 0.65)), 0.06));
        o.push(sub(hoop(mix(e, q, 0.9), q - e, 0.62, cfg.pick(0.13, 0.17)), 0.04));
    }
    // string and its loop
    let (a, b) = (on(STRING.0), on(STRING.1));
    let d = (b - a).unit();
    let r = cfg.pick(0.31, 0.46);
    o.push(add(Cone(a, b - d * 0.8, r, r), 0.05));
    o.push(add(hoop(b, scene().dir(0.5, -0.8, 0.3).perp(d), 0.8, r), 0.05));
    o.push(add(hoop(mix(on(BOW[0]), on(BOW[1]), 0.75), on(BOW[1]) - on(BOW[0]), 0.62, r), 0.05));
    o.push(add(Cone(mix(on(BOW[0]), on(BOW[1]), 0.75), a, r, r), 0.05));
    o
}

// ---------------------------------------------------------------- base

/// Glue pot on three stones over coals, with a brush, a bubble and a run of glue.
fn glue(cfg: &Cfg) -> Vec<Op> {
    let c = |x: f64, y: f64, z: f64| at(6.7 + x, -6.3 + y, TURF + z);
    let mut o = vec![add(Ellipsoid(c(0.0, 0.0, 0.0), v(2.5, 2.4, 0.45), M3::ID), 0.15)];
    for (i, a) in round(cfg.choose(9, 6), 0.2).enumerate() {
        let s = 0.45 + 0.12 * (i % 3) as f64;
        o.push(add(Cuboid(c(1.75 * a.cos(), 1.7 * a.sin(), 0.45), v(s, 0.85 * s, 0.75 * s), 0.13, rot(25.0 * a, 14.0, 60.0 * a)), 0.05));
    }
    for a in round(3, 0.9) {
        o.push(add(Ellipsoid(c(1.15 * a.cos(), 1.15 * a.sin(), 0.6), v(0.62, 0.62, 0.8), M3::ID), 0.1));
    }
    o.push(add(Ellipsoid(c(0.0, 0.0, 2.35), v(1.65, 1.65, 1.45), M3::ID), 0.05));
    o.push(add(Cone(c(0.0, 0.0, 3.2), c(0.0, 0.0, 3.65), 1.1, 1.2), 0.1));
    o.push(add(hoop(c(0.0, 0.0, 3.75), UP, 1.2, cfg.pick(0.33, 0.45)), 0.06));
    o.push(sub(Sphere(c(0.0, 0.0, 4.45), 1.1), 0.05));
    o.push(add(Sphere(c(-0.35, -0.3, 3.45), 0.42), 0.05));
    for s in SIDES {
        o.push(add(hoop(c(1.6 * s, 0.0, 2.9), v(0.0, 1.0, 0.0), 0.5, cfg.pick(0.28, 0.42)), 0.06));
    }
    // the brush
    let r = cfg.pick(0.34, 0.48);
    o.push(add(Cone(c(0.2, 0.2, 3.2), c(1.6, 1.0, 6.0), r, r), 0.05));
    o.extend(drip(cfg, c(-0.6, -1.25, 3.7), 1.5));
    o
}

/// Ram's horn lying on its side: a tightening spiral with ridges. c: middle, turn: where its root points (degrees).
fn horn(cfg: &Cfg, c: V3, turn: f64, s: f64, hand: f64) -> Vec<Op> {
    let m = rot(0.0, 0.0, turn);
    let q: Vec<V3> = linspace(0.0, 1.0, 34)
        .map(|t| {
            let (a, r) = (hand * 7.4 * t, s * (2.35 - 1.65 * t));
            c + m * v(r * a.cos(), r * a.sin(), s * (0.75 + 1.25 * t))
        })
        .collect();
    let rs: Vec<f64> = linspace(1.0, 0.0, 34).map(|t| s * (0.3 + 0.62 * t)).map(|r| r.max(cfg.pick(0.28, 0.5))).collect();
    let mut o = vec![add(Tube::new(&q, &rs, true), 0.06)];
    for i in (2..30).step_by(cfg.choose(2, 4)) {
        o.push(add(hoop(q[i], q[i + 1] - q[i], rs[i] - 0.08, cfg.pick(0.19, 0.27)), 0.06));
    }
    // hollow root
    let d = (q[0] - q[1]).unit();
    o.push(sub(Sphere(q[0] + d * (0.95 * rs[0]), 0.62 * rs[0]), 0.05));
    o
}

/// Two bow limbs glued up and clamped on a curved form.
fn form(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(0.6, 8.3, TURF), rot(0.0, 0.0, -4.0), 1.0);
    let mut o = vec![add(l.cuboid([0.0, 0.0, 0.35], [5.7, 0.85, 0.5], 0.12), 0.05)];
    let z = |x: f64| 1.25 + 1.1 * (x / 5.8).powi(2);
    // the form under the limbs
    for x in linspace(-4.8, 4.8, 7) {
        o.push(add(l.cuboid([x, 0.0, 0.5 * z(x) + 0.2], [0.85, 0.65, 0.5 * z(x)], 0.1), 0.1));
    }
    for (dz, r) in cfg.choose(vec![(0.4, 0.44), (1.05, 0.4)], vec![(0.6, 0.6)]) {
        let line: Vec<[f64; 3]> = linspace(-6.1, 6.1, 13).map(|x| [x, 0.0, z(x) + dz]).collect();
        o.push(add(l.tube(&line, &[r]), 0.03));
    }
    for x in cfg.choose(vec![-4.4, -1.6, 1.6, 4.4], vec![-3.6, 0.0, 3.6]) {
        // clamp: a cord round form and limbs, tightened by a wedge
        let r = cfg.pick(0.29, 0.42);
        let (lo, hi) = (0.25, z(x) + 1.45);
        let loop_: Vec<[f64; 3]> = [(-0.95, lo), (-1.0, hi - 0.6), (0.0, hi), (1.0, hi - 0.6), (0.95, lo)].map(|(y, h)| [x, y, h]).to_vec();
        o.push(add(l.tube(&loop_, &[r]), 0.05));
        o.push(add(l.cuboid_r([x, 0.0, hi + 0.1], [0.32, 1.05, 0.3], 0.08, rot(9.0, 0.0, 0.0)), 0.06));
    }
    o
}

// ---------------------------------------------------------------- the man

fn body(cfg: &Cfg) -> Vec<Op> {
    let (g, t) = (scene(), trunk());
    let mut o = Vec::new();
    let sole = TURF + 1.28;
    for (hip, foot, turn, pole) in [([-1.2, 1.2, 9.2], [-3.1, 0.9, sole], -24.0, [-0.35, -1.0, 0.0]), ([1.6, 1.0, 9.2], [2.8, -2.1, sole], 14.0, [0.3, -1.0, 0.0])] {
        o.extend(boot_leg(cfg, on(hip), on(foot), g.r * rot(0.0, 0.0, turn) * v(0.0, -1.0, 0.0), g.dir(pole[0], pole[1], pole[2]), LEG));
    }
    let c = coat(t, -1.7, 0.45, 0.0);
    let l = head_frame();
    let mut trim = closing(cfg, &c, -1.3);
    trim.push(add(c.band(-180.0, 180.0, -1.45, 0.0, cfg.pick(0.34, 0.46)), 0.08));
    trim.extend(sash(cfg, &c, 38.0));
    // knife in the sash on his back, a hank of sinew at the left hip
    let k = Local(c.on(168.0, 1.3, 0.5).0, t.r * rot(0.0, 62.0, 0.0), 1.0);
    trim.push(add(k.cone([0.0, 0.0, -2.6], [0.0, 0.0, 0.7], 0.45, 0.62), 0.05));
    trim.push(add(k.cone([0.0, 0.0, 0.8], [0.0, 0.0, 2.5], 0.46, 0.55), 0.05));
    let h = c.on(76.0, 0.5, 0.45).0;
    for (i, w) in cfg.choose(vec![-0.55, -0.18, 0.18, 0.55], vec![-0.45, 0.45]).into_iter().enumerate() {
        let side = g.dir(0.0, 1.0, 0.0) * w;
        trim.push(add(curve(&[h, h + side * 1.2 - UP * 1.3 + g.dir(1.0, 0.0, 0.0) * 0.5, h + side * 1.5 - UP * (3.0 + 0.2 * (i % 2) as f64) + g.dir(1.0, 0.0, 0.0) * 0.45], &[cfg.pick(0.3, 0.48)]), 0.05));
    }
    trim.push(add(hoop(h - UP * 0.9 + g.dir(1.0, 0.0, 0.0) * 0.3, UP, 0.55, cfg.pick(0.28, 0.42)), 0.05));
    o.push(add(Cone(t.p(0.0, 0.3, 8.0), l.p(0.0, 0.4, -1.2), 1.45, 1.35), 0.4));
    o.push(add(t.cone([-2.6, 0.1, 6.9], [2.6, 0.1, 6.9], 1.5, 1.5), 0.5));
    o.push(add(c, 0.25));
    o.extend(trim);
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let (g, t) = (scene(), trunk());
    let (a, b) = (on(STRING.0), on(STRING.1));
    let bend = on(BOW[7]);
    let up = on(BOW[8]) - on(BOW[6]);
    let mut o = sleeve(cfg, -1.0, t.p(-3.1, 0.1, 6.8), bend, up * -1.0, 0.62, g.dir(-0.6, 1.0, -0.6), ARM);
    o.extend(sleeve(cfg, 1.0, t.p(3.1, 0.1, 6.8), mix(a, b, PULL), b - a, cfg.pick(0.31, 0.46), g.dir(0.5, -0.5, -1.0), ARM));
    o
}

/// Teeth clenched on two strands of sinew, thin mustache, skullcap; the glue brush behind his ear.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = vec![add(l.ell([0.0, 0.75, -0.1], [1.92, 1.6, 1.9]), 0.2)]; // short hair
    o.extend(face(cfg, &l, Mouth::Grit, (-0.12, 0.05), (0.35, 0.42), 0.4));
    let thin = |r: f64, f: f64| cfg.pick(r, f);
    for s in SIDES {
        o.push(add(l.tube(&[[s * 0.12, -2.2, -0.93], [s * 0.62, -2.18, -1.0], [s * 1.02, -1.88, -1.5], [s * 1.08, -1.75, -2.1]], &[thin(0.2, 0.3), thin(0.2, 0.3), thin(0.17, 0.28)]), 0.05));
        // brows drawn together
        o.push(add(l.tube(&[[s * 0.28, -2.12, 0.42], [s * 0.8, -2.02, 0.68], [s * 1.4, -1.6, 0.62]], &[thin(0.2, 0.28), thin(0.2, 0.28), thin(0.13, 0.25)]), 0.07));
    }
    o.push(add(l.cone([0.0, -1.95, -1.95], [0.0, -2.05, -2.65], thin(0.24, 0.35), thin(0.2, 0.32)), 0.08));
    for (x, len) in cfg.choose(vec![(-0.3, 2.9), (0.25, 2.3)], vec![(0.1, 2.5)]) {
        o.push(add(l.tube(&[[x, -2.0, -1.25], [x * 1.4, -2.65, -1.5], [x * 2.0, -2.75, -1.3 - 0.6 * len], [x * 1.6, -2.55, -1.3 - len]], &[thin(0.27, 0.45)]), 0.04));
    }
    // cap of six panels with a rolled edge and a knob
    o.push(add(l.ell([0.0, 0.2, 0.95], [2.05, 2.25, 1.68]), 0.05));
    let edge = |a: f64| [2.1 * a.sin(), 0.2 - 2.3 * a.cos(), 0.98 + 0.12 * a.cos()];
    if !cfg.fdm {
        for a in round(6, TAU / 12.0) {
            let (s, c) = a.sin_cos();
            let seam: Vec<[f64; 3]> = linspace(0.05, 1.45, 7).map(|u: f64| [2.06 * s * u.sin(), 0.2 - 2.26 * c * u.sin(), 0.95 + 1.69 * u.cos()]).collect();
            o.push(sub(l.tube(&seam, &[0.11]), 0.05));
        }
    }
    o.push(add(l.tube(&linspace(0.0, TAU, 33).map(edge).collect::<Vec<_>>(), &[thin(0.36, 0.46)]), 0.05));
    o.push(add(l.sphere([0.0, 0.2, 2.72], 0.42), 0.08));
    // brush behind the left ear, its hairs stiff with glue
    let r = cfg.r_haft(0.42);
    o.push(add(l.cone([2.12, 1.5, 0.1], [2.0, -1.6, 0.75], r, r), 0.06));
    o.push(add(l.cone([2.0, -1.6, 0.75], [1.98, -2.7, 0.95], 0.55, 0.42), 0.05));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = turf(cfg, DIAM, 1848, &[(-9.2, 2.6), (9.6, 1.6), (-0.6, -9.8), (-7.0, 6.6)]);
    ops.extend(glue(cfg));
    ops.extend(horn(cfg, at(-5.2, -6.7, TURF - 0.1), 150.0, 1.0, 1.0));
    ops.extend(horn(cfg, at(-9.0, -2.6, TURF - 0.1), 60.0, 0.72, -1.0));
    ops.extend(form(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(bow(cfg));
    ops.extend(arms(cfg));
    // strips of horn, planed and scored for the glue, at his heels
    for (x, a) in [(4.6, 20.0), (5.9, 34.0)] {
        let l = Local(at(x, 3.7, TURF + 0.25), rot(0.0, 0.0, a), 1.0);
        let (p, q) = (l.p(0.0, -2.3, 0.0), l.p(0.0, 2.3, 0.15));
        ops.push(add(Ellipsoid(mix(p, q, 0.5), v(0.72, 0.42, 2.7), basis(q - p, UP)), 0.05));
        ops.extend(grooves(cfg, p, q, 0.55, cfg.choose(6, 0)));
    }
    let crown = head_frame().p(0.0, 0.2, 2.63)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
