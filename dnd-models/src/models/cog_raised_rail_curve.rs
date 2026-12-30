//! Raised Rail, curve (#1621), 3x3: a quarter turn of the viaduct for the tram, one piece.
//!
//! The track turns round a corner of the plate and leaves it in the middle of an outer grid square, square to the edge, so that the
//! straight module (`cog_raised_rail`) joins on either side.
use crate::geom::v;
use crate::kits::cog::{gauge, plate, rivet, street, Gear, GROUND};
use crate::kits::cog_house::{lamp, vent};
use crate::kits::cog_rail::{arch, guard, joints, ladder, side, BODY, CROWN, DECK, EDGE, SPREAD};
use crate::kits::cog_works::{crate_box, GAUGE, RAIL};
use crate::kits::infernal::{extrude, outer};
use crate::kits::underdark::{filled, lathe};
use crate::kits::village::{bx, diff, rod, section, union};
use crate::kits::village_base::barrel;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Center of the turn and its radius to the middle of the track.
const C: f64 = -38.1;
const R: f64 = 63.5;
/// Half the plate; width of the arches; their number, each in a straight length of the piers.
const E: f64 = 37.9;
const ARCH: f64 = 24.0;
const N: usize = 3;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1622);
    filled(vec![("curve", curve(cfg, &mut rng))])
}

/// Turn by the angle (degrees from the X axis) of what is built round the center with +Y outward.
fn turned(m: &Manifold, a: f64) -> Manifold {
    m.rotate(0.0, 0.0, a - 90.0).translate(C, C, 0.0)
}

fn point(r: f64, a: f64) -> [f64; 2] {
    let (s, c) = a.to_radians().sin_cos();
    [C + r * c, C + r * s]
}

