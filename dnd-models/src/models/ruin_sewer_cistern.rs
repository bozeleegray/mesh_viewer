//! ruin_sewer_cistern
use crate::geom::{linspace, v};
use crate::kits::infernal::{bone, horned_skull};
use crate::kits::ruin::{column_stump, crack, drum, flags, gap, tuft};
use crate::kits::ruin_props::{barrel, wooden_crate};
use crate::kits::sewer::{
    BED, CW, HW, KERB, RD, SEAT, WALK, WATER, bond, brick_wall, bricks, foot, pipe, rat, relieving, rib, rungs, side, slime,
    sockets, spill, stream,
};
use crate::kits::underdark::filled;
use crate::kits::village::{
    G, T, arange, bx, cone, cyl, cyl_x, cyl_y, diff, hull, minmax, relief_slab, rod, sphere, torus, union,
};
use crate::kits::village_arch::column;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// hall half side
const C: f64 = 1.5 * G;
/// pool half side
const P: f64 = 19.0;
/// pool water level
const PW: f64 = 2.8;
/// the openings lie on grid lines, 12.7 mm off the middle
const OFF: f64 = G / 2.0;
/// pillar axes
const PX: f64 = 10.5;
/// pillar springing
const ZP: f64 = 26.0;
/// opening: clear width and height above the walkway
const OW: f64 = 33.0;
/// opening: clear width and height above the walkway
const OH: f64 = 34.0;
/// sluice plane
const SX: f64 = 27.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 227;
    let mut rng = Rng::new(seed);
    // outer wall face to the pillar axis
    let d = C - PX;
    // bays between pillars and wall ribs
    let rw = (d - T - RD - 2.9) / 2.0;
    let (frame, groove) = sluice_frame(cfg);
    // u = -y
    let left = hall_wall(
        cfg,
        &[[-38.0, 48.0], [8.0, 48.0], [14.0, 40.0], [20.0, 31.0], [27.0, 22.0], [33.0, 16.0], [38.0, 14.0]],
        &mut rng,
        -OFF,
        None,
        48.0,
    );
    let left = union(&[left.clone(), rib(cfg, PX, d, ZP, 34.0, 4.4, Some(rw)), slime(6.8, 34.0, 8.0, 1.6)]);
    let keep = union(&[
        bx(-60.0, -OFF - 8.0, -2.0, 9.0, 0.0, 27.0),
        bx(-60.0, -OFF - 11.5, -2.0, 9.0, 0.0, 31.0),
        bx(-OFF + 7.0, 60.0, -2.0, 9.0, 0.0, 33.0),
        bx(-OFF + 10.0, 60.0, -2.0, 9.0, 0.0, 37.0),
    ]);
    // u = y
    let right = hall_wall(
        cfg,
        &[
            [-38.0, 20.0],
            [-32.0, 24.0],
            [-25.0, 26.0],
            [-20.0, 22.0],
            [-4.0, 28.0],
            [2.0, 38.0],
            [8.0, 44.0],
            [20.0, 47.0],
            [38.0, 48.0],
        ],
        &mut rng,
        -OFF,
        Some(&keep),
        48.0,
    );
    let right = relieving(cfg, &right, 22.5, 22.0, 32.0, 2.2);
    let right = union(&[
        right.clone(),
        rib(cfg, PX, d, ZP, 40.0, 4.4, Some(rw)),
        rungs(cfg, 23.5, WALK + 3.2, 42.0, 6.0),
        slime(29.5, 36.0, 9.0, 1.6),
    ]);
    // u = -x
    let (p, bore, gr) = pipe(cfg, 24.0, 27.0, 4.0, 3.8, true);
    let back = brick_wall(
        cfg,
        2.0 * C,
        Some(&[[-38.0, 48.0], [-22.0, 46.0], [-12.0, 48.0], [-3.0, 42.0], [3.0, 40.0], [9.0, 46.0], [20.0, 48.0], [38.0, 48.0]]),
        &mut rng,
        T,
        Some(48.0),
        0.05,
    );
    let back = relieving(cfg, &relieving(cfg, &back, -18.0, 24.0, 36.0, 2.2), 18.0, 24.0, 36.0, 2.2);
    let back = diff(&back, &[crack(cfg, &[[1.0, 41.0], [-1.5, 33.0], [1.5, 24.0], [-1.0, 14.0]], 0.0, 0.7)]);
    let back = union(
        &[
            vec![diff(&union(&[back.clone(), p]), &[bore])],
            gr,
            vec![
                rib(cfg, -PX, d, ZP, 40.0, 4.4, Some(rw)),
                rib(cfg, PX, d, ZP, 34.0, 4.4, Some(rw)),
                slime(24.0, 23.0, 7.0, 2.2),
                slime(-25.0, 34.0, 9.0, 1.6),
                slime(-22.6, 31.0, 5.0, 1.6),
                slime(1.0, 30.0, 6.0, 1.6),
            ],
        ]
        .concat(),
    );
    let front = brick_wall(
        cfg,
        2.0 * C,
        Some(&[
            [-38.0, 14.0],
            [-30.0, 13.0],
            [-22.0, 10.0],
            [-6.0, 9.0],
            [8.0, 10.0],
            [16.0, 13.0],
            [27.0, 12.0],
            [33.0, 17.0],
            [38.0, 20.0],
        ]),
        &mut rng,
        T,
        Some(48.0),
        0.05,
    );
    let cr = cfg.pick(2.5, 2.6);
    let pil = [[-PX, PX], [PX, PX], [-PX, -PX]]
        .into_iter()
        .map(|[x, y]| column(cfg, x, y, PW - 1.0, ZP + 0.02, cr, 0.9))
        .collect::<Vec<_>>();
    let top = [[-PX, PX], [PX, PX], [-PX, -PX]]
        .into_iter()
        .map(|[x, y]| {
            &(&bx(x - 2.95, x + 2.95, y - 1.8, y + 1.8, ZP - 0.01, ZP + 2.0)
                + &bx(x - 1.8, x + 1.8, y - 2.95, y + 2.95, ZP - 0.01, ZP + 2.0))
                + &bx(x - 2.4, x + 2.4, y - 2.4, y + 2.4, ZP - 0.01, ZP + 4.4)
        })
        .collect::<Vec<_>>();
    let arches = vec![arch(cfg, [-PX, PX], [PX, PX], 3.6, 2.9, 3.0), arch(cfg, [-PX, -PX], [-PX, PX], 3.6, 2.9, 3.0)];
    let spr = vec![
        springer(cfg, 90.0, rw, 44.0, 3.6, 2.9).translate(-PX, PX, 0.0),
        springer(cfg, 180.0, rw, 40.0, 3.6, 2.9).translate(-PX, PX, 0.0),
        springer(cfg, 90.0, rw, 38.0, 3.6, 2.9).translate(PX, PX, 0.0),
        springer(cfg, 0.0, rw, 44.0, 3.6, 2.9).translate(PX, PX, 0.0),
        springer(cfg, 270.0, 7.6, 48.0, 3.6, 2.9).translate(PX, PX, 0.0),
        springer(cfg, 180.0, rw, 34.0, 3.6, 2.9).translate(-PX, -PX, 0.0),
        springer(cfg, 270.0, rw, 40.0, 3.6, 2.9).translate(-PX, -PX, 0.0),
        springer(cfg, 0.0, 7.6, 42.0, 3.6, 2.9).translate(-PX, -PX, 0.0),
    ];
    let stump = vec![
        column_stump(cfg, PX, -PX, PW - 0.6, 11.0, cr, &mut rng),
        drum(cfg, 3.6, -4.2, PW + 0.2, cr, 7.0, 35.0),
        drum(cfg, -4.4, -13.4, PW - 0.2, cr, 5.0, 100.0),
    ];
    let dress = vec![
        Some(raft(1.0, 5.4, 24.0)),
        Some(barrel(cfg, -32.0, -31.6, SEAT, 2.3, 5.6, false)),
        Some(barrel(cfg, -26.6, -33.0, SEAT, 2.3, 5.6, true)),
        Some(wooden_crate(cfg, -32.6, -25.6, SEAT, 12.0, 4.0)),
        Some(spill(cfg, 28.0, 29.0, 6.6, 6.6, 3.4, &mut rng, 14, C)),
        Some(spill(cfg, 5.0, -31.6, 8.0, 4.2, 2.4, &mut rng, 14, C)),
        Some(bricks(
            cfg,
            &[[20.6, 27.0], [14.0, -26.0], [-9.0, -31.0], [31.0, 7.0], [-22.6, -29.0], [25.0, 14.0], [32.0, -31.4]],
            &mut rng,
            WALK,
        )),
        Some(rat(cfg, -25.4, -23.6, WALK, 60.0, 1.0)),
        if cfg.fdm { None } else { Some(rat(cfg, 20.4, -31.0, WALK, 200.0, 1.0)) },
        Some(rat(cfg, -17.0, 30.0, WALK, 10.0, 1.0)),
        if cfg.fdm { None } else { Some(rat(cfg, -20.0, 24.8, WALK, -20.0, 0.95)) },
        Some(horned_skull(cfg, 24.8, 5.4, SEAT, 1.7, 60.0, false)),
        Some(bone(cfg, v(27.5, 1.4, WALK + 0.25), v(30.4, 3.4, WALK + 0.25), 0.6)),
        Some(tuft(cfg, 33.8, 33.8, WALK, &mut rng, 3.0, None)),
        Some(tuft(cfg, -33.6, 33.6, WALK, &mut rng, 2.8, None)),
        Some(tuft(cfg, -34.0, -17.6, WALK, &mut rng, 2.6, None)),
        if cfg.fdm { None } else { Some(tuft(cfg, 13.0, -33.6, WALK, &mut rng, 2.8, None)) },
    ];
    let ends = [v(-C, OFF, 180.0), v(C, -OFF, 0.0)];
    // the slab stays flush under the openings
    let span = OW / 2.0 + 2.7;
    let feet = vec![
        foot(180.0, C, 2.0 * C, &[[-OFF - span, -OFF + span]]),
        foot(0.0, C, 2.0 * C, &[[-OFF - span, -OFF + span]]),
        foot(90.0, C, 2.0 * C, &[]),
        foot(270.0, C, 2.0 * C, &[]),
    ];
    let m = union(
        &[
            vec![
                diff(&hall_ground(cfg, &mut rng), &feet),
                side(&left, 180.0, C),
                side(&right, 0.0, C),
                side(&back, 90.0, C),
                side(&front, 270.0, C),
                frame,
            ],
            pil,
            top,
            arches,
            spr,
            stump,
            dress.into_iter().flatten().collect(),
        ]
        .concat(),
    );
    // the walls stand on the slab: reopen the channels under the two openings
    let ch = vec![
        bx(-C - 1.0, -C + T + 0.6, OFF - HW, OFF + HW, WATER, 12.0),
        bx(C - T - 0.6, C + 1.0, -OFF - HW, -OFF + HW, WATER, 12.0),
    ];
    let m = diff(&m, &[ch, vec![groove, sockets(cfg, &ends)]].concat());
    filled(vec![("base", m), ("sluice", sluice(cfg))])
}

