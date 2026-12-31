//! Gingerbread Guard, Medium, 25 mm base: a foot soldier of the candy realm, baked, iced and sent straight to the
//! wall. It strides forward behind a round peppermint shield with a sharpened candy-cane bill in its fist, half a walnut
//! shell for a helmet, and a bite already missing from its side.
//!
//! It has seen service since. Two pretzel arrows stand in the shield, one of them snapped off, and the peppermint has
//! cracked round them; the bite has started a crack across the belly. An icing mustache over a mouth like a ruler, a
//! licorice chin strap, and a bandolier that carries its blanket, a roll of fruit leather. The back shows how it was
//! made: the bars of the cooling rack, pressed into the biscuit while it was soft, and the straps of the shield.
//!
//! Base: piped frosting with sprinkles, gumdrops, the crumbs of the bite, a spent arrow.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::candy;
use crate::kits::gingerbread::{arc, eye, mitt, pretzel, strokes, trim, vanes, Cookie, P2};
use crate::kits::undead::even;
use crate::noise::{crust, Noise3};
use crate::sdf::{add, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Func, Op, Prim, Ring, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;
use std::sync::Arc;

const DIAM: f64 = 25.0;
const SEED: u64 = 4811;
/// Middle of the head in the plane of the biscuit.
const HEAD: P2 = (0.35, 20.6);

/// Rolled sheet of fruit leather, half length hh along axis: the winding shows at the ends, the free edge on the outside.
fn roll(c: V3, axis: V3, r: f64, hh: f64) -> impl Prim {
    let m = basis(axis, UP);
    let n = Noise3::with_size(1.6, SEED, 24);
    let at = move |p: V3| {
        let q = m.inv(p - c);
        let (d, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]) / TAU);
        // one turn is 0.55 mm thick; on the outside it ends in a step
        let turn = (d / 0.55 - a).rem_euclid(1.0);
        let gap = 0.16 * (1.0 - (turn - 0.5).abs() / 0.24).max(0.0);
        let side = d - r - 0.3 * a - 0.07 * n.at(p);
        smax(side, q[2].abs() - hh + if d > 0.3 { gap } else { 0.0 }, 0.12) * 0.9
    };
    let e = V3::splat(r.hypot(hh) + 0.4);
    Func(at, c - e, c + e)
}

/// Half a walnut shell upside down on the head: furrowed, with the ridge of the seam round its rim and a point at its end.
fn helmet(cfg: &Cfg, ck: &Cookie, r: M3) -> Vec<Op> {
    let (hx, hz) = HEAD;
    let c = ck.pt(hx, hz + 3.5, -1.5, -1.0);
    let furrows = crust(SEED, 0.34, cfg.pick(0.24, 0.14), 1.5);
    // the furrows run from the point of the nut to its other end
    let relief = move |p: V3| {
        let q = r.inv(p - c);
        furrows(v(q[0] * 1.15, q[1] * 0.55, q[2] * 1.15) + V3::splat(20.0))
    };
    let mut ops = vec![
        add(Displace(Ellipsoid(c, v(4.1, 3.5, 3.0), r), relief, 0.3), 0.1),
        add(Ring(c, r.0[2], 3.5, 0.45), 0.12),
        add(Ring(c - r.0[2] * 0.1, r.0[2], 3.75, cfg.r_feature(0.3)), 0.06),
        // the point, bent up a little like the peak of a cap
        add(Cone(c + r * v(0.0, -3.4, 0.1), c + r * v(0.0, -4.5, 0.35), 0.75, cfg.r_feature(0.3)), 0.35),
    ];
    // the keel over the crown, in two halves with the groove between them
    for x in [-0.34, 0.34] {
        let line: Vec<V3> = linspace(-3.3, 3.3, 13).map(|y| c + r * v(x + 0.09 * (3.0 * y).sin(), y, 3.05 * (1.0 - (y / 3.75).powi(2)).max(0.0).sqrt())).collect();
        ops.push(add(even(&line, 0.36), 0.12));
    }
    let groove: Vec<V3> = linspace(-3.2, 3.2, 13).map(|y| c + r * v(0.06 * (3.0 * y).sin(), y, 3.36 * (1.0 - (y / 3.85).powi(2)).max(0.0).sqrt())).collect();
    ops.push(sub(even(&groove, 0.13), 0.06));
    // chin strap down both edges of the head and under the chin
    let strap: Vec<V3> = linspace(152.0, 388.0, 21)
        .map(|a: f64| {
            let (s, k) = a.to_radians().sin_cos();
            ck.pt(hx + 4.42 * k, hz + 4.3 * s, -0.5, -1.0)
        })
        .collect();
    ops.push(add(even(&strap, cfg.r_feature(0.42)), 0.06));
    ops.push(add(Ring(ck.pt(hx + 4.35, hz - 0.9, -0.35, -1.0), v(1.0, -0.6, 0.1), 0.62, cfg.r_feature(0.26)), 0.04));
    ops
}

