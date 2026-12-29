//! Fallen City and Sewers (#211), batch 2: Ruined Amphitheater (#215), 3x3, one piece of solid scenery. Tiers in a half
//! circle at the back rise from the orchestra to a terrace that fills the square corners. Two passages lead in from the
//! sides between tiers and stage, one under a whole gate arch, one between its broken jambs. The stage in front has a
//! scene wall that still stands to the left of its middle door and falls away to the right. The right part of the tiers
//! has slid down into a slope of rubble with a level spot.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::v;
use crate::kits::ruin::{
    Hole, PH, STOREY, block, column_stump, course, courses, creeper, drum, flags, gap, paving_plate, pits_spalls, rubble,
    sector, tuft, wall,
};
use crate::kits::ruin_props::{ZF, campfire, jar, pebbles, place, skull};
use crate::kits::steppe_camp::bedroll;
use crate::kits::underdark::filled;
use crate::kits::village::{G, T, bx, cyl, diff, hull, rod, sphere, union};
use crate::kits::village_arch::column;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Plate half side and outer faces of the walls.
const C: f64 = 1.5 * G;
const W: f64 = 36.6;
/// Center of the half circle, on the axis of the building.
const CY: f64 = -10.0;
/// Tiers: radius of the riser and height of the top. A tier is 14 mm deep: a 25 mm base set against the next riser has its
/// middle on the stone.
const TIERS: [[f64; 2]; 3] = [[11.0, 8.0], [25.0, 14.0], [39.0, 20.0]];
/// End wall of the tiers, front of the stage, top of the stage.
const YT: f64 = -4.0;
const YS: f64 = -19.4;
const ZS: f64 = 7.0;
/// The collapsed part of the tiers, in degrees about the center.
const FALL: [f64; 2] = [8.0, 66.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(215);
    let rng = &mut rng;
    let mut parts = vec![
        paving_plate(cfg, C, C, rng, 6.4),
        flags(cfg, -W + 1.0, W - 1.0, YS - 0.6, 2.0, PH - 0.5, ZF, rng, 5.8, 0.12, 0.25, None),
        mosaic(cfg),
        diff(&tiers(cfg, rng), &[sector(cfg, 10.0, 80.0, FALL[0], FALL[1], ZF - 0.4, 60.0).translate(0.0, CY, 0.0)]),
        slide(cfg, rng),
    ];
    parts.extend(tier_walls(cfg, rng));
    parts.extend(gates(cfg, rng));
    parts.extend(stage(cfg, rng));
    parts.extend(leavings(cfg, rng));
    let m = &union(&parts) ^ &bx(-C, C, -C, C, 0.0, 80.0);
    let pits = (0..18).map(|_| v(rng.uniform(-34.0, 12.0), -W - 0.3, rng.uniform(5.0, 34.0))).collect::<Vec<_>>();
    filled(vec![("theater", diff(&m, &pits_spalls(cfg, &pits, &[], rng, 1.0)))])
}

/// Floor of the orchestra: a disc with two rings and eight rays.
fn mosaic(cfg: &Cfg) -> Manifold {
    let (s, g, top) = (cfg.seg(96), cfg.pick(0.4, 0.6), ZF + 0.4);
    let ring = |r: f64| diff(&cyl(0.0, 0.0, top - 0.4, r + g / 2.0, 2.0, s), &[cyl(0.0, 0.0, 0.0, r - g / 2.0, 9.0, s)]);
    let mut cuts = vec![ring(6.0), ring(2.4)];
    cuts.extend((0..8).map(|k| bx(2.4, 6.0, -g / 2.0, g / 2.0, top - 0.4, top + 1.0).rotate(0.0, 0.0, 22.5 + 45.0 * k as f64)));
    diff(&cyl(0.0, 0.0, PH - 0.4, 7.0, top - PH + 0.4, s), &cuts).translate(0.0, CY, 0.0)
}

