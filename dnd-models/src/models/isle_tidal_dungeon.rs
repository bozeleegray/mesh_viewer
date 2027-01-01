//! Tidal Dungeon (#1559), 3x2. Pieces: cells, gate, guardroom.
//!
//! The sea comes in through a sluice in the front wall and stands in the corridor; at high tide it reaches the fringe of weed on the
//! walls, at the height of a prisoner's head. Its gate is a piece of its own that slides in a slot, and is lifted by the winch
//! beside it. Water stairs rise to a landing with the door to the shore. Four cells open on the corridor: in the first a skeleton
//! has died in the bathtub, with its duck; the octopus has taken the sword of the guard; the crab is in irons for theft. The fourth
//! cell is dry, costs extra, and its door stands open. The guard room above lifts off with its floor.
use crate::geom::{v, V3};
use crate::kits::capital::{bed, hearth, stool, xz_prism};
use crate::kits::coast::{egg, gull};
use crate::kits::fey::teacup;
use crate::kits::isle::*;
use crate::kits::isle_life::{bucket, fish_plate, flagstones, mug, trestle};
use crate::kits::isle_yard::*;
use crate::kits::mountain::{barrel, fire_basket};
use crate::kits::river::{sculpted, standing_lantern};
use crate::kits::swamp::{lantern, water_plate, WATER};
use crate::kits::underdark::{ball, filled, lathe, shackles};
use crate::kits::village::{at, bx, chain, cyl, cyl_y, diff, hull, prism, rod, sphere, torus, union, G};
use crate::kits::village_props::skull;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half the size of the plate.
const RX: f64 = 1.5 * G - EDGE;
const RY: f64 = G - EDGE;
/// Outer faces and room: x0, x1, y0, y1. To the right of the house lies the shore.
const HOUSE: [f64; 4] = [-36.8, 29.0, -21.0, 24.4];
const ROOM: [f64; 4] = [-33.8, 26.0, -18.0, 21.4];
const T: f64 = 3.0;
/// Top of the walls, where the guard room lies.
const TOP: f64 = 39.0;
/// Wall between corridor and cells: its front face and thickness. Partitions between the cells.
const FRONT: f64 = 4.0;
const THIN: f64 = 2.4;
const PART: f64 = 2.0;
/// Floor of the wet cells, and of the landing and the dry cell.
const WET: f64 = 3.6;
const DRY: f64 = 6.4;
/// Clear width and height of the doors of the cells and of the door to the shore; the middle of the latter (y).
const CELL: [f64; 2] = [9.0, 29.5];
const DOOR: [f64; 3] = [-10.5, 12.0, 30.5];
/// Landing: its left edge; the steps before it go down to the left.
const LANDING: f64 = 14.6;
const TREAD: f64 = 3.0;
/// Sluice: middle, half width of its block, front and rear of the block, clear width and height.
const SLUICE: f64 = -20.0;
const BLOCK: [f64; 3] = [11.0, -23.4, -14.2];
const MOUTH: [f64; 2] = [12.6, 31.0];
/// Slot of the gate: half width, y0, y1, bottom.
const SLOT: [f64; 4] = [8.2, -19.6, -16.8, 1.4];
/// How far the high-water line lies over that of the sea outside, for the weed and for the barnacles.
const TIDE: [f64; 2] = [19.0, 9.0];
/// Floor of the guard room.
const DECK: f64 = TOP + 5.0;
/// Winch: middle and height of its axle.
const WINCH: V3 = v(-2.6, -15.2, 13.0);
/// Keys under the guard room: x, y, direction of the wall.
const KEYS: [[f64; 3]; 4] = [[-35.3, 12.0, 90.0], [27.5, 13.0, 90.0], [10.0, -19.5, 0.0], [-3.6, 22.9, 0.0]];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1559);
    filled(vec![("cells", cells(cfg, &mut rng)), ("gate", gate(cfg)), ("guardroom", guardroom(cfg, &mut rng))])
}

