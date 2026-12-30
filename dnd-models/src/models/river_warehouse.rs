//! River Warehouse (#1520), 3x2. A long store of squared logs on stone-filled cribs, with double doors 30 mm high toward the
//! water (front) and toward the land (back). Over the water door a loading dormer breaks the eave; its beam holds a block and a
//! hook over a boat. Behind the store lies a dock with cargo under the eave, and a stair goes down from it to the bank. Inside
//! stand a goods rack, a second one across the room, casks in two tiers and bales, with a rat among them. Pieces: ground and a
//! removable roof of shakes.
use crate::geom::{M3, v};
use crate::kits::coast::{gull, rowing_boat, sack};
use crate::kits::river::*;
use crate::kits::sewer::rat;
use crate::kits::swamp::{barrel, coil, crate_box, mooring_post};
use crate::kits::underdark::filled;
use crate::kits::village::{T, bx, cyl, cyl_x, diff, hull, jar, on_face, place, prism, prism_on, rod, union};
use crate::kits::village_walls::{gable_roof, halfspace_y, planks as boards, roof_rows};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Outside of the walls, middle of the house in y, height of the walls and the level at which their ring begins.
const W: f64 = 66.0;
const D: f64 = 30.0;
const YC: f64 = 1.0;
const H: f64 = 35.0;
const Z0: f64 = DECK - 0.5;
/// Level of the bank behind the store.
const LAND: f64 = 5.0;

fn walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let faces = [
        ("front", vec![doorway(0.0, 0.5, 18.0, 30.5, "both"), window(-25.0, 17.0, 6.0, 7.0, false), window(25.0, 17.0, 6.0, 7.0, false)]),
        ("back", vec![doorway(4.0, 0.5, 16.0, 30.5, "both"), window(-22.5, 17.0, 6.0, 7.0, false), window(27.0, 17.0, 5.0, 7.0, false)]),
        ("left", vec![window(0.0, 16.0, 7.0, 7.0, false)]),
        ("right", vec![window(0.0, 16.0, 7.0, 7.0, false)]),
    ];
    let sign = trade_sign(cfg, 13.0, 7.0, Emblem::Bale).translate(0.0, 0.05, 26.4);
    let hide = stretched_hide(cfg);
    union(&[
        log_walls(cfg, W, D, H, None, &faces, rng),
        on_face(&sign, "left", W, D),
        on_face(&sign, "right", W, D),
        // hides dry beside the side windows
        on_face(&hide.scale(0.8, 1.0, 0.95).translate(-9.9, 0.0, 14.0), "left", W, D),
        on_face(&hide.scale(0.8, 1.0, 0.95).translate(9.9, 0.0, 14.0), "right", W, D),
    ])
    .translate(0.0, YC, Z0)
}

/// What stands on the floor; the way from door to door stays free.
fn stock(cfg: &Cfg) -> Manifold {
    let z = DECK - 0.1;
    union(&[
        rack(cfg, 19.0, 0).translate(20.9, 10.7, z),
        rack(cfg, 17.0, 1).rotate(0.0, 0.0, 180.0).translate(-21.9, -8.7, z),
        cask_tier(cfg, 3).translate(-21.0, 9.0, z),
        bale(cfg, 7.0, 5.0, 4.2).translate(26.4, -8.4, z),
        bale(cfg, 7.0, 5.0, 4.2).rotate(0.0, 0.0, 5.0).translate(18.6, -8.5, z),
        bale(cfg, 6.4, 4.8, 3.8).rotate(0.0, 0.0, -7.0).translate(22.6, -8.5, z + 4.1),
        barrel(cfg, 27.8, -2.6, z, 2.3, 5.4),
        sack(cfg, 21.6, -2.4, DECK, 95.0, 5.0, 3.2, 2.4),
        rat(cfg, 10.6, -7.5, DECK, 160.0, 0.9),
        rat(cfg, 12.6, 3.0, DECK, 40.0, 0.85),
    ])
}

