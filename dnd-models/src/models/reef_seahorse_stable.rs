//! Sea-Horse Stable (#1577), 3x2. Pieces: stable, roof.
//!
//! Walls of living coral stand round three sides; between the stalls on the left and the right a bay 51 mm wide stays free for a
//! mount on a 50 mm base. In each stall a coiled post waits for the tail of a sea horse. The roof of shell shingles lifts off.
use crate::geom::{basis, linspace, v, M3, UP, V3};
use crate::kits::fey::Round;
use crate::kits::reef_growth::*;
use crate::kits::ruin_props::plan;
use crate::kits::underdark::{ball, basket, filled, polar};
use crate::kits::village::{at, bx, chain, cyl_y, diff, place, prism_on, torus, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const HX: f64 = 37.9;
const HY: f64 = 25.2;
/// Outline of the walls: middle, half sizes and squareness.
const MID: [f64; 2] = [0.0, 0.2];
const HALF: [f64; 2] = [35.6, 23.4];
const N: f64 = 6.0;
const WALL: f64 = 2.8;
/// Front end of the side walls and top of all walls.
const FRONT: f64 = -17.2;
const ZT: f64 = 33.0;
/// Roof: half its span, its rise, its front and rear edge.
const ROOF: [f64; 4] = [36.4, 21.0, -21.4, 24.6];
/// Round windows in the rear wall: x and height, radius.
const WINDOW: [f64; 3] = [14.0, 21.0, 4.2];
/// Posts for the tails: x, and y of the front and rear one.
const COIL: [f64; 3] = [28.8, -8.0, 11.6];
/// Inner face of the side walls.
const INNER: f64 = HALF[0] - WALL;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1577);
    let stable = stable(cfg, &mut rng);
    filled(vec![("stable", stable), ("roof", roof(cfg, &mut rng))])
}

/// The outline of the walls, `inset` mm inside, between two heights.
fn outline(inset: f64, z0: f64, z1: f64) -> Manifold {
    let half = HALF.map(|h| h - inset);
    let pts: Vec<[f64; 2]> = (0..180).map(|k| polar(MID[0], MID[1], squarish(half, N, 2.0 * f64::from(k)), 2.0 * f64::from(k))).collect();
    plan(&pts, z0, z1)
}

