//! Sea Ruler's Palace (#1565), 4x4. Pieces: palace, dome, tower_a, tower_b, tower_c, tower_d.
//!
//! Four towers of coral with spiral shells for roofs stand round a throne room, whose walls are open between the columns: fans of
//! coral grow in the gaps. At the rear a stepped dais carries the clam-shell throne. The ruler of the sea is a crab under a crown;
//! its petitioners, three snails, set out for the audience some time ago. The dome has a round opening at the top for swimmers and
//! lifts off, and each tower stands on a round floor with a rib that holds its door to the front.
use crate::geom::{interp, linspace, smoothstep, v, M3, UP, V3};
use crate::kits::capital::ripples;
use crate::kits::fey::{snail, stem, Round};
use crate::kits::forest::lancet_prism;
use crate::kits::isle_yard::{crab, ground};
use crate::kits::place::Local;
use crate::kits::reef_growth::*;
use crate::kits::river::sculpted;
use crate::kits::underdark::{ball, filled, lathe, polar, turn, up};
use crate::kits::village::{at, bx, chain, cone, cyl, diff, hull, rod, sphere, torus, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const LIM: f64 = 2.0 * crate::kits::village::G - EDGE;
/// Floor of the hall.
const FZ: f64 = 2.6;
/// Wall of the hall: outer and inner radius, height.
const HALL: [f64; 2] = [31.0, 27.4];
const WALL: f64 = 42.0;
/// Lip on the wall that centers the dome: outer radius and height.
const LIP: [f64; 2] = [28.6, 2.0];
/// Door of the hall: width and height.
const DOOR: [f64; 2] = [15.0, 31.0];
/// Openings with fans: width, height, sill. There are eleven, 30 degrees apart; the door takes the place of the twelfth.
const GAP: [f64; 3] = [10.6, 29.0, 7.0];
/// Top of the dome, its thickness measured level, radius of the opening.
const CROWN: f64 = 79.0;
const SHELL: f64 = 3.2;
/// Middle of a tower (x and y), radius of its room, its floor, foot and top of its roof.
const TOWER: f64 = 37.6;
const ROOM: f64 = 7.6;
const LOFT: f64 = 4.4;
const ROOF: [f64; 2] = [58.0, 96.0];
/// Dais: middle (y), and [radius, height] of its steps.
const DAIS: f64 = 13.4;
const STEPS: [[f64; 2]; 3] = [[12.6, 4.6], [10.2, 6.6], [7.8, 8.6]];

/// A tower: name, place, turn of its shell, seed, angles and heights of its swimmers' openings.
struct Tower {
    name: &'static str,
    at: [f64; 2],
    twist: f64,
    seed: u64,
    ports: [[f64; 2]; 4],
}

const TOWERS: [Tower; 4] = [
    Tower { name: "tower_a", at: [-TOWER, -TOWER], twist: 1.0, seed: 1, ports: [[-55.0, 27.0], [50.0, 35.0], [-140.0, 45.0], [128.0, 19.0]] },
    Tower { name: "tower_b", at: [TOWER, -TOWER], twist: -1.0, seed: 2, ports: [[55.0, 27.0], [-50.0, 38.0], [140.0, 44.0], [-128.0, 22.0]] },
    Tower { name: "tower_c", at: [-TOWER, TOWER], twist: -1.0, seed: 3, ports: [[-50.0, 20.0], [48.0, 45.0], [-130.0, 36.0], [135.0, 25.0]] },
    Tower { name: "tower_d", at: [TOWER, TOWER], twist: 1.0, seed: 4, ports: [[50.0, 22.0], [-48.0, 44.0], [130.0, 38.0], [-135.0, 27.0]] },
];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1565);
    let mut pieces = vec![("palace", palace(cfg, &mut rng)), ("dome", dome(cfg, &mut rng))];
    pieces.extend(TOWERS.iter().map(|t| (t.name, tower(cfg, t, &mut rng))));
    filled(pieces)
}

fn hall_body() -> Round {
    Round { x: 0.0, y: 0.0, prof: vec![[1.0, HALL[0]], [WALL, HALL[0]]] }
}

/// Angles of the openings with fans, and of the piers between all openings.
fn gaps() -> impl Iterator<Item = f64> {
    (1..12).map(|k| 30.0 * f64::from(k))
}

fn piers() -> impl Iterator<Item = f64> {
    (0..12).map(|k| 15.0 + 30.0 * f64::from(k))
}

