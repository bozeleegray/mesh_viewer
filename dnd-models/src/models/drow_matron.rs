//! Drow Matron (#1832), Medium NPC, 25 mm base: chin on her fist, she decides which advisor to punish. Both stand on the arm of
//! her throne, carved of bone. One has just fallen over; her finger is still on it.
use crate::bases::{base_dims, Stones};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::hand;
use crate::kits::drow_folk::{long_hair, off, thread};
use crate::kits::faces::{pointed_ears, woman, Woman};
use crate::kits::folk::*;
use crate::kits::temple_folk::{bare_arm, bare_leg};
use crate::noise::Noise3;
use crate::sdf::{add, smax, sub, Cone, Displace, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Floor, dais, seat and arms of the throne over the base top.
const FLOOR: f64 = 0.5;
const DAIS: f64 = 1.6;
const SEAT: f64 = 6.1;
const ARMREST: f64 = 10.1;

// ---------------------------------------------------------------- frames

/// Trunk from the pelvis up, sunk to her right; shoulders at z = 6.5.
fn trunk() -> Local {
    Local(at(0.3, 2.3, SEAT + 1.6), rot(5.0, -9.0, 0.0), 1.0)
}
/// Chin on the fist, eyes on whoever kneels before her.
fn head_frame() -> Local {
    Local(trunk().p(-0.15, -0.8, 10.2), rot(0.0, 0.0, 6.0) * rot(8.0, -12.0, 0.0), 0.97)
}
/// The fist under her chin.
fn fist() -> V3 {
    head_frame().p(-0.55, -1.35, -3.15)
}
/// The tapping hand.
fn tapping() -> V3 {
    at(5.0, -2.6, ARMREST + 0.75)
}
/// The scepter that leans on the right arm of the throne: foot and head.
fn scepter() -> (V3, V3) {
    (at(-5.6, -7.4, DAIS - 0.6), at(-7.0, -0.9, 18.6))
}

// ---------------------------------------------------------------- throne

/// Polished slabs, a round dais of one step.
fn floor(cfg: &Cfg) -> Vec<Op> {
    let slab = Stones::new(4.0, 1832, 0.45, FLOOR);
    let mut o = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| slab.at(x, y))];
    o.push(add(Disc(at(0.0, 1.6, 0.0), at(0.0, 1.6, DAIS), 8.6, 0.2), 0.04));
    o.push(sub(hoop(at(0.0, 1.6, DAIS), UP, 8.0, cfg.pick(0.15, 0.22)), 0.04));
    o
}

/// Stalagmite from a to its tip, ringed like dripstone.
fn stone(cfg: &Cfg, a: V3, b: V3, r: f64, tip: f64, seed: u64) -> Op {
    let (d, len) = ((b - a).unit(), (b - a).len());
    let lumps = Noise3::new(1.6, seed);
    let amp = cfg.pick(0.16, 0.12);
    let body = Cone(a, b, r, cfg.pick(tip, tip.max(0.46)));
    add(
        Displace(body, move |p: V3| {
            let t = (p - a).dot(d);
            let taper = (1.0 - t / len).clamp(0.0, 1.0).max(0.25);
            (amp * (5.2 * t + 2.0 * lumps.at(p)).sin() + 0.18 * lumps.at(p)) * taper
        }, 0.45),
        cfg.pick(0.3, 0.4),
    )
}

