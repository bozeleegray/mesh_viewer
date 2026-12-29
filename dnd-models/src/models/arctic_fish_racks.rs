//! Fish Drying Racks (2x1). Piece: base. In the middle bay the owner has hung up a goblin who stole from the racks, by the
//! hood of his coat tied over the top rail. He still hugs the largest fish. An arctic fox on its hind legs has the tail of
//! it in its teeth, with a paw on his foot. The goblin's sack lies in the snow in front of them.
use crate::geom::{V3, rot, v};
use crate::kits::arctic_village::{G, H, drift, lying_fish, snow_cap};
use crate::kits::desert::basket;
use crate::kits::goblin::{Mood, head_ears};
use crate::kits::limbs::FlatCone;
use crate::kits::place::{Local, facing, frame};
use crate::kits::swamp::round_pile;
use crate::kits::village::{bevel_plate, bx, chain, cyl, diff, flat_rod, hull, rod, solid, sphere, union};
use crate::kits::village_props::stilts_lashing;
use crate::kits::village_terrain::SNOW;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Op, Ring, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// post x positions: 12.7 mm pitch, quarter-square offset
const XP: [f64; 4] = [-19.05, -6.35, 6.35, 19.05];
/// rail radius
const RR: f64 = 0.8;
/// rail centre heights (low, middle, top)
const ZR: [f64; 3] = [SNOW + 5.0, SNOW + 13.5, SNOW + 22.0];
/// rail ends
const XE: f64 = G - 0.15;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 195;
    let mut rng = Rng::new(seed);
    let (hx, hy) = (G, H);
    let keep = union(
        &[
            vec![bx(-hx, hx, -2.5, 2.5, 0.0, 40.0)],
            XP.into_iter().map(|x| bx(x - 2.0, x + 2.0, -hy, hy, 0.0, 40.0)).collect::<Vec<_>>(),
            // level snow under the goblin and the fox
            vec![bx(-5.0, 6.0, -11.8, -2.5, 0.0, 40.0)],
            vec![cyl(-12.0, -7.5, 0.0, 3.6, 40.0, cfg.seg(24)), cyl(12.5, -7.5, 0.0, 4.0, 40.0, cfg.seg(24))],
        ]
        .concat(),
    );
    let mut parts = vec![rect_snow_plate(cfg, hx, hy, &mut rng, &keep)];
    let zt = ZR[2];
    let pr = 1.3;
    let br = cfg.r_haft(0.6);
    for x in XP {
        parts.push(round_pile(cfg, x, 0.0, SNOW - 0.4, zt - RR + 0.2, pr, &mut rng, false));
        // fork prongs either side of the top rail
        for sy in [-1.0, 1.0] {
            parts.push(rod(v(x, 0.0, zt - RR - 0.6), v(x, sy * 1.7, zt + 2.2), cfg.pick(0.5, 0.55), cfg.seg(12)));
            // raking props from the ground up to the middle rail
            parts.push(rod(v(x, sy * 8.6, SNOW - 0.3), v(x, sy * 0.6, ZR[1] - 1.2), br, cfg.seg(12)));
            parts.push(drift(cfg, x, sy * 8.4, SNOW - 0.1, 1.6, 1.3, 1.0, 90.0));
        }
        for &z in &ZR[..2] {
            parts.push(stilts_lashing(cfg, x, 0.0, z - 0.9, pr * 1.02, 2));
        }
        // windward drift at the foot
        parts.push(drift(cfg, x, 0.9, SNOW - 0.1, 2.6, 1.8, cfg.pick(1.3, 1.4), 90.0));
        parts.push(snow_cap(cfg, x, 0.0, SNOW - 0.1, pr + 1.1, pr + 1.1, 1.0));
    }
    for z in ZR {
        parts.push(rod(v(-XE, 0.0, z), v(XE, 0.0, z), RR, cfg.seg(16)));
    }
    for (i, x) in fish_xs().into_iter().enumerate() {
        // the goblin hangs in place of the three in the middle
        if x.abs() > 4.0 {
            parts.push(hung_fish(cfg, x, ZR[2], ZR[1], i));
        }
        parts.push(hung_fish(cfg, x, ZR[1], ZR[0], i + 5));
    }
    // snow on the top rail, between the tails
    for (x, l) in [(-14.2, 0.9), (-11.2, 1.0), (-3.6, 1.5), (3.7, 1.3), (11.2, 0.9), (14.2, 1.0)] {
        parts.push(sphere(1.0, cfg.seg(20)).scale(l, 0.75, 0.6).translate(x, 0.0, ZR[2] + RR - 0.1));
    }
    parts.push(actors(cfg));
    parts.push(sack(cfg));
    // basket of fish and the gutting block in front
    parts.push(basket(cfg, -12.0, -7.5, SNOW - 0.1, 3.0, 2.6, false));
    // catch filling the basket
    parts.push(cyl(-12.0, -7.5, SNOW, 3.0 - cfg.pick(0.6, 1.0) + 0.05, 1.4, cfg.seg(32)));
    for (i, [dx, dy, yaw]) in [[-0.5, -0.6, 20.0], [0.5, 0.7, 200.0]].into_iter().enumerate() {
        parts.push(lying_fish(cfg, -12.0 + dx, -7.5 + dy, SNOW + 1.3 + i as f64 * 0.5, yaw, 4.4));
    }
    parts.push(gut_block(cfg, 12.5, -7.5));
    Ok(Built { pieces: vec![("base", &union(&parts) ^ &bx(-hx, hx, -hy, hy, 0.0, 200.0))], info: Vec::new() })
}

