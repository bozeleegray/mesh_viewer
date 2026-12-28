//! Fallen City and Sewers, from `village/ruin_kit.py`: broken walls, paving, rubble, columns, timbers, growth and the
//! sewer tile. A face runs along x, y is the depth into the wall (0 = outer face), z is up.
use crate::geom::{V3, interp, linspace, v};
use crate::kits::village::{
    self, T, arange, bevel_plate, bounds, bx, cone, cyl, cyl_y, diff, linspace_open, relief_slab, section, sphere, union,
};
use crate::kits::village_masonry::ashlar_texture;
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// Top of the ground plate.
pub const PH: f64 = 2.0;
/// Height of the walls of the ground storey (10 courses resin, 8 courses FDM).
pub const STOREY: f64 = 36.0;
/// Top of a sewer's walkways.
pub const SEWER_WALK: f64 = 8.0;
/// Bed of a sewer's channel.
pub const SEWER_BED: f64 = 3.0;
/// Bar, end radius and reach of the clip that joins two sewer tiles (`village_join::dogbone_clip`).
pub const SEWER_CLIP: [f64; 3] = [2.0, 1.7, 3.6];

/// Big box over the half-space above the plane through p with the normal n.
pub fn halfspace_cut(p: V3, n: V3, size: f64) -> Manifold {
    let n = n.unit();
    let tilt = n[0].hypot(n[1]).atan2(n[2]).to_degrees();
    let turn = n[1].atan2(n[0]).to_degrees();
    village::at(&bx(-size, size, -size, size, 0.0, 2.0 * size).rotate(0.0, tilt, 0.0).rotate(0.0, 0.0, turn), p)
}

/// Small pits and larger spalls in the given points of a surface. Resin only.
pub fn pits_spalls(cfg: &Cfg, pits: &[V3], spalls: &[V3], rng: &mut Rng, rs: f64) -> Vec<Manifold> {
    if cfg.fdm {
        return Vec::new();
    }
    let mut out: Vec<Manifold> = pits.iter().map(|&p| village::at(&sphere(rng.uniform(0.3, 0.5), 8), p)).collect();
    for &p in spalls {
        let r = rng.uniform(1.0, 1.6) * rs;
        let (b, c) = (r * rng.uniform(0.7, 1.0), r * rng.uniform(0.6, 0.9));
        out.push(village::at(&sphere(1.0, 10).scale(r, b, c), p));
    }
    out
}

/// Height of a course: 3.6 mm resin, 4.5 mm FDM (both divide `STOREY`).
pub fn course(cfg: &Cfg) -> f64 {
    cfg.pick(3.6, 4.5)
}

/// Number of whole courses nearest to a height h.
pub fn courses(cfg: &Cfg, h: f64) -> i64 {
    ((h / course(cfg)).round_ties_even() as i64).max(1)
}

/// Width of a joint.
pub fn gap(cfg: &Cfg) -> f64 {
    cfg.pick(0.35, 0.55)
}

/// An unglazed opening, centered on u with its foot at z0. A door has no sill.
#[derive(Clone, Copy, Default)]
pub struct Hole {
    pub u: f64,
    pub z0: f64,
    pub w: f64,
    pub h: f64,
    pub arch: bool,
    pub door: bool,
}

fn arch_shape(cfg: &Cfg, o: Hole, y0: f64, y1: f64, grow: f64) -> Manifold {
    let zs = o.z0 + o.h - o.w / 2.0;
    union(&[
        bx(o.u - o.w / 2.0 - grow, o.u + o.w / 2.0 + grow, y0, y1, o.z0, zs),
        cyl_y(o.u, zs, o.w / 2.0 + grow, y0, y1, cfg.seg(48)),
    ])
}

/// Cutter for an opening in a wall of thickness t.
pub fn op_cut(cfg: &Cfg, o: Hole, t: f64) -> Manifold {
    if o.arch {
        return arch_shape(cfg, o, -3.0, t + 3.0, 0.0);
    }
    bx(o.u - o.w / 2.0, o.u + o.w / 2.0, -3.0, t + 3.0, o.z0, o.z0 + o.h)
}

