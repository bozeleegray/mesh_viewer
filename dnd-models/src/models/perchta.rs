//! Perchta (#2822), Medium, 25 mm base: the spirit of Alpine folklore who walks through the houses in the Twelve Nights between
//! Christmas and Epiphany, has one large goose foot, and punishes whoever has not finished the year's spinning.
//! The goose foot has to come from somewhere: a goose with a human foot in a buckled shoe has caught her by the apron and wants to
//! swap back. She looks past it and holds up the evidence, a distaff so long unspun that a bird has nested in the flax.
//! She faces -y. The distaff and the bowl of porridge are at x < 0, the goose is at x > 0, the knife is behind her back.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::folk::{face, grip, Gown, Mouth};
use crate::kits::goose;
use crate::kits::legends::floor;
use crate::kits::place::{facing, two_bone, Local};
use crate::kits::prims::Slab;
use crate::kits::sculpt::finish;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Func, Op, Prim, Ring};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SEED: u64 = 2822;
/// Axis of her body.
const BODY: V3 = v(-1.5, 2.0, 0.0);
const WAIST: f64 = 13.3;
const HEAD: V3 = v(-1.5, 1.3, 22.9);
/// Shoulders, right and left.
const SHOULDERS: [V3; 2] = [v(-4.2, 2.0, 18.0), v(1.2, 2.2, 18.0)];
const ARM: [f64; 2] = [4.6, 4.2];
/// Right hand on the distaff; left hand behind her back.
const GRIP: V3 = v(-8.2, -1.2, 14.9);
const BEHIND: V3 = v(0.1, 5.5, 12.9);
/// Ankle of her goose foot and of her own.
const WEBBED: V3 = v(-2.5, -2.7, 0.75);
const SHOE: V3 = v(1.0, -1.9, 0.1);
const GOOSE: V3 = v(6.5, -2.4, 0.1);
/// Head of the goose, and the corner of the apron in its bill.
const GOOSE_HEAD: V3 = v(5.6, -4.6, 10.0);
const BITE: V3 = v(3.8, -4.0, 9.8);
/// Middle of the flax, and its radii.
const FLAX: V3 = v(GRIP.0[0], GRIP.0[1], 20.6);
const FLAX_R: [f64; 3] = [1.9, 1.9, 3.3];
const BOWL: V3 = v(-7.7, -5.8, 0.3);

fn world() -> Local {
    Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0)
}

fn head_frame() -> Local {
    Local::new(world().at(HEAD), facing(v(0.16, -1.0, -0.02), UP), 1.0)
}

fn goose_frame() -> Local {
    Local::new(world().at(GOOSE), facing(v(-0.12, -1.0, 0.0), UP), 1.15)
}

fn goose_head_frame() -> Local {
    Local::new(world().at(GOOSE_HEAD), facing(BITE - GOOSE_HEAD, UP), 1.2)
}

/// Bodice and skirt; its folds deepen toward the hem.
fn gown() -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync + 'static> {
    Gown {
        rows: vec![
            [-0.2, 5.2, 4.6, 0.0, 0.0],
            [4.5, 4.6, 4.0, 0.0, 0.0],
            [9.5, 3.6, 3.1, 0.0, 0.0],
            [WAIST, 2.5, 2.1, 0.0, 0.0],
            [16.0, 2.9, 2.2, 0.0, 0.0],
            [18.3, 2.9, 2.0, 0.0, 0.0],
            [20.2, 1.5, 1.4, 0.0, -0.2],
        ],
        folds: |a: f64, z: f64| 0.36 * ((11.5 - z) / 11.5).clamp(0.0, 1.0) * (11.0 * a + 0.6).sin(),
        frame: Local::new(world().at(BODY), M3::ID, 1.0),
    }
}

