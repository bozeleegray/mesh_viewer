//! Gingerbread Cottage (#1595), 2x2. Pieces: cottage, roof.
//!
//! A path between gumdrops leads through the candy-cane fence to an open door. Inside stand the oven, out of which the witch's
//! striped legs stick, and the cage with a gingerbread prisoner. The roof of wafer tiles lifts off.
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::fey::{biscuit, door_leaf, meadow, round_arch, teacup, GROUND};
use crate::kits::fey_candy::*;
use crate::kits::reef_growth::bead;
use crate::kits::ruin_props::barrel;
use crate::kits::underdark::{ball, filled, lathe, polar, stool, table};
use crate::kits::village::{at, bx, chain, cyl, cyl_x, cyl_y, diff, hull, on_face, place, prism_on, sphere, torus, union, T};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const LIM: f64 = 25.2;
/// House: width, depth, y of its middle, floor and top of the walls.
const W: f64 = 34.0;
const D: f64 = 30.0;
const YC: f64 = 5.0;
const FZ: f64 = 3.2;
const ZT: f64 = 39.2;
const DOOR: [f64; 2] = [12.0, 30.5];
/// Roof: half span and height of the eaves, half its length, slope in degrees.
const EAVES: [f64; 2] = [19.2, ZT + 2.2];
const GABLE: f64 = 16.6;
const PITCH: f64 = 50.0;
/// Middle of the oven in y, and the cage [x, y, radius].
const OVEN: f64 = 8.5;
const CAGE: [f64; 3] = [-9.0, 11.6, 4.8];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1595);
    let rng = &mut rng;
    let mut parts = vec![walls(cfg, rng), oven(cfg), cage(cfg)];
    parts.extend(room(cfg));
    // nothing stands above the top of the walls, where the roof lies
    let house = &union(&parts) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, ZT);
    let cottage = &union(&[house, yard(cfg, rng)]) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 60.0);
    filled(vec![("cottage", cottage), ("roof", roof(cfg, rng).translate(0.0, YC, 0.0))])
}

/// From the frame of a wall (x along it, y = 0 its outer face, z up) to the house.
fn wall(m: &Manifold, side: &str) -> Manifold {
    on_face(m, side, W, D).translate(0.0, YC, 0.0)
}

/// Window w wide and h high with its sill at z: a frame of icing and the hole.
fn window(cfg: &Cfg, x: f64, z: f64, w: f64, h: f64) -> [Manifold; 2] {
    let (a, b) = (0.5 * w + 0.5, h + 0.5);
    let r = cfg.pick(0.9, 1.05);
    let frame = bead(cfg, &flat, &[[x - a, z - 0.5], [x + a, z - 0.5], [x + a, z + b], [x - a, z + b], [x - a, z - 0.5]], r);
    // a sill of icing with drips
    let drip = [-0.36, 0.05, 0.4].map(|k| bead(cfg, &flat, &[[x + k * w, z - 0.6], [x + k * w, z - 1.6 - 2.4 * (k - 0.05).abs()]], 0.8 * r));
    [union(&[&[frame][..], &drip].concat()), bx(x - 0.5 * w, x + 0.5 * w, -3.0, T + 1.0, z, z + h)]
}

