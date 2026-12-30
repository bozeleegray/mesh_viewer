//! Phase-Spider Ruin (#1517), 2x2. One piece. The same roofless cottage stands here twice, moved by 3.9 mm along both axes:
//! once in dressed stone, once as an echo whose walls run in waves of mist. The copies cross in two corners; phase spiders have
//! spun webs across the gap. Every wall and web keeps out of a 50 mm circle on the floor.
use crate::geom::{V3, linspace, v};
use crate::kits::cavern::cocoon;
use crate::kits::eth::{Drift, bank, curl, drift, mist_plate, upright};
use crate::kits::eth_house::{ashlar, constellation, courses, star_disc};
use crate::kits::gothic::cobweb;
use crate::kits::infernal::{inner, outer};
use crate::kits::underdark::{Area, PH, ball, filled, frustum, inset, spider, turn, web_panel};
use crate::kits::village::{T, at, bx, chain, cyl, diff, hull, rod, section, union};
use crate::kits::village_walls::{floor_flags, pointed_shape};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half size of the plate, less a hair.
const L: f64 = 25.3;
/// Outside of the cottage in stone; its echo has the opposite signs.
const LO: f64 = -20.8;
const HI: f64 = 24.7;
const MID: f64 = (LO + HI) / 2.0;
const R: [f64; 4] = [LO, HI, LO, HI];
/// Floor, eaves and gable.
const FZ: f64 = 4.0;
const EAVES: f64 = 30.0;
const TOP: f64 = 50.0;
/// Arch in the gable wall: clear width and height.
const AW: f64 = 27.0;
const AH: f64 = 34.0;
/// The room for a base: radius and height.
const FREE: f64 = 25.1;
const ROOM: f64 = 7.0;

/// Broken wall over the rectangle r, in equal lengths along its longer side; `tops` lists their heights from the end `from`.
fn stub(r: [f64; 4], from_high: bool, tops: &[f64]) -> Manifold {
    let along_x = r[1] - r[0] > r[3] - r[2];
    let (a, b) = if along_x { (r[0], r[1]) } else { (r[2], r[3]) };
    let step = (b - a) / tops.len() as f64;
    let parts = tops.iter().enumerate().map(|(k, &z)| {
        // each length reaches back to the end, so that the wall is one solid
        let (p, q) = if from_high { (b - step * (k + 1) as f64, b) } else { (a, a + step * (k + 1) as f64) };
        if along_x { bx(p, q, r[2], r[3], FZ - 0.5, z) } else { bx(r[0], r[1], p, q, FZ - 0.5, z) }
    });
    union(&parts.collect::<Vec<_>>())
}

/// What is left of the cottage. Gable wall with a wide pointed arch at +y, a long side wall with a window beside it, another
/// stretch of that wall at the front, low stubs elsewhere. Returns the bare walls.
fn shell(cfg: &Cfg) -> Manifold {
    let gable = upright(&section(&[[LO, FZ - 0.5], [HI, FZ - 0.5], [HI, EAVES], [MID, TOP], [LO, EAVES]]), HI - T, HI);
    // the left slope has fallen in steps
    let mut cuts = vec![pointed_shape(cfg, MID, FZ - 1.0, AW, AH + 1.0, HI - 9.0, HI + 9.0, 0.0, None)];
    for (x, z) in [(-3.0, 44.0), (-7.4, 40.2), (-11.6, 36.0), (-16.0, 31.6)] {
        cuts.push(bx(-40.0, x, HI - 9.0, HI + 9.0, z, 90.0));
    }
    let q = cfg.pick(3.6, 3.4);
    for u in [LO + 4.7, HI - 4.7] {
        cuts.push(pointed_shape(cfg, u, FZ + 9.0, q, 11.0, HI - 9.0, HI + 9.0, 0.0, None));
    }
    let walls = union(&[
        gable,
        stub([HI - T, HI, 11.5, HI], true, &[EAVES, 28.6, 26.4, 21.0]),
        stub([LO, LO + T, 17.1, HI], true, &[14.0, 10.0]),
        stub([HI - T, HI, LO, -11.5], false, &[31.0, 27.0, 19.0]),
        stub([17.1, HI, LO, LO + T], true, &[17.0, 12.6]),
        stub([LO, -17.1, LO, LO + T], false, &[13.0]),
        stub([LO, LO + T, LO, -17.1], false, &[13.0]),
    ]);
    // window of the right side wall
    cuts.push(pointed_shape(cfg, 0.0, FZ + 8.0, q, 11.0, -9.0, 9.0, 0.0, None).rotate(0.0, 0.0, 90.0).translate(HI, 20.4, 0.0));
    diff(&walls, &cuts)
}