// ---------------------------------------------------------------- hall

fn palace(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let body = hall_body();
    let s = cfg.seg(128);
    let [out_r, in_r] = HALL;
    let [frame, door] = door(cfg, &body, DOOR[0], DOOR[1], FZ);
    let lip = lathe(cfg, &[[in_r, WALL - 0.3], [LIP[0], WALL - 0.3], [LIP[0], WALL + LIP[1] - 0.5], [LIP[0] - 0.5, WALL + LIP[1]], [in_r, WALL + LIP[1]]], 0.0, 0.0, 0.0, 128);
    let mut wall = vec![brain_column(cfg, &body, 1.0, WALL, 0.4, 1565), frame];
    let mut cuts = vec![cyl(0.0, 0.0, FZ, in_r, 60.0, s), door];
    for a in gaps() {
        cuts.push(turn(&lancet_prism(GAP[0], GAP[1], GAP[2], -out_r - 3.0, 3.0 - in_r), 0.0, 0.0, a));
        // rim of coral round the opening
        let du = (1.0 / out_r).to_degrees();
        let r = cfg.pick(0.8, 0.95);
        let line: Vec<[f64; 2]> = crate::kits::forest::lancet(GAP[0] + 1.2 * r, GAP[1] + 0.8 * r, GAP[2], 9)[1..].iter().map(|p| [a + p[0] * du, p[1]]).collect();
        wall.push(bead(cfg, &|a, z| body.on(a, z), &line, r));
    }
    let wall = diff(&union(&wall), &cuts);

    let mut keep = vec![[0.0, 0.0, 33.4], [0.0, -42.0, 9.0], [0.0, -34.0, 9.0]];
    keep.extend(TOWERS.iter().map(|t| [t.at[0], t.at[1], 13.0]));
    let mut out = vec![seabed(cfg, [LIM, LIM], &keep, 1565), cyl(0.0, 0.0, 0.5, in_r + 1.0, FZ - 0.5, s), wall, lip];
    // rings on the floor run out from the throne
    out[1] = &out[1] - &(&ripples(cfg, 0.0, DAIS, FZ, STEPS[0][0] + 2.0, 40.0, Some(4.2), &[]) ^ &cyl(0.0, 0.0, 0.0, in_r - 0.8, 9.0, s));
    for a in piers() {
        // twisted columns before the piers
        let [x, y] = polar(0.0, 0.0, out_r + 0.7, a);
        out.push(stem(cfg, x, y, GROUND - 0.4, WALL, cfg.pick(1.7, 1.9)));
    }
    for a in gaps() {
        let p = up(polar(0.0, 0.0, 0.5 * (out_r + in_r), a), GAP[2] - 0.1);
        let across = up(polar(0.0, 0.0, 1.0, a + 90.0), 0.0);
        out.push(fan_coral(cfg, p, across, GAP[0] + 0.6, GAP[1] - rng.uniform(5.0, 9.0), rng));
    }
    // lamps on every other pier
    for a in piers().filter(|a| (a / 30.0) as usize % 2 == 1) {
        out.push(pearl_lamp(cfg, up(polar(0.0, 0.0, in_r + 0.1, a), 22.0), -up(polar(0.0, 0.0, 1.0, a), 0.0)));
    }
    out.extend(TOWERS.iter().map(|t| pad(cfg, t)));
    out.extend(throne(cfg));
    out.extend(petitioners(cfg));
    out.extend(garden(cfg, rng));
    let m = &union(&out) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 90.0);
    // nothing that grows may stand in the way of a tower
    diff(&m, &TOWERS.map(|t| &cyl(t.at[0], t.at[1], GROUND + 0.04, 12.2, 90.0, cfg.seg(64)) - &pad(cfg, &t)))
}

/// Floor of a tower, over which its foot is set, with a rib at the back.
fn pad(cfg: &Cfg, t: &Tower) -> Manifold {
    let r = ROOM - 0.3;
    let round = lathe(cfg, &[[0.0, GROUND - 1.0], [r, GROUND - 1.0], [r, LOFT - 0.4], [r - 0.4, LOFT], [0.0, LOFT]], 0.0, 0.0, 0.0, 64);
    (&round + &bx(-1.0, 1.0, 5.0, ROOM + 1.0, GROUND - 1.0, LOFT - 0.4)).translate(t.at[0], t.at[1], 0.0)
}

