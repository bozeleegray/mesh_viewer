//! Sunken Shrine (2x2, one print): a ruined two-tier stone shrine platform tipped into the
//! swamp, its front-left corner under the water. On the upper tier, a gateway of two tall pillars
//! carries a cracked lintel; four more pillars stand round it, three broken off at jagged tops and
//! each leaning its own way. An original idol sits on a pedestal in the middle: a squat hooded
//! figure with three eyes and a crest of horns, holding a bowl in its lap. Vines spiral up the
//! pillars and hang from the lintel; moss cushions the tops, steps and the idol. A fallen pillar
//! lies in two drums half-sunk in the water, stepping stones lead in from the front-right corner,
//! and reeds and lily pads grow round the ruin. Piece: base.
use crate::geom::{V3, v};
use crate::kits::swamp::{WATER, lily_pad, reeds, water_plate};
use crate::kits::village::{G, arange, at, bx, cone, cyl, cyl_x, cylinder, diff, rod, sphere, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 308;
    let mut rng = Rng::new(seed);
    let (hx, hy) = (G - 0.05, G - 0.05);
    let plate = water_plate(cfg, 2.0, 2.0, &mut rng, &[], None, &[]);
    // shrine in its own frame (centre at the origin, platform top at z = 7)
    let s = 36.0;
    let lower = bx(-s / 2.0, s / 2.0, -s / 2.0, s / 2.0, -9.0, 4.5);
    let upper = bx(-14.0, 14.0, -14.0, 14.0, 4.4, 7.0);
    let mut steps = (0..2)
        .map(|k| bx(-6.0, 6.0, -s / 2.0 - 2.2 + k as f64 * 1.1, -s / 2.0 + 0.1, -9.0, 4.5 - (2 - k) as f64 * 1.5))
        .collect::<Vec<_>>();
    steps.push(bx(-6.0, 6.0, -14.0 - 2.0, -13.9, 4.4, 5.75));
    let plat = union(&[vec![lower, upper], steps].concat());
    let mut cuts = Vec::new();
    // flagstone joints on both tiers, and chipped edges
    if !cfg.fdm {
        for [z_top, half] in [[7.0, 14.0], [4.5, s / 2.0]] {
            for v_ in arange(-half + 4.7, half - 1.0, 4.7) {
                cuts.push(bx(v_ - 0.18, v_ + 0.18, -half - 1.0, half + 1.0, z_top - 0.3, z_top + 1.0));
                cuts.push(bx(-half - 1.0, half + 1.0, v_ - 0.18, v_ + 0.18, z_top - 0.3, z_top + 1.0));
            }
        }
        for _ in 0..7 {
            let a = rng.uniform(0.0, 2.0 * PI);
            cuts.push(
                &sphere(1.3, 12).translate(s / 2.0 * a.cos() * 1.0, s / 2.0 * a.sin() * 1.0, 4.4)
                    ^ &bx(-s / 2.0 - 2.0, s / 2.0 + 2.0, -s / 2.0 - 2.0, s / 2.0 + 2.0, -20.0, 20.0),
            );
        }
    }
    let plat = diff(&plat, &cuts);
    let mut shrine = vec![plat];
    let zt = 7.0;
    // gateway: two tall pillars and a lintel, leaning together
    let mut gate = vec![
        pillar(cfg, 2.0, 24.0, &mut rng, false, true).translate(-7.5, 0.0, 0.0),
        pillar(cfg, 2.0, 24.0, &mut rng, false, true).translate(7.5, 0.0, 0.0),
    ];
    let mut lint = bx(-11.5, 11.5, -2.4, 2.4, 26.5, 29.5);
    if !cfg.fdm {
        // crack and a broken corner
        lint = diff(&lint, &[bx(1.0, 1.4, -3.0, 3.0, 26.0, 30.0).rotate(0.0, 12.0, 0.0), bx(-11.6, -9.6, -3.0, 3.0, 29.0, 30.0)]);
    }
    gate.push(lint);
    gate.push(vine(cfg, -7.5, 0.0, 2.0, 22.0, 2.0, &mut rng, 1.4, 6));
    gate.push(vine(cfg, 7.5, 0.0, 2.0, 16.0, 2.0, &mut rng, 1.0, 4));
    let rv = cfg.r_haft(0.45);
    // vines hanging from the lintel
    for [x, l] in [[-3.0, 6.0], [0.5, 9.0], [3.5, 4.5]] {
        gate.push(rod(v(x, -2.2, 27.0), v(x + 0.6, -2.4, 27.0 - l), rv, cfg.seg(24)));
        gate.push(cylinder(cfg.pick(0.7, 1.1), 1.0, 1.0, cfg.seg(16)).scale(1.4, 1.0, 1.0).rotate(90.0, 0.0, 0.0).translate(
            x + 0.6,
            -2.4,
            27.0 - l + 0.8,
        ));
    }
    gate.push(moss(cfg, -4.0, 0.0, 29.5, 2.6, &mut rng, 6));
    gate.push(moss(cfg, 9.0, 0.5, 29.5, 2.0, &mut rng, 4));
    shrine.push(union(&gate).rotate(0.0, -5.0, 0.0).translate(0.0, 8.5, zt));
    // four outer pillars: one whole, three broken, each with its own lean
    let outer = vec![
        (-10.5, -9.0, 15.0, true, [7.0, -9.0]),
        (10.5, -9.5, 11.0, true, [-8.0, 5.0]),
        (-10.5, 2.5, 19.0, false, [4.0, 10.0]),
        (10.5, 1.5, 8.5, true, [-10.0, -4.0]),
    ];
    for (x, y, h, broken, [tx, ty]) in outer.iter().copied() {
        let mut p = vec![pillar(cfg, 1.8, h, &mut rng, broken, true)];
        p.push(vine(cfg, 0.0, 0.0, 2.0, h - 2.5, 1.8, &mut rng, 0.9, 4));
        p.push(moss(cfg, 0.4, 0.2, h - (if broken { 1.6 } else { -2.6 }), 1.8, &mut rng, 4));
        shrine.push(union(&p).rotate(tx, ty, 0.0).translate(x, y, zt));
    }
    // idol on its pedestal, mossy shoulders
    let (idol_, _) = idol(cfg);
    shrine.push(idol_.rotate(0.0, 0.0, 4.0).translate(0.0, -3.0, zt));
    shrine.push(moss(cfg, -2.6, -2.6, zt + 8.6, 1.2, &mut rng, 3));
    // moss on the steps and tier edges
    for V3([mx, my, mz]) in
        [v(-3.0, -15.0, 5.7), v(12.0, -16.5, 4.5), v(-16.0, 10.0, 4.5), v(13.0, 13.0, 7.0), v(-12.5, -12.5, 7.0)]
    {
        shrine.push(moss(cfg, mx, my, mz, 2.2, &mut rng, 5));
    }
    // tip the whole ruin: front (-Y) and left (-X) sink
    let ruin = union(&shrine).rotate(8.0, -6.0, 0.0).translate(0.5, 1.5, -0.6);
    // in the water: fallen pillar drums, stepping stones, reeds, lily pads
    let fallen = vec![
        cyl_x(-19.5, WATER + 0.3, 2.0, -21.0, -14.0, cfg.seg(32)),
        cyl_x(0.0, 0.0, 2.0, 0.0, 6.0, cfg.seg(32)).rotate(0.0, 0.0, 32.0).translate(-13.0, -22.0, WATER + 0.1),
        moss(cfg, -17.5, -19.5, WATER + 2.0, 1.6, &mut rng, 4),
    ];
    let mut stones = Vec::new();
    for V3([sx, sy, sr]) in [v(21.0, -21.5, 2.4), v(17.5, -17.0, 2.1), v(20.5, -13.0, 2.2)] {
        stones.push(sphere(1.0, cfg.seg(24)).scale(sr, sr * 0.85, 1.6).rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(
            sx,
            sy,
            WATER + 0.2,
        ));
    }
    let deco = vec![
        reeds(cfg, -21.5, 20.5, 8, &mut rng, 2.4, 1.5, [7.0, 11.0]),
        reeds(cfg, 22.0, 20.0, 6, &mut rng, 2.4, 1.3, [6.0, 9.0]),
        reeds(cfg, -22.0, 1.0, 5, &mut rng, 2.4, 1.2, [5.0, 8.0]),
        lily_pad(cfg, -6.0, -22.0, 2.2, &mut rng),
        lily_pad(cfg, 8.0, -21.5, 1.8, &mut rng),
        lily_pad(cfg, 22.0, 4.0, 1.6, &mut rng),
        lily_pad(cfg, -21.0, 12.5, 2.0, &mut rng),
    ];
    let base = &union(&[vec![plate, ruin], fallen, stones, deco].concat()) ^ &bx(-hx, hx, -hy, hy, 0.0, 120.0);
    Ok(Built { pieces: vec![("base", base)], info: Vec::new() })
}