/// Width of a cell, and the middle of the i-th from the left.
fn pitch() -> f64 {
    (ROOM[1] - ROOM[0] + PART) / 4.0
}

fn middle(i: usize) -> f64 {
    ROOM[0] + pitch() * (i as f64 + 0.5) - 0.5 * PART
}

fn floor(i: usize) -> f64 {
    if i == 3 { DRY } else { WET }
}

fn cells(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x0, x1, y0, y1] = HOUSE;
    let [a, b, c, d] = ROOM;
    let back = FRONT + THIN;
    let [bw, by0, by1] = BLOCK;
    let wide = pitch() - PART;
    // the room is open to the plate; floors, stairs and inner walls stand in it
    let ring = &(&bx(x0, x1, y0, y1, 0.0, TOP) - &bx(a, b, c, d, -1.0, TOP + 1.0)) - &ashlar_box(cfg, HOUSE, false, 9, rng);
    let block = bx(SLUICE - bw, SLUICE + bw, by0, by1, 0.0, TOP);
    let faced = |x: f64, y: f64, s: f64| flat_joints(cfg, -bw, bw, 9, |_| 0.0, &mut Rng::new(1560 + s as u64)).rotate(0.0, 0.0, 180.0 * s).translate(x, y, 0.0);
    let block = diff(&block, &[faced(SLUICE, by0, 0.0), faced(SLUICE, by1, 1.0)]);
    let mut shell = vec![
        ring,
        block,
        bx(a - 0.3, b + 0.3, FRONT, back, 0.0, TOP),
        // the shore on the right, the sea everywhere else
        water_plate(cfg, 3.0, 2.0, rng, &[], None, &[]),
        bx(x1 - 1.0, RX, -RY, RY, 0.0, YARD),
        // landing
        bx(LANDING, b + 0.3, c - 0.3, FRONT + 0.3, 0.0, DRY),
    ];
    shell.extend((1..4).map(f64::from).map(|k| bx(LANDING - TREAD * k, LANDING, c - 0.3, FRONT + 0.3, 0.0, DRY - k)));
    for i in 0..4 {
        let m = middle(i);
        shell.push(bx(m - 0.5 * wide - 0.3, m + 0.5 * wide + 0.3, back - 0.3, d + 0.3, 0.0, floor(i)));
        if i < 3 {
            let x = m + 0.5 * wide;
            shell.push(bx(x, x + PART, back - 0.3, d + 0.3, 0.0, TOP));
        }
    }
    let [dy, dw, dh] = DOOR;
    let u = dy - 0.5 * (y0 + y1);
    shell.push(on_wall(&door_frame(dw, dh).translate(0.0, 0.0, DRY), HOUSE, false, 1, u));
    // steps up to it from the shore
    for (k, x) in [5.4, 2.8].into_iter().enumerate() {
        shell.push(bx(x1 - 0.3, x1 + x, dy - 7.6, dy + 7.6, 0.0, YARD + 1.13 * (k + 1) as f64));
    }
    shell.push(door_frame(MOUTH[0], MOUTH[1]).translate(SLUICE, by0, WATER));

    let mut cuts = vec![
        xz_prism(&opening(MOUTH[0], MOUTH[1]), by0 - 5.0, by1 + 1.0).translate(SLUICE, 0.0, WATER),
        bx(SLUICE - SLOT[0], SLUICE + SLOT[0], SLOT[1], SLOT[2], SLOT[3], TOP + 1.0),
        on_wall(&xz_prism(&opening(dw, dh), -4.0, T + 1.0).translate(0.0, 0.0, DRY), HOUSE, false, 1, u),
        flagstones(cfg, [LANDING, b, c, FRONT], DRY, rng, &[]),
        flagstones(cfg, [x1 + 5.4, RX, -RY, RY], YARD, rng, &[]),
        // courses on the wall of the cells and in the corridor
        // over the steps
        &flat_joints(cfg, a, b, 9, |_| FRONT, rng) ^ &bx(a, b, c, d, DRY + 1.0, TOP),
        &flat_joints(cfg, -b, -a, 9, |_| -c, rng).rotate(0.0, 0.0, 180.0) ^ &bx(SLUICE + bw + 0.3, b, c - 5.0, c + 5.0, DRY + 1.0, TOP),
    ];
    let mut bars = Vec::new();
    for i in 0..4 {
        let to = v(middle(i), FRONT, 0.0);
        let [frame, hole, grille] = barred_window(cfg, CELL[0], CELL[1], THIN, floor(i));
        shell.push(at(&frame, to));
        cuts.push(at(&hole, to));
        let mid = 0.5 * THIN;
        // two more cross bars, and a lock
        let r = cfg.pick(0.5, 0.6);
        let z = floor(i);
        let rail = |h: f64| bx(-0.5 * CELL[0] - 0.3, 0.5 * CELL[0] + 0.3, mid - r, mid + r, z + h - r, z + h + r);
        let door = union(&[grille, rail(2.6), rail(20.0), bx(1.6, 4.0, mid - 1.1, mid + 1.1, z + 10.6, z + 13.4)]);
        bars.push(if i < 3 {
            at(&door, to)
        } else {
            // the door of the dry cell stands open, its hinges on the right
            door.translate(0.5 * CELL[0], -mid, 0.0).rotate(0.0, 0.0, -90.0).translate(to[0] + 0.5 * CELL[0], FRONT + 0.4, 0.0)
        });
        if i < 3 {
            // puddles
            cuts.push(ball(cfg, to[0] + 2.6, back + 3.4, z + 1.1, 1.4, [1.5, 1.1, 1.0], 28));
        }
    }
    let mut out = vec![diff(&union(&shell), &cuts)];
    out.extend(bars);
    out.extend(KEYS.map(|[x, y, a]| key(T, [x, y], a, TOP)));
    out.extend(growth(cfg, rng));
    out.extend(winch(cfg));
    out.extend(prisoners(cfg));
    out.extend(shore(cfg));
    &union(&out) ^ &bx(-RX, RX, -RY, RY, 0.0, 70.0)
}

