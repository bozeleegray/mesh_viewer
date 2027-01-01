//! Punt Dock (3x1): a plank dock for flat-bottomed boats on twelve log piles along the back half of
//! a water strip. The deck is three removable one-square modules at boardwalk height, each on the pins
//! of its own four piles, with planks laid across the walk. In the open water at the front two punts
//! (raked ends, thwarts, ribs and a punting pole lying in each) are tied by sagging ropes to three
//! lashed mooring posts; a second punting pole stands upright in the mud beside each punt. An otter in
//! a straw boater runs the ferry: one paw on the pole of the west punt, a finger of the other at its
//! lips. Its passenger, a frog with a hand over its mouth, hides under a lily leaf from the heron
//! that bends down from the dock (part of deck_w). The otter's two pups sleep on a bed of reeds in
//! the east punt, paw in paw. On the deck: two lashed bollards, a coiled rope, a basket of fish (a big jar in FDM builds, where the
//! 1.3 mm basket rim samples thin), a crate, a barrel, a jar and a spare pole.
//! Reeds and lily pads in the water. Pieces: base, deck_w, deck_m, deck_e.
use crate::geom::{M3, V3, rot, v};
use crate::kits::limbs::FlatCone;
use crate::kits::place::{Local, facing};
use crate::kits::sculpt::vine;
use crate::kits::swamp::{
    WATER, Z_P, barrel, basket, bollard, coil, crate_box, dock_punt, jar, lily_pad, mooring_post, reeds, walk_base,
};
use crate::kits::village::{G, at, bx, make_room, rod, solid, sphere, union};
use crate::kits::village_props::{deck, walks_rope};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Manifold, Result};

