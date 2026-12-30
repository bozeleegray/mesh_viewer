//! Automaton Works (#1611), 3x2. Pieces: works, roof.
//!
//! Clockwork soldiers take shape on the belt along the rear wall: legs, open trunk, arms, head. A trunk hangs from the overhead
//! rail, and before the winding machine a finished soldier gets his first turn of the key.
use crate::geom::v;
use crate::kits::capital::table;
use crate::kits::cog::{gauge, plate, rivet, street, valve, Gear, GROUND};
use crate::kits::cog_house::{chimney, dormer, lamp, leaf, riser, skylight, vent, Head, Mansard, Storey, GEAR};
use crate::kits::cog_works::{claw, crate_box, great_key, legs, soldier, strut, trunk};
use crate::kits::infernal::{inner, outer, tool_board};
use crate::kits::underdark::{ball, filled, lathe};
use crate::kits::village::{arange, bx, chain, cyl, cyl_x, cyl_y, diff, hull, rod, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Outer faces of the walls (x0, x1, y0, y1), floor and wall head.
const R: [f64; 4] = [-34.5, 34.5, -14.5, 21.5];
const F: f64 = 3.4;
const W: f64 = 40.0;
/// The belt: its ends in x, its middle in y, half its width, its height above the floor.
const BELT: [f64; 5] = [-31.2, 15.6, 11.5, 4.0, 4.5];
/// Where the four stages stand on it.
const STAGES: [f64; 4] = [-27.0, -17.4, -5.0, 9.0];
/// Height of the overhead rail above the floor, its y, its free end.
const RAIL: [f64; 3] = [30.0, 0.5, 6.0];
/// The soldier at the winding machine, and the front of the machine.
const WOUND: [f64; 2] = [14.6, -1.0];
const MACHINE: f64 = 27.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1611);
    filled(vec![("works", works(cfg, &mut rng)), ("roof", roof(cfg))])
}

fn works(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut s = Storey::new(R, [GROUND - 0.5, F, W]);
    let inn = s.inn();
    let [front, back, left, right] = &mut s.faces;
    front.door(cfg, [-20.0, F, 15.0, 31.0], Head::Flat);
    for x in [4.0, 20.0] {
        front.window(cfg, [x, 12.0, 9.0, 15.0], Head::Round, false);
    }
    front.add([riser(cfg, -6.4, 8.0, 35.0)]);
    // four small gears in a row over the windows
    let mut g = Gear { c: [0.4, 33.0], n: 8, a: 0.0 };
    for _ in 0..4 {
        front.add([g.solid(cfg, GEAR)]);
        g = g.next(0.0, 8, 0.4);
    }
    // rear: two portholes, the drive of the belt
    back.porthole(cfg, -23.0, 22.0, 4.4).porthole(cfg, 23.0, 22.0, 4.4);
    let big = Gear { c: [5.0, 24.0], n: 18, a: 0.0 };
    let less = big.next(195.0, 10, 0.4);
    back.add([big.solid(cfg, GEAR), less.solid(cfg, GEAR), less.next(-100.0, 8, 0.4).solid(cfg, GEAR)]);
    back.add([plate(cfg, 0.0, 12.0, 7.4, 13.0), gauge(cfg, 3.0, -0.4, 10.2, 2.0, 50.0), gauge(cfg, 9.0, -0.4, 10.2, 2.0, 110.0)]);
    left.window(cfg, [0.0, 13.0, 9.0, 14.0], Head::Round, false).add([riser(cfg, -10.6, 8.0, 35.0), Gear { c: [10.4, 24.0], n: 8, a: 0.0 }.solid(cfg, GEAR)]);
    // right: the mainspring that drives the winding machine, behind a riveted plate
    let spring = Gear { c: [0.0, 22.0], n: 20, a: 0.0 };
    right.add([plate(cfg, -13.0, 13.0, 9.0, 35.0), spring.solid(cfg, GEAR).translate(0.0, -0.3, 0.0)]);
    right.add([-10.4, 10.4].map(|x| gauge(cfg, x, -0.4, 31.8, 1.9, 60.0 - 4.0 * x)));

    let fit = &union(&line(cfg, inn)) ^ &s.space();
    let keep = [[R[0] - 0.8, R[1] + 0.8, R[2] - 0.8, R[3] + 0.8]];
    let mut out = vec![s.solid(cfg), fit, street(cfg, 3.0, 2.0, &[], &keep, rng)];
    out.push(bx(-29.4, -10.6, R[2] - 4.0, R[2] + 0.5, GROUND - 0.5, F - 0.4));
    // the first of the series keeps watch at the gate; a crate of the last delivery
    out.push(cyl(-3.0, -20.6, GROUND - 0.5, 4.2, 1.7, cfg.seg(40)));
    out.push(soldier(cfg, 3).translate(-3.0, -20.4, GROUND + 1.2));
    out.push(crate_box(cfg, [27.0, -20.2, GROUND], [8.0, 6.4, 5.6], 8.0));
    out.push(crate_box(cfg, [27.6, -20.0, GROUND + 5.6], [5.6, 5.0, 4.4], -14.0));
    out.push(legs(cfg).rotate(0.0, 0.0, 25.0).translate(16.4, -20.4, GROUND));
    out.push(lamp(cfg, -34.4, -21.6, 27.0));
    out.push(vent(cfg, 8.0, -21.6, 0.0));
    &union(&out) ^ &bx(-37.9, 37.9, -25.2, 25.2, 0.0, 99.0)
}

