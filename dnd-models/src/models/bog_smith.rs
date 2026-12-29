//! Bog Smith (#1798), Medium NPC, 25 mm base: she beats the slag out of a glowing bloom, on an anvil that is a stump. The slag
//! flies; the frog in the puddle has ducked and holds its hands over its head.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::marsh_folk::{mire, rod_arm, MUD, POOL};
use crate::kits::rustic::{apron, basket};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
const ARM: (f64, f64) = (4.1, 3.9);
/// The stump, its top, and the middle of the bloom on the iron block.
const STUMP: (f64, f64) = (0.5, -6.3);
const TOP: f64 = 5.7;
const BLOOM: f64 = 8.35;
/// The furnace and the frog.
const KILN: (f64, f64) = (-7.3, 4.5);
const FROG: (f64, f64) = (7.3, -5.4);

fn pelvis() -> Local {
    Local(at(0.7, 2.2, 10.2), rot(0.0, 0.0, 6.0), 1.0)
}
/// Trunk from the pelvis up, bent toward the anvil, the right shoulder back.
fn trunk() -> Local {
    let p = pelvis();
    Local(p.c, p.r * rot(17.0, 0.0, 0.0) * rot(0.0, 0.0, -10.0), 1.0)
}
fn head_frame() -> Local {
    let t = trunk();
    Local(t.p(0.0, -0.5, 11.3), pelvis().r * rot(19.0, 3.0, -4.0), 1.0)
}
fn bloom() -> V3 {
    at(STUMP.0, STUMP.1, BLOOM)
}
/// The hand on the hammer, the direction from it to the head, the middle of the head, the direction of the blow.
fn hammer_line() -> (V3, V3, V3, V3) {
    let (c, h) = (at(-4.7, -4.2, 16.2), v(0.34, -0.3, 0.89).unit());
    let head = c + h * 5.0;
    (c, h, head, (bloom() - head).perp(h).unit())
}
/// The hand on the tongs, and the direction from the bloom to it.
fn tongs_line() -> (V3, V3) {
    let d = v(0.66, 0.42, 0.42).unit();
    (bloom() + d * 5.9, d)
}

// ---------------------------------------------------------------- scene

fn anvil(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(STUMP.0, STUMP.1, 0.0), rot(0.0, 0.0, 14.0), 1.0);
    let mut o = vec![
        add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, TOP], 2.75, 2.35, 0.15), 0.1),
        // iron block, let into the wood, and its worn face
        add(l.cuboid([0.0, 0.0, TOP + 0.35], [1.35, 1.35, 0.6], 0.12), 0.04),
        add(l.cuboid([0.0, 0.0, TOP + 1.25], [1.7, 1.55, 0.5], 0.14), 0.1),
        add(hoop(l.p(0.0, 0.0, TOP - 0.75), UP, 2.45, cfg.pick(0.34, 0.46)), 0.05),
    ];
    for (i, a) in round(5, 0.5).enumerate() {
        // roots
        let r = 3.55 + 0.35 * f64::from(i as u8 % 2);
        o.push(add(l.cone([1.9 * a.cos(), 1.9 * a.sin(), 1.6], [r * a.cos(), r * a.sin(), 0.25], 0.95, 0.5), 0.35));
    }
    for (i, a) in round(cfg.choose(17, 10), 0.1).enumerate() {
        let (r0, r1, z) = (2.78, 2.5, TOP - 1.3 - 0.3 * (i % 3) as f64);
        o.push(sub(l.cone([r0 * a.cos(), r0 * a.sin(), 1.5], [r1 * (a + 0.06).cos(), r1 * (a + 0.06).sin(), z], cfg.pick(0.17, 0.22), cfg.pick(0.12, 0.18)), 0.07)); // bark
    }
    if !cfg.fdm {
        for a in [0.9f64, 2.6, 4.4] {
            o.push(sub(l.cone([1.9 * a.cos(), 1.9 * a.sin(), TOP + 0.02], [2.4 * a.cos(), 2.4 * a.sin(), TOP + 0.02], 0.09, 0.16), 0.04)); // cracks
        }
    }
    o
}

