//! Dreamers' Inn (#1509), 3x2. Pieces: inn, upper, roof.
//!
//! Built with its length along Y, so that `gable_roof` can run its ridge along the house, and turned at the end: here the
//! front is the face "left" (-X), and the end that breaks up is "back" (+Y), at its corner with "right".
use crate::geom::{V3, v};
use crate::kits::eth::{Drift, bank, curl, drift, mark, mist_plate, star, upright};
use crate::kits::eth_house::{
    Joints, ashlar, buttress, candles, constellation, courses, crystal_row, door_leaf, doorway, fade, fade_gable, gable_hollow, gable_roof,
    key_ridge, lantern, lantern_body, length, pale_hearth, round_table, seat_cut, spiral_stair, star_disc, star_finial, steps,
    string_course, tracery, walls, window,
};
use crate::kits::infernal::{bottle, inner, outer};
use crate::kits::underdark::{Area, PH, ball, bed, chest, filled, frustum, inset, lathe, stool, turn};
use crate::kits::village::{T, bx, chain, cyl, cyl_y, diff, hull, hull_points, rod, union};
use crate::kits::village_walls::{floor_flags, pointed_shape};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half sizes of the 2x3 plate, less a hair.
const LX: f64 = 25.3;
const LY: f64 = 38.0;
/// Partitions of the sleeping alcoves along the rear wall.
const PART: [f64; 5] = [-31.0, -19.2, -7.4, 4.4, 16.2];
/// Front plane of the alcoves.
const AX: f64 = 5.4;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1509;
    let mut rng = Rng::new(seed);
    // ground floor, its wall head, upper floor, upper wall head
    let (fz, z1, z2, zw) = (5.0, 42.0, 45.0, 80.4);
    let r = [-8.0, 22.6, -33.4, 33.4];
    let inn = inset(r, T);
    let [ix0, ix1, iy0, iy1] = inn;
    let xc = (r[0] + r[1]) / 2.0;
    let corner = [r[1], r[3]];
    // porch
    let p = [-19.4, r[0] + 0.5, r[2], r[3]];
    // stair: x, y, radius
    let sc = v(ix0 + 7.3, iy1 - 7.3, 5.6);
    let mut ops = Vec::new();
    for [x, y, q, h] in [
        [-21.4, -29.0, 4.0, 4.4],
        [-22.0, -17.0, 3.0, 3.0],
        [-21.4, 29.0, 4.0, 4.6],
        [-22.2, 16.6, 2.8, 2.8],
        [22.0, -35.0, 3.6, 3.6],
        [21.0, 34.0, 4.6, 5.0],
        [0.0, 36.4, 3.2, 3.2],
        [4.0, -36.6, 3.0, 2.8],
    ] {
        ops.extend(bank(x, y, q, h, &mut rng, 6));
    }
    let plate = mist_plate(
        cfg,
        2,
        3,
        seed,
        &[Area::Rect([-26.0, -19.0, -9.6, 9.6])],
        &[[-22.6, -36.0, 3.4, 1.0], [-22.8, 22.8, 2.8, -1.0], [12.0, 36.0, 3.2, 1.0]],
        ops,
        0.32,
    )?;
    let all = [p[0], r[1], r[2], r[3]];
    let flags = |a: [f64; 4], z: f64, rng: &mut Rng, size: f64| {
        floor_flags(a[1] - a[0], a[3] - a[2], z, rng, T, size).translate((a[0] + a[1]) / 2.0, (a[2] + a[3]) / 2.0, 0.0)
    };
    let plinth = union(&[
        frustum(&inset(all, -1.6), PH - 0.4, &inset(all, -1.1), PH + 1.5),
        frustum(&inset(all, -0.8), PH + 1.4, &inset(all, -0.4), fz),
    ]);
    let plinth = diff(&plinth, &[flags(r, fz, &mut rng, 5.6), flags([p[0], r[0], p[2], p[3]], fz, &mut rng, 4.6)]);
    // common room
    let bays = [-26.7, -13.35, 0.0, 13.35, 26.7];
    let win = |u: f64, z: f64, w: f64, h: f64| window(cfg, u, z, w, h, T, true, true, true);
    let faces = vec![
        ("left", {
            let mut o = vec![doorway(cfg, 0.0, fz, 13.0, 30.0, T, false)];
            o.extend([bays[0], bays[1], bays[3], bays[4]].map(|u| win(u, fz + 8.0, 6.6, 20.0)));
            o
        }),
        ("right", [-23.0, 11.6].map(|u| win(u, fz + 8.0, 7.0, 20.0)).to_vec()),
        ("front", vec![win(-7.0, fz + 8.0, 6.6, 20.0)]),
        ("back", vec![win(7.6, fz + 8.0, 6.6, 20.0)]),
    ];
    let (shell, mut dress, cuts) = walls(cfg, r, fz, z1, &faces, &mut rng, &[]);
    dress.push(&string_course(r, fz + 1.0, 0.8, 1.3) - &bx(-99.0, r[0] + 1.0, -99.0, 99.0, 0.0, fz + 9.0));
    dress.extend(
        [("right", -30.6), ("right", -15.4), ("right", 4.4), ("right", 19.0), ("front", 0.4), ("front", 12.6), ("back", -0.2)]
            .into_iter()
            .map(|(f, u)| outer(&buttress(cfg, 32.0, 3.0, 2.2, true).translate(u, 0.0, fz), f, r)),
    );
    // the blind bay behind the hearth, and the one behind the bar
    let sky = [[-0.95, -0.5], [-0.4, 0.1], [0.1, -0.35], [0.55, 0.45], [0.95, 0.0], [0.0, 0.8]];
    let links = [[0, 1], [1, 2], [2, 3], [3, 4], [1, 5]];
    dress.push(outer(&constellation(cfg, &sky, &links, 7.0, -0.8, 0.3, 1.4).translate(-5.5, 0.0, fz + 15.0), "right", r));
    dress.push(outer(&constellation(cfg, &sky[..5], &links[..4], 3.6, -0.8, 0.3, 1.1).translate(6.6, 0.0, fz + 22.0), "front", r));
    dress.extend(
        [
            (0, "right", -23.0, 2.4),
            (1, "right", -5.5, 2.6),
            (2, "right", 11.6, 2.4),
            (2, "front", -7.0, 2.4),
            (1, "front", 6.6, 2.4),
            (0, "back", 7.6, 2.4),
        ]
        .into_iter()
        .map(|(k, f, u, q)| outer(&mark(cfg, k, q, -0.8, 0.3).translate(u, 0.0, z1 - 3.4), f, r)),
    );
    dress.extend([-9.3, 9.3].map(|u| outer(&lantern(cfg, u, 0.0, fz + 28.5, 3.8, 0.0, 1.0), "left", r)));
    let m = union(&[vec![diff(&union(&[vec![shell], dress].concat()), &cuts)], tracery(&faces, r)].concat());
    let m = union(&[m, key_ridge(r, z1, 0.0), plinth]);
    // what stands in the common room
    let fit = vec![
        turn(&bar(cfg, 15.0), ix1 - 7.3, -17.0, 180.0).translate(0.0, 0.0, fz),
        door_leaf(cfg, 12.6, 29.2).translate(ix0 - 0.4, -8.0, fz),
        inner(&back_bar(cfg, &mut rng).translate(xc - 14.6, 0.0, fz), "front", inn),
        cask(cfg, -2.6, iy0 + 3.2, fz, 2.7, 7.4),
        cask(cfg, 3.2, iy0 + 3.0, fz, 2.4, 6.4),
        inner(&pale_hearth(cfg, 14.0, 18.0, 4.0).translate(4.6, 0.0, fz), "right", inn),
        round_table(cfg, 0.2, -15.6, fz, 4.0, 8.2),
        candles(cfg, 0.2, -15.6, fz + 8.1, 4.6, 1.5),
        stool(cfg, 0.0, -21.8, fz, 5.0, 2.0),
        stool(cfg, 8.0, -9.8, fz, 5.4, 1.9),
        stool(cfg, 12.6, -9.8, fz, 5.4, 1.9),
        round_table(cfg, 11.6, 12.0, fz, 4.4, 8.2),
        mug(cfg, 9.4, 11.0, fz + 8.1, 200.0),
        mug(cfg, 13.4, 13.4, fz + 8.1, 30.0),
        candles(cfg, 11.6, 11.6, fz + 8.1, 4.6, 1.5),
        stool(cfg, 5.2, 11.0, fz, 5.0, 2.0),
        stool(cfg, 12.6, 18.4, fz, 5.0, 2.0),
        spiral_stair(cfg, sc[0], sc[1], fz, z1 - 0.2, sc[2], -20.0, 24.0, 2.1, 1.0),
        star_disc(cfg, 1.4, 4.4, fz, 3.6, 0.35, true, 0.0),
    ];
    let fit = &union(&fit) ^ &bx(ix0 - 0.4, ix1 + 0.4, iy0 - 0.4, iy1 + 0.4, fz - 0.4, z1 - 0.15);
    let m = union(&[m, fit]);
    let m = fade(
        &m,
        corner,
        [PH - 0.5, z1],
        &|z: f64| 5.5 + 0.26 * (z - fz).max(0.0),
        &mut rng,
        [4.6, 4.6, 3.8],
        0.0,
        2.2,
        [-1.0, -1.0],
        T + 0.7,
    );
    let porch = porch(cfg, p, r, &bays, fz, z1, z2, &mut rng);
    let step = turn(&steps(cfg, -9.0, 9.0, -25.2, p[0] + 0.6, PH, fz, 2), 0.0, 0.0, -90.0);
    let dr = vec![
        drift(
            cfg,
            &[v(21.6, 19.6, 14.0), v(23.2, 25.0, 20.0), v(22.4, 31.0, 27.0), v(18.0, 34.4, 33.0)],
            &mut rng,
            Drift { n: 4, size: [4.4, 2.6], r: 0.95, end: 5.0, ang: 180.0 },
        ),
        drift(
            cfg,
            &[v(9.6, 32.4, 14.0), v(14.0, 34.6, 19.0), v(19.0, 34.4, 24.5), v(21.4, 30.4, 30.0)],
            &mut rng,
            Drift { n: 3, size: [4.2, 2.6], r: 0.9, end: 0.0, ang: 0.0 },
        ),
        drift(
            cfg,
            &[v(16.4, 28.0, 3.4), v(20.6, 32.0, 8.0), v(22.6, 34.0, 14.0), v(19.6, 30.6, 20.0)],
            &mut rng,
            Drift { n: 3, size: [4.2, 2.8], r: 1.0, end: 0.0, ang: 0.0 },
        ),
    ];
    let cu = vec![
        curl(cfg, v(-22.6, -25.6, PH + 1.0), 7.6, 90.0, 1.0),
        curl(cfg, v(-22.6, 25.0, PH + 1.0), 6.8, 90.0, 0.95),
        curl(cfg, v(-15.0, 36.4, PH + 0.4), 6.0, 0.0, 0.9),
        curl(cfg, v(18.0, -36.4, PH + 0.8), 6.4, 180.0, 0.9),
    ];
    let lim = bx(-LX, LX, -LY, LY, 0.0, 220.0);
    let ground = &union(&[vec![plate, m, porch, step], dr, cu].concat()) ^ &lim;
    let up = upper(cfg, r, p, sc, [z1, z2, zw], &mut rng);
    // roof: one end of the ridge goes to pieces
    let (h, n, over, bow, t) = (22.0, 8, 1.7, 1.22, 2.7);
    let mut jt = Joints::new();
    let rf = gable_roof(cfg, r, zw, h, &mut rng, n, over, bow, t, (0, 0.0), &mut jt);
    let rf = fade_gable(cfg, &rf, r, zw, h, &mut rng, n, over, bow, [20.0, 12.0], 9.0, &jt, t);
    let zr = zw + h + over;
    let ch = [xc + 6.4, xc + 12.2, -7.4, -1.6];
    let cap = inset(ch, -0.9);
    let zc = zw + 25.0;
    let stack = union(&[
        diff(
            &bx(ch[0], ch[1], ch[2], ch[3], zw + 5.0, zc),
            &["front", "right", "back", "left"].map(|f| {
                outer(&courses(cfg, ch[1] - ch[0], zw + 7.0, zc - 1.0, &mut rng, 0.35, [3.5, 4.3], [2.6, 4.0]), f, ch)
            }),
        ),
        frustum(&inset(ch, 0.2), zc - 1.0, &cap, zc),
        bx(cap[0], cap[1], cap[2], cap[3], zc - 0.01, zc + 1.3),
        curl(cfg, v(xc + 9.6, -5.6, zc + 0.9), 8.0, 90.0, 1.25),
        curl(cfg, v(xc + 8.4, -3.4, zc + 0.9), 5.4, 180.0, 1.05),
    ]);
    let roof = union(&[
        rf,
        diff(&stack, &[gable_hollow(r, zw, h, over, bow, t)]),
        crystal_row(cfg, [xc, r[2] + 2.4], [xc, 12.0], zr + 0.6, &mut rng, 11, [3.0, 8.0], [0.9, 1.35], 0.3),
        star_finial(cfg, xc, r[2] - 0.1, zr + 0.6, 2.9, 2.6),
        drift(
            cfg,
            &[v(xc, 14.6, zr - 0.6), v(xc + 0.6, 21.0, zr + 1.0), v(xc + 2.2, 27.0, zr + 4.4), v(xc - 0.4, 32.0, zr + 9.0)],
            &mut rng,
            Drift { n: 5, size: [5.0, 2.6], r: 1.15, end: 6.0, ang: -90.0 },
        ),
        drift(
            cfg,
            &[
                v(xc + 6.4, 11.6, zw + 12.2),
                v(xc + 9.4, 18.0, zw + 14.4),
                v(xc + 9.0, 24.4, zw + 18.8),
                v(xc + 5.4, 29.6, zw + 24.0),
            ],
            &mut rng,
            Drift { n: 4, size: [4.6, 2.6], r: 1.0, end: 4.6, ang: 180.0 },
        ),
    ]);
    // the front to -Y
    let place = |m: &Manifold| (m ^ &lim).rotate(0.0, 0.0, 90.0);
    filled(vec![("inn", place(&ground)), ("upper", place(&up)), ("roof", place(&roof))])
}

