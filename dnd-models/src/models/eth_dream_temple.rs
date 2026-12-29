//! Temple of Dreams (#1504), 3x3. Pieces: temple, dome.
//!
//! Eight-sided. The faces are counted anticlockwise from the entrance (0) in steps of 45 degrees; face 3, at the rear
//! right, is broken open, the other six hold the sleeping niches.
use crate::geom::{V3, linspace, v};
use crate::kits::eth::{Drift, bank, curl, drift, mark, mist_plate, star, upright, wisp};
use crate::kits::eth_house::{
    C8, SEAT, T8, ashlar, constellation, courses, doorway, fade, oct, rose, rows, star_disc, star_finial, steps,
};
use crate::kits::underdark::{Area, PH, ball, crystal, filled, lathe, polar, turn, up};
use crate::kits::village::{CLEAR, T, bx, cyl_y, diff, hull, hull_points, prism, revolve, section, union};
use crate::kits::village_walls::{floor_flags, pointed_shape};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half size of the 3x3 plate, less a hair.
const LIM: f64 = 38.0;
/// Middle of the temple: a little to the rear, which leaves room for the steps.
const CY: f64 = 1.6;
/// Temple floor, terrace on the thick wall, head of the arcade.
const FZ: f64 = 6.0;
const ZT: f64 = 42.0;
const ZA: f64 = 60.0;
/// Apothems: outer face of the wall, its inner face, outer face of the arcade.
const AO: f64 = 32.6;
const AI: f64 = 22.4;
const AA: f64 = 26.8;
/// Wall left behind a niche.
const BACK: f64 = 2.6;
/// The broken face.
const GAP: usize = 3;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1504;
    let mut rng = Rng::new(seed);
    let mut ops = Vec::new();
    for [x, y, q, h] in [
        [-31.0, -29.0, 6.0, 5.6],
        [31.4, -29.4, 5.6, 5.0],
        [-31.6, 32.0, 5.6, 5.6],
        [31.0, 31.0, 6.4, 6.4],
        [-22.0, -34.6, 3.6, 3.2],
        [24.0, 35.0, 3.6, 3.8],
        [35.4, 22.0, 3.0, 3.4],
    ] {
        ops.extend(bank(x, y, q, h, &mut rng, 7));
    }
    let plate = mist_plate(
        cfg,
        3,
        3,
        seed,
        &[Area::Rect([-10.6, 10.6, -39.0, -30.0])],
        &[[-33.6, -20.6, 3.8, 1.0], [22.4, -34.0, 3.8, -1.0], [-22.0, 35.0, 3.0, -1.0], [35.0, -20.0, 3.0, 1.0]],
        ops,
        0.34,
    )?;
    let ground = &union(&[vec![plate, temple(cfg, &mut rng), basin(cfg)], mists(cfg, &mut rng)].concat())
        ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 120.0);
    let dome = &dome(cfg, &mut rng) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 200.0);
    filled(vec![("temple", ground), ("dome", dome)])
}

/// A solid built at the front (its outer side towards -Y, y = 0 on the face of apothem a) onto face k.
fn on_face(m: &Manifold, a: f64, k: usize) -> Manifold {
    turn(&m.translate(0.0, -a, 0.0), 0.0, CY, 45.0 * k as f64)
}

/// The same for a solid that faces into the room: -Y is towards the middle, y = 0 on the inner face of apothem a.
fn in_face(m: &Manifold, a: f64, k: usize) -> Manifold {
    turn(&m.translate(0.0, a, 0.0), 0.0, CY, 45.0 * k as f64 + 180.0)
}

fn prism8(a: f64, z0: f64, z1: f64, a2: Option<f64>) -> Manifold {
    oct(0.0, CY, a, z0, z1, a2)
}

