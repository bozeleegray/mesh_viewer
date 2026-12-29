//! Sky Cairn Shrine (#181), 1x1, one piece: a cairn round a pole with scarves and prayer flags, an offering slab and a
//! worn ring path. Whoever passes walks round it and adds a stone. Detail pass (#2439): a marmot does so too, hugging a
//! stone as big as its belly, while a second one pulls a stone back out for the door of its burrow and a pup eats the
//! offering.
use crate::geom::{rot, v, M3, V3};
use crate::kits::place::Local;
use crate::kits::prims::Stone;
use crate::kits::steppe::{grass_plate, GP};
use crate::kits::steppe_camp::{band, horse_skull, offering_bowl, pole_head, rock, spirit_clip};
use crate::kits::village::{at, bx, cone, cyl, hull, hull_points, rod, solid, sphere, union, G};
use crate::rng::Rng;
use crate::sdf::{add, sub, Field, Op};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(181);
    let hp = G / 2.0;
    let z = GP;
    let (cairn_, ztop) = cairn(cfg, &mut rng, GP);
    // central pole with a collar, a spear tip, a disc and a horsehair tassel at the head
    let (big_pr, h) = (0.9, 26.0);
    let pole = union(&[
        cyl(0.0, 0.0, z, big_pr, h, 16),
        cyl(0.0, 0.0, z + h - 3.2, big_pr + 0.35, cfg.pick(0.8, 1.2), 16),
        pole_head(cfg, 0.0, 0.0, z + h, &mut rng),
    ]);
    // scarf knot on the pole
    let zk = 19.0;
    let mut parts = vec![cairn_, pole, cyl(0.0, 0.0, zk - 0.6, big_pr + 0.4, cfg.pick(0.9, 1.2), 16)];
    // four scarves tied at the knot: they sag out clear of the stones, then hang steeply into the upper tiers
    let (bw, bt) = (cfg.pick(1.5, 1.7), cfg.pick(0.8, 1.25));
    let path = [[0.7, 19.0], [1.4, 16.0], [2.0, 13.4], [2.5, 11.6], [2.8, 10.6], [3.0, 9.4], [3.1, 8.0], [3.15, 7.0]];
    // clear of the flag lines and the skull at the back
    for adeg in [0.0_f64, 180.0, 250.0, 290.0] {
        let a = adeg.to_radians();
        let (c, s) = (a.cos(), a.sin());
        let pts = path.into_iter().map(|[r, zz]| [c * r, s * r, zz + z - GP]).collect::<Vec<_>>();
        for (p, q) in pts.windows(2).map(|w| (w[0], w[1])) {
            parts.push(band(V3(p), V3(q), bw, bt, v(c, s, 1.0), 0.15));
        }
    }
    // four lines of prayer flags from the pole to stakes in the corners
    for [sx, sy] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
        let d = vec![sx, sy].into_iter().map(|x| x / 2.0_f64.sqrt()).collect::<Vec<_>>();
        let p0 = [0.5 * d[0], 0.5 * d[1], 15.0];
        let p1 = [sx * 10.3, sy * 10.3, z + 6.2];
        parts.extend([flag_line(cfg, p0, p1, 0.8, 3, &mut rng, 2.3, 2.6), stake(cfg, sx * 10.3, sy * 10.3, &mut rng)]);
    }
    // offering slab in front: two bowls and a horse skull; a second skull on the cairn
    let sp = sphere(1.0, cfg.seg(16));
    let slab = hull(&{
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-6.5, -4.8] {
                list.push(sp.scale(1.0, 1.0, 0.75).translate(sx * 3.4, sy, z + 0.55));
            }
        }
        list
    });
    let zs = z + 1.3;
    parts.extend([
        slab,
        offering_bowl(-2.6, -5.9, zs - 0.05, 1.0, 0.8),
        offering_bowl(2.6, -5.9, zs - 0.05, 1.0, 0.8),
        horse_skull(cfg, 0.0, -4.2, zs - 0.05, 3.8, -90.0, 0.0),
        horse_skull(cfg, 0.0, 0.9, ztop - 1.0, 4.4, 90.0, 14.0),
    ]);
    parts.extend([walker(cfg), thief(cfg), pup(cfg), burrow(cfg)].map(|ops| solid(Field::from_ops(&ops, cfg.vox(0.1), 0.5))));
    // worn ring path: an annulus trodden 0.3 mm into the grass, with pebbles
    let (r0, r1) = (7.8, 10.4);
    let ring = &cyl(0.0, 0.0, z - 0.3, r1, 1.0, cfg.seg(64)) - &cyl(0.0, 0.0, z - 1.0, r0, 2.0, cfg.seg(64));
    let keep = union(
        &[
            vec![
                cyl(0.0, 0.0, -1.0, 6.4, 40.0, 32),
                bx(-4.4, 4.4, -7.8, -4.0, -1.0, 40.0),
                // the marmots and the burrow
                cyl(WALKER[0], WALKER[1], -1.0, 3.0, 40.0, 24),
                cyl(THIEF[0], THIEF[1], -1.0, 3.2, 40.0, 24),
                cyl(PUP[0], PUP[1], -1.0, 2.4, 40.0, 24),
                cyl(BURROW[0], BURROW[1], -1.0, 3.6, 40.0, 24),
                &cyl(0.0, 0.0, -1.0, r1 + 0.4, 40.0, 48) - &cyl(0.0, 0.0, -2.0, r0 - 0.4, 42.0, 48),
            ],
            {
                let mut list = Vec::new();
                for sx in [-1.0, 1.0] {
                    for sy in [-1.0, 1.0] {
                        list.push(cyl(sx * 10.3, sy * 10.3, -1.0, 2.6, 40.0, 16));
                    }
                }
                list
            },
        ]
        .concat(),
    );
    let plate = &grass_plate(cfg, hp, hp, &mut rng, &keep, 10, 1, &[], &[]) - &ring;
    let plate = if cfg.fdm { plate } else { &plate - &paw_prints(cfg) };
    let mut pebbles: Vec<Manifold> = Vec::new();
    for _ in 0..22 {
        let (a, rr) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(r0 + 0.5, r1 - 0.5));
        let pr = cfg.pick(0.42, 0.55) * rng.uniform(1.0, 1.4);
        pebbles.push(sphere(pr, 10).scale(1.0, 1.0, 0.7).translate(rr * a.cos(), rr * a.sin(), z - 0.3));
    }
    Ok(Built { pieces: vec![("base", spirit_clip(&union(&[vec![plate], pebbles, parts].concat()), hp))], info: Vec::new() })
}

