//! ruin_burned_shop
use crate::geom::{V3, linspace, v};
use crate::kits::ruin::{
    Hole, PH, STOREY, beam, block, course, creeper, flags, halfspace_cut, mound, paving_plate, pits_spalls, rubble, tuft, wall,
};
use crate::kits::ruin_props::{FIT, H, LIP, ZF, ZT, barrel, jar, pebbles, place, wooden_crate};
use crate::kits::village::{T, arange, bx, cyl, diff, prism, relief_slab, rod, sphere, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// half width, half depth, centre in y (outer faces)
const SW: f64 = 22.0;
/// half width, half depth, centre in y (outer faces)
const SD: f64 = 20.0;
/// half width, half depth, centre in y (outer faces)
const SY: f64 = 2.4;
/// front and back outer faces
const SYF: f64 = SY - SD;
/// front and back outer faces
const SYB: f64 = SY + SD;
/// cellar hatch centre
const HX: f64 = -12.4;
/// cellar hatch centre
const HY: f64 = 13.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2621;
    let mut rng = Rng::new(seed);
    Ok(Built {
        pieces: vec![("base", shop_base(cfg, &mut rng)), ("ash", shop_ash(cfg, &mut rng)), ("roof", shop_roof(cfg, &mut rng))],
        info: Vec::new(),
    })
}

/// Hanging sign over the street: iron bracket out of the front wall, board in the YZ plane on two
/// hangers, a bottle in relief on both sides, one corner burned away.
fn sign(cfg: &Cfg) -> Manifold {
    let (x, z, y0) = (-2.0, 34.2, SYF + 0.3);
    let r = cfg.pick(0.6, 0.8);
    let yc = SYF - 3.9;
    let p = cfg.pick(0.4, 0.5);
    let mut parts = vec![
        rod(v(x, y0, z), v(x, SYF - 7.0, z), r, 12),
        sphere(r + 0.3, 12).translate(x, SYF - 7.0, z),
        rod(v(x, y0, z - 4.4), v(x, SYF - 3.6, z), r, 12),
        bx(x - 1.2, x + 1.2, SYF - 0.7, SYF + 0.3, z - 6.0, z + 1.6),
    ];
    parts.extend([-1.9, 1.9].into_iter().map(|d| rod(v(x, yc + d, z), v(x, yc + d, z - 3.6), r, 12)));
    let bt = cfg.pick(0.6, 0.7);
    let board = bx(x - bt, x + bt, yc - 2.9, yc + 2.9, z - 10.2, z - 2.8);
    let bottle = vec![[-1.5, 0.0], [1.5, 0.0], [1.5, 2.6], [0.6, 3.6], [0.6, 5.2], [-0.6, 5.2], [-0.6, 3.6], [-1.5, 2.6]];
    let board = union(&[
        board.clone(),
        prism(&bottle.iter().copied().map(|[a, b]| [yc + a, z - 9.4 + b]).collect::<Vec<_>>(), x - bt - p, x + bt + p),
    ]);
    let board = diff(&board, &[halfspace_cut(v(x, yc - 1.8, z - 9.6), v(0.0, -1.0, -0.9), 20.0)]);
    union(&[parts, vec![board]].concat())
}

