//! Storm Chapel (#1546), 2x3. Pieces: chapel, roof.
//!
//! The garrison prays here for calm seas. The altar is the prow of a ship that comes out of the rear wall, the drowned have their
//! tablets between the lancets, and the storm bell hangs in a bell-cote over the front gable, which lifts off with the roof. The
//! chapel could not pay for an eagle lectern, so a pelican does the work. One of the boots at the door is taken.
use crate::geom::{M3, linspace, rot, v};
use crate::kits::capital::{FACES, bell, faced_shell, xz_prism};
use crate::kits::coast::gull;
use crate::kits::gothic::pew;
use crate::kits::isle::{EDGE, YARD, beast_spout, iron_chain, pits};
use crate::kits::isle_house::{anchor, ashlar, boots, buttress, tablet, toy_ship, trident, yard};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::place::Local;
use crate::kits::underdark::{filled, lathe};
use crate::kits::village::{G, Opening, T, at, bx, ccw, chain, cyl, diff, field, hull, make_room, rod, section, solid, sphere, union};
use crate::kits::village_walls::{gable_roof, pointed_shape};
use crate::rng::Rng;
use crate::sdf::{add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// Half the width of the nave, its front and its rear face, its middle, and the head of its walls.
const X: f64 = 18.0;
const YF: f64 = -30.0;
const YB: f64 = 33.0;
const YC: f64 = 0.5 * (YF + YB);
const HEAD: f64 = 37.0;
/// Floor of the choir, and where it begins.
const CHOIR: f64 = YARD + 1.2;
const STEP: f64 = 14.0;
/// Middles of the bays with the lancets, and of the piers between them, from the front.
const BAYS: [f64; 4] = [-20.0, -6.0, 8.0, 22.0];
const PIERS: [f64; 5] = [-28.2, -13.0, 1.0, 15.0, 31.2];
/// Rows of pews: their backs.
const PEWS: [f64; 3] = [-2.0, 3.6, 9.2];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1546);
    let mut pieces = vec![("chapel", chapel(cfg, &mut rng)), ("roof", roof(cfg, &mut rng))];
    make_room(&mut pieces, "chapel", "roof", 60.0, 80.0);
    filled(pieces)
}

/// Pointed opening without a mullion.
fn lancet(u: f64, z0: f64, w: f64, h: f64) -> Opening {
    Opening { kind: "pointed_door", u, z0, w, h, shutters: false, leaf: "", carve: false }
}

/// A part made for a wall that looks to -Y, on a face of the chapel.
fn on(m: &Manifold, face: &str) -> Manifold {
    face_xf(m, face, -X, X, YF, YB)
}

fn chapel(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let side = |s: f64| BAYS.map(|y| lancet(s * (y - YC), 13.0, 2.6, 18.0)).to_vec();
    let ops = [
        ("front", vec![Opening { leaf: "both", ..lancet(0.0, YARD, 12.0, 31.0) }]),
        ("right", side(1.0)),
        ("back", vec![lancet(0.0, 17.0, 3.0, 17.0), lancet(-7.5, 16.0, 2.6, 15.0), lancet(7.5, 16.0, 2.6, 15.0)]),
        ("left", side(-1.0)),
    ];
    let shell = faced_shell(cfg, -X, X, YF, YB, YARD - 0.4, HEAD, YARD, &ops, Some(&ashlar(cfg, YARD, HEAD)), rng, &FACES, "stone");
    let nave = &union(&flag_joints(cfg, -X, X, YF, STEP, YARD, rng, 5.5, &[])) ^ &bx(-X + T, X - T, YF + T, STEP, 0.0, 10.0);
    let choir = &union(&flag_joints(cfg, -X, X, STEP, YB, CHOIR, rng, 5.5, &[])) ^ &bx(-X + T, X - T, STEP + 0.6, YB - T, 0.0, 10.0);
    let floor = &bx(-X + T - 0.1, X - T + 0.1, STEP, YB - T + 0.1, YARD - 0.2, CHOIR) - &choir;
    let salt = |u: f64, z: f64| (v(X + 0.2, u, z), v(1.0, 0.0, 0.0));
    let worn = pits(cfg, &salt, [YF + 2.0, YB - 2.0], [5.0, 35.0], cfg.choose(16, 7), rng);
    let mut out = vec![
        yard(cfg, [G - EDGE, 1.5 * G - EDGE], [-X, X, YF, YB], rng),
        diff(&shell, &[nave, worn]),
        floor,
    ];
    let pier = buttress(3.2, 4.4, HEAD - 5.4);
    for y in PIERS {
        out.push(on(&pier.translate(y - YC, 0.0, 0.0), "right"));
        out.push(on(&pier.translate(YC - y, 0.0, 0.0), "left"));
    }
    for x in [-16.3, 16.3] {
        out.push(on(&buttress(3.2, 3.4, HEAD - 5.4).translate(x, 0.0, 0.0), "front"));
        out.push(on(&buttress(3.2, 3.4, HEAD - 5.4).translate(x, 0.0, 0.0), "back"));
    }
    out.extend(inside(cfg));
    out.extend(outside(cfg));
    union(&out)
}

