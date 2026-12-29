//! Goblinoid War Camp (#189), batch 7: Spike Wall (#208), the straight module, 2x1. Pointed logs with a bay of scrap planks
//! on a mud bank, a ditch in front, stakes pointing outward from the bank and from the wall, and behind it a fire-step 8 mm
//! up and 20 mm wide. Pieces: `wall`, and `clip` for one joint.
//!
//! Units mm, Z up, front = -Y (the outer side).
use crate::kits::infernal::horned_skull;
use crate::kits::underdark::filled;
use crate::kits::village::{G, union};
use crate::kits::war::{clan_mark, iron_plate, round_shield, spear};
use crate::kits::war_defense::{
    BACK, HALF, JOINT_Y, PLANK_Y, RAILS, STEP_Z, clip, ditch, earth, high_stakes, inside, log_x, low_stakes, palings, pickets, plank_wall,
    rail, revetment, sockets, within,
};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let rng = &mut Rng::new(208);
    let prints = [
        [-20.0, -2.6, 8.0, 3.4], [-14.6, -0.2, -6.0, 3.4], [-9.6, -2.4, 4.0, 3.4], [2.8, -1.0, 10.0, 3.4], [8.2, 1.4, -4.0, 3.4],
        [13.2, -0.8, 6.0, 3.4], [16.4, 6.6, 175.0, 3.8], [10.6, 8.4, 186.0, 3.8], [-13.2, 7.4, 172.0, 3.8], [-18.6, 8.8, 184.0, 3.8],
    ];
    // a bay of planks from the 6th to the 9th log
    let bay = [log_x(-G, 5) - 1.41, log_x(-G, 8) + 1.41];
    let left: Vec<f64> = (0..5).map(|i| log_x(-G, i)).collect();
    let right: Vec<f64> = (9..18).map(|i| log_x(-G, i)).collect();
    let mut parts = vec![
        earth(cfg, [-G, G], [-HALF, BACK], rng, &prints, |_, y| ditch(y)),
        revetment(cfg, -G, G, &[-19.0, -6.4, 6.4, 19.0]),
        palings(cfg, &left, [-G, bay[0] + 0.1], 26.0, rng),
        palings(cfg, &right, [bay[1] - 0.1, G], 26.0, rng),
        plank_wall(cfg, bay, [1.5, 24.0], rng).translate(0.0, PLANK_Y, 0.0),
        pickets(cfg, [bay[0] + 0.6, bay[1] - 0.6], 24.0, rng).translate(0.0, PLANK_Y, 0.0),
        rail(cfg, RAILS[0], -G, G, &[-21.2, -12.4, 1.2, 12.6, 21.0]),
        rail(cfg, RAILS[1], -G, G, &[-18.4, -12.4, 1.2, 15.6]),
        low_stakes(cfg, &[-22.4, -17.6, -13.0, -8.4, -3.8, 1.0, 5.6, 10.4, 15.0, 19.8, 23.6], rng),
        high_stakes(cfg, &[-22.6, -15.6, 6.8, 13.8, 22.4], rng),
    ];
    // outside, between the rails
    parts.push(clan_mark(cfg, 1, 2.9).translate(-5.6, -11.1, 17.2));
    parts.push(round_shield(cfg, 3.1).translate(10.2, -10.9, 17.2));
    parts.push(iron_plate(cfg, 6.0, 5.0, rng).translate(18.2, -11.0, 17.2));
    parts.push(iron_plate(cfg, 5.0, 4.4, rng).translate(-19.0, -11.0, 17.4));
    parts.push(horned_skull(cfg, 3.2, -10.9, RAILS[1] + 0.6, 1.4, 0.0, true));
    // on the step side
    parts.push(inside(&clan_mark(cfg, 0, 2.9), -5.6, 17.0));
    parts.push(inside(&iron_plate(cfg, 6.0, 5.0, rng), 6.0, 16.0));
    parts.push(inside(&iron_plate(cfg, 4.6, 5.6, rng), -17.4, 17.6));
    for (x, l) in [(17.2, 20.0), (20.4, 18.0)] {
        parts.push(spear(cfg, l).rotate(6.0, 0.0, 0.0).translate(x, -6.2, STEP_Z - 0.8));
    }
    let wall = within(&union(&parts), G, HALF, &[sockets(cfg, &[[G, JOINT_Y, 0.0], [-G, JOINT_Y, 180.0]])]);
    filled(vec![("wall", wall), ("clip", clip(cfg, -2.0, 5.0, 12.0))])
}