const PILE_DX: f64 = 7.5;
const Y0: f64 = -0.6;
const Y1: f64 = G / 2.0 - 0.15;
/// Top of a thwart and of the floor over the bottom of a punt (`dock_punt`; the floor of an FDM build is 0.3 mm higher).
const SEAT: f64 = 3.8;
const FLOOR: f64 = 1.3;
/// The pole the otter holds: its foot in the mud, its upper end. It leans on the gunwale.
const POLE: [V3; 2] = [v(-27.6, -11.9, 0.6), v(-26.9, -7.6, 27.0)];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(300);
    let xcs = [-G, 0.0, G];
    let pile_xy = {
        let mut o = Vec::new();
        for xc in xcs {
            for s in [-1.0, 1.0] {
                for y in [2.4, 8.4] {
                    o.push([xc + s * PILE_DX, y]);
                }
            }
        }
        o
    };
    let braces = {
        let mut o = Vec::new();
        for xc in xcs {
            for y in [2.4, 8.4] {
                o.push([[xc - PILE_DX, y], [xc + PILE_DX, y]]);
            }
        }
        o
    };
    let deco = vec![
        reeds(cfg, -34.5, -10.0, 5, &mut rng, WATER, 1.1, [6.0, 9.5]),
        reeds(cfg, 35.0, -2.5, 4, &mut rng, WATER, 1.0, [6.0, 9.0]),
        reeds(cfg, -35.0, 10.5, 4, &mut rng, WATER, 1.0, [5.0, 7.5]),
        lily_pad(cfg, -2.0, -10.8, 1.6, &mut rng),
        lily_pad(cfg, 33.0, -10.5, 1.8, &mut rng),
        lily_pad(cfg, -35.5, -4.0, 1.5, &mut rng),
    ];
    let base = walk_base(cfg, 3.0, 1.0, &pile_xy, &mut rng, &braces, &deco, None);
    let zp = WATER - 0.9;
    let pa = dock_punt(cfg, -19.5, -6.6, zp, 24.0, 8.0, 2.0);
    let pb = dock_punt(cfg, 17.5, -6.8, zp, 22.0, 8.0, -3.0);
    let top = 8.0 + cfg.pick(4.2, 4.6);
    let zt = top + 4.0;
    let posts_xy = vec![[-35.2, -3.4], [-4.2, -3.4], [33.6, -3.6]];
    let posts = posts_xy.iter().copied().map(|[x, y]| mooring_post(cfg, x, y, zt)).collect::<Vec<_>>();
    let rr = cfg.r_haft(0.55);
    // gunwale height
    let z_gw = zp + 4.0;
    let ends = vec![[-30.8, -6.8], [-8.4, -6.3], [6.9, -6.2], [28.0, -7.6]];
    let knots = ends.iter().copied().map(|[x, y]| sphere(0.95, cfg.seg(16)).translate(x, y, z_gw + 0.2)).collect::<Vec<_>>();
    let ropes = [
        knots,
        vec![
            walks_rope(cfg, [-35.2, -4.5, zt - 3.4], [-30.8, -6.8, z_gw + 0.2], 1.2, rr, 2.5),
            walks_rope(cfg, [-4.2, -4.5, zt - 3.4], [-8.4, -6.3, z_gw + 0.2], 1.2, rr, 2.5),
            walks_rope(cfg, [-3.1, -4.4, zt - 3.4], [6.9, -6.2, z_gw + 0.2], 2.0, rr, 2.5),
            walks_rope(cfg, [33.6, -4.7, zt - 3.4], [28.0, -7.6, z_gw + 0.2], 1.0, rr, 2.5),
        ],
    ]
    .concat();
    let pr = cfg.r_haft(0.55);
    let mut poles = vec![rod(POLE[0], POLE[1], pr, cfg.seg(24)), rod(v(31.2, -10.9, 0.6), v(30.4, -9.4, 25.0), pr, cfg.seg(24))];
    poles.extend(
        [POLE[1].0, [30.4, -9.4, 25.0]].into_iter().map(|q| at(&sphere(pr + 0.25, cfg.seg(16)), V3(q))).collect::<Vec<_>>(),
    );
    // frames of the two punts: x along the hull, z = 0 its underside
    let west_punt = Local::new(v(-19.5, -6.6, zp), rot(0.0, 0.0, 2.0), 1.0);
    let east_punt = Local::new(v(17.5, -6.8, zp), rot(0.0, 0.0, -3.0), 1.0);
    let animals = vec![ferryman(cfg, &west_punt), passenger(cfg, &west_punt), pups(cfg, &east_punt)];
    let (hx, hy) = (1.5 * G - 0.05, G / 2.0 - 0.05);
    let base = &union(&[vec![base.clone(), pa, pb], posts, ropes, poles, animals].concat()) ^ &bx(-hx, hx, -hy, hy, -1.0, 100.0);
    let hx_m = G / 2.0 - 0.15;
    let mut decks = Vec::new();
    let mut top = 0.0;
    for xc in xcs {
        let socks = pile_xy.iter().copied().filter(|p| (p[0] - xc).abs() < G / 2.0).collect::<Vec<_>>();
        let rect = (xc - hx_m, xc + hx_m, Y0, Y1, "x", vec!["x0", "x1", "y0", "y1"]);
        let (d, z) = deck(cfg, &[rect], &mut rng, Z_P, &socks);
        decks.push(d);
        top = z;
    }
    let zd = top - 0.1;
    let west = [
        bollard(cfg, -G - 8.0, 1.2, zd, 1.4, 4.2),
        coil(cfg, -G + 2.5, 6.5, zd, 3.2, 3),
        rod(v(-G - 10.5, 10.6, zd + 0.5), v(-G + 9.5, 11.4, zd + 0.5), cfg.r_haft(0.55), cfg.seg(24)),
        heron(cfg, top),
    ];
    let middle = [
        if cfg.fdm { jar(cfg, -3.5, 7.0, zd, 2.2, 5.2) } else { basket(cfg, -3.5, 7.0, zd, 2.4, 3.0, 3.4, 3, Some(&mut rng)) },
        crate_box(cfg, 4.5, 6.6, zd, 5.0, 8.0),
        jar(cfg, 0.8, 10.4, zd, 1.6, 4.4),
    ];
    let east =
        [bollard(cfg, G + 8.0, 1.2, zd, 1.4, 4.2), barrel(cfg, G - 4.0, 7.5, zd, 2.2, 4.6), coil(cfg, G + 4.5, 8.2, zd, 2.6, 2)];
    let mut pieces = vec![("base", base)];
    for ((name, deck), gear) in
        ["deck_w", "deck_m", "deck_e"].into_iter().zip(decks).zip([west.to_vec(), middle.to_vec(), east.to_vec()])
    {
        pieces.push((name, union(&[vec![deck], gear].concat())));
    }
    for name in ["deck_w", "deck_m", "deck_e"] {
        make_room(&mut pieces, name, "base", 60.0, 1.0);
    }
    Ok(Built { pieces, info: Vec::new() })
}

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.5))
}

