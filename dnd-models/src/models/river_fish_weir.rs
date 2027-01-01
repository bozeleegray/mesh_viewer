//! Fish Weir (#1537), 2x2. Two woven fences make a V in the side channel, its mouth against the current, and lead the fish into a
//! trap basket at the point. A plank walk on piles goes out to it over the water. On the bank stands a small hut of wattle with
//! split fish on poles under a thatched roof that lifts off, and beside it a rack with more of them. A heron on the last stake of
//! the weir has helped itself: the fish across its bill is wider than its throat. Pieces: weir, roof.
//!
//! Detail pass (#2841): a brown bear sits in the V just ahead of the trap, its elbows on the fences as if in a bathtub, and the
//! fish that the fences lead to the trap swim into its mouth. The fisherman on the walk behind it looks into his empty basket and
//! scratches his bald head. The bear's cub sits on the bank with the morning's catch in its arms.
use crate::geom::{UP, V3, rot, v};
use crate::kits::bear_cub::{cub_arm, cub_body, cub_head};
use crate::kits::coast::{egg, hanging_fish};
use crate::kits::folk::{Mouth, face, hoop, shoe, sleeved};
use crate::kits::person::open_hand;
use crate::kits::place::{Local, two_bone};
use crate::kits::river::*;
use crate::kits::swamp::{basket, coil, reeds, trap, wattle_texture};
use crate::kits::underdark::filled;
use crate::kits::village::{T, bx, cone, cyl, cyl_x, diff, hull, on_face, rod, union};
use crate::kits::village_walls::{gable_roof, shell};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Op, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// Level of the bank.
const LAND: f64 = 6.0;
/// Hut: middle, size, foot and height of its walls.
const HX: f64 = -13.0;
const HY: f64 = 15.4;
const W: f64 = 21.0;
const D: f64 = 17.0;
const Z0: f64 = LAND - 1.0;
const H: f64 = 36.0;
/// Its open front: half width, head.
const OPEN: f64 = 7.0;
const HEAD: f64 = 32.4;
/// Point of the weir, and the height of the fences.
const PX: f64 = 7.6;
const PY: f64 = -10.2;
const TOP: f64 = 8.4;
/// Walk: sides, front end and top. It leads over the tail of the trap.
const WALK: [f64; 3] = [14.2, 23.8, -17.0];
const WZ: f64 = 11.0;

/// The two fences, and the stake with the heron.
fn fences(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let gap = 2.7;
    let perch = [-9.0, -17.7];
    let bird = Local::new(v(perch[0], perch[1], 13.2), rot(0.0, 0.0, 200.0), 1.0);
    union(&[
        woven_fence(cfg, [-23.6, -23.2], [PX, PY - gap], 0.8, TOP, rng),
        woven_fence(cfg, [-23.6, 1.6], [PX, PY + gap], 0.8, TOP, rng),
        // a thicker stake holds the first fence in the middle
        cone(perch[0], perch[1], 0.8, 1.7, 1.5, 12.6, cfg.seg(24)),
        heron(cfg, &bird),
    ])
}

/// The two fish in the queue: x, y, direction.
const WAITING: [[f64; 3]; 2] = [[-20.4, -5.6, -14.0], [-20.6, -15.0, 14.0]];

/// Fish that swims with the current toward +X, its back and tail out of the water.
fn swimmer(cfg: &Cfg, x: f64, y: f64, ang: f64) -> Manifold {
    let t = cfg.pick(0.5, 0.6);
    let fish = union(&[
        egg(cfg, v(0.0, 0.0, -0.1), v(2.6, 0.95, 1.1)),
        hull(&[bx(-0.9, 0.9, -t, t, 0.4, 0.6), bx(-0.6, 0.0, -t, t, 1.7, 1.8)]),
        hull(&[bx(-2.6, -2.0, -t, t, -0.4, 0.4), bx(-3.9, -3.4, -t, t, -0.4, 1.4)]),
    ]);
    fish.rotate(0.0, 0.0, ang).translate(x, y, WATER)
}