/// Vine spiralling up a pillar of radius r from z0 to z1 (pillar-local axis at cx, cy), with
/// disc leaves half set into the stone.
fn vine(cfg: &Cfg, cx: f64, cy: f64, z0: f64, z1: f64, r: f64, rng: &mut Rng, turns: f64, leaves: usize) -> Manifold {
    let rv = cfg.r_haft(0.45);
    let a0 = rng.uniform(0.0, 2.0 * PI);
    let n = ((turns * 12.0) as i64).max(6);
    let mut pts = Vec::new();
    for k in 0..n + 1 {
        let t = k as f64 / n as f64;
        let a = a0 + t * turns * 2.0 * PI;
        pts.push(v(cx + (r + 0.1) * a.cos(), cy + (r + 0.1) * a.sin(), z0 + t * (z1 - z0)));
    }
    let mut parts = pts[..pts.len() - 1]
        .iter()
        .copied()
        .zip(pts[1..].iter().copied())
        .map(|(p, q)| rod(p, q, rv, cfg.seg(12)))
        .collect::<Vec<_>>();
    parts.extend(pts[1..pts.len() - 1].iter().copied().map(|p| at(&sphere(rv, cfg.seg(12)), p)));
    let lt = cfg.pick(0.7, 1.1);
    for k in rng.sample(n as usize - 1, leaves.min(n as usize - 1)) {
        let V3([px, py, pz]) = pts[k + 1];
        let a = (py - cy).atan2(px - cx);
        let tip = rng.uniform(-40.0, 40.0);
        parts.push(
            cylinder(lt, 1.0, 1.0, cfg.seg(16))
                .scale(1.5, 1.0, 1.0)
                .translate(0.0, 0.0, -lt / 2.0)
                .rotate(tip, 80.0, 0.0)
                .rotate(0.0, 0.0, a.to_degrees())
                .translate(px + 0.6 * a.cos(), py + 0.6 * a.sin(), pz),
        );
    }
    union(&parts)
}

