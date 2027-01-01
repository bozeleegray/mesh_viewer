//! Island Fortress (#1540): the common wall, sea-worn ashlar, corbels, arrow slits, sea growth, surf, iron fittings and the
//! ballista. (Rust only)
//!
//! Walls, gate and bastions close into a ring: they share the profile of `wall`, the height `Z_WALK` of the wall-walk, the level
//! `YARD` of the paving behind them and the joint of `joint`. A wall stands on one row of squares with its outer face to the sea;
//! its parapet starts `JOINT_GAP` from each end, so that two pieces form an embrasure between them.
//!
//! Outer faces are a plane or a cone and all have the same slope, see `inset`. What grows on them or is fixed to them is placed by
//! a closure that gives the point and the outward normal for a place along the face and a height; angles are those of
//! `kits::underdark::polar` (0 = front, 90 = +X).
use crate::geom::{interp, v, M3, UP, V3};
use crate::kits::coast::gull;
use crate::kits::place::Local;
use crate::kits::sculpt::boulder;
use crate::kits::swamp::WATER;
use crate::kits::underdark::{ball, lathe};
use crate::kits::village::{at, bx, chain, cyl, cyl_x, cyl_y, cylinder, diff, hull, place, prism, prism_on, rod, solid, sphere, torus, union};
use crate::kits::village_join::{dogbone_clip, dogbone_socket};
use crate::kits::village_terrain::crag;
use crate::rng::Rng;
use crate::sdf::{add, sub, Displace, Field, Op, Sphere, Tube};
use crate::{Cfg, Manifold};
use std::f64::consts::{FRAC_1_SQRT_2, PI};

/// Half the clear gap between two neighboring pieces: the outer edge of a piece lies this far inside its squares.
pub const EDGE: f64 = 0.2;
/// Paving behind the walls and floors at ground level.
pub const YARD: f64 = 3.0;
/// Wall-walk and fighting decks.
pub const Z_WALK: f64 = 48.0;
/// Foot of the corbels that carry the parapet: they rise from here at 45 degrees.
pub const CORBEL: f64 = 39.5;
/// Thickness of a parapet, the height of its breast and of its merlons over the wall-walk.
pub const PARAPET: [f64; 3] = [2.4, 2.6, 6.5];
/// A parapet starts this far from the end of a piece.
pub const JOINT_GAP: f64 = 3.2;
/// Depth of a wall between its outer and inner edges.
pub const DEEP: f64 = 25.0;
/// Inner face of a wall, from its outer edge.
pub const INNER: f64 = 22.4;
/// Height of a course of ashlar; the courses start at `BED`.
pub const COURSE: f64 = 37.5 / 9.0;
pub const BED: f64 = 2.0;
/// Joint in the wall-walk: depth, width of the bar, radius and distance of the round end.
const JOINT: [f64; 4] = [3.0, 2.4, 2.0, 3.6];

/// How far the sloped outer face lies behind the outer edge at height z.
pub fn inset(z: f64) -> f64 {
    interp(z, &[BED, CORBEL], &[2.6, 5.2])
}

/// Outward normal of a sloped face that looks along `d` (level, length 1).
pub fn sloped(d: V3) -> V3 {
    (d + UP * (2.6 / 37.5)).unit()
}

/// Plain wall from x0 to x1 up to the wall-walk, without joints or parapet. Its outer edge lies at y = 0 and faces -Y.
pub fn wall(x0: f64, x1: f64) -> Manifold {
    let foot = inset(0.0);
    let top = inset(CORBEL);
    let profile = [
        [foot, 0.0],
        [INNER, 0.0],
        [INNER, Z_WALK - 0.7 - (DEEP - INNER)],
        [DEEP, Z_WALK - 0.7],
        [DEEP, Z_WALK],
        [0.0, Z_WALK],
        [0.0, CORBEL + top],
        [top, CORBEL],
        [foot, BED],
    ];
    prism(&profile, x0, x1)
}

/// Round body with the sloped face of the walls, its outer edge at radius r, `grow` wider, from z0 to z1 (at most `CORBEL`).
pub fn drum(cfg: &Cfg, r: f64, grow: f64, z0: f64, z1: f64) -> Manifold {
    let at = |z: f64| r - inset(z) + grow;
    let mut p = vec![[0.0, z0], [at(z0), z0]];
    if z0 < BED && BED < z1 {
        p.push([at(BED), BED]);
    }
    p.extend([[at(z1), z1], [0.0, z1]]);
    lathe(cfg, &p, 0.0, 0.0, 0.0, 128)
}

fn joint_width(cfg: &Cfg) -> (f64, f64) {
    (cfg.pick(0.35, 0.6), cfg.pick(0.35, 0.4))
}

