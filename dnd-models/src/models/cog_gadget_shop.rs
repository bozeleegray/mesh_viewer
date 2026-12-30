//! Gadget Shop (#1617), 2x2. Pieces: shop, roof.
use crate::geom::v;
use crate::kits::capital::shelf;
use crate::kits::cog::{chick, dial, gauge, hen, plate, rivet, street, upright, Gear, GROUND};
use crate::kits::cog_house::{chimney, lamp, riser, vent, Head, Mansard, Storey, GEAR};
use crate::kits::cog_works::{great_key, safe, soldier};
use crate::kits::folk::Local;
use crate::kits::infernal::inner;
use crate::kits::underdark::{ball, filled, lathe, stool};
use crate::kits::village::{bx, chain, cyl, cyl_y, hull, rod, torus, union};
use crate::kits::village_props::ladder;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Outer faces of the walls (x0, x1, y0, y1), floor and wall head.
const R: [f64; 4] = [-21.6, 21.6, -13.6, 21.6];
const F: f64 = 3.4;
const W: f64 = 47.4;
/// The two display windows [distance from the middle, sill, width, height].
const SHOW: [f64; 4] = [13.2, 11.0, 9.0, 16.0];
/// Key over the door: its tip in x, its axis in z, its length to the bow, the radius of a ring of the bow.
const KEY: [f64; 4] = [-9.8, 41.4, 15.4, 2.7];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1617);
    filled(vec![("shop", shop(cfg, &mut rng)), ("roof", roof(cfg))])
}

fn shop(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut s = Storey::new(R, [GROUND - 0.5, F, W]);
    let inn = s.inn();
    let door = [0.0, F, 11.4, 30.2];
    let [front, back, left, right] = &mut s.faces;
    front.door(cfg, door, Head::Cut);
    for q in [-1.0, 1.0] {
        front.window(cfg, [q * SHOW[0], SHOW[1], SHOW[2], SHOW[3]], Head::Flat, false);
        front.add([Gear { c: [q * 14.6, 36.0], n: 8, a: 10.0 * q }.solid(cfg, GEAR), plate(cfg, q * 13.2 - 4.4, q * 13.2 + 4.4, 29.2, 30.8)]);
    }
    let [x, z, l, r] = KEY;
    front.add([great_key(cfg, l, r, 1.3, true).translate(x, -0.8, z)]);
    // rear: a clock without a case, its train beside it
    back.add([dial(cfg, 0.0, 33.0, 7.0, [150.0, 60.0])]);
    let one = Gear { c: [0.0, 18.0], n: 14, a: 0.0 };
    back.add([one.solid(cfg, GEAR), one.next(170.0, 8, 0.4).solid(cfg, GEAR), one.next(12.0, 10, 0.4).solid(cfg, GEAR)]);
    back.porthole(cfg, -13.4, 33.0, 3.4).porthole(cfg, 13.4, 33.0, 3.4);
    left.window(cfg, [0.0, 15.0, 8.0, 14.0], Head::Round, true).add([riser(cfg, -10.4, 8.0, 42.0), riser(cfg, 10.4, 8.0, 42.0), plate(cfg, -6.0, 6.0, 34.0, 41.0), gauge(cfg, 0.0, -0.4, 37.5, 2.4, 60.0)]);
    right.porthole(cfg, -6.0, 32.0, 4.4);
    let wheel = Gear { c: [4.6, 20.0], n: 16, a: 0.0 };
    right.add([wheel.solid(cfg, GEAR), wheel.next(150.0, 8, 0.4).solid(cfg, GEAR), plate(cfg, 3.0, 13.0, 32.0, 41.0), rivet(cfg, 8.0, -0.6, 36.5, 1.2)]);

    let fit = &union(&stock(cfg, inn)) ^ &s.space();
    let keep = [[R[0] - 0.8, R[1] + 0.8, R[2] - 0.8, R[3] + 0.8]];
    let mut out = vec![s.solid(cfg), fit, street(cfg, 2.0, 2.0, &[], &keep, rng)];
    out.push(bx(-7.6, 7.6, R[2] - 4.0, R[2] + 0.5, GROUND - 0.5, F - 0.4));
    // a wind-up duck run: a hen and her chicks cross the street
    out.push(hen(cfg, &Local(v(13.0, -20.6, GROUND), crate::geom::rot(0.0, 0.0, 90.0), 1.0)));
    out.extend([[6.4, -20.8], [1.0, -20.4]].map(|[x, y]| chick(cfg, true).scale(0.8, 0.8, 0.8).rotate(0.0, 0.0, 90.0).translate(x, y, GROUND)));
    out.push(lamp(cfg, -20.8, -21.0, 27.0));
    out.push(vent(cfg, -10.6, -21.6, 0.0));
    &union(&out) ^ &bx(-25.2, 25.2, -25.2, 25.2, 0.0, 99.0)
}

