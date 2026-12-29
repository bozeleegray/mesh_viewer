//! Haunted Gothic Town (#141), batch 4: Gallows Square (#150), 2x2. Boarded scaffold 14 mm high with a trapdoor under the
//! noose, its lever and a flight of steps; an iron cage on a gibbet, a pillory, a post with proclamations, a coffin.
//!
//! The scaffold is solid on both sides of an open bay under the trapdoor. A 25 mm base stands on the deck beside the post.
//!
//! Units mm, Z up, front = -Y. One print.
use crate::geom::{V3, v};
use crate::kits::capital::relief;
use crate::kits::gothic::{Coffin, ZG, coffin, stair, wet_plate};
use crate::kits::gothic_props::{cage, cage_top, hanging_chain, noose, notice_post, pillory, raven};
use crate::kits::mountain::face_xf;
use crate::kits::ruin_props::{barrel, plan};
use crate::kits::underdark::filled;
use crate::kits::village::{G, arange, bx, cone, cyl, cyl_x, diff, hull, prism, rod, sphere, union};
use crate::kits::village_props::rope_coil;
use crate::kits::village_walls::{brace, planks};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Scaffold [x0, x1, y0, y1] and the top of its deck.
const D: [f64; 4] = [-23.6, 4.8, -1.8, 23.8];
const ZD: f64 = 14.0;
/// Open bay under the trapdoor.
const BAY: [f64; 2] = [-14.6, -5.4];
/// Middle of the trapdoor and half its side.
const TRAP: [f64; 2] = [-10.0, 10.6];
const HT: f64 = 4.4;
/// Underside and top of the gallows' arm.
const ARM: [f64; 2] = [47.4, 50.2];
/// Steps: width in y, foot in x.
const SY: [f64; 2] = [13.6, 23.2];
const SX: f64 = 18.8;
/// Gibbet: x, y of its post, y of the cage.
const GIBBET: [f64; 3] = [20.6, 7.2, -4.2];
/// Cage: radius, height of its bars.
const CAGE: [f64; 2] = [4.2, 12.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(150);
    let rng = &mut rng;
    let dry = [D, [D[1], SX, SY[0], SY[1]], [1.6, 15.0, -18.0, -10.6]];
    let mut parts = vec![
        wet_plate(cfg, G, G, rng, &dry, &[[-5.0, -20.4, 2.8], [18.4, -19.6, 2.3], [-20.4, -7.4, 1.9]], 16),
        scaffold(cfg),
        gallows(cfg),
        gibbet(cfg),
        pillory(cfg).translate(8.2, -14.2, ZG - 0.3),
        notice_post(cfg, rng).rotate(0.0, 0.0, 8.0).translate(-15.6, -13.6, ZG),
        raven(cfg).rotate(0.0, 0.0, -28.0).translate(-15.6, -13.6, ZG + 30.7),
        // the next guest's coffin waits behind the gibbet
        coffin(cfg, 14.0, 5.2, 3.6, Coffin::Done).translate(22.0, 10.6, ZG - 0.2),
        // rain butt by the scaffold, basket of rotten apples before the pillory
        barrel(cfg, 7.8, 9.8, ZG - 0.2, 2.5, 7.0, false),
        rope_coil(cfg, 9.4, 4.0, ZG - 0.1, 2.2, 2),
        apples(cfg, v(-2.4, -10.4, ZG)),
    ];
    for [x, y] in [[4.6, -21.4], [11.0, -22.0]] {
        parts.push(sphere(cfg.pick(0.8, 1.0), 12).translate(x, y, ZG + 0.4));
    }
    filled(vec![("square", union(&parts))])
}

