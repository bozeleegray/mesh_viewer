//! Haunted Gothic Town (#141), batch 3: Graveyard Segments (#149), 2x2. Corner of a walled burial ground, 4 mm above the
//! street: a low wall with an iron railing along the back and the left, a gate 26 mm wide with both leaves open, nine
//! grave markers of different forms, an open grave with its coffin, the spoil heap with a spade in it, a bare tree.
//!
//! The front and the right side are plain cut earth at one height, so that the tiles sit flush: four of them, each turned
//! by a quarter, make a walled yard of 4x4 squares.
//!
//! Units mm, Z up, front = -Y. One print.
use crate::geom::{linspace, v};
use crate::kits::gothic::{Coffin, bare_tree, coffin, dead_ivy, fence, gate, grave, leaf};
use crate::kits::gothic_props::{Marker, marker, raven, spade};
use crate::kits::mountain::face_xf;
use crate::kits::ruin::tuft;
use crate::kits::ruin_props::{pebbles, plan};
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, cone, cyl, diff, hull, prism, rope, sphere, union};
use crate::kits::village_masonry::ashlar_texture;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Level of the burial ground.
const ZY: f64 = 6.0;
/// Top of the wall under its coping, foot of the railing.
const ZW: f64 = 11.4;
const ZR: f64 = 12.8;
/// Gate [x0, x1], the piers beside it, the back of the ground behind the wall's face.
const GATE: [f64; 2] = [-20.4, 5.6];
const PIER: f64 = 10.4;
const YP: f64 = 20.4;
/// Open grave [x0, x1, y0, y1] and its floor.
const PIT: [f64; 4] = [10.6, 19.0, -14.0, 5.0];
const ZP: f64 = 1.7;
/// Spoil heap: x, y, half width, half depth, height.
const HEAP: [f64; 5] = [14.6, -19.4, 7.6, 4.8, 4.8];
/// Mounds of the graves: middle x, y0, y1, half width, height.
const MOUNDS: [[f64; 5]; 4] =
    [[-17.0, -7.4, 3.6, 3.7, 1.3], [-7.0, -6.4, 3.6, 3.7, 1.0], [3.2, -7.0, 3.6, 3.7, 1.4], [-17.0, -24.0, -12.2, 3.6, 1.1]];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(149);
    let rng = &mut rng;
    let noise = Noise2::new(4.6, 149);
    let ground = |x: f64, y: f64| {
        // level at the open sides, where the next tile begins
        let rim = ((G - x).min(y + G) / 2.4).clamp(0.0, 1.0);
        let [hx, hy, rx, ry, h] = HEAP;
        let heap = h * (1.0 - ((x - hx) / rx).powi(2) - ((y - hy) / ry).powi(2)).max(0.0);
        let mounds: f64 = MOUNDS
            .iter()
            .map(|&[mx, y0, y1, w, h]| {
                let (a, b) = ((x - mx) / w, (2.0 * y - y0 - y1) / (y1 - y0));
                h * (1.0 - a.powi(4) - b.powi(4)).max(0.0).sqrt()
            })
            .sum();
        ZY + rim * (0.3 * noise.at(x, y) + mounds + heap * (1.0 + 0.25 * noise.at(2.3 * x, 2.3 * y)))
    };
    let n = if cfg.draft { 40 } else { cfg.choose(100, 76) };
    let xs: Vec<f64> = linspace(-G + 1.6, G, n).collect();
    let ys: Vec<f64> = linspace(-G, G - 1.6, n).collect();
    let earth = crate::kits::village::relief_slab(&xs, &ys, 0.0, ground);
    // steps up from the street, 1.3 mm each
    let steps = [bx(GATE[0], GATE[1], 22.4, G + 1.0, 3.4, 9.0), bx(GATE[0], GATE[1], 19.6, 22.5, 4.7, 9.0)];
    let pit = bx(PIT[0], PIT[1], PIT[2], PIT[3], ZP, 20.0);
    let mut parts = vec![
        diff(&earth, &[steps.to_vec(), vec![pit]].concat()),
        bx(GATE[0] - 0.1, GATE[1] + 0.1, G - 2.0, G, 0.0, 3.4),
        walls(cfg, rng),
        path(cfg, rng, &ground),
        graves(cfg, rng, &ground),
        open_grave(cfg, rng, &ground),
        bare_tree(cfg, v(20.2, 16.6, ZY - 0.4), 32.0, [6.0, 25.2, 2.0, 25.2, 46.0], rng),
    ];
    for [x, y] in [[-21.0, 7.2], [-21.2, -9.4], [23.0, 20.6], [12.6, 21.2], [8.0, -17.0], [-11.8, -8.6], [22.4, -4.0], [8.6, 6.2]] {
        parts.push(tuft(cfg, x, y, ground(x, y) - 0.1, rng, 2.6, None));
    }
    // dead leaves, most of them blown against the wall
    for k in 0..20 {
        let (x, y) = if k % 2 == 0 {
            (rng.uniform(-21.0, 22.5), rng.uniform(-22.5, 19.0))
        } else if k % 4 == 1 {
            (rng.uniform(12.0, 22.0), rng.uniform(16.0, 21.0))
        } else {
            (rng.uniform(-21.4, -18.6), rng.uniform(-22.5, 8.0))
        };
        let a = rng.uniform(0.0, 360.0);
        if !(x > PIT[0] - 1.6 && x < PIT[1] + 1.6 && y > PIT[2] - 1.6 && y < PIT[3] + 1.6) {
            parts.push(leaf(cfg, a).translate(x, y, ground(x, y) + 0.05));
        }
    }
    filled(vec![("yard", &union(&parts) ^ &bx(-G, G, -G, G, 0.0, 90.0))])
}

