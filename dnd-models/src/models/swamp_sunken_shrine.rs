//! Sunken Shrine (2x2, one print): a ruined two-tier stone shrine platform tipped into the
//! swamp, its front-left corner under the water. On the upper tier, a gateway of two tall pillars
//! carries a cracked lintel; four more pillars stand round it, three broken off at jagged tops and
//! each leaning its own way. An original idol sits on a pedestal in the middle: a squat hooded
//! figure with three eyes and a crest of horns, holding a bowl in its lap. Vines spiral up the
//! pillars and hang from the lintel; moss cushions the tops, steps and the idol. A fallen pillar
//! lies in two drums half-sunk in the water, stepping stones lead in from the front-right corner,
//! and reeds and lily pads grow round the ruin. Piece: base.
//!
//! Detail pass (#2812): a goblin has dressed up as its god, with a crown of five horns and a third eye, and kneels before the
//! idol to offer it a dead possum on a lily pad. The possum is only playing dead: on the side the goblin cannot see, one eye is
//! open. One of its young sits in the idol's bowl, where the earlier offerings went, another clings to the goblin's back, and
//! the gnawed apple cores show that this has worked before.
use crate::geom::{V3, basis, rot, v};
use crate::kits::folk::{Local, two_bone};
use crate::kits::goblin::{Mood, head_ears};
use crate::kits::swamp::{WATER, lily_pad, reeds, water_plate};
use crate::kits::village::{G, arange, at, bx, cone, cyl, cyl_x, cylinder, diff, rod, solid, sphere, union};
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Op, Ring, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Top of the upper tier, in the frame of the shrine.
const TIER: f64 = 7.0;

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
    let zt = TIER;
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
    shrine.push(placed_idol(cfg));
    shrine.push(moss(cfg, -2.6, -2.6, zt + 8.6, 1.2, &mut rng, 3));
    shrine.extend([worshipper(cfg), bowl_thief(cfg), cores(cfg)].map(|o| sculpted(cfg, &o)));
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
/// bowl in its lap and crossed legs.
fn idol(cfg: &Cfg) -> Manifold {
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
    diff(&union(&[vec![ped, body, head, hood, bowl], legs, eyes, horns, arms].concat()), &[mouth])
}

/// The idol where it stands on the upper tier.
fn placed_idol(cfg: &Cfg) -> Manifold {
    idol(cfg).rotate(0.0, 0.0, 4.0).translate(0.0, -3.0, TIER)
}

// ---------------------------------------------------------------- the offering (frame of the shrine, before it is tipped)

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// Head of a possum, 2.5 wide at scale 1, its origin in the middle of the skull: a long pointed snout, big round ears.
/// open: whether the eye at x < 0 and the one at x > 0 are open.
fn possum_head(cfg: &Cfg, h: &Local, open: [bool; 2]) -> Vec<Op> {
    // sizes that must not shrink with the head
    let least = |r: f64, fdm: f64| r.max(cfg.pick(0.2, fdm) / h.s);
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.25, 1.2, 1.1]), 0.2),
        add(h.cone([0.0, -0.6, -0.15], [0.0, -2.2, -0.45], 0.85, 0.4), 0.2),
        add(h.sphere([0.0, -2.5, -0.38], least(0.36, 0.34)), 0.04),
    ];
    for (s, open) in [(-1.0, open[0]), (1.0, open[1])] {
        o.push(add(h.ell_r([1.0 * s, 0.3, 1.15], [0.72, least(0.36, 0.45), 0.76], rot(0.0, 24.0 * s, 0.0)), 0.1));
        if !cfg.fdm {
            o.push(sub(h.ell_r([1.05 * s, -0.12, 1.25], [0.42, 0.2, 0.45], rot(0.0, 24.0 * s, 0.0)), 0.05));
        }
        if open {
            o.push(add(h.sphere([0.62 * s, -0.95, 0.35], least(0.36, 0.34)), 0.03));
        } else {
            // lid pressed shut over a fold
            o.push(add(h.ell([0.62 * s, -0.88, 0.32], [0.42, 0.34, 0.32]), 0.08));
            if !cfg.fdm {
                o.push(sub(h.vine(&[[0.3 * s, -1.3, 0.22], [0.65 * s, -1.27, 0.1], [1.0 * s, -1.0, 0.25]], &[0.12; 3]), 0.03));
            }
        }
    }
    o
}

