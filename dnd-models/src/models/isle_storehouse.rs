//! Siege Storehouse (#1557), 2x2. Pieces: store, vault.
//!
//! Grain, oil and salt fish for a siege, behind walls 4 mm thick. The floor lies 5 mm over the yard on a plinth with air slits, under
//! a course that stands out so that no rat climbs past it. The barrel vault lies between the two gables and lifts off. The siege has
//! begun: the rats have brought a ladder and a catapult made of a spoon. The cat that guards the stores sleeps on a barrel.
use crate::geom::v;
use crate::kits::capital::xz_prism;
use crate::kits::coast::{gull, hanging_fish};
use crate::kits::isle::*;
use crate::kits::isle_life::{buttress, flagstones};
use crate::kits::isle_yard::*;
use crate::kits::mountain::{barrel, sack};
use crate::kits::place::Local;
use crate::kits::river::{rack, sculpted};
use crate::kits::underdark::{ball, filled, frustum};
use crate::kits::village::{at, bevel_plate, bx, chain, cyl_x, cyl_y, diff, hull, prism, rod, torus, union};
use crate::kits::village_props::ladder;
use crate::rng::Rng;
use crate::sdf::{add, sub, Op};
use crate::{Built, Cfg, Manifold, Result};

const R: f64 = crate::kits::village::G - EDGE;
/// Outer faces and room: x0, x1, y0, y1.
const HOUSE: [f64; 4] = [-23.0, 23.0, -16.6, 23.4];
const ROOM: [f64; 4] = [-19.0, 19.0, -12.6, 19.4];
const T: f64 = 4.0;
/// Raised floor, and the top of the side walls, on which the vault springs.
const FLOOR: f64 = 8.0;
const SPRING: f64 = 27.0;
/// Clear width and height of the double door.
const DOOR: [f64; 2] = [16.0, 31.0];
/// Half width and rise: of the vault inside and outside, and of the gables.
const INNER: [f64; 2] = [19.0, 19.0];
const OUTER: [f64; 2] = [23.0, 22.2];
const GABLE: [f64; 2] = [23.0, 25.0];
/// How far the course at the floor stands out against the rats.
const GUARD: f64 = 1.6;
/// Keys on the side walls: distance from the middle, and their places along the wall.
const KEY_X: f64 = 20.85;
const KEY_Y: [f64; 2] = [-6.0, 13.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1557);
    filled(vec![("store", store(cfg, &mut rng)), ("vault", vault(cfg, &mut rng))])
}

/// Point on an arch of that half width and rise over the springing, at an angle from +X.
fn on_arch([a, b]: [f64; 2], deg: f64) -> [f64; 2] {
    let (s, c) = deg.to_radians().sin_cos();
    [a * c, SPRING + b * s]
}

/// The arch as a solid between y0 and y1, `grow` larger; it stands on z0.
fn arch(cfg: &Cfg, [a, b]: [f64; 2], grow: f64, z0: f64, y0: f64, y1: f64) -> Manifold {
    let n = cfg.seg(96) / 2;
    let mut p: Vec<[f64; 2]> = (0..=n).map(|i| on_arch([a + grow, b + grow], 180.0 * i as f64 / n as f64)).collect();
    if z0 < SPRING {
        p.extend([[-a - grow, z0], [a + grow, z0]]);
    }
    xz_prism(&p, y0, y1)
}

fn outside(m: &Manifold, face: usize, u: f64) -> Manifold {
    on_wall(m, HOUSE, false, face, u)
}

