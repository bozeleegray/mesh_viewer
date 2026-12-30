//! Kelp Farm (#1573), 3x2. Pieces: farm, roof.
//!
//! Three rows of kelp, two of them tall, climb trellises of driftwood; the aisles between them are 25.5 mm wide. The store hut has
//! walls of driftwood logs, and an overturned boat is its lift-off roof. Its door looks to the second aisle.
use crate::geom::{linspace, v, UP, V3};
use crate::kits::forest::{lancet, lancet_prism};
use crate::kits::jungle::leaf;
use crate::kits::reef_growth::*;
use crate::kits::underdark::{ball, basket, filled};
use crate::kits::village::{at, bx, chain, cyl, diff, hull, hull_points, jar, rod, sphere, union};
use crate::kits::war::log;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const HX: f64 = 37.9;
const HY: f64 = 25.2;
/// Rows of kelp: x, ends in y, height of the trellis.
const ROWS: [[f64; 4]; 3] = [[-36.2, -23.6, 23.6, 38.0], [-7.6, -23.6, 23.6, 22.0], [21.0, -23.6, -0.4, 38.0]];
/// Hut: middle, half its size, radius of its corners, floor and top of the walls.
const HUT: [f64; 2] = [28.9, 13.9];
const HALF: f64 = 8.6;
const CORNER: f64 = 5.0;
const FZ: f64 = 2.6;
const ZT: f64 = 36.4;
/// Clear width and height of the door.
const DOOR: [f64; 2] = [10.0, 30.2];
/// Boat: half its length, half its width and its height.
const BOAT: [f64; 3] = [10.9, 8.4, 10.0];
/// Depth of the plug under the boat.
const PLUG: f64 = 2.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1573);
    let rng = &mut rng;
    let keep = [[-22.0, -10.0, 12.0], [-22.0, 10.0, 12.0], [6.6, -10.0, 12.0], [6.6, 10.0, 12.0], [HUT[0], HUT[1], 10.5]];
    let mut out = vec![seabed(cfg, [HX, HY], &keep, 1573)];
    for r in ROWS {
        out.push(row(cfg, r, rng));
    }
    out.push(hut(cfg, rng));
    out.extend(yard(cfg, rng));
    let farm = &union(&out) ^ &bx(-HX, HX, -HY, HY, 0.0, 80.0);
    filled(vec![("farm", farm), ("roof", roof(cfg, rng))])
}

/// One row: a trellis of posts and two bars along Y, with stems that wind up to the upper bar and lean on both.
fn row(cfg: &Cfg, [x, y0, y1, h]: [f64; 4], rng: &mut Rng) -> Manifold {
    let g = GROUND;
    let s = cfg.seg(16);
    let r = cfg.pick(0.95, 1.05);
    let out_of = v(1.0, 0.0, 0.0);
    let bars = [g + 0.48 * h, g + h - 1.2];
    let mut out = Vec::new();
    let posts: Vec<f64> = if y1 - y0 > 30.0 { vec![y0, 0.5 * (y0 + y1), y1] } else { vec![y0, y1] };
    for &y in &posts {
        out.push(chain(&[v(x, y, g - 0.5), v(x + 0.15, y, 0.5 * h), v(x, y, g + h)], &[1.15 * r, 1.05 * r, r], s));
        for z in bars {
            // lashing
            out.push(at(&crate::kits::village::torus(r + 0.1, cfg.pick(0.5, 0.65), 12, s), v(x, y, z)));
            // knee braces along the row
            for d in [-1.0, 1.0] {
                let q = y + 3.4 * d;
                if q > y0 && q < y1 {
                    out.push(rod(v(x, y, z - 3.6), v(x, q, z), 0.85 * r, 14));
                }
            }
        }
    }
    for z in bars {
        out.push(rod(v(x, y0 - 0.8, z), v(x, y1 + 0.8, z), 0.9 * r, s));
    }
    // stems between the posts
    for w in posts.windows(2) {
        let n = ((w[1] - w[0]) / 4.7).round() as usize - 1;
        for i in 1..=n {
            let y = w[0] + (w[1] - w[0]) * i as f64 / (n + 1) as f64;
            let phase = rng.uniform(0.0, 2.0 * PI);
            let k = ((bars[1] - g) / 6.0).ceil() as usize + 1;
            let pts: Vec<V3> = linspace(g - 0.2, bars[1], k)
                .map(|z| v(x, y + 0.75 * ((0.3 * z + phase).sin() - phase.sin()).clamp(-1.0, 1.0), z))
                .collect();
            out.push(ball(cfg, x, y, g - 0.1, 1.45, [1.0, 1.5, 0.6], 16));
            out.push(kelp(cfg, &pts, out_of, 4.2));
            // gas bladders on the stem
            for p in pts.iter().skip(1).step_by(2) {
                out.push(at(&sphere(cfg.pick(0.95, 1.1), cfg.seg(16)), *p + v(0.0, 0.7, 0.4)));
            }
            // crown over the bar
            let top = pts[k - 1];
            for d in [-0.45, 0.45] {
                out.push(leaf(cfg, top + v(0.0, d, 1.2), out_of, v(0.0, d, 1.0), 4.6 * rng.uniform(0.9, 1.1), 2.0));
            }
        }
    }
    union(&out)
}

