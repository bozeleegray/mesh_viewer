//! Houses of the Ethereal Mist Village (#1496): the building parts of `village/eth_kit.py` and what the houses of
//! `village/eth_homes.py` share. Openings, wall dress and fittings are face-local (x along the face, y < 0 outward).
use crate::geom::{V3, interp, linspace, v};
use crate::kits::eth::{extrude, star, star_points, upright, wisp};
use crate::kits::infernal::{horn, inner, outer};
use crate::kits::underdark::{PH, ball, crystal, frustum, inset, lathe, polar, turn, up};
use crate::kits::village::{
    CLEAR, T, add2, arange, at, bx, cyl, cyl_y, cylinder, diff, face_ops, hull, hull_points, len2, prism, revolve,
    scale2, section, union,
};
use crate::kits::village_walls::pointed_shape;
use crate::mesh::largest;
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::collections::BTreeMap;
use std::f64::consts::PI;

/// Joints of a slate roof: positions along the row, by (side or face, row).
pub type Joints = BTreeMap<(i64, usize), Vec<f64>>;

/// width of the 45-degree seat in a wall head
pub const SEAT: f64 = 1.2;

pub fn length(face: &'static str, r: [f64; 4]) -> f64 {
    if matches!(face, "front" | "back") { r[1] - r[0] } else { r[3] - r[2] }
}

/// m with the part round `corner` = (x, y), a point on the outer wall face, broken away in stepped blocks. sides:
/// where the solid lies from the corner along each axis of the block grid (-1, 1, or 0 = both ways); on a one-sided
/// axis the first block is `first` long and takes the full wall thickness, so no sliver of a wall is left. reach: function of z giving how
/// far everything is gone. zs = (z0, z1): from there up to the wall head. ang turns the block grid. Loose blocks are dropped.
pub fn fade(
    m: &Manifold,
    corner: [f64; 2],
    zs: [f64; 2],
    reach: &dyn Fn(f64) -> f64,
    rng: &mut Rng,
    cell: [f64; 3],
    ang: f64,
    rand: f64,
    sides: [f64; 2],
    first: f64,
) -> Manifold {
    // whole rows, no sliver at the top
    let mut zs =
        linspace(zs[0], zs[1], ((((zs[1] - zs[0]) / cell[2]).round_ties_even() as i64).max(1) + 1) as usize).collect::<Vec<_>>();
    let last = zs.len() - 1;
    zs[last] += 1.0;
    let far = zs.iter().map(|&z| reach(z)).fold(f64::NEG_INFINITY, f64::max) + rand;
    // (near edge, far edge, distance of the middle) of the blocks along one axis
    let cells = |side: f64, a: f64, off: f64| {
        let n = (far / a) as i64 + 2;
        if side == 0.0 {
            return (-n..=n).map(|i| i as f64 + off).map(|i| v((i - 0.5) * a, (i + 0.5) * a, i.abs() * a)).collect::<Vec<_>>();
        }
        let (mut out, mut q) = (vec![v(-60.0, first, 0.0)], first);
        for i in 0..n {
            let w = if i == 0 { a * (0.5 + off) } else { a };
            out.push(v(q, q + w, q + w / 2.0 - first / 2.0));
            q += w;
        }
        out.iter().copied().map(|V3([lo, hi, d])| if side > 0.0 { v(lo, hi, d) } else { v(-hi, -lo, d) }).collect::<Vec<_>>()
    };
    let mut cut = Vec::new();
    for (k, (z, zt)) in zs[..zs.len() - 1].iter().copied().zip(zs[1..].iter().copied()).enumerate() {
        let off = (k % 2) as f64 * 0.5;
        // no two blocks end in the same plane
        let e = 0.02 + 0.013 * (k % 3) as f64;
        for V3([xa, xb, dx]) in cells(sides[0], cell[0], off) {
            for V3([ya, yb, dy]) in cells(sides[1], cell[1], off) {
                if dx + dy < reach((z + zt) / 2.0) + rng.uniform(-rand, 0.0) {
                    cut.push(bx(xa - e, xb + e, ya - e, yb + e, z - 0.01, zt + 0.01));
                }
            }
        }
    }
    largest(diff(m, &[at(&union(&cut).rotate(0.0, 0.0, ang), up(corner, 0.0))]))
}

/// Paving stone with a raised star inlay, its foot 0.8 mm under z.
pub fn star_disc(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, ring: bool, ang: f64) -> Manifold {
    let mut m = vec![
        cyl(x, y, z - 0.8, r, 0.8 + 0.15, cfg.seg(48)),
        extrude(&star(cfg, r * 0.72, 8, 0.4), z, z + h).rotate(0.0, 0.0, ang).translate(x, y, 0.0),
    ];
    if ring && r > 3.0 {
        let w = cfg.pick(0.7, 1.0);
        m.push(&cyl(x, y, z, r, h, cfg.seg(48)) - &cyl(x, y, z - 1.0, r - w, h + 2.0, cfg.seg(48)));
    }
    union(&m)
}

fn line(pts: &[[f64; 2]], w: f64, y0: f64, y1: f64) -> Vec<Manifold> {
    let d = pts.iter().copied().map(|[a, b]| cyl_y(a, b, w / 2.0, y0, y1, 12)).collect::<Vec<_>>();
    d[..d.len() - 1].iter().zip(&d[1..]).map(|(a, b)| hull(&[a.clone(), b.clone()])).collect::<Vec<_>>()
}

