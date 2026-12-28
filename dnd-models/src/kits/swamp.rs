//! Stilt villages in the swamp and on the coast: water plate, piles, platforms, boardwalks, boats and small wares
//! (`vkit_terrain.py`, `stilts.py`, `swamp.py`, `swamp_walks.py`, `swamp_water.py`, `swamp_dock.py`). The deck, the pins, the ropes
//! and the ladder are in `village_props`.
use crate::geom::{V3, linspace, v};
use crate::kits::village::{
    CLEAR, G, T, add2, arange, at, bevel_plate, bx, cone, cyl, cyl_x, cyl_y, cylinder, diff, hull, len2, minmax, on_face, prism, rod,
    scale2, section_bounds, sphere, sub2, union,
};
use crate::kits::village_props::{PIN_H, SOCKET_EXTRA, pin, pin_r, stilts_lashing, walks_rope};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use manifold_csg::{CrossSection, JoinType};
use std::f64::consts::PI;

/// Inset of a terrain plate from the edge of its squares.
pub const INSET: f64 = 0.2;
/// Water surface.
pub const WATER: f64 = 2.4;
/// Boardwalk pile radius.
pub const PR: f64 = 1.7;
/// Boardwalk pile tops (deck underside).
pub const Z_P: f64 = 8.0;
/// How much lower deep water lies.
pub const STEP: f64 = 1.0;
/// Walkway width.
pub const WALK_W: f64 = 19.0;
/// Walkway end, measured from the center line of a 1-square tile.
pub const EDGE: f64 = G / 2.0 - 0.15;

/// Plan outline of a winding channel running along Y from y0 to y1, centered on xc.
pub fn channel_outline(xc: f64, width: f64, y0: f64, y1: f64, bend: f64, n: usize) -> Vec<[f64; 2]> {
    let side = |y: f64, s: f64| {
        let mid = xc + bend * (1.5 * PI * (y - y0) / (y1 - y0)).sin();
        let half = width / 2.0 * (1.0 + 0.12 * (2.6 * PI * (y - y0) / (y1 - y0) + 0.8).sin());
        [mid + s * half, y]
    };
    let ys = linspace(y0, y1, n).collect::<Vec<_>>();
    ys.iter().map(|&y| side(y, 1.0)).chain(ys.iter().rev().map(|&y| side(y, -1.0))).collect()
}

/// (cut, ripples) for deep-water outlines: a cut STEP deep whose side falls in three shelves (about 45
/// degrees), and current lines on its floor.
fn deep_water(deep: &[Vec<[f64; 2]>], hx: f64, hy: f64, rng: &mut Rng, rw: f64, rh: f64) -> (Manifold, Manifold) {
    let cs = CrossSection::from_polygons(deep);
    let k = 3;
    let cut = union(
        &(0..k)
            .map(|i| {
                let shelf = cs.offset(-STEP * i as f64 / k as f64, JoinType::Round, 2.0, 0);
                Manifold::extrude(&shelf, 5.0).translate(0.0, 0.0, WATER - STEP * (i as f64 + 1.0) / k as f64)
            })
            .collect::<Vec<_>>(),
    );
    let floor = cs.offset(-STEP - rw, JoinType::Round, 2.0, 0);
    let [x0, y0, x1, y1] = section_bounds(&cs);
    let (x0, x1, y0, y1) = (x0.max(-hx), x1.min(hx), y0.max(-hy), y1.min(hy));
    let mut lines = Vec::new();
    let n = (((x1 - x0) * (y1 - y0) / 25.0) as i64).max(3);
    for i in 0..n {
        let ln = rng.uniform(4.0, 8.0);
        let (x, y) = (rng.uniform(x0, x1), y0 + (i as f64 + rng.uniform(0.2, 0.8)) / n as f64 * (y1 - y0));
        lines.push(
            cylinder(ln, rw / 2.0, rw / 2.0, 12)
                .translate(0.0, 0.0, -ln / 2.0)
                .rotate(90.0, 0.0, 0.0)
                .scale(1.0, 1.0, rh / (rw / 2.0))
                .rotate(0.0, 0.0, rng.uniform(-15.0, 15.0))
                .translate(x, y, WATER - STEP - 0.05),
        );
    }
    let inside = &Manifold::extrude(&floor, 10.0) ^ &bx(-hx + 0.8, hx - 0.8, -hy + 0.8, hy - 0.8, 0.0, 10.0);
    lines.retain(|m| (m - &inside).is_empty()); // whole lines only
    (cut, union(&lines))
}

/// Water base plate of nx x ny grid squares, surface at WATER: beveled plate, ripple rings
/// round each pile (plan points, radius r) and drifting ripple ridges. bank: (x, y, rx, ry) mud bank
/// raised above the water. deep: plan outlines [(x, y), ...] inside which the water lies STEP (1 mm)
/// lower; keep pads, reeds and piles off them.
pub fn water_plate(
    cfg: &Cfg,
    nx: f64,
    ny: f64,
    rng: &mut Rng,
    piles: &[[f64; 3]],
    bank: Option<[f64; 4]>,
    deep: &[Vec<[f64; 2]>],
) -> Manifold {
    let (hx, hy) = (nx * G / 2.0 - INSET, ny * G / 2.0 - INSET);
    let plate = bevel_plate(-hx, hx, -hy, hy, WATER, 0.6);
    let rh = cfg.fdm_min(0.25, 0.45);
    let rw = cfg.fdm_min(0.7, 1.1);
    let mut adds = Vec::new();
    for [px, py, pr] in piles.iter().copied() {
        for dr in [1.6, 3.4] {
            let r0 = pr + dr + rng.uniform(-0.2, 0.2);
            adds.push(
                &cyl(px, py, WATER - 0.1, r0 + rw / 2.0, rh + 0.1, cfg.seg(48))
                    - &cyl(px, py, WATER - 1.0, r0 - rw / 2.0, 3.0, cfg.seg(48)),
            );
        }
    }
    for _ in 0..(nx * ny * 3.0) as i64 {
        let ln = rng.uniform(5.0, 11.0);
        let (x, y) = (rng.uniform(-hx + 6.0, hx - 6.0), rng.uniform(-hy + 6.0, hy - 6.0));
        adds.push(
            cylinder(ln, rw / 2.0, rw / 2.0, 12)
                .rotate(0.0, 90.0, 0.0)
                .scale(1.0, 1.0, rh / (rw / 2.0))
                .translate(-ln / 2.0, 0.0, 0.0)
                .rotate(0.0, 0.0, rng.uniform(-25.0, 25.0))
                .translate(x, y, WATER - 0.05),
        );
    }
    // a ripple cut by the edge of the deep water would leave slivers: leave it out whole
    // a ripple cut by the edge of the deep water would leave slivers: leave it out whole
    if !deep.is_empty() {
        let over = Manifold::extrude(&CrossSection::from_polygons(deep).offset(0.5, JoinType::Round, 2.0, 0), 10.0);
        adds.retain(|m| (m ^ &over).is_empty());
    }
    let ripples = &union(&adds) ^ &bx(-hx + 0.8, hx - 0.8, -hy + 0.8, hy - 0.8, 0.0, 10.0);
    let mut parts = vec![plate, ripples];
    if let Some([x, y, rx, ry]) = bank {
        let mut lumps = vec![sphere(1.0, cfg.seg(48)).scale(rx, ry, 2.6).translate(x, y, WATER - 0.4)];
        for _ in 0..7 {
            let a = rng.uniform(0.0, 2.0 * PI);
            lumps.push(sphere(1.0, cfg.seg(32)).scale(rx * 0.45, ry * 0.45, rng.uniform(1.4, 2.2)).translate(
                x + rx * 0.6 * a.cos(),
                y + ry * 0.6 * a.sin(),
                WATER - 0.3,
            ));
        }
        let mut mud = &union(&lumps) ^ &bx(-hx, hx, -hy, hy, 0.5, 20.0);
        // footprints / pocks in the mud
        if !cfg.fdm {
            let pocks = (0..8)
                .map(|_| {
                    sphere(0.6, 12).scale(1.4, 1.0, 0.6).translate(
                        x + rng.uniform(-rx, rx) * 0.6,
                        y + rng.uniform(-ry, ry) * 0.6,
                        WATER + 1.6,
                    )
                })
                .collect::<Vec<_>>();
            mud = diff(&mud, &pocks);
        }
        parts.push(mud);
    }
    if deep.is_empty() {
        return union(&parts);
    }
    let (cut, lines) = deep_water(deep, hx, hy, &mut rng.spawn(), rw, rh);
    union(&[diff(&union(&parts), &[cut]), lines])
}

