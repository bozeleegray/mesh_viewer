//! Alchemist's Laboratory (#1612), 2x2. Pieces: house, roof.
use crate::geom::v;
use crate::kits::capital::table;
use crate::kits::cog::{boiler, gauge, pipe, plate, rivet, street, valve, Gear, GROUND};
use crate::kits::cog_house::{lamp, riser, vent, Head, Mansard, Storey, GEAR};
use crate::kits::cog_works::{coil, crate_box, flask_shelf, shutters, warning};
use crate::kits::eth::curl;
use crate::kits::infernal::{bottle, inner};
use crate::kits::underdark::{ball, filled, frustum, lathe, stool};
use crate::kits::village::{bx, chain, cyl, diff, hull, rod, sphere, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Outer faces of the walls (x0, x1, y0, y1), floor and wall head.
const R: [f64; 4] = [-21.6, 21.6, -13.6, 21.6];
const F: f64 = 3.4;
const W: f64 = 40.0;
/// Still: the pot (x, y, radius) and the condenser (x, y, radius of its core, which the coil is wound on).
const POT: [f64; 3] = [-9.0, 10.0, 4.8];
const COOL: [f64; 3] = [3.0, 11.0, 3.9];
/// Bench below the fume hood (x0, x1, y0, y1).
const HOOD: [f64; 4] = [12.4, 19.8, 0.6, 14.6];
/// Where something went wrong.
const BANG: [f64; 2] = [13.6, -19.6];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1612);
    filled(vec![("house", house(cfg, &mut rng)), ("roof", roof(cfg))])
}

fn house(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut s = Storey::new(R, [GROUND - 0.5, F, W]);
    let inn = s.inn();
    let [front, back, left, right] = &mut s.faces;
    let light = [9.0, 12.0, 8.0, 14.0];
    front.door(cfg, [-9.0, F, 12.4, 30.4], Head::Round).window(cfg, light, Head::Flat, false);
    front.add([shutters(cfg, light), warning(cfg, 9.0, 29.4, 4.0, 1)]);
    // rear: a wall that has been patched with boiler plate
    back.porthole(cfg, -11.0, 23.0, 4.2);
    back.add([plate(cfg, 2.0, 17.0, 9.0, 21.0), plate(cfg, 6.0, 15.0, 20.4, 31.0), warning(cfg, 10.5, 22.0, 3.8, 2), riser(cfg, -2.4, 8.0, 35.0)]);
    back.add([Gear { c: [-11.0, 11.6], n: 8, a: 0.0 }.solid(cfg, GEAR), valve(cfg, v(-2.4, -1.7, 15.0), 1.7, 1.2)]);
    // the window lies toward the front, the shelves behind it
    let side = [2.0, 13.0, 7.6, 13.0];
    left.window(cfg, side, Head::Flat, false).add([shutters(cfg, side), riser(cfg, -11.0, 8.0, 35.0), plate(cfg, -2.0, 6.0, 30.6, 35.0)]);
    right.porthole(cfg, -7.4, 23.0, 4.2);
    let big = Gear { c: [6.4, 25.0], n: 12, a: 0.0 };
    right.add([big.solid(cfg, GEAR), big.next(-100.0, 8, 0.4).solid(cfg, GEAR), plate(cfg, -13.0, -4.0, 7.4, 14.6), gauge(cfg, -8.5, -0.4, 11.0, 2.2, 120.0)]);

    let fit = &union(&laboratory(cfg, inn)) ^ &s.space();
    // scorched ground: a shallow crater and the rays of the blast
    let [cx, cy] = BANG;
    let mut burn = vec![sphere(12.0, cfg.seg(96)).translate(cx, cy, GROUND + 11.3)];
    for k in 0..14 {
        let l = [6.6, 9.4, 7.6][k % 3] + rng.uniform(-0.6, 0.6);
        let ray = hull(&[bx(3.0, 3.2, -0.9, 0.9, -0.4, 2.0), bx(l, l + 0.1, -0.25, 0.25, -0.4, 2.0)]);
        burn.push(ray.rotate(0.0, 0.0, 360.0 * k as f64 / 14.0 + rng.uniform(-6.0, 6.0)).translate(cx, cy, GROUND));
    }
    let keep = [[R[0] - 0.8, R[1] + 0.8, R[2] - 0.8, R[3] + 0.8], [cx - 3.6, cx + 3.6, cy - 3.6, cy + 3.6]];
    let ground = diff(&street(cfg, 2.0, 2.0, &[], &keep, rng), &burn);
    let mut out = vec![ground, s.solid(cfg), fit];
    out.push(bx(-16.8, -1.2, R[2] - 3.8, R[2] + 0.5, GROUND - 0.5, F - 0.4));
    // the neck of the flask that did it still stands in the crater
    out.push(lathe(cfg, &[[0.0, -1.0], [2.6, -1.0], [2.4, 0.4], [1.2, 2.2], [1.2, 4.6], [1.8, 5.2], [1.8, 6.0], [0.0, 6.0]], cx, cy, GROUND, 28));
    out.push(curl(cfg, v(cx, cy, GROUND + 5.6), 6.0, 90.0, 1.0));
    out.push(crate_box(cfg, [-20.6, -20.6, GROUND], [6.4, 5.4, 4.6], 12.0));
    out.push(bottle(cfg, -21.6, -20.8, GROUND + 4.6, 1.3, 4.6, 0.0));
    out.push(bottle(cfg, -18.8, -20.2, GROUND + 4.6, 1.2, 5.2, 1.0));
    out.push(lamp(cfg, 1.6, -21.4, 26.0));
    out.push(vent(cfg, -9.0, -21.6, 0.0));
    &union(&out) ^ &bx(-25.2, 25.2, -25.2, 25.2, 0.0, 99.0)
}

