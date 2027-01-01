//! Porters' Bunkhouse (#1533), 2x2: a plain sleeping house of squared logs for porters and crews, inland of the wharf on a stone-filled crib. Steps
//! lead up to a porch under a lean-to roof. Inside: a double bunk as long as a man along either side wall, a round stove whose pipe goes on above the
//! roof, pegs with hats; a 25 mm base stands between the bunks. Pieces: house, roof.
//!
//! One of the porters is an ogre. His drawers take a whole washing line, a family of rats lives in his boots, and he fills the lower bunk on the left,
//! under a blanket that covers him from the belt to the knees.
use crate::geom::{M3, v};
use crate::kits::coast::egg;
use crate::kits::river::*;
use crate::kits::sewer::rat;
use crate::kits::swamp::barrel;
use crate::kits::underdark::{filled, lathe};
use crate::kits::village::{T, bx, cone, cyl, cyl_x, cyl_y, diff, hull, on_face, place, prism, prism_on, sphere, union};
use crate::kits::village_walls::{gable_roof, roof_rows};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const LAND: f64 = 6.0;
/// Outside of the walls, middle of the house in y, height of the walls.
const W: f64 = 46.0;
const D: f64 = 31.0;
const YC: f64 = 7.5;
const H: f64 = 37.0;
const Z0: f64 = DECK - 0.5;
const HW: f64 = Z0 + H;
/// Front of the porch, and the row of its posts.
const PORCH: f64 = -17.2;
const POST_Y: f64 = -15.6;
const POSTS: [f64; 4] = [-23.0, -8.0, 8.0, 23.0];
/// Lean-to over the porch, from the middle of the house: where it begins under the eave, where it ends, its fall.
const LEAN: [f64; 3] = [16.6, 24.9, 0.36];
/// A bunk: width and length.
const BUNK: [f64; 2] = [8.0, 26.0];
/// Stove: x, y, radius.
const STOVE: [f64; 3] = [10.0, 18.2, 2.2];

/// Underside of the lean-to, `s` before the middle of the house.
fn lean(s: f64) -> f64 {
    HW - 1.6 - LEAN[2] * (s - LEAN[0])
}

fn walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let faces = [
        ("front", vec![doorway(0.0, 0.5, 12.0, 30.5, "left"), window(15.0, 19.6, 7.0, 8.0, false)]),
        // every window but the one at the back lies above the upper bunks
        ("left", vec![window(-6.0, 21.0, 6.0, 7.0, false)]),
        ("back", vec![window(3.0, 11.5, 7.0, 7.0, true)]),
        ("right", vec![window(6.0, 21.0, 6.0, 7.0, false)]),
    ];
    let sign = trade_sign(cfg, 12.0, 6.6, Emblem::Bale);
    let hide = stretched_hide(cfg);
    union(&[
        log_walls(cfg, W, D, H, None, &faces, rng),
        on_face(&sign.translate(7.0, 0.05, 21.4), "left", W, D),
        on_face(&sign.translate(-7.0, 0.05, 21.4), "right", W, D),
        on_face(&hide.translate(-13.0, 0.0, 17.0), "back", W, D),
        on_face(&hide.translate(16.8, 0.0, 17.0), "back", W, D),
    ])
    .translate(0.0, YC, Z0)
}