/// Short wet fur: strands along z.
fn fur(cfg: &Cfg, seed: u64) -> impl Fn(V3) -> f64 + Send + Sync + Clone + 'static {
    let n = Noise3::new(0.7, seed);
    let amp = cfg.pick(0.1, 0.04);
    move |p: V3| amp * n.at(v(1.4 * p[0], 1.4 * p[1], 0.5 * p[2]))
}

/// Head of an otter, 2.7 mm wide at scale 1: broad and flat, with a blunt muzzle and small round ears.
fn otter_head(cfg: &Cfg, h: &Local, asleep: bool) -> Vec<Op> {
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.35, 1.3, 1.1]), 0.3),
        add(h.ell([0.0, -1.1, -0.25], [0.85, 0.7, 0.6]), 0.2),
        add(h.ell([0.0, -1.72, 0.08], [0.38, 0.25, 0.27]), 0.04), // nose
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([0.42 * s, -1.4, -0.32], [0.46, 0.4, 0.38]), 0.08)); // whisker pad
        o.push(add(h.ell([1.15 * s, 0.25, 0.55], [0.4, 0.3, 0.42]), 0.08));
        if !asleep {
            o.push(add(h.sphere([0.6 * s, -1.0, 0.36], cfg.pick(0.24, 0.32)), 0.03));
        } else if !cfg.fdm {
            o.push(sub(h.vine(&[[0.35 * s, -1.18, 0.38], [0.6 * s, -1.12, 0.25], [0.88 * s, -0.95, 0.38]], &[0.13; 3]), 0.03));
        }
    }
    o
}