/// Prow of a ship, at the origin on a wall that looks to -Y: 11 deep and 9.8 high at the rail, a figurehead over it.
fn prow(cfg: &Cfg) -> Manifold {
    let plan = |b: f64, l: f64, z: f64, h: f64| {
        let side = |t: f64| [t.signum() * b * (1.0 - (1.0 - t.abs()).powi(2)), -l * (1.0 - t.abs())];
        let mut p: Vec<[f64; 2]> = linspace(-1.0, 1.0, 17).map(side).collect();
        p.extend([[b, 0.4], [-b, 0.4]]);
        Manifold::extrude(&section(&ccw(&p)), h).translate(0.0, 0.0, z)
    };
    // half-breadth and length of the hull at the height z
    let hull_at = |z: f64| (2.8 + 0.42 * z, 7.0 + 0.44 * z);
    let ring = |z: f64, h: f64, g: f64| {
        let (b, l) = hull_at(z);
        plan(b + g, l + g, z, h)
    };
    let mut out = vec![hull(&[ring(-0.3, 0.02, 0.0), ring(9.0, 0.02, 0.0)])];
    // strakes that lap over each other, and the rail round the altar
    for z in linspace(1.2, 7.2, 5) {
        out.push(hull(&[ring(z, 0.02, 0.05), ring(z + 0.5, 0.02, 0.35), ring(z + 1.0, 0.02, 0.0)]));
    }
    out.push(hull(&[ring(8.4, 0.02, 0.0), ring(9.0, 0.8, 0.6)]));
    let deck = plan(hull_at(9.0).0 - 0.4, hull_at(9.0).1 - 0.8, 9.2, 2.0);
    let (r, s) = (0.8, cfg.seg(20));
    let stem = [v(0.0, -6.9, 0.2), v(0.0, -8.9, 4.4), v(0.0, -10.9, 8.8), v(0.0, -11.9, 11.6)];
    union(&[
        diff(&union(&out), &[deck]),
        chain(&stem, &[r], s),
        beast_spout(cfg).rotate(-8.0, 0.0, 0.0).translate(0.0, -11.9, 12.2),
    ])
}

/// The pelican that stands in for an eagle: on a ball over a column, facing -Y, a book on its wings. 9 mm from its feet to its head.
fn pelican(cfg: &Cfg) -> Manifold {
    let k = Local::new(v(0.0, 0.0, 6.6), M3::ID, 1.0);
    let thin = cfg.pick(0.42, 0.55);
    let mut o = vec![
        add(k.ell([0.0, 0.5, 2.5], [1.6, 2.1, 1.8]), 0.0),
        add(k.cone([0.0, 1.9, 2.0], [0.0, 3.2, 1.2], 0.9, 0.55), 0.4), // tail
        add(k.vine(&[[0.0, -0.9, 3.2], [0.0, -1.9, 4.2], [0.0, -1.5, 5.6], [0.0, -1.7, 6.9]], &[1.1, 0.8, 0.65, 0.7]), 0.4),
        add(k.ell([0.0, -1.9, 7.3], [0.85, 1.05, 0.85]), 0.25),
        // the long bill rests on the breast, the pouch under it
        add(k.cone([0.0, -2.6, 7.1], [0.0, -3.5, 3.0], 0.5, 0.4), 0.15),
        add(k.cone([0.0, -2.1, 6.2], [0.0, -2.8, 3.6], 0.5, 0.75), 0.2),
        // tuft at the back of the head
        add(k.cone([0.0, -1.1, 7.7], [0.0, 0.0, 7.5], 0.45, thin), 0.15),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.7 * s, 0.4, 1.2], [0.75 * s, 0.1, -0.3], 0.5, 0.5), 0.15));
        o.push(add(k.ell([0.75 * s, -0.4, -0.3], [0.6, 0.9, 0.45]), 0.1));
        // wings held out under the book
        o.push(add(k.cone([1.0 * s, 0.7, 3.2], [3.1 * s, 1.3, 5.0], 1.1, 0.75), 0.3));
        o.push(add(k.cone([3.0 * s, 1.2, 4.9], [3.7 * s, 2.0, 3.4], 0.65, thin), 0.2));
        // half shut eyes: it has heard this sermon before
        o.push(add(k.sphere([0.68 * s, -2.3, 7.5], 0.4), 0.05));
        if !cfg.fdm {
            o.push(sub(k.cone([1.2 * s, -2.9, 7.4], [1.2 * s, -1.8, 7.4], 0.14, 0.14), 0.02));
        }
    }
    let s = cfg.seg(32);
    let column = [[0.0, -0.3], [2.3, -0.3], [2.3, 0.6], [1.0, 1.7], [0.9, 3.8], [1.6, 4.6], [0.0, 5.4]];
    let mut out = vec![solid(field(cfg, &o, cfg.vox(0.1), 0.6)), lathe(cfg, &column, 0.0, 0.0, 0.0, 32), at(&sphere(1.5, s), v(0.0, 0.0, 5.4))];
    // the open book leans toward the reader behind it
    for q in [-1.0, 1.0] {
        let page = bx(-1.9, 1.9, -1.5, 1.7, -0.6, 0.5);
        let g = 0.16;
        let lines = union(&[-0.7, 0.0, 0.7].map(|y| bx(-1.2, 1.2, y - g, y + g, 0.25, 1.0)));
        let page = if cfg.fdm { page } else { &page - &lines };
        out.push(crate::kits::village::place(&page, rot(-14.0, 0.0, 0.0) * rot(0.0, -7.0 * q, 0.0), v(1.75 * q, 1.5, 12.5)));
    }
    union(&out)
}