/// Porch over the full front p of the house r: five pointed arches with a lantern in each but the middle one, and a
/// gallery on top that lies level with the upper floor z2.
fn porch(cfg: &Cfg, p: [f64; 4], r: [f64; 4], bays: &[f64; 5], fz: f64, z1: f64, z2: f64, rng: &mut Rng) -> Manifold {
    let zt = z2 - 1.0;
    // hollow with a ceiling that closes at 45 degrees
    let (g, zs, c) = (inset(p, T), z1 - 6.4, 3.4);
    let hollow = [
        bx(g[0], p[1] + 1.0, g[2], g[3], fz - 1.0, zs),
        hull_points(
            &[[g[0], zs - 0.01], [p[1] + 1.0, zs - 0.01], [p[1] + 1.0, zs + c], [g[0] + c, zs + c]]
                .into_iter()
                .flat_map(|[x, z]| {
                    let e = if z > zs { c } else { 0.0 };
                    [v(x, g[2] + e, z), v(x, g[3] - e, z)]
                })
                .collect::<Vec<_>>(),
        ),
    ];
    let block = diff(&bx(p[0], p[1], p[2], p[3], fz - 0.4, zt), &hollow);
    let h = 28.0;
    let side = 0.8;
    let mut cut = Vec::new();
    let mut frames = Vec::new();
    let mut arch = |u: f64, w: f64, h: f64, face: &'static str| {
        cut.push(outer(&pointed_shape(cfg, u, fz, w, h, -9.0, T + 0.05, 0.0, None), face, p));
        let ring = &pointed_shape(cfg, u, fz, w, h, -0.8, 0.4, 1.1, None)
            - &pointed_shape(cfg, u, fz - 2.0, w, h + 2.0, -3.0, 3.0, 0.0, None);
        frames.push(outer(&ring, face, p));
    };
    for &u in bays {
        arch(u, 9.4, h, "left");
    }
    arch(side, 6.0, h - 1.0, "front");
    arch(-side, 6.0, h - 1.0, "back");
    let blocks = ["left", "front", "back"]
        .map(|f| outer(&ashlar(cfg, length(f, p), fz, zt, rng, [3.5, 4.3], [5.0, 9.0], true, [0.12, 0.4]), f, p));
    let mut out = vec![diff(&union(&[vec![block], blocks.to_vec()].concat()), &cut)];
    out.extend(frames);
    // lanterns hang from the crowns of the arches
    let zl = fz + h - 4.4;
    for &u in bays.iter().filter(|u| **u != 0.0) {
        let hang = union(&[lantern_body(cfg, 1.0), cyl(0.0, 0.0, -0.4, cfg.pick(0.7, 0.8), 5.4, 14)]);
        out.push(outer(&hang.translate(u, T / 2.0, zl), "left", p));
    }
    // stars on the piers, the sign of the inn over the middle arch: a crescent over a pillow of mist
    let zf = fz + h + 3.6;
    for w in bays.windows(2) {
        out.push(outer(&upright(&star(cfg, 1.9, 8, 0.4), -1.0, 0.4).translate((w[0] + w[1]) / 2.0, 0.0, zf - 4.2), "left", p));
    }
    out.push(outer(&sign(cfg).translate(0.0, 0.0, zf), "left", p));
    for (k, u) in [(1, bays[0]), (0, bays[1]), (2, bays[3]), (1, bays[4])] {
        out.push(outer(&mark(cfg, k, 1.9, -0.9, 0.3).translate(u, 0.0, zf - 0.2), "left", p));
    }
    // gallery
    out.push(string_course(p, zt - 1.2, 0.9, 1.4));
    let flags = floor_flags(p[1] - p[0], p[3] - p[2], z2, rng, 1.8, 5.0).translate((p[0] + p[1]) / 2.0, 0.0, 0.0);
    out.push(diff(&bx(p[0], p[1], p[2], p[3], zt - 0.4, z2), &[flags]));
    let rail = &bx(p[0], p[1], p[2], p[3], z2 - 0.1, z2 + 6.2) - &bx(p[0] + 1.6, 99.0, p[2] + 1.6, p[3] - 1.6, z1, 99.0);
    let hole = |u: f64, f: &str| outer(&pointed_shape(cfg, u, z2 + 1.0, 2.6, 3.9, -2.0, 3.0, 0.0, None), f, p);
    let mut holes = (-7..=7).filter(|k| k % 4 != 0).map(|k| hole(4.1 * k as f64, "left")).collect::<Vec<_>>();
    holes.extend(["front", "back"].into_iter().flat_map(|f| [-1.8, 2.2].map(|u| hole(if f == "front" { u } else { -u }, f))));
    out.push(diff(&rail, &holes));
    for y in [p[2] + 0.8, -16.4, 0.0, 16.4, p[3] - 0.8] {
        out.push(bx(p[0] - 0.6, p[0] + 2.2, y - 1.4, y + 1.4, zt, z2 + 7.2));
        out.push(star_finial(cfg, p[0] + 0.8, y, z2 + 7.0, 1.9, 0.8));
    }
    // clear of the upper storey
    diff(&union(&out), &[bx(r[0] - 0.35, 99.0, -99.0, 99.0, z1, 199.0)])
}