/// Stars at pts (x, z) * s joined by the lines `links`, face-local relief.
pub fn constellation(cfg: &Cfg, pts: &[[f64; 2]], links: &[[usize; 2]], s: f64, y0: f64, y1: f64, r: f64) -> Manifold {
    let (w, r) = (cfg.pick(0.75, 1.2), r * cfg.pick(1.0, 1.35));
    let y0 = y0.max(y1 - cfg.pick(9.0, 0.85));
    let mut out = Vec::new();
    for [i, j] in links.iter().copied() {
        let [p, q] = [pts[i], pts[j]].map(|[x, z]| [x * s, z * s]);
        out.extend(line(&[p, q], w, y0 + 0.15, y1));
    }
    union(
        &[
            out,
            pts.iter()
                .copied()
                .enumerate()
                .map(|(i, [x, z])| {
                    upright(&star(cfg, r * (if i % 3 == 0 { 1.25 } else { 0.95 }), 8, 0.4), y0, y1).translate(x * s, 0.0, z * s)
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    )
}

/// Pointed moulding round an opening, from g0 to g1 outside its outline.
pub fn ring(cfg: &Cfg, u: f64, z0: f64, w: f64, h: f64, y0: f64, y1: f64, g0: f64, g1: f64) -> Manifold {
    &pointed_shape(cfg, u, z0, w, h, y0, y1, g1, None)
        - &pointed_shape(cfg, u, z0 - 5.0, w, h + 5.0, y0 - 1.0, y1 + 1.0, g0, None)
}

/// Pointed window: two-step surround, sill on a 45-degree corbel, and tracery of two lancets under a star.
/// Returns (solid, cutter).
pub fn window(
    cfg: &Cfg,
    u: f64,
    z0: f64,
    w: f64,
    h: f64,
    t: f64,
    sill: bool,
    tracery: bool,
    inner: bool,
) -> (Manifold, Manifold) {
    let cut = pointed_shape(cfg, u, z0, w, h, -4.0, t + 4.0, 0.0, None);
    let mut out = vec![ring(cfg, u, z0, w, h, -0.95, 0.4, -0.02, 1.1), ring(cfg, u, z0, w, h, -0.45, 0.4, 1.0, 2.2)];
    if inner {
        out.push(ring(cfg, u, z0, w, h, t - 0.4, t + 0.6, -0.02, 1.2));
    }
    if sill {
        let a = w / 2.0 + 2.6;
        out.push(hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|s| {
                    [v(a, 0.4, z0), v(a, -1.5, z0), v(a, -1.5, z0 - 1.0), v(a - 1.4, 0.4, z0 - 2.9), v(a - 1.4, 0.0, z0 - 2.5)]
                        .into_iter()
                        .map(move |V3([q, y, z])| v(u + s * q, y, z))
                })
                .collect::<Vec<_>>(),
        ));
    }
    if tracery {
        let (b, yt) = (cfg.pick(0.85, 1.3), cfg.pick(0.6, 0.75));
        let (y0, y1) = (t / 2.0 - yt, t / 2.0 + yt);
        let zs = z0 + h - w * 3.0_f64.sqrt() / 2.0;
        let hs = zs - z0 + w * 0.32;
        let mut bars = [-1.0, 1.0]
            .into_iter()
            .map(|s| {
                &pointed_shape(cfg, u + s * w / 4.0, z0 - 1.0, w / 2.0, hs + 1.0, y0, y1, b / 2.0, None)
                    - &pointed_shape(cfg, u + s * w / 4.0, z0 - 2.0, w / 2.0, hs + 2.0, y0 - 1.0, y1 + 1.0, -b / 2.0, None)
            })
            .collect::<Vec<_>>();
        let zc = zs + w * 0.42;
        bars.push(upright(&star(cfg, w * 0.25, 4, 0.36), y0, y1).translate(u, 0.0, zc));
        bars.push(bx(u - b / 2.0, u + b / 2.0, y0, y1, z0 - 0.5, z0 + h + 0.5));
        bars.push(bx(u - w, u + w, y0, y1, zc - b / 2.0, zc + b / 2.0));
        out.push(&union(&bars) ^ &pointed_shape(cfg, u, z0 - 0.3, w, h + 0.3, y0 - 1.0, y1 + 1.0, 0.3, None));
    }
    (union(&out), cut)
}

/// Pointed doorway: three stepped orders on moulded blocks, slim shafts in the jambs, a star over the apex.
/// Returns (solid, cutter).
pub fn doorway(cfg: &Cfg, u: f64, z0: f64, w: f64, h: f64, t: f64, crest: bool) -> (Manifold, Manifold) {
    let cut = pointed_shape(cfg, u, z0, w, h, -5.0, t + 4.0, 0.0, None);
    let mut out = [v(0.6, -0.02, 1.0), v(1.2, 0.9, 2.1), v(1.8, 2.0, 3.0)]
        .into_iter()
        .map(|V3([y, g0, g1])| ring(cfg, u, z0, w, h, -y, 0.4, g0, g1))
        .collect::<Vec<_>>();
    out.push(ring(cfg, u, z0, w, h, t - 0.4, t + 0.6, -0.02, 1.4));
    let zs = z0 + h - w * 3.0_f64.sqrt() / 2.0;
    for s in [-1.0, 1.0] {
        let x = u + s * (w / 2.0 + 1.75);
        out.extend([
            hull_points(
                &[-1.0, 1.0]
                    .into_iter()
                    .flat_map(|i| {
                        [
                            v(1.6, 0.4, z0 - 0.4),
                            v(1.6, -2.3, z0 - 0.4),
                            v(1.6, -2.3, z0 + 2.0),
                            v(1.6, 0.4, z0 + 2.6),
                            v(1.1, -1.7, z0 + 2.6),
                        ]
                        .into_iter()
                        .map(move |V3([a, y, z])| v(x + i * a, y, z))
                    })
                    .collect::<Vec<_>>(),
            ),
            cyl(x, -1.4, z0, 0.75, zs - z0, 16),
            lathe(cfg, &[[0.0, -1.0], [0.75, -1.0], [1.3, 0.0], [1.3, 0.8], [0.0, 0.8]], x, -1.4, zs, 16),
        ]);
    }
    if crest {
        let za = z0 + h + 3.0;
        out.extend([
            upright(&star(cfg, 2.9, 8, 0.4), -1.7, 0.4).translate(u, 0.0, za + 1.6),
            upright(&star(cfg, 1.4, 4, 0.4), -2.2, 0.4).translate(u, 0.0, za + 1.6),
        ]);
    }
    (union(&out), cut)
}

/// Round window with a star of tracery. Its crown spans little enough to print upright. Returns (solid, cutter).
pub fn rose(cfg: &Cfg, u: f64, z: f64, r: f64, t: f64, n: i64) -> (Manifold, Manifold) {
    let s = cfg.seg(56);
    let (b, yt) = (cfg.pick(0.85, 1.3), cfg.pick(0.6, 0.75));
    let cut = cyl_y(u, z, r, -4.0, t + 4.0, s);
    let mut out = [v(0.95, -0.02, 1.1), v(0.45, 1.0, 2.1)]
        .into_iter()
        .map(|V3([y, g0, g1])| &cyl_y(u, z, r + g1, -y, 0.4, s) - &cyl_y(u, z, r + g0, -5.0, 5.0, s))
        .collect::<Vec<_>>();
    let (y0, y1) = (t / 2.0 - yt, t / 2.0 + yt);
    let mut bars = (0..n)
        .map(|k| bx(-b / 2.0, b / 2.0, y0, y1, 0.0, r + 0.3).rotate(0.0, (360 * k) as f64 / n as f64, 0.0))
        .collect::<Vec<_>>();
    bars.extend([
        upright(&star_points(cfg, r * 0.55, n as usize, 0.52, 0.8), y0, y1),
        &cyl_y(0.0, 0.0, r * 0.68 + b / 2.0, y0, y1, s) - &cyl_y(0.0, 0.0, r * 0.68 - b / 2.0, y0 - 1.0, y1 + 1.0, s),
    ]);
    out.push(union(&bars).translate(u, 0.0, z));
    (union(&out), cut)
}

/// Pointed plank leaf standing on z = 0, hinge edge at x = 0, free edge at x = w, thickness from y = 0 to t, with
/// star-ended straps on both sides.
pub fn door_leaf(cfg: &Cfg, w: f64, h: f64) -> Manifold {
    let t = cfg.pick(1.6, 2.0);
    let m = pointed_shape(cfg, w / 2.0, 0.0, w, h, 0.0, t, 0.0, None);
    let g = arange(2.7, w - 1.0, 2.7)
        .into_iter()
        .flat_map(|x| [-0.3, t - 0.3].into_iter().map(move |y| bx(x - 0.17, x + 0.17, y, y + 0.6, 0.8, h)))
        .collect::<Vec<_>>();
    let mut m = diff(&m, &g);
    let s = cfg.pick(0.9, 1.2);
    for z in [h * 0.16, h * 0.55] {
        m = union(&[
            m.clone(),
            bx(0.0, w * 0.62, -0.4, t + 0.4, z - s / 2.0, z + s / 2.0),
            upright(&star(cfg, cfg.pick(1.7, 2.2), 8, 0.4), -0.4, t + 0.4).translate(w * 0.62, 0.0, z),
        ]);
    }
    union(&[
        m,
        ball(cfg, w - 1.6, -0.5, h * 0.36, 0.85, [1.0, 1.0, 1.0], 14),
        ball(cfg, w - 1.6, t + 0.5, h * 0.36, 0.85, [1.0, 1.0, 1.0], 14),
    ])
}

/// Dressed pale stone for a face of length L: blocks with a chamfered edge, a few of them starred.
pub fn ashlar(
    cfg: &Cfg,
    l: f64,
    z0: f64,
    z1: f64,
    rng: &mut Rng,
    course: [f64; 2],
    size: [f64; 2],
    quoins: bool,
    proud: [f64; 2],
) -> Manifold {
    let gap = cfg.pick(0.35, 0.55);
    let (mut out, mut z, mut row) = (Vec::new(), z0, 0);
    while z < z1 - 0.01 {
        let mut h = rng.uniform(course[0], course[1]);
        if z1 - z - h < 2.2 {
            h = z1 - z;
        }
        let mut x = -l / 2.0;
        let mut first = true;
        while x < l / 2.0 - 0.01 {
            let mut w = if quoins && first { if row % 2 != 0 { 4.8 } else { 3.2 } } else { rng.uniform(size[0], size[1]) };
            let rest = l / 2.0 - x - w;
            let tail = if quoins { if row % 2 != 0 { 3.2 } else { 4.8 } } else { 3.0 };
            if rest < tail + 2.6 && rest > 0.01 {
                w = if (rest - tail).abs() > 0.01 && l / 2.0 - x - tail > 2.0 { l / 2.0 - x - tail } else { w };
            }
            if l / 2.0 - x - w < 1.5 {
                w = l / 2.0 - x;
            }
            let p = if quoins && (first || x + w > l / 2.0 - 0.02) { 0.55 } else { rng.uniform(proud[0], proud[1]) };
            let (mut a, mut b, c, d) = (x + gap / 2.0, x + w - gap / 2.0, z + gap / 2.0, z + h - gap / 2.0);
            if x <= -l / 2.0 + 0.01 {
                a = x - (if quoins { p } else { 0.0 });
            }
            if x + w >= l / 2.0 - 0.01 {
                b = x + w + (if quoins { p } else { 0.0 });
            }
            let q = 0.3;
            out.push(hull_points(
                &[
                    [a, b].into_iter().flat_map(|i| [c, d].into_iter().map(move |j| v(i, 0.3, j))).collect::<Vec<_>>(),
                    [a, b].into_iter().flat_map(|i| [c, d].into_iter().map(move |j| v(i, -p + 0.12, j))).collect::<Vec<_>>(),
                    [a + q, b - q]
                        .into_iter()
                        .flat_map(|i| [c + q, d - q].into_iter().map(move |j| v(i, -p, j)))
                        .collect::<Vec<_>>(),
                ]
                .concat(),
            ));
            x += w;
            first = false;
        }
        z += h;
        row += 1;
    }
    union(&out)
}

/// Cutter: ashlar joints for a flat inner face (face-local, the wall towards +y).
pub fn courses(cfg: &Cfg, l: f64, z0: f64, z1: f64, rng: &mut Rng, dep: f64, course: [f64; 2], size: [f64; 2]) -> Manifold {
    let g = cfg.pick(0.32, 0.5);
    let (mut out, mut z) = (Vec::new(), z0);
    while z < z1 - 1.5 {
        let h = rng.uniform(course[0], course[1]);
        let mut x = -l / 2.0 + rng.uniform(2.0, size[0]);
        let zt = (z + h).min(z1);
        while x < l / 2.0 - 1.2 {
            out.push(bx(x - g / 2.0, x + g / 2.0, -0.5, dep, z, zt));
            x += rng.uniform(size[0], size[1]);
        }
        z = zt;
        if z < z1 - 1.0 {
            out.push(bx(-l / 2.0, l / 2.0, -0.5, dep, z - g / 2.0, z + g / 2.0));
        }
    }
    union(&out)
}

/// Moulded band round the rectangle r: 45 degrees below, a slope above.
pub fn string_course(r: [f64; 4], z: f64, p: f64, h: f64) -> Manifold {
    let e = inset(r, -p);
    let m = union(&[
        frustum(&inset(r, 0.3), z - p - 0.3, &e, z),
        bx(e[0], e[1], e[2], e[3], z - 0.01, z + h * 0.45),
        frustum(&e, z + h * 0.44, &inset(r, 0.3), z + h * 0.45 + p),
    ]);
    &m - &{
        let p = inset(r, 1.0);
        bx(p[0], p[1], p[2], p[3], z - 9.0, z + 9.0)
    }
}

/// Two-stage buttress with sloped offsets and a crystal on the upper one, face-local, standing on z = 0.
pub fn buttress(cfg: &Cfg, h: f64, w: f64, reach: f64, gem: bool) -> Manifold {
    let hm = h * 0.52;
    let r2 = reach * 0.58;
    let out = vec![
        bx(-w / 2.0, w / 2.0, -reach, 0.4, -0.3, hm),
        hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|i| {
                    [[-reach, hm - 0.01], [0.4, hm - 0.01], [0.4, hm + reach * 1.3], [-r2, hm + (reach - r2) * 1.3]]
                        .into_iter()
                        .map(move |[y, z]| v(i * w / 2.0, y, z))
                })
                .collect::<Vec<_>>(),
        ),
        bx(-w * 0.42, w * 0.42, -r2, 0.4, hm, h - r2 * 1.5),
        hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|i| {
                    [[-r2, h - r2 * 1.5 - 0.01], [0.4, h - r2 * 1.5 - 0.01], [0.4, h]]
                        .into_iter()
                        .map(move |[y, z]| v(i * w * 0.42, y, z))
                })
                .collect::<Vec<_>>(),
        ),
        hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|i| {
                    [[-reach - 0.45, -0.3], [0.4, -0.3], [-reach - 0.45, 1.6], [0.4, 2.2]]
                        .into_iter()
                        .map(move |[y, z]| v(i * (w / 2.0 + 0.45), y, z))
                })
                .collect::<Vec<_>>(),
        ),
    ];
    let m = union(&out);
    let mut m = diff(&m, &[bx(-0.35, 0.35, -reach - 1.0, -reach + 0.35, 3.2, hm - 1.2)]);
    if gem {
        m = union(&[m.clone(), crystal(cfg, 0.0, -r2 + 0.2, hm + 0.6, 0.85, 5.0, 0.0, 0.0, 0.0)]);
    }
    m
}