/// One half of a split fish hanging on side (+1 / -1 in Y) from the rail at zt to the rail at zb
/// (rail centers), touching both rails: a thin tapered slab with a raised backbone and scored flesh.
/// `w`: its width, 1 for the usual one.
fn split_half(cfg: &Cfg, xc: f64, side: f64, zt: f64, zb: f64, w: f64) -> Manifold {
    let t = cfg.pick(0.9, 1.2);
    let y0 = side * (RR + t / 2.0 - 0.2);
    let s = sphere(1.0, cfg.seg(16));
    let l = zt - zb;
    let prof = [[0.0, 0.5], [0.18, 1.05], [0.5, 1.25], [0.82, 1.0], [1.0, 0.75]];
    let mut body = hull(
        &prof.iter().copied().map(|[f, hw]| s.scale(hw * w, t / 2.0, 0.6).translate(xc, y0, zt - f * l)).collect::<Vec<_>>(),
    );
    let yo = y0 + side * (t / 2.0 - 0.05);
    if !cfg.fdm {
        // cuts from the backbone outward and down, as deep as the slab stays firm
        let mut cuts = Vec::new();
        for f in [0.3, 0.44, 0.58, 0.72] {
            for sx in [-1.0, 1.0] {
                let z = zt - f * l;
                let end = v(xc + sx * 0.85 * w, y0 + side * 0.31 * t, z - 0.55);
                cuts.push(rod(v(xc, y0 + side * 0.5 * t, z), end, 0.16, 8));
            }
        }
        body = diff(&body, &cuts);
    }
    let spine =
        flat_rod(cfg, v(xc, yo, zt - 1.6), v(xc, yo, zb + 1.4), cfg.pick(0.35, 0.55), cfg.pick(0.25, 0.4), v(0.0, side, 0.0));
    union(&[body, spine])
}

/// Split fish over the rail at zt, its tail on top; `i` varies its width and how the tail stands.
fn hung_fish(cfg: &Cfg, xc: f64, zt: f64, zb: f64, i: usize) -> Manifold {
    let w = [1.0, 0.86, 1.04, 0.92, 0.82, 0.97, 0.88][i % 7];
    let lean = [0.0, 0.3, -0.2, 0.15, -0.35][i % 5];
    let t = cfg.pick(0.8, 1.1);
    let s = sphere(1.0, cfg.seg(12)).scale(0.4, t / 2.0, 0.4);
    let zf = zt + RR - 0.3;
    // two lobes with a notch between them
    let lobe = |sx: f64| {
        let (root, tip) = (s.translate(xc, 0.0, zf), s.translate(xc + lean + sx, 0.0, zf + 1.6 - 0.4 * sx * lean));
        hull(&[root, tip, s.translate(xc + 0.5 * lean + 0.15 * sx, 0.0, zf + 0.8)])
    };
    union(&[split_half(cfg, xc, -1.0, zt, zb, w), split_half(cfg, xc, 1.0, zt, zb, w), lobe(-1.0), lobe(1.0)])
}

