//! Crystal Works (#1510), 3x2. Pieces: works, roof. Modeled with the ridge along Y and the open front towards -X, then turned.
use crate::geom::{M3, v};
use crate::kits::eth::{Drift, bank, curl, drift, mark, mist_plate, star, upright, wisp};
use crate::kits::eth_house::{
    ashlar, buttress, constellation, crystal_row, fade, lamp_post, lantern, length, ring, rose, seat, seat_cut, star_disc, star_finial,
    steps, string_course, tracery, walls, window,
};
use crate::kits::infernal::{inner, outer};
use crate::kits::underdark::{Area, PH, ball, crystal, crystals, filled, frustum, inset, lathe, stool};
use crate::kits::village::{T, bx, cone, cyl, cyl_y, diff, hull, hull_points, place, rod, section, union};
use crate::kits::village_walls::{floor_flags, pointed_shape};
use crate::mesh::largest;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half sizes of the 2x3 plate, less a hair.
const LX: f64 = 25.3;
const LY: f64 = 38.0;
/// Overhang of the eaves.
const OVER: f64 = 1.5;
/// Panes of a slope: rows from eave to ridge, columns along the ridge.
const ROWS: usize = 3;
const COLS: usize = 8;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1510;
    let mut rng = Rng::new(seed);
    let (fz, zw) = (4.4, 43.0);
    let r = [-12.4, 22.6, -33.6, 33.6];
    let inn = inset(r, T);
    let [ix0, ix1, iy0, iy1] = inn;
    let xc = (r[0] + r[1]) / 2.0;
    let mut ops = Vec::new();
    for [x, y, q, h] in [
        [-20.6, -33.0, 4.4, 4.6],
        [-20.8, 33.4, 4.2, 4.2],
        [3.0, -36.4, 3.0, 3.2],
        [22.4, -35.6, 3.4, 3.8],
        [6.0, 36.4, 3.0, 3.2],
        [20.6, 34.0, 4.8, 5.2],
    ] {
        ops.extend(bank(x, y, q, h, &mut rng, 6));
    }
    let plate = mist_plate(
        cfg,
        2,
        3,
        seed,
        &[Area::Rect([-26.0, -11.0, -25.0, 25.0])],
        &[[-15.4, -30.0, 3.0, 1.0], [-15.2, 30.2, 3.0, -1.0], [14.0, 36.2, 2.8, 1.0]],
        ops,
        0.32,
    )?;
    let flags = floor_flags(r[1] - r[0], r[3] - r[2], fz, &mut rng, T, 5.6).translate(xc, 0.0, 0.0);
    let plinth = &union(&[
        frustum(&inset(r, -1.4), PH - 0.4, &inset(r, -0.9), PH + 1.3),
        frustum(&inset(r, -0.7), PH + 1.2, &inset(r, -0.3), fz),
    ]) - &flags;
    // walls: four open arches along the front, tall windows behind the beds
    let bays = [-23.4, -7.8, 7.8, 23.4];
    let win = |u: f64, w: f64, h: f64| window(cfg, u, fz + 13.0, w, h, T, true, true, true);
    let faces = vec![
        ("left", bays.map(|u| arch(cfg, u, fz, 12.4, 32.0)).to_vec()),
        ("right", [-22.4, -7.6, 7.2].map(|u| win(u, 7.0, 19.0)).to_vec()),
        ("front", vec![win(-7.8, 6.6, 18.0), win(7.8, 6.6, 18.0)]),
        ("back", vec![win(8.0, 6.6, 18.0)]),
    ];
    let (shell, mut dress, cuts) = walls(cfg, r, fz, zw, &faces, &mut rng, &[]);
    dress.extend(
        [("right", -30.4), ("right", -15.0), ("right", -0.2), ("right", 14.6), ("front", -14.6), ("front", 0.0), ("front", 14.6), ("back", 14.6), ("back", 0.6)]
            .into_iter()
            .map(|(f, u)| outer(&buttress(cfg, 33.0, 3.0, 2.2, true).translate(u, 0.0, fz), f, r)),
    );
    dress.push(&string_course(r, fz + 1.3, 0.7, 1.2) - &bx(-99.0, r[0] + 1.0, -99.0, 99.0, 0.0, fz + 9.0));
    // stars between the arches, marks over the windows
    dress.extend([-15.6, 0.0, 15.6].map(|u| outer(&upright(&star(cfg, 2.0, 8, 0.4), -1.1, 0.3).translate(u, 0.0, fz + 29.0), "left", r)));
    dress.extend(
        [(0, "right", -22.4), (1, "right", -7.6), (2, "right", 7.2), (1, "front", -7.8), (2, "front", 7.8), (0, "back", 8.0)]
            .into_iter()
            .map(|(k, f, u)| outer(&mark(cfg, k, 1.9, -0.8, 0.3).translate(u, 0.0, zw - 2.6), f, r)),
    );
    let sky = [[-0.9, -0.5], [-0.3, 0.2], [0.25, -0.3], [0.9, 0.4], [0.1, 0.9]];
    let run = constellation(cfg, &sky, &[[0, 1], [1, 2], [2, 3], [1, 4]], 4.4, -0.8, 0.3, 1.2);
    dress.extend([("right", 21.6), ("back", -7.0)].map(|(f, u)| outer(&run.translate(u, 0.0, fz + 14.0), f, r)));
    dress.extend([-7.8, 7.8].map(|u| {
        // lanterns hang from the crowns of the two middle arches
        outer(&lantern(cfg, u, 0.0, fz + 35.4, 3.6, 0.0, 1.0), "left", r)
    }));
    let m = diff(&union(&[vec![shell], dress].concat()), &cuts);
    let m = union(&[vec![m], tracery(&faces, r)].concat());
    let m = union(&[diff(&m, &[seat_cut(inn, zw)]), plinth]);
    // inside: three growing beds along the rear wall, seedlings to full growth; wheel, bench and stores
    let xb = ix1 - 4.4;
    let fit = vec![
        bed(cfg, 0, &mut rng).translate(xb, -23.4, fz),
        bed(cfg, 1, &mut rng).translate(xb, -9.0, fz),
        bed(cfg, 2, &mut rng).translate(xb, 5.4, fz),
        wheel(cfg).translate(-0.6, -21.0, fz),
        inner(&bench(cfg, 15.0).translate(-20.2, 0.0, fz), "right", inn),
        inner(&rack(cfg).translate(4.6, 0.0, fz + 13.0), "back", inn),
        crate_of(cfg, &mut rng).translate(ix0 + 7.4, iy1 - 4.4, fz),
        stool(cfg, 9.6, 19.0, fz, 5.4, 1.9),
        star_disc(cfg, 1.4, 1.6, fz, 4.4, 0.35, true, 0.0),
    ];
    let room = bx(ix0 - 0.2, ix1 + 0.4, iy0 - 0.4, iy1 + 0.4, fz - 0.4, zw - 3.6);
    let m = union(&[m, &union(&fit) ^ &room]);
    let m = fade(
        &m,
        [r[1], r[3]],
        [PH - 0.5, zw],
        &|z: f64| 4.6 + 0.2 * (z - fz).max(0.0),
        &mut rng,
        [4.6, 4.6, 3.8],
        0.0,
        2.0,
        [-1.0, -1.0],
        T + 0.7,
    );
    let yard = vec![
        outer(&steps(cfg, -31.6, 31.6, -4.4, 0.4, PH, fz, 2), "left", r),
        lamp_post(cfg, -21.4, 0.0, 24.0, &[0.0, 180.0]),
        crystals(cfg, -20.8, -31.6, PH + 1.6, 6, 14.0, &mut rng, 1.5, 3.4, 13.0),
        crystals(cfg, -21.0, 31.8, PH + 1.6, 5, 10.5, &mut rng, 1.3, 3.0, 14.0),
        star_disc(cfg, -21.4, -14.0, PH, 3.4, 0.35, true, 0.0),
        star_disc(cfg, -21.4, 14.0, PH, 3.4, 0.35, true, 0.0),
        curl(cfg, v(-15.0, -35.6, PH + 0.4), 6.6, 0.0, 0.95),
        curl(cfg, v(-14.6, 35.8, PH + 0.4), 6.0, 180.0, 0.9),
        curl(cfg, v(6.4, 36.6, PH + 0.8), 6.4, 0.0, 0.9),
        drift(
            cfg,
            &[v(21.6, 23.4, 16.0), v(23.2, 27.6, 22.0), v(22.2, 32.4, 29.0), v(17.6, 34.6, 35.6)],
            &mut rng,
            Drift { n: 4, size: [4.6, 2.6], r: 0.95, end: 5.0, ang: 180.0 },
        ),
        drift(
            cfg,
            &[v(11.0, 32.6, 16.0), v(15.0, 34.8, 21.0), v(19.6, 34.4, 26.4), v(21.8, 30.0, 32.0)],
            &mut rng,
            Drift { n: 3, size: [4.2, 2.6], r: 0.9, end: 0.0, ang: 0.0 },
        ),
        drift(
            cfg,
            &[v(16.8, 28.6, 3.4), v(20.4, 32.0, 8.0), v(22.6, 34.0, 14.0), v(20.0, 31.0, 21.0)],
            &mut rng,
            Drift { n: 3, size: [4.2, 2.8], r: 1.0, end: 0.0, ang: 0.0 },
        ),
    ];
    let lim = bx(-LX, LX, -LY, LY, 0.0, 200.0);
    let base = union(&[vec![plate, m], yard].concat());
    let h = 21.0;
    let zr = zw + OVER + h;
    let top = union(&[
        roof(cfg, r, zw, h, &mut rng),
        crystal_row(cfg, [xc, r[2] + 4.0], [xc, 22.0], zr + 0.4, &mut rng, 13, [3.0, 8.6], [0.9, 1.4], 0.4),
        star_finial(cfg, xc, r[2] - 0.1, zr + 0.5, 2.8, 2.4),
        star_finial(cfg, xc, r[3] + 0.1, zr + 0.5, 2.4, 2.0),
        drift(
            cfg,
            &[v(xc + 12.6, 17.0, zw + 8.0), v(xc + 13.4, 22.0, zw + 11.4), v(xc + 11.4, 27.4, zw + 17.0), v(xc + 7.0, 30.6, zw + 23.6)],
            &mut rng,
            Drift { n: 4, size: [4.4, 2.6], r: 1.0, end: 5.0, ang: 180.0 },
        ),
    ]);
    // the front to -Y
    let place = |m: &Manifold| (m ^ &lim).rotate(0.0, 0.0, 90.0);
    filled(vec![("works", place(&base)), ("roof", place(&top))])
}