fn line(cfg: &Cfg, inn: [f64; 4]) -> Vec<Manifold> {
    let z = F;
    let [b0, b1, by, bw, bh] = BELT;
    let (y0, y1) = (by - bw, by + bw);
    // belt: a riveted frame, slats round two drums
    let zb = z + bh - 1.3;
    let slats: Vec<Manifold> = arange(b0 + 2.2, b1 - 1.0, 2.6).into_iter().map(|x| bx(x - cfg.pick(0.2, 0.3), x + cfg.pick(0.2, 0.3), y0 + 0.6, y1 - 0.6, z + bh - 0.4, 40.0)).collect();
    let belt = union(&[
        bx(b0, b1 - 1.3, y0 + 0.6, y1 - 0.6, zb - 1.3, zb + 1.3),
        cyl_y(b1 - 1.3, zb, 1.3, y0 + 0.6, y1 - 0.6, cfg.seg(32)),
        bx(b0, b1 - 1.6, y0, y1, z - 0.4, z + 2.4),
        cyl_y(b1 - 1.3, zb, 0.8, y0 - 0.6, y1 + 0.6, 24),
    ]);
    let mut out = vec![diff(&belt, &slats), plate(cfg, b0 + 1.0, b1 - 2.6, z + 0.2, z + 2.4).translate(0.0, y0, 0.0)];
    out.extend(STAGES.iter().enumerate().map(|(k, x)| soldier(cfg, k).translate(*x, by, z + bh)));
    // spare heads on a shelf over the first two
    out.push(crate::kits::capital::shelf(-31.0, -11.0, inn[3], z + 26.6, 3.4, 1.0));
    for k in 0..4 {
        let x = -28.4 + 4.9 * k as f64;
        out.push(lathe(cfg, &[[0.0, -0.2], [1.5, -0.2], [2.0, 0.9], [2.0, 3.2], [1.3, 4.4], [0.0, 4.4]], x, inn[3] - 2.1, z + 27.6, 28));
        out.extend([-0.75, 0.75].map(|e| ball(cfg, x + e, inn[3] - 3.9, z + 30.0, 0.55, [1.0, 0.8, 1.0], 12)));
    }

    // overhead rail on the left wall and a post, a trunk on its trolley, the free claw
    let [rh, ry, end] = RAIL;
    let zr = z + rh;
    out.push(bx(inn[0] - 0.8, end + 1.4, ry - 0.5, ry + 0.5, zr, zr + 3.0));
    out.push(bx(inn[0] - 0.8, end + 1.4, ry - 1.2, ry + 1.2, zr + 2.2, zr + 3.2));
    out.push(hull(&[bx(inn[0] - 0.8, end + 1.4, ry - 1.2, ry + 1.2, zr, zr + 0.6), bx(inn[0] - 0.8, end + 1.4, ry - 0.5, ry + 0.5, zr + 1.2, zr + 1.3)]));
    out.push(bx(end - 0.9, end + 0.9, ry - 0.9, ry + 0.9, z - 0.4, zr + 0.5));
    out.push(hull(&[bx(end - 2.4, end + 2.4, ry - 2.4, ry + 2.4, z - 0.4, z + 0.7), bx(end - 0.9, end + 0.9, ry - 0.9, ry + 0.9, z + 2.2, z + 2.3)]));
    out.push(strut([end, zr - 6.0], [end - 6.4, zr + 0.4], 0.7, ry - 0.6, ry + 0.6));
    out.push(strut([inn[0], zr - 6.0], [inn[0] + 6.4, zr + 0.4], 0.7, ry - 0.6, ry + 0.6));
    let trolley = |x: f64| {
        let wheels = [-1.6, 1.6].map(|d| cyl_y(x + d, zr + 1.2, 1.2, ry - 1.7, ry + 1.7, 24));
        union(&[bx(x - 3.0, x + 3.0, ry - 1.5, ry + 1.5, zr - 1.4, zr + 0.8), wheels[0].clone(), wheels[1].clone()])
    };
    let (xt, xc) = (-14.0, -1.6);
    out.extend([trolley(xt), trolley(xc)]);
    let zt = z + 4.4;
    out.push(trunk(cfg, false, true, false).translate(xt, ry, zt));
    out.push(rod(v(xt, ry, zt + 19.0), v(xt, ry, zr - 1.0), cfg.pick(0.8, 0.95), 16));
    out.extend([1.0, 3.2].map(|d| ball(cfg, xt, ry, zt + 19.6 + d, 1.25, [1.0; 3], 20)));
    out.push(claw(cfg).translate(xc, ry, zr - 4.0));

    // winding station: plinth, soldier with his back to the machine, the giant key between them
    let [wx, wy] = WOUND;
    let zp = z + 1.2;
    let zk = zp + 14.8;
    out.push(cyl(wx, wy, z - 0.4, 4.8, 1.6, cfg.seg(40)));
    out.push(union(&[legs(cfg), trunk(cfg, false, true, true)]).rotate(0.0, 0.0, -90.0).translate(wx, wy, zp));
    out.push(great_key(cfg, 7.6, 3.4, cfg.pick(0.8, 0.9), false).translate(wx + 3.0, wy, zk));
    let m = [MACHINE, inn[1] + 0.6, wy - 5.6, wy + 5.6];
    let chuck = Gear { c: [0.0, zk], n: 12, a: 0.0 }.solid(cfg, 1.4);
    out.extend([
        bx(m[0], m[1], m[2], m[3], z - 0.4, z + 25.4),
        inner(&chuck, "right", m),
        cyl_x(wy, zk, 1.6, m[0] - 3.0, m[0] + 1.0, cfg.seg(24)),
        inner(&plate(cfg, -5.4, 5.4, z + 1.0, z + 7.6), "right", m),
        outer(&gauge(cfg, 0.6, 0.0, z + 20.0, 1.8, 70.0), "front", m),
        outer(&valve(cfg, v(0.6, 0.0, z + 12.0), 1.8, 1.0), "front", m),
        // brake lever
        chain(&[v(m[0] + 1.6, m[2] + 0.4, z + 5.0), v(m[0] + 0.4, m[2] - 3.0, z + 9.0)], &[0.9], 16),
        ball(cfg, m[0] + 0.4, m[2] - 3.2, z + 9.4, 1.3, [1.0; 3], 20),
    ]);
    // bench of the fitters under the front windows, a tool board, the leaf of the gate against the left wall
    out.push(table(cfg, 12.0, inn[2] + 2.6, z, 15.0, 5.0, 8.0).translate(0.0, 0.0, 0.0));
    out.push(Gear { c: [0.0, 0.0], n: 8, a: 0.0 }.solid(cfg, 1.0).scale(0.55, 0.9, 0.55).rotate(-90.0, 0.0, 0.0).translate(7.4, inn[2] + 2.6, z + 8.2));
    out.push(chain(&[v(11.0, inn[2] + 2.0, z + 8.8), v(14.0, inn[2] + 3.0, z + 8.8), v(16.8, inn[2] + 2.0, z + 8.8)], &[0.95], 16));
    out.push(ball(cfg, 17.4, inn[2] + 1.8, z + 9.0, 1.2, [1.0; 3], 16));
    out.push(inner(&leaf(cfg, 12.0, 29.4, Head::Flat).translate(-9.4, 0.0, z - 0.2), "left", inn));
    out.push(inner(&tool_board(cfg, 11.0, z + 24.0).translate(-11.4, 0.0, 0.0), "right", inn));
    out.push(rivet(cfg, 12.0, inn[2] + 0.1, z + 7.5, 0.4));
    out
}

