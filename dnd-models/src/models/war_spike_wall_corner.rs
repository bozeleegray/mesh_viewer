//! Goblinoid War Camp (#189), batch 7: Spike Wall (#208), the outer corner, 1x1. Two runs of pointed logs meet at a thick
//! post with a horned skull; ditch and stakes go round it. Joints at +X and +Y. Piece: `wall`.
//!
//! Units mm, Z up; outer sides = -Y and -X.
use crate::geom::v;
use crate::kits::infernal::horned_skull;
use crate::kits::underdark::filled;
use crate::kits::village::{at, lashing, union};
use crate::kits::war::{clan_mark, iron_plate, log, stake};
use crate::kits::war_defense::{
    HALF, JOINT_Y, RAILS, WALL_Y, ditch, earth, high_stakes, inside, log_x, low_stakes, palings, rail, sockets, within,
};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Top of the corner post.
const POST: f64 = 34.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let rng = &mut Rng::new(2081);
    let prints = [[3.0, -3.4, 6.0, 3.4], [8.2, -1.0, -5.0, 3.4], [-3.6, 2.6, 95.0, 3.4], [-1.2, 8.0, 84.0, 3.4], [6.0, 7.0, 220.0, 3.8]];
    let edge = [-HALF, HALF];
    let mut parts = vec![
        earth(cfg, edge, edge, rng, &prints, |x, y| ditch(x.min(y))),
        run(cfg, 1.0, rng),
        run(cfg, -1.0, rng).rotate(0.0, 0.0, -90.0),
        log(cfg, v(WALL_Y, WALL_Y, 1.5), v(WALL_Y, WALL_Y, POST), 2.2, rng),
        horned_skull(cfg, WALL_Y, WALL_Y, POST - 0.4, 1.9, -45.0, true),
    ];
    parts.extend([24.6, 30.6].map(|z| at(&lashing(cfg, 0.0, 0.0, 0.0, 2.1), v(WALL_Y, WALL_Y, z))));
    parts.push(stake(cfg, v(-10.2, -10.2, 3.0), v(-12.1, -12.1, 12.0), 1.0));
    let ends = [[HALF, JOINT_Y, 0.0], [JOINT_Y, HALF, 90.0]];
    filled(vec![("wall", within(&union(&parts), HALF, HALF, &[sockets(cfg, &ends)]))])
}

/// One of the two runs, laid along X with its outer side to the front; the corner is at -X (`s` = 1) or at +X (-1).
fn run(cfg: &Cfg, s: f64, rng: &mut Rng) -> Manifold {
    let xs: Vec<f64> = (2..9).map(|i| s * log_x(-HALF, i)).collect();
    let span = |a: f64| if s > 0.0 { [a, HALF] } else { [-HALF, -a] };
    let mut out = vec![palings(cfg, &xs, span(WALL_Y), 26.0, rng)];
    for z in RAILS {
        let [a, b] = span(-11.2);
        out.push(rail(cfg, z, a, b, &[s * -5.4, s * 7.8]));
    }
    out.push(low_stakes(cfg, &[s * -6.6, s * -2.2, s * 2.4, s * 7.0, s * 11.0], rng));
    out.push(high_stakes(cfg, &[s * -1.4, s * 9.8], rng));
    out.push(if s > 0.0 { clan_mark(cfg, 2, 2.6) } else { iron_plate(cfg, 6.0, 5.0, rng) }.translate(s * 4.2, -10.9, 17.2));
    out.push(inside(&if s > 0.0 { iron_plate(cfg, 5.4, 5.0, rng) } else { clan_mark(cfg, 0, 2.8) }, s * 3.6, 17.0));
    union(&out)
}