fn stable(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let g = GROUND;
    // a little inside the outline, so that everything reaches the lumpy wall
    let on = |a: f64, z: f64| {
        let (p, n) = on_squarish(MID, HALF, N, a, z);
        (p - n * 0.4, n)
    };
    let mut grown = vec![squarish_column(cfg, MID, HALF, N, [1.0, ZT], 0.3, 1577)];
    // growth outside: angles on the left, the rear and the right wall
    let du = 2.0;
    for (a, z) in [(76.0, 30.0), (96.0, 31.0), (118.0, 30.0), (-80.0, 31.0), (-104.0, 30.0), (-120.0, 24.0), (150.0, 31.0), (180.0, 31.0), (-152.0, 30.0)] {
        grown.push(climbing(cfg, &on, a, [1.6, z], du, cfg.pick(1.15, 1.3), rng));
    }
    for (a, z, n) in [(86.0, 8.0, 7), (108.0, 22.0, 6), (-92.0, 24.0, 7), (-112.0, 9.0, 6), (164.0, 10.0, 7), (-166.0, 26.0, 6)] {
        grown.push(barnacles(cfg, &on, a, z, du, n, rng));
    }
    for (a, z, r) in [(82.0, 21.0, 2.7), (-86.0, 14.0, 2.6), (-172.0, 12.0, 2.6), (128.0, 14.0, 2.4)] {
        let (p, n) = on(a, z);
        grown.push(starfish(cfg, p, n, r, 0.3 * a));
    }
    // rings of coral round the windows, outside and inside
    let [wx, wz, wr] = WINDOW;
    let (rear, inside) = (MID[1] + HALF[1], MID[1] + HALF[1] - WALL);
    let mut cuts = Vec::new();
    let mut fit = Vec::new();
    let r1 = cfg.pick(0.85, 1.0);
    for x in [-wx, wx] {
        let ring = torus(wr + 0.6 * r1, r1, 14, cfg.seg(48)).rotate(90.0, 0.0, 0.0);
        grown.push(ring.translate(x, rear - 0.5, wz));
        fit.push(ring.translate(x, inside + 0.4, wz));
        cuts.push(cyl_y(x, wz, wr, 0.0, 40.0, cfg.seg(48)));
    }
    cuts.push(squarish_column(cfg, MID, HALF.map(|h| h - WALL), N, [g - 0.6, ZT - 3.0], 0.0, 1578));
    cuts.push(outline(WALL, ZT - 3.5, ZT + 1.0));
    // the front is open
    cuts.push(bx(-HX, HX, -40.0, FRONT, 0.0, ZT + 1.0));
    let walls = &diff(&union(&grown), &cuts) ^ &bx(-HX, HX, -HY, HY, 0.5, ZT);

    let mut out = vec![seabed(cfg, [HX, HY], &[[0.0, -2.0, 24.0], [29.0, 11.0, 9.0], [-29.0, 11.0, 9.0], [29.0, -8.0, 8.0], [-29.0, -8.0, 8.0]], 1577), walls];
    for side in [-1.0, 1.0] {
        // the walls end in columns
        let c = Round { x: side * 32.6, y: FRONT, prof: vec![[1.0, 4.0], [6.0, 3.5], [26.0, 3.1], [ZT - 1.5, 3.8], [ZT, 3.6]] };
        out.push(brain_column(cfg, &c, 1.0, ZT, 0.4, 80));
        let (p, n) = c.on(0.0, 24.0);
        out.push(pearl_lamp(cfg, p, n));
        out.push(climbing(cfg, &|a, z| c.on(a, z), side * 58.0, [1.6, 30.0], 17.0, cfg.pick(1.0, 1.15), rng));
        fit.push(stalls(cfg, side, rng));
    }
    fit.extend(rear_wall(cfg, inside));
    // what hangs on the walls does not reach through them
    out.push(&union(&fit) ^ &outline(1.3, g - 0.5, ZT - 3.6));
    // the garden in front
    for [x, y, r] in [[-35.0, -22.6, 1.9], [35.2, -22.4, 2.0], [-28.0, -23.0, 1.6]] {
        out.push(anemone(cfg, x, y, g, r, rng));
    }
    for [x, y] in [[-31.6, -22.6], [31.4, -22.8], [27.4, -23.2]] {
        out.push(sea_grass(cfg, x, y, g, rng.uniform(4.5, 7.0), 6, rng));
    }
    &union(&out) ^ &bx(-HX, HX, -HY, HY, 0.0, 60.0)
}