/// Plinth, thick wall with its niches, terrace and arcade.
fn temple(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // side of the wall outside and inside
    let (eo, ei) = (2.0 * AO * T8, 2.0 * AI * T8);
    let mut dress = Vec::new();
    let mut cuts = Vec::new();
    let mut late = Vec::new();
    let mut joints = Vec::new();
    for k in 0..8 {
        let blocks = ashlar(cfg, eo, FZ, ZT - 2.6, rng, [3.5, 4.3], [5.0, 9.0], false, [0.12, 0.4]);
        let op = match k {
            0 => Some(doorway(cfg, 0.0, FZ, 14.0, 31.0, AO - AI, false)),
            GAP => None,
            _ => Some(rose(cfg, 0.0, FZ + 15.0, 3.0, BACK, 8)),
        };
        if let Some((solid, cut)) = op {
            dress.push(on_face(&diff(&blocks, &[solid.clone(), cut.clone()]), AO, k));
            late.push(on_face(&solid, AO, k));
            cuts.push(on_face(&cut, AO, k));
        } else {
            dress.push(on_face(&blocks, AO, k));
        }
        if k != 0 && k != GAP {
            let sky = [[-1.0, -0.2], [-0.55, 0.3], [0.0, -0.05], [0.5, 0.35], [1.0, -0.1]];
            let sky = constellation(cfg, &sky, &[[0, 1], [1, 2], [2, 3], [3, 4]], 8.0, -0.8, 0.3, 1.5);
            dress.push(on_face(&sky.translate(0.0, 0.0, FZ + 26.4), AO, k));
            dress.push(on_face(&mark(cfg, k, 3.0, -0.8, 0.3).translate(0.0, 0.0, FZ + 5.6), AO, k));
            let (cut, bed) = niche(cfg, k);
            cuts.push(in_face(&cut, AI, k));
            late.push(in_face(&bed, AI, k));
        }
        // inner face over the niches
        let z = FZ + 27.0;
        joints.push(in_face(&courses(cfg, ei - 1.6, z, ZT - 1.4, rng, 0.35, [3.5, 4.3], [5.5, 9.0]), AI, k));
        if k != 0 && k != GAP {
            dress.push(in_face(&mark(cfg, k + 1, 2.2, -0.8, 0.5).translate(0.0, 0.0, z + 3.4), AI, k));
        }
        // a slim shaft on every corner, a long crystal over it on the terrace
        let [x, y] = polar(0.0, CY, AO / C8 - 0.2, 45.0 * k as f64 + 22.5);
        let h = ZT - FZ - 3.2;
        dress.push(lathe(
            cfg,
            &[[0.0, 0.0], [1.9, 0.0], [1.9, 1.4], [1.1, 2.6], [1.1, h - 1.6], [1.9, h - 0.6], [1.9, h + 0.6], [0.0, h + 0.6]],
            x,
            y,
            FZ,
            20,
        ));
        let [x, y] = polar(0.0, CY, (AO - 1.6) / C8, 45.0 * k as f64 + 22.5);
        dress.push(crystal(cfg, x, y, ZT, 1.35, if k % 2 == 0 { 10.5 } else { 8.0 }, 0.0, 0.0, 15.0));
    }
    let cornice = union(&[
        prism8(AO - 0.2, ZT - 3.7, ZT - 2.5, Some(AO + 1.0)),
        prism8(AO + 1.0, ZT - 2.51, ZT - 1.4, None),
        prism8(AO + 1.0, ZT - 1.41, ZT, Some(AO - 0.4)),
    ]);
    let wall = union(&[prism8(AO, FZ - 0.5, ZT - 1.0, None), cornice]);
    let room = prism8(AI, FZ - 1.0, ZT + 1.0, None);
    let wall = diff(&wall, &[vec![room], joints].concat());
    let m = union(&[vec![diff(&union(&[vec![wall], dress].concat()), &cuts)], late].concat());
    // the broken face: narrow enough to leave the piers of the arcade their footing
    let m = fade(
        &m,
        polar(0.0, CY, AO, 45.0 * GAP as f64),
        [FZ, ZT],
        &|z: f64| 3.0 + 0.07 * (z - FZ),
        rng,
        [4.8, 4.8, 3.6],
        45.0,
        1.8,
        [-1.0, 0.0],
        AO - AI + 0.7,
    );
    let floor = &floor_flags(2.0 * AI, 2.0 * AI, FZ, rng, 0.6, 5.6).translate(0.0, CY, 0.0) ^ &prism8(AI - 0.4, 0.0, ZT, None);
    let mut out = vec![
        m,
        prism8(AO + 2.2, PH - 0.4, PH + 2.0, Some(AO + 1.7)),
        diff(&prism8(AO + 1.2, PH + 1.9, FZ, Some(AO + 0.7)), &[floor]),
        steps(cfg, -9.4, 9.4, -LIM + 0.1, CY - AO + 0.6, PH, FZ, 3),
        arcade(cfg, rng),
    ];
    // a star before every niche
    out.extend((1..8).filter(|&k| k != GAP).map(|k| {
        let [x, y] = polar(0.0, CY, 15.6, 45.0 * k as f64);
        star_disc(cfg, x, y, FZ, 2.9, 0.35, false, 45.0 * k as f64)
    }));
    let [x, y] = polar(0.0, CY, 16.4, 0.0);
    out.push(star_disc(cfg, x, y, FZ, 3.8, 0.35, true, 0.0));
    union(&out)
}

