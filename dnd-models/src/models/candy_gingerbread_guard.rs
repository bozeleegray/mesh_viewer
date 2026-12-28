//! Gingerbread Guard, Medium, 25 mm base: a foot soldier of the candy realm, baked, iced and sent straight to the
//! wall. It strides forward behind a round peppermint shield with a sharpened candy-cane bill in its fist, half a walnut
//! shell for a helmet, and a bite already missing from its side.
use crate::bases::base_dims;
use crate::geom::{rot, v, M3, V3};
use crate::kits::candy;
use crate::kits::common::arange;
use crate::kits::gingerbread::{arc, eye, mitt, strokes, trim, Cookie};
use crate::noise::Noise3;
use crate::sdf::{add, rod, Cone, Displace, Ellipsoid, Ring};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 4811;
    let (_, h, r_top) = base_dims(DIAM);
    let g = h + 0.35;
    let r = rot(0.0, 0.0, 10.0);
    let (hx, hz) = (0.35, 20.6);
    let outline = strokes(((-5.6, 12.6), (-7.4, 14.6)), ((5.0, 13.2), (6.2, 13.0)), (hx, hz));
    // the bite out of its hip: overlapping rounds along the edge, a scalloped row of tooth marks, the biggest first
    let bite = [((4.7, 9.1), 0.8), ((4.9, 7.0), 0.85), ((4.7, 8.0), 0.8), ((5.6, 7.7), 0.6), ((5.0, 6.0), 0.55)];
    let ck = Cookie::new(v(0.0, 1.0, g), r, outline, 2.3, &bite, SEED);
    let mut ops = vec![add(ck.clone(), 0.0)];

    // candy eyes, icing brows, smile; the trim
    for sx in [-1.0, 1.0] {
        ops.extend(eye(&ck, hx + sx * 1.45, hz + 0.3));
        let brow = [(hx + sx * 0.7, hz + 1.15), (hx + sx * 1.5, hz + 1.6), (hx + sx * 2.3, hz + 1.75)];
        ops.push(add(ck.pipe(cfg, &brow, 0.32, -1.0), 0.04));
    }
    ops.push(add(ck.pipe(cfg, &arc((hx, hz + 0.1), 2.4, 215.0, 325.0, 12), 0.34, -1.0), 0.04));
    let cuffs = [((-4.7, 1.8), (-1.6, 2.6)), ((1.6, 2.6), (4.7, 1.8))];
    ops.extend(trim(cfg, &ck, &[(0.0, 14.6), (0.0, 11.9), (0.0, 9.2)], &cuffs));

    // walnut half as a helmet
    let hc = ck.pt(hx, hz + 3.5, -1.5, -1.0);
    let n = Noise3::new(1.1, SEED);
    let wrinkles = move |p: V3| 0.24 * n.at(v(p[0], p[1], p[2] * 0.5)).abs() - 0.1;
    ops.push(add(Displace(Ellipsoid(hc, v(4.1, 3.4, 3.0), r), wrinkles, 0.3), 0.1));
    ops.push(add(Ring(hc, r.0[2], 3.5, 0.45), 0.12));
    for y in arange(-2.7, 2.4, 0.9) {
        let seam = |y: f64| hc + r * v(0.0, y, 2.85 - 0.115 * y * y);
        ops.push(add(rod(seam(y), seam(y + 0.9), 0.42), 0.1));
    }

    // candy-cane bill
    let hand = ck.pt(-7.4, 14.6, 0.7, -1.0);
    let top = g + 27.0;
    let at = |x: f64, y: f64, z: f64| v(hand[0] + x, hand[1] + y, z);
    let bend = at(0.0, 0.0, top - 2.5);
    let hook = [
        at(0.0, 0.0, g + 0.1),
        at(0.0, 0.0, g + 9.0),
        at(0.0, 0.0, g + 18.0),
        bend,
        at(0.7, -0.3, top - 0.4),
        at(2.4, -0.8, top + 0.2),
        at(3.7, -1.2, top - 1.2),
        at(3.9, -1.3, top - 2.8),
    ];
    ops.push(candy::cane(cfg, &hook, 0.85));
    ops.push(add(Cone(bend + v(0.0, 0.0, 0.8), bend + v(-0.2, 0.0, 5.2), 0.85, 0.16), 0.1));
    ops.push(mitt(hand, 1.25));

    // peppermint shield on the left arm
    let sc = ck.pt(6.0, 12.4, 1.5, -1.0);
    let nr = r * v(0.18, -1.0, 0.08);
    ops.push(add(candy::mint(sc, nr, 4.5, 1.3, 8.0, 0.3), 0.1));
    ops.push(add(Ellipsoid(sc + nr * 0.7, V3::splat(1.0), M3::ID), 0.08));

    let f = candy::figure_field(cfg, &ops, h, 0.101);
    let mut clear = [-3.1, 3.1].map(|x| ck.pt(x, 1.0, 0.0, -1.0)).map(|p| (p[0], p[1], 3.2)).to_vec();
    clear.extend([(-6.6, 5.6, 2.4), (-8.6, 2.6, 1.9)]);
    let mut ground = vec![
        candy::frosting(h, r_top, SEED, 0.6, 1.0),
        candy::gumdrop(v(-6.6, 5.6, h + 0.2), 1.7, 1),
        candy::gumdrop(v(-8.6, 2.6, h + 0.2), 1.1, 2),
    ];
    ground.extend(candy::sprinkles(cfg, h, r_top, 26, SEED, &clear, 0.6));
    Ok(candy::assemble(cfg, DIAM, SEED, vec![f], &ground, 0.101)?.into())
}