fn inside(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(24);
    let (wall, rear) = (X - T, YB - T);
    let mut out = vec![at(&prow(cfg), v(0.0, rear, CHOIR)), at(&pelican(cfg), v(-9.4, STEP + 4.4, CHOIR))];
    // on the altar: a votive ship and two candles
    let deck = CHOIR + 9.1;
    out.push(at(&toy_ship(cfg, 0.75), v(-0.3, rear - 3.4, deck)));
    for x in [-3.9, 3.9] {
        let candle = [[0.0, -0.2], [1.2, -0.2], [1.2, 0.4], [0.6, 1.0], [0.6, 4.2], [cfg.pick(0.35, 0.5), 4.6], [0.0, 5.6]];
        out.push(lathe(cfg, &candle, x, rear - 1.7, deck, 24));
    }
    // offerings before the prow: shells of candle ends on a step
    let (rim, wick) = (cfg.pick(0.5, 0.8), cfg.pick(0.45, 0.5));
    let light = [[0.0, -0.2], [1.1, -0.2], [1.4, 0.8], [1.0, 0.8], [0.7, rim], [wick, rim], [wick, 1.5], [0.0, 2.2]];
    out.extend([[8.0, 24.6], [10.6, 25.8], [9.6, 22.4]].map(|[x, y]| lathe(cfg, &light, x, y, CHOIR, 20)));
    for y in PEWS {
        out.extend([-1.0, 1.0].map(|q| at(&pew(cfg, 10.8), v(10.4 * q, y, YARD - 0.05))));
    }
    // the drowned, and the one who came back
    for (i, y) in PIERS[1..4].iter().enumerate() {
        out.push(tablet(cfg, 0.0, 14.0, i % 3, i == 1).rotate(0.0, 0.0, -90.0).translate(wall, *y, 0.0));
        out.push(tablet(cfg, 0.0, 14.0, (i + 1) % 3, false).rotate(0.0, 0.0, 90.0).translate(-wall, *y, 0.0));
    }
    // an old helm over a tablet
    let spoke = cfg.pick(0.45, 0.6);
    let c = v(-wall + 0.6, PIERS[2], 29.3);
    let wheel = crate::kits::village::torus(2.6, cfg.pick(0.55, 0.65), 12, cfg.seg(40)).rotate(0.0, 90.0, 0.0);
    out.push(at(&wheel, c));
    out.push(at(&sphere(1.0, s), c));
    for a in [0.0, 45.0, 90.0, 135.0f64] {
        let d = v(0.0, a.to_radians().cos(), a.to_radians().sin()) * 3.9;
        out.push(rod(c - d, c + d, spoke, 14));
    }
    out
}