/// Two stalls along one side wall: a partition, two coiled posts, feed baskets on ledges, and tack on the wall.
fn stalls(cfg: &Cfg, side: f64, rng: &mut Rng) -> Manifold {
    let g = GROUND;
    let s = cfg.seg(16);
    let mut out = Vec::new();
    out.push(squarish_column(cfg, [29.8, 2.0], [4.0, 1.5], 4.0, [1.0, 14.0], 0.2, 83));
    out.push(brain_ball(cfg, v(28.2, 2.0, 14.0), 2.1, 84));
    out.push(barnacles(cfg, &|u, z| (v(26.2, 2.0 + u, z), v(-1.0, 0.0, 0.0)), 0.0, 7.0, 1.0, 4, rng));
    let r = cfg.pick(0.75, 0.9);
    for y in [COIL[1], COIL[2]] {
        let x = COIL[0];
        out.push(chain(&[v(x, y, g - 0.4), v(x, y, g + 17.0)], &[1.7, 1.35], s));
        out.push(ball(cfg, x, y, g, 2.8, [1.0, 1.0, 0.5], 24));
        out.push(ball(cfg, x, y, g + 18.0, 1.9, [1.0; 3], 20));
        // the coil: three turns that rise steeply
        let coil: Vec<V3> = linspace(0.0, 1.0, 40)
            .map(|t| {
                let [a, b] = polar(x, y, 2.05 - 0.2 * t, 1080.0 * t);
                v(a, b, g + 2.6 + 12.8 * t)
            })
            .collect();
        out.push(chain(&coil, &[r], cfg.seg(10)));
    }
    // feed
    for (y, h) in [(17.0, 3.6), (-13.0, 3.4)] {
        out.push(perch(cfg, v(INNER + 0.4, y, 13.0), 4.8));
        out.push(basket(cfg, INNER - 2.2, y, 13.0, 2.0, h, None));
    }
    // a saddle of shell over a peg, with its girth
    let w = INNER;
    let cord = cfg.pick(0.5, 0.65);
    let peg = |y: f64, z: f64| chain(&[v(w + 0.8, y, z - 0.6), v(w - 2.4, y, z + 0.6)], &[cfg.pick(0.8, 0.9)], s);
    out.push(scallop(cfg, v(w, 11.6, 21.0), v(-1.0, 0.0, 0.0), 2.7, 0.0));
    out.push(peg(11.6, 25.0));
    for d in [-1.0, 1.0] {
        out.push(chain(&[v(w - 0.7, 11.6, 25.4), v(w - 0.5, 11.6 + 3.2 * d, 21.5), v(w - 0.4, 11.6 + 2.6 * d, 16.0), v(w - 0.4, 11.6 + 0.4 * d, 14.4)], &[cord], 12));
    }
    // a bridle with a ring
    out.push(peg(-6.0, 26.0));
    out.push(at(&torus(2.0, cord, 12, cfg.seg(32)).rotate(0.0, 90.0, 0.0), v(w - 0.4, -6.0, 24.4)));
    for d in [-1.0, 1.0] {
        out.push(chain(&[v(w - 0.4, -6.0 + 1.6 * d, 23.2), v(w - 0.3, -6.0 + 2.8 * d, 19.0), v(w - 0.4, -6.0 + 1.2 * d, 16.2)], &[cord], 12));
    }
    out.push(at(&torus(1.3, cord, 12, cfg.seg(28)).rotate(0.0, 90.0, 0.0), v(w - 0.4, -6.0, 15.4)));
    // a coil of rope of kelp
    out.push(peg(2.4, 24.0));
    for k in 0..3 {
        out.push(at(&torus(2.4 - 0.15 * f64::from(k), cord, 12, cfg.seg(32)).rotate(0.0, 90.0, 0.0), v(w - 0.3 - 0.8 * cord * f64::from(k), 2.4, 22.0)));
    }
    let m = union(&out);
    if side < 0.0 { m.mirror([1.0, 0.0, 0.0]) } else { m }
}

/// On the rear wall: a trident and a goad on pegs, a scallop as the sign of the stable.
fn rear_wall(cfg: &Cfg, y: f64) -> Vec<Manifold> {
    let s = cfg.seg(16);
    let back = v(0.0, -1.0, 0.0);
    let w = y;
    let mut out = vec![scallop(cfg, v(0.0, w, 24.0), back, 3.4, 0.0)];
    out.push(trident(cfg, v(-5.8, w - 0.6, 4.0), v(-5.8, w - 0.6, 29.0), v(1.0, 0.0, 0.0)));
    out.push(chain(&[v(5.8, w - 0.5, 4.0), v(5.8, w - 0.5, 25.0), v(5.0, w - 0.5, 27.4), v(3.8, w - 0.5, 26.4)], &[cfg.pick(0.75, 0.9)], s));
    for x in [-5.8, 5.8] {
        for z in [10.0, 19.0] {
            out.push(chain(&[v(x - 1.4, w + 0.4, z - 1.0), v(x, w - 1.3, z), v(x + 1.4, w + 0.4, z - 1.0)], &[cfg.pick(0.6, 0.7)], 12));
        }
    }
    out.push(starfish(cfg, v(0.0, w, 14.0), back, 2.4, 10.0));
    out
}

/// The outer line of the roof: point and outward normal at x, at the height of the roof over the walls.
fn slope(x: f64) -> (V3, V3) {
    let [w, h, ..] = ROOF;
    let z = |x: f64| ZT + h * (1.0 - (x.abs() / w).powf(2.2));
    let d = (z(x + 0.1) - z(x - 0.1)) / 0.2;
    (v(x, 0.0, z(x)), v(-d, 0.0, 1.0).unit())
}

