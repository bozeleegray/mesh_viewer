//! Pony (#1087), Medium, 25 mm base: the birthday guest of honor. It wears the paper hat with dignity, has bows in its mane, and has begun
//! with the cake because nobody else had.
use crate::geom::{rot, v, UP, V3};
use crate::kits::folk::{at, curve, Local, H};
use crate::kits::legends::{blades, floor, soil, trunk};
use crate::kits::mounts::{bow, Mount, Stand};
use crate::kits::sculpt::{self, disc};
use crate::sdf::{add, sub, Cone, Cuboid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const S: f64 = 0.68;
/// Middle of the stump and the height of its top.
const STUMP: (V3, f64) = (at(0.0, -8.9, 0.0), 6.0);

fn mount(cfg: &Cfg) -> Mount {
    Mount::new(cfg, &Stand { g: H + 0.3, raised: 0.0, pitch: 60.0, neck_up: 0.0, s: S, y0: 1.5 })
}

/// Meadow, the stump that serves as a table, a plate, the cake.
fn table(cfg: &Cfg) -> Vec<Op> {
    let s = soil(cfg, 10876);
    let (c, h) = STUMP;
    let mut o = vec![floor(DIAM, s), trunk(cfg, c, c + UP * h, [2.3, 2.1], 10877)];
    let q = |z: f64| c + UP * (h + z);
    o.push(add(disc(q(-0.9), q(0.35), 2.0, 2.0, 0.1), 0.1));
    o.push(add(disc(q(0.2), q(0.7), 2.0, 2.45, 0.1), 0.05)); // plate
    o.push(add(disc(q(0.6), q(2.5), 1.95, 1.9, 0.25), 0.05));
    // icing: a rope round the top and drips
    let r = cfg.pick(0.32, 0.5);
    let ring: Vec<V3> = (0..=32).map(|i| { let a = TAU * f64::from(i) / 32.0; q(2.4 + 0.12 * (8.0 * a).cos()) + v(1.8 * a.sin(), 1.8 * a.cos(), 0.0) }).collect();
    o.push(add(curve(&ring, &[r]), 0.06));
    for i in 0..9 {
        let (s, k) = (40.0 * f64::from(i) + 8.0).to_radians().sin_cos();
        let z = [1.1, 1.6, 0.95][i as usize % 3];
        o.push(add(Cone(q(2.35) + v(1.88 * s, 1.88 * k, 0.0), q(z) + v(1.95 * s, 1.95 * k, 0.0), r, 1.1 * r), 0.06));
    }
    // the bite, from the side of the pony's lips
    o.push(sub(Sphere(q(2.9) + v(-0.9, 1.5, 0.0), 1.25), 0.06));
    for (x, y) in [(1.0, 0.4), (0.9, -0.9), (-0.4, -1.1)] {
        let a = q(2.2) + v(x, y, 0.0);
        o.push(add(Cone(a, a + UP * 1.6, cfg.r_haft(0.3), cfg.r_haft(0.3)), 0.05));
        o.push(add(Cone(a + UP * 1.7, a + UP * 2.4, cfg.pick(0.36, 0.5), cfg.pick(0.2, 0.42)), 0.05));
    }
    o
}

/// A present with a bow, tufts of grass, crumbs.
fn lawn(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(7.6, -4.2, 1.8), rot(0.0, 0.0, 24.0), 1.0);
    let t = cfg.pick(0.3, 0.45);
    let mut o = vec![add(l.cuboid([0.0, 0.0, 0.0], [1.8, 1.6, 1.5], 0.15), 0.08), add(l.cuboid([0.0, 0.0, 1.35], [1.95, 1.75, 0.4], 0.12), 0.05)];
    o.push(add(l.cuboid([0.0, 0.0, 0.1], [0.42, 1.6 + t, 1.7], 0.1), 0.05));
    o.push(add(l.cuboid([0.0, 0.0, 0.1], [1.8 + t, 0.42, 1.7], 0.1), 0.05));
    o.extend(bow(cfg, &Local(l.p(0.0, 0.0, 2.3), l.r, 0.85)));
    for (i, (x, y)) in [(-7.8, -5.6), (-8.6, 4.2), (8.0, 5.0), (-4.6, 9.6)].into_iter().enumerate() {
        o.extend(blades(cfg, at(x, y, 0.2), 2.2, 6, 10910 + i as u64));
    }
    for (x, y) in [(-3.4, -8.6), (-3.9, -7.0), (3.2, -10.0)] {
        o.push(add(Cuboid(at(x, y, 0.7), v(0.5, 0.42, 0.4), 0.12, rot(20.0, 30.0, 50.0 * x)), 0.08));
    }
    o
}

