//! Armory (#1551), 2x2. Pieces: armory, roof.
//!
//! A strong room of ashlar behind an iron-bound door, under a stepped roof of stone slabs that lifts off. Every wall inside carries
//! arms: spears at the back, shields on the left, crossbows on the right; the armorer works beside the door. One helmet is missing:
//! a hermit crab leaves with it.
use crate::geom::v;
use crate::kits::isle::*;
use crate::kits::isle_yard::*;
use crate::kits::mountain::{barrel, flag_joints};
use crate::kits::river::sculpted;
use crate::kits::underdark::{filled, frustum};
use crate::kits::village::{at, bevel_plate, bx, chain, cyl, cyl_x, diff, hull, rod, sphere, torus, union};
use crate::kits::village_props::anvil;
use crate::rng::Rng;
use crate::sdf::add;
use crate::{Built, Cfg, Manifold, Result};

const R: f64 = crate::kits::village::G - EDGE;
/// Outer faces and room: x0, x1, y0, y1.
const HOUSE: [f64; 4] = [-22.0, 22.0, -20.6, 23.4];
const ROOM: [f64; 4] = [-19.0, 19.0, -17.6, 20.4];
const T: f64 = 3.0;
/// Top of the walls, where the roof lies.
const TOP: f64 = 36.0;
/// Middle of the door, its clear width and height.
const DOOR: [f64; 3] = [-7.0, 12.0, 30.5];
/// Barred windows in the side walls: place along the wall (y), width, height, sill.
const WINDOW: [f64; 4] = [1.4, 7.0, 9.0, 21.0];
/// Middles of the walls that carry a key of the roof: (x, y, direction of the wall).
const KEYS: [[f64; 3]; 4] = [[-20.5, 12.0, 90.0], [20.5, 12.0, 90.0], [-11.0, 21.9, 0.0], [11.0, -19.1, 0.0]];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1551);
    filled(vec![("armory", armory(cfg, &mut rng)), ("roof", roof(cfg, &mut rng))])
}

/// From a wall that looks to -Y at y = 0 to one of the four outer faces or, with `room`, to a wall of the room; `u` along it.
fn on(m: &Manifold, face: usize, u: f64, room: bool) -> Manifold {
    let r = if room { ROOM } else { HOUSE };
    let (cx, cy) = (0.5 * (r[0] + r[1]), 0.5 * (r[2] + r[3]));
    // walls of the room look inward: the one at the back looks to -Y
    let off = if room { 0.5 * (r[3] - r[2]) } else { -0.5 * (r[3] - r[2]) };
    m.translate(u, off, 0.0).rotate(0.0, 0.0, 90.0 * face as f64).translate(cx, cy, 0.0)
}

fn armory(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x0, x1, y0, y1] = HOUSE;
    let plate = bevel_plate(-R, R, -R, R, YARD, 0.6);
    // the foot of the walls is sloped like the sea walls
    let foot = frustum(&[x0 - 1.6, x1 + 1.6, y0 - 1.6, y1 + 1.6], YARD - 0.2, &[x0, x1, y0, y1], YARD + 7.0);
    let shell = &bx(x0, x1, y0, y1, 0.0, TOP) + &foot;
    let shell = &shell - &ashlar_box(cfg, HOUSE, false, 8, rng);

    let [u, w, h, sill] = WINDOW;
    let [frame, hole, bars] = barred_window(cfg, w, h, T, sill);
    // `u` counts along the face: to the back on the right side, to the front on the left one
    let windows = [(1, u), (3, -u)];
    let [dx, dw, dh] = DOOR;
    let mut solid = vec![plate, shell, on(&door_frame(dw, dh).translate(0.0, 0.0, YARD), 0, dx, false)];
    solid.extend(windows.map(|(f, u)| on(&frame, f, u, false)));

    let door = crate::kits::capital::xz_prism(&opening(dw, dh), y0 - 6.0, ROOM[2] + 1.0).translate(dx, 0.0, YARD);
    let mut cuts = vec![
        bx(ROOM[0], ROOM[1], ROOM[2], ROOM[3], YARD, TOP + 1.0),
        ashlar_box(cfg, ROOM, true, 8, rng),
        door,
    ];
    cuts.extend(windows.map(|(f, u)| on(&hole, f, u, false)));
    // flags of the floor, and those of the yard in front of the house
    let inside = &bx(ROOM[0] + 0.4, ROOM[1] - 0.4, ROOM[2] + 0.4, ROOM[3] - 0.4, 0.0, 9.0) + &bx(-R + 0.8, R - 0.8, -R + 0.8, y0 - 1.9, 0.0, 9.0);
    cuts.push(&union(&flag_joints(cfg, -R, R, -R, R, YARD, rng, 6.4, &[])) ^ &inside);

    let mut out = vec![diff(&union(&solid), &cuts)];
    out.extend(windows.map(|(f, u)| on(&bars, f, u, false)));
    out.extend(KEYS.map(|[x, y, a]| key(T, [x, y], a, TOP)));
    out.extend(outside(cfg));
    out.extend(stock(cfg));
    out.extend(workshop(cfg));
    &union(&out) ^ &bx(-R, R, -R, R, 0.0, 60.0)
}