/// Dais, clam-shell throne, and the ruler with crown and trident.
fn throne(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(96);
    let mut out = Vec::new();
    for (i, [r, z]) in STEPS.into_iter().enumerate() {
        out.push(cyl(0.0, DAIS, FZ - 0.3, r - 0.4, z - FZ + 0.3, s));
        // the edge of each step is folded like a shell
        let n = 30 - 6 * i;
        out.extend((0..n).map(|k| {
            let [x, y] = polar(0.0, DAIS, r - 1.0, 360.0 * k as f64 / n as f64);
            cyl(x, y, FZ - 0.3, 1.25, z - FZ + 0.1, cfg.seg(16))
        }));
    }
    let top = STEPS[2][1];
    let seat = DAIS + 1.2;
    let r = 6.4;
    // back: a scallop on its hinge; seat: a clam that is shut
    out.push(scallop(cfg, v(0.0, seat + 3.4, top + 0.8 * r), v(0.0, -1.0, 0.1), r, 0.0));
    out.push(oyster(cfg, 0.0, seat, top, 5.0, 0.0, false));
    out.push(cyl(0.0, seat + 3.0, top - 0.3, 3.2, 1.6, cfg.seg(32)));
    for q in [-1.0, 1.0] {
        out.push(at(&conch(cfg, 5.6).rotate(0.0, 0.0, -90.0), v(5.7 * q, DAIS + 0.4, top + 0.7)));
        // two pearls on stalks beside the throne
        let foot = v(6.2 * q, seat + 2.6, top - 0.2);
        out.push(chain(&[foot, foot + UP * 6.0], &[1.0, 0.75], cfg.seg(16)));
        out.push(at(&sphere(1.7, cfg.seg(28)), foot + UP * 7.4));
    }

    // the ruler sits on the clam, its right claw on the trident
    let k = Local::new(v(0.0, seat - 0.2, top + 3.2), M3::ID, 1.1);
    let hand = [4.0, -1.4, 2.4];
    out.push(sculpted(cfg, &crab(cfg, &k, [hand, [-2.4, -2.2, 1.4]])));
    let c = k.p(0.0, 0.9, 2.5);
    let w = cfg.pick(0.7, 0.9);
    let mut crown = vec![&cyl(0.0, 0.0, -0.4, 1.9, 1.9, cfg.seg(32)) - &cyl(0.0, 0.0, 0.7, 1.9 - w, 3.0, cfg.seg(32))];
    for i in 0..5 {
        let [x, y] = polar(0.0, 0.0, 1.9 - 0.5 * w, 72.0 * f64::from(i));
        crown.push(cone(x, y, 1.2, 0.75, 0.4, 1.5, 14));
        crown.push(ball(cfg, x, y, 2.9, cfg.pick(0.5, 0.6), [1.0; 3], 14));
    }
    // too large, it has slipped to one side
    out.push(at(&union(&crown).rotate(-6.0, 9.0, 0.0), c));
    let h = k.at(V3(hand));
    out.push(trident(cfg, v(h[0] + 0.3, h[1] - 0.2, top - 0.2), v(h[0] - 0.1, h[1] - 0.2, top + 16.5), v(1.0, 0.0, 0.0)));
    out
}

/// Three snails in a line on the left of the hall; the first has reached the steps.
fn petitioners(cfg: &Cfg) -> Vec<Manifold> {
    [(-13.6, 1.4, 160.0), (-15.6, -7.4, 172.0), (-14.4, -16.2, 188.0)]
        .map(|(x, y, a)| sculpted(cfg, &snail(cfg, &ground(v(x, y, FZ - 0.05), a))))
        .into()
}