/// Buckled shoe with the stocking over it. l: on the ground under the ankle, toe toward -y; high: where the stocking ends.
fn shoe(o: &mut Vec<Op>, l: &Local, high: f64, cfg: &Cfg) {
    o.push(add(l.cone([0.0, 0.1, high], [0.0, 0.0, 0.9], 0.85, 0.7), 0.15));
    o.push(add(l.cone([0.0, 0.0, 0.85], [0.0, -2.3, 0.62], 0.88, 0.76), 0.15));
    o.push(add(l.cuboid([0.0, 0.2, 0.35], [0.72, 0.62, 0.45], 0.1), 0.05));
    o.push(add(l.cuboid([0.0, -1.25, 0.12], [0.86, 1.6, 0.2], 0.1), 0.05));
    let m = rot(8.0, 0.0, 0.0);
    o.push(add(l.cuboid_r([0.0, -1.35, 1.45], [0.72, 0.55, 0.32], 0.1, m), 0.03));
    o.push(sub(l.cuboid_r([0.0, -1.38, 1.78], [0.38, 0.24, 0.22], 0.05, m), 0.03));
    let r = cfg.pick(0.22, 0.3);
    o.push(add(Ring(l.p(0.0, 0.05, 1.5), l.dir(0.0, 0.0, 1.0), 0.72, r), 0.05));
}

/// Skirt and bodice, with the hem raised over the goose foot.
fn dress(o: &mut Vec<Op>, cfg: &Cfg) {
    let w = world();
    o.push(add(gown(), 0.0));
    o.push(sub(w.ell([WEBBED[0], -3.3, 0.0], [2.3, 2.7, 3.9]), 0.25));
    // apron, with a rolled border
    let (g, c) = (gown(), w.at(BODY));
    let thick = cfg.pick(0.32, 0.45);
    let (lo, hi) = g.bbox();
    let apron = move |p: V3| {
        let q = p - c;
        let half = 1.5 + 0.13 * (WAIST - q[2]).max(0.0);
        (g.at(p) - thick).max(q[0].abs() - half).max(q[1]).max(q[2] - WAIST).max(5.2 - q[2])
    };
    o.push(add(Func(apron, lo - V3::splat(0.5), hi + V3::splat(0.5)), 0.08));
    // the corner the goose has caught
    let g = gown();
    for (a, z) in [(14.0, 11.6), (26.0, 9.8), (22.0, 7.4)] {
        let root = g.on(a, z, 0.0).0;
        let tip = w.at(BITE);
        let mid = root.lerp(tip, 0.55) - UP * 0.35;
        o.push(add(crate::kits::folk::curve(&[root, mid, tip], &[0.75, 0.6, cfg.pick(0.42, 0.52)]), 0.45));
    }
    // belt, tied in front
    o.push(add(g.band(-180.0, 180.0, WAIST, 0.1, cfg.pick(0.38, 0.48)), 0.06));
    let (q, _) = g.on(0.0, WAIST, 0.4);
    for s in [-1.0, 1.0] {
        o.push(add(Cone(q, q + v(1.15 * s, -0.25, 0.3), 0.38, 0.55), 0.08));
        o.push(add(Cone(q, q + v(0.55 * s, -0.35, -1.9), 0.38, 0.42), 0.08));
    }
    o.push(add(crate::sdf::Sphere(q, 0.52), 0.05));
}

/// Floorboards.
fn boards(o: &mut Vec<Op>, cfg: &Cfg) {
    let g = cfg.pick(0.2, 0.32);
    o.push(floor(DIAM, move |x, y| {
        let near = |a: f64, step: f64| (a / step - (a / step).round()).abs() * step;
        let row = (x / 3.6 + 0.5).floor();
        let joint = near(x - 1.8, 3.6).min(near(y + 3.7 * row + 1.0, 13.0));
        let grain = 0.05 * (5.0 * x + 0.8 * (0.7 * y + 2.0 * row).sin()).sin();
        0.1 + (0.36 + grain) * smoothstep(0.3 * g, g, joint)
    }));
}

