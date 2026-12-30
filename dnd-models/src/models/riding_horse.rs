//! Riding Horse (#1087), Large, 50 mm base: the rider has been missing for a mile. The horse carries the hat home in its teeth, one boot is still in
//! the stirrup, and the branch it had been tied to comes along on the rein.
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::deer::wren;
use crate::kits::folk::{boulder, curve, shoe, Local};
use crate::kits::legends::{blades, floor, hat, on, soil, TOP, WIDE};
use crate::kits::mounts::{stirrup, strap, Mount, Stand};
use crate::kits::sculpt::{self, disc};
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

/// Foot of the signpost.
const POST: V3 = on(-12.6, 5.0, 0.0);

fn mount(cfg: &Cfg) -> Mount {
    Mount::new(cfg, &Stand { g: TOP + 0.35, raised: 1.0, pitch: 44.0, neck_up: 0.9, s: 1.0, y0: 2.2 })
}

/// Dirt road with two ruts, stones and grass at its edges, and the signpost with a wren on it.
fn road(cfg: &Cfg) -> Vec<Op> {
    let s = soil(cfg, 10872);
    let mut o = vec![floor(WIDE, move |x, y| {
        let rut = |c: f64| 0.4 * (-((x - c - 0.6 * (0.2 * y).sin()) / 1.1).powi(2)).exp();
        (s(x, y) + 0.2 - rut(-8.4) - rut(8.4)).max(0.05)
    })];
    for (i, (x, y, r)) in [(-15.5, -10.0, 1.8), (-18.4, -3.0, 1.2), (17.2, -8.4, 1.5), (18.0, 6.0, 2.0), (-15.6, 8.4, 1.6), (9.8, -18.4, 1.1)].into_iter().enumerate() {
        o.push(add(boulder(on(x, y, 0.4), v(1.2 * r, r, 0.75 * r), rot(0.0, 10.0, 50.0 * i as f64), 10880 + i as u64), 0.15));
    }
    for (i, (x, y)) in [(-17.0, -6.6), (15.6, -11.4), (19.0, 1.0), (15.0, 12.6), (-10.6, 16.0), (-12.8, -14.6)].into_iter().enumerate() {
        o.extend(blades(cfg, on(x, y, 0.3), 3.4, 7, 10890 + i as u64));
    }
    let r = 0.9;
    let top = POST + v(0.5, 0.0, 27.0);
    o.push(add(disc(POST - UP * 0.4, top, 1.15 * r, 0.9 * r, 0.2), 0.1));
    o.push(add(Cone(top - UP * 0.3, top + UP * 0.9, 0.85 * r, 0.4), 0.1));
    for (i, (z, turn, dir)) in [(23.4, 16.0, -1.0), (19.6, -14.0, 1.0)].into_iter().enumerate() {
        // boards with a point; the one toward home hangs askew
        let l = Local(POST + v(0.42 * z / 27.0, 0.0, z), rot(0.0, [2.0, -9.0][i], turn), 1.0);
        let t = cfg.pick(0.42, 0.6);
        o.push(add(l.cuboid([2.0 * dir, -1.0, 0.0], [4.2, t, 1.35], 0.12), 0.05));
        o.push(add(l.cuboid_r([6.1 * dir, -1.0, 0.0], [0.95, t, 0.95], 0.1, rot(0.0, 45.0, 0.0)), 0.05));
        o.push(add(l.sphere([0.0, -1.35, 0.0], cfg.pick(0.36, 0.5)), 0.04)); // nail
        if !cfg.fdm {
            for (k, w) in [(-0.45, 2.4), (0.4, 1.8)] {
                o.push(sub(l.tube(&[[dir * 0.9, -1.0 - t, k], [dir * (0.9 + 0.5 * w), -1.05 - t, k + 0.12], [dir * (0.9 + w), -1.0 - t, k - 0.1]], &[0.17]), 0.04));
            }
        }
    }
    o.extend(wren(cfg, POST + v(-3.0, -1.85, 24.6), v(0.9, -0.6, 0.0)));
    o
}

