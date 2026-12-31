//! Temple of the Tides (#1566), 3x3. Pieces: temple, dome.
//!
//! Eight columns rise as waves that break outward over pointed arches. Behind the middle of the round floor stands the altar, a whirlpool from
//! which three strands of water spin upward. Around it lie offerings from drowned ships. The dome is pierced, open at its crown, and
//! lifts off.
use crate::geom::{linspace, v, UP, V3};
use crate::kits::fey::Round;
use crate::kits::forest::lancet_prism;
use crate::kits::isle_house::anchor;
use crate::kits::reef_growth::*;
use crate::kits::reef_wreck::{amphora, bell, coins, helm};
use crate::kits::underdark::{ball, chest, filled, lathe, polar, turn};
use crate::kits::village::{at, bx, chain, cyl, diff, sphere, torus, union, warped_column};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const LIM: f64 = 37.9;
/// Floor, top of the ring of arches.
const FZ: f64 = 5.0;
const ZT: f64 = 43.0;
/// The ring of arches: inner and outer radius, and the circle on which the columns stand.
const RING: [f64; 2] = [24.0, 30.0];
const COLS: f64 = 27.0;
/// Clear width and height of the arches.
const ARCH: [f64; 2] = [13.5, 33.0];
/// Top of the shafts, from which the piers of the arches rise.
const CAP: f64 = FZ + 15.3;
/// Altar: place, and radius and height of its basin.
const ALTAR: [f64; 2] = [0.0, 10.0];
const BASIN: [f64; 2] = [8.0, FZ + 11.0];
/// Depth of the seat of the dome.
const SEAT: f64 = 3.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1566);
    let temple = temple(cfg, &mut rng);
    filled(vec![("temple", temple), ("dome", dome(cfg, &mut rng))])
}

/// Angle of the column k; the front opening lies between the last and the first.
fn side(k: usize) -> f64 {
    22.5 + 45.0 * k as f64
}

fn temple(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out = vec![seabed(cfg, [LIM, LIM], &[[0.0, 0.0, 36.0]], 1566)];
    // two steps, with the pattern of the tide in the floor
    let steps = lathe(cfg, &[[0.0, 1.0], [35.6, 1.0], [35.6, 3.1], [35.2, 3.5], [33.4, 3.5], [33.4, FZ - 0.4], [33.0, FZ], [0.0, FZ]], 0.0, 0.0, 0.0, 128);
    out.push(diff(&steps, &floor_pattern(cfg)));
    out.push(arcade(cfg));
    for k in 0..8 {
        out.push(turn(&column(cfg, k), 0.0, 0.0, side(k)));
    }
    out.push(altar(cfg, rng));
    out.extend(offerings(cfg, rng));
    out.extend(growth(cfg, rng));
    &union(&out) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 90.0)
}

/// Six curved arms that run out from the place before the altar, between two rings.
fn floor_pattern(cfg: &Cfg) -> Vec<Manifold> {
    let r = cfg.pick(0.3, 0.45);
    let c = [0.0, -9.6];
    let z = FZ + 0.1;
    let mut out = vec![at(&torus(12.2, r, 10, cfg.seg(96)), v(c[0], c[1], z)), at(&torus(23.2, r, 10, cfg.seg(128)), v(0.0, 0.0, z))];
    for k in 0..6 {
        let line = linspace(0.0, 1.0, 16).map(|t| {
            let [x, y] = polar(c[0], c[1], 1.4 + 9.6 * t, 60.0 * f64::from(k) + 150.0 * t);
            v(x, y, z)
        });
        out.push(chain(&line.collect::<Vec<_>>(), &[r], 10));
    }
    out
}