/// Moss cushion: a cluster of flattened lumps around (x, y) at height z.
fn moss(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, rng: &mut Rng, n: i64) -> Manifold {
    let mut parts = Vec::new();
    for _ in 0..n {
        let a = rng.uniform(0.0, 2.0 * PI);
        let dd = rng.uniform(0.0, r * 0.7);
        let rr = rng.uniform(0.6, 1.0) * r * 0.55 + 0.5;
        parts.push(sphere(1.0, cfg.seg(16)).scale(rr, rr, rr * 0.5).translate(x + dd * a.cos(), y + dd * a.sin(), z));
    }
    union(&parts)
}

/// Stone pillar standing at z = 0 on a square plinth: drums with joint grooves and chips
/// (resin); a square capital, or a jagged broken top.
fn pillar(cfg: &Cfg, r: f64, h: f64, rng: &mut Rng, broken: bool, capital: bool) -> Manifold {
    let s = cfg.seg(32);
    let plinth = bx(-r - 1.0, r + 1.0, -r - 1.0, r + 1.0, -2.0, 1.4);
    let shaft = cone(0.0, 0.0, 1.3, r, r * 0.92, h - 1.3, s);
    let mut parts = vec![plinth, shaft];
    let mut cuts = Vec::new();
    if !cfg.fdm {
        for z in arange(4.5, h - 2.0, 4.6) {
            cuts.push(&cyl(0.0, 0.0, z, r + 1.0, 0.35, s) - &cyl(0.0, 0.0, z - 1.0, r - 0.3, 3.0, s));
        }
        for _ in 0..3 {
            let a = rng.uniform(0.0, 360.0);
            let z = rng.uniform(3.0, h - 3.0);
            cuts.push(sphere(0.9, 12).translate(r + 0.35, 0.0, z).rotate(0.0, 0.0, a));
        }
    }
    if broken {
        let a = rng.uniform(0.0, 360.0);
        cuts.push(
            bx(-10.0, 10.0, -10.0, 10.0, 0.0, 10.0).rotate(rng.uniform(20.0, 32.0), 0.0, 0.0).rotate(0.0, 0.0, a).translate(
                0.0,
                0.0,
                h - 1.6,
            ),
        );
        for _ in 0..2 {
            let b = rng.uniform(0.0, 2.0 * PI);
            cuts.push(sphere(1.1, 12).translate(r * 0.6 * b.cos(), r * 0.6 * b.sin(), h - 2.2));
        }
    } else if capital {
        parts.push(cone(0.0, 0.0, h - 0.01, r * 0.92, r + 0.9, 1.0, s));
        parts.push(bx(-r - 1.3, r + 1.3, -r - 1.3, r + 1.3, h + 0.99, h + 2.6));
    }
    diff(&union(&parts), &cuts)
}