/// Bare tail through these points of k, from the thick to the thin end.
fn bare_tail(cfg: &Cfg, k: &Local, points: &[[f64; 3]], r: f64) -> Op {
    let n = points.len() as f64 - 1.0;
    let radii: Vec<f64> = (0..points.len()).map(|i| cfg.r_haft(r * (1.0 - 0.25 * i as f64 / n)) / k.s).collect();
    add(k.vine(points, &radii), 0.12)
}

/// Height of the lily pad's hollow above the tier, and its distance in front of the goblin, in the goblin's frame.
const PAD: V3 = v(0.0, -5.2, 5.1);

/// The goblin's frame: it kneels to the right of the idol's axis and faces -X; x is its left, toward the front of the shrine.
fn goblin_frame() -> Local {
    Local::new(v(4.0, -11.2, TIER), rot(0.0, 0.0, -90.0), 0.9)
}

/// The goblin with the lily pad, the possum on it and the young one on its back: one body, on its knees on the upper tier.
fn worshipper(cfg: &Cfg) -> Vec<Op> {
    let k = goblin_frame();
    let mut o = vec![
        // hips on the heels, belly, chest
        add(k.ell([0.0, 0.4, 2.5], [1.7, 1.45, 1.3]), 0.1),
        add(k.ell([0.0, -0.1, 3.9], [1.8, 1.75, 1.5]), 0.5),
        add(k.ell_r([0.0, -0.05, 5.8], [2.0, 1.45, 1.7], rot(9.0, 0.0, 0.0)), 0.5),
        add(k.cone([0.0, -0.1, 6.9], [0.0, -0.7, 8.9], 0.95, 0.9), 0.2),
        // belt
        add(Ring(k.p(0.0, 0.2, 3.0), k.dir(0.0, 0.0, 1.0), 1.55, cfg.pick(0.34, 0.5)), 0.05),
    ];
    for s in [-1.0, 1.0] {
        let (hip, knee, ankle, toes) = ([0.9 * s, 0.3, 2.2], [1.3 * s, -2.4, 0.75], [1.05 * s, 1.9, 0.4], [1.0 * s, 3.1, 0.35]);
        o.push(add(k.cone(hip, knee, 1.1, 0.85), 0.25));
        o.push(add(k.cone(knee, ankle, 0.8, 0.6), 0.12));
        o.push(add(k.cone(ankle, toes, 0.58, 0.5), 0.12));
        // hand under the rim of the pad, the fingers up its side, the thumb on top
        let rim = |deg: f64, r: f64, z: f64| {
            let (sin, cos) = deg.to_radians().sin_cos();
            k.p(PAD[0] + s * r * sin, PAD[1] + r * cos, PAD[2] + z)
        };
        let palm = rim(42.0, 2.75, -0.85);
        let shoulder = k.p(1.75 * s, -0.1, 6.6);
        let (elbow, wrist) = two_bone(shoulder, palm, 2.2, 2.0, k.dir(s, 0.5, -0.8));
        o.push(add(Cone(shoulder, elbow, 0.85, 0.62), 0.25));
        o.push(add(Cone(elbow, wrist, 0.62, cfg.r_haft(0.5)), 0.1));
        o.push(add(crate::sdf::Sphere(palm, 0.68), 0.15));
        let finger = cfg.r_feature(0.34);
        for deg in cfg.choose(vec![50.0, 63.0, 76.0], vec![50.0, 72.0]) {
            o.push(add(Cone(palm, rim(deg, 3.0, -0.75), finger, finger), 0.08));
            o.push(add(Cone(rim(deg, 3.0, -0.75), rim(deg, 3.3, 0.25), finger, finger), 0.06));
        }
        o.push(add(Cone(palm, rim(30.0, 3.3, 0.0), finger, finger), 0.08));
        o.push(add(Cone(rim(30.0, 3.3, 0.0), rim(34.0, 2.75, 0.55), finger, finger), 0.06));
    }

    // it looks up to its god, a little toward the viewer
    let h = Local::new(k.p(0.0, -0.8, 10.0), k.r * rot(-10.0, 0.0, 26.0), 0.82);
    o.extend(head_ears(cfg, &h, Mood::Grin, [[3.7, 1.3, 0.5]; 2]));
    // the costume: five horns on a headband, and the third eye
    o.push(add(Ring(h.p(0.0, 0.25, 1.3), h.dir(0.0, 0.0, 1.0), 1.75 * h.s, cfg.pick(0.3, 0.42)), 0.05));
    for deg in [-60.0_f64, -30.0, 0.0, 30.0, 60.0] {
        let (s, c) = deg.to_radians().sin_cos();
        o.push(add(h.cone([1.55 * s, 0.25, 0.5 + 1.45 * c], [2.75 * s, 0.25, 0.5 + 2.75 * c], 0.5, cfg.pick(0.34, 0.5)), 0.05));
    }
    o.push(add(h.sphere([0.0, -1.7, 1.45], 0.55), 0.04));

    // the lily pad with its rim turned up
    let (low, r) = (cfg.pick(-0.85, -1.0), 3.1);
    let z = |z: f64| [PAD[0], PAD[1], PAD[2] + z];
    o.push(add(k.disc(z(low), z(0.45), r - 0.5, r, 0.15), 0.06));
    o.push(sub(k.disc(z(0.0), z(1.2), r - cfg.pick(1.0, 1.35), r - cfg.pick(0.75, 1.1), 0.1), 0.05));
    o.extend(possum(cfg, &Local::new(k.at(PAD), k.r, k.s)));
    o.extend(rider(cfg, &k));
    o
}

