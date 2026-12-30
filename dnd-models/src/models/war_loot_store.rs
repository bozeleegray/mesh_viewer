//! Goblinoid War Camp (#189), batch 7: Plunder Store (#210), 2x2. A hut of scrap timber whose right wall is a robbed wagon,
//! tipped on its side: its underside with the axles faces out, its upper side board is a shelf inside. Pieces: `base`, with the
//! loot, a stolen statue and a guard post; `door`, a scrap door with chain and padlock, which stands in the doorway on two pegs and
//! can be taken out; `roof`, a gable of stitched hides, which lifts off.
//!
//! One of the stolen chests is a mimic. A goblin that wanted more coins is stuck in it up to the hips, and a small mimic
//! waits on the crate for its turn. The guard outside has heard the screams and covers its ears.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{linspace, v};
use crate::kits::infernal::{bone, horned_skull};
use crate::kits::mountain::statue;
use crate::kits::steppe_camp::{self, big_wheel, rock, sack};
use crate::kits::swamp::crate_box;
use crate::kits::underdark::{filled, urn};
use crate::kits::village::{G, T, bx, chain, cone, cyl, cyl_x, cyl_y, diff, hull, make_room, on_face, prism, sphere, torus, union};
use crate::kits::village_base::barrel;
use crate::kits::village_props::skull;
use crate::kits::war::{
    DEEP, Gap, Mood, Mud, PH, Roof, banner, boards, clan_mark, goblin_head, iron_plate, log, mud, put, round_shield, spear, stake, tie,
    timber_face, trophy_pole,
};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half side of the plate.
const C: f64 = G;
/// Half width and half depth of the hut (outer faces), and the height of its walls.
const W: f64 = 18.4;
const D: f64 = 17.4;
const ZW: f64 = 40.0;
/// Height at which things are set down.
const Z: f64 = PH - 0.3;
/// Doorway: center, clear width and upper edge. The strips the door leans on take 1.1 mm of the width on each side.
const DOOR: [f64; 3] = [-2.0, 22.0, 33.0];
/// Top of the threshold, room round the door, and the pegs under it: their distance from its middle, radius and depth.
const SILL: f64 = PH + 0.6;
const ROOM: f64 = 0.45;
const PEG: [f64; 3] = [6.0, 1.0, 1.5];
/// Side board of the wagon that serves as a shelf: its top.
const SHELF: f64 = 26.0;

const ROOF: Roof = Roof { hw: D, hl: W, z1: ZW, t: T, over: 1.6 };

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(210);
    let base = base(cfg, &mut rng);
    let door = on_face(&door(cfg, &mut rng).translate(DOOR[0], 0.0, 0.0), "front", 2.0 * W, 2.0 * D);
    let mut pieces = vec![("base", base), ("door", door), ("roof", roof(cfg, &mut rng))];
    make_room(&mut pieces, "roof", "base", 40.0, 60.0);
    filled(pieces)
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let ground = Mud {
        level: &[[-W, W, -D, D]],
        // the wagon was dragged here from the right
        ruts: &[[21.0, 24.6, 24.0, -6.0]],
        prints: &[[-3.6, -23.0, 86.0, 4.2], [0.2, -20.6, 94.0, 4.2], [-3.2, -10.4, 84.0, 4.0], [0.4, -6.4, 97.0, 4.0], [-22.4, 2.0, 88.0, 3.8], [-21.8, 9.0, 92.0, 3.8]],
        pits: &[],
    };
    let mut parts = vec![mud(cfg, C, C, rng, &ground)];
    let gaps: [(&str, f64, Vec<Gap>); 3] = [
        ("front", 2.0 * W, vec![Gap::door(DOOR[0], DOOR[1], DOOR[2])]),
        ("back", 2.0 * W, vec![Gap::slit(5.0, 25.0)]),
        ("left", 2.0 * D, vec![Gap::slit(-9.0, 24.0)]),
    ];
    for (face, l, g) in &gaps {
        parts.push(on_face(&timber_face(cfg, *l, ZW, rng, g, &[15.0]), face, 2.0 * W, 2.0 * D));
    }
    parts.push(on_face(&wagon(cfg, rng), "right", 2.0 * W, 2.0 * D));
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let p = v(sx * (W - 0.4), sy * (D - 0.4), DEEP);
        parts.push(log(cfg, p, p.with_z(ZW - 0.1), 1.9, rng));
    }
    // threshold, and the strips inside that the door leans on
    let half = DOOR[1] / 2.0;
    let mut frame = vec![bx(-half - 0.5, half + 0.5, -1.4, T + 1.4, DEEP, SILL)];
    for q in [-1.0, 1.0] {
        let [a, b] = if q < 0.0 { [-half - 1.0, -half + 1.1] } else { [half - 1.1, half + 1.0] };
        frame.push(bx(a, b, T + 0.1, T + 1.5, DEEP, DOOR[2] + 1.0));
    }
    parts.push(on_face(&union(&frame).translate(DOOR[0], 0.0, 0.0), "front", 2.0 * W, 2.0 * D));
    parts.extend(dressing(cfg, rng));
    parts.extend(loot(cfg, rng));
    parts.extend(guard_post(cfg, rng));
    parts.extend(yard(cfg, rng));
    let holes = [-1.0, 1.0].map(|q| {
        let [x, r, deep] = PEG;
        let hole = cyl(DOOR[0] + q * x, 1.15, SILL - deep - 0.4, r + 0.35, deep + 3.0, cfg.seg(24));
        on_face(&hole, "front", 2.0 * W, 2.0 * D)
    });
    &diff(&union(&parts), &holes) ^ &bx(-C, C, -C, C, 0.0, 90.0)
}