/// Cutter for a room `inn` up to the wall head z: 45-degree seat for a lift-off roof.
pub fn seat_cut(inn: [f64; 4], z: f64) -> Manifold {
    let out = vec![frustum(&inset(inn, 0.0), z - SEAT, &inset(inn, -SEAT - 0.5), z + 0.5)];
    union(&[out, Vec::new()].concat())
}

/// Ring under a lift-off roof that fits `seat_cut`, `depth` deep.
pub fn seat(inn: [f64; 4], z: f64, depth: f64) -> Manifold {
    let c = CLEAR;
    union(&[
        {
            let p = inset(inn, c);
            bx(p[0], p[1], p[2], p[3], z - depth, z - SEAT + 0.01)
        },
        frustum(&inset(inn, c), z - SEAT, &inset(inn, -SEAT + c), z + 0.02),
    ])
}

/// Slate rows of a concave slope. gx(t): half width at the height fraction t. Returns (outline right side from the
/// eave up, [(quad of the slate layer)]).
pub fn rows(cfg: &Cfg, gx: &dyn Fn(f64) -> f64, h: f64, n: i64, lap: f64) -> (Vec<[f64; 2]>, Vec<Vec<[f64; 2]>>) {
    let mut line = Vec::new();
    let mut quads = Vec::new();
    let bt = cfg.pick(0.55, 0.7);
    for k in 0..n {
        let (a, b) = (h * k as f64 / n as f64, h * (k + 1) as f64 / n as f64);
        let (xa, xb) = (gx(k as f64 / n as f64), gx((k + 1) as f64 / n as f64));
        if k != 0 {
            line.push([xa, a - lap]);
        }
        line.extend([[xa + lap, a], [xa + lap, a + bt]]);
        quads.push(vec![
            [xa - 0.1, a - lap - 0.2],
            [xa + lap + 5.0, a - lap - 0.2],
            [xa + lap + 5.0, b - lap],
            [xb, b - lap],
            [xa + 0.02, a + 0.3],
        ]);
    }
    (line, quads)
}