/// Ring of arches over the columns, with running waves along its top.
fn arcade(cfg: &Cfg) -> Manifold {
    let [r0, r1] = RING;
    let cuts = (0..8).map(|k| turn(&lancet_prism(ARCH[0], ARCH[1], FZ, -40.0, -10.0), 0.0, 0.0, 45.0 * f64::from(k)));
    let ring = &cyl(0.0, 0.0, CAP - 0.4, r1, ZT - CAP + 0.4, cfg.seg(160)) - &cyl(0.0, 0.0, 0.0, r0, 80.0, cfg.seg(160));
    let mut out = vec![diff(&ring, &cuts.collect::<Vec<_>>())];
    let wall = Round { x: 0.0, y: 0.0, prof: vec![[0.0, r1], [ZT, r1]] };
    let on = |a: f64, z: f64| wall.on(a, z);
    // each wave rises, curls over and falls into the next one
    let z = ZT - 3.2;
    let n = 24;
    let p = 360.0 / f64::from(n);
    let mut line = vec![[0.0, z]];
    for k in 0..n {
        let a = p * f64::from(k);
        line.extend([[a + 0.4 * p, z + 0.5], [a + 0.68 * p, z + 2.0], [a + 0.86 * p, z + 1.9], [a + 0.9 * p, z + 0.9], [a + p, z]]);
    }
    out.push(bead(cfg, &on, &line, cfg.pick(0.5, 0.65)));
    // mouldings of the arches
    for k in 0..8 {
        let m = 45.0 * f64::from(k);
        let du = (1.0 / r1).to_degrees();
        let edge: Vec<[f64; 2]> = crate::kits::forest::lancet(ARCH[0] + 1.2, ARCH[1] + 0.7, FZ, 9).iter().filter(|q| q[1] > CAP + 0.8).map(|q| [m + q[0] * du, q[1]]).collect();
        out.push(bead(cfg, &on, &edge, cfg.pick(0.6, 0.75)));
    }
    union(&out)
}

/// Column at the front of the circle: a shaft of three wound strands, a capital, and on its outer side a wave that climbs the pier and
/// breaks.
fn column(cfg: &Cfg, k: usize) -> Manifold {
    let h = CAP - FZ;
    let y = -COLS;
    let f = |a: f64, z: f64| 3.0 * (1.0 + 0.13 * (3.0 * a - 24.0 * z).to_radians().cos());
    let (step, nt) = if cfg.draft { (1.5, 36) } else { (0.5, 96) };
    let shaft = warped_column(f, FZ - 0.3, CAP - 0.3, (h / step).ceil() as usize + 1, nt).translate(0.0, y, 0.0);
    let mut out = vec![
        shaft,
        lathe(cfg, &[[0.0, -0.3], [4.4, -0.3], [4.4, 0.7], [3.9, 1.3], [3.5, 1.9], [0.0, 1.9]], 0.0, y, FZ, 40),
        lathe(cfg, &[[0.0, h - 4.2], [2.7, h - 4.2], [4.7, h - 2.0], [4.7, h - 0.6], [4.4, h], [0.0, h]], 0.0, y, FZ, 40),
    ];
    // the wave: three strands side by side, the middle one ahead
    let path = [[2.6, 1.0], [3.4, 8.0], [4.0, 15.0], [4.4, 20.0], [5.8, 24.0], [7.6, 26.6], [9.2, 27.4], [10.2, 26.4], [10.0, 24.9], [9.0, 24.6]];
    let rs = [1.5, 1.5, 1.45, 1.45, 1.45, 1.35, 1.2, 1.1, 1.0, 0.9];
    for (x, back, low) in [(0.0, 0.0, 0.0), (-1.7, 0.45, 0.8), (1.7, 0.45, 0.8)] {
        let line: Vec<V3> = path.iter().map(|&[a, z]| v(x * (1.0 + 0.012 * z), y - a + back * a / 4.0, FZ + z - low * z / 24.0)).collect();
        out.push(chain(&line, &rs, cfg.seg(18)));
    }
    // foam where it breaks
    for (i, [x, a, z]) in [[-0.9, 8.4, 28.6], [0.9, 7.6, 28.2], [0.1, 9.8, 28.2], [-2.0, 6.8, 26.6], [2.0, 7.8, 27.0]].into_iter().enumerate() {
        out.push(ball(cfg, x, y - a, FZ + z, 0.85 + 0.12 * ((i + k) % 3) as f64, [1.0; 3], 14));
    }
    union(&out)
}