/// Cutters for the ashlar of a `drum`: level joints, and on resin upright ones between `n` stones a course.
pub fn round_joints(cfg: &Cfg, r: f64, n: usize, rng: &mut Rng) -> Manifold {
    let (g, dep) = joint_width(cfg);
    let mut out = Vec::new();
    for i in 0..9 {
        let z = BED + i as f64 * COURSE;
        if i > 0 {
            let q = r - inset(z);
            out.push(&cyl(0.0, 0.0, z - g / 2.0, q + 1.0, g, cfg.seg(128)) - &cyl(0.0, 0.0, z - g, q - dep, 2.0 * g, cfg.seg(128)));
        }
        if !cfg.fdm {
            let turn = 0.5 * (i % 2) as f64 + rng.uniform(-0.1, 0.1);
            let q = |z: f64| -(r - inset(z));
            let slot = hull(&[z, z + COURSE].map(|z| bx(-g / 2.0, g / 2.0, q(z) - 1.0, q(z) + dep, z - 0.005, z + 0.005)));
            out.extend((0..n).map(|k| slot.rotate(0.0, 0.0, 360.0 * (k as f64 + turn) / n as f64)));
        }
    }
    union(&out)
}

/// Cutters for the ashlar of a flat face from x0 to x1 that looks to -Y and lies at y = face(z); `rows` courses from `BED` up.
pub fn flat_joints(cfg: &Cfg, x0: f64, x1: f64, rows: usize, face: impl Fn(f64) -> f64, rng: &mut Rng) -> Manifold {
    let (g, dep) = joint_width(cfg);
    let mut out = Vec::new();
    for i in 0..rows {
        let z = BED + i as f64 * COURSE;
        if i > 0 {
            out.push(bx(x0, x1, face(z) - 1.0, face(z) + dep, z - g / 2.0, z + g / 2.0));
        }
        let mut x = x0 + if i % 2 == 0 { rng.uniform(7.0, 9.5) } else { rng.uniform(3.0, 5.0) };
        while !cfg.fdm && x < x1 - 2.0 {
            out.push(hull(&[z, z + COURSE].map(|z| {
                bx(x - g / 2.0, x + g / 2.0, face(z) - 1.0, face(z) + dep, z - 0.005, z + 0.005)
            })));
            x += rng.uniform(7.0, 10.5);
        }
    }
    union(&out)
}

/// Pits that the salt has eaten into a face, as cutters: n of them, `u` along the face, between two heights.
pub fn pits(cfg: &Cfg, on: &dyn Fn(f64, f64) -> (V3, V3), u: [f64; 2], z: [f64; 2], n: usize, rng: &mut Rng) -> Manifold {
    let one = |rng: &mut Rng| {
        let r = rng.uniform(0.6, 1.1) * cfg.pick(1.0, 1.3);
        let (p, n) = on(rng.uniform(u[0], u[1]), rng.uniform(z[0], z[1]));
        at(&sphere(r, cfg.seg(16)), p + n * (0.62 * r))
    };
    union(&(0..n).map(|_| one(rng)).collect::<Vec<_>>())
}

/// Cutter for the recess between two corbels, for a 45-degree corbel course that looks to -Y; the origin is the middle of its
/// height, at its face. The head of the recess is pointed, so it prints without supports.
pub fn corbel_recess() -> Manifold {
    let q = FRAC_1_SQRT_2;
    let outline = [[-1.5, -2.2], [1.5, -2.2], [1.5, 1.2], [0.0, 2.7], [-1.5, 1.2]];
    prism_on(&outline, -1.2, 2.0, M3([v(1.0, 0.0, 0.0), v(0.0, -q, q), v(0.0, -q, -q)]), V3::splat(0.0))
}

/// Middle of the height of the corbel course.
pub fn corbel_middle() -> f64 {
    CORBEL + 0.5 * inset(CORBEL)
}

/// Straight parapet from x0 to x1 on the outer edge of a `wall`, with `gaps` embrasures 4.5 mm wide.
pub fn parapet(x0: f64, x1: f64, gaps: usize) -> Manifold {
    let [t, breast, h] = PARAPET;
    let c = 0.5;
    let (lo, hi) = (Z_WALK - 0.3, Z_WALK + h);
    let run = prism(&[[0.0, lo], [t, lo], [t, hi - c], [t - c, hi], [c, hi], [0.0, hi - c]], x0, x1);
    let merlon = (x1 - x0 - 4.5 * gaps as f64) / (gaps + 1) as f64;
    let cut = |k: usize| x0 + merlon + k as f64 * (merlon + 4.5);
    let cuts: Vec<Manifold> = (0..gaps).map(cut).map(|x| bx(x, x + 4.5, -1.0, t + 1.0, Z_WALK + breast, hi + 1.0)).collect();
    diff(&run, &cuts)
}

/// Parapet on the outer edge (radius r) of a round deck from the angle a0 to a1 (at most 180 degrees apart), with `gaps`
/// embrasures 4.5 mm wide.
pub fn round_parapet(cfg: &Cfg, r: f64, a0: f64, a1: f64, gaps: usize) -> Manifold {
    let [t, breast, h] = PARAPET;
    let c = 0.5;
    let (lo, hi) = (Z_WALK - 0.3, Z_WALK + h);
    let ring = lathe(cfg, &[[r - t, lo], [r, lo], [r, hi - c], [r - c, hi], [r - t + c, hi], [r - t, hi - c]], 0.0, 0.0, 0.0, 128);
    let gap = (4.5 / (r - 0.5 * t)).to_degrees();
    let merlon = (a1 - a0 - gap * gaps as f64) / (gaps + 1) as f64;
    let cut = bx(-2.25, 2.25, -r - 1.0, -r + t + 1.0, Z_WALK + breast, hi + 1.0);
    let cuts: Vec<Manifold> =
        (0..gaps).map(|k| cut.rotate(0.0, 0.0, a0 + merlon + 0.5 * gap + k as f64 * (merlon + gap))).collect();
    &diff(&ring, &cuts) ^ &wedge(2.0 * r, a0, a1, lo - 1.0, hi + 1.0)
}

