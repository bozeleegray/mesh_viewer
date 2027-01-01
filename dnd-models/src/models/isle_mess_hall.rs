//! Mess Hall and Kitchen (#1552), 3x2. Pieces: hall, roof.
//!
//! The garrison eats at the left end, the great hearth with its three arches fills the right one. A 25 mm base walks from the door
//! in the left wall along the tables as far as the kitchen. The slate roof with its smoke louver lifts off. Today's soup has climbed out of the pot, put on
//! the cook's hat and stirs what is left; the menu board outside offers fish four times.
use crate::geom::{rot, v, V3};
use crate::kits::coast::{chopping_block, egg, hanging_fish, ridge_louver};
use crate::kits::isle::*;
use crate::kits::isle_life::*;
use crate::kits::isle_yard::ashlar_box;
use crate::kits::mountain::{barrel, sack, slate_roof};
use crate::kits::place::Local;
use crate::kits::underdark::{filled, lathe};
use crate::kits::village::{at, bevel_plate, bx, chain, cyl_y, diff, on_face, prism, rod, solid, sphere, torus, union, G};
use crate::kits::village_arch::arch_shape;
use crate::rng::Rng;
use crate::sdf::{add, Field};
use crate::{Built, Cfg, Manifold, Result};

/// Half the size of the walls, their thickness, and the height at which the roof lies.
const HX: f64 = 36.5;
const HY: f64 = 22.8;
const T: f64 = 2.4;
const HW: f64 = 37.0;
/// Inner faces.
const IX: f64 = HX - T;
const IY: f64 = HY - T;
/// Middle of the door in the left wall, its width and height.
const DOOR: [f64; 3] = [-7.5, 12.0, 30.5];
/// Front of the hearth, and the middles of its arches, their width and height over the raised floor at `FIRE`.
const HEARTH: f64 = 27.1;
const ARCHES: [f64; 3] = [-12.6, 0.0, 12.6];
const ARCH: [f64; 2] = [9.6, 13.5];
const FIRE: f64 = 5.0;
/// Heights of tables and benches.
const TABLE: f64 = 11.0;
const BENCH: f64 = 6.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1552);
    filled(vec![("hall", hall(cfg, &mut rng)), ("roof", roof(cfg))])
}

fn roof(cfg: &Cfg) -> Manifold {
    let top = HW + HY + T * 2f64.sqrt();
    let slates = slate_roof(cfg, 2.0 * HX, 2.0 * HY, HW, 1552, 45.0, Some([27.6, 33.0, -3.0, 3.0]), 1.8, 1.2, None, true, "slate");
    &slates + &ridge_louver(-8.0, top, 10.0)
}

/// A part in the frame of a face, on the outside of the walls.
fn outside(m: &Manifold, face: &str) -> Manifold {
    on_face(m, face, 2.0 * HX, 2.0 * HY)
}

fn hall(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let walls = &(&bx(-HX, HX, -HY, HY, 0.0, HW) - &bx(-IX, IX, -IY, IY, YARD, HW + 1.0)) - &ashlar_box(cfg, [-HX, HX, -HY, HY], false, 9, rng);
    let mut shell = vec![walls, bevel_plate(-1.5 * G + EDGE, 1.5 * G - EDGE, EDGE - G, G - EDGE, YARD, 0.6)];
    let mut cuts = vec![flagstones(cfg, [-IX, HEARTH, -IY, IY], YARD, rng, &[])];
    for face in ["front", "back"] {
        // the face of the back runs the other way
        let s = if face == "front" { 1.0 } else { -1.0 };
        for x in [-26.0, -12.0, 2.0] {
            let [frame, cut] = window(cfg, s * x, 15.0, 5.0, 13.0, T);
            shell.push(outside(&frame, face));
            cuts.push(outside(&cut, face));
        }
        shell.extend([-33.5, -19.0, -5.0, 9.0, 22.0, 34.0].map(|x| outside(&buttress(s * x, 3.0, 1.7, YARD - 0.2, 30.0), face)));
    }
    // the door: in the frame of the left face x runs toward -Y
    let [_, w, h] = DOOR;
    let ring = arch_shape(cfg, "round", -DOOR[0], YARD, w, h, -0.8, 0.6, 1.5, None);
    shell.push(outside(&ring, "left"));
    cuts.push(outside(&arch_shape(cfg, "round", -DOOR[0], YARD, w, h, -3.0, T + 1.0, 0.0, None), "left"));

    let mut out = vec![diff(&union(&shell), &cuts), outside(&leaf(cfg), "left"), outside(&menu(cfg), "left"), outside(&emblem(cfg), "right")];
    out.push(hearth(cfg, rng).rotate(0.0, 0.0, -90.0).translate(HEARTH, 0.0, 0.0));
    out.extend(window_bars(cfg));
    out.extend(tables(cfg));
    out.extend(kitchen(cfg));
    union(&out)
}

