//! Shopkeeper (#1719), Small NPC, 25 mm base: a gnome on a step stool, up on the toes of one boot, stretching for the
//! last jar on the top shelf. His left hand holds the stool's rail, his right hand closes round the jar. Round
//! spectacles, a waistcoat with a cinch and buckle, sleeve garters, a feather duster in the pocket.
//! Base: plank floor, the stocked shelf behind, the step stool with its rail, a crate, a rolled rope.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::human::grip_ops;
use crate::kits::sculpt::*;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const FLOOR: f64 = 0.35;
/// Top of the step stool over the floor.
const STEP: f64 = 1.6;
const ID: M3 = M3::ID;
const SIDES: [f64; 2] = [-1.0, 1.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut o = vec![floor(h, r_top)];
    shelf(cfg, h, &mut o);
    stool(cfg, h, &mut o);
    crate_box(cfg, h, &mut o);
    barrel(cfg, h, &mut o);
    rope(cfg, h, &mut o);
    shopkeeper(cfg, h, &mut o);
    // at 0.01 the smoother FDM figure had 136,562 triangles, below the 150,000 of its size (#2373)
    Ok(finish_within(cfg, DIAM, 0.105, cfg.pick(0.04, 0.125), cfg.pick(0.01, 0.007), &o)?.into())
}

// ---------------------------------------------------------------- base
/// Worn planks with grain, butt joints and nail heads.
fn floor(h: f64, r_top: f64) -> Op {
    let (n1, n2) = (Noise2::new(1.0, 1800), Noise2::new(3.0, 1801));
    let (sn, cs) = 14f64.to_radians().sin_cos();
    ground(h, r_top, 0.9, move |x, y| {
        let (a, b) = (x * cs + y * sn, -x * sn + y * cs + 0.4);
        const W: f64 = 2.7;
        let i = (b / W).floor();
        let b0 = b - (i + 0.5) * W;
        let shift = 4.1 * (i * 2.4).sin();
        let a0 = crate::geom::modulo(a + shift, 11.0) - 5.5;
        let gap = (W / 2.0 - b0.abs()).min(5.5 - a0.abs());
        let level = 0.07 * (i * 5.1).sin() + 0.02 * b0 * (i * 3.3).cos();
        let grain = 0.05 * n1.at(a * 0.35 + i * 7.0, b * 3.2) + 0.03 * (b0 * 9.0 + 1.6 * n2.at(a * 0.6, i * 4.0)).sin();
        let nail = bump((5.5 - a0.abs() - 0.55).hypot(b0.abs() - 0.75), 0.42) * 0.17;
        FLOOR + level + grain + nail - 0.42 * bump(gap, 0.34)
    })
}

/// Shelving against the back: two uprights, three planks, and jars, tins and a bundle of herbs on them. The top plank
/// has the jar the shopkeeper is after, at the front, with its lid.
fn shelf(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let l = Local::new(v(-2.0, 5.8, h), rot(0.0, 0.0, 0.0), 1.0);
    let (ex, ey, top) = (3.8, 1.2, 9.2);
    // uprights and back board
    o.push(add(l.cuboid([0.0, ey - 0.35, top / 2.0], [ex, 0.32, top / 2.0], 0.05), 0.02));
    for s in SIDES {
        o.push(add(l.cuboid([s * (ex - 0.3), 0.0, top / 2.0], [0.32, ey, top / 2.0], 0.06), 0.02));
    }
    // planks, each with a lip at the front
    for z in [0.4, 3.6, 6.8] {
        o.push(add(l.cuboid([0.0, 0.0, z], [ex + 0.2, ey + 0.1, 0.3], 0.05), 0.02));
    }
    // jars on the middle and top planks, the target jar in front of the rest
    let jars: [(f64, f64, f64, f64); 9] = [(-2.9, -0.2, 6.8, 0.85), (-0.9, -0.1, 3.6, 0.8), (-2.6, -0.1, 3.6, 0.7), (0.9, -0.2, 0.4, 0.75), (-2.4, -0.1, 0.4, 0.8), (-0.4, -0.3, 6.8, 0.8), (1.1, -0.1, 6.8, 0.7), (-1.2, -0.2, 0.4, 0.75), (1.0, -0.6, 3.6, 0.6)];
    for (x, y, z, r) in jars {
        let r = r * cfg.pick(1.0, 1.05);
        o.push(add(l.ell([x, y, z + 0.3 + 1.0], [r, r, 1.0]), 0.05));
        o.push(add(l.cone([x, y, z + 2.0], [x, y, z + 2.35], 0.5 * r, 0.42 * r), 0.04));
        o.push(add(l.cone([x, y, z + 2.35], [x, y, z + 2.45], 0.46 * r, 0.46 * r), 0.03)); // lip
    }
    // tins on the planks
    for (x, z) in [(-0.2, 3.9), (1.2, 0.7), (-4.6, 0.7)] {
        o.push(add(l.cuboid([x, -0.2, z + 0.3], [0.5, 0.5, 0.3], 0.1), 0.03));
    }
}

