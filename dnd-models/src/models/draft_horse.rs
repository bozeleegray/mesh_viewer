//! Draft Horse (#1087), Large, 50 mm base: a ton of horse waits with one hoof in the air, because a duck is crossing the furrow with her
//! children, and the last of them has stopped underneath to look up.
use crate::geom::{linspace, rot, v, UP, V3};
use crate::kits::folk::{curve, plait, Local};
use crate::kits::legends::{blades, floor, on, soil, TOP, WIDE};
use crate::kits::mounts::{bow, duck, strap, Mount, Stand};
use crate::kits::sculpt;
use crate::sdf::{add, Cone, Cuboid, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const S: f64 = 1.12;

fn mount(cfg: &Cfg) -> Mount {
    Mount::new(cfg, &Stand { g: TOP + 0.55, raised: 1.0, pitch: 70.0, neck_up: 0.2, s: S, y0: 2.4 })
}

/// Heavier than a riding horse: chest, haunches and neck.
fn bulk(m: &mut Mount) {
    for s in [-1.0, 1.0] {
        for (c, r) in [([1.9, -8.2, 15.4], [2.5, 2.7, 3.7]), ([2.6, 7.6, 16.0], [2.5, 4.3, 4.1]), ([1.6, 0.5, 13.6], [3.1, 6.6, 3.6])] {
            m.ops.push(add(Ellipsoid(m.at(s * c[0], c[1], c[2]), V3(r) * S, crate::geom::M3::ID), 0.9));
        }
    }
    m.f.apply_ops(&m.ops);
}

/// Furrows across the way of the horse, clods and stubble.
fn field(cfg: &Cfg) -> Vec<Op> {
    let s = soil(cfg, 10874);
    let mut o = vec![floor(WIDE, move |x, y| 0.7 * s(x, y) + 0.32 + 0.3 * (y * 1.15 + 0.3 * (0.4 * x).sin()).sin())];
    for (i, (x, y, r)) in [(-13.0, -6.0, 1.2), (14.0, -4.4, 1.4), (-15.4, 6.6, 1.3), (13.6, 9.6, 1.1), (-9.4, 4.0, 0.9), (17.4, 3.0, 0.9), (-17.6, -1.0, 0.8)].into_iter().enumerate() {
        o.push(add(Cuboid(on(x, y, 0.8), v(r, 0.8 * r, 0.65 * r), 0.3, rot(18.0, 25.0 * i as f64, 40.0 * i as f64)), 0.25));
    }
    for (i, (x, y)) in [(-18.6, 3.4), (18.4, -4.0), (12.4, 15.4), (-12.6, 15.0)].into_iter().enumerate() {
        o.extend(blades(cfg, on(x, y, 0.3), 3.0, 6, 10900 + i as u64));
    }
    o
}

/// Padded collar with hames, backband, breeching, trace chains to the swingletree on the ground.
fn harness(cfg: &Cfg, m: &Mount) -> Vec<Op> {
    let mut o = Vec::new();
    let x = v(1.0, 0.0, 0.0);
    let (c, tall) = (m.at(0.0, -8.6, 17.4), v(0.0, 0.58, 0.81));
    let lean = tall.cross(x).unit();
    let front = if lean[1] < 0.0 { lean } else { -lean };
    let ring = m.round(c, tall, x, [0.0, 360.0], 30, 0.35);
    o.push(add(curve(&ring, &[1.25]), 0.12));
    let hames: Vec<V3> = m.round(c + front * 0.9, tall, x, [14.0, 346.0], 28, 0.95);
    o.push(add(curve(&hames, &[cfg.pick(0.5, 0.6)]), 0.08));
    for q in [hames[0], hames[hames.len() - 1]] {
        let s = q[0].signum();
        let e = q + tall * 2.2 + x * (0.7 * s);
        o.push(add(Cone(q, e, 0.55, 0.45), 0.08));
        o.push(add(Sphere(e, 0.8), 0.08));
    }
    let bell = hames[0].lerp(hames[hames.len() - 1], 0.5) + tall * 0.6;
    o.push(add(Cone(hames[0], hames[hames.len() - 1], 0.45, 0.45), 0.06));
    o.push(add(Ellipsoid(bell, v(0.85, 0.85, 1.0), crate::geom::M3::ID), 0.1));
    let along = v(0.0, 1.0, 0.0);
    o.extend(strap(cfg, &m.trunk(-2.2, [0.0, 360.0], 40, 0.1), along, 0.5, 0.42));
    o.extend(strap(cfg, &m.trunk(6.4, [-96.0, 96.0], 23, 0.1), along, 0.4, 0.4));
    // strap along the back to the crupper
    let spine: Vec<V3> = linspace(-3.4, 9.6, 12).map(|y| m.trunk(y, [0.0; 2], 1, 0.1)[0]).collect();
    o.extend(strap(cfg, &spine, x, 0.3, 0.4));
    let bar = |s: f64| on(6.4 * s, 18.0, 1.4);
    o.push(add(curve(&[bar(-1.0), on(0.0, 17.6, 1.6), bar(1.0)], &[0.7, 0.95, 0.7]), 0.1));
    o.push(add(Ring(on(0.0, 18.4, 1.5), UP, 1.1, cfg.pick(0.4, 0.55)), 0.08));
    for s in [-1.0, 1.0] {
        o.push(add(Ring(bar(s), v(1.0, 0.0, 0.0), 0.75, cfg.pick(0.38, 0.52)), 0.06));
        let mut p = vec![ring[if s > 0.0 { 9 } else { 21 }]];
        for y in [-4.6, -1.0, 3.0, 7.0, 10.0] {
            p.extend(m.round(m.at(0.0, y, 15.4 - 0.12 * (y + 4.6)), UP, x, [s * 92.0; 2], 1, 0.35));
        }
        p.push(bar(s) + UP * 0.6);
        // links, every second one on edge
        let q = crate::kits::undead::spline(&p, 12);
        let mut run = 0.0;
        let mut k = 0;
        for w in q.windows(2) {
            run += (w[1] - w[0]).len();
            if run < 1.15 {
                continue;
            }
            run = 0.0;
            k += 1;
            let d = (w[1] - w[0]).unit();
            let r = if k % 2 == 0 { v(0.62, 0.36, 0.88) } else { v(0.36, 0.62, 0.88) };
            o.push(add(Ellipsoid(w[1], r * cfg.pick(1.0, 1.2), crate::geom::basis(d, UP)), 0.05));
        }
        o.push(add(curve(&p, &[cfg.pick(0.33, 0.5)]), 0.04));
    }
    o
}

/// Blinkers on the bridle, the mane in plaits with ribbons, a short tail tied up with a bow.
fn finery(cfg: &Cfg, m: &Mount) -> Vec<Op> {
    let mut o = Vec::new();
    m.bridle(cfg, &mut o);
    for s in [-1.0, 1.0] {
        let e = m.face(-2.4, [66.0 * s; 2], 1)[0];
        o.push(add(Ellipsoid(e + v(0.35 * s, 0.1, 0.0), v(cfg.pick(0.34, 0.5), 1.35, 1.35), m.head.r * rot(0.0, 0.0, -14.0 * s)), 0.15));
    }
    let c = &m.neck.crest;
    for (i, &q) in c.iter().enumerate().skip(2) {
        let p = [q + v(0.2, 0.2, -0.1), q + v(1.9, 0.3, -0.7), q + v(2.6, 0.5, -2.4), q + v(2.6, 0.7, -4.4)];
        o.extend(plait(cfg, &p, v(1.0, -0.2, 0.1), 0.85));
        if i % 2 == 0 {
            o.extend(bow(cfg, &Local(p[3] + v(0.35, 0.0, 0.3), rot(0.0, 0.0, 78.0), 0.62)));
        }
    }
    o.push(add(curve(c, &[1.0, 1.0, 0.95, 0.9]), 0.3));
    for x in [-0.5, 0.3] {
        o.push(add(m.head.tube(&[[0.4 * x, 0.4, 1.1], [x, -1.0, 1.75], [1.4 * x, -2.6, 1.4]], &[0.7, 0.6, cfg.pick(0.32, 0.5)]), 0.15));
    }
    let d = m.dock;
    o.push(add(curve(&[d - v(0.0, 0.8, 0.0), d + v(0.0, 1.3, -0.4), d + v(0.0, 2.0, -2.0)], &[1.1, 1.2, 1.35]), 0.3));
    o.push(add(Ring(d + v(0.0, 1.8, -1.5), v(0.0, 0.4, -1.0).unit(), 1.25, 0.45), 0.08));
    for (x, z) in [(-0.8, -4.6), (0.0, -5.4), (0.8, -4.8)] {
        o.push(add(curve(&[d + v(0.4 * x, 1.9, -1.8), d + v(x, 2.6, -3.2), d + v(1.4 * x, 2.4, z)], &[0.8, 0.75, cfg.pick(0.35, 0.5)]), 0.2));
    }
    o.extend(bow(cfg, &Local(d + v(0.0, 3.2, -1.3), rot(0.0, 0.0, 180.0), 0.95)));
    o
}

/// The raised hoof, as wide as the others, with its feathers; where its sole is.
fn raised(cfg: &Cfg, m: &Mount) -> (Vec<Op>, V3) {
    let (a, c) = (m.at(2.3, -10.0, 5.2), m.at(2.3, -10.9, 3.8));
    let d = (c - a).unit();
    let mut o = vec![add(Cone(a, c, 1.0 * S, 1.3 * S), 0.12), add(Cone(m.at(2.3, -11.0, 9.4), a, 0.95 * S, 1.0 * S), 0.2)];
    for i in 0..9 {
        let (s, k) = (40.0 * f64::from(i)).to_radians().sin_cos();
        let w = v(s, k, 0.0).perp(d).unit();
        o.push(add(curve(&[a - d * 0.8 + w * 0.5, a + d * 0.4 + w * 1.1, a + d * 1.4 + w * 1.65], &[0.55, 0.52, cfg.pick(0.28, 0.5)]), 0.12));
    }
    (o, c)
}

fn family(cfg: &Cfg, sole: V3) -> Vec<Op> {
    let mut o = Vec::new();
    for (x, y, a, s, look) in [(-9.2, -16.0, -96.0, 1.25, 0.0), (-4.4, -17.0, -84.0, 0.72, 0.0), (-1.2, -16.6, -100.0, 0.7, 0.0), (6.8, -13.6, -70.0, 0.72, 0.0), (sole[0] + 0.3, sole[1] - 1.2, -40.0, 0.7, 0.9)] {
        o.extend(duck(cfg, &Local(on(x, y, 0.35), rot(0.0, 0.0, a), s), look));
        o.push(add(Ellipsoid(on(x, y, 0.4), v(1.5, 1.5, 0.5) * s, crate::geom::M3::ID), 0.15));
    }
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut m = mount(cfg);
    bulk(&mut m);
    let mut o = field(cfg);
    let mut more = harness(cfg, &m);
    more.extend(finery(cfg, &m));
    more.extend(m.feathers(cfg, &[-1.0], 0.95));
    let (hoof, sole) = raised(cfg, &m);
    more.extend(hoof);
    o.append(&mut m.ops);
    o.extend(more);
    o.extend(family(cfg, sole));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let top = mount(cfg).head.p(0.0, 0.3, 1.0)[2] - TOP;
    figure(sculpt::finish(cfg, WIDE, 0.13, 0.0, &parts(cfg))?, &[("top", top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(WIDE, parts);
    }

    /// The last duckling has room under the hoof.
    #[test]
    fn nobody_is_stepped_on() {
        let cfg = &Cfg::default();
        let (hoof, _) = raised(cfg, &mount(cfg));
        let low = hoof.iter().map(|o| o.prim.bbox().0[2]).fold(f64::INFINITY, f64::min);
        let last = duck(cfg, &Local(on(0.0, 0.0, 0.35), rot(0.0, 0.0, 0.0), 0.7), 0.9);
        let high = last.iter().map(|o| o.prim.bbox().1[2]).fold(0.0, f64::max);
        assert!(low > high, "hoof {low}, duckling {high}");
    }
}