/// An iron cross in each window, in the middle of the wall.
fn window_bars(cfg: &Cfg) -> Vec<Manifold> {
    let r = cfg.pick(0.45, 0.6);
    let s = cfg.seg(16);
    let mut out = Vec::new();
    for y in [-HY + 0.5 * T, HY - 0.5 * T] {
        for x in [-26.0, -12.0, 2.0] {
            out.push(rod(v(x, y, 14.7), v(x, y, 28.3), r, s));
            out.push(rod(v(x - 2.8, y, 21.0), v(x + 2.8, y, 21.0), r, s));
        }
    }
    out
}

/// The door stands open against the wall beside its opening, on the side of the menu.
fn leaf(cfg: &Cfg) -> Manifold {
    let (x0, x1) = (-10.4, -0.4);
    let (xm, r) = (0.5 * (x0 + x1), 0.5 * (x1 - x0));
    let spring = YARD + DOOR[2] - 1.5 - r;
    let board = &bx(x0, x1, -1.2, 0.2, YARD - 0.2, spring) + &cyl_y(xm, spring, r, -1.2, 0.2, cfg.seg(48));
    let g = cfg.pick(0.18, 0.3);
    let gaps = [-0.5, 0.0, 0.5].map(|q| xm + q * r).map(|x| bx(x - g, x + g, -2.0, -0.85, YARD + 0.6, spring + 2.8));
    let mut out = vec![diff(&board, &gaps)];
    out.extend([8.0, 17.0, 26.0].map(|z| bx(x0 + 1.0, x1 + 0.6, -1.35, -0.5, z - 0.8, z + 0.8)));
    out.push(torus(1.2, cfg.pick(0.45, 0.6), 12, cfg.seg(32)).rotate(90.0, 0.0, 0.0).translate(x0 + 2.4, -0.95, 21.0));
    union(&out)
}

/// The menu board: fish, fish, fish and fish.
fn menu(cfg: &Cfg) -> Manifold {
    let (x, w) = (-16.0, 3.9);
    let mut out = vec![
        prism(&[[-0.8, 13.6], [0.2, 12.6], [0.2, 32.0], [-0.8, 32.0]], x - w, x + w),
        prism(&[[-1.3, 31.2], [0.2, 29.7], [0.2, 33.2], [-1.3, 32.0]], x - w - 0.6, x + w + 0.6),
    ];
    let flat = cfg.pick(0.35, 0.5);
    for z in [16.2, 19.9, 23.6, 27.3] {
        out.push(egg(cfg, v(x - 0.4, -0.8, z), v(2.1, flat, 1.05)));
        let tail = [v(x + 1.3, -0.8, z), v(x + 2.9, -0.8, z + 1.1), v(x + 2.9, -0.8, z - 1.1)];
        out.push(chain(&[tail[0], tail[1], tail[2], tail[0]], &[flat], cfg.seg(12)));
    }
    union(&out)
}