/// The tiers as one solid: rounded nosings, radial joints, a groove where the feet of the next row stood, two stairs.
fn tiers(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(160);
    let lim = bx(-W + 1.6, W - 1.6, YT + 1.0, W - 1.6, 0.0, 60.0);
    let (g, dep) = (gap(cfg), cfg.pick(0.4, 0.45));
    let far = 70.0;
    let (mut body, mut cuts, mut steps) = (Vec::new(), Vec::new(), Vec::new());
    for (k, [r, z]) in TIERS.into_iter().enumerate() {
        let next = TIERS.get(k + 1).map_or(far, |t| t[0]);
        let below = if k == 0 { ZF } else { TIERS[k - 1][1] };
        body.push(diff(&cyl(0.0, 0.0, PH - 0.5, far, z - PH + 0.5, s), &[cyl(0.0, 0.0, 0.0, r, 60.0, s)]));
        // the nosing stands 0.6 mm out over a 45-degree chamfer
        let nose = hull(&[cyl(0.0, 0.0, z - 1.2, r + 1.0, 1.2, s), cyl(0.0, 0.0, z - 2.2, r + 1.0, 0.1, s)]);
        body.push(diff(
            &nose,
            &[
                cyl(0.0, 0.0, 0.0, r - 0.6, 60.0, s),
                Manifold::cylinder(1.02, r + 0.42, r - 0.6, s as i32, false).translate(0.0, 0.0, z - 2.21),
            ],
        ));
        // joints of the seat stones
        let n = ((180.0_f64.to_radians() * r / cfg.pick(7.5, 11.0)).round() as i64).max(5);
        for i in 0..=n {
            let a = 180.0 * (i as f64 + rng.uniform(-0.16, 0.16)) / n as f64;
            let end = if k == 2 { r + 9.0 } else { next };
            cuts.push(bx(r - 2.0, end, -g / 2.0, g / 2.0, z - dep, z + 0.05).rotate(0.0, 0.0, a));
        }
        cuts.push(diff(
            &cyl(0.0, 0.0, z - dep, r + 6.6 + g, dep + 0.05, s),
            &[cyl(0.0, 0.0, 0.0, r + 6.6, 60.0, s)],
        ));
        // stairs of three risers, let into the tier
        for a in [80.0, 122.0] {
            let da = (2.8 / r).to_degrees();
            cuts.push(sector(cfg, r - 2.0, r + 4.2, a - da, a + da, below + 0.05, z + 1.0));
            let h = (z - below) / 3.0;
            for j in 0..2 {
                let from = r + 2.1 * j as f64;
                steps.push(sector(cfg, from, r + 4.4, a - da - 0.3, a + da + 0.3, PH, below + h * (j + 1) as f64));
            }
        }
        // corners knocked off the nosing
        for _ in 0..cfg.choose(5, 3) {
            let a = rng.uniform(68.0, 146.0_f64).to_radians();
            let q = rng.uniform(1.0, 1.9);
            cuts.push(sphere(q, 7).rotate(0.0, 0.0, rng.uniform(0.0, 90.0)).translate(
                (r - 0.6) * a.cos(),
                (r - 0.6) * a.sin(),
                z + 0.4,
            ));
        }
    }
    &union(&[vec![diff(&union(&body), &cuts)], steps].concat()).translate(0.0, CY, 0.0) ^ &lim
}

/// What is left of the right part: a slope of rubble from the orchestra up to the terrace, with a level spot.
fn slide(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zf = |x: f64, y: f64| {
        let (r, a) = (x.hypot(y - CY), (y - CY).atan2(x).to_degrees());
        if !(FALL[0] - 1.0..FALL[1] + 1.4).contains(&a) || r < 7.5 {
            return 0.0;
        }
        let h = ((r - 7.5) * 0.42).min(13.4) + 0.7 * (x * 0.6 + 1.0).sin() * (y * 0.5).cos();
        (h - (x - 31.0).max(0.0) * 0.9).max(0.4)
    };
    let area = [2.0, W - 1.2, YT + 1.0, W - 1.2];
    rubble(cfg, &zf, area, rng, cfg.choose(80, 45), [2.0, 4.6], PH + 0.6, &[[21.4, 8.4, 12.3, 6.4]], 0.5, &[])
}

