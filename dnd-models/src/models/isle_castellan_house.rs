//! Castellan's House (#1545), 3x2. Pieces: ground, upper, roof.
//!
//! The house leans with two buttresses on the inner face of a wall of the fortress, which runs along the rear edge. The oriel of the
//! bedchamber stands out at the rear and is high enough to look over the wall-walk and its parapet to the sea. Below is the chart
//! room. A cat has settled on the model of the island and has sunk most of the fleet.
use crate::geom::{M3, linspace, v};
use crate::kits::capital::{FACES, bed, bench, chest, cornice, faced_shell, hearth, stool, table, xz_prism};
use crate::kits::coast::{bollard, gull, pot_stack};
use crate::kits::gothic::stair;
use crate::kits::isle::{EDGE, YARD, iron_chain, pits};
use crate::kits::isle_house::{anchor, ashlar, buttress, dormer, toy_ship, trident, yard};
use crate::kits::lumberwoods::cat_head;
use crate::kits::mountain::{barrel, face_xf};
use crate::kits::place::Local;
use crate::kits::underdark::{filled, lathe};
use crate::kits::village::{G, Opening, T, at, bx, ccw, chain, cyl, cyl_y, diff, field, hull, make_room, prism, relief_slab, rod, section, solid, sphere, torus, union};
use crate::kits::village_walls::{floorboards, gable_roof, lip_frame};
use crate::rng::Rng;
use crate::sdf::add;
use crate::{Built, Cfg, Manifold, Result};

/// Half the width of the house, its front and its rear face, and the middle between these.
const X: f64 = 34.0;
const YF: f64 = -14.0;
const YB: f64 = 19.0;
const YC: f64 = 0.5 * (YF + YB);
const DEPTH: f64 = YB - YF;
/// Head of the ground storey, floor and head of the upper one.
const L1: f64 = 36.0;
const FLOOR2: f64 = 38.0;
const L2: f64 = 64.0;
/// The stair along the left wall: its sides, and where it starts.
const STAIR: [f64; 2] = [-X + T - 0.1, -25.6];
const FOOT: f64 = -9.0;
/// The oriel: sill, spring of its hood, and how far it stands out.
const SILL: f64 = 45.6;
const HOOD: f64 = 57.6;
const OUT: f64 = 5.4;
/// Middle of the hearths, one above the other on the right wall, and of the chimney.
const HEARTH: f64 = YC;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1545);
    let mut pieces = vec![("ground", ground(cfg, &mut rng)), ("upper", upper(cfg, &mut rng)), ("roof", roof(cfg, &mut rng))];
    make_room(&mut pieces, "ground", "upper", 60.0, 80.0);
    make_room(&mut pieces, "upper", "roof", 60.0, 80.0);
    filled(pieces)
}

fn window(u: f64, z0: f64, h: f64) -> Opening {
    Opening { u, z0, w: 5.4, h, shutters: false, ..Opening::default() }
}

/// A part made for a wall that looks to -Y, on a face of the house.
fn on(m: &Manifold, face: &str) -> Manifold {
    face_xf(m, face, -X, X, YF, YB)
}

fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let door = Opening { kind: "arch_door", u: -14.0, z0: YARD, w: 11.0, h: 30.5, shutters: false, leaf: "right", carve: false };
    let ops = [
        ("front", vec![door, window(-27.4, 14.0, 13.0), window(13.0, 14.0, 13.0), window(25.6, 14.0, 13.0)]),
        ("right", vec![window(-10.5, 14.0, 13.0), window(10.5, 14.0, 13.0)]),
        ("back", vec![window(-14.5, 14.0, 13.0), window(14.5, 14.0, 13.0)]),
        ("left", vec![window(9.0, 15.0, 13.0)]),
    ];
    let shell = faced_shell(cfg, -X, X, YF, YB, YARD - 0.4, L1, YARD, &ops, Some(&ashlar(cfg, YARD, L1)), rng, &FACES, "stone");
    let lean = buttress(4.0, G - EDGE - YB, L1 - 5.0);
    let salt = |u: f64, z: f64| (v(u, YF - 0.2, z), v(0.0, -1.0, 0.0));
    // the cupboard under the stair
    let nook = [[6.0, YARD], [13.4, YARD], [13.4, 11.6], [9.7, 15.3], [6.0, 11.6]];
    let steps = &stair(STAIR[0], STAIR[1], [FOOT, YARD], [YB - T + 0.1, L1], 14) - &prism(&nook, STAIR[1] - 4.6, STAIR[1] + 1.0);
    let boards = floorboards(2.0 * X, DEPTH, YARD, T, 3.2).translate(0.0, YC, 0.0);
    let walls = diff(&shell, &[pits(cfg, &salt, [-X + 2.0, X - 2.0], [6.0, 34.0], cfg.choose(16, 7), rng), boards]);
    let mut out = vec![
        yard(cfg, [1.5 * G - EDGE, G - EDGE], [-X, X, YF, YB], rng),
        walls,
        on(&lean.translate(26.0, 0.0, 0.0), "back"),
        on(&lean.translate(-26.0, 0.0, 0.0), "back"),
        on(&trident(cfg, -8.0, 20.0, 1.0), "left"),
        steps,
        barrel(cfg, STAIR[1] - 2.6, 9.7, YARD - 0.1, 1.9, 5.4),
    ];
    out.extend(chart_room(cfg));
    out.extend(court(cfg));
    union(&out)
}

/// The table with the model of the island, the chart on the wall, the rolled charts, the globe and the hearth.
fn chart_room(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(24);
    let mut out = vec![
        table(cfg, 11.0, 4.0, YARD, 19.0, 12.0, 7.0),
        bx(2.6, 19.4, -0.9, 8.9, YARD + 2.0, YARD + 3.0),
        at(&island(cfg), v(11.0, 4.0, YARD + 6.9)),
        stool(cfg, 4.5, 13.4, YARD, 4.6),
        hearth(cfg, 0.0, 0.0, YARD, 1.0).rotate(0.0, 0.0, -90.0).translate(X - T, HEARTH, 0.0),
        // one ship of the fleet has already gone down
        at(&toy_ship(cfg, 0.62).rotate(64.0, 0.0, 25.0), v(12.0, -5.2, YARD + 0.4)),
        chest(cfg, 24.6, 31.0, 11.6, YB - T + 0.1, YARD, 4.4),
        wall_chart(cfg),
    ];
    // rack of rolled charts under the two front windows
    let (x0, x1, y0, y1) = (14.0, 25.0, YF + T - 0.1, YF + T + 3.6);
    let holes: Vec<Manifold> = [16.0, 19.5, 23.0].iter().flat_map(|&x| [YARD + 2.2, YARD + 5.5].map(|z| cyl_y(x, z, 1.35, y0 + 1.2, y1 + 1.0, s))).collect();
    out.push(diff(&bx(x0, x1, y0, y1, YARD - 0.2, YARD + 7.6), &holes));
    for (x, z, l, r) in [(16.0, 2.2, 0.9, 1.1), (19.5, 2.2, 0.1, 0.95), (19.5, 5.5, 1.3, 1.1), (23.0, 5.5, 0.5, 1.0), (23.0, 2.2, 1.0, 1.15)] {
        let roll = cyl_y(x, YARD + z - 0.3, r, y0 + 1.0, y1 + l, s);
        out.push(if cfg.fdm { roll } else { &roll - &cyl_y(x, YARD + z - 0.3, 0.45, y1 + l - 0.8, y1 + l + 1.0, 16) });
    }
    // globe in its stand
    let c = v(6.0, -8.2, YARD + 6.4);
    let foot = [[0.0, -0.2], [1.9, -0.2], [1.9, 0.6], [0.8, 1.5], [0.7, 3.0], [1.6, 4.3], [0.0, 5.0]];
    out.push(lathe(cfg, &foot, c[0], c[1], YARD, 28));
    out.push(at(&sphere(2.3, cfg.seg(40)), c));
    out.push(at(&torus(2.6, cfg.pick(0.45, 0.6), 12, cfg.seg(40)).rotate(66.0, 0.0, 30.0), c));
    out
}

