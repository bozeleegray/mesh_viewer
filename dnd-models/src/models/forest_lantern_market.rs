//! Forest Treetop Village (#314): Lantern Market Platform (#329, `forest_lantern_market`, 3x2).
//!
//! A wide market deck raised on five living-wood posts. Base: moss plate, five barked posts with buttress
//! roots and locating pins on their tops, a rope ladder from the plate to a cross bar lashed between the two
//! front posts, and under-deck clutter (two plank-grooved crates, a tied sack, a coil of rope, toadstools and
//! three field stones). Deck: separate print, plank deck with a living-wood branch rail on the back and both
//! sides (posts with gnarled knots, a gap left at each side connector), two connector pin pairs per
//! side edge (sockets for the Sky Bridge, each ringed by a raised leaf-ring marker), and three stalls along
//! the back. Every stall has a plank-grooved counter, four corner poles with locating pins, a front cross
//! bar hung with two lanterns, and goods: fruit and vegetables in crates with gourds and a hanging bunch of
//! herbs (left), five revolved jars and a handled jug (center), rolled cloth bolts, a folded cloth pile and a
//! pelt draped over the counter front (right). Two crooked lantern poles at the front corners carry hanging
//! lanterns on curved arms and a sagging string of five small lanterns between them. Awnings: three separate
//! prints, one per stall, each a gable prism with 45-degree slopes, four pin sockets in its flat underside to
//! seat on the stall poles, four staggered rows of overlapping leaf shingles on each slope and a lashed
//! ridge pole.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{v, V3};
use crate::kits::forest::{lantern, rock, sack, small_toadstool};
use crate::kits::village::{
    add2, at, bx, chain, cone, cyl, cyl_x, diff, len2, prism, revolve, rod, scale2, section, sphere, sub2, union,
};
use crate::kits::village_organic::{bark_trunk, buttress_roots, leaf};
use crate::kits::village_props::{deck, ladder, pin, pin_r, stilts_lashing, walks_rope, PIN_H, SOCKET_EXTRA};
use crate::kits::village_terrain::moss_plate;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// moss plate height (top surface)
const PH: f64 = 2.0;
const POSTS: [[f64; 2]; 5] = [[-31.0, -18.0], [31.0, -18.0], [-31.0, 18.0], [31.0, 18.0], [0.0, 18.0]];
/// deck underside
const Z_D: f64 = 24.0;
const FX: f64 = 38.05;
const FY: f64 = 25.35;
/// deck half-sizes
const HX: f64 = 37.3;
/// deck half-sizes
const HY: f64 = 24.6;
const CONNECTORS: [([f64; 2], f64); 2] = [([-34.0, 0.0], 180.0), ([34.0, 0.0], 0.0)];
const PIN_OFF: f64 = 6.0;
const STALLS: [(&str, f64); 3] = [("awning_l", -24.0), ("awning_c", 0.0), ("awning_r", 24.0)];
/// counter height above the deck
const H_C: f64 = 9.0;
/// counter front (spec 10.0, widened 0.3 so the front poles bite into it) and back
const Y_C0: f64 = 9.7;
/// counter front (spec 10.0, widened 0.3 so the front poles bite into it) and back
const Y_C1: f64 = 16.0;
const H_POLE: f64 = 24.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(329);
    let base_ = base(cfg, &mut rng);
    let (deck, zt) = deck_piece(cfg, &mut rng);
    let mut out = vec![("base", base_), ("deck", deck)];
    for (which, cx) in STALLS {
        out.push((which, awning(cfg, cx, zt + H_POLE, &mut rng)));
    }
    Ok(Built { pieces: out, info: Vec::new() })
}