/// The walls round the tiers with blind arches, broken to a parapet, and the two end walls beside the orchestra.
fn tier_walls(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let n = courses(cfg, 27.0);
    let blind = |u: f64| Hole { u, z0: 4.4, w: 7.6, h: 12.8, arch: true, ..Default::default() };
    let crack = |u: f64| vec![[u, 24.0], [u + 1.4, 18.0], [u - 0.8, 11.0], [u + 0.6, 4.0]];
    let back = wall(
        cfg, 2.0 * W, PH, n, rng,
        &[[-W, 21.0], [-27.0, 20.5], [-20.0, 27.0], [-6.0, 27.0], [0.0, 23.0], [8.0, 20.5], [15.0, 27.0], [W, 29.0]],
        &[blind(-24.0), blind(-8.0), blind(8.0), blind(24.0)], 1, T, T, &[crack(-15.6), crack(16.6)], true,
    );
    let (l, cy) = (W - YT, (W + YT) / 2.0);
    // u = -y + cy
    let left = wall(
        cfg, l, PH, n, rng, &[[-20.3, 29.0], [-12.0, 27.0], [-5.0, 21.0], [3.0, 21.0], [9.0, 27.0], [20.3, 24.0]],
        &[blind(-12.6), blind(0.4), blind(13.4)], 2, T, T, &[crack(-6.2)], true,
    );
    // u = y - cy; it bulged out with the slide
    let right = wall(
        cfg, l, PH, n, rng, &[[-20.3, 9.4], [-3.0, 9.0], [4.0, 9.4], [7.6, 20.5], [20.3, 22.0]],
        &[blind(13.4)], 1, T, T, &[crack(6.6)], true,
    );
    let ne = cfg.choose(4, 3);
    let le = W - 9.4;
    let ex = 9.4 + le / 2.0;
    let end_l = wall(cfg, le, PH, ne, rng, &[[-13.6, 17.0], [-2.4, 17.0], [-0.6, 9.4], [13.6, 9.4]], &[], 0, T, T, &[], true);
    let end_r = wall(cfg, le, PH, ne, rng, &[[-13.6, 9.4], [-9.0, 6.0], [2.0, 5.6], [13.6, 9.0]], &[], 1, T, T, &[], true);
    // the arches are blind: a skin behind the wall closes them where the tiers are lower
    let skin = |us: &[f64]| union(&us.iter().map(|u| bx(u - 5.0, u + 5.0, T - 0.8, T + 0.7, PH, 19.4)).collect::<Vec<_>>());
    let vine = creeper(cfg, &[[-16.0, PH], [-17.4, 8.0], [-15.2, 14.0], [-17.0, 21.0]], rng, None, None, 1.7);
    let vine2 = creeper(cfg, &[[15.6, PH], [17.0, 7.0], [15.2, 13.0], [16.8, 19.0]], rng, None, None, 1.7);
    let vine3 = creeper(cfg, &[[7.0, PH], [5.8, 8.0], [7.6, 14.0], [6.4, 20.0]], rng, None, None, 1.7);
    vec![
        place(&union(&[back, vine, vine2, skin(&[-24.0, -8.0, 8.0, 24.0])]), "back", 0.0, W),
        place(&union(&[left, vine3, skin(&[-12.6, 0.4, 13.4])]), "left", -W, cy),
        place(&union(&[right, skin(&[13.4])]), "right", W, cy),
        place(&end_l, "front", -ex, YT),
        place(&end_r, "front", ex, YT),
    ]
}

/// The gate walls of the two passages: whole on the left, broken jambs on the right with the arch on the ground.
fn gates(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let n = (STOREY / course(cfg)).round() as i64;
    let (l, cy, t) = (YT - YS + 1.0, (YT + YS) / 2.0, 4.4);
    let hole = Hole { z0: ZF, w: 11.0, h: 30.0, arch: true, door: true, ..Default::default() };
    let left = wall(cfg, l, PH, n, rng, &[], &[hole], 0, t, 0.0, &[vec![[6.8, 24.0], [6.0, 17.0], [7.2, 9.0]]], true);
    let right = wall(
        cfg, l, PH, n, rng, &[[-8.2, 23.0], [-5.6, 21.0], [-5.0, 12.0], [5.0, 12.0], [5.6, 28.0], [8.2, 31.0]], &[hole], 1, t, 0.0,
        &[], true,
    );
    let vine = creeper(cfg, &[[-6.9, ZF], [-6.4, 11.0], [-7.2, 19.0], [-6.6, 27.0]], rng, None, None, 1.7);
    let mut out = vec![place(&union(&[left, vine]), "left", -W, cy), place(&right, "right", W, cy)];
    for [x, y, s] in [[29.6, -8.6, 3.8], [27.0, -15.4, 3.2], [31.6, -14.6, 2.8], [24.4, -8.0, 2.4]] {
        out.push(block(cfg, x, y, ZF + 0.25 * s, s, rng, 14.0));
    }
    out
}