/// Where the marmots stand, and the middle of the burrow.
const WALKER: [f64; 2] = [-3.6, -9.2];
const THIEF: [f64; 2] = [7.2, -1.4];
const PUP: [f64; 2] = [5.7, -6.6];
const BURROW: [f64; 2] = [9.6, 4.8];

/// A marmot sitting up, 5 mm tall at scale 1, without its arms. `g` stands on the ground and holds the feet, `k` is the
/// same frame leaned over and holds the body. `step`: how far the left foot is ahead of the right one. `turn`: the head,
/// degrees to its left.
fn marmot(cfg: &Cfg, g: &Local, k: &Local, step: f64, turn: f64) -> Vec<Op> {
    let mm = 1.0 / k.s;
    let mut o = vec![
        add(k.ell([0.0, 0.2, 1.8], [1.4, 1.3, 1.85]), 0.0),
        add(k.ell([0.0, 0.0, 3.2], [1.08, 0.98, 1.15]), 0.3),
        add(g.vine(&[[0.0, 1.0, 0.6], [0.35, 2.0, 0.5], [0.9, 2.7, 0.5]], &[0.6, 0.72, 0.5]), 0.12), // tail
    ];
    for s in [-1.0, 1.0] {
        let y = -0.5 * step * s;
        o.push(add(g.ell([0.95 * s, y - 0.1, 0.95], [0.68, 1.05, 0.95]), 0.15)); // haunch
        o.push(add(g.ell([0.9 * s, y - 1.15, 0.25], [0.48, 0.85, 0.45]), 0.06));
    }

    let h = Local::new(k.p(0.0, -0.2, 4.55), k.r * rot(0.0, 0.0, turn), k.s);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.05, 1.1, 0.95]), 0.15));
    o.push(add(h.ell([0.0, -0.95, -0.3], [0.64, 0.66, 0.5]), 0.12)); // muzzle
    o.push(add(h.sphere([0.0, -1.52, -0.12], cfg.pick(0.3, 0.5 * mm)), 0.03)); // nose
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.82 * s, 0.3, 0.7], cfg.pick(0.38, 0.5 * mm)), 0.05)); // ear
        o.push(add(h.sphere([0.58 * s, -0.72, 0.32], cfg.pick(0.3, 0.42 * mm)), 0.02)); // eye
        if !cfg.fdm {
            o.push(sub(h.sphere([0.68 * s, -1.0, 0.36], 0.12), 0.02));
        }
    }
    if !cfg.fdm {
        o.push(add(h.cuboid([0.0, -1.3, -0.82], [0.28, 0.24, 0.32], 0.06), 0.03)); // front teeth
    }
    o
}

