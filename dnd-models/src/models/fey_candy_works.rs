//! Confectioner's Kitchen (#1597), 2x2: the workshop in which candy creatures are made. Gingerbread walls with piped icing, and three
//! guards in a row on the baking tray before them, from the bare biscuit to the finished soldier. Inside are two copper kettles on
//! the stove, a hook for pulling taffy, a rack of molds, a table with rolled dough, and sacks of sugar. The roof of biscuits with
//! its chimney of whipped cream lifts off. Pieces: kitchen, roof.
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::fey::*;
use crate::kits::fey_candy::{gumdrop, lollipop, peppermint, striped};
use crate::kits::fey_sweets::*;
use crate::kits::forest::sack;
use crate::kits::underdark::{ball, filled, lathe};
use crate::kits::village::{bx, chain, cyl_x, cyl_y, diff, hull, on_face, prism_on, torus, union, T};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half the width of a plate.
const LIM: f64 = 25.2;
/// Outside of the walls: width, depth, and y of the middle.
const W: f64 = 38.0;
const D: f64 = 32.0;
const CY: f64 = 8.0;
/// Floor and top of the walls.
const FZ: f64 = 2.8;
const ZT: f64 = 37.0;
/// Clear width and height of the door, and its middle.
const DOOR: [f64; 2] = [12.0, 30.5];
const DX: f64 = -10.0;
/// Lip of the roof: depth, thickness, play.
const LIP: [f64; 3] = [3.0, 2.0, 0.3];
/// Roof: half its width, height of its edge, first and last y. It rises at 45 degrees.
const EAVE: [f64; 2] = [21.8, 1.8];
const ROOF_Y: [f64; 2] = [-10.2, 24.8];
/// Height of the hollow of the roof over the wall, at its sides.
const LOFT: f64 = 4.0;

/// Something built for a face of the house.
fn face(m: &Manifold, side: &str) -> Manifold {
    on_face(m, side, W, D).translate(0.0, CY, 0.0)
}

/// Round window in the frame of a face: [ring of icing, cutter, bars of candy].
fn window(cfg: &Cfg, x: f64, z: f64, r: f64) -> [Manifold; 3] {
    let b = cfg.pick(0.5, 0.65);
    let ring = torus(r + 0.7, 0.95, cfg.seg(16), cfg.seg(48)).rotate(90.0, 0.0, 0.0).translate(x, 0.0, z);
    let bars = union(&[bx(x - b, x + b, 0.7, 1.9, z - r - 0.6, z + r + 0.6), bx(x - r - 0.6, x + r + 0.6, 0.7, 1.9, z - b, z + b)]);
    [ring, cyl_y(x, z, r, -3.0, T + 3.0, cfg.seg(40)), bars]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1597);
    let kitchen = kitchen(cfg, &mut rng);
    filled(vec![("kitchen", kitchen), ("roof", roof(cfg))])
}

