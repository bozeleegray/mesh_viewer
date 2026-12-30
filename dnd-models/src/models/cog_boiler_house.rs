//! Boiler House (#1613), 2x2. Pieces: house, roof, stack.
use crate::geom::v;
use crate::kits::cog::{gauge, pipe, plate, rivet, street, valve, Gear, GROUND, SINK};
use crate::kits::cog_house::{drum, hoop, round_plug, round_seat, vent, riser, Head, Mansard, Storey, GEAR};
use crate::kits::cog_works::{heap, shovel};
use crate::kits::eth::curl;
use crate::kits::infernal::{inner, tool_board};
use crate::kits::underdark::{ball, filled, lathe};
use crate::kits::village::{bx, chain, cyl, cyl_y, diff, hull, rod, torus, union};
use crate::kits::village_props::ladder;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Outer faces of the walls (x0, x1, y0, y1), floor and wall head.
const R: [f64; 4] = [-21.6, 21.6, -13.6, 21.6];
const F: f64 = 3.4;
const W: f64 = 40.0;
/// The boiler lies along X: y and z of its axis, radius, the firing end and the far end.
const Y: f64 = 7.6;
const Z: f64 = F + 12.8;
const RB: f64 = 10.0;
const ENDS: [f64; 2] = [-6.4, 17.6];
/// The pipes that rise from the floor to the header and on into the boiler, and their y.
const PIPES: [f64; 4] = [-2.6, 3.4, 9.4, 15.4];
const PY: f64 = -6.4;
/// Axis of the chimney stack, its bore in the roof, the height of its collar above the roof.
const STACK: [f64; 2] = [0.0, 4.0];
const Q: f64 = 5.2;
const COLLAR: f64 = 3.4;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1613);
    let cover = Mansard::new(R, W, 11.0, 10.0);
    filled(vec![("house", house(cfg, &mut rng)), ("roof", roof(cfg, &cover)), ("stack", stack(cfg, cover.top() + COLLAR))])
}

fn house(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut s = Storey::new(R, [GROUND - 0.5, F, W]);
    let inn = s.inn();
    let [front, back, left, right] = &mut s.faces;
    front.door(cfg, [-10.8, F, 12.4, 30.4], Head::Cut).window(cfg, [10.0, 12.0, 10.0, 16.0], Head::Round, false);
    front.add([riser(cfg, 0.4, 8.0, 35.0), valve(cfg, v(0.4, -1.7, 17.0), 1.6, 1.2), plate(cfg, 4.0, 16.0, 31.0, 36.6)]);
    front.add([7.0, 13.0].map(|x| gauge(cfg, x, -0.4, 33.8, 2.0, 140.0 - 7.0 * x)));
    // rear: the main that feeds the town, with its great valve, and the wheel of the feed pump
    let main = [v(-18.0, 0.3, 11.0), v(-16.0, -1.9, 11.0), v(16.0, -1.9, 11.0), v(18.0, 0.3, 11.0)];
    back.add([pipe(cfg, &main, 1.3, &[(1, 0.1), (1, 0.35), (1, 0.65), (1, 0.9)]), valve(cfg, v(0.0, -2.0, 11.0), 2.8, 0.9)]);
    back.porthole(cfg, -11.0, 24.0, 4.4);
    let wheel = Gear { c: [7.4, 25.0], n: 16, a: 0.0 };
    back.add([wheel.solid(cfg, GEAR), wheel.next(205.0, 8, 0.4).solid(cfg, GEAR)]);
    // left: coal hatch with its chute, a window over it
    left.window(cfg, [0.0, 19.0, 9.0, 11.0], Head::Flat, false);
    left.add([hull(&[bx(-10.6, -4.6, -3.2, SINK, 5.0, 6.0), bx(-10.6, -4.6, -0.3, SINK, 12.6, 12.7)]), plate(cfg, -11.4, -3.8, 12.2, 15.0), rivet(cfg, -7.6, -1.9, 9.0, 0.9)]);
    left.add([Gear { c: [9.8, 12.0], n: 8, a: 0.0 }.solid(cfg, GEAR)]);
    right.porthole(cfg, -7.0, 23.0, 4.4);
    right.add([riser(cfg, 3.4, 8.0, 35.0), riser(cfg, 7.4, 8.0, 35.0), riser(cfg, 11.4, 8.0, 35.0), plate(cfg, -12.6, -1.4, 8.0, 15.0)]);
    right.add([-9.6, -4.4].map(|x| gauge(cfg, x, -0.4, 11.5, 2.1, 80.0 + 6.0 * x)));

    let fit = &union(&plant(cfg, inn, rng)) ^ &s.space();
    let keep = [[R[0] - 0.8, R[1] + 0.8, R[2] - 0.8, R[3] + 0.8]];
    let mut out = vec![s.solid(cfg), fit, street(cfg, 2.0, 2.0, &[], &keep, rng)];
    out.push(bx(-18.8, -2.8, R[2] - 3.8, R[2] + 0.5, GROUND - 0.5, F - 0.4));
    // a load of coal has just been tipped in the street
    out.push(heap(cfg, [15.6, -19.6], [6.2, 3.8], GROUND, 5.4, 1.9, rng));
    out.push(shovel(cfg, v(8.6, -20.6, GROUND + 0.4), v(5.4, -15.2, GROUND + 14.0)));
    out.push(vent(cfg, -8.0, -21.4, 8.0));
    out.push(vent(cfg, 1.0, -21.4, 0.0));
    &union(&out) ^ &bx(-25.2, 25.2, -25.2, 25.2, 0.0, 99.0)
}

