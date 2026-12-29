//! Ancient Brass Dragon (#1035), Gargantuan, on the 50 mm base: `kits::great_dragon` with the brass dragon's head. It sits on the stump
//! of a mud-brick tower beside a caravan route, a chain with medallions round its neck, and waits by the fire for guests.
use crate::bases::Style;
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_lairs::{amphora, carpet_roll, coffee_pot, cup, cushion, sand};
use crate::kits::folk::{hoop, round, tongue};
use crate::kits::great_dragon::{ancient_pose, build as dragon, on_tower, pillar, up, ANCIENT, TOWER};
use crate::kits::place::{Disc, Local};
use crate::sdf::{add, rod, sub, Cuboid, Ellipsoid, Op, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

/// Tower of mud brick with a raised band of lozenges under its rim.
fn bricks() -> Op {
    let [r0, top] = TOWER;
    pillar(
        move |r, a, z| {
            let (high, n) = (1.15, 22.0);
            let course = (z / high).floor();
            let up = z / high - course;
            let u = (a / TAU + 0.5) * n + 0.5 * course.rem_euclid(2.0);
            let across = u - u.floor();
            let joint = (up.min(1.0 - up) * high).min(across.min(1.0 - across) * TAU * r0 / n);
            let brick = 0.1 * (12.9 * u.floor() + 7.7 * course).sin() - 0.28 * (1.0 - (joint / 0.3).min(1.0)).powi(2);
            // band from 8 to 11 with a zigzag that meets in lozenges
            let t = (z - 9.5) / 1.5;
            let relief = if t.abs() < 1.0 {
                let w = (a / TAU + 0.5) * 12.0;
                let zig = (2.0 * (w - w.floor()) - 1.0).abs();
                let line = (t.abs() - zig).abs().min(1.0 - t.abs());
                0.3 - 0.32 * smooth(line / 0.3)
            } else {
                brick
            };
            let edge = r0 + 0.06 * (top - z) + relief;
            (0.8 * (r - edge)).max(z - top)
        },
        r0 + 1.4,
    )
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Pointed doorway at the foot of the tower, below the tail, with a stone frame and a step.
fn door() -> Vec<Op> {
    let at = |x: f64, out: f64, z: f64| on_tower(0.0, out, z) + v(x, 0.0, 0.0);
    let mut o = vec![add(Cuboid(at(0.0, 0.5, 0.2), v(1.9, 0.9, 0.5), 0.12, M3::ID), 0.05)];
    for s in [-1.0, 1.0] {
        o.push(add(rod(at(1.3 * s, 0.15, 0.2), at(1.3 * s, 0.15, 2.1), 0.42), 0.05));
        o.push(add(rod(at(1.3 * s, 0.15, 2.1), at(0.0, 0.2, 3.3), 0.4), 0.05));
    }
    o.push(sub(Cuboid(at(0.0, 0.0, 1.4), v(0.85, 1.0, 0.75), 0.05, M3::ID), 0.03));
    o.push(sub(Ellipsoid(at(0.0, 0.0, 2.05), v(0.82, 1.0, 0.75), M3::ID), 0.03));
    o
}

/// Before the tower: a fire with a pot beside it, cushions for the guests, carpets and jars from those who came before.
fn guests(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![sand(ANCIENT, 32.0)];
    let fire = up(4.4, -12.6, 0.4);
    for a in round(8, 0.2) {
        o.push(add(Ellipsoid(fire + v(1.9 * a.cos(), 1.9 * a.sin(), 0.1), v(0.72, 0.6, 0.6), rot(0.0, 0.0, a.to_degrees())), 0.08));
    }
    for a in round(3, 0.5) {
        let d = v(a.cos(), a.sin(), 0.0);
        o.push(add(rod(fire + d * 1.4 + UP * 0.2, fire - d * 0.3 + UP * 1.1, 0.42), 0.08));
    }
    for (x, y, h, r) in [(0.0, 0.1, 3.4, 0.8), (-0.7, -0.3, 2.3, 0.62), (0.7, -0.2, 2.6, 0.62)] {
        o.push(tongue(cfg, fire + v(x, y, 0.5), v(0.35 - 0.4 * x, 0.15, 0.0), h, r));
    }
    o.extend(coffee_pot(cfg, &Local::new(up(0.6, -13.4, 0.5), rot(0.0, 0.0, 40.0), 0.82)));
    for (x, y) in [(-1.4, -14.6), (1.6, -15.4)] {
        o.extend(cup(&Local::new(up(x, y, 0.5), M3::ID, 0.85)));
    }
    for (x, y, t) in [(-4.4, -13.4, 20.0), (9.4, -11.2, 46.0)] {
        o.extend(cushion(&Local::new(up(x, y, 0.35), rot(0.0, 0.0, t), 1.0), 1.4));
    }
    for (k, z) in [(0.0, 1.4), (2.9, 1.4), (1.45, 3.7)] {
        // side by side, along the wall
        let c = up(-10.4 - 0.62 * k, -7.6 + 0.78 * k, z);
        let d = v(0.78, 0.62, 0.0) * 2.3;
        o.extend(carpet_roll(c - d, c + d, 1.4));
    }
    o.extend(amphora(cfg, &Local::new(up(-13.2, 2.4, 0.3), rot(0.0, 0.0, 70.0), 0.92)));
    o.extend(amphora(cfg, &Local::new(up(-12.0, 6.4, 0.3), rot(0.0, 0.0, 20.0), 0.78)));
    o
}

/// Chain of gifts round the neck, medallions in front.
fn chain(cfg: &Cfg) -> Vec<Op> {
    // the neck at its narrowest under the jaw; its line from `ancient_pose`
    let (c, axis) = (up(0.0, -2.9, 30.4), v(0.0, -2.6, 4.2).unit());
    let side = v(1.0, 0.0, 0.0);
    let front = side.cross(axis); // -y and down
    let r = 2.3;
    let mut o = vec![add(hoop(c, axis, r, cfg.r_haft(0.42)), 0.08)];
    for i in 0..5 {
        let a = (-72.0 + 36.0 * i as f64).to_radians();
        let n = front * a.cos() + side * a.sin();
        let p: V3 = c + n * (r + 0.2) - axis * 0.95;
        let k = if i == 2 { 0.95 } else { 0.72 };
        o.push(add(Disc { a: p - n * 0.6, b: p + n * 0.32, ra: k, rb: k, ease: 0.1 }, 0.06));
        o.push(add(Sphere(p + n * 0.35, 0.4 * k), 0.05));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = guests(cfg);
    // the tail lies over the tower, so the doorway is cut below it
    scene.push(bricks());
    scene.extend(door());
    let mut pose = ancient_pose();
    pose.head.1 = [30.0, 14.0];
    pose.head.2 = 18.0;
    pose.holes = vec![];
    dragon(cfg, Color::Brass, 10352, &pose, Style::Earth, &scene, &chain(cfg))
}
