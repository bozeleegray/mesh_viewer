//! Rain Cistern (#1556), 2x2. Pieces: tank, floor.
//!
//! A raised court that catches the rain: its flags fall 0.7 mm to a grate, and a stair leads up to it along the front. The floor
//! lifts off with the vaults under it; below lies the tank with four columns, on which rings mark the water level. Something lives
//! down there. It has bitten the bucket off the rope of the well and wears it.
use crate::geom::{rot, v, M3};
use crate::kits::capital::ripples;
use crate::kits::isle::*;
use crate::kits::isle_life::*;
use crate::kits::isle_yard::ashlar_box;
use crate::kits::place::Local;
use crate::kits::underdark::{filled, lathe};
use crate::kits::village::{bevel_plate, bx, chain, cyl, diff, hull, prism, rod, solid, union, G};
use crate::kits::village_arch::column;
use crate::rng::Rng;
use crate::sdf::{add, Field};
use crate::{Built, Cfg, Manifold, Result};

/// Outer faces of the block [x0, x1, y0, y1], the stair lies before it; inner faces of the tank.
const BLOCK: [f64; 4] = [-24.2, 24.2, -16.6, 24.2];
const TANK: [f64; 4] = [-20.8, 20.8, -13.2, 20.8];
/// How far the ledge for the floor stands back from the tank, and its height, on which the vaults spring.
const LEDGE: f64 = 1.5;
const SPRING: f64 = 17.0;
/// Rise of the vaults, court at the edges and at the grate, top of the curb round it.
const RISE: f64 = 4.2;
const COURT: f64 = 24.0;
const DRAIN: f64 = 23.3;
const CURB: f64 = 25.4;
/// Surface of the water in the tank, and the marks above it.
const WATER: f64 = 4.0;
const MARKS: [f64; 4] = [6.0, 8.0, 10.0, 12.0];
/// Rib between two bays of the vault.
const RIB: f64 = 2.4;
/// Middle of the well (in the rear right bay), radii of its shaft and of the kerb, height of the kerb.
const SHAFT: [f64; 2] = [3.3, 5.0];
const WELL: f64 = 6.5;
/// Stair: number of steps, x of the first riser and of the landing.
const STEPS: usize = 9;
const STAIR: [f64; 2] = [14.6, -16.6];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1556);
    filled(vec![("tank", tank(cfg, &mut rng)), ("floor", floor(cfg, &mut rng))])
}

/// Borders of the three bays between a and b, along one side.
fn bays(a: f64, b: f64) -> [f64; 4] {
    [0.0, 1.0, 2.0, 3.0].map(|i| a + (b - a) * i / 3.0)
}

/// Middle of a bay, i from the left and j from the front.
fn bay(i: usize, j: usize) -> [f64; 2] {
    let (x, y) = (bays(TANK[0], TANK[1]), bays(TANK[2], TANK[3]));
    [0.5 * (x[i] + x[i + 1]), 0.5 * (y[j] + y[j + 1])]
}

fn grown([x0, x1, y0, y1]: [f64; 4], d: f64, z0: f64, z1: f64) -> Manifold {
    bx(x0 - d, x1 + d, y0 - d, y1 + d, z0, z1)
}

