//! Artificers' Academy (#1608), 3x2. Pieces: school, roof.
//!
//! Left the lecture room with three tiers of benches, right the laboratory with its test stands; before it the founder, whose
//! halo is a gear.
use crate::geom::v;
use crate::kits::cog::{boiler, chick, gauge, pipe, plate, street, upright, valve, Gear, GROUND};
use crate::kits::cog_house::{chimney, dormer, lamp, partition, riser, skylight, vent, Head, Mansard, Storey, GEAR, SEAT};
use crate::kits::infernal::{bottle, inner, outer, tool_board};
use crate::kits::underdark::{ball, filled, frustum, rock, stool};
use crate::kits::village::{bx, chain, cyl, cyl_y, diff, rod, union};
use crate::kits::village_props::anvil;
use crate::kits::capital;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cuboid, RoundCone, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Outer faces of the walls (x0, x1, y0, y1), floor and wall head.
const R: [f64; 4] = [-34.0, 34.0, -9.0, 22.0];
const FZ: f64 = 3.4;
const ZW: f64 = 38.0;
/// Wall between lecture room and laboratory, and the passage in it (y0, y1).
const MID: [f64; 2] = [4.0, 6.4];
const PASSAGE: [f64; 2] = [7.4, 19.2];
const DOOR: [f64; 4] = [-6.2, FZ, 13.0, 30.6];
/// Tiers of the lecture room: number, depth, rise; the aisle beside them is this wide.
const TIERS: [f64; 3] = [3.0, 5.6, 3.4];
const AISLE: f64 = 5.4;
/// The founder.
const STATUE: [f64; 2] = [20.0, -17.4];
/// Skylights: middles along the roof, clear size.
const LIGHTS: [f64; 4] = [-22.0, -8.6, 10.6, 24.0];
const LIGHT: [f64; 2] = [8.0, 5.6];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1608);
    filled(vec![("school", school(cfg, &mut rng)), ("roof", roof(cfg))])
}

fn school(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut s = Storey::new(R, [GROUND - 0.5, FZ, ZW]);
    let inn = s.inn();
    let [front, back, left, right] = &mut s.faces;
    front.door(cfg, DOOR, Head::Round).window(cfg, [-24.0, 14.0, 9.0, 16.0], Head::Round, true).window(cfg, [13.0, 13.0, 9.0, 17.0], Head::Round, true);
    front.window(cfg, [26.0, 13.0, 7.0, 17.0], Head::Round, false);
    front.add([riser(cfg, -16.4, 8.0, 34.0), valve(cfg, v(-16.4, -1.7, 15.0), 1.7, 1.4)]);
    front.add([plate(cfg, 3.0, 7.0, 10.0, 34.0), gauge(cfg, 5.0, -0.4, 28.0, 1.7, 60.0), gauge(cfg, 5.0, -0.4, 17.0, 1.7, 110.0)]);
    // lesson for the street: gears of every size on the rear wall
    let first = Gear { c: [22.0, 22.0], n: 18, a: 0.0 };
    let second = first.next(188.0, 12, 0.4);
    let third = second.next(160.0, 8, 0.4);
    let fourth = third.next(205.0, 8, 0.4);
    back.add([first, second, third, fourth].map(|g| g.solid(cfg, GEAR)));
    back.window(cfg, [-23.6, 13.0, 9.0, 16.0], Head::Cut, false);
    back.add([pipe(cfg, &[v(-16.0, 0.3, 9.6), v(-14.0, -1.5, 9.6), v(28.0, -1.5, 9.6), v(30.0, 0.3, 9.6)], 1.1, &[(1, 0.08), (1, 0.36), (1, 0.64), (1, 0.92)])]);
    back.add([valve(cfg, v(-6.0, -1.5, 9.6), 1.8, 0.6)]);
    left.porthole(cfg, -7.4, 25.0, 4.4).porthole(cfg, 7.4, 25.0, 4.4).add([plate(cfg, -10.0, 10.0, 9.0, 15.0)]);
    left.add([-6.0, 0.0, 6.0].map(|x| gauge(cfg, x, -0.4, 12.0, 2.1, 70.0 + 7.0 * x)));
    right.window(cfg, [6.0, 13.0, 9.0, 16.0], Head::Cut, true).add([riser(cfg, -2.0, 8.0, 34.0)]);
    let one = Gear { c: [-8.6, 18.0], n: 8, a: 0.0 };
    right.add([one.solid(cfg, GEAR), one.next(88.0, 8, 0.4).solid(cfg, GEAR)]);

    let wall = partition(cfg, [MID[0], MID[1], R[2] + 1.2, R[3] - 1.2], FZ - 0.4, ZW - SEAT);
    let wall = &wall - &bx(MID[0] - 1.0, MID[1] + 1.0, PASSAGE[0], PASSAGE[1], FZ, FZ + 30.2);
    let fit = &union(&[lecture(cfg, inn), laboratory(cfg, inn)].concat()) ^ &s.space();

    let y = R[2];
    let [sx, sy] = STATUE;
    let keep = [[R[0] - 0.6, R[1] + 0.6, y - 0.6, R[3] + 0.6], [-15.4, 3.0, y - 5.0, y], [sx - 6.2, sx + 6.2, sy - 6.2, sy + 6.2], [-30.2, -25.0, -20.6, -15.4]];
    let mut out = vec![s.solid(cfg), wall, fit, street(cfg, 3.0, 2.0, &[], &keep, rng)];
    out.push(bx(-15.0, 2.6, y - 4.6, y + 0.5, GROUND - 0.5, FZ - 0.4));
    out.push(bx(-14.2, 1.8, y - 3.0, y + 0.5, GROUND, FZ));
    out.extend((0..5).map(|k| ball(cfg, -13.2 + 3.5 * k as f64, y - 2.2, FZ, 0.5, [1.0, 1.0, 0.7], 12)));
    out.push(founder(cfg).translate(sx, sy, GROUND));
    out.push(lamp(cfg, -27.6, -18.0, 28.0));
    out.push(vent(cfg, -34.0, -21.4, 6.6));
    out.push(vent(cfg, 6.4, -21.8, 0.0));
    // a pupil's chick on its first walk
    out.push(chick(cfg, true).rotate(0.0, 0.0, 60.0).translate(-11.0, -19.6, GROUND));
    &union(&out) ^ &bx(-37.9, 37.9, -25.2, 25.2, 0.0, 99.0)
}