/// Dressed stone round an opening on both faces: jambs, arch ring or cracked lintel, and a sill unless it is a door.
pub fn op_dress(cfg: &Cfg, o: Hole, t: f64) -> Manifold {
    let Hole { u, z0, w, h, arch, door } = o;
    let mut out = Vec::new();
    for (ya, yb) in [(-0.6, 0.3), (t - 0.3, t + 0.5)] {
        if arch {
            let inner = arch_shape(cfg, Hole { z0: z0 - 1.0, h: h + 1.0, ..o }, ya - 1.0, yb + 1.0, 0.0);
            out.push(diff(&arch_shape(cfg, o, ya, yb, 1.8), &[inner]));
        } else {
            let g = cfg.pick(0.2, 0.3);
            let frame = bx(u - w / 2.0 - 1.8, u + w / 2.0 + 1.8, ya, yb, z0, z0 + h + 2.6);
            let crack =
                bx(-g, g, ya - 1.0, yb + 1.0, -4.0, 4.0).rotate(0.0, 24.0, 0.0).translate(u + w * 0.17, 0.0, z0 + h + 1.3);
            out.push(diff(&frame, &[bx(u - w / 2.0, u + w / 2.0, ya - 1.0, yb + 1.0, z0 - 1.0, z0 + h), crack]));
        }
        if !door {
            let (y0, y1) = if ya < 0.0 { (ya - 0.6, yb) } else { (ya, yb + 0.4) };
            out.push(bx(u - w / 2.0 - 2.2, u + w / 2.0 + 2.2, y0, y1, z0 - 1.4, z0));
        }
    }
    union(&out)
}

fn op_clear(cfg: &Cfg, o: Hole) -> Manifold {
    let [x0, _, z0, x1, _, z1] = bounds(&op_cut(cfg, o, T));
    bx(x0 - 1.6, x1 + 1.6, -5.0, 9.0, z0 - 1.2, z1 + if o.arch { 1.6 } else { 2.4 })
}

/// Steps [a, b, top] that follow the profile [a, z], with their tops on whole courses.
fn steps(a0: f64, a1: f64, prof: &[[f64; 2]], z0: f64, z1: f64, rng: &mut Rng, width: [f64; 2], c: f64) -> Vec<[f64; 3]> {
    let mut ps = prof.to_vec();
    ps.sort_by(|p, q| p[0].total_cmp(&q[0]).then(p[1].total_cmp(&q[1])));
    let (xs, zs): (Vec<f64>, Vec<f64>) = ps.iter().map(|p| (p[0], p[1])).unzip();
    let (mut out, mut a) = (Vec::new(), a0);
    while a < a1 - 1e-6 {
        let mut b = (a + rng.uniform(width[0], width[1])).min(a1);
        if a1 - b < width[0] {
            b = a1;
        }
        let z = interp((a + b) / 2.0, &xs, &zs);
        out.push([a, b, z0 + c * ((z - z0) / c).round_ties_even().max(0.0).min(((z1 - z0) / c).round_ties_even())]);
        a = b;
    }
    out
}

/// Boxes that take a wall u0..u1 down to the profile in whole blocks. half: chance that a step also loses the outer or
/// inner half of its top block.
pub fn step_cuts(
    cfg: &Cfg,
    u0: f64,
    u1: f64,
    prof: &[[f64; 2]],
    z0: f64,
    z1: f64,
    rng: &mut Rng,
    t: f64,
    width: Option<[f64; 2]>,
    half: Option<f64>,
) -> Vec<Manifold> {
    let c = course(cfg);
    let half = half.unwrap_or(cfg.pick(0.35, 0.0)); // FDM: no fins half a wall thick
    let mut cuts = Vec::new();
    for [a, b, top] in steps(u0, u1, prof, z0, z1, rng, width.unwrap_or(cfg.choose([3.0, 5.6], [3.6, 6.2])), c) {
        if top < z1 - 0.01 {
            let (a_, b_) = (if a <= u0 { a - 2.0 } else { a }, if b >= u1 { b + 2.0 } else { b });
            cuts.push(bx(a_, b_, -4.0, t + 4.0, top, z1 + 20.0));
            if top > z0 + c * 1.5 && rng.unit() < half {
                let (ya, yb) = if rng.unit() < 0.5 { (-4.0, t / 2.0) } else { (t / 2.0, t + 4.0) };
                cuts.push(bx(a_, b_, ya, yb, top - c, z1 + 20.0));
            }
        }
    }
    cuts
}

