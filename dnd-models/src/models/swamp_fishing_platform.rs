//! Fishing Platform (2x2): a plank platform on six braced log piles over open water. A crocodile broke through the
//! stake-and-wattle weir for the fish, and its snout is stuck in the wicker trap: it paws at the trap, while a heron
//! stands on its back and pulls the fish out between the withies. The platform (separate print) carries a small A-frame
//! reed shelter with a woven back wall and a coil of rope, a basket (FDM: a jar) and a jar inside; a drying rack with a hanging net
//! piled on the deck and the fishing pole leaned on it; three upright wicker fish traps; a cutting block with its knife; a
//! fish spear; and a pole handrail on the side and back with fish drying on it. An otter is head first in the fish basket,
//! another one stands at the edge with a fish in its paws and watches the crocodile. In the water (base print) a pole
//! ladder climbs to the open front; a punt is moored alongside, a third otter lying in it with a fish on its belly; a mud
//! bank with reeds fills the back corner. Pieces: base, platform.
use crate::geom::{M3, V3, v};
use crate::kits::coast::{at_dir, egg};
use crate::kits::swamp::{
    WATER, a_frame, basket, coil, cross_brace, footing, handrail, jar, lily_pad, net, plank_platform, punt, reeds, round_pile,
    trap, water_plate,
};
use crate::kits::undead::spline;
use crate::kits::village::{G, arange, at, bx, chain, cone, cyl, diff, hull, place, rod, sphere, union};
use crate::kits::village_props::ladder;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Fish lying on its side in the XY plane, its nose towards +X, `l` long, its middle at the origin.
fn fish(cfg: &Cfg, l: f64) -> Manifold {
    let ft = cfg.pick(0.4, 0.55);
    let e = |x: f64, y: f64, a: f64, b: f64, c: f64| egg(cfg, v(x, y, 0.0), v(a, b, c));
    let (nose, root, end) = (l / 2.0 - 0.6, -0.27 * l, -l / 2.0 + ft);
    union(&[
        hull(&[e(nose, 0.0, 0.6, 0.5, ft), e(0.12 * l, 0.0, 0.2 * l, 0.19 * l, 0.75), e(root, 0.0, ft, ft, ft)]),
        hull(&[e(root, 0.0, ft, ft, ft), e(end, 0.17 * l, ft, ft, ft), e(end, -0.17 * l, ft, ft, ft)]),
    ])
}

/// Middle line of the crocodile from the tip of the tail to the neck, with its half width and half height.
const CROC: [([f64; 3], f64, f64); 8] = [
    ([22.6, -13.6, 2.7], 0.55, 0.8),
    ([23.2, -17.0, 2.8], 0.9, 1.3),
    ([20.4, -20.2, 2.8], 1.3, 1.5),
    ([16.4, -20.8, 2.8], 1.8, 1.6),
    ([12.6, -20.2, 2.8], 2.4, 1.8),
    ([8.4, -19.2, 2.9], 2.9, 2.1),
    ([4.0, -18.7, 3.1], 2.5, 1.9),
    ([1.2, -18.6, 4.0], 1.9, 1.6),
];
/// Back of the crocodile's skull, and the direction of its snout.
const SKULL: V3 = V3([-0.3, -18.6, 5.3]);
const SNOUT: V3 = V3([-0.80, -0.08, 0.59]);
/// Where the trap begins on the snout, and its length.
const TRAP: (f64, f64) = (3.4, 8.5);