/// Broken arch springer above a pillar at the origin, leaning out along ang.
fn springer(cfg: &Cfg, ang: f64, r: f64, top: f64, w: f64, rf: f64) -> Manifold {
    let th = top.to_radians();
    let m = &bx(0.0, rf + r * (1.0 - th.cos()), -w / 2.0, w / 2.0, ZP - 0.01, ZP + r * th.sin())
        - &cyl_y(rf + r, ZP, r, -w, w, cfg.seg(96));
    let g = gap(cfg);
    let n = if cfg.fdm { 0 } else { ((r * th / 2.8).round_ties_even() as i64).max(2) };
    let mut js = (1..n)
        .map(|k| {
            bx(r - 1.0, r + 0.4, -w, w, -g / 2.0, g / 2.0)
                .rotate(0.0, top * k as f64 / n as f64, 0.0)
                .rotate(0.0, 0.0, 180.0)
                .translate(rf + r, 0.0, ZP)
        })
        .collect::<Vec<_>>();
    if !cfg.fdm {
        js.push(bx(0.0, 60.0, 0.2, w, ZP + r * th.sin() - 1.7, 99.0));
    }
    diff(&m, &js).rotate(0.0, 0.0, ang)
}

/// Whole round arch between two pillars at a and b (x, y), with voussoir joints.
fn arch(cfg: &Cfg, a: [f64; 2], b: [f64; 2], w: f64, rf: f64, th: f64) -> Manifold {
    let d = (b[0] - a[0]).hypot(b[1] - a[1]);
    let r = d / 2.0 - rf;
    let s = cfg.seg(128);
    let m = &bx(0.0, d, -w / 2.0, w / 2.0, ZP - 0.01, ZP + r * 0.62)
        + &(&cyl_y(d / 2.0, ZP, r + th, -w / 2.0, w / 2.0, s) ^ &bx(0.0, d, -w, w, ZP - 0.01, 99.0));
    let m = &m - &cyl_y(d / 2.0, ZP, r, -w, w, s);
    let g = gap(cfg);
    let mut js = Vec::new();
    for k in 1..(if cfg.fdm { 1 } else { 9 }) {
        let t = 180.0 * k as f64 / 9.0;
        for [ya, yb] in [[-w, -w / 2.0 + 0.35], [w / 2.0 - 0.35, w]] {
            js.push(bx(r - 1.0, r + th + 1.0, ya, yb, -g / 2.0, g / 2.0).rotate(0.0, -t, 0.0).translate(d / 2.0, 0.0, ZP));
        }
    }
    let key = bx(d / 2.0 - 1.2, d / 2.0 + 1.2, -w / 2.0 - 0.4, w / 2.0 + 0.4, ZP + r - 0.01, ZP + r + th + 0.5);
    let m = union(&[diff(&m, &js), key]);
    m.rotate(0.0, 0.0, (b[1] - a[1]).atan2(b[0] - a[0]).to_degrees()).translate(a[0], a[1], 0.0)
}