/// Step stool with a rail up one side, its top a little higher than the floor.
fn stool(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let l = Local::new(v(5.4, 1.4, h + FLOOR), rot(0.0, 0.0, 8.0), 1.0);
    let (ex, ey) = (1.2, 1.1);
    o.push(add(l.cuboid([0.0, 0.0, STEP - 0.3], [ex, ey, 0.3], 0.05), 0.02));
    for sx in SIDES {
        for sy in SIDES {
            o.push(add(l.cuboid([sx * (ex - 0.3), sy * (ey - 0.3), (STEP - 0.3) / 2.0], [0.3, 0.3, (STEP - 0.3) / 2.0], 0.05), 0.02));
        }
    }
    // rail: a post at the back-left corner, rising to the hand
    let post = l.p(-ex + 0.2, -ey + 0.2, 0.0);
    let post_top = l.p(-ex + 0.2, -ey + 0.2, 5.4);
    let _ = post;
    o.push(add(Tube::new(&[post_top + v(0.0, 0.0, -4.4), post_top], &[cfg.pick(0.34, 0.5); 2], false), 0.05));
    o.push(add(Sphere(post_top, cfg.pick(0.42, 0.58)), 0.04));
    let _ = cfg;
}

/// Nailed crate: planks between corner posts, a brace on every side.
/// Barrel of salt herring beside the crate: staves swelled round the middle, two iron hoops.
fn barrel(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let c = v(-8.6, 0.4, h + FLOOR);
    o.push(add(Ellipsoid(c + v(0.0, 0.0, 1.6), v(1.45, 1.45, 1.65), ID), 0.05));
    for z in [0.5, 2.7] {
        o.push(add(Ring(c + v(0.0, 0.0, z), UP, 1.42, cfg.pick(0.22, 0.26)), 0.04));
    }
    o.push(sub(Ring(c + v(0.0, 0.0, 3.2), UP, 1.0, cfg.pick(0.1, 0.12)), 0.02)); // bung hole
    o.push(add(Cone(c + v(0.0, 0.0, 3.1), c + v(0.0, 0.0, 3.5), 0.3, 0.28), 0.02));
}

