//! Badger (#1089), Tiny beast on a 25 mm base: a badger that has dug its way into a lost dwarf mine and gone into business. It sits
//! on its own spoil heap in the dwarf's helmet, the candle lit, leans on the dwarf's pickaxe and judges a gold nugget at arm's
//! length. The mole whose tunnel this was has come up in its spectacles to protest. The mole is over life size so that it prints.
use crate::bases::{base_dims, bevel_base, one_body};
use crate::geom::{basis, rot, smoothstep, v, M3, UP, V3};
use crate::kits::badger::{self, Head, Paw};
use crate::kits::common::mushroom;
use crate::kits::deer::grass;
use crate::kits::fur::{patch, weight, Cap, LockFur};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::parts::{tapered, trim};
use crate::kits::place::{facing, Disc, Local};
use crate::kits::sculpt::ground;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Op, Ring};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;
use std::sync::Arc;

const DIAM: f64 = 25.0;
const H: f64 = 3.2; // height of the base
const SEED: u64 = 10891;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Middle of the molehill.
const HILL: (f64, f64) = (1.2, -8.0);
/// The pickaxe: middle of its head, on the ground, and the end of its haft, under the right forepaw.
const PICK: [V3; 2] = [v(-6.2, -6.4, H + 1.1), v(-5.8, -5.5, H + 8.4)];

/// A point with z above the base top.
fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Lump of gold, dented all over.
fn nugget(cfg: &Cfg, c: V3, r: f64, dents: &Arc<Noise3>) -> Op {
    let (n, amp) = (dents.clone(), cfg.pick(0.24, 0.16));
    let m = rot(c[0] * 40.0, c[1] * 25.0, c[1] * 60.0);
    add(Displace(Ellipsoid(c, v(1.12, 0.92, 0.86) * r, m), move |p| amp * n.at(p), amp), 0.05)
}

// ------------------------------------------------------------------ the badger