/// What grows between the towers, and what the town has salvaged from a ship: her anchor and the yard with her name board.
fn garden(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let g = GROUND;
    let s = cfg.seg(24);
    let body = hall_body();
    let on = |a: f64, z: f64| body.on(a, z);
    let du = (1.0 / HALL[0]).to_degrees();
    let mut out = vec![
        // to the left, to the right and behind
        fan_coral(cfg, v(-43.0, 3.0, g), v(0.3, 1.0, 0.0), 12.0, 15.0, rng),
        branch_coral(cfg, v(-44.0, -9.0, g - 0.2), UP, 14.0, 1.7, rng),
        sponges(cfg, -44.6, 14.0, g, 2.1, 9.0, 4, rng),
        brain_ball(cfg, v(-39.0, -15.0, g + 1.0), 3.2, 61),
        brain_ball(cfg, v(43.4, 11.0, g + 1.2), 4.2, 62),
        branch_coral(cfg, v(44.0, 1.0, g - 0.2), v(0.1, 0.0, 1.0), 15.0, 1.7, rng),
        sponges(cfg, 41.6, -12.0, g, 2.0, 10.0, 5, rng),
        fan_coral(cfg, v(8.0, 43.0, g), v(1.0, 0.2, 0.0), 13.0, 16.0, rng),
        branch_coral(cfg, v(-7.0, 42.0, g - 0.2), UP, 13.0, 1.6, rng),
        sponges(cfg, 0.6, 46.0, g, 1.9, 8.0, 4, rng),
        anemone(cfg, 15.6, -40.0, g, 2.8, rng),
        anemone(cfg, -47.0, -1.6, g, 2.4, rng),
        anemone(cfg, 18.0, 44.6, g, 2.6, rng),
        starfish(cfg, v(37.0, 5.0, g + 0.2), UP, 2.4, 10.0),
        starfish(cfg, v(-10.0, -47.0, g + 0.2), UP, 2.2, 40.0),
        scallop(cfg, v(11.4, -47.4, g + 0.1), UP, 1.9, 20.0),
        urchin(cfg, v(-19.0, 44.0, g), UP, 2.4),
        clam_chest(cfg, 20.0, -36.6, g, 3.4, -24.0),
    ];
    for [x, y] in [[-48.0, 7.6], [-36.6, 9.6], [48.4, -6.0], [36.6, -5.4], [47.6, 17.6], [-14.0, 47.6], [13.6, 48.0], [-2.6, 37.0], [22.0, -47.4], [-22.4, -46.6]] {
        out.push(sea_grass(cfg, x, y, g, rng.uniform(5.5, 8.5), 7, rng));
    }
    // on the columns and the wall over the openings
    for (a, z, n) in [(24.0, 39.0, 6), (102.0, 39.4, 6), (192.0, 39.0, 7), (-74.0, 39.2, 6), (134.0, 3.6, 7), (-108.0, 3.8, 6)] {
        out.push(barnacles(cfg, &on, a, z, du, n, rng));
    }
    // kelp grows up on both sides of the door and leans on the columns
    for q in [-1.0, 1.0] {
        let p = |r: f64, a: f64, z: f64| up(polar(0.0, 0.0, r, a * q), z);
        out.push(kelp(cfg, &[p(35.2, 23.0, g), p(34.8, 25.0, 8.0), p(33.9, 21.5, 15.0), p(33.6, 19.0, 22.0), p(33.0, 16.0, 28.0)], v(0.4 * q, -1.0, 0.0).unit(), cfg.pick(5.0, 5.6)));
    }
    // the anchor stands in the sand to the left of the door and leans into the opening there
    let r = 1.15;
    let (foot, head) = (v(-19.4, -34.6, g + 0.6), v(-15.1, -27.8, 25.0));
    let d = (head - foot).unit();
    let side = d.cross(v(0.5, 0.85, 0.0).unit()).unit();
    let front = side.cross(d).unit();
    let p = |x: f64, z: f64| foot + side * x + d * z;
    out.extend([
        rod(foot, head, r, s),
        rod(head - d * 3.4 + front * 5.0, head - d * 3.4 - front * 5.0, 0.95, s),
        crate::kits::village::place(&torus(2.0, cfg.pick(0.6, 0.7), 12, cfg.seg(36)), M3([side, d, side.cross(d)]), head + d * 1.8),
    ]);
    for q in [-1.0, 1.0] {
        out.push(chain(&[foot, p(3.0 * q, 0.8), p(5.6 * q, 3.0), p(6.8 * q, 5.4)], &[1.3, 1.15, 1.0, 0.8], s));
        out.push(hull(&[p(7.0 * q, 7.2), p(4.8 * q, 4.2), p(7.8 * q, 3.6)].map(|c| at(&sphere(0.65, 14), c))));
    }
    // name board of the ship over the door: a fish for a name, for the paint is gone
    let (y, z) = (-HALL[0], 37.6);
    let board = &bx(-9.0, 9.0, y - 0.9, y + 2.2, z - 2.3, z + 2.3) - &bx(-8.2, 8.2, y - 3.0, y - 0.4, z - 1.5, z + 1.5);
    out.push(board);
    let t = cfg.pick(0.5, 0.6);
    let wave = |x0: f64, x1: f64, h: f64| {
        let line: Vec<V3> = linspace(x0, x1, 17).map(|x| v(x, y - 0.45, z + h + 0.5 * (1.9 * x).sin())).collect();
        chain(&line, &[t], 12)
    };
    out.extend([wave(-7.6, -3.2, 0.0), wave(3.2, 7.6, 0.0)]);
    out.push(ball(cfg, -0.3, y - 0.4, z, 1.1, [1.6, 0.5, 0.85], 24));
    out.push(hull(&[v(1.1, y - 0.45, z), v(2.4, y - 0.45, z + 0.95), v(2.4, y - 0.45, z - 0.95)].map(|c| at(&sphere(t, 12), c))));
    out
}

