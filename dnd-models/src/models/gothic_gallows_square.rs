//! Haunted Gothic Town (#141), batch 4: Gallows Square (#150), 2x2. Boarded scaffold 14 mm high with a trapdoor under the
//! noose, its lever and a flight of steps; an iron cage on a gibbet, a pillory, a post with proclamations, a coffin.
//!
//! The scaffold is solid on both sides of an open bay under the trapdoor. A 25 mm base stands on the deck beside the post.
//!
//! Detail pass (#2802): the hangman has shown his prisoner how the pillory works and is now locked in it himself. The goblin
//! stands before him on a crate in the hangman's hood, the iron ball still on its ankle, holds the key just out of his reach
//! and eats one of the apples meant for throwing. It has pinned a note to his back.
//!
//! Units mm, Z up, front = -Y. One print.
use crate::geom::{M3, UP, V3, basis, rot, v};
use crate::kits::capital::relief;
use crate::kits::folk::{Gown, Local, Mouth, face, grip, hoop, mouse, shoe, two_bone};
use crate::kits::goblin::{self, Mood};
use crate::kits::gothic::{Coffin, ZG, coffin, stair, wet_plate};
use crate::kits::gothic_props::{cage, cage_top, hanging_chain, noose, notice_post, pillory, raven};
use crate::kits::mountain::face_xf;
use crate::kits::person::open_hand;
use crate::kits::ruin_props::{barrel, plan};
use crate::kits::swamp::crate_box;
use crate::kits::underdark::filled;
use crate::kits::village::{G, arange, bx, cone, cyl, cyl_x, diff, hull, prism, rod, solid, sphere, union};
use crate::kits::village_props::rope_coil;
use crate::kits::village_walls::{brace, planks};
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Func, Op, Prim, Sphere, add, smax, sub};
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
/// Pillory: middle of its foot; top of its step and middle of the holes in its board.
const PILLORY: [f64; 3] = [8.2, -14.2, ZG - 0.3];
const STEP: f64 = PILLORY[2] + 2.2;
const HOLES: f64 = PILLORY[2] + 21.0;
/// Crate that the goblin stands on: middle and size.
const CRATE: [f64; 2] = [-2.6, -19.9];
const CRATE_S: f64 = 5.4;
/// Tail of the mouse on the step.
const MOUSE_TAIL: [[f64; 3]; 3] = [[0.0, 0.7, 0.1], [0.5, 1.3, 0.05], [1.2, 1.4, 0.05]];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(150);
    let rng = &mut rng;
    let dry = [D, [D[1], SX, SY[0], SY[1]], [1.6, 15.0, -18.0, -10.6]];
    let mut parts = vec![
        wet_plate(cfg, G, G, rng, &dry, &[[-5.0, -20.4, 2.8], [18.4, -19.6, 2.3], [-20.4, -7.4, 1.9]], 16),
        scaffold(cfg),
        gallows(cfg),
        gibbet(cfg),
        pillory(cfg).translate(PILLORY[0], PILLORY[1], PILLORY[2]),
        notice_post(cfg, rng).rotate(0.0, 0.0, 8.0).translate(-15.6, -13.6, ZG),
        raven(cfg).rotate(0.0, 0.0, -28.0).translate(-15.6, -13.6, ZG + 30.7),
        // the next guest's coffin waits behind the gibbet
        coffin(cfg, 14.0, 5.2, 3.6, Coffin::Done).translate(22.0, 10.6, ZG - 0.2),
        // rain butt by the scaffold, basket of rotten apples before the pillory
        barrel(cfg, 7.8, 9.8, ZG - 0.2, 2.5, 7.0, false),
        rope_coil(cfg, 9.4, 4.0, ZG - 0.1, 2.2, 2),
        apples(cfg, v(-2.4, -10.4, ZG)),
        // these draw no random numbers, so everything else stays as it was
        crate_box(cfg, CRATE[0], CRATE[1], ZG - 0.1, CRATE_S, 0.0),
        sculpted(cfg, &hangman(cfg)),
        sculpted(cfg, &prisoner(cfg)),
        sculpted(cfg, &mouse(cfg, &Local::new(v(11.2, -17.2, STEP - 0.05), rot(0.0, 0.0, -35.0), 1.25), &MOUSE_TAIL)),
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

// ---------------------------------------------------------------- the hangman, the prisoner and the key

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The hangman's head, before the board and turned to the goblin.
fn hangman_head() -> Local {
    Local::new(v(PILLORY[0], -17.3, HOLES + 0.6), rot(0.0, 0.0, -22.0), 1.1)
}

/// He stands behind the pillory, one foot braced on its step. Neck and wrists fill the holes of the board.
fn hangman(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(PILLORY[0], 0.0, 0.0), M3::ID, 1.0);
    let thin = cfg.pick(0.38, 0.5);
    // the trunk leans forward: along it, and out of the back
    let (up, back) = (v(0.0, -0.347, 0.938), v(0.0, 0.938, 0.347));
    let mut o = vec![
        add(k.ell([0.0, -5.9, 14.0], [2.9, 2.4, 2.4]), 0.0),
        add(k.cone([0.0, -5.9, 14.5], [0.0, -7.6, 18.6], 2.5, 2.9), 0.5),
        add(k.ell([0.0, -7.9, 18.9], [3.6, 2.4, 2.6]), 0.6),
        add(k.cone([0.0, -8.9, 20.0], [0.0, -11.6, 21.7], 2.3, 2.0), 0.6),
        add(k.cone([0.0, -11.4, 21.8], [0.0, -15.6, HOLES + 0.2], 2.05, 2.05), 0.3),
        // collar of the jerkin, belt
        add(hoop(k.p(0.0, -10.6, 21.1), v(0.0, -0.85, 0.53), 2.1, thin), 0.12),
        add(hoop(k.p(0.0, -6.15, 15.2), up, 2.62, cfg.pick(0.45, 0.55)), 0.06),
    ];
    // left foot on the ground, right foot against the pillory
    for (s, ankle) in [(1.0, k.p(2.1, -6.6, ZG + 1.0)), (-1.0, k.p(-2.0, -10.0, STEP + 1.06))] {
        let hip = k.p(1.5 * s, -5.9, 13.6);
        let (knee, ankle) = two_bone(hip, ankle, 5.7, 5.5, v(0.12 * s, -1.0, 0.0));
        o.push(add(Cone(hip, knee, 1.75, 1.4), 0.25));
        o.push(add(Cone(knee, ankle, 1.35, 1.05), 0.2));
        o.push(add(hoop(ankle.lerp(knee, 0.3), knee - ankle, 1.15, thin), 0.1)); // top of the boot
        o.extend(shoe(ankle, v(0.15 * s, -1.0, 0.0), 0.95));
    }
    for s in [-1.0, 1.0] {
        // bare forearm out of a rolled sleeve, level through the board
        let (sh, elbow, wrist) = (k.p(3.3 * s, -7.3, 18.9), k.p(4.3 * s, -9.9, 22.0), k.p(3.7 * s, -15.7, HOLES + 0.2));
        o.push(add(Cone(sh, sh.lerp(elbow, 0.75), 1.7, 1.45), 0.4));
        o.push(add(hoop(sh.lerp(elbow, 0.78), elbow - sh, 1.25, cfg.pick(0.42, 0.5)), 0.1));
        o.push(add(Cone(sh, elbow, 1.3, 1.15), 0.1));
        o.push(add(Cone(elbow, wrist, 1.2, 1.0), 0.15));
        // his right hand reaches for the key, the left one has given up
        let (palm, fingers, inside, curl) = if s < 0.0 {
            (v(4.5, -16.65, HOLES + 0.3), v(-0.3, -1.0, 0.0), v(1.0, 0.0, 0.0), 0.2)
        } else {
            (v(11.75, -16.5, HOLES - 0.95), v(0.0, -0.35, -1.0), v(0.0, 1.0, 0.0), 0.3)
        };
        o.push(add(Cone(wrist, palm, 0.85, 0.6), 0.2));
        o.extend(open_hand(cfg, palm, fingers, inside, 1.0, curl, 0.45, s > 0.0));
    }
    // the note on his back
    let note = Local::new(k.p(0.0, -7.2, 17.5) + back * 2.75, M3([v(1.0, 0.0, 0.0), back, up]), 1.0);
    let t = cfg.pick(0.35, 0.5);
    o.push(add(note.cuboid([0.0, 0.0, 0.0], [1.3, t, 1.7], 0.08), 0.03));
    o.push(add(note.sphere([0.0, t, 1.2], cfg.pick(0.36, 0.5)), 0.03));
    if !cfg.fdm {
        for (z, w) in [(0.45, 0.9), (-0.2, 0.9), (-0.85, 0.4)] {
            o.push(sub(note.cone([-0.9, t + 0.04, z], [w, t + 0.04, z], 0.15, 0.15), 0.03));
        }
    }

    // bald head: clenched teeth, big mustache, brows drawn together
    let h = hangman_head();
    o.extend(face(cfg, &h, Mouth::Grit, (-0.15, -0.03), (0.6, 0.5), 0.0));
    for s in [-1.0, 1.0] {
        let hair = cfg.pick(0.34, 0.46);
        o.push(add(h.tube(&[[0.12 * s, -2.3, -0.92], [0.9 * s, -2.12, -1.0], [1.45 * s, -1.75, -1.6], [1.6 * s, -1.6, -2.3]], &[hair, hair + 0.08, hair, hair - 0.04]), 0.08));
        o.push(add(h.tube(&[[0.28 * s, -2.15, 0.5], [0.8 * s, -2.12, 0.74], [1.35 * s, -1.75, 0.88]], &[cfg.pick(0.32, 0.46)]), 0.08));
    }
    // one apple has hit already
    o.push(add(h.ell([0.4, -0.4, 2.3], [1.05, 0.95, 0.5]), 0.1));
    o.push(add(h.cone([0.5, -0.2, 2.5], [0.85, 0.0, 3.3], cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.06));
    for (x, z) in [(0.0, 1.5), (0.95, 1.2)] {
        o.push(add(h.tube(&[[0.4, -1.0, 2.2], [0.6 * x + 0.1, -1.6, 1.8], [x, -1.85, z]], &[0.4, 0.34, cfg.pick(0.36, 0.46)]), 0.1));
    }
    o
}

/// The goblin on its crate, soles at the origin; it looks at the hangman.
fn prisoner_place() -> Local {
    Local::new(v(CRATE[0], CRATE[1], ZG - 0.1 + 0.85 * CRATE_S - 0.1), rot(0.0, 0.0, 106.0), 1.0)
}

/// The key, upright in the goblin's right hand: the hand at the origin, the bit at the top toward +y of the frame.
fn key_place() -> Local {
    Local::new(v(1.8, -21.4, 20.3), basis(v(0.15, 0.25, 0.95), v(0.3, -1.0, 0.0)), 1.0)
}

fn prisoner(cfg: &Cfg) -> Vec<Op> {
    let k = prisoner_place();
    let deep = cfg.pick(0.12, 0.0);
    let shirt = Gown {
        rows: vec![
            [2.5, 2.1, 1.85, 0.0, 0.1],
            [4.4, 1.8, 1.65, 0.0, 0.05],
            [6.2, 1.7, 1.6, 0.0, -0.05],
            [8.0, 1.8, 1.35, 0.0, 0.0],
            [9.2, 1.05, 0.9, 0.0, -0.05],
        ],
        folds: move |a: f64, z: f64| deep * (7.0 * a).cos() * ((4.6 - z) / 2.0).clamp(0.0, 1.0),
        frame: k,
    };
    // the stripes of a convict
    let stripes = cfg.choose(vec![3.3, 4.5, 5.7, 6.9], vec![3.5, 5.2, 6.9]).into_iter().map(|z| add(shirt.band(0.0, 360.0, z, 0.0, cfg.pick(0.26, 0.38)), 0.05)).collect::<Vec<_>>();
    let mut o = vec![add(shirt, 0.0)];
    o.extend(stripes);
    o.push(add(k.cone([0.0, 0.0, 8.6], [0.0, -0.25, 10.4], 0.9, 0.85), 0.2));
    let toe = cfg.r_feature(0.38);
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.85 * s, 0.05, 3.2], [1.0 * s, 0.1, 0.7], 0.78, 0.62), 0.12));
        o.push(add(k.ell([1.05 * s, -0.55, 0.3], [0.8, 1.45, 0.9]), 0.2));
        for d in cfg.choose(vec![-0.5, 0.0, 0.5], vec![-0.42, 0.42]) {
            o.push(add(k.cone([1.05 * s + d, -1.5, 0.25], [1.1 * s + 1.35 * d, -2.5, 0.2], 0.48, toe), 0.08));
        }
    }
    o.extend(ball_and_chain(cfg, k.p(-1.0, 0.1, 1.25)));

    // right arm: the key
    let key = key_place();
    let axis = key.dir(0.0, 0.0, 1.0);
    let r = cfg.pick(0.42, 0.55);
    o.push(add(key.cone([0.0, 0.0, -1.9], [0.0, 0.0, 3.5], r, r), 0.0));
    o.push(add(hoop(key.p(0.0, 0.0, -2.8), key.dir(1.0, 0.0, 0.0), 1.05, cfg.pick(0.38, 0.5)), 0.05));
    o.push(add(hoop(key.p(0.0, 0.0, 1.75), axis, r, cfg.pick(0.3, 0.4)), 0.04));
    o.push(add(key.cuboid([0.0, 0.95, 2.75], [cfg.pick(0.38, 0.5), 0.95, 0.75], 0.08), 0.04));
    o.push(sub(key.cuboid([0.0, 1.7, 2.75], [1.0, 0.45, cfg.pick(0.2, 0.28)], 0.02), 0.02));
    let out = v(-1.0, -0.2, 0.0).perp(axis);
    o.extend(grip(cfg, key.c, axis, out, r - 0.04, 0.95, 1.0));
    let hand = key.c + out * 1.1;
    let shoulder = k.p(-1.6, 0.0, 8.4);
    let (elbow, wrist) = two_bone(shoulder, hand, 3.7, 3.5, v(0.3, -1.0, -0.2));
    o.extend([add(Sphere(shoulder, 0.95), 0.25), add(Cone(shoulder, elbow, 0.92, 0.85), 0.2), add(Cone(elbow, wrist, 0.62, 0.52), 0.1)]);
    o.push(add(Cone(wrist, key.c + out * 0.8, 0.52, 0.5), 0.15));

    // left arm: an apple with a bite out of it, before its mouth
    let palm = k.dir(0.0, -0.2, 1.0);
    let apple = k.p(1.3, -3.4, 8.9);
    let c = apple - palm * 1.2;
    let fwd = k.dir(-0.5, -1.0, 0.1).perp(palm).unit();
    o.push(add(Sphere(apple, 1.05), 0.0));
    o.push(sub(Sphere(apple + k.dir(-0.5, 0.45, 0.75) * 1.1, 0.55), 0.04));
    let stem = cfg.r_feature(0.3);
    o.push(add(Cone(apple + k.dir(0.3, -0.4, 1.0) * 0.8, apple + k.dir(0.4, -0.5, 1.0) * 1.6, stem, stem), 0.04));
    o.extend(open_hand(cfg, c, fwd, palm, 0.95, 0.5, 0.5, true));
    let shoulder = k.p(1.6, 0.0, 8.4);
    let (elbow, wrist) = two_bone(shoulder, c - fwd * 0.95, 3.2, 3.0, k.dir(1.0, 0.3, -1.0));
    o.extend([add(Sphere(shoulder, 0.95), 0.25), add(Cone(shoulder, elbow, 0.92, 0.85), 0.2), add(Cone(elbow, wrist, 0.62, 0.52), 0.1)]);
    o.push(add(Cone(wrist, c, 0.52, 0.45), 0.15));

    let head = Local::new(k.p(0.0, -0.3, 11.5), k.r * rot(-8.0, 0.0, 0.0), 0.95);
    o.extend(goblin::head(cfg, &head, Mood::Grin, [4.3, 1.2, 0.2]));
    o.extend(hood(cfg, &head));
    o
}