fn crate_box(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let l = Local::new(v(-6.4, -3.6, h), rot(0.0, 0.0, 9.0), 1.0);
    let (ex, ey, top) = (2.9, 2.6, 3.2);
    o.push(add(l.cuboid([0.0, 0.0, top / 2.0], [ex - 0.42, ey - 0.42, top / 2.0 - 0.12], 0.05), 0.0));
    let ph = (top - 0.55) / 2.0;
    for j in 0..2 {
        let z = 0.45 + ph * (j as f64 + 0.5);
        for s in SIDES {
            let warp = 0.05 * (j as f64 * 2.0 + s).sin();
            o.push(add(l.cuboid([0.0, s * (ey - 0.3 + warp), z], [ex - 0.15, 0.3, ph / 2.0 - 0.1], 0.07), 0.02));
            o.push(add(l.cuboid([s * (ex - 0.3 + warp), 0.0, z], [0.3, ey - 0.15, ph / 2.0 - 0.1], 0.07), 0.02));
        }
    }
    for sx in SIDES {
        for sy in SIDES {
            o.push(add(l.cuboid([sx * (ex - 0.42), sy * (ey - 0.42), top / 2.0 - 0.1], [0.5, 0.5, top / 2.0 - 0.1], 0.08), 0.02));
            o.push(add(l.sphere([sx * (ex - 0.42), sy * (ey + 0.1), 1.0], cfg.pick(0.17, 0.24)), 0.03)); // nails
        }
    }
    // lid boards
    for (j, y) in linspace(-ey + 0.72, ey - 0.72, 3).enumerate() {
        let d = 0.04 * (j as f64 * 1.9).cos();
        o.push(add(l.cuboid([0.12 * (j as f64 * 2.3).sin(), y, top - 0.22 + d], [ex + 0.12, 0.7, 0.3], 0.08), 0.02));
    }
    // account book open on the lid, its pages stacked under the cover
    let book = l.cuboid_r([0.3, 0.5, top + 0.2], [1.5, 1.05, 0.22], 0.06, rot(0.0, 0.0, 14.0));
    o.push(add(book, 0.03));
    for (k, dz) in [(-1.0, 0.0), (1.0, 0.0)] {
        o.push(add(l.cuboid_r([0.3 + k * 0.02, 0.5, top + 0.45 + dz], [1.42, 0.98, 0.04], 0.02, rot(0.0, 0.0, 14.0)), 0.02));
    }
    // tins on the lid, an ink pot with a quill beside them
    for (x, y) in [(-1.6, -1.2), (-0.9, -1.4)] {
        o.push(add(l.cuboid([x, y, top + 0.3], [0.45, 0.45, 0.3], 0.1), 0.03));
    }
    o.push(add(l.ell([1.9, -1.3, top + 0.6], [0.5, 0.5, 0.45]), 0.03));
    o.push(add(l.cone([1.9, -1.3, top + 0.9], [2.3, -1.0, top + 2.4], 0.12, 0.08), 0.03));
}

/// A rope coiled on the boards, and the end of it hanging over the crate.
fn rope(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let c = v(4.6, -4.2, h + FLOOR);
    for k in 0..3 {
        let z = 0.22 + 0.42 * k as f64;
        let r = 1.25 - 0.04 * k as f64;
        let p: Vec<V3> = linspace(0.0, TAU, 25).map(|t| c + v(r * t.cos(), r * t.sin(), z + 0.1 * (2.0 * t).sin())).collect();
        o.push(add(Tube::new(&p, &vec![cfg.pick(0.34, 0.4); p.len()], true), 0.05));
    }
    let end: Vec<V3> = linspace(0.0, 1.0, 7).map(|t| c + v(1.2 + 1.4 * t, -0.6 - 1.6 * t, 0.1 + 0.3 * (PI * t).sin())).collect();
    o.push(add(Tube::new(&end, &vec![0.34; end.len()], false), 0.04));
}