/// The block of the hut, `inset` mm inside its outer face.
fn block(cfg: &Cfg, inset: f64, z0: f64, z1: f64) -> Manifold {
    let r = (CORNER - inset).max(1.2);
    let q = HALF - inset - r;
    let corner = |a: f64, b: f64| cyl(HUT[0] + a, HUT[1] + b, z0, r, z1 - z0, cfg.seg(48));
    hull(&[corner(q, q), corner(-q, q), corner(q, -q), corner(-q, -q)])
}

/// Middles of the logs, about 2 mm apart round the hut.
fn stakes() -> Vec<[f64; 2]> {
    let (q, r) = (HALF - CORNER, CORNER - 1.5);
    let mut path: Vec<[f64; 2]> = Vec::new();
    for (k, [a, b]) in [[q, q], [-q, q], [-q, -q], [q, -q]].into_iter().enumerate() {
        for t in linspace(0.0, 90.0, 24) {
            let (s, c) = (t + 90.0 * k as f64).to_radians().sin_cos();
            path.push([HUT[0] + a + r * c, HUT[1] + b + r * s]);
        }
    }
    path.push(path[0]);
    let step = |w: &[[f64; 2]]| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
    let len: f64 = path.windows(2).map(step).sum();
    let n = (len / 2.0).round() as usize;
    let mut out = Vec::new();
    let mut done = 0.0;
    for w in path.windows(2) {
        let l = step(w);
        while out.len() < n && (out.len() as f64) * len / n as f64 <= done + l {
            let t = (out.len() as f64 * len / n as f64 - done) / l;
            out.push([w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t]);
        }
        done += l;
    }
    out
}

fn hut(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [cx, cy] = HUT;
    let mut wall = vec![diff(&block(cfg, 0.6, 0.5, ZT), &[block(cfg, 2.5, 0.0, ZT + 1.0)])];
    for [x, y] in stakes() {
        wall.push(log(cfg, v(x, y, 0.5), v(x, y, ZT + 1.0), 1.5, rng));
    }
    // the door to -X with a frame of driftwood
    let west = |m: Manifold| m.rotate(0.0, 0.0, -90.0).translate(cx, cy, 0.0);
    let r = cfg.pick(1.0, 1.1);
    let edge: Vec<V3> = lancet(DOOR[0], DOOR[1], FZ, 9)[1..]
        .iter()
        .chain(&[[-0.5 * DOOR[0], FZ]])
        .map(|p| {
            let q = 2.0 * p[0] / DOOR[0];
            v(p[0] + 0.7 * r * q, -HALF + 0.3, p[1] + 0.8 * r * (1.0 - q.abs()))
        })
        .collect();
    wall.push(west(chain(&edge, &[r], cfg.seg(14))));
    let wall = &union(&wall) ^ &bx(cx - 12.0, cx + 12.0, -HY, HY, 0.5, ZT);
    let cuts = [
        west(lancet_prism(DOOR[0], DOOR[1], FZ, -12.0, -4.0)),
        // the seat of the plug, smooth
        block(cfg, 3.0, ZT - PLUG - 0.4, ZT + 1.0),
    ];
    let shell = diff(&wall, &cuts);
    let mut out = vec![shell, block(cfg, 1.0, 0.5, FZ)];
    out.extend(stores(cfg));
    // barnacles and a starfish on the logs in front
    let front = |u: f64, z: f64| (v(cx + u, cy - HALF + 0.3, z), v(0.0, -1.0, 0.0));
    out.push(barnacles(cfg, &front, -1.6, 6.0, 1.0, 7, rng));
    out.push(barnacles(cfg, &front, 2.0, 27.0, 1.0, 5, rng));
    out.push(starfish(cfg, front(0.6, 17.0).0, v(0.0, -1.0, 0.0), 2.7, 8.0));
    union(&out)
}