fn store(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x0, x1, y0, y1] = HOUSE;
    let grown = |d: f64| [x0 - d, x1 + d, y0 - d, y1 + d];
    let mut walls = vec![
        bx(x0, x1, y0, y1, 0.0, SPRING),
        arch(cfg, GABLE, 0.0, SPRING - 0.2, y0, ROOM[2]),
        arch(cfg, GABLE, 0.0, SPRING - 0.2, ROOM[3], y1),
    ];
    // courses: six on the sides, twelve on the gables
    let half = 0.5 * (y1 - y0);
    let mut cuts: Vec<Manifold> = [1, 3].map(|f| outside(&flat_joints(cfg, -half, half, 6, |_| 0.0, rng), f, 0.0)).into();
    cuts.extend([0, 2].map(|f| outside(&flat_joints(cfg, x0, x1, 12, |_| 0.0, rng), f, 0.0)));
    walls = vec![diff(&union(&walls), &cuts)];

    // the course against the rats rises at 45 degrees
    let g = grown(GUARD);
    walls.push(frustum(&grown(0.0), FLOOR - 1.0 - GUARD, &g, FLOOR - 1.0));
    walls.push(bx(g[0], g[1], g[2], g[3], FLOOR - 1.01, FLOOR));
    walls.push(bevel_plate(-R, R, -R, R, YARD, 0.6));
    // stair of three steps
    walls.extend([[-19.4, FLOOR], [-22.0, 6.3], [-24.6, 4.6]].map(|[y, z]| bx(-9.6, 9.6, y, y0 + 0.5, 0.0, z)));
    for (f, u) in [(1, -14.5), (1, 0.0), (1, 14.5), (3, -14.5), (3, 0.0), (3, 14.5), (2, -18.0), (2, 18.0)] {
        walls.push(outside(&buttress(0.0, 4.0, 1.4, FLOOR - 0.2, 24.5), f, u));
    }
    let [dw, dh] = DOOR;
    walls.push(outside(&door_frame(dw, dh).translate(0.0, 0.0, FLOOR), 0, 0.0));
    // coping of the gables
    let ring = |a: f64, b: f64| &arch(cfg, GABLE, 0.7, SPRING, a, b) - &arch(cfg, GABLE, -1.6, SPRING - 1.0, a - 1.0, b + 1.0);
    walls.push(&ring(y0 - 0.6, ROOM[2]) ^ &bx(x0, x1, -R, R, 0.0, 90.0));
    walls.push(&ring(ROOM[3], y1 + 0.6) ^ &bx(x0, x1, -R, R, 0.0, 90.0));
    let [frame, hole, bars] = barred_window(cfg, 6.0, 7.0, T, 36.0);
    walls.push(outside(&frame, 2, 0.0));

    let mut cuts = vec![
        bx(ROOM[0], ROOM[1], ROOM[2], ROOM[3], FLOOR, SPRING + 1.0),
        xz_prism(&opening(dw, dh), y0 - 6.0, ROOM[2] + 1.0).translate(0.0, 0.0, FLOOR),
        outside(&hole, 2, 0.0),
        flagstones(cfg, ROOM, FLOOR, rng, &[]),
    ];
    // air slits under the floor, three in a group
    let slits = union(&[-2.2, 0.0, 2.2].map(|x| bx(x - 0.65, x + 0.65, -1.0, 1.8, YARD + 0.3, FLOOR - GUARD - 1.1)));
    for (f, u) in [(1, -7.0), (1, 7.0), (3, -7.0), (3, 7.0), (2, -9.0), (2, 9.0), (0, -16.0)] {
        cuts.push(outside(&slits, f, u));
    }
    let mut out = vec![diff(&union(&walls), &cuts), outside(&bars, 2, 0.0)];
    for s in [-1.0, 1.0] {
        out.extend(KEY_Y.map(|y| key(1.4, [KEY_X * s, y], 90.0, SPRING)));
    }
    out.extend(front(cfg));
    out.extend(stock(cfg));
    out.extend(siege(cfg));
    &union(&out) ^ &bx(-R, R, -R, R, 0.0, 80.0)
}