/// Round log pile from z0 (bury the foot in the base plate) to its sawn top at z1, tapering
/// from 1.08 r at the foot to r at the top. Resin builds get bark detail as lengthwise axe flats and
/// shallow horizontal ring cracks, plus a sawn check across the top (narrow vertical grooves are
/// avoided: their lips measure thin across the log). pin: add a locating pin on the top.
pub fn round_pile(cfg: &Cfg, x: f64, y: f64, z0: f64, z1: f64, r: f64, rng: &mut Rng, pin_: bool) -> Manifold {
    let s = cfg.seg(28);
    let log = cone(x, y, z0, r * 1.08, r, z1 - z0, s);
    let mut cuts = Vec::new();
    if !cfg.fdm {
        for a in rng.uniforms(0.0, 360.0, 4) {
            let za = z0 + rng.uniform(1.0, 4.0);
            let zb = (z1 - 0.8).min(za + rng.uniform(4.0, 8.0));
            cuts.push(bx(r * 1.08 - 0.3, r + 2.0, -r * 2.0, r * 2.0, za, zb).rotate(0.0, 0.0, a).translate(x, y, 0.0));
        }
        for _ in 0..3 {
            let zc = rng.uniform(z0 + 3.0, z1 - 2.0);
            cuts.push(&cyl(x, y, zc, r * 1.2, 0.35, s) - &cyl(x, y, zc - 1.0, r * 1.08 - 0.3, 3.0, s));
        }
        let a = rng.uniform(0.0, 180.0);
        cuts.push(bx(-r * 0.7, r * 0.7, -0.17, 0.17, z1 - 0.3, z1 + 1.0).rotate(0.0, 0.0, a).translate(x, y, 0.0));
    }
    let out = diff(&log, &cuts);
    if pin_ { union(&[out.clone(), pin(cfg, x, y, z1)]) } else { out }
}

/// Collar where a pile enters the base plate at height z: a lumpy mud mound ('mud') or a ring of
/// packed stones ('stone'), r = pile radius.
pub fn footing(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, rng: &mut Rng, kind: &'static str) -> Manifold {
    if kind == "stone" {
        let mut st = Vec::new();
        let n = 7;
        for k in 0..n {
            let a = 2.0 * PI * (k as f64 + rng.uniform(-0.2, 0.2)) / n as f64;
            let rr = rng.uniform(0.9, 1.3);
            st.push(sphere(1.0, cfg.seg(16)).scale(rr * 1.3, rr, rr * 0.8).rotate(0.0, 0.0, a.to_degrees()).translate(
                x + (r + 0.9) * a.cos(),
                y + (r + 0.9) * a.sin(),
                z,
            ));
        }
        return union(&st);
    }
    let mound = cone(x, y, z - 0.4, r + 2.0, r + 0.3, 1.5, cfg.seg(32));
    let lumps = rng
        .uniforms(0.0, 2.0 * PI, 4)
        .into_iter()
        .map(|a| {
            sphere(1.0, cfg.seg(16)).scale(rng.uniform(0.9, 1.4), rng.uniform(0.8, 1.2), 0.6).translate(
                x + (r + 1.0) * a.cos(),
                y + (r + 1.0) * a.sin(),
                z + 0.1,
            )
        })
        .collect::<Vec<_>>();
    union(&[vec![mound], lumps].concat())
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

/// Removable plank platform, w (X) by d (Y), underside at height z, centered on (cx, cy).
/// Joists run along X at the given y offsets (relative to the center); their ends stand 0.8 mm
/// proud of the side faces. Deck planks run along Y with seams and staggered butt joints and,
/// with ragged=True, uneven plank ends on the front and back edges. sockets: (x, y) pile positions
/// (absolute) that receive the locating pins. The underside is flat, so the platform prints in its
/// assembled orientation without supports.
/// Returns (platform, top_z).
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
    joist_w: f64,
    ragged: bool,
) -> (Manifold, f64) {
    // joist band
    let jh = cfg.pick(2.4, 2.8);
    // deck
    let dh = 1.8;
    let top = z + jh + dh;
    let (x0, x1, y0, y1) = (cx - w / 2.0, cx + w / 2.0, cy - d / 2.0, cy + d / 2.0);
    let slab = bx(x0, x1, y0, y1, z, top);
    let (mut adds, mut cuts) = (Vec::new(), Vec::new());
    // joist ends proud of the sides, and a seam line marking the deck layer
    for jy in joist_ys.iter().copied() {
        for s in [-1.0, 1.0] {
            let xe = if s > 0.0 { x1 } else { x0 };
            let pj = cfg.fdm_min(0.8, 1.2);
            adds.push(bx(xe.min(xe + s * pj), xe.max(xe + s * pj), cy + jy - joist_w / 2.0, cy + jy + joist_w / 2.0, z, z + jh));
        }
    }
    for s in [-1.0, 1.0] {
        let xe = if s > 0.0 { x1 } else { x0 };
        cuts.push(bx(xe - 0.3, xe + 0.3, y0 - 1.0, y1 + 1.0, z + jh - 0.17, z + jh + 0.17));
    }
    let gw = 0.34;
    let xs = arange(x0 + plank, x1 - 0.5, plank);
    // plank seams along Y
    for x in xs.iter().copied() {
        cuts.push(bx(x - gw / 2.0, x + gw / 2.0, y0 - 1.0, y1 + 1.0, top - 0.3, top + 1.0));
    }
    let edges = [vec![x0], xs, vec![x1]].concat();
    // one staggered butt joint per plank
    for (xa, xb) in edges.windows(2).map(|w| (w[0], w[1])) {
        let yb = rng.uniform(y0 + 0.3 * d, y1 - 0.3 * d);
        cuts.push(bx(xa, xb, yb - gw / 2.0, yb + gw / 2.0, top - 0.3, top + 1.0));
        if ragged && !cfg.fdm {
            // how far each plank end falls short of the edge
            let [d0, d1] = [rng.uniform(0.0, 0.6), rng.uniform(0.0, 0.6)];
            if d0 > 0.15 {
                cuts.push(bx(xa, xb, y0 - 1.0, y0 + d0, z + jh + 0.01, top + 1.0));
            }
            if d1 > 0.15 {
                cuts.push(bx(xa, xb, y1 - d1, y1 + 1.0, z + jh + 0.01, top + 1.0));
            }
        }
    }
    for [sx, sy] in sockets.iter().copied() {
        let rs = pin_r(cfg) + CLEAR;
        let hs = PIN_H + SOCKET_EXTRA;
        cuts.push(cyl(sx, sy, z - 0.5, rs, hs + 0.5, cfg.seg(24)));
        // 45-degree conical top
        cuts.push(cone(sx, sy, z + hs - 0.01, rs, 0.05, rs, cfg.seg(24)));
    }
    (diff(&union(&[vec![slab], adds].concat()), &cuts), top)
}

/// Pole handrail along a plan polyline pts [(x, y), ...] standing on a deck at height z0: posts at
/// every vertex and at most `spacing` apart, a top rail at z0 + h and (mid=True) a mid rail.
pub fn handrail(cfg: &Cfg, pts: &[[f64; 2]], z0: f64, h: f64, post_r: f64, rail_r: f64, spacing: f64, mid: bool) -> Manifold {
    let (pr, rr) = (cfg.r_haft(post_r), cfg.r_haft(rail_r));
    let (mut parts, mut posts) = (Vec::new(), Vec::new());
    for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
        let d = sub2(b, a);
        let n = ((len2(d) / spacing).ceil() as i64).max(1);
        posts.extend((0..n).map(|k| add2(a, scale2(scale2(d, k as f64), 1.0 / n as f64))));
    }
    posts.push(pts[pts.len() - 1]);
    for p in posts {
        parts.push(cyl(p[0], p[1], z0 - 0.3, pr, h + 0.3 + rr, cfg.seg(16)));
    }
    for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
        parts.push(rod(v(a[0], a[1], z0 + h), v(b[0], b[1], z0 + h), rr, cfg.seg(24)));
        if mid {
            parts.push(rod(v(a[0], a[1], z0 + h * 0.5), v(b[0], b[1], z0 + h * 0.5), rr, cfg.seg(24)));
        }
    }
    union(&parts)
}

