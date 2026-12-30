//! Goblinoid War Camp (#189), batch 7: Spike Wall (#208), the breached module, 2x1. Over 20 mm in the middle the logs are
//! broken off and the bank has slid into the ditch: a ramp of mud leads up to the fire-step, with fallen logs, planks, the
//! stone that did it, arrows and a skull. Pieces: `wall`, and `clip` for one joint.
//!
//! Detail pass (#2668): the wall is gone, but the camp still has a locked door. It stands alone in the breach, where one log is
//! missing. The doorkeeper pushes against it with all its might; one hen has long walked round it, another sits on the lintel.
//!
//! Units mm, Z up, front = -Y (the outer side).
use crate::geom::{V3, interp, rot, smoothstep, v};
use crate::kits::cog::hen;
use crate::kits::folk;
use crate::kits::infernal::bone;
use crate::kits::steppe_camp::rock;
use crate::kits::underdark::filled;
use crate::kits::village::{G, at, bx, chain, cyl_y, diff, hull, rod, sphere, torus, union};
use crate::kits::village_props::skull;
use crate::kits::war::{DEEP, Mood, along, clan_mark, goblin_head, iron_plate, log, round_shield};
use crate::kits::war_defense::{
    BACK, HALF, JOINT_Y, PITCH, RAILS, STEP_Z, WALL_Y, broken_log, clip, ditch, earth, high_stakes, inside, log_x, low_stakes, palings,
    rail, revetment, sockets, within,
};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Logs that still stand on the left, and the first one that stands on the right.
const LEFT: usize = 6;
const RIGHT: usize = 13;

/// Middle of the door in the wall line, and the axis of its lintel.
const DOOR: [f64; 2] = [1.41, WALL_Y];
const LINTEL: f64 = 15.6;
/// Where the doorkeeper stands.
const KEEPER: V3 = V3([1.41, -4.0, 5.3]);

/// Height of the bank: in the breach a ramp from the filled ditch up to the step.
fn ground(x: f64, y: f64) -> f64 {
    let open = smoothstep(-9.5, -5.0, x) * (1.0 - smoothstep(7.5, 12.0, x));
    let ramp = interp(y, &[-12.7, -9.0, -2.0, 4.0, 13.0], &[2.1, 3.2, 5.8, STEP_Z, STEP_Z]);
    ditch(y) + (ramp - ditch(y)) * open
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let rng = &mut Rng::new(2082);
    let prints = [
        [-1.4, -9.4, 84.0, 3.8], [3.4, -6.4, 96.0, 3.8], [-0.6, -2.4, 82.0, 3.8], [-18.4, -2.0, 6.0, 3.4], [-13.0, 0.4, -8.0, 3.4],
        [15.8, -2.6, 172.0, 3.4], [20.0, 0.2, 184.0, 3.4], [-6.0, 7.6, 200.0, 3.8],
    ];
    let xs = |r: std::ops::Range<usize>| r.map(|i| log_x(-G, i)).collect::<Vec<f64>>();
    let (a, b) = (log_x(-G, LEFT) - PITCH / 2.0, log_x(-G, RIGHT) - PITCH / 2.0);
    let mut parts = vec![
        earth(cfg, [-G, G], [-HALF, BACK], rng, &prints, ground),
        revetment(cfg, -G, G, &[-19.0, -6.4, 6.4, 19.0]),
        palings(cfg, &xs(0..LEFT), [-G, a], 25.0, rng),
        palings(cfg, &xs(RIGHT..18), [b, G], 25.0, rng),
        low_stakes(cfg, &[-22.6, -18.0, -13.2, 14.6, 19.0, 23.4], rng),
        high_stakes(cfg, &[-19.8, 21.0], rng),
    ];
    for z in RAILS {
        parts.push(rail(cfg, z, -G, a - 0.4, &[-21.4, -12.6]));
        parts.push(rail(cfg, z, b + 0.4, G, &[13.6, 22.0]));
    }
    parts.extend(wreck(cfg, rng, a, b));
    parts.push(door(cfg).translate(DOOR[0], DOOR[1], 0.0));
    parts.push(at(&keeper(cfg), KEEPER));
    parts.extend(hens(cfg));
    parts.push(clan_mark(cfg, 0, 2.7).translate(-17.0, -10.9, 17.2));
    parts.push(iron_plate(cfg, 5.2, 4.8, rng).translate(18.0, -11.0, 17.2));
    parts.push(inside(&iron_plate(cfg, 5.6, 5.0, rng), -16.6, 16.6));
    parts.push(inside(&clan_mark(cfg, 2, 2.7), 18.2, 17.0));
    let wall = within(&union(&parts), G, HALF, &[sockets(cfg, &[[G, JOINT_Y, 0.0], [-G, JOINT_Y, 180.0]])]);
    filled(vec![("wall", wall), ("clip", clip(cfg, -17.0, 7.2, 0.0))])
}