/// Face-local wall made of the wagon: the planks of its bed, two axles, the pole between them and two of its wheels, one on
/// the ground and one hung up; scrap timber above it. Inside, its side board on brackets is a shelf.
fn wagon(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let e = D;
    let mut out = vec![bx(-e, e, 0.0, T, DEEP, ZW), boards(cfg, [-e, e], [SHELF - 0.4, ZW], rng, [0.5, 1.2], true)];
    let inner = boards(cfg, [-e + T, e - T], [SHELF, ZW - 3.4], rng, [0.35, 0.7], false);
    out.push(inner.rotate(0.0, 0.0, 180.0).translate(0.0, T, 0.0));
    // planks along the wagon, seen from both sides
    let n = 5;
    let pitch = (SHELF - DEEP) / n as f64;
    for i in 0..n {
        let z = DEEP + pitch * i as f64;
        let (a, b) = (-e + rng.uniform(0.0, 1.0), e - rng.uniform(0.0, 1.0));
        let t = rng.uniform(0.6, 0.95);
        out.push(bx(a, b, -t, 0.3, z + 0.2, z + pitch - 0.2));
        out.push(bx(-e + T, e - T, T - 0.3, T + 0.45, z + 0.2, z + pitch - 0.2));
    }
    // axles with iron bands and bare ends, and the pole that joins them
    let s = cfg.seg(20);
    for u in [-10.6, 10.6] {
        out.push(bx(u - 1.3, u + 1.3, -2.7, 0.2, DEEP, SHELF + 1.4));
        for z in [6.0, 20.6] {
            out.push(bx(u - 1.65, u + 1.65, -3.05, 0.0, z, z + 1.3));
        }
        out.push(cyl(u, -1.5, SHELF + 1.0, 0.95, 2.8, s));
        out.push(tie(cfg, v(u, -1.7, 13.8), v(0.0, 0.0, 1.0), 1.7));
    }
    // it reaches past the hut in front: the rail of the guard post
    out.push(log(cfg, v(14.0, -2.2, 13.4), v(-e - 7.4, -2.2, 14.6), 0.95, rng));
    out.push(big_wheel(cfg, 1.0, -3.5, PH - 0.7, 7.4, 0.0, 10));
    out.push(big_wheel(cfg, -1.4, -1.6, SHELF + 2.2, 5.0, 0.0, 8));
    // arrows: the owners did not give it away
    for (u, z, a) in [(-5.4, 9.4, 14.0), (6.6, 18.8, -12.0), (5.0, 22.4, 8.0)] {
        let r = cfg.pick(0.45, 0.6);
        let tip = v(u + 0.09 * a, -4.6, z + 1.6);
        out.push(chain(&[v(u, 0.4, z), tip], &[r], 10));
        out.push(hull(&[bx(u + 0.06 * a - 0.35, u + 0.06 * a + 0.35, -3.4, -3.1, z + 0.5, z + 1.9), bx(tip[0] - 0.35, tip[0] + 0.35, -4.9, -4.6, z + 0.9, z + 2.4)]));
    }
    // the shelf
    out.push(bx(-13.6, 13.6, T - 0.2, T + 5.2, SHELF - 1.3, SHELF));
    for u in linspace(-12.4, 12.4, 4) {
        let web = prism(&[[T - 0.2, SHELF - 6.6], [T + 5.0, SHELF - 1.2], [T - 0.2, SHELF - 1.2]], -0.8, 0.8);
        // `prism` runs along x with (y, z) in its section
        out.push(web.translate(u, 0.0, 0.0));
    }
    union(&out)
}

