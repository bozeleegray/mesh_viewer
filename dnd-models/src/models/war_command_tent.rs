//! Goblinoid War Camp (#189), batch 3: Hobgoblin Command Tent (#196), 2x2. Everything here stands in line: canvas in even
//! pleats, posts with iron bands, straps at one height, pegs at equal distances. Pieces: `base`, with the walls, a map table, an armor
//! stand, a banner rack, a camp bed, a strongbox and a brazier; `roof`, a pyramid of canvas on hip poles, which lifts off.
//!
//! Detail pass (#2658): the enemy fortress on the map moves. It is on the back of a tortoise, which walks off over the edge of
//! the table. A goblin aide has thrown itself on the map, holds on to two of the towers and is dragged along.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{V3, linspace, v};
use crate::kits::infernal::flame;
use crate::kits::underdark::{filled, lathe};
use crate::kits::village::{G, bx, chain, cone, cyl, diff, hull, make_room, on_face, prism, relief_slab, rod, section, sphere, union};
use crate::kits::war::{DEEP, Mood, Mud, PH, banner, clan_mark, cleaver, goblin_head, log, mud, put, round_shield, sleeping_place, spear, stake, table, tie};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half side of the plate.
const C: f64 = G;
/// Half side of the tent (faces of the wall core), thickness of its walls and depth of the pleats outside.
const A: f64 = 19.0;
const TW: f64 = 2.4;
const PLEAT: f64 = 1.1;
const ZW: f64 = 42.0;
/// Door: half width, height of its straight sides and of its peak.
const DOOR: [f64; 3] = [10.0, PH + 30.0, PH + 36.0];
/// Height at which things are set down.
const Z: f64 = PH - 0.3;
/// Roof: half side at the eaves, half side of the room under it, pitch in degrees, and how far its lips and its valance hang down.
const EAVE: f64 = 22.2;
const ROOM: f64 = 17.6;
const PITCH: f64 = 46.0;
const HANG: f64 = 2.2;
/// Where the tortoise stands on the map table, from the middle of the table.
const FORT: [f64; 2] = [4.6, 1.6];
/// Height of the strap on the walls.
const STRAP: f64 = 22.0;