/// Clay storage jar: swelling body, narrow neck and rim (open).
pub fn jar(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let body = sphere(1.0, cfg.seg(32)).scale(r, r, h * 0.55).translate(x, y, z + h * 0.45);
    let body = &body ^ &bx(x - 2.0 * r, x + 2.0 * r, y - 2.0 * r, y + 2.0 * r, z, z + h);
    let rim = cyl(x, y, z + h * 0.8, r * 0.55, h * 0.25, cfg.seg(24));
    let rh = r * 0.55 - cfg.pick(0.6, 1.0);
    // too small to hollow at this wall: stoppered jar
    if rh < 0.35 {
        return union(&[body.clone(), rim.clone(), cyl(x, y, z + h * 1.05 - 0.1, r * 0.4, 0.6, cfg.seg(16))]);
    }
    diff(&union(&[body, rim]), &[cyl(x, y, z + h * 0.6, rh, h, cfg.seg(24))])
}

/// Lily pad on the water: a thin disc with a wedge notch.
pub fn lily_pad(cfg: &Cfg, x: f64, y: f64, r: f64, rng: &mut Rng) -> Manifold {
    let pad = cyl(x, y, WATER - 0.1, r, cfg.fdm_min(0.6, 1.1) + 0.1, cfg.seg(32));
    let a = rng.uniform(0.0, 360.0);
    let notch = Manifold::cube(r + 1.0, 1.0, 3.0, false).translate(0.0, -0.5, -1.0).rotate(0.0, 0.0, a).translate(x, y, WATER);
    let notch = &notch
        + &Manifold::cube(r + 1.0, 1.0, 3.0, false).translate(0.0, -0.5, -1.0).rotate(0.0, 0.0, a + 18.0).translate(x, y, WATER);
    diff(&pad, &[hull(&[notch])])
}

/// Flat-bottomed punt with raked ends, one thwart and a pole lying inside, floating with its
/// bottom at height z, centered on (x, y), long axis along X then rotated rot degrees about Z.
pub fn punt(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, w: f64, rot: f64) -> Manifold {
    let wt = cfg.pick(1.0, 1.2);
    let h = 2.8;
    let lo = bx(-(l / 2.0 - 3.0), l / 2.0 - 3.0, -(w / 2.0 - 0.8), w / 2.0 - 0.8, 0.0, 0.01);
    let hi = bx(-l / 2.0, l / 2.0, -w / 2.0, w / 2.0, h - 0.01, h);
    let hull_ = hull(&[lo, hi]);
    let lo_i = bx(-(l / 2.0 - 3.0 - wt), l / 2.0 - 3.0 - wt, -(w / 2.0 - 0.8 - wt), w / 2.0 - 0.8 - wt, wt, wt + 0.01);
    let hi_i = bx(-(l / 2.0 - wt * 1.4), l / 2.0 - wt * 1.4, -(w / 2.0 - wt), w / 2.0 - wt, h + 0.5, h + 0.51);
    let inner = hull(&[lo_i, hi_i]);
    let boat = &hull_ - &inner;
    let thwart = bx(-1.2, 1.2, -w / 2.0 + 0.3, w / 2.0 - 0.3, h - 1.0, h - 0.2);
    let pole = rod(v(-l / 2.0 + 2.5, -1.2, wt + 0.5), v(l / 2.0 - 1.5, 1.0, wt + 0.5), cfg.r_haft(0.55), cfg.seg(24));
    let ribs = [-4.5, 4.5]
        .into_iter()
        .map(|xx| bx(xx - 0.4, xx + 0.4, -w / 2.0 + 0.3, w / 2.0 - 0.3, wt - 0.1, wt + 0.4))
        .collect::<Vec<_>>();
    union(&[vec![boat, thwart, pole], ribs].concat()).rotate(0.0, 0.0, rot).translate(x, y, z)
}

/// Clump of n reed stems leaning out from (cx, cy), some with cattail heads.
pub fn reeds(cfg: &Cfg, cx: f64, cy: f64, n: i64, rng: &mut Rng, z: f64, spread: f64, h: [f64; 2]) -> Manifold {
    let r = cfg.r_haft(0.45);
    let mut out = Vec::new();
    for k in 0..n {
        let a = rng.uniform(0.0, 2.0 * PI);
        let d = rng.uniform(0.0, spread);
        let (x0, y0) = (cx + d * a.cos(), cy + d * a.sin());
        let hh = rng.uniform(h[0], h[1]);
        let lean = rng.uniform(0.05, 0.3);
        let (x1, y1) = (x0 + hh * lean * a.cos(), y0 + hh * lean * a.sin());
        out.push(rod(v(x0, y0, z - 0.8), v(x1, y1, z + hh), r, cfg.seg(24)));
        if k % 3 == 0 {
            let f = 0.8;
            out.push(rod(
                v(x0 + (x1 - x0) * f, y0 + (y1 - y0) * f, z + hh * f - 1.2),
                v(x0 + (x1 - x0) * f, y0 + (y1 - y0) * f, z + hh * f + 1.4),
                cfg.pick(0.9, 1.0),
                cfg.seg(24),
            ));
        }
    }
    union(&out)
}

/// Rope handrail: round posts at the 3D deck points `posts` [(x, y, z), ...], a top rope at
/// z + h and a lower rope at z + h / 2 strung between consecutive posts, sagging between them, with
/// a lashing collar where each rope meets a post.
pub fn rope_rail(cfg: &Cfg, posts: &[[f64; 3]], h: f64, sag: f64) -> Manifold {
    let pr = cfg.r_haft(0.75);
    let rr = cfg.r_haft(0.45);
    let bh = cfg.fdm_min(0.8, 1.1);
    let mut parts = Vec::new();
    for [x, y, z] in posts.iter().copied() {
        parts.push(cyl(x, y, z - 0.3, pr, h + 1.4, cfg.seg(16)));
        parts.push(sphere(pr * 1.15, cfg.seg(16)).translate(x, y, z + h + 1.1));
        for zr in [z + h, z + h * 0.5] {
            parts.push(cyl(x, y, zr - bh / 2.0, pr + 0.35, bh, cfg.seg(16)));
        }
    }
    for ([xa, ya, za], [xb, yb, zb]) in posts.windows(2).map(|w| (w[0], w[1])) {
        parts.push(walks_rope(cfg, [xa, ya, za + h], [xb, yb, zb + h], sag, rr, 2.5));
        parts.push(walks_rope(cfg, [xa, ya, za + h * 0.5], [xb, yb, zb + h * 0.5], sag * 0.6, rr, 2.5));
    }
    union(&parts)
}