/// Biscuit walls, pricked before baking, with seams of icing at the corners and drips under the roof; the floor of chocolate.
fn walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (hw, hd) = (0.5 * W, 0.5 * D);
    let slab = bx(-hw, hw, YC - hd, YC + hd, 0.6, ZT);
    let mut cuts = vec![bx(T - hw, hw - T, YC - hd + T, YC + hd - T, FZ, ZT + 9.0)];
    let g = cfg.pick(0.3, 0.4);
    for q in [-10.0, -5.0, 0.0, 5.0, 10.0] {
        cuts.push(bx(q - g, q + g, YC - hd + T, YC + hd - T, FZ - 0.4, FZ + 1.0));
        cuts.push(bx(T - hw, hw - T, YC + q - g, YC + q + g, FZ - 0.4, FZ + 1.0));
    }
    // holes of the fork, inside and outside
    let pit = cfg.pick(0.42, 0.55);
    for (side, half) in [("front", hw), ("back", hw), ("left", hd), ("right", hd)] {
        let mut pits = Vec::new();
        let n = (2.0 * half / 4.6).floor();
        for i in 0..7 {
            for k in 0..n as usize - i % 2 {
                let x = 4.6 * (k as f64 - 0.5 * (n - 1.0 - (i % 2) as f64));
                let z = 6.4 + 4.9 * i as f64;
                pits.push(cyl_y(x, z, pit, -0.5, 0.45, 10));
                if x.abs() < half - T - 1.0 {
                    pits.push(cyl_y(x, z, pit, T - 0.45, T + 0.5, 10));
                }
            }
        }
        cuts.push(wall(&union(&pits), side));
    }
    let shell = diff(&slab, &cuts);

    let (mut on, mut holes) = (Vec::new(), Vec::new());
    let mut hole = |[frame, cut]: [Manifold; 2], side: &str, on: &mut Vec<Manifold>| {
        on.push(wall(&frame, side));
        holes.push(wall(&cut, side));
    };
    for x in [-12.2, 12.2] {
        hole(window(cfg, x, 20.6, 4.6, 7.0), "front", &mut on);
        hole(window(cfg, x.signum() * 10.4, 19.6, 5.4, 7.6), "back", &mut on);
        for side in ["left", "right"] {
            hole(window(cfg, x.signum() * 9.0, 20.6, 5.6, 7.6), side, &mut on);
        }
    }
    let on_wall = |x: f64, z: f64| flat(x, z).0;
    let n = v(0.0, -1.0, 0.0);
    // front: gingerbread people beside the door, a heart over each window
    let mut face = Vec::new();
    for x in [-12.2, 12.2] {
        face.push(ginger(cfg, 9.6, 1.8, if x < 0.0 { [-0.2, 1.0] } else { [1.0, -0.2] }).translate(x, 0.0, 5.2));
        face.push(peppermint(cfg, on_wall(x, 32.4), n, 1.9));
    }
    on.push(wall(&union(&face), "front"));
    // rear: a large one between two canes
    let mut face = vec![ginger(cfg, 17.0, 2.0, [1.0, 1.0]).translate(0.0, 0.0, 12.6), heart(cfg, on_wall(0.0, 8.6), n, 2.4)];
    for q in [-1.0, 1.0] {
        let cane = cane_line(v(0.0, 0.0, 0.0), 11.0, 2.0, 0.0);
        face.push(striped(cfg, &cane, 1.0, 4.4).translate(-2.0, 0.0, 4.4).rotate(0.0, 0.0, if q > 0.0 { 0.0 } else { 180.0 }).translate(10.4 * q, 0.0, 0.0));
        face.push(gumdrop(cfg, on_wall(5.0 * q, 7.0), n, 1.3));
    }
    on.push(wall(&union(&face), "back"));
    for side in ["left", "right"] {
        let mut face = vec![heart(cfg, on_wall(0.0, 25.4), n, 2.7), peppermint(cfg, on_wall(0.0, 11.4), n, 3.4)];
        for q in [-1.0, 1.0] {
            face.push(ginger(cfg, 9.6, 1.8, [0.8 * q, -0.8 * q]).translate(9.0 * q, 0.0, 5.0));
            face.push(gumdrop(cfg, on_wall(4.8 * q, 17.0), n, 1.2));
            face.push(gumdrop(cfg, on_wall(3.6 * q, 31.6), n, 1.1));
        }
        on.push(wall(&union(&face), side));
    }
    // icing: drips under the roof, a wavy line at the foot, zigzag seams at the corners
    for (side, half) in [("front", hw), ("back", hw), ("left", hd), ("right", hd)] {
        let us = linspace(1.2 - half, half - 1.2, (2.0 * half / 2.9) as usize).collect::<Vec<_>>();
        on.push(wall(&drips(cfg, &flat, &us, ZT - 0.9, 4.2, false, rng), side));
        let foot: Vec<[f64; 2]> = linspace(-half, half, 2 * (half / 1.9) as usize + 1).enumerate().map(|(i, x)| [x, 2.6 + 0.9 * (i % 2) as f64]).collect();
        on.push(wall(&bead(cfg, &flat, &foot, cfg.pick(0.8, 1.0)), side));
    }
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let line: Vec<V3> = linspace(1.6, ZT - 0.6, 21)
            .enumerate()
            .map(|(i, z)| if i % 2 == 0 { v(sx * (hw - 1.1), YC + sy * (hd + 0.1), z) } else { v(sx * (hw + 0.1), YC + sy * (hd - 1.1), z) })
            .collect();
        on.push(chain(&line, &[cfg.pick(0.95, 1.1)], cfg.seg(14)));
    }
    let door = wall(&round_arch(cfg, DOOR[0], DOOR[1], FZ, -4.0, T + 1.0), "front");
    holes.push(door);
    let mut all = vec![diff(&union(&[vec![shell], on].concat()), &holes)];
    // crosses in the windows
    for x in [-12.2, 12.2] {
        let q = cfg.pick(0.5, 0.65);
        let cross = |x: f64, z: f64, w: f64, h: f64| union(&[bx(x - 0.5 * w - 0.4, x + 0.5 * w + 0.4, 0.3, 0.3 + 2.0 * q, z + 0.5 * h - q, z + 0.5 * h + q), bx(x - q, x + q, 0.3, 0.3 + 2.0 * q, z - 0.4, z + h + 0.4)]);
        all.push(wall(&cross(x, 20.6, 4.6, 7.0), "front"));
        all.push(wall(&cross(x.signum() * 10.4, 19.6, 5.4, 7.6), "back"));
        for side in ["left", "right"] {
            all.push(wall(&cross(x.signum() * 9.0, 20.6, 5.6, 7.6), side));
        }
    }
    // icing and gumdrops round the door, and its leaf of chocolate, open
    let (r, zc) = (0.5 * DOOR[0] + 0.7, FZ + DOOR[1] - 0.5 * DOOR[0]);
    let mut line = vec![[r, GROUND]];
    line.extend(linspace(0.0, 180.0, 17).map(|a: f64| [r * a.to_radians().cos(), zc + r * a.to_radians().sin()]));
    line.push([-r, GROUND]);
    let mut frame = vec![bead(cfg, &flat, &line, cfg.pick(1.05, 1.15))];
    for a in linspace(18.0, 162.0, 5) {
        let (s, c) = a.to_radians().sin_cos();
        frame.push(gumdrop(cfg, on_wall((r + 0.4) * c, (zc + (r + 0.4) * s).min(ZT - 1.6)), n, 1.35));
    }
    all.push(&wall(&union(&frame), "front") - &wall(&round_arch(cfg, DOOR[0], DOOR[1], FZ, -4.0, T + 1.0), "front"));
    let hole = heart(cfg, v(0.0, 0.8, 23.4), n, 2.0).scale(1.0, 4.0, 1.0).translate(0.0, -2.4, 0.0);
    all.push(door_leaf(cfg, DOOR, &[hole]).translate(5.3, 0.0, 0.0).rotate(0.0, 0.0, 84.0).translate(-6.0, YC - hd + 0.8, FZ - 0.1));
    union(&all)
}