const CORNERS: [[f64; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
const FACES: [&str; 4] = ["front", "back", "left", "right"];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(196);
    let mut pieces = vec![("base", base(cfg, &mut rng)), ("roof", roof(cfg))];
    make_room(&mut pieces, "roof", "base", 40.0, 60.0);
    filled(pieces)
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let ground = Mud {
        level: &[[-A, A, -A, A]],
        ruts: &[],
        // sentries walk the same line every time
        prints: &[[-2.6, -23.6, 90.0, 4.6], [2.6, -21.4, 90.0, 4.6]],
        pits: &[],
    };
    let mut parts = vec![mud(cfg, C, C, rng, &ground), walls(cfg)];
    parts.extend(posts(cfg, rng));
    parts.extend(door(cfg));
    parts.extend(outside(cfg, rng));
    parts.extend(inside(cfg));
    parts.push(put(&map_table(cfg, rng), 0.0, 5.4, Z, 0.0));
    parts.push(put(&stool(cfg), 0.4, 13.2, Z, 12.0));
    parts.push(put(&sleeping_place(cfg, 6.4, 14.0, rng), -12.6, 7.6, Z, 0.0));
    parts.push(put(&banner_rack(cfg, rng), A - TW - 0.1, 2.6, Z, -90.0));
    parts.push(put(&armor_stand(cfg), 12.0, 12.8, Z, -24.0));
    parts.push(put(&strongbox(cfg), -12.4, -7.6, Z, 90.0));
    parts.push(put(&brazier(cfg, rng), 12.2, -9.6, Z, 0.0));
    &union(&parts) ^ &bx(-C, C, -C, C, 0.0, 90.0)
}

/// Canvas of the four sides in pleats, with the opening of the door.
fn walls(cfg: &Cfg) -> Manifold {
    let n = cfg.choose(14, 10);
    let mut line: Vec<[f64; 2]> = (0..=2 * n).map(|i| [-A + A * i as f64 / n as f64, if i % 2 == 0 { 0.0 } else { -PLEAT }]).collect();
    line.extend([[A, TW], [-A, TW]]);
    let side = Manifold::extrude(&section(&line), ZW - DEEP).translate(0.0, 0.0, DEEP);
    let mut out: Vec<Manifold> = FACES.iter().map(|f| on_face(&side, f, 2.0 * A, 2.0 * A)).collect();
    // strap with rivets round the tent, and the hem that lies on the ground
    let mut strap = vec![bx(-A, A, -PLEAT - 0.35, 0.6, STRAP - 0.9, STRAP + 0.9), bx(-A, A, -PLEAT - 0.5, 0.6, DEEP, PH + 1.3)];
    for u in linspace(-A + 2.4, A - 2.4, 9) {
        strap.push(sphere(cfg.pick(0.5, 0.6), 12).translate(u, -PLEAT - 0.35, STRAP));
        // tent pegs
        strap.push(stake(cfg, v(u, -PLEAT - 0.9, DEEP), v(u, -PLEAT - 1.2, PH + 2.4), 0.62));
    }
    let strap = union(&strap);
    out.extend(FACES.iter().map(|f| on_face(&strap, f, 2.0 * A, 2.0 * A)));
    let [w, h, top] = DOOR;
    // `prism` takes (y, z) and runs along x: turned, its y runs along the wall
    let hole = prism(&[[-w, PH - 0.2], [w, PH - 0.2], [w, h], [0.0, top], [-w, h]], -4.0, 4.0).rotate(0.0, 0.0, -90.0).translate(0.0, -A, 0.0);
    // the ground stays under the door
    diff(&union(&out), &[hole])
}

/// Corner posts with iron bands, poles inside the walls, and guy ropes to pegs at the corners of the plate.
fn posts(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    let s = cfg.seg(24);
    let p = A - 0.4;
    for [a, b] in CORNERS {
        out.push(log(cfg, v(a * p, b * p, DEEP), v(a * p, b * p, ZW), 1.5, rng));
        for z in [PH + 3.0, STRAP - 1.1, ZW - 6.0] {
            out.push(cyl(a * p, b * p, z, 1.95, 2.2, s));
        }
        let (top, peg) = (v(a * (p + 0.9), b * (p + 0.9), ZW - 4.9), v(a * 23.7, b * 23.7, PH + 1.6));
        out.push(rod(top, peg, cfg.pick(0.5, 0.62), 12));
        out.push(stake(cfg, v(a * 23.2, b * 23.2, DEEP), v(a * 24.3, b * 24.3, PH + 3.8), 0.95));
        out.push(tie(cfg, v(a * 23.7, b * 23.7, PH + 1.7), v(0.0, 0.0, 1.0), 0.95));
        // the tightener on the rope
        let m = top.lerp(peg, 0.45);
        out.push(rod(m - v(0.5 * a, 0.5 * b, -0.9), m + v(0.5 * a, 0.5 * b, -0.9), 0.95, 12));
    }
    for q in [-1.0, 1.0] {
        let i = A - TW;
        for u in [-8.0, 8.0] {
            // below the lips of the roof
            out.push(log(cfg, v(q * i, u, PH - 0.6), v(q * i, u, ZW - HANG - 0.6), 0.8, rng));
        }
        out.push(log(cfg, v(q * 6.0, i, PH - 0.6), v(q * 6.0, i, ZW - HANG - 0.6), 0.8, rng));
    }
    out
}

/// Flaps of the door, gathered and tied back at both sides, and a hem round the opening.
fn door(cfg: &Cfg) -> Vec<Manifold> {
    let mut out = Vec::new();
    let s = cfg.seg(16);
    let [w, h, top] = DOOR;
    let y = -A - PLEAT;
    for q in [-1.0, 1.0] {
        let p = |x: f64, y1: f64, z: f64| v(q * x, y + y1, z);
        out.push(chain(&[p(0.0, 0.3, top + 0.2), p(w + 0.4, 0.3, h + 0.2), p(w + 0.4, 0.3, DEEP)], &[cfg.pick(0.75, 0.85)], s));
        // three folds that run together at the tie
        for k in 0..3 {
            let k = k as f64;
            let fold = [
                p(2.6 + 1.9 * k, 0.1, top - 0.1 - 1.05 * k),
                p(9.8 + 1.2 * k, -0.4, h - 1.6 + 0.4 * k),
                p(11.8 + 0.75 * k, -0.6, 22.0),
                p(12.0 + 0.45 * k, -0.5, 17.4),
                p(11.8 + 1.0 * k, -0.4, 11.0),
                p(11.6 + 1.5 * k, -0.3, DEEP),
            ];
            out.push(chain(&fold, &[0.8, 1.15, 1.1, 0.85, 1.15, 1.25], s));
        }
        out.push(hull(&[-0.7, 0.7].map(|z| rod(p(11.0, -0.5, 17.4 + z), p(13.9, -0.5, 17.4 + z), 1.15, s))));
        out.push(sphere(1.0, 14).translate(q * 12.4, y - 1.7, 17.4));
    }
    out
}

/// Banners of the legion on three sides, shields in line with a spear beside each at the front.
fn outside(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for (face, mark) in [("left", 0), ("right", 0), ("back", 1)] {
        out.push(on_face(&banner(cfg, 9.6, 20.0, mark, rng).translate(0.0, -PLEAT, 35.0), face, 2.0 * A, 2.0 * A));
        for u in [-12.0, 12.0] {
            out.push(on_face(&round_shield(cfg, 3.6).translate(u, -PLEAT - 0.5, 30.0), face, 2.0 * A, 2.0 * A));
        }
    }
    for q in [-1.0, 1.0] {
        out.push(round_shield(cfg, 3.5).translate(q * 18.0, -A - PLEAT - 1.2, PH + 3.2));
        out.push(spear(cfg, 27.0).translate(q * 22.6, -21.6, DEEP));
    }
    out
}

/// Inside of the walls: seams, a strap, and over the bed and the table a shield on two crossed swords.
fn inside(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(12);
    let i = A - TW;
    // below the lips of the roof
    let top = ZW - HANG - 0.6;
    let r = cfg.pick(0.5, 0.62);
    let seam = |u: f64| rod(v(u, 0.1, PH - 0.4), v(u, 0.1, top), r, s);
    let strap = |u0: f64, u1: f64| bx(u0, u1, -0.75, 0.5, STRAP - 0.8, STRAP + 0.8);
    let all: Vec<f64> = linspace(-i + 1.8, i - 1.8, cfg.choose(10, 8)).collect();
    let arms = {
        let sword = cleaver(cfg, 15.0).translate(0.0, -0.4, -7.0);
        let bed = bx(-2.0, 2.0, -0.7, 0.6, -2.0, 2.0);
        union(&[sword.rotate(0.0, 48.0, 0.0), sword.rotate(0.0, -48.0, 0.0), round_shield(cfg, 3.4).translate(0.0, -0.7, 0.0), bed])
    };
    let mut out = Vec::new();
    for face in FACES {
        let front = face == "front";
        let mut parts: Vec<Manifold> = all.iter().filter(|u| !front || u.abs() > DOOR[0] + 1.4).map(|&u| seam(u)).collect();
        if front {
            parts.extend([strap(-i, -DOOR[0] - 1.0), strap(DOOR[0] + 1.0, i)]);
        } else {
            parts.push(strap(-i, i));
        }
        match face {
            "back" | "left" => parts.push(arms.translate(0.0, -0.3, 30.0)),
            _ => {}
        }
        // built against a wall behind it at y = 0, turned to the room
        let m = union(&parts).rotate(0.0, 0.0, 180.0).translate(0.0, TW, 0.0);
        out.push(on_face(&m, face, 2.0 * A, 2.0 * A));
    }
    out
}

/// Rack against a wall at y = 0 behind it, with two standards and a furled banner between them; 14 wide, 22 high.
fn banner_rack(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let e = 6.4;
    let s = cfg.seg(14);
    let mut out = vec![bx(-e - 0.6, e + 0.6, -3.6, -1.2, -0.4, 1.4)];
    for x in [-e, e] {
        out.push(log(cfg, v(x, -1.3, -0.4), v(x, -1.3, 9.4), 0.9, rng));
        out.push(bx(x - 0.9, x + 0.9, -3.8, 1.0, -0.4, 1.0));
        out.push(bx(x - 0.6, x + 0.6, -1.4, 1.0, 7.4, 8.6));
    }
    out.push(bx(-e - 0.6, e + 0.6, -2.6, -1.0, 7.4, 8.7));
    let r = cfg.pick(0.55, 0.65);
    for q in [-1.0, 1.0] {
        let x = q * 3.7;
        out.push(cyl(x, -2.2, 0.6, r, 20.4, s));
        out.push(cone(x, -2.2, 20.6, 0.95, 0.35, 2.4, s));
        // its cloth hangs in front of the pole
        out.push(banner(cfg, 3.9, 9.0, 0, rng).translate(x, -3.1, 19.2));
    }
    // furled, with a cord round it
    out.push(cyl(0.0, -2.2, 0.6, r, 17.0, s));
    out.push(chain(&[v(0.0, -2.2, 6.4), v(0.0, -2.2, 9.0), v(0.0, -2.2, 14.6), v(0.0, -2.2, 16.6)], &[0.75, 1.15, 1.05, 0.7], s));
    for z in [10.2, 13.4] {
        out.push(tie(cfg, v(0.0, -2.2, z), v(0.0, 0.0, 1.0), 1.05));
    }
    union(&out)
}

/// Table with a map in relief: hills, a river, the enemy fortress on its tortoise, and the troops as markers. Front to back 9,
/// 15 wide, 7.4 high.
fn map_table(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let h = 7.4;
    let mut out = vec![table(cfg, 15.0, 9.4, h, rng)];
    let (hx, hy) = (6.5, 3.9);
    let land = |x: f64, y: f64| {
        let hill = |a: f64, b: f64, r: f64, t: f64| t * (-((x - a).powi(2) + (y - b).powi(2)) / (r * r)).exp();
        let river = x - 1.2 - 1.1 * (0.9 * y).sin();
        0.8 + hill(-4.2, 1.8, 1.7, 1.2) + hill(-2.4, 2.6, 1.3, 0.9) + hill(4.8, -1.6, 1.5, 0.9) - 0.4 * (-(river / 0.5).powi(2)).exp()
    };
    let grid = |e: f64, n: usize| linspace(-e, e, n).collect::<Vec<f64>>();
    out.push(relief_slab(&grid(hx, cfg.choose(66, 36)), &grid(hy, cfg.choose(40, 22)), -0.4, land).translate(0.0, 0.0, h));
    // rolled edges left and right
    for q in [-1.0, 1.0] {
        out.push(rod(v(q * hx, -hy, h + 0.5), v(q * hx, hy, h + 0.5), 0.75, 14));
    }
    // the fortress that walks away, and the aide who holds on to it
    out.push(tortoise(cfg).translate(FORT[0], FORT[1], h + 0.7));
    out.push(dragged_aide(cfg));
    let z = h + 0.6;
    // ranks of markers, and the flag of the general
    for i in 0..3 {
        for k in 0..2 {
            out.push(cone(-4.4 + 1.5 * i as f64, -2.8 + 1.5 * k as f64, z, 0.62, 0.45, 1.6, 12));
        }
    }
    out.push(rod(v(-5.9, -2.0, z), v(-5.9, -2.0, z + 4.6), cfg.pick(0.45, 0.55), 12));
    let flag = prism(&[[0.0, 4.5], [2.6, 3.6], [0.0, 1.9]], -0.4, 0.4).rotate(0.0, 0.0, -90.0).translate(-5.9, -2.0, z);
    out.push(flag);
    // a dagger driven through the place that comes next
    let blade = cleaver(cfg, 5.4).rotate(180.0, 0.0, 0.0).translate(0.0, 0.0, 5.0);
    out.push(blade.rotate(0.0, 9.0, 0.0).translate(2.4, -2.5, z));
    union(&out)
}

/// Folding stool: two crossed frames and a seat of hide.
fn stool(cfg: &Cfg) -> Manifold {
    let (r, s) = (cfg.pick(0.52, 0.62), 12);
    let mut out = vec![hull(&[bx(-2.3, 2.3, -1.7, 1.7, 4.3, 4.8), bx(-1.9, 1.9, -1.3, 1.3, 3.8, 4.4)])];
    for y in [-1.4, 1.4] {
        for q in [-1.0, 1.0] {
            out.push(rod(v(-2.0 * q, y, -0.3), v(2.0 * q, y, 4.3), r, s));
        }
    }
    for q in [-2.0, 2.0] {
        out.push(rod(v(q, -1.6, 0.35), v(q, 1.6, 0.35), r, s));
    }
    union(&out)
}

/// Lamellar armor of the warlord on a stand, his helmet with a crest above it, facing -Y; 17 mm high.
fn armor_stand(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(20);
    let e = |p: V3, r: V3| sphere(1.0, s).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        bx(-2.6, 2.6, -0.7, 0.7, -0.4, 0.8),
        bx(-0.7, 0.7, -2.4, 2.4, -0.4, 0.8),
        cyl(0.0, 0.0, 0.0, 0.8, 13.0, s),
        // skirt, breastplate, collar
        hull(&[e(v(0.0, 0.0, 8.6), v(1.9, 1.4, 0.5)), e(v(0.0, 0.0, 4.6), v(2.9, 2.1, 0.5))]),
        hull(&[e(v(0.0, 0.0, 8.4), v(2.0, 1.5, 0.6)), e(v(0.0, -0.2, 11.0), v(2.7, 1.8, 1.5)), e(v(0.0, 0.0, 12.6), v(1.3, 1.1, 0.5))]),
        // helmet with a slit for the eyes
        diff(&hull(&[e(v(0.0, 0.0, 15.2), v(1.5, 1.7, 1.6)), cyl(0.0, 0.0, 13.2, 1.45, 0.6, s)]), &[bx(-1.0, 1.0, -2.4, -1.2, 14.7, 15.2)]),
    ];
    // rows of plates
    for (z, a, b) in [(5.0, 2.8, 2.0), (6.3, 2.5, 1.8), (7.6, 2.2, 1.6), (9.3, 2.35, 1.65), (10.6, 2.65, 1.8)] {
        for i in 0..cfg.choose(9, 6) {
            let t = PI * (0.08 + 0.84 * i as f64 / (cfg.choose(9, 6) - 1) as f64);
            out.push(e(v(-a * t.cos(), -b * t.sin(), z), v(0.5, 0.42, 0.75)));
        }
    }
    for q in [-1.0, 1.0] {
        // shoulder plates over the crossbar, one above the other
        for (x, z, r) in [(2.7, 12.0, 1.25), (3.3, 11.0, 1.2), (3.6, 10.0, 1.1)] {
            out.push(e(v(q * x, 0.0, z), v(r, 1.4, 0.75)));
        }
        out.push(stake(cfg, v(q * 1.2, -0.2, 15.6), v(q * 2.6, -0.4, 17.4), 0.6));
    }
    // crest from front to back
    let crest: Vec<Manifold> = linspace(-60.0, 80.0, 7).map(|a: f64| {
        let (n, c) = a.to_radians().sin_cos();
        e(v(0.0, 1.9 * n, 15.4 + 2.0 * c), v(cfg.pick(0.42, 0.55), 0.7, 0.9))
    }).collect();
    out.extend(crest);
    union(&out)
}