/// The otter: it stands on the west thwart, turned to the viewer.
fn ferryman(cfg: &Cfg, punt: &Local) -> Manifold {
    let k = Local::new(punt.p(-5.28, -0.2, SEAT), rot(0.0, 0.0, -12.0), 1.0);
    let h = Local::new(k.p(-0.2, -0.55, 9.9), rot(0.0, 6.0, 14.0), 1.0);
    let coat = fur(cfg, 2419);
    let trunk = [k.p(0.0, 0.4, 1.8), k.p(0.05, 0.2, 4.0), k.p(-0.1, -0.1, 6.2), k.p(-0.2, -0.2, 8.0), k.p(-0.2, -0.3, 9.4)];
    let mut o = vec![add(Displace(vine(&trunk, &[1.75, 1.65, 1.45, 1.2, 1.05]), coat.clone(), 0.12), 0.2)];
    // tail: down behind the thwart and along the floor
    let tail = [
        k.p(0.0, 1.0, 1.4),
        k.p(0.4, 1.8, 0.7),
        punt.p(-3.6, 1.4, 3.6),
        punt.p(-1.6, 1.0, FLOOR + 0.6),
        punt.p(1.0, 0.8, FLOOR + 0.45),
    ];
    o.push(add(Displace(vine(&tail, &[1.15, 1.0, 0.85, 0.7, 0.5]), coat.clone(), 0.12), 0.3));
    let toe = cfg.pick(0.3, 0.5);
    for s in [-1.0, 1.0] {
        o.push(add(Displace(k.ell([0.9 * s, 0.15, 1.6], [1.0, 1.3, 1.5]), coat.clone(), 0.12), 0.25));
        // webbed hind foot
        let (heel, tip) = (k.p(0.85 * s, 0.3, 0.3), k.p(1.1 * s, -1.7, 0.25));
        o.push(add(FlatCone::new(heel, tip, 0.5, 0.75, cfg.pick(0.6, 1.0), k.dir(1.0, 0.0, 0.0)), 0.15));
        for x in cfg.choose(vec![-0.5, 0.0, 0.5], vec![-0.4, 0.4]) {
            o.push(add(k.cone([(0.9 + 0.3 * x) * s, -0.6, 0.35], [(1.1 + x) * s, -2.1, 0.25], toe, toe), 0.06));
        }
    }
    o.extend(otter_head(cfg, &h, false));

    // straw boater with a ribbon, a little on one side
    let hat = Local::new(h.p(0.05, 0.15, 0.85), h.r * rot(6.0, -9.0, 0.0), 1.0);
    let brim = cfg.pick(0.6, 1.0);
    o.push(add(hat.disc([0.0, 0.0, 0.0], [0.0, 0.0, brim], 1.75, 1.75, 0.12), 0.03));
    o.push(add(hat.disc([0.0, 0.0, 0.1], [0.0, 0.0, brim + 1.0], 1.1, 1.05, 0.12), 0.05));
    o.push(add(Ring(hat.p(0.0, 0.0, brim + 0.3), hat.dir(0.0, 0.0, 1.0), 1.05, 0.25), 0.03));

    // right paw round the pole
    let (r_arm, r_toe) = (cfg.r_haft(0.5), cfg.pick(0.3, 0.5));
    let up = (POLE[1] - POLE[0]).unit();
    let grip = POLE[0].lerp(POLE[1], 0.485);
    let shoulder = k.p(-1.1, -0.4, 7.5);
    let to = (shoulder - grip).perp(up).unit();
    let across = up.cross(to);
    let wrist = grip + to * 1.05 - up * 0.1;
    let elbow = shoulder.lerp(wrist, 0.5) + k.dir(-0.5, 0.0, -1.0) * 0.7;
    o.push(add(Displace(Cone(shoulder, elbow, 0.75, 0.6), coat.clone(), 0.12), 0.3));
    o.push(add(Cone(elbow, wrist, 0.6, r_arm), 0.12));
    o.push(add(Sphere(grip + to * 0.65, 0.62), 0.12));
    for z in cfg.choose(vec![-0.5, 0.0, 0.5], vec![-0.45, 0.45]) {
        for side in [-1.0, 1.0] {
            let c = grip + up * z;
            let line =
                [c + to * 0.5 + across * (0.55 * side), c + across * (0.75 * side), c - to * 0.55 + across * (0.45 * side)];
            o.push(add(Tube::new(&line, &[r_toe; 3], false), 0.05));
        }
    }
    // left paw at the lips
    let (shoulder, elbow, palm) = (k.p(1.05, -0.4, 7.5), k.p(2.1, -1.7, 6.5), h.p(0.55, -1.85, -1.35));
    o.push(add(Displace(Cone(shoulder, elbow, 0.75, 0.58), coat, 0.12), 0.3));
    o.push(add(Cone(elbow, palm, 0.58, r_arm), 0.12));
    o.push(add(Sphere(palm, 0.55), 0.1));
    o.push(add(Cone(palm, h.p(0.1, -1.95, -0.15), r_toe, r_toe), 0.06));
    sculpted(cfg, &o)
}

