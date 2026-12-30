//! Oyster Beds (#1572), 2x2. Piece: farm.
//!
//! Stepped racks of driftwood with oysters stand on both sides of a path 27 mm wide. Behind them three pairs of whale ribs meet in
//! pointed arches; a net with glass floats lies over them and shelters the sorting table.
use crate::geom::{linspace, v, UP, V3};
use crate::kits::coast::glass_float;
use crate::kits::reef_growth::*;
use crate::kits::underdark::{ball, basket, filled, polar};
use crate::kits::village::{at, bx, chain, hull, rod, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const LIM: f64 = 25.2;
/// Whale ribs: half the span between their middles and the height of the crown over the ground.
const RIB: [f64; 2] = [16.4, 40.0];
const RIB_Y: [f64; 3] = [6.0, 14.5, 23.0];
/// Racks: ends in y, and the middle and top of the two trays.
const RACK_Y: [f64; 2] = [-23.4, 2.4];
const LOW: [f64; 2] = [17.0, 7.0];
const HIGH: [f64; 2] = [21.8, 13.0];
/// Bar over the upper tray, from which the strings of oysters hang.
const BAR: [f64; 2] = [23.6, 24.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1572);
    let rng = &mut rng;
    let g = GROUND;
    let mut out = vec![seabed(cfg, [LIM, LIM], &[[0.0, -12.0, 13.0], [0.0, 12.0, 12.0]], 1572), rack(cfg, rng), rack(cfg, rng).mirror([1.0, 0.0, 0.0])];
    out.push(shelter(cfg));
    out.extend(sorting(cfg, rng));
    // the strips behind the racks: a heap of empty shells on the right, a garden on the left
    let heap = v(21.4, 13.0, g);
    out.push(ball(cfg, heap[0], heap[1], g - 0.4, 3.2, [1.0, 1.7, 0.85], 24));
    for i in 0..11 {
        let (s, c) = (2.39996 * f64::from(i)).sin_cos();
        let q = 0.28 * (f64::from(i) + 0.4).sqrt();
        let up = 2.6 * (1.0 - q * q).max(0.0).sqrt();
        let n = v(0.5 * q * c, 0.7 * q * s, 1.0).unit();
        out.push(scallop(cfg, heap + v(2.9 * q * c, 4.9 * q * s, up - 0.4), n, rng.uniform(1.25, 1.6), rng.uniform(0.0, 360.0)));
    }
    out.push(branch_coral(cfg, v(-21.6, 19.8, g - 0.2), v(0.05, -0.05, 1.0), 13.0, 1.5, rng));
    out.push(sponges(cfg, -21.4, 11.8, g, 1.8, 8.0, 4, rng));
    out.push(anemone(cfg, 21.6, 21.6, g, 2.3, rng));
    out.push(brain_ball(cfg, v(-21.6, 6.0, g + 0.4), 2.2, 17));
    for [x, y] in [[22.0, 5.6], [-22.6, 15.6], [23.0, 18.0], [-12.2, -23.2], [12.0, -23.4]] {
        out.push(sea_grass(cfg, x, y, g, rng.uniform(4.5, 7.0), 6, rng));
    }
    out.push(starfish(cfg, v(-5.0, -22.0, g + 0.2), UP, 2.0, 25.0));
    out.push(scallop(cfg, v(7.4, -22.6, g), UP, 1.4, 40.0));
    filled(vec![("farm", &union(&out) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 80.0))])
}