/// Point at the height z over the snow.
fn on_snow(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, SNOW + z)
}

/// The goblin, the fish he will not let go of, and the fox at the other end of it.
fn actors(cfg: &Cfg) -> Manifold {
    // fish: broad side to the front, z of its frame toward the tail
    let (head, tail) = (on_snow(-3.0, -5.0, 14.2), on_snow(1.1, -6.1, 8.4));
    let fish = Local::new(head.lerp(tail, 0.5), frame(tail - head, v(0.1, -1.0, 0.0)), 1.0);
    let mut o = goblin(cfg);
    o.extend(stolen_fish(cfg, &fish));
    o.extend(arms(cfg, &fish));
    o.extend(fox(cfg, &fish));
    solid(Field::from_ops(&o, cfg.vox(0.1), 0.5))
}

/// Where the goblin's ankle is that the fox has a paw on.
const ANKLE: V3 = v(1.5, -4.0, SNOW + 5.6);

/// Goblin without his arms.
fn goblin(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(on_snow(0.0, -3.0, 6.0), rot(0.0, 0.0, 6.0), 0.95);
    // the head comes first: what it cuts out must not touch the clothes. Eyes shut, teeth clenched: he pulls.
    let h = Local::new(k.p(0.0, -0.35, 11.2), rot(12.0, 5.0, 14.0), 0.95);
    let mut o = head_ears(cfg, &h, Mood::Wince, [[3.7, 0.9, 1.8], [3.9, 0.9, -0.5]]);

    let folds = {
        let n = Noise3::new(1.3, 2417);
        move |p: V3| 0.13 * n.at(v(p[0], p[1], 0.45 * p[2]))
    };
    // trousers with a rope belt; the coat has ridden up and leaves the belly bare
    let mut b = vec![
        add(k.ell([0.0, 0.3, 4.5], [1.85, 1.6, 1.35]), 0.15),
        add(k.ell([0.0, -0.15, 5.9], [1.75, 1.7, 1.45]), 0.1),
        add(Ring(k.p(0.0, 0.05, 5.0), k.dir(0.0, 0.0, 1.0), 1.5 * k.s, cfg.pick(0.27, 0.45)), 0.05),
        add(Displace(k.ell([0.0, 0.0, 8.0], [2.3, 1.8, 1.95]), folds.clone(), 0.15), 0.1),
    ];
    let fur = {
        let n = Noise3::new(0.6, 78);
        let amp = cfg.pick(0.2, 0.08);
        move |p: V3| amp * n.at(p)
    };
    b.push(add(Displace(Ring(k.p(0.0, -0.05, 6.75), k.dir(0.0, 0.0, 1.0), 1.7 * k.s, 0.42), fur.clone(), 0.25), 0.1));

    // the hood, pulled up behind his head by his own weight, laid over the rail and tied below it
    let rail = v(0.0, 0.0, ZR[2]);
    let knot = rail + v(0.0, -0.45, -1.75);
    for (x, y, r) in [(-1.75, -2.4, 0.75), (0.0, -1.7, 1.1), (1.75, -2.4, 0.75)] {
        let line = [on_snow(x, y, 14.3), on_snow(0.72 * x, 0.3 * y - 0.6, 17.6), knot + v(0.22 * x, 0.0, 0.0)];
        b.push(add(Displace(Tube::new(&line, &[r, 0.9 * r, 0.6], false), folds.clone(), 0.15), 0.35));
    }
    for x in [-0.65, 0.0, 0.65] {
        b.push(add(Ring(rail + v(x, 0.0, 0.0), v(1.0, 0.0, 0.0), RR + 0.3, 0.5), 0.2));
        b.push(add(Cone(knot + v(0.3 * x, 0.1, -0.1), rail + v(x, -0.2, -1.0), 0.55, 0.5), 0.2));
    }
    // the point of the hood hangs down behind
    b.push(add(Cone(rail + v(0.2, 1.0, 0.0), rail + v(0.5, 1.45, -2.6), 0.75, cfg.pick(0.35, 0.5)), 0.3));
    let cord = cfg.pick(0.3, 0.45);
    for dz in cfg.choose(vec![-0.25, 0.25], vec![0.0]) {
        b.push(add(Ring(knot + v(0.0, 0.1, dz), v(0.0, 0.0, 1.0), 0.8, cord), 0.05));
    }
    b.push(add(Cone(knot + v(0.3, -0.7, 0.0), knot + v(0.75, -0.85, -1.4), cord, cord), 0.08)); // loose end
    // his back rests on the middle rail
    b.push(add(Cone(k.p(0.0, 0.6, 7.9), v(0.0, -0.4, ZR[1]), 1.2, 0.9), 0.3));
    o.extend(b);

    // legs: the right one hangs, the fox has a paw on the left one
    let toe = cfg.pick(0.3, 0.5);
    for (hip, knee, ankle, point) in [
        (k.p(-0.95, 0.2, 4.3), on_snow(-1.35, -3.8, 7.6), on_snow(-1.3, -3.3, 5.2), v(-0.2, -0.75, -0.8)),
        (k.p(0.95, 0.2, 4.3), on_snow(1.6, -4.4, 7.8), ANKLE, v(0.15, -0.95, -0.35)),
    ] {
        let fwd = point.unit();
        let side = fwd.cross(v(0.0, 0.0, 1.0)).unit();
        o.push(add(Displace(Cone(hip, knee, 1.0, 0.75), folds.clone(), 0.15), 0.3));
        let cuff = knee.lerp(ankle, 0.4);
        o.push(add(Cone(knee, cuff, 0.76, 0.72), 0.1));
        o.push(add(Ring(cuff, (ankle - knee).unit(), 0.55, 0.28), 0.06)); // ragged end of the trousers
        o.push(add(Cone(cuff, ankle, 0.5, 0.45), 0.08));
        o.push(add(Sphere(ankle - fwd * 0.35 - v(0.0, 0.0, 0.25), 0.48), 0.15)); // heel
        let ball = ankle + fwd * 1.1 - v(0.0, 0.0, 0.2);
        o.push(add(Cone(ankle, ball, 0.48, 0.55), 0.15));
        for d in cfg.choose(vec![-0.55, 0.0, 0.55], vec![-0.42, 0.42]) {
            let root = ball + side * d;
            o.push(add(Cone(root, root + (fwd + side * (0.35 * d)) * 1.0, toe * 1.15, toe), 0.08));
        }
    }
    o
}