// ---------------------------------------------------------------- dome

fn dome(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let prof = vec![[WALL - 0.5, HALL[0]], [WALL, HALL[0]], [50.0, 29.6], [58.0, 25.8], [65.0, 20.4], [71.0, 14.6], [77.0, 8.8], [CROWN, 7.2]];
    let body = Round { x: 0.0, y: 0.0, prof };
    // sixteen folds that fade at the foot and at the crown
    let fold = |a: f64, z: f64| 0.7 * smoothstep(WALL + 5.0, WALL + 12.0, z) * (1.0 - smoothstep(CROWN - 9.0, CROWN - 2.0, z)) * (16.0 * a).to_radians().cos();
    let inner = Round { x: 0.0, y: 0.0, prof: body.prof.iter().map(|q| [q[0], q[1] - SHELL - interp(q[0], &[WALL, 46.0], &[0.4, 0.0])]).collect() };
    let (low, seat) = (WALL + 0.05, LIP[0] + cfg.pick(0.3, 0.4));
    let high = WALL + LIP[1] + 0.2;
    let cuts = [
        inner.solid(cfg, 0.0, WALL - 0.4, CROWN - 0.01),
        cyl(0.0, 0.0, CROWN - 0.5, inner.r(CROWN), 3.0, cfg.seg(64)),
        // rebate over the lip of the wall, closed at 45 degrees
        lathe(cfg, &[[0.0, WALL - 1.0], [seat, WALL - 1.0], [seat, high], [seat - 4.0, high + 4.0], [0.0, high + 4.0]], 0.0, 0.0, 0.0, 128),
        bx(-50.0, 50.0, -50.0, 50.0, 0.0, low),
    ];
    // four round openings for swimmers low in the dome
    let mut grown = vec![column(cfg, &body, WALL - 0.4, CROWN, fold, 0.35, 77)];
    let mut holes = Vec::new();
    for a in [45.0, 135.0, -135.0, -45.0] {
        let [ring, cut] = porthole(cfg, &body, a, 53.0, 3.0);
        grown.push(ring);
        holes.push(cut);
    }
    let wall = |a: f64, z: f64| {
        let (p, n) = body.on(a, z);
        (p + n.with_z(0.0).unit() * fold(a, z), n)
    };
    // beads up the ridges end in pearls; barnacles and starfish between
    for k in 0..16 {
        let a = 22.5 * f64::from(k);
        let foot = if (a - 45.0).rem_euclid(90.0) == 0.0 { 58.6 } else { WALL + 5.0 };
        grown.push(bead(cfg, &wall, &[[a, foot], [a, 60.0], [a, CROWN - 2.0]], cfg.pick(0.75, 0.9)));
    }
    let du = (1.0 / 26.0f64).to_degrees();
    for (a, z, n) in [(12.0, 49.0, 7), (99.0, 56.0, 6), (190.0, 50.0, 7), (-80.0, 60.0, 6), (78.0, 47.6, 5), (-168.0, 63.0, 5)] {
        grown.push(barnacles(cfg, &wall, a, z, du, n, rng));
    }
    for (a, z, r) in [(-12.0, 55.0, 3.0), (146.0, 60.0, 2.8), (56.0, 65.0, 2.4), (-100.0, 50.0, 2.6)] {
        let (p, n) = wall(a, z);
        grown.push(starfish(cfg, p, n, r, 30.0));
    }
    let mut out = vec![&diff(&union(&grown), &cuts) - &union(&holes)];
    // crown: a ring of pearls, branches of coral between them
    let rim = 0.5 * (body.r(CROWN) + inner.r(CROWN));
    out.push(at(&torus(rim, cfg.pick(1.2, 1.3), 14, cfg.seg(64)), v(0.0, 0.0, CROWN)));
    for k in 0..8 {
        let [x, y] = polar(0.0, 0.0, rim + 0.3, 45.0 * f64::from(k));
        if k % 2 == 0 {
            out.push(ball(cfg, x, y, CROWN + 1.6, 1.6, [1.0; 3], 24));
        } else {
            out.push(branch_coral(cfg, v(x, y, CROWN + 0.4), v(0.03 * x, 0.03 * y, 1.0), rng.uniform(8.0, 11.0), cfg.pick(1.15, 1.3), rng));
        }
    }
    union(&out)
}