/// Water base for a boardwalk module: plate, log piles to Z_P with pins and mud footings, transverse
/// X braces between the pile pairs in `braces` [((x, y), (x, y)), ...] and decoration.
pub fn walk_base(
    cfg: &Cfg,
    nx: f64,
    ny: f64,
    pile_xy: &[[f64; 2]],
    rng: &mut Rng,
    braces: &[[[f64; 2]; 2]],
    deco: &[Manifold],
    bank: Option<[f64; 4]>,
) -> Manifold {
    let plate = water_plate(cfg, nx, ny, rng, &pile_xy.iter().map(|&[x, y]| [x, y, PR]).collect::<Vec<_>>(), bank, &[]);
    let piles = pile_xy.iter().map(|&[x, y]| round_pile(cfg, x, y, 0.6, Z_P, PR, rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().map(|&[x, y]| footing(cfg, x, y, WATER, PR, rng, "mud")).collect::<Vec<_>>();
    // FDM: the lashings stand 0.4 mm into the deck
    let br = braces.iter().map(|&[p, q]| cross_brace(cfg, p, q, 3.6, Z_P - 1.2, PR, true)).collect::<Vec<_>>();
    let (hx, hy) = (nx * G / 2.0 - 0.05, ny * G / 2.0 - 0.05);
    &union(&[vec![plate], piles, feet, br, deco.to_vec()].concat()) ^ &bx(-hx, hx, -hy, hy, -1.0, 100.0)
}

/// Wicker fish trap: a long cone with wicker hoops and lengthwise ribs, tied off at the narrow end.
/// heading=None: standing on its mouth with its base at z (solid). heading (degrees): lying with its
/// axis along that plan direction at height z, mouth at (x, y), with the entrance funnel open.
pub fn trap(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, r_mouth: f64, r_tail: f64, heading: Option<f64>) -> Manifold {
    let s = cfg.seg(24);
    let body = cone(0.0, 0.0, 0.0, r_mouth, r_tail, l, s);
    let tie = cyl(0.0, 0.0, l - 0.1, r_tail * 0.55, 1.3, cfg.seg(12));
    let bh = cfg.fdm_min(0.6, 1.6);
    let mut rings = Vec::new();
    for zz in linspace(0.5, l - 1.6, 4).collect::<Vec<_>>() {
        let rr = r_mouth + (r_tail - r_mouth) * zz / l;
        rings.push(cone(0.0, 0.0, zz, rr + 0.3, rr + 0.3 + (r_tail - r_mouth) * bh / l, bh, s));
    }
    let mut ribs = Vec::new();
    // FDM: hoops only (ribs this fine leave thin lips)
    for k in 0..(if cfg.fdm { 0.0 } else { 8.0 }) as i64 {
        let a = 2.0 * PI * (k as f64 + 0.5) / 8.0;
        let (c, sn) = (a.cos(), a.sin());
        ribs.push(rod(
            v(r_mouth * c, r_mouth * sn, 0.0),
            v((r_tail + 0.05) * c, (r_tail + 0.05) * sn, l - 0.3),
            cfg.r_haft(0.3),
            cfg.seg(8),
        ));
    }
    let m = union(&[vec![body, tie], rings, ribs].concat());
    let Some(heading) = heading else {
        return m.translate(x, y, z);
    };
    let wall = cfg.pick(0.8, 1.2);
    let m = diff(&m, &[cone(0.0, 0.0, -0.5, r_mouth - wall, 0.7, l * 0.45 + 0.5, s)]);
    m.rotate(0.0, 90.0, 0.0).rotate(0.0, 0.0, heading).translate(x, y, z)
}

/// Fishing net hanging flat in the XZ plane at y: a cord panel with square meshes.
pub fn net(cfg: &Cfg, x0: f64, x1: f64, y: f64, z0: f64, z1: f64) -> Manifold {
    let t = cfg.fdm_min(0.8, 1.1);
    let cord = cfg.pick(0.7, 1.1);
    let hole = cfg.pick(1.3, 1.6);
    let p = cord + hole;
    let holes = {
        let mut o = Vec::new();
        for xa in arange(x0 + cord, x1 - hole - cord + 1e-06, p) {
            for za in arange(z0 + cord + 2.0, z1 - hole - cord + 1e-06, p) {
                o.push(bx(xa, xa + hole, y - 1.0, y + 1.0, za, za + hole));
            }
        }
        o
    };
    diff(&bx(x0, x1, y - t / 2.0, y + t / 2.0, z0, z1), &holes)
}

/// A-frame reed shelter, ridge along Y, floor at z = 0, centered on the origin: two thatched slabs at
/// `pitch` degrees (grooved in rows), a ridge pole, crossed gable poles at the open front (-Y) and a
/// woven back wall (stakes and withies) at +Y. The slab undersides are at `pitch`, so the shelter
/// prints without supports.
pub fn a_frame(cfg: &Cfg, l: f64, hw: f64, pitch: f64) -> Manifold {
    let t = cfg.pick(1.6, 2.0);
    let p = pitch.to_radians();
    let tn = p.tan();
    let big_h = hw * tn;
    let dt = t / p.sin();
    let hi = hw - dt;
    let outer = [[-hw, 0.0], [hw, 0.0], [0.0, big_h]];
    let inner = [[-hi - 1.0 / tn, -1.0], [hi + 1.0 / tn, -1.0], [0.0, hi * tn]];
    let slabs = &prism(&outer, -l / 2.0, l / 2.0) - &prism(&inner, -l / 2.0 - 1.0, l / 2.0 + 1.0);
    let mut grooves = Vec::new();
    let sl = hw / p.cos();
    for side in [-1.0, 1.0] {
        let d = [-side * p.cos(), p.sin()];
        let n = [side * p.sin(), p.cos()];
        for s in arange(2.0, sl - 2.0, 2.4) {
            let q = [(-0.17, -0.3), (0.17, -0.3), (0.17, 1.0), (-0.17, 1.0)]
                .map(|(a, b)| [side * hw + s * d[0] + a * d[0] + b * n[0], s * d[1] + a * d[1] + b * n[1]]);
            grooves.push(prism(&q, -l / 2.0 - 1.0, l / 2.0 + 1.0));
        }
    }
    let slabs = diff(&slabs, &grooves);
    let back = prism(&inner, l / 2.0 - 1.4, l / 2.0);
    let rs = cfg.r_haft(0.5);
    let (mut stakes, mut withies) = (Vec::new(), Vec::new());
    for a in arange(-hi + 1.2, hi - 1.1, 1.8) {
        let h = (hw - a.abs()) * tn - 1.4;
        stakes.push(cyl(l / 2.0 + 0.2, a, -0.1, rs, h + 0.1, cfg.seg(12)));
    }
    for zw in arange(1.6, hi * tn - 2.0, 2.2) {
        let wz = hw - zw / tn - 0.9;
        withies.push(rod(v(l / 2.0 + 0.55, -wz, zw), v(l / 2.0 + 0.55, wz, zw), rs, cfg.seg(12)));
    }
    let ridge = cyl_x(0.0, big_h - 0.5, 1.0, -l / 2.0 - 1.5, l / 2.0 + 1.5, cfg.seg(16));
    let mut cross = Vec::new();
    for side in [-1.0, 1.0] {
        let nrm = [side * p.sin() * 0.6, p.cos() * 0.6];
        let lo = [side * (hw - 6.0 / tn) + nrm[0], 6.0 + nrm[1]];
        let top = [-side * 2.5 / tn + nrm[0], big_h + 2.5 + nrm[1]];
        let x = -l / 2.0 - 0.4;
        cross.push(rod(v(x, lo[0], lo[1]), v(x, top[0], top[1]), cfg.r_haft(0.75), cfg.seg(12)));
    }
    union(&[vec![slabs, back, ridge], stakes, withies, cross].concat()).rotate(0.0, 0.0, 90.0)
}

/// Coiled rope on the deck: stacked rings, each a little smaller.
pub fn coil(cfg: &Cfg, x: f64, y: f64, z: f64, r_out: f64, turns: i64) -> Manifold {
    let rr = cfg.pick(0.55, 0.6);
    let mut parts = Vec::new();
    for k in 0..turns {
        let ro = r_out - k as f64 * 0.5;
        let zz = z + k as f64 * (2.0 * rr - 0.25);
        parts.push(
            &cyl(x, y, zz, ro, 2.0 * rr, cfg.seg(32)) - &cyl(x, y, zz - 1.0, ro - 2.0 * rr - 0.2, 2.0 * rr + 2.0, cfg.seg(32)),
        );
    }
    union(&parts)
}

/// Open wicker basket on the deck, optionally heaped with `fish` small fish.
pub fn basket(cfg: &Cfg, x: f64, y: f64, z: f64, r0: f64, r1: f64, h: f64, fish: i64, rng: Option<&mut Rng>) -> Manifold {
    let bt = cfg.pick(0.9, 1.3);
    let b = &cone(x, y, z, r0, r1, h, cfg.seg(24)) - &cone(x, y, z + 1.0, r0 - bt, r1 - bt, h, cfg.seg(24));
    let mut parts = vec![b];
    if let Some(rng) = rng {
        for k in 0..fish {
            let a = rng.uniform(0.0, 360.0);
            let (fx, fy) = (x + rng.uniform(-0.6, 0.6), y + rng.uniform(-0.6, 0.6));
            let body = sphere(1.0, cfg.seg(16)).scale(r1 * 0.75, cfg.pick(0.75, 0.9), cfg.pick(0.6, 0.9));
            parts.push(body.rotate(0.0, 0.0, a).translate(fx, fy, z + h - 1.0 + 0.4 * k as f64));
        }
    }
    union(&parts)
}

/// Plank worktable standing at z with four square legs.
pub fn table(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, h: f64) -> Manifold {
    let t = 1.0;
    let lg = cfg.pick(1.2, 1.4);
    let mut top = bx(x0, x1, y0, y1, z + h - t, z + h);
    if !cfg.fdm {
        top = diff(
            &top,
            &arange(x0 + 1.8, x1 - 0.6, 1.8)
                .into_iter()
                .map(|xx| bx(xx - 0.15, xx + 0.15, y0 - 1.0, y1 + 1.0, z + h - 0.25, z + h + 1.0))
                .collect::<Vec<_>>(),
        );
    }
    let legs = {
        let mut o = Vec::new();
        for xx in [x0 + 0.4, x1 - 0.4 - lg] {
            for yy in [y0 + 0.4, y1 - 0.4 - lg] {
                o.push(bx(xx, xx + lg, yy, yy + lg, z, z + h - t + 0.01));
            }
        }
        o
    };
    union(&[vec![top], legs].concat())
}

/// Plank crate of side s standing at z: a box with board seams and corner battens.
pub fn crate_box(cfg: &Cfg, x: f64, y: f64, z: f64, s: f64, rot: f64) -> Manifold {
    let mut c = bx(-s / 2.0, s / 2.0, -s / 2.0, s / 2.0, 0.0, s * 0.85);
    if !cfg.fdm {
        let cuts = arange(s * 0.85 / 3.0, s * 0.85 - 0.3, s * 0.85 / 3.0)
            .into_iter()
            .map(|zz| {
                &bx(-s, s, -s, s, zz - 0.15, zz + 0.15)
                    - &bx(-s / 2.0 + 0.3, s / 2.0 - 0.3, -s / 2.0 + 0.3, s / 2.0 - 0.3, -1.0, s * 2.0)
            })
            .collect::<Vec<_>>();
        c = diff(&c, &cuts);
    }
    let bat = {
        let mut o = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                o.push(bx(sx * s / 2.0 - 0.6, sx * s / 2.0 + 0.6, sy * s / 2.0 - 0.6, sy * s / 2.0 + 0.6, 0.0, s * 0.85));
            }
        }
        o
    };
    union(&[vec![c], bat].concat()).rotate(0.0, 0.0, rot).translate(x, y, z)
}

