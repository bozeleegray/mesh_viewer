//! Open Cookhouse (#1534), 2x1: a roofed kitchen that feeds the wharf. It stands on a log crib as high as the Wharf Segments and goes behind one of
//! them. On the left a long fire pit walled with stones, with a spit and two kettles on a bar, and before it a serving counter with bowls; on the
//! right the deck stays free for a 25 mm base. The roof on four posts lifts off; its ridge carries a smoke louver, open to the room. Pieces: kitchen, roof.
//!
//! The cook is the pig from the Treadwheel Crane. Since it got down there has been no meat: turnips and cabbages turn on the spit.
use crate::geom::v;
use crate::kits::coast::{egg, gull, ridge_louver_open, stone};
use crate::kits::river::*;
use crate::kits::steppe_camp::bowl;
use crate::kits::swamp::{crate_box, herb_bundle};
use crate::kits::underdark::filled;
use crate::kits::village::{T, bx, cyl, cyl_x, cyl_y, diff, hull, rod, sphere, torus, union};
use crate::kits::village_walls::{gable_roof, planks as boards, shell};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const LAND: f64 = 6.0;
/// Half length and half depth of the crib.
const X: f64 = 24.3;
const Y: f64 = 11.7;
/// Frame on the posts, and its top.
const W: f64 = 46.6;
const D: f64 = 20.6;
const HEAD: f64 = DECK + 33.4;
/// Fire pit and counter: x0, x1, y0, y1.
const PIT: [f64; 4] = [-20.4, -3.3, 1.2, 8.2];
const COUNTER: [f64; 4] = [-20.4, 0.0, -11.0, -7.6];
const TOP: f64 = DECK + 10.0;
/// Bars over the fire: y and height above the deck, of the spit and of the kettles.
const SPIT: [f64; 2] = [2.6, 9.0];
const BAR: [f64; 2] = [7.0, 17.6];

/// Four posts with knee braces under a frame of plates that takes the lip of the roof.
fn frame(cfg: &Cfg) -> Manifold {
    let p = 1.3;
    let h = HEAD - DECK;
    let mut parts = vec![&shell(W, D, h, T, -1.0, 0.0).translate(0.0, 0.0, DECK) ^ &bx(-40.0, 40.0, -20.0, 20.0, HEAD - 3.4, HEAD)];
    let b = cfg.pick(0.7, 0.8);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (x, y) = (sx * (W / 2.0 - p), sy * (D / 2.0 - p));
            parts.push(bx(x - p, x + p, y - p, y + p, DECK - 1.0, HEAD - 1.0));
            parts.push(&bx(x - p - 0.3, x + p + 0.3, y - p - 0.3, y + p + 0.3, DECK - 0.5, DECK + 1.4) ^ &bx(-X, X, -Y, Y, 0.0, HEAD));
            for (ux, uy) in [(-sx, 0.0), (0.0, -sy)] {
                let at = |d: f64, z: f64| bx(x + ux * d - b, x + ux * d + b, y + uy * d - b, y + uy * d + b, z, z + 0.5);
                parts.push(hull(&[at(0.4, HEAD - 9.0), at(0.4, HEAD - 7.6), at(4.6, HEAD - 3.5), at(5.8, HEAD - 3.5)]));
            }
        }
    }
    union(&parts)
}

/// What turns on the spit: radius of a turnip and of a cabbage, and their places from the left end. The tuft of leaves of every turnip
/// stays free of the cabbage before it.
const ROAST: [f64; 2] = [1.4, 1.3];
const TURNIPS: [f64; 2] = [3.5, 10.8];
const CABBAGES: [f64; 2] = [7.0, 14.2];

/// Turnip on the X axis through the origin: a flattened root with a tail and a tuft of leaves.
fn turnip(cfg: &Cfg, r: f64) -> Manifold {
    let t = cfg.pick(0.35, 0.5);
    union(&[
        egg(cfg, v(0.0, 0.0, 0.0), v(0.85 * r, r, r)),
        hull(&[egg(cfg, v(0.5 * r, 0.0, 0.0), v(0.5 * r, 0.6 * r, 0.6 * r)), egg(cfg, v(1.35 * r, 0.0, 0.0), v(t, t, t))]),
        hull(&[egg(cfg, v(-0.7 * r, 0.0, 0.0), v(t, 0.5, 0.5)), egg(cfg, v(-1.3 * r, 0.0, 0.0), v(t, 0.55 * r, 0.55 * r))]),
    ])
}