/// Her one goose foot: scaly shank, three long toes with webs between them, claws.
fn webbed_foot(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = Local::new(world().at(WEBBED), rot(0.0, 0.0, -4.0), 1.0);
    let (knee, ankle) = ([0.0, 1.5, 3.9], [0.0, 0.0, 0.1]);
    o.push(add(l.cone(knee, ankle, 0.95, 0.75), 0.15));
    let d = V3(ankle) - V3(knee);
    for t in cfg.choose(vec![0.3, 0.48, 0.66, 0.84], vec![0.4, 0.75]) {
        o.push(add(Ring(l.at(V3(knee) + d * t), l.dir(d[0], d[1], d[2]), 0.86 - 0.2 * t, cfg.pick(0.18, 0.26)), 0.06));
    }
    let tip = |a: f64, len: f64| {
        let (s, c) = a.to_radians().sin_cos();
        [len * s, -len * c, -0.12]
    };
    let toes = [tip(-27.0, 3.9), tip(0.0, 4.4), tip(27.0, 3.9)];
    for t in toes {
        o.push(add(l.cone([0.0, 0.0, 0.0], t, 0.7, 0.44), 0.12));
        // knuckles and claw
        for k in [0.45, 0.75] {
            o.push(add(l.sphere([t[0] * k, t[1] * k, 0.2], cfg.pick(0.44, 0.5)), 0.08));
        }
        o.push(add(l.cone([t[0], t[1], 0.0], [1.17 * t[0], 1.17 * t[1], -0.2], 0.36, cfg.tip(0.2)), 0.05));
    }
    for (a, b) in [(0, 1), (1, 2)] {
        // the web sags between the toes
        let q = [[0.0, 0.0, -0.1], toes[a], toes[b]].map(|q| l.p(0.93 * q[0], 0.93 * q[1], -0.15));
        o.push(add(Slab(q, 0.75), 0.12));
    }
    o.push(add(l.cone([0.0, 0.1, 0.0], [0.4, 1.2, -0.2], 0.5, 0.4), 0.1));
}

/// Cape of shaggy fur over her shoulders.
fn cape(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = Local::new(world().at(BODY), M3::ID, 1.0);
    o.push(add(l.ell([0.0, 0.0, 18.2], [3.9, 2.7, 1.8]), 0.4));
    let mut g = Rng::new(SEED);
    let n = cfg.choose(20, 13);
    let tip = cfg.pick(0.26, 0.42);
    for (row, (z, r, len)) in [(17.9, 0.96, 2.2), (19.0, 0.8, 1.9)].into_iter().enumerate() {
        for i in 0..n {
            let (s, c) = (TAU * (i as f64 + 0.5 * row as f64) / n as f64).sin_cos();
            let at = |f: f64, z: f64| [3.9 * f * s, -2.7 * f * c, z];
            let down = len * g.uniform(0.85, 1.15);
            o.push(add(l.vine(&[at(r - 0.1, z + 0.3), at(r + 0.08, z - 0.45 * down), at(r + 0.13, z - down)], &[0.6, 0.62, tip]), 0.1));
        }
    }
}

/// Long nose in the air, loose hair, a crown of icicles.
fn head(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = head_frame();
    o.push(add(l.cone([0.0, 0.5, -4.0], [0.0, 0.3, -1.6], 1.15, 1.05), 0.3));
    // she looks to her right, away from the goose
    o.extend(face(cfg, &l, Mouth::Shut, (-0.17, 0.1), (0.5, 0.4), 0.6));
    o.push(add(l.vine(&[[0.0, -1.8, 0.35], [0.0, -2.75, 0.0], [0.0, -3.3, -0.5], [0.0, -3.3, -0.95]], &[0.34, 0.45, 0.44, cfg.pick(0.32, 0.42)]), 0.1));
    o.push(add(l.sphere([0.3, -3.2, -0.25], cfg.pick(0.24, 0.32)), 0.04));
    o.push(add(l.cone([0.0, -1.6, -1.85], [0.0, -2.25, -2.15], 0.5, 0.4), 0.2)); // chin
    let b = cfg.pick(0.24, 0.36);
    for s in [-1.0, 1.0] {
        o.push(add(l.vine(&[[0.3 * s, -2.0, 0.62], [0.85 * s, -2.02, 0.95], [1.5 * s, -1.5, 0.8]], &[b, 1.15 * b, 0.9 * b]), 0.06));
    }
    // hair
    o.push(add(l.ell([0.0, 0.65, 0.6], [2.2, 2.1, 2.15]), 0.1));
    let n = cfg.choose(11, 7);
    for (i, a) in linspace(62.0, 298.0, n).enumerate() {
        let (s, c) = f64::to_radians(a).sin_cos();
        let wave = if i % 2 == 0 { 0.25 } else { -0.2 };
        let q = |r: f64, z: f64| [r * s, 0.5 - r * c, z];
        let end = -5.4 - 0.9 * (i % 3) as f64;
        o.push(add(l.vine(&[q(1.5, 1.5), q(2.1, 0.2), q(2.2 + wave, -2.0), q(2.75, -3.9), q(3.0 - wave, end)], &[0.5, 0.62, 0.68, 0.62, cfg.pick(0.32, 0.45)]), 0.1));
    }
    // crown
    let (c, tilt) = ([0.0, 0.4, 1.55], l.dir(0.0, 0.0, 1.0));
    o.push(add(Ring(l.p(c[0], c[1], c[2]), tilt, 1.98, cfg.pick(0.38, 0.46)), 0.06));
    let n = cfg.choose(11, 8);
    for i in 0..n {
        let (s, k) = (TAU * i as f64 / n as f64).sin_cos();
        let up = if i == 0 { SPIKE } else { [2.2, 1.6][i % 2] };
        let q = |r: f64, z: f64| [r * s, c[1] - r * k, c[2] + z];
        o.push(add(l.cone(q(1.98, 0.0), q(2.35, up), cfg.pick(0.46, 0.55), spike_r(cfg)), 0.08));
    }
}