/// Oven at the right wall with a flue. Its door is folded down, and on it lie the legs of the witch.
fn oven(cfg: &Cfg) -> Manifold {
    let (x0, x1) = (6.6, 0.5 * W - T + 0.3);
    let (z, r) = (12.2, 5.6);
    let s = cfg.seg(16);
    let body = union(&[bx(x0, x1, OVEN - r, OVEN + r, FZ - 0.3, z), cyl_x(OVEN, z, r, x0, x1, cfg.seg(56)), cyl(12.4, OVEN, z, 2.0, ZT - 3.8 - z, cfg.seg(28))]);
    let arch = |w: f64, h: f64, z0: f64, d: f64| union(&[bx(x0 - 1.0, x0 + d, OVEN - w, OVEN + w, z0, z0 + h - w), cyl_x(OVEN, z0 + h - w, w, x0 - 1.0, x0 + d, cfg.seg(40))]);
    let g = cfg.pick(0.3, 0.42);
    let mut cuts = vec![arch(3.5, 6.9, 9.6, 5.2)];
    // joints between the lumps of sugar
    for (i, h) in [6.2, 9.4, 12.6, 15.4].into_iter().enumerate() {
        cuts.push(bx(x0 - 0.5, x0 + 0.4, -30.0, 30.0, h - g, h + g));
        for side in [-1.0, 1.0] {
            let y = OVEN + side * r;
            cuts.push(bx(x0 - 0.5, x1, y - 0.4, y + 0.4, h - g, h + g));
            let x = x0 + 2.6 + 1.6 * (i % 2) as f64;
            cuts.push(bx(x - g, x + g, y - 0.4, y + 0.4, h - 3.2, h));
        }
    }
    let mut out = vec![diff(&body, &cuts)];
    let rim: Vec<V3> = [vec![v(x0, OVEN - 4.1, 9.4)], linspace(180.0, 0.0, 11).map(|a: f64| v(x0, OVEN + 4.1 * a.to_radians().cos(), 13.0 + 4.1 * a.to_radians().sin())).collect(), vec![v(x0, OVEN + 4.1, 9.4)]].concat();
    out.push(chain(&rim, &[cfg.pick(0.75, 0.9)], s));
    for h in [21.0, 28.0] {
        out.push(at(&torus(2.0, cfg.pick(0.7, 0.85), 12, cfg.seg(28)), v(12.4, OVEN, h)));
    }
    // the open door on its bracket
    out.push(hull(&[bx(1.8, x0 + 0.3, OVEN - 3.7, OVEN + 3.7, 8.4, 9.7), bx(x0, x0 + 0.3, OVEN - 3.7, OVEN + 3.7, 3.5, 3.6)]));
    for (q, up) in [(-1.0, 1.5), (1.0, 0.7)] {
        let y = OVEN + 1.7 * q;
        out.push(striped(cfg, &[v(11.0, y, 10.5), v(6.0, y, 10.5), v(3.6, y + 0.3 * q, 10.6)], 1.05, 3.2));
        // pointed shoe
        out.push(chain(&[v(3.4, y + 0.3 * q, 10.9), v(2.4, y + 0.5 * q, 12.4), v(2.0, y + 0.7 * q, 13.7 + up), v(2.6, y + 0.8 * q, 14.6 + up)], &[1.25, 1.2, 0.9, cfg.pick(0.5, 0.65)], s));
        out.push(ball(cfg, 3.0, y + 0.4 * q, 12.0, 1.5, [0.6, 0.8, 0.5], 16));
    }
    union(&out)
}

