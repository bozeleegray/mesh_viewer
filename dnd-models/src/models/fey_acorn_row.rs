//! Sprites' Acorn Row (#1585), 3x1: five acorn houses on a mossy, hollow log whose tunnel is 31 mm high. Each has a cap of its own;
//! that of the middle one lifts off a furnished room. Leaf porches, two ladders, bracket fungi. A snail climbs the log, and a
//! squirrel, whose nuts these were, looks out of a knothole. Pieces: row, cap.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::fey::*;
use crate::kits::folk::Local;
use crate::kits::jungle::leaf;
use crate::kits::underdark::{ball, bracket, filled, lathe, polar, rock, stool};
use crate::kits::village::{bx, chain, cyl_y, diff, hull, prism, torus, union, warped_column};
use crate::kits::village_dome::seat_plug;
use crate::kits::village_organic::leaf as porch_leaf;
use crate::kits::village_props::ladder;
use crate::kits::village_terrain::moss_plate;
use crate::rng::Rng;
use crate::sdf::{add, Op};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Axis of the log: it lies along X, a little behind the middle, for the ladders in front.
const YL: f64 = 1.2;
const ZL: f64 = 14.0;
/// Half width and height of the log above its axis, and those of the tunnel.
const LOG: [f64; 2] = [10.6, 22.0];
const HOLLOW: [f64; 2] = [8.2, 19.4];
/// Ends of the log.
const END: f64 = 33.0;
/// Half the plate.
const HALF: [f64; 2] = [37.9, 12.5];
/// Foot of the acorns, just under the top of the log.
const Z0: f64 = 34.0;
/// Middle house: radius, height to its cap, floor and radius of the room.
const MID: [f64; 4] = [6.6, 13.0, 37.5, 4.9];

/// The acorns: x, radius, height to the cap.
const NUTS: [[f64; 3]; 5] = [[-27.2, 5.0, 11.5], [-14.4, 5.6, 9.5], [0.0, MID[0], MID[1]], [14.4, 5.5, 11.0], [27.2, 5.1, 8.8]];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1585);
    let mut parts = vec![log(cfg, &mut rng)];
    let mut row = Vec::new();
    for (i, &[x, r, h]) in NUTS.iter().enumerate() {
        let nut = Round { x, y: YL, prof: vec![[Z0, 0.6 * r], [Z0 + 0.25 * h, 0.89 * r], [Z0 + 0.55 * h, r], [Z0 + h, 0.96 * r]] };
        if i == 2 {
            parts.push(middle(cfg, &nut));
            continue;
        }
        let (mut on, mut cuts) = (vec![nut.solid(cfg, 0.0, Z0, Z0 + h + 0.1), cap(cfg, i, r).translate(x, YL, Z0 + h)], Vec::new());
        let turn = [12.0, -14.0, 0.0, 8.0, -12.0][i];
        for [a, z, q] in [[turn, 0.42 * h + 1.2, 0.36 * r], [turn + 62.0, 0.62 * h, 0.2 * r], [turn - 58.0, 0.55 * h, 0.23 * r], [172.0, 0.55 * h, 0.27 * r]] {
            let [ring, recess] = nut.sprite_door(cfg, a, Z0 + z, q);
            on.push(ring);
            cuts.push(recess);
        }
        // the ring goes on after the recess is cut
        let house = &diff(&union(&on[..2]), &cuts) + &union(&on[2..]);
        row.push(house);
    }
    parts.extend(row);
    parts.push(porches(cfg));
    parts.push(greenery(cfg, &mut rng));
    parts.push(rock(cfg, &squirrel(cfg, &Local(v(7.6, -8.4, 16.4), M3::ID, 1.0)), 0.14));
    // it climbs: its feet are on the log, its head is up
    let up = M3([v(-1.0, 0.0, 0.0), v(0.0, 0.0, -1.0), v(0.0, -1.0, 0.0)]);
    parts.push(rock(cfg, &snail(cfg, &Local(v(-14.6, on_log(18.0, -1.0).0[1] + 0.1, 18.0), up, 0.85)), 0.13));
    let keep: Vec<[f64; 4]> = vec![[-END - 1.0, END + 1.0, YL - 11.0, YL + 11.0]];
    let ladders = [[-27.2, -11.8, 2.4], [14.4, -11.8, 2.4]];
    parts.push(moss_plate(cfg, HALF[0], HALF[1], &mut rng, &ladders, &keep, 20.0, 10.0, [400.0, 300.0], 1.6, 1.4, [1.5, 0.8]));
    let row = &union(&parts) ^ &bx(-HALF[0], HALF[0], -HALF[1], HALF[1], 0.0, 80.0);
    filled(vec![("row", row), ("cap", lift_off_cap(cfg))])
}