/// Plank walk from the bank out to the point, on four piles with stringers.
fn walk(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x0, x1, y0] = WALK;
    let y1 = 7.6;
    let (a, b) = (x0 + 1.2, x1 - 1.2);
    let mut parts = vec![bx(a - 0.8, a + 0.8, y0 + 0.5, y1, WZ - 3.4, WZ - 1.5), bx(b - 0.8, b + 0.8, y0 + 0.5, y1, WZ - 3.4, WZ - 1.5)];
    for y in [y0 + 2.0, -1.6] {
        for x in [a, b] {
            // the piles in front stand higher, to tie a boat to
            let top = if y < -10.0 { WZ + 5.0 } else { WZ - 1.0 };
            parts.push(cone(x, y, 0.6, 1.5, 1.3, top - 0.6, cfg.seg(24)));
        }
    }
    let n = 9;
    let wide = (y1 - y0) / n as f64;
    let g = cfg.pick(0.17, 0.24);
    parts.extend((0..n).map(|k| {
        let y = y0 + k as f64 * wide;
        bx(x0 + rng.uniform(0.0, 0.5), x1 - rng.uniform(0.0, 0.5), y + g, y + wide - g, WZ - 1.7, WZ)
    }));
    // two steps down to the bank
    parts.push(bx(x0 + 0.6, x1 - 0.6, y1 - 0.4, y1 + 2.0, LAND - 2.0, LAND + 3.2));
    parts.push(bx(x0 + 0.6, x1 - 0.6, y1 - 0.4, y1 + 4.2, LAND - 2.0, LAND + 1.6));
    // rope with which the trap is lifted, over the last pile
    parts.push(rod(v(a, y0 + 2.0, WZ + 3.6), v(PX + 3.4, PY, 6.6), cfg.r_haft(0.5), 12));
    parts.push(coil(cfg, x0 + 3.6, -7.0, WZ - 0.1, 2.2, 3));
    union(&parts)
}

/// Walls of wattle between corner posts, open in front, with a smoke hole in either gable wall, and fish on two poles.
fn hut(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = vec![shell(W, D, H, T, -1.0, 0.0)];
    for (face, l) in [("front", W), ("right", D), ("back", W), ("left", D)] {
        parts.push(on_face(&wattle_texture(cfg, l, 1.4, H - 0.2, rng, 2.8), face, W, D));
    }
    let (px, py) = (W / 2.0 - 1.0, D / 2.0 - 1.0);
    for x in [-px, px] {
        for y in [-py, py] {
            parts.push(cyl(x, y, 0.0, 1.5, H, cfg.seg(24)));
        }
    }
    let mut cuts = vec![bx(-OPEN, OPEN, -D, -D / 2.0 + T + 0.5, 1.2, HEAD)];
    for s in [-1.0, 1.0] {
        cuts.push(bx(s * W / 2.0 - 3.0, s * W / 2.0 + 3.0, -2.6, 2.6, 20.0, 24.0));
    }
    let walls = diff(&union(&parts), &cuts);
    let mut out = vec![walls];
    // posts and header of the opening
    let y = -D / 2.0;
    out.extend([-1.0, 1.0].map(|s| cyl(s * (OPEN + 0.6), y - 0.1, 0.0, 1.2, HEAD + 0.6, cfg.seg(24))));
    out.push(cyl_x(y - 0.1, HEAD + 0.6, 1.2, -OPEN - 2.4, OPEN + 2.4, cfg.seg(24)));
    let r = cfg.pick(0.7, 0.8);
    let half = W / 2.0 - T;
    for (y, z, shift) in [(0.6, 30.4, 0.0), (4.2, 32.6, 0.6)] {
        out.push(cyl_x(y, z, r, -half - 0.6, half + 0.6, cfg.seg(16)));
        out.extend((0..4).map(|k| -5.4 + 3.4 * f64::from(k) + shift).map(|x| hanging_fish(cfg, x, y, z, rng.uniform(7.0, 8.4))));
    }
    // a basket of the morning's catch stands in the corner
    out.push(basket(cfg, -4.8, 3.0, 0.6, 2.2, 2.9, 4.2, 3, Some(rng)));
    union(&out).translate(HX, HY, Z0)
}