/// The cage, a gingerbread man in it who holds on to the bars.
fn cage(cfg: &Cfg) -> Manifold {
    let [x, y, r] = CAGE;
    let q = cfg.pick(0.55, 0.65);
    let s = cfg.seg(12);
    let foot = FZ + 1.2;
    let top = 17.6;
    let mut out = vec![lathe(cfg, &[[0.0, -0.3], [r + 0.4, -0.3], [r + 0.4, 0.8], [r, 1.2], [0.0, 1.2]], x, y, FZ, 48)];
    out.push(ginger(cfg, 9.4, 2.4, [0.5, 0.5]).translate(x, y, foot - 0.2));
    for k in 0..10 {
        let p = |q: f64, z: f64| {
            let [a, b] = polar(x, y, q, 36.0 * f64::from(k) + 18.0);
            v(a, b, z)
        };
        let e = r - 0.3;
        out.push(chain(&[p(e, foot - 0.4), p(e, top), p(0.72 * e, top + 2.6), p(0.0, top + 6.6)], &[q], s));
    }
    for z in [foot + 6.4, top] {
        out.push(at(&torus(r - 0.3, 1.15 * q, 10, cfg.seg(48)), v(x, y, z)));
    }
    out.push(ball(cfg, x, y, top + 6.8, 1.3, [1.0; 3], 18));
    out.push(at(&torus(1.5, cfg.pick(0.5, 0.65), 10, cfg.seg(24)).rotate(90.0, 0.0, 0.0), v(x, y, top + 9.2)));
    // lock
    let [a, b] = polar(x, y, r + 0.1, 18.0);
    out.push(ball(cfg, a, b, foot + 6.4, 1.2, [0.9, 0.7, 1.1], 16));
    union(&out)
}