/// Outline [y, z] of the log or its hollow: a rounded arch, widest at the axis; `rough` moves it outward.
fn outline([a, b]: [f64; 2], n: usize, rough: impl Fn(f64) -> f64) -> Vec<[f64; 2]> {
    let e = 2.0 / 2.6;
    (0..n)
        .map(|k| 2.0 * PI * k as f64 / n as f64)
        .map(|t| {
            let (s, c) = t.sin_cos();
            let q = rough(t);
            [YL + a * c.signum() * c.abs().powf(e) + q * c, ZL + b * s.signum() * s.abs().powf(e) + q * s]
        })
        .collect()
}

/// Point of the log at height z, at x = 0, in front (`side` -1) or behind (1), with its normal.
fn on_log(z: f64, side: f64) -> (V3, V3) {
    let q = ((z - ZL) / LOG[1]).clamp(-1.0, 1.0);
    let w = (1.0 - q.abs().powf(2.6)).powf(1.0 / 2.6);
    let n = v(0.0, side * w.powf(1.6) / LOG[0], q.signum() * q.abs().powf(1.6) / LOG[1]);
    (v(0.0, YL + side * (LOG[0] * w + 0.3), z), n.unit())
}

/// The hollow log with furrowed bark, knotholes and bracket fungi. The furrows run along it.
fn log(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let deep = cfg.pick(0.35, 0.3);
    let bark = move |t: f64| deep * (1.0 + 0.65 * (31.0 * t).sin() + 0.35 * (17.0 * t + 1.0).sin());
    let n = if cfg.draft { 200 } else { 400 };
    let body = prism(&outline(LOG, n, bark), -END, END);
    // both ends are broken: a second, longer length with gaps between its splinters
    let tail = &prism(&outline([LOG[0] - 0.7, LOG[1] - 0.7], n, |_| 0.0), -END - 1.8, END + 1.8);
    // on FDM the gaps are narrower, so that no splinter ends thinner than 1 mm
    let [below, above] = cfg.choose([1.2, 1.5], [0.6, 0.85]);
    let gaps: Vec<Manifold> = (0..9)
        .flat_map(|k| {
            let z = 4.0 + 3.7 * k as f64 + rng.uniform(-0.6, 0.6);
            // the last gap would leave a thin strip along the top
            let sides: &[f64] = if cfg.fdm && k == 8 { &[] } else { &[-1.0, 1.0] };
            sides.iter().map(|&s| hull(&[bx(s * (END + 0.1) - 0.05, s * (END + 0.1) + 0.05, -14.0, 14.0, z, z + 0.3), bx(s * (END + 2.0) - 0.05, s * (END + 2.0) + 0.05, -14.0, 14.0, z - below, z + above)])).collect::<Vec<_>>()
        })
        .collect();
    let body = &union(&[body, diff(tail, &gaps)]) ^ &bx(-40.0, 40.0, -14.0, 14.0, GROUND - 0.3, 40.0);
    let holes = [[-21.0, 24.0, 1.9, -1.0], [7.6, 16.4, 2.9, -1.0], [22.6, 13.0, 2.3, -1.0], [-17.0, 15.0, 3.0, 1.0], [2.0, 25.0, 2.0, 1.0], [19.0, 18.0, 2.6, 1.0]];
    let (mut rims, mut cuts) = (Vec::new(), vec![prism(&outline(HOLLOW, 160, |_| 0.0), -END - 3.0, END + 3.0)]);
    for [x, z, r, side] in holes {
        let y = on_log(z, side).0[1];
        rims.push(torus(r + 0.5, 0.9, 14, cfg.seg(40)).rotate(90.0, 0.0, 0.0).translate(x, y - side * 0.2, z));
        cuts.push(if side < 0.0 { cyl_y(x, z, r, -14.0, YL - 3.0, cfg.seg(36)) } else { cyl_y(x, z, r, YL + 3.0, 14.0, cfg.seg(36)) });
    }
    let fungi = [[-7.4, 11.0, 2.2, -1.0], [-5.6, 14.2, 1.7, -1.0], [28.4, 21.0, 2.1, -1.0], [-26.0, 24.0, 2.3, 1.0], [-23.0, 27.4, 1.8, 1.0], [10.0, 12.0, 2.3, 1.0], [28.0, 25.0, 2.0, 1.0]];
    let fungi = fungi.map(|[x, z, r, side]| bracket(cfg, x, on_log(z, side).0[1] - 0.3 * side, z, r, if side < 0.0 { 0.0 } else { 180.0 }));
    // the fungi are cut off at the plate's edge, not in the hollow
    diff(&union(&[vec![body], rims, fungi.to_vec()].concat()), &cuts)
}