/// Molding round an opening on a front face, from g0 to g1 outside its edge.
fn molding(cfg: &Cfg, u: f64, z: f64, w: f64, h: f64, g0: f64, g1: f64, y: [f64; 2]) -> Manifold {
    &pointed_shape(cfg, u, z, w, h, y[0], y[1], g1, None) - &pointed_shape(cfg, u, z - 5.0, w, h + 5.0, y[0] - 1.0, y[1] + 1.0, g0, None)
}

/// The cottage in stone: ashlar outside, joints inside, moldings round the arch and the windows.
fn stone(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let bare = shell(cfg);
    let l = HI - LO;
    let inn = inset(R, T);
    let mut cuts = Vec::new();
    let mut dress = Vec::new();
    for (f, d) in [("front", [0.0, -1.0]), ("right", [1.0, 0.0]), ("back", [0.0, 1.0]), ("left", [-1.0, 0.0])] {
        let blocks = outer(&ashlar(cfg, l, FZ, TOP, rng, [3.5, 4.3], [4.4, 7.6], false, [0.12, 0.4]), f, R);
        // only where a wall stands behind them
        let reach = union(&[bare.clone(), bare.translate(d[0], d[1], 0.0)]);
        dress.push(&blocks ^ &reach);
        cuts.push(inner(&courses(cfg, l - 2.0 * T, FZ + 0.6, TOP, rng, 0.35, [3.5, 4.3], [4.6, 7.6]), f, inn));
    }
    let mut m = vec![diff(&bare, &cuts)];
    m.extend(dress);
    // seen from outside, x runs the other way on the rear face
    let arch = union(&[molding(cfg, 0.0, FZ, AW, AH, -0.02, 1.3, [-0.55, 0.4]), molding(cfg, 0.0, FZ, AW, AH, 1.2, 2.4, [-0.4, 0.4])]);
    let windows = union(&[-1.0, 1.0].map(|s| molding(cfg, s * (l / 2.0 - 4.7), FZ + 9.0, cfg.pick(3.6, 3.4), 11.0, -0.02, 1.0, [-0.55, 0.4])));
    m.push(&outer(&union(&[arch, windows]), "back", R) ^ &union(&[bare.clone(), bare.translate(0.0, 1.0, 0.0)]));
    union(&m)
}

/// Its echo in the same place: the walls carry long waves in place of joints.
fn echo(cfg: &Cfg) -> Manifold {
    let l = HI - LO;
    let r = cfg.pick(0.38, 0.55);
    let mut waves = Vec::new();
    let pitch = cfg.pick(3.1, 4.2);
    let mut z = FZ + 2.6;
    let mut k = 0.0;
    while z < TOP - 3.0 {
        let line: Vec<V3> = linspace(-l / 2.0 - 1.0, l / 2.0 + 1.0, 25)
            .map(|x| v(x, 0.0, z + 0.75 * (0.42 * x + 0.9 * k).sin() + 0.35 * (0.95 * x - 1.7 * k).sin()))
            .collect();
        waves.push(chain(&line, &[r], 8));
        z += pitch;
        k += 1.0;
    }
    let waves = union(&waves);
    let inn = inset(R, T);
    let mut cuts = Vec::new();
    for f in ["front", "right", "back", "left"] {
        cuts.push(outer(&waves, f, R));
        cuts.push(inner(&waves, f, inn));
    }
    diff(&shell(cfg), &cuts)
}

/// Clutch of eggs in silk, on a wall at the front: (x, z, r) each, their backs in the wall at y = 0.
fn eggs(cfg: &Cfg, at_: &[[f64; 3]]) -> Manifold {
    let mut m = Vec::new();
    for &[x, z, r] in at_ {
        m.push(ball(cfg, x, -r * 0.62, z, r, [1.0, 1.0, 1.3], 24));
        // silk that holds it, with 45-degree flanks below
        m.push(hull(&[ball(cfg, x, -r * 0.5, z - r * 0.4, r * 0.62, [1.0; 3], 14), ball(cfg, x, 0.3, z - r * 1.9, 0.6, [1.0; 3], 10)]));
        for (dx, dz) in [(-1.5, 1.5), (1.5, 1.5), (0.0, 2.1)] {
            m.push(rod(v(x, -r * 0.5, z + r * 0.6), v(x + dx * r, 0.3, z + dz * r), cfg.pick(0.4, 0.55), 8));
        }
    }
    union(&m)
}

