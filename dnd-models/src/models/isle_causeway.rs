//! Causeway Drawbridge (#1555), 3x1. Pieces: causeway, leaf, clip.
//!
//! A paved way through the sea, 20.4 mm wide between its kerbs, that dips so low in the middle that the surf breaks over it, and ends
//! before a gap of 23 mm. The leaf lies over the gap or stands against the posts of the gate: its axle drops into two bearings that
//! are open at the top, so it is lifted out and put back the other way. Both ends have the joint of the walls, at one height, for
//! further lengths. A duck leads her young through the surf; she has the right of way.
use crate::geom::{v, V3};
use crate::kits::capital::xz_prism;
use crate::kits::isle::*;
use crate::kits::isle_life::*;
use crate::kits::place::Local;
use crate::kits::swamp::{water_plate, WATER};
use crate::kits::underdark::filled;
use crate::kits::village::{at, bx, cyl_y, diff, hull, hull_points, prism, solid, sphere, union, G};
use crate::kits::village_arch::arch_shape;
use crate::kits::village_join::{dogbone_clip, dogbone_socket};
use crate::rng::Rng;
use crate::sdf::{add, Field};
use crate::{Built, Cfg, Manifold, Result};

/// Half the length and width of the piece.
const LONG: f64 = 1.5 * G - EDGE;
const WIDE: f64 = 0.5 * G - EDGE;
/// Road: half its clear width, its level at the ends and at the low place, and the height of the kerbs.
const ROAD: f64 = 10.2;
const HIGH: f64 = 9.0;
const LOW: f64 = 5.0;
const KERB: f64 = 1.2;
/// The road's profile: where it bends (x, z). It ends at the gap.
const BENDS: [[f64; 2]; 5] = [[-LONG, HIGH], [-30.0, HIGH], [-22.0, LOW], [-12.0, LOW], [-4.0, HIGH]];
const QUAY: f64 = 4.2;
/// The pier beyond the gap, and the ledge on it for the end of the leaf.
const PIER: f64 = 27.4;
const REST: f64 = 30.2;
/// Half the width of the body under the road, which stands out over it at 45 degrees.
const BODY: f64 = 9.4;
/// Leaf: place of its axle, half its thickness and width, half the length and the radius of the axle, its length from there.
const AXLE: [f64; 2] = [5.9, HIGH - 1.2];
const LEAF: [f64; 2] = [1.2, 9.7];
const PIN: [f64; 2] = [12.2, 1.4];
const REACH: f64 = 23.8;
/// How far the raised leaf leans back (degrees), and the underside of the beam over the gate.
const LEAN: f64 = 6.0;
const BEAM: f64 = HIGH + 30.5;
/// Joint in the road: depth, width of the bar, radius and distance of the round end, as in the walls.
const JOINT: [f64; 4] = [3.0, 2.4, 2.0, 3.6];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1555);
    let [depth, bar, r, reach] = JOINT;
    filled(vec![
        ("causeway", causeway(cfg, &mut rng)),
        ("leaf", leaf(cfg).translate(AXLE[0], 0.0, AXLE[1])),
        ("clip", dogbone_clip(cfg, 0.2, 0.0, HIGH + 0.01, 90.0, depth, bar, r, reach)),
    ])
}

/// Way between two bends: the body, and the slab on it that stands out to either side.
fn stretch([x0, z0]: [f64; 2], [x1, z1]: [f64; 2]) -> Manifold {
    let core = hull_points(&[(x0, z0), (x1, z1)].map(|(x, z)| [v(x, -BODY, 0.0), v(x, BODY, 0.0), v(x, -BODY, z), v(x, BODY, z)]).concat());
    let out = WIDE - BODY;
    let slab = hull_points(
        &[(x0, z0), (x1, z1)]
            .map(|(x, z)| {
                let low = z - 2.0 - out;
                [(BODY - 0.1, low), (WIDE, low + out), (WIDE, z), (BODY - 0.1, z)].map(|(y, z)| [v(x, -y, z), v(x, y, z)]).concat()
            })
            .concat(),
    );
    &core + &(&slab ^ &bx(-50.0, 50.0, -50.0, 50.0, 0.5, 50.0))
}

