//! Props that buildings of several sets share.
use crate::geom::{linspace, v, V3};
use crate::kits::underdark::ball;
use crate::kits::village::{arange, at, bx, cone, cyl, diff, flat_rod, hull, minmax, rod, sphere, union, CLEAR};
use crate::rng::Rng;
use crate::{Cfg, Manifold};

/// pin height above the pile top
pub const PIN_H: f64 = 1.6;
/// plank pitch
pub const PLANK: f64 = 2.8;
/// socket depth beyond the pin
pub const SOCKET_EXTRA: f64 = 0.3;

pub fn anvil(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let body = bx(-2.4, 2.4, -1.2, 1.2, 1.5, 3.4);
    let waist = hull(&[bx(-1.3, 1.3, -0.9, 0.9, 1.0, 1.1), bx(-2.0, 2.0, -1.1, 1.1, 1.5, 1.6)]);
    let foot = hull(&[bx(-2.2, 2.2, -1.5, 1.5, 0.0, 0.5), bx(-1.3, 1.3, -0.9, 0.9, 1.0, 1.05)]);
    let horn = hull(&[bx(2.3, 2.4, -1.0, 1.0, 2.2, 3.4), sphere(0.35, 16).translate(5.0, 0.0, 3.1)]);
    let face = bx(-2.4, 2.4, -1.2, 1.2, 3.3, 3.5);
    let hardy = bx(-1.9, -1.3, -0.3, 0.3, 3.0, 3.6);
    let hammer =
        &rod(v(-0.6, -0.4, 3.5), v(1.8, -0.8, 3.6), cfg.r_haft(0.45), cfg.seg(24)) + &bx(-1.7, -0.3, -1.0, 0.2, 3.5, 4.3);
    diff(&union(&[body, waist, foot, horn, face, hammer]), &[hardy]).translate(x, y, z)
}

/// Pole ladder from foot center p0 to top center p1 (3D points). Rails stand width apart
/// (perpendicular to the ladder in plan) and run `extend` mm past p1 as handholds.
pub fn ladder(cfg: &Cfg, p0: [f64; 3], p1: [f64; 3], width: f64, rungs: i64, r_rail: f64, r_rung: f64, extend: f64) -> Manifold {
    let (p0, p1) = (V3(p0), V3(p1));
    let ax = p1 - p0;
    let l = ax.len();
    let u_ = ax / l;
    let mut side = u_.cross(v(0.0, 0.0, 1.0));
    if side.len() < 1e-06 {
        side = v(1.0, 0.0, 0.0);
    }
    let side = side / side.len() * (width / 2.0);
    let (rr, rg) = (cfg.r_haft(r_rail), cfg.r_haft(r_rung));
    let top = p1 + u_ * extend;
    let mut parts = vec![rod(p0 - side, top - side, rr, cfg.seg(24)), rod(p0 + side, top + side, rr, cfg.seg(24))];
    for k in 1..rungs + 1 {
        let c = p0 + ax * (k as f64 / (rungs as f64 + 1.0));
        parts.push(rod(c - side * 1.05, c + side * 1.05, rg, cfg.seg(24)));
    }
    union(&parts)
}

/// Rope from a to b (3D points) hanging in a parabola `sag` mm below the chord at mid-span.
pub fn walks_rope(cfg: &Cfg, a: [f64; 3], b: [f64; 3], sag: f64, r: f64, step: f64) -> Manifold {
    let (a, b) = (V3(a), V3(b));
    let n = (((b - a).len() / step).ceil() as i64).max(4) as usize;
    let pts = linspace(0.0, 1.0, n + 1).map(|t| a + (b - a) * t - v(0.0, 0.0, sag * 4.0 * t * (1.0 - t))).collect::<Vec<_>>();
    let s = cfg.seg(12);
    let mut parts = pts.windows(2).map(|w| (w[0], w[1])).map(|(p, q)| rod(p, q, r, s)).collect::<Vec<_>>();
    for p in pts[1..pts.len() - 1].iter().copied() {
        parts.push(at(&sphere(r, s), p));
    }
    union(&parts)
}