/// Lecture room: tiers with desks that rise toward the left wall, steps beside them, a board, a desk with a model on it.
fn lecture(cfg: &Cfg, r: [f64; 4]) -> Vec<Manifold> {
    let [n, d, h] = TIERS;
    let (x0, y0, y1) = (r[0], r[2], r[3]);
    let ya = y0 + AISLE;
    let g = cfg.pick(0.17, 0.25);
    let mut out = Vec::new();
    for k in 0..n as usize {
        let k = k as f64;
        let (x, z) = (x0 + d * (n - k), FZ + h * (k + 1.0));
        // tier with boards on its front
        let block = bx(x0 - 0.5, x, ya, y1 + 0.5, z - h - 0.4, z);
        let joints: Vec<Manifold> = (1..6).map(|i| ya + (y1 - ya) * i as f64 / 6.0).map(|y| bx(x - 0.35, x + 1.0, y - g, y + g, z - h + 0.4, z - 0.4)).collect();
        out.push(diff(&block, &joints));
        // desk along the front edge, bench behind it
        out.push(bx(x - 1.7, x - 0.5, ya + 0.6, y1 + 0.5, z - 0.3, z + 4.2));
        out.push(bx(x - 2.3, x - 0.2, ya + 0.6, y1 + 0.5, z + 3.8, z + 4.8));
        out.push(bx(x - 5.0, x - 3.4, ya + 0.6, y1 + 0.5, z - 0.3, z + 2.4));
        // books and papers
        for (i, t) in [0.2, 0.52, 0.8].into_iter().enumerate() {
            let y = ya + (y1 - ya) * t + 0.7 * k;
            out.push(bx(x - 2.0, x - 0.6, y - 0.9, y + 0.9, z + 4.6, z + if i % 2 == 0 { 5.5 } else { 6.2 }));
        }
        // two solid steps to each tier
        out.push(bx(x0 - 0.5, x + 0.5 * d, y0 - 0.5, ya + 0.1, FZ - 0.4, z - 0.5 * h));
        out.push(bx(x0 - 0.5, x, y0 - 0.5, ya + 0.1, FZ - 0.4, z));
    }
    // board on the wall to the laboratory: a wheel and its pinion in chalk
    let wall = [0.0, MID[0], y0, y1];
    let draft = Gear { c: [-2.4, FZ + 16.6], n: 8, a: 0.0 };
    let board = union(&[
        bx(-7.0, 5.6, -0.8, 0.5, FZ + 10.0, FZ + 23.0),
        bx(-7.6, 6.2, -1.3, 0.5, FZ + 22.4, FZ + 23.8),
        bx(-7.6, 6.2, -1.9, 0.5, FZ + 9.0, FZ + 10.4),
        draft.solid(cfg, 0.6).translate(0.0, -0.7, 0.0),
        rod(v(3.4, -0.8, FZ + 12.4), v(3.4, -0.8, FZ + 20.6), cfg.pick(0.4, 0.5), 12),
        rod(v(2.0, -0.8, FZ + 14.4), v(4.8, -0.8, FZ + 18.6), cfg.pick(0.4, 0.5), 12),
    ]);
    // the wall runs from the front to the passage: its middle lies in front of the middle of the room
    let shift = (y0 + y1) / 2.0 - (y0 + PASSAGE[0]) / 2.0;
    out.push(inner(&board.translate(shift + 0.7, 0.0, 0.0), "right", wall));
    // the lecturer's desk with a model of two wheels
    out.push(capital::table(cfg, -4.0, 14.0, FZ, 5.0, 9.0, 8.2));
    let low = Gear { c: [0.0, 0.0], n: 8, a: 0.0 };
    let model = union(&[low.solid(cfg, 1.2), low.next(80.0, 8, 0.4).solid(cfg, 1.2)]).scale(0.5, 1.0, 0.5).rotate(0.0, 0.0, 90.0);
    out.push(union(&[model.translate(0.0, 0.0, 3.2), bx(-0.9, 0.4, -1.6, 1.6, -0.2, 8.4)]).translate(-4.0, 13.0, FZ + 8.2));
    out
}