/// The door, shields and arms on the outer faces, and the thief.
fn outside(cfg: &Cfg) -> Vec<Manifold> {
    let [dx, dw, dh] = DOOR;
    let leaf = iron_door(cfg, dw, dh, -1.0).translate(dx + dw + 2.0, 0.0, YARD);
    let mut out = vec![
        // the leaf stands on the yard, clear of the sloped foot; blocks behind it carry the hinges
        on(&leaf.translate(0.0, -1.6, 0.0), 0, 0.0, false),
        on(&bx(-0.3, dw - 0.3, -1.8, 0.3, YARD + 2.0, YARD + 23.0).translate(dx + 0.5 * dw + 2.3, 0.0, 0.0), 0, 0.0, false),
        // big shield with crossed spears on the back, a shield on each side of the front
        on(&shield(cfg, 15.0, 18.5).translate(0.0, -0.3, 31.0), 2, 0.0, false),
        on(&shield(cfg, 6.2, 8.5).translate(-18.2, 0.0, 28.0), 0, 0.0, false),
        on(&shield(cfg, 6.2, 8.5).translate(17.8, 0.0, 28.0), 0, 0.0, false),
    ];
    for s in [-1.0, 1.0] {
        let (a, b) = (v(-13.0 * s, -0.35, 9.5), v(13.0 * s, -0.35, 31.0));
        let d = (b - a).unit();
        let r = cfg.pick(0.6, 0.7);
        let head = hull(&[at(&sphere(0.9, 16), b), at(&sphere(0.45, 12), b + d * 3.6)]);
        out.push(on(&union(&[rod(a, b, r, 16), head]), 2, 0.0, false));
        // shields in front of and behind each window, and a ring for a horse under it
        let face = if s > 0.0 { 1 } else { 3 };
        out.extend([-14.0, 14.0].map(|u| on(&shield(cfg, 8.0, 10.5), face, u, false).translate(0.0, 0.0, 30.0)));
        out.push(on(&mooring_ring(cfg, v(0.0, 0.0, 15.0), v(0.0, -1.0, 0.0)), face, 0.0, false));
    }
    // the hermit crab under its kettle hat steps over the threshold
    let k = ground(v(-9.4, -21.4, YARD - 0.1), 12.0);
    let hat = crate::kits::place::Local::new(k.p(0.0, 1.0, 2.7), k.r * crate::geom::rot(12.0, 0.0, 0.0), 1.0);
    let mut thief = crab(cfg, &k, [[1.9, -2.1, 1.3], [-1.9, -2.1, 1.3]]);
    thief.push(add(k.ell([0.0, 1.0, 1.9], [1.5, 1.5, 1.3]), 0.2));
    thief.extend(kettle_hat(&hat));
    out.push(sculpted(cfg, &thief));
    out
}