/// Weed and barnacles: outside at the foot of the wall, inside at the height of the tide.
fn growth(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let [a, b, c, d] = ROOM;
    let [bw, by0, _] = BLOCK;
    // `sea_foot` is made for the sloped sea wall, whose edge lies 3.1 mm before the face
    let edge = HOUSE[2] - 3.05;
    let mut out = sea_foot(cfg, edge, [HOUSE[0], SLUICE - bw], -30.5, 41, rng);
    out.extend(sea_foot(cfg, edge, [SLUICE + bw, 28.4], 12.0, 42, rng));
    out.push(sea_rock(cfg, &[(v(0.0, by0 + 1.4, 2.0), v(3.4, 2.4, 4.6)), (v(-5.0, by0 + 1.8, 1.8), v(2.4, 1.8, 2.8))], 43));

    let mut fringe = |on: &dyn Fn(f64) -> (V3, V3), u: [f64; 2]| {
        let at = |up: f64| {
            move |u: f64, z: f64| {
                let (p, n) = on(u);
                (p.with_z(z + up), n)
            }
        };
        out.push(weed(cfg, &at(TIDE[0]), u, 1.7, rng));
        out.push(barnacles(cfg, &at(TIDE[1]), [u[0] + 1.0, u[1] - 1.0], 1.5, ((u[1] - u[0]) / cfg.pick(1.8, 3.6)) as usize, rng));
    };
    // front wall and left wall of the corridor
    fringe(&|u| (v(u, c, 0.0), v(0.0, 1.0, 0.0)), [SLUICE + bw + 0.8, b - 0.8]);
    fringe(&|u| (v(a, u, 0.0), v(1.0, 0.0, 0.0)), [c + 5.0, FRONT - 0.8]);
    // the wet cells: back walls, except behind the octopus, and the left wall of the first
    let half = 0.5 * (pitch() - PART) - 0.8;
    for i in [0, 2] {
        let m = middle(i);
        fringe(&|u| (v(u, d, 0.0), v(0.0, -1.0, 0.0)), [m - half, m + half]);
    }
    fringe(&|u| (v(a, u, 0.0), v(1.0, 0.0, 0.0)), [FRONT + THIN + 0.8, d - 0.8]);
    out
}