/// Returns the height of the helmet's crown above the base top.
fn badger(cfg: &Cfg, f: &mut Field, gold: &Arc<Noise3>) -> Option<f64> {
    let head = Head { l: Local::new(above(0.0, -0.6, 14.2), rot(14.0, 0.0, 22.0), 1.0), gape: 0.0, seed: SEED };
    // a pear: broad on its rump, the shoulders sloping
    let mut ops = vec![
        add(Ellipsoid(above(0.0, 2.2, 4.8), v(4.3, 3.9, 4.1), M3::ID), 0.0),
        add(Ellipsoid(above(0.0, 1.6, 7.8), v(3.8, 3.4, 3.8), M3::ID), 1.2),
        add(Ellipsoid(above(0.0, 0.9, 10.6), v(3.1, 2.8, 2.6), M3::ID), 1.2),
        add(Cone(above(0.0, 0.6, 11.8), head.l.p(0.0, 0.8, -0.3), 2.5, 2.1), 0.9),
    ];
    ops.extend(head.mass().into_iter().map(|o| if o.k == 0.0 { Op { k: 0.9, ..o } } else { o }));

    let paws = [
        // right forepaw on the pickaxe, left one held out, palm up
        Paw { c: above(-5.8, -5.5, 9.1), m: facing(v(-0.1, -1.0, -0.15), UP), claw: 1.7, spread: 46.0 },
        Paw { c: above(5.6, -5.8, 9.0), m: facing(v(-0.15, -0.9, 0.35), -UP), claw: cfg.pick(1.9, 1.7), spread: 54.0 },
        // hind feet, soles to the front
        Paw { c: above(-3.1, -4.2, 2.3), m: facing(v(-0.15, -0.45, 0.9), v(0.0, 0.9, 0.45)), claw: 0.9, spread: 40.0 },
        Paw { c: above(3.5, -4.2, 2.3), m: facing(v(0.2, -0.45, 0.9), v(0.0, 0.9, 0.45)), claw: 0.9, spread: 40.0 },
    ];
    let legs: [(Vec<V3>, [f64; 4]); 4] = [
        (vec![above(-2.4, 0.4, 10.5), above(-5.3, -1.4, 7.7), above(-5.8, -4.3, 9.0), paws[0].c], [2.2, 1.65, 1.3, 1.1]),
        (vec![above(2.4, 0.4, 10.5), above(5.2, -1.6, 7.9), above(5.7, -4.6, 8.5), paws[1].c], [2.2, 1.65, 1.3, 1.1]),
        (vec![above(-2.6, 1.2, 3.5), above(-4.0, -1.8, 4.0), above(-3.2, -3.5, 2.0), paws[2].c], [2.6, 1.95, 1.3, 1.1]),
        (vec![above(2.6, 1.2, 3.5), above(4.2, -1.8, 4.0), above(3.5, -3.5, 2.0), paws[3].c], [2.6, 1.95, 1.3, 1.1]),
    ];
    let mut segs: Vec<Cap> = Vec::new();
    for (q, r) in &legs {
        ops.push(add(limb(q, r, 10), 0.8));
        segs.extend((0..2).map(|i| (q[i], q[i + 1], r[i].min(r[i + 1] + 0.4))));
    }
    ops.extend(paws.iter().flat_map(Paw::mass));
    let tail = [above(0.0, 5.2, 2.6), above(0.6, 7.4, 1.9), above(1.2, 8.9, 1.4)];
    ops.push(add(limb(&tail, &[1.8, 1.4, 0.8], 8), 0.5));
    f.apply_ops(&ops);
    f.map(|_, d| d.clamp(-3.0, 3.0));
    f.blur(0.16 / f.h);

    // the coat hangs down the trunk, a little to the sides, and runs along the legs and the tail
    let flow = |p: V3| -> V3 {
        let mut d = (v(0.35 * p[0].signum() * smoothstep(0.3, 2.0, p[0].abs()), 0.25, -1.0)).unit();
        for &(a, b, r) in &segs {
            d = d.lerp((b - a).unit(), 0.8 * weight(p, &[(a.lerp(b, 0.35), b, r)]));
        }
        d.lerp((tail[2] - tail[0]).unit(), weight(p, &[(tail[0], tail[2], 1.7)])).unit()
    };
    let mask: [Cap; 1] = [(head.l.p(0.0, -0.5, 0.0), head.l.p(0.0, -4.6, -0.9), 2.7)];
    let feet: Vec<Cap> = paws.iter().map(|p| (p.c, p.c + p.m * v(0.0, -1.6, 0.0), 1.4)).collect();
    let bare = |p: V3| weight(p, &mask).max(weight(p, &feet));
    let wide = cfg.pick(1.0, 1.35);
    let size = |p: V3| {
        let on_leg = weight(p, &segs[..]) > 0.5 && (p[0].abs() > 4.2 || p[1] < -2.2);
        let belly = smoothstep(0.5, -1.2, p[1]) * smoothstep(3.6, 2.4, p[0].abs());
        (if on_leg { 1.15 } else { 1.75 - 0.6 * belly }, (if on_leg { 0.36 } else { 0.52 - 0.1 * belly }) * wide)
    };
    badger::locks(cfg, f, &mut Rng::new(SEED), |p| bare(p) < 0.35 && p[2] > H + 1.0, flow, size);
    head.ruff(cfg, f);
    let short = LockFur::new(cfg, feet.iter().map(|&(a, b, r)| (a, b, r + 0.6)).collect(), v(0.0, -1.0, -0.3).unit(), 0.4, 0.8, 0.07, SEED + 3);
    patch(f, &short, &[], 0.8);
    head.coat(cfg, f);
    for (i, p) in paws.iter().enumerate() {
        p.claws(cfg, f, i > 0);
    }
    head.features(cfg, f);

    // the nugget on the upturned palm
    let up = -paws[1].m.0[2];
    f.apply_ops(&[nugget(cfg, paws[1].c + up * 1.75 - paws[1].m.0[1] * 0.7, 1.4, gold)]);
    helmet(cfg, f, &head.l)
}