/// Kerb between two bends on both sides, `grow` high over the road.
fn kerb([x0, z0]: [f64; 2], [x1, z1]: [f64; 2]) -> Manifold {
    let one = |s: f64| {
        hull_points(
            &[(x0, z0), (x1, z1)]
                .map(|(x, z)| [(ROAD, z - 0.5), (WIDE, z - 0.5), (WIDE, z + KERB), (ROAD + 0.4, z + KERB), (ROAD, z + KERB - 0.4)].map(|(y, z)| v(x, s * y, z)))
                .concat(),
        )
    };
    &one(-1.0) + &one(1.0)
}

/// Height of the road at x, left of the gap.
fn road(x: f64) -> f64 {
    let (xs, zs): (Vec<f64>, Vec<f64>) = BENDS.iter().map(|b| (b[0], b[1])).unzip();
    crate::geom::interp(x, &xs, &zs)
}

/// The front of the posts at the height z: the raised leaf rests its crossbar on it.
fn lean_face(z: f64) -> f64 {
    let (s, c) = LEAN.to_radians().sin_cos();
    // the leaf's back lies half its thickness behind the line that rises from the axle; 0.15 mm of play
    AXLE[0] - (LEAF[0] + 0.15) / c - (z - AXLE[1]) * s / c
}

fn causeway(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut way = vec![water_plate(cfg, 3.0, 1.0, rng, &[], None, &[])];
    let mut ends = BENDS.to_vec();
    ends.push([QUAY, HIGH]);
    way.extend(ends.windows(2).map(|w| &stretch(w[0], w[1]) + &kerb(w[0], w[1])));
    way.push(&stretch([PIER, HIGH], [LONG, HIGH]) + &kerb([REST, HIGH], [LONG, HIGH]));
    // blocks beside the road with the bearings of the axle; the quay runs on under the leaf as far as they do
    let far = AXLE[0] + PIN[1] + 1.4;
    let low = AXLE[1] - PIN[1] - 0.5;
    way.push(bx(QUAY - 1.0, far, -BODY, BODY, 0.0, low));
    way.push(prism(&[[-BODY, low - 3.1], [BODY, low - 3.1], [WIDE, low], [-WIDE, low]], QUAY - 1.0, far));
    way.extend([-1.0, 1.0].map(|s| {
        let y = 0.5 * s * (ROAD + WIDE);
        let w = 0.5 * (WIDE - ROAD);
        bx(QUAY - 1.0, far, y - w, y + w, low - 0.2, HIGH + KERB)
    }));

    let g = cfg.pick(0.35, 0.55);
    let (play, open) = (cfg.pick(0.25, 0.35), 0.5 * (WIDE + ROAD));
    let mut cuts = vec![
        // bearings, a little wider at the top
        cyl_y(AXLE[0], AXLE[1], PIN[1] + play, -20.0, 20.0, cfg.seg(40)),
        xz_prism(
            &[
                [AXLE[0] - PIN[1] - play, AXLE[1]],
                [AXLE[0] + PIN[1] + play, AXLE[1]],
                [AXLE[0] + PIN[1] + play + 0.2, 20.0],
                [AXLE[0] - PIN[1] - play - 0.2, 20.0],
            ],
            -20.0,
            20.0,
        ),
        // ledge on the pier
        bx(PIER - 1.0, REST, -20.0, 20.0, HIGH - 2.0 * LEAF[0] - 0.1, HIGH + 5.0),
        dogbone_socket(cfg, [-LONG, 0.0, 180.0], HIGH, JOINT[0], JOINT[1], JOINT[2], JOINT[3]),
        dogbone_socket(cfg, [LONG, 0.0, 0.0], HIGH, JOINT[0], JOINT[1], JOINT[2], JOINT[3]),
    ];
    // flags of the level parts, slabs across the slopes
    for (x0, x1, z) in [(-LONG, -30.0, HIGH), (-22.0, -12.0, LOW), (-4.0, QUAY, HIGH), (REST, LONG, HIGH)] {
        let near_joint = [bx(-LONG - 1.0, -LONG + 6.8, -3.4, 3.4, 0.0, 30.0), bx(LONG - 6.8, LONG + 1.0, -3.4, 3.4, 0.0, 30.0)];
        cuts.push(flagstones(cfg, [x0 - 0.6, x1 + 0.6, -ROAD, ROAD], z, rng, &near_joint));
    }
    for x in [-28.0, -26.0, -24.0, -10.0, -8.0, -6.0] {
        let z = road(x);
        cuts.push(bx(x - 0.5 * g, x + 0.5 * g, 0.6 - ROAD, ROAD - 0.6, z - 0.35, z + 1.0));
    }
    // drains through the kerbs, and the joints between their stones
    for s in [-1.0, 1.0] {
        let y = s * open;
        for x in [-27.2, -19.6, -14.4, -6.8, 34.4] {
            let z = if x > 0.0 { HIGH } else { road(x) };
            cuts.push(bx(x - 0.8, x + 0.8, y - 2.0, y + 2.0, z - 0.1, z + 4.0));
        }
        let mut x = -34.6;
        while x < 1.0 {
            cuts.push(bx(x - 0.5 * g, x + 0.5 * g, s * WIDE - 0.35, s * WIDE + 0.35, 1.0, 14.0));
            x += rng.uniform(4.2, 6.4);
        }
        // a passage for fish under the high part, blind
        cuts.push(arch_shape(cfg, "round", -0.4, 1.8, 3.6, 3.6, s * BODY - 1.6, s * BODY + 1.6, 0.0, None));
    }
    let mut out = vec![diff(&union(&way), &cuts), gate(cfg)];
    out.extend(surf(cfg));
    out.push(ducks(cfg));
    &union(&out) ^ &bx(-LONG, LONG, -WIDE - 0.2, WIDE + 0.2, 0.0, 70.0)
}