/// Laboratory: three test stands (gears under load, a drop hammer, a boiler under pressure), a bench with flasks, tools.
fn laboratory(cfg: &Cfg, r: [f64; 4]) -> Vec<Manifold> {
    let z = FZ;
    let y1 = r[3];
    let mut out = Vec::new();
    // stand 1: two wheels between uprights, one with a weight on its rim
    let big = Gear { c: [0.0, z + 11.0], n: 12, a: 0.0 };
    let small = big.next(35.0, 8, 0.4);
    let mut rig = vec![big.solid(cfg, 1.6), small.solid(cfg, 1.6), bx(-6.0, 10.6, -2.6, 2.6, z - 0.3, z + 1.4)];
    for g in [big, small] {
        rig.push(bx(g.c[0] - 1.1, g.c[0] + 1.1, 0.0, 2.0, z + 1.0, g.c[1] + 1.6));
    }
    rig.push(rod(v(-4.4, -0.8, z + 11.0), v(-4.4, -0.8, z + 5.0), 0.9, 12));
    rig.push(ball(cfg, -4.4, -0.8, z + 4.4, 1.7, [1.0; 3], 24));
    out.push(union(&rig).translate(13.4, 0.0, 0.0));
    // stand 2: drop hammer over an anvil
    let (hx, hy) = (26.6, 8.0);
    out.push(bx(hx - 5.0, hx + 5.0, hy - 3.2, hy + 3.2, z - 0.3, z + 1.2));
    out.push(anvil(cfg, hx, hy, z + 1.0));
    out.extend([-4.0, 4.0].map(|d| bx(hx + d - 0.9, hx + d + 0.9, hy - 0.9, hy + 0.9, z + 1.0, z + 24.0)));
    out.push(bx(hx - 5.2, hx + 5.2, hy - 1.2, hy + 1.2, z + 22.4, z + 24.6));
    out.push(bx(hx - 3.6, hx + 3.6, hy - 1.8, hy + 1.8, z + 14.0, z + 18.0));
    out.push(rod(v(hx, hy, z + 17.0), v(hx, hy, z + 23.0), 0.95, 16));
    // stand 3: a boiler that takes all the steam the pupils dare
    let (bx0, by) = (27.4, y1 - 4.4);
    out.push(boiler(cfg, bx0, by, z, 3.4, 15.0, -20.0));
    out.push(union(&[cyl_y(0.0, z + 21.0, 2.6, -1.0, 1.0, cfg.seg(32)), gauge(cfg, 0.0, -0.9, z + 21.0, 2.6, 5.0), cyl(0.0, 0.0, z + 16.0, 1.0, 4.0, 20)]).translate(bx0, by, 0.0));
    // bench with flasks along the rear wall, tools on the front wall between the windows
    out.push(capital::table(cfg, 16.0, y1 - 2.9, z, 13.0, 6.0, 8.4));
    for (x, r, h, kind) in [(11.4, 1.3, 4.4, 0.0), (14.6, 1.0, 5.4, 1.0), (17.4, 1.5, 4.8, 0.0)] {
        out.push(bottle(cfg, x, y1 - 2.8, z + 8.4, r, h, kind));
    }
    out.push(chick(cfg, false).translate(20.6, y1 - 3.0, z + 8.4));
    out.push(stool(cfg, 16.0, y1 - 8.2, z, 5.0, 1.7));
    out.push(inner(&tool_board(cfg, 11.0, z + 27.0).translate(6.0, 0.0, 0.0), "right", r));
    out.push(capital::shelf(8.0, 17.6, y1, z + 17.0, 3.4, 1.0));
    out.extend([9.8, 12.8, 15.8].map(|x| chick(cfg, true).rotate(0.0, 0.0, 12.0 * (x - 12.8)).translate(x, y1 - 1.9, z + 18.0)));
    out
}

