//! What the baseline figures hold (`dnd-minis/src/props.py`). The origin is the middle of the grip, z runs along the haft or
//! blade to the working end, edges lie at +-x. A shield faces -y, its top is up. `least` keeps thin parts printable.
use super::baseline::SIDES;
use super::humanoid::least;
use super::node::*;
use crate::Cfg;
use crate::geom::{UP, V3, linspace, v};
use crate::rng::Rng;
use std::f64::consts::PI;

/// A thing with the radius of its grip.
pub type Item = (Node, f64);

const fn z(z: f64) -> V3 {
    v(0.0, 0.0, z)
}

/// Point at angle a and radius r.
fn round(r: f64, a: f64, z: f64) -> V3 {
    v(r * a.cos(), r * a.sin(), z)
}

fn hafted(mut p: Vec<Node>, more: impl IntoIterator<Item = Node>, k: f64) -> Node {
    p.extend(more);
    join(p, k)
}

/// Outline of a lightning bolt h high, from its foot at (dx, dz) up.
pub fn bolt(h: f64, w: f64, dx: f64, dz: f64) -> [[f64; 2]; 7] {
    let s = h / 10.0;
    let p = [[0.4, 0.0], [w * 0.55, 4.6], [w * 0.12, 4.9], [w * 0.62, 10.0], [-w * 0.35, 4.3], [w * 0.05, 4.0], [-w * 0.35, 0.8]];
    p.map(|[x, y]| [x + dx, y * s + dz])
}

/// Grip bound with leather between two points of an item.
pub fn bound(a: V3, b: V3, r: f64, pitch: f64) -> Node {
    capsule(a, b, r, r).relief(0.1, wrap(a, b, pitch, 0.1))
}

/// Wooden haft along z, with a leather grip from the first to the second height of `grip`.
fn haft(cfg: &Cfg, z0: f64, z1: f64, r: f64, grip: Option<[f64; 2]>, grain: bool) -> Node {
    let r = least(cfg, r, 0.5);
    let mut h = capsule(z(z0), z(z1), r, r);
    if grain {
        h = h.relief(0.04, wood(z(z0), z(z1), 0.04));
    }
    match grip {
        Some([a, b]) => join(vec![h, bound(z(a), z(b), r + 0.06, 0.42)], 0.0),
        None => h,
    }
}

pub fn rivet(cfg: &Cfg, p: V3, r: f64) -> Node {
    sphere(p, least(cfg, r, 0.17))
}

/// Cross guard w wide at the height zg, its ends `curl` higher.
fn guard(w: f64, zg: f64, curl: f64) -> Node {
    let end = |s: f64| v(s * w / 2.0, 0.0, zg + curl);
    let bar = join(vec![capsule(end(-1.0), z(zg), 0.3, 0.32), capsule(z(zg), end(1.0), 0.32, 0.3)], 0.0);
    let middle = block(z(zg + 0.05), v(0.45, 0.55 / 2.0 + 0.08, 0.38), 0.12);
    join(vec![bar, middle, sphere(end(-1.0), 0.36), sphere(end(1.0), 0.36)], 0.12)
}

/// Straight swords: length of the blade and half that of the grip.
#[derive(Clone, Copy, PartialEq)]
pub enum Blade {
    Sword,
    Longsword,
    Dagger,
}

