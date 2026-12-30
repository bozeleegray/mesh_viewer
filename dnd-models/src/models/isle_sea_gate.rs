//! Sea Gate (#1541), 3x2. Boats enter the fortress through an arch 36.4 mm high over a channel 18 mm wide, between two half-round
//! towers. The portcullis lifts out of its slot through the wall-walk. Inside the gate a landing step is let into the left wall. The
//! tops of the towers lift off and are the vaults of the rooms below: the windlass is in the left one, the stores in the right one.
//! Wall, walk and joints are those of the Round Bastion. A turtle with a gull on its back waits to be let in. Pieces: gate, top_left,
//! top_right, portcullis, clip.
use crate::geom::{linspace, rot, v, V3};
use crate::kits::capital::xz_prism;
use crate::kits::cavern::paving;
use crate::kits::coast::gull;
use crate::kits::isle::*;
use crate::kits::mountain::{barrel, flag_joints};
use crate::kits::place::Local;
use crate::kits::swamp::{crate_box, water_plate, WATER};
use crate::kits::underdark::{filled, lathe, polar, turn, up};
use crate::kits::village::{at, bx, cyl, cyl_y, diff, rod, solid, union, G};
use crate::kits::village_arch::joint as radial;
use crate::rng::Rng;
use crate::sdf::{add, sub, Field, Ring};
use crate::{Built, Cfg, Manifold, Result};

/// Half length of the wall and half depth of the plate. The wall stands in the rear row of squares, its outer edge at y = `EDGE`.
const LONG: f64 = 1.5 * G - EDGE;
const BACK: f64 = G - EDGE;
/// Channel: half width, and height of the spring line and crown of its arch.
const CH: f64 = 9.0;
const SPRING: f64 = WATER + 27.4;
/// Towers: places of their axes to either side (on y = 0), radius of the outer edge, rooms, and the funnel for their tops.
const TX: f64 = 23.5;
const R: f64 = 14.4;
const ROOM: f64 = 6.0;
const VAULT: f64 = 37.9;
const LEDGE: f64 = 7.6;
const WELL: f64 = R - 5.2;
/// Passage from the yard to a room: width and height.
const DOOR: [f64; 2] = [9.0, 30.5];
/// Arrow slits of a tower: angles and sill.
const SLITS: [f64; 2] = [-45.0, 45.0];
const SILL: f64 = 15.0;
/// Slot of the portcullis: its middle in y, its depth in the jambs, its foot; thickness of the grille and its play.
const SLOT_Y: f64 = 11.6;
const SLOT_X: f64 = 1.6;
const SLOT_Z: f64 = 2.7;
const GRILLE: f64 = 2.2;
const PLAY: f64 = 0.35;
/// Landing step: back wall, its front end, and its top.
const LAND_X: f64 = -14.0;
const LAND_Y: f64 = 14.8;
const LAND_Z: f64 = 5.6;

/// Point and normal of a tower's face, at the angle a (0 = front) and the height z, about the axis x.
fn on_tower(x: f64, a: f64, z: f64) -> (V3, V3) {
    (up(polar(x, 0.0, R - inset(z), a), z), sloped(up(polar(0.0, 0.0, 1.0, a), 0.0)))
}

/// Round-headed opening about x, w wide and h high from z0, between y0 and y1.
fn arch(cfg: &Cfg, x: f64, w: f64, h: f64, z0: f64, y0: f64, y1: f64) -> Manifold {
    let r = 0.5 * w;
    &bx(x - r, x + r, y0, y1, z0, z0 + h - r) + &cyl_y(x, z0 + h - r, r, y0, y1, cfg.seg(80))
}