/// The bill: a candy cane with a lashed grip, whittled to a point at the top and at the end of its hook.
fn bill(cfg: &Cfg, hand: V3, g: f64) -> Vec<Op> {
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
    let mut ops = vec![candy::cane(cfg, &hook, 0.85)];
    // flat cuts of the knife along both points
    for (a, b) in [(bend + UP * 0.8, bend + v(-0.2, 0.0, 5.2)), (at(3.9, -1.3, top - 2.6), at(3.75, -1.2, top - 5.6))] {
        ops.push(add(Cone(a, b, 0.86, 0.16), 0.1));
        let m = basis(b - a, v(0.0, -1.0, 0.2));
        for i in 0..5 {
            let t = TAU * f64::from(i) / 5.0;
            let out = m.0[0] * t.cos() + m.0[1] * t.sin();
            let q = a + (b - a) * (0.42 + 0.07 * f64::from(i % 2));
            ops.push(sub(Ellipsoid(q + out * 0.93, v(0.42, 0.36, 1.5), basis(b - a - out * 0.9, out)), 0.04));
        }
    }
    // chips knocked out of the shaft
    for (z, a) in [(5.2, 200.0), (9.6, 320.0), (20.4, 250.0), (22.3, 60.0)] {
        let (s, c) = f64::to_radians(a).sin_cos();
        ops.push(sub(Ellipsoid(at(1.0 * c, 1.0 * s, g + z), v(0.42, 0.42, 0.6), rot(20.0, 15.0, a)), 0.03));
    }
    // licorice lace lashed round the grip, its end hanging
    let turns: Vec<V3> = linspace(0.0, 1.0, 81)
        .map(|t| {
            let a = TAU * 6.0 * t;
            at(0.98 * a.cos(), 0.98 * a.sin(), hand[2] - 4.4 + 3.4 * t)
        })
        .collect();
    ops.push(add(even(&turns, cfg.r_feature(0.28)), 0.05));
    let end = turns[0];
    ops.push(add(even(&[end, end + v(0.5, -0.3, -0.9), end + v(0.3, -0.2, -2.2)], cfg.r_feature(0.3)), 0.05));
    ops.push(mitt(hand, 1.25));
    // four icing fingers over the front of the mitt
    if !cfg.fdm {
        for z in [-0.75, -0.25, 0.25, 0.75] {
            let line: Vec<V3> = linspace(-70.0, 110.0, 7).map(|a: f64| hand + v(-1.2 * a.to_radians().cos(), -1.2 * a.to_radians().sin(), z)).collect();
            ops.push(add(even(&line, 0.29), 0.06));
        }
    }
    ops
}