/// What is left of the wall between a and b.
fn wreck(cfg: &Cfg, rng: &mut Rng, a: f64, b: f64) -> Vec<Manifold> {
    let mut out = Vec::new();
    // stumps, higher toward the sides; one log is gone altogether
    for (i, z) in [(6, 16.0), (7, 9.6), (8, 6.4), (10, 6.0), (11, 8.4), (12, 14.4)] {
        let x = log_x(-G, i);
        out.push(broken_log(cfg, v(x, WALL_Y, 1.2), v(x + rng.uniform(-0.6, 0.6), WALL_Y - 0.4, z), 1.45, rng));
    }
    // ends of the rails, bent outward and down
    for z in RAILS {
        out.push(broken_log(cfg, v(a - 2.0, -11.0, z), v(a + 1.6, -11.2, z - 1.8), 0.9, rng));
        out.push(broken_log(cfg, v(b + 2.0, -11.0, z), v(b - 1.4, -11.2, z - 1.4), 0.9, rng));
    }
    // two logs that fell inward and one across the ditch
    let on = |x: f64, y: f64, up: f64| v(x, y, ground(x, y) + up);
    out.push(broken_log(cfg, on(-6.4, -6.0, 0.7), on(-1.8, 8.6, 0.7), 1.4, rng));
    out.push(broken_log(cfg, on(10.6, 6.4, 0.7), on(5.0, -7.0, 0.7), 1.4, rng));
    out.push(broken_log(cfg, on(-6.6, -11.0, 0.7), on(5.2, -11.1, 0.6), 1.35, rng));
    // the stone, sunk into the step
    out.push(rock(cfg, 4.2, 7.0, STEP_Z + 1.4, 3.1, rng, 0.9, 0.08));
    // planks, a sheet of iron and a shield lying in the mud
    for (x, y, l, t) in [(1.0, -4.6, 4.2, 24.0), (-3.4, 1.4, 3.8, -50.0), (7.8, 0.8, 3.6, 70.0)] {
        let p = on(x, y, 0.2);
        out.push(at(&bx(-l, l, -1.1, 1.1, -1.2, 0.5).rotate(0.0, 0.0, t), p));
    }
    let flat = |m: &Manifold, turn: f64| m.rotate(-90.0, 0.0, 0.0).rotate(0.0, 0.0, turn);
    out.push(at(&flat(&iron_plate(cfg, 5.4, 4.4, rng), 30.0), on(-9.0, 1.6, 0.1)));
    out.push(at(&flat(&round_shield(cfg, 2.8), 0.0), on(11.8, -2.6, 0.5)));
    // arrows in the mud, a skull and bones
    let r = cfg.pick(0.45, 0.6);
    for (x, y, dx) in [(-9.6, -4.6, -1.0), (-7.8, 4.6, -0.8), (13.4, 3.4, 0.7)] {
        let p = on(x, y, -1.0);
        let q = p + v(dx, -2.4, 8.0);
        out.push(rod(p, q, r, 10));
        out.push(bx(-r, r, -1.1, 1.1, -2.4, 0.3).translate(q[0] - 0.1 * dx, q[1] + 0.3, q[2]));
    }
    out.push(at(&skull(cfg, 0.0, 0.0, 0.0, 2.6, 25.0), on(9.6, -5.4, 0.7)));
    for (x, y, t) in [(2.6, -0.6, 20.0), (8.6, -8.4, 130.0)] {
        let d = v(f64::to_radians(t).cos(), f64::to_radians(t).sin(), 0.0) * 1.4;
        let p = on(x, y, 0.1);
        out.push(bone(cfg, p - d, p + d, 0.55));
    }
    out.push(log(cfg, on(-8.8, 9.6, 0.5), on(-4.6, 10.6, 0.5), 1.0, rng));
    out
}

/// Door between two posts, 17 mm high, locked with a padlock on the outer side (-Y). The origin is in the wall line at z = 0.
/// It has its own random numbers, so that the rest of the wall stays as it was.
fn door(cfg: &Cfg) -> Manifold {
    let rng = &mut Rng::new(2668);
    let (w, t) = (2.6, 0.75);
    let mut out = vec![log(cfg, v(-4.4, 0.0, LINTEL), v(4.4, 0.0, LINTEL + 0.2), 1.05, rng)];
    out.extend([-2.9, 2.9].map(|x| log(cfg, v(x, 0.0, DEEP), v(x, 0.0, LINTEL), 1.1, rng)));
    // three planks, and a peephole with a bar
    let g = cfg.pick(0.17, 0.25);
    let mut cut = vec![bx(-0.8, 0.8, -2.0, 2.0, 11.6, 13.2)];
    for x in [-0.65, 0.65] {
        cut.extend([-1.0, 1.0].map(|q| bx(x - g, x + g, q * t - 0.35, q * t + 0.35, 0.0, 20.0)));
    }
    out.push(diff(&bx(-w, w, -t, t, DEEP, LINTEL), &cut));
    out.push(rod(v(0.0, 0.0, 11.0), v(0.0, 0.0, 14.0), cfg.pick(0.35, 0.5), 12));
    // iron bands on both sides
    for z in [6.0, 10.2] {
        out.push(bx(-w, w, -t - 0.4, t + 0.4, z - 0.6, z + 0.6));
    }
    out.push(padlock(cfg).translate(0.0, -t - 0.6, 6.4));
    union(&out)
}