/// Arms of the mess on the right wall: a ladle and a trident crossed in a blind arch.
fn emblem(cfg: &Cfg) -> Manifold {
    let r = cfg.pick(0.5, 0.65);
    let s = cfg.seg(16);
    let p = |x: f64, z: f64| v(x, -0.1, 19.0 + z);
    let band = &arch_shape(cfg, "round", 0.0, 9.0, 15.0, 22.0, -1.0, 0.3, 1.4, None) - &arch_shape(cfg, "round", 0.0, 9.0, 15.0, 22.0, -2.0, 1.0, 0.0, None);
    let mut out = vec![
        band,
        bx(-9.2, 9.2, -1.3, 0.3, 7.4, 9.0),
        rod(p(-5.0, -6.5), p(3.6, 4.8), r, s),
        egg(cfg, p(4.4, 5.8), v(1.7, 0.9, 1.7)),
        rod(p(5.0, -6.5), p(-4.4, 5.8), r, s),
    ];
    // tines, square to the shaft and along it
    let (a, b) = (v(-0.607, 0.0, 0.795), v(0.795, 0.0, 0.607));
    let root = p(-3.2, 4.2);
    out.push(rod(root - b * 1.9, root + b * 1.9, r, s));
    out.extend([-1.9, 1.9].map(|q| rod(root + b * q, root + b * q + a * 2.6, r, s)));
    out.extend([-16.0, 16.0].map(|x| buttress(x, 3.0, 1.3, YARD - 0.2, 30.0)));
    union(&out)
}

/// The great hearth in the frame of its front, which looks to -Y: a raised floor under three arches, a mantel, and the hood that
/// leans back to the wall. A joint, birds and fish turn on the spits.
fn hearth(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let deep = IX - HEARTH + 0.2;
    let wide = IY + 0.2;
    let g = cfg.pick(0.35, 0.6);
    let [w, h] = ARCH;
    let mut stone = vec![
        bx(-wide, wide, 0.0, deep, YARD - 0.2, 22.0),
        prism(&[[0.0, 22.0], [deep, 22.0], [deep, 22.0 + deep]], -wide, wide),
        prism(&[[0.0, 19.0], [0.3, 19.0], [0.3, 22.0], [-1.2, 22.0], [-1.2, 20.2]], -wide, wide),
    ];
    stone.extend(ARCHES.map(|x| arch_shape(cfg, "round", x, FIRE, w, h, -0.6, 0.6, 1.2, None)));
    let mut cuts: Vec<Manifold> = ARCHES.map(|x| arch_shape(cfg, "round", x, FIRE, w, h, -2.0, deep - 1.4, 0.0, None)).into();
    // courses of the hood
    cuts.extend([24.0, 26.2].map(|z| bx(-wide + 0.8, wide - 0.8, z - 22.0 - 1.0, z - 22.0 + 0.35, z - 0.5 * g, z + 0.5 * g)));
    let mut out = vec![diff(&union(&stone), &cuts)];
    for (i, x) in ARCHES.into_iter().enumerate() {
        out.push(fire(cfg, 5.0, rng).translate(x, 3.4, FIRE - 0.1));
        out.push(spit(cfg, w + 1.4, 13.2, i).translate(x, 1.9, 0.0));
    }
    // on the mantel: two jars and the candle of the cook
    for (x, r, h) in [(-16.5, 1.3, 3.0), (6.6, 1.5, 3.4)] {
        out.push(lathe(cfg, &[[0.0, -0.2], [0.7 * r, -0.2], [r, 0.4 * h], [0.55 * r, 0.8 * h], [0.75 * r, h], [0.0, h]], x, 0.5, 22.0, 24));
    }
    union(&out)
}