pub fn sword(cfg: &Cfg, kind: Blade) -> Item {
    let small = kind == Blade::Dagger;
    let (l, g) = match kind {
        Blade::Sword => (11.0, 1.3),
        Blade::Longsword => (13.0, 1.7),
        Blade::Dagger => (5.0, 0.8),
    };
    let zp = -g - 0.45;
    let y = |y: f64| v(0.0, y, zp);
    let boss = join(vec![sphere(y(-0.3), 0.32), sphere(y(0.3), 0.32)], 0.0);
    let disk = cylinder(y(-0.3), y(0.3), if small { 0.55 } else { 0.72 }, 0.15);
    let pommel = join(vec![disk, boss, capsule(z(zp + 0.2), z(zp + 0.8), 0.32, 0.4)], 0.1);

    let z0 = g + 0.3;
    let tip = if small { 1.4 } else { 2.0 };
    let w0 = if small { 1.2 } else { 1.5 } / 2.0;
    let w1 = w0 * 0.78;
    let t = 0.62_f64.max(cfg.min_feature() * 1.15); // items are scaled down to 0.9
    let outline = [[-w0, z0], [w0, z0], [w1, z0 + l - tip], [0.0, z0 + l], [-w1, z0 + l - tip]];
    let mut blade = plate(&outline, t, 0.0, (t / 2.6).min(0.22));
    if l > 6.0 {
        let fuller = |s: f64| {
            let y = s * (t / 2.0 + 0.13);
            capsule(v(0.0, y, z0 + 0.4), v(0.0, y, z0 + l * 0.62), 0.22, 0.16)
        };
        blade = blade.minus(SIDES.map(fuller).into(), 0.0);
    }
    let grip = haft(cfg, -g, g, 0.45, Some([-g + 0.1, g - 0.1]), false);
    (join(vec![grip, pommel, guard(if small { 2.5 } else { 3.9 }, g + 0.15, 0.35), blade], 0.06), 0.45)
}

pub fn scimitar(cfg: &Cfg) -> Item {
    let outline = [[-0.7, 0.0], [0.75, 0.0], [1.25, 4.0], [1.1, 7.5], [0.3, 10.3], [-0.3, 10.6], [0.05, 7.6], [-0.05, 4.0]];
    let blade = plate(&outline.map(|[x, y]| [x, y + 1.8]), 0.62_f64.max(cfg.min_feature() * 0.9), 0.0, 0.22);
    let pommel = join(vec![sphere(z(-1.75), 0.6), capsule(z(-1.6), v(0.5, 0.0, -2.1), 0.4, 0.25)], 0.0);
    let grip = haft(cfg, -1.3, 1.3, 0.45, Some([-1.2, 1.2]), false);
    (join(vec![grip, guard(3.0, 1.45, -0.3), pommel, blade], 0.06), 0.45)
}

/// War hammer with a bolt on both cheeks of its face.
pub fn warhammer(cfg: &Cfg) -> Item {
    let h = 11.0;
    let mut p = vec![
        haft(cfg, -3.2, h, 0.52, Some([-2.4, 1.6]), true),
        capsule(z(-3.5), z(-3.0), 0.75, 0.6),
        block(z(h), v(0.78, 0.78, 1.25), 0.15),
        block(v(1.55, 0.0, h), v(1.05, 0.95, 0.95), 0.18),
        block(v(2.55, 0.0, h), v(0.15, 1.08, 1.08), 0.1),
        tube(&[v(-0.6, 0.0, h), v(-2.0, 0.0, h - 0.2), v(-3.4, 0.0, h - 0.8)], &[0.72, 0.42, 0.13], 4),
        capsule(z(h + 1.1), z(h + 3.0), 0.55, 0.14),
    ];
    p.extend(SIDES.map(|s| block(v(0.0, s * 0.62, h - 2.0), v(0.32, 0.12, 1.1), 0.05)));
    p.extend(SIDES.into_iter().flat_map(|s| [h - 0.6, h + 0.6].map(|z| rivet(cfg, v(0.0, s * 0.8, z), 0.17))));
    p.push(plate(&bolt(1.7, 1.1, 1.55, h - 0.85), 2.2, 0.0, 0.04));
    (join(p, 0.05), 0.52)
}

pub fn smith_hammer(cfg: &Cfg) -> Item {
    let p = vec![
        haft(cfg, -1.8, 5.8, 0.48, Some([-1.6, 0.8]), true),
        block(v(0.4, 0.0, 6.0), v(1.7, 0.7, 0.7), 0.12),
        capsule(v(-1.2, 0.0, 6.0), v(-2.0, 0.0, 6.0), 0.65, 0.35),
    ];
    (join(p, 0.05), 0.48)
}