/// Double bunk against a wall at x = 0, along Y from 0, on z = 0; the open side toward +X. `full`: somebody lies in the lower bed.
fn bunk(cfg: &Cfg, full: bool) -> Manifold {
    let [w, l] = BUNK;
    let (p, up) = (1.3, 12.4);
    let g = cfg.pick(0.18, 0.26);
    // the lower bed is a box down to the floor, with two drawers in its side
    let mut cuts = vec![bx(w - 0.35, w + 1.0, -1.0, l + 1.0, 3.0 - g, 3.0 + g)];
    for k in 0..2 {
        let (a, b) = (k as f64 * l / 2.0 + 1.8, (k + 1) as f64 * l / 2.0 - 1.8);
        cuts.push(&bx(w - 0.35, w + 1.0, a, b, 0.6, 2.5) - &bx(0.0, w + 2.0, a + 2.0 * g, b - 2.0 * g, 0.6 + 2.0 * g, 2.5 - 2.0 * g));
    }
    let mut parts = vec![diff(&bx(0.0, w, 0.0, l, -0.2, 3.8), &cuts), bx(0.6, w - 0.7, 0.6, l - 0.6, 3.7, 4.6)];
    for k in 0..2 {
        parts.push(sphere(0.55, 16).translate(w, (k as f64 + 0.5) * l / 2.0, 1.6));
    }
    for y in [0.0, l - p] {
        for x in [0.0, w - p] {
            parts.push(bx(x, x + p, y, y + p, -0.2, 19.4));
        }
        // boards at head and foot of the upper bed, rungs below them
        parts.push(bx(0.4, w - 0.4, y + cfg.pick(0.2, 0.1), y + p - cfg.pick(0.2, 0.1), up, up + 5.6));
        parts.extend([6.6, 9.4].map(|z| cyl_x(y + p / 2.0, z, cfg.pick(0.5, 0.6), 0.5, w - 0.5, 12)));
    }
    // upper bed with a rail that keeps the sleeper in
    parts.push(bx(0.0, w, 0.0, l, up, up + 1.8));
    parts.push(bx(w - cfg.pick(0.9, 1.1), w, 6.0, l, up + 1.7, up + 3.6));
    parts.push(bx(0.6, w - 0.8, 1.0, l - 1.0, up + 1.7, up + 2.7));
    let made = |z: f64, heap: bool| {
        let e = |c: [f64; 3], r: [f64; 3]| egg(cfg, v(c[0], c[1], z + c[2]), v(r[0], r[1], r[2]));
        let mut bed = vec![hull(&[e([2.0, l - 3.2, 0.3], [1.3, 1.5, 0.9]), e([5.4, l - 3.2, 0.3], [1.3, 1.5, 0.9])])];
        if heap {
            // thrown back in the morning
            bed.push(hull(&[e([2.4, 6.0, 0.4], [1.7, 2.6, 1.3]), e([5.0, 4.6, 0.3], [1.6, 2.2, 1.0])]));
            bed.push(hull(&[e([4.4, 7.4, 0.5], [1.8, 1.4, 1.5]), e([5.2, 10.6, 0.1], [1.4, 1.6, 0.7])]));
        } else {
            // tucked in, with the sheet turned down
            bed.push(bx(0.4, w - 0.9, 1.2, l - 7.4, z - 0.1, z + 0.7));
            bed.push(bx(0.4, w - 0.9, l - 9.4, l - 7.4, z - 0.1, z + 1.2));
            bed.push(bx(0.4, w - 0.9, 3.4, 4.6, z - 0.1, z + 1.0));
        }
        union(&bed)
    };
    parts.push(made(up + 2.7, full));
    if !full {
        parts.push(made(4.6, false));
    }
    union(&parts)
}