/// Straight ruined wall of length l centered on x = 0, n courses from z0. prof: broken top [u, z] (empty = whole).
/// cracks: lines [u, z] cut into both faces. inset: how much shorter the inner face is at each end.
pub fn wall(
    cfg: &Cfg,
    l: f64,
    z0: f64,
    n: i64,
    rng: &mut Rng,
    prof: &[[f64; 2]],
    ops: &[Hole],
    parity: i64,
    t: f64,
    inset: f64,
    cracks: &[Vec<[f64; 2]>],
    quoins: bool,
) -> Manifold {
    let c = course(cfg);
    let z1 = z0 + n as f64 * c;
    let body = bx(-l / 2.0, l / 2.0, 0.0, t, z0, z1);
    let clear: Vec<Manifold> = ops.iter().map(|&o| op_clear(cfg, o)).collect();
    let outer = ashlar_texture(cfg, l, z0, z1, rng, parity, quoins, true, Some([c, c]), cfg.choose([6.0, 8.5], [8.5, 12.0]));
    let inner = ashlar_texture(
        cfg,
        l - 2.0 * inset,
        z0,
        z1,
        rng,
        parity,
        false,
        false,
        Some([c, c]),
        cfg.choose([5.0, 9.0], [8.5, 13.0]),
    );
    let mut parts = vec![
        diff(&body, &ops.iter().map(|&o| op_cut(cfg, o, t)).collect::<Vec<_>>()),
        diff(&outer, &clear),
        diff(&inner.rotate(0.0, 0.0, 180.0).translate(0.0, t, 0.0), &clear),
    ];
    parts.extend(ops.iter().map(|&o| op_dress(cfg, o, t)));
    let mut cuts = if prof.is_empty() { Vec::new() } else { step_cuts(cfg, -l / 2.0, l / 2.0, prof, z0, z1, rng, t, None, None) };
    for pts in cracks {
        cuts.extend([crack(cfg, pts, 0.0, 0.7), crack(cfg, pts, t, 0.7)]);
    }
    diff(&union(&parts), &cuts)
}

/// Cutter for a zig-zag crack through the points [u, z] of the face at y.
pub fn crack(cfg: &Cfg, pts: &[[f64; 2]], y: f64, dep: f64) -> Manifold {
    let w = cfg.pick(0.45, 0.6);
    let part = |q: &[[f64; 2]]| {
        let (dx, dz) = (q[1][0] - q[0][0], q[1][1] - q[0][1]);
        bx(-w / 2.0, dx.hypot(dz) + w / 2.0, y - dep, y + dep, -w / 2.0, w / 2.0)
            .rotate(0.0, -dz.atan2(dx).to_degrees(), 0.0)
            .translate(q[0][0], 0.0, q[0][1])
    };
    union(&pts.windows(2).map(part).collect::<Vec<_>>())
}

/// Sector of a ring between the radii r0 and r1 and the angles a0 and a1 (degrees) about the z axis.
pub fn sector(cfg: &Cfg, r0: f64, r1: f64, a0: f64, a1: f64, z0: f64, z1: f64) -> Manifold {
    let n = ((((a1 - a0) / cfg.pick(2.5, 3.0)).ceil() as i64 + 1).max(2)) as usize;
    let an: Vec<f64> = linspace(a0, a1, n).map(f64::to_radians).collect();
    let mut poly: Vec<[f64; 2]> = an.iter().map(|a| [r1 * a.cos(), r1 * a.sin()]).collect();
    poly.extend(an.iter().rev().map(|a| [r0 * a.cos(), r0 * a.sin()]));
    Manifold::extrude(&section(&poly), z1 - z0).translate(0.0, 0.0, z0)
}