pub fn mace(cfg: &Cfg) -> Item {
    let p = vec![
        haft(cfg, -2.4, 7.0, 0.55, Some([-2.2, 1.2]), false),
        sphere(z(7.6), 1.15),
        sphere(z(-2.6), 0.7),
        capsule(z(8.6), z(9.6), 0.5, 0.15),
    ];
    let flange = |i: i32| {
        let blade = plate(&[[0.0, -1.3], [1.65, -0.5], [1.65, 0.7], [0.0, 1.5]], 0.66, 0.0, 0.1);
        blade.placed(turn(UP, 60.0 * f64::from(i)), z(7.6))
    };
    (hafted(p, (0..6).map(flange), 0.08), 0.55)
}

/// Axe; the great axe has two blades.
pub fn axe(cfg: &Cfg, great: bool) -> Item {
    let (l, w, foot) = if great { (15.0, 1.3, -7.0) } else { (9.0, 1.0, -3.0) };
    let outline = [[0.2, -w], [2.2 * w, -2.7 * w], [3.5 * w, -1.1 * w], [3.6 * w, 0.3], [3.5 * w, 1.7 * w], [2.2 * w, 2.9 * w], [
        0.2,
        1.1 * w,
    ]];
    let mut blade = plate(&outline.map(|[x, y]| [x, y + l - 1.0]), 0.72, 0.0, 0.2);
    if great {
        blade = join(vec![blade.clone(), blade.mirrored()], 0.0);
    }
    let grip = if great { [foot + 0.5, foot + 4.0] } else { [-2.5, 1.0] };
    let p = vec![
        haft(cfg, foot, l + 0.9, 0.6, Some(grip), true),
        blade,
        cylinder(z(l - 2.1), z(l + 0.3), 0.85, 0.15),
        rivet(cfg, v(0.0, -0.86, l - 1.4), 0.17),
        rivet(cfg, v(0.0, 0.86, l - 1.4), 0.17),
    ];
    (join(p, 0.06), 0.6)
}

/// Great club with knots and grain.
pub fn great_club() -> Item {
    let (l, r) = (15.0, 2.5);
    let mut p = vec![capsule(z(-2.0), z(l), 1.0, r)];
    p.extend([(0.3, 0.8), (2.4, 0.62), (4.4, 0.9), (1.4, 0.95)].map(|(a, f)| sphere(round(r * 0.8, a, l * f), r * 0.35)));
    let grain = wood(V3::default(), z(l), 0.06);
    (join(p, 0.5).relief(0.2, move |p| grain(p) + 0.15 * fractal(p * 0.8, 3, 0)), 1.0)
}

/// Knots on a staff that reaches `ground` below the hand and `top` above it.
fn knots(ground: f64, top: f64) -> [Node; 2] {
    [-ground * 0.4, top * 0.35].map(|z| ellipsoid(v(0.55, 0.0, z), v(0.25, 0.3, 0.45)))
}

/// Three prongs that hold a stone at the head of a staff.
fn prongs(rows: [(f64, f64); 3], r: [f64; 3]) -> [Node; 3] {
    [0.0, 2.1, 4.2].map(|a| tube(&rows.map(|(out, z)| round(out, a, z)), &r, 4))
}

/// Wizard's staff with a crystal, standing on the ground.
pub fn staff(cfg: &Cfg, ground: f64) -> Item {
    let top = 14.0;
    let crystal = turned(&[[0.0, -1.0], [0.72, 0.0], [0.5, 1.2], [0.0, 2.0]], z(top + 1.2));
    let mut p = vec![haft(cfg, -ground, top, 0.62, None, true), crystal, torus(z(top - 0.5), 0.62, 0.22, UP)];
    p.extend(prongs([(0.45, top - 0.3), (0.95, top + 0.9), (0.55, top + 2.1)], [0.34, 0.3, 0.2]));
    (hafted(p, knots(ground, top), 0.1), 0.62)
}

pub fn crook(cfg: &Cfg, ground: f64) -> Item {
    let top = 13.0;
    let y = |y: f64, z: f64| v(0.0, y, top + z);
    let hook = [y(0.0, -0.2), y(-0.7, 1.9), y(-2.3, 2.6), y(-3.4, 1.6), y(-3.0, 0.6)];
    let p = vec![haft(cfg, -ground, top, 0.62, None, true), tube(&hook, &[0.62, 0.62, 0.6, 0.55, 0.45], 6)];
    (hafted(p, knots(ground, top), 0.15), 0.62)
}

