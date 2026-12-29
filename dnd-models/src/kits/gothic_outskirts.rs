//! Haunted Gothic Town (#141): the edge of the town. Bare earth, paved streets with lamps, hanging lanterns, an iron cage,
//! rail fences, patches for a slate roof, a hand that comes up out of the ground.
use crate::geom::{V3, linspace, v};
use crate::kits::gothic::{Roof, ZG, leaf, wet_plate};
use crate::kits::ruin_props::plan_crack;
use crate::kits::village::{G, T, arange, at, bx, chain, cone, cyl, cyl_x, cyl_y, diff, hull, relief_slab, rod, sphere, union};
use crate::kits::village_walls::slope_xf;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// Ground plate of half sizes hx, hy with trodden earth. `f` gives the height at (x, y) from that of the level ground.
pub fn earth(cfg: &Cfg, hx: f64, hy: f64, seed: u64, f: impl Fn(f64, f64, f64) -> f64) -> Manifold {
    let (lumps, grit) = (Noise2::new(7.0, seed), Noise2::new(1.9, seed + 1));
    let step = cfg.vox(0.55);
    let line = |h: f64| linspace(-h, h, (2.0 * h / step).ceil() as usize + 1).collect::<Vec<_>>();
    relief_slab(&line(hx), &line(hy), 0.0, |x, y| {
        let edge = (hx - x.abs()).min(hy - y.abs());
        f(x, y, ZG + (0.2 * lumps.at(x, y) + 0.12 * grit.at(x, y)).clamp(-0.3, 0.3)).min(ZG - 0.6 + edge).max(1.1)
    })
}

/// n dead leaves on the ground at z where `free` says so.
pub fn leaves(cfg: &Cfg, n: usize, [hx, hy, z]: [f64; 3], rng: &mut Rng, free: impl Fn(f64, f64) -> bool) -> Manifold {
    let mut out = Vec::new();
    for _ in 0..n * 8 {
        let (x, y, a) = (rng.uniform(2.4 - hx, hx - 2.4), rng.uniform(2.4 - hy, hy - 2.4), rng.uniform(0.0, 360.0));
        if out.len() < n && free(x, y) {
            out.push(leaf(cfg, a).translate(x, y, z));
        }
    }
    union(&out)
}

/// How the footpath of a street tile runs.
#[derive(Clone, Copy, PartialEq)]
pub enum Turn {
    /// Along the back edge of a 2x1 tile.
    Straight,
    /// 1x1, round the outside of a bend: along the back and right edges.
    Outer,
    /// 1x1, round the inside of a bend: only the back left corner.
    Inner,
}

/// Gutter and curb of a street: distances from the middle line of the tile. The path lies behind the curb.
const GUTTER: [f64; 2] = [4.4, 6.8];
const CURB: f64 = 8.9;
/// Bed of the gutter. Everything else is level with the cobbles, so that every edge meets the other tiles of the set.
const BED: f64 = 1.3;