/// The middle house: a round open door, two windows, a room with a bed, a stool and a shelf.
fn middle(cfg: &Cfg, nut: &Round) -> Manifold {
    let [r, h, floor, inner] = MID;
    let top = Z0 + h;
    let room = lathe(cfg, &[[0.0, floor], [inner - 0.9, floor], [inner, floor + 2.6], [inner, top + 1.0], [0.0, top + 1.0]], 0.0, YL, 0.0, 64);
    let (mut frames, mut cuts, mut bars) = (Vec::new(), vec![room], Vec::new());
    for [a, z, q, glazed] in [[0.0, floor + 3.4, 2.4, 0.0], [105.0, floor + 5.2, 1.3, 1.0], [-110.0, floor + 4.6, 1.5, 1.0]] {
        let [frame, pane, bar] = nut.window(cfg, a, z, q);
        // the frame of so small a window is narrower
        frames.push(&frame ^ &nut.solid(cfg, 0.55, Z0 + 1.0, top - 0.4));
        cuts.push(pane);
        if glazed > 0.0 {
            bars.push(&bar ^ &(&nut.solid(cfg, -0.3, Z0, top) - &nut.solid(cfg, -1.4, Z0 - 1.0, top + 1.0)));
        }
    }
    let shell = diff(&union(&[vec![nut.solid(cfg, 0.0, Z0, top)], frames].concat()), &cuts);
    let bed = union(&[
        hull(&[bx(-2.9, 2.9, YL + 1.2, YL + 4.4, floor - 0.3, floor + 1.6), bx(-2.6, 2.6, YL + 1.5, YL + 4.4, floor + 2.0, floor + 2.1)]),
        ball(cfg, 1.9, YL + 2.8, floor + 2.3, 1.1, [0.8, 1.2, 0.7], 16),
        bx(-3.0, 0.6, YL + 1.0, YL + 4.4, floor + 0.6, floor + 2.5),
    ]);
    let shelf = hull(&[bx(-4.9, -3.0, YL - 1.6, YL + 0.8, floor + cfg.pick(5.0, 4.7), floor + 5.8), bx(-4.9, -4.8, YL - 1.6, YL + 0.8, floor + 3.0, floor + 3.1)]);
    let goods = union(&[bed, shelf, ball(cfg, -3.8, YL - 0.4, floor + 6.4, 0.8, [1.0; 3], 14), stool(cfg, 2.6, YL - 1.6, floor, 1.8, 1.1)]);
    let goods = &goods ^ &lathe(cfg, &[[0.0, floor - 0.3], [r - 1.2, floor - 0.3], [r - 1.2, top - 2.3], [0.0, top - 2.3]], 0.0, YL, 0.0, 64);
    union(&[vec![shell, goods], bars].concat())
}