/// The two leaves of the door, the hoist over it and the gull on the gable.
fn front(cfg: &Cfg) -> Vec<Manifold> {
    let [dw, dh] = DOOR;
    let y = HOUSE[2];
    // half of a door whose ring sits at the edge that is free; open, its high edge is the outer one
    let leaf = (&iron_door(cfg, dw, dh, -1.0 / 3.0) ^ &bx(0.15, 0.5 * dw, -3.0, 1.0, 0.0, 40.0)).translate(-dw - 0.3, y, FLOOR);
    let line = cfg.r_haft(0.5);
    let z = 46.6;
    let cleat = [13.2, 42.4];
    vec![
        leaf.mirror([1.0, 0.0, 0.0]),
        leaf,
        // beam on a strut, with a pulley at its end; the rope is tied up beside it
        bx(-1.2, 1.2, y - 6.2, y + 0.4, z - 1.2, z + 1.2),
        hull(&[bx(-0.8, 0.8, y - 0.1, y + 0.3, z - 6.6, z - 1.0), bx(-0.8, 0.8, y - 5.4, y, z - 1.3, z - 1.0)]),
        cyl_x(y - 6.0, z - 0.4, 1.7, -1.8, 1.8, cfg.seg(32)),
        torus(1.7, line, 12, cfg.seg(32)).rotate(0.0, 90.0, 0.0).translate(0.0, y - 6.0, z - 0.4),
        chain(&[v(1.6, y - 6.0, z + 0.6), v(cleat[0], y - 0.5, cleat[1])], &[line], 16),
        bx(cleat[0] - 1.5, cleat[0] + 1.5, y - 1.1, y + 0.3, cleat[1] - 0.6, cleat[1] + 0.6),
        torus(1.5, line, 12, cfg.seg(32)).rotate(90.0, 0.0, 0.0).translate(cleat[0], y - 0.4, cleat[1] - 1.6),
        at(&gull(cfg), v(-1.0, y + 2.2, SPRING + GABLE[1] + 1.3)),
    ]
}

/// Racks along both side walls, salt fish at the back, a sack at the door, and the cat.
fn stock(cfg: &Cfg) -> Vec<Manifold> {
    let z = FLOOR - 0.1;
    let mid = 0.5 * (ROOM[2] + ROOM[3]);
    let back = ROOM[3];
    let mut out = vec![
        rack(cfg, 30.0, 0).rotate(0.0, 0.0, 90.0).translate(ROOM[0] + 2.75, mid, z),
        rack(cfg, 30.0, 2).rotate(0.0, 0.0, -90.0).translate(ROOM[1] - 2.75, mid, z),
        sack(cfg, -10.6, -10.2, z, 4.0, 4.2, 6.6),
    ];
    // barrels of salt fish along the back wall, two of them open
    for (i, x) in [-10.2, -5.1, 0.0, 5.1, 10.2].into_iter().enumerate() {
        out.push(barrel(cfg, x, back - 2.5, z, 2.5, 7.4));
        if i == 1 || i == 3 {
            // heads and tails stick out of the salt
            for (dx, dy, h) in [(-0.9, 0.3, 3.0), (0.8, 0.5, 2.6), (0.1, -0.9, 2.2)] {
                let p = v(x + dx, back - 2.5 + dy, z + 7.0);
                out.push(chain(&[p, p + v(0.3 * dx, 0.3 * dy, 0.6 * h), p + v(0.4 * dx, 0.4 * dy, h)], &[0.85, 0.75, 0.5], 14));
                out.push(hull(&[-0.8, 0.8].map(|q| ball(cfg, p[0] + 0.4 * dx + q, p[1] + 0.4 * dy, p[2] + h + 0.3, cfg.pick(0.42, 0.55), [1.0; 3], 12))));
            }
        }
    }
    // dried fish on a rail over them, flat on the wall
    let rail = FLOOR + 27.0;
    out.push(cyl_x(back - 0.7, rail, cfg.pick(0.55, 0.7), -11.0, 11.0, 16));
    out.extend([-9.4, -6.6, 6.6, 9.4].map(|x| hanging_fish(cfg, x, back - 0.25, rail, 7.4)));
    out.extend([-10.9, -3.6, 3.6, 10.9].map(|x| cyl_y(x, rail, 0.8, back - 1.3, back + 0.3, 16)));
    out.push(at(&sculpted(cfg, &cat(cfg)), v(0.0, back - 2.5, z + 7.3)));
    out
}