// ---------------------------------------------------------------- the shopkeeper
fn legs(cfg: &Cfg, z0: f64, o: &mut Vec<Op>) {
    let at = |x: f64, y: f64, z: f64| v(x, y, z0 + z);
    o.push(add(Ellipsoid(at(0.75, 2.8, 3.55), v(2.25, 2.05, 1.35), ID), 0.4));
    for (hip, knee, ankle, dir, lift) in [
        (at(-0.35, 2.8, 3.3), at(-0.85, 2.25, 1.95), at(-0.95, 2.75, 0.95), v(-0.35, -1.0, 0.0), 0.0),
        (at(1.9, 2.7, 3.3), at(3.6, 2.1, 2.0), at(5.0, 2.0, 2.55), v(0.5, -1.0, 0.0), 25.0),
    ] {
        o.push(add(Union(vec![Box::new(Cone(hip, knee, 1.35, 1.12)), Box::new(Cone(knee, knee + (ankle - knee) * 0.35, 1.12, 0.95))], 0.4), 0.35));
        let d = (ankle - knee).unit();
        o.push(add(Ring(knee + (ankle - knee) * 0.42, d, 0.72, 0.3), 0.08)); // knee band
        o.push(add(Cone(knee + (ankle - knee) * 0.4, ankle, 0.78, 0.6), 0.08));
        if !cfg.fdm {
            for a in [30.0, 200.0, 290.0] {
                let q = basis(d, v(0.0, -1.0, 0.0));
                let e = q.0[0] * f64::to_radians(a).sin() + q.0[1] * f64::to_radians(a).cos();
                let a = hip + (knee - hip) * 0.35;
                o.push(sub(vine(&[a + e * 1.36, knee - (knee - hip) * 0.2 + e * 1.24, knee + e * 1.2], &[0.04, 0.1, 0.04]), 0.2));
            }
        }
        // shoe: sole, upper, turned-up toe, tongue and buckle
        let f = Local::new(v(ankle[0], ankle[1], ankle[2] - 0.55), basis(UP, -dir) * rot(-lift, 0.0, 0.0), 1.0);
        o.push(add(f.ell([0.0, -0.75, 0.05], [0.8, 1.55, 0.62]), 0.15));
        o.push(add(f.ell([0.0, 0.1, 0.25], [0.72, 0.75, 0.7]), 0.15));
        o.push(add(f.vine(&[[0.0, -1.7, 0.0], [0.0, -2.45, 0.15], [0.0, -2.75, 0.65]], &[0.55, 0.4, cfg.pick(0.32, 0.46)]), 0.12));
        o.push(add(f.cuboid([0.0, -0.8, -0.42], [0.74, 1.5, 0.2], 0.1), 0.06));
        o.push(add(f.cuboid([0.0, 0.3, -0.5], [0.6, 0.5, 0.26], 0.08), 0.05));
        o.push(add(f.cuboid_r([0.0, -0.85, 0.62], [0.42, 0.34, 0.16], 0.06, rot(22.0, 0.0, 0.0)), 0.03));
        if !cfg.fdm {
            o.push(sub(f.cuboid_r([0.0, -0.9, 0.8], [0.2, 0.15, 0.15], 0.03, rot(22.0, 0.0, 0.0)), 0.02));
        }
    }
}