/// Small barrel standing at z: bulging staves with two hoops.
pub fn barrel(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let body =
        union(&[cone(x, y, z, r * 0.88, r, h / 2.0, cfg.seg(28)), cone(x, y, z + h / 2.0, r, r * 0.88, h / 2.0, cfg.seg(28))]);
    let hoops =
        [h * 0.2, h * 0.8].into_iter().map(|hh| cyl(x, y, z + hh - 0.45, r * 0.95 + 0.3, 0.9, cfg.seg(28))).collect::<Vec<_>>();
    let lid = cyl(x, y, z + h - 0.3, r * 0.8, 0.5, cfg.seg(28));
    union(&[vec![body, lid], hoops].concat())
}

/// Flat-bottomed punt like swamp.punt but with a wall that holds the print minimum in FDM too: raked
/// ends, two thwarts, two ribs and a punting pole lying inside along the hull (forked foot at the bow,
/// knob at the stern). Floats with its bottom at height z, centered on (x, y), long axis along X then
/// rotated rot degrees about Z.
pub fn dock_punt(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, w: f64, rot: f64) -> Manifold {
    let wt = cfg.pick(1.3, 1.6);
    let h = 4.0;
    let rake = 3.4;
    let lo = bx(-(l / 2.0 - rake), l / 2.0 - rake, -(w / 2.0 - 0.8), w / 2.0 - 0.8, 0.0, 0.01);
    let hi = bx(-l / 2.0, l / 2.0, -w / 2.0, w / 2.0, h - 0.01, h);
    let hull_ = hull(&[lo, hi]);
    // the inner hull is the outer hull shrunk by the wall along every face normal: the raked ends are
    // 41 degrees off horizontal, so their normal inset is wt / sin(41) along X
    let ie = wt / (h / rake).atan().sin();
    let lo_i = bx(
        -(l / 2.0 - rake - ie + rake * wt / h),
        l / 2.0 - rake - ie + rake * wt / h,
        -(w / 2.0 - 0.8 - wt),
        w / 2.0 - 0.8 - wt,
        wt,
        wt + 0.01,
    );
    let hi_i = bx(-(l / 2.0 - ie), l / 2.0 - ie, -(w / 2.0 - wt), w / 2.0 - wt, h + 0.5, h + 0.51);
    let boat = &hull_ - &hull(&[lo_i, hi_i]);
    // rounded gunwale rail along the top outer edge: the raked sides meet the rim at an acute edge,
    // which samples thin; a round rail over it keeps the rim edge at least a rail diameter thick
    let rg = cfg.pick(0.75, 0.85);
    let cs = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
        .into_iter()
        .map(|[sx, sy]| [sx * (l / 2.0 - 0.35), sy * (w / 2.0 - 0.35), h - 0.4])
        .collect::<Vec<_>>();
    let rail = [
        cs.iter()
            .copied()
            .zip([cs[1..].to_vec().clone(), cs[..1].to_vec().clone()].concat())
            .map(|(a, b)| rod(V3(a), V3(b), rg, cfg.seg(24)))
            .collect::<Vec<_>>(),
        cs.iter().copied().map(|c| at(&sphere(rg, cfg.seg(16)), V3(c))).collect::<Vec<_>>(),
    ]
    .concat();
    let boat = &union(&[vec![boat.clone()], rail].concat()) ^ &bx(-l, l, -w, w, -1.0, h + rg - 0.4 - 0.1);
    let thw = cfg.pick(1.0, 1.2);
    let mut parts = vec![boat];
    for xt in [-l * 0.22, l * 0.22] {
        parts.push(bx(xt - thw, xt + thw, -w / 2.0 + 0.3, w / 2.0 - 0.3, h - 1.1, h - 0.2));
    }
    for xr in [-l * 0.1, l * 0.36] {
        parts.push(bx(xr - 0.45, xr + 0.45, -w / 2.0 + 0.3, w / 2.0 - 0.3, wt - 0.1, wt + 0.45));
    }
    let pr = cfg.r_haft(0.6);
    let za = wt + pr - 0.1;
    let (pa, pb) = ([-l / 2.0 + 3.2, -1.4, za + 0.3], [l / 2.0 - 2.0, 1.2, za + 1.4]);
    parts.push(rod(V3(pa), V3(pb), pr, cfg.seg(24)));
    parts.push(at(&sphere(pr + 0.35, cfg.seg(16)), V3(pb)));
    // forked foot (keeps the pole from sinking into the mud)
    for dy in [-0.9, 0.9] {
        parts.push(rod(V3(pa), v(pa[0] - 1.8, pa[1] + dy, pa[2] - 0.2), pr * 0.9, cfg.seg(24)));
    }
    union(&parts).rotate(0.0, 0.0, rot).translate(x, y, z)
}

/// Short log bollard on the deck with a rope lashing and a domed top.
pub fn bollard(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    union(&[
        cyl(x, y, z - 0.1, r, h + 0.1, cfg.seg(20)),
        sphere(r, cfg.seg(20)).scale(1.0, 1.0, 0.5).translate(x, y, z + h),
        stilts_lashing(cfg, x, y, z + h * 0.45, r, 2),
    ])
}