/// Plank crate 6 x 6 x 5 with horizontal plank grooves 0.3 mm deep.
fn crate_block(x: f64, y: f64, z: f64, yaw: f64) -> Manifold {
    let core = bx(-3.0, 3.0, -3.0, 3.0, 0.0, 5.0);
    let mut g: Vec<Manifold> = Vec::new();
    for k in 1..4 {
        let zz = 5.0 * k as f64 / 4.0;
        g.extend([
            bx(-4.0, 4.0, -3.2, -2.75, zz - 0.15, zz + 0.15),
            bx(-4.0, 4.0, 2.75, 3.2, zz - 0.15, zz + 0.15),
            bx(-3.2, -2.75, -4.0, 4.0, zz - 0.15, zz + 0.15),
            bx(2.75, 3.2, -4.0, 4.0, zz - 0.15, zz + 0.15),
        ]);
    }
    diff(&core, &g).rotate(0.0, 0.0, yaw).translate(x, y, z)
}

/// Coiled rope on the deck: stacked rings, each a little smaller.
fn coil(cfg: &Cfg, x: f64, y: f64, z: f64, r_out: f64, turns: i64) -> Manifold {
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

/// Moss plate of half-sizes hx, hy (vkit_terrain.moss_plate), clear of keep_out discs [(x, y, r)].
fn market_plate(cfg: &Cfg, hx: f64, hy: f64, rng: &mut Rng, keep_out: &[[f64; 3]]) -> Manifold {
    moss_plate(cfg, hx, hy, rng, keep_out, &[], 50.0, 30.0, [900.0, 900.0], 2.2, 1.8, [1.7, 0.85])
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let r_post = |z: f64| -> f64 { 3.2 + 1.6 * (-(z - PH) / 3.0).exp() };
    let mut parts: Vec<Manifold> = Vec::new();
    for [x, y] in POSTS.iter().copied() {
        parts.push(bark_trunk(cfg, x, y, PH - 0.3, Z_D, &r_post, rng, 7, None));
        let away = y.atan2(x).to_degrees();
        parts.push(buttress_roots(
            cfg,
            x,
            y,
            3.6,
            &[-60.0, -20.0, 20.0, 60.0].into_iter().map(|d| away + d).collect::<Vec<_>>(),
            rng,
            5.0,
            4.0,
            2.0,
        ));
        parts.push(pin(cfg, x, y, Z_D));
    }
    // cross bar between the two front posts, lashed at both, with the rope ladder hung from it
    let zbar = Z_D - 2.5;
    let yb = POSTS[0][1];
    parts.push(rod(v(POSTS[0][0], yb, zbar), v(POSTS[1][0], yb, zbar), 0.95, cfg.seg(20)));
    for px in [POSTS[0][0], POSTS[1][0]] {
        parts.push(stilts_lashing(cfg, px, yb, zbar - 1.0, 3.25, 2));
    }
    parts.push(ladder(cfg, [22.0, -24.0, PH - 0.2], [22.0, yb, zbar], 6.0, 8, 0.65, 0.5, 0.0));
    // under-deck dressing, everything below Z_D - 2
    parts.extend([
        crate_block(-14.0, -5.0, PH - 0.2, 10.0),
        crate_block(-6.5, -4.0, PH - 0.2, -8.0),
        sack(cfg, 8.0, -6.0, PH - 0.2),
        coil(cfg, 14.5, -9.0, PH - 0.2, 3.0, 3),
    ]);
    parts.extend([
        small_toadstool(cfg, -23.0, -9.0, PH - 0.2, 2.4, 1.5),
        small_toadstool(cfg, -21.6, -10.6, PH - 0.2, 1.6, 1.1),
        small_toadstool(cfg, 18.0, 5.0, PH - 0.2, 2.2, 1.4),
        small_toadstool(cfg, -12.0, 8.0, PH - 0.2, 3.0, 1.8),
        small_toadstool(cfg, 11.5, 10.5, PH - 0.2, 1.8, 1.2),
    ]);
    parts.extend([
        rock(cfg, -20.0, 5.0, PH - 0.3, 2.8, 2.2, 2.6, rng, 20.0),
        rock(cfg, 4.0, 4.5, PH - 0.3, 2.4, 2.0, 2.2, rng, -35.0),
        rock(cfg, 25.0, -3.0, PH - 0.3, 2.6, 2.1, 2.4, rng, 70.0),
    ]);
    let keep_out = [
        POSTS.iter().copied().map(|[x, y]| [x, y, 9.0]).collect::<Vec<_>>(),
        vec![
            [22.0, -21.0, 5.0],
            [-14.0, -5.0, 5.0],
            [-6.5, -4.0, 5.0],
            [8.0, -6.0, 3.5],
            [14.5, -9.0, 4.0],
            [-23.0, -9.0, 2.5],
            [-21.6, -10.6, 2.0],
            [18.0, 5.0, 2.5],
            [-12.0, 8.0, 2.8],
            [11.5, 10.5, 2.2],
            [-20.0, 5.0, 3.6],
            [4.0, 4.5, 3.2],
            [25.0, -3.0, 3.4],
        ],
    ]
    .concat();
    let plate = market_plate(cfg, 38.0, 25.2, rng, &keep_out);
    &union(&[vec![plate], parts].concat()) ^ &bx(-FX, FX, -FY, FY, -1.0, 300.0)
}

/// Raised oval leaf-ring marker round a connector pin pair: outer 7 x 17, inner 5.4 x 15.4 (FDM: 1.0 mm
/// band), 0.4 mm proud of the deck top; kept back from the plank ends.
fn ring_marker(cfg: &Cfg, cx: f64, zt: f64) -> Manifold {
    let w = cfg.pick(0.8, 1.0);
    let h = 0.5;
    let sg = cfg.seg(48);
    let outer = cyl(0.0, 0.0, 0.0, 1.0, h, sg).scale(3.5, 8.5, 1.0);
    let inner = cyl(0.0, 0.0, -1.0, 1.0, h + 2.0, sg).scale(3.5 - w, 8.5 - w, 1.0);
    let ring = (&outer - &inner).translate(cx, 0.0, zt - 0.1);
    &ring ^ &bx(-HX + 0.7, HX - 0.7, -30.0, 30.0, zt - 1.0, zt + 2.0)
}

/// Living-wood branch rail through posts every ~12 mm along the plan polyline pts: posts (rod r 1.0,
/// 8 mm, knot sphere on top) joined by a rail rod at zr.
fn rail(cfg: &Cfg, pts: &[[f64; 2]], zt: f64, zr: f64) -> Manifold {
    let cp = 1.0;
    let rr = cfg.r_haft(0.8);
    let mut posts: Vec<[f64; 2]> = Vec::new();
    for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
        let (a, b) = (a, b);
        let n = ((len2(sub2(b, a)) / 12.0).ceil() as i64).max(1);
        for k in 0..n {
            posts.push(add2(a, scale2(scale2(sub2(b, a), k as f64), 1.0 / n as f64)));
        }
    }
    posts.push(pts[pts.len() - 1]);
    let mut out: Vec<Manifold> = Vec::new();
    for p in posts.iter().copied() {
        out.push(cyl(p[0], p[1], zt - 0.3, cp, 8.3, cfg.seg(20)));
        out.push(sphere(1.35, cfg.seg(16)).scale(1.0, 1.0, 0.85).translate(p[0], p[1], zt + 8.0));
        // gnarl
        out.push(sphere(0.8, cfg.seg(12)).translate(p[0] + 0.55, p[1] - 0.3, zt + 8.6));
    }
    for (a, b) in posts.windows(2).map(|w| (w[0], w[1])) {
        out.push(rod(v(a[0], a[1], zr), v(b[0], b[1], zr), rr, cfg.seg(16)));
    }
    union(&out)
}