/// Table with the witch's hat, a shelf of jars, cask, stool and a broom.
fn room(cfg: &Cfg) -> Vec<Manifold> {
    let rear = YC + 0.5 * D - T;
    let (x, y) = (0.4, 13.2);
    let mut out = vec![
        table(cfg, x, y, FZ, 3.6, 7.6),
        // hat
        lathe(cfg, &[[0.0, -0.2], [2.5, -0.2], [2.5, 0.5], [1.5, 0.9], [1.3, 1.5], [0.0, 1.5]], x - 0.8, y + 0.6, FZ + 7.6, 28),
        chain(&[v(x - 0.8, y + 0.6, FZ + 8.8), v(x - 0.7, y + 0.6, FZ + 11.0), v(x - 0.1, y + 0.5, FZ + 12.8), v(x + 1.0, y + 0.4, FZ + 13.2)], &[1.35, 0.95, 0.65, 0.5], cfg.seg(16)),
        biscuit(cfg, x + 1.8, y - 1.7, FZ + 7.6, 1.5, 0.9),
        stool(cfg, 11.4, -0.4, FZ, 5.2, 2.0),
        teacup(cfg, 11.4, -0.4, FZ + 5.2, 1.4, 200.0),
        barrel(cfg, 11.2, -5.0, FZ, 2.5, 7.4, false),
        cream(cfg, 11.2, -5.0, FZ + 7.2, 2.3, 3.6),
        // shelf
        hull(&[bx(-5.4, 5.4, rear - 3.8, rear + 0.3, 27.4, 28.6), bx(-5.4, 5.4, rear - 0.1, rear + 0.3, 23.6, 23.7)]),
    ];
    for (x, r, h) in [(-3.8, 1.35, 3.4), (-0.4, 1.6, 2.8), (3.4, 1.4, 3.8)] {
        out.push(lathe(cfg, &[[0.0, -0.3], [0.9 * r, -0.3], [r, 0.4], [r, h - 0.8], [0.75 * r, h - 0.3], [0.75 * r, h], [r, h + 0.2], [0.8 * r, h + 0.9], [0.0, h + 1.2]], x, rear - 2.0, 28.6, 24));
    }
    // broom in the corner by the door
    let (a, b) = (v(-13.0, -5.4, FZ + 5.6), v(-14.0, -6.8, 27.0));
    out.push(chain(&[a, b], &[cfg.pick(0.6, 0.75)], 12));
    out.push(hull(&[at(&sphere(0.9, 14), a), ball(cfg, -12.8, -5.1, FZ + 0.4, 2.0, [0.9, 1.0, 0.3], 20)]));
    // biscuits in a stack
    for i in 0..4 {
        out.push(biscuit(cfg, -11.6 + 0.2 * f64::from(i % 2), 0.4, FZ + 1.1 * f64::from(i), 2.3, 1.1));
    }
    out
}