/// The frog on the east thwart of the same punt, and the lily leaf that it holds between itself and the heron.
fn passenger(cfg: &Cfg, punt: &Local) -> Manifold {
    let k = Local::new(punt.p(5.28, 0.5, SEAT), rot(0.0, 0.0, -73.0), 1.0);
    let h = Local::new(k.p(0.0, -0.35, 3.7), rot(4.0, 0.0, -30.0), 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.1, 1.55], [1.35, 1.15, 1.75]), 0.1),
        add(k.ell([0.0, -0.35, 1.2], [1.15, 1.05, 1.15]), 0.25), // belly
        add(h.ell([0.0, 0.0, 0.0], [1.45, 1.25, 0.9]), 0.3),
        add(h.ell([0.0, -0.45, -0.35], [1.1, 0.9, 0.65]), 0.15), // throat
    ];
    if !cfg.fdm {
        o.push(sub(
            h.vine(
                &[[-1.35, -0.55, -0.22], [-0.8, -1.08, -0.05], [0.0, -1.33, 0.0], [0.8, -1.08, -0.05], [1.35, -0.55, -0.22]],
                &[0.13; 5],
            ),
            0.04,
        ));
    }
    for s in [-1.0, 1.0] {
        // eyes on top of the head, rolled up toward the leaf
        o.push(add(h.sphere([0.8 * s, -0.25, 0.7], 0.55), 0.12));
        if !cfg.fdm {
            o.push(sub(h.cone([0.55 * s, -0.68, 1.02], [1.05 * s, -0.68, 1.02], 0.12, 0.12), 0.03));
            o.push(sub(h.sphere([0.2 * s, -1.2, 0.3], 0.1), 0.03)); // nostril
        }
    }
    // left leg down to the floor, right foot up on the pole that lies in the punt
    let web = cfg.pick(0.5, 0.9);
    let toe = cfg.pick(0.3, 0.45);
    for (s, ankle, tip) in
        [(1.0, k.p(1.15, -2.2, -2.1), k.p(1.15, -3.6, -2.3)), (-1.0, k.p(-1.0, -2.6, -0.25), k.p(-1.1, -3.9, -0.55))]
    {
        let knee = k.p(1.25 * s, -2.0, 0.8);
        o.push(add(Cone(k.p(0.8 * s, 0.0, 0.7), knee, 0.8, 0.55), 0.2));
        o.push(add(Cone(knee, ankle, 0.5, cfg.r_haft(0.45)), 0.1));
        let side = k.dir(1.0, 0.0, 0.0);
        o.push(add(FlatCone::new(ankle - v(0.0, 0.0, 0.1), tip, 0.4, 0.7, web, side), 0.12));
        for x in cfg.choose(vec![-0.55, 0.0, 0.55], vec![-0.4, 0.4]) {
            o.push(add(Cone(ankle, tip + side * x + (tip - ankle).unit() * 0.3, toe, toe), 0.05));
        }
    }

    // the leaf: tilted toward the heron, its stalk on the end of the thwart
    let c = v(-14.5, -5.9, 12.0);
    let leaf = Local::new(c, rot(-22.0, 0.0, 0.0), 1.0);
    let half = cfg.pick(0.35, 0.55);
    let vein = cfg.pick(0.16, 0.0);
    let blade = move |p: V3| {
        let q = leaf.local(p);
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        // a shallow funnel with a wavy edge, slit from the edge to the stalk
        let edge = r - 3.05 - 0.12 * (5.0 * a).sin();
        let rib = (r * (4.5 * a).sin() / 4.5) / 0.2;
        let thick = (q[2] - 0.045 * r * r).abs() - half - vein * (-rib * rib).exp();
        let da = (a - 0.7).sin().atan2((a - 0.7).cos());
        let slit = (r * (0.16 - da.abs())).min(r - 0.9);
        0.8 * edge.max(thick).max(slit)
    };
    let m = V3::splat(3.9);
    o.push(add(Func(blade, c - m, c + m), 0.02));
    let r = cfg.r_haft(0.45);
    let stalk = [v(-14.9, -4.0, 5.3), v(-15.35, -3.9, 7.4), v(-15.4, -3.9, 9.2), v(-15.2, -4.5, 10.85), c - v(0.0, 0.0, 0.2)];
    o.push(add(vine(&stalk, &[r; 5]), 0.12));

    // right hand on the stalk, left hand over the mouth
    let arm = cfg.r_haft(0.45);
    let grip = v(-15.38, -3.9, 8.3);
    let (shoulder, elbow) = (k.p(-1.0, -0.2, 2.6), k.p(-1.75, -1.2, 1.9));
    o.push(add(Cone(shoulder, elbow, 0.6, 0.48), 0.2));
    o.push(add(Cone(elbow, grip, 0.48, arm), 0.1));
    o.push(add(Ellipsoid(grip, v(0.72, 0.72, 0.6), M3::ID), 0.1));
    let (shoulder, elbow, palm) = (k.p(1.0, -0.2, 2.6), k.p(2.0, -1.3, 1.9), h.p(0.65, -1.3, -0.3));
    o.push(add(Cone(shoulder, elbow, 0.6, 0.48), 0.2));
    o.push(add(Cone(elbow, palm, 0.48, arm), 0.1));
    o.push(add(Sphere(palm, 0.45), 0.08));
    for z in cfg.choose(vec![-0.4, 0.0, 0.4], vec![-0.3, 0.45]) {
        o.push(add(h.cone([0.65, -1.35, -0.3 + 0.5 * z], [-0.4, -1.4, -0.12 + z], toe, toe), 0.05));
    }
    sculpted(cfg, &o)
}