fn shop_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let c = course(cfg);
    let n = (STOREY / c).round_ties_even() as i64;
    let zf = ZF;
    let mut parts = vec![
        paving_plate(cfg, H, H, rng, 6.4),
        flags(cfg, -SW + 1.0, SW - 1.0, SYF + 1.0, SYB - 1.0, PH - 0.5, zf, rng, 5.8, 0.12, 0.35, None),
    ];
    let door = Hole { u: -12.0, z0: zf, w: 15.0, h: 30.0, door: true, ..Default::default() };
    let show = Hole { u: 9.0, z0: 13.0, w: 15.0, h: 14.6, ..Default::default() };
    let front = wall(
        cfg,
        2.0 * SW,
        PH,
        n,
        rng,
        &[[-22.0, ZT], [13.5, ZT], [14.5, 34.0], [18.0, 31.0], [22.0, 24.0]],
        &[door, show],
        0,
        2.4,
        2.4,
        &[
            vec![[1.2, 28.0], [-0.4, 31.0], [0.6, 34.5], [-1.0, 38.0]],
            vec![[2.6, 12.0], [0.2, 8.6], [1.2, 5.4], [-1.0, 2.0]],
            vec![[16.0, 12.0], [18.4, 9.0], [17.2, 5.0], [19.4, 2.0]],
        ],
        true,
    );
    let back = wall(
        cfg,
        2.0 * SW,
        PH,
        n,
        rng,
        &[[-22.0, ZT], [22.0, ZT]],
        &[Hole { u: 3.0, z0: 14.0, w: 6.6, h: 13.0, arch: true, ..Default::default() }],
        1,
        2.4,
        2.4,
        &[vec![[3.4, 38.0], [4.6, 34.0], [2.8, 29.0]], vec![[-12.0, 38.0], [-10.6, 30.0], [-13.0, 24.0], [-11.4, 16.0]]],
        true,
    );
    let left = wall(
        cfg,
        2.0 * SD,
        PH,
        n,
        rng,
        &[[-20.0, ZT], [-15.0, ZT], [-10.0, 33.0], [-3.0, 27.0], [5.0, 26.0], [10.0, 30.0], [15.0, ZT], [20.0, ZT]],
        &[Hole { u: 8.6, z0: 13.0, w: 6.0, h: 11.0, arch: true, ..Default::default() }],
        2,
        2.4,
        2.4,
        &[vec![[-4.0, 27.0], [-5.4, 21.0], [-3.0, 15.0], [-4.4, 8.0]]],
        true,
    );
    let ng = n + (14.4 / c).round_ties_even() as i64;
    let right = wall(
        cfg,
        2.0 * SD,
        PH,
        ng,
        rng,
        &[
            [-20.0, 24.0],
            [-15.0, 28.0],
            [-11.0, 33.0],
            [-7.0, 41.0],
            [-3.0, 50.0],
            [1.0, 53.0],
            [6.0, 50.0],
            [12.0, 44.0],
            [17.0, 39.5],
            [20.0, ZT],
        ],
        &[
            Hole { u: 2.0, z0: 36.5, w: 5.0, h: 8.0, arch: true, ..Default::default() },
            Hole { u: -8.0, z0: 13.0, w: 6.0, h: 12.0, arch: true, ..Default::default() },
        ],
        1,
        2.4,
        2.4,
        &[vec![[9.4, 45.0], [10.8, 40.0], [8.8, 33.0], [10.6, 27.0], [9.2, 20.0]]],
        true,
    );
    parts.extend([
        place(&front, "front", 0.0, SYF),
        place(&back, "back", 0.0, SYB),
        place(&left, "left", -SW, SY),
        place(&right, "right", SW, SY),
    ]);
    // shop window: stall sill, and boards nailed across, charred through on one side
    parts.push(bx(0.0, 18.0, SYF - 1.8, SYF + 0.3, 11.2, 13.0));
    let bw = cfg.pick(0.9, 1.1);
    for [z, xa, xb, a] in [[16.2, 0.6, 17.4, 4.0], [21.6, 0.6, 9.6, -7.0], [24.6, 6.4, 17.6, 9.0]] {
        let l = xb - xa;
        let bd = bx(-l / 2.0, l / 2.0, -bw, 0.3, -1.25, 1.25);
        let bd = diff(
            &bd,
            &[[-1.0, 0.4], [1.0, -0.6]]
                .into_iter()
                .map(|[s, q]| halfspace_cut(v(s * l / 2.0 - s * 0.7, 0.0, 0.0), v(s, 0.0, q), 20.0))
                .collect::<Vec<_>>(),
        );
        parts.push(bd.rotate(0.0, -a, 0.0).translate((xa + xb) / 2.0, SYF - 0.55, z));
    }
    parts.push(sign(cfg));
    // door jamb hinge stubs and the burned door lying inside the entrance
    let dl = diff(
        &bx(-5.6, 5.6, -9.4, 9.4, -0.5, 1.2),
        &[
            arange(-3.4, 4.0, 2.25)
                .into_iter()
                .map(|x| bx(x - cfg.pick(0.18, 0.28), x + cfg.pick(0.18, 0.28), -10.0, 10.0, 0.75, 2.0))
                .collect::<Vec<_>>(),
            vec![halfspace_cut(v(3.0, 8.0, 0.0), v(1.0, 0.8, 0.2), 30.0), sphere(2.4, 20).translate(-5.4, 1.5, 0.6)],
        ]
        .concat(),
    );
    let dl = union(
        &[vec![dl.clone()], [-6.4, 5.4].into_iter().map(|y| bx(-5.0, 4.4, y - 0.8, y + 0.8, 0.5, 1.6)).collect::<Vec<_>>()]
            .concat(),
    );
    parts.push(dl.rotate(0.0, 0.0, 7.0).translate(-12.0, -4.2, zf - 0.1));
    // shelves on the back wall, right half: uprights, two boards, one hanging broken, jars
    let yb = SYB - T + 0.1;
    let yf = yb - 4.4;
    let (ut, bt) = (cfg.pick(1.2, 1.6), cfg.pick(1.0, 1.6));
    for [x, h] in [[3.0, 24.0], [11.0, 19.0], [18.4, 26.0]] {
        let up = bx(x - ut / 2.0, x + ut / 2.0, yf, yb, zf - 0.8, zf + h);
        parts.push(diff(&up, &[halfspace_cut(v(x, yf + 1.0, zf + h - 1.0), v(0.3, -1.0, 1.0), 20.0)]));
    }
    parts.extend([
        bx(3.0, 18.4, yf, yb, zf + 6.0, zf + 6.0 + bt),
        bx(11.0, 18.4, yf, yb, zf + 13.4, zf + 13.4 + bt),
        bx(3.0, 7.4, yf, yb, zf + 13.4, zf + 13.4 + bt),
    ]);
    parts.push(beam(cfg, v(6.0, yf + 1.9, zf + 14.0), v(10.6, yf + 1.9, zf + 7.0), 3.6, rng, [true, true], false, Some(bt), 0.0));
    for [x, z, r, h, br] in [
        [5.2, 7.0, 1.4, 4.0, 0.0],
        [8.6, 7.0, 1.2, 3.0, 1.0],
        [13.0, 7.0, 1.5, 4.4, 0.0],
        [16.2, 7.0, 1.2, 3.4, 0.0],
        [13.2, 14.4, 1.2, 3.6, 1.0],
        [16.0, 14.4, 1.4, 4.2, 0.0],
        [4.9, 14.4, 1.2, 3.4, 0.0],
    ] {
        parts.push(jar(cfg, x, yf + 2.2, zf + z + bt - 1.0, r, h, br, rng));
    }
    // counter with a burned bite
    let ct = union(&[
        bx(4.6, 8.8, -11.0, 8.0, zf - 0.8, zf + 9.0),
        bx(4.0, 9.4, -11.6, 8.6, zf + 9.0, zf + 10.4),
        bx(4.2, 9.2, -11.4, 8.4, zf - 0.8, zf + 1.3),
    ]);
    let g = cfg.pick(0.18, 0.28);
    let ct = diff(
        &ct,
        &[
            [-1.0, 1.0]
                .into_iter()
                .flat_map(|s| {
                    arange(-8.6, 8.0, cfg.pick(2.4, 4.0)).into_iter().map(move |y| {
                        bx(
                            if s < 0.0 { 4.4 } else { 8.8 - 0.35 },
                            if s < 0.0 { 4.6 + 0.35 } else { 9.0 },
                            y - g,
                            y + g,
                            zf + 1.3,
                            zf + 9.0,
                        )
                    })
                })
                .collect::<Vec<_>>(),
            vec![
                sphere(1.0, 24).scale(4.2, 3.6, 4.6).translate(4.0, 1.4, zf + 10.6),
                sphere(2.0, 20).translate(9.6, 8.6, zf + 10.0),
            ],
        ]
        .concat(),
    );
    parts.extend([ct, jar(cfg, 6.6, -8.4, zf + 10.4, 1.3, 3.4, 0.0, rng), jar(cfg, 7.4, 5.6, zf + 10.4, 1.2, 3.0, 1.0, rng)]);
    // behind the counter: barrel stubs, crate, fallen rafter; ash drifts and debris
    parts.extend([
        barrel(cfg, 16.6, -11.6, zf, 2.4, 6.0, true),
        barrel(cfg, 13.0, -13.6, zf, 2.0, 5.0, false),
        wooden_crate(cfg, 16.8, 2.0, zf, 20.0, 4.2),
        beam(cfg, v(17.8, 10.4, zf + 0.9), v(10.6, -9.4, zf + 11.2), 2.0, rng, [true, true], true, None, 0.0),
        beam(cfg, v(-18.0, -13.4, zf + 0.8), v(-19.0, 4.0, 15.0), 2.0, rng, [true, true], true, None, 0.0),
    ]);
    parts.push(rubble(cfg, &mound(13.8, -5.5, 3.6, 5.0, 1.5), [9.6, 18.0, -11.0, 0.0], rng, 6, [1.3, 2.0], zf, &[], 0.15, &[]));
    parts.push(rubble(cfg, &mound(-1.0, 17.0, 5.0, 4.0, 1.8), [-4.6, 3.6, 12.0, 20.0], rng, 7, [1.3, 2.2], zf, &[], 0.15, &[]));
    // cellar hatch: kerb, plank leaf with straps and a ring, under the ash heap
    let hs = 5.0;
    let kerb = bx(HX - hs, HX + hs, HY - hs, HY + hs, zf - 0.7, zf + 0.7);
    let kerb = diff(
        &kerb,
        &[vec![bx(HX - hs + 1.2, HX + hs - 1.2, HY - hs + 1.2, HY + hs - 1.2, zf + 0.1, zf + 2.0)], {
            let mut list = Vec::new();
            for x in arange(HX - 2.0, HX + 2.5, 2.0) {
                if !cfg.fdm {
                    list.push(bx(x - g, x + g, HY - hs + 1.2, HY + hs - 1.2, zf - 0.3, zf + 1.0));
                }
            }
            list
        }]
        .concat(),
    );
    let ring = diff(
        &cyl(0.0, 0.0, 0.0, cfg.pick(1.5, 1.8), 0.9, cfg.seg(32)),
        &[cyl(0.0, 0.0, -1.0, cfg.pick(0.7, 0.6), 3.0, cfg.seg(24))],
    )
    .translate(HX + 1.0, HY - 1.4, zf);
    parts.extend([kerb, ring]);
    parts.extend([HY + 2.4].into_iter().map(|y| bx(HX - 3.8, HX + 3.8, y - 0.6, y + 0.6, zf - 0.1, zf + 0.6)));
    // street side: rubble under the broken corner, weeds, a creeper on the back
    parts.push(rubble(
        cfg,
        &mound(21.4, -20.4, 7.0, 5.5, 3.6),
        [13.0, 25.2, -25.2, -17.4],
        rng,
        cfg.choose(11, 8) as usize,
        [2.0, 3.2],
        2.0,
        &[],
        0.35,
        &[],
    ));
    parts.push(rubble(
        cfg,
        &mound(-24.4, 2.0, 3.2, 8.0, 2.4),
        [-25.2, -21.8, -7.0, 10.0],
        rng,
        cfg.choose(6, 3) as usize,
        [1.6, 2.4],
        2.0,
        &[],
        0.35,
        &[],
    ));
    parts.extend(pebbles(
        cfg,
        &[[-20.0, -23.0], [4.0, -21.6], [9.0, -23.4], [24.0, 6.0], [24.0, 15.0], [-6.0, 24.2], [12.0, 24.2], [-16.0, -20.4]],
        rng,
        [1.2, 2.0],
        PH,
    ));
    parts.extend([
        place(
            &creeper(cfg, &[[-16.0, 2.0], [-17.0, 8.0], [-15.0, 14.0], [-17.0, 20.0], [-15.6, 26.0]], rng, None, None, 1.7),
            "back",
            0.0,
            SYB,
        ),
        place(&creeper(cfg, &[[12.6, 2.0], [13.6, 8.0], [12.0, 14.0]], rng, None, None, 1.7), "right", SW, SY),
    ]);
    parts.extend(
        [[-23.8, -14.0], [2.0, 24.0], [24.0, -3.0], [-8.0, -23.6], [24.0, 21.0]]
            .into_iter()
            .map(|[x, y]| tuft(cfg, x, y, PH, rng, 2.8, None)),
    );
    let m = &union(&parts) ^ &bx(-H, H, -H, H, 0.0, 90.0);
    let pp = (0..8).map(|_| v(rng.uniform(-3.0, 18.0), SYF - 0.1, rng.uniform(29.0, 36.0))).collect::<Vec<_>>();
    diff(&m, &pits_spalls(cfg, &pp, &[v(-19.4, SYF, 34.4), v(-4.6, SYF, 12.0), v(1.4, SYF, 27.4)], rng, 1.0))
}

