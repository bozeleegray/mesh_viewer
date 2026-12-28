//! Rock faces, moss and raked ground, from `village/vkit_terrain.py`.
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::mountain::plate_boulder;
use crate::kits::village::{arange, at, bevel_plate, bx, cyl, diff, hull, section, sphere, union};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cuboid, Displace, Ellipsoid, Op};
use crate::{Cfg, Manifold};
use std::f64::consts::PI;
use std::sync::Arc;

pub const MOSS: f64 = 2.0;

pub const SAND: f64 = 2.0;

/// (groove width, pitch, depth) of rake lines for the current print target.
pub fn rake_spec(cfg: &Cfg) -> [f64; 3] {
    cfg.choose([0.4, 1.1, 0.3], [0.8, 2.6, 0.3])
}

/// Grooves of raked gravel in a surface at height z: straight lines along X from x0 to x1 at the heights
/// ys, broken round the keep discs [(x, y, r)], with `rings` rings raked round each disc. clear: solids the
/// straight lines also stop at. Returns solids to subtract.
pub fn rake_cuts(
    cfg: &Cfg,
    x0: f64,
    x1: f64,
    ys: &[f64],
    z: f64,
    keep: &[[f64; 3]],
    clear: &[Manifold],
    rings: i64,
) -> Vec<Manifold> {
    let [gw, pitch, dep] = rake_spec(cfg);
    let lines = ys.iter().copied().map(|y| bx(x0, x1, y - gw / 2.0, y + gw / 2.0, z - dep, z + 0.1)).collect::<Vec<_>>();
    let stops = [
        keep.iter().copied().map(|[x, y, r]| cyl(x, y, z - 1.0, r + pitch * (rings as f64 - 0.4), 2.0, 40)).collect::<Vec<_>>(),
        clear.to_vec(),
    ]
    .concat();
    let mut cuts = vec![diff(&union(&lines), &stops)];
    for [x, y, r] in keep.iter().copied() {
        for k in 0..rings {
            let rr = r + 0.6 + k as f64 * pitch;
            cuts.push(
                &cyl(x, y, z - dep, rr + gw / 2.0, dep + 0.2, 40) - &cyl(x, y, z - dep - 0.1, rr - gw / 2.0, dep + 0.4, 40),
            );
        }
    }
    cuts
}

/// Stratified rock displacement for `Displace` (use amplitude 2.1), biased outward so the rock only bulges
/// past its core and walls behind it keep their thickness: long horizontal beds, broad bulges, ridged cracks
/// and fine grain.
pub fn crag(seed: i64) -> impl Fn(V3) -> f64 + Clone + Send + Sync + 'static {
    let (n1, n2, n3, n4) = (
        Arc::new(Noise3::new(3.2, seed as u64)),
        Arc::new(Noise3::new(4.5, (seed + 1) as u64)),
        Arc::new(Noise3::new(0.9, (seed + 2) as u64)),
        Arc::new(Noise3::new(9.0, (seed + 3) as u64)),
    );
    let f = move |p: V3| {
        let [x, y, z] = p.0;
        let beds = -0.95 * (n1.at(v(x * 0.3, y * 0.3, z * 1.2)) + 1.0) / 2.0;
        let bulge = -0.95 * (n4.at(v(x, y, z * 0.7)) + 1.0) / 2.0;
        let cracks = 0.5 * n2.at(v(x, y * 0.6, z * 0.5)).abs();
        let grain = 0.14 * n3.at(p);
        beds + bulge + cracks + grain
    };
    f
}