/// The ogre on his back in the lower bed of a bunk, in its frame: head on the pillow at the far end, knees up, soles against the foot.
fn ogre(cfg: &Cfg) -> Manifold {
    let (cx, z) = (3.9, 4.6);
    let e = |c: [f64; 3], r: [f64; 3]| egg(cfg, v(cx + c[0], c[1], z + c[2]), v(r[0], r[1], r[2]));
    let mut parts = vec![
        // pillow, far too small
        hull(&[e([-1.6, 23.0, 0.3], [1.3, 1.5, 0.9]), e([1.6, 23.0, 0.3], [1.3, 1.5, 0.9])]),
        // skull and the jaw that hangs open, brow, nose
        e([0.0, 22.0, 2.7], [2.4, 2.5, 2.3]),
        hull(&[e([0.0, 20.4, 3.0], [1.9, 1.4, 1.6]), e([0.0, 21.4, 2.6], [2.1, 1.4, 1.8])]),
        hull(&[e([-1.0, 22.6, 4.5], [0.7, 0.5, 0.6]), e([1.0, 22.6, 4.5], [0.7, 0.5, 0.6])]),
        e([0.0, 21.8, 5.0], [0.75, 1.0, 0.75]),
        // chest and belly
        hull(&[e([0.0, 17.0, 2.0], [3.1, 2.4, 2.3]), e([0.0, 12.6, 2.9], [3.1, 3.4, 3.3])]),
        // the blanket: belt to knees, with a hem and a patch
        hull(&[e([0.0, 9.6, 2.4], [3.4, 1.9, 2.7]), e([0.0, 5.8, 2.2], [3.3, 1.5, 2.3])]),
        hull(&[e([-1.5, 9.4, 2.6], [2.0, 0.7, 2.9]), e([1.5, 9.4, 2.6], [2.0, 0.7, 2.9])]),
        bx(cx - 0.4, cx + 1.6, 6.6, 8.4, z + 3.0, z + cfg.pick(5.1, 5.2)),
    ];
    for s in [-1.0, 1.0] {
        // tusks, ears
        parts.push(cone(cx + 0.95 * s, 19.7, z + 3.8, cfg.pick(0.42, 0.55), cfg.pick(0.2, 0.4), 1.5, 12));
        parts.push(e([2.4 * s, 22.2, 2.6], [0.7, 0.8, 1.0]));
        // shins and feet with their toes
        parts.push(hull(&[e([1.5 * s, 5.6, 1.6], [1.2, 1.2, 1.2]), e([1.6 * s, 3.0, 1.2], [1.0, 1.0, 1.0])]));
        parts.push(hull(&[e([1.7 * s, 2.7, 1.0], [1.1, 0.9, 1.0]), e([1.7 * s, 2.4, 3.4], [1.3, 0.7, 1.0])]));
        parts.extend([-0.85, 0.0, 0.85].map(|d| e([1.7 * s + d, 2.4, 4.4 - 0.25 * (d * s).abs()], [0.48, 0.6, 0.6])));
    }
    // an arm along the side, its hand on the belly
    parts.push(hull(&[e([2.6, 17.4, 2.4], [1.2, 1.3, 1.3]), e([2.7, 14.0, 3.0], [1.0, 1.1, 1.1])]));
    parts.push(hull(&[e([2.7, 14.0, 3.0], [1.0, 1.1, 1.1]), e([1.0, 12.4, 5.7], [0.9, 0.9, 0.7])]));
    parts.push(e([0.5, 12.3, 6.0], [1.2, 1.1, 0.6]));
    union(&parts)
}

/// Round stove on a hearth stone; its pipe ends below the lip of the roof, where that of the roof begins.
fn stove(cfg: &Cfg) -> Manifold {
    let [x, y, r] = STOVE;
    let z = DECK;
    let body = lathe(
        cfg,
        &[[0.0, -0.3], [r, -0.3], [r, 0.7], [1.5, 0.7], [1.5, 1.3], [r, 2.0], [r, 5.0], [1.7, 6.0], [1.9, 6.0], [1.9, 6.7], [0.0, 6.7]],
        x,
        y,
        z,
        32,
    );
    let slots: Vec<Manifold> = cfg.choose(vec![-0.5, 0.0, 0.5], vec![0.0]).into_iter().map(|d| bx(x + d - 0.14, x + d + 0.14, y - r - 1.0, y - r - 0.2, z + 2.9, z + 4.1)).collect();
    union(&[
        body,
        // its door, toward the room
        diff(&bx(x - 1.1, x + 1.1, y - r - 0.4, y - 1.0, z + 2.3, z + 4.7), &slots),
        cyl(x, y, z + 6.5, 0.95, HW - 3.6 - z - 6.5, cfg.seg(24)),
        cyl(x, y, z + 14.0, 1.25, 0.9, cfg.seg(24)),
        cyl(x, y, z + 24.0, 1.25, 0.9, cfg.seg(24)),
    ])
}