/// Mooring post standing in the water from the plate to z_top: a log with a lashed collar, a domed
/// top and an iron ring stub on the water side.
pub fn mooring_post(cfg: &Cfg, x: f64, y: f64, z_top: f64) -> Manifold {
    let r = 1.5;
    let post = cone(x, y, 0.6, r * 1.06, r, z_top - 0.6, cfg.seg(24));
    let cap = sphere(r, cfg.seg(24)).scale(1.0, 1.0, 0.55).translate(x, y, z_top);
    union(&[post, cap, stilts_lashing(cfg, x, y, z_top - 4.0, r, 2)])
}

/// Woven-reed (wattle) panel texture in face-local coordinates (x along the face, y < 0
/// outward, z up): vertical stakes with horizontal withies passing alternately in front of and
/// behind them, rows offset by one stake.
pub fn wattle_texture(cfg: &Cfg, l: f64, z0: f64, z1: f64, rng: &mut Rng, stake: f64) -> Manifold {
    let r = cfg.pick(0.6, 0.7);
    let pitch = 2.0 * r - 0.08;
    let rs = if !cfg.fdm { 0.55 } else { 0.65 };
    let mut xs = arange(-l / 2.0, l / 2.0 + 1e-06, stake);
    if xs[xs.len() - 1] < l / 2.0 - 1.0 {
        xs.push(l / 2.0);
    }
    let mut parts = xs[1..xs.len() - 1].iter().copied().map(|x| cyl(x, -0.2, z0, rs, z1 - z0, cfg.seg(12))).collect::<Vec<_>>();
    for (k, zc) in arange(z0 + r, z1 - r + 1e-06, pitch).into_iter().enumerate() {
        let jit = rng.uniform(-0.05, 0.05);
        for (j, (xa, xb)) in xs[..xs.len() - 1].iter().copied().zip(xs[1..].iter().copied()).enumerate() {
            let yc = if (j + k) % 2 == 0 { -0.35 } else { -0.05 };
            parts.push(cyl_x(yc + jit, zc, r, xa - 0.3, xb + 0.3, cfg.seg(12)));
        }
    }
    &union(&parts) ^ &bx(-l / 2.0, l / 2.0, -3.0, 1.0, z0, z1)
}

pub fn log_x(cfg: &Cfg, x0: f64, x1: f64, y: f64, z: f64, r: f64) -> Manifold {
    cyl_x(y, z, r, x0, x1, cfg.seg(20))
}

/// Barred window on a wall face: (cut, dressing) with log sill and lintel and a cross of bars.
pub fn window(cfg: &Cfg, face: &'static str, u: f64, z0: f64, ww: f64, wh: f64, w: f64, d: f64) -> (Manifold, Manifold) {
    let cut = on_face(&bx(u - ww / 2.0, u + ww / 2.0, -3.0, T + 3.0, z0, z0 + wh), face, w, d);
    let dress = vec![
        log_x(cfg, u - ww / 2.0 - 2.0, u + ww / 2.0 + 2.0, -0.6, z0 - 0.9, 0.9),
        log_x(cfg, u - ww / 2.0 - 2.0, u + ww / 2.0 + 2.0, -0.6, z0 + wh + 0.9, 0.9),
        rod(v(u, T / 2.0, z0 - 0.5), v(u, T / 2.0, z0 + wh + 0.5), cfg.r_haft(0.5), cfg.seg(24)),
        rod(
            v(u - ww / 2.0 - 0.5, T / 2.0, z0 + wh / 2.0),
            v(u + ww / 2.0 + 0.5, T / 2.0, z0 + wh / 2.0),
            cfg.r_haft(0.5),
            cfg.seg(24),
        ),
    ];
    (cut, on_face(&union(&dress), face, w, d))
}

/// Front doorway: (cut, dressing) with log posts and lintel and (mat=True) a rolled reed mat.
pub fn doorway(cfg: &Cfg, u: f64, dw: f64, dh: f64, w: f64, d: f64, mat: bool, post_r: f64) -> (Manifold, Manifold) {
    let cut = on_face(&bx(u - dw / 2.0, u + dw / 2.0, -3.0, T + 3.0, -0.5, dh), "front", w, d);
    let mut dress = [-1.0, 1.0]
        .into_iter()
        .map(|s| cyl(u + s * (dw / 2.0 + post_r - 0.1), -0.5, 0.0, post_r, dh + 2.5, cfg.seg(20)))
        .collect::<Vec<_>>();
    dress.push(log_x(cfg, u - dw / 2.0 - 2.5, u + dw / 2.0 + 2.5, -0.6, dh + 1.2, 1.2));
    if mat {
        let m = cyl_x(-1.7, dh + 3.0, 1.4, u - dw / 2.0 - 0.5, u + dw / 2.0 + 0.5, cfg.seg(24));
        let ties = [u - dw / 4.0, u + dw / 4.0]
            .into_iter()
            .map(|x| bx(x - 0.5, x + 0.5, -3.3, -0.1, dh + 1.0, dh + 5.2))
            .collect::<Vec<_>>();
        dress.extend([m]);
        dress.extend(ties);
    }
    (cut, on_face(&union(&dress), "front", w, d))
}

/// Wattle-walled house in a log frame, floor at z = 0: wall frame of thickness T, woven-reed
/// texture on all four faces, corner posts, a front doorway door = (u, width, height) and barred
/// windows [(face, u, z0, width, height), ...]. The texture ends at tex_top (default hw - 2).
pub fn wattle_house(
    cfg: &Cfg,
    w: f64,
    d: f64,
    hw: f64,
    rng: &mut Rng,
    door: [f64; 3],
    windows: &[(&'static str, f64, f64, f64, f64)],
    tex_top: Option<f64>,
    post_r: f64,
    mat: bool,
) -> Manifold {
    let tex_top = tex_top.unwrap_or(hw - 2.0);
    let frame = &bx(-w / 2.0, w / 2.0, -d / 2.0, d / 2.0, 0.0, hw)
        - &bx(-w / 2.0 + T, w / 2.0 - T, -d / 2.0 + T, d / 2.0 - T, -1.0, hw + 1.0);
    let mut cuts = Vec::new();
    let mut adds = Vec::new();
    let (c, a) = doorway(cfg, door[0], door[1], door[2], w, d, mat, 1.1);
    cuts.push(c);
    adds.push(a);
    for &(face, u, z0, ww, wh) in windows {
        let (c, a) = window(cfg, face, u, z0, ww, wh, w, d);
        cuts.push(c);
        adds.push(a);
    }
    for face in ["front", "right", "back", "left"] {
        let l = if matches!(face, "front" | "back") { w } else { d };
        adds.push(on_face(&wattle_texture(cfg, l - 0.2, 0.0, tex_top, rng, 5.0), face, w, d));
    }
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            adds.push(cyl(sx * (w / 2.0 - 0.6), sy * (d / 2.0 - 0.6), 0.0, post_r, tex_top, cfg.seg(24)));
        }
    }
    diff(&union(&[vec![frame], adds].concat()), &cuts)
}

/// Clay hearth of radius r with a ring of n stones, crossed firewood and (pot=True) a clay pot.
pub fn hearth(cfg: &Cfg, x: f64, y: f64, r: f64, n: i64, pot: bool) -> Manifold {
    let mut parts = vec![cyl(x, y, -0.1, r, 0.7, cfg.seg(40))];
    for k in 0..n {
        let a = 2.0 * PI * k as f64 / n as f64;
        parts.push(sphere(1.0, cfg.seg(16)).scale(1.2, 0.9, 0.9).rotate(0.0, 0.0, a.to_degrees()).translate(
            x + (r - 0.4) * a.cos(),
            y + (r - 0.4) * a.sin(),
            0.7,
        ));
    }
    let lr = cfg.r_haft(0.55);
    for a in [20.0_f64, 80.0, 140.0] {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        let l = r * 0.55;
        parts.push(rod(v(x - l * c, y - l * s, 0.6 + lr), v(x + l * c, y + l * s, 0.6 + lr), lr, cfg.seg(24)));
    }
    if pot {
        let p = &sphere(2.2, cfg.seg(32)).translate(x, y, 2.6) ^ &bx(-500.0, 500.0, -500.0, 500.0, 0.5, 4.2);
        let p =
            &union(&[p.clone(), cyl(x, y, 4.0, 1.6, 0.8, cfg.seg(32))]) - &cyl(x, y, 3.0, cfg.pick(1.0, 0.6), 3.0, cfg.seg(24));
        parts.push(p);
    }
    union(&parts)
}

