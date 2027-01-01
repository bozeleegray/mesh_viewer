//! Terrace Farmer (#1782), human, Medium NPC, 25 mm base: she carries the harvest up the terraces by a strap round her forehead
//! and does not know why the basket gets no lighter to look after: a guinea pig rides on the potatoes and eats, and has
//! dropped one to its mate below.
use crate::bases::base_dims;
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::arctic::coat;
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::rustic::basket_in;
use crate::kits::sculpt::courses;
use crate::kits::steppe_folk::{sash, sleeve};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Soil of the lower and of the upper terrace over the base top.
const LOW: f64 = 0.6;
const HIGH: f64 = 3.3;
/// The upper terrace lies beyond these two edges.
const WALL_X: f64 = 1.6;
const WALL_Y: f64 = -6.3;
/// Basket: radius at the foot, height, widening.
const LOAD: (f64, f64, f64) = (2.5, 8.2, 0.12);

// ---------------------------------------------------------------- frames

/// The climber's own axes: -Y uphill, x > 0 her left. She walks toward the front right of the base.
fn scene() -> Local {
    Local(at(0.0, 0.0, 0.0), rot(0.0, 0.0, 48.0), 1.0)
}
fn on(q: [f64; 3]) -> V3 {
    scene().p(q[0], q[1], q[2])
}
/// Trunk from the pelvis up, bent under the load.
fn trunk() -> Local {
    Local(on([0.0, -0.3, 9.8]), scene().r * rot(30.0, 0.0, 0.0), 1.0)
}
/// Head pressed into the strap, turned toward the viewer.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.4, 11.0), scene().r * rot(0.0, 0.0, -14.0) * rot(10.0, 0.0, 0.0), 1.04)
}
/// The basket on her back, its foot at the origin.
fn load() -> Local {
    Local(trunk().p(0.0, 5.1, -0.5), trunk().r, 1.0)
}
/// The strap on one side: at the temple, in the fist, at the basket.
fn strap(s: f64) -> [V3; 3] {
    let temple = head_frame().p(s * 2.05, -0.1, 1.15);
    let (r, _, flare) = LOAD;
    let end = load().p(s * (r + 6.0 * flare + 0.1), -0.6, 6.0);
    [temple, mix(temple, end, 0.24) + scene().dir(s, 0.0, 0.0) * 0.4, end]
}

// ---------------------------------------------------------------- base

/// Lower terrace, and the upper one behind its dry-stone wall with furrows on top.
fn terraces(cfg: &Cfg) -> Vec<Op> {
    let r_top = base_dims(DIAM).2;
    let (big, small) = (Noise2::new(2.6, 1782), Noise2::new(0.7, 1783));
    let fine = cfg.pick(0.09, 0.03);
    let low = ground(r_top, 1.3, move |x, y| LOW + 0.15 * big.at(x, y) + fine * small.at(x, y));
    let (big, small) = (Noise2::new(2.2, 1784), Noise2::new(0.7, 1785));
    let foot = on([1.3, -4.6, 0.0]);
    let high = move |p: V3| {
        let (x, y, z) = (p[0], p[1], p[2] - H);
        let (dx, dy, dr) = (WALL_X - x, WALL_Y - y, x.hypot(y) - 11.2);
        // along the wall
        let u = if dr > dx.max(dy) { 11.0 * y.atan2(x) } else if dx > dy { y } else { x };
        let side = smax(smax(dx, dy, 0.8), dr, 0.4) - courses(u, z, 1.05, 2.0);
        // furrows, trodden flat under her foot
        let flat = 1.0 - (-(p - foot).dot(v(p[0] - foot[0], p[1] - foot[1], 0.0)) / 6.0).exp();
        let soil = 0.26 * flat * (TAU * (y + 0.25 * x) / 2.9).cos() + 0.1 * big.at(x, y) + fine * small.at(x, y);
        smax(side, z - HIGH - soil, 0.25) * 0.7
    };
    let mut o = vec![low, add(Func(high, at(WALL_X - 0.7, WALL_Y - 0.7, -0.6), at(11.7, 11.7, HIGH + 0.8)), 0.08)];
    // stones that stick out of the wall as steps
    for (x, y, z) in [(1.0, -4.9, 1.25), (1.1, 3.4, 1.9)] {
        o.push(add(Local(at(x, y, z), rot(0.0, 3.0, 6.0), 1.0).cuboid([0.0, 0.0, 0.0], [1.25, 0.95, 0.38], 0.2), 0.06));
    }
    // field stones
    for (i, (x, y, r)) in [(-9.2, -2.4, 0.95), (-7.7, -3.6, 0.6), (0.2, 9.9, 0.8)].into_iter().enumerate() {
        o.push(add(boulder(at(x, y, LOW + 0.3 * r), v(r * 1.2, r, 0.8 * r), rot(0.0, 0.0, 50.0 * i as f64), 1790 + i as u64), 0.08));
    }
    o
}

