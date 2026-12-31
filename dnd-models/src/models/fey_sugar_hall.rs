//! Baroness's Sugar Hall (#1596), 3x2. Pieces: hall, tiers.
//!
//! A layer cake on a paper doily. The lowest tier is the hall, with a throne of spun sugar, two gingerbread guards and tables. The hooks
//! of two candy-cane columns meet as a heart over the door. The two upper tiers lift off in one piece. Behind, a mouse has eaten
//! its way in.
use crate::geom::{linspace, rot, v, UP, V3};
use crate::kits::fey::{biscuit, round_arch, teacup};
use crate::kits::fey_candy::*;
use crate::kits::folk::{mouse, Local};
use crate::kits::reef_growth::facing;
use crate::kits::underdark::{ball, filled, lathe, polar, rock, stool, table};
use crate::kits::village::{at, bx, chain, cyl, cylinder, diff, hull, place, sphere, torus, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Top of the doily, floor of the hall, top of its walls.
const GROUND: f64 = 2.4;
const FZ: f64 = 3.6;
const ZT: f64 = 38.0;
const MID: [f64; 2] = [0.0, 2.5];
/// The hall, its room, and the two tiers above with their heights.
const HALL: Tier = Tier { mid: MID, half: [34.0, 20.5], n: 4.0 };
const ROOM: Tier = Tier { mid: MID, half: [31.0, 17.5], n: 4.0 };
const SECOND: Tier = Tier { mid: MID, half: [24.0, 14.0], n: 4.0 };
const THIRD: Tier = Tier { mid: MID, half: [14.5, 9.0], n: 3.4 };
const LID: f64 = ZT + 2.2;
const Z2: f64 = LID + 15.0;
const Z3: f64 = Z2 + 12.0;
/// Depth of the plug, and its clearance.
const SEAT: f64 = 3.0;
const GAP: f64 = 0.3;
const DOOR: [f64; 2] = [13.0, 30.5];
/// The windows: angle on the wall; their height and radius.
const WINDOWS: [f64; 6] = [44.0, -44.0, 90.0, -90.0, 143.8, -143.8];
const PANE: [f64; 2] = [18.6, 3.1];
/// Angle of the hole of the mouse.
const HOLE: f64 = 143.8;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1596);
    let rng = &mut rng;
    let mut parts = vec![doily(cfg), cake(cfg, rng), columns(cfg), throne(cfg)];
    parts.extend(court(cfg));
    let hall = &union(&parts) ^ &bx(-37.9, 37.9, -25.2, 25.2, 0.0, 70.0);
    filled(vec![("hall", hall), ("tiers", tiers(cfg, rng))])
}

/// Paper doily with a scalloped edge, pierced in each scallop, and the step before the door.
fn doily(cfg: &Cfg) -> Manifold {
    let edge = Tier { mid: [0.0, 0.0], half: [36.1, 23.3], n: 7.0 };
    let mut out = vec![edge.solid(cfg, 0.0, 0.0, GROUND), HALL.solid(cfg, 0.0, 0.5, FZ)];
    let mut holes = Vec::new();
    for a in edge.places(3.3) {
        let (p, n) = edge.on(a, 0.0);
        out.push(cyl(p[0], p[1], 0.0, 1.7, GROUND - 0.7, cfg.seg(24)));
        let q = p - n * 2.6;
        holes.push(cyl(q[0], q[1], GROUND - 0.5, cfg.pick(0.5, 0.6), 1.0, 12));
    }
    out.push(hull(&[bx(-7.6, 7.6, -20.6, -16.0, 1.0, GROUND + 0.1), bx(-7.0, 7.0, -20.0, -16.0, 1.0, FZ - 0.5)]));
    &union(&out) - &union(&holes)
}