/// The winch for the gate beside the sluice: its chain runs up the wall and over a wheel to the slot.
fn winch(cfg: &Cfg) -> Vec<Manifold> {
    let w = WINCH;
    let c = ROOM[2];
    let mut out = vec![at(&crate::kits::isle_life::winch(cfg, 3.0, 4.8), w)];
    for q in [-1.0, 1.0] {
        let x = w[0] + 4.0 * q;
        // stand on both sides, tied to the wall
        out.push(hull(&[bx(x - 0.7, x + 0.7, c - 0.2, w[1] + 2.6, 0.5, WATER + 1.0), bx(x - 0.7, x + 0.7, c - 0.2, w[1] + 1.4, w[2] - 1.4, w[2] + 1.4)]));
    }
    // wheel on a bracket at the head of the slot
    let (x, z) = (SLUICE + BLOCK[0] + 2.0, TOP - 4.6);
    let y = c + 0.75;
    let s = cfg.seg(32);
    out.push(cyl_y(x, z, 1.9, c - 0.3, c + 1.7, s));
    out.push(at(&torus(1.9, cfg.pick(0.5, 0.6), 12, s).rotate(90.0, 0.0, 0.0), v(x, c + 1.5, z)));
    out.push(iron_chain(cfg, &[v(w[0], y, w[2] + 0.6), v(w[0] - 1.0, y, z - 8.0), v(x + 1.2, y, z + 1.2)], v(0.0, 1.0, 0.0)));
    out.push(iron_chain(cfg, &[v(x - 1.0, y, z + 1.8), v(SLUICE + BLOCK[0] - 0.4, y, TOP - 2.2)], v(0.0, 1.0, 0.0)));
    out
}