/// Rack with two poles of split fish on crossed legs, behind the walk.
fn rack(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x0, x1, y) = (0.6, 23.4, 20.0);
    let top = LAND + 21.0;
    let mut parts = Vec::new();
    for x in [x0 + 1.4, x1 - 1.4] {
        for s in [-1.0, 1.0] {
            parts.push(rod(v(x, y + 3.6 * s, LAND - 1.5), v(x, y - 0.9 * s, top + 2.4), 0.8, cfg.seg(16)));
        }
        parts.push(cyl_x(y, top, 1.0, x - 1.2, x + 1.2, cfg.seg(16)));
        parts.push(bx(x - 0.7, x + 0.7, y - 2.4, y + 2.4, LAND + 9.2, LAND + 10.6));
    }
    let r = cfg.pick(0.7, 0.8);
    for (y, z, n, shift) in [(y, top, 5, 0.0), (y, LAND + 10.2, 4, 1.7)] {
        parts.push(cyl_x(y, z, r, x0, x1, cfg.seg(16)));
        parts.extend((0..n).map(|k| 5.2 + 3.4 * f64::from(k) + shift).map(|x| hanging_fish(cfg, x, y, z, rng.uniform(6.8, 8.0))));
    }
    union(&parts)
}

// ---------------------------------------------------------------- who gets the fish

/// The bear's frame: it sits in the middle of the V, looks against the current (-X), and the water is at z = 0. Its left side (+x)
/// is the front fence.
fn bear_frame() -> Local {
    Local::new(v(-4.0, -10.4, WATER), rot(0.0, 0.0, -90.0), 1.0)
}

/// The bear's head, nose up, jaws open round a fish that has swum in head first.
fn bear_head(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let g = cfg.pick(0.13, 0.18);
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [2.1, 2.0, 1.85]), 0.5),
        add(h.cone([0.0, -1.3, -0.05], [0.0, -3.1, 0.15], 1.05, 0.75), 0.3),
        add(h.ell([0.0, -3.8, 0.42], [0.55, 0.36, 0.4]), 0.05),
        add(h.cone([0.0, -0.8, -1.25], [0.0, -2.7, -2.1], 0.95, 0.6), 0.3),
        // the fish: body, back fin and the two lobes of its tail
        add(h.ell([0.0, -3.3, -0.95], [0.6, 2.5, 0.78]), 0.03),
        add(h.cone([0.0, -4.2, -0.4], [0.0, -4.7, 0.05], 0.32, cfg.pick(0.2, 0.32)), 0.06),
        add(h.cone([0.0, -5.4, -0.95], [0.0, -6.6, -0.1], 0.36, cfg.pick(0.26, 0.34)), 0.1),
        add(h.cone([0.0, -5.4, -0.95], [0.0, -6.6, -1.8], 0.36, cfg.pick(0.26, 0.34)), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([1.15 * s, -0.3, -0.5], [1.0, 1.15, 1.1]), 0.3));
        // tufts of the cheeks
        for (y, z) in [(0.1, -1.3), (0.6, -0.5)] {
            o.push(add(h.cone([1.7 * s, y - 0.3, z + 0.2], [2.25 * s, y + 0.6, z - 0.5], 0.5, cfg.pick(0.22, 0.32)), 0.2));
        }
        o.push(add(h.ell([1.55 * s, 0.35, 1.6], [0.78, cfg.pick(0.45, 0.5), 0.78]), 0.12));
        // eyes shut with pleasure
        o.push(sub(h.vine(&[[0.5 * s, -1.9, 0.5], [0.9 * s, -1.72, 0.82], [1.32 * s, -1.42, 0.5]], &[g; 3]), 0.03));
        if !cfg.fdm {
            o.push(sub(h.sphere([1.6 * s, -0.12, 1.72], 0.4), 0.06));
            // fangs, and the nostrils
            o.push(add(h.cone([0.62 * s, -3.0, -0.35], [0.66 * s, -3.05, -0.95], 0.2, 0.13), 0.04));
            o.push(sub(h.sphere([0.26 * s, -4.15, 0.42], 0.13), 0.03));
        }
    }
    o
}