/// Peppermint window of the clear radius r: a rim, bars that whirl to its middle, and the hole.
fn window(cfg: &Cfg, p: V3, n: V3, r: f64) -> [Manifold; 2] {
    let t = cfg.pick(0.55, 0.65);
    let rim = cfg.pick(0.95, 1.05);
    let mut out = vec![torus(r + 0.5 * rim, rim, 12, cfg.seg(40)), torus(r + 2.1 * rim, 0.7 * rim, 12, cfg.seg(40)), cylinder(1.4, 0.9, 0.9, cfg.seg(20)).translate(0.0, 0.0, -1.2)];
    for k in 0..6 {
        let line: Vec<V3> = linspace(0.0, 1.0, 7)
            .map(|q| {
                let (s, c) = (PI * f64::from(k) / 3.0 + 1.0 * q).sin_cos();
                v(q * (r + 0.6) * c, q * (r + 0.6) * s, -0.5)
            })
            .collect();
        out.push(chain(&line, &[t], cfg.seg(10)));
    }
    [place(&union(&out), facing(n), p), place(&cylinder(8.0, r, r, cfg.seg(40)).translate(0.0, 0.0, -5.0), facing(n), p)]
}

/// The lowest tier: sponge with two layers of cream, icing that runs down from its edge, sweets, windows and the door.
fn cake(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let bore = ROOM.solid(cfg, 0.0, FZ, ZT + 1.0);
    // pores of the sponge on both faces, squares on the floor
    let mut pores = Vec::new();
    for tier in [&HALL, &ROOM] {
        for a in tier.places(3.6) {
            for [z0, z1] in [[5.6, 11.0], [14.2, 23.0], [26.2, 34.0]] {
                let (p, _) = tier.on(a + rng.uniform(-2.0, 2.0), rng.uniform(z0, z1));
                pores.push(at(&sphere(rng.uniform(0.5, 0.75), 10), p));
            }
        }
    }
    let g = cfg.pick(0.3, 0.42);
    let tiles: Vec<Manifold> = (-7..=7).flat_map(|k| [45.0, -45.0].map(|a| bx(-60.0, 60.0, -g, g, FZ - 0.4, FZ + 1.0).translate(0.0, 5.6 * f64::from(k), 0.0).rotate(0.0, 0.0, a))).collect();
    let tiles = &union(&tiles) ^ &ROOM.solid(cfg, -0.01, 0.0, ZT);
    let body = diff(&HALL.solid(cfg, 0.0, 0.8, ZT), &[bore, union(&pores), tiles]);

    let mut on = vec![body, HALL.shells(cfg, GROUND + 0.7, 1.45), HALL.drips(cfg, ZT - 1.2, 7.6, 3.4, rng)];
    let r = cfg.pick(1.0, 1.1);
    for z in [12.6, 24.8] {
        on.push(HALL.bead(cfg, z, r));
        on.push(ROOM.bead(cfg, z, r));
    }
    // sweets, none of them near the door, a window or the mouse
    for (i, a) in HALL.places(6.4).into_iter().enumerate() {
        let (p, n) = HALL.on(a, 8.4);
        if (p[0].abs() < 11.0 && p[1] < 0.0) || (a - HOLE).abs() < 9.0 {
            continue;
        }
        on.push(if i % 2 == 0 { heart(cfg, p, n, 2.0) } else { gumdrop(cfg, p, n, 1.5) });
    }
    for (i, a) in ROOM.places(7.0).into_iter().enumerate() {
        let (p, n) = ROOM.on(a, 29.4);
        if p[0].abs() > 9.0 || p[1] > 0.0 {
            on.push(if i % 2 == 0 { heart(cfg, p, n, 1.8) } else { peppermint(cfg, p, n * -1.0, 1.8) });
        }
    }
    for (i, a) in [61.0, -61.0, 119.0, -119.0, 167.0, -167.0].into_iter().enumerate() {
        let (p, n) = HALL.on(a, 14.0);
        let turn = n[0].atan2(-n[1]).to_degrees();
        let arms = if i % 2 == 0 { [1.0, -0.4] } else { [-0.4, 1.0] };
        on.push(at(&ginger(cfg, 9.6, 2.6, arms).rotate(0.0, 0.0, turn), p - n * 0.2));
    }
    let mut cuts = vec![round_arch(cfg, DOOR[0], DOOR[1], FZ, -26.0, -10.0)];
    let mut late = Vec::new();
    for a in WINDOWS {
        let (p, n) = HALL.on(a, PANE[0]);
        let [frame, cut] = window(cfg, p, n, PANE[1]);
        late.push(frame);
        cuts.push(cut);
    }
    // the hole of the mouse is flat below
    let (p, n) = HALL.on(HOLE, 8.4);
    let tunnel = place(&cylinder(9.0, 3.6, 3.6, cfg.seg(28)).translate(0.0, 0.0, -5.0), facing(n), p);
    cuts.push(&tunnel ^ &bx(-60.0, 60.0, -60.0, 60.0, 5.6, 20.0));
    for (i, a) in linspace(-20.0, 200.0, 9).enumerate() {
        let (s, c) = a.to_radians().sin_cos();
        let side = v(-n[1], n[0], 0.0);
        late.push(at(&sphere(if i % 2 == 0 { 0.95 } else { 0.75 }, 14), p + side * (3.9 * c) + UP * (3.9 * s) - n * 0.1));
    }
    let turn = n[0].atan2(-n[1]).to_degrees();
    let k = Local(v(p[0], p[1], 5.5) - n * 1.5, rot(0.0, 0.0, turn), 2.0);
    late.push(rock(cfg, &mouse(cfg, &k, &[[0.3, 0.7, 0.35], [1.0, 0.7, 0.3], [1.25, 0.1, 0.3], [0.9, -0.5, 0.3]]), 0.16));
    // a rim of cream round the door
    let (r, zc) = (0.5 * DOOR[0] + 0.8, FZ + DOOR[1] - 0.5 * DOOR[0]);
    let y = MID[1] - HALL.half[1] - 0.2;
    let mut line = vec![v(r, y, FZ - 0.6)];
    line.extend(linspace(0.0, 180.0, 17).map(|a: f64| v(r * a.to_radians().cos(), y, zc + r * a.to_radians().sin())));
    line.push(v(-r, y, FZ - 0.6));
    let rim = &chain(&line, &[1.15], cfg.seg(14)) - &round_arch(cfg, DOOR[0], DOOR[1], FZ, -26.0, -10.0);
    let hall = diff(&union(&on), &cuts);
    &union(&[vec![hall, rim], late].concat()) ^ &bx(-60.0, 60.0, -60.0, 60.0, 0.0, ZT)
}