/// SDF operations for a vertical rock face: a displaced block |x| <= hx from y_face (looking to -Y) to
/// y_back, h tall, with `crests` crags breaking the skyline, set back so they never overhang the face.
/// noise: crag(seed). crest_y: (min, max) of the crag centers. Clip the result to the footprint.
pub fn rock_face_ops(
    hx: f64,
    y_face: f64,
    y_back: f64,
    h: f64,
    noise: impl Fn(V3) -> f64 + Clone + Send + Sync + 'static,
    rng: &mut Rng,
    crests: i64,
    crest_y: [f64; 2],
) -> Vec<Op> {
    let a = 2.1;
    let [cy0, cy1] = crest_y;
    let mut ops = vec![add(
        Displace(
            Cuboid(v(0.0, (y_face + y_back) / 2.0, h / 2.0), v(hx, (y_back - y_face) / 2.0, h / 2.0), 2.0, M3::ID),
            noise.clone(),
            a,
        ),
        1.5,
    )];
    for k in 0..crests {
        let x = 10.0 * (k as f64 - (crests as f64 - 1.0) / 2.0) + rng.uniform(-2.0, 2.0);
        ops.push(add(
            Displace(
                Ellipsoid(
                    v(x, rng.uniform(cy0, cy1), h - 1.0),
                    v(rng.uniform(5.0, 6.5), 4.0, rng.uniform(4.5, 7.5)),
                    rot(rng.uniform(-12.0, 12.0), rng.uniform(-10.0, 10.0), 0.0),
                ),
                noise.clone(),
                a,
            ),
            2.0,
        ));
    }
    ops
}

/// Sand plate (45-degree top bevel) with wind ripples inside rip_boxes [(x0, x1, y0, y1)], kept clear
/// of keep discs [(x, y, r)].
pub fn sand_plate(
    cfg: &Cfg,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    rng: &mut Rng,
    keep: &[[f64; 3]],
    rip_boxes: &[[f64; 4]],
    pitch: f64,
) -> Manifold {
    let plate = bevel_plate(x0, x1, y0, y1, SAND, 0.6);
    let s = cfg.seg(12);
    let nub = sphere(0.9, s).scale(1.0, 1.0, 0.45);
    let mut rid: Vec<Manifold> = Vec::new();
    for [bx0, bx1, by0, by1] in rip_boxes.iter().copied() {
        let horiz = bx1 - bx0 >= by1 - by0;
        let [a0, a1, b0, b1] = if horiz { [bx0, bx1, by0, by1] } else { [by0, by1, bx0, bx1] };
        for b in arange(b0 + 1.0, b1 - 0.7, pitch) {
            let (ph, amp) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.3, 0.6));
            let us = arange(a0 - 1.0, a1 + 1.01, 2.0);
            let mut pts: Vec<[f64; 3]> = Vec::new();
            for u_ in us.iter().copied() {
                let v_ = b + amp * (u_ * 0.35 + ph).sin();
                pts.push(if horiz { [u_, v_, SAND - 0.05] } else { [v_, u_, SAND - 0.05] });
            }
            let seg = pts
                .windows(2)
                .map(|w| (w[0], w[1]))
                .filter(|&(p, q)| {
                    keep.iter().copied().all(|[kx, ky, kr]| ((p[0] + q[0]) / 2.0 - kx).hypot((p[1] + q[1]) / 2.0 - ky) > kr + 1.2)
                })
                .map(|(p, q)| hull(&[at(&nub, V3(p)), at(&nub, V3(q))]))
                .collect::<Vec<_>>();
            rid.push(&union(&seg) ^ &bx(bx0, bx1, by0, by1, 0.0, SAND + 2.0));
        }
    }
    union(&[plate, union(&rid)])
}

