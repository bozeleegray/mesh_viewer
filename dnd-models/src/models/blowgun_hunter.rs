//! Blowgun Hunter (#1830), wood elf, Medium NPC, 25 mm base: cheeks full, the blowgun at her lips, she does not move a muscle.
//! So a tree frog has settled on the muzzle, and the snake that is after the frog takes the way over her foot.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::faces::{pointed_ears, woman, Woman};
use crate::kits::folk::*;
use crate::kits::forest_folk::*;
use crate::kits::jungle_folk::{broad_leaf, buttress, lashing};
use crate::kits::place::facing;
use crate::kits::rustic::Hold;
use crate::kits::serpent::Serpent;
use crate::kits::steppe_folk::{turf, TURF};
use crate::kits::temple_folk::{bare_arm, bare_leg, feather, sandal};
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;

/// She stands at the back and aims across the base, to the front and her right.
fn body() -> Body {
    Body::new(at(3.4, 4.9, TURF - 0.05), rot(0.0, 0.0, -25.0), rot(-5.0, 0.0, 6.0), rot(-11.0, 0.0, 0.0), 1.0)
}
/// Mouthpiece and direction of the blowgun: level with the head.
fn gun() -> (V3, V3) {
    let l = body().head;
    (l.p(0.0, -2.0, -1.4), l.dir(0.0, -1.0, 0.0))
}
/// Length of the blowgun, and how far from the mouthpiece the frog sits.
const LONG: f64 = 14.4;
const FROG: f64 = 12.3;

// ---------------------------------------------------------------- base

/// The stump of a forest giant with its buttress roots, broad leaves, litter.
fn forest(cfg: &Cfg) -> Vec<Op> {
    let mut o = turf(cfg, DIAM, 1830, &[(0.6, -9.6), (10.4, 3.4)]);
    let (x, y) = (-7.0, 6.4);
    // broken off high up: long splinters round a hollow
    let trunk = [at(x, y, -0.4), at(x + 0.1, y - 0.1, 3.5), at(x, y, 7.5), at(x - 0.1, y + 0.1, 10.6)];
    o.push(root(cfg, &trunk, &[2.6, 2.15, 1.95, 1.9], 1831));
    for (i, a) in round(cfg.choose(7, 5), 0.4).enumerate() {
        let h = [2.4, 1.2, 3.1, 1.6, 2.0, 0.9, 2.7][i];
        let q = at(x, y, 10.2) + v(a.cos(), a.sin(), 0.0) * 1.25;
        o.push(add(Cone(q, q + UP * h - v(a.cos(), a.sin(), 0.0) * 0.1, 0.75, cfg.pick(0.28, 0.48)), 0.15));
    }
    const RIDGE: &[(f64, f64)] = &[(0.0, 7.6), (0.15, 6.0), (0.35, 3.7), (0.6, 2.1), (0.85, 1.2), (1.0, 0.6)];
    const LOW: &[(f64, f64)] = &[(0.0, 5.6), (0.25, 3.6), (0.55, 1.9), (1.0, 0.6)];
    o.push(add(buttress(cfg, &[(x, y), (-8.3, 2.4), (-8.6, -1.6), (-6.9, -5.4), (-4.4, -7.6)], RIDGE, 0.85, 1832), 0.35));
    o.push(add(buttress(cfg, &[(x, y), (-3.8, 3.2), (-2.9, 0.2), (-3.6, -2.0)], LOW, 0.75, 1833), 0.35));
    o.push(add(buttress(cfg, &[(x, y), (-3.6, 7.6), (-0.6, 9.4), (1.6, 10.4)], LOW, 0.75, 1834), 0.35));
    // moss on the ridges, a creeper up the trunk
    for (p, r) in [(at(-8.3, 2.2, 3.4), v(0.95, 1.4, 0.5)), (at(-3.7, 2.9, 2.5), v(0.9, 1.1, 0.5))] {
        o.push(add(Ellipsoid(p, r, M3::ID), 0.3));
    }
    let climb: Vec<V3> = linspace(0.0, 1.0, 7).map(|t| { let (s, c) = (-2.3 + 2.9 * t).sin_cos(); at(x, y, 0.4 + 9.4 * t) + v(c, s, 0.0) * (2.55 - 0.6 * t) }).collect();
    let mid = at(x, y, 0.0);
    o.extend(ivy(cfg, &climb, move |p| (p - mid).with_z(0.4), 0.85));
    // two plants with broad leaves
    for (x, y, list) in [
        (7.9, -5.2, vec![(-150.0, 1.9, 4.4, 3.5), (-80.0, 1.6, 2.7, 3.0), (-15.0, 1.7, 3.8, 3.2), (75.0, 1.5, 5.2, 3.3), (165.0, 1.7, 3.0, 3.0)]),
        (8.6, 5.6, vec![(-60.0, 1.4, 3.2, 2.8), (20.0, 0.9, 4.6, 2.6), (95.0, 1.4, 3.6, 2.8)]),
    ] {
        let c = at(x, y, TURF - 0.3);
        o.push(add(Ellipsoid(c + UP * 0.2, v(0.95, 0.95, 0.6), M3::ID), 0.15));
        for (deg, out, h, len) in list {
            let (s, k) = f64::to_radians(deg).sin_cos();
            let e = v(k, s, 0.0);
            o.extend(broad_leaf(cfg, c + e * 0.3, c + e * out + UP * h, e + UP * 0.1, UP + e * 0.45, len));
        }
    }
    o.extend(litter(cfg, &[(-0.6, -5.8, 200.0), (3.0, -8.8, 20.0), (-1.6, -10.2, 100.0), (-9.6, -4.4, 280.0), (0.4, 7.2, 330.0)], 0.95));
    o
}