/// Board with pegs inside the back wall, above the window: two hats and a scarf.
fn pegs(cfg: &Cfg) -> Manifold {
    let (yw, z) = (YC + D / 2.0 - T + 0.1, DECK + 23.0);
    let mut parts = vec![bx(-12.0, 4.0, yw - 0.8, yw, z - 0.7, z + 0.7)];
    let r = cfg.pick(0.45, 0.55);
    parts.extend([-10.6, -7.4, -4.2, -1.0, 2.4].map(|x| cyl_y(x, z, r, yw - 2.6, yw - 0.5, 12)));
    for (x, wide) in [(-7.4, 2.4), (2.4, 2.0)] {
        // brim against the wall, crown toward the room
        parts.push(cyl_y(x, z - 0.5, wide, yw - cfg.pick(1.6, 1.9), yw - 0.7, cfg.seg(28)));
        parts.push(hull(&[cyl_y(x, z - 0.5, 0.6 * wide, yw - 2.0, yw - 1.2, 20), cyl_y(x, z - 0.5, 0.45 * wide, yw - 3.3, yw - 3.1, 20)]));
    }
    let t = cfg.pick(0.9, 1.1);
    parts.push(bx(-1.7, -0.9, yw - 0.7 - t, yw - 0.6, z - 5.4, z + 0.5));
    parts.push(bx(-1.0, -0.2, yw - 0.7 - t, yw - 0.6, z - 3.8, z + 0.5));
    union(&parts)
}

/// Boot at the origin on z = 0, its toe toward -Y: 6.5 mm high, 6.5 mm long. `open`: a hollow in the shaft.
fn boot(cfg: &Cfg, open: bool) -> Manifold {
    let e = |c: [f64; 3], r: [f64; 3]| egg(cfg, v(c[0], c[1], c[2]), v(r[0], r[1], r[2]));
    let seg = cfg.seg(24);
    let mut parts = vec![
        hull(&[e([0.0, -2.6, 0.4], [1.45, 1.6, 0.7]), e([0.0, 1.0, 0.4], [1.3, 1.5, 0.7])]),
        hull(&[e([0.0, -2.4, 1.3], [1.2, 1.3, 1.2]), e([0.0, 0.8, 1.8], [1.2, 1.4, 1.6])]),
        cone(0.0, 0.9, 1.4, 1.25, 1.6, 4.6, seg),
        cyl(0.0, 0.9, 5.6, 1.9, 0.9, seg),
    ];
    if !open {
        parts.push(egg(cfg, v(0.0, 0.9, 6.4), v(1.3, 1.3, 0.3)));
    }
    let whole = &union(&parts) ^ &bx(-5.0, 5.0, -6.0, 5.0, 0.0, 10.0);
    // on FDM only the cuff is hollow, because the shaft is too narrow for a wall of 1 mm
    if open { diff(&whole, &[cyl(0.0, 0.9, cfg.pick(4.2, 5.7), cfg.pick(1.1, 0.85), 5.0, seg)]) } else { whole }
}

/// Cloth that hangs from a line at the origin: an outline (x, z), z downward from 0, with two pegs at `pegs`.
fn washing(cfg: &Cfg, outline: &[[f64; 2]], pegs: [f64; 2]) -> Manifold {
    let t = cfg.pick(0.5, 0.65);
    let mut parts = vec![prism_on(outline, -t, t, AXZ, v(0.0, 0.0, 0.0))];
    let (p, out) = (cfg.pick(0.4, 0.5), t + 0.35);
    parts.extend(pegs.map(|x| bx(x - p, x + p, -out, out, -1.2, 1.2)));
    union(&parts)
}