fn kitchen(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x1, y0, y1) = (W / 2.0, CY - D / 2.0, CY + D / 2.0);
    let mut shell = vec![bx(-x1, x1, y0, y1, GROUND - 0.3, ZT), icing(cfg)];
    let mut cuts = vec![bx(T - x1, x1 - T, y0 + T, y1 - T, FZ, ZT + 1.0)];
    // the floor is a waffle
    let g = 0.5 * cfg.pick(0.4, 0.55);
    for k in -3..=3 {
        let q = 4.6 * f64::from(k);
        cuts.push(bx(q - g, q + g, y0 + T, y1 - T, FZ - 0.4, FZ + 1.0));
        cuts.push(bx(T - x1, x1 - T, CY + q - g, CY + q + g, FZ - 0.4, FZ + 1.0));
    }
    let mut bars = Vec::new();
    for (side, x, z, r) in [("front", 9.5, 24.0, 4.0), ("left", -9.0, 24.0, 3.4), ("left", 9.0, 24.0, 3.4), ("right", -8.0, 25.5, 3.2), ("right", 8.0, 25.5, 3.2)] {
        let [ring, pane, cross] = window(cfg, x, z, r).map(|m| face(&m, side));
        shell.push(ring);
        cuts.push(pane);
        bars.push(cross);
    }
    let [w, h] = DOOR;
    shell.push(round_arch(cfg, w + 3.4, h + 1.7, FZ, y0 - 0.9, y0 + 1.0).translate(DX, 0.0, 0.0));
    cuts.push(round_arch(cfg, w, h, FZ, y0 - 3.0, y0 + T + 1.0).translate(DX, 0.0, 0.0));
    // nothing on the walls rises into the roof
    let shell = &diff(&union(&shell), &cuts) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, ZT);
    let fit = &union(&furniture(cfg)) ^ &bx(1.0 - x1, x1 - 1.0, y0 + 1.0, y1 - 1.0, FZ - 0.3, ZT - LIP[0] - 0.4);
    // discs that cover the house and the tray
    let mut keep = vec![[0.0, CY, 12.0], [-20.4, -18.6, 2.6], [DX, -14.0, 3.6], [DX - 1.0, -20.6, 3.6]];
    keep.extend([-10.0, 10.0].into_iter().flat_map(|x| [1.0, 15.0].map(|y| [x, y, 13.6])));
    keep.extend([0.0, 8.8, 17.4].map(|x| [x, -17.0, 7.6]));
    let mut all = vec![meadow(cfg, 2.0, 2.0, rng, &keep, &[], 4), shell, fit];
    all.extend(bars);
    all.extend(yard(cfg));
    &union(&all) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, ZT)
}

/// Icing on the walls: seams at the corners and the foot, garlands under the eaves with gumdrops, canes at the door, peppermints,
/// lollipops, and a heart on the rear.
fn icing(cfg: &Cfg) -> Manifold {
    let (x1, y0, y1) = (W / 2.0, CY - D / 2.0, CY + D / 2.0);
    let r = cfg.pick(0.9, 1.0);
    let z = FZ + 0.9;
    let corners = [[-x1, y0], [x1, y0], [x1, y1], [-x1, y1]];
    let mut m: Vec<Manifold> = corners.iter().map(|&[x, y]| chain(&[v(x, y, GROUND), v(x, y, ZT - 1.0)], &[r], cfg.seg(16))).collect();
    m.extend((0..4).map(|k| (corners[k], corners[(k + 1) % 4])).map(|(a, b)| chain(&[v(a[0], a[1], z), v(b[0], b[1], z)], &[r], cfg.seg(16))));
    let front = v(0.0, -1.0, 0.0);
    for (side, half, n) in [("front", x1, 7), ("back", x1, 7), ("left", D / 2.0, 6), ("right", D / 2.0, 6)] {
        let mut on = vec![swags(cfg, [-half, half], ZT - 1.4, n, 2.4, cfg.pick(0.6, 0.75))];
        // gumdrops where the garland is tied, but not over the door
        for x in linspace(-half, half, n + 1).skip(1).take(n - 1) {
            if side != "front" || x > DX + 8.0 {
                on.push(gumdrop(cfg, v(x, 0.0, ZT - 2.4), front, 1.15));
            }
        }
        match side {
            "front" => on.extend([[2.2, 22.0], [16.6, 27.6], [16.4, 12.0], [3.0, 11.0]].map(|[x, z]| peppermint(cfg, v(x, 0.0, z), front, 1.9))),
            "back" => {
                let heart: Vec<V3> = linspace(0.0, 2.0 * PI, 41)
                    .map(|t| v(0.44 * 16.0 * t.sin().powi(3), 0.0, 19.4 + 0.44 * (13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos())))
                    .collect();
                on.push(chain(&heart, &[0.8], cfg.seg(14)));
                on.push(peppermint(cfg, v(0.0, 0.0, 19.6), front, 2.8));
                for s in [-1.0, 1.0] {
                    // a little deeper in the wall, so that it stays on the plate
                    on.push(lollipop(cfg, v(12.6 * s, cfg.pick(0.1, 0.3), 6.0), 15.0, 2.6, 0.0));
                    on.extend([[7.2, 9.4], [15.4, 29.6]].map(|[x, z]| gumdrop(cfg, v(s * x, 0.0, z), front, 1.4)));
                }
            }
            _ => {
                on.push(lollipop(cfg, v(0.0, 0.0, 7.0), 11.6, 2.2, 0.0));
                for s in [-1.0, 1.0] {
                    on.push(peppermint(cfg, v(8.6 * s, 0.0, 12.0), front, 2.3));
                    on.extend([[4.2, 9.0], [13.2, 9.0]].map(|[x, z]| gumdrop(cfg, v(s * x, 0.0, z), front, 1.3)));
                }
            }
        }
        m.push(face(&union(&on), side));
    }
    // canes at the door, a knob on each
    for x in [DX - 8.7, DX + 8.7] {
        let y = y0 - 0.7;
        m.push(striped(cfg, &[v(x, y, GROUND - 0.3), v(x, y, 29.0)], 1.25, 4.5));
        m.push(ball(cfg, x, y, 29.5, 1.8, [1.0; 3], 24));
    }
    union(&m)
}