/// The snake, from its tail at her left over the instep to the head, which is up and has seen the frog.
fn snake(cfg: &Cfg) -> Vec<Op> {
    let b = body().stand;
    let way = [
        [6.4, 1.2, 0.35],
        [6.2, -0.6, 0.45],
        [4.8, -1.9, 0.5],
        [3.5, -2.0, 0.55],
        [2.4, -3.0, 1.05],
        [1.4, -3.45, 1.7],
        [0.3, -3.6, 1.15],
        [-0.9, -3.1, 0.5],
        [-2.0, -3.9, 0.5],
        [-2.3, -5.2, 0.6],
        [-1.7, -6.0, 1.5],
        [-1.6, -6.1, 2.9],
        [-1.75, -6.5, 4.0],
    ]
    .map(|q| b.p(q[0], q[1], q[2]));
    let line = spline(&way, 8);
    let n = line.len();
    let thin = cfg.r_haft(0.3);
    let radius: Vec<f64> = linspace(0.0, 1.0, n).map(|t| interp(t, &[(0.0, thin), (0.15, 0.5), (0.4, 0.68), (0.75, 0.62), (1.0, 0.46)]).max(thin)).collect();
    let end = line[n - 1];
    let away = b.dir(0.0, 1.0, 0.0);
    let mut o = vec![add(Serpent::new(cfg, line, radius, 0.1, move |t| UP + away * (3.0 * crate::geom::smoothstep(0.78, 0.9, t))), 0.0)];
    // head raised toward the muzzle
    let (a, d) = gun();
    let aim = (a + d * FROG - end).unit();
    let l = Local(end + aim * 0.25, facing(aim, UP + away * 0.6), 1.0);
    o.push(add(l.ell([0.0, 0.1, 0.05], [0.78, 0.8, 0.56]), 0.2));
    o.push(add(l.ell([0.0, -0.75, 0.0], [0.62, 0.85, 0.46]), 0.2));
    if !cfg.fdm {
        o.push(sub(l.tube(&[[-0.66, -0.2, -0.12], [-0.45, -1.1, -0.1], [0.0, -1.62, -0.08], [0.45, -1.1, -0.1], [0.66, -0.2, -0.12]], &[0.09]), 0.03));
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.5, -0.55, 0.26], cfg.pick(0.23, 0.32)), 0.03));
        // forked tongue
        o.push(add(l.tube(&[[0.0, -1.4, -0.05], [s * 0.05, -1.9, 0.0], [s * 0.35, -2.35, 0.15]], &[cfg.pick(0.24, 0.42)]), 0.04));
    }
    o
}

// ---------------------------------------------------------------- the hunter