/// Caps of the houses, on z = 0 over a nut of radius r: a bent nightcap, two tiers, scales with a stalk, folded petals, a twist.
fn cap(cfg: &Cfg, kind: usize, r: f64) -> Manifold {
    let brim = |top: f64| vec![[0.0, -0.3], [0.94 * r, -0.3], [0.94 * r, 0.0], [1.1 * r, 0.16 * r], [1.1 * r, 0.3 * r], [0.94 * r, 0.3 * r + 0.4], [0.94 * r, top], [0.0, top]];
    let at = |x: f64, z: f64| v(x * r, 0.0, z * r);
    match kind {
        0 => {
            // a nightcap: the tip bends over and ends in a bead
            let line = [at(0.0, 0.3), at(0.02, 0.75), at(0.08, 1.2), at(0.24, 1.62), at(0.5, 1.86), at(0.74, 1.8)];
            union(&[
                lathe(cfg, &brim(0.36 * r), 0.0, 0.0, 0.0, 48),
                &chain(&line, &[0.92 * r, 0.68 * r, 0.47 * r, 0.31 * r, 0.21 * r, 0.16 * r], cfg.seg(32)) ^ &bx(-2.0 * r, 2.0 * r, -2.0 * r, 2.0 * r, 0.1, 4.0 * r),
                ball(cfg, 0.8 * r, 0.0, 1.76 * r, 0.24 * r, [1.0; 3], 16),
            ])
        }
        1 => &lathe(
            cfg,
            &[[0.0, -0.3], [0.94, -0.3], [0.94, 0.0], [1.1, 0.16], [1.1, 0.26], [0.62, 0.62], [0.6, 0.76], [0.82, 0.98], [0.82, 1.06], [0.34, 1.4], [0.2, 1.52], [0.2, 1.62], [0.0, 1.62]].map(|[a, z]| [a * r, if z < 0.0 { z } else { z * r }]),
            0.0,
            0.0,
            0.0,
            48,
        ) + &ball(cfg, 0.0, 0.0, 1.76 * r, 0.27 * r, [1.0; 3], 18),
        2 => {
            // as on an oak: rows of scales
            let dome = lathe(cfg, &[vec![[0.0, -0.01], [0.96 * r, -0.01], [1.06 * r, 0.12 * r]], linspace(0.0, 1.5, 14).map(|t| [1.06 * r * t.cos(), 0.12 * r + 0.62 * r * t.sin()]).collect(), vec![[0.0, 0.74 * r]]].concat(), 0.0, 0.0, 0.0, 64);
            let mut out = vec![dome];
            for (i, t) in [0.12, 0.45, 0.8, 1.15f64].into_iter().enumerate() {
                let (q, z) = (0.95 * r * t.cos(), 0.12 * r + 0.6 * r * t.sin());
                let n = (2.0 * PI * q / (0.38 * r)).round().max(5.0);
                out.extend((0..n as usize).map(|k| polar(0.0, 0.0, q, 360.0 * (k as f64 + 0.5 * (i % 2) as f64) / n)).map(|[x, y]| ball(cfg, x, y, z, 0.2 * r, [1.0, 1.0, 0.7], 12)));
            }
            out.push(chain(&[at(0.0, 0.6), at(0.02, 0.95), at(0.16, 1.2)], &[0.17 * r, 0.14 * r, 0.17 * r], cfg.seg(16)));
            // nothing hangs below the rim
            &union(&out) ^ &bx(-2.0 * r, 2.0 * r, -2.0 * r, 2.0 * r, -0.01, 4.0 * r)
        }
        3 => union(&[
            petals(cfg, &[[-0.3, 0.92 * r, 0.0], [0.16 * r, 1.07 * r, 0.04 * r], [0.32 * r, 1.08 * r, 0.05 * r], [0.66 * r, 0.82 * r, 0.05 * r], [0.92 * r, 0.42 * r, 0.03 * r], [1.0 * r, 0.24 * r, 0.0]], 6, 0.12 * r),
            chain(&[at(0.0, 0.85), at(-0.04, 1.2), at(-0.2, 1.42), at(-0.38, 1.34)], &[0.16 * r, 0.14 * r, 0.13 * r, 0.16 * r], cfg.seg(16)),
        ]),
        _ => {
            // a twist of whipped cream
            let prof = [[-0.3, 0.92 * r], [0.16 * r, 1.05 * r], [0.34 * r, 1.05 * r], [0.7 * r, 0.8 * r], [1.1 * r, 0.44 * r], [1.5 * r, 0.16 * r]];
            let f = |a: f64, z: f64| crate::kits::underdark::profile(&prof, z) * (1.0 + 0.07 * (5.0 * a + 190.0 * z / r).to_radians().cos());
            let (nz, nt) = if cfg.draft { (14, 60) } else { (44, 200) };
            union(&[warped_column(f, -0.3, 1.5 * r, nz, nt), ball(cfg, 0.0, 0.0, 1.52 * r, 0.24 * r, [1.0; 3], 16)])
        }
    }
}