fn tank(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let block = &grown(BLOCK, 0.0, 0.0, CURB) - &ashlar_box(cfg, BLOCK, false, 5, rng);
    let half = G - EDGE;
    let mut shell = vec![block, bevel_plate(-half, half, -half, half, YARD, 0.6)];
    // buttresses to the sides and to the rear
    for (a, w, u) in [(90.0, BLOCK[1], [-11.0, 2.6, 18.0]), (-90.0, BLOCK[1], [-18.0, -2.6, 11.0]), (180.0, BLOCK[3], [-16.0, 0.0, 16.0])] {
        shell.extend(u.map(|x| buttress(x, 3.4, 0.9, YARD - 0.2, 21.0).translate(0.0, -w, 0.0).rotate(0.0, 0.0, a)));
    }
    let landing = STAIR[1];
    let mut cuts = vec![
        grown(TANK, 0.0, WATER, SPRING + 1.0),
        grown(TANK, LEDGE, SPRING, CURB + 1.0),
        // from the landing over the curb
        bx(-23.2, landing - 0.6, -18.0, -14.0, COURT, CURB + 1.0),
        flagstones(cfg, [-half, half, -half, BLOCK[2]], YARD, rng, &[]),
    ];
    let [[x0, y0], [x1, y1]] = [bay(0, 0), bay(2, 2)];
    cuts.push(&ripples(cfg, 0.4, 4.6, WATER, 4.4, 34.0, None, &[]) ^ &bx(x0 - 6.4, x1 + 6.4, y0 - 5.0, y1 + 5.0, 0.0, 10.0));
    // courses of the tank
    let g = cfg.pick(0.35, 0.6);
    cuts.extend([8.2, 12.4].map(|z| grown(TANK, 0.35, z - 0.5 * g, z + 0.5 * g)));

    let mut out = vec![diff(&union(&shell), &cuts), gauge(cfg)];
    out.push(stair(cfg));
    out.push(basin(cfg));
    let (xs, ys) = (bays(TANK[0], TANK[1]), bays(TANK[2], TANK[3]));
    let r = cfg.pick(1.7, 1.8);
    for x in [xs[1], xs[2]] {
        for y in [ys[1], ys[2]] {
            let marks: Vec<Manifold> = MARKS
                .map(|z| {
                    let w = cfg.pick(0.4, 0.6);
                    &cyl(x, y, z - 0.5 * w, 4.0, w, cfg.seg(40)) - &cyl(x, y, z - 1.0, r - 0.3, 2.0, cfg.seg(40))
                })
                .into();
            out.push(diff(&column(cfg, x, y, WATER - 0.6, SPRING - 0.05, r, 1.1), &marks));
        }
    }
    out.push(tenant(cfg));
    union(&out)
}

/// The stair along the front wall, solid below, with its landing.
fn stair(cfg: &Cfg) -> Manifold {
    let [first, last] = STAIR;
    let (y0, y1) = (0.3 - G, BLOCK[2] + 0.2);
    let run = (first - last) / (STEPS - 1) as f64;
    let rise = (COURT - YARD) / STEPS as f64;
    let mut out = Vec::new();
    for i in 0..STEPS {
        let x = first - run * i as f64;
        let top = YARD + rise * (i + 1) as f64;
        let end = if i + 1 == STEPS { BLOCK[0] } else { x - run - 0.3 };
        out.push(bx(end, x, y0 + 0.5, y1, YARD - 0.2, top));
        // nosing
        out.push(hull(&[bx(end, x + 0.45, y0 + 0.2, y1, top - 0.6, top), bx(end, x, y0 + 0.5, y1, top - 1.2, top - 1.1)]));
    }
    // joints of the wall under the stair
    let g = cfg.pick(0.35, 0.6);
    let cuts: Vec<Manifold> = (1..5).map(|i| BED + COURSE * f64::from(i)).map(|z| bx(-30.0, 20.0, y0 - 1.0, y0 + 0.85, z - 0.5 * g, z + 0.5 * g)).collect();
    diff(&union(&out), &cuts)
}

/// Basin at the foot of the stair, filled from the tank by a sea beast.
fn basin(cfg: &Cfg) -> Manifold {
    let [x0, x1, y0, y1] = [16.6, 24.2, -24.6, BLOCK[2]];
    let hollow = bx(x0 + 1.4, x1 - 1.4, y0 + 1.4, y1, 7.2, 20.0);
    let rim = &bx(x0 - 0.4, x1 + 0.4, y0 - 0.4, y1 + 0.1, 8.2, 9.4) - &hollow;
    let body = &bx(x0, x1, y0, y1 + 0.1, YARD - 0.2, 8.4) - &hollow;
    let (x, y) = (0.5 * (x0 + x1), y1);
    let r = cfg.pick(0.55, 0.7);
    // the jet falls from the mouth into the water
    let jet = chain(&[v(x, y - 2.6, 16.1), v(x, y - 4.4, 15.6), v(x, y - 5.0, 12.0), v(x, y - 5.1, 7.0)], &[r, r, r, 1.4 * r], cfg.seg(16));
    let rings = &cyl(x, y - 5.1, 7.0, 1.7, 0.5, cfg.seg(28)) ^ &bx(x0 + 1.0, x1 - 1.0, y0 + 1.0, y1, 0.0, 20.0);
    union(&[body, rim, beast_spout(cfg).translate(x, y, 16.0), jet, rings])
}