/// The blowgun: mouthpiece, bindings, a strip of skin with a feather, and the guest on its end.
fn blowgun(cfg: &Cfg) -> Vec<Op> {
    let (a, d) = gun();
    let r = cfg.r_haft(0.48);
    let mut o = vec![
        add(rod(a, a + d * LONG, r), 0.04),
        add(Cone(a + d * 0.35, a + d * 1.0, r + 0.22, r + 0.1), 0.06),
        add(hoop(a + d * (LONG - 0.15), d, r, cfg.pick(0.28, 0.36)), 0.04),
        sub(rod(a + d * (LONG - 0.7), a + d * (LONG + 1.0), cfg.pick(0.27, 0.3)), 0.03),
    ];
    for t in [6.9, 9.4] {
        o.extend(lashing(cfg, a + d * t, d, r - 0.05, cfg.choose(3, 2)));
    }
    let q = a + d * 6.9 - UP * (r + 0.1);
    o.extend(feather(cfg, q + UP * 0.1, UP * -1.0 + d * 0.15, v(-0.4, -1.0, 0.0), 2.9, 0.58, d * 0.3));
    // it faces her: nothing here looks like danger
    let up = UP.perp(d);
    let l = Local(a + d * FROG + up * (r - 0.18), facing(-d, up), 0.82);
    o.extend(frog(cfg, &l));
    o
}

fn legs(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let mut o = Vec::new();
    // her weight is on the right leg, behind
    for (s, x, y, turn) in [(-1.0, -1.75, 1.5, -0.55), (1.0, 1.4, -2.3, 0.12)] {
        let foot = b.stand.p(x, y, 1.2);
        let hip = b.stand.p(1.15 * s, 0.1, 9.2);
        let fwd = b.stand.dir(turn, -1.0, 0.0);
        let (k, a) = two_bone(hip, foot, 4.4, 4.3, fwd);
        o.extend(bare_leg([hip, k, a], -fwd, 0.8));
        o.extend(sandal(cfg, a, fwd, UP, s, 0.95));
        // body paint: bands and a row of points round the thigh, a band under the knee
        let t = cfg.pick(0.2, 0.32);
        for (u, r) in [(0.6, 1.02), (0.78, 0.92)] {
            o.push(add(hoop(mix(hip, k, u), k - hip, r, t), 0.05));
        }
        o.push(add(hoop(mix(k, a, 0.16), a - k, 0.83, t), 0.05));
        if !cfg.fdm {
            let m = basis(k - hip, fwd);
            for g in round(8, 0.2) {
                o.push(add(Sphere(mix(hip, k, 0.69) + (m.0[0] * g.sin() + m.0[1] * g.cos()) * 0.98, 0.24), 0.05));
            }
        }
    }
    o
}

fn skirt() -> Cloth {
    let rows = vec![[6.3, 2.75, 2.3, 0.0, 0.0], [8.0, 2.45, 2.0, 0.0, 0.05], [9.9, 2.05, 1.65, 0.0, 0.05]];
    Gown { rows, folds: smooth, frame: body().stand }
}

fn cape() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.17 * ((14.0 - z) / 7.0).clamp(0.0, 1.0) * (7.0 * a).cos()
    }
    let rows = vec![
        [4.6, 3.7, 3.1, 0.0, 0.75],
        [9.0, 3.3, 2.7, 0.0, 0.65],
        [13.0, 3.1, 2.35, 0.0, 0.45],
        [15.3, 2.95, 1.95, 0.0, 0.35],
        [16.4, 2.0, 1.6, 0.0, 0.3],
        [17.3, 1.45, 1.4, 0.0, 0.2],
    ];
    Gown { rows, folds, frame: body().trunk }
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let (k, j) = (skirt(), b.jerkin(0.86, 0.05));
    let mut late = Vec::new();
    // short skirt of leaves
    for (z, n, da) in cfg.choose(vec![(7.0, 13, 0.0), (8.5, 12, 14.0)], vec![(7.6, 9, 0.0)]) {
        late.extend(leaves(cfg, &k, z, (da, 360.0 - 360.0 / n as f64 + da), n, cfg.pick(1.05, 1.35)));
    }
    late.push(add(j.band(-180.0, 180.0, 9.8, 0.1, cfg.pick(0.42, 0.52)), 0.06));
    // hem and lacing of the top
    late.push(add(j.band(-180.0, 180.0, 12.2, 0.05, cfg.pick(0.28, 0.42)), 0.05));
    late.push(add(curve(&j.line(&[(-38.0, 15.8), (-14.0, 14.3), (0.0, 13.9), (14.0, 14.3), (38.0, 15.8)], 0.05), &[cfg.pick(0.28, 0.42)]), 0.05));
    // necklace with a claw
    for a in linspace(-70.0, 70.0, cfg.choose(9, 5)) {
        late.push(add(Sphere(j.on(a, 16.2 - 0.9 * a.to_radians().cos(), 0.08).0, cfg.pick(0.27, 0.42)), 0.04));
    }
    let (p, n) = j.on(0.0, 15.1, 0.1);
    late.push(add(curve(&[p, p - UP * 0.7 + n * 0.1, p - UP * 1.3 - n * 0.05], &[0.4, 0.38, cfg.pick(0.24, 0.42)]), 0.05));
    late.extend(quiver(cfg, &j));
    late.extend(gourd(cfg, &j));
    let mut o = vec![add(k, 0.15), add(j, 0.2), b.neck(0.95)];
    o.extend(cloak(cfg, cape, &[(4.6, 112.0), (10.0, 102.0), (14.0, 84.0), (16.2, 56.0), (17.3, 34.0)]));
    let c = cape();
    for (i, z) in cfg.choose(vec![5.9, 7.5, 9.1, 10.7, 12.3, 13.9, 15.4], vec![6.4, 8.8, 11.2, 13.6, 15.4]).into_iter().enumerate() {
        let a = 116.0 - 3.4 * (z - 5.9) + if i % 2 == 0 { 0.0 } else { 9.0 };
        o.extend(leaves(cfg, &c, z, (a, 360.0 - a), cfg.choose(8, 5), cfg.pick(1.15, 1.5)));
    }
    o.extend(late);
    o
}