/// Iron-bound chest with a lock, its front to -Y, 6.4 wide.
fn strongbox(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(32);
    let (x, y) = (3.2, 2.1);
    let lid = |x0: f64, x1: f64, r: f64| {
        let round = cyl(0.0, 0.0, 0.0, r, x1 - x0, s).rotate(0.0, 90.0, 0.0).scale(1.0, 1.0, 0.75).translate(x0, 0.0, 3.4);
        &round ^ &bx(-9.0, 9.0, -9.0, 9.0, 3.2, 9.0)
    };
    let mut out = vec![bx(-x, x, -y, y, -0.4, 3.3), lid(-x, x, y), bx(-x - 0.25, x + 0.25, -y - 0.25, y + 0.25, 2.8, 3.4)];
    for u in [-2.4, 0.0, 2.4] {
        out.push(bx(u - 0.5, u + 0.5, -y - 0.3, y + 0.3, -0.4, 3.3));
        out.push(lid(u - 0.5, u + 0.5, y + 0.32));
    }
    out.push(diff(&bx(-0.95, 0.95, -y - 0.75, -y, 1.4, 3.5), &[cyl(0.0, -y - 0.75, 1.9, 0.27, 0.9, 10)]));
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * (x - 0.2), -0.9, 2.2), v(q * (x + 0.55), -0.7, 1.7), v(q * (x + 0.55), 0.7, 1.7), v(q * (x - 0.2), 0.9, 2.2)], &[cfg.pick(0.42, 0.52)], 10));
    }
    union(&out)
}