/// Gauge on the rear wall of the tank: a strip with strokes at the heights of the rings, one more at each.
fn gauge(cfg: &Cfg) -> Manifold {
    let r = cfg.pick(0.3, 0.45);
    let y = TANK[3];
    let s = cfg.seg(12);
    let mut out = vec![bx(-0.6, 0.6, y - 0.6, y + 0.2, WATER - 0.2, 14.4)];
    for (i, z) in MARKS.into_iter().enumerate() {
        out.push(bx(-1.7, 1.7, y - 0.5, y + 0.2, z - 0.35, z + 0.35));
        out.extend((0..=i).map(|k| {
            let x = 2.8 + 1.25 * k as f64;
            rod(v(x, y - 0.1, z - 0.7), v(x, y - 0.1, z + 0.7), r, s)
        }));
    }
    union(&out)
}

/// The tenant of the tank: a small sea serpent whose back rises twice from the water, with the bucket on its head.
fn tenant(cfg: &Cfg) -> Manifold {
    let [cx, cy] = bay(1, 1);
    let k = Local::new(v(cx, cy, WATER), M3::ID, 1.0);
    let thin = cfg.pick(0.5, 0.65);
    let mut o = vec![
        // neck and two coils in the lane between the columns
        add(k.vine(&[[2.6, 1.4, -0.9], [2.0, 1.0, 1.6], [0.4, 0.4, 3.6], [-0.2, 0.0, 5.6]], &[1.75, 1.6, 1.3, 1.15]), 0.0),
        add(k.vine(&[[6.2, 1.6, -1.2], [7.6, 1.2, 1.4], [10.0, 0.4, 2.3], [12.4, -0.4, 1.4], [13.6, -0.8, -1.2]], &[1.5, 1.5, 1.5, 1.4, 1.3]), 0.0),
        add(k.vine(&[[-6.4, 0.6, -1.0], [-8.0, 0.2, 1.0], [-10.2, -0.4, 1.2], [-12.0, -1.0, -0.8]], &[1.0, 1.0, 0.95, 0.8]), 0.0),
        add(k.vine(&[[-13.4, -1.6, -0.6], [-14.4, -2.4, 1.0], [-14.0, -3.0, 2.6]], &[0.7, 0.65, thin]), 0.0),
        add(k.ell_r([-13.8, -3.1, 3.2], [1.3, thin, 1.0], rot(0.0, 30.0, 20.0)), 0.2),
    ];
    // rings on the water where the back goes under: keep every part rooted
    for (x, y) in [(2.6, 1.4), (6.2, 1.6), (13.6, -0.8), (-6.4, 0.6), (-12.0, -1.0), (-13.4, -1.6)] {
        o.push(add(k.ell([x, y, -0.2], [2.3, 2.1, 0.55]), 0.3));
    }
    // fins along the back
    for (x, y, z, h) in [(8.4, 0.95, 3.1, 1.5), (10.2, 0.35, 3.6, 1.7), (11.8, -0.2, 3.1, 1.4), (-8.6, 0.05, 1.9, 1.1), (-10.2, -0.4, 2.1, 1.2)] {
        o.push(add(k.cone([x, y, z - 0.5], [x + 0.5, y, z + h - 0.6], 0.75, thin), 0.15));
    }
    // head, turned to whoever looks in from the front
    let h = Local::new(k.p(-0.3, -0.5, 6.4), rot(-4.0, 0.0, -12.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.6, 1.7, 1.35]), 0.35));
    o.push(add(h.ell([0.0, -2.0, -0.45], [1.15, 1.7, 0.8]), 0.3));
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.95 * s, -1.2, 0.35], cfg.pick(0.5, 0.6)), 0.05));
        o.push(add(h.sphere([0.45 * s, -3.4, 0.0], 0.35), 0.1));
        o.push(add(h.cone([1.3 * s, 0.4, -0.2], [2.7 * s, 1.0, 0.5], 0.7, thin), 0.15));
    }
    let beast = solid(Field::from_ops(&o, cfg.vox(0.11), 0.6));
    // the bucket upside down, its bail under the chin like the strap of a helmet
    let hat = bucket(cfg).rotate(180.0, 0.0, 0.0).rotate(-8.0, 12.0, -12.0).scale(0.95, 0.95, 0.95);
    let p = h.p(0.1, 0.35, 4.5);
    let pad = cyl(0.0, 0.0, -3.6, 1.7, 2.9, cfg.seg(24)).rotate(-8.0, 12.0, -12.0);
    &(&beast + &(&hat + &pad).translate(p[0], p[1], p[2])) ^ &bx(-30.0, 30.0, -30.0, 30.0, WATER - 1.0, 40.0)
}