/// The hangman's hood, far too large for a goblin: over its eyes, with the ears through the cloth and nose and grin below.
fn hood(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let l = *h;
    let bag = crate::union![0.8;
        l.ell([0.0, 0.25, 0.5], [2.5, 2.5, 2.35]),
        l.ell([0.0, 0.9, -1.7], [2.05, 1.8, 1.5]),
        l.vine(&[[0.0, 0.6, 2.0], [-0.4, 1.6, 3.4], [-0.9, 2.9, 3.3], [-1.1, 3.6, 2.4]], &[1.5, 1.05, 0.75, 0.55])
    ];
    let (lo, hi) = bag.bbox();
    // the hem runs from under the eyes down to the nape
    let (hem, down) = (l.p(0.0, -2.5, -0.3), l.dir(0.0, -0.52, -1.0));
    let mut o = vec![add(Func(move |p: V3| smax(bag.at(p), (p - hem).dot(down), 0.25), lo, hi), 0.08)];
    for s in [-1.0, 1.0] {
        // eye holes, the eyes deep in them
        o.push(sub(l.ell([0.95 * s, -2.3, 0.6], [0.72, 0.75, 0.62]), 0.08));
        o.push(add(l.sphere([0.92 * s, -1.55, 0.55], 0.66), 0.03));
        o.push(sub(l.sphere([0.9 * s, -2.22, 0.55], cfg.pick(0.24, 0.3)), 0.03));
        if !cfg.fdm {
            // creases from the crown
            o.push(sub(l.vine(&[[0.7 * s, -0.6, 2.75], [1.5 * s, -1.0, 2.05], [2.2 * s, -1.05, 1.0]], &[0.08, 0.16, 0.08]), 0.1));
        }
    }
    o
}