fn shopkeeper(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let z0 = h + FLOOR;
    let at = |x: f64, y: f64, z: f64| v(x, y, z0 + z);
    let rows = [
        (3.2, 2.35, 2.2, 0.75, 2.75), (4.4, 2.72, 2.55, 0.72, 2.6), (5.6, 2.72, 2.62, 0.75, 2.4), (7.0, 2.42, 2.2, 0.85, 2.1),
        (8.3, 2.2, 1.75, 0.98, 1.8), (9.2, 1.7, 1.35, 1.05, 1.6), (10.0, 0.95, 0.95, 1.1, 1.45),
    ];
    let shape = Profile(rows.iter().map(|&(z, a, b, x, y)| [z0 + z, a, b, x, y]).collect());

    // body: shirt, then everything that has to be found again by its surface
    let mut b: Vec<Op> = Vec::new();
    let (lo, hi) = shape.bbox(1.2);
    let s = shape.clone();
    let shirt = move |p: V3| {
        let (a, r, rc) = s.polar(p[0], p[1], p[2]);
        let z = p[2] - z0;
        let crease = 0.07 * step(7.6, 9.0, z) * (9.0 * a + 2.0 * z).sin() * step(0.4, 1.0, r);
        smax((r - rc - crease) * 0.85, (3.0 - z).max(z - 10.1), 0.3)
    };
    b.push(add(Func(shirt, lo, hi), 0.0));
    legs(cfg, z0, &mut b);
    // waistcoat: the hem, the neck and the armholes
    let s = shape.clone();
    let vest = cfg.pick(0.3, 0.36);
    let waistcoat = move |p: V3| {
        let (a, r, rc) = s.polar(p[0], p[1], p[2]);
        let z = p[2] - z0;
        let t = a.abs();
        let hem = 3.75 - 1.15 * bump(t - 0.42, 0.45) + 0.9 * bump(a, 0.2) + 0.55 * bump(PI - t, 0.28);
        let v_neck = 9.75 - 2.5 * bump(a, 1.0).powf(0.7);
        let arm = 0.95 - (t - 1.57).hypot((z - 8.75) / 1.75) * 0.95;
        let top = z - (9.75 - 0.5 * bump(t - 1.57, 0.6));
        let flare = 0.16 * step(5.2, 3.2, z) * (5.0 * a + 0.6).sin();
        let over = 0.13 * step(-0.02, 0.06, a) * step(0.5, 0.3, a);
        let cut = (hem - z).max((z - v_neck) * 0.7).max(top).max(arm);
        smax((r - rc - vest - flare - over) * 0.85, cut * 0.75, 0.14)
    };
    b.push(add(Func(waistcoat, lo, hi), 0.03));
    let probe = Field::from_ops(&b, cfg.vox(0.16), 0.8);
    let spot = |deg: f64, z: f64| {
        let (c, d) = shape.ray(deg, z0 + z);
        on(&probe, c, d, 5.0).map(|(p, n)| Local::new(p, basis(UP, -n), 1.0))
    };
    o.extend(b);
    let nail = cfg.pick(0.2, 0.3);

    // buttons, pockets, and the feather duster standing out of the breast pocket
    if !cfg.fdm {
        let p: Vec<V3> = linspace(4.3, 9.0, 16).filter_map(|z| spot(180.0, z).map(|l| l.c)).collect();
        o.push(sub(Tube::new(&p, &vec![0.17; p.len()], false), 0.05));
    }
    for l in [4.6, 5.55, 6.5, 7.35].iter().filter_map(|&z| spot(9.0, z)) {
        o.push(add(l.disc([0.0, 0.1, 0.0], [0.0, -0.14, 0.0], 0.32, 0.27, 0.06), 0.02));
    }
    for (deg, z, w, tall) in [(-33.0, 4.95, 0.78, 0.62), (43.0, 4.95, 0.78, 0.62), (-31.0, 7.15, 0.62, 0.5), (39.0, 7.15, 0.62, 0.5)] {
        let Some(l) = spot(deg, z) else { continue };
        o.push(add(l.cuboid([0.0, 0.0, 0.0], [w, 0.26, tall], 0.12), 0.05));
        o.push(add(l.cuboid([0.0, -0.1, tall - 0.06], [w + 0.08, 0.28, 0.24], 0.1), 0.03)); // flap
        o.push(add(l.sphere([0.0, -0.4, tall - 0.12], nail), 0.02));
    }
    if let Some(l) = spot(39.0, 7.15) {
        // duster: a handle and a tuft of feathers
        o.push(add(l.cone([0.0, -0.05, 0.3], [0.5, -0.5, 3.0], cfg.pick(0.3, 0.5), cfg.pick(0.27, 0.5)), 0.03));
        o.push(add(l.ell([0.6, -0.7, 3.5], [0.75, 0.42, 0.9]), 0.05));
        for (x, len) in [(-0.4, 1.0), (0.2, 1.3), (0.7, 0.9)] {
            o.push(add(l.cone([0.6 + x * 0.6, -0.7, 3.2], [0.6 + x, -0.9, 3.5 + len], cfg.pick(0.3, 0.5), cfg.pick(0.26, 0.45)), 0.03));
        }
    }
    // cinch knot at the hip
    if let Some(l) = spot(-112.0, 3.75) {
        o.push(add(l.ell([0.0, -0.5, -0.35], [0.95, 0.72, 1.0]), 0.1));
        o.push(add(l.cone([0.0, -0.45, 0.4], [0.0, -0.5, 0.95], 0.42, 0.62), 0.12));
        o.push(add(Ring(l.p(0.0, -0.45, 0.48), UP, 0.45, cfg.pick(0.2, 0.28)), 0.03));
        for s in SIDES {
            o.push(add(l.vine(&[[s * 0.15, -0.95, 0.45], [s * 0.4, -1.2, 0.05], [s * 0.35, -1.27, -0.45]], &[cfg.pick(0.18, 0.28)]), 0.04));
        }
    }
    let head = Local::new(at(1.3, 0.75, 11.75), rot(9.0, 6.0, 15.0), 1.06);
    neck(cfg, &at, &head, o);
    face(cfg, &head, o);
    arms(cfg, h, &at, o);
    let _ = nail;
}