/// Open shallow crate 7 x 4 x 2 (wall 0.8 resin / 1.1 FDM) heaped with 8-10 spheres.
fn fruit_crate(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let wl = cfg.pick(0.8, 1.1);
    let shell = &bx(x - 3.5, x + 3.5, y - 2.0, y + 2.0, z, z + 2.0)
        - &bx(x - 3.5 + wl, x + 3.5 - wl, y - 2.0 + wl, y + 2.0 - wl, z + wl, z + 3.0);
    let mut fruit: Vec<Manifold> = Vec::new();
    let (lo, hi) = (cfg.pick(0.9, 1.1), cfg.pick(1.3, 1.4));
    for xi in [-2.25, -0.75, 0.75, 2.25] {
        for yi in [-0.8, 0.8] {
            let r = rng.uniform(lo, hi);
            fruit.push(sphere(r, cfg.seg(16)).translate(x + xi, y + yi, z + wl + r - 0.2));
        }
    }
    for xi in [-0.8, 0.9] {
        let r = rng.uniform(lo, hi);
        fruit.push(sphere(r, cfg.seg(16)).translate(x + xi, y + 0.0, z + wl + r + 0.8));
    }
    union(&[vec![shell], fruit].concat())
}

fn gourd(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let body = sphere(1.0, cfg.seg(20)).scale(1.5, 1.5, 2.2).translate(x, y, z + 2.0);
    let stalk = chain(&[v(x, y, z + 3.8), v(x + 0.3, y, z + 4.8), v(x + 0.8, y, z + 5.4)], &[cfg.r_haft(0.45)], cfg.seg(12));
    union(&[body, stalk])
}