/// The largest fish of the rack, whole. Its frame: x across, y toward the viewer, z toward the tail.
fn stolen_fish(cfg: &Cfg, f: &Local) -> Vec<Op> {
    let amp = cfg.pick(0.07, 0.0);
    let g = *f;
    // rows of scales behind the gills
    let scales = move |p: V3| {
        let q = g.local(p);
        let row = q[2] / 0.5;
        let shift = if row.floor().rem_euclid(2.0) < 1.0 { 0.0 } else { 0.5 };
        let arc = (std::f64::consts::PI * (q[0] / 0.55 + shift)).sin().abs();
        if q[2] < -1.7 { 0.0 } else { -amp * (row + 0.4 * arc).rem_euclid(1.0) }
    };
    let mut o = vec![
        add(Displace(f.ell([0.0, 0.0, -0.4], [1.2, 0.85, 3.4]), scales, 0.1), 0.05),
        add(f.cone([0.0, 0.0, 1.4], [0.0, 0.0, 3.7], 0.72, 0.5), 0.3),
        add(f.cone([0.0, 0.0, -2.2], [0.05, 0.0, -3.7], 0.75, 0.42), 0.25), // snout
    ];
    let fin = cfg.pick(0.6, 1.0);
    let flat = f.dir(1.0, 0.0, 0.0);
    for s in [-1.0, 1.0] {
        // tail, back and belly fins
        o.push(add(FlatCone::new(f.p(0.1 * s, 0.0, 3.5), f.p(1.15 * s, 0.0, 5.2), 0.5, 0.4, fin, flat), 0.1));
        o.push(add(FlatCone::new(f.p(0.8 * s, 0.0, 0.2), f.p(1.45 * s, 0.0, 1.5), 0.5, 0.35, fin, f.dir(0.0, 0.0, 1.0)), 0.1));
    }
    o.push(add(f.sphere([-0.3, 0.45, -3.0], cfg.pick(0.27, 0.34)), 0.03)); // eye
    if !cfg.fdm {
        o.push(sub(f.sphere([-0.3, 0.76, -3.05], 0.12), 0.02));
        o.push(sub(f.vine(&[[-0.75, 0.55, -2.3], [0.0, 0.92, -1.95], [0.75, 0.55, -2.3]], &[0.12, 0.15, 0.12]), 0.05)); // gill
        o.push(sub(f.cone([-0.3, 0.45, -3.75], [0.35, 0.42, -3.6], 0.1, 0.1), 0.03)); // mouth
    }
    o
}