/// Round ruined wall about the z axis from angle a0 to a1, with blocks standing proud on both faces and a broken top
/// from prof [angle, z]. clear: solids kept free of blocks. cuts: openings.
pub fn round_wall(
    cfg: &Cfg,
    ro: f64,
    z0: f64,
    n: i64,
    rng: &mut Rng,
    prof: &[[f64; 2]],
    a0: f64,
    a1: f64,
    t: f64,
    block: Option<f64>,
    clear: &[Manifold],
    cuts: &[Manifold],
) -> Manifold {
    let c = course(cfg);
    let z1 = z0 + n as f64 * c;
    let r = ro - t;
    let g = gap(cfg);
    let whole = a1 - a0 >= 359.9;
    let block = block.unwrap_or(cfg.pick(7.4, 11.0));
    let mut stones = Vec::new();
    for k in 0..n {
        let (za, zb) = (z0 + k as f64 * c + g / 2.0, z0 + (k + 1) as f64 * c - g / 2.0);
        for (rr, lo, hi) in [(ro, -0.3, 0.2), (r, -0.2, 0.3)] {
            let m = (((a1 - a0).to_radians() * rr / block).round_ties_even() as i64).max(1);
            let st = (a1 - a0) / m as f64;
            let off = if k % 2 != 0 { 0.5 } else { 0.0 } * st + rng.uniform(-0.1, 0.1) * st;
            let ga = (g / rr).to_degrees() / 2.0;
            for j in -1..=m {
                let (mut b0, mut b1) = (a0 + off + j as f64 * st + ga, a0 + off + (j + 1) as f64 * st - ga);
                if !whole {
                    (b0, b1) = (b0.max(a0), b1.min(a1));
                } else if j < 0 {
                    continue;
                }
                if (b1 - b0).to_radians() * rr > 1.8 {
                    stones.push(sector(cfg, rr + lo, rr + hi, b0, b1, za, zb));
                }
            }
        }
    }
    let ring = if whole {
        diff(&cyl(0.0, 0.0, z0, ro, z1 - z0, cfg.seg(128)), &[cyl(0.0, 0.0, z0 - 1.0, r, z1 - z0 + 2.0, cfg.seg(128))])
    } else {
        sector(cfg, r, ro, a0, a1, z0, z1)
    };
    let mut brk = Vec::new();
    if !prof.is_empty() {
        let w = cfg.choose([3.4, 5.8], [4.0, 6.4]).map(|x: f64| (x / ro).to_degrees());
        for [a, b, top] in steps(a0, a1, prof, z0, z1, rng, w, c) {
            if top < z1 - 0.01 {
                brk.push(sector(cfg, r - 3.0, ro + 3.0, a, b + 0.01, top, z1 + 20.0));
                if top > z0 + 1.5 * c && rng.unit() < cfg.pick(0.35, 0.0) {
                    let (ra, rb) = if rng.unit() < 0.5 { (r - 3.0, ro - t / 2.0) } else { (ro - t / 2.0, ro + 3.0) };
                    brk.push(sector(cfg, ra, rb, a, b + 0.01, top - c, z1 + 20.0));
                }
            }
        }
    }
    diff(&union(&[diff(&ring, cuts), diff(&union(&stones), &[clear, cuts].concat())]), &brk)
}

/// Slab with its top at z1 paved in irregular flags: joints `dep` deep, a share of the flags sunk and a share cracked.
pub fn flags(
    cfg: &Cfg,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    z0: f64,
    z1: f64,
    rng: &mut Rng,
    size: f64,
    sunk: f64,
    cracks: f64,
    dep: Option<f64>,
) -> Manifold {
    let dep = dep.unwrap_or(cfg.pick(0.4, 0.45));
    let g = gap(cfg);
    let (size, cracks) = (size * cfg.pick(1.0, 1.35), cracks * cfg.pick(1.0, 0.5));
    let mut cuts = Vec::new();
    let ys: Vec<f64> = linspace(y0, y1, (((y1 - y0) / size).round_ties_even() as i64 + 1).max(2) as usize).collect();
    for (j, y) in ys.windows(2).enumerate() {
        let (ya, yb) = (y[0], y[1]);
        if j > 0 {
            cuts.push(bx(x0 - 1.0, x1 + 1.0, ya - g / 2.0, ya + g / 2.0, z1 - dep, z1 + 1.0));
        }
        let mut x = x0 + rng.uniform(0.35, 1.0) * size;
        let mut prev = x0;
        loop {
            let last = x > x1 - 0.35 * size;
            let xb = if last { x1 } else { x };
            if !last {
                cuts.push(bx(xb - g / 2.0, xb + g / 2.0, ya, yb, z1 - dep, z1 + 1.0));
            }
            let q = rng.unit();
            if q < sunk {
                cuts.push(bx(prev, xb, ya, yb, z1 - dep, z1 + 1.0));
            } else if q < sunk + cracks && xb - prev > 3.5 {
                let a = [prev, rng.uniform(ya + 1.0, yb - 1.0)];
                let b = [(prev + xb) / 2.0 + rng.uniform(-1.0, 1.0), rng.uniform(ya + 1.0, yb - 1.0)];
                let c = [xb, rng.uniform(ya + 1.0, yb - 1.0)];
                for (p, q) in [(a, b), (b, c)] {
                    let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
                    let line = bx(0.0, dx.hypot(dy), -g / 2.0, g / 2.0, z1 - dep, z1 + 1.0);
                    cuts.push(line.rotate(0.0, 0.0, dy.atan2(dx).to_degrees()).translate(p[0], p[1], 0.0));
                }
            }
            if last {
                break;
            }
            prev = xb;
            x += rng.uniform(0.75, 1.3) * size;
        }
    }
    diff(&bx(x0, x1, y0, y1, z0, z1), &cuts)
}