fn plant(cfg: &Cfg, inn: [f64; 4], rng: &mut Rng) -> Vec<Manifold> {
    let z = F;
    let [x0, x1] = ENDS;
    // shell with a riveted end plate, bands and a domed far end; it lies in two saddles of brick
    let prof = [[0.0, x0], [RB + 0.8, x0], [RB + 0.8, x0 + 1.8], [RB, x0 + 2.6], [RB, x1 - 5.0], [0.82 * RB, x1 - 2.2], [0.5 * RB, x1 - 0.5], [0.0, x1]];
    let mut out = vec![lathe(cfg, &prof, 0.0, 0.0, 0.0, 96).rotate(0.0, 90.0, 0.0).translate(0.0, Y, Z)];
    let n = (2.0 * PI * RB / cfg.pick(3.0, 4.0)).round() as usize;
    let rr = cfg.pick(0.45, 0.55);
    for (x, p) in [(x0 + 0.9, 0.8), (3.0, 0.5), (9.0, 0.5)] {
        if p < 0.8 {
            let band = [[0.0, x - 1.6], [RB - 0.1, x - 1.6], [RB + p, x - 1.0], [RB + p, x + 1.0], [RB - 0.1, x + 1.6], [0.0, x + 1.6]];
            out.push(lathe(cfg, &band, 0.0, 0.0, 0.0, 96).rotate(0.0, 90.0, 0.0).translate(0.0, Y, Z));
        }
        out.extend((0..n).map(|k| (2.0 * PI * k as f64 / n as f64).sin_cos()).map(|(s, c)| ball(cfg, x, Y + (RB + p) * c, Z + (RB + p) * s, rr, [1.0; 3], 12)));
    }
    out.extend([1.6, 12.0].map(|x| bx(x - 1.5, x + 1.5, Y - 8.0, Y + 8.0, z - 0.4, z + 7.0)));
    // steam dome on top
    out.push(lathe(cfg, &[[0.0, -2.0], [3.4, -2.0], [3.4, 1.4], [2.6, 2.8], [1.2, 3.6], [0.0, 3.8]], 6.0, Y, Z + RB, 40));
    // firing end: two doors with hinges, their slots glow; a gauge and two water glasses
    let face = |m: Manifold| inner(&m, "right", [0.0, x0, Y - RB, Y + RB]);
    let seg = cfg.seg(40);
    let mut end = Vec::new();
    for s in [-1.0, 1.0] {
        let u = 4.3 * s;
        let slots: Vec<Manifold> = [-1.2, 0.0, 1.2].map(|d| bx(u + d - 0.35, u + d + 0.35, -4.0, -0.6, z + 6.6, z + 10.0)).to_vec();
        end.push(diff(&cyl_y(u, z + 8.4, 3.1, -1.4, SINK, seg), &slots));
        end.push(bx((u + 1.0 * s).min(u + 3.9 * s), (u + 1.0 * s).max(u + 3.9 * s), -1.9, 0.0, z + 7.8, z + 9.0));
        end.push(rivet(cfg, u - 2.3 * s, -1.6, z + 8.4, 0.8));
        end.push(pipe(cfg, &[v(5.4 * s, 0.2, z + 13.0), v(5.4 * s, -1.3, z + 13.8), v(5.4 * s, -1.3, z + 18.4), v(5.4 * s, 0.2, z + 19.2)], cfg.pick(0.7, 0.85), &[(1, 0.1), (1, 0.9)]));
    }
    end.push(gauge(cfg, 0.0, -0.1, z + 17.0, 2.6, 75.0));
    end.push(plate(cfg, -2.6, 2.6, z + 12.0, z + 13.8));
    out.push(face(union(&end)));
    // coal bunker in the rear corner, the shovel beside it
    let [bx1, by0] = [-11.6, 9.4];
    out.push(bx(inn[0] - 0.4, bx1, by0 - 0.7, by0 + 0.7, z - 0.4, z + 6.4));
    out.push(bx(bx1 - 1.4, bx1, by0, inn[3] + 0.4, z - 0.4, z + 6.4));
    out.push(bx(bx1 - 1.6, bx1 + 0.2, by0 - 0.9, by0 + 0.9, z - 0.4, z + 7.6));
    out.push(heap(cfg, [-15.8, 14.8], [4.0, 4.6], z, 8.4, 1.9, rng));
    out.push(heap(cfg, [-15.6, 6.4], [2.4, 1.9], z, 1.8, 1.4, rng));
    out.push(shovel(cfg, v(-16.4, 5.0, z + 1.0), v(-18.8, 3.0, z + 15.0)));
    out.push(inner(&tool_board(cfg, 9.0, z + 23.0).translate(-6.0, 0.0, 0.0), "left", inn));
    // manifold: four risers with valves and gauges, tied by a header, bent over into the boiler
    for (k, x) in PIPES.into_iter().enumerate() {
        let line = [v(x, PY, z - 0.2), v(x, PY, z + 22.6), v(x, PY + 3.0, z + 25.4), v(x, Y - 6.0, z + 25.4), v(x, Y - 3.0, z + 21.0)];
        out.push(pipe(cfg, &line, 1.15, &[(0, 0.08), (0, 0.42), (0, 0.8), (3, 0.3)]));
        out.push(valve(cfg, v(x, PY - 0.8, z + 6.8), 1.9, 1.7));
        out.push(gauge(cfg, x, PY - 0.9, z + 14.6, 2.0, 30.0 + 38.0 * k as f64));
    }
    let zh = z + 18.6;
    out.push(pipe(cfg, &[v(PIPES[0], PY, zh), v(PIPES[3], PY, zh)], 1.5, &[(0, 0.17), (0, 0.5), (0, 0.83)]));
    out.push(rod(v(PIPES[3], PY, zh), v(inn[1] + 0.6, PY, zh), 1.5, 24));
    // oil can on the foot of the first saddle
    out.push(lathe(cfg, &[[0.0, -0.4], [1.3, -0.4], [1.3, 1.6], [0.5, 2.8], [0.0, 2.8]], -9.6, -8.6, z, 24));
    out.push(chain(&[v(-9.6, -8.6, z + 2.2), v(-8.0, -8.6, z + 4.6)], &[0.6, 0.5], 12));
    out
}