/// Length of the longest icicle, over her forehead.
const SPIKE: f64 = 3.2;

fn spike_r(cfg: &Cfg) -> f64 {
    cfg.pick(0.2, 0.4)
}

fn arms(o: &mut Vec<Op>, cfg: &Cfg) {
    let w = world();
    let hands = [(SHOULDERS[0], GRIP + v(0.85, 0.35, 0.0), v(-0.2, 0.6, -1.0)), (SHOULDERS[1], BEHIND + v(0.5, -0.1, 0.1), v(1.0, 0.7, -0.4))];
    for (sh, hand, pole) in hands {
        let (e, h) = two_bone(w.at(sh), w.at(hand), ARM[0], ARM[1], pole);
        o.push(add(Cone(w.at(sh), e, 1.3, 1.1), 0.3));
        o.push(add(Cone(e, e.lerp(h, 0.72), 1.1, 1.0), 0.2));
        o.push(add(Cone(e.lerp(h, 0.6), h, 0.62, 0.55), 0.1));
        o.push(add(Ring(e.lerp(h, 0.72), (h - e).unit(), 0.82, cfg.pick(0.36, 0.44)), 0.06));
    }
}

/// Distaff with the flax nobody has spun, and the nest in it.
fn distaff(o: &mut Vec<Op>, cfg: &Cfg) {
    let w = world();
    let r = cfg.r_haft(0.45);
    let up = |z: f64| [GRIP[0], GRIP[1], z];
    o.push(add(w.cone(up(0.1), up(22.0), r, r), 0.05));
    o.push(add(w.disc(up(0.0), up(0.95), 1.15, 0.8, 0.12), 0.1));
    for z in [2.6, 12.0, 17.3] {
        o.push(add(w.ell(up(z), [r + 0.3, r + 0.3, 0.4]), 0.1));
    }
    o.extend(grip(cfg, w.at(GRIP), UP, v(0.92, 0.38, 0.0), r, 1.0, 1.0));
    // strands
    let (c, deep) = (w.at(FLAX), cfg.pick(0.17, 0.14));
    let (n, twist) = (cfg.pick(13.0, 9.0), 0.35);
    let strand = move |p: V3| {
        let q = p - c;
        deep * (n * q[0].atan2(-q[1]) + twist * n * (0.6 * q[2]).sin()).sin() * (q[0].hypot(q[1]) / 0.8).min(1.0)
    };
    o.push(add(Displace(w.ell(FLAX.0, FLAX_R), strand, deep), 0.1));
    for dz in [-1.5, 1.4] {
        let r = FLAX_R[0] * (1.0 - (dz / FLAX_R[2]).powi(2)).sqrt();
        o.push(add(Ring(c + UP * dz, UP, r, cfg.pick(0.27, 0.36)), 0.05));
    }
    // wisps
    let t = cfg.pick(0.26, 0.42);
    for (a, len) in [(-70.0_f64, 2.3), (15.0, 2.8), (150.0, 2.0)] {
        let (s, k) = a.to_radians().sin_cos();
        let q = |r: f64, z: f64| [FLAX[0] + r * s, FLAX[1] - r * k, FLAX[2] + z];
        o.push(add(w.vine(&[q(1.3, -1.6), q(1.6, -2.5), q(1.2, -1.8 - 0.65 * len), q(1.6, -1.8 - len)], &[0.45, 0.4, 0.36, t]), 0.12));
    }
    // nest and eggs
    let nest = Local::new(w.at(FLAX + UP * 3.3), rot(12.0, 0.0, 0.0), 1.0);
    let mut g = Rng::new(SEED + 1);
    o.push(add(nest.disc([0.0, 0.0, -0.9], [0.0, 0.0, 0.1], 1.0, 1.5, 0.2), 0.15));
    for i in 0..cfg.choose(12, 7) {
        let a = TAU * f64::from(i) / f64::from(cfg.choose(12, 7));
        let (s, k) = a.sin_cos();
        let (s2, k2) = (a + 1.0).sin_cos();
        let (r, z) = (g.uniform(1.45, 1.7), g.uniform(-0.2, 0.35));
        o.push(add(nest.cone([r * s, r * k, z], [1.6 * s2, 1.6 * k2, 0.35 - z], cfg.pick(0.27, 0.42), cfg.pick(0.27, 0.42)), 0.05));
    }
    for (x, y) in [(-0.45, -0.3), (0.5, -0.35), (0.0, 0.5)] {
        o.push(add(nest.ell([x, y, 0.5], [0.5, 0.5, 0.66]), 0.02));
    }
}