/// Arm of a marmot on side s: shoulder, elbow, paw.
fn arm(cfg: &Cfg, k: &Local, s: f64, elbow: [f64; 3], paw: [f64; 3]) -> Vec<Op> {
    let r = cfg.pick(0.45, 0.52 / k.s);
    vec![
        add(k.cone([0.9 * s, -0.25, 3.1], elbow, 0.56, r), 0.1),
        add(k.cone(elbow, paw, r, r), 0.05),
        add(k.sphere(paw, 0.56), 0.05),
    ]
}

/// A rough stone with the axes of a frame.
fn cairn_stone(k: &Local, q: [f64; 3], radii: [f64; 3], seed: u64) -> Op {
    add(Stone::new(k.at(V3(q)), V3(radii) * k.s, k.r, seed, 14, 0.06), 0.03)
}

/// The marmot that walks round the shrine with its stone, and looks past it to see the way.
fn walker(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(WALKER[0], WALKER[1], GP - 0.3), rot(0.0, 0.0, -112.0), 1.1);
    let mut o = marmot(cfg, &k, &k, 1.1, 38.0);
    o.push(cairn_stone(&k, [0.0, -1.9, 2.35], [1.5, 1.2, 1.25], 5));
    for s in [-1.0, 1.0] {
        o.extend(arm(cfg, &k, s, [1.7 * s, -1.1, 2.4], [1.2 * s, -2.35, 1.95]));
    }
    o
}

/// The marmot that pulls a stone out of the cairn, leaning back, its feet against the lowest ring.
fn thief(cfg: &Cfg) -> Vec<Op> {
    let turn = rot(0.0, 0.0, -101.0);
    let g = Local::new(v(THIEF[0], THIEF[1], GP - 0.15), turn, 1.1);
    let k = Local::new(g.c, turn * rot(-12.0, 0.0, 0.0), g.s);
    let mut o = marmot(cfg, &g, &k, 0.0, 30.0);
    o.push(cairn_stone(&k, [0.0, -2.8, 1.85], [1.25, 1.3, 1.0], 8));
    for s in [-1.0, 1.0] {
        o.extend(arm(cfg, &k, s, [1.6 * s, -1.1, 2.3], [1.1 * s, -2.3, 1.95]));
    }
    o
}

/// The pup beside the right bowl: one paw in the grain, the other at its mouth, both cheeks full.
fn pup(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(PUP[0], PUP[1], GP - 0.3), rot(0.0, 0.0, -20.0), 0.8);
    let mut o = marmot(cfg, &k, &k, 0.0, -8.0);
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.68 * s, -0.85, 4.2], [0.62, 0.62, 0.6]), 0.1));
    }
    let bowl = k.local(v(3.2, -6.05, GP + 2.35));
    o.extend(arm(cfg, &k, -1.0, [-1.9, -0.5, 3.3], bowl.0));
    o.extend(arm(cfg, &k, 1.0, [1.6, -1.05, 2.9], [0.6, -1.55, 3.55]));
    o
}

/// The burrow: a mound of earth with a door of stones from the cairn.
fn burrow(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(BURROW[0], BURROW[1], GP), M3::ID, 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.0, -0.2], [2.4, 2.6, 3.2]), 0.0),
        sub(k.cone([0.0, -3.6, 0.8], [0.0, -1.1, 0.8], 0.95, 0.85), 0.08),
        // the doorstep: the hole ends at the ground
        add(k.cuboid([0.0, -1.7, -0.3], [1.2, 1.2, 0.35], 0.1), 0.05),
    ];
    for (i, s) in [-1.0, 1.0].into_iter().enumerate() {
        o.push(cairn_stone(&k, [1.4 * s, -2.2, 0.35], [0.62, 0.7, 0.6], 20 + i as u64));
        o.push(cairn_stone(&k, [1.35 * s, -2.15, 1.3], [0.55, 0.65, 0.55], 30 + i as u64));
    }
    o.push(cairn_stone(&k, [0.0, -2.05, 2.2], [2.0, 0.75, 0.55], 40)); // lintel
    if !cfg.fdm {
        o.push(cairn_stone(&k, [0.2, -1.5, 3.0], [0.75, 0.65, 0.5], 41));
    }
    o
}