/// What is cut out for the boats: the channel with its arch, the recess over the landing step, the slot of the portcullis.
fn waterway(cfg: &Cfg) -> Vec<Manifold> {
    let g = cfg.pick(0.35, 0.6);
    let (s, t) = (CH + SLOT_X, 0.5 * GRILLE + PLAY);
    let mut cuts = vec![
        arch(cfg, 0.0, 2.0 * CH, SPRING + CH - WATER, WATER, -BACK - 1.0, BACK + 1.0),
        // the recess closes at 45 degrees
        xz_prism(&[[LAND_X, WATER], [-CH + 0.1, WATER], [-CH + 0.1, 30.1 - CH - LAND_X], [LAND_X, 30.0]], LAND_Y, BACK + 1.0),
        bx(-s, s, SLOT_Y - t, SLOT_Y + t, SLOT_Z, Z_WALK + 1.0),
    ];
    // courses of the jambs
    for i in 1..7 {
        let z = BED + COURSE * f64::from(i);
        cuts.push(bx(-CH - 0.35, CH + 0.35, 5.0, 23.0, z - 0.5 * g, z + 0.5 * g));
        cuts.push(bx(LAND_X - 0.35, -CH, LAND_Y - 0.35, 23.0, z - 0.5 * g, z + 0.5 * g));
    }
    cuts
}

/// Ring of dressed stones round the arch, on the sea side and on the side of the yard.
fn arch_rings(cfg: &Cfg) -> Manifold {
    let (r, w) = (CH + 3.2, cfg.pick(0.35, 0.55));
    let ring = |y0: f64, y1: f64| &cyl_y(0.0, SPRING, r, y0, y1, cfg.seg(96)) ^ &bx(-20.0, 20.0, -5.0, 30.0, SPRING - 2.4, 60.0);
    let yard = EDGE + INNER;
    let mut cuts = Vec::new();
    for a in [8.0, 28.0, 48.0, 68.0, 112.0, 132.0, 152.0, 172.0] {
        cuts.push(radial(0.0, SPRING, a, CH - 0.5, r + 0.5, yard + 0.35, yard + 2.0, w));
        if (a - 90.0f64).abs() > 30.0 {
            cuts.push(radial(0.0, SPRING, a, CH - 0.5, r + 0.5, 3.0, 4.45, w));
        }
    }
    diff(&union(&[ring(4.1, 8.0), ring(yard - 1.0, yard + 0.8)]), &cuts)
}

/// Frame round the door of a room, with a keystone.
fn door_frame(cfg: &Cfg, x: f64) -> Manifold {
    let y = EDGE + INNER;
    let top = YARD + DOOR[1];
    let key = [[-0.9, top - 1.0], [0.9, top - 1.0], [1.5, top + 2.1], [-1.5, top + 2.1]].map(|[a, b]| [a + x, b]);
    union(&[arch(cfg, x, DOOR[0] + 3.0, DOOR[1] + 1.5, YARD, y - 1.0, y + 0.7), xz_prism(&key, y - 1.0, y + 1.2)])
}

/// Joints of the flags on the walk between the towers' tops, clear of the slot and of the joints at the ends.
fn walk_flags(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut keep = vec![bx(-CH - SLOT_X - 1.2, CH + SLOT_X + 1.2, SLOT_Y - 2.8, SLOT_Y + 2.8, 40.0, 60.0)];
    for s in [-1.0, 1.0] {
        keep.push(cyl(s * TX, 0.0, 40.0, WELL + 0.8, 20.0, cfg.seg(96)));
        keep.push(bx(s * LONG - 7.0, s * LONG + 7.0, 9.4, 16.0, 40.0, 60.0));
    }
    let all = union(&flag_joints(cfg, -LONG, LONG, 0.0, BACK, Z_WALK, rng, 5.5, &keep));
    &all ^ &bx(-LONG + 0.6, LONG - 0.6, EDGE + PARAPET[0] + 0.4, BACK - 0.6, Z_WALK - 1.0, Z_WALK + 1.0)
}