/// The possum on its back in the frame p: its head at -Y, turned to the viewer (+X), the paws in the air.
fn possum(cfg: &Cfg, p: &Local) -> Vec<Op> {
    let mut o = vec![
        add(p.ell([0.0, 0.3, 0.85], [1.3, 1.95, 1.15]), 0.05),
        add(p.ell([0.0, -1.2, 0.9], [1.05, 1.1, 1.0]), 0.3),
        add(p.cone([0.0, -1.6, 0.95], [0.1, -2.8, 1.15], 0.9, 0.85), 0.25),
        // over the rim and down
        bare_tail(
            cfg,
            p,
            &[[0.0, 1.8, 0.7], [1.2, 1.9, 0.7], [2.2, 0.9, 0.7], [3.0, -0.2, 0.72], [3.5, -0.4, 0.0], [3.55, -0.6, -1.1], [3.2, -1.1, -1.9]],
            0.45,
        ),
    ];
    let leg = cfg.r_haft(0.42) / p.s;
    for s in [-1.0, 1.0] {
        for (root, bend, paw) in [
            ([0.7 * s, -1.0, 1.4], [0.95 * s, -0.8, 2.65], [0.95 * s, -1.75, 2.75]),
            ([0.8 * s, 1.0, 1.3], [1.25 * s, 1.35, 2.55], [1.3 * s, 0.45, 2.8]),
        ] {
            o.push(add(p.cone(root, bend, 0.6, leg), 0.2));
            o.push(add(p.cone(bend, paw, leg, leg), 0.08));
            o.push(add(p.sphere(paw, leg + 0.1), 0.08));
        }
    }
    // face to the viewer, crown away from the body: the head's +X points up, and that eye is open
    let h = Local::new(p.p(0.1, -3.3, 1.25), basis(p.dir(0.0, -1.0, 0.1), p.dir(-1.0, 0.15, -0.1)), p.s);
    o.extend(possum_head(cfg, &h, [false, true]));
    if !cfg.fdm {
        o.push(sub(h.vine(&[[-0.62, -1.3, -0.62], [-0.45, -2.0, -0.72], [0.0, -2.3, -0.8], [0.45, -2.0, -0.72], [0.62, -1.3, -0.62]], &[0.12; 5]), 0.03));
    }
    // the tongue hangs out
    let t = cfg.r_haft(0.36) / p.s;
    o.push(add(h.vine(&[[0.0, -1.75, -0.65], [-0.5, -1.95, -0.95], [-1.3, -2.0, -1.0]], &[t, 1.15 * t, 1.25 * t]), 0.05));
    o
}

/// The young one on the goblin's back (frame of the goblin), holding on with all four and looking round to the viewer.
fn rider(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = vec![
        add(k.ell_r([0.3, 1.95, 5.2], [0.95, 0.85, 1.45], rot(-8.0, 0.0, 0.0)), 0.06),
        bare_tail(cfg, k, &[[0.3, 2.3, 4.1], [0.6, 2.7, 3.2], [1.2, 2.3, 2.6], [1.7, 1.3, 2.7]], 0.4),
    ];
    let leg = cfg.r_haft(0.4) / k.s;
    for (from, to) in [([1.0, 1.7, 6.0], [1.75, 0.6, 6.5]), ([-0.4, 1.7, 6.0], [-1.2, 0.8, 6.6]), ([1.0, 1.7, 4.6], [1.75, 0.6, 4.1])] {
        o.push(add(k.cone(from, to, leg, leg), 0.1));
        o.push(add(k.sphere(to, leg + 0.08), 0.06));
    }
    o.extend(possum_head(cfg, &Local::new(k.p(0.5, 2.15, 7.1), k.r * rot(0.0, 0.0, 65.0), 0.66), [true; 2]));
    o
}