/// Face-local door, its middle at u = 0: scrap planks, iron, a clan mark, a chain with a padlock, and two pegs.
fn door(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (e, z0, z1) = (DOOR[1] / 2.0 - ROOM, SILL + 0.1, DOOR[2] - 0.5);
    let planks = boards(cfg, [-e, e], [z0, z1], rng, [0.35, 0.8], false).translate(0.0, 0.3, 0.0);
    let mut out = vec![bx(-e, e, 0.2, T - 0.2, z0, z1), planks];
    for z in [z0 + 4.0, z1 - 4.6] {
        out.push(iron_plate(cfg, 17.6, 2.7, rng).translate(0.0, -0.2, z));
    }
    out.push(clan_mark(cfg, 1, 3.6).translate(-3.6, -0.6, z1 - 10.4));
    out.push(iron_plate(cfg, 5.0, 4.4, rng).translate(6.2, -0.3, z1 - 10.0));
    // chain from edge to edge, its links in turn flat and on edge
    let (zc, t) = (z0 + 9.6, cfg.pick(0.42, 0.6));
    let n = 11;
    for (i, x) in linspace(-e + 1.6, e - 1.6, n).enumerate() {
        let ring = torus(1.05, t, 10, cfg.seg(20)).scale(1.0, 0.8, 1.0);
        let sag = 1.7 * (1.0 - (x / e).powi(2));
        let ring = if i % 2 == 0 { ring.rotate(90.0, 0.0, 0.0) } else { ring };
        out.push(ring.translate(x, -0.55, zc - sag));
    }
    for q in [-1.0, 1.0] {
        out.push(bx(-1.0, 1.0, -1.4, 0.6, zc - 1.1, zc + 1.1).translate(q * (e - 1.1), 0.0, 0.0));
    }
    // padlock as big as a head
    let zl = zc - 3.0;
    let body = diff(
        &hull(&[cyl_y(-1.2, zl, 1.1, -2.0, 0.5, 20), cyl_y(1.2, zl, 1.1, -2.0, 0.5, 20), cyl_y(0.0, zl - 1.5, 1.2, -2.0, 0.5, 20)]),
        &[cyl_y(0.0, zl - 0.1, 0.5, -2.6, -1.4, 14), bx(-0.28, 0.28, -2.6, -1.4, zl - 1.6, zl)],
    );
    out.push(body);
    out.push(torus(1.35, cfg.pick(0.45, 0.6), 10, cfg.seg(24)).rotate(90.0, 0.0, 0.0).translate(0.0, -0.8, zl + 1.3));
    let [x, r, deep] = PEG;
    out.extend([-1.0, 1.0].map(|q| cyl(q * x, 1.15, SILL - deep, r, deep + 1.5, cfg.seg(24))));
    // nothing may stand out beside or above the planks, where the posts and the lintel are
    &union(&out) ^ &bx(-e, e, -4.0, T - 0.2, 0.0, z1)
}

/// What hangs on the walls, outside and inside.
fn dressing(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    let mut hang = |m: Manifold, face: &str, u: f64, y: f64, z: f64| {
        out.push(on_face(&m.translate(u, y, z), face, 2.0 * W, 2.0 * D));
    };
    let cloth = banner(cfg, 7.6, 17.0, 0, rng);
    hang(cloth, "back", -8.6, -1.0, 35.6);
    hang(iron_plate(cfg, 6.4, 5.0, rng), "back", 11.0, -0.9, 30.6);
    hang(round_shield(cfg, 3.3), "back", 9.6, -0.9, 8.4);
    hang(iron_plate(cfg, 5.4, 4.4, rng), "back", -3.0, -0.9, 8.0);
    hang(clan_mark(cfg, 2, 4.0), "left", 5.0, -0.8, 27.6);
    hang(iron_plate(cfg, 6.0, 5.4, rng), "left", 11.4, -0.9, 8.6);
    hang(round_shield(cfg, 3.2), "left", -5.0, -0.9, 8.2);
    hang(iron_plate(cfg, 3.6, 5.4, rng), "front", 14.6, -0.9, 34.0);
    let mut inside = |m: Manifold, face: &str, u: f64, z: f64| {
        let m = m.translate(u, -0.4, z).rotate(0.0, 0.0, 180.0).translate(0.0, T, 0.0);
        out.push(on_face(&m, face, 2.0 * W, 2.0 * D));
    };
    // seen from inside: u = x on the back wall, y on the left one, -x on the front wall
    inside(portrait(cfg).rotate(0.0, 180.0, 0.0), "left", -1.0, 24.6);
    inside(round_shield(cfg, 3.4), "back", 2.0, 25.6);
    inside(knights_shield(cfg), "left", -9.6, 23.0);
    let cloth = banner(cfg, 6.0, 12.0, 1, rng);
    inside(cloth, "back", 11.6, 35.0);
    out
}