/// Open pointed arch: a moulding outside and inside and slim shafts in the jambs. Returns (solid, cutter).
fn arch(cfg: &Cfg, u: f64, z: f64, w: f64, h: f64) -> (Manifold, Manifold) {
    let mut m = vec![
        ring(cfg, u, z, w, h, -0.9, 0.4, -0.02, 0.8),
        ring(cfg, u, z, w, h, -0.45, 0.4, 0.7, 1.5),
        ring(cfg, u, z, w, h, T - 0.4, T + 0.6, -0.02, 1.2),
    ];
    let zs = z + h - w * 3.0_f64.sqrt() / 2.0;
    for s in [-1.0, 1.0] {
        let x = u + s * (w / 2.0 + 0.9);
        m.extend([
            cyl(x, -0.6, z - 0.3, 0.7, zs - z, 16),
            lathe(cfg, &[[0.0, -0.3], [1.3, -0.3], [1.3, 1.4], [0.7, 2.2], [0.0, 2.2]], x, -0.6, z, 16),
            lathe(cfg, &[[0.0, -1.0], [0.7, -1.0], [1.2, 0.0], [1.2, 0.8], [0.0, 0.8]], x, -0.6, zs, 16),
        ]);
    }
    (union(&m), pointed_shape(cfg, u, z, w, h, -5.0, T + 4.0, 0.0, None))
}