fn furniture(cfg: &Cfg) -> Vec<Manifold> {
    let mut m = stove(cfg);
    m.extend(hook(cfg));
    m.extend(rack(cfg));
    m.extend(work_table(cfg));
    // sacks of sugar, the last one open
    for (x, y, k, a) in [(6.6, 19.0, 1.35, 8.0), (13.0, 19.4, 1.35, -12.0)] {
        m.push(sack(cfg, 0.0, 0.0, 0.0).scale(k, k, k).rotate(0.0, 0.0, a).translate(x, y, FZ - 0.1));
    }
    m.push(sack(cfg, 0.0, 0.0, 0.0).scale(1.3, 1.3, 1.3).translate(9.8, 19.6, FZ + 2.3));
    m.push(lathe(cfg, &[[0.0, -0.3], [2.3, -0.3], [2.6, 1.6], [2.2, 3.6], [2.5, 4.2], [1.9, 4.2], [0.0, 5.2]], 13.6, -2.6, FZ, 32));
    // the door stands open into the room, on the left of someone who enters, a round hole like a bitten biscuit in it
    let bite = union(&[[0.0, 22.0], [1.3, 22.8], [-1.3, 22.8]].map(|[x, z]| cyl_y(x, z, 1.1, -1.0, 4.0, 20)));
    let y = CY - D / 2.0 + T;
    m.push(door_leaf(cfg, DOOR, &[bite]).translate(5.3, 0.0, 0.0).rotate(0.0, 0.0, 86.0).translate(DX - 4.7, y - 0.6, FZ - 0.2));
    m
}