/// Potato plant: stems that lean apart, a large leaf at the end of each and two small ones halfway.
fn plant(cfg: &Cfg, p: V3, h: f64, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let r = cfg.pick(0.29, 0.48);
    let thick = cfg.pick(0.27, 0.5);
    let n = cfg.choose(6, 4);
    let mut o = vec![add(Ellipsoid(p, v(1.1, 1.1, 0.6), M3::ID), 0.3)];
    for a in round(n, rng.uniform(0.0, 1.0)) {
        let d = v(a.cos(), a.sin(), 0.0);
        let k = h * rng.uniform(0.8, 1.1);
        let (m, e) = (p + d * (0.35 * k) + UP * (0.65 * k), p + d * (0.75 * k) + UP * (0.95 * k));
        o.push(add(curve(&[p, m, e], &[r]), 0.12));
        let leaf = basis((UP + d * 0.5).unit(), d);
        o.push(add(Ellipsoid(e + d * 0.4, v(0.62, 0.95, thick), leaf), 0.06));
        let side = d.cross(UP);
        for s in cfg.choose(&SIDES[..], &[]) {
            o.push(add(Ellipsoid(m + side * (0.42 * s) + d * 0.1, v(0.48, 0.42, thick), leaf), 0.06));
        }
    }
    // the flower
    let top = p + UP * (h * 1.15);
    o.push(add(Cone(p, top, r, r), 0.1));
    o.push(add(Ellipsoid(top, v(0.55, 0.55, cfg.fdm_min(0.36, 0.5)), M3::ID), 0.05));
    o
}

/// Foot plow, left standing in the furrow: curved handle, a peg lashed on for the foot, a second grip.
fn foot_plow(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(7.2, 3.4, HIGH), rot(-5.0, 4.0, 0.0), 1.0);
    let r = cfg.r_haft(0.5);
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 0.3], [0.6, 0.34, 1.2], 0.15), 0.06),
        add(l.tube(&[[0.0, 0.0, 0.4], [0.0, 0.1, 3.5], [0.1, 0.3, 7.0], [0.5, 0.2, 9.8], [1.4, 0.0, 11.8]], &[r * 1.15, r, r, r, r * 1.1]), 0.06),
        add(l.cone([-1.35, -0.1, 2.5], [1.35, -0.1, 2.5], r * 0.9, r * 0.9), 0.05),
        add(l.tube(&[[0.05, 0.2, 5.4], [-0.9, 0.2, 5.9], [-1.4, 0.2, 7.2]], &[r * 0.9]), 0.08),
    ];
    for (y, z) in [(0.0, 1.7), (0.05, 3.1), (0.2, 5.0), (0.25, 5.9)] {
        o.push(add(hoop(l.p(0.0, y, z), l.dir(0.0, 0.0, 1.0), r + 0.06, cfg.pick(0.27, 0.4)), 0.04));
    }
    o
}

// ---------------------------------------------------------------- guinea pigs

/// Guinea pig in the frame l (feet at the origin, it faces -Y, 4 units long).
fn guinea_pig(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.35, 0.95], [1.08, 1.6, 1.0]), 0.1),
        add(l.ell([0.0, -1.2, 1.1], [0.82, 0.95, 0.8]), 0.3),
        add(l.ell([0.0, -1.95, 0.95], [0.46, 0.4, 0.44]), 0.2),
    ];
    for s in SIDES {
        o.push(add(l.ell_r([s * 0.74, -0.95, 1.62], [cfg.pick(0.27, 0.42), 0.42, 0.34], rot(0.0, s * 35.0, 0.0)), 0.06));
        for y in [-0.9, 1.2] {
            o.push(add(l.ell([s * 0.58, y - 0.2, 0.12], [0.34, 0.52, cfg.pick(0.25, 0.32)]), 0.08));
        }
        if !cfg.fdm {
            o.push(add(l.sphere([s * 0.64, -1.62, 1.32], 0.17), 0.02));
            o.push(sub(l.tube(&[[s * 0.75, -0.35, 1.72], [s * 0.95, 0.5, 1.6], [s * 0.7, 1.5, 1.4]], &[0.11]), 0.06));
        }
    }
    if !cfg.fdm {
        // parting between the whorls of the coat
        o.push(sub(l.tube(&[[0.0, -0.5, 1.95], [0.12, 0.3, 2.0], [0.0, 1.3, 1.7]], &[0.12]), 0.06));
        o.push(sub(l.cone([0.0, -2.34, 1.05], [0.0, -2.3, 0.8], 0.07, 0.07), 0.02));
    }
    o
}