/// Before the door: the boots of the congregation, an anchor for those without a grave, the arms of the fortress behind.
fn outside(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(20);
    let mut out: Vec<Manifold> = [[-12.4, -33.6, 6.0], [-8.6, -33.4, -9.0], [9.4, -33.5, 4.0]]
        .iter()
        .map(|&[x, y, a]| at(&boots(cfg).rotate(0.0, 0.0, a), v(x, y, YARD - 0.02)))
        .collect();
    // a crab has moved into the last pair
    let c = v(9.4 - 0.95, -33.5, YARD + 3.4);
    let egg = |x: f64, y: f64, z: f64, a: f64, b: f64, h: f64| sphere(1.0, s).scale(a, b, h).translate(c[0] + x, c[1] + y, c[2] + z);
    out.push(egg(0.0, 0.0, 0.3, 1.5, 1.1, 0.8));
    let (arm, claw) = (cfg.pick(0.4, 0.5), cfg.pick(0.35, 0.5));
    for q in [-1.0, 1.0] {
        let p = |x: f64, y: f64, z: f64| c + v(q * x, y, z);
        out.push(chain(&[p(1.1, -0.2, 0.3), p(2.0, -0.7, 0.7), p(1.7, -1.1, 1.6)], &[0.05 + arm, arm, 0.5], 14));
        out.push(hull(&[at(&sphere(0.55, 14), p(1.7, -1.1, 1.7)), at(&sphere(claw, 12), p(1.3, -1.2, 2.7))]));
        out.push(hull(&[at(&sphere(cfg.pick(0.45, 0.5), 14), p(1.9, -1.1, 1.8)), at(&sphere(claw, 12), p(cfg.pick(2.3, 2.6), -1.2, 2.6))]));
        out.push(rod(p(0.4, -0.7, 0.7), p(0.45, -0.9, 1.5), cfg.pick(0.32, 0.5), 12));
    }
    // the anchor on its stone, with the end of its chain
    let foot = v(-21.0, -34.4, YARD);
    out.push(hull(&[bx(-24.6, -17.4, -36.6, -32.2, YARD - 0.2, YARD + 1.0), bx(-24.0, -18.0, -36.0, -32.8, YARD + 1.5, YARD + 1.6)]));
    out.push(at(&anchor(cfg, 9.6), foot + v(0.0, 0.0, 1.2)));
    let line = [v(-21.0, -34.4, YARD + 9.6), v(-20.2, -35.6, YARD + 5.0), v(-19.4, -35.8, YARD + 1.9)];
    out.push(iron_chain(cfg, &line, v(0.0, -1.0, 0.0)));
    // rain butt at the front right corner
    out.push(crate::kits::mountain::barrel(cfg, 21.6, -33.8, YARD - 0.1, 2.3, 6.8));
    out.push(on(&trident(cfg, 0.0, 10.0, 1.0), "back"));
    out
}

/// Bell-cote over the front gable, in the frame of the chapel; `ridge` is the top of the roof.
fn cote(cfg: &Cfg, ridge: f64) -> Manifold {
    let (y0, y1) = (YF - 0.5, YF + 3.5);
    let (sill, spring) = (ridge + 2.6, ridge + 11.4);
    let body = xz_prism(&[[-4.9, ridge - 5.6], [4.9, ridge - 5.6], [4.9, spring], [0.0, spring + 4.9], [-4.9, spring]], y0, y1);
    let frame = |z: f64, g: f64, h: f64| {
        let ring = |g: f64, z: f64| bx(-4.9 - g, 4.9 + g, y0 - g, y1 + g, z, z + 0.02);
        hull(&[ring(0.0, z - g), ring(g, z), ring(g, z + h)])
    };
    // coping on the gable
    let cope: Vec<Manifold> = [-1.0, 1.0]
        .map(|q| xz_prism(&[[5.4 * q, spring - 0.7], [5.4 * q, spring + 0.3], [0.0, spring + 5.8], [0.0, spring + 4.4]], y0 - 0.5, y1 + 0.5))
        .into();
    let hole = pointed_shape(cfg, 0.0, sill, 6.0, 10.4, y0 - 2.0, y1 + 2.0, 0.0, None);
    let (y, z) = (0.5 * (y0 + y1), sill + 8.6);
    let r = cfg.pick(0.45, 0.6);
    let top = spring + 5.6;
    union(&[
        diff(&union(&[body, frame(ridge + 1.0, 0.5, 1.0), union(&cope)]), &[hole]),
        // beam, bell, and the rope from its clapper through the sill
        bx(-3.2, 3.2, y - 0.8, y + 0.8, z - 0.7, z + 0.7),
        bell(cfg, 0.0, y, z - 0.5, 2.0, 4.2),
        cyl(0.0, y, sill - 0.3, r, 4.0, 16),
        at(&sphere(0.8, 16), v(0.0, y, sill + 2.4)),
        // a trident for a cross
        chain(&[v(-1.5, y, top + 4.4), v(-1.4, y, top + 2.9), v(0.0, y, top + 2.2), v(1.4, y, top + 2.9), v(1.5, y, top + 4.4)], &[r], 16),
        rod(v(0.0, y, top - 1.0), v(0.0, y, top + 5.2), r, 16),
        at(&sphere(1.1, 20), v(0.0, y, top)),
    ])
}

fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let eye = Opening { kind: "round", u: 0.0, z0: HEAD + 3.6, w: 6.0, h: 6.0, shutters: false, leaf: "", carve: false };
    let (slates, info) = gable_roof(cfg, YB - YF, 2.0 * X, HEAD, rng, 45.0, "slate", 1.2, 0.9, T, "stone", Some(&[eye]), None, 3.0, None);
    let ridge = info.ridge_top + 1.8;
    // a gull waits for the next storm
    let watcher = at(&gull(cfg), v(12.0, 0.0, ridge + 0.1));
    let cope = |q: f64| xz_prism(&[[-1.6, 0.0], [1.6, 0.0], [0.0, 1.6]], -0.8, 0.8).translate(0.0, q, ridge - 0.5);
    let nave = union(&[slates, watcher]).rotate(0.0, 0.0, 90.0).translate(0.0, YC, 0.0);
    union(&[nave, cope(YB - 0.4), cote(cfg, ridge)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn cfgs() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { draft: true, fdm, ..Cfg::default() })
    }

    fn whole(name: &str, m: &Manifold, cfg: &Cfg) {
        let bodies: Vec<_> = m.decompose().iter().filter(|b| b.volume() > 0.01).map(bounds).collect();
        assert_eq!(bodies.len(), 1, "{name}, fdm {}: {bodies:.1?}", cfg.fdm);
    }

    /// Altar, lectern and bell-cote are one body each, and the bell hangs free in its opening.
    #[test]
    fn parts_are_one_body() {
        for cfg in &cfgs() {
            whole("prow", &prow(cfg), cfg);
            whole("pelican", &pelican(cfg), cfg);
            let m = cote(cfg, 60.0);
            whole("cote", &m, cfg);
            let b = bounds(&m);
            assert!(b[1] > -31.6 && b[5] < 84.0, "{b:.1?}");
            let b = bounds(&prow(cfg));
            assert!(b[0] > -7.6 && b[3] < 7.6 && b[1] > -17.5 && b[5] < 16.0, "{b:.1?}");
            let b = bounds(&pelican(cfg));
            assert!(b[0] > -4.6 && b[3] < 4.6 && b[5] < 15.6, "{b:.1?}");
        }
    }

    /// Everything stands on the floor or is fixed to a wall and stays on the plate; a 25 mm base has room between the door and the pews.
    #[test]
    fn nothing_floats() {
        for cfg in &cfgs() {
            let room = &bx(-X, X, YF, YB, 0.0, HEAD) - &bx(-X + T, X - T, YF + T, YB - T, YARD, HEAD + 1.0);
            let choir = bx(-X + 1.0, X - 1.0, STEP, YB - 1.0, 0.0, CHOIR);
            let things = union(&inside(cfg));
            whole("nave", &union(&[room.clone(), choir, things.clone()]), cfg);
            let base = cyl(0.0, YF + T + 12.6, YARD + 0.1, 12.5, 3.0, 64);
            assert!((&things ^ &base).volume() < 0.01, "fdm {}", cfg.fdm);
            let out = union(&[bx(-25.2, 25.2, -37.9, 37.9, 0.0, YARD), bx(-X, X, YF, YB, 0.0, HEAD), union(&outside(cfg))]);
            whole("yard", &out, cfg);
            let b = bounds(&out);
            assert!(b[0] > -25.25 && b[3] < 25.25 && b[1] > -37.95 && b[4] < 37.95, "{b:.1?}");
        }
    }

    /// Each piece is one body, and no piece cuts into another.
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        for cfg in &cfgs() {
            let built = build(cfg).unwrap();
            for (name, m) in &built.pieces {
                whole(name, m, cfg);
            }
            let pieces: Vec<_> = built.pieces.iter().map(|(name, m)| (*name, m)).collect();
            let shared = crate::check::overlaps(&pieces);
            assert!(shared.is_empty(), "fdm {}: {shared:?}", cfg.fdm);
        }
    }
}