/// Stove of biscuit bricks along the right wall with two fires, two copper kettles on it and a ladle in one.
fn stove(cfg: &Cfg) -> Vec<Manifold> {
    let (x0, x1, y0, y1, h) = (9.2, 17.5, 1.4, 15.6, 7.4);
    let block = bx(x0, x1, y0, y1, FZ - 0.3, FZ + h);
    let g = 0.5 * cfg.pick(0.35, 0.5);
    let mut cuts: Vec<Manifold> = [2.4, 4.8].map(|z| bx(x0 - 1.0, x0 + 0.35, y0 - 1.0, y1 + 1.0, FZ + z - g, FZ + z + g)).to_vec();
    let ys = [y0 + 3.6, y1 - 3.6];
    for y in ys {
        cuts.push(hull(&[bx(x0 - 1.0, x0 + 3.0, y - 1.7, y + 1.7, FZ + 0.8, FZ + 2.6), cyl_x(y, FZ + 2.6, 1.7, x0 - 1.0, x0 + 3.0, cfg.seg(24))]));
    }
    let mut m = vec![diff(&block, &cuts), bx(x0 - 0.5, x1, y0 - 0.5, y1 + 0.5, FZ + h - 1.2, FZ + h)];
    for y in ys {
        // embers
        m.extend([-0.8, 0.6].map(|q| ball(cfg, x0 + 1.9, y + q, FZ + 1.0, 0.9, [1.0; 3], 14)));
        m.push(kettle(cfg, 3.3).rotate(0.0, 0.0, 90.0).translate(x0 + 4.0, y, FZ + h));
    }
    let top = FZ + h + 3.9;
    m.push(chain(&[v(x0 + 4.4, ys[0], top), v(x0 + 2.2, ys[0] + 0.6, top + 3.0), v(x0 + 0.6, ys[0] + 1.0, top + 6.0)], &[cfg.pick(0.5, 0.65)], cfg.seg(12)));
    m
}

/// The pulling hook on the left wall, between the windows, with a rope of taffy over it that runs into a tub.
fn hook(cfg: &Cfg) -> Vec<Manifold> {
    let x0 = T - W / 2.0;
    // clear of the open door and of the window behind it
    let (y, z) = (CY + 1.6, 27.0);
    let r = cfg.pick(0.9, 1.0);
    let p = |x: f64, dz: f64| v(x0 + x, y, z + dz);
    let mut m = vec![
        // the plate is held to the wall by two studs
        bx(x0 - 0.6, x0 + 1.0, y - 2.2, y + 2.2, z - 3.4, z + 3.0),
        chain(&[p(0.0, 0.0), p(3.2, 0.2), p(4.8, -0.6), p(5.2, -2.2), p(4.6, -3.6), p(3.4, -4.0), p(2.6, -3.2)], &[1.2 * r, r], cfg.seg(16)),
        lathe(cfg, &[[0.0, -0.3], [2.9, -0.3], [3.5, 4.6], [2.8, 4.6], [2.7, 3.8], [0.0, 3.8]], x0 + 4.0, y, FZ, 40),
    ];
    m.extend([-2.6, 2.2].map(|dz| ball(cfg, x0 + 1.0, y, z + dz, 0.7, [1.0; 3], 14)));
    // two strands that twist round each other between the hook and the tub
    let (za, zb) = (z - 3.8, FZ + 3.6);
    for s in [-1.0, 1.0] {
        let line = linspace(0.0, 1.0, 17).map(|t| {
            let (sn, c) = (s * 0.5 * PI + 3.0 * PI * t).sin_cos();
            let q = 0.95 + 0.5 * (PI * t).sin();
            v(x0 + 4.0 + q * c, y + q * sn, za + (zb - za) * t)
        });
        m.push(chain(&line.collect::<Vec<_>>(), &[1.05], cfg.seg(14)));
    }
    m.push(ball(cfg, x0 + 4.0, y, za + 0.6, 1.5, [1.0, 1.25, 0.8], 24));
    m.push(ball(cfg, x0 + 4.0, y, FZ + 3.8, 2.3, [1.0, 1.0, 0.5], 24));
    m
}