/// Boarded sides, deck with the trapdoor, steps, handrails.
fn scaffold(cfg: &Cfg) -> Manifold {
    let [x0, x1, y0, y1] = D;
    let (g, pitch) = (cfg.pick(0.17, 0.28), cfg.pick(2.4, 3.2));
    let zu = ZD - 2.0;
    let mut parts = vec![
        bx(x0, BAY[0], y0, y1, 1.4, zu + 0.1),
        bx(BAY[1], x1, y0, y1, 1.4, zu + 0.1),
        bx(x0, x1, y1 - 2.4, y1, 1.4, zu + 0.1),
    ];
    // boards of a side of length l from a to b, with corner posts, a rail and a brace
    let side = |a: f64, b: f64, up: f64| {
        let n = cfg.pick(0.5, 0.6);
        union(&[
            planks(a, b, ZG - 0.4, zu, -0.35, 0.3, true, pitch, 0.35),
            bx(a, a + 1.8, -n, 0.3, 1.4, zu + 0.1),
            bx(b - 1.8, b, -n, 0.3, 1.4, zu + 0.1),
            bx(a, b, -n, 0.3, zu - 1.7, zu + 0.1),
            &brace(if up > 0.0 { a + 1.0 } else { b - 1.0 }, ZG + 0.8, if up > 0.0 { b - 1.0 } else { a + 1.0 }, zu - 1.4, 1.6)
                ^ &bx(a, b, -n, 0.3, ZG - 0.4, zu),
        ])
    };
    let on = |m: Manifold, face: &str| face_xf(&m, face, x0, x1, y0, y1);
    let xc = (x0 + x1) / 2.0;
    let (lx, ly) = ((x1 - x0) / 2.0, (y1 - y0) / 2.0);
    parts.extend([
        on(side(x0 - xc, BAY[0] - xc, 1.0), "front"),
        on(side(BAY[1] - xc, x1 - xc, -1.0), "front"),
        on(side(-ly, 0.0, 1.0), "left"),
        on(side(0.0, ly, -1.0), "left"),
        on(side(-lx, 0.0, 1.0), "back"),
        on(side(0.0, lx, -1.0), "back"),
        // the steps cover the rest of the right side
        on(side(-ly, SY[0] - (y0 + y1) / 2.0, 1.0), "right"),
    ]);
    // deck: boards along y, their front ends uneven
    let xs: Vec<f64> = [vec![x0 - 0.6], arange(x0 - 0.6 + pitch, x1 - 0.8, pitch), vec![x1 + 0.6]].concat();
    let deck: Vec<Manifold> = xs.windows(2).enumerate().map(|(k, w)| bx(w[0], w[1], y0 - [0.9, 0.5, 1.2, 0.7][k % 4], y1 + 0.5, zu, ZD)).collect();
    let mut cuts: Vec<Manifold> = xs[1..xs.len() - 1].iter().map(|x| bx(x - g, x + g, y0 - 3.0, y1 + 3.0, ZD - 0.35, ZD + 1.0)).collect();
    // trapdoor: two leaves that meet in the middle; joint all round, no deck joints in it
    let [tx, ty] = TRAP;
    let block = |r: f64, a: f64, b: f64| bx(tx - r, tx + r, ty - r, ty + r, a, b);
    let j = cfg.pick(0.45, 0.6);
    cuts = cuts.iter().map(|c| c - &block(HT, 0.0, 30.0)).collect();
    cuts.push(&block(HT, ZD - 0.8, ZD + 1.0) - &block(HT - j, 0.0, 30.0));
    cuts.push(bx(tx - HT, tx + HT, ty - j / 2.0, ty + j / 2.0, ZD - 0.8, ZD + 1.0));
    cuts.extend([-1.6, 1.6].map(|d| bx(tx + d - g, tx + d + g, ty - HT, ty + HT, ZD - 0.35, ZD + 1.0)));
    parts.push(diff(&union(&deck), &cuts));
    for s in [-1.0, 1.0] {
        for d in [-2.8, 2.8] {
            // strap hinge with its pin on the edge of the hole
            let (a, b) = (ty + s * (HT - 2.4), ty + s * (HT + 1.6));
            parts.push(bx(tx + d - 0.5, tx + d + 0.5, a.min(b), a.max(b), ZD - 0.3, ZD + cfg.pick(0.35, 0.5)));
            parts.push(cyl_x(ty + s * HT, ZD + 0.1, cfg.pick(0.6, 0.75), tx + d - 0.8, tx + d + 0.8, 14));
        }
    }
    // lever in its slotted box
    let (lx, ly) = (-18.2, 19.5);
    let case = &bx(lx - 1.4, lx + 1.4, ly - 2.4, ly + 2.4, ZD - 0.3, ZD + 1.8) - &bx(lx - 0.6, lx + 0.6, ly - 1.7, ly + 1.7, ZD + 0.8, ZD + 3.0);
    let (a, b) = (v(lx, ly + 0.6, ZD + 0.4), v(lx, ly - 2.6, ZD + 10.6));
    parts.extend([case, rod(a, b, cfg.pick(0.6, 0.75), 12), sphere(1.1, 16).translate(b[0], b[1], b[2])]);

    // steps rise toward -X: modeled along y, then turned
    parts.push(stair(SY[0], SY[1], [-SX, ZG - 0.3], [-x1 + 0.2, ZD], 7).rotate(0.0, 0.0, 90.0));
    // open handrails: along the steps, along the back
    let r = cfg.pick(0.65, 0.8);
    let rail = |posts: &[V3], h: f64| {
        let mut m: Vec<Manifold> = posts.iter().map(|p| bx(p[0] - 0.85, p[0] + 0.85, p[1] - 0.85, p[1] + 0.85, p[2] - 0.6, p[2] + h + 0.6)).collect();
        for f in [0.5, 1.0] {
            m.extend(posts.windows(2).map(|w| rod(w[0] + v(0.0, 0.0, h * f), w[1] + v(0.0, 0.0, h * f), r, 12)));
        }
        union(&m)
    };
    let yr = SY[0] + 0.9;
    parts.push(rail(&[v(SX - 1.2, yr, ZG + 1.7), v(12.0, yr, ZG + 5.1), v(x1 - 0.4, yr, ZD)], 9.0));
    let yb = y1 - 0.6;
    parts.push(rail(&[v(-17.6, yb, ZD), v(-7.0, yb, ZD), v(x1 - 0.4, yb, ZD)], 9.0));
    union(&parts)
}

