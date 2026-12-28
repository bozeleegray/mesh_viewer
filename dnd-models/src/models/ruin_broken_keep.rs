//! ruin_broken_keep
use crate::geom::{V3, linspace, v};
use crate::kits::ruin::{
    Hole, PH, STOREY, beam, block, column_stump, course, creeper, drum, flags, gap, halfspace_cut, mound, paving_plate,
    round_wall, rubble, sector, tuft, wall,
};
use crate::kits::ruin_props::{barrel, campfire, pebbles, place, plan, plan_crack, wooden_crate};
use crate::kits::village::{G, T, arange, bx, cone, cyl, diff, hull, prism, relief_slab, rod, sign, sphere, union};
use crate::kits::village_arch::{arch_shape, voussoirs};
use crate::kits::village_masonry::ashlar_texture;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// storey top: wall walk of the keep
const ZT: f64 = PH + STOREY;
/// depth of the masonry joints inside the vaulted rooms
const JD: f64 = 0.35;
/// plate half size
const KH: f64 = 1.5 * G;
/// outer faces of the curtains
const KW: f64 = 36.6;
/// hall floor
const KF: f64 = PH + 4.0;
/// corner tower radius
const TR: f64 = 15.6;
/// corner tower axis
const TCX: f64 = -20.6;
/// corner tower axis
const TCY: f64 = 20.6;
/// inner face of the back curtain
const YI: f64 = 8.0;
/// outer face of the hall's front wall
const YFR: f64 = -34.0;
/// well of the dungeon stair
const WX1: f64 = 29.0;
/// well of the dungeon stair
const WX0: f64 = 17.0;
/// well of the dungeon stair
const WY0: f64 = -16.0;
/// well of the dungeon stair
const WY1: f64 = -6.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 212;
    let mut rng = Rng::new(seed);
    Ok(Built { pieces: vec![("base", keep_base(cfg, &mut rng)), ("debris", keep_debris(cfg, &mut rng))], info: Vec::new() })
}

/// Arch kit solid (profile in x, extruded over y) -> profile in y about yc, extruded over x.
fn along_x(m: &Manifold, yc: f64) -> Manifold {
    m.rotate(0.0, 0.0, -90.0).translate(0.0, yc, 0.0)
}

/// Flat-bottomed loose heap with a squarish outline, for a piece that lifts off.
fn heap(cfg: &Cfg, cx: f64, cy: f64, rx: f64, ry: f64, h: f64, z: f64, edge: f64) -> Manifold {
    let st = if cfg.draft { 1.2 } else { 0.5 };
    let (xs, ys) = (
        linspace(cx - rx, cx + rx, ((2.0 * rx / st) as i64 + 1) as usize).collect::<Vec<_>>(),
        linspace(cy - ry, cy + ry, ((2.0 * ry / st) as i64 + 1) as usize).collect::<Vec<_>>(),
    );
    let top = relief_slab(&xs, &ys, z, |x, y| {
        let q: f64 = ((x - cx) / rx).powi(4) + ((y - cy) / ry).powi(4);
        let g = edge
            + (h - edge) * (1.0 - q).clamp(0.0, 1.0).powf(0.8) * (0.78 + 0.22 * (x * 0.5 + 1.0).sin() * (y * 0.6).cos())
            + 0.25 * (x * 2.0 + y.sin()).sin() * (y * 1.8).sin();
        z + g.max(edge)
    });
    let an = linspace(0.0, 2.0 * PI, 48).collect::<Vec<_>>();
    let sq = an
        .iter()
        .map(|a| {
            [cx + 0.99 * rx * sign(a.cos()) * a.cos().abs().powf(0.6), cy + 0.99 * ry * sign(a.sin()) * a.sin().abs().powf(0.6)]
        })
        .collect::<Vec<_>>();
    &top ^ &plan(&sq, z - 1.0, z + 60.0)
}