/// The bloom: a spongy lump that the last blow has flattened, slag spurting out at its foot.
fn iron(cfg: &Cfg) -> Vec<Op> {
    let c = bloom();
    let mut rng = Rng::new(1798);
    let mut o = vec![add(Ellipsoid(c - UP * 0.05, v(1.35, 1.25, 0.95), M3::ID), 0.1)];
    for a in round(cfg.choose(9, 6), 0.2) {
        let q = c + v(1.0 * a.cos(), 0.95 * a.sin(), rng.uniform(-0.45, 0.4));
        o.push(add(Sphere(q, rng.uniform(0.42, 0.6)), 0.12));
    }
    for _ in 0..cfg.choose(12, 0) {
        let (a, z) = (rng.uniform(0.0, 6.28), rng.uniform(-0.1, 0.9));
        let s = (1.0 - z * z).max(0.0).sqrt();
        o.push(sub(Sphere(c + v(1.5 * s * a.cos(), 1.4 * s * a.sin(), 0.95 * z), rng.uniform(0.16, 0.3)), 0.06)); // pores
    }
    // spurts away from her and to both sides, a drop at the end of each
    let r = cfg.pick(0.28, 0.46);
    for (a, long, up) in cfg.choose(vec![(-2.75f64, 3.1, 0.9), (-2.2, 2.4, 1.7), (-1.6, 3.0, 0.8), (-1.05, 2.5, 1.6), (-0.45, 3.0, 0.7)], vec![(-2.6, 2.6, 1.0), (-1.55, 2.6, 1.2), (-0.5, 2.6, 1.0)]) {
        let d = v(a.cos(), a.sin(), 0.0);
        let p = c + d * 1.0 - UP * 0.35;
        let e = c + d * long + UP * (up - 0.5);
        o.push(add(curve(&[p, mix(p, e, 0.55) + UP * 0.35, e], &[0.46, r, r]), 0.12));
        o.push(add(Ellipsoid(e, v(1.0, 1.0, 1.45) * cfg.pick(0.42, 0.58), basis(d + UP * 0.2, UP)), 0.08));
    }
    o
}

/// Clay shaft with the fire showing at its mouth and in the tapping arch, slag run out before it.
fn furnace(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(KILN.0, KILN.1, 0.0), rot(0.0, 0.0, 38.0), 1.0);
    let wall = |z: f64| interp(z, &[(0.0, 3.35), (2.5, 3.1), (5.5, 2.45), (8.2, 1.9), (9.6, 1.95)]);
    let mut o = vec![];
    // built up of rolls of clay
    let n = cfg.choose(9, 7);
    for i in 0..n {
        let (z0, z1) = (9.6 * i as f64 / n as f64, 9.6 * (i + 1) as f64 / n as f64);
        let lean = 0.1 * (1.7 * i as f64).sin();
        o.push(add(l.disc([lean, 0.0, z0 - 0.3], [lean, 0.0, z1], wall(z0) + 0.05, wall(z1) + 0.12, 0.3), 0.16));
    }
    o.push(add(hoop(l.p(0.0, 0.0, 9.6), UP, 1.7, 0.52), 0.12));
    o.push(sub(l.cone([0.0, 0.0, 9.3], [0.0, 0.0, 11.0], 1.15, 1.4), 0.12));
    for (i, a) in round(cfg.choose(5, 3), 0.4).enumerate() {
        let lean = v((a + 1.2).cos(), (a + 1.2).sin(), 0.0) * 0.5;
        o.push(tongue(cfg, l.p(0.62 * a.cos(), 0.62 * a.sin(), 8.6), lean, 3.4 + 0.7 * (i % 2) as f64, 0.62));
    }
    o.push(tongue(cfg, l.p(0.0, 0.0, 8.5), v(0.4, -0.2, 0.0), 5.4, 0.8));
    // tapping arch with coals and a tongue of slag
    o.push(sub(union![0.3; l.ell([0.0, -3.1, 1.2], [1.2, 1.5, 1.3]), l.ell([0.0, -3.1, 0.6], [1.25, 1.5, 0.9])], 0.12));
    let arch: Vec<[f64; 3]> = linspace(-100.0, 100.0, 11).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [1.5 * s, -2.95 + 0.12 * c, 1.15 + 1.6 * c] }).collect();
    o.push(add(l.tube(&arch, &[cfg.pick(0.42, 0.52)]), 0.1));
    for (x, y, z, r) in [(-0.6, -2.2, 0.75, 0.62), (0.55, -2.15, 0.8, 0.66), (0.0, -1.95, 1.4, 0.62)] {
        o.push(add(Ellipsoid(l.p(x, y, z), v(r, 0.9 * r, 0.8 * r), rot(30.0 * x, 20.0, 50.0 * x)), 0.05));
    }
    o.push(add(l.tube(&[[0.0, -2.2, 0.45], [0.2, -3.6, 0.5], [0.5, -4.6, 0.4]], &[0.75, 0.62, 0.7]), 0.12));
    // cracks from the heat, prints of her fingers
    if !cfg.fdm {
        for (a, z) in [(-50.0f64, 5.2), (48.0, 6.8), (118.0, 4.4), (-120.0, 6.0), (170.0, 7.0)] {
            let q = |da: f64, z: f64| { let (s, c) = (a + da).to_radians().sin_cos(); let r = wall(z) + 0.12; [r * s, -r * c, z] };
            o.push(sub(l.tube(&[q(0.0, z), q(7.0, z - 0.8), q(1.0, z - 1.5), q(9.0, z - 2.4)], &[0.15, 0.12, 0.07]), 0.04));
        }
        for i in 0..4 {
            let a = (12.0 + 11.0 * f64::from(i)).to_radians();
            o.push(sub(l.ell([2.78 * a.sin(), -2.78 * a.cos(), 4.75 + 0.1 * f64::from(i)], [0.24, 0.24, 0.42]), 0.08));
        }
    }
    o
}

