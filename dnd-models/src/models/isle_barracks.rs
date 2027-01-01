//! Garrison Barracks (#1550), 3x2. Pieces: barracks, deck, clip.
//!
//! A piece of the ring wall with quarters behind it: at the rear the sloped sea wall with its slits, joints at both ends of the
//! wall-walk, in front the yard with the door and the stair. The deck lifts off with its four vaults and is the drill floor. The
//! recruits are gulls, and the straw dummy with the sergeant's hat gives the orders.
//!
//! Everything is built with the sea at -Y, as in the kit, and turned round at the end, so that the door faces the viewer.
use crate::geom::{linspace, v};
use crate::kits::capital::{bench, chest, hearth, table, xz_prism};
use crate::kits::coast::gull;
use crate::kits::isle::*;
use crate::kits::isle_yard::*;
use crate::kits::mountain::{barrel, flag_joints};
use crate::kits::river::railing;
use crate::kits::swamp::water_plate;
use crate::kits::underdark::{ball, filled, lathe};
use crate::kits::village::{bx, cyl, cyl_x, cyl_y, diff, hull, prism, rod, torus, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Outer edges of the footprint.
const X: f64 = 1.5 * crate::kits::village::G - EDGE;
const Y: f64 = crate::kits::village::G - EDGE;
/// Room, the outer face of the yard wall, and the front of the deck, which stops short of the stair.
const ROOM: [f64; 4] = [-35.5, 35.5, -17.0, 10.6];
const FRONT: f64 = 13.2;
/// Top of the walls, where the deck lies.
const TOP: f64 = 35.0;
/// Middle of the door and of the passage under the landing, and its clear height.
const DOOR: [f64; 3] = [27.0, 12.0, 30.5];
/// Where the stair ends and the landing begins, and the number of its steps.
const LANDING: f64 = 18.9;
const STEPS: usize = 14;
const SLITS: [f64; 3] = [-31.0, 0.0, 31.0];
const SILL: f64 = 15.0;
/// Places of the keys: (x, y, direction of the wall, thickness).
const KEYS: [[f64; 4]; 4] = [[-36.7, 6.0, 90.0, 2.4], [36.7, 0.0, 90.0, 2.4], [-24.0, 11.9, 0.0, 2.6], [12.0, 11.9, 0.0, 2.6]];
/// Chimney on the deck.
const FLUE: [f64; 2] = [-33.4, -3.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1550);
    let turned = |m: Manifold| m.rotate(0.0, 0.0, 180.0);
    filled(vec![
        ("barracks", turned(barracks(cfg, &mut rng))),
        ("deck", turned(deck(cfg, &mut rng))),
        ("clip", turned(clip(cfg, 27.0, -4.0, Z_WALK + 0.01))),
    ])
}

