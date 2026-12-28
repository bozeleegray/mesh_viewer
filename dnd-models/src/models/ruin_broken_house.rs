//! ruin_broken_house
use crate::geom::{V3, linspace, v};
use crate::kits::ruin::{
    Hole, PH, STOREY, beam, block, column_stump, course, creeper, drum, flags, halfspace_cut, mound, paving_plate, pits_spalls,
    rubble, tuft, wall,
};
use crate::kits::ruin_props::{FIT, H, LIP, SLAB, ZF, ZT, arch_poly, campfire, pebbles, place, wooden_crate};
use crate::kits::village::{T, arange, bx, cyl, diff, hull, prism, relief_slab, rod, sphere, union};
use crate::kits::village_masonry::ashlar_texture;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// half width of the house (outer face)
const W: f64 = 22.0;
/// chimney breast: inner wall face, y range, depth
const BY0: f64 = -3.0;
/// chimney breast: inner wall face, y range, depth
const BY1: f64 = 9.0;
/// chimney breast: inner wall face, y range, depth
const BX: f64 = -W + T;
/// chimney breast: inner wall face, y range, depth
const BD: f64 = 3.4;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2620;
    let mut rng = Rng::new(seed);
    Ok(Built { pieces: vec![("base", house_base(cfg, &mut rng)), ("upper", house_upper(cfg, &mut rng))], info: Vec::new() })
}

/// Hearth opening cutter in the chimney breast (opens toward +X), arch-headed.
fn hearth(z: f64, h: f64) -> Manifold {
    let ym = (BY0 + BY1) / 2.0;
    prism(&arch_poly(7.4, h, 14).into_iter().map(|[a, b]| [ym + a, z + b]).collect::<Vec<_>>(), BX + 0.9, BX + BD + 1.0)
}

fn breast(cfg: &Cfg, z0: f64, z1: f64, zh: f64) -> Manifold {
    let ym = (BY0 + BY1) / 2.0;
    let m = bx(BX - 0.3, BX + BD, BY0, BY1, z0, z1);
    let c = course(cfg);
    let g = cfg.pick(0.35, 0.55);
    let mut js = arange(z0 + c, z1 - 1.0, c)
        .into_iter()
        .map(|z| bx(BX - 0.2, BX + BD + 1.0, BY0 - 1.0, BY1 + 1.0, z - g / 2.0, z + g / 2.0))
        .collect::<Vec<_>>();
    js.extend((0..(if cfg.fdm { 0 } else { ((z1 - z0) / c) as i64 + 1 })).flat_map(|i| {
        (if i % 2 != 0 { [ym - 2.6, ym + 3.0].to_vec() } else { vec![ym + 0.3] })
            .into_iter()
            .map(move |y| bx(BX - 0.2, BX + BD + 1.0, y - g / 2.0, y + g / 2.0, z0 + i as f64 * c, z0 + (i + 1) as f64 * c))
    }));
    let core = bx(BX - 0.3, BX + BD - 0.35, BY0 + 0.35, BY1 - 0.35, z0, z1);
    let m = union(&[diff(&m, &js), core]);
    let mantel = bx(BX, BX + BD + 0.9, BY0 - 0.7, BY1 + 0.7, zh + 11.2, zh + 12.8);
    let logs = vec![
        rod(v(BX + 2.0, ym - 2.4, zh + 0.7), v(BX + 3.0, ym + 2.2, zh + 0.9), 0.8, 10),
        rod(v(BX + 3.6, ym - 1.6, zh + 0.8), v(BX + 1.6, ym + 1.4, zh + 1.7), 0.8, 10),
    ];
    union(&[vec![diff(&union(&[m, mantel]), &[hearth(zh, 9.0)])], logs].concat())
}