/// Sector of a disc between two angles, at most 180 degrees apart.
pub fn wedge(r: f64, a0: f64, a1: f64, z0: f64, z1: f64) -> Manifold {
    let n = ((a1 - a0) / 6.0).ceil().max(1.0) as usize;
    let mut p = vec![[0.0, 0.0]];
    p.extend((0..=n).map(|i| crate::kits::underdark::polar(0.0, 0.0, r, a0 + (a1 - a0) * i as f64 / n as f64)));
    Manifold::extrude(&crate::kits::village::section(&crate::kits::village::ccw(&p)), z1 - z0).translate(0.0, 0.0, z0)
}

/// Cutter for an arrow slit in a wall that looks to -Y: a cross-shaped slit 10 mm tall from z up, and behind it a splay with a
/// pointed head that opens to the room. The room starts at y = -near, the outer face lies at y = -far.
pub fn slit(cfg: &Cfg, near: f64, far: f64, z: f64) -> Manifold {
    let w = cfg.pick(0.65, 0.8);
    let y = 1.8 - far;
    let inner = [[-3.0, z - 1.0], [3.0, z - 1.0], [3.0, z + 7.5], [0.0, z + 10.5], [-3.0, z + 7.5]];
    let outer = [[-w, z], [w, z], [w, z + 9.2], [0.0, z + 10.0], [-w, z + 9.2]];
    let prism = |p: &[[f64; 2]], y0: f64, y1: f64| crate::kits::capital::xz_prism(p, y0, y1);
    let arm = z + 5.6;
    union(&[
        hull(&[prism(&inner, 0.99 - near, 1.0 - near), prism(&outer, y, y + 0.01)]),
        prism(&outer, -far - 2.0, y + 0.02),
        bx(-1.9, 1.9, -far - 2.0, y - 0.3, arm - w, arm + w),
    ])
}

/// Dressed stones round a `slit`; the caller cuts them to the face, about 0.5 mm proud of it.
pub fn slit_frame(far: f64, z: f64) -> Manifold {
    let block = |x: f64, z0: f64, z1: f64| bx(-x, x, -far - 2.0, 1.5 - far, z0, z1);
    union(&[block(3.0, z - 2.0, z), block(2.6, z - 0.1, z + 10.6), block(3.2, z + 10.5, z + 12.5)])
}

/// Cutter for the joint of the wall-walk at the end (x, y) of a piece that looks along `ang` (degrees from +X).
pub fn joint(cfg: &Cfg, x: f64, y: f64, ang: f64) -> Manifold {
    let [depth, bar, r, reach] = JOINT;
    dogbone_socket(cfg, [x, y, ang], Z_WALK, depth, bar, r, reach)
}

/// Clip for two joints, lying at (x, y) with its bottom at z.
pub fn clip(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let [depth, bar, r, reach] = JOINT;
    dogbone_clip(cfg, x, y, z, 0.0, depth, bar, r, reach)
}

// ---------------------------------------------------------------- sea

/// Black sea rock: broken boulders [(center, radii)] with a crag's grain, cut off at the water.
pub fn sea_rock(cfg: &Cfg, stones: &[(V3, V3)], seed: u64) -> Manifold {
    let mut rng = Rng::new(seed);
    let grain = crag(seed as i64);
    let amp = cfg.pick(0.3, 0.2);
    let ops: Vec<Op> = stones.iter().map(|&(c, r)| add(Displace(boulder(c, r, &mut rng, 22), grain.clone(), amp), 0.35)).collect();
    &solid(Field::from_ops(&ops, cfg.vox(0.16), 1.0)) ^ &bx(-200.0, 200.0, -200.0, 200.0, WATER - 0.4, 200.0)
}

/// Foam where the water breaks along the points (x, y): a ridge of radius r with bubbles.
pub fn foam(cfg: &Cfg, pts: &[[f64; 2]], r: f64, seed: u64) -> Manifold {
    let mut rng = Rng::new(seed);
    let z = WATER + 0.1 * r;
    let line: Vec<V3> = pts.iter().map(|p| v(p[0], p[1], z)).collect();
    let mut ops = vec![add(Tube::new(&line, &vec![0.75 * r; line.len()], true), 0.0)];
    for w in line.windows(2) {
        for _ in 0..((w[1] - w[0]).len() / (0.7 * r)).ceil() as usize {
            let side = v(rng.uniform(-0.45, 0.45), rng.uniform(-0.45, 0.45), rng.uniform(0.1, 0.5)) * r;
            ops.push(add(Sphere(w[0].lerp(w[1], rng.uniform(0.0, 1.0)) + side, r * rng.uniform(0.45, 0.7)), 0.12));
        }
    }
    &solid(Field::from_ops(&ops, cfg.vox(0.12), 0.6)) ^ &bx(-200.0, 200.0, -200.0, 200.0, WATER - 0.4, 200.0)
}