/// The stage with its trap, and the scene wall behind it with three doors.
fn stage(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let n = (STOREY / course(cfg)).round() as i64;
    let door = |u: f64| Hole { u, z0: ZS, w: 7.0, h: 20.0, door: true, ..Default::default() };
    let scene = wall(
        cfg, 2.0 * W, PH, n, rng,
        &[[-W, 24.0], [-33.6, 31.0], [-30.0, 38.0], [9.6, 38.0], [11.6, 32.0], [15.0, 23.0], [20.0, 16.0], [28.0, 12.0], [W, 9.6]],
        &[door(-22.0), Hole { z0: ZS, w: 11.0, h: 28.0, arch: true, door: true, ..Default::default() }, door(22.0)],
        1, T, T, &[vec![[-15.8, 38.0], [-14.6, 34.0], [-16.4, 30.0]], vec![[10.0, 22.0], [11.6, 15.0], [9.8, 8.0]]], true,
    );
    let masks = [mask(cfg, false).translate(-12.0, 0.0, 22.0), mask(cfg, true).translate(-31.4, 0.0, 19.0)];
    let vine = creeper(cfg, &[[31.6, PH], [30.2, 6.0], [32.0, 11.0]], rng, None, None, 1.7);
    let scene = union(&[vec![scene, vine], masks.to_vec()].concat());
    let (l, cy) = (YS + W + 0.4, (YS + 0.4 - W) / 2.0);
    let side_l = wall(cfg, l, PH, courses(cfg, 24.0), rng, &[[-8.8, 13.0], [-2.0, 16.0], [8.8, 24.0]], &[], 1, T, T, &[], true);
    let side_r = wall(cfg, l, PH, courses(cfg, 24.0), rng, &[[-8.8, 9.6], [0.0, 9.0], [8.8, 13.0]], &[], 0, T, T, &[], true);
    // platform: a front of framed panels, and the trap with its ladder
    let mut deck = union(&[
        bx(-W + 1.6, W - 1.6, -W + 1.6, YS, PH - 0.5, ZS - 0.4),
        flags(cfg, -W + 1.6, W - 1.6, -W + 1.6, YS, ZS - 1.0, ZS, rng, 6.0, 0.1, 0.2, None),
        bx(-W + 1.6, W - 1.6, YS - 1.0, YS + 0.6, ZS - 1.1, ZS),
    ]);
    let panels = [-31.0, -24.2, -17.4, -10.6, 10.6, 17.4, 24.2, 31.0];
    deck = diff(&deck, &panels.map(|x| bx(x - 2.4, x + 2.4, YS - 0.8, YS + 1.0, ZF + 0.6, ZS - 1.6)));
    let (tx, ty) = (18.0, -24.6);
    deck = diff(&deck, &[bx(tx - 3.4, tx + 3.4, ty - 2.8, ty + 2.8, PH + 0.6, ZS + 1.0)]);
    let mut out = vec![place(&scene, "front", 0.0, -W), place(&side_l, "left", -W, cy), place(&side_r, "right", W, cy), deck];
    for (k, x) in panels.into_iter().enumerate() {
        if k != 5 {
            out.push(sphere(1.0, 16).scale(1.0, 0.6, 1.0).translate(x, YS - 0.8, (ZF + ZS - 1.0) / 2.0));
        }
    }
    // rim of the trap, its lid thrown back and the ladder
    let e = cfg.pick(0.8, 1.1);
    out.push(diff(
        &bx(tx - 3.4 - e, tx + 3.4 + e, ty - 2.8 - e, ty + 2.8 + e, ZS - 0.6, ZS + 0.4),
        &[bx(tx - 3.4, tx + 3.4, ty - 2.8, ty + 2.8, 0.0, 20.0)],
    ));
    let r = cfg.pick(0.5, 0.65);
    for x in [tx - 1.6, tx + 1.6] {
        out.push(rod(v(x, ty + 1.0, PH + 0.4), v(x, ty - 2.9, ZS + 2.6), r, 12));
    }
    for z in [4.6, 6.6, 8.6] {
        let y = ty + 1.0 - 3.9 * (z - PH - 0.4) / (ZS + 2.2 - PH);
        out.push(rod(v(tx - 1.6, y, z), v(tx + 1.6, y, z), r, 12));
    }
    let g = cfg.pick(0.35, 0.5);
    let lid = diff(
        &bx(-3.4, 3.4, -2.8, 2.8, 0.0, 1.1),
        &[-1.1, 1.1].map(|x| bx(x - g / 2.0, x + g / 2.0, -9.0, 9.0, 0.75, 2.0)),
    );
    let lid = union(&[lid, bx(-2.9, 2.9, 1.0, 2.0, 1.0, 1.6), bx(-2.9, 2.9, -2.0, -1.0, 1.0, 1.6)]);
    out.push(lid.rotate(0.0, 0.0, 14.0).translate(tx + 9.0, ty + 0.6, ZS - 0.1));
    // two steps from the orchestra
    out.push(bx(-5.0, 5.0, YS - 0.2, YS + 2.0, PH, (ZF + ZS) / 2.0));
    // columns before the scene wall, their beam still up on the left
    let y = -30.6;
    for x in [-31.4, -12.0] {
        out.push(column(cfg, x, y, ZS - 0.5, 31.02, 1.6, 0.9));
    }
    out.push(union(&[bx(-34.4, -9.2, -W + 1.8, y + 2.4, 31.0, 33.4), bx(-34.8, -8.8, -W + 1.8, y + 2.9, 32.7, 34.0)]));
    out.push(column_stump(cfg, 11.4, y, ZS, 11.0, 1.7, rng));
    out.push(drum(cfg, 25.6, -31.0, ZS, 1.8, 6.0, 12.0));
    out.push(drum(cfg, 9.0, -25.6, ZS, 1.8, 4.6, 128.0));
    for [x, y, s] in [[30.6, -30.6, 3.4], [15.4, -32.2, 3.0], [33.0, -26.4, 2.6], [20.6, -32.4, 2.4]] {
        out.push(block(cfg, x, y, ZS + 0.25 * s, s, rng, 16.0));
    }
    out
}