/// The goblin's arms, both hands across the front of the fish.
fn arms(cfg: &Cfg, f: &Local) -> Vec<Op> {
    let mut o = Vec::new();
    let (r, n) = (cfg.pick(0.3, 0.45), cfg.choose(4, 2));
    // x of the frame of the fish toward the side of the hand, and the hand's place along the fish
    let left = f.dir(1.0, 0.0, 0.0)[0].signum();
    for (s, along, elbow) in [(-1.0, 0.45, on_snow(-3.5, -4.9, 10.6)), (1.0, -1.35, on_snow(3.4, -4.9, 12.3))] {
        let x = s * left;
        let palm = [1.4 * x, 0.1, along];
        let wrist = f.p(1.75 * x, -0.1, along);
        let shoulder = on_snow(1.75 * s, -3.2, 14.0);
        o.push(add(Cone(shoulder, elbow, 1.0, 0.82), 0.3));
        o.push(add(Cone(elbow, elbow.lerp(wrist, 0.55), 0.82, 0.78), 0.12));
        o.push(add(Ring(elbow.lerp(wrist, 0.55), (wrist - elbow).unit(), 0.6, 0.32), 0.08));
        o.push(add(Cone(elbow, wrist, 0.55, 0.45), 0.1));
        o.push(add(f.ell(palm, [0.45, 0.65, 0.85]), 0.15));
        for i in 0..n {
            let z = along + (f64::from(i) - 0.5 * f64::from(n - 1)) * cfg.pick(0.52, 0.95);
            let line = [[1.4 * x, 0.45, z], [0.95 * x, 0.92, z], [0.3 * x, 1.12, z + 0.05], [-0.25 * x, 1.05, z + 0.1]];
            for w in line.windows(2) {
                o.push(add(f.cone(w[0], w[1], r, r), 0.05));
            }
            o.push(add(f.sphere(line[1], 1.15 * r), 0.05)); // knuckle
        }
        // thumb along the edge of the fish, on the side of its head
        o.push(add(f.cone([1.35 * x, 0.35, along - 0.7], [0.75 * x, 0.85, along - 1.35], 1.1 * r, r), 0.08));
    }
    o
}