/// Fire in an iron bowl on three legs.
fn brazier(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out = Vec::new();
    for k in 0..3 {
        let a = 2.0 * PI * k as f64 / 3.0 + PI / 6.0;
        let p = |r: f64, z: f64| v(r * a.cos(), r * a.sin(), z);
        out.push(chain(&[p(3.0, -0.4), p(2.2, 2.0), p(2.6, 5.6)], &[0.7, 0.62, 0.7], 12));
    }
    let t = cfg.pick(0.8, 1.0);
    let bowl = [[0.0, 0.0], [1.4, 0.0], [2.4, 0.9], [3.0, 2.4], [3.3, 2.7], [3.3, 3.4], [3.3 - t, 3.4], [2.3, 2.6], [0.0, 2.6]];
    out.push(cyl(0.0, 0.0, -0.4, 1.1, 3.6, 16)); // carries the bowl
    out.push(lathe(cfg, &bowl, 0.0, 0.0, 3.0, 40));
    for (x, y, r) in [(-1.1, 0.4, 0.85), (0.9, 0.9, 0.8), (0.3, -1.1, 0.85), (0.0, 0.2, 0.9)] {
        out.push(sphere(r, 8).translate(x, y, 5.8));
    }
    out.push(flame(cfg, -0.3, 0.1, 5.6, 4.6, 1.2, rng, 5));
    out.push(flame(cfg, 1.0, -0.2, 5.6, 3.2, 0.9, rng, 4));
    union(&out)
}