/// Sleeping niche k for an inner wall face: (cutter, what stands in it). x along the wall, y into it.
fn niche(cfg: &Cfg, k: usize) -> (Manifold, Manifold) {
    let (w, dep) = (15.4, AO - AI - BACK);
    let zb = FZ + 3.4;
    let cut = pointed_shape(cfg, 0.0, zb, w, 20.6, -1.0, dep, 0.0, None);
    let soft = |x: [f64; 2], y: [f64; 2], z: f64, h: f64| {
        hull(&[
            bx(x[0], x[1], y[0], y[1], z - 0.3, z + h * 0.6),
            bx(x[0] + 0.5, x[1] - 0.5, y[0] + 0.5, y[1], z + h - 0.1, z + h),
        ])
    };
    let mut m = vec![
        // surround
        &pointed_shape(cfg, 0.0, zb, w, 20.6, -0.6, 0.4, 1.2, None)
            - &pointed_shape(cfg, 0.0, zb - 2.0, w, 22.6, -3.0, 3.0, 0.0, None),
        // edge of the couch and a run of stars below it
        hull_points(
            &[-w / 2.0 - 1.2, w / 2.0 + 1.2]
                .into_iter()
                .flat_map(|x| [[0.4, -1.3], [-0.7, -0.4], [-0.7, 0.4], [0.4, 0.4]].into_iter().map(move |[y, z]| v(x, y, zb + z)))
                .collect::<Vec<_>>(),
        ),
        soft([-w / 2.0 - 0.1, w / 2.0 + 0.1], [0.5, dep + 0.2], zb, 1.7),
    ];
    m.extend([-5.4, 0.0, 5.4].map(|x| upright(&star(cfg, 1.05, 4, 0.4), -0.6, 0.3).translate(x, 0.0, FZ + 1.2)));
    // head on alternate sides
    let s = if k % 2 == 0 { 1.0 } else { -1.0 };
    let z = zb + 1.7;
    m.push(ball(cfg, s * 5.6, dep * 0.55, z + 0.3, 1.0, [1.7, 2.7, 1.0], 28));
    // blanket thrown back: whoever lay here is elsewhere
    let [a, b] = if s > 0.0 { [-w / 2.0 - 0.1, 0.6] } else { [-0.6, w / 2.0 + 0.1] };
    m.push(soft([a, b], [0.2, dep + 0.2], z - 0.2, 1.3));
    m.push(cyl_y(s * 0.8, z + 0.6, 0.95, 0.5, dep + 0.2, cfg.seg(20)));
    m.push(hull(&[cyl_y(s * 0.8, z + 0.6, 0.95, 0.5, 2.6, cfg.seg(20)), cyl_y(s * 2.7, z + 0.1, 0.75, 0.8, 1.6, cfg.seg(20))]));
    // the dream rises from the pillow
    let q = s * 5.0;
    let y = dep * 0.5;
    m.push(wisp(
        cfg,
        &[v(q, y, z + 0.6), v(q - s * 1.6, y - 0.5, z + 3.4), v(q - s * 0.2, y - 0.2, z + 6.2), v(q - s * 2.0, y, z + 8.6)],
        1.0,
        0.7,
        12,
    ));
    m.push(curl(cfg, v(q - s * 1.9, y, z + 8.0), 4.2, if s > 0.0 { 180.0 } else { 0.0 }, 0.75));
    (cut, union(&m))
}