/// Right half of the hollow under a slope gx(t), as (half width, height over the wall head) from the seat up.
pub fn core(gx: &dyn Fn(f64) -> f64, h: f64, over: f64, t: f64, a0: f64) -> Vec<[f64; 2]> {
    let c = linspace(0.0, 1.0, 15).map(|q| [gx(q) - t, h * q + over]).filter(|p| p[0] > 0.4).collect::<Vec<_>>();
    let top = c[c.len() - 1];
    [vec![[a0, -5.0], [a0, 0.0]], c.into_iter().filter(|p| p[0] < a0 - 0.05).collect(), vec![[0.0, top[1] + top[0]]]].concat()
}

/// Room inside a gable_roof of the same measures.
pub fn gable_hollow(r: [f64; 4], z: f64, h: f64, over: f64, bow: f64, t: f64) -> Manifold {
    let (xc, hw) = ((r[0] + r[1]) / 2.0, (r[1] - r[0]) / 2.0);
    let gx = |q: f64| 0.5 + (hw + over - 0.5) * (1.0 - q).powf(bow);
    let inn = inset(r, T);
    let core = core(&gx, h, over, t, hw - T - 1.5);
    let c = section(&[core.clone(), core[..core.len() - 1].iter().rev().map(|[a, b]| [-a, *b]).collect()].concat());
    let solid = |a: f64, b: f64| Manifold::extrude(&c, b - a).rotate(90.0, 0.0, 0.0).translate(xc, b, z);
    // gable walls T thick above the seat
    &solid(inn[2] + 1.9, inn[3] - 1.9) + &(&solid(inn[2], inn[3]) ^ &bx(-999.0, 999.0, -999.0, 999.0, z + 2.2, 999.0))
}