/// Half of a street: cobbled roadway, gutter, curbstones and flagged footpath. Two of them, back to back, make a street two
/// squares wide. drain: x of a sewer grate in the gutter.
pub fn street(cfg: &Cfg, turn: Turn, rng: &mut Rng, puddles: &[[f64; 3]], leaves: usize, drain: Option<f64>) -> Manifold {
    let h = G / 2.0;
    let hx = if turn == Turn::Straight { G } else { h };
    let far = 40.0;
    // the part of the tile closer to the roadway than d
    let near = |d: f64| match turn {
        Turn::Straight => bx(-far, far, -far, d, -5.0, 20.0),
        Turn::Outer => bx(-far, d, -far, d, -5.0, 20.0),
        Turn::Inner => &bx(-far, far, -far, far, -5.0, 20.0) - &bx(-far - 1.0, -d, d, far + 1.0, -6.0, 21.0),
    };
    let band = |a: f64, b: f64, z0: f64, z1: f64| &(&bx(0.9 - hx, hx - 0.9, 0.9 - h, h - 0.9, z0, z1) ^ &near(b)) - &near(a);
    let d0 = GUTTER[0];
    let dry = match turn {
        Turn::Straight => vec![[-far, far, d0, far]],
        Turn::Outer => vec![[-far, far, d0, far], [d0, far, -far, far]],
        Turn::Inner => vec![[-far, -d0, d0, far]],
    };
    let mut cuts = vec![&bx(-far, far, -far, far, BED, 9.0) - &near(d0)];
    let mut parts = Vec::new();
    if let Some(x) = drain {
        let (a, b) = (3.6, [2.3, GUTTER[1] + 0.1]);
        cuts.push(bx(x - a, x + a, b[0], b[1], BED, 9.0));
        let (n, w) = cfg.choose((5, 0.6), (3, 1.0));
        let slots: Vec<Manifold> = (0..n)
            .map(|k| x + (2.0 * a - 1.2) * ((k as f64 + 0.5) / n as f64 - 0.5))
            .map(|q| bx(q - w / 2.0, q + w / 2.0, b[0] + 0.8, b[1] - 0.8, 1.0, 9.0))
            .collect();
        parts.push(diff(&bx(x - a, x + a, b[0], b[1], 0.6, ZG - 0.1), &slots));
    }
    let g = cfg.pick(0.2, 0.3);
    // joints across the curb and, between them, across the path
    let mut joints = vec![band(CURB - g, CURB + g, ZG - 0.4, 9.0)];
    let across = |m: Manifold| if turn == Turn::Outer { vec![m.mirror([1.0, -1.0, 0.0]), m] } else { vec![m] };
    let end = if turn == Turn::Outer { GUTTER[1] - 1.5 } else { hx - 2.0 };
    if turn != Turn::Inner {
        for (k, x) in arange(rng.uniform(1.6, 3.0) - hx, end, 2.9).into_iter().enumerate() {
            let [y0, y1] = if k % 2 == 0 { [GUTTER[1] - 1.0, CURB] } else { [CURB, far] };
            joints.extend(across(bx(x - g, x + g, y0, y1, ZG - 0.4, 9.0)));
        }
    }
    if turn != Turn::Straight {
        let s = if turn == Turn::Outer { 1.0 } else { -1.0 };
        joints.push(plan_crack(&[[s * (GUTTER[1] - 0.5), GUTTER[1] - 0.5], [s * h, h]], 2.0 * g, ZG - 0.4, 9.0));
    }
    let stones = union(&[band(GUTTER[1], CURB, 0.8, ZG + 0.05), band(CURB - 0.1, far, 0.8, ZG)]);
    parts.push(diff(&stones, &joints));
    parts.push(diff(&wet_plate(cfg, hx, h, rng, &dry, puddles, leaves), &cuts));
    union(&parts)
}

/// Top of the cap of `street_lamp` above its foot, when it bears no finial.
pub const LAMP: f64 = 38.4;

/// Iron street lamp with its foot on the origin; without its finial something can sit on its flat top (`LAMP`).
pub fn street_lamp(cfg: &Cfg, finial: bool) -> Manifold {
    let (r, h) = (cfg.pick(0.9, 1.05), 30.0);
    let square = |a: f64, z0: f64, z1: f64| bx(-a, a, -a, a, z0, z1);
    let taper = |a: f64, z0: f64, b: f64, z1: f64| hull(&[square(a, z0, z0 + 0.1), square(b, z1 - 0.1, z1)]);
    let (z0, z1) = (h, h + 6.0);
    // a glazed box, wider above: corner posts and rails before the panes
    let pane = hull(&[bx(-0.7, 0.7, -9.0, 9.0, z0 + 0.8, z0 + 0.9), bx(-1.55, 1.55, -9.0, 9.0, z1 - 0.8, z1 - 0.7)]);
    let frame = diff(&taper(1.3, z0, 2.2, z1), &[pane.clone(), pane.rotate(0.0, 0.0, 90.0)]);
    let mut parts = vec![
        cyl(0.0, 0.0, -0.5, 1.6, 2.1, 8),
        cone(0.0, 0.0, 1.5, 1.6, r, 3.0, 8),
        cyl(0.0, 0.0, 0.0, r, h, cfg.seg(20)),
        frame,
        taper(0.95, z0, 1.85, z1),
        taper(2.6, z1 - 0.1, 0.9, LAMP),
        // collar under the lantern, bar for the ladder of the lamplighter
        cone(0.0, 0.0, h - 1.6, r, 1.7, 1.7, 16),
        cyl_x(0.0, h - 3.2, cfg.pick(0.5, 0.65), -2.7, 2.7, 12),
    ];
    parts.extend([-2.7, 2.7].map(|x| sphere(0.8, 12).translate(x, 0.0, h - 3.2)));
    parts.extend([5.4, 16.0].map(|z| hull(&[cyl(0.0, 0.0, z, r + 0.05, 1.6, 16), cyl(0.0, 0.0, z + 0.6, r + 0.5, 0.4, 16)])));
    if finial {
        parts.push(sphere(0.85, 14).translate(0.0, 0.0, LAMP + 0.5));
        parts.push(cone(0.0, 0.0, LAMP + 0.8, 0.6, cfg.pick(0.3, 0.5), 1.8, 12));
    }
    union(&parts)
}