/// Padlock 3.4 mm high, facing -Y; the origin is in the middle of its bottom.
fn padlock(cfg: &Cfg) -> Manifold {
    let bow = torus(0.85, cfg.pick(0.35, 0.5), 10, 24).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, 2.2);
    let case = hull(&[bx(-1.3, 1.3, -0.7, 0.7, 0.0, 1.7), bx(-0.9, 0.9, -0.7, 0.7, 2.1, 2.2)]);
    let r = cfg.pick(0.32, 0.4);
    let hole = union(&[cyl_y(0.0, 1.3, r, -2.0, -0.3, 14), bx(-0.6 * r, 0.6 * r, -2.0, -0.3, 0.5, 1.3)]);
    union(&[diff(&case, &[hole]), bow])
}

/// The doorkeeper, 10 mm high, leans with both hands and one cheek against the door, its eyes squeezed shut and the key on
/// its belt. Faces -Y; the origin is between its feet, and the door 4.6 mm in front of it.
fn keeper(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let (hips, chest) = (v(0.0, 0.1, 3.6), v(0.0, -1.9, 6.0));
    let mut out = vec![
        chain(&[hips, chest], &[1.45, 1.25], s),
        along(&torus(1.45, cfg.pick(0.35, 0.5), 8, 20), hips.lerp(chest, 0.2), chest),
        goblin_head(cfg, Mood::Winces, [v(2.3, 0.7, 0.4), v(3.0, 1.4, 1.0)]).rotate(0.0, 0.0, -75.0).translate(-0.2, -2.9, 7.9),
        // the front leg is bent, the back one pushes
        chain(&[v(0.8, 0.0, 3.4), v(1.5, -1.3, 1.9), v(1.2, -0.1, 0.6)], &[0.88, 0.72, 0.6], s),
        e([1.2, -0.6, 0.45], [0.7, 1.1, 0.6]),
        chain(&[v(-0.8, 0.3, 3.4), v(-1.1, 0.7, 1.8), v(-1.1, 1.7, 0.3)], &[0.88, 0.72, 0.6], s),
        e([-1.1, 1.2, 0.05], [0.7, 1.1, 0.6]),
    ];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 1.2, -2.0, 6.2), v(q * 2.4, -2.7, 5.3), v(q * 1.9, -4.3, 6.4)], &[0.65, 0.58, 0.55], s));
        out.push(e([q * 1.9, -4.45, 6.7], [0.75, 0.5, 0.9]));
    }
    // key on a ring
    let k = cfg.pick(0.36, 0.5);
    out.push(torus(0.75, k, 8, 20).rotate(0.0, 90.0, 0.0).translate(1.55, 0.7, 3.1));
    out.push(chain(&[v(1.6, 0.7, 2.4), v(1.7, 0.9, 0.9)], &[k], 10));
    out.push(chain(&[v(1.7, 0.9, 1.1), v(1.7, 1.6, 1.2)], &[k], 10));
    union(&out)
}

/// One hen on the lintel, one on the fallen log inside the wall, on her way into the camp.
fn hens(cfg: &Cfg) -> [Manifold; 2] {
    let one = |p: V3, turn: f64| hen(cfg, &folk::Local(p, rot(0.0, 0.0, turn), 0.62));
    [one(v(DOOR[0] + 0.4, DOOR[1], LINTEL + 0.8), -90.0), one(v(-4.7, -0.6, 7.9), 162.0)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Door, doorkeeper and hens are one body each at both print targets; the keeper touches the door, a hen the lintel.
    #[test]
    fn door_is_well_kept() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let door = door(cfg).translate(DOOR[0], DOOR[1], 0.0);
            let keeper = at(&keeper(cfg), KEEPER);
            let [above, inside] = hens(cfg);
            for (name, m) in [("door", &door), ("keeper", &keeper), ("hen above", &above), ("hen inside", &inside)] {
                m.status().unwrap();
                let bodies: Vec<f64> = m.decompose().iter().map(Manifold::volume).filter(|x| *x > 0.001).collect();
                assert_eq!(bodies.len(), 1, "{name}, fdm {fdm}: {bodies:?}");
                assert!(bounds(m)[1] > -HALF, "{name}, fdm {fdm}: over the edge");
            }
            assert!((&door ^ &keeper).volume() > 0.05, "fdm {fdm}: the keeper does not reach the door");
            assert!((&door ^ &above).volume() > 0.05, "fdm {fdm}: the hen is not on the lintel");
            assert!((&keeper ^ &inside).volume() < 1e-6, "fdm {fdm}");
            // the hen inside sits on the log, whose middle line runs through these points
            let (a, b) = (v(-6.4, -6.0, ground(-6.4, -6.0) + 0.7), v(-1.8, 8.6, ground(-1.8, 8.6) + 0.7));
            assert!((&rod(a, b, 1.3, 24) ^ &inside).volume() > 0.05, "fdm {fdm}: the hen floats");
        }
    }
}