fn gate(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let face = R - inset(SILL + 5.0);
    let mut shell = vec![
        wall(-LONG, LONG).translate(0.0, EDGE, 0.0),
        water_plate(cfg, 3.0, 2.0, rng, &[], None, &[]),
        bx(-LONG, LONG, 21.0, BACK, 0.0, YARD),
        arch_rings(cfg),
    ];
    // the yard front keeps its rings and frames whole
    let dressed = union(&[
        &cyl_y(0.0, SPRING, CH + 3.2, 20.0, 26.0, cfg.seg(96)) ^ &bx(-20.0, 20.0, 0.0, 30.0, SPRING - 2.4, 60.0),
        arch(cfg, -TX, DOOR[0] + 3.0, DOOR[1] + 3.0, YARD, 20.0, 26.0),
        arch(cfg, TX, DOOR[0] + 3.0, DOOR[1] + 3.0, YARD, 20.0, 26.0),
    ]);
    let mut cuts = waterway(cfg);
    cuts.extend([
        &flat_joints(cfg, -LONG, LONG, 10, |_| 0.0, rng).rotate(0.0, 0.0, 180.0).translate(0.0, EDGE + INNER, 0.0) - &dressed,
        walk_flags(cfg, rng),
        joint(cfg, LONG, EDGE + 0.5 * DEEP, 0.0),
        joint(cfg, -LONG, EDGE + 0.5 * DEEP, 180.0),
    ]);
    // corbels over the arch, beside the beast's head
    cuts.extend([-6.4, 6.4].map(|x| corbel_recess().translate(x, EDGE + 0.5 * inset(CORBEL), corbel_middle())));
    for x in [-TX, TX] {
        let tower = &drum(cfg, R, 0.0, 0.0, CORBEL) - &round_joints(cfg, R, 10, rng);
        let frames = union(&SLITS.map(|a| turn(&slit_frame(face, SILL), 0.0, 0.0, a)));
        shell.push(tower.translate(x, 0.0, 0.0));
        shell.push((&frames ^ &drum(cfg, R, 0.5, 5.0, CORBEL)).translate(x, 0.0, 0.0));
        shell.push(door_frame(cfg, x));
        let well = [[0.0, VAULT], [ROOM, VAULT], [LEDGE, CORBEL], [WELL, CORBEL], [WELL, Z_WALK + 1.0], [0.0, Z_WALK + 1.0]];
        cuts.extend([
            lathe(cfg, &well, x, 0.0, 0.0, 96),
            cyl(x, 0.0, YARD, ROOM, VAULT - YARD + 0.1, cfg.seg(80)),
            paving(cfg, x, 0.0, ROOM - 0.4, YARD, rng),
            arch(cfg, x, DOOR[0], DOOR[1], YARD, 3.0, BACK + 1.0),
            pits(cfg, &|a, z| on_tower(x, a, z), [-80.0, 80.0], [11.0, 38.0], cfg.choose(28, 12), rng),
        ]);
        cuts.extend(SLITS.map(|a| turn(&slit(cfg, ROOM, face, SILL), x, 0.0, a)));
        let g = cfg.pick(0.35, 0.6);
        cuts.extend((1..8).map(|i| cyl(x, 0.0, BED + COURSE * f64::from(i) - 0.5 * g, ROOM + 0.35, g, cfg.seg(80))));
    }
    let mut out = vec![diff(&union(&shell), &cuts), parapet(-8.8, 8.8, 1).translate(0.0, EDGE, 0.0)];
    out.extend(sea(cfg, rng));
    out.extend(landing(cfg));
    // a sea beast looks down from the keystone
    out.push(beast_spout(cfg).scale(1.3, 1.3, 1.3).translate(0.0, EDGE + 0.6, 44.8));
    // the windlass of the portcullis, and the stores
    out.push(windlass(cfg).scale(0.9, 0.9, 0.9).translate(-TX, -1.2, YARD - 0.1));
    let z = YARD - 0.1;
    out.push(crate_box(cfg, TX - 2.4, -2.2, z, 4.2, 12.0));
    out.push(barrel(cfg, TX + 2.6, -1.8, z, 2.0, 5.6));
    for (a, b, l) in [(-0.7, 0.4, 6.0), (0.7, 0.4, 7.4), (0.0, -0.8, 5.2)] {
        let p = v(TX + 2.6 + a, b - 1.8, YARD + 4.8);
        out.push(rod(p, p + v(0.1 * a, 0.1 * b, 1.0).unit() * l, 0.6, cfg.seg(16)));
    }
    &union(&out) ^ &bx(-LONG, LONG, -BACK, BACK, 0.0, 70.0)
}