/// Growing bed about the origin, 12 x 7.6 mm, against a wall at +X. size: 0 seedlings in rows, 1 half grown, 2 three giants
/// tied to a frame of mist.
fn bed(cfg: &Cfg, size: usize, rng: &mut Rng) -> Manifold {
    let (a, b, h) = (4.6, 6.2, 4.4);
    let rim = [-a - 0.5, a, -b - 0.5, b + 0.5];
    let mut cut = vec![bx(-a + 1.6, a - 0.6, -b + 1.5, b - 1.5, 2.6, 9.0)];
    let mut m = Vec::new();
    for k in 0..4 {
        let y = -b + 2.0 * b * (k as f64 + 0.5) / 4.0;
        let front = |m: Manifold| m.rotate(0.0, 0.0, -90.0).translate(-a, y, 0.0);
        cut.push(front(pointed_shape(cfg, 0.0, 0.8, 1.9, 2.4, -1.0, 0.5, 0.0, None)));
    }
    let body = union(&[
        bx(-a, a, -b, b, -0.3, h - 1.0),
        frustum(&inset(rim, 0.6), h - 1.7, &rim, h - 1.0),
        bx(rim[0], rim[1], rim[2], rim[3], h - 1.01, h),
    ]);
    m.push(diff(&body, &cut));
    // gravel
    for _ in 0..cfg.choose(26, 14) {
        let (x, y) = (rng.uniform(-a + 1.9, a - 0.9), rng.uniform(-b + 1.8, b - 1.8));
        m.push(ball(cfg, x, y, 2.6, rng.uniform(0.7, 1.0), [1.1, 0.9, 0.7], 10));
    }
    let mut grow = |x: f64, y: f64, r: f64, h: f64, tilt: f64, rng: &mut Rng| {
        m.push(crystal(cfg, x, y, 2.6, r, h, tilt, rng.uniform(0.0, 360.0), rng.uniform(0.0, 60.0)));
    };
    match size {
        0 => {
            for i in 0..3 {
                for j in 0..5 {
                    let h = rng.uniform(2.6, 4.6);
                    grow(-1.7 + 2.0 * i as f64, -3.6 + 1.8 * j as f64, 0.6, h, 5.0, rng);
                }
            }
        }
        1 => {
            for (k, [x, y]) in [[-1.2, -3.4], [1.9, -2.6], [-0.6, 0.0], [2.2, 1.0], [-1.3, 3.2], [1.6, 3.6]].into_iter().enumerate() {
                let h = 7.4 + 1.6 * ((k * 3) % 4) as f64;
                grow(x, y, 1.05, h, 4.0, rng);
                grow(x + 0.9, y + 0.7, 0.6, 3.6, 12.0, rng);
            }
        }
        _ => {
            for [y, r, h] in [[-3.3, 1.6, 17.0], [0.2, 2.0, 23.0], [3.5, 1.5, 14.0]] {
                grow(0.8, y, r, h, 1.5, rng);
                grow(-1.6, y + 0.6, 0.8, 5.0, 14.0, rng);
            }
            // a ribbon of mist feeds and holds them
            m.push(wisp(
                cfg,
                &[v(-2.2, -4.4, 3.0), v(-1.6, -3.4, 7.0), v(-0.9, 0.2, 9.6), v(-0.4, 3.4, 11.0), v(2.2, 4.4, 12.6), v(3.4, 1.4, 14.4), v(2.4, -1.4, 16.4)],
                0.95,
                0.6,
                14,
            ));
        }
    }
    union(&m)
}