/// The roof with the collar for the stack; the bore is open to the room.
fn roof(cfg: &Cfg, m: &Mansard) -> Manifold {
    let zt = m.top();
    let [x, y] = STACK;
    let collar = lathe(cfg, &[[0.0, -2.0], [9.4, -2.0], [9.4, 1.4], [8.4, 2.4], [8.4, COLLAR], [0.0, COLLAR]], x, y, zt, 96);
    let mut more = vec![collar];
    more.extend((0..16).map(|k| ball(cfg, 0.0, -9.4, zt + 0.7, 0.5, [1.0; 3], 12).rotate(0.0, 0.0, 22.5 * k as f64).translate(x, y, 0.0)));
    // safety valves beside it
    for s in [-1.0, 1.0] {
        more.push(lathe(cfg, &[[0.0, -1.0], [1.6, -1.0], [1.6, 0.6], [1.0, 1.4], [1.0, 4.4], [1.9, 5.3], [1.9, 6.2], [0.0, 7.4]], 11.4 * s, -2.6, zt, 28));
    }
    let bore = union(&[cyl(x, y, zt - 9.0, Q, 20.0, cfg.seg(128)), round_seat(cfg, Q, zt + COLLAR).translate(x, y, 0.0)]);
    diff(&m.solid(cfg, &more), &[bore])
}