/// In the hut: two baskets, a shelf with jars, and blades of kelp that dry on the walls.
fn stores(cfg: &Cfg) -> Vec<Manifold> {
    let [cx, cy] = HUT;
    let e = cx + HALF - 2.6;
    let mut out = Vec::new();
    out.push(basket(cfg, cx + 3.0, cy + 3.0, FZ, 2.2, 5.0, None));
    out.push(basket(cfg, cx + 3.2, cy - 2.6, FZ, 2.0, 4.0, None));
    let shelf = [bx(e - 3.2, e, cy - 4.2, cy + 4.2, 15.0, 16.2), bx(e - 0.2, e, cy - 4.2, cy + 4.2, 11.6, 11.8)];
    out.push(hull(&shelf));
    for (k, y) in [-2.9, 0.0, 2.9].into_iter().enumerate() {
        out.push(jar(cfg, e - 1.5, cy + y, 16.2, 1.25, 3.4 + 0.5 * (k % 2) as f64, false));
    }
    for s in [-1.0, 1.0] {
        let y = cy + s * (HALF - 2.9);
        for (i, dx) in [-2.6, 0.4].into_iter().enumerate() {
            let pts: Vec<V3> = linspace(30.0, 9.0 + 2.0 * i as f64, 7).enumerate().map(|(k, z)| v(cx + dx + if k % 2 == 0 { 0.35 } else { -0.35 }, y, z)).collect();
            out.push(blade(cfg, &pts, v(1.0, 0.0, 0.0), 1.2));
        }
        out.push(rod(v(cx - 4.0, y, 30.0), v(cx + 2.0, y, 30.0), cfg.pick(0.7, 0.8), 14));
    }
    // clipped to the room, so that nothing reaches through the wall
    vec![&union(&out) ^ &block(cfg, 1.6, FZ - 0.4, ZT - PLUG - 0.5)]
}

/// Blade of kelp through the points, `w` wide to either side along `across`.
fn blade(cfg: &Cfg, pts: &[V3], across: V3, w: f64) -> Manifold {
    let t = cfg.pick(0.45, 0.6);
    let r = cfg.seg(12);
    let slice = |i: usize| {
        let w = if i + 1 == pts.len() { 0.45 * w } else { w };
        let s = sphere(t, r);
        hull(&[at(&s, pts[i] - across * (w - t).max(0.0)), at(&s, pts[i] + across * (w - t).max(0.0)), at(&sphere(1.5 * t, r), pts[i])])
    };
    union(&(1..pts.len()).map(|i| hull(&[slice(i - 1), slice(i)])).collect::<Vec<_>>())
}

