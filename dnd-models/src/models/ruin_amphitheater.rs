//! Fallen City and Sewers (#211), batch 2: Ruined Amphitheater (#215), 3x3, one piece of solid scenery. Tiers in a half
//! circle at the back rise from the orchestra to a terrace that fills the square corners. Two passages lead in from the
//! sides between tiers and stage, one under a whole gate arch, one between its broken jambs. The stage in front has a
//! scene wall that still stands to the left of its middle door and falls away to the right. The right part of the tiers
//! has slid down into a slope of rubble with a level spot.
//!
//! Detail pass (#2766): a goblin in cape and ruff plays tragedy on the stage and speaks to a skull. Its owner had kept his seat
//! in the front row for some centuries; now he climbs up to the stage without a head and gropes for it. On the tiers another
//! skeleton rests its chin in its hand and turns its thumb down.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{V3, basis, rot, v};
use crate::kits::bones::plain_skull;
use crate::kits::goblin::{self, Mood};
use crate::kits::limbs::FlatCone;
use crate::kits::place::{Local, two_bone};
use crate::kits::ruin::{
    Hole, PH, STOREY, block, column_stump, course, courses, creeper, drum, flags, gap, paving_plate, pits_spalls, rubble,
    sector, tuft, wall,
};
use crate::kits::ruin_props::{ZF, campfire, jar, pebbles, place, skull};
use crate::kits::steppe_camp::bedroll;
use crate::kits::underdark::filled;
use crate::kits::village::{G, T, bx, cyl, diff, hull, rod, solid, sphere, union};
use crate::kits::village_arch::column;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Ring, Sphere, add, sub};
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
    // they draw no random numbers, so everything else stays as it was
    parts.extend([tragedian(cfg), owner(cfg), critic(cfg)].map(|o| sculpted(cfg, &o)));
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

// ---------------------------------------------------------------- tonight's performance
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// Radius of a long bone.
fn bone(cfg: &Cfg) -> f64 {
    cfg.pick(0.5, 0.62)
}

/// The goblin on a fallen slab in the middle of the stage, facing the tiers (+Y): the skull on its right palm at the height of its
/// eyes, the other arm flung out, the mouth wide open.
fn tragedian(cfg: &Cfg) -> Vec<Op> {
    // x to its left, which is -X; z from the top of the slab
    let k = Local::new(v(1.2, -26.6, ZS + 0.6), rot(0.0, 0.0, 180.0), 1.0);
    let mut o = vec![add(k.cuboid_r([0.0, 0.0, -0.55], [3.4, 3.3, 0.7], 0.25, rot(0.0, 0.0, 4.0)), 0.0)];
    o.extend(trunk(&k));
    let mut toes = Vec::new();
    for (s, y) in [(-1.0, -0.8), (1.0, 1.0)] {
        let (hip, ankle) = (k.p(0.9 * s, 0.3, 4.3), k.p(1.45 * s, y, 0.95));
        let (knee, end) = two_bone(hip, ankle, 2.0, 2.0, k.dir(0.3 * s, -1.0, 0.0));
        o.push(add(Cone(hip, knee, 1.0, 0.7), 0.3));
        o.push(add(Cone(knee, end, 0.7, cfg.r_haft(0.45)), 0.12));
        // side +1 puts the big toe to the left of the foot: that is the right one
        let (body, det) = goblin::foot_ops(cfg, end, k.dir(0.25 * s, -1.0, 0.0), k.c[2], -s, 0.0, 0.8, knee - end);
        o.extend(body);
        toes.extend(det);
    }
    o.extend(toes);
    // belt, loincloth, and the cape in three folds down to the slab
    let t = cfg.pick(0.8, 1.1);
    let wide = k.dir(1.0, 0.0, 0.0);
    o.push(add(Ring(k.p(0.0, 0.2, 5.0), k.dir(0.0, 0.0, 1.0), 1.7, cfg.pick(0.34, 0.5)), 0.05));
    o.push(add(FlatCone::new(k.p(0.0, -1.3, 4.7), k.p(0.0, -1.7, 2.4), 1.0, 0.75, t, wide), 0.12));
    for x in [-1.15, 0.0, 1.15] {
        let back = if x == 0.0 { 0.35 } else { 0.0 };
        o.push(add(FlatCone::new(k.p(x, 1.1, 8.4), k.p(1.7 * x, 2.1 + back, 1.5), 0.95, 1.3, t, wide), 0.2));
    }

    // the right arm forward, the skull on its open hand and the fingers up its sides
    let skull = [-3.9, -5.0, 12.2];
    let palm = [skull[0], skull[1] + 0.1, skull[2] - 2.1];
    arm(cfg, &mut o, k.p(-1.8, -0.1, 8.7), k.p(palm[0], palm[1], palm[2] - 0.1), k.dir(-0.4, 0.0, -1.0));
    o.push(add(k.ell(palm, [1.0, 1.0, 0.5]), 0.15));
    let finger = cfg.r_feature(0.36);
    for a in [70.0_f64, 170.0, 215.0, 260.0] {
        let (s, c) = a.to_radians().sin_cos();
        let up = [skull[0] + 1.95 * c, skull[1] + 1.95 * s, skull[2] - 0.8];
        o.push(add(k.cone([palm[0] + 0.7 * c, palm[1] + 0.7 * s, palm[2]], up, finger, finger), 0.06));
    }
    // it looks the goblin in the face
    o.extend(plain_skull(cfg, k.p(skull[0], skull[1], skull[2]), k.r * rot(0.0, 0.0, 137.0), 0.9, None));

    // the left arm out and up, the fingers spread
    let (hand, out) = (k.p(5.0, 0.9, 12.0), k.dir(0.75, 0.1, 0.65));
    arm(cfg, &mut o, k.p(1.8, -0.1, 8.7), hand, k.dir(0.3, 0.3, -1.0));
    spread(cfg, &mut o, hand, out, k.dir(-0.65, 0.0, 0.75), 1.9);

    // neck, ruff, head
    o.push(add(k.cone([0.0, -0.1, 9.0], [0.0, -0.7, 11.0], 0.95, 0.9), 0.2));
    let c = k.p(0.0, -0.4, 9.9);
    o.push(add(Ring(c, k.dir(0.0, -0.15, 1.0), 1.5, 0.62), 0.05));
    let n = cfg.choose(14, 9);
    for i in 0..n {
        let (s, c) = (std::f64::consts::TAU * i as f64 / n as f64).sin_cos();
        let z = 9.9 + if i % 2 == 0 { 0.16 } else { -0.16 } + 0.3 * s;
        o.push(add(k.ell([2.05 * c, -0.4 + 2.05 * s, z], [0.5, 0.5, 0.6]), 0.04));
    }
    let h = Local::new(k.p(0.0, -0.8, 12.0), k.r * rot(0.0, 0.0, -32.0), 0.9);
    o.extend(goblin::head_ears(cfg, &h, Mood::Stare, [[3.5, 1.3, 1.5], [3.5, 1.3, 1.5]]));
    // in full voice, the tongue in the middle
    o.push(sub(h.ell([0.0, -2.0, -1.45], [0.95, 0.75, 0.68]), 0.06));
    o.push(add(h.ell([0.0, -1.6, -1.8], [0.5, 0.5, 0.3]), 0.04));
    o
}