/// Lantern that hangs from the point p; 7 mm high.
pub fn hung_lantern(cfg: &Cfg, p: V3) -> Manifold {
    let square = |a: f64, z0: f64, z1: f64| bx(-a, a, -a, a, z0, z1);
    let panes = [0.0, 90.0].map(|a| {
        let both = [bx(-0.75, 0.75, 1.0, 3.0, -5.5, -3.4), bx(-0.75, 0.75, -3.0, -1.0, -5.5, -3.4)];
        union(&both).rotate(0.0, 0.0, a)
    });
    let m = union(&[
        cyl(0.0, 0.0, -1.9, cfg.pick(0.5, 0.6), 2.3, 12),
        hull(&[square(1.9, -2.9, -2.6), square(0.6, -1.5, -1.4)]),
        diff(&square(1.35, -6.2, -2.7), &panes),
        square(1.65, -6.9, -6.1),
    ]);
    at(&m, p)
}

/// Iron cage of radius r on its floor at z = 0, h high to its shoulder, with a hook 5 mm above that; what is left of the last
/// one who was locked in lies in it.
pub fn cage(cfg: &Cfg, r: f64, h: f64) -> Manifold {
    let (n, b) = cfg.choose((9, 0.5), (6, 0.65));
    let hoop = |z: f64| &cyl(0.0, 0.0, z, r + 0.25, 1.2, 40) - &cyl(0.0, 0.0, z - 1.0, r - 0.75, 4.0, 40);
    let mut parts = vec![cyl(0.0, 0.0, 0.0, r + 0.25, 1.1, 40), hoop(h * 0.5), hoop(h - 1.0)];
    for k in 0..n {
        let (s, c) = (2.0 * PI * (k as f64 + 0.5) / n as f64).sin_cos();
        let p = |f: f64, z: f64| v(c * f, s * f, z);
        let q = r - 0.25;
        parts.push(chain(&[p(q, 0.5), p(q, h - 0.4), p(q * 0.72, h + 1.9), p(0.3, h + 3.0)], &[b; 4], 10));
    }
    parts.push(sphere(1.0, 16).translate(0.0, 0.0, h + 3.0));
    parts.push(cyl(0.0, 0.0, h + 3.0, cfg.pick(0.6, 0.75), 2.4, 12));
    // skull, a heap of ribs and long bones
    let skull = hull(&[sphere(1.35, 20).translate(0.0, 0.0, 3.2), sphere(0.8, 16).translate(0.0, -0.9, 2.1)]);
    let holes = [
        sphere(0.42, 12).translate(-0.5, -1.35, 3.0),
        sphere(0.42, 12).translate(0.5, -1.35, 3.0),
        sphere(0.25, 10).translate(0.0, -1.6, 2.3),
    ];
    parts.push(diff(&skull, &holes));
    parts.push(sphere(1.0, 16).scale(2.2, 2.0, 1.2).translate(0.0, 0.2, 1.0));
    let w = cfg.pick(0.45, 0.6);
    for (a, d) in [(20.0, 0.5), (75.0, -0.4), (140.0, 0.3)] {
        parts.push(cyl_x(d, 1.7, w, -2.3, 2.3, 10).rotate(0.0, 0.0, a));
    }
    union(&parts)
}