/// Beveled ground plate (half sizes hx, hy, top at `PH`) of cracked street paving.
pub fn paving_plate(cfg: &Cfg, hx: f64, hy: f64, rng: &mut Rng, size: f64) -> Manifold {
    let m = 1.0;
    let rim = diff(&bevel_plate(-hx, hx, -hy, hy, PH, 0.6), &[bx(-hx + m, hx - m, -hy + m, hy - m, PH - 0.6, PH + 1.0)]);
    union(&[rim, flags(cfg, -hx + m, hx - m, -hy + m, hy - m, PH - 0.7, PH, rng, size, 0.12, 0.25, None)])
}

/// Tumbled building stone of size about s: a squared block with one corner knocked off.
pub fn block(cfg: &Cfg, x: f64, y: f64, z: f64, s: f64, rng: &mut Rng, tilt: f64) -> Manifold {
    let s = s.max(cfg.pick(0.0, 2.3));
    let (a, b, c) = (s * rng.uniform(0.9, 1.3), s * rng.uniform(0.65, 0.95), s * rng.uniform(0.5, 0.75));
    let m = bx(-a / 2.0, a / 2.0, -b / 2.0, b / 2.0, -c / 2.0, c / 2.0);
    let k = rng.uniform(0.55, 0.8);
    let m = diff(&m, &[halfspace_cut(v(a, b, c) * (k / 2.0), v(b * c, a * c, a * b), 20.0)]);
    let (rx, ry, rz) = (rng.uniform(-tilt, tilt), rng.uniform(-tilt, tilt), rng.uniform(0.0, 360.0));
    m.rotate(rx, ry, rz).translate(x, y, z)
}

/// Rubble over a height function zf(x, y) above z (<= 0 = none) inside area [x0, x1, y0, y1]: a rough core studded with
/// n tumbled blocks. spots: level standing pads [x, y, r, h] of radius r at the height h above z. keep: solids that
/// stay clear.
pub fn rubble(
    cfg: &Cfg,
    zf: &dyn Fn(f64, f64) -> f64,
    area: [f64; 4],
    rng: &mut Rng,
    n: usize,
    size: [f64; 2],
    z: f64,
    spots: &[[f64; 4]],
    rough: f64,
    keep: &[Manifold],
) -> Manifold {
    let [x0, x1, y0, y1] = area;
    let st = if cfg.draft { 1.2 } else { cfg.pick(0.7, 1.1) };
    let rough = rough * cfg.pick(0.7, 0.6);
    let xs: Vec<f64> = linspace(x0, x1, ((x1 - x0) / st) as usize + 2).collect();
    let ys: Vec<f64> = linspace(y0, y1, ((y1 - y0) / st) as usize + 2).collect();
    let h_at = |x: f64, y: f64| {
        let mut h = zf(x, y);
        for [sx, sy, r, sh] in spots {
            let f = (((x - sx).hypot(y - sy) - r) / 2.5).clamp(0.0, 1.0);
            h = sh * (1.0 - f) + h * f;
        }
        h
    };
    let noise = rng.uniforms(-rough, rough, xs.len() * ys.len());
    let mut grid = Vec::with_capacity(noise.len());
    for (i, &x) in xs.iter().enumerate() {
        for (j, &y) in ys.iter().enumerate() {
            let level = spots.iter().any(|s| (x - s[0]).hypot(y - s[1]) < s[2]);
            let h = h_at(x, y);
            let h = if h > 0.3 && !level { h + noise[i * ys.len() + j] } else { h };
            grid.push(z + if h > 0.05 { h } else { -0.4 });
        }
    }
    let mut parts = vec![hfield(&xs, &ys, &grid, z - 0.8)];
    let mut tries = 0;
    while parts.len() <= n && tries < n * 40 {
        tries += 1;
        let s = rng.uniform(size[0], size[1]).min((x1 - x0) / 1.7).min((y1 - y0) / 1.7);
        let (x, y) = (rng.uniform(x0 + s * 0.8, x1 - s * 0.8), rng.uniform(y0 + s * 0.8, y1 - s * 0.8));
        let h = h_at(x, y);
        if h > 0.1 && spots.iter().all(|p| (x - p[0]).hypot(y - p[1]) > p[2] + s * 0.8) {
            parts.push(block(cfg, x, y, z + h, s, rng, 25.0));
        }
    }
    diff(&union(&parts), keep)
}