/// The two lines between the posts of the porch: shirt and socks on the left, on the right nothing but the drawers of the ogre.
fn lines(cfg: &Cfg) -> Manifold {
    let z = DECK + 20.0;
    let sag = 0.8;
    let line = |a: f64, b: f64| mooring_line(cfg, [a, POST_Y, z], [b, POST_Y, z], sag);
    // outlines begin a little above the lowest point of the line
    let hang = |m: Manifold, x: f64| m.translate(x, POST_Y, z - 0.35);
    let drawers = [
        [-4.6, 0.6], [4.6, 0.6], [5.1, -4.0], [5.5, -10.6], [0.9, -11.0], [0.45, -5.6], [-0.45, -5.6], [-0.9, -11.0], [-5.5, -10.6], [-5.1, -4.0],
    ];
    let t = cfg.pick(0.5, 0.65);
    let relief = |m: Manifold| m.translate(0.0, -t, 0.0);
    let trousers = union(&[
        washing(cfg, &drawers, [-3.6, 3.6]),
        // waistband, two buttons, a patch on the seat and one on the knee
        relief(bx(-4.6, 4.6, -0.3, 0.1, -1.0, 0.5)),
        relief(cyl_y(0.0, -2.2, cfg.pick(0.45, 0.55), -0.4, 0.1, 16)),
        relief(cyl_y(0.0, -3.8, cfg.pick(0.45, 0.55), -0.4, 0.1, 16)),
        relief(bx(-1.3, 1.3, -0.35, 0.1, -1.2, 1.2).rotate(0.0, 12.0, 0.0).translate(3.0, 0.0, -4.2)),
        relief(bx(-1.1, 1.1, -0.35, 0.1, -1.0, 1.0).rotate(0.0, -9.0, 0.0).translate(-3.1, 0.0, -8.0)),
    ]);
    let shirt = [
        [-1.9, 0.5], [1.9, 0.5], [3.6, -2.4], [2.5, -3.2], [1.9, -2.3], [2.1, -6.2], [-2.1, -6.2], [-1.9, -2.3], [-2.5, -3.2], [-3.6, -2.4],
    ];
    let sock = [[-0.6, 0.7], [0.6, 0.7], [0.6, -2.4], [1.6, -3.0], [1.5, -3.9], [-0.1, -3.9], [-0.6, -3.2]];
    union(&[
        line(POSTS[0], POSTS[1]),
        line(POSTS[2], POSTS[3]),
        hang(trousers, 15.5),
        hang(washing(cfg, &shirt, [-1.3, 1.3]), -18.0),
        hang(washing(cfg, &sock, [-0.1, 0.1]), -13.2),
        hang(washing(cfg, &sock, [-0.1, 0.1]), -10.6),
    ])
}

/// Posts of the porch with the beam that carries the lean-to, tied back to the wall.
fn porch(cfg: &Cfg) -> Manifold {
    let top = lean(YC - POST_Y + 0.8) - 0.15;
    let wall = YC - D / 2.0;
    let mut parts = vec![bx(-24.0, 24.0, POST_Y - 0.8, POST_Y + 0.8, top - 2.0, top)];
    for x in POSTS {
        parts.push(bx(x - 1.0, x + 1.0, POST_Y - 1.0, POST_Y + 1.0, DECK - 0.5, top - 0.5));
        parts.push(bx(x - 1.35, x + 1.35, POST_Y - 1.35, POST_Y + 1.35, DECK - 0.5, DECK + 1.4));
        // knee toward the middle of the bay
        let s = if x < -10.0 || (x > 0.0 && x < 10.0) { 1.0 } else { -1.0 };
        let b = cfg.pick(0.7, 0.8);
        let at = |d: f64, z: f64| bx(x + s * d - 0.5, x + s * d + 0.5, POST_Y - b, POST_Y + b, z, z + 0.4);
        parts.push(hull(&[at(0.7, top - 7.4), at(0.7, top - 6.0), at(4.4, top - 2.2), at(5.6, top - 2.2)]));
    }
    for x in [-23.0, 23.0] {
        let x = x - f64::signum(x) * 0.6;
        parts.push(bx(x - 0.8, x + 0.8, POST_Y, wall + 0.4, top - 2.0, top));
    }
    // what stands on it
    let z = DECK - 0.05;
    let great = boot(cfg, true).scale(1.15, 1.15, 1.15);
    parts.push(great.rotate(0.0, 0.0, -8.0).translate(13.0, -12.2, z));
    parts.push(great.rotate(0.0, 0.0, 14.0).translate(18.0, -12.2, z));
    // the rats at home: one looks out of the shaft, one comes back
    parts.push(rat(cfg, 0.0, 0.0, 0.0, 0.0, 0.65).rotate(0.0, -62.0, 0.0).rotate(0.0, 0.0, -90.0).translate(13.1, -12.2, z + 6.6));
    parts.push(rat(cfg, 21.4, -11.4, DECK, 200.0, 0.75));
    let small = boot(cfg, false).scale(0.5, 0.5, 0.5);
    for (x, a) in [(-20.4, 6.0), (-18.2, -4.0), (-14.8, 10.0), (-12.6, 2.0)] {
        parts.push(small.rotate(0.0, 0.0, a).translate(x, -11.6, z));
    }
    union(&parts)
}