/// Post on the left edge of the deck, arm to the right, struts, noose; a raven waits.
fn gallows(cfg: &Cfg) -> Manifold {
    let [tx, ty] = TRAP;
    let (xa, xb) = (D[0] + 0.2, D[0] + 3.2);
    let [z0, z1] = ARM;
    let h = 1.3;
    // seen from the front: strut under the arm at 45 degrees
    let strut = relief(&[[xb - 0.2, 38.2], [xb - 0.2, 40.8], [xb + 6.4, z0 + 0.2], [xb + 9.0, z0 + 0.2]], 0.95, 0.95).translate(0.0, ty, 0.0);
    let foot = |s: f64| prism(&[[ty + s * 1.3, 23.6], [ty + s * 1.3, 21.4], [ty + s * 6.4, ZD - 0.2], [ty + s * 8.4, ZD - 0.2]], xa + 0.5, xb - 0.5);
    let end = tx + 3.6;
    let mut parts = vec![
        bx(xa, xb, ty - 1.5, ty + 1.5, ZD - 0.4, z1 + 1.4),
        hull(&[bx(xa, xb, ty - 1.5, ty + 1.5, z1 + 1.2, z1 + 1.4), bx(xa + 1.2, xb - 1.2, ty - 0.3, ty + 0.3, z1 + 2.6, z1 + 2.7)]),
        // the arm's end is cut to a slant
        prism(&[[ty - h, z0], [ty + h, z0], [ty + h, z1], [ty - h, z1]], xa + 0.5, end),
        hull(&[bx(end - 0.1, end, ty - h, ty + h, z0, z1), bx(end - 0.1, end + 1.4, ty - h, ty + h, z1 - 0.8, z1)]),
        strut,
        foot(-1.0),
        foot(1.0),
        noose(cfg, v(tx, ty, z0 + 0.3), 11.4),
        raven(cfg).rotate(0.0, 0.0, 16.0).translate(-15.4, ty + 0.3, z1),
    ];
    // turns of the rope over the arm, its end on a cleat at the post
    let e = cfg.pick(0.5, 0.65);
    for d in [-0.95, 0.0, 0.95] {
        parts.push(bx(tx + d - 0.45, tx + d + 0.45, ty - h - e, ty + h + e, z0 - e, z1 + e));
    }
    let xm = (xa + xb) / 2.0;
    parts.push(cyl_x(ty - 1.9, 26.6, cfg.pick(0.6, 0.75), xm - 1.8, xm + 1.8, 14));
    parts.push(bx(xm - 0.6, xm + 0.6, ty - 2.1, ty - 1.3, 25.8, 27.4));
    parts.push(hull(&[-0.7, 0.7].map(|x| sphere(1.0, 14).scale(0.8, 0.75, 1.5).translate(xm + x, ty - 2.0, 26.4))));
    union(&parts)
}