/// Arms along the walls of the room.
fn stock(cfg: &Cfg) -> Vec<Manifold> {
    let up = |m: Manifold, x: f64, z: f64| m.translate(x, 0.0, z);
    let mut out = vec![
        // the back wall: spears, and the armor of the castellan beside them
        on(&up(spear_rack(cfg, 23.0, 8), -6.0, YARD), 0, 0.0, true),
        armor_stand(cfg).translate(10.6, 14.6, YARD),
    ];
    // left wall (it looks to +X): shields in two rows on a ledge, on both sides of the window
    for u in [-13.4, -4.0, 12.2] {
        let low = up(shield(cfg, 8.0, 10.5), u, YARD + 13.0);
        out.push(on(&low, 1, 0.0, true));
    }
    for u in [-13.4, 12.2] {
        out.push(on(&up(shield(cfg, 8.0, 10.5), u, YARD + 26.0), 1, 0.0, true));
    }
    out.push(on(&bx(-18.0, 17.4, -2.0, 0.3, YARD - 0.2, YARD + 2.8), 1, 0.0, true));
    // right wall: crossbows on both sides of its window, one of them has been taken off its pegs;
    // the one beside the bench hangs clear of its top
    for (u, z) in [(-12.0, 1.5), (-12.0, 17.0), (11.6, 4.0)] {
        out.push(on(&up(crossbow(cfg), u, YARD + z), 3, 0.0, true));
    }
    for x in [9.4, 13.8] {
        out.push(on(&peg(cfg, x, YARD + 27.0, cfg.pick(0.6, 0.7), 2.4), 3, 0.0, true));
    }
    out.push(bolt_barrel(cfg).translate(15.4, 4.4, YARD));
    out
}

/// The armorer's bench at the front wall, with a helmet in the vise, the anvil on its block, a tub and a grindstone.
fn workshop(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(28);
    let (y0, y1) = (ROOM[2] - 0.3, ROOM[2] + 6.2);
    let z = YARD + 9.0;
    let thin = cfg.r_haft(0.5);
    let mut out = vec![
        bx(2.6, 18.9, y0, y1, z - 1.4, z),
        bx(3.2, 5.2, y0, y1 - 0.6, YARD - 0.2, z - 1.0),
        bx(16.4, 18.4, y0, y1 - 0.6, YARD - 0.2, z - 1.0),
        bx(4.0, 17.4, y0, y0 + 2.4, YARD - 0.2, z - 1.0),
        // vise with a helmet to be beaten straight
        bx(4.0, 6.4, y1 - 3.0, y1 + 0.5, z - 0.2, z + 1.8),
        rod(v(5.2, y1 + 0.2, z + 0.8), v(5.2, y1 + 1.8, z + 0.8), thin, 16),
        rod(v(3.9, y1 + 1.6, z + 0.8), v(6.5, y1 + 1.6, z + 0.8), thin, 16),
        at(&sculpted(cfg, &kettle_hat(&ground(v(0.0, 0.0, 0.0), 0.0))), v(5.2, y1 - 1.7, z + 1.8)),
        // hammer, tongs and a row of rivets
        rod(v(8.6, y1 - 3.9, z + 0.4), v(12.0, y1 - 1.6, z + 0.4), thin, 16),
        bx(-0.9, 0.9, -1.4, 1.4, -0.1, 1.5).rotate(0.0, 0.0, 34.0).translate(12.0, y1 - 1.6, z),
        chain(&[v(14.0, y1 - 1.0, z + 0.35), v(14.6, y1 - 3.0, z + 0.35), v(14.2, y1 - 4.6, z + 0.35)], &[thin], 12),
        chain(&[v(15.2, y1 - 1.0, z + 0.35), v(14.6, y1 - 3.0, z + 0.35), v(15.1, y1 - 4.6, z + 0.35)], &[thin], 12),
        // hammers on a rail over the bench
        bx(3.6, 17.8, y0, y0 + 1.3, z + 11.6, z + 13.4),
        // anvil on its block
        cyl(5.6, -2.4, YARD - 0.2, 3.3, 5.6, s),
        torus(3.2, 0.5, 12, s).translate(5.6, -2.4, YARD + 3.8),
        anvil(cfg, 5.6, -2.4, YARD + 5.3),
        barrel(cfg, -15.6, -14.0, YARD - 0.1, 2.9, 7.0),
    ];
    for (i, x) in [5.4, 8.6, 11.8, 15.0].into_iter().enumerate() {
        let l = 7.0 - 0.7 * i as f64;
        out.push(bx(x - 0.55, x + 0.55, y0, y0 + 1.7, z + 12.5 - l, z + 12.6));
        out.push(bx(x - 1.5, x + 1.5, y0, y0 + 2.0, z + 12.0 - l, z + 13.6 - l));
    }
    // grindstone in its trough, with a crank
    let (gx, gy, gz) = (-13.4, 12.6, YARD + 5.2);
    out.push(diff(&bx(gx - 2.4, gx + 2.4, gy - 4.4, gy + 4.4, YARD - 0.2, YARD + 2.8), &[bx(gx - 1.6, gx + 1.6, gy - 3.6, gy + 3.6, YARD + 1.6, YARD + 4.0)]));
    out.push(cyl_x(gy, gz, 4.1, gx - 0.9, gx + 0.9, cfg.seg(48)));
    out.push(cyl_x(gy, gz, 0.8, gx - 2.4, gx + 3.6, s));
    for q in [-1.0, 1.0] {
        out.push(hull(&[bx(gx + 2.0 * q - 0.5, gx + 2.0 * q + 0.5, gy - 1.6, gy + 1.6, YARD, YARD + 1.0), cyl_x(gy, gz, 1.2, gx + 2.0 * q - 0.5, gx + 2.0 * q + 0.5, s)]));
    }
    out.push(chain(&[v(gx + 3.4, gy, gz), v(gx + 3.4, gy - 1.6, gz + 1.6), v(gx + 5.4, gy - 1.6, gz + 1.6)], &[thin], 16));
    out
}