/// The landing step: a quay in the recess that stands 1.6 mm out into the channel, a step before it, a ring and a rope to tie a boat to.
fn landing(cfg: &Cfg) -> Vec<Manifold> {
    let g = cfg.pick(0.35, 0.55);
    let edge = -CH + 1.6;
    let joints: Vec<Manifold> = [17.4, 20.4, 23.2].map(|y| bx(LAND_X, edge + 1.0, y - 0.5 * g, y + 0.5 * g, LAND_Z - 0.35, LAND_Z + 1.0)).to_vec();
    vec![
        diff(&bx(LAND_X - 0.2, edge, LAND_Y - 0.2, BACK, 0.5, LAND_Z), &joints),
        bx(-CH - 0.2, edge + 1.6, LAND_Y + 1.8, BACK, 0.5, 4.0),
        // down to the yard behind the wall
        bx(LAND_X - 2.4, LAND_X, EDGE + INNER - 0.2, BACK, 0.5, 4.3),
        mooring_ring(cfg, v(LAND_X, 18.6, 16.0), v(1.0, 0.0, 0.0)),
        iron_chain(cfg, &[v(LAND_X + 0.6, 18.6, 12.4), v(LAND_X + 1.0, 18.8, LAND_Z + 0.6), v(-10.4, 19.8, LAND_Z + 0.4)], v(1.0, 0.0, 0.0)),
    ]
}

/// Surf and growth at the feet of the towers, the rocks before them, and the turtle in the fairway.
fn sea(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let rock = |stones: &[[f64; 6]], seed: u64| {
        sea_rock(cfg, &stones.iter().map(|s| (v(s[0], s[1], s[2]), v(s[3], s[4], s[5]))).collect::<Vec<_>>(), seed)
    };
    let mut out = vec![
        rock(&[[-32.6, -17.6, 2.2, 4.8, 4.4, 8.4], [-27.2, -21.0, 2.0, 3.4, 2.8, 4.0], [-35.6, -11.4, 2.0, 2.2, 3.2, 4.0]], 1541),
        rock(&[[31.6, -19.0, 2.2, 5.0, 3.8, 5.8], [25.6, -21.8, 2.0, 2.6, 2.2, 2.8], [35.4, -13.6, 2.0, 2.4, 3.0, 5.0]], 1542),
        rock(&[[14.4, -16.6, 2.0, 2.4, 2.2, 2.6]], 1543),
        turtle(cfg, v(-0.6, -17.4, WATER)),
        gull(cfg).scale(0.85, 0.85, 0.85).rotate(0.0, 0.0, -70.0).translate(-0.6, -17.0, WATER + 3.7),
    ];
    for (i, x) in [-TX, TX].into_iter().enumerate() {
        let on = |a: f64, z: f64| on_tower(x, a, z);
        let line: Vec<[f64; 2]> = linspace(-86.0, 86.0, 18).map(|a| polar(x, 0.0, R - 2.2, a)).collect();
        out.push(foam(cfg, &line, 0.9, 1544 + i as u64));
        out.push(splash(cfg, &on, if x < 0.0 { -28.0 } else { 20.0 }, 24.0, 12.0));
        out.push(weed(cfg, &on, [-86.0, 86.0], 7.4, rng));
        out.push(barnacles(cfg, &on, [-82.0, 82.0], 7.0, cfg.choose(26, 13), rng));
        let (p, n) = on_tower(x, 0.0, 19.0);
        out.push(mooring_ring(cfg, p, n));
        let (p, _) = on_tower(x, 0.0, 36.0);
        out.push(beast_spout(cfg).translate(p[0], p[1], p[2]));
    }
    out
}

/// Sea turtle that swims toward the gate, its shell out of the water; c: on the water, under its middle.
fn turtle(cfg: &Cfg, c: V3) -> Manifold {
    let k = Local::new(c, rot(0.0, 0.0, 180.0), 1.0);
    let thin = cfg.pick(0.5, 0.6);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 0.8], [3.3, 4.2, 2.9]), 0.0),
        add(k.ell([0.0, 0.0, 0.5], [3.8, 4.7, 0.9]), 0.15),
        add(k.cone([0.0, -4.0, 0.9], [0.0, -5.6, 1.9], 1.0, 0.9), 0.3),
        add(k.ell([0.0, -6.3, 2.2], [1.05, 1.45, 1.0]), 0.2),
        add(k.cone([0.0, 4.2, 0.4], [0.0, 5.6, 0.2], 0.6, thin), 0.2),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.vine(&[[2.6 * s, -2.6, 0.5], [4.8 * s, -3.6, 0.5], [6.2 * s, -1.8, 0.3]], &[1.1, 0.95, thin]), 0.3));
        o.push(add(k.vine(&[[2.2 * s, 3.2, 0.4], [3.6 * s, 4.6, 0.3], [4.0 * s, 5.6, 0.2]], &[0.9, 0.75, thin]), 0.3));
        o.push(add(k.sphere([0.75 * s, -6.8, 2.55], cfg.pick(0.32, 0.4)), 0.03));
    }
    if !cfg.fdm {
        // plates of the shell: a ring round the middle row, and the joints from it to the rim
        o.push(sub(Ring(k.p(0.0, 0.0, 2.9), k.dir(0.0, 0.0, 1.0), 2.2, 0.2), 0.04));
        for a in [20.0, 65.0, 115.0, 160.0, 200.0, 245.0, 295.0, 340.0f64] {
            let (s, c) = a.to_radians().sin_cos();
            o.push(sub(k.cone([2.2 * c, 2.2 * s, 2.95], [3.25 * c, 4.1 * s, 1.2], 0.2, 0.2), 0.04));
        }
    }
    &solid(Field::from_ops(&o, cfg.vox(0.12), 0.6)) ^ &bx(-20.0, 20.0, -BACK, 0.0, WATER - 0.4, 30.0)
}