/// Two posts that lean back with the raised leaf, a beam over them on braces, the winch on the beam and its chains.
fn gate(cfg: &Cfg) -> Manifold {
    let top = BEAM + 3.4;
    let deep = 3.4;
    let mut out = Vec::new();
    for s in [-1.0, 1.0] {
        let y = [s * (ROAD - 0.1), s * WIDE];
        let (y0, y1) = (y[0].min(y[1]), y[0].max(y[1]));
        let post = |z: f64, d: f64| [lean_face(z) - deep - d, lean_face(z)];
        let (a, b) = (post(HIGH - 1.0, 1.6), post(top, 0.0));
        out.push(xz_prism(&[[a[0], HIGH - 1.0], [a[1], HIGH - 1.0], [b[1], top], [b[0], top]], y0, y1));
        // iron bands
        for z in [15.0, 24.0, 33.0] {
            let f = post(z, 0.8);
            out.push(bx(f[0] - 0.3, f[1] - 0.05, y0.max(-WIDE), y1.min(WIDE), z - 0.9, z + 0.9));
        }
        // brace under the beam
        let m = lean_face(BEAM);
        let brace = [[s * ROAD, BEAM - 5.0], [s * (ROAD - 5.2), BEAM + 0.2], [s * ROAD, BEAM + 0.2]];
        out.push(prism(&crate::kits::village::ccw(&brace), m - deep + 0.9, m - 0.9));
        // cheeks of the winch
        let (c, z) = (m - 0.5 * deep - 0.4, top + 3.2);
        out.push(hull(&[bx(c - 1.7, c + 1.7, s * 5.6 - 0.7, s * 5.6 + 0.7, top - 0.2, top), cyl_y(c, z, 1.3, s * 5.6 - 0.7, s * 5.6 + 0.7, cfg.seg(28))]));
        // the chain hangs from the end of the beam along the rear of the post
        let back = |z: f64| v(lean_face(z) - deep - 0.5 - 1.6 * (top - z) / (top - HIGH + 1.0), s * 11.2, z);
        out.push(iron_chain(cfg, &[back(top - 1.0), back(20.0)], v(-1.0, 0.0, 0.0)));
    }
    let (b0, b1) = (lean_face(BEAM) - deep, lean_face(top));
    out.push(bx(b0, b1, -WIDE, WIDE, BEAM, top));
    let c = lean_face(BEAM) - 0.5 * deep - 0.4;
    out.push(winch(cfg, 4.4, 6.6).rotate(0.0, 0.0, 90.0).translate(c, 0.0, top + 3.2));
    // sign over the way: a duck
    let r = cfg.pick(0.4, 0.55);
    let z = BEAM + 1.7;
    let egg = |y: f64, dz: f64, a: f64, b: f64| crate::kits::coast::egg(cfg, v(b1, y, z + dz), v(r + 0.2, a, b));
    out.extend([egg(0.0, -0.3, 1.9, 1.0), egg(-1.7, 0.7, 0.75, 0.7), egg(-2.6, 0.55, 0.7, 0.3), egg(1.9, 0.2, 0.7, 0.4)]);
    union(&out)
}