/// The whirlpool: a basin on a twisted foot, spiral currents that run into its middle, and the strands of water that rise from it.
fn altar(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x, y] = ALTAR;
    let [rb, top] = BASIN;
    let prof = [[FZ - 0.3, 5.6], [FZ + 1.4, 5.0], [FZ + 4.4, 3.7], [FZ + 8.6, 7.6], [top - 0.8, rb], [top, rb]];
    let body = |z: f64| crate::kits::underdark::profile(&prof, z);
    let f = |a: f64, z: f64| body(z) * (1.0 + 0.07 * (5.0 * a + 17.0 * (z - FZ)).to_radians().cos());
    let (step, nt) = if cfg.draft { (0.8, 80) } else { (0.35, 200) };
    let foot = warped_column(f, FZ - 0.3, top, ((top - FZ) / step).ceil() as usize + 1, nt).translate(x, y, 0.0);
    let deep = 2.8;
    let funnel = lathe(cfg, &[[0.0, -deep], [rb - 1.3, 0.01], [rb - 1.3, 1.0], [0.0, 1.0]], x, y, top, 72);
    let mut out = vec![diff(&foot, &[funnel])];
    let t = cfg.pick(0.5, 0.65);
    for k in 0..5 {
        let line = linspace(0.0, 1.0, 18).map(|q| {
            let r = (rb - 1.3) * (1.0 - 0.86 * q);
            let [a, b] = polar(x, y, r, 72.0 * f64::from(k) + 230.0 * q);
            v(a, b, top - deep * (1.0 - r / (rb - 1.3)))
        });
        out.push(chain(&line.collect::<Vec<_>>(), &[t], cfg.seg(10)));
    }
    // the spout: fused strands that widen upward
    let z0 = top - deep - 0.2;
    for k in 0..3 {
        let line = linspace(0.0, 1.0, 19).map(|q| {
            let [a, b] = polar(x, y, 0.75 + 0.9 * q, 120.0 * f64::from(k) + 420.0 * q);
            v(a, b, z0 + 15.0 * q)
        });
        out.push(chain(&line.collect::<Vec<_>>(), &[1.15, 1.1, 1.1, 1.05, 1.05, 1.0], cfg.seg(16)));
    }
    // and the pearl it carries
    out.push(at(&sphere(2.3, cfg.seg(32)), v(x, y, z0 + 16.4)));
    for (i, a) in [20.0, 140.0, 260.0].into_iter().enumerate() {
        let [p, q] = polar(x, y, 2.3, a);
        out.push(ball(cfg, p, q, z0 + 14.0 + i as f64, rng.uniform(0.75, 1.0), [1.0; 3], 14));
    }
    union(&out)
}

/// Gifts from drowned ships between the altar and the rear columns, and at the sides.
fn offerings(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let z = FZ;
    let mut out = Vec::new();
    // the helm stands in a heap of coins at the left, the anchor in one at the right
    out.push(coins(cfg, -14.6, 11.4, z, 5.2, rng));
    out.push(at(&helm(cfg, 4.6).rotate(8.0, 0.0, -38.0), v(-15.0, 12.0, z + 7.4)));
    out.push(coins(cfg, 14.6, 11.4, z, 5.0, rng));
    out.push(at(&anchor(cfg, 15.0).rotate(-6.0, 0.0, 36.0), v(15.0, 11.8, z + 0.6)));
    // bell, chest and jars
    out.push(at(&bell(cfg, 2.5), v(-7.4, 18.8, z)));
    out.push(chest(cfg, 6.6, 19.2, z, 14.0, 6.4, 4.2, 3.2));
    for (x, y, r, h, a) in [(-19.6, 3.4, 1.8, 7.6, 20.0), (-20.4, 7.6, 1.5, 6.2, 80.0), (20.2, 3.6, 1.7, 7.0, -30.0)] {
        out.push(at(&amphora(cfg, r, h).rotate(0.0, 0.0, a), v(x, y, z)));
    }
    out.push(clam_chest(cfg, -0.4, 19.6, z, 2.7, 0.0));
    // single coins and a pearl on the floor before the altar
    for [x, y] in [[-9.4, 4.0], [8.8, 4.8], [10.6, 2.6]] {
        out.push(cyl(x, y, z - 0.2, 1.0, 0.8, cfg.seg(18)));
    }
    out.push(scallop(cfg, v(18.4, -0.6, z), UP, 1.7, 40.0));
    out
}

