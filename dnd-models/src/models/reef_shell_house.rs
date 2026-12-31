//! Scallop House (#1562), 2x2. Pieces: house, shell.
//!
//! A family lives under a giant scallop. The curved wall is of rubble under a crust of barnacles; a round window with a ledge lets
//! swimmers in. Inside are a large and a small bed of sponge, a clam for a chest, a table and shelves. The scallop lifts off.
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::fey::Round;
use crate::kits::reef_growth::*;
use crate::kits::underdark::{ball, filled, polar, table, up, urn};
use crate::kits::village::{bx, cyl, diff, hull, prism_on, relief_slab, union};
use crate::kits::village_dome::seat_plug;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Axis of the house: it stands behind the middle, so that the garden fits in front of it.
const CY: f64 = 2.4;
/// Floor, top of the wall and radius of its mouth.
const FZ: f64 = 2.6;
const ZT: f64 = 38.0;
const MOUTH: f64 = 14.4;
/// Thickness of the wall.
const WALL: f64 = 3.0;
/// Clear width and height of the door.
const DOOR: [f64; 2] = [12.0, 30.5];
const LIM: f64 = 25.2;
/// The shell: middle (y) and radius of its outline, thickness of its edge, height of its back over that, y of its hinge.
const SHELL_Y: f64 = 0.4;
const SHELL_R: f64 = 23.9;
const EDGE_T: f64 = 1.8;
const RISE: f64 = 13.0;
const HINGE: f64 = 24.0;

fn body() -> Round {
    let prof = vec![[1.0, 18.4], [8.0, 19.8], [16.0, 20.2], [26.0, 19.5], [34.0, 18.1], [ZT, 17.4]];
    Round { x: 0.0, y: CY, prof }
}

/// Wave of the ribs that spread from the hinge, 15 degrees apart: 1 on a rib, -1 between two; it fades toward the hinge.
fn rib(x: f64, y: f64) -> f64 {
    let d = x.hypot(HINGE - y);
    (24.0 * x.atan2(HINGE - y)).cos() * (d / 10.0).min(1.0)
}

/// Height of the back of the shell.
fn back(x: f64, y: f64) -> f64 {
    let q = (x.hypot(y - SHELL_Y) / (SHELL_R + 0.8)).min(1.0);
    let d = x.hypot(HINGE - y);
    let dome = RISE * (1.0 - q * q).powf(0.55) * (1.0 + 0.2 * y / SHELL_R);
    // lines of growth round the hinge
    ZT + EDGE_T + dome + 0.8 * rib(x, y) + 0.16 * (2.0 * PI * d / 2.6).cos()
}

/// Point and outward normal on the back of the shell.
fn on_back(x: f64, y: f64) -> (V3, V3) {
    let e = 1.2;
    let slope = |a: f64, b: f64| (a - b) / (2.0 * e);
    let n = v(-slope(back(x + e, y), back(x - e, y)), -slope(back(x, y + e), back(x, y - e)), 1.0);
    (v(x, y, back(x, y)), n.unit())
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1562);
    let house = house(cfg, &mut rng);
    filled(vec![("house", house), ("shell", shell(cfg, &mut rng))])
}