/// Rope lashing round a pile of radius r at height z: `turns` bands 0.45 mm proud.
pub fn stilts_lashing(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, turns: i64) -> Manifold {
    let bh = cfg.fdm_min(0.8, 1.1);
    union(&(0..turns).map(|k| cyl(x, y, z + k as f64 * (bh + 0.25), r + 0.45, bh, cfg.seg(32))).collect::<Vec<_>>())
}

/// Coiled rope on the deck: stacked rings, each a little smaller.
pub fn rope_coil(cfg: &Cfg, x: f64, y: f64, z: f64, r_out: f64, turns: i64) -> Manifold {
    let rr = cfg.pick(0.55, 0.6);
    let mut parts: Vec<Manifold> = Vec::new();
    for k in 0..turns {
        let ro = r_out - k as f64 * 0.5;
        let zz = z + k as f64 * (2.0 * rr - 0.25);
        parts.push(
            &cyl(x, y, zz, ro, 2.0 * rr, cfg.seg(32)) - &cyl(x, y, zz - 1.0, ro - 2.0 * rr - 0.2, 2.0 * rr + 2.0, cfg.seg(32)),
        );
    }
    union(&parts)
}

/// Locating-pin radius: 1.0 mm resin, 1.2 mm FDM.
pub fn pin_r(cfg: &Cfg) -> f64 {
    cfg.pick(1.0, 1.2)
}

pub fn pin(cfg: &Cfg, x: f64, y: f64, z1: f64) -> Manifold {
    let pr = pin_r(cfg);
    cone(x, y, z1 - 0.1, pr, pr - 0.25, PIN_H + 0.1, cfg.seg(24))
}

/// Deck thickness (stringer band + planks): 4.2 mm resin, 4.6 mm FDM, as in stilts.plank_platform.
/// The pin sockets need it: socket plus 45-degree cone tops out 1.0 mm below the deck surface.
pub fn deck_h(cfg: &Cfg) -> f64 {
    cfg.pick(4.2, 4.6)
}