/// Bunch of herbs hung from the bar at z: three rods fanning down 5 mm with leaf spheres.
fn herbs(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    for [dx, dy] in [[-1.5, 0.5], [0.0, -0.4], [1.5, 0.4]] {
        let end = [x + dx, y + dy, z - 5.0];
        out.push(rod(v(x, y, z - 0.2), V3(end), cfg.r_haft(0.45), cfg.seg(12)));
        out.push(at(&sphere(0.95, cfg.seg(16)).scale(1.0, 1.0, 0.8), V3(end)));
    }
    union(&out)
}

/// Revolved jar or jug (solid): base, belly, shoulder, neck and a rim whose underside flares at 45 degrees.
fn market_jar(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, handle: bool) -> Manifold {
    let rn = 0.5 * r;
    let rrim = rn + 0.45;
    let prof = vec![
        [0.0, -0.3],
        [0.75 * r, -0.3],
        [0.75 * r, 0.0],
        [r, 0.38 * h],
        [0.8 * r, 0.62 * h],
        [rn, 0.8 * h],
        [rn, h - 0.7],
        [rrim, h - 0.25],
        [rrim, h],
        [0.0, h],
    ];
    let jar = revolve(&section(&prof), cfg.seg(32)).translate(x, y, z);
    let mut parts = vec![jar];
    if handle {
        let pts = vec![[0.4 * r, 0.78 * h], [1.0 * r, 0.76 * h], [1.1 * r, 0.55 * h], [0.85 * r, 0.4 * h], [0.7 * r, 0.4 * h]];
        parts.push(chain(
            &pts.iter().copied().map(|[a, b]| v(x + a, y, z + b)).collect::<Vec<_>>(),
            &[cfg.r_haft(0.45)],
            cfg.seg(12),
        ));
    }
    union(&parts)
}