/// Lift-off ash heap: a flat-bottomed drift with charred timber ends and nails, hollowed to clear the
/// hatch kerb and ring.
fn shop_ash(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zf = ZF;
    let (x0, x1, y0, y1) = (HX - 6.9, HX + 7.2, HY - 7.4, HY + 6.7);
    let st = if cfg.draft { 1.2 } else { 0.45 };
    let (xs, ys) = (
        linspace(x0, x1, (((x1 - x0) / st) as i64 + 1) as usize).collect::<Vec<_>>(),
        linspace(y0, y1, (((y1 - y0) / st) as i64 + 1) as usize).collect::<Vec<_>>(),
    );
    let m = relief_slab(&xs, &ys, zf, |x, y| {
        let q: f64 = ((x - HX) / 7.6).powi(4) + ((y - HY) / 7.6).powi(4);
        let g: f64 = 1.4
            + 4.0 * (1.0 - q).clamp(0.0, 1.0).powf(0.7) * (0.75 + 0.25 * (x * 0.55 + 1.0).sin() * (y * 0.6).cos())
            + 0.22 * (x * 2.1 + y.sin()).sin() * (y * 1.9).sin();
        zf + g.max(1.0)
    });
    let outline = cyl(0.0, 0.0, zf, 1.0, 20.0, cfg.seg(64)).scale(8.6, 8.6, 1.0).translate(HX, HY, 0.0);
    let m = &m ^ &outline;
    let mut parts = vec![
        m,
        beam(cfg, v(HX - 4.5, HY - 3.0, zf + 2.6), v(HX + 3.6, HY + 2.4, zf + 7.6), 1.8, rng, [true, true], false, None, 0.0),
        beam(cfg, v(HX + 4.0, HY - 3.4, zf + 2.4), v(HX - 2.0, HY + 4.0, zf + 6.6), 1.7, rng, [true, true], false, None, 0.0),
    ];
    parts.extend(
        [v(-3.0, 3.4, 1.8), v(3.8, 1.6, 1.6), v(0.6, -4.2, 2.0), v(-4.6, -0.6, 1.5)]
            .into_iter()
            .map(|V3([a, b, s])| block(cfg, HX + a, HY + b, zf + 3.6, s, rng, 25.0)),
    );
    diff(&(&union(&parts) ^ &bx(x0, x1, y0, y1, zf, 60.0)), &[bx(HX - 5.4, HX + 5.4, HY - 5.4, HY + 5.4, zf - 1.0, zf + 1.3)])
}