/// Wave that breaks on a face: tongues of water that run up it from the place u, `h` high in the middle, and end in drops. They
/// lie on the face all the way.
pub fn splash(cfg: &Cfg, on: &dyn Fn(f64, f64) -> (V3, V3), u: f64, spread: f64, h: f64) -> Manifold {
    let tongue = |k: i32| {
        let q = f64::from(k) / 4.0;
        let top = h * (1.0 - 0.55 * q * q) * if k % 2 == 0 { 1.0 } else { 0.78 };
        let p = |t: f64, off: f64| {
            let (p, n) = on(u + spread * q * (0.55 + 0.45 * t), WATER - 0.3 + top * t);
            p + n * off
        };
        let tip = cfg.pick(0.55, 0.7);
        union(&[
            chain(&[p(0.0, 0.7), p(0.45, 0.5), p(0.8, 0.35), p(1.0, 0.45)], &[1.5, 1.05, 0.75, tip], cfg.seg(16)),
            at(&sphere(1.55 * tip, cfg.seg(16)), p(1.0, 0.75 * tip)),
        ])
    };
    union(&(-4..=4).map(tongue).collect::<Vec<_>>())
}

/// Fringe of weed that hangs from the high-water line over a face, `u` along the face in steps of `step`.
pub fn weed(cfg: &Cfg, on: &dyn Fn(f64, f64) -> (V3, V3), u: [f64; 2], step: f64, rng: &mut Rng) -> Manifold {
    let n = ((u[1] - u[0]) / step).round().max(1.0) as usize;
    let strand = |i: usize| {
        let a = u[0] + (u[1] - u[0]) * (i as f64 + rng.uniform(0.3, 0.7)) / n as f64;
        let (top, l) = (rng.uniform(6.4, 8.2), rng.uniform(2.6, 4.6));
        let r = cfg.pick(0.5, 0.65);
        let line: Vec<V3> = [0.0, 0.35, 0.7, 1.0]
            .iter()
            .map(|t| {
                let (p, n) = on(a + step * rng.uniform(-0.25, 0.25), top - l * t);
                p + n * 0.1
            })
            .collect();
        chain(&line, &[1.3 * r, r, 1.25 * r, 0.9 * r], cfg.seg(12))
    };
    union(&(0..n).map(strand).collect::<Vec<_>>())
}

/// n barnacles on a face below the weed line, some in groups.
pub fn barnacles(cfg: &Cfg, on: &dyn Fn(f64, f64) -> (V3, V3), u: [f64; 2], step: f64, n: usize, rng: &mut Rng) -> Manifold {
    let mut out = Vec::new();
    let mut c = [0.0; 2];
    for i in 0..n {
        // every third one starts a group
        c = if i % 3 == 0 {
            [rng.uniform(u[0], u[1]), rng.uniform(8.4, 11.0)]
        } else {
            [(c[0] + rng.uniform(-1.0, 1.0) * step).clamp(u[0], u[1]), c[1] + rng.uniform(-1.4, 1.4)]
        };
        let r = rng.uniform(0.75, 1.1) * cfg.pick(1.0, 1.2);
        let (p, d) = on(c[0], c[1]);
        // the mouth would be too fine for FDM
        let mut prof = vec![[0.0, -0.4], [r, -0.4], [r, 0.0], [0.62 * r, 0.8 * r]];
        prof.extend(if cfg.fdm { vec![[0.0, 0.8 * r]] } else { vec![[0.32 * r, 0.8 * r], [0.25 * r, 0.4 * r], [0.0, 0.4 * r]] });
        out.push(place(&lathe(cfg, &prof, 0.0, 0.0, 0.0, 20), crate::geom::basis(d, UP), p));
    }
    union(&out)
}

// ---------------------------------------------------------------- fittings

/// Drain spout in the shape of a sea beast's head with an open mouth. It looks to -Y, its neck grows out of a wall whose face
/// lies at the origin; it reaches 4.7 mm forward and rises to 2.7 mm.
pub fn beast_spout(cfg: &Cfg) -> Manifold {
    let k = Local::new(V3::splat(0.0), M3::ID, 1.0);
    let thin = cfg.pick(0.4, 0.55);
    let mut o = vec![
        add(k.cone([0.0, 1.4, -2.0], [0.0, -2.0, 0.6], 1.9, 1.5), 0.0),
        add(k.cone([0.0, -1.9, 1.1], [0.0, -3.8, 0.9], 1.25, 0.8), 0.25), // upper jaw
        add(k.cone([0.0, -1.6, -0.7], [0.0, -3.5, -0.95], 0.95, 0.65), 0.2), // lower jaw
        sub(k.cone([0.0, -5.2, 0.05], [0.0, -1.2, 0.15], 0.62, 0.55), 0.1),
        add(k.cone([0.0, -1.4, 1.9], [0.0, 0.6, 2.1], thin, thin), 0.15), // crest
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere([0.85 * s, -2.1, 1.75], 0.5), 0.05));
        o.push(add(k.cone([0.5 * s, -2.7, 1.9], [1.35 * s, -1.6, 2.2], 0.35, 0.35), 0.1)); // brow
        o.push(add(k.sphere([0.4 * s, -4.1, 1.35], 0.38), 0.1)); // nostril
        for (y, z) in [(-0.9, 0.9), (-0.7, -0.2)] {
            o.push(add(k.cone([1.1 * s, y, z], [2.3 * s, y + 0.9, z + 0.8], 0.6, thin), 0.15)); // gill fins
        }
        if !cfg.fdm {
            o.push(sub(k.sphere([1.05 * s, -2.5, 1.85], 0.2), 0.03));
        }
    }
    solid(Field::from_ops(&o, cfg.vox(0.1), 0.5))
}

