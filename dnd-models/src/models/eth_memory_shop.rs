//! Memory Seller's Shop (#1508), 2x2. Pieces: shop, roof.
use crate::geom::v;
use crate::kits::eth::{Drift, bank, curl, drift, extrude, mark, mist_plate, shard, star, upright, wisp};
use crate::kits::eth_house::{
    Joints, LIM2, buttress, constellation, courses, crystal_row, door_leaf, doorway, fade, fade_gable, gable_hollow, gable_roof,
    lantern, seat_cut, star_disc, star_finial, steps, string_course, tracery, walls, window,
};
use crate::kits::infernal::{inner, outer};
use crate::kits::underdark::{Area, PH, ball, crystal, filled, frustum, inset, lathe, polar, stool};
use crate::kits::village::{T, bx, chain, cyl, cyl_y, diff, hull, hull_points, rod, section, union};
use crate::kits::village_walls::{floor_flags, pointed_shape};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Middle of the bay window on the front.
const BAY: f64 = 8.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1508;
    let mut rng = Rng::new(seed);
    let (fz, zw) = (5.0, 49.0);
    let r = [-14.6, 14.6, -9.4, 23.4];
    let inn = inset(r, T);
    let (xc, yc) = (0.0, (r[2] + r[3]) / 2.0);
    // door axis
    let dx = -5.8;
    let l = LIM2;
    let mut ops = Vec::new();
    for [x, y, q, h] in [
        [-20.4, -10.6, 4.4, 4.6],
        [-20.8, 6.0, 3.6, 3.8],
        [20.6, -7.0, 4.4, 4.4],
        [21.2, 8.0, 3.4, 3.6],
        [-19.8, 21.6, 4.6, 5.0],
        [19.4, 20.8, 5.0, 5.0],
        [21.0, -21.6, 3.8, 3.2],
    ] {
        ops.extend(bank(x, y, q, h, &mut rng, 6));
    }
    let plate = mist_plate(
        cfg,
        2,
        2,
        seed,
        &[Area::Rect([dx - 7.0, dx + 7.0, -26.0, -9.0]), Area::Disc([BAY, -17.4, 3.4])],
        &[[-19.2, -20.6, 4.4, 1.0], [15.6, -14.2, 3.6, -1.0], [-21.4, 14.0, 3.0, 1.0]],
        ops,
        0.3,
    )?;
    let plinth = &union(&[
        frustum(&inset(r, -1.6), PH - 0.4, &inset(r, -1.1), PH + 1.5),
        frustum(&inset(r, -0.8), PH + 1.4, &inset(r, -0.4), fz),
    ]) - &floor_flags(r[1] - r[0], r[3] - r[2], fz, &mut rng, T, 5.0).translate(xc, yc, 0.0);
    // walls: the windows of the side walls stand over the shelves
    let high = |u: f64| window(cfg, u, fz + 27.4, 6.0, 13.0, T, true, true, true);
    let faces = vec![
        ("front", vec![doorway(cfg, dx, fz, 10.0, 30.4, T, false)]),
        ("left", [-7.6, 7.6].map(high).to_vec()),
        ("right", vec![high(-8.4)]),
        ("back", vec![high(5.4)]),
    ];
    let (shell, mut dress, cuts) = walls(cfg, r, fz, zw, &faces, &mut rng, &[]);
    dress.push(&string_course(r, fz + 1.3, 0.8, 1.3) - &bx(dx - 8.4, dx + 8.4, -99.0, r[2] + 1.0, 0.0, fz + 9.0));
    dress.push(&string_course(r, fz + 22.0, 0.7, 1.2) - &bx(-99.0, 99.0, -99.0, r[2] + 1.0, 0.0, 99.0));
    dress.extend(
        [("left", -14.6), ("left", 0.0), ("left", 14.6), ("right", -14.6), ("right", -1.4), ("back", 12.6), ("back", -1.6)]
            .into_iter()
            .map(|(f, u)| outer(&buttress(cfg, 20.6, 3.0, 2.3, true).translate(u, 0.0, fz), f, r)),
    );
    // memories drawn as skies on the blind lower walls
    let sky = [[-0.9, -0.8], [-0.35, -0.2], [0.3, -0.55], [0.85, 0.15], [0.1, 0.5], [-0.65, 0.75]];
    let links = [[0, 1], [1, 2], [2, 3], [3, 4], [4, 5], [4, 1]];
    for (f, u, s) in [("left", -7.4, 4.4), ("left", 7.4, 4.4), ("right", -8.0, 4.2), ("back", 5.6, 4.6)] {
        dress.push(outer(&constellation(cfg, &sky, &links, s, -0.8, 0.3, 1.2).translate(u, 0.0, fz + 12.0), f, r));
    }
    dress.extend(
        [(1, "left", 0.0, 34.0), (2, "left", 14.0, 34.0), (0, "right", -1.4, 34.0), (1, "back", -2.8, 34.0), (2, "front", -5.8, 41.0)]
            .into_iter()
            .map(|(k, f, u, z)| outer(&mark(cfg, k, 2.2, -0.8, 0.3).translate(u, 0.0, fz + z), f, r)),
    );
    let (bay, bay_cut) = bay_window(cfg, fz);
    let m = diff(&union(&[vec![shell], dress].concat()), &cuts);
    let m = &m - &bay_cut.translate(BAY, r[2], 0.0);
    let m = union(&[vec![m, bay.translate(BAY, r[2], 0.0)], tracery(&faces, r)].concat());
    let m = union(&[diff(&m, &[seat_cut(inn, zw)]), plinth]);
    // inside: jars from the floor to the windows, the counter with the scales, a stool for the customer
    let h = [7.4, 14.0, 20.6];
    let (side, back) = (inn[3] - inn[2], inn[1] - inn[0]);
    let fit = vec![
        door_leaf(cfg, 9.6, 29.6).rotate(0.0, 0.0, 90.0).translate(dx - 4.8 + 0.9, inn[2] - 0.4, fz),
        inner(&jar_shelves(cfg, side - 12.0, &h, &mut rng).translate(5.8, 0.0, fz), "left", inn),
        inner(&jar_shelves(cfg, side - 4.0, &h, &mut rng).translate(-1.6, 0.0, fz), "right", inn),
        inner(&jar_shelves(cfg, back - 7.0, &h[..2], &mut rng).translate(0.0, 0.0, fz), "back", inn),
        counter(cfg).translate(1.6, 14.4, fz),
        stool(cfg, 6.4, 3.4, fz, 5.4, 1.9),
        star_disc(cfg, -0.6, 0.6, fz, 3.6, 0.35, true, 0.0),
        urn_of_mist(cfg, -6.8, 15.8, fz),
    ];
    let room = bx(inn[0] - 0.4, inn[1] + 0.4, inn[2] - 0.6, inn[3] + 0.4, fz - 0.4, zw - 4.0);
    let m = union(&[m, &union(&fit) ^ &room]);
    // the rear corner breaks up
    let m = fade(
        &m,
        [r[1], r[3]],
        [PH - 0.5, zw],
        &|z: f64| 4.6 + 0.28 * (z - fz).max(0.0),
        &mut rng,
        [4.2, 4.2, 3.6],
        0.0,
        2.2,
        [-1.0, -1.0],
        T + 0.7,
    );
    let dr = vec![
        drift(
            cfg,
            &[v(14.4, 10.6, 18.0), v(18.0, 13.6, 24.0), v(19.6, 18.0, 31.0), v(16.6, 21.4, 38.0)],
            &mut rng,
            Drift { n: 4, size: [4.4, 2.4], r: 0.9, end: 5.0, ang: 150.0 },
        ),
        drift(
            cfg,
            &[v(2.6, 22.4, 18.0), v(7.0, 23.0, 23.5), v(12.0, 21.8, 29.0), v(15.4, 17.4, 35.0)],
            &mut rng,
            Drift { n: 3, size: [3.8, 2.4], r: 0.85, end: 0.0, ang: 0.0 },
        ),
        drift(
            cfg,
            &[v(10.0, 17.6, 3.4), v(14.4, 20.4, 7.5), v(17.8, 21.2, 13.5), v(17.0, 17.8, 20.0), v(18.8, 15.0, 25.4)],
            &mut rng,
            Drift { n: 3, size: [4.0, 2.6], r: 0.95, end: 0.0, ang: 0.0 },
        ),
    ];
    let yard = vec![
        steps(cfg, dx - 6.4, dx + 6.4, -14.4, r[2] + 0.4, PH, fz, 2),
        star_disc(cfg, dx, -19.6, PH + 0.3, 4.0, 0.4, true, 0.0),
        big_jar(cfg, BAY, -18.6, PH),
        sign(cfg).rotate(0.0, 0.0, 90.0).translate(-12.6, r[2] - 5.0, 40.0),
        lantern(cfg, 1.8, r[2], fz + 28.0, 4.2, 0.0, 1.0),
        crystal_row(cfg, [-16.8, -16.4], [-21.6, -13.6], PH + 0.6, &mut rng, 4, [3.6, 7.6], [0.8, 1.2], 0.6),
        curl(cfg, v(-21.0, -8.0, PH + 0.8), 7.4, 100.0, 1.0),
        curl(cfg, v(20.8, -9.6, PH + 0.8), 6.6, 80.0, 0.95),
        curl(cfg, v(-19.6, 22.4, PH + 1.2), 6.2, 0.0, 0.9),
    ];
    let base = &union(&[vec![plate, m], yard, dr].concat()) ^ &bx(-l, l, -l, l, 0.0, zw + 14.0);
    // roof
    let (h, n, over, bow, t) = (25.0, 7, 1.6, 1.3, 2.7);
    let mut jt = Joints::new();
    let rf = gable_roof(cfg, r, zw, h, &mut rng, n, over, bow, t, (0, 0.0), &mut jt);
    let rf = fade_gable(cfg, &rf, r, zw, h, &mut rng, n, over, bow, [13.0, 4.0], 7.6, &jt, t);
    let zr = zw + h + over;
    let roof = union(&[
        rf,
        diff(&chimney(cfg, zw, &mut rng), &[gable_hollow(r, zw, h, over, bow, t)]),
        crystal_row(cfg, [xc, r[2] + 2.0], [xc, 12.0], zr + 0.6, &mut rng, 7, [2.6, 6.4], [0.8, 1.2], 0.35),
        star_finial(cfg, xc, r[2] - 0.1, zr + 0.6, 2.5, 2.2),
        drift(
            cfg,
            &[v(4.4, 14.0, zw + 17.6), v(7.6, 18.0, zw + 21.0), v(7.0, 21.4, zw + 26.6)],
            &mut rng,
            Drift { n: 3, size: [3.6, 2.2], r: 0.9, end: 5.0, ang: 180.0 },
        ),
    ]);
    filled(vec![("shop", base), ("roof", &roof ^ &bx(-l, l, -l, l, 0.0, 200.0))])
}