/// Two candy canes before the door; their hooks meet over it.
fn columns(cfg: &Cfg) -> Manifold {
    let (x, y, h) = (9.0, -20.9, 43.0);
    let mut out = Vec::new();
    for q in [-1.0, 1.0] {
        let line = cane_line(v(q * x, y, GROUND), h - GROUND, 4.5, if q > 0.0 { 180.0 } else { 0.0 });
        out.push(striped(cfg, &line, 1.6, 8.0));
        out.push(lathe(cfg, &[[0.0, -0.6], [2.4, -0.6], [2.4, 0.8], [2.1, 2.2], [1.6, 2.8], [0.0, 2.8]], q * x, y, GROUND, 32));
    }
    // the joint is tied to the wall, above the door
    out.push(hull(&[bx(-1.0, 1.0, y, -17.4, 36.0, 37.4), bx(-1.0, 1.0, -17.9, -17.4, 34.4, 34.5)]));
    out.push(heart(cfg, v(0.0, y - 1.5, 36.8), v(0.0, -1.0, 0.0), 2.4));
    union(&out)
}

/// Throne on two steps: a shell of spun sugar, its strands curled at the top.
fn throne(cfg: &Cfg) -> Manifold {
    let (x, y) = (0.0, 14.4);
    let z = FZ + 2.4;
    let s = cfg.seg(14);
    let r = cfg.pick(0.6, 0.75);
    let mut out = vec![lathe(cfg, &[[0.0, -0.3], [8.0, -0.3], [8.0, 1.2], [6.4, 1.2], [6.4, 2.4], [0.0, 2.4]], x, y - 1.0, FZ, 64)];
    out.push(hull(&[bx(-3.4, 3.4, y - 3.0, y + 3.4, z - 0.3, z + 6.0), bx(-3.0, 3.0, y - 2.6, y + 3.4, z + 6.4, z + 6.5)]));
    out.push(ball(cfg, x, y - 0.2, z + 6.4, 3.1, [1.0, 0.9, 0.3], 28));
    // shell: a plate that opens like a fan, the strands before it
    let back = y + 2.6;
    let tip = |a: f64, q: f64| {
        let (s, c) = a.to_radians().sin_cos();
        v(x + q * s, back, z + 6.0 + q * c)
    };
    let fan: Vec<Manifold> = linspace(-48.0, 48.0, 9).map(|a| at(&cylinder(1.6, 1.3, 1.3, s).rotate(90.0, 0.0, 0.0), tip(a, 15.0 - 2.6 * (a / 48.0).powi(2)) + v(0.0, 1.6, 0.0))).collect();
    let foot = bx(-3.4, 3.4, back, back + 1.6, z, z + 6.0);
    out.extend(fan.windows(2).map(|w| hull(&[w[0].clone(), w[1].clone(), foot.clone()])));
    for (i, a) in linspace(-48.0, 48.0, 9).enumerate() {
        let l = 15.6 - 2.6 * (a / 48.0).powi(2);
        let side = if a < -1.0 { -1.0 } else { 1.0 };
        let mut line: Vec<V3> = linspace(0.0, l, 8).map(|q| tip(a + 3.0 * (q * 0.9 + i as f64).sin(), q)).collect();
        // curl
        let end = line[7];
        line.extend(linspace(20.0, 290.0, 9).map(|t: f64| {
            let q = 1.5 * (1.0 - t / 500.0);
            let (s, c) = t.to_radians().sin_cos();
            end + v(side * (1.5 - q * c), 0.0, q * s)
        }));
        out.push(chain(&line, &[1.2 * r, r], s));
    }
    // threads across the strands
    for (q, w) in [(5.0, 40.0), (8.4, 44.0), (11.6, 46.0)] {
        out.push(chain(&linspace(-w, w, 15).enumerate().map(|(i, a)| tip(a, q + 0.7 * (i % 2) as f64)).collect::<Vec<_>>(), &[0.85 * r], s));
    }
    // arms
    for q in [-1.0, 1.0] {
        let line = [v(q * 3.6, back + 0.4, z + 10.0), v(q * 3.9, y - 1.0, z + 10.2), v(q * 3.9, y - 2.8, z + 9.6), v(q * 3.9, y - 3.2, z + 8.2), v(q * 3.7, y - 2.6, z + 5.0), v(q * 3.6, y - 2.6, z)];
        out.push(chain(&line, &[1.0], s));
        out.push(gumdrop(cfg, v(q * 3.9, y - 1.6, z + 10.9), UP, 1.2));
    }
    union(&out)
}