/// The rack on the right: four trestles, two trays of slats, and a bar with strings of oysters at the rear.
fn rack(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [y0, y1] = RACK_Y;
    let g = GROUND - 0.5;
    let s = cfg.seg(16);
    let r = cfg.pick(0.9, 1.0);
    let mut out = Vec::new();
    for (i, y) in linspace(y0 + r, y1 - r, 4).enumerate() {
        let crook = 0.3 * f64::from(if i % 2 == 0 { 1 } else { -1 });
        // posts, cross bars under the trays, and a brace
        let top = if i == 0 || i == 3 { BAR[1] } else { HIGH[1] - 0.6 };
        out.push(chain(&[v(14.8, y, g), v(14.8 + crook, y, 0.5 * LOW[1]), v(14.8, y, LOW[1] - 0.6)], &[1.15 * r, r], s));
        out.push(chain(&[v(19.6, y, g), v(19.6 - crook, y, 7.0), v(19.6, y, HIGH[1] - 0.6)], &[1.15 * r, r], s));
        out.push(chain(&[v(BAR[0], y, g), v(BAR[0], y, 0.5 * top), v(BAR[0], y, top)], &[1.15 * r, r], s));
        out.push(rod(v(14.4, y, LOW[1] - 1.1), v(19.6, y, LOW[1] - 1.1), r, s));
        out.push(rod(v(19.2, y, HIGH[1] - 1.1), v(BAR[0], y, HIGH[1] - 1.1), r, s));
        out.push(rod(v(19.6, y, LOW[1] - 0.4), v(BAR[0], y, HIGH[1] - 1.6), 0.9 * r, s));
        out.push(rod(v(15.0, y, g + 0.8), v(19.6, y, LOW[1] - 1.4), 0.9 * r, s));
    }
    let slat = |x: f64, z: f64| hull(&[bx(x - 0.7, x + 0.7, y0, y1, z - 1.0, z - 0.2), bx(x - 0.5, x + 0.5, y0 + 0.2, y1 - 0.2, z - 0.2, z)]);
    for d in [-1.9, 0.0, 1.9] {
        out.push(slat(LOW[0] + d, LOW[1]));
        out.push(slat(HIGH[0] + d, HIGH[1]));
    }
    // oysters: they look to the path, and some of them are open
    for ([x, z], shift, open) in [(LOW, 0.0, [0, 3, 4]), (HIGH, 0.0, [1, 2, 5])] {
        for i in 0..6 {
            let y = y0 + 2.6 + shift + 4.1 * f64::from(i);
            let dx = if z > LOW[1] { -0.7 } else { 0.0 };
            out.push(oyster(cfg, x + dx + rng.uniform(-0.2, 0.2), y, z, rng.uniform(1.65, 1.95), -90.0 + rng.uniform(-14.0, 14.0), open.contains(&i)));
        }
    }
    // strings of oysters between the upper tray and the bar
    out.push(rod(v(BAR[0], y0 + r, BAR[1]), v(BAR[0], y1 - r, BAR[1]), r, s));
    let line = cfg.pick(0.55, 0.7);
    for i in 0..5 {
        let y = y0 + 4.7 + 4.1 * f64::from(i);
        out.push(rod(v(BAR[0], y, HIGH[1] - 0.6), v(BAR[0], y, BAR[1]), line, 14));
        for k in 0..3 {
            let z = HIGH[1] + 2.0 + 3.0 * f64::from(k);
            let turn = rng.uniform(-14.0, 14.0);
            for n in [-1.0, 1.0] {
                out.push(scallop(cfg, v(BAR[0] + 0.1 * n, y, z), v(n, 0.0, 0.0), 1.15, turn * n));
            }
        }
    }
    union(&out)
}

/// Point of the right half of the arch, `s` mm along it from the foot, and the length of the half.
fn arch(s: f64) -> (V3, f64) {
    let [w, h] = RIB;
    let r = (w * w + h * h) / (2.0 * w);
    let a = s / r;
    (v(w - r + r * a.cos(), 0.0, GROUND + r * a.sin()), r * (h / r).asin())
}

fn to_y(p: V3, y: f64) -> V3 {
    v(p[0], y, p[2])
}

/// Ribs of a whale with a net over them.
fn shelter(cfg: &Cfg) -> Manifold {
    let len = arch(0.0).1;
    let s = cfg.seg(20);
    let mut half = Vec::new();
    for y in RIB_Y {
        let line: Vec<V3> = linspace(-0.4, len, 14).map(|q| to_y(arch(q).0, y)).collect();
        let rs: Vec<f64> = linspace(1.75, 1.2, 14).collect();
        half.push(chain(&line, &rs, s));
        // the head of the rib in the sand
        half.push(ball(cfg, RIB[0], y, GROUND + 0.4, 2.0, [1.0, 0.95, 0.8], 20));
    }
    // the net: strands that rise at 60 degrees in the surface of the arch, from a rope along its lower edge
    let r = cfg.pick(0.5, 0.65);
    let low = 15.0;
    let [y0, y1] = [RIB_Y[0], RIB_Y[2]];
    let rise = 60f64.to_radians().tan();
    let edge = arch(low).0;
    half.push(rod(to_y(edge, y0), to_y(edge, y1), 1.3 * r, 14));
    let pitch = 7.0;
    let first = low - rise * (y1 - y0);
    let mut c = first + 0.5 * pitch;
    while c < len {
        // from the height c at the one end; the strand ends at the rope, the ridge or the last rib
        let a = ((low - c) / rise).max(0.0);
        let b = ((len - c) / rise).min(y1 - y0);
        if b - a > 0.8 {
            for flip in [false, true] {
                let line: Vec<V3> = linspace(a, b, 7)
                    .map(|q| to_y(arch(c + rise * q).0, if flip { y1 - q } else { y0 + q }))
                    .collect();
                half.push(chain(&line, &[r], 12));
            }
        }
        c += pitch;
    }
    let half = union(&half);
    let top = arch(len).0;
    let mut out = vec![half.mirror([1.0, 0.0, 0.0]), half];
    out.push(rod(to_y(top, y0), to_y(top, y1), 1.2, s));
    for y in RIB_Y {
        // lashing at the crown, with a float on it
        out.push(at(&crate::kits::village::torus(1.45, cfg.pick(0.6, 0.75), 12, s).rotate(90.0, 0.0, 0.0), to_y(top, y - if y > 20.0 { 1.0 } else { -1.0 })));
        out.push(glass_float(cfg, 0.0, y + if y > 20.0 { -0.4 } else { 0.4 }, top[2] + 0.8, 1.8));
    }
    union(&out)
}