/// Gnarled staff with leaves round a gem in a cage of twigs.
pub fn druid_staff(ground: f64) -> Item {
    let (foot, top) = (-ground, 13.0);
    let line = [z(foot), v(0.25, 0.1, foot * 0.5), z(0.0), v(0.3, -0.2, top * 0.5), z(top)];
    let grain = wood(z(foot), z(top), 0.06);
    let pole = tube(&line, &[0.7, 0.62, 0.6, 0.62, 0.72], 6).relief(0.18, move |p| grain(p) + 0.12 * fractal(p * 1.2, 2, 4));
    let leaves = [(0.3, 0.6), (2.1, 1.2), (4.0, 0.9), (5.3, 1.8), (1.2, 2.2)].map(|(a, z): (f64, f64)| {
        let m = turn(UP, a.to_degrees()) * turn(v(1.0, 0.0, 0.0), -55.0);
        ellipsoid_on(round(0.9, a, top + z), v(0.55, 0.16, 1.0), m)
    });
    let mut p = vec![pole, ellipsoid(z(top + 1.4), v(0.75, 0.75, 1.0))];
    p.extend(leaves);
    p.extend(prongs([(0.5, top - 0.2), (1.0, top + 1.2), (0.3, top + 2.6)], [0.3; 3]));
    (join(p, 0.12), 0.62)
}

/// Where the haft of a spear ends.
const TOP: f64 = 16.0;

pub fn spear(cfg: &Cfg, ground: f64) -> Item {
    let leaf = [[0.0, 0.0], [0.95, 1.5], [0.7, 3.0], [0.0, 4.6], [-0.7, 3.0], [-0.95, 1.5]].map(|[x, z]| [x, TOP + z]);
    let p = vec![
        haft(cfg, -ground, TOP, 0.55, None, true),
        plate(&leaf, 0.6, 0.0, 0.2),
        capsule(z(TOP + 0.6), z(TOP + 3.8), 0.32, 0.12),
        capsule(z(TOP - 1.2), z(TOP + 0.4), 0.68, 0.5),
    ];
    (join(p, 0.08), 0.55)
}

pub fn halberd(cfg: &Cfg, ground: f64) -> Item {
    let blade = [[0.3, -1.6], [3.2, -2.5], [3.5, 0.3], [3.3, 1.9], [0.3, 1.0]].map(|[x, z]| [x, TOP + z]);
    let hook = [[-0.3, -0.6], [-2.6, -0.2], [-2.2, 0.4], [-0.3, 0.6]].map(|[x, z]| [x, TOP + z]);
    let p = vec![
        haft(cfg, -ground, TOP + 2.0, 0.55, None, true),
        plate(&blade, 0.7, 0.0, 0.2),
        plate(&hook, 0.6, 0.0, 0.18),
        capsule(z(TOP + 2.0), z(TOP + 4.6), 0.5, 0.14),
    ];
    (join(p, 0.08), 0.55)
}

pub fn pitchfork(cfg: &Cfg, ground: f64) -> Item {
    let p = vec![
        haft(cfg, -ground, TOP, 0.55, None, true),
        capsule(v(-1.7, 0.0, TOP), v(1.7, 0.0, TOP), 0.42, 0.42),
    ];
    let tine = |x: f64| {
        let line = [v(x, 0.0, TOP), v(x * 1.05, -0.2, TOP + 2.0), v(x * 1.05, -0.5, TOP + 3.9)];
        tube(&line, &[0.4, 0.34, 0.2], 4)
    };
    (hafted(p, [-1.6, 0.0, 1.6].map(tine), 0.12), 0.55)
}

/// Bow, upright. Its tips and string are thick enough for the small archers.
pub fn bow(cfg: &Cfg) -> Item {
    let limb: Vec<V3> = linspace(-1.0, 1.0, 9).map(|t| v(0.0, 2.0 - 2.0 * (1.0 - t * t) + 0.5 * t.powi(4), 8.5 * t)).collect();
    let r = least(cfg, 0.4, 0.3);
    let p = vec![
        tube_by(&limb, 6, |t| least(cfg, 0.62 - 0.22 * (2.0 * t - 1.0).abs(), 0.45)),
        bound(z(-1.2), z(1.2), 0.72, 0.4),
        capsule(limb[0], limb[8], r, r), // string
        sphere(limb[0], 0.45),
        sphere(limb[8], 0.45),
    ];
    (join(p, 0.1), 0.72)
}