/// Wall of length l with its outer face to -Y: u along x, depth 0 to 3.4, without quoins, so that it ends flush.
fn low_wall(cfg: &Cfg, l: f64, rng: &mut Rng) -> Manifold {
    let size = cfg.choose([4.5, 8.0], [7.0, 10.0]);
    let face = |z0: f64, rng: &mut Rng| ashlar_texture(cfg, l, z0, ZW, rng, 0, false, true, None, size);
    let (outer, inner) = (face(0.5, rng), face(ZY - 0.8, rng));
    let (h, m) = (l / 2.0, 1.75);
    let coping = [[0.4, ZW - 0.2], [0.05, ZW + 0.3], [0.05, ZW + 0.9], [m, ZR], [2.0 * m - 0.05, ZW + 0.9], [2.0 * m - 0.05, ZW + 0.3], [2.0 * m - 0.4, ZW - 0.2]];
    union(&[
        bx(-h, h, 0.5, 3.0, 0.0, ZW),
        outer.translate(0.0, 0.5, 0.0),
        inner.rotate(0.0, 0.0, 180.0).translate(0.0, 3.0, 0.0),
        prism(&coping, -h, h),
    ])
}

/// Stone pier with coursed faces and a pyramid on its cap.
fn pier(cfg: &Cfg, r: [f64; 4], z1: f64) -> Manifold {
    let [x0, x1, y0, y1] = r;
    let g = cfg.pick(0.32, 0.5);
    let ring = |z: f64| {
        let d = 0.3;
        &bx(x0 - 1.0, x1 + 1.0, y0 - 1.0, y1 + 1.0, z, z + g) - &bx(x0 + d, x1 - d, y0 + d, y1 - d, z - 1.0, z + 1.0)
    };
    let joints: Vec<Manifold> = (0..).map(|k| 3.2 + 3.3 * k as f64).take_while(|z| *z < z1 - 1.6).map(ring).collect();
    // the cap keeps inside the tile
    let rect = |e: f64, z: f64| bx((x0 - e).max(-G), (x1 + e).min(G), (y0 - e).max(-G), (y1 + e).min(G), z, z + 0.05);
    let (xm, ym) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    union(&[
        diff(&bx(x0, x1, y0, y1, 0.0, z1), &joints),
        hull(&[rect(0.0, z1 - 0.7), rect(0.6, z1), rect(0.6, z1 + 0.8)]),
        hull(&[rect(0.2, z1 + 0.7), cyl(xm, ym, z1 + 3.0, 0.9, 0.1, 16)]),
    ])
}