/// Arrow loop in a round wall of outer radius R at angle ang: cutter, surround, block-free zone. deep: how
/// far the cutter reaches inward from the wall's inner face.
fn arrow_loop(cfg: &Cfg, r: f64, ang: f64, z: f64, h: f64, deep: f64) -> Vec<Manifold> {
    let (sw, r_) = (cfg.pick(1.4, 1.6), r - T);
    let cross = if cfg.fdm { Manifold::empty() } else { bx(r_ - 2.0, r + 3.0, -2.0, 2.0, z + h * 0.45, z + h * 0.45 + sw) };
    let cut = union(&[
        bx(r_ - 2.0, r + 3.0, -sw / 2.0, sw / 2.0, z, z + h),
        cross,
        bx(r_ - deep, r_ - 1.95, -2.6, 2.6, z - 0.6, z + h + 0.6),
        hull(&[bx(r_ - 2.0, r_ - 1.9, -2.6, 2.6, z - 0.6, z + h + 0.6), bx(r - 1.2, r - 1.1, -sw / 2.0, sw / 2.0, z, z + h)]),
    ]);
    let da = (3.0 / r).to_degrees();
    [
        cut.clone(),
        sector(cfg, r - 0.5, r + 0.55, -da, da, z - 1.8, z + h + 1.8),
        sector(cfg, r_ - 1.0, r + 2.0, -da * 1.3, da * 1.3, z - 2.4, z + h + 2.4),
    ]
    .into_iter()
    .map(|m| m.rotate(0.0, 0.0, ang))
    .collect::<Vec<_>>()
}

/// Broken end of a thick wall facing +X at x: each course sticks out in blocks, less toward the top.
fn toothing(cfg: &Cfg, x: f64, y0: f64, y1: f64, z0: f64, n: i64, rng: &mut Rng, out: f64) -> Manifold {
    let (c, mut parts) = (course(cfg), Vec::new());
    for k in 0..n {
        let mut y = y0;
        while y < y1 - 0.01 {
            let mut yb = (y + rng.uniform(cfg.choose([3.4, 6.0], [4.4, 7.0])[0], cfg.choose([3.4, 6.0], [4.4, 7.0])[1])).min(y1);
            if y1 - yb < 2.6 {
                yb = y1;
            }
            parts.push(bx(
                x - 1.0,
                x + 0.4 + out * (1.0 - k as f64 / n as f64) + rng.uniform(0.0, 1.0),
                y,
                yb,
                z0 + k as f64 * c,
                z0 + (k + 1) as f64 * c + 0.01,
            ));
            y = yb;
        }
    }
    union(&parts)
}