fn house(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let body = body();
    let on = |a: f64, z: f64| body.on(a, z);
    let du = (1.0 / 19.5f64).to_degrees();
    let [frame, door] = door(cfg, &body, DOOR[0], DOOR[1], FZ);
    let mut grown = vec![column(cfg, &body, 1.0, ZT, rubble(19.5, 1562), 0.0, 1), frame];
    let mut cuts = vec![door];
    for [a, z, r] in [[-60.0, 21.0, 4.0], [70.0, 23.0, 3.2], [180.0, 22.0, 3.5]] {
        let [ring, hole] = porthole(cfg, &body, a, z, r);
        grown.push(ring);
        cuts.push(hole);
    }
    // the crust: dense at the foot, thinner toward the top
    for (a, z, n) in [
        (-42.0, 7.0, 9),
        (40.0, 9.0, 8),
        (-84.0, 6.0, 9),
        (92.0, 7.0, 10),
        (128.0, 14.0, 8),
        (-122.0, 12.0, 9),
        (152.0, 6.0, 8),
        (-154.0, 7.0, 9),
        (-100.0, 25.0, 6),
        (106.0, 29.0, 6),
        (40.0, 28.0, 5),
        (-36.0, 32.0, 5),
        (148.0, 29.0, 6),
        (-146.0, 30.0, 5),
    ] {
        grown.push(barnacles(cfg, &on, a, z, du, n, rng));
    }
    for (a, z, r, spin) in [(54.0, 15.0, 2.6, 12.0), (-134.0, 21.0, 2.8, 40.0), (124.0, 23.0, 2.4, 60.0), (-88.0, 15.0, 2.4, 5.0)] {
        let (p, n) = on(a, z);
        grown.push(starfish(cfg, p, n, r, spin));
    }
    for (a, top) in [(-112.0, 35.0), (88.0, 35.0), (164.0, 34.0)] {
        grown.push(climbing(cfg, &on, a, [1.6, top], du, cfg.pick(1.15, 1.3), rng));
    }
    // kelp that leans on the wall
    for a in [-74.0, 138.0, -166.0] {
        let line = [1.6, 6.0, 11.0, 16.0].map(|z: f64| {
            let (p, n) = on(a + 3.0 * (0.4 * z).sin(), z);
            p + n * 0.4
        });
        grown.push(kelp(cfg, &line, on(a, 10.0).1, 4.0));
    }
    // nothing of the wall rises into the shell
    let grown = &union(&grown) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, ZT);
    cuts.push(body.solid(cfg, -WALL, FZ, 34.0));
    cuts.push(cyl(0.0, CY, 33.0, MOUTH, ZT - 32.0, cfg.seg(128)));
    let fit = &union(&furniture(cfg, rng)) ^ &body.solid(cfg, -1.4, FZ - 0.4, ZT - 5.0);
    let mut all = vec![
        seabed(cfg, [LIM, LIM], &[[0.0, CY, 21.2], [0.0, -21.0, 6.4], [-15.6, -19.0, 5.2]], 1562),
        cyl(0.0, CY, 0.5, 17.4, FZ - 0.5, cfg.seg(96)),
        diff(&grown, &cuts),
        fit,
    ];
    all.extend(garden(cfg, rng));
    &union(&all) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, ZT)
}

/// A bed for the parents and one for the child, the chest, a table with a seat, two shelves with jars, a lamp, a toy on the wall.
fn furniture(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let inner = |r: f64, a: f64, z: f64| up(polar(0.0, CY, r, a), z);
    let inward = |p: V3| v(-p[0], CY - p[1], 0.0);
    let mut out = vec![
        sponge_bed(cfg, -7.4, CY + 7.4, FZ),
        sponge_bed(cfg, 0.0, 0.0, 0.0).scale(0.72, 0.72, 0.8).rotate(0.0, 0.0, 100.0).translate(9.6, CY + 7.4, FZ),
        clam_chest(cfg, 9.8, CY - 4.6, FZ, 3.6, -78.0),
        table(cfg, -9.8, CY - 4.0, FZ, 3.2, 6.8),
        sponge(cfg, -5.0, CY - 0.6, FZ, 1.7, 4.2),
        sponges(cfg, 1.6, CY + 13.6, FZ, 1.5, 7.0, 4, rng),
    ];
    for a in [148.0, -148.0] {
        let p = inner(16.6, a, 21.0);
        out.push(perch(cfg, p, 4.0));
        let q = p.lerp(v(0.0, CY, 21.0), 0.11);
        out.push(urn(cfg, q[0], q[1], 21.0, 1.3, 3.6));
    }
    let p = inner(16.4, -100.0, 17.0);
    out.push(pearl_lamp(cfg, p, inward(p)));
    let p = inner(17.0, 112.0, 15.0);
    out.push(starfish(cfg, p, inward(p), 2.4, 20.0));
    out
}

/// A great oyster with its pearl beside the door, a sea fan, bubbles that rise along the wall, sea grass and corals.
fn garden(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let g = GROUND;
    let mut out = vec![
        oyster(cfg, -15.6, -19.0, g, 4.0, 18.0, true),
        fan_coral(cfg, v(18.4, -18.6, g), v(1.0, 0.55, 0.0), 9.0, 10.5, rng),
        bubbles(cfg, up(polar(0.0, CY, 20.9, 36.0), g + 0.6), 25.0, 1.3, rng),
        brain_ball(cfg, v(21.6, 21.2, g + 0.5), 2.6, 31),
        branch_coral(cfg, v(-21.4, 21.4, g - 0.2), v(0.05, -0.05, 1.0), 12.0, 1.5, rng),
        scallop(cfg, v(-6.0, -23.0, g), UP, 1.5, 25.0),
        starfish(cfg, v(9.0, -23.0, g + 0.2), UP, 1.9, 20.0),
    ];
    for [x, y, r] in [[9.8, -19.4, 2.1], [13.4, -22.4, 1.8], [-22.6, -13.6, 1.9]] {
        out.push(anemone(cfg, x, y, g, r, rng));
    }
    for [x, y] in [[22.8, -12.6], [-22.9, -8.6], [15.8, 23.0], [-15.2, 23.2], [22.9, 14.8]] {
        out.push(sea_grass(cfg, x, y, g, rng.uniform(5.0, 7.5), 6, rng));
    }
    out
}