/// Carpet, guards and tables.
fn court(cfg: &Cfg) -> Vec<Manifold> {
    let r = cfg.pick(0.5, 0.6);
    let mut out = vec![bx(-4.4, 4.4, -13.6, 8.4, FZ - 0.2, FZ + 0.5)];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(4.2 * q, -13.4, FZ + 0.4), v(4.2 * q, 8.0, FZ + 0.4)], &[r], 12));
        // guard with a cane for a spear
        let x = 11.4 * q;
        out.push(biscuit(cfg, x, 9.0, FZ, 4.0, 1.0));
        out.push(ginger(cfg, 13.6, 2.8, if q > 0.0 { [0.2, -0.7] } else { [-0.7, 0.2] }).translate(x, 9.0, FZ + 0.8));
        let hand = x - 4.7 * q;
        out.push(ball(cfg, hand, 9.0, FZ, 1.7, [1.0, 1.0, 0.8], 18));
        out.push(striped(cfg, &cane_line(v(hand, 9.0, FZ), 19.0, 1.7, if q > 0.0 { 180.0 } else { 0.0 }), 0.95, 4.0));
    }
    for y in [-11.4, -6.4, -1.4, 3.6] {
        out.push(heart(cfg, v(0.0, y, FZ + 0.4), UP, 1.7));
    }
    // left table: a slice of cake; right table: biscuits and tea
    let (x, y, h) = (-20.6, 0.0, 7.8);
    let z = FZ + h;
    out.push(table(cfg, x, y, FZ, 4.6, h));
    let wedge = |z0: f64, z1: f64, k: f64| prism_up(&[[-2.6 * k, 1.7 * k], [2.7 * k, 0.0], [-2.6 * k, -1.7 * k]], z0, z1);
    out.push(at(&union(&[wedge(-0.3, 1.3, 1.0), wedge(1.2, 1.9, 1.12), wedge(1.8, 3.2, 1.0), wedge(3.1, 3.8, 1.12)]).rotate(0.0, 0.0, 25.0), v(x, y, z)));
    out.push(cream(cfg, x - 1.3, y - 0.6, z + 3.7, 1.2, 1.9));
    let (x, y) = (20.6, -1.0);
    out.push(table(cfg, x, y, FZ, 4.6, h));
    for i in 0..3 {
        out.push(biscuit(cfg, x + 1.7 + 0.2 * f64::from(i % 2), y + 1.4, z + 1.0 * f64::from(i), 1.8, 1.0));
    }
    out.push(teacup(cfg, x - 1.8, y - 1.3, z, 1.4, 160.0));
    for [x, y] in [[-20.6, -7.4], [-26.8, 2.6], [-14.4, 1.6], [20.6, -8.2], [26.8, 1.6], [14.6, -3.4]] {
        out.push(stool(cfg, x, y, FZ, 5.0, 1.9));
    }
    // jars of sweets at the ends of the hall
    for (x, y, r, h) in [(-24.6, 11.6, 2.4, 7.4), (-19.4, 14.0, 1.9, 5.8), (24.6, 11.4, 2.3, 6.6), (19.6, 14.2, 2.0, 7.8)] {
        out.push(lathe(cfg, &[[0.0, -0.3], [0.8 * r, -0.3], [r, 0.8], [r, h - 1.6], [0.7 * r, h - 0.8], [0.7 * r, h - 0.3], [0.95 * r, h], [0.8 * r, h + 0.8], [0.0, h + 1.2]], x, y, FZ, 32));
        out.push(ball(cfg, x, y, FZ + h + 1.5, 0.7, [1.0; 3], 14));
        let [a, b] = polar(x, y, r - 0.1, if x < 0.0 { 40.0 } else { -40.0 });
        out.push(heart(cfg, v(a, b, FZ + 0.5 * h - 0.2), v(a - x, b - y, 0.0).unit(), 1.2));
    }
    out
}