/// Chart of the island on the rear wall between the windows: coast, reef, compass card.
fn wall_chart(cfg: &Cfg) -> Manifold {
    let (y, g) = (YB - T, cfg.pick(0.2, 0.3));
    let sheet = bx(-7.4, 7.4, y - 0.8, y + 0.2, YARD + 11.0, YARD + 23.0);
    let coast = |k: f64| {
        let r = [4.0, 4.6, 3.6, 2.6, 3.0, 4.2, 3.4, 2.8];
        let p: Vec<_> = r.iter().enumerate().map(|(i, r)| (45.0 * i as f64, k * r)).map(|(a, r)| v(-1.6 + r * a.to_radians().cos(), y - 0.8, YARD + 16.6 + 0.9 * r * a.to_radians().sin())).collect();
        chain(&[p.clone(), vec![p[0]]].concat(), &[g], 8)
    };
    let card = v(5.0, y - 0.7, YARD + 20.0);
    let rose: Vec<Manifold> = [0.0, 45.0, 90.0, 135.0f64].iter().map(|a| {
        let d = v(a.to_radians().cos(), 0.0, a.to_radians().sin()) * if a % 90.0 == 0.0 { 1.8 } else { 1.1 };
        rod(card - d, card + d, cfg.pick(0.32, 0.5), 10)
    }).collect();
    let poles = [YARD + 11.0, YARD + 23.0].map(|z| rod(v(-8.0, y - 0.5, z), v(8.0, y - 0.5, z), 0.75, cfg.seg(16)));
    union(&[diff(&sheet, &[coast(1.0), coast(0.45)]), union(&rose), union(&poles)])
}

/// Model of the island on a sea of 16 x 10 mm, its top at 0.6: rock, ring of walls, keep, two ships, and the cat, which lies round it
/// all with a paw on the keep.
fn island(cfg: &Cfg) -> Manifold {
    let axis = |a: f64, n: usize| linspace(-a, a, n).collect::<Vec<_>>();
    let ground = |x: f64, y: f64| 0.6 + 1.5 * (1.15 - ((x - 1.4) / 4.6).powi(2) - (y / 3.2).powi(2)).clamp(0.0, 0.8) + 0.12 * (1.9 * x).sin() * (2.3 * y).cos();
    let k = |x: f64, y: f64, w: f64, h: f64| bx(1.4 + x - w, 1.4 + x + w, y - w, y + w, 1.2, h);
    let mut out = vec![relief_slab(&axis(8.0, 65), &axis(5.0, 41), 0.0, ground), k(0.0, 0.0, 1.0, 4.6)];
    let ring = |a: f64| hull(&[-1.0, 1.0].map(|s| cyl(1.4 + 1.2 * s, 0.0, 1.0, a, 1.7, 8)));
    out.push(&ring(2.4) - &ring(2.4 - cfg.pick(0.7, 1.0)));
    for x in [-1.0, 1.0] {
        out.extend([-1.0, 1.0].map(|y| k(0.95 * x, 0.95 * y, cfg.pick(0.4, 0.5), 5.3)));
    }
    out.push(at(&toy_ship(cfg, 0.5).rotate(0.0, 0.0, 200.0), v(6.1, 3.4, 0.4)));
    out.push(at(&toy_ship(cfg, 0.5).rotate(0.0, 0.0, 140.0), v(6.2, -3.3, 0.4)));

    let c = Local::new(v(-4.4, 0.2, 0.4), M3::ID, 1.0);
    let thin = cfg.pick(0.42, 0.55);
    let mut o = vec![
        add(c.ell([-0.6, 0.4, 1.5], [2.3, 3.1, 1.6]), 0.0),
        add(c.ell([-1.0, 2.3, 1.4], [1.8, 1.7, 1.5]), 0.5),
        add(c.ell([0.2, -1.8, 1.7], [1.5, 1.5, 1.4]), 0.5),
        // tail round the coast, the paw that rests on the battlements, the other one in the sea
        add(c.vine(&[[-0.6, 3.6, 0.8], [1.6, 4.2, 0.7], [4.2, 3.9, 0.9], [6.4, 3.7, 1.0]], &[0.75, 0.7, 0.62, 0.55]), 0.3),
        add(c.vine(&[[0.8, -1.0, 2.2], [2.8, -0.5, 3.6], [4.4, -0.3, 4.3], [5.4, -0.2, 4.5]], &[0.85, 0.65, 0.55, 0.62]), 0.3),
        add(c.vine(&[[0.6, -2.8, 0.9], [1.8, -3.6, 0.6], [3.0, -3.9, 0.55]], &[0.7, 0.55, 0.6]), 0.3),
    ];
    let head = Local::new(c.p(0.9, -2.2, 3.1), crate::geom::rot(12.0, 0.0, 48.0), 0.6);
    o.extend(cat_head(cfg, &head, 1.9));
    o.push(add(c.vine(&[[-0.5, 3.4, 1.9], [-1.8, 2.4, 2.4]], &[thin, thin]), 0.4));
    out.push(solid(field(cfg, &o, cfg.vox(0.1), 0.6)));
    union(&out)
}