/// z along the blade, y toward its back.
fn knife_frame() -> Local {
    Local::new(world().at(BEHIND), basis(v(-1.0, 0.03, -0.35), UP), 1.0)
}

/// The knife behind her back; its point shows beside her waist.
fn knife(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = knife_frame();
    let (c, d) = (l.c, l.r.0[2]);
    o.extend(grip(cfg, c, d, v(0.0, 1.0, 0.1), 0.45, 1.0, 1.0));
    o.push(add(Cone(c - d * 1.6, c + d * 1.5, 0.5, 0.45), 0.05));
    let t = cfg.pick(0.3, 0.45);
    o.push(add(l.cuboid([0.0, 0.0, 1.5], [0.5, 0.95, 0.28], 0.1), 0.05));
    o.push(add(l.cuboid([0.0, 0.0, 3.4], [t, 0.72, 1.9], 0.1), 0.05));
    // the edge rises to the point
    o.push(add(Slab([l.p(0.0, 0.72, 5.0), l.p(0.0, -0.72, 5.0), l.p(0.0, 0.62, 6.9)], 2.0 * t), 0.05));
}

/// The goose: one webbed foot, one human one, and the apron in its bill.
fn goose_parts(o: &mut Vec<Op>, cfg: &Cfg) {
    let (k, h) = (goose_frame(), goose_head_frame());
    o.extend(goose::body(&k));
    o.extend(goose::leg(cfg, &k, -1.0, 0.3));
    shoe(o, &Local::new(k.p(1.05, -0.3, 0.0), k.r * rot(0.0, 0.0, 14.0), 1.0), 2.8, cfg);
    let neck = [V3([0.0, -1.7, 4.2]), V3([0.1, -2.5, 5.4])].map(|q| k.at(q));
    let nape = h.p(0.0, 0.35, -0.3);
    let bend = nape + v(0.75, 0.25, -1.6);
    o.push(add(crate::kits::sculpt::vine(&[neck[0], neck[1], bend, nape], &[1.25, 0.95, 0.76, 0.76]), 0.35));
    o.extend(goose::head(cfg, &h, 14.0));
    // angry brow
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([0.35 * s, -0.72, 0.42], [0.72 * s, 0.1, 0.68], cfg.pick(0.2, 0.3), cfg.pick(0.24, 0.32)), 0.05));
    }
    // folded wings: three rows of feathers
    let t = cfg.pick(0.32, 0.42);
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([1.45 * s, 0.3, 3.7], [0.6, 2.2, 1.15], rot(-8.0, 0.0, 0.0)), 0.1));
        for (y, z, len) in [(0.7, 4.3, 2.4), (0.6, 3.7, 2.2), (0.3, 3.1, 1.9)] {
            for j in 0..cfg.choose(3, 2) {
                let y = y - 1.5 + f64::from(j) * cfg.pick(0.95, 1.5);
                o.push(add(k.cone([1.85 * s, y, z], [1.6 * s, y + 0.6 * len, z - 0.05], cfg.pick(0.4, 0.46), t), 0.05));
            }
        }
        // wing tips crossed over the tail
        o.push(add(k.vine(&[[1.5 * s, 1.6, 4.1], [0.9 * s, 2.9, 4.1], [-0.2 * s, 3.8, 4.3]], &[0.6, 0.5, t]), 0.1));
    }
}