/// Cat asleep on a barrel, curled up, its chin on its tail; it looks to -Y.
fn cat(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(0.0, 0.0, 0.0), crate::geom::M3::ID, 1.0);
    let t = cfg.pick(0.5, 0.6);
    let mut o = vec![
        add(k.ell([0.3, 0.3, 1.0], [2.2, 1.6, 1.3]), 0.0),
        add(k.ell([-1.3, -0.7, 1.2], [1.1, 1.0, 0.95]), 0.2),
        add(k.vine(&[[2.2, 0.7, 0.6], [2.5, -0.9, 0.5], [0.9, -1.7, 0.5], [-1.0, -1.7, 0.5]], &[t + 0.15, t + 0.1, t, t]), 0.12),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([-1.3 + 0.6 * s, -0.5, 1.8], [-1.3 + 0.75 * s, -0.4, 2.5], 0.45, 0.28), 0.08));
        if !cfg.fdm {
            // eyes shut
            o.push(sub(k.cone([-1.3 + 0.25 * s, -1.66, 1.35], [-1.3 + 0.62 * s, -1.56, 1.35], 0.12, 0.12), 0.03));
        }
    }
    o
}

/// Rat on its hind legs in the frame k, 4.9 mm high, looking to -Y, with its hands at two points (x > 0, x < 0).
fn rat(cfg: &Cfg, k: &Local, hands: [[f64; 3]; 2], tail: &[[f64; 3]]) -> Vec<Op> {
    let t = cfg.pick(0.42, 0.55);
    let mut o = vec![
        add(k.ell([0.0, 0.2, 1.7], [1.15, 1.1, 1.65]), 0.0),
        add(k.cone([0.0, -0.2, 3.5], [0.0, -1.7, 3.2], 0.95, 0.42), 0.3),
        add(k.vine(tail, &vec![t; tail.len()]), 0.15),
    ];
    for (s, h) in [(1.0, hands[0]), (-1.0, hands[1])] {
        o.push(add(k.sphere([0.75 * s, 0.1, 4.25], 0.62), 0.06));
        o.push(add(k.ell([0.65 * s, -0.6, 0.3], [0.5, 0.95, 0.4]), 0.1));
        o.push(add(k.cone([0.85 * s, -0.3, 2.5], h, t + 0.08, t), 0.12));
        if !cfg.fdm {
            o.push(sub(k.sphere([0.5 * s, -0.95, 3.95], 0.2), 0.03));
        }
    }
    o
}