fn walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let on = |m: Manifold, face: &str, a: f64, b: f64| match face {
        "left" => face_xf(&m, face, -G, G, a, b),
        _ => face_xf(&m, face, a, b, -G, G),
    };
    let (yl, xr) = (YP + 0.1, PIER - 0.1);
    let (ll, lb) = (yl + G, G - xr);
    let mut out = vec![
        on(low_wall(cfg, ll, rng), "left", -G, yl),
        on(low_wall(cfg, lb, rng), "back", xr, G),
        pier(cfg, [-G, GATE[0], YP, G], 24.0),
        pier(cfg, [GATE[1], PIER, YP + 0.2, G], 24.0),
    ];
    // railing in three lengths that share their posts (1.7 mm); it ends inside the tile
    let third = (ll - 0.4 + 2.0 * 1.7) / 3.0;
    for k in 0..3 {
        let a = -ll / 2.0 + 0.2 + (third - 1.7) * k as f64;
        out.push(on(fence(cfg, a, a + third, ZR - 0.4, 8.0).translate(0.0, 1.75, 0.0), "left", -G, yl));
    }
    out.push(on(fence(cfg, -lb / 2.0 + 0.2, lb / 2.0 - 0.2, ZR - 0.4, 8.0).translate(0.0, 1.75, 0.0), "back", xr, G));
    // both leaves of the gate stand open behind the piers
    let (y, w) = (22.6, 13.0);
    out.push(gate(cfg, w, ZY, 13.0).rotate(0.0, 0.0, -90.0).translate(-20.9, y, 0.0));
    out.push(gate(cfg, w, ZY, 13.0).rotate(0.0, 0.0, -80.0).translate(6.3, y, 0.0));
    // ivy on the street side, urn and raven on the piers
    let ivy = |p: &[[f64; 2]], rng: &mut Rng| dead_ivy(cfg, p, rng).translate(0.0, 0.85, 0.0);
    out.push(on(ivy(&[[-14.0, 0.8], [-12.6, 4.0], [-14.2, 7.6], [-13.0, 11.0]], rng), "left", -G, yl));
    out.push(on(ivy(&[[6.0, 0.8], [8.0, 4.4], [6.8, 8.0], [8.4, 11.4]], rng), "left", -G, yl));
    out.push(on(ivy(&[[0.4, 0.8], [-1.2, 4.6], [0.6, 8.0], [-0.6, 11.0]], rng), "back", xr, G));
    let (xu, yu) = ((GATE[0] - G) / 2.0, (YP + G) / 2.0);
    out.push(union(&[
        cone(xu, yu, 26.6, 1.3, 0.8, 0.9, 20),
        cone(xu, yu, 27.4, 0.8, 1.9, 2.2, 24),
        cone(xu, yu, 29.5, 1.9, 1.5, 0.9, 24),
        hull(&[cyl(xu, yu, 30.2, 2.0, 0.6, 24), cyl(xu, yu, 31.6, 0.7, 0.2, 16)]),
        sphere(0.9, 14).translate(xu, yu, 32.2),
    ]));
    out.push(raven(cfg).rotate(0.0, 0.0, 24.0).translate((GATE[1] + PIER) / 2.0, YP + 2.6, 26.6));
    union(&out)
}

/// Worn slabs inside the gate.
fn path(cfg: &Cfg, rng: &mut Rng, ground: &dyn Fn(f64, f64) -> f64) -> Manifold {
    let spots = [[-11.6, 17.0], [-6.4, 17.4], [-1.0, 16.8], [-9.2, 13.0], [-3.4, 12.8], [-12.6, 9.6], [-6.4, 9.0], [0.4, 11.0]];
    let slabs = spots.map(|[x, y]| {
        let turn = rng.uniform(0.0, 60.0);
        let rim: Vec<[f64; 2]> = (0..6)
            .map(|k| {
                let (a, r) = ((turn + 60.0 * k as f64 + rng.uniform(-9.0, 9.0)).to_radians(), rng.uniform(1.7, 2.2));
                [x + 1.2 * r * a.cos(), y + r * a.sin()]
            })
            .collect();
        let z = ground(x, y);
        plan(&rim, z - 0.8, z + cfg.pick(0.4, 0.5))
    });
    union(&slabs)
}