/// The porridge left out for her, and the empty spindle.
fn leftovers(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = Local::new(world().at(BOWL), M3::ID, 1.0);
    o.push(add(l.disc([0.0, 0.0, -0.2], [0.0, 0.0, 1.55], 1.15, 1.85, 0.12), 0.05));
    o.push(add(Ring(l.p(0.0, 0.0, 1.5), UP, 1.72, cfg.pick(0.26, 0.34)), 0.05));
    o.push(sub(l.disc([0.0, 0.0, 1.2], [0.0, 0.0, 2.6], 1.4, 1.5, 0.08), 0.04));
    o.push(add(l.ell([0.0, 0.1, 1.05], [1.45, 1.45, 0.42]), 0.05));
    let r = cfg.pick(0.32, 0.45);
    o.push(add(l.cone([0.5, 0.2, 1.1], [-0.9, 1.0, 3.8], r, r), 0.06));
    o.push(add(l.sphere([-0.9, 1.0, 3.8], 0.5), 0.05));
    let w = world();
    let (a, b) = (v(0.6, -9.5, 0.75), v(5.4, -8.5, 0.75));
    let r = cfg.pick(0.38, 0.48);
    let tip = cfg.pick(0.24, 0.42);
    let m = a.lerp(b, 0.4);
    o.push(add(w.cone(m.0, a.0, r, tip), 0.05));
    o.push(add(w.cone(m.0, b.0, r, tip), 0.05));
    let d = (b - a).unit();
    o.push(add(w.disc((m - d * 0.35).0, (m + d * 0.35).0, 1.05, 1.05, 0.12), 0.05));
    // one turn of yarn, and the end of it
    o.push(add(Ring(w.at(m + d * 1.0), d, 0.42, cfg.pick(0.24, 0.34)), 0.04));
    o.push(add(w.vine(&[(m + d * 1.0).0, [3.6, -8.0, 0.55], [2.6, -7.4, 0.5], [2.0, -6.8, 0.5]], &[cfg.pick(0.26, 0.38)]), 0.05));
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    // the skirt is cut open before the floor is laid under it
    for f in [dress, boards, webbed_foot, cape, head, arms, distaff, knife, goose_parts, leftovers] {
        f(&mut o, cfg);
    }
    shoe(&mut o, &Local::new(world().at(SHOE), rot(0.0, 0.0, 10.0), 1.0), 1.8, cfg);
    o
}

