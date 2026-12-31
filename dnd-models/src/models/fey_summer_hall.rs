//! Hall of the Summer Queen (#1586), 3x3: a round hall of pointed arches between eight stems, with a giant blossom over each and
//! four more in the corners. A dome of petals lies on it, open at the top like a flower. Honey lamps, a floor of moss with a great
//! daisy cut into it and room for a 50 mm base, and at the back a throne grown from a rose, on which a fox has sat down.
//! Pieces: hall, dome.
use crate::geom::{rot, v};
use crate::kits::fey::*;
use crate::kits::folk::Local;
use crate::kits::forest::lancet_prism;
use crate::kits::forest_folk::fox;
use crate::kits::underdark::{ball, filled, lathe, polar, rock, turn};
use crate::kits::village::{bx, chain, cyl, diff, hull, sphere, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Outer and inner radius of the wall, and its top, on which the dome lies.
const RO: f64 = 33.2;
const RI: f64 = 30.8;
const ZB: f64 = 40.0;
/// Radius of the ring of stems.
const RS: f64 = 31.3;
/// Middle of the seat, and the top of the dais.
const SEAT: [f64; 2] = [0.0, 28.6];
const DAIS: f64 = 3.4;
const LIM: f64 = 37.9;
/// Half the width of the notches between the tips of the dome's petals, 39 mm above the wall.
const NOTCH: f64 = 2.2;

/// Angles of the stems, as in `polar`.
fn stems() -> impl Iterator<Item = f64> {
    (0..8).map(|k| 22.5 + 45.0 * k as f64)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1586);
    let ring = Round { x: 0.0, y: 0.0, prof: vec![[GROUND - 0.3, RO], [ZB, RO]] };
    let bays: Vec<Manifold> = (0..8).map(|k| turn(&lancet_prism(18.0, 33.5, GROUND, -40.0, -25.0), 0.0, 0.0, 45.0 * k as f64)).collect();
    let wall = union(&[&ring.solid(cfg, 0.0, GROUND - 0.3, ZB) - &cyl(0.0, 0.0, 0.0, RI, ZB + 1.0, cfg.seg(128)), ring.bead(cfg, ZB - 0.8, 0.6)]);
    let mut parts = vec![diff(&wall, &bays)];
    for a in stems() {
        let [x, y] = polar(0.0, 0.0, RS, a);
        parts.push(stem(cfg, x, y, GROUND - 0.3, ZB - 3.5, 2.2));
        parts.push(ring.creeper(cfg, &[[a + 5.0, 3.0], [a + 3.0, 10.0], [a + 5.5, 16.0], [a + 4.0, 24.0]], &mut rng, 3, 2.6));
        parts.push(ring.creeper(cfg, &[[a - 5.0, 3.0], [a - 4.0, 9.0], [a - 6.0, 15.0], [a - 5.0, 21.0]], &mut rng, 3, 2.6));
        // the giant blossom, one ring of petals on the other
        parts.push(ring.daisy(cfg, a, 32.6, 6.4, 8));
        let (p, n) = ring.on(a, 32.6);
        parts.push(daisy(cfg, p + n * cfg.pick(0.5, 0.6), n, 3.9, 7, 1.0 / RO));
        // a lamp on the inner side, toward the middle
        let [x, y] = polar(0.0, 0.0, RS - 2.0, a);
        parts.push(honey_lamp(cfg).rotate(0.0, 0.0, 180.0 + a).translate(x, y, 23.0));
    }
    parts.push(throne(cfg, &mut rng));
    parts.push(rock(cfg, &fox(cfg, &Local(v(SEAT[0], SEAT[1] - 0.6, DAIS + 4.7), rot(0.0, 0.0, 0.0), 0.95)), 0.16));
    parts.push(ground(cfg, &mut rng));
    for [x, y, h, r] in [[-31.6, -31.6, 20.0, 5.6], [31.6, -31.6, 25.0, 5.4], [31.6, 31.6, 31.0, 5.6], [-31.6, 31.6, 27.0, 5.5]] {
        parts.push(flower(cfg, x, y, GROUND, h, r, [0.02 * x, 0.02 * y], &mut rng));
    }
    // nothing stands where the plug of the dome goes
    let seat = cyl(0.0, 0.0, ZB - 3.1, RI, 5.0, cfg.seg(128));
    let hall = &diff(&union(&parts), &[seat]) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 80.0);
    filled(vec![("hall", hall), ("dome", dome(cfg))])
}