/// In front of the house: an anchor on its plinth, a chain between bollards, a bench and lobster pots.
fn court(cfg: &Cfg) -> Vec<Manifold> {
    let mut out = vec![
        at(&anchor(cfg, 11.6), v(19.3, YF - 2.2, YARD + 1.4)),
        bx(15.2, 23.4, YF - 4.0, YF - 0.6, YARD - 0.2, YARD + 1.8),
        // the shank leans on the wall
        rod(v(19.3, YF - 2.2, YARD + 10.0), v(19.3, YF + 0.3, YARD + 10.0), 0.6, cfg.seg(16)),
        bench(cfg, -32.6, -22.6, YF - 2.6, YARD, 4.4, 3.4),
        pot_stack(cfg, 31.0, YF - 5.2, 90.0, YARD),
    ];
    let y = -22.8;
    let posts = [-35.0, -23.0, -4.0, 9.0, 22.0];
    out.extend(posts.map(|x| bollard(cfg, x, y, YARD)));
    for (a, b) in [(posts[0], posts[1]), (posts[2], posts[3]), (posts[3], posts[4])] {
        let line: Vec<_> = linspace(0.0, 1.0, 9).map(|t| v(a + (b - a) * t, y, YARD + 3.3 - 9.6 * t * (1.0 - t))).collect();
        // the middle of the chain lies on the paving
        out.push(iron_chain(cfg, &line, v(0.0, 0.0, 1.0)));
    }
    out
}

/// Plan of the oriel, `grow` wider, from z0 to z1.
fn bay(grow: f64, z0: f64, z1: f64) -> Manifold {
    let plan = [[-9.4 - grow, YB - 0.5], [9.4 + grow, YB - 0.5], [6.4 + grow, YB + OUT + grow], [-6.4 - grow, YB + OUT + grow]];
    Manifold::extrude(&section(&ccw(&plan)), z1 - z0).translate(0.0, 0.0, z0)
}

/// The oriel as a solid with its corbel, moldings and hood, and what is cut out of it and of the wall behind.
fn oriel(cfg: &Cfg) -> [Manifold; 2] {
    let edge = bx(-7.4, 7.4, YB - 0.5, YB, HOOD + 0.6 + OUT, HOOD + 0.7 + OUT);
    let mut solid = vec![
        bay(0.0, SILL - 0.1, HOOD),
        hull(&[bay(0.0, SILL - 0.4, SILL), bx(-4.0, 4.0, YB - 0.5, YB + 0.1, SILL - OUT - 0.5, SILL - OUT)]),
        bay(0.4, SILL - 0.4, SILL + 0.7),
        bay(0.4, HOOD - 0.9, HOOD),
        hull(&[bay(0.4, HOOD - 0.1, HOOD + 0.6), edge]),
    ];
    // rolls of the lead
    let r = cfg.pick(0.35, 0.5);
    for q in [-1.0, -0.5, 0.0, 0.5, 1.0] {
        solid.push(rod(v(6.6 * q, YB + OUT + 0.3, HOOD + 0.6), v(7.2 * q, YB - 0.2, HOOD + 0.7 + OUT), r, 12));
    }
    let inner = YB - T - 0.5;
    let room = prism(&[[inner, SILL], [YB + OUT - 1.8, SILL], [YB + OUT - 1.8, HOOD - 2.0], [inner, HOOD + 4.1]], -5.0, 5.0);
    let mut cuts = vec![room];
    let light = |u: f64, w: f64| {
        let (z0, z1) = (SILL + 1.7, HOOD - 2.4);
        xz_prism(&[[u - w, z0], [u + w, z0], [u + w, z1 - w], [u, z1], [u - w, z1 - w]], YB + 1.0, YB + OUT + 2.0)
    };
    cuts.extend([-3.6, 0.0, 3.6].map(|u| &light(u, 1.25) - &bx(-20.0, 20.0, 0.0, YB + OUT - 2.0, 0.0, 90.0)));
    // one light in either cheek
    cuts.push(bx(-12.0, 12.0, YB + 1.2, YB + 3.0, SILL + 1.7, HOOD - 2.4));
    [union(&solid), union(&cuts)]
}