/// Tip of the longest icicle over the base top.
fn top(cfg: &Cfg) -> f64 {
    head_frame().p(0.0, 0.4 - 2.35, 1.55 + SPIKE)[2] + spike_r(cfg) - base_dims(DIAM).1
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.1, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", top(cfg))])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Height in the Python file.
    const TOP: f64 = 27.9;

    type Part = fn(&mut Vec<Op>, &Cfg);

    fn both() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { fdm, ..Cfg::default() })
    }

    fn some(cfg: &Cfg, f: &[Part]) -> Vec<Op> {
        let mut o = Vec::new();
        f.iter().for_each(|f| f(&mut o, cfg));
        o
    }

    /// Distance from p to the nearest added part; what is cut out is not counted.
    fn near(o: &[Op], p: V3) -> f64 {
        o.iter().filter(|a| !a.cut).fold(f64::INFINITY, |d, a| {
            // a part is no nearer than its box
            let (lo, hi) = a.prim.bbox();
            if (lo - p).max(p - hi).max(V3::splat(0.0)).len() > d { d } else { d.min(a.prim.at(p)) }
        })
    }

    /// Whether p is inside the figure, with what was cut out of it.
    fn inside(o: &[Op], p: V3) -> bool {
        o.iter().fold(false, |was, q| {
            let (lo, hi) = q.prim.bbox();
            if (0..3).all(|k| lo[k] <= p[k] && p[k] <= hi[k]) && q.prim.at(p) < 0.0 { !q.cut } else { was }
        })
    }

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    #[test]
    fn the_arms_reach() {
        for (a, b) in [(SHOULDERS[0], GRIP), (SHOULDERS[1], BEHIND)] {
            assert!((a - b).len() < 0.98 * (ARM[0] + ARM[1]));
        }
    }

    #[test]
    fn height_and_outline() {
        assert!((top(&Cfg::default()) - TOP).abs() < 0.1, "{:.2}", top(&Cfg::default()));
        for cfg in both() {
            let (o, w) = (parts(&cfg), world());
            for x in linspace(-12.0, 12.0, 61) {
                for y in linspace(-12.0, 12.0, 61) {
                    let p = w.p(x, y, top(&cfg) + 0.05);
                    assert!(near(&o, p) > 0.0, "fdm {}: higher than the icicle at {x:.1}, {y:.1}", cfg.fdm);
                }
            }
            for a in linspace(0.0, TAU, 200) {
                for z in linspace(1.2, 28.0, 110) {
                    let p = w.p(12.3 * a.cos(), 12.3 * a.sin(), z);
                    assert!(near(&o, p) > 0.0, "fdm {}: cut at {:.0} degrees, {z:.1}", cfg.fdm, a.to_degrees());
                }
            }
        }
    }

    #[test]
    fn what_tells_the_story_is_in_view() {
        // seen from the front and a little above
        let view = v(0.0, -0.94, 0.34).unit();
        let (w, l, k) = (world(), head_frame(), goose_frame());
        let shoe = Local::new(k.p(1.05, -0.3, 0.0), k.r * rot(0.0, 0.0, 14.0), 1.0);
        let points = [
            ("right eye", l.p(-0.72, -2.2, 0.05)),
            ("left eye", l.p(0.72, -2.2, 0.05)),
            ("mouth", l.p(-0.5, -2.35, -1.3)),
            ("goose foot", w.at(WEBBED) + v(0.0, -3.2, 0.7)),
            ("shank", w.at(WEBBED) + v(0.0, -0.25, 1.9)),
            ("her shoe", w.at(SHOE) + v(0.35, -2.2, 1.45)),
            ("the goose's shoe", shoe.p(0.0, -2.2, 1.5)),
            ("the goose's own foot", k.p(-0.9, -1.0, 0.65)),
            ("bill", w.at(BITE) + v(0.5, -0.8, 0.0)),
            ("eggs", w.at(FLAX) + v(0.0, -0.5, 4.9)),
            ("porridge", w.at(BOWL) + v(0.0, -0.2, 1.55)),
            ("point of the knife", knife_frame().p(0.0, 0.2, 6.0) + v(0.0, -0.7, 0.0)),
        ];
        let mut covered = Vec::new();
        for cfg in both() {
            let o = parts(&cfg);
            for (what, q) in points {
                if let Some(t) = linspace(0.1, 20.0, 160).find(|t| inside(&o, q + view * *t)) {
                    covered.push(format!("fdm {}: {what}, {t:.1} mm before it", cfg.fdm));
                }
            }
        }
        assert!(covered.is_empty(), "{covered:#?}");
    }

    #[test]
    fn neighbors_are_apart() {
        let her_shoe: Part = |o, cfg| shoe(o, &Local::new(world().at(SHOE), rot(0.0, 0.0, 10.0), 1.0), 1.8, cfg);
        let checks: [(&str, &[Part], &[Part]); 7] = [
            ("flax and head", &[distaff], &[head, cape]),
            ("goose and her feet", &[goose_parts], &[webbed_foot, her_shoe]),
            ("spindle, bowl and feet", &[leftovers], &[webbed_foot, her_shoe, goose_parts]),
            ("bowl and distaff", &[leftovers], &[distaff]),
            ("bowl and skirt", &[leftovers], &[dress]),
            ("knife and right arm", &[knife], &[distaff, cape, head]),
            ("goose's trunk and skirt", &[|o, _| o.extend(goose::body(&goose_frame()))], &[|o, _| o.push(add(gown(), 0.0))]),
        ];
        let mut touch = Vec::new();
        for cfg in both() {
            for (what, a, b) in checks {
                let (a, b) = (some(&cfg, a), some(&cfg, b));
                let mut best = (f64::INFINITY, V3::splat(0.0));
                for x in linspace(-11.0, 11.0, 56) {
                    for y in linspace(-11.0, 8.0, 48) {
                        for z in linspace(0.6, 28.0, 69) {
                            let p = world().p(x, y, z);
                            let d = near(&a, p);
                            if d < best.0 {
                                let d = d.max(near(&b, p));
                                if d < best.0 {
                                    best = (d, v(x, y, z));
                                }
                            }
                        }
                    }
                }
                if best.0 <= 0.18 {
                    touch.push(format!("fdm {}: {what} at {:.1?} ({:.2})", cfg.fdm, best.1, best.0));
                }
            }
        }
        assert!(touch.is_empty(), "{touch:#?}");
    }
}