/// Crescent that lies on two rolls of mist, relief on a front face.
fn sign(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(40);
    let (y0, y1) = (cfg.pick(-1.2, -1.0), 0.4);
    let moon = &cyl_y(0.0, 0.6, 2.9, y0, y1, s) - &cyl_y(1.1, 1.5, 2.2, y0 - 1.0, y1 + 1.0, s);
    let w = cfg.pick(0.5, 0.65);
    let roll = |pts: &[[f64; 2]]| {
        let d = pts.iter().map(|&[x, z]| cyl_y(x, z, w, y0, y1, 12)).collect::<Vec<_>>();
        union(&d.windows(2).map(hull).collect::<Vec<_>>())
    };
    union(&[
        moon,
        roll(&[[-5.4, -1.8], [-4.4, -2.5], [-3.0, -2.6], [-1.4, -2.0], [0.0, -2.5], [1.6, -2.7], [3.2, -2.1], [4.6, -2.6], [5.4, -2.0]]),
        upright(&star(cfg, 1.2, 4, 0.4), y0, y1).translate(1.7, 0.0, 1.7),
    ])
}

/// Upper storey: four curtained alcoves with beds along the rear wall, an aisle with a table, and the stair head.
fn upper(cfg: &Cfg, r: [f64; 4], p: [f64; 4], sc: V3, zs: [f64; 3], rng: &mut Rng) -> Manifold {
    let [z1, z2, zw] = zs;
    let inn = inset(r, T);
    let [ix0, ix1, iy0, iy1] = inn;
    let xc = (r[0] + r[1]) / 2.0;
    let beds = [0, 1, 2, 3].map(|k| (PART[k] + PART[k + 1]) / 2.0);
    let win = |u: f64, z: f64, w: f64, h: f64| window(cfg, u, z, w, h, T, true, true, true);
    let faces = vec![
        ("left", {
            let mut o = vec![doorway(cfg, 0.0, z2, 9.4, 30.4, T, false)];
            o.extend([-23.6, -12.8, 12.8].map(|u| win(u, z2 + 10.0, 6.4, 18.0)));
            o
        }),
        ("right", beds.map(|u| win(u, z2 + 12.6, 5.6, 16.0)).to_vec()),
        ("front", vec![win(-7.6, z2 + 9.0, 6.4, 19.0)]),
        ("back", vec![win(7.6, z2 + 9.0, 6.4, 19.0)]),
    ];
    let (shell, mut dress, cuts) = walls(cfg, r, z2, zw, &faces, rng, &[]);
    dress.extend(
        [
            ("right", -31.0),
            ("right", PART[1]),
            ("right", PART[2]),
            ("right", PART[3]),
            ("front", 0.6),
            ("front", 13.0),
            ("back", 0.4),
            ("left", -18.2),
            ("left", 18.2),
            ("left", 29.6),
        ]
        .into_iter()
        .map(|(f, u)| outer(&buttress(cfg, 31.0, 2.6, 1.8, false).translate(u, 0.0, z2 + 0.1), f, r)),
    );
    // a line of stars under the eaves
    let zig = [[-1.1, -0.2], [-0.5, 0.25], [0.0, -0.1], [0.55, 0.3], [1.1, 0.0]];
    let run = constellation(cfg, &zig, &[[0, 1], [1, 2], [2, 3], [3, 4]], 3.6, -0.8, 0.3, 0.85);
    let stars = beds
        .map(|u| ("right", u))
        .into_iter()
        .chain([("left", -23.6), ("left", -11.6), ("left", 11.6), ("left", 24.8), ("front", -7.6), ("front", 7.0), ("back", 7.6)]);
    dress.extend(stars.map(|(f, u)| outer(&run.translate(u, 0.0, zw - 2.4), f, r)));
    dress.push(outer(&mark(cfg, 1, 3.0, -0.8, 0.3).translate(7.0, 0.0, z2 + 18.0), "front", r));
    dress.push(outer(&mark(cfg, 0, 2.8, -0.8, 0.3).translate(24.8, 0.0, z2 + 18.0), "left", r));
    let m = union(&[vec![diff(&union(&[vec![shell], dress].concat()), &cuts)], tracery(&faces, r)].concat());
    let e = inset(r, -1.0);
    let slab = union(&[
        frustum(&r, z1, &e, z1 + 1.0),
        bx(e[0], e[1], e[2], e[3], z1 + 0.99, z2 - 0.9),
        frustum(&e, z2 - 0.91, &inset(r, -0.1), z2),
    ]);
    let flags = floor_flags(r[1] - r[0], r[3] - r[2], z2, rng, T, 5.6).translate(xc, 0.0, 0.0);
    let slab = diff(&slab, &[flags, cyl(sc[0], sc[1], z1 - 1.0, sc[2] + 0.7, 9.0, cfg.seg(64)), key_ridge(r, z1, 0.3)]);
    // clear of the gallery: its floor along the whole front, its rail at both ends
    let gallery = [
        bx(p[0] - 9.0, r[0] - 0.05, p[2] - 1.3, p[3] + 1.3, z1 - 1.0, z2 + 0.15),
        bx(p[0] - 9.0, r[0] - 0.05, p[2] - 0.4, p[2] + 2.0, z1 - 1.0, z2 + 6.6),
        bx(p[0] - 9.0, r[0] - 0.05, p[3] - 2.0, p[3] + 0.4, z1 - 1.0, z2 + 6.6),
    ];
    let m = diff(&union(&[m, slab]), &[vec![seat_cut(inn, zw)], gallery.to_vec()].concat());
    // alcoves
    let mut fit = vec![alcoves(cfg, z2, ix1)];
    for (k, y) in beds.into_iter().enumerate() {
        fit.push(bed(cfg, ix1 - 6.1, y, z2, 7.4, 12.6, -90.0));
        // drawn shut in one alcove, tied back in the others
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        fit.push(curtain(cfg, side, k == 1).rotate(0.0, 0.0, -90.0).translate(AX - 0.6, y, z2));
    }
    // rail round the stair head, open towards the aisle
    let (rr, a0) = (sc[2] + cfg.pick(2.0, 2.3), 20.0);
    let ring = &cyl(sc[0], sc[1], z2 - 0.4, rr, 7.4, cfg.seg(64)) - &cyl(sc[0], sc[1], z1, sc[2] + 0.7, 30.0, cfg.seg(64));
    let gate = hull_points(&[[0.0, 0.0], [-19.0, -26.0], [19.0, -26.0]].map(|[a, b]| [v(a, b, z1), v(a, b, 99.0)]).concat());
    let mut holes = vec![turn(&gate, sc[0], sc[1], a0)];
    holes.extend((0..8).map(|k| {
        let arch = pointed_shape(cfg, 0.0, z2 + 1.0, cfg.pick(2.6, 2.0), 4.6, -20.0, 0.0, 0.0, None);
        turn(&arch, sc[0], sc[1], a0 + 56.0 + 35.4 * k as f64)
    }));
    fit.push(diff(&ring, &holes));
    fit.extend([
        chest(cfg, ix0 + 2.8, iy0 + 5.0, z2, 90.0, 7.0, 4.2, 3.4),
        chest(cfg, ix0 + 2.6, -10.0, z2, 90.0, 6.0, 3.8, 3.0),
        round_table(cfg, 13.0, 22.4, z2, 3.4, 7.8),
        candles(cfg, 13.0, 22.4, z2 + 7.7, 4.4, 1.4),
        stool(cfg, 17.0, 20.2, z2, 5.0, 1.9),
        star_disc(cfg, 0.2, 5.6, z2, 3.6, 0.35, true, 0.0),
    ]);
    let m = union(&[m, &union(&fit) ^ &bx(ix0 - 0.4, ix1 + 0.4, iy0 - 0.4, iy1 + 0.4, z1 + 0.6, zw - 3.4)]);
    let m = fade(
        &m,
        [r[1], r[3]],
        [z1, zw],
        &|z: f64| 7.0 + 0.24 * (z - z1),
        rng,
        [4.6, 4.6, 3.8],
        0.0,
        2.2,
        [-1.0, -1.0],
        T + 0.7,
    );
    union(&[
        m,
        drift(
            cfg,
            &[v(21.6, 18.0, z1 + 9.0), v(23.2, 23.4, z1 + 15.0), v(22.4, 29.4, z1 + 21.0), v(18.4, 34.0, z1 + 27.0)],
            rng,
            Drift { n: 4, size: [4.4, 2.6], r: 0.95, end: 5.0, ang: 180.0 },
        ),
        drift(
            cfg,
            &[v(8.0, 32.4, z1 + 9.0), v(12.6, 34.6, z1 + 14.0), v(17.6, 34.0, z1 + 19.4)],
            rng,
            Drift { n: 3, size: [4.0, 2.6], r: 0.9, end: 4.6, ang: 0.0 },
        ),
    ])
}