/// Traveler wrapped in silk, standing on z = 0 with the back to a wall at y = 0: the face, a hat brim, one hand and the boots
/// are still free.
fn traveler(cfg: &Cfg) -> Manifold {
    let y = -2.1;
    let r = cfg.pick(0.42, 0.58);
    let mut m = vec![
        cocoon(cfg, 0.0, y, 2.6, 2.9, 14.4, 0.0, 0.0),
        // boots below the silk
        hull(&[ball(cfg, -0.95, y, 3.4, 0.95, [1.0; 3], 14), ball(cfg, -0.95, y, 1.2, 0.85, [1.0; 3], 14)]),
        hull(&[ball(cfg, -0.95, y, 0.8, 0.8, [1.0; 3], 14), ball(cfg, -1.1, y - 1.5, 0.7, 0.7, [1.0; 3], 14)]),
        hull(&[ball(cfg, 0.95, y, 3.4, 0.95, [1.0; 3], 14), ball(cfg, 0.95, y, 1.2, 0.85, [1.0; 3], 14)]),
        hull(&[ball(cfg, 0.95, y, 0.8, 0.8, [1.0; 3], 14), ball(cfg, 1.2, y - 1.5, 0.7, 0.7, [1.0; 3], 14)]),
        // head and hat
        ball(cfg, 0.0, y - 0.3, 17.6, 1.75, [0.9, 1.0, 1.15], 24),
        ball(cfg, 0.0, y - 2.05, 17.4, 0.45, [0.9, 1.0, 1.2], 10),
        at(&union(&[
            Manifold::cylinder(0.8, 1.6, 2.6, cfg.seg(28) as i32, false),
            Manifold::cylinder(0.5, 2.6, 2.4, cfg.seg(28) as i32, false).translate(0.0, 0.0, 0.79),
            Manifold::cylinder(3.0, 1.7, 0.9, cfg.seg(28) as i32, false).translate(0.0, 0.0, 1.0),
        ]), v(0.0, y - 0.2, 18.3)),
        // the hand that got out
        chain(&[v(1.6, y - 1.0, 10.6), v(2.6, y - 2.3, 11.6), v(2.5, y - 2.9, 13.4)], &[0.85, 0.75, 0.7], 12),
        ball(cfg, 2.5, y - 3.0, 14.1, 0.9, [0.9, 0.6, 1.1], 14),
        // silk pad between the back and the wall
        hull(&[bx(-1.6, 1.6, -0.6, 0.3, 4.0, 16.0), bx(-1.0, 1.0, y, y + 0.4, 6.0, 14.6)]),
    ];
    for s in [-1.0, 1.0] {
        for (z, dz) in [(6.4, -2.4), (12.4, 3.0)] {
            m.push(rod(v(s * 1.6, y + 0.6, z), v(s * 4.0, 0.3, z + dz), r, 8));
        }
    }
    union(&m)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const SEED: u64 = 1517;
    let mut rng = Rng::new(SEED);
    let mut ops = Vec::new();
    for (x, y, r, h) in [(-23.4, 23.4, 2.6, 4.2), (23.4, -23.4, 2.6, 4.2)] {
        ops.extend(bank(x, y, r, h, &mut rng, 5));
    }
    let flip = [-HI, -LO, -HI, -LO];
    let plate = mist_plate(cfg, 2, 2, SEED, &[Area::Rect(inset(R, 0.6)), Area::Rect(inset(flip, 0.6))], &[], ops, 0.3)?;
    // the floor, twice as well, with the same star in it
    let slab = |r: [f64; 4]| frustum(&inset(r, -0.3), PH - 0.4, &r, FZ);
    let flags = floor_flags(HI - LO, HI - LO, FZ, &mut rng, T, 5.4).translate(MID, MID, 0.0);
    let floor = diff(&union(&[slab(R), slab(flip)]), &[flags]);
    let mut parts = vec![
        plate,
        floor,
        star_disc(cfg, MID, MID, FZ, 6.0, 0.4, true, 0.0),
        star_disc(cfg, -MID, -MID, FZ, 6.0, 0.25, true, 0.0),
        stone(cfg, &mut rng),
        turn(&echo(cfg), 0.0, 0.0, 180.0),
    ];
    // webs in the crowns of both arches, on one side of the middle each
    let web = web_panel(cfg, AW, AH, FZ, HI - T / 2.0 - cfg.pick(0.4, 0.55), HI - T / 2.0 + cfg.pick(0.4, 0.55), MID, 11, 3, 0.4, Some(FZ + 25.0));
    let web = &web ^ &bx(-40.0, 40.0, 0.0, 40.0, FZ + 13.0, 90.0);
    parts.extend([web.clone(), turn(&web, 0.0, 0.0, 180.0)]);
    // webs between the copies, over both corners where they do not cross; the echo's side wall ends at x = -HI + T,
    // the gable in stone at y = HI - T
    let (a, b) = (-HI + T - 0.4, HI - T + 0.4);
    let gap = union(&[
        cobweb(
            cfg,
            v(-17.8, 18.6, 21.0),
            &[v(a, 12.6, 12.0), v(a, 14.0, 17.0), v(a, 18.2, 21.6), v(a, 20.0, 27.0), v(-19.2, b, 29.0), v(-15.0, b, 33.0), v(-12.6, b, 27.0), v(-13.2, b, 14.6)],
        ),
        cobweb(cfg, v(-19.6, 20.4, 17.0), &[v(a, 18.6, 15.0), v(a, 20.0, 16.6), v(-19.4, b, 17.4), v(-17.4, b, 12.0)]),
        // single threads from the eaves of one to the other
        rod(v(a, 16.0, 20.0), v(-13.0, b, 34.0), cfg.pick(0.42, 0.58), 8),
        rod(v(a, 12.4, 14.0), v(-17.0, b, 26.0), cfg.pick(0.42, 0.58), 8),
    ]);
    parts.extend([gap.clone(), turn(&gap, 0.0, 0.0, 180.0)]);
    // eggs on the inner faces of the gable walls, the traveler on the right wall of the stone cottage
    let inn = inset(R, T);
    let clutch = eggs(cfg, &[[-15.8, 26.4, 1.9], [-12.6, 30.2, 1.7], [-18.4, 28.4, 1.6]]);
    parts.push(inner(&clutch, "back", inn));
    parts.push(turn(&inner(&eggs(cfg, &[[16.0, 27.0, 2.0], [12.4, 30.6, 1.6], [18.6, 31.0, 1.5]]), "back", inn), 0.0, 0.0, 180.0));
    parts.push(traveler(cfg).rotate(0.0, 0.0, -90.0).translate(HI - T, 15.0, FZ + ROOM + 0.4));
    // spiders: one over each arch, one that climbs the side wall of the echo
    let s = 3.1;
    let big = spider(cfg, s, -1.1, 0.35);
    parts.push(inner(&big.translate(-1.0, 0.0, FZ + AH + 4.4), "back", inn));
    parts.push(turn(&inner(&spider(cfg, s, -1.1, 0.35).translate(1.0, 0.0, FZ + AH + 4.4), "back", inn), 0.0, 0.0, 180.0));
    // the same stars on both gables
    let sky = constellation(cfg, &[[-0.8, -0.3], [0.0, 0.5], [0.8, -0.3]], &[[0, 1], [1, 2]], 3.0, -0.55, 0.3, 1.1).translate(0.0, 0.0, FZ + AH + 4.4);
    let sky = outer(&sky, "back", R);
    parts.extend([sky.clone(), turn(&sky, 0.0, 0.0, 180.0)]);
    // ribbons of mist tie the fallen slope of each gable to the side wall of the other
    let tie = |rng: &mut Rng| {
        drift(
            cfg,
            &[v(-13.4, HI - 1.3, 33.0), v(-18.4, 23.2, 39.0), v(-22.6, 20.4, 36.0), v(-HI + 1.3, 17.0, 25.6)],
            rng,
            Drift { n: 4, size: [3.4, 2.4], r: 0.95, end: 0.0, ang: 0.0 },
        )
    };
    parts.push(tie(&mut rng));
    parts.push(turn(&tie(&mut rng), 0.0, 0.0, 180.0));
    parts.extend([
        curl(cfg, v(-23.2, 23.2, PH + 1.6), 5.8, -45.0, 0.95),
        curl(cfg, v(23.2, -23.2, PH + 1.6), 5.8, 135.0, 0.95),
    ]);
    // the room for a base
    let free = cyl(0.0, 0.0, FZ + 0.45, FREE, ROOM - 0.45, cfg.seg(160));
    filled(vec![("ruin", &diff(&union(&parts), &[free]) ^ &bx(-L, L, -L, L, 0.0, 90.0))])
}
