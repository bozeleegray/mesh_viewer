//! Stargazer's Spire (#1500), 2x2. Pieces: tower, gallery, crown. A twisted eight-sided shaft on a flare of mist, with a
//! curved stair up to the door. The chamber lies under a lift-off gallery that carries an armillary sphere; the open
//! crown of crystals over it lifts off as well.
use crate::geom::{V3, linspace, v};
use crate::kits::eth::*;
use crate::kits::eth_house::{C8, LIM2, SEAT, T8, constellation, door_leaf, doorway, globe, oct, round_table, star_disc, star_finial, window};
use crate::kits::underdark::{Area, filled, stool};
use crate::kits::village::{CLEAR, diff, revolve, rod, torus};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// The tower stands this far behind the middle of the plate.
const CY: f64 = 2.0;
/// Floor and wall head of the chamber, foot of the corbel, floor of the gallery.
const FZ: f64 = 14.0;
const ZW: f64 = 54.0;
const ZC: f64 = 84.0;
const ZG: f64 = 93.0;
/// Shaft: half the distance between opposite faces at the chamber and under the corbel; radius of the round chamber.
const A0: f64 = 12.4;
const A1: f64 = 9.0;
const ROOM: f64 = 9.8;
/// Half the distance between opposite faces of the gallery.
const AG: f64 = 16.0;
/// Front of the door case.
const YP: f64 = 13.6;
/// Height of a course of stone.
const COURSE: f64 = 4.0;
/// Stair: inner and outer radius, ends of the landing on the left and at the stair, degrees to a step, number of steps.
const RI: f64 = 11.0;
const RO: f64 = 21.8;
const A_LEFT: f64 = 40.0;
const A_LAND: f64 = 24.0;
const A_STEP: f64 = 13.0;
const STEPS: usize = 9;

/// Turn of the shaft at the height z: a quarter turn from the chamber floor to the corbel, so that the gallery is square
/// to the plate.
fn twist(z: f64) -> f64 {
    90.0 * (z - FZ) / (ZC - FZ)
}

fn apothem(z: f64) -> f64 {
    A0 - (A0 - A1) * ((z - ZW) / (ZC - ZW)).clamp(0.0, 1.0)
}

fn at_angle(r: f64, a: f64, z: f64) -> V3 {
    let (x, y) = polar(0.0, 0.0, r, a);
    v(x, y, z)
}

/// Eight-sided solid with the outline (half width across the faces, z).
fn eight(p: &[[f64; 2]]) -> Manifold {
    let p: Vec<[f64; 2]> = p.iter().map(|&[a, z]| [a / C8, z]).collect();
    revolve(&shape(&p), 8).rotate(0.0, 0.0, 22.5)
}

/// Courses of the shaft from z0 to z1, each turned a little against the one below, with eased edges, one open joint to
/// a face, and a ribbon of stone up every corner. The stars stand on the faces that `starred` (course, face) picks.
fn shaft(cfg: &Cfg, z0: f64, z1: f64, rng: &mut Rng, starred: impl Fn(usize, usize) -> bool) -> Manifold {
    let n = ((z1 - z0) / COURSE).round() as usize;
    let (g, e) = (cfg.pick(0.17, 0.27), 0.35);
    let (mut out, mut joints, mut stars) = (Vec::new(), Vec::new(), Vec::new());
    for k in 0..n {
        let (lo, hi) = (z0 + COURSE * k as f64, z0 + COURSE * (k + 1) as f64);
        let zm = (lo + hi) / 2.0;
        let (a, t) = (apothem(zm), twist(zm));
        let foot = if k == 0 { lo } else { lo - 0.1 };
        out.push(turn(&eight(&[[0.0, foot], [a - e, foot], [a - e, lo], [a, lo + e], [a, hi - e], [a - e, hi], [0.0, hi]]), t));
        for f in 0..8 {
            let face = 45.0 * f as f64 + t;
            let u = if k % 2 == 0 { -1.0 } else { 1.0 } * rng.uniform(0.6, a * T8 - 2.0);
            if starred(k, f) {
                let s = upright(&star(cfg, 1.55, 8, 0.4), -a - cfg.pick(0.4, 0.5), -a + 0.6);
                stars.push(turn(&s.translate(0.0, 0.0, zm), face));
            } else {
                joints.push(turn(&cuboid([u - g, u + g], [-a - 1.0, -a + 0.45], [lo - 0.1, hi]), face));
            }
        }
    }
    let r = cfg.pick(0.7, 0.8);
    let band = cuboid([-40.0, 40.0], [-40.0, 40.0], [z0, z1]);
    let ribs = (0..8).map(|f| {
        let p: Vec<V3> = linspace(z0 - 1.0, z1 + 1.0, 2 * n + 1).map(|z| at_angle(apothem(z) / C8 - 0.2, 45.0 * f as f64 + 22.5 + twist(z), z)).collect();
        // straight pieces between the points
        union(p.windows(2).map(|w| Manifold::batch_hull(&[ball(cfg, w[0], r, 12), ball(cfg, w[1], r, 12)])).collect())
    });
    let ribs = &union(ribs.collect()) ^ &band;
    let m = diff(&union(out), &joints);
    union([vec![m, ribs], stars].concat())
}

