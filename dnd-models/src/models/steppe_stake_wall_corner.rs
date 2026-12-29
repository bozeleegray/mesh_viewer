//! Steppe Nomad Camp (#162), batch 7: Stake Wall (#187), the outer corner, 1x1. The front run turns to the left run;
//! joints at +X and +Y. The stakes fan out round the corner, and a horse skull hangs on the thick stake in the corner.
//! Piece: wall.
//!
//! Units mm, Z up; outer sides = -Y and -X.
use crate::geom::v;
use crate::kits::steppe::{Frame, GP, cloud_scroll};
use crate::kits::steppe_camp::horse_skull;
use crate::kits::steppe_stakes::{
    CREST_Z, PITCH, RAILS, STAKE_JOINT_Y, STEP_Z, bank, hide, hide_top, low_stakes, outside, pointed, rail, rail_lash, rail_y,
    sod, stake, stake_sockets, stakes, step_prints,
};
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, cyl, cyl_x, diff, union};
use crate::kits::village_hip::plan_prism;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const E: f64 = G / 2.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1871);
    let front = run(cfg, 1.0, &mut rng);
    let left = run(cfg, -1.0, &mut rng).rotate(0.0, 0.0, -90.0);
    // the stake in the corner leans out over both sides
    let post = pointed(cfg, v(-3.6, -3.6, 6.0), v(-9.4, -9.4, 32.6), 1.7);
    let skull = horse_skull(cfg, -7.9, -7.9, 27.4, 7.0, -135.0, 62.0);
    let m = &union(&[front, left, post, skull]) ^ &bx(-E, E, -E, E, 0.0, 99.0);
    let ends = [[E, STAKE_JOINT_Y, 0.0], [STAKE_JOINT_Y, E, 90.0]];
    let prints = [[7.8, 0.2, 70.0], [2.0, 7.4, 20.0], [5.4, 8.8, 200.0], [-0.4, 0.4, 45.0]];
    filled(vec![("wall", diff(&m, &[step_prints(&prints), stake_sockets(cfg, &ends)]))])
}

/// One of the two runs, laid along X with its outer side to the front; the corner is at -X (`s` = 1) or at +X (-1).
fn run(cfg: &Cfg, s: f64, rng: &mut Rng) -> Manifold {
    let xs: Vec<f64> = (3..6).map(|i| s * (-E + (i as f64 + 0.5) * PITCH)).collect();
    // half of the bank up to the diagonal, a little over it so that the two halves join
    let half = plan_prism(&[[-s * (E + 0.05), -E], [s * E, -E], [s * E, E]], 0.0, 40.0);
    let (x0, x1) = (-E, E);
    let (la, lb) = if s > 0.0 { (-4.5, x1) } else { (x0, 4.5) };
    let logs = cyl_x(-4.5, CREST_Z - 1.6, 1.2, la, lb, cfg.seg(20));
    let mut out = vec![&bank(x0, x1) ^ &half, logs, stakes(cfg, &xs, rng)];
    // two stakes that fan out between the run and the corner
    for (foot, top, z) in [(-0.8, -3.6, 33.0), (-2.4, -6.9, 30.2)] {
        out.push(stake(cfg, s * foot, s * top, z));
    }
    out.push(rail_lash(cfg, -s * 2.6, RAILS[1]));
    for h in RAILS {
        // the rails of the two runs meet over the diagonal
        let c = rail_y(h);
        out.push(if s > 0.0 { rail(cfg, h, c, x1) } else { rail(cfg, h, x0, -c) });
    }
    out.push(low_stakes(cfg, &[s * 8.0, s * -0.6], rng));
    let f = outside(s * 6.0, 18.6);
    let raised = Frame { o: f.o + f.n * hide_top(cfg), ..f };
    out.extend([hide(cfg, &f, 10.4, 12.6), cloud_scroll(cfg, &raised, 5.6, None)]);
    out.push(sod(cfg, &[[s * 10.6, -9.6], [s * 3.8, -10.2], [s * -4.8, -9.0]], rng));
    // peg at the open back edge of the step
    out.push(cyl(s * 11.6, 11.2, GP - 0.5, 0.75, STEP_Z - GP + 0.4, cfg.seg(16)));
    union(&out)
}