/// The cap of the middle house, with a plug that drops into its room.
fn lift_off_cap(cfg: &Cfg) -> Manifold {
    let top = Z0 + MID[1];
    let [plug, hollow] = seat_plug(cfg, 0.0, YL, top, MID[3], 2.0);
    diff(&union(&[plug, cap(cfg, 2, MID[0]).translate(0.0, YL, top)]), &[hollow])
}

/// Foot and top [y, z] of the ladders. They lean on the widest part of the log, so that their rails are not sunk in its bark.
const LADDER: [[f64; 2]; 2] = [[-11.7, GROUND - 0.2], [-8.2, 36.6]];

/// Leaf porches before the doors and two ladders up to them.
fn porches(cfg: &Cfg) -> Manifold {
    let mut out = Vec::new();
    for (i, [x, r, _]) in NUTS.into_iter().enumerate() {
        // a porch with a ladder is longer: it lies on both rails
        let ladder_here = i == 0 || i == 3;
        // the leaf grows out of the moss at the foot of the nut
        let y = YL - 0.55 * r;
        out.push(porch_leaf(cfg, v(x, y, 35.4), -90.0, 14.0, if ladder_here { 4.6 } else { 3.7 }));
        out.push(chain(&[v(x, y, 34.4), v(x, y - 3.2, 35.8)], &[1.1, 0.8], cfg.seg(14)));
        if ladder_here {
            let [foot, top] = LADDER.map(|[y, z]| [x, y, z]);
            out.push(ladder(cfg, foot, top, 3.4, 11, 0.5, 0.45, 1.6));
        }
    }
    union(&out)
}

/// Moss round the feet of the houses, a creeper along either side of the log.
fn greenery(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out: Vec<Manifold> = NUTS.iter().map(|&[x, r, _]| ball(cfg, x, YL, 34.6, 0.86 * r, [1.0, 1.0, 0.42], 28)).collect();
    for x in [-20.8, -7.2, 7.4, 20.8] {
        out.push(ball(cfg, x, YL + rng.uniform(-1.5, 1.5), 35.6, 2.4, [1.3, 1.5, 0.5], 20));
    }
    let hang = |x0: f64, x1: f64, side: f64, zs: &[f64]| {
        let n = zs.len();
        let ts = linspace(0.0, 1.0, 8 * n);
        ts.map(|t| {
            let q = t * (n - 1) as f64;
            let i = (q as usize).min(n - 2);
            let (p, normal) = on_log(zs[i] + (zs[i + 1] - zs[i]) * (q - i as f64), side);
            (p + v(x0 + (x1 - x0) * t, 0.0, 0.0), normal)
        })
        .collect::<Vec<_>>()
    };
    out.push(creeper(cfg, &hang(-10.0, 4.5, -1.0, &[31.0, 26.0, 22.5, 24.5, 28.0]), rng, 3, 2.6));
    out.push(creeper(cfg, &hang(18.4, 31.0, -1.0, &[30.0, 27.0, 28.5, 30.5]), rng, 3, 2.6));
    out.push(creeper(cfg, &hang(-31.0, -8.0, 1.0, &[14.0, 19.0, 21.5, 27.0, 32.0]), rng, 3, 2.8));
    out.push(creeper(cfg, &hang(6.0, 31.0, 1.0, &[31.0, 27.0, 28.5, 22.0, 12.0]), rng, 3, 2.8));
    for [x, z, r, side] in [[-3.4, 23.2, 1.8, -1.0], [25.0, 28.6, 1.8, -1.0], [-14.0, 24.6, 2.4, 1.0], [23.0, 25.4, 2.2, 1.0], [6.4, 31.0, 1.9, 1.0], [-30.0, 9.0, 1.9, -1.0]] {
        let (p, n) = on_log(z, side);
        out.push(daisy(cfg, p + v(x, 0.0, 0.0), n, r, 7, 0.0));
    }
    // a broad leaf at each end of the log's back
    let (p, n) = on_log(6.0, 1.0);
    out.extend([-24.0, 26.0].map(|x| leaf(cfg, p + v(x, 0.0, 0.0), n, v(0.3, 0.0, 1.0), 5.0, 3.4)));
    union(&out)
}