/// Face-local portrait of a king in a carved frame, about 8 x 10 mm round the origin; the owners hang it upside down.
fn portrait(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(28);
    let k = cfg.pick(0.9, 1.1);
    let e = |x: f64, z: f64, r: [f64; 3]| sphere(1.0, s).scale(r[0], r[1], r[2]).translate(x, 0.0, z);
    let mut out = vec![
        bx(-4.0, 4.0, 0.0, 1.0, -5.0, 5.0),
        e(0.0, 0.4, [1.5, 1.0, 1.9]),
        e(0.0, 0.2, [cfg.pick(0.4, 0.5), 1.45, 0.6]),
        e(0.0, -4.2, [2.9, 1.0, 2.4]),
        e(0.0, -1.5, [1.1, 1.1, 1.3]),
        bx(-1.5, 1.5, -0.95, 0.3, 1.7, 2.5),
    ];
    for x in [-1.15, 0.0, 1.15] {
        out.push(hull(&[cyl_y(x, 2.4, 0.5, -0.95, 0.3, 10), cyl_y(x * 1.15, 3.4, cfg.pick(0.3, 0.5), -0.95, 0.3, 10)]));
    }
    out = vec![&union(&out) ^ &bx(-4.0, 4.0, -2.0, 1.0, -5.0, 5.0)];
    for q in [-1.0, 1.0] {
        out.push(bx(q * 4.0 - k / 2.0, q * 4.0 + k / 2.0, -1.0, 1.0, -5.4, 5.4));
        out.push(bx(-4.4, 4.4, -1.0, 1.0, q * 5.0 - k / 2.0, q * 5.0 + k / 2.0));
        for z in [-5.0, 5.0] {
            out.push(sphere(0.95, 14).translate(q * 4.0, -0.5, z));
        }
    }
    union(&out)
}

/// Face-local heater shield with a cross, the arms of somebody who came to complain.
fn knights_shield(cfg: &Cfg) -> Manifold {
    let edge = |k: f64, y: f64| {
        let dot = |x: f64, z: f64| cyl_y(x * k, z * k, 0.5, y, 1.0, 12);
        hull(&[dot(-2.7, 3.2), dot(2.7, 3.2), dot(2.6, 0.4), dot(-2.6, 0.4), dot(1.5, -2.4), dot(-1.5, -2.4), dot(0.0, -4.0)])
    };
    let rim = &edge(1.0, -0.7) - &edge(0.78, -2.0).translate(0.0, -1.0, 0.0);
    let k = cfg.pick(0.5, 0.65);
    let cross = union(&[bx(-k, k, -0.8, 0.5, -3.0, 2.8), bx(-2.3, 2.3, -0.8, 0.5, 0.6, 0.6 + 2.0 * k)]);
    union(&[edge(1.0, -0.2), rim, cross])
}

/// Width, depth and height (without the lid) of the two mimics.
const BIG: [f64; 3] = [8.0, 5.2, 4.2];
const SMALL: [f64; 3] = [4.6, 3.2, 2.2];

/// Mimic in the shape of a chest, its lid open: `n` teeth on each jaw, none on the lower one nearer to the middle than
/// `gap`, and two eyes on the lid. Front = -Y; the origin is on the ground in the middle.
fn mimic(cfg: &Cfg, [w, d, h]: [f64; 3], n: usize, gap: f64) -> Manifold {
    let s = cfg.seg(32);
    let (e, f, t) = (w / 2.0, d / 2.0, cfg.pick(0.8, 1.0));
    let rise = 0.4 * d;
    let mut jaw = vec![&bx(-e, e, -f, f, 0.0, h) - &bx(t - e, e - t, t - f, f - t, 0.35 * h, h + 1.0)];
    // the lid as if it were shut, hollow like the chest
    let arch = |r: f64, x: f64, z0: f64, z1: f64| &cyl_x(0.0, h, r, -x, x, s) ^ &bx(-w, w, -d, d, h + z0, h + z1);
    let mut lid = vec![&arch(f, e, 0.0, rise) - &arch(f - t, e - t, -1.0, rise - t)];
    // straps and a lock plate
    let k = cfg.pick(0.4, 0.55);
    for x in [-0.32 * w, 0.32 * w] {
        let on = |m: Manifold| &m ^ &bx(x - k, x + k, -d, d, 0.0, h + d);
        jaw.push(&on(bx(-w, w, -f - 0.35, f, 0.0, h)) - &bx(-w, w, t - f, f + 1.0, 0.35 * h, h + 1.0));
        lid.push(&on(arch(f + 0.35, w, 0.0, rise + 0.3)) - &arch(f - 0.2, w, -1.0, rise - 0.2));
    }
    jaw.push(bx(-0.8, 0.8, -f - 0.6, t - f, h - 1.6, h - 0.1));
    // teeth: the outer ones are longer
    let (root, tip, long) = (0.48, cfg.pick(0.3, 0.42), 0.75 + 0.12 * h);
    let up = |x: f64, y: f64, l: f64| cone(x, y, h - 0.3, root, tip, l + 0.3, 12);
    let down = |x: f64, y: f64, l: f64| cone(x, y, h - l, tip, root, l + 0.3, 12);
    for (i, x) in linspace(0.5 - e, e - 0.5, n).enumerate() {
        let l = if i == 0 || i == n - 1 { 1.4 * long } else { long };
        if x.abs() > gap {
            jaw.push(up(x, t / 2.0 - f, l));
        }
        lid.push(down(x, t / 2.0 - f, l));
    }
    for q in [-1.0, 1.0] {
        jaw.push(up(q * (e - t / 2.0), -0.2 * d, 0.8 * long));
        lid.push(down(q * (e - t / 2.0), -0.2 * d, 0.8 * long));
        // eyes under heavy lids; they look down at what is in the mouth
        let r = 0.45 + 0.1 * h;
        let c = v(q * 0.21 * w, -0.86 * f, h + 0.55 * rise);
        let look = v(0.0, -0.94, -0.34) * r;
        let ball = &sphere(r, cfg.seg(24)) - &sphere(cfg.pick(0.35, 0.42) * r, 12).translate(look[0], look[1], look[2]);
        let hood = &sphere(1.22 * r, cfg.seg(24)) ^ &bx(-3.0, 3.0, -3.0, 3.0, 0.3 * r, 3.0);
        lid.push(union(&[ball, hood]).translate(c[0], c[1], c[2]));
    }
    // the hinge holds the open lid
    jaw.push(cyl_x(f - 0.4, h, 0.7, 0.3 - e, e - 0.3, cfg.seg(16)));
    jaw.push(union(&lid).translate(0.0, -f, -h).rotate(-50.0, 0.0, 0.0).translate(0.0, f, h));
    union(&jaw)
}