/// Exterior flue on the left face behind the hearth: n courses of ashlar on a shallow pilaster.
fn flue(cfg: &Cfg, z0: f64, n: f64, rng: &mut Rng) -> Manifold {
    let (c, l) = (course(cfg), BY1 - BY0 - 2.0);
    let tex = ashlar_texture(cfg, l, z0, z0 + n * c, rng, 0, false, true, Some([c, c]), [4.2, 5.8]);
    union(&[bx(-W - 1.0, -W + 0.3, BY0 + 1.0, BY1 - 1.0, z0, z0 + n * c), place(&tex, "left", -W - 1.0, (BY0 + BY1) / 2.0)])
}

fn house_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let c = course(cfg);
    let n = (STOREY / c).round_ties_even() as i64;
    let mut parts = vec![
        paving_plate(cfg, H, H, rng, 6.4),
        flags(cfg, -W + 1.0, W - 1.0, -W + 1.0, W - 1.0, PH - 0.5, ZF, rng, 5.6, 0.12, 0.25, None),
    ];
    // standing L (back, left), stubs (front, right); profiles in face-local u
    let back = wall(
        cfg,
        2.0 * W,
        PH,
        n,
        rng,
        &[[-22.0, 13.0], [-16.0, 20.0], [-10.5, 34.0], [-9.4, ZT], [22.0, ZT]],
        &[Hole { u: 13.5, z0: 16.0, w: 6.4, h: 12.5, arch: true, ..Default::default() }],
        1,
        2.4,
        2.4,
        &[vec![[-3.0, 38.0], [-1.4, 32.0], [-2.6, 27.0], [0.2, 21.0], [-0.8, 15.0]]],
        true,
    );
    let left = wall(
        cfg,
        2.0 * W,
        PH,
        n,
        rng,
        &[[-22.0, ZT], [15.2, ZT], [16.5, 32.0], [19.5, 26.0], [22.0, 20.0]],
        &[Hole { u: 10.5, z0: 15.0, w: 6.4, h: 13.0, arch: true, ..Default::default() }],
        2,
        2.4,
        2.4,
        &[vec![[-15.0, 38.0], [-13.8, 31.0], [-15.6, 25.0], [-13.2, 18.0]]],
        true,
    );
    let front = wall(
        cfg,
        2.0 * W,
        PH,
        n,
        rng,
        &[
            [-22.0, 20.0],
            [-18.0, 14.0],
            [-13.0, 10.0],
            [-9.6, 7.0],
            [-9.3, 2.0],
            [5.6, 2.0],
            [5.9, 7.0],
            [12.0, 5.6],
            [17.0, 9.0],
            [22.0, 6.0],
        ],
        &[],
        0,
        2.4,
        2.4,
        &[],
        true,
    );
    let right = wall(
        cfg,
        2.0 * W,
        PH,
        n,
        rng,
        &[[-22.0, 7.0], [-12.0, 5.6], [0.0, 5.6], [8.0, 9.0], [14.0, 6.0], [18.0, 10.0], [22.0, 14.0]],
        &[],
        1,
        2.4,
        2.4,
        &[],
        true,
    );
    parts.extend([
        place(&back, "back", 0.0, W),
        place(&left, "left", -W, 0.0),
        place(&front, "front", 0.0, -W),
        place(&right, "right", W, 0.0),
    ]);
    parts.push(breast(cfg, ZF - 0.8, ZT, ZF));
    // exterior flue: a shallow pilaster on the left face behind the hearth
    parts.push(union(&[flue(cfg, PH, n as f64, rng), bx(-W - 2.0, -W + 0.3, BY0 + 0.4, BY1 - 0.4, PH - 0.3, PH + 3.0)]));
    // stair along the back wall, rising from the right (x = 20) to the upper floor at x = -6
    let (rise, run, yb) = ((ZT + SLAB - ZF) / 11.0, 2.6, W - T + 0.2);
    for k in 1..11 {
        let x1 = 20.0 - run * (k - 1) as f64;
        let (x0, zt) = (x1 - run - 0.02, ZF + rise * k as f64);
        let dp = match k {
            5 => 5.0,
            6 => 3.4,
            7 => continue,
            9 => 5.6,
            _ => 7.6,
        };
        let mut st;
        if k <= 5 {
            st = union(&[bx(x0, x1, yb - dp, yb, ZF - 0.8, zt), bx(x0, x1 + 0.4, yb - dp - 0.4, yb, zt - 1.1, zt)]);
        } else {
            // corbelled treads, 45-degree soffit
            st = prism(&[[yb, zt], [yb - dp, zt], [yb - dp, zt - 1.5], [yb, zt - 1.5 - dp]], x0, x1);
        }
        if matches!(k, 5 | 6 | 9) {
            st = diff(&st, &[halfspace_cut(v(x0 + 0.8, yb - dp + 0.4, zt), v(-0.8, -1.0, 0.5), 20.0)]);
        }
        parts.push(st);
    }
    parts.extend(
        [[5.5, 15.5, ZF + 0.8, 3.4], [2.2, 17.4, ZF + 1.0, 3.8], [3.2, 13.6, ZF + 0.5, 2.6], [-0.6, 15.4, ZF + 0.5, 2.4]]
            .into_iter()
            .map(|[x, y, z, s]| block(cfg, x, y, z, s, rng, 25.0)),
    );
    // prop under the free corner of the upper floor
    parts.extend([
        bx(2.4, 5.4, -12.5, -9.5, ZF - 0.8, ZT - LIP),
        bx(1.6, 6.2, -13.3, -8.7, ZF - 0.8, ZF + 1.6),
        hull(&[bx(2.4, 5.4, -12.5, -9.5, ZT - LIP - 3.2, ZT - LIP - 3.1), bx(0.9, 6.9, -12.5, -9.5, ZT - LIP - 1.2, ZT - LIP)]),
    ]);
    // fallen beams
    let bw = 2.2;
    parts.extend([
        beam(cfg, v(23.2, -4.5, PH + 0.9), v(15.2, 21.4, 21.0), bw, rng, [false, true], false, None, 0.0),
        beam(cfg, v(-15.5, -23.6, PH + 1.0), v(-1.0, -20.6, 6.4), bw, rng, [false, true], false, None, 0.0),
        beam(cfg, v(22.6, 5.0, 9.2), v(9.5, 3.0, ZF + 0.8), bw, rng, [true, true], false, None, 0.0),
    ]);
    // camp in the front right corner: lean-to on two poles, bedroll, crate, fire
    let pr = cfg.pick(0.8, 0.9);
    for x in [9.2, 18.6] {
        parts.push(rod(v(x, -9.6, ZF - 0.8), v(x, -9.6, ZF + 17.0), pr, 12));
        parts.push(sphere(pr + 0.4, 12).translate(x, -9.6, ZF + 17.0));
    }
    let ct = cfg.pick(1.0, 1.3);
    let (xs, ss) = (linspace(8.0, 19.7, 28).collect::<Vec<_>>(), linspace(0.0, 18.3, 34).collect::<Vec<_>>());
    let sag = |x: f64, s: f64| {
        0.9 * (PI * s / 18.3).sin() * (PI * (x - 8.0) / 11.7).sin() + 0.22 * (x * 1.7).sin() * (s / 5.0).min(1.0)
    };
    let top = &relief_slab(&xs, &ss, -4.0, |x, s| ct - sag(x, s)) - &relief_slab(&xs, &ss, -5.0, |x, s| -sag(x, s));
    parts.push(top.rotate(52.0, 0.0, 0.0).translate(0.0, -20.6, ZF + 2.6));
    // stones weighing the cloth's foot
    parts.push(bx(9.0, 19.0, -21.6, -19.7, ZF, ZF + 3.4));
    let mat = union(&[
        bx(10.6, 17.4, -18.4, -13.2, ZF - 0.2, ZF + 0.9),
        cyl(0.0, 0.0, 0.0, 1.3, 5.2, cfg.seg(24)).rotate(-90.0, 0.0, 0.0).translate(17.0, -18.4, ZF + 1.2),
    ]);
    parts.push(mat);
    parts.extend([wooden_crate(cfg, 18.0, -5.6, ZF, 12.0, 3.6), campfire(cfg, 12.6, -3.4, ZF, rng)]);
    // rubble: a heap over the back right corner, a spill beside the front left stub
    parts.push(rubble(cfg, &mound(23.0, 15.0, 5.5, 9.0, 4.2), [17.0, 25.2, 5.0, 25.0], rng, 16, [1.8, 3.6], 2.0, &[], 0.35, &[]));
    parts.push(rubble(
        cfg,
        &mound(-21.0, -23.4, 8.0, 5.0, 2.6),
        [-25.0, -12.5, -25.0, -18.6],
        rng,
        9,
        [1.6, 2.8],
        2.0,
        &[],
        0.35,
        &[],
    ));
    parts.extend(pebbles(
        cfg,
        &[
            [-14.0, -8.0],
            [-12.0, -14.5],
            [-6.5, 13.0],
            [14.0, 6.0],
            [17.6, 1.0],
            [-24.0, 12.0],
            [-3.0, 23.8],
            [24.0, -14.0],
            [10.0, 23.7],
            [24.0, -20.0],
        ],
        rng,
        [1.3, 2.4],
        PH,
    ));
    // once-grand porch: two column stumps and a fallen drum
    parts.extend([
        column_stump(cfg, -9.6, -22.9 + 0.2, PH, 11.0, 1.6, rng),
        column_stump(cfg, 6.0, -22.7, PH, 5.0, 1.6, rng),
        drum(cfg, 12.0, -23.2, PH, 1.6, 5.0, -4.0),
    ]);
    // growth
    parts.extend([
        place(
            &creeper(cfg, &[[5.0, 2.0], [4.2, 8.0], [6.2, 14.0], [4.6, 21.0], [6.5, 27.0]], rng, None, None, 1.7),
            "back",
            0.0,
            W,
        ),
        place(&creeper(cfg, &[[4.2, 14.0], [1.6, 18.0], [1.2, 23.0]], rng, None, None, 1.7), "back", 0.0, W),
        place(&creeper(cfg, &[[17.6, 2.0], [16.6, 8.0], [18.6, 14.0]], rng, None, None, 1.7), "left", -W, 0.0),
        place(&creeper(cfg, &[[-18.0, 2.0], [-19.0, 9.0], [-17.4, 16.0], [-18.6, 23.0]], rng, None, None, 1.7), "left", -W, 0.0),
    ]);
    parts.extend(
        [[-23.6, -10.0], [-24.0, 18.5], [3.0, 24.0], [-14.0, 24.0], [24.0, 2.0], [2.4, -23.6], [21.0, -23.8]]
            .into_iter()
            .map(|[x, y]| tuft(cfg, x, y, PH, rng, 2.8, None)),
    );
    parts.extend([[-6.0, -17.0], [-17.6, -17.6]].into_iter().map(|[x, y]| tuft(cfg, x, y, ZF, rng, 2.2, None)));
    let m = &union(&parts) ^ &bx(-H, H, -H, H, 0.0, 90.0);
    let lift = vec![
        &(&bx(-W + T - 0.01, 9.5, -14.5, W - T + 0.01, ZT - LIP - 0.01, ZT + 5.0)
            - &bx(-W, BX + BD + 0.01, BY0 - 0.01, BY1 + 0.01, 0.0, 90.0))
            - &bx(-6.02, 30.0, W - T - 8.6, W, 0.0, 90.0),
    ];
    diff(&m, &[vec![&bx(-60.0, 60.0, -60.0, 60.0, ZT, 90.0) ^ &bx(-60.0, 10.2, -15.5, 60.0, 0.0, 90.0)], lift].concat())
}

