//! Ancient Black Dragon (#1033), Gargantuan, on the 50 mm base: `kits::great_dragon` with the black dragon's head. It sits on the stump
//! of a watchtower in a swamp, its tail wound round it, holes in its wings and the spears of two old attempts in its shoulder.
use crate::bases::Style;
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::bones::plain_skull;
use crate::kits::dragon_heads::Color;
use crate::kits::folk::{boulder, curve, hoop, Local};
use crate::kits::great_dragon::{ancient_pose, build as dragon, tower, up, TOWER};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op};
use crate::{Built, Cfg, Result};

/// Point on the wall of the tower at an angle in degrees, 0 at the front, 90 on its left.
fn on_wall(deg: f64, out: f64, z: f64) -> V3 {
    let (s, c) = deg.to_radians().sin_cos();
    let r = TOWER[0] + 0.06 * (TOWER[1] - z) + out;
    up(r * s, -r * c, z)
}

/// The front of the tower: an arrow slit, a shield still on its hook, and what the acid did.
fn front(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (deg, z) in [(-28.0, 7.0), (62.0, 4.4)] {
        let turn = rot(0.0, 0.0, deg);
        o.push(sub(Cuboid(on_wall(deg, 0.0, z), v(0.38, 1.1, 1.25), 0.08, turn), 0.06));
        o.push(add(Cuboid(on_wall(deg, 0.05, z - 1.55), v(1.0, 0.45, 0.28), 0.1, turn), 0.08));
    }
    // acid ran down from the edge and hardened into cords of slag
    let mut rng = Rng::new(10333);
    for deg in [-8.0, -2.0, 3.0, 9.0, 15.0] {
        let e = rng.uniform(4.6, 8.0);
        let line = [on_wall(deg, -0.1, 11.4), on_wall(deg + 1.5, 0.05, 0.5 * (11.4 + e)), on_wall(deg + 1.0, 0.1, e)];
        o.push(sub(Cone(line[0], line[1], 0.5, 0.3), 0.3));
        o.push(add(curve(&line, &[0.36, 0.34, 0.55]), 0.2));
    }
    // creepers
    for (deg, z) in [(-62.0, 10.6), (-84.0, 9.4), (38.0, 9.8)] {
        let q = |a: f64, z: f64| on_wall(deg + a, 0.1, z);
        o.push(add(curve(&[q(0.0, z), q(6.0, 0.7 * z), q(-3.0, 0.4 * z), q(4.0, 0.3)], &[0.32, 0.36, 0.4, 0.5]), 0.1));
        for k in 0..5 {
            let t = (k as f64 + 0.5) / 5.0;
            let s = if k % 2 == 0 { 1.0 } else { -1.0 };
            o.push(add(Ellipsoid(q(3.0 + 7.0 * s, z * (1.0 - t)), v(0.72, cfg.pick(0.36, 0.45), 0.6), rot(0.0, 25.0 * s, deg)), 0.08));
        }
    }
    o
}

/// Round the foot: fallen blocks, skulls, a sword in the mud, a breastplate with a hole eaten through it, a pool that seethes.
fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, (x, y, r)) in [(-10.4, -8.2, 1.5), (-12.6, -5.6, 1.1), (11.8, -4.4, 1.3), (-12.0, 7.0, 1.4), (8.4, -11.8, 1.2)].into_iter().enumerate() {
        o.push(add(boulder(up(x, y, 0.6), v(1.2 * r, r, 0.85 * r), rot(0.0, 14.0, 47.0 * i as f64), 10340 + i as u64), 0.1));
    }
    for (x, y, z, s, t) in [(-5.4, -12.4, 0.8, 0.56, 14.0), (-3.4, -14.0, 0.8, 0.56, -14.0), (-4.4, -13.0, 2.1, 0.54, 4.0), (-8.0, -11.0, 0.8, 0.54, -40.0), (12.8, 0.6, 0.8, 0.54, 80.0)] {
        o.extend(plain_skull(cfg, up(x, y, z), rot(-8.0, 6.0, t), s, None));
    }
    // breastplate
    let l = Local(up(3.6, -11.8, 1.1), rot(-34.0, 8.0, 16.0), 1.0);
    o.push(add(l.ell([0.0, 0.2, 0.0], [1.9, 1.15, 2.1]), 0.1));
    o.push(add(l.cone([0.0, -0.9, -1.4], [0.0, -0.95, 1.4], 0.3, 0.3), 0.1));
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere([s * 1.75, 0.0, 1.6], 0.8), 0.08));
    }
    o.push(sub(l.sphere([0.55, -1.0, -0.2], 0.7), 0.15));
    o.push(add(hoop(l.p(0.0, 0.2, 1.75), l.dir(0.0, 0.0, 1.0), 0.95, 0.3), 0.06));
    // sword, point down
    let (p, d) = (up(-0.4, -13.8, -0.2), v(0.16, 0.06, 1.0).unit());
    let m = M3([v(1.0, 0.0, 0.0).perp(d).unit(), d.cross(v(1.0, 0.0, 0.0)).unit(), d]);
    o.push(add(Cuboid(p + d * 2.6, v(0.6, cfg.pick(0.3, 0.42), 2.7), 0.12, m), 0.05));
    o.push(add(Cone(p + d * 5.3 - m.0[0] * 1.35, p + d * 5.3 + m.0[0] * 1.35, 0.38, 0.38), 0.06));
    o.push(add(Cone(p + d * 5.3, p + d * 7.2, 0.36, 0.36), 0.06));
    o.push(add(Ellipsoid(p + d * 7.4, V3::splat(0.55), M3::ID), 0.05));
    // bubbles in the acid
    let mut rng = Rng::new(10334);
    for _ in 0..cfg.choose(26, 14) {
        let (a, q) = (rng.uniform(-0.5, 1.3), rng.uniform(9.2, 14.8));
        let r = rng.uniform(cfg.pick(0.35, 0.5), 0.8);
        o.push(add(Ellipsoid(up(q * a.sin(), -q * a.cos(), 0.15), V3::splat(r), M3::ID), 0.2));
    }
    o
}

/// Two broken spears in the left shoulder and an arrow in the neck; they have been there for a long time.
fn scars(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.r_haft(0.36);
    let mut o = Vec::new();
    for (a, d, l) in [(up(3.6, -3.0, 21.6), v(0.62, -0.72, 0.3), 5.0), (up(4.0, -1.2, 22.8), v(0.95, -0.3, 0.42), 3.6)] {
        let d = d.unit();
        let e = a + d * l;
        o.push(add(Cone(a - d, e, r, r), 0.12));
        // splintered end, and the hide that healed round the shaft
        o.push(add(Cone(e - d * 0.2, e + d * 0.9 + UP * 0.2, 0.8 * r, cfg.tip(0.16)), 0.05));
        o.push(add(hoop(a + d * 1.1, d, r + 0.25, 0.3), 0.15));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = tower();
    scene.extend(front(cfg));
    scene.extend(ground(cfg));
    dragon(cfg, Color::Black, 10332, &ancient_pose(), Style::Earth, &scene, &scars(cfg))
}