/// What lives in the four cells.
fn prisoners(cfg: &Cfg) -> Vec<Manifold> {
    let back = ROOM[3];
    let s = cfg.seg(32);
    let mut out = Vec::new();

    // 1: the skeleton in the tub, its arms over the rim; the duck swims between its feet
    let (x, y, z) = (middle(0), 15.4, WET - 0.1);
    let w = cfg.pick(0.8, 1.1);
    let tub = lathe(cfg, &[[0.0, 0.0], [3.5, 0.0], [4.0, 5.4], [4.0 - w, 5.4], [3.8 - w, 4.2], [0.0, 4.2]], 0.0, 0.0, 0.0, 48);
    let hoop = |h: f64, r: f64| lathe(cfg, &[[r - 0.5, h - 0.8], [r + 0.35, h - 0.45], [r + 0.35, h + 0.35], [r - 0.5, h + 0.7]], 0.0, 0.0, 0.0, 48);
    out.push(at(&union(&[tub, hoop(1.4, 3.6), hoop(3.9, 3.88)]).scale(1.25, 1.15, 1.0).rotate(0.0, 0.0, 90.0), v(x, y, z)));
    let bone = cfg.pick(0.5, 0.62);
    let w = z + 4.1;
    out.push(skull(cfg, x, y + 2.6, w + 3.4, 3.6, 0.0));
    out.push(chain(&[v(x, y + 3.0, w - 0.3), v(x, y + 2.9, w + 2.0)], &[0.8, 0.65], s));
    // shoulders, ribs over the water, arms, a knee
    out.push(chain(&[v(x - 2.0, y + 2.4, w + 1.2), v(x, y + 2.9, w + 1.5), v(x + 2.0, y + 2.4, w + 1.2)], &[bone], 14));
    out.push(at(&torus(1.3, bone, 10, s), v(x, y + 1.9, w + 0.3)));
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(x + 2.0 * q, y + 2.4, w + 1.2), v(x + 4.4 * q, y + 1.0, w + 1.5), v(x + 4.9 * q, y - 0.6, w - 1.6)], &[bone], 14));
        out.push(ball(cfg, x + 4.9 * q, y - 0.7, w - 2.0, 0.85, [0.9, 0.9, 1.2], 14));
    }
    out.push(chain(&[v(x + 1.4, y - 0.4, w - 0.4), v(x + 1.3, y - 1.4, w + 1.8), v(x + 1.4, y - 2.8, w - 0.4)], &[bone, bone + 0.2, bone], 14));
    let duck = v(x - 1.3, y - 1.8, w + 0.5);
    let tip = cfg.pick(0.35, 0.5);
    out.extend([
        egg(cfg, duck, v(1.0, 1.35, 0.85)),
        egg(cfg, duck + v(0.0, 1.2, 0.55), v(0.45, 0.5, 0.45)),
        egg(cfg, duck + v(0.0, -0.7, 1.2), v(0.75, 0.75, 0.75)),
        hull(&[egg(cfg, duck + v(0.0, -1.2, 1.1), v(0.5, 0.3, tip)), egg(cfg, duck + v(0.0, -1.75, 1.1), v(0.4, tip, tip))]),
    ]);

    // 2: the octopus on the back wall, and the scabbard it has no use for
    let m = middle(1);
    out.push(octopus(cfg, &|u, z| (v(m + u, back, z), v(0.0, -1.0, 0.0)), 0.0, WET + 12.4));
    out.push(hull(&[bx(m - 5.0, m - 4.0, 9.0, 9.6, WET - 0.1, WET + 0.9), bx(m - 3.6, m - 1.6, 14.0, 14.6, WET - 0.1, WET + 0.9)]));

    // 3: the crab in irons, with a ball on its leg; it has counted the tides on the wall
    let m = middle(2);
    let k = ground(v(m - 0.4, 12.4, WET - 0.1), 8.0);
    out.push(sculpted(cfg, &crab(cfg, &k, [[2.2, -2.4, 2.2], [-2.2, -2.4, 2.4]])));
    out.push(shackles(cfg, m + 3.4, back - 0.4, WET + 17.0, 5.0, 0.0));
    out.push(iron_chain(cfg, &[v(m + 2.6, 13.0, WET + 0.35), v(m + 4.3, 15.6, WET + 0.35)], v(0.0, 0.0, 1.0)));
    out.push(ball(cfg, m + 4.4, 17.0, WET + 1.4, 1.7, [1.0; 3], 28));
    let t = cfg.pick(0.4, 0.5);
    for i in 0..5 {
        // to the left of the shackles
        let (q, h) = (m - 5.6 + 1.45 * f64::from(i), WET + 9.0);
        let [a, b] = if i == 4 { [[m - 6.2, h + 0.6], [m - 0.5, h + 4.0]] } else { [[q + 0.2, h], [q, h + 4.4]] };
        out.push(rod(v(a[0], back, a[1]), v(b[0], back, b[1]), t, 10));
    }

    // 4: bed, rug and lantern for a guest who pays; the guest, a second crab, takes tea
    let m = middle(3);
    let z = DRY;
    out.push(bed(m - 6.8, m - 1.4, 10.6, 20.4, z));
    out.push(bx(m - 0.2, m + 5.4, 8.0, 13.8, z - 0.2, z + 0.6));
    out.push(barrel(cfg, m + 3.8, 18.6, z - 0.1, 2.3, 5.4));
    out.push(at(&standing_lantern(cfg), v(m + 3.8, 18.6, z + 5.1)));
    out.push(teacup(cfg, m + 4.6, 9.2, z + 0.5, 1.1, 0.0));
    let k = ground(v(m + 2.5, 11.4, z + 0.5), 16.0);
    out.push(sculpted(cfg, &crab(cfg, &k, [[2.5, -1.9, 1.7], [-2.0, -2.5, 1.2]])));
    out
}