/// Post with an arm to the front, stones round its foot, the cage on its chain.
fn gibbet(cfg: &Cfg) -> Manifold {
    let [x, y, yc] = GIBBET;
    let [z0, z1] = [43.0, 45.4];
    let h = 1.2;
    let drop = 5.0;
    let bottom = z0 - drop - cage_top(CAGE[0], CAGE[1]);
    let stones = (0..7).map(|k| {
        let a = (k as f64 * 360.0 / 7.0 + 10.0).to_radians();
        cone(x + 2.3 * a.cos(), y + 2.3 * a.sin(), ZG - 0.4, 1.35, 0.8, 1.9 + 0.5 * (k % 3) as f64, 7)
    });
    let mut parts: Vec<Manifold> = stones.collect();
    parts.extend([
        bx(x - h, x + h, y - h, y + h, 1.4, z1 + 1.6),
        cone(x, y, z1 + 1.5, 1.3, 0.4, 1.6, 4),
        bx(x - h, x + h, yc - 2.4, y + 0.5, z0, z1),
        prism(&[[y - 1.0, 32.6], [y - 1.0, 35.0], [y - 9.2, z0 + 0.2], [y - 11.0, z0 + 0.2]], x - 0.9, x + 0.9),
        // iron band and hook
        bx(x - h - 0.4, x + h + 0.4, yc - 0.8, yc + 0.8, z0 - 0.4, z1 + 0.4),
        hanging_chain(cfg, v(x, yc, z0 + 0.2), drop + 0.6),
        cage(cfg, CAGE[0], CAGE[1]).rotate(0.0, 0.0, -20.0).translate(x, yc, bottom),
    ]);
    // the sentence, nailed to the post
    let sheet = bx(x - 1.9, x + 1.9, y - h - 0.7, y, 17.0, 22.6);
    let lines = [21.6, 20.5, 19.4].map(|z| bx(x - 1.4, x + 1.4, y - h - 1.5, y - h - 0.4, z - 0.2, z + 0.2));
    parts.push(if cfg.fdm { sheet } else { diff(&sheet, &lines) });
    union(&parts)
}

/// Basket of windfalls for those who throw.
fn apples(cfg: &Cfg, p: V3) -> Manifold {
    let s = cfg.pick(0.85, 1.0);
    let rim = &cyl(0.0, 0.0, 3.0, 2.6, 0.9, 24) - &cyl(0.0, 0.0, 2.6, 1.8, 3.0, 24);
    let mut parts = vec![cone(0.0, 0.0, -0.3, 1.9, 2.5, 3.6, 24), rim];
    let ribs = (0..10).map(|k| {
        let a = (36.0 * k as f64).to_radians();
        rod(v(1.9 * a.cos(), 1.9 * a.sin(), -0.2), v(2.5 * a.cos(), 2.5 * a.sin(), 3.3), cfg.pick(0.35, 0.5), 8)
    });
    parts.extend(ribs);
    for (x, y, z) in [(0.0, 0.0, 4.1), (1.1, 0.3, 3.5), (-0.8, 0.9, 3.5), (-0.4, -1.1, 3.5), (0.8, -1.0, 3.4)] {
        parts.push(sphere(s, 12).translate(x, y, z));
    }
    // a board to stand on beside it
    parts.push(plan(&[[-4.6, -2.0], [-3.0, -2.4], [-2.8, 2.2], [-4.4, 2.4]], -0.3, 0.9));
    union(&parts).translate(p[0], p[1], p[2])
}