/// Prints of the walker on the ring path: it has been round before.
fn paw_prints(cfg: &Cfg) -> Manifold {
    let s = sphere(1.0, cfg.seg(16));
    let prints = (0..15).map(|i| {
        // from the front left past the back of the shrine to the burrow
        let deg = 232.0 - 12.0 * i as f64;
        let a = deg.to_radians();
        let r = if i % 2 == 0 { 8.6 } else { 9.6 };
        s.scale(0.36, 0.62, 0.25).rotate(0.0, 0.0, deg).translate(r * a.cos(), r * a.sin(), GP - 0.3)
    });
    union(&prints.collect::<Vec<_>>())
}

/// Stacked-stone cairn: five rings of rough stones narrowing upward round a cone core; returns
/// (cairn, top z).
fn cairn(cfg: &Cfg, rng: &mut Rng, z0: f64) -> (Manifold, f64) {
    let tiers = [[4.0, 9.0, 1.6, 0.5], [3.2, 8.0, 1.5, 2.5], [2.4, 7.0, 1.35, 4.4], [1.6, 6.0, 1.2, 6.3], [0.9, 4.0, 1.05, 8.0]];
    let mut parts = vec![cone(0.0, 0.0, z0 - 0.2, 4.4, 0.9, 9.4, cfg.seg(24))];
    for [rr, n, s, dz] in tiers {
        let ph = rng.uniform(0.0, 360.0);
        for i in 0..n as i64 {
            let a = (ph + 360.0 * i as f64 / n).to_radians();
            parts.push({
                let r_a = s * rng.uniform(0.9, 1.1);
                rock(cfg, rr * a.cos(), rr * a.sin(), z0 + dz, r_a, rng, 0.7, 0.3)
            });
        }
    }
    (union(&parts), z0 + 8.8)
}

/// Rope from p0 to p1 sagging sag mm at mid-span with n_flags cloth flags hung along it: each flag a
/// rectangular panel square to the rope (no acute corners), tipped alternately 15 degrees either way
/// about the rope as if blown.
fn flag_line(cfg: &Cfg, p0: [f64; 3], p1: [f64; 3], sag: f64, n_flags: i64, rng: &mut Rng, fw: f64, fh: f64) -> Manifold {
    let (p0, p1) = (V3(p0), V3(p1));
    // rope clearly thicker than the flags, so no face runs tangent to it
    let rr = cfg.pick(0.65, 0.8);
    let ft = cfg.pick(1.0, 1.3);
    let ez = v(0.0, 0.0, 1.0);
    let on_line = |t: f64| -> V3 { p0 + (p1 - p0) * t - ez * sag * 4.0 * t * (1.0 - t) };
    let pts = (0..13).map(|i| on_line(i as f64 / 12.0)).collect::<Vec<_>>();
    let mut parts = [
        pts.windows(2).map(|w| (w[0], w[1])).map(|(a, b)| rod(a, b, rr, 8)).collect::<Vec<_>>(),
        pts[1..pts.len() - 1].iter().copied().map(|p| at(&sphere(rr, 8), p)).collect::<Vec<_>>(),
    ]
    .concat();
    for j in 0..n_flags {
        let t = (j as f64 + 1.0) / (n_flags as f64 + 1.0);
        let c = on_line(t);
        let mut tan = p1 - p0 - ez * sag * 4.0 * (1.0 - 2.0 * t);
        tan = tan / tan.len();
        let mut down = -ez + tan * ez.dot(tan);
        down = down / down.len();
        let sw = f64::to_radians(if j % 2 != 0 { 15.0 } else { -15.0 });
        let down = down * sw.cos() + tan.cross(down) * sw.sin();
        let nrm = tan.cross(down);
        let h = fh * rng.uniform(0.9, 1.1);
        let corners = {
            let mut list = Vec::new();
            for a_ in [-fw / 2.0, fw / 2.0] {
                for b_ in [-rr * 0.5, h] {
                    for d in [-ft / 2.0, ft / 2.0] {
                        list.push(c + tan * a_ + down * b_ + nrm * d);
                    }
                }
            }
            list
        };
        parts.push(hull_points(&corners));
    }
    union(&parts)
}

fn stake(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let pr = cfg.pick(0.7, 0.8);
    let mut parts = vec![cyl(x, y, GP - 0.2, pr, 6.8, 12), sphere(pr * 1.25, 12).translate(x, y, GP + 6.6)];
    for k in 0..3 {
        let a = (120.0 * k as f64 + rng.uniform(0.0, 60.0)).to_radians();
        parts.push(rock(cfg, x + 1.3 * a.cos(), y + 1.3 * a.sin(), GP + 0.2, 1.1, rng, 0.7, 0.3));
    }
    union(&parts)
}