/// The goblin in the big mimic, head first in its mouth: it braces one foot against the chest and kicks with the other,
/// round which the mimic has put its tongue. In the frame of `mimic`.
fn prey(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let (knee, ankle) = (v(-1.3, -6.2, 7.6), v(-1.7, -5.6, 10.2));
    let mut out = vec![
        chain(&[v(0.0, -3.6, 6.1), v(0.0, 0.2, 2.8)], &[1.35, 1.25], s),
        e([0.0, -3.6, 6.1], [1.75, 1.55, 1.55]),
        // patch on the seat of its trousers
        bx(-0.6, 0.6, -0.6, 0.6, 0.0, 1.85).rotate(50.0, 0.0, 0.0).translate(0.4, -3.6, 6.1),
        // the leg that kicks
        chain(&[v(-0.8, -3.9, 6.3), knee, ankle], &[0.9, 0.7, 0.55], s),
        e([-1.7, -6.0, 10.5], [0.65, 1.1, 0.55]),
        // the leg that pushes
        chain(&[v(0.8, -3.9, 5.9), v(2.5, -5.9, 4.7), v(2.6, -3.9, 2.6)], &[0.9, 0.7, 0.55], s),
        e([2.6, -3.3, 2.7], [0.7, 0.65, 1.1]),
    ];
    // the tongue: out over the left lip and once round the shin
    let mut tongue = vec![v(-1.9, 0.6, 2.2), v(-2.5, -1.3, 5.2), v(-3.0, -3.1, 6.9), v(-2.9, -4.6, 7.9), v(-2.6, -5.7, 8.2)];
    for k in 0..=14 {
        let (a, z) = (f64::to_radians(220.0 + 30.0 * k as f64), 8.4 + 0.09 * k as f64);
        let c = knee.lerp(ankle, (z - knee[2]) / (ankle[2] - knee[2]));
        tongue.push(c + v(a.cos(), a.sin(), 0.0) * 0.9);
    }
    out.push(chain(&tongue, &[1.0, 0.9, 0.75, 0.65, 0.55, cfg.pick(0.45, 0.55)], 12));
    union(&out)
}

/// The guard on its seat, 13 mm high with its feet on the ground: it covers its ears and squeezes its eyes shut. Faces -Y;
/// the origin is on the ground in the middle of the seat, which is 4 mm high.
fn guard(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        chain(&[v(0.0, 0.0, 5.3), v(0.0, -0.6, 9.0)], &[1.35, 1.2], s),
        cone(0.0, 0.0, 3.8, 1.75, 1.4, 1.7, s),
        // the hands push the ears up
        goblin_head(cfg, Mood::Winces, [v(1.8, 0.6, 1.4), v(2.1, 1.0, 2.6)]).translate(0.0, -1.1, 11.3),
    ];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 0.8, -0.2, 5.0), v(q * 1.35, -2.7, 5.0), v(q * 1.0, -2.4, 0.8)], &[0.9, 0.7, 0.6], s));
        out.push(e([q * 0.95, -2.8, 0.5], [0.7, 1.0, 0.6]));
        out.push(chain(&[v(q * 1.2, -0.5, 8.8), v(q * 2.6, -1.0, 9.0), v(q * 1.75, -1.3, 11.2)], &[0.65, 0.58, 0.55], s));
        out.push(e([q * 1.75, -1.3, 11.4], [0.6, 0.8, 0.85]));
    }
    union(&out)
}