/// Brown bear that sits in the water, soles against the current and elbows on the two fences.
fn bear(cfg: &Cfg) -> Vec<Op> {
    let k = bear_frame();
    let n = Noise3::new(1.0, 2841);
    let amp = cfg.pick(0.3, 0.16);
    // the coat hangs in locks: the noise is stretched along z
    let coat = move |p: V3| amp * n.at(v(1.3 * p[0], 1.3 * p[1], 0.4 * p[2]));
    let mut o = vec![
        add(Displace(k.ell([0.0, 0.3, 3.2], [5.2, 4.8, 4.6]), coat.clone(), 0.35), 0.0),
        add(Displace(k.ell([0.0, -0.9, 6.0], [4.7, 4.5, 4.7]), coat.clone(), 0.35), 0.8),
        add(Displace(k.cone([0.0, -0.1, 8.0], [0.0, -0.5, 12.2], 4.2, 3.7), coat.clone(), 0.35), 0.9),
        add(Displace(k.ell([0.0, 0.9, 12.8], [3.6, 2.9, 2.6]), coat.clone(), 0.35), 0.9), // the hump over its shoulders
        add(Displace(k.cone([0.0, -0.7, 13.0], [0.0, -1.7, 16.0], 3.0, 2.6), coat.clone(), 0.35), 0.8),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(Displace(k.cone([2.9 * s, -1.5, 2.4], [3.5 * s, -6.2, 2.2], 2.5, 2.0), coat.clone(), 0.35), 0.6));
        // sole with its pads, toes and claws up
        let f = Local::new(k.p(3.7 * s, -8.2, 2.7), k.r * rot(-8.0, 0.0, 6.0 * s), 1.0);
        o.push(add(f.ell([0.0, 0.0, 0.0], [1.75, 1.3, 2.4]), 0.5));
        o.push(add(f.ell([0.0, -1.15, -0.6], [1.05, 0.42, 1.0]), 0.05));
        for x in [-1.2, -0.4, 0.4, 1.2] {
            let z = 2.0 - 0.35 * x * x;
            o.push(add(f.ell([x, -0.75, z], [cfg.pick(0.44, 0.5), 0.62, 0.55]), 0.06));
            if !cfg.fdm {
                o.push(add(f.cone([x, -0.8, z + 0.45], [x, -1.25, z + 0.95], 0.2, 0.13), 0.04));
            }
        }
        // arm: down to the elbow on the fence, and forward along it
        let (sh, elbow, paw) = ([3.5 * s, 0.1, 12.0], [5.8 * s, 2.0, 7.4], [6.8 * s, -2.6, 7.3]);
        o.push(add(Displace(k.cone(sh, elbow, 2.1, 1.6), coat.clone(), 0.35), 0.7));
        o.push(add(Displace(k.cone(elbow, paw, 1.6, 1.3), coat.clone(), 0.35), 0.4));
        o.push(add(k.ell([paw[0], paw[1] - 0.4, paw[2]], [1.45, 1.5, 1.05]), 0.3));
        for x in [-0.95, -0.3, 0.35, 1.0] {
            let y = paw[1] - 1.75 + 0.3 * x * x;
            o.push(add(k.sphere([paw[0] + x, y, paw[2] + 0.1], cfg.pick(0.46, 0.52)), 0.06));
            if !cfg.fdm {
                o.push(add(k.cone([paw[0] + x, y - 0.3, paw[2] + 0.1], [paw[0] + x, y - 0.95, paw[2] - 0.4], 0.2, 0.13), 0.04));
            }
        }
    }
    o.extend(bear_head(cfg, &Local::new(k.p(0.0, -2.1, 17.2), k.r * rot(-14.0, 0.0, 0.0), 1.4)));
    o
}