/// Lean-to over the porch, of one piece with the roof; in its frame (ridge along X at y = 0).
fn lean_to(cfg: &Cfg, xe: f64, rng: &mut Rng) -> Manifold {
    let [s0, s1, fall] = LEAN;
    let thick = 2.2;
    let slab = prism(&[[-s0, lean(s0)], [-s0, lean(s0) + thick], [-s1, lean(s1) + thick], [-s1, lean(s1)]], -xe, xe);
    let p = fall.atan();
    let (dir, n) = (v(0.0, p.cos(), p.sin()), v(0.0, -p.sin(), p.cos()));
    let rows = roof_rows(cfg, 2.0 * xe, (s1 - s0) / p.cos(), "shingle", rng, Some(3.8));
    let rows = place(&rows, M3([dir, n, dir.cross(n)]), v(0.0, -s1, lean(s1) + thick));
    &slab + &(&rows ^ &bx(-xe, xe, -s1, -s0, lean(s1), HW + 3.0))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1533);
    let rng = &mut rng;
    let (x, back) = (24.3, 24.0);
    let bed = YC - D / 2.0 + T + 0.1;
    let inner = W / 2.0 - T + 0.05;
    let left = &bunk(cfg, true) + &ogre(cfg);
    let house = union(&[
        // inland: earth to all four edges, no water
        bank(cfg, [-25.2, 25.2, -25.2, 25.2], LAND, 0.3, 1533),
        crib(cfg, [-x, x, PORCH, back], [true; 4], rng),
        planks(cfg, -x, x, PORCH, back, [true, true], rng),
        stair(cfg, [-6.4, 6.4], PORCH, 2.4, 3, LAND),
        walls(cfg, rng),
        porch(cfg),
        lines(cfg),
        left.translate(-inner, bed, DECK - 0.05),
        bunk(cfg, false).mirror([1.0, 0.0, 0.0]).translate(inner, bed, DECK - 0.05),
        stove(cfg),
        pegs(cfg),
        // rain barrel at the foot of the steps
        barrel(cfg, -20.6, -21.0, LAND - 0.4, 2.4, 5.8),
    ]);
    let vent = [window(0.0, HW + 4.0, 5.0, 5.0, false)];
    let (roof, info) = gable_roof(cfg, W, D, HW, rng, 45.0, "shingle", 2.2, 2.0, T, "plank", Some(&vent), None, 3.0, Some(3.8));
    // the pipe: through the roof, a collar on the shakes, and a hat that widens at 45 degrees
    let [sx, sy, _] = STOVE;
    let (y, top) = (sy - YC, info.ridge_top + 4.0);
    let seg = cfg.seg(24);
    let pipe = union(&[
        cyl(sx, y, HW - 2.6, 1.25, top - HW + 2.7, seg),
        cyl(sx, y, HW + 6.0, 2.1, 4.6, seg),
        cone(sx, y, top - 1.3, 1.2, 2.5, 1.3, seg),
        cone(sx, y, top - 0.05, 2.5, 0.6, 1.8, seg),
        cyl(sx, y, top - 5.4, 1.6, 0.9, seg),
    ]);
    let roof = union(&[roof, lean_to(cfg, W / 2.0 + 2.0, rng), pipe]).translate(0.0, YC, 0.0);
    filled(vec![("house", house), ("roof", roof)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }

    /// A 25 mm base stands between the bunks, clear of the front wall and the stove; a figure goes in under the beam of the porch.
    #[test]
    fn a_base_fits() {
        let half = W / 2.0 - T - 0.05 - BUNK[0];
        assert!(half >= 12.5, "{half}");
        let y = YC - D / 2.0 + T + 12.6;
        assert!((STOVE[0]).hypot(STOVE[1] - y) - STOVE[2] >= 12.5);
        assert!(lean(YC - POST_Y + 0.8) - 2.15 - DECK >= 30.0);
        // the bunks fit between the walls, and the roof stays on the plate
        assert!(BUNK[1] + 0.1 <= D - 2.0 * T);
        assert!(YC + D / 2.0 + 2.2 <= 25.2 && LEAN[1] - YC <= 25.2);
    }
}