/// The shield, cracked round the arrows that stand in it, and the straps that hold it to the forearm.
fn shield(cfg: &Cfg, ck: &Cookie, r: M3) -> Vec<Op> {
    let c = ck.pt(6.0, 12.4, 1.5, -1.0);
    let n = (r * v(0.18, -1.0, 0.08)).unit();
    let m = basis(n, UP);
    let on = |x: f64, z: f64, out: f64| c + m.0[0] * x + m.0[1] * z + n * out;
    let mut ops = vec![add(candy::mint(c, n, 4.5, 1.3, 8.0, 0.3), 0.1)];
    // a rim of icing pearls
    for i in 0..cfg.choose(26, 16) {
        let a = TAU * i as f64 / cfg.choose(26, 16) as f64;
        ops.push(add(Sphere(on(4.15 * a.cos(), 4.15 * a.sin(), 0.62), cfg.r_feature(0.44) * (1.0 + 0.08 * (5.0 * a).sin())), 0.05));
    }
    // struck on the edge: pearls gone, a piece of the peppermint with them
    for (a, q, s) in [(-52.0, 4.75, 0.95), (-40.0, 4.7, 0.7), (-63.0, 4.65, 0.6), (128.0, 4.8, 0.65)] {
        let (sn, cs) = f64::to_radians(a).sin_cos();
        ops.push(sub(Ellipsoid(on(q * cs, q * sn, 0.2), v(s, s, 1.6), m), 0.05));
    }
    let hits = [(-1.9, 1.7), (1.9, -2.0)];
    for (i, crack) in [
        [(-1.9, 1.7), (-2.6, 2.3), (-2.9, 3.1), (-3.7, 3.6)],
        [(-1.9, 1.7), (-2.8, 1.2), (-3.4, 0.2), (-4.4, 0.0)],
        [(1.9, -2.0), (2.4, -2.7), (2.4, -3.3), (2.9, -3.7)],
        [(1.9, -2.0), (1.2, -2.6), (0.9, -3.4), (0.2, -4.4)],
        [(1.9, -2.0), (2.8, -1.6), (3.3, -0.7), (4.3, -0.4)],
    ]
    .iter()
    .enumerate()
    {
        let line: Vec<V3> = crack.iter().map(|&(x, z)| on(x, z, 0.78)).collect();
        ops.push(sub(even(&line, cfg.pick(0.17, 0.22) - 0.01 * i as f64), 0.03));
    }
    ops.push(add(candy::sugar(Ellipsoid(on(0.0, 0.0, 0.7), v(1.15, 1.15, 0.95), m), 5, 0.09), 0.08));
    ops.push(add(Ring(on(0.0, 0.0, 0.72), n, 1.2, cfg.r_feature(0.26)), 0.05));
    // the arrows
    let along = (n + v(-0.1, 0.0, 0.28)).unit();
    let (a, b) = (on(hits[0].0, hits[0].1, 0.0), on(hits[0].0, hits[0].1, 0.0) + along * 6.4);
    ops.extend(pretzel(cfg, a, b, 0.45, 3));
    ops.extend(vanes(cfg, b - along * 1.2, along, 0.95, [0.0, 1.0 / 3.0, 2.0 / 3.0]));
    let along = (n + v(0.12, 0.0, 0.1)).unit();
    let (a, b) = (on(hits[1].0, hits[1].1, 0.0), on(hits[1].0, hits[1].1, 0.0) + along * 2.7);
    ops.extend(pretzel(cfg, a, b, 0.45, 8));
    for (x, z, l) in [(0.2, 0.12, 0.75), (-0.22, 0.1, 0.4), (0.02, -0.24, 0.55)] {
        let q = b + m.0[0] * x + m.0[1] * z;
        ops.push(add(Cone(q - along * 0.5, q + along * l, cfg.r_feature(0.3), cfg.tip(0.12)), 0.04));
    }
    // straps over the back of the forearm
    for (x, z) in [(4.3, 13.7), (6.4, 13.0)] {
        let line = [(-2.15, -3.9), (-2.1, -1.6), (-1.85, -0.35), (-1.2, 0.0), (0.0, 0.08), (1.2, 0.0), (1.85, -0.35), (2.1, -1.6), (2.15, -3.9)];
        ops.push(add(even(&line.map(|(dz, out)| ck.pt(x, z + dz, out, 1.0)), cfg.r_feature(0.45)), 0.06));
    }
    ops
}