/// Cabbage: a ball with the edges of its leaves standing out.
fn cabbage(cfg: &Cfg, r: f64) -> Manifold {
    let mut parts = vec![sphere(r, cfg.seg(28))];
    for a in [0.0, 60.0, 120.0] {
        parts.push(torus(r, cfg.pick(0.3, 0.45), 8, cfg.seg(28)).rotate(70.0, 0.0, a));
    }
    union(&parts)
}

/// Kettle with its rim at z = 0 under a hook: round belly, handle, and what boils in it.
fn kettle(cfg: &Cfg, r: f64, hang: f64) -> Manifold {
    let seg = cfg.seg(32);
    let wire = cfg.pick(0.45, 0.55);
    let belly = &sphere(r, seg).scale(1.0, 1.0, 0.95).translate(0.0, 0.0, -0.45 * r) ^ &bx(-9.0, 9.0, -9.0, 9.0, -9.0, 0.0);
    let hollow = cyl(0.0, 0.0, -0.8, cfg.pick(0.72, 0.52) * r, 3.0, seg);
    let mut parts = vec![
        &(&belly + &cyl(0.0, 0.0, -0.8, 0.98 * r, 0.8, seg)) - &hollow,
        // the soup boils over a bulge of bubbles
        cyl(0.0, 0.0, -1.2, 0.75 * r, 0.7, seg),
        sphere(0.6, 16).translate(0.3 * r, 0.1 * r, -0.5),
        sphere(0.5, 16).translate(-0.25 * r, -0.3 * r, -0.5),
        sphere(0.45, 16).translate(-0.2 * r, 0.35 * r, -0.5),
    ];
    // handle, and the hook up to the bar
    for s in [-1.0, 1.0] {
        parts.push(rod(v(0.9 * r * s, 0.0, -0.4), v(0.0, 0.0, 0.9 * r), wire, 12));
    }
    parts.push(rod(v(0.0, 0.0, 0.85 * r), v(0.0, 0.0, hang), wire, 12));
    union(&parts)
}

fn fire(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x0, x1, y0, y1] = PIT;
    let z = DECK;
    let ym = (y0 + y1) / 2.0;
    // wall of stones round a bed of clay
    let mut parts = vec![
        &bx(x0, x1, y0, y1, z - 0.3, z + 2.2) - &bx(x0 + 1.3, x1 - 1.3, y0 + 1.3, y1 - 1.3, z + 0.9, z + 5.0),
    ];
    let n = ((x1 - x0) / 2.5).round() as usize;
    for k in 0..n {
        let x = x0 + (k as f64 + 0.5) * (x1 - x0) / n as f64;
        for y in [y0 + 0.6, y1 - 0.6] {
            parts.push(stone(cfg, x, y, z + 1.3, 1.45, 1.1, 1.5 + rng.uniform(0.0, 0.3), rng, Some(0.0)));
        }
    }
    for x in [x0 + 0.6, x1 - 0.6] {
        for y in [y0 + 2.4, y1 - 2.4] {
            parts.push(stone(cfg, x, y, z + 1.3, 1.1, 1.4, 1.6, rng, Some(0.0)));
        }
    }
    // embers and logs
    let r = cfg.pick(0.6, 0.7);
    for k in 0..7 {
        let x = x0 + 2.2 + k as f64 * (x1 - x0 - 4.4) / 6.0;
        parts.push(egg(cfg, v(x, ym + rng.uniform(-1.0, 1.0), z + 0.9), v(1.3, 1.1, 0.8)));
        let lean = if k % 2 == 0 { 1.0 } else { -1.0 };
        parts.push(rod(v(x - 1.4, ym - 1.5 * lean, z + 1.2), v(x + 1.4, ym + 1.5 * lean, z + 1.7), r, 12));
    }
    // flames, each on the embers
    for (dx, dy, h) in [(2.6, -0.4, 3.6), (6.6, 0.5, 4.4), (9.0, -0.7, 3.4), (13.0, 0.4, 4.2), (15.2, -0.4, 3.2)] {
        let (x, y) = (x0 + dx, ym + dy);
        parts.push(hull(&[
            egg(cfg, v(x, y, z + 1.6), v(1.0, 0.9, 0.9)),
            egg(cfg, v(x + 0.4, y, z + 1.2 + h), v(cfg.pick(0.25, 0.4), cfg.pick(0.25, 0.4), 0.4)),
        ]));
    }
    // forked uprights at both ends, the spit in the low fork, the bar of the kettles in the high one
    let bar = cfg.pick(0.6, 0.7);
    for x in [x0 + 0.5, x1 - 0.5] {
        for [y, h] in [SPIT, BAR] {
            parts.push(cyl(x, y, z - 0.2, 0.8, h + 0.2, 16));
            for s in [-1.0, 1.0] {
                parts.push(rod(v(x, y, z + h - 1.2), v(x, y + 1.3 * s, z + h + 1.0), cfg.pick(0.5, 0.6), 12));
            }
        }
    }
    parts.push(cyl_x(SPIT[0], z + SPIT[1], bar, x0 - 0.6, x1 + 0.8, 16));
    parts.push(cyl_x(BAR[0], z + BAR[1], bar, x0 - 0.6, x1 + 0.6, 16));
    // crank of the spit
    parts.push(bx(x1 + 0.2, x1 + 1.2, SPIT[0] - 0.6, SPIT[0] + 0.6, z + SPIT[1] - 2.8, z + SPIT[1] + 0.6));
    parts.push(cyl_x(SPIT[0], z + SPIT[1] - 2.2, cfg.pick(0.5, 0.6), x1 + 0.3, x1 + 2.0, 12));
    // the roast
    parts.extend(TURNIPS.map(|x| turnip(cfg, ROAST[0]).translate(x0 + x, SPIT[0], z + SPIT[1])));
    parts.extend(CABBAGES.map(|x| cabbage(cfg, ROAST[1]).translate(x0 + x, SPIT[0], z + SPIT[1])));
    for (dx, r) in [(5.0, 2.4), (12.0, 2.2)] {
        let rim = z + 12.6;
        parts.push(kettle(cfg, r, z + BAR[1] - rim).translate(x0 + dx, BAR[0], rim));
    }
    union(&parts)
}