/// Window on the face `f` of the twisted shaft with its sill at z: a flat pad evens out the turn of the face behind it.
/// Returns (pad, tracery and surround, cutter).
fn shaft_window(cfg: &Cfg, f: usize, z: f64, w: f64, h: f64) -> [Manifold; 3] {
    let zm = z + h / 2.0;
    let put = |m: &Manifold| turn(&m.translate(0.0, -apothem(zm), 0.0), 45.0 * f as f64 + twist(zm));
    let (solid, cut) = window(cfg, 0.0, z, w, h, 2.4, true, true, false);
    [put(&pointed_shape(cfg, 0.0, z - 0.4, w, h + 0.4, -0.4, 2.2, 2.2, None)), put(&solid), put(&cut)]
}

/// Part of a ring round the tower from the angle a0 to a1.
fn wedge(r0: f64, r1: f64, a0: f64, a1: f64, z0: f64, z1: f64) -> Manifold {
    let n = ((a1 - a0) / 3.0).ceil() as usize + 1;
    let arc = |r: f64| linspace(a0, a1, n).map(move |a| { let (x, y) = polar(0.0, 0.0, r, a); [x, y] }).collect::<Vec<_>>();
    let mut p = arc(r1);
    p.extend(arc(r0).into_iter().rev());
    extrude(&shape(&p), z0, z1)
}