fn laboratory(cfg: &Cfg, inn: [f64; 4]) -> Vec<Manifold> {
    let z = F;
    let [px, py, pr] = POT;
    let [cx, cy, cr] = COOL;
    let seg = cfg.seg(48);
    let mut out = vec![
        // still: the pot with its fire door, the swan neck, the condenser with the coil wound tight round its core
        boiler(cfg, px, py, z, pr, 13.0, 0.0),
        pipe(cfg, &[v(px, py, z + 14.0), v(px, py, z + 22.0), v(px + 4.0, py + 0.4, z + 26.0), v(cx - 3.0, cy, z + 26.0), v(cx, cy, z + 23.0), v(cx, cy, z + 17.0)], 1.3, &[(0, 0.45), (2, 0.5), (4, 0.6)]),
        lathe(cfg, &[[0.0, -0.4], [5.4, -0.4], [5.4, 1.4], [cr, 2.9], [cr, 17.4], [1.6, 19.7], [0.0, 19.7]], cx, cy, z, 48),
        coil(cfg, cr, cfg.pick(0.95, 1.1), z + 4.6, cfg.pick(2.9, 3.3), cfg.pick(4.0, 3.5)).translate(cx, cy, 0.0),
        gauge(cfg, px, py - pr - 0.2, z + 10.6, 1.8, 60.0),
        // what drips out is caught
        chain(&[v(cx, cy - 3.0, z + 7.0), v(cx, cy - 6.4, z + 6.0), v(cx, cy - 6.8, z + 4.0)], &[0.85], 16),
        bottle(cfg, cx, cy - 6.8, z, 2.2, 6.4, 0.0),
        cyl(cx, cy - 6.8, z - 0.4, 2.8, 0.9, seg),
    ];
    // fume hood over a bench with doors: corner posts, a hood that is hollow at 45 degrees, its duct into the wall
    let h = HOOD;
    let (hb, hz) = (z + 8.0, z + 20.0);
    out.push(bx(h[0], h[1], h[2], h[3], z - 0.4, hb));
    out.push(inner(&union(&[plate(cfg, -6.4, -0.4, z + 1.0, z + 7.0), plate(cfg, 0.4, 6.4, z + 1.0, z + 7.0), rivet(cfg, -1.6, -0.6, z + 4.0, 0.9), rivet(cfg, 1.6, -0.6, z + 4.0, 0.9)]), "right", [0.0, h[0], h[2], h[3]]));
    out.extend([h[2], h[3] - 1.2].map(|y| bx(h[0], h[0] + 1.2, y, y + 1.2, hb - 0.2, hz + 0.5)));
    let shell = union(&[bx(h[0], h[1], h[2], h[3], hz - 1.0, hz + 0.01), frustum(&h, hz, &[h[0] + 5.0, h[1], h[2] + 4.8, h[3] - 4.8], hz + 7.0)]);
    let hollow = frustum(&[h[0] + 1.3, h[1] - 1.4, h[2] + 1.3, h[3] - 1.3], hz - 1.1, &[h[0] + 5.6, h[1] - 1.4, h[2] + 5.8, h[3] - 5.8], hz + 5.0);
    out.push(&shell - &hollow);
    let yc = (h[2] + h[3]) / 2.0;
    out.push(pipe(cfg, &[v(17.8, yc, hz + 5.0), v(17.8, yc, hz + 9.0), v(20.0, yc, hz + 11.2)], 1.5, &[(0, 0.8)]));
    for (x, y, r, l, k) in [(15.4, 3.2, 1.5, 6.4, 0.0), (17.0, 6.0, 1.2, 6.0, 1.0), (15.2, 8.4, 1.7, 7.4, 0.0), (17.2, 11.4, 1.3, 5.4, 2.0)] {
        out.push(bottle(cfg, x, y, hb, r, l, k));
    }
    // shelves of flasks on the left wall behind the window and on the rear wall
    for (k, up) in [6.0, 14.6, 23.2].into_iter().enumerate() {
        out.push(inner(&flask_shelf(cfg, 9.4, 10.6, z + up, k), "left", inn));
    }
    out.push(inner(&flask_shelf(cfg, 12.0, 13.0, z + 21.6, 2), "back", inn));
    out.push(inner(&flask_shelf(cfg, 12.0, 13.0, z + 13.0, 4), "back", inn));
    // table: mortar, retort, an open book, a stool
    let (tx, ty) = (7.0, -5.4);
    out.push(table(cfg, tx, ty, z, 12.0, 5.6, 8.0));
    out.push(lathe(cfg, &[[0.0, -0.2], [1.2, -0.2], [0.9, 0.6], [1.7, 2.4], [1.2, 2.4], [0.8, 1.4], [0.0, 1.4]], tx - 4.2, ty, z + 8.0, 28));
    out.push(rod(v(tx - 4.2, ty, z + 9.2), v(tx - 2.6, ty - 0.4, z + 11.8), cfg.pick(0.5, 0.65), 12));
    out.push(ball(cfg, tx + 4.0, ty + 0.4, z + 9.6, 1.9, [1.0; 3], 28));
    out.push(chain(&[v(tx + 4.0, ty + 0.4, z + 11.0), v(tx + 2.0, ty + 0.2, z + 11.6), v(tx + 0.6, ty, z + 8.4)], &[0.9, 0.75, 0.6], 16));
    out.push(hull(&[bx(tx - 1.6, tx + 0.0, ty - 2.2, ty - 0.2, z + 7.9, z + 9.0), bx(tx - 2.4, tx - 2.3, ty - 2.2, ty - 0.2, z + 7.9, z + 8.6)]));
    out.push(stool(cfg, tx, ty + 5.0, z, 5.4, 1.8));
    out
}