fn curve(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let step = 90.0 / N as f64;
    let t = (step / 2.0).to_radians().tan();
    let (r0, r1) = (R - BODY, R + BODY);
    let faces = [0.0, 0.0, r0, r1];
    let mut m = Vec::new();
    let (mut cuts, mut late) = (Vec::new(), Vec::new());
    for k in 0..N {
        let a = step * (k as f64 + 0.5);
        let body = extrude(&section(&[[-r0 * t - 0.02, r0], [r0 * t + 0.02, r0], [r1 * t + 0.02, r1], [-r1 * t - 0.02, r1]]), GROUND - 0.5, CROWN + 0.4);
        let mut part = vec![body];
        for (f, e) in [("front", r0 * t), ("back", r1 * t)] {
            let [dress, bricks] = side(cfg, e, ARCH, &[0.0], &[]);
            // the outer piers are wide enough for a gear on each side
            let more = if f == "back" {
                [-1.0, 1.0].map(|s| &rivet(cfg, s * 16.6, 0.0, 20.0, 0.7) + &Gear { c: [s * 14.6, CROWN - 4.6], n: 6, a: 0.0 }.solid(cfg, 1.4)).to_vec()
            } else {
                [-1.0, 1.0].map(|s| rivet(cfg, s * 13.0, 0.0, CROWN - 3.0, 0.7)).to_vec()
            };
            part[0] = &part[0] - &outer(&bricks, f, faces);
            part.push(outer(&(&dress + &union(&more)), f, faces));
        }
        m.push(turned(&union(&part), a));
        cuts.push(turned(&arch(cfg, 0.0, ARCH, r0 - 8.0, r1 + 8.0), a));
        for (s, f) in [(-1.0, "right"), (1.0, "left")] {
            let p = &plate(cfg, -4.6, 4.6, GROUND - 0.5, 12.0) + &rivet(cfg, 0.0, 0.0, 16.0, 0.7);
            late.push(turned(&outer(&p, f, [s * ARCH / 2.0, s * ARCH / 2.0, r0, r1]), a));
        }
    }
    // deck: the section turned round the center; on the inside it starts at the corners of the piers
    let ri = r0 / (step / 2.0).to_radians().cos();
    let low = CROWN + 0.4 - (ri - r0);
    let mut prof = vec![[ri, low], [r1, low]];
    prof.extend(SPREAD.map(|p| [R + p[0], p[1]]));
    prof.extend([[R - EDGE, DECK], [R - EDGE, CROWN + 4.0]]);
    let sleepers: Vec<Manifold> = (0..24).map(|k| turned(&bx(-1.1, 1.1, R - 5.0, R + 5.0, DECK - 0.4, DECK + 1.0), 1.875 + 3.75 * k as f64)).collect();
    m.push(diff(&lathe(cfg, &prof, C, C, 0.0, 256), &sleepers));
    let h = RAIL[0] / 2.0;
    m.extend([-GAUGE / 2.0, GAUGE / 2.0].map(|g| R + g).map(|r| lathe(cfg, &[[r - h, DECK - 0.6], [r + h, DECK - 0.6], [r + h, DECK + RAIL[1]], [r - h, DECK + RAIL[1]]], C, C, 0.0, 256)));
    let rr = cfg.pick(0.42, 0.55);
    m.extend((0..18).flat_map(|k| {
        let a = 2.5 + 5.0 * k as f64;
        [turned(&outer(&rivet(cfg, 0.0, 0.0, DECK - 1.5, rr), "front", [0.0, 0.0, R - EDGE, R + EDGE]), a), turned(&outer(&rivet(cfg, 0.0, 0.0, DECK - 1.5, rr), "back", [0.0, 0.0, R - EDGE, R + EDGE]), a)]
    }));
    let mut m = vec![&diff(&union(&m), &cuts) ^ &bx(-E, E, -E, E, 0.0, 99.0)];
    m.extend(late);

    // guards, the inner one open at the ladder on the pier at 30 degrees
    let line = |r: f64, a: f64, b: f64, n: usize| (0..=n).map(|k| point(r, a + (b - a) * k as f64 / n as f64)).collect::<Vec<_>>();
    m.push(guard(cfg, &line(R + EDGE - 0.6, 7.0, 83.0, 12)));
    m.push(guard(cfg, &line(R - EDGE + 0.6, 9.0, step - 4.0, 2)));
    m.push(guard(cfg, &line(R - EDGE + 0.6, step + 4.0, 81.0, 6)));
    m.push(turned(&ladder(cfg).translate(0.0, R, 0.0), step));
    let g = turned(&outer(&gauge(cfg, 0.0, 0.0, 24.0, 2.0, 60.0), "back", [0.0, 0.0, r0, r1 / (step / 2.0).to_radians().cos() - 0.5]), 2.0 * step);
    m.push(g);

    // under the turn: a yard with rails for repairs, crates and barrels
    m.push(lamp(cfg, -8.0, -8.0, 27.0));
    m.push(crate_box(cfg, [-28.0, -10.0, GROUND], [9.0, 8.0, 7.0], 8.0));
    m.push(crate_box(cfg, [-28.4, -9.8, GROUND + 7.0], [6.4, 5.6, 5.0], -14.0));
    m.push(crate_box(cfg, [-18.6, -6.0, GROUND], [6.4, 6.0, 5.4], 30.0));
    m.extend([[-10.0, -30.0], [-4.2, -28.6], [-7.8, -23.8]].map(|[x, y]| barrel(cfg, x, y, GROUND - 0.3, 2.9, 7.0)));
    for (k, y) in [-33.4, -31.2, -29.0].into_iter().enumerate() {
        m.push(bx(-34.0, -18.0 + k as f64, y - 0.8, y + 0.8, GROUND - 0.4, GROUND + 1.8));
    }
    m.push(rod(v(-33.0, -32.3, GROUND + 2.2), v(-19.0, -31.4, GROUND + 2.2), 1.0, 20));
    m.push(vent(cfg, -31.0, -21.0, 9.0));
    m.push(vent(cfg, 31.4, 31.4, 0.0));
    m.push(lamp(cfg, 33.0, 22.4, 27.0));
    m.push(Gear { c: [0.0, 0.0], n: 14, a: 0.0 }.solid(cfg, 2.0).rotate(-90.0, 0.0, 0.0).translate(24.0, 31.0, GROUND + 0.3));
    let mut keep = Vec::new();
    for k in 0..=N {
        // the piers stand between the arches; their feet turned into boxes
        let a = step * k as f64;
        let p: Vec<[f64; 2]> = [r0 - 1.4, r1 + 3.6].iter().flat_map(|r| [-3.4, 3.4].map(|d| point(*r, a + d))).collect();
        let (lo, hi) = (|i: usize| p.iter().map(|q| q[i]).fold(f64::MAX, f64::min), |i: usize| p.iter().map(|q| q[i]).fold(f64::MIN, f64::max));
        keep.push([lo(0), hi(0), lo(1), hi(1)]);
    }
    m.push(street(cfg, 3.0, 3.0, &[], &keep, rng));
    let ends = [joints(cfg, [C + R, C, -90.0]), joints(cfg, [C, C + R, 180.0])];
    &diff(&union(&m), &ends) ^ &bx(-E, E, -E, E, 0.0, 99.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// The track leaves the plate in the middle of a grid square, where the straight module lies.
    #[test]
    fn ends_meet_the_straight_module() {
        for p in [point(R, 0.0), point(R, 90.0)] {
            assert!(p.iter().any(|c| (c - 25.4).abs() < 1e-9) && p.iter().any(|c| (c - C).abs() < 1e-9));
        }
    }

    /// Piers stay between the arches at their narrowest, on the inner side; the corners of the outer side stay below the deck.
    #[test]
    fn piers_are_stout() {
        let half = (45.0 / N as f64).to_radians();
        assert!(2.0 * ((R - BODY) * half.tan() - ARCH / 2.0) >= 6.0);
        assert!((R + BODY) / half.cos() < R + EDGE);
    }
}