/// Solid under the heights over the grid xs, ys (all y of the first x first), with a flat bottom at zb.
pub fn hfield(xs: &[f64], ys: &[f64], heights: &[f64], zb: f64) -> Manifold {
    let at = |a: &[f64], x: f64| a.partition_point(|&q| q < x);
    relief_slab(xs, ys, zb, |x, y| heights[at(xs, x) * ys.len() + at(ys, y)])
}

/// Height function of an elliptical heap, for `rubble`.
pub fn mound(cx: f64, cy: f64, rx: f64, ry: f64, h: f64) -> impl Fn(f64, f64) -> f64 {
    move |x, y| h * (1.0 - ((x - cx) / rx).powi(2) - ((y - cy) / ry).powi(2))
}

fn flutes(cfg: &Cfg, r: f64, l: f64) -> Vec<Manifold> {
    if cfg.fdm {
        return Vec::new(); // the lands would be narrower than one line
    }
    let d = 0.35;
    linspace_open(0.0, 2.0 * PI, 7)
        .map(|a| cyl((r + d * 0.5) * a.cos(), (r + d * 0.5) * a.sin(), -1.0, d * 1.6, l + 2.0, 12))
        .collect()
}

/// Fluted column on a molded base, broken off at about the height h.
pub fn column_stump(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, r: f64, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(48);
    let shaft = diff(&cyl(0.0, 0.0, 0.0, r, h, s), &flutes(cfg, r, h));
    let a = rng.uniform(0.0, 2.0 * PI);
    let cuts: Vec<Manifold> = (0..3)
        .map(|k| {
            let q = a + k as f64 * 2.1;
            halfspace_cut(v(0.0, 0.0, h - rng.uniform(0.3, 1.2)), v(q.cos() * 0.5, q.sin() * 0.5, 1.0), 80.0)
        })
        .collect();
    let base = union(&[bx(-r - 0.7, r + 0.7, -r - 0.7, r + 0.7, -0.4, 0.9), cone(0.0, 0.0, 0.8, r + 0.6, r + 0.1, 0.8, s)]);
    union(&[diff(&shaft, &cuts), base]).rotate(0.0, 0.0, rng.uniform(-6.0, 6.0)).translate(x, y, z)
}

/// Fallen drum of a fluted column lying on z, sunk a little.
pub fn drum(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, l: f64, yaw: f64) -> Manifold {
    let mut cuts = flutes(cfg, r, l);
    cuts.push(halfspace_cut(v(0.0, 0.0, l - 0.5), v(0.35, 0.2, 1.0), 20.0));
    diff(&cyl(0.0, 0.0, 0.0, r, l, cfg.seg(48)), &cuts).rotate(0.0, 90.0, 0.0).rotate(0.0, 0.0, yaw).translate(x, y, z + r - 0.5)
}

/// Squared timber w x h from a to b. broken: which ends are splintered. char: scallops burned out of the edges (resin).
pub fn beam(
    cfg: &Cfg,
    a: V3,
    b: V3,
    w: f64,
    rng: &mut Rng,
    broken: [bool; 2],
    char: bool,
    h: Option<f64>,
    roll: f64,
) -> Manifold {
    let h = h.unwrap_or(w);
    let d = b - a;
    let l = d.len();
    let m = bx(0.0, l, -w / 2.0, w / 2.0, -h / 2.0, h / 2.0);
    let mut cuts = Vec::new();
    for (end, sg) in [(0, -1.0), (1, 1.0)] {
        if broken[end] {
            let q = if end == 1 { l } else { 0.0 };
            for sy in [-1.0, 1.0] {
                let ny = sy * rng.uniform(0.6, 1.1) * cfg.pick(1.0, 0.45);
                cuts.push(halfspace_cut(v(q - sg * 0.6, 0.0, 0.0), v(sg, ny, rng.uniform(-0.6, 0.6)), 20.0));
            }
        }
    }
    if char && !cfg.fdm {
        for x in arange(1.2, l - 1.0, 1.5) {
            let (sy, sz) = (rng.choice(&[-1.0, 1.0]), rng.choice(&[-1.0, 1.0]));
            cuts.push(sphere(1.0, 14).scale(rng.uniform(0.7, 1.2), 0.8, 0.8).translate(
                x,
                sy * (w / 2.0 + 0.25),
                sz * (h / 2.0 + 0.25),
            ));
        }
    }
    let m = diff(&m, &cuts).rotate(roll, 0.0, 0.0);
    village::at(&m.rotate(0.0, -(d[2] / l).asin().to_degrees(), 0.0).rotate(0.0, 0.0, d[1].atan2(d[0]).to_degrees()), a)
}