/// Point and outward normal of the boat, keel up: y along it, q from 0 at the gunwale to 1 at the keel, side -1 or 1.
fn planking(y: f64, q: f64, side: f64) -> (V3, V3) {
    let [l, w, h] = BOAT;
    let at = |y: f64, q: f64| {
        let s = (y / l).abs().min(0.995);
        let (sn, c) = (0.5 * PI * q).sin_cos();
        let b = w * (1.0 - s.powf(3.5)).powf(0.6);
        v(HUT[0] + side * b * c.max(0.0).powf(0.9), HUT[1] + y, ZT + h * (1.0 - 0.35 * s.powi(4)) * sn)
    };
    let (q0, q1) = ((q - 0.03).max(0.0), (q + 0.03).min(1.0));
    let n = (at(y + 0.3, q) - at(y - 0.3, q)).cross(at(y, q1) - at(y, q0)).unit();
    (at(y, q), n * side)
}

/// The overturned boat: keel, lapped planks, a patch, and a plug that drops into the walls.
fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [l, _, h] = BOAT;
    let [cx, cy] = HUT;
    let ys: Vec<f64> = linspace(-PI / 2.0, PI / 2.0, 17).map(|t| 0.99 * l * t.sin()).collect();
    let ring = |y: f64| [-1.0, 1.0].into_iter().flat_map(move |s| linspace(0.0, 1.0, 13).map(move |q| planking(y, q, s).0)).collect::<Vec<V3>>();
    let mut out: Vec<Manifold> = ys.windows(2).map(|w| hull_points(&[ring(w[0]), ring(w[1])].concat())).collect();
    let s = cfg.seg(14);
    let r = cfg.pick(0.5, 0.6);
    for side in [-1.0, 1.0] {
        // the gunwale and the laps of the planks
        for (q, r) in [(0.06, r + 0.05), (0.3, r), (0.52, r), (0.74, r)] {
            let line: Vec<V3> = linspace(-0.97, 0.97, 21).map(|t| { let (p, n) = planking(t * l, q, side); p - n * 0.1 }).collect();
            out.push(chain(&line, &[r], s));
        }
    }
    let keel: Vec<V3> = linspace(-0.98, 0.98, 13).map(|t| planking(t * l, 1.0, 1.0).0 + UP * 0.3).collect();
    out.push(chain(&keel, &[cfg.pick(1.0, 1.1)], s));
    // a patch with four nails on the side toward the aisle
    let (p, n) = planking(-1.0, 0.42, -1.0);
    let patch = union(&[
        hull(&[bx(-2.6, 2.6, -1.9, 1.9, -0.6, 0.5), bx(-2.2, 2.2, -1.5, 1.5, 0.5, 0.8)]),
        union(&[[-1.7, -1.0], [1.7, -1.0], [-1.7, 1.0], [1.7, 1.0]].map(|[a, b]| at(&sphere(cfg.pick(0.45, 0.6), 14), v(a, b, 0.8)))),
    ]);
    out.push(crate::kits::village::place(&patch.rotate(0.0, 0.0, 7.0), facing(n), p));
    for (y, q, side, k) in [(5.6, 0.5, -1.0, 6), (-6.0, 0.6, 1.0, 7), (4.0, 0.3, 1.0, 5)] {
        out.push(barnacles(cfg, &|u, z| planking(u, z, side), y, q, 1.0, 1, rng));
        for i in 1..k {
            let (sn, c) = (2.39996 * f64::from(i)).sin_cos();
            let d = 1.4 * f64::from(i).sqrt();
            let (p, n) = planking(y + d * c, (q + 0.075 * d * sn).clamp(0.1, 0.95), side);
            out.push(barnacle(cfg, p, n, cfg.pick(1.0, 1.25) * rng.uniform(0.7, 1.05)));
        }
    }
    let (p, n) = planking(2.0, 0.62, 1.0);
    out.push(starfish(cfg, p, n, 2.6, 30.0));
    let (p, n) = planking(-6.4, 0.72, -1.0);
    out.push(branch_coral(cfg, p - n * 0.3, (n + UP * 1.4).unit(), 7.5, cfg.pick(1.05, 1.2), rng));
    let hull_ = &union(&out) ^ &bx(cx - 8.9, HX, -HY, HY, ZT, ZT + h + 14.0);
    let plug = block(cfg, 3.0 + 0.25, ZT - PLUG, ZT + 0.01);
    // hollow with a pointed ceiling, so that the plug prints on its lower face
    let w = HALF - 3.25 - 1.8;
    let hollow = hull(&[bx(cx - w, cx + w, cy - w, cy + w, ZT - PLUG - 0.1, ZT - PLUG), bx(cx - 0.05, cx + 0.05, cy - w, cy + w, ZT - PLUG + w, ZT - PLUG + w + 0.1)]);
    diff(&union(&[hull_, plug]), &[hollow])
}