fn upper(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let z = L1 + 9.0;
    let ops = [
        ("front", [-23.0, -7.6, 7.6, 23.0].map(|u| window(u, z, 12.0)).to_vec()),
        ("right", vec![window(-10.5, z, 12.0), window(10.5, z, 12.0)]),
        ("back", vec![window(-20.5, z, 12.0), window(20.5, z, 12.0)]),
        ("left", vec![window(0.0, z, 12.0)]),
    ];
    let shell = faced_shell(cfg, -X, X, YF, YB, L1, L2, FLOOR2, &ops, Some(&ashlar(cfg, L1 + 2.0, L2 - 1.6)), rng, &FACES, "stone");
    let well = bx(-X + T, STAIR[1] + 0.3, -4.0, YB - T, L1 - 4.0, FLOOR2 + 1.0);
    let boards = floorboards(2.0 * X, DEPTH, FLOOR2, T, 3.0).translate(0.0, YC, 0.0);
    let lip = lip_frame(2.0 * X, DEPTH, L1 + 0.01, 3.0, T, 1.6, 0.0).translate(0.0, YC, 0.0);
    let [solid, cuts] = oriel(cfg);
    let mut walls = vec![shell, lip, solid];
    for (face, l) in [("front", 2.0 * X), ("back", 2.0 * X), ("left", DEPTH), ("right", DEPTH)] {
        let band = cornice(-l / 2.0, l / 2.0, L1 + 2.2, 0.7, 1.1);
        walls.push(on(&union(&[band, cornice(-l / 2.0, l / 2.0, L2, 0.9, 1.0)]), face));
    }
    // the hearth below the lip, and the stair
    let keep = bx(-X, STAIR[1] + 0.6, -4.0, YB - T + 0.1, L1 - 4.0, L1 + 0.005);
    let mut out = vec![diff(&union(&walls), &[cuts, well, boards, &keep - &bx(-X, -X + T, -20.0, 20.0, 0.0, 90.0)])];
    out.extend(bedchamber(cfg));
    union(&out)
}