/// Woven sleeping mat on the floor, with (resin) weave grooves across it.
pub fn reed_mat(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64) -> Manifold {
    let mut m = bx(x0, x1, y0, y1, -0.1, 0.8);
    if !cfg.fdm {
        if x1 - x0 > y1 - y0 {
            m = diff(
                &m,
                &arange(x0 + 1.0, x1 - 0.5, 1.6)
                    .into_iter()
                    .map(|x| bx(x - 0.17, x + 0.17, y0 - 0.1, y1 + 0.1, 0.5, 1.0))
                    .collect::<Vec<_>>(),
            );
        } else {
            m = diff(
                &m,
                &arange(y0 + 1.0, y1 - 0.5, 1.6)
                    .into_iter()
                    .map(|y| bx(x0 - 0.1, x1 + 0.1, y - 0.17, y + 0.17, 0.5, 1.0))
                    .collect::<Vec<_>>(),
            );
        }
    }
    m
}

/// Grain sack sitting on the floor at z: a squashed ellipsoid with a tied neck.
pub fn sack(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let body = sphere(1.0, cfg.seg(24)).scale(r, r * 0.85, r * 1.15).translate(x, y, z + r * 1.0);
    let body = &body ^ &bx(x - 5.0 * r, x + 5.0 * r, y - 5.0 * r, y + 5.0 * r, z, z + 5.0 * r);
    let neck = cone(x, y, z + r * 1.9, r * 0.35, r * 0.5, r * 0.7, cfg.seg(16));
    union(&[body, neck])
}

/// Split fish hanging tail-down by a cord from z_top: a flat body of even thickness (no thin
/// rim) with a spread tail.
pub fn fish(cfg: &Cfg, x: f64, y: f64, z_top: f64, l: f64, rot: f64) -> Manifold {
    // half-thickness
    let th = cfg.pick(0.5, 0.6);
    let cord = rod(v(x, y, z_top), v(x, y, z_top - 1.4), cfg.r_haft(0.35), cfg.seg(24));
    let zb = -1.2 - l;
    // half-width at the head and the tail joint
    let nw = cfg.pick(0.35, 0.6);
    let body = hull(&[
        bx(-nw, nw, -th, th, -1.4, -1.2),
        bx(-0.95, 0.95, -th, th, -1.2 - l * 0.45, -1.2 - l * 0.3),
        bx(-nw, nw, -th, th, zb, zb + 0.4),
    ]);
    let tail = hull(&[bx(-nw, nw, -th, th, zb + 0.1, zb + 0.5), bx(-1.1, 1.1, -th, th, zb - 0.9, zb - 0.5)]);
    let fish = union(&[body, tail]).rotate(0.0, 0.0, rot).translate(x, y, z_top);
    union(&[cord, fish])
}

/// Rope bindings round a thatch ridge roll (gable_roof, kind='thatch': radius 3.4 centered
/// 0.2 mm below the ridge top) at the given x positions.
pub fn ridge_bands(cfg: &Cfg, r_top: f64, xs: &[f64], r: f64) -> Manifold {
    let bh = cfg.fdm_min(0.9, 1.1);
    union(
        &xs.iter()
            .copied()
            .map(|x| cyl_x(0.0, r_top - 0.2, r + 0.45, x - bh / 2.0, x + bh / 2.0, cfg.seg(32)))
            .collect::<Vec<_>>(),
    )
}

/// Pin socket opening downward from height z: bore plus a 45-degree conical top (prints without
/// supports). Depth PIN_H + SOCKET_EXTRA, then the cone.
pub fn socket(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let rs = pin_r(cfg) + CLEAR;
    let hs = PIN_H + SOCKET_EXTRA;
    union(&[cyl(x, y, z - 0.5, rs, hs + 0.5, cfg.seg(24)), cone(x, y, z + hs - 0.01, rs, 0.05, rs, cfg.seg(24))])
}

/// Plank crate standing at z: a box with corner battens and (resin) a plank seam round the sides.
pub fn wooden_crate(cfg: &Cfg, x: f64, y: f64, z: f64, sx: f64, sy: f64, h: f64) -> Manifold {
    let b = cfg.fdm_min(0.6, 1.0);
    let body = bx(x - sx / 2.0, x + sx / 2.0, y - sy / 2.0, y + sy / 2.0, z, z + h);
    let mut bat = [-1.0, 1.0]
        .into_iter()
        .flat_map(|cx| {
            [-1.0, 1.0].into_iter().map(move |cy| {
                bx(x + cx * sx / 2.0 - b, x + cx * sx / 2.0 + b, y + cy * sy / 2.0 - b, y + cy * sy / 2.0 + b, z, z + h)
            })
        })
        .collect::<Vec<_>>();
    bat.push(bx(x - sx / 2.0 - 0.3, x + sx / 2.0 + 0.3, y - sy / 2.0 - 0.3, y + sy / 2.0 + 0.3, z + h - 0.9, z + h));
    let mut out = union(&[vec![body], bat].concat());
    if !cfg.fdm {
        let zs = z + h * 0.45;
        out = diff(
            &out,
            &[&bx(x - sx, x + sx, y - sy, y + sy, zs - 0.17, zs + 0.17)
                - &bx(x - sx / 2.0 + 0.3, x + sx / 2.0 - 0.3, y - sy / 2.0 + 0.3, y + sy / 2.0 - 0.3, z, z + h)],
        );
    }
    out
}

/// Plank sign board in the XZ plane at y with a raised border and, on both faces, a carved coin and fish.
pub fn hanging_sign(cfg: &Cfg, x0: f64, x1: f64, y: f64, z_bot: f64, z_top: f64) -> Manifold {
    let th = cfg.pick(1.2, 1.4);
    let board = bx(x0, x1, y - th / 2.0, y + th / 2.0, z_bot, z_top);
    let pr = cfg.fdm_min(0.4, 0.6);
    let (xm, zm) = ((x0 + x1) / 2.0, (z_bot + z_top) / 2.0);
    let mut adds = Vec::new();
    for s in [-1.0, 1.0] {
        let yf = y + s * th / 2.0;
        let [y0, y1] = minmax(yf - s * 0.1, yf + s * pr);
        let rw = cfg.pick(0.8, 1.2);
        let rim = &bx(x0, x1, y0, y1, z_bot, z_top) - &bx(x0 + rw, x1 - rw, y0 - 1.0, y1 + 1.0, z_bot + rw, z_top - rw);
        let coin = cyl_y(xm - 1.9, zm, 1.3, y0, y1, cfg.seg(24));
        let fish =
            hull(&[bx(xm + 0.6, xm + 0.61, y0, y1, zm - 0.3, zm + 0.3), bx(xm + 1.8, xm + 2.6, y0, y1, zm - 0.9, zm + 0.9)]);
        let tail =
            hull(&[bx(xm + 2.5, xm + 2.6, y0, y1, zm - 0.3, zm + 0.3), bx(xm + 3.4, xm + 3.6, y0, y1, zm - 1.0, zm + 1.0)]);
        adds.extend([rim, coin, fish, tail]);
    }
    // plank seam across the board (on both faces, inside the border)
    if !cfg.fdm {
        adds = vec![diff(&union(&adds), &[bx(x0 - 1.0, x1 + 1.0, y - 3.0, y + 3.0, zm + 2.0 - 0.17, zm + 2.0 + 0.17)])];
    }
    union(&[vec![board], adds].concat())
}

/// Corked glass bottle standing at z: round body, shoulder, neck and a cork.
pub fn bottle(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let rn = cfg.pick(0.45, 0.55);
    let body = cyl(x, y, z, r, h * 0.62, cfg.seg(20));
    let shoulder = cone(x, y, z + h * 0.62 - 0.01, r, rn, h * 0.18, cfg.seg(20));
    let neck = cyl(x, y, z + h * 0.78, rn, h * 0.22, cfg.seg(16));
    let cork = cyl(x, y, z + h - 0.05, rn + 0.1, 0.6, cfg.seg(16));
    union(&[body, shoulder, neck, cork])
}