/// The next fish, on its way out of the water into the bear's mouth, in a ring of splashes.
fn leaper(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-18.6, -10.4, WATER), rot(0.0, 0.0, 0.0), 1.0);
    let fin = cfg.pick(0.32, 0.45);
    let mut o = vec![
        add(k.vine(&[[0.3, 0.0, -0.8], [-0.1, 0.0, 1.6], [0.3, 0.0, 4.2], [1.5, 0.0, 6.3], [2.7, 0.0, 7.4]], &[0.6, 0.85, 1.15, 1.05, 0.6]), 0.0),
        // back fin and belly fins
        add(k.cone([-0.6, 0.0, 4.4], [-1.5, 0.0, 4.6], 0.5, fin), 0.15),
        add(k.cone([0.9, 0.6, 3.6], [1.3, 1.5, 2.8], fin, fin), 0.12),
        add(k.cone([0.9, -0.6, 3.6], [1.3, -1.5, 2.8], fin, fin), 0.12),
        add(k.disc([0.1, 0.0, -0.8], [0.1, 0.0, 0.2], 1.9, 1.7, 0.1), 0.15), // foam
        add(hoop(k.p(0.1, 0.0, 0.05), UP, 1.9, cfg.pick(0.42, 0.55)), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere([2.0, 0.78 * s, 7.0], cfg.pick(0.3, 0.42)), 0.03));
    }
    for a in [20.0f64, 95.0, 170.0, 240.0, 310.0] {
        let (n, c) = a.to_radians().sin_cos();
        o.push(add(k.cone([1.9 * c + 0.1, 1.9 * n, 0.0], [2.4 * c + 0.1, 2.4 * n, 1.4], 0.5, fin), 0.15));
    }
    o
}

/// The fisherman's frame: he stands on the walk behind the coil of rope, his back half turned to the bear.
fn fisher_frame() -> Local {
    Local::new(v(17.7, -0.6, WZ), rot(0.0, 0.0, 14.0), 1.0)
}

/// Middle of the bottom of his basket, its tilt toward his face, radii and height.
const CREEL: [f64; 3] = [0.7, -5.0, 13.4];
const CREEL_TILT: f64 = -16.0;
const CREEL_R: [f64; 2] = [2.0, 2.7];
const CREEL_H: f64 = 4.4;

/// The empty basket in his arm, with two hoops.
fn creel(cfg: &Cfg) -> Manifold {
    let k = fisher_frame();
    let seg = cfg.seg(40);
    let [r0, r1] = CREEL_R;
    let wall = cfg.pick(0.75, 1.0);
    let hoops = [0.0, 0.42, 1.0].map(|t| {
        let (r, b) = (r0 + (r1 - r0) * t, cfg.pick(0.7, 0.9));
        cone(0.0, 0.0, t * (CREEL_H - b), r + 0.25, r + 0.35, b, seg)
    });
    let body = union(&[vec![cone(0.0, 0.0, 0.0, r0, r1, CREEL_H, seg)], hoops.to_vec()].concat());
    let m = diff(&body, &[cone(0.0, 0.0, 0.9, r0 - wall + 0.1, r1 - wall, CREEL_H, seg)]);
    let c = k.c;
    m.rotate(CREEL_TILT, 0.0, 0.0).translate(CREEL[0], CREEL[1], CREEL[2]).rotate(0.0, 0.0, 14.0).translate(c[0], c[1], c[2])
}