/// Shackle on the ankle at a, a chain over the edge of the crate and the iron ball in the puddle.
fn ball_and_chain(cfg: &Cfg, a: V3) -> Vec<Op> {
    let top = ZG - 0.1 + 0.85 * CRATE_S;
    let ball = v(CRATE[0] - 5.5, CRATE[1] - 0.1, ZG + 1.05);
    let (r, t) = cfg.choose((0.5, 0.34), (0.62, 0.48));
    let mut o = vec![add(hoop(a, UP, 0.8, cfg.pick(0.38, 0.5)), 0.05), add(Sphere(ball, 1.7), 0.05)];
    let way = [a + v(-0.9, 0.0, -0.1), v(CRATE[0] - 3.2, a[1] + 0.2, top + 0.5), v(CRATE[0] - 4.6, a[1] + 0.5, top - 0.5), ball + UP * 1.6];
    let mut turn = false;
    for w in way.windows(2) {
        let (d, n) = (w[1] - w[0], ((w[1] - w[0]).len() / (1.7 * r)).ceil());
        let side = d.cross(UP).unit();
        for i in 0..n as usize {
            o.push(add(hoop(w[0] + d * (i as f64 / n), if turn { side } else { side.cross(d) }, r, t), 0.03));
            turn = !turn;
        }
    }
    o.push(add(hoop(ball + UP * 1.7, v(0.0, 1.0, 0.0), r, t), 0.05));
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn whole(name: &str, m: &Manifold, fdm: bool) {
        let bodies: Vec<_> = m.decompose().iter().filter(|b| b.volume() > 0.01).map(bounds).collect();
        assert_eq!(bodies.len(), 1, "{name}, fdm {fdm}: {bodies:.1?}");
    }

    /// Only neck and wrists of the hangman are in the board, his feet stand on the ground and the step, and the key is near
    /// his fingers but not in them.
    #[test]
    fn the_hangman_is_locked_in() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let (man, goblin) = (sculpted(cfg, &hangman(cfg)), sculpted(cfg, &prisoner(cfg)));
            whole("hangman", &man, fdm);
            whole("goblin", &goblin, fdm);

            let frame = pillory(cfg).translate(PILLORY[0], PILLORY[1], PILLORY[2]);
            let held = &(&man ^ &frame) ^ &bx(-G, G, -G, G, STEP + 1.0, 60.0);
            let e = bounds(&held);
            assert!(held.volume() > 0.2, "not held, fdm {fdm}");
            assert!(e[0] > 2.9 && e[3] < 13.5 && e[2] > HOLES - 3.0 && e[5] < HOLES + 2.8, "in the board {e:.2?}, fdm {fdm}");
            assert!((&(&man ^ &frame) ^ &bx(-G, G, -G, G, 0.0, STEP + 0.5)).volume() > 0.1, "no foot on the step, fdm {fdm}");
            let e = bounds(&man);
            assert!(e[2] > 1.4 && e[2] < ZG - 0.05 && e[1] > -G, "hangman {e:.2?}, fdm {fdm}");
            let hit = &man ^ &scaffold(cfg);
            assert!(hit.volume() < 1e-6, "in the scaffold {:.2?}, fdm {fdm}", bounds(&hit));

            // a gap that prints, also where the goblin leans in
            for d in [0.0, 0.8] {
                let hit = &man ^ &goblin.translate(d, d, 0.0);
                assert!(hit.volume() < 1e-6, "{d} mm nearer they touch: {:.2?}, fdm {fdm}", bounds(&hit));
            }
            assert!((&goblin ^ &frame).volume() < 1e-6, "goblin in the pillory, fdm {fdm}");
            let stand = crate_box(cfg, CRATE[0], CRATE[1], ZG - 0.1, CRATE_S, 0.0);
            assert!((&goblin ^ &stand).volume() > 0.1, "goblin floats, fdm {fdm}");
            let e = bounds(&goblin);
            assert!(e[1] > 0.3 - G && e[2] > 1.0 && e[2] < ZG - 0.4, "goblin {e:.2?}, fdm {fdm}");
        }
    }
}