/// The hook, a ring with a gap, hanging under the point (y, z), and the rope it hangs on up to z1.
fn hook(cfg: &Cfg, y: f64, z: f64, z1: f64) -> Manifold {
    let t = cfg.pick(0.5, 0.6);
    let ring = diff(
        &cyl_x(y - 1.1, z - 1.6, 1.7, -t, t, cfg.seg(32)),
        &[cyl_x(y - 1.1, z - 1.6, 0.7, -2.0, 2.0, cfg.seg(20)), bx(-2.0, 2.0, y - 4.0, y - 1.1, z - 1.6, z + 1.0)],
    );
    union(&[ring, rod(v(0.0, y, z - 1.4), v(0.0, y, z1), cfg.r_haft(0.5), 12)])
}

/// Loading dormer over the water door, in the frame of the roof (ridge along X at y = 0, wall head at hw): gabled, 16 mm wide,
/// flush with the wall, with a shut double door, a hoist beam, a block and a hook.
fn dormer(cfg: &Cfg, hw: f64, rng: &mut Rng) -> Manifold {
    let yf = -D / 2.0;
    let peak = hw + 14.0;
    let gable = [[-8.0, hw - 3.0], [8.0, hw - 3.0], [8.0, peak - 8.0], [0.0, peak], [-8.0, peak - 8.0]];
    let body = prism_on(&gable, yf, 0.0, AXZ, v(0.0, 0.0, 0.0));
    let grooves: Vec<Manifold> = [-6.9, -5.4, 5.4, 6.9].map(|x: f64| bx(x - 0.17, x + 0.17, yf - 1.0, yf + 0.3, hw + 0.8, peak - x.abs() - 0.6)).to_vec();
    let (eave, thick) = (9.6, 2.5);
    let slab = [
        [-eave, peak - eave],
        [0.0, peak],
        [eave, peak - eave],
        [eave, peak - eave + thick],
        [0.0, peak + thick],
        [-eave, peak - eave + thick],
    ];
    let mut parts = vec![diff(&body, &grooves), prism_on(&slab, yf - 2.0, 0.0, AXZ, v(0.0, 0.0, 0.0))];
    // shakes on both slopes, and a ridge log
    let c = std::f64::consts::FRAC_1_SQRT_2;
    for s in [-1.0, 1.0] {
        let (dir, n) = (v(-s * c, 0.0, c), v(s * c, 0.0, c));
        let rows = roof_rows(cfg, 17.0, eave / c, "shingle", rng, Some(3.6));
        let rows = place(&rows, M3([dir, n, dir.cross(n)]), v(s * eave, yf + 6.5, peak - eave + thick));
        let half = halfspace_y(s, 0.0).rotate(0.0, 0.0, -90.0);
        parts.push(&(&rows ^ &half) ^ &bx(-eave, eave, yf - 2.0, 0.0, hw, peak + 5.0));
    }
    parts.push(cyl(0.0, 0.0, 0.0, 1.4, 17.0, cfg.seg(24)).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, peak + thick - 0.3));
    // the loading door in its frame
    parts.push(boards(-4.0, 4.0, hw + 1.2, hw + 8.4, yf - 0.5, yf + 0.1, true, 2.0, 0.3));
    parts.push(&bx(-4.8, 4.8, yf - 0.9, yf + 0.1, hw + 0.4, hw + 9.2) - &bx(-3.9, 3.9, yf - 2.0, yf + 1.0, hw + 1.3, hw + 8.3));
    for z in [hw + 2.6, hw + 6.0] {
        parts.push(bx(-3.9, 3.9, yf - 0.9, yf, z, z + 1.0));
    }
    // beam on a corbel, strop, block and hook
    let (zb, y) = (peak - 4.6, yf - 7.0);
    parts.push(bx(-1.2, 1.2, yf - 9.0, yf + 3.0, zb, zb + 2.6));
    parts.push(hull(&[bx(-1.0, 1.0, yf - 2.0, yf + 0.5, zb - 0.1, zb + 0.1), bx(-1.0, 1.0, yf, yf + 0.5, zb - 1.9, zb)]));
    parts.push(bx(-0.7, 0.7, y - 0.7, y + 0.7, zb - 1.6, zb + 0.1));
    parts.push(cyl_x(y, zb - 2.4, 1.5, -0.9, 0.9, cfg.seg(24)));
    parts.push(hook(cfg, y, hw + 1.6, zb - 2.4));
    let under = [[-D / 2.0 - 1.0, hw - 1.0], [0.0, hw + D / 2.0], [D / 2.0 + 1.0, hw - 1.0], [D / 2.0 + 1.0, hw - 20.0], [-D / 2.0 - 1.0, hw - 20.0]];
    // nothing of it reaches into the room under the main roof
    &union(&parts) - &(&prism(&under, -20.0, 20.0) ^ &bx(-20.0, 20.0, yf, D, 0.0, hw + 40.0))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1520);
    let rng = &mut rng;
    let (x0, x1, y0, y1, dock, back) = (-36.5, 36.5, -16.0, 16.6, 14.0, 24.2);
    let posts = [[-29.0, -18.0], [31.0, -18.0]];
    let z = DECK - 0.1;
    // the boat under the hook, its bow against the current
    let boat = rowing_boat(cfg, 19.0, 6.6, 3.4, false).rotate(0.0, 0.0, 180.0).translate(3.0, -21.2, WATER - 0.8);
    let ground = union(&[
        water(cfg, 3.0, 2.0, &posts.map(|[x, y]| [x, y, 1.6]), 1520),
        bank(cfg, [-37.9, 37.9, -8.0, 25.2], LAND, 11.0, 1520),
        crib(cfg, [x0, x1, y0, y1], [true; 4], rng),
        crib(cfg, [x0, dock, y1 - 1.0, back], [true, true, false, true], rng),
        planks(cfg, x0, x1, y0, y1, [true, false], rng),
        planks(cfg, x0, dock, y1, back, [false, true], rng),
        // stair along the dock, down to the bank
        stair(cfg, [y1 + 0.2, back - 0.2], -dock, 2.8, 4, LAND).rotate(0.0, 0.0, 90.0),
        walls(cfg, rng),
        stock(cfg),
        // cargo under the eave of the dock
        barrel(cfg, -32.6, 20.6, z, 2.3, 5.4),
        barrel(cfg, -27.4, 21.0, z, 2.3, 5.4),
        jar(cfg, -23.4, 21.4, z, 1.5, 5.0, false),
        bale(cfg, 6.6, 4.4, 3.8).rotate(0.0, 0.0, 4.0).translate(-17.8, 20.9, z),
        bale(cfg, 5.6, 4.0, 3.4).rotate(0.0, 0.0, -8.0).translate(-17.9, 20.9, z + 3.7),
        crate_box(cfg, 9.6, 20.8, z, 4.6, -7.0),
        // on the bank beside the stair
        crate_box(cfg, 33.4, 20.6, LAND - 0.4, 5.0, 12.0),
        coil(cfg, 28.6, 21.4, LAND - 0.4, 2.4, 2),
        // boats tie up here
        mooring_post(cfg, posts[0][0], posts[0][1], DECK + 5.0),
        mooring_post(cfg, posts[1][0], posts[1][1], DECK + 5.0),
        boat,
        bale(cfg, 5.0, 3.6, 2.8).translate(6.6, -21.2, WATER + 0.3),
        mooring_line(cfg, [posts[0][0] + 1.4, posts[0][1] - 0.4, DECK], [-6.2, -21.2, WATER + 2.3], 2.0),
    ]);
    let hw = Z0 + H;
    let vent = [window(0.0, hw + 3.4, 5.0, 5.0, false)];
    let (roof, info) = gable_roof(cfg, W, D, hw, rng, 45.0, "shingle", 2.5, 2.0, T, "plank", Some(&vent), None, 3.0, Some(3.8));
    let roof = union(&[roof, dormer(cfg, hw, rng), gull(cfg).translate(20.0, 0.0, info.ridge_top + 1.75)]).translate(0.0, YC, 0.0);
    filled(vec![("ground", ground), ("roof", roof)])
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