/// Coins in a heap round (x, y): `r` its radius, `h` its height.
fn coins(cfg: &Cfg, x: f64, y: f64, r: f64, h: f64, rng: &mut Rng) -> Manifold {
    let mut out = vec![sphere(1.0, cfg.seg(28)).scale(r, r, h).translate(x, y, Z)];
    let t = cfg.pick(0.5, 0.7);
    for i in 0..cfg.choose(34, 22) {
        let (a, q) = (2.4 * i as f64, 0.98 * (i as f64 / cfg.choose(34, 22) as f64).sqrt());
        let up = h * (1.0 - q * q).max(0.0).sqrt();
        let coin = cyl(0.0, 0.0, -t / 2.0, 0.95, t, 16).rotate(rng.uniform(-28.0, 28.0), rng.uniform(-28.0, 28.0), 0.0);
        out.push(coin.translate(x + r * q * a.cos(), y + r * q * a.sin(), Z + up.max(0.35)));
    }
    union(&out)
}

/// The plunder; the middle of the floor stays free, but the goblin in the mimic kicks over its edge.
fn loot(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let s = cfg.seg(24);
    // the statue on a sledge, a rope round its neck and a pot for a hat
    let mut art = vec![statue(cfg, 0.0, 2.8, 1.2)];
    for x in [-2.2, 2.2] {
        art.push(bx(x - 0.7, x + 0.7, -4.4, 3.6, -0.3, 1.4));
    }
    art.push(torus(2.1, cfg.pick(0.5, 0.65), 10, cfg.seg(28)).translate(0.0, 0.4, 12.9));
    art.push(chain(&[v(1.2, -1.4, 12.8), v(1.6, -2.6, 10.0), v(2.6, -3.0, 5.0), v(3.4, -3.8, 1.2), v(4.6, -4.2, 0.4)], &[cfg.pick(0.5, 0.62)], 10));
    let hat = cyl(0.0, 0.6, 15.6, 2.3, 2.6, s);
    art.extend([hat, sphere(2.3, s).scale(1.0, 1.0, 0.5).translate(0.0, 0.6, 18.2), torus(2.3, 0.5, 10, s).translate(0.0, 0.6, 15.9)]);
    let mut out = vec![put(&union(&art), -10.6, 9.6, Z, 24.0)];

    // chests, no two alike
    out.push(union(&[mimic(cfg, BIG, 7, 1.6), prey(cfg)]).translate(0.4, 11.7, Z));
    out.push(steppe_camp::chest(cfg, -12.6, -1.6, Z, 8.0, 5.0, 5.4, 90.0, "clouds"));
    out.push(union(&[bx(-2.0, 2.0, -1.4, 1.4, 0.0, 2.6), bx(-2.2, 2.2, -1.6, 1.6, 2.0, 2.7), sphere(0.6, 12).translate(0.0, -1.5, 1.9)])
        .rotate(0.0, 0.0, 70.0)
        .translate(-12.4, -1.8, Z + 5.6));
    // casks and a keg on top of them
    out.push(barrel(cfg, 12.0, 11.6, Z, 2.8, 7.4));
    out.push(barrel(cfg, 7.4, 12.2, Z, 2.1, 6.2));
    out.push(barrel(cfg, 11.2, 11.9, Z + 7.2, 1.9, 4.6));
    out.push(sack(cfg, 13.0, 4.6, Z, 82.0, 1.05));
    out.push(sack(cfg, 13.0, -3.0, Z, 97.0, 1.15));
    out.push(sack(cfg, 12.8, 0.6, Z + 1.9, 88.0, 0.95));
    out.push(crate_box(cfg, -12.4, -10.6, Z, 5.4, 8.0));
    // the small mimic on the crate licks its lips
    let lick = chain(&[v(0.2, 0.0, 1.4), v(0.3, -1.6, 2.6), v(0.4, -2.2, 1.7)], &[0.6, 0.6, 0.5], 12);
    out.push(put(&union(&[mimic(cfg, SMALL, 5, 0.6), lick]), -12.4, -10.6, Z + 4.5, 98.0));
    out.push(coins(cfg, -4.2, 7.6, 2.6, 1.7, rng));
    // a crown and a goblet on the coins
    let mut crown = vec![&cyl(0.0, 0.0, 0.0, 1.5, 1.0, s) - &cyl(0.0, 0.0, -1.0, 0.95, 4.0, s)];
    for k in 0..6 {
        let a = PI * k as f64 / 3.0;
        crown.push(cyl(1.22 * a.cos(), 1.22 * a.sin(), 0.4, cfg.pick(0.36, 0.5), 1.7, 10));
        crown.push(sphere(cfg.pick(0.45, 0.55), 10).translate(1.22 * a.cos(), 1.22 * a.sin(), 2.2));
    }
    out.push(union(&crown).rotate(14.0, -10.0, 0.0).translate(-4.4, 7.6, Z + 1.3));

    // on the shelf: urns, a candlestick, a goblet, a skull that was somebody's idea
    let x = W - T - 2.8;
    out.push(urn(cfg, x, -10.6, SHELF, 1.8, 5.0));
    out.push(urn(cfg, x + 0.2, 10.8, SHELF, 1.6, 6.0));
    let r = cfg.pick(0.5, 0.65);
    let mut candle = vec![cyl(0.0, 0.0, -0.2, 1.5, 0.9, s), cyl(0.0, 0.0, 0.0, r, 5.0, 12)];
    candle.push(chain(&[v(0.0, -2.0, 5.0), v(0.0, -1.4, 3.6), v(0.0, 0.0, 3.0), v(0.0, 1.4, 3.6), v(0.0, 2.0, 5.0)], &[r], 12));
    for y in [-2.0, 0.0, 2.0] {
        candle.push(cyl(0.0, y, 4.6, 0.85, 0.7, 14));
        candle.push(cyl(0.0, y, 5.0, 0.55, 1.9 + 0.25 * y, 12));
    }
    out.push(union(&candle).translate(x, -4.4, SHELF));
    let goblet = union(&[cyl(0.0, 0.0, -0.2, 1.1, 0.8, s), cyl(0.0, 0.0, 0.0, 0.5, 2.0, 12), hull(&[sphere(0.8, s).translate(0.0, 0.0, 2.2), cyl(0.0, 0.0, 3.4, 1.15, 0.4, s)])]);
    out.push(goblet.translate(x - 0.4, 0.6, SHELF));
    out.push(skull(cfg, x, 5.4, SHELF + 0.8, 2.6, -80.0));
    out
}