fn barracks(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x0, x1, y0, y1] = ROOM;
    let sea = &wall(-X, X).translate(0.0, -Y, 0.0) - &flat_joints(cfg, -X, X, 9, inset, rng).translate(0.0, -Y, 0.0);
    let far = Y - inset(SILL + 5.0);
    let frames = union(&SLITS.map(|x| slit_frame(far, SILL).translate(x, 0.0, 0.0)));
    let [dx, dw, dh] = DOOR;
    let shell = union(&[
        &sea ^ &bx(-X, X, -Y, y0 + 0.5, 0.0, TOP),
        bx(-X, X, -Y + 6.0, FRONT, 0.0, TOP),
        &frames ^ &wall(-X, X).translate(0.0, -Y - 0.5, 0.0),
        &water_plate(cfg, 3.0, 2.0, rng, &[], None, &[]) ^ &bx(-X, X, -Y, 0.0, 0.0, 9.0),
        bx(-X, X, 0.0, Y, 0.0, YARD),
        stair(cfg, rng),
        door_frame(dw + 2.0, dh + 1.0).rotate(0.0, 0.0, 180.0).translate(dx, Y - 0.7, YARD),
    ]);

    let on = |u: f64, z: f64| (v(u, inset(z) - Y, z), sloped(v(0.0, -1.0, 0.0)));
    let mut cuts = vec![
        bx(x0, x1, y0, y1, YARD, TOP + 1.0),
        ashlar_box(cfg, ROOM, true, 8, rng),
        // the passage under the landing is wider than the door
        xz_prism(&opening(dw, dh), y1 - 1.0, FRONT + 1.0).translate(dx, 0.0, YARD),
        xz_prism(&opening(dw + 2.0, dh + 1.0), FRONT, Y + 2.0).translate(dx, 0.0, YARD),
        pits(cfg, &on, [2.0 - X, X - 2.0], [11.0, 33.0], cfg.choose(40, 18), rng),
        &union(&flag_joints(cfg, x0, x1, y0, y1, YARD, rng, 6.4, &[])) ^ &bx(x0 + 0.4, x1 - 0.4, y0 + 0.4, y1 - 0.4, 0.0, 9.0),
    ];
    cuts.extend(SLITS.map(|x| slit(cfg, -y0, far, SILL).translate(x, 0.0, 0.0)));
    // ashlar of the two ends
    for s in [-1.0, 1.0] {
        let end = flat_joints(cfg, 1.0 - FRONT, 19.0, 8, |_| 0.0, rng).translate(0.0, -X, 0.0);
        // the two ends mirror each other
        cuts.push(if s > 0.0 { end.scale(-1.0, 1.0, 1.0).rotate(0.0, 0.0, 90.0) } else { end.rotate(0.0, 0.0, 270.0) });
    }

    let mut out = vec![diff(&shell, &cuts)];
    out.extend(KEYS.map(|[x, y, a, t]| key(t, [x, y], a, TOP)));
    out.extend(sea_foot(cfg, -Y, [-X, X], 14.0, 1550, rng));
    for x in [-16.0, 20.0] {
        let (p, n) = on(x, 19.0);
        out.push(mooring_ring(cfg, p, n));
    }
    out.extend(quarters(cfg));
    &union(&out) ^ &bx(-X, X, -Y, Y, 0.0, 70.0)
}

/// Stair along the yard wall up to the landing, on arches: casks under the lower one, the door behind the upper one.
fn stair(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let run = (LANDING + X) / STEPS as f64;
    let rise = (Z_WALK - YARD) / (STEPS + 1) as f64;
    let y0 = FRONT + 0.2;
    let mut p = vec![[X, 0.0], [X, Z_WALK], [LANDING, Z_WALK]];
    for i in (0..STEPS).rev() {
        let z = YARD + rise * (i + 1) as f64;
        p.extend([[-X + run * (i + 1) as f64, z], [-X + run * i as f64, z]]);
    }
    p.push([-X, 0.0]);
    let body = xz_prism(&p, y0, Y - 0.7);
    // up to the seat of the deck the stair and the wall are one
    let bond = &xz_prism(&p, FRONT - 0.5, y0 + 0.5) ^ &bx(-X, X, 0.0, Y, 0.0, TOP);
    // blind arches with casks and firewood; courses of ashlar on the front, clear of their edges
    let niches = [(0.5, 9.0, 18.0), (11.5, 9.0, 24.0), (-10.0, 8.0, 10.5)].map(|(x, w, h)| xz_prism(&opening(w, h), Y - 7.0, Y + 1.0).translate(x, 0.0, YARD));
    let joints = flat_joints(cfg, -X, X, 11, |_| 0.0, rng).rotate(0.0, 0.0, 180.0).translate(0.0, Y - 0.7, 0.0);
    let end = flat_joints(cfg, y0 + 0.5, Y - 1.2, 11, |_| 0.0, rng).rotate(0.0, 0.0, 90.0).translate(X, 0.0, 0.0);
    let mut cuts = niches.to_vec();
    cuts.extend([joints, end]);
    // worn hollow in the middle of every tread
    cuts.extend((0..STEPS).map(|i| {
        let (x, z) = (-X + run * (i as f64 + 0.35), YARD + rise * (i + 1) as f64);
        cyl_x(19.0, z + 11.6, 12.0, x - 0.4 * run - 0.1, x + 0.4 * run, cfg.seg(96))
    }));
    let mut out = vec![diff(&union(&[body, bond]), &cuts)];
    let s = cfg.seg(28);
    for (x, z) in [(-1.9, 2.3), (2.6, 2.3), (0.35, 6.1)] {
        let hoop = |y: f64| cyl_y(x, YARD + z, 2.35, y, y + 0.9, s);
        out.push(union(&[cyl_y(x, YARD + z, 2.15, Y - 7.3, Y - 1.4, s), hoop(Y - 2.8), hoop(Y - 5.6)]));
    }
    for (i, (x, z)) in [(-2.8, 1.1), (-0.6, 1.1), (1.6, 1.1), (3.4, 1.1), (-1.7, 2.9), (0.5, 2.9), (2.6, 2.9), (-0.6, 4.7), (1.5, 4.7)].into_iter().enumerate() {
        out.push(cyl_y(11.5 + x, YARD + z, 1.2, Y - 7.3, Y - 1.6 - 0.5 * (i % 3) as f64, s));
    }
    // a trident hangs in the third arch
    out.push(shield(cfg, 6.0, 7.4).rotate(0.0, 0.0, 180.0).translate(-10.0, Y - 7.0, YARD + 8.4));
    // iron rail along the open side of the stair
    let r = cfg.pick(0.5, 0.65);
    let post = |x: f64, z: f64| cyl(x, Y - 1.8, z - 0.3, cfg.pick(0.6, 0.7), 7.6, 16);
    let line = [(-X + 2.0, YARD + rise), (-X + 5.0 * run + 2.0, YARD + 6.0 * rise), (-X + 10.0 * run + 2.0, YARD + 11.0 * rise), (LANDING + 1.0, Z_WALK), (X - 1.4, Z_WALK)];
    out.extend(line.map(|(x, z)| post(x, z)));
    out.extend(line.windows(2).map(|w| rod(v(w[0].0, Y - 1.8, w[0].1 + 7.0), v(w[1].0, Y - 1.8, w[1].1 + 7.0), r, 16)));
    union(&out)
}