/// The fisherman in his long boots, without the basket.
fn fisher(cfg: &Cfg) -> Vec<Op> {
    let k = fisher_frame();
    let seam = cfg.pick(0.34, 0.48);
    let mut o = vec![
        add(k.cone([0.0, 0.1, 9.4], [0.0, 0.0, 12.4], 3.1, 2.75), 0.0), // skirt of the smock
        add(k.cone([0.0, 0.0, 12.4], [0.0, 0.0, 17.2], 2.75, 2.6), 0.4),
        add(k.ell([0.0, -0.2, 17.8], [3.4, 2.3, 2.5]), 0.5),
        add(k.cone([0.0, -0.1, 19.3], [0.0, -1.0, 22.0], 1.35, 1.25), 0.25),
        add(hoop(k.p(0.0, 0.0, 12.5), UP, 2.75, seam), 0.06),
        // knife in its sheath at the belt
        add(k.cone([-2.85, 0.6, 12.4], [-3.2, 0.9, 9.6], 0.6, 0.45), 0.08),
        // the straw hat hangs on his back by its cord
        add(k.disc([0.0, 2.35, 17.6], [0.0, 3.15, 17.9], 3.5, 3.3, 0.2), 0.1),
        add(k.cone([0.0, 2.9, 17.8], [0.0, 4.5, 18.4], 1.8, 1.45), 0.15),
        add(k.tube(&[[-1.5, 2.2, 19.6], [-1.75, 0.0, 20.2], [-0.8, -1.8, 19.6], [0.0, -2.3, 19.0], [0.8, -1.8, 19.6], [1.75, 0.0, 20.2], [1.5, 2.2, 19.6]], &[seam]), 0.06),
    ];
    for s in [-1.0, 1.0] {
        let turn = if s < 0.0 { -0.35 } else { 0.3 };
        let ankle = [1.75 * s, 0.4, 1.0];
        o.push(add(k.cone([1.35 * s, 0.1, 9.6], [1.65 * s, -0.3, 5.8], 1.75, 1.45), 0.4));
        o.push(add(k.cone([1.65 * s, -0.3, 5.8], ankle, 1.45, 1.1), 0.2));
        // turned-down top of the boot
        o.push(add(k.cone([1.64 * s, -0.25, 6.3], [1.66 * s, -0.25, 7.4], 1.65, 1.85), 0.06));
        o.extend(shoe(k.at(V3(ankle)), k.dir(turn, -1.0, 0.0), 0.85));
    }

    let h = Local::new(k.p(0.0, -1.4, 23.3), k.r * rot(26.0, 0.0, 3.0), 1.0);
    // left arm round the basket, right hand on his crown
    let left = k.p(3.5, -5.6, 15.4);
    let sh = k.p(3.1, 0.0, 18.4);
    let (elbow, wrist) = two_bone(sh, k.p(3.75, -4.1, 15.2), 4.6, 4.3, k.dir(1.0, 0.6, -0.5));
    o.extend(sleeved(cfg, sh, elbow, wrist, 0.86));
    o.push(add(Cone(wrist, left, 0.58, 0.55), 0.15));
    o.extend(open_hand(cfg, left, k.dir(-0.35, -1.0, 0.05), k.dir(-1.0, 0.2, 0.0), 0.95, 0.35, 0.3, true));
    let right = h.p(-1.15, 0.25, 2.35);
    let sh = k.p(-3.1, 0.0, 18.4);
    let (elbow, wrist) = two_bone(sh, h.p(-2.35, 0.45, 2.0), 4.6, 4.3, k.dir(-1.0, -0.1, 0.1));
    o.extend(sleeved(cfg, sh, elbow, wrist, 0.86));
    o.push(add(Cone(wrist, right, 0.58, 0.55), 0.15));
    o.extend(open_hand(cfg, right, h.dir(1.0, -0.15, 0.1), h.dir(0.2, 0.0, -1.0), 0.95, 0.4, 0.4, false));

    o.extend(face(cfg, &h, Mouth::Purse, (0.0, -0.14), (0.8, 0.5), 0.0));
    // a wreath of hair round the bald crown, and a gray beard under the chin
    o.push(add(h.vine(&[[-1.85, 0.0, 0.7], [-1.75, 1.2, 0.2], [0.0, 2.0, 0.0], [1.75, 1.2, 0.2], [1.85, 0.0, 0.7]], &[0.4, 0.75, 0.8, 0.75, 0.4]), 0.12));
    o.push(add(h.cone([0.0, -1.5, -2.3], [0.0, -1.7, -3.2], 0.8, cfg.pick(0.35, 0.5)), 0.2));
    for s in [-1.0, 1.0] {
        o.push(add(h.tube(&[[1.6 * s, -0.7, -0.9], [1.35 * s, -1.3, -1.9], [0.5 * s, -1.75, -2.5]], &[cfg.pick(0.45, 0.55)]), 0.15));
        // brows pushed up
        o.push(add(h.tube(&[[0.3 * s, -2.05, 0.85], [0.8 * s, -2.05, 1.1], [1.35 * s, -1.7, 0.85]], &[cfg.pick(0.3, 0.45)]), 0.08));
    }
    o
}

/// The cub on the bank, turned to the front; its seat is 1 mm below its frame.
fn cub_frame() -> Local {
    Local::new(v(9.4, 13.2, LAND + 0.4), rot(0.0, 0.0, -8.0), 1.0)
}

/// Bottom of the basket in its arms.
const CATCH: [f64; 2] = [8.7, 8.1];