/// Landing before the door and the curved stair down from it to the right, solid to the ground. Its outer wall has ashlar
/// joints and pointed panels; a ribbon of mist on stone posts is the handrail.
fn stair(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let rise = (FZ - PH) / (STEPS + 1) as f64;
    let mut out = vec![wedge(RI, RO, -A_LEFT, A_LAND, 1.0, FZ - 0.9), wedge(RI, RO + 0.6, -A_LEFT - 1.0, A_LAND + 1.0, FZ - 1.0, FZ)];
    let mut walk = Vec::new();
    for k in 0..STEPS {
        let (a, z) = (A_LAND + A_STEP * k as f64, FZ - rise * (k + 1) as f64);
        out.push(wedge(RI, RO, a - 0.5, a + A_STEP, 1.0, z - 0.8));
        // tread with a nosing in front and at the side
        out.push(wedge(RI, RO + 0.5, a - 0.5, a + A_STEP + 1.2, z - cfg.pick(0.9, 1.2), z));
        walk.push((a + A_STEP / 2.0, z));
    }
    let m = union(out);
    // open joints: level ones all the way round, upright ones course by course
    let (g, deep) = (cfg.pick(0.17, 0.27), RO - 0.45);
    let end = A_LAND + A_STEP * STEPS as f64;
    let mut cuts = Vec::new();
    let mut z = PH + 2.6;
    let mut row = 0;
    while z < FZ - 1.4 {
        // up to the step whose tread is still well above the joint
        let last = (0..STEPS).filter(|&k| FZ - rise * (k + 1) as f64 > z + 1.6).max();
        let to = last.map_or(A_LAND, |k| A_LAND + A_STEP * (k + 1) as f64).min(end) - 0.6;
        cuts.push(wedge(deep, RO + 0.2, -A_LEFT + 0.6, to, z - g, z + g));
        let mut a = -A_LEFT + if row % 2 == 0 { 9.0 } else { 14.0 };
        while a < to - 3.0 {
            cuts.push(turn(&cuboid([-g, g], [-RO - 0.2, -deep], [z - 2.6, z]), a));
            a += rng.uniform(13.0, 19.0);
        }
        z += 2.9;
        row += 1;
    }
    let mut trim = Vec::new();
    for (k, a, h) in [(0, -27.0, 8.0), (1, -2.0, 8.0), (2, 50.0, 5.6)] {
        let put = |m: &Manifold| turn(&m.translate(0.0, -RO + 0.25, 0.0), a);
        let w = 4.6;
        cuts.push(put(&pointed_shape(cfg, 0.0, PH + 0.8, w, h, -4.0, 0.9, 0.0, None)));
        trim.push(put(&(&pointed_shape(cfg, 0.0, PH + 0.3, w, h + 0.5, -0.5, 0.95, 1.1, None) - &pointed_shape(cfg, 0.0, PH - 4.0, w, h + 4.8, -2.0, 2.0, 0.0, None))));
        trim.push(put(&mark(cfg, k, 1.25, 0.1, 1.4).translate(0.0, 0.0, PH + 0.8 + h * 0.46)));
    }
    let mut out = vec![diff(&m, &cuts)];
    out.extend(trim);
    // posts on the landing and on every other step, and the ribbon that joins their heads
    let (rp, r) = (cfg.pick(0.75, 0.9), RO - 1.1);
    let hand = 8.4;
    let mut line = vec![at_angle(r, A_LAND - 4.0, FZ + hand)];
    out.push(cyl(FZ - 0.6, hand + 0.6, rp, rp, 16).translate(line[0][0], line[0][1], 0.0));
    for (i, &(a, z)) in walk.iter().enumerate() {
        let p = at_angle(r, a, z + hand);
        if i % 2 == 1 {
            out.push(cyl(z - 0.6, hand + 0.6, rp, rp, 16).translate(p[0], p[1], 0.0));
        }
        line.push(p);
    }
    // the last step has a post with a star
    let p = line[line.len() - 1];
    out.push(cyl(PH, p[2] - PH + 0.6, 1.2, 1.0, 16).translate(p[0], p[1], 0.0));
    out.push(turn(&star_finial(cfg, 0.0, 0.0, 0.0, 1.9, 0.8), end - A_STEP / 2.0).translate(p[0], p[1], p[2] + 0.4));
    out.push(wisp(cfg, &line, 0.85, 0.95, 14));
    // the free side of the landing has a parapet of crystals
    for (a, h) in [(-37.0, 7.4), (-32.0, 5.0), (-27.5, 3.6)] {
        let c = at_angle(RO - 0.9, a, FZ - 0.2);
        out.push(crystal(cfg, c, 1.1, h, 3.0, a, 12.0));
    }
    union(out)
}

/// Gabled door case before the front of the shaft. Returns (masonry, door frame, cutter).
fn portal(cfg: &Cfg) -> (Manifold, Manifold, Manifold) {
    let gable = [[-10.0, FZ - 2.0], [10.0, FZ - 2.0], [10.0, FZ + 23.5], [0.0, FZ + 38.6], [-10.0, FZ + 23.5]];
    let (solid, cut) = doorway(cfg, 0.0, FZ, 13.0, 30.2, 3.8, true);
    let mut m = vec![upright(&shape(&gable), -YP, -7.4)];
    for s in [-1.0, 1.0] {
        let r = cfg.pick(0.75, 0.85);
        m.push(rod(v(s * 9.9, -YP, FZ + 23.5), v(0.0, -YP, FZ + 38.4), r, 14));
        m.push(ball(cfg, v(s * 9.9, -YP, FZ + 23.5), 1.5, 18));
    }
    (union(m), solid.translate(0.0, -YP, 0.0), cut.translate(0.0, -YP, 0.0))
}