/// Stone ring of a hall opening (face-local), flush outside, 0.5 mm proud inside. keep: what is left of it.
fn ring(cfg: &Cfg, u: f64, keep: Option<&Manifold>) -> Manifold {
    let (g, rw) = (gap(cfg), 2.6);
    let m = &pointed_shape(cfg, u, 0.0, OW, WALK + OH, 0.0, T + 0.5, rw, None)
        - &pointed_shape(cfg, u, -1.0, OW, WALK + OH + 1.0, -1.0, T + 2.0, 0.0, None);
    let zs = WALK + OH - OW * 3.0_f64.sqrt() / 2.0;
    let mut js = Vec::new();
    for [ya, yb] in [[-1.0, 0.35], [T + 0.15, T + 2.0]] {
        for a in arange(5.0, 60.0, 7.5) {
            for [s, rot] in [[1.0, -(180.0 - a)], [-1.0, -a]] {
                js.push(bx(OW - 0.5, OW + rw + 1.0, ya, yb, -g / 2.0, g / 2.0).rotate(0.0, rot, 0.0).translate(
                    u + s * OW / 2.0,
                    0.0,
                    zs,
                ));
            }
        }
        js.extend([4.0, 8.0, zs].into_iter().map(|z| bx(u - OW, u + OW, ya, yb, z - g / 2.0, z + g / 2.0)));
    }
    let m = diff(&m, if cfg.fdm { &[] } else { &js });
    keep.map_or(m.clone(), |k| &m ^ k)
}