/// Serving counter: boarded front, top, bowls in a stack and in a row, a loaf, a pumpkin for tomorrow.
fn counter(cfg: &Cfg) -> Manifold {
    let [x0, x1, y0, y1] = COUNTER;
    let ym = (y0 + y1) / 2.0;
    let mut parts = vec![
        boards(x0 + 0.5, x1 - 0.5, DECK - 0.1, TOP - 0.9, y0 + 0.6, y1 - 0.3, true, 2.5, 0.3),
        bx(x0, x1, y0, y1, TOP - 1.1, TOP),
        // the edge of the top on a 45-degree chamfer
        hull(&[bx(x0, x1, y0, y0 + 0.6, TOP - 1.1, TOP - 1.0), bx(x0, x1, y0 + 0.6, y0 + 0.7, TOP - 1.7, TOP - 1.0)]),
        // rail over the boards
        bx(x0 + 0.5, x1 - 0.5, y0 + 0.2, y0 + 0.7, DECK + 0.6, DECK + 1.8),
    ];
    let z = TOP;
    for k in 0..4 {
        parts.push(bowl(cfg, x0 + 2.4, ym, z + 0.8 * k as f64, 1.6, 1.3));
    }
    parts.extend([6.0, 9.4].map(|dx| bowl(cfg, x0 + dx, ym - 0.1, z, 1.5, 1.3)));
    // what is in the bowls: turnip
    parts.extend([6.0, 9.4].map(|dx| egg(cfg, v(x0 + dx, ym - 0.1, z + 0.9), v(1.0, 1.0, 0.8))));
    // loaf with three cuts
    let loaf = &egg(cfg, v(x0 + 13.4, ym, z + 0.6), v(2.1, 1.2, 1.2)) ^ &bx(-40.0, 40.0, -20.0, 20.0, z - 0.1, z + 4.0);
    let cuts: Vec<Manifold> = [-0.9, 0.0, 0.9].map(|d| bx(-0.15, 0.15, -0.9, 0.9, 1.45, 3.0).rotate(0.0, 0.0, 25.0).translate(x0 + 13.4 + d, ym, z)).to_vec();
    parts.push(diff(&loaf, &cuts));
    // pumpkin
    for k in 0..4 {
        parts.push(sphere(1.0, 20).scale(1.7, 0.9, 1.3).rotate(0.0, 0.0, 45.0 * k as f64).translate(x1 - 2.6, ym, z + 1.1));
    }
    parts.push(cyl(x1 - 2.6, ym, z + 1.8, cfg.pick(0.45, 0.55), 1.4, 12));
    union(&parts)
}