/// Square pyramid with its foot at z, half side e, sloping by `PITCH`.
fn pyramid(e: f64, z: f64) -> Manifold {
    let h = e * PITCH.to_radians().tan();
    hull(&[bx(-e, e, -e, e, z - 0.02, z), bx(-0.05, 0.05, -0.05, 0.05, z + h - 0.06, z + h - 0.05)])
}

/// Square ring between the half sides a and b.
fn ring(a: f64, b: f64, z0: f64, z1: f64) -> Manifold {
    diff(&bx(-b, b, -b, b, z0, z1), &[bx(-a, a, -a, a, z0 - 1.0, z1 + 1.0)])
}

fn roof(cfg: &Cfg) -> Manifold {
    let tan = PITCH.to_radians().tan();
    let apex = v(0.0, 0.0, ZW + EAVE * tan);
    let s = cfg.seg(16);
    let mut out = Vec::new();
    // hip poles under the canvas, which stands over them in a ridge
    for [a, b] in CORNERS {
        out.push(rod(v(a * (EAVE - 0.9), b * (EAVE - 0.9), ZW + 0.9), apex, 1.1, s));
    }
    let mut side = Vec::new();
    let n = cfg.choose(11, 7);
    for i in 1..n {
        // pleats that run together at the top
        let u = -EAVE + 2.0 * EAVE * i as f64 / n as f64;
        let r = cfg.pick(0.55, 0.7);
        side.push(chain(&[v(u, -EAVE + 0.5, ZW + 0.5), apex], &[r, 0.75 * r], 10));
    }
    // straps across the slope
    for t in [0.34, 0.68] {
        let e = EAVE * (1.0 - t);
        side.push(rod(v(-e, -e, ZW + EAVE * t * tan), v(e, -e, ZW + EAVE * t * tan), cfg.pick(0.7, 0.8), 12));
    }
    // valance: a tongue under every pleat, with a stud
    let m = cfg.choose(12, 8);
    let w = 2.0 * EAVE / m as f64;
    for i in 0..m {
        let u = -EAVE + w * (i as f64 + 0.5);
        let g = 0.12 * w;
        let tongue = prism(&[[u - 0.5 * w + g, ZW + 0.1], [u - 0.5 * w + g, ZW - 1.0], [u - 0.4, ZW - HANG], [u + 0.4, ZW - HANG], [u + 0.5 * w - g, ZW - 1.0], [u + 0.5 * w - g, ZW + 0.1]], -0.6, 0.6);
        side.push(tongue.rotate(0.0, 0.0, -90.0).translate(0.0, -EAVE + 0.6, 0.0));
        side.push(sphere(cfg.pick(0.42, 0.55), 10).translate(u, -EAVE, ZW - 0.2));
    }
    side.push(bx(-EAVE, EAVE, -EAVE - 0.35, -EAVE + 0.8, ZW, ZW + 0.9));
    let side = union(&side);
    out.extend(FACES.iter().map(|f| on_face(&side, f, 0.0, 0.0)));
    // clan marks in the middle of the slopes
    let at = |t: f64| (-EAVE * (1.0 - t), ZW + EAVE * t * tan);
    for (face, k) in [("front", 0), ("back", 0), ("left", 1), ("right", 1)] {
        let (y, z) = at(0.2);
        let mark = clan_mark(cfg, k, 4.4).translate(0.0, -0.55, 3.4).rotate(PITCH - 90.0, 0.0, 0.0).translate(0.0, y, z);
        out.push(on_face(&mark, face, 0.0, 0.0));
    }
    out.push(pyramid(EAVE, ZW));
    let shell = diff(&union(&out), &[pyramid(ROOM, ZW), bx(-ROOM, ROOM, -ROOM, ROOM, ZW - 1.0, ZW)]);
    // lips inside the walls
    let i = A - TW - 0.35;
    let mut out = vec![shell, ring(i - 1.4, i, ZW - HANG, ZW + 3.2)];
    // finial: an iron cap, a ball, the general's spear with his pennant
    let z = apex[2];
    out.push(cone(0.0, 0.0, z - 3.6, 3.9, 1.7, 3.8, cfg.seg(28)));
    out.push(sphere(2.0, cfg.seg(28)).translate(0.0, 0.0, z + 1.2));
    out.push(spear(cfg, 15.0).translate(0.0, 0.0, z + 0.4));
    let pennant = prism(&[[0.0, 11.0], [4.0, 10.2], [8.2, 10.4], [4.6, 7.0], [0.0, 3.4]], -0.55, 0.55);
    out.push(pennant.rotate(0.0, 0.0, -90.0).translate(0.0, 0.0, z));
    for (a, b) in [([0.0, 9.6], [6.4, 9.6]), ([0.0, 7.6], [4.4, 8.2]), ([0.0, 5.6], [2.6, 6.6])] {
        out.push(rod(v(a[0], 0.0, z + a[1]), v(b[0], 0.0, z + b[1]), cfg.pick(0.75, 0.85), 10));
    }
    &union(&out) ^ &bx(-C, C, -C, C, ZW - HANG - 0.01, 120.0)
}

