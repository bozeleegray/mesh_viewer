//! Silent Bell Tower (#1502), 1x1. Pieces: tower, spire. An open belfry on four piers over a marked stone base. The bell
//! has no clapper: a rope of mist hangs in it, spreads over the floor and spills down the front of the tower.
//!
//! Detail pass (#2710): only spirits hear this bell. The gnome who rings it sits on the right sill, a hand behind his ear, and
//! hears nothing; the clapper is in his other hand. The bat that hangs from the headstock on the left hears everything and
//! claps its wings over its ears. The ghost of a child sits at the top of the falling mist, arms up, about to slide down.
use crate::geom::{rot, v};
use crate::kits::eth::*;
use crate::kits::eth_house::{Joints, ashlar, seat_cut, spire_roof, star_finial, string_course, window};
use crate::kits::infernal::outer;
use crate::kits::limbs::FlatCone;
use crate::kits::place::{Local, frame, two_bone};
use crate::kits::underdark::{Area, filled};
use crate::kits::village::diff;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// Half size of a 1-square plate, less a hair.
const L: f64 = 12.6;
/// Half width of the tower, thickness of its piers and half width of the belfry inside them.
const H: f64 = 8.8;
const T: f64 = 3.4;
const IN: f64 = H - T;
/// Outer faces: x0, x1, y0, y1.
const R: [f64; 4] = [-H, H, -H, H];
/// Top of the steps, belfry floor, wall head.
const Z1: f64 = PH + 3.2;
const ZF: f64 = 20.0;
const ZH: f64 = 54.0;
/// Pointed openings between the piers: width and height.
const OW: f64 = 10.4;
const OH: f64 = 29.0;
const FACES: [&str; 4] = ["front", "right", "back", "left"];

/// Square slab of half size h with eased upper edges.
fn slab(h: f64, z0: f64, z1: f64) -> Manifold {
    let r = std::f64::consts::SQRT_2;
    union(vec![cuboid([-h, h], [-h, h], [z0, z1 - 0.35]), cyl(z1 - 0.36, 0.36, h * r, (h - 0.35) * r, 4).rotate(0.0, 0.0, 45.0)])
}

/// Solid base with a sunk panel and a mark on three faces, and the belfry on its four piers, dressed in ashlar.
fn masonry(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut dress = Vec::new();
    let mut cuts = vec![cuboid([-IN, IN], [-IN, IN], [ZF, ZH + 1.0]), seat_cut([-IN, IN, -IN, IN], ZH)];
    for (i, f) in FACES.into_iter().enumerate() {
        let mut holes = vec![pointed_shape(cfg, 0.0, ZF, OW, OH, -4.0, T + 1.0, 0.0, None)];
        let mut trim = vec![window(cfg, 0.0, ZF, OW, OH, T, false, false, false).0];
        if i > 0 {
            holes.push(pointed_shape(cfg, 0.0, Z1 + 1.2, 7.0, 8.5, -4.0, 0.9, 0.0, None));
            trim.push(window(cfg, 0.0, Z1 + 1.2, 7.0, 8.5, T, false, false, false).0);
            dress.push(outer(&mark(cfg, i - 1, 1.8, 0.1, 1.3).translate(0.0, 0.0, Z1 + 5.0), f, R));
        }
        let blocks = union(vec![
            ashlar(cfg, 2.0 * H, Z1, ZF - 1.6, rng, [3.5, 4.3], [4.6, 7.0], true, [0.12, 0.4]),
            ashlar(cfg, 2.0 * H, ZF, ZH, rng, [3.5, 4.3], [4.6, 7.0], true, [0.12, 0.4]),
        ]);
        dress.push(outer(&diff(&blocks, &[holes.clone(), trim.clone()].concat()), f, R));
        dress.extend(trim.iter().map(|m| outer(m, f, R)));
        cuts.extend(holes.iter().map(|m| outer(m, f, R)));
    }
    let body = diff(&cuboid([-H, H], [-H, H], [Z1 - 1.0, ZH]), &cuts);
    // the corner of the wall head behind on the right has come away
    let gone = [cuboid([6.2, 11.0], [6.2, 11.0], [50.6, ZH + 1.0]), cuboid([7.5, 11.0], [5.0, 11.0], [46.6, 50.61])];
    let mut out = vec![body, string_course(R, ZF - 1.6, 0.9, 1.2)];
    out.extend(dress);
    diff(&union(out), &gone)
}