/// Cutting wheel in a stone frame, its axle along Y: crank, tray of water, a crystal on the rest against the rim.
fn wheel(cfg: &Cfg) -> Manifold {
    let (z, q) = (8.6, 5.2);
    let t = cfg.pick(0.7, 0.85);
    let s = cfg.seg(64);
    let r = cfg.pick(0.6, 0.75);
    let disc = hull(&[cyl_y(0.0, z, q, -t * 0.6, t * 0.6, s), cyl_y(0.0, z, q - 1.0, -t - 0.3, t + 0.3, s)]);
    let mut m = vec![disc, cyl_y(0.0, z, 1.0, -5.0, 3.6, 20), cyl_y(0.0, z, 2.0, -t - 0.8, t + 0.8, 32)];
    for k in 0..6 {
        let a = PI * k as f64 / 3.0;
        // stars and grooves would not print on the rim: six studs mark its turning
        for y in [-1.0, 1.0] {
            m.push(ball(cfg, 3.3 * a.cos(), y * (t + 0.2), z + 3.3 * a.sin(), 0.6, [1.0; 3], 12));
        }
    }
    // two pointed frames
    for y in [-2.9, 2.9] {
        let block = hull_points(
            &[y - 0.7, y + 0.7]
                .into_iter()
                .flat_map(|y| [v(-3.8, y, -0.3), v(3.8, y, -0.3), v(-1.7, y, z + 1.0), v(1.7, y, z + 1.0), v(0.0, y, z + 2.4)])
                .collect::<Vec<_>>(),
        );
        m.push(diff(&block, &[pointed_shape(cfg, 0.0, 1.2, 3.0, 5.2, y - 2.0, y + 2.0, 0.0, None)]));
    }
    // the tray under the wheel ties the frames together
    let tray = &bx(-5.2, 5.2, -3.4, 3.4, -0.3, 2.8) - &bx(-4.2, 4.2, -2.0, 2.0, 1.4, 9.0);
    m.push(tray);
    // crank
    m.extend([
        rod(v(0.0, -4.7, z), v(2.6, -4.7, z + 1.9), r + 0.1, 12),
        rod(v(2.6, -4.4, z + 1.9), v(2.6, -7.2, z + 1.9), r, 12),
        ball(cfg, 2.6, -7.0, z + 1.9, 0.95, [1.0, 1.3, 1.0], 14),
        ball(cfg, 0.0, -4.7, z, 1.2, [1.0, 0.7, 1.0], 16),
    ]);
    // rest with a crystal that is being cut, in reach of the open front
    m.push(hull_points(
        &[-1.5, 1.5]
            .into_iter()
            .flat_map(|y| [v(-7.6, y, -0.3), v(-5.0, y, -0.3), v(-7.6, y, z - 1.6), v(-5.4, y, z - 1.6)])
            .collect::<Vec<_>>(),
    ));
    m.push(crystal(cfg, 0.0, 0.0, 0.0, 1.3, 6.2, 0.0, 0.0, 30.0).rotate(0.0, 78.0, 0.0).translate(-9.4, 0.0, z - 0.6));
    union(&m)
}

