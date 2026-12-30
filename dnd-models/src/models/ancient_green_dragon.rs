//! Ancient Green Dragon (#1039), Gargantuan, on the 50 mm base: `kits::great_dragon` with the green dragon's head. It sits on the broken trunk
//! of a giant tree, its tail wound round it, over a hollow full of skulls. Arrows of the elves who lived here are in its shoulder.
use crate::bases::Style;
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::bones::plain_skull;
use crate::kits::dragon_heads::Color;
use crate::kits::foliage::bowed_leaf;
use crate::kits::folk::{boulder, curve, hoop, Local};
use crate::kits::fungi::{bracket, toadstool};
use crate::kits::garb::quiver_ops;
use crate::kits::great_dragon::{ancient_pose, build as dragon, on_tower, up, TOWER};
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

/// The trunk in the place of the tower: deep bark in plates, knots, roots at the front and the right, where the tail does not lie on
/// the ground, and a broken edge behind the hips.
fn trunk() -> Vec<Op> {
    let [r0, top] = TOWER;
    let zero = up(0.0, 0.0, 0.0)[2];
    let (big, fine) = (Noise3::new(3.0, 10491), Noise3::new(0.8, 10492));
    let wood = move |p: V3| {
        let (r, z) = (p[0].hypot(p[1]), p[2] - zero);
        let w = p[0].atan2(-p[1]);
        // ridges that wander, broken by cross cracks
        let wind = 23.0 * w + 1.4 * (0.55 * z + 2.0 * w).sin() + 1.2 * big.at(p);
        let ridge = 0.3 * (1.0 - (0.5 * wind).sin().powi(4) * 2.0);
        let cross = 0.12 * (3.1 * z + 2.6 * (0.5 * wind / 3.14).floor()).sin().powi(5);
        let front = ((w + 0.5).cos() * 0.8 + 0.4).clamp(0.0, 1.0);
        let root = 2.2 * front * (-(z.max(0.0)) / 1.5).exp() * (0.5 + 0.5 * (7.0 * w + 2.4).cos()).powi(2);
        let edge = r0 + 0.06 * (top - z) + ridge + cross + root + 0.08 * fine.at(p);
        let broken = if w.abs() > 2.0 { 0.7 + 0.7 * (13.0 * w).sin() } else { 0.0 };
        (0.65 * (r - edge)).max(0.8 * (z - top + broken))
    };
    let e = r0 + 3.7;
    vec![add(Func(wood, up(-e, -e, -0.6), up(e, e, top + 0.2)), 0.0)]
}

/// Hollow at the front with a thick, healed lip. Skulls lie in it and in front of it. The tail passes over it at 5.5.
fn hollow(cfg: &Cfg) -> Vec<Op> {
    let l = Local(on_tower(-4.0, 0.0, 0.0), rot(0.0, 0.0, -4.0), 1.0);
    let lip: Vec<[f64; 3]> = [(-2.1, -0.2), (-2.05, 1.5), (-1.5, 3.4), (0.0, 4.8), (1.4, 3.5), (2.0, 1.6), (2.2, -0.2)].map(|(x, z)| [x, -0.15, z]).into();
    let mut o = vec![
        add(l.tube(&lip, &[0.75, 0.65, 0.6, 0.65, 0.6, 0.65, 0.8]), 0.25),
        sub(l.ell([0.0, 0.0, 1.5], [1.55, 3.0, 2.8]), 0.12),
    ];
    for (x, y, z, s, turn) in [(-0.75, 1.0, 0.75, 0.54, -10.0), (0.8, 0.7, 0.75, 0.54, 16.0), (0.0, 1.3, 2.0, 0.52, 2.0), (-0.4, -2.2, 0.75, 0.56, -24.0), (1.9, -3.2, 0.75, 0.54, 30.0), (-2.6, -4.2, 0.75, 0.54, -46.0)] {
        o.extend(plain_skull(cfg, l.p(x, y, z), rot(-10.0, 6.0, turn), s, None));
    }
    o
}

/// On the bark: lianas with leaves, shelves of fungus, the stub of a branch. All of it keeps clear of the tail.
fn growth(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (deg, z, foot) in [(-72.0, 11.4, 6.4), (-98.0, 10.6, 5.6), (34.0, 5.6, 0.2), (54.0, 6.6, 0.4)] {
        let q = |a: f64, t: f64| on_tower(deg + a, 0.4, z + (foot - z) * t);
        let r = cfg.r_haft(0.42);
        o.push(add(curve(&[q(0.0, 0.0), q(5.0, 0.35), q(-3.0, 0.7), q(3.0, 1.0)], &[r]), 0.15));
        for i in 0..6 {
            let t = (i as f64 + 0.4) / 6.0;
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            let e = Ellipsoid(q(2.0 + 6.0 * s, t), v(0.85, cfg.pick(0.38, 0.48), 0.7), rot(0.0, 28.0 * s, deg));
            o.push(add(e, 0.08));
        }
    }
    for (deg, z, w) in [(-34.0, 9.4, 1.9), (-46.0, 10.4, 1.4), (-24.0, 10.6, 1.3), (-38.0, 2.6, 1.5), (68.0, 4.2, 1.8), (76.0, 5.6, 1.4)] {
        let out = on_tower(deg, 1.0, 0.0) - on_tower(deg, 0.0, 0.0);
        o.extend(bracket(on_tower(deg, 0.25, z), out, w, cfg.pick(0.42, 0.5)));
    }
    // stub of a branch with a knothole at its end
    let (a, b) = (on_tower(-86.0, -0.6, 8.4), on_tower(-90.0, 3.2, 10.2));
    let d = (b - a).unit();
    o.push(add(Cone(a, b, 1.3, 1.0), 0.6));
    o.push(add(hoop(b + d * 0.7, d, 0.75, 0.35), 0.1));
    o.push(sub(Sphere(b + d * 1.2, 0.62), 0.08));
    o
}