/// Hips, belly and chest (those of `goblin::Trunk`).
fn trunk(k: &Local) -> [Op; 3] {
    [
        add(k.ell([0.0, 0.4, 4.5], [1.7, 1.45, 1.3]), 0.1),
        add(k.ell([0.0, -0.15, 5.9], [1.8, 1.75, 1.5]), 0.5),
        add(k.ell_r([0.0, -0.05, 7.8], [2.0, 1.45, 1.7], rot(9.0, 0.0, 0.0)), 0.5),
    ]
}

/// An arm of the goblin from the shoulder to the hand.
fn arm(cfg: &Cfg, o: &mut Vec<Op>, shoulder: V3, hand: V3, pole: V3) {
    let (elbow, wrist) = two_bone(shoulder, hand, 2.9, 2.9, pole);
    o.push(add(Cone(shoulder, elbow, 0.85, 0.58), 0.3));
    o.push(add(Cone(elbow, wrist, 0.6, cfg.r_haft(0.45)), 0.12));
}

/// A flat hand at c with its fingers spread toward `dir`; `across` runs from the little finger to the thumb.
fn spread(cfg: &Cfg, o: &mut Vec<Op>, c: V3, dir: V3, across: V3, len: f64) {
    let across = (across - dir * across.dot(dir)).unit();
    let r = cfg.r_feature(0.32);
    o.push(add(Ellipsoid(c + dir * 0.3, v(0.45, 0.85, 0.95), basis(dir, across)), 0.1));
    for x in cfg.choose(vec![-0.75, -0.25, 0.25, 0.75], vec![-0.7, 0.0, 0.7]) {
        o.push(add(Cone(c + dir * 0.6 + across * (0.8 * x), c + dir * (0.6 + len) + across * (1.9 * x), r, r), 0.05));
    }
    o.push(add(Cone(c + across * 0.5, c + dir * 0.7 + across * 1.8, r, r), 0.05));
}