/// Plants in the four corners, barnacles and starfish on the steps and the columns.
fn growth(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let g = GROUND;
    let q = 32.4;
    let mut out = vec![
        branch_coral(cfg, v(-q, q, g - 0.2), UP, 19.0, 1.7, rng),
        brain_ball(cfg, v(-q + 4.6, q + 2.0, g + 0.4), 2.6, 5),
        fan_coral(cfg, v(q, q, g), v(1.0, -1.0, 0.0), 11.0, 15.0, rng),
        sponges(cfg, q + 0.8, q - 6.0, g, 1.7, 7.4, 4, rng),
        sponges(cfg, -q - 0.6, -q - 0.6, g, 1.9, 9.6, 4, rng),
        anemone(cfg, -q + 5.4, -q - 1.8, g, 2.1, rng),
        branch_coral(cfg, v(q + 0.6, -q - 0.6, g - 0.2), UP, 11.0, 1.5, rng),
        anemone(cfg, q - 1.6, -q + 4.6, g, 2.3, rng),
        starfish(cfg, v(-q + 0.6, -q + 6.0, g + 0.2), UP, 2.2, 20.0),
    ];
    for [x, y] in [[-q + 1.0, q - 6.4], [q - 5.6, q + 2.4], [-q - 2.4, -q + 3.0], [q - 5.4, -q - 2.0], [q + 3.4, -q + 7.2]] {
        out.push(sea_grass(cfg, x, y, g, rng.uniform(5.0, 7.5), 6, rng));
    }
    let shaft = |k: usize| {
        let [x, y] = polar(0.0, 0.0, COLS, side(k));
        Round { x, y, prof: vec![[0.0, 3.1], [60.0, 3.1]] }
    };
    let du = (1.0 / 3.1f64).to_degrees();
    for (k, a, z) in [(1, 160.0, 4.0), (3, 10.0, 6.0), (4, -40.0, 4.4), (6, -100.0, 5.6), (7, 60.0, 5.0)] {
        let s = shaft(k);
        out.push(barnacles(cfg, &|a, z| s.on(a, z), a, FZ + z, du, 5, rng));
    }
    for a in [40.0, 118.0, 205.0, 300.0] {
        let [x, y] = polar(0.0, 0.0, 34.4, a);
        out.push(barnacles(cfg, &|u, w| (v(x + u, y + w, 3.5), UP), 0.0, 0.0, 1.0, 4, rng));
    }
    out
}

/// Outline of the dome above its foot: height, radius.
const DOME: [[f64; 2]; 8] = [[0.0, 28.6], [4.0, 28.2], [9.0, 26.2], [14.0, 22.9], [19.0, 18.4], [23.0, 13.8], [26.5, 9.6], [29.4, 6.4]];