pub fn crossbow(cfg: &Cfg) -> Item {
    let r = least(cfg, 0.3, 0.3);
    let y = |y: f64, z: f64| v(0.0, y, z);
    let prod = [v(-4.0, -4.6, 0.0), v(-2.0, -5.7, 0.0), v(0.0, -6.1, 0.0), v(2.0, -5.7, 0.0), v(4.0, -4.6, 0.0)];
    let p = vec![
        block(y(-2.5, 0.0), v(0.62, 3.6, 0.66), 0.25),
        block(y(1.0, -0.4), v(0.7, 1.0, 0.95), 0.3),
        tube_by(&prod, 6, |_| 0.52),
        bent_rod(&[prod[0], y(-1.6, 0.3), prod[4]], &[r; 3]), // string
        torus(y(-6.6, 0.0), 0.65, 0.22, UP),
        capsule(y(-1.6, 0.75), y(-6.6, 0.75), 0.3, 0.3),
        capsule(y(-6.6, 0.75), y(-7.3, 0.75), 0.42, 0.08),
        capsule(y(-0.4, -0.6), y(0.0, -1.4), 0.28, 0.22),
    ];
    (join(p, 0.12), 0.62)
}

pub fn round_shield(cfg: &Cfg) -> Node {
    let r = 4.6;
    let y = |y: f64| v(0.0, y, 0.0);
    let ring = |r: f64, y: f64, n: usize, size: f64| {
        (0..n).map(move |i| {
            let (sin, cos) = (2.0 * PI * i as f64 / n as f64).sin_cos();
            rivet(cfg, v(r * cos, y, r * sin), size)
        })
    };
    let seams = (0..).map(|i| -r + 1.15 + f64::from(i) * 1.15).take_while(|x| *x < r - 1.0);
    let seams = seams.map(|x| block(v(x, -0.52, 0.0), v(0.07, 0.12, r), 0.0)).collect();
    let disk = cylinder(y(-0.45), y(0.45), r - 0.2, 0.1).minus(seams, 0.0);
    let p = vec![
        disk.relief(0.04, wood(z(-r), z(r), 0.04)),
        torus(y(-0.1), r - 0.25, 0.36, v(0.0, 1.0, 0.0)),
        cylinder(y(-0.45), y(-0.3), 1.6, 0.06),
        sphere(y(0.2), 1.35).and(plane(y(-0.3), v(0.0, 1.0, 0.0))), // boss
    ];
    hafted(p, ring(r - 0.9, -0.42, 14, 0.17).chain(ring(1.25, -0.5, 6, 0.14)), 0.05)
}