/// The guard, standing at height g, and the biscuit it is cut from.
fn parts(cfg: &Cfg) -> (Arc<Cookie>, Vec<Op>) {
    let g = base_dims(DIAM).1 + 0.35;
    let r = rot(0.0, 0.0, 10.0);
    let (hx, hz) = HEAD;
    let outline = strokes(((-5.6, 12.6), (-7.4, 14.6)), ((5.0, 13.2), (6.2, 13.0)), HEAD);
    // the bite out of its hip: overlapping rounds along the edge, a scalloped row of tooth marks, the biggest first
    let bite = [((4.7, 9.1), 0.8), ((4.9, 7.0), 0.85), ((4.7, 8.0), 0.8), ((5.6, 7.7), 0.6), ((5.0, 6.0), 0.55)];
    let ck = Cookie::new(v(0.0, 1.0, g), r, outline, 2.3, &bite, SEED);
    let mut ops = vec![add(ck.clone(), 0.0)];

    // the bars of the cooling rack across the back, and one that it lay on lengthwise
    if !cfg.fdm {
        for i in 0..12 {
            let z = 1.6 + 1.95 * f64::from(i);
            let bar: Vec<P2> = linspace(-9.6, 9.6, 25).map(|x| (x, z + 0.03 * x)).collect();
            ops.push(sub(ck.pipe(cfg, &bar, 0.3, 1.0), 0.12));
        }
        let bar: Vec<P2> = linspace(8.0, 25.0, 12).map(|z| (-1.4 + 0.03 * z, z)).collect();
        ops.push(sub(ck.pipe(cfg, &bar, 0.36, 1.0), 0.14));
    }
    // the bite has started a crack across the belly
    let crack = [(4.3, 7.9), (3.5, 8.3), (3.0, 7.7), (2.2, 8.0), (1.5, 7.5), (0.9, 7.7)];
    for face in [-1.0, 1.0] {
        ops.push(sub(ck.pipe(cfg, &crack, 0.17, face), 0.05));
        ops.push(sub(ck.pipe(cfg, &[(3.0, 7.7), (2.7, 6.9), (2.9, 6.2)], 0.13, face), 0.04));
    }

    // candy eyes under heavy brows; the mustache, piped from the middle out and curled; a mouth like a ruler
    for sx in [-1.0, 1.0] {
        ops.extend(eye(&ck, hx + sx * 1.45, hz + 0.3));
        let brow = [(hx + sx * 0.55, hz + 0.95), (hx + sx * 1.4, hz + 1.5), (hx + sx * 2.5, hz + 1.45)];
        ops.push(add(ck.pipe(cfg, &brow, 0.4, -1.0), 0.04));
        let wing = [(0.0, -0.75), (0.7, -1.0), (1.5, -1.2), (2.2, -1.05), (2.65, -0.55), (2.45, -0.15)];
        for (dz, w) in [(0.0, 0.42), (-0.4, 0.34)] {
            let line: Vec<P2> = wing.iter().take(if dz < 0.0 { 4 } else { 6 }).map(|&(x, z)| (hx + sx * x, hz + z + dz)).collect();
            ops.push(add(ck.pipe(cfg, &line, w, -1.0), 0.05));
        }
    }
    ops.push(add(ck.pipe(cfg, &[(hx - 0.95, hz - 2.25), (hx + 0.95, hz - 2.15)], 0.32, -1.0), 0.04));
    ops.push(add(ck.pipe(cfg, &arc((hx, hz - 2.4), 0.75, 235.0, 305.0, 5), 0.3, -1.0), 0.04));
    let cuffs = [((-4.7, 1.8), (-1.6, 2.6)), ((1.6, 2.6), (4.7, 1.8)), ((-7.75, 12.5), (-5.25, 14.75))];
    ops.extend(trim(cfg, &ck, &[(0.0, 14.8), (0.0, 11.7), (0.0, 9.2)], &cuffs));
    // toe caps: an arc of icing across each boot
    for sx in [-1.0, 1.0] {
        ops.push(add(ck.pipe(cfg, &arc((sx * 3.1, 0.5), 1.15, 20.0, 160.0, 8), 0.3, -1.0), 0.04));
    }

    // the bandolier, right shoulder to left hip and up the back, over the rounded edges of the biscuit
    let front = [(-4.1, 16.9, -1.5), (-3.6, 16.6, -0.2), (-3.0, 16.1, 0.05), (0.0, 13.25, 0.1), (2.6, 11.0, 0.05), (3.35, 10.4, -0.2), (3.95, 10.0, -1.5)];
    let back = [(3.35, 10.4, -0.2), (2.6, 11.0, 0.05), (0.0, 13.25, 0.1), (-3.0, 16.1, 0.05), (-3.6, 16.6, -0.2)];
    let mut line: Vec<V3> = front.iter().map(|&(x, z, out)| ck.pt(x, z, out, -1.0)).collect();
    line.extend(back.iter().map(|&(x, z, out)| ck.pt(x, z, out, 1.0)));
    line.push(line[0]);
    ops.push(add(even(&line, cfg.r_feature(0.42)), 0.06));
    let (c, axis) = (ck.pt(-0.2, 13.4, 0.95, 1.0), (r * v(1.0, 0.0, -0.12)).unit());
    ops.push(add(roll(c, axis, 1.35, 3.4), 0.06));
    for x in [-1.9, 1.9] {
        ops.push(add(Ring(c + axis * x, axis, 1.45, cfg.r_feature(0.34)), 0.05));
        ops.push(add(Sphere(c + axis * x + r * v(0.0, 1.55, 0.3), 0.48), 0.06));
    }

    ops.extend(helmet(cfg, &ck, r));
    ops.extend(bill(cfg, ck.pt(-7.4, 14.6, 0.7, -1.0), g));
    ops.extend(shield(cfg, &ck, r));
    (ck, ops)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let (ck, mut ops) = parts(cfg);
    candy::stout_ops(cfg, &mut ops);
    let f = candy::figure_field(cfg, &ops, h, 0.101);
    let mut clear = [-3.1, 3.1].map(|x| ck.pt(x, 1.0, 0.0, -1.0)).map(|p| (p[0], p[1], 3.2)).to_vec();
    clear.extend([(-6.6, 5.6, 2.4), (-8.6, 2.6, 1.9), (6.4, 2.2, 1.6), (6.6, -5.2, 1.7)]);
    let mut ground = vec![
        candy::frosting(h, r_top, SEED, 0.6, 1.0),
        candy::gumdrop(v(-6.6, 5.6, h + 0.2), 1.7, 1),
        candy::gumdrop(v(-8.6, 2.6, h + 0.2), 1.1, 2),
    ];
    // crumbs of the bite, below it
    for (x, y, e, a) in [(6.4, 2.2, 0.85, 20.0), (7.7, 1.0, 0.55, 65.0), (5.6, 3.8, 0.6, 40.0), (7.9, 3.4, 0.45, 10.0)] {
        ground.push(add(Cuboid(v(x, y, h + 0.65), v(e, 0.8 * e, 0.6 * e), 0.16, rot(22.0, -14.0, a)), 0.05));
    }
    // an arrow that missed
    let along = v(0.25, -0.45, 0.86).unit();
    let a = v(6.2, -4.6, h + 0.1);
    ground.extend(pretzel(cfg, a, a + along * 5.6, 0.45, 5));
    ground.extend(vanes(cfg, a + along * 4.5, along, 0.95, [0.0, 1.0 / 3.0, 2.0 / 3.0]));
    ground.extend(candy::sprinkles(cfg, h, r_top, 26, SEED, &clear, 0.6));
    Ok(candy::assemble(cfg, DIAM, SEED, vec![f], &ground, 0.101)?.into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn nothing_hangs_in_the_air() {
        crate::kits::gith::assert_whole(super::DIAM, |cfg| super::parts(cfg).1);
    }
}