fn neck(cfg: &Cfg, at: &impl Fn(f64, f64, f64) -> V3, head: &Local, o: &mut Vec<Op>) {
    let a = at(1.1, 1.5, 9.6);
    o.push(add(Cone(a, head.p(0.0, 0.5, -1.3), 0.95, 0.9), 0.2));
    let up = (head.c - a).unit();
    let k = Local::new(at(1.12, 1.4, 9.9), basis(up, v(0.35, -1.0, 0.0)), 1.0);
    for (r, dz) in [(1.12, 0.0), (1.02, 0.42)] {
        let p: Vec<V3> = linspace(0.0, TAU, 29).map(|t| k.p(r * t.sin(), r * t.cos(), dz + 0.12 * (3.0 * t).sin())).collect();
        o.push(add(Tube::new(&p, &[0.36; 29], false), 0.1));
    }
    let q = k.p(0.0, 1.35, 0.0);
    o.push(add(Sphere(q, 0.46), 0.08));
    for s in SIDES {
        let w = |x: f64, y: f64, z: f64| q + v(x, y, z);
        o.push(add(vine(&[w(s * 0.2, -0.1, -0.1), w(s * 0.6, -0.42, -0.7), w(s * 0.75, -0.42, -1.45)], &[0.3, 0.42, cfg.pick(0.34, 0.48)]), 0.06));
    }
}

fn face(cfg: &Cfg, l: &Local, o: &mut Vec<Op>) {
    let t = |r: f64| cfg.r_feature(r * l.s) / l.s;
    let mut b: Vec<Op> = vec![
        add(l.ell([0.0, 0.35, 0.25], [1.9, 2.1, 2.0]), 0.05),
        add(l.ell([0.0, -0.75, -0.75], [1.5, 1.35, 1.3]), 0.6),
        add(l.ell([0.0, -1.55, -1.75], [0.72, 0.6, 0.55]), 0.35), // chin
        add(l.ell([0.0, -1.75, 0.55], [1.35, 0.4, 0.34]), 0.3),   // brow ridge
    ];
    for s in SIDES {
        b.push(add(l.ell([s * 1.05, -1.5, -0.6], [0.66, 0.6, 0.55]), 0.25)); // cheek pushed up by the smile
        b.push(add(l.cone([s * 1.3, 0.0, -0.95], [s * 0.8, -1.2, -1.75], 0.5, 0.45), 0.35));
        // long ear, folded rim
        b.push(add(l.cone([s * 1.7, 0.25, -0.2], [s * 3.15, 0.95, 0.75], 0.68, t(0.34)), 0.15));
        b.push(add(l.sphere([s * 1.85, 0.05, -0.75], 0.36), 0.12));
        if !cfg.fdm {
            b.push(sub(l.cone([s * 2.0, -0.42, -0.2], [s * 2.8, 0.38, 0.45], 0.3, 0.14), 0.1));
        }
    }
    o.extend(b);
    // nose: a great bulb
    o.push(add(l.cone([0.0, -2.0, 0.25], [0.0, -2.75, -0.55], 0.32, 0.58), 0.15));
    for s in SIDES {
        o.push(add(l.sphere([s * 0.5, -2.35, -0.72], 0.33), 0.12));
        o.push(sub(l.sphere([s * 0.28, -2.72, -1.08], 0.14), 0.05));
    }
    // smile under the moustache, lower lip, dimples
    o.push(sub(l.vine(&[[-0.95, -1.75, -1.0], [-0.5, -2.05, -1.38], [0.0, -2.15, -1.5], [0.5, -2.05, -1.38], [0.95, -1.75, -1.0]], &[0.1, 0.24, 0.3, 0.24, 0.1]), 0.06));
    o.push(add(l.cone([-0.4, -2.0, -1.72], [0.4, -2.0, -1.72], 0.2, 0.2), 0.08));
    if !cfg.fdm {
        o.push(add(l.cuboid([0.0, -1.88, -1.36], [0.5, 0.2, 0.12], 0.05), 0.03)); // upper teeth
    }
    for s in SIDES {
        // moustache curled up at the ends
        let w = [[s * 0.05, -2.42, -1.12], [s * 0.6, -2.4, -1.28], [s * 1.25, -2.05, -1.15], [s * 1.75, -1.85, -0.72], [s * 1.62, -1.98, -0.32]];
        o.push(add(l.vine(&w, &[0.26, 0.36, 0.33, t(0.28), t(0.24)]), 0.06));
        // side whiskers
        for (y, z, k) in [(-0.35, -0.55, 0.5), (-0.55, -1.1, 0.55), (-0.85, -1.6, 0.5)] {
            let a = [s * 1.45, y, z];
            o.push(add(l.vine(&[a, [s * (1.75 + 0.1 * k), y - 0.15, z - 0.35], [s * 1.95, y + 0.1, z - 0.95]], &[0.45, 0.4, t(0.24)]), 0.08));
        }
    }
    // short pointed beard, combed in three locks
    for (x, k) in [(-0.42, 0.85), (0.42, 0.85), (0.0, 1.15)] {
        o.push(add(l.vine(&[[x, -1.75, -1.95], [x * 1.1, -2.1, -2.4], [x * 0.7, -2.15, -2.45 - 0.75 * k]], &[0.42, 0.42, t(0.25)]), 0.06));
    }
    // both eyes open behind round spectacles: rims of wire, and a bridge over the nose
    for s in SIDES {
        o.push(add(Ring(l.p(s * 0.72, -2.28, 0.12), l.dir(0.0, 1.0, 0.0), 0.62 * l.s, cfg.pick(0.26, 0.3) * l.s), 0.03));
    }
    o.push(add(l.vine(&[[-0.7, -2.3, 0.45], [0.0, -2.4, 0.6], [0.7, -2.3, 0.45]], &[cfg.pick(0.26, 0.3), cfg.pick(0.26, 0.3), cfg.pick(0.26, 0.3)]), 0.03));
    if !cfg.fdm {
        for z in [1.15, 1.5] {
            let p = [[-0.95, -1.78, z - 0.12], [-0.2, -2.0, z], [0.7, -1.9, z + 0.16]];
            o.push(sub(l.vine(&p, &[0.05, 0.1, 0.05]), 0.05)); // furrowed forehead
        }
    }
    hair(cfg, l, o);
}