/// Glass jar with a lid and a star or a swirl on its front, on z = 0.
fn jar(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, kind: usize) -> Manifold {
    let w = cfg.pick(0.85, 0.8) * r;
    let body = lathe(
        cfg,
        &[[0.0, -0.2], [r * 0.9, -0.2], [r, 0.2], [r, h * 0.62], [w, h * 0.72], [w, h * 0.78], [r * 1.05, h * 0.84], [r * 1.05, h * 0.94], [r * 0.7, h], [0.0, h]],
        0.0,
        0.0,
        0.0,
        22,
    );
    let e = cfg.pick(0.4, 0.55);
    let sign = match kind % 3 {
        0 => upright(&star(cfg, r * 0.8, 4, 0.42), -r - 0.3, 0.0).translate(0.0, 0.0, h * 0.34),
        1 => chain(&[[-0.5, 0.2], [0.0, 0.36], [0.45, 0.3], [0.1, 0.5]].map(|[a, b]| v(a * r, -r * 0.95, b * h)), &[e], 10),
        _ => ball(cfg, 0.0, -r * 0.8, h * 0.34, r * 0.5, [1.0, 1.0, 1.2], 14),
    };
    union(&[body, sign]).translate(x, y, z)
}

/// Shelves with rows of jars for an inner wall, face-local, l long; z: their heights over the floor. Casks of jars below.
fn jar_shelves(cfg: &Cfg, l: f64, z: &[f64], rng: &mut Rng) -> Manifold {
    let (e, d) = (l / 2.0, 3.0);
    let mut m = Vec::new();
    let mut kind = 0;
    for &z in z {
        m.push(hull_points(
            &[-e, e]
                .into_iter()
                .flat_map(|x| [[0.4, z], [-d, z], [-d, z - 1.0], [0.4, z - 1.4 - d]].into_iter().map(move |[y, q]| v(x, y, q)))
                .collect::<Vec<_>>(),
        ));
        let n = (l / 2.75) as usize;
        for k in 0..n {
            let x = -e + l * (k as f64 + 0.5) / n as f64;
            // a gap here and there: somebody bought it
            if rng.unit() > 0.1 {
                m.push(jar(cfg, x, -1.5, z, 1.12, rng.uniform(3.4, 4.7), kind));
            }
            kind += 1;
        }
    }
    // uprights on the floor
    for s in [-1.0, 1.0] {
        m.push(bx(s * e - 0.8, s * e + 0.8, -1.3, 0.4, -0.3, z[z.len() - 1]));
    }
    union(&m)
}