/// Potato at c, turned at random.
fn potato(rng: &mut Rng, c: V3, s: f64) -> Op {
    let m = rot(rng.uniform(-40.0, 40.0), rng.uniform(-40.0, 40.0), rng.uniform(0.0, 180.0));
    add(Ellipsoid(c, v(1.05, 0.8, 0.75) * s, m), 0.04)
}

/// The mate on the lower terrace with the potato that fell down to it.
fn mate(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-5.6, -6.6, LOW), rot(0.0, 0.0, 58.0), 1.0);
    let mut o = guinea_pig(cfg, &l);
    let c = l.p(0.0, -2.85, 0.55);
    o.push(potato(&mut Rng::new(82), c, 1.0));
    // a bite out of it
    o.push(sub(Sphere(l.p(0.45, -2.75, 1.45), 0.42), 0.05));
    o
}

// ---------------------------------------------------------------- the farmer

fn basket_and_load(cfg: &Cfg) -> Vec<Op> {
    let l = load();
    let (r, h, flare) = LOAD;
    let mut o = basket_in(cfg, &l, r, h, flare);
    let mut rng = Rng::new(1782);
    o.push(add(l.ell([0.0, 0.0, h - 0.7], [r + 0.5, r + 0.5, 1.1]), 0.05));
    for a in round(cfg.choose(7, 6), 0.4) {
        o.push(potato(&mut rng, l.p(2.2 * a.cos(), 2.2 * a.sin(), h + 0.15), 1.0));
    }
    for a in round(3, 0.1) {
        o.push(potato(&mut rng, l.p(0.95 * a.cos(), 0.95 * a.sin(), h + 0.75), 1.05));
    }
    // haulm that still hangs on some of them, over the outer rim
    for (x, y) in [(1.9, 2.6), (-1.6, 2.8)] {
        let e = l.p(1.55 * x, 1.45 * y, h - 1.6);
        o.push(add(curve(&[l.p(0.7 * x, 0.7 * y, h + 0.6), l.p(1.25 * x, 1.2 * y, h + 0.7), e], &[cfg.pick(0.32, 0.48)]), 0.08));
        let d = l.dir(x, y, 0.0);
        o.push(add(Ellipsoid(e, v(0.6, cfg.pick(0.32, 0.45), 1.0), basis(l.dir(0.0, 0.0, 1.0), d)), 0.08));
    }
    // carrying cord round the basket
    o.push(add(hoop(l.p(0.0, 0.0, 6.0), l.dir(0.0, 0.0, 1.0), r + 6.0 * flare + 0.12, cfg.pick(0.38, 0.5)), 0.08));
    // the passenger sits level, whatever the basket does, a leaf in its mouth
    let g = Local(l.p(0.1, 0.0, h + 1.2), rot(0.0, 0.0, 14.0), 1.0);
    o.extend(guinea_pig(cfg, &g));
    o.push(add(g.tube(&[[0.1, -2.15, 0.8], [0.6, -2.55, 0.6], [1.15, -2.6, 0.15]], &[cfg.pick(0.27, 0.45)]), 0.05));
    o.push(add(g.ell_r([1.35, -2.6, -0.05], [0.7, cfg.pick(0.28, 0.42), 0.45], rot(0.0, 35.0, 0.0)), 0.06));
    o
}