/// Bald on top, wild at the sides; eyebrows raised over the spectacles.
fn hair(cfg: &Cfg, l: &Local, o: &mut Vec<Op>) {
    let mut rng = Rng::new(1803);
    let n = if cfg.fdm { 34 } else { 105 };
    for i in 0..n {
        let z = 0.75 - 1.75 * (i as f64 + 0.5) / n as f64;
        let a = 2.39996 * i as f64;
        let q = v((1.0 - z * z).max(0.0).sqrt() * a.cos(), (1.0 - z * z).max(0.0).sqrt() * a.sin(), z);
        if q[1] < 0.05 && q[0].abs() < 0.9 || q[1] < -0.1 || q[0].abs() > 0.8 && q[2] < -0.05 && q[1] < 0.45 || q[2] > 0.5 && q[1] < 0.35 {
            continue;
        }
        let p = v(0.0, 0.35, 0.25) + q.zip(v(1.85, 2.05, 1.95), |a, b| a * b);
        let k = rng.uniform(0.75, 1.4);
        let d1 = (q + v(0.0, 0.25, 0.1) + v(rng.normal(0.0, 0.18), rng.normal(0.0, 0.18), rng.normal(0.0, 0.18))).unit();
        let d2 = (d1 + v(q[0] * 0.3, 0.35, 0.55 * q[2] + rng.uniform(-0.35, 0.45))).unit();
        let e = [p - q * 0.3, p + d1 * (0.7 * k), p + d1 * (0.7 * k) + d2 * (0.8 * k)].map(|p| p.0);
        o.push(add(l.vine(&e, &[cfg.pick(0.56, 0.66), cfg.pick(0.43, 0.56), cfg.pick(0.24, 0.42)]), cfg.pick(0.08, 0.14)));
    }
    // three hairs still standing on the crown
    for (x, k) in [(-0.3, 1.0), (0.25, 1.25)] {
        o.push(add(l.vine(&[[x, 0.4, 2.05], [x * 1.3, 0.3, 2.6], [x * 3.2, 0.7, 2.6 + 0.7 * k]], &[0.46, cfg.pick(0.36, 0.46), cfg.pick(0.22, 0.42)]), 0.08));
    }
    let brows: &[(f64, f64, [f64; 2])] = &[(0.2, 0.62, [0.0, 0.6]), (0.52, 0.72, [0.25, 0.75]), (0.85, 0.72, [0.5, 0.75]), (1.15, 0.62, [0.8, 0.6]), (1.38, 0.45, [1.05, 0.35])];
    for s in SIDES {
        // both brows lifted above the spectacles
        for (i, &(x, z, d)) in brows.iter().enumerate() {
            if cfg.fdm && i % 2 == 1 {
                continue;
            }
            let y = -2.02 + 0.32 * x * x;
            let a = [s * x, y + 0.2, z + 0.72];
            let m = [s * (x + 0.3 * d[0]), y - 0.42, z + 0.72 + 0.32 + 0.4 * 0.35];
            let e = [s * (x + 0.85 * d[0] + 0.1), y - 0.62, z + 0.72 + 0.45 + d[1] + 0.35];
            o.push(add(l.vine(&[a, m, e], &[cfg.pick(0.42, 0.52), cfg.pick(0.38, 0.5), cfg.pick(0.27, 0.44)]), 0.05));
        }
    }
}

