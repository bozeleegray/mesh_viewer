//! Island Fortress (#1540), what stands behind the walls: ashlar of upright walls, doors and barred windows, the keys that hold a
//! lift-off roof, arms on the walls, bunks, and the crabs that have moved in. (Rust only)
//!
//! What hangs on or leans against a wall is built for a wall whose face lies at y = 0 and looks to -Y; it reaches 0.3 mm into it.
//! Heights count from the floor at z = 0.
use crate::geom::{v, V3};
use crate::kits::capital::{shield_poly, xz_prism};
use crate::kits::isle::*;
use crate::kits::place::Local;
use crate::kits::underdark::ball;
use crate::kits::village::{at, bx, chain, cyl, cyl_y, diff, hull, prism, rod, sphere, torus, union};
use crate::kits::war::spear;
use crate::rng::Rng;
use crate::sdf::{add, sub, Op};
use crate::{Cfg, Manifold};

/// Cutters for the ashlar of the upright walls of a rectangle [x0, x1, y0, y1], `rows` courses from `BED` up: for the outer faces
/// of a house, or (`room`) for the walls of a room.
pub fn ashlar_box(cfg: &Cfg, [x0, x1, y0, y1]: [f64; 4], room: bool, rows: usize, rng: &mut Rng) -> Manifold {
    let (w, d) = (x1 - x0, y1 - y0);
    let s = if room { 0.5 } else { -0.5 };
    let sides = [(w, d, 0.0), (d, w, 90.0), (w, d, 180.0), (d, w, 270.0)]
        .map(|(l, off, ang)| flat_joints(cfg, -0.5 * l, 0.5 * l, rows, |_| 0.0, rng).translate(0.0, s * off, 0.0).rotate(0.0, 0.0, ang));
    union(&sides).translate(0.5 * (x0 + x1), 0.5 * (y0 + y1), 0.0)
}

/// From a wall that looks to -Y at y = 0 to a wall of the rectangle [x0, x1, y0, y1], `u` from its middle: to one of the outer faces
/// (0 = front, 1 = right, 2 = back, 3 = left) or, with `room`, to a wall of the room (0 = back, 1 = left, 2 = front, 3 = right).
/// `u` runs to +X, +Y, -X and -Y on the four.
pub fn on_wall(m: &Manifold, [x0, x1, y0, y1]: [f64; 4], room: bool, face: usize, u: f64) -> Manifold {
    let half = 0.5 * if face % 2 == 0 { y1 - y0 } else { x1 - x0 };
    let off = if room { half } else { -half };
    m.translate(u, off, 0.0).rotate(0.0, 0.0, 90.0 * face as f64).translate(0.5 * (x0 + x1), 0.5 * (y0 + y1), 0.0)
}

/// Half length of a key, and the height of its upright sides.
const KEY: [f64; 2] = [2.0, 0.9];

/// Key on the top of a wall (at z) at (x, y), which holds a roof in place along the wall. `t`: how far it runs across the wall;
/// `ang`: direction of the wall, 0 along X.
pub fn key(t: f64, [x, y]: [f64; 2], ang: f64, z: f64) -> Manifold {
    let [a, h] = KEY;
    xz_prism(&[[-a, -0.3], [a, -0.3], [a, h], [0.8, h + a - 0.8], [-0.8, h + a - 0.8], [-a, h]], -0.5 * t, 0.5 * t)
        .rotate(0.0, 0.0, ang)
        .translate(x, y, z)
}