/// Head of the crocodile, the back of the skull at the origin, the snout along +X, with the trap on it.
fn croc_head(cfg: &Cfg) -> Manifold {
    let e = |x: f64, y: f64, z: f64, r: [f64; 3]| egg(cfg, v(x, y, z), V3(r));
    let mut jaws = union(&[
        hull(&[e(0.0, 0.0, 0.0, [1.6, 1.9, 1.35]), e(1.8, 0.0, 0.2, [1.1, 1.5, 0.95])]),
        hull(&[e(1.8, 0.0, 0.2, [1.1, 1.5, 0.95]), e(5.2, 0.0, 0.1, [1.0, 1.1, 0.7])]),
        hull(&[e(0.0, 0.0, -0.7, [1.4, 1.75, 0.8]), e(5.2, 0.0, -0.7, [1.0, 1.05, 0.6])]),
    ]);
    if !cfg.fdm {
        // the line of the mouth, with the teeth of both jaws across it
        let slit = &bx(0.6, 6.0, -3.0, 3.0, -0.52, -0.22) - &bx(0.0, 7.0, -0.95, 0.95, -1.0, 1.0);
        jaws = &jaws - &slit;
    }
    let mut parts = vec![jaws];
    for s in [-1.0, 1.0] {
        let eye = e(0.7, s * 1.05, 1.15, [0.85, 0.65, 0.75]);
        // slit pupil on the outside
        let slit = bx(0.75, 1.0, -3.0, 3.0, 1.05, 1.75);
        let slit = &slit - &bx(0.0, 2.0, -1.5, 1.5, 0.0, 3.0);
        parts.push(if cfg.fdm { eye } else { &eye - &slit });
        if !cfg.fdm {
            for (k, x) in [1.3, 2.0, 2.7].into_iter().enumerate() {
                let y = s * (1.52 - 0.12 * k as f64);
                parts.push(hull(&[e(x, y, 0.0, [0.3, 0.25, 0.25]), e(x, y, -0.75, [0.12, 0.15, 0.12])]));
            }
        }
    }
    let (x, l) = TRAP;
    let mut wicker = trap(cfg, 0.0, 0.0, 0.0, l, 2.6, 1.0, None);
    if !cfg.fdm {
        // the rim of the trap stands clear of the jaws
        wicker = &wicker - &cone(0.0, 0.0, -0.5, 1.95, 1.7, 1.7, cfg.seg(24));
    }
    parts.push(wicker.rotate(0.0, 90.0, 0.0).translate(x, 0.0, -0.2));
    // fish tails between the withies
    let tail = fish(cfg, 4.6).rotate(0.0, 90.0, 0.0);
    parts.push(tail.rotate(-68.0, 0.0, 0.0).translate(x + 3.2, 2.0, 0.6));
    parts.push(tail.rotate(75.0, 0.0, 0.0).translate(x + 5.4, -1.8, 0.2));
    union(&parts)
}

/// Leg of the crocodile through `p` (shoulder, elbow, foot), its toes towards `toes`, spread along `across`.
fn croc_leg(cfg: &Cfg, p: [V3; 3], toes: V3, across: V3) -> Manifold {
    let mut parts = vec![chain(&p, &[1.15, 0.85, 0.65], cfg.seg(16))];
    let r = cfg.pick(0.32, 0.5);
    let spread: &[f64] = cfg.choose(&[-0.75, -0.25, 0.25, 0.75], &[-0.7, 0.7]);
    for a in spread.iter().copied() {
        parts.push(chain(&[p[2], p[2] + (toes.unit() + across * a).unit() * 1.6], &[0.45_f64.max(r), r], cfg.seg(12)));
    }
    union(&parts)
}