/// Bell with four stars under its shoulder, hung from a strapped headstock that lies in the walls on both sides.
fn bell(cfg: &Cfg) -> Vec<Manifold> {
    let (z0, z1) = (47.0, 50.4);
    let zb = z0 + 1.0;
    let mut out = vec![cuboid([-H + 1.4, H - 1.4], [-1.4, 1.4], [z0, z1])];
    for s in [-1.0, 1.0] {
        out.push(cuboid([s * 3.6 - 0.6, s * 3.6 + 0.6], [-1.8, 1.8], [z0 - 0.4, z1 + 0.2]));
    }
    out.push(upright(&star(cfg, 1.6, 8, 0.4), -1.95, 1.95).translate(0.0, 0.0, (z0 + z1) / 2.0));
    let shell = [
        [0.0, -2.6],
        [1.4, -3.1],
        [1.6, -5.0],
        [2.5, -8.6],
        [3.0, -10.2],
        [4.1, -10.2],
        [4.1, -9.5],
        [3.4, -7.6],
        [2.9, -5.0],
        [2.7, -2.2],
        [2.2, -1.1],
        [1.3, -0.6],
        [1.3, 0.6],
        [0.0, 0.6],
    ];
    out.push(lathe(cfg, &shell, 64).translate(0.0, 0.0, zb));
    let s = upright(&star(cfg, 1.3, 8, 0.4), -cfg.pick(3.2, 3.35), -2.0).translate(0.0, 0.0, zb - 3.9);
    out.extend([0.0, 90.0, 180.0, 270.0].map(|a| turn(&s, a)));
    out
}

/// Heap of mist: half a ball of radius r, h high.
fn heap(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    Manifold::sphere(r, cfg.seg(40) as i32).scale(1.0, 1.0, h / r).translate(x, y, z)
}