/// Partitions and arched fronts of the alcoves, from the plane AX to the wall x1, standing on z.
fn alcoves(cfg: &Cfg, z: f64, x1: f64) -> Manifold {
    let (h, t) = (25.0, cfg.pick(1.6, 1.8));
    let last = PART[PART.len() - 1];
    let mut m = PART[1..].iter().map(|&y| bx(AX, x1 + 0.4, y - t / 2.0, y + t / 2.0, z - 0.3, z + h)).collect::<Vec<_>>();
    // the front carries a moulding with a 45-degree underside
    m.push(bx(AX, AX + t, PART[0] - 0.4, last + t / 2.0, z - 0.3, z + h));
    let (y0, y1) = (PART[0] - 0.4, last + t / 2.0);
    m.push(hull_points(
        &[y0, y1]
            .into_iter()
            .flat_map(|y| {
                [[AX + 0.3, h - 2.0], [AX - 0.8, h - 0.9], [AX - 0.8, h], [AX + 0.3, h]].into_iter().map(move |[x, q]| v(x, y, z + q))
            })
            .collect::<Vec<_>>(),
    ));
    let (mut cut, mut add) = (Vec::new(), Vec::new());
    let face = |m: &Manifold, y: f64| m.rotate(0.0, 0.0, -90.0).translate(AX, y, 0.0);
    for w in PART.windows(2) {
        let y = (w[0] + w[1]) / 2.0;
        cut.push(face(&pointed_shape(cfg, 0.0, z, 8.8, 21.0, -4.0, t + 0.6, 0.0, None), y));
        add.push(face(
            &(&pointed_shape(cfg, 0.0, z, 8.8, 21.0, -0.5, 0.3, 0.8, None)
                - &pointed_shape(cfg, 0.0, z - 2.0, 8.8, 23.0, -3.0, 3.0, 0.0, None)),
            y,
        ));
    }
    for &y in &PART[1..] {
        add.push(face(&upright(&star(cfg, 1.5, 4, 0.4), -0.7, 0.3).translate(0.0, 0.0, z + h - 4.6), y));
    }
    union(&[vec![diff(&union(&m), &cut)], add].concat())
}