/// Original idol, standing at z = 0 on its pedestal: a squat seated figure with a broad hooded
/// head, three round eyes, a wide grooved mouth, a crest of five stubby horns, arms folded round a
/// bowl in its lap and crossed legs. Returns (idol, top_z).
fn idol(cfg: &Cfg) -> (Manifold, f64) {
    let s = cfg.seg(32);
    let ped = if !cfg.fdm {
        &bx(-3.6, 3.6, -3.6, 3.6, -2.0, 2.4) - &bx(-4.0, 4.0, -4.0, -3.3, 0.9, 1.25)
    } else {
        bx(-3.6, 3.6, -3.6, 3.6, -2.0, 2.4)
    };
    let ped = union(&[ped.clone(), bx(-4.2, 4.2, -4.2, 4.2, 2.3, 3.2)]);
    let z0 = 3.1;
    let body = &sphere(1.0, s).scale(3.0, 2.5, 3.6).translate(0.0, 0.3, z0 + 3.2) ^ &bx(-5.0, 5.0, -5.0, 5.0, z0, z0 + 10.0);
    let legs = [-1.0, 1.0]
        .into_iter()
        .map(|sg| sphere(1.0, s).scale(2.4, 1.5, 1.2).rotate(0.0, 0.0, sg * 20.0).translate(sg * 1.5, -1.6, z0 + 1.1))
        .collect::<Vec<_>>();
    let head = sphere(1.0, s).scale(2.6, 2.3, 2.3).translate(0.0, -0.4, z0 + 8.2);
    let hood = &(&sphere(1.0, s).scale(3.1, 2.7, 2.7).translate(0.0, 0.4, z0 + 8.4)
        - &sphere(1.0, s).scale(2.7, 2.6, 2.4).translate(0.0, -1.0, z0 + 8.1))
        ^ &bx(-5.0, 5.0, -1.2, 5.0, z0 + 5.5, z0 + 12.0);
    let eyes = [[-1.1, z0 + 8.5], [1.1, z0 + 8.5], [0.0, z0 + 9.6]]
        .into_iter()
        .map(|[ex, ez]| sphere(0.62, cfg.seg(16)).translate(ex, -2.45, ez))
        .collect::<Vec<_>>();
    let mouth = bx(-1.3, 1.3, -4.0, -1.6, z0 + 7.0, z0 + 7.4);
    let mut horns = Vec::new();
    for k in 0..5 {
        let a = (-60.0 + (30 * k) as f64).to_radians();
        let (bx_, bz) = (2.2 * a.sin(), z0 + 8.4 + 2.0 * a.cos());
        horns.push(
            cone(0.0, 0.0, 0.0, 0.75, cfg.pick(0.35, 0.5), 2.0, cfg.seg(16))
                .rotate(0.0, a.to_degrees() * 0.8, 0.0)
                .translate(bx_, 0.6, bz),
        );
    }
    let ar = cfg.pick(0.75, 0.8);
    let mut arms = Vec::new();
    for sg in [-1.0, 1.0] {
        let sh = v(sg * 2.5, -0.4, z0 + 5.8);
        let el = v(sg * 2.7, -1.6, z0 + 3.6);
        let hd = v(sg * 1.0, -2.5, z0 + 3.4);
        arms.extend([rod(sh, el, ar, cfg.seg(24)), rod(el, hd, ar, cfg.seg(24)), at(&sphere(ar, cfg.seg(16)), el)]);
    }
    let bw = cfg.pick(0.7, 1.0);
    let bowl = &cone(0.0, -2.6, z0 + 2.9, 1.2, 1.7, 1.2, s) - &cyl(0.0, -2.6, z0 + 3.5, 1.7 - bw, 2.0, s);
    let idol = diff(&union(&[vec![ped, body, head, hood, bowl], legs, eyes, horns, arms].concat()), &[mouth]);
    (idol, z0 + 12.0)
}