fn house_upper(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zu = ZT + SLAB;
    let c = course(cfg);
    let n = (22.0 / c).round_ties_even() as i64;
    let mut parts = Vec::new();
    // boards along x, ragged at the free edge and round the stair well; a string course under the walls
    let ys = linspace(-14.0, W - T + 0.1, cfg.choose(12, 8) as usize).collect::<Vec<_>>();
    for (ya, yb) in ys[..ys.len() - 1].iter().copied().zip(ys[1..].iter().copied()) {
        let x1 = if (ya + yb) / 2.0 > W - T - 8.4 { -6.3 } else { 8.0 + rng.uniform(-2.6, 0.6) };
        parts.push(bx(-W + 1.0, x1, ya, yb + 0.01, ZT, zu));
    }
    let g = cfg.pick(0.35, 0.55);
    let mut cuts = ys[1..ys.len() - 1]
        .iter()
        .copied()
        .map(|y| bx(-W + T, 12.0, y - g / 2.0, y + g / 2.0, zu - 0.4, zu + 0.3))
        .collect::<Vec<_>>();
    cuts.extend({
        let mut list = Vec::new();
        for (k, x) in (0..ys.len() as i64 - 1).zip(rng.uniforms(-13.0, 2.0, 11)) {
            if !cfg.fdm || k % 2 != 0 {
                list.push(bx(x - g / 2.0, x + g / 2.0, ys[k as usize], ys[(k + 1) as usize], zu - 0.4, zu + 0.3));
            }
        }
        list
    });
    let mut parts = vec![diff(&union(&parts), &cuts)];
    parts.extend([bx(-W - 0.5, -W + T, -14.0, W + 0.5, ZT, zu), bx(-W - 0.5, 8.0, W - T, W + 0.5, ZT, zu)]);
    // joists, the beam on the prop and the locating lips, all ending on one plane
    let zj = ZT - LIP;
    let ix = W - T - FIT;
    let iy = ix;
    for (x, y1) in [(-13.6, iy), (-8.0, iy), (-2.4, 10.4), (6.0, 10.4)] {
        parts.push(bx(x - 1.0, x + 1.0, -14.0 - rng.uniform(0.2, 1.6), y1, zj, ZT + 0.1));
    }
    parts.extend([
        bx(-ix, 7.4, -12.2, -9.8, zj, ZT + 0.1),
        bx(-ix, -ix + 1.6, -13.4, BY0 - 1.1, zj, ZT + 0.1),
        bx(-ix, -ix + 1.6, BY1 + 1.1, iy, zj, ZT + 0.1),
        bx(-ix, -6.4, iy - 1.6, iy, zj, ZT + 0.1),
    ]);
    // walls
    let top = zu + n as f64 * c;
    let lb = 8.0 + W;
    let back = wall(
        cfg,
        lb,
        zu,
        n,
        rng,
        &[
            [-lb / 2.0, zu + 3.0],
            [-9.0, zu + 7.0],
            [-5.0, zu + 9.0],
            [-1.0, zu + 17.0],
            [3.0, zu + 19.0],
            [9.0, top],
            [15.0, top],
        ],
        &[
            Hole { u: 6.2, z0: zu + 4.6, w: 6.2, h: 12.0, arch: true, ..Default::default() },
            Hole { u: -6.0, z0: zu + 4.6, w: 6.2, h: 12.0, arch: true, ..Default::default() },
        ],
        1,
        2.4,
        2.4,
        &[],
        true,
    );
    let ll = 14.0 + W;
    let left = wall(
        cfg,
        ll,
        zu,
        n,
        rng,
        &[
            [-18.0, top],
            [-12.0, top],
            [-9.0, zu + 18.0],
            [2.0, zu + 18.0],
            [6.0, zu + 13.0],
            [10.0, zu + 9.0],
            [15.0, zu + 5.0],
            [18.0, zu + 1.0],
        ],
        &[Hole { u: 9.6, z0: zu + 4.6, w: 6.0, h: 12.0, arch: true, ..Default::default() }],
        2,
        2.4,
        2.4,
        &[],
        true,
    );
    // beyond the broken windows the wall is gone down to the sill, so no jamb is left standing as a sliver
    let back = diff(&back, &[bx(-60.0, -4.4, -9.0, 9.0, zu + 3.1, 200.0)]);
    let left = diff(&left, &[bx(8.6, 60.0, -9.0, 9.0, zu + 3.1, 200.0)]);
    parts.extend([place(&back, "back", 8.0 - lb / 2.0, W), place(&left, "left", -W, W - ll / 2.0)]);
    let br = breast(cfg, zu - 0.8, top + 3.0, zu);
    let stack = union(&[br, flue(cfg, zu, n as f64 + 1.0, rng), bx(-W - 1.0, BX + 0.2, BY0 + 1.0, BY1 - 1.0, ZT, top + 3.0)]);
    let flue_ = bx(BX - 0.6, BX + BD - 1.2, BY0 + 3.0, BY1 - 3.0, top - 8.0, top + 9.0);
    let stack = diff(
        &stack,
        &[
            flue_,
            halfspace_cut(v(BX, BY0 + 1.0, top + 1.6), v(0.15, -0.45, 1.0), 40.0),
            halfspace_cut(v(BX + BD, BY1, top + 2.0), v(0.7, 0.35, 1.0), 40.0),
        ],
    );
    parts.push(stack);
    // what the squatters left: a broken chest, a crate; rubble in the corner
    let chest = union(&[
        bx(-3.0, 3.0, -1.9, 1.9, 0.0, 3.0),
        (&cyl(0.0, 0.0, 0.0, 1.9, 6.0, cfg.seg(24)).rotate(0.0, 90.0, 0.0).translate(-3.0, 0.0, 0.0)
            ^ &bx(-4.0, 4.0, -3.0, 3.0, 0.0, 3.0))
            .translate(0.0, 0.0, 2.99),
    ]);
    let st = cfg.pick(0.35, 0.45);
    let chest = union(
        &[
            vec![chest.clone()],
            [-1.9, 1.9].into_iter().map(|x| bx(x - 0.6, x + 0.6, -1.9 - st, 0.0, -0.0, 3.4)).collect::<Vec<_>>(),
            vec![bx(-0.7, 0.7, -1.9 - 2.0 * st, 0.0, 2.0, 3.6)],
        ]
        .concat(),
    );
    parts.push(chest.rotate(0.0, 0.0, -90.0).rotate(0.0, 0.0, 180.0).rotate(0.0, 0.0, 82.0).translate(-14.2, 15.8, zu - 0.05));
    parts.extend(
        [v(-17.4, -6.0, 2.4), v(-15.4, -9.8, 1.8), v(-18.0, -11.2, 2.8), v(-9.0, 17.4, 2.4), v(6.4, W - 1.2, 2.0)]
            .into_iter()
            .map(|V3([x, y, s])| block(cfg, x, y, zu + 0.5, s, rng, 25.0)),
    );
    parts.extend([
        place(
            &(&creeper(cfg, &[[-13.6, zu - 1.0], [-12.4, zu + 2.0]], rng, None, None, 1.7)
                ^ &bx(-60.0, 60.0, -9.0, 9.0, ZT + 0.1, 200.0)),
            "back",
            8.0 - lb / 2.0,
            W,
        ),
        place(
            &(&creeper(
                cfg,
                &[[-14.0, zu - 1.0], [-13.2, zu + 6.0], [-15.0, zu + 12.0], [-13.0, zu + 18.0]],
                rng,
                None,
                None,
                1.7,
            ) ^ &bx(-60.0, 60.0, -9.0, 9.0, ZT + 0.1, 200.0)),
            "left",
            -W,
            W - ll / 2.0,
        ),
        tuft(cfg, -W + 1.2, W - 1.2, top, rng, 2.0, None),
    ]);
    let m = &union(&parts) ^ &bx(-H, H, -H, H, 0.0, 120.0);
    let pp = (0..10).map(|_| v(-W, rng.uniform(-10.0, 20.0), rng.uniform(zu + 1.0, zu + 12.0))).collect::<Vec<_>>();
    diff(&m, &pits_spalls(cfg, &pp, &[], rng, 1.0))
}