/// The scallop on its plug: ribs that spread from the hinge, a scalloped edge, two ears at the hinge, and what settled on its back.
fn shell(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [plug, hollow] = seat_plug(cfg, 0.0, CY, ZT, MOUTH, 3.0);
    let step = cfg.vox(0.36);
    let axis = || linspace(-LIM, LIM, (2.0 * LIM / step).ceil() as usize + 1).collect::<Vec<f64>>();
    let outline: Vec<[f64; 2]> = (0..360)
        .map(|a| {
            let [x, y] = polar(0.0, SHELL_Y, SHELL_R, f64::from(a));
            polar(0.0, SHELL_Y, SHELL_R + 0.7 * rib(x, y), f64::from(a))
        })
        .collect();
    let valve = &relief_slab(&axis(), &axis(), ZT, back) ^ &prism_on(&outline, ZT - 1.0, ZT + 40.0, M3::ID, V3::splat(0.0));
    let ears = hull(&[bx(-9.5, 9.5, 20.6, 24.8, ZT, ZT + 2.4), bx(-5.0, 5.0, 19.5, 24.2, ZT + 2.4, ZT + 6.0)]);
    let mut out = vec![plug, valve, ears, ball(cfg, 0.0, 21.6, ZT + 7.4, 3.2, [1.4, 1.0, 0.9], 36)];
    for (x, y, n) in [(-12.0, -4.0, 8), (11.0, 5.0, 7), (4.0, -15.0, 6), (-7.0, 11.0, 6), (16.0, -7.0, 5), (-3.0, -7.0, 4)] {
        out.push(barnacles(cfg, &on_back, x, y, 1.0, n, rng));
    }
    for (x, y, r, spin) in [(8.0, -8.0, 3.2, 14.0), (-15.0, 6.0, 2.6, 50.0)] {
        let (p, n) = on_back(x, y);
        out.push(starfish(cfg, p, n, r, spin));
    }
    let (p, n) = on_back(2.0, 3.0);
    out.push(urchin(cfg, p, n, 2.6));
    let (p, n) = on_back(-9.0, -14.0);
    out.push(scallop(cfg, p, n, 2.2, 0.0));
    // corals at the hinge
    for (x, y, l) in [(-7.6, 16.6, 8.5), (8.0, 16.2, 10.0), (11.4, 13.4, 6.5)] {
        let (p, _) = on_back(x, y);
        out.push(branch_coral(cfg, p - UP * 0.6, v(0.03 * x, 0.0, 1.0), l, cfg.pick(1.15, 1.3), rng));
    }
    &diff(&union(&out), &[hollow]) ^ &bx(-LIM, LIM, -LIM, LIM, ZT - 5.0, ZT + 40.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(build);
    }

    /// The shell covers the wall and stays on the plate, its back stays well over the hollow above the plug, and the door ends
    /// below the plug.
    #[test]
    fn the_shell_covers_the_house() {
        let apex = ZT - 3.0 + MOUTH - 0.3 - 2.0;
        for a in 0..360 {
            let a = f64::from(a);
            let [x, y] = polar(0.0, SHELL_Y, SHELL_R - 0.7, a);
            assert!(x.hypot(y - CY) > body().r(ZT) + 1.5, "{a}");
            let [x, y] = polar(0.0, SHELL_Y, SHELL_R + 0.7, a);
            assert!(x.abs() < LIM && y.abs() < LIM, "{a}");
            for r in linspace(0.0, MOUTH, 30) {
                let [x, y] = polar(0.0, CY, r, a);
                assert!(back(x, y) - (apex - r).max(ZT) >= 2.0, "{a} {r}");
            }
        }
        assert!(DOOR[1] >= 30.0 && FZ + DOOR[1] <= ZT - 3.0);
    }
}