/// Six berths, hearth, long table, chests, spears and shields.
fn quarters(cfg: &Cfg) -> Vec<Manifold> {
    let [x0, x1, y0, y1] = ROOM;
    let z = YARD;
    let s = cfg.seg(24);
    // on the sea wall (face toward +Y) and on the yard wall (face toward -Y)
    let sea = |m: Manifold, x: f64, h: f64| m.rotate(0.0, 0.0, 180.0).translate(x, y0, z + h);
    let yard = |m: Manifold, x: f64, h: f64| m.translate(x, y1, z + h);
    let mut out = vec![
        sea(bunk(cfg), -15.6, 0.0),
        sea(bunk(cfg), 15.6, 0.0),
        yard(bunk(cfg), -22.6, 0.0),
        yard(spear_rack(cfg, 10.0, 4), 1.0, 0.0),
        yard(iron_door(cfg, DOOR[1], DOOR[2], 1.0), DOOR[0] - DOOR[1] - 0.4, 0.0),
        // hearth on the left wall with a pot over the fire, its breast runs up to the chimney
        hearth(cfg, 0.0, 0.0, 0.0, 1.0).rotate(0.0, 0.0, 90.0).translate(x0, FLUE[1], z),
        prism(&[[-4.0, 9.8], [4.0, 9.8], [2.4, TOP - YARD], [-2.4, TOP - YARD]], -0.3, 2.2).translate(x0, FLUE[1], z),
        ball(cfg, x0 + 3.9, FLUE[1], z + 2.4, 1.7, [1.0, 1.0, 0.9], 24),
        cyl(x0 + 3.9, FLUE[1], z - 0.2, 1.0, 1.6, s),
        torus(1.35, cfg.pick(0.4, 0.5), 12, s).translate(x0 + 3.9, FLUE[1], z + 3.7),
        // long table with two benches, laid for the watch
        table(cfg, 6.0, -1.6, z, 25.0, 6.4, 8.4),
        bx(5.0, 7.0, -3.4, 0.2, z - 0.2, z + 7.6),
        bench(cfg, -5.6, 17.6, -6.6, z, 4.8, 2.2),
        bench(cfg, -5.6, 17.6, 3.2, z, 4.8, 2.2),
        chest(cfg, 28.6, 35.3, -10.6, -6.6, z, 3.8),
        chest(cfg, 28.6, 35.3, -4.6, -0.6, z, 3.8),
        chest(cfg, -10.4, -5.2, 6.4, 10.4, z, 3.6),
        barrel(cfg, 33.0, 7.4, z - 0.1, 2.2, 6.2),
    ];
    // plates, a jug and mugs; one of the mugs has fallen over
    let top = z + 8.4;
    // solid on FDM, where the rim would be too thin
    let well = cfg.pick(0.25, 0.5);
    for (x, y) in [(-3.6, -3.2), (-1.0, 0.0), (5.4, -3.2), (9.4, 0.1), (13.6, -3.1)] {
        out.push(lathe(cfg, &[[0.0, -0.2], [1.0, -0.2], [1.7, 0.5], [1.1, 0.5], [0.9, well], [0.0, well]], x, y, top, 28));
        out.push(cyl(x + 2.1, y + 0.5, top - 0.1, 0.65, 1.5, s));
    }
    out.push(lathe(cfg, &[[0.0, -0.1], [0.9, -0.1], [1.4, 1.0], [0.7, 2.6], [0.9, 3.4], [0.0, 3.4]], 2.4, -1.4, top, 28));
    out.push(cyl_x(-1.6, top + 0.55, 0.65, 16.2, 17.8, s));
    // shields on the right wall, a cloak on its peg beside the hearth
    for (y, h) in [(-11.5, 28.0), (-1.5, 28.0), (-6.5, 18.0)] {
        out.push(shield(cfg, 8.0, 10.0).rotate(0.0, 0.0, 270.0).translate(x1, y, z + h));
    }
    let cloak = hull(&[cyl_y(0.0, 0.0, 0.8, -1.4, 0.3, s), bx(-1.6, 1.6, -1.5, 0.3, -4.0, -3.6), bx(-2.5, 2.5, -1.9, 0.3, -13.0, -12.4)]);
    let folds = union(&[-1.0, 0.1, 1.2].map(|x| cyl(x, -2.3, -14.0, 0.55, 9.5, s)));
    out.push(union(&[&cloak - &folds, peg(cfg, 0.0, 0.4, 0.7, 2.2)]).rotate(0.0, 0.0, 90.0).translate(x0, -12.6, z + 27.0));
    out
}