/// The crocodile in the water in front of the platform, its head raised, with the trap stuck on its snout.
fn crocodile(cfg: &Cfg) -> Manifold {
    let line = spline(&CROC.map(|(p, _, _)| V3(p)), 4);
    let size = spline(&CROC.map(|(_, w, h)| v(w, h, 0.0)), 4);
    let ball = |i: usize| egg(cfg, line[i], v(size[i][0], size[i][0], size[i][1]));
    let mut parts = (1..line.len()).map(|i| hull(&[ball(i - 1), ball(i)])).collect::<Vec<_>>();
    let head = M3([SNOUT.unit(), v(0.0, 0.0, 1.0).cross(SNOUT).unit(), SNOUT.cross(v(0.0, 0.0, 1.0).cross(SNOUT)).unit()]);
    parts.push(hull(&[ball(line.len() - 1), egg(cfg, SKULL, v(1.5, 1.75, 1.4))]));
    parts.push(place(&croc_head(cfg), head, SKULL));
    // keeled scutes: a crest on the tail, four rows on the back (two on FDM)
    let (rb, rt, h) = cfg.choose((0.5, 0.14, 0.75), (0.8, 0.5, 0.8));
    let rows: &[f64] = cfg.choose(&[-0.62, -0.22, 0.22, 0.62], &[-0.4, 0.4]);
    for i in (1..line.len() - 1).step_by(cfg.choose(1, 2)) {
        let t = line[i + 1] - line[i - 1];
        let side = v(-t[1], t[0], 0.0).unit();
        let deg = t[1].atan2(t[0]).to_degrees();
        let scute = cone(0.0, 0.0, -0.4, rb, rt, h + 0.4, cfg.seg(12)).scale(1.35, 0.8, 1.0).rotate(0.0, 0.0, deg);
        let (w, hh) = (size[i][0], size[i][1]);
        for f in if w < 1.6 { &[0.0] } else { rows }.iter().copied() {
            parts.push(at(&scute, line[i] + side * (f * w) + v(0.0, 0.0, hh * (1.0 - f * f).sqrt() - 0.1)));
        }
    }
    // the right forefoot pushes at the trap, the other feet paddle
    let side = v(0.0, 1.0, 0.0);
    parts.push(croc_leg(cfg, [v(2.6, -20.4, 3.7), v(0.6, -23.0, 4.6), v(-3.7, -21.6, 7.4)], v(0.55, 0.35, 0.75), SNOUT.unit()));
    parts.push(croc_leg(cfg, [v(3.6, -16.9, 3.3), v(5.2, -14.9, 3.5), v(3.2, -14.0, 2.7)], v(-1.0, 0.2, 0.0), side));
    parts.push(croc_leg(cfg, [v(13.0, -21.8, 3.1), v(15.0, -23.7, 3.3), v(12.6, -24.0, 2.7)], v(-1.0, 0.0, 0.0), side));
    parts.push(croc_leg(cfg, [v(12.4, -18.4, 3.1), v(14.6, -16.6, 3.4), v(12.4, -15.8, 2.7)], v(-1.0, 0.1, 0.0), side));
    // the waves it makes
    let (rh, rw) = cfg.choose((0.25, 0.7), (0.45, 1.1));
    for (a, b) in [(12.4, 4.7), (14.6, 6.4)] {
        let oval = |d: f64| cyl(0.0, 0.0, 0.0, 1.0, 1.0, cfg.seg(96)).scale(a + d, b + d, 3.0);
        let wave = &oval(rw / 2.0).translate(0.0, 0.0, -1.0) - &oval(-rw / 2.0).translate(0.0, 0.0, -1.5);
        let wave = &wave ^ &bx(-20.0, 20.0, -10.0, 10.0, -0.3, rh);
        parts.push(&wave.translate(11.0, -19.2, WATER) ^ &bx(-5.0, 24.4, -24.4, -12.6, 0.0, 10.0));
    }
    union(&parts)
}

/// Point on the upper side of the trap, `s` mm from its mouth, where the heron pulls.
fn trap_top(s: f64) -> V3 {
    let d = SNOUT.unit();
    let up = d.cross(v(0.0, 0.0, 1.0).cross(d)).unit();
    SKULL + d * (TRAP.0 + s) + up * (2.4 - 1.6 * s / TRAP.1)
}