/// Ivy on a face along the points [u, z]: a stem sunk in the face with leaves to either side. ro: radius of a round wall;
/// u is then the length of the arc and the result stands at angle 0 = -Y.
pub fn creeper(cfg: &Cfg, path: &[[f64; 2]], rng: &mut Rng, ro: Option<f64>, leaf: Option<f64>, pitch: f64) -> Manifold {
    let r = cfg.pick(0.45, 0.6);
    let leaf = leaf.unwrap_or(cfg.pick(1.05, 1.6));
    let sp = sphere(1.0, 12);
    let put = |m: Manifold, u: f64| match ro {
        None => m.translate(u, 0.0, 0.0),
        Some(ro) => m.translate(0.0, -ro, 0.0).rotate(0.0, 0.0, (u / ro).to_degrees()),
    };
    let mut out = Vec::new();
    for q in path.windows(2) {
        let ([ua, za], [ub, zb]) = (q[0], q[1]);
        let l = (ub - ua).hypot(zb - za);
        let k = ((l / 1.6).round_ties_even() as i64).max(1);
        let nodes: Vec<Manifold> = (0..=k)
            .map(|i| i as f64 / k as f64)
            .map(|f| put(sp.scale(r, r, r).translate(0.0, 0.0, za + (zb - za) * f), ua + (ub - ua) * f))
            .collect();
        out.extend(nodes.windows(2).map(Manifold::batch_hull));
        for _ in 0..((l / pitch * 1.6) as i64).max(1) {
            let f = rng.unit();
            let s = leaf * rng.uniform(0.8, 1.2);
            let (u, z) = (ua + (ub - ua) * f + rng.uniform(-1.5, 1.5), za + (zb - za) * f + rng.uniform(-1.0, 1.0));
            let lf = Manifold::batch_hull(&[
                sp.scale(s * 0.75, 0.75, s * 0.7),
                sp.scale(0.35, 0.55, 0.35).translate(0.0, 0.0, -s * 1.15),
            ]);
            out.push(put(lf.rotate(0.0, rng.uniform(-50.0, 50.0), 0.0).translate(0.0, -0.15, z), u));
        }
    }
    union(&out)
}

/// Tuft of weeds: blunt leaning blades from one root.
pub fn tuft(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, h: f64, n: Option<i64>) -> Manifold {
    let [r0, r1] = cfg.choose([0.55, 0.32], [0.95, 0.7]);
    let n = n.unwrap_or(cfg.choose(5, 4));
    let mut out = vec![sphere(1.0, 12).scale(1.1, 1.1, 0.6).translate(x, y, z)];
    for k in 0..n {
        let blade = village::cylinder(h * rng.uniform(0.7, 1.1), r0, r1, 8);
        let lean = rng.uniform(12.0, 32.0);
        out.push(blade.rotate(0.0, lean, 360.0 * k as f64 / n as f64 + rng.uniform(-20.0, 20.0)).translate(x, y, z - 0.2));
    }
    union(&out)
}

/// Open ends [x, y, angle] of a tile l long: straight (along X), end (one end at +X), corner (+X and +Y), tee (both X ends
/// and +Y) or cross.
pub fn grid_ends(kind: &str, l: f64) -> Vec<[f64; 3]> {
    let arms: &[f64] = match kind {
        "straight" => &[0.0, 180.0],
        "end" => &[0.0],
        "corner" => &[0.0, 90.0],
        "tee" => &[0.0, 180.0, 90.0],
        _ => &[0.0, 90.0, 180.0, 270.0],
    };
    arms.iter().map(|&a: &f64| [l / 2.0 * a.to_radians().cos(), l / 2.0 * a.to_radians().sin(), a]).collect()
}