/// Blanket, saddle, girth, saddlebags and bedroll, two stirrups.
fn saddle(cfg: &Cfg, m: &Mount) -> Vec<Op> {
    let mut o = Vec::new();
    let e = cfg.pick(0.42, 0.55);
    // blanket and flaps in rows that lie on the hide
    for y in [-3.6f64, -2.4, -1.2, 0.0, 1.2, 2.4, 3.4] {
        let reach = if y.abs() < 2.6 { 100.0 } else { 88.0 };
        o.push(add(curve(&m.trunk(y, [-reach, reach], 21, 0.0), &[0.85]), 0.5));
    }
    for y in [-4.3, 4.1] {
        o.push(add(curve(&m.trunk(y, [-88.0, 88.0], 19, 0.1), &[e]), 0.1)); // edge of the blanket
    }
    o.extend(strap(cfg, &m.trunk(-1.4, [0.0, 360.0], 40, 0.55), v(0.0, 1.0, 0.0), 0.4, 0.4));
    let back = m.trunk(-0.2, [0.0; 2], 1, 0.0)[0];
    o.push(add(Ellipsoid(back + UP * 0.7, v(2.6, 3.0, 0.95), crate::geom::M3::ID), 0.5));
    o.push(add(Ellipsoid(back + v(0.0, -2.7, 1.5), v(1.5, 0.75, 1.5), rot(12.0, 0.0, 0.0)), 0.4));
    o.push(add(Cone(back + v(0.0, -2.8, 1.9), back + v(0.0, -3.2, 3.5), 0.55, 0.5), 0.15));
    o.push(add(Ellipsoid(back + v(0.0, -3.25, 3.6), v(0.85, 0.8, 0.45), crate::geom::M3::ID), 0.1)); // horn
    o.push(add(Ellipsoid(back + v(0.0, 2.7, 1.5), v(2.4, 0.8, 1.6), rot(-16.0, 0.0, 0.0)), 0.4));
    // bedroll with its two straps
    let b = m.trunk(5.2, [0.0; 2], 1, 0.0)[0] + UP * 1.0;
    let x = v(1.0, 0.0, 0.0);
    o.push(add(disc(b - x * 4.0, b + x * 4.0, 1.5, 1.5, 0.3), 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(Ring(b + x * (2.4 * s), x, 1.45, cfg.pick(0.32, 0.46)), 0.05));
        if !cfg.fdm {
            for r in [0.45, 0.95] {
                o.push(sub(Ring(b + x * (4.0 * s), x, r, 0.13), 0.04));
            }
        }
        // saddlebags
        let c = m.trunk(5.0, [s * 78.0; 2], 1, 0.6)[0];
        let l = Local(c, rot(0.0, -8.0 * s, 0.0), 1.0);
        o.push(add(l.cuboid([0.0, 0.0, -0.4], [1.2, 1.9, 2.2], 0.6), 0.2));
        o.push(add(l.cuboid([0.35 * s, 0.0, 0.9], [1.05, 2.0, 0.95], 0.45), 0.06));
        o.push(add(l.sphere([1.35 * s, 0.0, 0.2], cfg.pick(0.4, 0.52)), 0.05));
        o.extend(strap(cfg, &m.trunk(5.0, [0.0, 78.0 * s], 9, 0.1), v(0.0, 1.0, 0.0), 0.5, 0.4));
    }
    // stirrup leathers; the rider's boot stayed behind in the left one
    for s in [-1.0, 1.0] {
        let line = m.trunk(-0.2, [s * 55.0, s * 112.0], 8, 0.95);
        let a = line[line.len() - 1] + v(0.8 * s, 0.0, -1.5);
        let mut p = line.clone();
        p.push(a);
        o.extend(strap(cfg, &p, v(0.0, 1.0, 0.0), 0.32, 0.36));
        let t = stirrup(cfg, &mut o, a);
        if s > 0.0 {
            let h = t + v(0.1, 1.5, 1.45);
            o.extend(shoe(h, v(0.12, -1.0, 0.0), 1.1));
            let up = v(0.1, 0.3, 1.0).unit();
            o.push(add(Cone(h, h + up * 4.8, 1.05, 1.35), 0.25));
            o.push(add(Ring(h + up * 5.3, up, 1.35, cfg.pick(0.42, 0.55)), 0.1));
            o.push(sub(Cone(h + up * 5.4, h + up * 7.2, 0.95, 1.3), 0.05));
            // it is held by the leather
            o.push(add(Cone(h + up * 2.0, h + up * 2.0 - v(1.6, 0.0, 0.0), 0.6, 0.8), 0.2));
        }
    }
    o
}