/// The shore: door leaf, a boat hook, a bucket, a barrel, and a gull that waits for visitors.
fn shore(cfg: &Cfg) -> Vec<Manifold> {
    let [dy, dw, dh] = DOOR;
    let u = dy - 0.5 * (HOUSE[2] + HOUSE[3]);
    let x = HOUSE[1];
    let leaf = iron_door(cfg, dw, dh, -1.0).translate(dw + 1.8, 0.0, DRY);
    let mut out = vec![
        on_wall(&leaf, HOUSE, false, 1, u),
        // a kerb carries the leaf
        on_wall(&bx(0.5 * dw + 1.6, 1.5 * dw + 2.0, -1.8, 0.3, YARD - 0.2, DRY), HOUSE, false, 1, u),
        barrel(cfg, x + 4.4, 18.6, YARD - 0.1, 2.9, 7.4),
        at(&bucket(cfg), v(x + 5.2, 12.4, YARD - 0.1)),
        at(&gull(cfg).rotate(0.0, 0.0, 90.0), v(x + 4.4, 17.8, YARD + 8.0)),
    ];
    // boat hook against the wall
    let (a, b) = (v(x + 1.9, 22.6, YARD - 0.1), v(x + 0.5, 22.6, 31.0));
    let r = cfg.pick(0.65, 0.8);
    out.push(rod(a, b, r, 18));
    out.push(chain(&[b, b + v(0.0, 0.0, 2.6), b + v(0.6, -1.2, 3.4), b + v(0.8, -2.0, 2.2)], &[0.8, 0.7, 0.6, 0.5], 14));
    // lantern over the steps, on a bracket whose strut rises at 45 degrees
    let (ly, lz) = (dy - 8.6, 33.0);
    out.push(bx(x - 0.3, x + 4.2, ly - 0.7, ly + 0.7, lz - 0.7, lz + 0.7));
    out.push(hull(&[bx(x - 0.3, x + 0.2, ly - 0.55, ly + 0.55, lz - 4.6, lz - 0.6), bx(x - 0.3, x + 3.6, ly - 0.55, ly + 0.55, lz - 1.0, lz - 0.6)]));
    out.push(lantern(cfg, x + 3.4, ly, lz - 0.3, 1.2));
    out
}

/// The gate of the sluice: planks with iron bands and a ring to lift it by, shut in its slot.
fn gate(cfg: &Cfg) -> Manifold {
    let [w, y0, y1, z0] = SLOT;
    let gap = cfg.pick(0.3, 0.4);
    let (w, y0, y1, z0) = (w - gap, y0 + gap, y1 - gap, z0 + 0.05);
    let top = z0 + 32.6;
    let g = cfg.pick(0.18, 0.3);
    let mut cuts = Vec::new();
    for x in [-0.6, -0.2, 0.2, 0.6].map(|q| q * w) {
        cuts.push(bx(x - g, x + g, y0 - 1.0, y0 + 0.35, z0 - 1.0, top + 1.0));
        cuts.push(bx(x - g, x + g, y1 - 0.35, y1 + 1.0, z0 - 1.0, top + 1.0));
    }
    let mut out = vec![&bx(-w, w, y0, y1, z0, top) - &union(&cuts)];
    out.extend([4.0, 15.0, 27.0].map(|h| bx(-w, w, y0, y1, z0 + h, z0 + h + 1.8)));
    let y = 0.5 * (y0 + y1);
    let ring = torus(1.9, cfg.pick(0.6, 0.7), 12, cfg.seg(32)).rotate(90.0, 0.0, 0.0);
    out.push(ring.translate(0.0, y, top + 1.2));
    union(&out).translate(SLUICE, 0.0, 0.0)
}