/// Meadow, gumdrop path, candy-cane fence and lollipops.
fn yard(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let g = GROUND;
    let mut keep = Vec::new();
    for x in [-8.5, 8.5] {
        for y in [-2.0, 5.0, 12.0] {
            keep.push([x, y, 10.6]);
        }
    }
    keep.extend([[0.0, -12.5, 6.4], [0.0, -17.5, 6.4], [0.0, -23.0, 6.4]]);
    let sweets = [[-12.6, -16.6, 16.0, 4.0], [12.8, -17.2, 12.6, 3.4]];
    keep.extend(sweets.map(|[x, y, _, _]| [x, y, 2.2]));
    let mut out = vec![meadow(cfg, 2.0, 2.0, rng, &keep, &[], 7)];
    for ([x, y, h, r], a) in sweets.into_iter().zip([-14.0, 18.0]) {
        out.push(lollipop(cfg, v(x, y, g), h, r, a));
    }
    // path of biscuit up to the door step
    out.push(bx(-4.2, 4.2, -LIM, -9.0, 0.6, g + 0.5));
    out.push(hull(&[bx(-6.8, 6.8, -12.4, -9.0, 0.6, 2.0), bx(-6.4, 6.4, -12.0, -9.0, 0.6, FZ - 0.2)]));
    for (i, y) in [-22.6, -18.6, -14.6].into_iter().enumerate() {
        out.push(biscuit(cfg, if i % 2 == 0 { -1.3 } else { 1.3 }, y, g + 0.4, 2.4, 0.5));
    }
    for y in linspace(-23.6, -14.4, 4) {
        for x in [-5.0, 5.0] {
            out.push(gumdrop(cfg, v(x, y, g), UP, 1.35));
        }
    }
    // fence: every cane is the same one
    let cane = |turn: f64, h: f64| striped(cfg, &cane_line(V3::splat(0.0), h, 1.8, turn), 1.05, 4.2);
    let ropes = cfg.pick(0.7, 0.85);
    for q in [-1.0, 1.0] {
        let row: Vec<V3> = [[8.4, -23.4], [13.4, -23.4], [18.4, -23.4], [23.4, -23.4], [23.4, -17.0], [23.4, -10.6], [23.4, -4.2], [23.4, 2.2], [23.4, 8.6], [23.4, 15.0], [23.4, 21.4]].map(|[x, y]| v(q * x, y, g)).into();
        // the hooks look toward the gate, on the sides toward the front
        let (a, b) = (cane(if q > 0.0 { 180.0 } else { 0.0 }, 10.4), cane(-90.0, 10.4));
        for (i, p) in row.iter().enumerate() {
            out.push(at(if i < 4 { &a } else { &b }, *p));
            out.push(ball(cfg, p[0], p[1], g, 1.75, [1.0, 1.0, 0.5], 16));
        }
        for w in row.windows(2) {
            let line = linspace(0.0, 1.0, 7).map(|t| w[0] + (w[1] - w[0]) * t + UP * (5.4 - 4.0 * 1.1 * t * (1.0 - t)));
            out.push(chain(&line.collect::<Vec<_>>(), &[ropes], cfg.seg(10)));
        }
        // gumdrops as bushes along the house
        for (y, r) in [(-6.4, 1.9), (0.6, 1.5), (7.0, 2.0), (13.6, 1.6), (18.6, 1.9)] {
            out.push(gumdrop(cfg, v(q * 20.2, y, g), UP, r));
        }
    }
    for x in [-14.0, -7.0, 0.0, 7.0, 14.0] {
        out.push(gumdrop(cfg, v(x, 22.9, g), UP, if x.abs() < 10.0 { 1.9 } else { 1.5 }));
    }
    union(&out)
}

