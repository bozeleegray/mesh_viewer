//! Goblinoid War Camp (#189), batch 7: Spike Wall (#208), the straight module, 2x1. Pointed logs with a bay of scrap planks
//! on a mud bank, a ditch in front, stakes pointing outward from the bank and from the wall, and behind it a fire-step 8 mm
//! up and 20 mm wide. Pieces: `wall`, and `clip` for one joint.
//!
//! Detail pass (#2668): the sentry fishes from the top of the planks. Its hook has caught the horned skull on the outside of
//! the same wall, and it pulls with all its might. A pail on the step holds the catch so far, a boot.
//!
//! Units mm, Z up, front = -Y (the outer side).
use crate::geom::v;
use crate::kits::infernal::horned_skull;
use crate::kits::underdark::filled;
use crate::kits::village::{G, chain, cone, diff, sphere, torus, union};
use crate::kits::war::{Mood, along, clan_mark, goblin_head, iron_plate, round_shield, spear};
use crate::kits::war_defense::{
    BACK, HALF, JOINT_Y, PLANK_Y, RAILS, STEP_Z, clip, ditch, earth, high_stakes, inside, log_x, low_stakes, palings, pickets, plank_wall,
    rail, revetment, sockets, within,
};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Top of the plank wall, under the angler.
const SEAT: [f64; 3] = [-4.0, -9.3, 24.0];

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
    parts.push(angler(cfg).translate(SEAT[0], SEAT[1], SEAT[2]));
    parts.push(catch(cfg).translate(-1.6, -5.8, STEP_Z - 0.5));
    let wall = within(&union(&parts), G, HALF, &[sockets(cfg, &[[G, JOINT_Y, 0.0], [-G, JOINT_Y, 180.0]])]);
    filled(vec![("wall", wall), ("clip", clip(cfg, -2.0, 5.0, 12.0))])
}

/// Goblin that sits on a folded sack between the points of the planks, 11 mm high, its feet against the upper rail. It leans
/// back and pulls at a bent rod, whose line is caught on the left horn of the skull. Faces -Y; the origin is on top of the
/// planks. It draws no random numbers: the wall stays as it was.
fn angler(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let (hips, chest) = (v(0.0, 0.2, 3.7), v(-0.7, 1.5, 7.0));
    let mut out = vec![
        // the sack; the points of the planks prick through it
        e([0.0, 0.1, 1.5], [2.7, 1.9, 1.6]),
        chain(&[hips, chest], &[1.4, 1.25], s),
        // belt
        along(&torus(1.4, cfg.pick(0.35, 0.5), 8, 20), hips.lerp(chest, 0.2), chest),
        goblin_head(cfg, Mood::Winces, [v(2.4, 0.9, 0.5), v(3.3, 1.6, 1.1)])
            .rotate(-12.0, 0.0, 0.0)
            .rotate(0.0, 0.0, 35.0)
            .translate(-0.9, 1.3, 9.3),
    ];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 0.8, -0.3, 3.5), v(q * 1.6, -2.5, 3.0), v(q * 1.4, -2.0, -0.7)], &[0.85, 0.7, 0.6], s));
        out.push(e([q * 1.4, -2.1, -1.15], [0.7, 1.1, 0.6]));
    }
    // the rod, from its butt at the belly to the tip, and the two hands on it
    let (low, high) = (v(-0.2, -1.3, 5.6), v(1.5, -1.33, 6.75));
    let rod = [v(-1.3, -1.3, 4.9), low, high, v(5.0, -1.4, 9.3), v(7.8, -1.6, 10.5), v(9.4, -1.8, 10.2), v(9.9, -1.9, 9.0)];
    out.push(chain(&rod, &[0.5, 0.5, 0.5, 0.45, 0.42, 0.42, 0.42].map(|r: f64| r.max(cfg.pick(0.4, 0.55))), 12));
    out.push(chain(&[v(-1.9, 1.0, 6.8), v(-2.4, -0.9, 5.9), low], &[0.65, 0.58, 0.55], s));
    out.push(chain(&[v(0.5, 1.0, 6.8), v(1.9, -0.2, 5.8), high], &[0.65, 0.58, 0.55], s));
    out.extend([low, high].map(|p| e(p.0, [0.8, 0.8, 0.75])));
    // the line, and its loop round the horn
    let horn = v(9.05, -1.8, 1.5);
    let line = cfg.pick(0.4, 0.55);
    out.push(chain(&[rod[6], horn - v(0.0, 0.8, 0.0)], &[line], 12));
    out.push(torus(0.8, line, 10, 20).translate(horn[0], horn[1], horn[2]));
    union(&out)
}

/// Pail with a boot in it, sole up, 6 mm high. The origin is in the middle of its bottom.
fn catch(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(28);
    let pail = diff(&cone(0.0, 0.0, -0.2, 1.4, 1.7, 3.7, s), &[cone(0.0, 0.0, 2.4, 1.1, 1.15, 2.0, s)]);
    let hoop = |z: f64, r: f64| torus(r, cfg.pick(0.35, 0.5), 8, s).translate(0.0, 0.0, z);
    let k = cfg.seg(16);
    union(&[
        pail,
        hoop(0.9, 1.45),
        hoop(3.2, 1.6),
        chain(&[v(0.0, 0.0, 2.2), v(0.1, 0.0, 5.0)], &[0.8, 0.75], k),
        // foot and heel
        chain(&[v(-0.1, 0.0, 5.2), v(1.9, 0.0, 5.3)], &[0.75, 0.65], k),
        cone(-0.35, 0.0, 5.4, 0.6, 0.55, 0.9, k),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// The angler leans back no farther: figures stand on the step behind it.
    const WALL_BACK: f64 = -4.0;

    /// Angler and pail are one body each at both print targets, the line holds the horn, and all stays over the plate.
    #[test]
    fn angler_has_caught_the_skull() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            for (name, m) in [("angler", angler(cfg)), ("catch", catch(cfg))] {
                m.status().unwrap();
                let bodies: Vec<f64> = m.decompose().iter().map(Manifold::volume).filter(|x| *x > 0.001).collect();
                assert_eq!(bodies.len(), 1, "{name}, fdm {fdm}: {bodies:?}");
            }
            let angler = angler(cfg).translate(SEAT[0], SEAT[1], SEAT[2]);
            let b = bounds(&angler);
            assert!(b[1] > -HALF && b[4] < WALL_BACK, "fdm {fdm}: {b:.2?}");
            let skull = horned_skull(cfg, 3.2, -10.9, RAILS[1] + 0.6, 1.4, 0.0, true);
            let touch = &skull ^ &angler;
            assert!(touch.volume() > 0.001, "fdm {fdm}: the line misses the horn");
            let t = bounds(&touch);
            assert!(t[0] > 4.0, "fdm {fdm}: more than the horn is touched: {t:.2?}");
            // both feet stand on the rail
            let rail = rail(cfg, RAILS[1], -G, G, &[]);
            assert_eq!((&rail ^ &angler).decompose().len(), 2, "fdm {fdm}");
        }
    }
}