/// Counter, four poles, goods, front bar with lanterns for one stall.
fn stall(cfg: &Cfg, cx: f64, which: &str, zt: f64, rng: &mut Rng) -> Manifold {
    let zc = zt + H_C;
    let mut cut: Vec<Manifold> = Vec::new();
    for k in 0..7 {
        let gx = cx - 7.8 + 2.6 * k as f64;
        cut.push(bx(gx - 0.175, gx + 0.175, Y_C0 - 1.0, Y_C0 + 0.3, zt + 0.5, zc - 0.5));
    }
    let mut parts = vec![diff(&bx(cx - 9.5, cx + 9.5, Y_C0, Y_C1, zt - 0.1, zc), &cut)];
    let pr = cfg.pick(1.0, 1.1);
    for sx in [-9.0, 9.0] {
        for py in [9.0, 21.0] {
            parts.push(cyl(cx + sx, py, zt - 0.1, pr, H_POLE + 0.1, cfg.seg(24)));
            parts.push(pin(cfg, cx + sx, py, zt + H_POLE));
        }
    }
    let zb = zt + 21.0;
    parts.push(rod(v(cx - 9.0, 9.0, zb), v(cx + 9.0, 9.0, zb), cfg.r_haft(0.7), cfg.seg(16)));
    for lx in [-4.5, 4.5] {
        parts.push(lantern(cfg, cx + lx, 9.0, zb, 1.0, 3.6, 2.0));
    }
    let g0 = zc - 0.2;
    if which == "awning_l" {
        parts.push(fruit_crate(cfg, cx - 5.5, 13.8, g0, rng));
        parts.push(fruit_crate(cfg, cx + 2.0, 13.8, g0, rng));
        for [gx, gy] in [[7.7, 11.3], [7.7, 13.9], [5.9, 12.6]] {
            parts.push(gourd(cfg, cx + gx, gy, g0));
        }
        parts.push(herbs(cfg, cx, 9.0, zb));
    } else if which == "awning_c" {
        for (jx, jy, r, h, hd) in [
            (-7.2, 12.2, 1.6, 4.8, false),
            (-3.9, 14.2, 1.5, 5.4, false),
            (-0.2, 12.2, 2.0, 6.0, false),
            (3.6, 14.4, 1.5, 4.2, false),
            (6.8, 12.4, 1.8, 5.2, true),
        ] {
            parts.push(market_jar(cfg, cx + jx, jy, g0, r, h, hd));
        }
    } else {
        let rb = 1.6;
        for [yy, zz] in [[11.4, g0 + rb], [14.3, g0 + rb], [12.85, g0 + rb + 2.51]] {
            parts.push(cyl_x(yy, zz, rb, cx - 7.6, cx - 0.6, cfg.seg(24)));
        }
        for (k, [w, d_, yaw]) in [[6.0, 4.0, 0.0], [5.2, 3.2, 8.0], [4.0, 2.2, -6.0]].into_iter().enumerate() {
            parts.push(bx(-w / 2.0, w / 2.0, -d_ / 2.0, d_ / 2.0, 0.0, 0.9).rotate(0.0, 0.0, yaw).translate(
                cx + 3.0,
                13.8,
                g0 + 0.7 * k as f64,
            ));
        }
        // pelt: thin plate draped over the counter front, bent by two prisms at the edge
        let t = cfg.pick(1.0, 1.2);
        let yf = 9.9 - t;
        let c = 0.7;
        let z0 = zc - 0.2;
        let top = vec![[12.0, z0], [12.0, z0 + t], [yf + c, z0 + t], [yf, z0 + t - c], [yf, z0]];
        let drape = vec![[yf, zc - 4.8], [9.7, zc - 5.6], [9.9, zc - 5.6], [9.9, z0 + 0.3], [yf, z0 + 0.3]];
        parts.extend([prism(&top, cx + 0.5, cx + 5.5), prism(&drape, cx + 0.5, cx + 5.5)]);
    }
    union(&parts)
}