fn hall_wall(cfg: &Cfg, prof: &[[f64; 2]], rng: &mut Rng, op: f64, keep: Option<&Manifold>, z1: f64) -> Manifold {
    let m = brick_wall(cfg, 2.0 * C, Some(prof), rng, T, Some(z1), 0.05);
    let grown = pointed_shape(cfg, op, WALK - 8.0, OW, OH + 8.0, -1.0, T + 2.0, 2.55, None);
    union(&[&m - &grown, ring(cfg, op, keep)])
}

fn hall_ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let g = gap(cfg);
    let [_, bl] = bond(cfg);
    let chans = |w: f64, z0: f64| {
        vec![bx(-C - 1.0, -P + 0.5, OFF - w, OFF + w, z0, z0 + 20.0), bx(P - 0.5, C + 1.0, -OFF - w, -OFF + w, z0, z0 + 20.0)]
    };
    let pool = |w: f64, z0: f64| bx(-P - w, P + w, -P - w, P + w, z0, z0 + 20.0);
    let lim = bx(-C, C, -C, C, 0.0, WALK);
    let m = bx(-C, C, -C, C, 0.0, WALK - 0.4);
    let pave = &flags(cfg, -C, C, -C, C, WALK - 1.4, WALK, rng, 6.8, 0.12, cfg.pick(0.25, 0.0), None)
        - &union(&[vec![pool(KERB, 0.0)], chans(HW + KERB, 0.0)].concat());
    let kerb = &union(&[vec![pool(KERB - g, WALK - 1.4)], chans(HW + KERB - g, WALK - 1.4)].concat()) ^ &lim;
    let us = arange(-C + bl / 2.0, C, bl).into_iter().map(|u| u).collect::<Vec<_>>();
    let mut kj = Vec::new();
    for u in us.iter().copied() {
        if u.abs() < P - 0.6 {
            kj.extend([
                bx(u - g / 2.0, u + g / 2.0, -P - KERB, P + KERB, WALK - 0.4, 20.0),
                bx(-P - KERB, P + KERB, u - g / 2.0, u + g / 2.0, WALK - 0.4, 20.0),
            ]);
        }
        if u > P + KERB + 1.0 {
            kj.extend([
                bx(u - g / 2.0, u + g / 2.0, -OFF - HW - KERB, -OFF + HW + KERB, WALK - 0.4, 20.0),
                bx(-u - g / 2.0, -u + g / 2.0, OFF - HW - KERB, OFF + HW + KERB, WALK - 0.4, 20.0),
            ]);
        }
    }
    let m = union(&[m.clone(), pave, diff(&kerb, &kj)]);
    let m = diff(&m, &[vec![pool(0.0, PW - 0.6)], chans(HW, BED)].concat());
    // brick joints on the pool and channel sides
    let grown = &union(&[vec![pool(0.35, PW + 0.1)], chans(HW + 0.35, WATER)].concat()) ^ &bx(-C, C, -C, C, 0.0, WALK - 1.0);
    let mut js = if cfg.fdm { Vec::new() } else { vec![4.0, 6.0] }
        .into_iter()
        .map(|z| bx(-C, C, -C, C, z - g / 2.0, z + g / 2.0))
        .collect::<Vec<_>>();
    for (i, [za, zb]) in
        (if cfg.fdm { vec![[PW, WALK - 1.0]] } else { vec![[PW, 4.0], [4.0, 6.0], [6.0, WALK - 1.0]] }).into_iter().enumerate()
    {
        for u in us.iter().copied() {
            let v_ = u + (if i % 2 != 0 { bl / 2.0 } else { 0.0 });
            js.extend([bx(v_ - g / 2.0, v_ + g / 2.0, -C, C, za, zb), bx(-C, C, v_ - g / 2.0, v_ + g / 2.0, za, zb)]);
        }
    }
    let m = diff(&m, &[&union(&js) ^ &grown]);
    let st = if cfg.draft { 1.2 } else { 0.55 };
    let n = (2.0 * C / st) as i64 + 1;
    let xs = linspace(-C, C, n as usize).collect::<Vec<_>>();
    let env = |x: f64, y: f64| ((C - x.abs().max(y.abs())) / 2.0).clamp(0.0, 1.0);
    let depth = cfg.pick(0.2, 0.28);
    let wav = |x: f64, y: f64| depth * (x * 1.5 + (y * 0.8).sin()).sin() * (y * 1.2 + 0.6 * (x * 0.7).sin()).cos();
    // rings under the inflow
    let pz = |x: f64, y: f64| {
        let r = (x + P - 2.5).hypot(y - OFF);
        PW + wav(x, y) * 0.8 + 0.4 * (r * 1.7).cos() * (-r / 7.0).exp()
    };
    let m = union(&[
        m,
        &relief_slab(&xs, &xs, PW - 1.2, pz) ^ &pool(0.3, PW - 1.3),
        &relief_slab(&xs, &xs, BED - 0.5, |x, y| WATER + env(x, y) * wav(x, y)) ^ &union(&chans(HW + 0.3, BED - 0.6)),
    ]);
    // the inflow runs over the lip into the pool; the outflow leaves through a low weir with a notch
    let lip = vec![
        (v(-P - 0.6, OFF, WATER - 0.7), 1.0),
        (v(-P + 0.6, OFF, WATER - 0.9), 1.0),
        (v(-P + 1.7, OFF, PW + 0.3), 1.0),
        (v(-P + 2.3, OFF, PW - 0.6), 1.05),
    ];
    let weir = bx(P - 1.6, P + 0.6, -OFF - HW - 0.3, -OFF + HW + 0.3, PW - 0.7, WATER + 0.1);
    // two steps down into the pool, front left
    let steps = (0..2)
        .map(|k| bx(-6.0, 2.6, -P - 0.3, -P + 2.0 * (k + 1) as f64, PW - 0.7, WALK - 1.7 * (k + 1) as f64))
        .collect::<Vec<_>>();
    union(&[vec![m, stream(&lip, CW - 0.3, 1.0), weir], steps].concat())
}