/// Throne grown together from stalagmites: seat, two arms, a back of eleven spires.
fn throne(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(0.0, 0.0, 0.0), M3::ID, 1.0);
    let mut o = vec![
        add(union![0.8; l.cuboid([0.0, 3.2, 0.5 * SEAT], [4.4, 3.6, 0.5 * SEAT], 0.5), l.cuboid([0.0, 3.2, 1.6], [5.0, 4.2, 1.2], 0.6)], 0.2),
        // cushion of silk
        add(l.cuboid([0.0, 2.4, SEAT + 0.15], [3.2, 2.9, 0.5], 0.42), 0.08),
    ];
    // back
    for (i, x) in linspace(-5.0, 5.0, 11).enumerate() {
        let k = 1.0 - (x / 5.0).powi(2);
        let top = 15.0 + 10.6 * k.max(0.0).sqrt() + if i % 2 == 0 { 0.0 } else { -2.1 };
        let y = 6.1 + 0.6 * k + 0.35 * (i % 2) as f64;
        o.push(stone(cfg, at(x * 0.92, y, 0.6), at(x * 1.16, y + 0.9, top), 1.25, 0.32, 100 + i as u64));
    }
    // flowstone that has filled the gaps behind her shoulders
    o.push(add(l.cuboid([0.0, 6.5, 9.5], [4.6, 0.75, 7.0], 0.6), 0.5));
    for s in SIDES {
        // arm: a slab on three stumps, its front end a broad knob
        o.push(add(union![0.7; l.cuboid([4.95 * s, 1.8, ARMREST - 0.8], [1.15, 4.2, 0.8], 0.5), Disc(at(5.2 * s, -3.2, ARMREST - 1.5), at(5.2 * s, -3.2, ARMREST), 1.75, 0.35)], 0.15));
        for (i, (y, r)) in [(-3.1, 1.45), (0.2, 1.1), (3.4, 1.4)].into_iter().enumerate() {
            o.push(stone(cfg, at(5.15 * s, y, 0.6), at(5.05 * s, y, ARMREST - 0.6), r + 0.25, r * 0.8, 120 + i as u64));
        }
        // young stalagmites at the foot
        for (i, (x, y, h, r)) in [(7.4, 1.2, 4.6, 0.95), (7.0, 4.3, 7.4, 1.1), (7.9, -1.4, 2.7, 0.8)].into_iter().enumerate() {
            o.push(stone(cfg, at(x * s, y, 0.6), at((x + 0.2) * s, y + 0.1, h + 0.9 * f64::from(s > 0.0)), r, 0.3, 140 + i as u64));
        }
        if !cfg.fdm {
            // drops that hang from the arm
            for (y, h) in [(-1.7, 1.2), (1.6, 0.9), (2.3, 1.5)] {
                o.push(add(Cone(at(5.9 * s, y, ARMREST - 1.4), at(5.95 * s, y, ARMREST - 1.7 - h), 0.45, 0.24), 0.2));
            }
        }
    }
    // spider carved over her head
    let c = at(0.0, 5.75, 22.3);
    o.push(add(Ellipsoid(c, v(0.85, 0.7, 1.05), M3::ID), 0.12));
    o.push(add(Ellipsoid(c + UP * 1.25, v(0.55, 0.55, 0.5), M3::ID), 0.1));
    let r = cfg.pick(0.29, 0.42);
    for s in SIDES {
        for (z, z1, z2) in cfg.choose(vec![(1.1, 2.6, 2.9), (0.8, 1.4, 0.9), (0.4, 0.0, -1.2), (0.1, -1.0, -2.6)], vec![(1.0, 2.2, 2.4), (0.2, -0.7, -2.2)]) {
            let q = |x: f64, z: f64| c + v(s * x, 0.3, z);
            o.push(add(curve(&[q(0.4, z), q(1.6, z1), q(2.5, z2)], &[r]), 0.08));
        }
    }
    o
}