/// Plank deck made of rectangles [(x0, x1, y0, y1, travel, open_sides), ...] from z to z + deck_h().
/// travel ('x' or 'y') is the walking direction; planks run across it, with seams 0.34 mm wide and
/// 0.3 mm deep on a PLANK pitch. open_sides ({'x0', 'x1', 'y0', 'y1'}) are the rectangle sides on the
/// deck's outer edge: seams run out through them, and (resin) plank ends there fall short of the edge
/// by up to 0.6 mm. A side not listed joins another rectangle; a seam marks the join. sockets: pile
/// positions (x, y) whose locating pins the deck receives. The underside is flat, so the deck prints in
/// its assembled orientation without supports. Returns (deck, top_z).
pub fn deck(
    cfg: &Cfg,
    rects: &[(f64, f64, f64, f64, &'static str, Vec<&'static str>)],
    rng: &mut Rng,
    z: f64,
    sockets: &[[f64; 2]],
) -> (Manifold, f64) {
    let top = z + deck_h(cfg);
    let gw = 0.34;
    let slab = union(&rects.iter().map(|&(x0, x1, y0, y1, _, _)| bx(x0, x1, y0, y1, z, top)).collect::<Vec<_>>());
    let mut cuts: Vec<Manifold> = Vec::new();
    for &(x0, x1, y0, y1, tr, ref op) in rects {
        let ex = [x0 - (if op.contains(&"x0") { 1.0 } else { 0.0 }), x1 + (if op.contains(&"x1") { 1.0 } else { 0.0 })];
        let ey = [y0 - (if op.contains(&"y0") { 1.0 } else { 0.0 }), y1 + (if op.contains(&"y1") { 1.0 } else { 0.0 })];
        // planks along X, seams at y steps
        let seams: Vec<f64>;
        let ends: Vec<(&'static str, f64)>;
        let lo: f64;
        let hi: f64;
        if tr == "y" {
            lo = y0;
            hi = y1;
            seams = arange(lo + PLANK, hi - 0.5 * PLANK, PLANK);
            let joins =
                [(y0, "y0"), (y1, "y1")].into_iter().filter(|&(_, s)| !op.contains(&s)).map(|(v_, _)| v_).collect::<Vec<_>>();
            for v_ in [seams.clone(), joins.clone()].concat() {
                cuts.push(bx(ex[0], ex[1], v_ - gw / 2.0, v_ + gw / 2.0, top - 0.3, top + 1.0));
            }
            ends =
                [("x0", x0), ("x1", x1)].into_iter().filter(|&(s, _)| op.contains(&s)).map(|(s, v_)| (s, v_)).collect::<Vec<_>>();
        } else {
            // planks along Y, seams at x steps
            lo = x0;
            hi = x1;
            seams = arange(lo + PLANK, hi - 0.5 * PLANK, PLANK);
            let joins =
                [(x0, "x0"), (x1, "x1")].into_iter().filter(|&(_, s)| !op.contains(&s)).map(|(v_, _)| v_).collect::<Vec<_>>();
            for v_ in [seams.clone(), joins].concat() {
                cuts.push(bx(v_ - gw / 2.0, v_ + gw / 2.0, ey[0], ey[1], top - 0.3, top + 1.0));
            }
            ends =
                [("y0", y0), ("y1", y1)].into_iter().filter(|&(s, _)| op.contains(&s)).map(|(s, v_)| (s, v_)).collect::<Vec<_>>();
        }
        if cfg.fdm {
            continue;
        }
        let edges = [vec![lo], seams, vec![hi]].concat();
        // ragged plank ends on the outer sides
        for (a, b) in edges.windows(2).map(|w| (w[0], w[1])) {
            for (s, v_) in ends.iter().copied() {
                let dd = rng.uniform(0.0, 0.6);
                if dd < 0.15 {
                    continue;
                }
                let sgn = if matches!(s, "x0" | "y0") { -1 } else { 1 };
                let [c0, c1] = minmax(v_ - sgn as f64 * dd, v_ + sgn as f64 * 1.0);
                if tr == "y" {
                    cuts.push(bx(c0, c1, a, b, top - 1.2, top + 1.0));
                } else {
                    cuts.push(bx(a, b, c0, c1, top - 1.2, top + 1.0));
                }
            }
        }
    }
    for [sx, sy] in sockets.iter().copied() {
        let rs = pin_r(cfg) + CLEAR;
        let hs = PIN_H + SOCKET_EXTRA;
        cuts.push(cyl(sx, sy, z - 0.5, rs, hs + 0.5, cfg.seg(24)));
        cuts.push(cone(sx, sy, z + hs - 0.01, rs, 0.05, rs, cfg.seg(24)));
    }
    (diff(&slab, &cuts), top)
}

/// Raised seam from p0 to p1 (half-width r) with n transverse stitch ticks evenly spaced along it.
/// With a surface `normal` the seam and ticks are flat bands lying in the surface (ticks 0.6 mm
/// resin / 1.2 mm FDM wide, 0.25 / 0.45 proud); without, a rod with small sphere ticks.
pub fn stitch_seam(cfg: &Cfg, p0: V3, p1: V3, r: f64, n: i64, normal: V3) -> Manifold {
    let (p0, p1) = (p0, p1);
    let d = (p1 - p0) / (p1 - p0).len();
    let nn = normal;
    let nn = nn / nn.len();
    let side = d.cross(nn);
    let side = side / side.len();
    let hh = cfg.pick(0.35, 0.5);
    let mut parts = vec![flat_rod(cfg, p0, p1, r, hh, nn)];
    let (tl, tw) = (cfg.pick(1.4, 2.0), cfg.pick(0.3, 0.6));
    for i in 0..n {
        let c = p0 + (p1 - p0) * (i as f64 + 0.5) / n as f64;
        parts.push(flat_rod(cfg, c - side * tl, c + side * tl, tw, hh, nn));
    }
    union(&parts)
}

/// Free-standing skull facing local -Y (turned by ang), cranium centerd on (x, y, z): about 0.85 s wide. Cranium and
/// jaw are ellipsoids; the eye sockets and nose hole are dimples centerd on the cranium's surface.
pub fn skull(cfg: &Cfg, x: f64, y: f64, z: f64, s: f64, ang: f64) -> Manifold {
    let (rx, ry, rz) = (0.425 * s, 0.5 * s, 0.46 * s);
    let m = vec![
        ball(cfg, 0.0, 0.0, 0.0, 1.0, [rx, ry, rz], 24),
        ball(cfg, 0.0, -0.24 * s, -0.36 * s, 1.0, [0.27 * s, 0.27 * s, 0.22 * s], 18),
    ];
    let (er, xo) = ((0.13 * s).max(cfg.pick(0.4, 0.5)), cfg.pick(0.24, 0.27) * s);
    // FDM: no nose hole
    let holes = [
        vec![[-xo, -0.02 * s, er], [xo, -0.02 * s, er]],
        if cfg.fdm { Vec::new() } else { vec![[0.0, -0.2 * s, (0.08 * s).max(0.3)]] },
    ]
    .concat();
    let mut cut: Vec<Manifold> = Vec::new();
    for [xe, ze, r] in holes.iter().copied() {
        let ye = -ry * (1.0 - (xe / rx).powi(2) - (ze / rz).powi(2)).max(0.0).sqrt();
        cut.push(ball(cfg, xe, ye - 0.1, ze, r, [1.0, 1.0, 1.1], 12));
    }
    diff(&union(&m), &cut).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// `swamp::round_pile` with its pin.
pub fn round_pile(cfg: &Cfg, x: f64, y: f64, z0: f64, z1: f64, r: f64, rng: &mut Rng) -> Manifold {
    crate::kits::swamp::round_pile(cfg, x, y, z0, z1, r, rng, true)
}

/// Removable plank platform, w (X) by d (Y), underside at height z, centered on (cx, cy). Joists run along X at the
/// given y offsets (relative to the center); their ends stand 0.8 mm proud of the side faces. Deck planks run along Y
/// with seams, staggered butt joints and (resin) uneven ends on the front and back edges. sockets: (x, y) pile
/// positions (absolute) that receive the locating pins. The underside is flat, so the platform prints in its assembled
/// orientation without supports. Returns (platform, top_z).
#[allow(clippy::too_many_arguments)]
pub fn plank_platform(
    cfg: &Cfg,
    w: f64,
    d: f64,
    z: f64,
    rng: &mut Rng,
    joist_ys: &[f64],
    sockets: &[[f64; 2]],
    plank: f64,
    cx: f64,
    cy: f64,
) -> (Manifold, f64) {
    let joist_w = 2.4;
    let jh = cfg.pick(2.4, 2.8); // joist band
    let top = z + jh + 1.8;
    let (x0, x1, y0, y1) = (cx - w / 2.0, cx + w / 2.0, cy - d / 2.0, cy + d / 2.0);
    let mut solid = vec![bx(x0, x1, y0, y1, z, top)];
    let mut cuts = Vec::new();
    // joist ends proud of the sides, and a seam line marking the deck layer
    for jy in joist_ys {
        for (s, xe) in [(-1.0, x0), (1.0, x1)] {
            let [a, b] = minmax(xe, xe + s * cfg.fdm_min(0.8, 1.2));
            solid.push(bx(a, b, cy + jy - joist_w / 2.0, cy + jy + joist_w / 2.0, z, z + jh));
        }
    }
    for xe in [x0, x1] {
        cuts.push(bx(xe - 0.3, xe + 0.3, y0 - 1.0, y1 + 1.0, z + jh - 0.17, z + jh + 0.17));
    }
    let gw = 0.34;
    let xs = arange(x0 + plank, x1 - 0.5, plank);
    // plank seams along Y
    cuts.extend(xs.iter().map(|x| bx(x - gw / 2.0, x + gw / 2.0, y0 - 1.0, y1 + 1.0, top - 0.3, top + 1.0)));
    let edges = [vec![x0], xs, vec![x1]].concat();
    // one staggered butt joint per plank
    for (xa, xb) in edges.windows(2).map(|q| (q[0], q[1])) {
        let yb = rng.uniform(y0 + 0.3 * d, y1 - 0.3 * d);
        cuts.push(bx(xa, xb, yb - gw / 2.0, yb + gw / 2.0, top - 0.3, top + 1.0));
        if !cfg.fdm {
            // how far each plank end falls short of the edge
            let short = rng.uniforms(0.0, 0.6, 2);
            if short[0] > 0.15 {
                cuts.push(bx(xa, xb, y0 - 1.0, y0 + short[0], z + jh + 0.01, top + 1.0));
            }
            if short[1] > 0.15 {
                cuts.push(bx(xa, xb, y1 - short[1], y1 + 1.0, z + jh + 0.01, top + 1.0));
            }
        }
    }
    for &[sx, sy] in sockets {
        let rs = pin_r(cfg) + CLEAR;
        let hs = PIN_H + SOCKET_EXTRA;
        cuts.push(cyl(sx, sy, z - 0.5, rs, hs + 0.5, cfg.seg(24)));
        cuts.push(cone(sx, sy, z + hs - 0.01, rs, 0.05, rs, cfg.seg(24))); // 45-degree conical top
    }
    (diff(&union(&solid), &cuts), top)
}

/// X bracing between two piles at plan points p and q (pile radius r_pile): two pole braces
/// crossing between z_lo and z_hi. They run on the pile axes (an off-axis brace leaves a thin grazing
/// wedge against the pile), with lashings where they meet the piles.
pub fn cross_brace(cfg: &Cfg, p: [f64; 2], q: [f64; 2], z_lo: f64, z_hi: f64, r_pile: f64, lash: bool) -> Manifold {
    let rb = cfg.r_haft(0.6);
    let mut parts = vec![
        rod(v(p[0], p[1], z_lo), v(q[0], q[1], z_hi), rb, cfg.seg(24)),
        rod(v(p[0], p[1], z_hi), v(q[0], q[1], z_lo), rb, cfg.seg(24)),
    ];
    if lash {
        for c in [p, q] {
            for z in [z_lo, z_hi] {
                parts.push(stilts_lashing(cfg, c[0], c[1], z - 0.8, r_pile * 1.04, 2));
            }
        }
    }
    union(&parts)
}

/// A crow perched on a post top, facing rot degrees from +X: plump body, head, heavy beak and a
/// wedge tail; feet tucked under (no thin legs). About 5 mm long, half the size of `gothic_props::raven`.
pub fn crow(cfg: &Cfg, x: f64, y: f64, z: f64, rot: f64) -> Manifold {
    let k = cfg.pick(1.0, 1.25);
    let body = sphere(1.0, 16).scale(1.4, 0.85, 0.95).translate(0.0, 0.0, 1.0);
    let head = sphere(0.65, 14).translate(1.25, 0.0, 1.75);
    let beak = hull(&[sphere(0.3, 8).translate(1.75, 0.0, 1.7), sphere(cfg.pick(0.12, 0.3), 6).translate(2.45, 0.0, 1.6)]);
    let tw = cfg.pick(0.35, 0.5);
    let tail = hull(&[bx(-1.2, -1.1, -0.45, 0.45, 0.8, 0.8 + 2.0 * tw), bx(-2.5, -2.45, -0.55, 0.55, 0.5, 0.5 + 2.0 * tw)]);
    let feet = bx(-0.4, 0.4, -0.45, 0.45, -0.1, 0.4);
    union(&[body, head, beak, tail, feet]).scale(k, k, k).rotate(0.0, 0.0, rot).translate(x, y, z)
}

/// Flattened ellipsoid leaf, its base at (x, y, z), leaning out along azimuth az by tilt
/// degrees from vertical.
#[allow(clippy::too_many_arguments)]
pub fn leaf(cfg: &Cfg, x: f64, y: f64, z: f64, az: f64, tilt: f64, ln: f64, wd: f64, th: f64) -> Manifold {
    let e = sphere(1.0, cfg.seg(16)).scale(wd / 2.0, th / 2.0, ln / 2.0).translate(0.0, 0.0, ln / 2.0);
    e.rotate(0.0, tilt, 0.0).rotate(0.0, 0.0, az).translate(x, y, z)
}

/// Cabbage: a round head wrapped by five flared outer leaves (thick enough that their
/// rounded edges stay above the minimum feature).
pub fn cabbage(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, r: f64) -> Manifold {
    let th = cfg.pick(1.2, 1.7);
    let mut parts = vec![sphere(r * 0.72, cfg.seg(24)).scale(1.0, 1.0, 0.85).translate(x, y, z + r * 0.75)];
    let a0 = rng.uniform(0.0, 72.0);
    for k in 0..5 {
        let az = a0 + 72.0 * k as f64 + rng.uniform(-10.0, 10.0);
        parts.push(leaf(cfg, x, y, z + 0.2, az, rng.uniform(50.0, 62.0), r * 1.6, r * 1.3, th));
    }
    union(&parts)
}
