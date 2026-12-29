//! Haunted Gothic Town (#141): floors that carry the next one, a slated spire, a stopped dial, a gargoyle, and the
//! furnishing of the plague doctor, the scholar and the chandler. Parts "on a wall" are modeled with the inner face of
//! the wall at y = 0 and the room toward -y; `inner` puts them on it.
use crate::geom::{M3, V3, v};
use crate::kits::capital::{FACES, relief};
use crate::kits::gothic::stair;
use crate::kits::infernal::flame;
use crate::kits::ruin_props::plan;
use crate::kits::steppe_camp::wheel;
use crate::kits::village::{T, bx, chain, cone, cyl, cyl_x, cyl_y, diff, field, hull, prism, revolve, rod, rope, section, solid, sphere, torus, union};
use crate::kits::village_props::skull;
use crate::kits::village_walls::{floorboards, lip_frame};
use crate::rng::Rng;
use crate::sdf::{Ellipsoid, Op, RoundCone, add, sub};
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// From the frame of an inner wall face (x along it, room toward -y) into the walls round r.
pub fn inner(m: &Manifold, face: &str, r: [f64; 4]) -> Manifold {
    let ([x0, x1, y0, y1], xc, yc) = (r, (r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0);
    match face {
        "back" => m.translate(xc, y1 - T, 0.0),
        "front" => m.rotate(0.0, 0.0, 180.0).translate(xc, y0 + T, 0.0),
        "left" => m.rotate(0.0, 0.0, 90.0).translate(x0 + T, yc, 0.0),
        "right" => m.rotate(0.0, 0.0, -90.0).translate(x1 - T, yc, 0.0),
        _ => panic!("no face {face}"),
    }
}

/// Locating lip under the floor at z inside the walls r of the floor below, without the solids `keep`.
pub fn lip(r: [f64; 4], z: f64, keep: &[Manifold]) -> Manifold {
    let m = lip_frame(r[1] - r[0], r[3] - r[2], z + 0.5, 3.5, T, 1.6, 0.0);
    diff(&m.translate((r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0, 0.0), keep)
}

/// Joints between the boards of the floor at z between the walls r.
pub fn boards(cfg: &Cfg, r: [f64; 4], z: f64) -> Manifold {
    floorboards(r[1] - r[0], r[3] - r[2], z, T, cfg.pick(2.8, 3.6)).translate((r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0, 0.0)
}

/// Solid stair between x0 and x1 with a cupboard door in its side at x0. It rises from y0 to y1; a landing goes on to y2.
pub fn closed_stair(cfg: &Cfg, [x0, x1]: [f64; 2], [y0, y1, y2]: [f64; 3], [z0, z1]: [f64; 2], n: usize) -> Manifold {
    let mut body = vec![stair(x0, x1, [y0, z0], [y1, z1], n)];
    if y2 > y1 {
        body.push(bx(x0, x1, y1 - 0.1, y2, z0 - 0.4, z1));
    }
    let g = cfg.pick(0.2, 0.32);
    let mut cuts: Vec<Manifold> =
        [-8.6, -6.4, -4.2].map(|d| bx(x0 - 1.0, x0 + 0.35, y1 + d - g, y1 + d + g, z0 + 0.6, z0 + 14.0)).to_vec();
    let frame = &bx(x0 - 1.0, x0 + 0.4, y1 - 11.2, y1 - 1.6, z0, z0 + 14.6)
        - &bx(x0 - 2.0, x0 + 1.0, y1 - 10.7, y1 - 2.1, z0 - 3.0, z0 + 14.1);
    cuts.push(frame);
    // boards of the stringer in front of it
    let slope = 0.955 * (z1 - z0) / (y1 - y0);
    cuts.extend(
        [3.4, 6.6, 9.8]
            .into_iter()
            .filter(|d| y0 + d < y1 - 12.0)
            .map(|d| bx(x0 - 1.0, x0 + 0.35, y0 + d - g, y0 + d + g, z0, z0 + d * slope - 1.6)),
    );
    union(&[diff(&union(&body), &cuts), sphere(0.75, 14).translate(x0 - 0.1, y1 - 3.2, z0 + 7.0)])
}

fn square(a: f64, z: f64) -> Manifold {
    bx(-a, a, -a, a, z - 0.005, z + 0.005)
}

/// Steep slated spire on square walls of half width a round the z axis, whose head is at z; hollow, lifts off. Its top has
/// bent over by `bend` toward +x. The finial is a ball under a weathervane in the shape of a raven.
pub fn spire(cfg: &Cfg, a: f64, z: f64, h: f64, over: f64, bend: f64, rng: &mut Rng) -> Manifold {
    let half = |q: f64| 0.8 + (a + over - 0.8) * (1.0 - q).powf(1.12);
    let z1 = z + over;
    let n = (h / cfg.pick(2.9, 3.8)).round() as usize;
    let (dz, butt, thick) = (h / n as f64, cfg.pick(0.5, 0.6), cfg.pick(0.8, 1.1));
    // the eave rises at 45 degrees from the wall head
    let mut parts = vec![hull(&[square(a, z), square(a + over, z1)])];
    let mut cuts = Vec::new();
    let g = cfg.pick(0.17, 0.28);
    for k in 0..n {
        let (za, r0, r1) = (z1 + k as f64 * dz, half(k as f64 / n as f64), half((k + 1) as f64 / n as f64));
        parts.push(hull(&[square(r0 + butt, za), square(r0 + butt, za + thick), square(r1, za + dz + 0.2)]));
        for f in 0..4 {
            let mut u = -r1 + 1.6 + rng.uniform(0.0, 2.6);
            while u < r1 - 1.6 {
                let side = [[-r0 - 2.0, za + 0.05], [-r1 - 2.0, za + dz], [0.35 - r1, za + dz], [0.35 - r0, za + 0.05]];
                cuts.push(prism(&side, u - g, u + g).rotate(0.0, 0.0, 90.0 * f as f64));
                u += rng.uniform(3.4, 5.0);
            }
        }
    }
    let room = a - T - 1.9;
    cuts.push(hull(&[square(room, z - 6.0), square(room, z), square(0.4, z1 + h * 0.8)]));
    let mut all = vec![lip_frame(2.0 * a, 2.0 * a, z + 0.4, 3.4, T, 1.6, 0.0), diff(&union(&parts), &cuts)];
    // lead rolls on the hips
    let rr = cfg.pick(0.65, 0.8);
    let at = |q: f64| half(q) + butt * 0.4;
    for [sx, sy] in [[1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]] {
        let pts: Vec<V3> = (0..=8).map(|k| k as f64 / 8.0).map(|q| v(sx * at(q), sy * at(q), z1 + 0.5 + (h - 0.5) * q)).collect();
        all.push(chain(&pts, &[rr], 10));
    }
    let top = z1 + h;
    all.extend([
        square(1.3, 0.0).scale(1.0, 1.0, 160.0).translate(0.0, 0.0, top),
        sphere(1.7, 24).translate(0.0, 0.0, top + 1.8),
        cyl(0.0, 0.0, top + 1.0, cfg.pick(0.6, 0.75), 6.4, 14),
        raven(cfg).translate(0.0, 0.0, top + 6.6),
    ]);
    union(&all).refine_to_length(4.0).warp(|x, y, c| {
        let t = ((c - z) / (h + over)).max(0.0);
        [x + bend * t * t, y, c]
    })
}

/// Raven on the origin, its beak toward -x, flat enough for a weathervane.
pub fn raven(cfg: &Cfg) -> Manifold {
    let e = cfg.pick(0.5, 0.65);
    let ball = |x: f64, z: f64, r: f64, w: f64| sphere(1.0, 16).scale(r, w, r).translate(x, 0.0, z);
    union(&[
        hull(&[ball(-0.6, 2.2, 1.5, 1.1), ball(1.6, 1.4, 1.0, 0.9)]),
        // tail, head, beak, folded wings
        hull(&[ball(1.4, 1.4, 0.9, 0.7), ball(4.4, 0.3, e, 0.8)]),
        hull(&[ball(-0.9, 2.6, 1.0, 0.9), ball(-1.7, 3.9, 1.05, 0.95)]),
        hull(&[ball(-2.3, 3.9, 0.7, 0.6), ball(-4.1, 3.3, e, e)]),
        hull(&[ball(-0.4, 2.6, 0.9, 1.45), ball(2.9, 1.2, 0.5, 0.9)]),
        cyl(0.0, 0.0, -0.4, 0.9, 1.6, 12),
    ])
}

/// Clock dial of radius r on a face, stopped at midnight: both hands point up over a cracked plate.
pub fn dial(cfg: &Cfg, u: f64, z: f64, r: f64) -> Manifold {
    let (rim, w, seg) = (cfg.pick(1.0, 1.3), cfg.pick(0.35, 0.5), cfg.seg(72));
    let disc = cyl_y(0.0, 0.0, r + 0.2, -0.6, 0.4, seg);
    let split = |pts: &[[f64; 2]]| crate::kits::ruin::crack(cfg, pts, -0.6, 0.35);
    let cracks = [
        split(&[[-r * 0.9, r * 0.2], [-r * 0.5, 0.0], [-r * 0.34, -r * 0.3], [0.1, -r * 0.42], [r * 0.3, -r * 0.8]]),
        split(&[[-r * 0.34, -r * 0.3], [-r * 0.5, -r * 0.74]]),
    ];
    let mut out = vec![diff(&disc, &cracks), &cyl_y(0.0, 0.0, r + rim, -1.4, 0.4, seg) - &cyl_y(0.0, 0.0, r, -3.0, 1.0, seg)];
    for k in 0..12 {
        // a wedge for every hour, a pair of bars for each quarter
        let long = if k % 3 == 0 { 2.2 } else { 1.5 };
        let wedge = relief(&[[-w, r - 0.4 - long], [w, r - 0.4 - long], [w * 1.6, r - 0.4], [-w * 1.6, r - 0.4]], 1.0, 0.0);
        out.push(wedge.rotate(0.0, 30.0 * k as f64, 0.0));
    }
    let hour = [[-w, 0.0], [w, 0.0], [w, r * 0.3], [w + 0.8, r * 0.42], [0.0, r * 0.62], [-w - 0.8, r * 0.42], [-w, r * 0.3]];
    let minute = [[-w, -r * 0.22], [w, -r * 0.22], [w, r * 0.72], [0.0, r * 0.86], [-w, r * 0.72]];
    out.extend([relief(&hour, 1.4, 0.0), relief(&minute, 2.0, 0.0), cyl_y(0.0, 0.0, 1.1, -2.4, 0.0, 24)]);
    union(&out).translate(u, 0.0, z)
}

fn ell(x: f64, y: f64, z: f64, r: [f64; 3], k: f64) -> Op {
    add(Ellipsoid(v(x, y, z), V3(r), M3::ID), k)
}

fn limb(a: V3, b: V3, ra: f64, rb: f64, k: f64) -> Op {
    add(RoundCone(a, b, ra, rb), k)
}

/// Gargoyle that crouches on the origin and spouts toward -y: hound's head with swept ears, folded wings, a tail round its
/// feet. Larger than `gothic::gargoyle`: 13 mm wide, 17 mm high at the size 1; parts keep the least thickness of the printer.
pub fn spouting_gargoyle(cfg: &Cfg, size: f64) -> Manifold {
    let least = cfg.pick(0.45, 0.6);
    let p = |x: f64, y: f64, z: f64| v(x, y, z) * size;
    let r = |a: f64| (a * size).max(least);
    let e = |x: f64, y: f64, z: f64, q: [f64; 3], k: f64| ell(x * size, y * size, z * size, q.map(r), k * size);
    let mut ops = vec![
        limb(p(0.0, 1.6, 3.4), p(0.0, -1.0, 9.0), r(3.0), r(2.7), 0.8),
        e(0.0, -1.5, 9.0, [3.1, 2.5, 2.7], 0.8),
        limb(p(0.0, -1.8, 10.0), p(0.0, -4.2, 12.2), r(2.1), r(1.9), 0.8),
        e(0.0, -4.8, 12.8, [2.2, 2.4, 2.1], 0.6),
        // upper jaw, lower jaw of the spout
        limb(p(0.0, -5.6, 12.5), p(0.0, -8.6, 12.0), r(1.5), r(0.95), 0.5),
        limb(p(0.0, -5.2, 11.0), p(0.0, -7.8, 9.6), r(1.1), r(0.7), 0.4),
        limb(p(0.0, 4.2, 1.2), p(3.4, 4.7, 0.9), r(1.0), r(0.8), 0.5),
        limb(p(3.4, 4.7, 0.9), p(5.3, 2.0, 0.8), r(0.8), r(0.7), 0.3),
        limb(p(5.3, 2.0, 0.8), p(5.0, -1.4, 0.8), r(0.7), r(0.55), 0.3),
    ];
    for s in [-1.0, 1.0] {
        ops.extend([
            e(s * 2.7, 1.6, 2.9, [1.9, 2.9, 2.9], 0.5),
            limb(p(s * 3.0, -1.0, 9.0), p(s * 3.5, -1.8, 5.0), r(1.4), r(1.1), 0.5),
            limb(p(s * 3.5, -1.8, 5.0), p(s * 2.5, -3.6, 0.9), r(1.1), r(0.9), 0.3),
            e(s * 2.5, -4.1, 0.7, [1.3, 1.6, 0.8], 0.3),
            e(s * 3.3, -1.5, 0.7, [1.1, 2.0, 0.8], 0.3),
            // brow, swept ear, fang
            limb(p(s * 0.4, -6.6, 13.9), p(s * 1.9, -5.8, 14.6), r(0.55), r(0.5), 0.2),
            limb(p(s * 1.6, -4.2, 14.0), p(s * 3.4, -2.2, 17.0), r(1.0), r(0.45), 0.3),
            limb(p(s * 0.6, -7.8, 11.6), p(s * 0.6, -7.7, 10.6), r(0.45), r(0.3), 0.1),
        ]);
        ops.extend([-0.8, 0.0, 0.8].map(|d| limb(p(s * 2.5 + d, -5.2, 0.7), p(s * 2.5 + d * 1.3, -6.2, 0.4), r(0.5), r(0.4), 0.1)));
    }
    // knobs down the spine
    ops.extend([[-2.6, 14.7], [-0.6, 12.8], [1.2, 10.2], [2.8, 7.6], [3.9, 5.0]].map(|[y, z]| e(0.0, y, z, [0.6, 0.9, 0.9], 0.2)));
    if !cfg.fdm {
        ops.extend([-1.0, 1.0].map(|s| sub(Ellipsoid(p(s * 1.05, -6.9, 13.1), V3::splat(0.45 * size), M3::ID), 0.1)));
    }
    let body = solid(field(cfg, &ops, 0.3, 1.0));
    let mut parts = vec![&body ^ &bx(-20.0, 20.0, -20.0, 20.0, 0.0, 40.0)];
    for s in [-1.0, 1.0] {
        let ball = |q: V3, a: f64| sphere(r(a), 12).translate(q[0], q[1], q[2]);
        let (root, wrist) = (p(s * 2.0, 1.0, 10.0), p(s * 4.4, 3.4, 16.0));
        let tips = [p(s * 5.8, 4.6, 3.0), p(s * 4.0, 5.6, 2.2), p(s * 2.0, 5.0, 3.6)];
        parts.push(hull(&[ball(root, 1.0), ball(wrist, 0.7)]));
        parts.extend(tips.map(|t| hull(&[ball(wrist, 0.7), ball(t, 0.5)])));
        // skin between the fingers, then between the last one and the back
        parts.extend(tips.windows(2).map(|t| {
            let sag = t[0].lerp(t[1], 0.5) + p(0.0, 0.0, 1.4);
            &hull(&[ball(wrist, 0.45), ball(t[0], 0.45), ball(sag, 0.45)]) + &hull(&[ball(wrist, 0.45), ball(t[1], 0.45), ball(sag, 0.45)])
        }));
        parts.push(hull(&[ball(wrist, 0.45), ball(root, 0.45), ball(tips[2], 0.45), ball(p(s * 1.2, 3.0, 5.0), 0.45)]));
    }
    union(&parts)
}

/// Cloth that hangs in folds from a rail, from x0 to x1 on the plane y = 0; its hem touches the floor.
pub fn curtain(cfg: &Cfg, x0: f64, x1: f64, z0: f64, z1: f64) -> Manifold {
    let (t, deep, pitch) = (cfg.pick(0.45, 0.6), 0.8, 3.4);
    let n = ((x1 - x0) / 0.4).ceil() as usize;
    let edge = |s: f64| (0..=n).map(move |k| k as f64 / n as f64).map(move |f| {
        let x = x0 + (x1 - x0) * f;
        [x, deep * (2.0 * PI * (x - x0) / pitch).sin() + s * t]
    });
    let outline: Vec<[f64; 2]> = edge(-1.0).chain(edge(1.0).collect::<Vec<_>>().into_iter().rev()).collect();
    plan(&outline, z0 - 0.3, z1)
}

/// Mask of the plague doctor on a stand: hat, round lenses, a long beak toward -y, a shoulder cape. 21 mm high.
pub fn mask_stand(cfg: &Cfg) -> Manifold {
    let c = cfg.pick(0.7, 0.8);
    let mut out = vec![
        bx(-3.0, 3.0, -c, c, -0.4, 1.0),
        bx(-c, c, -3.0, 3.0, -0.4, 1.0),
        cyl(0.0, 0.0, 0.0, c, 14.0, 14),
        cone(0.0, 0.0, 9.0, 3.3, 1.5, 5.4, 32),
        cone(0.0, 0.0, 6.2, c, 3.3, 2.82, 32),
        sphere(1.0, 28).scale(2.0, 2.1, 2.5).translate(0.0, 0.0, 16.0),
        chain(&[v(0.0, -1.2, 15.6), v(0.0, -3.8, 15.2), v(0.0, -6.4, 13.4)], &[1.4, 1.0, cfg.pick(0.45, 0.6)], 16),
        cone(0.0, 0.0, 17.2, 2.4, 3.9, 0.9, 36),
        cyl(0.0, 0.0, 18.09, 3.9, cfg.pick(0.7, 1.0), 36),
        cone(0.0, 0.0, 18.6, 2.3, 2.0, 3.0, 28),
    ];
    out.extend([-1.0, 1.0].map(|s| {
        let ring = &cyl_y(0.0, 0.0, 0.95, -0.7, 0.8, 20) - &cyl_y(0.0, 0.0, 0.5, -2.0, -0.35, 16);
        ring.rotate(0.0, 0.0, s * 32.0).translate(s * 1.05, -1.7, 16.5)
    }));
    union(&out)
}

/// Rack on a wall, on the floor's level z = 0: a waxed coat with a cape, a broad hat, a cane that leans beside them.
pub fn coat_rack(cfg: &Cfg) -> Manifold {
    let t = cfg.pick(0.6, 0.75);
    let mut out = vec![bx(-5.6, 5.6, -0.9, 0.3, 20.4, 22.4)];
    out.extend([-3.0, 3.4].map(|x| rod(v(x, 0.0, 21.0), v(x, -2.4, 21.8), t, 12)));
    let ball = |x: f64, z: f64, r: f64| sphere(1.0, 16).scale(r, r * 0.8, r).translate(x, -1.0, z);
    let x = -3.0;
    out.push(hull(&[ball(x, 20.0, 1.1), ball(x - 1.8, 17.8, 1.0), ball(x + 1.8, 17.8, 1.0)]));
    out.push(hull(&[ball(x - 1.8, 17.8, 1.0), ball(x + 1.8, 17.8, 1.0), ball(x - 2.4, 4.0, 1.2), ball(x + 2.4, 4.0, 1.2)]));
    for s in [-1.0, 1.0] {
        out.push(hull(&[ball(x + s * 2.0, 17.6, 0.9), ball(x + s * 3.0, 8.4, 0.9)]));
        out.push(rod(v(x + s * 0.9, -1.9, 14.0), v(x + s * 1.2, -1.95, 3.6), cfg.pick(0.35, 0.5), 8));
    }
    // cape over the shoulders
    out.push(hull(&[ball(x, 19.4, 1.4), ball(x - 2.4, 14.8, 1.2), ball(x + 2.4, 14.8, 1.2)]));
    out.extend([
        cyl_y(3.4, 19.6, 2.7, -2.0, -cfg.pick(1.1, 0.8), 32),
        cyl_y(3.4, 19.6, 1.6, -3.2, 0.1, 24),
        rod(v(4.6, -2.4, -0.2), v(5.0, -0.3, 13.0), t, 12),
        sphere(1.0, 14).translate(5.0, -0.5, 13.4),
    ]);
    union(&out)
}

/// Still on the origin, 12 mm long along x: brick furnace, copper with a swan neck, tub with the worm, receiving bottle.
pub fn still(cfg: &Cfg) -> Manifold {
    let r = cfg.pick(0.5, 0.65);
    let furnace = &cyl(-3.4, 0.0, -0.3, 2.7, 3.4, 28) - &bx(-4.4, -2.4, -4.0, -0.8, 0.5, 2.1);
    let copper = [[0.0, 2.8], [2.1, 2.8], [2.6, 4.2], [2.2, 5.8], [1.0, 6.8], [0.85, 8.2], [1.3, 9.0], [0.9, 10.0], [0.0, 10.2]];
    let tub = &cone(2.8, 0.0, -0.3, 2.3, 2.6, 5.6, 28) - &cyl(2.8, 0.0, 4.4, 1.8, 3.0, 28);
    let neck = [v(-3.4, 0.0, 9.6), v(-1.6, 0.0, 10.4), v(0.8, 0.0, 9.4), v(2.8, 0.0, 6.6), v(2.8, 0.0, 4.0)];
    let mut out = vec![
        furnace,
        revolve(&section(&copper), cfg.seg(36)).translate(-3.4, 0.0, 0.0),
        tub,
        chain(&neck, &[0.8, 0.7, r, r, r], 12),
        torus(1.1, r, 10, 24).translate(2.8, 0.0, 4.4),
        chain(&[v(4.8, 0.0, 2.6), v(6.2, 0.0, 2.2), v(6.4, 0.0, 1.8)], &[r], 10),
        cone(6.4, 0.0, -0.3, 1.1, 0.7, 2.2, 18),
    ];
    out.extend([0.9, 3.4].map(|z| cyl(2.8, 0.0, z, 2.75 + 0.1 * z, cfg.pick(0.6, 1.0), 28)));
    union(&out)
}

/// Jar of leeches: three of them climb the glass under a tied cloth.
pub fn leech_jar(cfg: &Cfg) -> Manifold {
    let (r, h) = (1.9, 4.6);
    let mut out = vec![cyl(0.0, 0.0, -0.3, r, h + 0.3, 28), cone(0.0, 0.0, h - 0.1, r + 0.5, r * 0.6, 0.9, 24)];
    for (a, z, turn) in [(-120.0, 1.0, 40.0), (-60.0, 1.6, -30.0), (170.0, 0.9, 30.0)] {
        let pts: Vec<V3> = (0..5)
            .map(|k| k as f64 / 4.0)
            .map(|f| {
                let q = f64::to_radians(a + turn * (PI * f).sin());
                v(r * q.cos(), r * q.sin(), z + 2.2 * f)
            })
            .collect();
        let e = cfg.pick(0.35, 0.5);
        out.push(chain(&pts, &[e, e + 0.15, e + 0.2, e + 0.1, e], 10));
    }
    union(&out)
}

/// Fumigation brazier: three legs, a broad pan with coals, bundles of herbs, a low flame.
pub fn fumigator(cfg: &Cfg, h: f64, rng: &mut Rng) -> Manifold {
    let (r, t) = (2.8, cfg.pick(0.6, 0.75));
    let mut out = vec![cone(0.0, 0.0, h - 2.6, 1.0, r, 2.0, 32), cyl(0.0, 0.0, h - 0.61, r, 0.9, 32), torus(r, t * 0.8, 8, 32).translate(0.0, 0.0, h)];
    for k in 0..3 {
        let a = f64::to_radians(30.0 + 120.0 * k as f64);
        let at = |d: f64, z: f64| v(d * a.cos(), d * a.sin(), z);
        out.push(chain(&[at(3.0, 0.2), at(1.7, h * 0.45), at(2.4, h - 0.9)], &[t], 10));
        out.push(rod(at(0.0, h * 0.45), at(1.7, h * 0.45), t, 10));
        // a bundle of herbs with its string
        let b = f64::to_radians(90.0 + 120.0 * k as f64);
        let q = |d: f64, z: f64| v(d * b.cos(), d * b.sin(), z);
        out.push(chain(&[q(0.6, h + 0.4), q(2.0, h + 1.0), q(3.3, h + 1.9)], &[0.6, 0.65, 0.9], 10));
    }
    out.extend((0..7).map(|k| {
        let a = 2.0 * PI * k as f64 / 7.0;
        sphere(rng.uniform(0.6, 0.8), 8).translate(1.4 * a.cos(), 1.4 * a.sin(), h + 0.3)
    }));
    out.push(flame(cfg, 0.0, 0.0, h, 5.0, 1.3, rng, 5));
    union(&out)
}

/// Somebody under the blanket of `capital::bed(x0, x1, y0, y1, z)`: head on the pillow, one arm over the cover.
pub fn patient(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64) -> Manifold {
    let x = (x0 + x1) / 2.0;
    let ball = |x: f64, y: f64, h: f64, r: [f64; 3]| sphere(1.0, 20).scale(r[0], r[1], r[2]).translate(x, y, z + h);
    let body = [
        ball(x, y1 - 3.0, 4.6, [1.25, 1.35, 1.2]),
        hull(&[ball(x, y1 - 5.6, 3.6, [2.0, 0.9, 1.3]), ball(x, y0 + 5.0, 3.4, [1.6, 0.9, 1.2])]),
        hull(&[ball(x, y0 + 5.0, 3.4, [1.6, 0.9, 1.2]), ball(x + 0.3, y0 + 1.8, 3.4, [1.2, 0.8, 1.4])]),
    ];
    let arm = [v(x + 1.7, y1 - 5.6, z + 4.4), v(x + 2.1, y1 - 8.2, z + 4.3), v(x + 0.4, y1 - 9.4, z + 5.0)];
    // cloth on the brow
    let brow = &sphere(1.0, 20).scale(1.45, 1.55, 1.4).translate(x, y1 - 3.0, z + 4.6) ^ &bx(x - 3.0, x + 3.0, y1 - 3.3, y1 - 2.2, z + 4.0, z + 7.0);
    let m = union(&[body.to_vec(), vec![chain(&arm, &[cfg.pick(0.55, 0.65)], 12), brow]].concat());
    &m ^ &bx(x0, x1, y0, y1, z + 2.0, z + 9.0)
}

/// Tilting slab with straps and a body, its head up toward +y; a hand wheel at the right. 18 mm long, on the origin.
pub fn operating_slab(cfg: &Cfg) -> Manifold {
    let ball = |x: f64, y: f64, z: f64, r: [f64; 3]| sphere(1.0, 20).scale(r[0], r[1], r[2]).translate(x, y, z);
    let t = cfg.pick(0.55, 0.65);
    let mut top = vec![
        &bx(-4.0, 4.0, -9.0, 9.0, -0.8, 0.8) - &(&bx(-3.6, 3.6, -8.6, 8.6, 0.5, 2.0) - &bx(-3.2, 3.2, -8.2, 8.2, 0.0, 3.0)),
        bx(-3.4, 3.4, -9.0, -7.9, 0.0, 2.6),
        // the body: head, trunk, legs, feet, arms
        ball(0.0, 6.9, 1.8, [1.25, 1.4, 1.3]),
        hull(&[ball(0.0, 4.2, 1.4, [2.1, 1.0, 1.2]), ball(0.0, 0.2, 1.2, [1.5, 1.0, 1.0])]),
        rod(v(0.0, 4.6, 1.6), v(0.0, 6.4, 1.7), 0.75, 12),
    ];
    for s in [-1.0, 1.0] {
        top.push(chain(&[v(s * 0.8, 0.2, 1.3), v(s * 1.2, -3.6, 1.4), v(s * 1.2, -7.2, 1.2)], &[0.95, 0.8, 0.65], 12));
        top.push(chain(&[v(s * 1.9, 4.2, 1.5), v(s * 2.7, 1.6, 1.2), v(s * 2.6, -0.8, 1.2)], &[0.8, 0.65, 0.6], 12));
        // bolts of the neck
        top.push(cyl_x(5.6, 1.7, t * 0.8, (s * 1.3).min(0.0), (s * 1.3).max(0.0), 10));
    }
    // straps over the chest, the hips and the shins, a seam down the front
    for (y, w, z) in [(3.0, 2.3, 2.8), (-0.8, 2.8, 2.5), (-5.6, 2.0, 2.4)] {
        top.push(hull(&[bx(-4.3, 4.3, y - t, y + t, -0.9, 0.2), bx(-w, w, y - t, y + t, z - 0.2, z)]));
        top.push(bx(-0.8, 0.8, y - t - 0.35, y + t + 0.35, 0.5, z + 0.35));
    }
    let (tilt, h) = (28.0, 9.8);
    let mut out = vec![union(&top).rotate(tilt, 0.0, 0.0).translate(0.0, 0.0, h), bx(-3.6, 3.6, -5.0, 5.0, -0.3, 1.0)];
    out.extend([-2.6, 2.6].map(|x| prism(&[[-4.0, 0.0], [4.0, 0.0], [1.0, h], [-1.0, h]], x - 0.7, x + 0.7)));
    out.push(cyl_x(0.0, 5.6, 0.75, -3.4, 5.6, 14));
    out.push(wheel(cfg, 5.2, 0.0, 3.0, 2.6, 6));
    out.push(rod(v(5.2, 1.9, 5.6), v(7.0, 1.9, 5.6), t, 10));
    union(&out)
}

/// What stands in a specimen tank, or on a shelf.
#[derive(Clone, Copy)]
pub enum Specimen {
    /// Brain with its spine.
    Brain,
    /// Forearm with a spread hand.
    Hand,
    /// A curled creature with a tail that has not been born.
    Unborn,
    /// A foot and shin.
    Leg,
}

/// Specimen on the origin, 6.4 to 8.4 mm high.
pub fn specimen(cfg: &Cfg, kind: Specimen) -> Manifold {
    let r = cfg.pick(0.5, 0.6);
    let ball = |x: f64, y: f64, z: f64, a: f64| sphere(a, 14).translate(x, y, z);
    match kind {
        Specimen::Brain => {
            let mut out = vec![chain(&[v(0.0, 0.0, -0.3), v(0.4, 0.3, 2.4), v(0.0, 0.0, 5.6)], &[r], 12)];
            out.extend((0..4).map(|k| ball(0.12 * k as f64, 0.1 * k as f64, 0.8 + 1.1 * k as f64, r + 0.35)));
            for s in [-1.0, 1.0] {
                out.push(sphere(1.0, 20).scale(1.15, 1.9, 1.4).translate(s * 0.85, 0.0, 6.6));
                out.extend([-1.2, 0.0, 1.2].map(|y| ball(s * 1.3, y, 7.1, 0.75)));
            }
            union(&out)
        }
        Specimen::Hand => {
            let mut out = vec![
                chain(&[v(0.0, 0.0, -0.2), v(0.0, 0.0, 3.2)], &[1.05, 0.75], 14),
                hull(&[ball(0.0, 0.0, 3.4, 0.8), ball(-0.9, 0.0, 5.2, 0.65), ball(0.9, 0.0, 5.2, 0.65)]),
                chain(&[v(0.8, 0.0, 3.8), v(1.9, -0.3, 4.8), v(2.2, -0.6, 5.7)], &[r + 0.05, r, r], 10),
            ];
            for (k, l) in [2.2, 2.8, 2.6, 1.9].into_iter().enumerate() {
                let x = 1.1 - 0.72 * k as f64;
                out.push(chain(&[v(x, 0.0, 5.2), v(x * 1.45, 0.0, 5.2 + l * 0.6), v(x * 1.6, -0.7, 5.2 + l)], &[r], 10));
            }
            union(&out)
        }
        Specimen::Unborn => union(&[
            chain(&[v(0.0, 0.0, -0.3), v(0.0, 0.2, 2.4)], &[r], 10),
            sphere(1.0, 20).scale(1.25, 1.6, 1.45).translate(0.0, -0.5, 6.0),
            hull(&[ball(0.0, 0.7, 4.8, 1.1), ball(0.0, 0.4, 3.0, 1.0)]),
            chain(&[v(0.0, 0.5, 2.8), v(0.0, -1.0, 1.9), v(0.0, -1.9, 3.0)], &[0.7, r, r], 10),
            chain(&[v(0.9, 0.2, 4.4), v(1.1, -1.4, 4.0)], &[r], 10),
            chain(&[v(-0.9, 0.2, 4.4), v(-1.1, -1.4, 4.0)], &[r], 10),
            chain(&[v(0.9, 0.4, 3.0), v(1.0, -1.0, 2.8)], &[r], 10),
            chain(&[v(-0.9, 0.4, 3.0), v(-1.0, -1.0, 2.8)], &[r], 10),
        ]),
        Specimen::Leg => union(&[
            hull(&[ball(0.0, 0.6, 0.6, 0.85), ball(-0.35, -1.9, 0.45, 0.6), ball(0.45, -1.8, 0.45, 0.6)]),
            chain(&[v(0.0, 0.5, 0.9), v(0.0, 0.5, 2.6), v(0.0, 0.8, 5.2), v(0.0, 0.5, 6.4)], &[0.75, 0.8, 1.2, 1.05], 14),
        ]),
    }
}

/// Specimen tank on the origin: foot, four rods and a domed lid with a valve; the glass is left out. 3.9 mm in radius.
pub fn tank(cfg: &Cfg, kind: Specimen) -> Manifold {
    let (r, h) = (3.8, 12.6);
    let seg = cfg.seg(40);
    let mut out = vec![
        cyl(0.0, 0.0, -0.3, r, 1.5, seg),
        cone(0.0, 0.0, 1.19, r, r - 0.6, 0.7, seg),
        cyl(0.0, 0.0, h, r, 1.2, seg),
        cone(0.0, 0.0, h - 0.6, r - 0.6, r, 0.61, seg),
        sphere(1.0, 28).scale(r - 0.8, r - 0.8, 1.9).translate(0.0, 0.0, h + 1.0),
        cyl(0.0, 0.0, h + 2.4, 0.75, 1.8, 14),
        torus(1.3, cfg.pick(0.4, 0.5), 8, 20).translate(0.0, 0.0, h + 4.0),
        cyl_x(0.0, h + 4.0, cfg.pick(0.4, 0.5), -1.3, 1.3, 8),
        specimen(cfg, kind).translate(0.0, 0.0, 1.8),
        // the pipe that feeds it
        chain(&[v(0.0, 0.0, h + 0.4), v(0.0, 0.0, 9.6)], &[cfg.pick(0.5, 0.6)], 10),
    ];
    out.extend([45.0, 135.0, 225.0, 315.0].map(|a: f64| {
        let q = a.to_radians();
        cyl((r - 0.7) * q.cos(), (r - 0.7) * q.sin(), 1.0, cfg.pick(0.5, 0.6), h - 0.6, 12)
    }));
    union(&out)
}

/// Switchboard on a wall, its foot at z = 0, w wide and 19 mm high: knife switches, dials, insulators.
pub fn switchboard(cfg: &Cfg, w: f64) -> Manifold {
    let (z0, z1, t) = (3.0, 19.0, cfg.pick(0.5, 0.65));
    let plate = &bx(-w / 2.0, w / 2.0, -1.2, 0.3, z0, z1) - &bx(-w / 2.0 + 0.8, w / 2.0 - 0.8, -3.0, -0.8, z0 + 0.8, z1 - 0.8);
    let mut out = vec![plate, bx(-w / 2.0 + 0.4, w / 2.0 - 0.4, -1.9, 0.3, -0.3, z0 + 0.1)];
    let n = (w / 3.2).floor() as usize;
    for k in 0..n {
        let x = (k as f64 - (n - 1) as f64 / 2.0) * 3.0;
        // no two levers in a row stand alike
        let up = if k % 2 == 0 { 1.0 } else { -1.0 };
        let (hinge, grip) = (v(x, -1.4, 7.6), v(x, -4.0, 7.6 + up * 3.0));
        out.extend([
            bx(x - 0.8, x + 0.8, -1.5, -0.5, 4.6, 10.8),
            cyl_x(-1.5, 7.6, 0.8, x - 1.1, x + 1.1, 14),
            chain(&[hinge, grip], &[t], 10),
            sphere(1.0, 14).translate(grip[0], grip[1], grip[2]),
        ]);
        out.push(cone(x, -1.0, z1 - 0.2, 0.95, 0.6, 1.4, 16));
        out.push(cone(x, -1.0, z1 + 1.0, 0.95, 0.6, 1.4, 16));
        out.push(sphere(0.8, 12).translate(x, -1.0, z1 + 2.8));
    }
    let m = (w / 4.6).floor() as usize;
    for k in 0..m {
        let x = (k as f64 - (m - 1) as f64 / 2.0) * 4.4;
        out.push(&cyl_y(x, 14.8, 1.8, -1.7, -0.5, 28) - &cyl_y(x, 14.8, 1.8 - cfg.pick(0.5, 0.65), -3.0, -1.2, 28));
        let a = f64::to_radians(50.0 + 60.0 * k as f64);
        out.push(rod(v(x, -1.25, 14.6), v(x + 1.3 * a.cos(), -1.25, 14.6 + 1.3 * a.sin()), cfg.pick(0.35, 0.5), 8));
    }
    union(&out)
}

/// Lightning coil on the origin: a cone of windings, a great ball, a rod with a forked head. 27 mm high.
pub fn lightning_coil(cfg: &Cfg) -> Manifold {
    let t = cfg.pick(0.6, 0.75);
    let r = |z: f64| 3.0 - 0.13 * z;
    let mut out = vec![cyl(0.0, 0.0, -0.5, 4.0, 1.6, 36), cone(0.0, 0.0, 1.0, r(1.0), r(11.0), 10.0, 32)];
    let n = cfg.choose(6, 4);
    out.extend((0..n).map(|k| 2.0 + 8.0 * k as f64 / (n - 1) as f64).map(|z| torus(r(z) + 0.1, t, 10, 32).translate(0.0, 0.0, z)));
    out.push(cone(0.0, 0.0, 10.9, 2.6, 1.4, 1.2, 28));
    out.push(cyl(0.0, 0.0, 11.0, 1.4, 1.8, 24));
    out.push(sphere(2.7, 32).translate(0.0, 0.0, 14.6));
    out.push(chain(&[v(0.0, 0.0, 16.6), v(0.0, 0.0, 24.0), v(0.0, 0.0, 27.0)], &[0.9, t, cfg.pick(0.4, 0.55)], 14));
    out.push(sphere(1.2, 20).translate(0.0, 0.0, 19.8));
    for a in [0.0, 120.0, 240.0] {
        let q = f64::to_radians(a);
        let at = |d: f64, z: f64| v(d * q.cos(), d * q.sin(), z);
        out.push(chain(&[at(0.0, 21.4), at(1.7, 22.8), at(2.3, 25.2)], &[t, t, cfg.pick(0.4, 0.55)], 10));
    }
    union(&out)
}

/// Candle on z, with a wick and wax that has run down its side.
pub fn candle(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let w = cfg.pick(0.35, 0.5);
    union(&[
        cyl(x, y, z - 0.2, r, h + 0.2, 18),
        cyl(x, y, z - 0.2, r + 0.45, 0.8, 18),
        chain(&[v(x + r, y, z + h - 0.3), v(x + r, y, z + h * 0.5)], &[w, w + 0.1], 8),
        chain(&[v(x - r * 0.5, y - r * 0.87, z + h - 0.3), v(x - r * 0.5, y - r * 0.87, z + h * 0.35)], &[w, w + 0.1], 8),
        rod(v(x, y, z + h - 0.4), v(x, y, z + h + 1.0), w, 8),
    ])
}

/// Dipping rack along x, w wide, on the origin: two frames with a rail each, rows of dipped candles, a drip tray.
pub fn dipping_rack(cfg: &Cfg, w: f64) -> Manifold {
    let (h, t) = (16.0, cfg.pick(0.6, 0.75));
    let mut out = vec![&bx(-w / 2.0, w / 2.0, -3.4, 3.4, -0.3, 2.0) - &bx(-w / 2.0 + 0.9, w / 2.0 - 0.9, -2.5, 2.5, 1.2, 3.0)];
    for s in [-1.0, 1.0] {
        let x = s * (w / 2.0 - 0.7);
        out.push(bx(x - 0.7, x + 0.7, -0.8, 0.8, 0.0, h + 1.2));
        out.push(bx(x - 0.7, x + 0.7, -3.0, 3.0, h - 1.4, h));
        out.extend([-1.0, 1.0].map(|q| rod(v(x, q * 2.4, h - 1.0), v(x, 0.0, h - 4.4), t, 10)));
    }
    let n = ((w - 3.0) / cfg.pick(2.3, 2.8)).floor() as usize;
    for (row, y) in [-2.4, 2.4].into_iter().enumerate() {
        out.push(cyl_x(y, h - 0.5, 0.8, -w / 2.0, w / 2.0, 14));
        for k in 0..n {
            let x = (k as f64 - (n - 1) as f64 / 2.0) * cfg.pick(2.3, 2.8);
            // the back row has been dipped more often
            let (r, l) = ([0.75, 0.95][row], 7.6 + 0.8 * ((k * 5 + row) % 3) as f64);
            let top = h - 2.4;
            out.push(rod(v(x, y, top - 0.6), v(x, y, h - 0.6), cfg.pick(0.38, 0.5), 8));
            out.push(chain(&[v(x, y, top), v(x, y, top - l)], &[r * 0.75, r], 12));
        }
    }
    union(&out)
}

/// Brick hearth, 11 x 10 mm on the origin, open to -y, with a vat of wax on it that has boiled over; a ladle in the wax.
pub fn wax_vat(cfg: &Cfg) -> Manifold {
    let (hb, g) = (6.4, cfg.pick(0.17, 0.28));
    let mut cuts = vec![bx(-2.6, 2.6, -8.0, 1.6, 0.5, 3.2), hull(&[bx(-2.6, 2.6, -8.0, 1.6, 3.19, 3.2), bx(-0.4, 0.4, -8.0, 1.6, 5.3, 5.31)])];
    for (k, z) in [1.6, 3.2, 4.8].into_iter().enumerate() {
        let shell = |m: Manifold| &m - &bx(-5.2, 5.2, -4.7, 4.7, -1.0, 9.0);
        cuts.push(shell(bx(-6.0, 6.0, -5.5, 5.5, z - g, z + g)));
        let shift = if k % 2 == 0 { 0.0 } else { 1.7 };
        cuts.extend([-4.4, 2.8].map(|x| shell(bx(x + shift - g, x + shift + g, -6.0, 6.0, z - 1.6, z))));
    }
    let bowl = [[0.0, 0.0], [2.6, 0.0], [4.2, 1.6], [4.7, 3.6], [4.3, 5.2], [4.9, 6.0], [4.9, 6.8], [3.9, 6.8], [3.6, 5.8], [0.0, 5.8]];
    let mut out = vec![
        diff(&bx(-5.5, 5.5, -5.0, 5.0, -0.3, hb), &cuts),
        // logs and embers
        cyl_x(-1.2, 1.2, 0.75, -2.7, 2.7, 12),
        cyl_y(-0.8, 2.3, 0.7, -3.6, 1.7, 12),
        revolve(&section(&bowl), cfg.seg(44)).translate(0.0, 0.0, hb - 0.2),
        chain(&[v(1.6, 0.4, hb + 5.4), v(3.4, 1.6, hb + 9.0), v(4.4, 2.2, hb + 12.0)], &[cfg.pick(0.55, 0.7)], 10),
    ];
    let mut run = |a: f64, z: f64| {
        let q = a.to_radians();
        let at = |d: f64, z: f64| v(d * q.cos(), d * q.sin(), z);
        out.push(chain(&[at(4.2, hb + 6.5), at(4.9, hb + 6.2), at(4.6, z)], &[0.6, 0.7, 0.8], 10));
    };
    run(-110.0, hb + 2.4);
    run(-60.0, hb + 3.4);
    run(-20.0, hb + 2.0);
    out.extend([[-2.0, 0.6], [0.4, -2.0], [-0.6, 1.8]].map(|[x, y]| sphere(1.0, 14).scale(0.8, 0.8, 0.5).translate(x, y, hb + 5.6)));
    union(&out)
}

/// How far a wax figure has got.
#[derive(Clone, Copy, PartialEq)]
pub enum Wax {
    /// An iron frame with wax on its legs and hips.
    Frame,
    /// The whole body, without a face, one arm still off.
    Blank,
    /// A lady in a gown who holds a candle.
    Done,
}

/// Wax figure on a round foot at the origin, facing -y, 25 mm high.
pub fn wax_figure(cfg: &Cfg, state: Wax) -> Manifold {
    let foot = union(&[cyl(0.0, 0.0, -0.3, 3.6, 1.2, 36), cone(0.0, 0.0, 0.89, 3.6, 3.1, 0.6, 36)]);
    let t = cfg.pick(0.5, 0.65);
    let leg = |s: f64| [v(s * 1.0, 0.0, 12.4), v(s * 1.3, -0.4, 7.2), v(s * 1.4, 0.2, 2.2)];
    let mut ops = Vec::new();
    if state != Wax::Done {
        for s in [-1.0, 1.0] {
            let [hip, knee, ankle] = leg(s);
            ops.extend([
                limb(hip, knee, 1.5, 1.05, 0.5),
                limb(knee, ankle, 1.05, 0.7, 0.4),
                limb(ankle, ankle + v(s * 0.3, -1.9, -0.4), 0.8, 0.6, 0.3),
            ]);
        }
        ops.push(ell(0.0, 0.0, 13.0, [2.2, 1.5, 1.6], 0.6));
    }
    match state {
        Wax::Frame => {
            // the wax ends in a ragged edge above the hips
            ops.extend([limb(v(-0.8, 0.0, 13.6), v(-1.0, 0.0, 15.8), 1.2, 0.7, 0.6), limb(v(0.9, 0.0, 13.6), v(0.9, 0.0, 14.8), 1.1, 0.7, 0.6)]);
            let mut out = vec![foot, solid(field(cfg, &ops, 0.28, 1.0))];
            out.push(chain(&[v(0.0, 0.0, 12.0), v(0.0, 0.3, 16.0), v(0.0, 0.0, 22.0)], &[t], 10));
            out.push(chain(&[v(-2.6, 0.0, 19.6), v(2.6, 0.0, 19.6)], &[t], 10));
            out.extend([16.6, 18.2].map(|z| torus(1.6, t * 0.85, 8, 20).scale(1.0, 0.75, 1.0).translate(0.0, -0.9, z)));
            out.push(ring_head(t).translate(0.0, 0.0, 23.0));
            for s in [-1.0, 1.0] {
                out.push(chain(&[v(s * 2.6, 0.0, 19.6), v(s * 3.2, 0.2, 15.8), v(s * 2.9, -1.8, 13.0)], &[t], 10));
            }
            union(&out)
        }
        Wax::Blank => {
            ops.extend([
                limb(v(0.0, 0.0, 13.6), v(0.0, 0.1, 18.2), 1.7, 2.0, 0.6),
                ell(0.0, -0.1, 18.4, [2.6, 1.5, 1.6], 0.6),
                limb(v(0.0, 0.0, 19.4), v(0.0, -0.1, 21.4), 0.9, 0.8, 0.4),
                ell(0.0, -0.2, 23.0, [1.45, 1.65, 1.9], 0.3),
                limb(v(-2.4, 0.0, 19.2), v(-3.2, 0.2, 15.6), 0.95, 0.75, 0.4),
                limb(v(-3.2, 0.2, 15.6), v(-2.9, -1.6, 12.8), 0.75, 0.6, 0.2),
                ell(-2.9, -2.0, 12.0, [0.6, 0.7, 0.95], 0.2),
                // the stump waits for its arm on an iron pin
                limb(v(2.4, 0.0, 19.2), v(2.9, 0.0, 17.8), 0.95, 0.85, 0.4),
            ]);
            // drips off the chin and the hand
            ops.extend([limb(v(0.0, -1.2, 21.6), v(0.0, -1.3, 20.4), 0.5, t, 0.2), limb(v(-2.9, -2.0, 11.4), v(-2.9, -2.0, 10.2), 0.5, t, 0.2)]);
            union(&[foot, solid(field(cfg, &ops, 0.28, 1.0)), rod(v(2.9, 0.0, 17.8), v(3.4, 0.1, 15.8), t, 10)])
        }
        Wax::Done => {
            ops.extend([
                limb(v(0.0, 0.0, 14.4), v(0.0, 0.0, 18.2), 1.35, 1.8, 0.5),
                ell(0.0, -0.4, 18.2, [2.0, 1.6, 1.4], 0.4),
                limb(v(0.0, 0.0, 19.2), v(0.0, -0.1, 21.2), 0.8, 0.7, 0.4),
                ell(0.0, -0.3, 22.8, [1.3, 1.5, 1.75], 0.2),
                // hair in a knot, nose, collar
                ell(0.0, 0.3, 23.3, [1.55, 1.5, 1.65], 0.2),
                ell(0.0, 1.4, 24.4, [0.9, 0.9, 0.9], 0.2),
                limb(v(0.0, -1.7, 23.0), v(0.0, -2.0, 22.5), 0.3, 0.35, 0.15),
            ]);
            for s in [-1.0, 1.0] {
                ops.extend([
                    ell(s * 2.2, 0.0, 19.0, [1.2, 1.1, 1.2], 0.3),
                    limb(v(s * 2.3, 0.0, 18.8), v(s * 2.8, -0.2, 15.6), 0.9, 0.75, 0.3),
                    limb(v(s * 2.8, -0.2, 15.6), v(s * 0.6, -2.8, 15.8), 0.75, 0.6, 0.2),
                    // the eyes are too large
                    sub(Ellipsoid(v(s * 0.55, -1.85, 23.2), v(0.36, 0.4, 0.42), M3::ID), 0.05),
                ]);
            }
            // gown: fourteen folds that deepen toward the hem
            let radius = |a: f64, z: f64| {
                let f = ((14.6 - z) / 13.6).clamp(0.0, 1.0);
                1.35 + 2.5 * f.powf(0.8) + (0.1 + 0.32 * f) * (14.0 * a.to_radians()).cos() * if cfg.fdm { 0.6 } else { 1.0 }
            };
            let gown = crate::kits::village::warped_column(radius, 1.2, 14.6, 28, 168);
            // the train spreads over the foot
            let hold = [v(0.0, -2.9, 14.4), v(0.0, -2.9, 18.6)];
            union(&[
                foot,
                gown,
                cyl(0.0, 0.0, 0.8, 4.1, 0.7, 36),
                solid(field(cfg, &ops, 0.28, 1.0)),
                torus(1.5, cfg.pick(0.4, 0.5), 8, 24).translate(0.0, 0.0, 14.8),
                chain(&hold, &[0.7], 12),
                rod(v(0.0, -2.9, 18.6), v(0.0, -2.9, 19.9), cfg.pick(0.35, 0.5), 8),
            ])
        }
    }
}

/// Head of the iron frame: two rings that cross.
fn ring_head(t: f64) -> Manifold {
    let ring = torus(1.4, t * 0.85, 8, 24);
    union(&[ring.rotate(90.0, 0.0, 0.0), ring.rotate(0.0, 90.0, 0.0)])
}

/// Row of parts of bodies on a shelf along x at the height z (its upper face), y = the middle of the shelf.
pub fn remains(cfg: &Cfg, x0: f64, step: f64, y: f64, z: f64, row: usize) -> Manifold {
    let put = |m: Manifold, k: usize| m.translate(x0 + step * k as f64, y, z);
    let parts = if row == 0 {
        vec![
            put(skull(cfg, 0.0, 0.0, 1.5, 3.4, 12.0), 0),
            put(specimen(cfg, Specimen::Hand).scale(0.9, 0.9, 0.9), 1),
            put(union(&[cyl(0.0, 0.0, -0.3, 1.4, 3.8, 20), cyl(0.0, 0.0, 3.4, 1.6, 0.8, 20), eye(cfg)]), 2),
        ]
    } else {
        vec![
            put(specimen(cfg, Specimen::Leg), 0),
            put(union(&[cyl(0.0, 0.0, -0.3, 1.4, 3.8, 20), cyl(0.0, 0.0, 3.4, 1.6, 0.8, 20)]), 1),
            put(specimen(cfg, Specimen::Brain).scale(0.85, 0.85, 0.75), 2),
        ]
    };
    union(&parts)
}

/// Eye that looks out of a jar.
fn eye(cfg: &Cfg) -> Manifold {
    &sphere(1.0, 20).translate(0.0, -1.0, 1.8) - &cyl_y(0.0, 1.8, cfg.pick(0.35, 0.45), -3.0, -1.6, 14)
}

/// Pull rope, cable or chain that hangs between points, half as thick again on the filament printer.
pub fn cable(cfg: &Cfg, pts: &[V3]) -> Manifold {
    rope(pts, cfg.pick(0.45, 0.65))
}

/// The four faces, each with what `f` gives for it, on the outside of a square of half width a.
pub fn all_round(a: f64, m: &Manifold) -> Manifold {
    union(&FACES.map(|f| crate::kits::mountain::face_xf(m, f, -a, a, -a, a)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::capital::bed;
    use crate::kits::village::bounds;

    #[test]
    fn parts_are_whole() {
        for fdm in [false, true] {
            let cfg = Cfg { fdm, ..Cfg::default() };
            let rng = &mut Rng::new(3);
            let mut parts = vec![
                ("stair", closed_stair(&cfg, [7.2, 13.8], [-10.0, 13.0, 18.8], [3.0, 35.4], 11)),
                ("spire", spire(&cfg, 14.0, 0.0, 34.0, 1.2, 2.4, rng)),
                ("raven", raven(&cfg)),
                ("dial", dial(&cfg, 0.0, 0.0, 9.0)),
                ("gargoyle", spouting_gargoyle(&cfg, 1.0)),
                ("small gargoyle", spouting_gargoyle(&cfg, 0.62)),
                ("curtain", curtain(&cfg, 0.0, 11.0, 0.0, 18.0)),
                ("mask", mask_stand(&cfg)),
                ("coat", &coat_rack(&cfg) + &bx(-6.0, 6.0, 0.0, 0.3, 0.0, 24.0)),
                ("still", still(&cfg)),
                ("leeches", leech_jar(&cfg)),
                ("fumigator", fumigator(&cfg, 8.0, rng)),
                ("patient", &bed(0.0, 6.4, 0.0, 15.0, 0.0) + &patient(&cfg, 0.0, 6.4, 0.0, 15.0, 0.0)),
                ("slab", operating_slab(&cfg)),
                ("switchboard", switchboard(&cfg, 14.0)),
                ("coil", lightning_coil(&cfg)),
                ("candle", candle(&cfg, 0.0, 0.0, 0.0, 0.9, 6.0)),
                ("rack", dipping_rack(&cfg, 14.0)),
                ("vat", wax_vat(&cfg)),
            ];
            parts.extend([Wax::Frame, Wax::Blank, Wax::Done].map(|w| ("wax figure", wax_figure(&cfg, w))));
            parts.extend([Specimen::Brain, Specimen::Hand, Specimen::Unborn, Specimen::Leg].map(|k| ("tank", tank(&cfg, k))));
            parts.extend([0, 1].map(|k| ("shelf", &remains(&cfg, 0.0, 4.4, 0.0, 0.0, k) + &bx(-2.0, 11.0, -2.0, 2.0, -1.0, 0.0))));
            for (name, m) in &parts {
                println!("{name}: {:.1?}", bounds(m));
            }
            let bodies: Vec<_> = parts.iter().map(|(name, m)| (*name, m.decompose().len())).filter(|p| p.1 != 1).collect();
            assert!(bodies.is_empty(), "fdm {fdm}: {bodies:?}");
        }
    }
}