/// Wall-walk and drill floor over four vaults, with the corbels and the parapet to the sea.
fn deck(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x0, x1, y0, y1] = ROOM;
    let over = TOP + 0.05;
    // the sea face goes on over the seat, with the joints of the same courses
    let face = diff(&wall(-X, X), &[flat_joints(cfg, -X, X, 9, inset, rng)]).translate(0.0, -Y, 0.0);
    let body = union(&[&face ^ &bx(-X, X, -Y, y0 + 0.5, over, Z_WALK), bx(-X, X, -Y + 6.0, FRONT, over, Z_WALK)]);

    let mut cuts = Vec::new();
    // vaults across the building: 45 degrees over upright springers, with a level crown
    let rib = 3.0;
    let half = 0.5 * ((x1 - x0) - 3.0 * rib) / 4.0;
    let spring = TOP + 1.0;
    let vault = [[-half, TOP - 1.0], [half, TOP - 1.0], [half, spring], [1.0, spring + half - 1.0], [-1.0, spring + half - 1.0], [-half, spring]];
    for i in 0..4 {
        let x = x0 + half + i as f64 * (2.0 * half + rib);
        cuts.push(xz_prism(&vault, y0, y1).translate(x, 0.0, 0.0));
    }
    cuts.extend((0..15).map(|i| corbel_recess().translate(5.0 * f64::from(i - 7), 0.5 * inset(CORBEL) - Y, corbel_middle())));
    let mid = 0.5 * DEEP - Y;
    cuts.push(joint(cfg, X, mid, 0.0));
    cuts.push(joint(cfg, -X, mid, 180.0));
    cuts.extend(KEYS.map(|[x, y, a, t]| keyhole(cfg, t, [x, y], a, TOP)));
    // joints of the flags, clear of the parapet, the joints of the wall and the chimney
    let area = diff(
        &bx(0.6 - X, X - 0.6, PARAPET[0] + 0.5 - Y, FRONT - 0.6, Z_WALK - 1.0, Z_WALK + 1.0),
        &[
            bx(-X, 7.5 - X, mid - 3.4, mid + 3.4, 40.0, 60.0),
            bx(X - 7.5, X, mid - 3.4, mid + 3.4, 40.0, 60.0),
            bx(-X, FLUE[0] + 4.6, FLUE[1] - 4.6, FLUE[1] + 4.6, 40.0, 60.0),
        ],
    );
    cuts.push(&union(&flag_joints(cfg, -X, X, -Y, FRONT, Z_WALK, rng, 6.4, &[])) ^ &area);
    // courses on the ends and on the front over the seat
    let g = cfg.pick(0.35, 0.6);
    for z in [9, 10].map(|i| BED + f64::from(i) * COURSE) {
        let band = |r: f64| bx(-r, r, -Y + 8.0, FRONT - (X - r), z - g / 2.0, z + g / 2.0);
        cuts.push(&band(X + 1.0) - &band(X - 0.35));
    }

    let mut out = vec![diff(&body, &cuts), parapet(JOINT_GAP - X, X - JOINT_GAP, 7).translate(0.0, -Y, 0.0)];
    out.push(railing(cfg, [1.6 - X, FRONT - 1.4], [LANDING - 1.0, FRONT - 1.4], Z_WALK, 7.5));
    out.extend(drill(cfg));
    // chimney with a cap
    let [cx, cy] = FLUE;
    let a = 3.4;
    let z = Z_WALK;
    let stack = &bx(cx - a, cx + a, cy - a, cy + a, z - 0.3, z + 9.0) - &bx(cx - 1.7, cx + 1.7, cy - 1.7, cy + 1.7, z + 3.0, z + 10.0);
    out.push(&stack - &ashlar_box(cfg, [cx - a, cx + a, cy - a, cy + a], false, 3, rng).translate(0.0, 0.0, z - BED));
    out.push(&bx(cx - a - 0.6, cx + a + 0.6, cy - a - 0.6, cy + a + 0.6, z + 7.4, z + 9.0) - &bx(cx - 1.7, cx + 1.7, cy - 1.7, cy + 1.7, z + 3.0, z + 10.0));
    &union(&out) ^ &bx(-X, X, -Y, FRONT, 0.0, 90.0)
}