fn dome(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let skin = |d: f64| Round { x: 0.0, y: 0.0, prof: DOME.map(|[z, r]| [ZT + z, r - d]).to_vec() };
    let (outer, inner) = (skin(0.0), skin(2.8));
    let top = ZT + DOME[7][0];
    let on = |a: f64, z: f64| outer.on(a, z);
    let mut out = vec![outer.solid(cfg, 0.0, ZT, top), outer.bead(cfg, ZT + 1.2, cfg.pick(0.9, 1.0))];
    let mut cuts = Vec::new();
    // two rows of openings in the shape of drops, the upper ones between the lower ones
    for (w, h, z, a0) in [(8.4, 10.6, ZT + 3.4, 0.0), (6.6, 8.6, ZT + 14.2, 22.5)] {
        for k in 0..8 {
            let a = a0 + 45.0 * f64::from(k);
            cuts.push(turn(&lancet_prism(w, h, z, -40.0, -4.0), 0.0, 0.0, a));
            let mut edge: Vec<[f64; 2]> = crate::kits::forest::lancet(w + 1.0, h + 0.5, z, 9)[1..].iter().map(|p| [a + (p[0] / outer.r(p[1])).to_degrees(), p[1]]).collect();
            edge.push([a - (0.5 * (w + 1.0) / outer.r(z)).to_degrees(), z - 0.5]);
            edge.push(edge[0]);
            out.push(bead(cfg, &on, &edge, cfg.pick(0.65, 0.8)));
        }
    }
    // currents that wind upward between them
    for k in 0..8 {
        let a = 45.0 * f64::from(k);
        let line = [[22.5, 1.0], [22.8, 8.0], [28.0, 12.2], [37.0, 15.2], [43.5, 18.0], [47.0, 22.0], [53.0, 26.0], [62.0, 29.0]].map(|[u, z]| [a + u, ZT + z]);
        out.push(bead(cfg, &on, &line, cfg.pick(0.85, 1.0)));
    }
    let room = inner.solid(cfg, 0.0, ZT - 0.01, top + 0.01);
    let mut shell = vec![diff(&union(&out), &[vec![room], cuts].concat())];
    // crown: a rim of tongues that curl inward round the opening
    let rim = DOME[7][1];
    shell.push(&lathe(cfg, &[[0.0, -1.4], [rim, -1.4], [rim + 0.9, -0.2], [rim + 0.9, 0.8], [rim, 1.6], [0.0, 1.6]], 0.0, 0.0, top, 56) - &cyl(0.0, 0.0, top - 5.0, rim - 2.7, 10.0, cfg.seg(48)));
    for k in 0..8 {
        let p = |q: f64, h: f64, a: f64| {
            let [x, y] = polar(0.0, 0.0, q, 45.0 * f64::from(k) + a);
            v(x, y, top + h)
        };
        let h = if k % 2 == 0 { 7.2 } else { 5.0 };
        shell.push(chain(&[p(5.6, 0.8, 0.0), p(6.0, 0.45 * h, 6.0), p(5.2, 0.8 * h, 16.0), p(3.8, h, 30.0)], &[1.35, 1.2, 0.95, cfg.pick(0.65, 0.8)], cfg.seg(14)));
    }
    // ring that drops into the arcade; the wall of the dome stands on it
    let rp = RING[0] - cfg.pick(0.3, 0.4);
    let collar = &cyl(0.0, 0.0, ZT - SEAT, rp, SEAT + 1.6, cfg.seg(160)) - &cyl(0.0, 0.0, ZT - SEAT - 1.0, rp - 2.2, 10.0, cfg.seg(160));
    shell.push(collar);
    shell.push(&cyl(0.0, 0.0, ZT, 27.6, 1.6, cfg.seg(128)) - &cyl(0.0, 0.0, ZT - 1.0, rp - 1.2, 5.0, cfg.seg(128)));
    // life on it
    for (a, z) in [(22.5, 6.0), (-112.5, 7.0), (157.5, 5.0)] {
        let (p, n) = on(a, ZT + z);
        shell.push(starfish(cfg, p + n * 0.5, n, 2.2, a));
    }
    let du = (1.0 / 26.0f64).to_degrees();
    for (a, z) in [(67.5, 5.0), (-67.5, 4.6), (112.5, 6.0)] {
        shell.push(barnacles(cfg, &on, a + 3.0, ZT + z, du, 5, rng));
    }
    // nothing but the ring hangs below the top of the arcade
    &union(&shell) ^ &union(&[cyl(0.0, 0.0, ZT - SEAT, rp, SEAT, cfg.seg(160)), bx(-LIM, LIM, -LIM, LIM, ZT, ZT + 60.0)])
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