/// Heron on the back of the crocodile, a fish in its bill whose head is still in the trap.
fn heron(cfg: &Cfg) -> Manifold {
    let y = -18.7;
    let e = |x: f64, dy: f64, z: f64, r: [f64; 3]| egg(cfg, v(x, y + dy, z), V3(r));
    let tip = cfg.pick(0.35, 0.5);
    let leg = cfg.r_haft(0.45);
    // the fish stands out of the trap, its tail up
    let hold = trap_top(2.6);
    let (nose, tail) = (hold - v(-0.3, 0.0, 1.0), hold + v(0.9, 0.0, 2.9));
    let dir = (tail - nose).unit();
    let caught =
        place(&fish(cfg, 5.0), M3([dir * -1.0, v(0.0, 1.0, 0.0), (dir * -1.0).cross(v(0.0, 1.0, 0.0))]), nose.lerp(tail, 0.5));
    let bill = hold.lerp(tail, 0.45);
    let head = v(-0.9, y, 16.0);
    let neck = spline(&[v(3.4, y, 12.6), v(2.3, y, 14.4), v(2.2, y, 16.2), v(0.9, y, 17.0), head], 5);
    let mut parts = vec![
        caught,
        hull(&[e(3.6, 0.0, 12.4, [1.4, 1.2, 1.3]), e(6.0, 0.0, 11.8, [1.8, 1.35, 1.3]), e(8.6, 0.0, 10.8, [0.7, 0.6, 0.5])]),
        chain(&neck, &[0.95, 0.9, 0.85, 0.8, 0.75, 0.7], cfg.seg(16)),
        egg(cfg, head, v(1.15, 0.8, 0.8)),
        hull(&[egg(cfg, head - v(0.7, 0.0, 0.1), v(0.55, 0.5, 0.5)), egg(cfg, bill, V3::splat(tip))]),
        // plume at the back of the head
        chain(&[head + v(0.4, 0.0, 0.5), head + v(1.8, 0.0, 0.9), head + v(3.2, 0.0, 0.5)], &[0.5, cfg.pick(0.45, 0.5), tip], cfg.seg(12)),
    ];
    for s in [-1.0, 1.0] {
        // folded wing with its points over the tail
        parts.push(hull(&[e(4.6, s * 1.05, 12.3, [1.5, 0.5, 1.0]), e(8.2, s * 0.6, 11.0, [0.8, 0.45, 0.45])]));
        // legs with the knee (its heel) backwards, and three long toes
        let foot = v(4.6 + 0.7 * s, y + 0.7 * s, 4.95);
        parts.push(chain(&[v(5.4, y + 0.55 * s, 11.2), foot + v(1.0, 0.0, 3.3), foot], &[leg + 0.15, leg, leg], cfg.seg(16)));
        for a in [-0.6, 0.0, 0.6] {
            parts.push(rod(foot, foot + v(-1.4, 1.4 * a, -0.15), cfg.pick(0.32, 0.5), cfg.seg(12)));
        }
        if !cfg.fdm {
            parts.push(at_dir(cfg, head, v(-0.5, s * 0.8, 0.3), 0.8, 0.26));
        }
    }
    union(&parts)
}

/// Head of an otter looking to -Y, its middle at the origin.
fn otter_head(cfg: &Cfg) -> Manifold {
    let e = |c: [f64; 3], r: [f64; 3]| egg(cfg, V3(c), V3(r));
    let mut parts = vec![e([0.0; 3], [1.05, 1.15, 0.9]), e([0.0, -1.0, -0.2], [0.7, 0.6, 0.5])];
    if !cfg.fdm {
        parts.push(e([0.0, -1.55, 0.0], [0.32, 0.2, 0.22]));
        for s in [-1.0, 1.0] {
            parts.push(e([s * 0.85, 0.3, 0.5], [0.32, 0.25, 0.32]));
            parts.push(at_dir(cfg, V3::splat(0.0), v(s * 0.5, -0.8, 0.45), 1.0, 0.2));
        }
    }
    union(&parts)
}

/// Otter standing upright on the deck at the origin, looking to -Y, a fish in its paws; the tail lies to its left (+X).
fn otter_up(cfg: &Cfg) -> Manifold {
    let e = |c: [f64; 3], r: [f64; 3]| egg(cfg, V3(c), V3(r));
    let paw = cfg.pick(0.42, 0.55);
    let mut parts = vec![
        hull(&[e([0.0, 0.2, 1.4], [1.45, 1.3, 1.5]), e([0.0, 0.1, 4.8], [1.1, 1.0, 1.2])]),
        hull(&[e([0.0, 0.1, 5.2], [0.95, 0.9, 1.0]), e([0.0, -0.1, 6.8], [0.85, 0.85, 0.8])]),
        // it looks down over the edge
        otter_head(cfg).rotate(18.0, 0.0, 0.0).translate(0.0, -0.3, 7.1),
        fish(cfg, 4.6).rotate(90.0, 0.0, 0.0).rotate(0.0, 12.0, 0.0).translate(0.1, -1.55, 4.1),
        chain(
            &[v(0.7, 0.6, 0.8), v(2.4, 0.5, 0.6), v(4.4, -0.1, 0.5), v(5.8, 0.2, 0.45)],
            &[0.85, 0.75, 0.6, 0.5],
            cfg.seg(16),
        ),
    ];
    for s in [-1.0, 1.0] {
        parts.push(chain(
            &[v(s * 0.95, 0.0, 5.1), v(s * 1.35, -0.8, 4.0), v(s * 0.75, -1.5, 4.0)],
            &[paw + 0.1, paw],
            cfg.seg(12),
        ));
        // hind foot
        parts.push(hull(&[e([s * 0.9, 0.0, 0.4], [0.6, 0.8, 0.5]), e([s * 1.05, -1.1, 0.3], [0.65, 0.6, 0.4])]));
    }
    union(&parts)
}