/// Charred roof frame, 45 degrees, standing on its ties and lips (one plane).
fn shop_roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let w = cfg.pick(2.2, 2.6);
    let zl = ZT - LIP + 0.4;
    // inner lip faces (clear of the opening frames)
    let (yi0, yi1) = (SYF + T + FIT + 0.5, SYB - T - FIT - 0.5);
    let (xa, xb) = (-SW + T + FIT + 0.5, SW - T - FIT - 0.9);
    // plate centre to the ridge, horizontally
    let run = SD - 1.2;
    let ze = ZT + 1.2;
    let zr = ze + run;
    let (front, back) = (SY - run, SY + run);
    let mut parts = Vec::new();
    // wall plates with their lips
    parts.extend([
        bx(-SW + 0.6, 12.4, SYF + 0.3, yi0 + 1.8, ZT, ZT + w),
        bx(xa, 12.4, yi0, yi0 + 1.8, zl, ZT + w),
        bx(-SW + 0.6, xb, yi1 - 1.8, SYB - 0.3, ZT, ZT + w),
        bx(xa, xb, yi1 - 1.8, yi1, zl, ZT + w),
    ]);
    let xs = [xa + w / 2.0, -6.6, 5.6, xb - w / 2.0];
    for (i, x) in xs.into_iter().enumerate() {
        let y0 = if i < 3 { yi0 } else { -3.0 };
        let mut tie = bx(x - w / 2.0, x + w / 2.0, y0, yi1, zl, ZT + 0.6);
        if i == 3 && !cfg.fdm {
            tie = diff(&tie, &[halfspace_cut(v(x, -2.0, ZT - 1.0), v(0.3, -1.0, 0.2), 20.0)]);
        }
        parts.push(tie);
        // rafters
        parts.push(beam(cfg, v(x, back + 1.4, ze - 1.4), v(x, SY, zr), w, rng, [false, false], true, None, 0.0));
        if matches!(i, 0 | 2) {
            parts.push(beam(cfg, v(x, front - 1.4, ze - 1.4), v(x, SY, zr), w, rng, [false, false], true, None, 0.0));
        } else if i == 1 {
            parts.push(beam(
                cfg,
                v(x, front - 1.4, ze - 1.4),
                v(x, front + 8.6, ze + 8.6),
                w,
                rng,
                [false, true],
                true,
                None,
                0.0,
            ));
        }
        if matches!(i, 0 | 2) {
            // king post
            parts.push(bx(x - w / 2.0, x + w / 2.0, SY - w / 2.0, SY + w / 2.0, zl, zr));
        } else if i == 3 {
            // queen post
            parts.push(bx(x - w / 2.0, x + w / 2.0, SY + 4.0, SY + 4.0 + w, zl, zr - 5.0));
        } else {
            parts.push(bx(x - w / 2.0, x + w / 2.0, SY + 3.0, SY + 3.0 + w, zl, zr - 4.0));
        }
    }
    // treenail heads at the joints of ties, posts and rafters
    for (i, x) in xs.into_iter().enumerate() {
        for y in if matches!(i, 0 | 2) { vec![yi0 + 2.6, SY, yi1 - 2.6] } else { vec![yi1 - 2.6] } {
            parts.push(cyl(0.0, 0.0, 0.0, 0.7, w + 0.9, cfg.seg(28)).rotate(0.0, 90.0, 0.0).translate(
                x - w / 2.0 - 0.45,
                y,
                ZT - 0.9,
            ));
        }
    }
    // ridge
    parts.push(beam(cfg, v(xa, SY, zr - 0.2), v(xb, SY, zr - 0.2), w, rng, [false, false], true, None, 0.0));
    let pf = run * 0.48;
    parts.extend([
        beam(cfg, v(xa, back - pf, ze + pf), v(xb, back - pf, ze + pf), 1.8, rng, [false, false], true, None, 0.0),
        beam(cfg, v(xa, front + pf, ze + pf), v(-1.2, front + pf - 0.6, ze + pf - 0.6), 1.8, rng, [false, true], true, None, 0.0),
    ]);
    let slope = |rows: &[V3], back_side: bool, rng: &mut Rng| {
        let mut out = Vec::new();
        let t = cfg.pick(1.0, 2.0);
        for V3([s0, a, b]) in rows.iter().copied() {
            let m = bx(a, b, s0, s0 + 4.0, w / 2.0 - 0.35, w / 2.0 + t);
            let m = union(&[m.clone(), bx(a, b, s0, s0 + 1.4, w / 2.0, w / 2.0 + t + 0.5)]);
            let js = {
                let mut list = Vec::new();
                for x in arange(a + rng.uniform(2.2, 3.0), b - 2.2, cfg.pick(2.7, 4.0)) {
                    if (x - xa).abs().min((x - xb).abs()) > 1.3 {
                        list.push(bx(
                            x - cfg.pick(0.18, 0.28),
                            x + cfg.pick(0.18, 0.28),
                            s0 - 1.0,
                            s0 + 5.0,
                            w / 2.0 + t - 0.35,
                            9.0,
                        ));
                    }
                }
                list
            };
            out.push(diff(
                &m,
                &[
                    js,
                    [[a + 0.7, -1.0], [b - 0.7, 1.0]]
                        .into_iter()
                        .map(|[e, sg]| {
                            halfspace_cut(v(e, s0 + 2.0, 0.0), v(sg, rng.uniform(-0.6, 0.6) * cfg.pick(1.0, 0.4), 0.0), 60.0)
                        })
                        .collect::<Vec<_>>(),
                ]
                .concat(),
            ));
        }
        let g = (&union(&out) ^ &bx(xa, xb, -9.0, 60.0, -9.0, 9.0)).rotate(45.0, 0.0, 0.0).translate(0.0, front, ze);
        return if back_side { g.mirror([0.0, 1.0, 0.0]).translate(0.0, 2.0 * SY, 0.0) } else { g };
    };
    parts.push(slope(&[v(0.4, xa - 2.0, -4.0), v(4.0, xa - 2.0, -5.6), v(7.6, xa - 2.0, -8.8)], false, rng));
    parts.push(slope(
        &[
            v(0.4, -3.6, xb + 2.0),
            v(4.0, 0.0, xb + 2.0),
            v(7.6, 3.0, 16.6),
            v(11.2, 4.0, 13.0),
            v(14.8, xa - 2.0, -13.0),
            v(18.4, xa - 2.0, -14.5),
        ],
        true,
        rng,
    ));
    let m = union(&parts);
    // trim the tails square to the wall tops, clear the walls
    let trim = vec![
        bx(-60.0, 60.0, SYF - 9.0, yi0, 0.0, ZT),
        bx(-60.0, 60.0, yi1, SYB + 9.0, 0.0, ZT),
        bx(-60.0, xa, -60.0, 60.0, 0.0, ZT),
        bx(-60.0, 60.0, -60.0, 60.0, 0.0, zl),
    ];
    &diff(&m, &trim) ^ &bx(-H, xb, SYF - 3.6, 25.0, 0.0, 90.0)
}