/// Ring of pointed arches on the terrace, two to a face, with the seat of the dome in its head. The arches of the
/// broken face are gone; their piers stand.
fn arcade(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (u, w, h, z0) = (4.9, 7.4, 13.4, ZT + 1.6);
    let ring = &prism8(AA, ZT - 0.6, ZA, None) - &prism8(AA - T, ZT - 2.0, ZA + 1.0, None);
    let (mut cut, mut add) = (Vec::new(), Vec::new());
    for k in 0..8 {
        if k == GAP {
            // down to the footing, which stays as a low curb
            cut.push(on_face(&bx(-u - w / 2.0, u + w / 2.0, -2.0, T + 1.0, z0, ZA + 1.0), AA, k));
            continue;
        }
        for s in [-1.0, 1.0] {
            cut.push(on_face(&pointed_shape(cfg, s * u, z0, w, h, -3.0, T + 1.0, 0.0, None), AA, k));
            add.push(on_face(
                &(&pointed_shape(cfg, s * u, z0, w, h, -0.7, 0.4, 0.9, None)
                    - &pointed_shape(cfg, s * u, z0 - 2.0, w, h + 2.0, -3.0, 3.0, 0.0, None)),
                AA,
                k,
            ));
        }
        add.push(on_face(&upright(&star(cfg, 1.5, 4, 0.4), -0.8, 0.3).translate(0.0, 0.0, z0 + h - 0.6), AA, k));
        add.push(on_face(&upright(&star(cfg, 1.3, 4, 0.4), -0.8, 0.3).translate(-9.6, 0.0, z0 + h - 0.6), AA, k));
    }
    // moulding under the dome, broken off with the arches
    let crown = union(&[prism8(AA - 0.2, ZA - 1.9, ZA - 1.1, Some(AA + 0.6)), prism8(AA + 0.6, ZA - 1.11, ZA, None)]);
    let crown = diff(&crown, &[prism8(AA - T, ZA - 3.0, ZA + 1.0, None), cut[2 * GAP].clone()]);
    let m = union(&[vec![diff(&ring, &cut)], add, vec![crown]].concat());
    // stars let into the curb of the terrace
    let gems = (0..8).filter(|&k| k != GAP).map(|k| {
        let [x, y] = polar(0.0, CY, AO - 2.4, 45.0 * k as f64);
        crystal(cfg, x, y, ZT, 0.9, rng.uniform(4.0, 5.6), 0.0, 0.0, 15.0)
    });
    let m = union(&[vec![m], gems.collect()].concat());
    diff(&m, &[prism8(AA - T, ZA - SEAT, ZA + 0.5, Some(AA - T + SEAT + 0.5))])
}

/// Basin of mist; a full moon floats over it on a twisting stalk.
fn basin(cfg: &Cfg) -> Manifold {
    let z = FZ;
    // underside and radius of the moon
    let (zm, rm) = (z + 22.6, 5.2);
    let zc = zm + rm;
    let foot = lathe(
        cfg,
        &[
            [0.0, -0.4],
            [7.4, -0.4],
            [7.4, 0.8],
            [5.6, 2.0],
            [5.6, 2.6],
            [7.2, 4.4],
            [7.2, 5.4],
            [6.2, 5.8],
            [5.6, 4.6],
            [0.0, 4.6],
        ],
        0.0,
        CY,
        z,
        64,
    );
    let mut m = vec![
        foot,
        ball(cfg, 0.0, CY, z + 4.4, 5.4, [1.0, 1.0, 0.36], 40),
        // the stalk: a slender core that opens at 45 degrees under the moon
        lathe(
            cfg,
            &[[0.0, 4.0], [4.2, 4.0], [3.0, 6.6], [1.9, 10.0], [1.35, 15.0], [1.35, 20.0], [3.7, 22.9], [3.4, 24.2], [0.0, 24.2]],
            0.0,
            CY,
            z,
            32,
        ),
    ];
    // three ribbons wind up round it and close about the moon
    for k in 0..3 {
        let p = |a: f64, r: f64, h: f64| up(polar(0.0, CY, r, 120.0 * k as f64 + a), z + h);
        let pts = [
            p(0.0, 4.6, 5.2),
            p(60.0, 3.2, 8.4),
            p(130.0, 2.1, 12.4),
            p(200.0, 1.7, 16.6),
            p(260.0, 2.6, 20.6),
            p(310.0, 4.5, 23.8),
            p(350.0, 5.4, 27.0),
        ];
        m.push(wisp(cfg, &pts, 1.25, 0.7, 14));
        let c = polar(0.0, CY, 4.4, 120.0 * k as f64 + 60.0);
        m.push(curl(cfg, up(c, z + 5.2), 3.8, 120.0 * k as f64 - 30.0, 0.8));
    }
    let moon = ball(cfg, 0.0, CY, zc, rm, [1.0; 3], 64);
    // shallow seas and craters
    let sea = [
        [20.0, 25.0, 1.9],
        [-30.0, 5.0, 2.4],
        [65.0, -8.0, 1.5],
        [115.0, 30.0, 2.2],
        [165.0, 0.0, 2.5],
        [-95.0, 32.0, 2.0],
        [-140.0, -4.0, 1.6],
        [-15.0, 58.0, 1.7],
    ]
    .map(|[a, e, r]: [f64; 3]| {
        let (s, c) = e.to_radians().sin_cos();
        let q = rm + r * 0.72;
        let [x, y] = polar(0.0, CY, q * c, a);
        ball(cfg, x, y, zc + q * s, r, [1.0; 3], 28)
    });
    m.push(diff(&moon, &sea));
    // eight stars round the bowl
    m.extend((0..8).map(|k| {
        turn(&upright(&star(cfg, 1.0, 4, 0.4), -7.75, -6.6).translate(0.0, 0.0, z + 4.9), 0.0, CY, 45.0 * k as f64 + 22.5)
    }));
    union(&m)
}