/// Bay window, face-local about u = 0: a corbel, three pointed lights, two floors with jars and a stone hood.
/// Returns the solid and the cutter that opens the wall behind it.
fn bay_window(cfg: &Cfg, fz: f64) -> (Manifold, Manifold) {
    let (z0, z1) = (fz + 7.0, fz + 27.4);
    let poly = |g: f64| vec![[-5.2 - g, 0.4], [-3.2 - g * 0.8, -4.6 - g], [3.2 + g * 0.8, -4.6 - g], [5.2 + g, 0.4]];
    let block = |g: f64, a: f64, b: f64| extrude(&section(&poly(g)), a, b);
    let room = section(&[[-3.6, 9.0], [-3.6, -0.4], [-2.2, -3.1], [2.2, -3.1], [3.6, -0.4], [3.6, 9.0]]);
    let zf = z0 + 1.4;
    let hollow = extrude(&room, zf, z1 - 1.6);
    // lights: one to the front, one in either splay
    let mut cut = vec![pointed_shape(cfg, 0.0, zf + 0.8, 4.4, 16.4, -9.0, -2.4, 0.0, None)];
    let mut frame = vec![
        &pointed_shape(cfg, 0.0, zf + 0.8, 4.4, 16.4, -5.2, -4.2, 0.8, None)
            - &pointed_shape(cfg, 0.0, zf + 0.8, 4.4, 16.4, -9.0, 0.0, 0.0, None),
    ];
    for s in [-1.0, 1.0] {
        let place = |m: Manifold| m.rotate(0.0, 0.0, s * 68.2).translate(s * 4.2, -2.1, 0.0);
        cut.push(place(pointed_shape(cfg, 0.0, zf + 0.8, 2.4, 15.4, -3.0, 1.9, 0.0, None)));
        frame.push(place(
            &pointed_shape(cfg, 0.0, zf + 0.8, 2.4, 15.4, -0.5, 0.4, 0.6, None)
                - &pointed_shape(cfg, 0.0, zf + 0.8, 2.4, 15.4, -3.0, 3.0, 0.0, None),
        ));
    }
    let b = cfg.pick(0.45, 0.65);
    let zm = zf + 8.6;
    let mut m = vec![
        // corbel out of the wall, a bead under the sill
        hull_points(&[poly(0.0).iter().map(|&[x, y]| v(x, y, z0)).collect::<Vec<_>>(), vec![v(-2.4, 0.4, fz + 1.4), v(2.4, 0.4, fz + 1.4)]].concat()),
        diff(&block(0.0, z0 - 0.01, z1), &[vec![hollow.clone()], cut].concat()),
        hull(&[block(0.0, z0 - 0.6, z0), block(0.7, z0 + 0.1, z0 + 0.8), block(0.0, z0 + 0.8, z0 + 1.4)]),
        hull(&[block(0.0, z1 - 1.2, z1 - 0.8), block(0.8, z1, z1 + 0.7)]),
        // hood
        hull_points(&[poly(0.8).iter().map(|&[x, y]| v(x, y, z1 + 0.69)).collect::<Vec<_>>(), vec![v(-0.7, 0.4, z1 + 8.6), v(0.7, 0.4, z1 + 8.6), v(0.0, -0.5, z1 + 8.2)]].concat()),
        star_finial(cfg, 0.0, -1.0, z1 + 6.6, 1.7, 1.0),
        // upper floor of the display and the mullion that carries it
        &extrude(&room, zm - 1.2, zm) ^ &bx(-3.8, 3.8, -3.5, 1.4, 0.0, 99.0),
        bx(-b, b, -4.5, -3.0, zf, z1 - 2.0),
        bx(-3.0, 3.0, -4.4, -3.0, zm - 1.2, zm),
    ];
    m.extend(frame);
    // corbel ribs and the front of the hood
    m.push(upright(&star(cfg, 1.3, 8, 0.4), -4.6, -2.6).translate(0.0, 0.0, z1 + 2.8));
    for (j, z) in [zf, zm].into_iter().enumerate() {
        for (k, [x, y]) in [[-2.2, -0.7], [0.0, -1.7], [2.2, -0.7]].into_iter().enumerate() {
            m.push(jar(cfg, x, y, z, 1.05, [4.6, 6.2, 5.2][(j + k) % 3], j + k));
        }
    }
    (union(&m), extrude(&section(&[[-3.6, 0.2], [3.6, 0.2], [3.6, T + 1.0], [-3.6, T + 1.0]]), zf, z1 - 1.6))
}