/// Legs in ribbed woolen stockings; the skirts: the lower one longer, both lifted by the knee that climbs.
fn skirts(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let mut o = Vec::new();
    let mut knee = V3::splat(0.0);
    let hip = on([1.3, -0.4, 9.5]);
    for (h, foot, side) in [(on([-1.3, -0.3, 9.5]), on([-1.3, 2.4, LOW + 1.24]), -0.15), (hip, on([1.3, -4.0, HIGH + 1.24]), 0.12)] {
        let (k, a) = two_bone(h, foot, 4.35, 4.2, g.dir(side, -1.0, 0.25));
        o.push(add(union![0.4; Cone(h, k, 1.6, 1.3), Cone(k, a, 1.25, 0.92)], 0.2));
        if !cfg.fdm {
            for t in [0.4, 0.52, 0.64, 0.76] {
                o.push(sub(hoop(mix(k, a, t), a - k, 1.27 - 0.33 * t, 0.12), 0.05));
            }
        }
        o.extend(shoe(a, g.dir(side, -1.0, 0.0), 1.06));
        // sandal strap
        o.push(add(hoop(a + g.dir(0.0, -1.0, 0.0) * 0.55 + UP * 0.05, g.dir(0.0, -0.75, 0.6), 1.02, cfg.pick(0.27, 0.4)), 0.08));
        knee = k;
    }
    let p = Local(on([0.0, -0.4, 9.6]), g.r * rot(8.0, 0.0, 0.0), 1.0);
    let r = cfg.pick(0.32, 0.46);
    for (hem, wide) in [(-6.2, 0.0), (-4.4, 0.35)] {
        let skirt = Gown {
            rows: vec![[hem, 3.65 + wide, 3.55 + wide, 0.0, 0.5], [0.45 * hem, 3.3 + wide, 3.2 + wide, 0.0, 0.2], [0.6, 2.9 + 0.5 * wide, 2.5 + 0.5 * wide, 0.0, 0.0], [2.0, 2.7, 2.3, 0.0, 0.0]],
            folds: |a: f64, z: f64| 0.24 * (9.0 * a + 0.8 * (2.0 * a).sin()).cos() * ((0.8 - z) / 4.0).clamp(0.0, 1.0),
            frame: p,
        };
        let mut trim = vec![add(skirt.band(0.0, 360.0, hem + 0.25, 0.0, r), 0.08)];
        if wide > 0.0 {
            // woven border
            trim.push(add(skirt.band(0.0, 360.0, hem + 1.55, 0.0, cfg.pick(0.27, 0.4)), 0.06));
            if !cfg.fdm {
                let z: Vec<(f64, f64)> = (0..=60).map(|i| (6.0 * i as f64, hem + if i % 2 == 0 { 0.65 } else { 1.2 })).collect();
                trim.push(add(curve(&skirt.line(&z, 0.02), &[0.18]), 0.04));
            }
        }
        o.push(add(skirt, 0.3));
        // over the raised thigh, and hanging from the knee
        let drop = 0.55 * -hem;
        let end = knee + g.dir(0.0, 0.35, -1.0) * drop;
        let w = 1.75 + wide;
        o.push(add(union![0.8; Cone(hip, knee, w + 0.35, w), Cone(knee, end, w, w + 0.05)], 0.7));
        o.push(sub(Sphere(end + g.dir(0.0, 0.1, -1.0) * 1.5, w - 0.15), 0.15));
        o.push(add(hoop(end - UP * 0.5, g.dir(0.0, -0.35, 1.0), w - 0.1, r), 0.12));
        o.extend(trim);
    }
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let c = coat(t, -1.2, 0.1, -0.2);
    let mut o = vec![
        add(Cone(t.p(0.0, 0.3, 8.0), l.p(0.0, 0.4, -1.3), 1.45, 1.3), 0.4),
        add(t.cone([-2.6, 0.1, 6.9], [2.6, 0.1, 6.9], 1.45, 1.45), 0.5),
    ];
    let belt = sash(cfg, &c, -24.0);
    o.push(add(c, 0.3));
    o.extend(belt);
    for s in SIDES {
        let [_, fist, end] = strap(s);
        // the thumb is at the back
        o.extend(sleeve(cfg, s, t.p(s * 3.0, 0.1, 6.9), fist, (end - fist) * s, 0.42, scene().dir(s * 0.9, -0.5, -0.7), (4.5, 4.2)));
    }
    // carrying cloth round the shoulders, pinned on the breast
    let cloth = Gown {
        rows: vec![[3.9, 3.55, 2.95, 0.0, 0.0], [5.4, 3.6, 2.8, 0.0, 0.05], [7.2, 3.2, 2.35, 0.0, 0.1], [8.6, 1.95, 1.75, 0.0, 0.1]],
        folds: |a: f64, z: f64| 0.14 * (7.0 * a + 0.9 * z).cos() * ((8.4 - z) / 2.5).clamp(0.0, 1.0),
        frame: t,
    };
    let hem = cloth.band(0.0, 360.0, 4.1, 0.0, cfg.pick(0.34, 0.46));
    let (q, n) = cloth.on(0.0, 6.2, 0.25);
    let fold = curve(&cloth.line(&[(0.0, 8.4), (0.0, 6.2), (14.0, 4.2)], 0.05), &[cfg.pick(0.34, 0.45)]);
    o.push(add(cloth, 0.15));
    o.push(add(hem, 0.08));
    o.push(add(fold, 0.12));
    let x = n.cross(UP).unit();
    o.push(add(Cone(q - x * 1.3, q + x * 0.9, cfg.pick(0.25, 0.42), cfg.pick(0.27, 0.42)), 0.04));
    o.push(add(Ellipsoid(q + x * 1.1, v(0.52, 0.34, 0.52), basis(UP, n)), 0.04));
    o
}