/// Arctic fox on its hind legs, the tail of the fish between its teeth.
fn fox(cfg: &Cfg, fish: &Local) -> Vec<Op> {
    let fluff = {
        let n = Noise3::new(0.7, 41);
        let amp = cfg.pick(0.17, 0.06);
        move |p: V3| amp * n.at(v(1.3 * p[0], 1.3 * p[1], 0.6 * p[2]))
    };
    // the head in line with the fish, which it pulls toward itself; rolled so that the jaws close on the flat of the tail
    // and the face turns to the viewer
    let skull = fish.p(0.0, 0.1, 6.5);
    let pull = fish.dir(0.0, 0.0, 1.0);
    let h = Local::new(skull, facing(-pull, v(0.35, -1.0, 0.2)), 1.0);
    let (hips, chest) = (on_snow(4.0, -8.1, 1.9), on_snow(3.6, -7.5, 4.3));
    let body = [hips, hips.lerp(chest, 0.5) + v(0.15, -0.1, 0.0), chest, skull.lerp(chest, 0.35)];
    let mut o = vec![
        add(Displace(Tube::new(&body, &[1.25, 1.02, 1.12, 0.88], false), fluff.clone(), 0.2), 0.1),
        // brush, round the hind feet on the side of the viewer
        add(
            Displace(
                Tube::new(
                    &[
                        hips + v(0.3, -0.7, -0.6),
                        on_snow(4.6, -9.9, 0.8),
                        on_snow(3.4, -10.9, 0.75),
                        on_snow(1.9, -11.0, 0.7),
                        on_snow(1.0, -10.7, 0.6),
                    ],
                    &[0.6, 0.85, 0.95, 0.8, cfg.pick(0.35, 0.5)],
                    false,
                ),
                fluff.clone(),
                0.2,
            ),
            0.15,
        ),
        add(h.ell([0.0, 0.0, 0.0], [1.02, 1.0, 0.88]), 0.2),
        // jaws above and below the tail
        add(h.cone([0.0, -0.6, 0.1], [0.0, -1.85, 0.12], 0.55, cfg.pick(0.36, 0.45)), 0.15),
        add(h.cone([0.0, -0.5, -0.45], [0.0, -1.5, -0.55], 0.45, cfg.pick(0.3, 0.42)), 0.1),
        add(h.sphere([0.0, -2.05, 0.28], cfg.pick(0.26, 0.38)), 0.04),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(Displace(h.ell([0.75 * s, 0.1, -0.3], [0.4, 0.65, 0.6]), fluff.clone(), 0.2), 0.12)); // ruff
        // short round ears, laid back
        o.push(add(h.cone([0.6 * s, 0.35, 0.6], [0.88 * s, 0.95, 1.2], 0.5, cfg.pick(0.32, 0.45)), 0.1));
        if !cfg.fdm {
            o.push(sub(h.cone([0.7 * s, 0.2, 0.95], [0.88 * s, 0.6, 1.3], 0.2, 0.15), 0.05));
            o.push(sub(h.cone([0.25 * s, -0.8, 0.6], [0.75 * s, -0.5, 0.42], 0.14, 0.11), 0.04)); // eye, shut tight
        }
    }
    // legs: `ahead` toward the goblin, `wide` to the side
    let ahead = v(-0.93, 0.37, 0.0);
    let wide = v(0.37, 0.93, 0.0);
    let axes = frame(v(0.0, 0.0, 1.0), wide); // first axis along `ahead` or against it
    let leg = cfg.r_haft(0.42);
    for s in [-1.0, 1.0] {
        let hip = hips + wide * (0.75 * s);
        o.push(add(Ellipsoid(hip + ahead * 0.35 - v(0.0, 0.0, 0.2), v(1.05, 0.6, 1.1), axes), 0.2));
        let heel = v(hip[0], hip[1], SNOW + 0.45) - ahead * 0.35 + wide * (0.1 * s);
        o.push(add(Cone(hip + ahead * 0.6 - v(0.0, 0.0, 0.8), heel, 0.55, leg), 0.15));
        o.push(add(Cone(heel - v(0.0, 0.0, 0.1), heel + ahead * 1.6 - v(0.0, 0.0, 0.1), 0.42, 0.5), 0.12));
    }
    // forelegs: one paw on the goblin's foot, the other one paddles
    let paw = ANKLE + v(0.35, -0.75, 0.0);
    let (a, b) = (chest + wide * 0.6 + ahead * 0.5, chest - wide * 0.6 + ahead * 0.5);
    let elbow = a.lerp(paw, 0.5) - v(0.0, 0.0, 0.5);
    o.push(add(Cone(a, elbow, 0.62, leg), 0.2));
    o.push(add(Cone(elbow, paw, leg, leg), 0.08));
    o.push(add(Sphere(paw, 0.52), 0.08));
    let (bend, end) = (b + ahead * 1.1 - v(0.0, 0.0, 0.5), b + ahead * 1.6 - v(0.0, 0.0, 1.4));
    o.push(add(Cone(b, bend, 0.62, leg), 0.2));
    o.push(add(Cone(bend, end, leg, 0.5), 0.08));
    o
}