/// The runner: silk with a web in it, from her feet over the step to the edge; the goblet that she has thrown at someone.
fn runner(cfg: &Cfg) -> Vec<Op> {
    let half = 2.3;
    let edge = cfg.pick(0.17, 0.2);
    let level = |y: f64| {
        // it lies over the step in an easy bend
        let t = ((y + 7.5) / 1.1).clamp(0.0, 1.0);
        FLOOR + 0.22 + (DAIS - FLOOR) * t * t * (3.0 - 2.0 * t)
    };
    let cloth = move |p: V3| {
        let (x, y, z) = (p[0], p[1], p[2] - H);
        let u = x.abs();
        let web = thread(off(y - 0.35 * u, 1.5), 0.24).max(thread(off(x, 0.9), 0.2)) * f64::from(u < half - 0.55);
        let hem = thread(u - half + 0.3, 0.3);
        let top = z - level(y) - edge * web.max(hem) - 0.1 * (1.7 * y).sin() * ((u - 1.0) / 1.3).clamp(0.0, 1.0);
        smax(smax(top, -(top + 1.3), 0.05), smax(u - half, (y + 1.0).max(-y - 10.6), 0.1), 0.12) * 0.8
    };
    let mut o = vec![add(Func(cloth, at(-half - 0.2, -10.8, -0.6), at(half + 0.2, -0.8, DAIS + 0.8)), 0.0)];
    for x in linspace(-1.9, 1.9, cfg.choose(8, 5)) {
        let r = cfg.pick(0.27, 0.42);
        o.push(add(Cone(at(x, -10.4, FLOOR + 0.2), at(1.03 * x, -11.3, FLOOR + 0.1), r, r), 0.06)); // fringe
    }
    // goblet on its side, the wine beside it
    let g = Local(at(4.7, -8.3, FLOOR + 0.95), basis(v(-0.75, -0.6, 0.12), UP), 1.0);
    o.push(add(g.disc([0.0, 0.0, 0.0], [0.0, 0.0, 1.7], 0.72, 1.05, 0.15), 0.05));
    o.push(sub(g.cone([0.0, 0.0, 0.9], [0.0, 0.0, 2.2], 0.5, 0.85), 0.06));
    o.push(add(g.cone([0.0, 0.0, 0.1], [0.0, 0.0, -1.3], 0.42, cfg.pick(0.32, 0.44)), 0.1));
    o.push(add(g.sphere([0.0, 0.0, -0.65], 0.5), 0.06));
    o.push(add(g.disc([0.0, 0.0, -1.6], [0.0, 0.0, -1.2], 0.95, 0.85, 0.1), 0.06));
    let w = FLOOR + 0.05;
    o.push(add(union![0.5; Ellipsoid(at(2.6, -9.6, w + 0.1), v(1.3, 0.85, 0.42), rot(0.0, 0.0, 20.0)), Ellipsoid(at(1.6, -9.0, w + 0.3), v(0.9, 0.6, 0.36), M3::ID), Ellipsoid(at(3.5, -9.1, w), v(0.8, 0.6, 0.45), M3::ID)], 0.1));
    o
}

/// Two advisors on the left arm of the throne: a robed figure with a staff, and one in armor, fallen.
fn advisors(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let piece = |l: Local, soldier: bool, o: &mut Vec<Op>| {
        o.push(add(l.disc([0.0, 0.0, -0.1], [0.0, 0.0, 0.4], 0.72, 0.62, 0.1), 0.04));
        o.push(add(l.cone([0.0, 0.0, 0.3], [0.0, 0.0, 1.7], 0.52, 0.4), 0.08));
        o.push(add(l.sphere([0.0, 0.0, 2.35], cfg.pick(0.4, 0.48)), 0.06));
        if soldier {
            // helmet with a comb, shield
            o.push(add(l.tube(&[[0.0, -0.35, 2.6], [0.0, 0.0, 2.9], [0.0, 0.45, 2.5]], &[cfg.pick(0.24, 0.4)]), 0.05));
            o.push(add(l.ell([-0.35, -0.42, 1.25], [0.42, cfg.pick(0.24, 0.36), 0.55]), 0.05));
        } else {
            o.push(add(l.cone([0.0, 0.0, 2.5], [0.0, 0.1, 3.3], 0.36, cfg.pick(0.2, 0.42)), 0.06));
            o.push(add(l.cone([0.55, -0.25, 0.1], [0.55, -0.25, 2.6], cfg.pick(0.26, 0.42), cfg.pick(0.26, 0.42)), 0.06));
        }
    };
    piece(Local(at(6.2, -3.9, ARMREST), rot(0.0, 0.0, -25.0), 1.0), false, &mut o);
    // toppled away from her, under the middle finger
    let l = Local(at(4.0, -3.7, ARMREST + 0.55), basis(v(0.55, -0.82, -0.03), UP), 1.0);
    piece(l, true, &mut o);
    o
}