/// Wind ripples: wavy two-tier dashes (1.6 mm wide x 0.3 mm, then 0.8 x 0.25 on top) running across
/// the plate at a slant, broken into short runs; a run that would cross keep_out (a Manifold) or the
/// plate edge is left out whole, so no run is trimmed to a sliver.
pub fn dash_ripples(cfg: &Cfg, hp: f64, rng: &mut Rng, keep_out: &Manifold) -> Manifold {
    let mut runs: Vec<Manifold> = Vec::new();
    let pitch = 4.6;
    let xs = linspace(-hp * 1.5, hp * 1.5, 121).collect::<Vec<_>>();
    let inner = bx(-hp + 0.9, hp - 0.9, -hp + 0.9, hp - 0.9, -1.0, 10.0);
    for y0 in arange(-hp * 1.5, hp * 1.5, pitch) {
        let (a, lam, ph) = (rng.uniform(0.6, 1.2), rng.uniform(14.0, 22.0), rng.uniform(0.0, 2.0 * PI));
        let yc = xs
            .iter()
            .copied()
            .map(|x| 2.0 * PI * x)
            .map(|x| x / lam)
            .map(|x| x + ph)
            .map(|x| x.sin())
            .map(|x| a * x)
            .map(|x| y0 + x)
            .collect::<Vec<_>>();
        let mut i = rng.integers(0, 4);
        while i < (xs.len() - 3) as i64 {
            let n = rng.integers(6, 12);
            let end = (i + n).min(xs.len() as i64);
            let (sx, sy) = (xs[i as usize..end as usize].to_vec(), yc[i as usize..end as usize].to_vec());
            i += n + rng.integers(1, 3);
            let mut tiers: Vec<Manifold> = Vec::new();
            for [w, z0, h] in [[cfg.fdm_min(1.6, 2.0), SAND - 0.05, 0.3], [cfg.fdm_min(0.8, 1.1), SAND + 0.25, 0.25]] {
                let poly = [
                    sx.iter().copied().zip(sy.iter().copied()).map(|(x, y)| [x, y - w / 2.0]).collect::<Vec<_>>(),
                    sx.iter().rev().cloned().zip(sy.iter().rev().cloned()).map(|(x, y)| [x, y + w / 2.0]).collect::<Vec<_>>(),
                ]
                .concat();
                tiers.push(Manifold::extrude(&section(&poly), h).translate(0.0, 0.0, z0));
            }
            let run = union(&tiers).rotate(0.0, 0.0, 18.0);
            if (&run - &inner).is_empty() && (&run ^ keep_out).is_empty() {
                runs.push(run);
            }
        }
    }
    union(&runs)
}

/// Square sand plate (half-size hp, 45-degree top bevel) with slanting two-tier wind-ripple dashes and
/// scattered pebbles, all kept off keep_out (a Manifold, e.g. the building footprints).
pub fn ripple_plate(cfg: &Cfg, hp: f64, rng: &mut Rng, keep_out: &Manifold, pebbles: f64) -> Manifold {
    let plate = bevel_plate(-hp, hp, -hp, hp, SAND, 0.6);
    let parts = vec![plate, dash_ripples(cfg, hp, rng, keep_out)];
    let mut peb: Vec<Manifold> = Vec::new();
    for _ in 0..200 {
        let [x, y] = [rng.uniform(-hp + 2.0, hp - 2.0), rng.uniform(-hp + 2.0, hp - 2.0)];
        let p = sphere(1.0, cfg.seg(12)).scale(rng.uniform(0.8, 1.4), rng.uniform(0.7, 1.1), 0.5).translate(x, y, SAND);
        if (&p ^ keep_out).is_empty() {
            peb.push(p);
        }
        if (peb.len() as f64) >= pebbles {
            break;
        }
    }
    union(&[parts, peb].concat())
}

/// Plate (half-sizes hx, hy; top at MOSS) with moss tufts and (resin) fallen leaves, kept off the discs
/// keep_out [(x, y, r)] and boxes keep_box [(x0, x1, y0, y1)]. n_tuft, n_leaf: how many to place, in at most
/// `tries` attempts (for tufts and for leaves); r_tuft: largest tuft radius; leaf_clear: clearance radius of a leaf;
/// leaf_size: its half length and half width.
pub fn moss_plate(
    cfg: &Cfg,
    hx: f64,
    hy: f64,
    rng: &mut Rng,
    keep_out: &[[f64; 3]],
    keep_box: &[[f64; 4]],
    n_tuft: f64,
    n_leaf: f64,
    tries: [f64; 2],
    r_tuft: f64,
    leaf_clear: f64,
    leaf_size: [f64; 2],
) -> Manifold {
    let plate = bevel_plate(-hx, hx, -hy, hy, MOSS, 0.6);
    let free = |x: f64, y: f64, r: f64| -> bool {
        keep_out.iter().copied().all(|[a, b, c]| (x - a).hypot(y - b) > c + r)
            && keep_box.iter().copied().all(|[x0, x1, y0, y1]| !((x0 - r < x && x < x1 + r) && (y0 - r < y && y < y1 + r)))
            && x.abs() < hx - r - 0.8
            && y.abs() < hy - r - 0.8
    };
    let [try_tuft, try_leaf] = tries;
    let (mut tufts, mut leaves) = (Vec::new(), Vec::new());
    for _ in 0..try_tuft as i64 {
        let (x, y) = (rng.uniform(-hx, hx), rng.uniform(-hy, hy));
        let r = rng.uniform(1.0, r_tuft);
        if free(x, y, r) {
            tufts.push(sphere(r, cfg.seg(16)).scale(1.0, 1.0, 0.45).translate(x, y, MOSS - 0.1));
        }
        if (tufts.len() as f64) >= n_tuft {
            break;
        }
    }
    if !cfg.fdm {
        for _ in 0..try_leaf as i64 {
            let (x, y) = (rng.uniform(-hx, hx), rng.uniform(-hy, hy));
            if free(x, y, leaf_clear) {
                let a = rng.uniform(0.0, 180.0);
                leaves.push(sphere(1.0, cfg.seg(16)).scale(leaf_size[0], leaf_size[1], 0.35).rotate(0.0, 0.0, a).translate(
                    x,
                    y,
                    MOSS - 0.05,
                ));
            }
            if (leaves.len() as f64) >= n_leaf {
                break;
            }
        }
    }
    union(&[vec![plate], tufts, leaves].concat())
}