/// The young one in the idol's bowl: only its head and paws look out, the tail hangs over the rim.
fn bowl_thief(cfg: &Cfg) -> Vec<Op> {
    // the idol's own frame: the rim of the bowl is at z = 7.2, 1.7 from (0, -2.6)
    let k = Local::new(v(0.0, -3.0, TIER), rot(0.0, 0.0, 4.0), 1.0);
    let mut o = vec![
        add(k.cone([0.0, -2.65, 6.95], [0.0, -2.8, 7.7], 0.85, 0.7), 0.0),
        bare_tail(cfg, &k, &[[0.3, -3.1, 7.0], [0.75, -3.9, 7.4], [1.0, -4.25, 6.9], [1.05, -4.1, 6.0], [1.25, -3.6, 5.2]], 0.4),
    ];
    let leg = cfg.r_haft(0.4);
    for (from, to) in [([-0.5, -3.0, 7.2], [-0.85, -3.85, 7.3]), ([0.4, -3.0, 7.2], [0.15, -4.0, 7.3])] {
        o.push(add(k.cone(from, to, leg, leg), 0.1));
        o.push(add(k.sphere(to, leg + 0.1), 0.06));
    }
    o.extend(possum_head(cfg, &Local::new(k.p(0.0, -2.95, 8.15), k.r * rot(6.0, 0.0, -14.0), 0.66), [true; 2]));
    o
}

/// Where the apple cores lie: middle and direction in degrees.
const CORES: [[f64; 3]; 3] = [[-5.4, -9.6, 20.0], [-6.0, -12.4, 105.0], [-3.6, -12.9, -30.0]];

fn cores(cfg: &Cfg) -> Vec<Op> {
    let waist = cfg.r_haft(0.4);
    CORES
        .iter()
        .flat_map(|&[x, y, deg]| {
            let k = Local::new(v(x, y, TIER + 0.4), rot(0.0, 0.0, deg), 1.0);
            let end = |y: f64| add(k.ell([0.0, y, 0.0], [0.72, 0.42, 0.66]), 0.12);
            let stalk = add(k.cone([0.0, 0.9, 0.1], [0.2, 1.6, 0.25], cfg.r_feature(0.25), cfg.r_feature(0.22)), 0.05);
            [add(k.cone([0.0, -0.75, 0.0], [0.0, 0.75, 0.0], waist, waist), 0.0), end(-0.75), end(0.75), stalk]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn bodies(m: &Manifold) -> usize {
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// The goblin, its offering and the young possum on its back are one body that kneels on the tier, clear of the idol and of
    /// the pillar behind it; the other young one is rooted in the bowl and leaves the face of the idol free.
    #[test]
    fn the_offering_is_alive() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let god = placed_idol(cfg);
            let [goblin, thief, eaten] = [worshipper(cfg), bowl_thief(cfg), cores(cfg)].map(|o| sculpted(cfg, &o));

            assert_eq!(bodies(&goblin), 1, "goblin, fdm {fdm}");
            assert!((&goblin ^ &god).is_empty(), "goblin at the idol, fdm {fdm}");
            let post = pillar(cfg, 1.8, 11.0, &mut Rng::new(1), true, true).rotate(-8.0, 5.0, 0.0).translate(10.5, -9.5, TIER);
            assert!((&goblin ^ &post).is_empty(), "goblin at the pillar, fdm {fdm}");
            let e = bounds(&goblin);
            assert!(e[2] > TIER - 0.5 && e[2] < TIER - 0.03 && e[5] < TIER + 14.0, "goblin {e:?}, fdm {fdm}");
            let feet = bounds(&(&goblin ^ &bx(-30.0, 30.0, -30.0, 30.0, 0.0, TIER)));
            assert!(feet[0] > -14.0 && feet[1] > -14.0 && feet[3] < 14.0, "knees {feet:?}, fdm {fdm}");

            assert_eq!(bodies(&thief), 1, "bowl, fdm {fdm}");
            assert!((&thief ^ &god).volume() > 0.5 && bodies(&(&thief + &god)) == 1, "in the bowl, fdm {fdm}");
            assert!(bounds(&thief)[5] < TIER + 10.1, "mouth of the idol, fdm {fdm}");

            assert_eq!(bodies(&eaten), CORES.len(), "cores, fdm {fdm}");
            assert!(bounds(&eaten)[2] < TIER - 0.1 && (&eaten ^ &god).is_empty(), "cores, fdm {fdm}");
        }
    }
}