/// Meadow round the hall, moss inside with the outline of a great daisy cut into it.
fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let keep = [[0.0, 0.0, 34.0], [-31.6, -31.6, 3.4], [31.6, -31.6, 3.4], [31.6, 31.6, 3.4], [-31.6, 31.6, 3.4]];
    let plate = meadow(cfg, 3.0, 3.0, rng, &keep, &[], 16);
    let (g, d) = (cfg.pick(0.5, 0.8), 0.35);
    let circle = |r: f64| &cyl(0.0, 0.0, GROUND - d, r + g / 2.0, 2.0, cfg.seg(128)) - &cyl(0.0, 0.0, GROUND - 1.0, r - g / 2.0, 4.0, cfg.seg(128));
    let mut cuts = vec![circle(26.2), circle(6.0)];
    // twelve petals between the two circles: the gap between two of them is a pair of lines that meet at the inner one
    for k in 0..12 {
        let side = |a: f64| {
            let q = polar(0.0, 0.0, 25.8, a);
            let p = polar(0.0, 0.0, 6.2, 30.0 * k as f64);
            hull(&[p, q].map(|[x, y]| cyl(x, y, GROUND - d, g / 2.0, 2.0, 12)))
        };
        cuts.extend([-3.6, 3.6].map(|a| side(30.0 * k as f64 + a)));
    }
    let mut out = vec![diff(&plate, &cuts)];
    // small daisies along the wall, where no base reaches
    for a in [98.0, 110.0, 127.0, -96.0, -109.0, -125.0] {
        let [x, y] = polar(0.0, 0.0, 28.4, a);
        out.push(daisy(cfg, v(x, y, GROUND + 0.15), v(0.0, 0.0, 1.0), 1.5, 6, 0.0));
    }
    union(&out)
}

/// The throne: a dais, the heart of a rose for a seat, petals for its back, thorny canes for its arms, a rose on top.
fn throne(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x, y] = SEAT;
    let dais = &lathe(cfg, &[[0.0, GROUND - 0.3], [8.6, GROUND - 0.3], [8.6, DAIS - 0.4], [8.2, DAIS], [0.0, DAIS]], x, y + 2.4, 0.0, 72) ^ &cyl(0.0, 0.0, 0.0, RO + 0.6, 9.0, cfg.seg(96));
    let seat = lathe(cfg, &[[0.0, -0.3], [2.8, -0.3], [2.3, 1.4], [4.8, 3.9], [4.8, 4.6], [4.4, 4.9], [0.0, 4.9]], x, y, DAIS, 56);
    let petal = |s: [f64; 3], lean: f64, c: [f64; 3]| sphere(1.0, cfg.seg(40)).scale(s[0], s[1], s[2]).rotate(0.0, lean, 0.0).translate(x + c[0], c[1], c[2]);
    let mut out = vec![dais, seat, petal([5.4, 1.25, 11.0], 0.0, [0.0, 32.9, 15.0])];
    for s in [-1.0, 1.0] {
        out.push(petal([3.9, 1.15, 8.6], 16.0 * s, [4.2 * s, 32.1, 12.6]));
        out.push(petal([3.2, 1.05, 5.4], 34.0 * s, [5.0 * s, 31.2, 9.0]));
        // calyx under the seat
        out.push(ball(cfg, x + 2.6 * s, y - 2.4, DAIS + 1.0, 1.7, [1.0, 1.0, 1.2], 20));
        let arm = [[4.6, 32.0, 3.2], [6.2, 29.6, 7.6], [6.0, 26.4, 10.6], [5.7, 24.7, 10.0]].map(|[a, b, c]| v(x + a * s, b, c));
        out.push(bramble(cfg, &arm, 0.95, rng, 5));
        let p = arm[3];
        out.push(rose(cfg, p, v(0.0, -0.7, 0.7), 1.9));
    }
    out.push(rose(cfg, v(x, 32.2, 25.4), v(0.0, -0.8, 0.6), 3.3));
    // the cane of the rose climbs the back
    let cane = [[0.0, 34.2, 2.6], [1.8, 34.2, 9.0], [-1.6, 34.3, 16.0], [0.0, 33.4, 25.0]].map(|[a, b, c]| v(x + a, b, c));
    out.push(bramble(cfg, &cane, 1.0, rng, 3));
    union(&out)
}