/// Iron rung in a face at p with the outward normal n, w wide.
pub fn rung(cfg: &Cfg, p: V3, n: V3, w: f64) -> Manifold {
    let side = UP.cross(n).unit() * (0.5 * w);
    let r = cfg.pick(0.5, 0.65);
    chain(&[p - side - n * 0.5, p - side + n * 1.6, p + side + n * 1.6, p + side - n * 0.5], &[r], cfg.seg(16))
}

/// Mooring ring at p on a face with the normal n: eye bolt on a plate, the ring hangs flat on the wall.
pub fn mooring_ring(cfg: &Cfg, p: V3, n: V3) -> Manifold {
    let m = crate::geom::basis(n, UP);
    let r = cfg.pick(0.5, 0.65);
    let plate = cylinder(0.9, 1.7, 1.5, cfg.seg(32)).translate(0.0, 0.0, -0.4);
    let eye = sphere(0.95, cfg.seg(20)).translate(0.0, 0.0, 0.9);
    let ring = torus(2.2, r, cfg.seg(12), cfg.seg(48)).translate(0.0, -2.2, 0.8 * r);
    place(&union(&[plate, eye, ring]), m, p)
}

/// Iron chain along the points, whose links reach into each other and are fused; `n`: the side on which every other link is flat.
pub fn iron_chain(cfg: &Cfg, pts: &[V3], n: V3) -> Manifold {
    let (r, cr) = (cfg.pick(0.95, 1.1), cfg.pick(0.38, 0.52));
    let link = torus(r, cr, cfg.seg(12), cfg.seg(28)).scale(1.4, 1.0, 1.0);
    let pitch = 2.8 * (r - cr) + 0.25;
    let mut out = Vec::new();
    let mut along = 0.0;
    let mut start = 0.0;
    for w in pts.windows(2) {
        let (l, d) = ((w[1] - w[0]).len(), (w[1] - w[0]).unit());
        while along <= start + l {
            let flat = n.perp(d).unit();
            let z = if out.len() % 2 == 0 { flat } else { d.cross(flat) };
            out.push(place(&link, M3([d, z.cross(d), z]), w[0] + d * (along - start)));
            along += pitch;
        }
        start += l;
    }
    union(&out)
}

/// Peg of the ballista and its socket: radius of the peg, depth of the socket.
const PEG: [f64; 2] = [2.0, 4.0];

/// Cutter for the ballista's socket in a deck, at the origin: the hole, and the outline of an iron plate round it.
pub fn ballista_socket(cfg: &Cfg) -> Manifold {
    let g = cfg.pick(0.4, 0.6);
    let rim = &cyl(0.0, 0.0, -0.4, 4.4 + g, 1.4, cfg.seg(64)) - &cyl(0.0, 0.0, -1.0, 4.4, 3.0, cfg.seg(64));
    union(&[cyl(0.0, 0.0, -PEG[1], PEG[0] + cfg.pick(0.25, 0.35), PEG[1] + 1.0, cfg.seg(40)), rim])
}