/// Pointed shield, curved, with a cross or with a bolt under storm clouds.
pub fn heater_shield(cfg: &Cfg, storm: bool) -> Node {
    let outline = [[-4.2, 4.8], [4.2, 4.8], [4.2, 0.5], [3.4, -2.2], [1.8, -4.4], [0.0, -5.9], [-1.8, -4.4], [-3.4, -2.2], [-4.2, 0.5]];
    let inner = outline.map(|[x, y]| [x * 0.86, y * 0.86 + 0.25]);
    // The cutter is much thicker than the rim: with only a little more, FDM leaves a skin over the hole (#86).
    let rim = plate(&outline, 1.25, 0.0, 0.2).minus(vec![plate(&inner, 4.0, 0.0, 0.0)], 0.0);
    let mut p = vec![plate(&outline, cfg.pick(0.8, 1.15), 0.0, 0.18), rim.moved(v(0.0, -0.12, 0.0))];
    let corner = |i: usize| v(outline[i % 9][0], 0.0, outline[i % 9][1]);
    let ends: Vec<f64> = (0..9)
        .scan(0.0, |sum, i| {
            *sum += (corner(i + 1) - corner(i)).len();
            Some(*sum)
        })
        .collect();
    for i in 0..22 {
        let t = ends[8] * f64::from(i) / 22.0;
        let side = ends.partition_point(|e| *e < t);
        let l = (corner(side + 1) - corner(side)).len();
        let q = corner(side).lerp(corner(side + 1), (t - (ends[side] - l)) / l);
        let c = z(0.25);
        p.push(rivet(cfg, (c + (q - c) * 0.93) - v(0.0, 0.72, 0.0), 0.17));
    }
    if storm {
        p.push(plate(&bolt(6.4, 3.4, -0.25, -4.3), 0.5, -0.55, 0.08));
        let puffs = [(-2.4, 2.9, 0.85), (-1.3, 3.4, 1.0), (0.0, 3.55, 1.1), (1.3, 3.4, 1.0), (2.4, 2.9, 0.85), (-1.8, 2.5, 0.7), (
            1.8, 2.5, 0.7,
        )];
        p.push(join(puffs.map(|(x, z, r)| cylinder(v(x, -0.7, z), v(x, -0.35, z), r, 0.1)).into(), 0.25));
    } else {
        p.push(block(v(0.0, -0.55, 0.3), v(0.38, 0.22, 4.2), 0.08));
        p.push(block(v(0.0, -0.55, 1.8), v(3.0, 0.22, 0.38), 0.08));
    }
    join(p, 0.05).bent(0.6, |p| p - v(0.0, 0.03 * p[0] * p[0], 0.0))
}

/// Round medallion with a bolt, radius r, on a chain of this length.
pub fn holy_symbol(cfg: &Cfg, r: f64, chain: f64) -> Node {
    let y = v(0.0, 1.0, 0.0);
    let (t, link) = (least(cfg, 0.34, 0.3), least(cfg, 0.3, 0.3));
    let mut p = vec![
        torus(V3::default(), r, t, y),
        cylinder(y * -t, y * t, r, 0.08),
        plate(&bolt(2.0 * r * 0.9, 1.1 * r, -0.05 * r, -0.9 * r), 2.0 * link + 0.3, 0.0, 0.08),
        torus(z(r + 0.45), 0.36, link, v(1.0, 0.0, 0.0)),
    ];
    for i in 0..(chain / 0.62) as i32 {
        let axis = if i % 2 == 0 { v(1.0, 0.0, 0.0) } else { y };
        p.push(torus(z(r + 1.05 + f64::from(i) * 0.62), 0.42, link, axis));
    }
    join(p, 0.03)
}

/// Forked lightning that rises from the origin into a small cloud.
pub fn lightning(cfg: &Cfg, height: f64) -> Node {
    let mut rng = Rng::new(2);
    let mut main = vec![V3::default()];
    for (i, z) in linspace(0.0, height, 8).skip(1).enumerate() {
        let x = if i % 2 == 0 { 1.0 } else { -1.0 } * rng.uniform(0.5, 1.0);
        main.push(v(x, rng.uniform(-0.4, 0.4), z));
    }
    let r = least(cfg, 0.7, 0.6);
    let mut rs = [r; 8];
    rs[0] = r * 1.15;
    let mut p = vec![bent_rod(&main, &rs)];
    for (at, s) in [(2, 1.0), (4, -1.0)] {
        let a = main[at];
        let fork = [a, a + v(s * 1.6, -0.4, 1.0), a + v(s * 2.0, 0.3, 2.4), a + v(s * 3.0, 0.0, 3.0)];
        p.push(bent_rod(&fork, &[0.95, 0.9, 0.88, 0.86].map(|k| r * k)));
    }
    let top = main[7];
    let puffs = [
        (0.0, 0.0, 0.6, 1.3),
        (1.5, 0.2, 0.9, 1.1),
        (-1.4, -0.2, 0.9, 1.1),
        (0.4, 0.4, 1.8, 0.9),
        (-0.6, -0.3, 1.6, 0.9),
        (2.6, 0.0, 0.4, 0.7),
        (-2.5, 0.2, 0.5, 0.7),
    ];
    let cloud = join(puffs.map(|(x, y, z, r)| ellipsoid(top + v(x, y, z), v(r, r * 0.8, r * 0.7))).into(), 0.6);
    let curl: Vec<V3> = linspace(0.0, 4.5, 9).map(|a| top + v(2.6 * a.cos(), 1.6 * a.sin() * 0.4, 1.2 + 0.25 * a)).collect();
    let cloud = join(vec![cloud, tube_by(&curl, 6, |_| 0.4)], 0.3);
    p.push(cloud.relief(0.25, |p| 0.25 * fractal(p * 1.4, 2, 8)));
    join(p, 0.15)
}