/// The dome: eight petals, each lying over the next, hollow, with their tips round an opening.
fn dome(cfg: &Cfg) -> Manifold {
    let outer = [
        [0.0, 33.0, 0.2],
        [6.0, 32.8, 0.8],
        [12.0, 31.0, 1.0],
        [18.0, 27.8, 1.0],
        [23.0, 24.0, 0.9],
        [28.0, 19.4, 0.8],
        [32.0, 15.0, 0.7],
        [36.0, 11.6, 0.6],
        [38.5, 10.2, 0.5],
    ];
    let shell = petals(cfg, &outer, 8, 1.2);
    let rp = RI - 0.3;
    let plug = lathe(cfg, &[[0.0, -3.0], [rp, -3.0], [rp, 0.5], [0.0, 0.5]], 0.0, 0.0, 0.0, 128);
    // from the plug it widens a little, then follows the petals at no less than 45 degrees
    let inner = [[0.0, -4.0], [28.1, -4.0], [28.1, 0.0], [29.3, 4.0], [29.2, 7.0], [27.4, 12.0], [24.0, 18.0], [20.0, 23.0], [15.6, 28.0], [11.4, 32.2], [8.2, 36.0], [6.8, 39.5], [0.0, 39.5]];
    // notches part the tips of the petals, which stay at least 1.2 mm wide at the opening
    let notch = hull(&[bx(-0.4, 0.4, -30.0, 0.0, 29.0, 29.1), bx(-NOTCH, NOTCH, -30.0, 0.0, 39.0, 39.1)]);
    let mut cuts = vec![lathe(cfg, &inner, 0.0, 0.0, 0.0, 128)];
    cuts.extend((0..8).map(|k| turn(&notch, 0.0, 0.0, 45.0 * k as f64)));
    let mut out = vec![diff(&union(&[shell, plug]), &cuts)];
    // drops of honey run down from the seams
    for k in 0..8 {
        let a = 45.0 * k as f64;
        let on = |r: f64, z: f64| crate::kits::underdark::up(polar(0.0, 0.0, r, a), z);
        let l = [8.0, 5.0, 10.0, 6.0][k % 4];
        let line: Vec<_> = [[24.4, 23.0], [28.1, 18.0], [31.2, 12.0], [32.4, 8.0]].iter().filter(|q| q[1] >= 23.0 - 1.6 * l).map(|&[r, z]| on(r, z)).collect();
        out.push(chain(&line, &[0.7, 0.8, 0.95], cfg.seg(14)));
        let end = line[line.len() - 1];
        out.push(ball(cfg, end[0], end[1], end[2] - 0.4, 1.25, [1.0, 1.0, 1.4], 18));
    }
    union(&out).translate(0.0, 0.0, ZB)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(build);
    }

    /// At the top of the dome (38.5 mm above the wall, inner radius 7.2) the tips are not thinner than an FDM printer can print.
    #[test]
    fn the_tips_of_the_dome_are_not_too_thin() {
        let gap = 2.0 * (0.4 + (NOTCH - 0.4) * (38.5 - 29.1) / 9.9);
        let tip = 2.0 * 7.2 * 22.5f64.to_radians().sin() - gap;
        assert!(tip > 1.2, "{tip}");
    }

    /// A base 50 mm across stands before the throne, clear of the stems and the dais.
    #[test]
    fn there_is_room_for_a_50_mm_base() {
        let middle = [0.0, -2.7];
        for a in stems() {
            let [x, y] = polar(0.0, 0.0, RS, a);
            // at the ground a stem is at most 1.45 times as wide as its mean radius
            assert!((x - middle[0]).hypot(y - middle[1]) - 1.45 * 2.2 > 25.0, "{a}");
        }
        assert!(SEAT[1] + 2.4 - 8.6 - middle[1] > 25.0);
    }
}