/// Lift-off roof for the wall rectangle r and wall head z, ridge along Y at z + H + over: concave slate slopes that
/// flare at the eaves (never flatter than 45 degrees for H >= bow * half width), ashlar gables with a rose window,
/// a seat that fits `seat_cut` and a hollow inside.
/// plain = (rows, length): the lowest rows have no joints that near the front, where a turret cuts into them.
/// joints receives the joints of every row, for fade_gable. Returns the roof; ridge crystals are separate.
pub fn gable_roof(
    cfg: &Cfg,
    r: [f64; 4],
    z: f64,
    h: f64,
    rng: &mut Rng,
    n: i64,
    over: f64,
    bow: f64,
    t: f64,
    plain: (usize, f64),
    joints: &mut Joints,
) -> Manifold {
    let (lap, rake) = (cfg.pick(0.75, 0.95), cfg.pick(1.2, 1.6));
    let (xc, hw) = ((r[0] + r[1]) / 2.0, (r[1] - r[0]) / 2.0);
    let inn = inset(r, T);
    let w = hw + over;
    let gx = |q: f64| 0.5 + (w - 0.5) * (1.0 - q).powf(bow);
    let (line, quads) = rows(cfg, &gx, h, n, lap);
    let right = [
        vec![[hw, 0.0], [w + lap, over + lap], [w + lap, over + lap + cfg.pick(0.5, 0.7)]],
        line[2..].iter().map(|[a, b]| [*a, b + over]).collect(),
        vec![[gx(1.0), h + over]],
    ]
    .concat();
    let mirror = |p: &[[f64; 2]]| p.iter().rev().map(|[a, b]| [-a, *b]).collect::<Vec<_>>();
    let p = [right.clone(), mirror(&right)].concat();
    let (y0, y1) = (r[2] - rake, r[3] + rake);
    let solid =
        |poly: &[[f64; 2]], a: f64, b: f64| Manifold::extrude(&section(poly), b - a).rotate(90.0, 0.0, 0.0).translate(xc, b, z);
    let full = solid(&p, y0, y1);
    let hollow = gable_hollow(r, z, h, over, bow, t);
    // open the overhang in front of each gable wall
    let lip = cfg.pick(1.9, 3.0);
    let verge = right.iter().filter(|p| p[0] > 2.0).map(|[a, b]| [a - lip, b - 0.2]).collect::<Vec<_>>();
    let verge = [verge.clone(), vec![[0.0, verge[verge.len() - 1][1] + 0.1]], mirror(&verge)].concat();
    let m = vec![diff(&full, &[solid(&verge, r[2] - 9.0, r[2]), solid(&verge, r[3], r[3] + 9.0)]), seat(inn, z, 3.0)];
    let gw = cfg.pick(0.17, 0.28);
    let mut cu = Vec::new();
    for (k, qd) in quads.iter().enumerate() {
        let q = qd.iter().map(|[a, b]| [*a, b + over]).collect::<Vec<_>>();
        for (s, q) in [(-1, mirror(&q)), (1, q)] {
            let mut y = y0 + rng.uniform(1.4, 4.2) + if k < plain.0 { plain.1 } else { 0.0 };
            let row = joints.entry((s, k)).or_default();
            while y < y1 - 1.3 {
                row.push(y);
                cu.push(solid(&q, y - gw, y + gw));
                y += rng.uniform(3.6, 5.4);
            }
        }
    }
    let m = diff(&diff(&union(&m), &cu), &[hollow]);
    let face = solid(&verge, -200.0, 200.0);
    let mut adds = Vec::new();
    let mut cuts = Vec::new();
    for f in ["front", "back"] {
        let l = 2.0 * hw;
        let blocks = ashlar(cfg, l, z, z + h * 0.93, rng, [3.5, 4.3], [5.0, 9.0], false, [0.12, 0.4]);
        let zr = z + over + h * 0.27;
        let q = (hw * 0.27).min(6.4);
        let (sol, c) = rose(cfg, 0.0, zr, q, T, 8);
        let mut blocks = diff(&blocks, &[c.clone(), sol.clone()]);
        if hw > 14.0 && f == "front" {
            let mark = upright(&star(cfg, cfg.pick((hw * 0.1).min(2.2), 2.6), 8, 0.4), -0.9, 0.3);
            blocks = &blocks + &mark.translate(0.0, 0.0, zr + q + 5.2);
        }
        adds.push(&outer(&blocks, f, r) ^ &face);
        adds.push(outer(&sol, f, r));
        cuts.push(outer(&(&c - &sol), f, r));
    }
    // ridge roll
    adds.push(bx(xc - 1.1, xc + 1.1, y0, y1, z + h + over - 1.6, z + h + over + 0.8));
    union(&[vec![diff(&m, &cuts)], adds].concat())
}

/// For each of the lowest `rows` slate rows (corners, both): corners (half width, z) of a block that takes away
/// just that row, cut square to the slope; both: so near the ridge that both slopes go together.
pub fn row_cutters(
    gx: &dyn Fn(f64) -> f64,
    z: f64,
    h: f64,
    n: i64,
    over: f64,
    t: f64,
    a0: f64,
    lap: f64,
    rows: i64,
) -> Vec<(Vec<[f64; 2]>, bool)> {
    let (xs, zs): (Vec<f64>, Vec<f64>) = core(gx, h, over, t, a0).iter().map(|p| (p[0], p[1])).unzip();
    let inside = |b: f64| interp(b - z, &zs, &xs);
    let q = linspace(0.0, 1.0, (n + 1) as usize).collect::<Vec<_>>();
    let p = q.iter().map(|&a| [gx(a), z + over + h * a - lap]).collect::<Vec<_>>();
    // outward normal of the slope at every row end
    let d = q
        .iter()
        .map(|&a| {
            let (lo, hi) = ((a - 0.02).max(0.0), (a + 0.02).min(1.0));
            let e = [h, (gx(lo) - gx(hi)) / (hi - lo)];
            scale2(e, 1.0 / len2(e))
        })
        .collect::<Vec<_>>();
    let along = |k: usize, e: f64| add2(p[k], scale2(d[k], e));
    let mut out = Vec::new();
    for k in 0..rows as usize {
        let low = if k == 0 {
            [[inside(p[1][1]) - 2.0, z - 4.0], [a0 + 60.0, z - 4.0]]
        } else {
            [along(k, -(t + 1.8)), along(k, 12.0)]
        };
        out.push(([low, [along(k + 1, 12.0), along(k + 1, -(t + 1.8))]].concat(), inside(p[k + 1][1]) < 2.4));
    }
    out
}

/// The value of q nearest to v_; v_ itself if there is none.
pub fn nearest(v_: f64, q: &[f64]) -> f64 {
    q.iter().copied().reduce(|a, b| if (b - v_).abs() < (a - v_).abs() { b } else { a }).unwrap_or(v_)
}

/// Break up the rear right part of a gable_roof of the same measures, row by row along the joints, so that no
/// sliver of slate is left. slope = (at the eave, at the ridge): how far from the back the slope is gone. wall: how
/// much of the gable wall is gone, from its right end.
pub fn fade_gable(
    cfg: &Cfg,
    m: &Manifold,
    r: [f64; 4],
    z: f64,
    h: f64,
    rng: &mut Rng,
    n: i64,
    over: f64,
    bow: f64,
    slope: [f64; 2],
    wall: f64,
    joints: &Joints,
    t: f64,
) -> Manifold {
    let lap = cfg.pick(0.75, 0.95);
    let (xc, hw) = ((r[0] + r[1]) / 2.0, (r[1] - r[0]) / 2.0);
    let gx = |q: f64| 0.5 + (hw + over - 0.5) * (1.0 - q).powf(bow);
    let e =
        [vec![z - 4.0], (1..n).map(|k| z + over + h * k as f64 / n as f64 - lap).collect::<Vec<_>>(), vec![z + h + over + 30.0]]
            .concat();
    let (mut cut, mut top) = (Vec::new(), 0.0);
    let end = r[3] + 9.0;
    for (k, (c, both)) in row_cutters(&gx, z, h, n, over, t, hw - T - 1.5, lap, n).into_iter().enumerate() {
        let stagger = if k % 2 == 1 { 1.9 } else { -1.9 } * rng.uniform(0.5, 1.0);
        let d = (slope[0] + (slope[1] - slope[0]) * k as f64 / (n - 1) as f64 + stagger).max(2.4);
        top = nearest(r[3] - d, &joints[&(1, k)]);
        for s in if both { &[1.0, -1.0][..] } else { &[1.0] } {
            cut.push(hull_points(&c.iter().flat_map(|&[a, b]| [top, end].map(|y| v(xc + s * a, y, b))).collect::<Vec<_>>()));
        }
        let x = xc + hw - wall + rng.uniform(-1.0, 1.0);
        cut.push(bx(x, xc + 60.0, r[3] - T - 0.7, end, e[k] - 0.01, e[k + 1] + 0.01));
    }
    // the ridge roll
    cut.push(bx(xc - 60.0, xc + 60.0, top, end, z + h + over - 2.4, z + h + over + 30.0));
    largest(diff(m, &cut))
}