/// The closed graves: eight markers, no two alike.
fn graves(cfg: &Cfg, rng: &mut Rng, ground: &dyn Fn(f64, f64) -> f64) -> Manifold {
    // sunk 0.4 mm, so that a leaning stone keeps its foot in the earth
    let mut set = |m: Manifold, x: f64, y: f64, lean: [f64; 2]| {
        m.rotate(lean[0], lean[1], rng.uniform(-5.0, 5.0)).translate(x, y, ground(x, y) - 0.4)
    };
    let mut parts = vec![
        set(grave(cfg, 0, 12.4), -17.0, 5.0, [3.0, -2.0]),
        set(grave(cfg, 2, 14.0), -7.0, 5.0, [2.0, 7.0]),
        set(marker(cfg, Marker::Skull, 12.6), 3.2, 5.0, [-2.0, 0.0]),
        set(grave(cfg, 1, 11.0), -17.0, -11.0, [-9.0, 3.0]),
        set(marker(cfg, Marker::Chest, 0.0), -6.0, -15.6, [0.0, 0.0]),
        set(marker(cfg, Marker::Column, 13.0), 4.0, -11.4, [0.0, -2.0]),
        set(marker(cfg, Marker::Obelisk, 22.0), 13.4, 13.2, [0.0, 1.5]),
        set(marker(cfg, Marker::Steps, 11.4), 21.6, 8.8, [0.0, 0.0]),
    ];
    // the end of the column lies where it fell
    let z = ground(3.6, -17.4);
    parts.push(cyl(0.0, 0.0, -2.4, 1.45, 4.8, 24).rotate(0.0, 90.0, 24.0).translate(3.6, -17.4, z + 0.7));
    // candles on the tomb
    let top = ground(-6.0, -15.6) + 6.6;
    for (x, y, h) in [(-8.8, -9.2, 2.6), (-7.4, -8.6, 1.7), (-3.2, -9.0, 2.2)] {
        parts.push(cyl(x, y, top - 0.2, 1.0, 0.7, 16));
        parts.push(cone(x, y, top, 0.65, 0.55, h + 0.2, 14));
    }
    parts.push(hand(cfg).rotate(0.0, 0.0, 14.0).translate(4.0, -3.4, ground(4.0, -3.4)));
    union(&parts)
}

/// Bony hand that has come up through a grave.
fn hand(cfg: &Cfg) -> Manifold {
    let r = cfg.pick(0.42, 0.6);
    let palm = v(0.0, 0.0, 2.0);
    let mut parts = vec![rope(&[v(-0.3, 0.5, -1.2), palm], r * 1.3), hull(&[-0.7, 0.7].map(|x| sphere(r * 1.3, 10).translate(x, 0.0, 2.3)))];
    for (x, h) in [(-1.3, 4.3), (-0.45, 5.0), (0.45, 5.1), (1.3, 4.5)] {
        parts.push(rope(&[v(x * 0.6, 0.0, 2.3), v(x, 0.2, h * 0.78), v(x * 1.1, -0.9, h)], r));
    }
    parts.push(rope(&[v(0.6, 0.0, 2.2), v(1.8, -0.5, 2.7), v(2.1, -1.3, 3.5)], r));
    union(&parts)
}

/// Coffin on its ropes in the open grave, the boards that hold back the earth, the heap with the spade.
fn open_grave(cfg: &Cfg, rng: &mut Rng, ground: &dyn Fn(f64, f64) -> f64) -> Manifold {
    let [x0, x1, y0, _] = PIT;
    let xm = (x0 + x1) / 2.0;
    let mut parts = vec![coffin(cfg, 17.0, 6.6, 2.4, Coffin::Done).translate(xm, y0 + 1.0, ZP - 0.2)];
    let r = cfg.pick(0.5, 0.65);
    let lid = ZP + 3.7;
    for (y, s) in [(-9.0, -1.0), (-0.6, 1.0)] {
        let edge = if s < 0.0 { x0 } else { x1 };
        // over the boards, which are 7 mm up, to the ground
        let on = |d: f64, y: f64| v(edge + s * d, y, ground(edge + s * d, y) + 0.2);
        let up = |d: f64, y: f64| v(edge + s * d, y, ZY + 1.2);
        parts.push(rope(&[v(xm - s * 1.0, y, lid - 0.2), v(xm + s * 2.4, y, lid), up(-0.6, y), up(1.8, y + 0.4), on(2.6, y + 0.4), on(3.6, y - 1.0), on(2.6, y - 2.4)], r));
    }
    // walked-down boards on both long sides
    for (x, a) in [(x0 - 0.6, 1.5), (x1 + 0.6, -2.0)] {
        let board = bx(-1.2, 1.2, -7.4, 7.4, -0.8, 0.8);
        parts.push(board.rotate(0.0, 0.0, a).translate(x, -5.0, ZY + 0.2));
    }
    parts.push(marker(cfg, Marker::Boards, 11.0).rotate(0.0, 0.0, 4.0).translate(xm, 7.4, ground(xm, 7.4) - 0.2));
    let [hx, hy, _, _, _] = HEAP;
    parts.push(spade(cfg, 12.0).rotate(6.0, 15.0, 0.0).translate(hx + 1.0, hy, ground(hx + 1.0, hy) + 0.8));
    // clods that have rolled off the heap
    let clods = [[6.4, -20.8], [8.2, -22.6], [22.6, -17.2], [21.0, -15.0], [20.2, -23.0], [10.0, -15.4]];
    parts.extend(pebbles(cfg, &clods, rng, [1.0, 1.7], ZY));
    union(&parts)
}