/// Hanging sign: a closed eye with lashes under a bracket. The wall is at x = 5, the eye round the origin; both faces alike.
fn sign(cfg: &Cfg) -> Manifold {
    let (q, d, s) = (4.3, 2.3, cfg.seg(64));
    let y = cfg.pick(0.65, 0.8);
    let w = cfg.pick(0.5, 0.65);
    // point of the lower rim at an angle from straight down, e outside it
    let rim = |a: f64, e: f64| v((q + e) * a.to_radians().sin(), 0.0, d - (q + e) * a.to_radians().cos());
    let bar = |a: crate::geom::V3, b: crate::geom::V3, r: f64, y: f64| {
        hull(&[cyl_y(a[0], a[2], r, -y, y, 14), cyl_y(b[0], b[2], r, -y, y, 14)])
    };
    let mut m = vec![&cyl_y(0.0, d, q, -y, y, s) ^ &cyl_y(0.0, -d, q, -y, y, s)];
    // the lid closes on the lower rim
    let lid = (-7..=7).map(|k| rim(7.6 * k as f64, -0.2)).collect::<Vec<_>>();
    m.extend(lid.windows(2).map(|p| bar(p[0], p[1], w, y + 0.45)));
    for a in [-42.0, -21.0, 0.0, 21.0, 42.0] {
        m.push(bar(rim(a, -0.2), rim(a * 1.12, 2.0 - 0.012 * f64::abs(a)), w, y));
    }
    // two rods to the bracket
    let r = cfg.pick(0.6, 0.75);
    m.extend([
        rod(v(-1.6, 0.0, 1.0), v(-1.6, 0.0, 5.2), r, 12),
        rod(v(1.6, 0.0, 1.0), v(1.6, 0.0, 5.2), r, 12),
        rod(v(-3.2, 0.0, 5.2), v(5.4, 0.0, 5.2), 0.8, 14),
        ball(cfg, -3.3, 0.0, 5.2, 1.15, [1.0; 3], 18),
        wisp(cfg, &[v(5.3, 0.0, 0.4), v(4.6, 0.0, 2.6), v(3.0, 0.0, 4.4), v(1.8, 0.0, 5.2)], 0.8, 0.65, 12),
        bx(4.4, 5.5, -1.2, 1.2, -0.8, 6.6),
    ]);
    union(&m)
}