/// Bundle of herbs hung head-down to dry: a cord, a tied band and a flaring bunch of stems with
/// leafy sprigs at the bottom (resin), hanging from height z_top.
pub fn herb_bundle(cfg: &Cfg, x: f64, y: f64, z_top: f64, l: f64, rng: &mut Rng) -> Manifold {
    let cord = rod(v(x, y, z_top + 0.3), v(x, y, z_top - 1.2), cfg.r_haft(0.35), cfg.seg(24));
    let band = cyl(x, y, z_top - 2.0, cfg.pick(0.8, 0.9), 0.9, cfg.seg(16));
    let zb = z_top - 1.4 - l;
    let mut bunch = cone(x, y, zb, 1.6, 0.6, l - 0.4, cfg.seg(20));
    // fuller, and drawn in at the bottom, so that its rim is not a sharp edge
    if cfg.fdm {
        bunch = &cone(x, y, zb, 1.3, 1.8, 0.6, cfg.seg(20)) + &cone(x, y, zb + 0.6, 1.8, 0.7, l - 1.0, cfg.seg(20));
    }
    let mut parts = vec![cord, band, bunch];
    if !cfg.fdm {
        for a in rng.uniforms(0.0, 2.0 * PI, 5) {
            parts.push(sphere(0.7, 12).scale(1.0, 1.0, 1.4).translate(
                x + 1.3 * a.cos(),
                y + 1.3 * a.sin(),
                zb + rng.uniform(0.3, 1.4),
            ));
        }
    }
    union(&parts)
}

/// String of dried mushroom caps threaded on a cord hanging from z_top.
pub fn mushroom_string(cfg: &Cfg, x: f64, y: f64, z_top: f64, n: i64, gap: f64) -> Manifold {
    let l = 1.0 + n as f64 * gap;
    let mut parts = vec![rod(v(x, y, z_top + 0.3), v(x, y, z_top - l), cfg.r_haft(0.4), cfg.seg(24))];
    for k in 0..n {
        let zc = z_top - 1.4 - k as f64 * gap;
        let cap = sphere(1.0, cfg.seg(20)).scale(1.25, 1.25, 0.8).translate(x, y, zc);
        parts.push(cap);
    }
    union(&parts)
}

/// Toadstool growing at z: a stem and a domed cap (flat underside 45-degree flared).
pub fn toadstool(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, r: f64) -> Manifold {
    let rs = cfg.pick((r * 0.35).max(0.45), (r * 0.35).max(0.6));
    let stem = cyl(x, y, z - 0.4, rs, h + 0.4, cfg.seg(16));
    let gill = cone(x, y, z + h - r * 0.5, rs, r, r * 0.5, cfg.seg(24));
    let cap = &sphere(1.0, cfg.seg(24)).scale(r, r, r * 0.65).translate(x, y, z + h)
        ^ &bx(x - 2.0 * r, x + 2.0 * r, y - 2.0 * r, y + 2.0 * r, z + h - 0.01, z + h + 2.0 * r);
    union(&[stem, gill, cap])
}

/// Open shelf cabinet standing at z: back panel (on side `back`), two sides and shelf boards
/// at the given heights above z. Shelves are carried on the back panel and both sides.
pub fn cabinet(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, h: f64, shelves: &[f64], back: &'static str) -> Manifold {
    let t = cfg.pick(0.8, 1.1);
    let mut parts = vec![bx(x0, x0 + t, y0, y1, z, z + h), bx(x1 - t, x1, y0, y1, z, z + h)];
    if back == "y1" {
        parts.push(bx(x0, x1, y1 - t, y1, z, z + h));
    } else {
        parts.push(bx(x0, x1, y0, y0 + t, z, z + h));
    }
    for s in shelves.iter().copied() {
        parts.push(bx(x0, x1, y0, y1, z + s - t, z + s));
    }
    // top board
    parts.push(bx(x0 - 0.3, x1 + 0.3, y0 - 0.3, y1 + 0.3, z + h, z + h + t));
    union(&parts)
}

/// Alternating bottles and small jars along a shelf at height z, centered on y.
pub fn shelf_load(cfg: &Cfg, xs: &[f64], y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let mut out = Vec::new();
    for (k, x) in xs.iter().copied().enumerate() {
        if k % 3 == 1 {
            out.push(jar(cfg, x, y, z - 0.1, 1.15, 2.8));
        } else {
            out.push(bottle(cfg, x, y, z - 0.1, rng.uniform(0.8, 1.0), rng.uniform(2.6, 3.4)));
        }
    }
    union(&out)
}

/// Hanging lantern under z_top: a cord, a hook ring, a conical cap, a glass body with four bars,
/// and a base disc with a finial. About 8 mm tall below the cord.
pub fn lantern(cfg: &Cfg, x: f64, y: f64, z_top: f64, drop: f64) -> Manifold {
    let sg = cfg.seg(20);
    let zr = z_top - drop;
    let mut parts = vec![
        rod(v(x, y, z_top + 0.3), v(x, y, zr), cfg.r_haft(0.4), cfg.seg(24)),
        sphere(cfg.pick(0.6, 0.7), cfg.seg(16)).translate(x, y, zr),
    ];
    let zc = zr - 1.7;
    // cap
    parts.push(cone(x, y, zc, 1.8, 0.5, 1.6, sg));
    let zb = zc - 3.2;
    // glass
    parts.push(cyl(x, y, zb, 1.25, 3.25, sg));
    let br = cfg.r_haft(0.4);
    // FDM: no bars (0.5 mm proud ribs sample thin)
    for a in if cfg.fdm { Vec::new() } else { vec![45.0_f64, 135.0, 225.0, 315.0] } {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        parts.push(cyl(x + 1.2 * c, y + 1.2 * s, zb, br, 3.25, cfg.seg(12)));
    }
    // base
    parts.push(cone(x, y, zb - 0.75, 1.7, 1.6, 0.8, sg));
    // finial (cone, 45 degrees up)
    parts.push(cone(x, y, zb - 1.6, 0.4, 1.2, 0.9, cfg.seg(12)));
    union(&parts)
}

/// Squatting frog sitting at height z, facing rot degrees from -Y: a sloping body, a broad head
/// with two bulging eyes, folded hind legs and short front legs. About 4.5 s mm long; FDM builds
/// are 25% larger so the eyes stay at the 1 mm minimum.
pub fn frog(cfg: &Cfg, x: f64, y: f64, z: f64, rot: f64, mut s: f64) -> Manifold {
    let sg = cfg.seg(24);
    let body = sphere(1.0, sg).scale(1.45, 1.75, 0.95).rotate(-14.0, 0.0, 0.0).translate(0.0, 0.35, 1.0);
    let head = sphere(1.0, sg).scale(1.25, 1.05, 0.75).translate(0.0, -1.35, 1.45);
    let er = 0.5;
    let eyes = [-1.0, 1.0].into_iter().map(|sx| sphere(er, cfg.seg(16)).translate(sx * 0.7, -1.55, 2.05)).collect::<Vec<_>>();
    let legs = [-1.0, 1.0]
        .into_iter()
        .map(|sx| sphere(1.0, cfg.seg(16)).scale(0.65, 1.35, 0.55).translate(sx * 1.35, 0.75, 0.55))
        .collect::<Vec<_>>();
    let feet = [-1.0, 1.0]
        .into_iter()
        .map(|sx| sphere(1.0, cfg.seg(16)).scale(0.55, 0.9, 0.35).translate(sx * 1.55, -0.45, 0.3))
        .collect::<Vec<_>>();
    let arms = [-1.0, 1.0]
        .into_iter()
        .map(|sx| rod(v(sx * 0.75, -1.2, 1.0), v(sx * 1.05, -1.75, 0.3), 0.42, cfg.seg(12)))
        .collect::<Vec<_>>();
    let f = &union(&[vec![body, head], eyes, legs, feet, arms].concat()) ^ &bx(-4.0, 4.0, -4.0, 4.0, 0.0, 5.0);
    s *= cfg.pick(1.0, 1.25);
    f.scale(s, s, s).rotate(0.0, 0.0, rot).translate(x, y, z)
}