/// Yard in front of the hut: harvest baskets, a rack on which blades dry, and a snail.
fn yard(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let g = GROUND;
    let mut out = Vec::new();
    for [x, y, r, h] in [[27.0, -20.2, 2.9, 5.6], [33.8, -21.0, 2.6, 5.0], [30.6, -15.4, 2.7, 5.2]] {
        out.push(basket(cfg, x, y, g, r, h, None));
        // the harvest hangs over the rim
        for k in 0..4 {
            let a = 90.0 * f64::from(k) + rng.uniform(-20.0, 20.0);
            let (s, c) = a.to_radians().sin_cos();
            let p = |q: f64, z: f64| v(x + q * c, y + q * s, g + z);
            let line = [p(0.2 * r, h + 0.5), p(0.75 * r, h + 0.9), p(1.12 * r, h + 0.1), p(1.16 * r, 0.5 * h), p(1.2 * r, 0.1)];
            out.push(blade(cfg, &line, v(-s, c, 0.0), 1.05));
        }
    }
    // the rack: blades from the bar to the ground
    let (y, z) = (-5.6, g + 15.0);
    let s = cfg.seg(16);
    for x in [25.2, 36.2] {
        out.push(chain(&[v(x, y, g - 0.4), v(x, y, z + 1.0)], &[1.1], s));
        out.push(ball(cfg, x, y, g, 1.9, [1.0, 1.0, 0.6], 16));
    }
    out.push(rod(v(24.4, y, z), v(37.0, y, z), 1.0, s));
    for (i, x) in [27.6, 30.7, 33.8].into_iter().enumerate() {
        let line: Vec<V3> = linspace(z, g - 0.2, 6).enumerate().map(|(k, z)| v(x, y + if (k + i) % 2 == 0 { 0.5 } else { -0.4 }, z)).collect();
        out.push(blade(cfg, &line, v(1.0, 0.0, 0.0), 1.3));
        out.push(at(&crate::kits::village::torus(1.25, cfg.pick(0.5, 0.65), 12, s).rotate(0.0, 90.0, 0.0), v(x, y, z)));
    }
    // a snail grazes behind the rack
    let snail = conch(cfg, 7.0).translate(0.0, 0.0, 1.9);
    let foot = chain(&[v(-2.8, 0.0, 0.0), v(3.4, 0.0, 0.0), v(4.6, 0.0, 0.9)], &[0.7, 1.4, 1.0], s);
    let eyes = [-1.0, 1.0].map(|d| chain(&[v(4.6, 0.3 * d, 1.0), v(5.2, 0.9 * d, 2.8)], &[cfg.pick(0.5, 0.6)], 12));
    out.push(union(&[snail, foot, union(&eyes)]).rotate(0.0, 0.0, 12.0).translate(30.0, 0.6, g));
    // borders
    for [x, y, h] in [[36.2, -12.4, 6.5], [24.2, -13.6, 6.0], [36.4, 2.0, 6.0], [36.6, 24.0, 5.0]] {
        out.push(sea_grass(cfg, x, y, g, h, 6, rng));
    }
    out.push(starfish(cfg, v(6.0, -22.6, g + 0.2), UP, 2.0, 10.0));
    out.push(scallop(cfg, v(-20.0, -22.8, g), UP, 1.5, 30.0));
    out.push(brain_ball(cfg, v(-20.0, 23.2, g + 0.3), 1.9, 73));
    out.push(sponge(cfg, 7.0, 23.0, g, 1.6, 5.0));
    out.push(sponge(cfg, 9.4, 23.4, g, 1.3, 3.6));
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