/// Mist from the crown of the bell to the belfry floor, across the sill and down the front in strands.
fn spill(cfg: &Cfg) -> Vec<Manifold> {
    let rope = [
        v(0.0, 0.0, 46.0),
        v(0.2, 0.1, 41.5),
        v(-0.5, -0.3, 36.0),
        v(0.7, 0.3, 30.5),
        v(-0.5, -0.4, 25.5),
        v(0.0, -1.2, ZF + 0.6),
    ];
    let mut out = vec![
        wisp(cfg, &rope, 1.15, 1.7, 20),
        heap(cfg, 0.0, -1.0, ZF - 0.2, 4.0, 2.4),
        heap(cfg, -2.8, -4.6, ZF - 0.2, 2.6, 1.7),
        heap(cfg, 2.6, -4.2, ZF - 0.2, 2.8, 2.0),
        heap(cfg, 2.4, 2.2, ZF - 0.2, 2.4, 1.3),
        heap(cfg, -2.6, 2.0, ZF - 0.2, 2.2, 1.5),
    ];
    // x at the sill and at the foot, height of the foot, radius
    for (x0, x1, zf, r) in [(-3.9, -5.6, 11.4, 1.15), (-2.4, -3.2, PH + 1.0, 1.4), (-0.7, -0.6, PH + 0.6, 1.55), (1.0, 1.9, PH + 0.6, 1.5), (2.6, 3.8, PH + 1.6, 1.35), (3.9, 5.9, 9.0, 1.15)] {
        let at = |t: f64, y: f64| v(x0 + (x1 - x0) * t, y, ZF + (zf - ZF) * t);
        let foot = if zf < Z1 { -11.0 } else { -9.4 };
        let pts = [v(x0, -4.0, ZF + 0.5), v(x0, -8.0, ZF + 0.7), at(0.15, -9.7), at(0.45, -9.5), at(0.75, (foot - 9.5) / 2.0), at(1.0, foot)];
        out.push(wisp(cfg, &pts, r, r * 0.8, 16));
    }
    // the short strands roll up
    out.push(curl(cfg, v(-5.5, -9.6, 11.6), 4.4, 180.0, 0.9));
    out.push(curl(cfg, v(5.8, -9.6, 9.2), 4.8, 0.0, 0.9));
    out
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const SEED: u64 = 1502;
    let mut rng = Rng::new(SEED);
    let mut ops = Vec::new();
    for (x, y, r, h) in [(-9.6, -10.6, 3.2, 3.0), (9.8, -10.6, 3.0, 2.6), (-10.6, 10.2, 3.0, 4.4), (10.4, 10.2, 3.2, 3.8), (0.4, -11.4, 3.4, 2.4)] {
        ops.extend(bank(x, y, r, h, &mut rng, 6));
    }
    let mut parts = vec![mist_plate(cfg, 1, 1, SEED, &[Area::Disc([0.0, 0.0, 10.0])], &[], ops, 0.3)?];
    parts.extend([slab(11.3, PH - 1.0, PH + 1.6), slab(10.0, PH, Z1)]);
    parts.push(masonry(cfg, &mut rng));
    parts.extend(bell(cfg));
    parts.extend(spill(cfg));
    for ops in [ringer(cfg), bat(cfg), child(cfg)] {
        parts.push(sculpted(cfg, &ops)?);
    }
    // crystals on the corners of the wall head that still stand
    for a in [45.0, 225.0, 315.0] {
        let (x, y) = polar(0.0, 0.0, 11.1, a);
        parts.push(crystal(cfg, v(x, y, ZH), 0.85, 6.4, 3.0, a, 0.0));
    }
    parts.extend([curl(cfg, v(-10.6, 9.4, PH + 1.4), 6.8, 250.0, 1.0), curl(cfg, v(10.6, -9.4, PH + 0.8), 5.2, 100.0, 1.0)]);
    // lost blocks of the broken corner drift up past the spire
    let path = [v(7.9, 7.9, 45.0), v(10.0, 9.4, 49.5), v(10.6, 10.4, 55.0), v(9.6, 10.8, 60.5)];
    let ribbon = Drift { n: 3, size: [cfg.pick(3.0, 3.4), cfg.pick(2.0, 2.7)], r: cfg.pick(0.85, 1.05), end: 3.8, ang: 160.0 };
    parts.push(drift(cfg, &path, &mut rng, ribbon));
    parts.push(shard(v(10.2, 8.6, PH + 1.8), cfg.pick(2.8, 3.3), &mut rng));
    let limit = cuboid([-L, L], [-L, L], [0.0, 120.0]);

    // eight-sided slate spire: its lip fits the belfry, whose inner half width is `a` less a wall of the set
    let (a, h, over) = (IN + crate::kits::village::T, 25.0, 1.0);
    let roof = spire_roof(cfg, 0.0, 0.0, a, ZH, h, &mut rng, 9, over, 1.35, 2.4, &mut Joints::new());
    let spire = union(vec![roof, star_finial(cfg, 0.0, 0.0, ZH + h + over, 2.3, 2.2)]);
    filled(vec![("tower", &union(parts) ^ &limit), ("spire", &spire ^ &limit)])
}

// ---------------------------------------------------------------- who hears the bell, and who does not
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Result<Manifold> {
    Field::from_ops(ops, cfg.vox(0.1), 0.6).to_solid()
}