/// The court with the vaults under it, the grate and the well.
fn floor(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let d = LEDGE - 0.3;
    let bottom = SPRING + 0.05;
    let slab = grown(TANK, d, bottom, COURT);
    let (xs, ys) = (bays(TANK[0], TANK[1]), bays(TANK[2], TANK[3]));
    let mut cuts = Vec::new();
    for i in 0..3 {
        for j in 0..3 {
            let half = [0.5 * (xs[i + 1] - xs[i] - RIB), 0.5 * (ys[j + 1] - ys[j] - RIB)];
            let [x, y] = bay(i, j);
            let level = |q: f64, z: f64| bx(x - half[0] + q, x + half[0] - q, y - half[1] + q, y + half[1] - q, z, z + 0.01);
            cuts.push(hull(&[level(-0.1, bottom - 0.1), level(RISE, bottom + RISE)]));
        }
    }
    let ([gx, gy], [wx, wy]) = (bay(1, 1), bay(2, 2));
    // the fall to the grate, and the joints in it 0.35 mm lower
    let edge = |z: f64| grown(TANK, d - 1.2, z, z + 0.01);
    let fall = |dz: f64| hull(&[edge(COURT + 0.02 + dz), edge(COURT + 3.0), cyl(gx, gy, DRAIN + dz, 4.6, 0.01, cfg.seg(48))]);
    let g = cfg.pick(0.35, 0.55);
    let mut lines = Vec::new();
    for q in [7.8, 11.6, 15.4, 19.2f64] {
        // squares round the grate
        let square = |a: f64| bx(gx - a, gx + a, gy - 0.86 * a, gy + 0.86 * a, 20.0, 30.0);
        lines.push(&square(q + 0.5 * g) - &square(q - 0.5 * g));
        let n = (q / 1.9) as usize;
        for k in 0..n {
            let a = 360.0 * (k as f64 + rng.uniform(0.3, 0.7)) / n as f64;
            lines.push(bx(q - 3.2, q, -0.5 * g, 0.5 * g, 20.0, 30.0).rotate(0.0, 0.0, a).translate(gx, gy, 0.0));
        }
    }
    let clear = [cyl(gx, gy, 0.0, 5.4, 60.0, cfg.seg(48)), cyl(wx, wy, 0.0, SHAFT[1] + 0.6, 60.0, cfg.seg(48))];
    let paved = &grown(TANK, d - 1.8, 0.0, 60.0) - &union(&clear);
    cuts.push(fall(0.0));
    cuts.push(&(&fall(-0.35) ^ &union(&lines)) ^ &paved);
    let mut body = diff(&slab, &cuts);
    // kerb of the well and frame of the grate, then their holes
    body = union(&[
        body,
        lathe(cfg, &[[0.0, 21.6], [SHAFT[1], 21.6], [SHAFT[1], COURT + WELL - 1.2], [SHAFT[1] + 0.5, COURT + WELL - 0.7], [SHAFT[1] + 0.5, COURT + WELL], [0.0, COURT + WELL]], wx, wy, 0.0, 64),
        cyl(gx, gy, 21.6, 4.5, DRAIN + 0.35 - 21.6, cfg.seg(56)),
    ]);
    let mut holes = vec![cyl(wx, wy, 0.0, SHAFT[0], 60.0, cfg.seg(56)), cyl(gx, gy, 0.0, 3.4, 60.0, cfg.seg(56))];
    for i in 1..3 {
        let z = COURT + 2.1 * f64::from(i);
        holes.push(&cyl(wx, wy, z - 0.5 * g, 8.0, g, cfg.seg(64)) - &cyl(wx, wy, z - 1.0, SHAFT[1] - 0.35, 2.0, cfg.seg(64)));
    }
    let mut out = vec![diff(&body, &holes)];
    let w = cfg.pick(0.5, 0.6);
    let bars = union(&[-2.1, 0.0, 2.1].map(|q| &bx(gx + q - w, gx + q + w, gy - 3.8, gy + 3.8, 21.8, DRAIN + 0.2) + &bx(gx - 3.8, gx + 3.8, gy + q - w, gy + q + w, 21.8, DRAIN + 0.2)));
    out.push(&bars ^ &cyl(gx, gy, 0.0, 3.8, 60.0, cfg.seg(40)));
    out.push(well_head(cfg).translate(wx, wy, COURT + WELL));
    // a new bucket stands ready beside the well
    out.push(bucket(cfg).rotate(0.0, 0.0, 50.0).translate(wx - 8.6, wy + 2.6, COURT - 0.6));
    union(&out)
}