/// Guard room on its floor: a high wall at the back with hearth, arms and keys, side walls that step down to the breast in front.
fn guardroom(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x0, x1, y0, y1] = HOUSE;
    let low = TOP + 0.05;
    let z = DECK;
    let t = THIN;
    let (high, breast) = (z + 25.0, z + 6.0);
    let side = [[y0, z - 0.1], [y1, z - 0.1], [y1, high], [y1 - 6.0, high], [y0 + 10.0, breast], [y0, breast]];
    let walls = union(&[
        bx(x0, x1, y0, y1, low, z),
        bx(x0, x1, y1 - t, y1, z - 0.1, high),
        prism(&side, x0, x0 + t),
        prism(&side, x1 - t, x1),
        bx(x0, x1, y0, y0 + t, z - 0.1, breast),
    ]);
    // courses, joints and embrasures of the front
    let half = 0.5 * (x1 - x0);
    let mut cuts = vec![on_wall(&flat_joints(cfg, -half, half, 8, |_| 0.0, rng), HOUSE, false, 2, 0.0).translate(0.0, 0.0, TOP - BED)];
    cuts.push(on_wall(&flat_joints(cfg, -half, half, 3, |_| 0.0, rng), HOUSE, false, 0, 0.0).translate(0.0, 0.0, TOP - BED));
    let deep = 0.5 * (y1 - y0);
    cuts.extend([1, 3].map(|f| on_wall(&flat_joints(cfg, -deep, deep, 8, |_| 0.0, rng), HOUSE, false, f, 0.0).translate(0.0, 0.0, TOP - BED)));
    cuts.push(on_wall(&flat_joints(cfg, t - half, half - t, 6, |_| 0.0, rng), [x0, x1, y0 + t, y1 - t], true, 0, 0.0).translate(0.0, 0.0, z - BED));
    cuts.push(flagstones(cfg, [x0 + t, x1 - t, y0 + t, y1 - t], z, rng, &[]));
    cuts.extend([-24.0, -12.0, 0.0, 12.0].map(|x| bx(x - 2.25, x + 2.25, y0 - 1.0, y0 + t + 1.0, z + 2.6, breast + 1.0)));
    cuts.extend(KEYS.map(|[x, y, a]| keyhole(cfg, T, [x, y], a, TOP)));
    // trapdoor over the corridor, with its ring
    let g = cfg.pick(0.4, 0.6);
    let door = |a: f64, d: f64| bx(18.0 - a, 18.0 + a, -11.0 - a, a - 11.0, z - d, z + 1.0);
    cuts.push(&door(4.2, 0.45) - &door(4.2 - g, 1.0));

    let mut out = vec![diff(&walls, &cuts)];
    out.push(at(&torus(1.3, cfg.pick(0.45, 0.6), 12, cfg.seg(32)), v(18.0, -11.0, z + 0.2)));
    // coping of the high wall
    out.push(prism(&[[y1 - t - 0.6, high], [y1 - t, high - 0.6], [y1, high - 0.6], [y1, high + 1.0], [y1 - t - 0.6, high + 1.0]], x0, x1));
    out.extend(guards(cfg, rng));
    union(&out)
}