/// Paper hat, bows, icing on the nose; shaggy hair under chest and belly.
fn dress(cfg: &Cfg, m: &Mount) -> Vec<Op> {
    let h = &m.head;
    let mut o = Vec::new();
    let (a, b) = (h.p(0.0, 0.0, 0.9), h.p(0.0, 1.9, 6.0));
    let d = (b - a).unit();
    o.push(add(Cone(a, b, 1.15, 0.35), 0.06));
    o.push(add(Ring(a + d * 0.5, d, 1.15, cfg.pick(0.32, 0.48)), 0.06));
    o.push(add(Sphere(b, 0.72), 0.06)); // pompon
    for (t, k) in [(0.35, 1.0), (0.62, -1.0), (0.5, -0.2)] {
        let x = d.cross(v(1.0, 0.0, 0.0)).unit();
        let r = 1.15 - 0.8 * t;
        o.push(add(Sphere(a.lerp(b, t) + (v(1.0, 0.0, 0.0) * k - x * (1.0 - k * k).max(0.0).sqrt()) * r, cfg.pick(0.3, 0.45)), 0.04));
    }
    // elastic under the chin
    let chin = m.face(-1.0, [62.0, 298.0], 18);
    o.push(add(curve(&chin, &[cfg.pick(0.28, 0.45)]), 0.08));
    for (x, y, z, r) in [(0.0, -8.8, 0.35, 0.62), (0.6, -8.7, -0.5, 0.5), (-0.7, -8.4, -0.7, 0.55)] {
        o.push(add(h.sphere([x, y, z], r), 0.15));
    }
    for (i, x) in [(2, 1.0), (4, -1.0), (6, 1.0)] {
        let q = m.neck.crest[i] + v(1.75 * x, 0.0, -1.1);
        o.extend(bow(cfg, &Local(q, rot(0.0, 0.0, 85.0 * x), 0.6)));
    }
    o.extend(bow(cfg, &Local(m.dock + v(0.0, 1.35, -0.7), rot(0.0, 0.0, 180.0), 0.75)));
    let e = cfg.pick(0.28, 0.5);
    for s in [-1.0, 1.0] {
        for (y, a, l) in [(-9.0, 118.0, 1.9), (-7.0, 128.0, 1.5), (-4.4, 132.0, 1.7), (-2.0, 136.0, 1.5), (0.6, 134.0, 1.7), (3.0, 130.0, 1.4)] {
            let Some(p) = m.trunk(y, [a * s; 2], 1, 0.0).pop() else { continue };
            o.push(add(curve(&[p + UP * 0.6, p + v(0.1 * s, 0.15, -0.35 * l), p + v(-0.1 * s, 0.5, -l)], &[0.5, 0.48, e]), 0.2));
        }
    }
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut m = mount(cfg);
    let mut o = table(cfg);
    o.extend(lawn(cfg));
    let mut more = dress(cfg, &m);
    more.extend(m.mane(cfg, &[1.0, -1.0], 4.6, 10878));
    more.extend(m.tail(cfg, 14.0, 0.5));
    more.extend(m.feathers(cfg, &[-1.0, 1.0], cfg.pick(0.95, 1.05)));
    o.append(&mut m.ops);
    o.extend(more);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let top = mount(cfg).head.p(0.0, 0.0, 1.3)[2] - H;
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg))?, &[("top", top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    /// The lips are over the cake, and not in it.
    #[test]
    fn reaches_the_cake() {
        let lips = mount(&Cfg::default()).head.p(0.0, -8.6, -0.8);
        let (c, h) = STUMP;
        assert!((lips[0] - c[0]).hypot(lips[1] - c[1]) < 2.4, "{lips:?}");
        assert!((0.2..3.0).contains(&(lips[2] - c[2] - h - 2.5)), "{lips:?}");
    }
}