/// What stands in the chamber, clipped to it: door, inlaid star, table with a globe, stool, rungs up to the gallery and
/// two constellations on the wall.
fn chamber(cfg: &Cfg) -> Manifold {
    let mut m = vec![
        star_disc(cfg, 0.0, 1.0, FZ, 4.6, 0.35, true, 22.5),
        round_table(cfg, 5.6, 4.6, FZ, 2.7, 7.4),
        globe(cfg, 5.6, 4.6, FZ + 7.3, 1.3),
        stool(cfg, -4.6, 4.0, FZ, 4.6, 1.7),
        // the leaf stands open against the left jamb
        door_leaf(cfg, 12.4, 29.4).rotate(0.0, 0.0, 82.0).translate(-6.0, -8.6, FZ),
    ];
    let w = cfg.pick(0.5, 0.65);
    for k in 0..8 {
        let z = FZ + 5.0 + 4.0 * k as f64;
        let rung = hull(&[-2.2, 2.2].into_iter().flat_map(|x| [v(x, -8.1, z - w), v(x, -8.1, z + w), v(x, -10.4, z + w), v(x, -10.4, z - 2.6)]).collect::<Vec<_>>());
        m.push(turn(&rung, 160.0));
    }
    let pts = [[-0.9, -0.5], [-0.45, 0.35], [0.05, -0.1], [0.4, 0.75], [0.95, 0.3], [0.5, -0.8]];
    for (a, z) in [(75.0, FZ + 26.0), (250.0, FZ + 27.0)] {
        // relief on the inner side of the wall
        let c = constellation(cfg, &pts, &[[0, 1], [1, 2], [2, 3], [3, 4], [2, 5]], 3.4, -1.1, 0.4, 1.25);
        m.push(turn(&c.translate(0.0, ROOM - 0.1, z), a - 180.0));
    }
    &union(m) ^ &cyl(FZ - 1.0, ZW - FZ - 3.0, ROOM + 0.5, ROOM + 0.5, 96)
}

/// Sphere of rings on a turned foot: horizon on four arms, meridian, tilted equator and ecliptic, and a world on the axis.
fn armillary(cfg: &Cfg, z: f64) -> Manifold {
    const R: f64 = 6.0;
    let (r, s) = (cfg.pick(0.62, 0.75), cfg.seg(72));
    let zc = z + 5.4 + R;
    let up = |m: Manifold| m.translate(0.0, 0.0, zc);
    let band = |t: f64, a: f64| up(torus(R, r, 14, s).rotate(t, 0.0, a));
    let tilt = 23.5f64.to_radians();
    let axis = v(tilt.sin(), 0.0, tilt.cos());
    let c = v(0.0, 0.0, zc);
    let foot = [[0.0, -0.4], [3.6, -0.4], [3.6, 0.6], [2.6, 1.2], [1.2, 2.2], [1.0, 3.2], [1.6, 3.8], [1.6, 4.4], [1.0, 5.8], [0.0, 5.8]];
    let mut m = vec![
        lathe(cfg, &foot, 40).translate(0.0, 0.0, z),
        // the meridian holds the axis
        band(90.0, 0.0),
        up(torus(R, r, 14, s).rotate(0.0, 23.5, 0.0)),
        up(torus(R, r, 14, s).rotate(0.0, -20.0, 0.0)),
        up(torus(R + 0.8, r, 14, s)),
        rod(c - axis * (R + 1.3), c + axis * (R + 1.3), cfg.pick(0.5, 0.65), 12),
        ball(cfg, c, 1.9, 32),
        ball(cfg, c + axis * (R + 1.4), 0.95, 16),
    ];
    for a in [45.0, 135.0, 225.0, 315.0] {
        let p = [at_angle(1.0, a, z + 3.8), at_angle(4.2, a, z + 4.8), at_angle(6.6, a, z + 7.6), at_angle(R + 0.8, a, zc)];
        m.push(wisp(cfg, &p, 0.75, 0.6, 12));
    }
    // sun and moon on the ecliptic
    let e = |a: f64| { let (s, k) = a.to_radians().sin_cos(); let t = 20f64.to_radians(); c + v(k * t.cos(), s, k * t.sin()) * R };
    m.extend([ball(cfg, e(300.0), 1.25, 20), ball(cfg, e(70.0), 1.0, 20)]);
    union(m)
}