/// Counter with the scales that weigh memories, a ledger and an open jar. Its front towards -Y, standing on z = 0.
fn counter(cfg: &Cfg) -> Manifold {
    let (e, d, h) = (5.6, 4.2, 9.4);
    let mut cut = Vec::new();
    let mut m = Vec::new();
    for k in 0..3 {
        let u = -e + 2.0 * e * (k as f64 + 0.5) / 3.0;
        for (y0, y1) in [(-d - 1.0, -d + 0.6), (-0.6, 1.0)] {
            cut.push(pointed_shape(cfg, u, 1.4, 2.6, 5.4, y0, y1, 0.0, None));
        }
        m.push(upright(&star(cfg, 1.0, 4, 0.4), -d - 0.1, -d + 0.8).translate(u, 0.0, 4.0));
    }
    m.push(diff(&bx(-e, e, -d, 0.0, -0.3, h - 1.0), &cut));
    let top = [-e - 0.7, e + 0.7, -d - 0.7, 0.7];
    m.extend([frustum(&inset(top, 0.8), h - 1.9, &top, h - 1.0), bx(top[0], top[1], top[2], top[3], h - 1.01, h)]);
    // scales
    let (x, y, r) = (-2.2, -d / 2.0, cfg.pick(0.5, 0.65));
    m.push(lathe(cfg, &[[0.0, -0.2], [1.5, -0.2], [1.5, 0.4], [0.75, 1.2], [0.7, 6.4], [0.0, 7.2]], x, y, h, 20));
    // the memory in the left pan is the heavier one
    let (zl, zr) = (h + 5.7, h + 6.7);
    m.push(rod(v(x - 2.7, y, zl), v(x + 2.7, y, zr), r, 12));
    for (s, z, k) in [(-1.0, zl, 1.0), (1.0, zr, 0.0)] {
        let (px, zp) = (x + s * 2.6, z - 3.4);
        m.push(rod(v(px, y, z), v(px, y, zp), r, 12));
        m.push(lathe(cfg, &[[0.0, -0.6], [0.7, -0.6], [1.5, 0.2], [1.5, 0.7], [0.0, 0.7]], px, y, zp, 20));
        if k > 0.0 {
            m.push(ball(cfg, px, y, zp + 1.0, 0.95, [1.0, 1.0, 0.9], 16));
        }
    }
    // ledger
    let ledger = union(&[
        bx(-1.9, 1.9, -1.4, 1.4, -0.2, 0.3),
        hull_points(&[[-1.7, 0.4], [-0.9, 0.95], [-0.1, 0.45]].into_iter().flat_map(|[a, z]| [v(a, -1.2, z), v(a, 1.2, z), v(a, -1.2, 0.1), v(a, 1.2, 0.1)]).collect::<Vec<_>>()),
        hull_points(&[[1.7, 0.4], [0.9, 0.95], [0.1, 0.45]].into_iter().flat_map(|[a, z]| [v(a, -1.2, z), v(a, 1.2, z), v(a, -1.2, 0.1), v(a, 1.2, 0.1)]).collect::<Vec<_>>()),
    ]);
    m.push(ledger.rotate(0.0, 0.0, 12.0).translate(2.6, y - 0.2, h));
    m.push(jar(cfg, 5.0, y + 0.6, h, 1.1, 4.4, 0));
    union(&m)
}