/// Dart pouch at her left hip: a quiver of bark, the darts in it with tufts of down at their ends.
fn quiver(cfg: &Cfg, j: &Cloth) -> Vec<Op> {
    let (p, n) = j.on(66.0, 9.6, 0.75);
    let l = Local(p, basis(UP + n * 0.18, n), 1.0);
    let mut o = vec![add(l.disc([0.0, 0.0, -3.1], [0.0, 0.0, 0.7], 0.72, 0.86, 0.15), 0.08)];
    for z in [-2.6, 0.35] {
        o.push(add(hoop(l.p(0.0, 0.0, z), l.dir(0.0, 0.0, 1.0), 0.8, cfg.pick(0.26, 0.38)), 0.05));
    }
    for a in round(cfg.choose(4, 3), 0.5) {
        let (s, c) = a.sin_cos();
        let q = [0.5 * s, 0.5 * c, 1.9 + 0.35 * (2.0 * a).sin()];
        let r = cfg.pick(0.3, 0.42);
        o.push(add(l.cone([0.3 * s, 0.3 * c, 0.2], q, r, r), 0.05));
        o.push(add(l.sphere(q, cfg.pick(0.42, 0.5)), 0.05));
    }
    o
}

/// Poison gourd at her right hip, stoppered, a skull's grin scratched into it.
fn gourd(cfg: &Cfg, j: &Cloth) -> Vec<Op> {
    let (p, n) = j.on(-62.0, 9.7, 0.55);
    let c = p + n * 0.55 - UP * 2.3;
    let l = Local(c, facing(n, UP), 1.0);
    let mut o = vec![
        add(union![0.4; Sphere(c, 0.95), Sphere(c + UP * 1.15, 0.56)], 0.06),
        add(rod(c + UP * 1.4, p + n * 0.3, cfg.r_haft(0.42)), 0.08),
        add(rod(c + UP * 1.9 - n * 0.1, c + UP * 1.9 + n * 0.55, cfg.pick(0.3, 0.42)), 0.05),
    ];
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            o.push(sub(l.sphere([s * 0.32, -0.93, 0.18], 0.2), 0.04));
        }
        o.push(sub(l.tube(&[[-0.45, -0.88, -0.28], [0.0, -0.96, -0.38], [0.45, -0.88, -0.28]], &[0.09]), 0.03));
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = body().head;
    let who = Woman {
        look: (0.0, 0.0),
        brows: [0.12, 0.3],
        nose: (0.42, 0.24),
        broad: 0.96,
        mouth: [[-0.3, -2.1, -1.32], [-0.1, -2.15, -1.34], [0.1, -2.15, -1.34], [0.3, -2.1, -1.32]],
    };
    let mut o = woman(cfg, &l, &who);
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 1.02, -1.38, -1.2], 0.8), 0.22)); // cheeks, blown up
        if !cfg.fdm {
            // paint: two stripes over the cheekbone
            for (z, e) in [(-0.62, 0.16), (-1.05, 0.1)] {
                o.push(add(l.tube(&[[s * 0.75, -2.02, z - 0.12], [s * 1.2, -1.98, z], [s * 1.68, -1.42, z + e]], &[0.17]), 0.05));
            }
        }
    }
    o.push(add(hoop(l.p(0.0, -2.2, -1.4), l.dir(0.0, -1.0, 0.0), cfg.pick(0.5, 0.56), cfg.pick(0.24, 0.32)), 0.12)); // lips
    o.extend(pointed_ears(cfg, &l, [2.0, 0.9, 0.85]));
    // circlet of twisted vine with leaves standing up at the side
    let ring: Vec<V3> = linspace(0.0, 360.0, 15).map(|a| { let (s, c) = a.to_radians().sin_cos(); l.p(2.02 * s, 0.35 - 2.2 * c, 1.05 + 0.2 * c) }).collect();
    o.push(add(curve(&ring, &[cfg.pick(0.32, 0.45)]), 0.08));
    for (x, z, len) in cfg.choose(vec![(-0.35, 1.0, 2.6), (-0.8, 0.8, 2.3)], vec![(-0.55, 0.9, 2.5)]) {
        o.extend(feather(cfg, l.p(-1.75, 0.7, 1.0), l.dir(x, 0.45, z), l.dir(-0.7, -1.0, 0.0), len, 0.55, l.dir(0.0, 1.0, 0.0) * 0.4));
    }
    // plait down the back, over the cape
    let c = cape();
    let on = |z: f64, out: f64| c.on(176.0, z, out).0;
    let hair = [l.p(0.0, 2.0, 0.2), l.p(0.0, 2.75, -1.6), on(14.6, 0.75), on(12.4, 0.7), on(10.0, 0.7)];
    o.extend(plait(cfg, &hair, body().stand.dir(0.0, 1.0, 0.0), 0.85));
    o
}