/// Polygon (x, y) as a solid between two heights.
fn prism_up(poly: &[[f64; 2]], z0: f64, z1: f64) -> Manifold {
    crate::kits::ruin_props::plan(poly, z0, z1)
}

/// The lift-off piece: lid with a plug, the two upper tiers, cream and a cherry.
fn tiers(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out = vec![
        ROOM.solid(cfg, -GAP, ZT - SEAT, ZT + 0.5),
        HALL.solid(cfg, 0.0, ZT, LID - 0.5),
        hull(&[HALL.solid(cfg, 0.0, LID - 0.6, LID - 0.5), HALL.solid(cfg, -0.5, LID - 0.1, LID)]),
        SECOND.solid(cfg, 0.0, ZT + 1.0, Z2),
        THIRD.solid(cfg, 0.0, Z2 - 1.0, Z3),
    ];
    let edge = Tier { mid: MID, half: [32.2, 18.7], n: 4.0 };
    out.push(edge.shells(cfg, LID + 0.3, 1.5));
    let bead = cfg.pick(0.9, 1.05);
    for (tier, z0, z1, drip) in [(&SECOND, LID, Z2, 5.2), (&THIRD, Z2, Z3, 4.2)] {
        out.push(tier.shells(cfg, z0 + 0.5, 1.25));
        out.push(tier.drips(cfg, z1 - 0.7, drip, 3.0, rng));
        // icing over the edge
        out.push(tier.bead(cfg, z1 - 0.2, 1.3));
        out.push(tier.bead(cfg, z0 + 3.6, bead));
    }
    for (i, a) in SECOND.places(6.6).into_iter().enumerate() {
        let (p, n) = SECOND.on(a, LID + 7.0);
        out.push(if i % 2 == 0 { peppermint(cfg, p, n, 2.2) } else { gumdrop(cfg, p, n, 1.4) });
    }
    for (i, a) in THIRD.places(5.4).into_iter().enumerate() {
        let (p, n) = THIRD.on(a, Z2 + 5.6);
        out.push(if i % 2 == 0 { heart(cfg, p, n, 1.7) } else { gumdrop(cfg, p, n, 1.15) });
    }
    // on the lid: lollipops at the ends, gumdrops and peaks of cream between
    let [cx, cy] = MID;
    for q in [-1.0, 1.0] {
        out.push(lollipop(cfg, v(cx + 28.4 * q, cy + 2.0, LID), 12.0, 3.4, 24.0 * q));
        out.push(cream(cfg, cx + 28.0 * q, cy - 6.0, LID, 2.3, 4.6));
        out.push(gumdrop(cfg, v(cx + 27.6 * q, cy + 9.0, LID), UP, 1.9));
        // rolled wafers that lean on the second tier
        for (y, l) in [(cy - 2.4, 12.0), (cy + 0.2, 10.0)] {
            let (a, b) = (v(cx + 26.2 * q, y, LID - 0.2), v(cx + 23.6 * q, y, LID + l));
            out.push(striped(cfg, &[a, b], 1.0, 3.6));
        }
    }
    for (i, a) in [22.0, -22.0, 0.0, 158.0, -158.0, 180.0].into_iter().enumerate() {
        let mid = Tier { mid: MID, half: [27.8, 15.9], n: 4.0 };
        let (p, _) = mid.on(a, LID - 0.1);
        out.push(gumdrop(cfg, p, UP, [1.0, 1.0, 1.15][i % 3]));
    }
    // on the second tier
    for a in [40.0, -40.0, 90.0, -90.0, 140.0, -140.0] {
        let (p, _) = Tier { mid: MID, half: [19.0, 11.4], n: 3.6 }.on(a, Z2);
        out.push(cream(cfg, p[0], p[1], Z2, 1.5, 3.0));
    }
    // top: a ring of cream, a large peak with a cherry
    for k in 0..8 {
        let (p, _) = Tier { mid: MID, half: [10.6, 5.9], n: 2.6 }.on(45.0 * f64::from(k), Z3);
        out.push(cream(cfg, p[0], p[1], Z3, 1.9, 3.4));
    }
    out.push(cream(cfg, cx, cy, Z3, 4.2, 6.6));
    out.push(ball(cfg, cx, cy, Z3 + 7.0, 2.3, [1.0, 1.0, 0.95], 28));
    let stalk = [v(cx, cy, Z3 + 8.8), v(cx + 0.4, cy, Z3 + 10.8), v(cx + 1.4, cy + 0.2, Z3 + 12.6), v(cx + 2.6, cy + 0.4, Z3 + 13.4)];
    out.push(chain(&stalk, &[cfg.pick(0.5, 0.65)], 12));
    // hollow: a hip roof at 45 degrees
    let z = ZT - SEAT - 0.1;
    let low = Tier { mid: MID, half: [25.5, 13.5], n: 4.0 };
    let hollow = hull(&[low.solid(cfg, 0.0, z, z + 0.1), bx(cx - 11.8, cx + 11.8, cy - 0.1, cy + 0.1, z + 13.5, z + 13.6)]);
    diff(&union(&out), &[hollow])
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