/// Upper shaft with the observation floor on a stepped corbel. It sits in the wall head of the chamber.
fn gallery(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let windows = [shaft_window(cfg, 0, 61.0, 4.0, 14.0), shaft_window(cfg, 3, 64.0, 4.0, 14.0), shaft_window(cfg, 5, 61.0, 4.0, 14.0)];
    let near = |k: usize, f: usize| k == 0 && f % 2 == 0 || k == 6 && f % 2 == 1;
    let mut solid = vec![shaft(cfg, ZW, ZC - 2.0, rng, near), turn(&eight(&[[0.0, ZC - 2.1], [A1, ZC - 2.1], [A1, ZC + 0.1], [0.0, ZC + 0.1]]), 0.0)];
    solid.extend(windows.iter().map(|w| w[0].clone()));
    // corbel in three moldings, 45 degrees below; rim and floor
    solid.push(eight(&[
        [0.0, ZC - 2.0],
        [A1, ZC - 2.0],
        [A1 + 1.0, ZC - 1.0],
        [A1 + 1.0, ZC],
        [A1 + 3.6, ZC + 2.6],
        [A1 + 3.6, ZC + 3.4],
        [AG - 0.6, ZC + 6.2],
        [AG, ZC + 6.8],
        [AG, ZG],
        [0.0, ZG],
    ]));
    // lip and seat, as under the roofs of the set
    let r = ROOM - CLEAR;
    solid.push(lathe(cfg, &[[0.0, ZW - 3.0], [r, ZW - 3.0], [r, ZW - SEAT], [r + SEAT, ZW + 0.02], [0.0, ZW + 0.02]], 96));
    let hollow = lathe(cfg, &[[0.0, ZW - 4.0], [r - 1.8, ZW - 4.0], [r - 1.8, ZW], [0.6, ZW + 7.1], [0.0, ZW + 7.1]], 64);
    let mut cuts: Vec<Manifold> = windows.iter().map(|w| w[2].clone()).collect();
    cuts.push(hollow);
    // paving: a joint to every corner and one ring, outside the inlaid star
    let g = cfg.pick(0.17, 0.27);
    cuts.extend((0..16).map(|i| turn(&cuboid([-g, g], [-11.6, -5.2], [ZG - 0.4, ZG + 1.0]), 22.5 * i as f64)));
    cuts.push(&cyl(ZG - 0.4, 2.0, 8.4 + g, 8.4 + g, cfg.seg(72)) - &cyl(ZG - 1.0, 4.0, 8.4 - g, 8.4 - g, cfg.seg(72)));
    let mut out = vec![diff(&union(solid), &cuts)];
    out.extend(windows.iter().map(|w| w[1].clone()));
    // marks on the rim, and the kerb that keeps the crown in its place
    for i in 0..8 {
        out.push(turn(&upright(&star(cfg, cfg.pick(0.95, 1.05), 4, 0.5), -AG - cfg.pick(0.4, 0.5), -AG + 0.5).translate(0.0, 0.0, ZG - 1.15), 45.0 * i as f64));
        // a drop of crystal under every corner of the corbel
        let (x, y) = polar(0.0, 0.0, (A1 + 3.0) / C8, 45.0 * i as f64 + 22.5);
        out.push(cyl(ZC - 1.2, 4.6, 0.5, 1.25, 6).translate(x, y, 0.0));
    }
    let k = AG - 2.4 - CLEAR;
    out.push(&oct(0.0, 0.0, k, ZG - 0.5, ZG + 0.9, None) - &oct(0.0, 0.0, k - 1.5, ZG - 1.0, ZG + 2.0, None));
    out.push(extrude(&star(cfg, 7.6, 8, 0.45), ZG - 0.5, ZG + 0.35));
    out.push(armillary(cfg, ZG));
    union(out)
}