/// The dummy and its rank of gulls: one looks the wrong way. They stand along the railing, so that the walk stays free.
fn drill(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(28);
    let (x, y, z) = (13.0, 7.0, Z_WALK);
    let mut out = vec![
        cyl(x, y, z - 0.3, 3.0, 1.1, s),
        cyl(x, y, z, 0.9, 17.0, s),
        // straw body, bound twice, with a target; arms of a pole with bound ends
        hull(&[cyl(x, y, z + 5.0, 1.6, 0.2, s), cyl(x, y, z + 7.0, 2.7, 5.0, s), cyl(x, y, z + 14.0, 1.6, 0.2, s)]),
        torus(2.7, 0.5, 12, s).translate(x, y, z + 7.6),
        torus(2.7, 0.5, 12, s).translate(x, y, z + 11.4),
        cyl_x(y, z + 12.6, 0.95, x - 9.6, x + 6.2, s),
        torus(0.95, 0.4, 12, s).rotate(0.0, 90.0, 0.0).translate(x - 5.0, y, z + 12.6),
        torus(0.95, 0.4, 12, s).rotate(0.0, 90.0, 0.0).translate(x + 5.0, y, z + 12.6),
        ball(cfg, x, y, z + 16.2, 2.0, [1.0, 1.0, 1.0], 28),
    ];
    let hat = kettle_hat(&ground(v(x, y, z + 17.0), 90.0));
    out.push(crate::kits::river::sculpted(cfg, &hat));
    // the sergeant sits on the arm and looks along the rank
    let gull = gull(cfg);
    out.push(gull.translate(x - 7.9, y, z + 13.5));
    let rank: Vec<f64> = linspace(-20.0, 0.0, 5).collect();
    for (i, gx) in rank.into_iter().enumerate() {
        let ang = if i == 1 { 270.0 } else { 90.0 };
        // feet on the floor, the beak toward the sea
        out.push(gull.rotate(0.0, 0.0, ang).translate(gx, if i == 1 { 7.4 } else { 5.4 }, z + 0.55));
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