/// Rear half of an otter that is head first in a basket: the rim of the basket is at the origin.
fn otter_dive(cfg: &Cfg) -> Manifold {
    let e = |c: [f64; 3], r: [f64; 3]| egg(cfg, V3(c), V3(r));
    let paw = cfg.pick(0.42, 0.55);
    let mut parts = vec![
        hull(&[e([0.0, 0.0, -1.2], [1.2, 1.2, 1.0]), e([0.0, 0.5, 2.4], [1.4, 1.35, 1.4])]),
        chain(&[v(0.0, 0.9, 3.0), v(0.3, 1.7, 5.0), v(0.9, 1.7, 6.9), v(1.8, 1.2, 8.2)], &[0.85, 0.7, 0.6, 0.5], cfg.seg(16)),
    ];
    for (s, z) in [(-1.0, 4.9), (1.0, 4.2)] {
        let (knee, foot) = (v(s * 1.5, -0.4, 3.4), v(s * 1.7, -0.6, z));
        parts.push(chain(&[v(s * 0.8, 0.2, 2.6), knee, foot], &[0.8, 0.6, paw], cfg.seg(12)));
        parts.push(hull(&[egg(cfg, foot, V3::splat(paw)), egg(cfg, foot + v(s * 0.2, -0.5, 1.0), v(0.65, paw, 0.5))]));
    }
    union(&parts)
}

/// Otter on its back along Y, its head at +Y on a pillow at z = 0, a fish across its belly, the tail over the bow at -Y.
fn otter_rest(cfg: &Cfg) -> Manifold {
    let e = |c: [f64; 3], r: [f64; 3]| egg(cfg, V3(c), V3(r));
    let mut parts = vec![
        hull(&[e([0.0, -1.6, 0.2], [1.15, 1.2, 0.95]), e([0.0, -4.0, -0.2], [1.35, 1.3, 1.05])]),
        hull(&[e([0.0, -1.2, 0.3], [0.9, 0.9, 0.8]), e([0.0, 0.0, 0.6], [0.8, 0.8, 0.75])]),
        // it looks up at the sky, chin on its chest
        otter_head(cfg).rotate(-70.0, 0.0, 0.0).translate(0.0, 0.3, 0.8),
        fish(cfg, 4.4).rotate(0.0, 0.0, 14.0).translate(0.0, -2.6, 1.45),
        chain(
            &[v(0.0, -4.8, 0.0), v(0.1, -6.6, 0.5), v(0.4, -8.1, 0.7), v(1.0, -9.3, 0.1)],
            &[0.85, 0.7, 0.6, cfg.pick(0.45, 0.5)],
            cfg.seg(16),
        ),
    ];
    for s in [-1.0, 1.0] {
        parts.push(chain(&[v(s * 0.95, -1.3, 0.6), v(s * 1.4, -2.0, 1.2), v(s * 0.8, -2.5, 1.7)], &[0.5, cfg.pick(0.42, 0.5)], cfg.seg(12)));
        parts.push(chain(&[v(s * 0.9, -4.6, 0.3), v(s * 1.1, -5.2, 1.2)], &[0.6, 0.5], cfg.seg(12)));
    }
    union(&parts)
}