/// Row of slender upright crystals from p to q = (x, y), tallest at the fraction `peak` of the way.
pub fn crystal_row(
    cfg: &Cfg,
    p: [f64; 2],
    q: [f64; 2],
    z: f64,
    rng: &mut Rng,
    n: i64,
    h: [f64; 2],
    r: [f64; 2],
    peak: f64,
) -> Manifold {
    let mut out = Vec::new();
    for k in 0..n {
        let t = (k as f64 + 0.5) / n as f64;
        let e = 1.0 - ((t - peak).abs() / peak.max(1.0 - peak)).min(1.0);
        let hh = h[0] + (h[1] - h[0]) * e * rng.uniform(0.8, 1.0) + (if k % 2 != 0 { 0.9 } else { 0.0 });
        out.push(crystal(
            cfg,
            p[0] + (q[0] - p[0]) * t,
            p[1] + (q[1] - p[1]) * t,
            z,
            r[0] + (r[1] - r[0]) * e,
            hh,
            rng.uniform(0.0, 5.0),
            rng.uniform(0.0, 360.0),
            15.0,
        ));
    }
    union(&out)
}

/// Eight-pointed faceted star on a tapering stem.
pub fn star_finial(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let c = z + h + r;
    let e = cfg.pick(0.18, 0.42);
    let mut out =
        vec![lathe(cfg, &[[0.0, -0.8], [1.2, -0.8], [0.65, h * 0.6], [0.65, h + r * 0.6], [0.0, h + r * 0.6]], x, y, z, 16)];
    for k in 0..8 {
        let a = (45.0 * k as f64).to_radians();
        let r_ = r * (if k % 2 == 0 { 1.0 } else { 0.68 });
        let w = r * 0.3;
        let (d, s) = (v(a.sin(), 0.0, a.cos()), v(a.cos(), 0.0, -a.sin()));
        let o = v(x, y, c);
        out.push(hull_points(
            &[
                [-1.0, 1.0].into_iter().map(|i| o + s * w * i).collect::<Vec<_>>(),
                [-1.0, 1.0].into_iter().map(|j| o + v(0.0, j * w * 1.1, 0.0)).collect::<Vec<_>>(),
                vec![o - d * w],
                [-1.0, 1.0]
                    .into_iter()
                    .flat_map(|i| [-1.0, 1.0].into_iter().map(move |j| o + d * r_ + s * e * i + v(0.0, e * j, 0.0)))
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        ));
    }
    union(&out)
}

/// Star lantern that hangs from the origin, 7.6 mm long.
pub fn lantern_body(cfg: &Cfg, s: f64) -> Manifold {
    let (r, b) = (cfg.pick(0.55, 0.7), 1.75 * s);
    let prof = [
        [0.0, -7.6],
        [0.35, -7.6],
        [b * 1.1, -5.9],
        [b * 1.1, -5.5],
        [b * 0.86, -5.2],
        [b * 0.86, -3.2],
        [b * 1.15, -2.9],
        [b * 1.15, -2.5],
        [b * 0.5, -1.4],
        [r, -1.0],
        [r, 0.2],
        [0.0, 0.2],
    ];
    let mut out = vec![lathe(cfg, &prof, 0.0, 0.0, 0.0, 24)];
    out.extend([0.0, 90.0, 180.0, 270.0].into_iter().map(|a| {
        turn(&upright(&star(cfg, 1.25 * s, 4, 0.4), -b * 0.86 - 0.4, 0.0), 0.0, 0.0, a).translate(0.0, 0.0, -4.2)
    }));
    union(&out)
}

/// Star lantern hanging from a scrolled bracket on a front face at (x, y); z = height of the bracket.
pub fn lantern(cfg: &Cfg, x: f64, y: f64, z: f64, reach: f64, ang: f64, s: f64) -> Manifold {
    let r = cfg.pick(0.55, 0.7);
    let yy = -reach;
    let mut out = vec![
        wisp(
            cfg,
            &[v(0.0, 0.5, -3.4), v(0.0, -reach * 0.35, -1.6), v(0.0, -reach * 0.75, -0.2), v(0.0, yy, 0.0)],
            r * 1.25,
            r,
            10,
        ),
        wisp(cfg, &[v(0.0, 0.5, 0.0), v(0.0, -reach * 0.5, 0.35), v(0.0, yy - 0.3, 0.0)], r * 1.25, r, 10),
        bx(-1.1, 1.1, -0.6, 0.5, -4.4, 1.2),
    ];
    out.push(lantern_body(cfg, s).translate(0.0, yy, 0.0));
    union(&out).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Slim shaft on the ground, h high, with a star on top and a hanging lantern in each of the directions `angs` (0 = front).
pub fn lamp_post(cfg: &Cfg, x: f64, y: f64, h: f64, angs: &[f64]) -> Manifold {
    let mut m = vec![lathe(
        cfg,
        &[[0.0, -0.4], [2.6, -0.4], [2.6, 1.0], [1.4, 2.4], [1.25, h - 1.4], [1.9, h - 0.6], [1.9, h + 0.4], [0.0, h + 0.4]],
        x,
        y,
        PH,
        24,
    )];
    m.extend(angs.iter().map(|&a| {
        let p = polar(x, y, 1.0, a);
        lantern(cfg, p[0], p[1], PH + h - 5.0, 4.0, a, 1.0)
    }));
    m.push(star_finial(cfg, x, y, PH + h + 0.3, 2.4, 0.8));
    union(&m)
}

/// Chimney piece for an inner wall, face-local (the room towards -y), standing on z = 0: pointed fire arch with pale
/// flames that end in scrolls, a shelf and a star.
pub fn pale_hearth(cfg: &Cfg, w: f64, h: f64, dep: f64) -> Manifold {
    let (ow, oh) = (w - 4.6, h * 0.62);
    let m = hull_points(
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|s| {
                [v(w / 2.0, 0.4, -0.3), v(w / 2.0, -dep, -0.3), v(w / 2.0, -dep, h - 2.0), v(w / 2.0, 0.4, h - 2.0)]
                    .into_iter()
                    .map(move |V3([q, y, z])| v(s * q, y, z))
            })
            .collect::<Vec<_>>(),
    );
    let hood = hull_points(
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|s| {
                [v(w / 2.0, 0.4, h), v(w / 2.0, -dep, h), v(w * 0.3, 0.4, h + 9.0), v(w * 0.3, -1.0, h + 9.0)]
                    .into_iter()
                    .map(move |V3([q, y, z])| v(s * q, y, z))
            })
            .collect::<Vec<_>>(),
    );
    let shelf = hull_points(
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|s| {
                [
                    v(w / 2.0, 0.4, h - 2.6),
                    v(w / 2.0, -dep, h - 2.6),
                    v(w / 2.0 + 0.9, 0.4, h - 1.4),
                    v(w / 2.0 + 0.9, -dep - 0.9, h - 1.4),
                    v(w / 2.0 + 0.9, 0.4, h),
                    v(w / 2.0 + 0.9, -dep - 0.9, h),
                ]
                .into_iter()
                .map(move |V3([q, y, z])| v(s * q, y, z))
            })
            .collect::<Vec<_>>(),
    );
    let m = diff(&union(&[m.clone(), hood, shelf]), &[pointed_shape(cfg, 0.0, 0.4, ow, oh, -dep - 2.0, -0.5, 0.0, None)]);
    let mut out = vec![
        m,
        ring(cfg, 0.0, 0.4, ow, oh, -dep - 0.5, -dep + 0.4, -0.02, 1.0),
        upright(&star(cfg, 1.9, 8, 0.4), -dep - 0.45, -dep + 0.4).translate(0.0, 0.0, h - 4.2),
    ];
    for [x, q] in [[-1.7, 4.2], [0.2, 6.4], [1.9, 3.8]] {
        out.push(horn(
            cfg,
            &[v(x, -dep * 0.5, 0.0), v(x - 0.5, -dep * 0.55, q * 0.4), v(x + 0.4, -dep * 0.5, q * 0.75), v(x, -dep * 0.5, q)],
            1.25,
            cfg.pick(0.4, 0.55),
            0,
            12,
            1.0,
        ));
    }
    out.push(&cyl(0.0, -dep * 0.5, -0.2, 2.6, 0.9, 20) ^ &bx(-3.0, 3.0, -dep, 0.4, -1.0, 3.0));
    union(&out)
}