/// Open urn on the floor; the memory of a face rises from it in two ribbons.
fn urn_of_mist(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let p = |a: f64, q: f64, h: f64| {
        let [px, py] = polar(x, y, q, a);
        v(px, py, z + h)
    };
    union(&[
        lathe(cfg, &[[0.0, -0.3], [1.6, -0.3], [2.4, 2.0], [2.2, 3.8], [1.4, 5.0], [1.8, 5.8], [0.0, 5.8]], x, y, z, 28),
        wisp(cfg, &[p(0.0, 0.6, 5.2), p(60.0, 0.9, 7.4), p(150.0, 1.1, 9.6), p(250.0, 0.7, 12.0)], 0.9, 0.6, 12),
        wisp(cfg, &[p(180.0, 0.6, 5.2), p(240.0, 0.9, 7.4), p(330.0, 1.1, 9.6), p(430.0, 0.7, 12.0)], 0.9, 0.6, 12),
        ball(cfg, x, y, z + 12.2, 1.3, [1.0, 1.0, 1.15], 18),
    ])
}

/// Large jar under the bay, the shop's show piece: a tiny house on a hill inside a dome of glass ribs.
fn big_jar(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let r = cfg.pick(0.5, 0.65);
    let mut m = vec![
        lathe(cfg, &[[0.0, -0.4], [3.4, -0.4], [3.4, 0.6], [2.8, 1.2], [2.8, 1.8], [0.0, 2.8]], 0.0, 0.0, 0.0, 36),
        bx(-1.0, 1.0, -0.75, 0.75, 2.0, 3.9),
        hull_points(&[-1.3, 1.3].into_iter().flat_map(|a| [v(a, -1.05, 3.8), v(a, 1.05, 3.8), v(a, 0.0, 5.2)]).collect::<Vec<_>>()),
        bx(0.35, 0.95, 0.1, 0.7, 3.8, 5.5),
        lathe(cfg, &[[0.0, 7.4], [0.9, 7.4], [1.5, 8.0], [1.5, 8.6], [0.8, 9.2], [0.0, 9.6]], 0.0, 0.0, 0.0, 24),
    ];
    for k in 0..6 {
        let p = [[2.7, 1.6], [3.0, 3.4], [2.7, 5.2], [1.8, 6.8], [0.8, 7.8]].map(|[q, h]| {
            let [a, b] = polar(0.0, 0.0, q, 60.0 * k as f64 + 30.0);
            v(a, b, h)
        });
        m.push(chain(&p, &[r], 12));
    }
    union(&m).translate(x, y, z)
}