/// Padlock on the origin, facing -Y.
fn padlock(cfg: &Cfg) -> Manifold {
    let bow = &torus(1.3, cfg.pick(0.42, 0.55), 12, cfg.seg(28)).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, 3.4) ^ &bx(-4.0, 4.0, -4.0, 4.0, 2.4, 9.0);
    let hole = &cyl_y(0.0, 1.9, 0.5, -4.0, -0.4, 16) + &bx(-0.3, 0.3, -4.0, -0.4, 0.7, 1.9);
    union(&[&hull(&[bx(-1.8, 1.8, -0.9, 0.9, -0.3, 2.6), bx(-1.3, 1.3, -0.9, 0.9, 3.1, 3.2)]) - &hole, bow])
}

/// Table clock on the origin, facing -Y: a case with feet and a dial of gears.
fn mantel_clock(cfg: &Cfg) -> Manifold {
    union(&[
        hull(&[bx(-2.4, 2.4, -1.2, 1.2, 0.4, 4.4), bx(-0.6, 0.6, -1.2, 1.2, 6.6, 6.7)]),
        bx(-2.8, 2.8, -1.5, 1.5, -0.3, 0.8),
        Gear { c: [0.0, 0.0], n: 8, a: 22.5 }.solid(cfg, 1.0).scale(0.42, 0.6, 0.42).translate(0.0, -1.2, 3.3),
        ball(cfg, 0.0, 0.0, 6.9, 0.7, [1.0; 3], 16),
    ])
}

/// Jack-in-the-box on the origin, sprung open.
fn jack(cfg: &Cfg) -> Manifold {
    let lid = hull(&[bx(-1.7, 1.7, 1.3, 1.9, 3.0, 3.1), bx(-1.7, 1.7, 3.0, 3.7, 5.6, 5.7)]);
    let spring = crate::kits::cog_works::coil(cfg, 0.75, cfg.pick(0.42, 0.55), 3.4, 1.3, 1.6);
    union(&[bx(-1.7, 1.7, -1.7, 1.7, -0.3, 3.4), lid, spring, cyl(0.0, 0.0, 3.0, 0.75, 3.6, 20), ball(cfg, 0.0, 0.0, 7.2, 1.2, [1.0; 3], 20), lathe(cfg, &[[0.0, 0.0], [1.0, 0.0], [cfg.pick(0.35, 0.5), 2.0], [0.0, 2.0]], 0.0, 0.0, 8.0, 20)])
}

/// Shelf l long with wares, face-local to the inner side of a wall; `first` picks what stands on it.
fn wares(cfg: &Cfg, x: f64, l: f64, z: f64, first: usize) -> Manifold {
    let n = (l / 5.0).floor() as usize;
    let mut out = vec![shelf(x - l / 2.0, x + l / 2.0, 0.0, z, 4.4, 1.0)];
    for k in 0..n {
        let u = x - l / 2.0 + l * (k as f64 + 0.5) / n as f64;
        let ware = match (first + k) % 5 {
            0 => padlock(cfg),
            1 => jack(cfg).scale(0.8, 0.8, 0.8),
            2 => mantel_clock(cfg).scale(0.85, 0.85, 0.85),
            3 => soldier(cfg, 3).scale(0.24, 0.3, 0.24),
            _ => union(&[bx(-1.6, 1.6, -1.2, 1.2, -0.3, 2.0), bx(-1.2, 1.2, -1.0, 1.0, 1.9, 3.8), ball(cfg, 0.0, 0.0, 4.2, 0.9, [1.0; 3], 16)]),
        };
        out.push(ware.translate(u, -2.2, z + 1.0));
    }
    union(&out)
}