/// Open crown: a ring of stone, seven crystals that lean together under a great star, lesser ones on the corners, and
/// tracery between them. The rib behind on the right has broken into drifting shards.
fn crown(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    const LEAN: f64 = 20.0;
    const BROKEN: usize = 3;
    let z1 = ZG + 3.0;
    let ring = &eight(&[[0.0, ZG], [AG, ZG], [AG, z1 - 0.5], [AG - 0.5, z1], [0.0, z1]]) - &oct(0.0, 0.0, AG - 2.4, ZG - 1.0, z1 + 1.0, None);
    let mut out = vec![ring];
    let (s, c) = LEAN.to_radians().sin_cos();
    // point of a rib at the length t
    let rib = |i: usize, t: f64| at_angle(14.7 - t * s, 45.0 * i as f64, z1 + t * c);
    let len = 37.0;
    let r = cfg.pick(1.6, 1.75);
    for i in 0..8 {
        let a = 45.0 * i as f64;
        let face = upright(&star(cfg, 1.05, 4, 0.5), -AG - cfg.pick(0.4, 0.5), -AG + 0.5).translate(0.0, 0.0, ZG + 1.4);
        out.push(turn(&face, a));
        let h = if i % 2 == 0 { 9.6 } else { 7.4 };
        out.push(crystal(cfg, at_angle(15.6, a + 22.5, z1), 1.2, h, 10.0, a + 22.5, 0.0));
        out.push(crystal(cfg, at_angle(14.9, a + 13.5, z1), 0.85, h * 0.55, 6.0, a + 13.5, 0.0));
        if i == BROKEN {
            out.push(crystal(cfg, rib(i, 0.0), r, 9.0, -LEAN, a, 0.0));
            let path = [rib(i, 5.5), rib(i, 13.0) + v(1.4, 1.4, 0.0), rib(i, 21.0) + v(1.8, 1.6, 0.0), rib(i, 29.0) + v(0.6, 0.6, 0.0), rib(i, 34.0)];
            let ribbon = Drift { n: 4, size: [cfg.pick(3.0, 3.4), cfg.pick(2.0, 2.7)], r: cfg.pick(0.9, 1.05), end: 0.0, ang: 0.0 };
            out.push(drift(cfg, &path, rng, ribbon));
        } else {
            out.push(crystal(cfg, rib(i, 0.0), r, len, -LEAN, a, 0.0));
        }
    }
    // pointed arches between neighbors, each with a star at its apex
    let w = cfg.pick(0.62, 0.78);
    for i in (0..8).filter(|&i| i != BROKEN && (i + 1) % 8 != BROKEN) {
        let (p, q) = (rib(i, 11.0), rib((i + 1) % 8, 11.0));
        let a = 45.0 * i as f64 + 22.5;
        let top = at_angle(14.7 * C8 - 17.0 * s, a, z1 + 17.6 * c);
        let bow = |e: V3| (e + top) / 2.0 + v(0.0, 0.0, 0.9);
        out.push(wisp(cfg, &[p, bow(p), top, bow(q), q], w, w, 12));
        let mark = upright(&star(cfg, cfg.pick(1.7, 1.9), 4, 0.45), -0.55, 0.55);
        out.push(turn(&mark, a).translate(top[0], top[1], top[2] + 0.3));
    }
    // hub that the ribs run into, and the great star
    let zh = z1 + 26.0;
    out.push(eight(&[[0.0, zh], [4.3, zh + 4.3], [4.3, zh + 5.4], [2.2, zh + 10.0], [1.5, zh + 11.4], [0.0, zh + 11.4]]));
    out.push(star_finial(cfg, 0.0, 0.0, zh + 11.2, 4.2, 1.6));
    union(out)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const SEED: u64 = 1500;
    let mut rng = Rng::new(SEED);
    // ground: a column of mist that flares up to the tower, billows round it, a way in from the back on the right
    let mut ops = vec![mist_column(0.0, CY, PH - 0.5, FZ - 1.6, 8.0, SEED, 1.0, 1.0, 0.36, 8.0, 9.0, 1.5, [-12.0, 12.0, CY - 12.0, CY + 12.0])];
    for (x, y, r, h) in [(-19.0, -12.0, 5.4, 5.6), (-20.6, 3.0, 4.6, 4.4), (-17.6, 17.6, 5.4, 6.0), (20.6, -20.4, 4.2, 3.4), (-9.0, -22.2, 4.0, 3.0), (-6.0, 21.8, 3.8, 3.4)] {
        ops.extend(bank(x, y, r, h, &mut rng, 6));
    }
    let foot = A_LAND + A_STEP * STEPS as f64 + 14.0;
    let (fx, fy) = polar(0.0, CY, 16.4, foot);
    let flat = [Area::Disc([fx, fy, 5.0])];
    let eddies = [[-14.6, -20.6, 4.4, 1.0], [18.0, -17.6, 4.6, -1.0], [-21.0, 11.0, 3.8, -1.0], [20.6, 20.6, 4.2, 1.0]];
    let plate = mist_plate(cfg, 2, 2, SEED, &flat, &eddies, ops, 0.3)?;

    // chamber
    let floor = eight(&[[0.0, FZ - 4.6], [A0 - 3.4, FZ - 4.6], [A0 + 0.4, FZ - 0.8], [A0 + 0.4, FZ], [0.0, FZ]]);
    let walls = shaft(cfg, FZ, ZW, &mut rng, |k, f| k == 9 && f % 2 == 0);
    let windows = [shaft_window(cfg, 2, FZ + 12.0, 4.6, 17.0), shaft_window(cfg, 4, FZ + 12.0, 4.6, 17.0), shaft_window(cfg, 6, FZ + 9.0, 4.6, 17.0)];
    let (case, frame, door) = portal(cfg);
    let mut solid = vec![walls, case];
    solid.extend(windows.iter().map(|w| w[0].clone()));
    let mut cuts = vec![cyl(FZ, 60.0, ROOM, ROOM, 96), cyl(ZW - SEAT, SEAT + 0.5, ROOM, ROOM + SEAT + 0.5, 96), door];
    cuts.extend(windows.iter().map(|w| w[2].clone()));
    // joints on the inner face, a ring to every second course
    let g = cfg.pick(0.16, 0.25);
    cuts.extend((1..5).map(|k| cyl(FZ + 8.0 * k as f64 - g, 2.0 * g, ROOM + 0.35, ROOM + 0.35, 96)));
    // two blocks have come out of the outer face behind on the left
    for (a, z) in [(228.0, FZ + 16.0), (236.0, FZ + 20.0)] {
        cuts.push(turn(&cuboid([-2.2, 2.2], [-20.0, -A0 + 0.9], [z + 0.2, z + COURSE - 0.2]), a));
    }
    let mut house = vec![diff(&union(solid), &cuts), floor, frame, chamber(cfg), stair(cfg, &mut rng)];
    house.extend(windows.iter().map(|w| w[1].clone()));
    // a ribbon of mist carries lost blocks away on that side
    let path = [at_angle(11.6, 226.0, FZ + 14.0), at_angle(15.0, 224.0, FZ + 19.0), at_angle(17.6, 230.0, FZ + 26.0), at_angle(17.0, 242.0, FZ + 33.0)];
    let ribbon = Drift { n: 4, size: [cfg.pick(3.8, 4.0), cfg.pick(2.2, 2.8)], r: cfg.pick(0.95, 1.1), end: 5.0, ang: 250.0 };
    house.push(drift(cfg, &path, &mut rng, ribbon));
    let mut parts = vec![plate, union(house).translate(0.0, CY, 0.0)];
    parts.push(star_disc(cfg, fx, fy, PH + 0.3, 3.6, 0.35, true, foot));
    parts.extend([
        curl(cfg, v(-20.6, -13.0, PH + 1.6), 8.6, 100.0, 1.1),
        curl(cfg, v(-20.4, 17.0, PH + 1.6), 9.6, 60.0, 1.15),
        curl(cfg, v(-13.4, -16.4, PH + 0.8), 6.4, 200.0, 0.95),
        curl(cfg, v(21.0, -20.0, PH + 0.8), 6.6, 90.0, 1.0),
    ]);
    let limit = cuboid([-LIM2, LIM2], [-LIM2, LIM2], [0.0, 200.0]);
    let up = |m: Manifold| &m.translate(0.0, CY, 0.0) ^ &limit;
    filled(vec![("tower", &union(parts) ^ &limit), ("gallery", up(gallery(cfg, &mut rng))), ("crown", up(crown(cfg, &mut rng)))])
}