/// Length of rail fence along x from 0 to l on the ground: crooked posts and two rails. broken: the last rails have come off
/// their post and lie with that end on the ground.
pub fn rail_fence(cfg: &Cfg, l: f64, h: f64, broken: bool, rng: &mut Rng) -> Manifold {
    let n = (l / 7.0).round().max(1.0) as usize;
    let (r, b) = (cfg.pick(0.75, 0.85), cfg.pick(0.5, 0.65));
    let foot = |k: usize| l * k as f64 / n as f64;
    let mut out = Vec::new();
    for k in 0..=n {
        let top = v(foot(k) + rng.uniform(-0.4, 0.4), 0.0, ZG + h + rng.uniform(-0.6, 0.8));
        out.push(chain(&[v(foot(k), 0.0, ZG - 0.8), top], &[r, r * 0.9], 10));
    }
    for k in 0..n {
        for f in [0.38, 0.8] {
            let z = |rng: &mut Rng| ZG + h * f + rng.uniform(-0.4, 0.4);
            let (a, mut c) = (v(foot(k) - 0.6, 0.0, z(rng)), v(foot(k + 1) + 0.6, 0.0, z(rng)));
            if broken && k + 1 == n {
                c = v(foot(n) - 1.4, if f < 0.5 { -2.6 } else { -4.0 }, ZG + 0.2);
            }
            let e = |p: V3| at(&bx(-0.1, 0.1, -b, b, -0.75, 0.75), p);
            out.push(hull(&[e(a), e(c)]));
        }
    }
    union(&out)
}

/// Boards nailed over a hole in a `Roof`: side (-1 = left, 1 = right), y from the middle, way up the slope from the eave;
/// size up and along the slope; turned by `turn` degrees.
pub fn roof_patch(cfg: &Cfg, roof: &Roof, [side, y, up]: [f64; 3], [a, b]: [f64; 2], turn: f64) -> Manifold {
    let [x0, x1, y0, y1] = roof.r;
    let (half, l) = ((x1 - x0) / 2.0, y1 - y0);
    let (sin, cos) = roof.pitch.to_radians().sin_cos();
    let (dir, n) = (v(-side * cos, 0.0, sin), v(side * sin, 0.0, cos));
    let oe = roof.over[0];
    let mut p = v((x0 + x1) / 2.0 + side * (half + oe), (y0 + y1) / 2.0 + y, roof.z - oe * sin / cos + T / cos) + dir * up;
    // the roof has sunk here
    let t = ((p[2] - roof.z) / (half * sin / cos)).clamp(0.0, 1.0);
    p[2] -= roof.sag * t * (1.0 - (2.0 * y / l).powi(2));
    let g = cfg.pick(0.2, 0.3);
    let count = (a / cfg.pick(2.2, 2.8)).round().max(1.0);
    let mut m = Vec::new();
    for k in 0..count as usize {
        let w = a / count;
        let x = -a / 2.0 + k as f64 * w;
        let shift = if k % 2 == 0 { 0.5 } else { -0.4 };
        m.push(bx(x + g, x + w - g, -1.0, 1.7, shift - b / 2.0, shift + b / 2.0));
    }
    m.push(bx(-a / 2.0 + 0.4, a / 2.0 - 0.4, -1.0, 1.2, -b / 2.0 + 0.8, b / 2.0 - 0.8));
    slope_xf(&union(&m).rotate(0.0, turn, 0.0), p, dir.cross(n), dir, n)
}

/// A hand that reaches up out of the ground at the origin, its palm to -Y; 7 mm high.
pub fn dead_hand(cfg: &Cfg) -> Manifold {
    let f = cfg.pick(0.42, 0.55);
    let ball = |x: f64, y: f64, z: f64, r: f64| sphere(r, 14).translate(x, y, z);
    let palm = hull(&[ball(0.1, 0.0, 3.2, 0.75), ball(-0.85, 0.0, 4.7, 0.55), ball(0.95, 0.0, 4.6, 0.55)]);
    let mut parts = vec![rod(v(-0.4, 0.5, -0.8), v(0.1, 0.0, 3.2), 0.8, 14), palm];
    let fingers: &[[f64; 3]] = cfg.choose(&[[-1.0, -0.5, 6.3], [-0.3, 0.0, 6.9], [0.4, 0.4, 6.7], [1.05, 1.3, 6.0]], &[[-0.95, -1.0, 6.3], [0.05, 0.2, 6.9], [1.0, 1.4, 6.3]]);
    for &[x, tip, z] in fingers {
        parts.push(chain(&[v(x, 0.0, 4.6), v((x + tip) / 2.0, -0.3, (4.6 + z) / 2.0 + 0.3), v(tip, -1.1, z)], &[f, f, f], 10));
    }
    parts.push(chain(&[v(0.7, 0.0, 3.6), v(1.9, -0.5, 4.3), v(2.2, -1.0, 5.2)], &[f, f, f], 10));
    union(&parts)
}