/// Curtain for an alcove, face-local, 20 mm long under its rod: folds that fall to the floor, gathered by a cord at the
/// jamb `side` (-1, 1), or drawn across the whole opening.
fn curtain(cfg: &Cfg, side: f64, shut: bool) -> Manifold {
    let (r, h) = (cfg.pick(0.7, 0.8), 19.6);
    let n = if shut { 9 } else { 6 };
    let mut m = vec![rod(v(-5.0, 0.0, h), v(5.0, 0.0, h), cfg.pick(0.7, 0.8), 14)];
    // the rod rests on two brackets on the jambs
    for s in [-1.0, 1.0] {
        m.push(hull_points(
            &[s * 4.3, s * 5.4]
                .into_iter()
                .flat_map(|x| [[-0.8, h - 0.8], [-0.8, h + 0.8], [1.3, h + 0.8], [1.3, h - 2.9]].into_iter().map(move |[y, z]| v(x, y, z)))
                .collect::<Vec<_>>(),
        ));
    }
    for k in 0..n {
        let q = k as f64 / (n - 1) as f64;
        let wave = 0.35 * (PI * k as f64).cos();
        // position at the rod, at the cord and at the hem
        let [top, tie, hem] = if shut {
            [-4.6 + 9.2 * q; 3]
        } else {
            [side * (4.6 - 6.0 * q), side * (4.7 - 1.6 * q), side * (4.9 - 3.6 * q)]
        };
        let p = [
            v(top, wave * 0.5, h),
            v(top * 0.35 + tie * 0.65, wave * 0.8, h * 0.68),
            v(tie, wave * 0.5, h * 0.5),
            v(tie * 0.4 + hem * 0.6, wave, h * 0.26),
            v(hem, wave * 1.3, r * 0.6),
        ];
        m.push(chain(&p, &[r], 12));
    }
    if !shut {
        m.push(ball(cfg, side * 3.9, 0.0, h * 0.5, 1.15, [1.35, 1.0, 0.7], 20));
    }
    // onto the front of the alcove
    &union(&m) ^ &bx(-9.0, 9.0, -3.0, 1.4, -0.3, 40.0)
}