/// Vault of shell shingles with a gable at the rear. It prints standing on the gable.
fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [w, h, y0, y1] = ROOF;
    // (a, b, e) = (x, z, -y)
    let frame = M3([v(1.0, 0.0, 0.0), UP, v(0.0, -1.0, 0.0)]);
    let arch = |t: f64, y0: f64, y1: f64| {
        let (w, h) = (w - 1.2 * t, h - t);
        let pts: Vec<[f64; 2]> = linspace(-w, w, 61).map(|x| [x, ZT + h * (1.0 - (x.abs() / w).powf(2.2))]).collect();
        prism_on(&pts, -y1, -y0, frame, V3::splat(0.0))
    };
    let whole = arch(0.0, y0, y1);
    let mut out = vec![diff(&whole, &[arch(2.5, y0 - 1.0, y1 - 2.4)])];
    // sill on the walls, with a tie across the front, and the lip inside them
    let lip = WALL + 0.3;
    out.push(&diff(&outline(-1.5, ZT, ZT + 2.0), &[outline(lip + 2.0, ZT - 1.0, ZT + 3.0)]) ^ &whole);
    // ribs of driftwood under the vault
    for y in [-8.0, 7.0] {
        out.push(diff(&arch(2.0, y - 0.9, y + 0.9), &[arch(4.0, y - 2.0, y + 2.0)]));
    }
    // shingles: rows that overlap down the slope, each shell with its hinge uphill
    let o = V3::splat(0.0);
    let r = 3.2;
    let shell = scallop(cfg, o, UP, r, 180.0);
    let mut x = w - 1.2;
    let mut row = 0;
    while x > 1.4 {
        let (p, n) = slope(x);
        let up = v(-n[2], 0.0, n[0]);
        let count = 10 - row % 2;
        for side in [-1.0, 1.0] {
            let flip = |q: V3| v(side * q[0], q[1], q[2]);
            for k in 0..count {
                let y = y0 + 1.6 + (y1 - y0 - 3.2) * (f64::from(k) + 0.5 * f64::from(row % 2)) / 9.0;
                let q = flip(p) + v(0.0, y, rng.uniform(-0.1, 0.1));
                out.push(place(&shell, basis(flip((n + up * 0.14).unit()), flip(up)), q));
            }
        }
        // the next row lies 4.4 mm up the slope
        x -= 4.4 * n[2];
        row += 1;
    }
    // the ridge: a backbone, and ribs of a whale along both edges
    let top = ZT + h;
    for k in 0..12 {
        let y = y0 + 2.0 + (y1 - y0 - 4.0) * f64::from(k) / 11.0;
        out.push(ball(cfg, 0.0, y, top + 0.4, 1.9, [1.15, 1.2, 1.0], 20));
        out.push(chain(&[v(0.0, y, top + 0.8), v(0.0, y + 0.9, top + 3.6)], &[1.2, cfg.pick(0.6, 0.7)], 14));
    }
    for y in [y0 + 1.3, y1 - 1.3] {
        let line: Vec<V3> = linspace(-w + 0.6, w - 0.6, 41).map(|x| slope(x).0 + v(0.0, y, 0.0)).collect();
        out.push(chain(&line, &[1.25], cfg.seg(16)));
    }
    // the gable: a round opening, scallops and barnacles
    let c = ZT + 9.6;
    let r1 = cfg.pick(0.85, 1.0);
    out.push(at(&torus(4.2 + 0.6 * r1, r1, 14, cfg.seg(48)).rotate(90.0, 0.0, 0.0), v(0.0, y1 - 0.5, c)));
    for x in [-13.0, 13.0] {
        out.push(scallop(cfg, v(x, y1 - 0.1, ZT + 7.4), v(0.0, 1.0, 0.0), 2.6, 0.0));
    }
    let gable = |u: f64, z: f64| (v(u, y1, z), v(0.0, 1.0, 0.0));
    out.push(barnacles(cfg, &gable, -22.0, ZT + 5.0, 1.0, 6, rng));
    out.push(barnacles(cfg, &gable, 21.0, ZT + 6.0, 1.0, 5, rng));
    let body = &union(&out) ^ &bx(-HX, HX, -HY, 25.0, ZT, ZT + 40.0);
    let ring = &diff(&outline(lip, ZT - 2.6, ZT + 0.5), &[outline(lip + 2.0, ZT - 4.0, ZT + 2.0)]) ^ &bx(-HX, HX, FRONT + 5.0, HY, ZT - 2.6, ZT + 0.5);
    diff(&union(&[body, ring]), &[cyl_y(0.0, c, 4.2, y1 - 8.0, 40.0, cfg.seg(48))])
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