/// The roof round x = y = 0: a gable with wafer tiles, its ends iced and set with sweets, a chimney of sugar lumps over the oven.
fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (hw, hd) = (0.5 * W, 0.5 * D);
    let [xe, ze] = EAVES;
    let (sn, cs) = PITCH.to_radians().sin_cos();
    let ridge = ze + xe * sn / cs;
    // both overhangs rise at 45 degrees from the walls
    let across = |poly: &[[f64; 2]], half: f64| prism_on(poly, -half, half, M3([v(1.0, 0.0, 0.0), UP, v(0.0, -1.0, 0.0)]), V3::splat(0.0));
    let along = |poly: &[[f64; 2]]| prism_on(poly, -40.0, 40.0, M3([v(0.0, 1.0, 0.0), UP, v(1.0, 0.0, 0.0)]), V3::splat(0.0));
    let over = GABLE - hd;
    let body = &across(&[[-hw, ZT], [hw, ZT], [xe, ze], [0.0, ridge], [-xe, ze]], GABLE) ^ &along(&[[-hd, ZT], [hd, ZT], [GABLE, ZT + over], [GABLE, 99.0], [-GABLE, 99.0], [-GABLE, ZT + over]]);
    let (pw, pd) = (hw - T - 0.3, hd - T - 0.3);
    let mut solid = vec![body, bx(-pw, pw, -pd, pd, ZT - 3.0, ZT + 0.5)];
    // chimney: lumps of sugar, cream for smoke
    let (cx, cy, c) = (10.2, OVEN - YC, 2.9);
    let top = ridge - 2.2;
    let g = cfg.pick(0.3, 0.42);
    let mut joints: Vec<Manifold> = (0..7).map(|i| top - 2.9 * f64::from(i)).map(|z| &bx(cx - 9.0, cx + 9.0, cy - 9.0, cy + 9.0, z - g, z + g) - &bx(cx - c + 0.4, cx + c - 0.4, cy - c + 0.4, cy + c - 0.4, 0.0, 99.0)).collect();
    for i in 0..7 {
        let (z, d) = (top - 2.9 * f64::from(i), if i % 2 == 0 { 0.0 } else { 1.2 });
        joints.push(&union(&[bx(cx + d - g, cx + d + g, cy - 9.0, cy + 9.0, z - 2.9, z), bx(cx - 9.0, cx + 9.0, cy - d - g, cy - d + g, z - 2.9, z)]) - &bx(cx - c + 0.4, cx + c - 0.4, cy - c + 0.4, cy + c - 0.4, 0.0, 99.0));
    }
    let chimney = diff(&bx(cx - c, cx + c, cy - c, cy + c, ze + 4.0, top), &joints);
    // tiles, but none through the chimney
    let len = xe / cs;
    let tiles = wafers(cfg, GABLE, len);
    let slope = |q: f64| place(&tiles, M3([v(0.0, q, 0.0), v(-q * cs, 0.0, sn), v(q * sn, 0.0, cs)]), v(q * xe, 0.0, ze));
    solid.extend([slope(1.0), slope(-1.0), chimney]);
    solid.push(at(&chain(&[v(-c, -c, 0.0), v(c, -c, 0.0), v(c, c, 0.0), v(-c, c, 0.0), v(-c, -c, 0.0)], &[cfg.pick(0.9, 1.05)], cfg.seg(14)), v(cx, cy, top)));
    solid.push(cream(cfg, cx, cy, top - 0.2, 2.9, 7.2));
    // icing on the ridge, gumdrops on it
    solid.push(chain(&[v(0.0, -GABLE - 0.4, ridge + 0.2), v(0.0, GABLE + 0.4, ridge + 0.2)], &[1.5], cfg.seg(18)));
    solid.extend(linspace(-GABLE + 1.4, GABLE - 1.4, 7).map(|y| gumdrop(cfg, v(0.0, y, ridge + 1.2), UP, 1.55)));
    let gable = gable(cfg, ridge, rng);
    solid.push(gable.translate(0.0, -GABLE, 0.0));
    solid.push(gable.rotate(0.0, 0.0, 180.0).translate(0.0, GABLE, 0.0));
    let (iw, id) = (pw - 2.0, pd - 2.0);
    let hollow = across(&[[-iw, ZT - 4.0], [iw, ZT - 4.0], [iw, ZT + 5.0], [0.0, ZT + 5.0 + iw * sn / cs], [-iw, ZT + 5.0]], id);
    diff(&union(&solid), &[hollow])
}

/// Sweets on the end of the roof, in the frame of a wall: icing that drips from the edge, a peppermint, hearts and gumdrops.
fn gable(cfg: &Cfg, ridge: f64, rng: &mut Rng) -> Manifold {
    let [xe, ze] = EAVES;
    let n = v(0.0, -1.0, 0.0);
    let r = cfg.pick(1.0, 1.15);
    let edge = |x: f64| ridge - (ridge - ze) * x.abs() / xe - 1.4;
    let xs: Vec<f64> = linspace(-17.4, 17.4, 15).collect();
    let mut out = vec![bead(cfg, &flat, &xs.iter().map(|&x| [x, edge(x)]).collect::<Vec<_>>(), 1.15 * r)];
    for (i, &x) in xs.iter().enumerate().skip(1).take(13) {
        let l = (if i % 2 == 0 { rng.uniform(3.4, 4.6) } else { rng.uniform(1.8, 2.6) }).min(edge(x) - ze - 0.6);
        if l > 0.8 {
            out.push(bead(cfg, &flat, &[[x, edge(x)], [x, edge(x) - l]], r));
            out.push(at(&sphere(1.2 * r, cfg.seg(14)), flat(x, edge(x) - l).0));
        }
    }
    out.push(peppermint(cfg, flat(0.0, ZT + 9.6).0, n, 4.0));
    for q in [-1.0, 1.0] {
        out.push(heart(cfg, flat(7.4 * q, ZT + 6.6).0, n, 2.1));
        out.push(gumdrop(cfg, flat(11.6 * q, ZT + 4.4).0, n, 1.2));
        out.push(gumdrop(cfg, flat(3.7 * q, ZT + 3.8).0, n, 1.2));
    }
    union(&out)
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