/// Slabs in five steps over a hollow whose sides rise at 45 degrees; the top slab carries the trident of the fortress.
fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [cx, cy] = [0.5 * (HOUSE[0] + HOUSE[1]), 0.5 * (HOUSE[2] + HOUSE[3])];
    let half = |i: usize| 23.7 - 3.1 * i as f64;
    let step = 3.1;
    let mut slabs = Vec::new();
    let mut cuts = Vec::new();
    let (g, dep) = (cfg.pick(0.35, 0.6), cfg.pick(0.4, 0.45));
    for i in 0..5 {
        let (a, z) = (half(i), TOP + step * i as f64);
        slabs.push(bevel_plate(-a, a, -a, a, step, 0.7).translate(0.0, 0.0, z));
        // joints between the slabs of a step, down its front and over what shows of its top
        let mut ring = &bx(-a - 1.0, a + 1.0, -a - 1.0, a + 1.0, z, z + step + 0.1) - &bx(dep - a, a - dep, dep - a, a - dep, z - 1.0, z + step - dep);
        if i < 4 {
            let b = half(i + 1);
            ring = &ring - &bx(-b, b, -b, b, z - 1.0, z + step + 1.0);
        }
        let n = 5 - i / 2;
        for k in 0..n {
            let u = -a + 2.0 * a * (k as f64 + 0.5 + 0.25 * (-1.0f64).powi(i as i32) + rng.uniform(-0.06, 0.06)) / n as f64;
            let line = &bx(u - g / 2.0, u + g / 2.0, -a - 1.0, a + 1.0, z - 1.0, z + step + 1.0) + &bx(-a - 1.0, a + 1.0, u - g / 2.0, u + g / 2.0, z - 1.0, z + step + 1.0);
            cuts.push(&line ^ &ring);
        }
    }
    let top = TOP + 5.0 * step;
    let room = 0.5 * (ROOM[1] - ROOM[0]);
    let rise = 12.0;
    cuts.push(frustum(&[-room, room, -room, room], TOP - 0.01, &[rise - room, room - rise, rise - room, room - rise], TOP + rise));
    let body = &diff(&union(&slabs), &cuts).translate(cx, cy, 0.0) - &union(&KEYS.map(|[x, y, a]| keyhole(cfg, T, [x, y], a, TOP)));

    // the trident lies on the top slab, with an iron ring at each corner to lift the slab by
    let r = cfg.pick(0.6, 0.7);
    let p = |a: f64, b: f64| v(cx + a, cy + b, top + 0.2);
    let mut out = vec![
        body,
        rod(p(0.0, -7.0), p(0.0, 7.0), r, 16),
        chain(&[p(-3.6, 6.0), p(-3.4, 2.6), p(-1.8, 0.8), p(1.8, 0.8), p(3.4, 2.6), p(3.6, 6.0)], &[r], 16),
    ];
    for s in [-1.0, 1.0] {
        for q in [-1.0, 1.0] {
            out.push(torus(1.7, cfg.pick(0.5, 0.65), 12, cfg.seg(40)).translate(cx + 7.6 * s, cy + 7.6 * q, top + 0.3));
        }
    }
    union(&out)
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }

    /// The crossbow beside the bench does not run into it.
    #[test]
    fn crossbows_clear_the_bench() {
        use super::*;
        let cfg = &Cfg { draft: true, ..Cfg::default() };
        let bench = union(&workshop(cfg));
        assert!(stock(cfg)[8..11].iter().all(|m| (m ^ &bench).volume() < 1e-6));
    }
}