fn rod_with_spider(cfg: &Cfg) -> Vec<Op> {
    let (a, b) = scepter();
    let d = (b - a).unit();
    let r = cfg.r_haft(0.48);
    let mut o = vec![add(Cone(a, b, r + 0.04, r), 0.06), add(Sphere(a, r + 0.25), 0.06)];
    for t in [0.12, 0.5, 0.86, 0.9] {
        o.push(add(hoop(mix(a, b, t), d, r + 0.06, cfg.pick(0.26, 0.38)), 0.05));
    }
    // the spider rides on the head and clasps it with its legs
    let l = Local(b + d * 0.7, basis(d, v(0.3, -1.0, 0.0)), 1.0);
    o.push(add(l.ell([0.0, 0.0, 1.0], [1.05, 1.0, 1.3]), 0.08));
    o.push(add(l.sphere([0.0, 0.15, -0.5], 0.72), 0.1));
    for s in SIDES {
        o.push(add(l.sphere([0.27 * s, 0.75, -0.5], cfg.pick(0.23, 0.3)), 0.03));
        for (y, z, k) in cfg.choose(vec![(0.45, -0.2, 1.0), (0.15, 0.1, 1.15), (-0.2, 0.3, 1.15), (-0.5, 0.4, 1.0)], vec![(0.35, -0.1, 1.0), (-0.35, 0.3, 1.1)]) {
            let q = [[0.5 * s, y, z - 0.4], [1.55 * k * s, 1.9 * y, z + 0.3], [1.45 * k * s, 1.8 * y, z - 1.2], [0.5 * s, 0.7 * y, z - 2.1]];
            o.push(add(l.tube(&q, &[cfg.pick(0.29, 0.42)]), 0.06));
        }
    }
    o
}

// ---------------------------------------------------------------- the matron

type Cloth = Gown<fn(f64, f64) -> f64>;

fn bodice() -> Cloth {
    fn folds(_: f64, _: f64) -> f64 {
        0.0
    }
    let rows = vec![[-1.2, 2.35, 2.0, 0.0, 0.1], [0.6, 2.1, 1.8, 0.0, 0.0], [2.4, 1.75, 1.5, 0.0, 0.0], [4.5, 2.2, 1.75, 0.0, -0.1], [6.0, 2.3, 1.5, 0.0, 0.05], [7.0, 1.7, 1.2, 0.0, 0.15], [7.8, 1.0, 0.95, 0.0, 0.05]];
    Gown { rows, folds, frame: trunk() }
}

/// Knee and ankle of the left leg, which stands on the dais, and of the right one, laid over it.
fn legs() -> [[V3; 3]; 2] {
    let t = trunk();
    let (hl, hr) = (t.p(1.1, -0.2, -0.1), t.p(-1.1, -0.2, 0.0));
    let (kl, al) = two_bone(hl, at(1.0, -2.9, DAIS + 1.15), 4.3, 4.3, v(0.1, -1.0, 0.9));
    let kr = kl + v(-0.2, -0.55, 1.85);
    let kr = hr + (kr - hr).unit() * 4.5;
    [[hl, kl, al], [hr, kr, kr + v(0.62, -0.42, -0.72).unit() * 4.3]]
}

/// Slipper with a heel on the foot of a leg: ankle, toes, up.
fn slipper(cfg: &Cfg, a: V3, f: V3, up: V3) -> Vec<Op> {
    let f = f.unit();
    let u = up.perp(f).unit();
    let toe = a + f * 2.2 - u * 0.75;
    vec![
        add(union![0.35; Sphere(a - u * 0.25, 0.72), Cone(a + f * 0.3 - u * 0.35, toe, 0.68, 0.52), Cone(toe, toe + f * 0.9, 0.5, cfg.pick(0.28, 0.45))], 0.12),
        add(Cone(a - f * 0.45 - u * 0.5, a - f * 0.55 - u * 1.1, 0.42, cfg.pick(0.32, 0.45)), 0.08),
    ]
}