fn tables(cfg: &Cfg) -> Vec<Manifold> {
    let z = YARD;
    let top = z + TABLE;
    let mut out = vec![
        // the long table with a bench on either side, and the captain's across the end of the hall
        trestle(cfg, [-17.0, 10.0, 9.2, 16.4], z, TABLE),
        trestle(cfg, [-17.0, 10.0, 5.2, 8.0], z, BENCH),
        trestle(cfg, [-17.0, 10.0, 17.4, IY + 0.1], z, BENCH),
        trestle(cfg, [-30.6, -24.0, 5.2, 19.5], z, TABLE),
        trestle(cfg, [-IX - 0.1, -31.6, 5.2, 19.5], z, BENCH),
        trestle(cfg, [-23.0, -20.4, 5.2, 19.5], z, BENCH),
        fish_plate(cfg, v(-28.4, 8.2, top), 10.0),
        fish_plate(cfg, v(-28.0, 13.6, top), -20.0),
        mug(cfg, v(-26.0, 10.4, top), 60.0),
        mug(cfg, v(-26.2, 16.0, top), 200.0),
    ];
    for (i, x) in [-14.0, -7.6, -1.2, 5.2].into_iter().enumerate() {
        out.push(fish_plate(cfg, v(x, 11.6, top), 25.0 * i as f64));
        out.push(mug(cfg, v(x + 3.0, 11.0, top), 70.0 * i as f64));
        out.push(mug(cfg, v(x + 1.0, 14.8, top), 110.0 * i as f64));
    }
    // loaves
    for (x, y) in [(-10.4, 14.4), (3.8, 14.2)] {
        out.push(egg(cfg, v(x, y, top + 0.4), v(1.9, 1.0, 1.0)));
    }
    out
}

/// Rail on the inside of the front wall (s = 1) or the back wall (s = -1) between two solid brackets, its underside at 45 degrees.
fn rail(s: f64, x0: f64, x1: f64, z: f64) -> Manifold {
    let y = |q: f64| s * (q - IY);
    let shape = |d: f64, h: f64| {
        let p = [[y(-0.2), z - h], [y(0.0), z - h], [y(d), z - h + d], [y(d), z], [y(-0.2), z]];
        p.to_vec()
    };
    let ordered = |p: Vec<[f64; 2]>| crate::kits::village::ccw(&p);
    let mut out = vec![prism(&ordered(shape(1.6, 2.4)), x0, x1)];
    out.extend([x0, x1 - 1.4].map(|x| prism(&ordered(shape(2.6, 5.0)), x, x + 1.4)));
    union(&out)
}

/// What hangs, stands and climbs at the kitchen end.
fn kitchen(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(28);
    let mut out = vec![rail(1.0, 8.6, 25.6, 29.0), rail(-1.0, 8.6, 25.6, 29.0), soup(cfg)];
    // pans and a pot on the front wall, in half relief
    let r = cfg.pick(0.5, 0.65);
    for (x, q) in [(12.4, 2.3), (17.6, 1.9)] {
        out.push(&cyl_y(x, 20.0, q, -IY - 0.2, 1.5 - IY, s) - &cyl_y(x, 20.0, q - 0.7, 1.0 - IY, 3.0 - IY, s));
        out.push(rod(v(x, 0.3 - IY, 20.0 + q - 0.3), v(x, 0.3 - IY, 27.6), r, s));
    }
    let pot = lathe(cfg, &[[0.0, 17.0], [1.4, 17.2], [2.5, 19.0], [2.3, 20.8], [2.7, 21.6], [0.0, 21.6]], 22.4, 0.4 - IY, 0.0, 32);
    out.push(&pot ^ &bx(10.0, 30.0, -IY - 0.3, 0.0, 0.0, 30.0));
    out.push(chain(&[v(20.2, 0.3 - IY, 21.2), v(22.4, 0.3 - IY, 26.0), v(24.6, 0.3 - IY, 21.2)], &[r], cfg.seg(16)));
    out.push(rod(v(22.4, 0.3 - IY, 25.6), v(22.4, 0.3 - IY, 27.6), r, s));
    // the catch on the back wall
    out.extend([11.4, 14.2, 17.0, 19.8, 22.6].map(|x| hanging_fish(cfg, x, IY - 0.2, 26.9, 7.4)));
    out.push(barrel(cfg, 23.6, 16.6, YARD - 0.1, 2.6, 8.0));
    out.push(sack(cfg, 14.4, 17.4, YARD - 0.1, 4.6, 4.0, 6.4));
    out.push(chopping_block(cfg, 18.8, 11.4, YARD - 0.1));
    // buckets at the foot of the hearth
    out.push(bucket(cfg).rotate(0.0, 0.0, 60.0).translate(24.0, -17.4, YARD - 0.1));
    out
}