/// Right hand closed round the jar on the top shelf, left hand closed round the stool's rail.
fn arms(cfg: &Cfg, h: f64, at: &impl Fn(f64, f64, f64) -> V3, o: &mut Vec<Op>) {
    // the sleeve from the shoulder to the cuff
    let sleeve = |s0: V3, e: V3, w: V3, o: &mut Vec<Op>| {
        let (u, f) = ((e - s0).unit(), (w - e).unit());
        o.push(add(Union(vec![Box::new(Sphere(s0, 1.22)), Box::new(Cone(s0, s0 + (e - s0) * 0.55, 1.2, 1.3)), Box::new(Cone(s0 + (e - s0) * 0.55, e, 1.25, 1.0))], 0.3), 0.3));
        for (k, r, w) in [(0.45, 1.22, 0.2), (0.75, 1.13, 0.16)] {
            o.push(sub(Ring(s0 + (e - s0) * k, (u + f * 0.3).unit(), r + 0.05, w), 0.15)); // creases
        }
        o.push(add(Ring(s0 + (e - s0) * 0.62, u, 1.05, cfg.pick(0.3, 0.36)), 0.04)); // sleeve garter
        let c = e + f * 0.35;
        o.push(add(disc(c - f * 0.45, c + f * 0.3, 1.1, 1.08, 0.2), 0.06)); // rolled cuff
        o.push(add(Ring(c + f * 0.25, f, 0.92, 0.28), 0.04));
        o.push(add(Cone(e, e + (w - e) * 0.45, 0.72, 0.74), 0.1));
        o.push(add(Cone(e + (w - e) * 0.45, w, 0.74, 0.5), 0.12));
    };

    // right arm (his right, x < 0): up to the jar, fingers closed round it
    // the target jar: shelf frame at (-2, 5.8), top plank at 6.8 (its top at 7.1), the jar's centre 1.3 above the plank
    let jar = v(-4.9, 5.6, h + 6.8 + 1.3);
    let s0 = at(-1.6, 1.1, 8.6);
    let hand = jar + v(0.0, -1.3, -0.1);
    let wrist = hand + v(-0.2, -0.35, -0.55);
    let (e, w) = two_bone(s0, wrist, 3.0, 3.1, v(-1.0, 0.5, 0.3));
    sleeve(s0, e, w, o);
    o.push(add(Cone(w, hand, 0.55, 0.62), 0.12));
    o.extend(grip_ops(cfg, jar, UP, v(0.0, -1.0, 0.0), 0.8, 0.92, 1.0, 230.0, true));

    // left arm (his left, x > 0): the hand on the rail of the stool at chest height
    let rail = Local::new(v(5.4, 1.4, 0.0), rot(0.0, 0.0, 8.0), 1.0).p(-1.2 + 0.2, -1.1 + 0.2, 0.0);
    let grip = v(rail[0], rail[1], at(0.0, 0.0, 5.0)[2]);
    let s0 = at(2.75, 1.7, 8.75);
    let hand = grip + v(0.45, 0.2, 0.0);
    let (e, w) = two_bone(s0, hand + v(0.35, 0.35, -0.6), 3.0, 3.1, v(0.9, 0.35, -0.9));
    sleeve(s0, e, w, o);
    o.push(add(Cone(w, hand, 0.55, 0.62), 0.12));
    o.extend(grip_ops(cfg, grip, UP, v(-1.0, 0.0, 0.0), 0.5, 0.92, 1.0, 230.0, true));
}