/// Mask of the tragic or the comic actor as relief on the face plane y = 0, about 6 wide and 8 high.
fn mask(cfg: &Cfg, glad: bool) -> Manifold {
    let s = cfg.seg(36);
    let ball = |x: f64, y: f64, z: f64, a: [f64; 3]| sphere(1.0, 16).scale(a[0], a[1], a[2]).translate(x, y, z);
    let mut on = vec![
        sphere(1.0, s).scale(3.0, 1.7, 3.9),
        hull(&[ball(0.0, -1.6, 1.0, [0.4, 0.4, 0.4]), ball(0.0, -2.0, -0.3, [0.65, 0.5, 0.45])]),
    ];
    // locks of hair round the brow
    for k in 0..7 {
        let a = (15.0 + 25.0 * k as f64).to_radians();
        on.push(ball(3.0 * a.cos(), -0.4, 3.7 * a.sin(), [0.95, 0.95, 0.95]));
    }
    let tilt = if glad { -1.0 } else { 1.0 };
    let mut cuts = [-1.0, 1.0]
        .map(|q| sphere(1.0, 14).scale(0.8, 1.0, 0.5).rotate(0.0, q * tilt * 22.0, 0.0).translate(q * 1.3, -1.9, 0.9))
        .to_vec();
    let lip: Vec<Manifold> = [-1.5, -0.75, 0.0, 0.75, 1.5]
        .map(|x: f64| {
            let z = if glad { -2.1 + 0.36 * x * x } else { -1.3 - 0.36 * x * x };
            ball(x, -1.7, z, [0.45, 0.9, 0.5])
        })
        .to_vec();
    cuts.extend(lip.windows(2).map(hull));
    &diff(&union(&on), &cuts) ^ &bx(-5.0, 5.0, -4.0, 0.6, -5.0, 6.0)
}

/// Camp of later occupants on the stage, the last of the audience, weeds and stones on the plate.
fn leavings(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = vec![
        campfire(cfg, -21.4, -24.2, ZS, rng),
        bedroll(cfg, -30.4, -24.2, ZS - 0.15, 7.0, 1.5, 80.0),
        jar(cfg, -26.6, -27.4, ZS, 1.5, 4.2, 0.0, rng),
        // skulls on the seats, turned to the stage
        skull(-14.6, 1.4, TIERS[0][1] - 0.2, 1.35, 38.0),
        skull(-3.4, 19.4, TIERS[1][1] - 0.2, 1.35, 6.0),
        jar(cfg, -6.4, 20.2, TIERS[1][1], 1.3, 3.4, 1.0, rng),
        tuft(cfg, -28.0, 30.0, TIERS[2][1], rng, 3.0, None),
        tuft(cfg, 8.6, 31.8, TIERS[2][1], rng, 2.6, None),
        tuft(cfg, -20.0, 14.0, TIERS[1][1], rng, 2.6, None),
        tuft(cfg, -2.4, 4.5, TIERS[0][1], rng, 2.4, None),
        tuft(cfg, -31.0, -6.4, ZF, rng, 2.8, None),
        tuft(cfg, 20.6, -17.2, ZF, rng, 2.6, None),
    ];
    let seats = [[-17.0, 3.6], [-10.6, 8.6], [2.4, 21.0]];
    for (k, [x, y]) in seats.into_iter().enumerate() {
        out.push(block(cfg, x, y, TIERS[usize::from(k == 2)][1] + 0.5, 2.4, rng, 14.0));
    }
    out.extend(pebbles(cfg, &[[-9.6, -14.6], [11.0, -8.0], [13.6, -13.0], [17.4, -9.6], [-24.0, -15.0]], rng, [1.4, 2.4], ZF));
    out
}