/// The gown: slit to the hip over the upper leg; the cloth falls from her lap to both sides of it and pools on the dais.
fn skirt(cfg: &Cfg) -> Vec<Op> {
    let [[hl, kl, al], [hr, kr, _]] = legs();
    let mut o = vec![add(union![0.7; Cone(hl, kl, 1.75, 1.35), Cone(hr, mix(hr, kr, 0.55), 1.7, 1.35), Cone(kl, mix(kl, al, 0.75), 1.3, 1.45)], 0.3)];
    let r = cfg.pick(0.52, 0.62);
    let k = cfg.pick(0.22, 0.3);
    // folds down the outside of the left leg and in front of the shin
    for (i, u) in linspace(0.0, 1.0, cfg.choose(8, 6)).enumerate() {
        let a = mix(hl, kl, 0.35 + 0.65 * u) + v(1.35 * (1.0 - 0.5 * u), -0.5 * u, 0.25);
        let w = 0.25 * (2.2 * i as f64).sin();
        let foot = at(3.3 - 2.7 * u * u + w, 0.6 - 4.6 * u.sqrt(), DAIS + 0.25);
        let out = v(0.75, -0.3 - 0.6 * u, 0.0).unit();
        o.push(add(curve(&[a, mix(a, foot, 0.35) + out * 0.35, mix(a, foot, 0.75) + out * (0.3 + w), foot, foot + out * (1.1 + w)], &[r, r, r + 0.08, r + 0.1, cfg.pick(0.36, 0.5)]), k));
    }
    // and on her right side, from the hip
    for (i, u) in linspace(0.0, 1.0, cfg.choose(6, 4)).enumerate() {
        let a = mix(hr, kr, 0.05 + 0.5 * u) + v(-1.35, 0.0, -0.1);
        let w = 0.25 * (1.9 * i as f64 + 1.0).sin();
        let foot = at(-3.2 + 0.5 * u + w, 0.4 - 2.9 * u, DAIS + 0.25);
        let out = v(-0.7, -0.7 * u, 0.0).unit();
        o.push(add(curve(&[a, mix(a, foot, 0.4) + out * 0.3, mix(a, foot, 0.8) + out * 0.25, foot, foot + out * (0.9 + w)], &[r, r, r + 0.08, r + 0.1, cfg.pick(0.36, 0.5)]), k));
    }
    // sheet behind the folds, so that no gap is left between them
    o.push(add(union![0.6; Cone(mix(hl, kl, 0.5) - UP * 1.0, at(2.3, -1.9, DAIS + 0.5), 1.2, 1.3), Cone(mix(hr, kr, 0.3) - UP * 1.0, at(-2.5, -0.9, DAIS + 0.5), 1.2, 1.1)], 0.3));
    // edge of the slit
    let e = cfg.pick(0.3, 0.44);
    let q = mix(hr, kr, 0.55);
    let d = (kr - hr).unit();
    o.push(add(hoop(q, d, 1.35, e), 0.08));
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let g = bodice();
    let [_, [hr, kr, ar]] = legs();
    let [[_, _, al], _] = legs();
    let mut o = bare_leg([mix(hr, kr, 0.3), kr, ar], v(0.0, 1.0, -0.6), 0.82);
    let shin = (ar - kr).unit();
    o.extend(slipper(cfg, ar + shin * 0.2, v(0.35, -0.75, -0.55), -shin));
    o.extend(slipper(cfg, al, v(0.1, -1.0, 0.0), UP));
    o.extend(skirt(cfg));
    let r = cfg.pick(0.32, 0.46);
    let mut trim = Vec::new();
    // bodice laced like a web, girdle of three chains
    for (z, dip) in cfg.choose(vec![(0.9, 1.6), (1.4, 1.4), (1.9, 1.2)], vec![(1.0, 1.5), (1.9, 1.2)]) {
        let line: Vec<(f64, f64)> = linspace(-180.0, 180.0, 33).map(|a: f64| (a, z - dip * (0.5 + 0.5 * a.to_radians().cos()).powi(3))).collect();
        trim.push(add(curve(&g.line(&line, 0.05), &[r]), 0.06));
    }
    for s in SIDES {
        trim.push(add(curve(&g.line(&[(0.0, 1.5), (22.0 * s, 3.2), (40.0 * s, 5.0), (46.0 * s, 6.6), (60.0 * s, 7.3)], 0.05), &[r]), 0.06));
        if !cfg.fdm {
            for z in [2.4, 3.2] {
                trim.push(add(curve(&g.line(&[(20.0 * s, z + 0.6), (0.0, z)], 0.02), &[0.2]), 0.05));
            }
        }
        o.push(add(t.ell([0.9 * s, -1.1, 4.6], [0.95, 0.85, 0.92]), 0.5));
    }
    o.push(add(g, 0.25));
    o.push(add(Cone(t.p(0.0, 0.1, 7.0), l.p(0.0, 0.5, -1.2), 0.86, 0.8), 0.35));
    o.extend(trim);
    // jewel on the breast
    let (p, n) = bodice().on(0.0, 5.3, 0.1);
    o.push(add(Ellipsoid(p, v(0.45, 0.36, 0.6), basis(UP, n)), 0.06));
    // collar: eight legs of a spider that stand up behind her head, a web between them
    for s in SIDES {
        let mut tips = Vec::new();
        for (i, a) in cfg.choose(vec![62.0, 96.0, 130.0, 162.0], vec![75.0, 118.0, 160.0]).into_iter().enumerate() {
            let (n, c) = f64::to_radians(a).sin_cos();
            let q = |k: f64, z: f64| [s * k * n, 0.15 - 0.85 * k * c, z];
            let h = 0.5 * i as f64;
            let line = [q(1.5, 7.0), q(3.1, 8.6), q(3.7, 10.4 + h), q(3.2, 12.6 + 1.3 * h)];
            o.push(add(t.tube(&line, &[cfg.pick(0.46, 0.54), cfg.pick(0.42, 0.52), cfg.pick(0.36, 0.5), cfg.pick(0.25, 0.46)]), 0.08));
            for q in &line[1..3] {
                o.push(add(t.sphere(*q, cfg.pick(0.5, 0.58)), 0.06)); // joints
            }
            tips.push(line);
        }
        for w in tips.windows(2) {
            for (j, u) in cfg.choose(vec![(0, 0.6), (1, 0.1), (1, 0.7), (2, 0.35)], vec![(0, 0.7), (1, 0.6)]) {
                let m = |line: &[[f64; 3]; 4]| mix(t.at(V3(line[j])), t.at(V3(line[j + 1])), u);
                let (a, b) = (m(&w[0]), m(&w[1]));
                let r = cfg.pick(0.28, 0.42);
                o.push(add(curve(&[a, mix(a, b, 0.5) - UP * 0.25, b], &[r]), 0.06));
            }
        }
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = Vec::new();
    // right: elbow on the arm of the throne, the fist under her chin
    let c = fist();
    let sh = t.p(-2.2, 0.1, 6.3);
    let e = at(-4.75, -0.6, ARMREST + 0.65);
    let u = (c - e).unit();
    let w = c - u * 1.1;
    o.extend(bare_arm(cfg, [sh, e, w], 0.82, 0.2));
    // left: along the other arm
    let h = tapping();
    let sh2 = t.p(2.2, 0.1, 6.3);
    let f = v(0.06, -1.0, 0.0).unit();
    let (e2, w2) = two_bone(sh2, h - f * 1.05 + UP * 0.25, 4.1, 4.0, v(0.8, 0.6, -0.6));
    o.extend(bare_arm(cfg, [sh2, e2, w2], 0.82, 0.2));
    o.push(add(Cone(w2, h, 0.5, 0.48), 0.2));
    o.push(add(Cone(w, c, 0.5, 0.5), 0.2));
    o.extend(hand(cfg, c + u * 0.2, u, v(0.35, 0.9, 0.1), 0.98, false, [(78.0, 0.9), (80.0, 0.95), (82.0, 0.9), (84.0, 0.85)], 0.9));
    // fingers raised one after the other: the next one to come down is the last
    o.extend(hand(cfg, h, f, v(0.0, -0.1, -1.0), 1.04, true, [(16.0, 1.0), (24.0, 1.05), (6.0, 1.0), (-8.0, 1.0)], 0.1));
    // rings, armlets, long cuffs open over the back of the hand
    for (a, b) in [(e, w), (e2, w2)] {
        let d = b - a;
        for t in cfg.choose(vec![0.55, 0.66], vec![0.6]) {
            o.push(add(hoop(mix(a, b, t), d, 0.68, cfg.pick(0.3, 0.42)), 0.05));
        }
    }
    for (a, b) in [(sh, e), (sh2, e2)] {
        o.push(add(hoop(mix(a, b, 0.45), b - a, 0.88, cfg.pick(0.32, 0.44)), 0.05));
    }
    if !cfg.fdm {
        for x in [-0.27, 0.17] {
            let p = h + f * 1.25 + v(1.0, 0.0, 0.0) * x + UP * 0.12;
            o.push(add(hoop(p, f, 0.31, 0.16), 0.03));
        }
    }
    o
}

/// Bored; the corners of her mouth know better. Diadem with a drop on the brow.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let who = Woman {
        look: (0.1, -0.12),
        brows: [0.0, 0.24],
        nose: (0.54, 0.23),
        broad: 0.93,
        mouth: [[-0.64, -1.84, -1.46], [-0.22, -2.09, -1.34], [0.22, -2.09, -1.33], [0.64, -1.82, -1.4]],
    };
    let mut o = woman(cfg, &l, &who);
    // heavy lids
    for s in SIDES {
        o.push(add(l.ell([0.68 * s, -1.84, 0.27], [0.5, 0.34, 0.2]), 0.05));
    }
    o.extend(long_hair(cfg, &l, 118.0, -5.4));
    o.extend(pointed_ears(cfg, &l, [1.75, 0.9, 1.05]));
    let r = cfg.pick(0.31, 0.44);
    let ring: Vec<[f64; 3]> = linspace(-112.0, 112.0, 15).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [2.08 * s, 0.25 - 2.15 * c, 1.5 + 0.35 * (1.0 - c)] }).collect();
    o.push(add(l.tube(&ring, &[r]), 0.06));
    o.push(add(l.ell([0.0, -2.0, 1.15], [0.27, 0.25, 0.42]), 0.05));
    for (x, h) in cfg.choose(vec![(-1.1, 1.0), (-0.55, 1.45), (0.0, 1.9), (0.55, 1.45), (1.1, 1.0)], vec![(-0.8, 1.1), (0.0, 1.8), (0.8, 1.1)]) {
        let y = 0.25 - (2.15 * 2.15 - x * x * 1.05f64).sqrt();
        o.push(add(l.cone([x, y, 1.6], [1.15 * x, y + 0.25, 1.7 + h], cfg.pick(0.32, 0.46), cfg.pick(0.2, 0.42)), 0.06));
    }
    // drops from the ears
    for s in SIDES {
        let t = cfg.pick(0.27, 0.42);
        o.push(add(l.cone([2.0 * s, -0.3, -0.6], [2.02 * s, -0.35, -1.7], t, t), 0.06));
        o.push(add(l.sphere([2.02 * s, -0.35, -1.9], cfg.pick(0.36, 0.48)), 0.05));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = floor(cfg);
    ops.extend(throne(cfg));
    ops.extend(runner(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    ops.extend(advisors(cfg));
    ops.extend(rod_with_spider(cfg));
    let crown = head_frame().p(0.0, 0.2, 2.45)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
