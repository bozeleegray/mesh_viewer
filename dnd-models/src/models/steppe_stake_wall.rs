//! Steppe Nomad Camp (#162), batch 7: Stake Wall (#187), the straight module, 2x1. An earth bank carries twelve leaning
//! stakes lashed to two rails, with a horse hide and a scroll hide stretched over the outside; short stakes stick out of
//! the slope. Behind the stakes a trampled step, 7 mm up, on which a 25 mm base stands. A shield and a quiver hang on
//! the inside. Pieces: wall, and one clip for a joint.
//!
//! Units mm, Z up, front = -Y (the outer side).
use crate::kits::steppe::{Frame, cloud_scroll, horse_relief};
use crate::kits::steppe_camp::quiver;
use crate::kits::steppe_stakes::{
    PITCH, RAILS, STAKE_JOINT_Y, bank, bank_logs, hide, hide_top, inside, low_stakes, outside, rail, shield, sod, stake_clip,
    stake_sockets, stakes, step_prints,
};
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, diff, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(187);
    let xs: Vec<f64> = (0..12).map(|i| -G + (i as f64 + 0.5) * PITCH).collect();
    let low: Vec<f64> = (0..6).map(|i| -G + (2 * i + 1) as f64 * PITCH).collect();
    let mut parts = vec![
        bank(-G, G),
        bank_logs(cfg, -G, G, &[-19.05, -6.35, 6.35, 19.05]),
        stakes(cfg, &xs, &mut rng),
        low_stakes(cfg, &low, &mut rng),
    ];
    parts.extend(RAILS.map(|h| rail(cfg, h, -G, G)));
    // hides: a horse on the left one, a cloud scroll on the right one
    let (a, b) = (outside(-12.7, 19.0), outside(12.2, 18.4));
    let raised = |f: &Frame| Frame { o: f.o + f.n * hide_top(cfg), ..*f };
    parts.extend([
        hide(cfg, &a, 15.0, 14.5),
        horse_relief(cfg, &raised(&a), 8.6, Some(0.45)),
        hide(cfg, &b, 13.0, 13.0),
        cloud_scroll(cfg, &raised(&b), 7.0, None),
    ]);
    // hung on the inside, clear of the step
    parts.extend([shield(cfg, &inside(9.0, 18.6), 4.0), quiver(cfg, -10.6, -3.45, 14.2, 8.0, [14.6, 0.0, 0.0], 0.0)]);
    parts.push(sod(
        cfg,
        &[
            [-22.6, -9.4], [-15.0, -10.6], [-10.2, -8.8], [-4.6, -10.4], [1.6, -9.6], [6.4, -10.8], [10.8, -9.0], [15.6, -10.2],
            [21.0, -9.8], [-18.8, -8.2],
        ],
        &mut rng,
    ));
    let prints = [
        [-20.0, 1.2, 80.0], [-15.6, 3.6, 95.0], [-11.4, 0.8, 84.0], [-6.8, 3.2, 100.0], [-2.2, 1.0, 92.0], [2.4, 4.0, 86.0],
        [7.0, 1.4, 98.0], [11.6, 3.8, 90.0], [16.0, 1.0, 82.0], [-13.0, 8.0, 260.0], [-4.0, 7.4, 275.0], [5.0, 8.2, 268.0],
    ];
    let m = &union(&parts) ^ &bx(-G, G, -G / 2.0, G / 2.0, 0.0, 99.0);
    let ends = [[G, STAKE_JOINT_Y, 0.0], [-G, STAKE_JOINT_Y, 180.0]];
    let m = diff(&m, &[step_prints(&prints), stake_sockets(cfg, &ends)]);
    filled(vec![("wall", m), ("clip", stake_clip(cfg, -2.0, 4.6, 20.0))])
}