/// The pig as a cook on its hind legs at the origin, facing -Y: 14 mm high with its hat, an apron before it, a ladle in one hand.
fn cook(cfg: &Cfg) -> Manifold {
    let e = |c: [f64; 3], r: [f64; 3]| egg(cfg, v(c[0], c[1], c[2]), v(r[0], r[1], r[2]));
    let limb = |a: [f64; 3], b: [f64; 3], ra: f64, rb: f64| hull(&[e(a, [ra; 3]), e(b, [rb; 3])]);
    let mut parts = vec![
        e([0.0, 0.0, 4.6], [2.6, 2.3, 3.3]),
        e([0.0, -0.7, 8.8], [2.0, 1.9, 1.8]),
        // snout
        &cyl(0.0, 0.0, 0.0, 0.95, 1.8, 20).rotate(90.0, 0.0, 0.0).translate(0.0, -1.7, 8.5)
            - &union(&[-0.38, 0.38].map(|x| cyl_y(x, 8.5, cfg.pick(0.17, 0.24), -4.0, -3.2, 10))),
        // apron over the belly, its band and pocket
        &e([0.0, 0.0, 4.5], [2.85, 2.6, 3.5]) ^ &bx(-1.9, 1.9, -4.0, -0.2, 1.4, 7.0),
        &e([0.0, 0.0, 4.6], [2.9, 2.6, 3.6]) ^ &bx(-4.0, 4.0, -4.0, 4.0, 5.0, 5.0 + cfg.pick(0.7, 1.0)),
        &e([0.0, -0.1, 4.5], [3.1, 2.9, 3.6]) ^ &bx(-1.0, 1.0, -4.0, -0.5, 2.6, 4.2),
        // hat: a band and a puff
        cyl(0.0, -0.4, 10.1, 1.5, 1.6, cfg.seg(24)),
        e([0.0, -0.4, 12.4], [2.1, 2.1, 1.4]),
        // curly tail
        torus(0.8, cfg.pick(0.4, 0.5), 10, 20).rotate(0.0, 90.0, 0.0).translate(0.0, 2.6, 4.4),
    ];
    for s in [-1.0, 1.0] {
        parts.push(limb([1.1 * s, 0.0, 2.4], [1.2 * s, -0.2, 0.3], 1.0, 0.85));
        parts.push(e([1.2 * s, -0.5, 0.3], [0.9, 1.2, 0.6]));
        // ears that fold forward, eyes
        parts.push(limb([1.3 * s, -0.6, 10.0], [2.2 * s, -1.3, 10.6], 0.6, cfg.pick(0.4, 0.5)));
        parts.push(e([0.8 * s, -2.35, 9.5], [0.4, 0.4, 0.45]));
    }
    // one hand on the hip, the other lifts the ladle to taste
    parts.push(limb([-2.0, -0.2, 6.4], [-3.4, -0.6, 5.0], 0.85, 0.7));
    parts.push(limb([-3.4, -0.6, 5.0], [-2.4, -1.4, 4.0], 0.7, 0.7));
    parts.push(limb([2.0, -0.2, 6.4], [3.3, -1.4, 5.8], 0.85, 0.7));
    parts.push(limb([3.3, -1.4, 5.8], [3.0, -2.6, 7.4], 0.7, 0.75));
    let r = cfg.pick(0.45, 0.55);
    parts.push(rod(v(3.6, -2.4, 5.8), v(1.6, -3.4, 10.4), r, 12));
    parts.push(e([1.4, -3.5, 10.6], [1.0, 0.9, 0.8]));
    union(&parts)
}

/// Sign in the shape of a kettle, flat, its back at y = 0 and its face toward -Y; its handle ends at z = 0.
fn kettle_sign(cfg: &Cfg) -> Manifold {
    let (t, seg) = (cfg.pick(1.1, 1.3), cfg.seg(40));
    let up = cfg.pick(0.4, 0.55);
    let handle = &cyl_y(0.0, -2.4, 2.6, -t, 0.0, seg) - &cyl_y(0.0, -2.4, 2.6 - cfg.pick(0.9, 1.1), -9.0, 9.0, seg);
    let belly = &cyl_y(0.0, -4.4, 3.2, -t, 0.0, seg) ^ &bx(-9.0, 9.0, -9.0, 9.0, -9.0, -3.4);
    union(&[
        handle,
        belly,
        bx(-3.4, 3.4, -t - up, 0.0, -3.9, -3.0),
        // a turnip in relief: root and tail
        cyl_y(0.0, -5.6, 1.1, -t - up, -t + 0.1, 24),
        bx(-0.3, 0.3, -t - up, -t + 0.1, -7.2, -5.0),
    ])
}