/// Workbench for the rear wall, face-local, w wide, standing on z = 0: a raw crystal in the vise, gems in three states, tools.
fn bench(cfg: &Cfg, w: f64) -> Manifold {
    let (e, d, h) = (w / 2.0, 6.0, 9.0);
    let r = cfg.pick(0.5, 0.65);
    let holes = [-1.0, 0.0, 1.0].map(|u| pointed_shape(cfg, u * w * 0.31, 0.6, w * 0.24, h - 3.0, -d - 1.0, -1.4, 0.0, None));
    let gem = |x: f64, y: f64, q: f64, tall: f64| {
        union(&[
            cone(x, y, h - 0.1, q * 0.5, q, tall * 0.6 + 0.1, 8),
            cone(x, y, h + tall * 0.6 - 0.01, q, q * 0.55, tall * 0.4, 8),
        ])
    };
    let mut m = vec![
        diff(&bx(-e + 0.5, e - 0.5, -d + 0.6, 0.4, -0.3, h - 1.0), &holes),
        hull_points(
            &[-e, e]
                .into_iter()
                .flat_map(|x| {
                    [[-d + 0.6, h - 1.8], [-d - 0.1, h - 1.1], [-d - 0.1, h], [0.4, h], [0.4, h - 1.8]].into_iter().map(move |[y, z]| v(x, y, z))
                })
                .collect::<Vec<_>>(),
        ),
        // vise
        bx(-5.6, -4.4, -d - 0.4, -d + 2.0, h - 0.2, h + 2.0),
        bx(-2.9, -1.7, -d - 0.4, -d + 2.0, h - 0.2, h + 2.0),
        rod(v(-7.0, -d + 0.8, h + 0.9), v(-1.8, -d + 0.8, h + 0.9), r, 12),
        ball(cfg, -7.0, -d + 0.8, h + 0.9, 0.9, [0.8, 1.0, 1.0], 14),
        crystal(cfg, -3.65, -d + 0.9, h + 0.4, 1.0, 5.6, 3.0, 40.0, 0.0),
        // cut stones in a row, small to large
        gem(0.6, -3.4, 0.95, 1.5),
        gem(3.0, -3.2, 1.25, 1.9),
        gem(5.8, -2.8, 1.6, 2.5),
        // hammer and chisel
        rod(v(0.4, -5.2, h + 0.35), v(3.4, -5.6, h + 0.35), r, 10),
        bx(3.0, 4.2, -6.0, -4.9, h - 0.1, h + 1.1),
        rod(v(4.9, -5.0, h + 0.35), v(7.0, -4.4, h + 0.35), r, 10),
    ];
    // tools hang above on a rail
    let zr = 21.0;
    m.push(rod(v(-e + 1.0, -1.2, zr), v(e - 1.0, -1.2, zr), r + 0.1, 12));
    for x in [-e + 1.6, 0.0, e - 1.6] {
        m.push(hull(&[ball(cfg, x, -1.2, zr, 0.9, [1.0; 3], 12), bx(x - 0.9, x + 0.9, -0.1, 0.4, zr - 2.0, zr + 0.8)]));
    }
    for (k, x) in [-4.2, -2.0, 2.0, 4.2].into_iter().enumerate() {
        let l = 4.2 + 0.7 * ((k * 2) % 3) as f64;
        m.push(rod(v(x, -1.0, zr), v(x, -0.6, zr - l), r, 10));
        m.push(match k % 2 {
            0 => bx(x - 0.85, x + 0.85, -1.2, 0.3, zr - l - 1.4, zr - l),
            _ => hull(&[ball(cfg, x, -0.5, zr - l, 0.7, [1.0; 3], 12), ball(cfg, x, -0.5, zr - l - 1.8, r, [1.0; 3], 10)]),
        });
    }
    union(&m)
}