/// Counter w long, its front towards -Y, standing on z = 0, with mugs and a small cask on a cradle.
fn bar(cfg: &Cfg, w: f64) -> Manifold {
    let (e, d, h) = (w / 2.0, 3.6, 9.8);
    let n = 4;
    let panels = (0..n)
        .map(|k| {
            let u = -e + w * (k as f64 + 0.5) / n as f64;
            pointed_shape(cfg, u, 1.4, w / n as f64 - 1.2, h - 4.2, -d - 1.0, -d + 0.6, 0.0, None)
        })
        .collect::<Vec<_>>();
    let mut m = vec![
        diff(&bx(-e, e, -d, 0.0, -0.3, h - 1.0), &panels),
        bx(-e, e, -d - 0.4, 0.0, -0.3, 1.0),
        hull_points(
            &[-e, e]
                .into_iter()
                .flat_map(|x| {
                    [[-d + 0.2, h - 2.2], [-d - 0.9, h - 1.1], [-d - 0.9, h], [0.4, h], [0.4, h - 1.1], [-0.2, h - 1.7]]
                        .into_iter()
                        .map(move |[y, z]| v(x, y, z))
                })
                .collect::<Vec<_>>(),
        ),
    ];
    m.extend((0..n).map(|k| {
        let u = -e + w * (k as f64 + 0.5) / n as f64;
        upright(&star(cfg, 1.0, 4, 0.4), -d - 0.1, -d + 0.8).translate(u, 0.0, 4.2)
    }));
    m.extend([mug(cfg, -5.6, -2.6, h - 0.05, 40.0), mug(cfg, -3.0, -1.6, h - 0.05, 150.0), mug(cfg, 0.2, -2.8, h - 0.05, 300.0)]);
    // tapped cask lying on its cradle
    let (x, z) = (4.6, h + 2.4);
    let hoop = cfg.pick(0.35, 0.45);
    m.extend([
        bx(x - 1.9, x + 1.9, -3.4, 0.0, h - 0.1, h + 1.1),
        cyl_y(x, z, 2.1, -3.8, 0.3, cfg.seg(28)),
        cyl_y(x, z, 2.1 + hoop, -3.1, -2.2, cfg.seg(28)),
        cyl_y(x, z, 2.1 + hoop, -1.3, -0.4, cfg.seg(28)),
        cyl_y(x, z - 0.9, cfg.pick(0.5, 0.65), -4.9, -3.6, 12),
    ]);
    union(&m)
}