/// Squirrel that looks out of a knothole at the origin of l, its cheeks full, its paws on the rim. It faces -Y.
fn squirrel(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.0], [1.6, 1.7, 1.55]), 0.1),
        add(l.ell([0.0, -1.35, -0.35], [0.75, 0.8, 0.6]), 0.2),
        add(l.sphere([0.0, -2.1, -0.15], cfg.pick(0.3, 0.42)), 0.05),
        // the body goes down behind the wall of the log
        add(l.cone([0.0, 0.6, -0.6], [0.0, 1.6, -4.2], 1.5, 1.9), 0.4),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.95, -0.85, -0.6], 0.85), 0.2));
        o.push(add(l.cone([s * 0.8, 0.2, 1.1], [s * 1.15, 0.35, 2.3], 0.55, cfg.pick(0.3, 0.5)), 0.12));
        o.push(add(l.tube(&[[s * 1.0, 1.0, -1.8], [s * 1.3, -0.4, -2.3], [s * 1.1, -1.7, -2.4]], &[0.6, 0.55, 0.55]), 0.1));
        if !cfg.fdm {
            o.push(add(l.sphere([s * 0.8, -1.2, 0.35], 0.28), 0.03));
        }
    }
    o
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }

    /// The rails, 1 mm thick, stand out of the bark at every height, and still touch the log.
    #[test]
    fn the_ladders_are_not_sunk_in_the_log() {
        use super::*;
        let [[y0, z0], [y1, z1]] = LADDER;
        let gaps: Vec<f64> = linspace(z0 + 1.0, 35.0, 60).map(|z| on_log(z, -1.0).0[1] - (y0 + (y1 - y0) * (z - z0) / (z1 - z0))).collect();
        let least = gaps.iter().copied().fold(f64::MAX, f64::min);
        assert!((0.2..0.45).contains(&least), "{least}");
    }

    /// The tunnel is 30 mm high in the clear, and its wall is thick enough all round.
    #[test]
    fn a_figure_enters_the_log() {
        use super::*;
        let cut = outline(HOLLOW, 160, |_| 0.0);
        let clear = cut.iter().map(|p| p[1]).fold(0.0, f64::max) - GROUND;
        assert!(clear > 30.0, "{clear}");
        let bark = outline(LOG, 400, |_| 0.0);
        let gap = |p: &[f64; 2]| bark.iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::MAX, f64::min);
        let thin = cut.iter().map(gap).fold(f64::MAX, f64::min);
        assert!(thin > 2.0, "{thin}");
    }

    /// FDM: hardly any of the surface is thinner than 1 mm. What is left are the edges of grooves, feet and dents.
    #[test]
    fn small_parts_are_not_too_thin_for_fdm() {
        use super::*;
        let cfg = &Cfg { fdm: true, ..Cfg::default() };
        let check = |name: &str, m: &Manifold, most: f64| {
            let thin = crate::check::thin_share(cfg, m);
            println!("{name}: {thin:.4}");
            assert!(thin < most, "{name}: {thin}");
        };
        let end = &log(cfg, &mut Rng::new(1585)) ^ &bx(END + 0.05, 40.0, -14.0, 14.0, 0.0, 40.0);
        check("broken end of the log", &end, 0.19);
        assert!(end.volume() > 20.0, "{}", end.volume());
    }
}