/// Rack of molds along the rear wall: three shelves with four molds each.
fn rack(cfg: &Cfg) -> Vec<Manifold> {
    let y1 = CY + D / 2.0 - T;
    let (x0, x1, y0) = (-15.8, 3.6, y1 - 4.2);
    let mut m = vec![bx(x0, x1, y1 - 1.0, y1 + 0.5, FZ - 0.3, FZ + 25.0)];
    m.extend([x0, x1 - 1.4].map(|x| bx(x, x + 1.4, y0, y1, FZ - 0.3, FZ + 25.0)));
    for (i, z) in [1.4, 9.0, 16.6].into_iter().enumerate() {
        // the front of a shelf is a rail that holds the molds
        m.push(bx(x0, x1, y0, y1, FZ + z - 1.4, FZ + z));
        m.push(bx(x0, x1, y0, y0 + 0.9, FZ + z - 0.1, FZ + z + 0.8));
        for k in 0..4 {
            let x = x0 + 3.65 + 4.05 * k as f64 + 0.05 * (i * k) as f64;
            m.push(mold(cfg, k + i).scale(0.85, 1.0, 1.0).rotate(-9.0, 0.0, 0.0).translate(x, y1 - 2.4, FZ + z - 0.1));
        }
    }
    // a crown of icing on the rack
    m.push(swags(cfg, [x0 + 0.7, x1 - 0.7], 0.0, 4, -1.2, cfg.pick(0.6, 0.75)).translate(0.0, y1 - 1.0, FZ + 25.0));
    m
}

/// Table with rolled dough, from which a guard has been cut, a rolling pin and the cutter.
fn work_table(cfg: &Cfg) -> Vec<Manifold> {
    let (x, y, z) = (0.4, 7.4, FZ + 7.6);
    let foot = |r: f64, z0: f64, h: f64| hull(&[bx(x - 0.6 * r, x + 0.6 * r, y - r, y + r, z0, z0 + h), bx(x - r, x + r, y - 0.7 * r, y + 0.7 * r, z0, z0 + h)]);
    let mut m = vec![
        foot(3.0, FZ - 0.3, 1.6),
        foot(1.9, FZ, z - FZ),
        hull(&[foot(1.9, z - 4.6, 0.1), bx(x - 4.2, x + 4.2, y - 5.4, y + 5.4, z - 1.1, z - 1.0)]),
        bx(x - 4.2, x + 4.2, y - 5.4, y + 5.4, z - 1.1, z),
    ];
    let q = |a: f64, b: f64, r: f64| crate::kits::village::cyl(x - 0.8 + a, y - 0.6 + b, z + 0.35, r, 2.0, 20);
    let limb = |a: [f64; 2], b: [f64; 2], r: f64| hull(&[q(a[0], a[1], r), q(b[0], b[1], r)]);
    let man = [q(0.0, 2.2, 0.95), limb([0.0, 1.2], [0.0, -0.4], 0.8), limb([-1.7, 0.7], [1.7, 0.7], 0.45), limb([0.0, -0.4], [-0.9, -2.2], 0.5), limb([0.0, -0.4], [0.9, -2.2], 0.5)];
    let sheet = hull(&[[-2.4, -3.2], [2.2, -3.4], [2.5, 2.6], [-1.6, 3.6]].map(|[a, b]| &q(a, b, 0.6).translate(0.0, 0.0, -0.55) ^ &bx(-30.0, 30.0, -30.0, 30.0, z - 0.2, z + 0.9)));
    m.push(diff(&sheet, &man));
    let y = y + 4.2;
    m.push(cyl_x(y, z + 0.9, 1.0, x - 2.6, x + 2.6, cfg.seg(24)));
    m.push(cyl_x(y, z + 0.9, cfg.pick(0.5, 0.6), x - 3.9, x + 3.9, cfg.seg(16)));
    m
}

