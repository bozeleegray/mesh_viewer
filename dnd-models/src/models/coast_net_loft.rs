//! Net loft, 2x1. A tall, narrow tarred clapboard store on a shingle plot. In the end wall towards the yard: a
//! ground-floor doorway and, above it, a loft hatch with both doors open and a bracketed hoist arm over it. The last net
//! was hoisted up with the catch still in it, and the catch is leaving: fish tails stick out of the sling on the hook, an
//! octopus makes off across the front wall with a crab, one arm still round the corner at the ring of the hatch door and
//! another feeling its way in at the window. More crabs cross the yard towards the sea; the gull on the ridge has seen
//! them. On the walls: a net with floats and a boathook, two oars, glass floats, a coil of rope, a patch of new boards.
//! Inside, nets hang from two cross poles below the roof over a mender's bench, a cask and a coil of rope. In the yard: a
//! net drying between two posts, torn at one place, a tar barrel with its brush and a heap of net. Two pieces: loft and a
//! removable 50-degree tarred-shingle gable roof.
use crate::geom::{M3, V3, v};
use crate::kits::coast::{SH, at_dir, egg, glass_float, gull, shingle_plate, wall_net};
use crate::kits::swamp::{barrel, coil, net};
use crate::kits::undead::spline;
use crate::kits::village::{
    Axis, FLOOR, G, Opening, T, arange, at, bx, chain, cone, cyl, cyl_x, cyl_y, diff, hull, on_face, place, prism_on, ring,
    rod, sphere, union,
};
use crate::kits::village_walls::{floorboards, gable_roof, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Fish tail along +Z, its fork in the XZ plane, 4 mm long.
fn tail(cfg: &Cfg) -> Manifold {
    let ft = cfg.pick(0.45, 0.6);
    let e = |x: f64, z: f64, a: f64, c: f64| egg(cfg, v(x, 0.0, z), v(a, ft, c));
    union(&[
        hull(&[e(0.0, 0.0, 1.0, 0.8), e(0.0, 2.3, ft, ft)]),
        hull(&[e(0.0, 2.3, ft, ft), e(-0.85, 3.5, ft, ft), e(0.85, 3.5, ft, ft)]),
    ])
}

/// Net sling full of fish, its neck up; the middle of the bag is at the origin, the top of the neck at z = 5.3.
fn sling(cfg: &Cfg) -> Manifold {
    let (cord, pitch, n) = cfg.choose((0.5, 1.7, 3), (0.9, 2.6, 2));
    // two sets of slanting slabs, which cross on every side of the bag
    let mut cords = Vec::new();
    for turn in [45.0, 225.0] {
        for k in -n..=n {
            let z = k as f64 * pitch;
            cords.push(bx(-7.0, 7.0, -7.0, 7.0, z - cord / 2.0, z + cord / 2.0).rotate(0.0, 54.7, turn));
        }
    }
    let o = V3::splat(0.0);
    let mut parts = vec![
        egg(cfg, o, v(2.85, 2.85, 3.65)),
        &egg(cfg, o, v(3.2, 3.2, 4.0)) ^ &union(&cords),
        cone(0.0, 0.0, 2.6, 2.1, 0.7, 2.7, cfg.seg(24)),
        cyl(0.0, 0.0, 4.2, 1.35, cfg.fdm_min(0.7, 1.0), cfg.seg(24)),
    ];
    // tails through the mesh, away from the wall behind the sling (+X)
    for (tilt, turn, z) in [(50.0, 110.0, 0.8), (62.0, 178.0, 0.2), (48.0, 238.0, 1.0), (105.0, 215.0, -1.2)] {
        parts.push(tail(cfg).translate(0.0, 0.0, 1.5).rotate(0.0, tilt, turn).translate(0.0, 0.0, z));
    }
    union(&parts)
}

/// Shore crab on the ground at the origin, facing -Y, 5.5 mm across the legs; `up` raises its right claw.
fn crab(cfg: &Cfg, up: f64) -> Manifold {
    let leg = cfg.pick(0.32, 0.5);
    let mut parts = vec![
        egg(cfg, v(0.0, 0.0, 0.75), v(1.5, 1.1, 0.7)),
        // foot of the shell: no gap below it
        egg(cfg, v(0.0, 0.0, 0.25), v(1.1, 0.8, 0.45)),
    ];
    let rows: &[f64] = cfg.choose(&[-0.25, 0.4, 1.0], &[-0.1, 1.0]);
    for s in [-1.0, 1.0] {
        for y in rows.iter().copied() {
            let p = [v(s * 1.0, y * 0.5, 0.6), v(s * 2.0, y * 1.0, 1.05), v(s * 2.6, y * 1.5, 0.15)];
            parts.push(chain(&p, &[leg], cfg.seg(12)));
        }
        let lift = if s < 0.0 { up } else { 0.0 };
        let elbow = v(s * 1.75, -1.2, 0.7 + 0.5 * lift);
        let hand = v(s * 1.35, -2.0, 0.6 + lift);
        parts.push(chain(&[v(s * 0.9, -0.6, 0.7), elbow, hand], &[leg], cfg.seg(12)));
        let claw = egg(cfg, hand, v(cfg.pick(0.55, 0.65), 0.85, 0.55));
        // the gap between the fingers
        let gap = bx(hand[0] - 0.13, hand[0] + 0.13, hand[1] - 1.0, hand[1] - 0.25, hand[2] - 1.0, hand[2] + 1.0);
        parts.push(if cfg.fdm { claw } else { &claw - &gap });
        if !cfg.fdm {
            parts.push(egg(cfg, v(s * 0.45, -0.85, 1.25), V3::splat(0.27)));
        }
    }
    union(&parts)
}

/// Arm of the octopus along a wall (face-local, wall at y = 0): a tapering tube through `pts` that sinks into the
/// clapboards by a fixed part of its radius. Suckers show along its side `s` where it is thin.
fn arm(cfg: &Cfg, pts: &[V3], r0: f64, s: f64) -> Manifold {
    let path = spline(pts, 7);
    let n = path.len();
    let r1 = cfg.pick(0.42, 0.55);
    let r = |i: usize| r0 + (r1 - r0) * (i as f64 / (n - 1) as f64).powf(0.8);
    let c = |i: usize| path[i] - v(0.0, 0.1 + 0.75 * r(i), 0.0);
    let line = (0..n).map(c).collect::<Vec<_>>();
    let mut parts = vec![chain(&line, &(0..n).map(r).collect::<Vec<_>>(), cfg.seg(16))];
    if !cfg.fdm {
        for i in (3..n - 1).step_by(2).filter(|&i| r(i) < 0.85) {
            let side = (line[i + 1] - line[i - 1]).cross(v(0.0, -1.0, 0.0)).unit() * s;
            parts.push(at_dir(cfg, line[i], side * 0.8 - v(0.0, 0.6, 0.0), r(i), 0.24));
        }
    }
    union(&parts)
}

/// The octopus on the front wall (face-local), making off to +u with a crab. It stays within 3 mm of the wall: there the
/// plot ends.
fn octopus(cfg: &Cfg) -> Manifold {
    let p = |u: f64, y: f64, z: f64| v(u, y, z);
    // over the corner board, along the end wall and round the ring of the hatch door
    let corner = [
        p(-0.8, -0.2, 34.8),
        p(-5.0, 0.0, 35.4),
        p(-9.0, 0.0, 38.0),
        p(-11.4, -0.5, 39.3),
        p(-12.95, -0.3, 39.9),
        p(-13.3, 1.6, 40.0),
        p(-13.55, 3.1, 40.3),
        p(-13.5, 3.9, 41.4),
    ];
    // over the lintel into the window: the tip lies on the crossbar
    let window = [
        p(0.4, -0.2, 34.0),
        p(0.9, 0.0, 30.5),
        p(2.2, 0.0, 27.4),
        p(2.2, -0.3, 24.8),
        p(1.9, 0.2, 22.6),
        p(1.6, 1.3, 20.55),
    ];
    let mut parts = vec![arm(cfg, &corner, 1.1, -1.0), arm(cfg, &window, 1.05, 1.0)];
    let flat: [(&[[f64; 2]], f64); 6] = [
        (&[[-0.6, 34.4], [-4.2, 33.4], [-8.0, 33.8], [-10.4, 32.0], [-9.6, 30.0], [-8.4, 30.6]], 1.0),
        (&[[-0.6, 34.0], [-3.2, 31.4], [-6.0, 30.2], [-7.4, 27.8], [-6.2, 26.4]], 1.0),
        (&[[0.0, 34.0], [-1.8, 30.4], [-3.2, 27.6], [-5.0, 25.0], [-7.2, 24.2], [-8.0, 22.6]], 1.05),
        (&[[1.0, 34.2], [3.8, 31.6], [6.4, 29.6], [9.2, 29.8], [10.2, 28.0], [8.8, 27.0]], 1.05),
        (&[[1.2, 34.8], [4.4, 34.6], [7.4, 35.4], [10.0, 35.8], [10.5, 33.8], [9.2, 33.0]], 1.05),
        // this one holds the crab against the wall
        (&[[1.0, 35.4], [3.2, 37.2], [4.6, 39.2], [5.0, 41.4]], 1.0),
    ];
    for (k, (pts, r)) in flat.iter().enumerate() {
        let pts = pts.iter().map(|&[u, z]| p(u, 0.0, z)).collect::<Vec<_>>();
        parts.push(arm(cfg, &pts, *r, if k < 3 { -1.0 } else { 1.0 }));
    }
    // its back is towards the viewer, its claws up
    let grab = M3([v(-1.0, 0.0, 0.0), v(0.0, 0.0, -1.0), v(0.0, -1.0, 0.0)]);
    parts.push(place(&crab(cfg, 0.0), grab, v(6.9, -0.25, 40.6)));
    parts.push(chain(
        &[p(5.0, -0.7, 41.0), p(5.4, -1.6, 41.7), p(6.5, -1.95, 41.2), p(7.6, -1.75, 40.6)],
        &[cfg.pick(0.5, 0.6)],
        cfg.seg(16),
    ));
    // the web between the arms, the head and the mantle, which hangs back to where it came from
    parts.push(egg(cfg, p(0.2, -0.3, 34.2), v(2.9, 1.1, 2.3)));
    parts.push(hull(&[egg(cfg, p(0.0, -1.0, 35.6), v(1.7, 1.5, 1.6)), egg(cfg, p(-0.7, -1.0, 37.0), v(1.4, 1.4, 1.2))]));
    parts.push(hull(&[egg(cfg, p(-0.8, -1.0, 37.4), v(1.4, 1.4, 1.2)), egg(cfg, p(-2.4, -1.1, 40.2), v(2.3, 1.7, 2.3))]));
    for s in [-1.0, 1.0] {
        // eyes across the body axis, with the level slit of an octopus
        let c = p(-0.4 + s * 1.4, -1.7, 36.3 + s * 0.7);
        let eye = egg(cfg, c, V3::splat(cfg.pick(0.75, 0.85)));
        let slit = bx(c[0] - 0.4, c[0] + 0.4, -4.0, c[1] - 0.55, c[2] - 0.13, c[2] + 0.13);
        parts.push(if cfg.fdm { eye } else { &eye - &slit });
    }
    if !cfg.fdm {
        // warts on the mantle
        for (du, dz) in [(-1.1, 0.7), (0.1, 1.1), (0.9, 0.1), (-0.3, -0.3), (-1.2, -0.8), (0.5, -1.3)] {
            parts.push(at_dir(cfg, p(-2.4 + du, -1.1, 40.2 + dz), v(du * 0.3, -1.0, dz * 0.3), 1.25, 0.3));
        }
    }
    &union(&parts) ^ &bx(-20.0, 20.0, -2.95, 20.0, 0.0, 60.0)
}

/// Rope coil (two turns side by side, tied at the top) on a peg, face-local, its middle at (u, z).
fn hung_coil(cfg: &Cfg, u: f64, z: f64, r: f64) -> Manifold {
    let rr = cfg.pick(0.5, 0.6);
    let mut parts = [(-0.7, 0.0), (-1.4, -0.2)].map(|(y, dr)| ring(r + dr, rr, Axis::Y).translate(u, y, z)).to_vec();
    parts.push(cyl_y(u, z + r - rr - 0.3, cfg.pick(0.5, 0.6), -2.3, 0.3, cfg.seg(16)));
    parts.push(bx(u - 0.6, u + 0.6, -2.05, 0.1, z + r - 1.5, z + r - 0.2));
    union(&parts)
}

/// Lower part of the front wall (face-local): a coil of rope, and three new boards nailed over a hole.
fn front_gear(cfg: &Cfg) -> Manifold {
    let mut parts = vec![hung_coil(cfg, -7.6, 16.2, 2.3)];
    let y = cfg.pick(-1.0, -1.3);
    for (z, u0, u1, lean) in [(5.0, -10.0, -3.2, 2.0), (7.5, -9.2, -2.6, -3.0), (10.0, -9.8, -3.6, 1.0)] {
        let mut b = vec![bx(u0, u1, y, 0.1, -1.05, 1.05)];
        if !cfg.fdm {
            b.extend([u0 + 0.8, u1 - 0.8].map(|u| cyl_y(u, 0.0, 0.35, y - 0.25, 0.0, cfg.seg(12))));
        }
        parts.push(union(&b).rotate(0.0, lean, 0.0).translate(0.0, 0.0, z));
    }
    union(&parts)
}

/// Back wall (face-local): a net with floats on its pegs and a boathook above it.
fn back_gear(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (z, y) = (40.0, -1.1);
    let r = cfg.pick(0.55, 0.65);
    let mut parts = vec![wall_net(cfg, -8.4, 8.4, 11.0, 33.0, rng, true), cyl_x(y, z, r, -9.8, 7.6, cfg.seg(16))];
    parts.extend([-6.0, 5.0].map(|u| cyl_y(u, z - r - 0.2, cfg.pick(0.5, 0.6), -2.2, 0.3, cfg.seg(16))));
    // iron: a spike, and a hook that turns down and back
    let tip = cfg.pick(0.4, 0.55);
    parts.push(chain(&[v(7.2, y, z), v(10.4, y, z)], &[r + 0.15, tip], cfg.seg(16)));
    parts.push(chain(&[v(8.2, y, z), v(9.4, y, z - 1.0), v(8.9, y, z - 2.1), v(7.7, y, z - 2.3)], &[r, tip], cfg.seg(16)));
    &union(&parts) ^ &bx(-12.0, 12.0, -2.95, 1.0, 0.0, 60.0)
}

/// End wall away from the yard (face-local): two oars standing on the plate, and glass floats hung under the window.
fn end_gear(cfg: &Cfg) -> Manifold {
    let r = cfg.pick(0.55, 0.65);
    let tb = cfg.pick(0.45, 0.6);
    let mut parts = Vec::new();
    for (u, top) in [(-7.0, 27.0), (-4.4, 25.6)] {
        parts.push(rod(v(u, -0.8, FLOOR - 0.2), v(u, -0.8, top), r, cfg.seg(16)));
        // blade up
        let e = |du: f64, z: f64| egg(cfg, v(u + du, -0.8, z), v(0.5, tb, 0.6));
        parts.push(hull(&[e(0.0, top - 8.0), e(-0.6, top - 6.0), e(0.6, top - 6.0), e(-0.7, top), e(0.7, top)]));
    }
    // a lath holds them
    parts.push(bx(-8.6, -2.8, -1.7, -0.2, 12.0, 12.0 + cfg.pick(0.9, 1.1)));
    let peg = v(4.4, -0.7, 24.6);
    parts.push(cyl_y(peg[0], peg[2], cfg.pick(0.5, 0.6), -1.7, 0.3, cfg.seg(16)));
    for (du, z, rb) in [(-1.3, 20.4, 1.5), (1.4, 19.6, 1.6), (0.1, 17.4, 1.5)] {
        let c = v(peg[0] + du, -0.3, z);
        parts.push(rod(peg, c, cfg.r_haft(0.45), cfg.seg(12)));
        parts.push(egg(cfg, c, v(rb, 1.3, rb)));
        let band = cfg.pick(0.25, 0.5);
        parts.push(cyl_y(c[0], z, rb + 0.25, c[1] - band, c[1] + band, cfg.seg(32)));
        parts.push(&egg(cfg, c, v(rb + 0.2, 1.5, rb + 0.2)) ^ &bx(-20.0, 20.0, -5.0, 0.2, z - band, z + band));
    }
    union(&parts)
}

/// Net mender's bench along the wall x = x1, 6 mm long from y0: work in hand, a ball of twine and a netting needle.
fn bench(cfg: &Cfg, x1: f64, y0: f64) -> Manifold {
    let (x0, y1, z) = (x1 - 2.8, y0 + 6.0, FLOOR + 5.0);
    let th = cfg.pick(0.9, 1.1);
    let mut parts = vec![bx(x0, x1 + 0.2, y0, y1, z - th, z)];
    for y in [y0 + 0.2, y1 - 1.3] {
        parts.push(bx(x0 + 0.3, x1 + 0.1, y, y + 1.1, FLOOR - 0.1, z - th + 0.1));
    }
    // the net hangs over the front edge of the bench to the floor
    let work = net(cfg, 0.0, 3.6, 0.0, FLOOR - 0.1, z + 0.3).rotate(0.0, 0.0, 90.0);
    parts.push(work.translate(x0 - 0.2, y0 + 1.6, 0.0));
    parts.push(egg(cfg, v(x0 + 1.5, y0 + 1.1, z + 0.7), V3::splat(0.95)));
    let ft = cfg.pick(0.35, 0.5);
    let e = |y: f64, a: f64| egg(cfg, v(x0 + 1.6, y, z + 0.15), v(a, 0.4, ft));
    parts.push(hull(&[e(y0 + 2.9, 0.4), e(y0 + 3.4, 0.6), e(y0 + 5.0, 0.6)]));
    union(&parts)
}

/// Open tar barrel at the origin: staves, hoops, runs of tar down its side and the long-handled brush standing in it.
fn tar_barrel(cfg: &Cfg) -> Manifold {
    let (r, top) = (2.8, 7.4);
    let mut cask = &cyl(0.0, 0.0, -0.1, r, top + 0.1, cfg.seg(48)) - &cyl(0.0, 0.0, top - 3.4, r - cfg.pick(0.9, 1.1), 5.0, cfg.seg(48));
    if !cfg.fdm {
        let joint = bx(r - 0.2, r + 1.0, -0.15, 0.15, 0.4, top + 1.0);
        cask = diff(&cask, &(0..14).map(|k| joint.rotate(0.0, 0.0, k as f64 * 360.0 / 14.0)).collect::<Vec<_>>());
    }
    let mut parts = vec![cask];
    for zh in [1.0, 5.6] {
        parts.push(cyl(0.0, 0.0, zh, r + 0.25, cfg.fdm_min(0.8, 1.0), cfg.seg(48)));
    }
    let (thin, drop) = cfg.choose((0.4, 0.6), (0.55, 0.75));
    for (deg, len) in [(195.0, 4.6), (222.0, 2.6), (300.0, 3.6)] {
        let a = f64::to_radians(deg);
        let on = |d: f64, z: f64| v(d * a.cos(), d * a.sin(), z);
        parts.push(chain(
            &[on(r - 0.4, top), on(r + 0.05, top - 0.4), on(r + 0.05, top - len)],
            &[thin, thin, drop],
            cfg.seg(12),
        ));
    }
    // the brush is in the tar, its handle leans on the rim
    parts.push(rod(v(-1.7, -0.7, top - 3.6), v(5.1, 2.1, top + 2.9), cfg.r_haft(0.5), cfg.seg(16)));
    union(&parts)
}

/// Tarred board with two battens over a leak in the front slope of the roof; `pitch` in degrees, `ye` its half width.
fn roof_patch(cfg: &Cfg, r_top: f64, ye: f64, pitch: f64) -> Manifold {
    let (s, c) = pitch.to_radians().sin_cos();
    // along the slope, off it, along the ridge; the shingles stand 0.9 mm at most
    let slope = M3([v(0.0, c, s), v(0.0, -s, c), v(1.0, 0.0, 0.0)]);
    let mut parts = vec![bx(5.0, 11.2, -0.2, 1.25, -6.6, 0.4)];
    for x in [-5.6, -1.6] {
        parts.push(bx(4.5, 11.7, -0.2, 1.75, x, x + 1.0));
        if !cfg.fdm {
            parts.extend([5.4, 8.1, 10.8].map(|a| egg(cfg, v(a, 1.75, x + 0.5), V3::splat(0.3))));
        }
    }
    place(&union(&parts), slope, v(0.0, -ye, r_top - ye * s / c))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(253);
    let (w, d, hw) = (24.0, 19.0, 48.0);
    let cx = 11.2;
    let faces = [
        (
            "left",
            vec![
                Opening { kind: "door", u: 0.0, z0: FLOOR, w: 10.0, h: 31.0, ..Opening::default() },
                Opening { kind: "door", u: 0.0, z0: 37.0, w: 7.0, h: 8.0, leaf: "both", ..Opening::default() },
            ],
        ),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 30.0, w: 5.0, h: 7.0, shutters: false, ..Opening::default() }]),
        ("front", vec![Opening { kind: "window", u: 3.0, z0: 16.0, w: 5.0, h: 7.0, shutters: true, ..Opening::default() }]),
    ];
    let body = &walls(cfg, w, d, hw, &faces, "plank", &mut rng, 0.0, 0.0, T, FLOOR) - &floorboards(w, d, FLOOR, T, 2.8);
    let iy = d / 2.0 - T;
    let mut parts = vec![body];
    // nets hung from two cross poles under the wall top
    let rp = cfg.pick(0.8, 0.9);
    for xp in [-4.0, 4.5] {
        parts.push(cyl_y(xp, 42.0, rp, -iy - 0.6, iy + 0.6, cfg.seg(16)));
        let net_ = net(cfg, -iy + 0.4, iy - 0.4, 0.0, 22.0, 42.0).rotate(0.0, 0.0, 90.0).translate(xp + 1.2, 0.0, 0.0);
        parts.push(net_);
        parts.push(cyl_y(xp + 1.2, 41.8, rp, -iy - 0.6, iy + 0.6, cfg.seg(16)));
    }
    // a coil of rope and a cask on the floor, the mender's bench by the end wall
    parts.push(coil(cfg, 5.0, -3.0, FLOOR - 0.1, 3.2, 3));
    parts.push(barrel(cfg, -5.0, 3.5, FLOOR - 0.1, 2.6, 7.0));
    parts.push(bench(cfg, w / 2.0 - T, 0.7));
    // hoist arm over the loft hatch on the west end wall: bracket with a 45-degree underside
    let xw = -w / 2.0;
    let ta = cfg.fdm_min(1.6, 1.8);
    let bracket = prism_on(
        &[[xw + 0.5, 39.5], [xw + 0.5, hw - 0.2], [xw - 8.0, hw - 0.2], [xw - 8.0, hw - 2.0], [xw - 0.5 - 0.0, 39.5 + 0.0]],
        -ta / 2.0,
        ta / 2.0,
        M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]),
        V3::splat(0.0),
    );
    let bracket = &bracket
        ^ &hull(&[
            bx(xw - 8.0, xw + 0.5, -ta / 2.0, ta / 2.0, hw - 2.0, hw - 0.2),
            bx(xw + 0.4, xw + 0.5, -ta / 2.0, ta / 2.0, hw - 2.0 - 8.5, hw - 0.2),
        ]);
    let block = &cyl_y(xw - 6.8, hw - 3.4, 1.4, -1.0, 1.0, cfg.seg(24)) + &bx(xw - 7.5, xw - 6.1, -0.7, 0.7, hw - 3.4, hw - 1.9);
    let rope = rod(v(xw - 5.4, 0.0, hw - 3.4), v(xw - 5.4, 0.0, hw - 7.4), cfg.r_haft(0.45), cfg.seg(12));
    let hook = cone(xw - 5.4, 0.0, hw - 9.0, 0.35, cfg.pick(0.9, 1.0), 1.8, cfg.seg(12));
    parts.extend([bracket, block, rope, hook, sling(cfg).translate(xw - 5.4, 0.0, hw - 13.5)]);
    let mut wares = Rng::new(2530);
    parts.extend([
        on_face(&(&octopus(cfg) + &front_gear(cfg)), "front", w, d),
        on_face(&back_gear(cfg, &mut wares), "back", w, d),
        on_face(&end_gear(cfg), "right", w, d),
    ]);
    let loft = union(&parts).translate(cx, 0.0, 0.0);
    // yard to the west: drying net between two posts, tar barrel and a heap of net
    let mut yard = Vec::new();
    let rpo = cfg.pick(0.9, 1.0);
    for xpst in [-22.5, -6.5] {
        yard.push(cyl(xpst, 7.5, SH - 0.2, rpo, 22.0, cfg.seg(16)));
    }
    yard.push(cyl_x(7.5, 21.0, cfg.r_haft(0.5), -22.5, -6.5, cfg.seg(12)));
    // it has a tear; what is left of the cords stands out into the hole
    let tear = hull(&[egg(cfg, v(-12.6, 7.5, 16.6), v(1.4, 2.0, 1.6)), egg(cfg, v(-11.0, 7.5, 13.2), v(1.0, 2.0, 1.2))]);
    yard.push(&net(cfg, -21.5, -7.5, 7.5, 9.0, 21.0) - &tear);
    for x in arange(-20.4, -8.0, 2.9) {
        yard.push(egg(cfg, v(x, 7.4, 20.9), v(1.0, 0.95, 0.85)));
    }
    yard.push(cyl_x(7.5, 9.3, cfg.pick(0.65, 0.75), -22.5, -6.5, cfg.seg(16)));
    // tar barrel
    yard.push(at(&tar_barrel(cfg), v(-9.5, -7.5, SH)));
    let mut heap = Vec::new();
    for _ in 0..6 {
        heap.push(sphere(1.0, cfg.seg(16)).scale(rng.uniform(2.0, 3.0), rng.uniform(1.6, 2.4), rng.uniform(1.0, 1.6)).translate(
            -17.5 + rng.uniform(-2.5, 2.5),
            -6.0 + rng.uniform(-1.5, 1.5),
            SH,
        ));
    }
    let mut heap = &union(&heap) ^ &bx(-24.0, -10.0, -12.0, 0.0, SH - 0.2, 20.0);
    if !cfg.fdm {
        heap = diff(
            &heap,
            &arange(-10.0, -1.0, 1.4)
                .into_iter()
                .map(|y| bx(-25.0, -9.0, y - 0.15, y + 0.15, SH + 0.8, 20.0))
                .collect::<Vec<_>>(),
        );
    }
    yard.push(heap);
    // corks of the heap, and the crabs: one is still climbing out, three are on their way to the sea
    for [x, y] in [[-15.2, -3.9], [-19.9, -4.6], [-18.6, -8.4]] {
        yard.push(egg(cfg, v(x, y, SH + 0.6), v(1.1, 0.9, 0.85)));
    }
    yard.push(crab(cfg, 0.7).rotate(0.0, 0.0, -30.0).translate(-17.2, -6.0, SH + 0.9));
    for (x, y, turn, up) in [(-21.4, 1.2, 8.0, 0.0), (-15.6, 3.8, 172.0, 0.0), (-11.0, 2.6, -14.0, 0.8)] {
        yard.push(crab(cfg, up).rotate(0.0, 0.0, turn).translate(x, y, SH - 0.1));
    }
    yard.push(glass_float(cfg, -14.0, -1.0, SH, 1.6));
    let yard = union(&yard);
    let keep = union(&[bx(cx - w / 2.0 - 1.0, cx + w / 2.0 + 1.0, -20.0, 20.0, -1.0, 80.0), hull(&[yard.clone()])]);
    let plate = shingle_plate(cfg, 1.0 * G - 0.2, 0.5 * G - 0.2, &mut rng, &keep, Some(40));
    let (roof, info) =
        gable_roof(cfg, w, d, hw, &mut Rng::new(253 + 1), 50.0, "shingle", 2.0, 1.6, T, "plank", None, None, 3.0, None);
    let r_top = info.ridge_top;
    // the gull stands at the yard end of the ridge roll, whose top is 1.8 mm above the slab
    let watch = gull(cfg).translate(-w / 2.0 + 2.6, 0.0, r_top + 1.8);
    let roof = union(&[roof, watch, roof_patch(cfg, r_top, d / 2.0 + 2.0, 50.0)]);
    // mirrored in X so the hoist gable faces east, toward the 3/4 preview camera
    Ok(Built {
        pieces: vec![
            ("loft", union(&[plate, loft, yard]).mirror([1.0, 0.0, 0.0])),
            ("roof", roof.translate(cx, 0.0, 0.0).mirror([1.0, 0.0, 0.0])),
        ],
        info: Vec::new(),
    })
}