fn roof(cfg: &Cfg) -> Manifold {
    let m = Mansard::new(R, W, 12.4, 11.0);
    let (ze, zt) = (m.eaves(), m.top());
    let cy = (R[2] + R[3]) / 2.0;
    let lights = [-14.0, 14.0].map(|x| skylight(cfg, x, cy, zt, [10.0, 8.0], 7.0));
    let mut more: Vec<Manifold> = lights.iter().map(|l| l[0].clone()).collect();
    more.extend([-20.0, 0.0, 20.0].map(|u| outer(&dormer(cfg, u, ze, 12.0), "front", R)));
    more.extend([-12.0, 12.0].map(|u| outer(&dormer(cfg, u, ze, 12.0), "back", R)));
    more.push(chimney(cfg, [-2.6, cy + 1.0], 2.9, zt - 4.0, zt + 17.0, 8.0));
    more.push(chimney(cfg, [4.4, cy + 1.0], 2.3, zt - 4.0, zt + 11.0, 0.0));
    let cut: Vec<Manifold> = lights.iter().map(|l| l[1].clone()).collect();
    union(&[vec![diff(&m.solid(cfg, &more), &cut)], lights.iter().map(|l| l[2].clone()).collect()].concat())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::cog_house::SEAT;

    /// Half the width of each stage over its arms.
    const HALF: [f64; 4] = [3.4, 4.2, 6.7, 6.7];

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// The stages stand side by side on the belt, below the roof, and clear of the trunk on the rail.
    #[test]
    fn stages_have_room() {
        for k in 0..3 {
            assert!(STAGES[k + 1] - HALF[k + 1] - STAGES[k] - HALF[k] > 0.5, "stages {k} and {} touch", k + 1);
        }
        assert!(STAGES[0] - HALF[0] > BELT[0] && STAGES[3] + HALF[3] < BELT[1] + 1.0);
        assert!(F + BELT[4] + 27.5 < W - SEAT - 0.4);
        assert!(BELT[2] - 4.4 > RAIL[1] + 3.6 + 1.0, "the trunk brushes against the soldiers");
        assert!(F + RAIL[0] + 3.2 < W - SEAT - 0.4);
    }

    /// The key reaches from the back of the soldier into the chuck of the machine.
    #[test]
    fn key_reaches_the_machine() {
        assert!(WOUND[0] + 3.0 + 7.6 + 3.4 > MACHINE - 3.0 && WOUND[0] + 3.0 + 7.6 < MACHINE);
        assert!(WOUND[0] - 4.4 > RAIL[2] + 2.4, "he stands in the post of the rail");
        assert!(WOUND[1] + HALF[3] < BELT[2] - BELT[3], "his arm is in the belt");
    }
}