/// An eye in its lids on a face (outer face y = 0), its middle at (u, z); 4.8 mm wide.
pub fn eye_sign(cfg: &Cfg, u: f64, z: f64) -> Manifold {
    let lens = |r: f64, y0: f64| &cyl_y(0.0, 1.1, r, y0, 0.3, 48) ^ &cyl_y(0.0, -1.1, r, y0, 0.3, 48);
    let rim = &lens(2.65, -0.55) - &lens(2.65 - cfg.pick(0.6, 0.75), -2.0).translate(0.0, 0.5, 0.0);
    union(&[rim, lens(2.4, -0.05), cyl_y(0.0, 0.0, 0.6, -0.55, 0.3, 20)]).translate(u, 0.0, z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    #[test]
    fn small_parts_are_whole() {
        for fdm in [false, true] {
            let cfg = Cfg { fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1);
            let parts = [
                ("earth", earth(&cfg, 6.0, 6.0, 3, |_, _, z| z)),
                ("lamp", street_lamp(&cfg, true)),
                ("lantern", hung_lantern(&cfg, v(0.0, 0.0, 0.0))),
                ("cage", cage(&cfg, 3.2, 11.0)),
                ("fence", rail_fence(&cfg, 14.0, 8.0, false, rng)),
                // its last post stands alone
                ("broken fence", &rail_fence(&cfg, 14.0, 8.0, true, rng) + &bx(-2.0, 16.0, -6.0, 3.0, 0.0, ZG)),
                ("hand", dead_hand(&cfg)),
                ("eye", eye_sign(&cfg, 0.0, 0.0)),
            ];
            let bodies: Vec<_> = parts.iter().map(|(name, m)| (*name, m.decompose().len())).filter(|p| p.1 != 1).collect();
            assert!(bodies.is_empty(), "fdm {fdm}: {bodies:?}");
        }
    }

    #[test]
    fn street_tiles_meet() {
        // the ends of every tile show the same section, and nothing stands over its edges
        let cfg = Cfg::default();
        let tile = |turn| street(&cfg, turn, &mut Rng::new(5), &[], 0, None);
        for turn in [Turn::Straight, Turn::Outer, Turn::Inner] {
            let m = tile(turn);
            assert_eq!(m.decompose().len(), 1);
            let hx = if turn == Turn::Straight { G } else { G / 2.0 };
            let b = bounds(&m);
            assert!((b[0] + hx).abs() < 1e-3 && (b[4] - G / 2.0).abs() < 1e-3 && b[5] < ZG + 0.2, "{b:?}");
            // left end: roadway, gutter, path
            let top = |y: f64| bounds(&(&m ^ &bx(-hx + 1.0, -hx + 1.6, y - 0.1, y + 0.1, 0.0, 9.0)))[5];
            assert!((top(5.6) - BED).abs() < 0.01, "gutter {}", top(5.6));
            assert!((top(10.4) - ZG).abs() < 0.45, "path {}", top(10.4));
        }
        // the bends hand the gutter on to a tile that is turned by a quarter
        let floor = |m: &Manifold, x: f64, y: f64| bounds(&(m ^ &bx(x - 0.1, x + 0.1, y - 0.1, y + 0.1, 0.0, 9.0)))[5];
        assert!((floor(&tile(Turn::Outer), 5.6, -11.4) - BED).abs() < 0.01);
        assert!((floor(&tile(Turn::Inner), -5.6, 11.4) - BED).abs() < 0.01);
    }

    #[test]
    fn patches_lie_on_the_roof() {
        let cfg = Cfg::default();
        let roof = Roof { r: [-13.0, 13.0, -13.0, 13.0], z: 36.0, pitch: 52.0, sag: 2.0, over: [1.4, 1.0], gable: "plank", window: None, stack: None, lost: &[] };
        let m = roof.build(&cfg, &mut Rng::new(2));
        for place in [[1.0, 0.0, 6.0], [-1.0, 5.0, 12.0], [1.0, -6.0, 16.0]] {
            let p = roof_patch(&cfg, &roof, place, [6.0, 6.0], 8.0);
            let (whole, sunk) = (p.volume(), (&p ^ &m).volume());
            assert!(sunk > 0.25 * whole && sunk < 0.75 * whole, "{place:?}: {sunk} of {whole}");
        }
    }
}