/// Shelf for an inner wall with three finished crystals on stands and a star over them, face-local, its top on z = 0.
fn rack(cfg: &Cfg) -> Manifold {
    let d = 3.8;
    let mut m = vec![hull_points(
        &[-6.4, 6.4]
            .into_iter()
            .flat_map(|x| [[0.3, 0.0], [-d, 0.0], [-d, -1.0], [0.3, -1.3 - d]].into_iter().map(move |[y, z]| v(x, y, z)))
            .collect::<Vec<_>>(),
    )];
    for (k, x) in [-4.2, 0.0, 4.2].into_iter().enumerate() {
        m.push(lathe(cfg, &[[0.0, -0.2], [1.6, -0.2], [1.6, 0.5], [0.9, 1.3], [1.2, 2.2], [0.0, 2.2]], x, -2.0, 0.0, 20));
        m.push(crystal(cfg, x, -2.0, 2.2, 1.2, [6.0, 8.4, 5.0][k], 0.0, 0.0, 15.0));
    }
    m.push(upright(&star(cfg, 2.2, 8, 0.4), -0.7, 0.3).translate(0.0, 0.0, 14.6));
    union(&m)
}

/// Open crate of slats, heaped with raw crystal.
fn crate_of(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (a, b, h) = (4.4, 3.2, 4.6);
    let g = cfg.pick(0.25, 0.35);
    let mut cut = Vec::new();
    for z in [1.4, 3.0] {
        cut.push(&bx(-9.0, 9.0, -9.0, 9.0, z - g, z + g) - &bx(-a + 0.4, a - 0.4, -b + 0.4, b - 0.4, 0.0, 9.0));
    }
    let mut m = vec![diff(&bx(-a, a, -b, b, -0.3, h), &cut)];
    for x in [-a, a] {
        for y in [-b, b] {
            m.push(bx(x - 0.6, x + 0.6, y - 0.6, y + 0.6, -0.3, h + 0.4));
        }
    }
    for k in 0..7 {
        let x = -2.9 + 0.95 * k as f64;
        let y = if k % 2 == 0 { -1.2 } else { 1.2 };
        m.push(crystal(cfg, x, y, h - 0.4, 0.9, rng.uniform(2.6, 5.0), rng.uniform(20.0, 42.0), rng.uniform(0.0, 360.0), 0.0));
    }
    union(&m)
}