/// The dwarf's helmet, between the ears, with a candle stuck to its front.
fn helmet(cfg: &Cfg, f: &mut Field, l: &Local) -> Option<f64> {
    let rim = cfg.pick(0.3, 0.42);
    let c = [0.0, 0.35, 1.5];
    let mut ops = vec![
        add(l.ell(c, [1.62, 1.62, 1.45]), 0.03),
        add(Ring(l.p(0.0, 0.35, 1.55), l.dir(0.0, 0.0, 1.0), 1.66, rim), 0.05),
    ];
    // comb from front to back, rivets over the rim
    let comb: Vec<V3> = (0..9).map(|k| (20.0 + 17.5 * f64::from(k)).to_radians()).map(|a| l.p(0.0, 0.35 - 1.62 * a.cos(), 1.5 + 1.47 * a.sin())).collect();
    ops.push(add(limb(&comb, &[cfg.pick(0.26, 0.4); 2], 3), 0.05));
    if !cfg.fdm {
        for k in 0..8 {
            let a = TAU * (f64::from(k) + 0.5) / 8.0;
            ops.push(add(l.sphere([1.5 * a.sin(), 0.35 - 1.5 * a.cos(), 2.1], 0.2), 0.03));
        }
    }
    f.apply_ops(&ops);
    let crown = f.surface_point(l.p(0.0, 0.35, 1.5), UP, 4.0)?[2] - H;
    let foot = l.p(0.0, -1.0, 2.15);
    let (r, wick) = (cfg.pick(0.5, 0.62), foot + UP * 2.1);
    let mut ops = vec![
        add(Ellipsoid(foot + UP * 0.1, v(0.95, 0.85, 0.5), M3::ID), 0.12), // spilled wax
        add(Disc::new(foot, wick, r + 0.06, r), 0.1),
        add(tapered(&[wick - UP * 0.3, wick + UP * 0.45, wick + v(0.1, 0.1, 1.05), wick + v(-0.05, 0.2, 1.6)], &[0.36, 0.5, 0.36, cfg.pick(0.16, 0.4)], 6), 0.05), // flame
    ];
    for (deg, drop) in [(200.0f64, 1.1), (285.0, 1.6), (340.0, 0.8)] {
        let o = v(deg.to_radians().cos(), deg.to_radians().sin(), 0.0) * r;
        ops.push(add(Cone(wick + o - UP * 0.1, wick + o - UP * drop, cfg.pick(0.16, 0.24), cfg.pick(0.23, 0.32)), 0.06));
    }
    f.apply_ops(&ops);
    Some(crown)
}

// ------------------------------------------------------------------ the mine

/// The dwarf's pickaxe, standing on its head.
fn pickaxe(cfg: &Cfg) -> Vec<Op> {
    let [q, top] = PICK;
    let (d, a) = ((top - q).unit(), v(0.908, -0.419, 0.0));
    let r = cfg.pick(0.56, 0.66);
    let steel = [q - a * 3.2 + UP * 0.6, q - a * 1.8 + UP * 0.2, q, q + a * 1.9 + UP * 0.22, q + a * 3.7 + UP * 0.95];
    let edge = steel[0] - a * 0.75 + UP * 0.25;
    let mut ops = vec![
        add(Cone(q - d * 0.8, top, r + 0.12, r), 0.0),
        add(tapered(&steel, &[0.5, 0.68, 0.85, 0.66, cfg.pick(0.26, 0.42)], 8), 0.06),
        add(FlatCone::new(steel[1], edge, 0.6, 0.95, cfg.pick(0.7, 0.95), a.cross(UP)), 0.12), // chisel end
        add(Cuboid(q, v(1.0, 0.95, 0.95), 0.2, basis(UP, v(-a[1], a[0], 0.0))), 0.08), // eye
    ];
    if !cfg.fdm {
        for t in [2.2, 2.6, 3.0] {
            ops.push(add(Ring(q + d * t, d, r + 0.02, 0.15), 0.03)); // cord round a crack in the haft
        }
    }
    ops
}