/// Both hands close to the mouth, as the weapon wants it.
fn arms(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let (a, d) = gun();
    let bare: Sleeve = |c, x| bare_arm(c, x, 0.92, 0.45);
    let mut o = Vec::new();
    for (s, t) in [(1.0, 2.1), (-1.0, 4.7)] {
        let sh = b.shoulder(s);
        let c = a + d * t;
        let hold = Hold { c, axis: d, rh: cfg.r_haft(0.48), out: UP * -1.0 + b.trunk.dir(0.55 * s, 0.0, 0.0), thumb: -1.0 };
        let (p, e, _) = holding(cfg, sh, hold, b.trunk.dir(0.9 * s, 0.1, -1.0), bare);
        o.extend(p);
        // painted rings on the upper arm
        for u in cfg.choose(vec![0.5, 0.68], vec![0.6]) {
            o.push(add(hoop(mix(sh, e, u), e - sh, 0.92, cfg.pick(0.2, 0.36)), 0.05));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = forest(cfg);
    ops.extend(legs(cfg));
    ops.extend(clothes(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    ops.extend(blowgun(cfg));
    ops.extend(snake(cfg));
    // a snail on the ridge of the front root
    let l = Local(at(-8.5, -0.6, 3.0), rot(12.0, 0.0, 10.0), 1.0);
    ops.push(add(l.ell([0.0, 0.0, 0.05], [0.42, 1.15, 0.36]), 0.1));
    ops.push(add(Disc(l.p(-0.42, 0.25, 0.8), l.p(0.42, 0.25, 0.8), 0.78, 0.3), 0.08));
    for s in [-1.0, 1.0] {
        ops.push(add(l.cone([s * 0.16, -0.85, 0.2], [s * 0.34, -1.25, 0.9], cfg.pick(0.24, 0.4), cfg.pick(0.24, 0.4)), 0.04));
    }
    if !cfg.fdm {
        let coil: Vec<[f64; 3]> = linspace(0.0, 1.8 * TAU, 20).map(|a| [-0.45, 0.25 + 0.052 * a * a.cos(), 0.8 + 0.052 * a * a.sin()]).collect();
        ops.push(sub(l.tube(&coil, &[0.1]), 0.03));
    }
    let crown = body().head.p(0.0, 0.05, 2.3)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