/// Cutting block on the deck at the origin: a stump with a fish on it and the knife stuck in beside it.
fn cutting_block(cfg: &Cfg) -> Manifold {
    let (h, half) = (3.8, cfg.pick(0.32, 0.5));
    let mut stump = cone(0.0, 0.0, 0.0, 2.2, 2.0, h, cfg.seg(32));
    if !cfg.fdm {
        // drying cracks and cuts in the top
        let cut = |a: f64, x: f64, l: f64| bx(x, x + l, -0.13, 0.13, h - 0.3, h + 1.0).rotate(0.0, 0.0, a);
        stump = diff(&stump, &[cut(65.0, 0.5, 3.0), cut(190.0, 0.8, 3.0), cut(300.0, 0.6, 3.0)]);
    }
    let knife = union(&[
        hull(&[bx(-0.7, 0.7, -half, half, 1.0, 1.1), bx(-0.35, 0.1, -half, half, -0.6, -0.5)]),
        rod(v(0.0, 0.0, 0.9), v(0.0, 0.0, 3.0), cfg.r_haft(0.5), cfg.seg(16)),
    ]);
    union(&[
        stump,
        fish(cfg, 4.4).rotate(0.0, 0.0, 20.0).translate(-0.1, -0.5, h + 0.35),
        knife.rotate(0.0, 14.0, 0.0).rotate(0.0, 0.0, 30.0).translate(0.4, 1.1, h),
    ])
}