/// Sorting table with oysters, a dish of pearls and a knife; baskets beside it.
fn sorting(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let g = GROUND;
    let (y, z) = (19.2, 10.0);
    let mut out = Vec::new();
    // a plank on two blocks of coral
    for x in [-5.4, 5.4] {
        out.push(hull(&[bx(x - 1.5, x + 1.5, y - 2.0, y + 2.0, g - 0.4, g + 0.6), bx(x - 1.0, x + 1.0, y - 1.5, y + 1.5, g + 3.6, g + 3.8)]));
        out.push(hull(&[bx(x - 1.0, x + 1.0, y - 1.5, y + 1.5, g + 3.6, g + 3.8), bx(x - 2.6, x + 2.6, y - 2.5, y + 2.5, z - 1.3, z - 1.2)]));
        out.push(barnacles(cfg, &|u, h| (v(x + u, y - 1.7, h), v(0.0, -1.0, 0.0)), 0.0, g + 2.6, 1.0, 4, rng));
    }
    for d in [-1.95, 0.0, 1.95] {
        out.push(hull(&[bx(-8.4, 8.4, y + d - 0.95, y + d + 0.95, z - 1.4, z - 0.25), bx(-8.2, 8.2, y + d - 0.75, y + d + 0.75, z - 0.25, z)]));
    }
    out.push(oyster(cfg, -6.0, y - 0.3, z, 1.9, 12.0, true));
    out.push(oyster(cfg, -2.2, y + 0.7, z, 1.6, -20.0, false));
    out.push(oyster(cfg, 1.2, y - 0.6, z, 1.6, 15.0, true));
    // the dish
    let dish = v(5.4, y, z);
    out.push(crate::kits::underdark::lathe(cfg, &[[0.0, -0.3], [1.5, -0.3], [2.3, 1.1], [1.7, 1.1], [1.5, 0.7], [0.0, 0.7]], dish[0], dish[1], z, 32));
    for k in 0..6 {
        let [a, b] = polar(dish[0], dish[1], if k == 0 { 0.0 } else { 1.05 }, 72.0 * f64::from(k));
        out.push(ball(cfg, a, b, z + if k == 0 { 1.5 } else { 1.0 }, cfg.pick(0.6, 0.7), [1.0; 3], 18));
    }
    // the knife
    out.push(chain(&[v(-2.4, y - 2.0, z + 0.2), v(-0.8, y - 1.9, z + 0.2)], &[cfg.pick(0.5, 0.6)], 12));
    // baskets, one of them heaped with oysters
    out.push(basket(cfg, -12.0, 18.6, g, 2.5, 5.0, None));
    out.push(basket(cfg, 12.0, 20.4, g, 2.3, 4.4, None));
    out.push(basket(cfg, 11.9, 14.6, g, 2.6, 5.2, None));
    for (x, y, h) in [(-12.0, 18.6, 5.0), (11.9, 14.6, 5.2)] {
        for k in 0..4 {
            let [a, b] = polar(x, y, if k == 0 { 0.0 } else { 1.35 }, 120.0 * f64::from(k) + 20.0);
            let up = if k == 0 { 1.9 } else { 0.9 };
            out.push(oyster(cfg, a, b, g + h + up - 0.4, 1.2, 90.0 * f64::from(k), false));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each piece is one body, and none cuts into another.
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        for fdm in [false, true] {
            let built = build(&Cfg { draft: true, fdm, ..Cfg::default() }).unwrap();
            for (name, m) in &built.pieces {
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                assert_eq!(bodies, 1, "{name}, fdm {fdm}: loose parts");
            }
            let pieces: Vec<_> = built.pieces.iter().map(|(name, m)| (*name, m)).collect();
            let shared = crate::check::overlaps(&pieces);
            assert!(shared.is_empty(), "fdm {fdm}: {shared:?}");
        }
    }
}