/// Tortoise with the fortress of the map on its back: a keep with a gate, four towers and a flag. It walks toward +X; the
/// origin is on the ground under its shell.
fn tortoise(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(24);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, s).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        e([0.0, 0.0, 1.3], [2.5, 2.0, 1.7]),
        // the rim of the shell
        e([0.0, 0.0, 1.0], [2.85, 2.3, 0.6]),
        chain(&[v(1.9, 0.0, 1.2), v(3.4, -0.1, 1.7), v(4.2, -0.15, 2.3)], &[0.75, 0.65, 0.7], s),
        e([4.5, -0.2, 2.5], [1.05, 0.85, 0.8]),
        chain(&[v(-2.4, 0.0, 0.9), v(-3.4, 0.0, 0.5)], &[0.5, cfg.pick(0.35, 0.5)], 10),
    ];
    for q in [-1.0, 1.0] {
        // the legs: one pair forward, one pair back, as in a step
        out.push(chain(&[v(1.4, q * 1.3, 0.9), v(1.9 + 0.35 * q, q * 1.9, 0.35)], &[0.75, 0.62], 14));
        out.push(chain(&[v(-1.4, q * 1.3, 0.9), v(-1.9 - 0.35 * q, q * 1.9, 0.35)], &[0.75, 0.62], 14));
        // eyes
        out.push(sphere(cfg.pick(0.34, 0.42), 10).translate(4.8, -0.2 + 0.62 * q, 2.85));
    }
    // plates round the shell
    for k in 0..cfg.choose(10, 6) {
        let a = 2.0 * PI * k as f64 / cfg.choose(10.0, 6.0);
        out.push(e([2.15 * a.cos(), 1.72 * a.sin(), 1.85], [0.55, 0.5, 0.45]));
    }
    // the keep
    let z = 1.9;
    let keep = bx(-1.1, 1.1, -1.0, 1.0, z, z + 2.2);
    out.push(diff(&keep, &[bx(-0.38, 0.38, -1.4, -0.65, z + 0.7, z + 1.6)]));
    for (x, y) in TOWERS {
        out.push(cyl(x, y, z - 0.2, 0.58, 3.2, 14));
        out.push(cyl(x, y, z + 2.6, 0.75, 0.6, 14));
    }
    out.push(rod(v(0.0, 0.0, z + 1.0), v(0.0, 0.0, z + 5.6), cfg.pick(0.42, 0.55), 12));
    let flag = prism(&[[0.0, 5.7], [2.4, 4.8], [0.0, 3.9]], -0.4, 0.4).rotate(0.0, 0.0, 90.0);
    out.push(flag.translate(0.0, 0.0, z));
    // its mouth is a thin smile
    diff(&union(&out), &[chain(&[v(4.6, -1.15, 2.15), v(5.5, -0.75, 2.2), v(5.7, -0.2, 2.25), v(5.4, 0.4, 2.2)], &[cfg.pick(0.16, 0.22)], 8)])
}