/// The leaf, lowered, its axle in the origin: planks on two beams, iron straps, a crossbar at the end that reaches over both posts.
fn leaf(cfg: &Cfg) -> Manifold {
    let [h, w] = LEAF;
    let g = cfg.pick(0.18, 0.28);
    let boards = bx(0.0, REACH, -w, w, -h, h - 0.3);
    let gaps: Vec<Manifold> = (1..9).map(|i| PIN[1] + 0.4 + 2.5 * f64::from(i)).map(|x| bx(x - g, x + g, -w - 1.0, w + 1.0, h - 0.7, h + 1.0)).collect();
    let mut out = vec![diff(&boards, &gaps), cyl_y(0.0, 0.0, PIN[1], -PIN[0], PIN[0], cfg.seg(40))];
    // crossbar, level with the boards below
    let bar = [REACH - 2.6, REACH];
    out.push(bx(bar[0], bar[1], -PIN[0], PIN[0], -h, h));
    for s in [-1.0, 1.0] {
        // strap with a hook for the chain
        out.push(bx(0.6, REACH - 0.5, s * 6.8 - 0.9, s * 6.8 + 0.9, 0.0, h));
        out.push(at(&crate::kits::village::torus(1.1, cfg.pick(0.45, 0.6), 12, cfg.seg(28)), v(REACH - 5.0, s * 6.8, h)));
    }
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            out.extend((0..5).map(|i| sphere(0.4, 12).translate(3.4 + 3.2 * f64::from(i), s * 6.8, h)));
        }
    }
    union(&out)
}

/// The surf: waves that run in from the front over the low place, foam on the road and round the feet.
fn surf(cfg: &Cfg) -> Vec<Manifold> {
    let k = Local::new(V3::splat(0.0), crate::geom::M3::ID, 1.0);
    let tip = cfg.pick(0.5, 0.65);
    // a breaker in many ribs that run together; it falls forward onto the road
    let mut o = Vec::new();
    for i in 0..13 {
        let q = f64::from(i) / 6.0 - 1.0;
        let x = -17.0 + 5.4 * q;
        let h = 1.0 - 0.62 * q * q + 0.08 * f64::from(i % 2);
        let y = -12.0 + 0.8 * q * q;
        o.push(add(
            k.vine(
                &[[x, y + 0.3, 1.8], [x, y + 0.7, 3.4 + 2.2 * h], [x, y + 2.0, 4.6 + 4.2 * h], [x, y + 3.9, 4.6 + 3.7 * h], [x, y + 4.8, 4.9 + 0.8 * h], [x, y + 5.0, 4.7]],
                &[0.95, 1.0, 0.9, 0.75, tip, tip],
            ),
            0.35,
        ));
    }
    let breaker = solid(Field::from_ops(&o, cfg.vox(0.12), 0.6));
    let up = |m: Manifold| m.translate(0.0, 0.0, LOW - WATER);
    let mut out = vec![
        breaker,
        up(foam(cfg, &[[-22.0, -6.4], [-19.0, -5.6], [-15.6, -6.0], [-12.0, -5.4]], 0.85, 1555)),
        up(foam(cfg, &[[-21.4, 5.8], [-18.4, 7.2], [-15.0, 6.4], [-12.4, 7.4]], 0.7, 1556)),
    ];
    for s in [-1.0, 1.0] {
        let seed = if s < 0.0 { 1557 } else { 1567 };
        for (i, w) in [[-36.6, -23.0], [-11.0, 6.6], [28.4, 36.8]].into_iter().enumerate() {
            let m = 0.5 * (w[0] + w[1]);
            out.push(foam(cfg, &[[w[0], s * 10.6], [m, s * 10.9], [w[1], s * 10.6]], 0.75, seed + i as u64));
        }
    }
    // rocks under the leaf
    out.push(sea_rock(cfg, &[(v(16.4, -7.4, 1.8), v(3.4, 3.0, 3.0)), (v(20.4, -9.0, 1.8), v(2.2, 2.0, 2.0))], 1558));
    out.push(sea_rock(cfg, &[(v(14.0, 8.2, 1.8), v(2.6, 2.4, 2.4))], 1559));
    out
}