/// Ballista on a post, drawn and loaded, its peg in the origin and the bolt pointing to -Y. A gull has built its nest on the frame:
/// whoever wants to shoot must answer to her. 14.2 mm from the origin to the point of the bolt, 10.5 mm to either side.
pub fn ballista(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(32);
    let thin = cfg.pick(0.5, 0.65);
    let post = [[0.0, -3.6], [PEG[0] - 0.3, -3.6], [PEG[0], -3.3], [PEG[0], 0.0], [3.6, 0.0], [3.6, 0.8], [1.7, 2.7], [1.7, 5.2], [2.7, 6.2], [2.7, 7.0], [0.0, 7.0]];
    let stock = &bx(-1.4, 1.4, -11.5, 11.5, 6.4, 8.9) - &bx(-0.4, 0.4, -12.0, 12.0, 8.5, 10.0);
    let mut out = vec![
        lathe(cfg, &post, 0.0, 0.0, 0.0, 40),
        stock,
        rod(v(0.0, 0.0, 3.0), v(0.0, 5.5, 7.4), 0.9, s),
        rod(v(0.0, 0.0, 3.0), v(0.0, -5.5, 7.4), 0.9, s),
        // lower and upper beam of the frame
        bx(-6.2, 6.2, -8.6, -5.4, 6.0, 7.7),
        bx(-6.2, 6.2, -8.6, -5.4, 12.2, 13.6),
        // bolt with its head and two fins
        cyl_y(0.0, 9.35, cfg.pick(0.65, 0.75), -12.0, 4.2, s),
        hull(&[bx(-1.1, 1.1, -11.7, -11.4, 8.8, 9.9), bx(-0.3, 0.3, -14.2, -14.1, 9.05, 9.65)]),
        bx(-1.5, 1.5, 1.4, 4.0, 9.35 - thin, 9.35 + thin),
        bx(-thin, thin, 1.4, 4.0, 9.0, 10.8),
        // claw that holds the string, and the drum of the winch
        bx(-1.0, 1.0, 4.1, 6.2, 8.7, 10.4),
        cyl_x(9.6, 9.9, 0.9, -3.4, 3.4, s),
        rod(v(0.0, 5.8, 9.9), v(0.0, 9.6, 10.4), thin, s),
    ];
    for s1 in [-1.0, 1.0] {
        let x = 4.4 * s1;
        // twisted skein between the beams, with its washer and key
        out.push(cyl(x, -7.0, 7.5, 1.5, 4.9, s));
        if !cfg.fdm {
            out.extend((0..3).map(|k| at(&torus(1.45, 0.3, 10, s), v(x, -7.0, 8.6 + 1.2 * f64::from(k)))));
        }
        out.push(cyl(x, -7.0, 13.5, 1.8, 0.9, s));
        let key = cfg.pick(0.4, 0.5);
        out.push(bx(x - 1.9, x + 1.9, -7.0 - key, -7.0 + key, 14.3, 15.1));
        // arm and its half of the string
        let tip = v(9.6 * s1, -2.6, 9.9);
        out.push(chain(&[v(x, -7.0, 9.9), tip], &[1.0, 0.75], s));
        out.push(rod(tip, v(0.0, 4.6, 9.9), thin, s));
        // cheek of the winch with four spokes
        out.push(hull(&[bx(1.3 * s1 - 0.5, 1.3 * s1 + 0.5, 8.0, 11.2, 7.0, 8.0), cyl_x(9.6, 9.9, 1.4, 1.3 * s1 - 0.5, 1.3 * s1 + 0.5, s)]));
        let c = v(3.2 * s1, 9.6, 9.9);
        for a in [45.0, 135.0f64] {
            let d = v(0.0, a.to_radians().cos(), a.to_radians().sin()) * 2.5;
            out.push(rod(c - d, c + d, thin, s));
        }
    }
    // nest on the upper beam, an egg in front of her; she looks back at the crew
    let nest = v(0.0, -7.0, 13.4);
    out.push(at(&lathe(cfg, &[[0.0, 0.0], [1.6, 0.0], [2.5, 0.9], [2.5, 1.5], [1.9, 1.9], [1.3, 1.2], [0.0, 1.2]], 0.0, 0.0, 0.0, 32), nest));
    if !cfg.fdm {
        for i in 0..9 {
            let (s0, c0) = (2.0 * PI * f64::from(i) / 9.0).sin_cos();
            let (s1, c1) = (2.0 * PI * f64::from(i) / 9.0 + 1.3).sin_cos();
            let h = 1.0 + 0.3 * f64::from(i % 3);
            out.push(rod(nest + v(2.35 * c0, 2.35 * s0, h), nest + v(2.35 * c1, 2.35 * s1, h + 0.35), 0.38, 10));
        }
    }
    out.push(at(&gull(cfg).scale(0.9, 0.9, 0.9).rotate(0.0, 0.0, -90.0), nest + v(0.0, -1.0, 1.3)));
    out.push(ball(cfg, 1.35, -5.9, 15.1, 0.75, [0.85, 0.85, 1.1], 20));
    union(&out)
}

/// Portcullis in the plane y = 0, `half` wide to either side and h high from z = 0, t thick: pointed bars, cross bars, a stile at
/// each side that runs in the slot of the wall, and a beam at the top with two rings to lift it by (2.6 mm above h).
pub fn portcullis(cfg: &Cfg, half: f64, h: f64, t: f64) -> Manifold {
    let (w, y) = (cfg.pick(0.65, 0.75), 0.5 * t);
    let mut out = vec![bx(-half, half, -y, y, h - 3.0, h)];
    out.extend([-1.0, 1.0].map(|s| bx((s * half).min(s * (half - 2.0)), (s * half).max(s * (half - 2.0)), -y, y, 0.0, h)));
    let n = (2.0 * (half - 2.0) / 3.6).round() as usize;
    for i in 1..n {
        let x = -(half - 1.0) + 2.0 * (half - 1.0) * i as f64 / n as f64;
        out.push(bx(x - w, x + w, -y, y, 2.0, h - 1.0));
        out.push(hull(&[bx(x - w, x + w, -y, y, 2.0, 2.1), bx(x - 0.3, x + 0.3, -0.3, 0.3, 0.2, 0.3)]));
    }
    let rows = ((h - 6.0) / 5.4).round() as usize;
    out.extend((0..rows).map(|k| 3.4 + (h - 6.4) * k as f64 / rows as f64).map(|z| bx(1.0 - half, half - 1.0, 0.25 - y, y - 0.25, z, z + 2.0 * w)));
    let ring = torus(1.4, cfg.pick(0.5, 0.65), 12, cfg.seg(32)).rotate(90.0, 0.0, 0.0);
    out.extend([-0.5, 0.5].map(|q| ring.translate(q * half, 0.0, h + 0.7)));
    union(&out)
}