/// Snow surface.
pub const SNOW: f64 = 2.0;

/// Snow plate of half-size hp (z 0..SNOW; hy: half-size along Y if not square) with low drifts, wind-carved ridges and
/// snow-capped boulders, all kept off `keep_out`.
pub fn snow_plate(cfg: &Cfg, hp: f64, rng: &mut Rng, keep_out: &Manifold, drifts: i64, rocks: i64, hy: Option<f64>) -> Manifold {
    let (hx, hy) = (hp, hy.unwrap_or(hp));
    let mut parts = vec![bevel_plate(-hx, hx, -hy, hy, SNOW, 0.6)];
    let free = |m: &Manifold| (m ^ keep_out).is_empty();
    for _ in 0..drifts {
        let (a, b, c) = (rng.uniform(4.0, 7.0), rng.uniform(2.5, 4.0), rng.uniform(0.8, 1.4));
        for _ in 0..100 {
            let x = rng.uniform(-hx + 0.8 + a, hx - 0.8 - a);
            let y = rng.uniform(-hy + 0.8 + a, hy - 0.8 - a);
            let turn = rng.uniform(0.0, 180.0);
            let m = sphere(1.0, cfg.seg(32)).scale(a, b, c).rotate(0.0, 0.0, turn).translate(x, y, SNOW - 0.2);
            if free(&m) {
                parts.push(m);
                break;
            }
        }
    }
    let wind = rng.uniform(0.0, 180.0);
    let w = cfg.fdm_min(0.8, 1.0);
    let e = sphere(1.0, cfg.seg(12)).scale(w / 2.0, w / 2.0, cfg.pick(0.4, 0.9));
    let mut left = rng.integers(6, 11);
    for _ in 0..left * 6 {
        if left <= 0 {
            break;
        }
        let l = rng.uniform(3.0, 6.0);
        let (x, y) = (rng.uniform(-hx + 3.0, hx - 3.0), rng.uniform(-hy + 3.0, hy - 3.0));
        let ang = (wind + rng.uniform(-15.0, 15.0)).to_radians();
        let (dx, dy) = (ang.cos() * (l / 2.0 - w / 2.0), ang.sin() * (l / 2.0 - w / 2.0));
        let r = hull(&[e.translate(x - dx, y - dy, SNOW - 0.1), e.translate(x + dx, y + dy, SNOW - 0.1)]);
        if free(&r) {
            parts.push(r);
            left -= 1;
        }
    }
    let mut placed = 0;
    for _ in 0..rocks * 60 {
        if placed >= rocks {
            break;
        }
        let r = rng.uniform(1.6, 2.4);
        let (x, y) = (rng.uniform(-hx + 4.0, hx - 4.0), rng.uniform(-hy + 4.0, hy - 4.0));
        let rock = plate_boulder(cfg, x, y, r, SNOW, rng);
        if rock.is_empty() || !free(&rock) {
            continue;
        }
        parts.push(rock);
        parts.push(sphere(1.0, cfg.seg(20)).scale(r * 0.7, r * 0.7, r * 0.4 * 0.7).translate(x, y, SNOW + r * 0.35));
        placed += 1;
    }
    union(&parts)
}