fn deck_piece(cfg: &Cfg, rng: &mut Rng) -> (Manifold, f64) {
    let (deck_, zt) = deck(cfg, &[(-HX, HX, -HY, HY, "x", vec!["x0", "x1", "y0", "y1"])], rng, Z_D, &POSTS.clone());
    // connector sockets cut down from the deck top, flat bottoms
    let rs = pin_r(cfg) + 0.15;
    let hs = PIN_H + SOCKET_EXTRA;
    let mut cons: Vec<Manifold> = Vec::new();
    for ([cx, cy], _) in CONNECTORS.iter().copied() {
        for s in [-PIN_OFF, PIN_OFF] {
            cons.push(cyl(cx, cy + s, zt - hs, rs, hs + 1.0, cfg.seg(24)));
        }
    }
    let deck_ = diff(&deck_, &cons);
    let rings = CONNECTORS.iter().copied().map(|([cx, _], _)| ring_marker(cfg, cx, zt)).collect::<Vec<_>>();
    // living-wood rim on the back and both sides; 16 mm gap at each connector, 10 mm short of the front
    let (xe, ye) = (HX - 1.5, HY - 1.5);
    let zr = zt + 7.5;
    let mut rim = vec![rail(cfg, &[[-xe, ye], [xe, ye]], zt, zr)];
    for s in [-1.0, 1.0] {
        rim.push(rail(cfg, &[[s * xe, ye], [s * xe, 9.0]], zt, zr));
        rim.push(rail(cfg, &[[s * xe, -9.0], [s * xe, -HY + 10.0]], zt, zr));
    }
    let stalls = STALLS.into_iter().map(|(which, cx)| stall(cfg, cx, which, zt, rng)).collect::<Vec<_>>();
    // lantern poles at the front corners: crooked chains with a curved arm and a hanging lantern
    let (mut top_pts, mut lant) = (Vec::new(), Vec::new());
    for s in [-1.0, 1.0] {
        let (x0, y0) = (s * 33.5, -20.5);
        let pts = vec![
            v(x0, y0, zt - 0.1),
            v(x0 + 0.5 * s, y0, zt + 10.0),
            v(x0 - 0.5 * s, y0 + 0.3, zt + 20.0),
            v(x0 + 0.1 * s, y0, zt + 30.0),
        ];
        let top = pts[pts.len() - 1];
        top_pts.push(top);
        lant.push(chain(&pts, &[1.2, 1.1, 1.0, cfg.r_haft(0.9)], cfg.seg(20)));
        let tip = [top[0] - 2.2 * s, top[1] + 4.6, zt + 30.0];
        lant.push(chain(
            &[top, v(top[0] - 0.8 * s, top[1] + 2.2, zt + 31.2), V3(tip)],
            &[0.9, 0.8, cfg.r_haft(0.6)],
            cfg.seg(16),
        ));
        lant.push(lantern(cfg, tip[0], tip[1], tip[2], 1.0, 3.6, 2.0));
    }
    // string of five small lanterns between the two pole tops
    let (a, b) = (top_pts[0], top_pts[1]);
    lant.push(walks_rope(cfg, [a[0], a[1], a[2]], [b[0], b[1], b[2]], 3.0, cfg.r_haft(0.5), 2.5));
    for k in 1..6 {
        let t = k as f64 / 6.0;
        let px = a[0] + (b[0] - a[0]) * t;
        let pz = a[2] + (b[2] - a[2]) * t - 3.0 * 4.0 * t * (1.0 - t);
        lant.push(lantern(cfg, px, a[1], pz + 0.25, 0.9, 2.6, 2.5));
    }
    (&union(&[vec![deck_], rings, rim, stalls, lant].concat()) ^ &bx(-FX, FX, -FY, FY, -1.0, 300.0), zt)
}

/// Pin sockets cut up into a flat underside at z: radius pin_r() + 0.15, depth PIN_H + SOCKET_EXTRA,
/// 45-degree conical top.
fn sockets_down(cfg: &Cfg, pts: &[[f64; 2]], z: f64) -> Vec<Manifold> {
    let rs = pin_r(cfg) + 0.15;
    let hs = PIN_H + SOCKET_EXTRA;
    let mut out: Vec<Manifold> = Vec::new();
    for [x, y] in pts.iter().copied() {
        out.push(cyl(x, y, z - 0.5, rs, hs + 0.5, cfg.seg(24)));
        out.push(cone(x, y, z + hs - 0.01, rs, 0.05, rs, cfg.seg(24)));
    }
    out
}