fn stock(cfg: &Cfg, inn: [f64; 4]) -> Vec<Manifold> {
    let z = F;
    let y0 = inn[2];
    let mut out = Vec::new();
    // display stages behind the windows: on the left toys, on the right locks and clocks
    let zs = SHOW[1] - 0.4;
    for q in [-1.0, 1.0] {
        let x = q * SHOW[0];
        out.push(bx((x - 5.4).max(inn[0] - 0.4), (x + 5.4).min(inn[1] + 0.4), y0 - 0.4, y0 + 5.4, z - 0.4, zs));
        out.push(plate(cfg, -4.6, 4.6, z + 0.8, zs - 0.8).rotate(0.0, 0.0, 180.0).translate(x, y0 + 5.4, 0.0));
    }
    let l = -SHOW[0];
    out.push(chick(cfg, true).translate(l - 2.6, y0 + 2.6, zs));
    out.push(soldier(cfg, 3).scale(0.42, 0.42, 0.42).translate(l + 2.6, y0 + 2.4, zs));
    out.push(jack(cfg).translate(l + 0.2, y0 + 3.6, zs));
    let r = SHOW[0];
    out.push(mantel_clock(cfg).scale(1.25, 1.1, 1.25).translate(r - 2.0, y0 + 3.0, zs));
    out.push(padlock(cfg).scale(1.4, 1.2, 1.4).translate(r + 3.0, y0 + 2.4, zs));
    // counter with the till, a lens on its arm and a gutted clock
    let c = [-7.0, 13.6, 3.4, 7.0];
    out.push(bx(c[0] + 0.6, c[1] - 0.6, c[2] + 0.6, c[3], z - 0.4, z + 8.2));
    out.push(bx(c[0], c[1], c[2], c[3] + 0.4, z + 7.8, z + 9.0));
    out.push(plate(cfg, c[0] + 1.4, c[1] - 1.4, z + 1.0, z + 6.4).translate(0.0, c[2] + 0.6, 0.0));
    out.push(union(&[bx(-2.2, 2.2, -1.6, 1.6, -0.3, 2.4), hull(&[bx(-2.0, 2.0, -1.4, 1.6, 2.3, 2.4), bx(-2.0, 2.0, 0.6, 1.6, 4.6, 4.7)]), cyl(0.0, 1.0, 4.4, 0.7, 1.6, 16), chain(&[v(2.0, 0.0, 1.4), v(3.2, 0.0, 1.4), v(3.2, 0.0, 2.8)], &[0.55], 12)]).translate(-3.4, 5.2, z + 9.0));
    out.push(Gear { c: [0.0, 0.0], n: 10, a: 0.0 }.solid(cfg, 1.0).scale(0.5, 0.9, 0.5).rotate(-90.0, 0.0, 0.0).translate(5.0, 5.0, z + 9.2));
    out.push(chain(&[v(10.4, 5.6, z + 8.8), v(10.4, 5.6, z + 13.0), v(7.0, 5.2, z + 14.4)], &[0.75], 12));
    out.push(ball(cfg, 6.6, 5.2, z + 14.4, 1.5, [1.0, 1.0, 0.5], 24));
    out.push(stool(cfg, 3.0, 11.4, z, 5.4, 1.8));
    // the safe in the corner behind the counter
    out.push(safe(cfg, 8.6, 6.4, 13.0).translate(-14.6, 15.6, z));
    // shelves with wares, a ladder to reach them
    for (k, up) in [7.0, 17.0, 27.0].into_iter().enumerate() {
        out.push(inner(&wares(cfg, 5.4, 25.0, z + up, 2 * k), "back", inn));
        if k > 0 {
            out.push(inner(&wares(cfg, -3.0, 22.0, z + up, 3 * k), "right", inn));
        }
    }
    out.push(inner(&wares(cfg, 9.0, 10.0, z + 27.0, 1), "left", inn));
    out.push(ladder(cfg, [-6.4, 13.0, z - 0.3], [-6.4, 18.6, z + 30.0], 4.4, 9, 0.8, 0.75, 1.4));
    out
}