/// Ribbons that carry the stones of the broken face away, and scrolls of mist round the temple.
fn mists(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut m = vec![
        drift(
            cfg,
            &[v(10.0, -28.6, 14.0), v(6.4, -31.6, 20.0), v(0.6, -33.0, 26.6), v(-5.0, -33.4, 33.0)],
            rng,
            Drift { n: 4, size: [5.0, 2.8], r: 1.1, end: 5.6, ang: 0.0 },
        ),
        drift(
            cfg,
            &[v(-10.0, -28.8, 22.0), v(-5.6, -31.0, 29.6), v(0.4, -31.0, 37.0), v(5.4, -29.0, 44.0), v(3.0, -27.0, 51.0)],
            rng,
            Drift { n: 5, size: [4.8, 2.6], r: 1.1, end: 5.0, ang: 180.0 },
        ),
        drift(
            cfg,
            &[v(1.0, -30.6, 4.4), v(4.4, -36.6, 7.6), v(1.4, -42.0, 13.0), v(-3.4, -43.4, 20.0)],
            rng,
            Drift { n: 4, size: [5.0, 2.8], r: 1.1, end: 6.0, ang: 180.0 },
        ),
    ];
    // built at the front, turned to the broken face
    m = m.iter().map(|q| turn(q, 0.0, CY, 45.0 * GAP as f64)).collect();
    m.extend([
        curl(cfg, v(-34.6, -25.0, PH + 1.0), 9.0, 90.0, 1.1),
        curl(cfg, v(34.8, -25.4, PH + 0.8), 8.0, 90.0, 1.05),
        curl(cfg, v(-27.0, 35.4, PH + 1.0), 8.0, 180.0, 1.05),
        curl(cfg, v(-35.4, 26.0, PH + 0.8), 6.4, -90.0, 0.95),
        curl(cfg, v(34.0, 27.0, PH + 1.8), 8.4, 90.0, 1.1),
        curl(cfg, v(-17.0, -36.0, PH + 0.4), 6.0, 180.0, 0.9),
        curl(cfg, v(17.0, -36.2, PH + 0.4), 5.6, 0.0, 0.9),
    ]);
    m
}