/// Leaning chimney: a stump of masonry whose upper part has turned to strands of mist; blocks of it still drift along.
fn chimney(cfg: &Cfg, zw: f64, rng: &mut Rng) -> Manifold {
    let (x, y, q) = (-7.6, 11.0, 2.7);
    let cr = [x - q, x + q, y - q, y + q];
    let zc = zw + 19.0;
    let stump = diff(
        &bx(cr[0], cr[1], cr[2], cr[3], zw + 4.6, zc),
        &["front", "right", "back", "left"]
            .map(|f| outer(&courses(cfg, 2.0 * q, zw + 8.0, zc - 1.0, rng, 0.35, [3.5, 4.3], [2.6, 4.0]), f, cr)),
    );
    // the axis leans out over the eaves, away from the broken corner
    let axis = |t: f64| v(x - 7.0 * t.powf(1.4), y - 1.6 * t, zc - 1.6 + 19.0 * t);
    let mut m = vec![stump, string_course(cr, zc - 1.6, 0.7, 1.3)];
    let line = |k: usize, r: f64, n: usize| {
        (0..=n)
            .map(|i| {
                let t = i as f64 / n as f64;
                let a = 2.0 * PI * (k as f64 / 4.0 + 1.1 * t);
                let q = r * (1.0 - 0.35 * (PI * t).sin() + 0.4 * t);
                axis(t) + v(q * a.cos(), q * a.sin(), 0.0)
            })
            .collect::<Vec<_>>()
    };
    m.push(wisp(cfg, &line(0, 0.0, 6), 1.9, 1.5, 18));
    for k in 0..4 {
        m.push(wisp(cfg, &line(k, 1.7, 8), 1.35, 1.0, 14));
    }
    let top = axis(1.0);
    m.extend([curl(cfg, top - v(0.4, 0.0, 0.8), 7.0, 180.0, 1.3), curl(cfg, top - v(-0.6, 0.6, 0.8), 5.0, 20.0, 1.1)]);
    for (t, side, s) in [(0.16, 1.6, 3.8), (0.38, -1.7, 3.2), (0.62, 1.7, 2.7)] {
        m.push(shard(axis(t) + v(side, -0.8, 0.0), s, rng));
    }
    // sparks of crystal on the stump
    m.push(crystal(cfg, x + q - 0.6, y - q + 0.6, zc - 0.6, 0.9, 5.0, 6.0, 45.0, 15.0));
    m.push(cyl(x, y, zc - 1.0, 2.0, 1.6, 20));
    union(&m)
}