/// Cutter for a `key` in the underside of the roof, 3.6 mm high (3.8 on FDM). Its head is pointed, so it prints without supports.
pub fn keyhole(cfg: &Cfg, t: f64, [x, y]: [f64; 2], ang: f64, z: f64) -> Manifold {
    let g = cfg.pick(0.25, 0.35);
    let [a, h] = [KEY[0] + g, KEY[1] + g];
    xz_prism(&[[-a, -1.0], [a, -1.0], [a, h], [0.0, h + a], [-a, h]], -0.5 * t - g, 0.5 * t + g).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Outline (x, z) of an opening w wide and h high that prints without supports: 45-degree shoulders under a short lintel.
pub fn opening(w: f64, h: f64) -> Vec<[f64; 2]> {
    let (a, k) = (0.5 * w, 1.0);
    vec![[-a, 0.0], [a, 0.0], [a, h - a + k], [k, h], [-k, h], [-a, h - a + k]]
}

/// Dressed frame round an `opening`, 0.7 mm proud, with a keystone; what fills the opening is cut out with it.
pub fn door_frame(w: f64, h: f64) -> Manifold {
    let key = [[-1.0, h - 0.6], [1.0, h - 0.6], [1.5, h + 1.5], [-1.5, h + 1.5]];
    union(&[xz_prism(&opening(w + 3.0, h + 1.3), -0.7, 0.3), xz_prism(&key, -1.1, 0.3)])
}

/// Iron-bound door for an `opening`, wide open against the wall: planks, three bands with nails, a ring to pull. Its hinges are at
/// x = -w / 2 (`side` -1) or w / 2. 1.7 mm thick.
pub fn iron_door(cfg: &Cfg, w: f64, h: f64, side: f64) -> Manifold {
    let g = cfg.pick(0.18, 0.3);
    let gaps: Vec<Manifold> = [-0.25, 0.0, 0.25].map(|q| q * w).map(|x| bx(x - g, x + g, -2.0, -0.95, 0.6, h + 1.0)).into();
    let shape = opening(w, h);
    let mut out = vec![diff(&xz_prism(&shape, -1.3, 0.3), &gaps)];
    let mut bands = Vec::new();
    for z in [0.13, 0.42, 0.7].map(|q| q * h) {
        bands.push(bx(-w, w, -1.7, -0.8, z - 0.8, z + 0.8));
        if !cfg.fdm {
            bands.extend([-0.38, -0.13, 0.13, 0.38].map(|q| sphere(0.45, 12).translate(q * w, -1.7, z)));
        }
    }
    out.push(&union(&bands) ^ &xz_prism(&shape, -3.0, 0.3));
    let ring = torus(1.2, cfg.pick(0.45, 0.6), 12, cfg.seg(32)).rotate(90.0, 0.0, 0.0);
    out.push(ring.translate(-side * (0.5 * w - 2.3), -1.5, 0.55 * h));
    union(&out)
}

/// Barred window in a wall t thick, w x h, its sill at z: (frame, cutter, bars). The bars are added after the cut.
pub fn barred_window(cfg: &Cfg, w: f64, h: f64, t: f64, z: f64) -> [Manifold; 3] {
    let up = |m: Manifold| m.translate(0.0, 0.0, z);
    let sill = bx(-0.5 * w - 1.6, 0.5 * w + 1.6, -1.1, 0.3, -1.6, 0.1);
    let frame = union(&[xz_prism(&opening(w + 2.4, h + 1.0), -0.6, 0.3), sill]);
    let (r, y) = (cfg.pick(0.5, 0.6), 0.5 * t);
    let n = (w / 2.6).round() as usize;
    let mut bars: Vec<Manifold> =
        (1..n).map(|i| w * (i as f64 / n as f64 - 0.5)).map(|x| cyl(x, y, -0.3, r, h + 0.3 - 0.6 * x.abs(), cfg.seg(16))).collect();
    bars.push(bx(-0.5 * w - 0.3, 0.5 * w + 0.3, y - r, y + r, 0.4 * h - r, 0.4 * h + r));
    [up(frame), up(xz_prism(&opening(w, h), -2.0, t + 1.0)), up(union(&bars))]
}

/// What the sea leaves at the foot of a straight sea wall whose outer edge lies at y0, from x0 to x1: foam, weed, barnacles, and a
/// wave that breaks at `wave`.
pub fn sea_foot(cfg: &Cfg, y0: f64, [x0, x1]: [f64; 2], wave: f64, seed: u64, rng: &mut Rng) -> Vec<Manifold> {
    let on = |u: f64, z: f64| (v(u, y0 + inset(z), z), sloped(v(0.0, -1.0, 0.0)));
    let n = ((x1 - x0) / 4.0).ceil() as usize;
    let line: Vec<[f64; 2]> = (0..=n).map(|i| [x0 + (x1 - x0) * i as f64 / n as f64, y0 + 2.0 + 0.5 * (1.7 * i as f64).sin()]).collect();
    let area = (x1 - x0) / 25.0;
    vec![
        foam(cfg, &line, 0.85, seed),
        weed(cfg, &on, [x0 + 0.8, x1 - 0.8], 1.6, rng),
        barnacles(cfg, &on, [x0 + 1.5, x1 - 1.5], 1.5, (area * cfg.pick(12.0, 7.0)) as usize, rng),
        splash(cfg, &on, wave, 7.0, 11.0),
    ]
}

// ---------------------------------------------------------------- arms

/// Rack of n spears against a wall, w wide, 24 mm high, 2.6 deep.
pub fn spear_rack(cfg: &Cfg, w: f64, n: usize) -> Manifold {
    let e = 0.5 * w;
    let rail = prism(&[[0.3, 11.9], [0.3, 15.6], [-2.4, 15.6], [-2.4, 14.6]], -e, e);
    let mut out = vec![bx(-e, e, -2.6, 0.3, -0.2, 1.0), rail];
    out.extend([-1.0, 1.0].map(|s| bx(s * (e - 0.6) - 0.6, s * (e - 0.6) + 0.6, -1.2, 0.3, -0.2, 15.0)));
    out.extend((0..n).map(|i| {
        let x = -e + w * (i as f64 + 0.5) / n as f64;
        spear(cfg, 24.0 - 1.2 * (i % 2) as f64).translate(x, -1.7, 0.6)
    }));
    union(&out)
}

/// Heater shield on a wall, w x h, the middle of its top edge at the origin: a raised rim and the trident of the fortress.
pub fn shield(cfg: &Cfg, w: f64, h: f64) -> Manifold {
    let edge = cfg.pick(0.7, 1.0);
    let k = (w - 2.0 * edge) / w;
    let field = xz_prism(&shield_poly(w, h, 6), -3.0, -0.8).scale(k, 1.0, k).translate(0.0, 0.0, -edge);
    let r = cfg.pick(0.35, 0.5);
    let y = -0.8;
    let p = |a: f64, b: f64| v(a * w, y, b * h);
    union(&[
        &xz_prism(&shield_poly(w, h, 6), -1.3, 0.3) - &field,
        rod(p(0.0, -0.8), p(0.0, -0.18), r, 12),
        chain(&[p(-0.24, -0.18), p(-0.22, -0.36), p(0.0, -0.46), p(0.22, -0.36), p(0.24, -0.18)], &[r], 12),
    ])
}

/// Crossbow hanging flat on a wall with its butt down at the origin: 15.5 mm high, 6.4 to either side, 2 deep.
pub fn crossbow(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let (y, thin) = (-0.4, cfg.r_haft(0.4));
    let bow = [v(-5.7, y, 7.8), v(-3.6, y, 10.2), v(0.0, y, 11.3), v(3.6, y, 10.2), v(5.7, y, 7.8)];
    union(&[
        // stock with a broad butt, and the trigger
        hull(&[bx(-1.1, 1.1, -1.4, 0.3, 0.0, 2.6), bx(-0.7, 0.7, -1.4, 0.3, 4.4, 4.6)]),
        bx(-0.7, 0.7, -1.7, 0.3, 4.4, 13.0),
        rod(v(0.0, -1.3, 5.4), v(0.0, -1.7, 2.9), thin, s),
        chain(&bow, &[0.55, 0.65, 0.8, 0.65, 0.55], s),
        chain(&[bow[0], v(0.0, y - 0.9, 6.4), bow[4]], &[thin], s),
        torus(1.1, thin, 10, cfg.seg(28)).rotate(90.0, 0.0, 0.0).translate(0.0, y, 14.0),
    ])
}

/// Kettle hat in the frame k: its brim round the origin, 2.45 mm from the middle; 2.6 high.
pub fn kettle_hat(k: &Local) -> Vec<Op> {
    let ridge = [[0.0, -1.5, 1.0], [0.0, -0.9, 1.95], [0.0, 0.0, 2.25], [0.0, 0.9, 1.95], [0.0, 1.5, 1.0]];
    vec![
        add(k.disc([0.0, 0.0, -0.1], [0.0, 0.0, 0.75], 2.45, 1.5, 0.15), 0.05),
        add(k.ell([0.0, 0.0, 0.7], [1.55, 1.6, 1.45]), 0.12),
        add(k.vine(&ridge, &[0.35; 5]), 0.08),
    ]
}

/// Armor on a stand: breastplate with shoulder guards and a kettle hat on a post. 25 mm high, 5.6 to either side.
pub fn armor_stand(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(32);
    let round = |x: f64, z: f64, r: f64, q: [f64; 3]| ball(cfg, x, 0.0, z, r, q, 24);
    let mut out = vec![
        cyl(0.0, 0.0, 0.0, 1.0, 21.5, s),
        bx(-3.4, 3.4, -0.8, 0.8, -0.2, 1.0),
        bx(-0.8, 0.8, -3.0, 3.0, -0.2, 1.0),
        // skirt, waist and chest
        hull(&[cyl(0.0, 0.0, 9.4, 1.4, 0.2, s), cyl(0.0, 0.0, 11.0, 3.2, 1.4, s).scale(1.0, 0.8, 1.0)]),
        hull(&[cyl(0.0, 0.0, 12.0, 2.6, 0.4, s).scale(1.0, 0.8, 1.0), round(0.0, 16.4, 3.4, [1.0, 0.78, 0.85]), cyl(0.0, 0.0, 19.4, 1.5, 0.4, s)]),
        // head under the hat
        round(0.0, 21.4, 1.5, [1.0, 1.0, 1.0]),
        crate::kits::underdark::lathe(cfg, &[[0.0, 21.0], [1.4, 21.0], [2.7, 22.0], [2.7, 22.6], [1.8, 23.1], [1.6, 24.1], [0.8, 24.9], [0.0, 25.1]], 0.0, 0.0, 0.0, 40),
    ];
    for q in [-1.0, 1.0] {
        out.push(hull(&[round(3.3 * q, 17.6, 1.7, [1.0, 1.0, 1.0]), round(4.2 * q, 15.6, 1.3, [1.0, 1.0, 1.0])]));
    }
    union(&out)
}

// ---------------------------------------------------------------- quarters

/// Bunk for two, one over the other, along a wall: 22 mm long, 8 deep, 19 high, a ladder at its front.
pub fn bunk(cfg: &Cfg) -> Manifold {
    let (l, d) = (11.0, 8.0);
    let mut out = Vec::new();
    for x in [-l + 0.7, l - 0.7] {
        out.extend([-d + 0.7, -0.4].map(|y| bx(x - 0.7, x + 0.7, y - 0.7, y + 0.7, -0.2, 19.0)));
        // head and foot board
        out.push(bx(x - 0.5, x + 0.5, -d + 0.4, 0.3, 10.8, 15.0));
    }
    // the lower berth is a chest, the upper one stands on cleats
    for (z0, z1) in [(-0.2, 3.6), (11.2, 12.8)] {
        out.push(bx(-l + 0.3, l - 0.3, -d + 0.3, 0.3, z0, z1));
        out.push(bx(-l + 1.6, l - 1.6, -d + 0.9, -0.3, z1 - 0.1, z1 + 0.9));
        out.push(ball(cfg, -l + 3.4, -0.5 * d, z1 + 1.0, 1.0, [1.7, 2.7, 0.8], 24));
        // blanket with a turned-back edge
        out.push(bx(-l + 6.0, l - 1.5, -d + 0.2, -0.2, z1, z1 + 1.35));
        out.push(bx(-l + 6.0, -l + 7.6, -d + 0.1, -0.1, z1, z1 + 1.8));
    }
    out.push(prism(&[[0.3, 7.9], [0.3, 11.4], [-3.0, 11.4]], -l + 0.4, l - 0.4));
    let r = cfg.r_haft(0.45);
    for x in [3.4, 7.0] {
        out.push(rod(v(x, -d - 0.7, -0.2), v(x, -d + 0.1, 13.4), r, 16));
    }
    out.extend([2.6, 5.2, 7.8, 10.4].map(|z| rod(v(3.4, -d - 0.7 + 0.06 * z, z), v(7.0, -d - 0.7 + 0.06 * z, z), r, 16)));
    union(&out)
}

/// Barrel of crossbow bolts, 3 mm to either side, 13 high.
pub fn bolt_barrel(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let mut out = vec![crate::kits::mountain::barrel(cfg, 0.0, 0.0, -0.1, 2.4, 6.6)];
    for (a, b, l) in [(-1.0, 0.5, 5.4), (0.9, 0.8, 6.6), (0.1, -1.0, 4.6)] {
        let (p, d) = (v(a, b, 5.8), v(0.1 * a, 0.1 * b, 1.0).unit());
        out.push(rod(p, p + d * l, cfg.pick(0.5, 0.6), s));
        // the fletching looks up
        out.push(hull(&[at(&cyl(0.0, 0.0, 0.0, 0.5, 0.2, s), p + d * (l - 2.4)), at(&cyl(0.0, 0.0, 0.0, 1.0, 1.0, s), p + d * (l - 1.0))]));
    }
    union(&out)
}

// ---------------------------------------------------------------- crabs

/// Crab in the frame k, its feet round the origin, looking to -Y: 3.6 mm to either side without the claws, 3.4 high with the eyes.
/// `claws`: where its left and right claw are, at (x > 0, x < 0).
pub fn crab(cfg: &Cfg, k: &Local, claws: [[f64; 3]; 2]) -> Vec<Op> {
    let thin = cfg.pick(0.42, 0.55);
    let mut o = vec![add(k.ell([0.0, 0.0, 1.5], [2.2, 1.6, 1.0]), 0.0), add(k.ell([0.0, 0.2, 1.9], [1.6, 1.2, 0.95]), 0.3)];
    for (s, c) in [(1.0, claws[0]), (-1.0, claws[1])] {
        for (i, y) in [-0.5, 0.35, 1.2].into_iter().enumerate() {
            let out = 3.2 - 0.15 * i as f64;
            o.push(add(k.cone([1.6 * s, 0.7 * y, 1.4], [0.8 * out * s, 1.1 * y, 1.8], thin + 0.1, thin), 0.12));
            o.push(add(k.cone([0.8 * out * s, 1.1 * y, 1.8], [out * s, 1.4 * y, 0.1], thin, thin), 0.08));
        }
        // stalk and eye
        o.push(add(k.cone([0.6 * s, -1.0, 2.0], [0.7 * s, -1.3, 2.7], thin, thin), 0.1));
        o.push(add(k.sphere([0.7 * s, -1.35, 2.85], cfg.pick(0.52, 0.62)), 0.03));
        // arm, and a claw whose fingers close forward
        let elbow = [0.5 * (c[0] + 1.6 * s) + 0.6 * s, 0.5 * (c[1] - 0.9), 0.5 * (c[2] + 1.6)];
        o.push(add(k.cone([1.5 * s, -0.8, 1.5], elbow, 0.55, 0.55), 0.15));
        o.push(add(k.cone(elbow, c, 0.55, 0.6), 0.1));
        o.push(add(k.ell(c, [0.85, 1.2, 0.75]), 0.12));
        if !cfg.fdm {
            o.push(sub(k.cone([c[0], c[1] - 0.6, c[2]], [c[0], c[1] - 1.6, c[2]], 0.12, 0.3), 0.04));
        }
    }
    // a smile is all it needs
    if !cfg.fdm {
        o.push(sub(k.vine(&[[-0.7, -1.62, 1.5], [0.0, -1.72, 1.25], [0.7, -1.62, 1.5]], &[0.14; 3]), 0.03));
    }
    o
}

/// Where a crab carries its claws at rest.
pub const CLAWS: [[f64; 3]; 2] = [[2.3, -2.3, 1.2], [-2.3, -2.3, 1.2]];

/// Cylinder along Y from the face of a wall, for pegs: r thick, l long, at (x, z).
pub fn peg(cfg: &Cfg, x: f64, z: f64, r: f64, l: f64) -> Manifold {
    cyl_y(x, z, r, -l, 0.3, cfg.seg(16))
}

/// Frame at a point of the ground, turned by `ang` about Z.
pub fn ground(p: V3, ang: f64) -> Local {
    Local::new(p, crate::geom::rot(0.0, 0.0, ang), 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::M3;
    use crate::kits::river::sculpted;
    use crate::kits::village::bounds;

    fn cfgs() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { draft: true, fdm, ..Cfg::default() })
    }

    fn bodies(m: &Manifold) -> usize {
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// What is built for a wall lands on the walls of a rectangle that is not square, outside or in the room.
    #[test]
    fn walls_of_a_rectangle() {
        let rect = [-10.0, 20.0, -4.0, 8.0];
        // one corner 1 mm along the wall, 2 mm before it
        let m = bx(0.0, 1.0, -2.0, 0.0, 0.0, 1.0);
        let place = |room: bool| [0, 1, 2, 3].map(|f| bounds(&on_wall(&m, rect, room, f, 3.0)));
        let want = |got: [[f64; 6]; 4], want: [[f64; 4]; 4]| {
            for (b, w) in got.iter().zip(want) {
                assert!([b[0], b[3], b[1], b[4]].iter().zip(w).all(|(p, q)| (p - q).abs() < 1e-6), "{b:?} {w:?}");
            }
        };
        want(place(false), [[8.0, 9.0, -6.0, -4.0], [20.0, 22.0, 5.0, 6.0], [1.0, 2.0, 8.0, 10.0], [-12.0, -10.0, -2.0, -1.0]]);
        want(place(true), [[8.0, 9.0, 6.0, 8.0], [-10.0, -8.0, 5.0, 6.0], [1.0, 2.0, -4.0, -2.0], [18.0, 20.0, -2.0, -1.0]]);
    }

    /// Every fitting is one body and stays within the room its description gives.
    #[test]
    fn fittings_are_one_body() {
        for cfg in &cfgs() {
            let k = Local::new(V3::splat(0.0), M3::ID, 1.0);
            for (name, m, x, y, z) in [
                ("door", iron_door(cfg, 12.0, 30.5, -1.0), 6.01, 2.3, 30.6),
                ("spears", spear_rack(cfg, 16.0, 6), 8.1, 3.6, 24.7),
                ("shield", shield(cfg, 8.0, 10.0), 4.01, 1.4, 0.01),
                ("crossbow", crossbow(cfg), 6.4, 2.4, 15.8),
                ("armor", armor_stand(cfg), 5.7, 3.1, 25.2),
                ("bunk", bunk(cfg), 11.01, 9.3, 19.01),
                ("bolts", bolt_barrel(cfg), 3.1, 3.1, 13.6),
                ("hat", sculpted(cfg, &kettle_hat(&k)), 2.7, 2.7, 2.9),
                ("crab", sculpted(cfg, &crab(cfg, &k, CLAWS)), 3.9, 4.1, 3.7),
            ] {
                assert_eq!(bodies(&m), 1, "{name}, fdm {}", cfg.fdm);
                let b = bounds(&m);
                assert!(b[0] > -x && b[3] < x && b[1] > -y && b[5] < z, "{name}, fdm {}: {b:.2?}", cfg.fdm);
            }
        }
    }

    /// A key goes into its hole with room to spare, and the bars of a window stand in its wall.
    #[test]
    fn keys_and_bars_fit() {
        for cfg in &cfgs() {
            for ang in [0.0, 90.0] {
                let roof = &bx(-8.0, 8.0, -8.0, 8.0, 10.0, 16.0) - &keyhole(cfg, 2.4, [1.0, 2.0], ang, 10.0);
                let wall = &bx(-8.0, 8.0, -8.0, 8.0, 5.0, 10.0) + &key(2.4, [1.0, 2.0], ang, 10.0);
                assert!((&roof ^ &wall).volume() < 0.01);
                assert_eq!(bodies(&roof), 1);
            }
            let [frame, cut, bars] = barred_window(cfg, 8.0, 10.0, 2.6, 12.0);
            let wall = &(&bx(-12.0, 12.0, 0.0, 2.6, 0.0, 30.0) + &frame) - &cut;
            assert_eq!(bodies(&(&wall + &bars)), 1);
            assert!((&wall ^ &bars).volume() > 0.5, "the bars reach into the wall");
        }
    }

    /// The joints of a box lie on its faces, outside and inside, and leave a wall between them.
    #[test]
    fn ashlar_leaves_the_wall_whole() {
        for cfg in &cfgs() {
            let rng = &mut Rng::new(5);
            let (house, room) = ([-20.0, 16.0, -12.0, 14.0], [-17.4, 13.4, -9.4, 11.4]);
            let b = |r: [f64; 4], z: f64| bx(r[0], r[1], r[2], r[3], z, 34.0);
            let walls = &b(house, 0.0) - &b(room, 3.0);
            let cut = diff(&walls, &[ashlar_box(cfg, house, false, 8, rng), ashlar_box(cfg, room, true, 8, rng)]);
            assert_eq!(bodies(&cut), 1);
            let lost = walls.volume() - cut.volume();
            assert!(lost > 60.0 && lost < 0.12 * walls.volume(), "{lost}");
            // no joint is deeper than 0.5 mm
            let core = &bx(-19.5, 15.5, -11.5, 13.5, 4.0, 34.0) - &bx(-17.9, 13.9, -9.9, 11.9, 0.0, 40.0);
            assert!((&core - &cut).volume() < 0.01);
        }
    }
}
