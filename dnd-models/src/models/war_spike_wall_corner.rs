//! Goblinoid War Camp (#189), batch 7: Spike Wall (#208), the outer corner, 1x1. Two runs of pointed logs meet at a thick
//! post with a horned skull; ditch and stakes go round it. Joints at +X and +Y. Piece: `wall`.
//!
//! Detail pass (#2668): the sentry sits in the corner behind the logs and snores. Its watch has lasted so long that toadstools
//! grow on it and round it, and a snail crosses its head.
//!
//! Units mm, Z up; outer sides = -Y and -X.
use crate::geom::{rot, v};
use crate::kits::fey::snail;
use crate::kits::folk;
use crate::kits::forest::toadstool;
use crate::kits::infernal::horned_skull;
use crate::kits::underdark::filled;
use crate::kits::village::{at, chain, lashing, solid, sphere, torus, union};
use crate::kits::war::{Mood, along, clan_mark, goblin_head, iron_plate, log, put, spear, stake};
use crate::kits::war_defense::{
    HALF, JOINT_Y, RAILS, STEP_Z, WALL_Y, ditch, earth, high_stakes, inside, log_x, low_stakes, palings, rail, sockets, within,
};
use crate::rng::Rng;
use crate::sdf::Field;
use crate::{Built, Cfg, Manifold, Result};

/// Top of the corner post.
const POST: f64 = 34.0;
/// The sleeper sits here, x = y, its back against the logs of both runs.
const NOOK: f64 = -6.0;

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
    parts.push(put(&sleeper(cfg), NOOK, NOOK, STEP_Z - 0.5, 135.0));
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

/// Sentry asleep, 9 mm high without the snail: it sits with its legs stretched out, one arm round its spear, and snores. Faces
/// -Y; the origin is on the ground under its hips. It draws no random numbers: the wall stays as it was.
fn sleeper(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let (hips, chest) = (v(0.0, 0.2, 1.4), v(0.0, 0.9, 4.6));
    // the snail is made on the top of the head and nods with it
    let snail = snail(cfg, &folk::Local(v(0.1, 0.1, 1.15), rot(0.0, 0.0, 70.0), 0.62));
    let head = union(&[
        goblin_head(cfg, Mood::Laughs, [v(2.3, -0.1, -0.4), v(2.9, -0.5, -1.5)]),
        solid(Field::from_ops(&snail, cfg.vox(0.1), 0.6)),
    ]);
    let mut out = vec![
        chain(&[hips, chest], &[1.5, 1.25], s),
        along(&torus(1.45, cfg.pick(0.35, 0.5), 8, 20), hips.lerp(chest, 0.25), chest),
        head.rotate(14.0, 10.0, 0.0).translate(0.1, 0.1, 6.95),
        // the spear leans on the logs; the right arm holds it, the left hand lies in the lap
        spear(cfg, 17.0).rotate(-4.0, 0.0, 0.0).translate(-2.6, -1.4, -0.3),
        chain(&[v(-1.3, 0.7, 4.8), v(-2.7, 0.1, 3.3), v(-2.6, -1.05, 4.6)], &[0.65, 0.58, 0.55], s),
        e([-2.6, -1.05, 4.7], [0.8, 0.8, 0.75]),
        chain(&[v(1.3, 0.7, 4.8), v(2.2, -0.4, 3.0), v(0.7, -1.3, 2.3)], &[0.65, 0.58, 0.55], s),
        e([0.6, -1.35, 2.3], [0.8, 0.7, 0.55]),
        // toadstools: on a knee, between the shins and beside the thigh
        toadstool(cfg, 1.2, -2.6, 2.5, 0.9, 1.1),
        toadstool(cfg, -0.1, -4.0, 0.1, 1.7, 1.3),
        toadstool(cfg, 3.0, -1.9, 0.1, 1.2, 1.2),
    ];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 0.8, -0.3, 1.2), v(q * 1.2, -2.6, 1.9), v(q * 1.4, -4.7, 0.8)], &[0.9, 0.75, 0.6], s));
        out.push(e([q * 1.45, -5.0, 1.2], [0.65, 0.6, 1.15]));
    }
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::{bounds, bx};

    /// The sleeper and the toadstools stand in the mud as one body, and the figure stays clear of the sockets.
    #[test]
    fn sleeper_holds_together() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let sod = bx(-5.0, 5.0, -7.0, 3.0, -1.0, 0.0);
            let m = union(&[sleeper(cfg), sod]);
            m.status().unwrap();
            let bodies: Vec<f64> = m.decompose().iter().map(Manifold::volume).filter(|x| *x > 0.001).collect();
            assert_eq!(bodies.len(), 1, "fdm {fdm}: {bodies:?}");
            let placed = put(&sleeper(cfg), NOOK, NOOK, STEP_Z - 0.5, 135.0);
            let ends = [[HALF, JOINT_Y, 0.0], [JOINT_Y, HALF, 90.0]];
            assert!((&placed ^ &sockets(cfg, &ends)).volume() < 1e-6, "fdm {fdm}");
            let b = bounds(&placed);
            assert!(b[0] > WALL_Y - 1.5 && b[1] > WALL_Y - 1.5 && b[3] < 1.0 && b[4] < 1.0, "fdm {fdm}: {b:.2?}");
        }
    }
}
