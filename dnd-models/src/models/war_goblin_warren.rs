//! Goblinoid War Camp (#189), batch 2: Goblin Warren Entrance (#194), 3x2. A mound of earth 47 mm high with a tunnel mouth
//! in front and another at the right end, both 13 mm wide and 21 mm high for Small figures, and a bolt-hole 8 mm wide on the
//! left. The tunnels meet in a round den 50 x 31 mm with a nest, loot and a fire. An alarm of pots and bones hangs before
//! the front mouth. Pieces: `base`, the mound up to 29 mm; `top`, the rest of it with a hollow that rises at 45 degrees,
//! which lifts off.
//!
//! Detail pass (#2660): a giant mole has come up through the top of the mound. It wears spectacles and brings its new neighbors a
//! present: an earthworm with a bow. The goblin on watch has fled up the dead tree. Both are on `top`.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{V3, linspace, rot, v};
use crate::kits::place::Local;
use crate::kits::infernal::{bone, flame, horned_skull};
use crate::kits::steppe_camp::{rock, sack};
use crate::kits::underdark::{filled, lathe};
use crate::kits::village::{G, at, bx, chain, cyl, cylinder, diff, hull, make_room, prism, relief_slab, rod, section, solid, sphere, torus, union};
use crate::kits::village_base::barrel;
use crate::kits::village_props::skull;
use crate::kits::war::{
    DEEP, LIP, LIP_T, Mood, Mud, PH, along, clan_mark, cleaver, goblin_head, iron_plate, log, mud, put, round_shield, sleeping_place,
    stake, tie, trophy_pole,
};
use crate::kits::war_goblin::{alarm, pot};
use crate::rng::Rng;
use crate::sdf::{Field, Op, Ring, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half sides of the plate.
const CX: f64 = 1.5 * G;
const CY: f64 = G;
/// Height at which things are set down.
const Z: f64 = PH - 0.3;
/// Half length, half width and height of the mound over the mud.
const HX: f64 = 35.6;
const HY: f64 = 24.2;
const H: f64 = 45.5;
/// Height at which the top lifts off.
const CUT: f64 = 29.0;
/// Half length of the ridge on the inside of the top.
const RIDGE: f64 = 9.6;
/// Half length and half width of the den.
const DEN: [f64; 2] = [25.0, 15.6];
/// x of the front mouth, y of the right one.
const FRONT: f64 = -15.0;
const RIGHT: f64 = 1.0;
/// Distance of the timber frames of the mouths from the middle: there the mound is 26 mm high.
const FRAME: [f64; 2] = [19.9, 31.0];
/// Upper end of the smoke hole.
const SMOKE: [f64; 2] = [5.0, 1.0];

/// Where the mole comes up, and its turn: it faces the tree.
const MOLE: [f64; 3] = [-1.0, -6.0, -105.0];

/// The earth of the mound: its surface with lumps and washed-out gullies.
struct Mound {
    waves: Vec<[f64; 4]>,
}

impl Mound {
    fn new(rng: &mut Rng) -> Mound {
        let waves = (0..9)
            .map(|k| {
                let (a, f) = (rng.uniform(0.0, 2.0 * PI), 0.22 * 1.32f64.powi(k));
                [f * a.cos(), f * a.sin(), rng.uniform(0.0, 2.0 * PI), 0.6 / (1.0 + 0.7 * k as f64)]
            })
            .collect();
        Mound { waves }
    }
    /// Height of the surface over z = 0; below the mud outside the mound.
    fn top(&self, x: f64, y: f64) -> f64 {
        let q = (x.abs() / HX).powf(2.6) + (y.abs() / HY).powf(2.6);
        if q >= 1.0 {
            return DEEP - 0.3;
        }
        let rough: f64 = self.waves.iter().map(|w| w[3] * (w[0] * x + w[1] * y + w[2]).sin()).sum();
        let a = (y / HY).atan2(x / HX);
        let gully = 0.7 * (7.0 * a + 1.3 * (0.35 * (x + y)).sin()).cos().abs().sqrt() - 0.4;
        (PH - 1.2 + (H + 1.2) * (1.0 - q).powf(0.45) + (rough + gully) * (1.0 - q).min(0.25) * 4.0).max(DEEP - 0.3)
    }
    /// Point of the surface in the direction `a` (degrees from +X), `f` of the way to the edge, `dz` over it.
    fn at(&self, a: f64, f: f64, dz: f64) -> V3 {
        let (s, c) = a.to_radians().sin_cos();
        let (x, y) = (f * HX * c, f * HY * s);
        v(x, y, self.top(x, y) + dz)
    }
    fn solid(&self, cfg: &Cfg) -> Manifold {
        let step = cfg.vox(cfg.pick(0.5, 0.7));
        let line = |h: f64| linspace(-h, h, (2.0 * h / step) as usize + 1).collect::<Vec<f64>>();
        relief_slab(&line(HX + 0.5), &line(HY + 0.5), 0.4, |x, y| self.top(x, y))
    }
}

/// Height of the inside of the top along its ridge: it rises from the lip at 45 degrees.
fn peak() -> f64 {
    CUT + DEN[1] - 1.9
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(194);
    let mound = Mound::new(&mut rng);
    let earth = mound.solid(cfg);
    let base = base(cfg, &mut rng, &mound, &earth);
    let mut pieces = vec![("base", base), ("top", top(cfg, &mut rng, &mound, &earth))];
    make_room(&mut pieces, "top", "base", 40.0, 60.0);
    filled(pieces)
}

/// Upright elliptic cylinder that is smaller than the den by `inset`.
fn oval(cfg: &Cfg, inset: f64, z0: f64, z1: f64) -> Manifold {
    cylinder(z1 - z0, 1.0, 1.0, cfg.seg(96)).scale(DEN[0] - inset, DEN[1] - inset, 1.0).translate(0.0, 0.0, z0)
}

/// The den, cut from the earth: rough walls, smooth where the lip of the top goes.
fn den(cfg: &Cfg) -> Manifold {
    let n = cfg.seg(120);
    let wall: Vec<[f64; 2]> = (0..n)
        .map(|k| {
            let a = 2.0 * PI * k as f64 / n as f64;
            let d = 0.35 * (9.0 * a + 0.7).sin() + 0.25 * (17.0 * a).sin() - 0.6;
            [(DEN[0] + d) * a.cos(), (DEN[1] + d) * a.sin()]
        })
        .collect();
    let split = CUT - LIP - 1.4;
    union(&[
        Manifold::extrude(&section(&wall), split - 0.8).translate(0.0, 0.0, 0.9),
        oval(cfg, 0.0, split, CUT + 1.0),
    ])
}

/// Tunnel along +Y from y = 0 to l: 14 mm wide, 22 mm high, its roof two planes at 52 degrees.
fn tunnel(l: f64) -> Manifold {
    let p = [[-7.0, 0.9], [7.0, 0.9], [7.0, PH + 15.0], [1.5, PH + 22.0], [-1.5, PH + 22.0], [-7.0, PH + 15.0]];
    prism(&p, 0.0, l).rotate(0.0, 0.0, 90.0)
}

fn base(cfg: &Cfg, rng: &mut Rng, mound: &Mound, earth: &Manifold) -> Manifold {
    let ground = Mud {
        level: &[],
        ruts: &[],
        prints: &[
            [FRONT - 1.8, -23.6, 86.0, 3.4], [FRONT + 1.6, -20.4, 95.0, 3.4], [FRONT - 1.4, -16.6, 84.0, 3.4], [FRONT + 1.8, -12.6, 92.0, 3.4],
            [36.4, RIGHT + 1.6, 175.0, 3.4], [32.4, RIGHT - 1.4, 184.0, 3.4], [28.0, RIGHT + 1.6, 176.0, 3.4], [-8.0, -6.0, 40.0, 3.4],
            [-3.0, -2.6, 25.0, 3.4], [14.0, 0.6, 178.0, 3.4], [-36.4, 9.0, 10.0, 3.0],
        ],
        pits: &[],
    };
    // bolt-hole: from the den up to the outside, behind the left end
    let hole = rod(v(-20.0, 3.0, PH + 4.2), v(-42.0, 9.6, PH + 6.6), 4.0, cfg.seg(40));
    let cuts = [
        den(cfg),
        tunnel(30.0).translate(FRONT, -34.0, 0.0),
        tunnel(30.0).rotate(0.0, 0.0, 90.0).translate(46.0, RIGHT, 0.0),
        hole,
    ];
    let low = earth ^ &bx(-CX, CX, -CY, CY, 0.0, CUT);
    let mut parts = vec![mud(cfg, CX, CY, rng, &ground), diff(&low, &cuts)];
    // the mouths: the frame built at y = 0, facing -Y
    parts.push(mouth(cfg, rng).translate(FRONT, -FRAME[0], 0.0));
    parts.push(put(&mouth(cfg, rng), FRAME[1], RIGHT, 0.0, 90.0));
    parts.push(bolt_hole(cfg, rng));
    parts.extend(shoring(cfg, rng));
    parts.extend(nest(cfg, rng));
    parts.extend(outside(cfg, rng, mound));
    &union(&parts) ^ &bx(-CX, CX, -CY, CY, 0.0, 60.0)
}

/// Frame of crooked logs round a tunnel mouth, with boards that hold back the earth beside it, a clan mark on a plank and a
/// skull over it. Nothing reaches the cut.
fn mouth(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out = Vec::new();
    for q in [-1.0, 1.0] {
        out.push(log(cfg, v(q * 8.3, 0.0, DEEP), v(q * 8.3, 0.2, PH + 17.6), 1.45, rng));
        out.push(log(cfg, v(q * 8.9, 0.1, PH + 15.8), v(-q * 0.8, 0.1, PH + 25.0), 1.3, rng));
        // further in, a second pair of posts
        out.push(log(cfg, v(q * 7.6, 4.4, DEEP), v(q * 7.6, 4.4, PH + 15.4), 1.1, rng));
        // retaining boards, stepped down with the slope
        for (i, h) in [15.0, 11.4, 7.4].into_iter().enumerate() {
            let x = 10.6 + 2.0 * i as f64;
            let (a, b) = (q * (x - 1.0), q * (x + 0.8));
            out.push(bx(a.min(b), a.max(b), -0.6 - 0.25 * i as f64, 1.4, DEEP, PH + h + rng.uniform(-0.6, 0.6)));
        }
        out.push(log(cfg, v(q * 8.0, -0.9, PH + 6.0), v(q * 15.4, -0.9, PH + 5.2), 0.8, rng));
        out.push(tie(cfg, v(q * 8.3, 0.0, PH + 15.6), v(0.0, 0.0, 1.0), 1.5));
    }
    out.push(log(cfg, v(-10.2, -0.2, PH + 16.6), v(-6.4, -0.2, PH + 18.6), 1.0, rng));
    // a board between the rafters, over the way in, with a mark and a skull
    let gable = [[-4.0, PH + 21.4], [4.0, PH + 21.4], [0.0, PH + 25.2]];
    out.push(prism(&gable, -0.6, 1.6).rotate(0.0, 0.0, 90.0));
    out.push(horned_skull(cfg, 0.0, -1.2, PH + 21.2, 1.25, 0.0, true));
    union(&out)
}

/// Rim of stones round the bolt-hole and its lid of planks, thrown open beside it.
fn bolt_hole(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (a, b) = (v(-20.0, 3.0, PH + 4.2), v(-42.0, 9.6, PH + 6.6));
    let mut stones = vec![torus(4.8, 0.9, 12, cfg.seg(40))];
    for k in 0..9 {
        let t = 2.0 * PI * k as f64 / 9.0;
        let r = rng.uniform(1.5, 1.9);
        stones.push(rock(cfg, 5.0 * t.cos(), 5.0 * t.sin(), 0.0, r, rng, 1.0, 0.12));
    }
    // the ring stands where the hole leaves the mound
    let out_at = a.lerp(b, 0.66);
    let ring = &along(&union(&stones), out_at, out_at + (b - a)) - &rod(a, b, 3.9, cfg.seg(40));
    let mut lid = vec![cyl(0.0, 0.0, 0.0, 4.4, 1.2, cfg.seg(40))];
    if !cfg.fdm {
        lid = vec![diff(&lid[0], &[-2.0, 0.2, 2.2].map(|x| bx(x - 0.15, x + 0.15, -5.0, 5.0, 0.95, 2.0)))];
    }
    lid.push(bx(-3.8, 3.8, -0.7, 0.7, 1.0, 2.0).rotate(0.0, 0.0, 14.0));
    lid.push(chain(&[v(-1.2, 2.2, 1.0), v(0.0, 2.4, 2.2), v(1.2, 2.2, 1.0)], &[cfg.pick(0.45, 0.6)], 10));
    // it leans on the slope behind the hole, its lower edge in the mud
    let lid = union(&lid).rotate(0.0, -62.0, -36.0).translate(-32.4, 17.6, PH + 3.1);
    union(&[ring, lid, rock(cfg, -30.2, 15.8, PH + 0.8, 2.6, rng, 1.0, 0.1)])
}

/// Posts round the wall of the den, with planks behind some of them and roots.
fn shoring(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    let on = |a: f64, d: f64| {
        let (s, c) = f64::to_radians(a).sin_cos();
        [(DEN[0] - d) * c, (DEN[1] - d) * s]
    };
    let top = CUT - LIP - 1.6;
    for a in [28.0, 62.0, 100.0, 138.0, 208.0, 278.0, 322.0] {
        let [x, y] = on(a, 0.7);
        out.push(log(cfg, v(x, y, DEEP), v(x, y, top), 1.35, rng));
        // a wedge of wood under the roof
        let [u, w] = on(a, 1.5);
        out.push(hull(&[sphere(0.9, 12).translate(x, y, top - 0.9), sphere(0.7, 12).translate(u, w, top - 0.7)]));
    }
    for (a, b, z) in [(62.0, 100.0, 15.0), (100.0, 138.0, 18.0), (278.0, 322.0, 13.0), (278.0, 322.0, 20.0)] {
        // a pole from post to post; the wall bulges out behind it
        let (p, q) = (on(a, 1.3), on(b, 1.3));
        out.push(log(cfg, v(p[0], p[1], z), v(q[0], q[1], z + rng.uniform(-0.8, 0.8)), 0.95, rng));
    }
    for (a, z, l) in [(45.0, 21.0, 9.0), (82.0, 23.0, 7.0), (118.0, 12.0, 6.0), (155.0, 22.0, 9.0), (300.0, 9.0, 4.0), (345.0, 24.0, 6.0)] {
        let p = |da: f64, d: f64, dz: f64| {
            let [x, y] = on(a + da, d);
            v(x, y, z - dz)
        };
        let r = cfg.pick(0.6, 0.7);
        out.push(chain(&[p(0.0, -0.8, -1.0), p(1.6, 0.9, 0.2 * l), p(-1.0, 0.7, 0.6 * l), p(2.4, 0.5, l)], &[r + 0.3, r + 0.1, r, r - 0.1], 12));
    }
    out
}

/// In the den: three beds round a heap of bedding on the left, loot at the back, a fire with a pot at the front.
fn nest(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for (x, y, a) in [(-16.6, 4.6, 62.0), (-8.6, 9.0, 8.0), (-18.4, -3.6, 98.0)] {
        out.push(put(&sleeping_place(cfg, 6.2, 9.6, rng), x, y, Z, a));
    }
    // loot: a heap of coins with a crown, a cup, a sword and a shield in it
    let (x, y) = (5.0, 9.8);
    let mut heap = vec![&sphere(1.0, cfg.seg(32)).scale(5.0, 3.9, 2.8) ^ &bx(-6.0, 6.0, -5.0, 5.0, -0.5, 4.0)];
    let on = |a: f64, d: f64| v(5.0 * d * a.cos(), 3.9 * d * a.sin(), 2.8 * (1.0 - d * d).max(0.0).sqrt());
    for k in 0..cfg.choose(46, 26) {
        // coins spread evenly over the heap, each tilted with its slope
        let (a, d) = (2.4 * k as f64, (0.94 * (k as f64 + 0.5) / cfg.choose(46.0, 26.0)).sqrt());
        let p = on(a, d);
        let n = v(p[0] / 25.0, p[1] / 15.2, p[2] / 7.8).unit() + v(rng.uniform(-0.2, 0.2), rng.uniform(-0.2, 0.2), 0.0);
        heap.push(along(&cyl(0.0, 0.0, -0.5, cfg.pick(0.85, 1.0), cfg.pick(0.75, 0.95), 14), p, p + n));
    }
    let cup = lathe(cfg, &[[0.0, 0.0], [1.0, 0.0], [0.5, 0.6], [0.5, 1.4], [1.3, 2.3], [1.35, 3.4], [0.0, 3.0]], 0.0, 0.0, 0.0, 24);
    heap.push(cup.rotate(14.0, 10.0, 0.0).translate(-1.9, -1.3, 1.9));
    let mut crown = vec![&cyl(0.0, 0.0, 0.0, 1.7, 1.2, 28) - &cyl(0.0, 0.0, 0.5, 1.7 - cfg.pick(0.7, 1.0), 2.0, 28)];
    for k in 0..6 {
        let a = PI * k as f64 / 3.0;
        let r = 1.7 - cfg.pick(0.35, 0.5);
        crown.push(cylinder(1.5, cfg.pick(0.5, 0.6), cfg.pick(0.32, 0.5), 10).translate(r * a.cos(), r * a.sin(), 0.8));
    }
    heap.push(union(&crown).rotate(8.0, -12.0, 0.0).translate(1.6, -0.4, 2.2));
    heap.push(cleaver(cfg, 10.0).rotate(0.0, 200.0, 20.0).translate(-0.6, 1.4, 10.0));
    out.push(union(&heap).translate(x, y, Z));
    // chest with its lid broken off, full of coins
    let chest = union(&[
        diff(&bx(-2.8, 2.8, -1.9, 1.9, -0.3, 3.6), &[bx(-2.0, 2.0, -1.1, 1.1, 2.6, 5.0)]),
        bx(-3.0, 3.0, -2.1, 2.1, 0.4, 1.2),
        bx(-0.7, 0.7, -2.5, 0.0, 1.8, 3.2),
        sphere(0.7, 12).translate(-1.0, 0.2, 2.9),
        sphere(0.8, 12).translate(0.4, -0.2, 2.8),
        sphere(0.6, 12).translate(1.3, 0.3, 2.8),
    ]);
    out.push(put(&chest, 13.6, 8.4, Z, -28.0));
    out.push(barrel(cfg, 0.4, -11.4, Z, 2.0, 5.2));
    out.push(sack(cfg, -4.6, -11.0, Z, 190.0, 0.9));
    // fire
    let (x, y) = (9.6, -8.6);
    for k in 0..8 {
        let a = 2.0 * PI * k as f64 / 8.0;
        out.push(rock(cfg, x + 3.0 * a.cos(), y + 3.0 * a.sin(), PH + 0.2, 1.25, rng, 0.85, 0.1));
        if k % 3 == 0 {
            out.push(log(cfg, v(x + 2.4 * a.cos(), y + 2.4 * a.sin(), PH + 0.3), v(x - 0.4 * a.cos(), y - 0.4 * a.sin(), PH + 1.0), 0.8, rng));
            out.push(flame(cfg, x + 1.4 * (a + 0.5).cos(), y + 1.4 * (a + 0.5).sin(), PH, 3.0, 0.9, rng, 4));
        }
    }
    // the pot hangs from a stick between two forked stakes
    let z = PH + 10.4;
    for q in [-1.0, 1.0] {
        out.push(log(cfg, v(x + q * 4.6, y, DEEP), v(x + q * 4.4, y, z + 0.4), 0.9, rng));
        out.push(stake(cfg, v(x + q * 4.4, y, z - 1.0), v(x + q * 5.0, y - 0.8, z + 1.8), 0.65));
    }
    out.push(chain(&[v(x - 5.4, y, z), v(x + 5.4, y, z)], &[0.65], 12));
    out.push(pot(cfg, 2.3).translate(x, y, z + 0.2));
    out
}

/// The alarm before the front mouth, props at the right one, stones, bones and stakes round the foot of the mound.
fn outside(cfg: &Cfg, rng: &mut Rng, mound: &Mound) -> Vec<Manifold> {
    let mut out = Vec::new();
    let (y, z) = (-23.4, 35.0);
    let ends = [FRONT - 11.6, FRONT + 11.6];
    for x in ends {
        out.push(log(cfg, v(x, y, DEEP), v(x, y, z + 2.0), 1.15, rng));
        out.push(tie(cfg, v(x, y, z), v(0.0, 0.0, 1.0), 1.15));
        out.push(skull(cfg, x, y, z + 2.8, 2.6, 10.0));
    }
    out.push(alarm(cfg, v(ends[0], y, z), v(ends[1], y, z), 1.6, 5));
    // the cord goes on along the front to a stake at the corner
    let far = v(35.0, -22.0, 24.0);
    out.push(log(cfg, far.with_z(DEEP), far.with_z(26.0), 1.1, rng));
    out.push(alarm(cfg, v(ends[1], y, z), far, 2.2, 7));
    out.push(tie(cfg, far, v(0.0, 0.0, 1.0), 1.1));
    // stones in the slope, below the cut
    for (a, f) in [(-52.0, 0.95), (-40.0, 0.9), (-28.0, 0.97), (32.0, 0.95), (50.0, 0.9), (68.0, 0.95), (88.0, 0.9), (108.0, 0.96), (126.0, 0.9), (214.0, 0.95), (196.0, 0.93)] {
        let p = mound.at(a, f, -0.5);
        if p[2] < CUT - 3.0 {
            out.push(rock(cfg, p[0], p[1], p[2], rng.uniform(1.7, 2.6), rng, 0.85, 0.15));
        }
    }
    for (x, y, a) in [(8.0, -23.6, 12.0), (-33.0, -21.0, 60.0), (20.0, -23.8, -24.0), (-12.0, 24.0, 6.0), (35.6, 14.0, 100.0)] {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.6;
        out.push(bone(cfg, v(x, y, PH + 0.2) - d, v(x, y, PH + 0.2) + d, 0.55));
    }
    for (x, y, dx) in [(-35.4, -14.0, -1.2), (-36.0, -9.6, -1.0), (-35.8, -5.0, -1.0), (34.6, 20.4, 1.4), (30.4, 22.4, 1.0)] {
        out.push(stake(cfg, v(x, y, DEEP), v(x + dx, y, PH + rng.uniform(7.6, 10.0)), 0.95));
    }
    out.push(barrel(cfg, 34.6, -13.4, Z, 2.3, 6.0));
    out.push(round_shield(cfg, 2.9).rotate(-14.0, 0.0, 90.0).translate(35.0, -9.4, PH + 3.0));
    out
}

fn top(cfg: &Cfg, rng: &mut Rng, mound: &Mound, earth: &Manifold) -> Manifold {
    let lip = &oval(cfg, 0.35, CUT - LIP, CUT + 1.0) - &oval(cfg, 0.35 + LIP_T, CUT - LIP - 1.0, CUT + 2.0);
    let inner = oval(cfg, 0.35 + LIP_T, CUT - 0.02, CUT);
    // the inside rises from the lip to a ridge, at 45 degrees or more on all sides
    let hollow = hull(&[inner, bx(-RIDGE, RIDGE, -0.2, 0.2, peak() - 0.02, peak())]);
    let smoke = cyl(SMOKE[0], SMOKE[1], CUT + 5.0, 1.7, 40.0, cfg.seg(28));
    let shell = diff(&(earth ^ &bx(-CX, CX, -CY, CY, CUT, 90.0)), &[hollow, smoke.clone()]);
    let mut out = vec![shell, lip];
    // chimney: a pot without a bottom, in a ring of stones
    let foot = mound.top(SMOKE[0], SMOKE[1]) - 0.8;
    let jar = [[1.7, 0.0], [3.2, 0.0], [3.3, 2.4], [2.7, 4.0], [3.1, 4.6], [3.1, 5.4], [1.7, 5.4]];
    out.push(lathe(cfg, &jar, SMOKE[0], SMOKE[1], foot, 40));
    for k in 0..7 {
        let a = 2.0 * PI * k as f64 / 7.0;
        let (x, y) = (SMOKE[0] + 3.9 * a.cos(), SMOKE[1] + 3.9 * a.sin());
        out.push(diff(&rock(cfg, x, y, mound.top(x, y) + 0.1, 1.4, rng, 0.85, 0.1), &[smoke.clone()]));
    }
    // stump of a dead tree with roots that hold the mound together
    let (sx, sy) = (-9.0, 1.5);
    let z = mound.top(sx, sy);
    let trunk = [v(sx, sy, z + 0.3), v(sx - 0.4, sy, z + 3.4), v(sx - 0.8, sy + 0.4, z + 8.0)];
    out.push(chain(&trunk, &[3.0, 2.3, 1.9], cfg.seg(28)));
    for (dx, dy, h) in [(-1.1, 0.4, 3.4), (0.7, 0.9, 2.2), (0.2, -1.0, 4.4)] {
        let p = trunk[2] + v(dx, dy, 0.0);
        out.push(chain(&[p, p + v(0.2 * dx, 0.2 * dy, h)], &[0.9, cfg.pick(0.35, 0.5)], 10));
    }
    let branch = [trunk[1] + v(0.0, 0.0, 1.6), v(sx - 4.6, sy - 1.0, z + 8.0), v(sx - 7.4, sy - 0.6, z + 12.4), v(sx - 10.4, sy - 1.6, z + 14.0)];
    out.push(chain(&branch, &[1.3, 1.0, 0.8, cfg.pick(0.5, 0.6)], 14));
    out.push(chain(&[branch[2], branch[2] + v(0.6, 0.6, 3.6)], &[0.75, cfg.pick(0.4, 0.5)], 10));
    // the goblin on watch, between the splinters at the top of the trunk
    out.push(put(&treed_goblin(cfg), trunk[2][0], trunk[2][1], trunk[2][2] + 1.2, 48.0));
    out.extend(molehill(cfg, mound));
    // one of the alarm's bones for luck
    out.push(at(&union(&[chain(&[v(0.0, 0.0, 0.0), v(0.0, 0.0, -2.4)], &[cfg.pick(0.45, 0.6)], 10), skull(cfg, 0.0, 0.0, -3.4, 2.8, -30.0)]), branch[2]));
    for k in 0..7 {
        let a = 2.0 * PI * k as f64 / 7.0 + 0.3;
        let l = rng.uniform(8.0, 12.0);
        let mut pts = Vec::new();
        for i in 0..=5 {
            let d = 1.8 + l * i as f64 / 5.0;
            let b = a + 0.16 * (1.7 * i as f64 + k as f64).sin();
            let (x, y) = (sx + d * b.cos(), sy + d * b.sin());
            pts.push(v(x, y, mound.top(x, y) + 0.25));
        }
        let rs = [1.5, 1.25, 1.05, 0.9, 0.75, 0.6].map(|r| cfg.r_haft(r));
        out.push(chain(&pts, &rs, 12));
    }
    // stones, bones and tufts of stiff grass in the slope
    for a in [8.0, 38.0, 66.0, 96.0, 128.0, 170.0, 206.0, 238.0, 268.0, 300.0, 334.0] {
        let p = mound.at(a, rng.uniform(0.52, 0.72), 0.0);
        if p[2] > CUT + 3.0 {
            out.push(rock(cfg, p[0], p[1], p[2] - 0.3, rng.uniform(1.5, 2.4), rng, 0.85, 0.15));
        }
    }
    for a in [22.0, 52.0, 82.0, 112.0, 148.0, 188.0, 222.0, 254.0, 284.0, 318.0, 350.0] {
        let p = mound.at(a, rng.uniform(0.45, 0.66), -0.6);
        for k in 0..5 {
            let b = 2.0 * PI * k as f64 / 5.0 + a;
            let blade = cylinder(rng.uniform(2.6, 3.6), 0.6, cfg.pick(0.35, 0.5), 8);
            out.push(along(&blade, p + v(0.4 * b.cos(), 0.4 * b.sin(), 0.0), p + v(0.9 * b.cos(), 0.9 * b.sin(), 1.6)));
        }
    }
    // a trophy pole at the right end, and scrap iron and a mark where the rain has washed out a hole
    let (x, y) = (17.0, 2.0);
    out.push(trophy_pole(cfg, 17.0, rng).translate(x, y, mound.top(x, y) - 1.4));
    for (x, y, m) in [(2.0, -14.0, iron_plate(cfg, 6.0, 4.8, rng)), (14.0, -11.0, clan_mark(cfg, 1, 3.2))] {
        // lie in the slope, which falls toward -Y
        let k = (mound.top(x, y + 1.6) - mound.top(x, y - 1.6)) / 3.2;
        out.push(m.rotate(k.atan().to_degrees() - 90.0, 0.0, 0.0).translate(x, y, mound.top(x, y) + 0.3));
    }
    &union(&out) ^ &bx(-CX, CX, -CY, CY, CUT - LIP, 90.0)
}

/// The goblin on watch, facing -Y: it crouches on the broken trunk with its arms round the longest splinter. The origin is
/// 1.2 mm over the end of the trunk's axis.
fn treed_goblin(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        chain(&[v(0.0, 0.4, 1.3), v(0.0, 0.0, 4.2)], &[1.4, 1.2], s),
        // skirts of its tunic
        e([0.0, 0.4, 1.0], [1.75, 1.7, 0.9]),
        goblin_head(cfg, Mood::Terror, [v(2.4, 0.6, -0.3), v(3.2, 0.9, -1.1)]).translate(0.1, -0.3, 6.4),
    ];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 0.8, 0.2, 1.2), v(q * 1.9, -1.2, 2.5), v(q * 1.4, -1.3, 0.1)], &[0.88, 0.7, 0.58], s));
        out.push(e([q * 1.35, -1.5, -0.3], [0.68, 0.95, 0.55]));
        let hand = v(-0.5 + 0.35 * q, -1.75, 2.9 + 0.35 * q);
        out.push(chain(&[v(q * 1.2, -0.1, 4.0), v(q * 2.2, -1.2, 3.3), hand], &[0.66, 0.58, 0.55], s));
        out.push(e([hand[0], hand[1], hand[2]], [0.8, 0.6, 0.6]));
    }
    union(&out)
}