pub fn orb() -> Item {
    let swirl = |p: V3| 0.12 * (6.0 * p[1].atan2(p[0]) + 3.0 * p[2]).sin();
    (sphere(z(1.9), 1.6).relief(0.12, swirl), 0.5)
}

pub fn wand() -> Item {
    let p = vec![
        capsule(z(-1.0), z(5.4), 0.42, 0.3).relief(0.03, wood(z(-1.0), z(5.4), 0.03)),
        torus(z(1.4), 0.4, 0.14, UP),
        torus(z(1.8), 0.4, 0.14, UP),
        sphere(z(5.6), 0.5),
        sphere(z(-1.1), 0.5),
    ];
    (join(p, 0.06), 0.42)
}

/// Closed book with bands and a clasp.
pub fn book() -> Node {
    let o = V3::default();
    let mut p = vec![
        block(o, v(1.85, 0.75, 2.35), 0.15).minus(vec![block(v(1.0, 0.0, 0.0), v(1.0, 0.55, 2.22), 0.0)], 0.0),
        block(v(0.12, 0.0, 0.0), v(1.72, 0.6, 2.2), 0.05).relief(0.04, |p| 0.04 * (p[1] * 40.0).sin()), // pages
        block(v(1.85, 0.0, 0.0), v(0.18, 0.9, 0.3), 0.06),
    ];
    p.extend([-1.4, 0.0, 1.4].map(|z| block(v(-1.82, 0.0, z), v(0.12, 0.82, 0.16), 0.05)));
    p.extend(SIDES.map(|s| block(v(1.6, 0.0, s * 2.15), v(0.32, 0.8, 0.3), 0.06)));
    join(p, 0.03)
}

/// Lute. On FDM the flat bowl is the soundboard and one band stands for the strings (#511).
pub fn lute(cfg: &Cfg) -> Node {
    let y = |y: f64, z: f64| v(0.0, y, z);
    let bowl = ellipsoid(V3::default(), v(2.6, 1.5, 3.1)).and(plane(y(-0.2, 0.0), y(-1.0, 0.0)));
    let hole = vec![cylinder(y(-0.6, 0.6), y(0.1, 0.6), 0.65, 0.0)];
    let mut strings = Vec::new();
    let body = if cfg.fdm {
        strings.push(block(y(-0.3, 4.4), v(0.45, 0.22, 3.0), 0.1));
        bowl.minus(hole, 0.0)
    } else {
        strings.extend([-0.25, 0.0, 0.25].map(|x| capsule(v(x, -0.45, -1.2), v(x, -0.42, 7.4), 0.12, 0.12)));
        join(vec![bowl, ellipsoid(y(-0.2, 0.0), v(2.6, 0.18, 3.1))], 0.0).minus(hole, 0.0)
    };
    let p = vec![
        body,
        block(y(-0.05, 5.0), v(0.5, 0.35, 2.6), 0.12),
        block_on(y(0.35, 8.1), v(0.55, 0.3, 0.75), turn(v(1.0, 0.0, 0.0), 25.0), 0.1),
        block(y(-0.35, -1.3), v(0.9, 0.15, 0.15), 0.05),
    ];
    hafted(p, strings, 0.05)
}

pub fn torch(cfg: &Cfg) -> Item {
    let tongue = |(i, a): (usize, f64)| {
        tube(&[z(5.4), round(0.6, a, 6.6), round(0.3, a + 1.0, 7.8 + 0.4 * i as f64)], &[0.75, 0.5, 0.15], 4)
    };
    let flame = join([0.0, 2.1, 4.2].into_iter().enumerate().map(tongue).collect(), 0.3);
    let head = capsule(z(3.8), z(5.4), 0.9, 1.0).relief(0.12, wrap(z(3.8), z(5.4), 0.4, 0.12));
    (join(vec![haft(cfg, -2.5, 4.4, 0.55, None, true), head, flame], 0.1), 0.55)
}