/// Gable prism over one stall: base y 7.5-22.5, apex y 15 at z0 + 7.5 (45-degree slopes), length
/// cx +/- 11, flat bottom at z0 with four pin sockets, leaf shingles and a lashed ridge pole.
fn awning(cfg: &Cfg, cx: f64, z0: f64, rng: &mut Rng) -> Manifold {
    // FDM: 1.1 mm vertical eave face so the 45-degree eave edge is not a knife edge
    let fas = cfg.pick(0.0, 1.1);
    let pr = if fas == 0.0 {
        vec![[7.5, z0], [22.5, z0], [15.0, z0 + 7.5 + fas]]
    } else {
        vec![[7.5, z0], [22.5, z0], [22.5, z0 + fas], [15.0, z0 + 7.5 + fas], [7.5, z0 + fas]]
    };
    let body = prism(&pr, cx - 11.0, cx + 11.0);
    let poles = {
        let mut list = Vec::new();
        for sx in [-9.0, 9.0] {
            for py in [9.0, 21.0] {
                list.push([cx + sx, py]);
            }
        }
        list
    };
    let rs = pin_r(cfg) + 0.15;
    let mut boss: Vec<Manifold> = Vec::new();
    // pads that carry the sockets above the low eave of the slope
    for [px, py] in poles.iter().copied() {
        boss.push(cyl(px, py, z0, rs + 1.0, 3.9, cfg.seg(24)));
    }
    let mut ridge = vec![rod(v(cx - 11.0, 15.0, z0 + 7.5 + fas), v(cx + 11.0, 15.0, z0 + 7.5 + fas), 1.0, cfg.seg(20))];
    let bh = cfg.fdm_min(0.8, 1.1);
    for dx in [-7.0, 0.0, 7.0] {
        ridge.push(cyl_x(15.0, z0 + 7.5 + fas, 1.45, cx + dx - bh / 2.0, cx + dx + bh / 2.0, cfg.seg(24)));
    }
    let mut leaves: Vec<Manifold> = Vec::new();
    let s_roots = (0..4).map(|r| 3.2 + 2.4 * r as f64).collect::<Vec<_>>();
    let n45 = 0.5_f64.sqrt();
    // -1 = front slope, +1 = back slope
    for side in [-1.0, 1.0] {
        for (r, s) in s_roots.iter().copied().enumerate() {
            let mut x = cx - 11.0 + 1.8 + (if r % 2 != 0 { 1.25 } else { 0.0 });
            while x < cx + 11.0 - 1.8 {
                if poles
                    .iter()
                    .copied()
                    .all(|[px, py]| (x - px).hypot((if side < 0.0 { 7.5 + s * n45 } else { 22.5 - s * n45 }) - py) > 3.0)
                {
                    let size = rng.uniform(2.6, 3.2);
                    let yy = if side < 0.0 { 7.5 + s * n45 } else { 22.5 - s * n45 };
                    let zz = z0 + fas + s * n45;
                    let nrm = v(0.0, -side * n45, n45);
                    let p = v(x, yy, zz) - nrm * 0.35;
                    let yaw = if side < 0.0 { -90.0 } else { 90.0 };
                    leaves.push(leaf(cfg, p, yaw, if r < 2 { -45.0 } else { -45.0 + 8.0 }, size));
                }
                x += 2.5;
            }
        }
    }
    let shingles = union(&leaves);
    let aw = union(&[vec![body], boss, ridge, vec![shingles]].concat());
    let aw = diff(&aw, &sockets_down(cfg, &poles, z0));
    &aw ^ &bx(-FX, FX, -FY, FY, -1.0, 300.0)
}
