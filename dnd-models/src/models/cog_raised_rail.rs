//! Raised Rail (#1621), 3x1: straight module of the viaduct for the tram. Pieces: straight, clip.
//!
//! Its ends join another straight module or the curve (`cog_raised_rail_curve`) with two clips each.
use crate::kits::cog::{gauge, plate, rivet, street, valve, GROUND};
use crate::kits::cog_house::{lamp, riser, vent};
use crate::kits::cog_rail::{arch, clip, deck, guard, joints, ladder, side, track, BODY, CROWN, DECK, EDGE};
use crate::kits::cog_works::crate_box;
use crate::kits::infernal::outer;
use crate::kits::underdark::filled;
use crate::kits::village::{arange, bx, diff, union};
use crate::kits::village_base::barrel;
use crate::rng::Rng;
use crate::{geom::v, Built, Cfg, Manifold, Result};

/// Half the length; width of the arches and distance of their middles from the middle pier.
const E: f64 = 37.9;
const ARCH: [f64; 2] = [28.0, 17.2];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1621);
    // the clip lies on the street under an arch; a joint takes two
    filled(vec![("straight", straight(cfg, &mut rng)), ("clip", clip(cfg, ARCH[1], 0.0, GROUND + 0.01))])
}

fn straight(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [w, c] = ARCH;
    let r = [-E, E, -BODY, BODY];
    let [dress, bricks] = side(cfg, E, w, &[-c, c], &[0.0]);
    let sides = ["front", "back"];
    let body = diff(&bx(-E, E, -BODY, BODY, GROUND - 0.5, CROWN + 0.5), &sides.map(|f| outer(&bricks, f, r)));
    let [rails, gaps] = track(-E, E);
    let mut m = vec![body, &deck(-E, E) - &gaps, rails];
    m.extend(sides.map(|f| outer(&dress, f, r)));
    let e = EDGE;
    let rr = cfg.pick(0.42, 0.55);
    for f in sides {
        m.extend(arange(-35.0, 36.0, 5.0).into_iter().map(|x| outer(&rivet(cfg, x, 0.0, DECK - 1.5, rr), f, [-E, E, -e, e])));
    }
    let mut m = vec![&union(&m) - &union(&[-c, c].map(|x| arch(cfg, x, w, -20.0, 20.0)))];
    for (x, f) in [(-c - w / 2.0, "right"), (-c + w / 2.0, "left"), (c - w / 2.0, "right"), (c + w / 2.0, "left")] {
        // the faces of the piers toward the openings
        let p = &plate(cfg, -4.6, 4.6, GROUND - 0.5, 12.0) + &rivet(cfg, 0.0, 0.0, 16.0, 0.7);
        m.push(outer(&p, f, [x, x, -BODY, BODY]));
    }
    // pipe with its gauge and valve on the rear of the middle pier, beside the lamp
    let main = union(&[riser(cfg, -1.6, 11.0, 28.0), valve(cfg, v(-1.6, -1.7, 22.0), 1.6, 1.2)]);
    m.push(outer(&main, "back", r));
    m.push(outer(&gauge(cfg, 34.4, 0.0, 24.0, 2.2, 60.0), "front", r));
    m.push(outer(&gauge(cfg, -34.4, 0.0, 24.0, 2.2, 100.0), "back", r));
    // guards, open at the ladder
    let y = e - 0.6;
    m.push(guard(cfg, &arange(-30.0, -2.0, 6.7).into_iter().map(|x| [x, -y]).collect::<Vec<_>>()));
    m.push(guard(cfg, &arange(-30.0, -2.0, 6.7).into_iter().map(|x| [-x, -y]).collect::<Vec<_>>()));
    m.push(guard(cfg, &(0..=8).map(|k| [-30.0 + 7.5 * k as f64, y]).collect::<Vec<_>>()));
    m.push(ladder(cfg));
    m.push(lamp(cfg, 3.4, 9.6, 27.0));
    m.push(crate_box(cfg, [-9.4, 1.0, GROUND], [7.0, 6.0, 5.4], 14.0));
    m.push(barrel(cfg, -23.6, 2.6, GROUND - 0.3, 2.9, 7.0));
    m.push(barrel(cfg, -25.4, -3.4, GROUND - 0.3, 2.9, 7.0));
    m.push(vent(cfg, 25.0, 9.4, 6.0));
    let q = (w / 2.0, 0.9);
    let keep = [
        [-c + q.0 - q.1, c - q.0 + q.1, -EDGE - 1.8, EDGE + 1.4],
        [-E - 1.0, -c - q.0 + q.1, -BODY - 0.9, BODY + 0.9],
        [c + q.0 - q.1, E + 1.0, -BODY - 0.9, BODY + 0.9],
    ];
    m.push(street(cfg, 3.0, 1.0, &[], &keep, rng));
    let cuts = [joints(cfg, [38.1, 0.0, 0.0]), joints(cfg, [-38.1, 0.0, 180.0])];
    &diff(&union(&m), &cuts) ^ &bx(-E, E, -12.5, 12.5, 0.0, 99.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// The ends are thick enough beside the arches, the middle pier carries both.
    #[test]
    fn piers_are_stout() {
        let [w, c] = ARCH;
        assert!(2.0 * c - w >= 6.0 && E - c - w / 2.0 >= 6.0);
    }
}