/// The hat in the teeth, and the rein with the branch at its end.
fn loot(cfg: &Cfg, m: &Mount, bit: [V3; 2]) -> Vec<Op> {
    let lips = m.head.p(0.0, -8.5, -0.8);
    let l = Local(lips + v(0.25, -0.35, -2.7), basis(v(0.45, -1.0, 0.12), UP), 1.0);
    let mut o = hat(cfg, &l, 3.9);
    let band: Vec<[f64; 3]> = (0..=24).map(|i| { let (s, c) = (15.0 * f64::from(i)).to_radians().sin_cos(); [2.35 * s, 2.35 * c, 0.6] }).collect();
    o.push(add(l.tube(&band, &[cfg.pick(0.4, 0.5)]), 0.06));
    o.push(add(l.tube(&[[1.9, 1.0, 0.7], [3.0, 1.8, 1.4], [4.4, 1.6, 1.7]], &[0.4, 0.55, cfg.pick(0.28, 0.45)]), 0.08)); // feather
    let r = cfg.r_haft(0.4);
    // left rein over the neck
    let p = m.neck.crest[2];
    o.push(add(curve(&[bit[1], m.head.p(2.4, -4.2, -3.0), p + v(2.3, -1.6, -2.4), p + UP * 0.1], &[r]), 0.08));
    // the right one drags the branch
    let e = on(-6.4, -15.6, 0.9);
    o.push(add(curve(&[bit[0], bit[0] + v(-0.9, 0.3, -5.0), on(-3.6, -14.6, 5.0), on(-4.4, -15.6, 1.4), e], &[r]), 0.08));
    let d = v(-1.0, 0.42, 0.0).unit();
    o.push(add(curve(&[e - d * 1.6, e + d * 2.0 + UP * 0.2, e + d * 6.6], &[0.95, 0.8, 0.5]), 0.1));
    o.push(add(Ring(e, d, 0.95, cfg.pick(0.36, 0.5)), 0.05));
    o.push(add(Sphere(e + UP * 0.9, 0.62), 0.08)); // knot
    for (t, a, len) in [(2.2, 38.0, 3.0), (3.8, -34.0, 2.8), (5.2, 40.0, 2.2)] {
        let q = e + d * t;
        let w = rot(0.0, 0.0, a) * d;
        let tip = q + w * len + UP * 0.9;
        o.push(add(Cone(q, tip, 0.45, cfg.pick(0.3, 0.48)), 0.12));
        for k in [-1.0, 0.0, 1.0] {
            let f = (rot(0.0, 0.0, 42.0 * k) * w + UP * 0.25).unit();
            o.push(add(Ellipsoid(tip + f * 0.7, v(0.62, cfg.pick(0.3, 0.45), 1.05), basis(f, UP)), 0.06));
        }
    }
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut m = mount(cfg);
    let mut o = road(cfg);
    let mut tack = saddle(cfg, &m);
    let bit = m.bridle(cfg, &mut tack);
    tack.extend(loot(cfg, &m, bit));
    tack.extend(m.mane(cfg, &[1.0, -1.0], 3.4, 10873));
    tack.extend(m.tail(cfg, 12.0, 2.2));
    o.append(&mut m.ops);
    o.extend(tack);
    o.push(add(Cuboid(POST - UP * 0.2, v(1.6, 1.4, 0.8), 0.3, rot(0.0, 0.0, 20.0)), 0.3));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let top = mount(cfg).head.p(0.0, -0.4, 1.4)[2] - TOP;
    figure(sculpt::finish(cfg, WIDE, 0.13, 0.0, &parts(cfg))?, &[("top", top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(WIDE, parts);
    }
}
