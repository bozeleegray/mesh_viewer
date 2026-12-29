//! Sigbin (#173), Medium, 25 mm base: the creature of Philippine folklore that comes out at night to suck blood out of the
//! shadows of its victims. It walks backwards with its head lowered between its hind legs, claps its very large ears like a pair
//! of hands and has a tail like a whip. This one has just climbed out of the clay jar that its owners keep it in.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::folklore::{coat, earth};
use crate::kits::loft::{round as ring_row, Loft, Row};
use crate::kits::place;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// It goes rump first: the hind legs are at the front of the figure.
const RUMP: V3 = at_(0.0, -2.2, 12.2);
const SHOULDER: V3 = at_(0.0, 4.6, 9.6);
const JAR: V3 = at_(6.3, 5.6, 0.2);

const fn at_(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, z + H)
}

fn head_frame() -> Local {
    // upside down it is not: the neck twists, so that it looks out from under its own rump
    Local(at(0.0, -4.4, 4.7), rot(-10.0, 5.0, 0.0), 1.0)
}

/// Hip, knee, hock, fetlock and hoof tip of the hind leg on the side s.
fn hind(s: f64) -> [V3; 5] {
    [at(2.1 * s, -1.6, 11.4), at(4.4 * s, -3.4, 8.2), at(4.6 * s, 0.7, 4.6), at(4.7 * s, -0.9, 1.4), at(4.8 * s, -2.0, 0.75)]
}

fn fore(s: f64) -> [V3; 4] {
    [at(1.9 * s, 4.7, 9.0), at(2.7 * s, 5.8, 5.6), at(2.8 * s, 4.7, 1.5), at(2.9 * s, 3.7, 0.75)]
}

fn body(cfg: &Cfg) -> Vec<Op> {
    // trunk from the rump to the chest, then the neck, down and back under the belly
    let trunk: [Row; 5] = [
        (RUMP + v(0.0, -1.6, -0.4), 1.7, 1.6, 1.6),
        (RUMP, 2.75, 2.3, 2.6),
        (at(0.0, 1.3, 11.6), 2.2, 2.0, 2.4),
        (SHOULDER, 2.35, 2.5, 2.7),
        (SHOULDER + v(0.0, 1.9, -0.7), 1.6, 1.7, 1.8),
    ];
    let neck = [
        ring_row(SHOULDER + v(0.0, 0.9, -0.8), 1.9),
        ring_row(at(0.0, 5.2, 6.2), 1.6),
        ring_row(at(0.0, 3.0, 4.3), 1.35),
        ring_row(at(0.0, -0.2, 4.2), 1.25),
        ring_row(at(0.0, -3.2, 4.8), 1.3),
    ];
    let mut o = vec![add(Loft::new(&trunk, UP, 28), 0.1), add(Loft::new(&neck, UP, 28), 0.6)];
    // knobs of the spine
    for (i, t) in linspace(0.1, 0.92, cfg.choose(9, 6)).enumerate() {
        let c = trunk[1].0.lerp(trunk[3].0, t) + UP * (2.15 + 0.25 * (t - 0.5).abs());
        o.push(add(Sphere(c, cfg.pick(0.5, 0.6) - 0.02 * i as f64), 0.25));
    }
    for s in [-1.0, 1.0] {
        let [hip, knee, hock, fet, tip] = hind(s);
        o.push(add(union![0.7; Cone(hip, knee, 2.1, 1.15), Ellipsoid(mix(hip, knee, 0.35), v(1.5, 1.9, 2.4), rot(20.0, 0.0, 0.0))], 0.5));
        o.push(add(curve(&[knee, mix(knee, hock, 0.5) + v(0.0, 0.2, 0.2), hock], &[1.1, 0.95, 0.68]), 0.35));
        o.push(add(curve(&[hock, mix(hock, fet, 0.5), fet], &[0.72, 0.55, 0.6]), 0.2));
        hoof(cfg, &mut o, fet, tip);
        let [sh, el, fet, tip] = fore(s);
        o.push(add(Cone(sh, el, 1.45, 0.82), 0.5));
        o.push(add(curve(&[el, mix(el, fet, 0.5), fet], &[0.8, 0.58, 0.58]), 0.25));
        hoof(cfg, &mut o, fet, tip);
        // ribs
        if !cfg.fdm {
            for (y, z) in [(0.2, 11.6), (1.3, 11.4), (2.4, 11.0), (3.5, 10.5)] {
                o.push(add(curve(&[at(s * 1.7, y, z + 1.0), at(s * 2.3, y + 0.1, z - 0.3), at(s * 1.75, y + 0.4, z - 1.7)], &[0.24, 0.3, 0.2]), 0.18));
            }
        }
    }
    // the whip
    let tail = [RUMP + v(0.0, -1.2, 0.4), at(0.0, -5.4, 14.6), at(-0.6, -6.0, 18.2), at(-2.6, -3.0, 20.8), at(-4.6, 1.4, 20.6), at(-5.8, 4.8, 18.4), at(-5.4, 7.4, 19.6), at(-3.8, 8.2, 21.6)];
    o.push(add(curve(&tail, &[1.15, 0.9, 0.75, 0.66, 0.6, cfg.pick(0.52, 0.56), cfg.pick(0.46, 0.55), cfg.pick(0.36, 0.52)]), 0.45));
    o
}