/// The bell ringer, a gnome. He sits on the right sill, his legs outside against the wall, and holds the clapper like a mallet.
fn ringer(cfg: &Cfg) -> Vec<Op> {
    // the sill is at height 0; he faces the right, so that his right side is toward the front
    let k = Local::new(v(8.0, 0.0, ZF), rot(0.0, 0.0, 90.0), 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.5, 1.2], [1.75, 1.5, 1.5]), 0.0),
        add(k.ell([0.0, 0.35, 3.0], [1.85, 1.7, 1.8]), 0.4),
        add(k.ell([0.0, 0.3, 4.9], [1.75, 1.4, 1.5]), 0.4),
        add(k.cone([0.0, 0.2, 5.8], [0.0, -0.1, 7.6], 0.95, 0.85), 0.2),
        add(Ring(k.p(0.0, 0.35, 2.4), k.dir(0.0, 0.0, 1.0), 1.7, 0.36), 0.05),
        add(k.cuboid([0.0, -1.45, 2.4], [0.55, 0.3, 0.5], 0.1), 0.03),
    ];
    for s in [-1.0, 1.0] {
        let (knee, ankle) = ([1.25 * s, -2.45, 1.05], [1.3 * s, -2.1, -3.0]);
        o.push(add(k.cone([0.85 * s, 0.2, 1.1], knee, 0.98, 0.84), 0.15));
        o.push(add(k.cone(knee, ankle, 0.8, 0.66), 0.1));
        o.push(add(Ring(k.p(1.29 * s, -2.16, -2.3), k.dir(0.0, -0.08, 1.0), 0.66, 0.34), 0.05)); // top of the boot
        o.push(add(k.cone([1.3 * s, -2.15, -3.4], [1.42 * s, -3.4, -3.8], 0.8, 0.62), 0.12));
        o.push(add(k.cone([1.42 * s, -3.4, -3.8], [1.45 * s, -3.75, -3.1], 0.55, cfg.r_haft(0.45)), 0.1)); // curled toe
    }

    // he turns his right ear to the bell and his face to the front
    let h = Local::new(k.p(0.0, -0.2, 8.6), rot(0.0, 0.0, 90.0) * rot(-10.0, 10.0, -20.0), 1.15);
    o.extend(ringer_head(cfg, &h));

    // right hand cupped behind the ear
    let palm = h.p(-2.05, 0.95, -0.1);
    let shoulder = k.p(-1.6, 0.3, 5.6);
    let (elbow, wrist) = two_bone(shoulder, palm, 2.6, 2.5, k.dir(-1.0, 0.0, -0.4));
    o.push(add(Cone(shoulder, elbow, 0.95, 0.78), 0.2));
    o.push(add(Cone(elbow, wrist, 0.7, 0.5), 0.08));
    o.push(add(Ring(elbow.lerp(wrist, 0.6), (wrist - elbow).unit(), 0.6, 0.34), 0.05)); // cuff
    o.push(add(h.ell([-2.1, 0.9, 0.1], [0.75, 0.42, 0.75]), 0.1));
    for x in cfg.choose(vec![-2.65, -2.15, -1.65], vec![-2.55, -1.65]) {
        let r = cfg.pick(0.3, 0.45);
        o.push(add(h.cone([x, 0.9, 0.5], [x - 0.1, 0.6, 1.6], r, r), 0.06));
    }

    // the clapper: loop, shaft, ball and the stub below the ball, held upside down
    let (grip, axis) = (k.p(2.5, -2.2, 4.4), k.dir(0.12, -0.1, 1.0));
    let r = cfg.pick(0.5, 0.6);
    let at = |t: f64| grip + axis * t;
    o.push(add(Cone(at(-1.7), at(3.6), r, r), 0.0));
    o.push(add(Ring(at(-2.3), k.dir(0.0, 1.0, 0.0), 0.68, cfg.pick(0.36, 0.5)), 0.05));
    o.push(add(Sphere(at(4.2), 1.15), 0.12));
    o.push(add(Cone(at(4.2), at(5.8), 0.55, 0.5), 0.08));
    let shoulder = k.p(1.6, 0.3, 5.6);
    let (elbow, wrist) = two_bone(shoulder, grip + k.dir(0.5, 1.0, -0.1) * 0.7, 2.5, 2.4, k.dir(0.6, 0.5, -1.0));
    o.push(add(Cone(shoulder, elbow, 0.95, 0.78), 0.2));
    o.push(add(Cone(elbow, wrist, 0.7, 0.5), 0.08));
    o.push(add(Ring(elbow.lerp(wrist, 0.6), (wrist - elbow).unit(), 0.6, 0.34), 0.05));
    let back = (wrist - grip).perp(axis).unit();
    o.push(add(Ellipsoid(grip + back * 0.4, v(0.6, 0.65, 0.9), frame(axis, back)), 0.08));
    let (n, step, rf) = cfg.choose((3, 0.55, 0.3), (2, 0.9, 0.5));
    for i in 0..n {
        let c = at(step * (f64::from(i) - 0.5 * f64::from(n - 1)));
        o.push(add(Ring(c, axis, r + 0.12, rf), 0.03));
    }
    o
}