/// The roof with a wind-up bird on a toothed turntable, her wings spread, her key in the back.
fn roof(cfg: &Cfg) -> Manifold {
    let m = Mansard::new(R, W, 10.0, 9.4);
    let zt = m.top();
    let (x, y) = (0.0, 4.0);
    let table = Gear { c: [0.0, 0.0], n: 18, a: 0.0 }.solid(cfg, 1.4).rotate(-90.0, 0.0, 0.0);
    let mut bird = vec![chick(cfg, true).scale(2.4, 2.4, 2.4)];
    for s in [-1.0, 1.0] {
        // wing of three riveted leaves, raised at 45 degrees and more
        let t = cfg.pick(0.5, 0.6);
        let leaf = |a: f64, l: f64| {
            let tip = [s * (3.6 + l * a.to_radians().cos()), 7.6 + l * a.to_radians().sin()];
            hull(&[cyl_y(s * 4.0, 7.4, 1.5, -t, t, 20), cyl_y(tip[0], tip[1], 1.1, -t, t, 20)])
        };
        bird.extend([leaf(48.0, 9.4), leaf(66.0, 8.4), leaf(84.0, 7.0)]);
        bird.push(rivet(cfg, s * 4.0, -t, 7.6, 1.0));
        bird.push(rivet(cfg, s * 7.4, -t, 11.6, 0.7));
    }
    // comb and tail
    bird.push(upright(&[[-1.6, 14.0], [1.6, 14.0], [2.2, 17.2], [0.9, 16.2], [0.0, 18.0], [-0.9, 16.2], [-2.2, 17.2]], -2.2, -2.2 + cfg.pick(1.1, 1.3)));
    bird.push(hull(&[cyl_y(0.0, 6.0, 1.6, 3.2, 4.6, 20), rod(v(-2.4, 7.4, 10.4), v(2.4, 7.4, 10.4), 0.7, 12)]));
    let mut more = vec![table.translate(x, y, zt), cyl(x, y, zt - 1.0, 7.8, 2.4, cfg.seg(64)), union(&bird).translate(x, y - 0.6, zt + 1.9)];
    more.push(chimney(cfg, [9.6, 9.8], 2.4, zt - 4.0, zt + 12.0, 0.0));
    // crank that turns the table
    more.push(union(&[cyl(-10.4, 0.6, zt - 1.0, 1.2, 4.4, 20), chain(&[v(-10.4, 0.6, zt + 3.0), v(-10.4, -2.2, zt + 3.0), v(-10.4, -2.2, zt + 5.0)], &[0.8], 16)]));
    more.push(lathe(cfg, &[[0.0, -1.0], [1.9, -1.0], [1.9, 0.6], [0.0, 0.6]], -10.4, 0.6, zt, 24));
    m.solid(cfg, &more)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// The key hangs between the head of the door and the wall head, and clear of the gears beside it.
    #[test]
    fn key_fits_over_the_door() {
        let [x, z, l, r] = KEY;
        assert!(z - 1.95 * r > F + 30.2 + 1.6 && z + 1.95 * r < W);
        assert!(x - (-14.6 + 4.8) > -0.1 && x + l + r < 14.6 - 4.8);
        assert!(SHOW[0] - SHOW[2] / 2.0 - 1.3 > 5.7 + 1.6, "a window touches the door");
    }

    /// The wares are one body each.
    #[test]
    fn small_parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            for (name, m) in [("padlock", padlock(cfg)), ("clock", mantel_clock(cfg)), ("jack", jack(cfg)), ("shelf", wares(cfg, 0.0, 26.0, 0.0, 0))] {
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                assert_eq!(bodies, 1, "{name}, fdm {fdm}");
            }
        }
    }
}