/// Hips, spine and ribs of a skeleton: the hips at the origin of t, collarbones at z = 7.2, end of the neck at z = 8.8.
fn torso(cfg: &Cfg, t: &Local) -> Vec<Op> {
    let b = bone(cfg);
    let mut o = vec![
        add(t.ell([0.0, 0.1, 0.0], [1.6, 0.95, 0.85]), 0.0),
        add(t.vine(&[[0.0, 0.3, -0.4], [0.0, 0.5, 1.6], [0.0, 1.1, 4.0], [0.0, 1.0, 6.4], [0.0, 0.3, 8.8]], &[0.75; 5]), 0.1),
        // the dark of the chest that carries the ribs, breastbone, collarbones
        add(t.ell([0.0, -0.1, 5.1], [1.45, 1.3, 2.1]), 0.1),
        add(t.cone([0.0, -1.75, 3.9], [0.0, -1.55, 6.8], b, b), 0.1),
        add(t.cone([-2.4, 0.0, 7.2], [2.4, 0.0, 7.2], b, b), 0.15),
    ];
    for (z, r) in [(3.6, 1.55), (4.7, 1.75), (5.8, 1.75), (6.8, 1.5)] {
        o.push(add(Ring(t.p(0.0, -0.15, z), t.dir(0.0, -0.2, 1.0), r, cfg.pick(0.32, 0.4)), 0.04));
    }
    for s in [-1.0, 1.0] {
        o.push(add(t.ell([1.15 * s, 0.25, 0.55], [0.75, 0.6, 0.95]), 0.15));
    }
    o
}

/// Two bones from `root` to `end`, with knobs at the joints.
fn bones(cfg: &Cfg, o: &mut Vec<Op>, root: V3, end: V3, [l1, l2]: [f64; 2], pole: V3) {
    let b = bone(cfg);
    let (joint, end) = two_bone(root, end, l1, l2, pole);
    o.push(add(Sphere(root, 0.8), 0.1));
    o.push(add(Cone(root, joint, b, b), 0.08));
    o.push(add(Sphere(joint, 0.75), 0.1));
    o.push(add(Cone(joint, end, b, b), 0.08));
    o.push(add(Sphere(end, 0.65), 0.1));
}

/// A leg from the hip to a foot that points to -Y of k. `sole`: under the ankle; the foot goes 0.45 mm into the stone.
fn leg(cfg: &Cfg, o: &mut Vec<Op>, k: &Local, hip: V3, sole: [f64; 3]) {
    let [x, y, z] = sole;
    bones(cfg, o, hip, k.p(x, y, z + 0.9), [4.6, 4.6], k.dir(0.0, -0.4, 1.0));
    o.push(add(k.ell([x, y + 0.2, z + 0.15], [0.6, 0.65, 0.6]), 0.2));
    o.push(add(k.ell([x, y - 0.8, z + 0.1], [0.72, 1.1, 0.55]), 0.2));
    let r = cfg.pick(0.32, 0.5);
    for q in cfg.choose(vec![-0.5, 0.0, 0.5], vec![-0.42, 0.42]) {
        o.push(add(k.cone([x + 0.8 * q, y - 1.4, z + 0.2], [x + 1.2 * q, y - 2.0, z + 0.1], r, r), 0.05));
    }
}

/// The owner of the skull, one foot already on the stage: one hand feels the place where his head was, the other one gropes past
/// the goblin.
fn owner(cfg: &Cfg) -> Vec<Op> {
    // k has the axes and the zero of the building
    let k = Local::new(v(0.0, 0.0, 0.0), rot(0.0, 0.0, 0.0), 1.0);
    let t = Local::new(v(-0.4, -14.6, 12.4), rot(14.0, 0.0, 0.0), 1.0);
    let mut o = torso(cfg, &t);
    o.push(add(t.ell([0.0, 0.3, 8.9], [0.95, 0.9, 0.5]), 0.1));
    leg(cfg, &mut o, &k, t.p(-0.95, 0.0, -0.2), [-1.5, -12.4, ZF + 0.3]);
    leg(cfg, &mut o, &k, t.p(0.95, 0.0, -0.2), [1.3, -19.9, ZS - 0.1]);
    let far = v(-3.0, -21.2, 17.4);
    bones(cfg, &mut o, t.p(-2.4, 0.0, 7.2), far, [3.4, 3.2], v(-0.6, 0.0, -1.0));
    spread(cfg, &mut o, far, v(0.0, -1.0, -0.1).unit(), v(1.0, 0.0, 0.2), 1.6);
    let lost = t.p(0.9, 0.0, 11.4);
    bones(cfg, &mut o, t.p(2.4, 0.0, 7.2), lost, [3.4, 3.2], t.dir(1.0, 0.0, 0.2));
    spread(cfg, &mut o, lost, t.dir(-1.0, 0.0, -0.25), t.dir(0.0, -1.0, 0.0), 1.6);
    o
}