/// Three-pronged fish spear from `a` (butt) to `b`, where the prongs begin; they stand in the plane of X.
fn fish_spear(cfg: &Cfg, a: V3, b: V3) -> Manifold {
    let d = (b - a).unit();
    let r = cfg.r_haft(0.45);
    let tip = cfg.pick(0.32, 0.5);
    let x = v(1.0, 0.0, 0.0);
    let mut parts = vec![rod(a, b, cfg.r_haft(0.55), cfg.seg(16)), rod(b - x * 1.5, b + x * 1.5, r, cfg.seg(12))];
    for s in [-1.0, 0.0, 1.0] {
        let p = b + x * (1.5 * s);
        parts.push(chain(&[p, p + d * 2.6, p + d * 3.6], &[r, r, tip], cfg.seg(12)));
    }
    union(&parts)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(299);
    let (pw, pd, pcx, pcy) = (34.0, 30.0, -5.0, 3.0);
    let z_p = 10.0;
    let pr = 1.9;
    let (xs_p, ys_p) = ([-19.0, -5.0, 9.0], [-9.0, 15.0]);
    let pile_xy = {
        let mut o = Vec::new();
        for y in ys_p {
            for x in xs_p {
                o.push([x, y]);
            }
        }
        o
    };
    let y_front = pcy - pd / 2.0;
    let plate = water_plate(
        cfg,
        2.0,
        2.0,
        &mut rng,
        &pile_xy.iter().copied().map(|[x, y]| [x, y, pr]).collect::<Vec<_>>(),
        Some([19.0, 19.5, 6.0, 5.0]),
        &[],
    );
    let piles = pile_xy.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, z_p, pr, &mut rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, pr, &mut rng, "mud")).collect::<Vec<_>>();
    let mut braces = Vec::new();
    for y in ys_p {
        for (xa, xb) in xs_p.windows(2).map(|w| (w[0], w[1])) {
            braces.push(cross_brace(cfg, [xa, y], [xb, y], 4.4, z_p - 3.0, pr, true));
        }
    }
    for x in [xs_p[0], xs_p[xs_p.len() - 1]] {
        braces.push(cross_brace(cfg, [x, ys_p[0]], [x, ys_p[1]], 4.4, z_p - 3.0, pr, false));
    }
    let lad_x = -17.0;
    let lad = ladder(cfg, [lad_x, y_front - 5.0, WATER - 0.5], [lad_x, y_front - 1.5, z_p + 4.6], 7.0, 5, 0.65, 0.5, 2.5);
    let mouth = [-2.0, -19.2];
    let mut weir = Vec::new();
    let rk = cfg.r_haft(0.55);
    let rw = cfg.r_haft(0.45);
    // the crocodile went through the front wattle: it ends at `t1` of its length, its last stakes are stumps
    for ([ax, ay], [bx_, by], t1) in
        [([-18.0, -23.0], [mouth[0] - 0.6, mouth[1] - 2.2], 0.62), ([-11.0, -14.0], [mouth[0] - 0.6, mouth[1] + 2.2], 1.0)]
    {
        let (dx, dy): (f64, f64) = (bx_ - ax, by - ay);
        let n = ((dx.hypot(dy) / 2.5).ceil() as i64).max(2);
        for k in 0..=n {
            let t = k as f64 / n as f64;
            let h = rng.uniform(5.0, 6.2);
            let stump = [1.7, 1.2, 1.5][k as usize % 3];
            weir.push(cyl(ax + dx * t, ay + dy * t, WATER - 0.5, rk, if t > t1 { stump } else { h }, cfg.seg(12)));
        }
        for (zw, frayed) in [(1.2, 0.05), (2.6, -0.04), (4.0, 0.0)] {
            let t = if t1 < 1.0 { t1 + frayed } else { 1.0 };
            weir.push(rod(v(ax, ay, WATER + zw), v(ax + dx * t, ay + dy * t, WATER + zw), rw, cfg.seg(12)));
        }
    }
    // a piece of the wattle drifts away
    let drift = WATER + 0.1;
    weir.push(rod(v(-10.6, -24.2, drift), v(-5.2, -23.6, drift), rw, cfg.seg(12)));
    weir.push(rod(v(-8.6, -24.3, drift), v(-7.4, -22.9, drift + 0.3), rk, cfg.seg(12)));
    // the punt is resin-only: at the FDM 1.2 mm hull wall its raked ends sample thin
    let boat = punt(cfg, 18.5, 2.0, WATER - 0.9, 18.0, 7.0, 90.0);
    // the pillow is the thwart, whose top is 1.7 mm above the water
    let boat = &boat + &otter_rest(cfg).translate(18.5, 1.6, WATER + 1.7);
    let deco = vec![
        reeds(cfg, 19.5, 19.5, 8, &mut rng, WATER + 1.5, 1.8, [7.0, 12.0]),
        reeds(cfg, -19.5, 19.5, 5, &mut rng, WATER, 1.5, [6.0, 9.0]),
        reeds(cfg, 21.8, -10.2, 5, &mut rng, WATER, 1.5, [6.0, 9.0]),
        lily_pad(cfg, 16.6, -12.0, 2.0, &mut rng),
        lily_pad(cfg, -22.5, -5.0, 1.8, &mut rng),
        lily_pad(cfg, -8.0, 21.0, 2.2, &mut rng),
        lily_pad(cfg, 4.0, -10.0, 1.8, &mut rng),
    ];
    let (hx, hy) = (G - 0.05, G - 0.05);
    let base = &union(
        &[
            vec![plate],
            piles,
            feet,
            braces,
            vec![lad, crocodile(cfg), heron(cfg)],
            if cfg.fdm { vec![] } else { vec![boat] },
            weir,
            deco,
        ]
        .concat(),
    ) ^ &bx(-hx, hx, -hy, hy, 0.0, 100.0);
    let (plat, z_top) = plank_platform(
        cfg,
        pw,
        pd,
        z_p,
        &mut rng,
        &ys_p.into_iter().map(|y| y - pcy).collect::<Vec<_>>(),
        &pile_xy,
        3.0,
        pcx,
        pcy,
        2.4,
        true,
    );
    let zt = z_top - 0.1;
    let (sx, sy) = (-12.5, 9.0);
    let shelter = a_frame(cfg, 15.0, 9.0, 60.0).translate(sx, sy, zt);
    let inside = vec![
        coil(cfg, sx + 0.5, sy - 2.5, zt, 2.6, 3),
        // FDM: a jar, as on the punt dock; the rim of a basket samples thin
        if cfg.fdm { jar(cfg, sx - 2.0, sy + 4.0, zt, 2.0, 4.8) } else { basket(cfg, sx - 2.0, sy + 4.0, zt, 2.0, 2.5, 3.6, 0, None) },
        jar(cfg, sx + 2.0, sy + 4.5, zt, 1.5, 4.2),
    ];
    // drying rack with a net hanging from the pole and piled on the deck
    let (rx0, rx1, ry) = (-2.0, 8.0, -7.5);
    let pr_r = cfg.r_haft(0.8);
    let mut rack = [rx0, rx1].into_iter().map(|x| cyl(x, ry, zt, pr_r, 17.0, cfg.seg(16))).collect::<Vec<_>>();
    rack.push(rod(v(rx0 - 0.8, ry, zt + 16.0), v(rx1 + 0.8, ry, zt + 16.0), cfg.r_haft(0.7), cfg.seg(16)));
    let net_ = net(cfg, rx0 + 1.2, rx1 - 1.2, ry, zt, zt + 15.6);
    let heap = arange(rx0 + 2.0, rx1 - 1.0, 2.6)
        .into_iter()
        .map(|x| sphere(1.0, cfg.seg(24)).scale(rng.uniform(2.0, 3.0), 1.8, 1.0).translate(x, ry - 0.4, zt))
        .collect::<Vec<_>>();
    let floats = arange(rx0 + 2.4, rx1 - 1.5, 2.4)
        .into_iter()
        .map(|x| sphere(0.9, cfg.seg(16)).scale(1.0, 1.0, 0.8).translate(x, ry, zt + 14.6))
        .collect::<Vec<_>>();
    let traps = vec![
        trap(cfg, 7.5, 14.3, zt, 8.5, 2.2, 0.9, None),
        trap(cfg, 3.2, 14.6, zt, 7.5, 2.0, 0.85, None),
        trap(cfg, 8.4, 9.6, zt, 7.0, 1.9, 0.8, None),
    ];
    let props = vec![
        basket(cfg, -6.5, -8.0, zt, 2.2, 2.8, 3.4, 3, Some(&mut rng)),
        jar(cfg, -9.5, -9.0, zt, 1.6, 4.4),
        otter_dive(cfg).rotate(0.0, 0.0, 25.0).translate(-6.5, -8.0, zt + 3.4),
        otter_up(cfg).translate(-1.6, -10.4, zt),
        // fish the otter threw out of the basket
        fish(cfg, 4.6).rotate(0.0, 0.0, 40.0).translate(-10.8, -5.2, zt + 0.4),
        fish(cfg, 4.2).rotate(0.0, 0.0, -65.0).translate(-6.2, -3.4, zt + 0.4),
        cutting_block(cfg).translate(7.6, 2.6, zt),
        // on the back handrail
        fish_spear(cfg, v(0.2, 13.0, zt), v(0.2, 18.2, zt + 11.6)),
        // fishing pole on the cross pole of the rack, its line wound round it
        rod(v(-1.9, 1.8, zt), v(-1.7, -9.7, zt + 22.0), cfg.r_haft(0.5), cfg.seg(12)),
        rod(v(-1.86, -0.6, zt + 4.6), v(-1.84, -1.7, zt + 6.7), cfg.r_haft(0.5) + 0.3, cfg.seg(12)),
    ];
    let rail = handrail(
        cfg,
        &[[pcx + pw / 2.0 - 0.8, y_front + 0.8], [pcx + pw / 2.0 - 0.8, pcy + pd / 2.0 - 0.8], [-1.0, pcy + pd / 2.0 - 0.8]],
        z_top,
        8.0,
        0.7,
        0.55,
        7.0,
        true,
    );
    // fish hung by the tail on the side handrail, between its posts
    let hung = fish(cfg, 6.0).rotate(0.0, 90.0, 0.0);
    let drying = [(-3.9, 0.0), (-1.6, 0.3), (1.8, 0.2), (4.1, -0.1), (7.6, 0.1), (9.8, 0.3)]
        .map(|(y, dz)| hung.translate(pcx + pw / 2.0 - 0.8, y, z_top + 5.4 + dz))
        .to_vec();
    let platform = union(&[drying, vec![plat, shelter, rail], inside, rack, vec![net_], heap, floats, traps, props].concat());
    Ok(Built { pieces: vec![("base", base), ("platform", platform)], info: Vec::new() })
}