/// The founder in stone on a pedestal, 31 tall: a long coat and a beard, a hammer in one hand, the first plan in the other, and
/// a brass gear for a halo.
fn founder(cfg: &Cfg) -> Manifold {
    let a = 4.2;
    let base = union(&[
        bx(-a - 1.4, a + 1.4, -a - 1.4, a + 1.4, -0.5, 1.4),
        frustum(&[-a - 0.8, a + 0.8, -a - 0.8, a + 0.8], 1.39, &[-a, a, -a, a], 2.2),
        bx(-a, a, -a, a, 2.0, 7.4),
        frustum(&[-a, a, -a, a], 7.0, &[-a - 0.7, a + 0.7, -a - 0.7, a + 0.7], 7.7),
        bx(-a - 0.7, a + 0.7, -a - 0.7, a + 0.7, 7.69, 8.8),
        // plaque with a gear
        plate(cfg, -3.0, 3.0, 3.0, 6.8).translate(0.0, -a, 0.0),
    ]);
    let z = 8.8;
    let cone = |p: [f64; 3], q: [f64; 3], r0: f64, r1: f64| RoundCone(v(p[0], p[1], p[2] + z), v(q[0], q[1], q[2] + z), r0, r1);
    let mut o = vec![
        add(cone([0.0, 0.0, 1.6], [0.0, 0.0, 9.0], 3.3, 2.2), 0.0),
        add(cone([0.0, 0.0, 9.0], [0.0, 0.0, 13.0], 2.2, 2.5), 0.6),
        add(cone([-1.8, 0.0, 14.0], [1.8, 0.0, 14.0], 1.5, 1.5), 0.6),
        add(Sphere(v(0.0, -0.4, 17.6 + z), 1.75), 0.3),
        // beard, nose, brows, hair
        add(cone([0.0, -1.5, 16.8], [0.0, -2.3, 13.4], 1.15, 0.6), 0.3),
        add(Sphere(v(0.0, -2.15, 17.7 + z), 0.45), 0.15),
        add(cone([-0.9, -1.75, 18.4], [0.9, -1.75, 18.4], 0.4, 0.4), 0.15),
        add(cone([0.0, 0.3, 18.2], [0.0, 1.1, 15.6], 1.7, 1.2), 0.4),
        // right arm with the hammer, left arm with the plan
        add(cone([-2.6, 0.0, 14.0], [-4.4, -0.6, 10.8], 1.35, 1.15), 0.4),
        add(cone([-4.4, -0.6, 10.8], [-3.6, -3.4, 12.4], 1.15, 0.95), 0.3),
        add(cone([2.6, 0.0, 14.0], [4.0, -0.6, 10.6], 1.35, 1.15), 0.4),
        add(cone([4.0, -0.6, 10.6], [1.6, -3.0, 10.4], 1.15, 0.95), 0.3),
        add(cone([-3.7, -3.6, 9.0], [-3.6, -3.6, 15.4], 0.65, 0.65), 0.1),
        add(Cuboid(v(-3.6, -3.6, 15.9 + z), v(1.9, 0.95, 0.95), 0.2, crate::geom::M3::ID), 0.1),
        add(cone([2.0, -3.4, 8.4], [1.2, -3.4, 13.0], 0.9, 0.9), 0.1),
        // belt
        add(cone([-1.2, -1.2, 9.2], [1.2, -1.2, 9.2], 1.35, 1.35), 0.2),
    ];
    // folds of the coat, and its opening in front
    for k in 0..9 {
        let t = 2.0 * PI * k as f64 / 9.0 - PI / 2.0;
        let (s, c) = t.sin_cos();
        o.push(sub(cone([2.5 * c, 2.5 * s, 7.6], [3.7 * c, 3.7 * s, 0.6], 0.15, 0.6), 0.3));
    }
    let man = &rock(cfg, &o, 0.17) - &bx(-9.0, 9.0, -9.0, 9.0, 0.0, z - 0.6);
    let halo = Gear { c: [0.0, 0.0], n: 14, a: 0.0 }.solid(cfg, 1.0).scale(0.72, 1.0, 0.72);
    let stay = chain(&[v(0.0, 1.6, z + 12.0), v(0.0, 1.9, z + 17.6)], &[1.2], 16);
    union(&[base, man, halo.translate(0.0, 1.9, z + 17.8), stay])
}