/// In front, to the right of the door: a lean-to on posts over a seat, with the guard on it, and a cask as a table
/// with dice and a mug.
fn guard_post(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    let (x0, x1, y) = (13.0, 24.2, -24.0);
    for x in [x0, x1] {
        out.push(log(cfg, v(x, y, DEEP), v(x, y, 23.0), 1.0, rng));
    }
    out.push(log(cfg, v(x1, -17.4, DEEP), v(x1, -17.4, 30.0), 1.0, rng));
    out.push(log(cfg, v(x0 - 0.8, y, 22.4), v(x1 + 1.0, y, 22.8), 0.95, rng));
    out.push(log(cfg, v(x0 - 0.8, -18.4, 29.4), v(x1 + 1.0, -17.6, 29.4), 0.95, rng));
    // roof of planks at about 47 degrees, patched with iron and a shield
    let (a, b) = ([-25.2, 22.3], [-17.6, 30.5]);
    let mut x = x0 - 1.0;
    while x < x1 + 0.6 {
        let w = rng.uniform(1.9, 2.7);
        let (up, t) = (rng.uniform(-0.2, 0.7), rng.uniform(1.25, 1.6));
        let p = |q: [f64; 2], k: f64, u: f64| [q[0] - 0.73 * k + 0.68 * u, q[1] + 0.68 * k + 0.73 * u];
        let poly = [p(a, 0.0, -up), p(b, 0.0, 0.0), p(b, t, 0.0), p(a, t, -up)];
        out.push(prism(&poly, x, x + w + 0.05));
        x += w;
    }
    out.push(round_shield(cfg, 3.0).rotate(-43.0, 0.0, 0.0).translate(19.0, -22.3, 27.5));
    // seat, cask, dice and mug
    out.push(cyl(16.6, -21.0, DEEP, 1.8, Z + 4.0 - DEEP, cfg.seg(24)));
    out.push(guard(cfg).translate(16.6, -21.0, Z));
    out.push(barrel(cfg, 21.4, -20.8, Z, 2.1, 5.6));
    let top = Z + 5.6;
    out.push(bx(-0.5, 0.5, -0.5, 0.5, -0.4, 0.7).rotate(0.0, 0.0, 20.0).translate(20.6, -21.6, top));
    out.push(bx(-0.5, 0.5, -0.5, 0.5, -0.4, 0.7).rotate(0.0, 0.0, 52.0).translate(21.9, -22.0, top));
    let mug = union(&[&cyl(0.0, 0.0, -0.3, 0.9, 2.1, 18) - &cyl(0.0, 0.0, 1.2, 0.5, 2.0, 14), torus(0.6, 0.35, 8, 16).rotate(90.0, 0.0, 0.0).translate(0.95, 0.0, 0.8)]);
    out.push(mug.translate(21.4, -20.0, top));
    // the guard's spear, and what is left of the last guard
    out.push(spear(cfg, 21.0).rotate(-6.0, 0.0, 0.0).translate(12.0, -20.6, DEEP));
    out.push(skull(cfg, x0, y - 0.1, 23.6, 2.7, 0.0));
    out
}