/// Basket of bog ore and lumps that have fallen out.
fn ore(cfg: &Cfg) -> Vec<Op> {
    let b = at(8.2, 2.3, MUD - 0.15);
    let mut o = basket(cfg, b, 1.85, 2.5);
    let lump = |c: V3, r: f64, seed: u64| add(boulder(c, v(1.0, 0.9, 0.8) * r, rot(17.0 * seed as f64, 0.0, 41.0 * seed as f64), seed), 0.05);
    for (i, (x, y, z, r)) in [(-0.7, -0.6, 2.2, 1.0), (0.75, -0.35, 2.3, 0.95), (-0.1, 0.8, 2.25, 1.05), (0.05, 0.0, 3.0, 0.95)].into_iter().enumerate() {
        o.push(lump(b + v(x, y, z), r, i as u64 + 3));
    }
    for (i, (x, y, r)) in [(6.4, -1.2, 0.95), (9.3, -1.2, 0.75), (6.6, 6.6, 1.05), (-5.6, -6.6, 1.0), (-7.0, -5.4, 0.75)].into_iter().enumerate() {
        o.push(lump(at(x, y, MUD + 0.25 * r), r, i as u64 + 11));
    }
    o
}

fn frog(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(FROG.0, FROG.1, POOL), rot(0.0, 0.0, 24.0), 1.0);
    let r = cfg.pick(0.34, 0.48);
    let mut o = vec![
        add(union![0.4; l.ell([0.0, 0.9, 0.2], [1.35, 1.6, 0.85]), l.ell([0.0, -0.7, 0.4], [1.25, 1.15, 0.72])], 0.08),
        sub(l.tube(&[[-1.2, -0.75, 0.42], [-0.6, -1.62, 0.3], [0.6, -1.62, 0.3], [1.2, -0.75, 0.42]], &[cfg.pick(0.1, 0.15)]), 0.04), // mouth, corners down
    ];
    for s in SIDES {
        o.push(add(l.sphere([s * 0.68, -0.75, 1.0], 0.52), 0.12));
        o.push(sub(l.tube(&[[s * 0.4, -1.22, 0.92], [s * 0.72, -1.27, 0.8], [s * 1.08, -1.05, 0.92]], &[cfg.pick(0.11, 0.16)]), 0.03)); // eyes shut
        o.push(add(l.tube(&[[s * 1.1, 0.5, 0.1], [s * 1.85, 0.0, 0.9], [s * 1.0, 0.1, 1.45], [s * 0.5, 0.05, 1.42]], &[0.42, r, r]), 0.08));
        for y in cfg.choose(vec![-0.5, -0.1, 0.3], vec![-0.15]) {
            o.push(add(l.cone([s * 0.6, 0.05, 1.42], [s * 0.12, y - 0.05, 1.5], r * 0.85, r * 0.9), 0.05));
        }
    }
    o
}