/// Copper roof; four skylights on its level top, dormers toward the street, chimneys, a pipe that carries steam to each end.
fn roof(cfg: &Cfg) -> Manifold {
    let m = Mansard::new(R, ZW, 12.6, 11.0);
    let (ze, zt) = (m.eaves(), m.top());
    let cy = (R[2] + R[3]) / 2.0;
    let lights = LIGHTS.map(|x| skylight(cfg, x, cy, zt, LIGHT, 7.0));
    let mut more: Vec<Manifold> = lights.iter().map(|l| l[0].clone()).collect();
    more.extend([-21.0, 10.5, 22.0].map(|u| outer(&dormer(cfg, u, ze, 12.0), "front", R)));
    more.extend([-15.0, 1.0, 17.0].map(|u| outer(&dormer(cfg, u, ze, 12.0), "back", R)));
    more.push(chimney(cfg, [1.0, cy + 1.0], 3.0, zt - 4.0, zt + 14.0, 8.0));
    // gable over the door with the emblem of the school: gear, hammer and spanner
    let u = DOOR[0];
    let y = R[2] - 1.6;
    let house = |w: f64, up: f64, y0: f64, y1: f64| upright(&[[u - w, ze + up], [u + w, ze + up], [u + w, ze + 7.0], [u, ze + 7.0 + w], [u - w, ze + 7.0]], y0, y1);
    more.push(house(7.4, 0.0, y, R[2] + 9.9));
    more.push(&house(7.4, 0.0, y - 0.8, y) - &house(6.0, 1.4, y - 2.0, y + 1.0));
    let r = cfg.pick(0.7, 0.8);
    let bar = |a: f64| rod(v(-5.0, 0.0, 0.0), v(4.0, 0.0, 0.0), r, 16).rotate(0.0, -a, 0.0).translate(u, y - 1.2, ze + 6.4);
    more.push(Gear { c: [u, ze + 6.4], n: 8, a: 22.5 }.solid(cfg, 1.0).translate(0.0, y, 0.0));
    more.extend([bar(45.0), bar(135.0)]);
    more.push(bx(-1.0, 1.0, -0.8, 0.8, -1.8, 1.8).rotate(0.0, -45.0, 0.0).translate(u + 2.9, y - 1.0, ze + 9.3));
    more.push(ball(cfg, u - 2.9, y - 1.0, ze + 9.3, 1.3, [1.0, 0.7, 1.0], 20));
    let m = diff(&m.solid(cfg, &more), &lights.iter().map(|l| l[1].clone()).collect::<Vec<_>>());
    union(&[vec![m], lights.iter().map(|l| l[2].clone()).collect()].concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// The founder, hammer, plan and halo are one body that stays on the plate.
    #[test]
    fn founder_is_one_body() {
        for fdm in [false, true] {
            let m = founder(&Cfg { draft: true, fdm, ..Cfg::default() });
            assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "fdm {fdm}");
            let b = crate::kits::village::bounds(&m);
            assert!(b[1] + STATUE[1] > -25.2 && b[4] + STATUE[1] < R[2] - 2.0, "{b:.1?}");
        }
    }

    /// Skylights stay on the level top and clear of the chimney and each other; the door opens before the tiers.
    #[test]
    fn rooms_and_lights_fit() {
        assert!((R[3] - R[2]) / 2.0 + 1.6 - 11.0 >= LIGHT[1] / 2.0 + 2.0, "a curb hangs over the slope");
        assert!(LIGHTS.windows(2).all(|p| p[1] - p[0] > LIGHT[0] + 4.0));
        assert!(LIGHTS.iter().all(|x| (x - 1.0).abs() > LIGHT[0] / 2.0 + 2.0 + 3.0));
        assert!(R[0] + 2.4 + TIERS[0] * TIERS[1] + 0.5 * TIERS[1] <= DOOR[0] - DOOR[2] / 2.0 + 0.8, "the steps block the door");
    }
}