/// The roof with its three odd chimneys: a crooked stovepipe, a bulb, a twisted stack.
fn roof(cfg: &Cfg) -> Manifold {
    let m = Mansard::new(R, W, 11.0, 10.0);
    let zt = m.top();
    let q = 2.1;
    let (x, y) = (-7.4, 8.4);
    let bent = [v(x, y, zt - 1.6), v(x, y, zt + 6.0), v(x - 3.6, y, zt + 10.0), v(x - 3.6, y, zt + 14.0), v(x + 1.4, y, zt + 19.4), v(x + 1.4, y, zt + 25.0)];
    let mut more = vec![
        pipe(cfg, &bent, q, &[(0, 0.4), (2, 0.5), (4, 0.4)]),
        lathe(cfg, &[[0.0, -0.4], [q, -0.4], [4.2, 1.7], [4.2, 2.2], [0.8, 4.6], [0.0, 4.6]], x + 1.4, y, zt + 25.0, 32),
        // bulb
        lathe(cfg, &[[0.0, -1.6], [3.4, -1.6], [3.4, 0.8], [2.4, 1.8], [2.4, 3.6], [5.2, 7.2], [5.2, 9.6], [2.2, 14.0], [1.8, 19.0], [3.0, 20.6], [3.0, 22.0], [1.7, 22.0], [1.7, 20.4], [0.0, 20.4]], 8.4, 8.6, zt, 48),
        curl(cfg, v(8.4, 8.6, zt + 20.8), 8.0, 200.0, 1.2),
    ];
    let hoop = |z: f64, r: f64| (0..10).map(move |k| ball(cfg, 8.4, 8.6 - r, zt + z, 0.5, [1.0; 3], 12).translate(-8.4, -8.6, 0.0).rotate(0.0, 0.0, 36.0 * k as f64).translate(8.4, 8.6, 0.0));
    more.extend(hoop(8.4, 5.2));
    // twisted stack
    let (tx, ty, n) = (6.6, -1.6, 9);
    let sq = |k: usize, a: f64| bx(-a, a, -a, a, 0.0, 0.05).rotate(0.0, 0.0, 15.0 * k as f64).translate(tx, ty, zt - 1.6 + 2.2 * k as f64);
    more.extend((0..n).map(|k| hull(&[sq(k, 2.5), sq(k + 1, 2.5)])));
    let top = zt - 1.6 + 2.2 * n as f64;
    more.push(lathe(cfg, &[[0.0, -1.4], [2.2, -1.4], [4.0, 0.4], [4.0, 1.6], [2.4, 1.6], [2.4, 0.4], [0.0, 0.4]], tx, ty, top, 32));
    // blast hatch, held down by a spring
    more.push(bx(-6.6, 1.0, -3.4, 3.2, zt - 0.4, zt + 1.4));
    more.extend([[-5.8, -2.6], [0.2, -2.6], [-5.8, 2.4], [0.2, 2.4]].map(|[x, y]| ball(cfg, x, y, zt + 1.4, 0.7, [1.0; 3], 16)));
    more.push(coil(cfg, 1.5, 0.75, zt + 1.6, 1.4, 2.0).translate(-2.8, -0.1, 0.0));
    more.push(cyl(-2.8, -0.1, zt + 1.0, 1.5, 4.6, 24));
    m.solid(cfg, &more)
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

    /// The still stands clear of the shelves and the hood, and the neck passes below the roof.
    #[test]
    fn still_has_room() {
        let wall = R[0] + 2.4;
        assert!(POT[0] - POT[2] - 0.5 > wall + 3.4, "the pot touches the shelves");
        assert!((COOL[0] - POT[0]).hypot(COOL[1] - POT[1]) > POT[2] + 0.5 + 5.4, "the pot touches the condenser");
        assert!(COOL[0] + 5.4 < HOOD[0] - 1.0);
        assert!(F + 26.0 + 1.9 < W - SEAT - 0.4);
    }

    /// The blast reaches neither the edge of the plate nor the wall with more than its rays.
    #[test]
    fn crater_lies_in_the_street() {
        assert!(BANG[1] + 4.0 < R[2] && BANG[1] - 4.0 > -25.2 && BANG[0] + 10.1 < 25.2);
    }
}