/// Cloven hoof: from the fetlock to its tip.
fn hoof(cfg: &Cfg, o: &mut Vec<Op>, a: V3, tip: V3) {
    let d = (tip - a).with_z(0.0).unit();
    let side = d.cross(UP);
    for s in [-1.0, 1.0] {
        let q = side * (0.36 * s);
        o.push(add(Cone(a + q * 0.6, tip + q * 1.15 + d * 0.15, 0.5, 0.46), 0.1));
        o.push(add(Cone(a + q * 0.8 - UP * 0.5, tip + q - UP * 0.25, 0.42, 0.42), 0.08));
    }
    // it stands on uneven ground
    o.push(add(Cone(mix(a, tip, 0.6), mix(a, tip, 0.6).with_z(H - 0.2), cfg.r_haft(0.45), 0.6), 0.1));
}

/// Long face without horns, nostrils wide open, two pairs of fangs, and the ears, about to clap.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = vec![
        add(l.ell([0.0, 0.1, 0.1], [1.55, 1.7, 1.45]), 0.4),
        add(l.cone([0.0, -0.8, -0.1], [0.0, -3.1, -0.55], 1.15, 0.85), 0.4),
        add(l.ell([0.0, -3.4, -0.5], [0.98, 0.7, 0.72]), 0.25),
        add(l.cone([0.0, -0.6, -1.0], [0.0, -2.9, -1.55], 0.75, 0.5), 0.2), // lower jaw, dropped
        sub(l.ell([0.0, -2.9, -1.12], [0.62, 1.3, 0.2]), 0.08),
    ];
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere([s * 0.45, -4.0, -0.35], cfg.pick(0.22, 0.28)), 0.08));
        // fangs that show outside the lip
        o.push(add(l.cone([s * 0.55, -3.35, -0.85], [s * 0.58, -3.5, -1.85], cfg.pick(0.27, 0.42), cfg.tip(0.1)), 0.05));
        o.push(sub(l.sphere([s * 1.12, -1.15, 0.5], 0.52), 0.12));
        o.push(add(l.sphere([s * 0.98, -0.95, 0.5], 0.5), 0.03));
        o.push(add(l.tube(&[[s * 0.5, -1.6, 0.85], [s * 1.1, -1.35, 1.1], [s * 1.55, -0.7, 0.95]], &[cfg.pick(0.28, 0.4)]), 0.1));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 1.25, -1.36, 0.48], 0.14), 0.02));
        }
        // the ear: a palm with fingers, hollow on the inner side
        let root = l.p(s * 1.2, 0.0, 0.9);
        let palm = at(4.1 * s, -7.6, 7.3);
        let along = (palm - root).unit();
        let inner = v(-s, -0.15, 0.25).perp(along).unit();
        let m = M3([along.cross(inner).unit(), inner, along]); // x: across the ear
        let m = if m.0[0].cross(m.0[1]).dot(m.0[2]) > 0.0 { m } else { M3([-m.0[0], m.0[1], m.0[2]]) };
        let t = cfg.pick(0.5, 0.66);
        o.push(add(Cone(root, mix(root, palm, 0.55), 0.8, 0.75), 0.3));
        o.push(add(Ellipsoid(palm, v(1.75, t, 2.5), m), 0.3));
        for (x, len) in cfg.choose(vec![(-1.05, 2.4), (-0.38, 3.1), (0.38, 3.1), (1.05, 2.5)], vec![(-0.9, 2.5), (0.0, 3.1), (0.9, 2.6)]) {
            let a = palm + m.0[0] * (0.8 * x) + along * 1.2;
            let b = palm + m.0[0] * (1.25 * x) + along * len;
            o.push(add(curve(&[a, mix(a, b, 0.5) - inner * 0.1, b + inner * 0.35], &[0.5, 0.45, cfg.pick(0.36, 0.5)]), 0.12));
        }
        o.push(sub(Ellipsoid(palm + inner * (t + 0.25) - along * 0.4, v(1.1, 0.5, 1.9), m), 0.2));
        if !cfg.fdm {
            for x in [-0.55, 0.0, 0.55] {
                let q = |u: f64, k: f64| palm + inner * (0.22 + 0.1 * u.abs()) + along * u + m.0[0] * (x * k);
                o.push(add(curve(&[q(-1.7, 0.4), q(0.0, 1.0), q(1.2, 1.3)], &[0.14, 0.12, 0.1]), 0.06));
            }
        }
    }
    o
}