/// Chimney stack: a brick foot on its plug, a tapering iron pipe with hoops, a ladder of rungs, an open crown.
fn stack(cfg: &Cfg, z0: f64) -> Manifold {
    let [x, y] = STACK;
    let bore = 3.0;
    let (r0, r1, h) = (6.6, 4.6, 42.0);
    let z1 = z0 + 9.0;
    let at = |z: f64| r0 - 0.9 - (r0 - 0.9 - r1) * (z - z1) / (h - 9.0);
    let tube = [[bore - 0.5, z1 - 1.0], [r0, z1 - 1.0], [r0, z1], [at(z1 + 0.6), z1 + 0.6], [r1, z0 + h], [r1 + 2.0, z0 + h + 2.0], [r1 + 2.0, z0 + h + 3.6], [r1 + 0.8, z0 + h + 3.6], [bore - 0.5, z0 + h + 3.6]];
    let mut out = vec![round_plug(cfg, Q, z0), drum(cfg, r0, bore - 0.5, z0, z1), lathe(cfg, &tube, 0.0, 0.0, 0.0, 96)];
    out.extend([z1 + 7.0, z1 + 18.0, z1 + 28.0].map(|z| hoop(cfg, at(z + 1.2) , 0.7, z, z + 2.6)));
    // spark arrester: a gear as collar below the crown
    out.push(torus(r1 + 0.4, 1.0, 12, cfg.seg(64)).translate(0.0, 0.0, z0 + h - 1.6));
    let hole = cyl(0.0, 0.0, z0 - 9.0, bore, h + 30.0, cfg.seg(64));
    let m = diff(&union(&out), &[hole]);
    let climb = ladder(cfg, [0.0, -r0 - 0.5, z0 + 0.8], [0.0, -r1 - 0.6, z0 + h - 1.0], 3.6, 14, 0.75, 0.7, 0.0);
    let puff = curl(cfg, v(r1 - 0.2, 0.0, z0 + h + 3.4), 9.0, 180.0, 1.4);
    union(&[m, climb, puff]).translate(x, y, 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::cog_house::SEAT;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// The boiler fills the room and no more: it clears walls, pipes and roof, and leaves room to fire it.
    #[test]
    fn boiler_fits_the_room() {
        assert!(Y + RB + 0.8 + 0.5 < R[3] - 2.4 + 0.1 && ENDS[1] < R[1] - 2.4);
        assert!(Y - RB - 0.8 - (PY + 1.75) > 0.2, "the risers stand in the boiler");
        assert!(PY - 0.8 - 1.7 - 0.7 > R[2] + 2.4, "the valves turn in the wall");
        assert!(Z + RB + 3.8 < W - SEAT - 0.4 && F + 25.4 + 1.8 < W - SEAT - 0.4);
        assert!(ENDS[0] - 1.9 - (-11.6 + 0.2) > 3.0, "no room before the fire doors");
    }

    /// The seat of the stack leaves a rim on its collar.
    #[test]
    fn stack_sits_in_its_collar() {
        assert!(Q + SEAT + 0.8 < 8.4 && 6.6 < Q + SEAT);
    }
}