/// Top of a tower about the origin: a stopper whose underside is the vault of the room, with corbels and parapet to the sea.
fn top(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let r = WELL - 0.3;
    let low = VAULT + 0.1;
    let core = [[0.0, low], [ROOM - 0.7, low], [ROOM - 0.7 + CORBEL - low, CORBEL], [r, CORBEL], [r, Z_WALK], [0.0, Z_WALK]];
    let rise = R - r;
    let ring = [[r - 1.0, CORBEL], [r, CORBEL], [R, CORBEL + rise], [R, Z_WALK], [r - 1.0, Z_WALK]];
    let sea_side = bx(-R - 1.0, R + 1.0, -R - 1.0, -0.1, 30.0, 70.0);
    let body = union(&[
        lathe(cfg, &core, 0.0, 0.0, 0.0, 96),
        &lathe(cfg, &ring, 0.0, 0.0, 0.0, 128) ^ &sea_side,
        round_parapet(cfg, R, -84.0, 84.0, 3),
    ]);
    // the vault: a 45-degree cone with a level crown
    let (mouth, crown) = (ROOM - 1.8, low + 3.2);
    let cone = [[0.0, low - 1.0], [mouth + 1.0, low - 1.0], [mouth - 3.2, crown], [0.0, crown]];
    let mut cuts = vec![lathe(cfg, &cone, 0.0, 0.0, 0.0, 80)];
    let z = corbel_middle();
    cuts.extend((0..7).map(|k| corbel_recess().translate(0.0, -(r + z - CORBEL), z).rotate(0.0, 0.0, -78.0 + 26.0 * f64::from(k))));
    // a lifting ring let into the flags, and the flags
    let g = cfg.pick(0.4, 0.6);
    cuts.push(crate::kits::village::torus(1.6, 0.5 * g, 10, cfg.seg(32)).translate(0.0, 0.0, Z_WALK));
    let area = union(&[
        cyl(0.0, 0.0, 40.0, r - 0.7, 20.0, cfg.seg(96)),
        &cyl(0.0, 0.0, 40.0, R - PARAPET[0] - 0.4, 20.0, cfg.seg(96)) ^ &bx(-R, R, -R, -0.8, 30.0, 70.0),
    ]);
    let keep = [cyl(0.0, 0.0, 40.0, 2.6, 20.0, cfg.seg(48))];
    cuts.push(&union(&flag_joints(cfg, -R, R, -R, R, Z_WALK, rng, 5.5, &keep)) ^ &area);
    diff(&body, &cuts)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1541);
    let rng = &mut rng;
    let foot = SLOT_Z + 0.05;
    let grille = portcullis(cfg, CH + SLOT_X - PLAY, Z_WALK - 0.1 - foot, GRILLE);
    filled(vec![
        ("gate", gate(cfg, rng)),
        ("top_left", top(cfg, rng).translate(-TX, 0.0, 0.0)),
        ("top_right", top(cfg, rng).translate(TX, 0.0, 0.0)),
        ("portcullis", at(&grille, v(0.0, SLOT_Y, foot))),
        ("clip", clip(cfg, 0.0, 19.6, Z_WALK + 0.01)),
    ])
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