/// Lift-off roof on the wall rectangle r and wall head z, ridge along Y at z + OVER + h: both slopes are glazed with faceted
/// crystal panes between raised bars; gables of ashlar with a rose window; the panes at one corner of the eaves are gone.
fn roof(cfg: &Cfg, r: [f64; 4], z: f64, h: f64, rng: &mut Rng) -> Manifold {
    let (xc, hw) = ((r[0] + r[1]) / 2.0, (r[1] - r[0]) / 2.0);
    let (w, inn, rake) = (hw + OVER, inset(r, T), cfg.pick(1.2, 1.5));
    let (y0, y1) = (r[2] - rake, r[3] + rake);
    let l = w.hypot(h);
    // thickness of a slope, across it and along x
    let t = cfg.pick(2.6, 3.0);
    let tx = t * l / h;
    let solid = |p: &[[f64; 2]], a: f64, b: f64| Manifold::extrude(&section(p), b - a).rotate(90.0, 0.0, 0.0).translate(xc, b, z);
    let full = solid(&[[-hw, 0.0], [hw, 0.0], [w, OVER], [0.0, OVER + h], [-w, OVER]], y0, y1);
    // hollow: up from the seat, then along the slopes
    let a0 = hw - T - 1.5;
    let at = |x: f64| OVER + h * (w - tx - x) / w;
    let half = if w - tx - OVER * w / h < a0 { vec![[a0, -5.0], [a0, 0.0], [w - tx, OVER]] } else { vec![[a0, -5.0], [a0, at(a0)]] };
    let mirror = |p: &[[f64; 2]]| p.iter().rev().map(|[a, b]| [-a, *b]).collect::<Vec<_>>();
    let mut p = half.clone();
    p.push([0.0, at(0.0)]);
    p.extend(mirror(&half));
    let hollow = solid(&p, inn[2] + 0.4, inn[3] - 0.4);
    // a frame of each slope: along the ridge, up the slope, outward
    let frames = [1.0, -1.0].map(|s| {
        let up = v(-s * w, 0.0, h) / l;
        let out = v(s * h, 0.0, w) / l;
        (M3([up.cross(out), up, out]), v(xc + s * w, (y0 + y1) / 2.0, z + OVER), s)
    });
    let (e, step, rise) = ((y1 - y0) / 2.0, (y1 - y0) / COLS as f64, (l - 1.6) / ROWS as f64);
    let bar = cfg.pick(0.6, 0.75);
    let (mut adds, mut cuts, mut gone) = (Vec::new(), Vec::new(), Vec::new());
    let slab = |a: [f64; 4], za: f64, b: [f64; 4], zb: f64| frustum(&a, za, &b, zb);
    for (m, o, s) in frames {
        let put = |g: &Manifold| place(g, m, o);
        // the ridge of the frame runs towards +y on one slope and towards -y on the other
        for i in 0..COLS {
            for j in 0..ROWS {
                let c = [-e + step * i as f64, -e + step * (i + 1) as f64, rise * j as f64, rise * (j + 1) as f64];
                let g = bar + 0.25;
                let (p, q) = (inset(c, g), inset(c, g + 1.5));
                // facets outside, a hollow behind the pane inside; the end panes lie over the gable walls and stay solid
                adds.push(put(&slab(p, -0.4, p, 0.12)));
                adds.push(put(&slab(p, 0.11, q, 1.2)));
                if i > 0 && i + 1 < COLS && j > 0 {
                    let (n0, n1) = (inset(c, 2.4), inset(c, 1.4));
                    cuts.push(put(&slab(n1, -t - 1.0, n1, -t)));
                    cuts.push(put(&slab(n1, -t - 0.01, n0, -t + 1.0)));
                }
            }
        }
        for i in 0..=COLS {
            let x = (-e + step * i as f64).clamp(-e + bar, e - bar);
            adds.push(put(&bx(x - bar, x + bar, 0.0, l - 0.6, -0.5, 1.0)));
        }
        for j in 0..=ROWS {
            let y = (rise * j as f64).max(bar);
            adds.push(put(&bx(-e, e, y - bar, y + bar, -0.5, 1.0)));
        }
        if s > 0.0 {
            // rows broken off along the bars, shorter from row to row
            for (j, n) in [(0, 2.0), (1, 1.0)] {
                let from = e - step * n + bar;
                let low = if j == 0 { -9.0 } else { rise * j as f64 + bar };
                gone.push(put(&bx(from, e + 9.0, low, rise * (j + 1) as f64 - bar, -t - 1.4, 9.0)));
            }
        }
    }
    // gables
    let rows = |f: &str, rng: &mut Rng| {
        let zr = z + OVER + h * 0.3;
        let q = 4.6;
        let (sol, c) = rose(cfg, 0.0, zr, q, T, 8);
        let blocks = ashlar(cfg, length("front", r), z, z + h * 0.95, rng, [3.5, 4.3], [5.0, 9.0], false, [0.12, 0.4]);
        let blocks = &diff(&blocks, &[c.clone(), sol.clone()]) + &upright(&star(cfg, 2.0, 8, 0.4), -0.9, 0.3).translate(0.0, 0.0, zr + q + 4.0);
        let under = solid(&[[-hw, 0.0], [hw, 0.0], [hw - 0.4, OVER], [0.0, OVER + h - 1.0], [-hw + 0.4, OVER]], -200.0, 200.0);
        ((&outer(&blocks, f, r) ^ &under), outer(&sol, f, r), outer(&(&c - &sol), f, r))
    };
    let (mut walls, mut holes) = (Vec::new(), Vec::new());
    for f in ["front", "back"] {
        let (blocks, tracery, hole) = rows(f, rng);
        walls.extend([blocks, tracery]);
        holes.push(hole);
    }
    let ridge = bx(xc - 1.2, xc + 1.2, y0, y1, z + OVER + h - 1.6, z + OVER + h + 0.9);
    let shell = diff(&union(&[full, seat(inn, z, 3.0)]), &[vec![hollow], cuts].concat());
    let m = union(&[vec![diff(&shell, &holes), ridge], adds, walls].concat());
    largest(diff(&m, &gone))
}