/// The goblin's sack where he dropped it: two fish have slid out of it.
fn sack(cfg: &Cfg) -> Manifold {
    let c = on_snow(-3.0, -7.0, 0.0);
    let seg = cfg.seg(28);
    let s = sphere(1.0, seg);
    let belly = hull(&[
        s.scale(1.5, 1.3, 0.95).translate(-0.3, 0.6, 0.75),
        s.scale(1.0, 0.9, 0.7).translate(0.0, -0.8, 0.6),
    ]);
    // the mouth of the sack: a rolled edge, open to the front
    let edge: Vec<V3> = (0..=12)
        .map(|i| {
            let a = f64::from(i) * std::f64::consts::PI / 6.0;
            v(1.05 * a.cos(), -1.6 - 0.1 * (3.0 * a).sin(), 0.65 + 0.75 * a.sin())
        })
        .collect();
    let mouth = chain(&edge, &[cfg.pick(0.32, 0.5)], cfg.seg(12));
    let neck = hull(&[
        s.scale(0.95, 0.3, 0.7).translate(0.0, -1.4, 0.6),
        s.scale(0.9, 0.5, 0.65).translate(0.0, -0.7, 0.6),
    ]);
    let bag = union(&[belly, neck, mouth]).rotate(0.0, 0.0, -12.0).translate(c[0], c[1], c[2]);
    let bag = &bag ^ &bx(-6.0, 0.0, -12.0, 0.0, SNOW - 0.2, SNOW + 6.0);
    union(&[
        bag,
        lying_fish(cfg, -3.3, -9.6, SNOW - 0.05, 78.0, 4.4),
        lying_fish(cfg, -1.7, -9.3, SNOW - 0.05, 118.0, 3.9),
    ])
}

/// Fish positions along the rails: three per bay at 3.0 mm pitch and one in each end bay, all at
/// least 2.9 mm clear of every post, symmetric about the center.
fn fish_xs() -> Vec<f64> {
    // one in each end bay
    let mut xs = vec![-22.9, 22.9];
    for (a, b) in XP[..3].iter().copied().zip(XP[1..].iter().copied()) {
        let c = (a + b) / 2.0;
        xs.extend([c - 3.0, c, c + 3.0]);
    }
    xs.sort_by(f64::total_cmp);
    xs
}

fn rect_snow_plate(cfg: &Cfg, hx: f64, hy: f64, rng: &mut Rng, keep: &Manifold) -> Manifold {
    let mut parts = vec![bevel_plate(-hx, hx, -hy, hy, SNOW, 0.6)];
    for _ in 0..5 {
        let (a, b, c) = (rng.uniform(4.0, 7.0), rng.uniform(2.0, 3.0), rng.uniform(0.8, 1.3));
        for _ in 0..100 {
            let x = rng.uniform(-hx + 1.0 + a, hx - 1.0 - a);
            let y = rng.uniform(-hy + 1.0 + b, hy - 1.0 - b);
            let m =
                sphere(1.0, cfg.seg(32)).scale(a, b, c).rotate(0.0, 0.0, rng.uniform(-20.0, 20.0)).translate(x, y, SNOW - 0.2);
            if (&m ^ keep).is_empty() {
                parts.push(m);
                break;
            }
        }
    }
    union(&parts)
}

/// Log-round gutting block with a knife and a fish lying on top.
fn gut_block(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let (r, h) = (2.8, 3.2);
    let blk = cyl(x, y, SNOW - 0.2, r, h + 0.2, cfg.seg(32));
    let zt = SNOW + h;
    let mut parts = vec![blk.clone()];
    if !cfg.fdm {
        parts = vec![diff(
            &blk,
            &[&cyl(x, y, zt - 0.25, r - 0.6, 0.5, cfg.seg(32)) - &cyl(x, y, zt - 1.0, r - 0.95, 2.0, cfg.seg(32))],
        )];
    }
    let bt = cfg.pick(0.7, 1.1);
    let s = sphere(1.0, cfg.seg(16));
    let blade = hull(&[
        s.scale(0.6, 0.6, bt / 2.0).translate(0.0, 0.0, 0.0),
        s.scale(0.6, 0.35, bt / 2.0).translate(3.2, -0.25, 0.0),
        s.scale(0.3, 0.3, bt / 2.0).translate(4.2, 0.2, 0.0),
    ]);
    let rh = cfg.pick(0.55, 0.6);
    let handle = rod(v(-3.0, 0.0, 0.0), v(0.2, 0.0, 0.0), rh, cfg.seg(12));
    let knife = union(&[blade.translate(0.0, 0.0, bt / 2.0 - 0.1), handle.translate(0.0, 0.0, rh - 0.1)]);
    parts.push(knife.rotate(0.0, 0.0, 35.0).translate(x - 1.0, y - 1.2, zt));
    parts.push(lying_fish(cfg, x + 0.4, y + 1.0, zt, -15.0, 4.6));
    union(&parts)
}