/// The jar, its lid beside it, a cord with a charm in the shape of a heart round its neck.
fn jar(cfg: &Cfg) -> Vec<Op> {
    let q = |x: f64, y: f64, z: f64| JAR + v(x, y, z);
    let mut o = vec![
        add(Ellipsoid(q(0.0, 0.0, 2.7), v(2.7, 2.7, 2.75), M3::ID), 0.1),
        add(place::Disc { a: q(0.0, 0.0, -0.4), b: q(0.0, 0.0, 0.9), ra: 1.75, rb: 1.9, ease: 0.2 }, 0.3),
        add(place::Disc { a: q(0.0, 0.0, 4.6), b: q(0.0, 0.0, 6.0), ra: 1.55, rb: 1.75, ease: 0.15 }, 0.3),
        add(hoop(q(0.0, 0.0, 5.95), UP, 1.7, cfg.pick(0.34, 0.45)), 0.08),
        sub(Cone(q(0.0, 0.0, 3.2), q(0.0, 0.0, 7.0), 1.1, 1.2), 0.1),
        add(hoop(q(0.0, 0.0, 4.85), UP, 1.72, cfg.pick(0.28, 0.42)), 0.05),
    ];
    // painted band
    let n = 33;
    let band: Vec<V3> = linspace(0.0, TAU, n).map(|a| q(2.72 * a.sin(), -2.72 * a.cos(), 2.9 + 0.42 * (8.0 * a).cos())).collect();
    o.push(add(curve(&band, &[cfg.pick(0.24, 0.36)]), 0.05));
    let c = q(-0.9, -2.35, 3.55);
    o.push(add(curve(&[q(-0.5, -1.65, 4.85), q(-0.75, -2.15, 4.4), c], &[cfg.pick(0.28, 0.42)]), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(Cone(c + v(0.32 * s, -0.1, 0.0), c + v(0.0, -0.15, -0.85), 0.42, cfg.pick(0.27, 0.42)), 0.06));
    }
    // lid, dropped on its edge against the jar
    let l = Local(JAR + v(-2.4, 3.0, 1.2), rot(62.0, 0.0, 38.0), 1.0);
    o.push(add(l.disc([0.0, 0.0, -0.35], [0.0, 0.0, 0.35], 1.75, 1.6, 0.12), 0.05));
    o.push(add(l.sphere([0.0, 0.0, 0.6], 0.5), 0.1));
    o
}

/// Bare earth with its hoof prints, which lead the wrong way, and stones.
fn soil(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![ground(base_dims(DIAM).2, 1.2, earth(cfg, 1736))];
    for (x, y) in [(-1.0, -9.2), (1.4, -7.4), (-3.8, 7.6), (-1.6, 9.3)] {
        for s in [-1.0, 1.0] {
            o.push(sub(Ellipsoid(at(x + 0.36 * s, y, 0.75), v(0.3, 0.75, 0.55), rot(0.0, 0.0, 6.0 * s)), 0.05));
        }
    }
    for (i, (x, y, r)) in [(-8.4, 2.6, 1.3), (-7.6, -4.4, 0.9), (8.2, -4.0, 1.1), (-9.0, 4.9, 0.8), (9.4, -1.6, 0.7)].into_iter().enumerate() {
        o.push(add(boulder(at(x, y, 0.4), v(r, 0.9 * r, 0.75 * r), M3::ID, 60 + i as u64), 0.12));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = soil(cfg);
    ops.extend(jar(cfg));
    let mut all = body(cfg);
    all.extend(head(cfg));
    ops.extend(all);
    let mut f = field(cfg, &ops, 0.1);
    let limbs = [(RUMP, SHOULDER), (hind(-1.0)[0], hind(-1.0)[1]), (hind(1.0)[0], hind(1.0)[1]), (SHOULDER + v(0.0, 0.9, -1.2), at(0.0, 5.0, 5.8))];
    // short coat on the trunk, the thighs and the neck; bare on the ribs
    coat(cfg, &mut f, &limbs, 1.15, (0.34, 1.5), 1737, |p| p[2] > H + 5.2 && (p - JAR).with_z(0.0).len() > 3.4 && !(p[1] > -0.4 && p[1] < 4.0 && p[0].abs() > 1.4));
    let top = RUMP[2] + 2.3 - H;
    figure(finish(cfg, f, DIAM)?, &[("top", top)])
}