/// The soup: an octopus that sits in its kettle in the cook's hat, hangs its arms over the rim and stirs.
fn soup(cfg: &Cfg) -> Manifold {
    let c = v(16.4, -12.6, YARD - 0.1);
    let kettle = lathe(cfg, &[[0.0, 0.0], [2.8, 0.0], [4.3, 1.6], [4.7, 4.2], [4.2, 6.2], [4.9, 7.2], [0.0, 7.2]], 0.0, 0.0, 0.0, 48);
    let k = Local::new(V3::splat(0.0), rot(0.0, 0.0, -20.0), 1.0);
    let thin = cfg.pick(0.45, 0.6);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 7.4], [2.9, 2.9, 1.5]), 0.0),
        add(k.ell_r([0.0, 0.7, 10.2], [2.2, 2.4, 2.8], rot(-14.0, 0.0, 0.0)), 0.5),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere([1.35 * s, -1.2, 9.3], 0.85), 0.25));
        o.push(add(k.ell([1.5 * s, -1.75, 9.45], [0.5, 0.35, 0.3]), 0.05));
    }
    for i in 0..8 {
        let a = 22.5 + 45.0 * f64::from(i);
        let (s, q) = a.to_radians().sin_cos();
        let p = |r: f64, turn: f64, z: f64| {
            let (s1, q1) = (a + turn).to_radians().sin_cos();
            [r * q1, r * s1, z]
        };
        if i == 7 {
            // this one holds the ladle
            o.push(add(k.vine(&[[1.6 * q, 1.6 * s, 7.6], [4.4 * q, 4.4 * s, 9.6], [5.0 * q, 5.0 * s, 12.0], [3.4, -2.4, 13.0], [3.9, -1.0, 12.2]], &[1.0, 0.85, 0.7, 0.6, thin]), 0.3));
        } else {
            let end = if i % 2 == 0 { 24.0 } else { -20.0 };
            o.push(add(k.vine(&[[1.6 * q, 1.6 * s, 7.6], p(4.0, 0.0, 8.5), p(5.2, 0.2 * end, 7.2), p(5.0, 0.6 * end, 4.8), p(5.1, end, 3.4 + 0.4 * f64::from(i % 3))], &[1.0, 0.9, 0.75, 0.6, thin]), 0.3));
        }
    }
    // ladle, and the hat: a band with a full crown
    o.push(add(k.cone([3.9, -2.3, 15.2], [2.6, -3.1, 7.2], thin.max(0.5), thin.max(0.5)), 0.1));
    let hat = Local::new(k.p(0.0, 1.1, 12.4), k.r * rot(-12.0, 6.0, 0.0), 1.0);
    o.push(add(hat.disc([0.0, 0.0, -0.4], [0.0, 0.0, 1.5], 1.6, 1.6, 0.1), 0.05));
    o.push(add(hat.ell([0.0, 0.0, 2.6], [2.3, 2.3, 1.3]), 0.1));
    let creature = solid(Field::from_ops(&o, cfg.vox(0.12), 0.6));
    let ears = [-1.0, 1.0].map(|s| at(&sphere(0.9, cfg.seg(20)), v(4.8 * s, 0.0, 5.6)));
    at(&union(&[kettle, creature, union(&ears)]), c)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The soup has not left its kettle altogether, and it sits below the roof.
    #[test]
    fn soup_is_one_body() {
        for fdm in [false, true] {
            let m = soup(&Cfg { draft: true, fdm, ..Cfg::default() });
            assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "fdm {fdm}");
            assert!(crate::kits::village::bounds(&m)[5] < 25.0);
        }
    }

    /// Each piece is one body, and the roof does not cut into the hall.
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        for fdm in [false, true] {
            crate::kits::isle_life::check_pieces(build(&Cfg { draft: true, fdm, ..Cfg::default() }).unwrap());
        }
    }
}