/// Stone throne facing +X, one shoulder of the back knocked off.
fn throne(cfg: &Cfg) -> Manifold {
    let p = cfg.pick(0.4, 0.55);
    let back = prism(
        &[[-3.8, 0.0], [3.8, 0.0], [3.8, 14.0], [2.4, 15.6], [1.4, 15.0], [0.0, 17.6], [-1.4, 15.0], [-2.4, 15.6], [-3.8, 14.0]],
        -3.4,
        -1.4,
    );
    let sun = union(
        &[
            vec![cyl(0.0, 0.0, 0.0, 1.5, 1.4 + p, cfg.seg(28))],
            (0..8).map(|k| bx(0.0, 2.6, -0.45, 0.45, 0.0, 1.4 + p * 0.8).rotate(0.0, 0.0, 45.0 * k as f64)).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let sun = sun.rotate(0.0, 90.0, 0.0).translate(-2.8, 0.0, 11.2);
    let aw = cfg.pick(1.5, 1.8);
    let arms = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(-3.0, 3.2, s * 3.8 - (if s > 0.0 { aw } else { 0.0 }), s * 3.8 + (if s > 0.0 { 0.0 } else { aw }), 0.0, 7.4))
        .collect::<Vec<_>>();
    let knobs = [-1.0, 1.0].into_iter().map(|s| sphere(1.15, 20).translate(2.5, s * (3.8 - aw / 2.0), 7.6)).collect::<Vec<_>>();
    let seat = union(&[bx(-3.0, 2.7, -3.8, 3.8, 0.0, 4.4), bx(-3.0, 3.5, -4.2, 4.2, 0.0, 1.0)]);
    diff(&union(&[vec![back, sun, seat], arms, knobs].concat()), &[halfspace_cut(v(-2.4, 2.2, 14.2), v(0.2, 1.0, 0.8), 20.0)])
}

/// Tattered banner on the inner face of the left curtain.
fn banner(cfg: &Cfg, y: f64, z0: f64, z1: f64, w: f64) -> Manifold {
    let x = -KW + 4.0;
    let t = cfg.pick(0.9, 1.25);
    let cloth = bx(x - 0.3, x + t, y - w / 2.0, y + w / 2.0, z0, z1);
    let tail = cfg
        .choose(vec![v(-2.9, -0.6, 3.6), v(-0.6, 1.0, 1.8), v(1.0, 2.9, 4.4)], vec![v(-1.6, 2.2, 2.6)])
        .into_iter()
        .map(|V3([a, b, h])| prism(&[[y + a, z0 - 0.1], [y + b, z0 - 0.1], [y + (a + b) / 2.0, z0 + h]], x - 1.0, x + 3.0))
        .collect::<Vec<_>>();
    let folds = [-1.3, 1.3].into_iter().map(|d| cyl(x + t + 0.25, y + d, z0 - 1.0, 0.45, z1 - z0 - 1.0, 12)).collect::<Vec<_>>();
    let em = cyl(0.0, 0.0, 0.0, 1.3, 0.35, cfg.seg(24)).rotate(0.0, 90.0, 0.0).translate(x + t - 0.05, y, z0 + (z1 - z0) * 0.62);
    let rail = rod(v(x + 0.5, y - w / 2.0 - 0.9, z1), v(x + 0.5, y + w / 2.0 + 0.9, z1), cfg.pick(0.75, 0.9), 14);
    union(&[diff(&cloth, &[tail, folds].concat()), em, rail])
}

fn keep_tower(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let c = course(cfg);
    let n0 = (STOREY / c).round_ties_even() as i64;
    let n = n0 + cfg.choose(5, 4);
    let ri = TR - T;
    let prof = vec![
        [0.0, ZT],
        [48.0, ZT],
        [54.0, ZT + 5.0],
        [64.0, ZT + 9.0],
        [85.0, ZT + 14.0],
        [105.0, 99.0],
        [190.0, 99.0],
        [212.0, ZT + 13.0],
        [238.0, ZT + 9.0],
        [262.0, ZT + 7.0],
        [285.0, ZT + 5.0],
        [299.0, ZT + 3.0],
        [304.0, ZT],
        [360.0, ZT],
    ];
    let loops = vec![
        arrow_loop(cfg, TR, 112.0, ZT + 4.0, 9.0, 2.0),
        arrow_loop(cfg, TR, 168.0, ZT + 4.0, 9.0, 2.0),
        arrow_loop(cfg, TR, 196.0, 13.0, 9.0, 5.0),
        arrow_loop(cfg, TR, 100.0, 13.0, 9.0, 5.0),
    ];
    let (dw, dh) = (14.0, 30.0);
    let door = |grow: f64, y0: f64, y1: f64, z: f64| arch_shape(cfg, "pointed", 0.0, z, dw, dh, y0, y1, grow, None);
    let zone = bx(-9.6, 9.6, -TR - 3.0, -6.0, PH - 1.0, KF + dh + 3.0);
    let w = round_wall(
        cfg,
        TR,
        PH,
        n,
        rng,
        &prof,
        0.0,
        360.0,
        2.4,
        None,
        &[loops.iter().map(|q| q[2].clone()).collect::<Vec<_>>(), vec![zone.clone()]].concat(),
        &loops.iter().map(|q| q[0].clone()).collect::<Vec<_>>(),
    );
    // guardroom: a round chamber under a conical ceiling
    let s = cfg.seg(96);
    let core = diff(
        &cyl(0.0, 0.0, PH - 0.3, ri + 0.3, ZT - PH, s),
        &[
            vec![cyl(0.0, 0.0, KF, 11.0, 17.02, s), cone(0.0, 0.0, KF + 17.0, 11.0, 0.8, 12.4, s)],
            loops[2..].iter().map(|q| q[0].clone()).collect::<Vec<_>>(),
            arange(KF + c, KF + 17.0, c).into_iter().map(|z| cyl(0.0, 0.0, z, 11.0 + JD, gap(cfg), s)).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let floor = &flags(cfg, -TR, TR, -TR, TR, ZT - 1.0, ZT, rng, 5.8, 0.12, 0.35, None) ^ &cyl(0.0, 0.0, 0.0, ri + 0.3, 90.0, s);
    let band = diff(&sector(cfg, ri + 0.4, TR + 0.7, 58.0, 302.0, ZT - 1.5, ZT), &[zone]);
    let frame = door(2.2, -TR - 0.8, -11.4, KF);
    // stepped in two orders
    let frame = diff(&frame, &[door(1.1, -TR - 2.0, -TR - 0.3, KF - 1.0)]);
    let foot = [-8.3, 8.3].into_iter().map(|u| bx(u - 1.7, u + 1.7, -TR - 1.3, -11.4, PH, KF + 2.0)).collect::<Vec<_>>();
    let m = union(
        &[
            vec![
                w,
                diff(
                    &union(&loops.iter().map(|q| q[1].clone()).collect::<Vec<_>>()),
                    &loops.iter().map(|q| q[0].clone()).collect::<Vec<_>>(),
                ),
                core,
                floor,
                band,
                frame,
            ],
            foot,
        ]
        .concat(),
    );
    let m = diff(&m, &[door(0.0, -TR - 6.0, 0.0, KF)]);
    // corbels of the lost upper floor
    let mut corb = Vec::new();
    for a in [98.0, 128.0, 152.0, 182.0, 210.0] {
        let z = if [128.0, 152.0, 182.0].contains(&a) { ZT + cfg.pick(14.0, 13.0) } else { ZT + 10.0 };
        corb.push(
            hull(&[bx(ri - 2.6, ri + 0.4, -1.2, 1.2, z, z + 1.4), bx(ri, ri + 0.4, -1.2, 1.2, z - 2.6, z)]).rotate(0.0, 0.0, a),
        );
    }
    let m = union(
        &[
            vec![m.clone()],
            corb,
            vec![
                creeper(
                    cfg,
                    &[[0.0, PH], [1.4, PH + 8.0], [-0.8, PH + 15.0], [1.2, PH + 23.0], [0.2, PH + 31.0]],
                    rng,
                    Some(TR),
                    None,
                    1.7,
                )
                .rotate(0.0, 0.0, 90.0 + 128.0),
                creeper(cfg, &[[0.0, PH], [-1.2, PH + 6.0], [0.9, PH + 13.0]], rng, Some(TR), None, 1.7).rotate(
                    0.0,
                    0.0,
                    90.0 + 184.0,
                ),
                barrel(cfg, -7.4, 5.0, KF, 2.4, 6.0, false),
                wooden_crate(cfg, 7.2, 5.4, KF, 30.0, 4.0),
            ],
        ]
        .concat(),
    );
    m.translate(TCX, TCY, 0.0)
}

/// Back curtain: outer wall with its broken parapet, inner wall, vaulted gallery between, walk on top.
fn keep_curtain(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let c = course(cfg);
    let n0 = (STOREY / c).round_ties_even() as i64;
    let n = n0 + cfg.choose(3, 2);
    // its left end stands inside the tower
    let (x0, x1) = (-17.0, KW);
    let (l, xm) = (x1 - x0, (x0 + x1) / 2.0);
    let par = ZT + c;
    let top = PH + n as f64 * c;
    let pts = vec![
        [36.6, 8.0],
        [32.5, 13.0],
        [30.0, 22.0],
        [28.0, 31.0],
        [26.4, ZT],
        [25.6, par],
        [25.0, par],
        [24.6, top],
        [18.4, top],
        [18.0, par],
        [13.4, par],
        [13.0, top],
        [5.4, top],
        [5.0, par],
        [0.4, par],
        [0.0, top],
        [-17.0, top],
    ];
    let outer = wall(
        cfg,
        l,
        PH,
        n,
        rng,
        &pts.iter().copied().map(|[x, z]| [xm - x, z]).collect::<Vec<_>>(),
        &[
            Hole { u: xm - 17.0, z0: 17.0, w: 1.8, h: 12.0, ..Default::default() },
            Hole { u: xm - 3.0, z0: 17.0, w: 1.8, h: 12.0, ..Default::default() },
        ],
        1,
        2.4,
        2.4,
        &[
            vec![[-1.0, 38.0], [0.6, 32.0], [-1.6, 26.0], [0.8, 19.0], [-0.6, 12.0], [1.0, 5.0]],
            vec![[xm - 25.0, 36.0], [xm - 23.4, 29.0], [xm - 25.4, 22.0]],
        ],
        true,
    );
    let yg = 21.4;
    let grown = along_x(&arch_shape(cfg, "pointed", 0.0, KF, 17.0, 29.6, -5.0, 60.0, JD, None), yg);
    let mut js =
        arange(KF + c, KF + 25.0, c).into_iter().map(|z| bx(-20.0, 60.0, 0.0, 60.0, z, z + gap(cfg))).collect::<Vec<_>>();
    for (k, z) in (if !cfg.fdm { arange(KF, KF + 21.0, c) } else { Vec::new() }).into_iter().enumerate() {
        js.extend(
            arange(-3.0 + (if k % 2 != 0 { 3.4 } else { 0.6 }), 30.0, 6.8)
                .into_iter()
                .map(|x| bx(x, x + gap(cfg), 0.0, 60.0, z, z + c)),
        );
    }
    let joints = &grown ^ &union(&js);
    let mut core = vec![
        bx(-12.0, 26.0, YI + 1.0, KW - 1.4, PH - 0.3, ZT - 1.0),
        toothing(cfg, 26.0, YI + 0.1, KW - T, PH, n0, rng, 3.0),
        flags(cfg, -12.0, 26.0, YI, KW - 1.4, ZT - 1.1, ZT, rng, 6.0, 0.12, 0.3, None),
    ];
    let inner = wall(cfg, 40.0, PH, n0, rng, &[], &[], 0, 2.4, 2.4, &[vec![[17.0, 37.0], [15.6, 31.0], [17.4, 26.0]]], true);
    core.push(&place(&inner, "front", 6.0, YI) ^ &bx(-13.9, 60.0, 0.0, 60.0, 0.0, 90.0));
    let slits = [17.0, 3.0].into_iter().map(|x| bx(x - 0.9, x + 0.9, 25.0, KW + 2.0, 17.0, 29.0)).collect::<Vec<_>>();
    let gal = along_x(&arch_shape(cfg, "pointed", 0.0, KF, 17.0, 29.6, -5.2, 60.0, 0.0, None), yg);
    let pas = arch_shape(cfg, "pointed", -1.0, KF, 11.0, 30.0, YI - 6.0, yg, 0.0, None);
    // transverse ribs in the gallery
    let ribs = [9.0, 20.6]
        .into_iter()
        .map(|x| {
            diff(
                &along_x(&arch_shape(cfg, "pointed", 0.0, KF - 0.2, 17.0, 29.8, x, x + 2.2, 0.6, None), yg),
                &[along_x(&arch_shape(cfg, "pointed", 0.0, KF - 1.0, 14.4, 28.0, x - 1.0, x + 4.0, 0.0, None), yg)],
            )
        })
        .collect::<Vec<_>>();
    let vs = voussoirs(cfg, "pointed", -1.0, KF, 11.0, 30.0, 2.0, -0.75, 0.3, None, true, true, None).translate(0.0, YI, 0.0);
    let m = union(&[
        diff(&union(&core), &[vec![gal, pas.clone(), joints], slits.clone()].concat()),
        diff(&union(&ribs), &slits),
        diff(&vs, &[pas]),
    ]);
    // no quoin past the hidden end
    union(&[&place(&outer, "back", xm, KW) ^ &bx(x0 + 0.1, 60.0, 0.0, 60.0, 0.0, 90.0), m])
}

/// Stone stair up to the wall walk along the inner face of the back curtain, rising to the left.
fn keep_stair(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (rise, run, y0) = ((ZT - KF) / 12.0, 2.6, -0.4);
    let mut st = Vec::new();
    let mut nose = Vec::new();
    let mut chip = Vec::new();
    for k in 1..12 {
        let x1 = 35.5 - run * (k - 1) as f64;
        let zt = KF + rise * k as f64;
        st.push(bx(x1 - run - 0.02, x1, y0, YI + 0.5, KF - 0.6, zt));
        nose.push(bx(x1 - run - 0.02, x1 + 0.4, y0 - 0.4, YI + 0.5, zt - 1.1, zt));
        if matches!(k, 3 | 6 | 7 | 10) {
            chip.push(
                &halfspace_cut(v(x1 - 0.6, y0 + rng.uniform(0.2, 1.4), zt), v(0.7, -1.0, 0.8), 20.0)
                    ^ &bx(x1 - run + 0.02, x1 + 2.0, y0 - 2.0, y0 + 4.0, zt - rise + 0.02, zt + 1.0),
            );
        }
    }
    let st = union(&st);
    let l = run * 11.0;
    let tex = ashlar_texture(
        cfg,
        l,
        KF,
        KF + 9.0 * course(cfg),
        rng,
        0,
        false,
        false,
        Some([
            vec![course(cfg)].iter().map(|q| q * 2.0).collect::<Vec<_>>()[0],
            vec![course(cfg)].iter().map(|q| q * 2.0).collect::<Vec<_>>()[1],
        ]),
        cfg.choose([5.0, 8.0], [8.5, 12.0]),
    );
    let tex = &place(&tex, "front", 35.5 - l / 2.0, y0) ^ &st.translate(0.0, -1.0, -0.4);
    let xe = 35.5 - l;
    let mut js = arange(KF + course(cfg), ZT - 4.0, course(cfg))
        .into_iter()
        .map(|z| bx(xe - 1.0, xe + JD, y0 - 1.0, YI + 1.0, z, z + gap(cfg)))
        .collect::<Vec<_>>();
    js.extend((0..(if cfg.fdm { 0 } else { 8 })).flat_map(|k| {
        (if k % 2 != 0 { [2.2, 6.0].to_vec() } else { vec![4.0] })
            .into_iter()
            .map(move |y| bx(xe - 1.0, xe + JD, y, y + gap(cfg), KF + k as f64 * course(cfg), KF + (k + 1) as f64 * course(cfg)))
    }));
    diff(&union(&[vec![st, tex], nose].concat()), &[chip, js].concat())
}

fn keep_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = vec![paving_plate(cfg, KH, KH, rng, 7.0)];
    let hall = union(&[
        flags(cfg, -KW + 1.0, KW - 1.0, YFR + 1.0, YI + 1.0, PH - 0.5, KF, rng, 7.0, 0.12, 0.35, None),
        bx(7.0, 25.0, YFR + 0.2, YFR + 3.0, PH - 0.3, KF),
    ]);
    // dungeon stair: four steps down into the dark, inside a kerb line
    let g = gap(cfg);
    let mut well = Vec::new();
    for k in 0..4 {
        let x1 = WX1 - 3.0 * k as f64;
        well.push(bx(WX0, x1, WY0, WY1, KF - 1.1 * (k + 1) as f64, KF + 5.0));
    }
    let kerb = &bx(WX0 - 1.6, WX1 + 1.6, WY0 - 1.6, WY1 + 1.6, KF - 0.4, KF + 1.0)
        - &bx(WX0 - 1.6 + g, WX1 + 1.6 - g, WY0 - 1.6 + g, WY1 + 1.6 - g, KF - 2.0, KF + 2.0);
    let hall = union(&[
        diff(&hall, &[bx(WX0 - 1.6, WX1 + 1.6, WY0 - 1.6, WY1 + 1.6, KF - 0.6, KF + 2.0)]),
        bx(WX0 - 1.6, WX1 + 1.6, WY0 - 1.6, WY1 + 1.6, KF - 1.0, KF),
    ]);
    parts.push(diff(&hall, &[well, vec![kerb]].concat()));
    // threshold steps
    parts.push(bx(7.6, 24.4, YFR - 3.4, YFR + 1.0, PH - 0.3, PH + 2.0));
    // curtains, front wall and right wall stubs
    let left = wall(
        cfg,
        50.0,
        PH,
        cfg.choose(12, 10),
        rng,
        &[
            [-25.0, 99.0],
            [-12.0, ZT + 5.0],
            [-9.0, ZT],
            [-1.0, ZT],
            [4.0, 33.0],
            [9.0, 29.0],
            [14.0, 25.0],
            [18.0, 18.0],
            [22.0, 12.0],
            [25.0, 10.0],
        ],
        &[Hole { u: -7.0, z0: 20.0, w: 1.8, h: 11.0, ..Default::default() }],
        2,
        4.0,
        0.5,
        &[vec![[6.0, 31.0], [4.4, 26.0], [6.4, 20.0], [4.8, 14.0], [6.0, 7.0]]],
        true,
    );
    let front = wall(
        cfg,
        2.0 * KW,
        PH,
        cfg.choose(6, 5),
        rng,
        &[
            [-36.6, 10.0],
            [-28.0, 14.0],
            [-20.0, 10.0],
            [-10.0, 12.0],
            [-4.0, 17.0],
            [5.4, 20.0],
            [6.9, 17.0],
            [7.0, 2.0],
            [25.0, 2.0],
            [25.1, 17.0],
            [29.0, 21.0],
            [33.0, 14.0],
            [36.6, 10.0],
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
        42.0,
        PH,
        cfg.choose(6, 5),
        rng,
        &[[-21.0, 10.0], [-14.0, 9.0], [-6.0, 13.0], [2.0, 16.0], [8.0, 11.0], [14.0, 9.0], [21.0, 9.0]],
        &[],
        1,
        2.4,
        2.4,
        &[],
        true,
    );
    parts.extend([
        &place(&left, "left", -KW, -9.0) ^ &bx(-60.0, 0.0, -60.0, 15.9, 0.0, 90.0),
        diff(&place(&front, "front", 0.0, YFR), &[bx(7.0, 25.0, YFR - 3.0, YFR + 6.0, PH, 60.0)]),
        place(&right, "right", KW, -13.0),
    ]);
    parts.extend([keep_curtain(cfg, rng), keep_stair(cfg, rng)]);
    // throne dais, split by a crack, its front half sunk
    let (z1, z2) = (KF + 1.6, KF + 3.2);
    let dais = union(&[
        flags(cfg, -33.4, -13.5, -29.0, -3.0, KF - 0.9, z1, rng, 5.6, 0.12, 0.4, None),
        flags(cfg, -33.4, -17.0, -26.0, -6.0, z1 - 0.3, z2, rng, 5.6, 0.12, 0.4, None),
    ]);
    let ck = vec![[-34.0, -23.0], [-29.0, -21.4], [-25.6, -23.0], [-21.6, -19.6], [-17.6, -20.4], [-12.5, -16.6]];
    let low = plan(&[ck.clone(), vec![[-12.5, -30.0], [-34.0, -30.0]]].concat(), KF - 2.0, KF + 9.0);
    parts.push(union(&[
        diff(&dais, &[low.clone()]),
        &(&dais ^ &low).translate(0.0, 0.0, -0.7) ^ &bx(-40.0, 0.0, -40.0, 0.0, KF - 0.8, 40.0),
    ]));
    let dais = parts.pop().unwrap();
    parts.push(diff(&dais, &[plan_crack(&ck, cfg.pick(0.8, 1.0), KF + 0.2, KF + 9.0)]));
    parts.extend([
        throne(cfg).translate(-27.6, -15.0, z2 - 0.05),
        banner(cfg, -8.6, 13.0, 31.0, 5.4),
        banner(cfg, -20.6, 12.0, 24.0, 5.4),
    ]);
    // fallen shield and spear by the throne
    let sh = union(
        &[
            vec![
                cyl(0.0, 0.0, 0.0, 2.9, cfg.pick(0.9, 1.2), cfg.seg(40)),
                sphere(1.0, 18).scale(1.0, 1.0, 0.8).translate(0.0, 0.0, cfg.pick(0.9, 1.2)),
            ],
            vec![diff(
                &cyl(0.0, 0.0, 0.0, 2.9, cfg.pick(1.3, 1.7), cfg.seg(40)),
                &[cyl(0.0, 0.0, -1.0, cfg.pick(2.2, 1.8), 5.0, cfg.seg(40))],
            )],
        ]
        .concat(),
    );
    parts.push(sh.rotate(0.0, 12.0, 0.0).translate(-16.6, -9.6, z1 + 0.5));
    // hall columns, a fallen drum, a roof beam against the left curtain
    parts.extend([
        column_stump(cfg, 3.6, -27.0, KF, 13.0, 2.3, rng),
        column_stump(cfg, 3.6, -7.0, KF, 7.0, 2.3, rng),
        drum(cfg, -10.6, -29.4, KF, 2.3, 7.0, 6.0),
        drum(cfg, 8.4, -6.4, KF, 2.3, 4.4, -72.0),
        beam(cfg, v(-18.0, -31.0, KF + 1.0), v(-33.0, -28.4, 17.0), 2.2, rng, [false, true], false, None, 0.0),
    ]);
    // camp beside the gate
    parts.extend([campfire(cfg, 30.0, -26.0, KF, rng), wooden_crate(cfg, 31.4, -19.8, KF, 15.0, 3.8)]);
    // tower, collapse of the curtain's right end, spill outside the left front corner
    parts.push(keep_tower(cfg, rng));
    parts.push(rubble(
        cfg,
        &|x: f64, y: f64| {
            12.5 * (1.0 - ((x - 29.0) / 9.4).max(0.0).powf(1.6)) * (1.0 - ((y - 23.0) / 16.5).powi(4))
                + (if x < 29.0 { 1.2 } else { 0.0 })
        },
        [26.6, 37.6, 9.0, 37.6],
        rng,
        cfg.choose(34, 16) as usize,
        [2.0, 4.0],
        2.0,
        &[],
        0.35,
        &[],
    ));
    parts.push(rubble(
        cfg,
        &mound(-33.6, -36.4, 9.0, 5.0, 3.4),
        [-37.6, -23.0, -37.6, -32.2],
        rng,
        8,
        [1.6, 2.8],
        2.0,
        &[],
        0.35,
        &[],
    ));
    parts.extend(pebbles(cfg, &[[-14.0, -36.4], [3.0, -36.6], [30.0, -36.2], [-6.0, 37.2]], rng, [1.4, 2.2], PH));
    parts.extend(pebbles(
        cfg,
        &[[-9.0, -5.0], [-7.6, 2.0], [-12.0, 4.4], [12.0, -28.6], [32.4, -4.0], [-5.6, -21.6], [-2.6, -2.8]],
        rng,
        [1.4, 2.6],
        KF,
    ));
    parts.extend(pebbles(
        cfg,
        &[[22.4, 11.6], [23.0, 30.6], [16.4, 32.4], [-1.0, 31.8], [-31.0, 21.6], [-24.0, 31.4]],
        rng,
        [1.4, 2.4],
        ZT,
    ));
    // growth
    parts.extend([
        place(
            &creeper(cfg, &[[-12.5, 2.0], [-13.7, 9.0], [-11.9, 16.0], [-13.1, 24.0], [-11.5, 32.0]], rng, None, None, 1.7),
            "back",
            (KW - 17.0) / 2.0,
            KW,
        ),
        place(&creeper(cfg, &[[1.5, 2.0], [2.5, 9.0], [0.9, 15.0]], rng, None, None, 1.7), "back", (KW - 17.0) / 2.0, KW),
        place(&creeper(cfg, &[[11.0, 2.0], [10.0, 8.0], [12.0, 15.0], [10.6, 21.0]], rng, None, None, 1.7), "left", -KW, -9.0),
        place(&creeper(cfg, &[[-6.0, 2.0], [-5.0, 7.0], [-6.4, 11.0]], rng, None, None, 1.7), "right", KW, -13.0),
    ]);
    parts.extend(
        [[-37.0 + 0.6, 2.0], [-8.0, -36.4], [28.0, -36.4], [6.0, 37.2], [-34.0, 34.0]]
            .into_iter()
            .map(|[x, y]| tuft(cfg, x, y, PH, rng, 2.8, None)),
    );
    parts.extend(
        [[-5.0, -31.0], [12.0, -18.6], [32.6, -8.0], [0.4, -13.4]].into_iter().map(|[x, y]| tuft(cfg, x, y, KF, rng, 2.4, None)),
    );
    parts.extend([[20.6, 33.0], [6.0, 9.6]].into_iter().map(|[x, y]| tuft(cfg, x, y, ZT, rng, 2.2, None)));
    let m = &union(&parts) ^ &bx(-KH, KH, -KH, KH, 0.0, 120.0);
    m
}

fn keep_debris(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (cx, cy) = ((WX0 + WX1) / 2.0, (WY0 + WY1) / 2.0);
    let mut parts = vec![heap(cfg, cx, cy, 8.3, 7.4, 5.4, KF, 1.2)];
    parts.extend([
        beam(cfg, v(cx - 5.4, cy - 3.4, KF + 2.4), v(cx + 5.0, cy + 2.6, KF + 9.4), 2.2, rng, [true, true], false, None, 0.0),
        beam(cfg, v(cx + 5.0, cy - 3.6, KF + 2.6), v(cx - 3.0, cy + 4.0, KF + 7.6), 2.0, rng, [true, true], false, None, 0.0),
    ]);
    for V3([a, b, s]) in [
        v(-4.6, 3.6, 3.6),
        v(0.4, 4.8, 3.0),
        v(4.8, 3.6, 3.2),
        v(6.0, -1.0, 2.8),
        v(1.2, -4.4, 3.8),
        v(-3.6, -5.0, 2.8),
        v(-6.2, -1.0, 3.2),
        v(-1.6, 0.6, 3.4),
        v(2.6, 0.4, 2.6),
    ] {
        parts.push(block(cfg, cx + a, cy + b, KF + 5.2 - 0.36 * a.hypot(b), s, rng, 25.0));
    }
    &union(&parts) ^ &bx(cx - 9.4, cx + 9.4, cy - 8.6, cy + 6.0 + 2.6, KF, 60.0)
}