/// The castellan sleeps, the telescope in the oriel keeps watch.
fn bedchamber(cfg: &Cfg) -> Vec<Manifold> {
    let (s, f) = (cfg.seg(24), FLOOR2);
    let post = cfg.pick(0.65, 0.75);
    let (rail_y, rail_x) = (-4.6, STAIR[1] + 1.0);
    let mut out = vec![
        // railing round the stairwell, open at its head
        bx(-X + T - 0.1, rail_x + 0.7, rail_y - 0.7, rail_y + 0.7, f + 6.4, f + 7.6),
        bx(rail_x - 0.7, rail_x + 0.7, rail_y, 8.6, f + 6.4, f + 7.6),
        bed(9.6, 18.4, 2.6, YB - T + 0.1, f),
        chest(cfg, 10.6, 17.4, -1.8, 1.6, f, 3.4),
        hearth(cfg, 0.0, 0.0, f, 1.0).rotate(0.0, 0.0, -90.0).translate(X - T, HEARTH, 0.0),
        table(cfg, 26.4, 13.6, f, 6.0, 4.4, 6.0),
        lathe(cfg, &[[0.0, 0.0], [1.0, 0.0], [1.9, 1.3], [cfg.pick(1.5, 0.7), 1.3], [cfg.pick(0.9, 0.4), cfg.pick(0.5, 0.8)], [0.0, cfg.pick(0.5, 0.8)]], 26.4, 13.6, f + 5.95, 28),
        wardrobe(cfg),
    ];
    let xs = linspace(-X + T + 1.0, rail_x, 3).map(|x| [x, rail_y]);
    let ys = linspace(rail_y + 4.3, 8.0, 3).map(|y| [rail_x, y]);
    out.extend(xs.chain(ys).map(|[x, y]| bx(x - post, x + post, y - post, y + post, f - 0.2, f + 6.8)));

    // the castellan on his back under the blanket: belly, feet, nightcap over the edge of the bed
    let egg = |x: f64, y: f64, z: f64, a: f64, b: f64, c: f64| sphere(1.0, s).scale(a, b, c).translate(x, y, f + z);
    out.extend([
        egg(14.0, 8.2, 3.4, 2.7, 3.6, 2.1),
        egg(13.0, 4.0, 3.4, 0.9, 0.8, 1.9),
        egg(15.0, 4.0, 3.4, 0.9, 0.8, 1.9),
        egg(14.0, 13.2, 4.6, 1.45, 1.5, 1.35),
        egg(14.0, 12.6, 5.9, 0.4, 0.4, 0.45),
        // beard over the blanket
        egg(14.0, 11.4, 4.7, 1.2, 1.4, 0.75),
        chain(&[v(14.0, 14.1, f + 5.0), v(15.6, 15.0, f + 5.0), v(17.2, 14.4, f + 4.5)], &[1.35, 0.9, 0.5], s),
        at(&sphere(0.75, s), v(17.6, 14.2, f + 4.4)),
    ]);

    // the telescope on its tripod, pointing out of the middle light
    let (eye, end) = (v(0.0, 8.6, f + 11.6), v(0.0, YB + 2.6, f + 14.4));
    let d = (end - eye).unit();
    let mid = eye + d * 3.4;
    out.push(rod(eye, end, 0.75, s));
    out.push(rod(eye + d * 4.6, end, 1.0, s));
    out.push(rod(end - d * 2.6, end, 1.3, s));
    for (x, y) in [(-2.8, 14.4), (2.8, 14.4), (0.0, 8.2)] {
        out.push(rod(mid, v(x, y, f - 0.1), cfg.pick(0.5, 0.65), 16));
    }
    out
}

/// Wardrobe between the front windows, its doors a little open because of the coats.
fn wardrobe(cfg: &Cfg) -> Manifold {
    let (y, f) = (YF + T, FLOOR2);
    let g = cfg.pick(0.18, 0.3);
    let case = &bx(-3.6, 3.6, y - 0.1, y + 3.6, f - 0.2, f + 15.0) - &bx(-g, g, y + 3.0, y + 5.0, f + 1.2, f + 14.0);
    let panel = |x: f64, z0: f64, z1: f64| bx(x - 1.1, x + 1.1, y + 3.3, y + 3.95, z0, z1);
    let mut out = vec![case, bx(-4.1, 4.1, y - 0.1, y + 4.1, f + 14.6, f + 15.8), bx(-4.1, 4.1, y - 0.1, y + 4.1, f - 0.2, f + 1.0)];
    for x in [-1.9, 1.9] {
        out.extend([panel(x, f + 2.0, f + 7.0), panel(x, f + 8.0, f + 13.4)]);
        out.push(at(&sphere(0.45, 12), v(0.35 * x, y + 3.7, f + 7.5)));
    }
    union(&out)
}

fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let eye = Opening { kind: "round", u: 0.0, z0: L2 + 4.0, w: 5.6, h: 5.6, shutters: false, leaf: "", carve: false };
    let chimney = Some([X - T - 3.2, HEARTH - YC, 5.4]);
    let (slates, info) = gable_roof(cfg, 2.0 * X, DEPTH, L2, rng, 45.0, "slate", 1.2, 1.2, T, "stone", Some(&[eye]), chimney, 3.0, None);
    let mut out = vec![slates];
    out.extend([-21.0, 0.0, 19.0].map(|x| dormer(cfg, x, L2, DEPTH / 2.0, T)));
    out.extend([-20.0, 20.0].map(|x| dormer(cfg, x, L2, DEPTH / 2.0, T).mirror([0.0, 1.0, 0.0])));
    // the gull on the ridge looks down to see who comes
    out.push(at(&gull(cfg), v(-9.0, 0.0, info.ridge_top + 1.9)));
    union(&out).translate(0.0, YC, 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn cfgs() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { draft: true, fdm, ..Cfg::default() })
    }

    fn bodies(m: &Manifold) -> usize {
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// The model of the island with its cat is one body on its table; the oriel is one body, opens to the room and stays on the plate.
    #[test]
    fn island_and_oriel() {
        for cfg in &cfgs() {
            let m = island(cfg);
            assert_eq!(bodies(&m), 1, "island, fdm {}", cfg.fdm);
            let b = bounds(&m);
            assert!(b[0] > -9.4 && b[3] < 9.4 && b[1] > -5.9 && b[4] < 5.9, "{b:.2?}");
            let wall = bx(-12.0, 12.0, YB - T, YB, L1, L2);
            let [solid, cuts] = oriel(cfg);
            let bay = &(&wall + &solid) - &cuts;
            assert_eq!(bodies(&bay), 1, "oriel, fdm {}", cfg.fdm);
            assert!(bounds(&bay)[4] < G - EDGE, "{:.2?}", bounds(&bay));
            for x in [-3.6, 0.0, 3.6] {
                assert!((&bay ^ &cyl_y(x, SILL + 5.0, 0.4, YB - 5.0, YB + 9.0, 12)).is_empty());
            }
            // the telescope looks out of the window and misses the bay
            let tube = &union(&bedchamber(cfg)) ^ &bx(-3.0, 3.0, YB - T, 40.0, L1, L2);
            assert!((&tube ^ &bay).volume() < 0.01, "fdm {}", cfg.fdm);
        }
    }

    /// Everything in the rooms and before the house stands on the floor or is fixed to a wall.
    #[test]
    fn nothing_floats() {
        for cfg in &cfgs() {
            let shell = |z: f64, h: f64| &bx(-X, X, YF, YB, z - 1.0, z + h) - &bx(-X + T, X - T, YF + T, YB - T, z, z + h + 1.0);
            let front = &bx(-37.9, 37.9, -25.2, YF + 1.0, 0.0, YARD) + &bx(-X, X, YF, YF + 1.0, 0.0, L1);
            for (name, room, things) in [
                ("chart room", shell(YARD, 30.0), chart_room(cfg)),
                ("bedchamber", shell(FLOOR2, 20.0), bedchamber(cfg)),
                ("court", front, court(cfg)),
            ] {
                let m = &room + &union(&things);
                let loose: Vec<_> = m.decompose().iter().filter(|b| b.volume() > 0.01).map(bounds).collect();
                assert_eq!(loose.len(), 1, "{name}, fdm {}: {loose:.1?}", cfg.fdm);
                let b = bounds(&m);
                assert!(b[0] > -37.95 && b[3] < 37.95 && b[1] > -25.25 && b[4] < 25.25, "{name}: {b:.1?}");
            }
        }
    }

    /// A 25 mm base has room between the door and the table with the model.
    #[test]
    fn base_fits_in_the_chart_room() {
        for cfg in &cfgs() {
            let base = cyl(-12.7, 3.6, YARD + 0.1, 12.5, 3.0, 64);
            assert!((&union(&chart_room(cfg)) ^ &base).volume() < 0.01, "fdm {}", cfg.fdm);
        }
    }

    /// Each piece is one body, and no piece cuts into another.
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        for cfg in &cfgs() {
            let built = build(cfg).unwrap();
            for (name, m) in &built.pieces {
                assert_eq!(bodies(m), 1, "{name}, fdm {}: loose parts", cfg.fdm);
            }
            let pieces: Vec<_> = built.pieces.iter().map(|(name, m)| (*name, m)).collect();
            let shared = crate::check::overlaps(&pieces);
            assert!(shared.is_empty(), "fdm {}: {shared:?}", cfg.fdm);
        }
    }
}