/// Before the house: the tray with the three guards, biscuits for stepping stones, a lollipop tree, gumdrop bushes.
fn yard(cfg: &Cfg) -> Vec<Manifold> {
    let g = GROUND;
    let (x0, x1, y0, y1) = (-6.0, 24.8, -23.6, -10.6);
    let rim = [[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]].map(|[x, y]| v(x + if x < 0.0 { 0.7 } else { -0.7 }, y + if y < -17.0 { 0.7 } else { -0.7 }, g + 1.0));
    let mut m = vec![bx(x0 + 0.4, x1 - 0.4, y0 + 0.4, y1 - 0.4, g - 0.3, g + 0.8), chain(&rim, &[0.7], cfg.seg(14))];
    for (k, x) in [0.4, 8.8, 17.2].into_iter().enumerate() {
        m.push(guard(cfg, k).rotate(0.0, 0.0, 35.0).translate(x, -17.0, g + 0.7));
    }
    m.push(biscuit(cfg, DX, -13.6, g, 3.0, 0.9));
    m.push(biscuit(cfg, DX - 1.2, -20.6, g, 3.0, 0.9));
    m.push(lollipop(cfg, v(-20.4, -18.6, g + 0.2), 21.4, 3.4, -20.0));
    m.push(dollop(cfg, 2.3, 2.6).translate(-20.4, -18.6, g));
    for (k, y) in [-4.0, 3.6, 11.0, 18.4].into_iter().enumerate() {
        let r = [2.1, 1.7, 2.3, 1.8][k];
        m.push(gumdrop(cfg, v(22.4, y, g), UP, r));
        m.push(gumdrop(cfg, v(-22.4, y + 2.4, g), UP, 0.25 + [1.8, 2.2, 1.6, 2.0][k]));
    }
    m
}