/// Pail with the badger's takings.
fn pail(cfg: &Cfg, gold: &Arc<Noise3>) -> Vec<Op> {
    let c = above(8.4, 2.4, 0.2);
    let at = |deg: f64, r: f64, z: f64| c + v(deg.to_radians().cos() * r, deg.to_radians().sin() * r, z);
    let mut ops = vec![add(Disc::new(c, c + UP * 3.1, 1.6, 1.95), 0.0)];
    if !cfg.fdm {
        ops.extend((0..12).map(|k| 30.0 * f64::from(k)).map(|a| sub(rod(at(a, 1.68, 0.0), at(a, 2.03, 3.2), 0.12), 0.03)));
    }
    ops.push(sub(Disc::new(c + UP * 2.35, c + UP * 3.6, 1.36, 1.48), 0.05));
    for (z, r) in [(0.75, 1.68), (2.2, 1.84)] {
        ops.push(add(Ring(c + UP * z, UP, r, cfg.pick(0.22, 0.32)), 0.04));
    }
    // its bail, fallen to the front
    let w = cfg.pick(0.32, 0.45);
    ops.push(add(limb(&[at(190.0, 1.95, 2.75), at(225.0, 2.1, 1.8), at(265.0, 2.05, 1.35), at(305.0, 2.1, 1.8), at(340.0, 1.95, 2.75)], &[w, w], 6), 0.06));
    for (deg, r, z, size) in [(20.0, 0.75, 2.6, 0.85), (140.0, 0.75, 2.65, 0.8), (260.0, 0.7, 2.6, 0.85), (80.0, 0.1, 3.2, 0.8)] {
        ops.push(nugget(cfg, at(deg, r, z), size, gold));
    }
    ops
}

/// The mole, up to its waist in its hill, both hands thrown up.
fn mole(cfg: &Cfg) -> Vec<Op> {
    let l = Local::new(above(HILL.0, HILL.1, 0.9), rot(0.0, 0.0, 8.0), 1.0);
    let mut ops = vec![
        add(l.cone([0.0, 0.0, -0.4], [0.0, -0.1, 2.5], 1.5, 1.2), 0.1),
        add(l.ell([0.0, -0.5, 3.2], [1.15, 1.3, 1.05]), 0.4),
        add(l.cone([0.0, -1.2, 3.25], [0.0, -2.2, 3.5], 0.62, cfg.pick(0.34, 0.42)), 0.2),
        add(l.sphere([0.0, -2.35, 3.55], cfg.pick(0.4, 0.48)), 0.05),
        sub(l.ell([0.0, -1.6, 2.6], [0.42, 0.5, 0.3]), 0.08), // mouth, open in complaint
    ];
    let wire = cfg.pick(0.17, 0.27);
    for x in SIDES {
        let palm = [x * 2.3, -0.55, 3.75];
        ops.push(add(l.cone([x * 1.0, -0.2, 2.0], [x * 2.0, -0.5, 3.1], 0.6, 0.52), 0.2));
        ops.push(add(l.ell_r(palm, [0.75, 0.45, 0.85], rot(0.0, x * 22.0, 0.0)), 0.12));
        // broad digging hand, its claws spread
        for k in 0..cfg.choose(5, 3) {
            let a = (x * 22.0 + cfg.pick(27.0, 40.0) * (f64::from(k) - cfg.pick(2.0, 1.0))).to_radians();
            let tip = [palm[0] + 1.35 * a.sin(), palm[1] - 0.15, palm[2] + 1.35 * a.cos()];
            let root = [palm[0] + 0.55 * a.sin(), palm[1], palm[2] + 0.55 * a.cos()];
            ops.push(add(l.cone(root, tip, cfg.pick(0.29, 0.4), cfg.pick(0.17, 0.32)), 0.05));
        }
        // spectacles
        ops.push(add(Ring(l.p(x * 0.6, -1.33, 3.85), l.dir(x * 0.3, -0.8, 0.55).unit(), cfg.pick(0.48, 0.52), wire), 0.03));
        if !cfg.fdm {
            ops.push(add(l.cone([x * 0.98, -1.05, 3.8], [x * 1.12, -0.2, 3.6], wire, wire), 0.03));
        }
    }
    ops
}