/// Cosine and tangent of 22.5 degrees: an octagon of apothem a has the corner radius a / C8 and half sides a * T8.
pub const C8: f64 = 0.9238795325112867;
pub const T8: f64 = 0.41421356237309503;
/// half size of a 2- and a 3-square plate, less a hair
pub const LIM2: f64 = 25.3;

/// Openings of a storey as (solid, cutter), by face.
pub type Faces = [(&'static str, Vec<(Manifold, Manifold)>)];

/// The solids of all openings, placed on the outer faces of r.
pub fn tracery(faces: &Faces, r: [f64; 4]) -> Vec<Manifold> {
    faces.iter().flat_map(|(f, o)| o.iter().map(|(s, _)| outer(s, f, r))).collect()
}

/// Ashlar wall shell on the rectangle r from the floor z0 to z1. faces: {face: [(solid, cutter)]}. The outer
/// blocks stop at the surrounds, the inner faces carry joints. Returns (shell, dress, cutters).
pub fn walls(
    cfg: &Cfg,
    r: [f64; 4],
    z0: f64,
    z1: f64,
    faces: &Faces,
    rng: &mut Rng,
    skip_inner: &[&str],
) -> (Manifold, Vec<Manifold>, Vec<Manifold>) {
    let inn = inset(r, T);
    let m = &bx(r[0], r[1], r[2], r[3], z0, z1) - &bx(inn[0], inn[1], inn[2], inn[3], z0 - 1.0, z1 + 1.0);
    let mut dress = Vec::new();
    let mut cuts = Vec::new();
    let mut joints = Vec::new();
    for f in ["front", "right", "back", "left"] {
        let ops = face_ops(faces, f);
        let cu = ops.iter().map(|(_, c)| outer(c, f, r)).collect::<Vec<_>>();
        cuts.extend(cu.clone());
        let so = ops.iter().map(|(s, _)| outer(s, f, r)).collect::<Vec<_>>();
        let blocks = outer(&ashlar(cfg, length(f, r), z0, z1, rng, [3.5, 4.3], [5.0, 9.0], true, [0.12, 0.4]), f, r);
        dress.push(diff(&blocks, &[cu.clone(), so.clone()].concat()));
        dress.extend(so);
        if !skip_inner.contains(&f) {
            let j = courses(cfg, length(f, inn), z0 + 0.4, z1 - 3.4, rng, 0.35, [3.5, 4.3], [5.5, 9.0]);
            // no joint close under a sill
            let low = cu.iter().map(|c| c.translate(0.0, 0.0, -1.3)).collect();
            joints.push(diff(&inner(&j, f, inn), &[low, cu].concat()));
        }
    }
    (diff(&m, &joints), dress, cuts)
}

/// Flight of n broad steps that rises towards +y, with rounded nosings.
pub fn steps(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64, n: i64) -> Manifold {
    let (mut out, h) = (Vec::new(), cfg.pick(1.0, 1.35));
    for k in 0..n {
        let (ya, z) = (y0 + (y1 - y0) * k as f64 / n as f64, z0 + (z1 - z0) * (k + 1) as f64 / n as f64);
        out.extend([
            bx(x0 + 0.3, x1 - 0.3, ya + 0.4, y1, z0 - 1.0, z),
            hull_points(
                &[x0, x1]
                    .into_iter()
                    .flat_map(|x| {
                        [[ya + 0.4, z - h], [ya, z - h + 0.4], [ya, z], [y1, z], [y1, z - h]]
                            .into_iter()
                            .map(move |[y, q]| v(x, y, q))
                    })
                    .collect::<Vec<_>>(),
            ),
        ]);
    }
    union(&out)
}

pub fn round_table(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let top = cfg.fdm_min(1.0, 1.3);
    lathe(cfg, &[[0.0, -0.3], [2.2, -0.3], [1.1, 1.4], [0.95, h - top - r + 1.0], [r, h - top], [r, h], [0.0, h]], x, y, z, 36)
}

/// Globe of the planes in a ring stand.
pub fn globe(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let w = cfg.pick(0.6, 0.8);
    let ring = (&cyl_y(0.0, 0.0, r + w + 0.15, -w, w, cfg.seg(32)) - &cyl_y(0.0, 0.0, r - 0.25, -2.0, 2.0, cfg.seg(32)))
        .translate(x, y, z + r + 2.0);
    union(&[
        lathe(cfg, &[[0.0, -0.2], [1.5, -0.2], [0.7, 1.0], [0.7, 2.2], [0.0, 2.2]], x, y, z, 20),
        ball(cfg, x, y, z + r + 2.0, r, [1.0, 1.0, 1.0], 28),
        ring,
    ])
}

pub fn oct(x: f64, y: f64, a: f64, z0: f64, z1: f64, a2: Option<f64>) -> Manifold {
    cylinder(z1 - z0, a / C8, a2.unwrap_or(a) / C8, 8).rotate(0.0, 0.0, 22.5).translate(x, y, z0)
}

/// Candlestick with three candles, h high, its arms s long.
pub fn candles(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, s: f64) -> Manifold {
    let r = cfg.pick(0.55, 0.8);
    let mut out = vec![
        lathe(cfg, &[[0.0, -0.2], [1.3, -0.2], [0.6, 0.8], [0.6, h * 0.55], [0.0, h * 0.55]], x, y, z, 16),
        bx(x - s - r, x + s + r, y - r, y + r, z + h * 0.5, z + h * 0.5 + 2.0 * r),
    ];
    for [q, e] in [[-s, 0.0], [0.0, 0.9], [s, 0.0]] {
        out.extend([
            cyl(x + q, y, z + h * 0.5, r, h * 0.42 + e, 14),
            ball(cfg, x + q, y, z + h * 0.92 + e + 0.3, r, [1.0, 1.0, 1.5], 12),
        ]);
    }
    union(&out)
}

/// Ridge on the wall heads of r (45-degree flanks) that locates the storey above; g: clearance of its groove.
pub fn key_ridge(r: [f64; 4], z: f64, g: f64) -> Manifold {
    let (w, h) = (0.45 + g, 0.8 + g);
    let c = inset(r, T / 2.0);
    let mut out = Vec::new();
    for V3([a, b, ax]) in [v(c[0], c[1], 0.0), v(c[2], c[3], 1.0)] {
        for q in if ax == 0.0 { c[2..].to_vec() } else { c[..2].to_vec() } {
            // the middle of every wall only
            let e = 0.38 * (b - a);
            let (p, k0, k1) = ([a + e - g, b - e + g], a + e - g + h, b - e + g - h);
            let pts = vec![
                v(p[0], q - w, z - 0.05),
                v(p[0], q + w, z - 0.05),
                v(p[1], q - w, z - 0.05),
                v(p[1], q + w, z - 0.05),
                v(k0, q, z + h),
                v(k1, q, z + h),
            ];
            out.push(hull_points(
                &pts.iter().copied().map(|V3([x, y, k])| if ax == 0.0 { v(x, y, k) } else { v(y, x, k) }).collect::<Vec<_>>(),
            ));
        }
    }
    union(&out)
}

/// Winding stair round a post: treads whose undersides rise at 45 degrees from the post.
pub fn spiral_stair(cfg: &Cfg, x: f64, y: f64, z0: f64, z1: f64, r: f64, start: f64, step: f64, rise: f64, hand: f64) -> Manifold {
    let n = (((z1 - z0) / rise).round_ties_even() as i64).max(2);
    let dz = (z1 - z0) / n as f64;
    // each tread rests on the one below
    let e = dz + 0.6;
    let mut out = vec![cyl(x, y, z0 - 0.3, 1.5, z1 - z0 + 0.3, cfg.seg(24))];
    for k in 0..n {
        let a = start + hand * step * k as f64;
        let zt = z0 + dz * (k + 1) as f64;
        let mut p = Vec::new();
        for b in [-step * 0.62, step * 0.62] {
            let q = polar(0.0, 0.0, r, b);
            p.extend([
                up(q, zt),
                up(q, (z0 - 0.3).max(zt - e)),
                up(scale2(q, 0.1), zt),
                up(scale2(q, 0.1), (z0 - 0.3).max(zt - e - r * 0.8)),
            ]);
        }
        p.extend([up(polar(0.0, 0.0, r, 0.0), zt), up(polar(0.0, 0.0, r, 0.0), (z0 - 0.3).max(zt - e))]);
        out.push(turn(&hull_points(&p), x, y, a));
    }
    union(&out)
}

/// Lift-off eight-sided spire for an octagonal room of outer apothem a (flat sides to the axes) and wall head z:
/// concave slate faces, ribs on the hips, seat ring and hollow. Its top is at z + over + H.
pub fn spire_roof(
    cfg: &Cfg,
    x: f64,
    y: f64,
    a: f64,
    z: f64,
    h: f64,
    rng: &mut Rng,
    n: i64,
    over: f64,
    bow: f64,
    t: f64,
    joints: &mut Joints,
) -> Manifold {
    let lap = cfg.pick(0.75, 0.95);
    let gx = |q: f64| 0.7 + (a + over - 0.7) * (1.0 - q).powf(bow);
    let (line, quads) = rows(cfg, &gx, h, n, lap);
    let prof = [
        vec![[0.0, 0.0], [a, 0.0], [a + over + lap, over + lap], [a + over + lap, over + lap + cfg.pick(0.5, 0.7)]],
        line[2..].iter().map(|[p, q]| [*p, q + over]).collect(),
        vec![[0.7, h + over], [0.0, h + over]],
    ]
    .concat();
    let oct = |p: &[[f64; 2]]| {
        revolve(&section(&p.iter().copied().map(|[p_, q]| [p_ / C8, q]).collect::<Vec<_>>()), 8)
            .rotate(0.0, 0.0, 22.5)
            .translate(x, y, z)
    };
    let m = vec![
        oct(&prof),
        oct(&[[0.0, -3.0], [a - T - CLEAR, -3.0], [a - T - CLEAR, -SEAT], [a - T + SEAT - CLEAR, 0.02], [0.0, 0.02]]),
    ];
    let (mut cu, gw) = (Vec::new(), cfg.pick(0.17, 0.28));
    for k in 0..n as usize {
        let q = quads[k].iter().map(|[p, w]| [-p, w + over + z]).collect::<Vec<_>>();
        // at the top of the row, where it is narrowest
        let l = 2.0 * gx((k + 1) as f64 / n as f64) * (PI / 8.0).tan();
        for f in 0..8 {
            let mut u = -l / 2.0 + 1.3 + rng.uniform(0.0, 2.4);
            let row = joints.entry((f, k)).or_default();
            while u < l / 2.0 - 1.3 {
                row.push(u);
                cu.push(turn(&prism(&q, u - gw, u + gw), x, y, 45.0 * f as f64));
                u += rng.uniform(3.4, 5.2);
            }
        }
    }
    let hollow = [vec![[0.0, -5.0]], core(&gx, h, over, t, a - T - 1.7)].concat();
    let m = diff(&diff(&union(&m), &cu), &[oct(&hollow)]);
    let rr = cfg.pick(0.6, 0.7);
    let mut ribs = Vec::new();
    for f in 0..8 {
        let p = linspace(0.0, 1.0, 13)
            .map(|q| up(polar(x, y, (gx(q) + lap * 0.75) / C8, (45 * f) as f64 + 22.5), z + over + h * q))
            .collect::<Vec<_>>();
        let b = p.iter().copied().map(|p_| ball(cfg, p_[0], p_[1], p_[2], rr, [1.0, 1.0, 1.0], 10)).collect::<Vec<_>>();
        ribs.extend(b[..b.len() - 1].iter().zip(&b[1..]).map(|(p_, q)| hull(&[p_.clone(), q.clone()])));
        ribs.push({
            let p = polar(x, y, (a + over) / C8 - 0.9, (45 * f) as f64 + 22.5);
            crystal(cfg, p[0], p[1], z + over + 0.9, 0.95, 5.2, 0.0, 0.0, 0.0)
        });
    }
    union(&[vec![m], ribs].concat())
}