/// Round the foot: a leaf-shaped shield, a helm, a broken lantern, toadstools in a ring, broad leaves, stones.
fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    // the shield leans on a stone
    let l = Local(up(8.6, -11.0, 2.5), rot(-28.0, 0.0, 34.0), 1.0);
    let t = cfg.pick(0.42, 0.55);
    o.push(add(boulder(up(8.0, -9.4, 0.9), v(1.9, 1.5, 1.8), rot(0.0, 0.0, 34.0), 10493), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([0.62 * s, 0.0, 0.2], [1.25, t, 2.9], rot(0.0, -9.0 * s, 0.0)), 0.1));
        for z in [-0.9, 0.3, 1.5] {
            let r = cfg.r_feature(0.22);
            o.push(add(l.cone([0.0, -t, z - 0.4], [1.2 * s, -0.8 * t, z + 0.5], r, r), 0.06));
        }
    }
    o.push(add(l.cone([0.0, -t, -2.7], [0.0, -t, 2.9], 0.3, 0.26), 0.08));
    // helm with a crest, on its side
    let l = Local(up(-6.6, -13.2, 1.1), rot(-20.0, 34.0, -20.0), 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.2], [1.45, 1.6, 1.75]), 0.05));
    o.push(add(hoop(l.p(0.0, 0.0, -0.4), l.dir(0.0, 0.0, 1.0), 1.5, 0.32), 0.08));
    o.push(add(l.tube(&[[0.0, -1.5, 0.6], [0.0, -0.9, 1.9], [0.0, 0.5, 2.3], [0.0, 2.0, 1.4]], &[0.32, 0.45, 0.5, 0.34]), 0.12));
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell_r([0.6 * s, -1.5, 0.05], [0.42, 0.5, 0.2], rot(0.0, 14.0 * s, 0.0)), 0.04));
    }
    // quiver with arrows left in it, between helm and stone
    o.extend(quiver_ops(cfg, up(2.0, -15.4, 0.85), up(-1.8, -15.8, 1.05), 1.05, 4, 1.0, 10498));
    let h = up(0.0, 0.0, 0.0)[2];
    for (i, &(tall, r)) in [(2.6, 1.3), (1.8, 1.0), (3.0, 1.5), (2.0, 1.1), (2.4, 1.2), (1.7, 1.0)].iter().enumerate() {
        let (s, c) = (TAU * i as f64 / 6.0 + 0.3).sin_cos();
        o.extend(toadstool(cfg, -12.6 + 2.5 * s, -2.2 + 2.9 * c, h, tall, r, (0.25 * s, 0.25 * c)));
    }
    for (x, y, n, ln) in [(-11.6, 6.6, 8, 4.8), (-7.8, 11.6, 7, 4.2), (11.6, -8.6, 6, 2.8), (-11.0, -9.0, 7, 3.2)] {
        let c = up(x, y, 0.0);
        o.push(add(Ellipsoid(c, v(1.0, 1.0, 0.8), M3::ID), 0.2));
        for i in 0..n {
            let a = TAU * i as f64 / n as f64 + 0.37 * x;
            let d = v(a.cos(), a.sin(), 0.8 + 0.6 * (2.3 * i as f64).sin().abs()).unit();
            o.push(add(bowed_leaf(cfg, c + UP * 0.3, d, UP, ln), 0.08));
            o.push(add(Cone(c, c + d * (0.55 * ln), 0.5, cfg.r_feature(0.34)), 0.12));
        }
    }
    for (i, (x, y, r)) in [(-14.6, 3.2, 1.3), (4.6, -14.4, 1.2)].into_iter().enumerate() {
        o.push(add(boulder(up(x, y, 0.4), v(1.2 * r, r, 0.9 * r), rot(0.0, 10.0, 55.0 * i as f64), 10497 + i as u64), 0.1));
    }
    o
}

/// Three arrows in the right shoulder, their feathers still on them.
fn arrows(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.r_haft(0.34);
    let mut o = Vec::new();
    for (a, d, l) in [(up(-3.6, -3.0, 21.8), v(-0.7, -0.7, 0.35), 4.4), (up(-4.0, -1.6, 20.4), v(-0.95, -0.35, 0.3), 4.0), (up(-3.2, -3.6, 23.4), v(-0.5, -0.8, 0.55), 3.8)] {
        let d: V3 = d.unit();
        let e = a + d * l;
        o.push(add(Cone(a - d, e, r, r), 0.12));
        o.push(add(hoop(a + d * 1.0, d, r + 0.22, 0.28), 0.15));
        let x = UP.perp(d).unit();
        let y = d.cross(x);
        for i in 0..3 {
            let (s, c) = (TAU * i as f64 / 3.0).sin_cos();
            let out = x * c + y * s;
            o.push(add(Ellipsoid(e - d * 0.9 + out * 0.45, v(cfg.pick(0.3, 0.42), 0.6, 1.1), M3([d.cross(out), out, d])), 0.05));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = trunk();
    scene.extend(hollow(cfg));
    scene.extend(growth(cfg));
    scene.extend(ground(cfg));
    let mut pose = ancient_pose().look(1.0, 26.0, -8.0, 30.0);
    pose.holes = vec![(-1.0, 1, 0.55, 1.1), (1.0, 0, 0.62, 1.0), (1.0, 2, 0.7, 0.9)];
    dragon(cfg, Color::Green, 10490, &pose, Style::Earth, &scene, &arrows(cfg))
}