/// Lift-off dome of eight slated sides, pierced by lancets and stars and open at the top. Steep at the foot, 45 degrees
/// above, so that it prints standing on its seat.
fn dome(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (over, h, n, t) = (1.4, 31.6, 11, cfg.pick(2.6, 2.9));
    let z = ZA + over;
    // quarter arc of radius rho up to 45 degrees, then straight; apothem at the height q * h
    let (rf, rho) = (AA + over, 30.0);
    let k45 = rho * (PI / 4.0).sin();
    let gx = |q: f64| {
        let a = q * h;
        if a <= k45 { rf - rho + (rho * rho - a * a).sqrt() } else { rf - rho + k45 - (a - k45) }
    };
    let lap = cfg.pick(0.75, 0.95);
    let (line, quads) = rows(cfg, &gx, h, n, lap);
    let ring = |p: &[[f64; 2]], z: f64| {
        revolve(&section(&p.iter().map(|&[a, b]| [a / C8, b]).collect::<Vec<_>>()), 8).rotate(0.0, 0.0, 22.5).translate(0.0, CY, z)
    };
    let outline = [
        vec![[0.0, 0.0], [AA, 0.0], [rf + lap, over + lap], [rf + lap, over + lap + cfg.pick(0.5, 0.7)]],
        line[2..].iter().map(|&[a, b]| [a, b + over]).collect(),
        vec![[gx(1.0), h + over], [0.0, h + over]],
    ]
    .concat();
    let a0 = AA - T - CLEAR;
    let body = union(&[
        ring(&outline, ZA),
        ring(&[[0.0, -3.0], [a0, -3.0], [a0, -SEAT], [a0 + SEAT, 0.02], [0.0, 0.02]], ZA),
        // collar of the opening
        ring(&[[0.0, h - 2.2], [gx(1.0) - 0.2, h - 2.2], [gx(1.0) + 1.4, h - 0.4], [gx(1.0) + 1.4, h + 1.4], [0.0, h + 1.4]], z),
    ]);
    // slate joints
    let gw = cfg.pick(0.17, 0.28);
    let mut cut = Vec::new();
    for (k, quad) in quads.iter().enumerate() {
        let q = quad.iter().map(|[p, w]| [-p, w + z]).collect::<Vec<_>>();
        let l = 2.0 * gx((k + 1) as f64 / n as f64) * T8;
        for f in 0..8 {
            let mut u = -l / 2.0 + 1.3 + rng.uniform(0.0, 2.4);
            while u < l / 2.0 - 1.3 {
                cut.push(turn(&prism(&q, u - gw, u + gw), 0.0, CY, 45.0 * f as f64));
                u += rng.uniform(3.6, 5.4);
            }
        }
    }
    // hollow, open at the top
    let wall = a0 - 2.0;
    let top = gx(1.0) - t;
    let hollow = [
        vec![[0.0, -5.0], [wall, -5.0]],
        linspace(0.0, 1.0, 22).map(|q| [(gx(q) - t).min(wall), h * q + over]).collect(),
        vec![[top, h + 9.0], [0.0, h + 9.0]],
    ]
    .concat();
    cut.push(ring(&hollow, ZA));
    // two lancets and a star on every side
    for f in 0..8 {
        for s in [-1.0, 1.0] {
            cut.push(turn(&pointed_shape(cfg, s * 4.7, z + 4.4, 4.8, 11.0, -40.0, -14.0, 0.0, None), 0.0, CY, 45.0 * f as f64));
        }
        cut.push(turn(&upright(&star(cfg, 3.3, 8, 0.45), -30.0, -8.0).translate(0.0, 0.0, z + 21.8), 0.0, CY, 45.0 * f as f64));
    }
    let mut out = vec![diff(&body, &cut)];
    // ribs on the hips, crystals at their feet and round the opening
    let r = cfg.pick(0.75, 0.85);
    for f in 0..8 {
        let ang = 45.0 * f as f64 + 22.5;
        let p = linspace(0.0, 1.0, 15)
            .map(|q| up(polar(0.0, CY, (gx(q) + lap * 0.75) / C8, ang), z + h * q))
            .map(|V3([x, y, a])| ball(cfg, x, y, a, r, [1.0; 3], 12))
            .collect::<Vec<_>>();
        out.extend(p.windows(2).map(hull));
        let [x, y] = polar(0.0, CY, rf / C8 - 0.9, ang);
        out.push(crystal(cfg, x, y, z + 1.0, 1.05, 7.0, 0.0, 0.0, 0.0));
        let [x, y] = polar(0.0, CY, (gx(1.0) - 0.4) / C8, ang);
        out.push(if f % 2 == 0 {
            crystal(cfg, x, y, z + h + 1.3, 0.95, 6.4, 0.0, 0.0, 15.0)
        } else {
            star_finial(cfg, x, y, z + h + 1.3, 1.6, 1.0)
        });
    }
    // a ribbon of mist leaves the slope over the broken face
    let slope = |q: f64| v(0.0, 1.4 - gx(q), z + h * q);
    let [a, b] = [slope(0.56), slope(0.66)];
    let ribbon = drift(
        cfg,
        &[v(4.6, a[1], a[2]), v(3.4, b[1] - 3.4, b[2]), v(-0.6, b[1] - 5.4, b[2] + 4.4), v(-4.0, b[1] - 3.4, b[2] + 9.6)],
        rng,
        Drift { n: 4, size: [4.0, 2.4], r: 1.0, end: 5.0, ang: 0.0 },
    );
    out.push(turn(&ribbon, 0.0, CY, 45.0 * GAP as f64));
    union(&out)
}