/// Two grooved stone posts beside the outflow channel, tied into the kerbs: (solid, groove cutter).
fn sluice_frame(cfg: &Cfg) -> (Manifold, Manifold) {
    let f = 0.35;
    let ti = cfg.pick(1.6, 1.8);
    let mut posts = Vec::new();
    for s in [-1.0, 1.0] {
        let [ya, yb] = minmax(-OFF + s * HW, -OFF + s * (HW + 4.6));
        posts.extend([
            bx(SX - 2.6, SX + 2.6, ya, yb, WALK - 1.0, 21.0),
            hull(&[
                bx(
                    SX - 3.2,
                    SX + 3.2,
                    if s > 0.0 { ya } else { ya - 0.6 },
                    if s > 0.0 { yb + 0.6 } else { yb },
                    WALK - 0.4,
                    WALK + 1.4,
                ),
                bx(SX - 2.6, SX + 2.6, ya, yb, WALK + 1.4, WALK + 2.0),
            ]),
        ]);
    }
    let groove = bx(SX - ti / 2.0 - f, SX + ti / 2.0 + f, -OFF - HW - 1.6, -OFF + HW + 1.6, 5.2, 40.0);
    (union(&posts), groove)
}

/// Gate of boards with iron straps, a yoke that rests on the posts, a threaded stem and a hand wheel.
fn sluice(cfg: &Cfg) -> Manifold {
    let ti = cfg.pick(1.6, 1.8);
    let g = gap(cfg);
    let w = HW + 1.2;
    let y0 = -OFF;
    let (zb, zt) = (5.6, 17.0);
    let boards = bx(SX - ti / 2.0, SX + ti / 2.0, y0 - w, y0 + w, zb, zt);
    let js = [-1.0, 1.0]
        .into_iter()
        .flat_map(|s| {
            arange(zb + 2.8, zt - 1.0, 2.8).into_iter().map(move |z| {
                bx(SX + s * ti / 2.0 - 0.3, SX + s * ti / 2.0 + 0.3, y0 - w - 1.0, y0 + w + 1.0, z - g / 2.0, z + g / 2.0)
            })
        })
        .collect::<Vec<_>>();
    // straps and stem pass between the posts
    let yb = HW - 0.6;
    let mut st = [-yb + 1.4, yb - 1.4]
        .into_iter()
        .map(|o| bx(SX - ti / 2.0 - 0.5, SX + ti / 2.0 + 0.5, y0 + o - 0.8, y0 + o + 0.8, zb + 0.4, zt - 0.4))
        .collect::<Vec<_>>();
    st.extend([-1.0, 1.0].into_iter().flat_map(|s| {
        [-yb + 1.4, yb - 1.4].into_iter().flat_map(move |o| {
            [zb + 2.0, 11.2, zt - 2.0].into_iter().map(move |z| sphere(0.55, 12).translate(SX + s * (ti / 2.0 + 0.45), y0 + o, z))
        })
    }));
    let mut stem = vec![cyl(SX, y0, zt - 1.0, 1.15, 14.0, 32)];
    stem.extend(
        arange(17.4, 20.6, cfg.pick(1.0, 1.5))
            .into_iter()
            .map(|z| &cone(SX, y0, z, 1.15, 1.45, 0.35, 32) + &cone(SX, y0, z + 0.34, 1.45, 1.15, 0.35, 32)),
    );
    let yoke = vec![
        bx(SX - 1.7, SX + 1.7, y0 - HW - 4.2, y0 + HW + 4.2, 21.05, 23.6),
        bx(SX - 2.2, SX + 2.2, y0 - 2.4, y0 + 2.4, 21.05, 24.6),
    ];
    let (zc, r) = (30.6, 4.8);
    let q = cfg.seg(64);
    let rr = cfg.pick(0.7, 0.85);
    let rim = torus(r, rr, 14, q).rotate(0.0, 90.0, 0.0).translate(SX, y0, zc);
    let spokes = [22.5, 67.5, 112.5, 157.5]
        .map(f64::to_radians)
        .to_vec()
        .into_iter()
        .map(|a| {
            rod(
                v(SX, y0 - (r + 1.7) * a.cos(), zc - (r + 1.7) * a.sin()),
                v(SX, y0 + (r + 1.7) * a.cos(), zc + (r + 1.7) * a.sin()),
                cfg.pick(0.55, 0.7),
                14,
            )
        })
        .collect::<Vec<_>>();
    let hub = cyl_x(y0, zc, 1.6, SX - 1.3, SX + 1.3, 32);
    union(&[vec![diff(&boards, &js)], st, stem, yoke, vec![rim, hub], spokes].concat())
}

fn raft(x: f64, y: f64, ang: f64) -> Manifold {
    let mut lg = [-2.7, -0.9, 0.9, 2.7]
        .into_iter()
        .enumerate()
        .map(|(k, o)| rod(v(-5.0 + 0.4 * (k % 2) as f64, o, 0.0), v(5.0 - 0.5 * ((k + 1) % 2) as f64, o, 0.0), 0.95, 16))
        .collect::<Vec<_>>();
    lg.extend([-1.0, 1.0].into_iter().map(|s| bx(s * 3.2 - 0.6, s * 3.2 + 0.6, -3.6, 3.6, 0.3, 1.5)));
    union(&lg).rotate(0.0, 0.0, ang).translate(x, y, PW + 0.3)
}