// ---------------------------------------------------------------- towers

/// A tower: a column of brain coral with a door and four openings for swimmers, under the shell of a sea snail.
fn tower(cfg: &Cfg, t: &Tower, rng: &mut Rng) -> Manifold {
    let [x, y] = t.at;
    let [eaves, tip] = ROOF;
    let body = Round { x, y, prof: vec![[1.0, 11.6], [8.0, 11.0], [24.0, 10.4], [46.0, 10.5], [eaves - 2.0, 10.9], [eaves, 11.2]] };
    let low = GROUND + 0.05;
    let [frame, door] = door(cfg, &body, 9.0, 30.5, LOFT);
    let on = |a: f64, z: f64| body.on(a, z);
    let mut grown = vec![brain_column(cfg, &body, 1.0, eaves, 0.4, 80 + t.seed), frame];
    let s = cfg.seg(64);
    let top = eaves - 9.0;
    let mut cuts = vec![
        door,
        cyl(x, y, 0.0, ROOM, top, s),
        cone(x, y, top - 0.01, ROOM, 0.3, ROOM - 0.3, s),
        // slot for the rib of the floor
        bx(x - 1.3, x + 1.3, y + 5.0, y + ROOM + 1.3, 0.0, LOFT),
    ];
    for [a, z] in t.ports {
        let [ring, cut] = porthole(cfg, &body, a, z, 2.5);
        grown.push(ring);
        cuts.push(cut);
    }
    let du = (1.0 / 10.6f64).to_degrees();
    // corals climb the wall where there is no opening
    for a in [90.0, -92.0, 178.0] {
        grown.push(climbing(cfg, &on, a + rng.uniform(-6.0, 6.0), [low + 0.4, rng.uniform(30.0, 52.0)], du, cfg.pick(1.15, 1.3), rng));
    }
    for (a, z) in [(22.0, 48.0), (-28.0, 50.0), (105.0, 8.0), (-150.0, 14.0)] {
        grown.push(barnacles(cfg, &on, a, z, du, 6, rng));
    }
    let (p, n) = on(-22.0 * t.twist, 42.0);
    grown.push(starfish(cfg, p, n, 2.4, 15.0 * t.seed as f64));
    let mut out = vec![&diff(&union(&grown), &cuts) - &bx(x - 21.0, x + 21.0, y - 21.0, y + 21.0, -1.0, low)];

    // the shell: whorls that wind upward, each bulging over the one below
    let shell = Round { x, y, prof: vec![[eaves - 0.6, 10.6], [eaves + 1.4, 11.0], [eaves + 4.0, 10.9], [eaves + 14.0, 8.4], [tip - 8.0, 3.0], [tip, 1.0]] };
    let pitch = 7.6;
    let whorl = |a: f64, z: f64| {
        let f = ((z - eaves) / pitch - t.twist * a / 360.0).rem_euclid(1.0);
        let r = shell.r(z);
        smoothstep(eaves - 0.6, eaves + 3.0, z) * (0.1 * r + 0.2) * 4.0 * f * (1.0 - f)
    };
    out.push(column(cfg, &shell, eaves - 0.6, tip, whorl, 0.0, 90 + t.seed));
    // knobs along the shoulder of the whorls
    for k in 0..40 {
        let z = eaves + 5.0 + f64::from(k) * 0.72;
        let a = t.twist * 360.0 * ((z - eaves) / pitch - 0.62);
        if z < tip - 6.0 {
            let (p, n) = shell.on(a, z);
            let p = p + n.with_z(0.0).unit() * whorl(a, z);
            out.push(at(&sphere((0.09 * shell.r(z)).max(cfg.pick(0.5, 0.65)), cfg.seg(14)), p));
        }
    }
    out.push(ball(cfg, x, y, tip + 0.8, 1.7, [1.0; 3], 28));
    out.push(cone(x, y, tip + 1.6, 1.0, cfg.pick(0.5, 0.6), 4.0, cfg.seg(20)));
    &union(&out) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 130.0)
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