// ---------------------------------------------------------------- the smith

fn folds(a: f64, z: f64) -> f64 {
    0.055 * (-z).clamp(0.0, 7.0) * (7.0 * a + 0.8 * (2.0 * a).sin()).cos()
}

fn skirt(grow: f64) -> Gown<fn(f64, f64) -> f64> {
    let rows = [[-7.0, 4.0, 3.75, 0.0, -0.1], [-4.0, 3.65, 3.3, 0.0, -0.05], [-1.2, 3.2, 2.75, 0.0, 0.0], [0.6, 2.7, 2.3, 0.0, 0.0], [1.7, 2.35, 2.0, 0.0, -0.15]];
    Gown { rows: rows.map(|r| [r[0], r[1] + grow, r[2] + grow, r[3], r[4]]).to_vec(), folds, frame: pelvis() }
}

fn bodice(grow: f64) -> Gown<fn(f64, f64) -> f64> {
    let rows = [[-0.6, 2.75, 2.35, 0.0, 0.0], [1.4, 2.35, 2.0, 0.0, 0.0], [3.4, 2.65, 2.15, 0.0, 0.0], [5.3, 2.9, 2.2, 0.0, 0.05], [6.8, 2.7, 1.8, 0.0, 0.15], [8.2, 1.5, 1.35, 0.0, 0.15]];
    Gown { rows: rows.map(|r| [r[0], r[1] + grow, r[2] + grow, r[3], r[4]]).to_vec(), folds, frame: trunk() }
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let (p, t) = (pelvis(), trunk());
    let mut o = Vec::new();
    for (s, y) in [(-1.0, 1.3), (1.0, -1.3)] {
        // legs apart under the skirt, heavy boots
        let a = p.p(1.9 * s, y, MUD + 1.25 - 10.2);
        o.push(add(Cone(p.p(1.4 * s, 0.4 * y, -4.0), a, 1.45, 1.15), 0.2));
        o.push(add(hoop(a + UP * 1.5, UP, 1.15, cfg.pick(0.34, 0.45)), 0.08));
        o.extend(shoe(a, p.dir(0.3 * s, -1.0, 0.0), 1.1));
    }
    let hem = skirt(0.0).band(-180.0, 180.0, -6.75, 0.0, cfg.pick(0.36, 0.48));
    o.push(add(skirt(0.0), 0.15));
    o.push(add(hem, 0.1));
    o.push(add(union![0.8; bodice(0.0), t.cone([-2.6, 0.1, 6.9], [2.6, 0.1, 6.9], 1.45, 1.45)], 0.3));
    for s in SIDES {
        o.push(add(t.ell([s * 1.05, -1.45, 5.2], [1.2, 1.0, 1.1]), 0.5));
    }
    // leather apron: skirt and bib, burned through along its edge
    let th = cfg.pick(0.32, 0.42);
    let mut low = skirt(th);
    low.rows[0] = [-6.0, 3.9 + th, 3.6 + th, 0.0, -0.08];
    o.extend(apron(cfg, low, &[(-6.0, 2.55), (-2.0, 2.35), (1.7, 1.75)]));
    let mut bib = bodice(th);
    bib.rows.truncate(4);
    o.extend(apron(cfg, bib, &[(-0.6, 1.75), (2.5, 1.65), (5.3, 1.25)]));
    let g = skirt(th);
    for (a, z, r) in [(-30.0, -5.9, 0.75), (9.0, -6.1, 0.6), (30.0, -4.3, 0.42), (-12.0, -3.4, 0.36), (17.0, -2.1, 0.3)] {
        let (q, n) = g.on(a, z, 0.12);
        // only as deep as the leather
        o.push(sub(Ellipsoid(q, v(r, r * 1.15, th + 0.12), basis(n, UP)), 0.05));
        if !cfg.fdm {
            for b in round(7, 0.3) {
                let m = basis(n, UP);
                o.push(sub(Sphere(q + (m.0[0] * b.cos() + m.0[1] * b.sin()) * (1.05 * r), 0.17), 0.03)); // charred rim
            }
        }
    }
    let r = cfg.pick(0.38, 0.5);
    o.push(add(bodice(th).band(-180.0, 180.0, 0.4, 0.05, r), 0.08)); // strings, knotted at the back
    let k = bodice(th).on(180.0, 0.4, 0.5).0;
    o.push(add(Sphere(k, 0.62), 0.08));
    for s in SIDES {
        o.push(add(curve(&[k, k + t.dir(0.95 * s, 0.35, 0.3), k + t.dir(1.25 * s, 0.25, -0.45), k], &[r]), 0.05));
        o.push(add(curve(&[k, k + t.dir(0.4 * s, 0.35, -1.2), k + t.dir(0.7 * s, 0.6, -2.3)], &[r]), 0.06));
        // straps of the bib round the neck
        o.push(add(t.tube(&[[1.15 * s, -2.25, 5.0], [1.45 * s, -1.65, 6.7], [1.3 * s, -0.2, 7.95], [0.6 * s, 1.35, 7.9], [0.0, 1.55, 7.8]], &[r]), 0.12));
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let (hc, h, head, blow) = hammer_line();
    let (tc, d) = tongs_line();
    let r = cfg.r_haft(0.48);
    let side = blow.cross(h).unit();
    let mut o = vec![
        add(Cone(hc - h * 1.8, head + h * 0.9, r, r), 0.05),
        add(Sphere(hc - h * 1.85, r * 1.35), 0.1),
        // square head, its face spread by use
        add(crate::sdf::Cuboid(head, v(0.88, 0.88, 1.65), 0.16, basis(blow, h)), 0.05),
        add(crate::sdf::Cuboid(head + blow * 1.55, v(1.05, 1.05, 0.28), 0.16, basis(blow, h)), 0.12),
    ];
    // tongs: two reins that cross at the pivot, jaws round the bloom
    let across = d.cross(UP).unit();
    let rein = cfg.pick(0.36, 0.48);
    let b = bloom();
    for s in SIDES {
        let q = |x: f64, w: f64| b + d * x + across * (w * s);
        o.push(add(curve(&[q(-0.35, 1.3), q(0.7, 1.45), q(1.7, 0.75), q(2.4, 0.0), q(3.3, -0.4), q(4.6, -0.42), q(8.0, -0.5)], &[rein, rein + 0.05, rein, rein, rein, rein]), 0.05));
        o.push(add(Sphere(q(8.0, -0.5), rein + 0.14), 0.05));
    }
    o.push(add(Cone(b + d * 2.4 - d.cross(across) * 0.55, b + d * 2.4 + d.cross(across) * 0.55, 0.55, 0.55), 0.05));
    for (s, c, axis, rh, pole) in [(-1.0, hc, h * -1.0, r, v(-1.0, 0.5, -0.5)), (1.0, tc, d * -1.0, 0.42 + rein * 0.7, v(1.0, 0.5, -0.4))] {
        let sh = t.p(s * 3.0, 0.1, 6.9);
        let (ops, e, w) = rod_arm(cfg, s, sh, c, axis, rh, pole, ARM);
        o.extend(ops);
        // clay up to the middle of the forearm, cracked where it has dried, running in drops
        let f = (w - e).unit();
        let m = basis(f, UP);
        o.push(add(Cone(mix(e, w, 0.42), mix(e, w, 0.97), 0.98, 0.84), 0.06));
        for (i, a) in round(cfg.choose(7, 4), 0.4).enumerate() {
            let u = m.0[0] * a.cos() + m.0[1] * a.sin();
            let long = [0.9, 0.45, 1.2, 0.6, 0.3, 1.0, 0.5][i];
            let p = mix(e, w, 0.42) + u * 0.62;
            o.push(add(Cone(p, p - f * long, 0.42, 0.36), 0.08));
        }
        if !cfg.fdm {
            for (a, u) in [(0.3f64, 0.5), (1.7, 0.62), (2.9, 0.52), (4.2, 0.66), (5.4, 0.5)] {
                let q = |da: f64, x: f64| mix(e, w, x) + (m.0[0] * (a + da).cos() + m.0[1] * (a + da).sin()) * (1.0 - 0.14 * (x - 0.42) / 0.55);
                o.push(sub(curve(&[q(0.0, u), q(0.35, u + 0.12), q(0.0, u + 0.24)], &[0.1]), 0.03));
            }
        }
    }
    o.push(add(Cone(head - side * 0.95, head + side * 0.95, cfg.pick(0.3, 0.4), cfg.pick(0.3, 0.4)), 0.04)); // wedge pin
    o
}

/// Teeth set, one eye on the bloom, soot on the cheek; a cloth over her hair, tied behind, a plait down her back.
fn head(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let mut o = vec![add(Cone(t.p(0.0, 0.1, 7.6), l.p(0.0, 0.35, -1.0), 1.2, 1.15), 0.35)];
    o.extend(woman(cfg, &l, &Woman {
        look: (0.02, -0.15),
        brows: [0.0, 0.05],
        nose: (0.55, 0.36),
        broad: 1.06,
        mouth: [[-0.7, -1.72, -1.3], [-0.25, -2.08, -1.36], [0.25, -2.08, -1.38], [0.62, -1.8, -1.5]],
    }));
    let r = cfg.pick(0.36, 0.48);
    o.push(add(l.ell([0.0, 0.62, 0.72], [2.1, 2.05, 1.95]), 0.1));
    for s in SIDES {
        o.push(add(l.tube(&[[0.0, -1.5, 1.6], [s * 1.0, -1.25, 1.5], [s * 1.8, -0.3, 0.95], [s * 1.98, 0.7, 0.15], [s * 1.2, 2.1, -0.7], [0.0, 2.6, -0.95]], &[r]), 0.1));
        // ends of the cloth, blown back
        o.push(add(l.tube(&[[0.0, 2.65, -0.95], [s * 0.7, 3.2, -0.8], [s * 1.25, 3.7, -1.35]], &[r, 0.48, cfg.pick(0.36, 0.5)]), 0.08));
        o.push(add(l.ell([s * 1.82, 0.1, -0.35], [cfg.pick(0.3, 0.42), 0.45, 0.65]), 0.1)); // ear
    }
    o.push(add(l.sphere([0.0, 2.65, -0.95], 0.6), 0.08));
    let line = [l.p(0.0, 2.2, -1.2), t.p(0.1, 2.5, 7.4), t.p(0.35, 2.75, 5.2), t.p(0.5, 2.65, 3.2)];
    o.extend(plait(cfg, &line, t.dir(0.0, 1.0, 0.0), 0.95));
    if !cfg.fdm {
        // clay wiped across the cheek
        for z in [-0.75, -0.98] {
            o.push(add(l.tube(&[[0.75, -1.98, z], [1.25, -1.72, z + 0.1], [1.55, -1.3, z + 0.25]], &[0.13, 0.16, 0.1]), 0.05));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const PUDDLE: &[[f64; 4]] = &[[FROG.0 - 0.1, FROG.1, 3.5, 3.0]];
    let mut ops = vec![mire(cfg, DIAM, 1798, PUDDLE, &[FROG])];
    ops.extend(furnace(cfg));
    ops.extend(ore(cfg));
    ops.extend(frog(cfg));
    ops.extend(clothes(cfg));
    ops.extend(anvil(cfg));
    ops.extend(iron(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    let crown = head_frame().p(0.0, 0.5, 2.65)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.112), DIAM)?, &[("crown", crown)])
}