/// The bear's cub, a fish across its mouth, both paws on the basket with the catch.
fn cub(cfg: &Cfg) -> Vec<Op> {
    let k = cub_frame();
    let mut o = cub_body(cfg, &k, 2842);
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([2.0 * s, -0.8, 1.2], [3.1 * s, -3.4, 0.7], 1.6, 1.2), 0.4));
        o.push(add(k.ell([3.4 * s, -4.4, 0.4], [1.0, 0.8, 1.3]), 0.25));
        o.push(add(k.ell([3.4 * s, -5.05, 0.05], [0.6, 0.35, 0.45]), 0.04));
        for x in [-0.6, 0.0, 0.6] {
            o.push(add(k.sphere([3.4 * s + x, -4.7, 1.4 - 0.5 * x * x], cfg.pick(0.38, 0.45)), 0.05));
        }
        o.extend(cub_arm(cfg, &k, [[2.0 * s, -0.9, 6.5], [3.3 * s, -2.5, 4.6], [2.0 * s, -4.3, 3.1]], [-0.4 * s, -1.0, -0.1]));
    }
    let h = Local::new(k.p(0.0, -1.0, 9.9), k.r * rot(6.0, 0.0, 0.0), 1.0);
    o.extend(cub_head(cfg, &h, true));
    let fin = cfg.pick(0.34, 0.45);
    o.push(add(h.ell([0.2, -2.75, -1.35], [2.3, cfg.pick(0.65, 0.75), 0.85]), 0.05));
    for z in [-0.6, -2.1] {
        o.push(add(h.cone([2.2, -2.75, -1.35], [3.4, -2.75, z], 0.42, fin), 0.1));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1537);
    let rng = &mut rng;
    let [x0, x1, y0] = WALK;
    let seat = bear_frame().c;
    let piles = [[x0 + 1.2, y0 + 2.0, 1.4], [x1 - 1.2, y0 + 2.0, 1.4], [-9.0, -17.7, 1.6], [seat[0], seat[1], 5.4]];
    let weir = union(&[
        water(cfg, 2.0, 2.0, &piles, 1537),
        bank(cfg, [-25.2, 25.2, 0.4, 25.2], LAND, 6.0, 1538),
        fences(cfg, rng),
        // the trap lies at the point, its mouth in the gap
        trap(cfg, PX + 0.4, PY, 4.4, 11.0, 3.0, 1.0, Some(0.0)),
        // two fish wait their turn behind the one that jumps
        swimmer(cfg, WAITING[0][0], WAITING[0][1], WAITING[0][2]),
        swimmer(cfg, WAITING[1][0], WAITING[1][1], WAITING[1][2]),
        sculpted(cfg, &bear(cfg)),
        sculpted(cfg, &leaper(cfg)),
        sculpted(cfg, &fisher(cfg)),
        creel(cfg),
        sculpted(cfg, &cub(cfg)),
        walk(cfg, rng),
        hut(cfg, rng),
        rack(cfg, rng),
        // a spare trap stands on the bank; the basket for the catch has a new owner
        trap(cfg, 1.5, 11.6, LAND - 0.5, 9.0, 2.9, 1.0, None),
        basket(cfg, CATCH[0], CATCH[1], LAND - 0.5, 2.0, 2.7, 3.8, 3, Some(rng)),
        reeds(cfg, 2.2, 3.4, 5, rng, 3.4, 1.2, [7.0, 10.0]),
        egg(cfg, v(21.0, -21.4, WATER), v(2.4, 1.9, 1.5)),
        egg(cfg, v(-21.4, 4.2, LAND - 2.4), v(1.9, 1.6, 1.5)),
    ]);
    let (roof, _) = gable_roof(cfg, W, D, Z0 + H, rng, 45.0, "thatch", 1.2, 1.0, T, "plank", None, None, 2.8, None);
    filled(vec![("weir", weir), ("roof", roof.translate(HX, HY, 0.0))])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }

    fn volume(a: &Manifold, b: &Manifold) -> f64 {
        (a ^ b).volume()
    }

    /// Bear, cub, fisherman and the jumping fish are one body each without a sealed hollow and rest on what they sit or stand on.
    /// The bear's elbows lie on both fences, and nobody touches the heron, the trap, the rack or the hut.
    #[test]
    fn everybody_has_a_place() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1537);
            let [bear, fish, cub, man] = [bear(cfg), leaper(cfg), cub(cfg), fisher(cfg)].map(|o| sculpted(cfg, &o));
            let creel = creel(cfg);
            let catch = basket(cfg, CATCH[0], CATCH[1], LAND - 0.5, 2.0, 2.7, 3.8, 3, Some(rng));
            let (with_creel, with_catch) = (&man + &creel, &cub + &catch);
            for (name, m) in [
                ("bear", &bear), ("fish", &fish), ("cub", &cub), ("fisherman", &man), ("basket", &creel),
                ("fisherman with basket", &with_creel), ("cub with basket", &with_catch),
            ] {
                let bodies: Vec<f64> = m.decompose().iter().map(Manifold::volume).filter(|x| x.abs() > 1e-3).collect();
                assert!(bodies.len() == 1 && bodies[0] > 0.0, "{name}, fdm {fdm}: {bodies:?}");
                let b = bounds(m);
                assert!(b[0] > -25.0 && b[1] > -25.0 && b[2] > 0.4 && b[3] < 25.0 && b[4] < 25.0, "{name}, fdm {fdm}: {b:.1?}");
            }

            let river = bx(-25.0, 25.0, -25.0, 0.0, 0.0, WATER);
            assert!(volume(&bear, &river) > 20.0 && volume(&fish, &river) > 1.0, "not in the water, fdm {fdm}");
            let land = bank(cfg, [-25.2, 25.2, 0.4, 25.2], LAND, 6.0, 1538);
            assert!(volume(&cub, &land) > 2.0 && volume(&catch, &land) > 1.0, "not on the bank, fdm {fdm}");
            let walk = walk(cfg, rng);
            for s in [-1.0, 1.0] {
                let c = fisher_frame().p(1.75 * s, -0.4, 0.0);
                let boot = &man ^ &bx(c[0] - 1.8, c[0] + 1.8, c[1] - 2.4, c[1] + 2.4, 0.0, WZ);
                assert!(volume(&boot, &walk) > 0.05, "boot {s} in the air, fdm {fdm}");
            }

            let weir = fences(cfg, rng);
            let half = |y0: f64, y1: f64| &weir ^ &bx(-8.0, 3.0, y0, y1, 0.0, 12.0);
            for (name, part) in [("front", half(-20.0, -10.4)), ("back", half(-10.4, 0.0))] {
                let elbow = &(&part ^ &bear) ^ &bx(-8.0, 3.0, -25.0, 5.0, TOP - 1.5, 12.0);
                assert!(elbow.volume() > 0.3, "elbow at the {name} fence, fdm {fdm}");
            }
            let bird = heron(cfg, &Local::new(v(-9.0, -17.7, 13.2), rot(0.0, 0.0, 200.0), 1.0));
            assert!(volume(&bear, &bird) == 0.0, "heron and bear, fdm {fdm}");
            let basket_trap = trap(cfg, PX + 0.4, PY, 4.4, 11.0, 3.0, 1.0, Some(0.0));
            assert!(volume(&bear, &basket_trap) == 0.0, "bear in the trap, fdm {fdm}");
            assert!(volume(&bear, &fish) == 0.0, "the fish is there already, fdm {fdm}");
            for [x, y, a] in WAITING {
                let m = swimmer(cfg, x, y, a);
                assert!(volume(&m, &weir) == 0.0 && volume(&m, &bear) == 0.0 && volume(&m, &fish) == 0.0, "queue at {y}, fdm {fdm}");
            }

            let spare = trap(cfg, 1.5, 11.6, LAND - 0.5, 9.0, 2.9, 1.0, None);
            let (hut, rack) = (hut(cfg, rng), rack(cfg, rng));
            for (name, m) in [("walk", &walk), ("trap", &spare), ("rack", &rack)] {
                assert!(volume(&with_catch, m) == 0.0, "cub and {name}, fdm {fdm}");
            }
            assert!(volume(&spare, &hut) == 0.0, "trap in the hut, fdm {fdm}");
            // the basket is empty
            let k = fisher_frame();
            let mouth = k.p(CREEL[0], CREEL[1] + 1.0, CREEL[2] + 3.2);
            assert!(volume(&with_creel, &egg(cfg, mouth, v(1.2, 1.2, 1.0))) < 0.01, "basket, fdm {fdm}");
        }
    }
}