/// Lantern that hangs from the hand by its ring.
pub fn lantern() -> Item {
    let c = z(-2.4);
    let windows = vec![block(c, v(1.1, 0.75, 0.95), 0.0), block(c, v(0.75, 1.1, 0.95), 0.0)];
    let p = vec![
        block(c, v(1.0, 1.0, 1.25), 0.15).minus(windows, 0.0),
        block(c, v(0.8, 0.8, 0.95), 0.0),
        capsule(z(-1.15), z(-0.5), 1.0, 0.35),
        torus(V3::default(), 0.45, 0.16, v(1.0, 0.0, 0.0)),
    ];
    (join(p, 0.05), 0.3)
}

pub fn tankard() -> Item {
    let handle = torus(v(1.5, 0.0, 0.8), 0.8, 0.25, v(0.0, 1.0, 0.0)).and(plane(v(1.1, 0.0, 0.0), v(-1.0, 0.0, 0.0)));
    let p = vec![
        cylinder(z(-0.6), z(2.2), 1.2, 0.15),
        ellipsoid(z(2.2), v(1.15, 1.15, 0.45)).relief(0.15, |p| 0.15 * fractal(p * 2.5, 3, 0)), // foam
        handle,
        torus(z(-0.2), 1.22, 0.12, UP),
        torus(z(1.7), 1.22, 0.12, UP),
    ];
    (join(p, 0.08), 0.6)
}

pub fn purse() -> Item {
    let p = vec![
        ellipsoid(z(-1.6), v(1.3, 1.1, 1.5)).relief(0.1, |p| 0.1 * (p[1].atan2(p[0]) * 7.0).sin().abs()),
        capsule(z(-0.5), z(0.3), 0.55, 0.75),
        torus(z(-0.35), 0.55, 0.15, UP),
    ];
    (join(p, 0.12), 0.4)
}

/// Basket of fruit that hangs from the hand.
pub fn basket(cfg: &Cfg) -> Item {
    let shell = frustum(z(-3.6), z(-1.2), 2.4, 2.8).minus(vec![frustum(z(-2.85), z(-1.0), 1.6, 2.0)], 0.0);
    let weave = |p: V3| if (p[1].atan2(p[0]) * 18.0).sin() * (p[2] * 8.0).sin() > 0.0 { 0.12 } else { 0.0 };
    let handle = torus(z(-1.2), 2.5, least(cfg, 0.34, 0.3), v(1.0, 0.0, 0.0)).and(plane(z(-1.3), -UP));
    let fruit = [(-0.8, 0.3), (0.7, -0.4), (0.1, 0.8)].map(|(x, y)| sphere(v(x, y, -1.4), 0.75));
    (hafted(vec![shell.relief(0.12, weave), handle], fruit, 0.05), 0.3)
}

/// Tray with a goblet.
pub fn tray(cfg: &Cfg) -> Item {
    let r = least(cfg, 0.3, 0.3);
    let cup = |z: f64| v(0.6, -1.4, z);
    let goblet =
        vec![frustum(cup(1.0), cup(1.4), 0.3, 0.15), capsule(cup(1.4), cup(2.6), r, r), frustum(cup(2.5), cup(3.3), 0.25, 0.65)];
    let y = |z: f64| v(0.0, -1.2, z);
    let p = vec![cylinder(y(0.35), y(1.05), 2.8, 0.15), torus(y(0.95), 2.7, 0.15, UP), join(goblet, 0.0)];
    (join(p, 0.05), 0.3)
}

pub fn sickle(cfg: &Cfg) -> Item {
    let line = [z(2.4), v(1.5, 0.0, 4.2), v(1.1, 0.0, 6.0), v(-0.7, 0.0, 6.5)];
    let blade = tube(&line, &[0.55, 0.5, 0.38, 0.2], 6).and(block(v(0.4, 0.0, 4.4), v(2.5, 0.3, 3.0), 0.0));
    (join(vec![haft(cfg, -2.0, 2.4, 0.48, Some([-1.8, 2.0]), true), blade], 0.08), 0.48)
}