/// Windlass on a floor at the origin, its axle along X: two trestles, a drum wound with chain, a wheel of four handles at +X. Within
/// 5.3 mm in x, 2.7 in y and 7.6 in height.
pub fn windlass(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(28);
    let z = 4.7;
    let mut out = vec![cyl_x(0.0, z, 1.3, -3.4, 3.4, s), cyl_x(0.0, z, 0.7, -3.8, 5.0, s)];
    for x in [-3.0, 3.0] {
        out.push(hull(&[bx(x - 0.6, x + 0.6, -2.4, 2.4, 0.0, 0.7), cyl_x(0.0, z, 1.7, x - 0.6, x + 0.6, s)]));
    }
    let r = cfg.pick(0.45, 0.6);
    out.extend([-1.5, -0.5, 0.5, 1.5].map(|x| torus(1.55, r, 12, s).rotate(0.0, 90.0, 0.0).translate(x, 0.0, z)));
    for a in [40.0, 130.0f64] {
        let d = v(0.0, a.to_radians().cos(), a.to_radians().sin()) * 2.1;
        out.push(rod(v(4.7, 0.0, z) - d, v(4.7, 0.0, z) + d, cfg.r_haft(0.5), 16));
    }
    union(&out)
}

/// Octopus on a flat face, its eyes at the place u and the height z: it has taken a sword from a guard and holds it up beside its
/// head. It covers 8.5 mm to either side, 11 below and 13 above, and stands 3 mm out.
pub fn octopus(cfg: &Cfg, on: &dyn Fn(f64, f64) -> (V3, V3), u: f64, z: f64) -> Manifold {
    let (c, n) = on(u, z);
    let k = Local::new(c, crate::geom::basis(n, UP), 1.0);
    let tip = cfg.pick(0.45, 0.55);
    let mut o = vec![
        add(k.ell([0.0, 2.6, 0.9], [2.0, 2.9, 1.7]), 0.0),
        add(k.sphere([0.0, -0.4, 0.9], 1.6), 0.5),
    ];
    let mut arm = |pts: &[[f64; 2]]| {
        let line: Vec<[f64; 3]> = pts.iter().map(|p| [p[0], p[1], 0.3]).collect();
        o.push(add(k.vine(&line, &[1.05, 0.9, 0.75, 0.6, tip]), 0.25));
    };
    // the arm with the sword, and the seven others
    arm(&[[1.0, -0.6], [3.6, -1.4], [5.4, 0.4], [5.9, 2.2], [7.2, 2.4]]);
    arm(&[[-1.0, -0.8], [-3.6, -1.6], [-6.0, -0.4], [-7.0, 1.6], [-5.8, 2.6]]);
    for s in [-1.0, 1.0] {
        arm(&[[0.9 * s, -1.4], [3.0 * s, -4.0], [5.4 * s, -5.0], [7.4 * s, -4.2], [7.4 * s, -2.8]]);
        arm(&[[0.6 * s, -1.7], [1.9 * s, -5.2], [3.6 * s, -7.8], [5.6 * s, -8.0], [6.0 * s, -6.7]]);
        arm(&[[0.3 * s, -1.8], [0.6 * s, -5.0], [1.0 * s, -8.2], [2.2 * s, -10.2], [3.4 * s, -9.8]]);
    }
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere([0.95 * s, 0.2, 2.1], 0.6), 0.1));
        if !cfg.fdm {
            // the pupils are level slits
            o.push(sub(k.cone([0.7 * s, 0.2, 2.8], [1.2 * s, 0.2, 2.8], 0.16, 0.16), 0.03));
        }
    }
    let flat = cfg.pick(0.4, 0.55);
    o.extend([
        add(k.cuboid([6.2, 8.4, 0.5], [0.75, 4.2, flat], 0.1), 0.0),
        add(k.cuboid([6.2, 4.2, 0.5], [1.7, 0.45, 0.6], 0.1), 0.05),
        add(k.cone([6.2, 0.9, 0.5], [6.2, 4.2, 0.5], 0.5, 0.5), 0.05),
        add(k.sphere([6.2, 0.7, 0.5], 0.8), 0.05),
    ]);
    solid(Field::from_ops(&o, cfg.vox(0.1), 0.6))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn cfgs() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { draft: true, fdm, ..Cfg::default() })
    }

    fn bodies(m: &Manifold) -> usize {
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    fn front(u: f64, z: f64) -> (V3, V3) {
        (v(u, inset(z), z), sloped(v(0.0, -1.0, 0.0)))
    }

    /// Loose fittings are one body each and stay within the room their descriptions give.
    #[test]
    fn fittings_are_one_body() {
        for cfg in &cfgs() {
            let ring = mooring_ring(cfg, V3::splat(0.0), v(0.0, -1.0, 0.0));
            let links = iron_chain(cfg, &[v(0.0, 0.0, 20.0), v(1.0, 0.0, 12.0), v(4.0, -1.0, 4.0)], v(0.0, -1.0, 0.0));
            for (name, m) in [("ballista", ballista(cfg)), ("spout", beast_spout(cfg)), ("ring", ring), ("chain", links)] {
                assert_eq!(bodies(&m), 1, "{name}, fdm {}", cfg.fdm);
            }
            for (name, m, x, y, z) in [
                ("portcullis", portcullis(cfg, 10.25, 45.0, 2.2), 10.26, 1.11, 47.8),
                ("windlass", windlass(cfg), 5.3, 2.7, 7.6),
                ("octopus", octopus(cfg, &front, 0.0, 20.0), 8.7, 3.86, 33.2),
            ] {
                assert_eq!(bodies(&m), 1, "{name}, fdm {}", cfg.fdm);
                let b = bounds(&m);
                assert!(b[0] > -x && b[3] < x && b[1] > -y && b[5] < z, "{name}, fdm {}: {b:.2?}", cfg.fdm);
            }
            // it stays within the outer edge of the wall
            assert!(bounds(&octopus(cfg, &front, 0.0, 20.0))[1] > 0.0);
            let b = bounds(&ballista(cfg));
            assert!(b[0] > -10.6 && b[3] < 10.6 && b[1] > -14.3 && b[4] < 12.6 && b[2] > -3.7, "{b:?}");
            let b = bounds(&beast_spout(cfg));
            assert!(b[1] > -4.8 && b[5] < 2.8, "{b:?}");
        }
    }

    /// The peg goes into the socket, and only the peg.
    #[test]
    fn ballista_fits_its_socket() {
        for cfg in &cfgs() {
            let deck = &bx(-20.0, 20.0, -20.0, 20.0, -6.0, 0.0) - &ballista_socket(cfg);
            assert!((&deck ^ &ballista(cfg)).volume() < 0.05);
        }
    }

    /// Everything that grows on a wall is rooted in it, and the cutters leave one body.
    #[test]
    fn wall_stays_whole() {
        for cfg in &cfgs() {
            let rng = &mut Rng::new(1540);
            let joints = flat_joints(cfg, -25.0, 25.0, 9, inset, rng);
            let recess: Vec<Manifold> = (-4..=4).map(|i| corbel_recess().translate(5.0 * f64::from(i), 0.5 * inset(CORBEL), corbel_middle())).collect();
            let m = diff(&wall(-25.0, 25.0), &[vec![joints, pits(cfg, &front, [-24.0, 24.0], [10.0, 38.0], 20, rng), joint(cfg, 25.0, 12.5, 0.0)], recess].concat());
            assert_eq!(bodies(&m), 1);
            let grown = union(&[
                m,
                parapet(-21.8, 21.8, 4),
                weed(cfg, &front, [-24.0, 24.0], 1.6, rng),
                barnacles(cfg, &front, [-24.0, 24.0], 1.5, 24, rng),
                splash(cfg, &front, 0.0, 8.0, 12.0),
                rung(cfg, front(12.0, 20.0).0, front(12.0, 20.0).1, 5.0),
            ]);
            assert_eq!(bodies(&grown), 1, "fdm {}", cfg.fdm);
            let b = bounds(&grown);
            assert!(b[1] > -0.01 && (b[4] - DEEP).abs() < 0.01 && (b[5] - Z_WALK - PARAPET[2]).abs() < 0.01, "{b:?}");
        }
    }

    /// The slit goes through the wall, and rock and foam stand in the water.
    #[test]
    fn slit_and_sea() {
        for cfg in &cfgs() {
            let far = 25.0 - inset(20.0);
            let wall = &drum(cfg, 25.0, 0.0, 0.0, CORBEL) - &cyl(0.0, 0.0, YARD, 14.0, 50.0, 64);
            let holed = &wall - &slit(cfg, 14.0, far, 15.0);
            let probe = cyl_y(0.0, 20.0, 0.3, -30.0, 0.0, 12);
            assert!((&holed ^ &probe).is_empty());
            assert_eq!(bodies(&(&holed - &round_joints(cfg, 25.0, 14, &mut Rng::new(1)))), 1);
            let rock = sea_rock(cfg, &[(v(0.0, 0.0, 2.0), v(4.0, 4.0, 6.0)), (v(4.0, 1.0, 2.0), v(3.0, 3.0, 3.0))], 3);
            let spray = foam(cfg, &[[-6.0, 0.0], [0.0, -5.0], [6.0, 0.0]], 0.9, 4);
            for m in [&rock, &spray] {
                assert_eq!(bodies(m), 1);
                assert!((bounds(m)[2] - (WATER - 0.4)).abs() < 1e-6);
            }
            let round = round_parapet(cfg, 25.0, -55.0, 90.0, 4);
            assert_eq!(bodies(&round), 1);
        }
    }
}