/// Face set with the effort, two plaits, felt hat; the strap runs under its brim.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mouth = [[-0.55, -1.9, -1.4], [-0.2, -2.1, -1.32], [0.2, -2.1, -1.32], [0.55, -1.9, -1.42]];
    let mut o = woman(cfg, &l, &Woman { look: (-0.06, 0.06), brows: [0.05, 0.12], nose: (0.55, 0.3), broad: 1.06, mouth });
    // cheeks blown up
    for s in SIDES {
        o.push(add(l.sphere([s * 0.95, -1.5, -1.05], 0.55), 0.2));
        // plait: from behind the ear down on the breast
        let a = l.p(s * 1.55, 0.7, -1.2);
        let line = [a, a + scene().dir(s * 0.25, 0.1, -1.0) * 2.0, trunk().p(s * 1.95, -2.75, 6.2), trunk().p(s * 1.7, -2.95, 3.9)];
        o.extend(plait(cfg, &line, scene().dir(0.0, -1.0, 0.0), 0.8));
        o.push(add(curve(&line[..3], &[0.5, 0.45]), 0.06));
    }
    // strap: two woven edges side by side
    let r = cfg.pick(0.32, 0.42);
    for dz in [-0.24, 0.24] {
        let up = UP * dz;
        let front: Vec<V3> = [[-2.05, -0.1, 1.15], [-1.75, -1.1, 1.15], [-0.95, -1.95, 1.12], [0.0, -2.2, 1.1], [0.95, -1.95, 1.12], [1.75, -1.1, 1.15], [2.05, -0.1, 1.15]]
            .iter()
            .map(|q| l.p(q[0], q[1], q[2]) + up)
            .collect();
        o.push(add(curve(&front, &[r]), 0.05));
        for s in SIDES {
            let [temple, fist, end] = strap(s);
            // the edges close up in the fist
            o.push(add(curve(&[temple + up, fist + up * 0.3, end + up * 0.3], &[r]), 0.05));
        }
    }
    // hat
    let h = Local(l.p(0.0, 0.2, 1.95), l.r * rot(-6.0, 4.0, 0.0), l.s);
    o.push(add(h.ell([0.0, 0.0, 0.0], [2.75, 2.85, cfg.pick(0.36, 0.48)]), 0.08));
    o.push(add(hoop(h.p(0.0, 0.0, 0.1), h.dir(0.0, 0.0, 1.0), 2.72, cfg.pick(0.32, 0.45)), 0.1));
    o.push(add(union![0.5; h.ell([0.0, 0.0, 1.05], [1.98, 2.05, 1.6]), h.cone([0.0, 0.0, 0.1], [0.0, 0.0, 0.9], 1.9, 1.75)], 0.12));
    o.push(add(hoop(h.p(0.0, 0.0, 0.62), h.dir(0.0, 0.0, 1.0), 1.98, cfg.pick(0.34, 0.45)), 0.06));
    // dent, and a flower behind the band
    o.push(sub(h.ell([0.0, -0.1, 2.85], [0.5, 1.2, 0.4]), 0.25));
    let f = h.p(1.55, -1.45, 0.85);
    o.push(add(Sphere(f, cfg.pick(0.34, 0.45)), 0.04));
    for a in round(5, 0.3) {
        o.push(add(Sphere(f + h.dir(-0.6 * a.cos(), -0.65 * a.cos(), a.sin()) * 0.5, cfg.pick(0.3, 0.42)), 0.04));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = terraces(cfg);
    for (i, (x, y, h)) in [(9.2, -1.8, 2.3), (4.4, 5.9, 2.2), (8.0, 7.2, 2.0), (3.6, 9.4, 1.9)].into_iter().enumerate() {
        ops.extend(plant(cfg, at(x, y, HIGH), h, 60 + i as u64));
    }
    ops.extend(plant(cfg, at(-9.3, 1.4, LOW), 2.1, 70));
    ops.extend(foot_plow(cfg));
    ops.extend(mate(cfg));
    ops.extend(skirts(cfg));
    ops.extend(body(cfg));
    ops.extend(basket_and_load(cfg));
    ops.extend(head(cfg));
    let crown = head_frame().p(0.0, 0.2, 4.6)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