/// The roof: two slopes of round biscuits, gables with a window in front, icing and gumdrops, the chimney.
fn roof(cfg: &Cfg) -> Manifold {
    let [e, h] = EAVE;
    let [y0, y1] = ROOF_Y;
    // a profile (x, z over the wall) between two values of y
    let along = |p: &[[f64; 2]], a: f64, b: f64| prism_on(p, -b, -a, M3([v(1.0, 0.0, 0.0), UP, v(0.0, -1.0, 0.0)]), v(0.0, 0.0, ZT));
    let tent = |x: f64, low: f64, side: f64| [[-x, low], [x, low], [x, side], [0.0, side + x], [-x, side]];
    let front = CY - D / 2.0;
    let [deep, thick, play] = LIP;
    let (lx, ly) = (W / 2.0 - T - play, D / 2.0 - T - play);
    // the front gable stands back under the edge of the roof; it is cut before anything is set on it
    let gable = front - 0.2;
    let slopes = &along(&tent(e, 0.0, h), y0, y1) - &along(&tent(17.6, -0.1, 2.6), y0 - 1.0, gable);
    let mut m = vec![slopes, bx(-lx, lx, CY - ly, CY + ly, ZT - deep, ZT + 0.5)];
    let mut cuts = vec![
        // hollow: the lip, and the loft over it
        bx(thick - lx, lx - thick, CY - ly + thick, CY + ly - thick, ZT - deep - 0.1, ZT + 0.1),
        along(&tent(lx - thick, 0.0, LOFT), CY - ly + 0.7, CY + ly - 0.7),
    ];
    // biscuits
    let d = 2f64.sqrt().recip();
    let r = 2.75;
    for s in [-1.0, 1.0] {
        let (slope, n) = (v(-s * d, 0.0, d), v(s * d, 0.0, d));
        let foot = v(s * e, 0.0, ZT + h);
        for row in 0..6 {
            let up = foot + slope * (2.6 + 4.9 * row as f64);
            let k = if row % 2 == 0 { 7 } else { 6 };
            for i in 0..k {
                let y = 0.5 * (y0 + y1) + 5.0 * (i as f64 - 0.5 * (k - 1) as f64);
                let disc = lathe(cfg, &[[0.0, -0.6], [r, -0.6], [r, 0.35], [r - 0.45, 0.8], [0.0, 0.8]], 0.0, 0.0, 0.0, 28);
                m.push(crate::kits::village::place(&disc, M3([v(0.0, s, 0.0), slope, n]), v(up[0], y, up[2])));
            }
        }
        // icing along the edge, wavy
        let edge = linspace(y0 + 0.9, y1 - 0.9, 41).map(|y| foot + slope * (0.5 + 0.5 * (1.3 * y).sin()) + v(0.0, y, 0.0));
        m.push(chain(&edge.collect::<Vec<_>>(), &[0.85], cfg.seg(14)));
        // and up the front
        let steps = linspace(0.03, 0.97, 25).enumerate().map(|(i, t)| foot + slope * (t * e / d - if i % 2 == 0 { 0.5 } else { 0.0 }) + v(0.0, y0 + 0.75, 0.0));
        m.push(chain(&steps.collect::<Vec<_>>(), &[0.75], cfg.seg(14)));
    }
    // ridge: gumdrops between two dollops
    let ridge = ZT + h + e;
    m.push(chain(&[v(0.0, y0 + 0.9, ridge), v(0.0, y1 - 0.9, ridge)], &[0.9], cfg.seg(16)));
    for y in linspace(y0 + 6.4, y1 - 6.4, 6) {
        m.push(gumdrop(cfg, v(0.0, y, ridge + 0.5), UP, 1.4));
    }
    m.extend([y0 + 2.6, y1 - 2.6].map(|y| dollop(cfg, 2.3, 4.4).translate(0.0, y, ridge - 0.4)));
    // the gable window with gumdrops round it
    let z = ZT + 9.4;
    let [ring, pane, cross] = window(cfg, 0.0, z, 3.0).map(|w| w.translate(0.0, gable, 0.0));
    m.push(ring);
    cuts.push(&pane ^ &bx(-5.0, 5.0, gable - 3.0, CY, ZT, z + 9.0));
    for a in [-66.0, -33.0, 0.0, 33.0, 66.0f64] {
        let (s, c) = a.to_radians().sin_cos();
        m.push(gumdrop(cfg, v(6.4 * s, gable, z + 6.4 * c), v(0.0, -1.0, 0.0), 1.1));
    }
    m.extend([-10.6, 10.6].map(|x| peppermint(cfg, v(x, gable, ZT + 4.2), v(0.0, -1.0, 0.0), 2.3)));
    // chimney: wafers up to the cream
    let (x, y, top) = (10.4, 13.6, ZT + 25.0);
    let mut stack = vec![bx(x - 3.2, x + 3.2, y - 3.2, y + 3.2, ZT + 8.0, top)];
    let mut z = ZT + 14.6;
    while z < top - 1.0 {
        stack.push(bx(x - 3.6, x + 3.6, y - 3.6, y + 3.6, z, z + 1.1));
        z += 2.4;
    }
    m.push(union(&stack));
    m.push(dollop(cfg, 4.9, 9.4).translate(x, y, top - 0.2));
    // the cherry
    m.push(ball(cfg, x - 1.6, y - 2.4, top + 6.0, 1.5, [1.0; 3], 24));
    let m = diff(&union(&m), &cuts);
    // nothing but the lip hangs below the edge of the roof
    let keep = union(&[bx(-LIM, LIM, -LIM, LIM, ZT, 120.0), bx(-lx, lx, CY - ly, CY + ly, ZT - deep, ZT + 1.0)]);
    &(&m + &cross) ^ &keep
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(build);
    }

    /// The door ends below the lip of the roof, the roof keeps its thickness and stays on the plate, and the lip hangs from it.
    #[test]
    fn the_roof_fits() {
        let [deep, thick, play] = LIP;
        assert!(DOOR[1] >= 30.0 && FZ + DOOR[1] <= ZT - deep);
        let [e, h] = EAVE;
        assert!(e < LIM && ROOF_Y[0] > -LIM && ROOF_Y[1] < LIM);
        let half = W / 2.0 - T - play - thick;
        // vertical distance between the slopes outside and inside, across the slope
        let over = (h + e) - (LOFT + half);
        assert!(over / 2f64.sqrt() >= T, "{over}");
        // the slope covers the outer edge of the lip
        assert!(h + e - (half + thick) > 2.0);
    }
}