/// What hangs from the frame over the free part of the deck: ladle, spoon, herbs, onions.
fn hung(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (y, z) = (D / 2.0 - 1.3, HEAD - 3.5);
    let r = cfg.pick(0.45, 0.55);
    let mut parts = vec![
        rod(v(3.0, y, z + 0.3), v(3.0, y, z - 6.0), r, 12),
        sphere(1.2, 20).scale(1.0, 0.8, 0.8).translate(3.0, y, z - 6.3),
        rod(v(6.4, y, z + 0.3), v(6.4, y, z - 5.4), r, 12),
        egg(cfg, v(6.4, y, z - 6.4), v(1.0, 0.6, 1.5)),
        herb_bundle(cfg, 10.0, y, z, 5.0, rng),
        rod(v(13.8, y, z + 0.3), v(13.8, y, z - 6.8), r, 12),
    ];
    // onions on a string
    for (k, s) in [-1.0, 1.0, -1.0, 1.0].into_iter().enumerate() {
        parts.push(egg(cfg, v(13.8 + 0.6 * s, y, z - 2.0 - 1.5 * k as f64), v(0.95, 0.9, 0.9)));
    }
    union(&parts)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1534);
    let rng = &mut rng;
    let (px, py) = (-11.4, -3.6);
    let kitchen = union(&[
        // it stands behind a wharf: earth to all four edges
        bank(cfg, [-25.2, 25.2, -12.5, 12.5], LAND, 0.3, 1534),
        crib(cfg, [-X, X, -Y, Y], [true; 4], rng),
        planks(cfg, -X, X, -Y, Y, [true, true], rng),
        frame(cfg),
        fire(cfg, rng),
        counter(cfg),
        // the cook needs a crate to see over the counter
        crate_box(cfg, px, py, DECK - 0.1, 5.2, 0.0),
        cook(cfg).translate(px, py, DECK + 4.3),
        // turnips for the rest of the week, on the deck before the counter's end
        union(&[turnip(cfg, 1.1).translate(-17.8, -3.4, DECK + 0.9), turnip(cfg, 1.0).rotate(0.0, 0.0, 100.0).translate(-17.6, -5.6, DECK + 0.8)]),
        hung(cfg, rng),
        kettle_sign(cfg).translate(10.6, -D / 2.0 + 0.4, HEAD - 0.4),
    ]);
    let (roof, info) = gable_roof(cfg, W, D, HEAD, rng, 45.0, "shingle", 1.8, 1.6, T, "plank", None, None, 2.8, Some(3.2));
    let [louver, shaft] = ridge_louver_open(cfg, (PIT[0] + PIT[1]) / 2.0, info.ridge_top, 12.0);
    let roof = union(&[
        &roof - &shaft,
        louver,
        // it has smelled the kettles
        gull(cfg).translate(8.0, 0.0, info.ridge_top + 1.75),
    ]);
    filled(vec![("kitchen", kitchen), ("roof", roof)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }

    /// The leaves of the turnips are seen: at most a tenth of a turnip is stuck in the cabbages.
    #[test]
    fn roast_is_seen() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let cabbages = union(&CABBAGES.map(|x| cabbage(cfg, ROAST[1]).translate(x, 0.0, 0.0)));
            for x in TURNIPS {
                let t = turnip(cfg, ROAST[0]).translate(x, 0.0, 0.0);
                let leaves = &t ^ &bx(x - 9.0, x - 1.1 * ROAST[0], -9.0, 9.0, -9.0, 9.0);
                assert!((&t ^ &cabbages).volume() < 0.1 * t.volume(), "{x}, fdm {fdm}");
                assert!((&leaves ^ &cabbages).volume() < 0.1 * leaves.volume(), "{x}, fdm {fdm}");
            }
        }
    }

    /// A 25 mm base stands on the right half of the deck, clear of the posts, the pit and the counter; it stands out 0.8 mm in front and behind.
    #[test]
    fn a_base_fits() {
        let c = [10.1, 0.0];
        let post = [W / 2.0 - 2.9, D / 2.0 - 2.9];
        for [x, y] in [post, [post[0], -post[1]], [PIT[1] + 0.8, PIT[2]], [COUNTER[1], COUNTER[3]]] {
            assert!((c[0] - x).hypot(c[1] - y) >= 12.5, "{x} {y}");
        }
        assert!(c[0] + 12.5 <= X && Y >= 11.6);
        assert!(HEAD - 3.4 - DECK >= 30.0);
        // the roof stays on the plate
        assert!(W / 2.0 + 1.6 <= 25.2 && D / 2.0 + 1.8 <= 12.5);
    }
}