/// Shelves with bottles for the wall behind the bar, face-local, standing on z = 0.
fn back_bar(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (e, d) = (5.2, 2.6);
    let mut m = Vec::new();
    for z in [11.0, 19.0] {
        m.push(hull_points(
            &[-e, e]
                .into_iter()
                .flat_map(|x| [[0.4, z], [-d, z], [-d, z - 1.0], [0.4, z - 1.4 - d]].into_iter().map(move |[y, q]| v(x, y, q)))
                .collect::<Vec<_>>(),
        ));
        for k in 0..4 {
            let kind = rng.integers(0, 3) as f64;
            m.push(bottle(cfg, -3.9 + 2.6 * k as f64, -1.35, z, 1.1, rng.uniform(3.4, 4.6), kind));
        }
    }
    m.push(upright(&star(cfg, 2.0, 8, 0.4), -0.7, 0.3).translate(0.0, 0.0, 27.4));
    union(&m)
}

fn mug(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    let w = cfg.pick(0.35, 0.5);
    union(&[
        lathe(cfg, &[[0.0, 0.0], [1.0, 0.0], [1.0, 2.0], [0.65, 2.0], [0.65, 1.5], [0.0, 1.5]], 0.0, 0.0, 0.0, 20),
        bx(-w, w, -1.8, -0.7, 0.35, 1.6),
    ])
    .rotate(0.0, 0.0, ang)
    .translate(x, y, z)
}

/// Standing cask with four hoops.
fn cask(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let b = cfg.pick(0.3, 0.45);
    let at = |q: f64| r * (0.84 + 0.16 * (PI * q).sin());
    let mut m = vec![lathe(
        cfg,
        &[vec![[0.0, -0.3]], (0..=8).map(|k| k as f64 / 8.0).map(|q| [at(q), -0.3 + (h + 0.3) * q]).collect(), vec![[0.0, h]]].concat(),
        x,
        y,
        z,
        32,
    )];
    for q in [0.08, 0.3, 0.62, 0.84] {
        m.push(cyl(x, y, z + h * q, at(q + 0.05) + b, cfg.pick(0.7, 1.0), cfg.seg(32)));
    }
    union(&m)
}