/// The mole in its heap of fresh earth.
fn molehill(cfg: &Cfg, mound: &Mound) -> Vec<Manifold> {
    let [x, y, turn] = MOLE;
    let ground = mound.top(x, y);
    let mut out = vec![mole(cfg, &Local::new(v(x, y, ground), rot(0.0, 0.0, turn), 1.0))];
    // numbers of its own, so that the rest of the mound stays as it was
    let rng = &mut Rng::new(2660);
    for k in 0..11 {
        let a = 2.0 * PI * k as f64 / 11.0;
        let (d, r) = (3.5 + 0.7 * (k % 2) as f64, rng.uniform(1.3, 1.9));
        let (u, w) = (x + d * a.cos(), y + d * a.sin());
        out.push(rock(cfg, u, w, mound.top(u, w) + 0.3, r, rng, 0.85, 0.15));
    }
    out
}

/// Mole as large as the goblins, out of the earth down to its belly, facing -Y of k: spectacles on its snout, and in its
/// digging hands an earthworm with a bow. 9 mm high over the origin.
fn mole(cfg: &Cfg, k: &Local) -> Manifold {
    let claw = cfg.r_feature(0.27);
    let wire = cfg.pick(0.32, 0.5);
    let mut o: Vec<Op> = vec![
        add(k.ell([0.0, 0.3, 2.4], [3.1, 2.9, 4.0]), 0.0),
        add(k.ell([0.0, -1.2, 6.5], [2.1, 2.3, 1.95]), 0.9),
        // snout and nose
        add(k.cone([0.0, -2.6, 6.6], [0.0, -5.0, 7.3], 1.25, 0.65), 0.5),
        add(k.sphere([0.0, -5.4, 7.45], 0.78), 0.08),
    ];
    for q in [-1.0, 1.0] {
        // arm and broad hand, its palm up
        o.push(add(k.cone([2.4 * q, -0.9, 4.2], [1.9 * q, -3.3, 3.9], 1.25, 0.9), 0.4));
        o.push(add(k.ell([1.75 * q, -4.3, 4.0], [1.35, 1.3, 0.62]), 0.25));
        for t in cfg.choose(vec![-1.0, -0.33, 0.33, 1.0], vec![-0.9, 0.0, 0.9]) {
            let x = 1.75 * q + 0.95 * t;
            o.push(add(k.cone([x, -5.1, 4.05], [x + 0.35 * t, -6.7 + 0.35 * t * t, 4.5], 0.42, claw), 0.1));
        }
        // whiskers would be too thin; pads beside the nose, two nostrils
        o.push(add(k.ell([0.5 * q, -4.6, 6.95], [0.5, 0.6, 0.42]), 0.15));
        o.push(sub(k.sphere([0.3 * q, -6.1, 7.6], cfg.pick(0.2, 0.25)), 0.03));
    }
    // the worm across both hands, one end raised
    let worm = [
        [-3.5, -4.9, 2.7], [-3.0, -4.7, 4.3], [-1.8, -4.5, 4.95], [0.0, -4.6, 5.05], [1.8, -4.5, 4.95], [3.2, -4.8, 5.3], [3.7, -5.0, 6.7], [3.1, -5.2, 7.7],
    ];
    o.push(add(k.vine(&worm, &[0.42, 0.52, 0.55, 0.55, 0.55, 0.55, 0.52, 0.5].map(|r| cfg.r_feature(r))), 0.04));
    if !cfg.fdm {
        // rings of the worm
        for w in worm[1..7].windows(2) {
            for f in [0.0, 0.33, 0.67] {
                let p = [0, 1, 2].map(|i| w[0][i] + f * (w[1][i] - w[0][i]));
                let d = [0, 1, 2].map(|i| w[1][i] - w[0][i]);
                o.push(sub(Ring(k.p(p[0], p[1], p[2]), k.dir(d[0], d[1], d[2]), 0.68, 0.15), 0.04));
            }
        }
    }
    // the bow
    o.push(add(k.sphere([0.0, -5.2, 5.1], 0.5), 0.05));
    for q in [-1.0, 1.0] {
        o.push(add(k.ell_r([0.95 * q, -5.3, 5.35], [0.85, 0.4, 0.55], rot(0.0, -20.0 * q, 0.0)), 0.05));
        o.push(add(k.cone([0.2 * q, -5.3, 4.9], [0.65 * q, -5.6, 3.9], 0.35, wire), 0.05));
    }
    // spectacles: two thick lenses with rims, a bridge and temples. The eyes behind them are shut
    let look = [0.0, -0.9, 0.44];
    for q in [-1.0, 1.0] {
        let c = [1.05 * q, -3.05, 7.75];
        o.push(add(k.cone(c, [c[0], c[1] + 1.0, c[2] - 0.4], 0.7, 0.7), 0.05));
        o.push(add(Ring(k.p(c[0], c[1], c[2]), k.dir(look[0], look[1], look[2]), 0.85, wire), 0.02));
        o.push(add(k.cone([1.85 * q, -2.9, 7.7], [1.95 * q, -0.8, 7.4], wire, wire), 0.05));
    }
    o.push(add(k.cone([-0.35, -3.2, 7.95], [0.35, -3.2, 7.95], wire, wire), 0.05));
    solid(Field::from_ops(&o, cfg.vox(0.12), 0.6))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Earth remains round the den at the cut, and over the hollow of the top.
    #[test]
    fn earth_is_thick_enough() {
        let mound = Mound::new(&mut Rng::new(194));
        let mut least = [99.0f64; 2];
        for k in 0..360 {
            let (s, c) = (k as f64).to_radians().sin_cos();
            // 3 mm outside the den
            least[0] = least[0].min(mound.top((DEN[0] + 3.0) * c, (DEN[1] + 3.0) * s) - CUT);
            // the hollow is the hull of its edge and its ridge: `f` of the way from the one to the other
            for f in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let edge = [(DEN[0] - 1.95) * c, (DEN[1] - 1.95) * s];
                let (x, y) = (edge[0] * (1.0 - f) + RIDGE * c.signum() * f, edge[1] * (1.0 - f));
                least[1] = least[1].min(mound.top(x, y) - (CUT + f * (peak() - CUT)));
            }
        }
        assert!(least[0] > 0.0 && least[1] > 1.6, "{least:?}");
    }

    fn bodies(m: &Manifold) -> usize {
        m.status().unwrap();
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// Goblin and mole are one body each. The mole stands in the earth and does not reach the hollow under it.
    #[test]
    fn the_new_neighbor_has_room() {
        let mound = Mound::new(&mut Rng::new(194));
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            assert_eq!(bodies(&treed_goblin(cfg)), 1, "goblin, fdm {fdm}");
            let hill = molehill(cfg, &mound);
            assert_eq!(bodies(&hill[0]), 1, "mole, fdm {fdm}");
            let b = crate::kits::village::bounds(&union(&hill));
            // the hollow falls at 45 degrees from its ridge at y = 0
            assert!(b[2] > peak() - 1.0 && b[2] > mound.top(MOLE[0], MOLE[1]) - 4.0, "{b:?}, fdm {fdm}");
        }
    }
}