/// A trophy pole beside the way in, stakes along the sides, bones and stones.
fn yard(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = vec![put(&trophy_pole(cfg, 27.0, rng), -20.4, -21.6, DEEP, 0.0)];
    for y in [-12.0, -7.6, -3.2, 6.0, 10.6, 15.2] {
        let h = rng.uniform(6.6, 9.0);
        out.push(stake(cfg, v(-20.2, y, DEEP), v(-24.4, y + 0.6, PH + h), 1.0));
    }
    let end = |y: f64| sphere(1.0, cfg.seg(20)).scale(1.9, 2.0, 1.6).translate(-20.4, y, PH - 0.3);
    out.extend([hull(&[end(-13.2), end(-2.0)]), hull(&[end(4.8), end(16.4)])]);
    for (x, y, a) in [(-7.6, 22.6, 12.0), (12.0, 22.2, -20.0), (6.4, -22.6, 64.0)] {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.7;
        out.push(bone(cfg, v(x, y, PH + 0.2) - d, v(x, y, PH + 0.2) + d, 0.55));
    }
    for (x, y, r) in [(-14.0, 22.8, 1.7), (3.0, 23.0, 1.5), (22.6, 21.6, 1.8), (-10.4, -22.8, 1.5)] {
        out.push(rock(cfg, x, y, PH + 0.2, r, rng, 0.9, 0.2));
    }
    out
}

fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out = ROOF.frame(cfg, rng, &[-12.0, 0.0, 12.0]);
    let patches = [(-9.0, 9.0, 4.2, false), (7.0, 19.0, 4.0, false), (12.0, 7.0, 3.8, false), (-6.0, 18.0, 4.2, true), (9.0, 9.0, 4.4, true)];
    out.extend(ROOF.hides(cfg, rng, 12.0, &patches, None));
    out.extend(ROOF.ridge_log(cfg, rng, 7.6));
    let gable = |m: Manifold, face: &str, u: f64, y: f64, z: f64| on_face(&m.translate(u, y, z), face, 2.0 * W, 2.0 * D);
    let head = union(&[horned_skull(cfg, 0.0, -1.2, 0.0, 2.2, 0.0, true), bx(-1.2, 1.2, -1.4, 1.6, 0.6, 2.6)]);
    out.push(gable(head, "right", 0.0, -0.7, ZW + 5.4));
    out.push(gable(clan_mark(cfg, 1, 4.0), "left", 0.0, -0.8, ZW + 8.0));
    for face in ["left", "right"] {
        for q in [-1.0, 1.0] {
            let plate = if q < 0.0 { iron_plate(cfg, 5.0, 3.8, rng) } else { round_shield(cfg, 2.5) };
            out.push(gable(plate, face, q * 9.6, -0.9, ZW + 4.0));
        }
    }
    &union(&out) ^ &bx(-C, C, -C, C, ZW - 3.4, 120.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The door is one body with room round it, and clears the threshold.
    #[test]
    fn door_is_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let m = door(cfg, &mut Rng::new(1));
            m.status().unwrap();
            assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "fdm {fdm}");
            let sill = diff(
                &bx(-12.0, 12.0, -1.4, T + 1.4, DEEP, SILL),
                &[-1.0, 1.0].map(|q| cyl(q * PEG[0], 1.15, SILL - PEG[2] - 0.4, PEG[1] + 0.35, 4.0, 24)),
            );
            assert!((&m ^ &sill).volume() < 1e-6, "fdm {fdm}");
        }
    }

    /// The mimics hold together, with and without the goblin, and so does the guard, who stays on the plate.
    #[test]
    fn creatures_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let big = mimic(cfg, BIG, 7, 1.6);
            let eating = union(&[big.clone(), prey(cfg)]);
            for (name, m) in [("eating", eating), ("big", big), ("small", mimic(cfg, SMALL, 5, 0.6)), ("guard", guard(cfg))] {
                m.status().unwrap();
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.001).count(), 1, "{name}, fdm {fdm}");
            }
            let low = guard(cfg).bounding_box().unwrap().min();
            assert!(low[1] - 21.0 > -C, "fdm {fdm}");
        }
    }
}