/// One duck with its feet at the origin, looking toward +X, `s` times 5 mm long.
fn duck(cfg: &Cfg, s: f64, turn: f64) -> Manifold {
    let k = Local::new(V3::splat(0.0), crate::geom::M3::ID, s);
    let head = Local::new(k.p(1.7, 0.0, 3.6), crate::geom::rot(0.0, 0.0, turn), s);
    let eye = cfg.pick(0.24, 0.3) / s;
    let mut o = vec![
        add(k.ell([0.0, 0.0, 1.5], [2.3, 1.45, 1.25]), 0.0),
        add(k.ell([0.0, 0.0, 0.4], [1.3, 1.0, 0.8]), 0.3),
        add(k.cone([-1.7, 0.0, 1.9], [-2.9, 0.0, 2.8], 0.7, 0.45), 0.3),
        add(k.cone([1.4, 0.0, 1.9], [1.7, 0.0, 3.4], 0.85, 0.7), 0.3),
        add(head.sphere([0.0, 0.0, 0.0], 1.05), 0.15),
        add(head.ell([1.35, 0.0, -0.25], [0.85, 0.6, 0.36]), 0.1),
    ];
    for q in [-1.0, 1.0] {
        o.push(add(k.ell_r([-0.4, 1.25 * q, 1.8], [1.7, 0.5, 0.85], crate::geom::rot(0.0, 10.0, 0.0)), 0.08));
        o.push(add(head.sphere([0.5, 0.75 * q, 0.35], eye), 0.02));
    }
    solid(Field::from_ops(&o, cfg.vox(0.09), 0.5))
}

/// The duck climbs toward the gate; three young follow in line, the last one stands in the surf and looks at the wave.
fn ducks(cfg: &Cfg) -> Manifold {
    let small = cfg.pick(0.58, 0.68);
    let place = |x: f64, y: f64, s: f64, turn: f64| duck(cfg, s, turn).translate(x, y, road(x) - 0.25);
    union(&[place(-6.4, 1.6, 1.0, -12.0), place(-11.4, 1.0, small, 10.0), place(-14.8, 1.8, small, -20.0), place(-18.4, 1.0, small, -100.0)])
}

/// The leaf as it stands when raised: turned about its axle until it rests against the posts.
#[cfg(test)]
fn raised(cfg: &Cfg) -> Manifold {
    leaf(cfg).rotate(0.0, -90.0 - LEAN, 0.0).translate(AXLE[0], 0.0, AXLE[1])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Raised, the leaf stands close before the posts and does not cut into them; its crossbar rests on both.
    #[test]
    fn leaf_stands_against_the_gate() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let (gate, leaf) = (gate(cfg), raised(cfg));
            assert!((&gate ^ &leaf).volume() < 0.01, "fdm {fdm}");
            // a little further back it would touch both posts
            let push = &gate ^ &leaf.translate(-0.4, 0.0, 0.0);
            assert!(bounds(&push)[1] < -ROAD && bounds(&push)[4] > ROAD, "fdm {fdm}");
        }
    }

    #[test]
    fn small_parts_are_whole() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            for (name, m) in [("gate", gate(cfg)), ("leaf", leaf(cfg)), ("duck", duck(cfg, 1.0, 20.0)), ("young", duck(cfg, 0.6, -100.0))] {
                // the two posts are held together by the beam
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
            }
        }
    }

    /// Each piece is one body; the leaf fits lowered and raised.
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let built = build(cfg).unwrap();
            assert!((&built.pieces[0].1 ^ &raised(cfg)).volume() < 0.01, "raised, fdm {fdm}");
            check_pieces(built);
        }
    }
}