/// Spoil heap, molehill, stones, loose gold and what grows round about.
fn scene(cfg: &Cfg, f: &mut Field, gold: &Arc<Noise3>) {
    let r_top = base_dims(DIAM).2;
    let (big, mid, fine) = (Noise2::new(3.2, SEED), Noise2::new(1.2, SEED + 1), Noise2::new(0.5, SEED + 2));
    let grit = cfg.pick(0.06, 0.0);
    let height = Arc::new(move |x: f64, y: f64| {
        let heap = 1.5 * (-(x * x + (y - 0.8).powi(2)) / 42.0).exp();
        let d2 = (x - HILL.0).powi(2) + (y - HILL.1).powi(2);
        0.35 + heap + 1.35 * (-d2 / 3.6).exp() + 0.18 * big.at(x, y) + 0.14 * mid.at(x, y) + grit * fine.at(x, y)
    });
    let floor = height.clone();
    let mut ops = vec![ground(H, r_top, 3.0, move |x, y| floor(x, y))];
    // clods on the molehill and down the heap
    let mut rng = Rng::new(SEED + 4);
    let mut clod = |ops: &mut Vec<Op>, x: f64, y: f64, r: f64| {
        let m = rot(rng.uniform(-30.0, 30.0), rng.uniform(-30.0, 30.0), rng.uniform(0.0, 180.0));
        ops.push(add(Cuboid(above(x, y, height(x, y) + 0.15 * r), v(1.0, 0.8, 0.7) * r, r * 0.35, m), 0.12));
    };
    for k in 0..cfg.choose(16, 9) {
        let k = f64::from(k);
        let (a, d) = (2.4 * k, 1.6 + 0.75 * (0.62 * k).fract());
        clod(&mut ops, HILL.0 + d * a.cos(), HILL.1 + d * a.sin(), cfg.pick(0.34, 0.45) + 0.2 * (0.37 * k).fract());
    }
    for (x, y, r) in [(-7.6, 1.6, 0.9), (-9.0, 0.4, 0.6), (-6.6, 3.4, 0.6), (4.8, 6.4, 0.8), (-2.6, 7.6, 0.75), (3.4, 9.6, 0.6), (7.6, -4.2, 0.9), (8.9, -3.1, 0.6), (6.2, -6.6, 0.5), (-1.6, 10.0, 0.55), (-10.0, 3.0, 0.6)] {
        clod(&mut ops, x, y, r);
    }
    for (x, y, r) in [(-1.7, -9.9, 0.7), (9.5, -1.2, 0.75), (-8.4, -2.2, 0.7), (4.9, -8.6, 0.65)] {
        ops.push(nugget(cfg, above(x, y, height(x, y) + 0.25), r, gold));
    }
    let mut rng = Rng::new(SEED + 5);
    for (x, y) in [(-8.2, 5.4), (6.4, 7.8)] {
        ops.extend(grass(cfg, above(x, y, 0.1), &mut rng));
    }
    for (x, y, s, lean) in [(-5.0, 8.4, 1.25, 0.1), (-6.2, 7.6, 0.95, -0.2), (-4.0, 9.4, 0.85, 0.15)] {
        ops.extend(mushroom(cfg, above(x, y, 0.2), v(lean, 0.05, 1.0), s));
    }
    ops.extend(pickaxe(cfg));
    ops.extend(pail(cfg, gold));
    ops.extend(mole(cfg));
    f.apply_ops(&ops);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let r = DIAM / 2.0;
    let mut f = Field::new(above(-r, -r, -0.7), above(r, r, 21.0), cfg.vox(cfg.pick(0.09, 0.1)));
    let gold = Arc::new(Noise3::new(0.9, SEED + 7));
    let top = badger(cfg, &mut f, &gold).ok_or("no helmet")?;
    let mut mine = f.like();
    scene(cfg, &mut mine, &gold);
    f.merge(&mine);
    trim(&mut f, DIAM);
    f.fill_voids();
    let mut built: Built = one_body(&[bevel_base(DIAM, cfg), f.to_solid()?.simplify(0.006)])?.into();
    built.info.push(("top", top));
    Ok(built)
}