/// Towers of the fortress, from the middle of the shell.
const TOWERS: [(f64, f64); 4] = [(-1.1, -1.0), (1.1, -1.0), (1.1, 1.0), (-1.1, 1.0)];

/// Goblin aide in the frame of `map_table`, flat on the hills of the map: its hands on the rear towers, its face to the
/// front, one foot against the end of the table, the other in the air.
fn dragged_aide(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let y = FORT[1];
    let (hips, chest) = (v(-4.5, y, 10.2), v(-1.0, y, 10.0));
    let mut out = vec![
        chain(&[hips, chest], &[1.35, 1.2], s),
        // skirts of its jerkin
        chain(&[hips + v(-0.7, 0.0, -0.1), hips + v(0.6, 0.0, 0.0)], &[1.55, 1.3], s),
        goblin_head(cfg, Mood::Winces, [v(1.8, 0.6, 1.3), v(2.1, 1.0, 2.6)])
            .rotate(0.0, 0.0, 35.0)
            .translate(0.6, y - 0.3, 11.9),
        // the leg in the air
        chain(&[v(-4.7, y + 0.7, 10.3), v(-6.9, y + 1.1, 10.1), v(-8.6, y + 1.2, 11.3)], &[0.85, 0.7, 0.55], s),
        e([-9.0, y + 1.2, 11.7], [0.6, 0.65, 1.0]),
        // the leg that brakes: its toes hook over the end of the table
        chain(&[v(-4.7, y - 0.7, 10.0), v(-6.5, y - 1.0, 9.4), v(-7.7, y - 1.1, 8.0)], &[0.85, 0.7, 0.55], s),
        e([-7.5, y - 1.1, 7.3], [0.6, 0.65, 1.05]),
    ];
    for q in [-1.0, 1.0] {
        let tower = v(FORT[0] - 1.1, y + q, 11.4);
        let hand = tower + v(-0.5, 0.2 * q, 0.0);
        out.push(chain(&[chest + v(0.2, q * 0.9, 0.2), v(1.3, y + 2.1 * q, 9.7), hand], &[0.66, 0.58, 0.56], s));
        out.push(e([hand[0] + 0.1, hand[1], hand[2]], [0.75, 0.75, 0.7]));
    }
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bodies(m: &Manifold) -> usize {
        m.status().unwrap();
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// Tortoise and aide are one body each; both are fast on the table, and the head of the tortoise is beyond its edge.
    #[test]
    fn the_fortress_walks() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let beast = tortoise(cfg).translate(FORT[0], FORT[1], 8.1);
            let aide = dragged_aide(cfg);
            assert_eq!([bodies(&beast), bodies(&aide)], [1, 1], "fdm {fdm}");
            assert!((&beast ^ &aide).volume() > 0.2, "no hold on the towers, fdm {fdm}");
            assert_eq!(bodies(&map_table(cfg, &mut Rng::new(196))), 1, "fdm {fdm}");
            assert!(crate::kits::village::bounds(&beast)[3] > 9.0);
        }
    }
}