/// What stands on the kerb of the well, from the kerb up: posts, a beam with a small roof, the winch, and the rope with its bitten end.
fn well_head(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let r = cfg.pick(0.5, 0.65);
    let q = 4.3;
    let mut out = Vec::new();
    for x in [-q, q] {
        out.push(bx(x - 0.8, x + 0.8, -1.0, 1.0, -0.3, 14.0));
        out.push(hull(&[bx(x - 0.8, x + 0.8, -1.8, 1.8, -0.3, 0.6), bx(x - 0.8, x + 0.8, -1.0, 1.0, 1.4, 1.5)]));
    }
    // roof of boards on the posts, both slopes at 45 degrees
    let roof = |a: f64, z: f64| [[-a, z], [0.0, z + a], [a, z]];
    let boards = &prism(&roof(4.4, 12.0), -6.0, 6.0) - &prism(&roof(3.0, 11.8), -7.0, 7.0);
    out.push(boards);
    out.extend([-q, q].map(|x| &bx(x - 0.8, x + 0.8, -3.0, 3.0, 11.9, 15.4) ^ &prism(&roof(4.0, 12.0), -6.0, 6.0)));
    if !cfg.fdm {
        // laps of the boards
        for side in [-1.0, 1.0] {
            out.extend([1.4, 2.8].map(|a| bx(-6.1, 6.1, side * a - 0.35, side * a + 0.35, 16.4 - a - 0.5, 16.4 - a + 0.45)));
        }
    }
    out.push(winch(cfg, 2.2, 5.6).translate(0.0, 0.0, 7.4));
    // the rope hangs from the drum; its strands stand apart where it was bitten through
    let end = v(0.5, -1.6, 1.6);
    out.push(rod(v(0.5, -1.35, 7.4), end, r, s));
    out.extend([-1.0, 0.0, 1.0].map(|a: f64| rod(end + v(0.0, 0.0, 0.3), end + v(0.9 * a, -0.3 * a.abs(), -1.3), 0.7 * r + cfg.pick(0.0, 0.05), s)));
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bodies(m: &Manifold) -> usize {
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// The tenant is rooted in the water, keeps clear of the columns, and its bucket stays under the vault.
    #[test]
    fn tenant_fits() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let water = grown(TANK, 0.0, 1.0, WATER);
            let m = &tenant(cfg) + &water;
            assert_eq!(bodies(&m), 1, "fdm {fdm}");
            let b = crate::kits::village::bounds(&m);
            assert!(b[5] < SPRING - 0.5, "{b:.2?}");
            let xs = bays(TANK[0], TANK[1]);
            for x in [xs[1], xs[2]] {
                for y in bays(TANK[2], TANK[3]).into_iter().skip(1).take(2) {
                    assert!((&tenant(cfg) ^ &cyl(x, y, WATER + 0.6, 2.3, 20.0, 32)).is_empty(), "{x} {y}, fdm {fdm}");
                }
            }
        }
    }

    #[test]
    fn fittings_are_whole() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            for (name, m) in [("stair", stair(cfg)), ("basin", basin(cfg)), ("gauge", &gauge(cfg) + &bx(-10.0, 10.0, TANK[3], 22.0, 0.0, 16.0)), ("well head", &well_head(cfg) + &bx(-5.5, 5.5, -2.0, 2.0, -1.0, 0.0))] {
                assert_eq!(bodies(&m), 1, "{name}, fdm {fdm}");
            }
        }
    }

    /// Each piece is one body, and no piece cuts into another.
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        for fdm in [false, true] {
            check_pieces(build(&Cfg { draft: true, fdm, ..Cfg::default() }).unwrap());
        }
    }
}