/// Wide eyes, one brow up, the mouth open to ask what it was; ears, beard and a cap whose end nods over.
fn ringer_head(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let hair = cfg.r_feature(0.36);
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.45, 1.4, 1.45]), 0.1),
        // short beard
        add(h.cone([0.0, -0.7, -1.2], [0.0, -1.1, -2.1], 0.95, 0.6), 0.15),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.78 * s, -0.95, -0.4], 0.6), 0.12)); // cheek
        o.push(add(h.cone([1.25 * s, 0.1, 0.0], [2.35 * s, 0.4, 0.55], 0.6, cfg.r_feature(0.34)), 0.08));
        o.push(add(h.sphere([0.55 * s, -1.2, 0.22], cfg.pick(0.36, 0.45)), 0.02));
        let up = if s < 0.0 { 0.25 } else { 0.0 };
        o.push(add(h.cone([0.3 * s, -1.32, 0.72 + up], [1.0 * s, -1.05, 0.68 + up], hair, hair), 0.05));
        o.push(add(h.cone([0.12 * s, -1.6, -0.6], [1.1 * s, -1.35, -0.85], 0.4, hair), 0.05)); // moustache
    }
    o.push(sub(h.ell([0.0, -1.75, -1.25], [cfg.pick(0.36, 0.5), 0.5, 0.33]), 0.05));
    o.push(add(h.ell([0.0, -1.8, -0.15], [0.55, 0.7, 0.52]), 0.06));
    let cap = [[0.0, 0.05, 0.95], [0.0, 0.2, 2.2], [0.05, 0.5, 3.2], [0.15, 1.0, 3.6], [0.25, 1.5, 3.0]];
    o.push(add(h.vine(&cap, &[1.4, 1.02, 0.68, 0.54, 0.5]), 0.05));
    o.push(add(Ring(h.p(0.0, 0.0, 1.15), h.dir(0.0, 0.0, 1.0), 1.3, 0.4), 0.05));
    o.push(add(h.sphere([0.27, 1.6, 2.75], 0.62), 0.04));
    o
}

/// The bat. It hangs from the end of the headstock in the left opening and faces outward. Its frame is upside down: the feet
/// are at the origin, the head is at the far end of +z.
fn bat(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-7.6, 0.0, 49.0), rot(180.0, 0.0, 90.0), 1.0);
    let thin = cfg.r_haft(0.45);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 3.9], [1.45, 1.25, 2.2]), 0.0),
        add(k.ell([0.0, -0.25, 6.8], [1.5, 1.4, 1.4]), 0.3),
        add(k.ell([0.0, -1.4, 6.45], [0.75, 0.65, 0.55]), 0.12),
        add(k.sphere([0.0, -1.95, 6.6], cfg.pick(0.34, 0.5)), 0.05),
    ];
    let across = k.dir(1.0, 0.0, 0.0);
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.65 * s, 0.0, -0.3], [0.7 * s, 0.0, 2.6], 0.5, 0.6), 0.1));
        // wing: folded skin behind the body, then the arm up to the ear
        let skin = (k.p(1.6 * s, 0.4, 5.4), k.p(0.9 * s, 0.4, 1.7));
        o.push(add(FlatCone::new(skin.0, skin.1, 1.15, 0.4, cfg.pick(0.85, 1.1), across), 0.1));
        let (elbow, wrist) = ([2.4 * s, 0.1, 4.7], [1.75 * s, -0.4, 7.9]);
        o.push(add(k.cone([1.1 * s, 0.0, 5.0], elbow, 0.65, 0.52), 0.1));
        o.push(add(k.cone(elbow, wrist, 0.52, thin), 0.06));
        // ear, and the hand pressed on its root
        let ear = (k.p(1.0 * s, 0.1, 7.6), k.p(1.85 * s, 0.2, 9.9));
        o.push(add(FlatCone::new(ear.0, ear.1, 0.95, 0.4, cfg.pick(0.85, 1.05), across), 0.08));
        o.push(add(k.sphere(wrist, 0.68), 0.08));
        o.push(add(k.cone(wrist, [1.0 * s, -1.05, 8.05], thin, cfg.r_feature(0.32)), 0.06));
        if !cfg.fdm {
            // eyes squeezed shut, fangs, the fingers in the folded skin
            for z in [7.3, 6.9] {
                o.push(sub(k.cone([0.35 * s, -1.62, 7.05], [0.95 * s, -1.4, z], 0.15, 0.12), 0.02));
            }
            o.push(add(k.cone([0.32 * s, -1.75, 6.2], [0.32 * s, -1.8, 5.75], 0.3, 0.3), 0.03));
            for x in [1.2, 2.0] {
                o.push(add(k.cone([x * s, 0.75, 5.5], [(0.55 + 0.25 * x) * s, 0.75, 2.2], 0.3, 0.3), 0.08));
            }
        }
    }
    o
}