/// The critic on the edge of the second tier between the stairs, his feet on a stone: chin in his left hand, the right thumb down.
fn critic(cfg: &Cfg) -> Vec<Op> {
    let a = 107.0_f64;
    let (s, c) = a.to_radians().sin_cos();
    let [r, z] = TIERS[1];
    // -Y points to the orchestra, z = 0 is his seat
    let k = Local::new(v(r * c, CY + r * s, z), rot(0.0, 0.0, a - 90.0), 1.0);
    let t = Local::new(k.p(0.0, 1.9, 0.6), k.r * rot(42.0, 0.0, 0.0), 1.0);
    let mut o = torso(cfg, &t);
    o.push(add(k.cuboid_r([0.0, -3.7, -5.0], [2.7, 1.9, 1.5], 0.3, rot(0.0, 0.0, -5.0)), 0.0));
    for s in [-1.0, 1.0] {
        leg(cfg, &mut o, &k, k.p(0.95 * s, 1.7, 0.6), [1.3 * s, -2.9, -3.5]);
    }
    let h = Local::new(t.p(0.0, -0.2, 10.6), k.r * rot(5.0, 0.0, 0.0), 0.9);
    o.extend(plain_skull(cfg, h.c, h.r, h.s, None));
    o.push(add(h.ell([0.0, -1.25, -2.6], [1.05, 1.05, 0.5]), 0.08));
    // chin in hand
    let chin = k.p(0.9, -5.9, 5.3);
    bones(cfg, &mut o, t.p(2.4, 0.0, 7.2), chin, [3.4, 3.2], k.dir(0.2, 0.5, -1.0));
    o.push(add(Sphere(chin, 0.9), 0.1));
    // the verdict
    let fist = [-4.4, -7.6, 6.4];
    bones(cfg, &mut o, t.p(-2.4, 0.0, 7.2), k.p(fist[0], fist[1], fist[2]), [3.4, 3.2], k.dir(-0.5, 0.2, -1.0));
    o.push(add(k.ell(fist, [0.85, 1.05, 0.95]), 0.1));
    let down = [fist[0], fist[1] - 0.2, fist[2] - 2.5];
    o.push(add(k.cone([fist[0], fist[1] - 0.1, fist[2] - 0.4], down, cfg.r_haft(0.5), cfg.r_haft(0.45)), 0.1));
    if !cfg.fdm {
        // the fingers folded into the fist
        for z in [-0.35, 0.0, 0.35] {
            o.push(sub(k.cone([fist[0] - 0.7, fist[1] - 0.95, fist[2] + z], [fist[0] + 0.7, fist[1] - 0.95, fist[2] + z], 0.1, 0.1), 0.03));
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn bodies(m: &Manifold) -> usize {
        m.status().unwrap();
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// Each of the three is one body, rooted in the stone even where a flag has sunk, and clear of the others and of the props.
    #[test]
    fn the_show_goes_on() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let [actor, owner, critic] = [tragedian(cfg), owner(cfg), critic(cfg)].map(|o| sculpted(cfg, &o));
            for (name, m) in [("actor", &actor), ("owner", &owner), ("critic", &critic)] {
                assert_eq!(bodies(m), 1, "{name} {:?}, fdm {fdm}", bounds(m));
            }
            // the stage and the mosaic at the bottom of their joints
            let deck = bx(-20.0, 20.0, -34.0, YS, PH, ZS - 0.4);
            let floor = bx(-7.0, 7.0, -17.0, 0.0, PH, ZF);
            for (name, m, on) in [("actor", &actor, &deck), ("owner's front foot", &owner, &deck), ("owner's rear foot", &owner, &floor)] {
                assert!((m ^ on).volume() > 0.03, "{name} in the air: {:?}, fdm {fdm}", bounds(m));
            }
            let stone = tiers(cfg, &mut Rng::new(1));
            assert!((&critic ^ &stone).volume() > 1.0, "seat {:?}, fdm {fdm}", bounds(&critic));

            let hit = |a: &Manifold, b: &Manifold| (!(a ^ b).is_empty()).then(|| bounds(&(a ^ b)));
            assert_eq!(hit(&actor, &owner), None, "actor and owner, fdm {fdm}");
            assert_eq!(hit(&actor, &drum(cfg, 9.0, -25.6, ZS, 1.8, 4.6, 128.0)), None, "drum, fdm {fdm}");
            assert_eq!(hit(&actor, &bx(-W, W, -W, -W + T + 0.4, 0.0, 40.0)), None, "scene wall, fdm {fdm}");
            let head = skull(-3.4, 19.4, TIERS[1][1] - 0.2, 1.35, 6.0);
            assert_eq!(hit(&critic, &head), None, "skull on the tier, fdm {fdm}");
        }
    }
}