/// Two otter pups asleep on their backs on cut reeds, between the thwarts of the east punt.
fn pups(cfg: &Cfg, punt: &Local) -> Manifold {
    let straw = {
        let n = Noise3::new(0.55, 300);
        let amp = cfg.pick(0.18, 0.08);
        let f = *punt;
        move |p: V3| {
            let q = f.local(p);
            amp * n.at(v(0.35 * q[0] + 0.2 * q[1], 1.5 * q[1], 1.5 * q[2]))
        }
    };
    let mut o = vec![add(Displace(punt.ell([0.0, 0.0, 1.9], [3.9, 2.5, 1.5]), straw, 0.2), 0.0)];
    let reed = cfg.r_haft(0.42);
    for (a, b) in [
        ([-3.3, -1.7, 2.75], [3.0, -2.0, 2.8]),
        ([-3.2, 2.0, 2.8], [3.4, 1.6, 2.75]),
        ([-3.5, 0.6, 2.7], [-0.5, -1.9, 3.0]),
        ([0.6, 1.9, 3.0], [3.5, -0.6, 2.7]),
    ] {
        o.push(add(punt.cone(a, b, reed, reed), 0.05));
    }
    let toe = cfg.pick(0.32, 0.5);
    for s in [-1.0, 1.0] {
        let coat = fur(cfg, if s > 0.0 { 11 } else { 12 });
        o.push(add(Displace(punt.ell([0.2, 1.05 * s, 3.65], [2.1, 0.98, 0.9]), coat, 0.12), 0.1));
        o.push(add(
            punt.vine(&[[1.9, 1.05 * s, 3.4], [2.9, 1.25 * s, 3.4], [4.0, 1.4 * s, 3.7]], &[0.6, 0.55, cfg.pick(0.4, 0.5)]),
            0.2,
        ));
        // the face up, turned a little to the viewer and to the other pup
        let h =
            Local::new(punt.p(-2.25, 0.98 * s, 3.75), punt.r * facing(v(-0.1, -0.3 - 0.15 * s, 1.0), v(-1.0, 0.0, 0.0)), 0.66);
        o.extend(otter_head(cfg, &h, true));
        for d in [-0.5, 0.5] {
            o.push(add(punt.cone([1.6, 1.05 * s + d, 4.0], [2.05, 1.05 * s + 1.2 * d, 4.65], cfg.pick(0.42, 0.52), cfg.pick(0.36, 0.5)), 0.12));
        }
        // paw in paw between them, the other one on the belly
        o.push(add(punt.cone([-1.0, 0.65 * s, 4.2], [-0.75, 0.05 * s, 4.65], cfg.pick(0.4, 0.5), cfg.pick(0.42, 0.5)), 0.1));
        o.push(add(punt.cone([-1.0, 1.65 * s, 4.1], [0.0, 1.25 * s, 4.55], 0.4, toe), 0.1));
    }
    sculpted(cfg, &o)
}