/// The besiegers in front of the house: a ladder on the right, a spoon on a stone on the left.
fn siege(cfg: &Cfg) -> Vec<Manifold> {
    const TAIL: [[f64; 3]; 4] = [[0.0, 1.0, 0.6], [0.6, 2.2, 0.45], [1.8, 2.8, 0.45], [2.9, 2.4, 0.45]];
    let s = cfg.seg(24);
    let y = YARD - 0.1;
    let x = 20.2;
    let climber = ground(v(x, -22.7, 5.0), 180.0);
    let helper = ground(v(x - 5.2, -21.6, y), 90.0);
    let gunner = ground(v(-22.6, -21.8, y), 90.0);
    let mut out = vec![
        ladder(cfg, [x, -23.8, y], [x, -17.9, FLOOR + 0.6], 3.2, 4, cfg.r_haft(0.45), cfg.r_haft(0.4), 1.2),
        sculpted(cfg, &rat(cfg, &climber, [[1.2, -3.0, 2.9], [-1.2, -2.6, 2.3]], &[[0.0, 1.0, 0.6], [0.2, 1.7, -0.4], [0.7, 1.6, -1.5], [0.4, 1.3, -2.3]])),
        // it holds the ladder and looks up
        sculpted(cfg, &rat(cfg, &helper, [[0.9, -3.5, 3.2], [-0.9, -3.5, 1.3]], &TAIL)),
        sculpted(cfg, &rat(cfg, &gunner, [[0.8, -1.7, 2.3], [-0.8, -1.7, 2.5]], &TAIL.map(|p| [-p[0], p[1].min(2.0), p[2]]))),
    ];
    // the spoon rests on a stone; a cheese lies in it
    let (low, high) = (v(-13.2, -21.8, y + 0.9), v(-21.2, -21.8, y + 2.7));
    out.extend([
        rod(low, high, cfg.pick(0.6, 0.7), s),
        ball(cfg, high[0], high[1], high[2], 0.9, [1.2, 1.0, 0.8], 16),
        ball(cfg, low[0], low[1], low[2], 2.0, [1.25, 1.0, 0.5], 28),
        ball(cfg, -17.0, -21.8, y + 0.6, 1.5, [1.0, 1.2, 0.8], 20),
        prism(&[[-1.0, 0.0], [1.0, 0.0], [0.0, 1.9]], -1.3, 1.1).translate(low[0], low[1], low[2] + 0.5),
    ]);
    out
}

/// The barrel vault with ribs and slabs outside. It is a plain tube along Y, so it prints standing on its end.
fn vault(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (y0, y1) = (ROOM[2] + 0.25, ROOM[3] - 0.25);
    let foot = SPRING + 0.05;
    let shell = arch(cfg, OUTER, 0.0, SPRING, y0, y1);
    let (g, dep) = (cfg.pick(0.35, 0.6), cfg.pick(0.4, 0.45));
    let mut joints = Vec::new();
    let n = 11;
    for i in 0..n {
        let (a, b) = (180.0 * i as f64 / n as f64, 180.0 * (i + 1) as f64 / n as f64);
        let [p, q] = [a, b].map(|d| on_arch(OUTER, d));
        if i > 0 {
            joints.push(cyl_y(p[0], p[1], dep, y0 - 1.0, y1 + 1.0, 8));
        }
        if !cfg.fdm {
            let far = [a, b].map(|d| on_arch([OUTER[0] + 2.0, OUTER[1] + 2.0], d));
            let near = [p, q].map(|e| [e[0] * (1.0 - dep / OUTER[0]), SPRING + (e[1] - SPRING) * (1.0 - dep / OUTER[1])]);
            let mut y = y0 + if i % 2 == 0 { 4.6 } else { 8.2 } + rng.uniform(-0.6, 0.6);
            while y < y1 - 2.0 {
                joints.push(xz_prism(&[near[0], far[0], far[1], near[1]], y - 0.5 * g, y + 0.5 * g));
                y += rng.uniform(6.6, 8.4);
            }
        }
    }
    let mut body = vec![diff(&shell, &joints)];
    // ribs whose flanks rise at 45 degrees in the direction of the print
    for y in [y0 + 1.6, y0 + 11.0, y1 - 11.0, y1 - 1.6] {
        let rib = [(1.6, 0.0), (0.8, 0.8)].map(|(w, h)| arch(cfg, OUTER, h, SPRING, (y - w).max(y0), (y + w).min(y1)));
        body.push(hull(&rib));
    }
    let mut cuts = vec![arch(cfg, INNER, 0.0, SPRING - 1.0, y0 - 1.0, y1 + 1.0), bx(-40.0, 40.0, -40.0, 40.0, 0.0, foot)];
    for s in [-1.0, 1.0] {
        cuts.extend(KEY_Y.map(|y| keyhole(cfg, 1.4, [KEY_X * s, y], 90.0, SPRING)));
    }
    diff(&union(&body), &cuts)
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