/// Furniture of the guard room; the guards are out looking for the sword.
fn guards(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let z = DECK;
    let back = HOUSE[3] - THIN;
    let room = [HOUSE[0] + THIN, HOUSE[1] - THIN, HOUSE[2] + THIN, back];
    let mut out = vec![
        hearth(cfg, -4.0, back, z, 1.0),
        on_wall(&spear_rack(cfg, 15.0, 5).translate(0.0, 0.0, z), room, true, 0, 20.0),
        bed(room[0] + 0.6, room[0] + 7.0, back - 12.6, back - 0.8, z),
        // table with a game that was left in a hurry
        trestle(cfg, [-14.0, 3.0, -6.0, 2.0], z, 9.0),
        stool(cfg, -16.8, -2.0, z, 5.0),
        stool(cfg, 5.8, -2.4, z, 5.0),
        mug(cfg, v(-11.8, -4.0, z + 9.0), 200.0),
        mug(cfg, v(1.0, 0.0, z + 9.0), 30.0),
        fish_plate(cfg, v(-10.6, -0.4, z + 9.0), 20.0),
        fire_basket(cfg, 20.0, 8.0, z - 0.1, rng),
        barrel(cfg, -30.4, -14.6, z - 0.1, 2.8, 7.4),
    ];
    // a stool has fallen over
    out.push(stool(cfg, 0.0, 0.0, 0.0, 5.0).rotate(90.0, 0.0, 24.0).translate(-5.0, -10.0, z + 1.5));
    // cards on the table, one hand face down, the other fanned out
    let card = |x: f64, y: f64, a: f64, h: f64| bx(-0.8, 0.8, -1.2, 1.2, -0.3, cfg.pick(0.35, 0.5)).rotate(0.0, 0.0, a).translate(x, y, z + 9.0 + h);
    out.extend([card(-6.4, -3.2, 12.0, 0.0), card(-5.0, -2.2, -20.0, 0.25), card(-4.4, 0.2, 40.0, 0.0)]);
    out.extend([-30.0, 0.0, 30.0f64].map(|a| card(-1.4 - 1.1 * a.to_radians().sin(), -3.6 + 0.6 * a.to_radians().cos(), a, 0.004 * (a + 30.0))));

    // board with the keys of the cells: the second hook is empty
    let s = cfg.seg(24);
    let r = cfg.pick(0.5, 0.62);
    let (x, top) = (-21.0, z + 17.0);
    out.push(bx(x - 7.4, x + 7.4, back - 1.0, back + 0.3, top - 1.0, top + 1.0));
    for i in 0..4 {
        let u = x - 5.4 + 3.6 * f64::from(i);
        out.push(cyl_y(u, top, r, back - 2.2, back, 14));
        if i != 1 {
            out.push(at(&big_key(cfg), v(u, back - 0.4, top - 1.6)));
        }
    }
    // the gull on the breast of the front wall has it
    let perch = v(-8.6, HOUSE[2] + 1.2, z + 6.6);
    out.push(at(&gull(cfg), perch));
    out.push(at(&big_key(cfg).rotate(0.0, 0.0, 90.0), perch + v(-3.1, 0.0, -0.4)));
    // rope of the bell, and the bell: when it rings, the tide is in
    let (bx0, bz) = (6.6, z + 20.0);
    out.push(bx(bx0 - 0.8, bx0 + 0.8, back - 3.6, back + 0.3, bz, bz + 1.6));
    out.push(hull(&[bx(bx0 - 0.6, bx0 + 0.6, back - 0.1, back + 0.3, bz - 3.4, bz), bx(bx0 - 0.6, bx0 + 0.6, back - 3.0, back, bz - 0.2, bz + 0.1)]));
    out.push(lathe(cfg, &[[0.0, -4.0], [2.1, -4.0], [1.9, -3.2], [1.3, -2.0], [1.1, -0.8], [0.7, 0.2], [0.0, 0.2]], bx0, back - 2.4, bz, 32));
    out.push(cyl(bx0, back - 2.4, bz - 5.0, 0.7, 1.4, s));
    out
}

/// Big iron key that hangs from its ring at the origin, 6.4 mm long, in the plane y = 0.
fn big_key(cfg: &Cfg) -> Manifold {
    let (r, e) = (cfg.pick(0.5, 0.62), cfg.pick(0.0, 0.2));
    union(&[
        torus(1.1, r, 12, cfg.seg(28)).rotate(90.0, 0.0, 0.0),
        rod(v(0.0, 0.0, -1.0), v(0.0, 0.0, -5.6), r, 14),
        bx(0.0, 1.5, -r, r, -5.8 - e, -5.0),
        bx(0.0, 1.3, -r, r, -4.4, -3.6 + e),
        at(&sphere(1.2 * r, 14), v(0.0, 0.0, -5.6)),
    ])
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