/// The heron on the west module of the deck (its surface at `top`), its neck bent down over the lily leaf.
fn heron(cfg: &Cfg, top: f64) -> Manifold {
    // the deck of an FDM build is 0.4 mm higher
    let lift = v(0.0, 0.0, top - 12.2);
    let b = Local::new(v(-17.0, 2.6, 20.0) + lift, facing(v(0.15, -0.95, -0.25), v(0.0, 0.0, 1.0)), 1.0);
    let bill = v(0.15, -0.45, -0.88).unit();
    let h = Local::new(v(-15.4, -4.2, 19.8) + lift, facing(bill, v(0.0, -1.0, 0.3)), 1.0);
    let mut o = vec![
        add(b.ell([0.0, 0.0, 0.0], [1.75, 3.3, 1.75]), 0.1),
        add(FlatCone::new(b.p(0.0, 2.2, 0.1), b.p(0.0, 4.6, -0.5), 1.2, 0.85, cfg.pick(0.8, 1.1), b.dir(1.0, 0.0, 0.0)), 0.3),
    ];
    let neck = [
        b.p(0.0, -2.0, 0.3),
        v(-16.45, -1.5, 21.7) + lift,
        v(-16.1, -2.4, 23.4) + lift,
        v(-15.8, -3.7, 23.6) + lift,
        v(-15.5, -4.3, 22.2) + lift,
        h.p(0.0, 0.5, -0.1),
    ];
    o.push(add(vine(&neck, &[1.4, 0.95, 0.75, 0.68, 0.64, 0.62]), 0.35));
    // plumes on the breast
    let plume = cfg.pick(0.6, 1.0);
    for (x, l) in [(-0.7, 1.7), (0.0, 2.3), (0.7, 1.8)] {
        let root = b.p(x, -2.6, -0.1);
        o.push(add(FlatCone::new(root, root + v(0.05 * x, -0.35, -l), 0.5, 0.3, plume, b.dir(1.0, 0.0, 0.0)), 0.15));
    }
    for s in [-1.0, 1.0] {
        // folded wing: rows of feathers that end in long plumes over the tail
        let amp = cfg.pick(0.16, 0.06);
        let f = b;
        let feathers = move |p: V3| {
            let q = f.local(p);
            let row = (q[2] + 0.12 * q[1]) / 0.62;
            amp * (2.0 * (row - row.floor()) - 1.0).abs()
        };
        o.push(add(Displace(b.ell([1.3 * s, 0.5, 0.2], [0.75, 3.1, 1.45]), feathers, 0.2), 0.08));
        for (z, l) in [(0.7, 4.3), (0.0, 4.9), (-0.6, 4.2)] {
            let (root, tip) = (b.p(1.45 * s, 1.8, z), b.p(0.85 * s, l, 0.55 * z - 0.35));
            o.push(add(FlatCone::new(root, tip, 0.5, 0.3, plume, b.dir(0.0, 0.0, 1.0)), 0.08));
        }
    }

    // head, bill and crest
    o.push(add(h.ell([0.0, 0.0, 0.0], [0.82, 1.25, 0.78]), 0.2));
    o.push(add(h.cone([0.0, -0.8, -0.08], [0.0, -5.3, -0.15], 0.55, cfg.pick(0.3, 0.5)), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.68 * s, -0.5, 0.2], cfg.pick(0.27, 0.34)), 0.03));
        if !cfg.fdm {
            // line between the halves of the bill
            o.push(sub(h.cone([0.62 * s, -0.9, -0.12], [0.42 * s, -3.6, -0.15], 0.1, 0.08), 0.03));
        }
        let (root, tip) = (h.p(0.3 * s, 0.45, 0.5), h.p(0.65 * s, 1.7, 2.4 + 0.2 * s));
        o.push(add(FlatCone::new(root, tip, 0.4, 0.3, plume, h.dir(1.0, 0.0, 0.0)), 0.1));
    }

    // legs, the joint bent back; the front toes reach the edge of the deck
    let (leg, toe) = (cfg.r_haft(0.48), cfg.pick(0.32, 0.5));
    let ground = top + 0.12;
    for (s, x, y) in [(-1.0, -17.9, 1.5), (1.0, -16.1, 2.9)] {
        let (hip, foot) = (b.p(0.8 * s, 0.2, -1.0), v(x, y, ground + 0.15));
        let joint = hip.lerp(foot, 0.52) + v(0.0, 0.75, 0.0);
        o.push(add(Cone(hip, hip.lerp(joint, 0.55), 0.85, leg + 0.1), 0.25));
        o.push(add(Cone(hip, joint, leg, leg), 0.1));
        o.push(add(Sphere(joint, leg + 0.13), 0.1));
        o.push(add(Cone(joint, foot, leg, leg), 0.05));
        for (dx, dy) in [(-1.0, -1.35), (0.05, -1.75), (1.05, -1.3), (0.1, 1.2)] {
            o.push(add(Cone(foot, v(x + dx, y + dy, ground), toe, toe), 0.12));
        }
    }
    sculpted(cfg, &o)
}