/// The ghost of a child on the front sill, where the mist goes over the edge.
fn child(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(0.1, -8.4, ZF + 1.4), rot(-6.0, 6.0, 0.0), 1.0);
    let mut o = vec![
        add(k.cone([0.0, 0.4, 0.4], [0.0, 0.0, 3.6], 1.75, 1.3), 0.0),
        add(k.ell([0.0, -0.15, 6.0], [1.75, 1.7, 1.75]), 0.4),
        // forelock
        add(k.cone([0.0, 0.3, 7.2], [0.5, 1.0, 8.7], 0.7, cfg.r_haft(0.45)), 0.4),
        // the shroud runs out over the edge
        add(k.cone([0.0, 0.0, 0.8], [0.0, -1.7, 0.2], 1.5, 1.1), 0.5),
        add(k.cone([0.0, -1.7, 0.2], [0.1, -2.5, -2.8], 1.1, 0.6), 0.4),
    ];
    let finger = cfg.pick(0.32, 0.5);
    for s in [-1.0, 1.0] {
        let (elbow, hand) = ([2.35 * s, -0.3, 5.0], [2.9 * s, -0.4, 7.3]);
        o.push(add(k.cone([1.0 * s, -0.1, 4.0], elbow, 0.75, 0.6), 0.3));
        o.push(add(k.cone(elbow, hand, 0.6, 0.5), 0.15));
        o.push(add(k.sphere(hand, 0.65), 0.1));
        for x in cfg.choose(vec![-0.5, 0.05, 0.6], vec![0.0]) {
            o.push(add(k.cone([2.9 * s + 0.6 * x, -0.45, 7.6], [2.95 * s + 1.1 * x, -0.55, 8.5], finger, finger), 0.06));
        }
        o.push(sub(k.ell([0.65 * s, -1.75, 6.35], [cfg.pick(0.34, 0.42), 0.6, 0.5]), 0.05));
    }
    o.push(sub(k.ell([0.0, -1.7, 5.2], [0.62, 0.65, 0.5]), 0.05));
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::eth_house::SEAT;
    use crate::kits::village::bounds;

    /// Each of the three is one body that reaches into what carries it, stays over the plate and below the spire, and keeps
    /// clear of the rest.
    #[test]
    fn only_spirits_and_bats_hear_the_bell() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let [ringer, bat, child] = [ringer(cfg), bat(cfg), child(cfg)].map(|ops| sculpted(cfg, &ops).unwrap());
            for (name, m) in [("ringer", &ringer), ("bat", &bat), ("child", &child)] {
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
                let b = bounds(m);
                assert!(b[0] > -L && b[1] > -L && b[3] < L && b[4] < L && b[5] < ZH - SEAT, "{name} {b:?}, fdm {fdm}");
            }
            let (walls, bell, mist) = (masonry(cfg, &mut Rng::new(1)), union(bell(cfg)), union(spill(cfg)));
            for (name, a, b, meet) in [
                ("ringer, walls", &ringer, &walls, true),
                ("bat, walls", &bat, &walls, true),
                ("bat, headstock", &bat, &bell, true),
                ("child, mist", &child, &mist, true),
                ("ringer, bell", &ringer, &bell, false),
                ("ringer, mist", &ringer, &mist, false),
                ("ringer, child", &ringer, &child, false),
                ("bat, mist", &bat, &mist, false),
                ("child, bell", &child, &bell, false),
            ] {
                assert_eq!((a ^ b).is_empty(), !meet, "{name}, fdm {fdm}");
            }
        }
    }
}
